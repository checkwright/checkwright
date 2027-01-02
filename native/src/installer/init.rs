// spec: installer/SPEC.md §init — vendors the selected profile's kit source out of the package
// payload into the consumer's repository and commits it, so what governs their tree afterwards is
// committed, auditable source rather than something resolved at their build time.
use crate::programs;
use super::selection::{self, Selection};
use super::{lock, payload_recipe, personal, profile, recipe, refuse, workflow, Package, Refusal, AGENT_KNOB, QUEUE_FILE, WORKFLOW_DIR};
use crate::emit::unregistered_report::{measure, measured_reason};
use crate::{exit, install, sha256, toolfloor};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

const COMMIT_FAILED: &str =
    "the commit failed — the files are staged; commit them yourself to finish the install";

fn failed(kits: &[String]) -> super::Failed<'_> {
    super::Failed {
        plain: COMMIT_FAILED,
        staged: "the files are staged",
        judged: "this install vendored",
        valve: " — or pass --no-commit to make the commit yourself",
        kits,
    }
}

pub(super) struct Flags {
    profile: String,
    dry: bool,
    force: bool,
    commit: bool,
    personal: bool,
    // spec: installer/SPEC.md §Payload recipes — absent when neither `--recipe` nor `--no-recipe`
    // was passed, which is what re-applies the recorded set
    recipes: Option<Vec<String>>,
    // spec: installer/SPEC.md §Selecting kits and gates — absent when no selection flag was
    // passed, which is what re-applies the recorded selection
    selection: Option<Selection>,
    // spec: installer/SPEC.md §Selecting kits and gates — `--replace-selection` or `--no-selection`,
    // under which the run's selection replaces the recorded one whole instead of refusing a drop
    replace: bool,
    // spec: installer/SPEC.md §The doctrine installs — the mode passed, by its manifest name
    doctrine: Option<&'static str>,
    // spec: installer/SPEC.md §The binary mode — absent when `--binary` was not passed, which is
    // what re-applies the recorded mode
    binary: Option<String>,
    // spec: installer/SPEC.md §The libc preference — absent when `--libc` was not passed, which is
    // what re-applies the recorded preference
    libc: Option<String>,
    // spec: installer/SPEC.md §The doctrine installs — the first flag passed that the mode refuses
    // beside it, read whether the mode was passed or read off the manifest
    beside: Option<String>,
}

pub(super) const USAGE: &str = "usage: checkwright init [--profile <name>] [--doctrine-only] [--doctrine-reference] [--recipe <name>]... [--no-recipe] [--with-kit <kit>]... [--without-kit <kit>]... [--with-gate <gate>]... [--without-gate <gate>]... [--without-seed <path>]... [--no-selection] [--replace-selection] [--binary <mode>] [--libc <pref>] [--dry-run] [--force] [--no-commit] [--personal] [--user <arm>] [--project <dir>]";

fn help(pkg: Option<&Package>) {
    println!("{}\n", USAGE);
    println!("Vendors pinned kit source into this repository and commits it.");
    println!("Nothing is fetched: the source comes from this package.");
    println!("--user <arm> installs one session-hook arm for this user instead; see 'checkwright init --user --help'.");
    println!("--project <dir> places this clone's git hooks for the project in that directory instead; see 'checkwright init --project --help'.");
    println!("--doctrine-only vendors doctrine-kit alone and stages it, committing nothing.");
    println!("--doctrine-reference writes the doctrine block alone, linking the doctrine at this package's commit, and stages it.\n");
    let names = match pkg {
        Some(p) => profile::names(&p.root).join(" "),
        None => String::new(),
    };
    println!("profiles: {} ", names);
    if let Some(p) = pkg {
        println!("payload recipes: {} ", payload_recipe::available(&p.root).join(" "));
        println!("kits: {} ", profile::payload_kits(&p.root).join(" "));
    }
}

pub(super) fn parse(args: &[String], pkg: Option<&Package>) -> Result<Option<Flags>, Refusal> {
    let mut f = Flags {
        profile: String::new(),
        dry: false,
        force: false,
        commit: true,
        personal: false,
        recipes: None,
        selection: None,
        replace: false,
        doctrine: None,
        binary: None,
        libc: None,
        beside: None,
    };
    let mut cleared = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let head = a.split('=').next().unwrap_or(a);
        if f.beside.is_none() && BESIDE_MODE.contains(&head) {
            f.beside = Some(head.to_string());
        }
        // spec: installer/SPEC.md §Selecting kits and gates — the five operand flags, each
        // repeatable and each in both spellings
        let operand = [
            ("--with-kit", 0usize),
            ("--without-kit", 1),
            ("--with-gate", 2),
            ("--without-gate", 3),
            ("--without-seed", 4),
        ]
        .into_iter()
        .find_map(|(flag, slot)| {
            if a == flag {
                Some((slot, args.get(i + 1).cloned().unwrap_or_default(), 2))
            } else {
                a.strip_prefix(flag).and_then(|r| r.strip_prefix('=')).map(|v| (slot, v.to_string(), 1))
            }
        });
        if let Some((slot, name, width)) = operand {
            let s = f.selection.get_or_insert_with(Selection::default);
            [&mut s.with_kits, &mut s.without_kits, &mut s.with_gates, &mut s.without_gates, &mut s.without_seeds][slot]
                .push(name);
            i += width;
            continue;
        }
        match a {
            "--no-selection" => {
                cleared = true;
                i += 1;
            }
            "--replace-selection" => {
                f.replace = true;
                i += 1;
            }
            "--profile" => {
                f.profile = args.get(i + 1).cloned().unwrap_or_default();
                i += 2;
            }
            _ if a.starts_with("--profile=") => {
                f.profile = a["--profile=".len()..].to_string();
                i += 1;
            }
            "--recipe" => {
                let name = args.get(i + 1).cloned().unwrap_or_default();
                f.recipes.get_or_insert_with(Vec::new).push(name);
                i += 2;
            }
            _ if a.starts_with("--recipe=") => {
                f.recipes.get_or_insert_with(Vec::new).push(a["--recipe=".len()..].to_string());
                i += 1;
            }
            "--no-recipe" => {
                f.recipes = Some(Vec::new());
                i += 1;
            }
            "--dry-run" => {
                f.dry = true;
                i += 1;
            }
            "--force" => {
                f.force = true;
                i += 1;
            }
            "--no-commit" => {
                f.commit = false;
                i += 1;
            }
            "--personal" => {
                f.personal = true;
                i += 1;
            }
            "--doctrine-only" | "--doctrine-reference" => {
                let mode = if a == "--doctrine-only" { DOCTRINE_ONLY } else { DOCTRINE_REFERENCE };
                if f.doctrine.is_some_and(|m| m != mode) {
                    return Err(modes_beside());
                }
                f.doctrine = Some(mode);
                i += 1;
            }
            _ if a == "--binary" || a.starts_with("--binary=") => {
                let (mode, width) = match a.strip_prefix("--binary=") {
                    Some(v) => (v.to_string(), 1),
                    None => (args.get(i + 1).cloned().unwrap_or_default(), 2),
                };
                f.binary = Some(mode);
                i += width;
            }
            _ if a == "--libc" || a.starts_with("--libc=") => {
                let (pref, width) = match a.strip_prefix("--libc=") {
                    Some(v) => (v.to_string(), 1),
                    None => (args.get(i + 1).cloned().unwrap_or_default(), 2),
                };
                f.libc = Some(pref);
                i += width;
            }
            "-h" | "--help" => {
                help(pkg);
                return Ok(None);
            }
            other => return Err(refuse(format!("unknown argument: {}", other), "", exit::USAGE)),
        }
    }
    // spec: installer/SPEC.md §Selecting kits and gates — `--replace-selection` replaces the record
    // with the run's selection flags, so it needs one and never stands beside the flag that clears
    if f.replace && (cleared || f.selection.is_none()) {
        let shape = if cleared { "--replace-selection beside --no-selection" } else { "--replace-selection with no selection flag" };
        return Err(refuse(
            shape,
            "--replace-selection replaces the recorded selection with this run's selection flags; pass them beside it, or pass --no-selection alone to clear the recorded selection.",
            exit::USAGE,
        ));
    }
    // spec: installer/SPEC.md §Selecting kits and gates — `--no-selection` clears the recorded
    // selection, so it stands alone rather than beside a selection it would contradict
    if cleared {
        if f.selection.is_some() {
            return Err(refuse(
                "--no-selection beside another selection flag",
                "--no-selection clears the recorded selection; pass it alone, or pass the whole new selection without it.",
                exit::USAGE,
            ));
        }
        f.selection = Some(Selection::default());
        f.replace = true;
    }
    if f.personal && !f.commit {
        return Err(no_commit_beside_personal());
    }
    if let (Some(flag), Some(mode)) = (f.beside.as_ref(), f.doctrine) {
        return Err(refuse(
            format!("--{} beside {}", mode, flag),
            format!("the {} install is the whole selection; pass --{} alone, or a profile without it.", mode, mode),
            exit::USAGE,
        ));
    }
    Ok(Some(f))
}

// spec: installer/SPEC.md §The doctrine installs — the two modes refuse each other in one run
fn modes_beside() -> Refusal {
    refuse(
        "--doctrine-only beside --doctrine-reference",
        "the two doctrine installs refuse each other; pass one of them.",
        exit::USAGE,
    )
}

// spec: installer/SPEC.md §The doctrine installs — the flags each mode is the whole selection
// against; `--user` routes to its own parser first, which refuses the mode as any flag of `FLAGS`
const BESIDE_MODE: &[&str] = &[
    "--profile",
    "--recipe",
    "--no-recipe",
    "--with-kit",
    "--without-kit",
    "--with-gate",
    "--without-gate",
    "--without-seed",
    "--no-selection",
    "--replace-selection",
    "--personal",
    "--binary",
    "--libc",
];

// spec: installer/SPEC.md §The binary mode — `true` is `untracked`; any other name refuses at exit 2
fn binary_mode(name: &str) -> Result<bool, Refusal> {
    match name {
        "tracked" => Ok(false),
        UNTRACKED => Ok(true),
        _ => Err(refuse(
            format!("--binary takes tracked or untracked, not '{}'", name),
            "pass --binary tracked to commit the gate binary, or --binary untracked to keep it out of git.",
            exit::USAGE,
        )),
    }
}

// spec: installer/SPEC.md §The libc preference — `true` is `musl`; any other value refuses at exit 2
fn libc_pref(value: &str) -> Result<bool, Refusal> {
    match value {
        "auto" => Ok(false),
        lock::MUSL => Ok(true),
        _ => Err(refuse(
            format!("--libc takes auto or musl, not '{}'", value),
            "pass --libc musl to place the static musl gate binary wherever the payload carries one, or --libc auto to place the binary the bootstrap ran.",
            exit::USAGE,
        )),
    }
}

// spec: installer/SPEC.md §The libc preference — the artifact placement takes, with its target and digest
struct Placed {
    path: PathBuf,
    target: String,
    digest: String,
}

fn hashed(path: &Path, target: &str) -> Result<Placed, Refusal> {
    let digest = sha256::file_hex(path).map_err(|e| refuse(format!("could not hash the gate binary: {}", e), "", exit::INPUT))?;
    Ok(Placed {
        path: path.to_path_buf(),
        target: target.to_string(),
        digest,
    })
}

// spec: installer/SPEC.md §The libc preference — under `musl` the running artifact's sibling is taken as
// the bootstrap takes a candidate: rostered, its pair resolved, verified in-process, then probed; an
// unrostered or non-running sibling passes to the running artifact, a broken pair or mismatch refuses
fn placed_artifact(pkg: &Package, musl: bool) -> Result<Placed, Refusal> {
    let running = || hashed(&pkg.artifact, &pkg.target);
    let (Some(sibling), Some(dir)) = (
        install::libc_sibling(&pkg.target).filter(|_| musl),
        pkg.artifact.parent().and_then(Path::parent),
    ) else {
        return running();
    };
    let broken = |why: String| {
        refuse(
            format!("the payload declares {} but {}", sibling, why),
            "a declared target whose binary or .sha256 sidecar is missing or does not verify is a publisher defect you cannot act on; refusing rather than serving the running artifact over it.",
            exit::INPUT,
        )
    };
    let roster = std::fs::read_to_string(crate::walk::child(dir, "targets.list"))
        .map_err(|e| refuse(format!("could not read the payload's target roster: {}", e), "", exit::INPUT))?;
    if !roster.lines().map(str::trim).any(|l| l == sibling) {
        return running();
    }
    let at = dir.join(&sibling);
    let names: Vec<String> = crate::walk::list_dir(&at)
        .unwrap_or_default()
        .into_iter()
        .filter(|(n, d)| !d && !n.ends_with(".sha256") && !n.starts_with('.'))
        .map(|(n, _)| n)
        .collect();
    let [name] = names.as_slice() else {
        return Err(broken("carries no complete artifact for it".to_string()));
    };
    let side = std::fs::read_to_string(at.join(format!("{}.sha256", name)))
        .map_err(|_| broken("carries no complete artifact for it".to_string()))?;
    let want = side.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
    let candidate = hashed(&at.join(name), &sibling)?;
    if candidate.digest != want {
        return Err(broken(format!("its artifact's SHA-256 is {}, and its sidecar records {}", candidate.digest, want)));
    }
    let probe = programs::CHECKWRIGHT_GATES.at(candidate.path.to_string_lossy().into_owned());
    match crate::proc::run(&probe, &["--help"]) {
        Ok(out) if out.code() == Some(0) => Ok(candidate),
        _ => running(),
    }
}

pub(super) use super::lock::UNTRACKED;
// spec: installer/SPEC.md §The binary mode — the directory the untracked mode places the binary in
pub(super) const BIN_DIR: &str = ".checkwright-bin";

use profile::{DOCTRINE_ONLY, DOCTRINE_REFERENCE};

pub(super) const DOCTRINE_KIT: &str = "doctrine-kit";

// spec: installer/SPEC.md §The personal install — `--no-commit` stages and a personal install stages
// nothing, so the two never run together, whether the mode was passed or read off the block
fn no_commit_beside_personal() -> Refusal {
    refuse(
        "--personal beside --no-commit",
        "a personal install stages and commits nothing, and --no-commit stages the vendoring for you to commit; pass one of them.",
        exit::USAGE,
    )
}

// spec: installer/SPEC.md §The project install — the form is chosen by the flag's presence anywhere
// in argv, as `--user`'s is, and stands alone
pub(super) fn project_routes(args: &[String]) -> bool {
    args.iter().any(|a| crate::walk::is_project_flag(a))
}

pub(super) fn project_parse(args: &[String]) -> Result<Option<String>, Refusal> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}\n", USAGE);
        println!("--project <dir> places this clone's git hooks for the project in that absolute directory and vendors nothing.");
        return Ok(None);
    }
    let (dir, rest) = crate::walk::take_project_pair(args).map_err(|m| refuse(m, "", exit::USAGE))?;
    if let Some(a) = rest.first() {
        return Err(refuse(
            format!("{} does not combine with --project", a),
            "a project install vendors nothing into this clone and commits nothing; it places the hooks alone.",
            exit::USAGE,
        ));
    }
    Ok(dir)
}

pub fn run(args: &[String]) -> i32 {
    if super::user::routes(args) {
        return super::user::run("init", args);
    }
    if project_routes(args) {
        return match project_parse(args) {
            Ok(None) => 0,
            Ok(Some(dir)) => crate::emit::install_hooks::run_project(&dir),
            Err(r) => super::finish("init", Err(r)),
        };
    }
    // spec: installer/SPEC.md §The verbs — `--help` answers before every precondition, including
    // the package's own: an adopter asking what the verb takes is not asking for an install.
    let pkg = super::package(
        "init copies kit source",
    );
    let parsed = match parse(args, pkg.as_ref().ok()) {
        Ok(None) => return 0,
        Ok(Some(f)) => f,
        Err(r) => return super::finish("init", Err(r)),
    };
    let pkg = match pkg {
        Ok(p) => p,
        Err(r) => return super::finish("init", Err(r)),
    };
    super::finish("init", vendor(&pkg, &parsed))
}

// spec: installer/SPEC.md §The manifest — a recorded hash is what init last wrote at that path,
// so an entry init did not write this run carries its hash forward verbatim: hashing the tree at
// emit time would file the adopter's own content as init's and let the next run write through it.
struct Roster {
    written: Vec<String>,
    is_written: BTreeSet<String>,
    carried: BTreeMap<String, String>,
    changed: Vec<String>,
    unwritten: Vec<String>,
    kept_page: bool,
    private: Option<String>,
    unstaged: Vec<String>,
}

impl Roster {
    fn new() -> Roster {
        Roster {
            written: Vec::new(),
            is_written: BTreeSet::new(),
            carried: BTreeMap::new(),
            changed: Vec::new(),
            unwritten: Vec::new(),
            kept_page: false,
            private: None,
            unstaged: Vec::new(),
        }
    }

    // spec: installer/SPEC.md §The manifest — membership in the written set is held as a key
    // rather than re-derived by scanning the list, and the key is written where the path is
    // recorded so the two cannot part company.
    fn record(&mut self, path: &str, carried: Option<&str>) {
        if self.private.as_deref() == Some(path) {
            return;
        }
        self.written.push(path.to_string());
        self.is_written.insert(path.to_string());
        if let Some(h) = carried {
            self.carried.insert(path.to_string(), h.to_string());
        }
    }
}

// spec: installer/SPEC.md §init — an agent file git ignores and does not track, there before the
// install or missing from a clone of one, is the adopter's own text: never staged, and no row
fn private_agent(root: &Path, agent: &str) -> Option<String> {
    let before = !agent.is_empty() && (root.join(agent).is_file() || lock::path(root).is_file());
    (before && ignored_untracked(root, agent)).then(|| agent.to_string())
}

// spec: installer/SPEC.md §init — `check-ignore` reads the index too, so a tracked path answers no
fn ignored_untracked(root: &Path, rel: &str) -> bool {
    super::git_code(root, &["check-ignore", "-q", "--", rel]) == Some(0)
}

// spec: installer/SPEC.md §init — any other file of the adopter's own that init writes lines into, git
// ignoring it and not tracking it, keeps its row and is never staged
fn keep_unstaged(rel: &str, r: &mut Roster) {
    println!("note: {} is ignored by your project, git does not track it and it may hold lines of yours, so it is not staged: a clone lacks it until you commit it.", rel);
    r.unstaged.push(rel.to_string());
}

// spec: installer/SPEC.md §init — an ignored, untracked seam the committed manifest already names was
// left out by an earlier run; else a line of the adopter's is one the run leaves standing where the
// seam is as this install recorded it, and any line the run does not write where it is not
fn private_seam(root: &Path, p: &install::Placement, prior: &BTreeMap<String, String>, existing: Option<&str>) -> bool {
    if !ignored_untracked(root, p.seam) {
        return false;
    }
    let committed = super::git_capture(root, &["show", &format!("HEAD:./{}", lock::FILE)]).unwrap_or_default();
    if lock::Manifest::parse(&committed).is_some_and(|m| !m.own_file(p.seam).is_empty()) {
        return true;
    }
    let recorded = prior.get(p.seam).is_some_and(|h| lock::hash(&root.join(p.seam)).is_ok_and(|got| got == *h));
    existing.is_some_and(|text| install::seam_holds_yours(text, p, recorded))
}

fn say_private(agent: &str) {
    println!("note: {} is ignored by your project, so its doctrine block stays on this machine: the file is not staged and the manifest holds no row for it.", agent);
}

