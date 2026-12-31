// spec: lifecycle-kit/SPEC.md §Layout and configuration — lifecycle-kit's static knob table and the
// stage machine's validator
use super::gate_sdk::is_positive as positive;
use super::{indexed, keyed, scalar, Kit, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, COMPARED, EXCLUSION, NO_PATH, WRITTEN};

fn input_scalar(resolve: Resolve, name: &str) -> Result<String, String> {
    match resolve(name)? {
        (Value::Scalar(s), _) => Ok(s),
        (v, _) => Ok(v.wire()),
    }
}

fn queue_file(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_QUEUE_FILE").map(Value::Scalar)
}

fn in_workflow_dir(resolve: Resolve, base: &str) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_WORKFLOW_DIR").map(|d| Value::Scalar(format!("{}/{}", d, base)))
}

fn state_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "WORKFLOW-STATE.txt")
}

fn lesson_evidence_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "lesson-evidence.txt")
}

fn gap_inbox_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "gap-inbox.md")
}

fn consult_inbox_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "consult-items.md")
}

fn survey_record_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "survey-record.md")
}

fn disposed_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "disposed-findings.txt")
}

fn finding_disposition_file(resolve: Resolve) -> Result<Value, String> {
    in_workflow_dir(resolve, "finding-dispositions.txt")
}

// spec: lifecycle-kit/SPEC.md §The state machine — the journal pattern defers to the scratch dir's
// own knob rather than restating its literal
fn stage_journal_pattern(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_TMP_DIR").map(|d| Value::Scalar(format!("{}/<stage>-journal.md", d)))
}

fn audit_stage(resolve: Resolve) -> Result<String, String> {
    input_scalar(resolve, "LIFECYCLE_KIT_AUDIT_STAGE")
}

fn audit_entry_stage(resolve: Resolve) -> Result<Value, String> {
    let a = audit_stage(resolve)?;
    Ok(Value::Scalar(if a.is_empty() { String::new() } else { "build".to_string() }))
}

fn waiver_token(resolve: Resolve) -> Result<Value, String> {
    let a = audit_stage(resolve)?;
    Ok(Value::Scalar(if a.is_empty() { a } else { format!("{}-waived", a) }))
}

// spec: lifecycle-kit/SPEC.md §The survey record — the queue file alone, the one permanent surface
// this kit owns
fn permanent_surface_globs(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "LIFECYCLE_KIT_QUEUE_FILE").map(|q| Value::Indexed(vec![q]))
}

