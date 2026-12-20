// spec: delegation-kit/SPEC.md §A caller-given workspace — the outbound scan: the adapter's lists
// judge the prompt, every recorded file's bytes and every entry's path, in process, after the record
// and before the outbound check
use crate::deny_terms::{self, Attrs, Grammar, Rule};
use std::collections::BTreeSet;
use std::path::Path;

// spec: gate-sdk/SPEC.md §check-tree-terms — the id a hit takes when no `# rule:` line names one
const DEFAULT_ID: &str = crate::gates::tree_terms::DEFAULT_ID;

// spec: delegation-kit/SPEC.md §A caller-given workspace — an adapter's lists, read whole before any
// byte is judged: each term with its id, and each pattern compiled under its id's attributes
pub struct Lists {
    terms: Vec<(Vec<u8>, Option<String>)>,
    rules: Vec<Rule>,
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — one snapshot entry as the scan reads it:
// its relative path, and for a regular file the hash its record line carries
pub struct Listed<'a> {
    pub path: &'a str,
    pub hash: Option<&'a str>,
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — every list a knob names is required: an
// absent, irregular, unreadable or malformed list fails closed, and so does one with no live line
fn read_list(toplevel: &str, named: &str, g: &Grammar, attrs: &mut Attrs) -> Result<Vec<(usize, String, Option<String>)>, String> {
    let at = crate::walk::abs_against(toplevel, named);
    let p = Path::new(&at);
    match std::fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(format!("the list {} is absent", named)),
        Err(e) => return Err(format!("cannot read the list {}: {}", named, e)),
        Ok(_) if !p.is_file() => return Err(format!("the list {} is not a regular file", named)),
        Ok(_) => {}
    }
    let text = std::fs::read_to_string(p).map_err(|e| format!("cannot read the list {}: {}", named, e))?;
    let live = deny_terms::parse_lines(&text, g, attrs).map_err(|bad| deny_terms::described(named, bad, g))?;
    if live.is_empty() {
        return Err(format!("the list {} holds no live line", named));
    }
    Ok(live)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — `None` where the adapter names no list, so
// a run without one is the run it was before the scan
pub fn lists(toplevel: &str, terms: &[String], patterns: &[String]) -> Result<Option<Lists>, String> {
    if terms.is_empty() && patterns.is_empty() {
        return Ok(None);
    }
    let mut out = Lists { terms: Vec::new(), rules: Vec::new() };
    for named in terms {
        for (_, text, id) in read_list(toplevel, named, &deny_terms::TERMS, &mut Attrs::new())? {
            out.terms.push((text.into_bytes(), id));
        }
    }
    let mut attrs = Attrs::new();
    let mut read = Vec::new();
    for named in patterns {
        for (line, text, id) in read_list(toplevel, named, &deny_terms::PATTERNS, &mut attrs)? {
            read.push((named, line, text, id));
        }
    }
    for (named, line, text, id) in read {
        out.rules.push(Rule::compile(&text, id, &attrs).map_err(|e| format!("{}:{}: {}", named, line, e))?);
    }
    Ok(Some(out))
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the ids hitting one line, ordered: a term
// by the word rule, a pattern under an id whose scope reaches the subject, `None` judging no path
fn ids<'a>(lists: &'a Lists, line: &[u8], path: Option<&str>) -> BTreeSet<&'a str> {
    let mut out = BTreeSet::new();
    for (term, id) in &lists.terms {
        if crate::gates::tree_terms::word_hit(line, term) {
            out.insert(id.as_deref().unwrap_or(DEFAULT_ID));
        }
    }
    for r in lists.rules.iter().filter(|r| r.reaches(path) && r.hits(line)) {
        out.insert(r.id.as_deref().unwrap_or(DEFAULT_ID));
    }
    out
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a line ends at `\n`, and a final line
// with none still counts; each record names its subject, its 1-based line and the id
fn content(lists: &Lists, bytes: &[u8], path: Option<&str>, subject: &str, out: &mut Vec<String>) {
    let mut lines: Vec<&[u8]> = bytes.split(|b| *b == b'\n').collect();
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    for (i, line) in lines.into_iter().enumerate() {
        for id in ids(lists, line, path) {
            out.push(format!("{}:{}: [{}]", subject, i + 1, id));
        }
    }
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the scan's records in order: the prompt's,
// then each entry's in the snapshot's byte order, its path before its content; a file is read once,
// and a read failure or bytes its record line does not hash fail closed with no record kept
pub fn scan(lists: &Lists, prompt: &[u8], root: &Path, entries: &[Listed]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    content(lists, prompt, None, "prompt", &mut out);
    for e in entries.iter().filter(|e| e.path != ".") {
        let shown = super::foreign_run::one_line(e.path);
        for id in ids(lists, e.path.as_bytes(), None) {
            out.push(format!("name:{}: [{}]", shown, id));
        }
        let Some(hash) = e.hash else { continue };
        let bytes = std::fs::read(root.join(e.path)).map_err(|err| format!("cannot read {}: {}", shown, err))?;
        if crate::sha256::hex(&bytes) != hash {
            return Err(format!("{} changed after the record", shown));
        }
        content(lists, &bytes, Some(e.path), &format!("file:{}", shown), &mut out);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(terms: &str, patterns: &str) -> Lists {
        let mut attrs = Attrs::new();
        let terms = deny_terms::parse_with(terms, &deny_terms::TERMS, &mut Attrs::new()).expect("terms");
        let patterns = deny_terms::parse_with(patterns, &deny_terms::PATTERNS, &mut attrs).expect("patterns");
        Lists {
            terms: terms.into_iter().map(|(t, id)| (t.into_bytes(), id)).collect(),
            rules: patterns.into_iter().map(|(p, id)| Rule::compile(&p, id, &attrs).expect("compiles")).collect(),
        }
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a term hits by the word rule with ASCII
    // case folded, every id on a line is recorded once in order, and a final line without `\n` counts
    #[test]
    fn a_line_records_each_id_hitting_it_once_in_order() {
        let l = listed("acme\n# rule: B-ID\nwidget\n", "# rule: A-ID\nw[a-z]+t\n");
        let mut out = Vec::new();
        content(&l, b"no hit\nACME widget\nacmes\n\xffwidget", None, "prompt", &mut out);
        assert_eq!(out, vec!["prompt:2: [A-ID]", "prompt:2: [B-ID]", "prompt:2: [TEXT-DENIED]", "prompt:4: [A-ID]", "prompt:4: [B-ID]"]);
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a scoped id judges only a file its glob
    // matches, never the prompt or a path, and an excused span passes
    #[test]
    fn a_scoped_id_judges_only_its_files_and_an_excused_span_passes() {
        let l = listed("", "# rule: S\n# rule-scope: *.md\nsecret\n# rule: U\n# rule-except: user-0\nuser-[0-9]+\n");
        let hits = |line: &[u8], path: Option<&str>| ids(&l, line, path).into_iter().collect::<Vec<_>>();
        assert_eq!(hits(b"a secret", Some("doc.md")), vec!["S"]);
        assert!(hits(b"a secret", Some("doc.txt")).is_empty() && hits(b"a secret", None).is_empty());
        assert!(hits(b"as user-0", None).is_empty());
        assert_eq!(hits(b"as user-01", None), vec!["U"]);
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — the scan judges the bytes the record
    // hashed: a file changed after the record, or gone, fails closed, and a path's record precedes
    // its content's
    #[test]
    fn a_file_whose_bytes_left_its_record_fails_closed() {
        let dir = crate::scratch::temp(format!("checkwright-outbound-scan.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        std::fs::write(dir.join("acme.txt"), "acme\n").expect("write");
        let l = listed("acme\n", "");
        let hash = crate::sha256::hex(b"acme\n");
        fn entry(hash: &str) -> [Listed<'_>; 2] {
            [Listed { path: ".", hash: None }, Listed { path: "acme.txt", hash: Some(hash) }]
        }
        let held = hash.as_str();
        assert_eq!(scan(&l, b"", &dir, &entry(held)).expect("a scan"), vec!["name:acme.txt: [TEXT-DENIED]", "file:acme.txt:1: [TEXT-DENIED]"]);
        assert_eq!(scan(&l, b"", &dir, &entry("0")).err().as_deref(), Some("acme.txt changed after the record"));
        std::fs::remove_file(dir.join("acme.txt")).expect("remove");
        assert!(scan(&l, b"", &dir, &entry(held)).err().is_some_and(|e| e.starts_with("cannot read acme.txt: ")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — every list a knob names is required
    #[test]
    fn a_named_list_absent_empty_malformed_or_refused_fails_closed() {
        let dir = crate::scratch::temp(format!("checkwright-outbound-lists.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).expect("scratch");
        let top = dir.display().to_string();
        std::fs::write(dir.join("ok.list"), "acme\n").expect("write");
        std::fs::write(dir.join("empty.list"), "# only a comment\n\n").expect("write");
        std::fs::write(dir.join("bad.list"), "# rule: lower\nacme\n").expect("write");
        std::fs::write(dir.join("gnu.ere"), "fine\n\\bacme\\b\n").expect("write");
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(lists(&top, &[], &[]).expect("no list").is_none());
        assert!(lists(&top, &s(&["ok.list"]), &[]).expect("a list").is_some());
        let err = |t: &[&str], p: &[&str]| lists(&top, &s(t), &s(p)).err().unwrap_or_default();
        assert_eq!(err(&["ok.list", "absent.list"], &[]), "the list absent.list is absent");
        assert_eq!(err(&["sub"], &[]), "the list sub is not a regular file");
        assert_eq!(err(&[], &["empty.list"]), "the list empty.list holds no live line");
        assert!(err(&["bad.list"], &[]).starts_with("bad.list:1: a '# rule:' line whose id"), "{}", err(&["bad.list"], &[]));
        let gnu = err(&["ok.list"], &["gnu.ere"]);
        assert!(gnu.starts_with("gnu.ere:2: '\\b' is a GNU regex extension"), "{}", gnu);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
