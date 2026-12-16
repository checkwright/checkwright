// spec: delegation-kit/SPEC.md §install-delegation — delegation-kit's adopt arm over
// `crate::adopt`, an `Arm::Run` writing marked clause blocks into the files its knob names
use crate::adopt::Member;

pub const MEMBER: Member = Member {
    kit: "delegation-kit",
    source: "templates/clauses.md",
    targets: "DELEGATION_KIT_CLAUSE_TARGETS",
    tokens: &["GATE_SDK_TMP_DIR"],
    selection: Some("DELEGATION_KIT_TARGET_CLAUSES"),
};

// spec: gate-sdk/SPEC.md §The non-gate arm — the declared roster: the target knob, the selection
// knob, the token knob a clause carries, and the locator the clause source is found through
pub const KNOBS: &[&str] =
    &["DELEGATION_KIT_CLAUSE_TARGETS", "DELEGATION_KIT_TARGET_CLAUSES", "GATE_SDK_TMP_DIR", "GATE_SDK_KIT_DIRS", "GATE_SDK_PAYLOAD_WITHHOLD"];

pub fn run(args: &[String]) -> i32 {
    MEMBER.run("install-delegation", args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn an_unknown_argument_and_a_bare_clauses_flag_are_usage_errors() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(MEMBER.arm(&argv(&["--force"])).unwrap_err().status(), 2);
        assert_eq!(MEMBER.arm(&argv(&["--clauses"])).unwrap_err().status(), 2);
    }

    #[test]
    fn the_declared_roster_names_the_target_knob_the_selection_knob_and_every_token() {
        assert!(KNOBS.contains(&MEMBER.targets));
        assert!(MEMBER.selection.is_some_and(|s| KNOBS.contains(&s)));
        assert!(MEMBER.tokens.iter().all(|t| KNOBS.contains(t)));
    }
}
