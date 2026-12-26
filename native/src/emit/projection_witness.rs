// spec: gate-sdk/SPEC.md §projection-witness — the differential witness of a projection's declared
// trigger: perturb a history-bearing tracked-tree scratch outside each declaring gate's trigger set
// and red where the gate goes red, reporting a coupled file whose edit moves nothing
use crate::emit::csmoke;
use crate::exit;
use crate::proc;
use crate::programs;
use crate::registry;
use crate::walk;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

pub const KNOBS: &[&str] = &["GATE_SDK_GATES_DIR", "GATE_SDK_KIT_DIRS", "GATE_SDK_NATIVE_BIN"];

const NAME: &str = "projection-witness";
const USAGE: &str = "usage: --projection-witness";
const MARK: &str = "projection-witness";

struct Member {
    name: String,
    everything: bool,
    globs: Vec<String>,
}

impl Member {
    fn triggers(&self, path: &str) -> bool {
        self.everything || self.globs.iter().any(|g| registry::couple_matches(path, g))
    }
}

// spec: gate-sdk/SPEC.md §projection-witness — one member's verdict in the scratch: green, and the
// first non-blank line it printed
type Verdict = Result<(bool, String), String>;

// spec: gate-sdk/SPEC.md §projection-witness — the gate spawn, which every worker calls at once
type Gate<'a> = &'a (dyn Fn(&Path, &str) -> Verdict + Sync);

#[derive(Debug, Default, PartialEq)]
struct Report {
    classes: usize,
    perturbations: usize,
    findings: Vec<String>,
    inert: Vec<String>,
}

pub fn run(args: &[String]) -> i32 {
    if let Some(a) = args.first() {
        eprintln!("{}: unknown option: {}; {}", NAME, a, USAGE);
        return exit::USAGE;
    }
    let outcome = workers(crate::runner::jobs_named()).and_then(|jobs| {
        let members = members()?;
        if members.is_empty() {
            return Ok(None);
        }
        let exe = crate::proc::self_image()
            .map_err(|e| format!("cannot locate the running binary: {}", e))?
            .display()
            .to_string();
        let bin = walk::knob_scalar("GATE_SDK_NATIVE_BIN")?;
        let place = |root: &Path| -> Result<(), String> {
            let r = root.display().to_string();
            let placed = walk::abs_against(&r, &bin);
            if walk::under(&r, &placed) {
                csmoke::place_artifact(&exe, &placed)?;
            }
            Ok(())
        };
        let gate = |dir: &Path, name: &str| spawn_gate(&exe, dir, name);
        witness_in(&members, Path::new("."), jobs, &place, &gate).map(|r| Some((members.len(), r)))
    });
    match outcome {
        Err(e) => {
            println!("WITNESS: FAIL(env) {}", e);
            exit::FAIL_ENV
        }
        Ok(None) => {
            println!(
                "PROJECTION-WITNESS: clean (0 projections; no registered gate declares '{}')",
                registry::PROJECTION
            );
            0
        }
        Ok(Some((n, r))) => {
            for l in &r.inert {
                println!("{}", l);
            }
            if !r.findings.is_empty() {
                for f in &r.findings {
                    println!("{}", f);
                }
                println!("  help: a projection read a path its gate's trigger does not declare, so the hook");
                println!("        never re-runs the gate when that path changes; add the path to the gate's");
                println!("        couples= (and trigger= where it has one), then regenerate the hooks");
                println!("        (gate-sdk/SPEC.md §projection-witness).");
                return 1;
            }
            println!(
                "PROJECTION-WITNESS: clean ({} projection(s), {} class(es), {} perturbation(s), {} coupled but inert; no gate went red outside its declared trigger)",
                n,
                r.classes,
                r.perturbations,
                r.inert.len()
            );
            0
        }
    }
}

// spec: gate-sdk/SPEC.md §projection-witness — one worker where the environment names no count, and a
// refusal where it names an unusable one
fn workers(named: Option<Result<usize, String>>) -> Result<usize, String> {
    named.unwrap_or(Ok(1)).map_err(|v| {
        format!("GATE_SDK_JOBS is '{}', no positive whole number; set the count of workers, or unset it for one", v)
    })
}

