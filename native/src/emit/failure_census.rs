// spec: drift-kit/SPEC.md §The failure census — per tool call, its outcome counted by the context it
// was made at and whether a compaction preceded it, summed over the transcripts the operand names.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads consumer knobs,
// and `Arm::Emit` because exit is 0 bar a refusal, so no `1` is load-bearing.
use super::compaction_census::{read, Read};
use crate::exit::Fault;
use crate::hook::binding::{
    EVENT_BEFORE_TOOL_CALL, RECORD_CONTENT, RECORD_MESSAGE, RECORD_TEXT, RECORD_TYPE, RECORD_USER, REFUSAL_TAIL,
    REJECTION, TOOL_RESULT_BLOCK, TOOL_RESULT_CALL, TOOL_RESULT_ERROR, TOOL_USE_BLOCK, TOOL_USE_ID,
};
use serde_json::Value;
use std::collections::HashMap;

pub const KNOBS: &[&str] = &["DRIFT_KIT_SESSIONS_DIR", "DRIFT_KIT_METRIC_DIR", "DRIFT_KIT_FAILURE_BUCKETS"];

pub const USAGE: &str = "usage: --emit failure-census [--all | transcript.jsonl | session8]\n  \
     session8: an eight-character session id, read with its children's transcripts\n  --all: \
     every transcript under DRIFT_KIT_SESSIONS_DIR\n  bare: a top-level session's own \
     transcript and its children's; a delegated session must pass the operand";

const NAME: &str = "failure-census";
const PHASES: [&str; 2] = ["fresh", "compacted"];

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

struct Call {
    line: usize,
    message: String,
    id: String,
}

fn block_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter_map(|b| b.get(RECORD_TEXT).and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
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

fn blocks(v: &Value) -> &[Value] {
    v.get(RECORD_MESSAGE)
        .and_then(|m| m.get(RECORD_CONTENT))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

fn kind(b: &Value) -> Option<&str> {
    b.get(RECORD_TYPE).and_then(Value::as_str)
}

// spec: drift-kit/SPEC.md §The failure census — the calls in transcript order and each failed
// result's outcome by the call id it names
fn calls_and_results(lines: &[&str]) -> (Vec<Call>, HashMap<String, Outcome>) {
    let (mut calls, mut failed) = (Vec::new(), HashMap::new());
    for (n, l) in lines.iter().enumerate() {
        if !l.contains(TOOL_USE_BLOCK) {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(l) else { continue };
        let message = v.get(RECORD_MESSAGE).and_then(|m| m.get(TOOL_USE_ID)).and_then(Value::as_str).unwrap_or("");
        for b in blocks(&v) {
            match kind(b) {
                Some(TOOL_USE_BLOCK) => {
                    if let Some(id) = b.get(TOOL_USE_ID).and_then(Value::as_str) {
                        calls.push(Call { line: n, message: message.to_string(), id: id.to_string() });
                    }
                }
                Some(TOOL_RESULT_BLOCK) if kind(&v) == Some(RECORD_USER) => {
                    let errored = b.get(TOOL_RESULT_ERROR).and_then(Value::as_bool) == Some(true);
                    if let (true, Some(id)) = (errored, b.get(TOOL_RESULT_CALL).and_then(Value::as_str)) {
                        failed.insert(id.to_string(), outcome(&block_text(b.get(RECORD_CONTENT))));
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
        row.calls += 1;
        match failed.get(&c.id) {
            Some(Outcome::Refusal) => row.refusal += 1,
            Some(Outcome::Error) => row.error += 1,
            Some(Outcome::Correction) => row.correction += 1,
            None => {}
        }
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

fn census(transcripts: &[String], bounds: &[u64]) -> Result<String, Fault> {
    let mut table = vec![vec![Row::default(); bounds.len() + 1]; PHASES.len()];
    let (mut calls, mut after) = (0, 0);
    for t in transcripts {
        let body = std::fs::read(t).map_err(|e| Fault::input(format!("cannot read the transcript {}: {}", t, e)))?;
        let (c, a) = tally(&String::from_utf8_lossy(&body), bounds, &mut table);
        calls += c;
        after += a;
    }
    Ok(render(&table, bounds, calls, transcripts.len(), after))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let read = read(NAME, USAGE, args)?;
    let raw = crate::walk::knob_array("DRIFT_KIT_FAILURE_BUCKETS").map_err(Fault::refused)?;
    let bounds = crate::knobs::drift_kit::buckets(&raw).map_err(Fault::refused)?;
    match read {
        Read::Transcripts(transcripts, _) => census(&transcripts, &bounds),
        Read::Report(r) => Ok(r),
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

    // spec: drift-kit/SPEC.md §The failure census — the label's bounds, the last open
    #[test]
    fn a_bucket_counts_the_boundaries_at_or_below_its_context() {
        let b = [50000, 100000];
        assert_eq!((bucket(0, &b), bucket(50000, &b), bucket(99999, &b), bucket(100000, &b)), (0, 1, 1, 2));
        assert_eq!((label(0, &b), label(2, &b), label(0, &[])), ("0-50000".to_string(), "100000-+".to_string(), "0-+".to_string()));
    }
}
