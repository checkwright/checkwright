// spec: canon-kit/SPEC.md §Layout and configuration — canon-kit's static knob table and validator
use super::gate_sdk::{digits, is_positive as positive};
use super::{indexed, keyed, scalar, unpack_keyed, Kit, Packing, Resolve, Row, Shape, Value, Values, COMPARED, NO_PATH, WRITTEN};

// spec: canon-kit/SPEC.md §Layout and configuration — `CANON_KIT_EMBED_LANGS`' element packing
const EMBED_LANGS_PACKING: Packing = Packing {
    sep: '|',
    fields: &[("kind", None), ("fence-langs", Some(',')), ("file-globs", Some(','))],
    head: None,
};

// spec: canon-kit/SPEC.md §Layout and configuration — `CANON_KIT_LINE_WIDTH`' element packing, its
// glob the field a `couples=` token addresses
const LINE_WIDTH_PACKING: Packing = Packing { sep: ' ', fields: &[("width", None), ("glob", None)], head: None };

// spec: canon-kit/SPEC.md §check-docs-restatement-parity — a page path keys its source path, the
// field a `couples=` token addresses
const RESTATEMENT_SOURCES_PACKING: Packing = Packing { sep: '=', fields: &[("page", None), ("source", None)], head: None };

// spec: canon-kit/SPEC.md §Layout and configuration — a rule family keys its own glob set on one
// side, the field a `couples=` token addresses
const RULE_ID_FAMILY_GLOBS_PACKING: Packing = Packing { sep: '=', fields: &[("family", None), ("globs", Some(','))], head: None };

fn queue_file(resolve: Resolve) -> Result<Value, String> {
    resolve("GATE_SDK_QUEUE_FILE").map(|(v, _)| v)
}

fn task_lookup_cmd(resolve: Resolve) -> Result<Value, String> {
    resolve("GATE_SDK_TASK_LOOKUP_CMD").map(|(v, _)| v)
}

fn task_lookup_timeout(resolve: Resolve) -> Result<Value, String> {
    resolve("GATE_SDK_TASK_LOOKUP_TIMEOUT").map(|(v, _)| v)
}

