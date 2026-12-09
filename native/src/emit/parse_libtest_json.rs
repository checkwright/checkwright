// spec: evidence-kit/SPEC.md §Layout and configuration — `parse-libtest-json`: libtest's JSON event
// stream to one scenario per test, `time=` appended from the event's `exec_time`
// spec: gate-sdk/SPEC.md §The non-gate arm — an empty roster of the *happens to read nothing*
// kind: the log path arrives on argv and the arm resolves no kit knob
use crate::exit::Fault;

pub const KNOBS: &[&str] = &[];
pub const USAGE: &str = "usage: --emit parse-libtest-json <log>";

// spec: evidence-kit/SPEC.md §Layout and configuration — a test event's name and status where it is
// terminal, with its time where it carries one; every other line is none
fn terminal(line: &str) -> Option<(String, &'static str, Option<String>)> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    if v.get("type")?.as_str()? != "test" {
        return None;
    }
    let status = match v.get("event")?.as_str()? {
        "ok" => "pass",
        "failed" | "timeout" => "fail",
        "ignored" => "ignore",
        _ => return None,
    };
    let name = v.get("name")?.as_str()?.to_string();
    let time = v
        .get("exec_time")
        .and_then(serde_json::Value::as_f64)
        .filter(|t| t.is_finite() && *t >= 0.0)
        .map(|t| t.to_string());
    Some((name, status, time))
}

fn scenarios(text: &str) -> String {
    render(text.lines().filter_map(terminal))
}

// spec: evidence-kit/SPEC.md §Layout and configuration — one line per test in first-seen order, a
// name's last observation its status; `parse-junit` collapses its testcases through it too
pub fn render(observed: impl Iterator<Item = (String, &'static str, Option<String>)>) -> String {
    let mut rows: Vec<(String, &'static str, Option<String>)> = Vec::new();
    for (name, status, time) in observed {
        match rows.iter_mut().find(|(n, _, _)| *n == name) {
            Some(slot) => *slot = (name, status, time),
            None => rows.push((name, status, time)),
        }
    }
    let mut out = String::new();
    for (name, status, time) in rows {
        out.push_str(&name);
        out.push(' ');
        out.push_str(status);
        if let Some(t) = time {
            out.push_str(" time=");
            out.push_str(&t);
        }
        out.push('\n');
    }
    out
}

// spec: evidence-kit/SPEC.md §The evidence adapters — the log is the arm's only positional
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let log = args.first().map(String::as_str).unwrap_or("");
    if log.is_empty() {
        return Err(Fault::usage(format!("needs a <log>\n{}", USAGE)));
    }
    if !std::path::Path::new(log).is_file() {
        return Err(Fault::refused(format!("log not found: {}", log)));
    }
    let text = super::read_text(log).map_err(|m| Fault::reading(log, m))?;
    Ok(scenarios(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: evidence-kit/SPEC.md §Layout and configuration — each terminal event's status, with and
    // without its time
    #[test]
    fn each_terminal_event_maps_to_its_status() {
        let log = concat!(
            "{ \"type\": \"test\", \"name\": \"t::a\", \"event\": \"ok\", \"exec_time\": 0.00000042 }\n",
            "{ \"type\": \"test\", \"name\": \"t::b\", \"event\": \"failed\", \"exec_time\": 1.5, \"stdout\": \"x\" }\n",
            "{ \"type\": \"test\", \"name\": \"t::c\", \"event\": \"ignored\" }\n",
            "{ \"type\": \"test\", \"name\": \"t::d\", \"event\": \"timeout\" }\n",
            "{ \"type\": \"test\", \"name\": \"t::e\", \"event\": \"ok\" }\n",
        );
        assert_eq!(scenarios(log), "t::a pass time=0.00000042\nt::b fail time=1.5\nt::c ignore\nt::d fail\nt::e pass\n");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — interleaved build output, a suite or
    // started event and a malformed JSON line are skipped, and a name keeps its last terminal event
    #[test]
    fn every_other_line_is_skipped_and_a_name_keeps_its_last_event() {
        let log = concat!(
            "   Compiling demo v0.1.0\n",
            "{ \"type\": \"suite\", \"event\": \"started\", \"test_count\": 2 }\n",
            "{ \"type\": \"test\", \"event\": \"started\", \"name\": \"t::a\" }\n",
            "{ \"type\": \"test\", \"name\": \"t::a\", \"event\": \"timeout\" }\n",
            "{ \"type\": \"test\", \"name\": \"t::b\", \"event\": \"ok\"\n",
            "running 2 tests\n",
            "{ \"type\": \"bench\", \"name\": \"t::z\", \"event\": \"ok\" }\n",
            "{ \"type\": \"test\", \"name\": \"t::a\", \"event\": \"ok\", \"exec_time\": 61 }\n",
            "{ \"type\": \"suite\", \"event\": \"ok\", \"passed\": 1, \"exec_time\": 61.2 }\n",
        );
        assert_eq!(scenarios(log), "t::a pass time=61\n");
        assert_eq!(scenarios("no events at all\n"), "");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — no operand is a usage refusal and a log
    // that does not resolve is exit 2
    #[test]
    fn a_missing_log_fails_closed() {
        assert_eq!(emit(&[]).unwrap_err().status(), 2);
        assert_eq!(emit(&["/nonexistent/run.log".to_string()]).unwrap_err().status(), 2);
    }
}
