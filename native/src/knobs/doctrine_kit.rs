// spec: doctrine-kit/SPEC.md §Knob defaults — doctrine-kit's static knob table
use super::{indexed, Default, Kit, Row, Shape, Values};

// spec: doctrine-kit/SPEC.md §stage-rules — the stage map's entry grammar, refused at exit 2 with
// the entry named
fn validate(v: &Values) -> Vec<String> {
    crate::emit::stage_rules::parse_map(indexed(v, "DOCTRINE_KIT_STAGE_MAP").unwrap_or(&[])).err().unwrap_or_default()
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
        },
        Row {
            name: "DOCTRINE_KIT_DOCTRINE_FILE",
            shape: Shape::Scalar,
            default: Default::Scalar("doctrine-kit/DOCTRINE.md"),
            inputs: &[],
            empty_takes_default: false,
            packing: None,
            words: false,
        },
        Row {
            name: "DOCTRINE_KIT_DIGEST_SECTION",
            shape: Shape::Scalar,
            default: Default::Scalar("## Delivery doctrine"),
            inputs: &[],
            empty_takes_default: false,
            packing: None,
            words: false,
        },
        Row::indexed("DOCTRINE_KIT_STAGE_MAP", &[]),
    ],
    validate: Some(("doctrine config", validate)),
    open_family: false,
    families: &[],
    retired: &[],
    env_only: &[],
};
