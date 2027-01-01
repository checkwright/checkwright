// spec: guard-kit/SPEC.md §Layout and configuration — what the rules read beside the command: the
// guard's knobs, resolved in process, and the working tree they are asked about.
use super::confinement::Declaration;
use super::plain::Shell;
use crate::evidence::{lock_read, LockRead, RecordTree};
use crate::knobs::{self, Value};
use crate::walk;
use std::cell::OnceCell;

// spec: guard-kit/SPEC.md §Layout and configuration — every knob a rule or the log reads; a refusal
// on any of them is the one answer the member gives to a broken config.
pub const KNOBS: &[&str] = &[
    "GUARD_KIT_LOG",
    "GUARD_KIT_SCRATCH_DIRS",
    "GUARD_KIT_RO_BINS",
    "GUARD_KIT_RO_FORMS",
    "GUARD_KIT_CONSUMER_RULES_CMD",
    "GUARD_KIT_PRIOR_ART_ROOTS",
    "GUARD_KIT_PRIOR_ART_MAP",
    "GUARD_KIT_PRIOR_ART_LOG",
    "GUARD_KIT_UNREAD_POSTURE",
    "GUARD_KIT_UNREAD_ROOT",
    "GUARD_KIT_OFF_RULES",
    "GUARD_KIT_UNTRUSTED_ROOTS",
    "GUARD_KIT_UNTRUSTED_PREFIXES",
    "GUARD_KIT_UNTRUSTED_HANDLERS",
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

// spec: guard-kit/SPEC.md §The generic ruleset — the nearest directory at or above one that holds a `.git`
// entry, off the disk alone, so git absent or refusing the repository hides nothing
pub fn marked_top(dir: &str) -> Option<String> {
    let at = walk::physical_against(dir, dir);
    let marked = |d: &&std::path::Path| walk::child(d, ".git").exists();
    std::path::Path::new(&at).ancestors().find(marked).map(|d| d.display().to_string())
}

// spec: guard-kit/SPEC.md §The generic ruleset — the working tree's roots; git stays unspawned wherever
// the nearest `.git` is a directory.
pub fn tree_roots() -> Roots {
    let cwd = walk::cwd().unwrap_or_default();
    let mut r = Roots { cwd: cwd.clone(), own: String::new(), main: String::new() };
    let Some(d) = marked_top(&cwd).filter(|d| walk::child(d.as_ref(), ".git").is_file()) else { return r };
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

pub const UNREAD_KNOB: &str = "GUARD_KIT_UNREAD_ROOT";

impl Confinement {
    // spec: guard-kit/SPEC.md §The declared confinement root — where the root came from, as a refusal
    // states it; `refused` names the writes a rootless confinement refuses
    pub fn whence(&self, refused: &str) -> String {
        match &self.source {
            Source::Declared => format!("Your own root is {}, the confinement-root: line of this session's dispatch", self.own),
            Source::Malformed(m) => format!(
                "This session's dispatch declares its confinement root malformed: {}, so it has no own root and every write {} is refused. Have your dispatcher re-dispatch with one 'confinement-root: <absolute path>' line",
                m, refused
            ),
            Source::Unread(at) => format!(
                "This call carries a child id, but its dispatch prompt could not be read at {}, and this project refuses an unread declaration ({}=refuse), so it has no own root and every write into the main checkout outside its scratch dir is refused. Have your dispatcher re-dispatch, so the harness writes a transcript the read reaches, or isolate you in a linked worktree; or the consumer sets {} to advise",
                at, UNREAD_KNOB, UNREAD_KNOB
            ),
            _ => format!("Your own root is {}, the linked worktree this session runs in", self.own),
        }
    }
}

// spec: guard-kit/SPEC.md §The declared confinement root — the unread-declaration selector,
// read alone so write-confinement-guard reads it only where it decides
pub fn unread_root() -> Result<String, String> {
    scalar(UNREAD_KNOB)
}

// spec: guard-kit/SPEC.md §The declared confinement root — how far write-confinement-guard holds a
// declared child, kept out of `KNOBS`, the shell guard's own slice, since it rules the file tools alone
pub fn confinement_reach() -> Result<String, String> {
    scalar("GUARD_KIT_CONFINEMENT_REACH")
}

pub struct Host {
    pub top: String,
    pub log: String,
    pub scratch_dirs: Vec<String>,
    pub ro_bins: Vec<String>,
    pub ro_forms: Vec<(String, String)>,
    pub prior_art_roots: Vec<String>,
    pub prior_art_map: Vec<(String, String)>,
    pub prior_art_log: String,
    pub posture: String,
    pub unread_root: String,
    pub off_rules: Vec<String>,
    pub payload_cwd: Option<String>,
    // spec: guard-kit/SPEC.md §The generic ruleset — the session's project, as the harness exports it
    pub project: Option<String>,
    pub untrusted: super::untrusted::Config,
    pub declaration: Declaration,
    roots: OnceCell<Roots>,
    confinement: OnceCell<Confinement>,
}

fn scalar(name: &str) -> Result<String, String> {
    Ok(knobs::resolve(name)?.0.wire())
}

pub fn list(name: &str) -> Result<Vec<String>, String> {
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

// spec: guard-kit/SPEC.md §The tool guard — the tool guard's command, kept out of `KNOBS`, the shell
// guard's own slice
pub fn tool_cmd() -> Result<Vec<String>, String> {
    argv("GUARD_KIT_TOOL_RULES_CMD")
}

impl Host {
    // spec: guard-kit/SPEC.md §The shell guard — the knob load: every value resolved from the
    // static table and the consumer's knob file, with no spawn; the first refusal is the answer.
    pub fn load() -> Result<Host, String> {
        knobs::wire("GATE_SDK_WORKFLOW_DIR")?;
        Ok(Host {
            top: walk::cwd().unwrap_or_default(),
            log: scalar("GUARD_KIT_LOG")?,
            scratch_dirs: list("GUARD_KIT_SCRATCH_DIRS")?,
            ro_bins: list("GUARD_KIT_RO_BINS")?,
            ro_forms: keyed("GUARD_KIT_RO_FORMS")?,
            prior_art_roots: list("GUARD_KIT_PRIOR_ART_ROOTS")?,
            prior_art_map: keyed("GUARD_KIT_PRIOR_ART_MAP")?,
            prior_art_log: scalar("GUARD_KIT_PRIOR_ART_LOG")?,
            posture: scalar("GUARD_KIT_UNREAD_POSTURE")?,
            unread_root: scalar("GUARD_KIT_UNREAD_ROOT")?,
            off_rules: list("GUARD_KIT_OFF_RULES")?,
            payload_cwd: None,
            project: std::env::var(crate::hook::binding::PROJECT_DIR_VAR).ok(),
            untrusted: super::untrusted::Config::load()?,
            declaration: Declaration::Absent,
            roots: OnceCell::new(),
            confinement: OnceCell::new(),
        })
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

    // spec: guard-kit/SPEC.md §The generic ruleset — the directory the shell runs the command in: the
    // payload's working directory where it is rooted, else the toplevel the arm entered
    pub fn working_dir(&self) -> String {
        match self.payload_cwd.as_deref().filter(|c| rooted(c)) {
            Some(c) => walk::shell_word_at(Some(c), ".", cfg!(windows), None).unwrap_or_default(),
            None => self.roots().cwd.clone(),
        }
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — a knob's relative value, a scratch member or
    // the door, lexical against the toplevel it is written from rather than the shell's directory
    pub fn anchored(&self, p: &str) -> String {
        lexical_against(&self.roots().cwd, p)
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

    // spec: guard-kit/SPEC.md §The generic ruleset — the recorded producers still alive, each with the
    // work tree it names; a record that does not parse, or has no line end, is no record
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
        let target = walk::onto(dir, &walk::strip_extended_prefix(&text));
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

// spec: guard-kit/SPEC.md §The plain read — the home directory a word's `~` or `$HOME` names
pub fn home() -> Option<String> {
    std::env::var(crate::sessions::HOME_VAR).ok().filter(|h| !h.is_empty())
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
    use crate::{proc, programs};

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
        let nested = keyed(&placed);
        assert_eq!((nested.main.as_str(), nested.home.as_str()), (work_main.as_str(), tool_main.as_str()));
        let tooling = keyed(&own_wt);
        assert_eq!((tooling.main.as_str(), tooling.home.as_str()), (tool_main.as_str(), tool_main.as_str()));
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

    #[test]
    fn containment_is_by_whole_component() {
        assert!(under("/a/b", "/a"));
        assert!(under("/a", "/a"));
        assert!(!under("/ab", "/a"));
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the payload's working directory where it is rooted,
    // the toplevel otherwise, and a knob's relative value against the toplevel whatever the payload names
    #[test]
    fn a_call_runs_in_the_payload_directory_and_a_knob_value_lies_under_the_toplevel() {
        let _knobs = crate::knobenv::lock();
        let mut host = Host::load().expect("the guard's knobs load");
        let top = walk::cwd().expect("the test's directory");
        for (cwd, want) in [(Some("/made/./task"), "/made/task"), (Some("/m/./task"), if cfg!(windows) { "m:/task" } else { "/m/task" }), (Some("relative/dir"), top.as_str()), (None, top.as_str())] {
            host.payload_cwd = cwd.map(str::to_string);
            assert_eq!(host.working_dir(), want);
            assert_eq!(host.anchored(".tmp/r.run"), lexical_against(&top, ".tmp/r.run"));
        }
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
        let host = Host::load().expect("the guard's knobs load");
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

    #[test]
    fn a_logged_command_is_one_line_that_names_its_shell() {
        assert_eq!(encoded("a\tb\\c\nd", Shell::Bash), "a\\tb\\\\c\\nd");
        assert_eq!(encoded("a", Shell::PowerShell), "PowerShell\ta");
    }
}
