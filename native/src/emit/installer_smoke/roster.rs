// spec: installer/SPEC.md §The consumer smoke — the preflight and the arm roster: the headers are
// a parsed scenario roster (evidence-kit/SPEC.md §Layout and configuration), declared at the log's
// head from this table and printed from it, so the two cannot differ
use super::{refuse, Run, Step};
use crate::emit::parse_smoke_log::ROSTER_LINE;
use crate::{proc, programs, walk};

type Arm = fn(&mut Run) -> Step;

pub(super) struct Row {
    pub name: &'static str,
    pub detail: &'static str,
    pub arm: Arm,
    // spec: installer/SPEC.md §The consumer smoke — 0 is a setup arm, which every part run repeats
    pub part: u8,
}

const fn row(name: &'static str, detail: &'static str, arm: Arm, part: u8) -> Row {
    Row { name, detail, arm, part }
}

// spec: installer/SPEC.md §The consumer smoke — the arms in run order under the names the
// baseline's rows carry; a parenthetical's `{min}`, `{max}`, `{version}`, `{up}` and `{bare}` are
// read off the run when its header prints, each set by an arm before it
pub(super) const ARMS: &[Row] = &[
    row("build", "the host gate binary the main payload carries", super::staging::build, 0),
    row("pack", "", super::staging::pack, 0),
    row("install", "from the tarball, --offline", super::staging::install, 0),
    row("profile invariant", "", super::profiles::invariant, 1),
    row("seed arm", "the CI workflow init seeded, every profile", super::profiles::seed, 1),
    row("seed opt-out arm", "{min}, the CI workflow declined and keyed on a remote", super::profiles::seed_opt_out, 1),
    row("close-surface arm", "the kits' capture logs declared in a vendored tree", super::carry::close_surface, 1),
    row("demo arm", "checkwright demo from the packed package, inside an installed {min} consumer", super::profiles::demo, 1),
    row("prove arm", "checkwright prove on a {min} consumer, then on {max}, and the placed binary's --prove", super::profiles::prove, 1),
    row("impact arm", "checkwright impact on a consumer with doctrine-kit, against a silent and a red synthetic target, then three refusals", super::impact::impact, 1),
    row(
        "companion arm for speckit",
        "the Spec Kit recipe on its fixture tree, through the extension install command's line",
        super::companion::speckit,
        1,
    ),
    row(
        "companion arm for speckit full",
        "the extension install command's full line on its fixture tree",
        super::companion::speckit_full,
        1,
    ),
    row(
        "companion arm for speckit complement",
        "the extension install command's complement line on its fixture tree, the left-out kits held to companion/exclusions.list",
        super::companion::speckit_complement,
        1,
    ),
    row(
        "companion arm for openspec",
        "the OpenSpec recipe on its fixture tree, through the OpenSpec page's line, then its overlap line",
        super::companion::openspec,
        2,
    ),
    row(
        "companion arm for openspec complement",
        "the OpenSpec page's complement line on its fixture tree, the left-out kits held to companion/exclusions.list",
        super::companion::openspec_complement,
        2,
    ),
    row(
        "companion arm for openspec lifecycle",
        "the OpenSpec page's full line, check-stage-entry over the lifecycle overlay",
        super::companion::openspec_lifecycle,
        2,
    ),
    row("plan parity over held seeds", "{max}", super::profiles::held_seeds, 2),
    row("plan parity over deleted seeds with stale hashes", "{max}", super::profiles::re_seed, 2),
    row("artifact-less refusal leg", "{bare}, payload packed with no artifact", super::masked::artifact_less, 2),
    row("download arm", "{max}, node/npm masked", super::masked::download, 2),
    row("toolchain-free arm", "{max}, cargo/rustc masked", super::masked::toolchain_free, 2),
    row("jq-less arm", "{min}, jq absent from the verbs' PATH", super::masked::jq_less, 2),
    row("bash-less arm", "the profiles owing no bash, bash absent from PATH", super::masked::bash_less, 2),
    row("personal arm", "init --personal at {min}, its hooks, a re-run, prove, four refusals, uninstall and a lock-less uninstall", super::personal::personal, 2),
    row(
        "user-install arm",
        "init --user outside any repository, its printed entry fired, update --user and uninstall --user",
        super::user::user_install,
        2,
    ),
    row(
        "source-tree arm",
        "{min} consumer carrying a source tree's three marks, init and init --dry-run refused, then a renamed and a removed crate",
        super::source_tree::source_tree,
        2,
    ),
    row(
        "hand-vendored arm",
        "{max} kits copied from the source tree with a hand-written registry and config, no manifest; the plan, the run, doctor, a re-run and --force",
        super::hand_vendored::hand_vendored,
        2,
    ),
    row(
        "upgrade arm",
        "two cross-version hops, {min} profile — the lattice minimum, so the arm is the smallest install that carries the manifest behavior it asserts",
        super::upgrade::upgrade,
        3,
    ),
    row("cross-version reversal arm", "three versions, no adopter edit, {min}", super::upgrade::cross_version_reversal, 3),
    row(
        "newer-verb reversal arm",
        "installed at {version}, reversed by {up} with no upgrade, {min}",
        super::upgrade::newer_verb_reversal,
        3,
    ),
    row("hooked move arm", "{min} to {max}, then to {up}, hooks on", super::moves::hooked_move, 3),
    row("seam arm", "same-version re-run, {max} profile", super::moves::seam, 3),
    row("narrowing arm", "{max} installed, re-run at {min}", super::moves::narrowing, 3),
    row("agent-file arm", "{min} with doctrine-kit on a consumer naming a nested agent file, then a knob outside the tree", super::layout::agent_file, 3),
    row("gates-dir arm", "{min} under an exported GATE_SDK_GATES_DIR, then a rooted value", super::layout::gates_dir, 3),
    row("doctrine-only arm", "init --doctrine-only staged and re-run, refused beside a profile, then left at {min}", super::doctrine_only::doctrine_only, 3),
    row("doctrine-reference arm", "init --doctrine-reference staged and re-run, refused by --doctrine-only, then uninstalled", super::doctrine_reference::doctrine_reference, 3),
    row("queue-seed arm", "{min} with canon-kit seeds no queue, then workflow seeds one and re-seeds it once deleted", super::queue_seed::queue_seed, 3),
    row("selection arm", "{min} with a kit added, a gate dropped and one added", super::moves::selection, 3),
    row(
        "new-gate arm",
        "{min} with an edited registry, one member's declaration deleted and re-added by update, its reader registered and not",
        super::new_gate::new_gate,
        3,
    ),
    row(
        "seed-residue arm",
        "{min} with canon-kit and a seeding kit, the kit dropped and its seeds named, its directory removed, then its seeds",
        super::seed_residue::seed_residue,
        3,
    ),
    row(
        "untracked arm",
        "{min} under --binary untracked, a clone's door and fetch, its binary at an overlay's path, an edited digest row, hooks, then --binary tracked",
        super::untracked::untracked,
        3,
    ),
    row("artifact arm", "selection outcomes and the libc preference, on a mutated copy of the packed payload", super::artifact::artifact, 3),
];

