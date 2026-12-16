// spec: drift-kit/SPEC.md §install-drift — drift-kit's adopt arm over `crate::adopt`, an
// `Arm::Run` writing the knowledge-friction capture bullet into the files its knob names
use crate::adopt::Member;

pub const MEMBER: Member = Member {
    kit: "drift-kit",
    source: "templates/clauses.md",
    targets: "DRIFT_KIT_CLAUSE_TARGETS",
    tokens: &["DRIFT_KIT_KNOWLEDGE_LOG"],
    selection: None,
};

// spec: gate-sdk/SPEC.md §The non-gate arm — the declared roster: the target knob, the token knob
// the clause carries, and the locator the clause source is found through
pub const KNOBS: &[&str] = &["DRIFT_KIT_CLAUSE_TARGETS", "DRIFT_KIT_KNOWLEDGE_LOG", "GATE_SDK_KIT_DIRS", "GATE_SDK_PAYLOAD_WITHHOLD"];

pub fn run(args: &[String]) -> i32 {
    MEMBER.run("install-drift", args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declared_roster_names_the_target_knob_and_every_token() {
        assert!(KNOBS.contains(&MEMBER.targets));
        assert!(MEMBER.tokens.iter().all(|t| KNOBS.contains(t)));
    }

    #[test]
    fn the_shipped_capture_clause_renders_the_log_path_and_refuses_an_empty_one() {
        let text = include_str!("../../../drift-kit/templates/clauses.md");
        let roster = crate::adopt::roster(MEMBER.source, text).expect("the shipped source parses");
        assert_eq!(roster.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), vec!["knowledge-friction"]);
        let root = (crate::adopt::KIT_ROOT.to_string(), "vendor/drift-kit".to_string());
        let empty = vec![root.clone(), ("DRIFT_KIT_KNOWLEDGE_LOG".to_string(), String::new())];
        let e = crate::adopt::render(&roster[0].body, &empty).expect_err("refused");
        assert_eq!(e.status(), 2, "{}", e);
        let set = vec![root, ("DRIFT_KIT_KNOWLEDGE_LOG".to_string(), "notes/kfric.log".to_string())];
        let body = crate::adopt::render(&roster[0].body, &set).expect("renders");
        assert!(body.starts_with("- **Knowledge-friction capture") && body.contains("`notes/kfric.log`"), "{}", body);
        assert!(body.contains("(vendor/drift-kit/README.md, "), "{}", body);
    }
}
