// spec: evidence-kit/SPEC.md §Layout and configuration — evidence-kit's static knob table, its
// declared families and its validator
use super::{indexed, is_suffix, keyed, scalar, Family, Kit, Origin, Packing, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, EXCLUSION, WRITTEN};

// spec: evidence-kit/SPEC.md §Layout and configuration — a suite keys its own glob list, the field a
// `couples=` token addresses; the gate splits the value on whitespace, so the list separator is a space
const SCENARIO_GLOBS_PACKING: Packing = Packing { sep: '=', fields: &[("suite", None), ("globs", Some(' '))], head: None };

fn input_scalar(resolve: Resolve, name: &str) -> Result<(String, Origin), String> {
    resolve(name).map(|(v, o)| (v.wire(), o))
}

fn under(resolve: Resolve, input: &str, base: &str) -> Result<Value, String> {
    input_scalar(resolve, input).map(|(d, _)| Value::Scalar(format!("{}/{}", d, base)))
}

fn baseline_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "validate-baseline.txt")
}

fn manifest_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "validate-evidence.txt")
}

fn skip_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "validate-skips.txt")
}

fn state_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "GATE_SDK_WORKFLOW_DIR", "WORKFLOW-STATE.txt")
}

fn queue_file(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_QUEUE_FILE").map(|(q, _)| Value::Scalar(q))
}

fn tmp_dir(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_TMP_DIR").map(|(t, _)| Value::Scalar(t))
}

