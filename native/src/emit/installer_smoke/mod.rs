// spec: installer/SPEC.md §The consumer smoke — the installer's consumer smoke as an `Arm::Run`
// member: 0 clean, 1 a finding about the payload or the tree it wrote, 2 a usage error, 3 a harness
// precondition, which an emitting arm collapses
use crate::programs::Program;
use crate::proc;
use std::collections::BTreeMap;

mod absent;
mod artifact;
mod carry;
mod companion;
mod consumer;
mod doctrine_only;
mod doctrine_reference;
mod hand_vendored;
mod impact;
mod layout;
mod lines;
mod masked;
mod moves;
mod new_gate;
mod personal;
mod profiles;
mod queue_seed;
mod report;
mod roster;
mod seed_residue;
mod source_tree;
mod staging;
mod untracked;
mod upgrade;
mod user;

// spec: gate-sdk/SPEC.md §The non-gate arm — the declared names; the scratch base, the artifact
// hand-off and the tarball hand-out are read undeclared, no static kit owning their prefix
pub const KNOBS: &[&str] = &[
    "GATE_SDK_KIT_DIRS",
    "GATE_SDK_MSG_PATTERN_FILES",
    "GATE_SDK_MSG_PATTERN_FILES_LOCAL",
    "GATE_SDK_NATIVE_BIN",
    "GATE_SDK_NATIVE_CRATE",
    "GATE_SDK_NATIVE_TARGETS_FILE",
    "GATE_SDK_WORKFLOW_DIR",
    "LIFECYCLE_KIT_ROSTER_BASENAME",
];

const NAME: &str = "installer-smoke";
const VERDICT: &str = "INSTALLER-SMOKE";
const USAGE: &str = "usage: --installer-smoke [--part <k>/<n>]";

// spec: installer/SPEC.md §The consumer smoke — the three exit classes as a type, so a finding about
// the payload cannot be raised on a precondition's spelling or the reverse
pub(super) enum Outcome {
    Fail(String),
    Refuse(String),
}

type Step = Result<(), Outcome>;

fn fail(why: impl Into<String>) -> Outcome {
    Outcome::Fail(why.into())
}

fn refuse(why: impl Into<String>) -> Outcome {
    Outcome::Refuse(why.into())
}

fn say(line: &str) {
    println!("  {}", line);
}

// spec: installer/SPEC.md §The consumer smoke — a failing child's whole account goes to stderr
// before the verdict that cites it
fn show(out: &str) {
    eprintln!("{}", out);
}

// spec: installer/SPEC.md §The consumer smoke — the entry point an arm drives: the npm-installed
// package, through its `.bin` entry on a unix host, or an extracted package; each is driven through
// the host's bootstrap
#[derive(Clone)]
pub(super) enum Entry {
    Installed { bin: String, package: String },
    Extracted(String),
}

impl Default for Entry {
    fn default() -> Self {
        Entry::Extracted(String::new())
    }
}

impl Entry {
    // spec: installer/SPEC.md §The consumer smoke — the host bootstrap's script inside the package
    // the entry names
    pub(super) fn bootstrap(&self) -> String {
        let package = match self {
            Entry::Installed { package, .. } => package,
            Entry::Extracted(package) => package,
        };
        format!("{}/{}", package, consumer::BOOTSTRAP)
    }
}

// spec: installer/SPEC.md §The consumer smoke — what the arms hand each other, in run order; the
// arms run in sequence, so each reads what an earlier one wrote
#[derive(Default)]
pub(super) struct Run {
    root: String,
    scratch: String,
    host: String,
    bin_name: String,
    handed: Option<String>,
    steer: Option<String>,
    roster_file: String,
    pack_artifacts: String,
    version: String,
    tarball: String,
    plant: Option<String>,
    pkg_root: String,
    cw: String,
    entry: Entry,
    run_path: Option<String>,
    payload_kits: Vec<String>,
    profiles: Vec<String>,
    order: Vec<(String, String)>,
    profile_min: String,
    registry: BTreeMap<String, Vec<String>>,
    owes_bash: BTreeMap<String, bool>,
    value_red: Vec<String>,
    seeded: Vec<String>,
    dl_package: String,
    up_version: String,
    up2_version: String,
    up: String,
    up2: String,
    latest: String,
}

