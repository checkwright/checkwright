// spec: gate-sdk/SPEC.md §Layout and configuration — gate-sdk's static knob table: every layout and
// consumer knob its library defaulted, the locators and execution settings it refuses in a file
use super::{indexed, keyed, scalar, Kit, Packing, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, COMPARED, EXCLUSION, NO_PATH, WRITTEN};

// spec: gate-sdk/SPEC.md §check-config-surface — the three declaration knobs whose element is no
// pattern, each packing the tracked path its `couples=` token projects
const CONFIG_DECLARED_PACKING: Packing = Packing { sep: '=', fields: &[("owner", None), ("path", None)], head: None };
const CONFIG_RETIRING_PACKING: Packing = Packing { sep: '=', fields: &[("path", None), ("value", None)], head: None };
pub(crate) const CONFIG_BASELINE_PACKING: Packing =
    Packing { sep: ' ', fields: &[("path", None), ("key", None)], head: Some(crate::gates::config_surface::RETIRING) };

// spec: gate-sdk/SPEC.md §check-marked-block-fresh — a declared block's row: its page, its key, the
// globs its command reads and the command, which keeps the rest of the element
const MARKED_BLOCKS_PACKING: Packing =
    Packing { sep: ' ', fields: &[("page", None), ("key", None), ("inputs", Some(',')), ("command", None)], head: None };

fn input_scalar(resolve: Resolve, name: &str) -> Result<String, String> {
    resolve(name).map(|(v, _)| v.wire())
}

fn in_gates_dir(resolve: Resolve, base: &str) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_GATES_DIR").map(|d| Value::Scalar(format!("{}/{}", d, base)))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the observe log defaults under the scratch dir
fn hook_observe_log(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_TMP_DIR").map(|d| Value::Scalar(format!("{}/hook-observe.log", d)))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the impact preview's clone and the run scratch default to the scratch dir
fn in_tmp_dir(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_TMP_DIR").map(Value::Scalar)
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — the crate root is normalized where the row resolves, once
fn crate_root(resolve: Resolve) -> Result<String, String> {
    input_scalar(resolve, "GATE_SDK_NATIVE_CRATE").map(|c| c.trim_end_matches('/').to_string())
}

fn in_crate(resolve: Resolve, base: &str) -> Result<Value, String> {
    crate_root(resolve).map(|c| Value::Scalar(format!("{}/{}", c, base)))
}

fn root_allowlist(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "root-allowlist.list")
}

fn core_files_file(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "core-files.list")
}

fn identity_file(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "identity.conf")
}

fn tests_dir(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "gate-tests")
}

fn graph_artifact(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "CHECK-GRAPH.html")
}

fn graph_theme_dir(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "graph-theme")
}

fn graph_vocab(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "graph-vocab.knobs")
}

// spec: gate-sdk/SPEC.md §check-tree-terms — the default roster's basename, which a kit's own
// starter roster under `templates/` also carries
pub const MSG_PATTERN_FILE: &str = "msg-patterns.list";

fn msg_pattern_files(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, MSG_PATTERN_FILE)
}

fn msg_pattern_files_local(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "msg-patterns.local.list")
}

fn deny_terms(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "deny-terms.local.list")
}

// spec: gate-sdk/SPEC.md §check-binary-strings — the default shapes list's basename, which the
// kit's own starter roster under `templates/` also carries
pub const STRINGS_SHAPES_FILE: &str = "strings-shapes.list";

fn strings_shapes(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, STRINGS_SHAPES_FILE)
}

fn script_rules(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "script-rules.list")
}

fn site_rules(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "site-rules.list")
}

fn migration_destructive(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, "migration-destructive.list")
}

// spec: gate-sdk/SPEC.md §check-portability-floor — the default roster's basename, which a kit's
// own starter roster under `templates/` also carries
pub const PORTABILITY_PATTERN_FILE: &str = "portability-patterns.list";

fn portability_patterns(resolve: Resolve) -> Result<Value, String> {
    in_gates_dir(resolve, PORTABILITY_PATTERN_FILE)
}

// spec: gate-sdk/SPEC.md §check-exec-bit — the three kit globs, then the gates directory's own two
fn exec_globs(resolve: Resolve) -> Result<Value, String> {
    let g = input_scalar(resolve, "GATE_SDK_GATES_DIR")?;
    Ok(Value::Scalar(format!(
        "*/checks/*.sh */kpis/*.sh */bin/*.sh {0}/check-*.sh {0}/kpi-*.sh",
        g
    )))
}

fn native_src(resolve: Resolve) -> Result<Value, String> {
    in_crate(resolve, "src")
}

fn native_targets_file(resolve: Resolve) -> Result<Value, String> {
    in_crate(resolve, "targets.list")
}

fn native_runners_file(resolve: Resolve) -> Result<Value, String> {
    in_crate(resolve, "runners.list")
}

