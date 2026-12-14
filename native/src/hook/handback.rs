// spec: delegation-kit/SPEC.md §The handback guard — the PreToolUse member on the handback tool: it
// refuses a dispatched session's handback while a background task the session launched is live,
// read off the child's own transcript, and fails open but loud where that transcript cannot be read.
use crate::hook;
use crate::hook::binding::{
    ATTACHMENT_PROMPT, ATTACHMENT_QUEUED, RECORD_ATTACHMENT, RECORD_TYPE, RECORD_USER, CHILD_ID, CHILD_TRANSCRIPT, CHILD_TRANSCRIPT_PREFIX, LAUNCH_RESULT, LAUNCH_TASK_ID, NOTIFICATION, NOTIFICATION_TASK_ID,
    RECORD_CONTENT, RECORD_MESSAGE, STOP_TASK_ID, SUBAGENTS_DIR, TOOL_TASK_STOP, TOOL_USE_BLOCK, TRANSCRIPT_PATH,
    TRANSCRIPT_SUFFIX,
};
use serde_json::Value;

pub const NAME: &str = "handback-guard";

#[derive(Debug, PartialEq)]
enum Decision {
    None,
    Refuse(Vec<String>),
    Decline(String),
}

pub fn run(payload: Option<&Value>) -> i32 {
    if let Some(code) = hook::decline_on_fault(NAME, payload) {
        return code;
    }
    match decide(payload) {
        Decision::None => 0,
        Decision::Refuse(live) => hook::block(NAME, &refusal(&live)),
        Decision::Decline(reason) => hook::decline(NAME, &reason, payload),
    }
}

// spec: delegation-kit/SPEC.md §The handback guard — outside a child no decision; an unreadable
// transcript or a line that does not parse is the decline, never a refusal
fn decide(payload: Option<&Value>) -> Decision {
    let Some(child) = payload.and_then(|d| d.get(CHILD_ID)).and_then(Value::as_str).filter(|c| !c.is_empty()) else {
        return Decision::None;
    };
    let Some(path) = transcript(payload, child) else {
        return Decision::Decline("the payload names no transcript, so the child's own launches cannot be read".to_string());
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => return Decision::Decline(format!("the child transcript {} cannot be read: {}", path, e)),
    };
    match live_tasks(&text) {
        Err(line) => Decision::Decline(format!("line {} of the child transcript {} does not parse", line, path)),
        Ok(live) if live.is_empty() => Decision::None,
        Ok(live) => Decision::Refuse(live),
    }
}

// spec: delegation-kit/SPEC.md §The handback guard — the emitting child's own transcript: the child
// transcript where the payload names one, else the transcript path where it is already the child's,
// else the child's name under the session's subagents directory
fn transcript(payload: Option<&Value>, child: &str) -> Option<String> {
    let named = |key: &str| payload.and_then(|d| d.get(key)).and_then(Value::as_str).filter(|p| !p.is_empty());
    if let Some(p) = named(CHILD_TRANSCRIPT) {
        return Some(p.to_string());
    }
    let session = named(TRANSCRIPT_PATH)?;
    let own = format!("{}{}{}", CHILD_TRANSCRIPT_PREFIX, child, TRANSCRIPT_SUFFIX);
    if session.rsplit(['/', '\\']).next() == Some(own.as_str()) {
        return Some(session.to_string());
    }
    let stem = session.strip_suffix(TRANSCRIPT_SUFFIX).unwrap_or(session);
    Some(format!("{}/{}/{}", stem, SUBAGENTS_DIR, own))
}

// spec: delegation-kit/SPEC.md §The handback guard — an own live task, and a notification counted
// only as a record of its own; `Err` is the first line that does not parse, numbered from one
fn live_tasks(text: &str) -> Result<Vec<String>, usize> {
    let mut live: Vec<String> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line).map_err(|_| n + 1)?;
        if let Some(id) = v.get(LAUNCH_RESULT).and_then(|r| r.get(LAUNCH_TASK_ID)).and_then(Value::as_str) {
            if !id.is_empty() && !live.iter().any(|l| l == id) {
                live.push(id.to_string());
            }
            continue;
        }
        if let Some(s) = notification(&v) {
            for id in notified(s) {
                live.retain(|l| l != id);
            }
            continue;
        }
        if let Some(Value::Array(blocks)) = v.get(RECORD_MESSAGE).and_then(|m| m.get(RECORD_CONTENT)) {
            for b in blocks {
                let is_stop = b.get("type").and_then(Value::as_str) == Some(TOOL_USE_BLOCK)
                    && b.get("name").and_then(Value::as_str) == Some(TOOL_TASK_STOP);
                if let Some(id) = b.get("input").and_then(|i| i.get(STOP_TASK_ID)).and_then(Value::as_str).filter(|_| is_stop) {
                    live.retain(|l| l != id);
                }
            }
        }
    }
    Ok(live)
}

