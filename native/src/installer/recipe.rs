// spec: installer/SPEC.md §What init seeds — the crate's owner of the per-kit install recipe:
// the starting gate roster a kit registers in a fresh consumer, and the seam surfaces those gates
// need. Two output channels, and the difference between them is who writes the file.
use super::{STATE_FILE, WORKFLOW_DIR};
use std::path::Path;

// spec: installer/SPEC.md §What init seeds — seed what is absent, plan what must be claimed: a
// surface init creates once is written here only when absent, and one it rewrites every run is
// planned instead, because only the claim can compare the adopter's content before the overwrite.
// spec: installer/SPEC.md §Selecting kits and gates — a create-once path the selection declines is
// reported where the seed would have fired, and written by no run
// spec: installer/SPEC.md §Selecting kits and gates — the agent file is a variant of its own, its
// path the consumer's knob and never a plan's, so no declinable roster can name it
pub enum Seeded {
    Path(String),
    Plan(String, String),
    Declined(String),
    Agent,
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a single-level listing through the crate's one
// traversal owner, so no module outside it reaches the filesystem's own walk API.
fn entries(dir: &Path) -> Vec<std::path::PathBuf> {
    crate::walk::list_dir(dir)
        .unwrap_or_default()
        .into_iter()
        .map(|(name, _)| dir.join(name))
        .collect()
}

// spec: installer/SPEC.md §What init seeds — the config seam is derived, never listed: a kit's
// consumer config is whatever `templates/*-config.sh` or `*-config.knobs` it ships. It plans and writes nothing — a
// copy landing before the claim hashes the tree destroys the evidence the refusal is computed from.
pub fn config_seam_plan(kit_payload: &Path, gates_dir: &str) -> Vec<(String, String)> {
    entries(&crate::walk::child(kit_payload, "templates"))
        .into_iter()
        .filter_map(|t| {
            let base = t.file_name()?.to_string_lossy().into_owned();
            if !base.ends_with("-config.sh") && !base.ends_with("-config.knobs") {
                return None;
            }
            Some((
                t.to_string_lossy().into_owned(),
                format!("{}/{}", gates_dir, base),
            ))
        })
        .collect()
}

// spec: gate-sdk/SPEC.md §The install disposition — the gate is the one place that knows whether it
// can run on a tree init just made, so this reads the declaration off each shipped gate instead of
// carrying a second copy of it. A kit that adds a zero-config gate is picked up with no edit here.
pub fn install_disposition(gate_file: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(gate_file) else {
        return String::new();
    };
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("# install:") else {
            continue;
        };
        if !rest.starts_with(|c: char| c.is_whitespace()) {
            continue;
        }
        return rest.split_whitespace().next().unwrap_or("").to_string();
    }
    String::new()
}