pub const KIT: Kit = Kit {
    root: "canon-kit",
    rows: &[
        Row::scalar("CANON_KIT_SPEC_NAME", "SPEC.md"),
        Row::scalar("CANON_KIT_AMENDMENT_GLOB", "SPEC-*.md").corpus(),
        Row::derived("CANON_KIT_QUEUE_FILE", Shape::Scalar, queue_file, &["GATE_SDK_QUEUE_FILE"]).at_root().reported(),
        Row::derived("CANON_KIT_TASK_LOOKUP_CMD", Shape::Indexed, task_lookup_cmd, &["GATE_SDK_TASK_LOOKUP_CMD"]).command(),
        Row::derived("CANON_KIT_TASK_LOOKUP_TIMEOUT", Shape::Scalar, task_lookup_timeout, &["GATE_SDK_TASK_LOOKUP_TIMEOUT"]),
        Row::indexed("CANON_KIT_SCAFFOLD_ITEM_CMD", &[]).command(),
        Row::scalar("CANON_KIT_SUPERSESSION_FILE", "").at_root().reader_refuses(),
        Row::indexed("CANON_KIT_SUPERSESSION_PROBE_CMD", &[]).command(),
        Row::scalar("CANON_KIT_SUPERSESSION_PROBE_TIMEOUT", "10"),
        Row::indexed("CANON_KIT_DEPRECATION_MARKERS", &[]),
        Row::indexed("CANON_KIT_FEATURE_SECTIONS", &["New Features"]),
        Row::indexed("CANON_KIT_ACTIVE_SECTIONS", &["New Features", "Technical Debt"]),
        Row::scalar("CANON_KIT_DEFERRED_SECTION", "Deferred"),
        Row::scalar("CANON_KIT_ICEBOX_SECTION", ""),
        Row::scalar("CANON_KIT_DOD_HEADING", "Definition of Done"),
        Row::scalar("CANON_KIT_DOD_MODE", "exactly-one"),
        Row::scalar("CANON_KIT_SCAN_KIT_ROOTS", "0").silent(NO_PATH),
        Row::indexed(
            "CANON_KIT_BANNED_HEADINGS",
            &["Directory Structure", "Public API", "Cargo.toml Dependencies"],
        ),
        Row::scalar("CANON_KIT_DERIVABLE_DENSITY", "60"),
        Row::scalar("CANON_KIT_DERIVABLE_POINTER_REGEX", "pub-index|proto-index"),
        Row::scalar("CANON_KIT_EMBED_THRESHOLD", "0.70"),
        Row::scalar("CANON_KIT_EMBED_MINLINES", "8"),
        Row::indexed(
            "CANON_KIT_EMBED_LANGS",
            &[
                "rs|rust,rs|*.rs",
                "toml|toml|*.toml",
                "sql|sql|*.sql",
                "sh|bash,sh|*.sh",
                "yaml|yaml,yml|*.yaml,*.yml",
                "ts|typescript,ts,tsx|*.ts,*.tsx",
                "rego|rego|*.rego",
                "proto|proto,protobuf|*.proto",
                "dockerfile|dockerfile|Dockerfile",
            ],
        )
        .packed(&EMBED_LANGS_PACKING)
        .in_field("file-globs")
        .corpus(),
        Row::indexed("CANON_KIT_EMBED_ILLUSTRATIVE", &["json"]),
        Row::scalar("CANON_KIT_EMBED_WIRE_KIND", "proto"),
        Row::scalar("CANON_KIT_GLOSSARY_FILE", "GLOSSARY.md").reader_refuses(),
        Row::scalar("CANON_KIT_GLOSSARY_TERM_SECTION", "Quick reference"),
        Row::indexed("CANON_KIT_DUP_SURFACES", &["VISION.md"]).input(),
        Row::indexed("CANON_KIT_MDREF_EXCLUDE", &[]).exempts(),
        Row::indexed("CANON_KIT_UNWRAP_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_UNWRAP_EXCLUDE", &[]).exempts(),
        Row::indexed("CANON_KIT_UNWRAP_DECLARATION_LEADS", &[]),
        Row::indexed("CANON_KIT_LINE_WIDTH", &[]).packed(&LINE_WIDTH_PACKING).in_field("glob").corpus(),
        Row::indexed("CANON_KIT_LINE_WIDTH_EXCLUDE", &[]).exempts_by("`line-width-exempt: <reason>`"),
        Row::indexed("CANON_KIT_RESTATEMENT_PAGES", &[]).corpus(),
        Row::keyed("CANON_KIT_RESTATEMENT_SOURCES", &[]).packed(&RESTATEMENT_SOURCES_PACKING).in_field("source").corpus(),
        Row::indexed("CANON_KIT_RESTATEMENT_PATTERN_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_RESTATEMENT_PATTERNS", &[]),
        Row::indexed("CANON_KIT_ENFORCEMENT_CATALOGS", &[]).reader_refuses(),
        Row::indexed("CANON_KIT_PAGE_REPEAT_PAGES", &[]).corpus(),
        Row::scalar("CANON_KIT_PAGE_REPEAT_MIN_WORDS", "8"),
        Row::indexed("CANON_KIT_PAGE_REPEAT_CHROME", &[]).corpus(),
        Row::indexed("CANON_KIT_PAGE_LENGTH_PAGES", &[]).corpus(),
        Row::indexed("CANON_KIT_PAGE_LENGTH_EXCLUDE", &[]).exempts(),
        Row::scalar("CANON_KIT_PAGE_LENGTH_MAX_WORDS", "off"),
        Row::scalar("CANON_KIT_PAGE_LENGTH_CEILING_FILE", "").reader_refuses(),
        Row::scalar("CANON_KIT_PAGE_LENGTH_STALE_EXCLUDE", "off"),
        Row::indexed("CANON_KIT_DUPLICATE_TEXT_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_DUPLICATE_TEXT_EXCLUDE", &[]).exempts_by("`duplicate-text-exempt: <reason>`"),
        Row::scalar("CANON_KIT_DUPLICATE_TEXT_MIN_WORDS", "12"),
        Row::scalar("CANON_KIT_DUPLICATE_TEXT_WITHIN_FILE", "off").silent(NO_PATH),
        Row::indexed("CANON_KIT_COMMAND_LIVENESS_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_COMMAND_LIVENESS_EXCLUDE", &[]).exempts_by("`command-liveness-exempt: <reason>`"),
        Row::scalar("CANON_KIT_COMMAND_LIVENESS_VERBS_FILE", "").reader_refuses(),
        Row::indexed("CANON_KIT_COMMAND_LIVENESS_VERBS_CMD", &[]).command(),
        Row::scalar("CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT", "10"),
        Row::scalar("CANON_KIT_COMMAND_LIVENESS_PATH", "off").silent(NO_PATH),
        Row::scalar("CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS", "").words().reader_refuses(),
        Row::scalar("CANON_KIT_COMMAND_LIVENESS_FLAGS", "off"),
        Row::scalar("CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT", "").silent(NO_PATH),
        Row::indexed("CANON_KIT_CITATION_LINK_PAGES", &[]).corpus(),
        Row::indexed("CANON_KIT_FENCE_PASTE_PAGES", &[]).corpus(),
        Row::indexed("CANON_KIT_PROCEDURE_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_PROCEDURE_HEADINGS", &[]),
        Row::scalar("CANON_KIT_PROCEDURE_STEPS_MAX", "2"),
        Row::indexed("CANON_KIT_TASK_LIST_GLOBS", &[]).corpus(),
        Row::keyed("CANON_KIT_TASK_LABEL_CITES", &[]),
        Row::keyed("CANON_KIT_TASK_LABEL_DEFINES", &[]),
        Row::indexed("CANON_KIT_RULE_ID_DECLARE_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_RULE_ID_SPEC_GLOBS", &[]).corpus(),
        Row::keyed("CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS", &[]).packed(&RULE_ID_FAMILY_GLOBS_PACKING).in_field("globs").corpus(),
        Row::keyed("CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS", &[]).packed(&RULE_ID_FAMILY_GLOBS_PACKING).in_field("globs").corpus(),
        Row::keyed("CANON_KIT_RULE_ID_DECLARES", &[]),
        Row::keyed("CANON_KIT_RULE_ID_CITES", &[]),
        Row::scalar("CANON_KIT_RULE_ID_HOMES", "one"),
        Row::indexed("CANON_KIT_REACH_ROOTS", &[]).corpus(),
        Row::indexed("CANON_KIT_REACH_GLOBS", &[]).corpus(),
        Row::scalar("CANON_KIT_REACH_EDGES", REACH_EDGES).words(),
        Row::scalar("CANON_KIT_DELTA_PATH", "").silent(NO_PATH),
        Row::scalar("CANON_KIT_DELTA_BASE_DIR", "").reported(),
        Row::scalar("CANON_KIT_DELTA_BASE_ITEM", ""),
        Row::keyed("CANON_KIT_DELTA_PRESENT", &[]),
        Row::keyed("CANON_KIT_DELTA_ABSENT", &[]),
        Row::keyed("CANON_KIT_DELTA_ITEM", &[]),
        Row::indexed("CANON_KIT_DELTA_BASE_REQUIRED", &[]),
        Row::indexed(
            "CANON_KIT_FENCE_PROGRAMS",
            &[
                "awk", "basename", "bash", "cat", "chmod", "cmp", "cp", "cut", "date", "diff",
                "dirname", "env", "expr", "find", "git", "grep", "head", "ln", "ls", "mkdir",
                "mktemp", "mv", "nohup", "od", "paste", "rm", "rmdir", "sed", "sh", "sleep",
                "sort", "tail", "tar", "tee", "touch", "tr", "uname", "uniq", "wc", "xargs",
            ],
        ),
        Row::indexed("CANON_KIT_FENCE_PROGRAMS_EXTRA", &[]),
        Row::indexed("CANON_KIT_FENCE_RUN_PROGRAMS", &["git"]),
        Row::indexed("CANON_KIT_RETIRED_SPELLING_EXCLUDE", &[]).exempts_by("`supersession-exempt: <reason>`, for check-supersession's spelling kind alone"),
        Row::scalar("CANON_KIT_LINK_ROOT", "docs").input(),
        Row::scalar("CANON_KIT_LINK_OFFROOT", "blob"),
        Row::scalar("CANON_KIT_MIRROR_ROOT", "docs").silent(WRITTEN),
        Row::scalar("CANON_KIT_MIRROR_SPECS", "on"),
        Row::scalar("CANON_KIT_DOCS_BLOB_REF", "master"),
        Row::indexed("CANON_KIT_MANIFEST_FILES", &[]).corpus(),
        Row::indexed("CANON_KIT_PROSE_SURFACE_GLOBS", &[]).corpus(),
        Row::scalar("CANON_KIT_KNOB_CITATION_REACH", "100"),
        Row::scalar("CANON_KIT_KNOB_CITATION_LITERAL_SPAN", "24"),
        Row::scalar("CANON_KIT_DEFAULT_COUPLING_WINDOW", "400"),
        Row::indexed(
            "CANON_KIT_TEMPORAL_MARKERS",
            &[
                "previously",
                "formerly",
                "renamed from",
                "no longer",
                "used to be",
                "was (retired|removed|renamed|replaced)",
            ],
        ),
        Row::indexed("CANON_KIT_TEMPORAL_MARKERS_EXTRA", &[]),
        Row::indexed(
            "CANON_KIT_PENDENCY_PENDING",
            &[
                "waits on {}",
                "wait on {}",
                "waiting on {}",
                "lands after {}",
                "land after {}",
                "blocked by {}",
                "until {} lands",
                "once {} lands",
                "{} does not exist yet",
                "{} is not yet",
                "{} has not landed",
            ],
        ),
        Row::indexed("CANON_KIT_PENDENCY_PENDING_EXTRA", &[]),
        Row::indexed(
            "CANON_KIT_PENDENCY_LANDED",
            &[
                "implemented by {}",
                "built by {}",
                "delivered by {}",
                "{} landed",
                "{} has landed",
                "{} ships",
                "{} shipped",
            ],
        ),
        Row::indexed("CANON_KIT_PENDENCY_LANDED_EXTRA", &[]),
        Row::indexed("CANON_KIT_TEMPORAL_EXEMPT_SECTIONS", &[]),
        Row::indexed("CANON_KIT_TEMPORAL_EXEMPT_PATHS", &[]).exempts_by("`manifest-temporal-exempt: <reason>`"),
        Row::indexed(
            "CANON_KIT_SEAM_AUTHORITY_MARKERS",
            &[
                "operator( |-)(ruled|ruling|direction|directed|decided|ratified|approved|chose)",
                "lead,[ ]",
                "own-authority",
                "ruled",
                "ratified",
                "consult",
            ],
        ),
        Row::indexed("CANON_KIT_SEAM_AUTHORITY_MARKERS_EXTRA", &[]),
        Row::indexed("CANON_KIT_SEAM_AGENT_FILES", &["CLAUDE.md"]).silent(COMPARED),
        Row::indexed("CANON_KIT_SEAM_PRIVATE_SURFACES", &[]).silent(COMPARED),
        Row::scalar("CANON_KIT_SEAM_SLUG_MIN_LEN", "12"),
        Row::indexed(crate::gates::provenance_seam::HEX_ALLOW, &[]),
        Row::indexed("CANON_KIT_SEAM_SURFACE_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_SEAM_COMPLETE_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_SEAM_COMPLETE_EXCLUDE", &[]).exempts(),
        Row::indexed(
            "CANON_KIT_COUNT_COLLECTIONS",
            &["gates", "meta-gates", "checks", "kits", "stages", "rules", "KPIs"],
        ),
        Row::indexed("CANON_KIT_COUNT_COLLECTIONS_EXTRA", &[]),
        Row::indexed("CANON_KIT_COUNT_ALLOWED_PHRASES", &[]),
        Row::scalar("CANON_KIT_COUNT_WEDGE_WORDS", "2"),
        Row::indexed("CANON_KIT_ENUM_SETS_CMD", &[]).command(),
        Row::indexed("CANON_KIT_INSTALL_TRANSPORTS_CMD", &[]).command(),
        Row::scalar("CANON_KIT_INSTALL_SECTION_RE", ""),
        Row::indexed("CANON_KIT_INSTALL_CLAIM_EXCLUDE", &[]).exempts(),
        Row::indexed("CANON_KIT_PAYLOAD_CLAIMS_CMD", &[]).command(),
        Row::indexed("CANON_KIT_PAYLOAD_CLAIM_EXCLUDE", &[]).exempts(),
        Row::indexed("CANON_KIT_MEASURED_CLAIMS_CMD", &[]).command(),
        Row::indexed("CANON_KIT_MEASURED_SURFACE_GLOBS", &[]).corpus(),
        Row::scalar("CANON_KIT_MEASURED_SPAN", "paragraph"),
        Row::indexed("CANON_KIT_CLAIM_CLASSES_CMD", &[]).command(),
        Row::indexed("CANON_KIT_COMMENT_MACHINE", &[]),
        Row::indexed("CANON_KIT_COMMENT_REASON", &[]),
        Row::indexed("CANON_KIT_COMMENT_SURFACE", &[]).corpus(),
        Row::indexed("CANON_KIT_TODO_TASK_SURFACE", &[]).corpus(),
        Row::indexed("CANON_KIT_DEPRECATION_SURFACE", &[]).corpus(),
        Row::indexed("CANON_KIT_SPEC_POINTER_SURFACE", &[]).corpus(),
        Row::scalar("CANON_KIT_COMMENT_ACTIONS", "off"),
        Row::indexed("CANON_KIT_COMMENT_POSITIONAL", &[]),
        Row::indexed("CANON_KIT_COMMENT_WHITELIST", &[]).exempts(),
        Row::scalar("CANON_KIT_COMMENT_RUN_CAP", "3"),
        Row::scalar("CANON_KIT_SPEC_POINTER_TITLE_ONCE", "off"),
        Row::indexed(crate::gates::spec_pointer::EXTERNAL, &[]),
        Row::indexed("CANON_KIT_PROSE_TELL_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_PROSE_TELL_ABSENCE_GLOBS", &[]).corpus(),
        Row::indexed("CANON_KIT_PROSE_TELL_ABSENCE_TOKENS", &["none", "n/a", "nothing", "-", "—"]).silent(NO_PATH),
        Row::indexed("CANON_KIT_PROSE_TELL_ABSENCE_TOKENS_EXTRA", &[]),
        Row::indexed(
            "CANON_KIT_PROSE_TELL_ABSENCE_OPENERS",
            &["none", "nothing", "there is no", "there are no", "not applicable", "n/a", "no …"],
        )
        .silent(NO_PATH),
        Row::indexed("CANON_KIT_PROSE_TELL_ABSENCE_OPENERS_EXTRA", &[]),
        Row::scalar("CANON_KIT_PROSE_TELL_EMDASH_MAX", "2"),
        Row::scalar("CANON_KIT_PROSE_TELL_CONTRAST_MAX", "1"),
        Row::scalar("CANON_KIT_PROSE_TELL_RHYTHM_MIN_SENTENCES", "4"),
        Row::scalar("CANON_KIT_PROSE_TELL_RHYTHM_CV_MIN", "0.25"),
        Row::scalar("CANON_KIT_PROSE_TELL_TRICOLON_MAX", "2"),
        Row::scalar("CANON_KIT_PROSE_TELL_TRICOLON_PER_WORDS", "off"),
        Row::scalar("CANON_KIT_PROSE_TELL_ABBR_MIN_LEN", "3"),
        Row::indexed(
            "CANON_KIT_PROSE_TELL_PHRASES",
            &[
                "It's worth noting",
                "It is worth noting",
                "It's important to note",
                "That said",
                "Needless to say",
                "It goes without saying",
            ],
        ),
        Row::indexed("CANON_KIT_PROSE_TELL_PHRASES_EXTRA", &[]),
        Row::indexed(
            "CANON_KIT_PROSE_TELL_ABBR_ALLOW",
            &["API", "CLI", "URL", "HTML", "CSS", "JSON", "YAML", "CI", "SDK", "SSO", "DNS", "HTTPS"],
        ),
        Row::indexed("CANON_KIT_PROSE_TELL_ABBR_ALLOW_EXTRA", &[]),
        Row::indexed("CANON_KIT_PROSE_BOUND_GLOBS", &[]).corpus(),
        Row::scalar("CANON_KIT_PROSE_BOUND_SENTENCE_MAX", "45"),
        Row::scalar("CANON_KIT_PROSE_BOUND_PARAGRAPH_MAX", "200"),
        Row::scalar("CANON_KIT_PROSE_BOUND_REPEAT_WORDS", "6"),
        Row::scalar("CANON_KIT_PROSE_BOUND_REPEAT_MIN", "3"),
        Row::scalar("CANON_KIT_PROSE_BOUND_SECTION_MAX", "off"),
        Row::scalar("CANON_KIT_PROSE_BOUND_CEILING_FILE", "").reader_refuses(),
    ],
    validate: Some(("spec config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    removed: &[],
    env_only: &[],
};

// spec: canon-kit/SPEC.md §Layout and configuration — `^0?\.[0-9]+$|^1(\.0+)?$`
fn fraction(v: &str) -> bool {
    let zero = v.strip_prefix('0').unwrap_or(v);
    if let Some(d) = zero.strip_prefix('.') {
        return digits(d);
    }
    match v.strip_prefix('1') {
        Some("") => true,
        Some(rest) => rest.strip_prefix('.').is_some_and(|z| !z.is_empty() && z.bytes().all(|b| b == b'0')),
        None => false,
    }
}

// spec: canon-kit/SPEC.md §Layout and configuration — a non-negative decimal, `^[0-9]+$|^[0-9]*\.[0-9]+$`:
// unlike `fraction`, unbounded above one, since a coefficient of variation may exceed it
fn decimal(v: &str) -> bool {
    match v.split_once('.') {
        Some((int, frac)) => (int.is_empty() || digits(int)) && digits(frac),
        None => digits(v),
    }
}

// spec: canon-kit/SPEC.md §Layout and configuration — an integer of at least two: a coefficient of
// variation over one sentence is zero by construction, so a floor of one would red every
// one-sentence paragraph
fn min_sentences(v: &str) -> bool {
    digits(v) && v.parse::<u64>().is_ok_and(|n| n >= 2)
}

// spec: canon-kit/SPEC.md §Layout and configuration — at one letter every capital is an
// abbreviation, so the floor is two
fn abbr_min_len(v: &str) -> bool {
    v == "off" || (digits(v) && v.parse::<usize>().is_ok_and(|n| n >= 2))
}

// spec: canon-kit/SPEC.md §Layout and configuration — the mirror root is one tracked directory
// below the repository root: a root mirror would overwrite its own sources, and one outside the
// tree cannot be tracked
pub(crate) fn mirror_root_refusal(v: &str) -> Option<&'static str> {
    let t = v.trim_end_matches('/');
    let t = t.strip_prefix("./").unwrap_or(t);
    if t.is_empty() || t == "." {
        return Some("must name a directory below the repository root");
    }
    if crate::walk::path_root(t).is_some() {
        return Some("must be repository-relative, not absolute");
    }
    if t.split(['/', '\\']).any(|seg| seg == "..") {
        return Some("must not carry a '..' segment");
    }
    None
}

// spec: canon-kit/SPEC.md §Layout and configuration — a broken spec config gates nothing: emptiness,
// the enumerated switches, the numeric ranges, and the icebox apart from the deferred section
fn validate(v: &Values) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let empty = |n: &str| scalar(v, n).is_some_and(str::is_empty);
    let empty_list = |n: &str| indexed(v, n).is_some_and(|e| e.is_empty());
    for n in ["CANON_KIT_SPEC_NAME", "CANON_KIT_AMENDMENT_GLOB"] {
        if empty(n) {
            errs.push(format!("{} is empty", n));
        }
    }
    for n in ["CANON_KIT_FEATURE_SECTIONS", "CANON_KIT_ACTIVE_SECTIONS"] {
        if empty_list(n) {
            errs.push(format!("{} is empty", n));
        }
    }
    if empty("CANON_KIT_DEFERRED_SECTION") {
        errs.push("CANON_KIT_DEFERRED_SECTION is empty".to_string());
    }
    if scalar(v, "CANON_KIT_ICEBOX_SECTION") == scalar(v, "CANON_KIT_DEFERRED_SECTION") {
        errs.push("CANON_KIT_ICEBOX_SECTION must not name the deferred section".to_string());
    }
    if empty("CANON_KIT_DOD_HEADING") {
        errs.push("CANON_KIT_DOD_HEADING is empty".to_string());
    }
    if let Some(m) = scalar(v, "CANON_KIT_DOD_MODE").filter(|m| *m != "exactly-one" && *m != "at-most-one") {
        errs.push(format!("CANON_KIT_DOD_MODE must be exactly-one|at-most-one (got '{}')", m));
    }
    if let Some(s) = scalar(v, "CANON_KIT_MEASURED_SPAN").filter(|s| !matches!(*s, "paragraph" | "sentence" | "off")) {
        errs.push(format!("CANON_KIT_MEASURED_SPAN must be paragraph|sentence|off (got '{}')", s));
    }
    if let Some(s) = scalar(v, "CANON_KIT_LINK_OFFROOT").filter(|s| *s != "blob" && *s != "off") {
        errs.push(format!("CANON_KIT_LINK_OFFROOT must be blob|off (got '{}')", s));
    }
    for n in ["CANON_KIT_PAGE_LENGTH_STALE_EXCLUDE", "CANON_KIT_MIRROR_SPECS"] {
        if let Some(s) = scalar(v, n).filter(|s| *s != "on" && *s != "off") {
            errs.push(format!("{} must be on|off (got '{}')", n, s));
        }
    }
    if let Some(s) = scalar(v, "CANON_KIT_SCAN_KIT_ROOTS").filter(|s| *s != "0" && *s != "1") {
        errs.push(format!("CANON_KIT_SCAN_KIT_ROOTS must be 0|1 (got '{}')", s));
    }
    if let Some(d) = scalar(v, "CANON_KIT_DERIVABLE_DENSITY") {
        if !digits(d) || d.parse::<u64>().map_or(true, |n| n > 100) {
            errs.push(format!("CANON_KIT_DERIVABLE_DENSITY must be 0..100 (got '{}')", d));
        }
    }
    if let Some(t) = scalar(v, "CANON_KIT_EMBED_THRESHOLD").filter(|t| !fraction(t)) {
        errs.push(format!("CANON_KIT_EMBED_THRESHOLD must be a 0..1 fraction (got '{}')", t));
    }
    for n in [
        "CANON_KIT_EMBED_MINLINES",
        "CANON_KIT_COUNT_WEDGE_WORDS",
        "CANON_KIT_COMMENT_RUN_CAP",
        "CANON_KIT_SEAM_SLUG_MIN_LEN",
        "CANON_KIT_KNOB_CITATION_LITERAL_SPAN",
        "CANON_KIT_TASK_LOOKUP_TIMEOUT",
        "CANON_KIT_SUPERSESSION_PROBE_TIMEOUT",
    ] {
        if let Some(s) = scalar(v, n).filter(|s| !positive(s)) {
            errs.push(format!("{} must be a positive integer (got '{}')", n, s));
        }
    }
    if let Some(s) = scalar(v, "CANON_KIT_KNOB_CITATION_REACH").filter(|s| !positive(s) && !matches!(*s, "sentence" | "off")) {
        errs.push(format!("CANON_KIT_KNOB_CITATION_REACH must be a positive integer, sentence or off (got '{}')", s));
    }
    if let Some(s) = scalar(v, "CANON_KIT_DEFAULT_COUPLING_WINDOW").filter(|s| !positive(s) && *s != "off") {
        errs.push(format!("CANON_KIT_DEFAULT_COUPLING_WINDOW must be a positive integer or off (got '{}')", s));
    }
    for n in ["CANON_KIT_GLOSSARY_FILE", "CANON_KIT_DOCS_BLOB_REF"] {
        if empty(n) {
            errs.push(format!("{} is empty", n));
        }
    }
    if let Some((s, why)) = scalar(v, "CANON_KIT_MIRROR_ROOT").and_then(|s| mirror_root_refusal(s).map(|w| (s, w))) {
        errs.push(format!("CANON_KIT_MIRROR_ROOT {} (got '{}')", why, s));
    }
    // spec: canon-kit/SPEC.md §Layout and configuration — the vocabulary a reader sees is the base
    // followed by its extra, so the set is empty only when both are
    if empty_list("CANON_KIT_COUNT_COLLECTIONS") && empty_list("CANON_KIT_COUNT_COLLECTIONS_EXTRA") {
        errs.push("CANON_KIT_COUNT_COLLECTIONS is empty".to_string());
    }
    if empty_list("CANON_KIT_TEMPORAL_MARKERS") && empty_list("CANON_KIT_TEMPORAL_MARKERS_EXTRA") {
        errs.push("CANON_KIT_TEMPORAL_MARKERS is empty".to_string());
    }
    if empty_list("CANON_KIT_SEAM_AUTHORITY_MARKERS") && empty_list("CANON_KIT_SEAM_AUTHORITY_MARKERS_EXTRA") {
        errs.push("CANON_KIT_SEAM_AUTHORITY_MARKERS is empty".to_string());
    }
    let tools = indexed(v, crate::gates::spec_pointer::EXTERNAL).unwrap_or(&[]);
    errs.extend(tools.iter().filter_map(|t| crate::gates::spec_pointer::external_refusal(t)));
    let hex_allow = indexed(v, crate::gates::provenance_seam::HEX_ALLOW).unwrap_or(&[]);
    errs.extend(hex_allow.iter().filter_map(|t| crate::gates::provenance_seam::hex_allow_refusal(t)));
    // spec: canon-kit/SPEC.md §Layout and configuration — a construction member carries one `{}`
    // slot and a word beside it; an empty class is the off position, never malformed
    for n in [
        "CANON_KIT_PENDENCY_PENDING",
        "CANON_KIT_PENDENCY_PENDING_EXTRA",
        "CANON_KIT_PENDENCY_LANDED",
        "CANON_KIT_PENDENCY_LANDED_EXTRA",
    ] {
        for m in indexed(v, n).unwrap_or(&[]) {
            if let Some(why) = crate::gates::pendency_contradiction::slot_refusal(m) {
                errs.push(format!("{} member '{}' {}", n, m, why));
            }
        }
    }
    // spec: canon-kit/SPEC.md §check-prose-tells — the thresholds are validated here, not
    // coerced by the gate: a malformed one refuses every canon-kit gate at exit 2 with the knob
    // named, never reads as zero
    for n in [
        "CANON_KIT_PROSE_TELL_EMDASH_MAX",
        "CANON_KIT_PROSE_TELL_CONTRAST_MAX",
        "CANON_KIT_PROSE_TELL_TRICOLON_MAX",
    ] {
        if let Some(s) = scalar(v, n).filter(|s| !digits(s)) {
            errs.push(format!("{} must be a non-negative integer (got '{}')", n, s));
        }
    }
    if let Some(s) = scalar(v, "CANON_KIT_PROSE_TELL_RHYTHM_MIN_SENTENCES").filter(|s| !min_sentences(s)) {
        errs.push(format!(
            "CANON_KIT_PROSE_TELL_RHYTHM_MIN_SENTENCES must be an integer >= 2 (got '{}')",
            s
        ));
    }
    if let Some(s) = scalar(v, "CANON_KIT_PROSE_TELL_ABBR_MIN_LEN").filter(|s| !abbr_min_len(s)) {
        errs.push(format!(
            "CANON_KIT_PROSE_TELL_ABBR_MIN_LEN must be an integer >= 2 or off (got '{}')",
            s
        ));
    }
    if let Some(s) = scalar(v, "CANON_KIT_PROSE_TELL_TRICOLON_PER_WORDS").filter(|s| !at_least_or_off(s, 1)) {
        errs.push(format!(
            "CANON_KIT_PROSE_TELL_TRICOLON_PER_WORDS must be an integer >= 1 or off (got '{}')",
            s
        ));
    }
    if let Some(s) = scalar(v, "CANON_KIT_PROSE_TELL_RHYTHM_CV_MIN").filter(|s| !decimal(s)) {
        errs.push(format!(
            "CANON_KIT_PROSE_TELL_RHYTHM_CV_MIN must be a non-negative decimal (got '{}')",
            s
        ));
    }
    // spec: canon-kit/SPEC.md §check-prose-bounds — each bound but the unit floor takes `off`
    for (n, floor) in [
        ("CANON_KIT_PROSE_BOUND_SENTENCE_MAX", 1),
        ("CANON_KIT_PROSE_BOUND_PARAGRAPH_MAX", 1),
        ("CANON_KIT_PROSE_BOUND_REPEAT_WORDS", 3),
        ("CANON_KIT_PROSE_BOUND_SECTION_MAX", 1),
    ] {
        if let Some(s) = scalar(v, n).filter(|s| !at_least_or_off(s, floor)) {
            errs.push(format!("{} must be an integer >= {} or off (got '{}')", n, floor, s));
        }
    }
    if let Some(s) = scalar(v, "CANON_KIT_PROSE_BOUND_REPEAT_MIN").filter(|s| !at_least_or_off(s, 2) || *s == "off") {
        errs.push(format!("CANON_KIT_PROSE_BOUND_REPEAT_MIN must be an integer >= 2 (got '{}')", s));
    }
    errs.extend(procedure_refusals(
        scalar(v, "CANON_KIT_PROCEDURE_STEPS_MAX"),
        indexed(v, "CANON_KIT_PROCEDURE_HEADINGS").unwrap_or(&[]),
    ));
    errs.extend(restatement_pattern_refusals(indexed(v, "CANON_KIT_RESTATEMENT_PATTERNS").unwrap_or(&[])));
    errs.extend(catalog_refusals(indexed(v, crate::enforcement_catalog::KNOB).unwrap_or(&[])));
    errs.extend(duplicate_text_refusals(
        scalar(v, "CANON_KIT_DUPLICATE_TEXT_MIN_WORDS"),
        scalar(v, "CANON_KIT_DUPLICATE_TEXT_WITHIN_FILE"),
    ));
    errs.extend(command_liveness_refusals(&CommandLiveness {
        globs: indexed(v, "CANON_KIT_COMMAND_LIVENESS_GLOBS").unwrap_or(&[]),
        verbs_file: scalar(v, "CANON_KIT_COMMAND_LIVENESS_VERBS_FILE").unwrap_or(""),
        verbs_cmd: indexed(v, "CANON_KIT_COMMAND_LIVENESS_VERBS_CMD").unwrap_or(&[]),
        timeout: scalar(v, "CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT").unwrap_or("10"),
        path: scalar(v, "CANON_KIT_COMMAND_LIVENESS_PATH").unwrap_or("off"),
        script_dirs: scalar(v, "CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS").unwrap_or(""),
        flags: scalar(v, "CANON_KIT_COMMAND_LIVENESS_FLAGS").unwrap_or("off"),
    }));
    // spec: canon-kit/SPEC.md §check-md-line-width — each element is a positive width, then one glob
    for (k, e) in indexed(v, "CANON_KIT_LINE_WIDTH").unwrap_or(&[]).iter().enumerate() {
        if let Err(why) = crate::gates::md_line_width::element(e) {
            errs.push(format!("CANON_KIT_LINE_WIDTH[{}] = '{}' {}", k, e, why));
        }
    }
    errs.extend(restatement_source_refusals(keyed(v, "CANON_KIT_RESTATEMENT_SOURCES").unwrap_or(&[])));
    errs.extend(task_label_refusals(
        keyed(v, "CANON_KIT_TASK_LABEL_CITES").unwrap_or(&[]),
        keyed(v, "CANON_KIT_TASK_LABEL_DEFINES").unwrap_or(&[]),
    ));
    errs.extend(rule_id_refusals(&RuleIdConfig {
        declares: keyed(v, "CANON_KIT_RULE_ID_DECLARES").unwrap_or(&[]),
        cites: keyed(v, "CANON_KIT_RULE_ID_CITES").unwrap_or(&[]),
        declare_globs: indexed(v, "CANON_KIT_RULE_ID_DECLARE_GLOBS").unwrap_or(&[]),
        spec_globs: indexed(v, "CANON_KIT_RULE_ID_SPEC_GLOBS").unwrap_or(&[]),
        family_declare_globs: keyed(v, "CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS").unwrap_or(&[]),
        family_spec_globs: keyed(v, "CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS").unwrap_or(&[]),
        homes: scalar(v, "CANON_KIT_RULE_ID_HOMES").unwrap_or("one"),
    }));
    errs.extend(reach_refusals(
        indexed(v, "CANON_KIT_REACH_ROOTS").unwrap_or(&[]),
        indexed(v, "CANON_KIT_REACH_GLOBS").unwrap_or(&[]),
        scalar(v, "CANON_KIT_REACH_EDGES").unwrap_or(REACH_EDGES),
    ));
    errs.extend(delta_refusals(
        scalar(v, "CANON_KIT_DELTA_PATH").unwrap_or(""),
        scalar(v, "CANON_KIT_DELTA_BASE_ITEM").unwrap_or(""),
        keyed(v, "CANON_KIT_DELTA_PRESENT").unwrap_or(&[]),
        keyed(v, "CANON_KIT_DELTA_ABSENT").unwrap_or(&[]),
        keyed(v, "CANON_KIT_DELTA_ITEM").unwrap_or(&[]),
        indexed(v, "CANON_KIT_DELTA_BASE_REQUIRED").unwrap_or(&[]),
    ));
    errs
}

