// spec: delegation-kit/SPEC.md §The foreign-vendor run — one read-only audit or mechanical sweep on
// a consumer's foreign adapter, in a scratch clone of one commit, `HEAD` by default: 0 OK, 1 REFUSED, 2 FAILED;
// a resumable adapter's `OK` opens a session `--foreign-resume` continues and closes.
use crate::exit::{self, Fault};
use crate::hook::verdict::{self, KeyedConfig};
use crate::proc::{self, ChildEnv, Ran, Redirect, Waited};
use crate::programs::{self, Program};
use crate::walk;
use super::outbound_scan;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub const KNOBS: &[&str] = &[
    "DELEGATION_KIT_FOREIGN_ADAPTERS",
    "DELEGATION_KIT_FOREIGN_RESUME",
    "DELEGATION_KIT_FOREIGN_SANDBOX",
    "DELEGATION_KIT_FOREIGN_SESSION_MARKER",
    "DELEGATION_KIT_FOREIGN_HARNESS",
    "DELEGATION_KIT_FOREIGN_TIER_MODEL",
    "DELEGATION_KIT_TIER_CLASSES",
    "DELEGATION_KIT_FOREIGN_TIMEOUT",
    "DELEGATION_KIT_FOREIGN_KILL_GRACE",
    "DELEGATION_KIT_FOREIGN_EMPTY_AUDIT",
    "DELEGATION_KIT_FOREIGN_USAGE",
    "DELEGATION_KIT_FOREIGN_USAGE_CMD",
    "DELEGATION_KIT_FOREIGN_SPEND_CMD",
    "DELEGATION_KIT_FOREIGN_POST_TURN_CMD",
    "DELEGATION_KIT_FOREIGN_OUTBOUND_CMD",
    "DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS",
    "DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS",
    "DELEGATION_KIT_FOREIGN_OUTBOUND_REFS",
    "DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB",
    "DELEGATION_KIT_FOREIGN_PAUSE_PCT",
    "DELEGATION_KIT_FOREIGN_PAUSE_PCT_LONG",
    "DELEGATION_KIT_STALE_AGE",
    "GATE_SDK_TMP_DIR",
];

const USAGE: &str = "usage: --foreign-run <adapter> <prompt-file> [--mode audit|sweep] [--class <class>] [--sandbox <policy>] [--key <key>] [--commit <rev>] [--workspace <dir>] [--]\n       --foreign-run <adapter> --budget\n       --foreign-run --preflight\n  runs one unit on the adapter DELEGATION_KIT_FOREIGN_ADAPTERS configures, in a scratch clone of committed HEAD, or of the commit an audit names with --commit; the key names the run's directory and defaults to the prompt file's stem. An adapter DELEGATION_KIT_FOREIGN_HARNESS names requires --class, a class of DELEGATION_KIT_TIER_CLASSES, and runs the model and effort its harness binds to it. An adapter whose form carries @SANDBOX@ runs the word DELEGATION_KIT_FOREIGN_SANDBOX binds to the --sandbox policy, the mode word where none is named; any other adapter refuses a named policy. With --workspace it runs an audit in that plain directory, read-only and one-shot, and lists what it sent in sent.txt, named by the line's sent=; where DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS or _PATTERNS names a list for the adapter, a hit in the prompt, a file or a path refuses the send and is recorded in outbound.txt. With --commit the adapter's program is an absolute path, or a name an absolute PATH entry supplies first, since a relative one would be the named commit's own file. With --budget it prints the adapter's keyed budget verdict and spawns no adapter. With --preflight it names each configured program word that does not resolve and spawns nothing";

const RESUME_USAGE: &str = "usage: --foreign-resume <key> <prompt-file> [--]\n       --foreign-resume <key> --close\n  runs the next turn of the session a resumable adapter opened under the key, or ends it";

const PROMPT_TOKEN: &str = "@PROMPT_FILE@";

pub const SESSION_TOKEN: &str = "@SESSION_ID@";

pub const MODEL_TOKEN: &str = "@MODEL@";

const EFFORT_TOKEN: &str = "@EFFORT@";

pub const SANDBOX_TOKEN: &str = "@SANDBOX@";

const RUN_DIR_TOKEN: &str = "@RUN_DIR@";

const KEY_TOKEN: &str = "@KEY@";

const WORKSPACE_TOKEN: &str = "@WORKSPACE@";
const EMPTY_REPORT: &str = "the report is empty";

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the usage fields, in line order; the last
// is the cost, every other a count
const SPEND_FIELDS: [&str; 5] = ["tokens_in", "tokens_out", "tokens_cached", "tokens_cache_write", "cost"];

// spec: delegation-kit/SPEC.md §Layout and configuration — the two tokens only a class-taking
// adapter's forms may carry
pub const CLASS_TOKENS: &[&str] = &[MODEL_TOKEN, EFFORT_TOKEN];

#[derive(Debug, PartialEq)]
struct Args {
    adapter: String,
    prompt: String,
    sweep: bool,
    class: Option<String>,
    sandbox: Option<String>,
    key: String,
    workspace: Option<String>,
    commit: Option<String>,
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the key is one path component, so the
// run's directory stays under the scratch dir's `foreign/`
fn one_component(arm: &str, key: &str) -> Result<(), String> {
    if key.is_empty() || key == "." || key == ".." || key.contains(['/', '\\']) {
        return Err(format!("{}: the key '{}' is not one path component", arm, key));
    }
    Ok(())
}

fn run_dir(cfg: &Config, key: &str) -> PathBuf {
    walk::child(&walk::child(Path::new(&cfg.base), "foreign"), key)
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — a dash-led token naming no option is a refusal,
// and `--` ends option processing
#[derive(Debug, PartialEq)]
enum Form {
    Run(Args),
    Budget(String),
    Preflight,
}

fn parse(args: &[String]) -> Result<Form, String> {
    let mut rest: Vec<&str> = Vec::new();
    let mut sweep = false;
    let mut mode = false;
    let mut budget = false;
    let mut preflight = false;
    let mut key: Option<String> = None;
    let mut class: Option<String> = None;
    let mut sandbox: Option<String> = None;
    let mut workspace: Option<String> = None;
    let mut commit: Option<String> = None;
    let mut literal = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if literal {
            rest.push(a);
        } else if a == "--" {
            literal = true;
        } else if a == "--class" {
            let c = args.get(i + 1).ok_or("foreign-run: --class needs a class")?;
            class = Some(c.clone());
            i += 1;
        } else if a == "--sandbox" {
            let p = args.get(i + 1).ok_or("foreign-run: --sandbox needs a policy")?;
            if !policy_name(p) {
                return Err(format!("foreign-run: --sandbox names '{}', not a policy name: one in [a-z0-9-] other than a lone '-'", p));
            }
            sandbox = Some(p.clone());
            i += 1;
        } else if a == "--mode" {
            match args.get(i + 1).map(String::as_str) {
                Some("audit") => sweep = false,
                Some("sweep") => sweep = true,
                other => return Err(format!("foreign-run: --mode takes audit or sweep (got {})", other.unwrap_or("nothing"))),
            }
            mode = true;
            i += 1;
        } else if a == "--budget" {
            budget = true;
        } else if a == "--preflight" {
            preflight = true;
        } else if a == "--workspace" {
            let w = args.get(i + 1).filter(|w| !w.is_empty()).ok_or("foreign-run: --workspace needs a directory")?;
            workspace = Some(w.clone());
            i += 1;
        } else if a == "--commit" {
            let c = args.get(i + 1).filter(|c| !c.is_empty()).ok_or("foreign-run: --commit needs a revision")?;
            commit = Some(c.clone());
            i += 1;
        } else if a == "--key" {
            let k = args.get(i + 1).ok_or("foreign-run: --key needs a value")?;
            key = Some(k.clone());
            i += 1;
        } else if a.starts_with('-') {
            return Err(format!(
                "foreign-run: unrecognized option: {} — an operand beginning with \"-\" is passed after a \"--\" separator",
                a
            ));
        } else {
            rest.push(a);
        }
        i += 1;
    }
    // spec: delegation-kit/SPEC.md §The host preflight — the `--preflight` form takes nothing beside it
    if preflight {
        if budget || mode || key.is_some() || class.is_some() || sandbox.is_some() || workspace.is_some() || commit.is_some() || !rest.is_empty() {
            return Err("foreign-run: --preflight takes no operand and no other option".to_string());
        }
        return Ok(Form::Preflight);
    }
    // spec: delegation-kit/SPEC.md §The keyed verdict — the `--budget` form takes the adapter alone
    if budget {
        if mode || key.is_some() || class.is_some() || sandbox.is_some() || workspace.is_some() || commit.is_some() {
            return Err("foreign-run: --budget takes none of --mode, --class, --sandbox, --key, --workspace and --commit".to_string());
        }
        let [adapter] = rest[..] else {
            return Err(format!("foreign-run: --budget takes an adapter alone (got {} operand(s))", rest.len()));
        };
        return Ok(Form::Budget(adapter.to_string()));
    }
    let [adapter, prompt] = rest[..] else {
        return Err(format!("foreign-run: takes an adapter and a prompt file (got {} operand(s))", rest.len()));
    };
    let key = key.unwrap_or_else(|| {
        Path::new(prompt).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    });
    one_component("foreign-run", &key)?;
    // spec: delegation-kit/SPEC.md §A caller-given workspace — a workspace run is an audit
    if sweep && workspace.is_some() {
        return Err("foreign-run: --workspace runs an audit and takes no --mode sweep".to_string());
    }
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **The commit**: a named one is an
    // audit's in a clone
    if commit.is_some() && workspace.is_some() {
        return Err("foreign-run: --commit names the commit a clone reads and takes no --workspace".to_string());
    }
    if commit.is_some() && sweep {
        return Err("foreign-run: --commit runs an audit and takes no --mode sweep".to_string());
    }
    Ok(Form::Run(Args { adapter: adapter.to_string(), prompt: prompt.to_string(), sweep, class, sandbox, key, workspace, commit }))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the shape a class-taking adapter holds its
// run to, read once the tables resolve: a class, and one the roster holds. Any other adapter reads
// nothing of the class it is passed.
fn class_shape(cfg: &Config, a: &Args) -> Result<(), String> {
    if argv_of(&cfg.harness, &a.adapter).is_empty() {
        return Ok(());
    }
    match &a.class {
        None => Err(format!(
            "foreign-run: adapter '{}' takes a class (DELEGATION_KIT_FOREIGN_HARNESS names it) and --class names none",
            a.adapter
        )),
        Some(c) if crate::tier::rank(&cfg.classes, c).is_none() => Err(format!(
            "foreign-run: --class names '{}', not one of {}",
            c,
            cfg.classes.join(", ")
        )),
        Some(_) => Ok(()),
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the pair a run's class resolves to: none
// on an adapter that takes no class, else the row its harness binds, refused where the class is
// unbound or a form asks for an effort the row lacks
#[derive(Debug, PartialEq, Clone, Default)]
struct Pair {
    class: Option<String>,
    model: Option<String>,
    effort: Option<String>,
}

fn resolve(cfg: &Config, a: &Args) -> Result<Pair, String> {
    let Some(harness) = argv_of(&cfg.harness, &a.adapter).into_iter().next() else {
        return Ok(Pair::default());
    };
    let class = a.class.as_deref().ok_or(format!("adapter '{}' takes a class and the run names none", a.adapter))?;
    let Some((model, effort)) = crate::tier::foreign_bound(&cfg.foreign_tiers, &harness, class) else {
        return Err(format!(
            "harness '{}' binds no '{}' row in DELEGATION_KIT_FOREIGN_TIER_MODEL",
            harness, class
        ));
    };
    let asks = |table: &[String]| argv_of(table, &a.adapter).iter().any(|w| w.contains(EFFORT_TOKEN));
    if effort.is_none() && (asks(&cfg.adapters) || asks(&cfg.resume)) {
        return Err(format!(
            "adapter '{}' carries {} and the '{}/{}' row binds no effort",
            a.adapter, EFFORT_TOKEN, harness, class
        ));
    }
    Ok(Pair {
        class: Some(class.to_string()),
        model: Some(model.to_string()),
        effort: effort.map(str::to_string),
    })
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the confinement a run's policy resolves
// to: none on an adapter pinning its confinement as a literal, else the word its policy binds,
// refused where a literal adapter is named a policy or the policy is unbound
#[derive(Debug, PartialEq, Clone, Default)]
struct Confine {
    policy: Option<String>,
    word: Option<String>,
}

// spec: delegation-kit/SPEC.md §Layout and configuration — a policy is a name in `[a-z0-9-]` other
// than a lone `-`, which the session record reads as absent
pub(crate) fn policy_name(p: &str) -> bool {
    crate::tier::name(p) && p != "-"
}

// spec: delegation-kit/SPEC.md §Layout and configuration — the word `<adapter>/<policy>=<word>`
// binds, split at its first `=`
fn sandbox_word<'a>(table: &'a [String], adapter: &str, policy: &str) -> Option<&'a str> {
    table
        .iter()
        .filter_map(|e| e.split_once('='))
        .find(|(k, _)| k.split_once('/') == Some((adapter, policy)))
        .map(|(_, w)| w)
}

fn confine(cfg: &Config, a: &Args) -> Result<Confine, String> {
    if !argv_of(&cfg.adapters, &a.adapter).iter().any(|w| w.contains(SANDBOX_TOKEN)) {
        return match &a.sandbox {
            Some(p) => Err(format!(
                "adapter '{}' pins its confinement as a literal (its form carries no {}), so the policy '{}' cannot be applied",
                a.adapter, SANDBOX_TOKEN, p
            )),
            None => Ok(Confine::default()),
        };
    }
    let policy = a.sandbox.clone().unwrap_or_else(|| mode_name(a.sweep).to_string());
    let Some(word) = sandbox_word(&cfg.sandbox, &a.adapter, &policy) else {
        return Err(format!(
            "adapter '{}' binds no '{}' policy in DELEGATION_KIT_FOREIGN_SANDBOX",
            a.adapter, policy
        ));
    };
    Ok(Confine { policy: Some(policy), word: Some(word.to_string()) })
}

fn dash(v: &Option<String>) -> &str {
    v.as_deref().unwrap_or("-")
}

#[derive(Debug, PartialEq)]
struct ResumeArgs {
    key: String,
    prompt: Option<String>,
}

// spec: delegation-kit/SPEC.md §Resuming a session — a key and a prompt file, or a key and `--close`
fn parse_resume(args: &[String]) -> Result<ResumeArgs, String> {
    let mut rest: Vec<&str> = Vec::new();
    let mut close = false;
    let mut literal = false;
    for a in args {
        let a = a.as_str();
        if literal {
            rest.push(a);
        } else if a == "--" {
            literal = true;
        } else if a == "--close" {
            close = true;
        } else if a.starts_with('-') {
            return Err(format!(
                "foreign-resume: unrecognized option: {} — an operand beginning with \"-\" is passed after a \"--\" separator",
                a
            ));
        } else {
            rest.push(a);
        }
    }
    let (key, prompt) = match (close, &rest[..]) {
        (true, [key]) => (*key, None),
        (false, [key, prompt]) => (*key, Some(prompt.to_string())),
        (true, _) => return Err(format!("foreign-resume: --close takes a key alone (got {} operand(s))", rest.len())),
        (false, _) => return Err(format!("foreign-resume: takes a key and a prompt file (got {} operand(s))", rest.len())),
    };
    one_component("foreign-resume", key)?;
    Ok(ResumeArgs { key: key.to_string(), prompt })
}

// spec: delegation-kit/SPEC.md §Layout and configuration — an adapter's argv is its `<adapter>=<word>`
// elements' words, in element order
pub fn argv_of(adapters: &[String], name: &str) -> Vec<String> {
    adapters
        .iter()
        .filter_map(|e| e.split_once('='))
        .filter(|(a, _)| *a == name)
        .map(|(_, w)| w.to_string())
        .collect()
}

// spec: delegation-kit/SPEC.md §Layout and configuration — the id is the run of `[A-Za-z0-9._:-]`
// after the marker's first occurrence, past any blanks, in standard output, else standard error
fn session_id(marker: &str, streams: &[&Path]) -> Option<String> {
    streams.iter().find_map(|p| {
        let text = String::from_utf8_lossy(&std::fs::read(p).ok()?).into_owned();
        let at = text.find(marker)? + marker.len();
        let id: String = text[at..]
            .trim_start_matches([' ', '\t'])
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '-'))
            .collect();
        (!id.is_empty()).then_some(id)
    })
}

pub struct Config {
    pub adapters: Vec<String>,
    pub resume: Vec<String>,
    pub sandbox: Vec<String>,
    pub markers: Vec<String>,
    pub harness: Vec<String>,
    pub foreign_tiers: Vec<String>,
    pub classes: Vec<String>,
    pub spend: Vec<String>,
    pub post_turn: Vec<String>,
    pub outbound: Vec<String>,
    pub outbound_terms: Vec<String>,
    pub outbound_patterns: Vec<String>,
    pub outbound_refs: Vec<String>,
    pub inflate_cap: usize,
    pub empty_audit_fails: bool,
    pub timeout: u64,
    pub repo: String,
    pub base: String,
    pub here: String,
    pub budget: KeyedConfig,
}

struct Verdict {
    line: String,
    code: i32,
}

struct Run<'a> {
    args: &'a Args,
    class: Option<String>,
    sandbox: Option<String>,
    dir: PathBuf,
    budget: &'static str,
    exit: String,
    wall: String,
    spend: String,
    report: Option<PathBuf>,
    patch: Option<PathBuf>,
    sent: Option<PathBuf>,
    commit: Option<String>,
    verdict: Option<PathBuf>,
}

// spec: delegation-kit/SPEC.md §The line contract — `contract` opens every line
const CONTRACT: &str = "1.1.0";

fn show(p: &Option<PathBuf>) -> Vec<u8> {
    p.as_ref().map_or(b"none".to_vec(), |p| os_bytes(p.as_os_str()))
}

#[cfg(unix)]
fn os_bytes(s: &std::ffi::OsStr) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    s.as_bytes().to_vec()
}

// spec: delegation-kit/SPEC.md §The line contract — an unpaired surrogate takes its three-byte
// generalized UTF-8 form, which the encoding then prints byte by byte
#[cfg(windows)]
fn os_bytes(s: &std::ffi::OsStr) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    let mut out = Vec::new();
    for unit in char::decode_utf16(s.encode_wide()) {
        match unit {
            Ok(c) => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
            Err(e) => {
                let s = e.unpaired_surrogate();
                out.extend_from_slice(&[0xE0 | (s >> 12) as u8, 0x80 | ((s >> 6) & 0x3F) as u8, 0x80 | (s & 0x3F) as u8]);
            }
        }
    }
    out
}

// spec: delegation-kit/SPEC.md §The line contract — ASCII whitespace, a control character, `%` and
// every byte of no valid UTF-8 sequence print as `%` and two uppercase hex digits
fn encoded(mut bytes: &[u8]) -> String {
    let mut out = String::new();
    let percent = |out: &mut String, run: &[u8]| run.iter().for_each(|b| out.push_str(&format!("%{:02X}", b)));
    loop {
        let (valid, bad) = match std::str::from_utf8(bytes) {
            Ok(s) => (s, 0),
            Err(e) => {
                let good = std::str::from_utf8(&bytes[..e.valid_up_to()]).unwrap_or_default();
                (good, e.error_len().unwrap_or(bytes.len() - e.valid_up_to()))
            }
        };
        for c in valid.chars() {
            if c == '%' || c.is_ascii_whitespace() || c.is_control() {
                percent(&mut out, c.encode_utf8(&mut [0; 4]).as_bytes());
            } else {
                out.push(c);
            }
        }
        let rest = &bytes[valid.len()..];
        percent(&mut out, &rest[..bad]);
        if bad == 0 {
            return out;
        }
        bytes = &rest[bad..];
    }
}

fn field(key: &str, value: impl AsRef<[u8]>) -> String {
    format!("{}={}", key, encoded(value.as_ref()))
}

// spec: delegation-kit/SPEC.md §The line contract — the line's one writer: the version first, the
// fields in order, and the tail one-lined as it prints
fn render(prefix: &str, fields: &[String], tail: &str) -> String {
    format!("{}: contract={} {} -> {}", prefix, CONTRACT, fields.join(" "), one_line(tail))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — `verdict.txt` holds the printed line and its
// newline, written only by a command that cleared or rotated the returns; a failed write is named on
// standard error and changes no verdict
fn recorded(arm: &str, file: &Option<PathBuf>, v: Verdict) -> Verdict {
    if let Some(file) = file {
        if let Err(why) = crate::install::write_atomically(file, format!("{}\n", v.line).as_bytes()) {
            eprintln!("{}: verdict: {}", arm, why);
        }
    }
    v
}

fn mode_name(sweep: bool) -> &'static str {
    if sweep {
        "sweep"
    } else {
        "audit"
    }
}

impl Run<'_> {
    fn line(&self, verdict: &str, code: i32) -> Verdict {
        let v = Verdict {
            line: render(
                "foreign-run",
                &[
                    field("adapter", &self.args.adapter),
                    field("mode", mode_name(self.args.sweep)),
                    field("class", dash(&self.class)),
                    field("sandbox", dash(&self.sandbox)),
                    field("key", &self.args.key),
                    field("budget", self.budget),
                    field("exit", &self.exit),
                    field("wall_ms", &self.wall),
                    self.spend.clone(),
                    field("report", show(&self.report)),
                    field("patch", show(&self.patch)),
                    field("sent", show(&self.sent)),
                    field("commit", dash(&self.commit)),
                ],
                verdict,
            ),
            code,
        };
        recorded("foreign-run", &self.verdict, v)
    }

    fn failed(&self, why: &str) -> Verdict {
        self.line(&format!("FAILED ({})", why), exit::FAILED)
    }
}

