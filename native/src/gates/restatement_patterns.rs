// spec: canon-kit/SPEC.md §check-restatement-patterns — no line of a declared surface matches a
// restatement pattern the consumer declares, or a live anchor of a catalog it names
use crate::enforcement_catalog::{self, Catalog};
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

// spec: canon-kit/SPEC.md §check-restatement-patterns — an empty corpus knob skips before no
// pattern from either source, each naming what was not declared
fn not_applicable(globs: &[String], patterns: &[Pattern]) -> Option<&'static str> {
    if globs.iter().all(|g| g.is_empty()) {
        return Some("no surface declared");
    }
    if patterns.is_empty() {
        return Some("no pattern declared");
    }
    None
}

// spec: canon-kit/SPEC.md §check-restatement-patterns — a knob pattern or a live check's anchor,
// each keeping the label its finding prints
struct Pattern {
    label: String,
    anchor: bool,
    ere: Ere,
}

// spec: canon-kit/SPEC.md §check-restatement-patterns — the knob's patterns, then each catalog's
// live anchors in knob, check and anchor order
fn patterns(raw: &[String], catalogs: Vec<Catalog>) -> Result<Vec<Pattern>, Fault> {
    let mut out = Vec::new();
    for (n, p) in raw.iter().enumerate() {
        // spec: canon-kit/SPEC.md §Layout and configuration — every pattern is validated by the kit's
        // knob table before this gate reads it, so a refusal here is a validator bug
        let ere = Ere::compile(p).map_err(|e| {
            Fault::refused(format!("{}[{}] = '{}' is not an ERE despite table validation: {}", PATTERNS_KNOB, n, p, e))
        })?;
        out.push(Pattern { label: format!("{}[{}]", PATTERNS_KNOB, n), anchor: false, ere });
    }
    for c in catalogs {
        for check in c.checks.into_iter().filter(|k| k.live) {
            for (n, ere) in check.anchors.into_iter().enumerate() {
                out.push(Pattern { label: format!("{} {} anchors[{}]", c.path, check.id, n), anchor: true, ere });
            }
        }
    }
    Ok(out)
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
fn scan(text: &str, kind: spec::ValveText, patterns: &[Pattern]) -> (usize, Vec<Finding>) {
    let lines: Vec<&str> = text.lines().collect();
    let valve: Vec<Option<bool>> =
        lines.iter().map(|l| spec::valve_reason(l, VALVE, kind).map(|r| !r.is_empty())).collect();
    let in_window = |i: usize, reasoned: bool| {
        let hit = |k: usize| valve[k] == Some(reasoned);
        hit(i) || (i > 0 && hit(i - 1))
    };
    let mut gen = spec::GenRegion::default();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if gen.holds(l) || in_window(i, true) {
            continue;
        }
        for (n, p) in patterns.iter().enumerate() {
            if p.ere.is_match(l) {
                out.push(Finding { line: i + 1, pattern: n, reasonless: in_window(i, false) });
            }
        }
    }
    (lines.len(), out)
}

enum Sources {
    Skip(&'static str),
    Scan(Vec<Pattern>, usize),
}

// spec: canon-kit/SPEC.md §check-restatement-patterns — the catalogs are read before either skip,
// this gate being a catalog's one machine reader
fn sources(root: &Path, globs: &[String], raw: &[String], members: &[String]) -> Result<Sources, Fault> {
    let catalogs = enforcement_catalog::read_all(root, members)?;
    let count = catalogs.len();
    let patterns = patterns(raw, catalogs)?;
    Ok(match not_applicable(globs, &patterns) {
        Some(why) => Sources::Skip(why),
        None => Sources::Scan(patterns, count),
    })
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let globs = walk::knob_array(GLOBS_KNOB).map_err(Fault::refused)?;
    let raw = walk::knob_array(PATTERNS_KNOB).map_err(Fault::refused)?;
    let members = walk::knob_array(enforcement_catalog::KNOB).map_err(Fault::refused)?;
    let (patterns, catalog_count) = match sources(Path::new(root), &globs, &raw, &members)? {
        Sources::Skip(why) => {
            println!("RESTATEMENT-PATTERNS: clean (not applicable: {})", why);
            return Ok(0);
        }
        Sources::Scan(patterns, catalogs) => (patterns, catalogs),
    };
    let files = super::duplicate_text::expand(root, &globs)?;
    let mut total = 0usize;
    let mut red: Vec<String> = Vec::new();
    let mut anchored = false;
    for (full, rel) in &files {
        let text = spec::read_text(Path::new(full)).map_err(Fault::input)?;
        let lines: Vec<&str> = text.lines().collect();
        let (count, found) = scan(&text, spec::ValveText::of(rel), &patterns);
        total += count;
        for f in found {
            let valve = if f.reasonless { " (its restatement-exempt valve carries no reason)" } else { "" };
            let p = &patterns[f.pattern];
            anchored |= p.anchor;
            red.push(format!("{}:{}: {}{}: {}", rel, f.line, p.label, valve, lines[f.line - 1].trim()));
        }
    }
    if red.is_empty() {
        let anchors = patterns.iter().filter(|p| p.anchor).count();
        println!(
            "RESTATEMENT-PATTERNS: clean ({} file(s), {} line(s), {} pattern(s), {} anchor(s), {} catalog(s); no line matches a declared restatement or a catalog anchor)",
            files.len(),
            total,
            patterns.len() - anchors,
            anchors,
            catalog_count
        );
        return Ok(0);
    }
    println!(
        "check-restatement-patterns: {} line match(es) of a declared restatement pattern or a catalog anchor, across {} file(s):",
        red.len(),
        files.len()
    );
    for r in &red {
        println!("{}", r);
    }
    println!("  help: replace the restated text with a pointer to the surface that owns it: a link or a section citation. For a copy that must stay, tag '<!-- restatement-exempt: <reason> -->' on its line or the one above (canon-kit/SPEC.md §check-restatement-patterns).");
    if anchored {
        println!("  help: a catalog finding's line restates a rule the named check enforces: cut the line, or point to the check's source (canon-kit/SPEC.md §The enforcement catalog).");
    }
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit::Kind;

    fn owned(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    fn eres(ps: &[&str]) -> Vec<Pattern> {
        patterns(&owned(ps), Vec::new()).expect("compiles")
    }

    const CATALOG: &str = r#"{"schema":"enforcement-catalog/v1","owner":"o","checks":[
        {"id":"live","kind":"hook","mode":"advise","enforces":"e","trigger":"t","source":"s","anchors":["force-push"]},
        {"id":"idle","kind":"other","mode":"off","enforces":"e","trigger":"t","source":"s","anchors":["lockfile"]}]}"#;

