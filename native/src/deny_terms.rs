// spec: gate-sdk/SPEC.md §The deny-term list — the one reader of a literal-term list and of the
// `# rule:` ids and attribute lines an ERE pattern file shares with it; each reading gate owns its
// own matcher
use crate::exit::Fault;
use crate::walk;
use std::collections::BTreeMap;

pub const KNOB: &str = "GATE_SDK_DENY_TERMS";

const RULE_LEAD: &str = "# rule:";
const ATTR_LEAD: &str = "# rule-";

// spec: gate-sdk/SPEC.md §The deny-term list — a live entry, the `# rule:` id in force above it
// and its 1-based position among the live entries of the lists in the order they were read
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub text: String,
    pub id: Option<String>,
    pub position: usize,
}

impl Entry {
    pub fn id_or<'a>(&'a self, default: &'a str) -> &'a str {
        self.id.as_deref().unwrap_or(default)
    }
}

// spec: gate-sdk/SPEC.md §The deny-term list — whether an attribute key may repeat under one id
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    List,
    Single,
}

// spec: gate-sdk/SPEC.md §The deny-term list — one key a reader takes, with the values it accepts
pub struct Key {
    pub name: &'static str,
    pub arity: Arity,
    pub valid: fn(&str) -> bool,
}

// spec: gate-sdk/SPEC.md §The deny-term list — what one reader takes: its id grammar, spelled for
// the refusal, the ids it refuses, and its attribute keys
pub struct Grammar {
    pub id_ok: fn(&str) -> bool,
    pub id_shape: &'static str,
    pub reserved: &'static [&'static str],
    pub keys: &'static [Key],
}

// spec: gate-sdk/SPEC.md §The lexicon — the ids check-tree-terms records a lexicon finding under
pub const RETIRED_ID: &str = "TERM-RETIRED";
pub const COLLISION_ID: &str = "TERM-COLLISION";
pub const OVERLAP_ID: &str = "TERM-OVERLAP";

// spec: gate-sdk/SPEC.md §The deny-term list — the lexicon's ids, which no list read beside the
// lexicon may name
const LEXICON_IDS: &[&str] = &[RETIRED_ID, COLLISION_ID, OVERLAP_ID];

// spec: gate-sdk/SPEC.md §check-binary-strings — a shape list's grammar: class ids, none reserved,
// no attribute key
pub const CLASS: Grammar =
    Grammar { id_ok: crate::sarif::is_class, id_shape: "[A-Z][A-Z0-9_-]*", reserved: &[], keys: &[] };

// spec: gate-sdk/SPEC.md §The deny-term list — a term list's grammar: class ids but the lexicon's,
// no attribute key
pub const TERMS: Grammar = Grammar { reserved: LEXICON_IDS, ..CLASS };

// spec: gate-sdk/SPEC.md §check-commit-msg — an ERE pattern file's grammar: class ids but the
// lexicon's, and the two list-valued keys that narrow an id's patterns
pub const PATTERNS: Grammar = Grammar {
    id_ok: crate::sarif::is_class,
    id_shape: "[A-Z][A-Z0-9_-]*",
    reserved: LEXICON_IDS,
    keys: &[
        Key { name: "except", arity: Arity::List, valid: valid_ere },
        Key { name: "scope", arity: Arity::List, valid: valid_scope },
        Key { name: "exempt", arity: Arity::List, valid: valid_exempt },
    ],
};

fn valid_ere(v: &str) -> bool {
    crate::ere::Ere::compile(v).is_ok()
}

