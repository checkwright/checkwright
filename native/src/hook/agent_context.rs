// spec: context-kit/SPEC.md §The agent brief — the carried rules for the child's type, then each agent
// command's output: the child-start member's context envelope, and session-context's text in a child.
use crate::hook::{self, binding, carry, session_context, Payload};
use crate::walk;
use serde_json::Value;

pub const NAME: &str = "agent-context";

pub const COMMANDS_KNOB: &str = "CONTEXT_KIT_AGENT_COMMANDS";
pub const BUDGET_KNOB: &str = "CONTEXT_KIT_AGENT_BUDGET";

pub const KNOBS: &[&str] = &[carry::FILE_KNOB, carry::ROLES_KNOB, COMMANDS_KNOB, BUDGET_KNOB];

// spec: context-kit/SPEC.md §The agent brief — one configured element: the types its selector names,
// none where every type is served, and the command after it
pub struct Element {
    pub types: Vec<String>,
    line: String,
}

impl Element {
    pub fn parse(element: &str) -> Result<Element, String> {
        let element = element.trim_matches(|c: char| c.is_ascii_whitespace());
        let Some(rest) = element.strip_prefix('@') else {
            return Ok(Element { types: Vec::new(), line: element.to_string() });
        };
        let (selector, line) = rest.split_once(|c: char| c.is_ascii_whitespace()).unwrap_or((rest, ""));
        let types: Vec<String> = selector.split(',').map(String::from).collect();
        let why = if types.iter().any(String::is_empty) {
            "names no type, or leaves one empty"
        } else if !types.iter().all(|t| t.chars().all(type_char)) {
            "holds a character no type does: a type is letters, digits, _, - and :"
        } else if line.trim().is_empty() {
            "has no command after it"
        } else {
            return Ok(Element { types, line: line.to_string() });
        };
        Err(format!("{}: a selector {} ({:?})", COMMANDS_KNOB, why, element))
    }

    pub fn serves(&self, child_type: &str) -> bool {
        self.types.is_empty() || self.types.iter().any(|t| t == child_type)
    }

    pub fn text(&self) -> String {
        session_context::command_lines(&session_context::run_commands(std::slice::from_ref(&self.line), COMMANDS_KNOB))
    }
}

// spec: context-kit/SPEC.md §The agent brief — a type's letters, the wiring matcher's
pub fn type_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':')
}

pub fn commands() -> Result<Vec<Element>, String> {
    walk::knob_array(COMMANDS_KNOB)?.iter().map(|e| Element::parse(e)).collect()
}

struct Knobs {
    carry: carry::Knobs,
    commands: Vec<Element>,
    budget: Option<usize>,
}

fn knobs() -> Result<Knobs, String> {
    Ok(Knobs {
        carry: carry::knobs()?,
        commands: commands()?,
        budget: session_context::budget_bytes(BUDGET_KNOB, &walk::knob_scalar(BUDGET_KNOB)?)?,
    })
}

pub fn run(payload: &Payload) -> i32 {
    match text(payload.value(), "") {
        Ok(Some(text)) => println!("{}", binding::context_envelope(binding::EVENT_CHILD_START, &text)),
        Ok(None) => {}
        Err(e) => return hook::decline(NAME, &e, payload.value()),
    }
    0
}

// spec: context-kit/SPEC.md §The session-context hook — the brief both carriers print, `compaction`
// the block a compacted child's text opens with and empty at child-start
pub(crate) fn text(payload: Option<&Value>, compaction: &str) -> Result<Option<String>, String> {
    let k = knobs()?;
    let child = child_type(payload);
    let rules = carry::print(&carry::for_agent(&carry::load(&k.carry), &child));
    let commands: String = k.commands.iter().filter(|c| c.serves(&child)).map(Element::text).collect();
    Ok(brief(compaction, &rules, &commands, k.budget))
}

fn child_type(payload: Option<&Value>) -> String {
    hook::field(payload, &[binding::CHILD_TYPE])
}

// spec: context-kit/SPEC.md §The agent brief — the compaction block, the rules, then the commands,
// never folded; nothing selected is no brief, and one over budget opens with session-context's head line
pub(crate) fn brief(compaction: &str, rules: &str, commands: &str, budget: Option<usize>) -> Option<String> {
    let body = format!("{}{}{}", compaction, rules, commands);
    if body.trim().is_empty() {
        return None;
    }
    let head = match budget {
        Some(limit) if body.len() > limit => {
            let pieces = [("the agent commands", commands), ("the carried rules", rules), ("the compaction block", compaction)];
            let largest = pieces.iter().max_by_key(|(_, t)| t.len()).map_or("", |(name, _)| name);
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
        assert_eq!(brief("", "RULE\n\n", "CMD\n\n", Some(9000)).as_deref(), Some("RULE\n\nCMD\n\n"));
        assert_eq!(brief("", "", "CMD\n\n", None).as_deref(), Some("CMD\n\n"));
        assert_eq!(brief("", "", "", Some(9000)), None);
        assert_eq!(brief("", "\n", "", None), None);
    }

    // spec: context-kit/SPEC.md §The agent brief — over budget it keeps every byte and heads with the
    // overrun and the larger piece; off never heads
    #[test]
    fn an_over_budget_agent_brief_heads_with_its_overrun_and_keeps_its_body() {
        let rules = "r".repeat(30);
        let over = brief("", &rules, "CMD\n", Some(10)).expect("a brief");
        assert!(over.starts_with("⚠ brief 34 bytes, over its 10 budget") && over.contains("trim the carried rules\n"), "{}", over);
        assert!(over.ends_with(&format!("{}CMD\n", rules)));
        let cmds = brief("", "R\n", &"c".repeat(30), Some(10)).expect("a brief");
        assert!(cmds.contains("trim the agent commands"), "{}", cmds);
        assert!(!brief("", &rules, "CMD\n", None).expect("a brief").contains('⚠'));
    }

    // spec: context-kit/SPEC.md §The session-context hook — in a compacted child the compaction block
    // leads, stands alone where no agent piece is selected, and is what the head line names when largest
    #[test]
    fn a_compaction_block_leads_the_agent_brief_and_counts_in_its_budget() {
        assert_eq!(brief("LIVE\n\n", "RULE\n\n", "CMD\n\n", Some(9000)).as_deref(), Some("LIVE\n\nRULE\n\nCMD\n\n"));
        assert_eq!(brief("LIVE\n\n", "", "", None).as_deref(), Some("LIVE\n\n"));
        let block = "b".repeat(30);
        let over = brief(&block, "R\n", "C\n", Some(33)).expect("a brief");
        assert!(over.starts_with("⚠ brief 34 bytes, over its 33 budget") && over.contains("trim the compaction block\n"), "{}", over);
        assert!(over.ends_with(&format!("{}R\nC\n", block)));
    }

    // spec: context-kit/SPEC.md §The agent brief — a selector serves the types it names alone, an element
    // without one every type
    #[test]
    fn a_selector_serves_its_types_alone() {
        let serves = |element: &str| {
            let c = Element::parse(element).expect("an element");
            (["review", "k:other", ""].map(|t| c.serves(t)), c.line)
        };
        assert_eq!(serves("tools/x --all"), ([true, true, true], "tools/x --all".to_string()));
        assert_eq!(serves("@review tools/x --all"), ([true, false, false], "tools/x --all".to_string()));
        assert_eq!(serves(" @a,k:other  tools/x"), ([false, true, false], " tools/x".to_string()));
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