fn lock_file(resolve: Resolve) -> Result<Value, String> {
    under(resolve, "EVIDENCE_KIT_TMP_DIR", "run-validate.lock")
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the fixture suites over the kit roots and the gates dir; a
// placeholder input names no directory to probe, so the roster renders none
fn suites(resolve: Resolve) -> Result<Vec<(String, String, String)>, String> {
    let (root, origin) = input_scalar(resolve, "GATE_SDK_ROOT")?;
    let (dirs, _) = input_scalar(resolve, "GATE_SDK_KIT_DIRS")?;
    let (gates, _) = input_scalar(resolve, "GATE_SDK_GATES_DIR")?;
    if origin == Origin::Placeholder {
        return Ok(Vec::new());
    }
    // spec: gate-sdk/SPEC.md §Layout and configuration — `fixture_suites_in` statts both joins and
    // its rows are the operands `--run-gate-tests` receives, so the roots arrive
    // working-directory-spelled, matching the `spelled_here` root `run_members` prints beside them
    let roots = crate::walk::kit_roots_from(&root, &dirs)?;
    Ok(crate::registry::fixture_suites_in(&roots, &gates))
}

fn fixture_suites(resolve: Resolve) -> Result<Value, String> {
    Ok(Value::Indexed(suites(resolve)?.into_iter().map(|(s, _, _)| s).collect()))
}

// spec: evidence-kit/SPEC.md §Layout and configuration — one run member per fixture suite, the
// fixture runner over its tests dir and, where one exists, its checks dir, on the binary door
fn run_members(resolve: Resolve) -> Result<Vec<(String, String)>, String> {
    let (bin, _) = input_scalar(resolve, "GATE_SDK_NATIVE_BIN")?;
    let door = crate::installer::init::command_token(&bin);
    Ok(suites(resolve)?
        .into_iter()
        .map(|(s, tests, checks)| {
            let mut cmd = format!("{} --run-gate-tests {}", door, tests);
            if !checks.is_empty() {
                cmd.push(' ');
                cmd.push_str(&checks);
            }
            (s, cmd)
        })
        .collect())
}

pub const KIT: Kit = Kit {
    root: "evidence-kit",
    rows: &[
        Row::indexed("EVIDENCE_KIT_SUITES", &[]),
        Row::scalar("EVIDENCE_KIT_PARSER", "exit-code"),
        Row::derived("EVIDENCE_KIT_BASELINE_FILE", Shape::Scalar, baseline_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().reader_refuses(),
        Row::derived("EVIDENCE_KIT_MANIFEST_FILE", Shape::Scalar, manifest_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().reader_refuses(),
        Row::derived("EVIDENCE_KIT_SKIP_FILE", Shape::Scalar, skip_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(ABSENCE_MEANT),
        Row::derived("EVIDENCE_KIT_QUEUE_FILE", Shape::Scalar, queue_file, &["GATE_SDK_QUEUE_FILE"]).at_root().input(),
        Row::derived("EVIDENCE_KIT_STATE_FILE", Shape::Scalar, state_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::derived("EVIDENCE_KIT_TMP_DIR", Shape::Scalar, tmp_dir, &["GATE_SDK_TMP_DIR"]).at_root().silent(WRITTEN),
        Row::derived("EVIDENCE_KIT_LOCK_FILE", Shape::Scalar, lock_file, &["EVIDENCE_KIT_TMP_DIR"]).at_root().silent(WRITTEN),
        Row::scalar("EVIDENCE_KIT_RUN_ID", ""),
        Row::scalar("EVIDENCE_KIT_PRE_HOOK", ""),
        Row::scalar("EVIDENCE_KIT_STATEMENT_FILE", "").silent(WRITTEN),
        Row::indexed("EVIDENCE_KIT_STATEMENT_CMD", &[]).command(),
        Row::indexed("EVIDENCE_KIT_STATEMENT_WRITE_CMD", &[]).command(),
        Row::indexed("EVIDENCE_KIT_TEST_FUNCTIONS_CMD", &[]).command(),
        Row::indexed("EVIDENCE_KIT_MUTATION_CMD", &[]).command(),
        Row::scalar("EVIDENCE_KIT_MUTATION_TIMEOUT", "3600").empty_takes_default(),
        Row::scalar("EVIDENCE_KIT_VERIFY_REQUIRE", ""),
        Row::scalar("EVIDENCE_KIT_TREE_UNTRACKED", "ignore"),
        Row::scalar("EVIDENCE_KIT_IMPORTED_RUNS", "refuse"),
        Row::indexed("EVIDENCE_KIT_REUSE_SUITES", &[]),
        Row::indexed("EVIDENCE_KIT_REUSE_IGNORE", &[]).silent(EXCLUSION),
        Row::scalar("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS", "0"),
        Row::indexed("EVIDENCE_KIT_PARALLEL_SUITES", &[]),
        Row::scalar("EVIDENCE_KIT_JOBS", "1").empty_takes_default(),
        Row::indexed("EVIDENCE_KIT_CONTROLS", &[]),
        Row::scalar("EVIDENCE_KIT_HYGIENE_ACTION", "report"),
        Row::scalar("EVIDENCE_KIT_CONTROL_SINCE", ""),
        Row::scalar("EVIDENCE_KIT_RUNNER_DOC", "README.md").reader_refuses(),
        Row::keyed("EVIDENCE_KIT_SCENARIO_GLOBS", &[]).packed(&SCENARIO_GLOBS_PACKING).in_field("globs").corpus(),
        Row::indexed("EVIDENCE_KIT_PERMANENT_SLUGS", &[]),
        Row::scalar("EVIDENCE_KIT_DONE_SECTION", "Done"),
        Row::derived(
            "EVIDENCE_KIT_FIXTURE_SUITES",
            Shape::Indexed,
            fixture_suites,
            &["GATE_SDK_ROOT", "GATE_SDK_KIT_DIRS", "GATE_SDK_GATES_DIR"],
        )
        .reads_anchored(),
    ],
    validate: Some(("evidence config", validate)),
    open_family: false,
    families: &[
        Family {
            prefix: "EVIDENCE_KIT_RUN_",
            derive: Some(run_members),
            inputs: &["GATE_SDK_ROOT", "GATE_SDK_KIT_DIRS", "GATE_SDK_GATES_DIR", "GATE_SDK_NATIVE_BIN"],
        },
        Family { prefix: "EVIDENCE_KIT_PARSER_", derive: None, inputs: &[] },
        Family { prefix: "EVIDENCE_KIT_CONTROL_", derive: None, inputs: &[] },
        Family { prefix: BUDGET_PREFIX, derive: None, inputs: &[] },
        Family { prefix: FLAKE_PREFIX, derive: None, inputs: &[] },
        Family { prefix: REACH_PREFIX, derive: None, inputs: &[] },
    ],
    retired: &[],
    removed: &[],
    env_only: &[],
};

pub const BUDGET_PREFIX: &str = "EVIDENCE_KIT_TIME_BUDGET_";
pub const FLAKE_PREFIX: &str = "EVIDENCE_KIT_FLAKE_RUNS_";
pub const REACH_PREFIX: &str = "EVIDENCE_KIT_REUSE_REACH_";

// spec: evidence-kit/SPEC.md §Layout and configuration — the table validator's refusals, one finding
// per malformed knob or family member
fn validate(v: &Values) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in [
        "EVIDENCE_KIT_PARSER",
        "EVIDENCE_KIT_BASELINE_FILE",
        "EVIDENCE_KIT_MANIFEST_FILE",
        "EVIDENCE_KIT_QUEUE_FILE",
        "EVIDENCE_KIT_DONE_SECTION",
    ] {
        if scalar(v, name).is_some_and(str::is_empty) {
            out.push(format!("{} is empty", name));
        }
    }
    for s in indexed(v, "EVIDENCE_KIT_SUITES").unwrap_or(&[]) {
        if !is_suffix(s) {
            out.push(format!("suite name '{}' is not a valid EVIDENCE_KIT_RUN_<suite> suffix", s));
        }
    }
    for c in indexed(v, "EVIDENCE_KIT_CONTROLS").unwrap_or(&[]) {
        if !is_suffix(c) {
            out.push(format!("control name '{}' is not a valid EVIDENCE_KIT_CONTROL_<name> suffix", c));
        }
    }
    let suites = indexed(v, "EVIDENCE_KIT_SUITES").unwrap_or(&[]);
    for s in indexed(v, "EVIDENCE_KIT_REUSE_SUITES").unwrap_or(&[]) {
        if !suites.contains(s) {
            out.push(format!("EVIDENCE_KIT_REUSE_SUITES names '{}', which EVIDENCE_KIT_SUITES does not", s));
        }
    }
    for p in indexed(v, "EVIDENCE_KIT_REUSE_IGNORE").unwrap_or(&[]) {
        if !reuse_pathspec(p) {
            out.push(format!(
                "EVIDENCE_KIT_REUSE_IGNORE element '{}' is no plain tree-relative pathspec (empty, or opening with ':' or '/')",
                p
            ));
        }
    }
    for (suite, value) in keyed(v, REACH_PREFIX).unwrap_or(&[]) {
        if !suites.contains(suite) {
            out.push(format!("{}{} names suite '{}', which EVIDENCE_KIT_SUITES does not", REACH_PREFIX, suite, suite));
        }
        if reach_words(value).is_none() {
            out.push(format!(
                "{}{} is '{}' (want one or more space-separated plain tree-relative pathspecs, none opening with ':' or '/')",
                REACH_PREFIX, suite, value
            ));
        }
    }
    if let Some(days) = scalar(v, "EVIDENCE_KIT_REUSE_MAX_AGE_DAYS").filter(|s| non_negative_integer(s).is_none()) {
        out.push(format!("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS '{}' is not a non-negative decimal integer", days));
    }
    if let Some(jobs) = scalar(v, "EVIDENCE_KIT_JOBS").filter(|s| crate::knobs::gate_sdk::positive_of::<usize>(s).is_none()) {
        out.push(format!("EVIDENCE_KIT_JOBS '{}' is not a positive decimal integer", jobs));
    }
    if let Some(secs) = scalar(v, "EVIDENCE_KIT_MUTATION_TIMEOUT").filter(|s| crate::knobs::gate_sdk::positive_of::<u64>(s).is_none()) {
        out.push(format!("EVIDENCE_KIT_MUTATION_TIMEOUT '{}' is not a positive decimal integer", secs));
    }
    if let Some(sel) = scalar(v, "EVIDENCE_KIT_IMPORTED_RUNS").filter(|s| !["refuse", "accept"].contains(s)) {
        out.push(format!("EVIDENCE_KIT_IMPORTED_RUNS is '{}' (want refuse or accept)", sel));
    }
    if let Some(sel) = scalar(v, "EVIDENCE_KIT_TREE_UNTRACKED").filter(|s| !["ignore", "count"].contains(s)) {
        out.push(format!("EVIDENCE_KIT_TREE_UNTRACKED is '{}' (want ignore or count)", sel));
    }
    for word in scalar(v, "EVIDENCE_KIT_VERIFY_REQUIRE").unwrap_or("").split_whitespace() {
        if !VERIFY_REQUIREMENTS.contains(&word) {
            out.push(format!("EVIDENCE_KIT_VERIFY_REQUIRE word '{}' is not one of head, verdict", word));
        }
    }
    if let Some(sel) = scalar(v, "EVIDENCE_KIT_HYGIENE_ACTION").filter(|s| !["report", "fail"].contains(s)) {
        out.push(format!("EVIDENCE_KIT_HYGIENE_ACTION is '{}' (want report or fail)", sel));
    }
    for (prefix, shape, admits) in [
        (BUDGET_PREFIX, "a positive decimal", positive_decimal as fn(&str) -> bool),
        (FLAKE_PREFIX, "a positive integer", positive_integer),
    ] {
        for (suite, value) in keyed(v, prefix).unwrap_or(&[]) {
            if !suites.contains(suite) {
                out.push(format!("{}{} names suite '{}', which EVIDENCE_KIT_SUITES does not", prefix, suite, suite));
            }
            if !admits(value) {
                out.push(format!("{}{} is '{}' (want {})", prefix, suite, value, shape));
            }
        }
    }
    out
}

// spec: evidence-kit/SPEC.md §Layout and configuration — a budget in seconds, the timing field's form
// and above zero
pub fn positive_decimal(s: &str) -> bool {
    crate::evidence::is_decimal(s) && s.bytes().any(|b| matches!(b, b'1'..=b'9'))
}

pub fn positive_integer(s: &str) -> bool {
    s.parse::<u32>().is_ok_and(|n| n > 0) && s.bytes().all(|b| b.is_ascii_digit())
}

// spec: evidence-kit/SPEC.md §Layout and configuration — the reuse window, decimal digits alone
pub fn non_negative_integer(s: &str) -> Option<u32> {
    s.parse().ok().filter(|_| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

pub const VERIFY_REQUIREMENTS: &[&str] = &["head", "verdict"];

// spec: evidence-kit/SPEC.md §Layout and configuration — the reuse read adds the exclude magic
// itself, so an element carries none of its own and stays relative to the tree
pub fn reuse_pathspec(p: &str) -> bool {
    !p.is_empty() && !p.starts_with([':', '/'])
}

// spec: evidence-kit/SPEC.md §Layout and configuration — a reach member's pathspecs, `None` where it
// holds no word or a word the ignore test refuses, so no reader can take a malformed member as narrower
pub fn reach_words(member: &str) -> Option<Vec<String>> {
    let words: Vec<String> = member.split_whitespace().map(String::from).collect();
    (!words.is_empty() && words.iter().all(|w| reuse_pathspec(w))).then_some(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(name: &'static str, value: &str) -> Vec<String> {
        let mut v: Values = Values::new();
        v.insert(name, (Value::Scalar(value.to_string()), Origin::Tracked));
        validate(&v)
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — the untracked-file selection is one of
    // its two words, spelled exactly
    #[test]
    fn the_untracked_selection_admits_only_its_two_words() {
        assert!(one("EVIDENCE_KIT_TREE_UNTRACKED", "ignore").is_empty());
        assert!(one("EVIDENCE_KIT_TREE_UNTRACKED", "count").is_empty());
        for bad in ["", "off", "Count", "all"] {
            let e = one("EVIDENCE_KIT_TREE_UNTRACKED", bad);
            assert!(e.len() == 1 && e[0].contains("want ignore or count"), "{:?} -> {:?}", bad, e);
        }
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — the verify requirements are a set of
    // known words, empty selecting none
    #[test]
    fn the_verify_requirements_admit_only_known_words() {
        for ok in ["", "head", "verdict", "head verdict", " verdict  head "] {
            assert!(one("EVIDENCE_KIT_VERIFY_REQUIRE", ok).is_empty(), "{:?}", ok);
        }
        let e = one("EVIDENCE_KIT_VERIFY_REQUIRE", "head ahead Verdict");
        assert_eq!(e.len(), 2, "{:?}", e);
        assert!(e[0].contains("'ahead'") && e[1].contains("'Verdict'") && e[0].contains("head, verdict"), "{:?}", e);
    }

    fn arrays(rows: &[(&'static str, &[&str])]) -> Vec<String> {
        let mut v: Values = Values::new();
        for (name, elems) in rows {
            let elems = elems.iter().map(|s| s.to_string()).collect();
            v.insert(name, (Value::Indexed(elems), Origin::Tracked));
        }
        validate(&v)
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a reuse suite is a roster suite, and an
    // ignored path is a plain tree-relative pathspec
    #[test]
    fn the_reuse_knobs_admit_roster_suites_and_plain_pathspecs() {
        let ok = arrays(&[
            ("EVIDENCE_KIT_SUITES", &["a", "b"]),
            ("EVIDENCE_KIT_REUSE_SUITES", &["b"]),
            ("EVIDENCE_KIT_REUSE_IGNORE", &[".workflow/", "TASK-QUEUE.md", "docs/*.md"]),
        ]);
        assert!(ok.is_empty(), "{:?}", ok);
        let e = arrays(&[("EVIDENCE_KIT_SUITES", &["a"]), ("EVIDENCE_KIT_REUSE_SUITES", &["a", "c"])]);
        assert!(e.len() == 1 && e[0].contains("'c'") && e[0].contains("EVIDENCE_KIT_SUITES does not"), "{:?}", e);
        let e = arrays(&[("EVIDENCE_KIT_REUSE_IGNORE", &["", ":(glob)x", "/abs", "ok/"])]);
        assert_eq!(e.len(), 3, "{:?}", e);
        assert!(e.iter().all(|m| m.contains("no plain tree-relative pathspec")), "{:?}", e);
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — the reuse window is decimal digits alone
    #[test]
    fn the_reuse_window_admits_only_a_non_negative_integer() {
        for ok in ["0", "1", "30"] {
            assert!(one("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS", ok).is_empty(), "{:?}", ok);
        }
        for bad in ["-1", "x", "", "+1", "1.5", "99999999999"] {
            let e = one("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS", bad);
            assert!(e.len() == 1 && e[0].contains("EVIDENCE_KIT_REUSE_MAX_AGE_DAYS") && e[0].contains("non-negative decimal integer"), "{:?} -> {:?}", bad, e);
        }
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — the jobs count is a positive integer, and a
    // parallel suite the roster does not hold names nothing rather than refusing
    #[test]
    fn the_jobs_count_admits_only_a_positive_integer() {
        for ok in ["1", "2", "64"] {
            assert!(one("EVIDENCE_KIT_JOBS", ok).is_empty(), "{:?}", ok);
        }
        for bad in ["0", "-1", "x", "", "+1", "1.5", "999999999999999999999999"] {
            let e = one("EVIDENCE_KIT_JOBS", bad);
            assert!(e.len() == 1 && e[0].contains("EVIDENCE_KIT_JOBS") && e[0].contains("not a positive decimal integer"), "{:?} -> {:?}", bad, e);
        }
        let e = arrays(&[("EVIDENCE_KIT_SUITES", &["a"]), ("EVIDENCE_KIT_PARALLEL_SUITES", &["a", "c"])]);
        assert!(e.is_empty(), "{:?}", e);
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — the mutation bound is a positive count of
    // seconds, read after an empty value has taken the default
    #[test]
    fn the_mutation_bound_admits_only_a_positive_integer() {
        for ok in ["1", "3600", "99999999999"] {
            assert!(one("EVIDENCE_KIT_MUTATION_TIMEOUT", ok).is_empty(), "{:?}", ok);
        }
        for bad in ["0", "-1", "x", "", "+1", "1.5"] {
            let e = one("EVIDENCE_KIT_MUTATION_TIMEOUT", bad);
            assert!(e.len() == 1 && e[0].contains("EVIDENCE_KIT_MUTATION_TIMEOUT") && e[0].contains("positive decimal integer"), "{:?} -> {:?}", bad, e);
        }
    }

    fn reach(suites: &[&str], members: &[(&str, &str)]) -> Vec<String> {
        let mut v: Values = Values::new();
        v.insert("EVIDENCE_KIT_SUITES", (Value::Indexed(suites.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
        let pairs = members.iter().map(|(k, x)| (k.to_string(), x.to_string())).collect();
        v.insert(REACH_PREFIX, (Value::Keyed(pairs), Origin::Default));
        validate(&v)
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a reach member is one or more plain
    // tree-relative pathspecs, and its suffix a roster suite
    #[test]
    fn the_reach_family_admits_roster_suites_and_plain_pathspecs() {
        let ok = reach(&["unit", "e2e"], &[("unit", "native/ evidence-kit/"), ("e2e", "  docs/*.md ")]);
        assert!(ok.is_empty(), "{:?}", ok);
        for bad in ["", "   ", ":(glob)x", "/abs", "ok/ :(exclude)x"] {
            let e = reach(&["unit"], &[("unit", bad)]);
            assert!(e.len() == 1 && e[0].contains("plain tree-relative pathspecs"), "{:?} -> {:?}", bad, e);
        }
        let e = reach(&["unit"], &[("unti", "src/")]);
        assert!(e.len() == 1 && e[0].contains("'unti'") && e[0].contains("EVIDENCE_KIT_SUITES does not"), "{:?}", e);
        assert_eq!(reach_words(" a  b/ "), Some(vec!["a".to_string(), "b/".to_string()]));
        assert_eq!(reach_words("a /b"), None, "one malformed word refuses the whole member");
    }

    fn hygiene(suites: &[&str], budgets: &[(&str, &str)], flakes: &[(&str, &str)], action: &str) -> Vec<String> {
        let mut v: Values = Values::new();
        let pairs = |p: &[(&str, &str)]| p.iter().map(|(k, x)| (k.to_string(), x.to_string())).collect();
        v.insert("EVIDENCE_KIT_SUITES", (Value::Indexed(suites.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
        v.insert(BUDGET_PREFIX, (Value::Keyed(pairs(budgets)), Origin::Default));
        v.insert(FLAKE_PREFIX, (Value::Keyed(pairs(flakes)), Origin::Default));
        v.insert("EVIDENCE_KIT_HYGIENE_ACTION", (Value::Scalar(action.to_string()), Origin::Tracked));
        validate(&v)
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a budget is a positive decimal, a re-run
    // count a positive integer, the action one of two words, and each member's suffix a roster suite
    #[test]
    fn the_hygiene_knobs_admit_roster_suites_and_values_of_their_shape() {
        let ok = hygiene(&["unit", "e2e"], &[("unit", "0.5"), ("e2e", "30")], &[("unit", "3")], "fail");
        assert!(ok.is_empty(), "{:?}", ok);
        for bad in ["", "0", "0.0", "-1", ".5", "1.", "1e3", "2s"] {
            let e = hygiene(&["unit"], &[("unit", bad)], &[], "report");
            assert!(e.len() == 1 && e[0].contains("want a positive decimal"), "{:?} -> {:?}", bad, e);
        }
        for bad in ["", "0", "-2", "1.5", "+3", "99999999999"] {
            let e = hygiene(&["unit"], &[], &[("unit", bad)], "report");
            assert!(e.len() == 1 && e[0].contains("want a positive integer"), "{:?} -> {:?}", bad, e);
        }
        for bad in ["off", "Report", ""] {
            let e = hygiene(&["unit"], &[], &[], bad);
            assert!(e.len() == 1 && e[0].contains("want report or fail"), "{:?} -> {:?}", bad, e);
        }
        let e = hygiene(&["unit"], &[("unti", "1")], &[("ghost", "2")], "report");
        assert_eq!(e.len(), 2, "{:?}", e);
        assert!(e[0].contains("'unti'") && e[1].contains("'ghost'") && e[0].contains("EVIDENCE_KIT_SUITES does not"), "{:?}", e);
    }
}
