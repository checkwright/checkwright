// spec: canon-kit/SPEC.md §check-md-line-width — each declared markdown surface is held to the
// width its own element declares
use super::md_unwrapped::{corpus, is_atx, is_link_def, is_list_marker, strip_quotes, strip_quotes_upto, Table};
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
pub(crate) struct Over {
    pub(crate) line: usize,
    pub(crate) measured: usize,
    pub(crate) reasonless: bool,
}

// spec: canon-kit/SPEC.md §check-md-line-width — the lines (1-based) a reasoned valve holds, then
// those a reasonless one marks
pub(crate) fn valve_windows(text: &str) -> (HashSet<usize>, HashSet<usize>) {
    super::task_path_claim::valve_windows(text, VALVE)
}

// spec: canon-kit/SPEC.md §check-md-line-width — the exempt classes, each a line no wrap can fix
pub(crate) fn scan(text: &str, width: usize) -> Vec<Over> {
    let lines: Vec<&str> = text.lines().collect();
    let (held, reasonless) = valve_windows(text);
    let front = spec::front_matter_span(&lines);
    let mut fence = spec::Fence::with_tilde();
    let mut fenced: Option<usize> = None;
    let mut region = spec::GenRegion::default();
    let mut table = Table::default();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let n = i + 1;
        if i < front {
            continue;
        }
        if let Some(d) = fenced {
            let (got, at) = strip_quotes_upto(line, d);
            if got == d {
                if fence.delimits(&line[at..]) {
                    fenced = None;
                }
                continue;
            }
            fence.reset();
            fenced = None;
        }
        let (depth, at) = strip_quotes(line);
        if fence.delimits(&line[at..]) {
            fenced = Some(depth);
            table.close();
            continue;
        }
        if region.holds(line) {
            table.close();
            continue;
        }
        let t = line[at..].trim_start_matches([' ', '\t']);
        let row = table.row(&lines, i, depth, t);
        let measured = line.chars().count();
        if measured <= width || held.contains(&n) {
            continue;
        }
        if row || t.starts_with('|') || is_atx(t) || is_link_def(t) || is_lone_link(t) {
            continue;
        }
        if line.split_whitespace().map(|w| w.chars().count()).max().unwrap_or(0) > width {
            continue;
        }
        out.push(Over { line: n, measured, reasonless: reasonless.contains(&n) });
    }
    out
}

fn filled(globs: Vec<String>) -> Vec<String> {
    globs.into_iter().filter(|g| !g.is_empty()).collect()
}

// spec: canon-kit/SPEC.md §check-md-line-width — a path as `git ls-files` names it, however it is
// spelled, an absolute spelling folded before its tail is taken; one climbing out of the toplevel
// stands as spelled, naming no tracked file
pub(crate) fn tracked_path(spelled: &str) -> String {
    let folded = if crate::walk::host_absolute(spelled) {
        crate::walk::lexical_on("", spelled, cfg!(windows))
    } else {
        spelled.to_string()
    };
    let rel = crate::walk::toplevel_relative(&folded);
    if crate::walk::host_absolute(&rel) {
        return rel;
    }
    let seps: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };
    let mut parts: Vec<&str> = Vec::new();
    if crate::walk::fold_up(&mut parts, 0, &rel, seps) > 0 {
        return rel;
    }
    parts.join("/")
}

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish(NAME, rule(args))
}