// spec: installer/SPEC.md §init — no history holds an untracked file, so one at a path this run would
// take, with bytes of its own and no row, is refused before the first write
fn untracked_conflict(root: &Path, ours: &[(String, PathBuf)], prior: &BTreeMap<String, String>) -> Result<(), Refusal> {
    let differing: Vec<String> = ours
        .iter()
        .filter(|(dest, _)| !prior.contains_key(dest) && root.join(dest).is_file())
        .filter(|(dest, src)| !matches!((std::fs::read(root.join(dest)), std::fs::read(src)), (Ok(a), Ok(b)) if a == b))
        .map(|(dest, _)| dest.clone())
        .collect();
    let tracked = personal::tracked(root, &differing)
        .map_err(|e| refuse(format!("could not read which files this repository tracks: {}", e), "", exit::TOOL))?;
    let yours: Vec<&String> = differing.iter().filter(|p| !tracked.contains(p)).collect();
    if yours.is_empty() {
        return Ok(());
    }
    Err(refuse(
        format!(
            "{} untracked file(s) stand where this install writes its own:{}",
            yours.len(),
            crate::emit::pack_installer::bounded_entries(&yours)
        ),
        "nothing was written. git holds no copy of them, so move each one away or commit it, then re-run, or pass --force to overwrite them.",
        exit::REFUSED,
    ))
}

// spec: installer/SPEC.md §init — no write replaces a directory, so one at a path this run writes is
// refused before the first write, `--force` or not
fn directory_conflict<'a>(root: &Path, planned: impl IntoIterator<Item = &'a String>) -> Result<(), Refusal> {
    let standing: BTreeSet<&String> = planned.into_iter().filter(|p| root.join(p).is_dir()).collect();
    if standing.is_empty() {
        return Ok(());
    }
    Err(refuse(
        format!(
            "{} director(ies) stand where this install writes a file:{}",
            standing.len(),
            crate::emit::pack_installer::bounded_entries(&standing.into_iter().collect::<Vec<_>>())
        ),
        "nothing was written. Move each one away, then re-run.",
        exit::REFUSED,
    ))
}

// spec: installer/SPEC.md §init — the non-destructive re-run: a file still at its recorded hash
// is init's to rewrite, one changed since is the adopter's and is reported instead.
// spec: installer/SPEC.md §The manifest — the carry-forward belongs to the refusal rather than to
// each caller: this is the single point where the roster would otherwise lose the path, and absence
// of a key reads as "never installed" on the next run.
fn claim(root: &Path, rel: &str, prior: &BTreeMap<String, String>, force: bool, ours: &[u8], r: &mut Roster) -> bool {
    claim_known(root, rel, prior, force, None, Some(ours), r)
}

// spec: installer/SPEC.md §init — a file init never wrote is yours: `ours` is the bytes this run writes to an every-run surface, and a kit file passes none
fn claim_known(
    root: &Path,
    rel: &str,
    prior: &BTreeMap<String, String>,
    force: bool,
    known: Option<&str>,
    ours: Option<&[u8]>,
    r: &mut Roster,
) -> bool {
    if force || !is_yours(root, rel, prior, known, ours) {
        return true;
    }
    match prior.get(rel) {
        None => r.unwritten.push(rel.to_string()),
        Some(want) => {
            r.changed.push(rel.to_string());
            r.record(rel, Some(want));
        }
    }
    false
}

fn is_yours(root: &Path, rel: &str, prior: &BTreeMap<String, String>, known: Option<&str>, ours: Option<&[u8]>) -> bool {
    let file = root.join(rel);
    if !file.is_file() {
        return false;
    }
    match (prior.get(rel), ours) {
        (None, None) => false,
        (None, Some(ours)) => !std::fs::read(&file).is_ok_and(|b| b == ours),
        (Some(want), _) => known.map_or_else(|| lock::hash(&file).unwrap_or_default(), str::to_string) != *want,
    }
}

// spec: installer/SPEC.md §init — the graph page meets the no-row arm of the rule alone: a row makes
// the page init's to regenerate whatever its bytes. `ours` is this run's page, none on a dry run,
// and a path that can hold no row is init's where the bytes there are an emitted page
fn page_is_yours(root: &Path, at: &Path, rostered: bool, prior: &BTreeMap<String, String>, ours: Option<&[u8]>) -> bool {
    if !std::fs::symlink_metadata(at).is_ok_and(|m| !m.is_dir()) || prior.keys().any(|k| root.join(k) == at) {
        return false;
    }
    match std::fs::read(at) {
        Ok(b) => ours != Some(b.as_slice()) && (rostered || !crate::emit::graph::is_page(&b)),
        Err(_) => true,
    }
}

// spec: installer/SPEC.md §init — a kit file carries the hash its payload stamps, if any; an every-run seed outside the kit directories has its source bytes decide a path with no recorded row
enum Copied<'a> {
    Kit(Option<&'a str>),
    EveryRun,
}

fn copy_in(
    root: &Path,
    src: &Path,
    dest: &str,
    prior: &BTreeMap<String, String>,
    copied: Copied<'_>,
    f: &Flags,
    r: &mut Roster,
) -> Result<(), Refusal> {
    let (known, ours) = match copied {
        Copied::Kit(known) => (known, None),
        Copied::EveryRun => (
            None,
            Some(std::fs::read(src).map_err(|e| refuse(format!("could not read {}: {}", src.display(), e), "", exit::INPUT))?),
        ),
    };
    if !claim_known(root, dest, prior, f.force, known, ours.as_deref(), r) {
        return Ok(());
    }
    if !f.dry {
        let target = root.join(dest);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| refuse(format!("could not write {}: {}", dest, e), "", exit::TOOL))?;
        }
        install::copy_atomically(src, &target, false)
            .map_err(|e| refuse(format!("could not write {}: {}", dest, e), "", exit::TOOL))?;
    }
    r.record(dest, None);
    Ok(())
}

// spec: installer/SPEC.md §What init seeds — a starting-roster member is written by name and
// nothing else: the install-time omission retired with the bootstrap's one success path (§The gate
// binary), so no reason token is resolved and no second roster of ported gates is maintained.
// spec: installer/SPEC.md §Payload recipes — the registry init last wrote is the blob at the hash
// the manifest carries forward while the file is kept; an absent row classifies nothing, and a blob
// gone from the object store says so and classifies nothing
fn retired_members(
    root: &Path,
    recorded: Option<&String>,
    kept: &str,
    planned: &str,
    dropped: &BTreeSet<String>,
) -> Vec<(String, String)> {
    let Some(hash) = recorded else {
        return Vec::new();
    };
    let root_s = root.to_string_lossy().into_owned();
    let blob = crate::proc::run(&programs::GIT, &["-C", &root_s, "cat-file", "blob", hash])
        .ok()
        .and_then(|out| out.stdout().map(|o| String::from_utf8_lossy(o).into_owned()));
    let Some(last_written) = blob else {
        println!(
            "note: the registry init last wrote ({}) is not in this repository's object store, so kept members are not classified",
            hash
        );
        return Vec::new();
    };
    let dirs = super::doctor::tree_decl_dirs(root).map(|(_, d)| d).unwrap_or_default();
    payload_recipe::retired(kept, &last_written, planned, dropped)
        .into_iter()
        .map(|m| {
            let disposition = crate::registry::resolve(&m, &dirs)
                .map(|src| recipe::install_disposition(Path::new(&src)))
                .unwrap_or_default();
            (m, disposition)
        })
        .collect()
}

// spec: installer/SPEC.md §Payload recipes — an unlisted member is classified by where `--with-gate` would resolve it, over every payload kit so a kit the selection lacks is named
fn unlisted_members(
    pkg: &Package,
    root: &Path,
    kits: &[String],
    kept: &str,
    planned: &str,
    dropped: &BTreeSet<String>,
    gates_dir: &str,
) -> Vec<payload_recipe::Unlisted> {
    let payload_kits = profile::payload_kits(&pkg.root);
    let roots: Vec<String> = payload_kits
        .iter()
        .map(|k| crate::walk::child(&pkg.payload, k).to_string_lossy().into_owned())
        .collect();
    let dirs = crate::registry::resolve_dirs(&crate::walk::onto(root, gates_dir).to_string_lossy(), &roots);
    payload_recipe::unlisted(kept, planned, dropped)
        .into_iter()
        .map(|gate| match crate::registry::resolve_at(&gate, &dirs) {
            None => payload_recipe::Unlisted { gate, disposition: String::new(), resolves: false, kit: None },
            Some((i, src)) => {
                let kit = i.checked_sub(1).and_then(|k| payload_kits.get(k)).filter(|k| !kits.contains(k)).cloned();
                let disposition = recipe::install_disposition(Path::new(&src));
                payload_recipe::Unlisted { gate, disposition, resolves: true, kit }
            }
        })
        .collect()
}

// spec: installer/SPEC.md §Placement — the owned knob lines `text` holds and `other` lacks: the ones a
// merge sets, read from the text the op composes to the file, and the ones it replaces, read back
fn merged_knobs(other: &str, text: &str, declared: &[(String, String)]) -> Vec<String> {
    let owned = |head: &str| head == "GATE_SDK_NATIVE_BIN" || declared.iter().any(|(k, _)| k == head);
    let have: BTreeSet<&str> = crate::knobfile::lines(other).map(str::trim).collect();
    crate::knobfile::lines(text)
        .filter(|l| l.split_once('=').is_some_and(|(head, _)| owned(head.trim())) && !have.contains(l.trim()))
        .map(str::to_string)
        .collect()
}

// spec: installer/SPEC.md §init — the install is named by its profile and the kits a selection adds
// or removes, each list in payload order; `INIT:` and the commit body share this one phrase
fn profile_phrase(profile_name: &str, profile_kits: &[String], kits: &[String]) -> String {
    let join = |names: Vec<&String>| crate::output::list_phrase(&names, "and");
    let added: Vec<&String> = kits.iter().filter(|k| !profile_kits.contains(k)).collect();
    let removed: Vec<&String> = profile_kits.iter().filter(|k| !kits.contains(k)).collect();
    let mut out = format!("{} profile", profile_name);
    if !added.is_empty() {
        out.push_str(&format!(" with {}", join(added)));
    }
    if !removed.is_empty() {
        out.push_str(&format!(" without {}", join(removed)));
    }
    out
}

const BODY_WIDTH: usize = 72;

// spec: installer/SPEC.md §init — the vendoring commit's message: a subject naming the version
// alone, a blank line, and the profile phrase wrapped on spaces; a word wider than the line stands
// on its own
fn vendoring_message(phrase: &str, version: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for word in phrase.split(' ').filter(|w| !w.is_empty()) {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= BODY_WIDTH => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    format!("chore: vendor Checkwright v{}\n\n{}", version, lines.join("\n"))
}

fn plan_gates(pkg: &Package, kits: &[String], profile_name: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Checkwright gate registry — written by 'checkwright init' (profile: {}).\n",
        profile_name
    ));
    out.push_str("# Each kit's starting subset; its README names the full roster to grow into.\n");
    // spec: installer/SPEC.md §What init seeds — the gate set is derived once over the kit set, and
    // this registry is the one reader of it. The loop only sections it by kit; a member several kits
    // register lands once.
    let mut pending: BTreeSet<String> = profile::gate_set(&pkg.root, kits, profile_name)
        .into_iter()
        .collect();
    for kit in kits {
        let members = recipe::gates(&pkg.payload.join(kit), profile_name);
        if members.is_empty() {
            continue;
        }
        out.push_str(&format!("# {}\n", kit));
        for m in members {
            if pending.remove(&m) {
                out.push_str(&m);
                out.push('\n');
            }
        }
    }
    out
}

// spec: installer/SPEC.md §Payload recipes — a seam a recipe writes into is claimed before the
// composed text lands, as any seam is; a kept one returns false and is reported by the caller
fn write_in(
    root: &Path,
    text: &str,
    dest: &str,
    prior: &BTreeMap<String, String>,
    f: &Flags,
    r: &mut Roster,
) -> Result<bool, Refusal> {
    if !claim(root, dest, prior, f.force, text.as_bytes(), r) {
        return Ok(false);
    }
    if !f.dry {
        install::write_atomically(&root.join(dest), text.as_bytes())
            .map_err(|e| refuse(format!("could not write {}: {}", dest, e), "", exit::TOOL))?;
    }
    r.record(dest, None);
    Ok(true)
}

// spec: installer/SPEC.md §What init seeds — a linked agent file resolves before the first write,
// so one resolving to no file, a directory, or outside the repository is never replaced by the seed
fn agent_file_resolves(root: &Path, agent: &str) -> Result<(), Refusal> {
    if agent.is_empty() {
        return Ok(());
    }
    crate::marker::target(crate::walk::onto(root, agent)).map(|_| ()).map_err(|e| {
        refuse(
            e,
            "nothing was written. init seeds the agent file only where none stands and writes its block into the file a link names, so a link resolving to no regular file would be replaced. Create the file the link names inside this repository, or remove the link, then re-run.",
            exit::INPUT,
        )
    })
}

// spec: installer/SPEC.md §What init seeds — the knob is held to a path only where a registered
// member requires the file it names, so a set with no such reader is never refused over a value it
// would not write
fn agent_for(pkg: &Package, root: &Path, kits: &[String], members: &[String]) -> Result<String, Refusal> {
    let resolve = |n: &str| knob_at(root, n).ok();
    let seed = resolve(AGENT_KNOB).unwrap_or_default();
    match recipe::reader(&pkg.payload, kits, members, &resolve, &seed) {
        Some(_) => super::agent_file(root),
        None => Ok(String::new()),
    }
}

// spec: installer/SPEC.md §What init seeds — a create-once seed is written where a registered member
// requires its path
fn requires_seed(pkg: &Package, root: &Path, kits: &[String], members: &[String], seed: &str) -> bool {
    recipe::reader(&pkg.payload, kits, members, &|n| knob_at(root, n).ok(), seed).is_some()
}

fn file_name(dest: &str) -> &str {
    dest.rsplit('/').next().unwrap_or(dest)
}

// spec: installer/SPEC.md §Selecting kits and gates — a payload kit outside the selection, its
// directory on disk or gone, with each seed of its plan init recorded and still on disk
struct Outside {
    kit: String,
    dir: bool,
    seeds: Vec<String>,
    block: Option<String>,
}

// spec: installer/SPEC.md §What init seeds — a kit's seed plan over the empty tree: its paths, and
// whether it writes the agent file's block
fn seed_plan(pkg: &Package, kit: &str) -> (Vec<String>, bool) {
    let mut paths = Vec::new();
    let mut block = false;
    for s in recipe::plan(kit, &pkg.payload.join(kit)) {
        match s {
            recipe::Seeded::Path(p) | recipe::Seeded::Declined(p) | recipe::Seeded::Plan(_, p) => paths.push(p),
            recipe::Seeded::Agent => block = true,
        }
    }
    (paths, block)
}

// spec: installer/SPEC.md §Selecting kits and gates — a kit directory outside the selection is
// named, read against the payload's kit roster, with the recorded seeds it wrote that a selected
// kit's plan does not also name; a kit whose directory is gone is named by its seeds alone
fn outside_selection(pkg: &Package, root: &Path, kits: &[String], prior: &BTreeMap<String, String>) -> Vec<Outside> {
    let selected: Vec<(Vec<String>, bool)> = kits.iter().map(|k| seed_plan(pkg, k)).collect();
    let agent = super::agent_file(root).unwrap_or_default();
    let marked = !agent.is_empty() && std::fs::read_to_string(root.join(&agent)).is_ok_and(|t| crate::doctrine::holds_block(&t));
    let block_selected = selected.iter().any(|(_, b)| *b);
    profile::payload_kits(&pkg.root)
        .into_iter()
        .filter(|k| !kits.contains(k))
        .filter_map(|kit| {
            let (paths, writes_block) = seed_plan(pkg, &kit);
            let seeds: Vec<String> = paths
                .into_iter()
                .filter(|p| !selected.iter().any(|(s, _)| s.contains(p)) && prior.contains_key(p) && root.join(p).is_file())
                .collect();
            let dir = root.join(&kit).is_dir();
            let block = (writes_block && marked && !block_selected && (dir || prior.contains_key(&agent))).then(|| agent.clone());
            (dir || !seeds.is_empty() || block.is_some()).then_some(Outside { kit, dir, seeds, block })
        })
        .collect()
}

// spec: installer/SPEC.md §What init seeds — the re-seed line; its decline carries the recorded
// flags, so the remedy it names passes the drop refusal as written
fn reseeded_line(path: &str, reader: &str, chosen: &Selection) -> String {
    let recorded = if chosen.is_empty() { String::new() } else { format!(" {}", chosen.summary()) };
    format!("init: {} re-seeded — {} requires it; --without-seed {}{} declines it.", path, reader, path, recorded)
}

// spec: installer/SPEC.md §Selecting kits and gates — the note over the kit directories on disk,
// then the note over the seeds whose kit directory is gone, each closed by its remedies
fn outside_listing(outside: &[Outside], chosen: &Selection, personal: bool) -> String {
    let (dirs, gone): (Vec<&Outside>, Vec<&Outside>) = outside.iter().partition(|o| o.dir);
    let mut out = String::new();
    if !dirs.is_empty() {
        let noun = if dirs.len() == 1 { "directory" } else { "directories" };
        out.push_str(&format!("\n{} kit {} on disk outside the selection:\n", dirs.len(), noun));
        for o in &dirs {
            let removed = if chosen.without_kits.contains(&o.kit) { " (removed by --without-kit)" } else { "" };
            out.push_str(&format!("  {}/{}\n", o.kit, removed));
            for p in &o.seeds {
                out.push_str(&format!("    seeded {}\n", p));
            }
            if let Some(a) = &o.block {
                out.push_str(&format!("    seeded the doctrine block in {}\n", a));
            }
        }
        // path-dialect-exempt: a printed git pathspec, read by git in its own `/` dialect on every host
        let rm: Vec<String> = dirs.iter().map(|o| format!("{}/", o.kit)).chain(dirs.iter().flat_map(|o| o.seeds.clone())).collect();
        out.push_str(&remedy(&dirs, personal, &format!("git rm -r {}", rm.join(" "))));
    }
    if !gone.is_empty() {
        let count: usize = gone.iter().map(|o| o.seeds.len() + usize::from(o.block.is_some())).sum();
        out.push_str(&format!("\n{} seed(s) on disk from kits outside the selection:\n", count));
        for o in &gone {
            for p in &o.seeds {
                out.push_str(&format!("  {} ({})\n", p, o.kit));
            }
            if let Some(a) = &o.block {
                out.push_str(&format!("  the doctrine block in {} ({})\n", a, o.kit));
            }
        }
        let paths: Vec<String> = gone.iter().flat_map(|o| o.seeds.clone()).collect();
        let rm = if paths.is_empty() { String::new() } else { format!("git rm {}", paths.join(" ")) };
        out.push_str(&remedy(&gone, personal, &rm));
    }
    out
}

// spec: installer/SPEC.md §Selecting kits and gates — a note's remedies: the selection, or the
// removal, deleting a listed block between its markers
fn remedy(listed: &[&Outside], personal: bool, rm: &str) -> String {
    let with: Vec<String> = listed.iter().map(|o| format!("--with-kit {}", o.kit)).collect();
    // spec: installer/SPEC.md §The personal install — the project's tree is never the personal
    // install's to change, so its remedy is the selection alone
    if personal {
        let its = if listed.len() == 1 { "it is" } else { "they are" };
        return format!("  help: select with {}; {} the project's own, which a personal install leaves in place\n\n", with.join(" "), its);
    }
    let mut removal: Vec<String> = Vec::new();
    if !rm.is_empty() {
        removal.push(rm.to_string());
    }
    if let Some(a) = listed.iter().find_map(|o| o.block.as_ref()) {
        removal.push(format!("delete the doctrine block between its markers in {}", a));
    }
    format!("  help: select with {}, or remove with {}\n\n", with.join(" "), removal.join(", then "))
}

pub(super) fn read_package_field(pkg: &Package, path: &[&str]) -> String {
    let Ok(text) = std::fs::read_to_string(crate::walk::child(&pkg.root, "package.json")) else {
        return String::new();
    };
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(&text) else {
        return String::new();
    };
    let mut cur = &doc;
    for step in path {
        match cur.get(step) {
            Some(v) => cur = v,
            None => return String::new(),
        }
    }
    cur.as_str().unwrap_or_default().to_string()
}

