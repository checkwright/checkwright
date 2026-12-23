// spec: drift-kit/SPEC.md §The failure census — per tool call, its outcome counted by the context it
// was made at and whether a compaction preceded it, summed over the transcripts the operand names.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads consumer knobs,
// and `Arm::Emit` because exit is 0 bar a refusal, so no `1` is load-bearing.
use super::compaction_census::{keys, read, Read};
use super::install_evidence::median;
use crate::exit::Fault;
use crate::hook::binding::{
    content_text, message_blocks, ATTACHMENT_HOOK, ATTACHMENT_HOOK_NAME, EDIT_TOOLS, EVENT_BEFORE_TOOL_CALL,
    EVENT_SESSION_START, RECORD_ASSISTANT, RECORD_ATTACHMENT, RECORD_CONTENT, RECORD_MESSAGE, RECORD_TIME, RECORD_TYPE,
    RECORD_USER, REFUSAL_TAIL, REJECTION, START_SOURCE_CLEAR, START_SOURCE_COMPACT, TOOL_DISPATCH, TOOL_RESULT_BLOCK,
    TOOL_RESULT_CALL, TOOL_RESULT_ERROR, TOOL_USE_BLOCK, TOOL_USE_ID,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const WINDOW_KNOB: &str = "DRIFT_KIT_BOUNDARY_WINDOW";
pub const KNOBS: &[&str] = &["DRIFT_KIT_SESSIONS_DIR", "DRIFT_KIT_FAILURE_BUCKETS", WINDOW_KNOB];

pub const USAGE: &str = "usage: --emit failure-census [--boundary [--since <date>]] \
     [--all | transcript.jsonl | session8]\n  --boundary: one line per kind of context boundary, over \
     the first calls after each, its --all over top-level sessions alone\n  --since: the boundaries on or after a UTC date, YYYY-MM-DD\n  \
     session8: an eight-character session id, read with its children's transcripts\n  --all: \
     every transcript under DRIFT_KIT_SESSIONS_DIR\n  bare: a top-level session's own \
     transcript and its children's; a delegated session must pass the operand";

const NAME: &str = "failure-census";
const PHASES: [&str; 2] = ["fresh", "compacted"];
const BOUNDARY: &str = "--boundary";
const SINCE: &str = "--since";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Outcome {
    Refusal,
    Error,
    Correction,
}

// spec: drift-kit/SPEC.md §The failure census — one row's counts; a call with no result counts in
// `calls` alone
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Row {
    calls: usize,
    refusal: usize,
    error: usize,
    correction: usize,
}

// spec: drift-kit/SPEC.md §The failure census — `work` is a write, an edit or a dispatch
struct Call {
    line: usize,
    message: String,
    id: String,
    work: bool,
}

impl Row {
    fn count(&mut self, outcome: Option<&Outcome>) {
        self.calls += 1;
        match outcome {
            Some(Outcome::Refusal) => self.refusal += 1,
            Some(Outcome::Error) => self.error += 1,
            Some(Outcome::Correction) => self.correction += 1,
            None => {}
        }
    }
}

// spec: drift-kit/SPEC.md §The failure census — the refusal opens with the before-tool-call event's
// block prefix, the correction with the harness's call-rejection text, and any other error is an error
fn outcome(text: &str) -> Outcome {
    let first = text.lines().next().unwrap_or("");
    let refused = first
        .strip_prefix(EVENT_BEFORE_TOOL_CALL)
        .and_then(|r| r.strip_prefix(':'))
        .and_then(|r| r.find(REFUSAL_TAIL).map(|i| &r[..i]))
        .is_some_and(|tool| !tool.is_empty() && !tool.contains(char::is_whitespace));
    if refused {
        Outcome::Refusal
    } else if text.starts_with(REJECTION) {
        Outcome::Correction
    } else {
        Outcome::Error
    }
}

fn kind(b: &Value) -> Option<&str> {
    b.get(RECORD_TYPE).and_then(Value::as_str)
}

// spec: drift-kit/SPEC.md §The failure census — the calls in transcript order and each failed
// result's outcome by the call id it names; a call is read off an assistant line, its id once
fn calls_and_results(lines: &[&str]) -> (Vec<Call>, HashMap<String, Outcome>) {
    let (mut calls, mut failed, mut seen) = (Vec::new(), HashMap::new(), HashSet::new());
    for (n, l) in lines.iter().enumerate() {
        if !l.contains(TOOL_USE_BLOCK) {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(l) else { continue };
        let message = v.get(RECORD_MESSAGE).and_then(|m| m.get(TOOL_USE_ID)).and_then(Value::as_str).unwrap_or("");
        for b in message_blocks(&v) {
            match kind(b) {
                Some(TOOL_USE_BLOCK) if kind(&v) == Some(RECORD_ASSISTANT) => {
                    if let Some(id) = b.get(TOOL_USE_ID).and_then(Value::as_str).filter(|id| seen.insert(id.to_string())) {
                        let tool = b.get("name").and_then(Value::as_str).unwrap_or("");
                        let work = tool == TOOL_DISPATCH || EDIT_TOOLS.iter().any(|(t, _)| *t == tool);
                        calls.push(Call { line: n, message: message.to_string(), id: id.to_string(), work });
                    }
                }
                Some(TOOL_RESULT_BLOCK) if kind(&v) == Some(RECORD_USER) => {
                    let errored = b.get(TOOL_RESULT_ERROR).and_then(Value::as_bool) == Some(true);
                    if let (true, Some(id)) = (errored, b.get(TOOL_RESULT_CALL).and_then(Value::as_str)) {
                        failed.insert(id.to_string(), outcome(&content_text(b.get(RECORD_CONTENT)).unwrap_or_default()));
                    }
                }
                _ => {}
            }
        }
    }
    (calls, failed)
}

// spec: drift-kit/SPEC.md §The failure census — the bucket a context falls in: the count of
// boundaries at or below it
fn bucket(context: u64, bounds: &[u64]) -> usize {
    bounds.iter().filter(|b| **b <= context).count()
}

fn label(i: usize, bounds: &[u64]) -> String {
    let lo = if i == 0 { 0 } else { bounds[i - 1] };
    let hi = bounds.get(i).map_or_else(|| "+".to_string(), u64::to_string);
    format!("{}-{}", lo, hi)
}

// spec: drift-kit/SPEC.md §The failure census — one transcript's calls into the table: a call's
// context is its message's kept reading, else the nearest earlier reading, else the lowest bucket
fn tally(body: &str, bounds: &[u64], table: &mut [Vec<Row>]) -> (usize, usize) {
    let lines: Vec<&str> = body.lines().collect();
    let readings = crate::hook::context_size::readings(body);
    let by_message: HashMap<String, u64> = readings
        .iter()
        .filter_map(|r| super::stage_economics::record(lines[r.line]).map(|rec| (rec.id, r.context)))
        .collect();
    let compactions = crate::sessions::compactions(body);
    let (calls, failed) = calls_and_results(&lines);
    let mut after = 0;
    for c in &calls {
        let context = by_message
            .get(&c.message)
            .copied()
            .or_else(|| readings.iter().rev().find(|r| r.line < c.line).map(|r| r.context))
            .unwrap_or(0);
        let phase = usize::from(compactions.iter().any(|k| k.line < c.line));
        after += phase;
        let row = &mut table[phase][bucket(context, bounds)];
        row.count(failed.get(&c.id));
    }
    (calls.len(), after)
}

fn render(table: &[Vec<Row>], bounds: &[u64], calls: usize, transcripts: usize, after: usize) -> String {
    let mut out = String::new();
    for (p, rows) in table.iter().enumerate() {
        for (i, r) in rows.iter().enumerate() {
            out.push_str(&format!(
                "{} ctx={} calls={} refusal={} error={} correction={}\n",
                PHASES[p],
                label(i, bounds),
                r.calls,
                r.refusal,
                r.error,
                r.correction
            ));
        }
    }
    out.push_str(&format!(
        "{}: {} call(s) in {} transcript(s), {} after a compaction\n",
        NAME, calls, transcripts, after
    ));
    out
}

fn body(t: &str) -> Result<String, Fault> {
    let bytes = std::fs::read(t).map_err(|e| Fault::input(format!("cannot read the transcript {}: {}", t, e)))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn census(transcripts: &[String], bounds: &[u64]) -> Result<String, Fault> {
    let mut table = vec![vec![Row::default(); bounds.len() + 1]; PHASES.len()];
    let (mut calls, mut after) = (0, 0);
    for t in transcripts {
        let (c, a) = tally(&body(t)?, bounds, &mut table);
        calls += c;
        after += a;
    }
    Ok(render(&table, bounds, calls, transcripts.len(), after))
}

#[derive(Clone, Debug, PartialEq)]
struct Boundary {
    line: usize,
    date: Option<String>,
    clear: bool,
}

// spec: drift-kit/SPEC.md §The failure census — a clear is the session-start record a hook left for it
fn clear_at(line: usize, text: &str, mark: &str) -> Option<Boundary> {
    if !text.contains(mark) {
        return None;
    }
    let v = serde_json::from_str::<Value>(text).ok()?;
    let left = v.get(RECORD_ATTACHMENT)?;
    let named = left.get(ATTACHMENT_HOOK_NAME).and_then(Value::as_str) == Some(mark);
    (named && kind(left) == Some(ATTACHMENT_HOOK)).then(|| Boundary {
        line,
        date: v
            .get(RECORD_TIME)
            .and_then(Value::as_str)
            .and_then(|t| t.get(..10))
            .filter(|d| crate::emit::kpi::is_iso_day(d))
            .map(String::from),
        clear: true,
    })
}

// spec: drift-kit/SPEC.md §The failure census — both kinds in transcript order
fn boundaries(body: &str, lines: &[&str]) -> Vec<Boundary> {
    let mark = format!("{}:{}", EVENT_SESSION_START, START_SOURCE_CLEAR);
    let mut out: Vec<Boundary> = lines.iter().enumerate().filter_map(|(n, l)| clear_at(n, l, &mark)).collect();
    out.extend(crate::sessions::compactions(body).into_iter().map(|c| Boundary { line: c.line, date: c.date, clear: false }));
    out.sort_by_key(|b| b.line);
    out
}

// spec: drift-kit/SPEC.md §The failure census — one kind's windows: each one's first reading and its
// calls before the first work, and the calls' outcomes summed
#[derive(Default)]
struct After {
    windows: usize,
    contexts: Vec<i64>,
    before: Vec<i64>,
    idle: usize,
    sum: Row,
}

// spec: drift-kit/SPEC.md §The failure census — a boundary `since` leaves out still cuts the window
// before it, and a window with no call is not counted
fn windows(body: &str, size: usize, since: Option<&str>, kinds: &mut [After; 2]) {
    let lines: Vec<&str> = body.lines().collect();
    let found = boundaries(body, &lines);
    if found.is_empty() {
        return;
    }
    let readings = crate::hook::context_size::readings(body);
    let (calls, failed) = calls_and_results(&lines);
    for (i, b) in found.iter().enumerate() {
        let within = |line: usize| line > b.line && found.get(i + 1).map_or(true, |next| line < next.line);
        let window: Vec<&Call> = calls.iter().filter(|c| within(c.line)).take(size).collect();
        let kept = since.map_or(true, |day| b.date.as_deref().is_some_and(|d| d >= day));
        if window.is_empty() || !kept {
            continue;
        }
        let into = &mut kinds[usize::from(b.clear)];
        into.windows += 1;
        into.contexts.extend(readings.iter().find(|r| within(r.line)).map(|r| r.context as i64));
        match window.iter().position(|c| c.work) {
            Some(n) => into.before.push(n as i64),
            None => into.idle += 1,
        }
        for c in window {
            into.sum.count(failed.get(&c.id));
        }
    }
}

fn boundary_lines(kinds: &mut [After; 2]) -> String {
    let middle = |v: &mut Vec<i64>| {
        v.sort_unstable();
        median(v).map_or("-".to_string(), |n| n.to_string())
    };
    let mut out = String::new();
    for (name, k) in [START_SOURCE_COMPACT, START_SOURCE_CLEAR].iter().zip(kinds) {
        out.push_str(&format!(
            "boundary={} windows={} context={} before-work={} no-work={} refusal={} error={} correction={}
",
            name,
            k.windows,
            middle(&mut k.contexts),
            middle(&mut k.before),
            k.idle,
            k.sum.refusal,
            k.sum.error,
            k.sum.correction
        ));
    }
    out
}

// spec: drift-kit/SPEC.md §The failure census — the flags off the operand: `None` is the buckets, and
// the inner value `--since`'s date
fn flags(args: &[String]) -> Result<(Option<Option<String>>, Vec<String>), Fault> {
    let usage = |why: String| Fault::usage(format!("{}: {}
{}", NAME, why, USAGE));
    let (mut boundary, mut since, mut rest) = (false, None, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            BOUNDARY if boundary => return Err(usage(format!("{} given twice", BOUNDARY))),
            BOUNDARY => boundary = true,
            SINCE if since.is_some() => return Err(usage(format!("{} given twice", SINCE))),
            SINCE => match it.next().filter(|d| crate::emit::kpi::is_iso_day(d)) {
                Some(d) => since = Some(d.clone()),
                None => return Err(usage(format!("{} takes a UTC date, YYYY-MM-DD", SINCE))),
            },
            _ => rest.push(a.clone()),
        }
    }
    if since.is_some() && !boundary {
        return Err(usage(format!("{} reads with {} alone", SINCE, BOUNDARY)));
    }
    Ok((boundary.then_some(since), rest))
}

// spec: drift-kit/SPEC.md §The failure census — under `--boundary`, `--all` reads the top-level sessions alone
fn top_level(transcripts: Vec<String>) -> Vec<String> {
    transcripts.into_iter().filter(|t| keys(t).1 == "-").collect()
}

fn after_boundaries(transcripts: &[String], since: Option<&str>) -> Result<String, Fault> {
    let raw = crate::walk::knob_scalar(WINDOW_KNOB).map_err(Fault::refused)?;
    let size = raw.parse().map_err(|e| Fault::refused(format!("{} '{}' is no count: {}", WINDOW_KNOB, raw, e)))?;
    let mut kinds: [After; 2] = Default::default();
    for t in transcripts {
        windows(&body(t)?, size, since, &mut kinds);
    }
    Ok(boundary_lines(&mut kinds))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let (boundary, operand) = flags(args)?;
    let read = read(NAME, USAGE, &operand)?;
    let raw = crate::walk::knob_array("DRIFT_KIT_FAILURE_BUCKETS").map_err(Fault::refused)?;
    let bounds = crate::knobs::drift_kit::buckets(&raw).map_err(Fault::refused)?;
    match (read, boundary) {
        (Read::Transcripts(transcripts, true), Some(since)) => after_boundaries(&top_level(transcripts), since.as_deref()),
        (Read::Transcripts(transcripts, false), Some(since)) => after_boundaries(&transcripts, since.as_deref()),
        (Read::Transcripts(transcripts, _), None) => census(&transcripts, &bounds),
        (Read::Report(r), _) => Ok(r),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assistant(id: &str, ctx: u64, calls: &[&str]) -> String {
        let blocks: Vec<String> =
            calls.iter().map(|c| format!(r#"{{"type":"tool_use","id":"{}","name":"Bash","input":{{}}}}"#, c)).collect();
        let usage = match ctx {
            0 => String::new(),
            n => format!(r#","usage":{{"input_tokens":{},"output_tokens":1}}"#, n),
        };
        format!(
            r#"{{"type":"assistant","timestamp":"2026-12-20T10:00:00Z","message":{{"id":"{}","model":"m","content":[{}]{}}}}}"#,
            id,
            blocks.join(","),
            usage
        )
    }

    fn result(call: &str, error: bool, text: &str) -> String {
        format!(
            r#"{{"type":"user","message":{{"role":"user","content":[{{"type":"tool_result","tool_use_id":"{}","is_error":{},"content":{}}}]}}}}"#,
            call,
            error,
            serde_json::to_string(text).expect("a string encodes")
        )
    }

    fn compaction() -> String {
        r#"{"type":"system","subtype":"compact_boundary","compactMetadata":{"trigger":"auto","preTokens":160000}}"#.to_string()
    }

    // spec: drift-kit/SPEC.md §The failure census — the outcome reads the result's opening words
    #[test]
    fn an_error_result_is_a_refusal_a_correction_or_an_error() {
        assert_eq!(outcome("PreToolUse:Bash hook error: [guard]: refused"), Outcome::Refusal);
        assert_eq!(outcome("The user doesn't want to proceed with this tool use. The tool use was rejected"), Outcome::Correction);
        assert_eq!(outcome("Exit code 1\nPreToolUse:Bash hook error:"), Outcome::Error);
        assert_eq!(outcome("PreToolUse:Bash refused"), Outcome::Error);
        assert_eq!(outcome(""), Outcome::Error);
    }

    // spec: drift-kit/SPEC.md §The failure census — every phase and bucket prints, zero rows
    // included, the context is the message's reading, and a compaction moves later calls to its phase
    #[test]
    fn calls_land_by_reading_and_phase_with_every_row_printed() {
        let bounds = [100, 200];
        let body = [
            assistant("m1", 50, &["a"]),
            result("a", true, "PreToolUse:Bash hook error: no"),
            assistant("m2", 0, &["b"]),
            result("b", false, "ok"),
            assistant("m3", 150, &["c", "d"]),
            result("c", true, "The user doesn't want to proceed with this tool use."),
            compaction(),
            assistant("m4", 250, &["e", "f"]),
            result("e", true, "boom"),
        ]
        .join("\n");
        let mut table = vec![vec![Row::default(); 3]; 2];
        assert_eq!(tally(&body, &bounds, &mut table), (6, 2));
        let out = render(&table, &bounds, 6, 1, 2);
        assert_eq!(
            out,
            "fresh ctx=0-100 calls=2 refusal=1 error=0 correction=0\n\
             fresh ctx=100-200 calls=2 refusal=0 error=0 correction=1\n\
             fresh ctx=200-+ calls=0 refusal=0 error=0 correction=0\n\
             compacted ctx=0-100 calls=0 refusal=0 error=0 correction=0\n\
             compacted ctx=100-200 calls=0 refusal=0 error=0 correction=0\n\
             compacted ctx=200-+ calls=2 refusal=0 error=1 correction=0\n\
             failure-census: 6 call(s) in 1 transcript(s), 2 after a compaction\n"
        );
    }

    // spec: drift-kit/SPEC.md §The failure census — a message with no reading takes the nearest
    // earlier one, and a call before any reading the lowest bucket
    #[test]
    fn a_call_with_no_reading_takes_the_nearest_earlier_one() {
        let bounds = [100];
        let body = [assistant("m0", 0, &["z"]), assistant("m1", 150, &[]), assistant("m2", 0, &["y"])].join("\n");
        let mut table = vec![vec![Row::default(); 2]; 2];
        tally(&body, &bounds, &mut table);
        assert_eq!((table[0][0].calls, table[0][1].calls), (1, 1));
    }

    // spec: drift-kit/SPEC.md §The failure census — an agent's transcript is left out of `--all` alone
    #[test]
    fn only_a_top_level_transcript_is_compared() {
        let given = ["/s/lead.jsonl", "/s/lead/subagents/agent-abc.jsonl"].map(String::from).to_vec();
        assert_eq!(top_level(given), ["/s/lead.jsonl"]);
    }

    fn named(line: &str, tool: &str) -> String {
        line.replace(r#""name":"Bash""#, &format!(r#""name":"{}""#, tool))
    }

    fn cleared(hook: &str) -> String {
        format!(
            r#"{{"type":"attachment","timestamp":"2026-12-21T10:00:00Z","attachment":{{"type":"hook_success","hookName":"SessionStart:clear","command":"{}"}}}}"#,
            hook
        )
    }

    fn compacted_on(day: &str) -> String {
        compaction().replacen("{", &format!(r#"{{"timestamp":"{}T10:00:00Z","#, day), 1)
    }

    fn after(body: &[String], size: usize, since: Option<&str>) -> String {
        let mut kinds: [After; 2] = Default::default();
        windows(&body.join("\n"), size, since, &mut kinds);
        boundary_lines(&mut kinds)
    }

    // spec: drift-kit/SPEC.md §The failure census — a call is read off an assistant line, its id once,
    // so a line of another type or a streamed repeat adds none
    #[test]
    fn a_repeated_call_counts_once_and_only_off_an_assistant_line() {
        let line = assistant("m1", 50, &["a"]);
        let echo = line.replacen(r#""type":"assistant""#, r#""type":"api-request-blob""#, 1);
        let body = [line.clone(), echo.clone(), line, echo.replace(r#""id":"a""#, r#""id":"b""#)].join("\n");
        let mut table = vec![vec![Row::default(); 1]; 2];
        assert_eq!(tally(&body, &[], &mut table), (1, 0));
    }

    // spec: drift-kit/SPEC.md §The failure census — a window opens at a boundary and is cut at the next
    // or at its size; two hooks at one clear are one window, and a kind with none prints dashes
    #[test]
    fn a_window_opens_at_a_boundary_and_is_cut_at_its_size_or_the_next() {
        let body = [
            assistant("m0", 90, &["x"]),
            cleared("one"),
            cleared("two"),
            assistant("m1", 30, &["a", "b"]),
            result("a", true, "PreToolUse:Bash hook error: no"),
            named(&assistant("m2", 40, &["c"]), "Edit"),
            result("c", true, "boom"),
            assistant("m3", 50, &["d"]),
            result("d", true, "boom"),
            compacted_on("2026-12-20"),
            assistant("m4", 20, &["e"]),
            compacted_on("2026-12-22"),
            named(&assistant("m5", 25, &["f"]), "Agent"),
        ];
        assert_eq!(
            after(&body, 3, None),
            "boundary=compact windows=2 context=20 before-work=0 no-work=1 refusal=0 error=0 correction=0\n\
             boundary=clear windows=1 context=30 before-work=2 no-work=0 refusal=1 error=1 correction=0\n"
        );
        assert_eq!(
            after(&body, 2, Some("2026-12-21")),
            "boundary=compact windows=1 context=25 before-work=0 no-work=0 refusal=0 error=0 correction=0\n\
             boundary=clear windows=1 context=30 before-work=- no-work=1 refusal=1 error=0 correction=0\n"
        );
        assert_eq!(
            after(&body[..1], 3, None),
            "boundary=compact windows=0 context=- before-work=- no-work=0 refusal=0 error=0 correction=0\n\
             boundary=clear windows=0 context=- before-work=- no-work=0 refusal=0 error=0 correction=0\n"
        );
    }

    // spec: drift-kit/SPEC.md §The failure census — `since` leaves out an undated boundary, which still
    // cuts the window before it
    #[test]
    fn since_leaves_out_a_boundary_it_cannot_date() {
        let body = [compacted_on("2026-12-22"), assistant("m1", 20, &["a"]), compaction(), assistant("m2", 30, &["b", "c"])];
        assert!(after(&body, 9, Some("2026-12-22")).starts_with("boundary=compact windows=1 context=20 "));
        assert!(after(&body, 9, None).starts_with("boundary=compact windows=2 context=20 "));
    }

    // spec: drift-kit/SPEC.md §The failure census — the flags stand beside the operand in any order, and
    // a date with no boundary flag, a word that is no date or a repeat is refused
    #[test]
    fn the_boundary_flags_leave_the_operand() {
        let at = |raw: &[&str]| flags(&raw.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(at(&["--all"]).ok(), Some((None, vec!["--all".to_string()])));
        assert_eq!(at(&["--all", "--boundary"]).ok(), Some((Some(None), vec!["--all".to_string()])));
        assert_eq!(at(&["--boundary", "--since", "2026-12-22"]).ok(), Some((Some(Some("2026-12-22".to_string())), Vec::new())));
        for bad in [&["--since", "2026-12-22"][..], &["--boundary", "--since"], &["--boundary", "--since", "today"], &["--boundary", "--boundary"]] {
            assert!(at(bad).is_err(), "{:?}", bad);
        }
    }

    // spec: drift-kit/SPEC.md §The failure census — the label's bounds, the last open
    #[test]
    fn a_bucket_counts_the_boundaries_at_or_below_its_context() {
        let b = [50000, 100000];
        assert_eq!((bucket(0, &b), bucket(50000, &b), bucket(99999, &b), bucket(100000, &b)), (0, 1, 1, 2));
        assert_eq!((label(0, &b), label(2, &b), label(0, &[])), ("0-50000".to_string(), "100000-+".to_string(), "0-+".to_string()));
    }
}
