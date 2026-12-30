// spec: guard-kit/SPEC.md §Layout and configuration — what the rules read beside the command: the
// guard's knobs, resolved in process, and the working tree they are asked about.
use super::confinement::Declaration;
use super::engine::{Selector, Shell};
use crate::evidence::{lock_read, LockRead, RecordTree};
use crate::knobs::{self, Value};
use crate::{proc, programs, walk};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

// spec: guard-kit/SPEC.md §Layout and configuration — every knob a rule or the log reads; a refusal
// on any of them is the one answer the member gives to a broken config.
pub const KNOBS: &[&str] = &[
    "GUARD_KIT_LOG",
    "GUARD_KIT_SETTINGS",
    "GUARD_KIT_RO_SCRIPTS",
    "GUARD_KIT_SCRATCH_DIRS",
    "GUARD_KIT_RO_BINS",
    "GUARD_KIT_RO_FORMS",
    "GUARD_KIT_NONPATH_ARGS",
    "GUARD_KIT_APPEND_BINS",
    "GUARD_KIT_WRITE_BINS",
    "GUARD_KIT_SEARCH_TOOLS",
    "GUARD_KIT_SCRIPT_INTERPRETERS",
    "GUARD_KIT_WORKTREE_READS",
    "GUARD_KIT_SCRATCH_POWERSHELL",
    "GUARD_KIT_CONSUMER_RULES_CMD",
    "GUARD_KIT_PRIOR_ART_ROOTS",
    "GUARD_KIT_PRIOR_ART_MAP",
    "GUARD_KIT_PRIOR_ART_LOG",
    "GUARD_KIT_GREP_BINARY_NOTE",
    "GUARD_KIT_EXEC_OVERWRITE",
    "GUARD_KIT_INLINE_EVAL",
    "GUARD_KIT_UNREAD_POSTURE",
    "GUARD_KIT_UNREAD_LOG",
    "GUARD_KIT_UNREAD_ROOT",
    "GUARD_KIT_CHILD_ONLY_RULES",
    "GUARD_KIT_OFF_RULES",
    "GUARD_KIT_MONITOR",
    "GUARD_KIT_RECORD_TREE",
    "GUARD_KIT_UNTRUSTED_ROOTS",
    "GUARD_KIT_UNTRUSTED_PREFIXES",
    "GUARD_KIT_UNTRUSTED_HANDLERS",
    "GATE_SDK_NATIVE_BIN",
    "GATE_SDK_WORKFLOW_DIR",
];

// spec: guard-kit/SPEC.md §The generic ruleset — the working directory, the session's own worktree
// root and the main checkout's root, the last two empty outside a linked worktree.
pub struct Roots {
    pub cwd: String,
    pub own: String,
    pub main: String,
}

// spec: guard-kit/SPEC.md §The declared confinement root — where a confinement's own root came from
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    None,
    Worktree,
    Declared,
    Malformed(String),
    Unread(String),
}

// spec: guard-kit/SPEC.md §The declared confinement root — the roots rule `worktree_confinement` and
// write-confinement-guard take, `main` empty where neither source applies; `home` the working
// directory's main checkout, keying the scratch homes and held too
#[derive(Debug, Clone)]
pub struct Confinement {
    pub own: String,
    pub main: String,
    pub home: String,
    pub source: Source,
}

