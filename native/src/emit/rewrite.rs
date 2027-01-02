// spec: guard-kit/SPEC.md §rewrite — the fixed-text replacement arm: its effect is its command line,
// it spawns no program, and it prints every span it changed.
// spec: gate-sdk/SPEC.md §The non-gate arm — a table member and `Arm::Run`: it resolves
// `LIFECYCLE_KIT_STATE_FILE`, and its contract is the 0/1/2/3 split an emitting arm collapses.
use crate::ere::Ere;
use crate::exit::{self, Fault};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const KNOBS: &[&str] = &["LIFECYCLE_KIT_STATE_FILE"];

const NAME: &str = "rewrite";
const USAGE: &str = "usage: --rewrite [--regex] [--expect <n>] [--] <find> <replace> <file>…";

struct Opts {
    regex: bool,
    expect: Option<usize>,
    find: String,
    replace: String,
    files: Vec<String>,
}

// spec: guard-kit/SPEC.md §rewrite — options may sit anywhere before `--`, an unrecognized
// `-`-prefixed argument there is a refusal, and `--` keeps a `<find>` beginning with `-` reachable.
fn parse(args: &[String]) -> Result<Opts, String> {
    let mut regex = false;
    let mut expect: Option<usize> = None;
    let mut positional: Vec<String> = Vec::new();
    let mut options = true;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if options && a.starts_with('-') {
            match a.as_str() {
                "--" => options = false,
                "--regex" => regex = true,
                "--expect" => {
                    let n = it
                        .next()
                        .and_then(|v| v.parse::<usize>().ok())
                        .ok_or_else(|| format!("--expect takes a non-negative count\n{}", USAGE))?;
                    expect = Some(n);
                }
                _ => return Err(format!("unrecognized option: {}\n{}", a, USAGE)),
            }
            continue;
        }
        positional.push(a.clone());
    }
    if positional.len() < 3 {
        return Err(USAGE.to_string());
    }
    let files = positional.split_off(2);
    let replace = positional.pop().unwrap_or_default();
    let find = positional.pop().unwrap_or_default();
    Ok(Opts {
        regex,
        expect,
        find,
        replace,
        files,
    })
}

// spec: guard-kit/SPEC.md §rewrite — exactly three escapes, read left to right; any other
// backslash is literal.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.peek() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            _ => {
                out.push('\\');
                continue;
            }
        }
        chars.next();
    }
    out
}

enum Matcher {
    Literal(Vec<u8>),
    Regex(Ere),
}

impl Matcher {
    fn spans(&self, content: &str) -> Vec<(usize, usize)> {
        match self {
            Matcher::Literal(needle) => literal_spans(content.as_bytes(), needle),
            Matcher::Regex(ere) => regex_spans(content, ere),
        }
    }
}

fn literal_spans(hay: &[u8], needle: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos + needle.len() <= hay.len() {
        match hay[pos..].windows(needle.len()).position(|w| w == needle) {
            Some(k) => {
                out.push((pos + k, pos + k + needle.len()));
                pos += k + needle.len();
            }
            None => break,
        }
    }
    out
}

// spec: guard-kit/SPEC.md §rewrite — line-scoped: a trailing newline ends the last line and opens
// none, and an empty match advances one byte.
fn regex_spans(content: &str, ere: &Ere) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let bytes = content.as_bytes();
    let mut line_start = 0;
    while line_start < bytes.len() {
        let line_end = bytes[line_start..]
            .iter()
            .position(|&b| b == b'\n')
            .map(|k| line_start + k)
            .unwrap_or(bytes.len());
        let line = &content[line_start..line_end];
        out.extend(ere.find_all(line).into_iter().map(|(s, e)| (line_start + s, line_start + e)));
        line_start = line_end + 1;
    }
    out
}

struct Change {
    line: usize,
    before: Vec<String>,
    after: Vec<String>,
}

// spec: guard-kit/SPEC.md §rewrite — a span's report covers the whole lines it touched, before and
// as the file will read.
fn apply(orig: &[u8], spans: &[(usize, usize)], replace: &[u8]) -> (Vec<u8>, Vec<Change>) {
    let mut new = Vec::with_capacity(orig.len());
    let mut placed: Vec<(usize, usize)> = Vec::new();
    let mut last = 0;
    for &(s, e) in spans {
        new.extend_from_slice(&orig[last..s]);
        let ns = new.len();
        new.extend_from_slice(replace);
        placed.push((ns, new.len()));
        last = e;
    }
    new.extend_from_slice(&orig[last..]);
    let changes = spans
        .iter()
        .zip(placed.iter())
        .map(|(&(s, e), &(ns, ne))| {
            let orig_whole_end = e > s && orig[e - 1] == b'\n';
            // spec: guard-kit/SPEC.md §rewrite — a span that deleted whole lines leaves no `+` line,
            // and a replacement ending mid-line reports the line it now runs into
            let new_whole_end = orig_whole_end
                && match replace.last() {
                    None => s == line_start(orig, s),
                    Some(&b) => b == b'\n',
                };
            Change {
                line: 1 + orig[..s].iter().filter(|&&b| b == b'\n').count(),
                before: lines(&orig[line_start(orig, s)..region_end(orig, e, orig_whole_end)]),
                after: lines(&new[line_start(&new, ns)..region_end(&new, ne, new_whole_end)]),
            }
        })
        .collect();
    (new, changes)
}

fn line_start(buf: &[u8], at: usize) -> usize {
    buf[..at].iter().rposition(|&b| b == b'\n').map(|k| k + 1).unwrap_or(0)
}

