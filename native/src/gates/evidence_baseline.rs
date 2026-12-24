// spec: evidence-kit/SPEC.md §check-evidence-baseline — baseline grammar, blocking-slug
// liveness against the task source, per-suite manifest↔disk set equality, and flip causation
use crate::evidence::data_lines;
use crate::exit;
use crate::spec::{unasked, Task};
use crate::stages;
use crate::walk;
use std::path::Path;

fn knob_or(args: &[String], at: usize, knob: &str) -> Result<String, String> {
    match args.get(at).filter(|a| !a.is_empty()) {
        Some(v) => Ok(v.clone()),
        None => walk::knob_scalar(knob),
    }
}

// spec: evidence-kit/SPEC.md §check-evidence-baseline — the row shape's four leading fields, with
// whatever follows the slug kept whole as the one optional fifth token
fn fields(line: &str) -> (String, String, String, String, String) {
    let f: Vec<&str> = line.split_whitespace().collect();
    let at = |i: usize| f.get(i).copied().unwrap_or("").to_string();
    (at(0), at(1), at(2), at(3), f[4.min(f.len())..].join(" "))
}

// spec: evidence-kit/SPEC.md §check-evidence-baseline — blocking-slug liveness reads each queue
// slug with the section it sits under, so a slug held only by the done section reads stale; the
// entry and done-line grammar is queue-kit/SPEC.md §The queue format's
fn queue_entries(text: &str) -> Vec<(String, String)> {
    let shaped = |s: &str| {
        let b = s.as_bytes();
        !b.is_empty()
            && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
            && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
    };
    let mut sec = String::new();
    let mut out = Vec::new();
    let mut in_entry = false;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("##") {
            if rest.starts_with([' ', '\t']) {
                sec = rest.trim_start_matches([' ', '\t']).trim_end().to_string();
                in_entry = false;
                continue;
            }
        }
        let slug = match line.strip_prefix("#### ").or_else(|| line.strip_prefix("### ")) {
            Some(rest) => {
                in_entry = true;
                rest.trim_end()
            }
            None => match line.strip_prefix("- ").filter(|_| !in_entry) {
                Some(rest) => rest.trim(),
                None => continue,
            },
        };
        if shaped(slug) {
            out.push((slug.to_string(), sec.clone()));
        }
    }
    out
}

const GRAMMAR: &str = "<suite> <scenario> <status> [<slug> [reproduces-at=<rev>]]";

// spec: evidence-kit/SPEC.md §Baseline manifest — the fifth token's one legal shape, a head in
// the 7-to-40 lowercase-hex form `--enter-stage` writes
fn reproduces_at(tok: &str) -> Option<&str> {
    let rev = tok.strip_prefix("reproduces-at=")?;
    let hex = rev.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    ((7..=40).contains(&rev.len()) && hex).then_some(rev)
}

struct Row<'a> {
    line: &'a str,
    suite: String,
    scenario: String,
    status: String,
    rev: Option<String>,
}

// spec: evidence-kit/SPEC.md §check-evidence-baseline — a flip is a row held red now whose
// scenario the prior baseline held `pass`; a scenario the prior baseline lacks is never one
fn untokened_flips<'r, 'a>(prior: &str, rows: &'r [Row<'a>]) -> Vec<&'r Row<'a>> {
    let passed: Vec<(String, String)> = data_lines(prior)
        .iter()
        .map(|l| fields(l))
        .filter(|f| f.2 == "pass")
        .map(|f| (f.0, f.1))
        .collect();
    rows.iter()
        .filter(|r| r.status == "fail" || r.status == "ignore")
        .filter(|r| r.rev.is_none())
        .filter(|r| passed.iter().any(|(s, sc)| *s == r.suite && *sc == r.scenario))
        .collect()
}

// spec: evidence-kit/SPEC.md §check-evidence-baseline — the flip assertion: Ok carries the clean
// line's account of which branch ran, Err the fail-closed refusal
fn flip_causation(baseline: &str, state: &str, rows: &[Row], errors: &mut Vec<String>) -> Result<String, String> {
    // spec: gate-sdk/SPEC.md §Layout and configuration — the start, the baseline at it and every
    // reproduces-at head are read through the repository holding the state file, whose HEAD the
    // stamps carry
    let Some((top, start)) = stages::iteration_start_held(state)? else {
        return Ok("flip causation off: no iteration-start commit".to_string());
    };
    let closed = |what: String| {
        format!("{} — the check could not run; treating as failure (not clean)", what)
    };
    let prior = crate::evidence::baseline_at(&start, "the iteration start", baseline)?;
    let flips = untokened_flips(&prior, rows);
    for r in &flips {
        errors.push(format!(
            "{} {} passed at the iteration start {} and is now {}; a hold needs reproduces-at=<rev> at or before {}, or the red is a regression to fix: {}",
            r.suite, r.scenario, start, r.status, start, r.line
        ));
    }
    for r in rows {
        let Some(rev) = &r.rev else { continue };
        if !stages::commit_resolves_in(&top, rev) {
            errors.push(format!("reproduces-at '{}' resolves to no commit: {}", rev, r.line));
            continue;
        }
        let anc = crate::since_base::is_ancestor(&top, rev, &start)
            .map_err(|_| closed(format!("cannot order {} against the iteration start {}", rev, start)))?;
        if !anc {
            errors.push(format!(
                "reproduces-at '{}' names a commit inside the iteration (not at or before its start {}): {}",
                rev, start, r.line
            ));
        }
    }
    Ok(format!("flip causation judged against the iteration start {}", start))
}

