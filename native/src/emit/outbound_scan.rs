// spec: delegation-kit/SPEC.md §A caller-given workspace — the outbound scan: the adapter's lists
// judge the prompt, every recorded file's bytes and every entry's path, in process, after the record
// and before the outbound check
use crate::deny_terms::{self, Attrs, Grammar, Rule};
use crate::gzip;
use std::collections::{BTreeSet, HashSet};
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

// spec: delegation-kit/SPEC.md §A caller-given workspace — one file's content records: its raw bytes,
// then a gzip stream's why or its inner format and its lines, else the format a file cannot be read in
fn file(lists: &Lists, bytes: &[u8], path: &str, shown: &str, cap: usize, out: &mut Vec<String>) {
    content(lists, bytes, Some(path), &format!("file:{}", shown), out);
    if !bytes.starts_with(gzip::MAGIC) {
        if let Some(f) = gzip::format(bytes) {
            out.push(format!("file:{}: compressed ({})", shown, f));
        }
        return;
    }
    match gzip::inflate(bytes, cap) {
        Err(why) => out.push(format!("file:{}: gzip ({})", shown, why)),
        Ok(stream) => {
            if let Some(f) = gzip::format(&stream) {
                out.push(format!("file:{}: compressed ({})", shown, f));
            }
            content(lists, &stream, Some(path), &format!("gzip:{}", shown), out);
        }
    }
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the prompt's records, then each entry's
// in snapshot byte order, path before content; a file read once loses its content records where
// `exempt` holds its bytes public, and a read failure or unhashed bytes fail closed, unrecorded
pub fn scan(lists: &Lists, prompt: &[u8], root: &Path, entries: &[Listed], cap: usize, exempt: &mut dyn FnMut(&[u8]) -> Result<bool, String>) -> Result<Vec<String>, String> {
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
        let mut found = Vec::new();
        file(lists, &bytes, e.path, &shown, cap, &mut found);
        if found.is_empty() || !exempt(&bytes)? {
            out.extend(found);
        }
    }
    Ok(out)
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — a declared public ref, resolved once per
// run: the repository it is read from, its spelling as declared, and the object it named
struct PublicRef {
    repo: String,
    shown: String,
    oid: String,
    reachable: Option<HashSet<String>>,
}

// spec: delegation-kit/SPEC.md §A caller-given workspace — the content exemption: every declared ref
// resolves before any byte is judged, and reachability is read only on a hit, once per ref
pub struct Exemption {
    refs: Vec<PublicRef>,
}

fn git_line(out: Vec<u8>) -> String {
    String::from_utf8_lossy(&out).trim().to_string()
}

// spec: delegation-kit/SPEC.md §Layout and configuration — a public ref splits at its last `:`
// into a repository and a full name under `refs/remotes/`, neither empty
pub fn public_ref(declared: &str) -> Option<(&str, &str)> {
    declared.rsplit_once(':').filter(|(repo, name)| !repo.is_empty() && name.len() > "refs/remotes/".len() && name.starts_with("refs/remotes/"))
}

impl Exemption {
    pub fn resolved(toplevel: &str, declared: &[String]) -> Result<Exemption, String> {
        let mut refs = Vec::new();
        for d in declared {
            let (repo, name) = public_ref(d).ok_or_else(|| format!("the ref {} is not <repository>:refs/remotes/<ref>", d))?;
            let repo = crate::walk::abs_against(toplevel, repo);
            let oid = super::foreign_run::git(Path::new(&repo), &["rev-parse", "--verify", "--quiet", name]).map(git_line).unwrap_or_default();
            if oid.is_empty() {
                return Err(format!("the ref {} does not resolve", d));
            }
            refs.push(PublicRef { repo, shown: d.clone(), oid, reachable: None });
        }
        Ok(Exemption { refs })
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — whether bytes, hashed as a git blob in a
    // ref's repository, name a blob reachable from that ref; a hash is taken once per repository
    pub fn holds(&mut self, bytes: &[u8]) -> Result<bool, String> {
        let mut hashed: Vec<(String, String)> = Vec::new();
        for r in &mut self.refs {
            let blob = match hashed.iter().find(|(repo, _)| *repo == r.repo) {
                Some((_, h)) => h.clone(),
                None => {
                    let h = git_line(super::foreign_run::git_fed(Path::new(&r.repo), &["hash-object", "--stdin"], bytes)?);
                    hashed.push((r.repo.clone(), h.clone()));
                    h
                }
            };
            if r.reachable.is_none() {
                let listed = super::foreign_run::git(Path::new(&r.repo), &["rev-list", "--objects", &r.oid]).map_err(|e| format!("{}: {}", r.shown, e))?;
                r.reachable = Some(String::from_utf8_lossy(&listed).lines().filter_map(|l| l.split(' ').next()).map(String::from).collect());
            }
            if r.reachable.as_ref().is_some_and(|set| set.contains(&blob)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gzip::tests::CAP;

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

    // spec: delegation-kit/SPEC.md §A caller-given workspace — an exempt file's bytes are unjudged
    // while the prompt and every path string still are
    #[test]
    fn an_exempt_file_is_skipped_and_the_prompt_and_its_path_are_judged() {
        let l = listed("", "# rule: E\n# rule-exempt: legal/*\nsecret\n");
        let hits = |line: &[u8], path: Option<&str>| ids(&l, line, path).into_iter().collect::<Vec<_>>();
        assert!(hits(b"a secret", Some("legal/terms.md")).is_empty());
        assert_eq!(hits(b"a secret", Some("doc.md")), vec!["E"]);
        assert_eq!(hits(b"a secret", None), vec!["E"]);
        assert_eq!(hits(b"legal/secret.md", None), vec!["E"]);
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
        let none = &mut |_: &[u8]| Ok(false);
        assert_eq!(scan(&l, b"", &dir, &entry(held), CAP, none).expect("a scan"), vec!["name:acme.txt: [TEXT-DENIED]", "file:acme.txt:1: [TEXT-DENIED]"]);
        assert_eq!(scan(&l, b"", &dir, &entry("0"), CAP, none).err().as_deref(), Some("acme.txt changed after the record"));
        std::fs::remove_file(dir.join("acme.txt")).expect("remove");
        assert!(scan(&l, b"", &dir, &entry(held), CAP, none).err().is_some_and(|e| e.starts_with("cannot read acme.txt: ")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §A caller-given workspace — a gzip file's raw bytes and its stream
    // are both judged, a stream that does not read through or opens with a format is a hit, another
    // format's file is a hit by its leading bytes, and an exempt file loses every content record
    #[test]
    fn a_compressed_file_is_read_through_or_refused_and_an_exempt_one_loses_its_records() {
        let l = listed("acmecorp\n", "");
        let mut out = Vec::new();
        file(&l, gzip::tests::ACME, "a.gz", "a.gz", CAP, &mut out);
        assert_eq!(out, vec!["gzip:a.gz:2: [TEXT-DENIED]"]);
        let mut truncated = Vec::new();
        file(&l, &gzip::tests::ACME[..20], "t.gz", "t.gz", CAP, &mut truncated);
        assert_eq!(truncated, vec!["file:t.gz: gzip (truncated)"]);
        let mut inner = Vec::new();
        file(&l, gzip::tests::ZIPPED, "z.gz", "z.gz", CAP, &mut inner);
        assert_eq!(inner, vec!["file:z.gz: compressed (zip)"]);
        let mut zip = Vec::new();
        file(&l, b"PK\x03\x04acmecorp\n", "a.zip", "a.zip", CAP, &mut zip);
        assert_eq!(zip, vec!["file:a.zip:1: [TEXT-DENIED]", "file:a.zip: compressed (zip)"]);
        let dir = crate::scratch::temp(format!("checkwright-outbound-exempt.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        std::fs::write(dir.join("t.gz"), &gzip::tests::ACME[..20]).expect("write");
        let hash = crate::sha256::hex(&gzip::tests::ACME[..20]);
        let entries = [Listed { path: "t.gz", hash: Some(&hash) }];
        let mut asked = 0;
        let mut exempt = |b: &[u8]| {
            asked += 1;
            Ok(b == &gzip::tests::ACME[..20])
        };
        assert_eq!(scan(&l, b"", &dir, &entries, CAP, &mut exempt).expect("a scan"), Vec::<String>::new());
        assert_eq!(asked, 1, "the exemption was asked of a file that did not hit, or not asked");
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

    // spec: delegation-kit/SPEC.md §Layout and configuration — the knob check and the resolver split
    // a public ref alike, at its last `:`, and both refuse an empty repository or ref name
    #[test]
    fn a_public_ref_needs_a_repository_and_a_name_under_refs_remotes() {
        assert_eq!(public_ref("c:/up:refs/remotes/origin/main"), Some(("c:/up", "refs/remotes/origin/main")));
        for bad in [":refs/remotes/origin/main", "up:refs/remotes/", "up:refs/heads/main", "refs/remotes/origin/main"] {
            assert_eq!(public_ref(bad), None, "{}", bad);
        }
        let none = Exemption::resolved("/", &["up:refs/remotes/".to_string()]).err().unwrap_or_default();
        assert_eq!(none, "the ref up:refs/remotes/ is not <repository>:refs/remotes/<ref>");
    }
}
