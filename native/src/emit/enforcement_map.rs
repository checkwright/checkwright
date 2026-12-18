// spec: gate-sdk/SPEC.md §enforcement-map — the kit→surface→class map emitted from the class
// registries. Two levels: `measure` produces the sections and their per-row kit attribution,
// `emit` renders them, so the value-rollup join consumes data rather than re-parsing the page.
use crate::emit::self_repo_prefix;
use crate::exit::Fault;
use crate::fresh;
use crate::{proc, programs};
use crate::registry;
use crate::walk;
use serde_json::Value;
use std::path::Path;

const GATES_DIR_KNOB: &str = "GATE_SDK_GATES_DIR";
const KPIS_KNOB: &str = "DRIFT_KIT_KPIS_FILE";
const SETTINGS_KNOB: &str = "CONTEXT_KIT_SETTINGS_FILE";
const SCAN_KNOB: &str = "GATE_SDK_ENFORCE_SCAN_DIR";
const BLOB_REF_KNOB: &str = "CANON_KIT_DOCS_BLOB_REF";
const SUITES_KNOB: &str = "EVIDENCE_KIT_SUITES";
const RUN_PREFIX: &str = "EVIDENCE_KIT_RUN_";
const MONITOR_MARKER: &str = "enforce:";

pub struct Row {
    pub kit: String,
    pub cells: Vec<String>,
}

pub struct Section {
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

pub struct EnforcementMap {
    pub sections: Vec<Section>,
    classes: String,
}

// spec: gate-sdk/SPEC.md §enforcement-map — attribute a path to its owning kit label by the first
// kit segment; a surface under no kit groups as (consumer)
fn attribute_kit(path: &str) -> String {
    for seg in path.trim_start_matches("./").split('/') {
        if seg == "gate-sdk" || seg.ends_with("-kit") {
            return seg.to_string();
        }
    }
    "(consumer)".to_string()
}

// spec: gate-sdk/SPEC.md §enforcement-map — the first slash-bearing token of a hook/suite command
// is the enforcing script, whose dir attributes the row
fn command_path(cmd: &str) -> String {
    for tok in cmd.split_whitespace() {
        if tok.contains('/') {
            return tok.to_string();
        }
    }
    cmd.to_string()
}

// spec: gate-sdk/SPEC.md §enforcement-map — the kit column links a kit's docs page relative to the
// emitted page where the page's directory tracks it; a kit with no page, and the (consumer)
// group, stay plain text
fn kit_cell(kit: &str, page_tracked: bool) -> String {
    if kit == "(consumer)" || !page_tracked {
        return kit.to_string();
    }
    format!("[{}]({}/index.md)", kit, kit)
}

// spec: gate-sdk/SPEC.md §enforcement-map — the kits whose `<kit>/index.md` is tracked beside the
// page the knob names, the test made at the spot the relative link resolves from
fn kits_with_tracked_page(m: &EnforcementMap, page: &str) -> Vec<String> {
    let dir = Path::new(page).parent().map(Path::to_path_buf).unwrap_or_default();
    let mut kits: Vec<String> = m
        .sections
        .iter()
        .flat_map(|s| s.rows.iter().map(|r| r.kit.clone()))
        .filter(|k| k != "(consumer)")
        .collect();
    kits.sort();
    kits.dedup();
    kits.into_iter()
        .filter(|k| tracked(&walk::child(&walk::child(&dir, k), "index.md").to_string_lossy()))
        .collect()
}

fn tracked(path: &str) -> bool {
    proc::run(&programs::GIT, &["ls-files", "--error-unmatch", "--", path])
        .map(|c| c.stdout().is_some())
        .unwrap_or(false)
}

// spec: gate-sdk/SPEC.md §enforcement-map — cite a class's owner section through the
// reference-link grammar, degrading to the bare `<path> §<title>` when the identity is unknown or
// the SPEC is untracked
fn owner_ref(prefix: &str, path: &str, anchor: &str, title: &str) -> String {
    if !prefix.is_empty() && tracked(path) {
        return format!("[`{}` §{}]({}{}#{})", path, title, prefix, path, anchor);
    }
    format!("`{}` §{}", path, title)
}

fn read_file(path: &str) -> Result<String, String> {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("cannot read {}: {}", path, e))
}