pub fn run(args: &[String]) -> i32 {
    let (baseline, queue, state, globs, permanent, done) = match (
        knob_or(args, 0, "EVIDENCE_KIT_BASELINE_FILE"),
        knob_or(args, 1, "EVIDENCE_KIT_QUEUE_FILE"),
        knob_or(args, 2, "EVIDENCE_KIT_STATE_FILE"),
        walk::knob_map("EVIDENCE_KIT_SCENARIO_GLOBS"),
        walk::knob_array("EVIDENCE_KIT_PERMANENT_SLUGS"),
        walk::knob_scalar("EVIDENCE_KIT_DONE_SECTION"),
    ) {
        (Ok(a), Ok(b), Ok(e), Ok(c), Ok(d), Ok(f)) => (a, b, e, c, d, f),
        (a, b, e, c, d, f) => {
            let err = [a.err(), b.err(), e.err(), c.err(), d.err(), f.err()]
                .into_iter()
                .flatten()
                .next()
                .unwrap_or_default();
            eprintln!("check-evidence-baseline: {}", err);
            return exit::REFUSED;
        }
    };

    if !Path::new(&baseline).is_file() {
        println!("EVIDENCE-BASELINE: baseline not found: {}", baseline);
        println!("  help: create {} with a comment header and one '{}' line per known scenario", baseline, GRAMMAR);
        return 1;
    }
    let btext = match std::fs::read(&baseline) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => {
            eprintln!(
                "check-evidence-baseline: cannot read {}: {} — the check could not run; treating as failure (not clean)",
                baseline, e
            );
            return exit::INPUT;
        }
    };
    let blines = data_lines(&btext);

    let mut errors: Vec<String> = Vec::new();
    let mut blocking: Vec<String> = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    for line in &blines {
        let (suite, scenario, status, slug, rest) = fields(line);
        if suite.is_empty() || scenario.is_empty() || status.is_empty() {
            errors.push(format!("malformed line (want '{}'): {}", GRAMMAR, line));
            continue;
        }
        let rev = if rest.is_empty() {
            None
        } else if let Some(rev) = reproduces_at(&rest) {
            Some(rev.to_string())
        } else {
            errors.push(format!(
                "too many fields (a slug is a single token, and the only fifth field is reproduces-at=<rev>): {}",
                line
            ));
            continue;
        };
        match status.as_str() {
            "pass" => {
                if !slug.is_empty() {
                    errors.push(format!("a 'pass' scenario takes no blocking slug: {}", line));
                }
                if rev.is_some() {
                    errors.push(format!("a 'pass' scenario takes no reproduces-at token: {}", line));
                }
            }
            "fail" | "ignore" => {
                if slug.is_empty() {
                    errors.push(format!(
                        "a '{}' scenario requires a blocking slug (a live task or permanent marker): {}",
                        status, line
                    ));
                } else if !blocking.contains(&slug) {
                    blocking.push(slug);
                }
            }
            _ => errors.push(format!(
                "bad status '{}' (want pass|fail|ignore): {}",
                status, line
            )),
        }
        rows.push(Row { line, suite, scenario, status, rev });
    }

    blocking.sort();
    let lookup = match crate::spec::gate_task_lookup(".") {
        Ok(l) => l,
        Err(e) => {
            eprintln!("check-evidence-baseline: {}", e);
            return e.status();
        }
    };
    // spec: evidence-kit/SPEC.md §check-evidence-baseline — a set command answers in place of the
    // queue, for every slug that is no permanent marker
    if let Some(lookup) = &lookup {
        for slug in blocking.iter().filter(|s| !permanent.contains(s)) {
            match lookup.resolve(slug) {
                Ok(Task::Live(_)) => {}
                Ok(Task::Closed(_)) => errors.push(format!(
                    "blocking slug '{}' is a closed task by {} — stale; promote the scenario or repoint the slug",
                    slug,
                    lookup.source()
                )),
                Ok(Task::Unknown) => errors.push(format!(
                    "blocking slug '{}' resolves to no live task in {} and no permanent marker{}",
                    slug,
                    lookup.source(),
                    unasked(slug)
                )),
                Err(e) => {
                    eprintln!("check-evidence-baseline: {}", e);
                    return e.status();
                }
            }
        }
    } else if !blocking.is_empty() {
        let qtext = std::fs::read(&queue)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let entries = queue_entries(&qtext);
        let live: Vec<&String> = entries
            .iter()
            .filter(|(_, sec)| *sec != done)
            .map(|(s, _)| s)
            .collect();
        for slug in &blocking {
            if permanent.contains(slug) || live.contains(&slug) {
                continue;
            }
            if entries.iter().any(|(s, sec)| s == slug && *sec == done) {
                errors.push(format!(
                    "blocking slug '{}' is a task under '## {}' — stale; promote the scenario or repoint the slug",
                    slug, done
                ));
            } else {
                errors.push(format!(
                    "blocking slug '{}' resolves to no live task in {} and no permanent marker",
                    slug, queue
                ));
            }
        }
    }

    for (suite, glob) in &globs {
        let parts: Vec<String> = glob.split_whitespace().map(String::from).collect();
        // spec: evidence-kit/SPEC.md §check-evidence-baseline — unpruned: a suite's scenarios
        // live under `gate-tests/`, a prune-set member
        let files = match walk::glob_files(Path::new("."), &parts) {
            Ok(f) => f,
            Err(e) => {
                eprintln!(
                    "check-evidence-baseline: {} — the check could not run; treating as failure (not clean)",
                    e
                );
                return exit::INPUT;
            }
        };
        let mut on_disk: Vec<String> = files
            .iter()
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(String::from))
            .collect();
        on_disk.sort();
        on_disk.dedup();
        let mut in_base: Vec<String> = blines
            .iter()
            .filter_map(|l| {
                let f: Vec<&str> = l.split_whitespace().collect();
                match (f.first(), f.get(1)) {
                    (Some(s), Some(sc)) if *s == suite => Some(sc.to_string()),
                    _ => None,
                }
            })
            .collect();
        in_base.sort();
        in_base.dedup();
        for s in &in_base {
            if !on_disk.contains(s) {
                errors.push(format!(
                    "suite '{}': baseline scenario '{}' matches no file under glob '{}'",
                    suite, s, glob
                ));
            }
        }
        for s in &on_disk {
            if !in_base.contains(s) {
                errors.push(format!(
                    "suite '{}': on-disk scenario '{}' (glob '{}') has no baseline line",
                    suite, s, glob
                ));
            }
        }
    }

    // spec: evidence-kit/SPEC.md §check-evidence-baseline — suite coverage in both directions
    // against EVIDENCE_KIT_SUITES; an empty roster disarms both
    let suites = match walk::knob_array("EVIDENCE_KIT_SUITES") {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "check-evidence-baseline: {} — the check could not run; treating as failure (not clean)",
                e
            );
            return exit::REFUSED;
        }
    };
    if !suites.is_empty() {
        let covered: Vec<&str> = blines
            .iter()
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        for s in &suites {
            if !covered.contains(&s.as_str()) {
                errors.push(format!(
                    "configured suite '{}' carries no baseline row — a scenario going absent in it reds nothing",
                    s
                ));
            }
        }
        let mut orphans: Vec<&str> = covered.iter().copied().filter(|c| !suites.iter().any(|s| s == c)).collect();
        orphans.sort_unstable();
        orphans.dedup();
        for o in orphans {
            errors.push(format!(
                "baseline row(s) for suite '{}', which is not a configured suite — nothing runs it, so its rows assert nothing; delete them",
                o
            ));
        }
    }

    let flip = match flip_causation(&baseline, &state, &rows, &mut errors) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("check-evidence-baseline: {}", e);
            return exit::TOOL;
        }
    };

    if !errors.is_empty() {
        println!(
            "EVIDENCE-BASELINE: {} issue(s) in {}:",
            errors.len(),
            baseline
        );
        for e in &errors {
            println!("  {}", e);
        }
        println!("  help: each line is '{}'; a fail/ignore carries a live blocking slug; a row held red that passed at the iteration start carries reproduces-at=<rev> naming a commit at or before that start where its red reproduces (else it is a regression to fix); every configured suite owes at least one row, bought by configuring a parser rather than by hand-authoring rows, and a row whose suite left the roster is deleted; the baseline is edited by human commit only, and moving a row stales every evidence line recorded against the old baseline, so re-run the suite with --run-validate and commit a fresh line in the evidence manifest before the close entry (evidence-kit/SPEC.md §check-evidence-manifest)", GRAMMAR);
        return 1;
    }
    println!(
        "EVIDENCE-BASELINE: clean ({} scenario(s) over {} configured suite(s); grammar, slug liveness, suite coverage, and scenario coverage hold in {}; {})",
        blines.len(),
        suites.len(),
        baseline,
        flip
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §Layout and configuration — under a split layout the start, the baseline
    // at it and a reproduces-at head are all the designated repository's, so a flip is judged there
    // rather than switched off by a start the subject does not resolve
    #[test]
    fn a_split_layout_judges_flip_causation_in_the_repository_holding_the_state() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "flip-held", |s| {
            let baseline = walk::knob_scalar("EVIDENCE_KIT_BASELINE_FILE").expect("the baseline");
            let state = walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE").expect("the state file");
            assert!(walk::under(&s.root, &baseline), "the baseline follows the designation: {}", baseline);
            s.write(&baseline[s.root.len() + 1..], "# baseline\n---\nu a pass\n");
            let head = crate::stages::tests::seed_split_state(s);
            let rows = [
                Row { line: "u a fail", suite: "u".into(), scenario: "a".into(), status: "fail".into(), rev: None },
                Row { line: "u a fail s", suite: "u".into(), scenario: "a".into(), status: "fail".into(), rev: Some(head.clone()) },
            ];
            let mut errors = Vec::new();
            let judged = flip_causation(&baseline, &state, &rows, &mut errors).expect("the judgment runs");
            assert_eq!(judged, format!("flip causation judged against the iteration start {}", head));
            assert_eq!(errors.len(), 1, "one untokened flip, and the start itself reproduces: {:?}", errors);
            assert!(errors[0].contains("passed at the iteration start"), "{}", errors[0]);
        });
    }

    // spec: evidence-kit/SPEC.md §check-evidence-baseline — the row shape: everything past the
    // slug stays one token, so a row carrying more than the optional fifth is a grammar error
    #[test]
    fn a_fifth_field_lands_in_rest_and_a_short_line_leaves_the_tail_empty() {
        assert_eq!(
            fields("u a fail slug extra tail"),
            (
                "u".into(),
                "a".into(),
                "fail".into(),
                "slug".into(),
                "extra tail".into()
            )
        );
        assert_eq!(
            fields("u a pass"),
            ("u".into(), "a".into(), "pass".into(), String::new(), String::new())
        );
    }

    // spec: evidence-kit/SPEC.md §check-evidence-baseline — an entry heading claims the section it
    // sits under, a `### ` heading is not a section line, and a non-slug heading claims nothing
    #[test]
    fn an_entry_heading_claims_the_section_heading_above_it() {
        let q = "## New Features\n### live-one\nx\n- body-item\n### Sub\n## Done\n- gone\n- **bold** not an entry\n";
        assert_eq!(
            queue_entries(q),
            vec![
                ("live-one".to_string(), "New Features".to_string()),
                ("gone".to_string(), "Done".to_string()),
            ]
        );
    }

    // spec: evidence-kit/SPEC.md §Baseline manifest — the fifth token takes one shape only
    #[test]
    fn only_a_hex_head_is_a_reproduces_at_token() {
        assert_eq!(reproduces_at("reproduces-at=af66137c"), Some("af66137c"));
        assert_eq!(reproduces_at("reproduces-at=AF66137C"), None);
        assert_eq!(reproduces_at("reproduces-at=af661"), None);
        assert_eq!(reproduces_at("reproduces-at=af66137c extra"), None);
        assert_eq!(reproduces_at("other=af66137c"), None);
    }

    // spec: evidence-kit/SPEC.md §check-evidence-baseline — a flip is prior `pass` to held red with
    // no token; a tokened row, a row red already, and a scenario new since the start are not
    #[test]
    fn a_flip_is_a_prior_pass_held_red_without_a_token() {
        let row = |line: &'static str| {
            let (suite, scenario, status, _, rest) = fields(line);
            Row { line, suite, scenario, status, rev: reproduces_at(&rest).map(String::from) }
        };
        let rows = vec![
            row("u flipped fail t"),
            row("u held ignore t reproduces-at=af66137c"),
            row("u was-red fail t"),
            row("u new fail t"),
            row("u still pass"),
        ];
        let prior = "# h\nu flipped pass\nu held pass\nu was-red fail t\nu still pass\n";
        let got: Vec<&str> = untokened_flips(prior, &rows).iter().map(|r| r.line).collect();
        assert_eq!(got, vec!["u flipped fail t"]);
    }
}