// spec: installer/SPEC.md §What init seeds — the starting roster is the subset a fresh consumer
// begins with: a gate whose subject the adopter has not authored yet would exit non-zero on their tree, so
// it is registered when that surface exists rather than at install.
// spec: installer/SPEC.md §What init seeds — the roster is keyed by profile as well as by kit, so one
// that varies by profile becomes a change to one arm rather than to this signature. Nothing varies
// on it today; the parameter is the seam.
// spec: gate-sdk/SPEC.md §Consumer payload — both declaration spellings are scanned, because a
// ported gate is still a gate a kit ships and its descriptor rides the payload on the same terms.
pub fn gates(kit_payload: &Path, _profile: &str) -> Vec<String> {
    let checks = crate::walk::child(kit_payload, "checks");
    if !checks.is_dir() {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::new();
    for f in entries(&checks) {
        let name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let is_member = name.starts_with("check-") && (name.ends_with(".sh") || name.ends_with(".gate"));
        if !is_member || install_disposition(&f) != "zero-config" {
            continue;
        }
        let stem = match name.rfind('.') {
            Some(i) => name[..i].to_string(),
            None => name,
        };
        out.push(stem);
    }
    out.sort();
    out.dedup();
    out
}

// spec: installer/SPEC.md §What init seeds — the one kit whose own arm reads the queue outside the
// registry and refuses its absence: lifecycle-kit's stage arm
pub fn arm_needs_queue(kit: &str) -> bool {
    kit == "lifecycle-kit"
}

// spec: gate-sdk/SPEC.md §The install disposition — a member requires a seed where its payload
// declaration's `# requires:` names a knob resolving to the seed's path; a member no selected kit
// ships is the consumer's own and declares nothing here
fn member_requires(payload: &Path, kits: &[String], member: &str, resolve: &dyn Fn(&str) -> Option<String>, seed: &str) -> bool {
    declares(payload, kits, member, &|text| {
        crate::registry::requires(text).iter().any(|v| {
            crate::registry::requires_tokens(v)
                .into_iter()
                .any(|t| t.strip_prefix("knob:").and_then(resolve).is_some_and(|p| same_path(&p, seed)))
        })
    })
}

pub fn declares(payload: &Path, kits: &[String], member: &str, test: &dyn Fn(&str) -> bool) -> bool {
    kits.iter().any(|kit| {
        let checks = crate::walk::child(&crate::walk::child(payload, kit), "checks");
        ["gate", "sh"]
            .iter()
            .filter_map(|ext| std::fs::read_to_string(crate::walk::child(&checks, &format!("{}.{}", member, ext))).ok())
            .any(|text| test(&text))
    })
}

// spec: installer/SPEC.md §init — the graph page is read where a member's payload declaration projects its knob
pub fn page_read(payload: &Path, kits: &[String], members: &[String]) -> bool {
    members.iter().any(|m| {
        declares(payload, kits, m, &|text| crate::registry::projection(text).iter().any(|v| v == "knob:GATE_SDK_GRAPH_ARTIFACT"))
    })
}

// spec: installer/SPEC.md §What init seeds — two spellings of one repository-relative path compare
// equal: a `.` component and an empty one, from a leading `./` or a repeated or trailing separator,
// are dropped before the compare
fn same_path(a: &str, b: &str) -> bool {
    let parts = |p: &str| p.split('/').filter(|c| !c.is_empty() && *c != ".").collect::<Vec<_>>().join("/");
    parts(a) == parts(b)
}

// spec: installer/SPEC.md §What init seeds — the first registered member requiring the seed path, the
// reader a create-once seed is keyed on and named by
pub fn reader(
    payload: &Path,
    kits: &[String],
    members: &[String],
    resolve: &dyn Fn(&str) -> Option<String>,
    seed: &str,
) -> Option<String> {
    members.iter().find(|m| member_requires(payload, kits, m, resolve, seed)).cloned()
}

// consumer-value-exempt: the queue template's name in a kit root (installer/SPEC.md §What init seeds)
const QUEUE_TEMPLATE: &[&str] = &["templates", "TASK-QUEUE.md"];

fn queue_template(kit_dir: &Path) -> std::path::PathBuf {
    QUEUE_TEMPLATE.iter().fold(kit_dir.to_path_buf(), |d, seg| crate::walk::child(&d, seg))
}

// spec: installer/SPEC.md §What init seeds — the queue is seeded where a reader cannot pass without
// it, a registered member requiring it or a selected kit's own arm, naming that reader beside the
// source: the first kit shipping `templates/TASK-QUEUE.md`, else `-`, the inline fallback
pub fn queue_source(
    payload: &Path,
    kits: &[String],
    members: &[String],
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Option<(String, String)> {
    let reader = reader(payload, kits, members, resolve, super::QUEUE_FILE)
        .or_else(|| kits.iter().find(|k| arm_needs_queue(k)).cloned())?;
    let tpl = kits
        .iter()
        .map(|kit| queue_template(&crate::walk::child(payload, kit)))
        .find(|c| c.is_file())
        .map(|c| c.to_string_lossy().into_owned())
        .unwrap_or_else(|| "-".to_string());
    Some((tpl, reader))
}

// spec: installer/SPEC.md §What init seeds — a knob at its kit default, the resolution a caller
// holding no consumer tree reads a requirement through
pub fn at_default(name: &str) -> Option<String> {
    crate::knobs::default_of(name).ok().map(|(_, _, v)| v.wire())
}

// spec: installer/SPEC.md §What init seeds — the fallback carries the whole required set at the
// kit's defaults, composed by the section floor's own rule: that floor is not
// registered at install, so a skeleton missing one reds on the day they register it.
pub fn write_queue(src: &str, root: &Path, queue_file: &str) -> Result<(), String> {
    let dest = root.join(queue_file);
    if src != "-" {
        return crate::install::copy_atomically(Path::new(src), &dest, false)
            .map_err(|e| format!("cannot write {}: {}", queue_file, e));
    }
    crate::install::write_atomically(&dest, skeleton(queue_file).as_bytes())
        .map_err(|e| format!("cannot write {}: {}", queue_file, e))
}

fn skeleton(queue_file: &str) -> String {
    let mut body = format!("# {}\n", queue_file);
    for sec in crate::knobs::queue_kit::default_required_set() {
        body.push_str(&format!("\n## {}\n", sec));
        if sec.ends_with(':') {
            body.truncate(body.len() - 1);
            body.push_str(" —\n\n---\n");
        }
    }
    body
}

// spec: installer/SPEC.md §init — the absence test is the one predicate the dry plan and the run
// both read; `dry` withholds the write and nothing else.
// spec: installer/SPEC.md §The personal install — a root of `None` is the empty tree, the plan
// the process-record test reads off the kit alone
fn seed_absent(root: Option<&Path>, rel: &str, body: &str, at: &At, out: &mut Vec<Seeded>) -> Result<(), String> {
    if root.is_some_and(|r| r.join(rel).is_file()) {
        return Ok(());
    }
    if at.declined.iter().any(|d| d == rel) {
        out.push(Seeded::Declined(rel.to_string()));
        return Ok(());
    }
    let Some(root) = root.filter(|_| !at.dry) else {
        out.push(Seeded::Path(rel.to_string()));
        return Ok(());
    };
    let dest = root.join(rel);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {}", rel, e))?;
    }
    crate::install::write_atomically(&dest, body.as_bytes()).map_err(|e| format!("cannot write {}: {}", rel, e))?;
    out.push(Seeded::Path(rel.to_string()));
    Ok(())
}

// spec: installer/SPEC.md §init — `dry` withholds every write; `declined` is the selection's
// declined seeds, which no write reaches; `agent` is the resolved agent file, empty where no
// registered member requires it; `required` answers whether a registered member requires a path
pub struct At<'a> {
    pub dry: bool,
    pub declined: &'a [String],
    pub agent: &'a str,
    pub required: &'a dyn Fn(&str) -> bool,
}

