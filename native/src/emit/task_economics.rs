// spec: drift-kit/SPEC.md §The task-economics arm — spend keyed by a consumer's task keys instead of
// by stamps, the stamp join untouched.
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` though it exits 0 on every reading: its
// sources are consumer commands that may reach the network, and the `--emit-` family is
// fence-safe.
use super::item_limits::{self, Limits};
use super::manual_ops::{Count, Ranking};
use super::price_coverage::{consumer_argv, spawn_cause};
use super::stage_economics::{self as se, Prices, Tokens};
use crate::exit::{self, Fault};
use crate::proc;
use crate::sessions::{compactions, Compaction};
use crate::walk::{self, knob_refused as knob};
use std::collections::{HashMap, HashSet};

const KEY_CMD: &str = "DRIFT_KIT_TASK_KEY_CMD";
const USAGE_CMD: &str = "DRIFT_KIT_TASK_USAGE_CMD";

pub const KNOBS: &[&str] = &[
    KEY_CMD,
    USAGE_CMD,
    "DRIFT_KIT_METRIC_DIR",
    "DRIFT_KIT_TASK_ECONOMICS_LOG",
    "DRIFT_KIT_MANUAL_OPS_TASK_LOG",
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_PRICE_TABLE",
    "DRIFT_KIT_MANUAL_OPS_IGNORE",
    "DRIFT_KIT_MANUAL_OPS_TOP",
    item_limits::LIMITS,
    item_limits::SEVERITIES,
    item_limits::EVENTS_CMD,
    item_limits::BREACH_LOG,
    item_limits::BREACH_CMD,
    item_limits::BREACH_TIMEOUT,
    "LIFECYCLE_KIT_CONSULT_INBOX_FILE",
];

pub const USAGE: &str = "usage: --task-economics [--manual-ops <task> | --item-limits [--consult]]";

const MANUAL_OPS: &str = "--manual-ops";
const ITEM_LIMITS: &str = "--item-limits";
const CONSULT: &str = "--consult";

pub fn run(args: &[String]) -> i32 {
    let refused = |why: &str| {
        eprintln!("checkwright-gates: --task-economics: {} — {}", why, USAGE);
        exit::USAGE
    };
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        [] => report(None),
        [MANUAL_OPS, task] if ![ITEM_LIMITS, CONSULT, ""].contains(&task) => report(Some(task)),
        [ITEM_LIMITS] => limits(false),
        [ITEM_LIMITS, CONSULT] | [CONSULT, ITEM_LIMITS] => limits(true),
        [MANUAL_OPS] => return refused("--manual-ops names no task"),
        _ if words.contains(&ITEM_LIMITS) && words.contains(&MANUAL_OPS) => {
            return refused("--item-limits and --manual-ops are two readings, one a run")
        }
        _ if words.contains(&CONSULT) && !words.contains(&ITEM_LIMITS) => {
            return refused("--consult files a breach of --item-limits, which is not given")
        }
        _ => {
            let known = [MANUAL_OPS, ITEM_LIMITS, CONSULT];
            let odd = words.iter().find(|w| !known.contains(w)).unwrap_or(&words[0]);
            return refused(&format!("unexpected argument '{}'", odd));
        }
    };
    match done {
        Ok(out) => {
            print!("{}", out);
            0
        }
        Err(e) => {
            print!("{}", e.stdout.as_deref().unwrap_or_default());
            eprintln!("checkwright-gates: --task-economics: {}", e);
            e.status()
        }
    }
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
// order, and their usage and rewrites summed per model in first-appearance order
#[derive(Default)]
struct Row {
    transcripts: Vec<String>,
    models: Vec<(String, Tokens, Rewrites)>,
    day: Option<String>,
}

// spec: drift-kit/SPEC.md §The task-economics arm — What was written again: `lost`, what the cache
// had held and lost, and `compacted`, the write after a compaction
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Rewrites {
    lost: u64,
    compacted: u64,
}

impl Rewrites {
    fn add(&mut self, o: Rewrites) {
        self.lost += o.lost;
        self.compacted += o.compacted;
    }
}

// spec: drift-kit/SPEC.md §The task-economics arm — the two counts as both the log and the stdout row
// carry them, `n/a` in a fed row
fn rewrites_text(r: Option<Rewrites>) -> String {
    match r {
        Some(r) => format!(" cwre={} cwcp={}", r.lost, r.compacted),
        None => " cwre=n/a cwcp=n/a".to_string(),
    }
}

// spec: drift-kit/SPEC.md §The task-economics arm — What was written again: one transcript's writes
// split request by request, each billed to the model that wrote. A message whose usage counts nothing
// is no request, or the one after it would be measured against an empty cache.
fn rewrites(requests: Vec<se::Request>, compactions: &[Compaction]) -> Vec<(String, Rewrites)> {
    let mut prev: Option<se::Request> = None;
    let mut out = Vec::new();
    for r in requests.into_iter().filter(|r| r.tokens != Tokens::default()) {
        let write = r.tokens.cache_write();
        let since = prev.as_ref().map(|p| p.line);
        let compacted = compactions.iter().any(|c| c.line < r.line && since.map_or(true, |p| c.line > p));
        let split = match &prev {
            _ if compacted => Rewrites { compacted: write, lost: 0 },
            Some(p) => {
                let held = p.tokens.cache_read + p.tokens.cache_write();
                Rewrites { lost: write.min(held.saturating_sub(r.tokens.cache_read)), compacted: 0 }
            }
            None => Rewrites::default(),
        };
        out.push((r.model.clone(), split));
        prev = Some(r);
    }
    out
}

fn fold(row: &mut Row) {
    for t in &row.transcripts {
        let Ok(b) = std::fs::read(t) else {
            continue;
        };
        let body = String::from_utf8_lossy(&b);
        let requests = se::requests(&body);
        let (usage, day) = se::usage_dated(&requests);
        if day.as_deref() > row.day.as_deref() {
            row.day = day;
        }
        for (model, tokens) in usage {
            match row.models.iter_mut().find(|(m, ..)| *m == model) {
                Some((_, sum, _)) => sum.add(tokens),
                None => row.models.push((model, tokens, Rewrites::default())),
            }
        }
        for (model, split) in rewrites(requests, &compactions(&body)) {
            if let Some((.., sum)) = row.models.iter_mut().find(|(m, ..)| *m == model) {
                sum.add(split);
            }
        }
    }
}

// spec: drift-kit/SPEC.md §The task-economics arm — one line of the usage source: the date, the key,
// the model, the four totals, then the known parts of the write and the cost, each optional
#[derive(Clone, Debug, PartialEq)]
struct Fed {
    day: String,
    key: String,
    model: String,
    tokens: Tokens,
    cost: Given,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Given {
    Absent,
    Na,
    Usd { usd: f64, bound: bool },
}

fn usd(text: &str) -> Option<f64> {
    let plain = text.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    text.parse().ok().filter(|c: &f64| plain && c.is_finite())
}

fn given(text: &str) -> Option<Given> {
    if text == "n/a" {
        return Some(Given::Na);
    }
    let bare = text.strip_prefix(se::BOUND);
    let bound = bare.is_some();
    usd(bare.unwrap_or(text)).map(|usd| Given::Usd { usd, bound })
}

fn fed_line(line: &str) -> Option<Fed> {
    let mut f = line.split_whitespace().peekable();
    let day = f.next().filter(|d| super::kpi::is_iso_day(d))?;
    let (key, model) = (f.next()?, f.next()?);
    let count = |v: &str| v.bytes().all(|b| b.is_ascii_digit()).then(|| v.parse::<u64>().ok()).flatten();
    let mut total = |name: &str| f.next()?.strip_prefix(name).and_then(count);
    let (input, output, cache_read, write) = (total("in=")?, total("out=")?, total("cr=")?, total("cw=")?);
    let mut part = |name: &str| match f.peek().and_then(|w| w.strip_prefix(name)) {
        Some(v) => {
            f.next();
            count(v)
        }
        None => Some(0),
    };
    let (write_5m, write_1h) = (part("cw5m=")?, part("cw1h=")?);
    let write_unsplit = write.checked_sub(write_5m)?.checked_sub(write_1h)?;
    let cost = match f.next() {
        Some(w) => given(w.strip_prefix("cost=")?)?,
        None => Given::Absent,
    };
    if f.next().is_some() {
        return None;
    }
    Some(Fed {
        day: day.to_string(),
        key: key.to_string(),
        model: model.to_string(),
        tokens: Tokens {
            input,
            output,
            cache_read,
            write_5m,
            write_1h,
            write_unsplit,
        },
        cost,
    })
}

// spec: drift-kit/SPEC.md §The task-economics arm — a fed row: the lines of one `(key, model)` pair
// summed, dated by the latest, in first-appearance order
struct FedRow {
    sum: Fed,
    lines: usize,
}

fn fed_rows(stdout: &str) -> (Vec<FedRow>, usize) {
    let (mut rows, mut malformed): (Vec<FedRow>, usize) = (Vec::new(), 0);
    for line in stdout.lines() {
        let Some(fed) = fed_line(line) else {
            malformed += 1;
            continue;
        };
        match rows.iter_mut().find(|r| r.sum.key == fed.key && r.sum.model == fed.model) {
            Some(r) => {
                r.lines += 1;
                r.sum.tokens.add(fed.tokens);
                r.sum.cost = joined_cost(r.sum.cost, fed.cost);
                r.sum.day = std::mem::take(&mut r.sum.day).max(fed.day);
            }
            None => rows.push(FedRow { sum: fed, lines: 1 }),
        }
    }
    (rows, malformed)
}

// spec: drift-kit/SPEC.md §The task-economics arm — a fed row: a figure beside a line with none is a
// lower bound, and a line with no cost at all leaves an unfigured row to the price table
fn joined_cost(a: Given, b: Given) -> Given {
    match (a, b) {
        (Given::Usd { usd: x, bound: p }, Given::Usd { usd: y, bound: q }) => Given::Usd {
            usd: x + y,
            bound: p || q,
        },
        (Given::Usd { usd, .. }, _) | (_, Given::Usd { usd, .. }) => Given::Usd { usd, bound: true },
        (Given::Na, Given::Na) => Given::Na,
        _ => Given::Absent,
    }
}

// spec: drift-kit/SPEC.md §The task-economics arm — the log: read once, each row replaced in place,
// written once
struct TaskLog {
    log: String,
    at: String,
    kept: Vec<String>,
    written: usize,
}

impl TaskLog {
    fn read(log: &str) -> Result<TaskLog, Fault> {
        Ok(TaskLog {
            log: log.to_string(),
            at: walk::capture_path(log),
            kept: se::kept_lines(log, "task-economics log")?,
            written: 0,
        })
    }

    fn put(&mut self, day: &str, key: &str, model: &str, t: Tokens, split: &str, cost: &str) {
        let line = format!(
            "{} {} {} in={} out={} cr={} cw={}{} cost={}",
            day,
            key,
            model,
            t.input,
            t.output,
            t.cache_read,
            t.cache_write(),
            split,
            cost
        );
        se::replace_in_place(&mut self.kept, &format!("{} {} in=", key, model), line);
        self.written += 1;
    }

    fn write(self) -> Result<String, Fault> {
        if self.written > 0 {
            if let Some(parent) = std::path::Path::new(&self.at).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut body = self.kept.join("\n");
            body.push('\n');
            super::rewrite::write_over(&self.at, body.as_bytes())
                .map_err(|e| Fault::tool(format!("cannot write {}: {}", self.log, e)))?;
        }
        Ok(format!("  logged: {} ({} row(s))\n", self.log, self.written))
    }
}

fn read_prices(price_table: &str) -> Prices {
    std::fs::read_to_string(price_table).map(|t| Prices::parse(&t)).unwrap_or_default()
}

const NO_ROW: &str = "no row written";
const NO_RANKING: &str = "nothing ranked";

// spec: drift-kit/SPEC.md §The task-economics arm — a consumer's source command, spawned with no
// shell: its stdout, or the notice naming its knob and what the run then leaves undone
fn source(what: &str, knob: &'static str, cmd: &[String], undone: &str) -> Result<String, String> {
    let (program, rest) = consumer_argv(knob, cmd);
    let why = match proc::run(&program, &rest) {
        Err(e) => format!("could not run: {}", spawn_cause(&e)),
        Ok(done) => match done.stdout() {
            Some(o) => return Ok(String::from_utf8_lossy(o).into_owned()),
            None => format!("exited {}", done.reported_code()),
        },
    };
    Err(format!("task-economics: the {} {} ({}) {} — {}\n", what, knob, cmd[0], why, undone))
}

// spec: drift-kit/SPEC.md §The task-economics arm — the join of the key source's agents to their
// transcripts, one row per key
struct Join {
    rows: Vec<(String, Row)>,
    malformed: usize,
    twice: usize,
    unresolved: usize,
    no_meta: bool,
    attributed: HashSet<String>,
    scan: crate::sessions::Scan,
}

fn join(cmd: &[String], undone: &str) -> Result<Result<Join, String>, Fault> {
    if cmd.is_empty() {
        return Ok(Err(format!(
            "task-economics: {} is empty — no key source, nothing to read\n  help: set {} to a command \
             printing `<agent-id> <key>` lines.\n",
            KEY_CMD, KEY_CMD
        )));
    }
    let inputs = se::inputs()?;
    let dir = crate::sessions::sessions_dir(&inputs);
    if !std::path::Path::new(&dir).is_dir() {
        return Ok(Err(format!("task-economics: no sessions dir {} — set DRIFT_KIT_SESSIONS_DIR\n", dir)));
    }
    let keys = match source("key source", KEY_CMD, cmd, undone) {
        Ok(stdout) => keys(&stdout),
        Err(notice) => return Ok(Err(notice)),
    };

    let subs = se::subagent_dirs(&dir);
    let scan = crate::sessions::every_transcript(&inputs);
    let mut anchors: HashMap<String, String> = HashMap::new();
    let mut rows: Vec<(String, Row)> = Vec::new();
    let mut unresolved = 0usize;
    for (id, key) in &keys.order {
        let Some(t) = subs.iter().find_map(|s| se::agent_transcript(s, id)) else {
            unresolved += 1;
            continue;
        };
        anchors.insert(scan.kept(&t).to_string(), key.clone());
        if !rows.iter().any(|(k, _)| k == key) {
            rows.push((key.clone(), Row::default()));
        }
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — the row: a named agent's subtree folds in,
    // stopping at the nearest anchor
    let walk = se::ParentWalk::read(&dir);
    let mut attributed: HashSet<String> = HashSet::new();
    for f in scan.transcripts.iter().filter(|t| super::context_census::is_agent(t)) {
        let Some(anchor) = walk.nearest(f, |t| anchors.contains_key(scan.kept(t))) else {
            continue;
        };
        let key = &anchors[scan.kept(&anchor)];
        if let Some((_, row)) = rows.iter_mut().find(|(k, _)| k == key) {
            row.transcripts.push(f.clone());
        }
        attributed.insert(f.clone());
    }
    Ok(Ok(Join {
        rows,
        malformed: keys.malformed,
        twice: keys.twice,
        unresolved,
        no_meta: walk.no_meta(),
        attributed,
        scan,
    }))
}

impl Join {
    fn counts(&self) -> String {
        let mut out = String::new();
        if self.malformed > 0 {
            out.push_str(&format!(
                "  {} key-source line(s) not `<agent-id> <key>` (skipped)\n",
                self.malformed
            ));
        }
        if self.twice > 0 {
            out.push_str(&format!(
                "  {} agent id(s) named under two keys take no row — never guessed\n",
                self.twice
            ));
        }
        if self.unresolved > 0 {
            out.push_str(&format!(
                "  {} agent id(s) resolved no transcript take no row — never guessed\n",
                self.unresolved
            ));
        }
        if self.no_meta {
            out.push_str(
                "  no dispatch-attribution records beside the transcripts — no nested transcript \
                 folds into a row this run (degraded, not failed)\n",
            );
        }
        out
    }

    fn sessions(&self, task: &str) -> Vec<(String, String)> {
        self.rows
            .iter()
            .filter(|(k, _)| k == task)
            .flat_map(|(_, r)| r.transcripts.iter().map(|t| (t.clone(), task.to_string())))
            .collect()
    }
}

// spec: drift-kit/SPEC.md §The task-economics arm — the measured run: the join's rows, their usage
// read off the transcripts and priced from the table
fn measured(join: &mut Join, prices: &Prices, price_table: &str, log: &str) -> Result<String, Fault> {
    let today = super::kpi::today_iso();
    let mut out = format!("task-economics: {}\n", today);
    out.push_str(&se::price_notices(prices, price_table));
    let mut to = TaskLog::read(log)?;
    let (mut run_dated, mut incomplete) = (0usize, se::Incomplete::default());
    for (key, row) in join.rows.iter_mut() {
        fold(row);
        if row.models.is_empty() {
            out.push_str(&format!("  {}: no assistant-turn usage found (skipped)\n", key));
            continue;
        }
        let day = row.day.clone().unwrap_or_else(|| today.clone());
        for (model, t, split) in &row.models {
            let cell = prices.cell(model, *t, &day);
            incomplete.note(&cell);
            let split = rewrites_text(Some(*split));
            run_dated += usize::from(row.day.is_none());
            out.push_str(&format!(
                "  {} {} transcript(s) [{}]: {}\n",
                key,
                row.transcripts.len(),
                model,
                se::fields_text(*t, &split, &cell.cost_text(), &cell.wt_text())
            ));
            to.put(&day, key, model, *t, &split, &cell.cost_text());
        }
    }

    out.push_str(&join.counts());
    let unkeyed = join.scan.transcripts.iter().filter(|f| !join.attributed.contains(*f)).count();
    if unkeyed > 0 {
        out.push_str(&format!(
            "  {} transcript(s) in the sessions dir reach no named agent, a lead's own among them, so \
             they bill to no row — an upper bound on the under-count, not an attribution\n",
            unkeyed
        ));
    }
    out.extend(join.scan.left_out().map(|l| format!("  {}\n", l)));
    if run_dated > 0 {
        out.push_str(&format!(
            "  {} row(s) dated by the run — no timestamped usage-bearing turn in their transcripts\n",
            run_dated
        ));
    }
    out.push_str(&incomplete.caveat());
    out.push_str(&to.write()?);
    Ok(out)
}

// spec: drift-kit/SPEC.md §The task-economics arm — the fed run: the usage source's rows, a given
// cost standing and the weighted reading always the table's
fn fed(stdout: &str, program: &str, prices: &Prices, price_table: &str, log: &str) -> Result<String, Fault> {
    let (rows, malformed) = fed_rows(stdout);
    let mut body = String::new();
    let mut to = TaskLog::read(log)?;
    let (mut priced, mut given) = (se::Incomplete::default(), se::Incomplete::default());
    let mut table_read = false;
    let split = rewrites_text(None);
    for FedRow { sum, lines } in &rows {
        let table = prices.cell(&sum.model, sum.tokens, &sum.day);
        let cost = match sum.cost {
            Given::Absent => {
                table_read = true;
                priced.note(&table);
                table
            }
            Given::Na | Given::Usd { .. } => {
                let (usd, bound) = match sum.cost {
                    Given::Usd { usd, bound } => (Some(usd), bound),
                    _ => (None, false),
                };
                let cell = se::Cell { cost: usd, wt: None, bound };
                given.note(&cell);
                cell
            }
        }
        .cost_text();
        body.push_str(&format!(
            "  {} {} source line(s) [{}]: {}\n",
            sum.key,
            lines,
            sum.model,
            se::fields_text(sum.tokens, &split, &cost, &table.wt_text())
        ));
        to.put(&sum.day, &sum.key, &sum.model, sum.tokens, &split, &cost);
    }

    let mut out = format!(
        "task-economics: {}\n  usage source: {} ({}) — no transcript read\n",
        super::kpi::today_iso(),
        USAGE_CMD,
        program
    );
    if table_read {
        out.push_str(&se::price_notices(prices, price_table));
    }
    out.push_str(&body);
    if malformed > 0 {
        out.push_str(&format!(
            "  {} usage-source line(s) off the line grammar, or with write parts above cw= (skipped)\n",
            malformed
        ));
    }
    out.push_str(&priced.caveat());
    if given.na > 0 {
        out.push_str(&format!("  {} cost cell(s) n/a as the usage source gave them\n", given.na));
    }
    if given.bound > 0 {
        out.push_str(&format!(
            "  {} cost cell(s) a lower bound ({}) — the usage source gave a bound, or no cost for some \
             line\n",
            given.bound,
            se::BOUND
        ));
    }
    out.push_str(&to.write()?);
    Ok(out)
}

// spec: drift-kit/SPEC.md §The item limits — the ordinary run first where a cost limit is bound, since
// its log is what the cost reading sums; a run with no item source to read measures nothing
fn limits(consult: bool) -> Result<String, Fault> {
    let limits = Limits::read()?;
    if limits.off() {
        return Ok("item-limits: off\n".to_string());
    }
    let cmd = walk::knob_array(item_limits::EVENTS_CMD).map_err(Fault::refused)?;
    if cmd.is_empty() {
        return Ok(format!(
            "task-economics: {} is empty — no item source, no item read\n  help: set {} to a command printing \
             each item's `open`, `task` and `round` lines.\n",
            item_limits::EVENTS_CMD,
            item_limits::EVENTS_CMD
        ));
    }
    let ordinary = if limits.reads_cost() { report(None)? } else { String::new() };
    let read = match source("item source", item_limits::EVENTS_CMD, &cmd, "no item read") {
        Ok(stdout) => item_limits::report(&stdout, &limits, consult),
        Err(notice) => Ok(notice),
    };
    item_limits::after(ordinary, read)
}

fn report(task: Option<&str>) -> Result<String, Fault> {
    let usage_cmd = walk::knob_array(USAGE_CMD).map_err(Fault::refused)?;
    let key_cmd = walk::knob_array(KEY_CMD).map_err(Fault::refused)?;
    let log = knob("DRIFT_KIT_TASK_ECONOMICS_LOG")?;
    let price_table = knob("DRIFT_KIT_PRICE_TABLE")?;
    let ranking = match task {
        Some(t) => Some((t, Ranking::knobs()?, knob("DRIFT_KIT_MANUAL_OPS_TASK_LOG")?)),
        None => None,
    };
    if usage_cmd.is_empty() && key_cmd.is_empty() {
        return Ok(format!(
            "task-economics: {} and {} are both empty — no source, nothing to read\n  help: set {} to a \
             command printing `<agent-id> <key>` lines, or {} to one printing each task's usage.\n",
            KEY_CMD, USAGE_CMD, KEY_CMD, USAGE_CMD
        ));
    }

    let (mut out, joined) = if usage_cmd.is_empty() {
        let mut join = match join(&key_cmd, NO_ROW)? {
            Ok(j) => j,
            Err(notice) => return Ok(notice),
        };
        let out = measured(&mut join, &read_prices(&price_table), &price_table, &log)?;
        (out, Ok(join))
    } else {
        let stdout = match source("usage source", USAGE_CMD, &usage_cmd, NO_ROW) {
            Ok(o) => o,
            Err(notice) => return Ok(notice),
        };
        let mut out = fed(&stdout, &usage_cmd[0], &read_prices(&price_table), &price_table, &log)?;
        if ranking.is_none() {
            return Ok(out);
        }
        let joined = join(&key_cmd, NO_RANKING)?;
        if let Ok(j) = &joined {
            out.push_str(&j.counts());
        }
        (out, joined)
    };
    if let Some((task, ranking, mlog)) = ranking {
        out.push_str(&match joined {
            Ok(j) => ranking.logged(task, &Count::attributed(&j.sessions(task)), &mlog, false)?,
            Err(notice) => notice,
        });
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

    // spec: drift-kit/SPEC.md §The task-economics arm — an absent log starts empty, and one that cannot
    // be read refuses the run with its bytes left as they were
    #[test]
    fn a_log_that_cannot_be_read_is_refused_and_kept() {
        let _g = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-task-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot create the scratch dir");
        let log = walk::child(&dir, "log").display().to_string();
        let t = Tokens { input: 1, ..Tokens::default() };
        let mut to = TaskLog::read(&log).unwrap_or_else(|f| panic!("{}", f.message));
        to.put("2026-01-02", "t1", "m", t, &rewrites_text(None), "1");
        to.write().unwrap_or_else(|f| panic!("{}", f.message));
        assert_eq!(TaskLog::read(&log).map(|l| l.kept.len()).ok(), Some(1));
        std::fs::write(&log, [0xffu8, b'\n']).expect("cannot write the scratch log");
        assert_eq!(TaskLog::read(&log).err().map(|f| f.status()), Some(3));
        assert_eq!(std::fs::read(&log).expect("kept"), vec![0xffu8, b'\n']);
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — the date is the latest timestamped
    // usage-bearing line's day, a repeated id's later line included and a line with no usage never
    // dating the row
    #[test]
    fn the_usage_read_carries_the_latest_day() {
        let body = "{\"type\":\"assistant\",\"timestamp\":\"2026-01-02T10:00:00Z\",\"message\":{\"id\":\"a\",\
                    \"model\":\"m\",\"usage\":{\"input_tokens\":1}}}\n\
                    {\"type\":\"assistant\",\"timestamp\":\"2026-01-05T10:00:00Z\",\"message\":{\"id\":\"b\",\
                    \"model\":\"m\",\"usage\":{\"input_tokens\":2}}}\n\
                    {\"type\":\"user\",\"timestamp\":\"2026-02-01T10:00:00Z\"}\n";
        let read = |body: &str| se::usage_dated(&se::requests(body));
        let (usage, day) = read(body);
        assert_eq!(day.as_deref(), Some("2026-01-05"));
        assert_eq!(usage[0].1.input, 3);
        let again = "{\"type\":\"assistant\",\"timestamp\":\"2026-01-06T10:00:00Z\",\"message\":{\"id\":\"b\",\
                     \"model\":\"m\",\"usage\":{\"input_tokens\":2}}}\n";
        let (usage, day) = read(&format!("{}{}", body, again));
        assert_eq!((usage[0].1.input, day.as_deref()), (3, Some("2026-01-06")));
    }

    const BOUNDARY: &str = "{\"type\":\"system\",\"subtype\":\"compact_boundary\"}";

    fn turn(id: &str, model: &str, read: u64, write: u64) -> String {
        format!(
            "{{\"type\":\"assistant\",\"message\":{{\"id\":\"{}\",\"model\":\"{}\",\"usage\":{{\"input_tokens\":{},\
             \"cache_read_input_tokens\":{},\"cache_creation_input_tokens\":{}}}}}}}",
            id,
            model,
            u64::from(read + write > 0),
            read,
            write
        )
    }

    fn read(lines: &[String]) -> Vec<(String, Rewrites)> {
        let body = lines.join("\n");
        rewrites(se::requests(&body), &compactions(&body))
    }

    fn split(lines: &[String]) -> Vec<(u64, u64)> {
        read(lines).iter().map(|(_, r)| (r.lost, r.compacted)).collect()
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — What was written again: the lesser of a request's
    // write and what the request before it held less what this one read, never below zero
    #[test]
    fn a_write_the_cache_would_have_served_counts_as_lost() {
        let first = turn("a", "m", 100, 50);
        for (what, read, write, want) in [
            ("reads all of the previous one", 150, 20, 0),
            ("reads part of it", 100, 70, 50),
            ("a shortfall above the write", 0, 70, 70),
            ("a read above the previous total", 900, 20, 0),
        ] {
            assert_eq!(split(&[first.clone(), turn("b", "m", read, write)]), [(0, 0), (want, 0)], "{}", what);
        }
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — What was written again: the whole write of the
    // first request after a compaction stands apart, and the one after it is measured against it
    #[test]
    fn the_first_write_after_a_compaction_stands_apart() {
        let cut = BOUNDARY.to_string();
        let (a, b, c) = (turn("a", "m", 0, 100), turn("b", "m", 10, 60), turn("c", "m", 40, 45));
        assert_eq!(split(&[a.clone(), cut.clone(), b.clone(), c]), [(0, 0), (0, 60), (30, 0)]);
        assert_eq!(split(&[a.clone(), cut.clone(), cut.clone(), b.clone()]), [(0, 0), (0, 60)]);
        assert_eq!(split(&[cut.clone(), a.clone(), b.clone()]), [(0, 100), (60, 0)]);
        assert_eq!(split(&[a, b, cut]), [(0, 0), (60, 0)]);
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — What was written again: a message whose usage
    // counts nothing is no request, before or after a compaction
    #[test]
    fn a_message_that_counts_nothing_is_no_request() {
        let (a, none, b) = (turn("a", "m", 0, 100), turn("z", "<synthetic>", 0, 0), turn("b", "m", 40, 70));
        assert_eq!(split(&[a.clone(), none.clone(), b.clone()]), [(0, 0), (60, 0)]);
        assert_eq!(split(&[a, BOUNDARY.to_string(), none, b]), [(0, 0), (0, 70)]);
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — What was written again: a request is one message
    // id at its first record's place with its last record's usage, and the model that wrote is billed
    #[test]
    fn a_repeated_id_takes_its_last_usage_and_the_later_model_is_billed() {
        let lines = [turn("a", "m", 0, 1), turn("a", "m", 0, 100), turn("b", "m", 20, 5), turn("b", "n", 20, 90)];
        let got = read(&lines);
        let want = |m: &str, lost| (m.to_string(), Rewrites { lost, compacted: 0 });
        assert_eq!(got, [want("m", 0), want("n", 80)]);
        let straddled = [turn("a", "m", 0, 100), turn("b", "m", 0, 9), BOUNDARY.to_string(), turn("b", "m", 0, 70)];
        assert_eq!(split(&straddled), [(0, 0), (70, 0)]);
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — the row: the counts summed per transcript and
    // model, each transcript's first request measured against nothing before it
    #[test]
    fn a_row_sums_the_two_counts_over_its_transcripts() {
        let dir = crate::scratch::temp(format!("cw-task-fold-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot create the scratch dir");
        let mut row = Row::default();
        for (name, lines) in [
            ("x", vec![turn("a", "m", 0, 100), turn("b", "m", 0, 30), turn("c", "n", 0, 9)]),
            ("y", vec![turn("a", "m", 0, 100), BOUNDARY.to_string(), turn("b", "m", 0, 40), turn("c", "m", 38, 5)]),
        ] {
            let at = walk::child(&dir, name);
            std::fs::write(&at, lines.join("\n")).expect("cannot write the scratch transcript");
            row.transcripts.push(at.display().to_string());
        }
        fold(&mut row);
        let got: Vec<(&str, u64, Rewrites)> = row.models.iter().map(|(m, t, r)| (m.as_str(), t.cache_write(), *r)).collect();
        assert_eq!(got, [("m", 275, Rewrites { lost: 32, compacted: 40 }), ("n", 9, Rewrites { lost: 9, compacted: 0 })]);
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — the log: a line from before the two counts is
    // replaced in place by its key and model, and one not measured again stays as it is
    #[test]
    fn a_line_without_the_two_counts_is_replaced_or_kept_as_any_other() {
        let _g = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-task-log-old-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot create the scratch dir");
        let log = walk::child(&dir, "log").display().to_string();
        let old = |key: &str| format!("2026-01-01 {} m in=1 out=2 cr=3 cw=4 cost=5.0000", key);
        std::fs::write(&log, format!("{}\n{}\n", old("t1"), old("t2"))).expect("cannot write the scratch log");
        let t = Tokens { input: 1, output: 2, cache_read: 3, write_5m: 4, ..Tokens::default() };
        let mut to = TaskLog::read(&log).unwrap_or_else(|f| panic!("{}", f.message));
        to.put("2026-01-02", "t1", "m", t, &rewrites_text(Some(Rewrites { lost: 1, compacted: 2 })), "5.0000");
        to.put("2026-01-02", "t3", "m", t, &rewrites_text(None), "5.0000");
        to.write().unwrap_or_else(|f| panic!("{}", f.message));
        assert_eq!(
            std::fs::read_to_string(&log).expect("written"),
            format!(
                "2026-01-02 t1 m in=1 out=2 cr=3 cw=4 cwre=1 cwcp=2 cost=5.0000\n{}\n\
                 2026-01-02 t3 m in=1 out=2 cr=3 cw=4 cwre=n/a cwcp=n/a cost=5.0000\n",
                old("t2")
            )
        );
    }

    fn usd(usd: f64, bound: bool) -> Given {
        Given::Usd { usd, bound }
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — the usage source's line: the optional fields in
    // their order, the write's remainder unsplit, and every other shape no line
    #[test]
    fn a_fed_line_reads_its_optional_fields_in_order() {
        let read = |tail: &str| fed_line(&format!("2026-01-02 t1 m in=1 out=2 cr=3 cw=10{}", tail));
        let split = |t: Tokens| (t.write_5m, t.write_1h, t.write_unsplit);
        let bare = read("").expect("the bare line was refused");
        assert_eq!((bare.day.as_str(), bare.key.as_str(), bare.model.as_str()), ("2026-01-02", "t1", "m"));
        assert_eq!((bare.tokens.input, bare.tokens.output, bare.tokens.cache_read), (1, 2, 3));
        assert_eq!((split(bare.tokens), bare.cost), ((0, 0, 10), Given::Absent));
        let full = read(" cw5m=4 cw1h=5 cost=1.5").expect("the full line was refused");
        assert_eq!((split(full.tokens), full.cost), ((4, 5, 1), usd(1.5, false)));
        assert_eq!(split(read(" cw1h=10").expect("one part was refused").tokens), (0, 10, 0));
        assert_eq!(read(" cost=≥2").map(|f| f.cost), Some(usd(2.0, true)));
        assert_eq!(read(" cost=n/a").map(|f| f.cost), Some(Given::Na));
        for bad in [
            " cw5m=6 cw1h=5",
            " cw1h=1 cw5m=1",
            " cost=1 cw5m=1",
            " cw5m=x",
            " cw5m=1 cw5m=1",
            " cost=",
            " cost=-1",
            " cost=nan",
            " cost=≥n/a",
            " cost=1 more",
        ] {
            assert_eq!(read(bad), None, "{}", bad);
        }
        for bad in ["", "2026-02-30 t m in=1 out=1 cr=1 cw=1", "2026-01-02 t m in=1 out=1 cw=1 cr=1", "2026-01-02 t m in=1 out=1 cr=1"] {
            assert_eq!(fed_line(bad), None, "{}", bad);
        }
    }

    // spec: drift-kit/SPEC.md §The task-economics arm — a fed row: the sum, the latest date, and the
    // cost by which of the pair's lines give one, in either line order
    #[test]
    fn a_fed_row_sums_its_lines_and_joins_their_costs() {
        let (rows, malformed) = fed_rows(
            "2026-01-05 t m in=1 out=1 cr=1 cw=1 cost=1\nnot a line\n2026-01-03 t m in=2 out=2 cr=2 cw=2\n\
             2026-01-01 t n in=1 out=1 cr=1 cw=1\n",
        );
        assert_eq!((rows.len(), malformed), (2, 1));
        assert_eq!((rows[0].sum.day.as_str(), rows[0].sum.tokens.input, rows[0].lines), ("2026-01-05", 3, 2));
        assert_eq!(rows[0].sum.cost, usd(1.0, true));
        for (a, b, want) in [
            (usd(1.0, false), usd(2.0, false), usd(3.0, false)),
            (usd(1.0, true), usd(2.0, false), usd(3.0, true)),
            (usd(1.0, false), Given::Na, usd(1.0, true)),
            (Given::Na, Given::Na, Given::Na),
            (Given::Na, Given::Absent, Given::Absent),
        ] {
            assert_eq!((joined_cost(a, b), joined_cost(b, a)), (want, want));
        }
    }
}
