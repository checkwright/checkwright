// spec: evidence-kit/SPEC.md §Layout and configuration — `parse-junit`: a JUnit XML report printed
// into the log to one scenario per testcase, read by a standard-library scanner
// spec: gate-sdk/SPEC.md §The non-gate arm — an empty roster of the *happens to read nothing*
// kind: the log path arrives on argv and the arm resolves no kit knob
use crate::exit::Fault;

pub const KNOBS: &[&str] = &[];
pub const USAGE: &str = "usage: --emit parse-junit <log>";

type Row = (String, &'static str, Option<String>);

// spec: evidence-kit/SPEC.md §Layout and configuration — a refusal of the XML read: the byte offset
// it names and what refused
struct Malformed(usize, String);

struct Tag {
    name: String,
    attrs: Vec<(String, String)>,
    empty: bool,
    end: usize,
}

// spec: evidence-kit/SPEC.md §Layout and configuration — one open element; `case` is the testcase
// a scenario is read from, with its failure and skip children seen so far
struct Open {
    name: String,
    case: Option<Case>,
}

struct Case {
    name: String,
    time: Option<String>,
    failed: bool,
    skipped: bool,
}

impl Case {
    fn row(self) -> Row {
        let status = if self.failed {
            "fail"
        } else if self.skipped {
            "ignore"
        } else {
            "pass"
        };
        (self.name, status, self.time)
    }
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

// spec: evidence-kit/SPEC.md §Layout and configuration — a root is a `<testsuites>` or `<testsuite>`
// start tag; any other text outside one is skipped
fn root_at(b: &[u8], at: usize) -> bool {
    ["<testsuites", "<testsuite"].iter().any(|open| {
        b[at..].starts_with(open.as_bytes())
            && !matches!(b.get(at + open.len()), Some(&c) if !(is_space(c) || c == b'>' || c == b'/'))
    })
}

// spec: evidence-kit/SPEC.md §Layout and configuration — the five predefined entities and decimal or
// hex character references; any other reference refuses
fn unescape(raw: &[u8], base: usize) -> Result<String, Malformed> {
    let text = String::from_utf8_lossy(raw);
    let mut out = String::new();
    let mut rest: &str = &text;
    let mut at = base;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp + 1..];
        let Some(semi) = tail.find(';') else {
            return Err(Malformed(at + amp, "an '&' opens no entity".into()));
        };
        let entity = &tail[..semi];
        let ch = match entity {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "apos" => Some('\''),
            "quot" => Some('"'),
            _ => match entity.strip_prefix('#') {
                Some(hex) if hex.starts_with('x') => u32::from_str_radix(&hex[1..], 16).ok().and_then(char::from_u32),
                Some(dec) => dec.parse::<u32>().ok().and_then(char::from_u32),
                None => None,
            },
        };
        let Some(ch) = ch else {
            return Err(Malformed(at + amp, format!("undefined entity '&{};'", entity)));
        };
        out.push(ch);
        let used = amp + 1 + semi + 1;
        rest = &rest[used..];
        at += used;
    }
    out.push_str(rest);
    Ok(out)
}

fn skip_space(b: &[u8], mut k: usize) -> usize {
    while k < b.len() && is_space(b[k]) {
        k += 1;
    }
    k
}

fn word_end(b: &[u8], mut k: usize, stops: &[u8]) -> usize {
    while k < b.len() && !is_space(b[k]) && !stops.contains(&b[k]) {
        k += 1;
    }
    k
}

