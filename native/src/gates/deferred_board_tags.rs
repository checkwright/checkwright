// spec: queue-kit/SPEC.md §check-deferred-board-tags — every top-level deferred entry carries one
// cost tag and one surface tag on its tag line, and no active-section tag line carries either
use crate::exit;
use crate::queue;
use crate::walk;
use std::path::Path;

// spec: queue-kit/SPEC.md §check-deferred-board-tags — assertion A over one deferred tag line
fn deferred_findings(line: &str, root: &[String], read: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    match queue::field_tags(line, "cost").as_slice() {
        [] => out.push("no [cost:] tag".to_string()),
        [t] => {
            if !t.value.is_some_and(queue::cost_class_valid) {
                out.push(format!(
                    "[cost:{}] is not <recurrence>/<magnitude> ({} / {})",
                    t.raw,
                    queue::COST_RECURRENCES.join("|"),
                    queue::COST_MAGNITUDES.join("|")
                ));
            }
        }
        many => out.push(format!(
            "{} [cost:] tags; an entry carries exactly one",
            many.len()
        )),
    }
    match queue::field_tags(line, "surface").as_slice() {
        [] => out.push("no [surface:] tag".to_string()),
        [t] => {
            let named = t
                .value
                .filter(|v| queue::surface_value_shaped(v))
                .is_some_and(|v| root.iter().any(|e| e == v));
            if !named {
                out.push(format!(
                    "[surface:{}] names no top-level entry of the repository root{}",
                    t.raw, read
                ));
            }
        }
        many => out.push(format!(
            "{} [surface:] tags; an entry carries exactly one",
            many.len()
        )),
    }
    out
}

// spec: queue-kit/SPEC.md §check-deferred-board-tags — assertion B: a promotion drops both tags
fn active_findings(line: &str) -> Vec<String> {
    ["cost", "surface"]
        .iter()
        .filter(|n| !queue::field_tags(line, n).is_empty())
        .map(|n| format!("[{}:] on an active entry; a promotion drops it", n))
        .collect()
}

pub fn run(args: &[String]) -> i32 {
    if args.len() > 2 {
        eprintln!("check-deferred-board-tags: unexpected argument: {}", args[2]);
        return exit::USAGE;
    }
    let sec = match queue::Sections::active_and_deferred() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("check-deferred-board-tags: {}", e);
            return exit::REFUSED;
        }
    };
    let file = match args.first() {
        Some(a) => a.clone(),
        None => match queue::knob_scalar("QUEUE_KIT_QUEUE_FILE") {
            Ok(v) => v,
            Err(e) => {
                eprintln!("check-deferred-board-tags: {}", e);
                return exit::REFUSED;
            }
        },
    };
    let text = match exit::read_configured(&file, "queue file") {
        Ok(t) => t,
        Err(fault) => {
            eprintln!("check-deferred-board-tags: {}", fault);
            return fault.status();
        }
    };
    // spec: queue-kit/SPEC.md §check-deferred-board-tags — the surface value set is the root's own
    // listing, so the consumer's tree is its configuration and no knob carries it
    let root = args.get(1).cloned().unwrap_or_else(|| ".".to_string());
    // spec: queue-kit/SPEC.md §The tag algebra — and the root of the repository holding the
    // configured queue, where that is another one; an operand is judged against its own root
    let holder = match args.first().map_or_else(|| queue::second_holder(&file), |_| Ok(None)) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("check-deferred-board-tags: {}", e);
            return e.status();
        }
    };
    let mut entries: Vec<String> = Vec::new();
    for dir in std::iter::once(&root).chain(holder.as_ref().map(|(h, _)| h)) {
        match walk::list_dir(Path::new(dir)) {
            Ok(v) => entries.extend(v.into_iter().map(|(n, _)| n)),
            Err(e) => {
                eprintln!("check-deferred-board-tags: repository root unreadable: {}", e);
                return exit::INPUT;
            }
        }
    }
    let read = holder.map(|(h, _)| format!(" (read: the subject's root and {})", h)).unwrap_or_default();

    let mut findings: Vec<String> = Vec::new();
    let mut seen = 0usize;
    let lines: Vec<&str> = text.lines().collect();
    for e in queue::entries(&lines, &sec) {
        let tags = e.tags(&lines);
        let found = if sec.is_deferred(&e.section) {
            if e.level != 3 {
                continue;
            }
            seen += 1;
            deferred_findings(tags, &entries, &read)
        } else if sec.active.contains(&e.section) {
            active_findings(tags)
        } else {
            continue;
        };
        for f in found {
            findings.push(format!("{}:{}: {} — {}", file, e.start + 1, e.slug, f));
        }
    }

    if !findings.is_empty() {
        println!("check-deferred-board-tags: deferred board tag violation(s) (an entry's cost class");
        println!("and primary surface ride its tag line, the only line the board's readers scan):");
        for f in &findings {
            println!("  {}", f);
        }
        println!("  help: give each deferred tag line exactly one [cost: <recurrence>/<magnitude>],");
        println!("        classed from the entry's own cost prose, and one [surface: <entry>] naming");
        println!("        the top-level root entry it mainly changes; a promotion drops both");
        println!("        (queue-kit/SPEC.md section check-deferred-board-tags).");
        return 1;
    }

    println!(
        "DEFERRED-BOARD-TAGS: clean ({} {} entr{} tagged with one cost and one surface, no active entry carrying either, in {})",
        seen,
        sec.deferred,
        if seen == 1 { "y" } else { "ies" },
        file
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> Vec<String> {
        vec!["TASK-QUEUE.md".to_string(), "widget-kit".to_string()]
    }

    #[test]
    fn a_tag_line_with_one_valid_tag_of_each_is_clean() {
        let line = "[cost: iteration/high] [surface: widget-kit]";
        assert!(deferred_findings(line, &root(), "").is_empty());
    }

    #[test]
    fn an_absent_tag_is_named_per_tag() {
        let got = deferred_findings("", &root(), "");
        assert_eq!(got, vec!["no [cost:] tag", "no [surface:] tag"]);
    }

    #[test]
    fn a_value_outside_the_closed_grammar_or_the_root_listing_reds() {
        let bad_cost = "[cost: weekly/high] [surface: widget-kit]";
        assert_eq!(deferred_findings(bad_cost, &root(), "").len(), 1);
        let spaced = "[cost:once/low] [surface: widget-kit]";
        assert_eq!(deferred_findings(spaced, &root(), "").len(), 1);
        let missing = "[cost: once/low] [surface: no-such-kit]";
        assert_eq!(deferred_findings(missing, &root(), "").len(), 1);
        let pathy = "[cost: once/low] [surface: widget-kit/README.md]";
        assert_eq!(deferred_findings(pathy, &root(), "").len(), 1);
    }

    #[test]
    fn a_repeated_tag_reds_even_when_each_instance_is_valid() {
        let line = "[cost: once/low] [cost: event/low] [surface: widget-kit]";
        assert_eq!(
            deferred_findings(line, &root(), ""),
            vec!["2 [cost:] tags; an entry carries exactly one"]
        );
    }

    #[test]
    fn an_active_tag_line_carrying_either_tag_reds() {
        assert_eq!(active_findings("[surface: widget-kit]").len(), 1);
        assert!(active_findings("the cost: prose is not a tag").is_empty());
    }
}
