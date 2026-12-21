// spec: context-kit/SPEC.md §The agent brief — the child-start member: the carried rules for the
// child's type, then each agent command's output, as one context envelope; it never fails a start.
use crate::hook::{self, binding, carry, session_context, Payload};
use crate::walk;
use serde_json::Value;

pub const NAME: &str = "agent-context";

pub const COMMANDS_KNOB: &str = "CONTEXT_KIT_AGENT_COMMANDS";
pub const BUDGET_KNOB: &str = "CONTEXT_KIT_AGENT_BUDGET";

pub const KNOBS: &[&str] = &[carry::FILE_KNOB, carry::ROLES_KNOB, COMMANDS_KNOB, BUDGET_KNOB];

struct Knobs {
    carry: carry::Knobs,
    commands: Vec<String>,
    budget: Option<usize>,
}

fn knobs() -> Result<Knobs, String> {
    Ok(Knobs {
        carry: carry::knobs()?,
        commands: walk::knob_array(COMMANDS_KNOB)?,
        budget: session_context::budget_bytes(BUDGET_KNOB, &walk::knob_scalar(BUDGET_KNOB)?)?,
    })
}

pub fn run(payload: &Payload) -> i32 {
    let k = match knobs() {
        Ok(k) => k,
        Err(e) => return hook::decline(NAME, &e, payload.value()),
    };
    let rules = carry::print(&carry::for_agent(&carry::load(&k.carry), &child_type(payload.value())));
    let commands = session_context::command_lines(&session_context::run_commands(&k.commands, "CONTEXT_KIT_AGENT_COMMANDS"));
    if let Some(text) = brief(&rules, &commands, k.budget) {
        println!("{}", binding::context_envelope(binding::EVENT_CHILD_START, &text));
    }
    0
}

fn child_type(payload: Option<&Value>) -> String {
    hook::field(payload, &[binding::CHILD_TYPE])
}

// spec: context-kit/SPEC.md §The agent brief — the rules, then the commands, never folded; nothing
// selected is no brief, and a brief over budget opens with session-context's head line
pub(crate) fn brief(rules: &str, commands: &str, budget: Option<usize>) -> Option<String> {
    let body = format!("{}{}", rules, commands);
    if body.trim().is_empty() {
        return None;
    }
    let head = match budget {
        Some(limit) if body.len() > limit => {
            let largest = if rules.len() >= commands.len() { "the carried rules" } else { "the agent commands" };
            session_context::head_line(body.len(), limit, largest)
        }
        _ => String::new(),
    };
    Some(format!("{}{}", head, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: context-kit/SPEC.md §The agent brief — the rules precede the commands, and nothing
    // selected writes nothing
    #[test]
    fn the_agent_brief_prints_rules_then_commands_and_nothing_when_empty() {
        assert_eq!(brief("RULE\n\n", "CMD\n\n", Some(9000)).as_deref(), Some("RULE\n\nCMD\n\n"));
        assert_eq!(brief("", "CMD\n\n", None).as_deref(), Some("CMD\n\n"));
        assert_eq!(brief("", "", Some(9000)), None);
        assert_eq!(brief("\n", "", None), None);
    }

    // spec: context-kit/SPEC.md §The agent brief — over budget it keeps every byte and heads with the
    // overrun and the larger piece; off never heads
    #[test]
    fn an_over_budget_agent_brief_heads_with_its_overrun_and_keeps_its_body() {
        let rules = "r".repeat(30);
        let over = brief(&rules, "CMD\n", Some(10)).expect("a brief");
        assert!(over.starts_with("⚠ brief 34 bytes, over its 10 budget") && over.contains("trim the carried rules\n"), "{}", over);
        assert!(over.ends_with(&format!("{}CMD\n", rules)));
        let cmds = brief("R\n", &"c".repeat(30), Some(10)).expect("a brief");
        assert!(cmds.contains("trim the agent commands"), "{}", cmds);
        assert!(!brief(&rules, "CMD\n", None).expect("a brief").contains('⚠'));
    }

    // spec: gate-sdk/SPEC.md §The hook contract — the child type is the child-start payload's field;
    // an absent payload is no type, which selects only the bare `agent` rules
    #[test]
    fn the_child_type_is_read_off_the_payload() {
        let p: Value = serde_json::from_str(r#"{"hook_event_name":"SubagentStart","agent_type":"review"}"#).expect("json");
        assert_eq!(child_type(Some(&p)), "review");
        assert_eq!(child_type(None), "");
    }
}
