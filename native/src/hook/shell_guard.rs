// spec: guard-kit/SPEC.md §The shell guard — the `PreToolUse` shell guard: the consumer's rule
// command runs first, the payload's tool selects a reader, the rule table decides with the notes and
// any consumer fault carried on its verdict, and a call nothing decided is logged.
use crate::exit;
use crate::guard::engine::{self, Cmd, Verdict};
use crate::guard::host::{self, Host};
use crate::guard::{binary_count, prior_art, reader};
use crate::hook::binding::{BACKGROUND, TOOL_INPUT, TOOL_NAME, WORKING_DIR};
use crate::hook::{self, Payload};
use crate::{proc, programs};
use serde_json::Value;
use std::io::Write;

const NAME: &str = "shell-guard";

const KNOB: &str = "GUARD_KIT_CONSUMER_RULES_CMD";

// spec: guard-kit/SPEC.md §Consumer rules — what the consumer stage returned: nothing to say, a
// decision relayed as its bytes, or a fault naming the command and what it did, which each member
// words for its own fallback.
pub(crate) enum Stage {
    Pass,
    Block(Vec<u8>),
    Decide(Vec<u8>),
    Fault(String),
}

pub fn run(payload: &Payload) -> i32 {
    let Some(p) = payload.value() else {
        return unparsed(payload.bytes());
    };
    let argv = match host::consumer_cmd() {
        Ok(a) => a,
        Err(e) => return refused(&e),
    };
    let fault = match consumer_stage("GUARD_KIT_CONSUMER_RULES_CMD", &argv, payload.bytes()) {
        Stage::Pass => None,
        Stage::Block(err) => {
            let _ = std::io::stderr().write_all(&err);
            return exit::HOOK_BLOCK;
        }
        Stage::Decide(out) => {
            let _ = std::io::stdout().write_all(&out);
            return 0;
        }
        Stage::Fault(f) => Some(format!(
            "the consumer rule command {}, so its rules did not run on this call and only guard-kit's generic rules decided it. Fix the command {} names.",
            f, KNOB
        )),
    };
    let fault = fault.as_deref();
    let selected = p.get(TOOL_NAME).and_then(Value::as_str).and_then(crate::guard::reader_for);
    let Some((reader, shell)) = selected else {
        return hook::advise(&with_fault(&unserved(p.get(TOOL_NAME)), fault));
    };
    let Some(cmd) = crate::guard::command_of(p) else {
        return hook::advise(&with_fault(
            "shell-guard: this payload's tool input carries no command string, so no rule ran and the call takes the harness's own permission path. A shell tool call sends its command in tool_input.command.",
            fault,
        ));
    };
    if let Some(c) = reader::control_byte(cmd) {
        return control_byte_block(c, fault);
    }
    let flag = p.get(TOOL_INPUT).and_then(|i| i.get(BACKGROUND));
    let background = matches!(flag, Some(Value::Bool(true))) || flag.and_then(Value::as_str) == Some("true");
    let mut host = match Host::load(background) {
        Ok(h) => h,
        Err(e) => return refused(&e),
    };
    host.payload_cwd = p.get(WORKING_DIR).and_then(Value::as_str).map(String::from);
    let mut notes: Vec<String> = match shell {
        engine::Shell::Bash => {
            [prior_art::note(&host, cmd, p.get(WORKING_DIR).and_then(Value::as_str)), binary_count::note(&host, cmd)]
                .into_iter()
                .flatten()
                .collect()
        }
        engine::Shell::PowerShell => Vec::new(),
    };
    let mut unread = Vec::new();
    let verdict = engine::decide(reader, shell, &host, &Cmd::new(cmd), &mut unread).map(|v| match v {
        Verdict::Block(m) => Verdict::Block(reader::unmark(&m)),
        Verdict::Advise(m) => Verdict::Advise(reader::unmark(&m)),
        Verdict::Allow(r) => Verdict::Allow(reader::unmark(&r)),
        Verdict::Rewrite(c, r) => Verdict::Rewrite(reader::unmark(&c), reader::unmark(&r)),
        Verdict::Unread(m) => Verdict::Unread(reader::unmark(&m)),
    });
    notes.extend(unread.iter().map(|m| reader::unmark(m)));
    let note = (!notes.is_empty()).then(|| notes.join("\n"));
    let carried = match (note, fault) {
        (Some(n), Some(f)) => Some(format!("{}\n{}", n, f)),
        (n, f) => n.or_else(|| f.map(String::from)),
    };
    let fault = carried.as_deref();
    match verdict {
        Some(Verdict::Block(m)) => {
            let code = hook::block(NAME, &m);
            if let Some(f) = fault {
                eprintln!("{}: {}", NAME, f);
            }
            code
        }
        Some(Verdict::Advise(m)) => hook::advise(&fault.map_or(m.clone(), |f| format!("{}\n{}", m, f))),
        Some(Verdict::Allow(r)) => {
            println!("{}", crate::guard::allow_envelope_with(&r, fault));
            0
        }
        Some(Verdict::Rewrite(c, r)) => {
            println!("{}", crate::guard::rewrite_envelope_with(&c, &r, fault));
            0
        }
        Some(Verdict::Unread(_)) | None => {
            host.log_fallthrough(cmd, shell);
            fault.map_or(0, hook::advise)
        }
    }
}

