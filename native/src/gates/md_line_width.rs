// spec: canon-kit/SPEC.md §check-md-line-width — each declared markdown surface is held to the
// width its own element declares
use super::md_unwrapped::{is_atx, is_link_def, is_list_marker, strip_quotes};
use crate::exit::Fault;
use crate::spec;
use std::collections::{BTreeMap, HashSet};

const NAME: &str = "check-md-line-width";
const WIDTH_KNOB: &str = "CANON_KIT_LINE_WIDTH";
const EXCLUDE_KNOB: &str = "CANON_KIT_LINE_WIDTH_EXCLUDE";
const VALVE: &str = "line-width-exempt:";

// spec: canon-kit/SPEC.md §check-md-line-width — an element is a positive width, then one glob;
// the table validator refuses any other shape at exit 2, so the gate reads only this one
pub(crate) fn element(e: &str) -> Result<(usize, &str), &'static str> {
    let t = e.trim();
    let (w, glob) = t.split_once([' ', '\t']).unwrap_or((t, ""));
    let glob = glob.trim();
    if !crate::knobs::gate_sdk::is_positive(w) {
        return Err("must open with a width, a positive integer");
    }
    let width = w.parse::<usize>().map_err(|_| "carries a width too large to read")?;
    if glob.is_empty() {
        return Err("names no glob after its width");
    }
    Ok((width, glob))
}

// spec: canon-kit/SPEC.md §check-md-line-width — a line whose content, past any quote and list
// marker, is one inline link or image, a reference link, or an autolink
fn is_lone_link(t: &str) -> bool {
    let mut s = t.trim_end();
    if is_list_marker(s) {
        let marker = s.find([' ', '\t']).unwrap_or(s.len());
        s = s[marker..].trim_start();
    }
    if let Some(inner) = s.strip_prefix('<').and_then(|r| r.strip_suffix('>')) {
        return inner.contains(':') && !inner.contains([' ', '\t', '<', '>']);
    }
    let s = s.strip_prefix('!').unwrap_or(s);
    let Some(rest) = balanced(s, b'[', b']') else { return false };
    if rest.is_empty() {
        return false;
    }
    match balanced(rest, b'(', b')').or_else(|| balanced(rest, b'[', b']')) {
        Some(tail) => tail.is_empty(),
        None => false,
    }
}

// spec: canon-kit/SPEC.md §check-md-line-width — one bracketed span from the opener at `s[0]` to
// its matching closer, returning what follows it
fn balanced(s: &str, open: u8, close: u8) -> Option<&str> {
    let b = s.as_bytes();
    if b.first() != Some(&open) {
        return None;
    }
    let mut depth = 0usize;
    for (i, &c) in b.iter().enumerate() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(&s[i + 1..]);
            }
        }
    }
    None
}

#[derive(Debug, PartialEq, Eq)]
struct Over {
    line: usize,
    measured: usize,
    reasonless: bool,
}

// spec: canon-kit/SPEC.md §check-md-line-width — the exempt classes, each a line no wrap can fix
fn scan(text: &str, width: usize) -> Vec<Over> {
    let lines: Vec<&str> = text.lines().collect();
    let (held, reasonless) = super::task_path_claim::valve_windows(text, VALVE);
    let front = spec::front_matter_span(&lines);
    let mut fence = spec::Fence::with_tilde();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let n = i + 1;
        if i < front || fence.delimits(line) || fence.is_open() {
            continue;
        }
        let measured = line.chars().count();
        if measured <= width || held.contains(&n) {
            continue;
        }
        let (_, at) = strip_quotes(line);
        let t = line[at..].trim_start_matches([' ', '\t']);
        if t.starts_with('|') || is_atx(t) || is_link_def(t) || is_lone_link(t) {
            continue;
        }
        if line.split_whitespace().map(|w| w.chars().count()).max().unwrap_or(0) > width {
            continue;
        }
        out.push(Over { line: n, measured, reasonless: reasonless.contains(&n) });
    }
    out
}