fn cargo_target_dir(resolve: Resolve) -> Result<Value, String> {
    in_crate(resolve, "target")
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the host's executable suffix, the standard
// library's constant for the platform the binary was built for, which is the one it runs on
pub(crate) fn host_native_bin() -> String {
    format!("native/target/release/checkwright-gates{}", std::env::consts::EXE_SUFFIX)
}

fn native_bin(_resolve: Resolve) -> Result<Value, String> {
    Ok(Value::Scalar(host_native_bin()))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a count spelled in ASCII digits alone, so a
// sign or a blank refuses rather than parses
pub(crate) fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn count_of<T: std::str::FromStr>(s: &str) -> Option<T> {
    digits(s).then(|| s.parse().ok()).flatten()
}

pub(crate) fn count(s: &str) -> Option<usize> {
    count_of(s)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a positive count in the reader's own integer
// type, `None` for zero, a non-digit or a count past that type's range
pub(crate) fn positive_of<T: std::str::FromStr + PartialOrd + From<u8>>(s: &str) -> Option<T> {
    count_of(s).filter(|n| *n > T::from(0))
}

pub(crate) fn positive(s: &str) -> Option<usize> {
    positive_of(s)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a positive count as a predicate, unbounded by
// any integer type, for a validator that never reads the value
pub(crate) fn is_positive(s: &str) -> bool {
    digits(s) && s.bytes().any(|b| b != b'0')
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the three counting floors; the letters floor
// above the characters floor is refused naming both, since no fragment could count
fn floor_refusals(v: &Values) -> Vec<String> {
    let mut errs = Vec::new();
    for name in ["GATE_SDK_PIPEFAIL_WAIVER_MIN", "GATE_SDK_STALE_LITERAL_CHARS"] {
        if let Some(s) = scalar(v, name).filter(|s| positive(s).is_none()) {
            errs.push(format!("{} must be a positive integer (got '{}')", name, s));
        }
    }
    // spec: gate-sdk/SPEC.md §Layout and configuration — a bound in seconds is a count
    for name in [
        "GATE_SDK_RUN_ANNOTATIONS_TIMEOUT",
        "GATE_SDK_BREAK_TIMEOUT",
        "GATE_SDK_MEMBER_TIMEOUT",
        "GATE_SDK_TASK_LOOKUP_TIMEOUT",
    ] {
        if let Some(s) = scalar(v, name).filter(|s| positive(s).is_none()) {
            errs.push(format!("{} must be a positive integer (got '{}')", name, s));
        }
    }
    // spec: gate-sdk/SPEC.md §check-marked-block-fresh — this bound alone may be `off`
    let marked = "GATE_SDK_MARKED_BLOCK_TIMEOUT";
    if let Some(s) = scalar(v, marked).filter(|s| *s != "off" && positive(s).is_none()) {
        errs.push(format!("{} must be a positive integer or off (got '{}')", marked, s));
    }
    // spec: gate-sdk/SPEC.md §run-gates — empty is no bound, so only a set value is a count
    for knob in [crate::runner::STALL_KNOB, crate::runner::CAP_KNOB] {
        if let Some(s) = scalar(v, knob).filter(|s| !s.is_empty() && positive(s).is_none()) {
            errs.push(crate::runner::bound_refusal(knob, s));
        }
    }
    let letters = scalar(v, "GATE_SDK_STALE_LITERAL_LETTERS");
    if let Some(s) = letters.filter(|s| count(s).is_none()) {
        errs.push(format!("GATE_SDK_STALE_LITERAL_LETTERS must be a non-negative integer (got '{}')", s));
    }
    if let (Some(chars), Some(letters)) = (scalar(v, "GATE_SDK_STALE_LITERAL_CHARS").and_then(positive), letters.and_then(count)) {
        if letters > chars {
            errs.push(format!(
                "GATE_SDK_STALE_LITERAL_LETTERS ({}) is above GATE_SDK_STALE_LITERAL_CHARS ({}), so no fragment could count — \
                 the two floors move together: lower the letters floor with the characters floor",
                letters, chars
            ));
        }
    }
    errs
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a glob opening with `-` would reach git as an
// option, and `none` beside a glob would both read refs and turn their check off
fn refs_refusals(v: &Values) -> Vec<String> {
    let Some(s) = scalar(v, "GATE_SDK_MIGRATION_REFS") else {
        return Vec::new();
    };
    let words: Vec<&str> = s.split_whitespace().collect();
    let mut errs: Vec<String> = words
        .iter()
        .filter(|w| w.starts_with('-'))
        .map(|w| format!("GATE_SDK_MIGRATION_REFS: '{}' opens with '-', which git reads as an option — name a ref glob", w))
        .collect();
    if words.len() > 1 && words.contains(&"none") {
        errs.push(format!("GATE_SDK_MIGRATION_REFS: `none` turns the clash check off, so it stands alone (got '{}')", s));
    }
    errs
}

// spec: gate-sdk/SPEC.md §Layout and configuration — what an unrelated ref costs takes its two
// values only, so a misspelt `error` refuses rather than reads as `off`
fn unrelated_refs_refusal(v: &Values) -> Option<String> {
    scalar(v, "GATE_SDK_MIGRATION_UNRELATED_REFS")
        .filter(|s| !matches!(*s, "off" | "error"))
        .map(|s| format!("GATE_SDK_MIGRATION_UNRELATED_REFS must be off|error (got '{}')", s))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the clash policy takes its two values only, so a
// misspelt `first-by-author-time` refuses rather than reads as `both`
fn clash_policy_refusal(v: &Values) -> Option<String> {
    scalar(v, "GATE_SDK_MIGRATION_CLASH_POLICY")
        .filter(|s| !matches!(*s, "both" | "first-by-author-time"))
        .map(|s| format!("GATE_SDK_MIGRATION_CLASH_POLICY must be both|first-by-author-time (got '{}')", s))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — one path prune value, one trailing `/`
// dropped; a value that cannot name a directory by its path from the root refuses naming the knob,
// so a typo never prunes nothing in silence
pub(crate) fn prune_path(knob: &str, word: &str) -> Result<String, String> {
    let v = word.strip_suffix('/').unwrap_or(word);
    let why = if crate::walk::path_root(v).is_some() {
        "a root"
    } else if v.contains(['*', '?', '[']) {
        "a glob character"
    } else if v.split(['/', '\\']).any(|c| c.is_empty() || c == "." || c == "..") {
        "an empty, '.' or '..' component"
    } else {
        return Ok(v.to_string());
    };
    Err(format!(
        "{} value '{}' holds {}; name each directory by its path from the repository root, such as vendor/gate-sdk",
        knob, word, why
    ))
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a name knob matches basenames, so a value
// holding `/` refuses, naming both remedies
fn prune_name_refusals(v: &Values) -> Vec<String> {
    let mut errs = Vec::new();
    for knob in [crate::walk::PRUNE_DIRS_KNOB, crate::walk::PRUNE_EXTRA_DIRS_KNOB, "GATE_SDK_EXEC_PRUNE"] {
        for w in scalar(v, knob).unwrap_or("").split_whitespace().filter(|w| w.contains('/')) {
            errs.push(format!(
                "{} value '{}' contains '/', but this knob names directories by basename — name the basename \
                 without the slash, or the directory by its path from the repository root in {}",
                knob,
                w,
                crate::walk::PRUNE_PATHS_KNOB
            ));
        }
    }
    for knob in [crate::walk::PRUNE_PATHS_KNOB, "GATE_SDK_TREE_TERMS_PRUNE_PATHS"] {
        errs.extend(scalar(v, knob).unwrap_or("").split_whitespace().filter_map(|w| prune_path(knob, w).err()));
    }
    errs
}

// spec: installer/SPEC.md §The update notice — the interval takes its three values only, so a
// misspelt `off` refuses rather than reads as the default
fn validate(v: &Values) -> Vec<String> {
    let mut errs = match scalar(v, "GATE_SDK_UPDATE_CHECK").filter(|s| !matches!(*s, "off" | "daily" | "weekly")) {
        Some(s) => vec![format!("GATE_SDK_UPDATE_CHECK must be off|daily|weekly (got '{}')", s)],
        None => Vec::new(),
    };
    if let Some(s) = scalar(v, "GATE_SDK_UPDATE_SCOPE").filter(|s| !matches!(*s, "shared-host" | "any-host")) {
        errs.push(format!("GATE_SDK_UPDATE_SCOPE must be shared-host|any-host (got '{}')", s));
    }
    // spec: gate-sdk/SPEC.md §The gate-authoring surface — the one host set every host knob accepts
    errs.extend(scalar(v, crate::substrate::KNOB).and_then(|s| crate::substrate::host_refusal(crate::substrate::KNOB, s)));
    // spec: gate-sdk/SPEC.md §Layout and configuration — an unknown placeholder is a dead address
    errs.extend(scalar(v, "GATE_SDK_SPEC_BASE_URL").and_then(crate::spec::spec_url_refusal));
    // spec: gate-sdk/SPEC.md §check-pipefail-readers — a switch, so a misspelt value refuses rather
    // than reads as off
    if let Some(s) = scalar(v, "GATE_SDK_PIPEFAIL_ALL").filter(|s| !matches!(*s, "0" | "1")) {
        errs.push(format!("GATE_SDK_PIPEFAIL_ALL must be 0|1 (got '{}')", s));
    }
    // spec: gate-sdk/SPEC.md §check-leftover-files — a class word outside the three refuses, so a
    // misspelt one never reads as a narrower selection
    if let Some(s) = scalar(v, "GATE_SDK_LEFTOVER_CLASSES") {
        let words: Vec<String> = s.split_whitespace().map(String::from).collect();
        errs.extend(crate::gates::leftover_files::class_refusal(&words));
    }
    // spec: gate-sdk/SPEC.md §check-config-surface — the refusals are the member's, so the validator
    // and the member share one reading of the declaration
    {
        use crate::gates::config_surface as cs;
        errs.extend(cs::refusals(
            keyed(v, cs::DECLARED).unwrap_or(&[]),
            keyed(v, cs::RETIRING).unwrap_or(&[]),
            indexed(v, cs::BASELINE).unwrap_or(&[]),
        ));
        errs.extend(scalar(v, cs::HOLD).and_then(cs::hold_refusal));
    }
    // spec: gate-sdk/SPEC.md §check-append-only-rows — the grammar refusal is the member's, shared
    errs.extend(crate::gates::append_only_rows::refusals(keyed(v, crate::gates::append_only_rows::FILES).unwrap_or(&[])));
    errs.extend(scalar(v, crate::gates::append_only_rows::MODE).and_then(crate::gates::append_only_rows::mode_refusal));
    errs.extend(floor_refusals(v));
    errs.extend(prune_name_refusals(v));
    errs.extend(refs_refusals(v));
    errs.extend(unrelated_refs_refusal(v));
    errs.extend(clash_policy_refusal(v));
    // spec: installer/SPEC.md §The upgrade contract — the refusals are the roster module's, so the
    // validator and every reader share one reading of an element
    errs.extend(crate::release_sections::refusals(
        indexed(v, crate::release_sections::SECTIONS_KNOB).unwrap_or(&[]),
        indexed(v, crate::release_sections::ALIASES_KNOB).unwrap_or(&[]),
    ));
    errs
}

const GATES: &[&str] = &["GATE_SDK_GATES_DIR"];
const CRATE: &[&str] = &["GATE_SDK_NATIVE_CRATE"];

pub const KIT: Kit = Kit {
    root: "gate-sdk",
    rows: &[
        Row::scalar("GATE_SDK_WORKFLOW_DIR", ".workflow").at_root().silent(WRITTEN),
        Row::scalar("GATE_SDK_TMP_DIR", ".tmp").at_root().silent(WRITTEN),
        Row::derived("GATE_SDK_HOOK_OBSERVE_LOG", Shape::Scalar, hook_observe_log, &["GATE_SDK_TMP_DIR"]).at_root().silent(WRITTEN),
        Row::derived("GATE_SDK_IMPACT_DIR", Shape::Scalar, in_tmp_dir, &["GATE_SDK_TMP_DIR"]).at_root().silent(WRITTEN),
        Row::derived("GATE_SDK_RUN_SCRATCH_DIR", Shape::Scalar, in_tmp_dir, &["GATE_SDK_TMP_DIR"]).at_root().empty_takes_default()
            .silent(WRITTEN),
        Row::scalar("GATE_SDK_HOOK_PAGES_DIR", "").words().reader_refuses(),
        Row::scalar("GATE_SDK_QUEUE_FILE", "TASK-QUEUE.md").at_root().input(),
        Row::indexed("GATE_SDK_TASK_LOOKUP_CMD", &[]).command(),
        Row::scalar("GATE_SDK_TASK_LOOKUP_TIMEOUT", "10").empty_takes_default(),
        Row::scalar("GATE_SDK_AGENT_FILE", "CLAUDE.md").silent(COMPARED),
        Row::indexed("GATE_SDK_CLAUSE_TARGETS", &[]).reader_refuses(),
        Row::scalar("GATE_SDK_PRACTICES_FILE", "").reader_refuses(),
        Row::scalar("GATE_SDK_REGISTRY_DOC", "README.md").reader_refuses(),
        Row::scalar("GATE_SDK_RUNNER_DOC", "README.md").reader_refuses(),
        Row::scalar("GATE_SDK_ENFORCE_SCAN_DIR", ".").reader_refuses(),
        Row::scalar("GATE_SDK_ENFORCEMENT_FILE", "docs/enforcement.md").empty_takes_default().reader_refuses(),
        Row::indexed("GATE_SDK_ENFORCEMENT_FRONT_MATTER", &[]),
        Row::scalar("GATE_SDK_GIT_EMAIL_FILE", "").input(),
        Row::scalar("GATE_SDK_GIT_REMOTES_FILE", "").input(),
        Row::scalar("GATE_SDK_GIT_IDENTS_FILE", "").input(),
        Row::scalar("GATE_SDK_GH_HOSTS_FILE", "").input(),
        Row::scalar("GATE_SDK_GH_HOST", "github.com").empty_takes_default(),
        Row::scalar("GATE_SDK_UPGRADE_REPO", ""),
        Row::scalar("GATE_SDK_UPGRADE_FROM", ""),
        Row::scalar("GATE_SDK_UPGRADE_TO", "HEAD").empty_takes_default(),
        // spec: gate-sdk/SPEC.md §with-foreign-shells — digest-pinned, so a moved release or tag never
        // changes what a run provisions; empty provisions nothing from that source
        Row::scalar(
            "GATE_SDK_FOREIGN_PWSH_ARCHIVE",
            "https://github.com/PowerShell/PowerShell/releases/download/v7.6.10/powershell-7.6.10-linux-x64.tar.gz@sha256:e261cabc91c78a9afe8d1e5f24731ab0d38204735ab2ec94b0af55102652e10d",
        ).silent(NO_PATH),
        Row::scalar(
            "GATE_SDK_FOREIGN_ANALYZER_ARCHIVE",
            "https://github.com/PowerShell/PSScriptAnalyzer/releases/download/1.25.0/PSScriptAnalyzer.1.25.0.nupkg@sha256:14e634c828eb98efb9f40b2918ba90f139ed5eccdf663a2a747736d996995d60",
        ).silent(NO_PATH),
        Row::scalar(
            "GATE_SDK_FOREIGN_DASH_IMAGE",
            "debian:stable-slim@sha256:5bc3287b25407c965a30f38e32603dc253a3869e1b12a21ac09bfc27fd8b13ce",
        ).silent(NO_PATH),
        Row::scalar("GATE_SDK_GRAPH_MAX_EDGES", "100000").empty_takes_default(),
        Row::scalar("GATE_SDK_NATIVE_CRATE", "native").empty_takes_default().silent(ABSENCE_MEANT),
        Row::scalar("GATE_SDK_NATIVE_PUBLISH_WORKFLOW", ".github/workflows/publish.yml").empty_takes_default().words()
            .silent(ABSENCE_MEANT),
        Row::derived("GATE_SDK_ROOT_ALLOWLIST", Shape::Scalar, root_allowlist, GATES).at_root().input(),
        Row::derived("GATE_SDK_CORE_FILES_FILE", Shape::Scalar, core_files_file, GATES).at_root().input(),
        Row::derived("GATE_SDK_IDENTITY_FILE", Shape::Scalar, identity_file, GATES).at_root().empty_takes_default().input(),
        Row::derived("GATE_SDK_TESTS_DIR", Shape::Scalar, tests_dir, GATES).at_root().empty_takes_default().input(),
        Row::derived("GATE_SDK_GRAPH_ARTIFACT", Shape::Scalar, graph_artifact, GATES).at_root().empty_takes_default().reader_refuses(),
        Row::derived("GATE_SDK_GRAPH_THEME_DIR", Shape::Scalar, graph_theme_dir, GATES).at_root().empty_takes_default().input(),
        Row::derived("GATE_SDK_GRAPH_VOCAB", Shape::Scalar, graph_vocab, GATES).at_root().empty_takes_default().input(),
        Row::derived("GATE_SDK_NATIVE_SRC", Shape::Scalar, native_src, CRATE).empty_takes_default().silent(ABSENCE_MEANT),
        Row::derived("GATE_SDK_NATIVE_TARGETS_FILE", Shape::Scalar, native_targets_file, CRATE).empty_takes_default().input(),
        Row::derived("GATE_SDK_NATIVE_RUNNERS_FILE", Shape::Scalar, native_runners_file, CRATE).empty_takes_default().reader_refuses(),
        Row::derived("GATE_SDK_CARGO_TARGET_DIR", Shape::Scalar, cargo_target_dir, CRATE).empty_takes_default().silent(WRITTEN),
        Row::indexed("GATE_SDK_CRATE_TARGET_LINT_CMD", &[]).command(),
        Row::indexed("GATE_SDK_BREAK_CMD", &[]).command(),
        Row::scalar("GATE_SDK_BREAK_TIMEOUT", "600").empty_takes_default(),
        Row::indexed("GATE_SDK_MEMBER_BUILD_CMD", &[]).command(),
        Row::indexed("GATE_SDK_MEMBER_CMD", &[]).command(),
        Row::indexed("GATE_SDK_MEMBER_GLOB", &[]).corpus(),
        Row::scalar("GATE_SDK_MEMBER_TIMEOUT", "600").empty_takes_default(),
        Row::indexed("GATE_SDK_MARKED_BLOCKS", &[]).packed(&MARKED_BLOCKS_PACKING).in_field("page").reader_refuses(),
        Row::scalar("GATE_SDK_MARKED_BLOCK_TIMEOUT", "600").empty_takes_default(),
        Row::keyed(crate::gates::append_only_rows::FILES, &[]).silent("its keys are globs, and its gate refuses one that matches nothing"),
        Row::scalar("GATE_SDK_APPEND_ONLY_BASE", "origin/HEAD").silent(NO_PATH),
        Row::scalar(crate::gates::append_only_rows::MODE, "merge-base").empty_takes_default(),
        Row::scalar(crate::gates::action_step_order::ACTION_KNOB, "").silent(COMPARED),
        Row::indexed(crate::gates::action_step_order::PROGRAMS_KNOB, &[]),
        Row::derived("GATE_SDK_NATIVE_BIN", Shape::Scalar, native_bin, &[]).empty_takes_default().silent(WRITTEN),
        Row::indexed(
            "GATE_SDK_PROGRAM_FLOOR",
            &[
                "awk", "basename", "bash", "cat", "cd", "chmod", "cmp", "comm", "cp", "cut", "date", "diff",
                "dirname", "env", "find", "git", "grep", "head", "ln", "ls", "mkdir", "mktemp", "mv",
                "printf", "ps", "pwd", "realpath", "rm", "sed", "sh", "sort", "tail", "tee", "touch", "tr",
                "uniq", "wc", "xargs",
            ],
        ),
        Row::scalar("GATE_SDK_PRUNE_DIRS", "target .git node_modules .tmp gate-tests worktrees").empty_takes_default().words()
            .silent(EXCLUSION),
        Row::scalar("GATE_SDK_PRUNE_EXTRA_DIRS", "").empty_takes_default().words().silent(EXCLUSION),
        Row::scalar(crate::walk::PRUNE_PATHS_KNOB, "").empty_takes_default().words().exempts(),
        Row::scalar("GATE_SDK_TREE_TERMS_PRUNE_PATHS", "").empty_takes_default().words().exempts(),
        Row::scalar("GATE_SDK_TREE_TERMS_PATTERN_FILES", "").empty_takes_default().words().reader_refuses(),
        Row::scalar("GATE_SDK_LEXICONS", "").empty_takes_default().words().input(),
        Row::scalar("GATE_SDK_TOOL_LEXICONS", "").empty_takes_default().words().reader_refuses(),
        Row::scalar("GATE_SDK_LEXICON_EXEMPT", "").empty_takes_default().words().exempts(),
        Row::scalar(crate::lexicon::ACCEPTED_KNOB, "").empty_takes_default().words(),
        Row::scalar("GATE_SDK_COMMIT_MSG_RETIRED", "off").empty_takes_default(),
        Row::derived("GATE_SDK_EXEC_GLOBS", Shape::Scalar, exec_globs, GATES).empty_takes_default().words().corpus(),
        Row::scalar("GATE_SDK_EXEC_PRUNE", "gate-tests fixtures templates smoke").empty_takes_default().words().silent(EXCLUSION),
        Row::scalar("GATE_SDK_LEFTOVER_ROOTS", "").empty_takes_default().words().reader_refuses(),
        Row::scalar("GATE_SDK_LEFTOVER_CLASSES", "patch merge editor").words(),
        Row::scalar("GATE_SDK_LEFTOVER_GLOBS", "").empty_takes_default().words().silent(COMPARED),
        Row::scalar("GATE_SDK_LEFTOVER_ALLOW", "").empty_takes_default().words().exempts(),
        Row::keyed(crate::gates::config_surface::DECLARED, &[]).packed(&CONFIG_DECLARED_PACKING).in_field("path").reader_refuses(),
        Row::keyed(crate::gates::config_surface::RETIRING, &[]).packed(&CONFIG_RETIRING_PACKING).in_field("path").reader_refuses(),
        Row::indexed(crate::gates::config_surface::BASELINE, &[]).packed(&CONFIG_BASELINE_PACKING)
            .silent("its path is a retiring path, which that knob's reader judges"),
        Row::indexed(crate::gates::config_surface::SWEEP, &[]).corpus(),
        Row::scalar(crate::gates::config_surface::HOLD, "off").empty_takes_default(),
        Row::scalar(super::EXEMPTION_WIDTH, "off").empty_takes_default(),
        Row::scalar("GATE_SDK_LINT_EXTRA_DIRS", "").empty_takes_default().words().input().expands_globs(),
        Row::scalar("GATE_SDK_POWERSHELL", ""),
        Row::scalar("GATE_SDK_HOOKS_FOREIGN_PATH", "chain").empty_takes_default().silent(NO_PATH),
        Row::scalar("GATE_SDK_HOOKS_NO_INSTALL", "pass").empty_takes_default(),
        Row::scalar("GATE_SDK_MEMBER_GIT_ENV", "inherit").empty_takes_default(),
        Row::scalar("GATE_SDK_MEMBER_TMP_ENV", "").empty_takes_default().words(),
        Row::scalar("GATE_SDK_REQUIRE_APPLICABLE", "off").empty_takes_default(),
        Row::scalar("GATE_SDK_STALL_MINUTES", ""),
        Row::scalar("GATE_SDK_CAP_MINUTES", ""),
        Row::scalar("GATE_SDK_GH", "gh").empty_takes_default(),
        Row::scalar("GATE_SDK_RUN_ANNOTATIONS_TIMEOUT", "60").empty_takes_default(),
        Row::scalar("GATE_SDK_PSSCRIPTANALYZER_EXCLUDE", "").words(),
        Row::scalar("GATE_SDK_GRAPH_EXTERNAL_REFS", "").empty_takes_default().words(),
        Row::derived("GATE_SDK_MSG_PATTERN_FILES", Shape::Scalar, msg_pattern_files, GATES).at_root().empty_takes_default().words()
            .reader_refuses(),
        Row::derived("GATE_SDK_MSG_PATTERN_FILES_LOCAL", Shape::Scalar, msg_pattern_files_local, GATES).at_root()
            .empty_takes_default().words().input(),
        Row::scalar("GATE_SDK_COMMIT_MSG_RECORDS", "").reader_refuses(),
        Row::derived("GATE_SDK_DENY_TERMS", Shape::Scalar, deny_terms, GATES).at_root().empty_takes_default().words().input(),
        Row::scalar("GATE_SDK_STRINGS_FILES", "").empty_takes_default().words().reader_refuses(),
        Row::derived("GATE_SDK_STRINGS_SHAPES", Shape::Scalar, strings_shapes, GATES).at_root().empty_takes_default().words().input(),
        Row::scalar("GATE_SDK_STRINGS_FLOOR", "derived").empty_takes_default(),
        Row::scalar("GATE_SDK_STRINGS_TOOLCHAIN", "read").empty_takes_default(),
        Row::scalar("GATE_SDK_STRINGS_TERM_MIN", "off").empty_takes_default(),
        Row::scalar("GATE_SDK_PIPEFAIL_PATHS", "").empty_takes_default().words().corpus(),
        Row::scalar("GATE_SDK_PIPEFAIL_LIBRARIES", "*lib.sh *-lib*").words().silent(COMPARED),
        Row::scalar("GATE_SDK_PIPEFAIL_ALL", "0").empty_takes_default(),
        Row::scalar("GATE_SDK_PIPEFAIL_BASELINE", "").empty_takes_default().reader_refuses(),
        Row::scalar("GATE_SDK_PIPEFAIL_WAIVER_MIN", "1").empty_takes_default(),
        Row::scalar("GATE_SDK_SCRIPT_FILES", "").empty_takes_default().words().corpus(),
        Row::derived("GATE_SDK_SCRIPT_RULES", Shape::Scalar, script_rules, GATES).at_root().empty_takes_default().reader_refuses(),
        Row::derived("GATE_SDK_SITE_RULES", Shape::Scalar, site_rules, GATES).at_root().empty_takes_default().input(),
        Row::scalar("GATE_SDK_BASE_REF", "main").empty_takes_default(),
        Row::scalar("GATE_SDK_MIGRATION_DIR", "").input(),
        Row::derived("GATE_SDK_MIGRATION_DESTRUCTIVE", Shape::Scalar, migration_destructive, GATES).at_root().empty_takes_default().input(),
        Row::scalar("GATE_SDK_MIGRATION_REFS", "refs/heads/**").empty_takes_default().words().silent(NO_PATH),
        Row::scalar("GATE_SDK_MIGRATION_UNRELATED_REFS", "off").empty_takes_default(),
        Row::scalar("GATE_SDK_MIGRATION_CLASH_POLICY", "both").empty_takes_default(),
        Row::scalar("GATE_SDK_EXEC_WRITE_PATHS", "").empty_takes_default().words().corpus(),
        Row::scalar("GATE_SDK_EXEC_WRITE_HELPERS", "").empty_takes_default().words().reader_refuses(),
        Row::scalar("GATE_SDK_RUST_ORPHAN_PATHS", "").empty_takes_default().words().corpus(),
        Row::scalar("GATE_SDK_TEST_GLOBS", "tests/ fixtures/ tests.rs *_tests.rs tests_*.rs test_* *_test.*").words().silent(COMPARED),
        Row::scalar("GATE_SDK_STALE_LITERAL_CHARS", "8").empty_takes_default(),
        Row::scalar("GATE_SDK_STALE_LITERAL_LETTERS", "4").empty_takes_default(),
        Row::derived("GATE_SDK_PORTABILITY_PATTERNS", Shape::Scalar, portability_patterns, GATES).at_root().empty_takes_default().words()
            .input(),
        Row::scalar("GATE_SDK_PORTABILITY_PATHS", "").empty_takes_default().words().corpus(),
        Row::scalar("GATE_SDK_HARNESS_LITERALS", "").empty_takes_default().words(),
        Row::scalar("GATE_SDK_HARNESS_LITERAL_PATHS", "").empty_takes_default().words().corpus(),
        Row::scalar("GATE_SDK_PROJECTION_ROSTER", "").empty_takes_default().reader_refuses(),
        Row::scalar("GATE_SDK_PROJECTION_ROSTER_SECTION", "").empty_takes_default(),
        Row::keyed("GATE_SDK_GATE_BUDGET", &[]),
        Row::scalar("GATE_SDK_KIT_DIRS", "").at_root().empty_takes_default().words().reader_refuses(),
        Row::scalar("GATE_SDK_PAYLOAD_WITHHOLD", "SPEC.md SPEC-*.md smoke").words().silent(EXCLUSION),
        Row::scalar("GATE_SDK_PAYLOAD_LICENSE", "LICENSE").reader_refuses(),
        Row::keyed("GATE_SDK_PAYLOAD_RECIPES", &[]).reader_refuses(),
        Row::scalar("GATE_SDK_PAYLOAD_NOTES", "").reader_refuses(),
        Row::scalar("GATE_SDK_SPEC_BASE_URL", "").empty_takes_default(),
        Row::scalar("GATE_SDK_COMMIT_TYPES", "feat fix refactor perf docs test build ci chore style")
            .empty_takes_default().words(),
        Row::scalar("GATE_SDK_COMMIT_SUBJECT_WIDTH", ""),
        Row::scalar("GATE_SDK_COMMIT_BODY_WIDTH", ""),
        Row::scalar("GATE_SDK_COMMIT_WIDTH_SPACELESS", "skip").empty_takes_default(),
        Row::scalar("GATE_SDK_COMMIT_SUBJECT_GRAMMAR", "conventional").empty_takes_default(),
        Row::scalar("GATE_SDK_COMMIT_TRAILERS", "any").empty_takes_default(),
        Row::scalar("GATE_SDK_COMMIT_TRAILER_KEYS", "").words(),
        Row::scalar("GATE_SDK_IMAGE_PINNING", "off").empty_takes_default(),
        Row::scalar("GATE_SDK_DOCKERFILES", "").words().reader_refuses(),
        Row::scalar("GATE_SDK_IMAGE_REFS", "").words().silent("its elements are <file>:<key> pairs, whose reader refuses an absent file"),
        Row::indexed("GATE_SDK_JOB_REF_PATTERNS", &[]),
        Row::scalar("GATE_SDK_ASSERTION_STRENGTH_WINDOW", "8"),
        Row::scalar("GATE_SDK_UPDATE_CHECK", "weekly").empty_takes_default(),
        Row::scalar("GATE_SDK_UPDATE_UPSTREAM", ""),
        Row::scalar("GATE_SDK_UPDATE_SCOPE", "shared-host").empty_takes_default(),
        Row::scalar("GATE_SDK_UPDATE_TIMEOUT", "5").empty_takes_default(),
        Row::indexed(
            "GATE_SDK_RELEASE_SECTIONS",
            &[
                "brief: In brief",
                "gates: New and tightened gates",
                "knobs: Knob changes",
                "authoring: Gate-authoring changes",
                "platforms: Platforms",
                "behavior: Behavior changes",
            ],
        ),
        Row::indexed("GATE_SDK_RELEASE_SECTION_ALIASES", &["gates: Tightened gates", "knobs: Renamed knobs"]),
        Row::scalar("GATE_SDK_RELEASE_POSTS_DIR", "").words().reader_refuses(),
        Row::indexed("GATE_SDK_INSTALL_DOCS", &[]).reader_refuses(),
        Row::scalar("GATE_SDK_RELEASES_PAGE", "").reader_refuses(),
    ],
    validate: Some(("gate-sdk config", validate)),
    open_family: false,
    families: &[],
    retired: &[
        ("GATE_SDK_GRAPH_THEME", "GATE_SDK_GRAPH_THEME_DIR"),
        ("GATE_SDK_FOREIGN_PWSH_IMAGE", "GATE_SDK_FOREIGN_PWSH_ARCHIVE"),
    ],
    removed: &[],
    env_only: &[
        "GATE_SDK_GATES_DIR",
        "GATE_SDK_ROOT",
        "GATE_SDK_JOBS",
        "GATE_SDK_VERBOSE",
        "GATE_SDK_SARIF_FILE",
        "GATE_SDK_SARIF_RESULTS",
        "GATE_SDK_VERDICT_STORE",
        "GATE_SDK_KNOB_OVERLAYS",
        "GATE_SDK_PROJECT",
    ],
};

#[cfg(test)]
mod tests {
    use super::super::{reset, resolve, Value};
    use crate::knobenv;
    use std::path::Path;

    // spec: gate-sdk/SPEC.md §Layout and configuration — a positive count is ASCII digits alone, in
    // the reader's own range: no sign, blank, zero or overflow reads as one, whatever the type
    #[test]
    fn a_positive_count_is_digits_alone_in_the_readers_range() {
        use super::{count, positive, positive_of};
        assert_eq!(positive_of::<u64>("18446744073709551615"), Some(u64::MAX));
        assert_eq!(positive_of::<u64>("18446744073709551616"), None);
        assert_eq!(positive_of::<u8>("255"), Some(255));
        assert_eq!(positive_of::<u8>("256"), None);
        for bad in ["", "0", "00", "+1", "-1", " 1", "1.5", "1e3"] {
            assert_eq!(positive_of::<u64>(bad), None, "{:?}", bad);
            assert_eq!(positive(bad), None, "{:?}", bad);
        }
        assert_eq!(count("0"), Some(0));
        assert_eq!(positive("12"), Some(12));
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — one pre-binary accessor's answer, read out of a bash that
    // sources the library under this process's environment
    fn accessor(call: &str) -> String {
        let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/lib/gate.sh");
        let script = format!("source \"$1\" && {}", call);
        let lib = lib.to_string_lossy();
        let out = crate::proc::run(&crate::programs::BASH, &["-c", &script, "bash", &lib])
            .expect("cannot run the shell library");
        let stdout = out
            .stdout()
            .unwrap_or_else(|| panic!("{} failed: {}", call, out.failure_report().unwrap_or_default()));
        String::from_utf8_lossy(stdout).trim_end_matches('\n').to_string()
    }

    // spec: gate-sdk/SPEC.md §Output contract — the shell twin splits a local pattern path as the
    // native optional-file reader does: nothing at it skipped, any other failed lookup input at 3
    #[cfg(unix)]
    #[test]
    fn the_shell_local_pattern_split_answers_what_the_optional_reader_does() {
        use crate::exit::{read_optional, sealed::Sealed};
        let env = knobenv::lock();
        let s = Sealed::new("pattern-split");
        let dir = crate::scratch::temp(format!("checkwright-pattern-split.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        std::fs::write(dir.join("plain"), "x\n").expect("scratch file");
        std::os::unix::fs::symlink("nowhere", dir.join("dangling")).expect("link");
        std::os::unix::fs::symlink("loop-b", dir.join("loop-a")).expect("link");
        std::os::unix::fs::symlink("loop-a", dir.join("loop-b")).expect("link");
        let at = |rel: &str| crate::walk::child(&dir, rel).display().to_string();
        let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/lib/gate.sh");
        let lib = lib.to_string_lossy();
        env.set("GATE_SDK_MSG_PATTERN_FILES", &at("plain"));
        let cases: Vec<String> = [at("gone"), at("gone/deeper"), at("plain/under"), at("plain"), at(""), at("loop-a/x"), at("dangling"), at("dangling/x")]
            .into_iter()
            .chain(s.behind())
            .collect();
        for path in &cases {
            env.set("GATE_SDK_MSG_PATTERN_FILES_LOCAL", path);
            let out = crate::proc::run(&crate::programs::BASH, &["-c", "source \"$1\" && gate_msg_pattern_files", "bash", &lib])
                .expect("cannot run the shell library");
            let listed = String::from_utf8_lossy(out.stdout().unwrap_or_default()).lines().any(|l| l == path);
            match read_optional(path, "local pattern file") {
                Ok(None) => assert!(out.code() == Some(0) && !listed, "{} skipped natively, shell exit {:?}", path, out.code()),
                Ok(Some(_)) => assert!(out.code() == Some(0) && listed, "{} read natively, shell exit {:?}", path, out.code()),
                Err(f) => assert_eq!(out.code(), Some(f.status()), "{}: native {}", path, f),
            }
        }
        env.remove("GATE_SDK_MSG_PATTERN_FILES");
        env.remove("GATE_SDK_MSG_PATTERN_FILES_LOCAL");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §Output contract — the shell twin splits a required pattern path as the
    // required lookup does: absent, a directory included, at 2, a path left unreached at 3
    #[cfg(unix)]
    #[test]
    fn the_shell_required_pattern_split_answers_what_the_required_lookup_does() {
        use crate::exit::{lookup, sealed::Sealed, Lookup};
        let env = knobenv::lock();
        let s = Sealed::new("required-split");
        let dir = crate::scratch::temp(format!("checkwright-required-split.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("subdir")).expect("scratch");
        std::fs::write(dir.join("plain"), "x\n").expect("scratch file");
        std::os::unix::fs::symlink("nowhere", dir.join("dangling")).expect("link");
        std::os::unix::fs::symlink("loop-b", dir.join("loop-a")).expect("link");
        std::os::unix::fs::symlink("loop-a", dir.join("loop-b")).expect("link");
        let at = |rel: &str| crate::walk::child(&dir, rel).display().to_string();
        let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/lib/gate.sh");
        let lib = lib.to_string_lossy();
        env.set("GATE_SDK_MSG_PATTERN_FILES_LOCAL", &at("plain"));
        let cases: Vec<String> = [at("gone"), at("gone/deeper"), at("plain/under"), at("plain"), at("subdir"), at("loop-a/x"), at("dangling"), at("dangling/x")]
            .into_iter()
            .chain(s.behind())
            .collect();
        for path in &cases {
            env.set("GATE_SDK_MSG_PATTERN_FILES", path);
            let want = match lookup(Path::new(path)) {
                Lookup::Absent => 2,
                Lookup::Unreached(_) => 3,
                Lookup::File => 0,
            };
            for flags in ["-c", "-ec"] {
                let out = crate::proc::run(&crate::programs::BASH, &[flags, "source \"$1\"; gate_msg_pattern_files", "bash", &lib])
                    .expect("cannot run the shell library");
                assert_eq!(out.code(), Some(want), "{} under bash {}", path, flags);
            }
        }
        env.set("GATE_SDK_MSG_PATTERN_FILES", &at("plain"));
        let errexit = [(Some(at("gone")), 0), (s.behind(), 3), (Some(at("loop-a/x")), 3)];
        for (path, want) in errexit.into_iter().filter_map(|(p, w)| Some((p?, w))) {
            env.set("GATE_SDK_MSG_PATTERN_FILES_LOCAL", &path);
            let out = crate::proc::run(&crate::programs::BASH, &["-ec", "source \"$1\"; gate_msg_pattern_files", "bash", &lib])
                .expect("cannot run the shell library");
            assert_eq!(out.code(), Some(want), "{} under errexit", path);
        }
        env.remove("GATE_SDK_MSG_PATTERN_FILES");
        env.remove("GATE_SDK_MSG_PATTERN_FILES_LOCAL");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn resolved(name: &str) -> String {
        match resolve(name).unwrap_or_else(|e| panic!("{}: {}", name, e)).0 {
            Value::Scalar(s) => s,
            v => v.wire(),
        }
    }

    // spec: installer/SPEC.md §The update notice — a misspelt interval refuses rather than defaults
    #[test]
    fn the_update_interval_takes_its_three_values_only() {
        let env = knobenv::lock();
        for (value, ok) in [("off", true), ("daily", true), ("weekly", true), ("of", false)] {
            env.set("GATE_SDK_UPDATE_CHECK", value);
            reset(&env);
            assert_eq!(resolve("GATE_SDK_UPDATE_CHECK").is_ok(), ok, "{}", value);
        }
        env.remove("GATE_SDK_UPDATE_CHECK");
        reset(&env);
    }

    // spec: installer/SPEC.md §The update notice — a misspelt scope refuses rather than widens
    #[test]
    fn the_update_scope_takes_its_two_values_only() {
        let env = knobenv::lock();
        for (value, ok) in [("shared-host", true), ("any-host", true), ("", true), ("any", false)] {
            env.set("GATE_SDK_UPDATE_SCOPE", value);
            reset(&env);
            assert_eq!(resolve("GATE_SDK_UPDATE_SCOPE").is_ok(), ok, "{}", value);
        }
        env.remove("GATE_SDK_UPDATE_SCOPE");
        reset(&env);
        assert_eq!(resolved("GATE_SDK_UPDATE_SCOPE"), "shared-host");
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — each floor takes a count of its own shape,
    // and the letters floor never sits above the characters floor
    #[test]
    fn the_counting_floors_refuse_a_malformed_value() {
        let env = knobenv::lock();
        let cases: &[(&[(&str, &str)], bool)] = &[
            (&[("GATE_SDK_PIPEFAIL_WAIVER_MIN", "10")], true),
            (&[("GATE_SDK_PIPEFAIL_WAIVER_MIN", "0")], false),
            (&[("GATE_SDK_PIPEFAIL_WAIVER_MIN", "+3")], false),
            (&[("GATE_SDK_STALE_LITERAL_CHARS", "x")], false),
            (&[("GATE_SDK_STALE_LITERAL_CHARS", "3")], false),
            (&[("GATE_SDK_STALE_LITERAL_CHARS", "3"), ("GATE_SDK_STALE_LITERAL_LETTERS", "2")], true),
            (&[("GATE_SDK_STALE_LITERAL_LETTERS", "0")], true),
            (&[("GATE_SDK_STALE_LITERAL_LETTERS", "-1")], false),
            (&[("GATE_SDK_STALL_MINUTES", "")], true),
            (&[("GATE_SDK_STALL_MINUTES", "5")], true),
            (&[("GATE_SDK_STALL_MINUTES", "0")], false),
            (&[("GATE_SDK_STALL_MINUTES", "1.5")], false),
            (&[("GATE_SDK_CAP_MINUTES", "")], true),
            (&[("GATE_SDK_CAP_MINUTES", "30")], true),
            (&[("GATE_SDK_CAP_MINUTES", "0")], false),
            (&[("GATE_SDK_CAP_MINUTES", "1.5")], false),
            (&[("GATE_SDK_STALL_MINUTES", "5"), ("GATE_SDK_CAP_MINUTES", "30")], true),
            (&[("GATE_SDK_RUN_ANNOTATIONS_TIMEOUT", "1")], true),
            (&[("GATE_SDK_RUN_ANNOTATIONS_TIMEOUT", "0")], false),
            (&[("GATE_SDK_BREAK_TIMEOUT", "600")], true),
            (&[("GATE_SDK_BREAK_TIMEOUT", "0")], false),
            (&[("GATE_SDK_MEMBER_TIMEOUT", "600")], true),
            (&[("GATE_SDK_MEMBER_TIMEOUT", "0")], false),
            (&[("GATE_SDK_TASK_LOOKUP_TIMEOUT", "1")], true),
            (&[("GATE_SDK_TASK_LOOKUP_TIMEOUT", "0")], false),
            (&[("GATE_SDK_TASK_LOOKUP_TIMEOUT", "1.5")], false),
            (&[("GATE_SDK_MARKED_BLOCK_TIMEOUT", "")], true),
            (&[("GATE_SDK_MARKED_BLOCK_TIMEOUT", "1")], true),
            (&[("GATE_SDK_MARKED_BLOCK_TIMEOUT", "off")], true),
            (&[("GATE_SDK_MARKED_BLOCK_TIMEOUT", "0")], false),
            (&[("GATE_SDK_MARKED_BLOCK_TIMEOUT", "none")], false),
        ];
        let names = [
            "GATE_SDK_PIPEFAIL_WAIVER_MIN",
            "GATE_SDK_STALE_LITERAL_CHARS",
            "GATE_SDK_STALE_LITERAL_LETTERS",
            "GATE_SDK_STALL_MINUTES",
            "GATE_SDK_CAP_MINUTES",
            "GATE_SDK_RUN_ANNOTATIONS_TIMEOUT",
            "GATE_SDK_BREAK_TIMEOUT",
            "GATE_SDK_MEMBER_TIMEOUT",
            "GATE_SDK_TASK_LOOKUP_TIMEOUT",
            "GATE_SDK_MARKED_BLOCK_TIMEOUT",
        ];
        for (set, ok) in cases {
            for (n, value) in *set {
                env.set(n, value);
            }
            reset(&env);
            for n in names {
                assert_eq!(resolve(n).is_ok(), *ok, "{} under {:?}", n, set);
            }
            for n in names {
                env.remove(n);
            }
        }
        env.set("GATE_SDK_STALE_LITERAL_CHARS", "3");
        reset(&env);
        let refusal = resolve("GATE_SDK_STALE_LITERAL_LETTERS").expect_err("letters 4 above chars 3");
        assert!(refusal.contains("GATE_SDK_STALE_LITERAL_LETTERS (4) is above GATE_SDK_STALE_LITERAL_CHARS (3)"), "{}", refusal);
        env.remove("GATE_SDK_STALE_LITERAL_CHARS");
        reset(&env);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a path prune value names a directory from
    // the root, one trailing `/` dropped, and both path knobs read through the one validator
    #[test]
    fn a_path_prune_value_names_a_directory_from_the_root() {
        assert_eq!(super::prune_path("K", "vendor/gate-sdk/").as_deref(), Ok("vendor/gate-sdk"));
        assert_eq!(super::prune_path("K", "Vendor").as_deref(), Ok("Vendor"));
        for (bad, why) in [
            ("/abs", "a root"),
            ("\\abs", "a root"),
            ("C:/abs", "a root"),
            ("a//b", "an empty"),
            ("./a", "an empty, '.'"),
            ("a/../b", "an empty, '.' or '..'"),
            ("vendor/*", "a glob character"),
            ("a?", "a glob character"),
            ("[ab]", "a glob character"),
            ("a//", "an empty"),
            ("vendor\\..\\src", "an empty, '.' or '..'"),
            ("a\\.\\b", "an empty, '.' or '..'"),
            ("a\\\\b", "an empty, '.' or '..'"),
        ] {
            let e = super::prune_path("K", bad).expect_err(bad);
            assert!(e.starts_with(&format!("K value '{}' holds", bad)) && e.contains(why), "{}: {}", bad, e);
        }
        let env = knobenv::lock();
        for knob in [crate::walk::PRUNE_PATHS_KNOB, "GATE_SDK_TREE_TERMS_PRUNE_PATHS"] {
            for (value, ok) in [("vendor/gate-sdk", true), ("vendor/ src/x", true), ("", true), ("../up", false), ("vendor/*", false)] {
                env.set(knob, value);
                reset(&env);
                let got = resolve(knob);
                assert_eq!(got.is_ok(), ok, "{}={} -> {:?}", knob, value, got);
                if let Err(e) = got {
                    assert!(e.contains(knob), "{}", e);
                }
            }
            env.remove(knob);
        }
        reset(&env);
        assert_eq!(resolved(crate::walk::PRUNE_PATHS_KNOB), "");
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a name knob refuses a value holding `/`,
    // a trailing-slash basename included, and its help names the path knob
    #[test]
    fn a_name_prune_knob_refuses_a_slash_and_names_the_path_knob() {
        let env = knobenv::lock();
        for knob in [crate::walk::PRUNE_DIRS_KNOB, crate::walk::PRUNE_EXTRA_DIRS_KNOB, "GATE_SDK_EXEC_PRUNE"] {
            for (value, ok) in [("vendor", true), ("vendor .cache", true), ("vendor/gate-sdk", false), ("vendor/", false), ("a /b", false)] {
                env.set(knob, value);
                reset(&env);
                let got = resolve(knob);
                assert_eq!(got.is_ok(), ok, "{}={} -> {:?}", knob, value, got);
                if let Err(e) = got {
                    assert!(e.contains(knob) && e.contains(crate::walk::PRUNE_PATHS_KNOB), "{}", e);
                }
            }
            env.remove(knob);
        }
        reset(&env);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the published address takes its two
    // placeholders and refuses any other brace
    #[test]
    fn the_spec_address_refuses_an_unknown_placeholder() {
        let env = knobenv::lock();
        const KNOB: &str = "GATE_SDK_SPEC_BASE_URL";
        for (value, ok) in [
            ("https://h.test", true),
            ("https://h.test/v{version}/{dir}/SPEC.md", true),
            ("https://h.test/{kit}/SPEC.md", false),
            ("https://h.test/{Version}/{dir}", false),
            ("https://h.test/{dir", false),
        ] {
            env.set(KNOB, value);
            reset(&env);
            let got = resolve(KNOB);
            assert_eq!(got.is_ok(), ok, "{} -> {:?}", value, got);
            if let Err(e) = got {
                assert!(e.contains(KNOB) && e.contains("{dir}") && e.contains("{version}") && e.contains(value), "{}", e);
            }
        }
        env.remove(KNOB);
        reset(&env);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the ref set takes globs or `none` alone, and
    // a glob opening with `-` refuses
    #[test]
    fn the_migration_ref_set_refuses_an_option_shaped_glob_and_none_beside_another() {
        let env = knobenv::lock();
        for (value, ok) in [("refs/heads/** refs/remotes/origin/*", true), ("none", true), ("-x", false), ("refs/heads/* none", false)] {
            env.set("GATE_SDK_MIGRATION_REFS", value);
            reset(&env);
            assert_eq!(resolve("GATE_SDK_MIGRATION_REFS").is_ok(), ok, "{}", value);
        }
        env.remove("GATE_SDK_MIGRATION_REFS");
        reset(&env);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — an unrelated ref is named or refused, and
    // any third value refuses; empty takes the default
    #[test]
    fn the_unrelated_ref_policy_takes_off_or_error_alone() {
        let env = knobenv::lock();
        for (value, ok) in [("off", true), ("error", true), ("", true), ("strict", false), ("Error", false)] {
            env.set("GATE_SDK_MIGRATION_UNRELATED_REFS", value);
            reset(&env);
            assert_eq!(resolve("GATE_SDK_MIGRATION_UNRELATED_REFS").is_ok(), ok, "{}", value);
        }
        env.set("GATE_SDK_MIGRATION_UNRELATED_REFS", "");
        reset(&env);
        assert_eq!(resolved("GATE_SDK_MIGRATION_UNRELATED_REFS"), "off");
        env.remove("GATE_SDK_MIGRATION_UNRELATED_REFS");
        reset(&env);
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — the held commit's mode takes `merge-base` or
    // `tip`, any third value refusing; empty takes the default
    #[test]
    fn the_append_only_mode_takes_merge_base_or_tip_alone() {
        let env = knobenv::lock();
        let knob = crate::gates::append_only_rows::MODE;
        for (value, ok) in [("merge-base", true), ("tip", true), ("", true), ("head", false), ("Tip", false)] {
            env.set(knob, value);
            reset(&env);
            assert_eq!(resolve(knob).is_ok(), ok, "{}", value);
        }
        env.set(knob, "");
        reset(&env);
        assert_eq!(resolved(knob), "merge-base");
        env.remove(knob);
        reset(&env);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the clash policy takes `both` or
    // `first-by-author-time`, any third value refusing; empty takes the default
    #[test]
    fn the_clash_policy_takes_both_or_first_by_author_time_alone() {
        let env = knobenv::lock();
        for (value, ok) in [("both", true), ("first-by-author-time", true), ("", true), ("first", false), ("Both", false)] {
            env.set("GATE_SDK_MIGRATION_CLASH_POLICY", value);
            reset(&env);
            assert_eq!(resolve("GATE_SDK_MIGRATION_CLASH_POLICY").is_ok(), ok, "{}", value);
        }
        env.set("GATE_SDK_MIGRATION_CLASH_POLICY", "");
        reset(&env);
        assert_eq!(resolved("GATE_SDK_MIGRATION_CLASH_POLICY"), "both");
        env.remove("GATE_SDK_MIGRATION_CLASH_POLICY");
        reset(&env);
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the pre-binary accessors are a second holder of six values,
    // held to the table under an environment value, an overlay value, a tracked value, an empty value,
    // nothing, and an overlay and a tracked value under GATE_SDK_KNOB_OVERLAYS=off
    #[test]
    fn the_pre_binary_accessors_answer_what_the_table_resolves() {
        let env = knobenv::lock();
        let dir = crate::scratch::temp(format!("checkwright-prebinary.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let d = dir.display().to_string();
        let names = [
            ("GATE_SDK_NATIVE_BIN", "gate_native_bin"),
            ("GATE_SDK_NATIVE_CRATE", "gate_native_crate"),
            ("GATE_SDK_NATIVE_TARGETS_FILE", "gate_native_targets_file"),
            ("GATE_SDK_NATIVE_RUNNERS_FILE", "gate_native_runners_file"),
        ];
        let clear = |env: &knobenv::KnobEnv| {
            for n in ["GATE_SDK_NATIVE_BIN", "GATE_SDK_NATIVE_CRATE", "GATE_SDK_NATIVE_TARGETS_FILE", "GATE_SDK_NATIVE_RUNNERS_FILE", "GATE_SDK_MSG_PATTERN_FILES", "GATE_SDK_MSG_PATTERN_FILES_LOCAL", "GATE_SDK_KNOB_FILE", "GATE_SDK_LOCAL_KNOB_FILE", "GATE_SDK_KNOB_OVERLAYS"] {
                env.remove(n);
            }
            let _ = std::fs::remove_file(dir.join("gate-sdk-config.knobs"));
            let _ = std::fs::remove_file(dir.join("gate-sdk-config.local.knobs"));
            reset(env);
        };
        env.set("GATE_SDK_GATES_DIR", &d);
        let mut checked = 0usize;
        for case in ["nothing", "environment", "overlay", "tracked", "empty", "off"] {
            clear(&env);
            for (name, _) in names.iter().copied().chain([("GATE_SDK_MSG_PATTERN_FILES", ""), ("GATE_SDK_MSG_PATTERN_FILES_LOCAL", "")]) {
                let value = format!("{}/{}-from-{}", d, name.to_ascii_lowercase(), case);
                match case {
                    "environment" => env.set(name, &value),
                    "empty" => env.set(name, ""),
                    "overlay" | "tracked" | "off" => {
                        let files: &[&str] = match case {
                            "overlay" => &["gate-sdk-config.local.knobs"],
                            "tracked" => &["gate-sdk-config.knobs"],
                            _ => &["gate-sdk-config.local.knobs", "gate-sdk-config.knobs"],
                        };
                        for file in files {
                            let p = dir.join(file);
                            let mut text = std::fs::read_to_string(&p).unwrap_or_default();
                            text.push_str(&format!("{} = {}-{}\n", name, value, file));
                            std::fs::write(&p, text).expect("write");
                        }
                    }
                    _ => {}
                }
            }
            if case == "off" {
                env.set("GATE_SDK_KNOB_OVERLAYS", "off");
            }
            reset(&env);
            for (name, call) in names {
                assert_eq!(accessor(call), resolved(name), "{} under {}", call, case);
                checked += 1;
            }
            let files: Vec<String> = [resolved("GATE_SDK_MSG_PATTERN_FILES"), resolved("GATE_SDK_MSG_PATTERN_FILES_LOCAL")]
                .iter()
                .flat_map(|v| v.split_whitespace().map(String::from).collect::<Vec<_>>())
                .collect();
            for f in &files {
                if let Some(parent) = Path::new(f).parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(f, "");
            }
            assert_eq!(accessor("gate_msg_pattern_files"), files.join("\n"), "gate_msg_pattern_files under {}", case);
            for f in &files {
                if f.starts_with(&d) {
                    let _ = std::fs::remove_file(f);
                }
            }
            checked += 1;
        }
        clear(&env);
        env.remove("GATE_SDK_GATES_DIR");
        reset(&env);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(checked, 30, "an accessor case went unchecked");
    }
}
