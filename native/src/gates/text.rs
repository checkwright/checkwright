// spec: gate-sdk/SPEC.md §check-text — one caller-named text judged against the shapes, the maximum
// length and the uppercase allowance one id names in a shape list; no knob, registry or repository
use crate::deny_terms::{self, Arity, Attrs, Grammar, Key};
use crate::ere::Ere;
use crate::exit::{self, Fault};
use std::io::Read;

const NAME: &str = "check-text";

const USAGE: &str = "usage: check-text --shapes <file> --id <id> [<text-file>] — the text from stdin when no file is named; \
exit 0 it fits, 1 a check failed, 2 usage, 3 an unreadable or malformed shape list. The list: '# rule: <id>' opens an id, \
'# rule-max: <n>' and '# rule-upper: <term>...' qualify it, and each live line under it is one POSIX ERE shape \
(gate-sdk/SPEC.md §check-text)";

// spec: gate-sdk/SPEC.md §check-text — an id is an argument a caller types, never a finding class
const TEXT_LIST: Grammar = Grammar {
    id_ok: caller_id,
    id_shape: "[A-Za-z][A-Za-z0-9_-]*",
    reserved: &[],
    keys: &[
        Key { name: "max", arity: Arity::Single, valid: positive },
        Key { name: "upper", arity: Arity::List, valid: deny_terms::has_word },
    ],
};

fn caller_id(s: &str) -> bool {
    let mut b = s.bytes();
    b.next().is_some_and(|c| c.is_ascii_alphabetic()) && b.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

fn positive(v: &str) -> bool {
    !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit()) && v.parse::<usize>().is_ok_and(|n| n > 0)
}

struct Request {
    shapes: String,
    id: String,
    text: Option<String>,
}

// spec: gate-sdk/SPEC.md §check-text — a missing, repeated or unknown option and a second text
// file are usage
fn request(args: &[String]) -> Result<Request, Fault> {
    let (mut shapes, mut id, mut text) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() {
            "--shapes" => &mut shapes,
            "--id" => &mut id,
            s if s.starts_with('-') => return Err(Fault::usage(format!("unknown option {}", s))),
            _ => {
                if text.replace(a.clone()).is_some() {
                    return Err(Fault::usage("more than one text file"));
                }
                continue;
            }
        };
        let Some(v) = it.next() else { return Err(Fault::usage(format!("{} takes a value", a))) };
        if slot.replace(v.clone()).is_some() {
            return Err(Fault::usage(format!("{} given twice", a)));
        }
    }
    let shapes = shapes.ok_or_else(|| Fault::usage("--shapes <file> is required"))?;
    let id = id.ok_or_else(|| Fault::usage("--id <id> is required"))?;
    Ok(Request { shapes, id, text })
}

struct Judged {
    shapes: Vec<(String, Ere)>,
    max: Option<usize>,
    upper: Vec<String>,
}

// spec: gate-sdk/SPEC.md §check-text — an unreadable or malformed list is input, naming the file and
// line; an id the list does not define is the caller's
fn read_list(file: &str, id: &str) -> Result<Judged, Fault> {
    let bytes = std::fs::read(file).map_err(|e| Fault::input(format!("cannot read the shape list {}: {}", file, e)))?;
    let text = String::from_utf8(bytes).map_err(|_| Fault::input(format!("{}: the shape list is not UTF-8", file)))?;
    let mut attrs = Attrs::new();
    let lines = deny_terms::parse_lines(&text, &TEXT_LIST, &mut attrs)
        .map_err(|bad| Fault::input(deny_terms::described(file, bad, &TEXT_LIST)))?;
    let at = |line: usize, what: &str| Fault::input(format!("{}:{}: {} (gate-sdk/SPEC.md §check-text)", file, line, what));
    let mut shapes = Vec::new();
    for (line, body, owner) in lines {
        let Some(owner) = owner else { return Err(at(line, "a shape before any '# rule:' line")) };
        let re = Ere::compile(&body).map_err(|_| at(line, "a shape that is not a valid ERE"))?;
        if owner == id {
            shapes.push((body, re));
        }
    }
    let Some(mine) = attrs.get(id) else {
        return Err(Fault::usage(format!("{} defines no id {}", file, id)));
    };
    let max = mine.get("max").and_then(|v| v.first()).and_then(|v| v.parse().ok());
    let upper = mine.get("upper").map(|v| v.iter().flat_map(|w| w.split_whitespace().map(String::from)).collect()).unwrap_or_default();
    Ok(Judged { shapes, max, upper })
}

// spec: gate-sdk/SPEC.md §check-text — the file when named, else stdin; a text file that cannot be
// read is the caller's
fn read_text(file: Option<&str>) -> Result<Vec<u8>, Fault> {
    let mut bytes = Vec::new();
    match file {
        Some(f) => bytes = std::fs::read(f).map_err(|e| Fault::usage(format!("cannot read the text file {}: {}", f, e)))?,
        None => {
            std::io::stdin().read_to_end(&mut bytes).map_err(|e| Fault::input(format!("cannot read stdin: {}", e)))?;
        }
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
    }
    Ok(bytes)
}

// spec: gate-sdk/SPEC.md §check-text — each occurrence of a term bounded on both sides by a
// character that is no letter or digit, an end of the text counting as one, is lowercased
fn lowered(text: &str, terms: &[String]) -> String {
    let mut out: Vec<char> = text.chars().collect();
    for term in terms {
        let t: Vec<char> = term.chars().collect();
        if t.is_empty() {
            continue;
        }
        let mut i = 0;
        while i + t.len() <= out.len() {
            let bounded = (i == 0 || !out[i - 1].is_alphanumeric())
                && out.get(i + t.len()).map_or(true, |c| !c.is_alphanumeric());
            if bounded && out[i..i + t.len()] == t[..] {
                let low: Vec<char> = term.to_lowercase().chars().collect();
                let n = low.len();
                out.splice(i..i + t.len(), low);
                i += n;
            } else {
                i += 1;
            }
        }
    }
    out.into_iter().collect()
}