// spec: evidence-kit/SPEC.md §Layout and configuration — a start tag from its `<`: `None` where the
// log ends inside it, so the root reads as unclosed
fn start_tag(b: &[u8], at: usize) -> Result<Option<Tag>, Malformed> {
    let bad = |m: &str| Malformed(at, format!("malformed tag: {}", m));
    let name_end = word_end(b, at + 1, b"/>=<");
    if name_end == at + 1 {
        return Err(bad("no element name"));
    }
    let name = String::from_utf8_lossy(&b[at + 1..name_end]).into_owned();
    let mut attrs = Vec::new();
    let mut k = name_end;
    loop {
        k = skip_space(b, k);
        match b.get(k) {
            None => return Ok(None),
            Some(b'>') => return Ok(Some(Tag { name, attrs, empty: false, end: k + 1 })),
            Some(b'/') => {
                return match b.get(k + 1) {
                    None => Ok(None),
                    Some(b'>') => Ok(Some(Tag { name, attrs, empty: true, end: k + 2 })),
                    Some(_) => Err(bad("'/' not closing the tag")),
                };
            }
            Some(_) => {}
        }
        let key_end = word_end(b, k, b"/>=<\"'");
        if key_end == k {
            return Err(bad("an attribute with no name"));
        }
        let key = String::from_utf8_lossy(&b[k..key_end]).into_owned();
        k = skip_space(b, key_end);
        match b.get(k) {
            None => return Ok(None),
            Some(b'=') => {}
            Some(_) => return Err(bad(&format!("attribute '{}' has no '='", key))),
        }
        k = skip_space(b, k + 1);
        let quote = match b.get(k) {
            None => return Ok(None),
            Some(&q) if q == b'"' || q == b'\'' => q,
            Some(_) => return Err(bad(&format!("attribute '{}' has an unquoted value", key))),
        };
        let Some(len) = b[k + 1..].iter().position(|&c| c == quote) else {
            return Ok(None);
        };
        let raw = &b[k + 1..k + 1 + len];
        if raw.contains(&b'<') {
            return Err(bad(&format!("attribute '{}' holds a '<'", key)));
        }
        if attrs.iter().any(|(seen, _)| *seen == key) {
            return Err(bad(&format!("attribute '{}' is repeated", key)));
        }
        attrs.push((key, unescape(raw, k + 1)?));
        k += len + 2;
        if matches!(b.get(k), Some(&c) if !(is_space(c) || c == b'>' || c == b'/')) {
            return Err(bad("no space between two attributes"));
        }
    }
}

fn find(b: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    b[from..].windows(needle.len()).position(|w| w == needle).map(|p| from + p)
}

// spec: evidence-kit/SPEC.md §Layout and configuration — a comment, CDATA section or processing
// instruction opening at `at`: the offset past its end, `Some(None)` where the log ends inside it
fn markup_end(b: &[u8], at: usize) -> Option<Option<usize>> {
    [(&b"<!--"[..], &b"-->"[..]), (b"<![CDATA[", b"]]>"), (b"<?", b"?>")]
        .iter()
        .find(|(open, _)| b[at..].starts_with(open))
        .map(|(open, close)| find(b, at + open.len(), close).map(|e| e + close.len()))
}

// spec: evidence-kit/SPEC.md §Layout and configuration — `<classname>/<name>`, or `<name>` alone where
// the classname is absent or empty, each whitespace character, `%` and `/` of either part hex-encoded
// per UTF-8 byte, so the join's `/` is the name's only one
fn scenario_name(classname: &str, name: &str) -> String {
    let encode = |part: &str, out: &mut String| {
        for ch in part.chars() {
            if ch.is_whitespace() || ch == '%' || ch == '/' {
                let mut buf = [0u8; 4];
                for byte in ch.encode_utf8(&mut buf).bytes() {
                    out.push_str(&format!("%{:02X}", byte));
                }
            } else {
                out.push(ch);
            }
        }
    };
    let mut out = String::new();
    if !classname.is_empty() {
        encode(classname, &mut out);
        out.push('/');
    }
    encode(name, &mut out);
    out
}

fn attr<'a>(tag: &'a Tag, key: &str) -> Option<&'a str> {
    tag.attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

