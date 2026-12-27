// spec: gate-sdk/SPEC.md §Output contract — the one module spelling a status other than 0 and 1:
// the error kinds, their statuses, and the declared verdict-word statuses
use std::fmt;
use std::path::Path;

pub const USAGE: i32 = 2;
pub const REFUSED: i32 = 2;
pub const INPUT: i32 = 3;
pub const TOOL: i32 = 3;

// spec: gate-sdk/SPEC.md §The hook contract — a harness hook member keeps 2 for a refusal and a
// tool error alike, since the harness blocks on 2 alone
pub const HOOK_BLOCK: i32 = 2;

// spec: delegation-kit/SPEC.md §usage-verdict — a fail-soft verdict word, not an error
pub const STALE: i32 = 2;
// spec: delegation-kit/SPEC.md §model-verdict — a fail-soft verdict word, not an error
pub const UNKNOWN: i32 = 2;
// spec: delegation-kit/SPEC.md §The foreign-vendor run — the verdict line's `FAILED`
pub const FAILED: i32 = 2;
// spec: delegation-kit/SPEC.md §The foreign-vendor run — `--budget`'s `OFF`
pub const OFF: i32 = 2;
// spec: gate-sdk/SPEC.md §upgrade-smoke — `FAIL(env)`, the environment could not host the run
pub const FAIL_ENV: i32 = 2;
// spec: gate-sdk/SPEC.md §run-config-variant — no comparison made
pub const NO_COMPARISON: i32 = 2;
// spec: queue-kit/SPEC.md §The queue verbs — nothing written
pub const NOTHING_WRITTEN: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Usage,
    Refused,
    Input,
    Tool,
}

impl Kind {
    pub fn status(self) -> i32 {
        match self {
            Kind::Usage => USAGE,
            Kind::Refused => REFUSED,
            Kind::Input => INPUT,
            Kind::Tool => TOOL,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Kind::Usage => "usage",
            Kind::Refused => "refused",
            Kind::Input => "input",
            Kind::Tool => "tool",
        }
    }
}

// spec: gate-sdk/SPEC.md §Output contract — no conversion from a bare string exists, so every
// error site names its kind and the compiler finds the one that does not
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub kind: Kind,
    pub message: String,
    pub stdout: Option<String>,
}

impl Fault {
    fn of(kind: Kind, message: impl Into<String>) -> Self {
        Fault { kind, message: message.into(), stdout: None }
    }

    pub fn usage(message: impl Into<String>) -> Self {
        Fault::of(Kind::Usage, message)
    }

    pub fn refused(message: impl Into<String>) -> Self {
        Fault::of(Kind::Refused, message)
    }

    pub fn input(message: impl Into<String>) -> Self {
        Fault::of(Kind::Input, message)
    }

    pub fn tool(message: impl Into<String>) -> Self {
        Fault::of(Kind::Tool, message)
    }

    pub fn status(&self) -> i32 {
        self.kind.status()
    }

    pub fn prefixed(mut self, prefix: &str) -> Self {
        self.message = format!("{}: {}", prefix, self.message);
        self
    }

    pub fn with_stdout(mut self, line: impl Into<String>) -> Self {
        self.stdout = Some(line.into());
        self
    }

    // spec: gate-sdk/SPEC.md §Output contract — a configured file's read error splits on the
    // required file's lookup
    pub fn reading(path: impl AsRef<Path>, message: impl Into<String>) -> Self {
        Fault::of(if matches!(lookup(path.as_ref()), Lookup::Absent) { Kind::Refused } else { Kind::Input }, message)
    }
}

// spec: gate-sdk/SPEC.md §Output contract — a gate's exit side: its rule's status, or the fault
// reported on stderr behind the gate's name at the fault's own status
pub fn finish(name: &str, result: Result<i32, Fault>) -> i32 {
    result.unwrap_or_else(|e| {
        eprintln!("{}: {}", name, e);
        e.status()
    })
}