// spec: gate-sdk/SPEC.md §check-text — every failing check's `<id>: <why>`, so one run names every
// defect; text that is not UTF-8 judges nothing else
fn findings(id: &str, bytes: &[u8], j: &Judged) -> Vec<String> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return vec![format!("{}: the text is not UTF-8", id)];
    };
    let mut out = Vec::new();
    let n = text.chars().count();
    if let Some(m) = j.max.filter(|m| n > *m) {
        out.push(format!("{}: {} characters, over the max {}", id, n, m));
    }
    let judged = lowered(text, &j.upper);
    for (shape, re) in &j.shapes {
        if !re.is_match(&judged) {
            out.push(format!("{}: does not match {}", id, shape));
        }
    }
    out
}

pub fn run(args: &[String]) -> i32 {
    if args.is_empty() {
        println!("TEXT: clean (not applicable: no shape list named)");
        return 0;
    }
    match judge(args) {
        Ok(code) => code,
        Err(f) => {
            eprintln!("{}: {}", NAME, f);
            if f.kind == exit::Kind::Usage {
                eprintln!("{}", USAGE);
            }
            f.status()
        }
    }
}

fn judge(args: &[String]) -> Result<i32, Fault> {
    let r = request(args)?;
    let j = read_list(&r.shapes, &r.id)?;
    let bytes = read_text(r.text.as_deref())?;
    let found = findings(&r.id, &bytes, &j);
    if found.is_empty() {
        println!("TEXT: clean (the text fits id {}: {} shape(s), {})", r.id, j.shapes.len(), match j.max {
            Some(m) => format!("max {}", m),
            None => "no max".to_string(),
        });
        return Ok(0);
    }
    for f in &found {
        println!("{}", f);
    }
    println!("  help: reword the text to fit id {}'s shapes and max in {} (gate-sdk/SPEC.md §check-text)", r.id, r.shapes);
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(text: &str, id: &str) -> Result<Judged, Fault> {
        static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("check-text-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        let f = dir.join("shapes.list");
        std::fs::write(&f, text).expect("cannot write the scratch list");
        let got = read_list(&f.display().to_string(), id);
        let _ = std::fs::remove_dir_all(&dir);
        got
    }

    const TITLE: &str = "# rule: title-shape\n# rule-max: 100\n# rule-upper: Rust\n^[a-z0-9-]+: [a-z]\n";

    #[test]
    fn a_long_title_that_fits_the_shape_names_its_length_alone() {
        let j = list(TITLE, "title-shape").unwrap();
        let long = format!("gate-sdk: {}", "x".repeat(262));
        assert_eq!(findings("title-shape", long.as_bytes(), &j), vec!["title-shape: 272 characters, over the max 100"]);
    }

    #[test]
    fn a_listed_term_is_lowered_only_where_it_stands_alone() {
        let j = list(TITLE, "title-shape").unwrap();
        assert!(findings("title-shape", b"gate-sdk: Rust port", &j).is_empty());
        assert_eq!(findings("title-shape", b"gate-sdk: Port", &j), vec!["title-shape: does not match ^[a-z0-9-]+: [a-z]"]);
        assert_eq!(findings("title-shape", b"gate-sdk: Rustacean port", &j).len(), 1);
        assert_eq!(lowered("Rust", &["Rust".into()]), "rust");
    }

    #[test]
    fn every_failing_check_prints_and_bad_utf8_judges_nothing_else() {
        let j = list("# rule: t\n# rule-max: 3\n^a\n^b\n", "t").unwrap();
        assert_eq!(findings("t", b"cccc", &j).len(), 3);
        assert_eq!(findings("t", &[0xff, 0xfe], &j), vec!["t: the text is not UTF-8"]);
        assert_eq!(findings("t", "ab\u{e9}".as_bytes(), &j).len(), 1);
    }

    #[test]
    fn a_malformed_list_is_input_and_an_undefined_id_is_the_callers() {
        for bad in ["# rule-max: 1\n# rule: t\n", "# rule: t\n# rule-min: 1\n", "# rule: t\n# rule-max: 1\n# rule-max: 2\n", "# rule: t\n(\n", "^a\n# rule: t\n", "# rule: 9t\n", "# rule: t\n# rule-max: 0\n"] {
            assert_eq!(list(bad, "t").err().map(|f| f.kind), Some(exit::Kind::Input), "{:?}", bad);
        }
        assert_eq!(list("# rule: t\n^a\n", "u").err().map(|f| f.kind), Some(exit::Kind::Usage));
        assert!(list("# rule: t\n", "t").is_ok());
    }

    #[test]
    fn the_request_refuses_a_missing_repeated_or_unknown_option() {
        let v = |a: &[&str]| request(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>()).map(|r| (r.shapes, r.id, r.text));
        assert_eq!(v(&["--shapes", "s", "--id", "i", "t.txt"]).unwrap(), ("s".into(), "i".into(), Some("t.txt".into())));
        assert_eq!(v(&["--id", "i", "--shapes", "s"]).unwrap().2, None);
        for bad in [&["--shapes", "s"][..], &["--shapes", "s", "--id", "i", "--id", "j"], &["--shapes", "s", "--id", "i", "--max", "3"], &["--shapes", "s", "--id"], &["--shapes", "s", "--id", "i", "-"], &["--shapes", "s", "--id", "i", "a", "b"]] {
            assert_eq!(v(bad).err().map(|f| f.kind), Some(exit::Kind::Usage), "{:?}", bad);
        }
    }
}
