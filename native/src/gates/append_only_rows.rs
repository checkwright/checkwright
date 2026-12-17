// spec: gate-sdk/SPEC.md §check-append-only-rows — a row the base carries survives in the index
// unedited
use crate::exit::Fault;
use crate::{programs, proc, since_base, walk};

const NAME: &str = "check-append-only-rows";
pub const FILES: &str = "GATE_SDK_APPEND_ONLY_FILES";
const BASE: &str = "GATE_SDK_APPEND_ONLY_BASE";
pub const GRAMMARS: &[&str] = &["line", "file"];
const HELP: &str = "  help: restore each named row or file as the base carries it, and add the change as a new row (gate-sdk/SPEC.md §check-append-only-rows)";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(code) => code,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — a grammar outside the two refuses, so a misspelt
// one never reads as no declaration
pub fn refusals(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .filter(|(_, g)| !GRAMMARS.contains(&g.trim()))
        .map(|(glob, g)| format!("{}[{}] = {}: the row grammar is one of {}", FILES, glob, g, GRAMMARS.join(", ")))
        .collect()
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — a path any `file` glob matches is held as `file`
pub(crate) fn grammar_of<'a>(files: &'a [(String, String)], path: &str) -> Option<&'a str> {
    let matched: Vec<&str> = files.iter().filter(|(glob, _)| walk::pattern_match(glob, path)).map(|(_, g)| g.trim()).collect();
    matched.iter().find(|g| **g == "file").or(matched.first()).copied()
}