// spec: installer/SPEC.md §The manifest — the package's version and commit stamps, a package
// without a version refused as not assembled by the pack step
fn stamp(pkg: &Package) -> Result<(String, String), Refusal> {
    let version = read_package_field(pkg, &["version"]);
    if version.is_empty() {
        return Err(refuse(
            "this package carries no version stamp",
            "the version is stamped at pack time from the release tag; a package without one was not assembled by the pack step.",
            exit::INPUT,
        ));
    }
    Ok((version, read_package_field(pkg, &["checkwright", "commit"])))
}

// spec: installer/SPEC.md §The binary mode — `digests` from the payload's own digest table: each
// target directory's sidecar, the host's row the bytes this run hashed
fn payload_digests(pkg: &Package, host_digest: &str) -> Result<Vec<(String, String)>, Refusal> {
    let unread = |e: String| refuse(format!("could not read the payload's digest table: {}", e), "", exit::INPUT);
    let mut rows: BTreeMap<String, String> = BTreeMap::new();
    if let Some(dir) = pkg.artifact.parent().and_then(Path::parent) {
        for (target, is_dir) in crate::walk::list_dir(dir).map_err(unread)? {
            if !is_dir || target == pkg.target {
                continue;
            }
            let at = dir.join(&target);
            let side = crate::walk::list_dir(&at)
                .map_err(unread)?
                .into_iter()
                .find(|(n, d)| !d && n.ends_with(".sha256"))
                .ok_or_else(|| unread(format!("{} carries no .sha256 sidecar", at.display())))?;
            let text = std::fs::read_to_string(at.join(&side.0)).map_err(|e| unread(e.to_string()))?;
            let digest = text.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
            if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(unread(format!("{} holds no SHA-256", side.0)));
            }
            rows.insert(target, digest);
        }
    }
    rows.insert(pkg.target.clone(), host_digest.to_string());
    Ok(rows.into_iter().collect())
}

// spec: installer/SPEC.md §The binary mode — one line per target the recorded digests hold and this
// payload does not, said and never refused
fn lost_targets(locked: &BTreeMap<String, String>, digests: &[(String, String)], version: &str) -> String {
    locked
        .keys()
        .filter(|t| !digests.iter().any(|(d, _)| d == *t))
        .map(|t| {
            format!(
                "init: {} has no gate binary at {}, so a clone on it cannot fetch one after this upgrade. If your team uses that platform, keep this upgrade to yourself until a release carries it.\n",
                t, version
            )
        })
        .collect()
}

// spec: installer/SPEC.md §The manifest — the recorded install, its schema known and its version no
// newer than the payload's unless `--force` makes the rollback deliberate
fn recorded(lock_path: &Path, version: &str, force: bool) -> Result<Option<lock::Manifest>, Refusal> {
    if !lock_path.is_file() {
        return Ok(None);
    }
    let manifest = lock::Manifest::held(lock_path)?;
    let prior_version = manifest.field("version");
    // spec: context-kit/SPEC.md §bin/env-probe — the comparator is the floor predicate's, so the
    // install path and the floor cannot disagree about version order; a version outside its
    // digit-run grammar is unordered and never reads as a downgrade.
    let downgrading = !force
        && !prior_version.is_empty()
        && prior_version != version
        && toolfloor::floor_met(&prior_version, version) == Some(false);
    if downgrading {
        return Err(refuse(
            format!("this package is {} but {} records {} — refusing a silent downgrade", version, lock::FILE, prior_version),
            "run the release you already have, or pass --force if rolling back is what you meant.",
            1,
        ));
    }
    Ok(Some(manifest))
}