// spec: gate-sdk/SPEC.md §projection-witness — the members and their expanded trigger sets, the one
// `run-gates --for` computes: the effective field kit-expanded, then the derived couples
fn members() -> Result<Vec<Member>, String> {
    let gates_dir = crate::knobs::gates_dir();
    let kit_roots = walk::kit_roots()?;
    let resolve_dirs = registry::resolve_dirs(&gates_dir, &kit_roots);
    let mut out: Vec<Member> = Vec::new();
    for d in crate::gates::projection_roster::declaring_gates().map_err(|e| e.message)? {
        let src = registry::resolve(&d.name, &resolve_dirs)
            .ok_or_else(|| format!("cannot resolve {}", d.name))?;
        let body = std::fs::read_to_string(&src).map_err(|e| format!("cannot read {}: {}", src, e))?;
        let fields = registry::manifest_line(&body).map(registry::manifest_fields).unwrap_or_default();
        let trigger = registry::expand_couples(&registry::effective_trigger(&fields), &kit_roots)
            .map_err(|e| format!("cannot expand {}'s trigger: {}", d.name, e))?;
        let mut globs: Vec<String> = trigger.split(',').filter(|g| !g.is_empty()).map(String::from).collect();
        globs.extend(registry::derived_couples(&d.name, &resolve_dirs)?);
        out.push(Member {
            everything: trigger == "*",
            name: d.name,
            globs,
        });
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §projection-witness — a member spawned by name, the arm's own executable
// in the scratch, its locator blanked and its project designation stripped so it reads the
// scratch's own root, never one this process inherited
fn spawn_gate(exe: &str, dir: &Path, name: &str) -> Verdict {
    let done = proc::run_merged_scrubbed(
        &programs::CHECKWRIGHT_GATES.at(exe.to_string()),
        &[name],
        &[("GATE_SDK_ROOT".to_string(), String::new())],
        dir,
        &proc::sandbox_locators(),
    )?;
    let text = String::from_utf8_lossy(done.output()).into_owned();
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
    Ok((done.succeeded(), first))
}

// spec: gate-sdk/SPEC.md §projection-witness — a class is the tracked set's (first path segment,
// extension) pair, its members in byte order
fn classes(files: &[String]) -> BTreeMap<(String, String), Vec<String>> {
    let mut out: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for f in files {
        let seg = f.split_once('/').map(|(s, _)| s).unwrap_or("").to_string();
        let base = f.rsplit('/').next().unwrap_or(f);
        let ext = base.rsplit_once('.').map(|(_, e)| e).unwrap_or("").to_string();
        out.entry((seg, ext)).or_default().push(f.clone());
    }
    for v in out.values_mut() {
        v.sort();
    }
    out
}

fn created_path(seg: &str, ext: &str) -> String {
    let leaf = if ext.is_empty() {
        format!(".{}", MARK)
    } else {
        format!(".{}.{}", MARK, ext)
    };
    if seg.is_empty() {
        leaf
    } else {
        format!("{}/{}", seg, leaf)
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let d = dir.display().to_string();
    let mut argv: Vec<&str> = vec!["-C", &d];
    argv.extend_from_slice(args);
    let done = proc::run(&programs::GIT, &argv)?;
    if let Some(r) = done.failure_report() {
        return Err(format!("git {} failed in the scratch — {}", args.join(" "), r));
    }
    Ok(done.stdout().unwrap_or(&[]).to_vec())
}

// spec: gate-sdk/SPEC.md §projection-witness — the edit appends one line and the file's bytes are
// restored after, which is the whole reset for a path that is only edited
fn edit(dir: &Path, path: &str, gate: &dyn Fn(&Path) -> Verdict) -> Verdict {
    let p = dir.join(path);
    let before = std::fs::read(&p).map_err(|e| format!("cannot read {}: {}", path, e))?;
    let mut after = before.clone();
    if !after.is_empty() && !after.ends_with(b"\n") {
        after.push(b'\n');
    }
    after.extend_from_slice(format!("{}\n", MARK).as_bytes());
    std::fs::write(&p, &after).map_err(|e| format!("cannot write {}: {}", path, e))?;
    let verdict = gate(dir);
    std::fs::write(&p, &before).map_err(|e| format!("cannot restore {}: {}", path, e))?;
    verdict
}

// spec: gate-sdk/SPEC.md §projection-witness — the create stages a new file, and is reset by
// unstaging and removing it
fn create(dir: &Path, path: &str, gate: &dyn Fn(&Path) -> Verdict) -> Verdict {
    let p = dir.join(path);
    std::fs::write(&p, format!("{}\n", MARK)).map_err(|e| format!("cannot write {}: {}", path, e))?;
    git(dir, &["add", "--", path])?;
    let verdict = gate(dir);
    git(dir, &["rm", "-q", "--cached", "--", path])?;
    std::fs::remove_file(&p).map_err(|e| format!("cannot remove {}: {}", path, e))?;
    verdict
}

fn regular(dir: &Path, path: &str) -> bool {
    std::fs::symlink_metadata(dir.join(path))
        .map(|m| m.is_file())
        .unwrap_or(false)
}

// spec: gate-sdk/SPEC.md §projection-witness — `count` jobs over one thread per scratch, the results in
// job order whichever ended first; a fault stops every further job, and the first in job order is
// the run's
fn spread<T: Send>(
    dirs: &[PathBuf],
    count: usize,
    job: &(dyn Fn(&Path, usize, &AtomicBool) -> Result<T, String> + Sync),
) -> Result<Vec<T>, String> {
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let slots: Vec<Mutex<Option<Result<T, String>>>> = (0..count).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for dir in dirs {
            let (next, stop, slots) = (&next, &stop, &slots);
            s.spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(slot) = slots.get(i) else { return };
                    let done = job(dir, i, stop);
                    if done.is_err() {
                        stop.store(true, Ordering::SeqCst);
                    }
                    *slot.lock().expect("a witness slot is poisoned") = Some(done);
                }
            });
        }
    });
    let done: Vec<T> = slots
        .into_iter()
        .filter_map(|m| m.into_inner().expect("a witness slot is poisoned"))
        .collect::<Result<_, _>>()?;
    if done.len() != count {
        return Err(format!("the workers returned {} result(s) of {}", done.len(), count));
    }
    Ok(done)
}

