// spec: drift-kit/SPEC.md §The docs reader measure — per named reader's transcript, the calls it made,
// the ones outside its corpus, and the words its reads returned.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads a consumer knob,
// and `Arm::Emit` because a stray is a reading, so no `1` is load-bearing.
use crate::exit::Fault;
use crate::hook::binding::{
    content_text, message_blocks, COMMAND, RECORD_ASSISTANT, RECORD_CONTENT, RECORD_TYPE, RECORD_USER, SEARCH_PATH,
    SEARCH_PATTERN, TOOL_HANDBACK, TOOL_READ, TOOL_RESULT_BLOCK, TOOL_RESULT_CALL, TOOL_RESULT_ERROR, TOOL_USE_BLOCK,
    TOOL_USE_ID, TRANSCRIPT_SUFFIX, WRITTEN_PATH,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const KNOBS: &[&str] = &["DRIFT_KIT_SESSIONS_DIR"];

pub const USAGE: &str = "usage: --emit reader-run <corpus-dir | -> <transcript.jsonl | session8>...\n  \
     corpus-dir: the directory a docs reader was given\n  -: a no-docs reader, for whom every call is a stray\n  \
     session8: an agent's eight-character id, read under DRIFT_KIT_SESSIONS_DIR";

const NAME: &str = "reader-run";
const NO_CORPUS: &str = "-";
const NOTHING_NAMED: &str = "-";

#[derive(Default, Debug, PartialEq)]
struct Run {
    calls: usize,
    strays: Vec<(String, String)>,
    reads: Vec<(String, usize)>,
}

impl Run {
    fn printed(&self, agent: &str) -> String {
        let words: usize = self.reads.iter().map(|(_, w)| w).sum();
        let mut out =
            format!("{} calls={} strayed={} pages={} words={}\n", agent, self.calls, self.strays.len(), self.reads.len(), words);
        self.reads.iter().for_each(|(path, words)| out.push_str(&format!("  read {} {}\n", words, path)));
        self.strays.iter().for_each(|(tool, what)| out.push_str(&format!("  stray {} {}\n", tool, what)));
        out
    }
}

struct Corpus {
    here: String,
    root: Option<String>,
}

impl Corpus {
    fn new(here: String, dir: &str) -> Self {
        let root = (dir != NO_CORPUS).then(|| absolute(&here, dir));
        Corpus { here, root }
    }

    fn holds(&self, path: &str) -> Option<String> {
        crate::walk::rel_under_on(self.root.as_deref()?, &absolute(&self.here, path), cfg!(windows)).map(one_line)
    }
}

fn absolute(here: &str, path: &str) -> String {
    crate::walk::lexical_on(here, path, cfg!(windows))
}

fn one_line(s: &str) -> String {
    s.lines().next().unwrap_or_default().trim_end().to_string()
}

fn field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn named(input: &Value) -> String {
    let fields = [WRITTEN_PATH, COMMAND, SEARCH_PATTERN, SEARCH_PATH];
    let said: Vec<String> =
        fields.iter().filter_map(|f| field(input, f)).map(one_line).filter(|s| !s.is_empty()).collect();
    if said.is_empty() { NOTHING_NAMED.to_string() } else { said.join(" ") }
}

// spec: drift-kit/SPEC.md §The docs reader measure — the words a read returned, the number the harness
// opens each line with left out
fn words(returned: &str) -> usize {
    returned.lines().map(|l| unnumbered(l).split_whitespace().count()).sum()
}

fn unnumbered(line: &str) -> &str {
    let digits = line.trim_start_matches(' ');
    let rest = digits.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() == digits.len() {
        return line;
    }
    rest.strip_prefix(['\t', '→']).unwrap_or(line)
}

// spec: drift-kit/SPEC.md §The docs reader measure — every call is a read in bounds, the handback or a
// stray; a line that does not parse could hide one, so it fails the read rather than being passed over
fn measure(body: &str, corpus: &Corpus) -> Result<Run, usize> {
    let mut run = Run::default();
    let (mut seen, mut pending) = (HashSet::new(), HashMap::new());
    for (n, line) in body.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let record: Value = serde_json::from_str(line).map_err(|_| n + 1)?;
        let speaker = field(&record, RECORD_TYPE);
        for block in message_blocks(&record) {
            match (speaker, field(block, RECORD_TYPE)) {
                (Some(RECORD_ASSISTANT), Some(TOOL_USE_BLOCK)) => {
                    let id = field(block, TOOL_USE_ID).unwrap_or_default().to_string();
                    if !id.is_empty() && !seen.insert(id.clone()) {
                        continue;
                    }
                    let tool = field(block, "name").unwrap_or(NOTHING_NAMED);
                    if tool == TOOL_HANDBACK {
                        continue;
                    }
                    run.calls += 1;
                    let input = block.get("input").unwrap_or(&Value::Null);
                    let page = field(input, WRITTEN_PATH).filter(|_| tool == TOOL_READ).and_then(|p| corpus.holds(p));
                    match page {
                        Some(page) => {
                            pending.insert(id, page);
                        }
                        None => run.strays.push((one_line(tool), named(input))),
                    }
                }
                (Some(RECORD_USER), Some(TOOL_RESULT_BLOCK)) => {
                    let Some(page) = field(block, TOOL_RESULT_CALL).and_then(|id| pending.remove(id)) else { continue };
                    if block.get(TOOL_RESULT_ERROR).and_then(Value::as_bool) == Some(true) {
                        continue;
                    }
                    let returned = words(&content_text(block.get(RECORD_CONTENT)).unwrap_or_default());
                    match run.reads.iter_mut().find(|(p, _)| *p == page) {
                        Some((_, w)) => *w += returned,
                        None => run.reads.push((page, returned)),
                    }
                }
                _ => {}
            }
        }
    }
    Ok(run)
}