fn vendor(pkg: &Package, f: &Flags) -> Result<i32, Refusal> {
    // spec: installer/SPEC.md §init — the five preconditions all refuse rather than warn, and
    // all five are checked before any file is written: a partial install is the outcome none of
    // them may produce.
    let root = super::required_root(
        "the vendored source is meant to be committed, which is what makes it auditable. Run 'git init' first, or run init inside the repository you want governed.",
    )?;
    let gates_dir = super::gates_dir()?;
    if let Some(reason) = source_tree(&root, &profile::payload_kits(&pkg.root)) {
        return Err(refuse(
            reason,
            "init would overwrite the kits this package was built from. Run init in a scratch repository instead; in a checkout, build the gate binary with gate-sdk/bin/build-native.sh.",
            exit::REFUSED,
        ));
    }

    // spec: installer/SPEC.md §The doctrine installs — a run passing neither mode nor `--profile`
    // re-applies the mode the manifest records, refusing what the mode refuses beside it, and a mode
    // passed over the other's manifest is refused
    let on_disk = lock::Manifest::read(&lock::path(&root)).map(|m| m.field("profile")).unwrap_or_default();
    let recorded_mode = profile::RESERVED.iter().copied().find(|m| *m == on_disk);
    if let (Some(asked), Some(recorded)) = (f.doctrine, recorded_mode) {
        if asked != recorded {
            return Err(refuse(
                format!("--{} over the {} install", asked, recorded),
                format!(
                    "the two doctrine installs refuse each other; leave the {} install with 'checkwright uninstall', then run a fresh init.",
                    recorded
                ),
                exit::USAGE,
            ));
        }
    }
    if let Some(mode) = f.doctrine.or(recorded_mode.filter(|_| f.profile.is_empty())) {
        let beside = f.beside.clone().or_else(|| personal::is_personal(&root).then(|| "--personal".to_string()));
        if let Some(flag) = beside {
            return Err(refuse(
                format!("the {} install beside {}", mode, flag),
                format!(
                    "a run passing no profile re-applies the {} install, which is the whole selection; pass --profile <name> to leave it.",
                    mode
                ),
                exit::USAGE,
            ));
        }
        if mode == DOCTRINE_REFERENCE {
            return reference_doctrine(pkg, f, &root);
        }
        return vendor_doctrine(pkg, f, &root);
    }

    // spec: installer/SPEC.md §The personal install — a run passing no `--personal` re-applies the
    // mode the block records, as a run passing no `--profile` re-applies the profile
    let personal = f.personal || personal::is_personal(&root);
    if personal && !f.commit {
        return Err(no_commit_beside_personal());
    }

    // spec: installer/SPEC.md §init — the clean-worktree precondition exists so the one commit
    // init makes is exactly what it vendored; --no-commit is its valve, because an operator staging
    // the vendoring themselves has taken that guarantee on, and a personal install commits nothing.
    if !f.dry && f.commit && !personal {
        let dirty = super::git_capture(&root, &["status", "--porcelain"]).unwrap_or_default();
        if !dirty.trim().is_empty() {
            return Err(refuse(
                "the worktree is not clean",
                "init makes one commit, and a dirty tree would fold your work into it — so a reviewer's diff would no longer be the whole of what was vendored. Commit or stash first, or pass --no-commit to stage the vendoring yourself.",
                1,
            ));
        }
        super::identity_or_refuse(&mut std::io::stderr(), &root, "the vendoring")?;
    }

    let (version, commit) = stamp(pkg)?;
    let lock_path = lock::path(&root);
    let mut prior: BTreeMap<String, String> = BTreeMap::new();
    let mut profile_name = f.profile.clone();
    let mut recorded_recipes = String::new();
    let mut recorded_selection = Selection::default();
    let (mut was_untracked, mut locked_digests, mut locked_version) = (false, BTreeMap::new(), String::new());
    let mut recorded_musl = false;
    if let Some(manifest) = recorded(&lock_path, &version, f.force)? {
        if profile_name.is_empty() {
            profile_name = manifest.field("profile");
        }
        recorded_recipes = manifest.field("recipes");
        recorded_selection = Selection::from_lists(|k| manifest.nested_list("selection", k));
        prior = manifest.files().into_iter().collect();
        was_untracked = manifest.field("binary") == UNTRACKED;
        locked_digests = manifest.digests();
        locked_version = manifest.field("version");
        recorded_musl = manifest.musl();
    }
    // spec: installer/SPEC.md §The binary mode — a run passing no `--binary` re-applies the recorded mode
    let untracked = match &f.binary {
        Some(mode) => binary_mode(mode)?,
        None => was_untracked,
    };
    // spec: installer/SPEC.md §The libc preference — a run passing no `--libc` re-applies the recorded preference
    let musl = match &f.libc {
        Some(pref) => libc_pref(pref)?,
        None => recorded_musl,
    };

    if profile_name.is_empty() {
        profile_name = "starter".to_string();
    }
    if !profile::known(&pkg.root, &profile_name) {
        return Err(refuse(
            format!("unknown profile: {}", profile_name),
            format!(
                "selectable profiles: {} ",
                profile::names(&pkg.root).join(" ")
            ),
            exit::REFUSED,
        ));
    }

    let profile_kits = profile::kits(&pkg.root, &profile_name);
    if profile_kits.is_empty() {
        return Err(refuse(
            format!("profile '{}' resolves to no kit in this payload", profile_name),
            "every kit a profile names must exist in the package payload; this one names none that do.",
            exit::REFUSED,
        ));
    }
    // spec: installer/SPEC.md §Selecting kits and gates — no selection flag re-applies the record,
    // and one passing any refuses a drop unless `--replace-selection`, after every other refusal
    // and before any write
    let chosen = f.selection.clone().unwrap_or(recorded_selection.clone());
    let kits = selection::kit_set(&pkg.root, &profile_kits, &chosen);
    selection::check(&pkg.root, &root, &kits, &chosen)?;
    if !f.replace {
        selection::refuse_drops(&chosen, &recorded_selection)?;
    }
    let outside = outside_selection(pkg, &root, &kits, &prior);
    if personal {
        refuse_process_records(pkg, &kits)?;
    }

    // spec: installer/SPEC.md §Payload recipes — the three refusals run ahead of any write, since
    // each is a selection the run cannot honour
    let recipe_names = payload_recipe::names_to_apply(f.recipes.as_deref(), &recorded_recipes);
    let recipes = payload_recipe::resolve(&pkg.root, &recipe_names)?;
    payload_recipe::check_seams(&pkg.root, &profile_name, &kits, &recipes)?;
    let prior_recipes: Vec<payload_recipe::Recipe> = recorded_recipes
        .split_whitespace()
        .filter_map(|n| payload_recipe::resolve(&pkg.root, &[n.to_string()]).ok())
        .flatten()
        .collect();
    let dropped = selection::dropped(&payload_recipe::drops(&recipes), &chosen);
    let planned_registry = selection::adjust(&plan_gates(pkg, &kits, &profile_name), &dropped, &chosen);
    let members = registered(&planned_registry);
    let agent = agent_for(pkg, &root, &kits, &members)?;
    let placed = placed_artifact(pkg, musl)?;
    let artifact_name = placed
        .path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let bin_dir = format!("{}/{}", gates_dir, BIN_DIR);
    let artifact_dest = if untracked {
        format!("{}/{}", bin_dir, artifact_name)
    } else {
        format!("{}/{}", gates_dir, artifact_name)
    };
    let seam = format!("{}/{}", gates_dir, payload_recipe::PLACEMENT_SEAM);
    // spec: installer/SPEC.md §The binary mode — an untracked re-run keeps the path the seam already
    // names in the binary's directory, so a fetch on a host with another executable suffix rewrites
    // no tracked file; a tracked binary the seam named leaves `files` and the index
    let named = super::seam_named(&root, &seam);
    let seam_bin = named
        .clone()
        .filter(|b| untracked && was_untracked && crate::walk::under(&bin_dir, b))
        .unwrap_or_else(|| artifact_dest.clone());
    let retired_bin = named.filter(|b| untracked && prior.contains_key(b) && *b != artifact_dest);
    // spec: installer/SPEC.md §The update notice — the upstream an installed tree probes is the
    // package's own repository URL, so the crate carries no project URL
    let upstream = read_package_field(pkg, &["repository", "url"]);
    let declared = install::declared_lines(
        &kits.join(" "),
        &read_package_field(pkg, &["checkwright", "spec_base_url"]),
        upstream.strip_prefix("git+").unwrap_or(&upstream),
    );
    let seam_add = payload_recipe::lines_for(&recipes, payload_recipe::PLACEMENT_SEAM);
    let seam_retire = payload_recipe::lines_for(&prior_recipes, payload_recipe::PLACEMENT_SEAM);
    let mut composed: Vec<(String, String)> = Vec::new();
    for kit in &kits {
        for (src, dest) in recipe::config_seam_plan(&pkg.payload.join(kit), &gates_dir) {
            if payload_recipe::touches(&recipes, file_name(&dest)).is_empty() {
                continue;
            }
            let template = std::fs::read_to_string(&src)
                .map_err(|e| refuse(format!("could not read {}: {}", src, e), "", exit::INPUT))?;
            let text = payload_recipe::compose(&template, &recipes, file_name(&dest));
            payload_recipe::check_composed(file_name(&dest), &text, &recipes)?;
            composed.push((dest, text));
        }
    }
    if !seam_add.is_empty() {
        let existing = std::fs::read_to_string(root.join(&seam)).ok();
        let text = install::seam_text_with(existing.as_deref(), &seam_bin, &declared, &seam_retire, &seam_add);
        payload_recipe::check_composed(payload_recipe::PLACEMENT_SEAM, &text, &recipes)?;
    }

    // spec: installer/SPEC.md §init — doctor is the last precondition and still runs before any
    // file is written; running it after the manifest and kit set are resolved keeps a bad manifest
    // or an empty kit set from being reported as a toolchain fault.
    // spec: installer/SPEC.md §doctor — the gate set unites the registry this run will write with
    // an on-disk registry
    let mut gates: Vec<String> = registered(&planned_registry);
    if let Ok(text) = std::fs::read_to_string(crate::walk::child(&root.join(&gates_dir), "gates.list")) {
        gates.extend(crate::registry::members(&text).iter().map(|m| m.trim().to_string()));
    }
    floor(pkg, &kits, gates, &gates_dir)?;

    // spec: installer/SPEC.md §The install boundary — the artifact is the binary this arm runs from
    // or, under the libc preference, its verified sibling; nothing hashes with an external tool
    let artifact_digest = placed.digest.clone();
    // spec: installer/SPEC.md §The binary mode — the fetch: a re-run at the version an untracked lock
    // records places only the artifact its row names, and the digest table is read before any write
    if was_untracked && locked_version == version {
        let target = install::placed_target(&pkg.target, musl, &locked_digests);
        install::verify_locked(&locked_digests, &target, &artifact_digest).map_err(|e| {
            let auto = install::libc_remedy(&pkg.target, &target);
            refuse(
                e,
                format!(
                    "nothing was written. Restore {} from your history if its digests were edited, or re-run the one-line install with CHECKWRIGHT_VERSION={} set.{}",
                    lock::FILE, version, auto
                ),
                exit::INPUT,
            )
        })?;
    }
    let running_digest = if placed.target == pkg.target { placed.digest.clone() } else { hashed(&pkg.artifact, &pkg.target)?.digest };
    let digests = if untracked { payload_digests(pkg, &running_digest)? } else { Vec::new() };

    let gates_list = format!("{}/gates.list", gates_dir);
    let on_disk = std::fs::read_to_string(root.join(&gates_list)).unwrap_or_default();
    let keeps_registry = !f.force && is_yours(&root, &gates_list, &prior, None, Some(planned_registry.as_bytes()));
    let left_registry = if keeps_registry { on_disk.clone() } else { planned_registry.clone() };
    // spec: installer/SPEC.md §init — the graph page follows the registry this run leaves on disk
    let graph = knob_at(&root, "GATE_SDK_GRAPH_ARTIFACT")?;
    let page_read = recipe::page_read(&pkg.payload, &kits, &registered(&left_registry));
    let mut fixed: Vec<&str> = vec![&gates_list, &artifact_dest, &seam];
    let page_path = in_tree(&root, &graph).filter(|_| page_read);
    fixed.extend(page_path.as_deref());
    if personal {
        let planned = planned_paths(pkg, &root, &registered(&planned_registry), &kits, &fixed, &chosen.without_seeds)?;
        let tracked = personal::tracked(&root, &planned)
            .map_err(|e| refuse(format!("could not read which planned paths this repository tracks: {}", e), "", exit::TOOL))?;
        if !tracked.is_empty() {
            return Err(refuse(
                format!(
                    "{} path(s) this install would write are tracked by this repository:{}",
                    tracked.len(),
                    crate::emit::pack_installer::bounded_entries(&tracked)
                ),
                "a personal install writes only paths the repository does not track: an exclude line cannot hide a tracked file, and writing one would edit the project's own tree.",
                exit::REFUSED,
            ));
        }
        personal::check(&root).map_err(|e| {
            refuse(
                format!("could not write the personal install's exclude block: {}", e),
                "nothing was written. Restore this worktree's end marker in the exclude file, or delete its begin line, or point a link at the exclude file to a file inside this repository, then re-run.",
                exit::INPUT,
            )
        })?;
    }

    // spec: installer/SPEC.md §init — a destination under a kit directory or the gates directory
    // reaching through a link is refused before the first write; a kit the payload lacks is the kit
    // loop's own refusal
    let carried: Vec<String> = kits.iter().filter(|k| pkg.payload.join(k).is_dir()).cloned().collect();
    let planned = planned_paths(pkg, &root, &registered(&planned_registry), &carried, &fixed, &chosen.without_seeds)?;
    for dest in &planned {
        if crate::walk::under(&gates_dir, dest) || kits.iter().any(|k| crate::walk::under(k, dest)) {
            no_link(&root, dest)?;
        }
    }

    let ci_body = {
        let mut repository = read_package_field(pkg, &["repository", "url"]);
        if repository.is_empty() {
            repository = read_package_field(pkg, &["repository"]);
        }
        let branch = super::git_capture(&root, &["symbolic-ref", "--quiet", "--short", "HEAD"])
            .ok()
            .map(|b| b.trim().to_string())
            .filter(|b| !b.is_empty());
        // spec: installer/SPEC.md §What init seeds — the remote condition reads after the package's,
        // so a package naming no action says that first
        let remote = |body: String| match crate::remote_host::has_remote_on(&root, workflow::HOST) {
            Ok(true) => Ok(body),
            Ok(false) => Err(format!("no remote of this repository is on {}", workflow::HOST)),
            Err(e) => Err(format!("could not read this repository's remotes: {}", e)),
        };
        workflow::body(&repository, &commit, &version, branch.as_deref()).and_then(remote)
    };
    let seeds_ci = !personal && ci_body.is_ok() && !chosen.without_seeds.iter().any(|d| d == workflow::PATH);
    directory_conflict(&root, planned.iter().chain(&seeds_ci.then(|| workflow::PATH.to_string())))?;
    if !f.force {
        let mut ours = kit_sources(pkg, &carried);
        if !untracked {
            ours.push((artifact_dest.clone(), placed.path.clone()));
        }
        untracked_conflict(&root, &ours, &prior)?;
    }

    agent_file_resolves(&root, &agent)?;
    let private = if personal { None } else { private_agent(&root, &agent) };

    // spec: installer/SPEC.md §update — on an upgrade the placed binary's roster is read before any
    // payload write, since it lists the kits' descriptors and templates off the disk
    let prior_roster = (!f.dry && upgrading(&locked_version, &version))
        .then(|| prior_roster(&root, &super::seam_named(&root, &seam).unwrap_or_else(|| artifact_dest.clone())));
    let fresh = new_members(&root, &pkg.payload, &kits, &on_disk)?;
    let mut kept_registry: Option<String> = None;
    let mut r = Roster::new();
    r.private = private;
    vendor_kits(pkg, &root, &kits, &format!("profile '{}'", profile_name), &prior, f, &mut r)?;

    if !f.dry {
        let _ = std::fs::create_dir_all(root.join(&gates_dir));
        if !personal {
            let _ = std::fs::create_dir_all(root.join(WORKFLOW_DIR));
        }
    }
    if claim(&root, &gates_list, &prior, f.force, planned_registry.as_bytes(), &mut r) {
        // spec: installer/SPEC.md §What init seeds — a gate this run's registry no longer carries is named as it leaves
        let declined: BTreeSet<String> = dropped.iter().chain(&recorded_selection.without_gates).cloned().collect();
        unlisted_members(pkg, &root, &kits, &on_disk, &planned_registry, &declined, &gates_dir)
            .iter()
            .filter_map(|u| u.left_line(&gates_list))
            .for_each(|l| println!("{}", l));
        if !f.dry {
            install::write_atomically(&root.join(&gates_list), planned_registry.as_bytes())
                .map_err(|e| refuse(format!("could not write {}: {}", gates_list, e), "", exit::TOOL))?;
        }
        r.record(&gates_list, None);
    } else {
        let kept = on_disk.clone();
        let wanted = crate::registry::members(&planned_registry).iter().map(|m| m.trim().to_string()).collect::<Vec<_>>();
        let drops = payload_recipe::drop_lines(&kept, &dropped, &gates_list);
        kept_registry = Some(kept.clone());
        if prior.contains_key(&gates_list) {
            let added: Vec<String> = chosen.with_gates.iter().filter(|g| wanted.contains(g)).cloned().collect();
            payload_recipe::report_kept(
                &gates_list,
                &payload_recipe::missing(&kept, &added),
                &drops,
                &retired_members(&root, prior.get(&gates_list), &kept, &planned_registry, &dropped),
                &[],
            );
        } else {
            // spec: installer/SPEC.md §Payload recipes — a kept registry init never wrote has no recorded selection to narrow its additions to, so the whole derivation's are named
            let have: BTreeSet<String> = crate::registry::members(&kept).iter().map(|m| m.trim().to_string()).collect();
            let add: Vec<String> = wanted.iter().filter(|w| !have.contains(*w)).cloned().collect();
            payload_recipe::report_kept(
                &gates_list,
                &add,
                &drops,
                &[],
                &unlisted_members(pkg, &root, &kits, &kept, &planned_registry, &dropped, &gates_dir),
            );
        }
    }

    for kit in &kits {
        let kit_payload = pkg.payload.join(kit);
        for (src, dest) in recipe::config_seam_plan(&kit_payload, &gates_dir) {
            // spec: installer/SPEC.md §Payload recipes — a seam a recipe writes into lands as the
            // text composed and checked above; a kept one is reported with the lines it lacks
            match composed.iter().find(|(d, _)| *d == dest) {
                Some((_, text)) => {
                    if !write_in(&root, text, &dest, &prior, f, &mut r)? {
                        let kept = std::fs::read_to_string(root.join(&dest)).unwrap_or_default();
                        let want = payload_recipe::lines_for(&recipes, file_name(&dest));
                        payload_recipe::report_kept(&dest, &payload_recipe::missing(&kept, &want), &[], &[], &[]);
                    }
                }
                None => copy_in(&root, Path::new(&src), &dest, &prior, Copied::EveryRun, f, &mut r)?,
            }
        }
        let required = |p: &str| requires_seed(pkg, &root, &kits, &members, p);
        seed_kit(&root, kit, &kit_payload, &agent, &chosen.without_seeds, &required, &prior, f, &mut r)?;
    }

    // spec: installer/SPEC.md §What init seeds — the queue seed runs here, once, over the whole
    // resolved kit set and the registry this run writes, one resolver serving the dry plan and the
    // run alike
    if let Some((src, reader)) = recipe::queue_source(&pkg.payload, &kits, &registered(&planned_registry), &|n| knob_at(&root, n).ok()) {
        let absent = !root.join(QUEUE_FILE).is_file();
        if absent && chosen.without_seeds.iter().any(|d| d == QUEUE_FILE) {
            println!("{}", selection::declined_line(QUEUE_FILE));
        } else if absent {
            // spec: installer/SPEC.md §What init seeds — a recorded seed the adopter deleted is
            // re-created, its reader and its decline named, never read as a decline
            if prior.contains_key(QUEUE_FILE) {
                println!("{}", reseeded_line(QUEUE_FILE, &reader, &chosen));
            }
            if !f.dry {
                recipe::write_queue(&src, &root, QUEUE_FILE).map_err(|e| refuse(e, "", exit::TOOL))?;
            }
            r.record(QUEUE_FILE, None);
        }
    }

    // spec: installer/SPEC.md §What init seeds — the CI workflow is create-once like the queue
    // file, and a package that cannot name a fetchable action seeds nothing and says why
    let ci_absent = !root.join(workflow::PATH).is_file();
    if personal && ci_absent {
        println!("init: {} not seeded — a personal install has no project CI.", workflow::PATH);
    } else if ci_absent && chosen.without_seeds.iter().any(|d| d == workflow::PATH) {
        println!("{}", selection::declined_line(workflow::PATH));
    } else if ci_absent {
        match ci_body {
            Ok(body) => {
                if !f.dry {
                    let target = root.join(workflow::PATH);
                    if let Some(parent) = target.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| {
                            refuse(format!("could not seed {}: {}", workflow::PATH, e), "", exit::TOOL)
                        })?;
                    }
                    install::write_atomically(&target, body.as_bytes()).map_err(|e| {
                        refuse(format!("could not seed {}: {}", workflow::PATH, e), "", exit::TOOL)
                    })?;
                }
                r.record(workflow::PATH, None);
            }
            Err(why) => println!("init: {} not seeded — {}.", workflow::PATH, why),
        }
    }

    // spec: installer/SPEC.md §The gate binary — the write comes after every config seam and
    // before the generation step, which spawns this binary: the knob must name it and the file
    // must be there.
    // spec: installer/SPEC.md §The install boundary — the placement is the `--install
    // place-artifact` op called in-process: one derivation, two callers, this arm and that flag.
    // spec: installer/SPEC.md §What init seeds — the vendored tree's kit-root set is DECLARED and
    // not left to the on-disk predicate, and the declared set is the selected kit set, the same
    // value the manifest records
    // spec: installer/SPEC.md §The manifest — the publisher's SPEC base travels in the stamp and
    // reaches the consumer through the same seam
    let src = placed.path.to_string_lossy().into_owned();
    let placement = install::Placement {
        root: root.clone(),
        src: &src,
        dest: &artifact_dest,
        seam_bin: &seam_bin,
        seam: &seam,
        declared: &declared,
        recipe_add: &seam_add,
        recipe_retire: &seam_retire,
        target: &placed.target,
        digest: &artifact_digest,
        untracked,
        force: f.force,
        dry: f.dry,
    };
    let recorded = install::Recorded::read(&lock_path).map_err(|e| refuse(e, "", exit::INPUT))?;
    let existing = std::fs::read_to_string(root.join(&seam)).ok();
    if !personal && private_seam(&root, &placement, &prior, existing.as_deref()) {
        keep_unstaged(&seam, &mut r);
    }
    // spec: installer/SPEC.md §Placement — a seam init never wrote, or one `--force` takes back, says
    // what the merge sets and what it replaces
    let why = match prior.get(&seam) {
        None => Some("was not written by init, so init merges its own knobs into it and keeps every other line"),
        Some(h) if f.force && !lock::hash(&root.join(&seam)).is_ok_and(|got| got == *h) => {
            Some("has changed since init wrote it, so --force puts init's own knobs back and keeps every other line")
        }
        Some(_) => None,
    };
    if let (Some(existing), Some(why)) = (&existing, why) {
        let text = install::seam_text_with(Some(existing), &seam_bin, &declared, &seam_retire, &seam_add);
        let (set, replaced) = (merged_knobs(existing, &text, &declared), merged_knobs(&text, existing, &declared));
        if !set.is_empty() || !replaced.is_empty() {
            println!("\n{} {}:", seam, why);
            set.iter().for_each(|l| println!("  set:  {}", l));
            replaced.iter().for_each(|l| println!("  replaced: {}", l.trim()));
        }
    }
    let place_records = install::place(&placement, &recorded)
        .map_err(|e| refuse(format!("the gate binary could not be placed: {}", e), "", exit::TOOL))?;
    for line in place_records {
        let mut fields = line.split('\t');
        match (fields.next(), fields.next(), fields.next()) {
            (Some("own"), Some(p), _) => {
                if !r.is_written.contains(p) {
                    r.record(p, None);
                }
            }
            (Some("kept"), Some(p), h) => {
                if p == seam {
                    let kept = std::fs::read_to_string(root.join(p)).unwrap_or_default();
                    let stale = payload_recipe::stale_kit_dirs(&kept, p, &profile::payload_kits(&pkg.root), &kits);
                    payload_recipe::report_kept_seam(p, &payload_recipe::missing(&kept, &seam_add), &stale);
                }
                r.changed.push(p.to_string());
                if !r.is_written.contains(p) {
                    r.record(p, h);
                }
            }
            _ => {}
        }
    }
    // spec: installer/SPEC.md §The binary mode — the moves between modes and the local-overlay line
    // a host whose suffix the seam's path lacks is owed
    if let Some(b) = &retired_bin {
        prior.remove(b);
        if !f.dry {
            if !personal {
                super::git_batched(&root, &["rm", "--cached", "--quiet", "--ignore-unmatch"], std::slice::from_ref(b))
                    .map_err(|e| refuse(format!("could not drop {} from the index: {}", b, e), "", exit::TOOL))?;
            }
            std::fs::remove_file(root.join(b))
                .map_err(|e| refuse(format!("could not remove {}: {}", b, e), "", exit::TOOL))?;
        }
    }
    let dropped_bin_dir = !untracked && was_untracked && root.join(&bin_dir).is_dir();
    if dropped_bin_dir && !f.dry {
        std::fs::remove_dir_all(root.join(&bin_dir))
            .map_err(|e| refuse(format!("could not remove {}: {}", bin_dir, e), "", exit::TOOL))?;
    }
    if seam_bin != artifact_dest {
        println!(
            "\n{} names {}, and this host's gate binary is {} — set GATE_SDK_NATIVE_BIN = {} in {}/gate-sdk-config.local.knobs.",
            seam, seam_bin, artifact_dest, artifact_dest, gates_dir
        );
    }

    // spec: installer/SPEC.md §What init seeds — the scratch directory is made, self-ignored, once
    // the seam names it, and is recorded nowhere: git never sees it
    if !f.dry {
        let scratch = knob_at(&root, "GATE_SDK_TMP_DIR")?;
        if !crate::walk::names_cwd(Path::new(&scratch)) {
            let _ = crate::walk::make_scratch(root.join(&scratch));
        }
    }

    // spec: installer/SPEC.md §init — the generated projection is produced by the vendored tool
    // itself, never restated by the installer: the graph emitter is gate-sdk's, so a consumer's
    // artifact is the one their own gate-sdk makes.
    let page = if f.dry || !page_read { None } else { Some(run_vendored(&root, &artifact_dest, &["--emit", "graph"])?) };
    let (at, rostered) = (root.join(&graph), in_tree(&root, &graph));
    let page_held = page.as_ref().is_some_and(|body| std::fs::read(&at).is_ok_and(|had| had == *body));
    let page_row = rostered.clone().filter(|_| page_held);
    if !page_read {
        // spec: installer/SPEC.md §init — a recorded page no gate reads is named and its row dropped
        if let Some(p) = rostered.filter(|p| at.is_file() && prior.remove(p).is_some()) {
            println!("init: {} — no registered check reads it and init no longer regenerates it; it can be deleted.", p);
        }
    } else if !f.force && page_is_yours(&root, &at, rostered.is_some(), &prior, page.as_deref()) {
        r.unwritten.push(rostered.unwrap_or(graph));
        r.kept_page = true;
    } else {
        if let Some(body) = &page {
            if let Some(parent) = at.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            install::write_atomically(&at, body)
                .map_err(|e| refuse(format!("could not write {}: {}", at.display(), e), "", exit::TOOL))?;
        }
        if let Some(p) = rostered {
            r.record(&p, None);
        }
    }
    if let Some(old) = &prior_roster {
        print!("{}", upgrade_view(&locked_version, old.as_deref(), crate::emit::feature_roster::rows_at(&root)));
    }

    let mut stage = carry_forward(&root, &prior, &mut r);

    let manifest_text = |r: &Roster| -> String {
        let mut e = identity(&version, &commit, &profile_name, &kits);
        // spec: installer/SPEC.md §The manifest — `recipes` is absent, never empty, when none applies
        if !recipe_names.is_empty() {
            e = e.ident("recipes", &recipe_names.join(" "));
        }
        // spec: installer/SPEC.md §The manifest — `selection` is absent, never empty, when none applies
        e = e.lists("selection", &chosen.lists());
        e = if untracked {
            e.ident("binary", UNTRACKED).digests(&digests)
        } else {
            e.artifact(&placed.target, &artifact_digest)
        };
        // spec: installer/SPEC.md §The manifest — `libc` is absent for `auto`
        if musl {
            e = e.ident("libc", lock::MUSL);
        }
        with_files(e, &root, r, f.dry)
    };

    if f.dry {
        println!(
            "checkwright init --dry-run (profile: {}, version: {})\n",
            profile_name, version
        );
        println!("would vendor {} kit(s): {}", kits.len(), kits.join(" "));
        // spec: installer/SPEC.md §Payload recipes — the dry plan names the composed seams and the
        // dropped gates the real run writes, read off the same composition
        if !recipe_names.is_empty() {
            println!("would apply payload recipe(s): {}", recipe_names.join(" "));
            for (dest, _) in &composed {
                println!("  composes {} from its template and the recipes' lines", dest);
            }
            if !seam_add.is_empty() {
                println!("  composes {} with the recipes' lines", seam);
            }
            if !dropped.is_empty() {
                let names: Vec<String> = dropped.iter().cloned().collect();
                println!("  drops from {}: {}", gates_list, names.join(" "));
            }
        }
        // spec: installer/SPEC.md §Selecting kits and gates — the dry plan names the selection and
        // the gates it adds and drops, read off the same composition
        if !chosen.is_empty() {
            println!("would apply the selection: {}", chosen.summary());
            let added: Vec<&String> = chosen.with_gates.iter().filter(|g| !dropped.contains(*g)).collect();
            if !added.is_empty() {
                println!("  adds to {}: {}", gates_list, added.iter().map(|g| g.as_str()).collect::<Vec<_>>().join(" "));
            }
            if !chosen.without_gates.is_empty() {
                println!("  drops from {}: {}", gates_list, chosen.without_gates.join(" "));
            }
        }
        println!("would write {} file(s), including:", stage.len() + 1);
        // spec: installer/SPEC.md §init — a registry the claim keeps is planned under the kept heading alone
        if stage.contains(&gates_list) {
            println!("  {}", gates_list);
        }
        println!("  {}", lock::FILE);
        for kit in &kits {
            let files = super::files_under(&pkg.payload.join(kit)).unwrap_or_default();
            println!("  {}/ ({} files)", kit, files.len());
        }
        println!(
            "\nwould place the {} gate binary at {} (digest verified against the payload sidecar)",
            placed.target, artifact_dest
        );
        if untracked {
            println!("  untracked: {} ignores itself, so git never sees the binary", bin_dir);
            print!("{}", lost_targets(&locked_digests, &digests, &version));
        }
        if let Some(b) = &retired_bin {
            println!("  would drop {} from the index and the tree", b);
        }
        if dropped_bin_dir {
            println!("  would remove {}", bin_dir);
        }
        if let Some(kept) = &kept_registry {
            let unmeasured: Vec<(String, String)> = fresh.iter().map(|g| (g.clone(), "not measured: dry run".to_string())).collect();
            print!("{}", payload_recipe::new_members_report(&gates_list, reads_declarations(kept), &unmeasured));
        }
        report_kept_files(&r, true);
        print!("{}", outside_listing(&outside, &chosen, personal));
        println!("\n{} that would be written:", lock::FILE);
        print!("{}", manifest_text(&r));
        if personal {
            let ex = personal::exclude(&root).map_err(|e| refuse(e, "", exit::TOOL))?;
            let block = personal::body(&root, &r.written, &kits).map_err(|e| refuse(e, "", exit::TOOL))?;
            let wt = personal::worktree(&root).map_err(|e| refuse(e, "", exit::TOOL))?;
            let (begin, end) = personal::markers(wt.key.as_deref());
            println!("\nwould write this block to {}:", ex.shown);
            print!("{}\n{}{}\n", begin, block, end);
        }
        println!("\nDRY RUN: nothing was written.");
        return Ok(0);
    }

    let text = manifest_text(&r);
    let held = std::fs::read_to_string(&lock_path).unwrap_or_default();
    if !page_row.is_some_and(|p| lock::differs_by_one_hash(&held, &text, &p)) {
        install::write_atomically(&lock_path, text.as_bytes())
            .map_err(|e| refuse(format!("could not write {}: {}", lock::FILE, e), "", exit::TOOL))?;
    }
    r.written.push(lock::FILE.to_string());
    stage.push(lock::FILE.to_string());
    if let Some(kept) = &kept_registry {
        if declare_new(&root, &gates_list, kept, &fresh, &artifact_dest, &version)? {
            if !personal && ignored_untracked(&root, &gates_list) {
                keep_unstaged(&gates_list, &mut r);
            }
            stage.push(gates_list.clone());
        }
    }
    stage.retain(|p| !r.unstaged.contains(p));

    report_kept_files(&r, false);
    print!("{}", outside_listing(&outside, &chosen, personal));
    if untracked {
        print!("{}", lost_targets(&locked_digests, &digests, &version));
    }
    update_check_statement(&root, &gates_dir);

    let phrase = profile_phrase(&profile_name, &profile_kits, &kits);
    let lists: Vec<String> = knob_at(&root, "GATE_SDK_MSG_PATTERN_FILES")?
        .split_whitespace()
        .map(|p| in_tree(&root, p).unwrap_or_else(|| p.to_string()))
        .collect();
    let shipped = |g: &str| recipe::declares(&pkg.payload, &kits, g, &|_| true);
    let own = own_work_line(&chosen, &registered(&left_registry), &shipped, &lists.join(" "), &gates_dir);
    if personal {
        let ex = personal::write(&root, &r.written, &kits)
            .map_err(|e| refuse(format!("could not write the personal install's exclude block: {}", e), "", exit::TOOL))?;
        for line in &ex.said {
            println!("{}", line);
        }
        println!(
            "INIT: vendored {} kit(s) at the {} (v{}) as a personal install, excluded in {} — nothing staged or committed.",
            kits.len(),
            phrase,
            version,
            ex.shown
        );
        follow_up(&mut std::io::stdout(), &artifact_dest, true, away(&root), own.as_deref());
        return Ok(0);
    }

    super::stage_own(&root, &stage)
        .map_err(|e| refuse(format!("could not stage the vendored files: {}", e), "", exit::TOOL))?;

    // spec: installer/SPEC.md §init — idempotence is a property of the tree, so a re-run that
    // changed nothing exits clean rather than on an empty commit. The predicate reads the index and
    // stays the guard on whether a commit is attempted at all.
    let message = vendoring_message(&phrase, &version);
    if super::git_code(&root, &["diff", "--cached", "--quiet"]) == Some(0) {
        // spec: installer/SPEC.md §init — a run init considers a no-op still commits what it
        // rewrote, so this asks what the predicate above cannot: whether the roster differs from the
        // committed tree. `--no-commit` is exempt, having waived the attribution it rests on.
        if f.commit {
            let residue_status = super::git_batched(&root, &["status", "--porcelain"], &r.written)
                .map_err(|e| refuse(format!("could not read the install's own status: {}", e), "", exit::TOOL))?;
            if !String::from_utf8_lossy(&residue_status).trim().is_empty() {
                personal::tracked(&root, &r.written).and_then(|own| super::stage_own(&root, &own)).map_err(|_| {
                    refuse(
                        "could not stage the files init rewrote but left out of the vendoring commit",
                        "",
                        exit::TOOL,
                    )
                })?;
                if super::git_code(&root, &["diff", "--cached", "--quiet"]) != Some(0) {
                    let listed = super::git_capture(&root, &["diff", "--cached", "--name-only"])
                        .unwrap_or_default();
                    let residue = listed.lines().filter(|l| !l.is_empty()).count();
                    super::commit_or_refuse(&root, &message, &failed(&kits))?;
                    println!(
                        "INIT: already at the {} (v{}) — {} file(s) checked; {} that init had rewritten were uncommitted and are now committed.",
                        phrase, version, r.written.len(), residue
                    );
                    return Ok(0);
                }
            }
        }
        println!(
            "INIT: already at the {} (v{}) — {} file(s) checked, nothing to change and nothing it rewrote left uncommitted.",
            phrase, version, r.written.len()
        );
        return Ok(0);
    }

    if f.commit {
        // spec: installer/SPEC.md §init — the commit is the distribution model, not a
        // convenience: vendored-and-committed is what makes the tree auditable, so leaving it dirty
        // would hand the adopter the step that does the proving.
        let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
        if let Some(code) = commit_vendoring(&root, &message, &kits, &artifact_dest, own.as_deref(), &mut out, &mut err) {
            return Ok(code);
        }
        println!(
            "INIT: vendored {} kit(s) at the {} (v{}) and committed them.",
            kits.len(),
            phrase,
            version
        );
    } else {
        println!(
            "INIT: vendored {} kit(s) at the {} (v{}) and staged them — --no-commit, so the commit is yours.",
            kits.len(),
            phrase,
            version
        );
    }

    follow_up(&mut std::io::stdout(), &artifact_dest, false, away(&root), own.as_deref());
    Ok(0)
}

