// spec: drift-kit/SPEC.md §The manual-operation meter — the operations repeated by hand, ranked, over
// the transcripts the stage-economics meter attributes to an iteration or the ones `--session` names.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads consumer knobs,
// and `Arm::Emit` because exit is always 0 bar a usage error, so no `1` is load-bearing.
use super::compaction_census::Read;
use super::period::{self, Period};
use crate::exit::Fault;
use crate::hook::binding::{COMMAND, EDIT_TOOLS, TOOL_BASH, TOOL_POWERSHELL, TOOL_USE_BLOCK, RECORD_TIME, WORKING_DIR};
use std::collections::{BTreeSet, HashMap, HashSet};

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_STATE_FILE",
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_SUPERVISION_LABEL",
    "DRIFT_KIT_FANOUT_SUFFIX",
    "DRIFT_KIT_METRIC_DIR",
    "DRIFT_KIT_MANUAL_OPS_LOG",
    "DRIFT_KIT_MANUAL_OPS_IGNORE",
    "DRIFT_KIT_MANUAL_OPS_TOP",
];

pub const USAGE: &str = "usage: --emit manual-ops [iteration]\n       \
                         --emit manual-ops --session <transcript.jsonl | session8> [--since <date>]\n  \
                         bare: the iteration the last stamp in DRIFT_KIT_STATE_FILE names\n  \
                         --session: a transcript alone, or a session with its agents' transcripts; it writes no log\n  \
                         --since: the calls from this UTC day on, YYYY-MM-DD";

const NAME: &str = "manual-ops";

const SESSION: &str = "--session";

// spec: drift-kit/SPEC.md §The manual-operation meter — the harness's transcript vocabulary: its
// shell tools, and the file-writing tools of the binding's one roster
const SHELL_TOOLS: &[&str] = &[TOOL_BASH, TOOL_POWERSHELL];

const OUTSIDE: &str = "(outside)";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
enum Kind {
    Shell,
    Edit,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Shell => "shell",
            Kind::Edit => "edit",
        }
    }
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the operations: the repository's work trees,
// the one the arm runs in first; a path in none of them is never printed
#[derive(Default)]
struct Trees(Vec<String>);

impl Trees {
    fn here() -> Trees {
        let Some(top) = crate::walk::toplevel_opt().ok().flatten() else {
            return Trees::default();
        };
        let listed = crate::guard::git::ask(&top, &["worktree", "list", "--porcelain"]).unwrap_or_default();
        Trees::of(&top, &listed)
    }

    fn of(top: &str, listed: &str) -> Trees {
        let linked = listed.lines().filter_map(|l| l.strip_prefix("worktree "));
        Trees(std::iter::once(top).chain(linked).map(crate::walk::normalize_abs).collect())
    }