// spec: gate-sdk/SPEC.md §enforcement-map — the tier is read from the declaration's `# graph:`
// line; the shell form's sed requires whitespace before `tier=` and takes `[a-z-]*` after it
fn tier_of(src: &str) -> String {
    let text = match read_file(src) {
        Ok(t) => t,
        Err(_) => return "?".to_string(),
    };
    for line in fresh::file_lines(&text) {
        if !line.starts_with("# graph:") {
            continue;
        }
        if let Some(at) = line.rfind(" tier=").or_else(|| line.rfind('\t')) {
            let rest = &line[at..];
            if let Some(v) = rest.strip_prefix(" tier=") {
                let val: String = v
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || *c == '-')
                    .collect();
                if !val.is_empty() {
                    return val;
                }
            }
        }
    }
    "?".to_string()
}

fn check_dirs(gates_dir: &str) -> Result<Vec<String>, Fault> {
    let mut dirs = vec![gates_dir.to_string()];
    for k in walk::kit_roots().map_err(Fault::refused)? {
        dirs.push(format!("{}/checks", k.trim_end_matches('/')));
    }
    Ok(dirs)
}

// spec: gate-sdk/SPEC.md §enforcement-map — Blocking gates: gates.list membership, tier from each
// gate's `# graph:` line, grouped by tier and in gates.list order within a tier
fn gate_section(gates_dir: &str) -> Result<Option<Section>, Fault> {
    let list = format!("{}/gates.list", gates_dir);
    if !Path::new(&list).is_file() {
        return Ok(None);
    }
    let dirs = check_dirs(gates_dir)?;
    let (mut pre, mut msg, mut align): (Vec<Row>, Vec<Row>, Vec<Row>) =
        (Vec::new(), Vec::new(), Vec::new());
    for name in registry::members(&read_file(&list).map_err(Fault::input)?) {
        let src = match registry::resolve(&name, &dirs) {
            Some(s) => s,
            None => continue,
        };
        let tier = tier_of(&src);
        let row = Row {
            kit: attribute_kit(&src),
            cells: vec![name, tier.clone()],
        };
        match tier.as_str() {
            "precommit" => pre.push(row),
            "commit-msg" => msg.push(row),
            _ => align.push(row),
        }
    }
    if pre.is_empty() && msg.is_empty() && align.is_empty() {
        return Ok(None);
    }
    let mut rows = pre;
    rows.extend(msg);
    rows.extend(align);
    Ok(Some(Section {
        // consumer-value-exempt: the emitter's own section title, which the page it writes carries
        title: "Blocking gates".into(),
        columns: vec!["gate".into(), "tier".into()],
        rows,
    }))
}

// spec: gate-sdk/SPEC.md §enforcement-map — Advisory KPIs: the drift-kit KPI registry, kit from
// where each member resolves — the gates dir, then each kit's `kpis/`, then native dispatch, which
// is drift-kit/SPEC.md §The extensibility contract's own three tiers read for attribution
fn kpi_section(gates_dir: &str) -> Result<Option<Section>, Fault> {
    let file = walk::knob_scalar(KPIS_KNOB).map_err(Fault::refused)?;
    if file.is_empty() || !Path::new(&file).is_file() {
        return Ok(None);
    }
    let roots = walk::kit_roots().map_err(Fault::refused)?;
    let mut rows: Vec<Row> = Vec::new();
    for name in registry::members(&read_file(&file).map_err(Fault::input)?) {
        let direct = format!("{}/{}.sh", gates_dir, name);
        let mut src = crate::emit::drift_report::member_file(gates_dir, &name)
            .or_else(|| {
                roots.iter().find_map(|d| {
                    crate::emit::drift_report::member_file(&format!("{}/kpis", d.trim_end_matches('/')), &name)
                })
            })
            .unwrap_or_default();
        // spec: gate-sdk/SPEC.md §enforcement-map — a natively dispatched member has no source
        // path to attribute by, so it is attributed to the kit that declares the registry; without
        // this arm the fallback below would credit every ported member to the consumer's gates dir
        if src.is_empty() && crate::emit::kpi::lookup(&name).is_some() {
            rows.push(Row {
                kit: crate::emit::kpi::REGISTRY_KIT.into(),
                cells: vec![name],
            });
            continue;
        }
        if src.is_empty() {
            src = direct;
        }
        rows.push(Row {
            kit: attribute_kit(&src),
            cells: vec![name],
        });
    }
    if rows.is_empty() {
        return Ok(None);
    }
    Ok(Some(Section {
        // consumer-value-exempt: the emitter's own section title, which the page it writes carries
        title: "Advisory KPIs".into(),
        columns: vec!["KPI".into()],
        rows,
    }))
}

