// spec: gate-sdk/SPEC.md §The non-gate arm — the ported arms. Each owes no descriptor, no
// registration and no fixture pair; it owes a test module in its own file, and a named caller: a
// regen command, a comparator calling `emit()`, a stage step, a gate reaching it in process.
use crate::programs;
pub mod agent_tiers;
pub mod agents_md_smoke;
pub mod always_loaded;
pub mod audit_due;
pub mod audit_file;
pub mod baseline_claims;
pub mod cache_ttl;
pub mod capture_drain;
pub mod catalog_refresh;
pub mod cite_survey;
pub mod clear_verdict;
pub mod close_surfaces;
pub mod compaction_census;
pub mod failure_census;
pub mod context_census;
pub mod context_load;
pub mod compare_settings_allow;
pub mod csmoke;
pub mod demo;
pub mod diff_baseline;
pub mod directions;
pub mod docs_mirror;
pub mod drift_report;
pub mod enforcement_map;
pub mod enter_stage;
pub mod entry_history;
pub mod enum_sets;
pub mod feature_roster;
pub mod env_probe;
pub mod consult_count;
pub mod file_consult;
pub mod file_gap;
pub mod file_install;
pub mod file_survey;
pub mod footprint;
pub mod foreign_run;
pub mod foreign_shells;
pub mod front_end_parity;
pub mod gate_argv;
pub mod git_hook;
pub mod handover_note;
pub mod hook_launcher;
pub mod graph;
pub mod import_gate_run;
pub mod instruction_imports;
pub mod install_delegation;
pub mod install_evidence;
pub mod install_drift;
pub mod install_gate_sdk;
pub mod install_hooks;
pub mod install_lifecycle;
pub mod install_size;
pub mod installer_smoke;
pub mod item_limits;
pub mod iteration_cost;
pub mod journal;
pub mod kfric;
pub mod kpi;
pub mod kpi_review;
pub mod lesson_sink;
pub mod llms;
pub mod lower_ceiling;
pub mod manual_ops;
pub mod md_index;
pub mod md_section;
pub mod md_unwrap;
pub mod md_wrap;
pub mod merge_test_shards;
pub mod merge_test_stack;
pub mod parse_gates_log;
pub mod parse_junit;
pub mod parse_libtest_json;
pub mod outbound_scan;
pub mod overhead_meter;
pub mod pack_installer;
pub mod parse_smoke_log;
pub mod parse_status_records;
pub mod peer_channel;
pub mod pipefail_fix;
pub mod projection_witness;
pub mod port_blockers;
pub mod price_coverage;
pub mod price_refresh;
pub mod product_statement;
pub mod pub_index;
pub mod pub_lang;
pub mod queue_counts;
pub mod queue_edges;
pub mod queue_flow;
pub mod queue_history;
pub mod queue_shipped;
pub mod queue_index;
pub mod queue_migrate;
pub mod queue_verbs;
pub mod reader_run;
pub mod reads_census;
pub mod release_body;
pub mod release_table;
pub mod hook_knobs;
pub mod docs_since;
pub mod rewrite;
pub mod scan_prompts;
pub mod selection_probe;
pub mod shipped_roster;
pub mod start_delivery;
pub mod stage_economics;
pub mod stale_literals;
pub mod stage_contract;
pub mod stage_rules;
pub mod statistics;
pub mod support_table;
pub mod task_economics;
pub mod term_overlap;
pub mod term_retired;
pub mod test_function_plan;
pub mod test_function_verdict;
pub mod test_scope_plan;
pub mod test_shard_plan;
pub mod test_stack_plan;
pub mod roadmap;
pub mod roadmap_lag;
pub mod ruling_staleness;
pub mod run_annotations;
pub mod run_config_variant;
pub mod run_consumer_smoke;
pub mod guard_primer;
pub mod guard_ps_variants;
pub mod guard_verdict;
pub mod guard_variants;
pub mod run_gate_tests;
pub mod run_guard_tests;
pub mod run_index_tests;
pub mod run_validate;
pub mod scratch_run;
pub mod session_id;
pub mod trajectory;
pub mod unregistered_report;
pub mod update_notice;
pub mod upgrade_smoke;
pub mod usage_trend;
pub mod value_rollup;
pub mod verify_gate_run;
pub mod wait_probe;

// spec: gate-sdk/SPEC.md §lib/gate.sh — gate_self_repo_prefix, degrading to nothing on no origin
// or an unrecognised form. It sits on the family because two arms render self-repo links, and a
// second copy of the normalisation is a second identity to disagree about.
pub fn self_repo_prefix(reference: &str) -> String {
    let origin = match crate::proc::run(&programs::GIT, &["remote", "get-url", "origin"]) {
        Ok(c) => match c.stdout() {
            Some(o) => String::from_utf8_lossy(o).trim().to_string(),
            None => return String::new(),
        },
        Err(_) => return String::new(),
    };
    if origin.is_empty() {
        return String::new();
    }
    let id = origin
        .strip_suffix(".git")
        .unwrap_or(&origin)
        .trim_end_matches('/')
        .to_string();
    let id = if let Some(rest) = id.strip_prefix("git@") {
        match rest.split_once(':') {
            Some((host, path)) => format!("https://{}/{}", host, path),
            None => return String::new(),
        }
    } else if id.starts_with("https://") || id.starts_with("http://") {
        id
    } else {
        return String::new();
    };
    format!("{}/blob/{}/", id, reference)
}

// spec: context-kit/SPEC.md §Index-first reading — the index walk both index arms share, sited
// here on `self_repo_prefix`'s reading: one traversal-exclusion set, so one copy of the walk.
// spec: gate-sdk/SPEC.md §The bin/-tool contract — the paths are free text, so a dash-led one is
// a shape refusal carrying the calling member's usage.
// spec: gate-sdk/SPEC.md §The crate's crosser — a given path enters the tree here, so it crosses
// here and the walk below spells every entry in the declared dialect.
pub fn targets(args: &[String], usage: &str) -> Result<Vec<String>, crate::exit::Fault> {
    use crate::exit::Fault;
    let args = file_survey::positionals(args, "path").map_err(|e| Fault::usage(format!("{}\n{}", e, usage)))?;
    if args.is_empty() {
        return Ok(vec![match crate::walk::toplevel_opt().map_err(Fault::tool)? {
            Some(t) => t,
            None => crate::walk::cwd().map_err(Fault::tool)?,
        }]);
    }
    Ok(args.iter().map(|a| crate::walk::cross_arg(a)).collect())
}

// spec: context-kit/SPEC.md §Index-first reading — `find <targets> -name <glob>` with the prune set
// matched below each target, never on the target or its ancestors, in that section's traversal and
// order, down to what a target that is neither a file nor a directory contributes.
pub fn corpus(targets: &[String], globs: &[&str]) -> Result<Vec<String>, String> {
    let prune = crate::walk::Prune::names(crate::walk::knob_array("CONTEXT_KIT_PRUNE_DIRS")?);
    let mut out: Vec<String> = Vec::new();
    for t in targets {
        let path = std::path::Path::new(t);
        if path.is_dir() {
            for p in crate::walk::find_link_entries_with_prune(path, &|n| prune.name(n))?
            {
                let p = p.display().to_string();
                let below = crate::walk::rel_under(t, &p).unwrap_or(&p);
                if !crate::walk::path_pruned(below, &prune) {
                    out.push(p);
                }
            }
        } else if path.is_file() {
            out.push(t.clone());
        }
    }
    out.retain(|p| {
        let base = p.rsplit('/').next().unwrap_or(p);
        globs.iter().any(|g| crate::walk::pattern_match(g, base))
    });
    out.sort_unstable();
    Ok(out)
}

// spec: context-kit/SPEC.md §Index-first reading — the path a block is headed by is repo-relative
// where the walk stayed inside the repository and the walked spelling otherwise, the shell form's
// prefix strip; the toplevel is resolved once per run rather than per file.
pub fn relative(root: &Option<String>, path: &str) -> String {
    match root {
        Some(r) => crate::walk::rel_under(r, path).unwrap_or(path).to_string(),
        None => path.to_string(),
    }
}

// spec: gate-sdk/SPEC.md §The non-gate arm — an arm's own read of one file, refusing with the path
// rather than through a gate's fail-closed diagnostic: this class returns a document, not a verdict
pub fn read_text(path: &str) -> Result<String, String> {
    read_bytes(path).map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn read_bytes(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("cannot read {}: {}", path, e))
}

