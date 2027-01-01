// spec: gate-sdk/SPEC.md §The feature roster — one row per shipped gate, hook member, arm and skill
// template, its purpose and its derived state in this tree; knobs and KPIs keep their own rosters
use crate::exit::{self, Fault};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;

pub const CONTRACT: &str = "1.1.0";

pub const KNOBS: &[&str] = crate::walk::prune_knobs!(
    "GATE_SDK_GATES_DIR",
    "GATE_SDK_KIT_DIRS",
    "LIFECYCLE_KIT_SKILLS_DIR",
    "CONTEXT_KIT_SETTINGS_FILE",
    "GUARD_KIT_SETTINGS",
    "GUARD_KIT_SETTINGS_LOCAL",
    super::EVERY_REGISTERED_KNOB,
);

pub const USAGE: &str = "usage: --emit feature-roster [--json] [--sarif <log>]\n  prints one row per shipped gate, hook member, arm and skill template with its state in this tree\n  --sarif <log> overlays a battery's SARIF log on the armed gate rows";

pub const CLASSES: [&str; 4] = ["gate", "hook", "arm", "skill"];

// spec: gate-sdk/SPEC.md §The feature roster — one line per arm and hook member, since neither
// table's tuple carries a purpose and a parallel table keeps both shapes and their readers unchanged
pub const PURPOSE: &[(&str, &str)] = &[
    ("--emit-footprint", "per-kit two-tier context footprint, measured and rendered"),
    ("--emit-close-surfaces", "every declared close surface, unioned with the workflow directory's capture tier"),
    ("--emit-ruling-staleness", "dispatches each declared ruling oracle and reports every conditioned ruling left undeclared"),
    ("--emit-enforcement-map", "the kit-to-surface-to-class map emitted from the class registries"),
    ("--emit-value-rollup", "the enforcement map's per-kit class counts joined to the footprint's per-kit token cost"),
    ("--emit-product-statement", "the product statement, one source rendered per site kind"),
    ("--emit-llms", "the agent index, llms.txt and llms-full.txt, projected from the nav model"),
    ("--emit-support-table", "one row per proven check, one column per toolkit line"),
    ("--emit-catalog-refresh", "the lines of the Spec Kit catalog's version update that one release moves"),
    ("--emit-shipped-roster", "the target roster one release ships, with each target no runner built named as absent"),
    ("--emit-install-size", "what an install places, derived from the index the packer packs"),
    ("--emit-release-table", "one row per release note, newest first"),
    ("--emit-release-body", "the release record derived from the tag, the release note and the packed assets"),
    ("--emit-hook-knobs", "one knob table per hook page, the member's own knob slice"),
    ("--emit-docs-since", "the governed pages' since: key held against the untagged release note"),
    ("--emit-docs-mirror", "the on-site mirror of the kit documents, with source links rewritten to the repository's blob grammar"),
    ("--emit-trajectory", "the governed-trajectory table, a pure function of committed history"),
    ("--emit-roadmap", "the public roadmap projected off the queue's roadmap tags"),
    ("--emit-roadmap-lag", "the entries outside the first horizon under which a split slice landed"),
    ("--emit-graph", "the coupling-graph projection over the registry, grouped into the declared layers"),
    ("--emit-queue-index", "the compact queue surface for task selection"),
    ("--emit-entry-history", "the commits at which one queue entry's counted extent fell"),
    ("--emit-queue-history", "one queue entry's section transitions, oldest first"),
    ("--emit-queue-shipped", "whether one queue entry has shipped, and the first release tag containing it"),
    ("--emit-queue-counts", "the size of each queue set, one key and count per line"),
    ("--emit-queue-edges", "the inbound citations of each queue entry, read from the queue and its history"),
    ("--emit-queue-migrate", "rewrites the retired queue bullet grammar into the heading grammar"),
    ("--emit-md-index", "the markdown structural index: headings with line numbers and first sentences"),
    ("--emit-md-section", "one markdown section by heading"),
    ("--emit-term-overlap", "the words a tree shares with its tools, each row for a reader to judge"),
    ("--emit-term-retired", "where the tracked tree still spells an own lexicon's retired name"),
    ("--emit-pipefail-fix", "rewrites every fixable pipefail hit in place, the gate's remedy"),
    ("--emit-stale-literals", "the test lines that may assert a string the branch removed"),
    ("--emit-md-unwrap", "joins every soft line break the gate finds onto its predecessor"),
    ("--emit-md-wrap", "re-fills each paragraph stretch the line-width gate finds at its file's width"),
    ("--emit-lower-ceiling", "lowers each ceiling row above its file's count, and raises none"),
    ("--emit-pub-index", "the public-surface index of a source tree, per language"),
    ("--emit-port-blockers", "the derived roster of the port's remaining work"),
    ("--emit-reads-census", "one line per registry member declaring an undecidable walk root"),
    ("--emit-drift-report", "the drift collator: one row per drift measurement, advisory"),
    ("--emit-scan-prompts", "the permission-prompt fall-throughs ranked and grouped by allowlist reachability"),
    ("--emit-guard-primer", "the guard's most-hit refusals as a brief primer"),
    ("--emit-capture-drain", "renames a capture log aside before close reads it"),
    ("--emit-compare-settings-allow", "the redundant, broad and dead entries of a settings allowlist, and what to review in the user-level settings"),
    ("--emit-always-loaded", "the standing per-session surface against the committed baseline"),
    ("--emit-context-load", "the instruction load per role: the main session, each agent type, each skill"),
    ("--emit-file-survey", "appends one survey block to the survey record"),
    ("--emit-file-gap", "appends one dated gap bullet to the gap inbox"),
    ("--emit-handover-note", "records one note no other store holds, for the session after this one"),
    ("--emit-journal", "appends one line to the caller's resume journal, or a captured direction to the lead's"),
    ("--emit-file-consult", "appends one dated item to the consult inbox"),
    ("--emit-consult-count", "how many items the consult inbox owes and the oldest one's date"),
    ("--emit-peer-file", "files one item into a peer channel"),
    ("--emit-peer-list", "lists a peer channel's filed items"),
    ("--emit-peer-reply", "replies to one item in a peer channel"),
    ("--emit-peer-ready", "writes a peer channel's ready notice"),
    ("--emit-kfric", "appends one knowledge-friction line"),
    ("--emit-file-install", "appends one install-observation line"),
    ("--emit-install-evidence", "the aggregate-only tables over the install-observation record"),
    ("--emit-overhead-meter", "classifies a session transcript into governance and task bytes"),
    ("--emit-stage-economics", "lifecycle spend by stage, model and iteration; `--sessions` prices the top-level sessions with no stamp"),
    ("--emit-manual-ops", "the operations an iteration's sessions, or a named session, repeated by hand, ranked"),
    ("--emit-compaction-census", "the compactions per transcript, logged and summarized; `--split` prints the log's medians by date"),
    ("--emit-failure-census", "per tool call, refusals, errors and corrections by context and compaction phase, or after each compaction and clear"),
    ("--emit-typed-turns", "where each turn a person typed stands in a transcript, and what was not counted; no text"),
    ("--emit-reader-run", "per docs reader, its calls outside the corpus and the words it read"),
    ("--emit-context-census", "per dispatched agent, its peak context, per-class tokens and wall time"),
    ("--emit-queue-flow", "the per-iteration inflow and drain of the design-pending pool"),
    ("--emit-iteration-cost", "the per-iteration fixed and per-unit spend, and its break-even unit count"),
    ("--emit-kpi-review", "each measure bound to a target, and whether it owes a decision; `--record` writes the iteration's line"),
    ("--emit-kpi-decide", "records the decision a measure's review ends in"),
    ("--emit-statistics", "the per-iteration figures charted into one self-contained HTML document"),
    ("--emit-cite-survey", "one survey record block as an inline-ready snippet"),
    ("--emit-audit-due", "which machine-due audit roster classes are due at a given instant"),
    ("--emit-stage-rules", "the pointers to every craft rule routed to a given stage"),
    ("--emit-stage-contract", "a stage's contract as one document for a reader that loads no skill"),
    ("--emit-session-id", "the canonical stamp id of the running session"),
    ("--emit-enum-sets", "the queue tag vocabulary and the derived roster families, one member per line"),
    ("--emit-knob-roster", "every knob with its type and default"),
    ("--emit-knob-values", "a knob's resolved value in this tree"),
    ("--emit-fixture-suites", "the fixture suites the registry's kits own"),
    ("--emit-gate-argv", "the invocation the battery starts a gate declaration with"),
    ("--emit-kit-roots", "the kit roots the pruned walk resolves"),
    ("--emit-memory-dirs", "the harness memory directories the memory-off scan reads"),
    ("--emit-baseline-claims", "each baseline row as a measured oracle line"),
    ("--emit-test-scope-plan", "a Rust workspace's tests ordered for a branch, the changed packages first"),
    ("--emit-test-shard-plan", "a test list split into shards by a hash of each unit's key"),
    ("--emit-test-stack-plan", "a stack of heads checked as one linear chain from a named base"),
    ("--emit-update-notice", "one line when the upstream's newest release is above the locked one"),
    ("--emit-parse-gates-log", "a verbose battery log to one scenario per registered gate"),
    ("--emit-parse-smoke-log", "a smoke driver's log to one scenario per arm"),
    ("--emit-parse-libtest-json", "libtest's JSON event stream to one scenario per test"),
    ("--emit-parse-status-records", "a log of key=value status records to one scenario per record"),
    ("--emit-parse-junit", "a JUnit XML report to one scenario per testcase"),
    ("--emit-env-probe", "the marker-bounded machine profile in the local profile file"),
    ("--emit-usage-trend", "footprint evolution from the usage-history log, per account"),
    ("--emit-agent-tiers", "generates every agent-definition key the tier and context bindings determine"),
    ("--emit-feature-roster", "this roster: every shipped gate, hook member, arm and skill with its state"),
    ("--run", "the battery runner over the registry"),
    ("--audit-file", "files one findings record's findings through the consumer's command or the gap inbox"),
    ("--run-annotations", "one CI run's check-run annotations across its jobs"),
    ("--verdict-lookup", "reads the verdict a judged registry run is stored under"),
    ("--verdict-key", "the key a judged registry run is stored under"),
    ("--hook", "runs one harness hook member"),
    ("--statusline", "the harness status line: writes the usage snapshot and renders one line"),
    ("--usage-poll", "one usage poll cycle, an atomic snapshot rewrite"),
    ("--price-coverage", "which running model ids the price table cannot price"),
    ("--price-refresh", "appends the dated price rows a fetched pricing page changes"),
    ("--cache-ttl", "each agent type's spend re-priced at both prompt-cache TTLs"),
    ("--task-economics", "spend keyed by the consumer's task keys, and each work item against its cost and failed-round limits"),
    ("--selection-probe", "asks each bound agent every bound prompt from a fresh directory"),
    ("--usage-verdict", "the usage budget verdict over the snapshot: OK, PAUSE or STALE"),
    ("--model-verdict", "the model a session runs on, judged against the tier binding"),
    ("--clear-verdict", "whether clearing this session now is safe, and the state it would lose"),
    ("--foreign-run", "one read-only audit or mechanical sweep on a foreign adapter"),
    ("--foreign-resume", "resumes a foreign adapter's session"),
    ("--scratch-run", "prints a scratch script, then runs it"),
    ("--rewrite", "replaces fixed text in files and prints every span it changed"),
    ("--upgrade-smoke", "the two-phase upgrade proof from a release tag to the head"),
    ("--run-config-variant", "the battery under a variant of the config seam, and the gates it moves"),
    ("--unregistered-report", "each gate declared unregistered run once, its result beside the stated reason"),
    ("--lesson-sink", "routes one lesson to the consumer's outbound sink"),
    ("--queue", "one queue move or stamp, written only when its postcondition holds"),
    ("--install-lifecycle", "the resident lifecycle install: registration block, merge attributes and merge driver"),
    ("--install-doctrine", "writes the doctrine reference block into the agent file"),
    ("--install-delegation", "writes delegation-kit's clause blocks into the files its knob names"),
    ("--install-drift", "writes the knowledge-friction capture bullet into the files its knob names"),
    ("--install-gate-sdk", "writes the practices pointer into the files its knob names"),
    ("--install-hooks", "places the git hooks in this clone"),
    ("--git-hook", "the commit-time run of the triggered registry subset"),
    ("--measure-commit", "the commit-time hook run, measured"),
    ("--enter-stage", "stamps a stage transition and opens its journal"),
    ("--wait-probe", "the wait-primitive instrument"),
    ("--run-validate", "the validate spine: guards, each suite run and diffed, one manifest fold"),
    ("--diff-baseline", "diffs captured suite logs against the runtime baseline"),
    ("--verify-gate-run", "judges one run statement against this tree and its commit"),
    ("--merge-test-shards", "judges a shard plan's results: every planned unit ran exactly once"),
    ("--test-function-plan", "the test functions a branch changed and the runner filter selecting them"),
    ("--test-function-verdict", "each planned test function with no result line is unrun"),
    ("--merge-test-stack", "the first failing head of a stack and the green prefix that may land"),
    ("--import-gate-run", "records a run statement produced elsewhere, verified without re-running"),
    ("--run-gate-tests", "the golden-fixture runner for a kit's gates"),
    ("--run-guard-tests", "the guard decision-table runner"),
    ("--guard-verdict", "the decision the shell guard returns for one typed command"),
    ("--run-index-tests", "the expected-output runner for the index-first tools and the always-loaded meter"),
    ("--agents-md-smoke", "the AGENTS.md agent-file adapter smoke"),
    ("--run-demo", "the adoption walkthrough"),
    ("--run-consumer-smoke", "the scratch-consumer install, accounting and violation smoke"),
    ("--installer-smoke", "the installer's consumer smoke"),
    ("--projection-witness", "the differential witness of each projection's declared trigger"),
    ("--pack-installer", "assembles and packs the installer package out of tree"),
    ("--run-front-end-parity", "the front-end parity oracle"),
    ("--with-foreign-shells", "runs a command with pwsh, dash and sh on PATH"),
    ("agent-budget-guard", "blocks an agent dispatch on a PAUSE usage verdict"),
    ("agent-context", "assembles the agent brief at a dispatched agent's start"),
    ("agent-dispatch-guard", "holds an agent dispatch to the declared shape, isolation and tier"),
    ("subagent-stop-liveness", "refuses a dispatched agent's turn end while its own producer still runs"),
    ("handback-guard", "refuses a dispatched agent's handback while work it launched is live"),
    ("context-size-advisory", "advises a dispatched agent past the hand-off context size"),
    ("escalation-guard", "nudges a headerless escalation to the lead toward the decision shape"),
    ("session-context", "assembles the session brief at session start"),
    ("shell-guard", "rules each shell command against the consumer's rule and the generic rule table"),
    ("tool-guard", "runs the consumer's tool rule on each tool call"),
    ("untrusted-read-guard", "holds the read, search and glob tools off untrusted downloads"),
    ("write-confinement-guard", "holds the file-writing tools inside the declared confinement root"),
    ("wakeup-guard", "denies a scheduled wakeup or cron creation"),
    ("workflow-state-guard", "refuses a hand edit of the stage state file"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub class: &'static str,
    pub name: String,
    pub kit: String,
    pub state: &'static str,
    pub purpose: String,
}

fn purpose_of(key: &str) -> String {
    PURPOSE.iter().find(|(k, _)| *k == key).map(|(_, p)| p.to_string()).unwrap_or_default()
}

// spec: gate-sdk/SPEC.md §The feature roster — an arm shows as the user spells it
fn arm_spelling(key: &str) -> String {
    match key.strip_prefix("--emit-") {
        Some(rest) => format!("--emit {}", rest),
        None => key.to_string(),
    }
}

// spec: gate-sdk/SPEC.md §The feature roster — a descriptor's purpose is its `# spec:` statement
// after the em-dash; none where no descriptor resolves
fn descriptor_purpose(text: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix("# spec:"))
        .map(|s| s.split_once(" — ").map_or(s, |(_, p)| p).trim().to_string())
        .unwrap_or_default()
}