pub(crate) const REACH_EDGES: &str = "link citation directive";

// spec: canon-kit/SPEC.md §check-doc-reach — a doc set with no root or no edge kind and an edge
// name outside the three refuse here; a glob matching no tracked file is the gate's, which holds the tracked set
pub(crate) fn reach_refusals(roots: &[String], globs: &[String], edges: &str) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    if !globs.is_empty() && roots.is_empty() {
        errs.push("CANON_KIT_REACH_GLOBS declares a doc set and CANON_KIT_REACH_ROOTS is empty: every doc would read as unreached".to_string());
    }
    if !globs.is_empty() && edges.split_whitespace().next().is_none() {
        errs.push("CANON_KIT_REACH_GLOBS declares a doc set and CANON_KIT_REACH_EDGES is empty: no doc would be reached past a root".to_string());
    }
    let known: Vec<&str> = REACH_EDGES.split_whitespace().collect();
    for e in edges.split_whitespace().filter(|e| !known.contains(e)) {
        errs.push(format!("CANON_KIT_REACH_EDGES names '{}', which is none of {}", e, known.join("|")));
    }
    errs
}

// spec: canon-kit/SPEC.md §check-delta-agreement — read only while a delta is configured: the item
// knob's key set is the union of the present and absent ones, no key in both, every one-group knob
// in shape, and every base-required member a family
pub(crate) fn delta_refusals(
    path: &str,
    base_item: &str,
    present: &[(String, String)],
    absent: &[(String, String)],
    item: &[(String, String)],
    required: &[String],
) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    if path.is_empty() {
        return errs;
    }
    let has = |pairs: &[(String, String)], k: &str| pairs.iter().any(|(pk, _)| pk == k);
    for (k, _) in present.iter().filter(|(k, _)| has(absent, k)) {
        errs.push(format!(
            "the delta family '{}' is a key of both CANON_KIT_DELTA_PRESENT and CANON_KIT_DELTA_ABSENT: a family asserts one",
            k
        ));
    }
    for (knob, pairs) in [("CANON_KIT_DELTA_PRESENT", present), ("CANON_KIT_DELTA_ABSENT", absent)] {
        for (k, _) in pairs.iter().filter(|(k, _)| !has(item, k)) {
            errs.push(format!(
                "the delta family '{}' is a key of {} and not of CANON_KIT_DELTA_ITEM: each family names its items",
                k, knob
            ));
        }
    }
    for (k, _) in item.iter().filter(|(k, _)| !has(present, k) && !has(absent, k)) {
        errs.push(format!(
            "the delta family '{}' is a key of CANON_KIT_DELTA_ITEM and of neither CANON_KIT_DELTA_PRESENT nor CANON_KIT_DELTA_ABSENT",
            k
        ));
    }
    for (knob, p) in [("CANON_KIT_DELTA_PATH", path), ("CANON_KIT_DELTA_BASE_ITEM", base_item)] {
        if let Err(e) = crate::ere::EreCapture::compile(p) {
            errs.push(format!("{} = '{}' is not a one-group ERE: {}", knob, p, e));
        }
    }
    for (k, p) in item {
        if let Err(e) = crate::ere::EreCapture::compile(p) {
            errs.push(format!("CANON_KIT_DELTA_ITEM[{}] = '{}' is not a one-group ERE: {}", k, p, e));
        }
    }
    for (knob, pairs) in [("CANON_KIT_DELTA_PRESENT", present), ("CANON_KIT_DELTA_ABSENT", absent)] {
        for (k, p) in pairs {
            if let Err(e) = crate::ere::Ere::compile(p) {
                errs.push(format!("{}[{}] = '{}' is not an ERE: {}", knob, k, p, e));
            }
        }
    }
    for r in required.iter().filter(|r| !has(item, r)) {
        errs.push(format!(
            "CANON_KIT_DELTA_BASE_REQUIRED names '{}', which is no delta family",
            r
        ));
    }
    errs
}

