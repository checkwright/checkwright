// spec: gate-sdk/SPEC.md §check-append-only-rows — a row the base carries survives in the index
// unedited
use crate::exit::Fault;
use crate::ledger::{self, Row, UnitLetters};
use crate::{programs, proc, since_base, walk};
use std::collections::BTreeMap;

const NAME: &str = "check-append-only-rows";
pub const FILES: &str = "GATE_SDK_APPEND_ONLY_FILES";
const BASE: &str = "GATE_SDK_APPEND_ONLY_BASE";
pub const MODE: &str = "GATE_SDK_APPEND_ONLY_BASE_MODE";
// spec: gate-sdk/SPEC.md §check-append-only-rows — the held commit's two readings, the default first
pub const MODES: &[&str] = &["merge-base", "tip"];
// spec: gate-sdk/SPEC.md §check-append-only-rows — in the order that decides a path several globs match
pub const GRAMMARS: &[&str] = &["file", "line", "shrink", "fall"];
const LEDGERS: &[&str] = &["shrink", "fall"];
const LETTERS: UnitLetters = |c| c.is_ascii_alphabetic();
const HELP: &str = "  help: restore each named row or file as the base carries it, and add the change as a new row (gate-sdk/SPEC.md §check-append-only-rows)";
const LEDGER_HELP: &str = "  help: lower each named count to the base's or under it, in the base's unit, by shortening what it counts, or delete the row (gate-sdk/SPEC.md §check-append-only-rows)";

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