pub const KIT: Kit = Kit {
    root: "lifecycle-kit",
    rows: &[
        Row::indexed("LIFECYCLE_KIT_STAGES", &["scope", "align", "build", "validate", "close"]),
        Row::keyed(
            "LIFECYCLE_KIT_PREDECESSOR",
            &[("align", "scope"), ("build", "scope"), ("validate", "build"), ("close", "validate")],
        ),
        Row::scalar("LIFECYCLE_KIT_FIRST_STAGE", "scope"),
        Row::scalar("LIFECYCLE_KIT_DRAIN_STAGE", "validate"),
        Row::indexed("LIFECYCLE_KIT_ACTIVE_SECTIONS", &["New Features", "Technical Debt"]),
        Row::scalar("LIFECYCLE_KIT_AUDIT_STAGE", "align"),
        Row::derived("LIFECYCLE_KIT_AUDIT_ENTRY_STAGE", Shape::Scalar, audit_entry_stage, &["LIFECYCLE_KIT_AUDIT_STAGE"]),
        Row::derived("LIFECYCLE_KIT_WAIVER_TOKEN", Shape::Scalar, waiver_token, &["LIFECYCLE_KIT_AUDIT_STAGE"]),
        Row::scalar("LIFECYCLE_KIT_AMENDMENT_GLOB", "SPEC-*.md").corpus(),
        Row::scalar("LIFECYCLE_KIT_ROSTER_BASENAME", "SPEC.md"),
        Row::indexed("LIFECYCLE_KIT_CONTRACT_TOKENS", &["SPEC.md", "proto/"]).silent(NO_PATH),
        Row::scalar("LIFECYCLE_KIT_MIRROR_ROOT", "").silent(COMPARED),
        Row::scalar("LIFECYCLE_KIT_SKILLS_DIR", ".claude/commands").reader_refuses(),
        Row::scalar("LIFECYCLE_KIT_SESSION_BOUNDARY", "stage"),
        Row::scalar("LIFECYCLE_KIT_AGENT_FILE", "CLAUDE.md").input(),
        Row::scalar("LIFECYCLE_KIT_STAGE_CONTRACT_FRAME", "lifecycle-kit/templates/frames/stage-contract.md").reader_refuses(),
        Row::scalar("LIFECYCLE_KIT_STAGE_CONTRACT_SWEEP_FRAME", "lifecycle-kit/templates/frames/stage-contract-sweep.md").reader_refuses(),
        Row::indexed("LIFECYCLE_KIT_STAGE_EXECUTOR", &[]),
        Row::scalar("LIFECYCLE_KIT_CRITIQUE_ADAPTER", ""),
        Row::scalar("LIFECYCLE_KIT_CONSULT_CLASS", "judgment"),
        Row::scalar("LIFECYCLE_KIT_SHIM_NGRAM", "9"),
        Row::indexed("LIFECYCLE_KIT_SHIM_DEDUP_CORPUS", &[]).input(),
        Row::derived("LIFECYCLE_KIT_QUEUE_FILE", Shape::Scalar, queue_file, &["GATE_SDK_QUEUE_FILE"]).at_root().input(),
        Row::derived("LIFECYCLE_KIT_STATE_FILE", Shape::Scalar, state_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root().reader_refuses(),
        Row::derived(
            "LIFECYCLE_KIT_LESSON_EVIDENCE_FILE",
            Shape::Scalar,
            lesson_evidence_file,
            &["GATE_SDK_WORKFLOW_DIR"],
        )
        .at_root()
        .reader_refuses(),
        Row::derived("LIFECYCLE_KIT_GAP_INBOX_FILE", Shape::Scalar, gap_inbox_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root()
            .silent(WRITTEN),
        Row::derived(
            "LIFECYCLE_KIT_CONSULT_INBOX_FILE",
            Shape::Scalar,
            consult_inbox_file,
            &["GATE_SDK_WORKFLOW_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived(
            "LIFECYCLE_KIT_SURVEY_RECORD_FILE",
            Shape::Scalar,
            survey_record_file,
            &["GATE_SDK_WORKFLOW_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::derived("LIFECYCLE_KIT_DISPOSED_FILE", Shape::Scalar, disposed_file, &["GATE_SDK_WORKFLOW_DIR"]).at_root()
            .silent(WRITTEN),
        Row::scalar("LIFECYCLE_KIT_RECURRENCE_THRESHOLD", "2"),
        Row::scalar("LIFECYCLE_KIT_FINDING_LEDGER_FILE", "").reader_refuses(),
        Row::derived(
            "LIFECYCLE_KIT_FINDING_DISPOSITION_FILE",
            Shape::Scalar,
            finding_disposition_file,
            &["GATE_SDK_WORKFLOW_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::indexed("LIFECYCLE_KIT_FINDING_CLASSES", &[]),
        Row::scalar("LIFECYCLE_KIT_FINDING_THRESHOLD", "3"),
        Row::scalar("LIFECYCLE_KIT_FINDING_WINDOW_DAYS", "off"),
        Row::scalar("LIFECYCLE_KIT_FINDING_MODE", "advise"),
        Row::scalar("LIFECYCLE_KIT_SCOPE_BATCH_FLOOR", "off"),
        Row::derived(
            "LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN",
            Shape::Scalar,
            stage_journal_pattern,
            &["GATE_SDK_TMP_DIR"],
        )
        .at_root()
        .silent(WRITTEN),
        Row::scalar("LIFECYCLE_KIT_STAGE_JOURNAL_REQUIRE", "0"),
        Row::scalar("LIFECYCLE_KIT_LEAD_JOURNAL_FILE", "lead-journal.md").silent(WRITTEN),
        Row::scalar("LIFECYCLE_KIT_DISPATCH_MARKER_FILE", "stage-dispatch.txt").silent(WRITTEN),
        Row::indexed("LIFECYCLE_KIT_STAGE_SESSION_TYPES", &[]),
        Row::indexed("LIFECYCLE_KIT_CLOSE_SURFACE_GLOBS", &["*/SPEC.md"]).corpus(),
        Row::scalar("LIFECYCLE_KIT_RULING_RECORD", "").reader_refuses(),
        Row::indexed("LIFECYCLE_KIT_RULING_CITERS", &[]).corpus(),
        Row::scalar("LIFECYCLE_KIT_RULING_ORACLE_TIMEOUT", "10"),
        Row::indexed("LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS", &[]).corpus(),
        Row::indexed("LIFECYCLE_KIT_RULING_CLAIM_RE", &[]),
        Row::indexed("LIFECYCLE_KIT_STAMPED_CLASS_RE", &[]),
        Row::indexed("LIFECYCLE_KIT_BOUND_AUTHORITY_RE", &[]),
        Row::scalar("LIFECYCLE_KIT_AUDIT_ROSTER_FILE", "").at_root().input(),
        Row::scalar("LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP", "1500"),
        Row::indexed("LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS", &[]).corpus(),
        Row::indexed("LIFECYCLE_KIT_AUDIT_VERDICTS", &["clear", "findings", "declined"]),
        Row::indexed("LIFECYCLE_KIT_AUDIT_SEVERITIES", &[]),
        Row::scalar("LIFECYCLE_KIT_AUDIT_FILE_FLOOR", ""),
        Row::indexed("LIFECYCLE_KIT_AUDIT_FILE_CMD", &[]).command(),
        Row::scalar("LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT", "30"),
        Row::derived(
            "LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS",
            Shape::Indexed,
            permanent_surface_globs,
            &["LIFECYCLE_KIT_QUEUE_FILE"],
        )
        .corpus(),
        Row::indexed("LIFECYCLE_KIT_BOUNDARY_TRUNCATE", &[]).at_root().silent(ABSENCE_MEANT),
        Row::indexed("LIFECYCLE_KIT_BOUNDARY_REQUIRE", &[]).at_root().reader_refuses(),
        Row::indexed("LIFECYCLE_KIT_BOUNDARY_PRESERVE", &[]).silent(EXCLUSION),
        Row::scalar("LIFECYCLE_KIT_BOUNDARY_WORKTREE_CHECK", "1"),
        Row::scalar("LIFECYCLE_KIT_WORKTREE_LOCK_PID_RE", ""),
        Row::indexed("LIFECYCLE_KIT_ENTRY_PREFLIGHT", &[]),
        Row::scalar("LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE", "").at_root().silent(ABSENCE_MEANT),
        Row::scalar("LIFECYCLE_KIT_PEER_CHANNEL", ""),
    ],
    validate: Some(("stage-machine config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    // spec: gate-sdk/SPEC.md §The knob file — LIFECYCLE_KIT_SESSIONS_DIR resolves from the process
    // environment only (`--emit session-id`); a knob file must never set a session identity, and
    // `smoke/` is withheld from the payload, so this is its one definition site.
    removed: &[],
    env_only: &["LIFECYCLE_KIT_SESSIONS_DIR"],
};

// spec: lifecycle-kit/SPEC.md §Layout and configuration — a broken machine gates nothing: the stage
// relations, the switches, the journal placeholder and the lock-reason pattern
fn validate(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let stages: &[String] = indexed(v, "LIFECYCLE_KIT_STAGES").unwrap_or(&[]);
    let known = |s: &str| stages.iter().any(|x| x == s);
    if stages.is_empty() {
        errs.push("LIFECYCLE_KIT_STAGES is empty".to_string());
    }
    for n in [
        "LIFECYCLE_KIT_SKILLS_DIR",
        "LIFECYCLE_KIT_LESSON_EVIDENCE_FILE",
        "LIFECYCLE_KIT_GAP_INBOX_FILE",
        "LIFECYCLE_KIT_CONSULT_INBOX_FILE",
        "LIFECYCLE_KIT_SURVEY_RECORD_FILE",
        "LIFECYCLE_KIT_LEAD_JOURNAL_FILE",
        "LIFECYCLE_KIT_DISPATCH_MARKER_FILE",
    ] {
        if scalar(v, n).is_some_and(str::is_empty) {
            errs.push(format!("{} is empty", n));
        }
    }
    for n in ["LIFECYCLE_KIT_SHIM_NGRAM", "LIFECYCLE_KIT_RECURRENCE_THRESHOLD", "LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT"] {
        if let Some(s) = scalar(v, n) {
            if !positive(s) {
                errs.push(format!("{} '{}' is not a positive integer", n, s));
            }
        }
    }
    if let Some(s) = scalar(v, "LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP").filter(|s| *s != "off" && !positive(s)) {
        errs.push(format!("LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP '{}' is neither a positive integer nor off", s));
    }
    if let Some(s) = scalar(v, "LIFECYCLE_KIT_SCOPE_BATCH_FLOOR").filter(|s| *s != "off" && *s != "break-even" && !positive(s)) {
        errs.push(format!(
            "LIFECYCLE_KIT_SCOPE_BATCH_FLOOR '{}' is none of off, break-even or a positive integer",
            s
        ));
    }
    for n in ["LIFECYCLE_KIT_FINDING_THRESHOLD", "LIFECYCLE_KIT_FINDING_WINDOW_DAYS"] {
        if let Some(s) = scalar(v, n).filter(|s| *s != "off" && !positive(s)) {
            errs.push(format!("{} '{}' is neither a positive integer nor off", n, s));
        }
    }
    if let Some(m) = scalar(v, "LIFECYCLE_KIT_FINDING_MODE").filter(|m| *m != "block" && *m != "advise") {
        errs.push(format!("LIFECYCLE_KIT_FINDING_MODE '{}' is neither 'block' nor 'advise'", m));
    }
    let classes: &[String] = indexed(v, "LIFECYCLE_KIT_FINDING_CLASSES").unwrap_or(&[]);
    for (n, w) in classes.iter().enumerate() {
        if !crate::gates::audit_roster::word(w) {
            errs.push(format!("LIFECYCLE_KIT_FINDING_CLASSES class '{}' is off the grammar [a-z][a-z0-9-]*", w));
        } else if classes[..n].contains(w) {
            errs.push(format!("LIFECYCLE_KIT_FINDING_CLASSES names '{}' twice", w));
        }
    }
    if let Some(words) = indexed(v, "LIFECYCLE_KIT_AUDIT_VERDICTS") {
        if words.is_empty() {
            errs.push("LIFECYCLE_KIT_AUDIT_VERDICTS is empty".to_string());
        }
        for (n, w) in words.iter().enumerate() {
            if !crate::gates::audit_roster::word(w) {
                errs.push(format!("LIFECYCLE_KIT_AUDIT_VERDICTS word '{}' is off the grammar [a-z][a-z0-9-]*", w));
            } else if words[..n].contains(w) {
                errs.push(format!("LIFECYCLE_KIT_AUDIT_VERDICTS names '{}' twice", w));
            }
        }
    }
    // spec: lifecycle-kit/SPEC.md §Layout and configuration — the severity words, lowest first, and a
    // floor that is one of them
    let severities: &[String] = indexed(v, "LIFECYCLE_KIT_AUDIT_SEVERITIES").unwrap_or(&[]);
    for (n, w) in severities.iter().enumerate() {
        if !crate::gates::audit_roster::word(w) {
            errs.push(format!("LIFECYCLE_KIT_AUDIT_SEVERITIES word '{}' is off the grammar [a-z][a-z0-9-]*", w));
        } else if severities[..n].contains(w) {
            errs.push(format!("LIFECYCLE_KIT_AUDIT_SEVERITIES names '{}' twice", w));
        }
    }
    if let Some(f) = scalar(v, "LIFECYCLE_KIT_AUDIT_FILE_FLOOR").filter(|f| !f.is_empty()) {
        if severities.is_empty() {
            errs.push(format!("LIFECYCLE_KIT_AUDIT_FILE_FLOOR '{}' is set but LIFECYCLE_KIT_AUDIT_SEVERITIES is empty", f));
        } else if !severities.iter().any(|s| s == f) {
            errs.push(format!("LIFECYCLE_KIT_AUDIT_FILE_FLOOR '{}' is not in LIFECYCLE_KIT_AUDIT_SEVERITIES", f));
        }
    }
    if let Some(b) = scalar(v, "LIFECYCLE_KIT_SESSION_BOUNDARY") {
        if b != "stage" && b != "iteration" {
            errs.push(format!("LIFECYCLE_KIT_SESSION_BOUNDARY '{}' is neither 'stage' nor 'iteration'", b));
        }
    }
    if let Some(f) = scalar(v, "LIFECYCLE_KIT_FIRST_STAGE") {
        if !known(f) {
            errs.push(format!("LIFECYCLE_KIT_FIRST_STAGE '{}' is not in LIFECYCLE_KIT_STAGES", f));
        }
    }
    let pred: &[(String, String)] = keyed(v, "LIFECYCLE_KIT_PREDECESSOR").unwrap_or(&[]);
    for (k, p) in pred {
        if !known(k) {
            errs.push(format!("LIFECYCLE_KIT_PREDECESSOR key '{}' is not in LIFECYCLE_KIT_STAGES", k));
        }
        if !known(p) {
            errs.push(format!("LIFECYCLE_KIT_PREDECESSOR[{}]='{}' is not in LIFECYCLE_KIT_STAGES", k, p));
        }
    }
    if let Some(d) = scalar(v, "LIFECYCLE_KIT_DRAIN_STAGE").filter(|d| !d.is_empty()) {
        if !known(d) {
            errs.push(format!("LIFECYCLE_KIT_DRAIN_STAGE '{}' is not in LIFECYCLE_KIT_STAGES", d));
        }
        // spec: lifecycle-kit/SPEC.md §check-stage-entry — a terminal drain stage is fail-closed
        // config: a [drain-exempt:] tag with no reachable successor backstop is a permanent exemption
        if !pred.iter().any(|(_, p)| p == d) {
            errs.push(format!(
                "LIFECYCLE_KIT_DRAIN_STAGE '{}' is terminal (no LIFECYCLE_KIT_PREDECESSOR entry names it) — the drain-exempt backstop would never run",
                d
            ));
        }
    }
    for n in ["LIFECYCLE_KIT_AUDIT_STAGE", "LIFECYCLE_KIT_AUDIT_ENTRY_STAGE"] {
        if let Some(s) = scalar(v, n).filter(|s| !s.is_empty()) {
            if !known(s) {
                errs.push(format!("{} '{}' is not in LIFECYCLE_KIT_STAGES", n, s));
            }
        }
    }
    if let Some(w) = scalar(v, "LIFECYCLE_KIT_WAIVER_TOKEN").filter(|w| !w.is_empty()) {
        if known(w) {
            errs.push(format!("LIFECYCLE_KIT_WAIVER_TOKEN '{}' collides with a stage name", w));
        }
    }
    for pf in indexed(v, "LIFECYCLE_KIT_ENTRY_PREFLIGHT").unwrap_or(&[]) {
        match pf.split_once('=') {
            None => errs.push(format!("LIFECYCLE_KIT_ENTRY_PREFLIGHT entry '{}' lacks the '<stage>=<command>' shape", pf)),
            Some((s, _)) if !known(s) => errs.push(format!(
                "LIFECYCLE_KIT_ENTRY_PREFLIGHT stage key '{}' is not in LIFECYCLE_KIT_STAGES",
                s
            )),
            Some(_) => {}
        }
    }
    // spec: lifecycle-kit/SPEC.md §Layout and configuration — each executor element is
    // `<stage>=<adapter>`, a configured stage bound once to a name in the shape delegation-kit's
    // validator holds an adapter name to; the adapter table itself is that kit's to read
    let mut bound: Vec<&str> = Vec::new();
    for e in indexed(v, "LIFECYCLE_KIT_STAGE_EXECUTOR").unwrap_or(&[]) {
        let Some((s, a)) = e.split_once('=') else {
            errs.push(format!("LIFECYCLE_KIT_STAGE_EXECUTOR element '{}' lacks the '<stage>=<adapter>' shape", e));
            continue;
        };
        if !known(s) {
            errs.push(format!("LIFECYCLE_KIT_STAGE_EXECUTOR stage key '{}' is not in LIFECYCLE_KIT_STAGES", s));
        }
        if bound.contains(&s) {
            errs.push(format!("LIFECYCLE_KIT_STAGE_EXECUTOR binds stage '{}' twice", s));
        }
        bound.push(s);
        if a.is_empty() {
            errs.push(format!("LIFECYCLE_KIT_STAGE_EXECUTOR element '{}' has an empty adapter", e));
        } else if !super::delegation_kit::adapter_name(a) {
            errs.push(format!("LIFECYCLE_KIT_STAGE_EXECUTOR adapter '{}' is outside [a-z0-9-]", a));
        }
    }
    if let Some(a) = scalar(v, "LIFECYCLE_KIT_CRITIQUE_ADAPTER").filter(|a| !a.is_empty()) {
        if !super::delegation_kit::adapter_name(a) {
            errs.push(format!("LIFECYCLE_KIT_CRITIQUE_ADAPTER '{}' is outside [a-z0-9-]", a));
        }
    }
    // spec: lifecycle-kit/SPEC.md §Layout and configuration — the consultation's class is one name in
    // the shape delegation-kit holds a class to; that kit's roster is its own to read
    if let Some(c) = scalar(v, "LIFECYCLE_KIT_CONSULT_CLASS") {
        if c.is_empty() {
            errs.push("LIFECYCLE_KIT_CONSULT_CLASS is empty".to_string());
        } else if !crate::tier::name(c) {
            errs.push(format!("LIFECYCLE_KIT_CONSULT_CLASS '{}' is outside [a-z0-9-]", c));
        } else if c == "-" {
            errs.push("LIFECYCLE_KIT_CONSULT_CLASS is a lone dash, which a foreign session's record reads as no class".to_string());
        }
    }
    for n in ["LIFECYCLE_KIT_BOUNDARY_WORKTREE_CHECK", "LIFECYCLE_KIT_STAGE_JOURNAL_REQUIRE"] {
        if let Some(s) = scalar(v, n) {
            if s != "0" && s != "1" {
                errs.push(format!("{} must be 0|1 (got '{}')", n, s));
            }
        }
    }
    // spec: lifecycle-kit/SPEC.md §The stage-machine adapters — a pattern with no placeholder names one
    // file for every stage, so the entry assertion would read the wrong session's journal and pass
    if let Some(p) = scalar(v, "LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN") {
        if !p.contains("<stage>") {
            errs.push(format!("LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN '{}' carries no '<stage>' placeholder", p));
        }
    }
    // spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the lock-reason pattern is judged by
    // the engine that will match it, and refused for any shape outside its one-group capture
    if let Some(re) = scalar(v, "LIFECYCLE_KIT_WORKTREE_LOCK_PID_RE").filter(|r| !r.is_empty()) {
        if let Err(e) = crate::ere::EreCapture::compile(re) {
            errs.push(format!(
                "LIFECYCLE_KIT_WORKTREE_LOCK_PID_RE '{}' is refused — the group is the holder's pid: {}",
                re, e
            ));
        }
    }
    errs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ere::EreCapture;
    use crate::knobs::Origin;

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — one firing row per executor-binding
    // refusal, every finding of a table reported together, beside a table that passes
    #[test]
    fn every_executor_binding_refusal_fires_on_its_own_shape() {
        let run = |elems: &[&str]| {
            let list = |xs: &[&str]| (Value::Indexed(xs.iter().map(|s| s.to_string()).collect()), Origin::Tracked);
            let mut v: Values = Values::new();
            v.insert("LIFECYCLE_KIT_STAGES", list(&["scope", "align", "build"]));
            v.insert("LIFECYCLE_KIT_STAGE_EXECUTOR", list(elems));
            validate(&v)
        };
        let cases: &[(&str, &[&str])] = &[
            ("lacks the '<stage>=<adapter>' shape", &["align"]),
            ("stage key 'polish' is not in LIFECYCLE_KIT_STAGES", &["polish=demo"]),
            ("binds stage 'align' twice", &["align=demo", "align=other"]),
            ("element 'align=' has an empty adapter", &["align="]),
            ("adapter 'Demo_1' is outside [a-z0-9-]", &["align=Demo_1"]),
        ];
        for (want, elems) in cases {
            let errs = run(elems);
            assert!(errs.iter().any(|e| e.contains(want)), "{:?} did not refuse with '{}': {:?}", elems, want, errs);
        }
        let all = run(&["align", "polish=demo", "scope="]);
        assert_eq!(all.iter().filter(|e| e.contains("LIFECYCLE_KIT_STAGE_EXECUTOR")).count(), 3, "{:?}", all);
        let clean = run(&["align=demo-1", "scope=other"]);
        assert!(!clean.iter().any(|e| e.contains("LIFECYCLE_KIT_STAGE_EXECUTOR")), "{:?}", clean);
        assert!(!run(&[]).iter().any(|e| e.contains("LIFECYCLE_KIT_STAGE_EXECUTOR")));
    }

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — the critique adapter is one name in
    // the adapter-name shape, and empty is off
    #[test]
    fn a_critique_adapter_outside_the_name_shape_is_refused() {
        let run = |name: &str| {
            let mut v: Values = Values::new();
            v.insert("LIFECYCLE_KIT_CRITIQUE_ADAPTER", (Value::Scalar(name.to_string()), Origin::Tracked));
            validate(&v).into_iter().filter(|e| e.contains("LIFECYCLE_KIT_CRITIQUE_ADAPTER")).collect::<Vec<_>>()
        };
        for bad in ["Demo_1", "demo expert", "demo=x"] {
            assert_eq!(run(bad), vec![format!("LIFECYCLE_KIT_CRITIQUE_ADAPTER '{}' is outside [a-z0-9-]", bad)]);
        }
        assert!(run("demo-1").is_empty() && run("").is_empty());
    }

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — the finding-class knobs: a threshold and a
    // window each a positive integer or off, a mode of two words, a class set of distinct words
    #[test]
    fn every_finding_class_knob_refusal_fires_on_its_own_shape() {
        let run = |name: &'static str, val: Value| {
            let mut v: Values = Values::new();
            v.insert(name, (val, Origin::Tracked));
            validate(&v).into_iter().filter(|e| e.contains(name)).count()
        };
        let sc = |s: &str| Value::Scalar(s.to_string());
        let list = |xs: &[&str]| Value::Indexed(xs.iter().map(|s| s.to_string()).collect());
        for n in ["LIFECYCLE_KIT_FINDING_THRESHOLD", "LIFECYCLE_KIT_FINDING_WINDOW_DAYS"] {
            for good in ["off", "1", "30"] {
                assert_eq!(run(n, sc(good)), 0, "{} {}", n, good);
            }
            for bad in ["", "0", "-2", "3d", "Off"] {
                assert_eq!(run(n, sc(bad)), 1, "{} {}", n, bad);
            }
        }
        for good in ["block", "advise"] {
            assert_eq!(run("LIFECYCLE_KIT_FINDING_MODE", sc(good)), 0, "{}", good);
        }
        for bad in ["", "warn", "Block", "off"] {
            assert_eq!(run("LIFECYCLE_KIT_FINDING_MODE", sc(bad)), 1, "{}", bad);
        }
        assert_eq!(run("LIFECYCLE_KIT_FINDING_CLASSES", list(&[])), 0);
        assert_eq!(run("LIFECYCLE_KIT_FINDING_CLASSES", list(&["stale-count", "dead-link"])), 0);
        assert_eq!(run("LIFECYCLE_KIT_FINDING_CLASSES", list(&["Stale", "dead link", "-x"])), 3);
        assert_eq!(run("LIFECYCLE_KIT_FINDING_CLASSES", list(&["stale", "stale"])), 1);
    }

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — the batch floor takes three forms
    #[test]
    fn a_batch_floor_outside_its_three_forms_is_refused() {
        let run = |s: &str| {
            let mut v: Values = Values::new();
            v.insert("LIFECYCLE_KIT_SCOPE_BATCH_FLOOR", (Value::Scalar(s.to_string()), Origin::Tracked));
            validate(&v).into_iter().filter(|e| e.contains("LIFECYCLE_KIT_SCOPE_BATCH_FLOOR")).count()
        };
        for good in ["off", "break-even", "4"] {
            assert_eq!(run(good), 0, "{}", good);
        }
        for bad in ["", "0", "-1", "breakeven", "2.5"] {
            assert_eq!(run(bad), 1, "{}", bad);
        }
    }

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — the consultation's class is one name in
    // the class-name shape, never empty, and a class no roster holds is not this validator's to refuse
    #[test]
    fn a_consult_class_outside_the_name_shape_is_refused() {
        let run = |name: &str| {
            let mut v: Values = Values::new();
            v.insert("LIFECYCLE_KIT_CONSULT_CLASS", (Value::Scalar(name.to_string()), Origin::Tracked));
            validate(&v).into_iter().filter(|e| e.contains("LIFECYCLE_KIT_CONSULT_CLASS")).collect::<Vec<_>>()
        };
        assert_eq!(run(""), vec!["LIFECYCLE_KIT_CONSULT_CLASS is empty".to_string()]);
        for bad in ["Expert", "two words", "a=b"] {
            assert_eq!(run(bad), vec![format!("LIFECYCLE_KIT_CONSULT_CLASS '{}' is outside [a-z0-9-]", bad)]);
        }
        assert_eq!(run("-").len(), 1);
        assert!(run("judgment").is_empty() && run("a-class-no-roster-holds").is_empty());
    }

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — the filing knobs' refusals, each on its
    // own shape, beside a set that passes
    #[test]
    fn a_severity_set_floor_or_filing_bound_off_its_shape_is_refused() {
        let run = |sev: &[&str], floor: &str, timeout: &str| {
            let mut v: Values = Values::new();
            v.insert("LIFECYCLE_KIT_AUDIT_SEVERITIES", (Value::Indexed(sev.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
            v.insert("LIFECYCLE_KIT_AUDIT_FILE_FLOOR", (Value::Scalar(floor.to_string()), Origin::Tracked));
            v.insert("LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT", (Value::Scalar(timeout.to_string()), Origin::Tracked));
            validate(&v).into_iter().filter(|e| e.contains("AUDIT")).collect::<Vec<_>>()
        };
        let cases: &[(&str, &[&str], &str, &str)] = &[
            ("word 'High' is off the grammar", &["low", "High"], "", "30"),
            ("names 'low' twice", &["low", "low"], "", "30"),
            ("FLOOR 'low' is set but LIFECYCLE_KIT_AUDIT_SEVERITIES is empty", &[], "low", "30"),
            ("FLOOR 'mid' is not in LIFECYCLE_KIT_AUDIT_SEVERITIES", &["low", "high"], "mid", "30"),
            ("TIMEOUT '0' is not a positive integer", &[], "", "0"),
        ];
        for (want, sev, floor, timeout) in cases {
            let errs = run(sev, floor, timeout);
            assert!(errs.iter().any(|e| e.contains(want)), "{:?}/{}/{} did not refuse with '{}': {:?}", sev, floor, timeout, want, errs);
        }
        assert!(run(&["low", "high"], "high", "30").is_empty());
        assert!(run(&[], "", "30").is_empty());
    }

    #[test]
    fn a_lock_pattern_needs_one_group_the_engine_compiles() {
        let no_group = EreCapture::compile("a \\([0-9]+\\)").err().expect("an escaped group compiled");
        assert!(no_group.to_string().contains("no capture group"), "{}", no_group);
        assert!(EreCapture::compile("([").is_err());
    }

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — every pattern this tree ships must stay
    // admitted and keep capturing its pid, so an engine change that would refuse one reds here
    #[test]
    fn every_shipped_lock_pattern_is_admitted_and_captures_its_pid() {
        let knobs_file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/lifecycle-config.knobs");
        let knobs = std::fs::read_to_string(knobs_file)
            .expect("cannot read this repo's lifecycle knob file");
        let repo = knobs
            .lines()
            .find_map(|l| l.strip_prefix("LIFECYCLE_KIT_WORKTREE_LOCK_PID_RE = "))
            .expect("the repo knob file sets no lock pattern");
        for (re, reason) in [
            (repo, "claude agent a1b2 (pid 4321 start 99)"),
            ("^held by pid ([0-9]+)$", "held by pid 4321"),
            ("^testharness \\(pid ([0-9]+)\\)$", "testharness (pid 4321)"),
        ] {
            let cap = EreCapture::compile(re).unwrap_or_else(|e| panic!("{:?} refused: {}", re, e));
            assert_eq!(cap.capture(reason).map(|(i, j)| &reason[i..j]), Some("4321"), "{:?}", re);
        }
    }
}