// spec: canon-kit/SPEC.md §check-task-label-resolution — the two label knobs carry one key set,
// and each value compiles to the one-group capture shape
pub(crate) fn task_label_refusals(cites: &[(String, String)], defines: &[(String, String)]) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    for (have, lack, a, b) in [
        ("CANON_KIT_TASK_LABEL_CITES", "CANON_KIT_TASK_LABEL_DEFINES", cites, defines),
        ("CANON_KIT_TASK_LABEL_DEFINES", "CANON_KIT_TASK_LABEL_CITES", defines, cites),
    ] {
        for (k, _) in a.iter().filter(|(k, _)| !b.iter().any(|(bk, _)| bk == k)) {
            errs.push(format!(
                "the label family '{}' is a key of {} and not of {}: the two knobs carry one key set",
                k, have, lack
            ));
        }
    }
    for (knob, pairs) in [("CANON_KIT_TASK_LABEL_CITES", cites), ("CANON_KIT_TASK_LABEL_DEFINES", defines)] {
        for (k, p) in pairs {
            if let Err(e) = crate::ere::EreCapture::compile(p) {
                errs.push(format!("{}[{}] = '{}' is not a one-group ERE: {}", knob, k, p, e));
            }
        }
    }
    errs
}

pub(crate) struct RuleIdConfig<'a> {
    pub declares: &'a [(String, String)],
    pub cites: &'a [(String, String)],
    pub declare_globs: &'a [String],
    pub spec_globs: &'a [String],
    pub family_declare_globs: &'a [(String, String)],
    pub family_spec_globs: &'a [(String, String)],
    pub homes: &'a str,
}

