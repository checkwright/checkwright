// spec: context-kit/SPEC.md §Layout and configuration — context-kit's static knob table and validator
use super::{scalar, set_but_missing, Kit, Origin, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, EXCLUSION, WRITTEN};

fn input_scalar(resolve: Resolve, name: &str) -> Result<(String, Origin), String> {
    resolve(name).map(|(v, o)| (v.wire(), o))
}

fn in_workflow_dir(resolve: Resolve, base: &str) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_WORKFLOW_DIR").map(|(d, _)| Value::Scalar(format!("{}/{}", d, base)))
}

fn in_gates_dir(resolve: Resolve, base: &str) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_GATES_DIR").map(|(d, _)| Value::Scalar(format!("{}/{}", d, base)))
}

fn baseline_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "always-loaded-baseline.txt")
}

fn state_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "WORKFLOW-STATE.txt")
}

fn ceiling_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "surface-ceiling.txt")
}

fn handover_notes_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "handover-notes.log")
}

fn session_role_file(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_TMP_DIR").map(|(d, _)| Value::Scalar(format!("{}/session-role", d)))
}

fn settings_pins(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "settings-pins.conf")
}

fn pub_lang_dir(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "pub-lang")
}

// spec: context-kit/SPEC.md §Layout and configuration — the battery front-end's session-context hook, found
// consumer-first over two candidates with file existence as the predicate, else empty; the roster's
// placeholder renders the first candidate rather than probe it
fn hook_cmd(resolve: Resolve) -> Result<Value, String> {
    let (gates, origin) = input_scalar(resolve, "GATE_SDK_GATES_DIR")?;
    let first = format!("{}/run-gates.sh", gates);
    let argv = |c: String| {
        Value::Indexed(
            ["bash", c.as_str(), "--hook", "session-context"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        )
    };
    if origin == Origin::Placeholder || std::path::Path::new(&first).is_file() {
        return Ok(argv(first));
    }
    let (root, _) = input_scalar(resolve, "GATE_SDK_ROOT")?;
    let second = format!("{}/bin/run-gates.sh", crate::walk::spelled_here(&root)?);
    if std::path::Path::new(&second).is_file() {
        return Ok(argv(second));
    }
    Ok(Value::Indexed(Vec::new()))
}

pub const KIT: Kit = Kit {
    root: "context-kit",
    rows: &[
        Row::scalar("CONTEXT_KIT_SETTINGS_FILE", ".claude/settings.json").reader_refuses(),
        Row::derived("CONTEXT_KIT_SETTINGS_PINS", Shape::Scalar, settings_pins, &["GATE_SDK_GATES_DIR"]).at_root().input(),
        Row::scalar("CONTEXT_KIT_MEMORY_DIRS", "").words().silent(ABSENCE_MEANT),
        Row::scalar("CONTEXT_KIT_BREVITY_FILE", "CLAUDE.md").reader_refuses(),
        Row::indexed("CONTEXT_KIT_BREVITY_SECTIONS", &["## Shared conventions"]),
        Row::scalar("CONTEXT_KIT_BREVITY_CAP", "330"),
        Row::scalar("CONTEXT_KIT_BREVITY_POINTER_RE", "§"),
        Row::indexed("CONTEXT_KIT_SURFACES", &["CLAUDE.md"]).reader_refuses(),
        Row::scalar("CONTEXT_KIT_FOOTPRINT_FILE", "docs/footprint.md").empty_takes_default().reader_refuses(),
        Row::indexed("CONTEXT_KIT_GROWTH_PATHS", &["*.md"]).corpus(),
        Row::derived("CONTEXT_KIT_BASELINE_FILE", Shape::Scalar, baseline_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::derived("CONTEXT_KIT_STATE_FILE", Shape::Scalar, state_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::derived("CONTEXT_KIT_CEILING_FILE", Shape::Scalar, ceiling_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().reader_refuses(),
        Row::indexed("CONTEXT_KIT_RATCHET_PATHS", &[]).corpus(),
        Row::derived(
            "CONTEXT_KIT_HOOK_CMD",
            Shape::Indexed,
            hook_cmd,
            &["GATE_SDK_GATES_DIR", "GATE_SDK_ROOT"],
        )
        .command(),
        Row::scalar("CONTEXT_KIT_ENV_PROFILE_FILE", "ENV.local.md").at_root().silent(WRITTEN),
        Row::indexed(
            "CONTEXT_KIT_PRUNE_DIRS",
            &[".git", "node_modules", "target", "dist", "build", "worktrees"],
        )
        .silent(EXCLUSION),
        Row::derived("CONTEXT_KIT_PUB_LANG_DIR", Shape::Scalar, pub_lang_dir, &["GATE_SDK_GATES_DIR"]).at_root().input(),
        Row::indexed("CONTEXT_KIT_PUB_LANGS", &[]),
        Row::scalar("CONTEXT_KIT_DRIFT_REPORT", ""),
        Row::scalar("CONTEXT_KIT_STAGE_RULES", ""),
        Row::derived(
            "CONTEXT_KIT_SESSION_ROLE_FILE",
            Shape::Scalar,
            session_role_file,
            &["GATE_SDK_TMP_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::scalar("CONTEXT_KIT_SWEEP_HORIZON_HOURS", "24"),
        Row::indexed("CONTEXT_KIT_SWEEP_PRESERVE", &[]).silent(EXCLUSION),
        Row::scalar("CONTEXT_KIT_BRIEF_COMPONENT_MARK", "src"),
        Row::keyed("CONTEXT_KIT_BRIEF_NUDGES", &[]).at_root().input(),
        Row::scalar("CONTEXT_KIT_BRIEF_FOOTER_FILE", "").at_root().input(),
        Row::indexed("CONTEXT_KIT_BRIEF_COMMANDS", &[]),
        Row::scalar("CONTEXT_KIT_BRIEF_BUDGET", "9000"),
        Row::scalar("CONTEXT_KIT_COMPACT_LIVE_STATE", "off"),
        Row::scalar("CONTEXT_KIT_COMPACT_SPELLINGS_FILE", "").at_root().input(),
        Row::indexed("CONTEXT_KIT_COMPACT_COMMANDS", &[]),
        Row::scalar("CONTEXT_KIT_CARRY_FILE", "").at_root().reader_refuses(),
        Row::keyed("CONTEXT_KIT_CARRY_ROLES", &[]),
        Row::indexed("CONTEXT_KIT_AGENT_COMMANDS", &[]),
        Row::scalar("CONTEXT_KIT_AGENT_BUDGET", "9000"),
        Row::scalar("CONTEXT_KIT_AGENT_DIR", ".claude/agents").input(),
        Row::scalar("CONTEXT_KIT_SKILLS_DIR", ".claude/commands").input(),
        Row::keyed("CONTEXT_KIT_LOAD_LIMITS", &[]),
        Row::scalar("CONTEXT_KIT_HANDOVER", "off"),
        Row::indexed("CONTEXT_KIT_HANDOVER_COMMANDS", &[]),
        Row::indexed("CONTEXT_KIT_HANDOVER_MONITORS", &[]),
        Row::derived("CONTEXT_KIT_HANDOVER_NOTES", Shape::Scalar, handover_notes_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root()
            .silent(WRITTEN),
    ],
    validate: Some(("context config", validate)),
    open_family: false,
    families: &[],
    retired: &[
        ("CONTEXT_KIT_BREVITY_SECTION", "CONTEXT_KIT_BREVITY_SECTIONS"),
        ("CONTEXT_KIT_BREVITY_BUDGET", "CONTEXT_KIT_BREVITY_CAP"),
    ],
    removed: &[],
    env_only: &[],
};

// spec: context-kit/SPEC.md §Layout and configuration — a broken context config gates nothing:
// emptiness, the cap's, horizon's, budgets' and switch's shapes, the load limits' and carry roles'
// grammar, the posture's words, the expected monitors as whole commands, and a settings or carry file a consumer set to a path that is absent
fn validate(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    for n in ["CONTEXT_KIT_SETTINGS_FILE", "CONTEXT_KIT_SETTINGS_PINS", "CONTEXT_KIT_BREVITY_FILE"] {
        if scalar(v, n).is_some_and(str::is_empty) {
            errs.push(format!("{} is empty", n));
        }
    }
    errs.extend(set_but_missing(v, "CONTEXT_KIT_SETTINGS_FILE"));
    errs.extend(set_but_missing(v, "CONTEXT_KIT_CARRY_FILE"));
    let agent_commands = super::indexed(v, crate::hook::agent_context::COMMANDS_KNOB).unwrap_or(&[]);
    errs.extend(agent_commands.iter().filter_map(|e| crate::hook::agent_context::Element::parse(e).err()));
    for (rule, value) in super::keyed(v, "CONTEXT_KIT_CARRY_ROLES").unwrap_or(&[]) {
        let roles = crate::hook::carry::roles(value);
        if roles.is_empty() || !roles.iter().all(|r| carry_role(r)) {
            errs.push(format!(
                "CONTEXT_KIT_CARRY_ROLES[{}] must list roles, comma-separated: main, agent, agent:<type> or skill:<name> (got '{}')",
                rule, value
            ));
        }
    }
    if let Some(b) = scalar(v, "CONTEXT_KIT_BREVITY_CAP") {
        if b.is_empty() || !b.bytes().all(|c| c.is_ascii_digit()) || b.bytes().all(|c| c == b'0') {
            errs.push(format!("CONTEXT_KIT_BREVITY_CAP must be a positive integer of code points (got '{}')", b));
        }
    }
    if let Some(h) = scalar(v, "CONTEXT_KIT_SWEEP_HORIZON_HOURS") {
        if h != "off" && !h.parse::<u64>().is_ok_and(|n| n > 0) {
            errs.push(format!("CONTEXT_KIT_SWEEP_HORIZON_HOURS must be a positive integer of hours or off (got '{}')", h));
        }
    }
    for n in ["CONTEXT_KIT_BRIEF_BUDGET", "CONTEXT_KIT_AGENT_BUDGET"] {
        if let Some(b) = scalar(v, n).filter(|b| *b != "off" && !b.parse::<usize>().is_ok_and(|n| n > 0)) {
            errs.push(format!("{} must be a positive integer of bytes or off (got '{}')", n, b));
        }
    }
    if let Some(s) = scalar(v, "CONTEXT_KIT_COMPACT_LIVE_STATE").filter(|s| !matches!(*s, "on" | "off")) {
        errs.push(format!("CONTEXT_KIT_COMPACT_LIVE_STATE must be on|off (got '{}')", s));
    }
    errs.extend(load_limits(v));
    if let Some(Err(e)) = scalar(v, "CONTEXT_KIT_HANDOVER").map(crate::emit::clear_verdict::Posture::parse) {
        errs.push(e);
    }
    errs.extend(monitors(v));
    errs
}

fn monitors(v: &Values) -> Vec<String> {
    let mut errs = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for raw in super::indexed(v, "CONTEXT_KIT_HANDOVER_MONITORS").unwrap_or(&[]) {
        let command = raw.trim_matches([' ', '\t']);
        let why = if command.is_empty() {
            "an element is empty"
        } else if command.chars().any(char::is_control) {
            "an element holds a control character, and a command that spans lines cannot be listed"
        } else if seen.contains(&command) {
            "an element repeats another"
        } else {
            seen.push(command);
            continue;
        };
        errs.push(format!("CONTEXT_KIT_HANDOVER_MONITORS: {} ({:?})", why, raw));
    }
    errs
}

// spec: context-kit/SPEC.md §The load limits — a limit's key names a role class, one role or
// `surface`, and its value is a positive integer of code points
pub(crate) fn limit_key(key: &str) -> bool {
    matches!(key, "main" | "agent" | "skill" | "surface")
        || ["agent:", "skill:"].iter().any(|p| key.strip_prefix(p).is_some_and(|n| !n.is_empty()))
}

// spec: context-kit/SPEC.md §The carried rules — the role grammar is the limit keys less the bare
// `skill` class and `surface`
pub(crate) fn carry_role(role: &str) -> bool {
    !matches!(role, "skill" | "surface") && limit_key(role)
}

// spec: context-kit/SPEC.md §The load limits — exit 2's unbounded hook case: a key whose roles carry
// the hook piece, bound while the budget is `off` and the hook command is set
pub(crate) fn hook_bound(key: &str) -> bool {
    matches!(key, "main" | "skill") || key.starts_with("skill:")
}

fn load_limits(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let limits = super::keyed(v, "CONTEXT_KIT_LOAD_LIMITS").unwrap_or(&[]);
    for (k, n) in limits {
        if !limit_key(k) {
            errs.push(format!(
                "CONTEXT_KIT_LOAD_LIMITS[{}] names no role: a key is main, agent, skill, surface, agent:<type> or skill:<name>",
                k
            ));
        }
        if !n.parse::<u64>().is_ok_and(|n| n > 0) {
            errs.push(format!("CONTEXT_KIT_LOAD_LIMITS[{}] must be a positive integer of code points (got '{}')", k, n));
        }
    }
    let unbudgeted = scalar(v, "CONTEXT_KIT_BRIEF_BUDGET") == Some("off");
    let hooked = super::indexed(v, "CONTEXT_KIT_HOOK_CMD").is_some_and(|a| !a.is_empty());
    if unbudgeted && hooked {
        for (k, _) in limits.iter().filter(|(k, _)| hook_bound(k)) {
            errs.push(format!(
                "CONTEXT_KIT_LOAD_LIMITS[{}] bounds a role carrying the hook body, which has no bound while CONTEXT_KIT_BRIEF_BUDGET is off \u{2014} set a budget, or drop the key",
                k
            ));
        }
    }
    errs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget(raw: &str) -> Vec<String> {
        let mut v: Values = Values::new();
        v.insert("CONTEXT_KIT_BRIEF_BUDGET", (Value::Scalar(raw.to_string()), Origin::Tracked));
        validate(&v)
    }

    // spec: context-kit/SPEC.md §Layout and configuration — the brief budget is a positive integer or off
    #[test]
    fn the_brief_budget_refuses_zero_and_a_word_other_than_off() {
        assert!(budget("9000").is_empty() && budget("off").is_empty());
        assert!(budget("0").iter().any(|e| e.contains("CONTEXT_KIT_BRIEF_BUDGET")));
        assert!(budget("never").iter().any(|e| e.contains("CONTEXT_KIT_BRIEF_BUDGET")));
    }

    // spec: context-kit/SPEC.md §Layout and configuration — the live-state switch is on or off
    #[test]
    fn the_live_state_switch_is_on_or_off() {
        let at = |raw: &str| {
            let mut v: Values = Values::new();
            v.insert("CONTEXT_KIT_COMPACT_LIVE_STATE", (Value::Scalar(raw.to_string()), Origin::Tracked));
            validate(&v)
        };
        assert!(at("on").is_empty() && at("off").is_empty());
        for bad in ["", "yes", "ON"] {
            assert!(at(bad).iter().any(|e| e.contains("CONTEXT_KIT_COMPACT_LIVE_STATE")), "{:?}", bad);
        }
    }

    // spec: context-kit/SPEC.md §Layout and configuration — the posture is one of its three words
    #[test]
    fn the_posture_is_off_compact_or_clear() {
        let at = |raw: &str| {
            let mut v: Values = Values::new();
            v.insert("CONTEXT_KIT_HANDOVER", (Value::Scalar(raw.to_string()), Origin::Tracked));
            validate(&v).len()
        };
        assert_eq!((at("off"), at("compact"), at("clear")), (0, 0, 0));
        for bad in ["", "on", "Clear", "clear "] {
            assert_eq!(at(bad), 1, "{:?}", bad);
        }
    }

    // spec: context-kit/SPEC.md §The clear verdict — an expected monitor is one whole command, listed once
    #[test]
    fn an_expected_monitor_is_one_whole_command_listed_once() {
        let at = |raw: &[&str]| {
            let mut v: Values = Values::new();
            let list = raw.iter().map(|s| s.to_string()).collect();
            v.insert("CONTEXT_KIT_HANDOVER_MONITORS", (Value::Indexed(list), Origin::Tracked));
            validate(&v).len()
        };
        assert_eq!((at(&[]), at(&["tools/watch --all", "tools/watch"])), (0, 0));
        for bad in [&[""][..], &["a", " a "], &["a\nb"], &["a\tb"]] {
            assert_eq!(at(bad), 1, "{:?}", bad);
        }
    }

    // spec: context-kit/SPEC.md §The agent brief — a selector names types in the matcher's letters and
    // has a command after it; an element with none is a command as it stands
    #[test]
    fn an_agent_command_selector_names_types_and_a_command() {
        let at = |raw: &str| {
            let mut v: Values = Values::new();
            v.insert("CONTEXT_KIT_AGENT_COMMANDS", (Value::Indexed(vec![raw.to_string()]), Origin::Tracked));
            validate(&v)
        };
        for good in ["--emit guard-primer", "@review tools/x --all", "@a,b-c,k:d_1	tools/x", "tools/x @review"] {
            assert!(at(good).is_empty(), "{:?}", good);
        }
        for (bad, why) in [
            ("@", "names no type"),
            ("@ tools/x", "names no type"),
            ("@a, tools/x", "names no type"),
            ("@a,,b tools/x", "names no type"),
            ("@a|b tools/x", "holds a character"),
            ("@a", "has no command"),
            ("@a,b  ", "has no command"),
        ] {
            assert!(matches!(&at(bad)[..], [e] if e.contains(why)), "{:?}: {:?}", bad, at(bad));
        }
    }

    // spec: context-kit/SPEC.md §The carried rules — a role list in the role grammar, never empty
    #[test]
    fn a_carry_role_list_takes_the_role_grammar_alone() {
        let at = |raw: &str| {
            let mut v: Values = Values::new();
            v.insert("CONTEXT_KIT_CARRY_ROLES", (Value::Keyed(vec![("r".into(), raw.into())]), Origin::Tracked));
            validate(&v)
        };
        for good in ["main", "agent", "main, agent:x,skill:y"] {
            assert!(at(good).is_empty(), "{:?}", good);
        }
        for bad in ["", " , ", "skill", "surface", "agent:", "main, lead"] {
            assert_eq!(at(bad).len(), 1, "{:?}", bad);
        }
    }

    fn limits(pairs: &[(&str, &str)], budget: &str, hook: &[&str]) -> Vec<String> {
        let mut v: Values = Values::new();
        let map = pairs.iter().map(|(k, n)| (k.to_string(), n.to_string())).collect();
        v.insert("CONTEXT_KIT_LOAD_LIMITS", (Value::Keyed(map), Origin::Tracked));
        v.insert("CONTEXT_KIT_BRIEF_BUDGET", (Value::Scalar(budget.to_string()), Origin::Tracked));
        let argv = hook.iter().map(|s| s.to_string()).collect();
        v.insert("CONTEXT_KIT_HOOK_CMD", (Value::Indexed(argv), Origin::Tracked));
        validate(&v)
    }

    // spec: context-kit/SPEC.md §The load limits — the key grammar and a positive-integer value
    #[test]
    fn a_load_limit_takes_a_role_key_and_a_positive_count() {
        let good = [("main", "9"), ("agent", "9"), ("skill", "9"), ("surface", "9"), ("agent:x", "9"), ("skill:y", "9")];
        assert!(limits(&good, "9000", &["true"]).is_empty());
        for bad in [("mains", "9"), ("agent:", "9"), ("lead", "9")] {
            assert_eq!(limits(&[bad], "9000", &[]).len(), 1, "{:?}", bad);
        }
        for bad in [("main", "0"), ("main", "-1"), ("main", "many")] {
            assert_eq!(limits(&[bad], "9000", &[]).len(), 1, "{:?}", bad);
        }
    }

    // spec: context-kit/SPEC.md §The load limits — a key whose roles carry the hook piece is refused
    // while the budget is off and the hook command set; an agent key never is
    #[test]
    fn a_hook_carrying_limit_is_refused_while_the_budget_is_off() {
        for k in ["main", "skill", "skill:y"] {
            assert_eq!(limits(&[(k, "9")], "off", &["true"]).len(), 1, "{}", k);
            assert!(limits(&[(k, "9")], "off", &[]).is_empty(), "{}", k);
        }
        for k in ["agent", "agent:x", "surface"] {
            assert!(limits(&[(k, "9")], "off", &["true"]).is_empty(), "{}", k);
        }
    }
}