// spec: gate-sdk/SPEC.md §Output contract — a required configured file's lookup: `Unreached`
// carries the failure that left a file there unreached
#[derive(Debug)]
pub enum Lookup {
    Absent,
    Unreached(std::io::Error),
    File,
}

// spec: gate-sdk/SPEC.md §Output contract — a lookup failure saying the path names nothing:
// not-found, not-a-directory, a path under a regular file, or a name the host cannot hold
pub fn names_nothing(e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::NotFound || e.raw_os_error().is_some_and(|code| absent_code(cfg!(windows), code))
}

// spec: gate-sdk/SPEC.md §Output contract — `ErrorKind::NotADirectory` and `InvalidFilename` postdate
// the crate's rust-version, so the raw code is read: Windows' `ERROR_DIRECTORY` (267) and
// `ERROR_INVALID_NAME` (123), elsewhere `ENOTDIR`
fn absent_code(windows: bool, code: i32) -> bool {
    if windows {
        return matches!(code, 267 | 123);
    }
    #[cfg(unix)]
    let enotdir = code == libc::ENOTDIR;
    #[cfg(not(unix))]
    let enotdir = false;
    enotdir
}

// spec: gate-sdk/SPEC.md §Output contract — the required split's one lookup
pub fn lookup(path: &Path) -> Lookup {
    match std::fs::metadata(path) {
        Err(e) if names_nothing(&e) => Lookup::Absent,
        Err(e) => Lookup::Unreached(e),
        Ok(m) if !m.is_file() => Lookup::Absent,
        Ok(_) => Lookup::File,
    }
}

// spec: gate-sdk/SPEC.md §Output contract — the required split's verdict alone, for a reader that
// opens the file later
pub fn present(path: &Path, what: &str) -> Result<(), Fault> {
    match lookup(path) {
        Lookup::File => Ok(()),
        Lookup::Absent => Err(Fault::refused(format!("{} not found: {}", what, path.display()))),
        Lookup::Unreached(e) => Err(Fault::input(format!(
            "cannot reach the {} {} ({}) — the check could not run; treating as failure (not clean)",
            what,
            path.display(),
            e
        ))),
    }
}

// spec: gate-sdk/SPEC.md §Output contract — a configured file read whole: absent refused, unreached
// or unreadable input
pub fn read_configured(path: impl AsRef<Path>, what: &str) -> Result<String, Fault> {
    let p = path.as_ref();
    let unread = |e: std::io::Error| Fault::input(format!("cannot read the {} {}: {}", what, p.display(), e));
    match lookup(p) {
        Lookup::Absent => Err(Fault::refused(format!("no {} at {}", what, p.display()))),
        Lookup::Unreached(e) => Err(unread(e)),
        Lookup::File => std::fs::read_to_string(p).map_err(unread),
    }
}

// spec: gate-sdk/SPEC.md §Output contract — an optional configured file: nothing at the path
// contributes nothing, and anything there that is not a readable regular file is input, a path
// whose lookup fails other than as not-found among them
pub fn read_optional(path: &str, what: &str) -> Result<Option<String>, Fault> {
    let p = Path::new(path);
    match std::fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Fault::input(format!("cannot read the {} {}: {}", what, path, e))),
        Ok(_) => {}
    }
    if !p.is_file() {
        return Err(Fault::input(format!("{} is not a regular file: {}", what, path)));
    }
    std::fs::read_to_string(p)
        .map(Some)
        .map_err(|e| Fault::input(format!("cannot read the {} {}: {}", what, path, e)))
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

