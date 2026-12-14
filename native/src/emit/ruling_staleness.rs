// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the reporting arm over a consumer's
// ruling record: it dispatches each declared oracle, reports every conditioned ruling left
// undeclared, quotes the citing sites, and proposes no edit.
use crate::exit::Fault;
use crate::{proc, programs};
use crate::walk;
use std::path::Path;

pub const USAGE: &str = "usage: --emit ruling-staleness [\"<ruling name>\"…]";

const WS: [char; 5] = [' ', '\t', '\x0b', '\x0c', '\r'];

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the declared roster; the arm's own
// knobs default empty or inert kit-side, so an adopter keeping no ruling record reaches a
// configured-off report rather than a broken arm, and the prune set bounds the citer walk.
pub const KNOBS: &[&str] = &[
    "LIFECYCLE_KIT_RULING_RECORD",
    "LIFECYCLE_KIT_RULING_CITERS",
    "LIFECYCLE_KIT_RULING_ORACLE_TIMEOUT",
    "GATE_SDK_PRUNE_DIRS",
    "GATE_SDK_PRUNE_EXTRA_DIRS",
    crate::walk::PRUNE_PATHS_KNOB,
];

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the deliberately weak, FP-bearing prose
// match that finds a conditioned ruling nobody declared. It is generic forward-looking English, so
// it is kit mechanism rather than any consumer's vocabulary, and it reports rather than reds.
const FORWARD_PHRASES: &[&str] = &[
    "discharge event",
    "only once",
    "at which point",
    "unblocks on",
    "unblocks when",
    "stays gated",
    "reopens",
    "until that",
    "until the",
    "waits on",
    "once that",
];

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the valve that excuses a paragraph
// stating the record's contract from the undeclared pass alone.
const VALVE_LEAD: &str = "<!-- undeclared-condition-exempt:";

pub struct Declared {
    pub name: String,
    pub oracle: String,
    pub line: usize,
}

pub struct Undeclared {
    pub line: usize,
    pub excerpt: String,
}

pub struct Malformed {
    pub line: usize,
    pub raw: String,
    pub want: &'static str,
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the oracle contract's three bands. The
// third exists so a broken oracle can never read as a fired condition, which is why a dispatch
// failure is its own variant rather than a `NotFired` with a note.
pub enum Band {
    Fired(String),
    NotFired,
    Manual(String),
    DispatchFailure(String),
}

impl Band {
    pub fn label(&self) -> &'static str {
        match self {
            Band::Fired(_) => "fired",
            Band::NotFired => "not-fired",
            Band::Manual(_) => "manual",
            Band::DispatchFailure(_) => "dispatch-failure",
        }
    }

    pub fn evidence(&self) -> &str {
        match self {
            Band::Fired(e) => e,
            Band::NotFired => "-",
            Band::Manual(p) => p,
            Band::DispatchFailure(e) => e,
        }
    }
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the two body-line declarations, read
// with the fence skip and the full-line lead token the sibling roster arm already established, so
// the grammar stays quotable in the surface that specifies it.
fn body_lines(text: &str) -> Vec<(usize, &str)> {
    let mut out: Vec<(usize, &str)> = Vec::new();
    let mut fence = crate::spec::Fence::default();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start_matches(WS);
        if fence.delimits(line) {
            continue;
        }
        if !fence.is_open() {
            out.push((i + 1, t));
        }
    }
    out
}