// spec: evidence-kit/SPEC.md §The evidence adapters — the log is a parse arm's only positional: an
// empty one is a usage refusal, an absent one refused, and the arm parses its bytes
pub fn log_operand<'a>(args: &'a [String], usage: &str) -> Result<(&'a str, Vec<u8>), crate::exit::Fault> {
    use crate::exit::Fault;
    let log = args.first().map(String::as_str).unwrap_or("");
    if log.is_empty() {
        return Err(Fault::usage(format!("needs a <log>\n{}", usage)));
    }
    Ok((log, read_log(log)?))
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — a `Parsed` member whose operands are each a
// required `--name <value>`: the values in roster order, or a usage refusal printing the block
pub fn named_operands<const N: usize>(args: &[String], names: &[&str; N], usage: &str) -> Result<[String; N], crate::exit::Fault> {
    use crate::exit::Fault;
    let mut got: [Option<String>; N] = std::array::from_fn(|_| None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let Some(slot) = names.iter().position(|n| n == a) else {
            return Err(Fault::usage(format!("unknown operand '{}'\n{}", a, usage)));
        };
        let Some(v) = it.next() else {
            return Err(Fault::usage(format!("{} takes a value\n{}", a, usage)));
        };
        if got[slot].replace(v.clone()).is_some() {
            return Err(Fault::usage(format!("{} is given twice\n{}", a, usage)));
        }
    }
    let missing: Vec<&str> = names.iter().zip(&got).filter(|(_, g)| g.is_none()).map(|(n, _)| *n).collect();
    if !missing.is_empty() {
        return Err(Fault::usage(format!("missing {}\n{}", missing.join(", "), usage)));
    }
    Ok(got.map(Option::unwrap_or_default))
}

// spec: evidence-kit/SPEC.md §The evidence adapters — an absent log is refused with its path, and a
// present one is read whole, for every arm that takes a log
pub fn read_log(log: &str) -> Result<Vec<u8>, crate::exit::Fault> {
    require_log(log)?;
    read_bytes(log).map_err(|m| crate::exit::Fault::reading(log, m))
}

// spec: evidence-kit/SPEC.md §The evidence adapters — the absence refusal alone, for an arm that
// reads the log through its own parser
pub fn require_log(log: &str) -> Result<(), crate::exit::Fault> {
    if std::path::Path::new(log).is_file() {
        return Ok(());
    }
    Err(crate::exit::Fault::refused(format!("log not found: {}", log)))
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the arm's own argv tail, so a projection whose
// generator has a write-in-place mode takes it as a flag rather than needing a second arm. The
// returned string is what the arm prints: the document, or the action a write performed.
pub type EmitFn = fn(&[String]) -> Result<String, crate::exit::Fault>;

// spec: gate-sdk/SPEC.md §The non-gate arm — a non-gate arm either renders a document or returns an
// exit code; the class the table keys is *non-gate*, not *emitting*. The variant is a return shape,
// and an emitting one carries its argument grammar — no declared-knob union keys on either.
pub enum Arm {
    Emit(EmitFn, Grammar),
    Run(fn(&[String]) -> i32),
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — an `--emit-` member's argument grammar: `Flags`
// names every token the member reads, none for one taking no argument; `Parsed` is a member parsing
// its own argv, with the usage block its shape refusal prints.
pub enum Grammar {
    Flags(&'static [&'static str]),
    Parsed(&'static str),
}

impl Grammar {
    pub fn usage(&self, arm: &str) -> String {
        let name = arm.strip_prefix("--emit-").unwrap_or(arm);
        match self {
            Grammar::Parsed(block) => block.to_string(),
            Grammar::Flags([]) => format!("usage: --emit {}   (it takes no argument)", name),
            Grammar::Flags(flags) => {
                let opts: Vec<String> = flags.iter().map(|f| format!("[{}]", f)).collect();
                format!("usage: --emit {} {}", name, opts.join(" "))
            }
        }
    }
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — a token a `Flags` grammar does not name is
// refused before the member runs; a `Parsed` member's refusal prints as the member spelled it.
pub fn dispatch(arm: &str, f: EmitFn, grammar: &Grammar, args: &[String]) -> Result<String, crate::exit::Fault> {
    if let Grammar::Flags(flags) = grammar {
        if let Some(a) = args.iter().find(|a| !flags.contains(&a.as_str())) {
            return Err(crate::exit::Fault::usage(format!("{}: unrecognized argument: {}\n{}", arm, a, grammar.usage(arm))));
        }
    }
    f(args).map_err(|e| e.prefixed(arm))
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the registry union sentinel, owned beside `knobs`
// rather than beside the first member that spelled it: the expansion is the mechanism's.
pub const EVERY_REGISTERED_KNOB: &str = "@every-registered-knob";

// spec: gate-sdk/SPEC.md §The non-gate arm — the **arm table**, keyed by the arm's own flag spelling,
// each row carrying the arm's declared knob roster. `--emit-` is one arm family's spelling, not the
// table's name.
pub const ARMS: &[(&str, Arm, &[&str])] = &[
    (
        "--emit-footprint",
        Arm::Emit(footprint::emit, Grammar::Flags(&[])),
        &["CONTEXT_KIT_SURFACES"],
    ),
    // spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — the class's first member that is
    // not a stored projection: the roster's value is that it is recomputed at the moment close
    // reads it, so there is no comparator and must not be.
    (
        "--emit-close-surfaces",
        Arm::Emit(close_surfaces::emit, Grammar::Parsed(close_surfaces::USAGE)),
        crate::walk::prune_knobs!(
            "GATE_SDK_KIT_DIRS",
            "LIFECYCLE_KIT_ROSTER_BASENAME",
            "LIFECYCLE_KIT_CLOSE_SURFACE_GLOBS",
            "GATE_SDK_WORKFLOW_DIR",
        ),
    ),
    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — a reporting member whose callers
    // are the closing stage's repair step and a session running it by hand before relying on a
    // ruling; nothing stores its two reports, for the roster arm's reason above.
    (
        "--emit-ruling-staleness",
        Arm::Emit(ruling_staleness::emit, Grammar::Parsed(ruling_staleness::USAGE)),
        ruling_staleness::KNOBS,
    ),
    (
        "--emit-enforcement-map",
        Arm::Emit(enforcement_map::emit, Grammar::Flags(&[])),
        crate::walk::prune_knobs!(
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_ENFORCEMENT_FILE",
            "GATE_SDK_ENFORCEMENT_FRONT_MATTER",
            "GATE_SDK_ENFORCE_SCAN_DIR",
            "GATE_SDK_KIT_DIRS",
            "DRIFT_KIT_KPIS_FILE",
            "CONTEXT_KIT_SETTINGS_FILE",
            "CANON_KIT_DOCS_BLOB_REF",
            "EVIDENCE_KIT_SUITES",
            "EVIDENCE_KIT_RUN_*",
        ),
    ),
    // spec: docs/generated-projections.md §Generated projections and their freshness gates — the join
    // reads both sibling emitters live, so it declares the union of what they read.
    (
        "--emit-value-rollup",
        Arm::Emit(value_rollup::emit, Grammar::Flags(&["--write"])),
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
            value_rollup::PAGE_KNOB,
        ),
    ),
    // spec: docs/generated-projections.md §Generated projections and their freshness gates — a
    // repo-local projection beside the value rollup; its source and sites are this repo's descriptor
    // knobs, which a tree declaring none refuses by name
    (
        "--emit-product-statement",
        Arm::Emit(product_statement::emit, Grammar::Flags(&["--write"])),
        &[product_statement::SOURCE_KNOB, product_statement::SITES_KNOB],
    ),
    // spec: docs/agent-index.md §Inputs — the
    // agent index reads the docs root and the product statement's source, both declared knobs
    (
        "--emit-llms",
        Arm::Emit(llms::emit, Grammar::Flags(&["--write"])),
        &[llms::ROOT_KNOB, product_statement::SOURCE_KNOB],
    ),
    (
        "--emit-support-table",
        Arm::Emit(support_table::emit, Grammar::Flags(&["--write"])),
        &[support_table::PAGE_KNOB, support_table::COMPANION_KNOB],
    ),
    (
        "--emit-catalog-refresh",
        Arm::Emit(catalog_refresh::emit, Grammar::Parsed(catalog_refresh::USAGE)),
        &[support_table::COMPANION_KNOB],
    ),
    (
        "--emit-shipped-roster",
        Arm::Emit(shipped_roster::emit, Grammar::Parsed(shipped_roster::USAGE)),
        &[shipped_roster::TARGETS_KNOB, shipped_roster::RUNNERS_KNOB],
    ),
    (
        "--emit-install-size",
        Arm::Emit(install_size::emit, Grammar::Flags(&["--write"])),
        &[
            "GATE_SDK_KIT_DIRS",
            install_size::WITHHOLD_KNOB,
            install_size::INSTALLER_KNOB,
            install_size::PAGE_KNOB,
        ],
    ),
    (
        "--emit-release-table",
        Arm::Emit(release_table::emit, Grammar::Flags(&["--write"])),
        &[
            release_table::POSTS_KNOB,
            release_table::PAGE_KNOB,
            crate::release_sections::SECTIONS_KNOB,
            crate::release_sections::ALIASES_KNOB,
        ],
    ),
    (
        "--emit-release-body",
        Arm::Emit(release_body::emit, Grammar::Parsed(release_body::USAGE)),
        &[crate::release_sections::SECTIONS_KNOB, crate::release_sections::ALIASES_KNOB],
    ),
    // spec: gate-sdk/SPEC.md §check-hook-knobs-fresh — each row's default is the roster's, so the
    // pages dir is the one knob whose value it reads
    (
        "--emit-hook-knobs",
        Arm::Emit(hook_knobs::emit, Grammar::Flags(&["--write"])),
        &[hook_knobs::PAGES_KNOB],
    ),
    // spec: site-kit/SPEC.md §check-docs-since — the release note's commit writes the untagged
    // note's version over every governed page saying `unreleased`
    (
        "--emit-docs-since",
        Arm::Emit(docs_since::emit, Grammar::Flags(&["--write"])),
        crate::walk::prune_knobs!(
            docs_since::PAGES_KNOB,
            docs_since::NOTES_KNOB,
        ),
    ),
    // spec: canon-kit/SPEC.md §The reference-link grammar — the source set is derived from the
    // tracked tree rather than enumerated, so the configured values are the blob ref, the mirror
    // root, whether the SPECs ride in it, and the manifest set a path-less citation resolves into
    (
        "--emit-docs-mirror",
        Arm::Emit(docs_mirror::emit, Grammar::Parsed(docs_mirror::USAGE)),
        crate::walk::prune_knobs!(
            "CANON_KIT_DOCS_BLOB_REF",
            "CANON_KIT_MIRROR_ROOT",
            "CANON_KIT_MIRROR_SPECS",
            "GATE_SDK_KIT_DIRS",
            "CANON_KIT_SPEC_NAME",
            "CANON_KIT_SCAN_KIT_ROOTS",
            "CANON_KIT_MANIFEST_FILES",
            "CANON_KIT_PROSE_SURFACE_GLOBS",
        ),
    ),
    // spec: drift-kit/SPEC.md §The published-evidence extractor — the stage roster and the
    // evidence-surface pair are this consumer's vocabulary, so they are knobs; a
    // stage name in the crate would ship one project's lifecycle as everyone's
    (
        "--emit-trajectory",
        Arm::Emit(trajectory::emit, Grammar::Flags(&["--human"])),
        &[
            "DRIFT_KIT_TRAJECTORY_SURFACES",
            "DRIFT_KIT_GATES_FILE",
            "DRIFT_KIT_STAGES",
            "GATE_SDK_WORKFLOW_DIR",
        ],
    ),
    // spec: queue-kit/SPEC.md §The roadmap arm — the consumer's editorial vocabulary plus the
    // section trio that scopes the scan. TRACKS rides although the arm only prints it verbatim:
    // one table entry serves check-roadmap-fresh's caller too, and that one validates it.
    (
        "--emit-roadmap",
        Arm::Emit(roadmap::emit, Grammar::Parsed(roadmap::USAGE)),
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_HORIZONS",
            "QUEUE_KIT_TRACKS",
            "QUEUE_KIT_ROADMAP_FILE",
            "QUEUE_KIT_ROADMAP_MARKER",
        ],
    ),
    // spec: queue-kit/SPEC.md §The roadmap-lag arm — an `Arm::Emit` on the queue-history arm's
    // ground: a report with no 1, reading the done section and the history walk
    (
        "--emit-roadmap-lag",
        Arm::Emit(roadmap_lag::emit, Grammar::Parsed(roadmap_lag::USAGE)),
        roadmap_lag::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §check-graph — the theme is configured as a *path* rather than as
    // content: a knob value cannot carry a newline and a stylesheet is newline-bearing by
    // construction. Values are knobs; documents are paths.
    (
        "--emit-graph",
        Arm::Emit(graph::emit, Grammar::Flags(&[])),
        &[
            "GATE_SDK_GATES_DIR",
            "GATE_SDK_KIT_DIRS",
            "GATE_SDK_GRAPH_ARTIFACT",
            "GATE_SDK_GRAPH_THEME_DIR",
            "GATE_SDK_GRAPH_MAX_EDGES",
            "GATE_SDK_GRAPH_VOCAB",
            // spec: gate-sdk/SPEC.md §lib/gate.sh — this arm expands every member's `couples=`, so
            // it needs the knobs those tokens name rather than only its own: the sentinel stands
            // for them, read off the descriptor corpus.
            crate::registry::EVERY_COUPLES_KNOB,
        ],
    ),
    // spec: queue-kit/SPEC.md §The queue-index arm — the class's first *query* member as well as a
    // generator, and configured: a hardcoded flag would hide its reads from the knob-file derivation
    (
        "--emit-queue-index",
        Arm::Emit(queue_index::emit, Grammar::Parsed(queue_index::USAGE)),
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
            "QUEUE_KIT_ATTEND_CAP",
            "QUEUE_KIT_ICEBOX_AGE_DAYS",
            "QUEUE_KIT_ENTRY_CAP",
        ],
    ),
    // spec: queue-kit/SPEC.md §check-queue-entry-budget — an `Arm::Emit` on the family's own test:
    // the product is a report and the exit contract is two-valued, 0 with the report and 2 on a
    // usage error, the absence of a 1 being the member's whole point
    (
        "--emit-entry-history",
        Arm::Emit(entry_history::emit, Grammar::Parsed(entry_history::USAGE)),
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ENTRY_CAP",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
        ],
    ),
    // spec: queue-kit/SPEC.md §The queue-history arm — an `Arm::Emit` on entry-history's ground: a
    // report with no 1, over the same walk, declaring the done section a place reads
    (
        "--emit-queue-history",
        Arm::Emit(queue_history::emit, Grammar::Parsed(queue_history::USAGE)),
        queue_history::KNOBS,
    ),
    // spec: queue-kit/SPEC.md §The queue-shipped arm — an `Arm::Emit` on the queue-history arm's
    // ground: a state with no 1, over the same walk, declaring the release globs beside the places
    (
        "--emit-queue-shipped",
        Arm::Emit(queue_shipped::emit, Grammar::Parsed(queue_shipped::USAGE)),
        queue_shipped::KNOBS,
    ),
    // spec: queue-kit/SPEC.md §The queue-counts arm — the four knobs `Sections::active_and_deferred`
    // resolves, plus the queue file. `QUEUE_KIT_DONE_SECTION` deliberately not: Done is not a task
    // section, and the arm must not acquire a read it does not make.
    (
        "--emit-queue-counts",
        Arm::Emit(queue_counts::emit, Grammar::Parsed(queue_counts::USAGE)),
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
        ],
    ),
    // spec: queue-kit/SPEC.md §The queue-edges arm — the same section vocabulary read over entry
    // *bodies* rather than lead lines: a different question over the same file, so the two stay
    // two arms rather than one with a fourth mode.
    (
        "--emit-queue-edges",
        Arm::Emit(queue_edges::emit, Grammar::Parsed(queue_edges::USAGE)),
        &[
            "QUEUE_KIT_QUEUE_FILE",
            "QUEUE_KIT_ACTIVE_SECTIONS",
            "QUEUE_KIT_DEFERRED_SECTION",
            "QUEUE_KIT_ICEBOX_SECTION",
        ],
    ),
    // spec: queue-kit/SPEC.md §The queue-migrate arm — the grammar migration a consumer upgrading
    // queue-kit runs once, configured by the section vocabulary it rewrites within
    (
        "--emit-queue-migrate",
        Arm::Emit(queue_migrate::emit, Grammar::Parsed(queue_migrate::USAGE)),
        queue_migrate::KNOBS,
    ),
    // spec: context-kit/SPEC.md §Index-first reading — the markdown structural index. A table
    // member rather than a hardcoded flag because it reads a consumer knob, which a hardcoded flag
    // would hide from the knob-file derivation.
    (
        "--emit-md-index",
        Arm::Emit(md_index::emit, Grammar::Parsed(md_index::USAGE)),
        md_index::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §The non-gate arm — the class's first member whose row exists for
    // reachability rather than for configuration, its declared roster being empty.
    (
        "--emit-md-section",
        Arm::Emit(md_section::emit, Grammar::Parsed(md_section::USAGE)),
        md_section::KNOBS,
    ),
    (
        "--emit-term-overlap",
        Arm::Emit(term_overlap::emit, Grammar::Parsed(term_overlap::USAGE)),
        term_overlap::KNOBS,
    ),
    (
        "--emit-term-retired",
        Arm::Emit(term_retired::emit, Grammar::Parsed(term_retired::USAGE)),
        term_retired::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §check-pipefail-readers — the gate's remedy, its corpus the gate's
    (
        "--emit-pipefail-fix",
        Arm::Emit(pipefail_fix::emit, Grammar::Parsed(pipefail_fix::USAGE)),
        pipefail_fix::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §The since-base corpus — a worklist for a person reviewing a branch,
    // so a member of the class that judges nothing
    (
        "--emit-stale-literals",
        Arm::Emit(stale_literals::emit, Grammar::Parsed(stale_literals::USAGE)),
        stale_literals::KNOBS,
    ),
    // spec: canon-kit/SPEC.md §check-md-unwrapped — the gate's remedy, reading no knob: its
    // operands are the files, and the scanner is the gate's own
    (
        "--emit-md-unwrap",
        Arm::Emit(md_unwrap::emit, Grammar::Parsed(md_unwrap::USAGE)),
        md_unwrap::KNOBS,
    ),
    // spec: canon-kit/SPEC.md §check-md-line-width — the gate's remedy, reading the gate's knobs
    // through its one governance read, and the unwrap scanner's for what opens a block
    (
        "--emit-md-wrap",
        Arm::Emit(md_wrap::emit, Grammar::Parsed(md_wrap::USAGE)),
        md_wrap::KNOBS,
    ),
    // spec: canon-kit/SPEC.md §check-prose-bounds — the remedy of the two ceiling gates, its operand
    // the gate and its knobs both gates' own
    (
        "--emit-lower-ceiling",
        Arm::Emit(lower_ceiling::emit, Grammar::Parsed(lower_ceiling::USAGE)),
        lower_ceiling::KNOBS,
    ),
    // spec: context-kit/SPEC.md §Index-first reading — the public-surface dispatcher: the extractor
    // seam survives the port, so the two knobs that resolve it are declared beside the prune set.
    (
        "--emit-pub-index",
        Arm::Emit(pub_index::emit, Grammar::Parsed(pub_index::USAGE)),
        pub_index::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §port-blockers — the port oracle: three arms over two corpora, whose
    // `--tree` owed count is the port's completion predicate. A table member rather than a
    // hardcoded flag because it reads five structural knobs and an arbitrary sixth.
    (
        "--emit-port-blockers",
        Arm::Emit(port_blockers::emit, Grammar::Parsed(port_blockers::USAGE)),
        port_blockers::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §check-reads-couples — the `?` census, a projection over registry
    // field 2. It reads no knob and is a table member anyway: the family the table keys is what
    // `no_such_arm` prints, so an arm outside it is one a mistyped `--emit` cannot be steered to.
    (
        "--emit-reads-census",
        Arm::Emit(reads_census::emit, Grammar::Flags(&[])),
        reads_census::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The report skeleton — the collator, a table member rather than a
    // top-level flag: it reads its own knobs and its members' guard-kit knobs.
    (
        "--emit-drift-report",
        Arm::Emit(drift_report::emit, Grammar::Flags(&["--trend"])),
        drift_report::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §scan-prompts — the ranker, a table member on the forced-family
    // test rather than by resemblance: it reads three consumer knobs a hardcoded top-level
    // flag would hide from the knob-file derivation, and its free-text positional keeps the shape refusal.
    (
        "--emit-scan-prompts",
        Arm::Emit(scan_prompts::emit, Grammar::Parsed(scan_prompts::USAGE)),
        scan_prompts::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §guard-primer — the primer, a table member reading no knob, as the
    // `--emit-reads-census` row is: a mistyped `--emit` can be steered only to a table member.
    (
        "--emit-guard-primer",
        Arm::Emit(guard_primer::emit, Grammar::Flags(&[])),
        guard_primer::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §The workflow directory — the rotation drain every close triage runs
    // before reading a capture log, a table member so the front end's one `--emit` grant covers it
    (
        "--emit-capture-drain",
        Arm::Emit(capture_drain::emit, Grammar::Parsed(capture_drain::USAGE)),
        capture_drain::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §compare-settings-allow — the settings-allow advisory, a table
    // member on the forced-family test: its knobs are consumer configuration.
    (
        "--emit-compare-settings-allow",
        Arm::Emit(compare_settings_allow::emit, Grammar::Parsed(compare_settings_allow::USAGE)),
        compare_settings_allow::KNOBS,
    ),
    // spec: context-kit/SPEC.md §The always-loaded meter — the context meter, a table member
    // because it reads four consumer knobs a hardcoded flag would hide from the knob-file derivation;
    // its three modes arrive as operands, the shape `--hook` and `--wait-probe` already carry.
    (
        "--emit-always-loaded",
        Arm::Emit(always_loaded::emit, Grammar::Parsed(always_loaded::USAGE)),
        always_loaded::KNOBS,
    ),
    // spec: context-kit/SPEC.md §The load report — the per-role load, no operand
    (
        "--emit-context-load",
        Arm::Emit(context_load::emit, Grammar::Flags(&[])),
        context_load::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The survey record — the capture affordance, whose free-text
    // argv keeps the shape refusal and the `--` escape across the port while its help arm retires
    // to the front-end: the hazard belongs to the argument and the help belongs to the substrate.
    (
        "--emit-file-survey",
        Arm::Emit(file_survey::emit, Grammar::Parsed(file_survey::USAGE)),
        file_survey::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The committed gap inbox — the mid-iteration capture affordance,
    // riding the same argv-shape split as `--emit-file-survey`: the refusal and the `--` escape
    // cross the port with the argument, the help arm retires to the front-end.
    (
        "--emit-file-gap",
        Arm::Emit(file_gap::emit, Grammar::Parsed(file_gap::USAGE)),
        file_gap::KNOBS,
    ),
    // spec: context-kit/SPEC.md §The handover notes — a `Parsed` member for the free text its `--by`
    // and `--` spellings carry
    (
        "--emit-handover-note",
        Arm::Emit(handover_note::emit, Grammar::Parsed(handover_note::USAGE)),
        handover_note::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The journal arm — the resume-journal append, a `Parsed` member
    // on `--emit-file-gap`'s argv-shape split, with standard input where no text is given.
    (
        "--emit-journal",
        Arm::Emit(journal::emit, Grammar::Parsed(journal::USAGE)),
        journal::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The consult inbox — the consult-owed capture affordance, a
    // sibling of `--emit-file-gap` on the same argv-shape split.
    (
        "--emit-file-consult",
        Arm::Emit(file_consult::emit, Grammar::Parsed(file_consult::USAGE)),
        file_consult::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The consult inbox — the count the session brief prints, a table
    // member because it reads the inbox knob
    (
        "--emit-consult-count",
        Arm::Emit(consult_count::emit, Grammar::Flags(&[])),
        consult_count::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The peer request channel — the peer's filing arm
    (
        "--emit-peer-file",
        Arm::Emit(peer_channel::file, Grammar::Parsed(peer_channel::FILE_USAGE)),
        peer_channel::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The peer request channel — the receiver's read, a brief command
    (
        "--emit-peer-list",
        Arm::Emit(peer_channel::list, Grammar::Flags(&[])),
        peer_channel::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The peer request channel — the receiver's state writer
    (
        "--emit-peer-reply",
        Arm::Emit(peer_channel::reply, Grammar::Parsed(peer_channel::REPLY_USAGE)),
        peer_channel::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The peer request channel — the peer's adoption notice, a brief
    // command
    (
        "--emit-peer-ready",
        Arm::Emit(peer_channel::ready, Grammar::Parsed(peer_channel::READY_USAGE)),
        peer_channel::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The knowledge-friction loop — the capture affordance, riding the same
    // argv-shape split as `--emit-file-survey`: the refusal and the `--` escape cross the port with
    // the argument, the help arm retires to the front-end.
    (
        "--emit-kfric",
        Arm::Emit(kfric::emit, Grammar::Parsed(kfric::USAGE)),
        kfric::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The install-observation record — the observation-capture affordance,
    // riding the same argv-shape split as `--emit-kfric`: the refusal and the `--` escape cross the
    // port with the argument, the help arm retires to the front-end.
    (
        "--emit-file-install",
        Arm::Emit(file_install::emit, Grammar::Parsed(file_install::USAGE)),
        file_install::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The install-evidence projection — the public half of the same
    // channel, an aggregate-only projection a consumer's freshness gate byte-compares; it declares
    // the gates file because it classifies a red's gate name against that roster.
    (
        "--emit-install-evidence",
        Arm::Emit(install_evidence::emit, Grammar::Flags(&["--human"])),
        install_evidence::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The overhead meter — an `Arm::Emit` on the variant's own test: the
    // meter is advisory and exit is always 0, so no `1` is load-bearing and the `{0, 2, 3}` collapse
    // costs nothing. `--emit-kfric`'s shape — a document returned, a line appended beside it.
    (
        "--emit-overhead-meter",
        Arm::Emit(overhead_meter::emit, Grammar::Parsed(overhead_meter::USAGE)),
        overhead_meter::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The stage-economics meter — an `Arm::Emit` on the variant's own
    // test: the meter is advisory and exit is always 0, so no `1` is load-bearing. Its roster is
    // the meter's own seven knobs, every one of them a row of drift-kit's table.
    (
        "--emit-stage-economics",
        Arm::Emit(stage_economics::emit, Grammar::Flags(&[])),
        stage_economics::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The manual-operation meter — an `Arm::Emit` on the stage-economics
    // meter's own test; its roster is its three knobs, the log's metric dir, and the four the
    // meter's attribution reads.
    (
        "--emit-manual-ops",
        Arm::Emit(manual_ops::emit, Grammar::Parsed(manual_ops::USAGE)),
        manual_ops::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The compaction census — an `Arm::Emit` on the overhead meter's own
    // test: advisory, so no `1` is load-bearing
    (
        "--emit-compaction-census",
        Arm::Emit(compaction_census::emit, Grammar::Parsed(compaction_census::USAGE)),
        compaction_census::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The failure census — an `Arm::Emit` on the compaction census's own
    // test: a report, so no `1` is load-bearing
    (
        "--emit-failure-census",
        Arm::Emit(failure_census::emit, Grammar::Parsed(failure_census::USAGE)),
        failure_census::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The docs reader measure — an `Arm::Emit` on the compaction census's
    // own test: a stray is a reading, so no `1` is load-bearing
    (
        "--emit-reader-run",
        Arm::Emit(reader_run::emit, Grammar::Parsed(reader_run::USAGE)),
        reader_run::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §The context-size check — an `Arm::Emit` on the compaction
    // census's own test: a report, so no `1` is load-bearing
    (
        "--emit-context-census",
        Arm::Emit(context_census::emit, Grammar::Parsed(context_census::USAGE)),
        context_census::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The queue-flow arm — an `Arm::Emit` because exit is always 0 bar a
    // usage error, so no `1` is load-bearing; its roster is the KPI's pool knobs plus the state
    // file whose history the windows are read from.
    (
        "--emit-queue-flow",
        Arm::Emit(queue_flow::emit, Grammar::Parsed(queue_flow::USAGE)),
        queue_flow::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The iteration-cost arm — an `Arm::Emit` on the queue-flow arm's
    // ground; its roster is the windows' knobs plus the log, the suffix and the unit stages
    (
        "--emit-iteration-cost",
        Arm::Emit(iteration_cost::emit, Grammar::Parsed(iteration_cost::USAGE)),
        iteration_cost::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The measure review — an `Arm::Emit` pair: a refusal is exit 2 and a
    // due measure is a printed state, so no `1` is load-bearing
    (
        "--emit-kpi-review",
        Arm::Emit(kpi_review::emit, Grammar::Flags(&["--record"])),
        kpi_review::KNOBS,
    ),
    (
        "--emit-kpi-decide",
        Arm::Emit(kpi_review::decide, Grammar::Parsed(kpi_review::DECIDE_USAGE)),
        kpi_review::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The statistics view — an `Arm::Emit` because its whole exit grammar
    // is the 0/2/3 collapse; its roster is its file and the knobs of the harvests and reads it calls
    (
        "--emit-statistics",
        Arm::Emit(statistics::emit, Grammar::Parsed(statistics::USAGE)),
        statistics::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The survey record — the citation affordance: it derives no stage
    // and stamps no rev, so its sibling's state-file knob is deliberately off this roster.
    (
        "--emit-cite-survey",
        Arm::Emit(cite_survey::emit, Grammar::Parsed(cite_survey::USAGE)),
        cite_survey::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The due query — a `Parsed` member, since `--now` and `--event`
    // carry operands a `Flags` grammar cannot admit
    (
        "--emit-audit-due",
        Arm::Emit(audit_due::emit, Grammar::Parsed(audit_due::USAGE)),
        audit_due::KNOBS,
    ),
    // spec: doctrine-kit/SPEC.md §stage-rules — an `Arm::Emit` because the contract is a document
    // and both its failures are already exit 2 or 3, which is the variant's own collapse; reached
    // through the generic `--emit <name>` composer rather than a front-end branch of its own
    (
        "--emit-stage-rules",
        Arm::Emit(stage_rules::emit, Grammar::Parsed(stage_rules::USAGE)),
        stage_rules::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §The stage-contract arm — an `Arm::Emit` on stage-rules'
    // precedent: the contract is a document and each failure is exit 2 or 3
    (
        "--emit-stage-contract",
        Arm::Emit(stage_contract::emit, Grammar::Parsed(stage_contract::USAGE)),
        stage_contract::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §bin/session-id.sh — an empty-roster member whose roster must
    // stay empty rather than merely happening to be: neither name it reads is a row in
    // lifecycle-kit's static table, so a declared row would be an undeclared-name refusal
    (
        "--emit-session-id",
        Arm::Emit(session_id::emit, Grammar::Flags(&[])),
        session_id::KNOBS,
    ),
    // spec: canon-kit/SPEC.md §check-prose-enum — the bundled enum-set emitter, an `Arm::Emit`:
    // the contract is a document and every failure is already exit 2 or 3 spec: gate-sdk/SPEC.md §The
    // non-gate arm — a **two-kit** declared roster
    (
        "--emit-enum-sets",
        Arm::Emit(enum_sets::emit, Grammar::Flags(&[])),
        enum_sets::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §The non-gate arm — the static knob table published, an `Arm::Emit`
    // whose roster is empty by construction: the arm takes no knob and reads no file
    ("--emit-knob-roster", Arm::Emit(crate::knobs::emit, Grammar::Flags(&[crate::knobs::EXEMPTION_CLASS_FLAG])), &[]),
    // spec: gate-sdk/SPEC.md §The feature roster — the derived roster of what ships; its callers are
    // an adopter by hand and `init`'s post-upgrade view
    (
        "--emit-feature-roster",
        Arm::Emit(feature_roster::emit, Grammar::Parsed(feature_roster::USAGE)),
        feature_roster::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §The non-gate arm — the resolved static values, the one producer the
    // shell couples expander and every shell knob read take; its roster is its argv's closure
    (
        "--emit-knob-values",
        Arm::Emit(crate::knobs::values, Grammar::Parsed(crate::knobs::VALUES_USAGE)),
        &[crate::knobs::ARGV_STATIC_KNOBS],
    ),
    // spec: gate-sdk/SPEC.md §lib/gate.sh — the fixture-suite roster the workflows loop over
    (
        "--emit-fixture-suites",
        Arm::Emit(crate::registry::emit_fixture_suites, Grammar::Flags(&[])),
        &["GATE_SDK_KIT_DIRS", "GATE_SDK_GATES_DIR"],
    ),
    // spec: gate-sdk/SPEC.md §lib/gate.sh — a declaration's invocation argv, whose caller is
    // `gate_command`
    (
        "--emit-gate-argv",
        Arm::Emit(gate_argv::emit, Grammar::Parsed(gate_argv::USAGE)),
        gate_argv::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §The non-gate arm — the kit roots, derived from the gate-sdk root
    // locator, for the shell callers that still need the set
    (
        "--emit-kit-roots",
        Arm::Emit(crate::walk::emit_kit_roots, Grammar::Flags(&[])),
        &["GATE_SDK_KIT_DIRS"],
    ),
    // spec: context-kit/SPEC.md §check-memory-off — the gate's scan set, for the session-context
    // hook's step 5
    (
        "--emit-memory-dirs",
        Arm::Emit(crate::gates::memory_off::emit_memory_dirs, Grammar::Flags(&[])),
        &["CONTEXT_KIT_MEMORY_DIRS"],
    ),
    // spec: evidence-kit/SPEC.md §The baseline-claims arm — each baseline row as a `measured:`
    // oracle line, for a consumer's `CANON_KIT_MEASURED_CLAIMS_CMD` to name or append
    (
        "--emit-baseline-claims",
        Arm::Emit(baseline_claims::emit, Grammar::Flags(&[])),
        baseline_claims::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §The test-scope plan — a branch's tests ordered for a caller's test
    // step, the changed and dependent packages before the full suite
    (
        "--emit-test-scope-plan",
        Arm::Emit(test_scope_plan::emit, Grammar::Parsed(test_scope_plan::USAGE)),
        test_scope_plan::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §The test shards — a caller-built test list split into shards by a
    // hash of each unit's key, for a caller's matrix of test jobs
    (
        "--emit-test-shard-plan",
        Arm::Emit(test_shard_plan::emit, Grammar::Parsed(test_shard_plan::USAGE)),
        test_shard_plan::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §The test stack — a stack of heads checked as one linear chain from a
    // named base and planned, each head's change recorded
    (
        "--emit-test-stack-plan",
        Arm::Emit(test_stack_plan::emit, Grammar::Parsed(test_stack_plan::USAGE)),
        test_stack_plan::KNOBS,
    ),
    // spec: installer/SPEC.md §The update notice — read by doctor in process and by the
    // session-context hook's step 10
    (
        "--emit-update-notice",
        Arm::Emit(update_notice::emit, Grammar::Flags(&[])),
        update_notice::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §Layout and configuration — the parser arms, reached as the
    // *value* of `EVIDENCE_KIT_PARSER_<suite>` rather than as a named adapter
    (
        "--emit-parse-gates-log",
        Arm::Emit(parse_gates_log::emit, Grammar::Parsed(parse_gates_log::USAGE)),
        parse_gates_log::KNOBS,
    ),
    (
        "--emit-parse-smoke-log",
        Arm::Emit(parse_smoke_log::emit, Grammar::Parsed(parse_smoke_log::USAGE)),
        parse_smoke_log::KNOBS,
    ),
    (
        "--emit-parse-libtest-json",
        Arm::Emit(parse_libtest_json::emit, Grammar::Parsed(parse_libtest_json::USAGE)),
        parse_libtest_json::KNOBS,
    ),
    (
        "--emit-parse-status-records",
        Arm::Emit(parse_status_records::emit, Grammar::Parsed(parse_status_records::USAGE)),
        parse_status_records::KNOBS,
    ),
    (
        "--emit-parse-junit",
        Arm::Emit(parse_junit::emit, Grammar::Parsed(parse_junit::USAGE)),
        parse_junit::KNOBS,
    ),
    // spec: context-kit/SPEC.md §bin/env-probe — an action that reports, so an `Arm::Emit`: both
    // its failures are already exit 2 or 3, which is the variant's own collapse. Its one declared knob
    // is a row of context-kit's table.
    (
        "--emit-env-probe",
        Arm::Emit(env_probe::emit, Grammar::Flags(&[])),
        env_probe::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §Trend reporter — an `Arm::Emit` settled by the *absence* of a
    // 1 in the declared contract, the exact inverse of `--usage-verdict` below; the `--emit-`
    // spelling rides with the family, so no new front-end `case` arm is owed.
    (
        "--emit-usage-trend",
        Arm::Emit(usage_trend::emit, Grammar::Parsed(usage_trend::USAGE)),
        usage_trend::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the definitions' generator, an
    // `--emit-` member because its exit grammar is the collapse: 0 a report or a write, 2 a binding
    // a definition cannot resolve, 3 an unreadable definition
    (
        "--emit-agent-tiers",
        Arm::Emit(agent_tiers::emit, Grammar::Flags(&["--write"])),
        agent_tiers::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §run-gates — the battery runner: the class's first member
    // that returns a verdict rather than a document, and the reason the table is keyed by flag
    ("--run", Arm::Run(crate::runner::run), crate::runner::KNOBS),
    // spec: lifecycle-kit/SPEC.md §The filing arm — an `Arm::Run` because it spawns a consumer's
    // filing command, and a network spawner for that reason
    ("--audit-file", Arm::Run(audit_file::run), audit_file::KNOBS),
    // spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` because it spawns the consumer's
    // `gh`, and a network spawner for that reason
    ("--run-annotations", Arm::Run(run_annotations::run), run_annotations::KNOBS),
    // spec: gate-sdk/SPEC.md §run-gates — an `Arm::Run` because a stored verdict is an answer at 0,
    // a malformed or unconfigured request 2 and an unreadable record 3, a split the collapse erases
    (
        "--verdict-lookup",
        Arm::Run(crate::verdict_store::lookup),
        crate::verdict_store::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §run-gates — an `Arm::Run` for the lookup's split; its roster is the
    // registry resolution's, which it shares with `--run`
    (
        "--verdict-key",
        Arm::Run(crate::verdict_store::key_arm),
        &["GATE_SDK_GATES_DIR", "GATE_SDK_KIT_DIRS"],
    ),
    // spec: gate-sdk/SPEC.md §The non-gate arm — the one dispatching harness-integration arm; its
    // roster is a sentinel because the answer is one member's knobs, scoped by its own argv
    (
        "--hook",
        Arm::Run(crate::hook::run),
        &[crate::hook::EVERY_HOOK_KNOB, crate::hook::observe::LOG_KNOB],
    ),
    // spec: gate-sdk/SPEC.md §The non-gate arm — the two harness-integration arms that are not
    // members of `--hook`: neither speaks the hook protocol, so each names its own caller and
    // carries its own fixed roster rather than folding into an arm whose contract it would void
    (
        "--statusline",
        Arm::Run(crate::hook::statusline::run),
        crate::hook::statusline::KNOBS,
    ),
    (
        "--usage-poll",
        Arm::Run(crate::hook::poll::run),
        crate::hook::poll::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The price-coverage arm — an `Arm::Run` though it exits 0 on every
    // reading: its page half spawns a consumer's fetch, and the `--emit-` family is fence-safe
    (
        "--price-coverage",
        Arm::Run(price_coverage::run),
        price_coverage::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The price-refresh arm — an `Arm::Run` for `--price-coverage`'s
    // reason: it spawns a consumer's fetch and parser
    (
        "--price-refresh",
        Arm::Run(price_refresh::run),
        price_refresh::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The cache-TTL arm — an `Arm::Run`: it spawns a consumer's fetch and
    // parser during an attempt, and its exit 1 on an all-unpriced report is a verdict
    (
        "--cache-ttl",
        Arm::Run(cache_ttl::run),
        cache_ttl::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The task-economics arm — an `Arm::Run` for `--price-coverage`'s
    // reason: it spawns a consumer's key source
    (
        "--task-economics",
        Arm::Run(task_economics::run),
        task_economics::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §The agent-selection probe — an `Arm::Run` for `--price-coverage`'s
    // reason: it spawns a consumer's agent programs, which reach the network
    (
        "--selection-probe",
        Arm::Run(selection_probe::run),
        selection_probe::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §usage-verdict — an `Arm::Run` because its three-state exit
    // status carries a 1 a hook grades, which an emitting arm collapses to {0, 2, 3}; its callers are
    // a session brief, a kit smoke and a gate in process, so it is no harness-integration arm
    (
        "--usage-verdict",
        Arm::Run(crate::hook::verdict::run),
        crate::hook::verdict::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §model-verdict — an `Arm::Run` for `--usage-verdict`'s reason: its
    // 1, the session off its expected tier, is the signal its callers grade
    (
        "--model-verdict",
        Arm::Run(crate::hook::model_verdict::run),
        crate::hook::model_verdict::KNOBS,
    ),
    // spec: context-kit/SPEC.md §The clear verdict — an `Arm::Run` for the same reason: its 1, a session
    // not safe to clear, is the answer its caller acts on
    ("--clear-verdict", Arm::Run(clear_verdict::run), clear_verdict::KNOBS),
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — an `Arm::Run` because it spawns a
    // consumer's program that may reach the network, and its 1, a refused shape, is its own status
    (
        "--foreign-run",
        Arm::Run(foreign_run::run),
        foreign_run::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §Resuming a session — `--foreign-run`'s grounds: it spawns the
    // adapter's resume form, and its 1 is a refused shape
    (
        "--foreign-resume",
        Arm::Run(foreign_run::resume),
        foreign_run::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §scratch-run — an `Arm::Run` on two independent grounds: the runner
    // passes the child's exit code through verbatim, and its stdout must reach the terminal as the
    // child produces it rather than as a string returned at the end.
    (
        "--scratch-run",
        Arm::Run(scratch_run::run),
        scratch_run::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §rewrite — an `Arm::Run` because its contract is the 0/1/2/3 split an
    // emitting arm collapses, and a table member because it resolves `LIFECYCLE_KIT_STATE_FILE`
    (
        "--rewrite",
        Arm::Run(rewrite::run),
        rewrite::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §upgrade-smoke — the two-phase upgrade proof: an `Arm::Run` because
    // its contract is the 1-versus-2 split of its exit status, which an emitting arm collapses, and
    // a table member because it reads six knobs a hardcoded flag would hide from the knob-file derivation
    (
        "--upgrade-smoke",
        Arm::Run(upgrade_smoke::run),
        upgrade_smoke::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §run-config-variant — an `Arm::Run` because its contract is the
    // three-way exit, 0 nothing newly red, 1 a gate the variant reds, 2 no comparison made
    (
        "--run-config-variant",
        Arm::Run(run_config_variant::run),
        run_config_variant::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §unregistered-report — an `Arm::Run` because its 1, a measured reason
    // that moved, is a verdict; on the battery's roster because each member it runs is a battery run
    (
        "--unregistered-report",
        Arm::Run(unregistered_report::run),
        crate::runner::KNOBS,
    ),
    // spec: queue-kit/SPEC.md §The lesson-sink arm — an `Arm::Run` and not an `--emit-` member:
    // its contract is the sink's exit status, which an emitting arm cannot carry. Its caller is a
    // stage step, so it is not a harness-integration arm either
    (
        "--lesson-sink",
        Arm::Run(lesson_sink::run),
        lesson_sink::KNOBS,
    ),
    // spec: queue-kit/SPEC.md §The queue verbs — an `Arm::Run` because its 1, a move written under a
    // red post-check, is the status its caller acts on; its verb is an operand on `--hook`'s shape
    ("--queue", Arm::Run(queue_verbs::run), queue_verbs::KNOBS),
    // spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — an `Arm::Run` because the member
    // mutates two files and a git config key and emits no document; the `--install <op>` family is
    // refused with cause there, a hardcoded flag having no row to declare these eight knobs on
    (
        "--install-lifecycle",
        Arm::Run(install_lifecycle::run),
        install_lifecycle::KNOBS,
    ),
    // spec: doctrine-kit/SPEC.md §install-doctrine — an `Arm::Run` on the member above's own
    // precedent, and it reads two knobs the rowless `--install <op>` family could not declare. Its
    // callers are the adopter's install step, the kit's smoke, and `--init`, in-process.
    (
        "--install-doctrine",
        Arm::Run(crate::doctrine::run),
        crate::doctrine::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §install-delegation — the first member of the adopt-arm
    // contract (gate-sdk/SPEC.md §The adopt-arm contract), an `Arm::Run` reading its target knob
    // and the one token knob its clauses carry
    (
        "--install-delegation",
        Arm::Run(install_delegation::run),
        install_delegation::KNOBS,
    ),
    // spec: drift-kit/SPEC.md §install-drift — a member of the adopt-arm contract, an `Arm::Run`
    // reading its target knob and the log path its one clause carries
    (
        "--install-drift",
        Arm::Run(install_drift::run),
        install_drift::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §install-gate-sdk — a member of the adopt-arm contract, an `Arm::Run`
    // reading its target knob and the practices path its one clause carries
    (
        "--install-gate-sdk",
        Arm::Run(install_gate_sdk::run),
        install_gate_sdk::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §install-hooks — an `Arm::Run` because `check-identity`'s 1 surfaces
    // through this member's own status; it also declines the `--install <op>` family, whose
    // rowless contract could declare neither of the two knobs this one reads from kit config
    (
        "--install-hooks",
        Arm::Run(install_hooks::run),
        install_hooks::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §git-hook — an `Arm::Run` because its 1, a member's red, is the status
    // git refuses the commit on; its caller is git through the placed hooks, so it is no
    // harness-integration arm and does not fail open
    (
        "--git-hook",
        Arm::Run(git_hook::run),
        git_hook::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §measure-commit — an `Arm::Run` because a member's red ends it at 1
    // with no figure, and on the hook arm's knob roster because it is that arm's selection and dispatch
    (
        "--measure-commit",
        Arm::Run(git_hook::measure),
        git_hook::KNOBS,
    ),
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — an `Arm::Run` because the exit contract
    // is four-state and every code is load-bearing: 0 a stamp or a no-op, 1 a refusal, 2 a
    // usage or configuration refusal, 3 a tool error, and the state machine reads the difference.
    (
        "--enter-stage",
        Arm::Run(enter_stage::run),
        enter_stage::KNOBS,
    ),
    // spec: delegation-kit/SPEC.md §bin/wait-probe — an `Arm::Run` because its exit contract is
    // four-state: `report` returns 1 on an empty evidence file, an honest empty reading an emitting
    // arm would rewrite to the misuse code. Its subcommand word is an operand on `--hook`'s precedent
    (
        "--wait-probe",
        Arm::Run(wait_probe::run),
        wait_probe::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — an `Arm::Run` because the contract is
    // four-state and the difference is the member's whole product: the `--emit-` collapse makes
    // *a suite regressed* indistinguishable from *the run could not start*
    (
        "--run-validate",
        Arm::Run(run_validate::run),
        run_validate::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §bin/diff-baseline.sh — an `Arm::Run` although it does emit
    // findings on stdout, which is why the ground is stated: the family is excluded by the exit
    // contract, 1 being "NEW failures" and 2 the misuse code, not by the document test
    (
        "--diff-baseline",
        Arm::Run(diff_baseline::run),
        diff_baseline::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §verify-gate-run — an `Arm::Run` because 1 is a contradiction and 2
    // or 3 a Statement that could not be read or judged, a difference the `--emit-` collapse would erase
    (
        "--verify-gate-run",
        Arm::Run(verify_gate_run::run),
        verify_gate_run::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §The test shards — an `Arm::Run` because 1 is a failed run, 2 a
    // refused set and 3 an unreadable input, a difference the `--emit-` collapse would erase
    (
        "--merge-test-shards",
        Arm::Run(merge_test_shards::run),
        merge_test_shards::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §The test-function plan — an `Arm::Run` because it spawns the
    // consumer's lister, which may reach the network, so it stays out of the fence-safe set
    (
        "--test-function-plan",
        Arm::Run(test_function_plan::run),
        test_function_plan::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §The test-function plan — an `Arm::Run` because 1 is a listed name
    // with no result line, which the `--emit-` collapse would report as an unreadable input
    (
        "--test-function-verdict",
        Arm::Run(test_function_verdict::run),
        test_function_verdict::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §The test stack — an `Arm::Run` because 1 is a stack that does not
    // pass, 2 a refused set and 3 an unreadable input, a difference the `--emit-` collapse would erase
    (
        "--merge-test-stack",
        Arm::Run(merge_test_stack::run),
        merge_test_stack::KNOBS,
    ),
    // spec: evidence-kit/SPEC.md §import-gate-run — an `Arm::Run` because 1 is a contradiction with
    // nothing recorded, 2 a refusal and 3 an unreadable input, a difference the `--emit-` collapse
    // would erase
    (
        "--import-gate-run",
        Arm::Run(import_gate_run::run),
        import_gate_run::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §run-gate-tests — an `Arm::Run` because the contract is a four-valued
    // exit — 0 clean, 1 a logic failure, 2 a refusal, 3 a harness or fixture error — and a table
    // member because it reads three knobs a hardcoded flag would hide from the knob-file derivation
    (
        "--run-gate-tests",
        Arm::Run(run_gate_tests::run),
        run_gate_tests::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §Testing — an `Arm::Run` because the contract is a four-valued exit
    // an emitting arm collapses, and a table member because the arm needs the vendored guard-kit
    // root, a read a hardcoded flag would hide from the knob-file derivation
    (
        "--run-guard-tests",
        Arm::Run(run_guard_tests::run),
        run_guard_tests::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §guard-verdict — an `Arm::Run` because it prints the hook's answer and
    // spawns the binary it asks, so it may not join the fence-safe set
    (
        "--guard-verdict",
        Arm::Run(guard_verdict::run),
        guard_verdict::KNOBS,
    ),
    // spec: guard-kit/SPEC.md §Testing — the PowerShell re-spellings the Windows leg's host parses
    (
        "--emit-guard-ps-variants",
        Arm::Emit(run_guard_tests::emit_ps_variants, Grammar::Flags(&[])),
        &["GATE_SDK_KIT_DIRS"],
    ),
    // spec: context-kit/SPEC.md §Testing — an `Arm::Run` because the contract is the four-valued
    // exit the `index_tests` validate suite reads, and a table member because it reaches two kit
    // roots, a read a hardcoded flag would hide from the knob-file derivation
    (
        "--run-index-tests",
        Arm::Run(run_index_tests::run),
        run_index_tests::KNOBS,
    ),
    // spec: context-kit/SPEC.md §Testing — an `Arm::Run` because the contract is the verdict, which
    // an emitting arm cannot carry, and a table member because the vendoring reads the consumer's
    // kit roots and the binary placement the consumer's own `GATE_SDK_NATIVE_BIN`
    (
        "--agents-md-smoke",
        Arm::Run(agents_md_smoke::run),
        agents_md_smoke::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §Consumer smoke — an `Arm::Run` because the contract is the 1-versus-2
    // split of its exit status, which an emitting arm collapses, and a table member because the
    // vendoring and the binary placement both read the consumer's own knobs
    ("--run-demo", Arm::Run(demo::run), demo::KNOBS),
    // spec: gate-sdk/SPEC.md §Consumer smoke — an `Arm::Run` because the contract is the 1-versus-3
    // split of its exit status, and a table member because the vendoring and the probes read the
    // consumer's kit roots and binary path
    (
        "--run-consumer-smoke",
        Arm::Run(run_consumer_smoke::run),
        run_consumer_smoke::KNOBS,
    ),
    // spec: installer/SPEC.md §The consumer smoke — an `Arm::Run` because the contract is the
    // 0/1/3 split of clean, a finding about the payload and a harness precondition; a bare flag
    // because it spawns `npm`, so it may not join the fence-safe set by derivation
    (
        "--installer-smoke",
        Arm::Run(installer_smoke::run),
        installer_smoke::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §projection-witness — an `Arm::Run` because the contract is the 0/1/2
    // split of clean, a gate red outside its trigger, and a witness that could not run
    (
        "--projection-witness",
        Arm::Run(projection_witness::run),
        projection_witness::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §Consumer payload — the payload assembler, an `Arm::Run` because its
    // product is a tarball plus a receipt rather than a document, and a table member because all
    // three of its inputs are knobs a hardcoded flag would hide from the knob-file derivation
    (
        "--pack-installer",
        Arm::Run(pack_installer::run),
        pack_installer::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §run-gates — the front-end twin's held comparison, an `Arm::Run`
    // because its contract is the 0/1/3 split of identical, divergent and could-not-run
    (
        "--run-front-end-parity",
        Arm::Run(front_end_parity::run),
        front_end_parity::KNOBS,
    ),
    // spec: gate-sdk/SPEC.md §with-foreign-shells — an `Arm::Run` because the wrapped command's
    // status passes through and exits 2 and 3 are the arm's own
    (
        "--with-foreign-shells",
        Arm::Run(foreign_shells::run),
        foreign_shells::KNOBS,
    ),
];

// spec: gate-sdk/SPEC.md §The harness-integration arm — the fail-open set, the arms a front-end
// stub exits 0 for when the binary is absent; this declaration is authoritative and each stub's
// declaration line is its copy, held to it by check-front-end-fail-open
pub const FAIL_OPEN_ARMS: &[&str] = &["--hook", "--statusline"];

// spec: gate-sdk/SPEC.md §The non-gate arm — the fence-safe arm set; the `--emit-` family and every
// registered gate join by derivation in `fence_safe`, so only the rest are spelled here
pub const FENCE_SAFE_ARMS: &[&str] = &["--help", "--list", "--run", "--run-gate-tests"];

// spec: gate-sdk/SPEC.md §The non-gate arm — the read-only arm set, a subset of the fence-safe set.
pub const READ_ONLY_ARMS: &[&str] = &["--emit-md-section"];

pub fn fence_safe(arm: &str) -> bool {
    FENCE_SAFE_ARMS.contains(&arm)
        || emit_names().contains(&arm)
        || crate::gates::lookup(arm).is_some()
}

pub fn lookup(arm: &str) -> Option<&'static Arm> {
    ARMS
        .iter()
        .find(|(a, _, _)| *a == arm)
        .map(|(_, f, _)| f)
}

pub fn knobs(arm: &str) -> Option<&'static [&'static str]> {
    ARMS.iter().find(|(a, _, _)| *a == arm).map(|(_, _, k)| *k)
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the `--emit-` family's roster, read off the table
// rather than maintained beside it; the filter is the family the `--emit <name>` operand composes,
// which that section's refusal paragraph is why.
pub fn emit_names() -> Vec<&'static str> {
    ARMS
        .iter()
        .map(|(a, _, _)| *a)
        .filter(|a| a.starts_with("--emit-"))
        .collect()
}

pub fn arms() -> Vec<&'static str> {
    ARMS.iter().map(|(a, _, _)| *a).collect()
}

// spec: gate-sdk/SPEC.md §The non-gate arm — `no_such_arm`'s help line for an `--emit <name>` whose
// `--<name>` is an `Arm::Run` member, the form that runs
pub fn bare_flag_hint(name: &str) -> Option<String> {
    let flag = format!("--{}", name);
    matches!(lookup(&flag), Some(Arm::Run(_))).then(|| format!("{} is an arm spelled without --emit", flag))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: evidence-kit/SPEC.md §The evidence adapters — one prelude for every parse arm's log
    #[test]
    fn a_parse_arm_s_log_is_refused_empty_or_absent_and_read_as_bytes() {
        let none = log_operand(&[], "usage: x").expect_err("no log");
        assert_eq!(none.status(), crate::exit::USAGE);
        assert!(none.to_string().contains("needs a <log>\nusage: x"), "{}", none);
        let gone = log_operand(&["no-such-log".to_string()], "usage: x").expect_err("an absent log");
        assert!(gone.to_string().contains("log not found: no-such-log"), "{}", gone);
        let path = crate::scratch::temp(format!("cw-log-operand-{}", std::process::id()));
        std::fs::write(&path, b"a\xffb").unwrap();
        let args = [path.display().to_string()];
        let (log, bytes) = log_operand(&args, "usage: x").expect("a present log");
        assert_eq!((log, bytes.as_slice()), (args[0].as_str(), &b"a\xffb"[..]));
        std::fs::remove_file(&path).unwrap();
    }

    // spec: context-kit/SPEC.md §Index-first reading — the prune set binds below each target, so a
    // root under a pruned ancestor indexes whole while a pruned leaf below it is still excluded
    #[test]
    fn corpus_prunes_below_its_target_never_above() {
        let _knobs = crate::knobenv::lock();
        let base = crate::scratch::temp(format!("cw-corpus-prune-{}", std::process::id()));
        let root = base.join("build").join("r");
        std::fs::create_dir_all(root.join("target")).unwrap();
        std::fs::write(root.join("a.md"), "# a\n").unwrap();
        std::fs::write(root.join("target").join("t.md"), "# t\n").unwrap();
        let only_pruned = base.join("build").join("empty");
        std::fs::create_dir_all(only_pruned.join("dist")).unwrap();
        std::fs::write(only_pruned.join("dist").join("d.md"), "# d\n").unwrap();
        let r = crate::walk::cross_arg(&root.display().to_string());
        let a = crate::walk::child(std::path::Path::new(&r), "a.md").display().to_string();
        let got = corpus(std::slice::from_ref(&r), &["*.md"]);
        let file = corpus(std::slice::from_ref(&a), &["*.md"]);
        let empty = corpus(&[crate::walk::cross_arg(&only_pruned.display().to_string())], &["*.md"]);
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(got.unwrap(), vec![a.clone()], "the root's own file, and nothing under target/");
        assert_eq!(file.unwrap(), vec![a], "an explicit file target under a pruned ancestor");
        assert!(empty.unwrap().is_empty(), "a root holding only pruned subtrees");
    }

    // spec: gate-sdk/SPEC.md §The crate's crosser — a backslash-spelled target crosses where it
    // enters, so the walk below it answers in one dialect; a relative target stays relative
    #[test]
    fn a_given_target_crosses_into_the_declared_dialect() {
        let _knobs = crate::knobenv::lock();
        let args = vec![r"C:\w\docs".to_string(), r"docs\sub".to_string(), "a/b.md".to_string()];
        assert_eq!(targets(&args, "").unwrap(), vec!["C:/w/docs", "docs/sub", "a/b.md"]);
        let base = crate::scratch::temp(format!("cw-corpus-cross-{}", std::process::id()));
        std::fs::create_dir_all(base.join("sub")).unwrap();
        std::fs::write(base.join("sub").join("README.md"), "# r\n").unwrap();
        let t = format!("{}\\sub", crate::walk::cross_arg(&base.display().to_string()));
        let walked = corpus(&targets(std::slice::from_ref(&t), "").unwrap(), &["README.md"]);
        let file = corpus(&targets(&[format!("{}\\README.md", t)], "").unwrap(), &["README.md"]);
        let _ = std::fs::remove_dir_all(&base);
        let want = format!("{}/README.md", crate::walk::cross_arg(&t));
        assert_eq!(walked.unwrap(), vec![want.clone()], "a directory target walks in one dialect");
        assert_eq!(file.unwrap(), vec![want], "a file target's basename meets a whole-name glob");
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the table is keyed by the arm's own flag, so a
    // near-miss spelling resolves to nothing rather than to a different member
    #[test]
    fn an_arm_resolves_only_under_its_own_flag() {
        assert!(lookup("--emit-enum-sets").is_some());
        assert!(lookup("enum-sets").is_none());
        assert!(lookup("--emit-enum-set").is_none());
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — an unknown `--emit <name>` whose `--<name>` is an
    // `Arm::Run` member is told the form that runs; an `--emit-` member or no arm gets no such line
    #[test]
    fn an_emit_spelling_of_a_bare_flag_arm_names_the_bare_flag() {
        assert_eq!(
            bare_flag_hint("price-coverage").as_deref(),
            Some("--price-coverage is an arm spelled without --emit")
        );
        assert_eq!(bare_flag_hint("cache-ttl").as_deref(), Some("--cache-ttl is an arm spelled without --emit"));
        assert_eq!(bare_flag_hint("enum-sets"), None);
        assert_eq!(bare_flag_hint("no-such-arm"), None);
    }

    // spec: gate-sdk/SPEC.md §The harness-integration arm — a renamed or deleted fail-open arm reds
    // here, before a stub's copy can name an arm the binary no longer dispatches
    // spec: gate-sdk/SPEC.md §The non-gate arm — the crate's network spawners, the arms reaching
    // `curl`, `npm`, `docker`, a consumer's page fetch, its key source, its agent CLIs and a
    // foreign adapter, are never fence-safe: admitting one reds here rather than in an adopter's scratch
    #[test]
    fn no_network_spawning_arm_is_fence_safe() {
        const NETWORK_ARMS: &[&str] = &[
            "--usage-poll",
            "--pack-installer",
            "--installer-smoke",
            "--with-foreign-shells",
            "--price-coverage",
            "--price-refresh",
            "--cache-ttl",
            "--task-economics",
            "--selection-probe",
            "--foreign-run",
            "--foreign-resume",
            "--verify-gate-run",
            "--import-gate-run",
            "--run-validate",
            "--audit-file",
            "--run-annotations",
            "--test-function-plan",
        ];
        for arm in NETWORK_ARMS {
            assert!(lookup(arm).is_some(), "{} names no arm-table row", arm);
            assert!(!fence_safe(arm), "{} spawns a network program and is fence-safe", arm);
        }
        for arm in FENCE_SAFE_ARMS {
            assert!(
                lookup(arm).is_some() || ["--help", "--list"].contains(arm),
                "{} is fence-safe and names no arm",
                arm
            );
        }
        assert!(fence_safe("--emit-knob-roster"));
        assert!(!fence_safe("--emit"));
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — each read-only member names an arm-table row, is
    // fence-safe, and its module's rule text carries no write, removal, rename, copy, permission or
    // link call and no program spawn
    #[test]
    fn every_read_only_arm_is_a_fence_safe_read() {
        const SOURCES: &[(&str, &str)] = &[("--emit-md-section", include_str!("md_section.rs"))];
        const WRITES: &[&str] = &[
            "fs::write",
            "File::create",
            "OpenOptions",
            "create_dir",
            "remove_file",
            "remove_dir",
            "fs::rename",
            "fs::copy",
            "set_permissions",
            "hard_link",
            "symlink",
            "Command::new",
            "proc::",
            ".spawn(",
            "make_scratch",
        ];
        for arm in READ_ONLY_ARMS {
            assert!(lookup(arm).is_some(), "{} names no arm-table row", arm);
            assert!(fence_safe(arm), "{} is read-only and not fence-safe", arm);
            let src = SOURCES.iter().find(|(a, _)| a == arm).map(|(_, s)| *s);
            let src = src.unwrap_or_else(|| panic!("{} has no module source to scan", arm));
            let rule = src.split("#[cfg(test)]").next().unwrap_or(src);
            for line in rule.lines().filter(|l| !l.trim_start().starts_with("//")) {
                for w in WRITES {
                    assert!(!line.contains(w), "{} reaches '{}': {}", arm, w, line.trim());
                }
            }
        }
    }

    fn never_runs(_: &[String]) -> Result<String, crate::exit::Fault> {
        panic!("the dispatcher ran a member whose argv it should have refused")
    }


    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a surplus token is refused before the member
    // runs, and a declared flag is not
    #[test]
    fn a_flags_grammar_refuses_every_token_it_does_not_name() {
        let none = Grammar::Flags(&[]);
        let err = dispatch("--emit-x", never_runs, &none, &["bogus".to_string()]).expect_err("surplus");
        assert_eq!(err.kind, crate::exit::Kind::Usage);
        assert!(err.contains("unrecognized argument: bogus"), "{}", err);
        assert!(err.ends_with("usage: --emit x   (it takes no argument)"), "{}", err);
        let one = Grammar::Flags(&["--write"]);
        let err = dispatch("--emit-x", never_runs, &one, &["--write".into(), "-w".into()]).expect_err("-w");
        assert!(err.contains("unrecognized argument: -w\nusage: --emit x [--write]"), "{}", err);
        let ok = |_: &[String]| Ok("doc".to_string());
        assert_eq!(dispatch("--emit-x", ok, &one, &["--write".to_string()]), Ok("doc".to_string()));
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a `Parsed` member's shape refusal carries the
    // usage block it spelled, once, and its runtime refusal prints its cause alone
    #[test]
    fn a_parsed_refusal_prints_as_the_member_spelled_it() {
        let g = Grammar::Parsed("usage: --emit x <arg>");
        let shape = |_: &[String]| Err(crate::exit::Fault::usage("unrecognized option: --help\nusage: --emit x <arg>"));
        let err = dispatch("--emit-x", shape, &g, &["--help".to_string()]).expect_err("refusal");
        assert_eq!(&*err, "--emit-x: unrecognized option: --help\nusage: --emit x <arg>");
        assert_eq!(err.status(), crate::exit::USAGE);
        let runtime = |_: &[String]| Err(crate::exit::Fault::tool("cannot run git"));
        let err = dispatch("--emit-x", runtime, &g, &[]).expect_err("refusal");
        assert_eq!(&*err, "--emit-x: cannot run git");
        assert_eq!(err.status(), crate::exit::TOOL);
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — every emitting row declares a usage block that
    // names its own member, so no row's refusal can print another member's grammar
    #[test]
    fn every_emitting_row_declares_its_own_usage() {
        for (arm, variant, _) in ARMS {
            if let Arm::Emit(_, g) = variant {
                let name = arm.strip_prefix("--emit-").expect("an Arm::Emit row spells --emit-<name>");
                let first = g.usage(arm).lines().next().unwrap_or_default().to_string();
                assert!(
                    first.starts_with("usage:") && first.contains(&format!("--emit {} ", name))
                        || first.ends_with(&format!("--emit {}", name)),
                    "{} declares a usage block naming another grammar: {}",
                    arm,
                    first
                );
            }
        }
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the testing floor's census: each row's function
    // resolves to its file, and that file carries a test module, and so does each `--hook` member's.
    // Presence, never coverage.
    #[test]
    fn every_arm_table_row_resolves_to_a_file_with_a_test_module() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let src = std::fs::read_to_string(root.join("emit/mod.rs")).expect("the arm table's file reads");
        let start = src.find("pub const ARMS:").expect("the arm table's declaration");
        let end = start + src[start..].find("\n];").expect("the arm table's close");
        let table = &src[start..end];
        let mut rows = 0;
        let mut offending: Vec<String> = Vec::new();
        for token in ["Arm::Emit(", "Arm::Run("] {
            for (at, _) in table.match_indices(token) {
                rows += 1;
                let path: String = table[at + token.len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':')
                    .collect();
                let segs: Vec<&str> = path.split("::").collect();
                let module = match segs.split_last() {
                    Some((_, ["crate", rest @ ..])) => rest.join("/"),
                    Some((_, rest)) => format!("emit/{}", rest.join("/")),
                    None => String::new(),
                };
                let file = [format!("{}.rs", module), format!("{}/mod.rs", module)]
                    .into_iter()
                    .map(|f| root.join(f))
                    .find(|f| f.is_file());
                let tested = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|t| {
                    t.lines().any(|l| l.trim_start().starts_with("#[cfg(test)]"))
                });
                if !tested {
                    let shown = file.map_or_else(
                        || format!("{}.rs (absent)", module),
                        |f| f.strip_prefix(&root).unwrap_or(&f).display().to_string(),
                    );
                    offending.push(format!("{} -> {}", path, shown));
                }
            }
        }
        assert_eq!(rows, ARMS.len(), "the census read {} rows of the {} the table holds", rows, ARMS.len());
        let hooks = std::fs::read_to_string(root.join("hook/mod.rs")).expect("the member table's file reads");
        let start = hooks.find("pub const HOOKS:").expect("the member table's declaration");
        let end = start + hooks[start..].find("\n];").expect("the member table's close");
        let mut members = 0;
        for (at, _) in hooks[start..end].match_indices("::run") {
            members += 1;
            let module: String = hooks[start..start + at]
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let file = root.join(format!("hook/{}.rs", module));
            let tested = std::fs::read_to_string(&file)
                .is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("#[cfg(test)]")));
            if !tested {
                offending.push(format!("--hook {}::run -> hook/{}.rs", module, module));
            }
        }
        assert_eq!(
            members,
            crate::hook::HOOKS.len(),
            "the census read {} members of the {} the hook table holds",
            members,
            crate::hook::HOOKS.len()
        );
        assert!(
            offending.is_empty(),
            "arm-table rows and --hook members whose file carries no #[cfg(test)] module:\n  {}",
            offending.join("\n  ")
        );
    }

    #[test]
    fn every_fail_open_arm_is_an_arm_table_row() {
        for arm in FAIL_OPEN_ARMS {
            assert!(lookup(arm).is_some(), "{} names no arm-table row", arm);
        }
    }
}