// spec: installer/SPEC.md §init — `--dry-run` walks the same seeding arms the real run does, each
// arm withholding its write under `dry`: a second prediction of what the arms write is the
// divergence that rule exists to prevent.
// spec: installer/SPEC.md §What init seeds — the agent file is seeded once over the whole kit set
// rather than once per kit that needs it, because its guard is the file's absence.
#[allow(clippy::too_many_arguments)]
fn seed_kit(
    root: &Path,
    kit: &str,
    kit_payload: &Path,
    agent: &str,
    declined: &[String],
    required: &dyn Fn(&str) -> bool,
    prior: &BTreeMap<String, String>,
    f: &Flags,
    r: &mut Roster,
) -> Result<(), Refusal> {
    if !r.is_written.contains(agent) && seed_agent(root, agent, f.dry)? {
        // spec: installer/SPEC.md §What init seeds — a seed-once surface is written only where
        // absent, so it is recorded unclaimed: a claim after the write would read init's own fresh
        // body against a prior seed's hash and report it as the adopter's change.
        r.record(agent, None);
    }
    let at = recipe::At { dry: f.dry, declined, agent, required };
    for seeded in recipe::seed(kit, kit_payload, root, &at).map_err(|e| refuse(e, "", exit::TOOL))? {
        match seeded {
            recipe::Seeded::Path(p) => r.record(&p, None),
            recipe::Seeded::Agent => {
                r.private.as_deref().into_iter().for_each(say_private);
                r.record(agent, None)
            }
            recipe::Seeded::Declined(p) => println!("{}", selection::declined_line(&p)),
            recipe::Seeded::Plan(src, dest) => copy_in(root, Path::new(&src), &dest, prior, Copied::EveryRun, f, r)?,
        }
    }
    Ok(())
}

// spec: installer/SPEC.md §The doctrine installs — doctrine-kit alone, its agent-file block
// and the manifest, staged and never committed; nothing else init writes is written
fn vendor_doctrine(pkg: &Package, f: &Flags, root: &Path) -> Result<i32, Refusal> {
    let (version, commit) = stamp(pkg)?;
    let lock_path = lock::path(root);
    let prior: BTreeMap<String, String> = match recorded(&lock_path, &version, f.force)? {
        Some(m) => m.files().into_iter().collect(),
        None => BTreeMap::new(),
    };
    let kits = vec![DOCTRINE_KIT.to_string()];
    floor(pkg, &kits, Vec::new(), &super::gates_dir()?)?;
    let agent = super::agent_file(root)?;
    let kit_payload = pkg.payload.join(DOCTRINE_KIT);
    let files = super::files_under(&kit_payload).unwrap_or_default();
    let mut planned = vec![lock::FILE.to_string()];
    for rel in &files {
        let dest = format!("{}/{}", DOCTRINE_KIT, rel);
        no_link(root, &dest)?;
        planned.push(dest);
    }
    directory_conflict(root, &planned)?;
    if !f.force {
        untracked_conflict(root, &kit_sources(pkg, &kits), &prior)?;
    }
    agent_file_resolves(root, &agent)?;

    let mut r = Roster::new();
    r.private = private_agent(root, &agent);
    vendor_kits(pkg, root, &kits, "the doctrine-only install", &prior, f, &mut r)?;
    seed_kit(root, DOCTRINE_KIT, &kit_payload, &agent, &[], &|_| true, &prior, f, &mut r)?;
    let mut stage = carry_forward(root, &prior, &mut r);
    let text = with_files(identity(&version, &commit, DOCTRINE_ONLY, &kits), root, &r, f.dry);

    if f.dry {
        println!("checkwright init --dry-run ({}, version: {})\n", DOCTRINE_ONLY, version);
        println!("would vendor 1 kit(s): {}", DOCTRINE_KIT);
        println!("would write {} file(s), including:", stage.len() + 1);
        println!("  {}", lock::FILE);
        println!("  {}/ ({} files)", DOCTRINE_KIT, files.len());
        if stage.contains(&agent) {
            println!("  {}", agent);
        }
        report_kept_files(&r, true);
        println!("\n{} that would be written:", lock::FILE);
        print!("{}", text);
        println!("\nDRY RUN: nothing was written.");
        return Ok(0);
    }

    // spec: installer/SPEC.md §The doctrine installs — nothing to change is a manifest unchanged
    // and no written path differing from the index, so a staged prior run reads as unchanged
    let status = super::git_batched(root, &["status", "--porcelain", "-z", "--no-renames"], &stage)
        .map_err(|e| refuse(format!("could not read the install's own status: {}", e), "", exit::TOOL))?;
    let entries = crate::listing::decode(&status)
        .map_err(|e| refuse(format!("could not read the install's own status: {}", e.text()), "", exit::TOOL))?;
    let moved = entries.iter().any(|entry| entry.as_bytes().get(1).is_some_and(|b| *b != b' '));
    let changed = moved || std::fs::read(&lock_path).ok().as_deref() != Some(text.as_bytes());
    install::write_atomically(&lock_path, text.as_bytes())
        .map_err(|e| refuse(format!("could not write {}: {}", lock::FILE, e), "", exit::TOOL))?;
    stage.push(lock::FILE.to_string());
    report_kept_files(&r, false);
    super::stage_own(root, &stage)
        .map_err(|e| refuse(format!("could not stage the vendored files: {}", e), "", exit::TOOL))?;
    if !changed {
        println!(
            "INIT: already at the {} install (v{}) — {} file(s) checked, nothing to change.",
            DOCTRINE_ONLY,
            version,
            r.written.len() + 1
        );
        return Ok(0);
    }
    println!("INIT: vendored {} (v{}) as the {} install and staged it.", DOCTRINE_KIT, version, DOCTRINE_ONLY);
    println!("init: {} — staged, not committed; commit it under your own message.", DOCTRINE_ONLY);
    Ok(0)
}

// spec: installer/SPEC.md §What init seeds — the seeded agent file carries the section heading
// context-kit's brevity gate reads by default, so the gate an adopter registers with
// `--with-gate` has the surface it was pointed at from the first commit.
// spec: installer/SPEC.md §uninstall — the removal reads this same text to know a file init created
pub(super) fn agent_seed(agent: &str) -> String {
    format!(
        "# {}\n\nResident instructions for agent sessions in this repository.\n\n## Shared conventions\n\n- **Terse:** one line per rule here; the mechanism behind the pointer.\n",
        file_name(agent)
    )
}

// spec: installer/SPEC.md §What init seeds — the agent file seeded where absent, `true` when this
// run seeds it
fn seed_agent(root: &Path, agent: &str, dry: bool) -> Result<bool, Refusal> {
    if agent.is_empty() || root.join(agent).is_file() {
        return Ok(false);
    }
    let body = agent_seed(agent);
    if !dry {
        // spec: installer/SPEC.md §What init seeds — a nested agent file's absent parent is created,
        // as every create-once seed's is
        if let Some(parent) = root.join(agent).parent() {
            std::fs::create_dir_all(parent).map_err(|e| refuse(format!("could not seed {}: {}", agent, e), "", exit::TOOL))?;
        }
        install::write_atomically(&root.join(agent), body.as_bytes())
            .map_err(|e| refuse(format!("could not seed {}: {}", agent, e), "", exit::TOOL))?;
    }
    Ok(true)
}

// spec: installer/SPEC.md §The doctrine installs — the block's link: the payload's `DOCTRINE.md` at
// the stamped commit on the package's repository, `git+` and `.git` dropped
const REFERENCED: &str = "doctrine-kit/DOCTRINE.md";
const LINK_HOST: &str = "https://github.com/";

fn reference_link(url: &str, commit: &str) -> Result<String, Refusal> {
    let elsewhere = "--doctrine-only vendors the doctrine instead.";
    if url.is_empty() {
        return Err(refuse(
            "this package's package.json carries no repository.url",
            format!("--doctrine-reference links the doctrine on the package's own repository, and this package names none; {}", elsewhere),
            exit::REFUSED,
        ));
    }
    let repo = url.strip_prefix("git+").unwrap_or(url);
    let repo = repo.strip_suffix(".git").unwrap_or(repo).trim_end_matches('/');
    if !repo.strip_prefix(LINK_HOST).is_some_and(|rest| !rest.is_empty()) {
        return Err(refuse(
            format!("this package's repository.url, {}, is no {} repository", url, LINK_HOST),
            format!("/blob/<commit>/ is that host's spelling of a file at a commit, and another forge spells it its own way; {}", elsewhere),
            exit::REFUSED,
        ));
    }
    if commit.is_empty() {
        return Err(refuse(
            "this package carries no commit stamp",
            format!("the link names the commit the pack step stamps, and a package without one was not assembled by it; {}", elsewhere),
            exit::REFUSED,
        ));
    }
    Ok(format!("{}/blob/{}/{}", repo, commit, REFERENCED))
}

// spec: installer/SPEC.md §The doctrine installs — the agent file's block alone and the manifest,
// staged and never committed; nothing of doctrine-kit is vendored
fn reference_doctrine(pkg: &Package, f: &Flags, root: &Path) -> Result<i32, Refusal> {
    let (version, commit) = stamp(pkg)?;
    let link = reference_link(&read_package_field(pkg, &["repository", "url"]), &commit)?;
    let doctrine = pkg.payload.join(REFERENCED);
    if !doctrine.is_file() {
        return Err(refuse(
            format!("this package's payload carries no {}", REFERENCED),
            "the block's digest is derived from the payload's own doctrine; a payload without one was not assembled by the pack step.",
            exit::INPUT,
        ));
    }
    let lock_path = lock::path(root);
    let prior: BTreeMap<String, String> = match recorded(&lock_path, &version, f.force)? {
        Some(m) => m.files().into_iter().collect(),
        None => BTreeMap::new(),
    };
    floor(pkg, &[], Vec::new(), &super::gates_dir()?)?;
    let agent = super::agent_file(root)?;
    agent_file_resolves(root, &agent)?;

    let private = private_agent(root, &agent);
    private.as_deref().into_iter().for_each(say_private);
    let seeded = seed_agent(root, &agent, f.dry)?;
    if !f.dry {
        // spec: doctrine-kit/SPEC.md §install-doctrine — the digest from the payload's file, the
        // link its published copy; findings go to stderr, as every install of the block reports them
        let report = crate::doctrine::install_in(root, &agent, &doctrine.to_string_lossy(), Some(&link))
            .map_err(|e| refuse(format!("could not write the doctrine block into {}: {}", agent, e), "", exit::TOOL))?;
        for finding in &report.findings {
            eprintln!("install-doctrine: {}", finding);
        }
    }
    let mut r = Roster::new();
    r.private = private.clone();
    carry_forward(root, &prior, &mut r);
    let text = with_files(identity(&version, &commit, DOCTRINE_REFERENCE, &[]), root, &r, f.dry);

    if f.dry {
        println!("checkwright init --dry-run ({}, version: {})\n", DOCTRINE_REFERENCE, version);
        println!("would vendor no kit; the doctrine block would link {}", link);
        println!("would write 2 file(s):");
        println!("  {}", lock::FILE);
        let how = if seeded { "seeded, then its doctrine block" } else { "its doctrine block" };
        println!("  {} ({})", agent, how);
        println!("\n{} that would be written:", lock::FILE);
        print!("{}", text);
        println!("\nDRY RUN: nothing was written.");
        return Ok(0);
    }

    // spec: installer/SPEC.md §The doctrine installs — nothing to change is a manifest unchanged and
    // neither written path differing from the index, so a staged prior run reads as unchanged
    let mut stage: Vec<String> = [&agent].into_iter().filter(|_| private.is_none()).cloned().collect();
    let status = super::git_batched(root, &["status", "--porcelain", "-z", "--no-renames"], &stage)
        .map_err(|e| refuse(format!("could not read the install's own status: {}", e), "", exit::TOOL))?;
    let entries = crate::listing::decode(&status)
        .map_err(|e| refuse(format!("could not read the install's own status: {}", e.text()), "", exit::TOOL))?;
    let moved = entries.iter().any(|entry| entry.as_bytes().get(1).is_some_and(|b| *b != b' '));
    let changed = moved || seeded || std::fs::read(&lock_path).ok().as_deref() != Some(text.as_bytes());
    install::write_atomically(&lock_path, text.as_bytes())
        .map_err(|e| refuse(format!("could not write {}: {}", lock::FILE, e), "", exit::TOOL))?;
    stage.push(lock::FILE.to_string());
    super::stage_own(root, &stage)
        .map_err(|e| refuse(format!("could not stage the doctrine block: {}", e), "", exit::TOOL))?;
    if !changed {
        println!(
            "INIT: already at the {} install (v{}) — {} file(s) checked, nothing to change.",
            DOCTRINE_REFERENCE,
            version,
            stage.len()
        );
        return Ok(0);
    }
    let staged = if private.is_some() { lock::FILE } else { "it" };
    println!("INIT: wrote the doctrine block into {} (v{}) as the {} install and staged {}.", agent, version, DOCTRINE_REFERENCE, staged);
    println!("init: {} — staged, not committed; commit it under your own message.", DOCTRINE_REFERENCE);
    Ok(0)
}

// spec: installer/SPEC.md §The manifest — ownership ends when the file leaves the tree and at no
// other moment; the staged set is what this run wrote, never a carried file, which would fold an
// adopter's file into the vendoring commit
fn carry_forward(root: &Path, prior: &BTreeMap<String, String>, r: &mut Roster) -> Vec<String> {
    for (p, h) in prior {
        if !r.is_written.contains(p) && root.join(p).is_file() {
            r.record(p, Some(h));
        }
    }
    r.written.iter().filter(|p| !r.carried.contains_key(*p)).cloned().collect()
}

// spec: installer/SPEC.md §The manifest — an identity field is present exactly when the caller
// supplied it; an empty commit written as "" would be a placeholder standing in for an omission
fn identity(version: &str, commit: &str, profile_name: &str, kits: &[String]) -> lock::Emit {
    let e = lock::Emit::new().ident("version", version).ident("profile", profile_name).ident("kits", &kits.join(" "));
    if commit.is_empty() {
        e
    } else {
        e.ident("commit", commit)
    }
}

// spec: installer/SPEC.md §The manifest — each roster row at the hash init wrote, a carried one at
// its recorded hash and a dry run's unwritten one pending
fn with_files(mut e: lock::Emit, root: &Path, r: &Roster, dry: bool) -> String {
    let pending: Vec<bool> = r.written.iter().map(|p| dry && !root.join(p).is_file()).collect();
    let fresh: Vec<PathBuf> = r
        .written
        .iter()
        .zip(&pending)
        .filter(|(p, pend)| !r.carried.contains_key(*p) && !**pend)
        .map(|(p, _)| root.join(p))
        .collect();
    let mut hashes = lock::hash_all(&fresh).into_iter();
    for (p, pend) in r.written.iter().zip(&pending) {
        let h = match r.carried.get(p) {
            Some(h) => h.clone(),
            None if *pend => "(pending)".to_string(),
            None => hashes.next().unwrap_or_default(),
        };
        e = e.file(p, &h);
    }
    e.render()
}

// spec: installer/SPEC.md §init — the files a run kept, each under its own heading with `--force`
// as the remedy, the dry plan's from the same walk
fn report_kept_files(r: &Roster, dry: bool) {
    if !r.changed.is_empty() {
        if dry {
            println!("\nwould leave {} changed file(s) alone (--force to overwrite):", r.changed.len());
        } else {
            println!("\n{} file(s) have changed since init wrote them and were left alone:", r.changed.len());
        }
        for p in &r.changed {
            println!("  {}", p);
        }
        if !dry {
            println!("  help: review the differences; re-run with --force to take the packaged version.\n");
        }
    }
    if !r.unwritten.is_empty() {
        if dry {
            println!("\nwould keep {} file(s) init did not write (--force to overwrite):", r.unwritten.len());
        } else {
            println!("\n{} file(s) init did not write were kept:", r.unwritten.len());
        }
        for p in &r.unwritten {
            println!("  {}", p);
        }
        if !dry {
            println!("  help: re-run with --force to take the packaged version.");
            if r.kept_page {
                println!("  help: check-graph reads the graph page at the path GATE_SDK_GRAPH_ARTIFACT names, so it fails on your file there; point that knob at another path to keep both.");
            }
            println!();
        }
    }
}

// spec: installer/SPEC.md §init — a destination reaching through a link is refused before the first write
fn no_link(root: &Path, dest: &str) -> Result<(), Refusal> {
    let link = super::link_below(root, dest).map_err(|e| refuse(format!("could not read where {} lands: {}", dest, e), "", exit::INPUT))?;
    match link {
        None => Ok(()),
        Some(at) => Err(refuse(
            format!("{} reaches through a link at {}", dest, at),
            "init writes each file at its own path, never through a link or junction, which could land it outside this repository. Replace the link with the directory or file itself, or remove it, then re-run.",
            exit::REFUSED,
        )),
    }
}

fn kit_sources(pkg: &Package, kits: &[String]) -> Vec<(String, PathBuf)> {
    kits.iter()
        .flat_map(|kit| {
            let from = pkg.payload.join(kit);
            super::files_under(&from).unwrap_or_default().into_iter().map(move |rel| (format!("{}/{}", kit, rel), from.join(&rel)))
        })
        .collect()
}

// spec: installer/SPEC.md §init — the kit directories copied in on their claims; `named` is what
// the refusal of a kit the payload lacks says names it
fn vendor_kits(
    pkg: &Package,
    root: &Path,
    kits: &[String],
    named: &str,
    prior: &BTreeMap<String, String>,
    f: &Flags,
    r: &mut Roster,
) -> Result<(), Refusal> {
    // spec: installer/SPEC.md §The manifest — the kit files' hashes are taken before the first kit copy
    let kit_prior: Vec<(String, PathBuf)> = prior
        .keys()
        .filter(|p| kits.iter().any(|k| crate::walk::under(k, p)))
        .map(|p| (p.clone(), root.join(p)))
        .filter(|(_, file)| file.is_file())
        .collect();
    let kit_files: Vec<PathBuf> = kit_prior.iter().map(|(_, file)| file.clone()).collect();
    let known: BTreeMap<String, String> = kit_prior.into_iter().map(|(p, _)| p).zip(lock::hash_all(&kit_files)).collect();
    for kit in kits {
        let kit_payload = pkg.payload.join(kit);
        if !kit_payload.is_dir() {
            return Err(refuse(
                format!("{} names {}, which this payload does not carry", named, kit),
                "the payload's kit set is derived from the source tree at pack time; a profile naming a kit that is not there is a roster that has drifted.",
                exit::REFUSED,
            ));
        }
        // spec: installer/SPEC.md §What init seeds — the count is asserted rather than trusted:
        // a failed enumeration and an empty kit reach this loop identically, so the next construct
        // that fails on an untested host would again install a tree silently missing a kit.
        let files = super::files_under(&kit_payload).map_err(|e| refuse(e, "", exit::INPUT))?;
        if files.is_empty() {
            return Err(refuse(
                format!("the payload carries {} but enumerating its files produced nothing", kit),
                format!("a kit directory this payload ships is never empty, so either the package is damaged or this host refused the walk. Re-install the package; if it still refuses, report what this prints: ls -R {}", kit_payload.display()),
                exit::INPUT,
            ));
        }
        for rel in files {
            let dest = format!("{}/{}", kit, rel);
            let hashed = known.get(&dest).map(String::as_str);
            copy_in(root, &kit_payload.join(&rel), &dest, prior, Copied::Kit(hashed), f, r)?;
        }
    }
    Ok(())
}