// spec: gate-sdk/SPEC.md §check-append-only-rows — a grammar outside the four refuses, so a
// misspelt one never reads as no declaration
pub fn refusals(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .filter(|(_, g)| !GRAMMARS.contains(&g.trim()))
        .map(|(glob, g)| format!("{}[{}] = {}: the row grammar is one of {}", FILES, glob, g, GRAMMARS.join(", ")))
        .collect()
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — a path several globs match is held by the
// strictest grammar among them
pub(crate) fn grammar_of(files: &[(String, String)], path: &str) -> Option<&'static str> {
    GRAMMARS.iter().find(|g| files.iter().any(|(glob, own)| own.trim() == **g && walk::pattern_match(glob, path))).copied()
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — a path that opens with a count and that no tracked
// path bears out is a second figure, so its row names no path
fn second_figure(path: &str, tracked: &[&[String]]) -> bool {
    let word = path.split(char::is_whitespace).next().unwrap_or(path);
    ledger::row(0, &format!("{} -", word), LETTERS).is_some()
        && !tracked.iter().any(|set| set.iter().any(|p| p == path || walk::rel_under(path, p).is_some()))
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — the base's rows by path: a line that is no row
// holds nothing, and a path listed twice is held at the lower count
fn held(shipped: &[u8], tracked: &[&[String]]) -> BTreeMap<String, Row> {
    let mut out: BTreeMap<String, Row> = BTreeMap::new();
    for (n, l) in ledger::lines(&String::from_utf8_lossy(shipped)) {
        let Some(r) = ledger::row(n, l, LETTERS).filter(|r| !second_figure(&r.path, tracked)) else { continue };
        if !out.get(&r.path).is_some_and(|had| had.count <= r.count) {
            out.insert(r.path.clone(), r);
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — the index's rows in file order; a line that is no
// row and a second row for one path refuse
fn ledger_rows(file: &str, now: &[u8], tracked: &[&[String]]) -> Result<Vec<Row>, Fault> {
    let refuse = |n: usize, why: String| Fault::input(format!("{}:{}: {} — treating as failure (not clean)", file, n, why));
    let text = std::str::from_utf8(now)
        .map_err(|e| refuse(now[..e.valid_up_to()].split(|b| *b == b'\n').count(), "the line is not UTF-8".to_string()))?;
    let mut out: Vec<Row> = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (n, l) in ledger::lines(text) {
        let Some(r) = ledger::row(n, l, LETTERS) else {
            return Err(refuse(n, format!("'{}' is not a '<count> <path>' row, its count decimal digits with optional unit letters after them", l)));
        };
        if second_figure(&r.path, tracked) {
            return Err(refuse(
                n,
                format!(
                    "'{}' names no path: a second figure follows its count, and git tracks no path '{}'. A ledger row is one count and one path, so a file with several figures on a row cannot be declared fall or shrink",
                    l, r.path
                ),
            ));
        }
        if let Some(first) = seen.insert(r.path.clone(), n) {
            return Err(refuse(n, format!("a second row for '{}', first listed at line {}", r.path, first)));
        }
        out.push(r);
    }
    Ok(out)
}

#[derive(Default)]
struct Tally {
    ledgers: usize,
    fresh: usize,
    held: usize,
    gone: usize,
    admitted: usize,
}

impl Tally {
    // spec: gate-sdk/SPEC.md §check-append-only-rows — empty where no ledger is declared, so a `line`
    // and `file` set prints no word of one
    fn clause(&self) -> String {
        if self.ledgers + self.fresh == 0 {
            return String::new();
        }
        format!(
            "; {} shipped ledger(s): {} row(s) at or under the count there, {} gone, {} new; {} ledger(s) not there yet",
            self.ledgers, self.held, self.gone, self.admitted, self.fresh
        )
    }
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — one shipped ledger's index rows against the base's
fn judge(file: &str, grammar: &str, label: &str, base: &BTreeMap<String, Row>, now: &[Row], tally: &mut Tally) -> Vec<String> {
    let mut out = Vec::new();
    tally.ledgers += 1;
    tally.gone += base.keys().filter(|p| !now.iter().any(|r| r.path == **p)).count();
    for r in now {
        match base.get(&r.path) {
            Some(b) if r.unit != b.unit => {
                out.push(format!("changed ledger unit: {}:{} ({} held {}{}): {}", file, r.line, label, b.count, b.unit, r.spelled()))
            }
            Some(b) if r.count > b.count => {
                out.push(format!("raised ledger row: {}:{} ({} held {}{}): {}", file, r.line, label, b.count, b.unit, r.spelled()))
            }
            Some(_) => tally.held += 1,
            None if grammar == "shrink" => out.push(format!("new ledger row: {}:{} (not in {}): {}", file, r.line, label, r.spelled())),
            None => tally.admitted += 1,
        }
    }
    out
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

// spec: gate-sdk/SPEC.md §check-append-only-rows — a mode outside the two refuses, so a misspelt
// one never reads as the default
pub fn mode_refusal(mode: &str) -> Option<String> {
    (!MODES.contains(&mode)).then(|| format!("{} must be {} (got '{}')", MODE, MODES.join("|"), mode))
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — where the base is read from: the resolved ref's
// merge base with `HEAD` or its tip, or a fixture's directory of tracked files
enum Base {
    Commit { hash: String, tip: bool, via: Option<String> },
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
            Base::Commit { hash, tip, via } => {
                let short = hash.get(..12).unwrap_or(hash);
                let kind = if *tip { "tip" } else { "merge base" };
                match via {
                    Some(r) => format!("{} {} of {}", kind, short, r),
                    None => format!("{} {}", kind, short),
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

// spec: gate-sdk/SPEC.md §check-append-only-rows — the commit a resolved ref holds the index to: the
// ref itself under `tip`, else its merge base with `HEAD`
fn held_of(commit: String, tip: bool, refs: &impl Refs) -> Result<Option<String>, Fault> {
    if tip {
        return Ok(Some(commit));
    }
    refs.merge_base(&commit)
}

// spec: gate-sdk/SPEC.md §check-append-only-rows — only the default base falls back, to the current
// branch's upstream and the sole remote's HEAD; where both give a held commit, the upstream's is taken
// only where it descends from the remote HEAD's, so the fallback never holds less than that HEAD
fn held_commit(base: &str, default: &str, tip: bool, refs: &impl Refs) -> Result<(String, Option<String>), Fault> {
    if let Some(commit) = refs.commit(base)? {
        return held_of(commit, tip, refs)?.map(|mb| (mb, None)).ok_or_else(|| no_merge_base(base));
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
        let Some(commit) = refs.commit(&r)? else { continue };
        match held_of(commit, tip, refs)? {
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

fn resolve(base: &str, mode: &str) -> Result<Base, Fault> {
    let tip = mode == "tip";
    let (hash, via) = held_commit(base, &default_base()?, tip, &Git)?;
    Ok(Base::Commit { hash, tip, via })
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
        [] => resolve(&walk::knob_scalar(BASE).map_err(Fault::refused)?, &walk::knob_scalar(MODE).map_err(Fault::refused)?)?,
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
    let index = base.index_paths()?;
    let missed = unmatched(&files, &paths, &index);
    if !missed.is_empty() {
        return Err(Fault::refused(format!(
            "{}\n  help: correct each glob to a path the base or the index holds, or drop it (gate-sdk/SPEC.md §check-append-only-rows)",
            missed.join("\n")
        )));
    }
    let tracked: [&[String]; 2] = [&paths, &index];
    let (mut findings, mut raised): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let (mut held_files, mut held_rows) = (0usize, 0usize);
    let mut tally = Tally::default();
    for path in &paths {
        let Some(grammar) = grammar_of(&files, path) else { continue };
        let shipped = base.read(path)?;
        let now = blob(&format!(":./{}", path))?;
        if LEDGERS.contains(&grammar) {
            let rows = ledger_rows(path, &now.unwrap_or_default(), &tracked)?;
            raised.extend(judge(path, grammar, &label, &held(&shipped, &tracked), &rows, &mut tally));
            continue;
        }
        held_files += 1;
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
    // spec: gate-sdk/SPEC.md §check-append-only-rows — a ledger the base lacks holds no count yet, and
    // its rows are read so the commit that adds it is refused a shape no later run could judge
    for path in index.iter().filter(|p| grammar_of(&files, p).is_some_and(|g| LEDGERS.contains(&g)) && !paths.contains(p)) {
        ledger_rows(path, &blob(&format!(":./{}", path))?.unwrap_or_default(), &tracked)?;
        tally.fresh += 1;
    }
    for (found, help) in [(&findings, HELP), (&raised, LEDGER_HELP)] {
        for f in found {
            println!("{}", f);
        }
        if !found.is_empty() {
            println!("{}", help);
        }
    }
    if !findings.is_empty() || !raised.is_empty() {
        return Ok(1);
    }
    println!(
        "APPEND-ONLY-ROWS: clean ({} shipped file(s), {} shipped row(s) in {}, each unedited in the index{})",
        held_files,
        held_rows,
        label,
        tally.clause()
    );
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

    fn over(grammar: &str, base: &str, now: &str) -> (Vec<String>, String) {
        let none: [&[String]; 0] = [];
        let mut tally = Tally::default();
        let rows = ledger_rows("c.txt", now.as_bytes(), &none).expect("index rows");
        let found = judge("c.txt", grammar, "B", &held(base.as_bytes(), &none), &rows, &mut tally);
        (found, tally.clause())
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — both row spellings this repository's ceilings
    // use, each lowered, held, dropped and raised, and a new row under each grammar
    #[test]
    fn a_ledger_row_may_fall_hold_or_go_and_never_rise() {
        for u in ["", "cp"] {
            let base = format!("# c\n\n10{u} a.md\n20{u} b  c.md\n30{u} d.md\n");
            let lower = format!("20{u} b  c.md\n9{u} ./a.md\n");
            for g in ["fall", "shrink"] {
                let (found, clause) = over(g, &base, &lower);
                assert!(found.is_empty(), "{:?}", found);
                assert_eq!(clause, "; 1 shipped ledger(s): 2 row(s) at or under the count there, 1 gone, 0 new; 0 ledger(s) not there yet");
                assert_eq!(over(g, &base, &format!("# n\n21{u} b  c.md\n")).0, vec![format!("raised ledger row: c.txt:2 (B held 20{u}): 21{u} b  c.md")]);
            }
            let renamed = format!("99{u} e.md\n");
            assert!(over("fall", &base, &renamed).0.is_empty());
            assert!(over("fall", &base, &renamed).1.contains("3 gone, 1 new;"));
            assert_eq!(over("shrink", &base, &renamed).0, vec![format!("new ledger row: c.txt:1 (not in B): 99{u} e.md")]);
        }
        assert_eq!(over("fall", "10cp a\n", "5w a\n").0, vec!["changed ledger unit: c.txt:1 (B held 10cp): 5w a"]);
        assert_eq!(over("fall", "10 a\n", "5cp a\n").0, vec!["changed ledger unit: c.txt:1 (B held 10): 5cp a"]);
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — a base line that is no row holds nothing and a
    // path the base lists twice is held at the lower count; the index refuses both at exit 3
    #[test]
    fn the_base_is_read_leniently_and_the_index_refuses_what_is_no_row() {
        assert_eq!(over("shrink", "7 a\n4 a\n9 a\nrow\n", "5 a\n").0, vec!["raised ledger row: c.txt:1 (B held 4): 5 a"]);
        let real = ["2024 notes.md".to_string(), "404/index.md".to_string()];
        let tracked: [&[String]; 1] = [&real];
        for (bad, want) in [
            ("1 a\nrow\n", "c.txt:2: 'row' is not a"),
            ("1 a\n2 ./a\n", "c.txt:2: a second row for 'a', first listed at line 1"),
            ("# c\n160cp 135cp 1a5e2f9\n", "c.txt:2: '160cp 135cp 1a5e2f9' names no path"),
            ("12 340\n", "c.txt:1: '12 340' names no path"),
            ("1\ta\n", "c.txt:1: "),
        ] {
            let e = ledger_rows("c.txt", bad.as_bytes(), &tracked).expect_err(bad);
            assert_eq!(e.status(), crate::exit::INPUT, "{:?}", bad);
            assert!(e.message.starts_with(want), "{:?}: {}", bad, e.message);
        }
        let e = ledger_rows("c.txt", b"1 a\n2 \xff\n", &tracked).expect_err("not UTF-8");
        assert!(e.message.starts_with("c.txt:2: the line is not UTF-8"), "{}", e.message);
        assert_eq!(ledger_rows("c.txt", b"12 2024 notes.md\n3 404\n0 b c\n", &tracked).expect("rows").len(), 3);
        assert!(held(b"160cp 135cp 1a5e2f9\n", &tracked).is_empty());
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — the strictest grammar wins whatever its sort
    // position, and one outside the four is refused naming the knob
    #[test]
    fn the_strictest_glob_holds_its_path_and_a_stray_grammar_refuses() {
        let every = pairs(&[("*", "fall"), ("a*", "shrink"), ("ab*", "line"), ("abc*", "file")]);
        assert_eq!(["z", "a", "ab", "abc"].map(|p| grammar_of(&every, p)), [Some("fall"), Some("shrink"), Some("line"), Some("file")]);
        assert!(refusals(&every).is_empty());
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
        assert_eq!(held_commit(&default, &default, false, &both).unwrap(), found("m", Some("backup/master")));
        let no_upstream = Stub { resolved: &["backup/HEAD"], upstream: None, remotes: &["backup"], bases: &[("backup/HEAD", "h")], ancestors: &[] };
        assert_eq!(held_commit(&default, &default, false, &no_upstream).unwrap(), found("h", Some("backup/HEAD")));
        let origin = Stub {
            resolved: &["origin/HEAD", "backup/master"],
            upstream: Some("backup/master"),
            remotes: &["origin"],
            bases: &[("origin/HEAD", "o"), ("backup/master", "m")],
            ancestors: &[],
        };
        assert_eq!(held_commit(&default, &default, false, &origin).unwrap(), found("o", None));
        let two = Stub { resolved: &["a/HEAD", "b/HEAD"], upstream: None, remotes: &["a", "b"], bases: &[], ancestors: &[] };
        let err = held_commit(&default, &default, false, &two).unwrap_err().to_string();
        assert!(err.contains("set-head <remote> --auto"), "{}", err);
        let set = Stub { resolved: &["backup/master"], upstream: Some("backup/master"), remotes: &["backup"], bases: &[("backup/master", "m")], ancestors: &[] };
        let err = held_commit("trunk", &default, false, &set).unwrap_err().to_string();
        assert!(err.contains("GATE_SDK_APPEND_ONLY_BASE = trunk does not resolve to a commit"), "{}", err);
        let unrelated = Stub { resolved: &["backup/HEAD"], upstream: None, remotes: &["backup"], bases: &[], ancestors: &[] };
        let err = held_commit(&default, &default, false, &unrelated).unwrap_err().to_string();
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
        assert_eq!(held_commit(&default, &default, false, &merged).unwrap(), found("merged-trunk", Some("backup/HEAD")));
        let behind = Stub { ancestors: &[("pushed", "merged-trunk")], ..merged };
        assert_eq!(held_commit(&default, &default, false, &behind).unwrap(), found("merged-trunk", Some("backup/HEAD")));
        let ahead = Stub {
            bases: &[("backup/feature", "pushed"), ("backup/HEAD", "trunk")],
            ancestors: &[("trunk", "pushed")],
            ..merged
        };
        assert_eq!(held_commit(&default, &default, false, &ahead).unwrap(), found("pushed", Some("backup/feature")));
    }

    // spec: gate-sdk/SPEC.md §check-append-only-rows — under `tip` the resolved ref itself is held and
    // no merge base is taken, so an unrelated history runs; the fallback's descent rule reads the tips
    #[test]
    fn the_tip_mode_holds_the_ref_itself_and_the_fallback_reads_tips() {
        let _knobs = crate::knobenv::lock();
        let default = default_base().unwrap();
        let unrelated = Stub { resolved: &["trunk"], upstream: None, remotes: &[], bases: &[], ancestors: &[] };
        assert_eq!(held_commit("trunk", &default, true, &unrelated).unwrap(), found("tip-of-trunk", None));
        assert!(held_commit("trunk", &default, false, &unrelated).unwrap_err().to_string().contains("shares no merge base"));
        let both = Stub {
            resolved: &["backup/feature", "backup/HEAD"],
            upstream: Some("backup/feature"),
            remotes: &["backup"],
            bases: &[],
            ancestors: &[("tip-of-backup/HEAD", "tip-of-backup/feature")],
        };
        assert_eq!(held_commit(&default, &default, true, &both).unwrap(), found("tip-of-backup/feature", Some("backup/feature")));
        let diverged = Stub { ancestors: &[], ..both };
        assert_eq!(held_commit(&default, &default, true, &diverged).unwrap(), found("tip-of-backup/HEAD", Some("backup/HEAD")));
        let label = |tip| Base::Commit { hash: "0123456789abcdef".into(), tip, via: Some("backup/HEAD".into()) }.label();
        assert_eq!((label(true), label(false)), ("tip 0123456789ab of backup/HEAD".to_string(), "merge base 0123456789ab of backup/HEAD".to_string()));
        assert!(mode_refusal("tip").is_none() && mode_refusal("merge-base").is_none());
        assert_eq!(mode_refusal("head").unwrap(), "GATE_SDK_APPEND_ONLY_BASE_MODE must be merge-base|tip (got 'head')");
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