// spec: evidence-kit/SPEC.md §Layout and configuration — a testcase directly under a testsuite is a
// scenario; one with no name or an empty one refuses
fn open(tag: &Tag, parent: Option<&mut Open>, at: usize) -> Result<Open, Malformed> {
    let mut case = None;
    match parent {
        Some(p) if tag.name == "testcase" && p.name == "testsuite" => {
            let name = attr(tag, "name").unwrap_or("");
            if name.is_empty() {
                return Err(Malformed(at, "a testcase with no name".into()));
            }
            case = Some(Case {
                name: scenario_name(attr(tag, "classname").unwrap_or(""), name),
                time: attr(tag, "time").filter(|t| crate::evidence::is_decimal(t)).map(str::to_string),
                failed: false,
                skipped: false,
            });
        }
        Some(Open { case: Some(c), .. }) => match tag.name.as_str() {
            "failure" | "error" => c.failed = true,
            "skipped" => c.skipped = true,
            _ => {}
        },
        _ => {}
    }
    Ok(Open { name: tag.name.clone(), case })
}

// spec: evidence-kit/SPEC.md §Layout and configuration — one root from its start tag to its matching
// end tag, every testcase it holds pushed to `rows`; returns the offset past the root
fn read_root(b: &[u8], root: usize, rows: &mut Vec<Row>) -> Result<usize, Malformed> {
    let cut = || Malformed(root, "the root element is not closed by the log's end".into());
    let mut stack: Vec<Open> = Vec::new();
    let mut k = root;
    loop {
        if k >= b.len() {
            return Err(cut());
        }
        if b[k] != b'<' {
            let next = b[k..].iter().position(|&c| c == b'<').map_or(b.len(), |p| k + p);
            unescape(&b[k..next], k)?;
            k = next;
            continue;
        }
        if let Some(past) = markup_end(b, k) {
            k = past.ok_or_else(cut)?;
            continue;
        }
        if b[k..].starts_with(b"<!") {
            return Err(Malformed(k, "malformed tag: a declaration inside the report".into()));
        }
        if b[k..].starts_with(b"</") {
            let Some(gt) = find(b, k, b">") else {
                return Err(cut());
            };
            let name = String::from_utf8_lossy(&b[k + 2..gt]).trim_end().to_string();
            match stack.pop() {
                Some(top) if top.name == name => {
                    if let Some(c) = top.case {
                        rows.push(c.row());
                    }
                }
                Some(top) => {
                    return Err(Malformed(k, format!("malformed tag: </{}> closes <{}>", name, top.name)));
                }
                None => unreachable!("the stack empties only at the root's end"),
            }
            k = gt + 1;
            if stack.is_empty() {
                return Ok(k);
            }
            continue;
        }
        let Some(tag) = start_tag(b, k)? else {
            return Err(cut());
        };
        let node = open(&tag, stack.last_mut(), k)?;
        k = tag.end;
        if !tag.empty {
            stack.push(node);
            continue;
        }
        if let Some(c) = node.case {
            rows.push(c.row());
        }
        if stack.is_empty() {
            return Ok(k);
        }
    }
}

// spec: evidence-kit/SPEC.md §Layout and configuration — every root in the log, in order; text
// outside a root is skipped, and a comment, CDATA section or processing instruction there whole,
// so a root inside one is no report
fn testcases(b: &[u8]) -> Result<Vec<Row>, Malformed> {
    let mut rows = Vec::new();
    let mut k = 0;
    while let Some(lt) = b[k..].iter().position(|&c| c == b'<').map(|p| k + p) {
        k = match markup_end(b, lt) {
            Some(past) => past.ok_or_else(|| Malformed(lt, "markup not closed by the log's end".into()))?,
            None if root_at(b, lt) => read_root(b, lt, &mut rows)?,
            None => lt + 1,
        };
    }
    Ok(rows)
}

fn scenarios(b: &[u8]) -> Result<String, Malformed> {
    Ok(super::parse_libtest_json::render(testcases(b)?.into_iter()))
}

