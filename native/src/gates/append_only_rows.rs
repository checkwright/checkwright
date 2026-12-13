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
    Commit { hash: String },
    Dir(String),
}

impl Base {
    fn paths(&self) -> Result<Vec<String>, Fault> {
        match self {
            Base::Commit { hash } => crate::listing::names(None, &["ls-tree", "-r", "-z", "--name-only", "--full-tree", hash]).map_err(|e| Fault::tool(e.text())),
            Base::Dir(dir) => {
                let tracked = crate::listing::tracked_files(None, &[dir.as_str()]).map_err(|e| Fault::tool(e.text()))?;
                Ok(tracked.iter().filter_map(|p| walk::rel_under(dir, p)).map(String::from).collect())
            }
        }
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, Fault> {
        let got = match self {
            Base::Commit { hash } => blob(&format!("{}:{}", hash, path))?,
            Base::Dir(dir) => blob(&format!(":./{}/{}", dir.trim_end_matches('/'), path))?,
        };
        got.ok_or_else(|| Fault::tool(format!("{} lists {} but it cannot be read", self.label(), path)))
    }

    fn label(&self) -> String {
        match self {
            Base::Commit { hash } => format!("merge base {}", hash.get(..12).unwrap_or(hash)),
            Base::Dir(dir) => dir.clone(),
        }
    }
}

fn resolve(base: &str) -> Result<Base, Fault> {
    let spec = format!("{}^{{commit}}", base);
    let done = proc::run(&programs::GIT, &["rev-parse", "-q", "--verify", &spec]).map_err(Fault::tool)?;
    let Some(tip) = done.stdout().map(|b| String::from_utf8_lossy(b).trim().to_string()) else {
        return Err(Fault::refused(format!(
            "{} = {} does not resolve to a commit\n  help: run `git remote set-head origin --auto`, or set {} to a ref that resolves (gate-sdk/SPEC.md §check-append-only-rows)",
            BASE, base, BASE
        )));
    };
    match since_base::merge_base(".", &tip, "HEAD")? {
        Some(hash) => Ok(Base::Commit { hash }),
        None => Err(Fault::refused(format!("{} = {} shares no merge base with HEAD\n  help: set {} to a ref whose history HEAD shares (gate-sdk/SPEC.md §check-append-only-rows)", BASE, base, BASE))),
    }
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
    let mut findings: Vec<String> = Vec::new();
    let (mut held_files, mut held_rows) = (0usize, 0usize);
    for path in base.paths()? {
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
}