// spec: installer/SPEC.md §Payload recipes — a member this run adds: a declaration the payload
// vendors under a selected kit's `checks/` onto a path absent before the run, which the registry on
// disk neither registers nor declares, in payload order
fn new_members(root: &Path, payload: &Path, kits: &[String], registry: &str) -> Result<Vec<String>, Refusal> {
    let registered: BTreeSet<String> = crate::registry::members(registry).iter().map(|m| m.trim().to_string()).collect();
    let declared: BTreeSet<String> = crate::registry::unregistered_declarations(registry).into_iter().map(|(n, _)| n).collect();
    let mut out = Vec::new();
    for kit in kits {
        let kit_payload = payload.join(kit);
        if !kit_payload.is_dir() {
            continue;
        }
        for rel in super::files_under(&kit_payload).map_err(|e| refuse(e, "", exit::INPUT))? {
            let Some(name) = rel.strip_prefix("checks/").and_then(|n| n.strip_suffix(".gate")).filter(|n| !n.contains('/')) else {
                continue;
            };
            let absent = std::fs::symlink_metadata(root.join(kit).join(&rel)).is_err();
            if absent && !registered.contains(name) && !declared.contains(name) {
                out.push(name.to_string());
            }
        }
    }
    Ok(out)
}

// spec: installer/SPEC.md §Payload recipes — the kept registry registers a reader of the
// `# unregistered:` form, so the battery refuses a commit without the new members' lines
fn reads_declarations(registry: &str) -> bool {
    crate::registry::members(registry).iter().any(|m| crate::registry::UNREGISTERED_READERS.contains(&m.trim()))
}

// spec: installer/SPEC.md §Payload recipes — each new member measured, declared where the kept
// registry reads the declaration and reported either way; true when the registry was written
fn declare_new(root: &Path, registry: &str, kept: &str, fresh: &[String], artifact: &str, version: &str) -> Result<bool, Refusal> {
    if fresh.is_empty() {
        return Ok(false);
    }
    let bin = crate::walk::onto(root, artifact);
    let measured: Vec<(String, String)> = fresh.iter().map(|g| (g.clone(), measure(root, &bin, g))).collect();
    let read = reads_declarations(kept);
    if read {
        let eol = if kept.contains("\r\n") { "\r\n" } else { "\n" };
        let mut text = kept.to_string();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push_str(eol);
        }
        for (g, result) in &measured {
            text.push_str(&format!("# unregistered: {} — {}{}", g, measured_reason(version, result), eol));
        }
        install::write_atomically(&root.join(registry), text.as_bytes())
            .map_err(|e| refuse(format!("could not write {}: {}", registry, e), "", exit::TOOL))?;
    }
    print!("{}", payload_recipe::new_members_report(registry, read, &measured));
    Ok(read)
}

// spec: installer/SPEC.md §init — the `doctor` precondition over the kit set and gate set the run resolved
fn floor(pkg: &Package, kits: &[String], gates: Vec<String>, gates_dir: &str) -> Result<(), Refusal> {
    // spec: installer/SPEC.md §init — doctor is the last precondition and nothing is vendored yet,
    // so the derived audience is resolved over the PAYLOAD's kit roots; against the tree it would
    // resolve to nothing and stop `bash` binding at the one moment it has to.
    // spec: context-kit/SPEC.md §bin/env-probe — every payload kit, not the selected ones: the
    // audience is a fact about the kits, and the selection is what `owed` intersects it with
    let payload = &pkg.payload;
    let payload_roots: Vec<String> = profile::payload_kits(&pkg.root)
        .iter()
        .map(|k| crate::walk::child(payload, k).display().to_string())
        .collect();
    let derived = toolfloor::payload_audience_at(&payload.display().to_string(), &payload_roots, &crate::walk::sdk_root())
        .map_err(|e| refuse(format!("could not derive the bash audience: {}", e), "", exit::TOOL))?;
    let selection = toolfloor::Selection { kits: kits.to_vec(), gates, derived };
    let verdict = super::doctor::diagnose(Some(&selection), super::doctor::Caller::Init, gates_dir);
    if verdict.code != 0 {
        eprint!("{}{}", verdict.out, verdict.err);
        return Err(refuse(
            "the toolchain is below contract — refusing to install",
            "the floors above are what the gate battery needs to run, so installing first would leave you a vendored tree that cannot be checked. Fix them and re-run.",
            verdict.code,
        ));
    }
    Ok(())
}