pub(crate) const FAMILY_DECLARE_GLOBS: &str = "CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS";
pub(crate) const FAMILY_SPEC_GLOBS: &str = "CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS";

// spec: canon-kit/SPEC.md §check-rule-id-coverage — each family-glob pair's family and its globs,
// read through the packing's one parser
pub(crate) fn family_glob_pairs(pairs: &[(String, String)]) -> Vec<(String, Vec<String>)> {
    unpack_keyed(&RULE_ID_FAMILY_GLOBS_PACKING, pairs)
        .into_iter()
        .map(|el| {
            let mut fields = el.into_iter();
            let family = fields.next().and_then(|(_, m)| m.into_iter().next()).unwrap_or_default();
            let globs = fields.next().map(|(_, m)| m).unwrap_or_default();
            (family, globs)
        })
        .collect()
}

// spec: canon-kit/SPEC.md §check-rule-id-coverage — a family's own pair replaces the shared set on
// its side, never adding to it
pub(crate) fn resolved_globs(family: &str, own: &[(String, Vec<String>)], shared: &[String]) -> Vec<String> {
    own.iter().find(|(f, _)| f == family).map(|(_, g)| g.clone()).unwrap_or_else(|| shared.to_vec())
}

// spec: canon-kit/SPEC.md §check-rule-id-coverage — the two id knobs carry one key set, each value
// a one-group ERE, a family-glob pair names a family and a glob, a set family resolves a glob set on
// both sides, and the home count is one or any
pub(crate) fn rule_id_refusals(c: &RuleIdConfig) -> Vec<String> {
    const DECLARES: &str = "CANON_KIT_RULE_ID_DECLARES";
    const CITES: &str = "CANON_KIT_RULE_ID_CITES";
    let mut errs: Vec<String> = Vec::new();
    if !matches!(c.homes, "one" | "any") {
        errs.push(format!("CANON_KIT_RULE_ID_HOMES must be one|any (got '{}')", c.homes));
    }
    for (have, lack, a, b) in [(DECLARES, CITES, c.declares, c.cites), (CITES, DECLARES, c.cites, c.declares)] {
        for (k, _) in a.iter().filter(|(k, _)| !b.iter().any(|(bk, _)| bk == k)) {
            errs.push(format!(
                "the rule family '{}' is a key of {} and not of {}: the two knobs carry one key set",
                k, have, lack
            ));
        }
    }
    for (knob, pairs) in [(DECLARES, c.declares), (CITES, c.cites)] {
        for (k, p) in pairs {
            if let Err(e) = crate::ere::EreCapture::compile(p) {
                errs.push(format!("{}[{}] = '{}' is not a one-group ERE: {}", knob, k, p, e));
            }
        }
    }
    let mut families: Vec<&str> = c.declares.iter().chain(c.cites).map(|(k, _)| k.as_str()).collect();
    families.sort();
    families.dedup();
    for (knob, shared_knob, pairs, shared) in [
        (FAMILY_DECLARE_GLOBS, "CANON_KIT_RULE_ID_DECLARE_GLOBS", c.family_declare_globs, c.declare_globs),
        (FAMILY_SPEC_GLOBS, "CANON_KIT_RULE_ID_SPEC_GLOBS", c.family_spec_globs, c.spec_globs),
    ] {
        let own = family_glob_pairs(pairs);
        for (f, globs) in &own {
            if !c.declares.iter().any(|(k, _)| k == f) {
                errs.push(format!(
                    "{}[{}] names no rule family: '{}' is not a key of {}",
                    knob, f, f, DECLARES
                ));
            }
            if globs.is_empty() {
                errs.push(format!("{}[{}] holds no glob: a family's own set names at least one", knob, f));
            }
        }
        for f in families.iter().filter(|f| !own.iter().any(|(o, _)| o == *f)) {
            if shared.is_empty() {
                errs.push(format!(
                    "the rule family '{}' resolves an empty glob set: {} has no '{}' pair and {} is empty, and a family reads both sides",
                    f, knob, f, shared_knob
                ));
            }
        }
    }
    errs
}