// spec: gate-sdk/SPEC.md §projection-witness — the witness over one source tree: a scratch per
// worker, each member's baseline, then the units, one member with one class each
fn witness_in(
    members: &[Member],
    source: &Path,
    jobs: usize,
    place: &dyn Fn(&Path) -> Result<(), String>,
    gate: Gate,
) -> Result<Report, String> {
    let base = crate::gates::fence_run::scratch_base()?;
    let mut guards = Vec::new();
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut scratch = || -> Result<PathBuf, String> {
        let guard = csmoke::tracked_history_scratch(source, &base, &format!("{}-{}", NAME, guards.len()))?;
        let dir = guard.dir.clone().ok_or("the scratch was not created")?;
        guards.push(guard);
        place(&dir)?;
        Ok(dir)
    };
    dirs.push(scratch()?);
    let listed = git(&dirs[0], &["ls-files", "-z"])?;
    let files = crate::listing::decode(&listed).map_err(|e| e.text())?;
    let classes = classes(&files);
    let units: Vec<(&Member, &str, &str, &[String])> = members
        .iter()
        .flat_map(|m| classes.iter().map(move |((seg, ext), paths)| (m, seg.as_str(), ext.as_str(), paths.as_slice())))
        .collect();
    while dirs.len() < jobs.min(units.len()) {
        dirs.push(scratch()?);
    }
    spread(&dirs, members.len(), &|dir, i, _| {
        let (green, first) = gate(dir, &members[i].name)?;
        if !green {
            return Err(format!(
                "{} is red at baseline in the scratch, so nothing can be witnessed: {}",
                members[i].name, first
            ));
        }
        Ok(())
    })?;
    let found = spread(&dirs, units.len(), &|dir, i, stop| {
        let (m, seg, ext, paths) = units[i];
        perturb(dir, m, seg, ext, paths, stop, gate)
    })?;
    let mut r = Report {
        classes: classes.len(),
        ..Report::default()
    };
    for f in found {
        r.perturbations += f.perturbations;
        r.findings.extend(f.findings);
        r.inert.extend(f.inert);
    }
    Ok(r)
}