    fn hold(&self, dir: &str) -> bool {
        self.0.iter().any(|t| crate::walk::at_or_under(t, dir))
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — an edit's key: its path relative to the
    // line's cwd where that lies in a work tree, else to the first work tree holding it
    fn key(&self, path: &str, cwd: Option<&str>) -> String {
        let base = cwd.or(self.0.first().map(String::as_str)).unwrap_or("");
        let abs = crate::walk::abs_against(base, path);
        let within = |root: &str| crate::walk::rel_under(root, &abs).map(|rel| rel.replace('\\', "/"));
        if let Some((cwd, rel)) = cwd.map(crate::walk::normalize_abs).and_then(|c| within(&c).map(|rel| (c, rel))) {
            if self.hold(&cwd) || crate::walk::canonicalize(&cwd).is_some_and(|real| self.hold(&real)) {
                return rel;
            }
        }
        self.0.iter().find_map(|t| within(t)).unwrap_or_else(|| OUTSIDE.to_string())
    }
}

type Key = (Kind, String);

// spec: drift-kit/SPEC.md §The manual-operation meter — the operations: one `tool_use` block on an
// assistant line is one call, a block id repeated across a streaming transcript counted once; each
// beside the day of its record, none where the record carries no readable time
fn calls(body: &str, trees: &Trees) -> Vec<(Key, Option<String>)> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for line in body.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v.get("type").and_then(|t| t.as_str()) != Some("assistant") {
            continue;
        }
        let cwd = v.get(WORKING_DIR).and_then(|c| c.as_str()).filter(|c| !c.is_empty());
        let day = period::day(v.get(RECORD_TIME).and_then(|t| t.as_str()));
        let Some(blocks) = v.pointer("/message/content").and_then(|c| c.as_array()) else {
            continue;
        };
        for b in blocks {
            if b.get("type").and_then(|t| t.as_str()) != Some(TOOL_USE_BLOCK) {
                continue;
            }
            if let Some(id) = b.get("id").and_then(|i| i.as_str()) {
                if !seen.insert(id.to_string()) {
                    continue;
                }
            }
            let name = b.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let field = |k: &str| b.pointer(&format!("/input/{}", k)).and_then(|x| x.as_str());
            let call = if SHELL_TOOLS.contains(&name) {
                let cmd = field(COMMAND).unwrap_or("");
                let key = if name == TOOL_POWERSHELL {
                    super::scan_prompts::powershell_key(cmd)
                } else {
                    super::scan_prompts::ranking_key(cmd)
                };
                (!key.is_empty()).then_some((Kind::Shell, key))
            } else if let Some((_, f)) = EDIT_TOOLS.iter().find(|(t, _)| *t == name) {
                field(f)
                    .filter(|p| !p.is_empty())
                    .map(|p| (Kind::Edit, trees.key(p, cwd)))
            } else {
                None
            };
            out.extend(call.map(|c| (c, day.clone())));
        }
    }
    out
}