// spec: gate-sdk/SPEC.md §Output contract — the message is what a test and a relaying caller read
impl std::ops::Deref for Fault {
    type Target = str;
    fn deref(&self) -> &str {
        &self.message
    }
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the error document a `--json` arm prints where it
// refuses or fails itself
pub fn error_document(contract: &str, kind: Kind) -> String {
    format!("{{\"contract\":\"{}\",\"error\":\"{}\"}}\n", contract, kind.word())
}

// spec: gate-sdk/SPEC.md §Output contract — the unreached case a site's unit test drives: `None`
// from `behind` with a SKIP line only where no temp base exists or the account reads past
// permissions, a panic where a setup step fails; the unsealed paths run regardless
#[cfg(all(test, unix))]
pub mod sealed {
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    pub use crate::locked_file::Locked;

    const LISTABLE_TOP: &str = "listable";
    const LISTABLE_NEST: &str = "listable-nest";

    pub struct Sealed {
        root: PathBuf,
        sealed: bool,
    }

    impl Sealed {
        pub fn new(tag: &str) -> Self {
            let name = format!("sealed-{}-{}", tag, std::process::id());
            let (mut s, made) = match crate::proc::temp_base() {
                Ok(base) => (Sealed { root: base.join(name), sealed: false }, Ok(())),
                Err(e) => (Sealed { root: PathBuf::from("no-temp-base").join(name), sealed: false }, Err(format!("no temp base: {}", e))),
            };
            match made.and_then(|()| s.seal()) {
                Ok(()) => s.sealed = true,
                Err(why) => eprintln!("SKIP: {} — the unreached case of {} does not run", why, tag),
            }
            s
        }

        fn nest_sub(&self) -> PathBuf {
            crate::walk::child(&crate::walk::child(&self.root, LISTABLE_NEST), "s/subagents")
        }

        fn nest_top(&self) -> PathBuf {
            crate::walk::child(&crate::walk::child(&self.root, LISTABLE_NEST), "top.jsonl")
        }

        fn seal(&self) -> Result<(), String> {
            let setup = |what: &str, r: std::io::Result<()>| {
                r.unwrap_or_else(|e| panic!("{} failed: {} — a broken fixture setup fails, never a SKIP", what, e))
            };
            let _ = std::fs::remove_dir_all(&self.root);
            setup("creating the sealed directory", std::fs::create_dir_all(crate::walk::child(&self.root, "sealed")));
            setup("writing the plain file", std::fs::write(crate::walk::child(&self.root, "plain"), "x\n"));
            setup("writing the sealed file", std::fs::write(crate::walk::child(&self.root, "sealed/file"), "x\n"));
            let listable = [self.root.join(LISTABLE_TOP), self.nest_sub()];
            for d in &listable {
                setup("making the listable directories", std::fs::create_dir_all(d));
            }
            setup("writing the listable top file", std::fs::write(crate::walk::child(&self.root.join(LISTABLE_TOP), "a.jsonl"), "x\n"));
            setup("writing the listable nested file", std::fs::write(crate::walk::child(&self.nest_sub(), "a.jsonl"), "x\n"));
            setup("writing the reachable nest file", std::fs::write(self.nest_top(), "x\n"));
            for d in &listable {
                setup("making the directory listable only", std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o444)));
            }
            setup(
                "sealing the directory",
                std::fs::set_permissions(crate::walk::child(&self.root, "sealed"), std::fs::Permissions::from_mode(0o000)),
            );
            if std::fs::metadata(crate::walk::child(&self.root, "sealed/file")).is_ok()
                || std::fs::metadata(crate::walk::child(&self.root.join(LISTABLE_TOP), "a.jsonl")).is_ok()
            {
                return Err("this account reads past a directory's permissions, so no file is unreached".to_string());
            }
            Ok(())
        }

        pub fn behind(&self) -> Option<String> {
            self.sealed.then(|| crate::walk::child(&self.root, "sealed/file").display().to_string())
        }

        // spec: gate-sdk/SPEC.md §Output contract — a directory readable but not searchable
        pub fn listable_only(&self) -> Option<String> {
            self.sealed.then(|| crate::walk::child(&self.root, LISTABLE_TOP).display().to_string())
        }