// spec: gate-sdk/SPEC.md §projection-witness — one unit: its out-of-trigger edit and create, then its
// in-trigger edit, a fault elsewhere ending it at the gate it is running
fn perturb(
    dir: &Path,
    m: &Member,
    seg: &str,
    ext: &str,
    paths: &[String],
    stop: &AtomicBool,
    gate: Gate,
) -> Result<Report, String> {
    let run = |d: &Path| gate(d, &m.name);
    let mut r = Report::default();
    if let Some(p) = paths.iter().find(|p| !m.triggers(p) && regular(dir, p)) {
        r.perturbations += 1;
        let (green, first) = edit(dir, p, &run)?;
        if !green {
            r.findings.push(finding(&m.name, "an edit", p, &first));
        }
    }
    let created = created_path(seg, ext);
    if !stop.load(Ordering::SeqCst) && !m.triggers(&created) && !dir.join(&created).exists() {
        r.perturbations += 1;
        let (green, first) = create(dir, &created, &run)?;
        if !green {
            r.findings.push(finding(&m.name, "a create", &created, &first));
        }
    }
    // spec: gate-sdk/SPEC.md §projection-witness — the positive direction is a report: a
    // coupled file whose edit leaves the gate green is sanctioned over-approximation
    if let Some(p) = paths.iter().find(|p| m.triggers(p) && regular(dir, p)).filter(|_| !stop.load(Ordering::SeqCst)) {
        r.perturbations += 1;
        if edit(dir, p, &run)?.0 {
            r.inert.push(format!("coupled but inert: {} {}", m.name, p));
        }
    }
    Ok(r)
}