#[derive(Default)]
struct Tally {
    calls: u64,
    sessions: BTreeSet<String>,
    rows: BTreeSet<String>,
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the ranking: ignored keys dropped, then
// calls descending, sessions descending, key ascending, the first `top` kept
fn ranked(
    tally: &HashMap<Key, Tally>,
    ignore: &[String],
    top: usize,
) -> Vec<Key> {
    let mut keys: Vec<&Key> =
        tally.keys().filter(|(_, k)| !ignore.contains(k)).collect();
    keys.sort_by(|a, b| {
        let (ta, tb) = (&tally[*a], &tally[*b]);
        tb.calls
            .cmp(&ta.calls)
            .then(tb.sessions.len().cmp(&ta.sessions.len()))
            .then(a.1.cmp(&b.1))
            .then(a.0.cmp(&b.0))
    });
    keys.into_iter().take(top).cloned().collect()
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the log: the iteration's lines replaced
// where they stand, a new iteration's appended
fn rewritten(kept: &[String], iteration: &str, fresh: &[String]) -> Vec<String> {
    let mine = |l: &str| l.split(' ').next() == Some(iteration);
    let kept: Vec<&String> = kept.iter().filter(|l| !l.is_empty()).collect();
    let mut out: Vec<String> = Vec::new();
    let mut placed = false;
    for l in kept {
        if mine(l) {
            if !placed {
                out.extend(fresh.iter().cloned());
                placed = true;
            }
        } else {
            out.push(l.clone());
        }
    }
    if !placed {
        out.extend(fresh.iter().cloned());
    }
    out
}

fn iterations_ranked(log: &[String], kind: Kind, key: &str) -> usize {
    log.iter()
        .filter_map(|l| {
            let mut f = l.splitn(3, ' ');
            let (it, k, rest) = (f.next()?, f.next()?, f.next()?);
            (k == kind.name() && rest == key).then_some(it)
        })
        .collect::<HashSet<&str>>()
        .len()
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the bare operand's iteration: the last data
// line of the live state file
fn last_stamped(state_file: &str) -> Option<String> {
    let text = std::fs::read_to_string(state_file).ok()?;
    text.lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty() && !l.starts_with('#') && *l != "---")
        .and_then(|l| l.split_whitespace().next())
        .map(str::to_string)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let usage = |why: String| Fault::usage(format!("{}: {}\n{}", NAME, why, USAGE));
    if let Some((word, period)) = named(args).map_err(usage)? {
        return ranked_by_name(&word, &period);
    }
    let given = super::file_survey::positionals(args, "iteration")
        .map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    if given.len() > 1 {
        return Err(Fault::usage(USAGE));
    }
    // spec: drift-kit/SPEC.md §The manual-operation meter — a file is no iteration name, and a word
    // after `--` is one whatever the disk holds
    if let Some(file) = given.first().filter(|g| args[0] != "--" && std::path::Path::new(g).is_file()) {
        return Err(usage(format!(
            "'{0}' is a file, not an iteration — rank a transcript with {1} {0}, or pass an iteration of that name after \"--\"",
            file, SESSION
        )));
    }
    let state_file = crate::walk::knob_scalar("DRIFT_KIT_STATE_FILE").map_err(Fault::refused)?;
    let log = crate::walk::knob_scalar("DRIFT_KIT_MANUAL_OPS_LOG").map_err(Fault::refused)?;
    let ranking = Ranking::knobs()?;

    let Some(iteration) = given.first().cloned().or_else(|| last_stamped(&state_file)) else {
        return Ok(format!(
            "manual-ops: no stamp in {} names an iteration — nothing to read\n  help: pass an \
             iteration, or set DRIFT_KIT_STATE_FILE to the WORKFLOW-STATE path carrying the stage \
             stamps.\n",
            state_file
        ));
    };
    let dir = crate::sessions::sessions_dir(&super::stage_economics::inputs()?);
    if !std::path::Path::new(&dir).is_dir() {
        return Ok(format!(
            "manual-ops: no sessions dir {} — set DRIFT_KIT_SESSIONS_DIR\n",
            dir
        ));
    }

    let sessions: Vec<(String, String)> = super::stage_economics::attribution()?
        .into_iter()
        .filter(|a| a.iterations.contains(&iteration))
        .map(|a| (a.transcript, a.row))
        .collect();
    ranking.logged(&iteration, &Count::attributed(&sessions), &log, true)
}

// spec: drift-kit/SPEC.md §The manual-operation meter — `--session`'s own grammar: one transcript or
// session8 and a period, and `None` where the arguments name an iteration
fn named(args: &[String]) -> Result<Option<(String, Period)>, String> {
    if args.first().is_some_and(|a| a == "--") || !args.iter().any(|a| a == SESSION || a == period::SINCE) {
        return Ok(None);
    }
    let (period, mut rest) = period::take(args, &[period::SINCE])?;
    let Some(at) = rest.iter().position(|a| a == SESSION) else {
        return Err(format!("{} reads with {} alone", period::SINCE, SESSION));
    };
    rest.remove(at);
    if rest.iter().any(|a| a == SESSION) {
        return Err(format!("{} given twice", SESSION));
    }
    if rest.get(at).map_or(true, |w| w.starts_with('-')) {
        return Err(format!("{} takes a transcript path or a session8", SESSION));
    }
    let word = rest.remove(at);
    match rest.first() {
        Some(other) => Err(format!("{} takes one operand, and no other beside it: '{}'", SESSION, other)),
        None => Ok(Some((word, period))),
    }
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the named sessions' ranking: the census's
// reader finds the transcripts, neither the state file nor the log is opened, and a file that holds no
// transcript record is never read as 0 calls
fn ranked_by_name(word: &str, period: &Period) -> Result<String, Fault> {
    let ranking = Ranking::knobs()?;
    let read = super::compaction_census::named(NAME, word)?.ok_or_else(|| {
        Fault::usage(format!("{}: '{}' is neither a transcript path nor a session8\n{}", NAME, word, USAGE))
    })?;
    let scan = match read {
        Read::Transcripts(scan, _) => scan,
        Read::Report(notice) => return Err(Fault::usage(notice)),
    };
    let (trees, mut count) = (Trees::here(), Count::default());
    for t in &scan.transcripts {
        count.add(t, "", &super::failure_census::body(t)?, &trees, period);
    }
    ranking.printed(word, &count, period)
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the count over the transcripts read: each
// key's calls, and apart from them the calls a period cannot place and the files holding no record
#[derive(Default)]
pub struct Count {
    tally: HashMap<Key, Tally>,
    calls: u64,
    transcripts: usize,
    undated: u64,
    blank: usize,
}

impl Count {
    // spec: drift-kit/SPEC.md §The manual-operation meter — the attributed transcripts, each
    // `(transcript, row)`; one that cannot be read is passed over
    pub fn attributed(sessions: &[(String, String)]) -> Count {
        let trees = Trees::here();
        let mut out = Count::default();
        for (transcript, row) in sessions {
            match std::fs::read(transcript) {
                Ok(b) => out.add(transcript, row, &String::from_utf8_lossy(&b), &trees, &Period::default()),
                Err(_) => out.transcripts += 1,
            }
        }
        out
    }

    fn add(&mut self, transcript: &str, row: &str, body: &str, trees: &Trees, period: &Period) {
        self.transcripts += 1;
        self.blank += usize::from(!crate::sessions::holds_record(body));
        for (key, day) in calls(body, trees) {
            match day {
                _ if period.is_open() => {}
                Some(day) if period.holds(&day) => {}
                Some(_) => continue,
                None => {
                    self.undated += 1;
                    continue;
                }
            }
            let t = self.tally.entry(key).or_default();
            t.calls += 1;
            t.sessions.insert(transcript.to_string());
            t.rows.insert(row.to_string());
            self.calls += 1;
        }
    }

    fn head(&self, subject: &str, period: &Period) -> String {
        format!("{}: {} — {} call(s) in {} transcript(s){}\n", NAME, subject, self.calls, self.transcripts, period.text())
    }
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the ranking's two knobs, read before any
// notice so a bad value refuses on every path
pub struct Ranking {
    ignore: Vec<String>,
    top: usize,
}

impl Ranking {
    pub fn knobs() -> Result<Ranking, Fault> {
        let ignore = crate::walk::knob_array("DRIFT_KIT_MANUAL_OPS_IGNORE").map_err(Fault::refused)?;
        let top_raw = crate::walk::knob_scalar("DRIFT_KIT_MANUAL_OPS_TOP").map_err(Fault::refused)?;
        let top: usize = top_raw.parse().map_err(|_| {
            Fault::refused(format!("DRIFT_KIT_MANUAL_OPS_TOP '{}' is not a positive integer", top_raw))
        })?;
        Ok(Ranking { ignore, top })
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — the named sessions' rows, which carry no
    // iterations column and no `<rows>`; refused where no file read holds a record
    fn printed(&self, subject: &str, count: &Count, period: &Period) -> Result<String, Fault> {
        if count.blank == count.transcripts {
            return Err(Fault::input(format!("{}: nothing to rank: '{}' holds no transcript record", NAME, subject)));
        }
        let mut out = count.head(subject, period);
        let keys = ranked(&count.tally, &self.ignore, self.top);
        for (kind, key) in &keys {
            let t = &count.tally[&(*kind, key.clone())];
            out.push_str(&format!("  {} {} {} {}\n", t.calls, t.sessions.len(), kind.name(), key));
        }
        out.push_str(if keys.is_empty() {
            "  no candidate\n"
        } else {
            "  (calls sessions kind key — a candidate, never a verdict: a high count can be the work itself)\n"
        });
        if count.undated > 0 {
            out.push_str(&format!("  {} call(s) with no readable time — ranked nowhere, since no day places them\n", count.undated));
        }
        if count.blank > 0 {
            out.push_str(&format!("  {} transcript(s) hold no transcript record, so their calls are unknown\n", count.blank));
        }
        Ok(out)
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — the ranking logged under `subject`;
    // §The task-economics arm prints no `<rows>`
    pub fn logged(&self, subject: &str, count: &Count, log: &str, show_rows: bool) -> Result<String, Fault> {
        let tally = &count.tally;
        let mut out = count.head(subject, &Period::default());
        let printed = ranked(tally, &self.ignore, self.top);
        if printed.is_empty() {
            out.push_str("  no candidate — nothing logged\n");
            return Ok(out);
        }

        let at = crate::walk::capture_path(log);
        let kept = super::stage_economics::kept_lines(log, "manual-ops log")?;
        let fresh: Vec<String> = printed
            .iter()
            .map(|(kind, key)| format!("{} {} {}", subject, kind.name(), key))
            .collect();
        let body = rewritten(&kept, subject, &fresh);
        for (kind, key) in &printed {
            let t = &tally[&(*kind, key.clone())];
            let rows: Vec<&str> = t.rows.iter().map(String::as_str).collect();
            let rows = if show_rows {
                format!(" [{}]", rows.join(","))
            } else {
                String::new()
            };
            out.push_str(&format!(
                "  {} {} {} {} {}{}\n",
                t.calls,
                t.sessions.len(),
                iterations_ranked(&body, *kind, key),
                kind.name(),
                key,
                rows
            ));
        }
        out.push_str(&format!(
            "  (calls sessions iterations kind key{} — a candidate, never a verdict: a high count \
             can be the work itself)\n",
            if show_rows { " [rows]" } else { "" }
        ));
        if let Some(parent) = std::path::Path::new(&at).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut text = body.join("\n");
        text.push('\n');
        super::rewrite::write_over(&at, text.as_bytes()).map_err(|e| Fault::tool(format!("cannot write {}: {}", log, e)))?;
        out.push_str(&format!("  logged: {} ({} key(s))\n", log, printed.len()));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(cwd: &str, blocks: &str) -> String {
        format!(
            "{{\"type\":\"assistant\",\"cwd\":\"{}\",\"message\":{{\"content\":[{}]}}}}",
            cwd, blocks
        )
    }

    fn tool(id: &str, name: &str, input: &str) -> String {
        format!(
            "{{\"type\":\"tool_use\",\"id\":\"{}\",\"name\":\"{}\",\"input\":{}}}",
            id, name, input
        )
    }

    fn keys(body: &str) -> Vec<Key> {
        calls(body, &Trees::of("/r", "")).into_iter().map(|(k, _)| k).collect()
    }

    fn words(raw: &[&str]) -> Vec<String> {
        raw.iter().map(|s| s.to_string()).collect()
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — `--session` takes one operand and a
    // period, and a call after `--` or with neither flag names an iteration
    #[test]
    fn the_named_form_takes_one_operand_and_refuses_the_rest() {
        let since = Period { since: Some("2026-02-01".to_string()), until: None };
        assert_eq!(named(&words(&["aaaabbbb"])), Ok(None));
        assert_eq!(named(&words(&["--", SESSION])), Ok(None));
        assert_eq!(named(&words(&[SESSION, "aaaabbbb"])), Ok(Some(("aaaabbbb".to_string(), Period::default()))));
        for raw in [&[SESSION, "a.jsonl", "--since", "2026-02-01"], &["--since", "2026-02-01", SESSION, "a.jsonl"]] {
            assert_eq!(named(&words(raw)), Ok(Some(("a.jsonl".to_string(), since.clone()))), "{:?}", raw);
        }
        for (raw, why) in [
            (&[SESSION][..], "--session takes a transcript path or a session8"),
            (&[SESSION, "--since", "2026-02-01"], "--session takes a transcript path or a session8"),
            (&[SESSION, "--all"], "--session takes a transcript path or a session8"),
            (&["it-1", SESSION], "--session takes a transcript path or a session8"),
            (&[SESSION, "aaaabbbb", "--all"], "--session takes one operand, and no other beside it: '--all'"),
            (&["it-1", SESSION, "aaaabbbb"], "--session takes one operand, and no other beside it: 'it-1'"),
            (&[SESSION, "aaaabbbb", SESSION, "aaaabbbb"], "--session given twice"),
            (&["--since", "2026-02-01", "it-1"], "--since reads with --session alone"),
            (&[SESSION, "aaaabbbb", "--since", "today"], "--since takes a UTC date, YYYY-MM-DD"),
        ] {
            assert_eq!(named(&words(raw)), Err(why.to_string()), "{:?}", raw);
        }
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — a period cuts by each call's own day, and
    // a call with no readable time is ranked nowhere and counted, and ranked where nothing is cut
    #[test]
    fn a_period_cuts_by_the_calls_day_and_counts_the_undated() {
        let on = |id: &str, time: &str| {
            line("/r", &tool(id, "Bash", "{\"command\":\"make\"}")).replacen('{', &format!("{{{}", time), 1)
        };
        let body = [
            on("a", "\"timestamp\":\"2026-02-01T23:59:59Z\","),
            on("b", "\"timestamp\":\"2026-02-02T00:00:00Z\","),
            on("c", ""),
        ]
        .join("\n");
        let ranking = Ranking { ignore: Vec::new(), top: 5 };
        let report = |period: &Period| {
            let mut count = Count::default();
            count.add("t", "", &body, &Trees::default(), period);
            ranking.printed("s", &count, period).expect("a transcript with records")
        };
        let cut = report(&Period { since: Some("2026-02-02".to_string()), until: None });
        assert!(cut.starts_with("manual-ops: s — 1 call(s) in 1 transcript(s) since 2026-02-02\n  1 1 shell make\n"), "{}", cut);
        assert!(cut.ends_with("  1 call(s) with no readable time — ranked nowhere, since no day places them\n"), "{}", cut);
        let whole = report(&Period::default());
        assert!(whole.starts_with("manual-ops: s — 3 call(s) in 1 transcript(s)\n  3 1 shell make\n"), "{}", whole);
        assert!(!whole.contains("no readable time"), "{}", whole);
        let none = report(&Period { since: Some("2026-02-03".to_string()), until: None });
        assert!(none.contains(" 0 call(s) in 1 transcript(s) since 2026-02-03\n  no candidate\n  1 call(s)"), "{}", none);
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — a shell call keys through the
    // prompt-friction ranking key, so the two channels name a shape alike
    #[test]
    fn a_shell_call_keys_by_the_ranking_key() {
        let body = line(
            "/r",
            &format!(
                "{},{}",
                tool("a", "Bash", "{\"command\":\"git status --short\"}"),
                tool("b", "Bash", "{\"command\":\"bash gate-sdk/bin/run-gates.sh --run\"}")
            ),
        );
        assert_eq!(
            keys(&body),
            vec![
                (Kind::Shell, "git status".to_string()),
                (Kind::Shell, "bash gate-sdk/bin/run-gates.sh".to_string())
            ]
        );
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — an edit keys under its cwd, else under the
    // first work tree holding it, else as `(outside)`
    #[test]
    fn an_edit_keys_under_its_cwd_then_the_work_tree_else_outside() {
        let trees = Trees::of("/r", "worktree /r\nHEAD 0\n\nworktree /linked/t\nHEAD 0\ndetached\n");
        assert_eq!(trees.key("/r/sub/a.md", Some("/r/sub")), "a.md");
        assert_eq!(trees.key("/r/b.md", Some("/r/sub")), "b.md");
        assert_eq!(trees.key("/r/b.md", None), "b.md");
        assert_eq!(trees.key("c.md", None), "c.md");
        assert_eq!(trees.key("/etc/passwd", Some("/r/sub")), OUTSIDE);
        assert_eq!(trees.key("../../x", Some("/r/sub")), OUTSIDE);
        assert_eq!(trees.key("/linked/t/d/e.md", Some("/linked/t/d")), "e.md");
        assert_eq!(trees.key("/linked/t/d/e.md", Some("/r")), "d/e.md");
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — a session from elsewhere: its own cwd makes no
    // path of its project a repository path, and with no repository every path is outside
    #[test]
    fn a_session_from_another_project_prints_none_of_its_file_names() {
        let trees = Trees::of("/r", "");
        for (path, cwd) in [
            ("/other/periwinkle.md", "/other"),
            ("periwinkle.md", "/other"),
            ("/r-next/periwinkle.md", "/r-next"),
            ("/periwinkle.md", "/"),
        ] {
            assert_eq!(trees.key(path, Some(cwd)), OUTSIDE, "{} from {}", path, cwd);
            assert_eq!(Trees::default().key(path, Some(cwd)), OUTSIDE, "{} from {}", path, cwd);
        }
        assert_eq!(trees.key("/r/a.md", Some("/other")), "a.md");
        let body = line("/other", &tool("a", "Edit", "{\"file_path\":\"/other/periwinkle.md\"}"));
        let mut count = Count::default();
        count.add("t", "", &body, &trees, &Period::default());
        let out = Ranking { ignore: Vec::new(), top: 5 }.printed("s", &count, &Period::default()).expect("a record");
        assert!(out.contains("  1 1 edit (outside)\n") && !out.contains("periwinkle"), "{}", out);
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — It must name something: a file holding no
    // transcript record is refused and never 0 calls, and one beside a transcript is counted
    #[test]
    fn a_file_with_no_transcript_record_is_refused_and_never_zero_calls() {
        let report = |bodies: &[&str]| {
            let mut count = Count::default();
            for (n, b) in bodies.iter().enumerate() {
                count.add(&n.to_string(), "", b, &Trees::of("/r", ""), &Period::default());
            }
            Ranking { ignore: Vec::new(), top: 5 }.printed("s", &count, &Period::default())
        };
        for body in ["", "\n\n", "not json\n", "a\tb\n1\t2\n", "{\"message\":{}}\n[1]\n3\n"] {
            let f = report(&[body]).expect_err(body);
            assert_eq!(f.status(), 3, "{}", f);
            assert!(f.contains("holds no transcript record"), "{}", f);
        }
        let quiet = report(&["{\"type\":\"user\"}\n"]).expect("a transcript with no call");
        assert!(quiet.starts_with("manual-ops: s — 0 call(s) in 1 transcript(s)\n") && !quiet.contains("unknown"), "{}", quiet);
        let beside = report(&["{\"type\":\"user\"}\n", ""]).expect("one transcript of two");
        assert!(beside.ends_with("  1 transcript(s) hold no transcript record, so their calls are unknown\n"), "{}", beside);
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — any other tool and an unparseable line
    // count nothing, and a repeated block id counts once
    #[test]
    fn other_tools_unparseable_lines_and_repeated_ids_count_nothing() {
        let w = tool("w", "Write", "{\"file_path\":\"/r/q.md\"}");
        let body = format!(
            "not json\n{}\n{}\n",
            line("/r", &format!("{},{}", w, tool("x", "Read", "{\"file_path\":\"/r/q.md\"}"))),
            line("/r", &w)
        );
        assert_eq!(keys(&body), vec![(Kind::Edit, "q.md".to_string())]);
    }

    fn tally_of(rows: &[(Kind, &str, u64, &[&str])]) -> HashMap<(Kind, String), Tally> {
        rows.iter()
            .map(|(k, key, n, sessions)| {
                (
                    (*k, key.to_string()),
                    Tally {
                        calls: *n,
                        sessions: sessions.iter().map(|s| s.to_string()).collect(),
                        rows: BTreeSet::new(),
                    },
                )
            })
            .collect()
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — the ignore set drops a key whole, the
    // order is calls, then sessions, then key, and `top` bounds it
    #[test]
    fn the_ranking_ignores_orders_and_bounds() {
        let t = tally_of(&[
            (Kind::Shell, "grep", 9, &["s1"]),
            (Kind::Edit, "b.md", 4, &["s1"]),
            (Kind::Edit, "a.md", 4, &["s1", "s2"]),
            (Kind::Shell, "cat", 4, &["s1"]),
        ]);
        let order = |ignore: &[&str], top: usize| -> Vec<String> {
            let ig: Vec<String> = ignore.iter().map(|s| s.to_string()).collect();
            ranked(&t, &ig, top).into_iter().map(|(_, k)| k).collect()
        };
        assert_eq!(order(&["grep"], 10), vec!["a.md", "b.md", "cat"]);
        assert_eq!(order(&[], 2), vec!["grep", "a.md"]);
    }

    // spec: drift-kit/SPEC.md §The manual-operation meter — a re-run replaces the iteration's lines
    // where they stand and a new iteration appends; the iterations column counts distinct ones
    #[test]
    fn the_log_replaces_in_place_and_counts_iterations() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        let kept = s(&["a shell git status", "b edit q.md", "b shell ls", "c shell ls"]);
        let fresh = s(&["b shell ls"]);
        assert_eq!(
            rewritten(&kept, "b", &fresh),
            s(&["a shell git status", "b shell ls", "c shell ls"])
        );
        assert_eq!(rewritten(&kept, "d", &fresh).last().map(String::as_str), Some("b shell ls"));
        assert_eq!(iterations_ranked(&kept, Kind::Shell, "ls"), 2);
        assert_eq!(iterations_ranked(&kept, Kind::Edit, "ls"), 0);
    }
}
