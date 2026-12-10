// spec: doctrine-kit/SPEC.md §Knob defaults — doctrine-kit's static knob table
use super::{indexed, scalar, Default, Kit, Row, Shape, Values};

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
        Row {
            name: "DOCTRINE_KIT_AGENT_FILE",
            shape: Shape::Scalar,
            default: Default::Scalar("CLAUDE.md"),
            inputs: &[],
            empty_takes_default: false,
            packing: None,
            words: false,
            exemption: None,
        },
        Row {
            name: "DOCTRINE_KIT_DOCTRINE_FILE",
            shape: Shape::Scalar,
            default: Default::Scalar("doctrine-kit/DOCTRINE.md"),
            inputs: &[],
            empty_takes_default: false,
            packing: None,
            words: false,
            exemption: None,
        },
        Row {
            name: "DOCTRINE_KIT_DIGEST_SECTION",
            shape: Shape::Scalar,
            default: Default::Scalar("## Delivery doctrine"),
            inputs: &[],
            empty_takes_default: false,
            packing: None,
            words: false,
            exemption: None,
        },
        Row::indexed("DOCTRINE_KIT_STAGE_MAP", &[]),
    ],
    validate: Some(("doctrine config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    env_only: &[],
};
