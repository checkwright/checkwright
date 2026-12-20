// spec: guard-kit/SPEC.md §The tool guard — the before-tool-call member running the consumer's tool
// rule command under the shell guard's consumer protocol, with no generic ruleset behind it.
use crate::exit;
use crate::guard::host;
use crate::hook::shell_guard::{consumer_stage, Stage};
use crate::hook::{self, Payload};
use std::io::Write;

const NAME: &str = "tool-guard";

const KNOB: &str = "GUARD_KIT_TOOL_RULES_CMD";

pub fn run(payload: &Payload) -> i32 {
    if payload.value().is_none() {
        return 0;
    }
    let argv = match host::tool_cmd() {
        Ok(a) => a,
        Err(e) => return refused(&e, payload),
    };
    match consumer_stage("GUARD_KIT_TOOL_RULES_CMD", &argv, payload.bytes()) {
        Stage::Pass => 0,
        Stage::Block(err) => {
            let _ = std::io::stderr().write_all(&err);
            exit::HOOK_BLOCK
        }
        Stage::Decide(out) => {
            let _ = std::io::stdout().write_all(&out);
            0
        }
        Stage::Note(n) => hook::advise(&n),
        Stage::Fault(f) => hook::advise(&fault_text(&f)),
    }
}

fn fault_text(f: &str) -> String {
    format!(
        "{}: the tool rule command {}, so its rules did not run on this call and the harness's own permission system decided it. Fix the command {} names.",
        NAME, f, KNOB
    )
}

// spec: guard-kit/SPEC.md §The tool guard — a refused knob read declines and never blocks: the
// member's matcher carries the edit tools that repair the config
fn refused(e: &str, payload: &Payload) -> i32 {
    hook::decline(
        NAME,
        &format!("guard-kit could not read {}, so the tool rule command did not run — {}. Repair the knob file", KNOB, e),
        payload.value(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §The tool guard — a call with no parseable payload exits 0 before any
    // knob or command is read
    #[test]
    fn a_missing_payload_is_let_through() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&Payload { bytes: Vec::new(), value: None }), 0);
    }

    // spec: guard-kit/SPEC.md §The tool guard — a refused read and a fault each exit 0, naming the
    // knob, and never block
    #[test]
    fn a_refused_read_and_a_fault_never_block() {
        let p = Payload { bytes: b"{}".to_vec(), value: Some(serde_json::json!({"hook_event_name": "PreToolUse"})) };
        assert_eq!(refused("the knob file is malformed", &p), 0);
        let t = fault_text("`x` exited 1");
        assert!(t.contains(KNOB) && t.contains("`x` exited 1"), "{}", t);
    }
}