// spec: installer/SPEC.md §The consumer smoke — the part count is the roster's, read off its rows
pub(super) fn parts() -> u8 {
    ARMS.iter().map(|r| r.part).max().unwrap_or(0)
}

// spec: installer/SPEC.md §The consumer smoke — a whole run takes every arm, a part run the setup
// arms and its own
pub(super) fn runs(row: &Row, part: Option<u8>) -> bool {
    match part {
        None => true,
        Some(p) => row.part == 0 || row.part == p,
    }
}

// spec: installer/SPEC.md §The consumer smoke — a part run's clean line claims only the arms it ran
pub(super) fn part_summary(k: u8) -> String {
    let own: Vec<&str> = ARMS.iter().filter(|r| r.part == k).map(|r| r.name).collect();
    format!("part {} of {}: the setup arms, then {}", k, parts(), own.join(", "))
}

// spec: installer/SPEC.md §The consumer smoke — `--part <k>/<n>` names one of the roster's parts;
// a count other than the roster's is refused, so a caller listing parts cannot fall out of step
pub(super) fn part_arg(args: &[String]) -> Result<Option<u8>, String> {
    let spec = match args {
        [] => return Ok(None),
        [flag, spec] if flag == "--part" => spec,
        _ => return Err(format!("unknown argument: {}", args.join(" "))),
    };
    let (k, n) = spec
        .split_once('/')
        .and_then(|(k, n)| Some((k.parse::<u8>().ok()?, n.parse::<u8>().ok()?)))
        .ok_or_else(|| format!("--part takes <k>/<n>, got '{}'", spec))?;
    if n != parts() {
        return Err(format!("--part names {} part(s), and the roster has {}", n, parts()));
    }
    if k == 0 || k > n {
        return Err(format!("--part {} names no part of {}", k, n));
    }
    Ok(Some(k))
}