fn declarations<'a>(text: &'a str, lead: &str) -> Vec<(usize, &'a str)> {
    body_lines(text)
        .into_iter()
        .filter_map(|(line, t)| {
            let rest = t.strip_prefix(lead)?;
            rest.starts_with(WS).then(|| (line, rest.trim_matches(WS)))
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the contract-paragraph valve, read with
// the declarations' fence skip and trim; a `None` reason is a valve that excuses nothing.
fn valves(text: &str) -> Vec<(usize, &str, Option<&str>)> {
    body_lines(text)
        .into_iter()
        .filter_map(|(line, t)| {
            let rest = t.strip_prefix(VALVE_LEAD)?;
            let reason = rest
                .trim_end_matches(WS)
                .strip_suffix("-->")
                .map(|r| r.trim_matches(WS))
                .filter(|r| !r.is_empty());
            Some((line, rest.trim_matches(WS), reason))
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — one or more names, appended and never
// rewritten: a single declared name is insufficient by construction, one measured site having
// survived its own repair by writing the ruling's noun a single word differently.
pub fn ruling_names(text: &str) -> Vec<Vec<String>> {
    declarations(text, "ruling:")
        .into_iter()
        .map(|(_, rest)| split_names(rest))
        .collect()
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — a `ruling:` line carries names, not one
// name per token: a proper noun with spaces in it is the common case, so the separator is a
// two-space run and a single space stays inside a name.
fn split_names(rest: &str) -> Vec<String> {
    rest.split("  ")
        .map(|n| n.trim_matches(WS).to_string())
        .filter(|n| !n.is_empty())
        .collect()
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the one reader of a `discharge:` body,
// so a line this rejects is unreadable everywhere: the discharge report drops it, the malformed band
// reports it, and the undeclared pass no longer counts it as a declaration.
fn split_discharge(rest: &str) -> Option<(String, String)> {
    let (name, oracle) = rest.split_once("  ").or_else(|| rest.split_once(' '))?;
    let name = name.trim_matches(WS).to_string();
    let oracle = oracle.trim_matches(WS).to_string();
    if name.is_empty() || oracle.is_empty() {
        return None;
    }
    Some((name, oracle))
}

pub fn discharges(text: &str) -> Vec<Declared> {
    declarations(text, "discharge:")
        .into_iter()
        .filter_map(|(line, rest)| {
            let (name, oracle) = split_discharge(rest)?;
            Some(Declared { name, oracle, line })
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the fourth band: a hand-written
// declaration neither reader can read is reported as malformed rather than dropped, because dropped
// it composes with the undeclared pass into a typo that is worse than writing nothing.
pub fn malformed(text: &str) -> Vec<Malformed> {
    let mut out: Vec<Malformed> = Vec::new();
    for (line, rest) in declarations(text, "discharge:") {
        if split_discharge(rest).is_none() {
            out.push(Malformed {
                line,
                raw: rest.to_string(),
                want: "discharge: <name>  <oracle> — a name and a command, separated",
            });
        }
    }
    for (line, rest) in declarations(text, "ruling:") {
        if split_names(rest).is_empty() {
            out.push(Malformed {
                line,
                raw: rest.to_string(),
                want: "ruling: <name>[  <name>…] — at least one non-empty name",
            });
        }
    }
    for (line, raw, reason) in valves(text) {
        if reason.is_none() {
            out.push(Malformed {
                line,
                raw: raw.to_string(),
                want: "<!-- undeclared-condition-exempt: <reason> --> — a non-empty reason",
            });
        }
    }
    out.sort_by_key(|m| m.line);
    out
}

fn paragraphs(text: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut start = 0usize;
    let mut buf: Vec<&str> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim_matches(WS).is_empty() {
            if !buf.is_empty() {
                out.push((start + 1, buf.join("\n")));
                buf.clear();
            }
            continue;
        }
        if buf.is_empty() {
            start = i;
        }
        buf.push(line);
    }
    if !buf.is_empty() {
        out.push((start + 1, buf.join("\n")));
    }
    out
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — an undeclared condition is reported,
// never inherited, and the pass reads well-formed declarations only: a paragraph is excused by a
// `discharge:` line the arm can read, never by the token's presence.
pub fn undeclared(text: &str) -> Vec<Undeclared> {
    let valved: Vec<usize> = valves(text)
        .into_iter()
        .filter(|(_, _, reason)| reason.is_some())
        .map(|(line, _, _)| line)
        .collect();
    paragraphs(text)
        .into_iter()
        .filter(|(start, p)| {
            let low = p.to_lowercase();
            let end = start + p.lines().count();
            FORWARD_PHRASES.iter().any(|ph| low.contains(ph))
                && !valved.iter().any(|v| (*start..end).contains(v))
                && !p.lines().any(|l| match l.trim_start_matches(WS).strip_prefix("discharge:") {
                    Some(rest) if rest.starts_with(WS) => {
                        split_discharge(rest.trim_matches(WS)).is_some()
                    }
                    _ => false,
                })
        })
        .map(|(line, p)| Undeclared {
            line,
            excerpt: excerpt(&p),
        })
        .collect()
}

fn excerpt(p: &str) -> String {
    let one = p
        .lines()
        .map(|l| l.trim_matches(WS))
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = String::new();
    for c in one.chars() {
        if out.chars().count() >= 110 {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the kit interprets nothing: it
// dispatches the declared command and reports which band it landed in. The shell is what makes the
// declaration a command line rather than a program-plus-argv the record would have to quote.
fn dispatch(oracle: &str, timeout: u64) -> Band {
    if let Some(prose) = manual_prose(oracle) {
        return Band::Manual(prose);
    }
    match proc::run_bounded_capture(&programs::BASH, &["-c", oracle], timeout, &[], None) {
        Err(e) => Band::DispatchFailure(e),
        Ok(None) => Band::DispatchFailure(format!("exceeded the {}s bound", timeout)),
        Ok(Some((code, bytes))) => {
            let text = String::from_utf8_lossy(&bytes);
            let first = text
                .lines()
                .map(|l| l.trim_matches(WS))
                .find(|l| !l.is_empty())
                .unwrap_or("");
            if code == 0 && !first.is_empty() {
                Band::Fired(first.to_string())
            } else {
                Band::NotFired
            }
        }
    }
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the literal `manual` operand, which is
// the case that forced it rather than an escape hatch: a condition resolving only against a surface
// no tracked oracle reaches reports as owed to judgment instead of being silently skipped.
fn manual_prose(oracle: &str) -> Option<String> {
    if oracle == "manual" {
        return Some("-".to_string());
    }
    oracle
        .strip_prefix("manual")
        .filter(|r| r.starts_with(WS))
        .map(|r| r.trim_matches(WS).to_string())
}

fn cite_corpus(base: &str, record: &str) -> Result<Vec<String>, Fault> {
    let globs = walk::knob_array("LIFECYCLE_KIT_RULING_CITERS").map_err(Fault::refused)?;
    let mut out: Vec<String> = Vec::new();
    for p in walk::glob_corpus(Path::new(base), &globs).map_err(Fault::input)? {
        let s = p.display().to_string();
        let rel = walk::rel_under(base, &s)
            .unwrap_or_else(|| s.trim_start_matches("./"))
            .to_string();
        if rel != record && !out.contains(&rel) {
            out.push(rel);
        }
    }
    out.sort();
    Ok(out)
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the citing line is quoted verbatim so a
// reader judges the claim rather than the match: past evidence and a live restatement have no
// syntactic tell, so the arm never says a citation is wrong.
fn citing_rows(base: &str, corpus: &[String], name: &str) -> Result<Vec<String>, Fault> {
    let needle = name.to_lowercase();
    let mut rows: Vec<String> = Vec::new();
    for rel in corpus {
        // spec: gate-sdk/SPEC.md §The port-candidate criteria — an absolute glob's hit outside the
        // root keeps its absolute spelling, so it is read where it is rather than joined under the base
        let at = if walk::path_root(rel).is_some() { rel.clone() } else { format!("{}/{}", base, rel) };
        let text = std::fs::read(&at)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|e| Fault::input(format!("cannot read citing file {}: {}", at, e)))?;
        for (i, line) in text.lines().enumerate() {
            if line.to_lowercase().contains(&needle) {
                rows.push(format!(
                    "{}\t{}:{}\t{}",
                    name,
                    rel,
                    i + 1,
                    line.trim_matches(WS)
                ));
            }
        }
    }
    Ok(rows)
}

fn timeout_secs() -> Result<u64, Fault> {
    let raw = walk::knob_scalar("LIFECYCLE_KIT_RULING_ORACLE_TIMEOUT").map_err(Fault::refused)?;
    raw.trim_matches(WS).parse::<u64>().map_err(|_| {
        Fault::refused(format!(
            "LIFECYCLE_KIT_RULING_ORACLE_TIMEOUT is '{}' — a positive integer of seconds is the \
             only value that bounds a dispatch",
            raw
        ))
    })
}

// spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the argv tail names rulings a session is
// about to retire, so the citing report answers "what would go stale" for a retirement the record
// does not yet carry. With no operand the report covers exactly the fired conditions.
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let args = super::file_survey::positionals(args, "ruling name")
        .map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    let record = walk::knob_scalar("LIFECYCLE_KIT_RULING_RECORD").map_err(Fault::refused)?;
    let record = record.trim_matches(WS).to_string();
    if record.is_empty() {
        return Ok("ruling-staleness: no ruling record configured \
                   (LIFECYCLE_KIT_RULING_RECORD is empty) — nothing to report\n"
            .to_string());
    }
    let base = match walk::toplevel_opt().map_err(Fault::tool)? {
        Some(t) => t,
        None => walk::cwd().map_err(Fault::tool)?,
    };
    let path = walk::abs_against(&base, &record);
    let text = crate::emit::read_text(&path).map_err(|e| Fault::reading(&path, e))?;
    let timeout = timeout_secs()?;

    let mut out = String::new();
    out.push_str(&format!("== discharge report ({}) ==\n", record));
    let declared = discharges(&text);
    let mut fired: Vec<String> = Vec::new();
    if declared.is_empty() {
        out.push_str("(no discharge: declaration on the record)\n");
    }
    for d in &declared {
        let band = dispatch(&d.oracle, timeout);
        if matches!(band, Band::Fired(_)) {
            fired.push(d.name.clone());
        }
        out.push_str(&format!(
            "{}\t{}\t{}:{}\t{}\n",
            d.name,
            band.label(),
            record,
            d.line,
            band.evidence()
        ));
    }

    out.push_str("\n== malformed declarations ==\n");
    let bad = malformed(&text);
    if bad.is_empty() {
        out.push_str("(none)\n");
    }
    for m in &bad {
        out.push_str(&format!("{}:{}\t{}\twant: {}\n", record, m.line, m.raw, m.want));
    }

    out.push_str("\n== undeclared conditions ==\n");
    let holes = undeclared(&text);
    if holes.is_empty() {
        out.push_str("(none)\n");
    }
    for h in &holes {
        out.push_str(&format!("{}:{}\t{}\n", record, h.line, h.excerpt));
    }

    out.push_str("\n== citing sites ==\n");
    let mut subjects: Vec<String> = fired;
    for a in args {
        let a = a.trim_matches(WS).to_string();
        if !a.is_empty() && !subjects.contains(&a) {
            subjects.push(a);
        }
    }
    if subjects.is_empty() {
        out.push_str("(no fired condition and no named ruling — nothing to sweep)\n");
        return Ok(out);
    }
    let corpus = cite_corpus(&base, &record)?;
    let declared_names = ruling_names(&text);
    let mut rows: Vec<String> = Vec::new();
    for s in &subjects {
        let names = declared_names
            .iter()
            .find(|set| set.iter().any(|n| n.eq_ignore_ascii_case(s)))
            .cloned()
            .unwrap_or_else(|| vec![s.clone()]);
        for n in names {
            rows.extend(citing_rows(&base, &corpus, &n)?);
        }
    }
    if rows.is_empty() {
        out.push_str("(no citing site)\n");
    }
    for r in rows {
        out.push_str(&r);
        out.push('\n');
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the declaration grammar: a fenced
    // example is quotation, and a `ruling:` line carries names rather than tokens, so a proper noun
    // with a space in it survives the split that separates two names.
    #[test]
    fn names_split_on_a_two_space_run_and_a_fenced_declaration_is_quotation() {
        let text = "ruling: the seam sweep  seam-sweep-remainder\n\
                    ```\nruling: fenced\n```\n\
                    ruling:nospace\n";
        assert_eq!(
            ruling_names(text),
            vec![vec![
                "the seam sweep".to_string(),
                "seam-sweep-remainder".to_string()
            ]]
        );
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the oracle runs to end of line, so
    // the split takes the name and leaves the whole command; a declaration with no command at all
    // is not a condition and is dropped rather than dispatched as an empty one.
    #[test]
    fn a_discharge_takes_the_first_field_as_the_name_and_the_rest_as_the_command() {
        let d = discharges("discharge: a-ruling  git log --oneline -1 | grep x\n");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].name, "a-ruling");
        assert_eq!(d[0].oracle, "git log --oneline -1 | grep x");
        assert!(discharges("discharge: lonely\n").is_empty());
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the `manual` operand reports as
    // owed to judgment and reaches no dispatcher, which is the difference between a probe that
    // knows what it cannot answer and one that answers wrongly.
    #[test]
    fn manual_is_recognised_bare_and_with_its_prose_and_never_as_a_command() {
        assert_eq!(manual_prose("manual"), Some("-".to_string()));
        assert_eq!(
            manual_prose("manual the local brief records it"),
            Some("the local brief records it".to_string())
        );
        assert_eq!(manual_prose("manual-ish thing"), None);
        assert!(matches!(dispatch("manual x", 1), Band::Manual(_)));
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the three bands, and the one that
    // matters: a clean run printing nothing is NOT fired, so an oracle whose grep found nothing
    // cannot read as a discharged ruling.
    #[test]
    fn only_a_clean_run_that_prints_is_a_fired_condition() {
        assert!(matches!(dispatch("echo hit", 5), Band::Fired(_)));
        assert!(matches!(dispatch("true", 5), Band::NotFired));
        assert!(matches!(dispatch("echo out; false", 5), Band::NotFired));
        assert!(matches!(dispatch("exit 3", 5), Band::NotFired));
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — a dispatch failure is joined to
    // neither other band, so a hung or broken oracle can never be read as a verdict.
    #[test]
    fn an_oracle_that_outruns_its_bound_is_a_dispatch_failure_and_not_a_band() {
        assert!(matches!(
            dispatch("sleep 5", 1),
            Band::DispatchFailure(_)
        ));
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — an undeclared condition is reported
    // rather than inherited, and the detection is deliberately weak: a paragraph carrying a
    // READABLE `discharge:` line is declared and drops out, whatever its prose says.
    #[test]
    fn a_conditioned_paragraph_reports_undeclared_until_it_carries_a_declaration() {
        let text = "A ruling. Discharge event: that unit lands.\n\n\
                    Another ruling, unconditioned.\n\n\
                    A third. Discharge event: the gate is green.\ndischarge: third  true\n";
        let holes = undeclared(text);
        assert_eq!(holes.len(), 1);
        assert_eq!(holes[0].line, 1);
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — a malformed declaration reports as
    // malformed and never as absent, and the undeclared pass reads well-formed declarations only,
    // so a typo cannot suppress the report that names the ruling.
    #[test]
    fn a_malformed_declaration_is_reported_and_never_excuses_its_paragraph() {
        let text = "A ruling. Discharge event: the gate is green.\ndischarge: slug-only\n\n\
                    Another. Discharge event: it lands.\ndischarge: good  true\n\n\
                    ruling:   \n";
        let bad = malformed(text);
        assert_eq!(bad.len(), 2, "the oracle-less discharge and the nameless ruling");
        assert_eq!(bad[0].line, 2);
        assert_eq!(bad[0].raw, "slug-only");
        assert_eq!(bad[1].line, 7);

        let holes = undeclared(text);
        assert_eq!(
            holes.len(),
            1,
            "the typo'd paragraph is still a hole; the readable one is excused"
        );
        assert_eq!(holes[0].line, 1);

        assert!(
            malformed("discharge: good  true\nruling: a name\n").is_empty(),
            "a readable declaration of either kind is not malformed"
        );
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — the valve excuses its paragraph
    // from the undeclared pass and from nothing else.
    #[test]
    fn a_valved_conditioned_paragraph_is_excused_from_the_undeclared_pass() {
        let text = "The record's contract, in force until that instruction is updated.\n\
                    <!-- undeclared-condition-exempt: the record's contract, no ruling -->\n\n\
                    A ruling. Discharge event: that unit lands.\n";
        let holes = undeclared(text);
        assert_eq!(holes.len(), 1);
        assert_eq!(holes[0].line, 4);
        assert!(malformed(text).is_empty());
        assert!(discharges(text).is_empty());
        assert!(ruling_names(text).is_empty());
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — a malformed valve must not buy the
    // skip it failed to justify.
    #[test]
    fn a_reasonless_valve_reports_malformed_and_leaves_its_paragraph_a_hole() {
        let text = "The contract, in force until that instruction is updated.\n\
                    <!-- undeclared-condition-exempt:   -->\n\n\
                    Another, until the gate is green.\n\
                    <!-- undeclared-condition-exempt: unclosed\n";
        let bad = malformed(text);
        assert_eq!(bad.len(), 2, "the empty reason and the unclosed valve");
        assert_eq!(bad[0].line, 2);
        assert_eq!(bad[1].line, 5);
        assert!(bad[0].want.contains("a non-empty reason"));
        let holes = undeclared(text);
        assert_eq!(holes.len(), 2);
        assert_eq!(holes[0].line, 1);
        assert_eq!(holes[1].line, 4);
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — a fenced valve is quotation.
    #[test]
    fn a_valve_inside_a_fence_excuses_nothing() {
        let text = "The contract, in force until that instruction is updated.\n\
                    ```\n\
                    <!-- undeclared-condition-exempt: quoted, not applied -->\n\
                    ```\n";
        let holes = undeclared(text);
        assert_eq!(holes.len(), 1);
        assert_eq!(holes[0].line, 1);
        assert!(malformed(text).is_empty());
    }

    // spec: gate-sdk/SPEC.md §The port-candidate criteria — the citer glob's `**` never descends
    // into a pruned directory, and a literal component still reaches one named outright
    #[test]
    fn the_citer_walk_prunes_its_descent_and_keeps_a_named_pruned_directory() {
        let knobs = crate::knobenv::lock();
        let dir = std::env::temp_dir().join(format!("cw-ruling-prune.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in ["cfg", "notes", "worktrees", "target/deep"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        for f in ["notes/a.md", "worktrees/b.md", "target/deep/c.md"] {
            std::fs::write(dir.join(f), "cites\n").unwrap();
        }
        std::fs::write(
            dir.join("cfg/lifecycle-config.knobs"),
            "LIFECYCLE_KIT_RULING_CITERS[] = **/*.md\nLIFECYCLE_KIT_RULING_CITERS[] = worktrees/*.md\n",
        )
        .unwrap();
        knobs.set("GATE_SDK_GATES_DIR", &walk::child(&dir, "cfg").display().to_string());
        knobs.remove("LIFECYCLE_KIT_KNOB_FILE");
        knobs.remove("LIFECYCLE_KIT_LOCAL_KNOB_FILE");
        crate::knobs::reset(&knobs);
        let got = cite_corpus(&dir.display().to_string(), "record.md");
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            got.expect("the citer walk failed"),
            vec!["notes/a.md".to_string(), "worktrees/b.md".to_string()]
        );
    }

    // spec: lifecycle-kit/SPEC.md §The ruling-staleness probe — escalation-only, proved rather than
    // asserted: a site citing a ruling as past evidence and a site restating it as a live rule
    // produce the SAME row, because the arm does not distinguish them and must not claim to.
    #[test]
    fn past_evidence_and_a_live_restatement_produce_the_same_row() {
        let dir = std::env::temp_dir().join(format!("cw-ruling-cite.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("past.md"),
            "the port-only run was the rule until it was retired\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("live.md"),
            "the port-only run is the rule and binds this cut\n",
        )
        .unwrap();
        let base = dir.display().to_string();
        let corpus = vec!["past.md".to_string(), "live.md".to_string()];
        let rows = citing_rows(&base, &corpus, "port-only run").unwrap();
        assert_eq!(rows.len(), 2);
        let gone = vec!["past.md".to_string(), "absent.md".to_string()];
        assert_eq!(citing_rows(&base, &gone, "port-only run").unwrap_err().status(), 3);
        assert!(rows.iter().all(|r| r.starts_with("port-only run\t")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
