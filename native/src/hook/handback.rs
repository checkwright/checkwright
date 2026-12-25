// spec: delegation-kit/SPEC.md §The handback guard — the PreToolUse member on the handback tool: it
// refuses a dispatched session's handback while work the session launched is live, read off the
// child's own transcript, and fails open but loud where that transcript cannot be read.
use crate::evidence::{WAIT_DONE, WAIT_LIMIT, WAIT_PID};
use crate::hook;
use crate::hook::binding::{child_id, TOOL_TASK_STOP};
use crate::hook::launches::{self, Kind, Unread};
use serde_json::Value;

pub const NAME: &str = "handback-guard";

#[derive(Debug, PartialEq)]
enum Decision {
    None,
    Refuse(Vec<(Kind, String)>),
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
    let Some(child) = payload.and_then(child_id) else {
        return Decision::None;
    };
    let Some(path) = payload.and_then(|p| crate::hook::binding::child_transcript(p, child)) else {
        return Decision::Decline("the payload names no transcript, so the child's own launches cannot be read".to_string());
    };
    match std::fs::File::open(&path).map_err(Unread::File).and_then(|f| launches::read(std::io::BufReader::new(f), false)) {
        Err(Unread::File(e)) => Decision::Decline(format!("the child transcript {} cannot be read: {}", path, e)),
        Err(Unread::Line(line)) => Decision::Decline(format!("line {} of the child transcript {} does not parse", line, path)),
        Ok(r) => {
            let live = live(r);
            if live.is_empty() { Decision::None } else { Decision::Refuse(live) }
        }
    }
}

// spec: delegation-kit/SPEC.md §The handback guard — every launch form alike, each launched and since
// then ended by nothing the shared reader takes as an end; one of unknown status is live until a stop
// call names it, and a call with no result yet has launched nothing
fn live(r: launches::Reading) -> Vec<(Kind, String)> {
    r.launches.into_iter().filter(|l| !l.pending && !l.named && l.end.is_none()).map(|l| (l.kind, l.id)).collect()
}