// spec: installer/SPEC.md §The consumer smoke — an arm's header: its name, then its parenthetical
// with the run's values in place
pub(super) fn header(row: &Row, state: &Run) -> String {
    if row.detail.is_empty() {
        return row.name.to_string();
    }
    let detail = row
        .detail
        .replace("{min}", &state.profile_min)
        .replace("{max}", super::consumer::PROFILE_DERIVED)
        .replace("{version}", &state.version)
        .replace("{up}", &state.up_version)
        .replace("{bare}", super::masked::BARE_PROFILE);
    format!("{} ({})", row.name, detail)
}

// spec: evidence-kit/SPEC.md §Layout and configuration — the completion marker, the roster's last
// name
pub(super) const MARKER: &str = "INSTALLER-SMOKE: clean";

fn declaration(part: Option<u8>) -> String {
    ARMS.iter()
        .filter(|r| runs(r, part))
        .map(|r| r.name)
        .chain([MARKER])
        .map(|n| format!("{}{}\n", ROSTER_LINE, n))
        .collect()
}

pub(super) fn declare(part: Option<u8>) {
    print!("{}", declaration(part));
}

// spec: installer/SPEC.md §The consumer smoke — every precondition refuses at exit 3 before the
// first arm: the scratch base and a set hand-off are directories, each program resolves, and the
// tree under test is clean outside the workflow directory
pub(super) fn preflight(state: &mut Run) -> Step {
    state.root = walk::toplevel().map_err(refuse)?;
    // spec: installer/SPEC.md §The consumer smoke — the system temp dir is the last fallback because
    // the scratch consumer lies outside the repository under test, never in its run scratch
    let base = undeclared("INSTALLER_SMOKE_TMP_DIR")
        .or_else(|| undeclared("TMPDIR"))
        .unwrap_or_else(|| std::env::temp_dir().display().to_string());
    if !std::path::Path::new(&base).is_dir() {
        return Err(refuse(format!("scratch base not a directory: {}", base)));
    }
    state.scratch = make_scratch(&base)?;
    let global = format!("{}/{}", state.scratch, super::GIT_GLOBAL_FILE);
    std::fs::write(&global, super::GIT_GLOBAL_BODY)
        .map_err(|e| refuse(format!("cannot write the smoke's git global file {}: {}", global, e)))?;
    if super::GIT_GLOBAL.set(global).is_err() {
        return Err(refuse("the git global file was already set — the preflight ran twice in one process"));
    }
    if let Some(d) = undeclared("INSTALLER_SMOKE_ARTIFACTS_DIR") {
        if !std::path::Path::new(&d).is_dir() {
            return Err(refuse(format!("artifact hand-off not a directory: {}", d)));
        }
    }
    for tool in [programs::GIT, programs::NPM, programs::TAR, super::consumer::host_shell()] {
        if !proc::on_path(&tool) {
            return Err(refuse(format!("{} not found on PATH — the smoke cannot run.", tool)));
        }
    }
    let reads = read_roots(&state.root).map_err(refuse)?;
    let excluded = walk::knob_scalar("GATE_SDK_WORKFLOW_DIR")
        .ok()
        .and_then(|d| below_root(&state.root, &d))
        .filter(|d| !reads_beneath(&state.root, d, &reads));
    let dirty = dirty_outside(&state.root, excluded.as_deref()).map_err(refuse)?;
    if dirty.is_empty() {
        return Ok(());
    }
    Err(refuse(format!(
        "the worktree is dirty{} — the smoke reads the tree under test beyond the payload, so a dirty \
         path there makes its verdict describe a tree no commit holds. Commit or stash first.{}",
        excluded.map(|d| format!(" outside {}", d)).unwrap_or_default(),
        crate::emit::pack_installer::bounded_entries(&dirty)
    )))
}