fn finding(gate: &str, what: &str, path: &str, first: &str) -> String {
    format!(
        "WITNESS: FAIL {} went red on {} of {}, outside its declared trigger: {}",
        gate, what, path, first
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §projection-witness — the class key is the first segment and the
    // extension, a root file's segment empty, and members sort byte-wise
    #[test]
    fn the_tracked_set_groups_by_segment_and_extension() {
        let files: Vec<String> = ["docs/b.md", "docs/a.md", "CLAUDE.md", "docs/x.html", "Makefile"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let c = classes(&files);
        assert_eq!(c[&("docs".to_string(), "md".to_string())], vec!["docs/a.md", "docs/b.md"]);
        assert_eq!(c[&(String::new(), "md".to_string())], vec!["CLAUDE.md"]);
        assert_eq!(c[&(String::new(), String::new())], vec!["Makefile"]);
        assert_eq!(created_path("docs", "md"), "docs/.projection-witness.md");
        assert_eq!(created_path("", ""), ".projection-witness");
    }

    // spec: gate-sdk/SPEC.md §projection-witness — a member spawned in the scratch never inherits
    // the invoker's project designation
    #[cfg(unix)]
    #[test]
    fn a_spawned_member_never_inherits_the_project_designation() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("cw-witness-designation-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let stub = proc::designation_echo(&d);
        knobs.set(walk::PROJECT_VAR, &d.display().to_string());
        let seen = spawn_gate(&stub, &d, "check-any");
        knobs.remove(walk::PROJECT_VAR);
        assert_eq!(seen, Ok((true, "unset".to_string())), "the spawned member saw the invoker's project designation");
    }

    fn sh_git(dir: &Path, args: &[&str]) {
        let d = dir.display().to_string();
        let mut argv: Vec<&str> = vec!["-C", &d, "-c", "user.email=t@example.invalid", "-c", "user.name=t"];
        argv.extend_from_slice(args);
        let done = proc::run(&programs::GIT, &argv).expect("git runs");
        assert!(done.failure_report().is_none(), "git {:?} failed", args);
    }

    const SEED: &[(&str, &str)] = &[
        ("in/source.txt", "alpha\n"),
        ("out/proj.txt", "alpha\n"),
        ("docs/a.md", "alpha\n"),
        ("docs/a.html", "alpha\n"),
        ("notes.md", "alpha\n"),
    ];

    fn toy_tree(label: &str) -> crate::scratch::Scratch {
        let tree = crate::scratch::temp(format!("projection-witness-{}.{}", label, std::process::id()));
        let _ = std::fs::remove_dir_all(&tree);
        for (path, text) in SEED {
            let p = tree.join(path);
            std::fs::create_dir_all(p.parent().expect("a parent")).expect("mkdir");
            std::fs::write(p, text).expect("write");
        }
        sh_git(&tree, &["init", "-q"]);
        sh_git(&tree, &["add", "-A"]);
        sh_git(&tree, &["commit", "-q", "-m", "seed"]);
        tree
    }

    // spec: gate-sdk/SPEC.md §projection-witness — a toy member is stale where a file it reads moved
    // off the seed; the first two each read a file outside their trigger
    fn toy_members() -> Vec<Member> {
        [("check-toy-fresh", "out/*"), ("check-page-fresh", "docs/*"), ("check-note-fresh", "notes.md")]
            .iter()
            .map(|(name, glob)| Member {
                name: name.to_string(),
                everything: false,
                globs: vec![glob.to_string()],
            })
            .collect()
    }

    fn toy_gate(dir: &Path, name: &str) -> Verdict {
        let reads: &[&str] = match name {
            "check-toy-fresh" => &["in/source.txt", "out/proj.txt"],
            "check-page-fresh" => &["docs/a.md", "notes.md"],
            _ => &["notes.md"],
        };
        for r in reads {
            if std::fs::read(dir.join(r)).map_err(|e| e.to_string())? != b"alpha\n" {
                return Ok((false, format!("{}: {} moved", name, r)));
            }
        }
        Ok((true, String::new()))
    }

    // spec: gate-sdk/SPEC.md §projection-witness — witnessed on a known defect: a toy projection
    // whose emitter reads `in/source.txt` while its declared trigger is `out/*` reds naming that
    // file, the create beside it stays green, and its own output is live rather than inert
    #[test]
    fn a_projection_reading_an_undeclared_file_is_a_finding() {
        let _knobs = crate::knobenv::lock();
        let tree = toy_tree("defect");
        let r = witness_in(&toy_members()[..1], &tree, 1, &|_| Ok(()), &toy_gate).expect("the witness runs");
        let _ = std::fs::remove_dir_all(&tree);
        assert_eq!(r.findings.len(), 1, "{:?}", r.findings);
        assert!(r.findings[0].contains("an edit of in/source.txt"), "{}", r.findings[0]);
        assert!(r.inert.is_empty(), "{:?}", r.inert);
        assert_eq!(r.classes, 5);
    }

    // spec: gate-sdk/SPEC.md §projection-witness — the whole report is equal at one worker, at three
    // and at more than there are units, though the first finding is the slowest; no scratch runs a
    // gate beside another, and none holds a second perturbation
    #[test]
    fn the_count_of_workers_changes_no_line_of_the_report() {
        let _knobs = crate::knobenv::lock();
        let tree = toy_tree("count");
        let members = toy_members();
        let mut reports = Vec::new();
        for (jobs, scratches) in [(1, 1), (3, 3), (1000, 15)] {
            let busy: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
            let placed = std::cell::RefCell::new(Vec::new());
            let calls = AtomicUsize::new(0);
            let gate = |dir: &Path, name: &str| -> Verdict {
                calls.fetch_add(1, Ordering::SeqCst);
                {
                    let mut b = busy.lock().expect("lock");
                    if b.iter().any(|d| d == dir) {
                        return Err(format!("two gates at once in {}", dir.display()));
                    }
                    b.push(dir.to_path_buf());
                }
                let status = git(dir, &["status", "--porcelain", "-uall", "-z"])?;
                let moved = crate::listing::status_shown(&status).len();
                let verdict = toy_gate(dir, name);
                if name == "check-toy-fresh" && verdict.as_ref().is_ok_and(|v| !v.0) {
                    std::thread::sleep(std::time::Duration::from_millis(150));
                }
                busy.lock().expect("lock").retain(|d| d != dir);
                if moved > 1 {
                    return Err(format!("{} perturbations at once in {}", moved, dir.display()));
                }
                verdict
            };
            let place = |dir: &Path| -> Result<(), String> {
                assert_eq!(calls.load(Ordering::SeqCst), 0, "a scratch was built after a gate ran");
                placed.borrow_mut().push(dir.to_path_buf());
                Ok(())
            };
            let r = witness_in(&members, &tree, jobs, &place, &gate).expect("the witness runs");
            assert_eq!(placed.borrow().len(), scratches, "{} worker(s)", jobs);
            assert!(placed.borrow().iter().all(|d| !d.exists()), "a scratch outlived the run");
            assert_eq!(calls.load(Ordering::SeqCst), members.len() + r.perturbations);
            reports.push(r);
        }
        let _ = std::fs::remove_dir_all(&tree);
        assert_eq!(reports[0], reports[1]);
        assert_eq!(reports[0], reports[2]);
        let r = &reports[0];
        assert_eq!(r.findings.len(), 2, "{:?}", r.findings);
        assert!(r.findings[0].contains("check-toy-fresh went red on an edit of in/source.txt"), "{}", r.findings[0]);
        assert!(r.findings[1].contains("check-page-fresh went red on an edit of notes.md"), "{}", r.findings[1]);
        assert_eq!(r.inert, vec!["coupled but inert: check-page-fresh docs/a.html"]);
    }

    // spec: gate-sdk/SPEC.md §projection-witness — a projection stale at baseline and a gate that
    // fails to spawn each end the run at every count, with no scratch left and no further unit taken
    #[test]
    fn a_fault_ends_the_run_at_every_count_and_leaves_no_scratch() {
        let _knobs = crate::knobenv::lock();
        let tree = toy_tree("fault");
        let members = toy_members();
        std::fs::write(tree.join("docs/a.md"), "stale\n").expect("write");
        let mut faults = Vec::new();
        for stale in [true, false] {
            for jobs in [1, 3] {
                let placed = std::cell::RefCell::new(Vec::new());
                let calls = AtomicUsize::new(0);
                let gate = |dir: &Path, name: &str| -> Verdict {
                    let nth = calls.fetch_add(1, Ordering::SeqCst);
                    if stale {
                        return toy_gate(dir, name);
                    }
                    if nth == members.len() {
                        return Err("the gate did not spawn".to_string());
                    }
                    Ok((true, String::new()))
                };
                let place = |dir: &Path| -> Result<(), String> {
                    placed.borrow_mut().push(dir.to_path_buf());
                    Ok(())
                };
                faults.push(witness_in(&members, &tree, jobs, &place, &gate).expect_err("the run ends"));
                assert_eq!(placed.borrow().len(), jobs);
                assert!(placed.borrow().iter().all(|d| !d.exists()), "a scratch outlived the run");
                if jobs == 1 {
                    assert_eq!(calls.load(Ordering::SeqCst), if stale { 2 } else { members.len() + 1 });
                }
            }
        }
        let _ = std::fs::remove_dir_all(&tree);
        assert_eq!(faults[0], faults[1]);
        assert!(faults[0].starts_with("check-page-fresh is red at baseline"), "{}", faults[0]);
        assert_eq!(faults[2..], ["the gate did not spawn", "the gate did not spawn"]);
    }

    // spec: gate-sdk/SPEC.md §projection-witness — unset and empty are one worker, and an unusable
    // count refuses where the battery falls back
    #[test]
    fn an_unusable_count_refuses_and_an_absent_one_is_one_worker() {
        let knobs = crate::knobenv::lock();
        knobs.remove("GATE_SDK_JOBS");
        assert_eq!(workers(crate::runner::jobs_named()), Ok(1));
        for (value, count) in [("", 1), ("4", 4)] {
            knobs.set("GATE_SDK_JOBS", value);
            assert_eq!(workers(crate::runner::jobs_named()), Ok(count), "'{}'", value);
        }
        for value in ["0", "-1", "x", "1.5"] {
            knobs.set("GATE_SDK_JOBS", value);
            let refused = workers(crate::runner::jobs_named()).expect_err("an unusable count");
            assert!(refused.contains(&format!("GATE_SDK_JOBS is '{}'", value)), "{}", refused);
            assert_eq!(run(&[]), exit::FAIL_ENV);
        }
        knobs.remove("GATE_SDK_JOBS");
    }
}