// spec: delegation-kit/SPEC.md §The handback guard — the live launches, the wait of each form among
// them and the stop, none of which hands back over the work
fn refusal(live: &[(Kind, String)]) -> String {
    let any = |kinds: &[Kind]| live.iter().any(|(kind, _)| kinds.contains(kind));
    let named: Vec<String> = live.iter().map(|(kind, id)| format!("{} {}", kind.word(), id)).collect();
    let mut said = format!(
        "handback refused: work this session launched is still live: {}. A dispatched session never hands back over running work.",
        named.join(", ")
    );
    if any(&[Kind::Command, Kind::Monitor]) {
        said.push_str(&format!(" A command or a monitor: await each in-turn on its own artifact, one foreground wait whose loop ends when its condition goes true or at a time limit of yours, `{WAIT_DONE}`, or `{WAIT_PID}` on a recorded pid, then hand back once the condition holds."));
    }
    if any(&[Kind::Agent]) {
        said.push_str(&format!(" An agent: end the turn without this call and hand back on its completion notification; where a launch record of its own names a live producer, wait in-turn on that pid first, `{WAIT_PID}`."));
    }
    if any(&[Kind::Command, Kind::Monitor, Kind::Agent]) {
        said.push_str(&format!(" {WAIT_LIMIT}"));
    }
    if any(&[Kind::Unknown]) {
        said.push_str(" A launch whose status this hook does not know: await its completion notification, or stop it by its id.");
    }
    said.push_str(&format!(" Where one is this session's own wait and nothing will make its condition true, stop it by its id with {}.", TOOL_TASK_STOP));
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAUNCH_T1: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u1","content":"running in background"}]},"toolUseResult":{"backgroundTaskId":"t1","stdout":""}}"#;
    const LAUNCH_T2: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u2","content":"running in background"}]},"toolUseResult":{"backgroundTaskId":"t2","stdout":""}}"#;
    const DONE_T1: &str = r#"{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"}}"#;
    const DONE_T2_QUOTING_T1: &str = r#"{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>t2</task-id>\n<status>completed</status>\n</task-notification>\nearlier: <task-id>t1</task-id> was running"}}"#;
    const STOP_T1: &str = r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"u3","name":"TaskStop","input":{"task_id":"t1"}}]}}"#;
    const STOPPED: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u3","content":"stopped"}]}}"#;
    const NOT_RUNNING: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u3","is_error":true,"content":"Task t1 is not running (status: completed)"}]}}"#;
    const NOT_FOUND: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u3","is_error":true,"content":"No task found with ID: t1"}]}}"#;
    const REFUSED_STOP: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u3","is_error":true,"content":"PreToolUse:TaskStop hook error: t1 is not running here"}]}}"#;
    const FAILED_STOP: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u3","is_error":true,"content":"the stop could not be sent"}]}}"#;
    const QUOTED_T1: &str = r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"u4","content":"<task-notification>\n<task-id>t1</task-id>"}]},"toolUseResult":{"file":{"content":"<task-notification><task-id>t1</task-id>"}}}"#;
    const QUEUED_DONE_T1: &str = r#"{"type":"attachment","attachment":{"type":"queued_command","prompt":"<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"}}"#;
    const QUEUED_QUOTE_T1: &str = r#"{"type":"attachment","attachment":{"type":"queued_command","prompt":"is <task-notification><task-id>t1</task-id> done?"}}"#;
    const ASKED_ABOUT_T1: &str = r#"{"type":"user","message":{"role":"user","content":"why did it say <task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification> here?"}}"#;
    const SUMMARY_OF_T1: &str = r#"{"type":"user","isCompactSummary":true,"message":{"role":"user","content":"<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"}}"#;
    const EMBEDDED_DONE_T1: &str = r#"{"type":"user","isMeta":true,"message":{"role":"user","content":"[SYSTEM NOTIFICATION - x]\nA task ended.\n<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"}}"#;
    const PEER_QUOTE_T1: &str = r#"{"type":"user","isMeta":true,"message":{"role":"user","content":"A peer wrote:\n<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"}}"#;
    const EVENT_OF_T1: &str = r#"{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>t1</task-id>\n<summary>s</summary>\n</task-notification>"}}"#;
    const RESULT_NAMING_T1: &str = r#"{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>t2</task-id>\n<status>completed</status>\n<result><task-id>t1</task-id></result>\n</task-notification>"}}"#;
    const BLOB_ECHO_T1: &str = r#"{"type":"api-request-blob","message":{"role":"user","content":"<task-notification>\n<task-id>t1</task-id>\n<status>completed</status>\n</task-notification>"},"attachment":{"type":"queued_command","prompt":"<task-notification>\n<task-id>t1</task-id>"}}"#;

    // comment-tier-exempt: one scratch root per case, so parallel cases never share a transcript
    struct Scratch(crate::scratch::Scratch);

    impl Scratch {
        fn new(case: &str) -> Scratch {
            let d = crate::scratch::temp(format!("cw-handback-{}-{}", std::process::id(), case));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).expect("scratch must be creatable");
            Scratch(d)
        }
        fn at(&self, rel: &str) -> String {
            crate::walk::child(&self.0, rel).display().to_string()
        }
    }

    fn command(id: &str) -> Decision {
        Decision::Refuse(vec![(Kind::Command, id.to_string())])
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
    // its id; a notification in either recorded shape naming it, or a stop whose result says it ended,
    // allows; a stop refused, failed or unanswered ends nothing, nor does a quoted notification
    #[test]
    fn a_launch_with_no_later_end_refuses_and_a_named_end_allows() {
        for (case, lines, want) in [
            ("red", vec![LAUNCH_T1], command("t1")),
            ("notified", vec![LAUNCH_T1, DONE_T1], Decision::None),
            ("notified-queued", vec![LAUNCH_T1, QUEUED_DONE_T1], Decision::None),
            ("queued-quote", vec![LAUNCH_T1, QUEUED_QUOTE_T1], command("t1")),
            ("user-quote", vec![LAUNCH_T1, ASKED_ABOUT_T1], command("t1")),
            ("summary", vec![LAUNCH_T1, SUMMARY_OF_T1], command("t1")),
            ("embedded", vec![LAUNCH_T1, EMBEDDED_DONE_T1], Decision::None),
            ("peer-quote", vec![LAUNCH_T1, PEER_QUOTE_T1], command("t1")),
            ("no-status", vec![LAUNCH_T1, EVENT_OF_T1], command("t1")),
            ("named-in-a-result", vec![LAUNCH_T1, LAUNCH_T2, RESULT_NAMING_T1], command("t1")),
            ("blob-echo", vec![LAUNCH_T1, BLOB_ECHO_T1], command("t1")),
            ("stopped", vec![LAUNCH_T1, STOP_T1, STOPPED], Decision::None),
            ("stopped-once-ended", vec![LAUNCH_T1, STOP_T1, NOT_RUNNING], Decision::None),
            ("stopped-once-gone", vec![LAUNCH_T1, STOP_T1, NOT_FOUND], Decision::None),
            ("stop-refused", vec![LAUNCH_T1, STOP_T1, REFUSED_STOP], command("t1")),
            ("stop-failed", vec![LAUNCH_T1, STOP_T1, FAILED_STOP], command("t1")),
            ("stop-unanswered", vec![LAUNCH_T1, STOP_T1], command("t1")),
            ("quoted", vec![LAUNCH_T1, QUOTED_T1], command("t1")),
            ("two-one-live", vec![LAUNCH_T1, LAUNCH_T2, DONE_T1], command("t2")),
            ("quoted-beside-a-notification", vec![LAUNCH_T1, LAUNCH_T2, DONE_T2_QUOTING_T1], command("t1")),
            ("none", vec![DONE_T1], Decision::None),
        ] {
            let s = Scratch::new(case);
            child_transcript(&s, &lines);
            let session = s.at("session.jsonl");
            assert_eq!(decide(Some(&payload(Some("a1"), &session))), want, "case {}", case);
        }
    }

    // spec: delegation-kit/SPEC.md §The handback guard — each launch form refuses while live, and its
    // own end allows, any stop call at all ending one of unknown status; a bounded monitor's last
    // notice ends it with no status, and a call with no result yet launched nothing
    #[test]
    fn every_launch_form_refuses_while_it_is_live_and_allows_once_it_ended() {
        let at = |line: &str, time: &str| line.replacen('{', &format!(r#"{{"timestamp":"2026-01-31T{}Z","#, time), 1);
        let launch = |result: &str| at(&format!(r#"{{"type":"user","message":{{"role":"user","content":[]}},"toolUseResult":{}}}"#, result), "14:00:00.000");
        let notice = |id: &str, more: &str| format!(r#"{{"type":"user","message":{{"role":"user","content":"<task-notification>\n<task-id>{}</task-id>\n{}\n</task-notification>"}}}}"#, id, more);
        let stop = |id: &str| STOP_T1.replace(r#""t1""#, &format!(r#""{}""#, id));
        for (case, kind, id, result) in [
            ("command", Kind::Command, "b1", r#"{"backgroundTaskId":"b1"}"#),
            ("agent", Kind::Agent, "a7", r#"{"isAsync":true,"status":"async_launched","agentId":"a7"}"#),
            ("remote", Kind::Agent, "r1", r#"{"status":"remote_launched","taskId":"r1"}"#),
            ("revived", Kind::Agent, "a8", r#"{"success":true,"resumedAgentId":"a8"}"#),
            ("monitor", Kind::Monitor, "m1", r#"{"taskId":"m1","timeoutMs":60000,"persistent":false}"#),
            ("unknown", Kind::Unknown, "x1", r#"{"status":"later","agentId":"x1"}"#),
        ] {
            let s = Scratch::new(&format!("form-{}", case));
            let session = s.at("session.jsonl");
            let told = |lines: &[&str]| {
                child_transcript(&s, lines);
                decide(Some(&payload(Some("a1"), &session)))
            };
            let live = launch(result);
            let refused = Decision::Refuse(vec![(kind, id.to_string())]);
            assert_eq!(told(&[&live]), refused, "{} live", case);
            assert_eq!(told(&[&live, &notice(id, "<status>completed</status>")]), Decision::None, "{} notified", case);
            assert_eq!(told(&[&live, &stop(id), STOPPED]), Decision::None, "{} stopped", case);
            for (what, lines) in [("unanswered", vec![live.as_str(), &stop(id)]), ("refused", vec![&live, &stop(id), REFUSED_STOP])] {
                let want = if kind == Kind::Unknown { Decision::None } else { Decision::Refuse(vec![(kind, id.to_string())]) };
                assert_eq!(told(&lines), want, "{} with its stop {}", case, what);
            }
            assert_eq!(told(&[&live, &notice("other", "<status>completed</status>")]), refused, "{} beside another's end", case);
            let event = notice(id, "<event>a line</event>");
            assert_eq!(told(&[&live, &at(&event, "14:00:30.000")]), refused, "{} at an event", case);
            let past = if kind == Kind::Monitor { Decision::None } else { refused };
            assert_eq!(told(&[&live, &at(&event, "14:01:00.000")]), past, "{} at a notice past a bound", case);
        }
        let s = Scratch::new("pending");
        child_transcript(&s, &[r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"u9","name":"Agent","input":{"description":"look"}}]}}"#]);
        assert_eq!(decide(Some(&payload(Some("a1"), &s.at("session.jsonl")))), Decision::None);
    }

    // spec: delegation-kit/SPEC.md §The handback guard — the refusal names each live launch by its
    // form and the wait of the forms present alone
    #[test]
    fn the_refusal_names_the_wait_of_each_form_it_holds() {
        let (artifact, notified, unknown) = ("await each in-turn on its own artifact", "end the turn without this call", "whose status this hook does not know");
        for (kind, named, holds, lacks) in [
            (Kind::Command, "command t2", artifact, [notified, unknown]),
            (Kind::Monitor, "monitor t2", artifact, [notified, unknown]),
            (Kind::Agent, "agent t2", notified, [artifact, unknown]),
            (Kind::Unknown, "launch t2", unknown, [artifact, notified]),
        ] {
            let text = refusal(&[(kind, "t2".to_string())]);
            for part in ["handback refused", named, holds, "stop it by its id with TaskStop"] {
                assert!(text.contains(part), "the refusal lacks '{}': {}", part, text);
            }
            for part in lacks {
                assert!(!text.contains(part), "{} is no wait of this form: {}", part, text);
            }
            assert_eq!(text.contains(WAIT_LIMIT), named != "launch t2", "the loop and what it owes stand together: {}", text);
            assert!(!text.contains("then hand back over"), "the refusal names no exit handing back over the work");
        }
    }

    // spec: delegation-kit/SPEC.md §The handback guard — the transcript is found through each route:
    // the child transcript key, a transcript path already the child's, and the derived child name
    #[test]
    fn the_childs_own_transcript_is_found_through_each_route() {
        let s = Scratch::new("routes");
        let own = child_transcript(&s, &[LAUNCH_T1]);
        let red = command("t1");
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