// spec: gate-sdk/SPEC.md §enforcement-map — a member registration is rowed under its member and
// credited to the member table's owner, observed or not; any other hook, an unknown operand's or a
// malformed registration's included, by its path
fn hook_row(tokens: &[&str]) -> (String, String, bool) {
    if let crate::hook::Registration::Member { name, observe, .. } = crate::hook::registration(tokens) {
        if let Some(owner) = crate::hook::owner(name) {
            return (owner.to_string(), name.to_string(), observe);
        }
    }
    let path = command_path(&tokens.join(" "));
    (attribute_kit(&path), path, false)
}

// spec: gate-sdk/SPEC.md §enforcement-map — Session warnings from the `SessionStart` command hooks,
// Guards from every other event's, and Observed hooks apart whatever their event; events sorted and
// hooks in registration order, the rows read with serde_json so the battery needs no non-floor program
fn hook_sections(settings: &str, set: bool) -> Result<(Vec<Section>, Option<Section>), Fault> {
    if settings.is_empty() || !Path::new(settings).is_file() {
        return Ok((Vec::new(), None));
    }
    let doc: Value = match serde_json::from_str(&read_file(settings).map_err(Fault::input)?) {
        Ok(v) => v,
        Err(_) if !set => return Ok((Vec::new(), None)),
        Err(e) => {
            return Err(Fault::input(format!(
                "CONTEXT_KIT_SETTINGS_FILE unparseable: {}: {}",
                settings, e
            )))
        }
    };
    let mut out: Vec<Section> = Vec::new();
    let (mut guards, mut warnings, mut observed): (Vec<Row>, Vec<Row>, Vec<Row>) =
        (Vec::new(), Vec::new(), Vec::new());
    let empty = serde_json::Map::new();
    let events = doc.get("hooks").and_then(Value::as_object).unwrap_or(&empty);
    for (event, groups) in events {
        for e in groups.as_array().into_iter().flatten() {
            let matcher = e
                .get("matcher")
                .and_then(Value::as_str)
                .filter(|m| !m.is_empty())
                .unwrap_or("*")
                .replace('|', "\\|");
            for h in e.get("hooks").and_then(Value::as_array).into_iter().flatten() {
                if h.get("type").and_then(Value::as_str) != Some("command") {
                    continue;
                }
                let (kit, surface, observe) = hook_row(&crate::hook::command_tokens(h));
                if observe {
                    observed.push(Row {
                        kit,
                        cells: vec![surface, event.clone(), matcher.clone()],
                    });
                } else if event == crate::hook::binding::EVENT_SESSION_START {
                    warnings.push(Row { kit, cells: vec![surface] });
                } else {
                    guards.push(Row {
                        kit,
                        cells: vec![surface, event.clone(), matcher.clone()],
                    });
                }
            }
        }
    }
    if !guards.is_empty() {
        out.push(Section {
            title: "Guards".into(),
            columns: vec!["surface".into(), "event".into(), "intercepts".into()],
            rows: guards,
        });
    }
    if !warnings.is_empty() {
        out.push(Section {
            // consumer-value-exempt: the emitter's own section title, which the page it writes carries
            title: "Session warnings".into(),
            columns: vec!["surface".into()],
            rows: warnings,
        });
    }
    let observed = (!observed.is_empty()).then(|| Section {
        // consumer-value-exempt: the emitter's own section title, which the page it writes carries
        title: "Observed hooks".into(),
        columns: vec!["surface".into(), "event".into(), "intercepts".into()],
        rows: observed,
    });
    Ok((out, observed))
}