pub struct Tree<'a> {
    pub root: &'a Path,
    pub list_text: String,
    pub decl_dirs: Vec<String>,
    pub kit_roots: Vec<String>,
    pub resolve: &'a dyn Fn(&str) -> Result<String, String>,
    pub wired: Vec<String>,
    pub recorded_hooks: Vec<String>,
    pub shims: Vec<String>,
}

fn omitted_names(list_text: &str) -> Vec<String> {
    crate::registry::omissions(list_text).iter().map(|(_, n, _)| n.to_string()).collect()
}

// spec: gate-sdk/SPEC.md §The feature roster — the gate rows' names, sorted, with no state read
fn gate_names(list_text: &str, decl_dirs: &[String], kit_roots: &[String]) -> Vec<String> {
    let mut names: Vec<String> = crate::gates::REGISTRY
        .iter()
        .filter(|g| g.4 != "-" || crate::registry::resolve_at(g.0, decl_dirs).is_some())
        .map(|g| g.0.to_string())
        .collect();
    for k in kit_roots {
        for (n, _) in crate::walk::list_dir(&crate::walk::child(Path::new(k), "checks")).unwrap_or_default() {
            if let Some(n) = n.strip_suffix(".gate") {
                names.push(n.to_string());
            }
        }
    }
    names.extend(crate::registry::members(list_text));
    names.extend(omitted_names(list_text));
    names.sort_unstable();
    names.dedup();
    names
}