// spec: evidence-kit/SPEC.md §The evidence adapters — the log is the arm's only positional
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let log = args.first().map(String::as_str).unwrap_or("");
    if log.is_empty() {
        return Err(Fault::usage(format!("needs a <log>\n{}", USAGE)));
    }
    if !std::path::Path::new(log).is_file() {
        return Err(Fault::refused(format!("log not found: {}", log)));
    }
    let bytes = std::fs::read(log).map_err(|e| Fault::reading(log, format!("cannot read {}: {}", log, e)))?;
    scenarios(&bytes).map_err(|Malformed(at, m)| Fault::input(format!("{}: byte {}: {}", log, at, m)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(log: &str) -> String {
        scenarios(log.as_bytes()).unwrap_or_else(|Malformed(at, m)| panic!("refused at {}: {}", at, m))
    }

    fn refused(log: &str) -> (usize, String) {
        match scenarios(log.as_bytes()) {
            Ok(out) => panic!("read where a refusal was owed: {:?}", out),
            Err(Malformed(at, m)) => (at, m),
        }
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — nextest's report shape: a pass, a
    // failure, an error, a skip, a flaky pass and a failure on every retry, each with its time
    #[test]
    fn a_nextest_report_maps_each_testcase_to_its_status() {
        let log = concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<testsuites name=\"nextest-run\" tests=\"6\" failures=\"2\" errors=\"1\" uuid=\"45c50e66\" timestamp=\"2024-01-08T19:48:22.329+00:00\" time=\"0.009\">\n",
            "    <testsuite name=\"demo::basic\" tests=\"6\" disabled=\"1\" errors=\"1\" failures=\"2\">\n",
            "        <testcase name=\"test_cwd\" classname=\"demo::basic\" timestamp=\"2024-01-08T19:48:22.330+00:00\" time=\"0.004\">\n",
            "        </testcase>\n",
            "        <testcase name=\"test_failure_assert\" classname=\"demo::basic\" time=\"0.012\">\n",
            "            <failure type=\"test failure\">thread &apos;test_failure_assert&apos; panicked at tests/basic.rs:22:5:\n",
            "assertion `left == right` failed\n  left: 4\n right: 5</failure>\n",
            "            <system-out>running 1 test\ntest test_failure_assert ... FAILED\n</system-out>\n",
            "            <system-err>thread &apos;test_failure_assert&apos; panicked</system-err>\n",
            "        </testcase>\n",
            "        <testcase name=\"test_segfault\" classname=\"demo::basic\" time=\"0.1\">\n",
            "            <error type=\"test abort with signal 11\"/>\n",
            "        </testcase>\n",
            "        <testcase name=\"test_ignored\" classname=\"demo::basic\" time=\"0\"><skipped/></testcase>\n",
            "        <testcase name=\"test_flaky_mod_4\" classname=\"demo::basic\" time=\"0.003\">\n",
            "            <flakyFailure type=\"test failure\" timestamp=\"x\" time=\"0.002\"><failure-detail/><system-out>first try</system-out></flakyFailure>\n",
            "        </testcase>\n",
            "        <testcase name=\"test_always_fails\" classname=\"demo::basic\" time=\"0.5\">\n",
            "            <failure type=\"test failure\">third try</failure>\n",
            "            <rerunFailure type=\"test failure\">first try</rerunFailure>\n",
            "            <rerunFailure type=\"test failure\">second try</rerunFailure>\n",
            "        </testcase>\n",
            "    </testsuite>\n",
            "</testsuites>\n",
        );
        assert_eq!(
            parsed(log),
            concat!(
                "demo::basic/test_cwd pass time=0.004\n",
                "demo::basic/test_failure_assert fail time=0.012\n",
                "demo::basic/test_segfault fail time=0.1\n",
                "demo::basic/test_ignored ignore time=0\n",
                "demo::basic/test_flaky_mod_4 pass time=0.003\n",
                "demo::basic/test_always_fails fail time=0.5\n",
            )
        );
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a failure outranks a skip, and a
    // self-closing testcase is a pass
    #[test]
    fn a_failure_outranks_a_skip() {
        let log = "<testsuite name=\"s\"><testcase name=\"a\"><skipped/><failure/></testcase><testcase name=\"b\"/></testsuite>";
        assert_eq!(parsed(log), "a fail\nb pass\n");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — no classname names the testcase alone, a
    // whitespace character and `%` encode, and a time that is no decimal is omitted
    #[test]
    fn the_name_is_one_word_and_a_bad_time_is_omitted() {
        let log = concat!(
            "<testsuites><testsuite name=\"s\">",
            "<testcase name=\"plain\" time=\"1e-3\"/>",
            "<testcase classname=\"\" name=\"empty class\"/>",
            "<testcase classname=\"c d\" name=\"50%\ttab\" time=\"-1\"/>",
            "</testsuite></testsuites>",
        );
        assert_eq!(parsed(log), "plain pass\nempty%20class pass\nc%20d/50%25%09tab pass\n");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a `/` of either part encodes, so no two
    // testcases share a name and a failure never collapses into another testcase's pass
    #[test]
    fn a_slash_in_either_part_never_joins_two_names() {
        let log = concat!(
            "<testsuite name=\"s\">",
            "<testcase classname=\"a/b\" name=\"c\"><failure/></testcase>",
            "<testcase classname=\"a\" name=\"b/c\"/>",
            "<testcase classname=\"a\" name=\"b\"><failure/></testcase>",
            "<testcase name=\"a/b\"/>",
            "</testsuite>",
        );
        assert_eq!(parsed(log), "a%2Fb/c fail\na/b%2Fc pass\na/b fail\na%2Fb pass\n");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a comment, CDATA section or processing
    // instruction outside a root is skipped whole, so a root inside one is no report; one the log's
    // end cuts refuses
    #[test]
    fn a_root_inside_markup_outside_a_report_is_no_report() {
        assert_eq!(parsed("<!-- <testsuite><testcase name=\"ghost\"/></testsuite> -->\n"), "");
        assert_eq!(parsed("<![CDATA[<testsuite><testcase name=\"ghost\"/></testsuite>]]>\n"), "");
        let log = "<?pi <testsuite><testcase name=\"ghost\"/></testsuite> ?>\n<testsuite><testcase name=\"real\"/></testsuite>";
        assert_eq!(parsed(log), "real pass\n");
        let (at, m) = refused("build <!-- note\n<testsuite><testcase name=\"real\"/></testsuite>\n");
        assert_eq!(at, 6);
        assert!(m.contains("not closed"), "{}", m);
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a repeated name keeps its first-seen
    // place and its last testcase's status, across roots too
    #[test]
    fn a_repeated_name_keeps_its_place_and_its_last_status() {
        let log = concat!(
            "<testsuite name=\"s\"><testcase name=\"a\"><failure/></testcase><testcase name=\"b\"/></testsuite>\n",
            "<testsuite name=\"s\"><testcase name=\"a\"/></testsuite>\n",
        );
        assert_eq!(parsed(log), "a pass\nb pass\n");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — build output and the declaration before
    // the root and stderr after it are skipped; a comment, CDATA, a processing instruction, an entity
    // and a character reference are read
    #[test]
    fn text_outside_the_root_and_markup_inside_it_are_skipped() {
        let log = concat!(
            "   Compiling demo v0.1.0 (<path>)\n",
            "warning: unused <T> in testsuite_helpers\n",
            "<?xml version=\"1.0\"?>\n",
            "<testsuites>\n",
            "<!-- a <testcase name=\"hidden\"/> in a comment -->\n",
            "<?runner note?>\n",
            "<testsuite name=\"s\">\n",
            "<testcase classname=\"a&amp;b\" name=\"x&#32;&#x41;&lt;\">",
            "<system-out><![CDATA[<failure/> & raw]]></system-out>",
            "</testcase>\n",
            "</testsuite >\n",
            "</testsuites>\n",
            "error: test run failed\n",
        );
        assert_eq!(parsed(log), "a&b/x%20A< pass\n");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a testcase outside a testsuite, or under
    // another element, yields no scenario; its failure children are read no further
    #[test]
    fn a_testcase_under_another_element_is_no_scenario() {
        let log = "<testsuites><testcase name=\"loose\"/><testsuite><group><testcase name=\"deep\"/></group></testsuite></testsuites>";
        assert_eq!(parsed(log), "");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a cut root, an undefined entity, a
    // malformed tag and an empty testcase name each refuse at their offset
    #[test]
    fn a_malformed_report_refuses_at_its_offset() {
        let (at, m) = refused("ok\n<testsuites><testsuite><testcase name=\"a\"><failure>cut");
        assert_eq!(at, 3);
        assert!(m.contains("not closed"), "{}", m);
        let (_, m) = refused("<testsuites><testsuite><testcase name=\"a\"");
        assert!(m.contains("not closed"), "{}", m);
        let (at, m) = refused("<testsuite><testcase name=\"a&nbsp;b\"/></testsuite>");
        assert_eq!(at, 28);
        assert!(m.contains("undefined entity '&nbsp;'"), "{}", m);
        let (_, m) = refused("<testsuite>a & b</testsuite>");
        assert!(m.contains("opens no entity"), "{}", m);
        let (at, m) = refused("<testsuite><testcase name=\"\"/></testsuite>");
        assert_eq!(at, 11);
        assert!(m.contains("no name"), "{}", m);
        let (_, m) = refused("<testsuite><testcase classname=\"c\"/></testsuite>");
        assert!(m.contains("no name"), "{}", m);
        let (_, m) = refused("<testsuite><testcase name=a/></testsuite>");
        assert!(m.contains("malformed tag"), "{}", m);
        let (at, m) = refused("<testsuite><testcase name=\"failed\" name=\"passed\"/></testsuite>");
        assert_eq!(at, 11);
        assert!(m.contains("attribute 'name' is repeated"), "{}", m);
        let (_, m) = refused("<testsuite><testcase name=\"a\"classname=\"c\"/></testsuite>");
        assert!(m.contains("no space between two attributes"), "{}", m);
        let (_, m) = refused("<testsuite><a></b></testsuite>");
        assert!(m.contains("</b> closes <a>"), "{}", m);
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a log with no root prints nothing; the
    // produced-no-result guard owns it
    #[test]
    fn a_log_with_no_root_prints_nothing() {
        assert_eq!(parsed("running 0 tests\n<testsuitex/>\n"), "");
        assert_eq!(parsed("<testsuites/>"), "");
    }

    // spec: evidence-kit/SPEC.md §Layout and configuration — a missing log is exit 2, an unreadable
    // one 3, and a malformed one 3 with no line
    #[cfg(unix)]
    #[test]
    fn the_log_faults_by_its_lookup() {
        assert_eq!(emit(&[]).unwrap_err().status(), 2);
        assert_eq!(emit(&["/nonexistent/run.log".to_string()]).unwrap_err().status(), 2);
        let dir = std::env::temp_dir().join(format!("parse-junit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cut = dir.join("cut.log");
        std::fs::write(&cut, "<testsuites><testsuite><testcase name=\"a\">").unwrap();
        let fault = emit(&[cut.display().to_string()]).unwrap_err();
        assert_eq!(fault.status(), 3);
        assert!(fault.message.contains("cut.log: byte 0:"), "{}", fault.message);
        assert!(fault.stdout.is_none());
        let sealed = dir.join("sealed.log");
        std::fs::write(&sealed, "<testsuites/>").unwrap();
        if let Some(_held) = crate::locked_file::Locked::lock(&sealed, "parse-junit's unreadable log") {
            assert_eq!(emit(&[sealed.display().to_string()]).unwrap_err().status(), 3);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