fn region_end(buf: &[u8], at: usize, whole: bool) -> usize {
    if whole {
        return at;
    }
    buf[at..]
        .iter()
        .position(|&b| b == b'\n')
        .map(|k| at + k + 1)
        .unwrap_or(buf.len())
}

fn lines(region: &[u8]) -> Vec<String> {
    if region.is_empty() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(region);
    let body = text.strip_suffix('\n').unwrap_or(&text);
    body.split('\n').map(str::to_string).collect()
}

fn text_ok(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

fn has_git_component(p: &Path) -> bool {
    p.components().any(|c| c.as_os_str() == ".git")
}

struct Planned {
    shown: String,
    target: PathBuf,
    new: Option<Vec<u8>>,
    changes: Vec<Change>,
}

// spec: guard-kit/SPEC.md §rewrite — the operand refusals, in argument order, every one before the
// first write.
fn check_operand(
    op: &str,
    root: &Path,
    is_state: &dyn Fn(&str) -> Result<bool, String>,
    seen: &[Planned],
) -> Result<(PathBuf, Vec<u8>), Fault> {
    let path = Path::new(op);
    let meta = std::fs::symlink_metadata(path).map_err(|_| Fault::refused(format!("no such file: {}", op)))?;
    if meta.file_type().is_symlink() {
        return Err(Fault::refused(format!("refusing {} — a symlink", op)));
    }
    if !meta.is_file() {
        return Err(Fault::refused(format!("refusing {} — not a regular file", op)));
    }
    if has_git_component(path) {
        return Err(Fault::refused(format!("refusing {} — a path through .git", op)));
    }
    let target =
        crate::walk::canonical_path(path).ok_or_else(|| Fault::input(format!("cannot resolve {}", op)))?;
    let Ok(below) = target.strip_prefix(root) else {
        return Err(Fault::refused(format!(
            "refusing {} — outside the working directory {}",
            op,
            crate::walk::escaped_os(root.as_os_str())
        )));
    };
    if has_git_component(below) {
        return Err(Fault::refused(format!("refusing {} — resolves through .git", op)));
    }
    match is_state(op) {
        Ok(false) => {}
        Ok(true) => {
            return Err(Fault::refused(format!(
                "refusing {} — the lifecycle state file, written only by the --enter-stage arm",
                op
            )))
        }
        Err(e) => {
            return Err(Fault::refused(format!(
                "refusing {} — cannot tell whether it is the lifecycle state file: {}",
                op, e
            )))
        }
    }
    if seen.iter().any(|p| p.target == target) {
        return Err(Fault::usage(format!("refusing {} — names a file already listed", op)));
    }
    let content = std::fs::read(path).map_err(|e| Fault::input(format!("cannot read {}: {}", op, e)))?;
    if !text_ok(&content) {
        return Err(Fault::input(format!("refusing {} — not UTF-8 text, or carries a NUL byte", op)));
    }
    Ok((target, content))
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the write a rewriting arm makes: an existing regular
// file its mode lets be written is replaced whole through its resolved path, anything else at the
// path, or nothing, is written in place
pub fn write_over(path: impl AsRef<Path>, content: &[u8]) -> Result<(), String> {
    let named = crate::marker::target(path)?;
    match crate::walk::canonical_path(&named).filter(|at| at.is_file()) {
        Some(at) => {
            opens(&at).map_err(|e| e.to_string())?;
            crate::install::rewrite_atomically(&at, content)
        }
        None => std::fs::write(&named, content).map_err(|e| e.to_string()),
    }
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the same write where the file's directory may be
// absent too: the path is judged before the directory is made, so a refusal makes nothing
pub fn write_over_made(path: impl AsRef<Path>, content: &[u8]) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(dir) = crate::marker::target(path)?.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    write_over(path, content)
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — whether a file's mode lets it be written, asked of
// the file, since the rename that replaces it asks its directory alone
fn opens(at: &Path) -> std::io::Result<()> {
    std::fs::OpenOptions::new().write(true).open(at).map(|_| ())
}

pub fn writable(path: impl AsRef<Path>) -> std::io::Result<()> {
    opens(&crate::marker::target(path).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?)
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — an act over several files asks this of them all
// before its first write, so one its mode denies or whose link is refused leaves the others as they
// were; an absent one is the act's to create
pub fn writable_all<P: AsRef<Path>>(paths: impl IntoIterator<Item = P>) -> Result<(), Fault> {
    for p in paths {
        let p = p.as_ref();
        match writable(p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(Fault::tool(format!("cannot write {}: {} — nothing written", p.display(), e)))
            }
            _ => {}
        }
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the write of an act over several files
pub fn write_all<P: AsRef<Path>, C: AsRef<[u8]>>(planned: &[(P, C)]) -> Result<(), Fault> {
    writable_all(planned.iter().map(|(p, _)| p))?;
    for (p, content) in planned {
        write_over(p, content.as_ref()).map_err(|e| Fault::tool(format!("cannot write {}: {}", p.as_ref().display(), e)))?;
    }
    Ok(())
}

fn execute(
    args: &[String],
    root: &Path,
    is_state: &dyn Fn(&str) -> Result<bool, String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let mut refuse = |status: i32, m: &str| {
        let _ = writeln!(err, "{}: {}", NAME, m);
        status
    };
    let opts = match parse(args) {
        Ok(o) => o,
        Err(e) => return refuse(exit::USAGE, &e),
    };
    let replace = unescape(&opts.replace);
    let matcher = if opts.regex {
        match Ere::compile(&opts.find) {
            Ok(e) => Matcher::Regex(e),
            Err(e) => return refuse(exit::USAGE, &format!("cannot compile /{}/: {}", opts.find, e)),
        }
    } else {
        let find = unescape(&opts.find);
        if find.is_empty() {
            return refuse(exit::USAGE, &format!("an empty <find> matches everywhere\n{}", USAGE));
        }
        Matcher::Literal(find.into_bytes())
    };
    let mut planned: Vec<Planned> = Vec::new();
    for op in &opts.files {
        let (target, content) = match check_operand(op, root, is_state, &planned) {
            Ok(v) => v,
            Err(e) => return refuse(e.status(), &e),
        };
        let text = String::from_utf8_lossy(&content).into_owned();
        let spans = matcher.spans(&text);
        let (new, changes) = if spans.is_empty() {
            (None, Vec::new())
        } else {
            let (new, changes) = apply(&content, &spans, replace.as_bytes());
            if !text_ok(&new) {
                return refuse(
                    exit::REFUSED,
                    &format!("refusing {} — the rewrite would leave it not UTF-8 (a match split a character)", op),
                );
            }
            (Some(new), changes)
        };
        planned.push(Planned {
            shown: op.clone(),
            target,
            new,
            changes,
        });
    }
    let total: usize = planned.iter().map(|p| p.changes.len()).sum();
    let touched = planned.iter().filter(|p| p.new.is_some()).count();
    let files = planned.len();
    if let Some(n) = opts.expect {
        if n != total {
            let _ = writeln!(
                out,
                "{}: {} replacement(s) matched in {} of {} file(s), but --expect {} — nothing written",
                NAME, total, touched, files, n
            );
            return 1;
        }
    }
    if total == 0 {
        for p in &planned {
            let _ = writeln!(out, "{}: no match", p.shown);
        }
        let _ = writeln!(out, "{}: 0 replacement(s) in 0 of {} file(s) — nothing written", NAME, files);
        return 1;
    }
    if let Err(e) = writable_all(planned.iter().filter(|p| p.new.is_some()).map(|p| &p.shown)) {
        return refuse(e.status(), &e);
    }
    let mut replaced: Vec<&str> = Vec::new();
    for p in &planned {
        let Some(new) = &p.new else {
            let _ = writeln!(out, "{}: no match", p.shown);
            continue;
        };
        if let Err(e) = write_over(&p.target, new) {
            let done = if replaced.is_empty() {
                "none".to_string()
            } else {
                replaced.join(", ")
            };
            return refuse(exit::TOOL, &format!("cannot write {}: {} — files already replaced: {}", p.shown, e, done));
        }
        replaced.push(&p.shown);
        for c in &p.changes {
            let _ = writeln!(out, "{}:{}:", p.shown, c.line);
            for l in &c.before {
                let _ = writeln!(out, "-{}", l);
            }
            for l in &c.after {
                let _ = writeln!(out, "+{}", l);
            }
        }
    }
    let _ = writeln!(out, "{}: {} replacement(s) in {} of {} file(s)", NAME, total, touched, files);
    0
}

pub fn run(args: &[String]) -> i32 {
    let root = match crate::walk::canonical_path(".") {
        Some(r) => r,
        None => {
            eprintln!("{}: cannot resolve the working directory", NAME);
            return exit::TOOL;
        }
    };
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    execute(
        args,
        &root,
        &crate::hook::workflow_state::is_state_file,
        &mut stdout.lock(),
        &mut stderr.lock(),
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The crate's crosser — `canonical` is the producer's answer as `run`
    // hands it to `execute`, compared only against the operands' own canonical answers; `root` is
    // its stripped spelling, the one the seeds are composed from
    struct Sandbox {
        canonical: PathBuf,
        root: String,
        _dir: crate::scratch::Scratch,
    }

    impl Sandbox {
        fn new(tag: &str) -> Sandbox {
            let dir = crate::scratch::temp(format!("cw-rewrite-{}-{}", tag, std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("cannot create the sandbox");
            let canonical = crate::walk::canonical_path(&dir).expect("the sandbox must resolve");
            let root = crate::walk::normalize_abs(&canonical.display().to_string());
            Sandbox { canonical, root, _dir: dir }
        }
        fn file(&self, name: &str, body: &[u8]) -> String {
            let p = crate::walk::child(std::path::Path::new(&self.root), name).display().to_string();
            std::fs::write(&p, body).expect("cannot seed a sandbox file");
            p
        }
        fn run(&self, args: &[&str]) -> (i32, String, String) {
            let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let never = |_: &str| Ok(false);
            let rc = execute(&argv, &self.canonical, &never, &mut out, &mut err);
            (
                rc,
                String::from_utf8_lossy(&out).into_owned(),
                String::from_utf8_lossy(&err).into_owned(),
            )
        }
    }

    fn read(p: impl AsRef<Path>) -> Vec<u8> {
        std::fs::read(p).expect("cannot read a sandbox file")
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a file is replaced and not truncated, so a
    // second name for the old one keeps its bytes; an absent path is created, and no sibling is left
    #[test]
    fn a_write_over_replaces_the_file_and_leaves_no_temporary() {
        let _g = crate::knobenv::lock();
        let sb = Sandbox::new("write-over");
        let f = sb.file("a.md", b"old\n");
        let second = crate::walk::child(std::path::Path::new(&sb.root), "b.md").display().to_string();
        std::fs::hard_link(&f, &second).expect("cannot link in the sandbox");
        write_over(&f, b"new\n").expect("written");
        assert_eq!(read(&f), b"new\n");
        assert_eq!(read(&second), b"old\n", "the old file was truncated in place");
        let fresh = crate::walk::child(std::path::Path::new(&sb.root), "c.md").display().to_string();
        write_over(&fresh, b"made\n").expect("created");
        assert_eq!(read(&fresh), b"made\n");
        let left = crate::walk::find_files(std::path::Path::new(&sb.root), &["tmp"]).expect("listed");
        assert!(left.is_empty(), "{:?}", left);
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a file the test account cannot write, `None`
    // where it writes past the mode, the reason on a SKIP line; the mode returns on drop
    pub(crate) struct Denied {
        path: String,
        before: std::fs::Permissions,
    }

    impl Denied {
        pub(crate) fn new(path: &str, case: &str) -> Option<Denied> {
            let before = std::fs::metadata(path).expect("cannot stat the file to deny").permissions();
            let mut denied = before.clone();
            denied.set_readonly(true);
            std::fs::set_permissions(path, denied).expect("cannot deny the file");
            let held = Denied { path: path.to_string(), before };
            if std::fs::OpenOptions::new().write(true).open(path).is_ok() {
                eprintln!("SKIP: this account writes past a file's mode, so no file is denied: the case of {} does not run", case);
                return None;
            }
            Some(held)
        }
    }

    impl Drop for Denied {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.path, self.before.clone());
        }
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a rename asks the directory and not the file, so
    // the refusal is the write's own
    #[test]
    fn a_write_over_refuses_a_file_its_mode_denies() {
        let _g = crate::knobenv::lock();
        let sb = Sandbox::new("denied");
        let f = sb.file("a.md", b"old\n");
        let Some(held) = Denied::new(&f, "a_write_over_refuses_a_file_its_mode_denies") else { return };
        write_over(&f, b"new\n").expect_err("a denied file was replaced");
        assert_eq!(read(&f), b"old\n");
        drop(held);
        write_over(&f, b"new\n").expect("the same file is written once its mode allows it");
        assert_eq!(read(&f), b"new\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_write_over_keeps_the_mode_and_a_link() {
        use std::os::unix::fs::PermissionsExt;
        let _g = crate::knobenv::lock();
        let sb = Sandbox::new("kept");
        std::fs::create_dir(sb.canonical.join(".git")).expect("the repository");
        let f = sb.file("a.md", b"old\n");
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o640)).expect("the mode");
        let link = crate::walk::child(Path::new(&sb.root), "link.md");
        std::os::unix::fs::symlink("a.md", &link).expect("the link");
        write_over(&link, b"new\n").expect("written");
        assert_eq!(std::fs::read_link(&link).expect("the link was replaced"), Path::new("a.md"));
        assert_eq!(read(&f), b"new\n");
        assert_eq!(std::fs::metadata(&f).expect("stat").permissions().mode() & 0o777, 0o640);
    }

    #[cfg(unix)]
    struct Split {
        repo: PathBuf,
        outside: PathBuf,
        _sb: Sandbox,
    }

    #[cfg(unix)]
    impl Split {
        fn new(tag: &str) -> Split {
            let sb = Sandbox::new(tag);
            let (repo, outside) = (sb.canonical.join("repo"), sb.canonical.join("outside"));
            std::fs::create_dir_all(repo.join(".git")).expect("the repository");
            std::fs::create_dir(&outside).expect("the outside directory");
            for d in [&repo, &outside] {
                std::fs::write(d.join("a.md"), b"old\n").expect("seeded");
            }
            Split { repo, outside, _sb: sb }
        }
        fn link(&self, to: impl AsRef<Path>, name: &str) -> PathBuf {
            let at = self.repo.join(name);
            std::os::unix::fs::symlink(to, &at).expect("the link");
            at
        }
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a file link out of the repository, a linked
    // directory out of it and a dangling link are refused by name with the way out, the outside file
    // kept and nothing made
    #[cfg(unix)]
    #[test]
    fn a_write_over_refuses_a_link_that_leads_out_or_nowhere() {
        let _g = crate::knobenv::lock();
        let s = Split::new("led-out");
        let file = s.link("../outside/a.md", "file.md");
        let dir = s.link("../outside", "dir");
        let gone = s.link("gone.md", "gone-link.md");
        let out = s.outside.display().to_string();
        for (at, named, leads) in [
            (file.clone(), &file, format!("leads to {}/a.md, outside the repository", out)),
            (dir.join("a.md"), &dir, format!("leads to {}, outside the repository", out)),
            (dir.join("new/b.md"), &dir, format!("leads to {}, outside the repository", out)),
            (s.repo.join("dir/../a.md"), &dir, format!("leads to {}, outside the repository", out)),
            (gone.clone(), &gone, "a link to gone.md that resolves to no file".to_string()),
        ] {
            let asked = writable(&at).expect_err("asked").to_string();
            let err = write_over(&at, b"new\n").expect_err("written through the link");
            assert_eq!(asked, err);
            assert!(err.contains(&named.display().to_string()) && err.contains(&leads), "{}", err);
            assert!(err.contains("name the real path in the knob"), "{}", err);
            assert_eq!(read(s.outside.join("a.md")), b"old\n");
        }
        assert!(!s.repo.join("gone.md").exists(), "the dangling link's file was made");
        assert!(!s.outside.join("new").exists());
        write_over_made(dir.join("new/b.md"), b"new\n").expect_err("made behind the link");
        assert!(!s.outside.join("new").exists(), "a refused write made its directory");
        write_over_made(s.repo.join("new/b.md"), b"new\n").expect("made with its directory");
        assert_eq!(read(s.repo.join("new/b.md")), b"new\n");
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — a link is bounded by the repository holding the link, so
    // one behind it never counts as the holder
    #[cfg(unix)]
    fn refused_into_the_other_repository(tag: &str, mark: impl FnOnce(&Path)) {
        let _g = crate::knobenv::lock();
        let s = Split::new(tag);
        let dir = s.link("../outside", "dir");
        let other = s.outside.join("other");
        std::fs::create_dir(&other).expect("the other directory");
        mark(&other.join(".git"));
        std::fs::write(other.join("a.md"), b"old\n").expect("seeded");
        let err = write_over(dir.join("other/a.md"), b"new\n").expect_err("written into the other repository");
        assert!(err.contains(&format!("the link {} leads to {}, outside the repository", dir.display(), s.outside.display())), "{}", err);
        assert_eq!(read(other.join("a.md")), b"old\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_git_directory_behind_a_link_out_does_not_hold_the_link() {
        refused_into_the_other_repository("git-dir", |git| std::fs::create_dir(git).expect("the `.git` directory"));
    }

    #[cfg(unix)]
    #[test]
    fn a_git_file_behind_a_link_out_does_not_hold_the_link() {
        refused_into_the_other_repository("git-file", |git| std::fs::write(git, b"gitdir: ../elsewhere\n").expect("the `.git` file"));
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — of a chain the link whose own hop leads out is named, and
    // the way out is worded for a directory too
    #[cfg(unix)]
    #[test]
    fn a_chain_of_links_names_the_one_that_leads_out() {
        let _g = crate::knobenv::lock();
        let s = Split::new("chain");
        std::fs::create_dir(s.repo.join("sub")).expect("the directory");
        s.link("sub", "in");
        let out = s.link("../../outside", "sub/out");
        s.link("in/out", "both");
        s.link("b.md", "first.md");
        let leaf = s.link("../outside/a.md", "b.md");
        for (at, named) in [("in/out/a.md", &out), ("both/a.md", &out), ("first.md", &leaf)] {
            let err = write_over(s.repo.join(at), b"new\n").expect_err("written through the chain");
            assert!(err.contains(&format!("the link {} leads to {}", named.display(), s.outside.display())), "{}: {}", at, err);
            assert!(err.contains("the real file or directory in the link's place"), "{}", err);
        }
        assert_eq!(read(s.outside.join("a.md")), b"old\n");
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — a chain that leads out and back in is refused at the link
    // that leaves, and a loop at the bound
    #[cfg(unix)]
    #[test]
    fn a_chain_that_comes_back_and_a_loop_are_refused() {
        let _g = crate::knobenv::lock();
        let s = Split::new("back");
        std::fs::create_dir(s.repo.join("sub")).expect("the directory");
        let out = s.link("../../outside", "sub/out");
        std::os::unix::fs::symlink(&s.repo, s.outside.join("back")).expect("the link back");
        let err = write_over(out.join("back/a.md"), b"new\n").expect_err("out and back");
        assert!(err.contains(&format!("the link {} leads to", out.display())), "{}", err);
        s.link("loop-b", "loop-a");
        s.link("loop-a", "loop-b");
        let err = write_over(s.repo.join("loop-a/a.md"), b"new\n").expect_err("a loop");
        assert!(err.contains("links on the way"), "{}", err);
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — a linked directory no repository holds is followed, and the
    // repository it leads to holds its own links
    #[cfg(unix)]
    #[test]
    fn a_link_kept_inside_works_through_a_link_to_the_root() {
        let _g = crate::knobenv::lock();
        let s = Split::new("reached-in");
        let proj = s.repo.with_file_name("proj");
        std::os::unix::fs::symlink(&s.repo, &proj).expect("the link to the root");
        s.link("a.md", "named.md");
        write_over(proj.join("named.md"), b"new\n").expect("a link inside the repository");
        assert_eq!(read(s.repo.join("a.md")), b"new\n");
        assert!(std::fs::symlink_metadata(s.repo.join("named.md")).expect("stat").file_type().is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_is_refused_through_a_link_to_the_root() {
        let _g = crate::knobenv::lock();
        let s = Split::new("reached-out");
        let proj = s.repo.with_file_name("proj");
        std::os::unix::fs::symlink(&s.repo, &proj).expect("the link to the root");
        s.link("../outside", "out");
        let err = write_over(proj.join("out/a.md"), b"new\n").expect_err("written through the link out");
        assert!(err.contains(&format!("the link {} leads to", crate::walk::child(&s.repo, "out").display())), "{}", err);
        assert_eq!(read(s.outside.join("a.md")), b"old\n");
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the refused link is listed last, so a write made
    // in order would already have replaced the first
    #[cfg(unix)]
    #[test]
    fn an_act_over_two_files_refuses_a_link_before_its_first_write() {
        let _g = crate::knobenv::lock();
        let s = Split::new("act");
        let first = s.repo.join("a.md");
        for (to, name) in [("../outside/a.md", "file.md"), ("gone.md", "gone-link.md")] {
            let link = s.link(to, name);
            let err = write_all(&[(&first, b"new\n"), (&link, b"new\n")]).expect_err("the act wrote");
            assert!(err.message.contains("nothing written"), "{}", err.message);
            assert_eq!(read(&first), b"old\n");
        }
        assert_eq!(read(s.outside.join("a.md")), b"old\n");
        assert!(!s.repo.join("gone.md").exists());
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a path spelled outside the repository without a
    // link is written, by `..` or absolute, into another repository or into none, which takes no link
    #[cfg(unix)]
    #[test]
    fn a_path_spelled_outside_without_a_link_is_written() {
        let _g = crate::knobenv::lock();
        let s = Split::new("spelled-out");
        write_over(s.repo.join("../outside/a.md"), b"new\n").expect("a `..` path into no repository");
        assert_eq!(read(s.outside.join("a.md")), b"new\n");
        write_over(s.repo.join("../outside/b.md"), b"made\n").expect("a new file there");
        std::fs::create_dir(s.outside.join(".git")).expect("another repository");
        write_over(s.outside.join("a.md"), b"newer\n").expect("an absolute path into another repository");
        assert_eq!(read(s.outside.join("a.md")), b"newer\n");
        std::fs::remove_dir(s.outside.join(".git")).expect("no repository again");
        let link = s.outside.join("link.md");
        std::os::unix::fs::symlink("a.md", &link).expect("the link");
        let err = write_over(&link, b"new\n").expect_err("a link where no repository holds it");
        assert!(err.contains("no repository holds the link"), "{}", err);
        assert_eq!(read(s.outside.join("a.md")), b"newer\n");
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — a designated root that is a link is judged by the
    // repository it resolves into, which still holds a link of its own
    #[cfg(unix)]
    #[test]
    fn a_state_file_under_a_linked_designated_root_is_written() {
        let env = crate::knobenv::lock();
        let s = Split::new("designated");
        let root = s.link("../outside", "state");
        std::fs::create_dir(s.outside.join(".git")).expect("the state repository");
        let state = root.join("a.md");
        write_over(&state, b"new\n").expect_err("with no designation the link leads out");
        env.set("GATE_SDK_PROJECT", &root.display().to_string());
        write_over(&state, b"new\n").expect("the designated state file");
        assert_eq!(read(s.outside.join("a.md")), b"new\n");
        std::os::unix::fs::symlink(s.repo.join("a.md"), s.outside.join("out.md")).expect("the link out");
        let err = write_over(root.join("out.md"), b"new\n").expect_err("a link out of the state repository");
        assert!(err.contains("outside the repository"), "{}", err);
        let err = write_over(root.join("../dir.md"), b"new\n");
        assert!(err.is_err(), "a path climbing out of the designated root was judged by it");
        assert_eq!(read(s.repo.join("a.md")), b"old\n");
    }

    // spec: guard-kit/SPEC.md §rewrite — the denied file is listed last, so a write made in operand
    // order would already have replaced the first; a file with no match is not asked
    #[test]
    fn a_denied_operand_is_refused_before_any_write() {
        let sb = Sandbox::new("denied-operand");
        let (f, g) = (sb.file("a.md", b"x\n"), sb.file("b.md", b"x\n"));
        let Some(held) = Denied::new(&g, "a_denied_operand_is_refused_before_any_write") else { return };
        let (rc, out, err) = sb.run(&["x", "y", &f, &g]);
        assert_eq!((rc, out.as_str()), (exit::TOOL, ""), "{}", err);
        assert!(err.contains(&format!("cannot write {}: ", g)) && err.contains("nothing written"), "{}", err);
        assert_eq!((read(&f), read(&g)), (b"x\n".to_vec(), b"x\n".to_vec()));
        drop(held);
        std::fs::write(&g, b"none\n").expect("reseeded");
        let _held = Denied::new(&g, "a_denied_operand_is_refused_before_any_write");
        let (rc, _, err) = sb.run(&["x", "y", &f, &g]);
        assert_eq!(rc, 0, "{}", err);
        assert_eq!(read(&f), b"y\n");
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — an arm rewrites an existing file through
    // `write_over`, so each other write in the crate's shipped source is declared here with what it
    // writes; installer/SPEC.md governs the verbs under `installer/`
    #[test]
    fn an_arm_writes_past_the_one_rewrite_only_where_declared() {
        let _knobs = crate::knobenv::lock();
        let declared = [
            ("adopt.rs", 2, "a plan asked before it is staged"),
            ("doctrine.rs", 3, "the installer's verbs, which take the unasked writers"),
            ("emit/agents_md_smoke.rs", 3, "a scratch tree"),
            ("emit/capture_drain.rs", 1, "a log moved to its drain name"),
            ("emit/csmoke.rs", 1, "a scratch tree"),
            ("emit/demo.rs", 1, "a scratch tree"),
            ("emit/diff_baseline.rs", 1, "a scratch output"),
            ("emit/file_consult.rs", 1, "an absent inbox seeded"),
            ("emit/file_gap.rs", 1, "an absent inbox seeded"),
            ("emit/file_survey.rs", 1, "an absent record seeded"),
            ("emit/foreign_run.rs", 7, "a run's own returns, made new"),
            ("emit/foreign_shells.rs", 1, "a scratch marker"),
            ("emit/front_end_parity.rs", 1, "a scratch tree"),
            ("emit/handover_note.rs", 1, "an absent notes file seeded"),
            ("emit/install_hooks.rs", 4, "the git directory's hooks and records"),
            ("emit/pack_installer.rs", 7, "a packed output directory"),
            ("emit/projection_witness.rs", 3, "a scratch clone"),
            ("emit/rewrite.rs", 2, "the one rewrite"),
            ("emit/run_guard_tests.rs", 2, "a scratch case and an ask's own transcript"),
            ("emit/run_index_tests.rs", 1, "a scratch case"),
            ("emit/run_validate.rs", 3, "the batch, the parsed output and the published Statement"),
            ("emit/selection_probe.rs", 1, "a named answers directory"),
            ("emit/shipped_roster.rs", 1, "a named output"),
            ("emit/update_notice.rs", 1, "a cache"),
            ("emit/wait_probe.rs", 1, "a scratch script"),
            ("exit.rs", 5, "a test's scratch tree"),
            ("gates/action_run_shell.rs", 1, "a scratch file"),
            ("gates/crate_arms.rs", 1, "an untracked verdict cache"),
            ("gates/fence_run.rs", 2, "a scratch tree"),
            ("guard/git.rs", 2, "a private copy of an index"),
            ("hook/usage.rs", 1, "an untracked usage snapshot"),
            ("install.rs", 6, "the whole-file replace itself"),
            ("marker.rs", 4, "the unasked writers the installer's verbs take"),
            ("proc.rs", 12, "a child's captures"),
            ("runner.rs", 1, "an untracked measurement"),
            ("sarif.rs", 1, "a named output"),
            ("usage_tests.rs", 14, "a test's scratch tree"),
            ("verdict_store.rs", 1, "a verdict store"),
            ("walk.rs", 1, "a scratch tree"),
        ];
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let writers = [
            "fs::write",
            "File::create",
            "fs::rename",
            "write_atomically",
            "rewrite_atomically",
            "stage_rewrite",
            "install_block",
            "remove_block",
            "uninstall_block",
        ];
        let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let named = |line: &str, w: &str| {
            line.match_indices(w)
                .filter(|(i, _)| !line[..*i].ends_with(part) && !line[i + w.len()..].starts_with(part))
                .count()
        };
        let mut found: Vec<(String, usize)> = Vec::new();
        for f in crate::walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate's source") {
            let rel = f.strip_prefix(&src).expect("under src").display().to_string().replace('\\', "/");
            let text = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            if rel.starts_with("installer/") || rel.starts_with("emit/installer_smoke/") || text.lines().any(|l| l.trim() == "#![cfg(test)]") {
                continue;
            }
            let shipped = crate::proc::tests::shipped_scope(&text);
            let code = shipped.lines().filter(|l| !l.trim_start().starts_with("//"));
            let n = code.map(|l| writers.iter().map(|w| named(l, w)).sum::<usize>()).sum();
            if n > 0 {
                found.push((rel, n));
            }
        }
        found.sort();
        let want: Vec<(String, usize)> = declared.iter().map(|(f, n, _)| (f.to_string(), *n)).collect();
        assert_eq!(
            found, want,
            "an arm writes a file outside `rewrite::write_over`: a tracked or state file it rewrites is \
             truncated by a full disk or a kill. Route it through write_over, or declare here what it writes"
        );
    }

    // spec: guard-kit/SPEC.md §rewrite — the `\n` escape carries a multi-line literal on one
    // command line, and the report covers both touched lines
    #[test]
    fn a_literal_spans_a_line_boundary_and_reports_both_lines() {
        let sb = Sandbox::new("literal");
        let f = sb.file("a.md", b"one\ntwo\nthree\n");
        let (rc, out, _) = sb.run(&["one\\ntwo", "uno\\ndos", &f]);
        assert_eq!(rc, 0);
        assert_eq!(read(&f), b"uno\ndos\nthree\n");
        assert!(
            out.contains(&format!("{}:1:\n-one\n-two\n+uno\n+dos\n", f)),
            "the two-line span's report was {:?}",
            out
        );
        assert!(out.ends_with("rewrite: 1 replacement(s) in 1 of 1 file(s)\n"));
    }

    // spec: guard-kit/SPEC.md §rewrite — `^` anchors per line, and an empty match advances rather
    // than looping
    #[test]
    fn a_regex_anchors_per_line_and_an_empty_match_advances() {
        let sb = Sandbox::new("regex");
        let f = sb.file("a.md", b"ab\nab\n");
        let (rc, _, _) = sb.run(&["--regex", "^a", "X", &f]);
        assert_eq!(rc, 0);
        assert_eq!(read(&f), b"Xb\nXb\n");
        let g = sb.file("b.md", b"bc\n");
        let (rc, _, err) = sb.run(&["--regex", "x*", "-", &g]);
        assert_eq!(rc, exit::USAGE, "a `-`-prefixed operand before `--` is an option: {}", err);
        let (rc, out, _) = sb.run(&["--regex", "--", "x*", "-", &g]);
        assert_eq!(rc, 0);
        assert_eq!(read(&g), b"-b-c-\n");
        assert!(out.contains("rewrite: 3 replacement(s) in 1 of 1 file(s)"), "{}", out);
    }

    // spec: guard-kit/SPEC.md §rewrite — deleting whole lines prints them with no `+` line
    #[test]
    fn a_whole_line_deletion_reports_no_resulting_line() {
        let sb = Sandbox::new("delete");
        let f = sb.file("a.md", b"keep\ndrop\nkeep\n");
        let (rc, out, _) = sb.run(&["drop\\n", "", &f]);
        assert_eq!(rc, 0);
        assert_eq!(read(&f), b"keep\nkeep\n");
        assert!(out.starts_with(&format!("{}:2:\n-drop\nrewrite:", f)), "{}", out);
    }

    #[test]
    fn an_expect_mismatch_writes_nothing() {
        let sb = Sandbox::new("expect");
        let f = sb.file("a.md", b"x x\n");
        let (rc, out, _) = sb.run(&["--expect", "1", "x", "y", &f]);
        assert_eq!(rc, 1);
        assert_eq!(read(&f), b"x x\n");
        assert!(out.contains("--expect 1"), "{}", out);
    }

    #[test]
    fn no_match_exits_one_and_writes_nothing() {
        let sb = Sandbox::new("nomatch");
        let f = sb.file("a.md", b"abc\n");
        let (rc, out, _) = sb.run(&["zzz", "y", &f]);
        assert_eq!(rc, 1);
        assert_eq!(read(&f), b"abc\n");
        assert!(out.contains(&format!("{}: no match", f)), "{}", out);
    }

    // spec: guard-kit/SPEC.md §rewrite — a byte-wise match can split a multi-byte character, and
    // the content it would produce is refused before any write
    #[test]
    fn a_result_that_is_not_utf8_is_refused() {
        let sb = Sandbox::new("utf8");
        let f = sb.file("a.md", "é\n".as_bytes());
        let (rc, _, err) = sb.run(&["--regex", "^.", "x", &f]);
        assert_eq!(rc, exit::REFUSED);
        assert_eq!(read(&f), "é\n".as_bytes());
        assert!(err.contains("not UTF-8"), "{}", err);
    }

    #[test]
    fn a_duplicate_operand_is_refused_before_any_write() {
        let sb = Sandbox::new("dup");
        let f = sb.file("a.md", b"x\n");
        let dotted = format!("{}/./a.md", sb.root);
        let (rc, _, err) = sb.run(&["x", "y", &f, &dotted]);
        assert_eq!(rc, exit::USAGE);
        assert_eq!(read(&f), b"x\n");
        assert!(err.contains("already listed"), "{}", err);
    }

    #[test]
    fn a_state_file_predicate_error_is_a_refusal() {
        let sb = Sandbox::new("state");
        let f = sb.file("a.md", b"x\n");
        let argv: Vec<String> = ["x", "y", f.as_str()].iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let broken = |_: &str| Err("no knob".to_string());
        assert_eq!(execute(&argv, &sb.canonical, &broken, &mut out, &mut err), exit::REFUSED);
        assert_eq!(read(&f), b"x\n");
    }

    // spec: guard-kit/SPEC.md §rewrite — the write names the operand's resolved path, so one reached
    // through a linked directory whose name is not UTF-8 rewrites that file, never the one its lossy
    // spelling names. macOS refuses such a name at creation.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn a_linked_directory_not_utf8_rewrites_its_own_file() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::symlink;
        let sb = Sandbox::new("lossy");
        let root = Path::new(&sb.root);
        let odd = root.join(OsStr::from_bytes(b"d\xff"));
        let lossy = root.join("d\u{FFFD}");
        for d in [&odd, &lossy] {
            std::fs::create_dir_all(d).expect("cannot make a sandbox directory");
            std::fs::write(d.join("a.md"), b"x\n").expect("cannot seed a sandbox file");
        }
        symlink(OsStr::from_bytes(b"d\xff"), root.join("link")).expect("cannot link");
        let op = crate::walk::child(root, "link/a.md").display().to_string();
        let (rc, _, err) = sb.run(&["x", "y", &op]);
        assert_eq!(rc, 0, "{}", err);
        assert_eq!(std::fs::read(odd.join("a.md")).expect("read odd"), b"y\n", "the operand's own file was not rewritten");
        assert_eq!(std::fs::read(lossy.join("a.md")).expect("read lossy"), b"x\n", "the lossy spelling's file was rewritten");
    }

    // spec: guard-kit/SPEC.md §rewrite — operand identity is the resolved path's bytes, so two files
    // whose names differ only in bytes that are not UTF-8 are two operands, never one listed twice
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn two_files_alike_only_in_their_lossy_spelling_are_two_operands() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::symlink;
        let sb = Sandbox::new("lossy-pair");
        let root = Path::new(&sb.root);
        for (dir, link) in [(&b"d\xfe"[..], "one"), (&b"d\xff"[..], "two")] {
            std::fs::create_dir_all(root.join(OsStr::from_bytes(dir))).expect("cannot make a sandbox directory");
            std::fs::write(root.join(OsStr::from_bytes(dir)).join("a.md"), b"x\n").expect("cannot seed a sandbox file");
            symlink(OsStr::from_bytes(dir), root.join(link)).expect("cannot link");
        }
        let ops = ["one", "two"].map(|l| crate::walk::child(&crate::walk::child(root, l), "a.md").display().to_string());
        let (rc, _, err) = sb.run(&["x", "y", &ops[0], &ops[1]]);
        assert_eq!(rc, 0, "{}", err);
        for dir in [&b"d\xfe"[..], &b"d\xff"[..]] {
            assert_eq!(std::fs::read(root.join(OsStr::from_bytes(dir)).join("a.md")).expect("read"), b"y\n");
        }
    }

    // spec: guard-kit/SPEC.md §rewrite — containment compares paths, so under a working directory
    // whose name is not UTF-8 a link to a sibling alike only in that spelling is outside it
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn a_sibling_alike_only_in_its_lossy_spelling_is_outside_the_working_directory() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::symlink;
        let sb = Sandbox::new("lossy-root");
        let base = Path::new(&sb.root);
        let (here, sibling) = (base.join(OsStr::from_bytes(b"r\xff")), base.join(OsStr::from_bytes(b"r\xfe")));
        std::fs::create_dir_all(&here).expect("cannot make the working directory");
        std::fs::create_dir_all(&sibling).expect("cannot make the sibling");
        std::fs::write(sibling.join("a.md"), b"x\n").expect("cannot seed the sibling's file");
        symlink(OsStr::from_bytes(b"../r\xfe"), here.join("esc")).expect("cannot link");
        symlink(OsStr::from_bytes(b"r\xff"), base.join("here")).expect("cannot link");
        let op = crate::walk::child(base, "here/esc/a.md").display().to_string();
        let argv: Vec<String> = ["x", "y", op.as_str()].iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let root = crate::walk::canonical_path(&here).expect("the working directory must resolve");
        let rc = execute(&argv, &root, &|_: &str| Ok(false), &mut out, &mut err);
        assert_eq!(rc, exit::REFUSED, "{}", String::from_utf8_lossy(&err));
        assert!(String::from_utf8_lossy(&err).contains("outside the working directory"));
        assert_eq!(std::fs::read(sibling.join("a.md")).expect("read"), b"x\n", "the sibling's file was rewritten");
    }

    #[test]
    fn the_three_escapes_and_a_literal_backslash() {
        assert_eq!(unescape("a\\nb\\tc\\\\d\\qe"), "a\nb\tc\\d\\qe");
        assert_eq!(unescape("\\\\n"), "\\n");
        assert_eq!(unescape("end\\"), "end\\");
    }
}
