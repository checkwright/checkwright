// spec: canon-kit/SPEC.md §check-restatement-patterns — no line of a declared surface matches a
// restatement pattern the consumer declares
use crate::ere::Ere;
use crate::exit::Fault;
use crate::spec;
use crate::walk;
use std::path::Path;

const GLOBS_KNOB: &str = "CANON_KIT_RESTATEMENT_PATTERN_GLOBS";
const PATTERNS_KNOB: &str = "CANON_KIT_RESTATEMENT_PATTERNS";
const VALVE: &str = "restatement-exempt:";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-restatement-patterns: {}", e);
            e.status()
        }
    }
}

// spec: canon-kit/SPEC.md §check-restatement-patterns — an empty corpus knob skips before an
// empty pattern knob, each naming what was not declared
fn not_applicable(globs: &[String], patterns: &[String]) -> Option<&'static str> {
    if globs.iter().all(|g| g.is_empty()) {
        return Some("no surface declared");
    }
    if patterns.is_empty() {
        return Some("no pattern declared");
    }
    None
}

#[derive(Debug, PartialEq)]
struct Finding {
    line: usize,
    pattern: usize,
    reasonless: bool,
}

// spec: canon-kit/SPEC.md §check-restatement-patterns — every line is read, fenced or not, but a
// generated region's lines and a reasoned valve's window; a reasonless valve holds nothing and is
// named on the finding it sits beside
fn scan(text: &str, patterns: &[Ere]) -> (usize, Vec<Finding>) {
    let lines: Vec<&str> = text.lines().collect();
    let valve: Vec<Option<bool>> =
        lines.iter().map(|l| super::task_path_claim::valve_reason(l, VALVE).map(|r| !r.is_empty())).collect();
    let in_window = |i: usize, reasoned: bool| {
        let hit = |k: usize| valve[k] == Some(reasoned);
        hit(i) || (i > 0 && hit(i - 1))
    };
    let mut in_gen = false;
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let held = in_gen || spec::is_gen_marker(l, ":begin") || spec::is_gen_marker(l, ":end");
        if spec::is_gen_marker(l, ":begin") {
            in_gen = true;
        }
        if spec::is_gen_marker(l, ":end") {
            in_gen = false;
        }
        if held || in_window(i, true) {
            continue;
        }
        for (n, p) in patterns.iter().enumerate() {
            if p.is_match(l) {
                out.push(Finding { line: i + 1, pattern: n, reasonless: in_window(i, false) });
            }
        }
    }
    (lines.len(), out)
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let globs = walk::knob_array(GLOBS_KNOB).map_err(Fault::refused)?;
    let raw = walk::knob_array(PATTERNS_KNOB).map_err(Fault::refused)?;
    if let Some(why) = not_applicable(&globs, &raw) {
        println!("RESTATEMENT-PATTERNS: clean (not applicable: {})", why);
        return Ok(0);
    }
    // spec: canon-kit/SPEC.md §Layout and configuration — every pattern is validated by the kit's
    // knob table before this gate reads it, so a refusal here is a validator bug
    let patterns: Vec<Ere> = raw
        .iter()
        .enumerate()
        .map(|(n, p)| {
            Ere::compile(p).map_err(|e| {
                Fault::refused(format!("{}[{}] = '{}' is not an ERE despite table validation: {}", PATTERNS_KNOB, n, p, e))
            })
        })
        .collect::<Result<_, _>>()?;
    let files = super::duplicate_text::expand(root, &globs)?;
    let mut total = 0usize;
    let mut red: Vec<String> = Vec::new();
    for (full, rel) in &files {
        let text = spec::read_text(Path::new(full)).map_err(Fault::input)?;
        let lines: Vec<&str> = text.lines().collect();
        let (count, found) = scan(&text, &patterns);
        total += count;
        for f in found {
            let valve = if f.reasonless { " (its restatement-exempt valve carries no reason)" } else { "" };
            red.push(format!(
                "{}:{}: {}[{}]{}: {}",
                rel,
                f.line,
                PATTERNS_KNOB,
                f.pattern,
                valve,
                lines[f.line - 1].trim()
            ));
        }
    }
    if red.is_empty() {
        println!(
            "RESTATEMENT-PATTERNS: clean ({} file(s), {} line(s), {} pattern(s); no line matches a declared restatement)",
            files.len(),
            total,
            patterns.len()
        );
        return Ok(0);
    }
    println!(
        "check-restatement-patterns: {} line match(es) of a declared restatement pattern, across {} file(s):",
        red.len(),
        files.len()
    );
    for r in &red {
        println!("{}", r);
    }
    println!("  help: replace the restated text with a pointer to the surface that owns it: a link or a section citation. For a copy that must stay, tag '<!-- restatement-exempt: <reason> -->' on its line or the one above (canon-kit/SPEC.md §check-restatement-patterns).");
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eres(ps: &[&str]) -> Vec<Ere> {
        ps.iter().map(|p| Ere::compile(p).expect("compiles")).collect()
    }

    fn owned(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    // spec: canon-kit/SPEC.md §check-restatement-patterns — each knob empty is its own skip, the
    // corpus named first
    #[test]
    fn an_empty_corpus_or_pattern_knob_is_a_named_skip() {
        let globs = owned(&["templates/*.md"]);
        let pats = owned(&["MAX_RETRIES=[0-9]+"]);
        assert_eq!(not_applicable(&[], &pats), Some("no surface declared"));
        assert_eq!(not_applicable(&owned(&[""]), &pats), Some("no surface declared"));
        assert_eq!(not_applicable(&[], &[]), Some("no surface declared"));
        assert_eq!(not_applicable(&globs, &[]), Some("no pattern declared"));
        assert_eq!(not_applicable(&globs, &pats), None);
    }

    // spec: canon-kit/SPEC.md §check-restatement-patterns — a fenced line is read, a generated
    // region and a reasoned valve's window are held out, and a reasonless valve holds nothing
    #[test]
    fn a_match_is_held_out_only_by_a_generated_region_or_a_reasoned_valve() {
        let text = "\
Retry MAX_RETRIES=3 times.
```
export MAX_RETRIES=3
```
<!-- roster:begin -->
MAX_RETRIES=3
<!-- roster:end -->
<!-- restatement-exempt: the quick-start keeps its value -->
MAX_RETRIES=3
<!-- restatement-exempt: -->
MAX_RETRIES=3
max_retries=3
";
        let (count, found) = scan(text, &eres(&["MAX_RETRIES=[0-9]+", "^export "]));
        assert_eq!(count, 12);
        let got: Vec<(usize, usize, bool)> = found.iter().map(|f| (f.line, f.pattern, f.reasonless)).collect();
        assert_eq!(got, vec![(1, 0, false), (3, 0, false), (3, 1, false), (11, 0, true)]);
    }
}