fn tracked(include: &str, exclude: &[String]) -> Result<Vec<String>, Fault> {
    let mut specs: Vec<String> = vec![include.to_string()];
    specs.extend(exclude.iter().filter(|e| !e.is_empty()).map(|e| format!(":(exclude){}", e)));
    let refs: Vec<&str> = specs.iter().map(String::as_str).collect();
    crate::listing::tracked(None, &refs)
        .map(|l| crate::listing::on_disk(None, l))
        .map_err(|e| {
            Fault::tool(e.text_or(|code| {
                format!(
                    "git ls-files exited {} — the declared markdown set could not be enumerated",
                    code.unwrap_or(-1)
                )
            }))
        })
}

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("{}: {}", NAME, e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if !args.is_empty() {
        return Err(Fault::usage(format!("takes no arguments — its corpus and widths are {}", WIDTH_KNOB)));
    }
    let elements = spec::knob_array_pub(WIDTH_KNOB).map_err(Fault::refused)?;
    if elements.is_empty() {
        println!("MD-LINE-WIDTH: clean (not applicable: {} is unset; nothing scanned)", WIDTH_KNOB);
        return Ok(0);
    }
    let exclude = spec::knob_array_pub(EXCLUDE_KNOB).map_err(Fault::refused)?;
    let queue = spec::strip_dot_slash(&spec::knob_pub("CANON_KIT_QUEUE_FILE").map_err(Fault::refused)?);
    let mut governed: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut conflicts: Vec<String> = Vec::new();
    for e in &elements {
        let (width, glob) = element(e).map_err(|why| Fault::refused(format!("{} element '{}' {}", WIDTH_KNOB, e, why)))?;
        for f in tracked(glob, &exclude)? {
            if spec::strip_dot_slash(&f) == queue {
                continue;
            }
            match governed.get(&f) {
                Some((w, g)) if *w != width => conflicts.push(format!(
                    "{} is held to {} by '{}' and to {} by '{}'",
                    f, w, g, width, glob
                )),
                Some(_) => {}
                None => {
                    governed.insert(f, (width, glob.to_string()));
                }
            }
        }
    }
    if !conflicts.is_empty() {
        return Err(Fault::refused(format!(
            "two {} elements declare different widths for one file — {}; give each file one width",
            WIDTH_KNOB,
            conflicts.join("; ")
        )));
    }
    let unwrap_globs = spec::knob_array_pub("CANON_KIT_UNWRAP_GLOBS").map_err(Fault::refused)?;
    if !unwrap_globs.is_empty() {
        let unwrap_exclude = spec::knob_array_pub("CANON_KIT_UNWRAP_EXCLUDE").map_err(Fault::refused)?;
        let mut unwrapped: HashSet<String> = HashSet::new();
        for g in unwrap_globs.iter().filter(|g| !g.is_empty()) {
            unwrapped.extend(tracked(g, &unwrap_exclude)?);
        }
        let both: Vec<&str> = governed.keys().filter(|f| unwrapped.contains(*f)).map(String::as_str).collect();
        if !both.is_empty() {
            return Err(Fault::refused(format!(
                "{} and check-md-unwrapped's CANON_KIT_UNWRAP_GLOBS both govern {}: one convention caps a line's width, the other keeps each paragraph on one line, so govern each file with one",
                WIDTH_KNOB,
                both.join(", ")
            )));
        }
    }
    let mut findings: Vec<String> = Vec::new();
    for (f, (width, _)) in &governed {
        let text = spec::read_text(std::path::Path::new(f)).map_err(Fault::input)?;
        for o in scan(&text, *width) {
            let valve = if o.reasonless { " (its line-width-exempt valve carries no reason)" } else { "" };
            findings.push(format!("  {}:{}: {} columns, over its width of {}{}", f, o.line, o.measured, width, valve));
        }
    }
    if !findings.is_empty() {
        println!("{}: {} line(s) over the width their file declares:", NAME, findings.len());
        for f in &findings {
            println!("{}", f);
        }
        println!("  help: wrap each line at its width. A line that cannot wrap takes '<!-- line-width-exempt: <reason> -->' on it or the line above; fenced code, table rows, headings, link definitions, lone links and a line whose one word overruns are exempt already. The widths are {} (canon-kit/SPEC.md §check-md-line-width).", WIDTH_KNOB);
        return Ok(1);
    }
    println!("MD-LINE-WIDTH: clean ({} file(s); no line over its width)", governed.len());
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn over(text: &str, width: usize) -> Vec<usize> {
        scan(text, width).iter().map(|o| o.line).collect()
    }

    #[test]
    fn an_element_is_a_positive_width_then_one_glob() {
        assert_eq!(element("120 docs/*.md"), Ok((120, "docs/*.md")));
        assert_eq!(element("  80\t*.md "), Ok((80, "*.md")));
        for bad in ["", "120", "120 ", "0 *.md", "wide *.md", "-1 *.md", "1.5 *.md", "99999999999999999999999 *.md"] {
            assert!(element(bad).is_err(), "{:?}", bad);
        }
    }

    #[test]
    fn width_is_counted_in_code_points_and_a_line_at_its_width_is_clean() {
        assert!(over("abcde fghij\n", 11).is_empty());
        assert_eq!(over("abcde fghijk\n", 11), vec![1]);
        assert!(over("éééé ééééé\n", 10).is_empty());
    }

    #[test]
    fn every_exempt_class_reads_clean() {
        let long = "word ".repeat(10);
        let cases = [
            format!("```\n{}\n```\n", long),
            format!("~~~\n{}\n~~~\n", long),
            format!("| {} |\n", long),
            format!("## {}\n", long),
            format!("[ref]: https://example.com/{}\n", "a".repeat(40)),
            "[a link with words](https://example.com/x)\n".to_string(),
            "![an image with words](img.png)\n".to_string(),
            "- [a listed link](https://example.com/x)\n".to_string(),
            "[a reference link][label]\n".to_string(),
            "<https://example.com/a/b/c/d/e>\n".to_string(),
            format!("see {}\n", "x".repeat(40)),
            format!("---\ntitle: {}\n---\n", long),
            format!("<!-- line-width-exempt: a quoted command -->\n{}\n", long),
        ];
        for c in &cases {
            assert!(over(c, 20).is_empty(), "{:?}", c);
        }
    }

    #[test]
    fn a_wrappable_line_reds_and_a_reasonless_valve_holds_nothing() {
        let long = "word ".repeat(10);
        assert_eq!(over(&format!("{}\n", long), 20), vec![1]);
        assert_eq!(over(&format!("> {}\n", long), 20), vec![1]);
        assert_eq!(over(&format!("[a link](x) and {}\n", long), 20), vec![1]);
        let o = scan(&format!("<!-- line-width-exempt: -->\n{}\n", long), 30);
        assert_eq!(o, vec![Over { line: 2, measured: long.chars().count(), reasonless: true }]);
    }
}