// spec: gate-sdk/SPEC.md §enforcement-map — Validate suites: evidence-kit's suite registry. The
// roster is EVIDENCE_KIT_SUITES and each run command is looked up *by name* in the
// EVIDENCE_KIT_RUN_ family, because a prefix is a resolution set and never a roster.
fn suite_section() -> Result<Option<Section>, Fault> {
    let suites = walk::knob_array(SUITES_KNOB).map_err(Fault::refused)?;
    if suites.is_empty() {
        return Ok(None);
    }
    let family = walk::knob_prefix(RUN_PREFIX).map_err(Fault::refused)?;
    // spec: gate-sdk/SPEC.md §lib/gate.sh — the reader holds the roster, so the reader is what
    // fail-closes: a suite the roster named with no `RUN_` entry is adopted-but-broken and refuses
    // naming it. An *empty* roster never reaches here, which is the not-adopted case degrading.
    let mut rows: Vec<Row> = Vec::new();
    for s in &suites {
        let cmd = walk::knob_in_family(&family, s).ok_or_else(|| {
            Fault::refused(format!(
                "EVIDENCE_KIT_SUITES names suite '{}' but no {}{} resolved — the suite registry \
                 is adopted and incomplete; treating as failure (not clean)",
                s, RUN_PREFIX, s
            ))
        })?;
        rows.push(Row {
            kit: attribute_kit(&command_path(&cmd)),
            cells: vec![s.clone()],
        });
    }
    Ok(Some(Section {
        // consumer-value-exempt: the emitter's own section title, which the page it writes carries
        title: "Validate suites".into(),
        columns: vec!["suite".into()],
        rows,
    }))
}

// spec: gate-sdk/SPEC.md §enforcement-map — Monitors: the one class with no parseable registry, so
// a non-gate surface declares itself with a line-start `# enforce: class=monitor` marker. A marker
// under templates/ is an inert copy-source and is pruned, atop the gate-tests exclusion.
fn monitor_section(scan: &str) -> Result<Option<Section>, Fault> {
    // spec: gate-sdk/SPEC.md §enforcement-map — a scan root that is not a directory refuses
    // *naming the knob* rather than the path, and the default `.` is always a directory, so the
    // arm is reachable only for an explicitly-set value.
    if !fresh::is_dir(scan) {
        return Err(Fault::refused(format!(
            "GATE_SDK_ENFORCE_SCAN_DIR not found: {} — the monitor registry could not be \
             scanned; treating as failure (not clean)",
            scan
        )));
    }
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    let files = walk::find_pruned(Path::new(scan), &prune).map_err(Fault::input)?;
    let mut hits: Vec<(String, String)> = Vec::new();
    for f in files {
        let rel = f.display().to_string();
        if rel.contains("/templates/") {
            continue;
        }
        let bytes = match std::fs::read(&f) {
            Ok(b) => b,
            Err(_) => continue,
        };
        if bytes.contains(&0u8) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes).into_owned();
        for (i, line) in fresh::file_lines(&text).iter().enumerate() {
            if let Some(surface) = monitor_surface(line) {
                hits.push((format!("{}:{}", rel, i + 1), surface));
            }
        }
    }
    hits.sort();
    if hits.is_empty() {
        return Ok(None);
    }
    Ok(Some(Section {
        title: "Monitors".into(),
        columns: vec!["surface".into()],
        rows: hits
            .into_iter()
            .map(|(loc, surface)| Row {
                kit: attribute_kit(loc.split(':').next().unwrap_or("")),
                cells: vec![surface],
            })
            .collect(),
    }))
}

// spec: gate-sdk/SPEC.md §enforcement-map — the marker grammar: optional leading whitespace, `#`,
// `enforce:`, `class=monitor`, then whitespace and the free-text surface, trailing space trimmed
fn monitor_surface(line: &str) -> Option<String> {
    let t = line.trim_start();
    let t = t.strip_prefix('#')?;
    let t = t.trim_start();
    let t = t.strip_prefix(MONITOR_MARKER)?;
    if !t.starts_with(char::is_whitespace) {
        return None;
    }
    let t = t.trim_start();
    let t = t.strip_prefix("class=monitor")?;
    if !t.starts_with(char::is_whitespace) {
        return None;
    }
    Some(t.trim().to_string())
}

