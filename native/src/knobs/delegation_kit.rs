// spec: delegation-kit/SPEC.md §Layout and configuration — delegation-kit's static knob table and
// validator
use super::gate_sdk::{count_of, digits, positive_of};
use super::{indexed, keyed, scalar, Kit, Resolve, Row, Shape, Value, Values, ABSENCE_MEANT, NO_PATH, WRITTEN};

fn input_scalar(resolve: Resolve, name: &str) -> Result<String, String> {
    resolve(name).map(|(v, _)| v.wire())
}

// spec: delegation-kit/SPEC.md §Layout and configuration — beside a set usage file, `${file%/*}`'s
// directory; empty beside the empty usage file, which `usage::paths` fills at the reader
fn cred_file(resolve: Resolve) -> Result<Value, String> {
    let usage = input_scalar(resolve, "DELEGATION_KIT_USAGE_FILE")?;
    if usage.is_empty() {
        return Ok(Value::Scalar(String::new()));
    }
    let dir = usage.rsplit_once('/').map_or(usage.as_str(), |(d, _)| d);
    Ok(Value::Scalar(format!("{}/.credentials.json", dir)))
}

fn stop_log(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "GATE_SDK_WORKFLOW_DIR").map(|d| Value::Scalar(format!("{}/subagent-stop-liveness.log", d)))
}

// spec: delegation-kit/SPEC.md §Layout and configuration — each keyed threshold defaults to the
// account-keyed knob it derives from
fn foreign_pause(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "DELEGATION_KIT_PAUSE_PCT").map(Value::Scalar)
}

fn foreign_pause_long(resolve: Resolve) -> Result<Value, String> {
    input_scalar(resolve, "DELEGATION_KIT_PAUSE_PCT_7D").map(Value::Scalar)
}

fn gate_files(resolve: Resolve) -> Result<Value, String> {
    let g = input_scalar(resolve, "GATE_SDK_GATES_DIR")?;
    Ok(Value::Indexed(vec![
        format!("{}/check-*.sh", g),
        format!("{}/check-*.gate", g),
    ]))
}

fn meta_paths(resolve: Resolve) -> Result<Value, String> {
    let g = input_scalar(resolve, "GATE_SDK_GATES_DIR")?;
    let w = input_scalar(resolve, "GATE_SDK_WORKFLOW_DIR")?;
    // path-dialect-exempt: this knob's declared value shape — a roster of directory prefixes
    // spelled with a trailing separator, beside the `.claude/` literal that fixes the convention;
    // its reader (`check-gate-tamper`) trims and compares by component
    Ok(Value::Indexed(vec![format!("{}/", g), format!("{}/", w), ".claude/".to_string()]))
}