// spec: gate-sdk/SPEC.md §The feature roster — the gate states: omitted, unresolved, not-configured
// read as doctor reads it, armed, and unarmed for a shipped gate the registry does not name; a
// compiled gate no kit owns has a row only where the tree registers, omits or describes it
fn gate_rows(t: &Tree) -> Vec<Row> {
    let members = crate::registry::members(&t.list_text);
    let omitted = omitted_names(&t.list_text);
    gate_names(&t.list_text, &t.decl_dirs, &t.kit_roots)
        .into_iter()
        .map(|name| {
            let at = crate::registry::resolve_at(&name, &t.decl_dirs);
            let text = at.as_ref().and_then(|(_, p)| std::fs::read_to_string(p).ok());
            let kit = match crate::gates::REGISTRY.iter().find(|g| g.0 == name) {
                Some(g) => g.4.to_string(),
                None => crate::runner::member_kit(&name, &t.decl_dirs, &t.kit_roots).unwrap_or_else(|| "-".to_string()),
            };
            let state = if omitted.contains(&name) && !members.contains(&name) {
                "omitted"
            } else if !members.contains(&name) {
                "unarmed"
            } else if text.is_none() {
                "unresolved"
            } else if crate::installer::doctor::disarmed(t.root, text.as_deref().unwrap_or(""), &t.resolve).is_some() {
                "not-configured"
            } else {
                "armed"
            };
            Row { class: "gate", purpose: text.as_deref().map(descriptor_purpose).unwrap_or_default(), name, kit, state }
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §The feature roster — the members a settings file registers, read through
// the registration grammar's one parser, in the command form and the exec form alike
fn wired_members(settings: &str) -> Vec<String> {
    use crate::hook::{binding, Registration};
    let Ok(doc) = serde_json::from_str::<Value>(settings) else { return Vec::new() };
    let mut out = Vec::new();
    for groups in doc.get(binding::WIRING_HOOKS).and_then(Value::as_object).into_iter().flat_map(|o| o.values()) {
        for group in groups.as_array().into_iter().flatten() {
            for hook in group.get(binding::WIRING_HOOKS).and_then(Value::as_array).into_iter().flatten() {
                if let Registration::Member { name, .. } = crate::hook::registration(&crate::hook::command_tokens(hook)) {
                    out.push(name.to_string());
                }
            }
        }
    }
    out
}

fn hook_rows(t: &Tree) -> Vec<Row> {
    crate::hook::HOOKS
        .iter()
        .map(|h| Row {
            class: "hook",
            name: h.0.to_string(),
            kit: h.3.to_string(),
            state: if t.wired.iter().chain(&t.recorded_hooks).any(|r| r == h.0) { "armed" } else { "unarmed" },
            purpose: purpose_of(h.0),
        })
        .collect()
}

fn arm_rows() -> Vec<Row> {
    super::ARMS
        .iter()
        .map(|a| Row { class: "arm", name: arm_spelling(a.0), kit: "-".to_string(), state: "ambient", purpose: purpose_of(a.0) })
        .collect()
}

// spec: gate-sdk/SPEC.md §The feature roster — a template's purpose is its first sentence, after a
// leading consumer-binding paragraph, with emphasis and link targets dropped
fn first_sentence(text: &str) -> String {
    let mut paras = text.split("\n\n").map(str::trim).filter(|p| !p.is_empty() && !p.starts_with('#'));
    let mut p = paras.next().unwrap_or("");
    if p.starts_with("CONSUMER BINDING") {
        p = paras.next().unwrap_or("");
    }
    let flat: String = p.split_whitespace().collect::<Vec<_>>().join(" ").replace("**", "");
    let mut out = String::new();
    let mut chars = flat.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ']' if chars.peek() == Some(&'(') => {
                for d in chars.by_ref() {
                    if d == ')' {
                        break;
                    }
                }
            }
            '[' => {}
            _ => out.push(c),
        }
    }
    let b = out.as_bytes();
    let end = (0..b.len()).find(|&i| b[i] == b'.' && b.get(i + 1) == Some(&b' ') && b.get(i + 2).is_some_and(u8::is_ascii_uppercase));
    match end {
        Some(i) => out[..=i].to_string(),
        None => out,
    }
}

fn has_slot(text: &str) -> bool {
    !crate::gates::skill_binding::slots_of(text).is_empty()
}

// spec: gate-sdk/SPEC.md §The feature roster — the skill mark is the last non-blank line alone
fn skill_marked(text: &str) -> bool {
    text.lines().rev().find(|l| !l.trim().is_empty()).is_some_and(|l| l.trim() == "<!-- skill -->")
}

fn shimmed(shims: &[String], template: &str) -> bool {
    shims.iter().any(|s| same_template(s, template))
}

fn skill_name(template: &str) -> String {
    template.rsplit(['/', '\\']).next().unwrap_or(template).trim_end_matches(".md").to_string()
}

// spec: gate-sdk/SPEC.md §The feature roster — the skill rows' templates with their kits: each
// slotted or skill-marked template under a kit root's `templates/`, and each kit template a shim names
fn skill_templates(kit_roots: &[String], shims: &[String]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for k in kit_roots {
        let dir = crate::walk::child(Path::new(k), "templates");
        let Ok(files) = crate::walk::find_link_entries_with_prune(&dir, &|_| false) else { continue };
        for f in files {
            let p = f.display().to_string();
            if !p.ends_with(".md") {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap_or_default();
            if has_slot(&text) || skill_marked(&text) || shimmed(shims, &p) {
                found.push((p, crate::provenance::kit_name(k)));
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

// spec: gate-sdk/SPEC.md §The feature roster — a skill row is armed when a shim names its path
fn skill_rows(t: &Tree) -> Vec<Row> {
    skill_templates(&t.kit_roots, &t.shims)
        .into_iter()
        .map(|(path, kit)| {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let state = if shimmed(&t.shims, &path) { "armed" } else { "unarmed" };
            Row { class: "skill", name: skill_name(&path), kit, state, purpose: first_sentence(&text) }
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §The feature roster — a shim's target and a template are one file when
// their separator-normalized spellings are: the target keeps its root's own separators, the kit
// roots' listing folds them to `/`
fn same_template(shim: &str, template: &str) -> bool {
    crate::walk::normalize_abs(shim) == crate::walk::normalize_abs(template)
}

// spec: gate-sdk/SPEC.md §The feature roster — the template path each shim's header names, onto
// the tree's root
fn shim_targets(root: &Path, dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (n, _) in crate::walk::list_dir(dir).unwrap_or_default() {
        let Ok(text) = std::fs::read_to_string(dir.join(n)) else { continue };
        if let Some(path) = crate::gates::skill_binding::template_of(&text) {
            out.push(crate::walk::onto(root, path).display().to_string());
        }
    }
    out
}

pub fn rows(t: &Tree) -> Vec<Row> {
    let mut all = gate_rows(t);
    all.extend(hook_rows(t));
    all.extend(arm_rows());
    all.extend(skill_rows(t));
    sort(&mut all);
    all
}

fn sort(rows: &mut [Row]) {
    rows.sort_by(|a, b| {
        let ci = |c: &str| CLASSES.iter().position(|x| *x == c).unwrap_or(CLASSES.len());
        (ci(a.class), &a.name).cmp(&(ci(b.class), &b.name))
    });
}

// spec: gate-sdk/SPEC.md §The feature roster — the `--sarif` overlay on armed gate rows: a
// `notApplicable` result and a `fail` at status 0 assert nothing, status 1 or none failed, any
// other status could not run. It returns whether a fail result lacked the status.
fn overlay(rows: &mut [Row], log: &Value) -> bool {
    let mut predates = false;
    let results = log.pointer("/runs/0/results").and_then(Value::as_array).cloned().unwrap_or_default();
    for r in &results {
        let Some(rule) = r.get("ruleId").and_then(Value::as_str) else { continue };
        let Some(row) = rows.iter_mut().find(|x| x.class == "gate" && x.name == rule && x.state == "armed") else {
            continue;
        };
        match r.get("kind").and_then(Value::as_str) {
            Some("notApplicable") => row.state = "asserted-nothing",
            Some("fail") => {
                let status = r.pointer("/properties/exitStatus").and_then(Value::as_i64);
                predates |= status.is_none();
                row.state = match status {
                    None | Some(1) => "failed",
                    Some(0) => "asserted-nothing",
                    Some(_) => "could-not-run",
                };
            }
            _ => {}
        }
    }
    predates
}

// spec: gate-sdk/SPEC.md §The feature roster — the padded rows, each with an indent, the person form's body
pub fn table(rows: &[Row], indent: &str) -> String {
    let w = |f: &dyn Fn(&Row) -> usize| rows.iter().map(f).max().unwrap_or(0);
    let (wc, wn, wk, ws) = (w(&|r| r.class.len()), w(&|r| r.name.len()), w(&|r| r.kit.len()), w(&|r| r.state.len()));
    let mut out = String::new();
    for r in rows {
        let line = format!("{:<wc$}  {:<wn$}  {:<wk$}  {:<ws$}  {}", r.class, r.name, r.kit, r.state, r.purpose);
        out.push_str(indent);
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

fn person(rows: &[Row]) -> String {
    table(rows, "") + "knobs: --emit knob-roster; KPIs: --emit drift-report\n"
}

// spec: gate-sdk/SPEC.md §The feature roster — the two keys a `gate` member alone carries
#[derive(Debug, Clone, Default)]
pub struct GateKeys {
    pub reading: Option<String>,
    pub settings: Vec<Value>,
}

// spec: gate-sdk/SPEC.md §The feature roster — `reading`: the message of the gate's `pass` or
// `notApplicable` result, `None` without a log, without a result for it, or with a `fail`
fn reading(log: Option<&Value>, gate: &str) -> Option<String> {
    let results = log?.pointer("/runs/0/results")?.as_array()?;
    let kind = |r: &Value| r.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
    let mine: Vec<&Value> = results.iter().filter(|r| r.get("ruleId").and_then(Value::as_str) == Some(gate)).collect();
    if mine.iter().any(|r| kind(r) == "fail") {
        return None;
    }
    let green = mine.into_iter().find(|r| matches!(kind(r).as_str(), "pass" | "notApplicable"))?;
    green.pointer("/message/text").and_then(Value::as_str).map(str::to_string)
}

fn knob_json(v: crate::knobs::Value) -> Value {
    match v {
        crate::knobs::Value::Scalar(s) => json!(s),
        crate::knobs::Value::Indexed(e) => json!(e),
        crate::knobs::Value::Keyed(m) => Value::Object(m.into_iter().map(|(k, v)| (k, json!(v))).collect()),
    }
}

fn setting(name: &str, default: crate::knobs::Value, value: crate::knobs::Value) -> Value {
    json!({
        "default": knob_json(default),
        "exemption": crate::knobs::is_exemption_class(name),
        "name": name,
        "value": knob_json(value),
    })
}

// spec: gate-sdk/SPEC.md §The feature roster — `settings`: each declared knob `moved` answers, by name
fn settings(gate: &str, moved: &mut dyn FnMut(&str) -> Option<Value>) -> Vec<Value> {
    let mut names: Vec<&str> = crate::gates::declared(gate).unwrap_or_default().to_vec();
    names.sort_unstable();
    names.dedup();
    names.into_iter().filter_map(moved).collect()
}

// spec: gate-sdk/SPEC.md §The feature roster — every gate row's two keys over the tree at `root`, one
// resolution per knob however many gates declare it
fn gate_keys(rows: &[Row], root: &Path, log: Option<&Value>) -> HashMap<String, GateKeys> {
    let gates = crate::walk::onto(root, &crate::knobs::gates_dir()).display().to_string();
    let mut memo: HashMap<String, Option<Value>> = HashMap::new();
    let mut moved = |n: &str| -> Option<Value> {
        memo.entry(n.to_string())
            .or_insert_with(|| crate::knobs::moved_in(root, &gates, n).map(|(d, v)| setting(n, d, v)))
            .clone()
    };
    rows.iter()
        .filter(|r| r.class == "gate")
        .map(|r| (r.name.clone(), GateKeys { reading: reading(log, &r.name), settings: settings(&r.name, &mut moved) }))
        .collect()
}

pub fn document(rows: &[Row], keys: &dyn Fn(&Row) -> GateKeys) -> String {
    let features: Vec<Value> = rows
        .iter()
        .map(|r| {
            let mut m = json!({"class": r.class, "kit": r.kit, "name": r.name, "purpose": r.purpose, "state": r.state});
            if r.class == "gate" {
                let k = keys(r);
                m["reading"] = json!(k.reading);
                m["settings"] = Value::Array(k.settings);
            }
            m
        })
        .collect();
    let mut s = json!({"contract": CONTRACT, "features": features}).to_string();
    s.push('\n');
    s
}

// spec: gate-sdk/SPEC.md §The feature roster — the rows of a prior binary's `--json` document, by
// class and name; `None` for anything that is not one
pub fn parse_document(text: &str) -> Option<Vec<(String, String)>> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    v.get("contract")?.as_str()?;
    let feats = v.get("features")?.as_array()?;
    feats
        .iter()
        .map(|f| Some((f.get("class")?.as_str()?.to_string(), f.get("name")?.as_str()?.to_string())))
        .collect()
}

struct Args {
    json: bool,
    sarif: Option<String>,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let mut a = Args { json: false, sarif: None };
    let mut it = args.iter();
    while let Some(x) = it.next() {
        match x.as_str() {
            "--json" if !a.json => a.json = true,
            "--sarif" if a.sarif.is_none() => match it.next() {
                Some(v) if !v.is_empty() => a.sarif = Some(v.clone()),
                _ => return Err(Fault::usage(format!("--sarif takes a <log>\n{}", USAGE))),
            },
            _ => return Err(Fault::usage(format!("unknown or repeated argument '{}'\n{}", x, USAGE))),
        }
    }
    Ok(a)
}

fn read_settings(root: &Path, resolve: &dyn Fn(&str) -> Result<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for k in ["CONTEXT_KIT_SETTINGS_FILE", "GUARD_KIT_SETTINGS", "GUARD_KIT_SETTINGS_LOCAL"] {
        if let Ok(p) = resolve(k) {
            if !p.is_empty() {
                out.extend(wired_members(&std::fs::read_to_string(crate::walk::onto(root, &p)).unwrap_or_default()));
            }
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §The feature roster — the rows of the tree at `root`, every knob read as
// doctor reads it, so `init`'s view calls it in process on the tree it just wrote
pub fn rows_at(root: &Path) -> Result<Vec<Row>, Fault> {
    Ok(rows_of(root, &registry_at(root)?))
}

fn rows_of(root: &Path, r: &Registry) -> Vec<Row> {
    let env = |k: &str| -> Option<OsString> { std::env::var_os(k) };
    let resolve = |k: &str| crate::knobs::wire_in(root, &r.gates, k);
    let skills = resolve("LIFECYCLE_KIT_SKILLS_DIR").unwrap_or_default();
    let t = Tree {
        root,
        list_text: r.list_text.clone(),
        decl_dirs: r.decl_dirs.clone(),
        kit_roots: r.kit_roots.clone(),
        resolve: &resolve,
        wired: read_settings(root, &resolve),
        recorded_hooks: crate::installer::user::recorded_hooks(&env),
        shims: shims_at(root, &skills),
    };
    rows(&t)
}

// spec: gate-sdk/SPEC.md §The feature roster — the stderr lines beside the rows: each malformed
// registry line, then the directories searched, once, where any row is `unresolved`
fn notes(r: &Registry, rows: &[Row]) -> Vec<String> {
    let list = crate::registry::list_path(&r.gates);
    let mut out: Vec<String> =
        crate::registry::malformed(&list, &r.list_text, &r.decl_dirs).into_iter().map(|(_, why)| why).collect();
    if rows.iter().any(|x| x.state == "unresolved") {
        out.push(format!("an unresolved gate has no declaration in any of: {}", r.decl_dirs.join(" ")));
    }
    out
}

struct Registry {
    gates: String,
    list_text: String,
    decl_dirs: Vec<String>,
    kit_roots: Vec<String>,
}

fn registry_at(root: &Path) -> Result<Registry, Fault> {
    let gates = crate::walk::onto(root, &crate::knobs::gates_dir()).display().to_string();
    let list_text = exit::read_configured(crate::registry::list_path(&gates), "registry")?;
    let kit_roots = crate::walk::kit_roots_abs_at(&root.display().to_string(), &gates).map_err(Fault::refused)?;
    let decl_dirs = crate::registry::resolve_dirs(&gates, &kit_roots);
    Ok(Registry { gates, list_text, decl_dirs, kit_roots })
}

fn shims_at(root: &Path, skills: &str) -> Vec<String> {
    if skills.is_empty() {
        return Vec::new();
    }
    shim_targets(root, &crate::walk::onto(root, skills))
}

// spec: gate-sdk/SPEC.md §The feature roster — every row's class and name at `root`, with no state,
// for a reader that resolves a name: the arming probe, the settings and the recorded hooks go unread
pub fn names_at(root: &Path) -> Result<Vec<(&'static str, String)>, Fault> {
    let r = registry_at(root)?;
    let skills = crate::knobs::wire_in(root, &r.gates, "LIFECYCLE_KIT_SKILLS_DIR").map_err(Fault::refused)?;
    Ok(names(&r.list_text, &r.decl_dirs, &r.kit_roots, &shims_at(root, &skills)))
}

fn names(list_text: &str, decl_dirs: &[String], kit_roots: &[String], shims: &[String]) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> =
        gate_names(list_text, decl_dirs, kit_roots).into_iter().map(|n| ("gate", n)).collect();
    out.extend(crate::hook::HOOKS.iter().map(|h| ("hook", h.0.to_string())));
    out.extend(super::ARMS.iter().map(|a| ("arm", arm_spelling(a.0))));
    out.extend(skill_templates(kit_roots, shims).iter().map(|(p, _)| ("skill", skill_name(p))));
    out
}

fn live_root() -> Result<String, Fault> {
    Ok(match crate::walk::toplevel_opt().map_err(Fault::tool)? {
        Some(t) => t,
        None => crate::walk::cwd().map_err(Fault::tool)?,
    })
}

fn plan(args: &[String]) -> Result<String, Fault> {
    let a = parse(args)?;
    let log = match &a.sarif {
        Some(p) => {
            let bytes = super::read_log(p)?;
            Some(serde_json::from_slice::<Value>(&bytes).map_err(|e| Fault::refused(format!("{} is not a SARIF log: {}", p, e)))?)
        }
        None => None,
    };
    let root = live_root()?;
    let root = Path::new(&root);
    let registry = registry_at(root)?;
    let mut rows = rows_of(root, &registry);
    for n in notes(&registry, &rows) {
        eprintln!("feature-roster: {}", n);
    }
    if let Some(log) = &log {
        if overlay(&mut rows, log) {
            eprintln!("note: {} predates properties.exitStatus, so every red member reads failed", a.sarif.as_deref().unwrap_or(""));
        }
    }
    if !a.json {
        return Ok(person(&rows));
    }
    let keys = gate_keys(&rows, root, log.as_ref());
    Ok(document(&rows, &|r| keys.get(&r.name).cloned().unwrap_or_default()))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let json = args.iter().any(|a| a == "--json");
    plan(args).map_err(|e| {
        if json {
            let doc = exit::error_document(CONTRACT, e.kind);
            e.with_stdout(doc.trim_end().to_string())
        } else {
            e
        }
    })
}

#[cfg(test)]
mod tests {
    use super::super::test_shard_plan::rules::contract_file;
    use super::*;

    const C: &str = "feature-roster";

    // spec: gate-sdk/SPEC.md §The feature roster — every arm and hook has one purpose line, every
    // key names a row, and no purpose is empty, multi-line or past 120 characters
    #[test]
    fn the_purpose_table_covers_both_tables_exactly() {
        let names: Vec<&str> = super::super::ARMS.iter().map(|a| a.0).chain(crate::hook::HOOKS.iter().map(|h| h.0)).collect();
        for n in &names {
            assert_eq!(PURPOSE.iter().filter(|(k, _)| k == n).count(), 1, "{} needs exactly one PURPOSE row", n);
        }
        for (k, p) in PURPOSE {
            assert!(names.contains(k), "PURPOSE row {} names no arm or hook", k);
            assert!(!p.trim().is_empty() && !p.contains('\n') && p.chars().count() <= 120, "{}: {:?}", k, p);
        }
    }

    fn row(class: &'static str, name: &str, kit: &str, state: &'static str, purpose: &str) -> Row {
        Row { class, name: name.into(), kit: kit.into(), state, purpose: purpose.into() }
    }

    fn fixed() -> Vec<Row> {
        vec![
            row("gate", "check-a", "gate-sdk", "armed", "every a holds"),
            row("gate", "check-b", "-", "not-configured", "every b holds"),
            row("gate", "check-c", "canon-kit", "omitted", ""),
            row("hook", "shell-guard", "guard-kit", "unarmed", "rules each shell command"),
            row("arm", "--emit footprint", "-", "ambient", "per-kit footprint"),
            row("skill", "build", "lifecycle-kit", "armed", "The build stage."),
        ]
    }

    fn fixed_keys(r: &Row) -> GateKeys {
        if r.name != "check-a" {
            return GateKeys::default();
        }
        let s = |v: &str| crate::knobs::Value::Scalar(v.to_string());
        GateKeys { reading: Some("A: clean (3 files)".to_string()), settings: vec![setting("GATE_SDK_MEMBER_TIMEOUT", s("600"), s("900"))] }
    }

    // spec: gate-sdk/SPEC.md §The feature roster — roster.json is the document over a fixed row set,
    // and a refusal is error.json
    #[test]
    fn each_golden_is_the_arms_bytes() {
        let got = document(&fixed(), &fixed_keys);
        assert_eq!(got, contract_file(C, "roster.json"), "docs/contracts/feature-roster/v1/roster.json is stale; the arm now writes:\n{}", got);
        assert_eq!(parse_document(&got).unwrap().len(), 6);
        let e = parse(&["--sarif".to_string()]).err().unwrap();
        assert_eq!(e.status(), 2);
        assert_eq!(exit::error_document(CONTRACT, e.kind), contract_file(C, "error.json"));
        assert!(parse_document("{\"features\":[]}").is_none());
        assert!(parse_document("usage: x").is_none());
    }

    // spec: gate-sdk/SPEC.md §The feature roster — the person form pads to the widest cell and ends
    // on the pointer line
    #[test]
    fn the_person_form_pads_and_points() {
        let out = person(&fixed());
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "gate   check-a           gate-sdk       armed           every a holds");
        assert_eq!(lines[2], "gate   check-c           canon-kit      omitted");
        assert_eq!(lines.last().copied(), Some("knobs: --emit knob-roster; KPIs: --emit drift-report"));
    }

    // spec: gate-sdk/SPEC.md §The feature roster — the overlay touches armed gate rows alone
    #[test]
    fn the_sarif_overlay_reads_kind_and_status() {
        let mut rows = vec![
            row("gate", "na", "-", "armed", ""),
            row("gate", "red", "-", "armed", ""),
            row("gate", "refused", "-", "armed", ""),
            row("gate", "old", "-", "armed", ""),
            row("gate", "required", "-", "armed", ""),
            row("gate", "off", "-", "not-configured", ""),
            row("gate", "pass", "-", "armed", ""),
        ];
        let log = json!({"runs": [{"results": [
            {"ruleId": "na", "kind": "notApplicable"},
            {"ruleId": "red", "kind": "fail", "properties": {"exitStatus": 1}},
            {"ruleId": "refused", "kind": "fail", "properties": {"exitStatus": 3}},
            {"ruleId": "old", "kind": "fail"},
            {"ruleId": "required", "kind": "fail", "properties": {"exitStatus": 0}},
            {"ruleId": "off", "kind": "notApplicable"},
            {"ruleId": "pass", "kind": "pass"},
        ]}]});
        assert!(overlay(&mut rows, &log));
        let states: Vec<&str> = rows.iter().map(|r| r.state).collect();
        assert_eq!(states, ["asserted-nothing", "failed", "could-not-run", "failed", "asserted-nothing", "not-configured", "armed"]);
        let mut again = vec![row("gate", "red", "-", "armed", "")];
        assert!(!overlay(&mut again, &json!({"runs": [{"results": [{"ruleId": "red", "kind": "fail", "properties": {"exitStatus": 2}}]}]})));
        assert_eq!(again[0].state, "could-not-run");
    }

    // spec: gate-sdk/SPEC.md §The feature roster — `reading` is a green result's message, and `null`
    // on a fail, with no result for the gate, and with no log
    #[test]
    fn the_reading_is_a_green_results_message_alone() {
        let log = json!({"runs": [{"results": [
            {"ruleId": "pass", "kind": "pass", "message": {"text": "PASS-GATE: clean (2 files)"}},
            {"ruleId": "na", "kind": "notApplicable", "message": {"text": "NA-GATE: no input"}},
            {"ruleId": "red", "kind": "fail", "message": {"text": "red: 1 finding"}, "properties": {"exitStatus": 1}},
        ]}]});
        assert_eq!(reading(Some(&log), "pass").as_deref(), Some("PASS-GATE: clean (2 files)"));
        assert_eq!(reading(Some(&log), "na").as_deref(), Some("NA-GATE: no input"));
        assert_eq!(reading(Some(&log), "red"), None);
        assert_eq!(reading(Some(&log), "absent"), None);
        assert_eq!(reading(None, "pass"), None);
        let doc: Value = serde_json::from_str(&document(&fixed(), &|_| GateKeys::default())).unwrap();
        for f in doc["features"].as_array().unwrap() {
            let gate = f["class"] == "gate";
            assert_eq!(f.get("reading").is_some(), gate, "{}", f);
            assert_eq!(f.get("settings").is_some(), gate, "{}", f);
        }
    }

    // spec: gate-sdk/SPEC.md §The feature roster — `settings` is empty at defaults and lists a moved
    // scalar, indexed and keyed knob, a bound form stripped and the exemption flag set on a class knob
    #[test]
    fn the_settings_list_each_knob_the_tree_moved() {
        let knobs = crate::knobenv::lock();
        let timeout = "GATE_SDK_MEMBER_TIMEOUT";
        let (lexicon, recipes) = ("GATE_SDK_LEXICON_EXEMPT", "GATE_SDK_PAYLOAD_RECIPES");
        for k in [timeout, lexicon, "GATE_SDK_GATES_DIR"] {
            knobs.remove(k);
        }
        let tmp = crate::scratch::temp(format!("feature-roster-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("scripts")).unwrap();
        let gate = "check-member-command";
        let rows = vec![row("gate", gate, "gate-sdk", "armed", ""), row("arm", "--run", "-", "ambient", "")];
        let at_defaults = gate_keys(&rows, &tmp, None);
        assert!(at_defaults[gate].settings.is_empty(), "{:?}", at_defaults[gate]);
        assert!(!at_defaults.contains_key("--run"));
        write(
            &tmp.join("scripts/gate-sdk-config.knobs"),
            &format!(
                "{} = 900\nGATE_SDK_MEMBER_GLOB[] = m/*/a.txt\nGATE_SDK_MEMBER_GLOB[] = n/*/b.txt\n{}[x] = y\n{} = a.md permanent:vendored\n",
                timeout, recipes, lexicon
            ),
        );
        let moved = gate_keys(&rows, &tmp, None);
        assert_eq!(
            Value::Array(moved[gate].settings.clone()),
            json!([
                {"default": [], "exemption": false, "name": "GATE_SDK_MEMBER_GLOB", "value": ["m/*/a.txt", "n/*/b.txt"]},
                {"default": "600", "exemption": false, "name": timeout, "value": "900"},
            ])
        );
        let one = |n: &str| {
            let gates = crate::walk::child(&tmp, "scripts").display().to_string();
            crate::knobs::moved_in(&tmp, &gates, n).map(|(d, v)| setting(n, d, v))
        };
        assert_eq!(one(recipes), Some(json!({"default": {}, "exemption": false, "name": recipes, "value": {"x": "y"}})));
        assert_eq!(one(lexicon), Some(json!({"default": "", "exemption": true, "name": lexicon, "value": "a.md"})));
        assert_eq!(one("GATE_SDK_MEMBER_CMD"), None);
        assert_eq!(one("GATE_SDK_ROOT"), None);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    fn write(p: &Path, text: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    // spec: gate-sdk/SPEC.md §The feature roster — one row per class and per static state in a
    // scratch tree
    #[test]
    fn a_scratch_tree_yields_every_static_state() {
        let _knobs = crate::knobenv::lock();
        let tmp = crate::scratch::temp(format!("feature-roster-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let root: &std::path::Path = &tmp;
        let kit = root.join("demo-kit");
        write(&kit.join("checks/check-on.gate"), "# spec: demo-kit/SPEC.md §on — every on holds\n");
        write(&kit.join("checks/check-off.gate"), "# spec: demo-kit/SPEC.md §off — every off holds\n# armed-by: DEMO_KIT_LIST\n");
        write(&kit.join("checks/check-spare.gate"), "# spec: demo-kit/SPEC.md §spare — spare\n");
        write(&kit.join("templates/stages/go.md"), "CONSUMER BINDING — bind it.\n\nThe go stage. Runs *<gate: the battery>*.\n");
        write(&kit.join("templates/plain.md"), "A plain template. No slot.\n");
        write(&kit.join("templates/named.md"), "The named one, see [x](y.md). Second.\n");
        let gates = root.join("scripts");
        let list = "check-on\ncheck-off\ncheck-ghost\n# omitted: check-gone measured\n".to_string();
        let resolve = |k: &str| if k == "DEMO_KIT_LIST" { Ok(String::new()) } else { Err("unset".to_string()) };
        let t = Tree {
            root,
            list_text: list,
            decl_dirs: vec![gates.display().to_string(), crate::walk::child(&kit, "checks").display().to_string()],
            kit_roots: vec![kit.display().to_string()],
            resolve: &resolve,
            wired: wired_members(
                r#"{"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [
                    {"type": "command", "command": "bin/checkwright-gates --hook shell-guard"},
                    {"type": "command", "command": "bin/other --hook tool-guard"}]}]}}"#,
            ),
            recorded_hooks: vec!["wakeup-guard".to_string()],
            shims: vec![crate::walk::child(&crate::walk::child(&kit, "templates"), "named.md").display().to_string()],
        };
        let all = rows(&t);
        let get = |c: &str, n: &str| all.iter().find(|r| r.class == c && r.name == n).unwrap_or_else(|| panic!("no {} {}", c, n));
        assert_eq!(get("gate", "check-on").state, "armed");
        assert_eq!(get("gate", "check-on").purpose, "every on holds");
        assert_eq!(get("gate", "check-on").kit, "demo-kit");
        assert_eq!(get("gate", "check-off").state, "not-configured");
        assert_eq!(get("gate", "check-ghost").state, "unresolved");
        assert_eq!(get("gate", "check-gone").state, "omitted");
        assert_eq!(get("gate", "check-spare").state, "unarmed");
        assert_eq!(get("hook", "shell-guard").state, "armed");
        assert_eq!(get("hook", "tool-guard").state, "unarmed");
        assert_eq!(get("hook", "wakeup-guard").state, "armed");
        assert_eq!(get("arm", "--emit feature-roster").state, "ambient");
        assert_eq!(get("arm", "--run").kit, "-");
        let go = get("skill", "go");
        assert_eq!((go.kit.as_str(), go.state, go.purpose.as_str()), ("demo-kit", "unarmed", "The go stage."));
        let named = get("skill", "named");
        assert_eq!((named.state, named.purpose.as_str()), ("armed", "The named one, see x."));
        assert!(all.iter().all(|r| r.name != "plain"));
        let classes: Vec<&str> = all.iter().map(|r| r.class).collect();
        let mut sorted = classes.clone();
        sorted.sort_by_key(|c| CLASSES.iter().position(|x| x == c));
        assert_eq!(classes, sorted);
        let mut bare = names(&t.list_text, &t.decl_dirs, &t.kit_roots, &t.shims);
        let mut rowed: Vec<(&str, String)> = all.iter().map(|r| (r.class, r.name.clone())).collect();
        bare.sort();
        rowed.sort();
        assert_eq!(bare, rowed, "the names-only read and the rows name one set");
        let _ = std::fs::remove_dir_all(root);
    }

    // spec: gate-sdk/SPEC.md §The feature roster — a slotless template ending in the skill mark is an
    // unarmed skill, and a slotless one without it, or quoting it mid-file, is none
    #[test]
    fn the_skill_mark_lists_a_slotless_template_alone() {
        let _knobs = crate::knobenv::lock();
        let tmp = crate::scratch::temp(format!("feature-roster-mark-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let kit = tmp.join("demo-kit");
        write(&kit.join("templates/marked.md"), "The marked one.\n\n<!-- skill -->\n\n");
        write(&kit.join("templates/bare.md"), "A bare template. No slot.\n");
        write(&kit.join("templates/quoting.md"), "Quotes the mark.\n\n<!-- skill -->\n\nThen goes on.\n");
        let resolve = |_: &str| Err("unset".to_string());
        let t = Tree {
            root: &tmp,
            list_text: String::new(),
            decl_dirs: Vec::new(),
            kit_roots: vec![kit.display().to_string()],
            resolve: &resolve,
            wired: Vec::new(),
            recorded_hooks: Vec::new(),
            shims: Vec::new(),
        };
        let got: Vec<(String, &str, String)> = skill_rows(&t).into_iter().map(|r| (r.name, r.state, r.purpose)).collect();
        assert_eq!(got, [("marked".to_string(), "unarmed", "The marked one.".to_string())]);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    // spec: gate-sdk/SPEC.md §The feature roster — an empty tree's gate rows are the kit-owned gates,
    // and a gate no kit owns gains its row by being registered, omitted or described
    #[test]
    fn a_gate_no_kit_owns_has_a_row_only_where_the_tree_names_it() {
        let tmp = crate::scratch::temp(format!("feature-roster-owner-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let gates = tmp.join("scripts");
        std::fs::create_dir_all(&gates).unwrap();
        let (unowned, owned): (Vec<&crate::gates::GateEntry>, Vec<_>) = crate::gates::REGISTRY.iter().partition(|g| g.4 == "-");
        let [a, b, c, ..] = unowned[..] else { panic!("the compiled registry holds fewer than three gates no kit owns") };
        let resolve = |_: &str| Err("unset".to_string());
        let read = |list: String| {
            gate_rows(&Tree {
                root: &tmp,
                list_text: list,
                decl_dirs: vec![gates.display().to_string()],
                kit_roots: Vec::new(),
                resolve: &resolve,
                wired: Vec::new(),
                recorded_hooks: Vec::new(),
                shims: Vec::new(),
            })
        };
        let bare = read(String::new());
        assert_eq!(bare.len(), owned.len());
        assert!(bare.iter().all(|r| r.kit != "-" && r.state == "unarmed"));
        write(&gates.join(format!("{}.gate", c.0)), "# spec: here §own — every own holds\n");
        let named = read(format!("{}\n# omitted: {} measured\n", a.0, b.0));
        let mine: Vec<(&str, &str)> = named.iter().filter(|r| r.kit == "-").map(|r| (r.name.as_str(), r.state)).collect();
        let mut want = [(a.0, "unresolved"), (b.0, "omitted"), (c.0, "unarmed")];
        want.sort_unstable();
        assert_eq!(mine, want);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    // spec: gate-sdk/SPEC.md §The feature roster — a shim arms a skill row only as check-skill-binding
    // reads it: the directive whole on its line, so trailing text or a wrapped path names no template
    #[test]
    fn a_shim_arms_its_template_only_in_the_form_the_binding_gate_reads() {
        let _knobs = crate::knobenv::lock();
        let tmp = crate::scratch::temp(format!("feature-roster-shims-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let root: &std::path::Path = &tmp;
        let kit = crate::walk::child(root, "demo-kit");
        for name in ["go", "two", "three", "four"] {
            write(&kit.join(format!("templates/stages/{}.md", name)), &format!("The {} stage. Runs *<gate: the battery>*.\n", name));
        }
        write(&kit.join("templates/stages/digit.md"), "The digit stage. Runs *<2nd: the battery>*.\n");
        let skills = root.join("skills");
        let directive = |path: &str, tail: &str| format!("Execute the template at {}, applying the bindings below.{}\n", path, tail);
        write(&skills.join("go.md"), &directive("demo-kit/templates/stages/go.md", ""));
        write(&skills.join("two.md"), &directive("demo-kit/templates/stages/two.md", " More text."));
        write(&skills.join("three.md"), &directive("`demo-kit/templates/stages/three.md`", ""));
        let shims = shim_targets(root, &skills);
        let target = |p: &str| crate::walk::onto(root, p).display().to_string();
        assert!(shims.contains(&target("demo-kit/templates/stages/go.md")));
        assert!(!shims.contains(&target("demo-kit/templates/stages/two.md")), "trailing text breaks the anchored directive");
        let resolve = |_: &str| Err("unset".to_string());
        let t = Tree {
            root,
            list_text: String::new(),
            decl_dirs: Vec::new(),
            kit_roots: vec![kit.display().to_string()],
            resolve: &resolve,
            wired: Vec::new(),
            recorded_hooks: Vec::new(),
            shims,
        };
        let all = skill_rows(&t);
        let state = |n: &str| all.iter().find(|r| r.name == n).map(|r| r.state);
        assert_eq!(state("go"), Some("armed"));
        for unarmed in ["two", "three", "four"] {
            assert_eq!(state(unarmed), Some("unarmed"), "{}", unarmed);
        }
        assert_eq!(state("digit"), None, "a slot name opening with a digit is no slot");
        let _ = std::fs::remove_dir_all(root);
    }

    // spec: gate-sdk/SPEC.md §The feature roster — a Windows-shaped shim target, spelled with its
    // root's own backslashes, names the template the kit roots list with forward slashes
    #[test]
    fn a_shim_target_and_a_template_are_one_path_across_separator_spellings() {
        assert!(same_template(r"C:\repo\kit\templates\stages\go.md", "C:/repo/kit/templates/stages/go.md"));
        assert!(same_template("C:/repo/kit/templates/stages/go.md", r"C:\repo/kit\templates/stages\go.md"));
        assert!(!same_template(r"C:\repo\kit\templates\stages\go.md", "C:/repo/kit/templates/stages/two.md"));
    }

    // spec: gate-sdk/SPEC.md §The feature roster — a shim target spelled with backslashes arms the
    // skill row the kit roots list with forward slashes
    #[test]
    fn a_backslash_spelled_shim_target_arms_its_template() {
        let _knobs = crate::knobenv::lock();
        let tmp = crate::scratch::temp(format!("feature-roster-sep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let root: &std::path::Path = &tmp;
        let kit = crate::walk::child(root, "demo-kit");
        write(&kit.join("templates/stages/go.md"), "The go stage. Runs *<gate: the battery>*.\n");
        let target = format!("{}\\templates\\stages\\go.md", kit.display());
        let resolve = |_: &str| Err("unset".to_string());
        let t = Tree {
            root,
            list_text: String::new(),
            decl_dirs: Vec::new(),
            kit_roots: vec![kit.display().to_string()],
            resolve: &resolve,
            wired: Vec::new(),
            recorded_hooks: Vec::new(),
            shims: vec![target],
        };
        let all = skill_rows(&t);
        let state = all.iter().find(|r| r.name == "go").map(|r| r.state);
        let _ = std::fs::remove_dir_all(&tmp);
        assert_eq!(state, Some("armed"));
    }

    // spec: gate-sdk/SPEC.md §The feature roster — the argument grammar refuses at 2
    #[test]
    fn the_argument_grammar_refuses_at_2() {
        for bad in [&["--x"][..], &["--json", "--json"], &["--sarif"], &["--sarif", ""], &["--sarif", "a", "--sarif", "b"]] {
            let v: Vec<String> = bad.iter().map(|s| s.to_string()).collect();
            assert_eq!(parse(&v).err().map(|e| e.status()), Some(2), "{:?}", bad);
        }
        let exec = r#"{"hooks": {"SessionStart": [{"hooks": [{"command": "${CLAUDE_PROJECT_DIR}/x/checkwright-gates", "args": ["--hook", "session-context"]}]}]}}"#;
        assert_eq!(wired_members(exec), ["session-context"]);
        assert!(wired_members("not json").is_empty());
    }
}