        // spec: gate-sdk/SPEC.md §Output contract — a sessions dir whose `subagents` is readable but not searchable
        pub fn listable_only_nested(&self) -> Option<String> {
            self.sealed.then(|| crate::walk::child(&self.root, LISTABLE_NEST).display().to_string())
        }

        pub fn listable_nest_reachable(&self) -> String {
            self.nest_top().display().to_string()
        }

        pub fn absent(&self) -> String {
            crate::walk::child(&self.root, "gone").display().to_string()
        }

        pub fn plain(&self) -> String {
            crate::walk::child(&self.root, "plain").display().to_string()
        }

        pub fn under_plain(&self) -> String {
            crate::walk::child(&self.root, "plain/under").display().to_string()
        }

        pub fn root(&self) -> &std::path::Path {
            &self.root
        }
    }

    impl Drop for Sealed {
        fn drop(&mut self) {
            for d in [crate::walk::child(&self.root, "sealed"), self.root.join(LISTABLE_TOP), self.nest_sub()] {
                let _ = std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o755));
            }
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn each_kind_exits_its_side_of_the_cut() {
        assert_eq!(Fault::usage("x").status(), 2);
        assert_eq!(Fault::refused("x").status(), 2);
        assert_eq!(Fault::input("x").status(), 3);
        assert_eq!(Fault::tool("x").status(), 3);
        assert_eq!(Fault::tool("m").prefixed("--arm").message, "--arm: m");
    }

    #[test]
    fn a_configured_file_is_refused_absent_and_input_unreadable() {
        let dir = crate::scratch::temp(format!("exit-configured-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        let bad = dir.join("bad.txt");
        std::fs::write(&bad, [0xffu8, 0xfe]).expect("cannot write the scratch file");
        assert_eq!(read_configured(dir.join("gone.txt"), "list").unwrap_err().kind, Kind::Refused);
        assert_eq!(read_configured(&dir, "list").unwrap_err().kind, Kind::Refused);
        assert_eq!(read_configured(&bad, "list").unwrap_err().kind, Kind::Input);
        assert_eq!(Fault::reading(dir.join("gone.txt"), "m").kind, Kind::Refused);
        assert_eq!(Fault::reading(&bad, "m").kind, Kind::Input);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_required_file_under_a_regular_file_is_absent_and_one_unreached_is_input() {
        let s = sealed::Sealed::new("exit-lookup");
        let under = Path::new(&s.under_plain()).to_path_buf();
        assert_eq!(read_configured(&under, "list").unwrap_err().kind, Kind::Refused);
        assert_eq!(Fault::reading(&under, "m").kind, Kind::Refused);
        if let Some(behind) = s.behind() {
            let behind = Path::new(&behind);
            assert_eq!(read_configured(behind, "list").unwrap_err().kind, Kind::Input);
            assert_eq!(Fault::reading(behind, "m").kind, Kind::Input);
            assert_eq!(present(behind, "list").unwrap_err().kind, Kind::Input);
        }
        assert_eq!(present(&under, "list").unwrap_err().kind, Kind::Refused);
        assert_eq!(present(Path::new(&s.absent()), "list").unwrap_err().kind, Kind::Refused);
        assert!(present(Path::new(&s.plain()), "list").is_ok());
    }

    // spec: gate-sdk/SPEC.md §Output contract — Windows' codes, driven on every host: a name it cannot
    // hold is absent, and a denied, shared or over-long path is unreached
    #[test]
    fn a_name_windows_cannot_hold_names_nothing() {
        assert!(absent_code(true, 267), "a path under a regular file");
        assert!(absent_code(true, 123), "a name holding a wildcard");
        for (code, what) in [(5, "denied"), (32, "shared"), (206, "over-long"), (1921, "a link loop")] {
            assert!(!absent_code(true, code), "{}", what);
        }
        assert!(!absent_code(false, 123) && !absent_code(false, 267), "Windows' codes read on another host");
    }

    // spec: gate-sdk/SPEC.md §Output contract — the host's own lookup of a name it cannot hold
    #[cfg(windows)]
    #[test]
    fn a_wildcard_name_is_a_refused_absent_file() {
        assert!(matches!(lookup(Path::new("gate?.list")), Lookup::Absent));
        assert_eq!(read_configured("gate?.list", "list").unwrap_err().kind, Kind::Refused);
    }

    #[test]
    fn an_optional_file_is_absent_only_when_not_found() {
        let dir = crate::scratch::temp(format!("exit-optional-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        let list = dir.join("list.txt");
        std::fs::write(&list, "term\n").expect("cannot write the scratch file");
        let gone = crate::walk::child(&dir, "gone.txt").display().to_string();
        assert_eq!(read_optional(&gone, "list").unwrap(), None);
        assert_eq!(read_optional(&list.display().to_string(), "list").unwrap().as_deref(), Some("term\n"));
        assert_eq!(read_optional(&dir.display().to_string(), "list").unwrap_err().kind, Kind::Input);
        assert_eq!(read_optional("list\0.txt", "list").unwrap_err().kind, Kind::Input);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_error_document_names_the_kind() {
        assert_eq!(error_document("1.1.0", Kind::Input), "{\"contract\":\"1.1.0\",\"error\":\"input\"}\n");
    }

    // spec: gate-sdk/SPEC.md §Output contract — the literal-status roster: the statuses a gate or
    // an `Arm::Run` arm returns are integers no type holds, so this is the worklist for them
    fn literal_status(line: &str) -> bool {
        let t = line.trim();
        if t.starts_with("//") {
            return false;
        }
        let code = t.split("//").next().unwrap_or("").trim_end();
        ["return 2;", "return 3;", "exit(2)", "exit(3)", "Some(2)", "Some(3)"].iter().any(|s| code.contains(s))
            || code == "2"
            || code == "3"
            || code.ends_with("=> 2,")
            || code.ends_with("=> 3,")
            || code.ends_with("=> 2")
            || code.ends_with("=> 3")
    }

    #[test]
    fn the_literal_detector_reads_code_only() {
        assert!(literal_status("        return 2;"));
        assert!(literal_status("            2"));
        assert!(literal_status("        Err(_) => 3,"));
        assert!(!literal_status("        return exit::INPUT;"));
        assert!(!literal_status("    // return 2;"));
        assert!(!literal_status("        x.len() == 2"));
    }

    #[test]
    fn no_shipped_module_spells_a_literal_status_outside_this_one() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = crate::walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules");
        assert!(!files.is_empty(), "no module found to scan");
        let root = std::fs::read_to_string(src.join("main.rs")).expect("cannot read main.rs");
        // spec: gate-sdk/SPEC.md §Fail-closed contract — test scope dropped by derivation, as the
        // spawn-funnel test drops it
        let test_only: Vec<String> = root
            .lines()
            .collect::<Vec<&str>>()
            .windows(2)
            .filter(|w| w[0].trim() == "#[cfg(test)]")
            .filter_map(|w| w[1].trim().strip_prefix("mod ").and_then(|m| m.strip_suffix(';')).map(|m| format!("{}.rs", m)))
            .collect();
        let mut offenders: Vec<String> = Vec::new();
        for f in &files {
            let leaf = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if leaf == "exit.rs" || test_only.contains(&leaf) {
                continue;
            }
            let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            let shipped = crate::proc::tests::shipped_scope(&text);
            for line in shipped.lines() {
                if literal_status(line) && !line.contains("status-literal-exempt:") {
                    offenders.push(format!("{}: {}", f.display(), line.trim()));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "a shipped module spells a status 2 or 3 as a literal ({} sites): {:#?} — return the \
             cut's named status from native/src/exit.rs (gate-sdk/SPEC.md §Output contract), or \
             mark a literal that is no status with a `status-literal-exempt:` cause on its line",
            offenders.len(),
            offenders
        );
    }
}
