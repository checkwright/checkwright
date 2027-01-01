// spec: gate-sdk/SPEC.md §The `# graph:` manifest — one module per ported gate; the
// subcommand name is the gate name, so no mapping table exists to drift
pub mod action_gh_repo;
pub mod action_job_ref;
pub mod action_permissions;
pub mod action_pinning;
pub mod action_run_path;
pub mod action_run_shell;
pub mod action_step_order;
pub mod amendment_queue;
pub mod amendment_retired_spelling;
pub mod amendment_update_target;
pub mod agent_tier_explicit;
pub mod assertion_strength;
pub mod audit_findings;
pub mod audit_roster;
pub mod authority_claim;
pub mod binary_strings;
pub mod append_only_rows;
pub mod break_declared;
pub mod brevity;
pub mod brief_authority;
pub mod citation_link;
pub mod close_surfaces;
pub mod command_liveness;
pub mod comment_tier;
pub mod commit_subject;
pub mod config_surface;
pub mod consumer_value_literal;
pub mod delegation_clauses;
pub mod drift_clauses;
pub mod dispatch_entry;
pub mod disposed_findings;
pub mod doc_reach;
pub mod doctrine_registration;
pub mod door_binding;
pub mod deferred_board_tags;
pub mod delta_agreement;
pub mod deprecation_task;
pub mod direction_entries;
pub mod docs_cmd;
pub mod docs_highlight_coverage;
pub mod docs_liquid_parse;
pub mod docs_page_length;
pub mod docs_page_repeat;
pub mod docs_restatement_parity;
pub mod duplicate_text;
pub mod restatement_patterns;
pub mod fence_command_head;
pub mod fence_paste_unit;
pub mod fence_run;
pub mod finding_classes;
pub mod gate_assertions;
pub mod gate_budget;
pub mod gate_exemption_tasks;
pub mod gate_fail_closed;
pub mod gate_sdk_clauses;
pub mod gate_binary_fresh;
pub mod gate_substrate_parity;
pub mod gate_fixture_coverage;
pub mod gate_output;
pub mod gate_tamper;
pub mod graph;
pub mod harness_literal;
pub mod kit_enum;
pub mod docs_cname_parity;
pub mod exec_bit;
pub mod core_files;
pub mod crate_arms;
pub mod battery_roster;
pub mod commit_msg;
pub mod docs_link_convention;
pub mod docs_kit_parity;
pub mod docs_mirror_fresh;
pub mod docs_collapsible;
pub mod docs_render_fidelity;
pub mod docs_since;
pub mod docs_nav_reachable;
pub mod enforcement_fresh;
pub mod evidence_baseline;
pub mod evidence_manifest;
pub mod footprint_fresh;
pub mod front_door_verbs;
pub mod front_end_fail_open;
pub mod install_evidence_fresh;
pub mod install_pin;
pub mod install_size_fresh;
pub mod install_platforms;
pub mod install_toolchain;
pub mod pinned_release;
pub mod installer_no_deps;
pub mod guard_registration;
pub mod kit_ref_liveness;
pub mod npm_publish_spec;
pub mod text;
pub mod trajectory_fresh;
pub mod value_rollup_fresh;
pub mod product_statement_fresh;
pub mod license_line;
pub mod gap_inbox_neutrality;
pub mod identity;
pub mod install_claim;
pub mod install_disposition;
pub mod install_docs;
pub mod kit_registration;
pub mod kit_roots_dialect;
pub mod knob_citation;
pub mod knob_default_coupling;
pub mod leftover_files;
pub mod lesson_disposition;
pub mod lifecycle_registration;
pub mod llms_fresh;
pub mod manifest_count;
pub mod manifest_temporal;
pub mod marked_block_fresh;
pub mod md_refs;
pub mod md_line_width;
pub mod md_unwrapped;
pub mod measured_claim;
pub mod member_command;
pub mod memory_off;
pub mod merge_attrs;
pub mod path_dialect;
pub mod path_names;
pub mod pipe_membership;
pub mod pipefail_readers;
pub mod procedure_declaration;
pub mod script_preflight;
pub mod site_count;
pub mod migration_guard;
pub mod exec_write;
pub mod rust_orphan_module;
pub mod plugin_parity;
pub mod packed_links;
pub mod payload_claim;
pub mod pendency_contradiction;
pub mod portability_floor;
pub mod projection_roster;
pub mod producer_liveness;
pub mod prose_enum;
pub mod prose_bounds;
pub mod prose_tells;
pub mod provenance_seam;
pub mod queue_entry_budget;
pub mod queue_hygiene;
pub mod queue_prose_precondition;
pub mod queue_sections;
pub mod queue_slug_liveness;
pub mod queue_wrap;
pub mod readme_roster;
pub mod reads_couples;
pub mod release_bump;
pub mod release_table_fresh;
pub mod hook_knobs_fresh;
pub mod roadmap_fresh;
pub mod root_tiering;
pub mod rule_citation;
pub mod rule_id_coverage;
pub mod scaffold_marker;
pub mod scratch_citation;
pub mod settings_paths;
pub mod settings_pins;
pub mod settings_pins_parity;
pub mod settings_scope;
pub mod psscriptanalyzer;
pub mod shellcheck;
pub mod shim_restatement;
pub mod skill_binding;
pub mod smoke_entry_guard;
pub mod spec_derivable_section;
pub mod spec_dod_singleton;
pub mod spec_embedded_source;
pub mod spec_fence_balance;
pub mod spec_pointer;
pub mod stage_entry;
pub mod stage_evidence;
pub mod stage_skill_coverage;
pub mod stamp_subject;
pub mod surface_duplication;
pub mod support_table_fresh;
pub mod surface_ratchet;
pub mod context_load;
pub mod survey_record;
pub mod tag_lead_line;
pub mod task_conservation;
pub mod task_label_resolution;
pub mod task_path_claim;
pub mod todo_task_liveness;
pub mod task_names;
pub mod template_copy_parity;
pub mod template_registry_parity;
pub mod test_control;
pub mod test_hermetic;
pub mod tightened_gates_grammar;
pub mod release_declaration_parity;
pub mod release_change_declared;
pub mod release_assets;
pub mod release_body;
pub mod supersession;
pub mod tracking_claim;
pub mod tree_terms;
pub mod unmarked_claim;
pub mod workflow_tiering;

pub type GateFn = fn(&[String]) -> i32;

// spec: gate-sdk/SPEC.md §check-reads-couples — one declared walk root: the root, its filter, its
// prune, and the ground a `?` root is declared on — empty on every other root, and the const
// assertion below the registry refuses either mistake at compile time.
pub type RootDecl = (&'static str, &'static str, &'static str, &'static str);

// spec: gate-sdk/SPEC.md §check-reads-couples — the third element is the member's declared
// walk roots, the data `--reads` prints, each paired with the name of the knob whose value
// filters that root by basename — empty for an unfiltered root, un-omittable by construction.
// spec: gate-sdk/SPEC.md §lib/gate.sh — the fourth element is the member's declared knob
// reads, the data the knob-file derivation reads its couples from. Un-omittable by the same construction.
// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the fifth element is the declaring
// root, `--list`'s second column: a kit's directory basename, or `-` where the consumer's own
// gates directory declares the member. Un-omittable, and held to the tree by the test below.
// spec: gate-sdk/SPEC.md §The `# graph:` manifest — the sixth element is the member's external
// program requirements, the data `--needs` prints, in the third element's own two-field shape.
// Un-omittable by that construction, and held to executed behavior by unit test A below.
pub type GateEntry = (
    &'static str,
    GateFn,
    &'static [RootDecl],
    &'static [&'static str],
    &'static str,
    &'static [(&'static str, &'static str)],
);

// spec: canon-kit/SPEC.md §The shared spec adapters — `spec::manifest_files`' branch set: the configured corpus
// and the prose surface it adds, declared once for the members that call it
// spec: gate-sdk/SPEC.md §check-reads-couples — each branch declares, the fallback under its selector's guard
macro_rules! manifest_roots {
    ($($lead:expr),*) => {
        &[
            $($lead,)*
            (".", "glob:knob:CANON_KIT_MANIFEST_FILES", "", ""),
            (".", "else:CANON_KIT_MANIFEST_FILES:name:knob:CANON_KIT_SPEC_NAME", crate::spec::CANON_SPEC_PRUNE_DECL, ""),
            (".", "else:CANON_KIT_MANIFEST_FILES:name:lit:README.md", "", ""),
            (".", "else:CANON_KIT_MANIFEST_FILES:name:lit:CLAUDE.md", "", ""),
            (".", "glob:knob:CANON_KIT_PROSE_SURFACE_GLOBS", "", ""),
        ]
    };
}

const MANIFEST_ROOTS: &[RootDecl] = manifest_roots!();

// spec: canon-kit/SPEC.md §The shared spec adapters — `spec::comment_surface`'s two runtime branches,
// and the actions tier declared unconditionally because the walk it over-approximates is guarded by a
// selector resolving `on`, which the `else:` form cannot spell
const COMMENT_SURFACE_ROOTS: &[RootDecl] = &[
    (".", "glob:knob:CANON_KIT_COMMENT_SURFACE", "", ""),
    (".", "else:CANON_KIT_COMMENT_SURFACE:ext:lit:sh,gate", "", ""),
    (".", "ext:lit:yml,yaml", "", ""),
];

// spec: canon-kit/SPEC.md §The shared spec adapters — a member's own selector ahead of the shared
// one, which it reads only where its own is empty; the shared derived branch stays guarded by the shared
// selector alone, so a set per-gate knob over-declares that walk
macro_rules! own_surface_roots {
    ($own:literal $(, $lead:expr)* $(,)?) => {
        &[
            $($lead,)*
            (".", concat!("glob:knob:", $own), "", ""),
            (".", concat!("else:", $own, ":glob:knob:CANON_KIT_COMMENT_SURFACE"), "", ""),
            (".", "else:CANON_KIT_COMMENT_SURFACE:ext:lit:sh,gate", "", ""),
            (".", "ext:lit:yml,yaml", "", ""),
        ]
    };
}

const TODO_TASK_SURFACE_ROOTS: &[RootDecl] = own_surface_roots!("CANON_KIT_TODO_TASK_SURFACE");
const DEPRECATION_SURFACE_ROOTS: &[RootDecl] = own_surface_roots!("CANON_KIT_DEPRECATION_SURFACE");

// spec: canon-kit/SPEC.md §check-comment-tier — the comment surface beside each rule family's
// declaring set, whose walk is the one `check-rule-id-coverage` makes
const COMMENT_TIER_ROOTS: &[RootDecl] = &[
    (".", "glob:knob:CANON_KIT_COMMENT_SURFACE", "", ""),
    (".", "else:CANON_KIT_COMMENT_SURFACE:ext:lit:sh,gate", "", ""),
    (".", "ext:lit:yml,yaml", "", ""),
    (".", "glob:knob:CANON_KIT_RULE_ID_DECLARE_GLOBS", "", ""),
    (".", "glob:knob:CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS.globs", "", ""),
];

// spec: gate-sdk/SPEC.md §check-reads-couples — `MANIFEST_ROOTS` and the own-surface roots
// together: this member walks twice, through both shared helpers, and a declaration per member
// rather than per walk is what drops the second walk silently.
const SPEC_POINTER_ROOTS: &[RootDecl] = own_surface_roots![
    "CANON_KIT_SPEC_POINTER_SURFACE",
    (".", "glob:knob:CANON_KIT_MANIFEST_FILES", "", ""),
    (".", "else:CANON_KIT_MANIFEST_FILES:name:knob:CANON_KIT_SPEC_NAME", crate::spec::CANON_SPEC_PRUNE_DECL, ""),
    (".", "else:CANON_KIT_MANIFEST_FILES:name:lit:README.md", "", ""),
    (".", "else:CANON_KIT_MANIFEST_FILES:name:lit:CLAUDE.md", "", ""),
    (".", "glob:knob:CANON_KIT_PROSE_SURFACE_GLOBS", "", ""),
];

// spec: evidence-kit/SPEC.md §check-producer-liveness — the unix predicate is one `kill(2)` call
// and spawns nothing; a non-unix build spawns `bash` for the `kill -0` builtin and `ps` for the
// fallback leg, both on the program floor and so uncounted.
#[cfg(unix)]
const PRODUCER_LIVENESS_NEEDS: &[(&str, &str)] = &[];
#[cfg(not(unix))]
const PRODUCER_LIVENESS_NEEDS: &[(&str, &str)] = &[("bash", ""), ("ps", "")];