impl Drop for Run {
    fn drop(&mut self) {
        if let Some(p) = self.plant.take() {
            let _ = std::fs::remove_file(p);
        }
        if !self.scratch.is_empty() {
            let _ = std::fs::remove_dir_all(&self.scratch);
        }
    }
}

pub fn run(args: &[String]) -> i32 {
    let part = match roster::part_arg(args) {
        Ok(p) => p,
        Err(why) => {
            eprintln!("{}: {}; {}", NAME, why, USAGE);
            return crate::exit::USAGE;
        }
    };
    let mut state = Run::default();
    match smoke(&mut state, part) {
        Ok(()) => {
            let summary = match part {
                None => profiles::summary(&state),
                Some(k) => roster::part_summary(k),
            };
            println!("{} ({})", roster::MARKER, summary);
            0
        }
        Err(Outcome::Fail(why)) => {
            println!("{}: FAIL — {}", VERDICT, why);
            1
        }
        Err(Outcome::Refuse(why)) => {
            eprintln!("{}: {}", VERDICT, why);
            crate::exit::TOOL
        }
    }
}

// spec: installer/SPEC.md §The consumer smoke — the roster is declared first, from the table the
// headers are printed from, then the preflight, then each arm under its header in table order
fn smoke(state: &mut Run, part: Option<u8>) -> Step {
    roster::declare(part);
    roster::preflight(state)?;
    for row in roster::ARMS.iter().filter(|r| roster::runs(r, part)) {
        println!("{}", roster::header(row, state));
        (row.arm)(state)?;
    }
    Ok(())
}

// spec: installer/SPEC.md §The consumer smoke — the scratch upstream the install arm made, which
// every scrubbed spawn names as the update check's upstream
static UPSTREAM: std::sync::OnceLock<String> = std::sync::OnceLock::new();

const UPSTREAM_KNOB: &str = "GATE_SDK_UPDATE_UPSTREAM";

// spec: installer/SPEC.md §The consumer smoke — the file every scrubbed spawn names as git's global
// configuration, made in the scratch base before the first arm
static GIT_GLOBAL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

const GIT_GLOBAL_FILE: &str = "git-global.config";

// spec: installer/SPEC.md §The consumer smoke — the line endings every leg checks out with, and
// nothing else
const GIT_GLOBAL_BODY: &str = "[core]\n\tautocrlf = false\n";

// spec: installer/SPEC.md §The consumer smoke — the smoke's own global file, and no system file off
// native Windows
fn git_isolation(global: &str) -> Vec<(String, String)> {
    let mut out = vec![("GIT_CONFIG_GLOBAL".to_string(), global.to_string())];
    if !cfg!(windows) {
        out.push(("GIT_CONFIG_NOSYSTEM".to_string(), "1".to_string()));
    }
    out
}

fn with_run_wide(set: &[(String, String)]) -> Vec<(String, String)> {
    run_wide(GIT_GLOBAL.get().map(String::as_str), UPSTREAM.get().map(String::as_str), set)
}

// spec: installer/SPEC.md §The consumer smoke — the run-wide values first, so an arm's own value for
// the same name still wins
fn run_wide(global: Option<&str>, upstream: Option<&str>, set: &[(String, String)]) -> Vec<(String, String)> {
    global
        .map(git_isolation)
        .unwrap_or_default()
        .into_iter()
        .chain(upstream.map(|u| (UPSTREAM_KNOB.to_string(), u.to_string())))
        .chain(set.iter().cloned())
        .collect()
}

// spec: installer/SPEC.md §The consumer smoke — a spawn into a scratch consumer, an extracted
// package or a throwaway copy of either runs under the invoking environment less every name a
// static kit's prefix owns, plus the scratch upstream and the values the arm sets for that call
fn in_consumer(
    program: &Program,
    args: &[&str],
    set: &[(String, String)],
    cwd: &str,
) -> Result<proc::Completed, Outcome> {
    in_consumer_fed(program, args, set, cwd, b"")
}