// spec: installer/SPEC.md §The consumer smoke — the excluded member is the workflow directory,
// excluded only when it names an existing directory strictly below the toplevel
fn below_root(root: &str, dir: &str) -> Option<String> {
    let dir = dir.trim_end_matches(['/', '\\']);
    if dir.is_empty() || walk::path_root(dir).is_some() {
        return None;
    }
    let parts: Vec<&str> = dir.split(['/', '\\']).collect();
    if parts.iter().all(|p| p.is_empty() || *p == ".") || parts.contains(&"..") {
        return None;
    }
    std::path::Path::new(root).join(dir).is_dir().then(|| dir.to_string())
}

// spec: installer/SPEC.md §The consumer smoke — the roots the arms spell off the tree under test
// beside the kit roots, the crate and the gates directory
const TREE_READS: &[&str] = &["docs", "companion", "installer"];

fn read_roots(root: &str) -> Result<Vec<String>, String> {
    let mut reads = walk::kit_roots_at(root)?;
    reads.push(walk::knob_scalar("GATE_SDK_NATIVE_CRATE")?);
    reads.push(crate::knobs::gates_dir());
    reads.extend(TREE_READS.iter().map(|r| r.to_string()));
    Ok(reads)
}

// spec: installer/SPEC.md §The consumer smoke — a workflow directory that is, holds or lies under a
// directory the smoke reads is excluded nowhere
fn reads_beneath(root: &str, dir: &str, reads: &[String]) -> bool {
    let at = walk::abs_against(root, dir);
    reads
        .iter()
        .map(|r| walk::abs_against(root, r.trim_end_matches(['/', '\\'])))
        .any(|r| walk::at_or_under(&at, &r) || walk::at_or_under(&r, &at))
}

// spec: installer/SPEC.md §The consumer smoke — the porcelain entries outside the excluded
// directory, the whole tree's when none is excluded; the directory is a literal pathspec, so a
// glob character in it names itself
fn dirty_outside(root: &str, excluded: Option<&str>) -> Result<Vec<String>, String> {
    let exclude = excluded.map(|d| format!(":(top,literal,exclude){}", d));
    let mut argv = vec!["-C", root, "status", "--porcelain", "--", ":(top)"];
    if let Some(e) = &exclude {
        argv.push(e);
    }
    let status = proc::run(&programs::GIT, &argv)?;
    match status.stdout() {
        Some(out) => Ok(String::from_utf8_lossy(out).lines().map(str::to_string).collect()),
        None => Err(format!(
            "git status could not read {} — {}",
            root,
            status.failure_report().unwrap_or_default()
        )),
    }
}