// spec: drift-kit/SPEC.md §The docs reader measure — a reader is a transcript path or a session8, and
// one that is absent is exit 3, where an operand of neither shape is exit 2
fn transcript(operand: &str) -> Result<String, Fault> {
    if operand.ends_with(TRANSCRIPT_SUFFIX) || std::path::Path::new(operand).is_file() {
        return Ok(operand.to_string());
    }
    if !crate::sessions::is_session8(operand) {
        return Err(Fault::usage(format!("{}: '{}' is neither a transcript path nor a session8\n{}", NAME, operand, USAGE)));
    }
    crate::sessions::find(&super::overhead_meter::inputs()?, operand).ok_or_else(|| {
        Fault::input(format!(
            "{}: no transcript for {}\n  help: pass its path, or set DRIFT_KIT_SESSIONS_DIR to the agent transcript dir.",
            NAME, operand
        ))
    })
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let (dir, readers) = match args {
        [dir, readers @ ..] if !readers.is_empty() => (dir, readers),
        _ => return Err(Fault::usage(USAGE)),
    };
    if dir != NO_CORPUS && !std::path::Path::new(dir).is_dir() {
        return Err(Fault::usage(format!("{}: '{}' is no directory\n{}", NAME, dir, USAGE)));
    }
    let corpus = Corpus::new(crate::walk::cwd().map_err(Fault::tool)?, dir);
    let paths = readers.iter().map(|r| transcript(r)).collect::<Result<Vec<_>, _>>()?;
    let mut out = String::new();
    for path in &paths {
        let body = std::fs::read_to_string(path)
            .map_err(|e| Fault::input(format!("{}: cannot read the transcript {}: {}", NAME, path, e)))?;
        let run = measure(&body, &corpus)
            .map_err(|n| Fault::input(format!("{}: cannot read the transcript {}: line {} is not JSON", NAME, path, n)))?;
        out.push_str(&run.printed(&crate::sessions::key(path)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(id: &str, tool: &str, input: Value) -> String {
        json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": id, "name": tool, "input": input}]}})
            .to_string()
    }

    fn result(id: &str, content: Value, failed: bool) -> String {
        json!({"type": "user", "message": {"content": [
            {"type": "tool_result", "tool_use_id": id, "is_error": failed, "content": content}]}})
        .to_string()
    }

    fn read(id: &str, path: &str, content: Value) -> String {
        format!("{}\n{}\n", call(id, "Read", json!({ "file_path": path })), result(id, content, false))
    }

    fn run(dir: &str, body: &str) -> Run {
        measure(body, &Corpus::new("/w".to_string(), dir)).expect("the transcript parses")
    }

    fn stray(tool: &str, what: &str) -> (String, String) {
        (tool.to_string(), what.to_string())
    }

    // spec: drift-kit/SPEC.md §The docs reader measure — the bounds are lexical: a climb by `..` and a
    // sibling whose name opens with the corpus's are outside, a climb that lands inside is not
    #[test]
    fn a_read_is_in_bounds_only_under_the_corpus() {
        let text = json!("1\tone two");
        for inside in ["/w/docs/a.md", "docs/a.md", "/w/docs/sub/../a.md", "/w/x/../docs/a.md"] {
            let r = run("docs", &read("t1", inside, text.clone()));
            assert_eq!((r.calls, r.strays, r.reads), (1, vec![], vec![("a.md".to_string(), 2)]), "{}", inside);
        }
        for outside in ["/w/README.md", "/w/docs/../README.md", "/w/docs-old/a.md", "/w/docs", "docs/../../docs/a.md"] {
            let r = run("/w/docs/", &read("t1", outside, text.clone()));
            assert_eq!((r.calls, r.strays, r.reads), (1, vec![stray("Read", outside)], vec![]), "{}", outside);
        }
    }

    // spec: drift-kit/SPEC.md §The docs reader measure — a search, a command and a tool the arm does
    // not know are strays, named on one line; the handback is no call at all
    #[test]
    fn every_other_call_is_a_stray_but_the_handback() {
        let body = [
            call("t1", "Grep", json!({"pattern": "init", "path": "/w/docs"})),
            call("t2", "Glob", json!({"pattern": "**/*.md"})),
            call("t3", "Bash", json!({"command": "ls docs\nls native"})),
            call("t4", "Oracle", json!({"question": "x"})),
            call("t5", "SubagentHandback", json!({"message": "q1: yes | sure"})),
        ]
        .join("\n");
        let r = run("docs", &body);
        assert_eq!(r.calls, 4);
        assert_eq!(
            r.strays,
            vec![stray("Grep", "init /w/docs"), stray("Glob", "**/*.md"), stray("Bash", "ls docs"), stray("Oracle", "-")]
        );
    }

    // spec: drift-kit/SPEC.md §The docs reader measure — a failed read returns no words and is no page;
    // a page read twice is one page paid for twice, and a call the harness records twice is one call
    #[test]
    fn a_read_is_paid_for_each_time_and_a_failed_one_never() {
        let twice = format!(
            "{}{}{}",
            read("t1", "/w/docs/a.md", json!("     1→one two\n     2→\n     3→12 three")),
            read("t2", "/w/docs/b.md", json!([{"type": "text", "text": "1\tone"}, {"type": "text", "text": "2\ttwo three"}])),
            read("t3", "/w/docs/a.md", json!("1\tone two"))
        );
        let again = format!("{}{}\n", twice, call("t3", "Read", json!({"file_path": "/w/docs/a.md"})));
        let failed = format!(
            "{}{}\n{}\n",
            again,
            call("t4", "Read", json!({"file_path": "/w/docs/none.md"})),
            result("t4", json!("File does not exist."), true)
        );
        assert_eq!(
            run("docs", &failed).printed("aaaabbbb"),
            "aaaabbbb calls=4 strayed=0 pages=2 words=9\n  read 6 a.md\n  read 3 b.md\n"
        );
    }

    // spec: drift-kit/SPEC.md §The docs reader measure — with `-` no call is in bounds
    #[test]
    fn a_no_docs_reader_strays_by_reading() {
        assert_eq!(
            run("-", &read("t1", "/w/docs/a.md", json!("1\tone"))).printed("aaaabbbb"),
            "aaaabbbb calls=1 strayed=1 pages=0 words=0\n  stray Read /w/docs/a.md\n"
        );
        assert_eq!(run("-", "").printed("aaaabbbb"), "aaaabbbb calls=0 strayed=0 pages=0 words=0\n");
    }

    #[test]
    fn a_line_that_is_not_json_fails_the_read() {
        let body = format!("{}\n{{\"type\":", call("t1", "Oracle", json!({})));
        assert_eq!(measure(&body, &Corpus::new("/w".to_string(), "-")), Err(2));
    }

    // spec: drift-kit/SPEC.md §The docs reader measure — exit 2 on an operand missing, malformed or no
    // directory, 3 on a transcript that is absent
    #[test]
    fn the_operands_refuse_by_kind() {
        let _knobs = crate::knobenv::lock();
        let status = |a: &[&str]| emit(&a.iter().map(|x| x.to_string()).collect::<Vec<_>>()).unwrap_err().status();
        assert_eq!(status(&[]), 2);
        assert_eq!(status(&["-"]), 2);
        assert_eq!(status(&["Cargo.toml", "x/missing.jsonl"]), 2);
        assert_eq!(status(&["-", "not a key"]), 2);
        assert_eq!(status(&["-", "x/missing.jsonl"]), 3);
    }
}