pub fn seed(kit: &str, kit_payload: &Path, root: &Path, at: &At) -> Result<Vec<Seeded>, String> {
    seed_in(kit, kit_payload, Some(root), at)
}

// spec: installer/SPEC.md §The personal install — the kit's seed plan over the empty tree, read off
// the kit alone
pub fn plan(kit: &str, kit_payload: &Path) -> Vec<Seeded> {
    seed_in(kit, kit_payload, None, &At { dry: true, declined: &[], agent: "", required: &|_| true }).unwrap_or_default()
}

// spec: installer/SPEC.md §The personal install — a kit commits a process record when its seed plan
// over the empty tree names a workflow-directory path or it ships the queue template, both read off
// the kit and never off a tree, so a project already holding such a file cannot pass the test
pub fn process_record(kit: &str, kit_payload: &Path) -> Option<String> {
    let seeded = plan(kit, kit_payload).into_iter().find_map(|s| {
        let p = match s {
            Seeded::Path(p) | Seeded::Declined(p) => p,
            Seeded::Plan(_, dest) => dest,
            Seeded::Agent => return None,
        };
        crate::walk::under(WORKFLOW_DIR, &p).then_some(p)
    });
    seeded.or_else(|| {
        queue_template(kit_payload)
            .is_file()
            .then(|| format!("{}/{}", kit, QUEUE_TEMPLATE.join("/")))
    })
}