// spec: delegation-kit/SPEC.md §The handback guard — a notification's text, read off its two
// recorded shapes only, so a record echoing one completes nothing
fn notification(v: &Value) -> Option<&str> {
    let open = format!("<{}>", NOTIFICATION);
    match v.get(RECORD_TYPE).and_then(Value::as_str) {
        Some(RECORD_USER) => v
            .get(RECORD_MESSAGE)
            .and_then(|m| m.get(RECORD_CONTENT))
            .and_then(Value::as_str)
            .filter(|s| s.contains(&open)),
        Some(RECORD_ATTACHMENT) => v
            .get(RECORD_ATTACHMENT)
            .filter(|a| a.get(RECORD_TYPE).and_then(Value::as_str) == Some(ATTACHMENT_QUEUED))
            .and_then(|a| a.get(ATTACHMENT_PROMPT))
            .and_then(Value::as_str)
            .filter(|s| s.trim_start().starts_with(&open)),
        _ => None,
    }
}

// spec: delegation-kit/SPEC.md §The handback guard — the ids a record's notification elements
// carry, each read from its opening tag to its closing one, so an id quoted outside one counts for nothing
fn notified(s: &str) -> Vec<&str> {
    let (open, close) = (format!("<{}>", NOTIFICATION), format!("</{}>", NOTIFICATION));
    let (id_open, id_close) = (format!("<{}>", NOTIFICATION_TASK_ID), format!("</{}>", NOTIFICATION_TASK_ID));
    s.split(open.as_str())
        .skip(1)
        .filter_map(|rest| rest.split_once(close.as_str()).map(|(element, _)| element))
        .flat_map(|element| {
            element
                .split(id_open.as_str())
                .skip(1)
                .filter_map(|r| r.split_once(id_close.as_str()).map(|(id, _)| id.trim()))
                .collect::<Vec<_>>()
        })
        .collect()
}

