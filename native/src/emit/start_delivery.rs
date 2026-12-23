// spec: context-kit/SPEC.md §The load report — what each session-start hook delivered at the last
// start, read from the record the harness kept and never by running the hook
use super::instruction_imports;
use crate::hook::binding::{self, HOOK_OUTPUT_LIMIT};
use serde_json::Value;
use std::path::Path;

struct Record {
    start: String,
    command: String,
    output: String,
}

// spec: gate-sdk/SPEC.md §The hook contract — the output as the hook printed it, or the context an
// envelope carried
fn record(line: &str) -> Option<Record> {
    if !line.contains(binding::EVENT_SESSION_START) {
        return None;
    }
    let v = serde_json::from_str::<Value>(line).ok()?;
    let left = v.get(binding::RECORD_ATTACHMENT)?;
    let named = |key: &str| left.get(key).and_then(Value::as_str).unwrap_or("");
    let start = named(binding::ATTACHMENT_HOOK_NAME);
    let source = start.strip_prefix(binding::EVENT_SESSION_START)?.strip_prefix(':')?;
    if named(binding::RECORD_TYPE) != binding::ATTACHMENT_HOOK || source.is_empty() {
        return None;
    }
    let printed = named(binding::ATTACHMENT_STDOUT);
    let output = if printed.is_empty() || printed.trim_start().starts_with('{') { named(binding::RECORD_CONTENT) } else { printed };
    Some(Record { start: start.to_string(), command: named(binding::COMMAND).to_string(), output: output.to_string() })
}

fn answers(line: &str) -> bool {
    line.contains(binding::RECORD_ASSISTANT)
        && serde_json::from_str::<Value>(line)
            .is_ok_and(|v| v.get(binding::RECORD_TYPE).and_then(Value::as_str) == Some(binding::RECORD_ASSISTANT))
}

// spec: context-kit/SPEC.md §The load report — the last start's records: the ones of one source with
// no answer of the model between them
fn last_start(body: &str) -> Vec<Record> {
    let mut out: Vec<Record> = Vec::new();
    let mut answered = false;
    for line in body.lines() {
        if let Some(r) = record(line) {
            if answered || out.last().is_some_and(|l| l.start != r.start) {
                out.clear();
            }
            answered = false;
            out.push(r);
        } else if !out.is_empty() && !answered {
            answered = answers(line);
        }
    }
    out
}

// spec: context-kit/SPEC.md §The load report — what names a rule the session did not receive: a line
// that is an import, or a whole output that is one path to a file
fn pointer(output: &str) -> Option<String> {
    let whole = output.trim();
    let names_a_file = !whole.is_empty() && !whole.contains('\n') && Path::new(whole).is_file();
    let line = output.lines().map(str::trim).find(|l| instruction_imports::sole(l));
    line.map(String::from).or_else(|| names_a_file.then(|| whole.to_string()))
}

fn row(r: &Record) -> String {
    let n = r.output.chars().count();
    let command = r.command.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = format!("hook {}: {} characters", command, n);
    if n > HOOK_OUTPUT_LIMIT {
        out.push_str(" \u{2014} cut: the session saw a head and a file path");
    }
    if let Some(p) = pointer(&r.output) {
        out.push_str(&format!(" \u{2014} a pointer: {}", p));
    }
    out.push('\n');
    out
}

pub fn block(transcript: Result<String, String>) -> String {
    let body = transcript.and_then(|t| match std::fs::read(&t) {
        Ok(b) => Ok(String::from_utf8_lossy(&b).into_owned()),
        Err(e) => Err(format!("cannot read {}: {}", t, e)),
    });
    match body {
        Err(why) => format!("start hooks: no transcript ({})\n", why),
        Ok(b) => match last_start(&b) {
            rows if rows.is_empty() => "start hooks: none recorded\n".to_string(),
            rows => rows.iter().map(row).collect(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(source: &str, command: &str, stdout: &str, content: &str) -> String {
        serde_json::json!({
            "type": "attachment",
            "attachment": {
                "type": "hook_success",
                "hookName": format!("SessionStart:{}", source),
                "command": command,
                "stdout": stdout,
                "content": content,
            }
        })
        .to_string()
    }

    const ANSWER: &str = r#"{"type":"assistant","message":{"content":[]}}"#;

    fn rows(lines: &[String]) -> String {
        last_start(&lines.join("\n")).iter().map(row).collect()
    }

    // spec: context-kit/SPEC.md §The load report — one line for each hook of the last start alone
    #[test]
    fn the_last_starts_hooks_are_read_and_an_earlier_starts_are_not() {
        let quoted = left("startup", "quoted", "x", "x").replace("hook_success", "hook_non_blocking_error");
        let lines = [
            left("startup", "one", "abc", "abc"),
            ANSWER.to_string(),
            left("startup", "two", "ab\n", "ab"),
            r#"{"type":"user","message":{"content":"SessionStart:startup"}}"#.to_string(),
            quoted,
            left("startup", "sh  -c\nthree", "", ""),
        ];
        assert_eq!(rows(&lines), "hook two: 3 characters\nhook sh -c three: 0 characters\n");
        assert_eq!(rows(&[left("startup", "one", "a", "a"), left("compact", "two", "b", "b")]), "hook two: 1 characters\n");
        assert_eq!(rows(&[]), "");
    }

    // spec: context-kit/SPEC.md §The load report — an output past the limit was cut, and one that is an
    // import or a path to a file is a pointer
    #[test]
    fn a_cut_output_and_a_pointer_are_named() {
        let at = |n: usize| rows(&[left("clear", "h", &"\u{e9}".repeat(n), "")]);
        assert_eq!(at(HOOK_OUTPUT_LIMIT), "hook h: 10000 characters\n");
        assert_eq!(at(HOOK_OUTPUT_LIMIT + 1), "hook h: 10001 characters \u{2014} cut: the session saw a head and a file path\n");
        assert_eq!(rows(&[left("clear", "h", "read:\n@docs/rules.md\n", "")]), "hook h: 21 characters \u{2014} a pointer: @docs/rules.md\n");
        assert_eq!(rows(&[left("clear", "h", "Cargo.toml\n", "")]), "hook h: 11 characters \u{2014} a pointer: Cargo.toml\n");
        assert_eq!(rows(&[left("clear", "h", "read @docs/rules.md\n", "")]), "hook h: 20 characters\n");
        assert_eq!(rows(&[left("clear", "h", "{\"hookSpecificOutput\":{}}", "@a.md")]), "hook h: 5 characters \u{2014} a pointer: @a.md\n");
    }

    #[test]
    fn a_missing_transcript_is_one_line() {
        assert_eq!(block(Err("no session".to_string())), "start hooks: no transcript (no session)\n");
        assert_eq!(block(Ok("no/such/transcript.jsonl".to_string())).lines().count(), 1);
    }
}