fn seed_in(kit: &str, kit_payload: &Path, root: Option<&Path>, at: &At) -> Result<Vec<Seeded>, String> {
    let mut out: Vec<Seeded> = Vec::new();
    match kit {
        "gate-sdk" => {
            // spec: installer/SPEC.md §What init seeds — create-once and keyed on no reader, so it is planned wherever the tree lacks it
            let src = crate::walk::child(kit_payload, "templates/msg-patterns.list");
            let dest = format!("{}/msg-patterns.list", super::gates_dir().map_err(|r| r.message)?);
            if src.is_file() && !root.is_some_and(|r| r.join(&dest).is_file()) {
                out.push(Seeded::Plan(src.to_string_lossy().into_owned(), dest));
            }
        }
        // spec: installer/SPEC.md §What init seeds — each evidence seed is keyed on a registered
        // member requiring its path; the plan over the empty tree names both
        "evidence-kit" => {
            let seeds = [
                (
                    // consumer-value-exempt: the layout init writes a new tree against (installer/SPEC.md §What init seeds)
                    ".workflow/validate-baseline.txt",
                    "# contract: evidence-kit/SPEC.md §Baseline manifest — held-constant validate baseline: <suite> <scenario> <status> [<slug> [reproduces-at=<rev>]]\n",
                ),
                (
                    // consumer-value-exempt: the layout init writes a new tree against (installer/SPEC.md §What init seeds)
                    ".workflow/validate-evidence.txt",
                    "# contract: evidence-manifest v2\n",
                ),
            ];
            for (rel, body) in seeds {
                if root.is_none() || (at.required)(rel) {
                    seed_absent(root, rel, body, at, &mut out)?;
                }
            }
        }
        "lifecycle-kit" => {
            seed_absent(
                root,
                STATE_FILE,
                "# contract: lifecycle-kit/SPEC.md §check-stage-evidence\n# One data line per stage-skill invocation: <iteration> <stage> <session-id> <date> <head>.\n\n---\n\n",
                at,
                &mut out,
            )?;
        }
        // spec: installer/SPEC.md §What init seeds — the block is written where a registered member
        // requires the agent file, the resolved path left empty everywhere else
        // spec: doctrine-kit/SPEC.md §install-doctrine — the block is the kit's own installer's to
        // write, and that installer is this binary's `--install-doctrine` arm, called in-process.
        "doctrine-kit" => {
            if root.is_some() && at.agent.is_empty() {
                return Ok(out);
            }
            let Some(root) = root.filter(|_| !at.dry) else {
                out.push(Seeded::Agent);
                return Ok(out);
            };
            // spec: doctrine-kit/SPEC.md §install-doctrine — the consumer root goes over as the BASE
            // and the two paths as consumer-relative spellings, because resolving them here would
            // commit this machine's absolute path into the adopter's own agent file.
            let report = crate::doctrine::install_in(root, at.agent, "doctrine-kit/DOCTRINE.md", None)
                .map_err(|e| format!("could not seed {}: {}", at.agent, e))?;
            // spec: doctrine-kit/SPEC.md §install-doctrine — findings go to stderr, the one channel
            // the install path does not discard, so a reconciliation the consumer owes is never
            // silent; the report line is the installer's own and init has its own to print.
            for f in &report.findings {
                eprintln!("install-doctrine: {}", f);
            }
            out.push(Seeded::Agent);
        }
        _ => {}
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §check-install-disposition — every fixture name below is composed from
    // this prefix rather than written out, because assertion C holds this file free of literal gate
    // names and a test corpus spelling one out is indistinguishable to it from a roster.
    const PREFIX: &str = "check";

    #[test]
    fn the_skeleton_carries_every_required_heading_at_the_defaults_in_order() {
        let heads: Vec<String> = skeleton("Q.md").lines().filter(|l| l.starts_with("## ")).map(String::from).collect();
        assert_eq!(
            heads,
            [
                "## Iteration: —",
                "## New Features",
                "## Technical Debt",
                "## Deferred",
                "## Done",
                "## Lessons Learned"
            ]
        );
    }

    // spec: gate-sdk/SPEC.md §The install disposition — the declaration is read off the gate's own
    // header, first line wins, and a header that declares none reads empty rather than defaulting.
    #[test]
    fn the_disposition_is_read_off_the_gates_own_header() {
        let dir = crate::scratch::temp(format!("cw-recipe-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("checks")).expect("cannot make the scratch tree");
        let write = |name: &str, body: &str| {
            std::fs::write(dir.join("checks").join(name), body).expect("cannot write a scratch gate")
        };
        let zero = format!("{}-a.gate", PREFIX);
        let surface = format!("{}-b.sh", PREFIX);
        let bare = format!("{}-c.gate", PREFIX);
        write(&zero, "# install: zero-config\n# graph: dir=in\n");
        write(&surface, "# install: needs-surface — a glossary\n");
        write(&bare, "# graph: dir=in\n");
        write("notes.md", "# install: zero-config\n");
        assert_eq!(
            install_disposition(&dir.join("checks").join(&zero)),
            "zero-config"
        );
        assert_eq!(install_disposition(&dir.join("checks").join(&bare)), "");
        assert_eq!(gates(&dir, "starter"), vec![format!("{}-a", PREFIX)]);
        assert!(gates(&dir.join("nowhere"), "starter").is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §What init seeds — the queue is keyed on its readers: a requiring
    // member seeds and is named, a dropped or redirected one seeds nothing, lifecycle-kit's arm
    // seeds with no member, a fallback stands in for a template, and any spelling compares
    #[test]
    fn the_queue_is_seeded_where_a_reader_requires_it() {
        let dir = crate::scratch::temp(format!("cw-queue-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("queue-kit/templates")).expect("cannot make the tree");
        std::fs::create_dir_all(dir.join("queue-kit/checks")).expect("cannot make the tree");
        std::fs::write(dir.join("queue-kit/templates/TASK-QUEUE.md"), "# q\n")
            .expect("cannot write the scratch template");
        std::fs::write(
            dir.join(format!("queue-kit/checks/{}-q.gate", PREFIX)),
            "# graph: couples=knob:QUEUE_KIT_QUEUE_FILE\n# requires: knob:QUEUE_KIT_QUEUE_FILE\n",
        )
        .expect("cannot write the scratch declaration");
        let v = |s: &[&str]| s.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        let q = format!("{}-q", PREFIX);
        let elsewhere = |_: &str| Some("ELSEWHERE.md".to_string());
        assert_eq!(queue_source(&dir, &v(&["gate-sdk"]), &[], &at_default), None);
        assert_eq!(queue_source(&dir, &v(&["gate-sdk", "canon-kit"]), std::slice::from_ref(&q), &at_default), None);
        assert_eq!(queue_source(&dir, &v(&["queue-kit"]), &v(&["reader-other"]), &at_default), None);
        assert_eq!(queue_source(&dir, &v(&["queue-kit"]), std::slice::from_ref(&q), &elsewhere), None);
        let (src, reader) = queue_source(&dir, &v(&["queue-kit"]), std::slice::from_ref(&q), &at_default)
            .expect("a requiring member seeded nothing");
        assert!(src.ends_with("queue-kit/templates/TASK-QUEUE.md"));
        assert_eq!(reader, q);
        for spelt in ["./TASK-QUEUE.md", ".//TASK-QUEUE.md", "TASK-QUEUE.md/"] {
            let other = |_: &str| Some(spelt.to_string());
            assert!(
                queue_source(&dir, &v(&["queue-kit"]), std::slice::from_ref(&q), &other).is_some(),
                "the queue spelt {} seeded nothing",
                spelt
            );
        }
        assert_eq!(
            queue_source(&dir, &v(&["gate-sdk", "lifecycle-kit"]), &[], &at_default),
            Some(("-".to_string(), "lifecycle-kit".to_string()))
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §What init seeds — each create-once seed is keyed on a registered
    // member requiring its path: evidence-kit's two seeds land apart, the doctrine block is
    // withheld where no member requires the agent file, and the unkeyed state file lands regardless
    #[test]
    fn a_seed_is_written_only_where_a_registered_member_requires_it() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-required-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("evidence-kit/checks")).expect("cannot make the tree");
        std::fs::create_dir_all(dir.join("tree")).expect("cannot make the tree");
        std::fs::write(
            dir.join(format!("evidence-kit/checks/{}-m.gate", PREFIX)),
            "# graph: couples=knob:EVIDENCE_KIT_MANIFEST_FILE\n# requires: knob:EVIDENCE_KIT_MANIFEST_FILE\n",
        )
        .expect("cannot write the scratch declaration");
        let kits = ["evidence-kit".to_string()];
        let m = format!("{}-m", PREFIX);
        let manifest = at_default("EVIDENCE_KIT_MANIFEST_FILE").expect("the manifest knob has a default");
        let baseline = at_default("EVIDENCE_KIT_BASELINE_FILE").expect("the baseline knob has a default");
        assert_eq!(reader(&dir, &kits, std::slice::from_ref(&m), &at_default, &manifest), Some(m.clone()));
        assert_eq!(reader(&dir, &kits, std::slice::from_ref(&m), &at_default, &baseline), None);
        assert_eq!(reader(&dir, &kits, &[], &at_default, &manifest), None);
        let required = |p: &str| reader(&dir, &kits, std::slice::from_ref(&m), &at_default, p).is_some();
        let at = At { dry: false, declined: &[], agent: "", required: &required };
        let tree = dir.join("tree");
        let seeded = seed("evidence-kit", &dir.join("evidence-kit"), &tree, &at).expect("the seed refused");
        assert!(matches!(seeded.as_slice(), [Seeded::Path(p)] if *p == manifest));
        assert!(tree.join(&manifest).is_file());
        assert!(!tree.join(&baseline).exists());
        assert!(seed("doctrine-kit", &dir.join("doctrine-kit"), &tree, &at).expect("the arm refused").is_empty());
        let state = seed("lifecycle-kit", &dir.join("lifecycle-kit"), &tree, &at).expect("the seed refused");
        assert!(matches!(state.as_slice(), [Seeded::Path(p)] if p == STATE_FILE));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §Selecting kits and gates — a declined seed is reported only where
    // absent and written nowhere; one already on disk is left alone and reported by no line
    #[test]
    fn a_declined_seed_is_reported_only_where_absent() {
        let dir = crate::scratch::temp(format!("cw-declined-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("cannot make the tree");
        std::fs::write(dir.join("present.md"), "mine\n").expect("cannot write the scratch seed");
        let declined = ["present.md".to_string(), "absent.md".to_string()];
        let at = At { dry: false, declined: &declined, agent: "CLAUDE.md", required: &|_| true };
        let mut out = Vec::new();
        for rel in ["present.md", "absent.md"] {
            seed_absent(Some(&dir), rel, "seed\n", &at, &mut out).expect("the seed refused");
        }
        assert!(matches!(out.as_slice(), [Seeded::Declined(p)] if p == "absent.md"));
        assert!(!dir.join("absent.md").exists());
        assert_eq!(std::fs::read_to_string(dir.join("present.md")).ok().as_deref(), Some("mine\n"));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §The personal install — the process-record test reads the kit alone:
    // a workflow-directory seed or the queue template marks the kit, and a kit seeding elsewhere or
    // reading the queue it does not ship passes
    #[test]
    fn a_process_record_is_a_workflow_seed_or_the_queue_template() {
        let dir = crate::scratch::temp(format!("cw-process-record-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        for kit in ["gate-sdk", "canon-kit", "lifecycle-kit", "evidence-kit", "doctrine-kit"] {
            std::fs::create_dir_all(dir.join(kit)).expect("cannot make the tree");
        }
        std::fs::create_dir_all(dir.join("queue-kit/templates")).expect("cannot make the tree");
        std::fs::write(dir.join("queue-kit/templates/TASK-QUEUE.md"), "# q\n").expect("cannot write the template");
        let record = |kit: &str| process_record(kit, &dir.join(kit));
        assert_eq!(record("lifecycle-kit"), Some(STATE_FILE.to_string()));
        assert!(record("evidence-kit").is_some_and(|p| crate::walk::under(WORKFLOW_DIR, &p)));
        assert_eq!(record("queue-kit"), Some("queue-kit/templates/TASK-QUEUE.md".to_string()));
        for kit in ["gate-sdk", "canon-kit", "doctrine-kit"] {
            assert_eq!(record(kit), None, "{} was read as committing a process record", kit);
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