fn in_consumer_fed(
    program: &Program,
    args: &[&str],
    set: &[(String, String)],
    cwd: &str,
    input: &[u8],
) -> Result<proc::Completed, Outcome> {
    let knobs = crate::knobs::inherited_under_static_prefixes();
    let unset: Vec<&str> = knobs.iter().map(String::as_str).collect();
    let set = with_run_wide(set);
    let child = proc::ChildEnv {
        set: &set,
        unset: &unset,
        cwd: Some(std::path::Path::new(cwd)),
    };
    proc::run_with_stdin_in(program, args, input, &child).map_err(refuse)
}

// spec: installer/SPEC.md §The consumer smoke — the same scrub with both streams merged, the capture
// every verb's verdict is read from
fn merged_in(program: &Program, args: &[&str], set: &[(String, String)], cwd: &str) -> Result<proc::Merged, Outcome> {
    let knobs = crate::knobs::inherited_under_static_prefixes();
    let unset: Vec<&str> = knobs.iter().map(String::as_str).collect();
    proc::run_merged_scrubbed(program, args, &with_run_wide(set), std::path::Path::new(cwd), &unset).map_err(refuse)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §The consumer smoke — the arm takes no operand, so any word is a
    // refusal rather than a mode the caller believes it selected
    #[test]
    fn the_arm_takes_no_operand() {
        assert_eq!(run(&["--keep".to_string()]), 2);
    }

    // spec: installer/SPEC.md §The consumer smoke — a scratch write the harness cannot make is a
    // precondition at exit 3, never a finding about the payload at exit 1
    #[test]
    fn a_scratch_dir_it_cannot_create_is_a_refusal() {
        let dir = crate::scratch::temp(format!("smoke-mkdir-{}", std::process::id()));
        std::fs::write(&dir, "a file, not a directory").unwrap();
        let under = crate::walk::child(&dir, "child").to_string_lossy().to_string();
        let got = consumer::mkdir(&under);
        let _ = std::fs::remove_file(&dir);
        assert!(matches!(got, Err(Outcome::Refuse(_))), "a failed scratch mkdir was not a refusal");
    }

    // spec: installer/SPEC.md §The consumer smoke — the scrub is the static tables' prefix set,
    // never a list: a name under every static kit's prefix is stripped, and a name under none,
    // the smoke's own undeclared ones included, reaches the child
    #[test]
    fn the_scrub_strips_every_static_prefix_and_nothing_else() {
        let guard = crate::knobenv::lock();
        let planted: Vec<String> = crate::knobs::STATIC_KITS
            .iter()
            .map(|k| format!("{}SCRUB_PROBE", k.prefix()))
            .collect();
        for p in &planted {
            guard.set(p, "redirected");
        }
        guard.set("INSTALLER_SMOKE_SCRUB_PROBE", "kept");
        let got = crate::knobs::inherited_under_static_prefixes();
        for p in &planted {
            guard.remove(p);
        }
        guard.remove("INSTALLER_SMOKE_SCRUB_PROBE");
        for p in &planted {
            assert!(got.contains(p), "{} reached a scratch consumer's child", p);
        }
        assert!(
            !got.iter().any(|n| n == "INSTALLER_SMOKE_SCRUB_PROBE"),
            "a name under no static kit's prefix was scrubbed"
        );
    }

    // spec: installer/SPEC.md §The consumer smoke — the scrub reaches the child itself, on both
    // capture faces: an exported kit knob is absent from a scratch consumer's environment and an
    // arm's own value is present
    #[cfg(unix)]
    #[test]
    fn a_scratch_consumers_child_meets_no_exported_kit_knob() {
        let guard = crate::knobenv::lock();
        guard.set("EVIDENCE_KIT_MANIFEST_FILE", ".tmp/no-such-manifest.md");
        let dir = std::env::temp_dir().display().to_string();
        let probe = ["-c", "printf '%s|%s' \"${EVIDENCE_KIT_MANIFEST_FILE-unset}\" \"$DEMO_TMP_DIR\""];
        let set = [("DEMO_TMP_DIR".to_string(), "set".to_string())];
        let split = in_consumer(&crate::programs::SH, &probe, &set, &dir);
        let joined = merged_in(&crate::programs::SH, &probe, &set, &dir);
        guard.remove("EVIDENCE_KIT_MANIFEST_FILE");
        let Ok(done) = split else { panic!("the scrubbed spawn did not run") };
        assert_eq!(text(done.stdout().unwrap_or_default()), "unset|set");
        let Ok(done) = joined else { panic!("the scrubbed merged spawn did not run") };
        assert_eq!(text(done.output()), "unset|set");
    }

    // spec: installer/SPEC.md §The consumer smoke — the isolation and the upstream precede the arm's
    // own values, so an arm's value for the same name wins
    #[test]
    fn the_run_wide_values_precede_the_arms_own() {
        let arm = [("GIT_CONFIG_GLOBAL".to_string(), "arm".to_string())];
        let got = run_wide(Some("empty"), Some("up"), &arm);
        assert_eq!(got.first(), Some(&("GIT_CONFIG_GLOBAL".to_string(), "empty".to_string())));
        assert_eq!(got.last(), arm.last());
        assert!(got.contains(&(UPSTREAM_KNOB.to_string(), "up".to_string())));
        assert_eq!(
            got.contains(&("GIT_CONFIG_NOSYSTEM".to_string(), "1".to_string())),
            !cfg!(windows),
            "the system file is dropped exactly off native Windows"
        );
        assert_eq!(run_wide(None, None, &arm), arm.to_vec());
    }

    // spec: installer/SPEC.md §The consumer smoke — a child's reading of one key, under the smoke's
    // own global file where `isolated`, with any inherited isolation dropped first
    fn read_key(dir: &std::path::Path, key: &str, base: &[(String, String)], isolated: bool) -> String {
        let global = dir.join(GIT_GLOBAL_FILE);
        std::fs::write(&global, GIT_GLOBAL_BODY).expect("cannot write the smoke's global file");
        let set = if isolated { run_wide(Some(&global.display().to_string()), None, base) } else { base.to_vec() };
        let inherited = ["GIT_CONFIG_GLOBAL", "GIT_CONFIG_NOSYSTEM"];
        let child = proc::ChildEnv { set: &set, unset: &inherited, cwd: Some(dir) };
        let done = proc::run_with_stdin_in(&crate::programs::GIT, &["config", "--get", key], b"", &child)
            .expect("git did not spawn");
        done.stdout().map(|o| text(o).trim().to_string()).unwrap_or_default()
    }

    // spec: installer/SPEC.md §The consumer smoke — a scratch consumer's git reads no host global
    // file: a key the home's file sets reaches a bare child and not an isolated one
    #[cfg(unix)]
    #[test]
    fn a_scratch_consumers_git_reads_no_host_global_file() {
        let home = crate::scratch::temp(format!("cw-smoke-git-global-{}", std::process::id()));
        std::fs::remove_dir_all(&home).ok();
        std::fs::create_dir_all(&home).expect("cannot make the scratch home");
        std::fs::write(home.join(".gitconfig"), "[smokeprobe]\n\tplanted = yes\n").expect("cannot write the home's file");
        let h = home.display().to_string();
        let base = [("HOME".to_string(), h.clone()), ("XDG_CONFIG_HOME".to_string(), h)];
        let bare = read_key(&home, "smokeprobe.planted", &base, false);
        let isolated = read_key(&home, "smokeprobe.planted", &base, true);
        std::fs::remove_dir_all(&home).ok();
        assert_eq!(bare, "yes", "the control child did not read the home's file, so the probe proves nothing");
        assert_eq!(isolated, "", "an isolated child read the home's global file");
    }

    // spec: installer/SPEC.md §The consumer smoke — an isolated child checks out with LF line endings
    // on every host, Git for Windows' system `core.autocrlf` included
    #[test]
    fn an_isolated_child_reads_autocrlf_false() {
        let dir = crate::scratch::temp(format!("cw-smoke-autocrlf-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        let got = read_key(&dir, "core.autocrlf", &[], true);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(got, "false");
    }
}