// spec: installer/SPEC.md §init — the vendoring commit: `None` once made, else the exit status
// after the refusal and then the follow-up block, so the setup does not wait on a re-run
fn commit_vendoring(
    root: &Path,
    message: &str,
    kits: &[String],
    artifact_dest: &str,
    own: Option<&str>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<i32> {
    let refusal = super::commit_or_refuse_to(err, root, message, &failed(kits)).err()?;
    let code = super::report(err, "init", &refusal);
    follow_up(out, artifact_dest, false, away(root), own);
    Some(code)
}

// spec: installer/SPEC.md §init — the follow-up block is a STATED GRAMMAR with a named
// reader, not a layout choice: the consumer smoke parses it out of what this prints, so
// reflowing these lines reds that arm instead of silently un-covering the pair.
fn follow_up(out: &mut dyn Write, artifact_dest: &str, personal: bool, away: Option<&Path>, own: Option<&str>) {
    let front = follow_up_front_end(artifact_dest);
    let _ = writeln!(out);
    if let Some(top) = away {
        let _ = writeln!(out, "run the commands below at the repository's top level, {}", top.display());
    }
    let _ = writeln!(out, "next:");
    let _ = writeln!(out, "  {} --install-hooks   # place the pre-commit and commit-msg hooks in this clone", front);
    let _ = writeln!(out, "  {} --run             # the battery, green on what was just vendored", front);
    // spec: installer/SPEC.md §init — the proof step sits outside the block, unindented, so the
    // block's readers never run it; a personal install's names the personal proof
    if personal {
        let _ = writeln!(
            out,
            "then: this install is personal: the hooks and --run check your commits in this clone alone, and the project's CI runs none of it. {} --prove reports what it enforces here.",
            front
        );
    } else {
        let _ = writeln!(
            out,
            "then: {} --prove reports what this tree enforces and whether a task claimed done with no evidence is caught here.",
            front
        );
    }
    own.into_iter().for_each(|l| {
        let _ = writeln!(out, "{}", l);
    });
}

// spec: installer/SPEC.md §init — the checks for the user's own work the registry lacks: each one
// registered, declined or not shipped is left out with its clause, and none left prints no line
fn own_work_line(chosen: &Selection, members: &[String], shipped: &dyn Fn(&str) -> bool, list: &str, gates_dir: &str) -> Option<String> {
    let [message, terms, shellcheck] = ["check-commit-msg", "check-tree-terms", "check-shellcheck"]
        .map(|g| Some(g).filter(|g| shipped(g) && ![members, &chosen.without_gates].iter().any(|l| l.iter().any(|m| m == g))));
    let mut flags: Vec<String> = Some(chosen.summary()).filter(|s| !s.is_empty()).into_iter().collect();
    flags.extend([message, terms, shellcheck].into_iter().flatten().map(|g| format!("--with-gate {}", g)));
    let held: Vec<&str> = [message.map(|_| "commit messages"), terms.map(|_| "tracked files")].into_iter().flatten().collect();
    let text = (!held.is_empty()).then(|| format!("{} are held to {}", held.join(" and "), list));
    let scripts = shellcheck.map(|_| {
        let verb = if text.is_some() { "" } else { "are held " };
        format!("the scripts directly under {}/ {}to ShellCheck, which must be installed first", gates_dir, verb)
    });
    let clauses: Vec<String> = [text, scripts].into_iter().flatten().collect();
    (!clauses.is_empty()).then(|| format!("to check your own work: run init again with {} — {}.", flags.join(" "), clauses.join(", and ")))
}

// spec: installer/SPEC.md §init — the top level where the caller stands elsewhere in the tree, since
// the block's commands are spelled from it
fn away(root: &Path) -> Option<&Path> {
    match (crate::walk::canonicalize("."), crate::walk::canonicalize(root)) {
        (Some(here), Some(top)) if here != top => Some(root),
        _ => None,
    }
}

// spec: installer/SPEC.md §init — a source tree holds all three marks: a roster-named kit dir with
// a `SPEC.md`, `native/Cargo.toml`, and that manifest's package name equal to this binary's
// name; a name that does not parse holds the third mark too, and the refusal names it
fn source_tree(root: &Path, roster: &[String]) -> Option<String> {
    if !roster.iter().any(|k| crate::walk::child(&root.join(k), "SPEC.md").is_file()) {
        return None;
    }
    let toml = std::fs::read_to_string(crate::walk::child(root, "native/Cargo.toml")).ok()?;
    match crate::toml_line::package_string(&toml, "name") {
        Ok(Some(name)) if name == env!("CARGO_PKG_NAME") => Some("the work tree is a Checkwright source tree".to_string()),
        Ok(_) => None,
        Err(e) => Some(format!(
            "the work tree is a Checkwright source tree unless its crate's name says otherwise, and native/Cargo.toml's name does not parse: {}",
            e
        )),
    }
}

// spec: installer/SPEC.md §The personal install — a kit committing a process record is refused, and
// the help names the profiles whose kit sets pass the same test
fn refuse_process_records(pkg: &Package, kits: &[String]) -> Result<(), Refusal> {
    let record = |k: &String| recipe::process_record(k, &pkg.payload.join(k));
    let marked: Vec<String> = kits
        .iter()
        .filter_map(|k| record(k).map(|p| format!("{} ({})", k, p)))
        .collect();
    if marked.is_empty() {
        return Ok(());
    }
    let passing: Vec<String> = profile::names(&pkg.root)
        .into_iter()
        .filter(|p| profile::kits(&pkg.root, p).iter().all(|k| record(k).is_none()))
        .collect();
    Err(refuse(
        format!("a personal install carries no kit that commits a process record: {}", marked.join(", ")),
        format!(
            "the workflow commits its own record, and an excluded path cannot hold one; the profiles whose kits pass are {}.",
            passing.join(" ")
        ),
        exit::REFUSED,
    ))
}

// spec: installer/SPEC.md §What init seeds — the members of the registry this run writes, the set
// a requiring reader is looked for in
fn registered(registry: &str) -> Vec<String> {
    crate::registry::members(registry).iter().map(|m| m.trim().to_string()).collect()
}

// spec: installer/SPEC.md §The personal install — every path the run would write, read off the same
// plans the run walks: each kit file, the gates-directory files and the graph page where
// one is written, each create-once seed and the manifest
fn planned_paths(pkg: &Package, root: &Path, members: &[String], kits: &[String], fixed: &[&str], declined: &[String]) -> Result<Vec<String>, Refusal> {
    let mut out: Vec<String> = fixed.iter().map(|p| p.to_string()).collect();
    out.push(lock::FILE.to_string());
    let gates_dir = super::gates_dir()?;
    let agent = agent_for(pkg, root, kits, members)?;
    let required = |p: &str| requires_seed(pkg, root, kits, members, p);
    if !agent.is_empty() {
        out.push(agent.clone());
    }
    for kit in kits {
        let kit_payload = pkg.payload.join(kit);
        for rel in super::files_under(&kit_payload).map_err(|e| refuse(e, "", exit::INPUT))? {
            out.push(format!("{}/{}", kit, rel));
        }
        out.extend(recipe::config_seam_plan(&kit_payload, &gates_dir).into_iter().map(|(_, dest)| dest));
        let at = recipe::At { dry: true, declined, agent: &agent, required: &required };
        for s in recipe::seed(kit, &kit_payload, root, &at).map_err(|e| refuse(e, "", exit::TOOL))? {
            match s {
                recipe::Seeded::Path(p) | recipe::Seeded::Plan(_, p) => out.push(p),
                recipe::Seeded::Agent | recipe::Seeded::Declined(_) => {}
            }
        }
    }
    let queue_declined = declined.iter().any(|d| d == QUEUE_FILE);
    if recipe::queue_source(&pkg.payload, kits, members, &|n| knob_at(root, n).ok()).is_some() && !root.join(QUEUE_FILE).is_file() && !queue_declined {
        out.push(QUEUE_FILE.to_string());
    }
    Ok(out)
}

// spec: installer/SPEC.md §The update notice — the check is stated on every run that leaves it probing,
// read off the seam this run wrote, since that is what the installed tree will resolve
fn update_check_statement(root: &Path, gates_dir: &str) {
    let gates = crate::walk::onto(root, gates_dir).display().to_string();
    let s = crate::emit::update_notice::Settings::resolve(|k| crate::knobs::wire_in(root, &gates, k));
    if s.probes(root) {
        println!(
            "update check: {}, with git ls-remote against {}, which shows that host your IP address; set GATE_SDK_UPDATE_CHECK = off in {}/{} to turn it off.\n",
            s.interval_word,
            s.upstream,
            gates_dir,
            payload_recipe::PLACEMENT_SEAM
        );
    }
}

// spec: installer/SPEC.md §init — every host is told to run the binary init placed, by its
// root-relative path, because both `sh` and PowerShell run a `./`-prefixed relative path
fn follow_up_front_end(artifact_dest: &str) -> String {
    command_token(artifact_dest)
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — `gate_native_bin_spelled`'s rule: a relative binary path as a
// command token takes the `./` prefix once, and an already-anchored or rooted one is left as it is.
pub fn command_token(bin: &str) -> String {
    if crate::walk::path_root(bin).is_some() || bin.starts_with("./") || bin.starts_with("../") {
        bin.to_string()
    } else {
        format!("./{}", bin)
    }
}

// spec: installer/SPEC.md §init — the binary init just placed runs at the consumer's root with the
// gate-sdk root locator the front-end would have exported, so the artifacts a consumer ends up with
// are the ones their own gate-sdk makes; no `bash` is spawned
// spec: installer/SPEC.md §update — an upgrade is a lock version below the payload's
fn upgrading(locked: &str, version: &str) -> bool {
    !locked.is_empty() && locked != version && toolfloor::floor_met(locked, version) == Some(true)
}

// spec: installer/SPEC.md §update — the prior binary's `(class, name)` set, its stdin closed; `None`
// where it is absent, refuses the arm or prints no parseable document
fn prior_roster(root: &Path, bin: &str) -> Option<Vec<(String, String)>> {
    let path = crate::walk::onto(root, bin);
    if !path.is_file() {
        return None;
    }
    let prog = programs::CHECKWRIGHT_GATES.at(path.to_string_lossy().into_owned());
    let out = crate::proc::run_with_env_in(&prog, &["--emit", "feature-roster", "--json"], &[], Some(root)).ok()?;
    crate::emit::feature_roster::parse_document(&String::from_utf8_lossy(out.stdout()?))
}

// spec: installer/SPEC.md §update — the new rows absent from the prior set and not wired, or the
// note; it never sets the exit status
fn upgrade_view(
    old_version: &str,
    old: Option<&[(String, String)]>,
    new: Result<Vec<crate::emit::feature_roster::Row>, crate::exit::Fault>,
) -> String {
    let Some(old) = old else {
        return format!("note: the prior binary (v{}) carries no feature roster, so no new-and-unarmed view\n", old_version);
    };
    let new = match new {
        Ok(rows) => rows,
        Err(e) => return format!("note: the new feature roster could not be read ({}), so no new-and-unarmed view\n", e),
    };
    let fresh: Vec<crate::emit::feature_roster::Row> = new
        .iter()
        .filter(|r| matches!(r.state, "unarmed" | "not-configured"))
        .filter(|r| !old.iter().any(|(c, n)| c == r.class && *n == r.name))
        .cloned()
        .collect();
    if fresh.is_empty() {
        return format!("\nnew since v{}, not armed: none\n", old_version);
    }
    format!("\nnew since v{}, not armed:\n{}", old_version, crate::emit::feature_roster::table(&fresh, "  "))
}

fn run_vendored(root: &Path, artifact: &str, args: &[&str]) -> Result<Vec<u8>, Refusal> {
    let bin = programs::CHECKWRIGHT_GATES.at(crate::walk::onto(root, artifact).to_string_lossy().into_owned());
    let env = [("GATE_SDK_ROOT".to_string(), "gate-sdk".to_string())];
    let what = format!("{} {}", artifact, args.join(" "));
    let out = crate::proc::run_merged_in(&bin, args, &env, Some(root))
        .map_err(|e| refuse(format!("{} failed: {}", what, e), "", exit::TOOL))?;
    if !out.succeeded() {
        eprintln!("{}", String::from_utf8_lossy(out.output()));
        return Err(refuse(format!("{} failed", what), "", exit::TOOL));
    }
    Ok(out.output().to_vec())
}

// spec: installer/SPEC.md §init — a projection's path is its knob's, resolved from the gates
// directory's knob files as the battery run at the root resolves it
fn knob_at(root: &Path, knob: &str) -> Result<String, Refusal> {
    let gates = crate::walk::onto(root, &super::gates_dir()?).to_string_lossy().into_owned();
    crate::knobs::wire_in(root, &gates, knob).map_err(|e| refuse(format!("{} does not resolve: {}", knob, e), "", exit::REFUSED))
}

// spec: installer/SPEC.md §The manifest — the roster holds repo-relative paths, so a projection a
// knob puts outside the tree, absolute or climbing, is written and never owned
pub(super) fn in_tree(root: &Path, p: &str) -> Option<String> {
    let rel = if crate::walk::path_root(p).is_none() { Path::new(p) } else { Path::new(p).strip_prefix(root).ok()? };
    if rel.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return None;
    }
    if crate::walk::path_root(p).is_none() {
        return Some(p.to_string());
    }
    Some(rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §init — a check registered, declined or not shipped leaves the line with
    // its clause, and the recorded selection's flags lead it
    #[test]
    fn the_own_work_line_names_only_what_the_registry_lacks() {
        let s = |v: &[&str]| v.iter().map(|g| g.to_string()).collect::<Vec<_>>();
        let line = |chosen: &Selection, members: &[&str], absent: &str| own_work_line(chosen, &s(members), &|g| g != absent, "L", "scripts");
        let none = Selection::default();
        let both = "commit messages and tracked files are held to L";
        assert_eq!(
            line(&none, &[], "").as_deref(),
            Some(format!("to check your own work: run init again with --with-gate check-commit-msg --with-gate check-tree-terms --with-gate check-shellcheck — {}, and the scripts directly under scripts/ to ShellCheck, which must be installed first.", both).as_str())
        );
        let declined = Selection { with_gates: s(&["check-x"]), without_gates: s(&["check-shellcheck"]), ..Selection::default() };
        assert_eq!(
            line(&declined, &[], ""),
            Some(format!("to check your own work: run init again with {} --with-gate check-commit-msg --with-gate check-tree-terms — {}.", declined.summary(), both))
        );
        assert_eq!(
            line(&none, &["check-tree-terms"], "check-commit-msg").as_deref(),
            Some("to check your own work: run init again with --with-gate check-shellcheck — the scripts directly under scripts/ are held to ShellCheck, which must be installed first.")
        );
        assert_eq!(line(&none, &["check-tree-terms", "check-commit-msg"], "check-shellcheck"), None);
    }

    // spec: installer/SPEC.md §The project install — the form takes its one directory in either
    // spelling and refuses at exit 2 a second one, a missing one and any flag beside it
    #[test]
    fn the_project_form_takes_one_directory_and_stands_alone() {
        let argv = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for taken in [argv(&["--project", "/p"]), argv(&["--project=/p"])] {
            assert!(project_routes(&taken), "{:?}", taken);
            assert_eq!(project_parse(&taken).ok(), Some(Some("/p".to_string())), "{:?}", taken);
        }
        let refused = [
            vec!["--project"],
            vec!["--project="],
            vec!["--project", "--force"],
            vec!["--project", "/p", "--project", "/q"],
            vec!["--project", "/p", "--dry-run"],
            vec!["--no-commit", "--project", "/p"],
        ];
        for shape in &refused {
            let r = project_parse(&argv(shape)).expect_err("a malformed form must refuse");
            assert_eq!(r.code, exit::USAGE, "{:?}: {}", shape, r.message);
        }
        assert_eq!(refused.len(), 6);
        assert!(!project_routes(&argv(&["--profile", "full"])));
    }

    #[test]
    fn a_target_the_lock_holds_and_the_payload_lacks_is_named_once() {
        let locked: BTreeMap<String, String> = ["a-triple", "b-triple", "c-triple"].map(|t| (t.to_string(), "0".repeat(64))).into();
        let carried = |ts: &[&str]| ts.iter().map(|t| (t.to_string(), "1".repeat(64))).collect::<Vec<(String, String)>>();
        let said = lost_targets(&locked, &carried(&["b-triple", "d-triple"]), "1.2.3");
        let named: Vec<&str> = said.lines().filter_map(|l| l.strip_prefix("init: ")?.split(' ').next()).collect();
        assert_eq!(named, ["a-triple", "c-triple"], "{}", said);
        assert!(said.lines().all(|l| l.contains("no gate binary at 1.2.3") && l.contains("until a release carries it")), "{}", said);
        assert_eq!(lost_targets(&locked, &carried(&["a-triple", "b-triple", "c-triple"]), "1.2.3"), "");
        assert_eq!(lost_targets(&BTreeMap::new(), &carried(&["a-triple"]), "1.2.3"), "");
    }

    // spec: installer/SPEC.md §What init seeds — the preflight refuses a dangling or escaping
    // agent-file link at exit 3 and admits a resolving link, a regular file, an absent one, and any
    // link where no registered member requires the agent file
    #[cfg(unix)]
    #[test]
    fn a_dangling_or_escaping_agent_file_link_refuses_the_install() {
        use std::os::unix::fs::symlink;
        let dir = crate::scratch::temp(format!("cw-init-agent-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let repo = dir.join("repo");
        std::fs::create_dir_all(repo.join(".git")).expect("cannot make the scratch repository");
        std::fs::write(dir.join("outside.md"), "x\n").expect("cannot seed outside");
        std::fs::write(repo.join("AGENTS.md"), "x\n").expect("cannot seed the named file");
        let agent = repo.join("CLAUDE.md");
        let (doctrine, without) = ("CLAUDE.md", "");
        let verdict = |agent: &str| agent_file_resolves(&repo, agent).map_err(|r| (r.code, r.message));
        let absent = verdict(doctrine);
        std::fs::write(&agent, "x\n").expect("cannot seed the agent file");
        let regular = verdict(doctrine);
        let mut linked = Vec::new();
        for to in ["AGENTS.md", "missing.md", "../outside.md"] {
            std::fs::remove_file(&agent).expect("cannot clear the agent file");
            symlink(to, &agent).expect("cannot link");
            linked.push((to, verdict(doctrine), verdict(without)));
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(absent, Ok(()), "an absent agent file refused");
        assert_eq!(regular, Ok(()), "a regular agent file refused");
        for (to, with_doctrine, without_doctrine) in linked {
            assert_eq!(without_doctrine, Ok(()), "a link to {} refused where no member requires the agent file", to);
            match to {
                "AGENTS.md" => assert_eq!(with_doctrine, Ok(()), "the resolving link refused"),
                _ => assert!(
                    with_doctrine.as_ref().is_err_and(|(code, m)| *code == exit::INPUT && m.contains("refusing to write through it")),
                    "a link to {} did not refuse: {:?}",
                    to,
                    with_doctrine
                ),
            }
        }
    }

    // spec: installer/SPEC.md §init — the source-tree precondition takes all three marks: any two
    // alone pass, a `SPEC.md` outside the roster passes, and another package's crate passes
    #[test]
    fn a_source_tree_is_told_by_all_three_marks() {
        let dir = crate::scratch::temp(format!("cw-init-source-tree-{}", std::process::id()));
        let roster = vec!["gate-sdk".to_string(), "canon-kit".to_string()];
        let own = format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n", env!("CARGO_PKG_NAME"));
        let other = "[workspace]\nname = \"x\"\n[package]\nnamespace = \"y\"\nname = \"a-consumer\"\n";
        let mark = |spec_in: Option<&str>, toml: Option<&str>| {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("native")).expect("scratch");
            if let Some(k) = spec_in {
                std::fs::create_dir_all(dir.join(k)).expect("kit dir");
                std::fs::write(dir.join(k).join("SPEC.md"), "# x\n").expect("spec");
            }
            if let Some(t) = toml {
                std::fs::write(dir.join("native").join("Cargo.toml"), t).expect("manifest");
            }
            source_tree(&dir, &roster)
        };
        let unparsed = "[package]\nname = \"\\q\"\n";
        let cases = [
            ("all three", mark(Some("canon-kit"), Some(&own)), Some("the work tree is a Checkwright source tree")),
            ("no kit SPEC.md", mark(None, Some(&own)), None),
            ("no manifest", mark(Some("canon-kit"), None), None),
            ("another package", mark(Some("canon-kit"), Some(other)), None),
            ("a SPEC.md outside the roster", mark(Some("mine"), Some(&own)), None),
            ("an unparseable name", mark(Some("canon-kit"), Some(unparsed)), Some("name does not parse")),
            ("an unparseable name, no kit SPEC.md", mark(None, Some(unparsed)), None),
        ];
        let _ = std::fs::remove_dir_all(&dir);
        for (case, got, want) in cases {
            match want {
                Some(w) => assert!(got.as_deref().is_some_and(|g| g.contains(w)), "{}: {:?}", case, got),
                None => assert_eq!(got, None, "{}", case),
            }
        }
        let escaped = format!("[package]\nname = \"\\u{:04x}{}\"\n", u32::from(env!("CARGO_PKG_NAME").as_bytes()[0]), &env!("CARGO_PKG_NAME")[1..]);
        assert_eq!(crate::toml_line::package_string(&escaped, "name"), Ok(Some(env!("CARGO_PKG_NAME").into())));
        assert_eq!(crate::toml_line::package_string(other, "name"), Ok(Some("a-consumer".into())));
    }

    // spec: installer/SPEC.md §init — the profile phrase: no adjustment, an addition, a removal and both
    #[test]
    fn the_profile_phrase_names_the_kits_a_selection_adds_and_drops() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let base = v(&["a-kit", "b-kit", "c-kit"]);
        assert_eq!(profile_phrase("full", &base, &base), "full profile");
        assert_eq!(profile_phrase("small", &v(&["a-kit"]), &v(&["a-kit", "b-kit"])), "small profile with b-kit");
        assert_eq!(profile_phrase("full", &base, &v(&["b-kit"])), "full profile without a-kit and c-kit");
        assert_eq!(
            profile_phrase("full", &v(&["a-kit", "b-kit", "c-kit", "d-kit"]), &v(&["d-kit"])),
            "full profile without a-kit, b-kit and c-kit"
        );
        assert_eq!(
            profile_phrase("small", &v(&["a-kit", "b-kit"]), &v(&["b-kit", "c-kit", "d-kit"])),
            "small profile with c-kit and d-kit without a-kit"
        );
    }

    // spec: installer/SPEC.md §init — the vendoring message's subject names the version alone, its body
    // is the phrase wrapped at 72 characters, and a word wider than the line stands on its own
    #[test]
    fn the_vendoring_subject_is_the_version_and_the_body_is_the_wrapped_phrase() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let kits: Vec<String> = (0..12).map(|n| format!("kit-number-{}-with-a-long-name", n)).collect();
        let phrase = profile_phrase("starter", &v(&["a-kit"]), &kits);
        assert!(phrase.chars().count() > 139, "{}", phrase);
        let message = vendoring_message(&phrase, "1.2.3");
        let (subject, body) = message.split_once("\n\n").expect("a subject, a blank line and a body");
        assert_eq!(subject, "chore: vendor Checkwright v1.2.3");
        assert!(body.lines().count() > 1);
        for line in body.lines() {
            assert!(line.chars().count() <= BODY_WIDTH || !line.contains(' '), "{}", line);
        }
        assert_eq!(body.split_whitespace().collect::<Vec<_>>().join(" "), phrase);
        let wide = "x".repeat(BODY_WIDTH + 9);
        let message = vendoring_message(&format!("a {} b", wide), "1.2.3");
        assert_eq!(message.split_once("\n\n").map(|(_, b)| b), Some(format!("a\n{}\nb", wide).as_str()));
        assert_eq!(vendoring_message("full profile", "9.9.9"), "chore: vendor Checkwright v9.9.9\n\nfull profile");
    }

    // spec: installer/SPEC.md §The verbs — the flag grammar: both `--profile` spellings, the three
    // bare flags, `--help` answering on its own, and an unknown argument refusing.
    #[test]
    fn the_flag_grammar_is_the_verbs_own_and_an_unknown_token_refuses() {
        let parsed = parse(
            &[
                "--profile=full".to_string(),
                "--dry-run".to_string(),
                "--force".to_string(),
                "--no-commit".to_string(),
            ],
            None,
        )
        .expect("the declared flags were refused")
        .expect("--help was taken for a flag");
        assert_eq!(parsed.profile, "full");
        assert!(parsed.dry && parsed.force && !parsed.commit);

        let spaced = parse(&["--profile".to_string(), "starter".to_string()], None)
            .expect("the spaced spelling was refused")
            .expect("--help was taken for a flag");
        assert_eq!(spaced.profile, "starter");
        assert_eq!(spaced.recipes, None, "no recipe flag still read as a set");
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let named = parse(&args(&["--recipe", "a", "--recipe=b"]), None)
            .expect("the recipe spellings were refused")
            .expect("--help was taken for a flag");
        assert_eq!(named.recipes, Some(vec!["a".to_string(), "b".to_string()]));
        let cleared = parse(&args(&["--recipe", "a", "--no-recipe"]), None)
            .expect("--no-recipe was refused")
            .expect("--help was taken for a flag");
        assert_eq!(cleared.recipes, Some(Vec::new()));
        assert!(parse(&["--nope".to_string()], None).is_err());
        assert!(parse(&["--help".to_string()], None).expect("help refused").is_none());
    }

    // spec: installer/SPEC.md §The doctrine installs — either mode beside a profile, a recipe, a
    // selection flag or `--personal` refuses at exit 2 in either order, and the run-shape flags pass
    #[test]
    fn the_doctrine_modes_refuse_a_selection_beside_them() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for beside in [&["--profile", "starter"][..], &["--profile=full"], &["--recipe", "a"], &["--no-recipe"],
            &["--with-kit", "a"], &["--without-kit=a"], &["--with-gate", "a"], &["--without-gate", "a"],
            &["--without-seed", "a"], &["--no-selection"], &["--replace-selection", "--with-kit", "a"], &["--personal"],
            &["--libc", "musl"], &["--libc=auto"]]
        {
            for mode in ["--doctrine-only", "--doctrine-reference"] {
                for argv in [[&[mode][..], beside].concat(), [beside, &[mode][..]].concat()] {
                    let refused = parse(&args(&argv), None).err().unwrap_or_else(|| panic!("{:?} was accepted", argv));
                    assert_eq!(refused.code, exit::USAGE, "{:?} refused off exit 2", argv);
                }
            }
        }
        for (mode, name) in [("--doctrine-only", DOCTRINE_ONLY), ("--doctrine-reference", DOCTRINE_REFERENCE)] {
            let shaped = parse(&args(&[mode, "--no-commit", "--dry-run", "--force"]), None)
                .expect("the run-shape flags were refused beside the mode")
                .expect("--help was taken for a flag");
            assert!(shaped.doctrine == Some(name) && shaped.dry && shaped.force && !shaped.commit);
        }
        let opted = parse(&args(&["--replace-selection", "--with-kit", "a", "--doctrine-only"]), None)
            .err()
            .expect("--replace-selection was accepted beside a doctrine mode");
        assert!(opted.message.contains("--replace-selection"), "{}", opted.message);
    }

    // spec: installer/SPEC.md §The libc preference — `--libc` takes `auto` or `musl` in either
    // spelling, any other value refusing at exit 2 naming it
    #[test]
    fn the_libc_flag_takes_auto_or_musl() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for (argv, want) in [(&["--libc", "musl"][..], "musl"), (&["--libc=auto"], "auto")] {
            let f = parse(&args(argv), None).expect("--libc refused").expect("--help was taken");
            assert_eq!(f.libc.as_deref(), Some(want));
        }
        assert_eq!(libc_pref("musl").ok(), Some(true));
        assert_eq!(libc_pref("auto").ok(), Some(false));
        let bad = libc_pref("glibc").expect_err("glibc was accepted");
        assert_eq!(bad.code, exit::USAGE);
        assert!(bad.message.contains("glibc"), "{}", bad.message);
    }

    // spec: installer/SPEC.md §Selecting kits and gates — `--replace-selection` takes another
    // selection flag and refuses beside `--no-selection`, its help naming the flag that clears, and
    // the clear replaces the record rather than dropping from it
    #[test]
    fn the_replace_opt_in_needs_a_selection_and_never_stands_beside_the_clear() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for argv in [&["--replace-selection"][..], &["--replace-selection", "--no-selection"], &["--no-selection", "--replace-selection"],
            &["--replace-selection", "--dry-run"]]
        {
            let refused = parse(&args(argv), None).err().unwrap_or_else(|| panic!("{:?} was accepted", argv));
            assert_eq!(refused.code, exit::USAGE, "{:?} refused off exit 2", argv);
            assert!(refused.help.contains("--no-selection"), "{:?}: {}", argv, refused.help);
        }
        let replaced = parse(&args(&["--with-kit=a", "--replace-selection"]), None)
            .expect("the opt-in beside a selection flag was refused")
            .expect("--help was taken for a flag");
        assert!(replaced.replace && replaced.selection.is_some());
        let cleared = parse(&args(&["--no-selection"]), None).expect("--no-selection was refused").expect("--help was taken for a flag");
        assert!(cleared.replace && cleared.selection == Some(Selection::default()), "--no-selection would refuse its own clear as a drop");
        let added = parse(&args(&["--with-kit", "a"]), None).expect("a selection flag was refused").expect("--help was taken for a flag");
        assert!(!added.replace);
    }

    // spec: installer/SPEC.md §The doctrine installs — the two modes refuse each other in one run, in
    // either order, at exit 2
    #[test]
    fn the_two_doctrine_modes_refuse_each_other() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for argv in [["--doctrine-only", "--doctrine-reference"], ["--doctrine-reference", "--doctrine-only"]] {
            let refused = parse(&args(&argv), None).err().unwrap_or_else(|| panic!("{:?} was accepted", argv));
            assert_eq!(refused.code, exit::USAGE, "{:?} refused off exit 2", argv);
        }
    }

    // spec: installer/SPEC.md §The doctrine installs — the link drops `git+` and `.git`, and a package
    // naming no repository, a host other than github.com or no commit stamp is refused at exit 2
    #[test]
    fn the_reference_link_names_the_payload_doctrine_at_the_stamped_commit() {
        let at = "https://github.com/o/r/blob/abc123/doctrine-kit/DOCTRINE.md";
        assert_eq!(reference_link("git+https://github.com/o/r.git", "abc123").ok().as_deref(), Some(at));
        assert_eq!(reference_link("https://github.com/o/r", "abc123").ok().as_deref(), Some(at));
        for (url, commit) in [("", "abc123"), ("https://gitlab.com/o/r.git", "abc123"), ("https://github.com/", "abc123"),
            ("https://github.com/o/r", "")]
        {
            let refused = reference_link(url, commit).err().unwrap_or_else(|| panic!("{:?} was accepted", (url, commit)));
            assert_eq!(refused.code, exit::REFUSED, "{:?} refused off exit 2", (url, commit));
        }
    }

    // spec: installer/SPEC.md §What init seeds — the registry a fresh consumer receives carries
    // each kit's own zero-config members under that kit's heading, once each, and no omission
    // record: the install-time omission retired with the bootstrap's one success path.
    #[test]
    fn the_registry_sections_by_kit_and_records_no_omission() {
        let dir = crate::scratch::temp(format!("cw-init-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        for kit in ["a-kit", "b-kit"] {
            std::fs::create_dir_all(dir.join("payload").join(kit).join("checks"))
                .expect("cannot make the scratch tree");
        }
        std::fs::write(dir.join("package.json"), "{}").expect("cannot write the scratch package");
        std::fs::write(dir.join("profiles.list"), "small\ta-kit\nsmall\tb-kit\n")
            .expect("cannot write the scratch roster");
        // spec: gate-sdk/SPEC.md §check-install-disposition — the fixture names are composed for
        // the reason the recipe module's own tests compose theirs: the derivation must carry no
        // literal gate name, and a corpus spelling one out reads to that assertion as a roster.
        let one = format!("{}-one.gate", "check");
        let two = format!("{}-two.gate", "check");
        for (kit, name) in [("a-kit", &one), ("b-kit", &two), ("b-kit", &one)] {
            std::fs::write(
                dir.join("payload").join(kit).join("checks").join(name),
                "# install: zero-config\n",
            )
            .expect("cannot write a scratch gate");
        }

        let pkg = Package {
            root: dir.to_path_buf(),
            payload: dir.join("payload"),
            artifact: dir.join("payload/artifact/t/checkwright-gates"),
            target: "t".to_string(),
        };
        let text = plan_gates(&pkg, &["a-kit".to_string(), "b-kit".to_string()], "small");
        let stem = one.trim_end_matches(".gate");
        assert!(!text.contains("# omitted:"), "the registry recorded an omission");
        assert_eq!(text.matches(stem).count(), 1, "a shared member landed twice");
        let a = text.find("# a-kit").expect("no a-kit section");
        let at = text.find(&format!("\n{}", stem)).expect("the shared member is missing");
        let b = text.find("# b-kit").expect("no b-kit section");
        assert!(a < at && at < b, "a shared member left its first kit's section");
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §init — a re-run writes and records the projection where the
    // consumer's knob file puts it, the payload's layout answering only while no file sets one, and
    // that file is read under the gates directory `GATE_SDK_GATES_DIR` names, never a rooted one
    #[test]
    fn a_projection_lands_at_the_consumers_knob_and_owns_only_a_tree_path() {
        let env = crate::knobenv::lock();
        let knob = "GATE_SDK_GRAPH_ARTIFACT";
        for n in ["GATE_SDK_GATES_DIR", "GATE_SDK_KNOB_FILE", "GATE_SDK_LOCAL_KNOB_FILE", "GATE_SDK_CONFIG_FILE", knob] {
            env.remove(n);
        }
        let root = crate::scratch::temp(format!("cw-init-knob-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        std::fs::create_dir_all(root.join(crate::installer::GATES_DIR)).expect("cannot make the scratch gates dir");
        let at = |k: &str| knob_at(&root, k).ok();

        let default = at(knob).unwrap_or_else(|| panic!("{} did not resolve", knob));
        assert!(crate::walk::under(crate::installer::GATES_DIR, &default), "{} defaulted to {}", knob, default);
        std::fs::write(
            root.join(crate::installer::GATES_DIR).join("gate-sdk-config.knobs"),
            "GATE_SDK_GRAPH_ARTIFACT = docs/graph.html\n",
        )
        .expect("cannot write the scratch knob file");
        assert_eq!(at(knob), Some("docs/graph.html".to_string()));
        std::fs::create_dir_all(root.join("tools")).expect("cannot make the configured gates dir");
        std::fs::write(root.join("tools").join("gate-sdk-config.knobs"), "GATE_SDK_GRAPH_ARTIFACT = site/graph.html\n")
            .expect("cannot write the configured knob file");
        env.set("GATE_SDK_GATES_DIR", "tools/");
        assert_eq!(super::super::gates_dir().ok().as_deref(), Some("tools"));
        assert_eq!(at(knob), Some("site/graph.html".to_string()));
        for bad in ["/abs", "../up"] {
            env.set("GATE_SDK_GATES_DIR", bad);
            assert!(super::super::gates_dir().is_err(), "{} was taken as a gates dir", bad);
        }
        env.remove("GATE_SDK_GATES_DIR");

        assert_eq!(in_tree(&root, "docs/graph.html"), Some("docs/graph.html".to_string()));
        let inside = crate::walk::child(&root, "docs/graph.html").to_string_lossy().into_owned();
        assert_eq!(in_tree(&root, &inside), Some("docs/graph.html".to_string()));
        let outside = crate::walk::child(&std::env::temp_dir(), "graph.html").to_string_lossy().into_owned();
        assert_eq!(in_tree(&root, &outside), None);
        assert_eq!(in_tree(&root, "../graph.html"), None);
        assert_eq!(in_tree(&root, "docs/../../graph.html"), None);
        let climbing = format!("{}/../graph.html", root.display());
        assert_eq!(in_tree(&root, &climbing), None);
        std::fs::remove_dir_all(&root).ok();
    }

    // spec: installer/SPEC.md §init — a scratch repository with one vendored file staged, its
    // identity and every other setting in the repository's own config, never the process environment
    #[cfg(unix)]
    fn staged_scratch(case: &str, config: &[(&str, &str)]) -> crate::scratch::Scratch {
        let dir = crate::scratch::temp(format!("cw-init-hooks-{}-{}", std::process::id(), case));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("a-kit")).expect("cannot make the scratch repo");
        let git = |args: &[&str]| {
            let d = dir.to_string_lossy().into_owned();
            let mut argv = vec!["-C", d.as_str()];
            argv.extend_from_slice(args);
            crate::proc::run(&programs::GIT, &argv).expect("git did not spawn");
        };
        git(&["init", "-q"]);
        for (k, v) in [("user.name", "Scratch"), ("user.email", "scratch@example.com")].iter().chain(config) {
            git(&["config", k, v]);
        }
        std::fs::write(dir.join("a-kit").join("x.txt"), "x\n").expect("cannot write the vendored file");
        git(&["add", "a-kit/x.txt"]);
        dir
    }

    #[cfg(unix)]
    fn live_hook(dir: &Path, status: i32) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(dir).expect("cannot make the hooks directory");
        let hook = dir.join("pre-commit");
        std::fs::write(&hook, format!("#!/bin/sh\necho 'the hook speaks' >&2\nexit {}\n", status)).expect("cannot write the hook");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("cannot mark the hook executable");
    }

    // spec: installer/SPEC.md §init — the vendoring commit's failure, as init's tail runs it: the
    // exit status, the staged files, the refusal on stderr and the follow-up block on stdout
    #[cfg(unix)]
    fn fail_vendoring(dir: &Path) -> (Option<i32>, bool, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let kits = vec!["a-kit".to_string()];
        let code = commit_vendoring(dir, "chore: vendor", &kits, "scripts/checkwright-gates", None, &mut out, &mut err);
        let staged = crate::listing::names(Some(&dir.to_string_lossy()), &["diff", "--cached", "--name-only", "-z"])
            .unwrap_or_default();
        (
            code,
            staged.iter().any(|l| l == "a-kit/x.txt"),
            String::from_utf8_lossy(&out).into_owned(),
            String::from_utf8_lossy(&err).into_owned(),
        )
    }

    // spec: installer/SPEC.md §The personal install — a kit directory outside the selection is the
    // project's own under `--personal`, whose help offers the selection alone and never `git rm`
    #[test]
    fn a_personal_install_offers_no_removal_of_a_kit_directory() {
        let chosen = Selection { without_kits: vec!["b-kit".to_string()], ..Selection::default() };
        let dirs = vec![bare("a-kit"), bare("b-kit")];
        let committed = outside_listing(&dirs, &chosen, false);
        assert!(committed.contains("--with-kit a-kit --with-kit b-kit, or remove with git rm -r a-kit/ b-kit/\n"), "{}", committed);
        let personal = outside_listing(&dirs, &chosen, true);
        assert!(personal.contains("  b-kit/ (removed by --without-kit)\n"), "{}", personal);
        assert!(personal.contains("help: select with --with-kit a-kit --with-kit b-kit; they are the project's own"), "{}", personal);
        assert!(!personal.contains("git rm"), "{}", personal);
        assert_eq!(outside_listing(&[], &chosen, true), "");
    }

    fn bare(kit: &str) -> Outside {
        Outside { kit: kit.to_string(), dir: true, seeds: Vec::new(), block: None }
    }

    // spec: installer/SPEC.md §Selecting kits and gates — each recorded seed is named beneath its
    // kit and joins the removal; a kit whose directory is gone is named by its seeds in a second note
    #[test]
    fn a_seed_of_a_kit_outside_the_selection_is_named_and_in_the_removal() {
        let chosen = Selection::default();
        let seeds = |ps: &[&str]| ps.iter().map(|p| p.to_string()).collect::<Vec<_>>();
        let on_disk = Outside { kit: "a-kit".to_string(), dir: true, seeds: seeds(&["x/one.txt", "x/two.txt"]), block: None };
        let note = outside_listing(&[on_disk], &chosen, false);
        assert!(note.contains("  a-kit/\n    seeded x/one.txt\n    seeded x/two.txt\n"), "{}", note);
        assert!(note.contains("help: select with --with-kit a-kit, or remove with git rm -r a-kit/ x/one.txt x/two.txt\n"), "{}", note);
        let gone = Outside { kit: "d-kit".to_string(), dir: false, seeds: seeds(&["y/three.txt"]), block: Some("AGENTS.md".to_string()) };
        let note = outside_listing(&[gone], &chosen, false);
        assert!(!note.contains("outside the selection:\n  d-kit/"), "{}", note);
        assert!(note.contains("2 seed(s) on disk from kits outside the selection:\n  y/three.txt (d-kit)\n  the doctrine block in AGENTS.md (d-kit)\n"), "{}", note);
        assert!(note.contains("help: select with --with-kit d-kit, or remove with git rm y/three.txt, then delete the doctrine block between its markers in AGENTS.md\n"), "{}", note);
        let gone = Outside { kit: "d-kit".to_string(), dir: false, seeds: seeds(&["y/three.txt"]), block: None };
        let personal = outside_listing(&[gone], &chosen, true);
        assert!(personal.contains("  y/three.txt (d-kit)\n  help: select with --with-kit d-kit; it is the project's own"), "{}", personal);
    }

    // spec: installer/SPEC.md §What init seeds — the re-seed line's decline names the recorded flags
    // where the run records a selection, and is the bare decline where it records none
    #[test]
    fn the_reseed_decline_carries_the_recorded_flags() {
        let bare = "init: Q re-seeded — r requires it; --without-seed Q declines it.";
        assert_eq!(reseeded_line("Q", "r", &Selection::default()), bare);
        let chosen = Selection { without_kits: vec!["b-kit".to_string()], with_gates: vec!["g".to_string()], ..Selection::default() };
        assert_eq!(
            reseeded_line("Q", "r", &chosen),
            "init: Q re-seeded — r requires it; --without-seed Q --without-kit b-kit --with-gate g declines it."
        );
    }

    // spec: installer/SPEC.md §init — the `then:` line names the proof step on a personal install as
    // on a committed one, by the placed binary's command token
    #[test]
    fn each_then_line_names_the_proof_step() {
        for personal in [false, true] {
            let mut out: Vec<u8> = Vec::new();
            follow_up(&mut out, ".checkwright/bin/checkwright-gates", personal, None, None);
            let text = String::from_utf8(out).expect("utf-8");
            let then = text.lines().find(|l| l.starts_with("then: ")).expect("a then: line");
            assert!(then.contains("./.checkwright/bin/checkwright-gates --prove "), "personal={}: {}", personal, then);
            assert_eq!(then.contains("this install is personal"), personal, "{}", then);
        }
    }

    // spec: installer/SPEC.md §init — the line naming the top level stands ahead of the block, whose
    // grammar holds, and prints only where the caller stands elsewhere
    #[test]
    fn a_caller_below_the_top_level_is_told_where_the_commands_run() {
        let here = std::path::PathBuf::from(crate::walk::canonicalize(".").expect("a working directory"));
        assert_eq!(away(&here), None);
        let top = here.parent().expect("the crate has a parent directory");
        assert_eq!(away(top), Some(top));
        let block = |away| {
            let mut out: Vec<u8> = Vec::new();
            follow_up(&mut out, "scripts/checkwright-gates", false, away, None);
            String::from_utf8(out).expect("utf-8")
        };
        let plain = block(None);
        assert!(plain.starts_with("\nnext:\n  ./scripts/checkwright-gates "), "{}", plain);
        let line = format!("\nrun the commands below at the repository's top level, {}\n", top.display());
        assert_eq!(block(Some(top)), format!("{}{}", line, &plain[1..]));
    }

    // spec: installer/SPEC.md §init — a live pre-commit in the default hooks directory exiting 1 is
    // named with its directory and the kit directories, the files stay staged, and the block prints
    #[cfg(unix)]
    #[test]
    fn a_refusing_adopter_hook_is_named_and_the_setup_still_handed_over() {
        let dir = staged_scratch("refused", &[]);
        live_hook(&dir.join(".git").join("hooks"), 1);
        let (code, staged, out, err) = fail_vendoring(&dir);
        assert_eq!(code, Some(1), "a failed vendoring commit did not exit 1");
        assert!(staged, "the vendored file is no longer staged");
        assert!(err.contains("the hook speaks"), "git's account was not relayed: {}", err);
        let hooks = crate::walk::child(Path::new(".git"), "hooks").display().to_string();
        let named = err
            .lines()
            .find(|l| l.contains("your pre-commit hook in ") && l.contains(&hooks) && l.ends_with("judged it — the files are staged"));
        assert!(named.is_some(), "the refusal did not name the hook and its directory: {}", err);
        assert!(err.contains("The kit directories (a-kit) are a vendored dependency") && err.contains("--no-commit"), "the help did not name the kit directories and the valve: {}", err);
        assert!(out.contains("\nnext:\n") && out.contains("\nthen: "), "the follow-up block did not print: {}", out);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §init — a commit stopped after every hook passed, and one refused from
    // the gate hooks directory, keep the line as it stood: neither names a hook
    #[cfg(unix)]
    #[test]
    fn a_failure_no_adopter_hook_judged_names_no_hook() {
        let signed = staged_scratch("signed", &[("commit.gpgSign", "true"), ("gpg.program", "false")]);
        live_hook(&signed.join(".git").join("hooks"), 0);
        let gate = staged_scratch("gate", &[]);
        let gate_dir = crate::emit::hook_launcher::hooks_dir(&gate.to_string_lossy()).ok().flatten().expect("no gate hooks directory");
        live_hook(&gate_dir, 1);
        crate::proc::run(
            &programs::GIT,
            &["-C", &gate.to_string_lossy(), "config", "core.hooksPath", &gate_dir.to_string_lossy()],
        )
        .expect("git did not spawn");
        for dir in [&signed, &gate] {
            let (code, staged, out, err) = fail_vendoring(dir);
            assert_eq!(code, Some(1), "{}: a failed vendoring commit did not exit 1", dir.display());
            assert!(staged, "{}: the vendored file is no longer staged", dir.display());
            assert!(err.contains(&format!("checkwright init: {}\n", COMMIT_FAILED)), "{}: the line changed: {}", dir.display(), err);
            assert!(!err.contains("judged it"), "{}: a hook was named: {}", dir.display(), err);
            assert!(out.contains("\nnext:\n"), "{}: the follow-up block did not print: {}", dir.display(), out);
            std::fs::remove_dir_all(dir).ok();
        }
    }

    // spec: installer/SPEC.md §init — a refusing hook that repoints `core.hooksPath` before it exits is
    // named in the directory it ran from
    #[cfg(unix)]
    #[test]
    fn a_hook_repointing_the_path_is_named_where_it_ran() {
        use std::os::unix::fs::PermissionsExt;
        let dir = staged_scratch("repointed", &[]);
        let elsewhere = dir.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).expect("cannot make the other directory");
        let hooks = dir.join(".git").join("hooks");
        std::fs::create_dir_all(&hooks).expect("cannot make the hooks directory");
        let hook = hooks.join("pre-commit");
        std::fs::write(&hook, format!("#!/bin/sh\ngit config core.hooksPath '{}'\nexit 1\n", elsewhere.display())).expect("cannot write the hook");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("cannot mark the hook executable");
        let (code, _, _, err) = fail_vendoring(&dir);
        assert_eq!(code, Some(1), "a failed vendoring commit did not exit 1");
        let ran = crate::walk::child(Path::new(".git"), "hooks").display().to_string();
        let named = err.lines().find(|l| l.contains("your pre-commit hook in ")).unwrap_or_default();
        assert!(named.contains(&ran) && !named.contains("elsewhere"), "the hook was not named where it ran: {}", err);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §Payload recipes — a new member is a payload declaration absent on
    // disk before the run that the registry neither registers nor declares; the measured result is
    // read off the member's own JSON record
    #[test]
    fn a_new_member_is_the_payload_declaration_the_tree_and_registry_lack() {
        let dir = crate::scratch::temp(format!("cw-init-new-members-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (payload, root) = (dir.join("payload"), dir.join("root"));
        for n in ["on-disk", "registered", "declared", "added"] {
            std::fs::create_dir_all(payload.join("kit-a/checks")).expect("scratch");
            std::fs::write(payload.join(format!("kit-a/checks/check-{}.gate", n)), "# gate\n").expect("write");
        }
        std::fs::write(payload.join("kit-a/checks/notes.txt"), "x\n").expect("write");
        std::fs::create_dir_all(root.join("kit-a/checks")).expect("scratch");
        std::fs::write(root.join("kit-a/checks/check-on-disk.gate"), "# gate\n").expect("write");
        let registry = "check-registered\n# unregistered: check-declared — ours\n";
        let got = new_members(&root, &payload, &["kit-a".to_string()], registry).expect("the payload enumerates");
        assert_eq!(got, vec!["check-added".to_string()]);
        assert!(reads_declarations(&format!("{}\n", crate::registry::UNREGISTERED_READERS[0])));
        assert!(!reads_declarations(registry));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §init — a file init never wrote is yours: with no row an absent file is written, this run's bytes are taken, other bytes are kept unrecorded unless forced, and a kit file passing no bytes is taken
    #[test]
    fn a_path_with_no_row_is_taken_only_when_absent_equal_or_forced() {
        let dir = crate::scratch::temp(format!("cw-init-unwritten-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let none: BTreeMap<String, String> = BTreeMap::new();
        let ours = b"init's\n";
        let mut r = Roster::new();
        assert!(claim(&dir, "seam", &none, false, ours, &mut r), "an absent file was kept");
        std::fs::write(dir.join("seam"), ours).expect("write");
        assert!(claim(&dir, "seam", &none, false, ours, &mut r), "this run's bytes were kept");
        std::fs::write(dir.join("seam"), "yours\n").expect("write");
        assert!(!claim(&dir, "seam", &none, false, ours, &mut r), "other bytes were taken");
        assert_eq!(r.unwritten, vec!["seam".to_string()]);
        assert!(r.written.is_empty() && r.changed.is_empty(), "the kept file was recorded");
        assert!(claim(&dir, "seam", &none, true, ours, &mut r), "--force kept the file");
        assert!(claim_known(&dir, "seam", &none, false, None, None, &mut r), "a kit file was kept");

        let hash = lock::hash(&dir.join("seam")).expect("hash");
        let recorded: BTreeMap<String, String> = [("seam".to_string(), hash)].into_iter().collect();
        let mut r = Roster::new();
        assert!(claim(&dir, "seam", &recorded, false, ours, &mut r), "a file at its recorded hash was kept");
        std::fs::write(dir.join("seam"), "edited\n").expect("write");
        assert!(!claim(&dir, "seam", &recorded, false, ours, &mut r), "an edited file was taken");
        assert_eq!(r.changed, vec!["seam".to_string()]);
        assert!(r.unwritten.is_empty() && r.is_written.contains("seam"), "the edited file lost its row");
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §Placement — the merge report names each owned knob line the composed seam sets or replaces, and no adopter line
    #[test]
    fn a_merged_seam_names_the_owned_knobs_it_set() {
        let declared = vec![("GATE_SDK_KIT_DIRS".to_string(), "gate-sdk".to_string())];
        let existing = "# mine\nMY_KNOB = 1\nGATE_SDK_NATIVE_BIN = stale\n";
        let composed = install::seam_text_with(Some(existing), "scripts/bin", &declared, &[], &[]);
        assert_eq!(
            merged_knobs(existing, &composed, &declared),
            vec!["GATE_SDK_NATIVE_BIN = scripts/bin".to_string(), "GATE_SDK_KIT_DIRS = gate-sdk".to_string()]
        );
        assert!(composed.contains("# mine\n") && composed.contains("MY_KNOB = 1\n"));
        assert!(merged_knobs(&composed, &composed, &declared).is_empty());
    }

    // spec: installer/SPEC.md §update — an upgrade from a stub prior binary answering a smaller
    // roster prints the new unwired rows, an empty set prints the none token, and a stub refusing the arm,
    // or none at all, prints the note
    #[cfg(unix)]
    #[test]
    fn the_upgrade_view_names_what_is_new_and_unarmed() {
        use crate::emit::feature_roster::Row;
        assert!(upgrading("0.81.0", "0.82.0"));
        assert!(!upgrading("0.82.0", "0.82.0") && !upgrading("", "0.82.0") && !upgrading("0.83.0", "0.82.0"));
        let dir = crate::scratch::temp(format!("init-upgrade-view-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a stub is written by a child
        // process, so no sibling test's fork inherits a write descriptor and meets `ETXTBSY`
        let stub = |name: &str, body: &str| {
            let p = crate::walk::child(&dir, name).display().to_string();
            let text = format!("#!/bin/sh\n{}\n", body);
            let writer = crate::proc::run(
                &crate::programs::BASH,
                &["-c", "printf '%s' \"$1\" > \"$2\" && chmod +x \"$2\"", "stub", &text, &p],
            )
            .expect("the stub writer must spawn");
            if let Some(report) = writer.failure_report() {
                panic!("the stub writer failed for {}: {}", p, report);
            }
        };
        stub("old", "test \"$*\" = '--emit feature-roster --json' || exit 2\nprintf '%s\\n' '{\"contract\":\"1.0.0\",\"features\":[{\"class\":\"gate\",\"kit\":\"k\",\"name\":\"check-old\",\"purpose\":\"\",\"state\":\"unarmed\"}]}'");
        stub("refusing", "echo 'unknown arm' >&2\nexit 2");
        let old = prior_roster(&dir, "old").expect("the stub answers a roster");
        assert_eq!(old, vec![("gate".to_string(), "check-old".to_string())]);
        assert_eq!(prior_roster(&dir, "refusing"), None);
        assert_eq!(prior_roster(&dir, "absent"), None);
        let row = |class: &'static str, name: &str, state: &'static str| Row {
            class,
            name: name.into(),
            kit: "k".into(),
            state,
            purpose: "p".into(),
        };
        let new = vec![
            row("gate", "check-old", "unarmed"),
            row("gate", "check-new", "not-configured"),
            row("gate", "check-wired", "armed"),
            row("hook", "new-hook", "unarmed"),
        ];
        assert_eq!(
            upgrade_view("0.81.0", Some(&old), Ok(new.clone())),
            "\nnew since v0.81.0, not armed:\n  gate  check-new  k  not-configured  p\n  hook  new-hook   k  unarmed         p\n"
        );
        assert_eq!(upgrade_view("0.81.0", Some(&old), Ok(new[..1].to_vec())), "\nnew since v0.81.0, not armed: none\n");
        assert!(upgrade_view("0.81.0", None, Ok(new.clone())).starts_with("note: the prior binary (v0.81.0) carries no feature roster"));
        assert!(upgrade_view("0.81.0", Some(&old), Err(crate::exit::Fault::tool("unreadable")))
            .starts_with("note: the new feature roster could not be read (unreadable)"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