impl Confinement {
    pub fn new(own: String, main: String, source: Source) -> Confinement {
        Confinement { own, home: main.clone(), main, source }
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the main checkout holding a target
    // outside the own root, the root's first, then the working directory's where it differs
    pub fn holder(&self, t: &str) -> Option<&str> {
        [&self.main, &self.home].into_iter().find(|m| in_main_of(m, &self.own, t)).map(String::as_str)
    }

    pub fn reaches(&self, t: &str) -> bool {
        self.holder(t).is_some()
    }
}

// spec: guard-kit/SPEC.md §Layout and configuration — each scratch member's home: a relative member
// under the main root where there is one, else read as written
pub fn homes_under(main: &str, dirs: &[String]) -> Vec<String> {
    dirs.iter().map(|d| if main.is_empty() { d.clone() } else { lexical_against(main, d) }).collect()
}

// spec: guard-kit/SPEC.md §Layout and configuration — the scratch homes rule `worktree_confinement` and
// write-confinement-guard share: the configuration root's under a designation, else those under the
// key, which is read only where no designation answers
pub fn scratch_homes_keyed(key: impl FnOnce() -> String, dirs: &[String]) -> Vec<String> {
    match walk::config_root() {
        Ok(Some(root)) => homes_under(&root, dirs),
        _ => homes_under(&key(), dirs),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — under the main root and outside the own one, so a
// sibling worktree nested in the main checkout counts as the main checkout's
fn in_main_of(main: &str, own: &str, t: &str) -> bool {
    !main.is_empty() && under(t, main) && !under(t, own)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the working tree's roots; the walk up to the nearest
// `.git` keeps git unspawned wherever that `.git` is a directory.
pub fn tree_roots() -> Roots {
    let cwd = walk::cwd().unwrap_or_default();
    let mut r = Roots { cwd: cwd.clone(), own: String::new(), main: String::new() };
    let mut d = cwd.trim_end_matches('/').to_string();
    while !d.is_empty() && !std::path::Path::new(&format!("{}/.git", d)).exists() {
        d = match d.rfind('/') {
            Some(i) => d[..i].to_string(),
            None => String::new(),
        };
    }
    if d.is_empty() || !std::path::Path::new(&format!("{}/.git", d)).is_file() {
        return r;
    }
    let Some(main) = walk::main_checkout_root() else { return r };
    r.main = main;
    r.own = d;
    r
}

// spec: guard-kit/SPEC.md §The declared confinement root — a declared root against the main working
// tree holding it, else `here`'s, else the hook's, `here`'s held as `home`; a malformed one leaves
// no own root; else a linked worktree's roots, outside one an unread declaration's selector
pub fn confinement_for<E>(
    decl: &Declaration,
    here: &str,
    tree: impl FnOnce() -> (String, String),
    unread_root: impl FnOnce() -> Result<String, E>,
) -> Result<Confinement, E> {
    let none = || Confinement::new(String::new(), String::new(), Source::None);
    let main_tree = || walk::main_working_tree_in(here).or_else(walk::main_working_tree);
    let rootless = |source: Source| main_tree().map_or_else(none, |main| Confinement::new(String::new(), main, source));
    Ok(match decl {
        Declaration::Declared(root) => {
            let home = main_tree();
            match walk::main_working_tree_in(root).or_else(|| home.clone()) {
                Some(main) => Confinement {
                    own: root.clone(),
                    home: home.unwrap_or_else(|| main.clone()),
                    main,
                    source: Source::Declared,
                },
                None => none(),
            }
        }
        Declaration::Malformed(m) => rootless(Source::Malformed(m.clone())),
        Declaration::Absent | Declaration::Unread(_) => match (tree(), decl) {
            ((own, main), _) if !main.is_empty() => Confinement::new(own, main, Source::Worktree),
            (_, Declaration::Unread(at)) if unread_root()? == "refuse" => rootless(Source::Unread(at.clone())),
            _ => none(),
        },
    })
}

// spec: guard-kit/SPEC.md §The declared confinement root — the unread-declaration selector,
// read alone so write-confinement-guard reads it only where it decides
pub fn unread_root() -> Result<String, String> {
    scalar("GUARD_KIT_UNREAD_ROOT")
}

// spec: guard-kit/SPEC.md §The declared confinement root — how far write-confinement-guard holds a
// declared child, kept out of `KNOBS`, the shell guard's own slice, since it rules the file tools alone
pub fn confinement_reach() -> Result<String, String> {
    scalar("GUARD_KIT_CONFINEMENT_REACH")
}

// spec: guard-kit/SPEC.md §The session scope — the session class a payload's child id names; a key
// present with no non-empty string is unreadable, which every rule judges
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Session {
    Child,
    Main,
    Unreadable,
}

impl Session {
    pub fn read(payload: &serde_json::Value) -> Session {
        match (payload.get(crate::hook::binding::CHILD_ID), crate::hook::binding::child_id(payload)) {
            (None, _) => Session::Main,
            (Some(_), Some(_)) => Session::Child,
            (Some(_), None) => Session::Unreadable,
        }
    }
}

pub struct Host {
    pub pwd: String,
    pub log: String,
    pub settings: String,
    pub ro_scripts: Vec<String>,
    pub scratch_dirs: Vec<String>,
    pub ro_bins: Vec<String>,
    pub ro_forms: Vec<(String, String)>,
    pub nonpath_args: Vec<(String, String)>,
    pub append_bins: Vec<String>,
    pub write_bins: Vec<String>,
    pub search_tools: Vec<String>,
    pub interpreters: Vec<String>,
    pub worktree_reads: String,
    pub scratch_powershell: String,
    pub prior_art_roots: Vec<String>,
    pub prior_art_map: Vec<(String, String)>,
    pub prior_art_log: String,
    pub grep_binary_note: String,
    pub record_tree: String,
    selectors: [String; Selector::ALL.len()],
    pub unread_posture: String,
    pub unread_log: String,
    pub unread_root: String,
    pub child_only_rules: Vec<String>,
    pub off_rules: Vec<String>,
    pub session: Session,
    pub payload_cwd: Option<String>,
    pub untrusted: super::untrusted::Config,
    pub door: String,
    pub background: bool,
    pub declaration: Declaration,
    allow: OnceCell<Vec<String>>,
    roots: OnceCell<Roots>,
    confinement: OnceCell<Confinement>,
    ignores: Answers<Asked>,
    ignore_states: Answers<Ignore>,
    tracks: Answers<bool>,
}

fn scalar(name: &str) -> Result<String, String> {
    Ok(knobs::resolve(name)?.0.wire())
}

fn list(name: &str) -> Result<Vec<String>, String> {
    match knobs::resolve(name)?.0 {
        Value::Indexed(v) => Ok(v.into_iter().filter(|e| !e.is_empty()).collect()),
        Value::Scalar(s) if s.is_empty() => Ok(Vec::new()),
        Value::Scalar(s) => Ok(vec![s]),
        Value::Keyed(_) => Err(format!("{} is not an indexed knob", name)),
    }
}

// spec: gate-sdk/SPEC.md §The knob file — a command knob as the table reads it, an empty element
// beside a full one kept
fn argv(name: &str) -> Result<Vec<String>, String> {
    match knobs::resolve(name)?.0 {
        Value::Indexed(v) => Ok(v),
        _ => Err(format!("{} is not an indexed knob", name)),
    }
}

fn keyed(name: &str) -> Result<Vec<(String, String)>, String> {
    match knobs::resolve(name)?.0 {
        Value::Keyed(v) => Ok(v),
        _ => Err(format!("{} is not a keyed knob", name)),
    }
}

fn selectors() -> Result<[String; Selector::ALL.len()], String> {
    let mut values: [String; Selector::ALL.len()] = Default::default();
    for s in Selector::ALL {
        values[s as usize] = scalar(s.knob())?;
    }
    Ok(values)
}

// spec: guard-kit/SPEC.md §Consumer rules — the consumer's rule command, an argv spawned without a
// shell; empty is no consumer stage.
pub fn consumer_cmd() -> Result<Vec<String>, String> {
    argv("GUARD_KIT_CONSUMER_RULES_CMD")
}

// spec: guard-kit/SPEC.md §The declared confinement root — the scratch members write-confinement-guard
// exempts, read alone so the member's matcher can still edit a knob file another knob breaks
pub fn scratch_dirs() -> Result<Vec<String>, String> {
    list("GUARD_KIT_SCRATCH_DIRS")
}

// spec: guard-kit/SPEC.md §The shell guard — how a Monitor call is read: `off`, `foreground` or
// `background`, read before the consumer stage.
pub fn monitor_selector() -> Result<String, String> {
    scalar("GUARD_KIT_MONITOR")
}

// spec: guard-kit/SPEC.md §The tool guard — the tool guard's command, kept out of `KNOBS`, the shell
// guard's own slice
pub fn tool_cmd() -> Result<Vec<String>, String> {
    argv("GUARD_KIT_TOOL_RULES_CMD")
}

// spec: guard-kit/SPEC.md §The generic ruleset — git's answers on the paths one call names, each asked once per
// working directory however many of the call's commands name the path
struct Answers<T>(RefCell<HashMap<(String, String), T>>);

impl<T> Default for Answers<T> {
    fn default() -> Self {
        Answers(RefCell::default())
    }
}

impl<T: Clone> Answers<T> {
    fn of(&self, cwd: &str, path: &str, ask: impl FnOnce() -> T) -> T {
        let key = (cwd.to_string(), path.to_string());
        if let Some(known) = self.0.borrow().get(&key) {
            return known.clone();
        }
        let answer = ask();
        self.0.borrow_mut().insert(key, answer.clone());
        answer
    }
}

impl Host {
    // spec: guard-kit/SPEC.md §The shell guard — the knob load: every value resolved from the
    // static table and the consumer's knob file, with no spawn; the first refusal is the answer.
    pub fn load(background: bool) -> Result<Host, String> {
        let door = crate::installer::init::command_token(&knobs::wire("GATE_SDK_NATIVE_BIN")?);
        knobs::wire("GATE_SDK_WORKFLOW_DIR")?;
        Ok(Host {
            pwd: logical_pwd(),
            log: scalar("GUARD_KIT_LOG")?,
            settings: scalar("GUARD_KIT_SETTINGS")?,
            ro_scripts: list("GUARD_KIT_RO_SCRIPTS")?,
            scratch_dirs: list("GUARD_KIT_SCRATCH_DIRS")?,
            ro_bins: list("GUARD_KIT_RO_BINS")?,
            ro_forms: keyed("GUARD_KIT_RO_FORMS")?,
            nonpath_args: keyed("GUARD_KIT_NONPATH_ARGS")?,
            append_bins: list("GUARD_KIT_APPEND_BINS")?,
            write_bins: list("GUARD_KIT_WRITE_BINS")?,
            search_tools: list("GUARD_KIT_SEARCH_TOOLS")?,
            interpreters: list("GUARD_KIT_SCRIPT_INTERPRETERS")?,
            worktree_reads: scalar("GUARD_KIT_WORKTREE_READS")?,
            scratch_powershell: scalar("GUARD_KIT_SCRATCH_POWERSHELL")?,
            prior_art_roots: list("GUARD_KIT_PRIOR_ART_ROOTS")?,
            prior_art_map: keyed("GUARD_KIT_PRIOR_ART_MAP")?,
            prior_art_log: scalar("GUARD_KIT_PRIOR_ART_LOG")?,
            grep_binary_note: scalar("GUARD_KIT_GREP_BINARY_NOTE")?,
            record_tree: scalar("GUARD_KIT_RECORD_TREE")?,
            selectors: selectors()?,
            unread_posture: scalar("GUARD_KIT_UNREAD_POSTURE")?,
            unread_log: scalar("GUARD_KIT_UNREAD_LOG")?,
            unread_root: scalar("GUARD_KIT_UNREAD_ROOT")?,
            child_only_rules: list("GUARD_KIT_CHILD_ONLY_RULES")?,
            off_rules: list("GUARD_KIT_OFF_RULES")?,
            session: Session::Unreadable,
            payload_cwd: None,
            untrusted: super::untrusted::Config::load()?,
            door,
            background,
            declaration: Declaration::Absent,
            allow: OnceCell::new(),
            roots: OnceCell::new(),
            confinement: OnceCell::new(),
            ignores: Answers::default(),
            ignore_states: Answers::default(),
            tracks: Answers::default(),
        })
    }

    // spec: guard-kit/SPEC.md §The session scope — a child-only rule abstains on a main-session call
    // alone, a rule turned off on every call
    pub fn scoped_out(&self, rule: &str) -> bool {
        let named = |list: &[String]| list.iter().any(|r| r == rule);
        named(&self.off_rules) || (self.session == Session::Main && named(&self.child_only_rules))
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the rules' `$PWD/`, matched against command text
    pub fn pwd_prefix(&self) -> String {
        // path-dialect-exempt: a needle for the command as the shell spelled it, never a path this crate produces
        format!("{}/", self.pwd)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a scratch member as command text spells it,
    // bare and `./`-led, for the tests that match the command as written
    pub fn scratch_prefixes(&self) -> Vec<(String, String)> {
        self.scratch_dirs
            .iter()
            // path-dialect-exempt: needles for the command as the shell spelled it, never paths this crate produces
            .map(|d| (format!("{}/", d), format!("./{}/", d)))
            .collect()
    }

    pub fn first_scratch(&self) -> &str {
        self.scratch_dirs.first().map_or("", String::as_str)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the committed allow entries, read once per call;
    // a missing or unreadable settings file reads as none, and every reader declines.
    pub fn allow_entries(&self) -> &[String] {
        self.allow.get_or_init(|| {
            if !std::path::Path::new(&self.settings).is_file() {
                return Vec::new();
            }
            match crate::emit::compare_settings_allow::read_allow(&self.settings) {
                crate::emit::compare_settings_allow::AllowRead::Entries(e) => e,
                _ => Vec::new(),
            }
        })
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the committed `Bash(...)` allow inners.
    pub fn allow_inners(&self) -> Vec<String> {
        self.allow_entries()
            .iter()
            .filter_map(|e| crate::hook::binding::shell_rule_inner(e))
            .filter(|i| !i.is_empty())
            .map(String::from)
            .collect()
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the roots, resolved once per call.
    pub fn roots(&self) -> &Roots {
        self.roots.get_or_init(tree_roots)
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — rule `worktree_confinement`'s roots,
    // from the call's declaration or its linked worktree, resolved once per call.
    pub fn confinement(&self) -> &Confinement {
        self.confinement.get_or_init(|| {
            let read = confinement_for(
                &self.declaration,
                &self.working_dir(),
                || {
                    let r = self.roots();
                    (r.own.clone(), r.main.clone())
                },
                || Ok::<_, std::convert::Infallible>(self.unread_root.clone()),
            );
            match read {
                Ok(c) => c,
                Err(never) => match never {},
            }
        })
    }

    #[cfg(test)]
    pub fn confine(&mut self, own: &str, main: &str) {
        self.confinement = OnceCell::from(Confinement::new(own.to_string(), main.to_string(), Source::Declared));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — rule `worktree_confinement`'s main-checkout test:
    // under the confinement's main root and outside its own.
    pub fn confined(&self, t: &str) -> bool {
        self.confinement().reaches(t)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the directory the shell runs the command in: the
    // payload's working directory where it is rooted, else the toplevel the arm entered
    pub fn working_dir(&self) -> String {
        match self.payload_cwd.as_deref().filter(|c| rooted(c)) {
            Some(c) => lexical_against("", c),
            None => self.roots().cwd.clone(),
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — rule `git_c_root`'s root: the toplevel holding the
    // payload's working directory, spelled as `$PWD` where it is the hook's tree; none outside a repository
    pub fn shell_root(&self) -> Option<String> {
        let Some(dir) = self.payload_cwd.as_deref().filter(|c| rooted(c)) else { return Some(self.pwd.clone()) };
        match walk::toplevel_in_opt(&lexical_against("", dir)) {
            Ok(None) => None,
            Ok(Some(top)) if !same_file(&top, &self.pwd) => Some(top),
            _ => Some(self.pwd.clone()),
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a command's word, lexical against the working
    // directory, `.` and `..` folded, the filesystem never read.
    pub fn lexical(&self, p: &str) -> String {
        lexical_against(&self.working_dir(), p)
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — a knob's relative value, a scratch member or
    // the door, lexical against the toplevel it is written from rather than the shell's directory
    pub fn anchored(&self, p: &str) -> String {
        lexical_against(&self.roots().cwd, p)
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — `GUARD_KIT_RECORD_TREE`'s required value
    pub fn tree_required(&self) -> bool {
        self.record_tree == "required"
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — the directory each scratch member names for
    // this session: the configuration root under a designation, else from a linked worktree or under
    // a declared root the main checkout holding the working directory, else as written
    pub fn scratch_homes(&self) -> Vec<String> {
        scratch_homes_keyed(
            || {
                let conf = &self.confinement().home;
                if conf.is_empty() { self.roots().main.clone() } else { conf.clone() }
            },
            &self.scratch_dirs,
        )
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — from a linked worktree, the directory each scratch
    // member names in the session's own worktree; none outside one.
    pub fn own_scratch_homes(&self) -> Vec<String> {
        let r = self.roots();
        if r.main.is_empty() {
            return Vec::new();
        }
        self.scratch_dirs
            .iter()
            .map(|d| {
                if rooted(d) {
                    self.lexical(d)
                } else {
                    self.lexical(&format!("{}/{}", r.own, d))
                }
            })
            .collect()
    }

    pub fn in_scratch(&self, p: &str) -> bool {
        let t = self.lexical(p);
        self.scratch_homes().iter().any(|h| under(&t, &self.anchored(h)))
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the main-checkout predicate on the linked
    // worktree's roots, which the ignored-target test asks
    pub fn in_main(&self, t: &str) -> bool {
        let r = self.roots();
        in_main_of(&r.main, &r.own, t)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the ignored-target test, asked of the checkout
    // that holds the target, a relative word read against the working directory.
    pub fn ignored(&self, p: &str) -> bool {
        self.own_ignore(p) == Asked::Ignored
    }

    fn own_ignore(&self, p: &str) -> Asked {
        self.ignores.of(&self.working_dir(), p, || self.ask_ignore(p))
    }

    fn ask_ignore(&self, p: &str) -> Asked {
        let main = self.roots().main.clone();
        if !main.is_empty() {
            let t = self.lexical(p);
            if self.in_main(&t) {
                return asked(proc::run(&programs::GIT, &["-C", &main, "check-ignore", "--quiet", "--", &t]));
            }
        }
        asked(proc::run(&programs::GIT, &["-C", &self.working_dir(), "check-ignore", "--quiet", "--", p]))
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the ignored-target test's wider answer: where the
    // session's own repository does not ignore the target, the repository that holds it is asked,
    // found from the target's nearest existing ancestor.
    pub fn ignore_state(&self, p: &str) -> Ignore {
        self.ignore_states.of(&self.working_dir(), p, || self.ask_ignore_state(p))
    }

    fn ask_ignore_state(&self, p: &str) -> Ignore {
        let own = self.own_ignore(p);
        if own == Asked::Ignored {
            return Ignore::Own;
        }
        let cwd = self.working_dir();
        let t = lexical_against(&cwd, &walk::msys_drive(p, cfg!(windows)));
        let Some(dir) = std::path::Path::new(&t).ancestors().skip(1).find(|d| d.is_dir()).map(|d| d.display().to_string()) else {
            return Ignore::NoRepository;
        };
        let Some(mark) = walk::git_mark(&dir) else { return Ignore::NoRepository };
        let here = walk::git_mark(&cwd);
        let same_checkout = here.as_ref() == Some(&mark);
        if !same_checkout {
            let common = match common_dir(&dir) {
                Ok(c) => c,
                Err(e) => return Ignore::Failed(e),
            };
            if here.is_none() || common_dir(&cwd).ok().as_ref() != Some(&common) {
                return match asked(proc::run_without(
                    &programs::GIT,
                    &["-C", &dir, "check-ignore", "--quiet", "--", &t],
                    proc::GIT_REPO_LOCATORS,
                )) {
                    Asked::Ignored => Ignore::Elsewhere,
                    Asked::Unignored => Ignore::No,
                    Asked::Failed(e) => Ignore::Failed(e),
                };
            }
        }
        match own {
            Asked::Failed(_) if !same_checkout && !self.in_main(&t) => Ignore::OtherCheckout,
            Asked::Failed(e) => Ignore::Failed(e),
            _ => Ignore::No,
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the scratch scope of a target in another
    // repository: strictly under a member written as an absolute path.
    pub fn in_absolute_scratch(&self, p: &str) -> bool {
        under_absolute(&self.scratch_dirs, &self.working_dir(), p, cfg!(windows))
    }

    // spec: guard-kit/SPEC.md §The rule roster — the tracked test, a relative word read against the
    // working directory as the ignored-target test reads it
    pub fn tracked(&self, p: &str) -> bool {
        let cwd = self.working_dir();
        self.tracks.of(&cwd, p, || git_ok(&["-C", &cwd, "ls-files", "--error-unmatch", "--", p]))
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the recorded producers still alive, each as the
    // block names it; a record that does not parse, or has no line end, is no record.
    pub fn live_run_records(&self) -> Vec<String> {
        self.live_runs().iter().map(LiveRun::named).collect()
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the paths of the records `live_run_records`
    // names, for the `bounded_write` rule's live-record clause.
    pub fn live_run_paths(&self) -> Vec<String> {
        self.live_runs().into_iter().map(|r| r.record).collect()
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the same records with the work tree each names,
    // for rule `git_mutation_under_producer`
    pub fn live_runs(&self) -> Vec<LiveRun> {
        let mut out = Vec::new();
        for d in self.scratch_homes() {
            let Ok(entries) = walk::list_dir(std::path::Path::new(&d)) else { continue };
            for (n, _) in entries.into_iter().filter(|(n, _)| n.ends_with(".run")) {
                let rec = format!("{}/{}", d, n);
                let LockRead::Held { pid, run_key, tree, .. } = lock_read(std::path::Path::new(&rec))
                else {
                    continue;
                };
                if matches!(crate::evidence::pid_alive(&pid), Ok(true)) {
                    out.push(LiveRun { record: rec, pid, key: run_key, tree });
                }
            }
        }
        out
    }

    pub fn log_fallthrough(&self, cmd: &str, shell: Shell) {
        append(&self.log, &encoded(cmd, shell));
    }

    // spec: guard-kit/SPEC.md §The unread posture — `<refused|advised><TAB><rule><TAB><command>`, the
    // command in the fall-through line's encoding.
    pub fn log_unread(&self, class: &str, rule: &str, cmd: &str, shell: Shell) {
        append(&self.unread_log, &format!("{}\t{}\t{}", class, rule, encoded(cmd, shell)));
    }

    // spec: guard-kit/SPEC.md §The unread posture — a selector row's value.
    pub fn selector(&self, s: Selector) -> &str {
        &self.selectors[s as usize]
    }

    #[cfg(test)]
    pub fn set_selector(&mut self, s: Selector, value: &str) {
        self.selectors[s as usize] = value.to_string();
    }
}

// spec: guard-kit/SPEC.md §The shell guard — the fall-through line, cut to the harness's analysis
// bound plus one and encoded so one call stays one decodable line; a PowerShell call leads with its
// tool name and the one raw tab no encoded command carries.
fn encoded(cmd: &str, shell: Shell) -> String {
    let cut: String = cmd.chars().take(10001).collect();
    let line = cut.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t");
    match shell {
        Shell::Bash => line,
        Shell::PowerShell => format!("PowerShell\t{}", line),
    }
}

// spec: guard-kit/SPEC.md §The shell guard — a log line is appended best-effort and never affects
// the decision.
fn append(log: &str, line: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(walk::capture_path(log)) {
        let _ = writeln!(f, "{}", line);
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — one live producer's record, with what its second line
// states the run touches
pub struct LiveRun {
    pub record: String,
    pub pid: String,
    pub key: String,
    pub tree: RecordTree,
}

impl LiveRun {
    pub fn named(&self) -> String {
        let tree = match &self.tree {
            RecordTree::Work(t) => format!(", for work tree {}", t),
            RecordTree::Untouched => ", touching no tree".to_string(),
            RecordTree::WholeClone => String::new(),
        };
        format!("'{}' (pid {}, recorded in {}{})", self.key, self.pid, self.record, tree)
    }
}

pub fn lexical_against(base: &str, p: &str) -> String {
    walk::lexical_on(base, p, cfg!(windows))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a word the fold reads as rooted, so the relative
// shapes are tested on the root the fold keeps
pub fn rooted(p: &str) -> bool {
    walk::root_on(p, cfg!(windows)).is_some()
}

// spec: guard-kit/SPEC.md §The generic ruleset — containment on the fold's own split, so a target
// the fold kept whole is never re-split into the root it names
pub fn under(a: &str, b: &str) -> bool {
    walk::at_or_under_on(b, a, cfg!(windows))
}

pub fn rel_under<'a>(parent: &str, p: &'a str) -> Option<&'a str> {
    walk::rel_under_on(parent, p, cfg!(windows))
}

// spec: guard-kit/SPEC.md §The declared confinement root — where a write on a folded path lands:
// `Unknown` where a component cannot be read, `Endless` past the link bound
#[derive(Debug, Clone, PartialEq)]
pub enum Landing {
    At(String),
    Unknown,
    Endless,
}

pub const LINK_HOPS: usize = 40;

// spec: guard-kit/SPEC.md §The declared confinement root — the landing path of a spelled one: the
// deepest existing ancestor resolved and the rest appended, a link whose target does not resolve
// followed by its text
pub fn landing(spelled: &str) -> Landing {
    let mut at = spelled.to_string();
    let mut links = 0;
    loop {
        let raw = std::path::Path::new(&at);
        let mut absent = true;
        let base = raw.ancestors().find(|a| match std::fs::symlink_metadata(a) {
            Ok(_) => true,
            Err(e) => {
                absent &= e.kind() == std::io::ErrorKind::NotFound;
                false
            }
        });
        let Some(base) = base else { return Landing::Unknown };
        if walk::canonicalize(base).is_some() {
            if !absent {
                return Landing::Unknown;
            }
            let on_disk = walk::physical_against("/", &at);
            let folded = lexical_against("/", &on_disk);
            if folded == on_disk {
                return Landing::At(folded);
            }
            at = folded;
            continue;
        }
        let (Ok(text), Some(dir)) = (std::fs::read_link(base), base.parent()) else { return Landing::Unknown };
        links += 1;
        if links > LINK_HOPS {
            return Landing::Endless;
        }
        let text = text.display().to_string();
        let target = walk::onto(dir, walk::strip_extended_prefix(&text));
        let rest = raw.strip_prefix(base).map(|r| r.display().to_string()).unwrap_or_default();
        at = if rest.is_empty() { target } else { walk::child(&target, &rest) }.display().to_string();
    }
}

// spec: guard-kit/SPEC.md §The declared confinement root — a root as spelled and, where the disk
// spells it otherwise, as resolved
pub fn spellings(root: &str) -> Vec<String> {
    let mut both = vec![root.to_string()];
    if rooted(root) {
        if let Landing::At(real) = landing(root) {
            if real != root {
                both.push(real);
            }
        }
    }
    both
}

// spec: guard-kit/SPEC.md §The declared confinement root — a confinement's roots under both
// spellings, for a test of a spelled or a landing path
pub struct Held {
    inside: Vec<String>,
    mains: Vec<String>,
}

impl Held {
    pub fn new(conf: &Confinement, homes: &[String]) -> Held {
        let both = |roots: Vec<&String>| roots.into_iter().filter(|r| !r.is_empty()).flat_map(|r| spellings(r)).collect();
        Held { inside: both(std::iter::once(&conf.own).chain(homes).collect()), mains: both(vec![&conf.main, &conf.home]) }
    }

    pub fn inside(&self, t: &str) -> bool {
        self.inside.iter().any(|r| under(t, r))
    }

    pub fn main_holding(&self, t: &str) -> Option<&str> {
        self.mains.iter().find(|m| under(t, m) && !self.inside(t)).map(String::as_str)
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the ignored-target test's answers, a target in
// another repository told apart from one in the session's own.
#[derive(Debug, Clone, PartialEq)]
pub enum Ignore {
    Own,
    Elsewhere,
    No,
    OtherCheckout,
    NoRepository,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Asked {
    Ignored,
    Unignored,
    Failed(String),
}

fn under_absolute(members: &[String], cwd: &str, p: &str, windows: bool) -> bool {
    let fold = |s: &str| {
        let mut f = walk::lexical_on(cwd, &walk::msys_drive(s, windows), windows);
        if windows && f.as_bytes().get(1) == Some(&b':') {
            f[..1].make_ascii_uppercase();
        }
        f
    };
    let t = fold(p);
    members.iter().filter(|d| walk::root_on(&walk::msys_drive(d, windows), windows).is_some()).any(|d| {
        let home = fold(d);
        t != home && walk::at_or_under_on(&home, &t, windows)
    })
}

fn asked(r: Result<proc::Completed, String>) -> Asked {
    match r {
        Ok(c) if c.code() == Some(0) => Asked::Ignored,
        Ok(c) if c.code() == Some(1) => Asked::Unignored,
        Ok(c) => Asked::Failed(git_said(&c)),
        Err(e) => Asked::Failed(one_line(&e)),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the repository a directory is in, one for every
// checkout of it, read with the variables naming the session's own stripped.
fn common_dir(dir: &str) -> Result<String, String> {
    let c = proc::run_without(&programs::GIT, &["-C", dir, "rev-parse", "--git-common-dir"], proc::GIT_REPO_LOCATORS)
        .map_err(|e| one_line(&e))?;
    let out = c.stdout().ok_or_else(|| git_said(&c))?;
    Ok(walk::physical_against(dir, String::from_utf8_lossy(out).trim_end_matches(['\r', '\n'])))
}

fn git_said(c: &proc::Completed) -> String {
    let said = one_line(&String::from_utf8_lossy(c.streams().1));
    if said.is_empty() { format!("exit {}", c.reported_code()) } else { said }
}

// spec: guard-kit/SPEC.md §The generic ruleset — git's account of a failed query, cut to its first
// line and a length a block message carries.
fn one_line(s: &str) -> String {
    let l = s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    l.strip_prefix("fatal: ").unwrap_or(l).chars().take(200).collect()
}

fn git_ok(args: &[&str]) -> bool {
    proc::run(&programs::GIT, args).is_ok_and(|c| c.code() == Some(0))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the rules' `$PWD`: the inherited logical spelling
// where it names the working directory, the physical one otherwise.
fn logical_pwd() -> String {
    let cwd = walk::cwd().unwrap_or_default();
    match std::env::var("PWD") {
        Ok(p) if rooted(&p)
            && walk::canonicalize(&p).is_some()
            && walk::canonicalize(&p) == walk::canonicalize(&cwd) =>
        {
            p
        }
        _ => cwd,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `git_c_root`'s knob read: a static scalar's
// resolved value, or nothing for a name no kit owns.
pub fn knob_scalar_value(name: &str) -> Option<String> {
    let out = knobs::values(&[name.to_string()]).ok()?;
    let line = out.lines().next()?;
    let mut f = line.splitn(3, '\t');
    let _ = f.next()?;
    let shape = f.next()?;
    let resolved = f.next().unwrap_or("");
    (shape == "scalar").then(|| resolved.to_string())
}

// spec: guard-kit/SPEC.md §The generic ruleset — `test -ef`: the same file by device and inode.
pub fn same_file(a: impl AsRef<std::path::Path>, b: impl AsRef<std::path::Path>) -> bool {
    let (a, b) = (a.as_ref(), b.as_ref());
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (std::fs::metadata(a), std::fs::metadata(b)) {
            (Ok(x), Ok(y)) => x.dev() == y.dev() && x.ino() == y.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        walk::canonicalize(a).is_some() && walk::canonicalize(a) == walk::canonicalize(b)
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — two different work trees of one repository, compared by
// file identity so no second spelling of one directory reads as a second tree
pub fn apart(a: &walk::WorkTree, b: &walk::WorkTree) -> bool {
    same_file(&a.common, &b.common) && distinct(&a.git_dir, &b.git_dir) && distinct(&a.top, &b.top)
}

pub fn distinct(x: &str, y: &str) -> bool {
    same_file(x, x) && same_file(y, y) && !same_file(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §The generic ruleset — one repository, two git dirs and two work trees, each
    // read on disk: any pair that is one file, another repository's, or absent is not two trees
    #[test]
    fn two_work_trees_are_apart_only_where_each_part_is_told_apart_on_disk() {
        let base = crate::scratch::temp(format!("host-apart-{}", std::process::id()));
        let at = |p: &str| walk::child(&base, p).display().to_string();
        for d in ["common", "elsewhere", "git-a", "git-b", "a", "b"] {
            std::fs::create_dir_all(base.join(d)).expect("mk");
        }
        let tree = |common: &str, git_dir: &str, top: &str| walk::WorkTree { git_dir: at(git_dir), common: at(common), top: at(top) };
        let here = tree("common", "git-a", "a");
        for (common, git_dir, top, want) in [
            ("common", "git-b", "b", true),
            ("elsewhere", "git-b", "b", false),
            ("common", "git-a", "b", false),
            ("common", "git-b", "a", false),
            ("common", "git-b", "a/../a", false),
            ("common", "git-b", "absent", false),
            ("common", "absent", "b", false),
        ] {
            assert_eq!(apart(&here, &tree(common, git_dir, top)), want, "{} {} {}", common, git_dir, top);
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — an unread declaration outside a linked
    // worktree reads as the selector says, `refuse` alone confining it rootless; inside one the
    // worktree's roots apply and the selector is never read
    #[test]
    fn an_unread_declaration_reads_as_its_selector_selects() {
        let _env = crate::knobenv::lock();
        let unread = Declaration::Unread("/s/agent-c.jsonl".into());
        let no_tree = || (String::new(), String::new());
        let here = &walk::cwd().expect("cwd");
        let read = |v: &str| confinement_for(&unread, here, no_tree, || Ok::<_, String>(v.to_string())).expect("read");
        for v in ["off", "advise"] {
            let c = read(v);
            assert!(c.main.is_empty() && c.source == Source::None, "{} reads as undeclared", v);
        }
        let refused = read("refuse");
        assert_eq!(refused.source, Source::Unread("/s/agent-c.jsonl".into()));
        assert!(refused.own.is_empty() && !refused.main.is_empty(), "rootless against the main working tree");
        let tree = || ("/m/wt".to_string(), "/m".to_string());
        let c = confinement_for(&unread, here, tree, || Err::<String, _>("never read")).expect("the selector is not read");
        assert_eq!((c.own.as_str(), c.main.as_str(), c.source), ("/m/wt", "/m", Source::Worktree));
        assert_eq!(confinement_for(&unread, here, no_tree, || Err::<String, _>("bad")).err(), Some("bad"));
    }

    fn git(dir: &std::path::Path, args: &[&str]) {
        let d = dir.display().to_string();
        let mut a = vec!["-C", d.as_str(), "-c", "user.email=t@example.invalid", "-c", "user.name=t"];
        a.extend_from_slice(args);
        let c = proc::run(&programs::GIT, &a).expect("git spawns");
        assert!(c.stdout().is_some(), "git {:?} failed: {:?}", args, c.failure_report());
    }

    fn link(repo: &std::path::Path, name: &str, wt: &str) {
        let head = std::fs::read_to_string(repo.join(".git/HEAD")).expect("the main checkout's HEAD");
        crate::walk::link_worktree(repo, name, std::path::Path::new(wt), &head, crate::walk::Slashes::Native, false).expect("the linked worktree");
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the main checkout keyed to the root's
    // repository, a separate one, a placed work worktree's or a tooling worktree's, the working
    // directory's for a root naming no directory, and the working directory's held beside it
    #[test]
    fn a_declared_root_keys_the_main_checkout_to_its_own_repository() {
        let env = crate::knobenv::lock();
        let inherited = std::env::var("GIT_DIR").ok();
        env.remove("GIT_DIR");
        let d = crate::scratch::temp(format!("confinement-keying-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (tool, work) = (d.join("tool"), d.join("work"));
        for r in [&tool, &work] {
            std::fs::create_dir_all(r.join("task")).expect("scratch");
            std::fs::write(r.join(".gitignore"), ".claude/worktrees/\n").expect("seed");
            git(r, &["init", "-q"]);
            git(r, &["add", "-A"]);
            git(r, &["commit", "-qm", "seed"]);
        }
        let main_of = |p: &std::path::Path| walk::main_working_tree_in(&p.display().to_string()).expect("a main working tree");
        let (tool_main, work_main) = (main_of(&tool), main_of(&work));
        let (placed, own_wt) = (format!("{}/.claude/worktrees/work-01", tool_main), format!("{}/.claude/worktrees/tool-01", tool_main));
        link(&work, "work-01", &placed);
        link(&tool, "tool-01", &own_wt);
        let keyed = |root: &str| {
            let decl = Declaration::Declared(root.to_string());
            confinement_for(&decl, &tool_main, || (String::new(), String::new()), || Err::<String, _>("never read")).expect("declared")
        };
        let at = |main: &str, rel: &str| format!("{}/{}", main, rel);
        let separate = keyed(&at(&work_main, "task"));
        assert_eq!((separate.main.as_str(), separate.home.as_str()), (work_main.as_str(), tool_main.as_str()));
        assert!(separate.reaches(&at(&work_main, "x")) && !separate.reaches(&at(&work_main, "task/x")));
        assert_eq!(separate.holder(&at(&tool_main, "x")), Some(tool_main.as_str()), "the working directory's main is held");
        let nested = keyed(&placed);
        assert_eq!((nested.main.as_str(), nested.home.as_str()), (work_main.as_str(), tool_main.as_str()));
        assert!(!nested.reaches(&at(&placed, "x")) && nested.reaches(&at(&work_main, "x")) && nested.reaches(&at(&tool_main, "x")));
        let tooling = keyed(&own_wt);
        assert_eq!((tooling.main.as_str(), tooling.home.as_str()), (tool_main.as_str(), tool_main.as_str()));
        assert!(!tooling.reaches(&at(&own_wt, "x")) && tooling.reaches(&at(&tool_main, "x")) && !tooling.reaches(&at(&work_main, "x")));
        let absent = keyed(&at(&d.display().to_string(), "absent"));
        assert_eq!((absent.main.as_str(), absent.home.as_str()), (tool_main.as_str(), tool_main.as_str()));
        if let Some(v) = inherited {
            env.set("GIT_DIR", &v);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — every link followed, a dangling one and
    // one mid-path by its text, a component below a plain file unknown, and a loop past the bound
    #[cfg(unix)]
    #[test]
    fn a_path_lands_where_its_links_lead() {
        use std::os::unix::fs::symlink;
        let d = crate::scratch::temp(format!("host-landing-{}", std::process::id()));
        std::fs::create_dir_all(d.join("real/deep")).expect("mk");
        std::fs::create_dir_all(d.join("own")).expect("mk");
        std::fs::write(d.join("real/f"), "x").expect("seed");
        let base = walk::canonicalize(&d).expect("the scratch resolves");
        let own = |p: &str| format!("{}/own/{}", base, p);
        for (name, text) in [
            ("dir", "../real"),
            ("file", "../real/f"),
            ("gone", "../real/new"),
            ("gone-far", "absent/../../real/new"),
            ("chain", "gone"),
            ("up", "dir/deep/.."),
            ("loop", "loop"),
        ] {
            symlink(text, own(name)).expect("link");
        }
        symlink(format!("{}/real/new", base), own("gone-rooted")).expect("link");
        for (spelled, lands) in [
            ("dir/a/b", "real/a/b"),
            ("file", "real/f"),
            ("gone", "real/new"),
            ("gone/a", "real/new/a"),
            ("gone-far", "real/new"),
            ("gone-rooted", "real/new"),
            ("chain/a", "real/new/a"),
            ("up/x", "real/x"),
            ("plain/x", "own/plain/x"),
        ] {
            assert_eq!(landing(&own(spelled)), Landing::At(format!("{}/{}", base, lands)), "{}", spelled);
        }
        assert_eq!(landing(&own("loop")), Landing::Endless);
        assert_eq!(landing(&own("loop/x")), Landing::Endless);
        assert_eq!(landing(&own("file/x")), Landing::Unknown);
        assert_eq!(landing("relative"), Landing::Unknown);
        assert_eq!(landing("/"), Landing::At("/".into()));
        for (links, want) in [(LINK_HOPS, Landing::At(format!("{}/absent", base))), (LINK_HOPS + 1, Landing::Endless)] {
            let chain = format!("{}/chain-{}", base, links);
            std::fs::create_dir_all(&chain).expect("mk");
            for i in 1..links {
                symlink(format!("l{}", i + 1), format!("{}/l{}", chain, i)).expect("link");
            }
            symlink("../absent", format!("{}/l{}", chain, links)).expect("link");
            assert_eq!(landing(&format!("{}/l1", chain)), want, "{} links", links);
        }
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — a root declared through a link holds
    // under both spellings, and an empty one holds nothing
    #[cfg(unix)]
    #[test]
    fn a_root_is_held_as_spelled_and_as_resolved() {
        let d = crate::scratch::temp(format!("host-held-{}", std::process::id()));
        std::fs::create_dir_all(d.join("main/wt")).expect("mk");
        std::os::unix::fs::symlink("main", d.join("alias")).expect("link");
        let base = walk::canonicalize(&d).expect("the scratch resolves");
        let at = |p: &str| format!("{}/{}", base, p);
        let held = Held::new(&Confinement::new(at("alias/wt"), at("alias"), Source::Declared), &[at("alias/.tmp")]);
        for p in ["alias/wt/x", "main/wt/x", "alias/.tmp/x", "main/.tmp/x"] {
            assert!(held.inside(&at(p)) && held.main_holding(&at(p)).is_none(), "{}", p);
        }
        for p in ["alias/x", "main/x"] {
            assert!(!held.inside(&at(p)) && held.main_holding(&at(p)).is_some(), "{}", p);
        }
        let rootless = Held::new(&Confinement::new(String::new(), String::new(), Source::None), &[]);
        assert!(!rootless.inside("/x") && rootless.main_holding("/x").is_none());
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the scope of a target in another repository: a
    // relative member, the member itself and a `..` out of it give none, and a Windows host reads a
    // drive in either spelling
    #[test]
    fn only_an_absolute_member_scopes_a_target_elsewhere() {
        let members = [".tmp".to_string(), "/o/r/.tmp/".to_string()];
        let posix = |p: &str| under_absolute(&members, "/w", p, false);
        assert!(posix("/o/r/.tmp/j") && posix("../o/r/.tmp/d/j") && posix("/o/r/.tmp/a/../j"));
        for p in [".tmp/j", "/w/.tmp/j", "/o/r/.tmp", "/o/r/.tmp/", "/o/r/.tmp/../a", "/o/r/.tmpx/j", "/o/r\\.tmp\\j"] {
            assert!(!posix(p), "{}", p);
        }
        let members = ["C:/o/.tmp".to_string()];
        let windows = |p: &str| under_absolute(&members, "C:/w", p, true);
        assert!(windows("/c/o/.tmp/j") && windows("/C/o/.tmp/j") && windows("c:/o/.tmp/j"));
        assert!(windows("C:/o/.tmp/j") && windows("C:\\o\\.tmp\\j") && windows("..\\o\\.tmp\\j"));
        assert!(!windows("D:/o/.tmp/j") && !windows("C:\\o\\.tmp\\..\\a") && !windows("/o/.tmp/j"));
        assert!(under_absolute(&["/C/o/.tmp".to_string()], "C:/w", "C:/o/.tmp/j", true));
        assert!(!under_absolute(&["/C/o/.tmp".to_string()], "/w", "C:/o/.tmp/j", false));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — git's account of a failed query is one bounded line
    #[test]
    fn a_failed_query_is_quoted_in_one_line() {
        assert_eq!(one_line("\nfatal: detected dubious ownership\nTo add an exception\n"), "detected dubious ownership");
        assert_eq!(one_line(&"x".repeat(900)).len(), 200);
        assert_eq!(one_line(""), "");
    }

    #[test]
    fn containment_is_by_whole_component() {
        assert!(under("/a/b", "/a"));
        assert!(under("/a", "/a"));
        assert!(!under("/ab", "/a"));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a command's relative word resolves against the
    // payload's working directory where it is rooted, the toplevel otherwise, and a knob's relative
    // value against the toplevel whatever the payload names
    #[test]
    fn a_word_reads_the_payload_directory_and_a_knob_value_the_toplevel() {
        let _knobs = crate::knobenv::lock();
        let mut host = Host::load(false).expect("the guard's knobs load");
        let top = walk::cwd().expect("the test's directory");
        host.payload_cwd = Some("/m/task".into());
        assert_eq!(host.lexical("../docs/x"), "/m/docs/x");
        assert_eq!(host.lexical("/abs/./y"), "/abs/y");
        assert_eq!(host.anchored(".tmp/r.run"), lexical_against(&top, ".tmp/r.run"));
        host.payload_cwd = Some("relative/dir".into());
        assert_eq!(host.lexical("../docs/x"), lexical_against(&top, "../docs/x"));
        host.payload_cwd = None;
        assert_eq!(host.working_dir(), top);
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — under a project designation a relative
    // scratch member's home is the configuration root's, in place of the working directory's key
    #[test]
    fn a_designated_project_homes_the_scratch_members() {
        let env = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("scratch-designated-{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("scratch");
        let root = walk::normalize_abs(&d.display().to_string());
        env.set(walk::PROJECT_VAR, &root);
        let host = Host::load(false).expect("the guard's knobs load");
        let homes = host.scratch_homes();
        let keyed = scratch_homes_keyed(|| panic!("a designation reads no key"), &host.scratch_dirs);
        env.remove(walk::PROJECT_VAR);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(homes, homes_under(&root, &host.scratch_dirs));
        assert_eq!(keyed, homes);
        assert_eq!(scratch_homes_keyed(|| "/m".into(), &host.scratch_dirs), homes_under("/m", &host.scratch_dirs));
        assert!(!homes.is_empty() && homes.iter().all(|h| under(h, &root)), "{:?}", homes);
    }

    // spec: gate-sdk/SPEC.md §The knob file — both guard commands read as the table holds them: an empty
    // element beside a full one stays, and empty elements alone are no command
    #[test]
    fn a_rule_command_keeps_an_empty_element() {
        let env = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("guard-argv-{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("scratch");
        for (knob, read) in [
            ("GUARD_KIT_CONSUMER_RULES_CMD", consumer_cmd as fn() -> Result<Vec<String>, String>),
            ("GUARD_KIT_TOOL_RULES_CMD", tool_cmd),
        ] {
            for (els, want) in [(&["prog", ""][..], vec!["prog", ""]), (&["", "prog"], vec!["", "prog"]), (&["", ""], vec![])] {
                let file = d.join(format!("{}-{}.knobs", knob, els.join("_")));
                std::fs::write(&file, els.iter().map(|e| format!("{}[] = {}\n", knob, e)).collect::<String>()).expect("write");
                env.set("GUARD_KIT_KNOB_FILE", &file.display().to_string());
                assert_eq!(read().expect("the knob resolves"), want, "{} {:?}", knob, els);
            }
        }
        env.remove("GUARD_KIT_KNOB_FILE");
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: guard-kit/SPEC.md §The unread posture — the unread line carries the command in the
    // fall-through line's encoding, a PowerShell call's led by its tool name
    #[test]
    fn both_logs_encode_a_command_alike() {
        let _knobs = crate::knobenv::lock();
        let mut host = Host::load(false).expect("the guard's knobs load");
        let dir = crate::scratch::temp(format!("host-logs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch dir");
        host.log = walk::child(&dir, "friction.log").to_string_lossy().into_owned();
        host.unread_log = walk::child(&dir, "unread.log").to_string_lossy().into_owned();
        let cmd = "a\tb\\c\nd";
        for shell in [Shell::Bash, Shell::PowerShell] {
            host.log_fallthrough(cmd, shell);
            host.log_unread("advised", "r", cmd, shell);
        }
        let read = |p: &str| std::fs::read_to_string(p).expect("the log is written");
        let (friction, unread) = (read(&host.log), read(&host.unread_log));
        let _ = std::fs::remove_dir_all(&dir);
        let want = ["a\\tb\\\\c\\nd", "PowerShell\ta\\tb\\\\c\\nd"];
        assert_eq!(friction.lines().collect::<Vec<_>>(), want);
        assert_eq!(unread.lines().collect::<Vec<_>>(), want.map(|w| format!("advised\tr\t{}", w)));
    }
}