// spec: delegation-kit/SPEC.md §The handback guard — the live ids and the two exits, neither of
// which hands back over the task
fn refusal(live: &[String]) -> String {
    format!(
        "handback refused: background tasks this session launched are still live: {}. A dispatched session never hands back over running work. \
         Two ways forward: await each in-turn on its own artifact, one foreground wait whose loop ends when its condition goes true, then hand back; \
         or, where a task is this session's own wait and nothing will make its condition true, stop it by its id with {} \
         (an observer wrote nothing, so stopping it loses nothing).",
        live.join(","),
        TOOL_TASK_STOP
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAUNCH_T1: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u1","content":"running in background"}]},"toolUseResult":{"backgroundTaskId":"t1","stdout":""}}"#;
    const LAUNCH_T2: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u2","content":"running in background"}]},"toolUseResult":{"backgroundTaskId":"t2","stdout":""}}"#;
    const DONE_T1: &str = r#"{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"}}"#;
    const DONE_T2_QUOTING_T1: &str = r#"{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>t2</task-id>\n<status>completed</status>\n</task-notification>\nearlier: <task-id>t1</task-id> was running"}}"#;
    const STOP_T1: &str = r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"u3","name":"TaskStop","input":{"task_id":"t1"}}]}}"#;
    const QUOTED_T1: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u4","content":"<task-notification>\n<task-id>t1</task-id>"}]},"toolUseResult":{"file":{"content":"<task-notification><task-id>t1</task-id>"}}}"#;
    const QUEUED_DONE_T1: &str = r#"{"type":"attachment","attachment":{"type":"queued_command","prompt":"<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"}}"#;
    const QUEUED_QUOTE_T1: &str = r#"{"type":"attachment","attachment":{"type":"queued_command","prompt":"is <task-notification><task-id>t1</task-id> done?"}}"#;
    const BLOB_ECHO_T1: &str = r#"{"type":"api-request-blob","message":{"role":"user","content":"<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"},"attachment":{"type":"queued_command","prompt":"<task-notification>\n<task-id>t1</task-id>"}}"#;

    // comment-tier-exempt: one scratch root per case, so parallel cases never share a transcript
    struct Scratch(std::path::PathBuf);

    impl Scratch {
        fn new(case: &str) -> Scratch {
            let d = std::env::temp_dir().join(format!("cw-handback-{}-{}", std::process::id(), case));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).expect("scratch must be creatable");
            Scratch(d)
        }
        fn at(&self, rel: &str) -> String {
            crate::walk::child(&self.0, rel).display().to_string()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn payload(child: Option<&str>, transcript: &str) -> Value {
        let mut d = serde_json::json!({"hook_event_name": "PreToolUse", "tool_name": "SubagentHandback", "transcript_path": transcript});
        if let Some(c) = child {
            d["agent_id"] = Value::from(c);
        }
        d
    }

    fn child_transcript(s: &Scratch, lines: &[&str]) -> String {
        let dir = s.at("session/subagents");
        std::fs::create_dir_all(&dir).expect("subagents dir");
        let p = s.at("session/subagents/agent-a1.jsonl");
        std::fs::write(&p, lines.join("\n") + "\n").expect("transcript");
        p
    }

    // spec: delegation-kit/SPEC.md §The handback guard — a launch with no later end refuses naming
    // its id; a notification in either recorded shape, or a stop call, naming it allows; a tool
    // result, queued prompt or request blob quoting a notification completes nothing
    #[test]
    fn a_launch_with_no_later_end_refuses_and_a_named_end_allows() {
        for (case, lines, want) in [
            ("red", vec![LAUNCH_T1], Decision::Refuse(vec!["t1".to_string()])),
            ("notified", vec![LAUNCH_T1, DONE_T1], Decision::None),
            ("notified-queued", vec![LAUNCH_T1, QUEUED_DONE_T1], Decision::None),
            ("queued-quote", vec![LAUNCH_T1, QUEUED_QUOTE_T1], Decision::Refuse(vec!["t1".to_string()])),
            ("blob-echo", vec![LAUNCH_T1, BLOB_ECHO_T1], Decision::Refuse(vec!["t1".to_string()])),
            ("stopped", vec![LAUNCH_T1, STOP_T1], Decision::None),
            ("quoted", vec![LAUNCH_T1, QUOTED_T1], Decision::Refuse(vec!["t1".to_string()])),
            ("two-one-live", vec![LAUNCH_T1, LAUNCH_T2, DONE_T1], Decision::Refuse(vec!["t2".to_string()])),
            ("quoted-beside-a-notification", vec![LAUNCH_T1, LAUNCH_T2, DONE_T2_QUOTING_T1], Decision::Refuse(vec!["t1".to_string()])),
            ("none", vec![DONE_T1], Decision::None),
        ] {
            let s = Scratch::new(case);
            child_transcript(&s, &lines);
            let session = s.at("session.jsonl");
            assert_eq!(decide(Some(&payload(Some("a1"), &session))), want, "case {}", case);
        }
        let text = refusal(&["t2".to_string()]);
        for part in ["handback refused", "t2", "await each in-turn on its own artifact", "stop it by its id with TaskStop"] {
            assert!(text.contains(part), "the refusal lacks '{}': {}", part, text);
        }
        assert!(!text.contains("then hand back over"), "the refusal names no exit handing back over the task");
    }

    // spec: delegation-kit/SPEC.md §The handback guard — the transcript is found through each route:
    // the child transcript key, a transcript path already the child's, and the derived child name
    #[test]
    fn the_childs_own_transcript_is_found_through_each_route() {
        let s = Scratch::new("routes");
        let own = child_transcript(&s, &[LAUNCH_T1]);
        let red = Decision::Refuse(vec!["t1".to_string()]);
        let mut keyed = payload(Some("a1"), &s.at("elsewhere.jsonl"));
        keyed["agent_transcript_path"] = Value::from(own.as_str());
        assert_eq!(decide(Some(&keyed)), red, "the child transcript key");
        assert_eq!(decide(Some(&payload(Some("a1"), &own))), red, "a transcript path already the child's");
        assert_eq!(decide(Some(&payload(Some("a1"), &s.at("session.jsonl")))), red, "the derived child name");
    }

    // spec: delegation-kit/SPEC.md §The handback guard — no child id is no decision; a missing
    // transcript and a malformed line decline rather than refuse
    #[test]
    fn outside_a_child_no_decision_and_an_unreadable_transcript_declines() {
        let s = Scratch::new("degraded");
        assert_eq!(decide(Some(&payload(None, &s.at("session.jsonl")))), Decision::None);
        assert_eq!(decide(Some(&payload(Some(""), &s.at("session.jsonl")))), Decision::None);
        assert_eq!(decide(None), Decision::None);
        assert!(matches!(decide(Some(&payload(Some("a1"), &s.at("session.jsonl")))), Decision::Decline(r) if r.contains("cannot be read")));
        child_transcript(&s, &[LAUNCH_T1, "{not json"]);
        assert!(matches!(decide(Some(&payload(Some("a1"), &s.at("session.jsonl")))), Decision::Decline(r) if r.contains("line 2")));
        let bare = serde_json::json!({"hook_event_name": "PreToolUse", "agent_id": "a1"});
        assert!(matches!(decide(Some(&bare)), Decision::Decline(r) if r.contains("names no transcript")));
    }
}