// spec: installer/SPEC.md §The consumer smoke — a value read off the process environment, set when
// non-empty
pub(super) fn undeclared(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn make_scratch(base: &str) -> Result<String, super::Outcome> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let dir = format!(
        "{}/installer-smoke.{}.{}",
        base.trim_end_matches(['/', '\\']),
        std::process::id(),
        nanos
    );
    std::fs::create_dir(&dir).map_err(|e| refuse(format!("cannot create the scratch dir {}: {}", dir, e)))?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §The consumer smoke — a scenario name is an arm's header up to its
    // parenthetical, so a rostered name carries none, and each names one arm
    #[test]
    fn the_roster_names_each_arm_once_and_bare() {
        let names: Vec<&str> = ARMS.iter().map(|r| r.name).collect();
        for (i, n) in names.iter().enumerate() {
            assert!(!names[..i].contains(n), "{} is rostered twice", n);
            assert!(!n.contains(" ("), "{} carries a parenthetical in its name", n);
        }
        assert!(MARKER.starts_with(super::super::VERDICT));
    }

    // spec: installer/SPEC.md §The consumer smoke — the setup arms come first and each part is one
    // contiguous run of arms, every part from 1 to the count holding at least one
    #[test]
    fn the_parts_are_contiguous_runs_after_the_setup_arms() {
        let seq: Vec<u8> = ARMS.iter().map(|r| r.part).collect();
        assert!(seq.windows(2).all(|w| w[0] <= w[1]), "a part's arms are not contiguous: {:?}", seq);
        assert_eq!(seq.first(), Some(&0), "the roster opens on no setup arm");
        assert!(parts() >= 1);
        for p in 0..=parts() {
            assert!(seq.contains(&p), "part {} holds no arm", p);
        }
        let whole: Vec<&str> = ARMS.iter().filter(|r| runs(r, None)).map(|r| r.name).collect();
        assert_eq!(whole.len(), ARMS.len());
        let mut covered = 0;
        for p in 1..=parts() {
            let ran: Vec<&Row> = ARMS.iter().filter(|r| runs(r, Some(p))).collect();
            assert!(ran.iter().all(|r| r.part == 0 || r.part == p));
            covered += ran.iter().filter(|r| r.part == p).count();
        }
        assert_eq!(covered + ARMS.iter().filter(|r| r.part == 0).count(), ARMS.len());
    }

    // spec: installer/SPEC.md §The consumer smoke — `--part` takes one of the roster's parts out of
    // the roster's own count, and nothing else
    #[test]
    fn the_part_operand_names_one_part_of_the_rosters_count() {
        let a = |v: &[&str]| part_arg(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let n = parts();
        assert_eq!(a(&[]), Ok(None));
        assert_eq!(a(&["--part", &format!("1/{}", n)]), Ok(Some(1)));
        assert_eq!(a(&["--part", &format!("{}/{}", n, n)]), Ok(Some(n)));
        assert!(a(&["--part", &format!("1/{}", n + 1)]).is_err());
        assert!(a(&["--part", &format!("0/{}", n)]).is_err());
        assert!(a(&["--part", &format!("{}/{}", n + 1, n)]).is_err());
        assert!(a(&["--part", "x"]).is_err());
        assert!(a(&["--part"]).is_err());
        assert!(a(&["--bogus"]).is_err());
    }

    // spec: installer/SPEC.md §The consumer smoke — a part run declares the arms it runs and no
    // other, so its log parses as its own roster
    #[test]
    fn a_part_run_declares_its_own_arms() {
        let d = declaration(Some(parts()));
        assert!(d.contains(&format!("{}build\n", ROSTER_LINE)));
        assert!(d.contains(&format!("{}artifact arm\n", ROSTER_LINE)) == (ARMS[ARMS.len() - 1].part == parts()));
        assert!(!d.contains(&format!("{}seed arm\n", ROSTER_LINE)) || parts() == 1);
        assert!(d.ends_with(&format!("{}{}\n", ROSTER_LINE, MARKER)));
        assert!(part_summary(1).starts_with(&format!("part 1 of {}: the setup arms, then profile invariant, seed arm", parts())));
    }

    // spec: installer/SPEC.md §The consumer smoke — the profile loop is one part's work, never a
    // setup arm's, and the seed arm reads the copies it kept, so the two share that part
    #[test]
    fn the_profile_loop_is_one_parts_work() {
        let part = |name: &str| ARMS.iter().find(|r| r.name == name).map(|r| r.part);
        assert!(part("profile invariant").is_some_and(|p| p != 0), "every part run repeats the profile loop");
        assert_eq!(part("seed arm"), part("profile invariant"));
    }

    // spec: installer/SPEC.md §The consumer smoke — every parenthetical renders with no
    // placeholder left, and a bare row prints its name alone
    #[test]
    fn every_header_renders_with_no_placeholder_left() {
        let mut state = Run::default();
        state.profile_min = "starter".to_string();
        state.version = "1.2.3".to_string();
        state.up_version = "1.2.4".to_string();
        for r in ARMS {
            let h = header(r, &state);
            assert!(h.starts_with(r.name), "{} renders as {}", r.name, h);
            assert!(!h.contains('{') && !h.contains('}'), "{} left a placeholder: {}", r.name, h);
        }
        assert_eq!(header(&ARMS[1], &state), "pack");
    }

    // spec: installer/SPEC.md §The consumer smoke — the preflight passes a dirty workflow
    // directory, refuses a dirty path anywhere else, and excludes nothing for a value not strictly
    // below the root
    #[test]
    fn the_preflight_passes_the_workflow_directory_alone() {
        let dir = std::env::temp_dir().join(format!("cw-smoke-preflight-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join(".workflow")).expect("cannot make the scratch repo");
        let root = dir.to_string_lossy().into_owned();
        let git = |args: &[&str]| {
            let mut argv = vec!["-C", root.as_str()];
            argv.extend_from_slice(args);
            proc::run(&programs::GIT, &argv).expect("git did not spawn");
        };
        git(&["init", "-q"]);
        git(&["config", "user.name", "Scratch"]);
        git(&["config", "user.email", "scratch@example.com"]);
        std::fs::write(dir.join("root.txt"), "a\n").expect("write root.txt");
        std::fs::write(dir.join(".workflow/log.txt"), "a\n").expect("write the workflow file");
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "scratch"]);
        let excluded = below_root(&root, ".workflow/");
        assert_eq!(excluded.as_deref(), Some(".workflow"));
        let check = |ex: Option<&str>| dirty_outside(&root, ex).expect("git status did not read the scratch repo");

        std::fs::write(dir.join(".workflow/log.txt"), "b\n").expect("modify the workflow file");
        std::fs::write(dir.join(".workflow/new.txt"), "b\n").expect("plant an untracked workflow file");
        assert!(check(excluded.as_deref()).is_empty(), "a dirty workflow directory refused");

        std::fs::write(dir.join("root.txt"), "b\n").expect("modify root.txt");
        std::fs::create_dir_all(dir.join("other")).expect("make an untracked directory");
        std::fs::write(dir.join("other/f.txt"), "b\n").expect("plant an untracked file");
        let dirty = check(excluded.as_deref());
        assert!(dirty.iter().any(|e| e.ends_with("root.txt")), "a modified root file passed: {:?}", dirty);
        assert!(dirty.iter().any(|e| e.ends_with("other/")), "an untracked directory passed: {:?}", dirty);
        assert!(!dirty.iter().any(|e| e.contains(".workflow")), "the excluded directory was named: {:?}", dirty);

        git(&["checkout", "-q", "--", "root.txt"]);
        std::fs::remove_dir_all(dir.join("other")).expect("remove the untracked directory");
        for bad in [".", "../x", ""] {
            let ex = below_root(&root, bad);
            assert_eq!(ex, None, "{:?} was taken as below the root", bad);
            assert!(!check(ex.as_deref()).is_empty(), "with {:?} the workflow edit passed", bad);
        }
        assert_eq!(below_root(&root, "missing"), None, "a missing directory was excluded");

        if cfg!(unix) {
            for d in ["wf*", "wf1"] {
                std::fs::create_dir_all(dir.join(d)).expect("make a workflow-shaped directory");
                std::fs::write(dir.join(d).join("f.txt"), "a\n").expect("write");
            }
            git(&["add", "."]);
            git(&["commit", "-q", "-m", "glob-shaped"]);
            for d in ["wf*", "wf1"] {
                std::fs::write(dir.join(d).join("f.txt"), "b\n").expect("modify");
            }
            let globbed = check(below_root(&root, "wf*").as_deref());
            assert!(globbed.iter().any(|e| e.ends_with("wf1/f.txt")), "the glob excluded a directory it matched: {:?}", globbed);
            assert!(!globbed.iter().any(|e| e.contains("wf*")), "the literal directory was not excluded: {:?}", globbed);
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §The consumer smoke — a workflow directory that is, holds or lies under
    // a directory the smoke reads is excluded nowhere, and one beside them is
    #[test]
    fn a_workflow_directory_the_smoke_reads_is_not_excluded() {
        let root = "/repo";
        let reads: Vec<String> = ["docs", "vendored/a/", "native"].iter().map(|s| s.to_string()).collect();
        for read in ["docs", "docs/sub", "vendored", "vendored/a", "native/src"] {
            assert!(reads_beneath(root, read, &reads), "{} was excluded", read);
        }
        for beside in [".workflow", "docsx", "vendored-b"] {
            assert!(!reads_beneath(root, beside, &reads), "{} was refused", beside);
        }
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — the declaration this arm prints is
    // what the parser's log-only form reads: a clean log yields every arm `pass`, in table order
    #[test]
    fn the_declared_roster_is_the_one_the_log_only_parser_reads() {
        let mut log = declaration(None);
        for r in ARMS {
            log.push_str(&format!("{} (detail)\n  narration\n", r.name));
        }
        log.push_str(&format!("{} (summary)\n", MARKER));
        let path = std::env::temp_dir().join(format!("cw-installer-smoke-roster-{}.log", std::process::id()));
        std::fs::write(&path, log).expect("write the log");
        let got = crate::emit::parse_smoke_log::emit(&[path.display().to_string()]);
        let _ = std::fs::remove_file(&path);
        let want: String = ARMS.iter().map(|r| format!("{} pass\n", r.name.replace(' ', "-"))).collect();
        assert_eq!(got.expect("the parser refused the arm's own declaration"), want);
    }
}
