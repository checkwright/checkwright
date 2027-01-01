// spec: gate-sdk/SPEC.md §Fail-closed contract — the crate's one shipped spawn site outside the
// one declared `spawn-funnel-exempt:` shape, so the captured-emptiness false-green has no
// spelling elsewhere and no spawn goes around the Windows resolution below
use crate::programs::Program;
use std::process::Command;

// spec: gate-sdk/SPEC.md §Fail-closed contract — a child that ran. Constructing one is the
// proof the spawn succeeded, which is the half `Command::output()`'s `Ok` actually carries.
pub struct Completed {
    status: std::process::ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Completed {
    // spec: gate-sdk/SPEC.md §Fail-closed contract — the only path to stdout, and it reads
    // the status rather than sitting beside it, so a caller cannot reach a crashed child's
    // empty capture and branch on its emptiness
    pub fn stdout(&self) -> Option<&[u8]> {
        if self.status.success() {
            Some(&self.stdout)
        } else {
            None
        }
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the exit code for a caller whose child
    // grades its own outcome by it: `git grep` says 1 for no-match and ≥2 for an error, and
    // folding both into `None` makes an unreadable corpus read as a clean one
    pub fn code(&self) -> Option<i32> {
        self.status.code()
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the same widening `Merged` carries, for a
    // caller that *prints* a failed child's status rather than branching on it: a signal-killed
    // child reports `128 + n`, the spelling bash's own `$?` gave the shell forms this replaced
    pub fn reported_code(&self) -> i32 {
        exit_code(&self.status)
    }

    // spec: gate-sdk/SPEC.md §run-gates — the comparison face: both streams whatever the status,
    // for a caller that compares one child's whole account against another's and grades neither
    // by its emptiness
    pub fn streams(&self) -> (&[u8], &[u8]) {
        (&self.stdout, &self.stderr)
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the sanctioned widening: the failed child's
    // whole account of itself, reachable only where `stdout()` already said `None`, composed into
    // a `String` so no caller can parse it back into a verdict
    pub fn failure_report(&self) -> Option<String> {
        if self.status.success() {
            return None;
        }
        let part = |label: &str, raw: &[u8]| {
            let s = String::from_utf8_lossy(raw).trim().to_string();
            if s.is_empty() {
                format!("{}: <empty>", label)
            } else {
                format!("{}: {}", label, s)
            }
        };
        Some(format!(
            "exit {}; {}; {}",
            exit_code(&self.status),
            part("stdout", &self.stdout),
            part("stderr", &self.stderr)
        ))
    }
}

// spec: gate-sdk/SPEC.md §check-crate-arms — every child this module builds; under the test build
// it reads no host git configuration, and a caller's own value for either name still wins
fn command<A: AsRef<std::ffi::OsStr>>(program: &Program, target: &str, args: &[A], cwd: Option<&std::path::Path>) -> Command {
    let mut cmd = Command::new(target);
    pins(&mut cmd, program);
    cmd.args(args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let git = git_reading(program, args, cwd);
    if git.starts_repository || git.aim.is_some_and(|dir| crate::walk::another_repository(&dir)) {
        for name in GIT_REPO_LOCATORS {
            cmd.env_remove(name);
        }
    }
    cmd
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the one step that strips and sets a child's
// environment, in that order, so a name both lists hold ends set
fn shape_env<U, K, V>(cmd: &mut Command, unset: &[U], set: &[(K, V)])
where
    U: AsRef<std::ffi::OsStr>,
    K: AsRef<std::ffi::OsStr>,
    V: AsRef<std::ffi::OsStr>,
{
    for name in unset {
        cmd.env_remove(name);
    }
    for (name, value) in set {
        cmd.env(name, value);
    }
}

// spec: gate-sdk/SPEC.md §The crate's crosser — what a git child's own words say of its repository;
// empty for any other program
#[derive(Default)]
struct GitReading {
    aim: Option<std::path::PathBuf>,
    starts_repository: bool,
}

// spec: gate-sdk/SPEC.md §The crate's crosser — the aim is the child's own working directory with
// each global `-C` joined onto it, none where neither is given; `init` and `clone` start a repository
fn git_reading<A: AsRef<std::ffi::OsStr>>(program: &Program, args: &[A], cwd: Option<&std::path::Path>) -> GitReading {
    let mut git = GitReading::default();
    if program.name() != "git" {
        return git;
    }
    git.aim = cwd.map(std::path::Path::to_path_buf);
    let mut words = args.iter().map(AsRef::as_ref);
    while let Some(word) = words.next().and_then(std::ffi::OsStr::to_str) {
        match word {
            "-C" => {
                let Some(dir) = words.next() else { break };
                git.aim = Some(git.aim.map_or_else(|| dir.into(), |a| a.join(dir)));
            }
            "-c" => {
                words.next();
            }
            w if w.starts_with('-') => {}
            verb => {
                git.starts_repository = matches!(verb, "init" | "clone");
                break;
            }
        }
    }
    git
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the pins every child carries, set before a face
// applies its caller's environment and re-applied by the isolated face after its clear
fn pins(cmd: &mut Command, program: &Program) {
    git_isolation::pin(cmd);
    if program.takes_c_locale() {
        // spec: gate-sdk/SPEC.md §Fail-closed contract — a live record is an unrestored path's, kept
        // so the outermost caller's locale wins
        let record = std::env::var_os(CALLER_LOCALE).unwrap_or_else(|| caller_record(std::env::var_os("LC_ALL")));
        cmd.env(CALLER_LOCALE, record).env("LC_ALL", "C");
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the invoking `LC_ALL` a pinned child carries, so the
// binary's image a roster tool launches restores it before anything runs
const CALLER_LOCALE: &str = "CHECKWRIGHT_GATES_CALLER_LC_ALL";
const UNSET: &str = "unset";

fn caller_record(lc_all: Option<std::ffi::OsString>) -> std::ffi::OsString {
    lc_all.map_or_else(
        || UNSET.into(),
        |v| {
            let mut r = std::ffi::OsString::from("=");
            r.push(v);
            r
        },
    )
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — `None` a record of neither form, `Some(None)` an
// unset caller, `Some(Some(v))` a caller's value, the empty one included
fn caller_value(record: &std::ffi::OsStr) -> Option<Option<std::ffi::OsString>> {
    if record == UNSET {
        return Some(None);
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        record.as_bytes().strip_prefix(b"=").map(|v| Some(std::ffi::OsString::from_vec(v.to_vec())))
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let wide: Vec<u16> = record.encode_wide().collect();
        wide.strip_prefix(&[u16::from(b'=')]).map(|v| Some(std::ffi::OsString::from_wide(v)))
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the binary image's first act: the caller's `LC_ALL`
// back as it was, and the record gone so it reaches no child
pub fn restore_caller_locale() {
    let Some(record) = std::env::var_os(CALLER_LOCALE) else { return };
    let env = crate::knobenv::lock();
    match caller_value(&record) {
        Some(Some(v)) => env.set_os("LC_ALL", &v),
        Some(None) => env.remove("LC_ALL"),
        None => {}
    }
    env.remove(CALLER_LOCALE);
}

mod git_isolation {
    #[cfg(not(test))]
    pub fn pin(_: &mut std::process::Command) {}

    #[cfg(test)]
    static GLOBAL: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

    // spec: gate-sdk/SPEC.md §check-crate-arms — the empty global file, and no system file off
    // native Windows
    #[cfg(test)]
    pub fn pin(cmd: &mut std::process::Command) {
        let global = GLOBAL.get_or_init(|| {
            let p = super::private_system_temp()
                .as_ref()
                .expect("the unit tests' private temp dir")
                .join("test-empty.gitconfig");
            let _ = std::fs::File::create(&p);
            p
        });
        cmd.env("GIT_CONFIG_GLOBAL", global);
        if !cfg!(windows) {
            cmd.env("GIT_CONFIG_NOSYSTEM", "1");
        }
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — `Err` is a *spawn* failure and nothing
// else, so folding it into a benign branch is something a caller has to write down rather
// than inherit from one `Result` that meant two things at once
pub fn run(program: &Program, args: &[&str]) -> Result<Completed, String> {
    run_without(program, args, &[])
}

// spec: guard-kit/SPEC.md §The generic ruleset — `run` with names stripped from the child's
// environment: a query of another repository must not inherit the variables naming this one
pub fn run_without(program: &Program, args: &[&str], unset: &[&str]) -> Result<Completed, String> {
    separate(program, args, &[], None, unset)
}

// spec: context-kit/SPEC.md §The session-context hook — `run` in the configuration root with the
// designation exported, the shape `run` cannot carry: a brief's child reads the project, not the clone
pub fn run_in(program: &Program, args: &[&str], env: &[(String, String)], cwd: Option<&std::path::Path>) -> Result<Completed, String> {
    separate(program, args, env, cwd, &[])
}

fn separate(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: Option<&std::path::Path>,
    unset: &[&str],
) -> Result<Completed, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let target = spawn_target(program.invocation())?;
    let mut cmd = command(program, target.as_ref(), args, cwd);
    shape_env(&mut cmd, unset, env);
    let out = cmd.output().map_err(|e| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    })?;
    Ok(Completed {
        status: out.status,
        stdout: out.stdout,
        stderr: out.stderr,
    })
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the wrapper contract's presence probe, bash's
// `command -v <prog>`: it exists so a wrapper's refusal is its own message at the shell form's
// own point in the order, with `run`'s `Err` arm left as the backstop
pub fn on_path(program: &Program) -> bool {
    which(program.invocation()).is_some()
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the same probe reporting *where* it resolved,
// `command -v`'s stdout rather than its exit status: a caller that renders the resolved path must
// not walk PATH a second time to learn it.
pub fn which(program: &str) -> Option<String> {
    #[cfg(windows)]
    let pathext = Some(std::env::var("PATHEXT").unwrap_or_default());
    #[cfg(not(windows))]
    let pathext: Option<String> = None;
    resolve_on_path(
        program,
        std::env::var_os("PATH").as_deref(),
        pathext.as_deref(),
        is_executable,
    )
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the fallback the section names, spelled once so
// the candidate set has a value when the host offers none
const PATHEXT_DEFAULT: &str = ".COM;.EXE;.BAT;.CMD";

// spec: gate-sdk/SPEC.md §Fail-closed contract — the crate's single owner of what an *installed*
// program may be named; `None` is a platform with no such question, so no caller appends an
// extension of its own and the two substrates stop disagreeing
// spec: gate-sdk/SPEC.md §Fail-closed contract — the bare name is the LAST candidate: Windows
// will not execute an extensionless file, so a bare-first order was the POSIX rule applied on
// the one platform that does not use it
fn exe_candidates(program: &str, pathext: Option<&str>) -> Vec<String> {
    let Some(raw) = pathext else {
        return vec![program.to_string()];
    };
    let raw = if raw.trim().is_empty() {
        PATHEXT_DEFAULT
    } else {
        raw
    };
    let mut out: Vec<String> = raw
        .split(';')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .map(|e| format!("{}{}", program, e))
        .collect();
    out.push(program.to_string());
    out
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the spawn's own resolution, the same `which` the
// probe answers from, so `on_path(P)` true means the spawn of `P` reaches the file `which(P)`
// named
#[cfg(windows)]
fn spawn_target(program: &str) -> Result<std::borrow::Cow<'_, str>, String> {
    let dirs: Vec<std::path::PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    let pathext = std::env::var("PATHEXT").unwrap_or_default();
    let system_root = std::env::var("SystemRoot").ok();
    spawn_resolution(
        program,
        &dirs,
        Some(pathext.as_str()),
        system_root.as_deref(),
        is_executable,
    )
    .map(std::borrow::Cow::Owned)
}

// spec: gate-sdk/SPEC.md §The gate-authoring surface — the spawn's resolution taken before a raw
// spawn such as `dispatch`, so a system-directory homonym is refused rather than started
#[cfg(windows)]
pub fn resolve_for_dispatch(program: &str) -> Result<String, String> {
    spawn_target(program).map(std::borrow::Cow::into_owned)
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the pass-through arm, `resolve_floor_tool`'s own
// ground: resolving here would swap the spawned literal for an absolute path on every host the
// battery runs on
#[cfg(not(windows))]
fn spawn_target(program: &str) -> Result<std::borrow::Cow<'_, str>, String> {
    Ok(std::borrow::Cow::Borrowed(program))
}

// spec: gate-sdk/SPEC.md §check-graph — the funnel's decision as a pure function of its inputs,
// `resolve_on_path`'s own shape: the roster picks which face resolves, and a host that cannot
// execute the Windows arm still asserts it by injecting the three
#[cfg_attr(not(windows), allow(dead_code))]
fn spawn_resolution<F: Fn(&std::path::Path) -> bool>(
    program: &str,
    dirs: &[std::path::PathBuf],
    pathext: Option<&str>,
    system_root: Option<&str>,
    exists: F,
) -> Result<String, String> {
    // spec: gate-sdk/SPEC.md §Fail-closed contract — an argv[0] carrying a separator is a path
    // the caller already resolved, never a name for the platform to search, so it passes through
    // untouched
    if program.contains('/') || program.contains('\\') {
        return Ok(program.to_string());
    }
    // spec: gate-sdk/SPEC.md §check-graph — the system-directory rejection is program-class-
    // specific: a name the roster does not carry has no homonym there and earns no rejection
    let homonym = is_system_dir_homonym(program);
    let root = if homonym { system_root } else { None };
    match resolve_outside_system_dir(program, dirs, pathext, root, exists) {
        Ok(p) => Ok(p),
        Err(e) if homonym => Err(e),
        Err(_) => Ok(program.to_string()),
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the resolution as a pure function of its three
// inputs, because the arms that matter cannot execute on the host that develops them: the caller
// reads the environment, this decides, and a test supplies both halves
pub(crate) fn resolve_on_path<F: Fn(&std::path::Path) -> bool>(
    program: &str,
    path: Option<&std::ffi::OsStr>,
    pathext: Option<&str>,
    exists: F,
) -> Option<String> {
    let candidates = exe_candidates(program, pathext);
    if program.contains('/') {
        return candidates
            .iter()
            .find(|c| exists(std::path::Path::new(c)))
            .cloned();
    }
    let path = path?;
    // spec: gate-sdk/SPEC.md §Fail-closed contract — the separator is std's, never a literal, so a
    // drive letter's colon does not shear every entry past the first into a fragment
    std::env::split_paths(path).find_map(|dir| {
        let dir = if dir.as_os_str().is_empty() {
            std::path::PathBuf::from(".")
        } else {
            dir
        };
        candidates
            .iter()
            .map(|c| dir.join(c))
            .find(|p| exists(p))
            .map(|p| p.display().to_string())
    })
}

// spec: gate-sdk/SPEC.md §check-graph — the three views Windows shows one system directory
// through; all three reach the same WSL launcher, so rejecting `System32` alone leaves a PATH
// spelled with either of its siblings walking straight around the rejection
const WINDOWS_SYSTEM_DIR_VIEWS: [&str; 3] = ["System32", "SysWOW64", "Sysnative"];

// spec: gate-sdk/SPEC.md §check-graph — the governed roster: a name belongs here when the Windows
// system directory ships a program of that name that is NOT the program the payload wants, and a
// host offering it nowhere else refuses; a platform fact, so no knob widens it
#[cfg_attr(not(windows), allow(dead_code))]
const SYSTEM_DIR_HOMONYMS: &[&str] = &["bash"];

// spec: gate-sdk/SPEC.md §check-graph — the roster's one lookup, by exact match against the
// unresolved program name the caller passed
#[cfg_attr(not(windows), allow(dead_code))]
fn is_system_dir_homonym(program: &str) -> bool {
    SYSTEM_DIR_HOMONYMS.contains(&program)
}

// spec: gate-sdk/SPEC.md §check-graph — a directory folded the way Windows compares one, case and
// separator both: `c:/windows/system32` and `C:\Windows\System32` are one directory, and a
// comparison that missed that would pass on every developer host and fail on the one host at issue
fn windows_dir_key(p: &std::path::Path) -> String {
    p.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

// spec: gate-sdk/SPEC.md §check-graph — the rejection as a pure function of its inputs, the shape
// `resolve_on_path`'s tests already drive: the caller reads the environment and this decides, so
// the Windows arm is asserted from a host that can never execute it
// spec: gate-sdk/SPEC.md §check-graph — the directories arrive already split because a Windows
// PATH cannot survive `split_paths` on a POSIX host, which is what makes the arm injectable
fn resolve_outside_system_dir<F: Fn(&std::path::Path) -> bool>(
    program: &str,
    dirs: &[std::path::PathBuf],
    pathext: Option<&str>,
    system_root: Option<&str>,
    exists: F,
) -> Result<String, String> {
    let candidates = exe_candidates(program, pathext);
    let rejected: Vec<String> = system_root
        .into_iter()
        .flat_map(|root| {
            WINDOWS_SYSTEM_DIR_VIEWS
                .iter()
                .map(move |view| windows_dir_key(&std::path::Path::new(root).join(view)))
        })
        .collect();
    dirs.iter()
        .filter(|dir| !rejected.contains(&windows_dir_key(dir.as_path())))
        .find_map(|dir| {
            let dir: &std::path::Path = if dir.as_os_str().is_empty() {
                std::path::Path::new(".")
            } else {
                dir.as_path()
            };
            candidates
                .iter()
                .map(|c| dir.join(c))
                .find(|p| exists(p))
                .map(|p| p.display().to_string())
        })
        .ok_or_else(|| {
            format!(
                "cannot resolve {0} to an executable on PATH — a Windows system directory is \
                 skipped, its {0} being the WSL launcher rather than a shell; the check could not \
                 run, treating as failure (not clean)",
                program
            )
        })
}

// spec: installer/SPEC.md §The consumer smoke — where a program resolves under a PATH a caller
// built for a child rather than the one this process holds, with the system-directory rejection
// the spawn funnel applies, so a mask's proof reads the answer the masked child's own spawn gets
pub(crate) fn resolve_as_spawned(program: &str, path: &std::ffi::OsStr) -> Option<String> {
    #[cfg(windows)]
    {
        let dirs: Vec<std::path::PathBuf> = std::env::split_paths(path).collect();
        let pathext = std::env::var("PATHEXT").unwrap_or_default();
        let root = if is_system_dir_homonym(program) { std::env::var("SystemRoot").ok() } else { None };
        resolve_outside_system_dir(program, &dirs, Some(pathext.as_str()), root.as_deref(), is_executable).ok()
    }
    #[cfg(not(windows))]
    {
        resolve_on_path(program, Some(path), None, is_executable)
    }
}

// spec: delegation-kit/SPEC.md §The host preflight — whether a spawned word resolves, with nothing
// run: a word holding a separator against `dir` under the candidate set an installed name takes, and
// a name as `resolve_as_spawned` resolves it on this process's `PATH`
pub(crate) fn resolves_as_spawned_from(program: &str, dir: &std::path::Path) -> bool {
    if program.contains('/') || (cfg!(windows) && program.contains('\\')) {
        #[cfg(windows)]
        let pathext = Some(std::env::var("PATHEXT").unwrap_or_default());
        #[cfg(not(windows))]
        let pathext: Option<String> = None;
        let at = crate::walk::abs_against(&dir.to_string_lossy(), program);
        return exe_candidates(&at, pathext.as_deref()).iter().any(|c| is_executable(std::path::Path::new(c)));
    }
    std::env::var_os("PATH").is_some_and(|path| resolve_as_spawned(program, &path).is_some())
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the file this process's `PATH` supplies a
// name from, read under a caller's rule on which entries may answer; no `PATH` has no such entry
pub(crate) fn supplied_by_fixed_entry(program: &str, fixed: impl Fn(&std::path::Path) -> bool) -> Result<Option<std::path::PathBuf>, std::path::PathBuf> {
    let dirs: Vec<std::path::PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    #[cfg(windows)]
    let (pathext, root) = (Some(std::env::var("PATHEXT").unwrap_or_default()), std::env::var("SystemRoot").ok());
    #[cfg(not(windows))]
    let (pathext, root): (Option<String>, Option<String>) = (None, None);
    walk_fixed_entries(program, &dirs, pathext.as_deref(), root.as_deref(), fixed, is_executable)
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the walk's pure form: the first file an
// entry holds, `None` where no entry holds one, and `Err` of the first entry that is not `fixed`
// where none before it does, since what such an entry holds is unread
fn walk_fixed_entries(
    program: &str,
    dirs: &[std::path::PathBuf],
    pathext: Option<&str>,
    system_root: Option<&str>,
    fixed: impl Fn(&std::path::Path) -> bool,
    exists: impl Fn(&std::path::Path) -> bool,
) -> Result<Option<std::path::PathBuf>, std::path::PathBuf> {
    let candidates = exe_candidates(program, pathext);
    let skipped = system_root.filter(|_| is_system_dir_homonym(program));
    for dir in dirs.iter().filter(|d| !skipped.is_some_and(|root| is_windows_system_dir(d, root))) {
        if !fixed(dir) {
            return Err(dir.clone());
        }
        if let Some(held) = candidates.iter().map(|c| dir.join(c)).find(|p| exists(p)) {
            return Ok(Some(held));
        }
    }
    Ok(None)
}

// spec: gate-sdk/SPEC.md §check-graph — one directory held against every view Windows shows its
// system directory through, folded as Windows compares directories
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn is_windows_system_dir(dir: &std::path::Path, system_root: &str) -> bool {
    let key = windows_dir_key(dir);
    WINDOWS_SYSTEM_DIR_VIEWS
        .iter()
        .any(|view| windows_dir_key(&std::path::Path::new(system_root).join(view)) == key)
}

// spec: context-kit/SPEC.md §bin/env-probe — a REPORTING resolver: its value is rendered in
// doctor's banner and the env-probe emitter, which is the identity the funnel cannot absorb and why
// it keeps its own callers
// spec: context-kit/SPEC.md §bin/env-probe — a host offering the tool nowhere outside the system
// directory falls back to the bare name rather than refusing: the verdict is then the roster's own
// absent or wrong-impl, which is the true reading of such a host and the fail-closed direction.
#[cfg(windows)]
pub fn resolve_floor_tool(program: &Program) -> Program {
    let dirs: Vec<std::path::PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    let pathext = std::env::var("PATHEXT").unwrap_or_default();
    let system_root = std::env::var("SystemRoot").ok();
    match resolve_outside_system_dir(
        program.invocation(),
        &dirs,
        Some(pathext.as_str()),
        system_root.as_deref(),
        is_executable,
    ) {
        Ok(p) => program.clone().at(p),
        Err(_) => program.clone(),
    }
}

// spec: context-kit/SPEC.md §bin/env-probe — the name passes through where the platform has no
// system-directory homonym: a POSIX spawn already searches `PATH` and nothing else, and resolving
// here would swap the spawned literal for an absolute path on every host the battery runs on.
#[cfg(not(windows))]
pub fn resolve_floor_tool(program: &Program) -> Program {
    program.clone()
}

// spec: gate-sdk/SPEC.md §check-gate-binary-fresh — the crate's one executability predicate, in
// the two forms the platform admits: an execute bit on unix, mere file-ness where the filesystem
// carries none
#[cfg(unix)]
pub fn is_executable(p: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
pub fn is_executable(p: &std::path::Path) -> bool {
    p.is_file()
}

const UNLINKED_MARK: &str = " (deleted)";

// spec: gate-sdk/SPEC.md §Fail-closed contract — the name this process was started under, the
// kernel's mark for an unlinked file dropped where the marked name is no file: for a path handed to
// a process that outlives this one, or read for the directories above it
fn started_from(exe: std::path::PathBuf) -> std::path::PathBuf {
    if exe.exists() {
        return exe;
    }
    match exe.to_str().and_then(|s| s.strip_suffix(UNLINKED_MARK)) {
        Some(name) => std::path::PathBuf::from(name),
        None => exe,
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the running image: the start name while it is
// still a file, else the process's own image link where the host carries one, so a child spawned or
// a copy taken after the file was replaced is the build that is running
fn image(exe: std::path::PathBuf, link: &std::path::Path) -> std::path::PathBuf {
    if exe.is_file() {
        exe
    } else if link.exists() {
        link.to_path_buf()
    } else {
        started_from(exe)
    }
}

pub fn self_path() -> std::io::Result<std::path::PathBuf> {
    std::env::current_exe().map(started_from)
}

pub fn self_image() -> std::io::Result<std::path::PathBuf> {
    let link = format!("/proc/{}/exe", std::process::id());
    std::env::current_exe().map(|exe| image(exe, std::path::Path::new(&link)))
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a child whose two streams were merged, the
// `2>&1` capture a wrapper's shell form takes; the false green is closed on the `succeeded()`
// side rather than by withholding the report
pub struct Merged {
    status: std::process::ExitStatus,
    output: Vec<u8>,
}

impl Merged {
    pub fn succeeded(&self) -> bool {
        self.status.success()
    }

    pub fn output(&self) -> &[u8] {
        &self.output
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the exit code for a wrapper whose program
    // grades itself by it: ShellCheck says 1 for findings and ≥2 for an error it could not lint
    // past, and folding both into `succeeded()` makes an unlintable fragment read as findings
    pub fn code(&self) -> Option<i32> {
        self.status.code()
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the same code for a wrapper that *prints* it
    // rather than branching on it, and that section owns why the two accessors are distinct rather
    // than one.
    pub fn reported_code(&self) -> i32 {
        exit_code(&self.status)
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — `run`'s merged-capture face: two handles on one
// file description (`try_clone` is `dup`), `dispatch`'s own technique, so the streams interleave
// as bash's `2>&1` did rather than concatenating in the wrong order
pub fn run_merged(program: &Program, args: &[&str]) -> Result<Merged, String> {
    run_merged_in(program, args, &[], None)
}

// spec: gate-sdk/SPEC.md §check-crate-arms — the variables that name a repository or a part of one; a
// child inheriting them reads or writes the caller's instead of its own, so check-crate-arms and
// check-kit-roots-dialect (§check-kit-roots-dialect) strip them from theirs
pub const GIT_REPO_LOCATORS: &[&str] = &["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_CONFIG"];

// spec: gate-sdk/SPEC.md §check-crate-arms — git's repository locators and the project designation,
// the set a spawn into a sandbox strips: either would re-root the sandbox onto the invoker's tree
pub fn sandbox_locators() -> Vec<&'static str> {
    GIT_REPO_LOCATORS.iter().copied().chain([crate::walk::PROJECT_VAR]).collect()
}

// spec: gate-sdk/SPEC.md §check-crate-arms — a sandbox runner's stand-in child: an inherited project
// designation is printed at exit 7, else `unset` at exit 0; a child writes it, so no sibling fork
// holds it open
#[cfg(all(test, unix))]
pub(crate) fn designation_echo(dir: &std::path::Path) -> String {
    let stub = crate::walk::child(dir, "designation-echo").display().to_string();
    let body = "#!/bin/sh\n[ -n \"${GATE_SDK_PROJECT+set}\" ] && { printf '%s\\n' \"$GATE_SDK_PROJECT\"; exit 7; }\necho unset\n";
    let wrote = run(&crate::programs::BASH, &["-c", "printf '%s' \"$1\" > \"$2\" && chmod +x \"$2\"", "stub", body, &stub])
        .expect("the stub writer ran");
    assert!(wrote.stdout().is_some(), "the stub writer failed");
    stub
}

// spec: gate-sdk/SPEC.md §check-crate-arms — `run_merged` with names stripped from the child's
// environment, the one shape it cannot carry: a suite spawned under a hook must not inherit it
pub fn run_merged_without<S: AsRef<std::ffi::OsStr>>(program: &Program, args: &[&str], unset: &[S]) -> Result<Merged, String> {
    let unset: Vec<&std::ffi::OsStr> = unset.iter().map(AsRef::as_ref).collect();
    merged(program, args, &[], None, false, &unset)
}

// spec: gate-sdk/SPEC.md §run-gate-tests — `run_merged` with the child's own working directory and
// environment additions, the one shape `run_merged` cannot carry: a fixture case runs *inside* its
// own case dir, and setting the caller's cwd instead would be process-global.
pub fn run_merged_in(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: Option<&std::path::Path>,
) -> Result<Merged, String> {
    merged(program, args, env, cwd, false, &[])
}

// spec: installer/SPEC.md §The consumer smoke — `run_merged_in` with names stripped as well, the one
// shape it cannot carry: a scratch consumer's child meets no knob the invoker exported
pub fn run_merged_scrubbed(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: &std::path::Path,
    unset: &[&str],
) -> Result<Merged, String> {
    let unset: Vec<&std::ffi::OsStr> = unset.iter().map(std::ffi::OsStr::new).collect();
    merged(program, args, env, Some(cwd), false, &unset)
}

// spec: canon-kit/SPEC.md §check-fence-run — `run_merged_in` whose child inherits no variable at
// all: the environment is exactly `env`, the fixed one a documented fence runs under. The child runs in
// a process group of its own, a job object on Windows, which ends with it
pub fn run_merged_isolated(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: &std::path::Path,
) -> Result<Merged, String> {
    merged(program, args, env, Some(cwd), true, &[])
}

fn merged(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: Option<&std::path::Path>,
    isolated: bool,
    unset: &[&std::ffi::OsStr],
) -> Result<Merged, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let spawn_err = |e: std::io::Error| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    };
    let capture = temp_base()?.join(format!(
        "checkwright-merged.{}.{}",
        std::process::id(),
        MERGE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let out = std::fs::File::create(&capture).map_err(spawn_err)?;
    let err = out.try_clone().map_err(spawn_err)?;
    let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, cwd);
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(out))
        .stderr(std::process::Stdio::from(err));
    if isolated {
        cmd.env_clear();
        pins(&mut cmd, program);
    }
    shape_env(&mut cmd, unset, env);
    let status = if isolated { ended_whole(cmd) } else { cmd.status() };
    let status = match status {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_file(&capture);
            return Err(spawn_err(e));
        }
    };
    let output = std::fs::read(&capture).map_err(spawn_err)?;
    let _ = std::fs::remove_file(&capture);
    Ok(Merged { status, output })
}

// spec: canon-kit/SPEC.md §check-fence-run — the seconds a process a fence left running has between the
// signal that ends its group and the kill
const LEFT_GRACE: u64 = 2;

fn ended_whole(cmd: Command) -> std::io::Result<std::process::ExitStatus> {
    match Tree::spawn_stopped(cmd)?.wait_stopped(None, Stop { grace: LEFT_GRACE }).0 {
        Ended::Exited(status) => Ok(status),
        Ended::Lost(e) => Err(e),
        Ended::TimedOut => Err(std::io::ErrorKind::TimedOut.into()),
    }
}

// spec: installer/SPEC.md §The update notice — a bound the monotonic clock cannot add to the spawn's
// instant never expires; the overflowing sum would panic after the spawn and drop the child unreaped
fn deadline_after(start: std::time::Instant, secs: u64) -> Option<std::time::Instant> {
    start.checked_add(std::time::Duration::from_secs(secs))
}

fn past(deadline: Option<std::time::Instant>) -> bool {
    deadline.is_some_and(|d| std::time::Instant::now() >= d)
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the bounded call's failure is typed:
// `Spawn` is a child that never started, carrying the operating system's own rendering, and `Wait`
// is a child that started and could not be waited on
pub enum BoundedError {
    Spawn(String),
    Wait,
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `run` under a wall-clock bound, the
// one shape `run` cannot carry: a hook member calling a consumer-named reader must not hang a turn
// on it. `Ok(None)` is the bound expiring, `timeout(1)`'s 124; a `cwd` of none is the parent's own.
pub fn run_bounded_in(
    program: &Program,
    args: &[&str],
    cwd: Option<&std::path::Path>,
    secs: u64,
) -> Result<Option<i32>, BoundedError> {
    bounded_in(program, args, cwd, secs, None)
}

// spec: delegation-kit/SPEC.md §The keyed verdict — the producer's spawn, and the post-turn command's,
// stopped as a group
pub fn run_bounded_stopped_in<A: AsRef<std::ffi::OsStr>>(
    program: &Program,
    args: &[A],
    cwd: Option<&std::path::Path>,
    secs: u64,
    stop: Stop,
) -> Result<Option<i32>, BoundedError> {
    bounded_in(program, args, cwd, secs, Some(stop))
}

fn bounded_in<A: AsRef<std::ffi::OsStr>>(
    program: &Program,
    args: &[A],
    cwd: Option<&std::path::Path>,
    secs: u64,
    stop: Option<Stop>,
) -> Result<Option<i32>, BoundedError> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let target = spawn_target(program.invocation()).map_err(BoundedError::Spawn)?;
    let mut cmd = command(program, target.as_ref(), args, cwd);
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // spec: gate-sdk/SPEC.md §The program roster — with no stop of its own the tree is killed outright at
    // the bound and left alone at its program's exit, and an interrupt still stops it
    let sweep = stop.is_some();
    let mut tree = Tree::spawn_caught(cmd, sweep).map_err(|e| BoundedError::Spawn(e.to_string()))?;
    let deadline = deadline_after(std::time::Instant::now(), secs);
    let caught = stop.unwrap_or(Stop { grace: CAUGHT_GRACE });
    match tree.wait_until(&mut || past(deadline), stop.unwrap_or(Stop { grace: 0 }), caught, sweep).0 {
        Ended::Exited(status) => Ok(Some(exit_code(&status))),
        Ended::TimedOut => Ok(None),
        Ended::Lost(_) => Err(BoundedError::Wait),
    }
}

// spec: installer/SPEC.md §The update notice — the bound reaches the child's process tree, a unix
// process group or a Windows job object
struct Tree {
    #[cfg(unix)]
    group: Group,
    #[cfg(unix)]
    wrote: Option<u64>,
    #[cfg(unix)]
    _held: interrupt::Held,
    #[cfg(windows)]
    child: std::process::Child,
    #[cfg(windows)]
    job: kernel32::Handle,
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: what a stop signals, by its
// leader's id: the group the leader leads, or the leader itself where it is `alone` in the caller's own
#[cfg(unix)]
#[derive(Clone, Copy)]
struct Group {
    leader: libc::pid_t,
    alone: bool,
    collected: bool,
}

// spec: gate-sdk/SPEC.md §run-gates — a leader's end, the bytes its tree wrote, and when it was collected
#[cfg(unix)]
type Counted = (std::process::ExitStatus, Option<u64>);
#[cfg(unix)]
type Collected = (std::io::Result<Counted>, std::time::Instant);

#[cfg(unix)]
impl Group {
    fn send(&self, sig: libc::c_int) -> bool {
        let target = if self.alone { self.leader } else { -self.leader };
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
        // `kill` touches no memory the crate owns
        unsafe { libc::kill(target, sig) == 0 }
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: the leader's exit, read
    // without its reap so its pid stays the group's reserved id; `hang` is `WNOHANG`, or 0 to wait for it
    fn exited(&self, hang: libc::c_int) -> std::io::Result<bool> {
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
        // the call writes only the zeroed stack-local `siginfo_t` it is given
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        loop {
            let flags = libc::WEXITED | libc::WNOWAIT | hang;
            if unsafe { libc::waitid(libc::P_PID, self.leader as libc::id_t, &mut info, flags) } == 0 {
                return Ok(info.si_signo == libc::SIGCHLD);
            }
            let e = std::io::Error::last_os_error();
            if e.kind() != std::io::ErrorKind::Interrupted {
                return Err(e);
            }
        }
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: one look at a signalled group:
    // its leader's end where this look collected it, and whether the stop is over. At the deadline an
    // uncollected leader's group is killed first and the leader collected after, so the id is still its own
    fn settle(&mut self, end: Option<std::time::Instant>, killing: bool) -> (Option<Collected>, bool) {
        let due = killing || past(end);
        let mut found = None;
        if !self.collected {
            match self.exited(libc::WNOHANG) {
                Err(e) if reaped_already(&e) => {
                    self.collected = true;
                    return (Some((Err(e), std::time::Instant::now())), true);
                }
                Ok(false) | Err(_) if !due => return (None, false),
                _ => {}
            }
            if due {
                self.send(libc::SIGKILL);
            }
            found = Some((reap_counted(self.leader), std::time::Instant::now()));
            self.collected = true;
            if due {
                return (found, true);
            }
        }
        if self.alone || !self.send(0) {
            return (found, true);
        }
        if due {
            self.send(libc::SIGKILL);
        }
        (found, due)
    }
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: a session of its own has no
// terminal, so a read of `/dev/tty` fails where it stops a background group for good. Its leader
// leads its group too, so the stop reaches it as it reaches every tree
#[cfg(unix)]
fn in_own_session(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
    // the hook only calls `setsid` between fork and exec
    unsafe {
        cmd.pre_exec(|| if libc::setsid() == -1 { Err(std::io::Error::last_os_error()) } else { Ok(()) });
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: what a foreign arm's spawn is
// stopped with: the seconds between the first signal and `SIGKILL`, unread on Windows
#[derive(Clone, Copy)]
pub struct Stop {
    #[cfg_attr(windows, allow(dead_code))]
    pub grace: u64,
}

enum Ended {
    Exited(std::process::ExitStatus),
    TimedOut,
    Lost(std::io::Error),
}

const POLL: std::time::Duration = std::time::Duration::from_millis(25);

impl Tree {
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: the hold comes before the
    // spawn and the entry after it, so an interrupt at any point meets one or the other. The spawn holds
    // the live groups' lock, so none starts once a stop has taken it
    #[cfg(unix)]
    fn entered(mut cmd: Command, alone: bool) -> std::io::Result<Tree> {
        let held = interrupt::hold();
        let mut live = interrupt::live();
        let group = Group { leader: cmd.spawn()?.id() as libc::pid_t, alone, collected: false };
        live.push(group);
        Ok(Tree { group, wrote: None, _held: held })
    }

    #[cfg(unix)]
    fn spawn_session(mut cmd: Command) -> std::io::Result<Tree> {
        in_own_session(&mut cmd);
        Tree::entered(cmd, false)
    }

    #[cfg(windows)]
    fn spawn_session(cmd: Command) -> std::io::Result<Tree> {
        Tree::spawn_caught(cmd, false)
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a program that keeps the caller's terminal stays
    // in its group, since a session of its own would lose the terminal
    #[cfg(unix)]
    fn spawn_beside(cmd: Command) -> std::io::Result<Tree> {
        Tree::entered(cmd, true)
    }

    #[cfg(windows)]
    fn spawn_beside(cmd: Command) -> std::io::Result<Tree> {
        Tree::spawn_caught(cmd, false)
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: the interrupt is caught from
    // before the spawn, so none lands between the group's start and its handler; a caught disposition
    // reverts to the default at the child's exec, so the child inherits what it would have
    fn spawn_stopped(cmd: Command) -> std::io::Result<Tree> {
        Tree::spawn_caught(cmd, true)
    }

    // spec: gate-sdk/SPEC.md §run-gates — `sweep` off is the stall bound's tree: caught as a stopped
    // one is, but what its program leaves running at its exit outlives it, as it does unbounded, so a
    // Windows job of its own does not end its processes at its close
    #[cfg(unix)]
    fn spawn_caught(mut cmd: Command, _: bool) -> std::io::Result<Tree> {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
        Tree::entered(cmd, false)
    }

    #[cfg(windows)]
    fn spawn_caught(cmd: Command, sweep: bool) -> std::io::Result<Tree> {
        jobs::install();
        let tree = if sweep { Tree::joined(cmd, jobs::closing)? } else { Tree::spawn(cmd)? };
        jobs::enter(tree.job);
        Ok(tree)
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: the program's end and the
    // instant its clock stops: its exit, the wait error, or on expiry its leader's reap
    fn wait_stopped(&mut self, deadline: Option<std::time::Instant>, stop: Stop) -> (Ended, std::time::Instant) {
        self.wait_until(&mut || past(deadline), stop, stop, true)
    }

    // spec: gate-sdk/SPEC.md §run-gates — the wait ends where `due` first answers true, which the
    // stall bound reads off its capture; `sweep` stops the tree at its program's exit as well
    // spec: gate-sdk/SPEC.md §The program roster — `caught` is the stop an interrupt spends, `stop` every
    // other's, so a tree killed outright at its bound still has a moment to clean up after an interrupt
    #[cfg(unix)]
    fn wait_until(&mut self, due: &mut dyn FnMut() -> bool, stop: Stop, caught: Stop, sweep: bool) -> (Ended, std::time::Instant) {
        loop {
            interrupt::stop_if_caught(caught.grace);
            match self.observe() {
                Ok(true) => {
                    let at = std::time::Instant::now();
                    let status = if sweep { self.stop(libc::SIGTERM, stop.grace).0 } else { self.reap() };
                    interrupt::stop_if_caught(caught.grace);
                    return (status.map_or_else(Ended::Lost, Ended::Exited), at);
                }
                Ok(false) => {}
                Err(e) => {
                    let at = std::time::Instant::now();
                    if !reaped_already(&e) {
                        let _ = self.stop(libc::SIGTERM, stop.grace);
                        interrupt::stop_if_caught(caught.grace);
                    }
                    return (Ended::Lost(e), at);
                }
            }
            if due() {
                let (_, at) = self.stop(libc::SIGTERM, stop.grace);
                interrupt::stop_if_caught(caught.grace);
                return (Ended::TimedOut, at);
            }
            std::thread::sleep(POLL);
        }
    }

    #[cfg(windows)]
    fn wait_until(&mut self, due: &mut dyn FnMut() -> bool, _: Stop, _: Stop, sweep: bool) -> (Ended, std::time::Instant) {
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => {
                    let at = std::time::Instant::now();
                    if sweep {
                        self.terminate();
                    }
                    return (Ended::Exited(status), at);
                }
                Ok(None) => {}
                Err(e) => {
                    let at = std::time::Instant::now();
                    self.kill();
                    return (Ended::Lost(e), at);
                }
            }
            if due() {
                self.kill();
                return (Ended::TimedOut, std::time::Instant::now());
            }
            std::thread::sleep(POLL);
        }
    }

    #[cfg(unix)]
    fn observe(&self) -> std::io::Result<bool> {
        self.group.exited(libc::WNOHANG)
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — the program's end where it has come, read without
    // waiting for it, leaving what it left running alone
    #[cfg(unix)]
    fn ended(&mut self) -> Option<std::io::Result<std::process::ExitStatus>> {
        match self.observe() {
            Ok(true) => Some(self.reap()),
            Ok(false) => None,
            Err(e) => Some(Err(e)),
        }
    }

    #[cfg(windows)]
    fn ended(&mut self) -> Option<std::io::Result<std::process::ExitStatus>> {
        self.child.try_wait().transpose()
    }

    // spec: gate-sdk/SPEC.md §run-gates — the leader's end, waited for with no poll, leaving what it left
    // running alone; the wait takes no lock, so a stop meets this tree in the live groups
    #[cfg(unix)]
    fn wait(&mut self) -> std::io::Result<std::process::ExitStatus> {
        self.group.exited(0).and_then(|_| self.reap())
    }

    #[cfg(windows)]
    fn wait(&mut self) -> std::io::Result<std::process::ExitStatus> {
        self.child.wait()
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: an exited leader is collected
    // and its group forgotten in one step, so no stop signals an id the kernel may have given away
    #[cfg(unix)]
    fn reap(&mut self) -> std::io::Result<std::process::ExitStatus> {
        let mut live = interrupt::live();
        let counted = reap_counted(self.group.leader);
        live.retain(|g| g.leader != self.group.leader);
        self.group.collected = true;
        let (status, wrote) = counted?;
        self.wrote = wrote;
        Ok(status)
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: one look, under the live
    // groups' lock and kept there, so a stop of every group takes this one up where the look left it
    #[cfg(unix)]
    fn look(&mut self, end: Option<std::time::Instant>, killing: bool) -> (Option<Collected>, bool) {
        let mut live = interrupt::live();
        let seen = self.group.settle(end, killing);
        live.retain(|g| g.leader != self.group.leader);
        if !seen.1 {
            live.push(self.group);
        }
        seen
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: `first` to the group, its
    // leader reaped once it has exited, then the group probed until it is empty or the grace ends.
    // `SIGKILL` follows only an unreaped leader or a probe that found the group live
    #[cfg(unix)]
    fn stop(&mut self, first: libc::c_int, grace: u64) -> (std::io::Result<std::process::ExitStatus>, std::time::Instant) {
        let killing = grace == 0;
        self.signal(if killing { libc::SIGKILL } else { first });
        self.emptied(deadline_after(std::time::Instant::now(), grace), killing)
    }

    #[cfg(unix)]
    fn signal(&self, sig: libc::c_int) {
        let _live = interrupt::live();
        self.group.send(sig);
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: the wait for a signalled group
    // to empty, apart from the signal so that several groups share one grace
    #[cfg(unix)]
    fn emptied(&mut self, end: Option<std::time::Instant>, killing: bool) -> (std::io::Result<std::process::ExitStatus>, std::time::Instant) {
        let mut collected = None;
        loop {
            let (found, over) = self.look(end, killing);
            collected = collected.or(found);
            if over {
                break;
            }
            std::thread::sleep(POLL);
        }
        let gone = || (Err(std::io::Error::from_raw_os_error(libc::ECHILD)), std::time::Instant::now());
        let (counted, at) = collected.unwrap_or_else(gone);
        (counted.map(|(status, wrote)| { self.wrote = wrote; status }), at)
    }

    #[cfg(windows)]
    fn spawn(cmd: Command) -> std::io::Result<Tree> {
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound
        // because the call takes null attributes and returns a handle the tree closes itself
        Tree::joined(cmd, || unsafe { kernel32::CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) })
    }

    // spec: installer/SPEC.md §The update notice — a job that cannot be made or joined leaves the
    // child-only kill and never refuses the spawn; `make_job` is the seam its test forces a null through
    #[cfg(windows)]
    fn joined(mut cmd: Command, make_job: impl FnOnce() -> kernel32::Handle) -> std::io::Result<Tree> {
        use std::os::windows::io::AsRawHandle;
        let child = cmd.spawn()?;
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound
        // because the calls take the child's own live handle and a job handle the tree closes itself
        let job = unsafe {
            let job = make_job();
            if !job.is_null() && kernel32::AssignProcessToJobObject(job, child.as_raw_handle() as kernel32::Handle) == 0 {
                kernel32::CloseHandle(job);
                std::ptr::null_mut()
            } else {
                job
            }
        };
        Ok(Tree { child, job })
    }

    #[cfg(windows)]
    fn kill(&mut self) {
        self.terminate();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    #[cfg(windows)]
    fn terminate(&mut self) {
        if !self.job.is_null() {
            unsafe {
                kernel32::TerminateJobObject(self.job, 1);
            }
        }
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a child's reap and, on Linux, the bytes it and every descendant
// it waited for wrote, which only the reaping call can still read
#[cfg(unix)]
fn reap_counted(pid: libc::pid_t) -> std::io::Result<Counted> {
    use std::os::unix::process::ExitStatusExt;
    let mut status: libc::c_int = 0;
    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
    // the call writes only the stack-local status and the zeroed stack-local `rusage` it is given
    let mut used: libc::rusage = unsafe { std::mem::zeroed() };
    while unsafe { libc::wait4(pid, &mut status, 0, &mut used) } != pid {
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
    let wrote = u64::try_from(used.ru_oublock).unwrap_or(0).saturating_mul(BLOCK);
    Ok((std::process::ExitStatus::from_raw(status), cfg!(target_os = "linux").then_some(wrote)))
}

// spec: gate-sdk/SPEC.md §run-gates — the size Linux counts a resource-usage block in, whatever the
// filesystem's own
#[cfg(unix)]
const BLOCK: u64 = 512;

// spec: delegation-kit/SPEC.md §The foreign-vendor run — a foreign arm's first act: `SIGCHLD`'s default
// disposition, so no caller's ignored one lets the kernel reap a leader the stop still means to signal
pub fn restore_child_status() {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGCHLD, libc::SIG_DFL);
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: `SIGINT`, `SIGTERM`, `SIGHUP`
// and `SIGQUIT` caught while any stopped group runs, the handler only recording the number; a hold
// saves each prior disposition it first replaces, never an ignored one, and the last release restores it
#[cfg(unix)]
mod interrupt {
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

    const SIGNALS: [libc::c_int; 4] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT];

    static CAUGHT: AtomicI32 = AtomicI32::new(0);

    struct Saved(usize, Vec<(libc::c_int, libc::sigaction)>);

    static SAVED: std::sync::Mutex<Saved> = std::sync::Mutex::new(Saved(0, Vec::new()));

    static GROUPS: std::sync::Mutex<Vec<super::Group>> = std::sync::Mutex::new(Vec::new());

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — whether the terminal sent the signal, to its whole
    // foreground group, so a program left in the caller's group already has it. Linux says so in a
    // positive `si_code`; elsewhere no code does
    static FROM_TERMINAL: AtomicBool = AtomicBool::new(false);

    extern "C" fn record(sig: libc::c_int, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
        // the kernel hands an `SA_SIGINFO` handler a live record, read here and not kept
        let code = unsafe { info.as_ref() }.map_or(0, |i| i.si_code);
        FROM_TERMINAL.store(cfg!(target_os = "linux") && code > 0, Ordering::SeqCst);
        CAUGHT.store(sig, Ordering::SeqCst);
    }

    pub struct Held;

    pub fn hold() -> Held {
        let mut saved = SAVED.lock().unwrap_or_else(|e| e.into_inner());
        for sig in SIGNALS {
            if saved.1.iter().any(|(held, _)| *held == sig) {
                continue;
            }
            // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound
            // because each call reads or writes only a zeroed stack-local `sigaction`, and the
            // handler installed touches nothing but an atomic
            let mut prior: libc::sigaction = unsafe { std::mem::zeroed() };
            if unsafe { libc::sigaction(sig, std::ptr::null(), &mut prior) } != 0 || prior.sa_sigaction == libc::SIG_IGN {
                continue;
            }
            let mut act: libc::sigaction = unsafe { std::mem::zeroed() };
            act.sa_sigaction = record as extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void) as libc::sighandler_t;
            act.sa_flags = libc::SA_RESTART | libc::SA_SIGINFO;
            if unsafe { libc::sigaction(sig, &act, std::ptr::null_mut()) } == 0 {
                saved.1.push((sig, prior));
            }
        }
        saved.0 += 1;
        Held
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: a signal caught after the
    // last group's last check ends the arm at the release, never swallowed and never left to stop
    // the next group
    impl Drop for Held {
        fn drop(&mut self) {
            let mut saved = SAVED.lock().unwrap_or_else(|e| e.into_inner());
            saved.0 -= 1;
            if saved.0 == 0 {
                for (sig, prior) in saved.1.drain(..) {
                    unsafe {
                        libc::sigaction(sig, &prior, std::ptr::null_mut());
                    }
                }
                drop(saved);
                if let Some(sig) = caught() {
                    die(sig);
                }
            }
        }
    }

    pub fn live() -> std::sync::MutexGuard<'static, Vec<super::Group>> {
        GROUPS.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn caught() -> Option<libc::c_int> {
        match CAUGHT.load(Ordering::SeqCst) {
            0 => None,
            sig => Some(sig),
        }
    }

    pub fn stop_if_caught(grace: u64) {
        if let Some(sig) = caught() {
            stop_all(sig, grace);
        }
    }

    // spec: gate-sdk/SPEC.md §run-gates — every live group is signalled before the first is waited for, so
    // all of them spend one grace, and the process ends by the signal after the last. The lock is kept to
    // that end, so no thread starts a program or collects one meanwhile
    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — a program in the caller's own group is not sent a
    // signal the terminal sent it already
    fn stop_all(sig: libc::c_int, grace: u64) -> ! {
        let mut live = live();
        for group in live.iter() {
            if !(group.alone && FROM_TERMINAL.load(Ordering::SeqCst)) {
                group.send(sig);
            }
        }
        let end = super::deadline_after(std::time::Instant::now(), grace);
        for group in live.iter_mut() {
            while !group.settle(end, false).1 {
                std::thread::sleep(super::POLL);
            }
        }
        die(sig)
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: the process ends by the
    // signal it caught, as its caller's shell reads any interrupted command
    fn die(sig: libc::c_int) -> ! {
        unsafe {
            libc::signal(sig, libc::SIG_DFL);
            libc::raise(sig);
        }
        std::process::exit(128 + sig)
    }
}

#[cfg(unix)]
impl Drop for Tree {
    fn drop(&mut self) {
        if !self.group.collected {
            interrupt::live().retain(|g| g.leader != self.group.leader);
        }
    }
}

// spec: gate-sdk/SPEC.md §run-gates — the stop of a run's gates: the interrupt is caught from before the
// first gate to after the last, and a watcher stops every live one while the threads that started them
// wait. Its drop ends the process where a signal came after the last gate
pub struct Gates {
    grace: u64,
    #[cfg(unix)]
    done: std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
    #[cfg(unix)]
    watcher: Option<std::thread::JoinHandle<()>>,
    #[cfg(unix)]
    _held: interrupt::Held,
}

#[cfg(unix)]
impl Gates {
    pub fn watch(grace: u64) -> Result<Gates, String> {
        restore_child_status();
        let held = interrupt::hold();
        let done = std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
        let seen = done.clone();
        let watcher = std::thread::Builder::new()
            .name("stop-watch".to_string())
            .spawn(move || {
                let mut over = seen.0.lock().unwrap_or_else(|e| e.into_inner());
                while !*over {
                    interrupt::stop_if_caught(grace);
                    over = seen.1.wait_timeout(over, POLL).unwrap_or_else(|e| e.into_inner()).0;
                }
            })
            .map_err(|e| format!("cannot start the stop's watcher: {}", e))?;
        Ok(Gates { grace, done, watcher: Some(watcher), _held: held })
    }
}

#[cfg(windows)]
impl Gates {
    pub fn watch(grace: u64) -> Result<Gates, String> {
        jobs::install();
        Ok(Gates { grace })
    }
}

impl Gates {
    fn start(&self, cmd: Command) -> std::io::Result<Tree> {
        interrupt::stop_if_caught(self.grace);
        Tree::spawn_session(cmd)
    }

    // spec: gate-sdk/SPEC.md §run-gates — the last gate has ended, so the catch goes, and a signal caught
    // since ends the process here, before anything is reported or folded
    pub fn over(self) {}
}

#[cfg(unix)]
impl Drop for Gates {
    fn drop(&mut self) {
        *self.done.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.done.1.notify_all();
        if let Some(watcher) = self.watcher.take() {
            let _ = watcher.join();
        }
    }
}

#[cfg(windows)]
impl Drop for Tree {
    fn drop(&mut self) {
        if !self.job.is_null() {
            jobs::leave(self.job);
            unsafe {
                kernel32::CloseHandle(self.job);
            }
        }
    }
}

// spec: gate-sdk/SPEC.md §The program roster — the console handler ends every job itself
#[cfg(windows)]
mod interrupt {
    pub fn stop_if_caught(_: u64) {}
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: a stopped tree's job kills
// what it holds when its last handle closes, so the executor's end ends it however the executor
// ends, and a console control event terminates every live one before the default handling runs
#[cfg(windows)]
mod jobs {
    use super::kernel32;

    static LIVE: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
    static INSTALLED: std::sync::Once = std::sync::Once::new();

    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
    // the calls take null attributes and a zeroed stack-local limit record of the documented layout;
    // a job refusing the limit is still a job the stop terminates
    pub fn closing() -> kernel32::Handle {
        unsafe {
            let job = kernel32::CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
            if !job.is_null() {
                let mut info: kernel32::ExtendedLimit = std::mem::zeroed();
                info.basic.limit_flags = kernel32::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                kernel32::SetInformationJobObject(
                    job,
                    kernel32::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                    &mut info as *mut kernel32::ExtendedLimit as *mut core::ffi::c_void,
                    std::mem::size_of::<kernel32::ExtendedLimit>() as u32,
                );
            }
            job
        }
    }

    pub fn install() {
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound
        // because the handler touches nothing but the registry's lock and the handles it holds
        INSTALLED.call_once(|| unsafe {
            kernel32::SetConsoleCtrlHandler(Some(on_console), 1);
        });
    }

    pub fn enter(job: kernel32::Handle) {
        if !job.is_null() {
            LIVE.lock().unwrap_or_else(|e| e.into_inner()).push(job as usize);
        }
    }

    pub fn leave(job: kernel32::Handle) {
        LIVE.lock().unwrap_or_else(|e| e.into_inner()).retain(|j| *j != job as usize);
    }

    #[cfg(test)]
    pub fn live() -> Vec<usize> {
        LIVE.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: unclaimed, so the
    // default handling still ends the executor, printing no line
    pub extern "system" fn on_console(_: u32) -> i32 {
        for job in LIVE.lock().unwrap_or_else(|e| e.into_inner()).iter() {
            unsafe {
                kernel32::TerminateJobObject(*job as kernel32::Handle, 1);
            }
        }
        0
    }
}

#[cfg(windows)]
pub(crate) mod kernel32 {
    pub type Handle = *mut core::ffi::c_void;
    pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    pub const STILL_ACTIVE: u32 = 259;
    pub const ERROR_ACCESS_DENIED: i32 = 5;
    pub const TIME_ZONE_ID_STANDARD: u32 = 1;
    pub const TIME_ZONE_ID_DAYLIGHT: u32 = 2;
    pub const TIME_ZONE_ID_INVALID: u32 = u32::MAX;
    pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
    pub const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;

    #[repr(C)]
    pub struct BasicLimit {
        pub per_process_user_time_limit: i64,
        pub per_job_user_time_limit: i64,
        pub limit_flags: u32,
        pub minimum_working_set_size: usize,
        pub maximum_working_set_size: usize,
        pub active_process_limit: u32,
        pub affinity: usize,
        pub priority_class: u32,
        pub scheduling_class: u32,
    }

    #[repr(C)]
    pub struct ExtendedLimit {
        pub basic: BasicLimit,
        pub io_info: [u64; 6],
        pub process_memory_limit: usize,
        pub job_memory_limit: usize,
        pub peak_process_memory_used: usize,
        pub peak_job_memory_used: usize,
    }

    #[repr(C)]
    pub struct TimeZoneInformation {
        pub bias: i32,
        pub standard_name: [u16; 32],
        pub standard_date: [u16; 8],
        pub standard_bias: i32,
        pub daylight_name: [u16; 32],
        pub daylight_date: [u16; 8],
        pub daylight_bias: i32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        pub fn GetExitCodeProcess(process: Handle, code: *mut u32) -> i32;
        pub fn CloseHandle(handle: Handle) -> i32;
        pub fn CreateJobObjectW(attributes: *mut core::ffi::c_void, name: *const u16) -> Handle;
        pub fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        pub fn TerminateJobObject(job: Handle, code: u32) -> i32;
        pub fn SetInformationJobObject(job: Handle, class: i32, info: *mut core::ffi::c_void, length: u32) -> i32;
        #[cfg(test)]
        pub fn QueryInformationJobObject(job: Handle, class: i32, info: *mut core::ffi::c_void, length: u32, returned: *mut u32) -> i32;
        pub fn SetConsoleCtrlHandler(handler: Option<extern "system" fn(u32) -> i32>, add: i32) -> i32;
        pub fn GetTimeZoneInformation(info: *mut TimeZoneInformation) -> u32;
    }
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — `run_bounded_in` for a caller that needs
// the child's *output* and not only its code. Capture goes to a file, not a pipe: a poll loop and a
// filled pipe buffer deadlock each other. `Ok(None)` is the bound expiring.
// spec: drift-kit/SPEC.md §The agent-selection probe — `cwd`, where given, is the child's own
pub fn run_bounded_capture(
    program: &Program,
    args: &[&str],
    secs: u64,
    env: &[(&str, &str)],
    cwd: Option<&std::path::Path>,
) -> Result<Option<(i32, Vec<u8>)>, String> {
    let (code, out, _) = capture_bounded(program, args, secs, env, cwd, None, false, None)?;
    Ok(code.map(|code| (code, out)))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the spend extractor's spawn, stopped as a group
pub fn run_bounded_capture_stopped<A: AsRef<std::ffi::OsStr>>(
    program: &Program,
    args: &[A],
    secs: u64,
    cwd: Option<&std::path::Path>,
    stop: Stop,
) -> Result<Option<(i32, Vec<u8>)>, String> {
    let (code, out, _) = capture_bounded(program, args, secs, &[], cwd, Some(stop), false, None)?;
    Ok(code.map(|code| (code, out)))
}

// spec: gate-sdk/SPEC.md §The program roster — one bounded consumer spawn: `frame` words each of its
// three failures, raised as a tool fault, and exit 0 returns the child's stdout
pub(crate) fn consumer_spawn(
    ground: &'static str,
    timeout_knob: &str,
    command: &str,
    args: &[&str],
    secs: u64,
    cwd: &std::path::Path,
    frame: impl Fn(String) -> String,
) -> Result<Vec<u8>, crate::exit::Fault> {
    framed_spawn(&Program::consumer(ground, command), timeout_knob, args, secs, cwd, frame)
}

// spec: gate-sdk/SPEC.md §The program roster — `consumer_spawn` over a program its caller has named
pub(crate) fn framed_spawn(
    program: &Program,
    timeout_knob: &str,
    args: &[&str],
    secs: u64,
    cwd: &std::path::Path,
    frame: impl Fn(String) -> String,
) -> Result<Vec<u8>, crate::exit::Fault> {
    let fault = |what: String| crate::exit::Fault::tool(frame(what));
    let done = run_bounded_capture(program, args, secs, &[], Some(cwd)).map_err(|e| fault(format!("could not run: {}", e)))?;
    match done {
        None => Err(fault(format!("outlived its {}-second bound ({}) and was killed", secs, timeout_knob))),
        Some((0, out)) => Ok(out),
        Some((code, out)) => Err(fault(format!("exited {}, printing '{}'", code, String::from_utf8_lossy(&out).trim_end()))),
    }
}

pub type Captured = (Option<i32>, Vec<u8>, Vec<u8>);

// spec: gate-sdk/SPEC.md §The non-gate arm — a bounded capture's outcome as the stdout of a zero
// exit: the bound's expiry names its knob, and a non-zero exit relays the child's stderr, `gloss`
// following the code where the caller says what the failure costs it
pub fn captured_stdout(done: Captured, named: &str, knob: &str, secs: u64, gloss: &str) -> Result<Vec<u8>, String> {
    match done {
        (None, _, _) => Err(format!("{} outlived its {}-second bound ({}) and was killed with its tree", named, secs, knob)),
        (Some(0), out, _) => Ok(out),
        (Some(code), _, err) => Err(format!("{} exited {}{}: {}", named, code, gloss, String::from_utf8_lossy(&err).trim_end())),
    }
}

// spec: gate-sdk/SPEC.md §The non-gate arm — `run_bounded_capture` for a caller that relays the
// child's stderr on a non-zero exit or at the bound, killed with its tree at the bound; the code is
// `None` where the bound expired, and each stream holds what was written before the end
pub fn run_bounded_capture_err(
    program: &Program,
    args: &[&str],
    secs: u64,
) -> Result<Captured, String> {
    capture_bounded(program, args, secs, &[], None, None, true, None)
}

// spec: drift-kit/SPEC.md §The price-refresh arm — `run_bounded_capture` with `input` on the
// child's stdin, staged in a file as the capture is, so no writer blocks against a full pipe
pub fn run_bounded_capture_input(
    program: &Program,
    args: &[&str],
    secs: u64,
    input: &[u8],
) -> Result<Option<(i32, Vec<u8>)>, String> {
    let (code, out, _) = capture_bounded(program, args, secs, &[], None, None, false, Some(input))?;
    Ok(code.map(|code| (code, out)))
}

// spec: gate-sdk/SPEC.md §The program roster — the seconds an interrupted arm's command has between the
// arm's signal and the kill, unread on Windows
const CAUGHT_GRACE: u64 = 2;

#[allow(clippy::too_many_arguments)]
fn capture_bounded<A: AsRef<std::ffi::OsStr>>(
    program: &Program,
    args: &[A],
    secs: u64,
    env: &[(&str, &str)],
    cwd: Option<&std::path::Path>,
    stop: Option<Stop>,
    keep_err: bool,
    input: Option<&[u8]>,
) -> Result<Captured, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let spawn_err = |e: std::io::Error| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    };
    let base = temp_base()?;
    let name = |tag: &str| {
        base.join(format!(
            "checkwright-bounded{}.{}.{}",
            tag,
            std::process::id(),
            MERGE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ))
    };
    let capture = name("");
    let err_capture = keep_err.then(|| name(".err"));
    let in_file = input.map(|_| name(".in"));
    let clean = || {
        let _ = std::fs::remove_file(&capture);
        for p in err_capture.iter().chain(in_file.iter()) {
            let _ = std::fs::remove_file(p);
        }
    };
    let stdin = match (&in_file, input) {
        (Some(p), Some(bytes)) => std::process::Stdio::from(
            std::fs::write(p, bytes).and_then(|()| std::fs::File::open(p)).map_err(|e| {
                clean();
                spawn_err(e)
            })?,
        ),
        _ => std::process::Stdio::null(),
    };
    let out = std::fs::File::create(&capture).map_err(spawn_err)?;
    let err = match &err_capture {
        Some(p) => std::process::Stdio::from(std::fs::File::create(p).map_err(|e| {
            clean();
            spawn_err(e)
        })?),
        None => std::process::Stdio::null(),
    };
    let mut cmd = command(program, spawn_target(program.invocation()).map_err(|e| {
        clean();
        e
    })?.as_ref(), args, cwd);
    cmd.envs(env.iter().copied())
        .stdin(stdin)
        .stdout(std::process::Stdio::from(out))
        .stderr(err);
    let sweep = stop.is_some();
    let mut tree = Tree::spawn_caught(cmd, sweep).map_err(|e| {
        clean();
        spawn_err(e)
    })?;
    let deadline = deadline_after(std::time::Instant::now(), secs);
    let caught = stop.unwrap_or(Stop { grace: CAUGHT_GRACE });
    let outcome = match tree.wait_until(&mut || past(deadline), stop.unwrap_or(Stop { grace: 0 }), caught, sweep).0 {
        Ended::Exited(status) => Some(exit_code(&status)),
        Ended::TimedOut => None,
        Ended::Lost(e) => {
            clean();
            return Err(format!("cannot wait for {}: {}", program, e));
        }
    };
    let bytes = std::fs::read(&capture).map_err(|e| {
        clean();
        spawn_err(e)
    })?;
    let err_bytes = match &err_capture {
        Some(p) => std::fs::read(p).unwrap_or_default(),
        None => Vec::new(),
    };
    clean();
    Ok((outcome, bytes, err_bytes))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — a wait error leaves no child of ours behind:
// it is killed and reaped, unless the error is the kernel having reaped it already, whose pid may
// then name another process
#[cfg(unix)]
fn reaped_already(e: &std::io::Error) -> bool {
    e.raw_os_error() == Some(libc::ECHILD)
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — `run_bounded_in` with a working directory, a
// file as stdin and a file for each output stream: the run's files are its return value, so they are
// written where the caller names them rather than captured
pub struct Redirect<'a> {
    pub cwd: &'a std::path::Path,
    pub stdin: &'a std::path::Path,
    pub stdout: &'a std::path::Path,
    pub stderr: &'a std::path::Path,
    pub unset: &'a [&'a str],
    pub set: &'a [(String, std::ffi::OsString)],
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — how a spawned child ended, and how long it
// ran from its spawn to its exit, the wait error, or the reap after the stop's signal: `Err` is only a
// child that never started
pub enum Waited {
    Exited(i32),
    TimedOut,
    Lost(String),
}

pub struct Ran {
    pub waited: Waited,
    pub elapsed: std::time::Duration,
}

pub fn run_bounded_redirected<A: AsRef<std::ffi::OsStr>>(
    program: &Program,
    args: &[A],
    io: &Redirect,
    secs: u64,
    stop: Stop,
) -> Result<Ran, String> {
    let stdin = std::fs::File::open(io.stdin).map_err(|e| format!("cannot run {}: {}", program.label(), e))?;
    redirected(program, args, std::process::Stdio::from(stdin), io.stdout, io.stderr, secs, stop, &mut |cmd| {
        cmd.current_dir(io.cwd);
        shape_env(cmd, io.unset, io.set);
    })
}

// spec: evidence-kit/SPEC.md §Test controls — Surviving mutants: the mutation command's spawn, each
// output stream written to its named file, stdin null and the caller's directory and environment
// kept, stopped as a group at the bound
pub fn run_bounded_to_files<A: AsRef<std::ffi::OsStr>>(
    program: &Program,
    args: &[A],
    stdout: &std::path::Path,
    stderr: &std::path::Path,
    secs: u64,
    stop: Stop,
) -> Result<Waited, String> {
    Ok(redirected(program, args, std::process::Stdio::null(), stdout, stderr, secs, stop, &mut |_| {})?.waited)
}

#[allow(clippy::too_many_arguments)]
fn redirected<A: AsRef<std::ffi::OsStr>>(
    program: &Program,
    args: &[A],
    stdin: std::process::Stdio,
    stdout: &std::path::Path,
    stderr: &std::path::Path,
    secs: u64,
    stop: Stop,
    shape: &mut dyn FnMut(&mut Command),
) -> Result<Ran, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let spawn_err = |e: std::io::Error| {
        format!("cannot run {}: {}", program.label(), e)
    };
    let stdout = std::fs::File::create(stdout).map_err(spawn_err)?;
    let stderr = std::fs::File::create(stderr).map_err(spawn_err)?;
    let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, None);
    cmd.stdin(stdin)
        .stdout(std::process::Stdio::from(stdout))
        .stderr(std::process::Stdio::from(stderr));
    shape(&mut cmd);
    let started = std::time::Instant::now();
    let mut tree = Tree::spawn_stopped(cmd).map_err(spawn_err)?;
    let (ended, at) = tree.wait_stopped(deadline_after(started, secs), stop);
    let waited = match ended {
        Ended::Exited(status) => Waited::Exited(exit_code(&status)),
        Ended::TimedOut => Waited::TimedOut,
        Ended::Lost(e) => Waited::Lost(format!("cannot wait for {}: {}", program, e)),
    };
    Ok(Ran { waited, elapsed: at.duration_since(started) })
}

// spec: drift-kit/SPEC.md §The KPI plugin contract — `run` with additions to the *child's*
// environment, the one shape `run` cannot carry. Writing the child's rather than the process's is
// what leaves knobenv's guard the only writer of the process-global one.
pub fn run_with_env(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
) -> Result<Completed, String> {
    run_with_env_in(program, args, env, None)
}

// spec: context-kit/SPEC.md §Testing — `run_with_env` with the child's own working directory, the
// one shape it cannot carry: an arm invoking a front-end by absolute path must still place the
// child inside the tree, that front-end refusing outside a git repository.
pub fn run_with_env_in(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: Option<&std::path::Path>,
) -> Result<Completed, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, cwd);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().map_err(|e| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    })?;
    Ok(Completed {
        status: out.status,
        stdout: out.stdout,
        stderr: out.stderr,
    })
}

static MERGE_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

static TEMP_BASE: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

// spec: gate-sdk/SPEC.md §run-gates — where this process writes a spawn's capture: the run scratch
// it holds, else a directory private to this user under its own temp dir, the spawn layer's read of
// that; a name there that is not private is refused, never used
pub fn temp_base() -> Result<std::path::PathBuf, String> {
    let held = TEMP_BASE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    match held {
        Some(d) => Ok(d),
        None => private_system_temp().clone(),
    }
}

fn private_system_temp() -> &'static Result<std::path::PathBuf, String> {
    static DIR: std::sync::OnceLock<Result<std::path::PathBuf, String>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| swept_private_dir(&std::env::temp_dir(), std::time::SystemTime::now(), crate::leftovers::PATIENCE))
}

// spec: gate-sdk/SPEC.md §run-gates — the private dir, found private before anything in it is removed
fn swept_private_dir(
    sys: &std::path::Path,
    now: std::time::SystemTime,
    patience: std::time::Duration,
) -> Result<std::path::PathBuf, String> {
    let dir = private_dir(sys, owner())?;
    crate::leftovers::sweep_within(patience, &dir, owner(), now);
    Ok(dir)
}

#[cfg(unix)]
pub(crate) fn owner() -> u32 {
    unsafe { libc::geteuid() }
}

#[cfg(not(unix))]
pub(crate) fn owner() -> u32 {
    0
}

// spec: gate-sdk/SPEC.md §run-gates — one directory made exclusively, mode 700 on a Unix host
pub(crate) fn create_private(dir: &std::path::Path) -> std::io::Result<()> {
    #[cfg(unix)]
    let made = std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(dir);
    #[cfg(not(unix))]
    let made = std::fs::create_dir(dir);
    made
}

// spec: gate-sdk/SPEC.md §run-gates — `checkwright-<uid>` under <sys>, made mode 700, then used only
// as a directory, never a link, owned by <uid> and closed to group and other; native Windows' per-user
// temp dir is private by its ACL, and the name there is not owner-checked
fn private_dir(sys: &std::path::Path, uid: u32) -> Result<std::path::PathBuf, String> {
    let dir = sys.join(format!("checkwright-{}", uid));
    match create_private(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(format!("cannot create {}: {}", dir.display(), e)),
    }
    let refuse = |why: &str| {
        Err(format!(
            "{} {} — it is not a directory private to this user, so nothing is written there; remove it, or point TMPDIR at a directory of your own",
            dir.display(), why
        ))
    };
    let meta = std::fs::symlink_metadata(&dir).map_err(|e| format!("cannot read {}: {}", dir.display(), e))?;
    if !meta.is_dir() {
        return refuse("is not a directory");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.uid() != uid {
            return refuse(&format!("is owned by uid {}", meta.uid()));
        }
        if meta.mode() & 0o077 != 0 {
            return refuse(&format!("is open to group or other (mode {:o})", meta.mode() & 0o777));
        }
    }
    #[cfg(not(unix))]
    let _ = uid;
    Ok(dir)
}

// spec: gate-sdk/SPEC.md §run-gates — `runner::RunScratch` is the one holder: it takes the base when
// made and releases it before removing the directory, so no later capture lands in a removed one
pub(crate) fn hold_temp_base(dir: &std::path::Path) {
    *TEMP_BASE.lock().unwrap_or_else(|e| e.into_inner()) = Some(dir.to_path_buf());
}

pub(crate) fn release_temp_base(dir: &std::path::Path) {
    let mut held = TEMP_BASE.lock().unwrap_or_else(|e| e.into_inner());
    if held.as_deref() == Some(dir) {
        *held = None;
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — `run` with a body written to the child's stdin,
// the one shape `run` cannot carry: a shell caller's `printf … | git hash-object --stdin` has no
// argv spelling, and routing it here keeps the spawn site single
pub fn run_with_stdin(program: &Program, args: &[&str], input: &[u8]) -> Result<Completed, String> {
    run_with_stdin_in(program, args, input, &ChildEnv::default())
}

// spec: gate-sdk/SPEC.md §run-gates — the child's working directory and an environment both added
// to and stripped, the shape `run_with_stdin` cannot carry: the front-end parity arm hands both
// halves one environment, which the knob values this process inherited must not reach
#[derive(Default)]
pub struct ChildEnv<'a> {
    pub set: &'a [(String, String)],
    pub unset: &'a [&'a str],
    pub cwd: Option<&'a std::path::Path>,
}

pub fn run_with_stdin_in(
    program: &Program,
    args: &[&str],
    input: &[u8],
    child_env: &ChildEnv,
) -> Result<Completed, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    use std::io::Write;
    use std::process::Stdio;
    let spawn_err = |e: std::io::Error| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    };
    let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, child_env.cwd);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    shape_env(&mut cmd, child_env.unset, child_env.set);
    let mut child = cmd.spawn().map_err(spawn_err)?;
    let mut pipe = child
        .stdin
        .take()
        .ok_or_else(|| format!("cannot run {}: no stdin pipe — treating as failure (not clean)", program))?;
    // comment-tier-exempt: the body is written while the output drains, so a child that answers as
    // it reads cannot fill its stdout pipe and stall against a writer still blocked on its stdin
    let (written, out) = std::thread::scope(|s| {
        let writer = s.spawn(move || pipe.write_all(input));
        let out = child.wait_with_output();
        (writer.join(), out)
    });
    match written {
        Ok(Ok(())) => {}
        // spec: gate-sdk/SPEC.md §Fail-closed contract — a child that exits before reading all of
        // its stdin ran, so its status is the verdict and the broken pipe is no spawn failure
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::BrokenPipe => {}
        Ok(Err(e)) => return Err(spawn_err(e)),
        Err(_) => {
            return Err(format!(
                "cannot run {}: the stdin writer panicked — treating as failure (not clean)",
                program
            ))
        }
    }
    let out = out.map_err(spawn_err)?;
    Ok(Completed {
        status: out.status,
        stdout: out.stdout,
        stderr: out.stderr,
    })
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a child driven one request at a time rather than
// in one shot: `run_with_stdin` resolves the whole stdout into memory, which a caller that means to
// stop early cannot afford, so here the request and its drained answer alternate
pub struct Piped {
    program: String,
    child: std::process::Child,
    stdin: Option<std::process::ChildStdin>,
    stdout: std::io::BufReader<std::process::ChildStdout>,
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the caller stops when its own walk is done, so the
// child is closed at its stdin and reaped here rather than left for the process table
impl Drop for Piped {
    fn drop(&mut self) {
        self.stdin.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Piped {
    // spec: gate-sdk/SPEC.md §Fail-closed contract — one request line, flushed: a request left in
    // the writer's buffer is a caller that then blocks forever on an answer it never asked for
    pub fn ask(&mut self, request: &str) -> Result<(), String> {
        use std::io::Write;
        let pipe = self
            .stdin
            .as_mut()
            .ok_or_else(|| format!("cannot run {}: stdin already closed", self.program))?;
        pipe.write_all(request.as_bytes())
            .and_then(|_| pipe.write_all(b"\n"))
            .and_then(|_| pipe.flush())
            .map_err(|e| self.broke(e))
    }

    pub fn read_line(&mut self) -> Result<String, String> {
        use std::io::BufRead;
        let mut line = String::new();
        match self.stdout.read_line(&mut line) {
            Ok(0) => Err(format!("cannot run {}: the answer stream ended early", self.program)),
            Ok(_) => Ok(line),
            Err(e) => Err(self.broke(e)),
        }
    }

    pub fn read_exact(&mut self, n: usize) -> Result<Vec<u8>, String> {
        use std::io::Read;
        let mut buf = vec![0u8; n];
        self.stdout.read_exact(&mut buf).map_err(|e| self.broke(e))?;
        Ok(buf)
    }

    fn broke(&self, e: std::io::Error) -> String {
        format!(
            "cannot run {}: {} — the read could not complete; treating as failure (not clean)",
            self.program, e
        )
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — `run`'s spawn contract with both pipes kept open:
// `Err` is a spawn failure and nothing else, exactly as there
pub fn piped(program: &Program, args: &[&str]) -> Result<Piped, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    use std::process::Stdio;
    let spawn_err = |e: std::io::Error| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    };
    let mut child = command(program, spawn_target(program.invocation())?.as_ref(), args, None)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(spawn_err)?;
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| format!("cannot run {}: no stdin pipe — treating as failure (not clean)", program))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| format!("cannot run {}: no stdout pipe — treating as failure (not clean)", program))?;
    Ok(Piped {
        program: program.to_string(),
        child,
        stdin: Some(stdin),
        stdout: std::io::BufReader::new(stdout),
    })
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a child fed a body on stdin whose stdout is
// captured apart from its stderr; `code` is the pipeline element's own `$?`
pub struct Streamed {
    code: i32,
    stdout: Vec<u8>,
}

impl Streamed {
    pub fn code(&self) -> i32 {
        self.code
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — read whatever the child wrote, `Merged`'s
    // rule and not `Completed`'s: a filter's caller grades the *stream* it framed, so withholding
    // it on a non-zero status would hide the truncation the framing check exists to catch
    pub fn stdout(&self) -> &[u8] {
        &self.stdout
    }
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — `run_with_stdin`'s file-backed counterpart: two
// capture files, so a body too large for a pipe cannot deadlock, and an unmerged stderr
pub fn run_streamed(
    program: &Program,
    args: &[&str],
    input: &[u8],
    stderr: Stderr,
) -> Result<Streamed, String> {
    run_streamed_without(program, args, input, stderr, &[])
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — `run_streamed` with the interrupt caught, the program
// stopped by it with whatever else the caller has live
pub fn run_streamed_stopped(
    program: &Program,
    args: &[&str],
    input: &[u8],
    stderr: Stderr,
    stop: Stop,
) -> Result<Streamed, String> {
    streamed(program, args, input, stderr, &[], &mut |cmd| wait_alone(cmd, stop, true))
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — `run_streamed` with names stripped from the child's
// environment, the one shape it cannot carry: a scratch consumer's child meets no designation
pub fn run_streamed_without(
    program: &Program,
    args: &[&str],
    input: &[u8],
    stderr: Stderr,
    unset: &[&str],
) -> Result<Streamed, String> {
    streamed(program, args, input, stderr, unset, &mut |mut cmd| cmd.status())
}

fn streamed(
    program: &Program,
    args: &[&str],
    input: &[u8],
    stderr: Stderr,
    unset: &[&str],
    wait: &mut dyn FnMut(Command) -> std::io::Result<std::process::ExitStatus>,
) -> Result<Streamed, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let io_err = |e: std::io::Error| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    };
    let seq = MERGE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = temp_base()?;
    let inp = dir.join(format!("checkwright-in.{}.{}", std::process::id(), seq));
    let outp = dir.join(format!("checkwright-out.{}.{}", std::process::id(), seq));
    let cleanup = || {
        let _ = std::fs::remove_file(&inp);
        let _ = std::fs::remove_file(&outp);
    };
    std::fs::write(&inp, input).map_err(io_err)?;
    let feed = match std::fs::File::open(&inp) {
        Ok(f) => f,
        Err(e) => {
            cleanup();
            return Err(io_err(e));
        }
    };
    let sink = match std::fs::File::create(&outp) {
        Ok(f) => f,
        Err(e) => {
            cleanup();
            return Err(io_err(e));
        }
    };
    let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, None);
    cmd.stdin(std::process::Stdio::from(feed))
        .stdout(std::process::Stdio::from(sink));
    shape_env::<_, &str, &str>(&mut cmd, unset, &[]);
    if matches!(stderr, Stderr::Discard) {
        cmd.stderr(std::process::Stdio::null());
    }
    let status = match wait(cmd) {
        Ok(s) => s,
        // spec: gate-sdk/SPEC.md §Fail-closed contract — bash's own verdict on a pipeline element
        // it could not start, which the member prints inside its own refusal
        Err(e) => {
            cleanup();
            let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
                126
            } else {
                127
            };
            return Ok(Streamed {
                code,
                stdout: Vec::new(),
            });
        }
    };
    let stdout = match std::fs::read(&outp) {
        Ok(b) => b,
        Err(e) => {
            cleanup();
            return Err(io_err(e));
        }
    };
    cleanup();
    Ok(Streamed {
        code: exit_code(&status),
        stdout,
    })
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — a filter's stderr policy, named rather than
// passed as a bare flag: a probe run discards it the way the shell form's `2>/dev/null` does, and
// a scanning run leaves it alone
pub enum Stderr {
    Inherit,
    Discard,
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — where an *uncaptured* child's two streams go, the
// one shape the capturing spawns above cannot carry: `Inherit` is a consumer hook running in the
// caller's own terminal and `File` is `>"$log" 2>&1`, one description both handles dup onto.
// spec: gate-sdk/SPEC.md §Consumer smoke — `Stderr` is `1>&2`: a caller whose own stdout is
// reserved for its verdict routes a child's narration onto its stderr rather than capturing it.
pub enum Sink {
    Inherit,
    File(std::path::PathBuf),
    Stderr,
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the spine's own spawn: a configured command
// whose output is a captured *artifact* rather than a value this process reads, so it is written
// through as the child produces it. `Err` stays a spawn failure alone, `run`'s rule.
pub fn run_to(program: &Program, args: &[&str], sink: &Sink) -> Result<i32, String> {
    run_to_env(program, args, &[], sink)
}

// spec: gate-sdk/SPEC.md §run-gates — `run_to` with environment pairs added over the invoking
// environment the child otherwise inherits unchanged.
pub fn run_to_env(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    sink: &Sink,
) -> Result<i32, String> {
    run_to_in(program, args, env, None, sink)
}

// spec: gate-sdk/SPEC.md §Consumer smoke — `run_to_env` with the child's own working directory: a
// kit's `smoke/install.sh` runs inside the scratch consumer, and moving the caller's cwd instead
// would be process-global.
pub fn run_to_in(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: Option<&std::path::Path>,
    sink: &Sink,
) -> Result<i32, String> {
    run_to_without(program, args, env, cwd, sink, &[])
}

// spec: gate-sdk/SPEC.md §git-hook — a prior hook started directly, and through `sh` where the host
// answers that the file is no executable format, as git starts one with no shebang line
#[cfg(unix)]
pub fn run_prior_hook(hook: &Program, args: &[&str], env: &[(String, String)]) -> Result<i32, String> {
    #[cfg(test)]
    recorder::note(hook.invocation());
    let sink = Sink::Inherit;
    match sunk(hook, args, env, None, &sink, &[])?.status() {
        Ok(s) => Ok(exit_code(&s)),
        Err(e) if e.raw_os_error() == Some(libc::ENOEXEC) => {
            let sh = Program::consumer(crate::programs::CHAINED_HOOK, "/bin/sh");
            run_to_env(&sh, &[&[hook.invocation()], args].concat(), env, &sink)
        }
        Err(e) => Err(unrun(hook, e)),
    }
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — `run_to_env` for the one program a run has live, with
// the interrupt caught and the program stopped by it. It keeps the caller's standard input, and where
// that is a terminal the caller's group too
pub fn run_to_stopped(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    sink: &Sink,
    stop: Stop,
) -> Result<i32, String> {
    use std::io::IsTerminal;
    #[cfg(test)]
    recorder::note(program.invocation());
    let cmd = sunk(program, args, env, None, sink, &[])?;
    let apart = !std::io::stdin().is_terminal();
    wait_alone(cmd, stop, apart).map(|s| exit_code(&s)).map_err(|e| unrun(program, e))
}

// spec: gate-sdk/SPEC.md §Consumer smoke — `run_to_in` with names stripped from the child's
// environment, the one shape it cannot carry: a scratch consumer's installer meets no designation
pub fn run_to_without(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: Option<&std::path::Path>,
    sink: &Sink,
    unset: &[&str],
) -> Result<i32, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let mut cmd = sunk(program, args, env, cwd, sink, unset)?;
    cmd.status().map(|s| exit_code(&s)).map_err(|e| unrun(program, e))
}

fn sunk(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: Option<&std::path::Path>,
    sink: &Sink,
    unset: &[&str],
) -> Result<Command, String> {
    let spawn_err = |e: std::io::Error| unrun(program, e);
    let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, cwd);
    shape_env(&mut cmd, unset, env);
    match sink {
        Sink::Inherit => {}
        Sink::File(path) => {
            let out = std::fs::File::create(path).map_err(spawn_err)?;
            let err = out.try_clone().map_err(spawn_err)?;
            cmd.stdout(std::process::Stdio::from(out))
                .stderr(std::process::Stdio::from(err));
        }
        Sink::Stderr => {
            cmd.stdout(std::process::Stdio::from(std::io::stderr()));
        }
    }
    Ok(cmd)
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: children that run beside each
// other, waited for on one thread. Each leads a session of its own with the interrupt caught, so one
// interrupt stops them all, and has an empty standard input and no terminal
pub struct Pool {
    grace: u64,
    trees: Vec<(usize, Tree)>,
}

impl Pool {
    pub fn new(grace: u64) -> Pool {
        Pool { grace, trees: Vec::new() }
    }

    pub fn running(&self) -> usize {
        self.trees.len()
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — `tag` is the caller's name for the child, and
    // `log` takes both its streams, as `Sink::File` does
    pub fn start(&mut self, tag: usize, program: &Program, args: &[&str], log: &std::path::Path) -> Result<(), String> {
        #[cfg(test)]
        recorder::note(program.invocation());
        interrupt::stop_if_caught(self.grace);
        let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, None);
        let out = std::fs::File::create(log).map_err(|e| unrun(program, e))?;
        let err = out.try_clone().map_err(|e| unrun(program, e))?;
        cmd.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::from(out))
            .stderr(std::process::Stdio::from(err));
        self.trees.push((tag, Tree::spawn_session(cmd).map_err(|e| unrun(program, e))?));
        Ok(())
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — the next child to end, by its tag, with its exit
    // code; `None` where none runs
    pub fn next(&mut self) -> Option<(usize, Result<i32, String>)> {
        while !self.trees.is_empty() {
            interrupt::stop_if_caught(self.grace);
            for at in 0..self.trees.len() {
                if let Some(ended) = self.trees[at].1.ended() {
                    let (tag, _) = self.trees.remove(at);
                    return Some((tag, ended.map(|s| exit_code(&s)).map_err(|e| format!("cannot wait for a suite: {}", e))));
                }
            }
            std::thread::sleep(POLL);
        }
        None
    }
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a program the run waits on alone, stopped with
// whatever else the run has live. `apart` gives it a session of its own; without that it stays in the
// caller's group, and a signal is passed to it and no further
fn wait_alone(cmd: Command, stop: Stop, apart: bool) -> std::io::Result<std::process::ExitStatus> {
    restore_child_status();
    interrupt::stop_if_caught(stop.grace);
    let mut tree = if apart { Tree::spawn_session(cmd)? } else { Tree::spawn_beside(cmd)? };
    loop {
        interrupt::stop_if_caught(stop.grace);
        if let Some(ended) = tree.ended() {
            return ended;
        }
        std::thread::sleep(POLL);
    }
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — a pool dropped with children still running, on an
// unwind, stops them, so none outlives the run that started it
impl Drop for Pool {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            for (_, tree) in &self.trees {
                tree.signal(libc::SIGTERM);
            }
            let end = deadline_after(std::time::Instant::now(), self.grace);
            for (_, tree) in &mut self.trees {
                let _ = tree.emptied(end, false);
            }
        }
        #[cfg(windows)]
        for (_, tree) in &mut self.trees {
            tree.kill();
        }
    }
}

fn unrun(program: &Program, e: std::io::Error) -> String {
    format!(
        "cannot run {}: {} — the check could not run; treating as failure (not clean)",
        program.label(), e
    )
}

// spec: gate-sdk/SPEC.md §Consumer smoke — `$( cd <dir> && <child> )` with stderr left on the
// terminal and names stripped: `run_streamed`'s stdout capture for a child that needs its own
// working directory and environment and is fed no body, such as a case's resolving shell
pub fn run_stdout_scrubbed(
    program: &Program,
    args: &[&str],
    env: &[(String, String)],
    cwd: &std::path::Path,
    unset: &[&str],
) -> Result<Streamed, String> {
    #[cfg(test)]
    recorder::note(program.invocation());
    let io_err = |e: std::io::Error| {
        format!(
            "cannot run {}: {} — the check could not run; treating as failure (not clean)",
            program.label(), e
        )
    };
    let seq = MERGE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let outp = temp_base()?.join(format!("checkwright-out.{}.{}", std::process::id(), seq));
    let sink = std::fs::File::create(&outp).map_err(io_err)?;
    let mut cmd = command(program, spawn_target(program.invocation())?.as_ref(), args, Some(cwd));
    cmd.stdout(std::process::Stdio::from(sink));
    shape_env(&mut cmd, unset, env);
    let status = cmd.status();
    let stdout = std::fs::read(&outp);
    let _ = std::fs::remove_file(&outp);
    let status = status.map_err(io_err)?;
    Ok(Streamed {
        code: exit_code(&status),
        stdout: stdout.map_err(io_err)?,
    })
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — the spawn recorder unit test A observes
// through, on the shape walk.rs's read recorder already has. Test-scoped deliberately: a
// production recorder would be state with no reader, and it is unreachable from a gate module.
#[cfg(test)]
pub mod recorder {
    use std::cell::RefCell;

    thread_local! {
        static OBSERVED: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    }

    pub fn start() {
        OBSERVED.with(|o| *o.borrow_mut() = Some(Vec::new()));
    }

    pub fn stop() -> Vec<String> {
        OBSERVED.with(|o| o.borrow_mut().take()).unwrap_or_default()
    }

    pub fn note(program: &str) {
        let name = crate::programs::name_of(program);
        OBSERVED.with(|o| {
            if let Some(v) = o.borrow_mut().as_mut() {
                if !v.contains(&name) {
                    v.push(name);
                }
            }
        });
    }
}

// spec: gate-sdk/SPEC.md §run-gates — one battery member's child: its own argv, its declared knob
// environment and nothing else's, a private `TMPDIR`, and stdout+stderr merged into one capture
// file. `code` is the member's verdict, so output is carried whatever the child's outcome.
pub struct Dispatched {
    pub code: i32,
    pub output: Vec<u8>,
    pub stopped: Option<Bound>,
    // spec: gate-sdk/SPEC.md §run-gates — the bytes the member wrote, none off Linux
    pub wrote: Option<u64>,
}

// spec: gate-sdk/SPEC.md §run-gates — the bound that stopped a member
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Stall,
    Cap,
}

// spec: gate-sdk/SPEC.md §run-gates — the stall bound and the cap: how long the capture may go
// without growth, how long the member may run in all, and the stop its tree then takes
#[derive(Clone, Copy)]
pub struct Bounds {
    pub stall: Option<std::time::Duration>,
    pub cap: Option<std::time::Duration>,
    pub stop: Stop,
}

// spec: gate-sdk/SPEC.md §run-gates — a child killed by a signal reports `128 + n`, the spelling
// bash's own `$?` gave the shell dispatcher this replaced, so the `FAIL: <name> (exit N)` tail
// keeps one grammar for `--emit-parse-gates-log` and a signal mints no tail shape of its own
fn exit_code(status: &std::process::ExitStatus) -> i32 {
    if let Some(c) = status.code() {
        return c;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            return 128 + sig;
        }
    }
    crate::exit::TOOL
}

// spec: gate-sdk/SPEC.md §run-gates — a runner's child: its private dir as `TMPDIR` and `TMP`, and
// the run scratch heading its git ceiling, joined to an inherited one by the host's list separator
pub fn scratch_env(tmpdir: &std::path::Path, run_scratch: &std::path::Path) -> Vec<(String, String)> {
    let (ceiling, dirs) = ceiling_ahead(run_scratch);
    vec![
        ("TMPDIR".to_string(), tmpdir.display().to_string()),
        ("TMP".to_string(), tmpdir.display().to_string()),
        (ceiling, dirs.to_string_lossy().into_owned()),
    ]
}

// spec: gate-sdk/SPEC.md §run-gates — a git ceiling headed by `dir`, joined to an inherited one by
// the host's list separator, each kept in its own bytes
pub fn ceiling_ahead(dir: &std::path::Path) -> (String, std::ffi::OsString) {
    let sep = if cfg!(windows) { ";" } else { ":" };
    let mut ceiling = dir.as_os_str().to_os_string();
    if let Some(inherited) = std::env::var_os("GIT_CEILING_DIRECTORIES").filter(|v| !v.is_empty()) {
        ceiling.push(sep);
        ceiling.push(inherited);
    }
    ("GIT_CEILING_DIRECTORIES".to_string(), ceiling)
}

// spec: gate-sdk/SPEC.md §run-gates — the merge is two handles on **one** file description
// (`try_clone` is `dup`), so the two streams share an offset and interleave exactly as the shell
// dispatcher's `2>&1` did; reading them as two pipes would reorder a gate's own report.
// spec: gate-sdk/SPEC.md §run-gates — stdin is `/dev/null`: under a worker pool an inherited
// terminal is a shared resource two concurrent members could both read from.
// spec: gate-sdk/SPEC.md §git-hook — `env` is added to the child's environment, never the process's,
// which is how the hook arm's work-tree pin reaches a member; `unset` is removed first, so the pin
// survives a stripped locator of the same name
#[allow(clippy::too_many_arguments)]
pub fn dispatch(
    program: &Program,
    args: &[String],
    tmpdir: &std::path::Path,
    run_scratch: &std::path::Path,
    capture: &std::path::Path,
    env: &[(String, String)],
    unset: &[std::ffi::OsString],
    gates: &Gates,
    bounds: Option<Bounds>,
) -> Result<Dispatched, String> {
    let io_err = |what: &str, e: std::io::Error| {
        format!(
            "cannot {} for {}: {} — the check could not run; treating as failure (not clean)",
            what, program, e
        )
    };
    let out = std::fs::File::create(capture).map_err(|e| io_err("create the capture file", e))?;
    let err = out.try_clone().map_err(|e| io_err("share the capture file", e))?;
    let probe = out.try_clone().map_err(|e| io_err("share the capture file", e))?;
    let mut cmd = command(program, program.invocation(), args, None);
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(out))
        .stderr(std::process::Stdio::from(err));
    member_env(&mut cmd, tmpdir, run_scratch, env, unset);
    let mut tree = gates.start(cmd).map_err(|e| io_err("spawn", e))?;
    let (code, stopped) = match bounds {
        None => (exit_code(&tree.wait().map_err(|e| io_err("wait", e))?), None),
        Some(bounds) => {
            // spec: gate-sdk/SPEC.md §run-gates — the size is read through the runner's own handle on
            // the capture, so no path is reopened while the member writes it
            let started = std::time::Instant::now();
            let (mut size, mut grew, mut fired) = (0, started, None);
            let mut due = || {
                let now = probe.metadata().map_or(size, |m| m.len());
                if now != size {
                    (size, grew) = (now, std::time::Instant::now());
                }
                fired = first_due(bounds.stall.map(|after| grew + after), bounds.cap.map(|cap| started + cap));
                fired.is_some()
            };
            match tree.wait_until(&mut due, bounds.stop, Stop { grace: gates.grace }, false).0 {
                Ended::Exited(status) => (exit_code(&status), None),
                Ended::TimedOut => (crate::exit::TOOL, fired),
                Ended::Lost(e) => return Err(io_err("wait", e)),
            }
        }
    };
    #[cfg(unix)]
    let wrote = tree.wrote;
    #[cfg(not(unix))]
    let wrote = None;
    let output = std::fs::read(capture).map_err(|e| io_err("read the capture file", e))?;
    Ok(Dispatched { code, output, stopped, wrote })
}

// spec: gate-sdk/SPEC.md §run-gates — under both bounds the first to fall due names the stop
fn first_due(stall: Option<std::time::Instant>, cap: Option<std::time::Instant>) -> Option<Bound> {
    let now = std::time::Instant::now();
    match (stall.filter(|at| *at <= now), cap.filter(|at| *at <= now)) {
        (Some(s), Some(c)) if c < s => Some(Bound::Cap),
        (Some(_), _) => Some(Bound::Stall),
        (None, Some(_)) => Some(Bound::Cap),
        (None, None) => None,
    }
}

pub(crate) fn member_env(
    cmd: &mut Command,
    tmpdir: &std::path::Path,
    run_scratch: &std::path::Path,
    env: &[(String, String)],
    unset: &[std::ffi::OsString],
) {
    let mut set = scratch_env(tmpdir, run_scratch);
    set.extend_from_slice(env);
    shape_env(cmd, unset, &set);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::programs::{name_of, BASH, GIT};
    use crate::walk;
    use std::path::Path;

    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — a spawn of a resolved path is noted as the
    // name a declaration spells, so a member that resolves its interpreter stays declarable
    #[test]
    fn a_spawned_path_is_noted_as_its_program_name() {
        let path = which("git").expect("git is absent — the crate's own test suite already requires it");
        assert!(
            path.chars().any(std::path::is_separator),
            "which returned no path: {}",
            path
        );
        recorder::start();
        let spawned = run(&GIT.at(path), &["--version"]);
        let noted = recorder::stop();
        spawned.expect("git did not spawn through its resolved path");
        assert_eq!(noted, vec!["git".to_string()], "the recorder kept the path it was handed");
        let suffixed = format!("/opt/tools/bin/git{}", std::env::consts::EXE_SUFFIX);
        assert_eq!(name_of(&suffixed), "git");
        assert_eq!(name_of("git"), "git");
        assert_eq!(name_of("git.exe"), "git.exe", "a bare name is noted as passed");
    }

    fn locale_of(cmd: &Command) -> Option<Option<String>> {
        cmd.get_envs()
            .find(|(k, _)| *k == "LC_ALL")
            .map(|(_, v)| v.map(|v| v.to_string_lossy().into_owned()))
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the pin is keyed on the program's identity: a
    // roster tool carries `LC_ALL=C`, and a consumer program, a tool running code its author owns
    // and the binary's image carry nothing of their own
    #[test]
    fn only_a_roster_tool_is_built_in_the_c_locale() {
        use crate::programs::{CARGO, CHECKWRIGHT_GATES, JQ, NPM, POWERSHELL, PWSH, RUSTC};
        for p in [GIT, JQ, RUSTC, GIT.at("/opt/bin/git")] {
            assert_eq!(locale_of(&command::<&str>(&p, p.invocation(), &[], None)), Some(Some("C".to_string())), "{}", p);
        }
        let consumer = Program::consumer(crate::programs::GATE_DECLARATION, "git");
        for p in [consumer, BASH, PWSH, POWERSHELL, CARGO, NPM, CHECKWRIGHT_GATES, CHECKWRIGHT_GATES.at("/opt/cwg")] {
            assert_eq!(locale_of(&command::<&str>(&p, p.invocation(), &[], None)), None, "{}", p);
        }
        #[cfg(unix)]
        assert!(!crate::programs::SH.takes_c_locale());
        #[cfg(target_os = "linux")]
        assert!(!crate::programs::DASH.takes_c_locale());
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — a pinned child carries the caller's `LC_ALL`
    // record, which reads back as unset, empty or the value, and a record of neither form reads as none;
    // an exempt launch carries none, so a test process cargo starts inherits no record it cannot restore
    #[test]
    fn the_caller_locale_record_round_trips_unset_empty_and_a_value() {
        for v in [None, Some(""), Some("el_GR.UTF-8")] {
            let record = caller_record(v.map(std::ffi::OsString::from));
            assert_eq!(caller_value(&record), Some(v.map(std::ffi::OsString::from)), "{:?}", v);
        }
        assert_eq!(caller_value(std::ffi::OsStr::new("C")), None);
        let recorded = |p: &Program| command::<&str>(p, p.invocation(), &[], None).get_envs().any(|(k, v)| k == CALLER_LOCALE && v.is_some());
        assert!(recorded(&GIT), "a pinned child carries no record");
        for p in [BASH, crate::programs::CARGO, crate::programs::NPM] {
            assert!(!recorded(&p), "{} is exempt and carries a record", p);
        }
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — a caller's own `LC_ALL` replaces the pin, and
    // the isolated face carries it after its clear; the roster tool is `env`, spawned under git's
    // identity so the pin reaches it
    #[cfg(unix)]
    #[test]
    fn a_callers_locale_wins_and_the_isolated_face_keeps_the_pin() {
        let env = which("env").expect("env resolves on a unix host");
        let tool = GIT.at(env.clone());
        let lines = |out: &[u8]| -> Vec<String> {
            String::from_utf8_lossy(out).lines().filter(|l| l.starts_with("LC_ALL=")).map(str::to_string).collect()
        };
        let plain = run(&tool, &[]).expect("env spawns");
        assert_eq!(lines(&plain.stdout), ["LC_ALL=C"]);
        let own = run_with_env(&tool, &[], &[("LC_ALL".to_string(), "en_US.UTF-8".to_string())]).expect("env spawns");
        assert_eq!(lines(&own.stdout), ["LC_ALL=en_US.UTF-8"]);
        let dir = std::env::temp_dir();
        let isolated = run_merged_isolated(&tool, &[], &[], &dir).expect("env spawns");
        assert_eq!(lines(isolated.output()), ["LC_ALL=C"]);
        let shell = Program::consumer(crate::programs::GATE_DECLARATION, env);
        let bare = run_merged_isolated(&shell, &[], &[], &dir).expect("env spawns");
        assert!(lines(bare.output()).is_empty(), "a consumer program was pinned: {:?}", lines(bare.output()));
    }

    // spec: installer/SPEC.md §The update notice — an expired bound kills the grandchild with the
    // child: a backgrounded writer the child started never writes once the bound has fired, while
    // the same writer under a bound it fits inside does
    #[test]
    fn an_expired_bound_kills_the_process_tree() {
        let dir = crate::scratch::temp(format!("cw-bounded-tree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let marker = |name: &str| walk::child(&dir, name).to_string_lossy().replace('\\', "/");
        let script = |delay: u32, name: &str| format!("(sleep {}; echo late > '{}') & wait", delay, marker(name));
        let fits = run_bounded_capture(&BASH, &["-c", &script(1, "fits")], 30, &[], None).expect("bash spawns");
        assert_eq!(fits.map(|(code, _)| code), Some(0));
        assert!(dir.join("fits").exists(), "the control writer never wrote, so the kill case proves nothing");
        let expired = run_bounded_capture(&BASH, &["-c", &script(3, "killed")], 1, &[], None).expect("bash spawns");
        assert!(expired.is_none(), "the bound did not expire");
        assert!(matches!(run_bounded_in(&BASH, &["-c", &script(3, "status")], None, 1), Ok(None)), "the bound did not expire");
        std::thread::sleep(std::time::Duration::from_secs(4));
        assert!(!dir.join("killed").exists(), "the grandchild outlived the bound and wrote");
        assert!(!dir.join("status").exists(), "the grandchild of a spawn read by its status alone outlived the bound");
        let asking = format!("trap 'echo asked > \"{}\"; exit 0' TERM; for i in {{1..40}}; do sleep 0.1; done", marker("asked"));
        let expired = run_bounded_capture(&BASH, &["-c", &asking], 1, &[], None).expect("bash spawns");
        assert!(expired.is_none(), "the bound did not expire");
        assert!(!dir.join("asked").exists(), "the bound asked the command to end before it killed it");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the stderr-keeping capture holds each stream apart,
    // and its bound expires as the plain capture's does, keeping the stderr written before it
    #[test]
    fn the_stderr_keeping_capture_returns_both_streams() {
        let got = run_bounded_capture_err(&BASH, &["-c", "printf out; printf err >&2; exit 4"], 30).expect("bash spawns");
        assert_eq!(got, (Some(4), b"out".to_vec(), b"err".to_vec()));
        let expired = run_bounded_capture_err(&BASH, &["-c", "printf hung >&2; sleep 5"], 1).expect("bash spawns");
        assert_eq!(expired, (None, Vec::new(), b"hung".to_vec()));
    }

    // spec: gate-sdk/SPEC.md §The program roster — the consumer spawn returns stdout on exit 0 and
    // words each of its three failures through the caller's frame, as a tool fault
    #[test]
    fn the_consumer_spawn_returns_stdout_and_frames_each_failure() {
        let cwd = std::env::temp_dir();
        let run = |script: &str, secs: u64| {
            consumer_spawn("CANON_KIT_TASK_LOOKUP_CMD", "A_TIMEOUT", "bash", &["-c", script], secs, &cwd, |w| format!("framed {}", w))
        };
        assert_eq!(run("printf live", 30).expect("exit 0 returns stdout"), b"live".to_vec());
        let exited = run("printf nope; exit 3", 30).expect_err("a non-zero exit refuses");
        assert_eq!((exited.kind, exited.message.as_str()), (crate::exit::Kind::Tool, "framed exited 3, printing 'nope'"));
        let expired = run("sleep 5", 1).expect_err("an expired bound refuses");
        assert_eq!(expired.message, "framed outlived its 1-second bound (A_TIMEOUT) and was killed");
        let missing = consumer_spawn("CANON_KIT_TASK_LOOKUP_CMD", "A_TIMEOUT", "checkwright-no-such-program", &[], 30, &cwd, |w| w)
            .expect_err("an unrunnable command refuses");
        assert!(missing.message.starts_with("could not run: "), "{}", missing.message);
    }

    // spec: installer/SPEC.md §The update notice — the largest seconds value the positive validators
    // accept reaches each bounded spawn after its child started, which then runs to its own exit
    #[test]
    fn the_largest_accepted_bound_runs_each_bounded_spawn_to_its_exit() {
        assert_eq!(deadline_after(std::time::Instant::now(), u64::MAX), None);
        assert!(!past(None));
        assert!(matches!(run_bounded_in(&BASH, &["-c", "exit 3"], None, u64::MAX), Ok(Some(3))));
        let captured = run_bounded_capture(&BASH, &["-c", "printf ok"], u64::MAX, &[], None).expect("bash spawns");
        assert_eq!(captured, Some((0, b"ok".to_vec())));
        let dir = crate::scratch::temp(format!("cw-bounded-max-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        std::fs::write(dir.join("in"), b"").expect("scratch");
        let io = Redirect {
            cwd: &dir,
            stdin: &dir.join("in"),
            stdout: &dir.join("out"),
            stderr: &dir.join("err"),
            unset: &[],
            set: &[],
        };
        let ran = run_bounded_redirected(&BASH, &["-c", "exit 0"], &io, u64::MAX, Stop { grace: 30 }).expect("bash spawns");
        assert!(matches!(ran.waited, Waited::Exited(0)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a redirected spawn's set variable
    // reaches the child, over an inherited one of its name
    #[test]
    fn a_redirected_spawn_sets_its_childs_variables() {
        let dir = crate::scratch::temp(format!("cw-redirect-env-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        std::fs::write(dir.join("in"), b"").expect("scratch");
        assert!(std::env::var_os("CARGO_PKG_NAME").is_some(), "cargo sets CARGO_PKG_NAME for a test");
        let set = [("CW_REDIRECT_SET".to_string(), "given".into()), ("CARGO_PKG_NAME".to_string(), "over".into())];
        let io = Redirect {
            cwd: &dir,
            stdin: &dir.join("in"),
            stdout: &dir.join("out"),
            stderr: &dir.join("err"),
            unset: &[],
            set: &set,
        };
        let script = "printf '%s/%s' \"$CW_REDIRECT_SET\" \"$CARGO_PKG_NAME\"";
        let ran = run_bounded_redirected(&BASH, &["-c", script], &io, 30, Stop { grace: 30 }).expect("bash spawns");
        assert!(matches!(ran.waited, Waited::Exited(0)));
        assert_eq!(std::fs::read_to_string(dir.join("out")).expect("the output"), "given/over");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: evidence-kit/SPEC.md §Test controls — Surviving mutants: stdout and stderr land in their
    // own files, and a run outliving its bound is the bound expiring, never an exit
    #[test]
    fn a_spawn_to_files_keeps_its_streams_apart_and_reports_its_bound() {
        let dir = crate::scratch::temp(format!("cw-to-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let (out, err) = (dir.join("out"), dir.join("err"));
        let script = "printf 'a.rs:1: m\\n'; printf 'narration\\n' >&2; exit 0";
        let done = run_bounded_to_files(&BASH, &["-c", script], &out, &err, 30, Stop { grace: 0 }).expect("bash spawns");
        assert!(matches!(done, Waited::Exited(0)));
        assert_eq!(std::fs::read_to_string(&out).expect("stdout"), "a.rs:1: m\n");
        assert_eq!(std::fs::read_to_string(&err).expect("stderr"), "narration\n");
        let started = std::time::Instant::now();
        let hung = run_bounded_to_files(&BASH, &["-c", "sleep 30"], &out, &err, 1, Stop { grace: 0 }).expect("bash spawns");
        assert!(matches!(hung, Waited::TimedOut));
        assert!(started.elapsed() < std::time::Duration::from_secs(20), "the bound did not kill the run: {:?}", started.elapsed());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    const SIGCHLD_MARKER: &str = "CHECKWRIGHT_SIGCHLD_IGNORED";

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — under an ignored `SIGCHLD` the kernel
    // reaps a child itself, so every bounded spawn meets a wait error. The disposition is
    // process-global, so the case runs as its own child process.
    #[cfg(unix)]
    #[test]
    fn a_status_the_kernel_reaped_is_a_wait_error_on_every_bounded_spawn() {
        let exe = self_image().expect("a running test has an executable").display().to_string();
        let child = "proc::tests::the_bounded_spawns_under_an_ignored_sigchld";
        let merged = run_merged_in(
            &Program::consumer("test", exe),
            &[child, "--exact", "--ignored", "--nocapture"],
            &[(SIGCHLD_MARKER.to_string(), "1".to_string())],
            None,
        )
        .expect("the test binary re-runs");
        let output = String::from_utf8_lossy(merged.output());
        assert!(merged.code() == Some(0) && output.contains("1 passed"), "the child case did not pass:\n{}", output);
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — the child: ignored so a plain run skips
    // it, and refusing without the marker so a run including ignored cases leaves the test binary's
    // own disposition alone
    #[cfg(unix)]
    #[test]
    #[ignore = "a_status_the_kernel_reaped_is_a_wait_error_on_every_bounded_spawn's child"]
    fn the_bounded_spawns_under_an_ignored_sigchld() {
        assert!(std::env::var_os(SIGCHLD_MARKER).is_some(), "this case runs only as its parent's child");
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
        // the process is this case's alone, and nothing in it reads the prior disposition
        unsafe {
            libc::signal(libc::SIGCHLD, libc::SIG_IGN);
        }
        let dir = crate::scratch::temp(format!("cw-sigchld-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        std::fs::write(dir.join("in"), b"").expect("scratch");
        let io = Redirect {
            cwd: &dir,
            stdin: &dir.join("in"),
            stdout: &dir.join("out"),
            stderr: &dir.join("err"),
            unset: &[],
            set: &[],
        };
        let ran = run_bounded_redirected(&BASH, &["-c", "sleep 0.2"], &io, 30, Stop { grace: 30 }).expect("bash spawns");
        match ran.waited {
            Waited::Lost(why) => assert!(why.starts_with("cannot wait for "), "{}", why),
            Waited::Exited(c) => panic!("the status survived the kernel's reap: exit {}", c),
            Waited::TimedOut => panic!("the bound expired"),
        }
        assert!(ran.elapsed >= std::time::Duration::from_millis(200), "the clock missed the run: {:?}", ran.elapsed);
        let captured = run_bounded_capture(&BASH, &["-c", "exit 0"], 30, &[], None);
        assert!(matches!(&captured, Err(e) if e.starts_with("cannot wait for ")), "{:?}", captured.map(|o| o.map(|(c, _)| c)));
        assert!(matches!(run_bounded_in(&BASH, &["-c", "exit 0"], None, 30), Err(BoundedError::Wait)));
        let stopped = run_bounded_capture_stopped(&BASH, &["-c", "exit 0"], 30, None, Stop { grace: 30 });
        assert!(matches!(&stopped, Err(e) if e.starts_with("cannot wait for ")), "{:?}", stopped.map(|o| o.map(|(c, _)| c)));
        assert!(matches!(run_bounded_stopped_in(&BASH, &["-c", "exit 0"], None, 30, Stop { grace: 30 }), Err(BoundedError::Wait)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — a bounded spawn outside the two foreign
    // arms stops nothing at a clean exit: what its child backgrounded outlives it
    #[test]
    fn an_unstopped_bounded_spawn_leaves_its_childs_writer_at_a_clean_exit() {
        let dir = crate::scratch::temp(format!("cw-bounded-unstopped-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let script = |name: &str| {
            let marker = walk::child(&dir, name).to_string_lossy().replace('\\', "/");
            format!("(sleep 1; echo late > '{}') &", marker)
        };
        assert!(matches!(run_bounded_in(&BASH, &["-c", &script("late")], None, 30), Ok(Some(0))));
        assert!(matches!(run_bounded_capture(&BASH, &["-c", &script("captured")], 30, &[], None), Ok(Some((0, _)))));
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        for name in ["late", "captured"] {
            while !dir.join(name).exists() {
                assert!(std::time::Instant::now() < end, "the {} writer was stopped at the clean exit", name);
                std::thread::sleep(POLL);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn stall_scratch(name: &str) -> crate::scratch::Scratch {
        let dir = crate::scratch::temp(format!("cw-stall-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("t")).expect("scratch");
        dir
    }

    // spec: gate-sdk/SPEC.md §The gate-authoring surface — `dispatch` is a raw spawn, so bash is
    // resolved first as `registry::invocation` resolves it; a bare name reaches System32's WSL launcher
    fn stalled_dispatch(dir: &Path, script: &str, after_ms: u64, grace: u64) -> (Dispatched, std::time::Duration) {
        bounded_dispatch(dir, script, Some(after_ms), None, grace)
    }

    fn bounded_dispatch(dir: &Path, script: &str, stall_ms: Option<u64>, cap_ms: Option<u64>, grace: u64) -> (Dispatched, std::time::Duration) {
        let args: Vec<String> = ["-c", script].iter().map(|s| s.to_string()).collect();
        let bounds = Bounds {
            stall: stall_ms.map(std::time::Duration::from_millis),
            cap: cap_ms.map(std::time::Duration::from_millis),
            stop: Stop { grace },
        };
        let bash = BASH.at(spawn_target(BASH.invocation()).expect("bash resolves").into_owned());
        let gates = Gates::watch(grace).expect("the watch starts");
        let started = std::time::Instant::now();
        let done = dispatch(&bash, &args, &dir.join("t"), dir, &dir.join("c"), &[], &[], &gates, Some(bounds)).expect("bash spawns");
        (done, started.elapsed())
    }

    // spec: gate-sdk/SPEC.md §run-gates — every reap the runner makes carries the reading on Linux and
    // none elsewhere: the plain wait, the bounded one and the stop. The count depends on the
    // filesystem under the test, so no value is asserted
    #[test]
    fn each_reap_of_a_member_carries_the_bytes_it_wrote_on_linux_alone() {
        let dir = stall_scratch("wrote");
        let bash = BASH.at(spawn_target(BASH.invocation()).expect("bash resolves").into_owned());
        let args: Vec<String> = ["-c", "exit 4"].iter().map(|s| s.to_string()).collect();
        let gates = Gates::watch(30).expect("the watch starts");
        let plain = dispatch(&bash, &args, &dir.join("t"), &dir, &dir.join("c"), &[], &[], &gates, None).expect("bash spawns");
        assert_eq!((plain.code, plain.wrote.is_some()), (4, cfg!(target_os = "linux")));
        let (exited, took) = bounded_dispatch(&dir, "exit 4", None, Some(60_000), 30);
        assert_eq!((exited.code, exited.wrote.is_some()), (4, cfg!(target_os = "linux")), "{}", told(&exited, took));
        let (stopped, took) = bounded_dispatch(&dir, "sleep 60", None, Some(300), 30);
        assert_eq!((stopped.stopped, stopped.wrote.is_some()), (Some(Bound::Cap), cfg!(target_os = "linux")), "{}", told(&stopped, took));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn told(done: &Dispatched, took: std::time::Duration) -> String {
        format!(
            "stopped={:?} code={} after {:?}; output: {:?}",
            done.stopped,
            done.code,
            took,
            String::from_utf8_lossy(&done.output)
        )
    }

    // spec: gate-sdk/SPEC.md §run-gates — a member silent past the bound has its whole tree stopped
    // and is reported stalled at exit 3, on every host the crate's tests run on; the backgrounded
    // writer is the grandchild a stop reaching the shell alone would leave running
    #[test]
    fn a_member_silent_past_the_stall_bound_is_stopped_and_reported_stalled() {
        let dir = stall_scratch("silent");
        let marker = walk::child(&dir, "late").to_string_lossy().replace('\\', "/");
        let script = format!("echo started; (sleep 2; echo late > '{}') >/dev/null 2>&1 & sleep 60", marker);
        let (done, took) = stalled_dispatch(&dir, &script, 1000, 30);
        assert!(done.stopped == Some(Bound::Stall), "the silent member was not reported stalled: {}", told(&done, took));
        assert_eq!(done.code, crate::exit::TOOL, "{}", told(&done, took));
        assert!(took < std::time::Duration::from_secs(30), "the stop waited out the member: {}", told(&done, took));
        assert!(took >= std::time::Duration::from_millis(1000), "the stop landed before the bound: {}", told(&done, took));
        assert_eq!(String::from_utf8_lossy(&done.output).trim_end(), "started", "the capture before the stall was lost: {}", told(&done, took));
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(!dir.join("late").exists(), "the stop left the member's grandchild running");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — growth resets the bound, so a member that keeps printing
    // runs past it, and its exit is its own
    #[test]
    fn a_member_whose_output_grows_runs_past_the_stall_bound() {
        let dir = stall_scratch("growing");
        let (done, took) = stalled_dispatch(&dir, "for i in 1 2 3 4 5 6; do echo $i; sleep 0.2; done; exit 1", 700, 30);
        assert!(done.stopped.is_none(), "a member still printing was stopped: {}", told(&done, took));
        assert_eq!(done.code, 1, "{}", told(&done, took));
        assert!(took >= std::time::Duration::from_millis(1000), "the member did not run past the bound: {}", told(&done, took));
        assert_eq!(String::from_utf8_lossy(&done.output).lines().count(), 6, "{}", told(&done, took));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — growth does not reset the cap, so a member printing past
    // it is stopped and reported capped at exit 3
    #[test]
    fn a_member_printing_past_the_cap_is_stopped_and_reported_capped() {
        let dir = stall_scratch("capped");
        let (done, took) = bounded_dispatch(&dir, "while :; do echo tick; sleep 0.1; done", None, Some(800), 30);
        assert_eq!(done.stopped, Some(Bound::Cap), "{}", told(&done, took));
        assert_eq!(done.code, crate::exit::TOOL, "{}", told(&done, took));
        assert!(took >= std::time::Duration::from_millis(800), "the stop landed before the cap: {}", told(&done, took));
        assert!(took < std::time::Duration::from_secs(30), "the stop waited out the member: {}", told(&done, took));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — a member finishing under the cap is not stopped, and its
    // exit is its own
    #[test]
    fn a_member_finishing_under_the_cap_is_not_stopped() {
        let dir = stall_scratch("undercap");
        let (done, took) = bounded_dispatch(&dir, "echo one; sleep 0.2; echo two; exit 1", None, Some(60_000), 30);
        assert!(done.stopped.is_none(), "{}", told(&done, took));
        assert_eq!(done.code, 1, "{}", told(&done, took));
        assert_eq!(String::from_utf8_lossy(&done.output).lines().count(), 2, "{}", told(&done, took));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — under both bounds the first to fall due names the stop: a
    // silent member reports stalled, a printing one capped
    #[test]
    fn under_both_bounds_the_first_due_names_the_stop() {
        let dir = stall_scratch("both-silent");
        let (done, took) = bounded_dispatch(&dir, "echo started; sleep 60", Some(700), Some(5_000), 30);
        assert_eq!(done.stopped, Some(Bound::Stall), "{}", told(&done, took));
        let _ = std::fs::remove_dir_all(&dir);
        let dir = stall_scratch("both-printing");
        let (done, took) = bounded_dispatch(&dir, "while :; do echo tick; sleep 0.1; done", Some(700), Some(1_200), 30);
        assert_eq!(done.stopped, Some(Bound::Cap), "{}", told(&done, took));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — the stop reaches the member's whole tree: a grandchild that
    // shrugs off the first signal is killed at the grace's end and holds nothing past it
    #[cfg(unix)]
    #[test]
    fn the_stall_stop_reaches_a_grandchild_that_ignores_the_first_signal() {
        let dir = stall_scratch("grandchild");
        let pid = walk::child(&dir, "pid").to_string_lossy().into_owned();
        let script = format!("bash -c 'trap \"\" TERM; echo $$ > {}; exec sleep 60' & wait", pid);
        let (done, took) = stalled_dispatch(&dir, &script, 1500, 1);
        assert!(done.stopped == Some(Bound::Stall));
        assert!(took < std::time::Duration::from_secs(20), "the grace did not end in SIGKILL: {:?}", took);
        let grandchild: libc::pid_t = std::fs::read_to_string(&pid).expect("the grandchild wrote its pid").trim().parse().expect("a pid");
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — a null
        // signal only probes the process, which stays answerable until its new parent reaps it
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while unsafe { libc::kill(grandchild, 0) } == 0 {
            assert!(std::time::Instant::now() < end, "the grandchild outlived the stop");
            std::thread::sleep(POLL);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: a pool's children end by tag
    // as each ends, and a pool given up with two running kills both past one shared grace
    #[cfg(unix)]
    #[test]
    fn a_pool_reports_each_end_and_stops_what_it_leaves_running() {
        let dir = stall_scratch("pool");
        let log = |n: &str| dir.join(n);
        let mut pool = Pool::new(1);
        pool.start(7, &BASH, &["-c", "echo said; echo erred >&2; exit 3"], &log("seven")).expect("bash spawns");
        assert_eq!(pool.next(), Some((7, Ok(3))));
        assert_eq!(pool.next(), None, "an empty pool has no next");
        assert_eq!(std::fs::read_to_string(log("seven")).expect("the log"), "said\nerred\n");
        for (tag, name) in [(1, "one"), (2, "two")] {
            pool.start(tag, &BASH, &["-c", "trap '' TERM; echo up; for ((i = 0; i < 300; i++)); do sleep 0.1; done"], &log(name)).expect("bash spawns");
        }
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while [log("one"), log("two")].iter().any(|l| std::fs::read_to_string(l).unwrap_or_default().is_empty()) {
            assert!(std::time::Instant::now() < end, "a pooled child never started");
            std::thread::sleep(POLL);
        }
        let groups: Vec<libc::pid_t> = pool.trees.iter().map(|(_, t)| t.group.leader).collect();
        let at = std::time::Instant::now();
        drop(pool);
        assert!(at.elapsed() < std::time::Duration::from_secs(20), "the drop waited the children out");
        for group in groups {
            // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — a null
            // signal only probes the group
            while unsafe { libc::kill(-group, 0) } == 0 {
                assert!(at.elapsed() < std::time::Duration::from_secs(20), "a pooled child outlived its pool");
                std::thread::sleep(POLL);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §run-gates — under the bound a member's exit stops nothing it left
    // running, as unbounded
    #[test]
    fn a_bounded_members_exit_leaves_what_it_backgrounded() {
        let dir = stall_scratch("leftover");
        let marker = walk::child(&dir, "late").to_string_lossy().replace('\\', "/");
        let script = format!("(sleep 1; echo late > '{}') >/dev/null 2>&1 &", marker);
        let (done, took) = stalled_dispatch(&dir, &script, 60_000, 30);
        assert!(done.stopped.is_none() && done.code == 0, "{}", told(&done, took));
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !dir.join("late").exists() {
            assert!(std::time::Instant::now() < end, "the bounded member's exit stopped its writer");
            std::thread::sleep(POLL);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §Testing — the exit is observed without a reap, so the leader's
    // id stays reserved until the stop has run; Linux alone signals a group of zombies
    #[cfg(unix)]
    #[test]
    fn an_exit_observed_without_a_reap_leaves_the_leader_unreaped() {
        let target = spawn_target(BASH.invocation()).expect("bash resolves");
        let mut cmd = command(&BASH, target.as_ref(), &["-c", "exit 0"], None);
        cmd.stdin(std::process::Stdio::null());
        let mut tree = Tree::spawn_stopped(cmd).expect("bash spawns");
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !tree.observe().expect("the leader is waitable") {
            assert!(std::time::Instant::now() < end, "the leader never exited");
            std::thread::sleep(POLL);
        }
        assert!(tree.observe().expect("the leader stays waitable"), "the observation reaped the leader");
        if cfg!(target_os = "linux") {
            let group = -tree.group.leader;
            // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — a null
            // signal only probes the group
            assert_eq!(unsafe { libc::kill(group, 0) }, 0, "the observed exit released the group id");
        }
        let (status, _) = tree.stop(libc::SIGTERM, 30);
        assert!(status.expect("the stop reaps the leader").success());
    }

    #[cfg(unix)]
    const HELD_MARKER: &str = "CHECKWRIGHT_TEST_HELD_SIGNAL";

    // spec: delegation-kit/SPEC.md §Testing — a signal caught while the hold is in place, after the
    // last check, ends the process by that signal when the hold is released
    #[cfg(unix)]
    #[test]
    fn a_signal_caught_during_the_hold_is_re_raised_at_its_release() {
        use std::os::unix::process::ExitStatusExt;
        let exe = self_image().expect("a running test has an executable");
        let child = "proc::tests::a_signal_lands_while_the_hold_is_in_place";
        for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT] {
            let status = command(&Program::consumer("test", exe.display().to_string()), &exe.display().to_string(), &[child, "--exact", "--ignored", "--nocapture"], None)
                .env(HELD_MARKER, sig.to_string())
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .expect("the test binary re-runs");
            assert_eq!(status.signal(), Some(sig), "the child was not ended by the signal it caught: {:?}", status);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — the child: ignored so a plain run skips it, and
    // refusing without the marker so a run including ignored cases never signals the test binary
    #[cfg(unix)]
    #[test]
    #[ignore = "a_signal_caught_during_the_hold_is_re_raised_at_its_release's child"]
    fn a_signal_lands_while_the_hold_is_in_place() {
        let sig: libc::c_int = std::env::var(HELD_MARKER)
            .ok()
            .and_then(|s| s.parse().ok())
            .expect("this case runs only as its parent's child");
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound
        // because the process is this case's alone, and the handler the hold installs only records
        // the number; the default first, so a runner started ignoring the signal still holds it
        unsafe {
            libc::signal(sig, libc::SIG_DFL);
        }
        let held = interrupt::hold();
        unsafe {
            libc::raise(sig);
        }
        assert_eq!(interrupt::caught(), Some(sig), "the hold did not catch the signal");
        drop(held);
        panic!("the release returned with a signal caught");
    }

    // spec: installer/SPEC.md §The update notice — a job that could not be made still spawns, and
    // the child-only kill still ends the child inside the bound
    #[cfg(windows)]
    #[test]
    fn a_tree_without_a_job_still_kills_its_child() {
        let mut cmd = Command::new(spawn_target(BASH.invocation()).expect("bash resolves").as_ref());
        cmd.args(["-c", "sleep 30"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        let mut tree = Tree::joined(cmd, std::ptr::null_mut).expect("a missing job refused the spawn");
        assert!(tree.job.is_null(), "the forced null job was replaced");
        let started = std::time::Instant::now();
        tree.kill();
        assert!(
            tree.child.try_wait().expect("the child is waitable").is_some(),
            "the child-only kill left the child running"
        );
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "the kill waited out the child");
    }

    #[cfg(windows)]
    const JOB_MARKER: &str = "CHECKWRIGHT_TEST_JOB_CLOSE";

    #[cfg(windows)]
    const JOB_CHILD: &str = "proc::tests::a_stopped_tree_runs_under_its_executor";

    #[cfg(windows)]
    fn job_child(marker: &str) -> Command {
        let exe = self_image().expect("a running test has an executable");
        let mut cmd = Command::new(exe);
        cmd.args([JOB_CHILD, "--exact", "--ignored", "--nocapture"])
            .env(JOB_MARKER, marker)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        cmd
    }

    // spec: delegation-kit/SPEC.md §Testing — a stopped tree's program ends with its executor
    // killed outright, by the job closing with the executor's handles
    #[cfg(windows)]
    #[test]
    fn a_stopped_trees_program_ends_with_its_executor_killed_outright() {
        let dir = crate::scratch::temp(format!("cw-job-close-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let pid_file = dir.join("pid");
        let mut executor = job_child(&format!("kill {}", pid_file.display())).spawn().expect("the test binary re-runs");
        let started = std::time::Instant::now();
        let pid = loop {
            if let Some(pid) = std::fs::read_to_string(&pid_file).ok().and_then(|s| s.trim().parse::<u32>().ok()) {
                break pid;
            }
            if started.elapsed() > std::time::Duration::from_secs(60) {
                let _ = executor.kill();
                panic!("the executor never started its program");
            }
            std::thread::sleep(POLL);
        };
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound
        // because the handle is opened for query alone and closed below
        let program = unsafe { kernel32::OpenProcess(kernel32::PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        assert!(!program.is_null(), "the program is not open to query");
        executor.kill().expect("the executor is killed outright");
        let _ = executor.wait();
        let started = std::time::Instant::now();
        let ended = loop {
            let mut code = 0u32;
            if unsafe { kernel32::GetExitCodeProcess(program, &mut code) } != 0 && code != kernel32::STILL_ACTIVE {
                break true;
            }
            if started.elapsed() > std::time::Duration::from_secs(10) {
                break false;
            }
            std::thread::sleep(POLL);
        };
        unsafe {
            kernel32::CloseHandle(program);
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(ended, "the program outlived its executor");
    }

    // spec: delegation-kit/SPEC.md §Testing — a console control event terminates every live stopped
    // tree's job and leaves the event unclaimed
    #[cfg(windows)]
    #[test]
    fn a_console_control_event_terminates_every_stopped_trees_job() {
        let status = job_child("ctrl").status().expect("the test binary re-runs");
        assert!(status.success(), "the child case failed: {:?}", status);
    }

    // spec: delegation-kit/SPEC.md §Testing — the child: ignored so a plain run skips it, and
    // refusing without the marker; its own process, so the handler meets no other case's job
    #[cfg(windows)]
    #[test]
    #[ignore = "the Windows job-close cases' child"]
    fn a_stopped_tree_runs_under_its_executor() {
        let marker = std::env::var(JOB_MARKER).expect("this case runs only as its parent's child");
        let mut cmd = Command::new(spawn_target(BASH.invocation()).expect("bash resolves").as_ref());
        cmd.args(["-c", "sleep 60"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        let mut tree = Tree::spawn_stopped(cmd).expect("the program spawns");
        assert!(!tree.job.is_null(), "the stopped tree made no job");
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound
        // because the call writes only the zeroed stack-local record of the size it is given
        let mut info: kernel32::ExtendedLimit = unsafe { std::mem::zeroed() };
        let read = unsafe {
            kernel32::QueryInformationJobObject(
                tree.job,
                kernel32::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                &mut info as *mut kernel32::ExtendedLimit as *mut core::ffi::c_void,
                std::mem::size_of::<kernel32::ExtendedLimit>() as u32,
                std::ptr::null_mut(),
            )
        };
        assert!(read != 0, "the job's limits are unreadable");
        assert_ne!(info.basic.limit_flags & kernel32::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, 0, "the job lacks the kill-on-close limit");
        if let Some(path) = marker.strip_prefix("kill ") {
            let path = std::path::Path::new(path);
            let staged = path.with_extension("staged");
            std::fs::write(&staged, tree.child.id().to_string()).expect("scratch");
            std::fs::rename(&staged, path).expect("scratch");
            std::thread::sleep(std::time::Duration::from_secs(120));
            panic!("the executor was not killed");
        }
        let job = tree.job as usize;
        assert!(jobs::live().contains(&job), "the stopped tree's job is not registered");
        assert_eq!(jobs::on_console(0), 0, "the handler claimed the event");
        let started = std::time::Instant::now();
        while tree.child.try_wait().expect("the program is waitable").is_none() {
            assert!(started.elapsed() < std::time::Duration::from_secs(10), "the handler left the program running");
            std::thread::sleep(POLL);
        }
        drop(tree);
        assert!(!jobs::live().contains(&job), "a dropped tree's job stayed registered");
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the wrapper is exercised directly,
    // because a gate's own fixture pair cannot prove it: no static input crashes a child.
    #[test]
    fn a_child_that_exited_non_zero_yields_no_stdout() {
        let c = run(&GIT, &["--no-such-flag-whatsoever"])
            .expect("git is absent — the crate's own test suite already requires it");
        assert!(
            c.stdout().is_none(),
            "stdout was readable from a child that exited non-zero — the captured-emptiness \
             false-green is representable again"
        );
    }

    #[test]
    fn a_spawn_that_never_happened_is_an_error_not_an_empty_capture() {
        let e = run(&Program::consumer("test", "checkwright-no-such-program-exists"), &[])
            .err()
            .expect("a missing program reported success");
        assert!(
            e.contains("not clean"),
            "the spawn-failure line dropped the fail-closed wording, so a caller printing it \
             would not say the check did not run: {}",
            e
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the branch the narrowing itself made
    // unreadable: a child that diagnoses itself on stdout, which a shell script's own `echo`
    // does by default, and which `stdout()` withholds on a non-zero exit
    #[test]
    fn a_child_that_failed_on_stdout_alone_still_reports_what_it_said() {
        let c = run(&BASH, &["-c", "echo the-generator-said-this; exit 3"])
            .expect("bash is absent — it is on the program floor the gate modules spawn against");
        let report = c
            .failure_report()
            .expect("no report from a child that exited non-zero");
        assert!(
            report.contains("the-generator-said-this"),
            "the report dropped a failed child's stdout, so a generator that diagnoses itself \
             there is unreadable exactly as it was before the widening: {}",
            report
        );
        assert!(
            report.contains("exit 3"),
            "the report did not name the exit code: {}",
            report
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the 2026-08-31 Windows round's own shape: a
    // child that exits non-zero and says nothing on either stream still names the status it died
    // with, because the exit code is the datum that always exists
    #[test]
    fn a_child_that_failed_silently_still_reports_its_exit_code() {
        let c = run(&BASH, &["-c", "exit 4"])
            .expect("bash is absent — it is on the program floor the gate modules spawn against");
        let report = c
            .failure_report()
            .expect("no report from a child that exited non-zero");
        assert!(
            report.contains("exit 4"),
            "a silent child yielded a report that does not name its exit code — the bare refusal \
             that cost a whole CI round is representable again: {:?}",
            report
        );
    }

    #[test]
    fn a_child_that_succeeded_yields_its_stdout() {
        let c = run(&GIT, &["--version"]).expect("cannot run git --version");
        assert!(
            !c.stdout()
                .expect("no stdout from a child that exited zero")
                .is_empty(),
            "git --version printed nothing"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — a host with no suffix question asks for the
    // bare name and nothing else, so the Windows arm cannot leak a `.EXE` probe onto a Unix PATH
    #[test]
    fn a_platform_without_the_suffix_question_probes_the_bare_name_only() {
        assert_eq!(exe_candidates("cargo", None), vec!["cargo".to_string()]);
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — unset and empty are the same input to this
    // question and both take the fallback, which is the half a host that *has* PATHEXT never shows
    #[test]
    fn an_absent_or_blank_pathext_falls_back_to_the_default_set() {
        for raw in ["", "   "] {
            assert_eq!(
                exe_candidates("cargo", Some(raw)),
                vec![
                    "cargo.COM".to_string(),
                    "cargo.EXE".to_string(),
                    "cargo.BAT".to_string(),
                    "cargo.CMD".to_string(),
                    "cargo".to_string(),
                ],
                "a blank PATHEXT ({:?}) did not take the fallback set",
                raw
            );
        }
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the environment outranks the fallback, and a
    // host that lists an extension this crate never spelled is exactly why it is read at all
    #[test]
    fn a_populated_pathext_is_read_rather_than_the_fallback() {
        assert_eq!(
            exe_candidates("cargo", Some(".EXE; .PS1 ;;.CMD")),
            vec![
                "cargo.EXE".to_string(),
                "cargo.PS1".to_string(),
                "cargo.CMD".to_string(),
                "cargo".to_string(),
            ]
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the ordering the defect turned on, injected
    // on a host that cannot execute it: Node's Windows install leaves an extensionless `npm` sh
    // script beside its `npm.cmd` shim, and `CreateProcessW` can run only the second
    #[test]
    fn a_pathext_shim_beats_the_extensionless_file_beside_it() {
        let path = std::env::join_paths(["/opt/nodejs"]).expect("cannot join a PATH");
        let both_exist =
            |p: &Path| p == Path::new("/opt/nodejs/npm") || p == Path::new("/opt/nodejs/npm.CMD");
        assert_eq!(
            resolve_on_path("npm", Some(&path), Some(""), both_exist).as_deref().map(folded),
            Some(folded("/opt/nodejs/npm.CMD")),
            "the extensionless sh script beat the .CMD shim beside it, which is the resolution \
             CreateProcessW cannot run"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the bare name survives as a candidate and is
    // reached where no PATHEXT variant exists, which is the half the reordering must not break
    #[test]
    fn the_bare_name_is_still_reached_where_no_variant_exists() {
        let path = std::env::join_paths(["/opt/bin"]).expect("cannot join a PATH");
        assert_eq!(
            resolve_on_path("cargo", Some(&path), Some(""), |p: &Path| p
                == Path::new("/opt/bin/cargo"))
            .as_deref()
            .map(folded),
            Some(folded("/opt/bin/cargo")),
            "the bare name stopped being a candidate, so a caller naming cargo.exe and a Unix \
             host no longer resolve through the same loop"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the funnel's pass-through arm, on
    // `a_posix_floor_tool_is_spawned_under_its_bare_name`'s shape: resolving on POSIX would swap
    // the spawned literal for an absolute path on every host the battery runs on
    #[cfg(not(windows))]
    #[test]
    fn a_posix_spawn_reaches_the_bare_name_the_caller_passed() {
        assert_eq!(spawn_target("bash").as_deref(), Ok("bash"));
        assert_eq!(
            spawn_target("checkwright-no-such-program").as_deref(),
            Ok("checkwright-no-such-program")
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the defect in full: a program installed only
    // as a shim answers `false` without the suffix set, which is a refusal on a present program
    #[test]
    fn a_program_installed_only_as_a_shim_is_found_by_the_suffix_set() {
        let path = std::env::join_paths(["/nowhere", "/opt/bin"]).expect("cannot join a PATH");
        let only_the_shim = |p: &Path| p == Path::new("/opt/bin/cargo.CMD");
        assert!(
            resolve_on_path("cargo", Some(&path), Some(""), only_the_shim).is_some(),
            "the PATHEXT candidate set did not reach a .CMD shim"
        );
        assert!(
            resolve_on_path("cargo", Some(&path), None, only_the_shim).is_none(),
            "the bare name matched a .CMD shim, so this test proves nothing about the suffix set"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — an empty PATH entry is the cwd, bash's own
    // reading, kept across the rewrite
    #[test]
    fn an_empty_path_entry_still_means_the_working_directory() {
        let path = std::env::join_paths(["", "/opt/bin"]).expect("cannot join a PATH");
        assert_eq!(
            resolve_on_path("cargo", Some(&path), None, |p: &Path| p == Path::new("./cargo"))
                .as_deref()
                .map(folded),
            Some(folded("./cargo"))
        );
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — an entry the rule does not fix fails
    // unread before the entry that would supply the name, and is never reached after it
    #[test]
    fn a_walk_stops_at_the_first_entry_that_is_not_fixed() {
        let rooted = |p: &Path| p.to_string_lossy().starts_with("/opt");
        let held = |p: &Path| folded(&p.to_string_lossy()).ends_with("/bin/tool");
        let walk = |dirs: &[&str], program: &str| {
            let dirs: Vec<std::path::PathBuf> = dirs.iter().map(std::path::PathBuf::from).collect();
            walk_fixed_entries(program, &dirs, None, None, rooted, held).map(|p| p.map(|p| folded(&p.to_string_lossy())))
        };
        let supplied = Ok(Some("/opt/bin/tool".to_string()));
        assert_eq!(walk(&["/opt/none", "/opt/bin", "bin", ""], "tool"), supplied);
        for loose in ["bin", "", "none"] {
            assert_eq!(walk(&["/opt/none", loose, "/opt/bin"], "tool"), Err(std::path::PathBuf::from(loose)));
        }
        assert_eq!(walk(&["/opt/bin", "none"], "absent"), Err(std::path::PathBuf::from("none")), "a name no entry holds");
        assert_eq!(walk(&["/opt/bin", "/opt/none"], "absent"), Ok(None));
        assert_eq!(walk(&[], "tool"), Ok(None));
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — the walk answers for the file the spawn
    // starts, so it skips the system directory a homonym's own resolution skips, and no other name's
    #[test]
    fn a_walk_skips_the_system_directory_a_homonym_skips() {
        let dirs = vec![std::path::PathBuf::from(r"C:\Windows\System32"), std::path::PathBuf::from("/git/bin")];
        let exe = |p: &Path| folded(&p.to_string_lossy()).ends_with(".exe");
        let walk = |program: &str| walk_fixed_entries(program, &dirs, Some(""), Some(r"C:\Windows"), |_| true, exe).map(|p| p.map(|p| folded(&p.to_string_lossy())));
        assert_eq!(walk("bash"), Ok(Some("/git/bin/bash.exe".to_string())));
        assert_eq!(walk("where"), Ok(Some("c:/windows/system32/where.exe".to_string())));
    }

    // spec: gate-sdk/SPEC.md §check-graph — the host's own folding, applied to both sides of every
    // assertion below, so a test written on a POSIX developer machine still reads a joined path
    // the way the Windows this repair exists for would
    fn folded(s: &str) -> String {
        s.replace('\\', "/").to_lowercase()
    }

    fn a_bash_in_every_directory(p: &Path) -> bool {
        folded(&p.to_string_lossy()).ends_with("/bash.exe")
    }

    // spec: gate-sdk/SPEC.md §check-graph — round 7's measured Windows host as an assertion a
    // Linux developer machine runs: System32 precedes Git's `usr/bin`, both hold a `bash`, and the
    // resolution must reach the second because the first one is the WSL launcher
    #[test]
    fn the_attested_windows_path_resolves_past_the_wsl_launcher() {
        let dirs = vec![
            std::path::PathBuf::from(r"C:\Windows\System32"),
            std::path::PathBuf::from(r"C:\Program Files\Git\usr\bin"),
        ];
        let got = resolve_outside_system_dir(
            "bash",
            &dirs,
            Some(""),
            Some(r"C:\Windows"),
            a_bash_in_every_directory,
        )
        .expect("nothing resolved on a PATH whose second entry holds a bash");
        assert_eq!(
            folded(&got),
            "c:/program files/git/usr/bin/bash.exe",
            "the resolution took System32's bash, which is the WSL launcher and not a shell"
        );
    }

    // spec: gate-sdk/SPEC.md §check-graph — the case-sensitive comparison passes on every host
    // except the one this exists for, so the folding is asserted with the two sides spelled apart
    #[test]
    fn the_system_directory_is_rejected_in_its_lowercase_spelling_too() {
        let dirs = vec![
            std::path::PathBuf::from(r"c:\windows\system32"),
            std::path::PathBuf::from(r"C:\Program Files\Git\usr\bin"),
        ];
        let got = resolve_outside_system_dir(
            "bash",
            &dirs,
            Some(""),
            Some(r"C:\WINDOWS"),
            a_bash_in_every_directory,
        )
        .expect("nothing resolved on a PATH whose second entry holds a bash");
        assert_eq!(
            folded(&got),
            "c:/program files/git/usr/bin/bash.exe",
            "a lowercase system directory escaped the rejection"
        );
    }

    // spec: gate-sdk/SPEC.md §check-graph — the refusal is named rather than a fall-through to the
    // bare name, and it is asserted over every view in the roster rather than the one spelling
    #[test]
    fn a_path_offering_only_the_system_directory_is_a_named_refusal() {
        for view in WINDOWS_SYSTEM_DIR_VIEWS {
            let dirs = vec![Path::new(r"C:\Windows").join(view)];
            let err = resolve_outside_system_dir(
                "bash",
                &dirs,
                Some(""),
                Some(r"C:\Windows"),
                a_bash_in_every_directory,
            )
            .expect_err("the WSL launcher was accepted as a bash");
            assert!(
                err.contains("WSL launcher") && err.contains("not clean"),
                "the {} refusal did not name its cause fail-closed: {}",
                view,
                err
            );
        }
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the passthrough arm, asserted on the host that
    // compiles it: resolving on POSIX would change the spawned literal every registry declaration
    // is compared against, so the name must come back unaltered
    #[cfg(not(windows))]
    #[test]
    fn a_posix_floor_tool_is_spawned_under_its_bare_name() {
        assert_eq!(resolve_floor_tool(&crate::programs::JQ).invocation(), "jq");
    }

    // spec: gate-sdk/SPEC.md §check-graph — the half no resolver case reaches: that a BARE-NAME
    // spawn now takes the refusing resolution, which is what deltas 1 and 2 change and what
    // leaves no trace in the twenty-three call sites that spawn `"bash"` before and after
    #[test]
    fn a_funnelled_refuse_member_refuses_on_a_system_directory_only_path() {
        let dirs = vec![std::path::PathBuf::from(r"C:\Windows\System32")];
        let err = spawn_resolution(
            "bash",
            &dirs,
            Some(""),
            Some(r"C:\Windows"),
            a_bash_in_every_directory,
        )
        .expect_err("a funnelled bare `bash` accepted the WSL launcher");
        assert!(
            err.contains("WSL launcher") && err.contains("not clean"),
            "the funnel's refusal did not name its cause fail-closed: {}",
            err
        );
    }

    // spec: gate-sdk/SPEC.md §check-graph — a name the roster does not carry earns no
    // system-directory rejection: the homonym question is program-class-specific, so a
    // System32-only PATH still resolves `npm` there
    #[test]
    fn a_name_off_the_roster_earns_no_system_directory_rejection() {
        let dirs = vec![std::path::PathBuf::from(r"C:\Windows\System32")];
        let got = spawn_resolution("npm", &dirs, Some(""), Some(r"C:\Windows"), |p: &Path| {
            folded(&p.to_string_lossy()).ends_with("/npm.cmd")
        })
        .expect("an off-roster name refused, which only a roster member may do");
        assert_eq!(
            folded(&got),
            "c:/windows/system32/npm.cmd",
            "an off-roster name was denied the system directory, which is a rejection it never \
             earned and a resolution it needs"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — an argv[0] the caller already resolved passes
    // through: `dispatch`'s and the floor probe's callers hand paths, not names
    #[test]
    fn a_resolved_path_passes_through_the_funnel_untouched() {
        let none: Vec<std::path::PathBuf> = Vec::new();
        assert_eq!(
            spawn_resolution("/opt/bin/bash", &none, Some(""), Some(r"C:\Windows"), |_: &Path| {
                false
            }),
            Ok("/opt/bin/bash".to_string())
        );
    }

    // spec: gate-sdk/SPEC.md §check-graph — the arm every host the battery runs on takes: no
    // system root, so nothing is rejected and the first match wins exactly as it did before
    #[test]
    fn a_posix_path_resolves_its_first_match_unchanged() {
        let dirs = vec![
            std::path::PathBuf::from("/nowhere"),
            std::path::PathBuf::from("/opt/bin"),
        ];
        assert_eq!(
            resolve_outside_system_dir("bash", &dirs, None, None, |p: &Path| p
                == Path::new("/opt/bin/bash"))
            .as_deref()
            .map(folded),
            Ok(folded("/opt/bin/bash")),
            "the repair changed the resolution on a platform that has no system directory"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the separator has no Linux-runnable oracle,
    // since `split_paths` compiles to the host's rule; this pins the API against a literal
    // returning, which is the only half of the defect a host here can still observe
    #[test]
    fn the_path_separator_is_never_spelled_as_a_literal() {
        let src = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/proc.rs"),
        )
        .expect("cannot read proc.rs");
        let literal = format!("split('{}')", ':');
        assert!(
            !src.contains(&literal),
            "a literal PATH separator is back in proc.rs — a Windows PATH separates on ';' and \
             its drive letters carry colons, so std::env::split_paths is the portable API"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the shipped half of a module: a
    // `#[cfg(test)]`-gated item is dropped, so a test helper's own spawn is not a shipped one.
    // rustfmt's shape is the boundary — the gated item ends at a `}` in the attribute's column
    pub(crate) fn shipped_scope(text: &str) -> String {
        let lines: Vec<&str> = text.lines().collect();
        let mut keep = vec![true; lines.len()];
        let mut i = 0usize;
        while i < lines.len() {
            if lines[i].trim() != "#[cfg(test)]" {
                i += 1;
                continue;
            }
            let indent = lines[i].len() - lines[i].trim_start().len();
            let closer = format!("{}}}", " ".repeat(indent));
            keep[i] = false;
            let mut j = i + 1;
            // spec: gate-sdk/SPEC.md §Fail-closed contract — the item's head line decides its
            // extent: one that closes on `;` with its braces balanced is the whole item, and any
            // other opens a body ending at the closer
            let single = lines.get(j).is_some_and(|h| {
                h.trim_end().ends_with(';')
                    && h.matches('{').count() == h.matches('}').count()
            });
            while j < lines.len() {
                keep[j] = false;
                if single || lines[j] == closer {
                    break;
                }
                j += 1;
            }
            i = j + 1;
        }
        lines
            .iter()
            .zip(keep)
            .map(|(l, k)| if k { *l } else { "" })
            .collect::<Vec<&str>>()
            .join("\n")
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the tracker is asserted rather than trusted:
    // a gated `mod` with no brace, a gated braced item, and shipped code on the far side of both
    #[test]
    fn the_shipped_scope_drops_a_cfg_test_item_and_keeps_what_follows() {
        let src = "#[cfg(test)]\nmod usage_tests;\nfn shipped() {}\n#[cfg(test)]\nmod tests {\n    fn hidden() {}\n}\nfn also_shipped() {}\n";
        let out = shipped_scope(src);
        assert!(!out.contains("usage_tests"), "a gated `mod x;` survived: {}", out);
        assert!(!out.contains("hidden"), "a gated `mod tests` body survived: {}", out);
        assert!(out.contains("fn shipped()"), "shipped code between two gates was dropped: {}", out);
        assert!(out.contains("also_shipped"), "shipped code after a gated body was dropped: {}", out);
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the routing half, in the roster shape
    // §check-reads-couples' unit test B uses for filesystem walks; that section owns the
    // corpus this scans and the one exception class it declares
    #[test]
    fn no_module_outside_proc_constructs_a_subprocess_itself() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules");
        assert!(!files.is_empty(), "no module found to scan");
        let root = std::fs::read_to_string(src.join("main.rs")).expect("cannot read main.rs");
        // spec: gate-sdk/SPEC.md §Fail-closed contract — a module `main.rs` declares under
        // `#[cfg(test)]` is test-only in whole and carries no file-level marker saying so, so
        // the declaration is the roster rather than a second list here
        let test_only: Vec<String> = root
            .lines()
            .collect::<Vec<&str>>()
            .windows(2)
            .filter(|w| w[0].trim() == "#[cfg(test)]")
            .filter_map(|w| {
                w[1].trim()
                    .strip_prefix("mod ")
                    .and_then(|m| m.strip_suffix(';'))
                    .map(|m| format!("{}.rs", m))
            })
            .collect();
        let mut offenders: Vec<String> = Vec::new();
        for f in &files {
            let leaf = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if leaf == "proc.rs" || test_only.contains(&leaf) {
                continue;
            }
            let text = std::fs::read_to_string(f)
                .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            // spec: gate-sdk/SPEC.md §Fail-closed contract — the roster is the *code*
            // spellings a construction needs, never the bare word: a gate's own remedy text
            // may name `core.sshCommand`, and a detector that fires on prose gets muted
            let shipped = shipped_scope(&text);
            let lines: Vec<&str> = shipped.lines().collect();
            for (n, line) in lines.iter().enumerate() {
                // spec: gate-sdk/SPEC.md §Fail-closed contract — an import names the type and
                // constructs nothing, so `use …::CommandExt` is not a spawn site
                if line.trim_start().starts_with("use ") {
                    continue;
                }
                if !["Command::", "process::Command"].iter().any(|sp| line.contains(sp)) {
                    continue;
                }
                // spec: gate-sdk/SPEC.md §Fail-closed contract — the declared exception class,
                // on the tree's own valve convention: a named cause above the site, so the next
                // reader meets a decision rather than an oversight
                let window = &lines[n.saturating_sub(4)..n];
                if window.iter().any(|l| l.contains("spawn-funnel-exempt:")) {
                    continue;
                }
                offenders.push(format!("{}:{}", f.display(), n + 1));
            }
        }
        assert!(
            offenders.is_empty(),
            "a shipped module builds its own subprocess ({:?}) — `Ok` from `Command::output()` \
             means the spawn succeeded, never that the child did, so reading stdout there \
             reproduces the captured-emptiness false-green, and it goes around the Windows \
             resolution `proc::run*` applies. Route it through proc::run, widen proc.rs if the \
             call needs something proc::run does not carry, or declare the shape it cannot with \
             a `spawn-funnel-exempt:` cause above the site",
            offenders
        );
    }

    // spec: gate-sdk/SPEC.md §run-gates — the private temp dir is made mode 700 and reused while it
    // stays private, and a name owned by another user, open to others, or a link is never used
    #[cfg(unix)]
    #[test]
    fn the_private_temp_dir_refuses_a_name_it_does_not_own_privately() {
        use std::os::unix::fs::PermissionsExt;
        let sys = crate::scratch::temp(format!("checkwright-private-dir.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&sys);
        std::fs::create_dir_all(&sys).unwrap();
        let me = super::owner();
        let made = super::private_dir(&sys, me).expect("a fresh name is made and used");
        assert_eq!(std::fs::metadata(&made).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(super::private_dir(&sys, me).as_ref(), Ok(&made), "a private dir of ours is reused");
        let foreign = super::private_dir(&sys, me + 1).expect_err("another user's name is used");
        assert!(foreign.contains("is owned by uid"), "{}", foreign);
        std::fs::set_permissions(&made, std::fs::Permissions::from_mode(0o755)).unwrap();
        let open = super::private_dir(&sys, me).expect_err("an open dir is used");
        assert!(open.contains("open to group or other"), "{}", open);
        std::fs::remove_dir(&made).unwrap();
        let elsewhere = sys.join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &made).unwrap();
        let link = super::private_dir(&sys, me).expect_err("a link is followed");
        assert!(link.contains("is not a directory"), "{}", link);
        assert!(crate::walk::list_dir(&elsewhere).unwrap().is_empty(), "the link's target was written");
        let _ = std::fs::remove_dir_all(&sys);
    }

    // spec: gate-sdk/SPEC.md §run-gates — the first use sweeps the private dir, and a name refused as
    // not private is swept of nothing
    #[test]
    fn the_first_use_of_the_private_temp_dir_sweeps_it() {
        let sys = crate::scratch::temp(format!("checkwright-swept-dir.{}", std::process::id()));
        std::fs::create_dir_all(&sys).unwrap();
        let now = std::time::SystemTime::now() + std::time::Duration::from_secs(7200);
        let patience = std::time::Duration::from_secs(60);
        let dir = super::swept_private_dir(&sys, now, patience).expect("a fresh name is made and used");
        let left = dir.join("checkwright-merged.2000000000.0");
        std::fs::write(&left, "").unwrap();
        assert_eq!(super::swept_private_dir(&sys, now, patience).as_ref(), Ok(&dir));
        assert!(!left.exists(), "a dead process's capture stands");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::write(&left, "").unwrap();
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            super::swept_private_dir(&sys, now, patience).expect_err("an open dir is used");
            assert!(left.exists(), "a directory that is not private was swept");
        }
    }

    // spec: gate-sdk/SPEC.md §run-gates — the temp-dir roster: shipped code reads the system temp
    // dir through `temp_base` alone, but for the sites installer/SPEC.md keeps on the platform's
    // temp dir by name, §The consumer smoke's two and §demo's scratch base
    #[test]
    fn no_shipped_module_reads_the_system_temp_dir_outside_its_declared_sites() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules");
        assert!(!files.is_empty(), "no module found to scan");
        let declared = [
            ("proc.rs", 1),
            ("emit/installer_smoke/roster.rs", 1),
            ("emit/installer_smoke/masked.rs", 1),
            ("installer/demo.rs", 1),
            ("guard/list.rs", 1),
            ("guard/plain.rs", 1),
        ];
        let spelling = concat!("env::", "temp_dir");
        let mut found: Vec<(String, usize)> = Vec::new();
        for f in &files {
            let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            if text.lines().any(|l| l.trim() == "#![cfg(test)]") || f.ends_with("usage_tests.rs") {
                continue;
            }
            let n = shipped_scope(&text).matches(spelling).count();
            if n > 0 {
                let rel = f.strip_prefix(&src).expect("under src").display().to_string().replace('\\', "/");
                found.push((rel, n));
            }
        }
        found.sort();
        let mut want: Vec<(String, usize)> = declared.iter().map(|(p, n)| (p.to_string(), *n)).collect();
        want.sort();
        assert_eq!(
            found, want,
            "a shipped module reads the system temp dir itself — a capture or sandbox there escapes \
             the run scratch a runner holds and the private TMPDIR/TMP a member is handed. Take \
             proc::temp_base(), or state in the owning SPEC why the system temp dir is correct and \
             add the site here"
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the working-directory pin beside the spawn
    // roster, on its window and valve convention and with the opposite scope rule: test scope is
    // kept, because a test is the writer it exists to catch
    #[test]
    fn no_crate_source_writes_the_working_directory_in_process() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules");
        assert!(!files.is_empty(), "no module found to scan");
        let spelling = concat!("set_current_dir", "(");
        let mut offenders: Vec<String> = Vec::new();
        let mut valved: Vec<String> = Vec::new();
        for f in &files {
            let text = std::fs::read_to_string(f)
                .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            let lines: Vec<&str> = text.lines().collect();
            for (n, line) in lines.iter().enumerate() {
                if !line.contains(spelling) {
                    continue;
                }
                let site = format!("{}:{}", f.display(), n + 1);
                let window = &lines[n.saturating_sub(4)..n];
                if window.iter().any(|l| l.contains("cwd-write-exempt:")) {
                    valved.push(site);
                } else {
                    offenders.push(site);
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "crate source changes the process's own working directory ({:?}) — every relative \
             path a sibling test on another thread resolves reads it, and no guard can cover a \
             reader that does not know it reads it. Set the directory on the spawn \
             (proc::run_merged_in's cwd), or declare a site no test reaches with a \
             `cwd-write-exempt:` cause above it",
            offenders
        );
        // spec: gate-sdk/SPEC.md §Fail-closed contract — the red runs in both directions, so a valve
        // left behind by a deleted site moves with it rather than outliving it
        assert_eq!(
            valved.len(),
            3,
            "the valved working-directory writes are {:?}, not the `pack()`, `--hook` and \
             `tree_terms::enter_root` sites — a valve \
             removed or added moves this count with it",
            valved
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the own-path pin on the same roster shape,
    // test scope kept: the code spelling is absent from every crate source but this one
    #[test]
    fn no_crate_source_outside_proc_reads_its_own_path_itself() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules");
        assert!(!files.is_empty(), "no module found to scan");
        let spelling = concat!("current_exe", "(");
        let mut offenders: Vec<String> = Vec::new();
        for f in &files {
            if f.file_name().is_some_and(|n| n == "proc.rs") {
                continue;
            }
            let text = std::fs::read_to_string(f)
                .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            for (n, line) in text.lines().enumerate() {
                if line.contains(spelling) {
                    offenders.push(format!("{}:{}", f.display(), n + 1));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "crate source reads the process's own path itself ({:?}) — once the binary's file is \
             replaced under a running process, Linux answers with a name marked deleted, which \
             names no file to spawn or copy. Take proc::self_image for a child or a copy made \
             while this process runs, proc::self_path for a path handed to a process that \
             outlives it or read for its directories",
            offenders
        );
    }

    // spec: gate-sdk/SPEC.md §Fail-closed contract — the image is the start name while that is a
    // file and the process's image link once it is not; the start name loses the kernel's mark
    // only where the marked name is no file
    #[test]
    fn a_replaced_binary_resolves_to_its_image_link_and_its_unmarked_name() {
        let d = crate::scratch::temp(format!("checkwright-self-path.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let (there, link) = (d.join("bin"), d.join("link"));
        std::fs::write(&there, "new").expect("the replacing file");
        std::fs::write(&link, "old").expect("the image link");
        let marked = d.join(format!("bin{}", UNLINKED_MARK));
        let kept = image(there.clone(), &link);
        let replaced = image(marked.clone(), &link);
        let no_link = image(marked.clone(), &d.join("absent"));
        let named = started_from(marked.clone());
        std::fs::write(&marked, "a file of that very name").expect("a marked name");
        let literal = started_from(marked.clone());
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(kept, there);
        assert_eq!(replaced, link);
        assert_eq!(no_link, there);
        assert_eq!(named, there);
        assert_eq!(literal, marked);
    }

    // spec: gate-sdk/SPEC.md §check-crate-arms — a host whose system, home and XDG git files all set
    // core.hooksPath reaches no child a test spawns, while a caller naming its own global file is read
    #[test]
    fn a_tests_git_child_reads_no_hostile_host_config_and_a_callers_own_global_wins() {
        let d = crate::scratch::temp(format!("checkwright-hostile-git.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("home/.config/git")).expect("scratch");
        let hostile = |file: &str, value: &str| {
            std::fs::write(d.join(file), format!("[core]\n\thooksPath = {}\n", value)).expect("a hostile file");
            walk::child(&d, file).display().to_string()
        };
        let system = hostile("system.config", "/hostile-system");
        let global = hostile("global.config", "/hostile-global");
        hostile("home/.gitconfig", "/hostile-home");
        hostile("home/.config/git/config", "/hostile-xdg");
        let mut env = vec![
            ("HOME".to_string(), walk::child(&d, "home").display().to_string()),
            ("XDG_CONFIG_HOME".to_string(), walk::child(&d, "home/.config").display().to_string()),
        ];
        if !cfg!(windows) {
            env.push(("GIT_CONFIG_SYSTEM".to_string(), system));
        }
        let args = ["config", "--show-scope", "--get-all", "core.hooksPath"];
        let read = |env: &[(String, String)]| {
            let got = run_with_env_in(&GIT, &args, env, Some(&d)).expect("git runs");
            String::from_utf8_lossy(&got.stdout).into_owned()
        };
        let pinned = read(&env);
        env.push(("GIT_CONFIG_GLOBAL".to_string(), global));
        let named = read(&env);
        let _ = std::fs::remove_dir_all(&d);
        let host: Vec<&str> =
            pinned.lines().filter(|l| l.starts_with("system\t") || l.starts_with("global\t")).collect();
        assert!(host.is_empty(), "a test's git child read host config: {:?}", host);
        assert!(named.lines().any(|l| l == "global\t/hostile-global"), "the caller's own global file went unread: {:?}", named);
    }

    // spec: gate-sdk/SPEC.md §check-crate-arms — an integration test starts its children through
    // the shared module that pins them; the scan is a floor, and a spawn through an alias evades it
    #[test]
    fn no_integration_test_builds_a_child_outside_the_shared_module() {
        let _knobs = crate::knobenv::lock();
        let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
        let shared = tests.join("common");
        let files = walk::find_files(&tests, &["rs"]).expect("cannot enumerate the integration tests");
        assert!(files.iter().any(|f| f.starts_with(&shared)), "the shared spawn module is gone");
        let offenders: Vec<String> = files
            .iter()
            .filter(|f| !f.starts_with(&shared))
            .filter(|f| {
                std::fs::read_to_string(f)
                    .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e))
                    .contains("Command::new")
            })
            .map(|f| f.display().to_string())
            .collect();
        assert!(offenders.is_empty(), "an integration test spawns outside tests/common: {:?}", offenders);
    }

    // spec: gate-sdk/SPEC.md §check-crate-arms — a test makes a per-run temp path only through the
    // shared scratch guard; the scan is a floor, and a fixed name, which cannot accumulate, passes it
    #[test]
    fn no_test_builds_a_temp_path_by_hand() {
        let _knobs = crate::knobenv::lock();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let (guard, shared) = (root.join("src").join("scratch.rs"), root.join("tests").join("common"));
        let needles = [concat!("temp_dir", "().join("), concat!("temp_dir", "(),&format!(")];
        let mut offenders: Vec<String> = Vec::new();
        for dir in ["src", "tests"] {
            for f in walk::find_files(&root.join(dir), &["rs"]).expect("cannot enumerate the crate sources") {
                if f == guard || f.starts_with(&shared) {
                    continue;
                }
                let text: String = std::fs::read_to_string(&f)
                    .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e))
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                if needles.iter().any(|n| text.contains(n)) {
                    offenders.push(f.display().to_string());
                }
            }
        }
        assert!(offenders.is_empty(), "a test builds a temp path the scratch guard does not remove: {:?}", offenders);
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — a member writing scratch registers nothing
    // outside the scratch base; a linked worktree fails this, but for the guard cases' own fixture. The
    // scan is a floor, never a proof: one added through a variable or through `bash -c` evades it.
    #[test]
    fn no_crate_source_adds_a_linked_worktree() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules");
        assert!(!files.is_empty(), "no module found to scan");
        let needle = "\"worktree\"";
        let mut offenders: Vec<String> = Vec::new();
        for f in files.iter().filter(|f| !f.ends_with("emit/run_guard_tests.rs")) {
            let text = std::fs::read_to_string(f)
                .unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            let mut start = 0;
            while let Some(rel) = text[start..].find(needle) {
                let at = start + rel;
                let after = at + needle.len();
                let rest = text[after..].trim_start_matches(|c: char| c.is_whitespace() || c == ',');
                if rest.starts_with("\"add\"") {
                    let line = text[..at].matches('\n').count() + 1;
                    offenders.push(format!("{}:{}", f.display(), line));
                }
                start = after;
            }
        }
        assert!(
            offenders.is_empty(),
            "crate source adds a linked worktree ({:?}) — a linked worktree registers itself in \
             the host's .git/worktrees/, and Rust runs no destructor on a signal, so a killed run \
             leaves that registration behind. Take the shared local clone shape §upgrade-smoke's \
             ref_binary_tree uses instead",
            offenders
        );
    }
}