fn valid_scope(v: &str) -> bool {
    has_word(v) && !negated(v)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — a glob opening with `!` matches no path, since the
// matcher takes the byte literally, so a path-glob key refuses a value holding one
fn negated(v: &str) -> bool {
    v.split_whitespace().any(|g| g.starts_with('!'))
}

// spec: gate-sdk/SPEC.md §check-commit-msg — an exempt glob is refused where it could match no
// repository-relative path or names the whole tree: rooted in either dialect, `.` or `..`
fn valid_exempt(v: &str) -> bool {
    let unreachable = |g: &str| {
        let b = g.as_bytes();
        let drive = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
        walk::path_root(g).is_some() || drive || g == "." || g == ".."
    };
    valid_scope(v) && !v.split_whitespace().any(unreachable)
}

pub fn has_word(v: &str) -> bool {
    v.split_whitespace().next().is_some()
}

// spec: gate-sdk/SPEC.md §The deny-term list — each id's attribute values, by key, in line order,
// gathered across every list one reader reads
pub type Attrs = BTreeMap<String, BTreeMap<&'static str, Vec<String>>>;

// spec: gate-sdk/SPEC.md §The deny-term list — a malformed line: its 1-based number and what is
// wrong with it, never its text
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bad {
    pub line: usize,
    pub why: Why,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Id,
    Reserved,
    Orphan,
    Key,
    Value,
    Repeat,
}

fn blank(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\r'
}

// spec: gate-sdk/SPEC.md §The deny-term list — one list read under a reader's grammar: its live
// entries, and each attribute line's values added to `attrs` under the id in force above it
pub fn parse_with(text: &str, g: &Grammar, attrs: &mut Attrs) -> Result<Vec<(String, Option<String>)>, Bad> {
    Ok(parse_lines(text, g, attrs)?.into_iter().map(|(_, body, id)| (body, id)).collect())
}

// spec: gate-sdk/SPEC.md §check-text — `parse_with` with each live entry's 1-based line, and every
// id a `# rule:` line opens keyed in `attrs`, so a reader can tell an id the list defines
pub fn parse_lines(text: &str, g: &Grammar, attrs: &mut Attrs) -> Result<Vec<(usize, String, Option<String>)>, Bad> {
    let mut id: Option<String> = None;
    let mut out = Vec::new();
    for (i, line) in crate::fresh::file_lines(text).into_iter().enumerate() {
        let bad = |why| Bad { line: i + 1, why };
        let body = line.trim_matches(blank);
        if let Some(rest) = body.strip_prefix(RULE_LEAD) {
            let token = rest.trim_matches(blank);
            if !(g.id_ok)(token) {
                return Err(bad(Why::Id));
            }
            if g.reserved.contains(&token) {
                return Err(bad(Why::Reserved));
            }
            attrs.entry(token.to_string()).or_default();
            id = Some(token.to_string());
            continue;
        }
        if let Some(rest) = body.strip_prefix(ATTR_LEAD) {
            let Some(owner) = &id else { return Err(bad(Why::Orphan)) };
            let (name, value) = rest.split_once(':').ok_or(bad(Why::Key))?;
            let shaped = !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            let key = g.keys.iter().find(|k| shaped && k.name == name).ok_or(bad(Why::Key))?;
            let value = value.trim_matches(blank);
            if !(key.valid)(value) {
                return Err(bad(Why::Value));
            }
            let values = attrs.entry(owner.clone()).or_default().entry(key.name).or_default();
            if key.arity == Arity::Single && !values.is_empty() {
                return Err(bad(Why::Repeat));
            }
            values.push(value.to_string());
            continue;
        }
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        out.push((i + 1, body.to_string(), id.clone()));
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The deny-term list — a malformed line names its file and line, never the
// id, the value or its neighbours
pub fn malformed(file: &str, bad: Bad, g: &Grammar) -> Fault {
    Fault::refused(described(file, bad, g))
}

// spec: gate-sdk/SPEC.md §The deny-term list — the refusal's words under a reader's grammar, for
// a reader whose contract gives a bad list its own exit
pub fn described(file: &str, bad: Bad, g: &Grammar) -> String {
    let what = match bad.why {
        Why::Id => format!("a '# rule:' line whose id is not {}", g.id_shape),
        Why::Reserved => format!("a '# rule:' line naming an id the lexicon reserves, {}; rename the rule id", crate::output::list_phrase(g.reserved, "or")),
        Why::Orphan => "an attribute line before any '# rule:' line".to_string(),
        Why::Key => "an attribute line whose key this list does not take".to_string(),
        Why::Value => "an attribute line whose value its key refuses".to_string(),
        Why::Repeat => "a second line for a single-valued attribute under one id".to_string(),
    };
    format!("{}:{}: {} (gate-sdk/SPEC.md §The deny-term list)", file, bad.line, what)
}

// spec: gate-sdk/SPEC.md §check-commit-msg — one ERE pattern with its id's three narrowing
// attributes: the exceptions that excuse a span, the globs a scoped id's paths match, and the
// globs that carve paths out of it
pub struct Rule {
    pub re: crate::ere::Ere,
    pub id: Option<String>,
    except: Vec<crate::ere::Ere>,
    scope: Vec<String>,
    exempt: Vec<String>,
}

impl Rule {
    // spec: gate-sdk/SPEC.md §check-commit-msg — `Err` is the pattern refused at compile; each
    // exception already compiled once, when the list was read
    pub fn compile(pattern: &str, id: Option<String>, attrs: &Attrs) -> Result<Rule, crate::ere::EreError> {
        let re = crate::ere::Ere::compile(pattern)?;
        let of = |key: &str| -> Vec<String> {
            id.as_ref().and_then(|i| attrs.get(i)).and_then(|a| a.get(key)).cloned().unwrap_or_default()
        };
        let except = of("except").iter().filter_map(|x| crate::ere::Ere::compile(x).ok()).collect();
        let globs = |key: &str| -> Vec<String> {
            of(key).iter().flat_map(|v| v.split_whitespace().map(String::from).collect::<Vec<_>>()).collect()
        };
        let (scope, exempt) = (globs("scope"), globs("exempt"));
        Ok(Rule { re, id, except, scope, exempt })
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — a line hits when one span of the pattern is not
    // matched whole by an exception: leftmost-longest, then the next span after its end
    pub fn hits<S: AsRef<[u8]> + ?Sized>(&self, line: &S) -> bool {
        let line = line.as_ref();
        if self.except.is_empty() {
            return self.re.is_match(line);
        }
        self.re.find_all(line).into_iter().any(|(start, end)| {
            let span = &line[start..end];
            !self.except.iter().any(|x| x.find(span) == Some((0, span.len())))
        })
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — whether the id judges a path, `None` being a
    // commit message, which a scoped id never judges and an exemption never reaches
    pub fn reaches(&self, path: Option<&str>) -> bool {
        match path {
            Some(p) if self.exempt.iter().any(|g| walk::glob_match(g, p)) => false,
            _ if self.scope.is_empty() => true,
            None => false,
            Some(p) => self.scope.iter().any(|g| walk::glob_match(g, p)),
        }
    }
}

// spec: gate-sdk/SPEC.md §The deny-term list — the files the knob names, each optional
pub fn files() -> Result<Vec<String>, Fault> {
    walk::knob_words(KNOB).map_err(Fault::refused)
}

// spec: gate-sdk/SPEC.md §The deny-term list — every live term of the lists, in knob order
pub fn read(files: &[String]) -> Result<Vec<Entry>, Fault> {
    read_lists(files, "deny-term list", &TERMS)
}

// spec: gate-sdk/SPEC.md §check-binary-strings — a shape list shares the deny-term list's
// positions and optional-file split under its own grammar, its entries being EREs
pub fn read_lists(files: &[String], noun: &str, g: &Grammar) -> Result<Vec<Entry>, Fault> {
    let mut out: Vec<Entry> = Vec::new();
    for f in files {
        let Some(text) = crate::exit::read_optional(f, noun)? else {
            continue;
        };
        for (text, id) in parse_with(&text, g, &mut Attrs::new()).map_err(|bad| malformed(f, bad, g))? {
            out.push(Entry { text, id, position: out.len() + 1 });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Vec<(String, Option<String>)>, Bad> {
        parse_with(text, &TERMS, &mut Attrs::new())
    }

    #[test]
    fn a_rule_line_names_every_term_after_it_and_a_term_before_the_first_takes_none() {
        let got = parse("first\n\n# a comment\n# rule: CODE-1\n  second \t\n# rule: OTHER_ID\nthird\r\n").unwrap();
        assert_eq!(
            got,
            vec![
                ("first".to_string(), None),
                ("second".to_string(), Some("CODE-1".to_string())),
                ("third".to_string(), Some("OTHER_ID".to_string())),
            ]
        );
    }

    #[test]
    fn a_rule_line_whose_id_fails_the_class_grammar_is_named_by_its_line() {
        let id = |line| Err(Bad { line, why: Why::Id });
        assert_eq!(parse("a\n# rule: lower\nb\n"), id(2));
        assert_eq!(parse("# rule:\n"), id(1));
        assert_eq!(parse("# rule: TWO WORDS\n"), id(1));
    }

    // spec: gate-sdk/SPEC.md §The deny-term list — a term list and a pattern file refuse the
    // lexicon's ids exactly, at their line; a shape list reserves none
    #[test]
    fn the_lexicon_ids_are_refused_by_the_reserving_grammars_alone() {
        for g in [&TERMS, &PATTERNS] {
            let bad = |text: &str| parse_with(text, g, &mut Attrs::new()).map(|_| ()).map_err(|b| (b.line, b.why));
            assert_eq!(bad("a\n# rule: TERM-RETIRED\nb\n"), Err((2, Why::Reserved)));
            assert_eq!(bad("# rule: TERM-COLLISION\nb\n"), Err((1, Why::Reserved)));
            assert_eq!(bad("a\n\n# rule: TERM-OVERLAP\nb\n"), Err((3, Why::Reserved)));
            assert_eq!(bad("# rule: TERM-RETIRED-X\nb\n# rule: TERMS-RETIRED\nc\n"), Ok(()));
        }
        let shapes =
            parse_with("# rule: TERM-RETIRED\na\n# rule: TERM-COLLISION\nb\n# rule: TERM-OVERLAP\nc\n", &CLASS, &mut Attrs::new());
        assert_eq!(shapes.map(|v| v.len()), Ok(3));
        let said = described("f.list", Bad { line: 2, why: Why::Reserved }, &TERMS);
        assert!(said.starts_with("f.list:2: ") && said.contains("TERM-RETIRED, TERM-COLLISION or TERM-OVERLAP"), "{}", said);
        assert!(!said.contains("\nb"), "{}", said);
    }

    // spec: gate-sdk/SPEC.md §The deny-term list — an attribute binds to the id above it, a list
    // key repeating and a single one not, and is no live line
    #[test]
    fn attribute_lines_bind_to_the_id_above_and_count_no_position() {
        let mut attrs = Attrs::new();
        let got = parse_with(
            "p0\n# rule: A\n# rule-except: x+\np1\n# rule-except: y\n# rule-scope: *.md docs/*\n",
            &PATTERNS,
            &mut attrs,
        )
        .unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(attrs["A"]["except"], vec!["x+", "y"]);
        assert_eq!(attrs["A"]["scope"], vec!["*.md docs/*"]);
        let bad = |text: &str| parse_with(text, &PATTERNS, &mut Attrs::new()).map(|_| ()).map_err(|b| (b.line, b.why));
        assert_eq!(bad("# rule-except: x\n"), Err((1, Why::Orphan)));
        assert_eq!(bad("# rule: A\n# rule-max: 3\n"), Err((2, Why::Key)));
        assert_eq!(bad("# rule: A\n# rule-Except: x\n"), Err((2, Why::Key)));
        assert_eq!(bad("# rule: A\n# rule-except x\n"), Err((2, Why::Key)));
        assert_eq!(bad("# rule: A\n# rule-except: (\n"), Err((2, Why::Value)));
        assert_eq!(bad("# rule: A\n# rule-scope:\n"), Err((2, Why::Value)));
        assert_eq!(bad("# rule: A\n# rule-scope: !docs/*\n"), Err((2, Why::Value)));
        assert_eq!(bad("# rule: A\n# rule-scope: *.md !docs/*\n"), Err((2, Why::Value)));
        assert_eq!(bad("# rule: A\n# rule-scope: docs/a!b.md\n"), Ok(()));
        assert_eq!(parse("# rule: A\n# rule-except: x\n").map_err(|b| b.why), Err(Why::Key));
        let single = Grammar { keys: &[Key { name: "max", arity: Arity::Single, valid: has_word }], ..CLASS };
        let got = parse_with("# rule: A\n# rule-max: 1\n# rule-max: 1\n", &single, &mut Attrs::new());
        assert_eq!(got.map_err(|b| (b.line, b.why)), Err((3, Why::Repeat)));
        let said = described("f", Bad { line: 2, why: Why::Value }, &PATTERNS);
        assert!(said.starts_with("f:2: an attribute line whose value"));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — a span is excused only when an exception matches
    // it whole, and an empty scope reaches every path and the message
    #[test]
    fn an_exception_must_span_the_whole_match() {
        let mut attrs = Attrs::new();
        parse_with("# rule: U\n# rule-except: user-0\n", &PATTERNS, &mut attrs).unwrap();
        let r = Rule::compile("user-[0-9]+", Some("U".into()), &attrs).unwrap();
        assert!(!r.hits("as user-0 here"));
        assert!(r.hits("as user-01 here"));
        assert!(r.hits("user-0 and user-9"));
        assert!(r.reaches(None) && r.reaches(Some("a.txt")));
        assert!(!r.hits(&b"\xff user-0 \xfe"[..]) && r.hits(&b"\xff user-01 \xfe"[..]));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — an exempt glob carves a path out of an id's scope
    // and leaves a message judged as before
    #[test]
    fn an_exempt_path_is_unjudged_and_a_message_is_unaffected() {
        let rule = |text: &str| {
            let mut attrs = Attrs::new();
            parse_with(text, &PATTERNS, &mut attrs).unwrap();
            Rule::compile("x", Some("A".into()), &attrs).unwrap()
        };
        let open = rule("# rule: A\n# rule-exempt: docs/legal/* LICENSE\n");
        assert!(!open.reaches(Some("docs/legal/terms.md")) && !open.reaches(Some("LICENSE")));
        assert!(open.reaches(Some("docs/index.md")) && open.reaches(None));
        let scoped = rule("# rule: A\n# rule-scope: docs/*\n# rule-exempt: docs/legal/*\n");
        assert!(scoped.reaches(Some("docs/index.md")));
        assert!(!scoped.reaches(Some("docs/legal/terms.md")) && !scoped.reaches(Some("src/a.rs")));
        assert!(!scoped.reaches(None));
        let star = rule("# rule: A\n# rule-exempt: *\n");
        assert!(!star.reaches(Some("a.md")) && star.reaches(None));
    }

    // spec: gate-sdk/SPEC.md §check-commit-msg — an exempt value is refused at its line when a glob
    // of it is empty, `!`-led, rooted in either dialect, `.` or `..`
    #[test]
    fn an_exempt_glob_that_can_match_no_relative_path_is_refused() {
        let bad = |v: &str| {
            let text = format!("# rule: A\n# rule-exempt:{}\n", v);
            parse_with(&text, &PATTERNS, &mut Attrs::new()).map(|_| ()).map_err(|b| (b.line, b.why))
        };
        for v in ["", " ", " !docs/*", " /etc/*", " \\share\\*", " C:\\x\\*", " C:x", " c:/x", " .", " ..", " docs/* .."] {
            assert_eq!(bad(v), Err((2, Why::Value)), "{:?}", v);
        }
        for v in [" docs/legal/*", " ./a", " a/../b", " *", " docs/a!b.md"] {
            assert_eq!(bad(v), Ok(()), "{:?}", v);
        }
    }

    #[test]
    fn positions_run_across_the_lists_in_order_and_an_absent_list_contributes_nothing() {
        let dir = crate::scratch::temp(format!("checkwright-deny-terms.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let a = dir.join("a.list");
        let b = dir.join("b.list");
        std::fs::write(&a, "one\n# rule: X\ntwo\n").expect("write");
        std::fs::write(&b, "three\n").expect("write");
        let names: Vec<String> = [a, dir.join("absent.list"), b].iter().map(|p| p.display().to_string()).collect();
        let got = read(&names).expect("read");
        let pos: Vec<(usize, &str, &str)> = got.iter().map(|e| (e.position, e.text.as_str(), e.id_or("D"))).collect();
        assert_eq!(pos, vec![(1, "one", "D"), (2, "two", "X"), (3, "three", "D")]);
        let fault = read(&[dir.display().to_string()]).expect_err("a directory at the path is input");
        assert_eq!(fault.status(), crate::exit::INPUT);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