fn at_least_or_off(v: &str, floor: u64) -> bool {
    v == "off" || (digits(v) && v.parse::<u64>().is_ok_and(|n| n >= floor))
}

// spec: canon-kit/SPEC.md §Layout and configuration — the run length is an integer of at least 3, and
// the within-file switch is off or on
fn duplicate_text_refusals(min_words: Option<&str>, within_file: Option<&str>) -> Vec<String> {
    let mut errs = Vec::new();
    if let Some(s) = min_words.filter(|s| *s == "off" || !at_least_or_off(s, 3)) {
        errs.push(format!("CANON_KIT_DUPLICATE_TEXT_MIN_WORDS must be an integer >= 3 (got '{}')", s));
    }
    if let Some(s) = within_file.filter(|s| !matches!(*s, "off" | "on")) {
        errs.push(format!("CANON_KIT_DUPLICATE_TEXT_WITHIN_FILE must be off|on (got '{}')", s));
    }
    errs
}

struct CommandLiveness<'a> {
    globs: &'a [String],
    verbs_file: &'a str,
    verbs_cmd: &'a [String],
    timeout: &'a str,
    path: &'a str,
    script_dirs: &'a str,
    flags: &'a str,
}

// spec: canon-kit/SPEC.md §check-command-liveness — the PATH mode is one of three and the flag mode
// one of two, the bound a positive integer, the verb source one owner, and a declared corpus has a
// resolver to judge it
fn command_liveness_refusals(c: &CommandLiveness) -> Vec<String> {
    let mut errs = Vec::new();
    if !matches!(c.path, "off" | "multi" | "all") {
        errs.push(format!("CANON_KIT_COMMAND_LIVENESS_PATH must be off|multi|all (got '{}')", c.path));
    }
    if !matches!(c.flags, "off" | "closed") {
        errs.push(format!("CANON_KIT_COMMAND_LIVENESS_FLAGS must be off|closed (got '{}')", c.flags));
    }
    if !positive(c.timeout) {
        errs.push(format!(
            "CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT must be a positive integer (got '{}')",
            c.timeout
        ));
    }
    let has_file = !c.verbs_file.is_empty();
    let has_cmd = !c.verbs_cmd.is_empty();
    if has_file && has_cmd {
        errs.push(
            "CANON_KIT_COMMAND_LIVENESS_VERBS_FILE and CANON_KIT_COMMAND_LIVENESS_VERBS_CMD are both set: the verb tree has one source"
                .to_string(),
        );
    }
    // spec: canon-kit/SPEC.md §Layout and configuration — a script directory is repository-root-relative,
    // so a rooted word or a `..` segment is refused
    for w in c.script_dirs.split_whitespace() {
        if crate::walk::path_root(w).is_some() || w.split(['/', '\\']).any(|s| s == "..") {
            errs.push(format!(
                "CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS: '{}' is rooted or carries a '..' segment; name a directory relative to the repository root",
                w
            ));
        }
    }
    let has_dirs = !c.script_dirs.trim().is_empty();
    if c.globs.iter().any(|g| !g.is_empty()) && !has_file && !has_cmd && c.path == "off" && !has_dirs {
        errs.push(
            "CANON_KIT_COMMAND_LIVENESS_GLOBS is set with no verb source, CANON_KIT_COMMAND_LIVENESS_PATH off and no CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS: nothing would judge the spans it reads"
                .to_string(),
        );
    }
    errs
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — the bound is a non-negative integer or
// `off`, and each heading member compiles through the crate's matcher
fn procedure_refusals(steps_max: Option<&str>, headings: &[String]) -> Vec<String> {
    let mut errs = Vec::new();
    if let Some(s) = steps_max.filter(|s| *s != "off" && !digits(s)) {
        errs.push(format!("CANON_KIT_PROCEDURE_STEPS_MAX must be a non-negative integer or off (got '{}')", s));
    }
    for (k, p) in headings.iter().enumerate() {
        if let Err(e) = crate::ere::Ere::compile(p) {
            errs.push(format!("CANON_KIT_PROCEDURE_HEADINGS[{}] = '{}' is not an ERE: {}", k, p, e));
        }
    }
    errs
}

// spec: canon-kit/SPEC.md §check-restatement-patterns — each pattern compiles through the crate's
// matcher
fn restatement_pattern_refusals(patterns: &[String]) -> Vec<String> {
    patterns
        .iter()
        .enumerate()
        .filter_map(|(k, p)| {
            crate::ere::Ere::compile(p)
                .err()
                .map(|e| format!("CANON_KIT_RESTATEMENT_PATTERNS[{}] = '{}' is not an ERE: {}", k, p, e))
        })
        .collect()
}

// spec: canon-kit/SPEC.md §The enforcement catalog — an empty member names no catalog
fn catalog_refusals(members: &[String]) -> Vec<String> {
    members
        .iter()
        .enumerate()
        .filter(|(_, m)| m.is_empty())
        .map(|(k, _)| format!("{}[{}] is empty: name a catalog's path, or drop the member", crate::enforcement_catalog::KNOB, k))
        .collect()
}

// spec: canon-kit/SPEC.md §check-docs-restatement-parity — a page and its source are both paths
fn restatement_source_refusals(map: &[(String, String)]) -> Vec<String> {
    map.iter()
        .filter(|(k, s)| k.trim().is_empty() || s.trim().is_empty())
        .map(|(k, s)| format!("CANON_KIT_RESTATEMENT_SOURCES[{}] = '{}' must name a page path and a source path", k, s))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restatement_source_entry_with_an_empty_side_is_refused() {
        let pair = |k: &str, s: &str| (k.to_string(), s.to_string());
        assert!(restatement_source_refusals(&[pair("docs/setup.md", "README.md")]).is_empty());
        assert_eq!(restatement_source_refusals(&[pair("docs/setup.md", ""), pair(" ", "README.md")]).len(), 2);
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — the tricolon word span is off or at least 1
    #[test]
    fn a_tricolon_word_span_is_off_or_a_positive_integer() {
        for ok in ["off", "1", "250"] {
            assert!(at_least_or_off(ok, 1), "{ok} refused");
        }
        for bad in ["0", "", "on", "-5", "2.5"] {
            assert!(!at_least_or_off(bad, 1), "{bad} accepted");
        }
    }

    #[test]
    fn an_empty_catalog_member_is_refused_naming_it() {
        assert!(catalog_refusals(&["a.json".to_string()]).is_empty());
        let e = catalog_refusals(&["a.json".to_string(), String::new()]);
        assert_eq!(e, vec!["CANON_KIT_ENFORCEMENT_CATALOGS[1] is empty: name a catalog's path, or drop the member".to_string()]);
    }

    #[test]
    fn a_restatement_pattern_the_engine_refuses_is_refused() {
        assert!(restatement_pattern_refusals(&["^MAX_[A-Z]+=".to_string(), "x{2}".to_string()]).is_empty());
        let e = restatement_pattern_refusals(&["ok".to_string(), "(unclosed".to_string()]);
        assert_eq!(e.len(), 1);
        assert!(e[0].starts_with("CANON_KIT_RESTATEMENT_PATTERNS[1] = '(unclosed'"), "{:?}", e);
    }

    #[test]
    fn a_procedure_bound_or_heading_outside_its_grammar_is_refused() {
        let ok = vec!["^Install".to_string(), "(Release|Publish)$".to_string()];
        for s in ["0", "2", "40", "off"] {
            assert!(procedure_refusals(Some(s), &ok).is_empty(), "{}", s);
        }
        for s in ["", "-1", "1.5", "two", "OFF"] {
            let e = procedure_refusals(Some(s), &[]);
            assert_eq!(e.len(), 1, "{}", s);
            assert!(e[0].contains("CANON_KIT_PROCEDURE_STEPS_MAX"), "{:?}", e);
        }
        let e = procedure_refusals(None, &["^ok".to_string(), "(unclosed".to_string()]);
        assert_eq!(e.len(), 1);
        assert!(e[0].starts_with("CANON_KIT_PROCEDURE_HEADINGS[1] = '(unclosed'"), "{:?}", e);
    }

    fn liveness<'a>(globs: &'a [String], file: &'a str, cmd: &'a [String], timeout: &'a str, path: &'a str) -> Vec<String> {
        liveness_with(globs, file, cmd, timeout, path, "")
    }

    fn liveness_with<'a>(globs: &'a [String], file: &'a str, cmd: &'a [String], timeout: &'a str, path: &'a str, script_dirs: &'a str) -> Vec<String> {
        command_liveness_refusals(&CommandLiveness { globs, verbs_file: file, verbs_cmd: cmd, timeout, path, script_dirs, flags: "off" })
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — the flag mode is off or closed
    #[test]
    fn a_command_liveness_flag_mode_outside_off_and_closed_is_refused() {
        let at = |flags: &str| {
            command_liveness_refusals(&CommandLiveness { globs: &[], verbs_file: "", verbs_cmd: &[], timeout: "10", path: "off", script_dirs: "", flags })
        };
        assert!(at("off").is_empty());
        assert!(at("closed").is_empty());
        for bad in ["open", "", "Closed", "on"] {
            let e = at(bad);
            assert_eq!(e.len(), 1, "{}", bad);
            assert!(e[0].contains("CANON_KIT_COMMAND_LIVENESS_FLAGS"), "{:?}", e);
        }
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — the script directories alone are a
    // resolver, and a rooted or `..` word is refused naming it
    #[test]
    fn a_script_dir_is_a_resolver_and_a_rooted_or_parent_word_is_refused() {
        let globs = vec!["docs/*.md".to_string()];
        assert!(liveness_with(&globs, "", &[], "10", "off", "bin tools/sub").is_empty());
        assert!(liveness_with(&globs, "", &[], "10", "off", "   ").len() == 1);
        for bad in ["/bin", "C:/bin", "\\bin", "../bin", "a/../b", "a\\..\\b"] {
            let e = liveness_with(&globs, "", &[], "10", "off", bad);
            assert_eq!(e.len(), 1, "{}", bad);
            assert!(e[0].contains(&format!("'{}' is rooted", bad)), "{:?}", e);
        }
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — the defaults and each single resolver pass
    #[test]
    fn a_command_liveness_config_with_one_resolver_passes() {
        let globs = vec!["docs/*.md".to_string()];
        let cmd = vec!["tool".to_string(), "--verbs".to_string()];
        assert!(liveness(&[], "", &[], "10", "off").is_empty());
        assert!(liveness(&globs, "verbs.txt", &[], "10", "off").is_empty());
        assert!(liveness(&globs, "", &cmd, "3", "multi").is_empty());
        assert!(liveness(&globs, "", &[], "10", "all").is_empty());
    }

    #[test]
    fn a_command_liveness_mode_outside_the_three_is_refused() {
        let e = liveness(&[], "", &[], "10", "some");
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("CANON_KIT_COMMAND_LIVENESS_PATH"), "{:?}", e);
    }

    #[test]
    fn a_command_liveness_bound_that_is_not_positive_is_refused() {
        for bad in ["0", "", "-1", "1.5", "ten"] {
            let e = liveness(&[], "", &[], bad, "off");
            assert_eq!(e.len(), 1, "{}", bad);
            assert!(e[0].contains("CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT"), "{:?}", e);
        }
    }

    #[test]
    fn a_task_lookup_or_supersession_probe_bound_that_is_not_positive_is_refused() {
        for name in ["CANON_KIT_TASK_LOOKUP_TIMEOUT", "CANON_KIT_SUPERSESSION_PROBE_TIMEOUT"] {
            let at = |s: &str| -> Vec<String> {
                let mut v = Values::new();
                v.insert(name, (Value::Scalar(s.to_string()), super::super::Origin::Default));
                validate(&v).into_iter().filter(|e| e.contains(name)).collect()
            };
            assert!(at("10").is_empty(), "{}", name);
            for bad in ["0", "", "-1", "1.5", "ten"] {
                assert_eq!(at(bad).len(), 1, "{} {}", name, bad);
            }
        }
    }

    #[test]
    fn both_command_liveness_verb_sources_set_is_refused() {
        let cmd = vec!["tool".to_string()];
        let e = liveness(&[], "verbs.txt", &cmd, "10", "off");
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("both set"), "{:?}", e);
    }

    #[test]
    fn a_command_liveness_corpus_with_no_resolver_is_refused() {
        let globs = vec!["docs/*.md".to_string()];
        let e = liveness(&globs, "", &[], "10", "off");
        assert_eq!(e.len(), 1);
        assert!(e[0].contains("nothing would judge"), "{:?}", e);
    }

    #[test]
    fn the_embed_threshold_is_a_fraction_in_the_unit_interval() {
        for ok in ["0.70", ".5", "1", "1.0", "1.00", "0.0"] {
            assert!(fraction(ok), "{}", ok);
        }
        for bad in ["", "0", "1.5", "2", "0.", "1.", "a.1", "00.1"] {
            assert!(!fraction(bad), "{}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — a non-negative decimal is unbounded
    // above one, unlike the embed threshold's unit fraction
    #[test]
    fn a_decimal_is_non_negative_and_unbounded_above_one() {
        for ok in ["0", "2", "0.25", ".5", "10.5", "007"] {
            assert!(decimal(ok), "{}", ok);
        }
        for bad in ["", "-1", "1.", ".", "a.1", "1.a"] {
            assert!(!decimal(bad), "{}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — the em-dash/contrast/tricolon maxes: zero is a
    // legitimate ban, and a decimal or negative value is refused rather than coerced to it
    #[test]
    fn a_prose_tell_max_is_a_non_negative_integer() {
        for ok in ["0", "2", "007"] {
            assert!(digits(ok), "{}", ok);
        }
        for bad in ["", "-1", "1.5", "a", "2 "] {
            assert!(!digits(bad), "{}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — the mirror root refuses the root itself,
    // an absolute path and a `..` segment
    #[test]
    fn the_mirror_root_is_a_directory_below_the_repository_root() {
        for ok in ["docs", "docs/ref", "./site/", "site/ref/"] {
            assert!(mirror_root_refusal(ok).is_none(), "{}", ok);
        }
        for bad in ["", ".", "./", "/docs", "C:/docs", "../docs", "docs/../x"] {
            assert!(mirror_root_refusal(bad).is_some(), "{}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — the rhythm floor is an integer of at least two
    #[test]
    fn the_rhythm_floor_is_an_integer_of_at_least_two() {
        for ok in ["2", "4", "10"] {
            assert!(min_sentences(ok), "{}", ok);
        }
        for bad in ["", "0", "1", "-1", "2.0", "a"] {
            assert!(!min_sentences(bad), "{}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — a bound is an integer at its floor or above, or off
    #[test]
    fn a_prose_bound_is_at_least_its_floor_or_off() {
        for ok in ["1", "45", "off"] {
            assert!(at_least_or_off(ok, 1), "{}", ok);
        }
        for bad in ["", "0", "-1", "4.5", "OFF"] {
            assert!(!at_least_or_off(bad, 1), "{}", bad);
        }
        assert!(!at_least_or_off("2", 3));
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — the exit-2 width and mode, which a `bad/` fixture
    // held to exit 1 cannot express
    #[test]
    fn the_duplicate_text_width_is_at_least_three_and_its_mode_off_or_on() {
        for (n, mode) in [("3", "off"), ("12", "on"), ("40", "off")] {
            assert!(duplicate_text_refusals(Some(n), Some(mode)).is_empty(), "{} {}", n, mode);
        }
        for bad in ["", "2", "0", "off", "4.5", "-3"] {
            assert_eq!(duplicate_text_refusals(Some(bad), Some("off")).len(), 1, "{}", bad);
        }
        for bad in ["", "yes", "ON", "1"] {
            assert_eq!(duplicate_text_refusals(Some("12"), Some(bad)).len(), 1, "{}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §check-task-label-resolution — the exit-2 config, which a `bad/`
    // fixture held to exit 1 cannot express: differing key sets and a pattern outside the shape
    #[test]
    fn the_label_knobs_carry_one_key_set_and_one_group_patterns() {
        let pair = |a: &str, b: &str| vec![(a.to_string(), b.to_string())];
        assert!(task_label_refusals(&pair("story", "\\[US([0-9]+)\\]"), &pair("story", "^### ([0-9]+)")).is_empty());
        let e = task_label_refusals(&pair("story", "(a)"), &pair("req", "(b)"));
        assert_eq!(e.len(), 2, "{:?}", e);
        assert!(e[0].contains("'story'") && e[1].contains("'req'"), "{:?}", e);
        let e = task_label_refusals(&pair("story", "a"), &pair("story", "(b)(c)"));
        assert!(e[0].contains("CANON_KIT_TASK_LABEL_CITES[story]") && e[0].contains("no capture group"), "{:?}", e);
        assert!(e[1].contains("second capture group"), "{:?}", e);
    }

    // spec: canon-kit/SPEC.md §check-rule-id-coverage — the exit-2 config, which a `bad/` fixture
    // held to exit 1 cannot express
    #[test]
    fn the_rule_id_knobs_pair_by_family_and_need_both_sides() {
        let pair = |a: &str, b: &str| vec![(a.to_string(), b.to_string())];
        let globs = vec!["src/**".to_string()];
        let (d, c) = (pair("rule", "rule!\\(\"([A-Z]+-[0-9]+)\""), pair("rule", "\\[([A-Z]+-[0-9]+)\\]"));
        fn cfg<'a>(
            declares: &'a [(String, String)],
            cites: &'a [(String, String)],
            declare_globs: &'a [String],
            homes: &'a str,
        ) -> RuleIdConfig<'a> {
            RuleIdConfig {
                declares,
                cites,
                declare_globs,
                spec_globs: declare_globs,
                family_declare_globs: &[],
                family_spec_globs: &[],
                homes,
            }
        }
        assert!(rule_id_refusals(&cfg(&d, &c, &globs, "one")).is_empty());
        assert!(rule_id_refusals(&cfg(&d, &c, &globs, "any")).is_empty());
        assert!(rule_id_refusals(&cfg(&[], &[], &[], "one")).is_empty());
        let e = rule_id_refusals(&cfg(&d, &c, &[], "all"));
        assert_eq!(e.len(), 3, "{:?}", e);
        assert!(e[0].contains("CANON_KIT_RULE_ID_HOMES") && e[0].contains("'all'"), "{:?}", e);
        assert!(e[1].contains("'rule' resolves an empty glob set") && e[1].contains("CANON_KIT_RULE_ID_DECLARE_GLOBS is empty"), "{:?}", e);
        assert!(e[2].contains("'rule' resolves an empty glob set") && e[2].contains("CANON_KIT_RULE_ID_SPEC_GLOBS is empty"), "{:?}", e);
        let e = rule_id_refusals(&cfg(&d, &pair("req", "(b)"), &globs, "one"));
        assert_eq!(e.len(), 2, "{:?}", e);
        assert!(e[0].contains("'rule'") && e[1].contains("'req'") && e[0].contains("one key set"), "{:?}", e);
        let e = rule_id_refusals(&cfg(&pair("rule", "a"), &pair("rule", "(b)(c)"), &globs, "one"));
        assert!(e[0].contains("CANON_KIT_RULE_ID_DECLARES[rule]") && e[0].contains("no capture group"), "{:?}", e);
        assert!(e[1].contains("CANON_KIT_RULE_ID_CITES[rule]") && e[1].contains("second capture group"), "{:?}", e);
    }

    #[test]
    fn a_doc_set_needs_a_root_and_an_edge_names_one_of_three() {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        assert!(reach_refusals(&[], &[], REACH_EDGES).is_empty());
        assert!(reach_refusals(&v(&["CLAUDE.md"]), &v(&["*.md"]), "link").is_empty());
        let e = reach_refusals(&[], &v(&["*.md"]), REACH_EDGES);
        assert!(e.len() == 1 && e[0].contains("CANON_KIT_REACH_ROOTS is empty"), "{:?}", e);
        assert!(reach_refusals(&[], &[], "").is_empty());
        for empty in ["", "  "] {
            let e = reach_refusals(&v(&["CLAUDE.md"]), &v(&["*.md"]), empty);
            assert!(e.len() == 1 && e[0].contains("CANON_KIT_REACH_EDGES is empty"), "{:?}", e);
        }
        let e = reach_refusals(&v(&["CLAUDE.md"]), &v(&["*.md"]), "link mention");
        assert!(e.len() == 1 && e[0].contains("CANON_KIT_REACH_EDGES names 'mention'"), "{:?}", e);
    }

    // spec: canon-kit/SPEC.md §check-rule-id-coverage — a family's own pair replaces the shared set,
    // so every family carrying both pairs may leave the shared knobs empty; a pair naming no family
    // or no glob is refused
    #[test]
    fn a_family_glob_pair_replaces_the_shared_set_and_is_refused_malformed() {
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        let d = [pair("rule", "rule\\((R-[0-9]+)\\)"), pair("limit", "limit\\((L-[0-9]+)\\)")];
        let c = [pair("rule", "\\[(R-[0-9]+)\\]"), pair("limit", "\\{(L-[0-9]+)\\}")];
        let own = [pair("rule", "src/*.rs"), pair("limit", "lib/*.rs,lib/**/*.rs")];
        let specs = [pair("rule", "specs/*.md"), pair("limit", "limits/*.md")];
        let shared = ["src/**".to_string()];
        let refused = |fd: &[(String, String)], fs: &[(String, String)], shared: &[String]| {
            rule_id_refusals(&RuleIdConfig {
                declares: &d,
                cites: &c,
                declare_globs: shared,
                spec_globs: shared,
                family_declare_globs: fd,
                family_spec_globs: fs,
                homes: "one",
            })
        };
        assert!(refused(&own, &specs, &[]).is_empty());
        let pairs = family_glob_pairs(&own);
        assert_eq!(pairs[1], ("limit".to_string(), vec!["lib/*.rs".to_string(), "lib/**/*.rs".to_string()]));
        assert_eq!(resolved_globs("limit", &pairs, &shared), vec!["lib/*.rs", "lib/**/*.rs"]);
        assert_eq!(resolved_globs("other", &pairs, &shared), shared);
        let e = refused(&own[..1], &specs, &[]);
        assert_eq!(e.len(), 1, "{:?}", e);
        assert!(
            e[0].contains("'limit' resolves an empty glob set")
                && e[0].contains("CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS has no 'limit' pair"),
            "{:?}",
            e
        );
        let e = refused(&[pair("rules", "src/*.rs")], &[], &shared);
        assert_eq!(e.len(), 1, "{:?}", e);
        assert!(e[0].contains("CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS[rules] names no rule family"), "{:?}", e);
        let e = refused(&[], &[pair("rule", ",")], &shared);
        assert_eq!(e.len(), 1, "{:?}", e);
        assert!(e[0].contains("CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS[rule] holds no glob"), "{:?}", e);
    }

    // spec: canon-kit/SPEC.md §check-delta-agreement — the exit-2 config: an empty path reads no
    // table, a family in both or neither assertion knob, a pattern outside the shape, and a
    // base-required member naming no family
    #[test]
    fn the_delta_knobs_pair_by_family_while_a_delta_is_configured() {
        let pair = |a: &str, b: &str| vec![(a.to_string(), b.to_string())];
        let req = "^### R: (.+)$";
        assert!(delta_refusals("", "", &pair("x", "("), &[], &[], &["y".to_string()]).is_empty());
        let ok = delta_refusals("^(.+)$", req, &pair("m", "^## M"), &pair("a", "^## A"), &[pair("m", req), pair("a", req)].concat(), &["m".to_string()]);
        assert!(ok.is_empty(), "{:?}", ok);
        let e = delta_refusals("^(.+)$", req, &pair("m", "^## M"), &pair("m", "^## A"), &pair("m", req), &[]);
        assert!(e.iter().any(|x| x.contains("both")), "{:?}", e);
        let e = delta_refusals("^.+$", "", &pair("m", "^## M"), &[], &pair("m", "(a)(b)"), &["z".to_string()]);
        assert_eq!(e.len(), 4, "{:?}", e);
        assert!(e.iter().any(|x| x.contains("CANON_KIT_DELTA_PATH") && x.contains("no capture group")), "{:?}", e);
        assert!(e.iter().any(|x| x.contains("CANON_KIT_DELTA_ITEM[m]")), "{:?}", e);
        assert!(e.iter().any(|x| x.contains("'z'")), "{:?}", e);
    }

    // spec: canon-kit/SPEC.md §check-prose-tells — the abbreviation floor is two or more, or off
    #[test]
    fn the_abbreviation_floor_is_at_least_two_or_off() {
        for ok in ["2", "3", "10", "off"] {
            assert!(abbr_min_len(ok), "{}", ok);
        }
        for bad in ["", "0", "1", "-1", "2.0", "OFF", "a"] {
            assert!(!abbr_min_len(bad), "{}", bad);
        }
    }
}