// spec: canon-kit/SPEC.md §check-md-line-width — the one governance read the gate and `--emit
// md-wrap` share: each governed file with its width, `None` with no element declared
pub(crate) fn governance() -> Result<Option<BTreeMap<String, usize>>, Fault> {
    let elements = crate::walk::knob_array(WIDTH_KNOB).map_err(Fault::refused)?;
    if elements.is_empty() {
        return Ok(None);
    }
    let exclude = filled(crate::walk::knob_array(EXCLUDE_KNOB).map_err(Fault::refused)?);
    let queue = tracked_path(&crate::walk::knob_scalar("CANON_KIT_QUEUE_FILE").map_err(Fault::refused)?);
    let mut governed: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut conflicts: Vec<String> = Vec::new();
    for e in &elements {
        let (width, glob) = element(e).map_err(|why| Fault::refused(format!("{} element '{}' {}", WIDTH_KNOB, e, why)))?;
        for f in corpus(&[glob.to_string()], &exclude).map_err(Fault::tool)? {
            if f == queue {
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
    let unwrap_globs = filled(crate::walk::knob_array("CANON_KIT_UNWRAP_GLOBS").map_err(Fault::refused)?);
    if !unwrap_globs.is_empty() {
        let unwrap_exclude = filled(crate::walk::knob_array("CANON_KIT_UNWRAP_EXCLUDE").map_err(Fault::refused)?);
        let unwrapped: HashSet<String> = corpus(&unwrap_globs, &unwrap_exclude).map_err(Fault::tool)?.into_iter().collect();
        let both: Vec<&str> = governed.keys().filter(|f| unwrapped.contains(*f)).map(String::as_str).collect();
        if !both.is_empty() {
            return Err(Fault::refused(format!(
                "{} and check-md-unwrapped's CANON_KIT_UNWRAP_GLOBS both govern {}: one convention caps a line's width, the other keeps each paragraph on one line, so govern each file with one",
                WIDTH_KNOB,
                both.join(", ")
            )));
        }
    }
    Ok(Some(governed.into_iter().map(|(f, (width, _))| (f, width)).collect()))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if !args.is_empty() {
        return Err(Fault::usage(format!("takes no arguments — its corpus and widths are {}", WIDTH_KNOB)));
    }
    let Some(governed) = governance()? else {
        println!("MD-LINE-WIDTH: clean (not applicable: {} is unset; nothing scanned)", WIDTH_KNOB);
        return Ok(0);
    };
    let mut findings: Vec<String> = Vec::new();
    for (f, width) in &governed {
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
        println!("  help: wrap each line at its width. A line that cannot wrap takes '<!-- line-width-exempt: <reason> -->' on it or the line above; fenced code, table rows, headings, link definitions, lone links and a line whose one word overruns are exempt already. The widths are {} (canon-kit/SPEC.md §check-md-line-width). Re-fill each finding's paragraph —", WIDTH_KNOB);
        println!("        {}", super::door_command("--emit md-wrap --write <file>…").map_err(Fault::refused)?);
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
        assert!(over("<!-- line-width-exempt: -->\nshort\n", 30).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-md-line-width — a generated region is its emitter's, its
    // markers included; a marker named in a sentence or fenced opens nothing
    #[test]
    fn a_generated_region_is_held_out_and_a_named_marker_opens_nothing() {
        let long = "word ".repeat(10);
        let single = format!("<!-- widget-kit:begin -->\n{}\n<!-- widget-kit:end -->\n{}\n", long, long);
        assert_eq!(over(&single, 20), vec![4]);
        let clause = format!("<!-- widget-kit:clause:begin -->\n{}\n<!-- widget-kit:clause:end -->\n", long);
        assert!(over(&clause, 20).is_empty());
        assert_eq!(over(&format!("a <!-- widget-kit:begin --> marker\n{}\n", long), 20), vec![1, 2]);
        assert_eq!(over(&format!("```\n<!-- widget-kit:begin -->\n```\n{}\n", long), 20), vec![4]);
    }

    #[test]
    fn a_quoted_fence_is_read_at_its_own_depth() {
        let long = "word ".repeat(10);
        assert!(over(&format!("> ```\n> {}\n> ```\n", long), 20).is_empty());
        assert!(over(&format!("> ```\n> > ```\n> {}\n> ```\n", long), 20).is_empty());
        assert!(over(&format!("```\n> ```\n{}\n```\n", long), 20).is_empty());
        assert_eq!(over(&format!("> ```\n> x\n{}\n", long), 20), vec![3]);
        assert_eq!(over(&format!("> ```\n> x\n> ```\n> {}\n", long), 20), vec![4]);
    }

    #[test]
    fn a_table_without_outer_pipes_is_known_by_its_delimiter_row() {
        let long = "word ".repeat(10);
        let t = format!("{} | b\n--- | :---:\n{} | d\nno pipe {}\n\n{}\n", long, long, long, long);
        assert_eq!(over(&t, 20), vec![6]);
        assert_eq!(over(&format!("> {} | b\n> --- | ---\n> {}\n", long, long), 20), Vec::<usize>::new());
        assert_eq!(over(&format!("a | {}\n", long), 20), vec![1]);
        assert_eq!(over(&format!("a | b | {}\n--- | ---\n", long), 20), vec![1]);
        assert_eq!(over(&format!("a | {}\n--- | ---\n# h\n{}\n", long, long), 20), vec![4]);
        assert!(over(&format!("{}\n|---|\n{}\n", long, long), 20).is_empty());
        assert!(over(&format!("{}\n:---:|\n", long), 20).is_empty());
        assert_eq!(over(&format!("{}\n---\n", long), 20), vec![1]);
    }

    #[test]
    fn a_path_is_read_as_git_names_it() {
        let _knobs = crate::knobenv::lock();
        for spelled in ["TASK-QUEUE.md", "./TASK-QUEUE.md", "././TASK-QUEUE.md", "x/../TASK-QUEUE.md"] {
            assert_eq!(tracked_path(spelled), "TASK-QUEUE.md", "{:?}", spelled);
        }
        assert_eq!(tracked_path("docs//./Q.md"), "docs/Q.md");
        assert_eq!(tracked_path("../Q.md"), "../Q.md");
        let top = crate::walk::toplevel().unwrap();
        let base = top.rsplit('/').next().unwrap();
        for spelled in [format!("{}/x/../TASK-QUEUE.md", top), format!("{}/../{}/TASK-QUEUE.md", top, base)] {
            assert_eq!(tracked_path(&spelled), "TASK-QUEUE.md", "{:?}", spelled);
        }
    }
}