pub const KIT: Kit = Kit {
    root: "delegation-kit",
    rows: &[
        Row::scalar("DELEGATION_KIT_USAGE_FILE", "").silent(WRITTEN),
        Row::derived("DELEGATION_KIT_CRED_FILE", Shape::Scalar, cred_file, &["DELEGATION_KIT_USAGE_FILE"]).silent(WRITTEN),
        Row::scalar("DELEGATION_KIT_PAUSE_PCT", "80"),
        Row::scalar("DELEGATION_KIT_PAUSE_PCT_7D", "95"),
        Row::scalar("DELEGATION_KIT_STALE_AGE", "600"),
        Row::scalar("DELEGATION_KIT_LOGIN_WINDOW", "600"),
        Row::scalar("DELEGATION_KIT_LOGIN_SETTLE", "90"),
        Row::indexed("DELEGATION_KIT_REFRESH_CMD", &[]).command(),
        Row::scalar("DELEGATION_KIT_REFRESH_MIN_AGE", "60"),
        Row::scalar("DELEGATION_KIT_USAGE_HISTORY", "").silent(WRITTEN),
        Row::scalar("DELEGATION_KIT_FAN_WIDTH", "2"),
        Row::scalar("DELEGATION_KIT_AGENT_DIR", ".claude/agents").reader_refuses(),
        Row::scalar("DELEGATION_KIT_BRIEF_RULES", "").words().input(),
        Row::scalar("DELEGATION_KIT_BRIEF_PAYLOAD", "off"),
        Row::indexed("DELEGATION_KIT_CLAUSE_TARGETS", &[]).reader_refuses(),
        Row::keyed("DELEGATION_KIT_TARGET_CLAUSES", &[]),
        Row::scalar("DELEGATION_KIT_CLAUSE_COVERAGE", "off"),
        Row::keyed("DELEGATION_KIT_CLAUSE_EXEMPT", &[]),
        Row::scalar("DELEGATION_KIT_ACCOUNT_CONFIG", "").silent(WRITTEN),
        Row::scalar("DELEGATION_KIT_USAGE_ENDPOINT", "https://api.anthropic.com/api/oauth/usage").silent(NO_PATH),
        Row::derived("DELEGATION_KIT_STOP_LOG", Shape::Scalar, stop_log, &["GATE_SDK_WORKFLOW_DIR"]).at_root().silent(WRITTEN),
        Row::scalar("DELEGATION_KIT_STOP_WAIT", "refuse"),
        Row::scalar("DELEGATION_KIT_STOP_STALL_AGE", "0"),
        Row::scalar("DELEGATION_KIT_STOP_WAIT_WINDOW", "0"),
        Row::indexed("DELEGATION_KIT_LIVENESS_CMD", &[]).command(),
        Row::indexed("DELEGATION_KIT_READONLY_TYPES", &[]),
        Row::indexed("DELEGATION_KIT_MUTATING_TYPES", &[]),
        Row::scalar("DELEGATION_KIT_REQUIRE_TIER", "off"),
        Row::scalar("DELEGATION_KIT_REQUIRE_ROOT", "off").silent(NO_PATH),
        Row::indexed("DELEGATION_KIT_TIER_CLASSES", crate::tier::DEFAULT_CLASSES),
        Row::indexed("DELEGATION_KIT_TIER_MODEL", &[]),
        Row::keyed("DELEGATION_KIT_AGENT_CONTEXT", &[]),
        Row::keyed("DELEGATION_KIT_AGENT_VARIANT", &[]),
        Row::keyed("DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_TIER_MODEL", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_HARNESS", &[]),
        Row::scalar("DELEGATION_KIT_SESSIONS_DIR", "").silent(WRITTEN),
        Row::scalar("DELEGATION_KIT_CONTEXT_HANDOFF", ""),
        Row::scalar("DELEGATION_KIT_CONTEXT_HANDOFF_BANDS", "4"),
        Row::indexed("DELEGATION_KIT_STATUSLINE_INBOXES", &[]).silent(ABSENCE_MEANT),
        Row::indexed("DELEGATION_KIT_FOREIGN_ADAPTERS", &[]),
        Row::scalar("DELEGATION_KIT_FOREIGN_TIMEOUT", "1800"),
        Row::scalar("DELEGATION_KIT_FOREIGN_KILL_GRACE", "30"),
        Row::scalar("DELEGATION_KIT_FOREIGN_EMPTY_AUDIT", "ok"),
        Row::indexed("DELEGATION_KIT_FOREIGN_RESUME", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_SANDBOX", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_SESSION_MARKER", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_USAGE", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_USAGE_CMD", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_SPEND_CMD", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_POST_TURN_CMD", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_OUTBOUND_CMD", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS", &[]),
        Row::indexed("DELEGATION_KIT_FOREIGN_OUTBOUND_REFS", &[]),
        Row::scalar("DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB", "64"),
        Row::derived(
            "DELEGATION_KIT_FOREIGN_PAUSE_PCT",
            Shape::Scalar,
            foreign_pause,
            &["DELEGATION_KIT_PAUSE_PCT"],
        ),
        Row::derived(
            "DELEGATION_KIT_FOREIGN_PAUSE_PCT_LONG",
            Shape::Scalar,
            foreign_pause_long,
            &["DELEGATION_KIT_PAUSE_PCT_7D"],
        ),
        Row::derived("DELEGATION_KIT_GATE_FILES", Shape::Indexed, gate_files, &["GATE_SDK_GATES_DIR"]).corpus(),
        Row::derived(
            "DELEGATION_KIT_META_PATHS",
            Shape::Indexed,
            meta_paths,
            &["GATE_SDK_GATES_DIR", "GATE_SDK_WORKFLOW_DIR"],
        )
        .reads_anchored()
        .corpus(),
    ],
    validate: Some(("delegation config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    removed: &[],
    env_only: &[],
};

// spec: delegation-kit/SPEC.md §Layout and configuration — the stop's grace in seconds, `None` off its range
pub(crate) const KILL_GRACE_MAX: u64 = 300;

pub(crate) fn kill_grace(s: &str) -> Option<u64> {
    count_of::<u64>(s).filter(|g| *g <= KILL_GRACE_MAX)
}

// spec: delegation-kit/SPEC.md §Layout and configuration — the inflate cap in MiB, `None` off its
// range, whose top keeps the byte count inside a 32-bit address size
pub(crate) const INFLATE_MIB_MAX: usize = 4095;

pub(crate) fn inflate_mib(s: &str) -> Option<usize> {
    count_of::<usize>(s).filter(|m| (1..=INFLATE_MIB_MAX).contains(m))
}

// spec: delegation-kit/SPEC.md §Layout and configuration — `^[0-9]+(\.[0-9]+)?$`
pub(crate) fn numeric(s: &str) -> bool {
    match s.split_once('.') {
        Some((i, f)) => digits(i) && digits(f),
        None => digits(s),
    }
}

// spec: delegation-kit/SPEC.md §Layout and configuration — a broken delegation config runs no tool:
// the numeric shapes, the positive integers, D5's and D8's switches, the adapter table, the tier binding, and the
// emptiness of the agent dir and the two path sets
fn validate(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    for n in [
        "DELEGATION_KIT_PAUSE_PCT",
        "DELEGATION_KIT_PAUSE_PCT_7D",
        "DELEGATION_KIT_FOREIGN_PAUSE_PCT",
        "DELEGATION_KIT_FOREIGN_PAUSE_PCT_LONG",
    ] {
        if let Some(s) = scalar(v, n).filter(|s| !numeric(s)) {
            errs.push(format!("{} must be numeric (got '{}')", n, s));
        }
    }
    for n in [
        "DELEGATION_KIT_STALE_AGE",
        "DELEGATION_KIT_LOGIN_WINDOW",
        "DELEGATION_KIT_LOGIN_SETTLE",
        "DELEGATION_KIT_REFRESH_MIN_AGE",
        "DELEGATION_KIT_STOP_STALL_AGE",
        "DELEGATION_KIT_STOP_WAIT_WINDOW",
    ] {
        if let Some(s) = scalar(v, n).filter(|s| !digits(s)) {
            errs.push(format!("{} must be a non-negative integer (got '{}')", n, s));
        }
    }
    for n in ["DELEGATION_KIT_FAN_WIDTH", "DELEGATION_KIT_FOREIGN_TIMEOUT"] {
        if let Some(s) = scalar(v, n).filter(|s| !digits(s) || s.bytes().all(|b| b == b'0')) {
            errs.push(format!("{} must be a positive integer (got '{}')", n, s));
        }
    }
    if let Some(s) = scalar(v, "DELEGATION_KIT_CONTEXT_HANDOFF").filter(|s| !s.is_empty() && positive_of::<u64>(s).is_none()) {
        errs.push(format!("DELEGATION_KIT_CONTEXT_HANDOFF must be empty or a positive integer (got '{}')", s));
    }
    if let Some(s) = scalar(v, "DELEGATION_KIT_CONTEXT_HANDOFF_BANDS").filter(|s| positive_of::<u64>(s).is_none()) {
        errs.push(format!("DELEGATION_KIT_CONTEXT_HANDOFF_BANDS must be a positive integer (got '{}')", s));
    }
    if let Some(s) = scalar(v, "DELEGATION_KIT_FOREIGN_KILL_GRACE").filter(|s| kill_grace(s).is_none()) {
        errs.push(format!("DELEGATION_KIT_FOREIGN_KILL_GRACE must be an integer from 0 to {} (got '{}')", KILL_GRACE_MAX, s));
    }
    if let Some(s) = scalar(v, "DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB").filter(|s| inflate_mib(s).is_none()) {
        errs.push(format!("DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB must be an integer from 1 to {} (got '{}')", INFLATE_MIB_MAX, s));
    }
    for n in ["DELEGATION_KIT_REQUIRE_TIER", "DELEGATION_KIT_REQUIRE_ROOT", "DELEGATION_KIT_CLAUSE_COVERAGE"] {
        if let Some(s) = scalar(v, n).filter(|s| !matches!(*s, "on" | "off")) {
            errs.push(format!("{} must be on|off (got '{}')", n, s));
        }
    }
    if let Some(s) = scalar(v, "DELEGATION_KIT_BRIEF_PAYLOAD").filter(|s| !matches!(*s, "off" | "advise" | "deny")) {
        errs.push(format!("DELEGATION_KIT_BRIEF_PAYLOAD must be off|advise|deny (got '{}')", s));
    }
    if let Some(s) = scalar(v, "DELEGATION_KIT_STOP_WAIT").filter(|s| !matches!(*s, "refuse" | "resume-wait")) {
        errs.push(format!("DELEGATION_KIT_STOP_WAIT must be refuse|resume-wait (got '{}')", s));
    }
    if let Some(s) = scalar(v, "DELEGATION_KIT_FOREIGN_EMPTY_AUDIT").filter(|s| !matches!(*s, "ok" | "fail")) {
        errs.push(format!("DELEGATION_KIT_FOREIGN_EMPTY_AUDIT must be ok|fail (got '{}')", s));
    }
    if scalar(v, "DELEGATION_KIT_AGENT_DIR").is_some_and(str::is_empty) {
        errs.push("DELEGATION_KIT_AGENT_DIR is empty".to_string());
    }
    // spec: delegation-kit/SPEC.md §Layout and configuration — each inbox counter is `<label>=<path>`,
    // neither half empty
    for e in indexed(v, "DELEGATION_KIT_STATUSLINE_INBOXES").unwrap_or(&[]) {
        match e.split_once('=') {
            Some((l, p)) if !l.is_empty() && !p.is_empty() => {}
            _ => errs.push(format!(
                "DELEGATION_KIT_STATUSLINE_INBOXES element '{}' is not '<label>=<path>' with both halves non-empty",
                e
            )),
        }
    }
    errs.extend(foreign_refusals(v));
    errs.extend(sandbox_refusals(v));
    // spec: delegation-kit/SPEC.md §The tier binding — the refusals are the matcher module's, so
    // the validator and every reader share one reading of an element
    let default: Vec<String> = crate::tier::DEFAULT_CLASSES.iter().map(|c| c.to_string()).collect();
    let roster = indexed(v, "DELEGATION_KIT_TIER_CLASSES").unwrap_or(&default);
    errs.extend(crate::tier::roster_refusals(roster));
    errs.extend(crate::tier::refusals(indexed(v, "DELEGATION_KIT_TIER_MODEL").unwrap_or(&[]), roster));
    errs.extend(crate::tier::foreign_refusals(indexed(v, "DELEGATION_KIT_FOREIGN_TIER_MODEL").unwrap_or(&[]), roster));
    errs.extend(context_refusals(v));
    for n in ["DELEGATION_KIT_GATE_FILES", "DELEGATION_KIT_META_PATHS"] {
        if indexed(v, n).is_some_and(|e| e.is_empty()) {
            errs.push(format!("{} is empty", n));
        }
    }
    errs
}

// spec: delegation-kit/SPEC.md §Layout and configuration — a type's shape is a name's: an ASCII
// letter or digit, then ASCII letters, digits, `.`, `_` or `-`
pub(crate) fn agent_type(s: &str) -> bool {
    let mut b = s.bytes();
    b.next().is_some_and(|c| c.is_ascii_alphanumeric()) && b.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

// spec: delegation-kit/SPEC.md §Layout and configuration — the context binding's keys are types and
// its values `<5m|1h>,<positive integer>`; a variant's key and value are types, apart, and its value
// is no variant
fn context_refusals(v: &Values) -> Vec<String> {
    let mut errs = Vec::new();
    for (k, val) in keyed(v, "DELEGATION_KIT_AGENT_CONTEXT").unwrap_or(&[]) {
        if !agent_type(k) {
            errs.push(format!("DELEGATION_KIT_AGENT_CONTEXT key '{}' is not an agent type", k));
        }
        match val.split_once(',') {
            Some((ttl, window)) if matches!(ttl, "5m" | "1h") && positive_of::<u64>(window).is_some() => {}
            _ => errs.push(format!(
                "DELEGATION_KIT_AGENT_CONTEXT[{}] value '{}' is not '<ttl>,<window>' with a ttl of 5m or 1h and a positive integer window",
                k, val
            )),
        }
    }
    let variants = keyed(v, "DELEGATION_KIT_AGENT_VARIANT").unwrap_or(&[]);
    for (k, base) in variants {
        if !agent_type(k) || !agent_type(base) {
            errs.push(format!("DELEGATION_KIT_AGENT_VARIANT[{}] = '{}' is not an agent type mapped to an agent type", k, base));
        } else if k == base {
            errs.push(format!("DELEGATION_KIT_AGENT_VARIANT[{}] names itself as its base", k));
        } else if variants.iter().any(|(other, _)| other == base) {
            errs.push(format!("DELEGATION_KIT_AGENT_VARIANT[{}] names '{}', which is itself a variant", k, base));
        }
    }
    for (k, text) in keyed(v, "DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION").unwrap_or(&[]) {
        if !variants.iter().any(|(variant, _)| variant == k) {
            errs.push(format!("DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION[{}] names no DELEGATION_KIT_AGENT_VARIANT key", k));
        } else if text.is_empty() {
            errs.push(format!("DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION[{}] is empty", k));
        } else if !plain_scalar(text) {
            errs.push(format!(
                "DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION[{}] is not a YAML plain scalar: it opens with an indicator character, or carries a colon before a blank, a blank before '#', or a closing colon",
                k
            ));
        } else if core_non_string(text) {
            errs.push(format!(
                "DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION[{}] = '{}' is no string to YAML: the core schema reads it as a null, a boolean or a number",
                k, text
            ));
        }
    }
    errs
}

// spec: delegation-kit/SPEC.md §Layout and configuration — a description the harness's YAML reads as
// the text bound: no opening indicator character, no colon before a blank, no blank before `#`, and no closing colon
fn plain_scalar(s: &str) -> bool {
    !s.starts_with(['-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '\'', '"', '%', '@', '`'])
        && !s.contains(": ")
        && !s.contains(":\t")
        && !s.contains(" #")
        && !s.contains("\t#")
        && !s.ends_with(':')
}

// spec: delegation-kit/SPEC.md §Layout and configuration — the YAML 1.2 core schema's null, boolean,
// integer and float forms, which a plain scalar resolves to before it is a string
fn core_non_string(s: &str) -> bool {
    let digits = |t: &str, radix: u32| !t.is_empty() && t.chars().all(|c| c.is_digit(radix));
    let unsigned = s.strip_prefix(['-', '+']).unwrap_or(s);
    let float = |t: &str| {
        let (mantissa, exp) = t.split_once(['e', 'E']).unwrap_or((t, "0"));
        let exp = exp.strip_prefix(['-', '+']).unwrap_or(exp);
        let (whole, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        digits(exp, 10)
            && (whole.is_empty() || digits(whole, 10))
            && (frac.is_empty() || digits(frac, 10))
            && !(whole.is_empty() && frac.is_empty())
    };
    matches!(s, "~" | "null" | "Null" | "NULL" | "true" | "True" | "TRUE" | "false" | "False" | "FALSE" | ".nan" | ".NaN" | ".NAN")
        || matches!(unsigned, ".inf" | ".Inf" | ".INF")
        || s.strip_prefix("0o").is_some_and(|t| digits(t, 8))
        || s.strip_prefix("0x").is_some_and(|t| digits(t, 16))
        || float(unsigned)
}

pub(crate) fn adapter_name(a: &str) -> bool {
    crate::tier::name(a)
}

// spec: delegation-kit/SPEC.md §Layout and configuration — each adapter, resume and marker element is
// `<adapter>=<value>`, the name within `[a-z0-9-]` and the value non-empty; a resume form names a
// configured adapter, a marker is one per adapter, and a form resuming by id has a marker
fn foreign_refusals(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let mut table = |knob: &str, what: &str| -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        for e in indexed(v, knob).unwrap_or(&[]) {
            match e.split_once('=') {
                Some((a, w)) if adapter_name(a) && !w.is_empty() => pairs.push((a.to_string(), w.to_string())),
                _ => errs.push(format!(
                    "{} element '{}' is not '<adapter>=<{}>' with an adapter name in [a-z0-9-] and a non-empty {}",
                    knob, e, what, what
                )),
            }
        }
        pairs
    };
    let adapters = table("DELEGATION_KIT_FOREIGN_ADAPTERS", "word");
    let resume = table("DELEGATION_KIT_FOREIGN_RESUME", "word");
    let markers = table("DELEGATION_KIT_FOREIGN_SESSION_MARKER", "marker");
    let usage = table("DELEGATION_KIT_FOREIGN_USAGE", "path");
    let producers = table("DELEGATION_KIT_FOREIGN_USAGE_CMD", "word");
    let extractors = table("DELEGATION_KIT_FOREIGN_SPEND_CMD", "word");
    let post_turn = table("DELEGATION_KIT_FOREIGN_POST_TURN_CMD", "word");
    let outbound = table("DELEGATION_KIT_FOREIGN_OUTBOUND_CMD", "word");
    let outbound_terms = table("DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS", "path");
    let outbound_patterns = table("DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS", "path");
    let outbound_refs = table("DELEGATION_KIT_FOREIGN_OUTBOUND_REFS", "repository:ref");
    let harness = table("DELEGATION_KIT_FOREIGN_HARNESS", "harness");
    let mut seen: Vec<&str> = Vec::new();
    for (a, _) in &resume {
        if seen.contains(&a.as_str()) {
            continue;
        }
        seen.push(a);
        if !adapters.iter().any(|(c, _)| c == a) {
            errs.push(format!(
                "DELEGATION_KIT_FOREIGN_RESUME names adapter '{}', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure",
                a
            ));
        }
        let by_id = resume.iter().any(|(r, w)| r == a && w.contains(crate::emit::foreign_run::SESSION_TOKEN));
        if by_id && !markers.iter().any(|(m, _)| m == a) {
            errs.push(format!(
                "DELEGATION_KIT_FOREIGN_RESUME's form for adapter '{}' carries {} but DELEGATION_KIT_FOREIGN_SESSION_MARKER gives it no marker",
                a,
                crate::emit::foreign_run::SESSION_TOKEN
            ));
        }
    }
    for (i, (a, _)) in markers.iter().enumerate() {
        if markers[..i].iter().filter(|(m, _)| m == a).count() == 1 {
            errs.push(format!("DELEGATION_KIT_FOREIGN_SESSION_MARKER gives adapter '{}' more than one marker", a));
        }
    }
    // spec: delegation-kit/SPEC.md §Layout and configuration — a snapshot is one per configured
    // adapter, and a producer names an adapter that has one
    for (i, (a, _)) in usage.iter().enumerate() {
        match usage[..i].iter().filter(|(u, _)| u == a).count() {
            0 if !adapters.iter().any(|(c, _)| c == a) => errs.push(format!(
                "DELEGATION_KIT_FOREIGN_USAGE names adapter '{}', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure",
                a
            )),
            1 => errs.push(format!("DELEGATION_KIT_FOREIGN_USAGE gives adapter '{}' more than one snapshot", a)),
            _ => {}
        }
    }
    for (i, (a, _)) in producers.iter().enumerate() {
        if !producers[..i].iter().any(|(p, _)| p == a) && !usage.iter().any(|(u, _)| u == a) {
            errs.push(format!(
                "DELEGATION_KIT_FOREIGN_USAGE_CMD names adapter '{}', which DELEGATION_KIT_FOREIGN_USAGE gives no snapshot",
                a
            ));
        }
    }
    for (_, r) in &outbound_refs {
        if crate::emit::outbound_scan::public_ref(r).is_none() {
            errs.push(format!("DELEGATION_KIT_FOREIGN_OUTBOUND_REFS element value '{}' is not '<repository>:<ref>' with a ref under refs/remotes/", r));
        }
    }
    // spec: delegation-kit/SPEC.md §Layout and configuration — a spend extractor, a post-turn command,
    // an outbound check, an outbound list and a public ref each name a configured adapter
    for (knob, rows) in [
        ("DELEGATION_KIT_FOREIGN_SPEND_CMD", &extractors),
        ("DELEGATION_KIT_FOREIGN_POST_TURN_CMD", &post_turn),
        ("DELEGATION_KIT_FOREIGN_OUTBOUND_CMD", &outbound),
        ("DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS", &outbound_terms),
        ("DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS", &outbound_patterns),
        ("DELEGATION_KIT_FOREIGN_OUTBOUND_REFS", &outbound_refs),
    ] {
        for (i, (a, _)) in rows.iter().enumerate() {
            if !rows[..i].iter().any(|(x, _)| x == a) && !adapters.iter().any(|(c, _)| c == a) {
                errs.push(format!("{} names adapter '{}', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure", knob, a));
            }
        }
    }
    // spec: delegation-kit/SPEC.md §Layout and configuration — a harness element is one per
    // configured adapter, its harness a name; the adapter it names takes a class, so its open form
    // carries the model token, and no other adapter's form carries either class token
    for (i, (a, h)) in harness.iter().enumerate() {
        if !crate::tier::name(h) {
            errs.push(format!("DELEGATION_KIT_FOREIGN_HARNESS gives adapter '{}' the harness '{}', outside [a-z0-9-]", a, h));
        }
        match harness[..i].iter().filter(|(o, _)| o == a).count() {
            0 if !adapters.iter().any(|(c, _)| c == a) => errs.push(format!(
                "DELEGATION_KIT_FOREIGN_HARNESS names adapter '{}', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure",
                a
            )),
            0 if !adapters.iter().any(|(c, w)| c == a && w.contains(crate::emit::foreign_run::MODEL_TOKEN)) => {
                errs.push(format!(
                    "DELEGATION_KIT_FOREIGN_HARNESS names adapter '{}', whose DELEGATION_KIT_FOREIGN_ADAPTERS form carries no {}",
                    a,
                    crate::emit::foreign_run::MODEL_TOKEN
                ))
            }
            1 => errs.push(format!("DELEGATION_KIT_FOREIGN_HARNESS gives adapter '{}' more than one harness", a)),
            _ => {}
        }
    }
    for (knob, form) in [("DELEGATION_KIT_FOREIGN_ADAPTERS", &adapters), ("DELEGATION_KIT_FOREIGN_RESUME", &resume)] {
        let mut told: Vec<&str> = Vec::new();
        for (a, w) in form.iter() {
            let token = crate::emit::foreign_run::CLASS_TOKENS.iter().find(|t| w.contains(**t));
            if let Some(token) = token.filter(|_| !told.contains(&a.as_str()) && !harness.iter().any(|(h, _)| h == a)) {
                told.push(a);
                errs.push(format!(
                    "{}'s form for adapter '{}' carries {} but DELEGATION_KIT_FOREIGN_HARNESS names no harness for it",
                    knob, a, token
                ));
            }
        }
    }
    errs
}

// spec: delegation-kit/SPEC.md §Layout and configuration — DELEGATION_KIT_FOREIGN_SANDBOX's
// element refusals and the three facts it holds with the adapter forms
fn sandbox_refusals(v: &Values) -> Vec<String> {
    const KNOB: &str = "DELEGATION_KIT_FOREIGN_SANDBOX";
    let token = crate::emit::foreign_run::SANDBOX_TOKEN;
    let form = |knob: &str| -> Vec<(String, String)> {
        indexed(v, knob)
            .unwrap_or(&[])
            .iter()
            .filter_map(|e| e.split_once('='))
            .map(|(a, w)| (a.to_string(), w.to_string()))
            .collect()
    };
    let adapters = form("DELEGATION_KIT_FOREIGN_ADAPTERS");
    let resume = form("DELEGATION_KIT_FOREIGN_RESUME");
    let carries = |table: &[(String, String)], a: &str| table.iter().any(|(t, w)| t == a && w.contains(token));
    let mut errs: Vec<String> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    let mut bound: Vec<&str> = Vec::new();
    for e in indexed(v, KNOB).unwrap_or(&[]) {
        let Some((key, word)) = e.split_once('=') else {
            errs.push(format!("{} element '{}' is not '<adapter>/<policy>=<word>'", KNOB, e));
            continue;
        };
        let Some((adapter, _)) = key.split_once('/').filter(|(a, p)| adapter_name(a) && crate::emit::foreign_run::policy_name(p)) else {
            errs.push(format!(
                "{} element '{}' keys '{}', not '<adapter>/<policy>' with both names in [a-z0-9-] and the policy other than a lone '-'",
                KNOB, e, key
            ));
            continue;
        };
        if word.is_empty() {
            errs.push(format!("{} element '{}' has an empty word", KNOB, e));
        } else if word.chars().any(char::is_whitespace) {
            errs.push(format!("{} element '{}' carries whitespace in its word", KNOB, e));
        } else if word == "-" {
            errs.push(format!("{} element '{}' binds the word '-', which a session record reads as absent", KNOB, e));
        }
        if seen.contains(&key) {
            errs.push(format!("{} binds '{}' twice", KNOB, key));
            continue;
        }
        seen.push(key);
        if bound.contains(&adapter) {
            continue;
        }
        bound.push(adapter);
        if !adapters.iter().any(|(c, _)| c == adapter) {
            errs.push(format!(
                "{} names adapter '{}', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure",
                KNOB, adapter
            ));
        } else if !carries(&adapters, adapter) {
            errs.push(format!(
                "{} binds adapter '{}', whose DELEGATION_KIT_FOREIGN_ADAPTERS form carries no {}",
                KNOB, adapter, token
            ));
        }
    }
    let mut told: Vec<&str> = Vec::new();
    for (knob, table) in [("DELEGATION_KIT_FOREIGN_ADAPTERS", &adapters), ("DELEGATION_KIT_FOREIGN_RESUME", &resume)] {
        for (a, _) in table.iter() {
            if told.contains(&a.as_str()) || bound.contains(&a.as_str()) || !carries(table, a) {
                continue;
            }
            told.push(a);
            errs.push(format!("{}'s form for adapter '{}' carries {} but {} binds it no policy", knob, a, token, KNOB));
        }
    }
    for (a, _) in adapters.iter() {
        let has_resume = resume.iter().any(|(r, _)| r == a);
        if told.contains(&a.as_str()) || !carries(&adapters, a) || !has_resume || carries(&resume, a) {
            continue;
        }
        told.push(a);
        errs.push(format!(
            "DELEGATION_KIT_FOREIGN_ADAPTERS's form for adapter '{}' carries {} but its DELEGATION_KIT_FOREIGN_RESUME form does not",
            a, token
        ));
    }
    errs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::knobs::Origin;

    fn binding(elems: &[&str]) -> Vec<String> {
        let mut v: Values = Values::new();
        v.insert(
            "DELEGATION_KIT_TIER_MODEL",
            (Value::Indexed(elems.iter().map(|s| s.to_string()).collect()), Origin::Tracked),
        );
        validate(&v)
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — one firing row per tier-binding refusal
    #[test]
    fn every_tier_binding_refusal_fires_on_its_own_shape() {
        let cases: &[(&str, &[&str])] = &[
            ("is not '<class>=<model>[,<effort>]'", &["judgment"]),
            ("not one of judgment, routing, mechanical", &["premium=big"]),
            ("binds class 'judgment' twice", &["judgment=big", "judgment=bigger"]),
            ("has an empty value", &["judgment="]),
            ("carries whitespace", &["judgment=big model"]),
            ("carries a model that is not a letter or digit", &["judgment=#bad,high"]),
            ("binds 'inherit'", &["judgment=inherit"]),
            ("is all digits", &["mechanical=5"]),
            ("is the leading token of 'vendor-big-5'", &["judgment=vendor-big-5", "mechanical=vendor"]),
        ];
        for (want, elems) in cases {
            let errs = binding(elems);
            assert!(errs.iter().any(|e| e.contains(want)), "{:?} did not refuse with '{}': {:?}", elems, want, errs);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — one firing row per context-binding and
    // variant refusal, and the well-formed pair passing
    #[test]
    fn every_context_and_variant_refusal_fires_on_its_own_shape() {
        let run = |context: &[(&str, &str)], variants: &[(&str, &str)]| {
            let map = |m: &[(&str, &str)]| Value::Keyed(m.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect());
            let mut v: Values = Values::new();
            v.insert("DELEGATION_KIT_AGENT_CONTEXT", (map(context), Origin::Tracked));
            v.insert("DELEGATION_KIT_AGENT_VARIANT", (map(variants), Origin::Tracked));
            validate(&v)
        };
        assert!(run(&[("Explore", "5m,200000"), ("a.b_c-d", "1h,1")], &[("b", "a")]).is_empty());
        type Map<'a> = &'a [(&'a str, &'a str)];
        let cases: &[(&str, Map, Map)] = &[
            ("key '-x' is not an agent type", &[("-x", "5m,1")], &[]),
            ("value '30m,1' is not", &[("a", "30m,1")], &[]),
            ("value '5m,0' is not", &[("a", "5m,0")], &[]),
            ("value '5m' is not", &[("a", "5m")], &[]),
            ("is not an agent type mapped to an agent type", &[], &[("b", "a b")]),
            ("names itself as its base", &[], &[("a", "a")]),
            ("names 'b', which is itself a variant", &[], &[("b", "a"), ("c", "b")]),
        ];
        for (want, context, variants) in cases {
            let errs = run(context, variants);
            assert!(errs.iter().any(|e| e.contains(want)), "{:?} {:?} did not refuse with '{}': {:?}", context, variants, want, errs);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — a description refuses a key naming no
    // variant, an empty value, a value a YAML plain scalar misreads and one the core schema reads as no
    // string, and a well-formed one passes
    #[test]
    fn every_variant_description_refusal_fires_on_its_own_shape() {
        let run = |descriptions: &[(&str, &str)]| {
            let map = |m: &[(&str, &str)]| Value::Keyed(m.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect());
            let mut v: Values = Values::new();
            v.insert("DELEGATION_KIT_AGENT_VARIANT", (map(&[("b", "a")]), Origin::Tracked));
            v.insert("DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION", (map(descriptions), Origin::Tracked));
            validate(&v)
        };
        assert!(run(&[("b", "A session that waits past the cache window — validate, close (see a.md).")]).is_empty());
        let cases: &[(&str, &[(&str, &str)])] = &[
            ("[c] names no DELEGATION_KIT_AGENT_VARIANT key", &[("c", "text")]),
            ("[b] is empty", &[("b", "")]),
            ("[b] is not a YAML plain scalar", &[("b", "a role: the long one")]),
            ("[b] is not a YAML plain scalar", &[("b", "a role #1")]),
            ("[b] is not a YAML plain scalar", &[("b", "a role:\tthe long one")]),
            ("[b] is not a YAML plain scalar", &[("b", "a role\t#1")]),
            ("[b] is not a YAML plain scalar", &[("b", "- a role")]),
            ("[b] is not a YAML plain scalar", &[("b", "a role:")]),
        ];
        for (want, descriptions) in cases {
            let errs = run(descriptions);
            assert!(errs.iter().any(|e| e.contains(want)), "{:?} did not refuse with '{}': {:?}", descriptions, want, errs);
        }
        for text in ["true", "False", "NULL", "~", "123", "+12", "0o17", "0x1F", "1.5", ".5", "1.", "1e3", "+2.5E-3", ".inf", "+.Inf", ".NaN"] {
            let errs = run(&[("b", text)]);
            assert!(errs.iter().any(|e| e.contains("is no string to YAML")), "'{}' was not refused: {:?}", text, errs);
        }
        for text in ["yes", "tRUE", "1.2.3", "1e", ".", "0x", "0b101", "12 roles", "nan", "infinite", "e5"] {
            assert!(run(&[("b", text)]).is_empty(), "'{}' is a string to the core schema", text);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the stall bound and the short-wait
    // window are each a non-negative integer, `0` among them
    #[test]
    fn the_stall_bound_and_the_wait_window_admit_only_a_non_negative_integer() {
        for knob in ["DELEGATION_KIT_STOP_STALL_AGE", "DELEGATION_KIT_STOP_WAIT_WINDOW"] {
            let run = |s: &str| {
                let mut v: Values = Values::new();
                v.insert(knob, (Value::Scalar(s.to_string()), Origin::Tracked));
                validate(&v)
            };
            for good in ["0", "600"] {
                assert!(run(good).is_empty(), "{}='{}' must pass", knob, good);
            }
            for bad in ["-1", "1.5", "", "10s"] {
                let errs = run(bad);
                assert!(
                    errs.len() == 1 && errs[0].contains(&format!("{} must be a non-negative integer", knob)),
                    "{}='{}' must refuse: {:?}",
                    knob,
                    bad,
                    errs
                );
            }
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the hand-off size is empty or a
    // positive integer the reader can hold
    #[test]
    fn the_hand_off_size_admits_empty_or_a_positive_integer() {
        let run = |s: &str| {
            let mut v: Values = Values::new();
            v.insert("DELEGATION_KIT_CONTEXT_HANDOFF", (Value::Scalar(s.to_string()), Origin::Tracked));
            validate(&v)
        };
        for good in ["", "1", "150000"] {
            assert!(run(good).is_empty(), "'{}' must pass", good);
        }
        for bad in ["0", "000", "-1", "1.5", "150k", "99999999999999999999999"] {
            let errs = run(bad);
            assert!(
                errs.len() == 1 && errs[0].contains("DELEGATION_KIT_CONTEXT_HANDOFF must be empty or a positive integer"),
                "'{}' must refuse: {:?}",
                bad,
                errs
            );
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the band count is a positive integer
    // the reader can hold, empty refused
    #[test]
    fn the_band_count_admits_only_a_positive_integer() {
        let run = |s: &str| {
            let mut v: Values = Values::new();
            v.insert("DELEGATION_KIT_CONTEXT_HANDOFF_BANDS", (Value::Scalar(s.to_string()), Origin::Tracked));
            validate(&v)
        };
        for good in ["1", "4", "10"] {
            assert!(run(good).is_empty(), "'{}' must pass", good);
        }
        for bad in ["0", "", "1.5", "-1", "four", "99999999999999999999999"] {
            let errs = run(bad);
            assert!(
                errs.len() == 1 && errs[0].contains("DELEGATION_KIT_CONTEXT_HANDOFF_BANDS must be a positive integer"),
                "'{}' must refuse: {:?}",
                bad,
                errs
            );
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the inflate cap is an integer from 1 to
    // 4095, no value turning it off
    #[test]
    fn the_inflate_cap_admits_only_its_range() {
        let run = |s: &str| {
            let mut v: Values = Values::new();
            v.insert("DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB", (Value::Scalar(s.to_string()), Origin::Tracked));
            validate(&v)
        };
        for good in ["1", "64", "4095"] {
            assert!(run(good).is_empty(), "'{}' must pass", good);
        }
        for bad in ["0", "4096", "", "-1", "+1", "1.5", "off", "99999999999999999999999"] {
            let errs = run(bad);
            assert!(
                errs.len() == 1 && errs[0].contains("DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB must be an integer from 1 to 4095"),
                "'{}' must refuse: {:?}",
                bad,
                errs
            );
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the stop-wait and empty-audit sets are
    // each their two members spelled exactly
    #[test]
    fn the_two_member_knobs_admit_only_their_members() {
        let sets: [(&'static str, [&str; 2], [&str; 4]); 2] = [
            ("DELEGATION_KIT_STOP_WAIT", ["refuse", "resume-wait"], ["off", "", "Refuse", "resume_wait"]),
            ("DELEGATION_KIT_FOREIGN_EMPTY_AUDIT", ["ok", "fail"], ["off", "", "OK", "refuse"]),
        ];
        for (knob, members, bads) in sets {
            let run = |s: &str| {
                let mut v: Values = Values::new();
                v.insert(knob, (Value::Scalar(s.to_string()), Origin::Tracked));
                validate(&v)
            };
            for m in members {
                assert!(run(m).is_empty(), "{}={}", knob, m);
            }
            let want = format!("{} must be {}|{}", knob, members[0], members[1]);
            for bad in bads {
                let errs = run(bad);
                assert!(errs.len() == 1 && errs[0].contains(&want), "{}='{}' must refuse: {:?}", knob, bad, errs);
            }
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — D5's and D8's switches and the clause-coverage switch
    // admit on and off spelled exactly
    #[test]
    fn the_rule_switches_admit_only_on_and_off() {
        for knob in ["DELEGATION_KIT_REQUIRE_TIER", "DELEGATION_KIT_REQUIRE_ROOT", "DELEGATION_KIT_CLAUSE_COVERAGE"] {
            let run = |s: &str| {
                let mut v: Values = Values::new();
                v.insert(knob, (Value::Scalar(s.to_string()), Origin::Tracked));
                validate(&v)
            };
            for m in ["on", "off"] {
                assert!(run(m).is_empty(), "{}={}", knob, m);
            }
            for bad in ["", "On", "yes", "true"] {
                let errs = run(bad);
                assert!(errs.len() == 1 && errs[0].contains(&format!("{} must be on|off", knob)), "{}='{}': {:?}", knob, bad, errs);
            }
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — D7's class admits its three members
    // spelled exactly
    #[test]
    fn the_brief_payload_class_admits_only_its_three_members() {
        let run = |s: &str| {
            let mut v: Values = Values::new();
            v.insert("DELEGATION_KIT_BRIEF_PAYLOAD", (Value::Scalar(s.to_string()), Origin::Tracked));
            validate(&v)
        };
        for m in ["off", "advise", "deny"] {
            assert!(run(m).is_empty(), "{}", m);
        }
        for bad in ["on", "", "Deny", "block"] {
            let errs = run(bad);
            assert!(errs.len() == 1 && errs[0].contains("must be off|advise|deny"), "'{}' must refuse: {:?}", bad, errs);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the adapter table's three refusals and
    // the timeout's positive-integer shape, each beside a passing row
    #[test]
    fn the_foreign_adapter_table_and_timeout_refuse_their_malformed_shapes() {
        let run = |elems: &[&str], timeout: &str| {
            let mut v: Values = Values::new();
            v.insert(
                "DELEGATION_KIT_FOREIGN_ADAPTERS",
                (Value::Indexed(elems.iter().map(|s| s.to_string()).collect()), Origin::Tracked),
            );
            v.insert("DELEGATION_KIT_FOREIGN_TIMEOUT", (Value::Scalar(timeout.to_string()), Origin::Tracked));
            validate(&v)
        };
        assert!(run(&["ad-1=prog", "ad-1=--flag=x", "ad-1=@PROMPT_FILE@"], "1800").is_empty());
        for bad in [&["noequals"][..], &["Ad=prog"], &["a_b=prog"], &["=prog"], &["ad="]] {
            assert_eq!(run(bad, "1800").len(), 1, "{:?} must refuse", bad);
        }
        for bad in ["0", "", "1.5", "-3"] {
            assert_eq!(run(&[], bad).len(), 1, "timeout '{}' must refuse", bad);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the resume and marker tables refuse a
    // form for an unconfigured adapter, a second marker for one adapter, and a form resuming by id
    // with no marker, each beside a passing table
    #[test]
    fn the_resume_and_marker_tables_refuse_their_broken_shapes() {
        let run = |resume: &[&str], markers: &[&str]| {
            let mut v: Values = Values::new();
            let mut put = |k: &'static str, e: &[&str]| {
                v.insert(k, (Value::Indexed(e.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
            };
            put("DELEGATION_KIT_FOREIGN_ADAPTERS", &["ad=prog", "ad=-"]);
            put("DELEGATION_KIT_FOREIGN_RESUME", resume);
            put("DELEGATION_KIT_FOREIGN_SESSION_MARKER", markers);
            validate(&v)
        };
        assert!(run(&["ad=prog", "ad=resume", "ad=@SESSION_ID@"], &["ad=session id:"]).is_empty());
        assert!(run(&["ad=prog", "ad=--last"], &[]).is_empty(), "a form resuming without an id needs no marker");
        let cases: &[(&str, &[&str], &[&str])] = &[
            ("which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure", &["other=prog"], &[]),
            ("more than one marker", &["ad=prog", "ad=@SESSION_ID@"], &["ad=a:", "ad=b:"]),
            ("gives it no marker", &["ad=prog", "ad=@SESSION_ID@"], &[]),
            ("is not '<adapter>=<word>'", &["ad="], &[]),
            ("is not '<adapter>=<marker>'", &[], &["Ad=x"]),
        ];
        for (want, resume, markers) in cases {
            let errs = run(resume, markers);
            assert_eq!(errs.len(), 1, "{:?} {:?}: {:?}", resume, markers, errs);
            assert!(errs[0].contains(want), "{:?} {:?} did not refuse with '{}': {:?}", resume, markers, want, errs);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the snapshot and producer tables refuse
    // an unconfigured adapter, a second snapshot for one adapter, a producer with no snapshot and a
    // malformed element, each beside a passing table; the keyed thresholds refuse a non-numeric value
    #[test]
    fn the_snapshot_and_producer_tables_refuse_their_broken_shapes() {
        let run = |usage: &[&str], cmd: &[&str], pct: &str| {
            let mut v: Values = Values::new();
            let mut put = |k: &'static str, e: &[&str]| {
                v.insert(k, (Value::Indexed(e.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
            };
            put("DELEGATION_KIT_FOREIGN_ADAPTERS", &["ad=prog", "two=prog"]);
            put("DELEGATION_KIT_FOREIGN_USAGE", usage);
            put("DELEGATION_KIT_FOREIGN_USAGE_CMD", cmd);
            v.insert("DELEGATION_KIT_FOREIGN_PAUSE_PCT", (Value::Scalar(pct.to_string()), Origin::Tracked));
            v.insert("DELEGATION_KIT_FOREIGN_PAUSE_PCT_LONG", (Value::Scalar("95".to_string()), Origin::Tracked));
            validate(&v)
        };
        assert!(run(&[], &[], "80").is_empty());
        assert!(
            run(&["ad=.tmp/u.txt", "two=.tmp/u.txt"], &["ad=prog", "ad=--out=@USAGE_FILE@"], "80.5").is_empty(),
            "two adapters on one account name one path"
        );
        let cases: &[(&str, &[&str], &[&str], &str)] = &[
            ("which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure", &["other=u.txt"], &[], "80"),
            ("more than one snapshot", &["ad=u.txt", "ad=v.txt"], &[], "80"),
            ("is not '<adapter>=<path>'", &["ad="], &[], "80"),
            ("is not '<adapter>=<path>'", &["noequals"], &[], "80"),
            ("which DELEGATION_KIT_FOREIGN_USAGE gives no snapshot", &["ad=u.txt"], &["two=prog", "two=x"], "80"),
            ("is not '<adapter>=<word>'", &["ad=u.txt"], &["ad="], "80"),
            ("DELEGATION_KIT_FOREIGN_PAUSE_PCT must be numeric", &[], &[], "high"),
        ];
        for (want, usage, cmd, pct) in cases {
            let errs = run(usage, cmd, pct);
            assert_eq!(errs.len(), 1, "{:?} {:?}: {:?}", usage, cmd, errs);
            assert!(errs[0].contains(want), "{:?} {:?} did not refuse with '{}': {:?}", usage, cmd, want, errs);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the spend extractor, post-turn,
    // outbound check and outbound list tables each refuse a malformed element and an unconfigured
    // adapter, beside a passing table
    #[test]
    fn the_consumer_command_tables_refuse_their_broken_shapes() {
        for (knob, what) in [
            ("DELEGATION_KIT_FOREIGN_SPEND_CMD", "word"),
            ("DELEGATION_KIT_FOREIGN_POST_TURN_CMD", "word"),
            ("DELEGATION_KIT_FOREIGN_OUTBOUND_CMD", "word"),
            ("DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS", "path"),
            ("DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS", "path"),
        ] {
            let run = |rows: &[&str]| {
                let mut v: Values = Values::new();
                let mut put = |k: &'static str, e: &[&str]| {
                    v.insert(k, (Value::Indexed(e.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
                };
                put("DELEGATION_KIT_FOREIGN_ADAPTERS", &["ad=prog"]);
                put(knob, rows);
                validate(&v)
            };
            assert!(run(&[]).is_empty());
            assert!(run(&["ad=prog", "ad=@RUN_DIR@/report.txt", "ad=@KEY@", "ad=@WORKSPACE@"]).is_empty());
            let unconfigured = format!("{} names adapter 'other', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure", knob);
            let malformed = format!("is not '<adapter>=<{}>'", what);
            let cases: &[(&str, &[&str])] = &[
                (&malformed, &["ad="]),
                (&malformed, &["noequals"]),
                (&unconfigured, &["other=prog", "other=x"]),
            ];
            for (want, rows) in cases {
                let errs = run(rows);
                assert_eq!(errs.len(), 1, "{} {:?}: {:?}", knob, rows, errs);
                assert!(errs[0].contains(want), "{} {:?} did not refuse with '{}': {:?}", knob, rows, want, errs);
            }
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — a public ref names a configured adapter
    // and splits at its last `:` into a repository and a ref under `refs/remotes/`, beside a passing
    // table
    #[test]
    fn the_public_ref_table_refuses_its_broken_shapes() {
        let run = |rows: &[&str]| {
            let mut v: Values = Values::new();
            v.insert("DELEGATION_KIT_FOREIGN_ADAPTERS", (Value::Indexed(vec!["ad=prog".to_string()]), Origin::Tracked));
            v.insert("DELEGATION_KIT_FOREIGN_OUTBOUND_REFS", (Value::Indexed(rows.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
            validate(&v)
        };
        assert!(run(&["ad=.:refs/remotes/origin/main", "ad=C:/pub:refs/remotes/up/main"]).is_empty());
        let shape = "is not '<repository>:<ref>' with a ref under refs/remotes/";
        let cases: &[(&str, &[&str])] = &[
            ("is not '<adapter>=<repository:ref>'", &["ad="]),
            (shape, &["ad=refs/remotes/origin/main"]),
            (shape, &["ad=:refs/remotes/origin/main"]),
            (shape, &["ad=.:refs/heads/main"]),
            (shape, &["ad=.:refs/remotes/"]),
            ("names adapter 'other', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure", &["other=.:refs/remotes/o/m"]),
        ];
        for (want, rows) in cases {
            let errs = run(rows);
            assert_eq!(errs.len(), 1, "{:?}: {:?}", rows, errs);
            assert!(errs[0].contains(want), "{:?} did not refuse with '{}': {:?}", rows, want, errs);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the harness table's refusals and the
    // two facts it holds together with the adapter forms, each beside a passing table; the roster
    // and the foreign rows reach the validator through their own knobs
    #[test]
    fn the_harness_table_and_the_class_tokens_are_held_together() {
        let run = |adapters: &[&str], resume: &[&str], harness: &[&str], rows: &[&str], roster: Option<&[&str]>| {
            let mut v: Values = Values::new();
            let mut put = |k: &'static str, e: &[&str]| {
                v.insert(k, (Value::Indexed(e.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
            };
            put("DELEGATION_KIT_FOREIGN_ADAPTERS", adapters);
            put("DELEGATION_KIT_FOREIGN_RESUME", resume);
            put("DELEGATION_KIT_FOREIGN_HARNESS", harness);
            put("DELEGATION_KIT_FOREIGN_TIER_MODEL", rows);
            if let Some(r) = roster {
                put("DELEGATION_KIT_TIER_CLASSES", r);
            }
            validate(&v)
        };
        let open: &[&str] = &["ad=prog", "ad=--model=@MODEL@", "ad=@EFFORT@", "plain=prog"];
        assert!(run(open, &["ad=prog", "ad=@EFFORT@"], &["ad=vend"], &["vend/judgment=g,deep"], None).is_empty());
        assert!(run(&["ad=prog", "ad=@MODEL@"], &[], &["ad=vend"], &[], None).is_empty(), "the effort token is optional");
        assert!(run(&["plain=prog"], &[], &[], &["vend/judgment=g"], None).is_empty(), "rows no adapter names pass");
        type Table<'a> = &'a [&'a str];
        let cases: &[(&str, Table, Table, Table, Table)] = &[
            ("is not '<adapter>=<harness>'", &["plain=prog"], &[], &["plain="], &[]),
            ("the harness 'Vend', outside [a-z0-9-]", open, &[], &["ad=Vend"], &[]),
            ("which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure", &["plain=prog"], &[], &["ad=vend"], &[]),
            ("more than one harness", open, &[], &["ad=vend", "ad=other"], &[]),
            ("form carries no @MODEL@", &["ad=prog", "ad=@EFFORT@"], &[], &["ad=vend"], &[]),
            ("DELEGATION_KIT_FOREIGN_ADAPTERS's form for adapter 'ad' carries @MODEL@ but", open, &[], &[], &[]),
            ("DELEGATION_KIT_FOREIGN_RESUME's form for adapter 'plain' carries @EFFORT@ but", open, &["plain=@EFFORT@"], &["ad=vend"], &[]),
            ("names class 'premium'", open, &[], &["ad=vend"], &["vend/premium=g"]),
        ];
        for (want, adapters, resume, harness, rows) in cases {
            let errs = run(adapters, resume, harness, rows, None);
            assert_eq!(errs.len(), 1, "{}: {:?}", want, errs);
            assert!(errs[0].contains(want), "did not refuse with '{}': {:?}", want, errs);
        }
        let own: &[&str] = &["expert", "trivial"];
        assert!(run(open, &[], &["ad=vend"], &["vend/expert=g"], Some(own)).is_empty());
        let errs = run(open, &[], &["ad=vend"], &["vend/judgment=g"], Some(own));
        assert!(errs.len() == 1 && errs[0].contains("not one of expert, trivial"), "{:?}", errs);
        let errs = run(&[], &[], &[], &[], Some(&["judgment", "judgment"]));
        assert!(errs.len() == 1 && errs[0].contains("names class 'judgment' twice"), "{:?}", errs);
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — the sandbox table's refusals and the
    // three facts it holds together with the adapter forms, each beside a passing table
    #[test]
    fn the_sandbox_table_and_the_sandbox_token_are_held_together() {
        let run = |adapters: &[&str], resume: &[&str], sandbox: &[&str]| {
            let mut v: Values = Values::new();
            let mut put = |k: &'static str, e: &[&str]| {
                v.insert(k, (Value::Indexed(e.iter().map(|s| s.to_string()).collect()), Origin::Tracked));
            };
            put("DELEGATION_KIT_FOREIGN_ADAPTERS", adapters);
            put("DELEGATION_KIT_FOREIGN_RESUME", resume);
            put("DELEGATION_KIT_FOREIGN_SANDBOX", sandbox);
            validate(&v)
        };
        let open: &[&str] = &["ad=prog", "ad=--sandbox", "ad=@SANDBOX@", "plain=prog", "plain=read-only"];
        let back: &[&str] = &["ad=prog", "ad=mode=@SANDBOX@"];
        let table: &[&str] = &["ad/audit=read-only", "ad/sweep=workspace-write", "ad/wide=a=b"];
        assert!(run(open, back, table).is_empty());
        assert!(run(open, &[], table).is_empty(), "a one-shot adapter has no resume form to hold");
        assert!(run(&["plain=prog"], &["plain=prog"], &[]).is_empty(), "no element, no token");
        type Table<'a> = &'a [&'a str];
        let cases: &[(&str, Table, Table, Table)] = &[
            ("is not '<adapter>/<policy>=<word>'", open, back, &["ad/audit=x", "ad/sweep=y", "noequals"]),
            ("keys 'ad', not '<adapter>/<policy>'", open, back, &["ad/audit=x", "ad=y"]),
            ("keys 'ad/Wide', not '<adapter>/<policy>'", open, back, &["ad/audit=x", "ad/Wide=y"]),
            ("keys 'ad/-', not '<adapter>/<policy>'", open, back, &["ad/audit=x", "ad/-=y"]),
            ("has an empty word", open, back, &["ad/audit="]),
            ("carries whitespace in its word", open, back, &["ad/audit=read only"]),
            ("binds the word '-'", open, back, &["ad/audit=-"]),
            ("binds 'ad/audit' twice", open, back, &["ad/audit=x", "ad/audit=y"]),
            ("names adapter 'other', which DELEGATION_KIT_FOREIGN_ADAPTERS does not configure", open, back, &["ad/audit=x", "other/audit=y"]),
            ("binds adapter 'plain', whose DELEGATION_KIT_FOREIGN_ADAPTERS form carries no @SANDBOX@", open, back, &["ad/audit=x", "plain/audit=y"]),
            ("DELEGATION_KIT_FOREIGN_ADAPTERS's form for adapter 'ad' carries @SANDBOX@ but DELEGATION_KIT_FOREIGN_SANDBOX binds it no policy", open, back, &[]),
            ("DELEGATION_KIT_FOREIGN_RESUME's form for adapter 'plain' carries @SANDBOX@ but", open, &["ad=mode=@SANDBOX@", "plain=@SANDBOX@"], table),
            ("form for adapter 'ad' carries @SANDBOX@ but its DELEGATION_KIT_FOREIGN_RESUME form does not", open, &["ad=prog", "ad=--sandbox=read-only"], table),
        ];
        for (want, adapters, resume, sandbox) in cases {
            let errs = run(adapters, resume, sandbox);
            assert_eq!(errs.len(), 1, "{}: {:?}", want, errs);
            assert!(errs[0].contains(want), "did not refuse with '{}': {:?}", want, errs);
        }
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — a binding refusing on several findings
    // reports every one; three aliases, one alias bound to two classes, and an alias beside an exact
    // id all pass
    #[test]
    fn a_well_formed_binding_passes_and_a_broken_one_reports_every_finding() {
        assert!(binding(&["judgment=big", "routing=big", "mechanical=small"]).is_empty());
        assert!(binding(&["judgment=vendor-big-5-5", "mechanical=small"]).is_empty());
        assert!(binding(&[]).is_empty());
        let errs = binding(&["judgment", "premium=x", "mechanical=inherit"]);
        assert_eq!(errs.len(), 3, "{:?}", errs);
    }
}