// spec: gate-sdk/SPEC.md §check-enforcement-fresh — the owner sections, in class order: a fixture
// case must carry none of these paths, or its projection links through the enclosing repo's origin
const CLASS_OWNERS: [(&str, &str, &str); 7] = [
    // consumer-value-exempt: a kit SPEC's own section title, the class owner's citation
    ("gate-sdk/SPEC.md", "enforcement-tiers", "Enforcement tiers"),
    // consumer-value-exempt: a kit SPEC's own section title, the class owner's citation
    ("drift-kit/SPEC.md", "the-kpi-plugin-contract", "The KPI plugin contract"),
    // consumer-value-exempt: a kit SPEC's own section title, the class owner's citation
    ("guard-kit/SPEC.md", "the-shell-guard", "The shell guard"),
    // consumer-value-exempt: a kit SPEC's own section title, the class owner's citation
    ("context-kit/SPEC.md", "the-session-context-hook", "The session-context hook"),
    // consumer-value-exempt: a kit SPEC's own section title, the class owner's citation
    ("evidence-kit/SPEC.md", "baseline-manifest", "Baseline manifest"),
    // consumer-value-exempt: a kit SPEC's own section title, the class owner's citation
    ("site-kit/SPEC.md", "the-monitor-boundary", "The monitor boundary"),
    // consumer-value-exempt: a kit SPEC's own section title, the class owner's citation
    ("gate-sdk/SPEC.md", "the-harness-integration-arm", "The harness-integration arm"),
];

// spec: gate-sdk/SPEC.md §enforcement-map — the enforcement-class taxonomy, ordered hardest to
// softest; this page owns the prose and each class cites its mechanism owner
fn class_roster(prefix: &str) -> String {
    let r: Vec<String> = CLASS_OWNERS
        .iter()
        .map(|(p, a, t)| owner_ref(prefix, p, a, t))
        .collect();
    format!(
        "- A **blocking gate** fails the commit (or, at the `align-only` tier, the \
         consistency audit) — the pre-commit hook is its local reach, the CI workflow \
         its server-side backstop. Owner: {}.\n\
         - An **advisory KPI** never blocks; it reports a drift trend into the \
         session-context line. Owner: {}.\n\
         - A **guard** intercepts a harness event — a tool call before it runs, a turn end \
         before it completes — and can refuse it. Owner: {}.\n\
         - A **session warning** surfaces context when a session opens. Owner: {}.\n\
         - A **validate suite** holds a test baseline that a per-run evidence manifest \
         attests. Owner: {}.\n\
         - A **monitor** watches deployment truth rather than tree truth, so it reds a \
         scheduled run, never a merge. Owner: {}.\n\
         - An **observed hook** is a registered hook run under `--observe`, which logs \
         the decision it would have made and refuses nothing. Owner: {}.\n",
        r[0], r[1], r[2], r[3], r[4], r[5], r[6],
    )
}

pub fn measure() -> Result<EnforcementMap, String> {
    measure_fault().map_err(|f| f.message)
}

pub fn measure_fault() -> Result<EnforcementMap, Fault> {
    let gates_dir = walk::knob_scalar(GATES_DIR_KNOB).map_err(Fault::refused)?;
    let settings = walk::knob_scalar(SETTINGS_KNOB).map_err(Fault::refused)?;
    let scan = walk::knob_scalar(SCAN_KNOB).map_err(Fault::refused)?;
    let blob_ref = walk::knob_scalar(BLOB_REF_KNOB).map_err(Fault::refused)?;

    let mut sections: Vec<Section> = Vec::new();
    if let Some(s) = gate_section(&gates_dir)? {
        sections.push(s);
    }
    if let Some(s) = kpi_section(&gates_dir)? {
        sections.push(s);
    }
    let (_, settings_origin) = crate::knobs::resolve(SETTINGS_KNOB).map_err(Fault::refused)?;
    let (hooks, observed) = hook_sections(&settings, settings_origin.is_set())?;
    sections.extend(hooks);
    if let Some(s) = suite_section()? {
        sections.push(s);
    }
    if let Some(s) = monitor_section(&scan)? {
        sections.push(s);
    }
    sections.extend(observed);
    Ok(EnforcementMap {
        sections,
        classes: class_roster(&self_repo_prefix(&blob_ref)),
    })
}