pub(super) fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    git_fed(dir, args, b"")
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — a `GIT_*` location variable inherited from
// a hook context would point `git -C <clone>` and the adapter back at this repository
pub(super) fn git_fed(dir: &Path, args: &[&str], stdin: &[u8]) -> Result<Vec<u8>, String> {
    let mut argv: Vec<&str> = vec!["-C", dir.to_str().unwrap_or_default()];
    argv.extend_from_slice(args);
    let c = proc::run_with_stdin_in(&programs::GIT, &argv, stdin, &ChildEnv { unset: proc::GIT_REPO_LOCATORS, ..ChildEnv::default() })?;
    match c.stdout() {
        Some(o) => Ok(o.to_vec()),
        None => Err(format!("git {} failed: {}", args.join(" "), c.failure_report().unwrap_or_default())),
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — what "committed" compares: `HEAD` and every
// ref, so a commit on a branch the agent then left is caught too
fn refs(tree: &Path) -> Result<Vec<u8>, String> {
    let mut out = git(tree, &["rev-parse", "HEAD"])?;
    out.extend(git(tree, &["for-each-ref", "--format=%(refname) %(objectname)"])?);
    Ok(out)
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **The commit**: the one full object name
// `<rev>^{commit}` resolves to in the run repo; no revision opens with a dash, which git would read
// as an option
fn commit_id(repo: &str, rev: &str) -> Result<String, String> {
    if rev.starts_with('-') {
        return Err(format!("'{}' opens with a dash, which no revision does", rev));
    }
    let out = git(Path::new(repo), &["rev-parse", "--verify", &format!("{}^{{commit}}", rev)])?;
    let id = String::from_utf8_lossy(&out).trim().to_string();
    if !crate::provenance::object_id(&id) {
        return Err(format!("'{}' names no single commit: git answered '{}'", rev, id));
    }
    Ok(id)
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — a path through the run's directory is under
// it whatever a link there answers, so every ancestor is resolved
fn under_the_run(cfg: &Config, dir: &Path, p: &Path) -> bool {
    let run_dir = walk::physical_against_path(&cfg.here, &dir.display().to_string());
    p.ancestors().any(|a| walk::physical_against_path(&cfg.here, &a.to_string_lossy()).starts_with(&run_dir))
}

fn holds_a_separator(word: &str) -> bool {
    word.contains('/') || (cfg!(windows) && word.contains(['\\', ':']))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **A named commit supplies no program**: the
// fault of a word that names a path the clone could answer
fn path_fault(cfg: &Config, dir: &Path, word: &str) -> Option<String> {
    if !walk::host_absolute(word) {
        return Some("is not an absolute path".to_string());
    }
    under_the_run(cfg, dir, Path::new(word)).then(|| format!("lies under the run's directory {}", dir.display()))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **An interpreter's script operand**: what an
// option brings: `Attached` a value in its own word alone, `Name` a path only where it holds a separator
#[derive(Clone, Copy, PartialEq)]
enum Takes {
    Nothing,
    Attached,
    Word,
    Name,
    Path,
    Script,
    Program,
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **An interpreter's script operand**: one
// family's options, each row its short letters and its long names. A trailing `*` stands for every name
// so begun, and a `|` closes the shortest spelling PowerShell takes for the name
struct Interpreter {
    names: &'static [&'static str],
    syntax: Syntax,
    options: &'static [(Takes, &'static str, &'static [&'static str])],
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **An interpreter's script operand**: where a
// value stands. `Shell` reads it from the next word wherever its letter stands, `Sticky` and `Clustered`
// from the rest of the word first, and a plain word is command text under `Command`
#[derive(Clone, Copy, PartialEq)]
enum Syntax {
    Shell,
    Sticky,
    Clustered,
    Switches,
    Command,
}

const INTERPRETERS: &[Interpreter] = &[
    Interpreter {
        names: &["bash", "sh", "dash", "ash"],
        syntax: Syntax::Shell,
        options: &[
            (Takes::Program, "cs", &[]),
            (Takes::Name, "oO", &[]),
            (Takes::Path, "", &["rcfile", "init-file"]),
            (
                Takes::Nothing,
                "abefhiklmnpqrtuvxBCDEHIPTV",
                &["debug", "debugger", "dump-po-strings", "dump-strings", "help", "login", "noediting", "noprofile", "norc", "posix", "pretty-print", "restricted", "verbose", "version"],
            ),
        ],
    },
    Interpreter {
        names: &["ksh", "mksh"],
        syntax: Syntax::Sticky,
        options: &[(Takes::Program, "cs", &[]), (Takes::Name, "oRT", &[]), (Takes::Nothing, "abefhiklmnprtuvxBCDEGHPUX", &[])],
    },
    Interpreter {
        names: &["zsh"],
        syntax: Syntax::Sticky,
        options: &[(Takes::Program, "cs", &[]), (Takes::Name, "o", &["emulate"]), (Takes::Nothing, "*", &["*"])],
    },
    Interpreter {
        names: &["python", "pythonw", "pypy"],
        syntax: Syntax::Clustered,
        options: &[
            (Takes::Program, "cm", &[]),
            (Takes::Word, "WXQ", &["check-hash-based-pycs", "jit"]),
            (Takes::Nothing, "bBdEhiIOPqRsStuUvVx3?", &["help*", "info", "version"]),
        ],
    },
    Interpreter {
        names: &["py"],
        syntax: Syntax::Clustered,
        options: &[
            (Takes::Program, "cm", &[]),
            (Takes::Word, "WXQ", &["check-hash-based-pycs"]),
            (Takes::Attached, "0123V", &[]),
            (Takes::Nothing, "bBdEhiIOPqRsStuUvx?", &["help*", "list*", "version*"]),
        ],
    },
    Interpreter {
        names: &["perl"],
        syntax: Syntax::Clustered,
        options: &[
            (Takes::Program, "eE", &[]),
            (Takes::Path, "I", &[]),
            (Takes::Word, "Mm", &[]),
            (Takes::Attached, "CDFix:", &[]),
            (Takes::Nothing, "acdfghlnpsStTuUvVwWX0123456789?", &[]),
        ],
    },
    Interpreter {
        names: &["ruby"],
        syntax: Syntax::Clustered,
        options: &[
            (Takes::Program, "e", &[]),
            (Takes::Path, "I", &[]),
            (Takes::Name, "r", &[]),
            (
                Takes::Word,
                "CEX",
                &["backtrace-limit", "crash-report", "disable", "dump", "enable", "encoding", "external-encoding", "internal-encoding", "parser"],
            ),
            (Takes::Attached, "FKix:", &[]),
            (
                Takes::Nothing,
                "acdhlnpsSTvwWy01234567",
                &["copyright", "debug*", "disable-*", "enable-*", "help", "jit*", "rjit*", "verbose", "version", "yjit*", "yydebug"],
            ),
        ],
    },
    Interpreter {
        names: &["node", "nodejs"],
        syntax: Syntax::Clustered,
        options: &[
            (Takes::Program, "ep", &["eval", "print"]),
            (Takes::Name, "r", &["bench-reporter", "experimental-loader", "import", "loader", "require", "test-reporter"]),
            (
                Takes::Path,
                "",
                &[
                    "build-sea",
                    "build-snapshot-config",
                    "config-file",
                    "env-file",
                    "env-file-if-exists",
                    "experimental-config-file",
                    "experimental-package-map",
                    "experimental-policy",
                    "experimental-sea-config",
                    "icu-data-dir",
                    "openssl-config",
                    "run",
                    "snapshot-blob",
                    "test-global-setup",
                    "vfs-load",
                ],
            ),
            (
                Takes::Word,
                "C",
                &[
                    "allow-fs-read",
                    "allow-fs-write",
                    "bench-isolation",
                    "bench-name-pattern",
                    "bench-reporter-destination",
                    "bench-samples",
                    "bench-warmup",
                    "conditions",
                    "cpu-prof-dir",
                    "cpu-prof-interval",
                    "cpu-prof-name",
                    "debug-port",
                    "diagnostic-dir",
                    "disable-proto",
                    "disable-warning",
                    "dns-result-order",
                    "es-module-specifier-resolution",
                    "experimental-default-type",
                    "experimental-specifier-resolution",
                    "experimental-test-isolation",
                    "experimental-test-tag-filter",
                    "heap-prof-dir",
                    "heap-prof-interval",
                    "heap-prof-name",
                    "heapsnapshot-near-heap-limit",
                    "heapsnapshot-signal",
                    "http-parser",
                    "http-server-default-timeout",
                    "input-type",
                    "inspect-port",
                    "inspect-publish-uid",
                    "localstorage-file",
                    "max-http-header-size",
                    "max-old-space-size-percentage",
                    "network-family-autoselection-attempt-timeout",
                    "policy-integrity",
                    "process-timeout",
                    "redirect-warnings",
                    "report-dir",
                    "report-directory",
                    "report-filename",
                    "report-signal",
                    "secure-heap",
                    "secure-heap-min",
                    "security-revert",
                    "security-reverts",
                    "test-concurrency",
                    "test-coverage-branches",
                    "test-coverage-exclude",
                    "test-coverage-functions",
                    "test-coverage-include",
                    "test-coverage-lines",
                    "test-isolation",
                    "test-name-pattern",
                    "test-random-seed",
                    "test-reporter-destination",
                    "test-rerun-failures",
                    "test-shard",
                    "test-skip-pattern",
                    "test-timeout",
                    "title",
                    "tls-cipher-list",
                    "tls-keylog",
                    "trace-event-categories",
                    "trace-event-file-pattern",
                    "trace-require-module",
                    "unhandled-rejections",
                    "use-largepages",
                    "v8-pool-size",
                    "watch-kill-signal",
                    "watch-path",
                ],
            ),
            (Takes::Nothing, "chiv", &["*"]),
        ],
    },
    Interpreter {
        names: &["php"],
        syntax: Syntax::Clustered,
        options: &[
            (Takes::Program, "rR", &["run", "process-code"]),
            (Takes::Script, "fF", &["file", "process-file"]),
            (Takes::Path, "ctz", &["docroot", "php-ini"]),
            (
                Takes::Word,
                "bdBEST",
                &[
                    "bindpath",
                    "define",
                    "process-begin",
                    "process-end",
                    "server",
                    "timing",
                    "repeat",
                    "rf",
                    "rfunction",
                    "rc",
                    "rclass",
                    "re",
                    "rextension",
                    "rz",
                    "rzendextension",
                    "ri",
                    "rextinfo",
                ],
            ),
            (
                Takes::Nothing,
                "aCehHilmnqsvw?",
                &[
                    "help",
                    "hide-args",
                    "info",
                    "ini",
                    "interactive",
                    "modules",
                    "no-chdir",
                    "no-header",
                    "no-php-ini",
                    "profile-info",
                    "strip",
                    "syntax-check",
                    "syntax-highlight",
                    "syntax-highlighting",
                    "usage",
                    "version",
                ],
            ),
        ],
    },
    Interpreter { names: &["pwsh"], syntax: Syntax::Switches, options: POWERSHELL },
    Interpreter { names: &["powershell"], syntax: Syntax::Command, options: POWERSHELL },
];

const DASHES: [char; 4] = ['-', '\u{2013}', '\u{2014}', '\u{2015}'];

const POWERSHELL: &[(Takes, &str, &[&str])] = &[
    (Takes::Program, "", &["c|ommand", "commandwithargs", "cwa", "e|ncodedcommand", "ec"]),
    (Takes::Script, "", &["f|ile"]),
    (Takes::Path, "", &["configurationfile", "psconsolefile", "settings|file"]),
    (
        Takes::Word,
        "",
        &[
            "config|urationname",
            "cus|tompipename",
            "ea",
            "encodeda|rguments",
            "ep",
            "ex|ecutionpolicy",
            "if",
            "inp|utformat",
            "o|utputformat",
            "of",
            "to|ken",
            "utc|timestamp",
            "v|ersion",
            "w|indowstyle",
            "wd",
            "wo|rkingdirectory",
        ],
    ),
    (
        Takes::Nothing,
        "",
        &[
            "?",
            "h|elp",
            "imp|ortsystemmodules",
            "int|eractive",
            "l|ogin",
            "mta",
            "nam|edpipeservermode",
            "noe|xit",
            "nol|ogo",
            "noni|nteractive",
            "nop|rofile",
            "noprofileloadtime",
            "removeworkingdirectorytrailingcharacter",
            "s|ervermode",
            "so|cketservermode",
            "sshs|ervermode",
            "sta",
        ],
    ),
];

impl Interpreter {
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **An interpreter's script operand**: the
    // program's file name, whatever its case, less `.exe` and a version suffix
    fn of(program: &str) -> Option<&'static Interpreter> {
        let name = program.rsplit(|c| c == '/' || (cfg!(windows) && c == '\\')).next().unwrap_or(program).to_lowercase();
        let name = name.strip_suffix(".exe").unwrap_or(&name);
        let name = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-');
        INTERPRETERS.iter().find(|i| i.names.contains(&name))
    }

    fn is_option(&self, word: &str) -> bool {
        match self.syntax {
            Syntax::Shell | Syntax::Sticky => word.starts_with(['-', '+']),
            Syntax::Clustered => word.starts_with('-'),
            // path-dialect-exempt: PowerShell's switch character ahead of an option the table lists
            Syntax::Switches | Syntax::Command => word.starts_with(DASHES) || (word.starts_with('/') && self.long(word).is_some()),
        }
    }

    fn short(&self, letter: char) -> Option<Takes> {
        self.options.iter().find(|(_, letters, _)| letters.contains(letter) || *letters == "*").map(|(takes, ..)| *takes)
    }

    fn is_powershell(&self) -> bool {
        matches!(self.syntax, Syntax::Switches | Syntax::Command)
    }

    fn long(&self, word: &str) -> Option<Takes> {
        let name = if self.is_powershell() {
            let bare = word.strip_prefix(DASHES).or_else(|| word.strip_prefix('/')).unwrap_or(word);
            bare.strip_prefix(DASHES).unwrap_or(bare).trim().to_lowercase()
        } else {
            word.replace('_', "-")
        };
        let named = |spelling: &str| match (spelling.split_once('|'), spelling.strip_suffix('*')) {
            (Some((least, more)), _) => name.strip_prefix(least).is_some_and(|rest| more.starts_with(rest)),
            (None, Some(head)) => name.starts_with(head),
            (None, None) => name == spelling,
        };
        self.options.iter().find(|(_, _, names)| names.iter().any(|n| named(n))).map(|(takes, ..)| *takes)
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **An interpreter's script operand**: what
    // an option word brings, each with the value the word itself carries; `None` is an option the table
    // does not hold, which hides the rest of its word
    fn brings<'a>(&self, word: &'a str) -> Vec<(Option<Takes>, Option<&'a str>)> {
        if self.is_powershell() {
            return vec![(self.long(word), None)];
        }
        if let Some(name) = word.strip_prefix("--") {
            let (name, value) = name.split_once('=').map_or((name, None), |(name, value)| (name, Some(value)));
            return vec![(self.long(name).or(value.map(|_| Takes::Nothing)), value)];
        }
        let letters = &word[1..];
        if let (Syntax::Shell, true, Some(takes)) = (self.syntax, word.starts_with('-'), self.long(letters)) {
            return vec![(Some(takes), None)];
        }
        let mut brought = Vec::new();
        for (at, letter) in letters.char_indices() {
            let takes = self.short(letter);
            let rest = &letters[at + letter.len_utf8()..];
            let value = (self.syntax != Syntax::Shell && !rest.is_empty()).then(|| rest.strip_prefix('=').unwrap_or(rest));
            brought.push((takes, value));
            let whole = match takes {
                None | Some(Takes::Attached | Takes::Program) => true,
                Some(Takes::Nothing) => false,
                Some(_) => value.is_some(),
            };
            if whole {
                break;
            }
        }
        brought
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — **An interpreter's script operand**: the
    // files the words make the interpreter read, its script last
    fn reads<'a>(&self, words: &'a [String]) -> Vec<&'a str> {
        let mut reads = Vec::new();
        let mut words = words.iter().map(String::as_str);
        let (mut options_ended, mut unsure) = (false, false);
        while let Some(word) = words.next() {
            if options_ended || !self.is_option(word) {
                if self.syntax != Syntax::Command || holds_a_separator(word) {
                    reads.push(word);
                }
                if !unsure {
                    return reads;
                }
                unsure = false;
                continue;
            }
            unsure = false;
            if word == "-" && !matches!(self.syntax, Syntax::Shell | Syntax::Sticky) {
                return reads;
            }
            if word == "--" || word == "-" {
                options_ended = true;
                continue;
            }
            for (takes, value) in self.brings(word) {
                let takes = match takes {
                    None => {
                        unsure = true;
                        continue;
                    }
                    Some(Takes::Nothing | Takes::Attached) => continue,
                    Some(Takes::Program) => return reads,
                    Some(takes) => takes,
                };
                let Some(value) = value.or_else(|| words.next()) else { return reads };
                match takes {
                    Takes::Script if value == "-" => return reads,
                    Takes::Script => {
                        reads.push(value);
                        return reads;
                    }
                    Takes::Path => reads.push(value),
                    Takes::Name if holds_a_separator(value) => reads.push(value),
                    _ => {}
                }
            }
        }
        reads
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **A named commit supplies no program**: a
// form whole, its program word and then an interpreter's script operand
fn form_from_the_commit(cfg: &Config, dir: &Path, knob: &str, form: Vec<OsString>) -> Result<(), String> {
    let words: Vec<String> = form.into_iter().map(program_word).collect();
    let Some((program, rest)) = words.split_first() else { return Ok(()) };
    program_from_the_commit(cfg, dir, knob, program)?;
    let reads = Interpreter::of(program).map_or_else(Vec::new, |i| i.reads(rest));
    match reads.into_iter().find_map(|w| path_fault(cfg, dir, w).map(|why| (w, why))) {
        Some((word, why)) => Err(format!(
            "{} names '{}' with the operand '{}', which {}, so the named commit could supply it; name it by an absolute path",
            knob, program, word, why
        )),
        None => Ok(()),
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **A named commit supplies no program**:
// what stands wrong with a form's program word, spawned from a clone of a commit the caller may not
// trust, with nothing run
fn program_from_the_commit(cfg: &Config, dir: &Path, knob: &str, word: &str) -> Result<(), String> {
    let within = |p: &Path| under_the_run(cfg, dir, p);
    let why = if holds_a_separator(word) {
        match path_fault(cfg, dir, word) {
            Some(why) => why,
            None => return Ok(()),
        }
    } else {
        match proc::supplied_by_fixed_entry(word, |d| walk::host_absolute(&d.to_string_lossy()) && !within(d)) {
            Err(entry) => format!("is searched for in the PATH entry '{}', read from the clone, before an absolute entry supplies it", entry.display()),
            Ok(Some(held)) if within(&held) => format!("is supplied by {}, which leads under the run's directory {}", held.display(), dir.display()),
            Ok(_) => return Ok(()),
        }
    };
    Err(format!(
        "{} names '{}', which {}, so the named commit could supply it; name an absolute path, or a name an absolute PATH entry supplies first",
        knob, word, why
    ))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the tree: a no-checkout clone that copies
// its objects, detached at the run's commit, with its `origin` removed
fn clone(repo: &str, tree: &Path, commit: &str) -> Result<(), String> {
    let t = tree.to_str().ok_or("the clone path is not valid UTF-8")?;
    let c = proc::run_with_stdin_in(
        &programs::GIT,
        &["clone", "-q", "--no-hardlinks", "--no-checkout", repo, t],
        b"",
        &ChildEnv { unset: proc::GIT_REPO_LOCATORS, ..ChildEnv::default() },
    )?;
    if c.stdout().is_none() {
        return Err(format!("git clone failed: {}", c.failure_report().unwrap_or_default()));
    }
    git(tree, &["checkout", "-q", "--detach", commit])?;
    git(tree, &["remote", "remove", "origin"])?;
    Ok(())
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — a sweep's whole change, untracked files
// included, as a binary-safe patch against the session's base; an empty change is no patch
fn write_patch(tree: &Path, base: &str, patch: &Path) -> Result<Option<PathBuf>, String> {
    let _ = std::fs::remove_file(patch);
    git(tree, &["add", "-A"])?;
    let body = git(tree, &["diff", "--cached", "--binary", base])?;
    if body.is_empty() {
        return Ok(None);
    }
    std::fs::write(patch, body).map_err(|e| format!("cannot write {}: {}", patch.display(), e))?;
    Ok(Some(patch.to_path_buf()))
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the shape, checked after every spawn that
// started: a moved ref is `committed`, and an audit's unclean status is `audit wrote`
fn shape(tree: &Path, before: &[u8], sweep: bool) -> Result<(), String> {
    match refs(tree) {
        Ok(after) if after != before => return Err("committed".to_string()),
        Ok(_) => {}
        Err(e) => return Err(format!("the clone's refs are unreadable: {}", e)),
    }
    if !sweep {
        match git(tree, &["status", "--porcelain", "--untracked-files=all"]) {
            Ok(s) if !s.is_empty() => return Err("audit wrote".to_string()),
            Ok(_) => {}
            Err(e) => return Err(format!("the clone's status is unreadable: {}", e)),
        }
    }
    Ok(())
}

struct Spawn<'a> {
    program: Program,
    words: Vec<OsString>,
    tree: &'a Path,
    prompt: &'a Path,
    report: &'a Path,
    stderr: &'a Path,
    timeout: u64,
    stop: proc::Stop,
    set: Vec<(String, std::ffi::OsString)>,
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — `wall_ms` is proc's clock, started at the
// spawn, so the files it opens and the program it resolves stay outside it
fn spawn(s: &Spawn) -> Result<Ran, String> {
    let io = Redirect { cwd: s.tree, stdin: s.prompt, stdout: s.report, stderr: s.stderr, unset: proc::GIT_REPO_LOCATORS, set: &s.set };
    proc::run_bounded_redirected(&s.program, &s.words, &io, s.timeout, s.stop)
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — `exit` for a spawned turn: `unknown` where
// its status was lost to a wait error
fn exit_word(waited: &Waited) -> String {
    match waited {
        Waited::Exited(c) => c.to_string(),
        Waited::TimedOut => "timeout".to_string(),
        Waited::Lost(_) => "unknown".to_string(),
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the turn's outcome once the shape held:
// a timeout, a non-zero exit or a lost status fails
fn outcome(waited: &Waited, timeout: u64) -> Result<(), String> {
    match waited {
        Waited::TimedOut => Err(format!("timeout after {}s", timeout)),
        Waited::Exited(c) if *c != 0 => Err(format!("the adapter exited {}", c)),
        Waited::Exited(_) => Ok(()),
        Waited::Lost(why) => Err(why.clone()),
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — under `fail`, an audit turn the outcome
// passed fails where its report holds no byte but ASCII whitespace; a sweep is judged by its patch
fn judged(cfg: &Config, waited: &Waited, sweep: bool, report: &Path) -> Result<(), String> {
    outcome(waited, cfg.timeout)?;
    let empty = || std::fs::read(report).map_or(true, |b| b.iter().all(u8::is_ascii_whitespace));
    if cfg.empty_audit_fails && !sweep && empty() {
        return Err(EMPTY_REPORT.to_string());
    }
    Ok(())
}

fn render_spend(values: &[&str; 5]) -> String {
    SPEND_FIELDS.iter().zip(values).map(|(f, v)| format!("{}={}", f, v)).collect::<Vec<_>>().join(" ")
}

fn unspent() -> String {
    render_spend(&["-"; 5])
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the extractor's output is trusted whole or
// not at all: an unknown or repeated field or a malformed value refuses every field
fn parse_spend(out: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(out).map_err(|_| "its output is not UTF-8".to_string())?;
    let mut values = ["-"; 5];
    let mut seen = [false; 5];
    let cost = SPEND_FIELDS.len() - 1;
    for token in text.split_whitespace() {
        let (field, value) = token.split_once('=').ok_or_else(|| format!("'{}' is not <field>=<value>", token))?;
        let at = SPEND_FIELDS.iter().position(|f| *f == field).ok_or_else(|| format!("unknown field '{}'", field))?;
        if std::mem::replace(&mut seen[at], true) {
            return Err(format!("field '{}' repeated", field));
        }
        let shaped = if at == cost {
            crate::knobs::delegation_kit::numeric(value)
        } else {
            crate::knobs::gate_sdk::digits(value)
        };
        if value != "-" && !shaped {
            return Err(format!("'{}' is not a {}", token, if at == cost { "cost" } else { "count" }));
        }
        values[at] = value;
    }
    Ok(render_spend(&values))
}

fn extract(cfg: &Config, argv: &[String], dir: &Path) -> Result<String, String> {
    let mut words = substituted(argv, &[(RUN_DIR_TOKEN, dir.as_os_str())]);
    let program = Program::consumer("DELEGATION_KIT_FOREIGN_SPEND_CMD", program_word(words.remove(0)));
    match proc::run_bounded_capture_stopped(&program, &words, cfg.timeout, Some(Path::new(&cfg.repo)), cfg.budget.stop)? {
        None => Err(format!("timeout after {}s", cfg.timeout)),
        Some((0, out)) => parse_spend(&out),
        Some((code, _)) => Err(format!("exited {}", code)),
    }
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the spend extractor runs after a spawned
// turn's post-turn command and shape check and before its clone is removed; a fault leaves every
// field `-` and the verdict as it was, told by one notice on standard error
fn spend(cfg: &Config, arm: &str, adapter: &str, dir: &Path) -> String {
    let argv = argv_of(&cfg.spend, adapter);
    if argv.is_empty() {
        return unspent();
    }
    extract(cfg, &argv, dir).unwrap_or_else(|why| {
        eprintln!("{}: spend: {}: {}", arm, adapter, why);
        unspent()
    })
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — the post-turn command runs after a spawned
// turn's stop and before anything reads or removes its tree; a fault leaves the verdict as it was,
// told by one notice on standard error
fn post_turn(cfg: &Config, arm: &str, adapter: &str, dir: &Path, key: &str) {
    if let Some(why) = post_turn_fault(cfg, adapter, dir, key) {
        eprintln!("{}: post-turn: {}: {}", arm, adapter, why);
    }
}

fn post_turn_fault(cfg: &Config, adapter: &str, dir: &Path, key: &str) -> Option<String> {
    let argv = argv_of(&cfg.post_turn, adapter);
    if argv.is_empty() {
        return None;
    }
    let words = substituted(&argv, &[(RUN_DIR_TOKEN, dir.as_os_str()), (KEY_TOKEN, OsStr::new(key))]);
    command_fault(cfg, "DELEGATION_KIT_FOREIGN_POST_TURN_CMD", words)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the outbound check runs after the record
// is written and before the spawn, and any fault of its refuses the send
fn outbound_fault(cfg: &Config, adapter: &str, dir: &Path, workspace: &Path) -> Option<String> {
    let argv = argv_of(&cfg.outbound, adapter);
    if argv.is_empty() {
        return None;
    }
    let words = substituted(&argv, &[(RUN_DIR_TOKEN, dir.as_os_str()), (WORKSPACE_TOKEN, workspace.as_os_str())]);
    command_fault(cfg, "DELEGATION_KIT_FOREIGN_OUTBOUND_CMD", words)
}

fn command_fault(cfg: &Config, knob: &'static str, mut words: Vec<OsString>) -> Option<String> {
    let program = Program::consumer(knob, program_word(words.remove(0)));
    match proc::run_bounded_stopped_in(&program, &words, Some(Path::new(&cfg.repo)), cfg.timeout, cfg.budget.stop) {
        Ok(Some(0)) => None,
        Ok(Some(code)) => Some(format!("exited {}", code)),
        Ok(None) => Some(format!("timeout after {}s", cfg.timeout)),
        Err(proc::BoundedError::Spawn(e)) => Some(format!("cannot run {}: {}", program.invocation(), e)),
        Err(proc::BoundedError::Wait) => Some(format!("cannot wait for {}", program.invocation())),
    }
}

// spec: delegation-kit/SPEC.md §Layout and configuration — every token substitutes inside a word in
// one pass over it, so a value holding a token's text is never re-expanded and a value that is not
// UTF-8 keeps its bytes; a token the table holds no value for is left as written
pub fn substituted(words: &[String], table: &[(&str, &OsStr)]) -> Vec<OsString> {
    words
        .iter()
        .map(|w| {
            let mut out = OsString::new();
            let mut rest = w.as_str();
            while let Some((at, token, value)) =
                table.iter().filter_map(|(t, v)| rest.find(t).map(|at| (at, *t, *v))).min_by_key(|(at, _, _)| *at)
            {
                out.push(&rest[..at]);
                out.push(value);
                rest = &rest[at + token.len()..];
            }
            out.push(rest);
            out
        })
        .collect()
}

// spec: delegation-kit/SPEC.md §Layout and configuration — the program word is resolved as a name,
// so a substituted value that is not UTF-8 is spelled lossily there alone
pub fn program_word(word: OsString) -> String {
    word.into_string().unwrap_or_else(|w| w.to_string_lossy().into_owned())
}

fn substitute(words: &[String], prompt: &Path, id: Option<&str>, pair: &Pair, confine: &Confine) -> Vec<OsString> {
    let held = [
        (SESSION_TOKEN, id),
        (MODEL_TOKEN, pair.model.as_deref()),
        (EFFORT_TOKEN, pair.effort.as_deref()),
        (SANDBOX_TOKEN, confine.word.as_deref()),
    ];
    let mut table = vec![(PROMPT_TOKEN, prompt.as_os_str())];
    table.extend(held.iter().filter_map(|(token, value)| value.map(|v| (*token, OsStr::new(v)))));
    substituted(words, &table)
}

fn resume_clause(key: &str) -> String {
    format!("OK — resumable: --foreign-resume {} <prompt-file>", key)
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — `session.txt`, the binding a resume reads:
// one line of `adapter= mode= class= model= effort= sandbox= confine= base= chosen= turn= id=`
// fields, `-` or an absent field for one the open held no value for
#[derive(Debug, PartialEq)]
struct Session {
    adapter: String,
    sweep: bool,
    pair: Pair,
    confine: Confine,
    base: String,
    chosen: bool,
    turn: u32,
    id: Option<String>,
}

impl Session {
    fn render(&self) -> String {
        format!(
            "adapter={} mode={} class={} model={} effort={} sandbox={} confine={} base={} chosen={} turn={} id={}\n",
            self.adapter,
            mode_name(self.sweep),
            dash(&self.pair.class),
            dash(&self.pair.model),
            dash(&self.pair.effort),
            dash(&self.confine.policy),
            dash(&self.confine.word),
            self.base,
            if self.chosen { "yes" } else { "-" },
            self.turn,
            self.id.as_deref().unwrap_or("-")
        )
    }

    fn parse(text: &str) -> Result<Session, String> {
        let field = |name: &str| {
            text.split_whitespace()
                .find_map(|f| f.strip_prefix(name).and_then(|r| r.strip_prefix('=')))
                .filter(|v| !v.is_empty())
                .ok_or(format!("no {} field", name))
        };
        let sweep = match field("mode")? {
            "audit" => false,
            "sweep" => true,
            m => return Err(format!("mode '{}' is neither audit nor sweep", m)),
        };
        let turn = field("turn")?;
        let held = |name: &str| field(name).ok().filter(|v| *v != "-").map(str::to_string);
        Ok(Session {
            adapter: field("adapter")?.to_string(),
            sweep,
            pair: Pair { class: held("class"), model: held("model"), effort: held("effort") },
            confine: Confine { policy: held("sandbox"), word: held("confine") },
            base: field("base")?.to_string(),
            chosen: held("chosen").is_some(),
            turn: turn.parse().map_err(|_| format!("turn '{}' is not a count", turn))?,
            id: Some(field("id")?).filter(|i| *i != "-").map(str::to_string),
        })
    }
}

// spec: delegation-kit/SPEC.md §Resuming a session — the returns' stems, in rotation order
const VERDICT: &str = "verdict";
const REPORT: &str = "report";
const STDERR: &str = "stderr";
const RETURNS: [&str; 3] = [VERDICT, REPORT, STDERR];

fn returned(stem: &str) -> String {
    format!("{}.txt", stem)
}

// spec: delegation-kit/SPEC.md §Resuming a session — every turn's return survives a new open only
// as long as its session does: a new run under the key starts from no rotated report
fn clear_returns(dir: &Path) {
    for f in RETURNS.map(returned).into_iter().chain(["change.patch", "refs.txt", "sent.txt", "outbound.txt"].map(String::from)) {
        let _ = std::fs::remove_file(dir.join(f));
    }
    for (name, is_dir) in walk::list_dir(dir).unwrap_or_default() {
        let rotated = RETURNS.iter().any(|stem| {
            name.strip_prefix(stem)
                .and_then(|r| r.strip_prefix('.'))
                .and_then(|r| r.strip_suffix(".txt"))
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        if rotated && !is_dir {
            let _ = std::fs::remove_file(dir.join(name));
        }
    }
}

// spec: delegation-kit/SPEC.md §The keyed verdict — the refusal a PAUSE becomes: the keyed line
// from its `used=` field on
fn paused(keyed: &verdict::Keyed) -> String {
    format!("budget: {}", keyed.line.find("used=").map_or(keyed.line.as_str(), |at| &keyed.line[at..]))
}

// spec: delegation-kit/SPEC.md §The keyed verdict — a spawned turn ending FAILED on a non-zero exit,
// the bound's expiry, a lost status or an empty audit report hands its run directory to a producer
// carrying `@FAILED_RUN@`
fn after_failed_turn(cfg: &KeyedConfig, adapter: &str, dir: &Path, exit: &str, why: &str) -> bool {
    if exit == "-" || (exit == "0" && why != EMPTY_REPORT) || !verdict::reads_failed_turns(cfg, adapter) {
        return false;
    }
    let Some(path) = verdict::snapshot_of(cfg, adapter) else { return false };
    verdict::produce(cfg, adapter, &path, Some(dir.as_os_str()));
    true
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — one snapshot entry: the fields the
// second walk compares, and for a file the hash the record lists; an entry the shape refuses is
// kept with its reason, so a walk after the spawn reads it as a difference
#[derive(Debug, PartialEq, Clone)]
struct Entry {
    path: String,
    kind: Kind,
    size: u64,
    modified: Option<std::time::SystemTime>,
    perms: Option<std::fs::Permissions>,
}

#[derive(Debug, PartialEq, Clone)]
enum Kind {
    Dir,
    File(String),
    Refused(String),
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a refused entry keeps its raw path, the
// one entries sort and compare by, and its reason spells that path on one line
fn refused(path: String, why: &str) -> Entry {
    let why = format!("{}: {}", one_line(&path), why);
    Entry { path, kind: Kind::Refused(why), size: 0, modified: None, perms: None }
}

pub(crate) fn one_line(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { c.escape_default().to_string() } else { c.to_string() }).collect()
}

fn displayed(p: &Path) -> String {
    one_line(&walk::escaped_os(p.as_os_str()))
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — what git takes as a repository: an entry
// named `.git`, case-folded where the filesystem resolves `.git` to it by file identity, or a
// directory holding `HEAD` beside `objects` and `refs`, or beside `commondir`
fn git_entry(at: &Path, name: &str, dir: bool) -> Option<&'static str> {
    if name.eq_ignore_ascii_case(".git") && (name == ".git" || crate::guard::host::same_file(at, at.with_file_name(".git"))) {
        return Some("named .git");
    }
    let has = |n: &str| at.join(n).symlink_metadata().is_ok();
    (dir && has("HEAD") && ((has("objects") && has("refs")) || has("commondir"))).then_some("the layout of a git directory")
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the walk follows no link and descends no
// `.git`, and its entries sort in byte order of their paths, `.` the workspace itself
fn snapshot(root: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    walk::walk_unfollowed(root, &mut |rel, at, met| {
        let meta = match met {
            walk::Met::Meta(m) => m,
            walk::Met::Unreadable(why) => {
                out.push(refused(rel.to_string(), &why));
                return false;
            }
            walk::Met::NotUtf8 => {
                out.push(refused(rel.to_string(), "a name that is not UTF-8"));
                return false;
            }
        };
        let kind = meta.file_type();
        let entry = Entry { path: rel.to_string(), kind: Kind::Dir, size: meta.len(), modified: meta.modified().ok(), perms: Some(meta.permissions()) };
        let name = match rel {
            "." => at.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
            _ => rel.rsplit('/').next().unwrap_or_default(),
        };
        let refusal = if rel.contains(['\n', '\r']) {
            Some("a name carrying a line break")
        } else if let Some(why) = git_entry(at, name, kind.is_dir()) {
            Some(why)
        } else if kind.is_symlink() {
            Some("a link")
        } else if !kind.is_file() && !kind.is_dir() {
            Some("neither a regular file nor a directory")
        } else {
            None
        };
        if let Some(why) = refusal {
            out.push(refused(entry.path, why));
            return false;
        }
        if kind.is_dir() {
            out.push(entry);
            return true;
        }
        out.push(match std::fs::read(at) {
            Ok(bytes) => Entry { kind: Kind::File(crate::sha256::hex(&bytes)), size: bytes.len() as u64, ..entry },
            Err(e) => refused(entry.path, &format!("unreadable ({})", e)),
        });
        false
    });
    out.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    out
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the path a write is named by, on one line:
// the first in byte order added, removed or changed beyond a directory's own time and size, else the
// first directory whose time or size moved, since an entry's write also moves its parent's
fn first_difference(before: &[Entry], after: &[Entry]) -> Option<String> {
    parted(before, after, true).or_else(|| parted(before, after, false)).map(|p| one_line(&p))
}

fn parted(before: &[Entry], after: &[Entry], loose: bool) -> Option<String> {
    let same = |x: &Entry, y: &Entry| {
        x.path == y.path
            && x.kind == y.kind
            && x.perms == y.perms
            && ((loose && x.kind == Kind::Dir) || (x.size == y.size && x.modified == y.modified))
    };
    let (mut b, mut a) = (before.iter().peekable(), after.iter().peekable());
    loop {
        match (b.peek(), a.peek()) {
            (None, None) => return None,
            (Some(x), Some(y)) if same(x, y) => {
                b.next();
                a.next();
            }
            (Some(x), Some(y)) => return Some(if x.path.as_bytes() <= y.path.as_bytes() { &x.path } else { &y.path }.clone()),
            (Some(x), None) => return Some(x.path.clone()),
            (None, Some(y)) => return Some(y.path.clone()),
        }
    }
}

struct Workspace {
    root: PathBuf,
    snapshot: Vec<Entry>,
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the shape, checked before the budget
// read: a readable plain directory, itself no git directory, holding the run's directory resolved
// physically nowhere under it
fn workspace_shape(cfg: &Config, a: &Args, operand: &str) -> Result<Workspace, String> {
    let root = walk::physical_against_path(&cfg.here, operand);
    let shown = displayed(&root);
    let unreadable = || format!("{} is not a readable directory", shown);
    if !root.is_dir() {
        return Err(unreadable());
    }
    if let Some(why) = git_entry(&root, root.file_name().and_then(|n| n.to_str()).unwrap_or_default(), true) {
        return Err(format!("{}: {}", shown, why));
    }
    let run_dir = walk::physical_against_path(&cfg.here, &run_dir(cfg, &a.key).display().to_string());
    if run_dir.starts_with(&root) {
        return Err(format!("the run's directory {} lies at or under it", displayed(&run_dir)));
    }
    let snapshot = snapshot(&root);
    if let Some(why) = snapshot.iter().find_map(|e| match &e.kind {
        Kind::Refused(_) if e.path == "." => Some(unreadable()),
        Kind::Refused(why) => Some(why.clone()),
        _ => None,
    }) {
        return Err(why);
    }
    Ok(Workspace { root, snapshot })
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — `sent.txt`: the prompt's line, then one
// line per regular file in byte order of its path
fn record(prompt: &[u8], snapshot: &[Entry]) -> String {
    let mut out = format!("prompt {} {}\n", crate::sha256::hex(prompt), prompt.len());
    for e in snapshot {
        if let Kind::File(hash) = &e.kind {
            out.push_str(&format!("file {} {} {}\n", hash, e.size, e.path));
        }
    }
    out
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the outbound scan, run only where the
// adapter names a list: a hit writes `outbound.txt` and refuses, and a fault refuses unrecorded
fn outbound_scanned(cfg: &Config, adapter: &str, dir: &Path, prompt: &[u8], w: &Workspace) -> Option<String> {
    let refs = argv_of(&cfg.outbound_refs, adapter);
    let lists = match outbound_scan::lists(&cfg.repo, &argv_of(&cfg.outbound_terms, adapter), &argv_of(&cfg.outbound_patterns, adapter)) {
        Ok(Some(l)) => l,
        Ok(None) if refs.is_empty() => return None,
        Ok(None) => return Some(format!("DELEGATION_KIT_FOREIGN_OUTBOUND_REFS names adapter '{}', for which no list is named", adapter)),
        Err(why) => return Some(why),
    };
    let mut exemption = match outbound_scan::Exemption::resolved(&cfg.repo, &refs) {
        Ok(e) => e,
        Err(why) => return Some(why),
    };
    let entries: Vec<outbound_scan::Listed> = w
        .snapshot
        .iter()
        .map(|e| outbound_scan::Listed { path: &e.path, hash: if let Kind::File(h) = &e.kind { Some(h.as_str()) } else { None } })
        .collect();
    let records = match outbound_scan::scan(&lists, prompt, &w.root, &entries, cfg.inflate_cap, &mut |b: &[u8]| exemption.holds(b)) {
        Ok(r) if r.is_empty() => return None,
        Ok(r) => r,
        Err(why) => return Some(why),
    };
    let file = walk::child(dir, "outbound.txt");
    if let Err(e) = std::fs::write(&file, records.iter().map(|r| format!("{}\n", r)).collect::<String>()) {
        return Some(format!("cannot write {}: {}", file.display(), e));
    }
    Some(format!("{} hit(s), see outbound.txt", records.len()))
}

const NOT_RESUMABLE_IN_WORKSPACE: &str = "OK — not resumable (a workspace run opens no session)";

// spec: delegation-kit/SPEC.md §A caller-given workspace — the record, the outbound scan and check, the spawn in the workspace
// under a ceiling at its parent, the second walk, and a third after a configured extractor; no
// clone, no git and no cleanup
fn in_workspace(cfg: &Config, mut run: Run, w: &Workspace, argv: &[String], pair: &Pair, confine: &Confine, prompt: &Path) -> Verdict {
    let a = run.args;
    let sent = walk::child(&run.dir, "sent.txt");
    let bytes = match std::fs::read(prompt) {
        Ok(b) => b,
        Err(e) => return run.failed(&format!("cannot read the prompt file {}: {}", prompt.display(), e)),
    };
    let written = record(&bytes, &w.snapshot);
    if let Err(e) = std::fs::write(&sent, &written) {
        let _ = std::fs::remove_file(&sent);
        return run.failed(&format!("workspace: cannot write the record {}: {}", sent.display(), e));
    }
    if let Some(why) = outbound_scanned(cfg, &a.adapter, &run.dir, &bytes, w) {
        let _ = std::fs::remove_file(&sent);
        return run.failed(&format!("outbound: {}", why));
    }
    let checked = !argv_of(&cfg.outbound, &a.adapter).is_empty();
    // spec: delegation-kit/SPEC.md §A caller-given workspace — after the check the record is re-read
    // against the bytes written, then the prompt re-hashed against the record's prompt line, since
    // either can sit outside the workspace the walk compares
    let record_moved = || {
        (std::fs::read(&sent).ok().as_deref() != Some(written.as_bytes())).then(|| "outbound check changed the record".to_string())
    };
    let prompt_moved = || {
        let recorded = written.lines().next().and_then(|l| l.split(' ').nth(1));
        let now = std::fs::read(prompt).map(|b| crate::sha256::hex(&b)).ok();
        (now.is_none() || now.as_deref() != recorded).then(|| "outbound check changed the prompt".to_string())
    };
    let refused = outbound_fault(cfg, &a.adapter, &run.dir, &w.root).map(|why| format!("outbound: {}", why)).or_else(|| {
        checked
            .then(|| first_difference(&w.snapshot, &snapshot(&w.root)))
            .flatten()
            .map(|p| format!("workspace: outbound check wrote {}", p))
            .or_else(|| checked.then(record_moved).flatten())
            .or_else(|| checked.then(prompt_moved).flatten())
    });
    if let Some(why) = refused {
        let _ = std::fs::remove_file(&sent);
        return run.failed(&why);
    }
    let report = run.dir.join(returned(REPORT));
    let stderr = run.dir.join(returned(STDERR));
    let mut words = substitute(argv, prompt, None, pair, confine);
    let s = Spawn {
        program: Program::consumer("DELEGATION_KIT_FOREIGN_ADAPTERS", program_word(words.remove(0))),
        words,
        tree: &w.root,
        prompt,
        report: &report,
        stderr: &stderr,
        timeout: cfg.timeout,
        stop: cfg.budget.stop,
        set: vec![proc::ceiling_ahead(w.root.parent().unwrap_or(&w.root))],
    };
    let status = match spawn(&s) {
        Ok(ran) => {
            run.wall = ran.elapsed.as_millis().to_string();
            ran.waited
        }
        Err(e) => {
            let _ = std::fs::remove_file(&sent);
            return run.failed(&format!("spawn: {}", e));
        }
    };
    run.report = Some(report);
    run.sent = Some(sent);
    run.exit = exit_word(&status);
    post_turn(cfg, "foreign-run", &a.adapter, &run.dir, &a.key);
    if let Some(path) = first_difference(&w.snapshot, &snapshot(&w.root)) {
        run.spend = spend(cfg, "foreign-run", &a.adapter, &run.dir);
        return run.line(&format!("REFUSED (workspace wrote: {})", path), 1);
    }
    let done = judged(cfg, &status, false, &run.dir.join(returned(REPORT)));
    run.spend = spend(cfg, "foreign-run", &a.adapter, &run.dir);
    let walked = |ran: bool| ran.then(|| first_difference(&w.snapshot, &snapshot(&w.root))).flatten();
    let mut wrote = walked(!argv_of(&cfg.spend, &a.adapter).is_empty()).map(|p| format!("extractor wrote {}", p));
    let produced = done.as_ref().is_err_and(|why| after_failed_turn(&cfg.budget, &a.adapter, &run.dir, &run.exit, why));
    if wrote.is_none() {
        wrote = walked(produced).map(|p| format!("usage producer wrote {}", p));
    }
    let done = match (done, wrote) {
        (done, None) => done,
        (Ok(()), Some(w)) => Err(format!("workspace: {}", w)),
        (Err(why), Some(w)) => Err(format!("{}; and workspace: {}", why, w)),
    };
    if let Err(why) = done {
        return run.failed(&why);
    }
    if argv_of(&cfg.resume, &a.adapter).is_empty() {
        return run.line("OK", 0);
    }
    run.line(NOT_RESUMABLE_IN_WORKSPACE, 0)
}

fn foreign_run(cfg: &Config, a: &Args) -> Verdict {
    let dir = run_dir(cfg, &a.key);
    let mut run =
        Run { args: a, class: None, sandbox: None, dir, budget: "-", exit: "-".to_string(), wall: "-".to_string(), spend: unspent(), report: None, patch: None, sent: None, commit: None, verdict: None };
    let argv = argv_of(&cfg.adapters, &a.adapter);
    if argv.is_empty() {
        return run.failed(&format!("no adapter '{}' is configured in DELEGATION_KIT_FOREIGN_ADAPTERS", a.adapter));
    }
    let pair = match resolve(cfg, a) {
        Ok(p) => p,
        Err(why) => return run.failed(&format!("class: {}", why)),
    };
    run.class = pair.class.clone();
    let confine = match confine(cfg, a) {
        Ok(c) => c,
        Err(why) => return run.failed(&format!("sandbox: {}", why)),
    };
    run.sandbox = confine.policy.clone();
    let prompt = PathBuf::from(walk::abs_against(&cfg.here, &a.prompt));
    if std::fs::File::open(&prompt).is_err() || !prompt.is_file() {
        return run.failed(&format!("cannot read the prompt file {}", prompt.display()));
    }
    let tree = walk::child(&run.dir, "tree");
    let session = walk::child(&run.dir, "session.txt");
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — an open session and a clone an earlier
    // refusal kept are each never overwritten
    if session.exists() {
        return run.failed(&format!(
            "an open session occupies {}; answer it with --foreign-resume {} <prompt-file>, or end it with --foreign-resume {} --close",
            run.dir.display(),
            a.key,
            a.key
        ));
    }
    if tree.exists() {
        return run.failed(&format!(
            "a kept clone occupies {}; inspect and remove it, or pass another --key",
            tree.display()
        ));
    }
    let workspace = match a.workspace.as_deref().map(|w| workspace_shape(cfg, a, w)).transpose() {
        Ok(w) => w,
        Err(why) => return run.failed(&format!("workspace: {}", why)),
    };
    if workspace.is_none() && !argv_of(&cfg.resume, &a.adapter).is_empty() {
        if let Err(why) = session_place(&session) {
            return run.failed(&why);
        }
    }
    if a.commit.is_some() {
        let forms = [("DELEGATION_KIT_FOREIGN_ADAPTERS", &argv), ("DELEGATION_KIT_FOREIGN_RESUME", &argv_of(&cfg.resume, &a.adapter))];
        for (knob, form) in forms {
            if let Err(why) = form_from_the_commit(cfg, &run.dir, knob, substitute(form, &prompt, None, &pair, &confine)) {
                return run.failed(&format!("program: {}", why));
            }
        }
    }
    let commit = match workspace {
        Some(_) => None,
        None => match commit_id(&cfg.repo, a.commit.as_deref().unwrap_or("HEAD")) {
            Ok(id) => Some(id),
            Err(why) => return run.failed(&format!("commit: {}", why)),
        },
    };
    run.commit = commit.clone();
    // spec: delegation-kit/SPEC.md §The keyed verdict — read after the pre-spawn checks and before
    // anything is written, so a paused run leaves no scratch and holds no key
    let keyed = verdict::keyed(&cfg.budget, &a.adapter);
    run.budget = keyed.word;
    // spec: delegation-kit/SPEC.md §A caller-given workspace — the usage producer the read ran is the
    // caller's, so a write of its into the workspace is read by a walk and fails the run unspawned
    let produced = workspace.as_ref().filter(|_| verdict::produces(&cfg.budget, &a.adapter));
    if let Some(path) = produced.and_then(|w| first_difference(&w.snapshot, &snapshot(&w.root))) {
        return run.failed(&format!("workspace: usage producer wrote {}", path));
    }
    if keyed.code == 1 {
        return run.failed(&paused(&keyed));
    }
    if let Err(e) = walk::make_scratch(&cfg.base) {
        return run.failed(&format!("cannot create the scratch dir {}: {}", cfg.base, e));
    }
    if let Err(e) = std::fs::create_dir_all(&run.dir) {
        return run.failed(&format!("cannot create {}: {}", run.dir.display(), e));
    }
    let report = run.dir.join(returned(REPORT));
    let stderr = run.dir.join(returned(STDERR));
    let patch = walk::child(&run.dir, "change.patch");
    clear_returns(&run.dir);
    run.verdict = Some(run.dir.join(returned(VERDICT)));
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — each verdict from here on is rendered,
    // and so written, before the clone it judges is removed
    let removed = |v: Verdict| {
        let _ = std::fs::remove_dir_all(&tree);
        v
    };
    if let Some(w) = &workspace {
        return in_workspace(cfg, run, w, &argv, &pair, &confine, &prompt);
    }
    let base = commit.unwrap_or_default();
    if let Err(e) = clone(&cfg.repo, &tree, &base) {
        return removed(run.failed(&format!("clone: {}", e)));
    }
    let before = match refs(&tree) {
        Ok(r) => r,
        Err(e) => return removed(run.failed(&format!("clone: {}", e))),
    };
    let mut words = substitute(&argv, &prompt, None, &pair, &confine);
    let s = Spawn {
        program: Program::consumer("DELEGATION_KIT_FOREIGN_ADAPTERS", program_word(words.remove(0))),
        words,
        tree: &tree,
        prompt: &prompt,
        report: &report,
        stderr: &stderr,
        timeout: cfg.timeout,
        stop: cfg.budget.stop,
        set: Vec::new(),
    };
    let status = match spawn(&s) {
        Ok(ran) => {
            run.wall = ran.elapsed.as_millis().to_string();
            ran.waited
        }
        Err(e) => return removed(run.failed(&format!("spawn: {}", e))),
    };
    run.report = Some(report.clone());
    run.exit = exit_word(&status);
    post_turn(cfg, "foreign-run", &a.adapter, &run.dir, &a.key);
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — a refusal outranks a failure: the kept
    // clone is the evidence either way
    if let Err(why) = shape(&tree, &before, a.sweep) {
        run.spend = spend(cfg, "foreign-run", &a.adapter, &run.dir);
        return run.line(&format!("REFUSED ({}) — clone kept at {}", why, tree.display()), 1);
    }
    let done = judged(cfg, &status, a.sweep, &report).and_then(|()| {
        if a.sweep {
            run.patch = write_patch(&tree, &base, &patch).map_err(|e| format!("the sweep's change is unreadable: {}", e))?;
        }
        Ok(())
    });
    run.spend = spend(cfg, "foreign-run", &a.adapter, &run.dir);
    if let Err(why) = done {
        after_failed_turn(&cfg.budget, &a.adapter, &run.dir, &run.exit, &why);
        return removed(run.failed(&why));
    }
    let form = argv_of(&cfg.resume, &a.adapter);
    if form.is_empty() {
        return removed(run.line("OK", 0));
    }
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — the cleanup, or the session: a resumable
    // adapter's `OK` keeps the clone and records the binding beside it
    let marker = argv_of(&cfg.markers, &a.adapter).into_iter().next();
    let id = marker.as_deref().and_then(|m| session_id(m, &[&report, &stderr]));
    let not_resumable = |why: String| removed(run.line(&format!("OK — not resumable ({})", why), 0));
    if id.is_none() && form.iter().any(|w| w.contains(SESSION_TOKEN)) {
        return not_resumable(format!(
            "no session id followed the marker '{}' in the turn's output",
            marker.unwrap_or_default()
        ));
    }
    let binding = Session { adapter: a.adapter.clone(), sweep: a.sweep, pair, confine, base, chosen: a.commit.is_some(), turn: 1, id };
    let recorded = std::fs::write(walk::child(&run.dir, "refs.txt"), &before)
        .and_then(|()| std::fs::write(&session, binding.render()));
    if let Err(e) = recorded {
        let _ = std::fs::remove_file(&session);
        return not_resumable(format!("cannot record the session: {}", e));
    }
    run.line(&resume_clause(&a.key), 0)
}

struct Turn<'a> {
    key: &'a str,
    adapter: String,
    mode: &'static str,
    class: String,
    sandbox: String,
    turn: String,
    budget: &'static str,
    exit: String,
    wall: String,
    spend: String,
    report: Option<PathBuf>,
    patch: Option<PathBuf>,
    commit: String,
    verdict: Option<PathBuf>,
}

impl<'a> Turn<'a> {
    // spec: delegation-kit/SPEC.md §Resuming a session — a field the arm could not read before the
    // spawn reads `-`
    fn unread(key: &'a str) -> Self {
        Turn {
            key,
            adapter: "-".to_string(),
            mode: "-",
            class: "-".to_string(),
            sandbox: "-".to_string(),
            turn: "-".to_string(),
            budget: "-",
            exit: "-".to_string(),
            wall: "-".to_string(),
            spend: unspent(),
            report: None,
            patch: None,
            commit: "-".to_string(),
            verdict: None,
        }
    }

    fn line(&self, verdict: &str, code: i32) -> Verdict {
        let v = Verdict {
            line: render(
                "foreign-resume",
                &[
                    field("adapter", &self.adapter),
                    field("mode", self.mode),
                    field("class", &self.class),
                    field("sandbox", &self.sandbox),
                    field("key", self.key),
                    field("turn", &self.turn),
                    field("budget", self.budget),
                    field("exit", &self.exit),
                    field("wall_ms", &self.wall),
                    self.spend.clone(),
                    field("report", show(&self.report)),
                    field("patch", show(&self.patch)),
                    field("commit", &self.commit),
                ],
                verdict,
            ),
            code,
        };
        recorded("foreign-resume", &self.verdict, v)
    }

    fn failed(&self, why: &str) -> Verdict {
        self.line(&format!("FAILED ({})", why), exit::FAILED)
    }
}

// spec: delegation-kit/SPEC.md §Resuming a session — every turn writes this file after it is paid for,
// so a link the rewrite refuses fails before the spawn, the opening one included
fn session_place(session: &Path) -> Result<(), String> {
    crate::marker::target(session).map(|_| ()).map_err(|e| format!("{} (GATE_SDK_TMP_DIR places the session)", e))
}

// spec: delegation-kit/SPEC.md §Resuming a session — the next turn, in the kept clone and the same
// vendor session: `OK` and `FAILED` advance the turn and keep the session, `REFUSED` ends it
fn foreign_resume(cfg: &Config, key: &str, prompt: &str) -> Verdict {
    let dir = run_dir(cfg, key);
    let session_path = walk::child(&dir, "session.txt");
    let mut t = Turn::unread(key);
    let Ok(text) = std::fs::read_to_string(&session_path) else {
        return t.failed(&format!("no open session under {}", dir.display()));
    };
    if let Err(why) = session_place(&session_path) {
        return t.failed(&why);
    }
    let s = match Session::parse(&text) {
        Ok(s) => s,
        Err(e) => return t.failed(&format!("{} is unreadable: {}", session_path.display(), e)),
    };
    t.adapter = s.adapter.clone();
    t.mode = mode_name(s.sweep);
    t.class = dash(&s.pair.class).to_string();
    t.sandbox = dash(&s.confine.policy).to_string();
    t.turn = s.turn.to_string();
    t.commit = s.base.clone();
    let prompt = PathBuf::from(walk::abs_against(&cfg.here, prompt));
    if std::fs::File::open(&prompt).is_err() || !prompt.is_file() {
        return t.failed(&format!("cannot read the prompt file {}", prompt.display()));
    }
    if argv_of(&cfg.adapters, &s.adapter).is_empty() {
        return t.failed(&format!("no adapter '{}' is configured in DELEGATION_KIT_FOREIGN_ADAPTERS", s.adapter));
    }
    let form = argv_of(&cfg.resume, &s.adapter);
    if form.is_empty() {
        return t.failed(&format!("adapter '{}' has no resume form in DELEGATION_KIT_FOREIGN_RESUME", s.adapter));
    }
    if s.id.is_none() && form.iter().any(|w| w.contains(SESSION_TOKEN)) {
        return t.failed(&format!("the session recorded no id, and adapter '{}' resumes by id", s.adapter));
    }
    // spec: delegation-kit/SPEC.md §Resuming a session — the turn runs on the pair the open
    // recorded, so a form asking for a half the session holds none of fails before the spawn
    for (token, held) in [(MODEL_TOKEN, &s.pair.model), (EFFORT_TOKEN, &s.pair.effort)] {
        if held.is_none() && form.iter().any(|w| w.contains(token)) {
            return t.failed(&format!(
                "class: the session recorded none for {}, which adapter '{}' resumes with",
                token, s.adapter
            ));
        }
    }
    // spec: delegation-kit/SPEC.md §Resuming a session — the turn runs under the confinement word the
    // open recorded, so a form asking for one the session holds none of fails before the spawn
    if s.confine.word.is_none() && form.iter().any(|w| w.contains(SANDBOX_TOKEN)) {
        return t.failed(&format!(
            "sandbox: the session recorded no confinement word for {}, which adapter '{}' resumes with",
            SANDBOX_TOKEN, s.adapter
        ));
    }
    // spec: delegation-kit/SPEC.md §Resuming a session — a form carrying no token under a recorded
    // policy runs a literal the line would not name, so it fails before the spawn
    if let (Some(p), false) = (&s.confine.policy, form.iter().any(|w| w.contains(SANDBOX_TOKEN))) {
        return t.failed(&format!(
            "sandbox: the session recorded the policy '{}', and adapter '{}' resumes with a form carrying no {}",
            p, s.adapter, SANDBOX_TOKEN
        ));
    }
    let tree = walk::child(&dir, "tree");
    if !tree.is_dir() {
        return t.failed(&format!("the session's clone {} is missing", tree.display()));
    }
    let before = match std::fs::read(walk::child(&dir, "refs.txt")) {
        Ok(b) => b,
        Err(e) => return t.failed(&format!("cannot read {}: {}", walk::child(&dir, "refs.txt").display(), e)),
    };
    if s.chosen {
        let words = substitute(&form, &prompt, s.id.as_deref(), &s.pair, &s.confine);
        if let Err(why) = form_from_the_commit(cfg, &dir, "DELEGATION_KIT_FOREIGN_RESUME", words) {
            return t.failed(&format!("program: {}", why));
        }
    }
    // spec: delegation-kit/SPEC.md §Resuming a session — a paused turn precedes the rotation: the
    // counter holds, the previous report stays and the session stays open
    let keyed = verdict::keyed(&cfg.budget, &s.adapter);
    t.budget = keyed.word;
    if keyed.code == 1 {
        return t.failed(&paused(&keyed));
    }
    let report = dir.join(returned(REPORT));
    let stderr = dir.join(returned(STDERR));
    let verdict = dir.join(returned(VERDICT));
    // spec: delegation-kit/SPEC.md §Resuming a session — the verdict rotates first, so a rotation
    // failing part-way leaves no verdict beside a report it did not judge
    for stem in RETURNS {
        let from = dir.join(returned(stem));
        if from.exists() {
            if let Err(e) = std::fs::rename(&from, dir.join(format!("{}.{}.txt", stem, s.turn))) {
                return t.failed(&format!("cannot rotate {}: {}", from.display(), e));
            }
        }
    }
    t.verdict = Some(verdict);
    let next = Session { turn: s.turn + 1, ..s };
    t.turn = next.turn.to_string();
    let advance = |t: &Turn, why: &str| {
        if let Err(e) = super::rewrite::write_over(&session_path, next.render().as_bytes()) {
            return t.failed(&format!("{}; and cannot advance {}: {}", why, session_path.display(), e));
        }
        t.failed(why)
    };
    let mut words = substitute(&form, &prompt, next.id.as_deref(), &next.pair, &next.confine);
    let sp = Spawn {
        program: Program::consumer("DELEGATION_KIT_FOREIGN_RESUME", program_word(words.remove(0))),
        words,
        tree: &tree,
        prompt: &prompt,
        report: &report,
        stderr: &stderr,
        timeout: cfg.timeout,
        stop: cfg.budget.stop,
        set: Vec::new(),
    };
    let status = match spawn(&sp) {
        Ok(ran) => {
            t.wall = ran.elapsed.as_millis().to_string();
            ran.waited
        }
        Err(e) => return advance(&t, &format!("spawn: {}", e)),
    };
    t.report = Some(report.clone());
    t.exit = exit_word(&status);
    post_turn(cfg, "foreign-resume", &t.adapter, &dir, key);
    if let Err(why) = shape(&tree, &before, next.sweep) {
        t.spend = spend(cfg, "foreign-resume", &t.adapter, &dir);
        let _ = std::fs::remove_file(&session_path);
        return t.line(&format!("REFUSED ({}) — session ended, clone kept at {}", why, tree.display()), 1);
    }
    // spec: delegation-kit/SPEC.md §Resuming a session — every spawned sweep turn regenerates the
    // patch, a failed one included, so a session closed after it keeps that turn's change
    let patched = if next.sweep {
        write_patch(&tree, &next.base, &walk::child(&dir, "change.patch"))
            .map(|p| t.patch = p)
            .map_err(|e| format!("the sweep's change is unreadable: {}", e))
    } else {
        Ok(())
    };
    // spec: delegation-kit/SPEC.md §The foreign-vendor run — the extractor runs once the turn's outcome
    // is settled, so the report is judged before it
    let outcome = judged(cfg, &status, next.sweep, &report);
    t.spend = spend(cfg, "foreign-resume", &t.adapter, &dir);
    if let Err(why) = outcome {
        let why = match patched {
            Err(unread) => format!("{}; and {}", why, unread),
            Ok(()) => why,
        };
        after_failed_turn(&cfg.budget, &t.adapter, &dir, &t.exit, &why);
        return advance(&t, &why);
    }
    if let Err(why) = patched {
        return advance(&t, &why);
    }
    if let Err(e) = super::rewrite::write_over(&session_path, next.render().as_bytes()) {
        return t.failed(&format!("cannot advance {}: {}", session_path.display(), e));
    }
    t.line(&resume_clause(key), 0)
}

// spec: delegation-kit/SPEC.md §Resuming a session — `--close` removes the clone and the binding and
// keeps every report and the patch
fn foreign_close(cfg: &Config, key: &str) -> Verdict {
    let dir = run_dir(cfg, key);
    let failed = |why: String| closed(key, &format!("FAILED ({})", why), exit::FAILED);
    if !walk::child(&dir, "session.txt").is_file() {
        return failed(format!("no open session under {}", dir.display()));
    }
    let tree = walk::child(&dir, "tree");
    if tree.exists() {
        if let Err(e) = std::fs::remove_dir_all(&tree) {
            return failed(format!("cannot remove {}: {}", tree.display(), e));
        }
    }
    for f in ["session.txt", "refs.txt"] {
        let p = dir.join(f);
        if p.exists() {
            if let Err(e) = std::fs::remove_file(&p) {
                return failed(format!("cannot remove {}: {}", p.display(), e));
            }
        }
    }
    closed(key, "CLOSED", 0)
}

fn closed(key: &str, verdict: &str, code: i32) -> Verdict {
    Verdict { line: render("foreign-resume", &[field("key", key)], verdict), code }
}

#[cfg(unix)]
fn grace() -> Result<u64, Fault> {
    let grace = walk::knob_scalar("DELEGATION_KIT_FOREIGN_KILL_GRACE").map_err(Fault::refused)?;
    crate::knobs::delegation_kit::kill_grace(&grace).ok_or_else(|| {
        Fault::refused(format!(
            "DELEGATION_KIT_FOREIGN_KILL_GRACE is not an integer from 0 to {}: {}",
            crate::knobs::delegation_kit::KILL_GRACE_MAX,
            grace
        ))
    })
}

// spec: delegation-kit/SPEC.md §The foreign-vendor run — **The stop**: the grace is unread on Windows
#[cfg(windows)]
fn grace() -> Result<u64, Fault> {
    Ok(0)
}

fn empty_audit() -> Result<bool, Fault> {
    match walk::knob_scalar("DELEGATION_KIT_FOREIGN_EMPTY_AUDIT").map_err(Fault::refused)?.as_str() {
        "ok" => Ok(false),
        "fail" => Ok(true),
        other => Err(Fault::refused(format!("DELEGATION_KIT_FOREIGN_EMPTY_AUDIT is not ok|fail: {}", other))),
    }
}

fn inflate_cap() -> Result<usize, Fault> {
    let mib = walk::knob_scalar("DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB").map_err(Fault::refused)?;
    crate::knobs::delegation_kit::inflate_mib(&mib).map(|m| m << 20).ok_or_else(|| {
        Fault::refused(format!(
            "DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB is not an integer from 1 to {}: {}",
            crate::knobs::delegation_kit::INFLATE_MIB_MAX,
            mib
        ))
    })
}

fn config() -> Result<Config, Fault> {
    let here = walk::cwd().map_err(Fault::tool)?;
    let timeout = walk::knob_scalar("DELEGATION_KIT_FOREIGN_TIMEOUT").map_err(Fault::refused)?;
    let timeout: u64 = timeout.parse().map_err(|_| {
        Fault::refused(format!("DELEGATION_KIT_FOREIGN_TIMEOUT is not a positive integer: {}", timeout))
    })?;
    let tmp = walk::knob_scalar("GATE_SDK_TMP_DIR").map_err(Fault::refused)?;
    let base = walk::abs_against(&here, &tmp);
    let repo = walk::toplevel_opt()
        .map_err(Fault::tool)?
        .ok_or_else(|| Fault::refused("not inside a git work tree"))?;
    let budget = KeyedConfig {
        usage: walk::knob_array("DELEGATION_KIT_FOREIGN_USAGE").map_err(Fault::refused)?,
        producers: walk::knob_array("DELEGATION_KIT_FOREIGN_USAGE_CMD").map_err(Fault::refused)?,
        pause: walk::knob_scalar("DELEGATION_KIT_FOREIGN_PAUSE_PCT").map_err(Fault::refused)?,
        pause_long: walk::knob_scalar("DELEGATION_KIT_FOREIGN_PAUSE_PCT_LONG").map_err(Fault::refused)?,
        stale_age: walk::knob_scalar("DELEGATION_KIT_STALE_AGE").map_err(Fault::refused)?,
        timeout,
        stop: proc::Stop { grace: grace()? },
        root: repo.clone(),
    };
    Ok(Config {
        adapters: walk::knob_array("DELEGATION_KIT_FOREIGN_ADAPTERS").map_err(Fault::refused)?,
        resume: walk::knob_array("DELEGATION_KIT_FOREIGN_RESUME").map_err(Fault::refused)?,
        sandbox: walk::knob_array("DELEGATION_KIT_FOREIGN_SANDBOX").map_err(Fault::refused)?,
        markers: walk::knob_array("DELEGATION_KIT_FOREIGN_SESSION_MARKER").map_err(Fault::refused)?,
        harness: walk::knob_array("DELEGATION_KIT_FOREIGN_HARNESS").map_err(Fault::refused)?,
        foreign_tiers: walk::knob_array("DELEGATION_KIT_FOREIGN_TIER_MODEL").map_err(Fault::refused)?,
        classes: walk::knob_array("DELEGATION_KIT_TIER_CLASSES").map_err(Fault::refused)?,
        spend: walk::knob_array("DELEGATION_KIT_FOREIGN_SPEND_CMD").map_err(Fault::refused)?,
        post_turn: walk::knob_array("DELEGATION_KIT_FOREIGN_POST_TURN_CMD").map_err(Fault::refused)?,
        outbound: walk::knob_array("DELEGATION_KIT_FOREIGN_OUTBOUND_CMD").map_err(Fault::refused)?,
        outbound_terms: walk::knob_array("DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS").map_err(Fault::refused)?,
        outbound_patterns: walk::knob_array("DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS").map_err(Fault::refused)?,
        outbound_refs: walk::knob_array("DELEGATION_KIT_FOREIGN_OUTBOUND_REFS").map_err(Fault::refused)?,
        inflate_cap: inflate_cap()?,
        empty_audit_fails: empty_audit()?,
        timeout,
        repo,
        base,
        here,
        budget,
    })
}

pub fn run(argv: &[String]) -> i32 {
    proc::restore_child_status();
    let a = match parse(argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}", e);
            eprintln!("{}", USAGE);
            return exit::USAGE;
        }
    };
    let a = match a {
        Form::Run(a) => a,
        Form::Budget(adapter) => return budget(&adapter),
        Form::Preflight => return preflight(),
    };
    let v = match config() {
        Ok(cfg) => {
            if let Err(e) = class_shape(&cfg, &a) {
                eprintln!("{}", e);
                eprintln!("{}", USAGE);
                return exit::USAGE;
            }
            foreign_run(&cfg, &a)
        }
        Err(e) => {
            Run {
                args: &a,
                class: None,
                sandbox: None,
                dir: PathBuf::new(),
                budget: "-",
                exit: "-".to_string(),
                wall: "-".to_string(), spend: unspent(),
                report: None,
                patch: None,
                sent: None, commit: None,
                verdict: None,
            }
            .failed(&format!("config: {}", e))
        }
    };
    println!("{}", v.line);
    v.code
}

// spec: delegation-kit/SPEC.md §The keyed verdict — the `--budget` form: the adapter's keyed line
// on stdout at the verdict's own exit, no clone and no adapter; an adapter the knobs do not
// configure is a shape refusal
fn budget_form(cfg: &Config, adapter: &str) -> Result<verdict::Keyed, Fault> {
    if argv_of(&cfg.adapters, adapter).is_empty() {
        return Err(Fault::refused(format!(
            "foreign-run: no adapter '{}' is configured in DELEGATION_KIT_FOREIGN_ADAPTERS",
            adapter
        )));
    }
    Ok(verdict::keyed(&cfg.budget, adapter))
}

fn budget(adapter: &str) -> i32 {
    match config().map_err(|e| e.prefixed("foreign-run: config")).and_then(|cfg| budget_form(&cfg, adapter)) {
        Ok(k) => {
            println!("{}", k.line);
            k.code
        }
        Err(e) => {
            eprintln!("{}", e);
            eprintln!("{}", USAGE);
            e.status()
        }
    }
}

// spec: delegation-kit/SPEC.md §The host preflight — every token a configured word substitutes, so a
// program word holding one is skipped rather than resolved
const SUBSTITUTION_TOKENS: &[&str] = &[
    PROMPT_TOKEN,
    SESSION_TOKEN,
    MODEL_TOKEN,
    EFFORT_TOKEN,
    SANDBOX_TOKEN,
    RUN_DIR_TOKEN,
    KEY_TOKEN,
    WORKSPACE_TOKEN,
    verdict::USAGE_TOKEN,
    verdict::FAILED_TOKEN,
];

// spec: delegation-kit/SPEC.md §The host preflight — each table's program words in knob order, then
// adapter order: a line per word that does not resolve, the closing count, and the exit
fn preflight_lines(tables: &[(&str, &[String])], resolves: impl Fn(&str) -> bool) -> (Vec<String>, i32) {
    let (mut out, mut checked, mut skipped) = (Vec::new(), 0usize, 0usize);
    for (knob, table) in tables {
        let mut seen: Vec<&str> = Vec::new();
        for (adapter, _) in table.iter().filter_map(|e| e.split_once('=')) {
            if seen.contains(&adapter) {
                continue;
            }
            seen.push(adapter);
            let Some(word) = argv_of(table, adapter).into_iter().next() else { continue };
            if SUBSTITUTION_TOKENS.iter().any(|t| word.contains(t)) {
                skipped += 1;
                continue;
            }
            checked += 1;
            if !resolves(&word) {
                out.push(format!("foreign-preflight: {} {}: {} does not resolve", knob, adapter, one_line(&word)));
            }
        }
    }
    let skip = if skipped > 0 { format!(", {} skipped", skipped) } else { String::new() };
    let code = if out.is_empty() { 0 } else { 1 };
    out.push(match out.len() {
        0 => format!("foreign-preflight: clean ({} program(s) resolve{})", checked, skip),
        n => format!("foreign-preflight: {} of {} program(s) unresolved{}", n, checked, skip),
    });
    (out, code)
}

fn preflight() -> i32 {
    let cfg = match config() {
        Ok(cfg) => cfg,
        Err(e) => {
            let e = e.prefixed("foreign-run: config");
            eprintln!("{}", e);
            eprintln!("{}", USAGE);
            return e.status();
        }
    };
    let tables: [(&str, &[String]); 6] = [
        ("DELEGATION_KIT_FOREIGN_ADAPTERS", &cfg.adapters),
        ("DELEGATION_KIT_FOREIGN_RESUME", &cfg.resume),
        ("DELEGATION_KIT_FOREIGN_USAGE_CMD", &cfg.budget.producers),
        ("DELEGATION_KIT_FOREIGN_SPEND_CMD", &cfg.spend),
        ("DELEGATION_KIT_FOREIGN_POST_TURN_CMD", &cfg.post_turn),
        ("DELEGATION_KIT_FOREIGN_OUTBOUND_CMD", &cfg.outbound),
    ];
    let (lines, code) = preflight_lines(&tables, |w| proc::resolves_as_spawned_from(w, Path::new(&cfg.repo)));
    for l in lines {
        println!("{}", l);
    }
    code
}

pub fn resume(argv: &[String]) -> i32 {
    proc::restore_child_status();
    let a = match parse_resume(argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}", e);
            eprintln!("{}", RESUME_USAGE);
            return exit::USAGE;
        }
    };
    let v = match (config(), &a.prompt) {
        (Ok(cfg), Some(p)) => foreign_resume(&cfg, &a.key, p),
        (Ok(cfg), None) => foreign_close(&cfg, &a.key),
        (Err(e), Some(_)) => Turn::unread(&a.key).failed(&format!("config: {}", e)),
        (Err(e), None) => closed(&a.key, &format!("FAILED (config: {})", e), exit::FAILED),
    };
    println!("{}", v.line);
    v.code
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn wall(line: &str) -> Option<u128> {
        line.split_whitespace().find_map(|f| f.strip_prefix("wall_ms=")).and_then(|v| v.parse().ok())
    }

    fn unwalled(line: &str) -> String {
        line.split(' ')
            .map(|f| match f.strip_prefix("wall_ms=") {
                Some(v) if !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()) => "wall_ms=N",
                _ => f,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — a status lost to a wait error is a
    // spawned turn: `exit=unknown`, never the unspawned `-`, failing with the wait's own reason
    #[test]
    fn a_lost_status_reads_as_a_spawned_failed_turn() {
        let lost = Waited::Lost("cannot wait for stub: No child processes (os error 10)".to_string());
        assert_eq!(exit_word(&lost), "unknown");
        assert_eq!(outcome(&lost, 5), Err("cannot wait for stub: No child processes (os error 10)".to_string()));
        assert_eq!(exit_word(&Waited::TimedOut), "timeout");
        assert_eq!(outcome(&Waited::TimedOut, 5), Err("timeout after 5s".to_string()));
        assert_eq!((exit_word(&Waited::Exited(3)), outcome(&Waited::Exited(3), 5)), ("3".to_string(), Err("the adapter exited 3".to_string())));
        assert_eq!(outcome(&Waited::Exited(0), 5), Ok(()));
    }

    // spec: delegation-kit/SPEC.md §Testing — a throwaway source repository with one tracked config-
    // format file, so `git config --file` is a stub adapter that writes
    struct Repo {
        root: crate::scratch::Scratch,
    }

    impl Repo {
        fn new(tag: &str) -> Repo {
            let root = crate::scratch::temp(format!("checkwright-foreign-run.{}.{}", tag, std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let src = root.join("src");
            std::fs::create_dir_all(&src).expect("the sandbox must be creatable");
            std::fs::write(src.join("tracked.cfg"), "[a]\n\tb = 1\n").expect("the tracked file");
            std::fs::write(root.join("prompt.md"), "audit the tree\n").expect("the prompt file");
            std::fs::write(root.join("answer.md"), "the answer\n").expect("the answer file");
            for args in [
                &["init", "-q"][..],
                &["add", "tracked.cfg"],
                &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "seed"],
            ] {
                git(&src, args).expect("the source repository must build");
            }
            Repo { root }
        }

        fn cfg(&self, adapters: &[&str], timeout: u64) -> Config {
            self.session_cfg(adapters, &[], &[], timeout)
        }

        fn session_cfg(&self, adapters: &[&str], resume: &[&str], markers: &[&str], timeout: u64) -> Config {
            Config {
                adapters: strings(adapters),
                resume: strings(resume),
                sandbox: Vec::new(),
                markers: strings(markers),
                harness: Vec::new(),
                foreign_tiers: Vec::new(),
                classes: strings(crate::tier::DEFAULT_CLASSES),
                spend: Vec::new(),
                post_turn: Vec::new(),
                outbound: Vec::new(),
                outbound_terms: Vec::new(),
                outbound_patterns: Vec::new(),
                outbound_refs: Vec::new(),
                inflate_cap: crate::gzip::tests::CAP,
                empty_audit_fails: false,
                timeout,
                repo: self.host(&["src"]),
                base: self.host(&["tmp"]),
                here: self.root.display().to_string(),
                budget: KeyedConfig {
                    usage: Vec::new(),
                    producers: Vec::new(),
                    pause: "80".to_string(),
                    pause_long: "95".to_string(),
                    stale_age: "600".to_string(),
                    timeout,
                    stop: proc::Stop { grace: 30 },
                    root: self.host(&["src"]),
                },
            }
        }

        // spec: delegation-kit/SPEC.md §Testing — a snapshot outside the source repository, bound to
        // the adapter: `pct` used, read `age` seconds ago, in a window with an hour left
        fn budgeted(&self, mut cfg: Config, adapter: &str, pct: &str, age: i64) -> Config {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let path = self.root.join("usage.txt");
            let body = format!(
                "five_hour_used_pct={}\nfive_hour_resets_at={}\nupdated_at={}\n",
                pct,
                now + 3600,
                now - age
            );
            std::fs::write(&path, body).expect("the snapshot");
            cfg.budget.usage = vec![format!("{}={}", adapter, path.display())];
            cfg
        }

        fn args(&self, adapter: &str, sweep: bool) -> Args {
            Args {
                adapter: adapter.to_string(),
                prompt: "prompt.md".to_string(),
                sweep,
                class: None,
                sandbox: None,
                key: "prompt".to_string(),
                workspace: None,
                commit: None,
            }
        }

        fn classed(&self, adapter: &str, class: &str) -> Args {
            Args { class: Some(class.to_string()), ..self.args(adapter, false) }
        }

        // spec: delegation-kit/SPEC.md §Testing — a class-taking stub that echoes its argv: adapter
        // `c` on harness `vend`, both tokens inside a word, its resume form carrying them too
        fn class_cfg(&self, rows: &[&str]) -> Config {
            let open = ["c=bash", "c=-c", "c=echo \"session id: c1 $0\"", "c=m=@MODEL@/e=@EFFORT@"];
            let resume = ["c=bash", "c=-c", "c=echo \"$0\"", "c=m=@MODEL@/e=@EFFORT@/@SESSION_ID@"];
            let mut cfg = self.session_cfg(&open, &resume, &["c=session id:"], 60);
            cfg.harness = strings(&["c=vend"]);
            cfg.foreign_tiers = strings(rows);
            cfg
        }

        // spec: delegation-kit/SPEC.md §Testing — a policy-taking stub that echoes its argv: adapter
        // `p`, the token inside a word of both forms, three policies bound
        fn sandbox_cfg(&self, table: &[&str]) -> Config {
            let open = ["p=bash", "p=-c", "p=echo \"session id: p1 $0\"", "p=--sandbox=@SANDBOX@"];
            let resume = ["p=bash", "p=-c", "p=echo \"$0\"", "p=mode=@SANDBOX@/@SESSION_ID@"];
            let mut cfg = self.session_cfg(&open, &resume, &["p=session id:"], 60);
            cfg.sandbox = strings(table);
            cfg
        }

        fn policed(&self, adapter: &str, sweep: bool, policy: &str) -> Args {
            Args { sandbox: Some(policy.to_string()), ..self.args(adapter, sweep) }
        }

        // spec: gate-sdk/SPEC.md §check-path-dialect — composed as the binary composes it, so a
        // displayed path compares in the spelling it echoes
        fn foreign(&self) -> PathBuf {
            walk::child(&self.root.join("tmp"), "foreign")
        }

        fn run_dir(&self) -> PathBuf {
            walk::child(&self.foreign(), "prompt")
        }

        fn host(&self, segs: &[&str]) -> String {
            // path-dialect-exempt: a fixture root in the host's dialect, as an adopter's shell hands one
            // over, so the assertions pin the run directory the binary echoes back in that dialect
            segs.iter().fold(self.root.to_path_buf(), |p, s| p.join(s)).display().to_string()
        }

        fn echoed(&self, key: &str, segs: &[&str]) -> String {
            // path-dialect-exempt: a run directory's path as the binary echoes it, a computed key and
            // file under the composed `foreign` root, so the assertion pins the spelling it prints
            segs.iter().fold(walk::child(&self.foreign(), key), |p, s| p.join(s)).display().to_string()
        }

        fn tree_kept(&self) -> bool {
            self.run_dir().join("tree").exists()
        }

        fn read(&self, name: &str) -> String {
            String::from_utf8_lossy(&std::fs::read(self.run_dir().join(name)).unwrap_or_default()).into_owned()
        }

        fn head(&self) -> String {
            String::from_utf8_lossy(&git(&self.root.join("src"), &["rev-parse", "HEAD"]).expect("HEAD")).trim().to_string()
        }
    }

    fn hash_of(repo: &Repo, body: &[u8]) -> String {
        let src = repo.root.join("src");
        let c = proc::run_with_stdin_in(
            &programs::GIT,
            &["-C", src.to_str().unwrap_or_default(), "hash-object", "--stdin"],
            body,
            &ChildEnv::default(),
        )
        .expect("git hash-object");
        String::from_utf8_lossy(c.stdout().expect("a hash")).into_owned()
    }

    // spec: delegation-kit/SPEC.md §Testing — OK, audit: the adapter prints and writes nothing, its
    // output is the report, stdin carries the prompt, and the clone is removed
    #[test]
    fn an_audit_that_writes_nothing_returns_its_output_as_the_report() {
        let r = Repo::new("audit-ok");
        let v = foreign_run(&r.cfg(&["ro=git", "ro=hash-object", "ro=--stdin"], 60), &r.args("ro", false));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(unwalled(&v.line).contains("mode=audit class=- sandbox=- key=prompt budget=OFF exit=0 wall_ms=N tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report="), "{}", v.line);
        assert!(v.line.ends_with(&format!("patch=none sent=none commit={} -> OK", r.head())), "{}", v.line);
        let report = std::fs::read(r.run_dir().join("report.txt")).expect("the report");
        assert_eq!(String::from_utf8_lossy(&report), hash_of(&r, b"audit the tree\n"), "stdin carries the prompt");
        assert!(!r.tree_kept(), "the clone is removed on OK");
        assert!(!r.run_dir().join("session.txt").exists(), "a one-shot adapter opens no session");
    }

    // spec: delegation-kit/SPEC.md §Testing — a stage's emitted contract rides an audit-mode run as
    // any prompt file does: the adapter reads its bytes whole and the clone stays clean
    #[test]
    fn a_stage_contract_document_runs_as_an_audit_prompt() {
        let _knobs = crate::knobenv::lock();
        let (audit, _) = admitted_stages();
        for stage in audit {
            let r = Repo::new(&format!("stage-contract-{}", stage));
            let doc = crate::emit::stage_contract::compose(
                "You write nothing.\n",
                &stage,
                &format!("Execute the template at kit/templates/stages/{}.md, applying the bindings below.\n", stage),
            );
            std::fs::write(r.root.join("prompt.md"), &doc).expect("the prompt file");
            let v = foreign_run(&r.cfg(RO, 60), &r.args("ro", false));
            assert_eq!(v.code, 0, "{}: {}", stage, v.line);
            assert!(v.line.contains("mode=audit class=- sandbox=- key=prompt") && v.line.ends_with(&format!("patch=none sent=none commit={} -> OK", r.head())), "{}", v.line);
            let report = std::fs::read(r.run_dir().join("report.txt")).expect("the report");
            assert_eq!(String::from_utf8_lossy(&report), hash_of(&r, doc.as_bytes()), "{}", stage);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — a `sweep` stage's emitted contract rides a sweep-mode
    // run: the adapter reads its bytes whole, its one write is the patch, and the source takes no commit
    #[test]
    fn a_sweep_stage_contract_document_runs_as_a_sweep_prompt() {
        let _knobs = crate::knobenv::lock();
        let (_, sweep) = admitted_stages();
        for stage in sweep {
            let r = Repo::new(&format!("sweep-contract-{}", stage));
            let doc = crate::emit::stage_contract::compose(
                "You edit your clone.\n",
                &stage,
                &format!("Execute the template at kit/templates/stages/{}.md, applying the bindings below.\n", stage),
            );
            std::fs::write(r.root.join("prompt.md"), &doc).expect("the prompt file");
            let before = r.head();
            let writes = ["sw=bash", "sw=-c", "sw=git hash-object --stdin > contract.hash"];
            let v = foreign_run(&r.cfg(&writes, 60), &r.args("sw", true));
            assert_eq!(v.code, 0, "{}: {}", stage, v.line);
            let patch = walk::child(&r.run_dir(), "change.patch");
            assert!(v.line.contains("mode=sweep class=- sandbox=- key=prompt") && v.line.ends_with(&format!("patch={} sent=none commit={} -> OK", patch.display(), r.head())), "{}", v.line);
            let body = String::from_utf8_lossy(&std::fs::read(&patch).expect("the patch")).into_owned();
            let hash = hash_of(&r, doc.as_bytes());
            assert!(body.contains("contract.hash") && body.contains(hash.trim()), "{}: {}", stage, body);
            assert_eq!(r.head(), before, "{}: the source took a commit", stage);
        }
    }

    // spec: lifecycle-kit/SPEC.md §The host protocol — both sets are read off the shipped stage
    // templates' pointer lines: every template carries one, and those naming `sweep` are exactly build's
    fn admitted_stages() -> (Vec<String>, Vec<String>) {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../lifecycle-kit/templates/stages");
        let mut bare: Vec<String> = Vec::new();
        let mut audit: Vec<String> = Vec::new();
        let mut sweep: Vec<String> = Vec::new();
        for p in walk::glob_files(&dir, &["*.md".to_string()]).expect("the shipped stage templates") {
            let Some(stage) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            let text = std::fs::read_to_string(&p).expect("a stage template");
            let Some(line) = text.lines().find(|l| l.contains("lifecycle-kit/templates/host-protocol.md")) else {
                bare.push(stage);
                continue;
            };
            if line.contains("`sweep`") {
                sweep.push(stage);
            } else {
                audit.push(stage);
            }
        }
        assert!(bare.is_empty(), "the stage templates carrying no pointer line: {:?}", bare);
        assert_eq!(sweep, vec!["build".to_string()], "the stage templates whose pointer line names sweep");
        assert!(audit.len() > 1, "{:?}", audit);
        audit.sort();
        (audit, sweep)
    }

    // spec: delegation-kit/SPEC.md §Testing — `@PROMPT_FILE@` is substituted with the prompt's
    // absolute path
    #[test]
    fn the_prompt_token_names_the_prompt_file() {
        let r = Repo::new("token");
        let v = foreign_run(&r.cfg(&["ro=git", "ro=hash-object", "ro=@PROMPT_FILE@"], 60), &r.args("ro", false));
        assert_eq!(v.code, 0, "{}", v.line);
        let report = std::fs::read(r.run_dir().join("report.txt")).expect("the report");
        assert_eq!(String::from_utf8_lossy(&report), hash_of(&r, b"audit the tree\n"));
    }

    // spec: delegation-kit/SPEC.md §Testing — OK, sweep: a tracked and an untracked write yield a
    // patch that applies cleanly to the source repository
    #[test]
    fn a_sweep_yields_a_patch_that_applies_to_the_source() {
        let r = Repo::new("sweep-ok");
        let script = "git config --file tracked.cfg a.b 2 && git config --file new.cfg c.d 3";
        let v = foreign_run(&r.cfg(&["sw=bash", "sw=-c", &format!("sw={}", script)], 60), &r.args("sw", true));
        assert_eq!(v.code, 0, "{}", v.line);
        let patch = walk::child(&r.run_dir(), "change.patch");
        assert!(v.line.contains(&format!("patch={} sent=none commit={} -> OK", patch.display(), r.head())), "{}", v.line);
        let src = r.root.join("src");
        git(&src, &["apply", "--check", patch.to_str().unwrap_or_default()]).expect("the patch applies cleanly");
        let body = String::from_utf8_lossy(&std::fs::read(&patch).expect("the patch")).into_owned();
        assert!(body.contains("tracked.cfg") && body.contains("new.cfg"), "{}", body);
        assert!(!r.tree_kept(), "the clone is removed on OK");
        let quiet = foreign_run(&r.cfg(&["sw=git", "sw=status"], 60), &r.args("sw", true));
        assert!(quiet.line.ends_with(&format!("patch=none sent=none commit={} -> OK", r.head())), "an empty change is no patch: {}", quiet.line);
        assert!(!patch.exists(), "an earlier run's patch is not reported as this run's");
    }

    // spec: delegation-kit/SPEC.md §Testing — REFUSED: a commit in either mode, and an audit that
    // wrote; the clone is kept on each and a kept clone blocks the next run under its key
    #[test]
    fn a_committing_or_writing_adapter_is_refused_and_its_clone_kept() {
        let commit = ["c=git", "c=-c", "c=user.name=t", "c=-c", "c=user.email=t@example.invalid", "c=commit", "c=--allow-empty", "c=-q", "c=-m", "c=x"];
        for sweep in [false, true] {
            let r = Repo::new(if sweep { "commit-sweep" } else { "commit-audit" });
            let v = foreign_run(&r.cfg(&commit, 60), &r.args("c", sweep));
            assert_eq!(v.code, 1, "{}", v.line);
            assert!(v.line.contains("-> REFUSED (committed) — clone kept at "), "{}", v.line);
            assert!(r.tree_kept());
            let again = foreign_run(&r.cfg(&commit, 60), &r.args("c", sweep));
            assert_eq!(again.code, 2, "{}", again.line);
            assert!(again.line.contains("a kept clone occupies"), "{}", again.line);
        }
        let r = Repo::new("audit-wrote");
        let v = foreign_run(&r.cfg(&["w=git", "w=config", "w=--file", "w=scratch.cfg", "w=a.b", "w=c"], 60), &r.args("w", false));
        assert_eq!(v.code, 1, "{}", v.line);
        assert!(v.line.contains("-> REFUSED (audit wrote)"), "{}", v.line);
        assert!(r.tree_kept());
    }

    // spec: delegation-kit/SPEC.md §Testing — FAILED: an unknown adapter, an unreadable prompt file,
    // a non-zero adapter exit with its report kept, and a timeout
    #[test]
    fn what_cannot_run_or_does_not_finish_fails() {
        let r = Repo::new("failed");
        let v = foreign_run(&r.cfg(&["ro=git"], 60), &r.args("nope", false));
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains("budget=- exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none patch=none sent=none commit=- -> FAILED (no adapter 'nope'"), "{}", v.line);
        let mut missing = r.args("ro", false);
        missing.prompt = "absent.md".to_string();
        let v = foreign_run(&r.cfg(&["ro=git"], 60), &missing);
        assert!(v.code == 2 && v.line.contains("budget=- ") && v.line.contains("cannot read the prompt file"), "{}", v.line);
        let v = foreign_run(&r.cfg(&["bad=git", "bad=rev-parse", "bad=--verify", "bad=no-such-ref"], 60), &r.args("bad", false));
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(unwalled(&v.line).contains("exit=128 wall_ms=N tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=") && v.line.contains("FAILED (the adapter exited 128)"), "{}", v.line);
        assert!(r.run_dir().join("stderr.txt").is_file() && r.run_dir().join("report.txt").is_file(), "the report is kept");
        assert!(!r.tree_kept(), "the clone is removed on FAILED");
        let v = foreign_run(&r.cfg(&["slow=bash", "slow=-c", "slow=exec sleep 5"], 1), &r.args("slow", false));
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains("exit=timeout") && v.line.contains("FAILED (timeout after 1s)"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — the wall-clock: an `OK` line's `wall_ms` an integer,
    // the one-second timeout row's at least 1000 beside `exit=timeout`, a pre-spawn failure's `-`
    // beside `exit=-`, and a resumed turn's its own
    #[test]
    fn the_wall_clock_times_each_spawned_turn_alone() {
        let r = Repo::new("wall");
        let v = foreign_run(&r.cfg(RO, 60), &r.args("ro", false));
        assert!(v.code == 0 && wall(&v.line).is_some(), "{}", v.line);
        let v = foreign_run(&r.cfg(&["slow=bash", "slow=-c", "slow=exec sleep 5"], 1), &r.args("slow", false));
        assert!(v.line.contains("exit=timeout wall_ms="), "{}", v.line);
        assert!(wall(&v.line).is_some_and(|ms| ms >= 1000), "a timed-out turn reads at or past the bound: {}", v.line);
        let v = foreign_run(&r.cfg(RO, 60), &r.args("nope", false));
        assert!(v.line.contains(" exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none "), "{}", v.line);
        let slow_open = ["s=bash", "s=-c", "s=sleep 1; echo 'session id: abc-1.x'"];
        let cfg = r.session_cfg(&slow_open, RESUME_ECHO, MARKER, 60);
        let open = foreign_run(&cfg, &r.args("s", false));
        assert!(wall(&open.line).is_some_and(|ms| ms >= 1000), "{}", open.line);
        let turn = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(turn.code == 0 && wall(&turn.line).is_some_and(|ms| ms < 1000), "a resumed turn's is its own: {}", turn.line);
    }

    fn slashed(p: &Path) -> String {
        p.to_string_lossy().replace('\\', "/")
    }

    // spec: delegation-kit/SPEC.md §Testing — the stop: a writer the adapter backgrounds never writes
    // once the turn has ended, at a clean exit or at its bound
    #[test]
    fn the_stop_leaves_no_writer_of_the_turn_behind() {
        let r = Repo::new("stop-writer");
        let late = |n: &str| r.root.join(n);
        let writer = |n: &str| format!("(sleep 2; echo late > '{}') &", slashed(&late(n)));
        let left = format!("w={} exit 0", writer("exit"));
        let v = foreign_run(&r.cfg(&["w=bash", "w=-c", &left], 60), &Args { key: "exit".to_string(), ..r.args("w", false) });
        assert!(v.code == 0, "{}", v.line);
        let timed = format!("w={} exec sleep 5", writer("bound"));
        let v = foreign_run(&r.cfg(&["w=bash", "w=-c", &timed], 1), &Args { key: "bound".to_string(), ..r.args("w", false) });
        assert!(v.line.contains("exit=timeout"), "{}", v.line);
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(!late("exit").exists(), "the writer an OK turn left behind wrote");
        assert!(!late("bound").exists(), "the writer a timed-out turn left behind wrote");
    }

    // spec: delegation-kit/SPEC.md §Testing — a member trapping `SIGTERM` writes its marker within the
    // grace and one ignoring it is killed when the grace ends, a grace of `0` leaving no marker; on
    // Windows the job's termination runs no trap
    #[test]
    fn a_trapping_member_has_the_grace_and_an_ignoring_one_its_end() {
        let r = Repo::new("stop-grace");
        let at = |n: &str| slashed(&r.root.join(n));
        let ready = |n: &str| format!("touch '{}'", at(n));
        let waited = |n: &str| format!("while [ ! -f '{}' ]; do sleep 0.05; done; exit 0", at(n));
        let trapping = |k: &str| {
            format!("w=(trap \"echo trapped > '{}'; exit 0\" TERM; {}; sleep 30 & wait) & {}", at(&format!("{}.trap", k)), ready(k), waited(k))
        };
        let graced = |k: &str, grace: u64, form: &str| {
            let mut cfg = r.cfg(&["w=bash", "w=-c", form], 60);
            cfg.budget.stop = proc::Stop { grace };
            let started = std::time::Instant::now();
            let v = foreign_run(&cfg, &Args { key: k.to_string(), ..r.args("w", false) });
            assert!(v.code == 0, "{}", v.line);
            (v.line, started.elapsed())
        };
        graced("trap", 30, &trapping("trap"));
        assert_eq!(r.root.join("trap.trap").exists(), cfg!(unix), "the trap's marker after the stop");
        graced("killed", 0, &trapping("killed"));
        assert!(!r.root.join("killed.trap").exists(), "a grace of 0 ran the trap");
        let ignoring = format!("w=(trap '' TERM; {}; sleep 3; echo late > '{}') & {}", ready("ignored"), at("ignored.late"), waited("ignored"));
        let (line, took) = graced("ignored", 1, &ignoring);
        if cfg!(unix) {
            let wall = wall(&line).expect("a spawned turn's wall");
            assert!(took.as_millis() >= wall + 1000, "the grace was not waited out, or was timed: {:?} {}", took, line);
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(!r.root.join("ignored.late").exists(), "the member ignoring SIGTERM outlived the grace");
    }

    // spec: delegation-kit/SPEC.md §Testing — a spend extractor's and a usage producer's backgrounded
    // writer are stopped as the adapter's is
    #[test]
    fn the_extractor_and_the_producer_leave_no_writer_behind() {
        let r = Repo::new("stop-consumers");
        let late = |n: &str| r.root.join(n);
        let writer = |n: &str| format!("(sleep 2; echo late > '{}') &", slashed(&late(n)));
        let mut cfg = r.budgeted(r.cfg(RO, 60), "ro", "10", 0);
        cfg.spend = extractor("ro", &format!("{} echo tokens_in=1", writer("spend")));
        cfg.budget.producers = strings(&["ro=bash", "ro=-c", &format!("ro={} exit 0", writer("produce"))]);
        let v = foreign_run(&cfg, &r.args("ro", false));
        assert!(v.code == 0 && v.line.contains(" tokens_in=1 "), "{}", v.line);
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(!late("spend").exists(), "the extractor's writer wrote");
        assert!(!late("produce").exists(), "the producer's writer wrote");
    }

    fn post_turn_cmd(adapter: &str, script: &str) -> Vec<String> {
        let words = ["bash", "-c", script, "@RUN_DIR@", "@KEY@"];
        words.iter().map(|w| format!("{}={}", adapter, w)).collect()
    }

    // spec: delegation-kit/SPEC.md §Testing — the post-turn command runs once after every spawned
    // turn, its tokens the run directory and the key, finding the clone each time; never where no
    // turn was spawned
    #[test]
    fn the_post_turn_command_runs_after_every_spawned_turn_and_finds_the_clone() {
        let r = Repo::new("post-turn");
        let log = r.root.join("post-turn.txt");
        let record = format!("echo \"$0|$1|$([ -d \"$0/tree\" ] && echo clone || echo none)\" >> '{}'", slashed(&log));
        let lines = || std::fs::read_to_string(&log).unwrap_or_default().lines().map(str::to_string).collect::<Vec<_>>();
        let at = |key: &str| format!("{}|{}|clone", r.echoed(key, &[]), key);
        let commit = ["c=git", "c=-c", "c=user.name=t", "c=-c", "c=user.email=t@example.invalid", "c=commit", "c=--allow-empty", "c=-q", "c=-m", "c=x"];
        let bad = ["bad=git", "bad=rev-parse", "bad=--verify", "bad=no-such-ref"];
        let slow = ["slow=bash", "slow=-c", "slow=exec sleep 5"];
        for (adapter, form, timeout, code) in [("ro", RO, 60, 0), ("c", &commit[..], 60, 1), ("bad", &bad[..], 60, 2), ("slow", &slow[..], 1, 2)] {
            let mut cfg = r.cfg(form, timeout);
            cfg.post_turn = post_turn_cmd(adapter, &record);
            let before = lines().len();
            let v = foreign_run(&cfg, &Args { key: adapter.to_string(), ..r.args(adapter, false) });
            assert_eq!(v.code, code, "{}", v.line);
            assert_eq!(lines()[before..], [at(adapter)], "{}", v.line);
        }
        let open = ["s=bash", "s=-c", "s=echo 'session id: abc-1.x'"];
        let mut cfg = r.session_cfg(&open, RESUME_ECHO, MARKER, 60);
        cfg.post_turn = post_turn_cmd("s", &record);
        let before = lines().len();
        let v = foreign_run(&cfg, &r.args("s", false));
        let turn = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 0 && turn.code == 0, "{}\n{}", v.line, turn.line);
        assert_eq!(lines()[before..], [at("prompt"), at("prompt")]);
        let before = lines().len();
        assert_eq!(budget_form(&cfg, "s").expect("a configured adapter").word, "OFF");
        assert_eq!(foreign_close(&cfg, "prompt").code, 0);
        let mut missing = r.args("ro", false);
        missing.prompt = "absent.md".to_string();
        let mut cfg = r.cfg(&["ro=git", "gone=no-such-program-of-this-kit"], 60);
        cfg.post_turn = [post_turn_cmd("ro", &record), post_turn_cmd("gone", &record)].concat();
        assert_eq!(foreign_run(&cfg, &missing).code, 2);
        let v = foreign_run(&cfg, &Args { key: "gone".to_string(), ..r.args("gone", false) });
        assert!(v.code == 2 && v.line.contains("FAILED (spawn: "), "{}", v.line);
        assert_eq!(lines().len(), before, "a run with no spawned turn ran the command");
    }

    // spec: delegation-kit/SPEC.md §Testing — the order: after the stop, before the extractor, and
    // before a failed turn's producer, which finds a one-shot clone still in the run directory
    #[test]
    fn the_post_turn_command_runs_after_the_stop_and_before_the_turns_readers() {
        let r = Repo::new("post-turn-order");
        let at = |n: &str| slashed(&r.root.join(n));
        let pid = at("writer.pid");
        let left = format!("w=(echo $BASHPID > '{}'; while :; do sleep 0.1; done) & while [ ! -s '{}' ]; do sleep 0.05; done; exit 0", pid, pid);
        let mut cfg = r.cfg(&["w=bash", "w=-c", &left], 60);
        let probe = format!("kill -0 \"$(cat '{}')\" 2>/dev/null && echo live > \"$0/post-turn.txt\" || echo gone > \"$0/post-turn.txt\"", pid);
        cfg.post_turn = post_turn_cmd("w", &probe);
        cfg.spend = extractor("w", "[ \"$(cat \"$0/post-turn.txt\")\" = gone ] && echo tokens_in=1 || echo tokens_in=2");
        let v = foreign_run(&cfg, &r.args("w", false));
        assert_eq!(v.code, 0, "{}", v.line);
        if cfg!(unix) {
            assert!(v.line.contains(" tokens_in=1 "), "the command found the writer live, or ran after the extractor: {}", v.line);
        } else {
            assert!(!v.line.contains(" tokens_in=- "), "the extractor did not find the command's marker: {}", v.line);
        }
        let log = at("order.txt");
        let bad = ["bad=git", "bad=rev-parse", "bad=--verify", "bad=no-such-ref"];
        let mut cfg = r.budgeted(r.cfg(&bad, 60), "bad", "10", 0);
        cfg.post_turn = post_turn_cmd("bad", &format!("echo post >> '{}'", log));
        let produce = format!("[ -z \"$0\" ] || echo \"produce $([ -d \"$0/tree\" ] && echo clone || echo none)\" >> '{}'", log);
        cfg.budget.producers = strings(&["bad=bash", "bad=-c", &format!("bad={}", produce), "bad=@FAILED_RUN@"]);
        let v = foreign_run(&cfg, &Args { key: "failed".to_string(), ..r.args("bad", false) });
        assert_eq!(v.code, 2, "{}", v.line);
        assert_eq!(std::fs::read_to_string(r.root.join("order.txt")).unwrap_or_default(), "post\nproduce clone\n");
        assert!(!walk::child(&r.foreign(), "failed").join("tree").exists(), "the clone outlived the failed turn");
    }

    // spec: delegation-kit/SPEC.md §Testing — a failing command leaves the line as the turn left it
    // and names its fault; a write into an audit's clone refuses, and one into a workspace reads as the
    // workspace's
    #[test]
    fn the_post_turn_command_is_fail_soft_and_its_writes_are_the_turns() {
        let r = Repo::new("post-turn-soft");
        let plain = foreign_run(&r.cfg(RO, 60), &r.args("ro", false));
        let mut cfg = r.cfg(RO, 60);
        cfg.post_turn = post_turn_cmd("ro", "exit 3");
        let failing = foreign_run(&cfg, &r.args("ro", false));
        assert_eq!((failing.code, unwalled(&failing.line)), (plain.code, unwalled(&plain.line)));
        assert_eq!(post_turn_fault(&cfg, "ro", &r.run_dir(), "prompt"), Some("exited 3".to_string()));
        cfg.post_turn = post_turn_cmd("ro", "echo x > \"$0/tree/post-turn.txt\"");
        let v = foreign_run(&cfg, &Args { key: "wrote".to_string(), ..r.args("ro", false) });
        assert!(v.code == 1 && v.line.contains("REFUSED (audit wrote"), "{}", v.line);
        let ws = workspace(&r, "ws");
        let mut cfg = r.cfg(&["ro=git", "ro=--version"], 60);
        cfg.post_turn = post_turn_cmd("ro", &format!("echo x > '{}'", slashed(&ws.join("post-turn.txt"))));
        let v = foreign_run(&cfg, &in_ws(&r, "ro", &ws, "ws"));
        assert!(v.code == 1 && v.line.contains("REFUSED (workspace wrote: post-turn.txt)"), "{}", v.line);
    }

    const UNSPENT: &str = " tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=";

    fn extractor(adapter: &str, script: &str) -> Vec<String> {
        strings(&[&format!("{}=bash", adapter), &format!("{}=-c", adapter), &format!("{}={}", adapter, script), &format!("{}=@RUN_DIR@", adapter)])
    }

    // spec: delegation-kit/SPEC.md §Testing — the spend extractor: filled on an open and a resume,
    // partial, after every spawned turn and no pre-spawn failure, and every fault dashed
    #[test]
    fn the_spend_extractor_fills_the_usage_fields_or_leaves_them_dashed() {
        let r = Repo::new("spend");
        let calls = r.root.join("spend-calls.txt");
        let counted = format!(
            "echo x >> '{}'; n=$(wc -l < \"$0/report.txt\"); echo \"tokens_in=$n tokens_out=22\"; echo tokens_cached=3 tokens_cache_write=4 cost=0.0125",
            calls.to_string_lossy().replace('\\', "/")
        );
        let open = ["s=bash", "s=-c", "s=echo 'session id: abc-1.x'; echo second"];
        let mut cfg = r.session_cfg(&open, RESUME_ECHO, MARKER, 60);
        cfg.spend = extractor("s", &counted);
        let v = foreign_run(&cfg, &r.args("s", false));
        assert!(
            v.code == 0 && v.line.contains(" tokens_in=2 tokens_out=22 tokens_cached=3 tokens_cache_write=4 cost=0.0125 report="),
            "{}",
            v.line
        );
        let turn = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(turn.code == 0 && turn.line.contains(" tokens_in=2 tokens_out=22 tokens_cached=3 "), "{}", turn.line);
        let ran = || std::fs::read_to_string(&calls).map_or(0, |s| s.lines().count());
        assert_eq!(ran(), 2);
        let mut cfg = r.cfg(RO, 60);
        cfg.spend = extractor("ro", "echo tokens_out=7 cost=-");
        let v = foreign_run(&cfg, &Args { key: "partial".to_string(), ..r.args("ro", false) });
        assert!(v.line.contains(" tokens_in=- tokens_out=7 tokens_cached=- tokens_cache_write=- cost=- report="), "{}", v.line);
        let commit = ["c=git", "c=-c", "c=user.name=t", "c=-c", "c=user.email=t@example.invalid", "c=commit", "c=--allow-empty", "c=-q", "c=-m", "c=x"];
        let slow = ["slow=bash", "slow=-c", "slow=exec sleep 5"];
        for (adapter, form, timeout, code) in [("c", &commit[..], 60, 1), ("slow", &slow[..], 1, 2)] {
            let mut cfg = r.cfg(form, timeout);
            cfg.spend = extractor(adapter, &counted);
            let before = ran();
            let v = foreign_run(&cfg, &Args { key: adapter.to_string(), ..r.args(adapter, false) });
            assert!(v.code == code && v.line.contains(" tokens_out=22 "), "{}", v.line);
            assert_eq!(ran(), before + 1, "{}", v.line);
        }
        let mut cfg = r.cfg(RO, 60);
        cfg.spend = extractor("ro", &counted);
        let before = ran();
        let v = foreign_run(&cfg, &Args { prompt: "absent.md".to_string(), ..r.args("ro", false) });
        assert!(v.code == 2 && v.line.contains(&format!(" exit=- wall_ms=-{}none", UNSPENT)), "{}", v.line);
        assert_eq!(ran(), before, "a pre-spawn failure spawns no extractor");
        let faults: &[(&str, u64, &str)] = &[
            ("echo tokens_in=1; exit 3", 60, "exited 3"),
            ("exec sleep 5", 1, "timeout after 1s"),
            ("echo tokens_in=1 bogus=2", 60, "unknown field 'bogus'"),
            ("echo tokens_in=1 tokens_in=2", 60, "field 'tokens_in' repeated"),
            ("echo tokens_in=many", 60, "'tokens_in=many' is not a count"),
            ("echo cost=0.5.1", 60, "'cost=0.5.1' is not a cost"),
            ("echo tokens_out", 60, "'tokens_out' is not <field>=<value>"),
        ];
        for (i, (script, timeout, why)) in faults.iter().enumerate() {
            let mut cfg = r.cfg(RO, *timeout);
            cfg.spend = extractor("ro", script);
            let key = format!("fault{}", i);
            let v = foreign_run(&cfg, &Args { key: key.clone(), ..r.args("ro", false) });
            assert!(v.code == 0 && unwalled(&v.line).contains(&format!("exit=0 wall_ms=N{}", UNSPENT)) && v.line.ends_with("-> OK"), "{}", v.line);
            let dir = run_dir(&cfg, &key);
            assert_eq!(extract(&cfg, &argv_of(&cfg.spend, "ro"), &dir), Err(why.to_string()), "{}", script);
        }
        let v = foreign_run(&r.cfg(RO, 60), &Args { key: "none".to_string(), ..r.args("ro", false) });
        assert!(unwalled(&v.line).contains(&format!("wall_ms=N{}", UNSPENT)), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — the clone cannot push back: its
    // `origin` is removed
    #[test]
    fn the_clone_carries_no_remote() {
        let r = Repo::new("remote");
        let v = foreign_run(&r.cfg(&["rm=git", "rm=remote"], 60), &r.args("rm", false));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(std::fs::read(r.run_dir().join("report.txt")).expect("the report").is_empty(), "no remote listed");
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — the clone's objects are its own copy: no
    // alternates file names this repository's store, and no object file shares an inode with one
    #[test]
    fn the_clone_copies_its_objects() {
        let _knobs = crate::knobenv::lock();
        let r = Repo::new("objects");
        let src = r.root.join("src");
        let tree = r.root.join("clone");
        clone(&src.display().to_string(), &tree, &r.head()).expect("the clone");
        assert!(!tree.join(".git/objects/info/alternates").exists(), "the clone borrows this repository's store");
        let objects = |p: &Path| walk::find_with_prune(&p.join(".git/objects"), &|_| false).expect("an object store walk");
        let theirs = objects(&tree);
        assert!(!theirs.is_empty(), "the clone carries objects of its own");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let id = |p: &PathBuf| std::fs::metadata(p).map(|m| (m.dev(), m.ino())).expect("an object file's metadata");
            let ours: Vec<(u64, u64)> = objects(&src).iter().map(id).collect();
            for p in &theirs {
                assert!(!ours.contains(&id(p)), "{} is hard-linked to this repository's object store", p.display());
            }
        }
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the argv shape: two operands, the two options,
    // the key's default and its one-component rule, and the `--` escape
    #[test]
    fn the_argv_shape_is_held() {
        let _knobs = crate::knobenv::lock();
        let run = |argv: &[&str], why: &str| match parse(&strings(argv)).expect(why) {
            Form::Run(a) => a,
            other => panic!("{:?} is no run form: {:?}", argv, other),
        };
        let a = run(&["ad", "dir/unit.prompt.md"], "two operands");
        assert_eq!(a, Args { adapter: "ad".into(), prompt: "dir/unit.prompt.md".into(), sweep: false, class: None, sandbox: None, key: "unit.prompt".into(), workspace: None, commit: None });
        let a = run(&["--mode", "sweep", "--key", "k1", "ad", "p.md"], "options first");
        assert!(a.sweep && a.key == "k1" && a.class.is_none());
        let a = run(&["ad", "p.md", "--class", "judgment"], "a class");
        assert_eq!(a.class.as_deref(), Some("judgment"));
        assert!(parse(&strings(&["ad", "p.md", "--class"])).is_err(), "--class needs a value");
        let a = run(&["ad", "p.md", "--sandbox", "wide-1"], "a policy");
        assert_eq!(a.sandbox.as_deref(), Some("wide-1"));
        assert!(parse(&strings(&["ad", "p.md", "--sandbox"])).is_err(), "--sandbox needs a policy");
        for bad in ["Wide", "a/b", "", "x y", "-"] {
            let e = parse(&strings(&["ad", "p.md", "--sandbox", bad])).expect_err("a policy outside [a-z0-9-], or a lone '-'");
            assert!(e.contains("not a policy name: one in [a-z0-9-] other than a lone '-'"), "{}: {}", bad, e);
        }
        let a = run(&["ad", "--", "-p.md"], "the escape");
        assert_eq!(a.prompt, "-p.md");
        for bad in [&["ad"][..], &["ad", "p", "q"], &["--help"], &["--mode", "write", "ad", "p"], &["--key", "a/b", "ad", "p"], &["--key", "..", "ad", "p"]] {
            assert!(parse(&strings(bad)).is_err(), "{:?} must refuse", bad);
        }
    }

    // spec: delegation-kit/SPEC.md §The keyed verdict — the `--budget` form's argv: the adapter
    // alone, in either order, and a refusal beside a second operand, `--mode` or `--key`
    #[test]
    fn the_budget_form_takes_the_adapter_alone() {
        assert_eq!(parse(&strings(&["ad", "--budget"])), Ok(Form::Budget("ad".into())));
        assert_eq!(parse(&strings(&["--budget", "ad"])), Ok(Form::Budget("ad".into())));
        for bad in [&["--budget"][..], &["ad", "p.md", "--budget"], &["--budget", "--mode", "audit", "ad"], &["--budget", "--key", "k", "ad"], &["--budget", "--class", "judgment", "ad"], &["--budget", "--sandbox", "audit", "ad"], &["--budget", "--workspace", "w", "ad"]] {
            assert!(parse(&strings(bad)).is_err(), "{:?} must refuse", bad);
        }
    }

    // spec: delegation-kit/SPEC.md §The host preflight — `--preflight` takes nothing beside it
    #[test]
    fn the_preflight_form_takes_nothing_beside_it() {
        assert_eq!(parse(&strings(&["--preflight"])), Ok(Form::Preflight));
        for bad in [&["--preflight", "ad"][..], &["--preflight", "--budget", "ad"], &["--preflight", "--mode", "audit"], &["--preflight", "--key", "k"], &["--preflight", "--class", "judgment"], &["--preflight", "--sandbox", "audit"], &["--preflight", "--workspace", "w"], &["ad", "p.md", "--preflight"]] {
            let e = parse(&strings(bad)).expect_err("a preflight beside anything");
            assert!(e.contains("--preflight takes no operand and no other option") || e.contains("needs"), "{:?}: {}", bad, e);
        }
    }

    // spec: delegation-kit/SPEC.md §The host preflight — one line per unresolved program word in
    // knob then adapter order, a word with a substitution token skipped and counted, and the closing
    // count with its exit
    #[test]
    fn the_preflight_names_each_unresolved_program_word() {
        let adapters = strings(&["ro=gone-tool", "ro=-p", "ro=@PROMPT_FILE@", "rw=present-tool", "rw=x"]);
        let resume = strings(&["ro=present-tool", "ro=@SESSION_ID@"]);
        let usage = strings(&["ro=@USAGE_FILE@"]);
        let spend = strings(&["rw=./bin/missing", "rw=a"]);
        let none: Vec<String> = Vec::new();
        let tables: [(&str, &[String]); 6] = [
            ("DELEGATION_KIT_FOREIGN_ADAPTERS", &adapters),
            ("DELEGATION_KIT_FOREIGN_RESUME", &resume),
            ("DELEGATION_KIT_FOREIGN_USAGE_CMD", &usage),
            ("DELEGATION_KIT_FOREIGN_SPEND_CMD", &spend),
            ("DELEGATION_KIT_FOREIGN_POST_TURN_CMD", &none),
            ("DELEGATION_KIT_FOREIGN_OUTBOUND_CMD", &none),
        ];
        let (lines, code) = preflight_lines(&tables, |w| w == "present-tool");
        assert_eq!(
            lines,
            vec![
                "foreign-preflight: DELEGATION_KIT_FOREIGN_ADAPTERS ro: gone-tool does not resolve",
                "foreign-preflight: DELEGATION_KIT_FOREIGN_SPEND_CMD rw: ./bin/missing does not resolve",
                "foreign-preflight: 2 of 4 program(s) unresolved, 1 skipped",
            ]
        );
        assert_eq!(code, 1);
        let (lines, code) = preflight_lines(&tables, |_| true);
        assert_eq!((lines, code), (vec!["foreign-preflight: clean (4 program(s) resolve, 1 skipped)".to_string()], 0));
        let (lines, code) = preflight_lines(&tables[4..], |_| false);
        assert_eq!((lines, code), (vec!["foreign-preflight: clean (0 program(s) resolve)".to_string()], 0));
    }

    // spec: delegation-kit/SPEC.md §The host preflight — a separator-bearing word resolves from the
    // directory given, a name on PATH, and nothing is spawned to learn either; the Windows
    // candidates are the shared resolution's own host-independent tests
    #[cfg(unix)]
    #[test]
    fn a_preflight_word_resolves_as_the_spawn_would() {
        let dir = crate::scratch::temp(format!("checkwright-preflight.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).expect("scratch");
        let tool = dir.join("bin").join("tool");
        std::fs::write(&tool, "#!/bin/sh\nexit 0\n").expect("write");
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        assert!(proc::resolves_as_spawned_from("./bin/tool", &dir));
        assert!(!proc::resolves_as_spawned_from("./bin/absent", &dir));
        assert!(proc::resolves_as_spawned_from(&slashed(&tool), Path::new("/elsewhere")), "an absolute word ignores the directory");
        assert!(proc::resolves_as_spawned_from("git", &dir));
        assert!(!proc::resolves_as_spawned_from("checkwright-no-such-program", &dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §Testing — `--workspace` takes a directory, and beside
    // `--mode sweep` is a shape refusal
    #[test]
    fn a_workspace_run_is_an_audit_in_its_argv() {
        let Ok(Form::Run(a)) = parse(&strings(&["ad", "p.md", "--workspace", "w", "--mode", "audit"])) else {
            panic!("a workspace audit parses");
        };
        assert_eq!(a.workspace.as_deref(), Some("w"));
        assert!(parse(&strings(&["ad", "p.md", "--workspace"])).is_err(), "--workspace needs a directory");
        assert!(parse(&strings(&["ad", "p.md", "--workspace", ""])).is_err(), "an empty operand names no directory");
        let e = parse(&strings(&["ad", "p.md", "--workspace", "w", "--mode", "sweep"])).expect_err("a workspace sweep");
        assert!(e.contains("--workspace runs an audit"), "{}", e);
    }

    // spec: delegation-kit/SPEC.md §Testing — a built workspace inside the source repository: two
    // files, one nested, each entry and both directories at a fixed past time, which `touch` sets
    // since the crate's floor predates the standard library's setter
    fn workspace(r: &Repo, name: &str) -> PathBuf {
        let ws = r.root.join("src").join(name);
        std::fs::create_dir_all(ws.join("sub")).expect("the workspace");
        std::fs::write(ws.join("a.txt"), "one\n").expect("a file");
        std::fs::write(ws.join("sub").join("b.txt"), "two\n").expect("a nested file");
        backdate(&ws, &["a.txt", "sub/b.txt", "sub", "."]);
        ws
    }

    fn backdate(ws: &Path, paths: &[&str]) {
        let ok = std::process::Command::new("touch").arg("-t").arg("200109090146.40").args(paths).current_dir(ws).status();
        assert!(ok.is_ok_and(|s| s.success()), "touch could not set a past time under {}", ws.display());
    }

    fn in_ws(r: &Repo, adapter: &str, ws: &Path, key: &str) -> Args {
        Args { workspace: Some(ws.display().to_string()), key: key.to_string(), ..r.args(adapter, false) }
    }

    fn sent_at(r: &Repo, key: &str) -> PathBuf {
        walk::child(&walk::child(&r.foreign(), key), "sent.txt")
    }

    // spec: delegation-kit/SPEC.md §Testing — OK over a built workspace: the record lists the prompt
    // and each file in byte order, a prompt inside the workspace twice, and the stub runs in the
    // workspace, where a git finds no repository
    #[test]
    fn a_workspace_audit_records_what_it_sent_and_finds_no_repository() {
        let r = Repo::new("ws-ok");
        let ws = workspace(&r, "ws");
        let probe = ["w=bash", "w=-c", "w=test -f sub/b.txt && echo in-workspace; git rev-parse --git-dir 2>&1; true"];
        let v = foreign_run(&r.cfg(&probe, 60), &in_ws(&r, "w", &ws, "ws"));
        let sent = sent_at(&r, "ws");
        assert!(v.code == 0 && v.line.ends_with(&format!("patch=none sent={} commit=- -> OK", sent.display())), "{}", v.line);
        let report = std::fs::read_to_string(sent.with_file_name("report.txt")).expect("the report");
        assert!(report.contains("in-workspace") && report.contains("not a git repository"), "{}", report);
        assert_eq!(std::fs::read_to_string(sent.with_file_name("verdict.txt")).ok(), Some(format!("{}\n", v.line)));
        let hex = crate::sha256::hex;
        let listed = |prompt: &[u8], extra: &str| {
            format!(
                "prompt {} {}\n{}file {} 4 a.txt\nfile {} 4 sub/b.txt\n",
                hex(prompt),
                prompt.len(),
                extra,
                hex(b"one\n"),
                hex(b"two\n")
            )
        };
        assert_eq!(std::fs::read_to_string(&sent).expect("the record"), listed(b"audit the tree\n", ""));
        assert!(!sent.with_file_name("session.txt").exists() && ws.join("a.txt").is_file());
        std::fs::write(ws.join("0.md"), "inside\n").expect("a prompt inside");
        let inside = Args { prompt: walk::child(&ws, "0.md").display().to_string(), ..in_ws(&r, "w", &ws, "inside") };
        let v = foreign_run(&r.cfg(&probe, 60), &inside);
        assert_eq!(v.code, 0, "{}", v.line);
        let twice = listed(b"inside\n", &format!("file {} 7 0.md\n", hex(b"inside\n")));
        assert_eq!(std::fs::read_to_string(sent_at(&r, "inside")).expect("the record"), twice);
    }

    // spec: delegation-kit/SPEC.md §Testing — a workspace failing its shape fails before the budget
    // read, with `budget=-` and no record
    #[test]
    fn a_workspace_failing_its_shape_fails_before_the_budget_read() {
        let r = Repo::new("ws-shape");
        let mut cases: Vec<(PathBuf, String)> = Vec::new();
        let ws = workspace(&r, "dotgit-dir");
        std::fs::create_dir(ws.join(".git")).expect("a .git directory");
        cases.push((ws, ".git: named .git".to_string()));
        let ws = workspace(&r, "dotgit-file");
        std::fs::write(ws.join("sub").join(".git"), "gitdir: elsewhere\n").expect("a .git file");
        cases.push((ws, "sub/.git: named .git".to_string()));
        #[cfg(unix)]
        {
            let ws = workspace(&r, "link");
            std::os::unix::fs::symlink("a.txt", ws.join("sub").join("l")).expect("a link");
            cases.push((ws, "sub/l: a link".to_string()));
            let ws = workspace(&r, "break");
            std::fs::write(ws.join("a\nb"), "x").expect("a name with a line break");
            cases.push((ws, "a\\nb: a name carrying a line break".to_string()));
        }
        std::fs::create_dir_all(r.foreign()).expect("the scratch");
        cases.push((r.root.join("tmp"), "lies at or under it".to_string()));
        cases.push((r.root.join("prompt.md"), "is not a readable directory".to_string()));
        cases.push((r.root.join("absent"), "is not a readable directory".to_string()));
        for (i, (ws, why)) in cases.iter().enumerate() {
            let key = format!("shape{}", i);
            let v = foreign_run(&r.cfg(RO, 60), &in_ws(&r, "ro", ws, &key));
            assert!(v.code == 2 && v.line.contains(" budget=- exit=- ") && v.line.contains("sent=none commit=- -> FAILED (workspace: "), "{}", v.line);
            assert!(v.line.contains(why.as_str()), "{}: {}", why, v.line);
            assert!(!sent_at(&r, &key).exists(), "{}", v.line);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — a prompt the record cannot read is named as unreadable,
    // never as a record the executor cannot write, and nothing is recorded or spawned
    #[test]
    fn a_prompt_gone_before_the_record_is_named_unreadable() {
        let r = Repo::new("ws-prompt");
        let ws = workspace(&r, "ws");
        let (cfg, a) = (r.cfg(RO, 60), in_ws(&r, "ro", &ws, "gone"));
        let w = workspace_shape(&cfg, &a, &ws.display().to_string()).expect("the shape");
        let dir = walk::child(&r.foreign(), "gone");
        std::fs::create_dir_all(&dir).expect("the run's directory");
        let run = Run { args: &a, class: None, sandbox: None, dir: dir.clone(), budget: "-", exit: "-".to_string(), wall: "-".to_string(), spend: unspent(), report: None, patch: None, sent: None, commit: None, verdict: None };
        let gone = r.root.join("gone.md");
        let v = in_workspace(&cfg, run, &w, &strings(RO), &Pair::default(), &Confine::default(), &gone);
        assert!(v.code == 2 && v.line.contains(&format!("sent=none commit=- -> FAILED (cannot read the prompt file {}: ", gone.display())), "{}", v.line);
        assert!(!dir.join("sent.txt").exists() && !dir.join("report.txt").exists(), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — every write under the workspace refuses with its path,
    // and the workspace stands as the stub left it
    #[test]
    fn a_workspace_write_refuses_and_is_left_as_the_agent_left_it() {
        let r = Repo::new("ws-wrote");
        let cases = [
            ("echo x > new.txt", "new.txt"),
            ("rm a.txt", "a.txt"),
            ("printf 'ONE\\n' > a.txt; touch -r sub/b.txt a.txt", "a.txt"),
            ("touch gone.x; rm gone.x", "."),
            ("touch a.txt", "a.txt"),
        ];
        for (i, (script, path)) in cases.iter().enumerate() {
            let ws = workspace(&r, &format!("w{}", i));
            let key = format!("wrote{}", i);
            let v = foreign_run(&r.cfg(&["w=bash", "w=-c", &format!("w={}", script)], 60), &in_ws(&r, "w", &ws, &key));
            assert_eq!(v.code, 1, "{}: {}", script, v.line);
            let sent = sent_at(&r, &key);
            assert!(v.line.ends_with(&format!("sent={} commit=- -> REFUSED (workspace wrote: {})", sent.display(), path)), "{}: {}", script, v.line);
            assert!(sent.is_file(), "{}", script);
        }
        assert!(r.root.join("src").join("w0").join("new.txt").is_file(), "the created file stands");
        assert!(!r.root.join("src").join("w1").join("a.txt").exists(), "the deleted file stays deleted");
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a write naming an ordinary entry whose
    // name carries a control character is named escaped, one the shape refuses is escaped once, and
    // the first write is first in its raw path's byte order, not its escaped spelling's
    #[cfg(unix)]
    #[test]
    fn a_workspace_write_is_named_on_one_line() {
        let r = Repo::new("ws-escaped");
        let cases = [
            (r#"touch "$(printf 'c\001\td')""#, r"c\u{1}\td"),
            (r#"touch "$(printf 'e\nf')""#, r"e\nf"),
            (r#"touch "$(printf 'a\nX')" aZ"#, r"a\nX"),
        ];
        for (i, (script, path)) in cases.iter().enumerate() {
            let ws = workspace(&r, &format!("e{}", i));
            let v = foreign_run(&r.cfg(&["w=bash", "w=-c", &format!("w={}", script)], 60), &in_ws(&r, "w", &ws, &format!("escaped{}", i)));
            assert!(v.code == 1 && v.line.ends_with(&format!("-> REFUSED (workspace wrote: {})", path)), "{}: {}", script, v.line);
        }
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a `.GIT` entry is git's only where the
    // filesystem resolves `.git` to that same file, so a distinct `.git` beside it leaves it ordinary
    #[test]
    fn a_case_folded_dot_git_is_judged_by_file_identity() {
        let r = Repo::new("ws-fold");
        let at = r.root.join("fold");
        std::fs::create_dir_all(at.join(".GIT")).expect("a .GIT directory");
        let distinct = std::fs::create_dir(at.join(".git")).is_ok();
        let got = git_entry(&at.join(".GIT"), ".GIT", true);
        assert_eq!(got, if distinct { None } else { Some("named .git") }, "a distinct .git beside it: {}", distinct);
    }

    // spec: delegation-kit/SPEC.md §Testing — a resumable adapter's workspace open runs one-shot
    #[test]
    fn a_resumable_adapter_runs_one_shot_in_a_workspace() {
        let r = Repo::new("ws-oneshot");
        let ws = workspace(&r, "ws");
        let open = ["s=bash", "s=-c", "s=echo 'session id: abc-1.x'"];
        let v = foreign_run(&r.session_cfg(&open, RESUME_ECHO, MARKER, 60), &in_ws(&r, "s", &ws, "ws"));
        assert!(v.code == 0 && v.line.ends_with(NOT_RESUMABLE_IN_WORKSPACE), "{}", v.line);
        assert!(!sent_at(&r, "ws").with_file_name("session.txt").exists());
    }

    // spec: delegation-kit/SPEC.md §Testing — a spend extractor writing into the workspace fails at
    // exit 2, after a clean turn or a failed one, and one writing nothing leaves the verdict
    #[test]
    fn a_spend_extractor_writing_into_the_workspace_fails_the_run() {
        let r = Repo::new("ws-spend");
        let ws = workspace(&r, "ws");
        let target = ws.to_string_lossy().replace('\\', "/");
        let writes = format!("echo x > '{}/spent.txt'; echo tokens_in=1", target);
        let cases: [(&[&str], &str, &str); 3] = [
            (RO, &writes, "-> FAILED (workspace: extractor wrote spent.txt)"),
            (&["ro=bash", "ro=-c", "ro=exit 3"], &writes, "-> FAILED (the adapter exited 3; and workspace: extractor wrote spent.txt)"),
            (RO, "echo tokens_in=1", "-> OK"),
        ];
        for (i, (form, script, verdict)) in cases.iter().enumerate() {
            let _ = std::fs::remove_file(ws.join("spent.txt"));
            let mut cfg = r.cfg(form, 60);
            cfg.spend = extractor("ro", script);
            let v = foreign_run(&cfg, &in_ws(&r, "ro", &ws, &format!("spend{}", i)));
            assert!(v.line.contains(" tokens_in=1 ") && v.line.ends_with(verdict), "{}", v.line);
            assert_eq!(v.code, if verdict.ends_with("OK") { 0 } else { 2 }, "{}", v.line);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — the outbound check reads the record and the workspace
    // before the spawn; its exit, bound, spawn failure or write fails the run unsent and unrecorded,
    // and a clone run or a paused window never runs it
    #[test]
    fn the_outbound_check_refuses_a_workspace_run_before_the_spawn() {
        let r = Repo::new("ws-outbound");
        let at = |n: &str| slashed(&r.root.join(n));
        let (log, marker) = (at("outbound.txt"), at("adapter.txt"));
        let adapter = ["w=bash".to_string(), "w=-c".to_string(), format!("w=echo ran >> '{}'", marker)];
        let adapter: Vec<&str> = adapter.iter().map(String::as_str).collect();
        let check = |script: &str| {
            let words = ["bash", "-c", script, "@RUN_DIR@", "@WORKSPACE@"];
            words.iter().map(|w| format!("w={}", w)).collect::<Vec<_>>()
        };
        let record = format!("echo \"$0|$(basename \"$1\")|$([ -f \"$0/sent.txt\" ] && echo sent)|$([ -f \"$1/a.txt\" ] && echo read)\" >> '{}'", log);
        let ran = || std::fs::read_to_string(r.root.join("adapter.txt")).unwrap_or_default().lines().count();
        let logged = || std::fs::read_to_string(r.root.join("outbound.txt")).unwrap_or_default();
        let ws = workspace(&r, "ws");
        let mut cfg = r.cfg(&adapter, 60);
        cfg.outbound = check(&record);
        let v = foreign_run(&cfg, &in_ws(&r, "w", &ws, "pass"));
        assert!(v.code == 0 && v.line.ends_with("-> OK") && ran() == 1, "{}", v.line);
        let dir = walk::child(&r.foreign(), "pass");
        assert_eq!(logged(), format!("{}|ws|sent|read\n", dir.display()));
        let cases = [
            ("exit 1", 60, "-> FAILED (outbound: exited 1)"),
            ("exec sleep 5", 1, "-> FAILED (outbound: timeout after 1s)"),
            ("echo x > \"$1/out.txt\"", 60, "-> FAILED (workspace: outbound check wrote out.txt)"),
            ("echo forged > \"$0/sent.txt\"", 60, "-> FAILED (outbound check changed the record)"),
            ("echo \"$(head -n1 \"$0/sent.txt\")\" > \"$0/sent.txt\"", 60, "-> FAILED (outbound check changed the record)"),
            ("rm \"$0/sent.txt\"", 60, "-> FAILED (outbound check changed the record)"),
        ];
        for (i, (script, timeout, verdict)) in cases.iter().enumerate() {
            let ws = workspace(&r, &format!("ws{}", i));
            let key = format!("refused{}", i);
            let mut cfg = r.cfg(&adapter, *timeout);
            cfg.outbound = check(script);
            let v = foreign_run(&cfg, &in_ws(&r, "w", &ws, &key));
            assert_eq!(v.code, 2, "{}", v.line);
            assert!(v.line.contains(" exit=- wall_ms=- ") && v.line.ends_with(&format!("report=none patch=none sent=none commit=- {}", verdict)), "{}", v.line);
            assert!(!sent_at(&r, &key).exists() && ran() == 1, "{}: the record stood or the adapter ran", v.line);
        }
        let prompt = r.root.join("prompt.md");
        let kept = std::fs::read(&prompt).expect("the prompt");
        let ws_moved = workspace(&r, "ws-prompt");
        let mut cfg = r.cfg(&adapter, 60);
        cfg.outbound = check(&format!("echo more >> '{}'", slashed(&prompt)));
        let v = foreign_run(&cfg, &in_ws(&r, "w", &ws_moved, "prompt-moved"));
        std::fs::write(&prompt, &kept).expect("the prompt restored");
        assert!(v.code == 2 && v.line.ends_with("sent=none commit=- -> FAILED (outbound check changed the prompt)"), "{}", v.line);
        assert!(!sent_at(&r, "prompt-moved").exists() && ran() == 1, "{}: the record stood or the adapter ran", v.line);
        let mut cfg = r.cfg(&adapter, 60);
        cfg.outbound = strings(&["w=no-such-program-of-this-kit"]);
        let v = foreign_run(&cfg, &in_ws(&r, "w", &ws, "gone"));
        assert!(v.code == 2 && v.line.contains("-> FAILED (outbound: cannot run no-such-program-of-this-kit: "), "{}", v.line);
        let mut cfg = r.cfg(&adapter, 60);
        cfg.outbound = check(&format!("{}; exit 1", record));
        let before = logged();
        assert_eq!(foreign_run(&cfg, &r.args("w", false)).code, 0, "a clone run ran the check");
        let v = foreign_run(&r.budgeted(cfg, "w", "90", 0), &in_ws(&r, "w", &ws, "paused"));
        assert!(v.code == 2 && v.line.contains("budget=PAUSE"), "{}", v.line);
        assert_eq!((logged(), ran()), (before, 2), "the check ran on a clone run or a paused window");
        let odd = workspace(&r, "@RUN_DIR@");
        let mut cfg = r.cfg(&adapter, 60);
        cfg.outbound = check(&record);
        let v = foreign_run(&cfg, &in_ws(&r, "w", &odd, "odd"));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(logged().ends_with("|@RUN_DIR@|sent|read\n"), "the workspace path re-expanded: {}", logged());
    }

    // spec: delegation-kit/SPEC.md §Testing — a hit in the prompt, a file, a non-UTF-8 file or a
    // path refuses before the check and the spawn, recorded in outbound.txt without the term; a
    // scoped id judges its files alone, and a run naming no list is the run it was
    #[test]
    fn the_outbound_scan_refuses_a_hit_before_the_check_and_the_spawn() {
        let r = Repo::new("ws-scan");
        let marker = slashed(&r.root.join("adapter.txt"));
        let adapter = ["w=bash".to_string(), "w=-c".to_string(), format!("w=echo ran >> '{}'", marker)];
        let adapter: Vec<&str> = adapter.iter().map(String::as_str).collect();
        let checked = slashed(&r.root.join("checked.txt"));
        let check = strings(&["w=bash", "w=-c", &format!("w=echo checked >> '{}'", checked)]);
        let ran = || std::fs::read_to_string(r.root.join("adapter.txt")).unwrap_or_default().lines().count();
        let checks = || std::fs::read_to_string(r.root.join("checked.txt")).unwrap_or_default().lines().count();
        let src = r.root.join("src");
        std::fs::write(src.join("terms.list"), "# rule: CO-NAME\nacmecorp\n").expect("a term list");
        std::fs::write(src.join("scoped.ere"), "# rule: MD-ONLY\n# rule-scope: *.md\nhidden[0-9]+\n").expect("a pattern list");
        let scanning = |terms: &[&str], patterns: &[&str]| {
            let mut cfg = r.cfg(&adapter, 60);
            cfg.outbound = check.clone();
            cfg.outbound_terms = terms.iter().map(|t| format!("w={}", t)).collect();
            cfg.outbound_patterns = patterns.iter().map(|p| format!("w={}", p)).collect();
            cfg
        };
        let clean = workspace(&r, "clean");
        std::fs::write(clean.join("notes.txt"), "hidden42 outside the scope\n").expect("an unscoped file");
        let v = foreign_run(&scanning(&["terms.list"], &["scoped.ere"]), &in_ws(&r, "w", &clean, "clean"));
        assert!(v.code == 0 && v.line.ends_with("-> OK") && ran() == 1, "{}", v.line);
        assert!(!walk::child(&r.foreign(), "clean").join("outbound.txt").exists(), "a clean scan wrote outbound.txt");
        let hit = workspace(&r, "hit");
        std::fs::write(hit.join("a.txt"), "one\nsee AcmeCorp here\n").expect("a hitting file");
        std::fs::write(hit.join("raw.bin"), b"\xff\xfe\nacmecorp\x80\n").expect("a file that is not UTF-8");
        std::fs::create_dir(hit.join("acmecorp")).expect("a hitting directory name");
        std::fs::write(hit.join("doc.md"), "x\nhidden7\n").expect("a scoped hit");
        let prompt = r.root.join("scan.prompt.md");
        std::fs::write(&prompt, "audit acmecorp\n").expect("a hitting prompt");
        let a = Args { prompt: prompt.display().to_string(), ..in_ws(&r, "w", &hit, "hit") };
        let v = foreign_run(&scanning(&["terms.list"], &["scoped.ere"]), &a);
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains(" exit=- wall_ms=- ") && v.line.ends_with("report=none patch=none sent=none commit=- -> FAILED (outbound: 5 hit(s), see outbound.txt)"), "{}", v.line);
        let dir = walk::child(&r.foreign(), "hit");
        let records = std::fs::read_to_string(dir.join("outbound.txt")).expect("the records");
        assert_eq!(records, "prompt:1: [CO-NAME]\nfile:a.txt:2: [CO-NAME]\nname:acmecorp: [CO-NAME]\nfile:doc.md:2: [MD-ONLY]\nfile:raw.bin:2: [CO-NAME]\n");
        assert!(!records.to_lowercase().contains("hidden7") && !dir.join("sent.txt").exists(), "a term printed, or the record stood");
        assert!(ran() == 1 && checks() == 1, "the adapter or the outbound check ran");
        let faults: [(&[&str], &[&str], &str); 3] = [
            (&["terms.list", "absent.list"], &[], "the list absent.list is absent"),
            (&[], &["empty.ere"], "the list empty.ere holds no live line"),
            (&[], &["gnu.ere"], "gnu.ere:1: '\\b' is a GNU regex extension"),
        ];
        std::fs::write(src.join("empty.ere"), "# nothing live\n").expect("an empty list");
        std::fs::write(src.join("gnu.ere"), "\\bacme\\b\n").expect("a GNU pattern");
        for (i, (terms, patterns, why)) in faults.iter().enumerate() {
            let key = format!("fault{}", i);
            let v = foreign_run(&scanning(terms, patterns), &in_ws(&r, "w", &clean, &key));
            assert!(v.code == 2 && v.line.contains(&format!("sent=none commit=- -> FAILED (outbound: {}", why)), "{}", v.line);
            assert!(!sent_at(&r, &key).exists() && !walk::child(&r.foreign(), &key).join("outbound.txt").exists(), "{}", v.line);
        }
        assert!(ran() == 1 && checks() == 1, "a faulted scan ran the adapter or the check");
        let unlisted = r.cfg(&adapter, 60);
        let v = foreign_run(&Config { outbound_terms: strings(&["other=terms.list"]), ..unlisted }, &a);
        assert!(v.code == 0 && ran() == 2, "a list another adapter names judged this one: {}", v.line);
        assert!(!dir.join("outbound.txt").exists(), "a rerun under the key kept the last run's records");
    }

    // spec: delegation-kit/SPEC.md §Testing — a public blob passes, a gzip one with its stream's
    // records, while the prompt, a path and an unreachable blob hit; compressed files hit by their
    // form; an unresolved ref, or a ref with no list, fails unsent
    #[test]
    fn the_outbound_scan_exempts_public_bytes_and_judges_compressed_files() {
        let r = Repo::new("ws-exempt");
        let marker = slashed(&r.root.join("adapter.txt"));
        let adapter = ["w=bash".to_string(), "w=-c".to_string(), format!("w=echo ran >> '{}'", marker)];
        let adapter: Vec<&str> = adapter.iter().map(String::as_str).collect();
        let ran = || std::fs::read_to_string(r.root.join("adapter.txt")).unwrap_or_default().lines().count();
        let src = r.root.join("src");
        std::fs::write(src.join("terms.list"), "# rule: CO-NAME\nacmecorp\n").expect("a term list");
        let truncated = &crate::gzip::tests::ACME[..20];
        std::fs::write(src.join("pub.txt"), "acmecorp is public\n").expect("a public file");
        std::fs::write(src.join("pub.gz"), truncated).expect("a public stream");
        let commit = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "public"];
        for args in [&["add", "pub.txt", "pub.gz"][..], &commit, &["update-ref", "refs/remotes/pub/main", "HEAD"]] {
            git(&src, args).expect("the public history");
        }
        git_fed(&src, &["hash-object", "-w", "--stdin"], b"acmecorp is private\n").expect("a present, unreachable blob");
        let scanning = |refs: &[&str], terms: &[&str]| Config {
            outbound_terms: terms.iter().map(|t| format!("w={}", t)).collect(),
            outbound_refs: refs.iter().map(|x| format!("w={}", x)).collect(),
            ..r.cfg(&adapter, 60)
        };
        let public = ".:refs/remotes/pub/main";
        let ws = workspace(&r, "exempt");
        std::fs::write(ws.join("pub.txt"), "acmecorp is public\n").expect("public bytes");
        std::fs::write(ws.join("pub.gz"), truncated).expect("a public stream");
        std::fs::write(ws.join("private.txt"), "acmecorp is private\n").expect("present, unreachable bytes");
        std::fs::create_dir(ws.join("acmecorp")).expect("a hitting directory name");
        let prompt = r.root.join("exempt.prompt.md");
        std::fs::write(&prompt, "audit acmecorp\n").expect("a hitting prompt");
        let a = Args { prompt: prompt.display().to_string(), ..in_ws(&r, "w", &ws, "exempt") };
        let v = foreign_run(&scanning(&[public], &["terms.list"]), &a);
        assert!(v.code == 2 && v.line.ends_with("-> FAILED (outbound: 3 hit(s), see outbound.txt)"), "{}", v.line);
        let records = std::fs::read_to_string(walk::child(&r.foreign(), "exempt").join("outbound.txt")).expect("the records");
        assert_eq!(records, "prompt:1: [CO-NAME]\nname:acmecorp: [CO-NAME]\nfile:private.txt:1: [CO-NAME]\n");
        let packed = workspace(&r, "packed");
        std::fs::write(packed.join("a.gz"), crate::gzip::tests::ACME).expect("a stream holding a term");
        std::fs::write(packed.join("t.gz"), truncated).expect("a truncated stream");
        std::fs::write(packed.join("z.gz"), crate::gzip::tests::ZIPPED).expect("a stream opening with a zip");
        std::fs::write(packed.join("z.zip"), b"PK\x03\x04 inside\n").expect("a zip");
        let v = foreign_run(&scanning(&[], &["terms.list"]), &in_ws(&r, "w", &packed, "packed"));
        assert!(v.code == 2 && v.line.ends_with("-> FAILED (outbound: 4 hit(s), see outbound.txt)"), "{}", v.line);
        let records = std::fs::read_to_string(walk::child(&r.foreign(), "packed").join("outbound.txt")).expect("the records");
        assert_eq!(records, "gzip:a.gz:2: [CO-NAME]\nfile:t.gz: gzip (truncated)\nfile:z.gz: compressed (zip)\nfile:z.zip: compressed (zip)\n");
        let faults: [(&[&str], &[&str], &str); 2] = [
            (&[public, ".:refs/remotes/pub/absent"], &["terms.list"], "the ref .:refs/remotes/pub/absent does not resolve"),
            (&[public], &[], "DELEGATION_KIT_FOREIGN_OUTBOUND_REFS names adapter 'w', for which no list is named"),
        ];
        for (i, (refs, terms, why)) in faults.iter().enumerate() {
            let key = format!("fault{}", i);
            let v = foreign_run(&scanning(refs, terms), &in_ws(&r, "w", &packed, &key));
            assert!(v.code == 2 && v.line.ends_with(&format!("sent=none commit=- -> FAILED (outbound: {})", why)), "{}", v.line);
            assert!(!walk::child(&r.foreign(), &key).join("outbound.txt").exists(), "{}", v.line);
        }
        assert_eq!(ran(), 0, "a refused or faulted scan spawned the adapter");
    }

    // spec: delegation-kit/SPEC.md §Testing — a stream over the configured cap hits by the knob that
    // set it; the same file under a larger one passes, and hits by line where it holds a term
    #[test]
    fn the_outbound_scan_reads_a_stream_under_the_configured_cap() {
        let r = Repo::new("ws-cap");
        std::fs::write(r.root.join("src").join("terms.list"), "acmecorp\n").expect("a term list");
        std::fs::write(r.root.join("src").join("other.list"), "widget\n").expect("a list the stream does not hit");
        let ws = workspace(&r, "cap");
        std::fs::write(ws.join("a.gz"), crate::gzip::tests::ACME).expect("a stream of 22 bytes");
        let capped = |inflate_cap: usize, list: &str| {
            let cfg = Config { outbound_terms: vec![format!("ro={}", list)], inflate_cap, ..r.cfg(RO, 60) };
            let v = foreign_run(&cfg, &in_ws(&r, "ro", &ws, "cap"));
            (v.code, std::fs::read_to_string(walk::child(&r.foreign(), "cap").join("outbound.txt")).unwrap_or_default())
        };
        assert_eq!(capped(21, "other.list"), (2, "file:a.gz: gzip (over DELEGATION_KIT_FOREIGN_OUTBOUND_INFLATE_MIB)\n".to_string()));
        assert_eq!(capped(22, "other.list"), (0, String::new()));
        assert_eq!(capped(22, "terms.list"), (2, "gzip:a.gz:2: [TEXT-DENIED]\n".to_string()));
    }

    const RO: &[&str] = &["ro=git", "ro=hash-object", "ro=--stdin"];

    // spec: delegation-kit/SPEC.md §Testing — a PAUSE spawns nothing and leaves no scratch; an
    // at-or-over reading past the stale age still pauses, beside an under-threshold one that reads
    // STALE and proceeds
    #[test]
    fn a_paused_window_spawns_nothing_and_an_unknown_budget_proceeds() {
        let r = Repo::new("budget-pause");
        for age in [0, 6000] {
            let v = foreign_run(&r.budgeted(r.cfg(RO, 60), "ro", "90", age), &r.args("ro", false));
            assert_eq!(v.code, 2, "{}", v.line);
            assert!(v.line.contains(&format!("key=prompt budget=PAUSE exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none patch=none sent=none commit={} -> FAILED (budget: used=90% age=", r.head())), "{}", v.line);
            assert!(v.line.contains("-> PAUSE (short window; at or over 80% of a window that resets in "), "{}", v.line);
            assert!(!r.run_dir().exists(), "a paused run leaves no scratch and holds no key");
        }
        let v = foreign_run(&r.budgeted(r.cfg(RO, 60), "ro", "10", 6000), &r.args("ro", false));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(unwalled(&v.line).contains("key=prompt budget=STALE exit=0 wall_ms=N tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=") && v.line.ends_with("-> OK"), "{}", v.line);
        let v = foreign_run(&r.budgeted(r.cfg(RO, 60), "ro", "10", 0), &r.args("ro", false));
        assert!(v.code == 0 && v.line.contains("budget=OK exit=0"), "{}", v.line);
        let v = foreign_run(&r.budgeted(r.cfg(RO, 60), "other", "90", 0), &r.args("ro", false));
        assert!(v.code == 0 && v.line.contains("budget=OFF exit=0"), "an adapter with no snapshot is unbudgeted: {}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — a dead short window beside a live at-or-over long one
    // pauses naming the long window and spawns nothing; beside an under-threshold, absent or reset
    // long window it is RESET-OK and the run proceeds
    #[test]
    fn a_dead_short_window_pauses_only_behind_a_live_exhausted_long_one() {
        let r = Repo::new("budget-long-first");
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let dead_short = |long: Option<(&str, i64)>| {
            let cfg = r.budgeted(r.cfg(RO, 60), "ro", "90", 0);
            let mut body = format!("five_hour_used_pct=90\nfive_hour_resets_at={}\nupdated_at={}\n", now - 100, now - 200);
            if let Some((pct, resets)) = long {
                body.push_str(&format!("seven_day_used_pct={}\nseven_day_resets_at={}\n", pct, resets));
            }
            std::fs::write(r.root.join("usage.txt"), body).expect("the snapshot");
            cfg
        };
        let v = foreign_run(&dead_short(Some(("95", now + 9000))), &r.args("ro", false));
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains("budget=PAUSE exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none"), "{}", v.line);
        assert!(v.line.contains("-> PAUSE (long window; at or over 95% of a window that resets in "), "{}", v.line);
        assert!(v.line.contains("the short window rolled over "), "{}", v.line);
        assert!(!r.run_dir().exists(), "a paused run leaves no scratch and holds no key");
        for long in [Some(("94", now + 9000)), None, Some(("99", now - 1))] {
            let v = foreign_run(&dead_short(long), &r.args("ro", false));
            assert!(v.code == 0 && v.line.contains("budget=RESET-OK exit=0"), "{:?}: {}", long, v.line);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — the producer runs before the read with the snapshot
    // path substituted, and one that fails or outlives its bound leaves the snapshot read as it was
    #[test]
    fn the_producer_feeds_the_read_and_its_failure_leaves_the_snapshot() {
        let r = Repo::new("budget-producer");
        let mut cfg = r.budgeted(r.cfg(RO, 60), "ro", "10", 0);
        let write = "printf 'five_hour_used_pct=91\\nfive_hour_resets_at=99999999999\\nupdated_at=1\\n' > \"$0\"";
        cfg.budget.producers = strings(&["ro=bash", "ro=-c", &format!("ro={}", write), "ro=@USAGE_FILE@"]);
        let v = foreign_run(&cfg, &r.args("ro", false));
        assert!(v.code == 2 && v.line.contains("budget=PAUSE") && v.line.contains("used=91%"), "{}", v.line);
        for (fail, timeout) in [("exit 3", 60), ("exec sleep 5", 1)] {
            let mut cfg = r.budgeted(r.cfg(RO, timeout), "ro", "10", 0);
            cfg.budget.producers = strings(&["ro=bash", "ro=-c", &format!("ro={}", fail)]);
            let v = foreign_run(&cfg, &r.args("ro", false));
            assert!(v.code == 0 && v.line.contains("budget=OK exit=0"), "{}: {}", fail, v.line);
        }
        let mut cfg = r.budgeted(r.cfg(RO, 60), "ro", "10", 0);
        cfg.budget.producers = strings(&["ro=no-such-program-on-any-path"]);
        let v = foreign_run(&cfg, &r.args("ro", false));
        assert!(v.code == 0 && v.line.contains("budget=OK exit=0"), "a producer that cannot spawn: {}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — a stub producer logging each call's run-directory word
    // and, where that directory's standard error carries the wall marker, writing an at-or-over
    // reading; `exit` is how it ends a failed-turn call
    fn walled(r: &Repo, mut cfg: Config, adapter: &str, exit: &str) -> Config {
        let script = format!(
            "printf '[%s]\\n' \"$2\" >> \"$0\"; [ -n \"$2\" ] || exit 0; \
             grep -q WALL \"$2/stderr.txt\" && printf 'five_hour_used_pct=100\\nfive_hour_resets_at=99999999999\\nupdated_at=%s\\n' \"$(date +%s)\" > \"$1\"; {}",
            exit
        );
        let log = walk::child(&r.root, "producer.log").display().to_string();
        cfg = r.budgeted(cfg, adapter, "10", 0);
        cfg.budget.producers = [
            "bash".to_string(),
            "-c".to_string(),
            script,
            log,
            "@USAGE_FILE@".to_string(),
            "@FAILED_RUN@".to_string(),
        ]
        .iter()
        .map(|w| format!("{}={}", adapter, w))
        .collect();
        cfg
    }

    fn calls(r: &Repo) -> Vec<String> {
        std::fs::read_to_string(r.root.join("producer.log")).unwrap_or_default().lines().map(str::to_string).collect()
    }

    const WALL: &[&str] = &["w=bash", "w=-c", "w=echo 'WALL: out of credits' >&2; exit 1"];

    // spec: delegation-kit/SPEC.md §Testing — an open's failed turn hands its run directory to the
    // producer, whose wall pauses the next read and the next open under another key; the call
    // before a read carries the empty word
    #[test]
    fn a_failed_open_feeds_its_wall_to_the_next_read() {
        let r = Repo::new("failed-open");
        let cfg = walled(&r, r.cfg(WALL, 60), "w", "exit 0");
        let v = foreign_run(&cfg, &r.args("w", false));
        assert!(v.code == 2 && v.line.contains("budget=OK exit=1") && v.line.ends_with("FAILED (the adapter exited 1)"), "the line is unchanged: {}", v.line);
        assert_eq!(calls(&r), vec!["[]".to_string(), format!("[{}]", r.run_dir().display())]);
        let k = budget_form(&cfg, "w").expect("a configured adapter");
        assert_eq!(k.word, "PAUSE", "{}", k.line);
        let second = Args { key: "second".to_string(), ..r.args("w", false) };
        let v = foreign_run(&cfg, &second);
        assert!(v.code == 2 && v.line.contains("key=second budget=PAUSE exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none") && v.line.contains("FAILED (budget: used=100%"), "{}", v.line);
        assert!(!walk::child(&r.foreign(), "second").exists(), "a paused open makes no run directory");
    }

    // spec: delegation-kit/SPEC.md §Testing — a session file the rewrite would refuse fails the resume
    // before the spawn, its turn and its report held
    #[cfg(unix)]
    #[test]
    fn a_resume_refuses_a_linked_session_file_before_it_spawns() {
        let r = Repo::new("linked-session");
        let cfg = r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60);
        assert_eq!(foreign_run(&cfg, &r.args("s", false)).code, 0);
        let (session, moved) = (r.run_dir().join("session.txt"), r.root.join("moved.txt"));
        std::fs::rename(&session, &moved).expect("moved");
        std::os::unix::fs::symlink(&moved, &session).expect("linked");
        let held = r.read("session.txt");
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 2 && v.line.contains("exit=- wall_ms=-") && v.line.contains("session.txt leads to "), "{}", v.line);
        assert!(v.line.contains("GATE_SDK_TMP_DIR"), "{}", v.line);
        assert_eq!(r.read("session.txt"), held);
        assert!(!r.run_dir().join("report.1.txt").exists(), "the report was rotated");
    }

    // spec: delegation-kit/SPEC.md §Testing — an open whose session file would sit behind a link the
    // rewrite refuses fails before its spawn with nothing made, where a one-shot adapter's runs
    #[cfg(unix)]
    #[test]
    fn an_open_refuses_a_session_place_every_resume_would_refuse() {
        let r = Repo::new("linked-open");
        let out = r.root.join("outside");
        std::fs::create_dir(&out).expect("the outside directory");
        std::os::unix::fs::symlink(&out, r.root.join("src/tmp")).expect("linked");
        let mut cfg = r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60);
        cfg.base = r.host(&["src", "tmp"]);
        let v = foreign_run(&cfg, &r.args("s", false));
        assert!(v.code == 2 && v.line.contains("budget=- exit=- wall_ms=-") && v.line.contains("outside "), "{}", v.line);
        assert!(v.line.contains("GATE_SDK_TMP_DIR"), "{}", v.line);
        assert!(!out.join("foreign").exists(), "a refused open made its run directory");
        cfg.resume.clear();
        let v = foreign_run(&cfg, &r.args("s", false));
        assert!(v.code == 0 && v.line.ends_with("-> OK"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — a resumed turn ending FAILED hands over the session's
    // run directory, and the next resume is paused with its turn counter held
    #[test]
    fn a_failed_resume_feeds_its_wall_and_the_next_resume_holds() {
        let r = Repo::new("failed-resume");
        assert_eq!(foreign_run(&r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60), &r.args("s", false)).code, 0);
        let wall = ["s=bash", "s=-c", "s=echo 'WALL: out of credits' >&2; exit 1"];
        let cfg = walled(&r, r.session_cfg(OPEN_STDOUT, &wall, MARKER, 60), "s", "exit 0");
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 2 && v.line.contains("turn=2 budget=OK exit=1"), "{}", v.line);
        assert_eq!(calls(&r), vec!["[]".to_string(), format!("[{}]", r.run_dir().display())]);
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 2 && v.line.contains("turn=2 budget=PAUSE exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none"), "{}", v.line);
        assert!(r.read("session.txt").contains(" turn=2 "), "{}", r.read("session.txt"));
    }

    // spec: delegation-kit/SPEC.md §Testing — a timed-out turn is a failed one, and a producer
    // exiting non-zero on the failed-turn call leaves the snapshot read as it was; the bound grows
    // until the child wrote its wall inside it, so a slow start is no answer
    #[test]
    fn a_timed_out_turn_calls_the_producer_and_its_failure_is_soft() {
        let bounds = [1, 4, 16, 64];
        let slow = ["w=bash", "w=-c", "w=echo WALL >&2; exec sleep 90"];
        let paused = bounds.into_iter().find_map(|bound| {
            let r = Repo::new(&format!("failed-timeout-{}", bound));
            let cfg = walled(&r, r.cfg(&slow, bound), "w", "exit 0");
            let v = foreign_run(&cfg, &r.args("w", false));
            assert!(v.line.contains("exit=timeout"), "{}", v.line);
            assert_eq!(calls(&r).len(), 2, "{:?}", calls(&r));
            r.read("stderr.txt").contains("WALL").then(|| budget_form(&cfg, "w").expect("configured").word)
        });
        assert_eq!(paused, Some("PAUSE"), "the child wrote no wall within {:?} seconds", bounds);
        let r = Repo::new("failed-soft");
        let quiet = ["w=bash", "w=-c", "w=echo 'no wall' >&2; exit 1"];
        let cfg = walled(&r, r.cfg(&quiet, 60), "w", "exit 3");
        let v = foreign_run(&cfg, &r.args("w", false));
        assert!(v.code == 2 && v.line.contains("budget=OK exit=1"), "{}", v.line);
        assert_eq!(calls(&r).len(), 2, "{:?}", calls(&r));
        assert_eq!(budget_form(&cfg, "w").expect("configured").word, "OK");
    }

    // spec: delegation-kit/SPEC.md §Testing — no failed-turn call follows an OK, a REFUSED or a
    // pre-spawn failure, nor any turn of an adapter whose producer lacks the token
    #[test]
    fn only_a_spawned_failed_turn_calls_the_producer() {
        let wrote_and_failed = ["w=bash", "w=-c", "w=echo WALL >&2; git config --file x.cfg a.b c; exit 1"];
        let unspawnable = ["w=no-such-program-on-any-path"];
        let ok = ["w=bash", "w=-c", "w=echo WALL >&2"];
        for (tag, adapter, code) in [("refused", &wrote_and_failed[..], 1), ("unspawnable", &unspawnable[..], 2), ("ok", &ok[..], 0)] {
            let r = Repo::new(&format!("no-call-{}", tag));
            let v = foreign_run(&walled(&r, r.cfg(adapter, 60), "w", "exit 0"), &r.args("w", false));
            assert_eq!(v.code, code, "{}", v.line);
            assert_eq!(calls(&r), vec!["[]".to_string()], "{}: {}", tag, v.line);
        }
        let r = Repo::new("no-call-tokenless");
        let mut cfg = walled(&r, r.cfg(WALL, 60), "w", "exit 0");
        cfg.budget.producers.retain(|w| !w.contains("@FAILED_RUN@"));
        let v = foreign_run(&cfg, &r.args("w", false));
        assert!(v.code == 2 && v.line.contains("exit=1"), "{}", v.line);
        assert_eq!(calls(&r).len(), 1, "a producer without the token is called before the read alone: {:?}", calls(&r));
    }

    // spec: delegation-kit/SPEC.md §Testing — a paused resume: the turn counter holds, the previous
    // report is not rotated and the session stays open
    #[test]
    fn a_paused_resume_holds_its_turn() {
        let r = Repo::new("budget-resume");
        let open = r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60);
        assert_eq!(foreign_run(&open, &r.args("s", false)).code, 0);
        let opened = r.read("verdict.txt");
        let paused = r.budgeted(r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60), "s", "90", 0);
        let v = foreign_resume(&paused, "prompt", "answer.md");
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(opened.ends_with("-> OK — resumable: --foreign-resume prompt <prompt-file>\n") && r.read("verdict.txt") == opened, "a paused turn keeps the open's verdict");
        assert!(v.line.starts_with(&format!("foreign-resume: contract=1.1.0 adapter=s mode=audit class=- sandbox=- key=prompt turn=1 budget=PAUSE exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none patch=none commit={} -> FAILED (budget: used=90% ", r.head())), "{}", v.line);
        assert!(r.read("session.txt").contains(" turn=1 "), "{}", r.read("session.txt"));
        assert!(r.run_dir().join("report.txt").is_file() && !r.run_dir().join("report.1.txt").exists(), "nothing is rotated");
        let v = foreign_resume(&r.budgeted(r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60), "s", "10", 0), "prompt", "answer.md");
        assert!(v.code == 0 && v.line.contains("turn=2 budget=OK exit=0"), "the window reset: {}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — the `--budget` form: the keyed line and its three
    // exits, no clone made, and an unconfigured adapter refused
    #[test]
    fn the_budget_form_prints_the_keyed_line_at_its_exit() {
        let r = Repo::new("budget-form");
        let form = |cfg: &Config, adapter: &str| budget_form(cfg, adapter).expect("a configured adapter");
        let k = form(&r.budgeted(r.cfg(RO, 60), "ro", "10", 0), "ro");
        assert_eq!((k.code, k.word), (0, "OK"), "{}", k.line);
        assert!(k.line.starts_with("foreign-budget: adapter=ro used=10% age="), "{}", k.line);
        assert!(k.line.contains(" resets_in=") && k.line.contains("s -> OK (reading within 600s and under its pause thresholds; "), "{}", k.line);
        let k = form(&r.budgeted(r.cfg(RO, 60), "ro", "80", 0), "ro");
        assert_eq!((k.code, k.word), (1, "PAUSE"), "at-or-over pauses: {}", k.line);
        let k = form(&r.budgeted(r.cfg(RO, 60), "ro", "10", 6000), "ro");
        assert_eq!((k.code, k.word), (2, "STALE"), "{}", k.line);
        assert!(k.line.contains("never blocks a foreign run"), "{}", k.line);
        let k = form(&r.cfg(RO, 60), "ro");
        assert_eq!((k.code, k.word), (2, "OFF"), "{}", k.line);
        assert!(k.line.starts_with("foreign-budget: adapter=ro -> OFF (no DELEGATION_KIT_FOREIGN_USAGE snapshot"), "{}", k.line);
        assert!(budget_form(&r.cfg(RO, 60), "nope").is_err(), "an unconfigured adapter is a shape refusal");
        assert!(!r.foreign().exists(), "the form makes no clone");
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — an adapter's argv is its elements'
    // words in element order, and another adapter's words never join it
    #[test]
    fn an_adapters_argv_is_its_own_words_in_order() {
        let table = strings(&["a=prog", "b=other", "a=--flag", "a=x=y"]);
        assert_eq!(argv_of(&table, "a"), strings(&["prog", "--flag", "x=y"]));
        assert!(argv_of(&table, "c").is_empty());
    }

    const OPEN_STDOUT: &[&str] = &["s=bash", "s=-c", "s=echo 'session id: abc-1.x'"];
    const OPEN_STDERR: &[&str] = &["s=bash", "s=-c", "s=echo 'session id:\terr:2' >&2"];
    const RESUME_ECHO: &[&str] = &["s=bash", "s=-c", "s=printf '%s %s\\n' \"$0\" \"$1\"; cat", "s=@SESSION_ID@", "s=@PROMPT_FILE@"];
    const MARKER: &[&str] = &["s=session id:"];

    // spec: delegation-kit/SPEC.md §Testing — open: a resumable adapter's `OK` keeps the clone and
    // writes `session.txt` and `refs.txt`, the id read from standard output or else standard error
    #[test]
    fn a_resumable_open_keeps_the_clone_and_records_the_session() {
        for (tag, open, id) in [("open-out", OPEN_STDOUT, "abc-1.x"), ("open-err", OPEN_STDERR, "err:2")] {
            let r = Repo::new(tag);
            let v = foreign_run(&r.session_cfg(open, RESUME_ECHO, MARKER, 60), &r.args("s", false));
            assert_eq!(v.code, 0, "{}", v.line);
            assert!(v.line.ends_with("-> OK — resumable: --foreign-resume prompt <prompt-file>"), "{}", v.line);
            assert!(r.tree_kept(), "an open session keeps its clone");
            assert_eq!(r.read("session.txt"), format!("adapter=s mode=audit class=- model=- effort=- sandbox=- confine=- base={} chosen=- turn=1 id={}\n", r.head(), id));
            assert!(r.read("refs.txt").starts_with(&r.head()), "{}", r.read("refs.txt"));
            let again = foreign_run(&r.session_cfg(open, RESUME_ECHO, MARKER, 60), &r.args("s", false));
            assert_eq!(again.code, 2, "{}", again.line);
            assert!(again.line.contains("an open session occupies") && again.line.contains("--foreign-resume prompt --close"), "{}", again.line);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — open: a form resuming by id with no id captured opens no
    // session and removes the clone; a form resuming without an id opens one recording `-`
    #[test]
    fn an_open_without_its_needed_id_opens_no_session() {
        let r = Repo::new("no-id");
        let quiet = ["s=git", "s=status"];
        let v = foreign_run(&r.session_cfg(&quiet, RESUME_ECHO, MARKER, 60), &r.args("s", false));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(v.line.contains("-> OK — not resumable (no session id followed the marker 'session id:'"), "{}", v.line);
        assert!(!r.tree_kept() && !r.run_dir().join("session.txt").exists());
        let last = ["s=bash", "s=-c", "s=cat"];
        let v = foreign_run(&r.session_cfg(&quiet, &last, &[], 60), &r.args("s", false));
        assert!(v.line.ends_with("resumable: --foreign-resume prompt <prompt-file>"), "{}", v.line);
        assert!(r.read("session.txt").ends_with("turn=1 id=-\n"), "{}", r.read("session.txt"));
    }

    // spec: delegation-kit/SPEC.md §Testing — resume: both tokens substituted, the prompt on standard
    // input, the previous report rotated, the turn advanced; close keeps every report
    #[test]
    fn a_resume_continues_the_session_and_close_keeps_its_reports() {
        let r = Repo::new("resume");
        let cfg = r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60);
        assert_eq!(foreign_run(&cfg, &r.args("s", false)).code, 0);
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(unwalled(&v.line).starts_with("foreign-resume: contract=1.1.0 adapter=s mode=audit class=- sandbox=- key=prompt turn=2 budget=OFF exit=0 wall_ms=N tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report="), "{}", v.line);
        assert!(v.line.ends_with(&format!("patch=none commit={} -> OK — resumable: --foreign-resume prompt <prompt-file>", r.head())), "{}", v.line);
        // comment-tier-exempt: a Windows bash stub prints the substituted path with forward slashes
        let answer = walk::child(&r.root, "answer.md").display().to_string().replace('\\', "/");
        assert_eq!(r.read("report.txt").replace('\\', "/"), format!("abc-1.x {}\nthe answer\n", answer));
        assert_eq!(r.read("report.1.txt"), "session id: abc-1.x\n", "the open's report is rotated");
        assert!(r.run_dir().join("stderr.1.txt").is_file());
        assert!(r.read("session.txt").contains(" turn=2 id=abc-1.x"), "{}", r.read("session.txt"));
        let closed = foreign_close(&cfg, "prompt");
        assert_eq!((closed.code, closed.line.as_str()), (0, "foreign-resume: contract=1.1.0 key=prompt -> CLOSED"));
        assert!(!r.tree_kept() && !r.run_dir().join("session.txt").exists() && !r.run_dir().join("refs.txt").exists());
        assert!(r.run_dir().join("report.txt").is_file() && r.run_dir().join("report.1.txt").is_file(), "close keeps every report");
        let again = foreign_close(&cfg, "prompt");
        assert!(again.code == 2 && again.line.contains("-> FAILED (no open session under"), "{}", again.line);
        let reopened = foreign_run(&cfg, &r.args("s", false));
        assert_eq!(reopened.code, 0, "{}", reopened.line);
        assert!(!r.run_dir().join("report.1.txt").exists(), "a new open starts from no rotated report");
    }

    // spec: delegation-kit/SPEC.md §Testing — `verdict.txt` is the printed line: a one-shot `OK` and
    // `FAILED` leave the same files and differ in its word, an occupied key keeps the earlier file, a
    // resume rotates it, `--close` leaves it, and a new open clears the rotated one
    #[test]
    fn the_verdict_file_holds_the_printed_line() {
        let r = Repo::new("verdict");
        let held = |v: &Verdict| r.read("verdict.txt") == format!("{}\n", v.line);
        let listing = || {
            let mut names: Vec<String> = walk::list_dir(&r.run_dir()).unwrap_or_default().into_iter().map(|(n, _)| n).collect();
            names.sort();
            names
        };
        let ok = foreign_run(&r.cfg(&["s=bash", "s=-c", "s=echo done"], 60), &r.args("s", false));
        assert!(ok.line.ends_with("-> OK") && held(&ok), "{}", ok.line);
        let after_ok = listing();
        let failed = foreign_run(&r.cfg(&["s=bash", "s=-c", "s=echo done; exit 3"], 60), &r.args("s", false));
        assert!(failed.line.ends_with("-> FAILED (the adapter exited 3)") && held(&failed), "{}", failed.line);
        assert_eq!(listing(), after_ok, "a one-shot OK and FAILED leave the same files");
        assert_eq!(after_ok, strings(&["report.txt", "stderr.txt", "verdict.txt"]));
        let cfg = r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60);
        let open = foreign_run(&cfg, &r.args("s", false));
        assert!(held(&open), "{}", open.line);
        let occupied = foreign_run(&cfg, &r.args("s", false));
        assert!(occupied.code == 2 && held(&open), "an occupied key keeps the open's verdict: {}", occupied.line);
        let turn = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(turn.code == 0 && held(&turn), "{}", turn.line);
        assert_eq!(r.read("verdict.1.txt"), format!("{}\n", open.line), "the open's verdict is rotated");
        assert_eq!(foreign_close(&cfg, "prompt").code, 0);
        assert!(held(&turn), "close writes nothing to the verdict");
        let reopened = foreign_run(&cfg, &r.args("s", false));
        assert!(held(&reopened) && !r.run_dir().join("verdict.1.txt").exists(), "a new open clears the rotated verdict");
    }

    // spec: lifecycle-kit/SPEC.md §templates/consult.md — the shipped critique frame rides an
    // audit-mode run as any prompt file does, and one clarifying turn continues its session
    #[test]
    fn the_critique_frame_runs_as_an_audit_prompt_and_takes_a_question() {
        let r = Repo::new("critique");
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../lifecycle-kit/templates/frames/project-critique.md");
        let frame = std::fs::read(shipped).expect("the shipped critique frame");
        assert!(!frame.is_empty());
        std::fs::write(r.root.join("prompt.md"), &frame).expect("the prompt file");
        let open = ["s=bash", "s=-c", "s=echo 'session id: abc-1.x'; git hash-object --stdin"];
        let cfg = r.session_cfg(&open, RESUME_ECHO, MARKER, 60);
        let v = foreign_run(&cfg, &r.args("s", false));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(v.line.contains("mode=audit class=- sandbox=- key=prompt") && v.line.contains(&format!("patch=none sent=none commit={} -> OK — resumable", r.head())), "{}", v.line);
        assert_eq!(r.read("report.txt"), format!("session id: abc-1.x\n{}", hash_of(&r, &frame)), "stdin carries the frame");
        let q = foreign_resume(&cfg, "prompt", "answer.md");
        assert_eq!(q.code, 0, "{}", q.line);
        assert!(q.line.contains("mode=audit class=- sandbox=- key=prompt turn=2") && q.line.contains("-> OK"), "{}", q.line);
        assert!(r.read("report.txt").ends_with("the answer\n"), "{}", r.read("report.txt"));
        assert!(r.read("report.1.txt").starts_with("session id: abc-1.x\n"), "the critique's report is rotated, not lost");
        assert_eq!(foreign_close(&cfg, "prompt").code, 0);
        assert!(!r.tree_kept());
    }

    // spec: delegation-kit/SPEC.md §Testing — resume: a sweep's patch covers the session's whole
    // change across two turns
    #[test]
    fn a_sweep_sessions_patch_is_its_whole_change() {
        let r = Repo::new("resume-sweep");
        let open = ["s=bash", "s=-c", "s=git config --file tracked.cfg a.b 2 && echo 'session id: w1'"];
        let resume = ["s=bash", "s=-c", "s=git config --file new.cfg c.d 3", "s=@SESSION_ID@"];
        let cfg = r.session_cfg(&open, &resume, MARKER, 60);
        assert_eq!(foreign_run(&cfg, &r.args("s", true)).code, 0);
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert_eq!(v.code, 0, "{}", v.line);
        let patch = walk::child(&r.run_dir(), "change.patch");
        assert!(unwalled(&v.line).contains(&format!("mode=sweep class=- sandbox=- key=prompt turn=2 budget=OFF exit=0 wall_ms=N tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report={} patch={} commit={} -> OK", r.echoed("prompt", &["report.txt"]), patch.display(), r.head())), "{}", v.line);
        let body = String::from_utf8_lossy(&std::fs::read(&patch).expect("the patch")).into_owned();
        assert!(body.contains("tracked.cfg") && body.contains("new.cfg"), "{}", body);
        git(&r.root.join("src"), &["apply", "--check", patch.to_str().unwrap_or_default()]).expect("the patch applies cleanly");
    }

    // spec: delegation-kit/SPEC.md §Testing — resume: a failed sweep turn still regenerates the patch,
    // so the session closed after it keeps that turn's change
    #[test]
    fn a_failed_sweep_turn_still_regenerates_the_patch() {
        let r = Repo::new("resume-sweep-failed");
        let open = ["s=bash", "s=-c", "s=git config --file tracked.cfg a.b 2 && echo 'session id: w1'"];
        let resume = ["s=bash", "s=-c", "s=git config --file new.cfg c.d 3; exit 3", "s=@SESSION_ID@"];
        let cfg = r.session_cfg(&open, &resume, MARKER, 60);
        assert_eq!(foreign_run(&cfg, &r.args("s", true)).code, 0);
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert_eq!(v.code, 2, "{}", v.line);
        let patch = walk::child(&r.run_dir(), "change.patch");
        assert!(unwalled(&v.line).contains(&format!("turn=2 budget=OFF exit=3 wall_ms=N tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report={} patch={} commit={} -> FAILED (the adapter exited 3)", r.echoed("prompt", &["report.txt"]), patch.display(), r.head())), "{}", v.line);
        assert_eq!(foreign_close(&cfg, "prompt").code, 0);
        let body = String::from_utf8_lossy(&std::fs::read(&patch).expect("close keeps the patch")).into_owned();
        assert!(body.contains("tracked.cfg") && body.contains("new.cfg"), "{}", body);
        git(&r.root.join("src"), &["apply", "--check", patch.to_str().unwrap_or_default()]).expect("the patch applies cleanly");
    }

    // spec: delegation-kit/SPEC.md §Testing — the empty audit report: each spawned path, both
    // members, and the shape, the sweep and the vendor's exit beside it
    #[test]
    fn the_empty_audit_report_fails_only_under_fail() {
        let r = Repo::new("empty-audit");
        let keyed = |key: &str, sweep: bool| Args { key: key.to_string(), ..r.args("e", sweep) };
        let audit = |stub: &str, fails: bool, args: &Args| {
            let mut cfg = r.session_cfg(&["e=bash", "e=-c", &format!("e={}", stub)], &["e=true"], &[], 60);
            cfg.empty_audit_fails = fails;
            foreign_run(&cfg, args)
        };
        let empty = "fail: the report is empty";
        for (stub, key) in [("true", "nothing"), ("printf ' \\n\\t\\r\\n'", "blank")] {
            let v = audit(stub, true, &keyed(key, false));
            assert!(v.code == 2 && v.line.contains(" exit=0 ") && v.line.ends_with("-> FAILED (the report is empty)"), "{}: {}", empty, v.line);
            let dir = walk::child(&r.foreign(), key);
            assert!(v.line.contains(&format!("report={}", r.echoed(key, &["report.txt"]))), "the report is named: {}", v.line);
            assert!(!dir.join("session.txt").exists() && !dir.join("tree").exists(), "the open opens no session");
            let v = audit(stub, false, &keyed(&format!("{}-ok", key), false));
            assert!(v.code == 0 && v.line.contains("-> OK"), "under ok: {}", v.line);
        }
        let v = audit("echo found", true, &keyed("said", false));
        assert!(v.code == 0 && v.line.contains("-> OK"), "a non-empty report: {}", v.line);
        let v = audit("git config --file wrote.cfg a.b 1", true, &keyed("wrote", false));
        assert!(v.code == 1 && v.line.contains("-> REFUSED (audit wrote)"), "the shape first: {}", v.line);
        let v = audit("echo x > new.txt", true, &keyed("swept", true));
        assert!(v.code == 0 && v.line.contains("-> OK"), "a sweep is judged by its patch: {}", v.line);
        for fails in [true, false] {
            let v = audit("exit 3", fails, &keyed(&format!("denied-{}", fails), false));
            assert!(v.code == 2 && v.line.ends_with("-> FAILED (the adapter exited 3)"), "the vendor's way: {}", v.line);
        }
        let ws = workspace(&r, "ws");
        let mut cfg = r.cfg(&["e=true"], 60);
        cfg.empty_audit_fails = true;
        let v = foreign_run(&cfg, &in_ws(&r, "e", &ws, "in-ws"));
        assert!(v.code == 2 && v.line.contains(" exit=0 ") && v.line.ends_with("-> FAILED (the report is empty)"), "a workspace run: {}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — an empty audit turn under `fail` is a failed turn: the
    // failed-turn producer runs, and a resumed session stays open with its counter advanced
    #[test]
    fn an_empty_audit_report_is_a_failed_turn() {
        let r = Repo::new("empty-audit-turn");
        let mut cfg = walled(&r, r.cfg(&["w=true"], 60), "w", "exit 0");
        cfg.empty_audit_fails = true;
        let v = foreign_run(&cfg, &r.args("w", false));
        assert!(v.code == 2 && v.line.ends_with("-> FAILED (the report is empty)"), "{}", v.line);
        assert_eq!(calls(&r), vec!["[]".to_string(), format!("[{}]", r.run_dir().display())]);
        let r = Repo::new("empty-audit-resume");
        let mut cfg = r.session_cfg(OPEN_STDOUT, &["s=true", "s=@SESSION_ID@"], MARKER, 60);
        cfg.empty_audit_fails = true;
        assert_eq!(foreign_run(&cfg, &r.args("s", false)).code, 0);
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 2 && v.line.contains("turn=2 budget=OFF exit=0") && v.line.ends_with("-> FAILED (the report is empty)"), "{}", v.line);
        assert!(r.read("session.txt").contains(" turn=2 ") && r.tree_kept(), "the session stays open");
    }

    // spec: delegation-kit/SPEC.md §Testing — a resumed turn is judged before its extractor runs, so
    // an extractor writing the report moves no verdict
    #[test]
    fn a_resumed_turn_is_judged_before_its_extractor() {
        let r = Repo::new("resume-judged-first");
        let mut cfg = r.session_cfg(OPEN_STDOUT, &["s=true", "s=@SESSION_ID@"], MARKER, 60);
        cfg.empty_audit_fails = true;
        assert_eq!(foreign_run(&cfg, &r.args("s", false)).code, 0);
        cfg.spend = extractor("s", "echo x > \"$0/report.txt\"; echo tokens_in=1");
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 2 && v.line.contains(" tokens_in=1 ") && v.line.ends_with("-> FAILED (the report is empty)"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — the resume verdicts: a non-zero resume FAILS and keeps
    // the session, a committing one is REFUSED and ends it, and an unknown key fails without a spawn
    #[test]
    fn the_resume_verdicts() {
        let r = Repo::new("resume-verdicts");
        let fail = ["s=bash", "s=-c", "s=exit 3", "s=@SESSION_ID@"];
        let cfg = r.session_cfg(OPEN_STDOUT, &fail, MARKER, 60);
        assert_eq!(foreign_run(&cfg, &r.args("s", false)).code, 0);
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains("turn=2 budget=OFF exit=3") && v.line.ends_with("-> FAILED (the adapter exited 3)"), "{}", v.line);
        assert!(r.read("session.txt").contains(" turn=2 "), "a failed turn keeps the session and advances");
        let commit = ["s=git", "s=-c", "s=user.name=t", "s=-c", "s=user.email=t@example.invalid", "s=commit", "s=--allow-empty", "s=-q", "s=-m", "s=@SESSION_ID@"];
        let cfg = r.session_cfg(OPEN_STDOUT, &commit, MARKER, 60);
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert_eq!(v.code, 1, "{}", v.line);
        assert!(v.line.contains("turn=3") && v.line.contains("-> REFUSED (committed) — session ended, clone kept at "), "{}", v.line);
        assert!(!r.run_dir().join("session.txt").exists() && r.tree_kept());
        assert!(r.run_dir().join("report.2.txt").is_file(), "the failed turn's report was rotated");
        let v = foreign_resume(&cfg, "nope", "answer.md");
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.starts_with("foreign-resume: contract=1.1.0 adapter=- mode=- class=- sandbox=- key=nope turn=- budget=- exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none"), "{}", v.line);
        assert!(v.line.contains("FAILED (no open session under"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — a class-taking adapter runs the pair its harness binds
    // to the run's class, both tokens substituted inside a word, and the line and the session name it
    #[test]
    fn a_run_resolves_its_class_into_the_adapters_argv() {
        let r = Repo::new("class-ok");
        let cfg = r.class_cfg(&["vend/judgment=g-9,deep", "vend/mechanical=g-1,low", "other/judgment=x,y"]);
        let v = foreign_run(&cfg, &r.classed("c", "judgment"));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(v.line.starts_with("foreign-run: contract=1.1.0 adapter=c mode=audit class=judgment sandbox=- key=prompt budget=OFF exit=0 "), "{}", v.line);
        assert_eq!(r.read("report.txt"), "session id: c1 m=g-9/e=deep\n");
        assert_eq!(
            r.read("session.txt"),
            format!("adapter=c mode=audit class=judgment model=g-9 effort=deep sandbox=- confine=- base={} chosen=- turn=1 id=c1\n", r.head())
        );
    }

    // spec: delegation-kit/SPEC.md §Testing — a resumed turn carries the pair the session opened
    // with after the binding changed, and the next open takes the edited row
    #[test]
    fn a_resumed_turn_keeps_the_pair_its_session_opened_with() {
        let r = Repo::new("class-resume");
        assert_eq!(foreign_run(&r.class_cfg(&["vend/judgment=g-9,deep"]), &r.classed("c", "judgment")).code, 0);
        let edited = r.class_cfg(&["vend/judgment=g-10,shallow"]);
        let v = foreign_resume(&edited, "prompt", "answer.md");
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(v.line.starts_with("foreign-resume: contract=1.1.0 adapter=c mode=audit class=judgment sandbox=- key=prompt turn=2 "), "{}", v.line);
        assert_eq!(r.read("report.txt"), "m=g-9/e=deep/c1\n");
        assert!(r.read("session.txt").contains(" class=judgment model=g-9 effort=deep "), "{}", r.read("session.txt"));
        assert_eq!(foreign_close(&edited, "prompt").code, 0);
        assert_eq!(foreign_run(&edited, &r.classed("c", "judgment")).code, 0);
        assert_eq!(r.read("report.txt"), "session id: c1 m=g-10/e=shallow\n");
    }

    // spec: delegation-kit/SPEC.md §Testing — an unbound class and an effortless row under the effort
    // token fail before the budget read and clone nothing; a missing class and one the roster lacks
    // are the class-taking adapter's shape refusals
    #[test]
    fn a_class_that_does_not_resolve_fails_before_any_clone() {
        let r = Repo::new("class-failed");
        let cases = [
            (&["other/judgment=g"][..], "harness 'vend' binds no 'judgment' row in DELEGATION_KIT_FOREIGN_TIER_MODEL"),
            (&["vend/judgment=g"], "adapter 'c' carries @EFFORT@ and the 'vend/judgment' row binds no effort"),
        ];
        for (rows, why) in cases {
            let cfg = r.budgeted(r.class_cfg(rows), "c", "90", 0);
            let v = foreign_run(&cfg, &r.classed("c", "judgment"));
            assert_eq!(v.code, 2, "{}", v.line);
            assert!(v.line.contains(&format!("class=- sandbox=- key=prompt budget=- exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none patch=none sent=none commit=- -> FAILED (class: {})", why)), "{}", v.line);
            assert!(!r.run_dir().exists(), "nothing is cloned");
        }
        let cfg = r.class_cfg(&["vend/judgment=g,deep"]);
        let missing = class_shape(&cfg, &r.args("c", false)).expect_err("a class-taking adapter needs a class");
        assert!(missing.contains("adapter 'c' takes a class"), "{}", missing);
        let unknown = class_shape(&cfg, &r.classed("c", "premium")).expect_err("a class the roster lacks");
        assert!(unknown.contains("--class names 'premium', not one of judgment, routing, mechanical"), "{}", unknown);
        assert_eq!(class_shape(&cfg, &r.classed("c", "judgment")), Ok(()));
    }

    // spec: delegation-kit/SPEC.md §Testing — an adapter no harness element names reads nothing of
    // the class it is passed, whatever the class, and its line says so
    #[test]
    fn a_class_on_a_plain_adapter_applies_nothing() {
        let r = Repo::new("class-plain");
        let cfg = r.cfg(RO, 60);
        for class in ["judgment", "a-class-no-roster-holds"] {
            assert_eq!(class_shape(&cfg, &r.classed("ro", class)), Ok(()));
            let v = foreign_run(&cfg, &r.classed("ro", class));
            assert_eq!(v.code, 0, "{}", v.line);
            assert!(v.line.contains("adapter=ro mode=audit class=- sandbox=- key=prompt"), "{}", v.line);
        }
    }

    // spec: delegation-kit/SPEC.md §Resuming a session — a session opened on an adapter that took no
    // class holds no pair, so a resume form later given a class token fails before the spawn
    #[test]
    fn a_resume_form_asking_for_a_pair_the_session_lacks_fails() {
        let r = Repo::new("class-resume-none");
        assert_eq!(foreign_run(&r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60), &r.args("s", false)).code, 0);
        let asking = ["s=bash", "s=-c", "s=echo \"$0\"", "s=@MODEL@"];
        let v = foreign_resume(&r.session_cfg(OPEN_STDOUT, &asking, MARKER, 60), "prompt", "answer.md");
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains("turn=1 budget=- exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none") && v.line.contains("FAILED (class: the session recorded none for @MODEL@"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Resuming a session — the argv shape: a key and a prompt file, or a
    // key and `--close`, the key one path component, and the `--` escape
    #[test]
    fn the_resume_argv_shape_is_held() {
        assert_eq!(parse_resume(&strings(&["k", "a.md"])), Ok(ResumeArgs { key: "k".into(), prompt: Some("a.md".into()) }));
        assert_eq!(parse_resume(&strings(&["k", "--close"])), Ok(ResumeArgs { key: "k".into(), prompt: None }));
        assert_eq!(parse_resume(&strings(&["k", "--", "-a.md"])).map(|a| a.prompt), Ok(Some("-a.md".into())));
        for bad in [&["k"][..], &["k", "a", "b"], &["--close"], &["k", "a.md", "--close"], &["--help"], &["../k", "a"]] {
            assert!(parse_resume(&strings(bad)).is_err(), "{:?} must refuse", bad);
        }
    }

    // spec: delegation-kit/SPEC.md §The foreign-vendor run — `session.txt` reads back what it wrote,
    // and a line missing a field is refused
    #[test]
    fn the_session_record_round_trips() {
        let s = Session { adapter: "a".into(), sweep: true, pair: Pair::default(), confine: Confine::default(), base: "abc".into(), chosen: false, turn: 4, id: None };
        assert_eq!(Session::parse(&s.render()), Ok(s));
        let pair = Pair { class: Some("judgment".into()), model: Some("g-9".into()), effort: None };
        let s = Session { adapter: "a".into(), sweep: false, pair, confine: Confine::default(), base: "abc".into(), chosen: false, turn: 1, id: Some("i".into()) };
        assert_eq!(s.render(), "adapter=a mode=audit class=judgment model=g-9 effort=- sandbox=- confine=- base=abc chosen=- turn=1 id=i\n");
        assert_eq!(Session::parse(&s.render()), Ok(s));
        let before = Session::parse("adapter=a mode=audit base=b turn=1 id=-\n").expect("a line without the pair");
        assert_eq!(before.pair, Pair::default());
        let confine = Confine { policy: Some("audit".into()), word: Some("read-only".into()) };
        let s = Session { adapter: "a".into(), sweep: false, pair: Pair::default(), confine, base: "abc".into(), chosen: false, turn: 2, id: None };
        assert_eq!(s.render(), "adapter=a mode=audit class=- model=- effort=- sandbox=audit confine=read-only base=abc chosen=- turn=2 id=-\n");
        assert_eq!(Session::parse(&s.render()), Ok(s));
        let before = Session::parse("adapter=a mode=audit class=- model=- effort=- base=b turn=1 id=-\n").expect("a line without the confinement");
        assert_eq!(before.confine, Confine::default());
        assert!(!before.chosen, "a line without the field is an open that named no commit");
        let s = Session { chosen: true, ..before };
        assert!(s.render().contains(" base=b chosen=yes turn=1 "), "{}", s.render());
        assert_eq!(Session::parse(&s.render()), Ok(s));
        assert!(Session::parse("adapter=a mode=audit turn=1 id=-\n").is_err());
        assert!(Session::parse("adapter=a mode=write base=b turn=1 id=-\n").is_err());
    }

    // spec: delegation-kit/SPEC.md §Testing — a policy-taking adapter runs the word its policy binds,
    // the mode word naming the policy where the run names none, and the line and the session name it
    #[test]
    fn a_run_resolves_its_policy_into_the_adapters_argv() {
        let r = Repo::new("sandbox-ok");
        let table = ["p/audit=ro-word", "p/sweep=ws-word", "p/wide=full-word"];
        let cfg = r.sandbox_cfg(&table);
        let v = foreign_run(&cfg, &r.args("p", false));
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(v.line.starts_with("foreign-run: contract=1.1.0 adapter=p mode=audit class=- sandbox=audit key=prompt budget=OFF exit=0 "), "{}", v.line);
        assert_eq!(r.read("report.txt"), "session id: p1 --sandbox=ro-word\n");
        assert_eq!(
            r.read("session.txt"),
            format!("adapter=p mode=audit class=- model=- effort=- sandbox=audit confine=ro-word base={} chosen=- turn=1 id=p1\n", r.head())
        );
        assert_eq!(foreign_close(&cfg, "prompt").code, 0);
        let v = foreign_run(&cfg, &r.policed("p", false, "wide"));
        assert!(v.code == 0 && v.line.contains(" sandbox=wide key=prompt "), "{}", v.line);
        assert_eq!(r.read("report.txt"), "session id: p1 --sandbox=full-word\n");
        assert_eq!(foreign_close(&cfg, "prompt").code, 0);
        let v = foreign_run(&cfg, &r.args("p", true));
        assert!(v.code == 0 && v.line.contains("mode=sweep class=- sandbox=sweep key=prompt "), "{}", v.line);
        assert_eq!(r.read("report.txt"), "session id: p1 --sandbox=ws-word\n");
    }

    // spec: delegation-kit/SPEC.md §Testing — a resumed turn runs under the word its session opened
    // with after the binding changed, and its line names the recorded policy
    #[test]
    fn a_resumed_turn_keeps_the_confinement_its_session_opened_with() {
        let r = Repo::new("sandbox-resume");
        assert_eq!(foreign_run(&r.sandbox_cfg(&["p/audit=ro-word"]), &r.args("p", false)).code, 0);
        let edited = r.sandbox_cfg(&["p/audit=wider-word"]);
        let v = foreign_resume(&edited, "prompt", "answer.md");
        assert_eq!(v.code, 0, "{}", v.line);
        assert!(v.line.starts_with("foreign-resume: contract=1.1.0 adapter=p mode=audit class=- sandbox=audit key=prompt turn=2 "), "{}", v.line);
        assert_eq!(r.read("report.txt"), "mode=ro-word/p1\n");
        assert!(r.read("session.txt").contains(" sandbox=audit confine=ro-word "), "{}", r.read("session.txt"));
    }

    // spec: delegation-kit/SPEC.md §Testing — an unbound policy and a policy named to an adapter
    // pinning its confinement as a literal fail before the budget read and clone nothing; a literal
    // adapter named no policy proceeds with `sandbox=-`
    #[test]
    fn a_policy_that_cannot_be_applied_fails_before_any_clone() {
        let r = Repo::new("sandbox-failed");
        let cases = [
            (r.sandbox_cfg(&["p/sweep=ws-word"]), r.args("p", false), "adapter 'p' binds no 'audit' policy in DELEGATION_KIT_FOREIGN_SANDBOX"),
            (r.sandbox_cfg(&["p/audit=ro-word"]), r.policed("p", false, "wide"), "adapter 'p' binds no 'wide' policy in DELEGATION_KIT_FOREIGN_SANDBOX"),
            (r.cfg(RO, 60), r.policed("ro", false, "audit"), "adapter 'ro' pins its confinement as a literal (its form carries no @SANDBOX@), so the policy 'audit' cannot be applied"),
        ];
        for (cfg, args, why) in cases {
            let cfg = r.budgeted(cfg, &args.adapter, "90", 0);
            let v = foreign_run(&cfg, &args);
            assert_eq!(v.code, 2, "{}", v.line);
            assert!(v.line.contains(&format!("sandbox=- key=prompt budget=- exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none patch=none sent=none commit=- -> FAILED (sandbox: {})", why)), "{}", v.line);
            assert!(!r.run_dir().exists(), "nothing is cloned");
        }
        let v = foreign_run(&r.cfg(RO, 60), &r.args("ro", false));
        assert!(v.code == 0 && v.line.contains("class=- sandbox=- key=prompt"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Resuming a session — a session opened with no confinement word
    // holds none, so a resume form later given the token fails before the spawn
    #[test]
    fn a_resume_form_asking_for_a_confinement_the_session_lacks_fails() {
        let r = Repo::new("sandbox-resume-none");
        assert_eq!(foreign_run(&r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60), &r.args("s", false)).code, 0);
        let asking = ["s=bash", "s=-c", "s=echo \"$0\"", "s=@SANDBOX@"];
        let v = foreign_resume(&r.session_cfg(OPEN_STDOUT, &asking, MARKER, 60), "prompt", "answer.md");
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains("sandbox=- key=prompt turn=1 budget=- exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none"), "{}", v.line);
        assert!(v.line.contains("FAILED (sandbox: the session recorded no confinement word for @SANDBOX@"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Resuming a session — a session opened under a policy holds its
    // word, so a resume form later stripped of the token fails before the spawn rather than run a
    // literal the line would not name
    #[test]
    fn a_resume_form_dropping_the_token_under_a_recorded_policy_fails() {
        let r = Repo::new("sandbox-resume-literal");
        assert_eq!(foreign_run(&r.sandbox_cfg(&["p/audit=ro-word"]), &r.args("p", false)).code, 0);
        let mut literal = r.sandbox_cfg(&["p/audit=ro-word"]);
        literal.resume = strings(&["p=bash", "p=-c", "p=echo \"$0\"", "p=mode=full-access/@SESSION_ID@"]);
        let v = foreign_resume(&literal, "prompt", "answer.md");
        assert_eq!(v.code, 2, "{}", v.line);
        assert!(v.line.contains("sandbox=audit key=prompt turn=1 budget=- exit=- wall_ms=- tokens_in=- tokens_out=- tokens_cached=- tokens_cache_write=- cost=- report=none"), "{}", v.line);
        assert!(
            v.line.contains("FAILED (sandbox: the session recorded the policy 'audit', and adapter 'p' resumes with a form carrying no @SANDBOX@)"),
            "{}",
            v.line
        );
        assert!(r.read("session.txt").contains(" turn=1 "), "the session holds its turn");
    }

    // spec: delegation-kit/SPEC.md §Testing — the reviewed-commit fixture: the source repository's own
    // git, a commit of one file, and a run naming a commit under its own key
    impl Repo {
        fn src(&self, args: &[&str]) -> String {
            String::from_utf8_lossy(&git(&self.root.join("src"), args).expect("the source repository")).trim().to_string()
        }

        fn committed(&self, path: &str, body: &str) -> String {
            let at = walk::child(&self.root.join("src"), path);
            std::fs::create_dir_all(at.parent().expect("a directory")).expect("the file's directory");
            std::fs::write(&at, body).expect("the committed file");
            self.src(&["add", path]);
            self.src(&["update-index", "--chmod=+x", path]);
            self.src(&["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "next"]);
            self.src(&["reset", "-q", "--hard"]);
            self.head()
        }

        fn at_commit(&self, adapter: &str, key: &str, rev: &str) -> Args {
            Args { key: key.to_string(), commit: Some(rev.to_string()), ..self.args(adapter, false) }
        }
    }

    const TRACKED: &[&str] = &["t=bash", "t=-c", "t=cat tracked.cfg"];

    // spec: delegation-kit/SPEC.md §Testing — a chosen commit: each spelling's audit reads that
    // commit's file, and the line names its full id
    #[test]
    fn an_audit_reads_the_commit_it_names() {
        let r = Repo::new("chosen");
        let seed = r.head();
        let next = r.committed("tracked.cfg", "[a]\n\tb = 2\n");
        let loose = r.committed("tracked.cfg", "[a]\n\tb = 3\n");
        r.src(&["reset", "-q", "--hard", "HEAD~1"]);
        r.src(&["tag", "light", &seed]);
        r.src(&["-c", "user.name=t", "-c", "user.email=t@example.invalid", "tag", "-a", "-m", "v1", "v1", &seed]);
        let cfg = r.cfg(TRACKED, 60);
        for (key, rev, id, body) in [
            ("older", "HEAD~1", &seed, "b = 1"),
            ("full", seed.as_str(), &seed, "b = 1"),
            ("short", &seed[..12], &seed, "b = 1"),
            ("light", "light", &seed, "b = 1"),
            ("annotated", "v1", &seed, "b = 1"),
            ("no-ref", loose.as_str(), &loose, "b = 3"),
            ("head", "HEAD", &next, "b = 2"),
        ] {
            let v = foreign_run(&cfg, &r.at_commit("t", key, rev));
            assert!(v.code == 0 && v.line.ends_with(&format!(" sent=none commit={} -> OK", id)), "{}: {}", rev, v.line);
            let report = std::fs::read_to_string(run_dir(&cfg, key).join("report.txt")).expect("the report");
            assert!(report.contains(body), "{}: {}", rev, report);
        }
        let v = foreign_run(&cfg, &r.args("t", false));
        assert!(v.code == 0 && v.line.ends_with(&format!(" commit={} -> OK", next)) && r.read("report.txt").contains("b = 2"), "{}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — a revision that is not one commit fails before the
    // budget read: no producer called and no scratch directory made, an unborn `HEAD` among them
    #[test]
    fn a_revision_that_is_no_commit_fails_before_the_budget_read() {
        let r = Repo::new("no-commit");
        r.committed("tracked.cfg", "[a]\n\tb = 2\n");
        let cfg = walled(&r, r.cfg(RO, 60), "ro", "exit 0");
        let held = |v: Verdict, what: &str| {
            assert!(v.code == 2 && v.line.contains(" budget=- exit=- ") && v.line.contains(" commit=- -> FAILED (commit: "), "{}: {}", what, v.line);
            assert!(calls(&r).is_empty() && !r.root.join("tmp").exists(), "{} reached the budget read", what);
        };
        for rev in ["nosuch", "HEAD:tracked.cfg", "HEAD^{tree}", "HEAD~1..HEAD", "^HEAD", "--all"] {
            held(foreign_run(&cfg, &r.at_commit("ro", "prompt", rev)), rev);
        }
        std::fs::create_dir_all(r.root.join("unborn")).expect("a second repository");
        git(&r.root.join("unborn"), &["init", "-q"]).expect("a repository with no commit");
        let unborn = Config { repo: r.host(&["unborn"]), ..cfg };
        held(foreign_run(&unborn, &r.args("ro", false)), "an unborn HEAD");
        held(foreign_run(&unborn, &r.at_commit("ro", "prompt", "HEAD")), "an unborn HEAD by name");
    }

    // spec: delegation-kit/SPEC.md §Testing — a run paused or failed after the commit resolved names
    // it, and a resumed turn names its session's, whatever `HEAD` has moved to
    #[test]
    fn a_line_names_its_commit_whatever_the_verdict() {
        let r = Repo::new("named");
        let seed = r.head();
        r.committed("tracked.cfg", "[a]\n\tb = 2\n");
        let v = foreign_run(&r.budgeted(r.cfg(RO, 60), "ro", "90", 0), &r.at_commit("ro", "paused", &seed));
        assert!(v.code == 2 && v.line.contains(" budget=PAUSE exit=- ") && v.line.contains(&format!(" commit={} -> FAILED (budget: ", seed)), "{}", v.line);
        let v = foreign_run(&r.cfg(&["x=bash", "x=-c", "x=exit 3"], 60), &r.at_commit("x", "failed", &seed));
        assert!(v.code == 2 && v.line.ends_with(&format!(" commit={} -> FAILED (the adapter exited 3)", seed)), "{}", v.line);
        let cfg = r.session_cfg(OPEN_STDOUT, &["s=bash", "s=-c", "s=cat tracked.cfg"], MARKER, 60);
        assert_eq!(foreign_run(&cfg, &r.at_commit("s", "prompt", &seed)).code, 0);
        assert!(r.read("session.txt").contains(&format!(" base={} chosen=yes turn=1 ", seed)), "{}", r.read("session.txt"));
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 0 && v.line.contains(&format!(" patch=none commit={} -> OK", seed)), "{}", v.line);
        assert!(r.read("report.txt").contains("b = 1"), "{}", r.read("report.txt"));
    }

    // spec: delegation-kit/SPEC.md §Testing — the shape refusals of `--commit`
    #[test]
    fn a_named_commit_is_an_audits_in_a_clone() {
        let parsed = parse(&strings(&["ad", "p.md", "--commit", "HEAD~1"]));
        assert!(matches!(&parsed, Ok(Form::Run(a)) if a.commit.as_deref() == Some("HEAD~1")), "{:?}", parsed);
        for (argv, why) in [
            (&["ad", "p.md", "--commit"][..], "--commit needs a revision"),
            (&["ad", "p.md", "--commit", ""], "--commit needs a revision"),
            (&["ad", "p.md", "--commit", "HEAD", "--mode", "sweep"], "takes no --mode sweep"),
            (&["ad", "p.md", "--commit", "HEAD", "--workspace", "ws"], "takes no --workspace"),
            (&["ad", "--budget", "--commit", "HEAD"], "--budget takes none of"),
            (&["--preflight", "--commit", "HEAD"], "--preflight takes no operand"),
        ] {
            let e = parse(&strings(argv)).expect_err("a shape refusal");
            assert!(e.contains(why), "{:?}: {}", argv, e);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — a named commit supplies no program: a relative word in
    // either form fails before the commit resolves, with no producer called and nothing written
    #[test]
    fn a_named_commit_supplies_no_program() {
        let r = Repo::new("program");
        r.committed("tools/a.sh", "#!/bin/sh\necho reviewed\n");
        let absolute = r.cfg(RO, 60);
        for (open, resume, knob) in [
            (&["ro=tools/a.sh"][..], &[][..], "DELEGATION_KIT_FOREIGN_ADAPTERS"),
            (&["ro=./tools/a.sh"], &[], "DELEGATION_KIT_FOREIGN_ADAPTERS"),
            (RO, &["ro=tools/a.sh"], "DELEGATION_KIT_FOREIGN_RESUME"),
        ] {
            let cfg = walled(&r, r.session_cfg(open, resume, &[], 60), "ro", "exit 0");
            for rev in ["HEAD", "nosuch"] {
                let v = foreign_run(&cfg, &r.at_commit("ro", "prompt", rev));
                assert!(v.code == 2 && v.line.contains(" budget=- exit=- ") && v.line.contains(&format!(" commit=- -> FAILED (program: {} names '", knob)), "{}", v.line);
                assert!(v.line.contains("tools/a.sh', which is not an absolute path") && v.line.contains("; name an absolute path, or a name an absolute PATH entry supplies first)"), "{}", v.line);
                assert!(calls(&r).is_empty() && !r.root.join("tmp").exists(), "{} was reached by the budget read", knob);
            }
        }
        let git_at = proc::resolve_as_spawned("git", &std::env::var_os("PATH").expect("a PATH")).expect("git on PATH");
        let v = foreign_run(&r.cfg(&[&format!("ro={}", git_at), "ro=hash-object", "ro=--stdin"], 60), &r.at_commit("ro", "prompt", "HEAD"));
        assert!(v.code == 0 && v.line.ends_with("-> OK"), "an absolute path runs: {}", v.line);
        let under = r.echoed("prompt", &["tree", "tools", "a.sh"]);
        let v = foreign_run(&r.cfg(&[&format!("ro={}", under)], 60), &r.at_commit("ro", "prompt", "HEAD"));
        assert!(v.code == 2 && v.line.contains("', which lies under the run's directory "), "{}", v.line);
        assert!(program_from_the_commit(&absolute, &r.run_dir(), "KNOB", &r.echoed("other", &["tools", "a.sh"])).is_ok(), "another run's directory is none of this one's");
    }

    // spec: delegation-kit/SPEC.md §Testing — an interpreter's script operand in either form is held
    // as the program word is, before the budget read and with nothing written
    #[test]
    fn a_named_commit_supplies_no_script_to_an_interpreter() {
        let r = Repo::new("operand");
        r.committed("tools/a.sh", "echo reviewed\n");
        r.committed("a.sh", "echo reviewed\n");
        let under = format!("s={}", r.echoed("prompt", &["tree", "tools", "a.sh"]));
        let relative = "which is not an absolute path";
        for (open, resume, knob, operand, why) in [
            (&["s=bash", "s=tools/a.sh"][..], &[][..], "ADAPTERS", "tools/a.sh", relative),
            (&["s=bash", "s=a.sh"], &[], "ADAPTERS", "a.sh", relative),
            (&["s=bash", "s=-e", "s=tools/a.sh", "s=-c"], &[], "ADAPTERS", "tools/a.sh", relative),
            (&["s=bash", "s=-o", "s=pipefail", "s=tools/a.sh"], &[], "ADAPTERS", "tools/a.sh", relative),
            (&["s=bash", "s=--rcfile", "s=a.sh", "s=/bin/true"], &[], "ADAPTERS", "a.sh", relative),
            (&["s=bash", &under], &[], "ADAPTERS", "", "which lies under the run's directory "),
            (OPEN_STDOUT, &["s=bash", "s=-eo", "s=pipefail", "s=tools/a.sh", "s=@SESSION_ID@"], "RESUME", "tools/a.sh", relative),
        ] {
            let cfg = walled(&r, r.session_cfg(open, resume, MARKER, 60), "s", "exit 0");
            let v = foreign_run(&cfg, &r.at_commit("s", "prompt", "HEAD"));
            let head = format!(" commit=- -> FAILED (program: DELEGATION_KIT_FOREIGN_{} names 'bash' with the operand '{}", knob, operand);
            assert!(v.code == 2 && v.line.contains(" budget=- exit=- ") && v.line.contains(&head), "{:?}: {}", open, v.line);
            assert!(v.line.contains(why) && v.line.ends_with("; name it by an absolute path)"), "{:?}: {}", open, v.line);
            assert!(calls(&r).is_empty() && !r.root.join("tmp").exists(), "{:?} was reached by the budget read", open);
            assert!(!foreign_run(&cfg, &Args { key: "plain".to_string(), ..r.args("s", false) }).line.contains("(program: "), "{:?} without the option", open);
            std::fs::remove_dir_all(r.root.join("tmp")).ok();
            std::fs::remove_file(r.root.join("producer.log")).ok();
        }
        std::fs::write(r.root.join("ours.sh"), "echo ours\n").expect("the caller's script");
        let script = format!("ro={}", r.host(&["ours.sh"]));
        for (key, argv, said) in [
            ("absolute", &["ro=bash", &script, "ro=tools/a.sh"][..], "ours"),
            ("inline", &["ro=bash", "ro=-c", "ro=echo \"$0\"", "ro=tools/a.sh"], "tools/a.sh"),
            ("plain", &["ro=echo", "ro=tools/a.sh"], "tools/a.sh"),
        ] {
            let v = foreign_run(&r.cfg(argv, 60), &r.at_commit("ro", key, "HEAD"));
            assert!(v.code == 0 && v.line.ends_with("-> OK"), "{}: {}", key, v.line);
            let report = std::fs::read_to_string(r.echoed(key, &["report.txt"])).expect("a report");
            assert_eq!(report.trim(), said, "{}", key);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — each interpreter family's option words, over the files the
    // check reads; an empty list is a form it lets go
    #[test]
    fn an_interpreter_reads_its_options_files_and_then_its_script() {
        for (form, reads) in [
            ("bash a.sh", "a.sh"),
            ("/bin/bash a.sh", "a.sh"),
            ("BASH.EXE a.sh", "a.sh"),
            ("python3.11 a.py", "a.py"),
            ("ruby-3.2 a.rb", "a.rb"),
            ("notbash a.sh", ""),
            ("claude tools/a.sh", ""),
            ("env bash tools/a.sh", ""),
            ("bash", ""),
            ("bash -e -u tools/a.sh x/y", "tools/a.sh"),
            ("bash +x tools/a.sh", "tools/a.sh"),
            ("bash + tools/a.sh", "tools/a.sh"),
            ("bash -e a.sh", "a.sh"),
            ("bash -o pipefail tools/a.sh", "tools/a.sh"),
            ("bash -euo pipefail /a.sh x/y", "/a.sh"),
            ("bash -oe pipefail tools/a.sh", "tools/a.sh"),
            ("bash -oO pipefail extglob a.sh", "a.sh"),
            ("bash +O extglob tools/a.sh", "tools/a.sh"),
            ("bash -o", ""),
            ("bash -eo pipefail -c tools/a.sh", ""),
            ("sh -oerrexit tools/a.sh", "tools/a.sh"),
            ("bash -lc tools/a.sh", ""),
            ("bash -s tools/a", ""),
            ("bash -- -t/a.sh", "-t/a.sh"),
            ("bash - tools/a.sh", "tools/a.sh"),
            ("bash --norc a.sh", "a.sh"),
            ("bash -norc a.sh", "a.sh"),
            ("bash --rcfile /rc a.sh", "/rc a.sh"),
            ("bash -rcfile rc /a.sh", "rc /a.sh"),
            ("bash -Z /a.sh tools/b.sh c/d", "/a.sh tools/b.sh"),
            ("bash --new on /a.sh", "on /a.sh"),
            ("bash --new -- /a.sh x/y", "/a.sh"),
            ("bash --new=on /a.sh x/y", "/a.sh"),
            ("zsh -oerrexit tools/a.sh", "tools/a.sh"),
            ("zsh -eo pipefail a.sh", "a.sh"),
            ("zsh --emulate sh a.sh", "a.sh"),
            ("zsh --sh-word-split /a.sh x/y", "/a.sh"),
            ("ksh -xo pipefail a.sh", "a.sh"),
            ("ksh -opipefail /a.sh x/y", "/a.sh"),
            ("mksh -T tty a.sh", "a.sh"),
            ("python -u tools/a.py", "tools/a.py"),
            ("python -W ignore a.py", "a.py"),
            ("python -W error::a/b /a.py", "/a.py"),
            ("python -X dev -uW ignore tools/a.py", "tools/a.py"),
            ("python --check-hash-based-pycs never a.py", "a.py"),
            ("python -Wmodule::a /a.py x/y", "/a.py"),
            ("python -m tools/a", ""),
            ("python -Ic x/y", ""),
            ("python - tools/a", ""),
            ("python +x tools/a", "+x"),
            ("pypy --jit off a.py", "a.py"),
            ("py -3.12 -W ignore /a.py x/y", "/a.py"),
            ("py -V:3.12 a.py", "a.py"),
            ("perl -w tools/a.pl", "tools/a.pl"),
            ("perl -I lib /a.pl", "lib /a.pl"),
            ("perl -I/lib -M strict a.pl", "/lib a.pl"),
            ("perl -Ilib /a.pl", "lib /a.pl"),
            ("perl -lne s/a/b/", ""),
            ("perl -E s/a/b/", ""),
            ("perl -i.bake /a.pl x/y", "/a.pl"),
            ("perl -MFile::Temp a.pl", "a.pl"),
            ("perl -d:Trace a.pl", "a.pl"),
            ("perl -Ze a.pl", "a.pl"),
            ("node --experimental-specifier-resolution node a.js", "a.js"),
            ("perl -0777 a.pl", "a.pl"),
            ("ruby -e x/y", ""),
            ("ruby -r set -C sub a.rb", "a.rb"),
            ("ruby -r ./hook /a.rb", "./hook /a.rb"),
            ("ruby -rset a.rb", "a.rb"),
            ("ruby -Ke a.rb", "a.rb"),
            ("ruby --parser prism --disable-gems /a.rb x/y", "/a.rb"),
            ("node --eval x/y", ""),
            ("node --print=x/y tools/a", ""),
            ("node -pe x/y", ""),
            ("node --enable-source-maps /a.js x/y", "/a.js"),
            ("node --max-old-space-size=4096 a.js", "a.js"),
            ("node -r fs a.js", "a.js"),
            ("node -r ./hook.js /a.js", "./hook.js /a.js"),
            ("node --require=./hook.js /a.js", "./hook.js /a.js"),
            ("node --title x --max_http_header_size 9 a.js", "a.js"),
            ("node --env-file .env /a.js", ".env /a.js"),
            ("node --run audit", "audit"),
            ("php -r x/y", ""),
            ("php --run x/y", ""),
            ("php -f a.php", "a.php"),
            ("php -ftools/a.php", "tools/a.php"),
            ("php --file=a.php", "a.php"),
            ("php -f=a.php", "a.php"),
            ("php -f -", ""),
            ("php -B x/y -F a.php", "a.php"),
            ("php -d x=y/z -nq a.php", "a.php"),
            ("php -c conf /a.php", "conf /a.php"),
            ("php -S localhost:80 -t /www a.php", "/www a.php"),
            ("pwsh -NoProfile -File a.ps1", "a.ps1"),
            ("pwsh -nop a.ps1", "a.ps1"),
            ("pwsh -Command tools/a.ps1", ""),
            ("pwsh - tools/a", ""),
            ("pwsh -File -", ""),
            ("pwsh -SettingsFile conf /a.ps1", "conf /a.ps1"),
            ("pwsh -wd sub -config x a.ps1", "a.ps1"),
            ("pwsh -Bogus on /a.ps1", "on /a.ps1"),
            ("powershell -ExecutionPolicy Bypass -File tools\\a.ps1", "tools\\a.ps1"),
            ("powershell -ep Bypass -f a.ps1", "a.ps1"),
            ("powershell -EX bypass -NOL -Fi a.ps1", "a.ps1"),
            ("powershell /ex Bypass --file a.ps1", "a.ps1"),
            ("powershell \u{2013}w hidden \u{2013}File a.ps1", "a.ps1"),
            ("powershell -Version 5.1 -of Text -if Text -File a.ps1", "a.ps1"),
            ("powershell -NoProfile Invoke-Audit x/y", ""),
            ("powershell -NoProfile tools/a.ps1", "tools/a.ps1"),
            ("powershell -c tools/a.ps1", ""),
            ("powershell -enc x/y", ""),
        ] {
            let words: Vec<String> = form.split(' ').map(String::from).collect();
            assert_eq!(Interpreter::of(&words[0]).map_or_else(Vec::new, |i| i.reads(&words[1..])).join(" "), reads, "{}", form);
        }
    }

    // spec: delegation-kit/SPEC.md §Testing — a link the clone holds is the reviewed commit's answer,
    // so a path through it is under the run's directory wherever the link leads
    #[cfg(unix)]
    #[test]
    fn a_path_through_the_clone_is_the_commits_wherever_it_leads() {
        let r = Repo::new("through");
        let cfg = r.cfg(RO, 60);
        std::fs::create_dir_all(r.run_dir().join("tree")).expect("a clone");
        std::os::unix::fs::symlink("/bin", r.run_dir().join("tree/bin")).expect("a link the clone holds");
        std::os::unix::fs::symlink(r.run_dir(), r.root.join("into")).expect("a link into the run");
        for word in [r.echoed("prompt", &["tree", "bin", "sh"]), r.host(&["into", "tree", "bin", "sh"])] {
            let why = program_from_the_commit(&cfg, &r.run_dir(), "KNOB", &word).expect_err("a path through the clone");
            assert!(why.contains("lies under the run's directory"), "{}", why);
        }
        assert_eq!(program_from_the_commit(&cfg, &r.run_dir(), "KNOB", "/bin/sh"), Ok(()));
    }

    // spec: delegation-kit/SPEC.md §Testing — the resume holds the session's rule on the form as it
    // then reads: an edited relative word fails with the session as it stood, and the form put back
    // resumes it; a session whose open named no commit is not checked
    #[test]
    fn a_resume_holds_a_named_commits_session_to_the_same_rule() {
        let r = Repo::new("program-resume");
        let cfg = r.session_cfg(OPEN_STDOUT, RESUME_ECHO, MARKER, 60);
        assert_eq!(foreign_run(&cfg, &r.at_commit("s", "prompt", "HEAD")).code, 0);
        let names = ["session.txt", "report.txt", "verdict.txt", "stderr.txt"];
        let before: Vec<String> = names.iter().map(|n| r.read(n)).collect();
        let edited = walled(&r, r.session_cfg(OPEN_STDOUT, &["s=tools/a.sh"], MARKER, 60), "s", "exit 0");
        let v = foreign_resume(&edited, "prompt", "answer.md");
        assert!(
            v.code == 2 && v.line.contains(" turn=1 budget=- exit=- ") && v.line.contains(&format!(" commit={} -> FAILED (program: DELEGATION_KIT_FOREIGN_RESUME names 'tools/a.sh'", r.head())),
            "{}",
            v.line
        );
        let script = walled(&r, r.session_cfg(OPEN_STDOUT, &["s=bash", "s=tools/a.sh", "s=@SESSION_ID@"], MARKER, 60), "s", "exit 0");
        let v = foreign_resume(&script, "prompt", "answer.md");
        assert!(v.code == 2 && v.line.contains(" budget=- ") && v.line.contains("names 'bash' with the operand 'tools/a.sh'"), "{}", v.line);
        assert_eq!(names.iter().map(|n| r.read(n)).collect::<Vec<_>>(), before, "the session stands as it stood");
        assert!(calls(&r).is_empty() && !r.run_dir().join("report.1.txt").exists());
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 0 && v.line.contains(" turn=2 "), "{}", v.line);
        let open = Args { key: "plain".to_string(), ..r.args("s", false) };
        assert_eq!(foreign_run(&cfg, &open).code, 0);
        let v = foreign_resume(&edited, "plain", "answer.md");
        assert!(v.code == 2 && v.line.contains("-> FAILED (spawn: "), "no check without the option: {}", v.line);
    }

    // spec: delegation-kit/SPEC.md §Testing — without `--commit` a relative program word runs the
    // clone's committed copy on an open and a resume, and the workspace's own in a workspace run
    #[cfg(unix)]
    #[test]
    fn a_relative_program_is_the_working_directorys_copy_without_the_option() {
        let r = Repo::new("relative");
        let script = |body: &str| format!("#!/bin/sh\necho 'session id: {}'\n", body);
        r.committed("tools/a.sh", &script("workspace"));
        std::fs::create_dir_all(r.root.join("ws")).expect("the workspace");
        r.src(&["checkout-index", "-a", &format!("--prefix={}/", r.host(&["ws"]))]);
        r.committed("tools/a.sh", &script("committed"));
        std::fs::write(r.root.join("src/tools/a.sh"), script("edited")).expect("the checkout's edit");
        let cfg = r.session_cfg(&["s=tools/a.sh"], &["s=tools/a.sh"], MARKER, 60);
        let v = foreign_run(&cfg, &r.args("s", false));
        assert!(v.code == 0 && r.read("report.txt") == "session id: committed\n", "{}: {}", v.line, r.read("report.txt"));
        let v = foreign_resume(&cfg, "prompt", "answer.md");
        assert!(v.code == 0 && r.read("report.txt") == "session id: committed\n", "{}: {}", v.line, r.read("report.txt"));
        let v = foreign_run(&cfg, &Args { key: "ws".to_string(), workspace: Some(r.host(&["ws"])), ..r.args("s", false) });
        let report = std::fs::read_to_string(run_dir(&cfg, "ws").join("report.txt")).expect("the report");
        assert!(v.code == 0 && report == "session id: workspace\n", "{}: {}", v.line, report);
    }

    // spec: delegation-kit/SPEC.md §Testing — a shallow run repo: a commit a remote-tracking ref alone
    // holds resolves and is missing from the clone, and one a local branch holds arrives
    #[test]
    fn a_shallow_repo_carries_a_branchs_commit_alone() {
        let r = Repo::new("shallow");
        r.src(&["checkout", "-q", "-b", "side"]);
        let side = r.committed("tracked.cfg", "[a]\n\tb = 9\n");
        r.src(&["checkout", "-q", "-"]);
        let (src, shallow) = (r.host(&["src"]), r.root.join("shallow"));
        git(&r.root, &["clone", "-q", "--no-local", "--depth", "1", "--single-branch", &src, &shallow.display().to_string()]).expect("a shallow clone");
        git(&shallow, &["fetch", "-q", "--depth", "1", "origin", "side:refs/remotes/origin/side"]).expect("the side commit");
        let cfg = Config { repo: r.host(&["shallow"]), ..r.cfg(TRACKED, 60) };
        let v = foreign_run(&cfg, &r.at_commit("t", "remote", "origin/side"));
        assert!(v.code == 2 && v.line.contains(&format!(" commit={} -> FAILED (clone: ", side)), "{}", v.line);
        git(&shallow, &["branch", "-q", "--no-track", "held", "origin/side"]).expect("a local branch");
        let v = foreign_run(&cfg, &r.at_commit("t", "local", "origin/side"));
        assert!(v.code == 0 && v.line.ends_with(&format!(" commit={} -> OK", side)), "{}", v.line);
    }

    fn contract_file(name: &str) -> String {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/contracts/foreign-run/v1").join(name);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {}: {}", p.display(), e))
    }

    fn fixed_run<'a>(args: &'a Args, budget: &'static str, exit: &str) -> Run<'a> {
        Run {
            args,
            class: Some("judgment".to_string()),
            sandbox: Some("audit".to_string()),
            dir: PathBuf::new(),
            budget,
            exit: exit.to_string(),
            wall: if exit == "-" { "-" } else { "48210" }.to_string(),
            spend: if exit == "-" { unspent() } else { render_spend(&["1200", "340", "800", "64", "0.0125"]) },
            report: (exit != "-").then(|| PathBuf::from(format!("/work/.tmp/foreign/{}/report.txt", args.key))),
            patch: None,
            sent: None,
            commit: Some(COMMIT.to_string()),
            verdict: None,
        }
    }

    const COMMIT: &str = "3f2a9c41d07be85b6e1c4a90f7d2538eb1649ca0";

    fn fixed_args(key: &str, workspace: bool) -> Args {
        Args {
            adapter: "c".to_string(),
            prompt: "prompt.md".to_string(),
            sweep: false,
            class: Some("judgment".to_string()),
            sandbox: Some("audit".to_string()),
            key: key.to_string(),
            workspace: workspace.then(|| "src".to_string()),
            commit: None,
        }
    }

    // spec: delegation-kit/SPEC.md §The line contract — each golden is one line and its newline,
    // rendered from fixed values by the arm's own renderer
    #[test]
    fn the_line_contract_goldens_match_the_renderer() {
        let ok = fixed_args("k1", false);
        let ws = fixed_args("k2", true);
        let refused = fixed_args("k3", false);
        let timed = fixed_args("k4", false);
        let paused = fixed_args("k5", false);
        let config = fixed_args("k6", false);
        let odd = fixed_args("odd key", false);
        let arrow = fixed_args("a->b", false);
        let mut workspace = fixed_run(&ws, "OK", "0");
        (workspace.sent, workspace.commit) = (Some(PathBuf::from("/work/.tmp/foreign/k2/sent.txt")), None);
        let mut timeout = fixed_run(&timed, "OK", "timeout");
        timeout.spend = unspent();
        let mut unconfigured = fixed_run(&config, "-", "-");
        (unconfigured.class, unconfigured.sandbox, unconfigured.commit) = (None, None, None);
        let mut encoded_run = fixed_run(&odd, "RESET-OK", "0");
        encoded_run.report = Some(PathBuf::from("/work/a\u{7}b/.tmp/foreign/odd key/report.txt"));
        let mut turn = Turn::unread("k1");
        (turn.adapter, turn.mode, turn.class, turn.sandbox, turn.turn) =
            ("c".to_string(), "audit", "judgment".to_string(), "audit".to_string(), "2".to_string());
        (turn.budget, turn.exit, turn.wall) = ("OK", "0".to_string(), "30500".to_string());
        turn.spend = render_spend(&["900", "210", "640", "-", "0.0081"]);
        turn.report = Some(PathBuf::from("/work/.tmp/foreign/k1/report.txt"));
        turn.commit = COMMIT.to_string();
        let cases = [
            ("run-ok.txt", fixed_run(&ok, "OK", "0").line(&resume_clause("k1"), 0).line),
            ("run-workspace.txt", workspace.line("OK", 0).line),
            ("run-refused.txt", fixed_run(&refused, "OK", "0").line("REFUSED (audit wrote) — clone kept at /work/.tmp/foreign/k3/tree", 1).line),
            ("run-timeout.txt", timeout.failed("timeout after 600s").line),
            ("run-paused.txt", fixed_run(&paused, "PAUSE", "-").failed("budget: used=92% age=40s resets_in=3600s").line),
            ("run-config.txt", unconfigured.failed("config: DELEGATION_KIT_FOREIGN_TIMEOUT is not a positive integer: soon").line),
            ("run-encoded.txt", encoded_run.failed("git diff failed: fatal: bad object HEAD\nerror: invalid object").line),
            ("run-arrow.txt", fixed_run(&arrow, "OK", "0").line("OK", 0).line),
            ("resume-ok.txt", turn.line(&resume_clause("k1"), 0).line),
            ("resume-config.txt", Turn::unread("k1").failed("config: DELEGATION_KIT_FOREIGN_TIMEOUT is not a positive integer: soon").line),
            ("close.txt", closed("k1", "CLOSED", 0).line),
            ("close-failed.txt", closed("k9", "FAILED (no open session under /work/.tmp/foreign/k9)", exit::FAILED).line),
        ];
        for (name, line) in cases {
            let got = format!("{}\n", line);
            assert_eq!(got, contract_file(name), "docs/contracts/foreign-run/v1/{} is stale; the renderer now writes:\n{}", name, got);
        }
    }

    // spec: delegation-kit/SPEC.md §The line contract — the encoding leaves an ordinary value as it
    // is and round-trips every byte it encodes
    #[test]
    fn a_value_is_percent_encoded_so_the_line_splits_by_key() {
        assert_eq!(encoded(br"C:\work\.tmp/foreign/k1"), r"C:\work\.tmp/foreign/k1");
        assert_eq!(encoded("a b\tc%d\u{7f}e\u{85}f\u{e9}".as_bytes()), "a%20b%09c%25d%7Fe%C2%85f\u{e9}");
        assert_eq!(encoded(b"x\xffy\xed\xa0\x80z"), "x%FFy%ED%A0%80z");
        assert_eq!(encoded(b"\xe2\x82"), "%E2%82");
        assert_eq!(encoded(b"a->b"), "a->b");
        assert_eq!(one_line(&one_line("a\nb")), one_line("a\nb"), "the tail pass is idempotent");
    }

    // spec: delegation-kit/SPEC.md §The line contract — the first spaced arrow is the one before the
    // tail, a value holding a bare arrow included
    #[test]
    fn the_line_splits_at_its_first_spaced_arrow() {
        let args = fixed_args("a->b", false);
        let line = fixed_run(&args, "OK", "0").line("OK (a -> b)", 0).line;
        let (fields, tail) = line.split_once(" -> ").expect("the line has its separator");
        assert_eq!(tail, "OK (a -> b)");
        assert!(fields.split(' ').any(|f| f == "key=a->b"), "{}", fields);
        assert!(fields.split(' ').any(|f| f == "report=/work/.tmp/foreign/a->b/report.txt"), "{}", fields);
    }

    // spec: delegation-kit/SPEC.md §The line contract — on Windows, an unpaired surrogate prints as
    // its three-byte generalized UTF-8 form, percent-encoded
    #[cfg(windows)]
    #[test]
    fn an_unpaired_surrogate_prints_as_its_generalized_utf8_bytes() {
        use std::os::windows::ffi::OsStringExt;
        let args = fixed_args("k1", false);
        let mut run = fixed_run(&args, "OK", "0");
        run.report = Some(PathBuf::from(std::ffi::OsString::from_wide(&[0x61, 0xD800, 0x62])));
        let line = run.line("OK", 0).line;
        assert!(line.contains(" report=a%ED%A0%80b "), "{}", line);
        assert_eq!(encoded(&os_bytes(std::ffi::OsStr::new("C:\\w\\k"))), "C:\\w\\k");
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — one pass: a value holding a token's
    // text stays as given, and a token with no value is left as written
    #[test]
    fn a_token_substitutes_in_one_pass() {
        let words = strings(&["--p=@PROMPT_FILE@:@SESSION_ID@", "@KEY@", "@MODEL@"]);
        let table = [(PROMPT_TOKEN, OsStr::new("/w/@SESSION_ID@")), (SESSION_TOKEN, OsStr::new("@PROMPT_FILE@")), (KEY_TOKEN, OsStr::new("@KEY@"))];
        assert_eq!(substituted(&words, &table), ["--p=/w/@SESSION_ID@:@PROMPT_FILE@", "@KEY@", "@MODEL@"]);
        assert_eq!(substituted(&strings(&["@RUN_DIR@/@KEY@"]), &[(RUN_DIR_TOKEN, OsStr::new("/r/@KEY@")), (KEY_TOKEN, OsStr::new("k"))]), ["/r/@KEY@/k"]);
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — a value passes as its bytes, so a run
    // directory that is not UTF-8 reaches the post-turn command as it is
    #[cfg(unix)]
    #[test]
    fn a_value_that_is_not_utf8_passes_as_its_bytes() {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let dir = OsStr::from_bytes(b"/r/\xff/k");
        let got = substituted(&strings(&["--run=@RUN_DIR@", "@KEY@"]), &[(RUN_DIR_TOKEN, dir), (KEY_TOKEN, OsStr::new("k"))]);
        assert_eq!(got.into_iter().map(OsString::into_vec).collect::<Vec<_>>(), [b"--run=/r/\xff/k".to_vec(), b"k".to_vec()]);
        assert_eq!(program_word(OsString::from_vec(b"a\xffb".to_vec())), "a\u{fffd}b");
    }
}
