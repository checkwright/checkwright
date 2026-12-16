// spec: gate-sdk/SPEC.md §install-gate-sdk — gate-sdk's adopt arm over `crate::adopt`, an
// `Arm::Run` writing the practices pointer into the files its knob names
use crate::adopt::Member;

pub const MEMBER: Member = Member {
    kit: "gate-sdk",
    source: "templates/clauses.md",
    targets: "GATE_SDK_CLAUSE_TARGETS",
    tokens: &["GATE_SDK_PRACTICES_FILE"],
    selection: None,
};

// spec: gate-sdk/SPEC.md §The non-gate arm — the declared roster: the target knob, the token knob
// the clause carries, and the locator the clause source is found through
pub const KNOBS: &[&str] = &["GATE_SDK_CLAUSE_TARGETS", "GATE_SDK_PRACTICES_FILE", "GATE_SDK_KIT_DIRS", "GATE_SDK_PAYLOAD_WITHHOLD"];

pub fn run(args: &[String]) -> i32 {
    MEMBER.run("install-gate-sdk", args)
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
    fn the_shipped_practices_clause_refuses_an_empty_path_and_renders_a_set_one_as_written() {
        let text = include_str!("../../../gate-sdk/templates/clauses.md");
        let roster = crate::adopt::roster(MEMBER.source, text).expect("the shipped source parses");
        let practices = roster.iter().find(|c| c.name == "practices").expect("a practices clause");
        let empty = vec![("GATE_SDK_PRACTICES_FILE".to_string(), String::new())];
        let e = crate::adopt::render(&practices.body, &empty).expect_err("refused");
        assert_eq!(e.status(), 2, "{}", e);
        assert!(e.to_string().contains("GATE_SDK_PRACTICES_FILE is empty"), "{}", e);
        let set = vec![("GATE_SDK_PRACTICES_FILE".to_string(), "/srv/PRACTICES.md".to_string())];
        assert!(crate::adopt::render(&practices.body, &set).expect("renders").contains("`/srv/PRACTICES.md`"));
    }
}
