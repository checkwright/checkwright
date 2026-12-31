// spec: queue-kit/SPEC.md §Layout and configuration — queue-kit's static knob table and validator
use super::gate_sdk::is_positive as positive;
use super::{indexed, scalar, Kit, Resolve, Row, Shape, Value, Values, NO_PATH};

fn queue_file(resolve: Resolve) -> Result<Value, String> {
    resolve("GATE_SDK_QUEUE_FILE").map(|(v, _)| v)
}

pub const REQUIRED_SECTIONS: &[&str] = &["Iteration:", "Lessons Learned"];
pub const ACTIVE_SECTIONS: &[&str] = &["New Features", "Technical Debt"];
pub const DEFERRED_SECTION: &str = "Deferred";
pub const DONE_SECTION: &str = "Done";

// spec: installer/SPEC.md §What init seeds — the required set at every default, composed by the
// reader's own rule, so the skeleton carries each heading the section floor demands
pub fn default_required_set() -> Vec<String> {
    let knob: Vec<String> = REQUIRED_SECTIONS.iter().map(|s| s.to_string()).collect();
    let mut named: Vec<&str> = ACTIVE_SECTIONS.to_vec();
    named.extend([DEFERRED_SECTION, DONE_SECTION]);
    crate::queue::compose_required(&knob, &named)
}

pub const KIT: Kit = Kit {
    root: "queue-kit",
    rows: &[
        Row::derived("QUEUE_KIT_QUEUE_FILE", Shape::Scalar, queue_file, &["GATE_SDK_QUEUE_FILE"]).at_root().input(),
        Row::indexed("QUEUE_KIT_ACTIVE_SECTIONS", ACTIVE_SECTIONS),
        Row::scalar("QUEUE_KIT_DEFERRED_SECTION", DEFERRED_SECTION),
        Row::scalar("QUEUE_KIT_ICEBOX_SECTION", ""),
        Row::scalar("QUEUE_KIT_DONE_SECTION", DONE_SECTION),
        Row::scalar("QUEUE_KIT_WRAP_BUDGET", "100"),
        Row::scalar("QUEUE_KIT_ENTRY_CAP", "4300cp"),
        Row::scalar("QUEUE_KIT_ENTRY_CREDIT_MAX", "2150cp"),
        Row::scalar("QUEUE_KIT_ICEBOX_AGE_DAYS", "30"),
        Row::scalar("QUEUE_KIT_SLUG_MAX", "30"),
        Row::indexed("QUEUE_KIT_REQUIRED_SECTIONS", REQUIRED_SECTIONS),
        Row::indexed("QUEUE_KIT_PROSE_LEADS", &["Protocol:"]),
        Row::indexed(
            "QUEUE_KIT_PLACEHOLDER_TOKENS",
            &["none", "n/a", "n-a", "nil", "tbd", "nothing", "empty", "-", "—"],
        )
        .silent(NO_PATH),
        Row::indexed("QUEUE_KIT_PROSE_SURFACE_GLOBS", &[]).corpus(),
        Row::indexed("QUEUE_KIT_CITATION_SURFACE_GLOBS", &[]).corpus(),
        Row::scalar(
            "QUEUE_KIT_PRECONDITION_REGEX",
            "(^|[^a-z])(revisit when|once [^.]*(lands|ships|is (done|ready|merged))|gated on|contingent on|waiting on|pending [a-z]|blocked on)",
        ),
        Row::scalar(
            "QUEUE_KIT_PRECONDITION_PAST_REGEX",
            "(once|when|after)[^.,;]*(landed|shipped|merged|resolved|completed|was [a-z]+ed)",
        ),
        Row::indexed("QUEUE_KIT_LESSON_TAGS", &[]),
        Row::keyed("QUEUE_KIT_LESSON_SINKS", &[]),
        Row::scalar("QUEUE_KIT_ATTEND_CAP", "3"),
        Row::indexed("QUEUE_KIT_HORIZONS", &[]),
        Row::indexed("QUEUE_KIT_TRACKS", &[]),
        Row::scalar("QUEUE_KIT_ROADMAP_FILE", "").at_root().reader_refuses(),
        Row::scalar("QUEUE_KIT_ROADMAP_MARKER", "roadmap"),
        Row::indexed("QUEUE_KIT_RELEASE_TAGS", &["*"]),
        Row::indexed("QUEUE_KIT_OUTCOME_KINDS", &["oracle", "measurement", "consultation", "acceptance"]),
    ],
    validate: Some(("queue config", validate)),
    open_family: false,
    families: &[],
    retired: &[("QUEUE_KIT_ENTRY_LINE_CAP", "QUEUE_KIT_ENTRY_CAP")],
    removed: &[],
    env_only: &[],
};