// spec: guard-kit/SPEC.md §check-door-binding — the file-scoped declaration stands before the first
// heading and is written by the emitter, one in emitted output being erased by the next regeneration
const HEAD: &str = concat!(
    r#"<!-- door-contributor: a generated projection whose only door is its own regeneration recipe, read by the contributor who regenerates it -->
# Enforcement map

"#,
    // door-contributor: the page's regeneration recipe, read by the contributor who regenerates it
    "_Generated by `bash gate-sdk/bin/run-gates.sh --emit enforcement-map`; do not hand-edit — `check-enforcement-fresh` byte-compares this page against the emitter._\n",
    r#"
Every governed surface in the repository this map is generated from is held by one enforcement class, ordered here from hardest to softest:

"#
);

const MID: &str = r#"
The rows below derive from the class registries — the gate registry, the KPI registry, the harness settings hooks, the evidence-suite config, and the `# enforce:` markers a non-gate surface declares itself with — so this map cannot drift from what actually runs. A registry a consumer has not adopted leaves its section absent. A surface that lives under no kit directory, the repository's own rather than a kit's, is grouped as `(consumer)`.

"#;

// spec: gate-sdk/SPEC.md §check-enforcement-fresh — a page lacking this line is not the
// emitter's, so the gate refuses it rather than naming a regeneration that would overwrite it
pub fn is_generated(page: &str) -> bool {
    page.lines()
        .any(|l| l.starts_with("_Generated by ") && l.contains("--emit enforcement-map"))
}

// spec: gate-sdk/SPEC.md §enforcement-map — the front matter is the consumer's site binding,
// one GATE_SDK_ENFORCEMENT_FRONT_MATTER element per line, and no block where it is empty
pub fn render(m: &EnforcementMap, linked: &[String], front_matter: &[String]) -> String {
    let mut out = String::new();
    if !front_matter.is_empty() {
        out.push_str("---\n");
        for l in front_matter {
            out.push_str(l);
            out.push('\n');
        }
        out.push_str("---\n");
    }
    out.push_str(HEAD);
    out.push_str(&m.classes);
    out.push_str(MID);
    for s in &m.sections {
        out.push_str(&format!("## {}\n\n", s.title));
        out.push_str(&format!("| kit | {} |\n", s.columns.join(" | ")));
        out.push_str(&format!(
            "| --- |{}\n",
            " --- |".repeat(s.columns.len())
        ));
        for r in &s.rows {
            out.push_str(&format!(
                "| {} | {} |\n",
                kit_cell(&r.kit, linked.contains(&r.kit)),
                r.cells.join(" | ")
            ));
        }
        out.push('\n');
    }
    out
}

