// spec: doctrine-kit/SPEC.md §Knob defaults — doctrine-kit's static knob table
use super::{indexed, scalar, Kit, Row, Values};

// spec: doctrine-kit/SPEC.md §stage-rules — the stage map's entry grammar and its mapped stages
// against the doctrine file's trailers, refused at exit 2 with the entry named
fn validate(v: &Values) -> Vec<String> {
    use crate::emit::stage_rules;
    let entries = indexed(v, "DOCTRINE_KIT_STAGE_MAP").unwrap_or(&[]);
    match stage_rules::parse_map(entries) {
        Err(e) => e,
        Ok(_) => stage_rules::unknown_in_file(entries, scalar(v, "DOCTRINE_KIT_DOCTRINE_FILE").unwrap_or_default()),
    }
}

pub const KIT: Kit = Kit {
    root: "doctrine-kit",
    rows: &[
        Row::scalar("DOCTRINE_KIT_AGENT_FILE", "CLAUDE.md"),
        Row::scalar("DOCTRINE_KIT_DOCTRINE_FILE", "doctrine-kit/DOCTRINE.md"),
        Row::scalar("DOCTRINE_KIT_DIGEST_SECTION", "## Delivery doctrine"),
        Row::indexed("DOCTRINE_KIT_STAGE_MAP", &[]),
        Row::indexed("DOCTRINE_KIT_DIRECTION_GLOBS", &[]),
        Row::indexed("DOCTRINE_KIT_DIRECTION_CLASS_RE", &[]),
    ],
    validate: Some(("doctrine config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    env_only: &[],
};