// spec: guard-kit/SPEC.md §The shell guard — an absent or empty payload marks a hand run and stays
// silent; one that is present but does not parse advises, naming the parse failure.
fn unparsed(bytes: &[u8]) -> i32 {
    match serde_json::from_slice::<Value>(bytes) {
        Err(e) if !bytes.iter().all(u8::is_ascii_whitespace) => hook::advise(&format!(
            "shell-guard: the hook payload does not parse as JSON ({}), so no rule ran and the call takes the harness's own permission path.",
            e
        )),
        _ => 0,
    }
}

// spec: guard-kit/SPEC.md §The shell guard — a tool no reader serves advises, naming the tool and the
// tool guard a matcher reaching it is owed.
fn unserved(tool: Option<&Value>) -> String {
    let named = match tool.and_then(Value::as_str) {
        Some(t) => format!("`{}`", t),
        None => "a payload with no tool name".to_string(),
    };
    format!(
        "shell-guard: no reader serves {}, so no rule ran. The shell guard serves the {} and {} tools; a matcher reaching another tool is wired to the tool guard (guard-kit's tool-guard member).",
        named,
        crate::hook::binding::TOOL_BASH,
        crate::hook::binding::TOOL_POWERSHELL
    )
}

fn with_fault(msg: &str, fault: Option<&str>) -> String {
    fault.map_or(msg.to_string(), |f| format!("{}\n{}", msg, f))
}

// spec: guard-kit/SPEC.md §The shell guard — a refused knob read keeps the block, with the
// refusal's own text: the refused file is the guard's own and its repair tool is never guarded.
fn refused(e: &str) -> i32 {
    hook::block(
        NAME,
        &format!("guard-kit could not read its knobs, so no command runs until the config is repaired — {}. Repair the file with the Edit tool, which this guard does not intercept.", e),
    )
}

// spec: guard-kit/SPEC.md §The shell guard — a raw control byte could forge one of the reader's own
// marks, so the command is refused before any rule reads it.
fn control_byte_block(c: u8, fault: Option<&str>) -> i32 {
    let code = hook::block(
        NAME,
        &format!("this command carries the raw control byte 0x{:02x}, which no shell needs and which could forge the guard's own marks, so no rule reads it — write the byte as an escape the shell expands (printf '\\x{:02x}'), or remove it.", c, c),
    );
    if let Some(f) = fault {
        eprintln!("{}: {}", NAME, f);
    }
    code
}