fn lines(text: &[u8]) -> Vec<&[u8]> {
    let mut out: Vec<&[u8]> = text.split(|b| *b == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).collect();
    if text.is_empty() || text.ends_with(b"\n") {
        out.pop();
    }
    out
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — a base row is a line not blank (spaces and tabs
// only) whose first byte is not `#`
fn is_row(line: &[u8]) -> bool {
    !line.iter().all(|b| *b == b' ' || *b == b'\t') && line.first() != Some(&b'#')
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — the base rows, compared as bytes, placed in base
// order as a subsequence of the index lines; each row no placement reaches is returned with its base
// line number
pub(crate) fn unplaced<'a>(base: &'a [u8], now: &[u8]) -> Vec<(usize, &'a [u8])> {
    let lines_now = lines(now);
    let mut at = 0usize;
    let mut out = Vec::new();
    for (i, row) in lines(base).into_iter().enumerate() {
        if !is_row(row) {
            continue;
        }
        match lines_now[at..].iter().position(|l| *l == row) {
            Some(p) => at += p + 1,
            None => out.push((i + 1, row)),
        }
    }
    out
}

fn git(args: &[&str]) -> Result<Vec<u8>, Fault> {
    let done = proc::run(&programs::GIT, args).map_err(Fault::tool)?;
    match done.stdout() {
        Some(b) => Ok(b.to_vec()),
        None => Err(Fault::tool(format!("git {} failed ({}); treating as failure (not clean)", args.join(" "), done.failure_report().unwrap_or_default()))),
    }
}

fn blob(spec: &str) -> Result<Option<Vec<u8>>, Fault> {
    if proc::run(&programs::GIT, &["cat-file", "-e", spec]).map_err(Fault::tool)?.code() != Some(0) {
        return Ok(None);
    }
    git(&["cat-file", "blob", spec]).map(Some)
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — where the base is read from: the merge base of
// the resolved ref and `HEAD`, or a fixture's directory of tracked files
enum Base {
    Commit { hash: String, via: Option<String> },
    Dir(String),
}

impl Base {
    fn paths(&self) -> Result<Vec<String>, Fault> {
        match self {
            Base::Commit { hash, .. } => crate::listing::names(None, &["ls-tree", "-r", "-z", "--name-only", "--full-tree", hash]).map_err(|e| Fault::tool(e.text())),
            Base::Dir(dir) => {
                let tracked = crate::listing::tracked_files(None, &[dir.as_str()]).map_err(|e| Fault::tool(e.text()))?;
                Ok(tracked.iter().filter_map(|p| walk::rel_under(dir, p)).map(String::from).collect())
            }
        }
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, Fault> {
        let got = match self {
            Base::Commit { hash, .. } => blob(&format!("{}:{}", hash, path))?,
            Base::Dir(dir) => blob(&format!(":./{}/{}", dir.trim_end_matches('/'), path))?,
        };
        got.ok_or_else(|| Fault::tool(format!("{} lists {} but it cannot be read", self.label(), path)))
    }

    fn label(&self) -> String {
        match self {
            Base::Commit { hash, via } => {
                let short = hash.get(..12).unwrap_or(hash);
                match via {
                    Some(r) => format!("merge base {} of {}", short, r),
                    None => format!("merge base {}", short),
                }
            }
            Base::Dir(dir) => dir.clone(),
        }
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — the index's paths are those `git ls-files`
    // lists where the gate reads its index blobs, the fixture mode's base directory excluded
    fn index_paths(&self) -> Result<Vec<String>, Fault> {
        let all = crate::listing::tracked_files(None, &[]).map_err(|e| Fault::tool(e.text()))?;
        Ok(match self {
            Base::Dir(dir) => all.into_iter().filter(|p| walk::rel_under(dir, p).is_none()).collect(),
            Base::Commit { .. } => all,
        })
    }
}

fn default_base() -> Result<String, Fault> {
    match crate::knobs::default_of(BASE).map_err(Fault::tool)? {
        (_, _, crate::knobs::Value::Scalar(v)) => Ok(v),
        _ => Err(Fault::tool(format!("{} has no scalar default", BASE))),
    }
}

trait Refs {
    fn commit(&self, r: &str) -> Result<Option<String>, Fault>;
    fn upstream(&self) -> Result<Option<String>, Fault>;
    fn remotes(&self) -> Result<Vec<String>, Fault>;
    fn merge_base(&self, tip: &str) -> Result<Option<String>, Fault>;
    fn is_ancestor(&self, one: &str, other: &str) -> Result<bool, Fault>;
}

struct Git;

impl Refs for Git {
    fn commit(&self, r: &str) -> Result<Option<String>, Fault> {
        since_base::commit_of(".", r)
    }

    fn upstream(&self) -> Result<Option<String>, Fault> {
        let done = proc::run(&programs::GIT, &["rev-parse", "-q", "--abbrev-ref", "--symbolic-full-name", "@{upstream}"]).map_err(Fault::tool)?;
        Ok(done.stdout().map(|b| String::from_utf8_lossy(b).trim().to_string()).filter(|s| !s.is_empty()))
    }

    fn remotes(&self) -> Result<Vec<String>, Fault> {
        Ok(String::from_utf8_lossy(&git(&["remote"])?).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
    }

    fn merge_base(&self, tip: &str) -> Result<Option<String>, Fault> {
        since_base::merge_base(".", tip, "HEAD")
    }

    fn is_ancestor(&self, one: &str, other: &str) -> Result<bool, Fault> {
        since_base::is_ancestor(".", one, other)
    }
}

fn no_merge_base(named: &str) -> Fault {
    Fault::refused(format!("{} = {} shares no merge base with HEAD\n  help: set {} to a ref whose history HEAD shares (gate-sdk/SPEC.md §check-append-only-rows)", BASE, named, BASE))
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — only the default base falls back, to the current
// branch's upstream and the sole remote's HEAD; where both give a merge base, the upstream's is taken
// only where it descends from the remote HEAD's, so the fallback never holds less than that HEAD
fn merge_base(base: &str, default: &str, refs: &impl Refs) -> Result<(String, Option<String>), Fault> {
    if let Some(tip) = refs.commit(base)? {
        return refs.merge_base(&tip)?.map(|mb| (mb, None)).ok_or_else(|| no_merge_base(base));
    }
    if base != default {
        return Err(Fault::refused(format!(
            "{} = {} does not resolve to a commit\n  help: set {} to a ref that resolves (gate-sdk/SPEC.md §check-append-only-rows)",
            BASE, base, BASE
        )));
    }
    let mut candidates: Vec<String> = refs.upstream()?.into_iter().collect();
    if let [only] = refs.remotes()?.as_slice() {
        candidates.push(format!("{}/HEAD", only));
    }
    let (mut found, mut unrelated): (Vec<(String, String)>, Option<String>) = (Vec::new(), None);
    for r in candidates {
        let Some(tip) = refs.commit(&r)? else { continue };
        match refs.merge_base(&tip)? {
            Some(mb) => found.push((mb, r)),
            None => {
                unrelated.get_or_insert(r);
            }
        }
    }
    let chosen = match found.as_slice() {
        [] => None,
        [one] => Some(one.clone()),
        [up, head, ..] => Some(if refs.is_ancestor(&head.0, &up.0)? { up.clone() } else { head.clone() }),
    };
    if let Some((mb, r)) = chosen {
        return Ok((mb, Some(r)));
    }
    if let Some(r) = unrelated {
        return Err(no_merge_base(&r));
    }
    Err(Fault::refused(format!(
        "{} = {} does not resolve to a commit, and neither does the current branch's upstream nor a sole remote's HEAD\n  help: run `git remote set-head <remote> --auto`, or set {} to a ref that resolves, such as `<remote>/<default branch>` (gate-sdk/SPEC.md §check-append-only-rows)",
        BASE, base, BASE
    )))
}

fn resolve(base: &str) -> Result<Base, Fault> {
    let (hash, via) = merge_base(base, &default_base()?, &Git)?;
    Ok(Base::Commit { hash, via })
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — a declared glob matching no path in the base
// tree and none in the index checks nothing, so it refuses naming the knob and the glob
fn unmatched(files: &[(String, String)], base: &[String], index: &[String]) -> Vec<String> {
    files
        .iter()
        .filter(|(glob, _)| !base.iter().chain(index).any(|p| walk::pattern_match(glob, p)))
        .map(|(glob, _)| format!("{}[{}] matches no path in the base or the index", FILES, glob))
        .collect()
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let files = walk::knob_map(FILES).map_err(Fault::refused)?;
    let errs = refusals(&files);
    if !errs.is_empty() {
        return Err(Fault::refused(errs.join("\n")));
    }
    if files.is_empty() {
        println!("APPEND-ONLY-ROWS: clean (not applicable: {} declares no file, so the gate is off)", FILES);
        return Ok(0);
    }
    let base = match args {
        [dir] => Base::Dir(dir.clone()),
        [] => resolve(&walk::knob_scalar(BASE).map_err(Fault::refused)?)?,
        _ => return Err(Fault::usage(format!("usage: {} [<base-dir>]", NAME))),
    };
    let label = base.label();
    let paths = base.paths()?;
    // spec: gate-sdk/SPEC.md §check-append-only-rows — a base directory holding no declared file is
    // an operand naming nothing to hold the index to
    if matches!(base, Base::Dir(_)) && !paths.iter().any(|p| grammar_of(&files, p).is_some()) {
        return Err(Fault::refused(format!(
            "base directory {} holds no tracked file a {} glob matches, so nothing was checked\n  help: name a directory whose declared files git tracks, or drop the operand to read the base from {} (gate-sdk/SPEC.md §check-append-only-rows)",
            label, FILES, BASE
        )));
    }
    let missed = unmatched(&files, &paths, &base.index_paths()?);
    if !missed.is_empty() {
        return Err(Fault::refused(format!(
            "{}\n  help: correct each glob to a path the base or the index holds, or drop it (gate-sdk/SPEC.md §check-append-only-rows)",
            missed.join("\n")
        )));
    }
    let mut findings: Vec<String> = Vec::new();
    let (mut held_files, mut held_rows) = (0usize, 0usize);
    for path in paths {
        let Some(grammar) = grammar_of(&files, &path) else { continue };
        held_files += 1;
        let shipped = base.read(&path)?;
        let now = blob(&format!(":./{}", path))?;
        if grammar == "file" {
            if now.as_deref() != Some(shipped.as_slice()) {
                findings.push(format!("edited shipped file: {} (in {})", path, label));
            }
            continue;
        }
        let now = now.unwrap_or_default();
        held_rows += lines(&shipped).into_iter().filter(|l| is_row(l)).count();
        for (n, row) in unplaced(&shipped, &now) {
            findings.push(format!("edited shipped row: {}:{} (in {}): {}", path, n, label, String::from_utf8_lossy(row)));
        }
    }
    if !findings.is_empty() {
        for f in &findings {
            println!("{}", f);
        }
        println!("{}", HELP);
        return Ok(1);
    }
    println!("APPEND-ONLY-ROWS: clean ({} shipped file(s), {} shipped row(s) in {}, each unedited in the index)", held_files, held_rows, label);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(ps: &[(&str, &str)]) -> Vec<(String, String)> {
        ps.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — the `line` grammar's subsequence placement,
    // over raw bytes with `#` tested on the unindented line
    #[test]
    fn a_base_row_must_survive_in_order_with_additions_anywhere() {
        let base: &[u8] = b"# header\na\n\t \nb\nc\n";
        assert!(unplaced(base, b"a\nnew\nb\nc\nlater\n").is_empty());
        assert_eq!(unplaced(base, b"a\nB\nc\n"), vec![(4, b"b".as_slice())]);
        assert_eq!(unplaced(base, b"c\nb\na\n"), vec![(4, b"b".as_slice()), (5, b"c".as_slice())]);
        assert_eq!(unplaced(b"x\nx\n", b"x\n"), vec![(2, b"x".as_slice())]);
        assert!(unplaced(base, b"a\r\nb\r\nc\r\n").is_empty());
        assert_eq!(unplaced(b"# kept\n  # row\n", b"# edited\n  # row edited\n"), vec![(2, b"  # row".as_slice())]);
        assert_eq!(unplaced(b"row \xff\n", b"row \xfe\n"), vec![(1, b"row \xff".as_slice())]);
        assert!(unplaced(b"row \xff\n", b"row \xff\nadded\n").is_empty());
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — a `file` glob wins whatever its sort position,
    // and a grammar outside the two is refused naming the knob
    #[test]
    fn a_file_glob_holds_its_path_and_a_stray_grammar_refuses() {
        let files = pairs(&[("*.sql", "line"), ("migrations/*", "file"), ("pins.txt", "line")]);
        assert_eq!(grammar_of(&files, "migrations/001.sql"), Some("file"));
        assert_eq!(grammar_of(&files, "seed.sql"), Some("line"));
        assert_eq!(grammar_of(&files, "pins.txt"), Some("line"));
        assert_eq!(grammar_of(&files, "notes.md"), None);
        assert!(refusals(&files).is_empty());
        let errs = refusals(&pairs(&[("pins.txt", "lines")]));
        assert_eq!(errs.len(), 1);
        assert!(errs[0].starts_with("GATE_SDK_APPEND_ONLY_FILES[pins.txt] = lines"), "{:?}", errs);
    }

    struct Stub {
        resolved: &'static [&'static str],
        upstream: Option<&'static str>,
        remotes: &'static [&'static str],
        bases: &'static [(&'static str, &'static str)],
        ancestors: &'static [(&'static str, &'static str)],
    }

    impl Refs for Stub {
        fn commit(&self, r: &str) -> Result<Option<String>, Fault> {
            Ok(self.resolved.contains(&r).then(|| format!("tip-of-{}", r)))
        }
        fn upstream(&self) -> Result<Option<String>, Fault> {
            Ok(self.upstream.map(String::from))
        }
        fn remotes(&self) -> Result<Vec<String>, Fault> {
            Ok(self.remotes.iter().map(|s| s.to_string()).collect())
        }
        fn merge_base(&self, tip: &str) -> Result<Option<String>, Fault> {
            Ok(self.bases.iter().find(|(r, _)| format!("tip-of-{}", r) == tip).map(|(_, b)| b.to_string()))
        }
        fn is_ancestor(&self, one: &str, other: &str) -> Result<bool, Fault> {
            Ok(one == other || self.ancestors.contains(&(one, other)))
        }
    }

    fn found(mb: &str, via: Option<&str>) -> (String, Option<String>) {
        (mb.to_string(), via.map(String::from))
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — the default falls back to the upstream and the
    // sole remote's HEAD; a set ref never falls back
    #[test]
    fn the_default_base_falls_back_to_the_upstream_then_the_sole_remote_head() {
        let _knobs = crate::knobenv::lock();
        let default = default_base().unwrap();
        let both = Stub {
            resolved: &["backup/master", "backup/HEAD"],
            upstream: Some("backup/master"),
            remotes: &["backup"],
            bases: &[("backup/master", "m"), ("backup/HEAD", "m")],
            ancestors: &[],
        };
        assert_eq!(merge_base(&default, &default, &both).unwrap(), found("m", Some("backup/master")));
        let no_upstream = Stub { resolved: &["backup/HEAD"], upstream: None, remotes: &["backup"], bases: &[("backup/HEAD", "h")], ancestors: &[] };
        assert_eq!(merge_base(&default, &default, &no_upstream).unwrap(), found("h", Some("backup/HEAD")));
        let origin = Stub {
            resolved: &["origin/HEAD", "backup/master"],
            upstream: Some("backup/master"),
            remotes: &["origin"],
            bases: &[("origin/HEAD", "o"), ("backup/master", "m")],
            ancestors: &[],
        };
        assert_eq!(merge_base(&default, &default, &origin).unwrap(), found("o", None));
        let two = Stub { resolved: &["a/HEAD", "b/HEAD"], upstream: None, remotes: &["a", "b"], bases: &[], ancestors: &[] };
        let err = merge_base(&default, &default, &two).unwrap_err().to_string();
        assert!(err.contains("set-head <remote> --auto"), "{}", err);
        let set = Stub { resolved: &["backup/master"], upstream: Some("backup/master"), remotes: &["backup"], bases: &[("backup/master", "m")], ancestors: &[] };
        let err = merge_base("trunk", &default, &set).unwrap_err().to_string();
        assert!(err.contains("GATE_SDK_APPEND_ONLY_BASE = trunk does not resolve to a commit"), "{}", err);
        let unrelated = Stub { resolved: &["backup/HEAD"], upstream: None, remotes: &["backup"], bases: &[], ancestors: &[] };
        let err = merge_base(&default, &default, &unrelated).unwrap_err().to_string();
        assert!(err.contains("GATE_SDK_APPEND_ONLY_BASE = backup/HEAD shares no merge base with HEAD"), "{}", err);
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — a feature branch that merged newer default-branch
    // commits keeps an older upstream, so the remote HEAD's merge base is taken; a branch pushed past
    // that HEAD's merge base keeps its upstream's
    #[test]
    fn the_fallback_takes_the_newer_merge_base_and_never_holds_less_than_the_remote_head() {
        let _knobs = crate::knobenv::lock();
        let default = default_base().unwrap();
        let merged = Stub {
            resolved: &["backup/feature", "backup/HEAD"],
            upstream: Some("backup/feature"),
            remotes: &["backup"],
            bases: &[("backup/feature", "pushed"), ("backup/HEAD", "merged-trunk")],
            ancestors: &[],
        };
        assert_eq!(merge_base(&default, &default, &merged).unwrap(), found("merged-trunk", Some("backup/HEAD")));
        let behind = Stub { ancestors: &[("pushed", "merged-trunk")], ..merged };
        assert_eq!(merge_base(&default, &default, &behind).unwrap(), found("merged-trunk", Some("backup/HEAD")));
        let ahead = Stub {
            bases: &[("backup/feature", "pushed"), ("backup/HEAD", "trunk")],
            ancestors: &[("trunk", "pushed")],
            ..merged
        };
        assert_eq!(merge_base(&default, &default, &ahead).unwrap(), found("pushed", Some("backup/feature")));
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — a glob matching a base path or an index path
    // holds; one matching neither refuses
    #[test]
    fn a_glob_matching_no_base_or_index_path_refuses() {
        let files = pairs(&[("gone.txt", "line"), ("new.txt", "line"), ("typo.txt", "line")]);
        let missed = unmatched(&files, &["gone.txt".to_string()], &["new.txt".to_string()]);
        assert_eq!(missed, vec!["GATE_SDK_APPEND_ONLY_FILES[typo.txt] matches no path in the base or the index".to_string()]);
    }
}