    fn scratch(tag: &str, files: &[(&str, &str)]) -> crate::scratch::Scratch {
        let dir = crate::scratch::temp(format!("cw-restatement-patterns-{}.{}", tag, std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("cannot make the scratch tree");
        for (name, body) in files {
            std::fs::write(dir.join(name), body).expect("cannot write a scratch file");
        }
        dir
    }

    fn skip(s: Result<Sources, Fault>) -> Option<&'static str> {
        match s.unwrap_or_else(|e| panic!("refused: {}", e.message)) {
            Sources::Skip(why) => Some(why),
            Sources::Scan(..) => None,
        }
    }

    // spec: canon-kit/SPEC.md §check-restatement-patterns — each knob empty is its own skip, the
    // corpus named first
    #[test]
    fn an_empty_corpus_or_pattern_knob_is_a_named_skip() {
        let globs = owned(&["templates/*.md"]);
        let pats = eres(&["MAX_RETRIES=[0-9]+"]);
        assert_eq!(not_applicable(&[], &pats), Some("no surface declared"));
        assert_eq!(not_applicable(&owned(&[""]), &pats), Some("no surface declared"));
        assert_eq!(not_applicable(&[], &[]), Some("no surface declared"));
        assert_eq!(not_applicable(&globs, &[]), Some("no pattern declared"));
        assert_eq!(not_applicable(&globs, &pats), None);
    }

    // spec: canon-kit/SPEC.md §check-restatement-patterns — an empty pattern knob beside a catalog
    // with a live anchor scans, and an `off` check's anchor declares no pattern
    #[test]
    fn no_pattern_declared_reads_both_sources() {
        let globs = owned(&["templates/*.md"]);
        let idle = CATALOG.replace("\"advise\"", "\"off\"");
        let dir = scratch("both", &[("live.json", CATALOG), ("idle.json", &idle)]);
        assert_eq!(skip(sources(&dir, &globs, &[], &owned(&["live.json"]))), None);
        assert_eq!(skip(sources(&dir, &globs, &[], &owned(&["idle.json"]))), Some("no pattern declared"));
        assert_eq!(skip(sources(&dir, &globs, &[], &[])), Some("no pattern declared"));
        let Sources::Scan(found, catalogs) = sources(&dir, &globs, &owned(&["x"]), &owned(&["live.json"])).ok().unwrap() else {
            panic!("a declared pattern scans");
        };
        let labels: Vec<(&str, bool)> = found.iter().map(|p| (p.label.as_str(), p.anchor)).collect();
        assert_eq!(labels, vec![("CANON_KIT_RESTATEMENT_PATTERNS[0]", false), ("live.json live anchors[0]", true)]);
        assert_eq!(catalogs, 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: canon-kit/SPEC.md §check-restatement-patterns — the catalogs are read before either
    // skip: a member naming no file is exit 2, and a malformed catalog exit 3 with no surface declared
    #[test]
    fn a_catalog_is_refused_before_either_skip() {
        let dir = scratch("first", &[("broken.json", "{\"schema\":\"enforcement-catalog/v2\"}")]);
        let kind = |members: &[&str]| sources(&dir, &[], &[], &owned(members)).err().map(|e| e.kind);
        assert_eq!(kind(&["absent.json"]), Some(Kind::Refused));
        assert_eq!(kind(&["broken.json"]), Some(Kind::Input));
        std::fs::remove_dir_all(&dir).ok();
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
        let (count, found) = scan(text, spec::ValveText::Whole, &eres(&["MAX_RETRIES=[0-9]+", "^export "]));
        assert_eq!(count, 12);
        let got: Vec<(usize, usize, bool)> = found.iter().map(|f| (f.line, f.pattern, f.reasonless)).collect();
        assert_eq!(got, vec![(1, 0, false), (3, 0, false), (3, 1, false), (11, 0, true)]);
    }

    // spec: canon-kit/SPEC.md §check-restatement-patterns — a markdown line naming the valve in
    // inline code holds nothing, where any other file's line is read whole
    #[test]
    fn a_valve_in_inline_code_holds_nothing_on_markdown() {
        let text = "Exempt a line with `restatement-exempt: <reason>`.\nMAX_RETRIES=3\n";
        let pats = eres(&["MAX_RETRIES=[0-9]+"]);
        let lines = |kind| scan(text, kind, &pats).1.iter().map(|f| f.line).collect::<Vec<_>>();
        assert_eq!(lines(spec::ValveText::Markdown), vec![2]);
        assert!(lines(spec::ValveText::Whole).is_empty());
    }
}