// spec: guard-kit/SPEC.md §Consumer rules — the harness's own hook protocol, spoken by the consumer's
// command: the payload bytes on stdin as received, the working directory and environment inherited.
// spec: guard-kit/SPEC.md §The tool guard — one stage for both members, each naming its own knob.
pub(crate) fn consumer_stage(knob: &'static str, argv: &[String], input: &[u8]) -> Stage {
    let Some((head, rest)) = argv.split_first() else { return Stage::Pass };
    let args: Vec<&str> = rest.iter().map(String::as_str).collect();
    let program = programs::Program::consumer(knob, head.as_str());
    let named = argv.join(" ");
    let fault = |what: String| Stage::Fault(format!("`{}` {}", named, what));
    let done = match proc::run_with_stdin_in(&program, &args, input, &proc::ChildEnv::default()) {
        Ok(d) => d,
        Err(e) => return fault(format!("could not run: {}", e)),
    };
    let (out, err) = done.streams();
    match classify(done.code(), out, err) {
        Ok(stage) => stage,
        Err(what) => fault(what.unwrap_or_else(|| format!("was killed (status {})", done.reported_code()))),
    }
}

// spec: guard-kit/SPEC.md §Consumer rules — the consumer's exit read as the harness reads a hook's;
// a fault is described here, or left `None` for a kill whose status only the caller holds.
fn classify(code: Option<i32>, out: &[u8], err: &[u8]) -> Result<Stage, Option<String>> {
    match code {
        Some(exit::HOOK_BLOCK) => Ok(Stage::Block(err.to_vec())),
        Some(0) if out.iter().all(u8::is_ascii_whitespace) => Ok(Stage::Pass),
        Some(0) => match serde_json::from_slice::<Value>(out) {
            Ok(Value::Object(_)) => Ok(Stage::Decide(out.to_vec())),
            _ => Err(Some("exited 0 with stdout that is not a JSON object".to_string())),
        },
        Some(n) => Err(Some(format!("exited {}", n))),
        None => Err(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §Consumer rules — each exit the consumer can give lands on one stage;
    // a block relays the consumer's stderr and a decision its stdout, byte for byte
    #[test]
    fn the_consumer_exit_selects_the_stage() {
        assert!(matches!(classify(Some(2), b"", b"no\n"), Ok(Stage::Block(e)) if e == b"no\n"));
        assert!(matches!(classify(Some(0), b" \n", b""), Ok(Stage::Pass)));
        let obj = br#"{"decision":"block"}"#;
        assert!(matches!(classify(Some(0), obj, b""), Ok(Stage::Decide(o)) if o == obj));
        for out in [&b"[1]"[..], b"allow", b"\"s\""] {
            assert!(matches!(classify(Some(0), out, b""), Err(Some(m)) if m.contains("not a JSON object")));
        }
        assert!(matches!(classify(Some(1), b"", b""), Err(Some(m)) if m == "exited 1"));
        assert!(matches!(classify(None, b"", b""), Err(None)));
    }

    // spec: guard-kit/SPEC.md §Consumer rules — no configured command is no consumer stage
    #[test]
    fn an_empty_consumer_command_passes() {
        assert!(matches!(consumer_stage(KNOB, &[], b"{}"), Stage::Pass));
    }

    // spec: guard-kit/SPEC.md §The shell guard — a raw control byte and a refused knob read both
    // block, a consumer fault beside them notwithstanding
    #[test]
    fn a_control_byte_and_a_refused_knob_read_block() {
        assert_eq!(control_byte_block(0x01, None), 2);
        assert_eq!(control_byte_block(0x1b, Some("the consumer rule command exited 1")), 2);
        assert_eq!(refused("the knob file is unreadable"), 2);
    }

    // spec: guard-kit/SPEC.md §The shell guard — an absent or empty payload exits 0 silently before
    // any knob or consumer command is read
    #[test]
    fn a_missing_payload_is_let_through() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&Payload { bytes: Vec::new(), value: None }), 0);
        assert_eq!(run(&Payload { bytes: b" \n".to_vec(), value: None }), 0);
    }

    // spec: guard-kit/SPEC.md §The shell guard — a present payload that does not parse exits 0 with
    // an advisory, and a tool no reader serves is named
    #[test]
    fn an_unparseable_payload_and_an_unserved_tool_advise() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&Payload { bytes: b"{not json".to_vec(), value: None }), 0);
        assert!(unserved(Some(&Value::String("Write".to_string()))).contains("`Write`"));
        assert!(unserved(None).contains("no tool name"));
        assert_eq!(with_fault("a", Some("b")), "a\nb");
    }
}