pub fn emit(_args: &[String]) -> Result<String, Fault> {
    let m = measure_fault()?;
    let page = walk::knob_scalar("GATE_SDK_ENFORCEMENT_FILE").map_err(Fault::refused)?;
    let linked = kits_with_tracked_page(&m, &page);
    let front_matter = walk::knob_array("GATE_SDK_ENFORCEMENT_FRONT_MATTER").map_err(Fault::refused)?;
    Ok(render(&m, &linked, &front_matter))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §enforcement-map — a path under no kit groups as (consumer), and the
    // first kit segment wins wherever it sits in the path
    #[test]
    fn a_surface_is_attributed_by_its_first_kit_segment() {
        assert_eq!(attribute_kit("./gate-sdk/checks/x.sh"), "gate-sdk");
        assert_eq!(attribute_kit("canon-kit/kpis/y.sh"), "canon-kit");
        assert_eq!(attribute_kit("scripts/z.sh"), "(consumer)");
        assert_eq!(command_path("env A=1 bash kit/bin/x.sh --flag"), "kit/bin/x.sh");
    }

    #[test]
    fn front_matter_is_the_consumers_and_empty_emits_no_block() {
        let m = EnforcementMap { sections: Vec::new(), classes: String::new() };
        let bare = render(&m, &[], &[]);
        assert!(bare.starts_with("<!-- door-contributor:"), "{}", bare);
        assert!(is_generated(&bare));
        let lines = ["title: Map".to_string(), "nav_parent: value".to_string()];
        let bound = render(&m, &[], &lines);
        assert!(bound.starts_with("---\ntitle: Map\nnav_parent: value\n---\n<!-- door-contributor:"), "{}", bound);
    }

    // spec: gate-sdk/SPEC.md §enforcement-map — a kit cell links only where the page's directory
    // tracks the kit's page; otherwise, and for the (consumer) group, it is plain text
    #[test]
    fn a_kit_cell_links_only_a_tracked_kit_page() {
        assert_eq!(kit_cell("canon-kit", true), "[canon-kit](canon-kit/index.md)");
        assert_eq!(kit_cell("canon-kit", false), "canon-kit");
        assert_eq!(kit_cell("(consumer)", true), "(consumer)");
    }

    // spec: gate-sdk/SPEC.md §lib/gate.sh — the two arms P1 separates, which a test covering only
    // the refusal would miss: an empty roster is *not adopted* and drops its section, while a
    // roster naming a member the family does not carry is *adopted but broken* and refuses.
    #[test]
    fn an_empty_roster_drops_the_section_and_a_named_missing_member_refuses() {
        let knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("enfmap-suites-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        for k in ["GATE_SDK_GATES_DIR", "GATE_SDK_KIT_DIRS"] {
            knobs.set(k, &dir.display().to_string());
        }
        knobs.remove("EVIDENCE_KIT_RUN_alpha");
        let use_file = |name: &str, body: &str| {
            let p = dir.join(name);
            std::fs::write(&p, body).expect("write knob file");
            knobs.set("EVIDENCE_KIT_KNOB_FILE", &p.display().to_string());
            crate::knobs::reset(&knobs);
        };
        use_file("empty.knobs", "");
        assert!(
            suite_section().expect("an empty roster must not refuse").is_none(),
            "an empty roster is the not-adopted case and drops its section"
        );

        use_file("named.knobs", "EVIDENCE_KIT_SUITES[] = alpha\n");
        let err = match suite_section() {
            Err(e) => e,
            Ok(_) => panic!("a named-but-absent member must refuse"),
        };
        assert!(
            err.contains("alpha") && err.contains(RUN_PREFIX),
            "the refusal names the suite and the knob it looked for: {}",
            err
        );

        use_file("whole.knobs", "EVIDENCE_KIT_SUITES[] = alpha\nEVIDENCE_KIT_RUN_alpha = bash guard-kit/bin/x.sh\n");
        let s = suite_section().expect("a whole roster resolves").expect("section present");
        assert_eq!(s.rows.len(), 1);
        assert_eq!(s.rows[0].kit, "guard-kit");

        knobs.remove("EVIDENCE_KIT_KNOB_FILE");
        for k in ["GATE_SDK_GATES_DIR", "GATE_SDK_KIT_DIRS"] {
            knobs.remove(k);
        }
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §enforcement-map — the settings registry's two arms, held here
    // because the front-end anchors at the repo root: the shell suite used to reach the
    // not-adopted case by running from a foreign cwd, which is no longer a reachable state.
    #[test]
    fn absent_settings_drop_the_hook_sections_and_unparseable_settings_refuse() {
        let dir = crate::scratch::temp(format!("enfmap-hooks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let missing = dir.join("no-such-settings.json");
        assert!(
            hook_sections(&missing.display().to_string(), false)
                .expect("an absent settings file must not refuse")
                .0
                .is_empty(),
            "not adopted: an absent settings file drops both hook sections"
        );
        assert!(
            hook_sections("", false).expect("an empty knob must not refuse").0.is_empty(),
            "an empty settings knob is the same not-adopted case"
        );
        let bad = dir.join("bad-settings.json");
        std::fs::write(&bad, "{ not json\n").expect("write");
        assert!(
            hook_sections(&bad.display().to_string(), false)
                .expect("an unparseable default-path file must not refuse")
                .0
                .is_empty(),
            "a stray default-path file degrades to the not-adopted case"
        );
        let err = match hook_sections(&bad.display().to_string(), true) {
            Err(e) => e,
            Ok(_) => panic!("adopted but broken: unparseable set settings must refuse"),
        };
        assert!(err.contains("unparseable"), "the refusal says what is wrong: {}", err);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §enforcement-map — every event is read, a member row is headed by its
    // operand and credited to its owner, an unknown operand or a malformed registration keeps the
    // path attribution, and an observed member rows apart under Observed hooks whatever its event
    #[test]
    fn every_hook_event_is_rowed_and_a_member_is_credited_to_its_owner() {
        let dir = crate::scratch::temp(format!("enfmap-events-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let f = dir.join("settings.json");
        std::fs::write(
            &f,
            r#"{"hooks":{
                "SubagentStop":[{"hooks":[{"type":"command","command":"bash gate-sdk/bin/run-gates.sh --hook subagent-stop-liveness"}]}],
                "SessionStart":[{"hooks":[{"type":"command","command":"bash scripts/s.sh"},
                    {"type":"command","command":"bash gate-sdk/bin/run-gates.sh --hook session-context --observe"}]}],
                "PreToolUse":[{"matcher":"Write|Edit","hooks":[
                    {"type":"command","command":"bash gate-sdk/bin/run-gates.sh --hook workflow-state-guard"},
                    {"type":"command","command":"bash gate-sdk/bin/run-gates.sh --hook no-such-member --observe"},
                    {"type":"command","command":"bash gate-sdk/bin/run-gates.sh --hook shell-guard --obsrve"},
                    {"type":"command","command":"bash gate-sdk/bin/run-gates.sh --hook agent-dispatch-guard --observe 2>/dev/null"},
                    {"type":"command","command":"bash guard-kit/bin/g.sh"}]}]}}"#,
        )
        .expect("write");
        let (s, observed) = hook_sections(&f.display().to_string(), true).expect("parses");
        let rows = |i: usize| -> Vec<(String, Vec<String>)> {
            s[i].rows.iter().map(|r| (r.kit.clone(), r.cells.clone())).collect()
        };
        let v = |c: &[&str]| c.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(s[0].title, "Guards");
        assert_eq!(
            rows(0),
            vec![
                ("lifecycle-kit".into(), v(&["workflow-state-guard", "PreToolUse", "Write\\|Edit"])),
                ("gate-sdk".into(), v(&["gate-sdk/bin/run-gates.sh", "PreToolUse", "Write\\|Edit"])),
                ("gate-sdk".into(), v(&["gate-sdk/bin/run-gates.sh", "PreToolUse", "Write\\|Edit"])),
                ("guard-kit".into(), v(&["guard-kit/bin/g.sh", "PreToolUse", "Write\\|Edit"])),
                ("delegation-kit".into(), v(&["subagent-stop-liveness", "SubagentStop", "*"])),
            ]
        );
        assert_eq!(s[1].title, "Session warnings");
        assert_eq!(rows(1), vec![("(consumer)".into(), v(&["scripts/s.sh"]))]);
        let observed = observed.expect("the observed registrations row apart");
        assert_eq!(observed.title, "Observed hooks");
        let o: Vec<(String, Vec<String>)> =
            observed.rows.iter().map(|r| (r.kit.clone(), r.cells.clone())).collect();
        assert_eq!(
            o,
            vec![
                ("delegation-kit".into(), v(&["agent-dispatch-guard", "PreToolUse", "Write\\|Edit"])),
                ("context-kit".into(), v(&["session-context", "SessionStart", "*"])),
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §check-enforcement-fresh — the good/ case's hermeticity constraint
    #[test]
    fn the_good_case_carries_no_class_owner_path() {
        let case = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../gate-sdk/gate-tests/check-enforcement-fresh/good");
        assert!(case.is_dir(), "the good/ case is where it was: {}", case.display());
        for (path, _, _) in CLASS_OWNERS {
            assert!(
                !case.join(path).exists(),
                "good/ carries {}, so its projection would link through the enclosing repo's origin",
                path
            );
        }
    }

    // spec: gate-sdk/SPEC.md §enforcement-map — the marker needs whitespace after `enforce:` and
    // after `class=monitor`, so a longer class name cannot match by prefix
    #[test]
    fn the_monitor_marker_binds_on_whole_tokens() {
        assert_eq!(
            monitor_surface("# enforce: class=monitor the deployed site").as_deref(),
            Some("the deployed site")
        );
        assert_eq!(
            monitor_surface("   #   enforce:  class=monitor  spaced  ").as_deref(),
            Some("spaced")
        );
        assert!(monitor_surface("# enforce: class=monitoring x").is_none());
        assert!(monitor_surface("# enforce: class=gate x").is_none());
        assert!(monitor_surface("not a comment").is_none());
    }
}
