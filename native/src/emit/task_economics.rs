// spec: drift-kit/SPEC.md §The task-economics arm — spend keyed by a consumer's task keys instead of
// by stamps, the stamp join untouched.
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` though it exits 0 on every reading: its
// key source is a consumer command that may reach the network, and the `--emit-` family is
// fence-safe.
use super::manual_ops::Ranking;
use super::stage_economics::{self as se, Prices, Tokens};
use crate::exit::{self, Fault};
use crate::proc;
use crate::programs::Program;
use crate::walk;
use std::collections::{HashMap, HashSet};

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_TASK_KEY_CMD",
    "DRIFT_KIT_METRIC_DIR",
    "DRIFT_KIT_TASK_ECONOMICS_LOG",
    "DRIFT_KIT_MANUAL_OPS_TASK_LOG",
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_PRICE_TABLE",
    "DRIFT_KIT_MANUAL_OPS_IGNORE",
    "DRIFT_KIT_MANUAL_OPS_TOP",
];

pub const USAGE: &str = "usage: --task-economics [--manual-ops <task>]";

pub fn run(args: &[String]) -> i32 {
    let task = match args {
        [] => None,
        [flag, task] if flag == "--manual-ops" && !task.is_empty() => Some(task.as_str()),
        [flag] if flag == "--manual-ops" => {
            eprintln!("checkwright-gates: --task-economics: --manual-ops names no task — {}", USAGE);
            return exit::USAGE;
        }
        _ => {
            eprintln!(
                "checkwright-gates: --task-economics: unexpected argument '{}' — {}",
                args.iter().find(|a| *a != "--manual-ops").unwrap_or(&args[0]),
                USAGE
            );
            return exit::USAGE;
        }
    };
    match report(task) {
        Ok(out) => {
            print!("{}", out);
            0
        }
        Err(e) => {
            eprintln!("checkwright-gates: --task-economics: {}", e);
            e.status()
        }
    }
}

fn knob(name: &str) -> Result<String, Fault> {
    walk::knob_scalar(name).map_err(Fault::refused)
}

// spec: drift-kit/SPEC.md §The task-economics arm — the key source's lines: an id, bare or
// `agent-` prefixed, and one key token. An id naming a path is no agent id.
struct Keys {
    order: Vec<(String, String)>,
    malformed: usize,
    twice: usize,
}

fn keys(stdout: &str) -> Keys {
    let mut named: Vec<(String, Vec<String>)> = Vec::new();
    let mut malformed = 0usize;
    for line in stdout.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let [id, key] = f[..] else {
            malformed += 1;
            continue;
        };
        let id = id.strip_prefix("agent-").unwrap_or(id);
        if id.is_empty() || id.contains(['/', '\\']) || id == "." || id == ".." {
            malformed += 1;
            continue;
        }
        match named.iter_mut().find(|(i, _)| i == id) {
            Some((_, ks)) if !ks.iter().any(|k| k == key) => ks.push(key.to_string()),
            Some(_) => {}
            None => named.push((id.to_string(), vec![key.to_string()])),
        }
    }
    let twice = named.iter().filter(|(_, ks)| ks.len() > 1).count();
    Keys {
        order: named
            .into_iter()
            .filter(|(_, ks)| ks.len() == 1)
            .map(|(i, mut ks)| (i, ks.remove(0)))
            .collect(),
        malformed,
        twice,
    }
}

// spec: drift-kit/SPEC.md §The task-economics arm — one row per key: its transcripts, in glob
// order, and their usage summed per model in first-appearance order
#[derive(Default)]
struct Row {
    transcripts: Vec<String>,
    models: Vec<(String, Tokens)>,
    day: Option<String>,
}

fn fold(row: &mut Row) {
    for t in &row.transcripts {
        let Ok(b) = std::fs::read(t) else {
            continue;
        };
        let (usage, day) = se::usage_dated(&String::from_utf8_lossy(&b));
        if day.as_deref() > row.day.as_deref() {
            row.day = day;
        }
        for (model, tokens) in usage {
            match row.models.iter_mut().find(|(m, _)| *m == model) {
                Some((_, sum)) => sum.add(tokens),
                None => row.models.push((model, tokens)),
            }
        }
    }
}

fn report(task: Option<&str>) -> Result<String, Fault> {
    let cmd = walk::knob_array("DRIFT_KIT_TASK_KEY_CMD").map_err(Fault::refused)?;
    let log = knob("DRIFT_KIT_TASK_ECONOMICS_LOG")?;
    let price_table = knob("DRIFT_KIT_PRICE_TABLE")?;
    let ranking = match task {
        Some(_) => Some((Ranking::knobs()?, knob("DRIFT_KIT_MANUAL_OPS_TASK_LOG")?)),
        None => None,
    };
    if cmd.is_empty() {
        return Ok("task-economics: DRIFT_KIT_TASK_KEY_CMD is empty — no key source, nothing to read\n  \
                   help: set DRIFT_KIT_TASK_KEY_CMD to a command printing `<agent-id> <key>` lines.\n"
            .to_string());
    }
    let inputs = se::inputs()?;
    let dir = crate::sessions::sessions_dir(&inputs);
    if !std::path::Path::new(&dir).is_dir() {
        return Ok(format!("task-economics: no sessions dir {} — set DRIFT_KIT_SESSIONS_DIR\n", dir));
    }
    let program = Program::consumer("DRIFT_KIT_TASK_KEY_CMD", cmd[0].as_str());
    let rest: Vec<&str> = cmd[1..].iter().map(String::as_str).collect();
    let stdout = match proc::run(&program, &rest) {
        Err(e) => {
            let cause = e.split(" — ").next().unwrap_or(&e);
            return Ok(format!(
                "task-economics: the key source DRIFT_KIT_TASK_KEY_CMD ({}) could not run: {} — no row \
                 written\n",
                cmd[0], cause
            ));
        }
        Ok(done) => match done.stdout() {
            Some(o) => String::from_utf8_lossy(o).into_owned(),
            None => {
                return Ok(format!(
                    "task-economics: the key source DRIFT_KIT_TASK_KEY_CMD ({}) exited {} — no row \
                     written\n",
                    cmd[0],
                    done.reported_code()
                ));
            }
        },
    };
    let keys = keys(&stdout);

    let subs = se::subagent_dirs(&dir);
    let mut anchors: HashMap<String, String> = HashMap::new();
    let mut rows: Vec<(String, Row)> = Vec::new();
    let mut unresolved = 0usize;
    for (id, key) in &keys.order {
        let Some(t) = subs.iter().find_map(|s| se::agent_transcript(s, id)) else {
            unresolved += 1;
            continue;
        };
        anchors.insert(t, key.clone());
        if !rows.iter().any(|(k, _)| k == key) {
            rows.push((key.clone(), Row::default()));
        }
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — the row: a named agent's subtree folds in,
    // stopping at the nearest anchor
    let walk = se::ParentWalk::read(&dir);
    let mut attributed: HashSet<String> = HashSet::new();
    for f in subs
        .iter()
        .flat_map(|s| walk::glob_entries_soft(&format!("{}/*{}", s, crate::hook::binding::TRANSCRIPT_SUFFIX)))
    {
        let Some(anchor) = walk.nearest(&f, |t| anchors.contains_key(t)) else {
            continue;
        };
        let key = &anchors[&anchor];
        if let Some((_, row)) = rows.iter_mut().find(|(k, _)| k == key) {
            row.transcripts.push(f.clone());
        }
        attributed.insert(f);
    }

    let mut prices = Prices::default();
    if let Ok(t) = std::fs::read_to_string(&price_table) {
        prices = Prices::parse(&t);
    }
    let today = super::kpi::today_iso();
    let mut out = format!("task-economics: {}\n", today);
    out.push_str(&se::price_notices(&prices, &price_table));

    let at = walk::capture_path(&log);
    let mut kept: Vec<String> = std::fs::read(&at)
        .map(|b| String::from_utf8_lossy(&b).lines().map(str::to_string).collect())
        .unwrap_or_default();
    let (mut written, mut run_dated, mut incomplete) = (0usize, 0usize, false);
    for (key, row) in rows.iter_mut() {
        fold(row);
        if row.models.is_empty() {
            out.push_str(&format!("  {}: no assistant-turn usage found (skipped)\n", key));
            continue;
        }
        let day = row.day.clone().unwrap_or_else(|| today.clone());
        for (model, t) in &row.models {
            let cost = prices.cell(model, *t, &day).unwrap_or_else(|| "n/a".to_string());
            incomplete |= cost == "n/a";
            run_dated += usize::from(row.day.is_none());
            out.push_str(&format!(
                "  {} {} transcript(s) [{}]: in={} out={} cr={} cw={} cost={}\n",
                key,
                row.transcripts.len(),
                model,
                t.input,
                t.output,
                t.cache_read,
                t.cache_write,
                cost
            ));
            let line = format!(
                "{} {} {} in={} out={} cr={} cw={} cost={}",
                day, key, model, t.input, t.output, t.cache_read, t.cache_write, cost
            );
            se::replace_in_place(&mut kept, &format!("{} {} in=", key, model), line);
            written += 1;
        }
    }

    if keys.malformed > 0 {
        out.push_str(&format!(
            "  {} key-source line(s) not `<agent-id> <key>` (skipped)\n",
            keys.malformed
        ));
    }
    if keys.twice > 0 {
        out.push_str(&format!(
            "  {} agent id(s) named under two keys take no row — never guessed\n",
            keys.twice
        ));
    }
    if unresolved > 0 {
        out.push_str(&format!(
            "  {} agent id(s) resolved no transcript take no row — never guessed\n",
            unresolved
        ));
    }
    if walk.no_meta() {
        out.push_str(
            "  no dispatch-attribution records beside the transcripts — no nested transcript folds \
             into a row this run (degraded, not failed)\n",
        );
    }
    let unkeyed = crate::sessions::every_transcript(&inputs)
        .iter()
        .filter(|f| !attributed.contains(*f))
        .count();
    if unkeyed > 0 {
        out.push_str(&format!(
            "  {} transcript(s) in the sessions dir reach no named agent, a lead's own among them, so \
             they bill to no row — an upper bound on the under-count, not an attribution\n",
            unkeyed
        ));
    }
    if run_dated > 0 {
        out.push_str(&format!(
            "  {} row(s) dated by the run — no timestamped usage-bearing turn in their transcripts\n",
            run_dated
        ));
    }
    if incomplete {
        out.push_str(
            "  total pricing incomplete — one or more model cost cells degraded to n/a (unpriced \
             model or absent table)\n",
        );
    }
    out.push_str(&format!("  logged: {} ({} row(s))\n", log, written));
    if written > 0 {
        if let Some(parent) = std::path::Path::new(&at).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut body = kept.join("\n");
        if !body.is_empty() {
            body.push('\n');
        }
        std::fs::write(&at, body).map_err(|e| Fault::tool(format!("cannot write {}: {}", log, e)))?;
    }

    if let (Some(task), Some((ranking, mlog))) = (task, ranking) {
        let sessions: Vec<(String, String)> = rows
            .iter()
            .filter(|(k, _)| k == task)
            .flat_map(|(_, r)| r.transcripts.iter().map(|t| (t.clone(), task.to_string())))
            .collect();
        out.push_str(&ranking.report(task, &sessions, &mlog, false)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The task-economics arm — the key source's lines: a prefixed and a
    // bare id read alike, a line of another shape is counted, and an id under two keys takes none
    #[test]
    fn the_key_source_reads_one_key_per_agent() {
        let k = keys("agent-aa t1\nbb t2\nmalformed\ncc t3 extra\naa t1\ndd t4\ndd t5\n../x t6\n");
        assert_eq!(
            k.order,
            vec![("aa".to_string(), "t1".to_string()), ("bb".to_string(), "t2".to_string())]
        );
        assert_eq!(k.malformed, 3);
        assert_eq!(k.twice, 1);
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — the date is the latest timestamped
    // usage-bearing line's day, a line with no usage never dating the row
    #[test]
    fn the_usage_read_carries_the_latest_day() {
        let body = "{\"type\":\"assistant\",\"timestamp\":\"2026-01-02T10:00:00Z\",\"message\":{\"id\":\"a\",\
                    \"model\":\"m\",\"usage\":{\"input_tokens\":1}}}\n\
                    {\"type\":\"assistant\",\"timestamp\":\"2026-01-05T10:00:00Z\",\"message\":{\"id\":\"b\",\
                    \"model\":\"m\",\"usage\":{\"input_tokens\":2}}}\n\
                    {\"type\":\"user\",\"timestamp\":\"2026-02-01T10:00:00Z\"}\n";
        let (usage, day) = se::usage_dated(body);
        assert_eq!(day.as_deref(), Some("2026-01-05"));
        assert_eq!(usage[0].1.input, 3);
    }
}