pub const REGISTRY: &[GateEntry] = &[
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` because each member's scan root is
    // its own first argument with a default, the same variable-first-argument shape the
    // shell parser calls undecidable and skips-and-counts.
    (
        "check-action-pinning",
        action_pinning::run,
        &[(".", "ext:lit:yml,yaml", "", "")],
        crate::walk::prune_knobs!("GATE_SDK_IMAGE_PINNING", "GATE_SDK_DOCKERFILES", "GATE_SDK_IMAGE_REFS"),
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-action-run-shell — the same `?` scan root as its cohort
    // sibling above, and `shellcheck` as the declared dependency criterion 7's wrapper ruling
    // keeps: the program is the rule, so it stays off the payload and on the floor of what the
    // member refuses without.
    (
        "check-action-run-shell",
        action_run_shell::run,
        &[(".", "ext:lit:yml,yaml", "", "")],
        crate::walk::prune_knobs!(),
        "gate-sdk",
        &[("shellcheck", "")],
    ),
    (
        "check-action-run-path",
        action_run_path::run,
        &[(".", "ext:lit:yml,yaml", "", "")],
        crate::walk::prune_knobs!(),
        "gate-sdk",
        &[],
    ),
    (
        "check-action-gh-repo",
        action_gh_repo::run,
        &[(".", "ext:lit:yml,yaml", "", "")],
        crate::walk::prune_knobs!(),
        "gate-sdk",
        &[],
    ),
    (
        "check-action-permissions",
        action_permissions::run,
        &[(".", "ext:lit:yml,yaml", "", "")],
        crate::walk::prune_knobs!(),
        "gate-sdk",
        &[],
    ),
    (
        "check-action-job-ref",
        action_job_ref::run,
        &[(".", "ext:lit:md,yml,yaml", "", "")],
        crate::walk::prune_knobs!("GATE_SDK_JOB_REF_PATTERNS"),
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the queue-kit cohort reads named files
    // rather than walking a tree, so each member declares an empty walk-root set: there is no
    // root for the recorder to observe, and unit test A holds that to executed behavior.
    (
        "check-queue-sections",
        queue_sections::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_REQUIRED_SECTIONS",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_DONE_SECTION",
        ],
        "queue-kit",
        &[],
    ),
    (
        "check-queue-wrap",
        queue_wrap::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_WRAP_BUDGET",
            "QUEUE_KIT_DEFERRED_SECTION",
        ],
        "queue-kit",
        &[],
    ),
    (
        "check-queue-hygiene",
        queue_hygiene::run,
        &[],
        &["QUEUE_KIT_QUEUE_FILE", "QUEUE_KIT_PROSE_LEADS"],
        "queue-kit",
        &[],
    ),
    (
        "check-queue-prose-precondition",
        queue_prose_precondition::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_PRECONDITION_REGEX",
            "QUEUE_KIT_PRECONDITION_PAST_REGEX",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
        ],
        "queue-kit",
        &[],
    ),
    // spec: queue-kit/SPEC.md §The shared queue adapters — a member reading a derived section
    // matcher declares every knob that matcher is computed from
    (
        "check-tag-lead-line",
        tag_lead_line::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_LESSON_TAGS",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
        ],
        "queue-kit",
        &[],
    ),
    (
        "check-task-names",
        task_names::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_DONE_SECTION",
            "QUEUE_KIT_PLACEHOLDER_TOKENS",
            "GATE_SDK_NATIVE_BIN",
        ],
        "queue-kit",
        &[],
    ),
    (
        "check-queue-entry-budget",
        queue_entry_budget::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ENTRY_CAP",
            "QUEUE_KIT_ENTRY_CREDIT_MAX",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "GATE_SDK_NATIVE_BIN",
        ],
        "queue-kit",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` for the one-level root listing, which is
    // the member's second argument with a default; the queue itself is a named file, not a walk
    (
        "check-deferred-board-tags",
        deferred_board_tags::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
        ],
        "queue-kit",
        &[],
    ),
    // spec: queue-kit/SPEC.md §check-task-conservation — the HEAD side comes out of the git object store
    // rather than off the filesystem, so this member walks nothing and declares the same empty
    // set its file-reading siblings above declare
    (
        "check-task-conservation",
        task_conservation::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_DONE_SECTION",
            "QUEUE_KIT_SLUG_MAX",
        ],
        "queue-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §The shared spec adapters — the canon-kit cohort's members all derive their
    // corpus from `spec::manifest_files`, so each declares that derivation's whole knob set
    // beside its own.
    (
        "check-manifest-count",
        manifest_count::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_COUNT_COLLECTIONS",
            "CANON_KIT_COUNT_COLLECTIONS_EXTRA",
            "CANON_KIT_COUNT_WEDGE_WORDS",
            "CANON_KIT_COUNT_ALLOWED_PHRASES",
            "CANON_KIT_TEMPORAL_EXEMPT_PATHS",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-prose-enum — the vocabulary is the command knob's output,
    // and the knob is what tells "none configured" from "configured, declared nothing"
    (
        "check-prose-enum",
        prose_enum::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_ENUM_SETS_CMD",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_ENUM_SETS_CMD")],
    ),
    // spec: canon-kit/SPEC.md §check-measured-claim — born native, so it derives its corpus
    // from its own glob surface rather than from `spec::manifest_files`: the knob set is its
    // surface, its oracle and its span
    (
        "check-measured-claim",
        measured_claim::run,
        &[(".", "glob:knob:CANON_KIT_MEASURED_SURFACE_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_MEASURED_CLAIMS_CMD",
            "CANON_KIT_MEASURED_SURFACE_GLOBS",
            "CANON_KIT_MEASURED_SPAN",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_MEASURED_CLAIMS_CMD")],
    ),
    // spec: gate-sdk/SPEC.md §The canonical-spec `spec_canonical_specs` cohort — two members
    // sharing one corpus derivation, so each declares that derivation's knob set beside its
    // own rule's knobs and nothing else
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` because the scan root is the member's
    // own first argument with a `.` default, the variable-first-argument shape the shell
    // parser calls undecidable
    (
        "check-spec-dod-singleton",
        spec_dod_singleton::run,
        &[(".", "name:knob:CANON_KIT_SPEC_NAME", crate::spec::CANON_SPEC_PRUNE_DECL, "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_DOD_HEADING",
            "CANON_KIT_DOD_MODE",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    (
        "check-spec-derivable-section",
        spec_derivable_section::run,
        &[(".", "name:knob:CANON_KIT_SPEC_NAME", crate::spec::CANON_SPEC_PRUNE_DECL, "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_BANNED_HEADINGS",
            "CANON_KIT_DERIVABLE_DENSITY",
            "CANON_KIT_DERIVABLE_POINTER_REGEX",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The POSIX ERE matcher — the ERE cohort: the marker vocabulary
    // is a consumer ERE array, so this member declares it beside the shared corpus
    // derivation's own knob set and compiles every pattern through the engine
    (
        "check-manifest-temporal",
        manifest_temporal::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_TEMPORAL_MARKERS",
            "CANON_KIT_TEMPORAL_MARKERS_EXTRA",
            "CANON_KIT_TEMPORAL_EXEMPT_SECTIONS",
            "CANON_KIT_TEMPORAL_EXEMPT_PATHS",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-pendency-contradiction — the manifest set, read with the two
    // construction vocabularies and their extras
    (
        "check-pendency-contradiction",
        pendency_contradiction::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_PENDENCY_PENDING",
            "CANON_KIT_PENDENCY_PENDING_EXTRA",
            "CANON_KIT_PENDENCY_LANDED",
            "CANON_KIT_PENDENCY_LANDED_EXTRA",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §The shared spec adapters — the emitter-backed vocabulary is the
    // command knob's id/pattern output, and the knob is what tells "none configured"
    // from "configured, declared nothing", the two clean skips this member reports apart
    (
        "check-install-claim",
        install_claim::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_MDREF_EXCLUDE",
            "CANON_KIT_INSTALL_CLAIM_EXCLUDE",
            "CANON_KIT_INSTALL_TRANSPORTS_CMD",
            "CANON_KIT_INSTALL_SECTION_RE",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_INSTALL_TRANSPORTS_CMD")],
    ),
    // spec: canon-kit/SPEC.md §check-unmarked-claim — born native beside its family, and it
    // derives its corpus from check-measured-claim's glob surface rather than from
    // `spec::manifest_files`: the knob set is that surface, the class command and the span
    // whose claim a full-line marker discharges
    (
        "check-unmarked-claim",
        unmarked_claim::run,
        &[(".", "glob:knob:CANON_KIT_MEASURED_SURFACE_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_CLAIM_CLASSES_CMD",
            "CANON_KIT_MEASURED_SURFACE_GLOBS",
            "CANON_KIT_MEASURED_SPAN",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_CLAIM_CLASSES_CMD")],
    ),
    (
        "check-payload-claim",
        payload_claim::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_MDREF_EXCLUDE",
            "CANON_KIT_PAYLOAD_CLAIM_EXCLUDE",
            "CANON_KIT_PAYLOAD_CLAIMS_CMD",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_PAYLOAD_CLAIMS_CMD")],
    ),
    // spec: gate-sdk/SPEC.md §Meta-gate conservation for the binary substrate — a
    // substrate-sensitive member by reverse trigger only: its `couples=` reaches gate
    // declaration paths, but the corpus it scans is the governed-doc set
    (
        "check-docs-cmd",
        docs_cmd::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_MDREF_EXCLUDE",
            "CANON_KIT_TEMPORAL_EXEMPT_SECTIONS",
            "CANON_KIT_TEMPORAL_EXEMPT_PATHS",
            "CANON_KIT_AMENDMENT_GLOB",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-docs-restatement-parity — the page corpus is the knob's glob
    // walk, each page's source its mapped file or the README beside it
    (
        "check-docs-restatement-parity",
        docs_restatement_parity::run,
        &[(".", "glob:knob:CANON_KIT_RESTATEMENT_PAGES", "", "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_RESTATEMENT_PAGES",
            "CANON_KIT_RESTATEMENT_SOURCES",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-restatement-patterns — the read surfaces are the knob's glob walk
    (
        "check-restatement-patterns",
        restatement_patterns::run,
        &[(".", "glob:knob:CANON_KIT_RESTATEMENT_PATTERN_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_RESTATEMENT_PATTERN_GLOBS",
            "CANON_KIT_RESTATEMENT_PATTERNS",
            "CANON_KIT_ENFORCEMENT_CATALOGS",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-docs-page-repeat — the page corpus and the chrome are each a
    // knob's glob walk
    (
        "check-docs-page-repeat",
        docs_page_repeat::run,
        &[
            (".", "glob:knob:CANON_KIT_PAGE_REPEAT_PAGES", "", ""),
            (".", "glob:knob:CANON_KIT_PAGE_REPEAT_CHROME", "", ""),
        ],
        crate::walk::prune_knobs!(
            "CANON_KIT_PAGE_REPEAT_PAGES",
            "CANON_KIT_PAGE_REPEAT_MIN_WORDS",
            "CANON_KIT_PAGE_REPEAT_CHROME",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-duplicate-text — the compared files are the knob's glob walk
    (
        "check-duplicate-text",
        duplicate_text::run,
        &[(".", "glob:knob:CANON_KIT_DUPLICATE_TEXT_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_DUPLICATE_TEXT_GLOBS",
            "CANON_KIT_DUPLICATE_TEXT_EXCLUDE",
            "CANON_KIT_DUPLICATE_TEXT_MIN_WORDS",
            "CANON_KIT_DUPLICATE_TEXT_WITHIN_FILE",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-command-liveness — the read files are the knob's glob walk
    (
        "check-command-liveness",
        command_liveness::run,
        &[(".", "glob:knob:CANON_KIT_COMMAND_LIVENESS_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_COMMAND_LIVENESS_GLOBS",
            "CANON_KIT_COMMAND_LIVENESS_EXCLUDE",
            "CANON_KIT_COMMAND_LIVENESS_VERBS_FILE",
            "CANON_KIT_COMMAND_LIVENESS_VERBS_CMD",
            "CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT",
            "CANON_KIT_COMMAND_LIVENESS_PATH",
            "CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS",
            "CANON_KIT_COMMAND_LIVENESS_FLAGS",
            "CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_COMMAND_LIVENESS_VERBS_CMD")],
    ),
    // spec: canon-kit/SPEC.md §check-docs-page-length — the page corpus is the knob's glob walk
    (
        "check-docs-page-length",
        docs_page_length::run,
        &[(".", "glob:knob:CANON_KIT_PAGE_LENGTH_PAGES", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_PAGE_LENGTH_PAGES",
            "CANON_KIT_PAGE_LENGTH_EXCLUDE",
            "CANON_KIT_PAGE_LENGTH_MAX_WORDS",
            "CANON_KIT_PAGE_LENGTH_CEILING_FILE",
            "CANON_KIT_PAGE_LENGTH_STALE_EXCLUDE",
            "CANON_KIT_LINK_ROOT",
            "GATE_SDK_NATIVE_BIN",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-citation-link — the page corpus is the knob's glob walk
    (
        "check-citation-link",
        citation_link::run,
        &[(".", "glob:knob:CANON_KIT_CITATION_LINK_PAGES", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_CITATION_LINK_PAGES",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-task-path-claim — the task lists are the knob's glob walk; a
    // path token is a stat, not a walk
    (
        "check-task-path-claim",
        task_path_claim::run,
        &[(".", "glob:knob:CANON_KIT_TASK_LIST_GLOBS", "", "")],
        crate::walk::prune_knobs!("CANON_KIT_TASK_LIST_GLOBS"),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-task-label-resolution — the task lists are the knob's glob walk;
    // each list's own directory is a single-level listing, which descends nothing
    (
        "check-task-label-resolution",
        task_label_resolution::run,
        &[(".", "glob:knob:CANON_KIT_TASK_LIST_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_TASK_LIST_GLOBS",
            "CANON_KIT_TASK_LABEL_CITES",
            "CANON_KIT_TASK_LABEL_DEFINES",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-rule-id-coverage — a family's declaring files and spec files are
    // its own pair's glob walk on each side, else the shared knob's
    (
        "check-rule-id-coverage",
        rule_id_coverage::run,
        &[
            (".", "glob:knob:CANON_KIT_RULE_ID_DECLARE_GLOBS", "", ""),
            (".", "glob:knob:CANON_KIT_RULE_ID_SPEC_GLOBS", "", ""),
            (".", "glob:knob:CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS.globs", "", ""),
            (".", "glob:knob:CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS.globs", "", ""),
        ],
        crate::walk::prune_knobs!(
            "CANON_KIT_RULE_ID_DECLARE_GLOBS",
            "CANON_KIT_RULE_ID_SPEC_GLOBS",
            "CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS",
            "CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS",
            "CANON_KIT_RULE_ID_DECLARES",
            "CANON_KIT_RULE_ID_CITES",
            "CANON_KIT_RULE_ID_HOMES",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-doc-reach — the roots and the doc set are each knob's glob walk,
    // and the directive surface is `spec::comment_surface`'s
    (
        "check-doc-reach",
        doc_reach::run,
        own_surface_roots![
            "CANON_KIT_SPEC_POINTER_SURFACE",
            (".", "glob:knob:CANON_KIT_REACH_ROOTS", "", ""),
            (".", "glob:knob:CANON_KIT_REACH_GLOBS", "", ""),
        ],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_WORKFLOW_DIR",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_SPEC_POINTER_SURFACE",
            "CANON_KIT_COMMENT_SURFACE",
            "CANON_KIT_COMMENT_ACTIONS",
            "CANON_KIT_DOCS_BLOB_REF",
            "CANON_KIT_REACH_ROOTS",
            "CANON_KIT_REACH_GLOBS",
            "CANON_KIT_REACH_EDGES",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-delta-agreement — the deltas are the pruning walk's markdown
    // files; a base is a stat and a read at the path the delta names, not a walk
    (
        "check-delta-agreement",
        delta_agreement::run,
        &[(".", "ext:lit:md", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_DELTA_PATH",
            "CANON_KIT_DELTA_BASE_DIR",
            "CANON_KIT_DELTA_BASE_ITEM",
            "CANON_KIT_DELTA_PRESENT",
            "CANON_KIT_DELTA_ABSENT",
            "CANON_KIT_DELTA_ITEM",
            "CANON_KIT_DELTA_BASE_REQUIRED",
        ),
        "canon-kit",
        &[],
    ),
    (
        "check-fence-command-head",
        fence_command_head::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_MDREF_EXCLUDE",
            "CANON_KIT_FENCE_PROGRAMS",
            "CANON_KIT_FENCE_PROGRAMS_EXTRA",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-fence-run — `bash` is spawned only when a marked fence exists,
    // and the running binary is placed rather than spawned by this member
    (
        "check-fence-run",
        fence_run::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_NATIVE_BIN",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_MDREF_EXCLUDE",
            "CANON_KIT_FENCE_RUN_PROGRAMS",
        ),
        "canon-kit",
        &[("bash", ""), ("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-fence-paste-unit — the page corpus is the knob's glob walk
    (
        "check-fence-paste-unit",
        fence_paste_unit::run,
        &[(".", "glob:knob:CANON_KIT_FENCE_PASTE_PAGES", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_FENCE_PASTE_PAGES",
        ),
        "canon-kit",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-procedure-declaration — the corpus is the knob's glob walk, and
    // `git` lists the tracked set only when a command declaration is read
    (
        "check-procedure-declaration",
        procedure_declaration::run,
        &[(".", "glob:knob:CANON_KIT_PROCEDURE_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_PROCEDURE_GLOBS",
            "CANON_KIT_PROCEDURE_HEADINGS",
            "CANON_KIT_PROCEDURE_STEPS_MAX",
            "CANON_KIT_COMMAND_LIVENESS_VERBS_FILE",
            "CANON_KIT_COMMAND_LIVENESS_VERBS_CMD",
            "CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT",
            "CANON_KIT_COMMAND_LIVENESS_FLAGS",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_COMMAND_LIVENESS_VERBS_CMD")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` for the reason spelled out at
    // check-spec-fence-balance below: the walk root does not bound the read set
    (
        "check-md-refs",
        md_refs::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_MDREF_EXCLUDE",
            "CANON_KIT_DOCS_BLOB_REF",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — an empty read-root set: the corpus is `git
    // ls-files` over the two pathspec knobs, so no walk exists for the recorder to observe
    (
        "check-md-unwrapped",
        md_unwrapped::run,
        &[],
        &[
            "CANON_KIT_UNWRAP_GLOBS",
            "CANON_KIT_UNWRAP_EXCLUDE",
            "CANON_KIT_UNWRAP_DECLARATION_LEADS",
            "GATE_SDK_NATIVE_BIN",
        ],
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — an empty read-root set: the corpus is `git
    // ls-files` over each element's pathspec, so no walk exists for the recorder to observe
    (
        "check-md-line-width",
        md_line_width::run,
        &[],
        &[
            "CANON_KIT_LINE_WIDTH",
            "CANON_KIT_LINE_WIDTH_EXCLUDE",
            "CANON_KIT_UNWRAP_GLOBS",
            "CANON_KIT_UNWRAP_EXCLUDE",
            "CANON_KIT_QUEUE_FILE",
        ],
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §Fail-closed contract — a git-spawning member, reaching its
    // child through `proc::run` alone
    (
        "check-tracking-claim",
        tracking_claim::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — an empty read-root set: this member reads
    // named files and one directory listing per resolve dir, and every corpus it covers comes out
    // of `git ls-files` rather than a walk. The sentinel is what carries the filter-knob union.
    (
        "check-reads-couples",
        reads_couples::run,
        &[],
        crate::walk::prune_knobs!(
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            EVERY_FILTER_KNOB,
            crate::registry::EVERY_COUPLES_KNOB,
        ),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — an empty read-root set: the pairing is one
    // pathname expansion per kit root resolved under the scan root plus a named-file probe per
    // pair, and neither descends
    (
        "check-template-copy-parity",
        template_copy_parity::run,
        &[],
        &["GATE_SDK_GATES_DIR", "GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — three walks at one root, declared per walk; the
    // source-candidate walk's filter is the `file-globs` field of `CANON_KIT_EMBED_LANGS`' elements
    (
        "check-spec-embedded-source",
        spec_embedded_source::run,
        &[(".", "name:knob:CANON_KIT_AMENDMENT_GLOB", "", ""), (".", "name:knob:CANON_KIT_SPEC_NAME", crate::spec::CANON_SPEC_PRUNE_DECL, ""), (".", "name:knob:CANON_KIT_EMBED_LANGS.file-globs", "", "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_AMENDMENT_GLOB",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_EMBED_LANGS",
            "CANON_KIT_EMBED_ILLUSTRATIVE",
            "CANON_KIT_EMBED_THRESHOLD",
            "CANON_KIT_EMBED_MINLINES",
            "CANON_KIT_EMBED_WIRE_KIND",
            "CANON_KIT_QUEUE_FILE",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — an empty read-root set: the member resolves
    // its corpus by one-level pathname expansion over each listed directory and descends into
    // none, so there is no walk root for the recorder to observe
    (
        "check-gate-exemption-tasks",
        gate_exemption_tasks::run,
        &[],
        crate::walk::prune_knobs!(
            "GATE_SDK_QUEUE_FILE",
            "GATE_SDK_TASK_LOOKUP_CMD",
            "GATE_SDK_TASK_LOOKUP_TIMEOUT",
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_NATIVE_CRATE",
            "GATE_SDK_EXEMPTION_WIDTH",
            "GATE_SDK_LEXICON_EXEMPT",
            "GATE_SDK_LEFTOVER_ALLOW",
            "GATE_SDK_TREE_TERMS_PRUNE_PATHS",
            "CANON_KIT_MDREF_EXCLUDE",
            "CANON_KIT_UNWRAP_EXCLUDE",
            "CANON_KIT_LINE_WIDTH_EXCLUDE",
            "CANON_KIT_PAGE_LENGTH_EXCLUDE",
            "CANON_KIT_DUPLICATE_TEXT_EXCLUDE",
            "CANON_KIT_COMMAND_LIVENESS_EXCLUDE",
            "CANON_KIT_RETIRED_SPELLING_EXCLUDE",
            "CANON_KIT_SEAM_COMPLETE_EXCLUDE",
            "CANON_KIT_TEMPORAL_EXEMPT_PATHS",
            "CANON_KIT_INSTALL_CLAIM_EXCLUDE",
            "CANON_KIT_PAYLOAD_CLAIM_EXCLUDE",
            "CANON_KIT_COMMENT_WHITELIST",
            "SITE_KIT_EXEMPT_PATHS",
        ),
        "gate-sdk",
        &[("git", ""), ("?", "GATE_SDK_TASK_LOOKUP_CMD")],
    ),
    // spec: canon-kit/SPEC.md §check-prose-tells — `?` because the scan root is the member's own
    // first argument with a default; each consumer-extended vocabulary declares its base and its
    // `_EXTRA` knob, the union the member takes
    (
        "check-prose-tells",
        prose_tells::run,
        &[
            (".", "glob:knob:CANON_KIT_PROSE_TELL_GLOBS", "", ""),
            (".", "glob:knob:CANON_KIT_PROSE_TELL_ABSENCE_GLOBS", "", ""),
        ],
        crate::walk::prune_knobs!(
            "CANON_KIT_PROSE_TELL_GLOBS",
            "CANON_KIT_PROSE_TELL_ABSENCE_GLOBS",
            "CANON_KIT_PROSE_TELL_ABSENCE_TOKENS",
            "CANON_KIT_PROSE_TELL_ABSENCE_TOKENS_EXTRA",
            "CANON_KIT_PROSE_TELL_ABSENCE_OPENERS",
            "CANON_KIT_PROSE_TELL_ABSENCE_OPENERS_EXTRA",
            "CANON_KIT_PROSE_TELL_PHRASES",
            "CANON_KIT_PROSE_TELL_PHRASES_EXTRA",
            "CANON_KIT_PROSE_TELL_ABBR_ALLOW",
            "CANON_KIT_PROSE_TELL_ABBR_ALLOW_EXTRA",
            "CANON_KIT_PROSE_TELL_EMDASH_MAX",
            "CANON_KIT_PROSE_TELL_CONTRAST_MAX",
            "CANON_KIT_PROSE_TELL_RHYTHM_MIN_SENTENCES",
            "CANON_KIT_PROSE_TELL_RHYTHM_CV_MIN",
            "CANON_KIT_PROSE_TELL_TRICOLON_MAX",
            "CANON_KIT_PROSE_TELL_TRICOLON_PER_WORDS",
            "CANON_KIT_PROSE_TELL_ABBR_MIN_LEN",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-prose-bounds — `?` because the scan root is the member's own
    // first argument with a default; the ceiling is one named file, read rather than walked
    (
        "check-prose-bounds",
        prose_bounds::run,
        &[(".", "glob:knob:CANON_KIT_PROSE_BOUND_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_PROSE_BOUND_GLOBS",
            "CANON_KIT_PROSE_BOUND_SENTENCE_MAX",
            "CANON_KIT_PROSE_BOUND_PARAGRAPH_MAX",
            "CANON_KIT_PROSE_BOUND_REPEAT_WORDS",
            "CANON_KIT_PROSE_BOUND_REPEAT_MIN",
            "CANON_KIT_PROSE_BOUND_SECTION_MAX",
            "CANON_KIT_PROSE_BOUND_CEILING_FILE",
            "GATE_SDK_NATIVE_BIN",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-provenance-seam — the kit SPECs are one named file per kit
    // root, read rather than walked; the seam surfaces and the completeness set are walked
    (
        "check-provenance-seam",
        provenance_seam::run,
        &[
            (".", "glob:knob:CANON_KIT_SEAM_SURFACE_GLOBS", "", ""),
            (".", "glob:knob:CANON_KIT_SEAM_COMPLETE_GLOBS", "", ""),
        ],
        &[
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_GATES_DIR",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_QUEUE_FILE",
            "CANON_KIT_SEAM_AUTHORITY_MARKERS",
            "CANON_KIT_SEAM_AUTHORITY_MARKERS_EXTRA",
            "CANON_KIT_SEAM_AGENT_FILES",
            "CANON_KIT_SEAM_PRIVATE_SURFACES",
            "CANON_KIT_SEAM_SLUG_MIN_LEN",
            "CANON_KIT_SEAM_HEX_ALLOW",
            "CANON_KIT_SEAM_SURFACE_GLOBS",
            "CANON_KIT_SEAM_COMPLETE_GLOBS",
            "CANON_KIT_SEAM_COMPLETE_EXCLUDE",
            EVERY_COLLECTION_KNOB,
        ],
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-knob-default-coupling — the kit-root walk is one `?` and
    // not one per kit: the roster's members and its arity both come from a knob, so no literal
    // root here could be anything but a second spelling of that knob's resolved value.
    (
        "check-knob-default-coupling",
        knob_default_coupling::run,
        &[("?", "", "", "dynamic@src/gates/knob_default_coupling.rs:rule")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_DEFAULT_COUPLING_WINDOW",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-knob-citation — the second consumer of the kit-root
    // mechanism inside this cohort: it calls it directly for its prefix roster, not only
    // through the manifest derivation, which is why the Rust form is a shared function
    (
        "check-knob-citation",
        knob_citation::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_KNOB_CITATION_REACH",
            "CANON_KIT_KNOB_CITATION_LITERAL_SPAN",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` rather than the literal `.` the walk
    // starts from: a concrete root asserts the member's `couples=` covers every tracked file
    // under it, and these members read a filtered subset the root does not bound
    (
        "check-spec-fence-balance",
        spec_fence_balance::run,
        MANIFEST_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_QUEUE_FILE",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §The shared spec adapters — the `spec_comment_surface` cohort: four members on
    // one corpus derivation, so each declares that derivation's whole knob set beside its own,
    // `GATE_SDK_WORKFLOW_DIR` among them because the corpus takes that directory's tracked tier
    // spec: gate-sdk/SPEC.md §check-reads-couples — one `?` for the derivation's two walk call
    // sites: both are anchored at the member's own first argument, so the recorder observes one
    (
        "check-comment-tier",
        comment_tier::run,
        COMMENT_TIER_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_WORKFLOW_DIR",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_COMMENT_SURFACE",
            "CANON_KIT_COMMENT_ACTIONS",
            "CANON_KIT_COMMENT_MACHINE",
            "CANON_KIT_COMMENT_REASON",
            "CANON_KIT_COMMENT_POSITIONAL",
            "CANON_KIT_COMMENT_WHITELIST",
            "CANON_KIT_COMMENT_RUN_CAP",
            "CANON_KIT_COUNT_COLLECTIONS",
            "CANON_KIT_COUNT_COLLECTIONS_EXTRA",
            "CANON_KIT_COUNT_WEDGE_WORDS",
            "CANON_KIT_COUNT_ALLOWED_PHRASES",
            "CANON_KIT_RULE_ID_DECLARE_GLOBS",
            "CANON_KIT_RULE_ID_SPEC_GLOBS",
            "CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS",
            "CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS",
            "CANON_KIT_RULE_ID_DECLARES",
            "CANON_KIT_RULE_ID_CITES",
            "CANON_KIT_RULE_ID_HOMES",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-spec-pointer — the second corpus this member derives is the
    // manifest set, so both derivations' knob sets ride together
    (
        "check-spec-pointer",
        spec_pointer::run,
        SPEC_POINTER_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_WORKFLOW_DIR",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
            "CANON_KIT_SPEC_POINTER_SURFACE",
            "CANON_KIT_COMMENT_SURFACE",
            "CANON_KIT_COMMENT_ACTIONS",
            "CANON_KIT_COMMENT_WHITELIST",
            "CANON_KIT_SPEC_POINTER_TITLE_ONCE",
            "CANON_KIT_SPEC_POINTER_EXTERNAL",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §The shared spec adapters — the queue-resolution pass both liveness members
    // read is a second shared derivation, so each declares the section vocabulary it is
    // computed from beside the corpus knobs
    (
        "check-todo-task-liveness",
        todo_task_liveness::run,
        TODO_TASK_SURFACE_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_WORKFLOW_DIR",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_TODO_TASK_SURFACE",
            "CANON_KIT_COMMENT_SURFACE",
            "CANON_KIT_COMMENT_ACTIONS",
            "CANON_KIT_QUEUE_FILE",
            "CANON_KIT_ACTIVE_SECTIONS",
            "CANON_KIT_DEFERRED_SECTION",
            "CANON_KIT_ICEBOX_SECTION",
            "CANON_KIT_TASK_LOOKUP_CMD",
            "CANON_KIT_TASK_LOOKUP_TIMEOUT",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_TASK_LOOKUP_CMD")],
    ),
    // spec: canon-kit/SPEC.md §check-amendment-queue — the amendment finder is the walk, and its
    // scan root is this member's *second* argument with a `.` default, so the root stays the `?`
    // the cohort declares; the feature set joins the vocabulary because only this member reads it
    (
        "check-amendment-queue",
        amendment_queue::run,
        &[(".", "name:knob:CANON_KIT_AMENDMENT_GLOB", "", "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_AMENDMENT_GLOB",
            "CANON_KIT_QUEUE_FILE",
            "CANON_KIT_FEATURE_SECTIONS",
            "CANON_KIT_ACTIVE_SECTIONS",
            "CANON_KIT_DEFERRED_SECTION",
            "CANON_KIT_ICEBOX_SECTION",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-amendment-update-target — the amendment finder is the walk
    // and the scan root is this member's own first argument with a `.` default, so the root stays
    // the `?` the cohort declares; the knob set is `spec::amendments`' and the queue knob, whose
    // holder it walks too, because the two heading names are kit constants rather than config
    (
        "check-amendment-update-target",
        amendment_update_target::run,
        &[(".", "name:knob:CANON_KIT_AMENDMENT_GLOB", "", "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_AMENDMENT_GLOB",
            "CANON_KIT_QUEUE_FILE",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: canon-kit/SPEC.md §check-amendment-retired-spelling — the amendment finder is the
    // walk behind the cohort's `?`; the `git ls-files` corpus adds the dependency, not a root
    (
        "check-amendment-retired-spelling",
        amendment_retired_spelling::run,
        &[(".", "name:knob:CANON_KIT_AMENDMENT_GLOB", "", "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_AMENDMENT_GLOB",
            "CANON_KIT_RETIRED_SPELLING_EXCLUDE",
            "CANON_KIT_QUEUE_FILE",
        ),
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The POSIX ERE matcher — the marker vocabulary is a consumer array
    // joined into an alternation and interpreted, so this member compiles it through the engine
    (
        "check-deprecation-task",
        deprecation_task::run,
        DEPRECATION_SURFACE_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_WORKFLOW_DIR",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_DEPRECATION_SURFACE",
            "CANON_KIT_COMMENT_SURFACE",
            "CANON_KIT_COMMENT_ACTIONS",
            "CANON_KIT_DEPRECATION_MARKERS",
            "CANON_KIT_QUEUE_FILE",
            "CANON_KIT_ACTIVE_SECTIONS",
            "CANON_KIT_DEFERRED_SECTION",
            "CANON_KIT_ICEBOX_SECTION",
            "CANON_KIT_TASK_LOOKUP_CMD",
            "CANON_KIT_TASK_LOOKUP_TIMEOUT",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_TASK_LOOKUP_CMD")],
    ),
    // spec: canon-kit/SPEC.md §check-supersession — the amendment finder is the one walk, held out of the
    // spelling corpus; the record is read by its knob and the corpus is a `git ls-files` listing
    (
        "check-supersession",
        supersession::run,
        &[(".", "name:knob:CANON_KIT_AMENDMENT_GLOB", "", "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_AMENDMENT_GLOB",
            "CANON_KIT_RETIRED_SPELLING_EXCLUDE",
            "CANON_KIT_SUPERSESSION_FILE",
            "CANON_KIT_SUPERSESSION_PROBE_CMD",
            "CANON_KIT_SUPERSESSION_PROBE_TIMEOUT",
            "CANON_KIT_QUEUE_FILE",
            "CANON_KIT_ACTIVE_SECTIONS",
            "CANON_KIT_DEFERRED_SECTION",
            "CANON_KIT_ICEBOX_SECTION",
            "CANON_KIT_TASK_LOOKUP_CMD",
            "CANON_KIT_TASK_LOOKUP_TIMEOUT",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_SUPERSESSION_PROBE_CMD"), ("?", "CANON_KIT_TASK_LOOKUP_CMD")],
    ),
    // spec: canon-kit/SPEC.md §check-scaffold-marker — the comment surface's walk, read against the
    // merge base; the lookup command is the only task source it reads, so no queue knob joins
    (
        "check-scaffold-marker",
        scaffold_marker::run,
        COMMENT_SURFACE_ROOTS,
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_WORKFLOW_DIR",
            "GATE_SDK_BASE_REF",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_COMMENT_SURFACE",
            "CANON_KIT_COMMENT_ACTIONS",
            "CANON_KIT_SCAFFOLD_ITEM_CMD",
            "CANON_KIT_TASK_LOOKUP_CMD",
            "CANON_KIT_TASK_LOOKUP_TIMEOUT",
        ),
        "canon-kit",
        &[("git", ""), ("?", "CANON_KIT_SCAFFOLD_ITEM_CMD"), ("?", "CANON_KIT_TASK_LOOKUP_CMD")],
    ),
    (
        "check-roadmap-fresh",
        roadmap_fresh::run,
        &[],
        // spec: queue-kit/SPEC.md §check-roadmap-fresh — the consumer's horizons and tracks are knobs;
        // the crate ships the <horizon>/<track> grammar and not one configured value.
        // The section trio comes with the shared adapter, which scopes its scan to live entries.
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_HORIZONS",
            "QUEUE_KIT_TRACKS",
            "QUEUE_KIT_ROADMAP_FILE",
            "QUEUE_KIT_ROADMAP_MARKER",
            "GATE_SDK_NATIVE_BIN",
        ],
        "queue-kit",
        &[("date", ""), ("git", "")],
    ),
    (
        "check-queue-slug-liveness",
        queue_slug_liveness::run,
        &[
            (".", "glob:knob:QUEUE_KIT_PROSE_SURFACE_GLOBS", "", ""),
            (".", "glob:knob:QUEUE_KIT_CITATION_SURFACE_GLOBS", "", ""),
        ],
        crate::walk::prune_knobs!(
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_PROSE_SURFACE_GLOBS",
            "QUEUE_KIT_CITATION_SURFACE_GLOBS",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_DONE_SECTION",
        ),
        "queue-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The kit-roots `gate_kit_roots` cohort — five members sharing one
    // corpus derivation, the kit roots, so each declares the override they are computed from and
    // nothing more
    // spec: gate-sdk/SPEC.md §check-reads-couples — an empty walk-root set for the two members
    // that probe fixed literal paths rather than listing a directory: there is no root for the
    // recorder to observe, the shape the queue-kit cohort's file readers already declare.
    (
        "check-kit-registration",
        kit_registration::run,
        &[],
        &[
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_REGISTRY_DOC",
            "GATE_SDK_RUNNER_DOC",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-kit-roots-dialect — the cohort's executable form: it vendors a
    // kit tree twice and re-runs the arms through the binary itself, so the roots it walks are the
    // scratch vendorings rather than this tree and the recorder observes none of this repo's
    (
        "check-kit-roots-dialect",
        kit_roots_dialect::run,
        &[],
        &[
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_TESTS_DIR",
        ],
        "-",
        &[("git", ""), ("?", "GATE_SDK_NATIVE_BIN")],
    ),
    (
        "check-smoke-entry-guard",
        smoke_entry_guard::run,
        &[],
        &["GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — one walk, whose root is the repository toplevel
    // or the positional a fixture case relocates it to: neither is a path this table can spell, which
    // is the undecidable answer this line kind exists for
    (
        "check-door-binding",
        door_binding::run,
        &[("?", "", "", "dynamic@src/gates/door_binding.rs:walk_tree")],
        &["GATE_SDK_KIT_DIRS", "GATE_SDK_WORKFLOW_DIR", "GUARD_KIT_DOOR_ROOTS"],
        "guard-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` because the listed directory set is the
    // member's own positional arguments with a kit-root-derived default: neither the count nor
    // the paths are statically bounded, which is the undecidable answer this line kind exists for
    (
        "check-test-hermetic",
        test_hermetic::run,
        &[("?", "", "", "dynamic@src/gates/test_hermetic.rs:scan_tests")],
        &["GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[],
    ),
    (
        "check-assertion-strength",
        assertion_strength::run,
        &[("?", "", "", "dynamic@src/gates/assertion_strength.rs:run")],
        &["GATE_SDK_KIT_DIRS", "GATE_SDK_ASSERTION_STRENGTH_WINDOW"],
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — one `?` and not one per kit: the whole
    // `templates/*.list` listing goes through a single walk anchored at the scan root, which is
    // the member's own first argument with a default
    (
        "check-template-registry-parity",
        template_registry_parity::run,
        &[("?", "", "", "dynamic@src/gates/template_registry_parity.rs:listed")],
        &["GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — the
    // lifecycle-kit cohort shares a config surface rather than a corpus walk, so each member
    // declares its own knobs plus every knob a shared derivation it calls is computed from
    (
        "check-stage-skill-coverage",
        stage_skill_coverage::run,
        &[("?", "", "", "dynamic@src/gates/stage_skill_coverage.rs:run")],
        &["LIFECYCLE_KIT_SKILLS_DIR", "LIFECYCLE_KIT_STAGES", "LIFECYCLE_KIT_STAGE_EXECUTOR"],
        "lifecycle-kit",
        &[],
    ),
    (
        "check-skill-binding",
        skill_binding::run,
        &[("?", "", "", "dynamic@src/gates/skill_binding.rs:run")],
        &["LIFECYCLE_KIT_SKILLS_DIR"],
        "lifecycle-kit",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — an empty walk-root set for the members
    // that read named files rather than listing a directory: there is no root for the
    // recorder to observe, the shape the queue-kit cohort's file readers declare
    (
        "check-lifecycle-registration",
        lifecycle_registration::run,
        &[],
        &[
            "LIFECYCLE_KIT_AGENT_FILE",
            "LIFECYCLE_KIT_STAGES",
            "LIFECYCLE_KIT_QUEUE_FILE",
            "LIFECYCLE_KIT_SURVEY_RECORD_FILE",
            "GATE_SDK_NATIVE_BIN",
        ],
        "lifecycle-kit",
        &[],
    ),
    (
        "check-disposed-findings",
        disposed_findings::run,
        &[],
        &["LIFECYCLE_KIT_DISPOSED_FILE"],
        "lifecycle-kit",
        &[],
    ),
    (
        "check-finding-classes",
        finding_classes::run,
        &[],
        &[
            "LIFECYCLE_KIT_FINDING_LEDGER_FILE",
            "LIFECYCLE_KIT_FINDING_DISPOSITION_FILE",
            "LIFECYCLE_KIT_FINDING_CLASSES",
            "LIFECYCLE_KIT_FINDING_THRESHOLD",
            "LIFECYCLE_KIT_FINDING_WINDOW_DAYS",
            "LIFECYCLE_KIT_FINDING_MODE",
            "LIFECYCLE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_DONE_SECTION",
            "GATE_SDK_TASK_LOOKUP_CMD",
            "GATE_SDK_TASK_LOOKUP_TIMEOUT",
        ],
        "lifecycle-kit",
        &[("git", ""), ("?", "GATE_SDK_TASK_LOOKUP_CMD")],
    ),
    (
        "check-gap-inbox-neutrality",
        gap_inbox_neutrality::run,
        &[],
        &["LIFECYCLE_KIT_GAP_INBOX_FILE", "GATE_SDK_NATIVE_BIN"],
        "lifecycle-kit",
        &[],
    ),
    (
        "check-merge-attrs",
        merge_attrs::run,
        &[],
        &[
            "LIFECYCLE_KIT_STATE_FILE",
            "LIFECYCLE_KIT_LESSON_EVIDENCE_FILE",
            "LIFECYCLE_KIT_SURVEY_RECORD_FILE",
            "LIFECYCLE_KIT_BOUNDARY_TRUNCATE",
            "LIFECYCLE_KIT_GAP_INBOX_FILE",
            "LIFECYCLE_KIT_CONSULT_INBOX_FILE",
            "GATE_SDK_NATIVE_BIN",
        ],
        "lifecycle-kit",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` because the walk's root is decided by
    // the glob knob's values, which the queue-kit cohort's prose-surface member already rules
    // undecidable statically for the same reason.
    (
        "check-evidence-baseline",
        evidence_baseline::run,
        &[(".", "glob:knob:EVIDENCE_KIT_SCENARIO_GLOBS.globs", "", "")],
        &[
            "EVIDENCE_KIT_BASELINE_FILE",
            "EVIDENCE_KIT_QUEUE_FILE",
            "EVIDENCE_KIT_SCENARIO_GLOBS",
            "EVIDENCE_KIT_PERMANENT_SLUGS",
            "EVIDENCE_KIT_SUITES",
            "EVIDENCE_KIT_STATE_FILE",
            "EVIDENCE_KIT_DONE_SECTION",
            "GATE_SDK_TASK_LOOKUP_CMD",
            "GATE_SDK_TASK_LOOKUP_TIMEOUT",
        ],
        "evidence-kit",
        &[("bash", ""), ("git", ""), ("?", "GATE_SDK_TASK_LOOKUP_CMD")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the manifest, the queue and the state file
    // are read by name, so nothing is walked and the declared root set is empty
    (
        "check-evidence-manifest",
        evidence_manifest::run,
        &[],
        &[
            "EVIDENCE_KIT_MANIFEST_FILE",
            "EVIDENCE_KIT_QUEUE_FILE",
            "EVIDENCE_KIT_STATE_FILE",
            "EVIDENCE_KIT_SUITES",
        ],
        "evidence-kit",
        &[("bash", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the baselines, the manifest, the queue and the
    // state file are read by name, so nothing is walked and the declared root set is empty
    (
        "check-test-control",
        test_control::run,
        &[],
        &[
            "EVIDENCE_KIT_CONTROLS",
            "EVIDENCE_KIT_CONTROL_*",
            "EVIDENCE_KIT_CONTROL_SINCE",
            "EVIDENCE_KIT_SUITES",
            "EVIDENCE_KIT_BASELINE_FILE",
            "EVIDENCE_KIT_MANIFEST_FILE",
            "EVIDENCE_KIT_QUEUE_FILE",
            "EVIDENCE_KIT_STATE_FILE",
        ],
        "evidence-kit",
        &[("git", "")],
    ),
    // spec: delegation-kit/SPEC.md §Verify after every agent commit — the corpus is the git
    // index and two named fixture lists, so nothing is walked and the declared root set is empty
    (
        "check-gate-tamper",
        gate_tamper::run,
        &[],
        &["DELEGATION_KIT_GATE_FILES", "DELEGATION_KIT_META_PATHS", "GATE_SDK_KIT_DIRS", "GATE_SDK_GATES_DIR"],
        "delegation-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the filter-knob arm's first live instance:
    // assertion C's two whole-tree scans are one root selected by two knob values, and a literal
    // pattern here would be a second spelling of a knob's own default.
    (
        "check-stage-entry",
        stage_entry::run,
        &[
            (".", "name:knob:LIFECYCLE_KIT_ROSTER_BASENAME", "", ""),
            (".", "name:knob:LIFECYCLE_KIT_AMENDMENT_GLOB", "", ""),
        ],
        crate::walk::prune_knobs!(
            "LIFECYCLE_KIT_QUEUE_FILE",
            "LIFECYCLE_KIT_STATE_FILE",
            "LIFECYCLE_KIT_STAGES",
            "LIFECYCLE_KIT_PREDECESSOR",
            "LIFECYCLE_KIT_DRAIN_STAGE",
            "LIFECYCLE_KIT_ACTIVE_SECTIONS",
            "LIFECYCLE_KIT_AUDIT_STAGE",
            "LIFECYCLE_KIT_AUDIT_ENTRY_STAGE",
            "LIFECYCLE_KIT_WAIVER_TOKEN",
            "LIFECYCLE_KIT_ROSTER_BASENAME",
            "LIFECYCLE_KIT_AMENDMENT_GLOB",
            "LIFECYCLE_KIT_CONTRACT_TOKENS",
            "LIFECYCLE_KIT_MIRROR_ROOT",
        ),
        "lifecycle-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The twelfth cohort — the surface glob hangs off a base that is this
    // member's own first argument with a git-toplevel default, so it takes the undecidable marker;
    // the workflow directory's listing is single-level, outside the analyzed class.
    (
        "check-close-surfaces",
        close_surfaces::run,
        &[("?", "", "", "dynamic@src/emit/close_surfaces.rs:derive_fault via emit::close_surfaces::derive_fault")],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "LIFECYCLE_KIT_ROSTER_BASENAME",
            "LIFECYCLE_KIT_CLOSE_SURFACE_GLOBS",
            "GATE_SDK_WORKFLOW_DIR",
        ),
        "lifecycle-kit",
        &[("date", ""), ("git", "")],
    ),
    // spec: lifecycle-kit/SPEC.md §check-authority-claim — arms A and B walk the bound glob surface;
    // arm C walks every resolved kit root, a set the kit-dirs knob decides at run time.
    (
        "check-authority-claim",
        authority_claim::run,
        &[
            (".", "glob:knob:LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS", "", ""),
            ("?", "", "", "dynamic@src/gates/authority_claim.rs:kit_text"),
        ],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "LIFECYCLE_KIT_AMENDMENT_GLOB",
            "LIFECYCLE_KIT_RULING_RECORD",
            "LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS",
            "LIFECYCLE_KIT_RULING_CLAIM_RE",
            "LIFECYCLE_KIT_STAMPED_CLASS_RE",
            "LIFECYCLE_KIT_BOUND_AUTHORITY_RE",
        ),
        "lifecycle-kit",
        &[("git", "")],
    ),
    (
        "check-stage-evidence",
        stage_evidence::run,
        &[],
        // spec: lifecycle-kit/SPEC.md §check-stage-evidence — the boundary knobs and the valve
        // ledger ride because the purity assertion's exemption set is derived from them
        &[
            "LIFECYCLE_KIT_QUEUE_FILE",
            "LIFECYCLE_KIT_STATE_FILE",
            "LIFECYCLE_KIT_STAGES",
            "LIFECYCLE_KIT_FIRST_STAGE",
            "LIFECYCLE_KIT_WAIVER_TOKEN",
            "LIFECYCLE_KIT_SESSION_BOUNDARY",
            "LIFECYCLE_KIT_LESSON_EVIDENCE_FILE",
            "LIFECYCLE_KIT_SURVEY_RECORD_FILE",
            "LIFECYCLE_KIT_BOUNDARY_TRUNCATE",
            "LIFECYCLE_KIT_GAP_INBOX_FILE",
            "LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE",
            "GATE_SDK_NATIVE_BIN",
        ],
        "lifecycle-kit",
        &[("git", "")],
    ),
    (
        "check-lesson-disposition",
        lesson_disposition::run,
        &[],
        &[
            "LIFECYCLE_KIT_QUEUE_FILE",
            "LIFECYCLE_KIT_LESSON_EVIDENCE_FILE",
        ],
        "lifecycle-kit",
        &[("git", "")],
    ),
    (
        "check-survey-record",
        survey_record::run,
        &[],
        &["LIFECYCLE_KIT_SURVEY_RECORD_FILE", "GATE_SDK_NATIVE_BIN"],
        "lifecycle-kit",
        &[("git", "")],
    ),
    (
        "check-audit-roster",
        audit_roster::run,
        &[],
        &[
            "LIFECYCLE_KIT_AUDIT_ROSTER_FILE",
            "LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP",
            "LIFECYCLE_KIT_STAGES",
            "LIFECYCLE_KIT_QUEUE_FILE",
            "LIFECYCLE_KIT_STATE_FILE",
        ],
        "lifecycle-kit",
        &[("git", "")],
    ),
    (
        "check-audit-findings",
        audit_findings::run,
        &[("?", "", "", "dynamic@src/emit/feature_roster.rs:skill_templates via emit::feature_roster::names_at")],
        &[
            "LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS",
            "LIFECYCLE_KIT_AUDIT_VERDICTS",
            "LIFECYCLE_KIT_AUDIT_SEVERITIES",
            "LIFECYCLE_KIT_AUDIT_ROSTER_FILE",
            "LIFECYCLE_KIT_STAGES",
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            "LIFECYCLE_KIT_SKILLS_DIR",
        ],
        "lifecycle-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — two `?` and not one: the skills-dir listing
    // and the per-kit templates walk are separate call sites with separately unbounded roots,
    // which is the arity the shell parser's own skipped-and-counted accounting has
    (
        "check-shim-restatement",
        shim_restatement::run,
        &[
            ("?", "", "", "dynamic@src/gates/shim_restatement.rs:templates"),
            ("?", "", "", "dynamic@src/gates/shim_restatement.rs:run"),
        ],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "LIFECYCLE_KIT_SKILLS_DIR",
            "LIFECYCLE_KIT_SHIM_NGRAM",
            "LIFECYCLE_KIT_SHIM_DEDUP_CORPUS",
            "LIFECYCLE_KIT_AGENT_FILE",
        ),
        "lifecycle-kit",
        &[],
    ),
    // spec: lifecycle-kit/SPEC.md §check-scratch-citation — the surface globs expand from the
    // invoking directory through one `**`-capable listing, so one unbounded root; the four
    // supersede knobs ride because the forbidden-target set is derived from them
    (
        "check-scratch-citation",
        scratch_citation::run,
        &[(".", "glob:knob:LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS",
            "LIFECYCLE_KIT_STATE_FILE",
            "LIFECYCLE_KIT_LESSON_EVIDENCE_FILE",
            "LIFECYCLE_KIT_SURVEY_RECORD_FILE",
            "LIFECYCLE_KIT_BOUNDARY_TRUNCATE",
            "GATE_SDK_NATIVE_BIN",
        ),
        "lifecycle-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — both
    // members read named files rather than walking, so each declares an empty walk-root set,
    // the shape the queue-kit cohort's file readers already declare
    (
        "check-settings-paths",
        settings_paths::run,
        &[],
        &["CONTEXT_KIT_SETTINGS_FILE"],
        "context-kit",
        &[],
    ),
    (
        "check-settings-pins",
        settings_pins::run,
        &[],
        &["CONTEXT_KIT_SETTINGS_FILE", "CONTEXT_KIT_SETTINGS_PINS"],
        "context-kit",
        &[],
    ),
    (
        "check-settings-scope",
        settings_scope::run,
        &[],
        &["CONTEXT_KIT_SETTINGS_FILE"],
        "context-kit",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §The declaration cohort — the consumer sentinel's first members: each
    // walks one directory relocated by the gate's own positional argument, so the honest
    // declaration is a single `?`, and a subprocess read enters no walk roster in either substrate.
    (
        "check-release-bump",
        release_bump::run,
        &[("?", "", "", "dynamic@src/gates/release_bump.rs:rule")],
        &["GATE_SDK_RELEASE_POSTS_DIR", "GATE_SDK_RELEASE_SECTIONS", "GATE_SDK_RELEASE_SECTION_ALIASES"],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-tightened-gates-grammar",
        tightened_gates_grammar::run,
        &[("?", "", "", "dynamic@src/gates/tightened_gates_grammar.rs:rule")],
        &["GATE_SDK_RELEASE_POSTS_DIR", "GATE_SDK_RELEASE_SECTIONS", "GATE_SDK_RELEASE_SECTION_ALIASES"],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-release-declaration-parity",
        release_declaration_parity::run,
        &[
            ("?", "", "", "dynamic@src/gates/release_bump.rs:untagged_notes via gates::release_bump::untagged_notes"),
            ("?", "", "", "dynamic@src/gates/release_declaration_parity.rs:files"),
            ("?", "", "", "dynamic@src/gates/release_declaration_parity.rs:files"),
        ],
        &["GATE_SDK_RELEASE_POSTS_DIR", "GATE_SDK_RELEASE_SECTIONS", "GATE_SDK_RELEASE_SECTION_ALIASES", "GATE_SDK_INSTALL_DOCS", "GATE_SDK_NATIVE_SRC"],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-release-change-declared",
        release_change_declared::run,
        &[],
        &["GATE_SDK_KIT_DIRS", "GATE_SDK_RELEASE_SECTIONS", "GATE_SDK_RELEASE_SECTION_ALIASES"],
        "-",
        &[("git", "")],
    ),
    (
        "check-release-assets",
        release_assets::run,
        &[],
        &["GATE_SDK_NATIVE_PUBLISH_WORKFLOW", "GATE_SDK_NATIVE_TARGETS_FILE"],
        "-",
        &[("tar", "")],
    ),
    (
        "check-release-body",
        release_body::run,
        &[],
        &["GATE_SDK_NATIVE_PUBLISH_WORKFLOW"],
        "-",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — no walk root: the members come from the
    // registry, the crate files from their derived cuts, and the tracked set from git
    (
        "check-consumer-value-literal",
        consumer_value_literal::run,
        &[],
        crate::walk::prune_knobs!(
            "GATE_SDK_NATIVE_SRC",
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
        ),
        "-",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The consumer remainder cohort — the rest of the consumer's own
    // gates directory, every member on the `-` sentinel. The two that declare a knob declare
    // what they execute: a shared derivation's whole knob set.
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?`: the index glob hangs off the directory of
    // a positional whose default is a descriptor knob's value, so the root is knob-valued.
    (
        "check-docs-kit-parity",
        docs_kit_parity::run,
        &[("?", "", "", "dynamic@src/gates/docs_kit_parity.rs:rule")],
        &["GATE_LOCAL_KIT_REGISTRY_PAGE"],
        "-",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the orphan sweep's root is the mirror-root
    // knob's value, so it is `?` as check-docs-link-convention's knob-valued root is; the mirror
    // emitter's kit listing is single-level, outside the class.
    (
        "check-docs-mirror-fresh",
        docs_mirror_fresh::run,
        // spec: canon-kit/SPEC.md §The reference-link grammar — beside the orphan sweep's root, the
        // manifest set the mirror's citation renderer resolves a path-less citation into
        manifest_roots!(("?", "", "", "dynamic@src/gates/docs_mirror_fresh.rs:rule")),
        // spec: gate-sdk/SPEC.md §The non-gate arm — the generator it now calls in-process reads
        // the blob ref and the manifest set, so the comparator declares what its callee reads.
        crate::walk::prune_knobs!(
            "CANON_KIT_DOCS_BLOB_REF",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_MIRROR_SPECS",
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
        ),
        "-",
        &[("date", ""), ("git", "")],
    ),
    (
        "check-docs-nav-reachable",
        docs_nav_reachable::run,
        &[("?", "", "", "dynamic@src/nav.rs:load via nav::load")],
        &["SITE_KIT_DOCS_DIR", "GATE_LOCAL_OFFNAV_LIST"],
        "-",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` because the walked set is the kit roots the
    // `derived` audience resolves over (context-kit/SPEC.md §bin/env-probe): which roots exist, and
    // how many, is a fact about the tree rather than a path this table can spell
    (
        "check-install-toolchain",
        install_toolchain::run,
        &[("?", "", "", "dynamic@src/toolfloor.rs:kit_arms_at via toolfloor::derived_kit_audience_here")],
        &["GATE_SDK_KIT_DIRS", "GATE_SDK_NATIVE_SRC", "GATE_SDK_INSTALL_DOCS", "GATE_LOCAL_CONTRIBUTING_FILE"],
        "-",
        &[("git", "")],
    ),
    // spec: installer/SPEC.md §The front door's verbs — arm G reads the queue header and the
    // pinned release's tag through git.
    (
        "check-install-platforms",
        install_platforms::run,
        &[],
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "GATE_SDK_INSTALL_DOCS",
            "GATE_LOCAL_TARGETS_ROSTER",
            "GATE_LOCAL_BOOTSTRAP_SH",
            "GATE_LOCAL_BOOTSTRAP_PS1",
            "GATE_LOCAL_INSTALL_SH",
        ],
        "-",
        &[("git", "")],
    ),
    (
        "check-installer-no-deps",
        installer_no_deps::run,
        &[],
        &["GATE_LOCAL_INSTALLER_DIR"],
        "-",
        &[("git", "")],
    ),
    (
        "check-guard-registration",
        guard_registration::run,
        &[],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_NATIVE_SRC",
            "GATE_SDK_WORKFLOW_DIR",
        ),
        "-",
        &[("git", "")],
    ),
    (
        "check-kit-ref-liveness",
        kit_ref_liveness::run,
        &[],
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_QUEUE_FILE",
            "GATE_SDK_WORKFLOW_DIR",
            "GATE_SDK_RELEASE_POSTS_DIR",
            "GATE_LOCAL_EVIDENCE_PAGE",
        ),
        "-",
        &[("git", "")],
    ),
    (
        "check-npm-publish-spec",
        npm_publish_spec::run,
        &[("?", "", "", "dynamic@src/gates/npm_publish_spec.rs:rule")],
        &["GATE_LOCAL_WORKFLOWS_DIR"],
        "-",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-action-step-order — the scan root is its cohort's `?`-free
    // default walk, and the action and the program set are the kit knobs a tree binds
    (
        "check-action-step-order",
        action_step_order::run,
        &[(".", "ext:lit:yml,yaml", "", "")],
        crate::walk::prune_knobs!(
            action_step_order::ACTION_KNOB,
            action_step_order::PROGRAMS_KNOB,
        ),
        "gate-sdk",
        &[],
    ),
    (
        "check-install-pin",
        install_pin::run,
        &[],
        &["GATE_LOCAL_INSTALL_SH", "GATE_LOCAL_INSTALL_PS1", "GATE_SDK_INSTALL_DOCS"],
        "-",
        &[("git", "")],
    ),
    (
        "check-front-door-verbs",
        front_door_verbs::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "QUEUE_KIT_QUEUE_FILE",
            "GATE_SDK_NATIVE_SRC",
            "GATE_LOCAL_FRONT_DOOR_SURFACES",
            "GATE_LOCAL_INSTALLER_DIR",
            "GATE_LOCAL_README_FILE",
            "GATE_LOCAL_CHECKOUT_SECTION",
            "GATE_LOCAL_INSTALL_SH",
        ],
        "-",
        &[("git", "")],
    ),
    (
        "check-plugin-parity",
        plugin_parity::run,
        &[("?", "", "", "dynamic@src/gates/plugin_parity.rs:shims")],
        &[
            "LIFECYCLE_KIT_SKILLS_DIR",
            "QUEUE_KIT_QUEUE_FILE",
            "GATE_LOCAL_PLUGIN_DIR",
            "GATE_LOCAL_MARKETPLACE_FILE",
            "GATE_LOCAL_INSTALL_SH",
            "GATE_SDK_PAYLOAD_LICENSE",
        ],
        "-",
        &[("git", "")],
    ),
    (
        "check-trajectory-fresh",
        trajectory_fresh::run,
        &[],
        // spec: gate-sdk/SPEC.md §The non-gate arm — the extractor it now calls in-process reads
        // the stage roster and the evidence surfaces, so the comparator declares them
        &[
            "DRIFT_KIT_TRAJECTORY_SURFACES",
            "DRIFT_KIT_GATES_FILE",
            "DRIFT_KIT_STAGES",
            "GATE_SDK_WORKFLOW_DIR",
            "GATE_SDK_NATIVE_BIN",
            "GATE_LOCAL_EVIDENCE_PAGE",
        ],
        "-",
        &[("date", ""), ("git", "")],
    ),
    // spec: drift-kit/SPEC.md §The install-evidence projection — the comparator calls the arm in
    // process, so it declares the arm's own two knobs: the record it re-emits from and the gate
    // roster the emission classifies a red's gate name against.
    (
        "check-install-evidence-fresh",
        install_evidence_fresh::run,
        &[],
        &[
            "DRIFT_KIT_INSTALL_RECORD",
            "DRIFT_KIT_GATES_FILE",
            "GATE_SDK_NATIVE_BIN",
            "GATE_LOCAL_INSTALL_EVIDENCE_PAGE",
        ],
        "-",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the join reaches both emitters' walks; its good/
    // case stages one kit, so the per-kit templates `?` is held to one iteration of that loop
    (
        "check-value-rollup-fresh",
        value_rollup_fresh::run,
        &[
            (".", "glob:lit:*/SPEC.md", "", ""),
            ("?", "", "", "dynamic@src/emit/enforcement_map.rs:monitor_section via emit::value_rollup::emit"),
            ("?", "", "", "dynamic@src/emit/footprint.rs:kit_triggered via emit::value_rollup::emit"),
        ],
        crate::walk::prune_knobs!(
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_ENFORCE_SCAN_DIR",
            "GATE_SDK_KIT_DIRS",
            "DRIFT_KIT_KPIS_FILE",
            "CONTEXT_KIT_SETTINGS_FILE",
            "CANON_KIT_DOCS_BLOB_REF",
            "EVIDENCE_KIT_SUITES",
            "EVIDENCE_KIT_RUN_*",
            "CONTEXT_KIT_SURFACES",
            "GATE_SDK_NATIVE_BIN",
            "GATE_LOCAL_VALUE_PAGE",
        ),
        "-",
        &[("date", ""), ("git", "")],
    ),
    (
        "check-product-statement-fresh",
        product_statement_fresh::run,
        &[],
        &["GATE_SDK_NATIVE_BIN", "GATE_LOCAL_PRODUCT_STATEMENT_CONF", "GATE_LOCAL_PRODUCT_STATEMENT_SURFACES"],
        "-",
        &[],
    ),
    (
        "check-llms-fresh",
        llms_fresh::run,
        &[("?", "", "", "dynamic@src/nav.rs:load via emit::llms::render")],
        &["GATE_SDK_NATIVE_BIN", "SITE_KIT_DOCS_DIR", "GATE_LOCAL_PRODUCT_STATEMENT_CONF"],
        "-",
        &[],
    ),
    (
        "check-support-table-fresh",
        support_table_fresh::run,
        &[],
        &["GATE_SDK_NATIVE_BIN", "GATE_LOCAL_COMPANION_DIR", "GATE_LOCAL_SUPPORT_TABLE_PAGE"],
        "-",
        &[],
    ),
    (
        "check-release-table-fresh",
        release_table_fresh::run,
        &[("?", "", "", "dynamic@src/emit/release_table.rs:notes via emit::release_table::render")],
        &[
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_RELEASE_POSTS_DIR",
            "GATE_SDK_RELEASES_PAGE",
            "GATE_SDK_RELEASE_SECTIONS",
            "GATE_SDK_RELEASE_SECTION_ALIASES",
        ],
        "gate-sdk",
        &[],
    ),
    (
        "check-install-size-fresh",
        install_size_fresh::run,
        &[],
        &[
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_PAYLOAD_WITHHOLD",
            "GATE_LOCAL_INSTALLER_DIR",
            "GATE_LOCAL_INSTALL_SIZE_PAGE",
        ],
        "-",
        &[],
    ),
    (
        "check-hook-knobs-fresh",
        hook_knobs_fresh::run,
        &[("?", "", "", "dynamic@src/emit/hook_knobs.rs:pages via emit::hook_knobs::pages")],
        &["GATE_SDK_NATIVE_BIN", "GATE_SDK_HOOK_PAGES_DIR"],
        "gate-sdk",
        &[],
    ),
    (
        "check-license-line",
        license_line::run,
        &[
            (".", "name:knob:GATE_LOCAL_README_FILE", "", ""),
            (".", "name:knob:GATE_LOCAL_LICENSE_MANIFEST_NAMES", "", ""),
            ("?", "", "", "dynamic@src/gates/license_line.rs:repeated_on_pages"),
        ],
        crate::walk::prune_knobs!(
            "GATE_LOCAL_LICENSE_CONF",
            "GATE_LOCAL_LICENSE_HEADING",
            "GATE_LOCAL_README_FILE",
            "GATE_LOCAL_LICENSE_MANIFEST_NAMES",
        ),
        "-",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the emitter's kit-roster glob and its per-kit
    // templates walk; its good/ case stages one kit, so the `?` is held to one iteration of that loop
    (
        "check-footprint-fresh",
        footprint_fresh::run,
        &[
            (".", "glob:lit:*/SPEC.md", "", ""),
            ("?", "", "", "dynamic@src/emit/footprint.rs:kit_triggered via emit::footprint::emit"),
        ],
        &["CONTEXT_KIT_SURFACES", "CONTEXT_KIT_FOOTPRINT_FILE", "GATE_SDK_NATIVE_BIN"],
        "-",
        &[("date", ""), ("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the monitor walk's root is the emitter's own
    // scan knob, declared below; the comparator itself reads one named projection file.
    (
        "check-enforcement-fresh",
        enforcement_fresh::run,
        &[("?", "", "", "dynamic@src/emit/enforcement_map.rs:monitor_section via emit::enforcement_map::emit")],
        crate::walk::prune_knobs!(
            "GATE_SDK_ENFORCEMENT_FILE",
            "GATE_SDK_ENFORCEMENT_FRONT_MATTER",
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_ENFORCE_SCAN_DIR",
            "GATE_SDK_KIT_DIRS",
            "DRIFT_KIT_KPIS_FILE",
            "CONTEXT_KIT_SETTINGS_FILE",
            "CANON_KIT_DOCS_BLOB_REF",
            "EVIDENCE_KIT_SUITES",
            "EVIDENCE_KIT_RUN_*",
            "GATE_SDK_NATIVE_BIN",
        ),
        "gate-sdk",
        &[("date", ""), ("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — a budget
    // batch's members carry no joint proof, so each declares its own reads and nothing shared:
    // both read named files rather than listing a directory, the empty-walk-root shape.
    (
        "check-brevity",
        brevity::run,
        &[],
        &[
            "CONTEXT_KIT_BREVITY_FILE",
            "CONTEXT_KIT_BREVITY_CAP",
            "CONTEXT_KIT_BREVITY_SECTIONS",
            "CONTEXT_KIT_BREVITY_POINTER_RE",
        ],
        "context-kit",
        &[("git", "")],
    ),
    // spec: context-kit/SPEC.md §The surface ratchet — born native beside the meter whose writer
    // it reads: named files and one `git ls-files` over the ratchet pathspecs, so the declared
    // walk-root set is empty and `git` is the one declared program.
    (
        "check-surface-ratchet",
        surface_ratchet::run,
        &[],
        &[
            "CONTEXT_KIT_CEILING_FILE",
            "CONTEXT_KIT_SURFACES",
            "CONTEXT_KIT_RATCHET_PATHS",
            "GATE_SDK_NATIVE_BIN",
        ],
        "context-kit",
        &[("git", "")],
    ),
    // spec: context-kit/SPEC.md §The load limits — the agent and skill directories are knob-named,
    // listed one level deep by the report's measure the gate shares, one `?` each; the hook is
    // never spawned, and git answers whether it ignores an import
    (
        "check-context-load",
        context_load::run,
        &[
            ("?", "", "", "dynamic@src/emit/context_load.rs:listed via emit::context_load::measure"),
            ("?", "", "", "dynamic@src/emit/context_load.rs:listed via emit::context_load::measure"),
        ],
        &[
            "CONTEXT_KIT_LOAD_LIMITS",
            "CONTEXT_KIT_SURFACES",
            "CONTEXT_KIT_HOOK_CMD",
            "CONTEXT_KIT_BRIEF_BUDGET",
            "CONTEXT_KIT_AGENT_DIR",
            "CONTEXT_KIT_SKILLS_DIR",
            "CONTEXT_KIT_SETTINGS_FILE",
            "CONTEXT_KIT_CARRY_FILE",
            "CONTEXT_KIT_CARRY_ROLES",
            "CONTEXT_KIT_AGENT_COMMANDS",
            "CONTEXT_KIT_AGENT_BUDGET",
            "CONTEXT_KIT_HANDOVER",
            "CONTEXT_KIT_BRIEF_COMMANDS",
        ],
        "context-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — the batch's
    // second walker-riding member, sequenced behind the first rather than cohorted with it: it
    // reads named files rather than listing a directory, so the walk-root set is empty.
    (
        "check-doctrine-registration",
        doctrine_registration::run,
        &[],
        &[
            "DOCTRINE_KIT_AGENT_FILE",
            "DOCTRINE_KIT_DOCTRINE_FILE",
            "DOCTRINE_KIT_DIGEST_SECTION",
            "GATE_SDK_NATIVE_BIN",
        ],
        "doctrine-kit",
        &[],
    ),
    // spec: doctrine-kit/SPEC.md §check-direction-entries — the one walk is the bound glob surface,
    // through the prune set.
    (
        "check-direction-entries",
        direction_entries::run,
        &[(".", "glob:knob:DOCTRINE_KIT_DIRECTION_GLOBS", "", "")],
        crate::walk::prune_knobs!(
            "DOCTRINE_KIT_DIRECTION_GLOBS",
            "DOCTRINE_KIT_DIRECTION_CLASS_RE",
            "DOCTRINE_KIT_DIRECTION_REACH",
        ),
        "doctrine-kit",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — the first
    // budget batch's remaining three members: a `?` for a positional scan root the shell parser calls
    // undecidable, an empty set for named-file readers.
    (
        "check-agent-tier-explicit",
        agent_tier_explicit::run,
        &[("?", "", "", "dynamic@src/emit/agent_tiers.rs:definitions via emit::agent_tiers::definitions")],
        crate::walk::prune_knobs!(
            "DELEGATION_KIT_AGENT_DIR",
            "DELEGATION_KIT_TIER_MODEL",
            "DELEGATION_KIT_AGENT_CONTEXT",
            "DELEGATION_KIT_AGENT_VARIANT",
            "DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION",
            "GATE_SDK_NATIVE_BIN",
        ),
        "delegation-kit",
        &[("git", "")],
    ),
    // spec: delegation-kit/SPEC.md §check-brief-authority — the briefs are operands and the rule
    // files a knob's named list, so nothing is walked
    (
        "check-brief-authority",
        brief_authority::run,
        &[],
        &["DELEGATION_KIT_BRIEF_RULES"],
        "delegation-kit",
        &[],
    ),
    // spec: delegation-kit/SPEC.md §install-delegation — the targets are a knob's named files and
    // the clause source one kit file, and the agent dir is walked as D5 walks it, the root a knob's
    // value; it reads the arm's own roster
    (
        "check-delegation-clauses",
        delegation_clauses::run,
        &[("?", "", "", "dynamic@src/emit/agent_tiers.rs:definitions via emit::agent_tiers::definitions")],
        crate::walk::prune_knobs!(
            "DELEGATION_KIT_CLAUSE_TARGETS",
            "DELEGATION_KIT_TARGET_CLAUSES",
            "DELEGATION_KIT_CLAUSE_COVERAGE",
            "DELEGATION_KIT_CLAUSE_EXEMPT",
            "DELEGATION_KIT_AGENT_DIR",
            "GATE_SDK_TMP_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_PAYLOAD_WITHHOLD",
        ),
        "delegation-kit",
        &[],
    ),
    // spec: drift-kit/SPEC.md §install-drift — the targets are a knob's named files, the clause
    // source one kit file and the log path one knob, so nothing is walked
    (
        "check-drift-clauses",
        drift_clauses::run,
        &[],
        &["DRIFT_KIT_CLAUSE_TARGETS", "DRIFT_KIT_KNOWLEDGE_LOG", "GATE_SDK_KIT_DIRS", "GATE_SDK_PAYLOAD_WITHHOLD"],
        "drift-kit",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §install-gate-sdk — the targets are a knob's named files, the clause
    // source one kit file and the practices path one knob, so nothing is walked
    (
        "check-gate-sdk-clauses",
        gate_sdk_clauses::run,
        &[],
        &["GATE_SDK_CLAUSE_TARGETS", "GATE_SDK_PRACTICES_FILE", "GATE_SDK_KIT_DIRS", "GATE_SDK_PAYLOAD_WITHHOLD"],
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — the two
    // file paths are positional arguments with hardcoded defaults and no env knob, so this
    // member declares the empty knob list.
    (
        "check-rule-citation",
        rule_citation::run,
        &[],
        &[],
        "-",
        &[],
    ),
    (
        "check-workflow-tiering",
        workflow_tiering::run,
        &[],
        &["GATE_SDK_WORKFLOW_DIR"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — no joint
    // proof: the first reads one message file and walks nothing; the second lists every kit's
    // `checks/` through one glob anchored at its own positional scan root.
    (
        "check-commit-subject",
        commit_subject::run,
        &[],
        &[
            "GATE_SDK_COMMIT_TYPES",
            "GATE_SDK_COMMIT_SUBJECT_WIDTH",
            "GATE_SDK_COMMIT_BODY_WIDTH",
            "GATE_SDK_COMMIT_WIDTH_SPACELESS",
            "GATE_SDK_COMMIT_SUBJECT_GRAMMAR",
            "GATE_SDK_COMMIT_TRAILERS",
            "GATE_SDK_COMMIT_TRAILER_KEYS",
            "GATE_SDK_COMMIT_MSG_RECORDS",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-text — no walk root: the shape list and the text are operands
    (
        "check-text",
        text::run,
        &[],
        &[],
        "gate-sdk",
        &[],
    ),
    // spec: lifecycle-kit/SPEC.md §check-stamp-subject — the message file plus the state file's
    // staged, `HEAD` and merge-parent blobs, read through git rather than walked: the empty-walk-root shape
    (
        "check-stamp-subject",
        stamp_subject::run,
        &[],
        &["LIFECYCLE_KIT_STATE_FILE", "LIFECYCLE_KIT_STAGES"],
        "lifecycle-kit",
        &[("git", "")],
    ),
    // spec: lifecycle-kit/SPEC.md §check-dispatch-entry — the marker, the staged path set and
    // check-stamp-subject's added-stamp read, all through git or scratch: the empty-walk-root shape
    (
        "check-dispatch-entry",
        dispatch_entry::run,
        &[],
        &[
            "GATE_SDK_TMP_DIR",
            "LIFECYCLE_KIT_DISPATCH_MARKER_FILE",
            "LIFECYCLE_KIT_GAP_INBOX_FILE",
            "LIFECYCLE_KIT_CONSULT_INBOX_FILE",
            "LIFECYCLE_KIT_STATE_FILE",
            "LIFECYCLE_KIT_STAGES",
        ],
        "lifecycle-kit",
        &[("git", "")],
    ),
    (
        "check-readme-roster",
        readme_roster::run,
        &[("?", "", "", "dynamic@src/gates/readme_roster.rs:listed")],
        &["GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-packed-links — the walk roster is empty: every read is a
    // `<kit-root>/README.md` the kit-roots knob already names, so the member opens no walk of its
    // own and the withheld set is a knob read rather than a directory listing
    (
        "check-packed-links",
        packed_links::run,
        &[],
        &[
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_PAYLOAD_WITHHOLD",
            "GATE_SDK_SPEC_BASE_URL",
        ],
        "-",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — no joint
    // proof: the first walks each resolved memory dir, one in every case a fixture can build; the
    // second's tracked set is a subprocess read, which enters no walk roster in either.
    (
        "check-memory-off",
        memory_off::run,
        &[("?", "", "", "dynamic@src/gates/memory_off.rs:run")],
        &[
            "CONTEXT_KIT_MEMORY_DIRS",
            "CONTEXT_KIT_SETTINGS_FILE",
            "CONTEXT_KIT_SETTINGS_PINS",
        ],
        "context-kit",
        &[("git", "")],
    ),
    (
        "check-root-tiering",
        root_tiering::run,
        &[],
        &[
            "GATE_SDK_ROOT_ALLOWLIST",
            "GATE_SDK_QUEUE_FILE",
            "GATE_SDK_AGENT_FILE",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §The first cohort, and the rule that selects the next — no joint
    // proof, and no walk root: two resolve a corpus by pathname expansion and the third by `git
    // ls-files`, and §check-reads-couples rules both outside the walk class.
    // spec: gate-sdk/SPEC.md §check-graph — the coupling-graph auditor. `?` as its walk root for
    // the reason its shell original was classified `?`: assertion G's scan root is the member's own
    // first argument with a default, the variable-first-argument shape §check-reads-couples calls
    // undecidable.
    (
        "check-graph",
        graph::run,
        &[(".", "name:lit:SPEC-*.md", "", "")],
        crate::walk::prune_knobs!(
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_GRAPH_ARTIFACT",
            "GATE_SDK_GRAPH_THEME_DIR",
            "GATE_SDK_GRAPH_MAX_EDGES",
            "GATE_SDK_GRAPH_EXTERNAL_REFS",
            "GATE_SDK_GRAPH_VOCAB",
            crate::registry::EVERY_COUPLES_KNOB,
        ),
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-gate-fail-closed",
        gate_fail_closed::run,
        &[],
        &["GATE_SDK_GATES_DIR", "GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — two unbounded roots: the
    // implementation tree assertion D sweeps, and the kit-root sweep assertion E runs once per
    // vendored root, whose count is a knob's value rather than a literal this entry could name.
    (
        "check-gate-substrate-parity",
        gate_substrate_parity::run,
        &[
            ("?", "", "", "dynamic@src/gates/gate_substrate_parity.rs:annotations"),
            ("?", "", "", "dynamic@src/gates/gate_substrate_parity.rs:rule"),
        ],
        crate::walk::prune_knobs!(
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_NATIVE_CRATE",
            "GATE_SDK_NATIVE_SRC",
            "GATE_SDK_NATIVE_TARGETS_FILE",
            "GATE_SDK_NATIVE_PUBLISH_WORKFLOW",
            crate::registry::EVERY_COUPLES_KNOB,
        ),
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-gate-binary-fresh",
        gate_binary_fresh::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_NATIVE_CRATE",
            "GATE_SDK_KIT_DIRS",
        ],
        "-",
        &[("git", ""), ("?", "GATE_SDK_NATIVE_BIN")],
    ),
    // spec: gate-sdk/SPEC.md §check-crate-arms — no walk root: the corpus is a crate cargo is
    // handed by manifest path, and the tracked-source stamp it caches on comes from git rather
    // than from a walk this crate performs.
    // spec: gate-sdk/SPEC.md §check-crate-arms — bash reads the build flags and the fixture runner is knob-named
    (
        "check-crate-arms",
        crate_arms::run,
        &[],
        &[
            "GATE_SDK_NATIVE_CRATE",
            "GATE_SDK_CARGO_TARGET_DIR",
            "GATE_SDK_TMP_DIR",
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_CRATE_TARGET_LINT_CMD",
        ],
        "-",
        &[
            ("bash", ""),
            ("cargo", ""),
            ("git", ""),
            ("rustc", ""),
            ("?", "GATE_SDK_NATIVE_BIN"),
            ("?", "GATE_SDK_CRATE_TARGET_LINT_CMD"),
        ],
    ),
    // spec: gate-sdk/SPEC.md §check-gate-assertions — no walk root: the corpus is the kit SPEC
    // set at fixed paths, and each heading resolves through the registry rather than through a
    // tree walk. The three knobs are §check-gate-output's, because the resolution is the same one.
    (
        "check-gate-assertions",
        gate_assertions::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_NATIVE_CRATE",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-gate-fixture-coverage",
        gate_fixture_coverage::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_TESTS_DIR",
            "GATE_SDK_KIT_DIRS",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-gate-output",
        gate_output::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_NATIVE_CRATE",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-shellcheck — an empty root set: each derived directory is
    // expanded one level for `*.sh`, a single-level listing outside §check-reads-couples' analyzed
    // class. `shellcheck` is the declared dependency criterion 7's wrapper ruling
    // keeps: the program is the rule, so it stays off the payload and on the floor of what the
    // member refuses without.
    (
        "check-shellcheck",
        shellcheck::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_TESTS_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_LINT_EXTRA_DIRS",
        ],
        "gate-sdk",
        &[("shellcheck", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-psscriptanalyzer — `check-shellcheck`'s single-level listing,
    // and the host in the knob form criterion 7's wrapper ruling keeps off the payload
    (
        "check-psscriptanalyzer",
        psscriptanalyzer::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_TESTS_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_LINT_EXTRA_DIRS",
            "GATE_SDK_POWERSHELL",
            "GATE_SDK_PSSCRIPTANALYZER_EXCLUDE",
        ],
        "gate-sdk",
        &[("?", "GATE_SDK_POWERSHELL")],
    ),
    // spec: gate-sdk/SPEC.md §check-install-disposition — one `?` for the one root per kit root,
    // a set the registry cannot name concretely; `git` for the toplevel the positional root falls
    // back to, which the fixture cases pass their own root instead of reaching.
    (
        "check-install-disposition",
        install_disposition::run,
        &[("?", "", "", "dynamic@src/gates/install_disposition.rs:run")],
        &["GATE_SDK_KIT_DIRS", "GATE_SDK_NATIVE_SRC"],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-kit-enum",
        kit_enum::run,
        &[],
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-docs-cname-parity",
        docs_cname_parity::run,
        &[],
        crate::walk::prune_knobs!(
            "SITE_KIT_SCAN_ROOT",
            "SITE_KIT_CNAME",
            "SITE_KIT_ALIASES",
            "SITE_KIT_EXEMPT_PATHS",
        ),
        "site-kit",
        &[("git", "")],
    ),
    // spec: site-kit/SPEC.md §check-docs-highlight-coverage — no walk root: the corpus is one
    // knob-named snapshot and the tracked files the override pathspecs list
    (
        "check-docs-highlight-coverage",
        docs_highlight_coverage::run,
        &[],
        &[
            "SITE_KIT_HIGHLIGHT_TOKENS",
            "SITE_KIT_HIGHLIGHT_OVERRIDES",
            "SITE_KIT_HIGHLIGHT_SCOPE",
        ],
        "site-kit",
        &[("git", "")],
    ),
    (
        "check-docs-render-fidelity",
        docs_render_fidelity::run,
        &[],
        crate::walk::prune_knobs!(
            "SITE_KIT_DOCS_DIR",
            "SITE_KIT_RENDERER",
            "SITE_KIT_RENDERER_BATCH",
        ),
        "site-kit",
        &[
            ("git", ""),
            ("?", "SITE_KIT_RENDERER_BATCH"),
            ("?", "SITE_KIT_RENDERER"),
        ],
    ),
    (
        "check-docs-collapsible",
        docs_collapsible::run,
        &[],
        crate::walk::prune_knobs!(
            "SITE_KIT_DOCS_DIR",
        ),
        "site-kit",
        &[("git", "")],
    ),
    (
        "check-docs-liquid-parse",
        docs_liquid_parse::run,
        &[],
        crate::walk::prune_knobs!(
            "SITE_KIT_DOCS_DIR",
            "SITE_KIT_LIQUID_PARSER",
            "SITE_KIT_LIQUID_TEMPLATES",
        ),
        "site-kit",
        &[("git", ""), ("?", "SITE_KIT_LIQUID_PARSER")],
    ),
    (
        "check-docs-since",
        docs_since::run,
        &[
            (".", "glob:knob:SITE_KIT_SINCE_PAGES", "", ""),
            ("?", "", "", "dynamic@src/gates/release_bump.rs:untagged_notes via emit::docs_since::note"),
        ],
        crate::walk::prune_knobs!(
            "SITE_KIT_SINCE_PAGES",
            "SITE_KIT_RELEASE_NOTES_DIR",
            "GATE_SDK_NATIVE_BIN",
        ),
        "site-kit",
        &[("git", "")],
    ),
    (
        "check-identity",
        identity::run,
        &[],
        &[
            "GATE_SDK_IDENTITY_FILE",
            "GATE_SDK_GIT_EMAIL_FILE",
            "GATE_SDK_GIT_REMOTES_FILE",
            "GATE_SDK_GIT_IDENTS_FILE",
            "GATE_SDK_GH_HOSTS_FILE",
            "GATE_SDK_GH_HOST",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-exec-bit",
        exec_bit::run,
        &[],
        &["GATE_SDK_EXEC_GLOBS", "GATE_SDK_EXEC_PRUNE"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` because the walked set is the member's own
    // operands, else a knob's list of directories; the tracked mode is `git ls-files`, no walk
    (
        "check-leftover-files",
        leftover_files::run,
        &[("?", "", "", "dynamic@src/gates/leftover_files.rs:corpus")],
        crate::walk::prune_knobs!(
            "GATE_SDK_LEFTOVER_ROOTS",
            "GATE_SDK_LEFTOVER_CLASSES",
            "GATE_SDK_LEFTOVER_GLOBS",
            "GATE_SDK_LEFTOVER_ALLOW",
        ),
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-core-files",
        core_files::run,
        &[],
        &["GATE_SDK_CORE_FILES_FILE", "GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-config-surface",
        config_surface::run,
        &[],
        crate::walk::prune_knobs!(
            "GATE_SDK_CONFIG_DECLARED",
            "GATE_SDK_CONFIG_RETIRING",
            "GATE_SDK_CONFIG_BASELINE",
            "GATE_SDK_CONFIG_SWEEP",
            "GATE_SDK_CONFIG_BASELINE_HOLD",
            "GATE_SDK_BASE_REF",
        ),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-break-declared — no walk root: the surface is read from the
    // index and the breaks from the checker GATE_SDK_BREAK_CMD names
    (
        "check-break-declared",
        break_declared::run,
        &[],
        &["GATE_SDK_WORKFLOW_DIR", "GATE_SDK_BREAK_CMD", "GATE_SDK_BREAK_TIMEOUT"],
        "gate-sdk",
        &[("git", ""), ("?", "GATE_SDK_BREAK_CMD")],
    ),
    // spec: gate-sdk/SPEC.md §check-append-only-rows — no walk root: the base is read from git or
    // the fixture's tracked base dir, and the rows from the index
    (
        "check-append-only-rows",
        append_only_rows::run,
        &[],
        &["GATE_SDK_APPEND_ONLY_FILES", "GATE_SDK_APPEND_ONLY_BASE", "GATE_SDK_APPEND_ONLY_BASE_MODE"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-member-command — no walk root: the members are tracked paths from
    // git and the commands are the ones GATE_SDK_MEMBER_BUILD_CMD and GATE_SDK_MEMBER_CMD name
    (
        "check-member-command",
        member_command::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_MEMBER_BUILD_CMD", "GATE_SDK_MEMBER_CMD", "GATE_SDK_MEMBER_GLOB", "GATE_SDK_MEMBER_TIMEOUT"),
        "gate-sdk",
        &[("git", ""), ("?", "GATE_SDK_MEMBER_BUILD_CMD"), ("?", "GATE_SDK_MEMBER_CMD")],
    ),
    // spec: gate-sdk/SPEC.md §check-marked-block-fresh — no walk root: the pages and inputs are tracked
    // paths from git and the commands are the ones GATE_SDK_MARKED_BLOCKS names
    (
        "check-marked-block-fresh",
        marked_block_fresh::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_MARKED_BLOCKS", "GATE_SDK_MARKED_BLOCK_TIMEOUT"),
        "gate-sdk",
        &[("git", ""), ("?", "GATE_SDK_MARKED_BLOCKS")],
    ),
    (
        "check-battery-roster",
        battery_roster::run,
        &[],
        &[
            "EVIDENCE_KIT_RUNNER_DOC",
            "EVIDENCE_KIT_SUITES",
            "EVIDENCE_KIT_RUN_*",
        ],
        "evidence-kit",
        &[("git", "")],
    ),
    (
        "check-commit-msg",
        commit_msg::run,
        &[],
        &[
            "GATE_SDK_MSG_PATTERN_FILES",
            "GATE_SDK_MSG_PATTERN_FILES_LOCAL",
            "GATE_SDK_COMMIT_MSG_RECORDS",
            "GATE_SDK_COMMIT_MSG_RETIRED",
            "GATE_SDK_LEXICONS",
        ],
        "gate-sdk",
        &[("git", "")],
    ),
    (
        "check-docs-link-convention",
        docs_link_convention::run,
        &[("?", "", "", "dynamic@src/gates/docs_link_convention.rs:inner")],
        &["CANON_KIT_LINK_ROOT", "CANON_KIT_LINK_OFFROOT", "CANON_KIT_SPEC_NAME"],
        "canon-kit",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-tree-terms — no walk root: the corpus is `git ls-files`,
    // which §check-reads-couples rules outside the walk class. The shared pattern-file pair is
    // check-commit-msg's, declared here too because by default both halves read one source.
    (
        "check-tree-terms",
        tree_terms::run,
        &[],
        tree_terms::KNOBS,
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-binary-strings — no walk root: the corpus is the outputs a
    // knob names exactly, never a tree
    (
        "check-binary-strings",
        binary_strings::run,
        &[],
        &["GATE_SDK_STRINGS_FILES", "GATE_SDK_STRINGS_SHAPES", "GATE_SDK_STRINGS_FLOOR", "GATE_SDK_STRINGS_TOOLCHAIN", "GATE_SDK_STRINGS_TERM_MIN", "GATE_SDK_DENY_TERMS"],
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-path-names — no walk root: the corpus is `git ls-files`,
    // which §check-reads-couples rules outside the walk class
    (
        "check-path-names",
        path_names::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_DENY_TERMS", "GATE_SDK_KIT_DIRS"),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — `?` because the walked set is the member's own
    // operands, else a knob's list of files and directories: neither is statically bounded
    (
        "check-pipefail-readers",
        pipefail_readers::run,
        &[("?", "", "", "dynamic@src/gates/pipefail_readers.rs:corpus")],
        crate::walk::prune_knobs!(
            "GATE_SDK_PIPEFAIL_PATHS",
            "GATE_SDK_PIPEFAIL_LIBRARIES",
            "GATE_SDK_PIPEFAIL_ALL",
            "GATE_SDK_PIPEFAIL_BASELINE",
            "GATE_SDK_PIPEFAIL_WAIVER_MIN",
            "GATE_SDK_NATIVE_BIN",
        ),
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-script-preflight — no walk root: the corpus is the operands
    // named exactly, else `git ls-files` over the configured pathspecs, as §check-portability-floor's
    (
        "check-script-preflight",
        script_preflight::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_SCRIPT_FILES", "GATE_SDK_SCRIPT_RULES"),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-site-count — no walk root: each rule's corpus is `git ls-files`
    // over its own pathspecs
    (
        "check-site-count",
        site_count::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_SITE_RULES", "GATE_SDK_TEST_GLOBS"),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-migration-guard — no walk root: both sides are git listings of
    // the configured directory
    (
        "check-migration-guard",
        migration_guard::run,
        &[],
        &["GATE_SDK_MIGRATION_DIR", "GATE_SDK_MIGRATION_DESTRUCTIVE", "GATE_SDK_MIGRATION_REFS", "GATE_SDK_MIGRATION_UNRELATED_REFS", "GATE_SDK_MIGRATION_CLASH_POLICY", "GATE_SDK_BASE_REF"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-exec-write — no walk root: the corpus is `git ls-files` over the
    // configured pathspecs
    (
        "check-exec-write",
        exec_write::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_EXEC_WRITE_PATHS", "GATE_SDK_EXEC_WRITE_HELPERS"),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — no walk root: the corpus is `git ls-files`
    // over the configured pathspecs
    (
        "check-rust-orphan-module",
        rust_orphan_module::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_RUST_ORPHAN_PATHS"),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-portability-floor — no walk root: the corpus is
    // `git ls-files` over the configured pathspecs, which §check-reads-couples rules outside the
    // walk class, and a pathspec roster is a knob's value rather than a root a registry can name.
    // spec: gate-sdk/SPEC.md §check-portability-floor — the knob pair is this member's alone,
    // deliberately not the leak ban's
    (
        "check-portability-floor",
        portability_floor::run,
        &[],
        &["GATE_SDK_PORTABILITY_PATTERNS", "GATE_SDK_PORTABILITY_PATHS", "GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-harness-literal — no walk root: the corpus is `git ls-files`
    // over the configured pathspecs, as §check-portability-floor's is
    (
        "check-harness-literal",
        harness_literal::run,
        &[],
        &["GATE_SDK_HARNESS_LITERALS", "GATE_SDK_HARNESS_LITERAL_PATHS"],
        "-",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-projection-roster — no walk root: the corpus is the registry's
    // members resolved by name and one knob-named roster file, and expanding each member's couples=
    // reads the knobs the descriptor corpus names
    (
        "check-projection-roster",
        projection_roster::run,
        &[],
        &[
            "GATE_SDK_PROJECTION_ROSTER",
            "GATE_SDK_PROJECTION_ROSTER_SECTION",
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            crate::registry::EVERY_COUPLES_KNOB,
        ],
        "gate-sdk",
        &[],
    ),
    // spec: gate-sdk/SPEC.md §check-gate-budget — no walk root: the registry and the resolve dirs a name
    // is looked up in come from its two directory knobs
    (
        "check-gate-budget",
        gate_budget::run,
        &[],
        &["GATE_SDK_GATE_BUDGET", "GATE_SDK_GATES_DIR", "GATE_SDK_KIT_DIRS"],
        "gate-sdk",
        &[],
    ),
    // spec: canon-kit/SPEC.md §check-surface-duplication — the one walk is the canonical-spec find,
    // so the bounding knob is the spec name and **not** `CANON_KIT_DUP_SURFACES`, whose members this
    // member reads as named files rather than walking for
    (
        "check-surface-duplication",
        surface_duplication::run,
        &[(".", "name:knob:CANON_KIT_SPEC_NAME", crate::spec::CANON_SPEC_PRUNE_DECL, "")],
        crate::walk::prune_knobs!(
            "CANON_KIT_GLOSSARY_FILE",
            "CANON_KIT_GLOSSARY_TERM_SECTION",
            "CANON_KIT_DUP_SURFACES",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "GATE_SDK_KIT_DIRS",
        ),
        "canon-kit",
        &[],
    ),
    // spec: evidence-kit/SPEC.md §check-producer-liveness — no walk root: both modes read named
    // files, set mode's `*.run` glob resolving a corpus rather than reading one.
    (
        "check-producer-liveness",
        producer_liveness::run,
        &[],
        &["EVIDENCE_KIT_LOCK_FILE"],
        "evidence-kit",
        PRODUCER_LIVENESS_NEEDS,
    ),
    // spec: gate-sdk/SPEC.md §check-path-dialect — one unbounded root, the crate source tree,
    // whose location is a knob's value rather than a literal this entry could name. The shell
    // corpus is `git ls-files`, which §check-reads-couples rules outside the walk class.
    (
        "check-path-dialect",
        path_dialect::run,
        &[("?", "", "", "dynamic@src/gates/path_dialect.rs:rule")],
        crate::walk::prune_knobs!("GATE_SDK_NATIVE_SRC", "GATE_SDK_TEST_GLOBS"),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-pipe-membership — no walk root: the corpus is `git ls-files`,
    // which §check-reads-couples rules outside the walk class
    (
        "check-pipe-membership",
        pipe_membership::run,
        &[],
        crate::walk::prune_knobs!("GATE_SDK_TESTS_DIR"),
        "gate-sdk",
        &[("git", "")],
    ),
    // spec: gate-sdk/SPEC.md §check-front-end-fail-open — two named files under the gate-sdk root
    // locator, so no walk root, and a reader that spawns nothing
    (
        "check-front-end-fail-open",
        front_end_fail_open::run,
        &[],
        &[],
        "gate-sdk",
        &[],
    ),
];

// spec: gate-sdk/SPEC.md §check-reads-couples — the live ground classes, each named by what retires
// its `?`; no further class is offered, since a `?` on a literal or literal-default root whose filter
// the field can express declares the root instead
pub const GROUND_CLASSES: &[&str] = &["dynamic"];

const fn ground_opens_with(ground: &str, class: &str) -> bool {
    let (g, c) = (ground.as_bytes(), class.as_bytes());
    if g.len() <= c.len() || g[c.len()] != b'@' {
        return false;
    }
    let mut i = 0;
    while i < c.len() {
        if g[i] != c[i] {
            return false;
        }
        i += 1;
    }
    true
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a `?` carries a classed ground and no filter or
// prune, which is what lets `--reads` print the ground in the second column; any other root carries
// no ground. Where the locator points is the registry unit tests' to hold, not the compiler's.
const fn root_declaration_holds(root: &str, filter: &str, prune: &str, ground: &str) -> bool {
    let undecidable = root.len() == 1 && root.as_bytes()[0] == b'?';
    if !undecidable {
        return ground.is_empty();
    }
    if !filter.is_empty() || !prune.is_empty() {
        return false;
    }
    let mut k = 0;
    while k < GROUND_CLASSES.len() {
        if ground_opens_with(ground, GROUND_CLASSES[k]) {
            return true;
        }
        k += 1;
    }
    false
}

const _: () = {
    let mut i = 0;
    while i < REGISTRY.len() {
        let roots = REGISTRY[i].2;
        let mut j = 0;
        while j < roots.len() {
            let (r, f, p, g) = roots[j];
            assert!(
                root_declaration_holds(r, f, p, g),
                "a `?` walk root needs a ground `<class>@<path>:<fn>`, the class `dynamic`, and \
                 no filter or prune, and any other root carries no ground \
                 (gate-sdk/SPEC.md §check-reads-couples)"
            );
            j += 1;
        }
        i += 1;
    }
};

// spec: gate-sdk/SPEC.md §run-gates — a gate's printed remedy names the adopter door: the binary
// `GATE_SDK_NATIVE_BIN` resolves, a relative one in the project a hook holds, spelled as a command by
// the installer's one spelling function
pub fn door_command(args: &str) -> Result<String, String> {
    let bin = crate::hook::at_project(&crate::walk::knob_scalar("GATE_SDK_NATIVE_BIN")?);
    Ok(format!("{} {}", door_spelling(&bin), args))
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — `gate_native_bin_spelled`'s rule for a gate to read, so a
// gate asking whether a word is a door spelling reaches the installer's speller through this module
pub fn door_spelling(bin: &str) -> String {
    crate::installer::init::command_token(bin)
}

// spec: gate-sdk/SPEC.md §run-gates — the same door for a gate answering in `i32`: a knob read that
// fails reports on stderr and yields `None`, and the caller's refusal, never a remedy without a door
pub fn door_or_report(gate: &str, args: &str) -> Option<String> {
    door_command(args).map_err(|e| eprintln!("{}: {}", gate, e)).ok()
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a member declaring the kit-root override
// refuses at exit 2 on an entry naming nothing, whatever helper its rule reads the roots through,
// but for one that reads them for some of its input alone, which refuses at that read
const ROOTS_ON_DEMAND: &[&str] = &["check-audit-findings"];

fn refuses_ahead(name: &str) -> bool {
    !ROOTS_ON_DEMAND.contains(&name) && declared_knobs(name).is_some_and(|k| k.contains(&"GATE_SDK_KIT_DIRS"))
}

pub fn kit_root_refusal(name: &str) -> Option<String> {
    refuses_ahead(name).then(crate::walk::declared_root_gone).flatten()
}

pub fn lookup(name: &str) -> Option<GateFn> {
    REGISTRY
        .iter()
        .find(|(n, _, _, _, _, _)| *n == name)
        .map(|(_, f, _, _, _, _)| *f)
}

pub fn roots(name: &str) -> Option<&'static [RootDecl]> {
    REGISTRY
        .iter()
        .find(|(n, _, _, _, _, _)| *n == name)
        .map(|(_, _, r, _, _, _)| *r)
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the optional kind prefix a declared filter field
// carries, which is what makes the interpretation the member's own walker's: the reader stands for a
// walk it cannot see, so the walker's matching discipline travels on the field or nowhere.
pub const FILTER_KINDS: &[&str] = &["glob:", "name:", "ext:"];

// spec: gate-sdk/SPEC.md §check-reads-couples — the else-guard prefix: `else:<SELECTOR>:` marks a
// declaration the walk takes only where `<SELECTOR>` resolves empty. It names the knob and never the
// knob's state, so a kit descriptor carries no consumer's configuration.
pub const FILTER_ELSE: &str = "else:";

// spec: gate-sdk/SPEC.md §check-reads-couples — a declaration's guard, and the field without it: the
// selector knob whose emptiness selects this branch, `None` for an unguarded declaration
pub fn filter_guard(spec: &str) -> (Option<&str>, &str) {
    match spec.strip_prefix(FILTER_ELSE).and_then(|r| r.split_once(':')) {
        Some((sel, rest)) => (Some(sel), rest),
        None => (None, spec),
    }
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the field with its guard and kind prefixes removed. A
// field carrying neither keeps its original meaning, a basename pattern, so every pre-existing
// declaration reads exactly as it did.
pub fn filter_source(spec: &str) -> &str {
    let (_, rest) = filter_guard(spec);
    FILTER_KINDS
        .iter()
        .find_map(|k| rest.strip_prefix(k))
        .unwrap_or(rest)
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the knob a declared filter field names, read from
// here by both its readers: `None` for the two forms that name no knob, the omitted field (an
// unfiltered walk) and `lit:<list>` (a kit literal the crate owns at the walk site)
pub fn filter_knob(spec: &str) -> Option<&str> {
    filter_reference(spec).map(|r| crate::knobs::reference(r).0)
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the knob reference a declared filter field names, a
// `<NAME>.<field>` projection kept whole
pub fn filter_reference(spec: &str) -> Option<&str> {
    let src = filter_source(spec);
    if src.is_empty() || src.starts_with("lit:") {
        return None;
    }
    Some(src.strip_prefix("knob:").unwrap_or(src))
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the union sentinel a member declares when the
// knob names it must resolve are not known until run time; it expands to every filter-knob name
// the registry carries
pub const EVERY_FILTER_KNOB: &str = "@every-filter-knob";

// spec: canon-kit/SPEC.md §check-provenance-seam — the consumer-roster arm resolves every static
// indexed or keyed row, so it declares them all and its declaration reaches every static kit
pub const EVERY_COLLECTION_KNOB: &str = "@every-collection-knob";

// spec: gate-sdk/SPEC.md §check-reads-couples — the expansion is a crate-internal carrier: the
// arm's own output stays one knob name per line, and no `.gate` descriptor field moves.
fn expanded_knobs() -> &'static [(&'static str, Vec<&'static str>)] {
    static EXPANDED: std::sync::OnceLock<Vec<(&'static str, Vec<&'static str>)>> =
        std::sync::OnceLock::new();
    EXPANDED.get_or_init(|| {
        // spec: gate-sdk/SPEC.md §check-reads-couples — a guard's selector knob and a knob-path
        // prune's knob are read by the resolver exactly as the filter knob is, so the union carries
        // all three or a declaration cannot be evaluated at all
        let mut filters: Vec<&'static str> = REGISTRY
            .iter()
            .flat_map(|(_, _, roots, _, _, _)| {
                roots.iter().flat_map(|(_, f, p, _)| {
                    [filter_knob(f), filter_guard(f).0].into_iter().flatten().chain(
                        p.split(',')
                            .filter_map(|t| t.strip_prefix("knob:"))
                            .map(crate::registry::knob_token_name),
                    )
                })
            })
            .collect();
        filters.sort();
        filters.dedup();
        let collections: Vec<&'static str> = crate::knobs::STATIC_KITS
            .iter()
            .flat_map(|k| k.rows.iter())
            .filter(|r| r.shape != crate::knobs::Shape::Scalar)
            .map(|r| r.name)
            .collect();
        REGISTRY
            .iter()
            .filter(|(_, _, _, k, _, _)| k.contains(&EVERY_FILTER_KNOB) || k.contains(&EVERY_COLLECTION_KNOB))
            .map(|(n, _, _, k, _, _)| {
                let mut out: Vec<&'static str> = k
                    .iter()
                    .copied()
                    .filter(|x| *x != EVERY_FILTER_KNOB && *x != EVERY_COLLECTION_KNOB)
                    .collect();
                let mut add = |set: &[&'static str]| {
                    for f in set {
                        if !out.contains(f) {
                            out.push(f);
                        }
                    }
                };
                if k.contains(&EVERY_FILTER_KNOB) {
                    add(&filters);
                }
                if k.contains(&EVERY_COLLECTION_KNOB) {
                    add(&collections);
                }
                (*n, out)
            })
            .collect()
    })
}

// spec: gate-sdk/SPEC.md §check-graph — a member's declared knobs, static names included, the set a
// `knob:` token is admissible against
pub fn declared(name: &str) -> Option<&'static [&'static str]> {
    declared_knobs(name)
}

// spec: gate-sdk/SPEC.md §The knob file — the knobs a member's own row spells, a class sentinel kept
// whole, since a member declaring a class reads those values as text and opens none of them
pub fn spelled(name: &str) -> &'static [&'static str] {
    REGISTRY.iter().find(|e| e.0 == name).map_or(&[], |e| e.3)
}

fn declared_knobs(name: &str) -> Option<&'static [&'static str]> {
    if let Some((_, v)) = expanded_knobs().iter().find(|(n, _)| *n == name) {
        return Some(v.as_slice());
    }
    REGISTRY
        .iter()
        .find(|(n, _, _, _, _, _)| *n == name)
        .map(|(_, _, _, k, _, _)| *k)
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — the requirement set `--needs` prints. A
// lookup by name rather than a roster, because the reader asks about one member at a time,
// exactly as `--reads` is asked.
pub fn needs(name: &str) -> Option<&'static [(&'static str, &'static str)]> {
    REGISTRY
        .iter()
        .find(|(n, _, _, _, _, _)| *n == name)
        .map(|(_, _, _, _, _, r)| *r)
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — `--list`'s two columns, the second
// naming the root whose declaration carries the member: a kit's `checks/`, or the consumer
// sentinel. Emitted together because the reader needs the owner to scope the roster at all.
pub fn names_with_owners() -> Vec<(&'static str, &'static str)> {
    REGISTRY.iter().map(|(n, _, _, _, o, _)| (*n, *o)).collect()
}

// spec: gate-sdk/SPEC.md §Meta-gate conservation for the binary substrate — each `?`
// absorbs one unmatched observed root, so the declaration is held to its arity. Pure, so
// the concrete-root branch is provable without a member that declares one.
// spec: gate-sdk/SPEC.md §The `# graph:` manifest — `--needs`' declaration is covered by this
// same function and not a second one: both arms declare in one two-field shape where `?` means
// *the registry cannot name this literal*, so one covering rule holds both to behavior.
#[cfg(test)]
fn declaration_covers(
    verb: &str,
    declared: &[(&str, &str)],
    observed: &[String],
) -> Result<(), String> {
    let mut wildcards = declared.iter().filter(|(d, _)| *d == "?").count();
    let mut undeclared: Vec<&str> = Vec::new();
    for o in observed {
        if declared.iter().any(|(d, _)| *d != "?" && d == o) {
            continue;
        }
        if wildcards > 0 {
            wildcards -= 1;
            continue;
        }
        undeclared.push(o.as_str());
    }
    if undeclared.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{} {:?} but declares {:?}",
        verb, undeclared, declared
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::programs;
    use crate::walk;

    // spec: gate-sdk/SPEC.md §The non-gate arm — a gate reading a command knob names it in a `?`
    // requirement row, so `--needs` answers which gates run a consumer's command; a gate that only
    // tests the knob for being set runs nothing and is listed here
    #[test]
    fn a_gate_reading_a_command_knob_requires_the_command_it_names() {
        const NEVER_SPAWNED: [(&str, &str); 1] = [("check-context-load", "CONTEXT_KIT_HOOK_CMD")];
        let missing: Vec<String> = REGISTRY
            .iter()
            .flat_map(|e| e.3.iter().map(move |k| (e, *k)))
            .filter(|(e, k)| k.ends_with("_CMD") && !NEVER_SPAWNED.contains(&(e.0, *k)))
            .filter(|(e, k)| !e.5.contains(&("?", *k)))
            .map(|(e, k)| format!("{} {}", e.0, k))
            .collect();
        assert!(missing.is_empty(), "no `?` requirement row for: {:?}", missing);
    }

    #[test]
    fn a_concrete_root_matches_by_equality_and_a_leftover_is_undeclared() {
        assert!(declaration_covers("walked", &[("corpus", "")], &["corpus".into()]).is_ok());
        assert!(
            declaration_covers("walked", &[("corpus", "")], &["corpus".into(), "other".into()]).is_err()
        );
        assert!(declaration_covers("walked", &[], &["corpus".into()]).is_err());
    }

    #[test]
    fn each_question_mark_absorbs_exactly_one_unbounded_root() {
        assert!(declaration_covers("walked", &[("?", "")], &["anything".into()]).is_ok());
        assert!(declaration_covers("walked", &[("?", "")], &["a".into(), "b".into()]).is_err());
        assert!(
            declaration_covers("walked", &[("corpus", ""), ("?", "")], &["corpus".into(), "x".into()])
                .is_ok()
        );
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the filter-knob half is a declaration about
    // the root, never a second root: a member declaring one root twice under two filters is
    // covered by one observation of that root, which is what the ported walk actually does.
    #[test]
    fn a_filter_knob_narrows_a_root_without_multiplying_it() {
        assert!(declaration_covers(
            "walked",
            &[(".", "KIT_A"), (".", "KIT_B")],
            &[".".into()]
        )
        .is_ok());
        assert!(declaration_covers("walked", &[(".", "KIT_A")], &["other".into()]).is_err());
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — every member declaring the kit-root override
    // has the dispatcher refuse an entry naming nothing, but the one that raises it at its own read
    #[test]
    fn one_member_alone_reads_the_kit_roots_on_demand() {
        let declaring: Vec<&str> = REGISTRY
            .iter()
            .map(|g| g.0)
            .filter(|n| declared_knobs(n).is_some_and(|k| k.contains(&"GATE_SDK_KIT_DIRS")))
            .collect();
        assert!(declaring.len() > 1, "the registry's kit-root readers vanished: {:?}", declaring);
        let late: Vec<&str> = declaring.into_iter().filter(|n| !refuses_ahead(n)).collect();
        assert_eq!(late, ["check-audit-findings"]);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a member reading the name set reads the
    // path set through the same prune, so a declaration naming the one names the other
    #[test]
    fn every_declaration_naming_the_prune_dirs_names_the_prune_paths() {
        let gates = REGISTRY.iter().map(|(name, _, _, knobs, _, _)| (*name, *knobs));
        let arms = crate::emit::ARMS.iter().map(|(arm, _, knobs)| (*arm, *knobs));
        let rows: Vec<(&str, &[&str])> = gates.chain(arms).collect();
        let naming: Vec<&str> =
            rows.iter().filter(|(_, k)| k.contains(&crate::walk::PRUNE_DIRS_KNOB)).map(|(n, _)| *n).collect();
        assert!(naming.len() > 1, "the registry's prune readers vanished: {:?}", naming);
        let missing: Vec<&str> = rows
            .iter()
            .filter(|(_, k)| k.contains(&crate::walk::PRUNE_DIRS_KNOB) && !k.contains(&crate::walk::PRUNE_PATHS_KNOB))
            .map(|(n, _)| *n)
            .collect();
        assert!(missing.is_empty(), "declares GATE_SDK_PRUNE_DIRS without {}: {:?}", crate::walk::PRUNE_PATHS_KNOB, missing);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the owner column is registry data
    // held to executed behavior: the declared root must carry the descriptor, over both root
    // shapes, which is why the name says root rather than kit.
    #[test]
    fn every_registry_member_declares_the_root_that_carries_its_descriptor() {
        assert!(!REGISTRY.is_empty(), "no member to assert over");
        let _env = crate::knobenv::lock();
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut gates_dir: Option<String> = None;
        for (name, _, _, _, owner, _) in REGISTRY {
            let declared = if *owner == "-" {
                let dir = gates_dir
                    .get_or_insert_with(|| resolve_gates_dir(&repo))
                    .clone();
                repo.join(dir).join(format!("{}.gate", name))
            } else {
                repo.join(owner).join("checks").join(format!("{}.gate", name))
            };
            assert!(
                declared.is_file(),
                "{} declares owner {}, but {} is not a file",
                name,
                owner,
                declared.display()
            );
        }
    }

    // spec: gate-sdk/SPEC.md §Meta-gate conservation for the binary substrate — the sentinel's
    // declaring root is a layout, resolved by the one owner of that value so the crate carries
    // no gates-directory default of its own.
    fn resolve_gates_dir(repo: &std::path::Path) -> String {
        let at = repo.display().to_string();
        let completed = crate::proc::run(
            &programs::BASH,
            &[
                "-c",
                "cd \"$1\" || exit 2; . gate-sdk/lib/gate.sh; gate_sdk_gates_dir",
                "bash",
                &at,
            ],
        )
        .expect("cannot run the shell library's gates-directory resolution");
        let out = completed
            .stdout()
            .expect("gate-sdk/lib/gate.sh could not resolve the gates directory");
        let dir = String::from_utf8_lossy(out).trim().to_string();
        assert!(
            !dir.is_empty(),
            "the shell library resolved no gates directory — a sentinel member's descriptor \
             would be looked for at the repo root"
        );
        dir
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — the case's own positional arguments, which are the
    // only anchors a case may relocate a declared walk to. A flag is not an anchor.
    fn relocations(args: &[String]) -> Vec<String> {
        args.iter()
            .filter(|a| !a.starts_with('-') && !a.is_empty())
            .cloned()
            .collect()
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — `declaration_covers` with the case's relocation
    // set: an observed root the case itself supplied as an anchor satisfies the declaration it
    // relocates, so the assertion keeps its force — an undeclared root no case argument names
    // still reds — without a `?` standing where a resolvable root could.
    // spec: gate-sdk/SPEC.md §check-reads-couples — the root/filter projection of a root declaration,
    // because the arity rule is about roots and the prune is a third dimension held separately
    fn two(declared: &[RootDecl]) -> Vec<(&'static str, &'static str)> {
        declared.iter().map(|(r, f, _, _)| (*r, *f)).collect()
    }

    fn declaration_covers_relocated(
        verb: &str,
        declared: &[RootDecl],
        observed: &[String],
        relocations: &[String],
    ) -> Result<(), String> {
        if declared.iter().all(|(d, _, _, _)| *d != "?") && !relocations.is_empty() {
            let kept: Vec<String> = observed
                .iter()
                .filter(|o| {
                    !relocations
                        .iter()
                        .any(|r| crate::walk::at_or_under(r, o))
                })
                .cloned()
                .collect();
            return declaration_covers(verb, &two(declared), &kept);
        }
        declaration_covers(verb, &two(declared), observed)
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — unit test A: the declared roots are
    // held to what the code does, by running each member over its own fixture cases with
    // the walk recorder on. Nothing else makes a self-declared read set trustworthy.
    // spec: gate-sdk/SPEC.md §check-crate-arms — in a linked worktree `check-crate-arms`' cases are
    // its refusal, pinned rather than observed: each must exit 2 on the refusal's first line, and any
    // other outcome fails as an unpinned case would
    fn pinned_refusal(name: &str, case: &std::path::Path, run: &Observation, linked: bool) -> bool {
        if !linked || name != "check-crate-arms" {
            return false;
        }
        let line = format!("{}: {}", name, crate_arms::LINKED_WORKTREE);
        assert!(
            run.rc == crate::exit::REFUSED && run.output.contains(&line),
            "{} on {} in a linked worktree exited {} without the refusal '{}':\n{}",
            name,
            case.display(),
            run.rc,
            line,
            run.output
        );
        println!("{} on {}: pinned as the linked-worktree refusal, not observed", name, case.display());
        true
    }

    #[test]
    fn every_registry_member_declares_the_roots_it_walks() {
        assert!(!REGISTRY.is_empty(), "no member to assert over");
        let _env = crate::knobenv::lock();
        let linked = walk::main_checkout_root().is_some();
        let mut cases_run = 0usize;
        let mut roots_observed = 0usize;
        let mut prunes_held = 0usize;
        for (name, _, declared, _, _, _) in REGISTRY {
            for case in walk::fixture_case_dirs(name) {
                // spec: gate-sdk/SPEC.md §check-reads-couples — the case is set on the observer's
                // spawn as the --run-gate-tests arm sets it, so an observed root is the same string
                // the gate would walk from the repo root in the battery.
                let run = observe_in_case(name, &case);
                if pinned_refusal(name, &case, &run, linked) {
                    continue;
                }
                assert!(
                    !matches!(run.rc, 2 | 3),
                    "{} errored on {} — an observation taken from a run that never walked \
                     would pass this test by being empty",
                    name,
                    case.display()
                );
                // spec: gate-sdk/SPEC.md §check-reads-couples — a declared root names the *deployed*
                // invocation's root, which the pre-commit hook dispatches with no trailing argv; a
                // case passing a positional relocates that same walk to a case-local anchor
                let relocated = relocations(&case_args(&case));
                // spec: gate-sdk/SPEC.md §The path-dialect contract — `./docs` and `docs` are one
                // root, so both sides of the comparison are spelled the way a declaration spells it
                let walked: Vec<String> =
                    run.walked.iter().map(|r| normalize_root(r)).collect();
                if let Err(e) =
                    declaration_covers_relocated("walked", declared, &walked, &relocated)
                {
                    panic!("{} on {}: {}", name, case.display(), e);
                }
                // spec: gate-sdk/SPEC.md §check-reads-couples — the prune half runs in the inverse
                // direction to the roots': a declared prune narrows the demand, so the risk is
                // declaring one the walk does not apply — **declared ⊆ observed**
                for (r, fspec, pspec, _) in declared.iter() {
                    // spec: gate-sdk/SPEC.md §check-reads-couples — a guarded branch the case's own
                    // configuration does not select describes a walk that did not run, so it applied
                    // no prune. The resolver skips such a declaration for the same reason.
                    if filter_guard(fspec)
                        .0
                        .is_some_and(|sel| run.selected.iter().any(|s| s == sel))
                    {
                        continue;
                    }
                    // spec: gate-sdk/SPEC.md §check-reads-couples — and a case that ran the walk is
                    // the only case that can hold its prune: an invocation taking a file list instead
                    // of a root walks nothing, so there is nothing to be held to
                    if !walked.iter().any(|o| o == r) {
                        continue;
                    }
                    // spec: gate-sdk/SPEC.md §check-reads-couples — a knob-path prune is held as the
                    // case resolved it, a literal as spelled
                    let globs: Vec<String> = pspec
                        .split(',')
                        .filter(|g| !g.is_empty())
                        .flat_map(|g| {
                            if g.starts_with("knob:") {
                                run.resolved.iter().filter(|(t, _)| t == g).map(|(_, v)| v.clone()).collect()
                            } else {
                                vec![g.to_string()]
                            }
                        })
                        .collect();
                    for g in &globs {
                        prunes_held += 1;
                        assert!(
                            run.pruned.iter().any(|o| o == g),
                            "{} on {} declares root '{}' pruning '{}', but its walk applied no such \
                             prune — a declared prune narrows the coverage demand, so an unapplied \
                             one hides exactly the gap this gate exists to catch (observed: {:?})",
                            name,
                            case.display(),
                            r,
                            g,
                            run.pruned
                        );
                    }
                }
                cases_run += 1;
                roots_observed += run.walked.len();
            }
        }
        assert!(cases_run > 0, "no fixture case found for any registry member");
        assert!(
            roots_observed > 0,
            "no member walked anything — the subset assertion above held over nothing"
        );
        // spec: gate-sdk/SPEC.md §check-reads-couples — the prune half cannot pass by holding over
        // nothing: a declared prune is the one form here whose failure direction is under-demand
        assert!(
            prunes_held > 0,
            "no declared prune was held to an executed walk — read the prune half as unverified \
             rather than as clean, because an unheld narrowing is what it exists to refuse"
        );
    }

    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — unit test A for `--needs`: each member
    // runs over its own fixture cases with the spawn recorder on, and observed must be a subset
    // of declared. That section owns why the direction is a subset and not an equality.
    // comment-tier-exempt: every offender is collected before the panic rather than the first,
    // which is a property of this test's loop and of nothing the SPEC describes
    #[test]
    fn every_registry_member_declares_the_programs_it_spawns() {
        assert!(!REGISTRY.is_empty(), "no member to assert over");
        let _env = crate::knobenv::lock();
        let linked = walk::main_checkout_root().is_some();
        let mut cases_run = 0usize;
        let mut offenders: Vec<String> = Vec::new();
        for (name, _, _, _, _, declared) in REGISTRY {
            for case in walk::fixture_case_dirs(name) {
                let run = observe_in_case(name, &case);
                if pinned_refusal(name, &case, &run, linked) {
                    continue;
                }
                assert!(
                    !matches!(run.rc, 2 | 3),
                    "{} errored on {} — an observation taken from a run that never spawned \
                     would pass this test by being empty",
                    name,
                    case.display()
                );
                if let Err(e) = declaration_covers("spawned", declared, &run.spawned) {
                    offenders.push(format!("{} on {}: {}", name, case.display(), e));
                }
                cases_run += 1;
            }
        }
        assert!(cases_run > 0, "no fixture case found for any registry member");
        assert!(
            offenders.is_empty(),
            "member(s) spawned a program their registry entry does not declare, so `--needs` \
             would under-report what a consumer's machine has to carry:\n  {}",
            offenders.join("\n  ")
        );
    }

    const OBSERVER_MARKER: &str = "CHECKWRIGHT_REGISTRY_OBSERVER";
    const OBSERVER_MEMBER: &str = "CHECKWRIGHT_REGISTRY_OBSERVER_MEMBER";
    const OBSERVER_SENTINEL: &str = "checkwright-registry-observer";

    struct Observation {
        rc: i32,
        output: String,
        walked: Vec<String>,
        spawned: Vec<String>,
        pruned: Vec<String>,
        selected: Vec<String>,
        resolved: Vec<(String, String)>,
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — the observer child is a case run, so it strips the
    // project designation as the fixture runner does, or the member would read the invoker's project
    fn observer_spawn(
        program: &programs::Program,
        args: &[&str],
        env: &[(String, String)],
        case: &std::path::Path,
    ) -> Result<crate::proc::Merged, String> {
        crate::proc::run_merged_scrubbed(program, args, env, case, &[walk::PROJECT_VAR])
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — the observer child meets no invoker designation
    #[cfg(unix)]
    #[test]
    fn the_observer_child_never_inherits_the_project_designation() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("cw-observer-designation-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let stub = programs::Program::consumer("test", crate::proc::designation_echo(&d));
        knobs.set(walk::PROJECT_VAR, &d.display().to_string());
        let seen = observer_spawn(&stub, &[], &[], &d).map(|m| (m.code(), String::from_utf8_lossy(m.output()).into_owned()));
        knobs.remove(walk::PROJECT_VAR);
        assert_eq!(seen, Ok((Some(0), "unset\n".to_string())), "the observer child saw the invoker's project designation");
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — a case directory is set on a spawn and never entered,
    // so the member runs in a child of this test binary whose working directory is the case
    fn observe_in_case(name: &str, case: &std::path::Path) -> Observation {
        let exe = crate::proc::self_image().expect("a running test has an executable");
        let exe = exe.display().to_string();
        let module = module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest);
        let observer = format!("{}::a_registry_member_run_inside_its_case_dir", module);
        // spec: gate-sdk/SPEC.md §Layout and configuration — the locator absolutized for the child, as
        // §run-gate-tests hands it to a case
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let sdk = root.join("gate-sdk");
        // spec: gate-sdk/SPEC.md §lib/gate.sh — the host binary overrides a case's own pin: the
        // observer asserts reach, which no pin moves, and a pinned stub need not start on every host
        let bin = root.join(crate::knobs::gate_sdk::host_native_bin());
        let mut env = vec![
            (OBSERVER_MARKER.to_string(), "1".to_string()),
            (OBSERVER_MEMBER.to_string(), name.to_string()),
            ("GATE_SDK_ROOT".to_string(), walk::normalize_abs(&sdk.display().to_string())),
            ("GATE_SDK_NATIVE_BIN".to_string(), walk::normalize_abs(&bin.display().to_string())),
        ];
        // spec: gate-sdk/SPEC.md §lib/gate.sh — a stub PowerShell host is a shebang script
        if cfg!(windows) {
            env.push((crate::substrate::KNOB.to_string(), String::new()));
        }
        // spec: gate-sdk/SPEC.md §check-crate-arms — in a linked worktree a crate-arms case reads a
        // scratch dir of its own, so no record the main checkout carries answers the pinned refusal
        let tmp = (name == "check-crate-arms" && walk::main_checkout_root().is_some())
            .then(|| crate::scratch::temp(format!("cw-crate-arms-observed-{}", std::process::id())));
        if let Some(t) = &tmp {
            env.push(("GATE_SDK_TMP_DIR".to_string(), walk::normalize_abs(&t.display().to_string())));
        }
        let merged = observer_spawn(
            &programs::Program::consumer("test", exe),
            &[&observer, "--exact", "--ignored", "--nocapture"],
            &env,
            case,
        )
        .unwrap_or_else(|e| panic!("{} on {}: {}", name, case.display(), e));
        let output = String::from_utf8_lossy(merged.output());
        assert_eq!(
            merged.code(),
            Some(0),
            "the observer child for {} on {} did not pass:\n{}",
            name,
            case.display(),
            output
        );
        let prefix = format!("{}\t", OBSERVER_SENTINEL);
        let mut rcs: Vec<i32> = Vec::new();
        let mut walked: Vec<String> = Vec::new();
        let mut spawned: Vec<String> = Vec::new();
        let mut pruned: Vec<String> = Vec::new();
        let mut selected: Vec<String> = Vec::new();
        let mut resolved: Vec<(String, String)> = Vec::new();
        for line in output.lines() {
            let Some(rest) = line.strip_prefix(&prefix) else {
                continue;
            };
            match rest.split_once('\t') {
                Some(("walked", root)) => walked.push(root.to_string()),
                Some(("spawned", program)) => spawned.push(program.to_string()),
                Some(("pruned", glob)) => pruned.push(glob.to_string()),
                Some(("selected", sel)) => selected.push(sel.to_string()),
                Some(("resolved", pair)) => match pair.split_once('\t') {
                    Some((tok, v)) => resolved.push((tok.to_string(), v.to_string())),
                    None => panic!("unparseable resolution line: {}", line),
                },
                Some(("exit", code)) => rcs.push(
                    code.parse()
                        .unwrap_or_else(|_| panic!("unparseable exit line: {}", line)),
                ),
                _ => panic!("unparseable observation line: {}", line),
            }
        }
        // spec: gate-sdk/SPEC.md §lib/gate.sh — a filter matching no test exits 0 and prints
        // nothing, so the exit line is what proves the observer ran at all
        assert_eq!(
            rcs.len(),
            1,
            "the observer child for {} on {} printed {} exit lines, not one:\n{}",
            name,
            case.display(),
            rcs.len(),
            output
        );
        Observation {
            rc: rcs[0],
            output: output.into_owned(),
            walked,
            spawned,
            pruned,
            selected,
            resolved,
        }
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the child `observe_in_case` spawns inside one fixture
    // case; ignored so a plain run skips it, and refusing without the marker so a run including
    // ignored cases cannot execute it in the test binary's own working directory
    #[test]
    #[ignore = "the registry coverage tests' child, run inside a fixture case"]
    fn a_registry_member_run_inside_its_case_dir() {
        let _knobs = crate::knobenv::lock();
        assert!(
            std::env::var_os(OBSERVER_MARKER).is_some(),
            "this case runs only as the registry coverage tests' child — in-process it would \
             observe a member in the test binary's working directory rather than a fixture case"
        );
        let name = std::env::var(OBSERVER_MEMBER).expect("the parent names the member to run");
        let entry = REGISTRY
            .iter()
            .find(|entry| entry.0 == name)
            .unwrap_or_else(|| panic!("no registry member named {}", name));
        let args = case_args(std::path::Path::new("."));
        // spec: gate-sdk/SPEC.md §Layout and configuration — the dispatcher reads the designation
        // before any arm, so its marker read is the dispatcher's spawn and never the member's
        walk::designation().expect("a fixture case designates no project");
        walk::recorder::start();
        crate::proc::recorder::start();
        let rc = (entry.1)(&args);
        let spawned = crate::proc::recorder::stop();
        let pruned = walk::recorder::stop_prunes();
        let walked = walk::recorder::stop();
        // spec: gate-sdk/SPEC.md §lib/gate.sh — the block opens on a newline, so a member's
        // unterminated last line cannot absorb the first sentinel
        let mut block = String::from("\n");
        for root in walked {
            block.push_str(&format!("{}\twalked\t{}\n", OBSERVER_SENTINEL, root));
        }
        for program in spawned {
            block.push_str(&format!("{}\tspawned\t{}\n", OBSERVER_SENTINEL, program));
        }
        for glob in pruned {
            block.push_str(&format!("{}\tpruned\t{}\n", OBSERVER_SENTINEL, glob));
        }
        // spec: gate-sdk/SPEC.md §check-reads-couples — an else-guard selector resolves in the case,
        // so the child reports each one its configuration selects
        for (_, fspec, _, _) in entry.2.iter() {
            if let Some(sel) = filter_guard(fspec).0 {
                if walk::knob_scalar(sel).is_ok_and(|v| !v.is_empty()) {
                    block.push_str(&format!("{}\tselected\t{}\n", OBSERVER_SENTINEL, sel));
                }
            }
        }
        // spec: gate-sdk/SPEC.md §check-reads-couples — a knob-path prune resolves in the case's own
        // configuration, as the walk resolved it, so the child reports each resolution
        for (_, _, pspec, _) in entry.2.iter() {
            for tok in pspec.split(',').filter(|t| t.starts_with("knob:")) {
                let values = crate::registry::knob_paths(tok)
                    .unwrap_or_else(|e| panic!("{}'s declared prune does not resolve: {}", name, e));
                for v in values {
                    block.push_str(&format!("{}\tresolved\t{}\t{}\n", OBSERVER_SENTINEL, tok, v));
                }
            }
        }
        block.push_str(&format!("{}\texit\t{}\n", OBSERVER_SENTINEL, rc));
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        // spec: gate-sdk/SPEC.md §The non-gate arm — a departed reader reads no block, so only a
        // failure that could leave a truncated one read as whole keeps the panic
        if let Err(e) = out.write_all(block.as_bytes()).and_then(|_| out.flush()) {
            if !crate::departed_reader(&e) {
                panic!("cannot write the observation block: {}", e);
            }
        }
    }

    // spec: gate-sdk/SPEC.md §run-gate-tests — the case's `args` file on the runner's own
    // terms: drop lines starting `#`, then split the rest on whitespace as its unquoted
    // expansion does, so this test and the runner cannot disagree about one case's argv.
    fn case_args(case: &std::path::Path) -> Vec<String> {
        let p = case.join("args");
        let text = match std::fs::read_to_string(&p) {
            Ok(t) => t,
            Err(_) => return Vec::new(),
        };
        text.lines()
            .filter(|l| !l.starts_with('#'))
            .flat_map(str::split_whitespace)
            .map(String::from)
            .collect()
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — every entry point whose *first* argument is a
    // **recursive** walk's root. `list_dir` is absent for the reason it is absent from the recorder:
    // the invariant is over a recursive walk and a single-level listing descends nothing.
    const ROOT_ENTRY_POINTS: &[&str] = &[
        "find_files",
        "find_files_linked",
        "find_named",
        "find_with_prune",
        "find_pruned",
        "find_matching",
        "find_link_entries_with_prune",
        "glob_files",
        "glob_corpus",
        "manifest_files",
        "configured_manifest_files",
        "manifest_files_sorted_stripped",
        "canonical_specs",
        "canonical_specs_sorted",
        "amendments",
        "amendments_held",
        "walk_held",
        "comment_surface",
        "governed_docs",
        "prune_kit_roots",
    ];

    // spec: gate-sdk/SPEC.md §check-reads-couples — value-preserving wrappers a root passes through
    const ROOT_WRAPPERS: &[&str] = &[
        "Path::new",
        "PathBuf::from",
        "fresh::strip_trailing_slash",
        "strip_trailing_slash",
        "spec::strip_dot_slash",
        "strip_dot_slash",
    ];

    // spec: gate-sdk/SPEC.md §check-reads-couples — value-preserving method tails, same reason
    const ROOT_TAILS: &[&str] = &[
        ".as_str()",
        ".to_string()",
        ".clone()",
        ".as_path()",
        ".display().to_string()",
        ".trim_end_matches('/')",
        ".trim_start_matches(\"./\")",
        ".to_owned()",
    ];

    fn ident_char(c: char) -> bool {
        c.is_ascii_alphanumeric() || c == '_'
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — one expression's text: up to the first top-level
    // comma, semicolon or unmatched closer, with string literals skipped so a comma inside one does
    // not cut it. Shared by the call-argument reader and the `let`-binding reader.
    fn first_arg(after_open: &str) -> Option<&str> {
        let b = after_open.as_bytes();
        let (mut depth, mut i, mut quote) = (0i32, 0usize, 0u8);
        while i < b.len() {
            let c = b[i];
            if quote != 0 {
                if c == b'\\' {
                    i += 2;
                    continue;
                }
                if c == quote {
                    quote = 0;
                }
                i += 1;
                continue;
            }
            match c {
                b'"' | b'\'' => quote = c,
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    if depth == 0 {
                        return Some(&after_open[..i]);
                    }
                    depth -= 1;
                }
                b',' | b';' if depth == 0 => return Some(&after_open[..i]),
                _ => {}
            }
            i += 1;
        }
        None
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — a root spelled repo-relative the way a
    // declaration spells it, so a resolved root and a declared one compare by equality
    fn normalize_root(lit: &str) -> String {
        let t = lit.trim_start_matches("./").trim_end_matches('/');
        if t.is_empty() { ".".to_string() } else { t.to_string() }
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the first `let <id> …= <expr>;` binding in the
    // module, at any depth: an identifier reaching a walk in one function is bound in another
    fn bindings_of<'a>(id: &str, text: &'a str) -> Vec<&'a str> {
        let mut out: Vec<&'a str> = Vec::new();
        for pat in [format!("let {} ", id), format!("let mut {} ", id), format!("let {}:", id)] {
            let mut from = 0usize;
            while let Some(at) = text[from..].find(&pat) {
                let start = from + at;
                from = start + pat.len();
                let Some(eq) = text[start..].find('=') else { continue };
                let rest = &text[start + eq + 1..];
                if let Some(end) = first_arg(rest) {
                    out.push(end);
                }
            }
        }
        out
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — delta 1's predicate implemented as a *property*
    // test: does this expression resolve to a literal path without running the gate? Every form it
    // cannot evaluate answers `None`, which is why the assertion below cannot false-fire upward.
    fn resolve_static(expr: &str, text: &str, depth: usize) -> Option<String> {
        if depth > 8 {
            return None;
        }
        // spec: gate-sdk/SPEC.md §check-reads-couples — a method chain broken across lines is one
        // expression, so the space a line break leaves before its `.` is removed rather than kept
        let flat = expr.split_whitespace().collect::<Vec<_>>().join(" ").replace(" .", ".");
        let mut e = flat.trim().to_string();
        while e.starts_with('&') || e.starts_with('*') {
            e = e[1..].trim().to_string();
        }
        e = e.trim_end_matches('?').trim().to_string();
        if e.len() >= 2 && e.starts_with('"') && e.ends_with('"') && !e[1..e.len() - 1].contains('"')
        {
            return Some(e[1..e.len() - 1].to_string());
        }
        for w in ROOT_WRAPPERS {
            if let Some(rest) = e.strip_prefix(&format!("{}(", w)) {
                return first_arg(rest).and_then(|a| resolve_static(a, text, depth + 1));
            }
        }
        for t in ROOT_TAILS {
            if let Some(head) = e.strip_suffix(t) {
                return resolve_static(head, text, depth + 1);
            }
        }
        // spec: gate-sdk/SPEC.md §check-reads-couples — the positional-root helper and the four
        // hand-spelled argv idioms beside it: an argument whose default is a literal resolves to
        // that literal, because the pre-commit hook dispatches with no trailing argv
        for p in ["fresh::positional(", "positional("] {
            if let Some(rest) = e.strip_prefix(p) {
                let mut args = rest;
                for _ in 0..2 {
                    let a = first_arg(args)?;
                    args = &args[a.len() + 1..];
                }
                return first_arg(args).and_then(|d| resolve_static(d, text, depth + 1));
            }
        }
        if e.contains("args.") || e.starts_with("match ") {
            for tail in ["unwrap_or(", "unwrap_or_else(|| "] {
                if let Some(at) = e.rfind(tail) {
                    let inner = &e[at + tail.len()..];
                    if let Some(a) = first_arg(inner) {
                        if let Some(r) = resolve_static(a, text, depth + 1) {
                            return Some(r);
                        }
                    }
                }
            }
            if let Some(at) = e.find("None =>") {
                let arm = &e[at + "None =>".len()..];
                if let Some(a) = first_arg(arm) {
                    if let Some(r) = resolve_static(a, text, depth + 1) {
                        return Some(r);
                    }
                }
            }
            return None;
        }
        if let Some(rest) = e.strip_prefix("format!(") {
            return resolve_format(rest, text, depth);
        }
        if !e.is_empty() && e.chars().all(ident_char) {
            if let Some(c) = const_literal(&e, text) {
                return Some(c);
            }
            for b in bindings_of(&e, text) {
                if let Some(r) = resolve_static(b, text, depth + 1) {
                    return Some(r);
                }
            }
        }
        None
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — a `const NAME: &str = "…";` the crate owns, which
    // is as statically known as an inline literal
    fn const_literal(name: &str, text: &str) -> Option<String> {
        let at = text.find(&format!("const {}:", name))?;
        let eq = text[at..].find('=')?;
        let arg = first_arg(&text[at + eq + 1..])?;
        let t = arg.trim();
        if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
            return Some(t[1..t.len() - 1].to_string());
        }
        None
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — a root composed by `format!` resolves only when
    // every operand does, which is what keeps a knob-valued path component out of the population
    fn resolve_format(rest: &str, text: &str, depth: usize) -> Option<String> {
        let tmpl = first_arg(rest)?.trim().to_string();
        if !(tmpl.starts_with('"') && tmpl.ends_with('"')) {
            return None;
        }
        let mut args = &rest[tmpl.len() + 1..];
        let mut parts: Vec<String> = Vec::new();
        while let Some(a) = first_arg(args) {
            if a.trim().is_empty() {
                break;
            }
            parts.push(resolve_static(a, text, depth + 1)?);
            if args.len() <= a.len() {
                break;
            }
            args = &args[a.len() + 1..];
        }
        let body = &tmpl[1..tmpl.len() - 1];
        let mut out = String::new();
        let mut used = 0usize;
        for (i, seg) in body.split("{}").enumerate() {
            if i > 0 {
                out.push_str(parts.get(used)?);
                used += 1;
            }
            out.push_str(seg);
        }
        Some(out)
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the module's own rule text, with its `#[cfg(test)]`
    // block and its comments removed: a literal in either is not a root the deployed gate walks
    fn rule_text(src: &str) -> String {
        crate::gates::door_binding::rust_region(src)
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — every statically resolvable walk root in one
    // module, per walk rather than per module: a member may walk several roots of different shapes
    fn static_roots(text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for name in ROOT_ENTRY_POINTS {
            let needle = format!("{}(", name);
            let mut from = 0usize;
            while let Some(at) = text[from..].find(&needle) {
                let start = from + at;
                from = start + needle.len();
                if start > 0 && text[..start].chars().next_back().is_some_and(ident_char) {
                    continue;
                }
                let Some(arg) = first_arg(&text[from..]) else { continue };
                if let Some(lit) = resolve_static(arg, text, 0) {
                    let r = normalize_root(&lit);
                    if !out.contains(&r) {
                        out.push(r);
                    }
                }
            }
        }
        out.sort();
        out
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — unit test C, the refusal: `?` is not an available
    // answer for a walk whose root resolves statically. Per walk, never per member — a member with
    // one resolvable and one unresolvable walk declares the first and keeps `?` for the second.
    #[test]
    fn no_member_answers_a_statically_resolvable_walk_root_with_a_question_mark() {
        assert!(!REGISTRY.is_empty(), "no member to assert over");
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/gates");
        let mut offenders: Vec<String> = Vec::new();
        let mut resolved = 0usize;
        for (name, _, declared, _, _, _) in REGISTRY {
            let module = src_dir.join(format!("{}.rs", name.trim_start_matches("check-").replace('-', "_")));
            let raw = std::fs::read_to_string(&module)
                .unwrap_or_else(|e| panic!("cannot read {}: {}", module.display(), e));
            for root in static_roots(&rule_text(&raw)) {
                resolved += 1;
                if !declared.iter().any(|(d, _, _, _)| *d == root) {
                    offenders.push(format!(
                        "{} walks the statically resolvable root '{}' but its registry entry \
                         declares {:?}",
                        name, root, declared
                    ));
                }
            }
        }
        assert!(
            resolved > 0,
            "no module resolved a static root — the refusal below held over nothing, so read it \
             as unverified rather than as clean"
        );
        assert!(
            offenders.is_empty(),
            "'?' means a root that cannot be bounded statically, and a resolvable root claiming it \
             is the foreclosed opt-out moved into the registry — declare the root (and the knob or \
             kit literal that bounds its walk) instead:\n  {}",
            offenders.join("\n  ")
        );
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — one `?` declaration site: the shared root const
    // whose body holds it, else the home module its member's dispatch function lives in
    #[derive(Clone)]
    struct Site {
        line: usize,
        ground: String,
        konst: Option<String>,
        home: Option<String>,
    }

    #[derive(Debug, PartialEq)]
    enum Placement {
        InModule,
        OffModule,
    }

    fn crate_root() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the sites are read off the registry's source text
    // rather than off `REGISTRY`, because a shared const is one site however many members use it and
    // the site is the unit a ground is authored at
    fn question_mark_sites(src: &str) -> Result<Vec<Site>, String> {
        const OPEN: &str = "(\"?\", \"\", \"\", \"";
        let body = crate::gates::door_binding::rust_region(src);
        let (mut konst, mut home): (Option<String>, Option<String>) = (None, None);
        let mut out: Vec<Site> = Vec::new();
        for (i, line) in body.lines().enumerate() {
            let t = line.trim();
            if t.starts_with("//") {
                continue;
            }
            if let Some((name, tail)) = t.strip_prefix("const ").and_then(|r| r.split_once(':')) {
                if tail.contains("RootDecl") {
                    konst = Some(name.to_string());
                }
            }
            if t == "];" {
                konst = None;
            }
            if let Some(m) = t.strip_suffix("::run,").filter(|m| m.chars().all(ident_char)) {
                home = Some(format!("src/gates/{}.rs", m));
            }
            let mut from = 0usize;
            while let Some(at) = line[from..].find(OPEN) {
                let start = from + at + OPEN.len();
                let end = start
                    + line[start..]
                        .find('"')
                        .ok_or_else(|| format!("mod.rs:{}: an unterminated ground", i + 1))?;
                out.push(Site {
                    line: i + 1,
                    ground: line[start..end].to_string(),
                    konst: konst.clone(),
                    home: if konst.is_some() { None } else { home.clone() },
                });
                from = end;
            }
        }
        Ok(out)
    }

    fn preceded_by_ident(text: &str, at: usize) -> bool {
        text[..at].chars().next_back().is_some_and(ident_char)
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the calls of a root-entry roster member in the body
    // of the one shipped function `func` names. The classifier gets no glob: a registered module is
    // shipped code whatever its name
    fn walks_in(path: &str, text: &str, func: &str) -> Result<usize, String> {
        let view = crate::rust_code::read(text).map_err(|l| format!("{}:{} does not parse", path, l))?;
        let test_from = walk::test_code(path, text, &[]);
        let mut bodies = crate::test_paths::Reader::new(text, &view, false).bodies(func);
        bodies.retain(|(start, _)| walk::shipped_line(test_from, view.line_of(*start)));
        let [(start, end)] = bodies[..] else {
            return Err(format!("{} defines `{}` {} times, not exactly once", path, func, bodies.len()));
        };
        let inside = view.calls.iter().filter(|c| start <= c.start && c.start < end);
        Ok(inside.filter(|c| ROOT_ENTRY_POINTS.contains(&c.name())).count())
    }

    fn names_symbol(text: &str, symbol: &str) -> bool {
        text.match_indices(symbol).any(|(at, _)| {
            !preceded_by_ident(text, at)
                && !text[at + symbol.len()..].chars().next().is_some_and(ident_char)
        })
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — the `via` clause's first hop and no further: the
    // symbol resolves, and the home module names it; the chain from it to the walk's function is recorded,
    // never proven
    fn via_verdict(site: &Site, via: &str, root: &std::path::Path) -> Result<(), String> {
        if let Some(name) = via.strip_prefix("const ") {
            return match &site.konst {
                Some(k) if k == name => Ok(()),
                _ => Err(format!("`via const {}` at a site outside that const's body", name)),
            };
        }
        let (Some(home), None) = (&site.home, &site.konst) else {
            return Err(format!(
                "a site inside const {} takes `via const {0}`, not `via {}`",
                site.konst.as_deref().unwrap_or("?"),
                via
            ));
        };
        let well_formed = |s: &str| !s.is_empty() && s.chars().all(ident_char);
        let (module, func) = via
            .rsplit_once("::")
            .filter(|(m, f)| m.split("::").all(well_formed) && well_formed(f))
            .ok_or_else(|| format!("`via {}` is not `<module>::<fn>` or `const <NAME>`", via))?;
        let rel = module.replace("::", "/");
        let defining = [format!("src/{}.rs", rel), format!("src/{}/mod.rs", rel)]
            .iter()
            .find_map(|p| std::fs::read_to_string(root.join(p)).ok())
            .unwrap_or_default();
        if !names_symbol(&defining, &format!("fn {}", func)) {
            return Err(format!("`via {}` has no definition in module {}", via, module));
        }
        let home_text = std::fs::read_to_string(root.join(home))
            .map_err(|e| format!("home module {} does not resolve: {}", home, e))?;
        let last = module.rsplit("::").next().unwrap_or(module);
        if !names_symbol(&home_text, &format!("{}::{}", last, func)) {
            return Err(format!("home module {} does not reference `via {}`", home, via));
        }
        Ok(())
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — presence and placement, which a gate can decide;
    // whether the class is the right one is not, and nothing here reads it past its spelling
    fn locator_verdict(site: &Site, root: &std::path::Path) -> Result<Placement, String> {
        let g = site.ground.as_str();
        let (class, rest) = g
            .split_once('@')
            .ok_or_else(|| format!("`{}` is not `<class>@<path>:<fn>`", g))?;
        if !GROUND_CLASSES.contains(&class) {
            return Err(format!("`{}` is not a ground class ({:?})", class, GROUND_CLASSES));
        }
        let (loc, via) = match rest.split_once(" via ") {
            Some((l, v)) => (l, Some(v)),
            None => (rest, None),
        };
        let (path, func) =
            loc.rsplit_once(':').ok_or_else(|| format!("`{}` is not `<path>:<fn>`", loc))?;
        let text = std::fs::read_to_string(root.join(path))
            .map_err(|e| format!("{} does not resolve: {}", loc, e))?;
        let walks = walks_in(path, &text, func)?;
        if walks != 1 {
            return Err(format!("`{}` holds {} calls of a root-entry roster member, not one", func, walks));
        }
        match (site.home.as_deref() == Some(path), via) {
            (true, None) => Ok(Placement::InModule),
            (true, Some(v)) => Err(format!("`via {}` is forbidden in-module", v)),
            (false, None) => Err(format!("{} is off its site's home module and carries no via clause", loc)),
            (false, Some(v)) => via_verdict(site, v, root).map(|_| Placement::OffModule),
        }
    }

    fn live_sites() -> Vec<Site> {
        let module = crate_root().join("src/gates/mod.rs");
        let src = std::fs::read_to_string(&module)
            .unwrap_or_else(|e| panic!("cannot read {}: {}", module.display(), e));
        question_mark_sites(&src).unwrap_or_else(|e| panic!("{}", e))
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — unit test D, the locator assertion: every `?` site
    // names a function holding one call of a root-entry roster member, its `via` clause present exactly
    // where that function lies off the site's home module. Its enumeration reports the site counts.
    #[test]
    fn every_question_mark_ground_locates_a_root_entry_call_at_its_placement() {
        let root = crate_root();
        let sites = live_sites();
        assert!(!sites.is_empty(), "no `?` declaration site found — the assertion held over nothing");
        let from_text: std::collections::BTreeSet<&str> =
            sites.iter().map(|s| s.ground.as_str()).collect();
        let from_registry: std::collections::BTreeSet<&str> = REGISTRY
            .iter()
            .flat_map(|(_, _, roots, _, _, _)| roots.iter())
            .filter(|(r, _, _, _)| *r == "?")
            .map(|(_, _, _, g)| *g)
            .collect();
        assert_eq!(
            from_text, from_registry,
            "the registry's `?` grounds and the sites read off its source disagree — a `?` spelled \
             other than `(\"?\", \"\", \"\", \"<ground>\")` on one line escapes the locator assertion"
        );
        let (mut in_module, mut off_module) = (0usize, 0usize);
        let mut by_class = std::collections::BTreeMap::<&str, usize>::new();
        let mut offenders: Vec<String> = Vec::new();
        for s in &sites {
            *by_class.entry(s.ground.split('@').next().unwrap_or("")).or_default() += 1;
            match locator_verdict(s, &root) {
                Ok(Placement::InModule) => in_module += 1,
                Ok(Placement::OffModule) => off_module += 1,
                Err(e) => offenders.push(format!("mod.rs:{}: {} — {}", s.line, s.ground, e)),
            }
        }
        println!(
            "`?` declaration sites: {} ({} in-module, {} off-module); by class: {:?}",
            sites.len(),
            in_module,
            off_module,
            by_class
        );
        assert!(
            offenders.is_empty(),
            "a `?` ground's locator names the function its walk is in, and these do not (gate-sdk/SPEC.md \
             §check-reads-couples):\n  {}",
            offenders.join("\n  ")
        );
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — each bad kind seeded from a live site, so the
    // refusal is proven against the tree it guards rather than against a line number that moves
    #[test]
    fn a_seeded_bad_locator_of_each_kind_is_refused() {
        let root = crate_root();
        let sites = live_sites();
        let pick = |want: Placement, konst: bool| {
            sites
                .iter()
                .find(|s| s.konst.is_some() == konst && locator_verdict(s, &root).as_ref() == Ok(&want))
                .cloned()
                .expect("a live site of each placement")
        };
        let inm = pick(Placement::InModule, false);
        let off = pick(Placement::OffModule, false);
        let (inm_loc, _) = inm.ground.split_once(" via ").unwrap_or((&inm.ground, ""));
        let (off_loc, off_via) = off.ground.split_once(" via ").expect("an off-module ground has a via");
        // spec: gate-sdk/SPEC.md §check-reads-couples — the `via const` form is grammar whether or not a
        // shared root const holds a `?` today, so its site is seeded off the live off-module locator
        let shared_via = "const SEEDED_ROOTS";
        let shared = Site {
            ground: format!("{} via {}", off_loc, shared_via),
            konst: Some("SEEDED_ROOTS".to_string()),
            home: None,
            ..off.clone()
        };
        assert_eq!(
            locator_verdict(&shared, &root),
            Ok(Placement::OffModule),
            "a well-formed `via const` locator at a site inside that const was refused"
        );
        let (off_module, _) = off_via.rsplit_once("::").expect("an inline off-module via names a fn");
        let refused = |base: &Site, root: &std::path::Path, ground: String, kind: &str| {
            let site = Site { ground: ground.clone(), ..base.clone() };
            match locator_verdict(&site, root) {
                Ok(p) => panic!("seeded {} locator `{}` was accepted as {:?}", kind, ground, p),
                Err(e) => assert!(e.contains(kind), "seeded `{}` refused for the wrong reason: {}", ground, e),
            }
        };
        let seeded = |base: &Site, ground: String, kind: &str| refused(base, &root, ground, kind);
        seeded(&inm, "dynamic@src/gates/no_such_module_seeded.rs:run".to_string(), "does not resolve");

        // spec: gate-sdk/SPEC.md §check-reads-couples — the function half's seeds stand in a module of
        // their own, so no live function has to hold two walks or lose one
        let made = crate::scratch::temp(format!("cw-ground-locator-{}", std::process::id()));
        std::fs::create_dir_all(made.join("src/gates")).expect("the seeded crate");
        let module = "src/gates/seeded.rs";
        let source = "fn one(d: &Path) -> Vec<PathBuf> { find_files(d, &[\"rs\"]) }\n\
                      fn gone() { /* find_files(d) */ let _ = \"glob_files(d)\"; list_dir(d); }\n\
                      fn both(d: &Path) { one(find_files(d, &[])); glob_files(d, &[]); }\n\
                      fn twice() { find_files(d); }\nmod m { fn twice() { find_files(d); } }\n\
                      #[cfg(test)]\nmod tests { fn tested() { find_files(d); } }\n";
        std::fs::write(made.join(module), source).expect("the seeded module");
        let own = Site { home: Some(module.to_string()), ..inm.clone() };
        let at = |func: &str| format!("dynamic@{}:{}", module, func);
        assert_eq!(locator_verdict(&Site { ground: at("one"), ..own.clone() }, &made), Ok(Placement::InModule));
        for (func, kind) in [
            ("absent", "0 times, not exactly once"),
            ("tested", "0 times, not exactly once"),
            ("twice", "2 times, not exactly once"),
            ("gone", "holds 0 calls of a root-entry roster member"),
            ("both", "holds 2 calls of a root-entry roster member"),
        ] {
            refused(&own, &made, at(func), kind);
        }
        let (_, inm_rest) = inm_loc.split_once('@').expect("a live locator has a class");
        seeded(&inm, format!("static@{}", inm_rest), "not a ground class");
        seeded(&off, off_loc.to_string(), "carries no via clause");
        seeded(&inm, format!("{} via {}", inm_loc, off_via), "forbidden in-module");
        seeded(&off, format!("{} via {}::no_such_fn_seeded", off_loc, off_module), "has no definition");
        seeded(&inm, off.ground.clone(), "does not reference");
        seeded(&off, format!("{} via {}", off_loc, shared_via), "outside that const's body");
        seeded(&shared, format!("{} via {}", off_loc, off_via), "takes `via const");
    }
}