// spec: queue-kit/SPEC.md §Layout and configuration — a broken grammar gates nothing: emptiness,
// positive integers, the icebox apart from the deferred section, no section name ending in `:`,
// and the roadmap vocabulary as a pair
fn validate(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let empty_list = |n: &str| indexed(v, n).is_some_and(|e| e.is_empty());
    let empty = |n: &str| scalar(v, n).is_some_and(str::is_empty);
    if empty_list("QUEUE_KIT_ACTIVE_SECTIONS") {
        errs.push("QUEUE_KIT_ACTIVE_SECTIONS is empty".to_string());
    }
    if empty_list("QUEUE_KIT_RELEASE_TAGS") {
        errs.push("QUEUE_KIT_RELEASE_TAGS is empty — no release tag could be named".to_string());
    }
    for n in ["QUEUE_KIT_DEFERRED_SECTION", "QUEUE_KIT_DONE_SECTION"] {
        if empty(n) {
            errs.push(format!("{} is empty", n));
        }
    }
    for n in [
        "QUEUE_KIT_WRAP_BUDGET",
        "QUEUE_KIT_ATTEND_CAP",
        "QUEUE_KIT_ICEBOX_AGE_DAYS",
    ] {
        if let Some(s) = scalar(v, n) {
            if !positive(s) {
                errs.push(format!("{} must be a positive integer (got '{}')", n, s));
            }
        }
    }
    for n in ["QUEUE_KIT_ENTRY_CAP", "QUEUE_KIT_ENTRY_CREDIT_MAX"] {
        if let Some(Err(e)) = scalar(v, n).map(crate::queue::parse_size) {
            errs.push(format!("{} must be <n>cp, <n>lines or off: {}", n, e));
        }
    }
    if let Some(s) = scalar(v, "QUEUE_KIT_SLUG_MAX") {
        if s != "off" && !positive(s) {
            errs.push(format!("QUEUE_KIT_SLUG_MAX must be a positive integer or off (got '{}')", s));
        }
    }
    if scalar(v, "QUEUE_KIT_ICEBOX_SECTION") == scalar(v, "QUEUE_KIT_DEFERRED_SECTION") {
        errs.push("QUEUE_KIT_ICEBOX_SECTION must not name the deferred section".to_string());
    }
    let active = indexed(v, "QUEUE_KIT_ACTIVE_SECTIONS").unwrap_or(&[]).iter().map(|s| ("QUEUE_KIT_ACTIVE_SECTIONS", s.as_str()));
    let single = ["QUEUE_KIT_DEFERRED_SECTION", "QUEUE_KIT_ICEBOX_SECTION", "QUEUE_KIT_DONE_SECTION"]
        .into_iter()
        .filter_map(|n| scalar(v, n).map(|s| (n, s)));
    for (n, s) in active.chain(single).filter(|(_, s)| s.ends_with(':')) {
        errs.push(format!(
            "{} names '{}', ending in ':', the required list's prefix mark — a section knob names one exact heading",
            n, s
        ));
    }
    for n in ["QUEUE_KIT_PRECONDITION_REGEX", "QUEUE_KIT_PRECONDITION_PAST_REGEX"] {
        if empty(n) {
            errs.push(format!("{} is empty", n));
        }
    }
    if empty("QUEUE_KIT_ROADMAP_MARKER") {
        errs.push("QUEUE_KIT_ROADMAP_MARKER is empty".to_string());
    }
    let (h, t) = (empty_list("QUEUE_KIT_HORIZONS"), empty_list("QUEUE_KIT_TRACKS"));
    if !h && t {
        errs.push("QUEUE_KIT_HORIZONS is set but QUEUE_KIT_TRACKS is empty — the roadmap vocabulary is configured as a pair".to_string());
    }
    if h && !t {
        errs.push("QUEUE_KIT_TRACKS is set but QUEUE_KIT_HORIZONS is empty — the roadmap vocabulary is configured as a pair".to_string());
    }
    errs
}
