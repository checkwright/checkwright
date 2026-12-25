// spec: lifecycle-kit/SPEC.md §check-stage-entry — prior-stage invocation-stamp ordering +
// drain-entry queue-empty + audit-trigger signal + inferred-claim residue + marker grammar
use crate::exit;
use crate::ere::Ere;
use crate::stages;
use crate::walk;
use std::path::Path;

fn knob_or(args: &[String], at: usize, knob: &str) -> Result<String, String> {
    match args.get(at).filter(|a| !a.is_empty()) {
        Some(v) => Ok(v.clone()),
        None => walk::knob_scalar(knob),
    }
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — the awk section machine: an active-section
// heading opens the window, any other `## ` heading closes it, and only a `- ` bullet inside it
// is a queue entry. Returns each such bullet with its 1-based line number.
fn active_bullets(text: &str, sections: &[String]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut inq = false;
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if let Some(rest) = line.strip_prefix("## ") {
            if sections
                .iter()
                .any(|s| rest.trim_end_matches([' ', '\t']) == s)
            {
                inq = true;
                continue;
            }
            inq = false;
        }
        if !inq || !line.starts_with("### ") {
            continue;
        }
        // spec: queue-kit/SPEC.md §The queue format — an entry is its heading, and its tags ride
        // the first non-blank line under it when that line opens with a bracket
        let tags = lines[i + 1..]
            .iter()
            .find(|l| !l.trim().is_empty())
            .filter(|l| l.starts_with('['))
            .map(|l| format!(" {}", l))
            .unwrap_or_default();
        out.push((i + 1, format!("{}{}", line, tags)));
    }
    out
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — the `[drain-exempt: <reason>]` tag: `Some`
// carries the trimmed reason, which is empty exactly when the tag records none. An unterminated
// tag matches nothing and the line reads as untagged residue, the awk regex's own behavior.
fn drain_exempt_reason(line: &str) -> Option<&str> {
    let at = line.find("[drain-exempt:")?;
    let rest = &line[at + "[drain-exempt:".len()..];
    let end = rest.find(']')?;
    Some(rest[..end].trim_matches([' ', '\t']))
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — `grep -oE`: every non-overlapping
// leftmost-longest match on one line, the form the contract-token scan reads amendment bodies with
fn all_matches<'a>(re: &Ere, line: &'a str) -> Vec<&'a str> {
    re.find_all(line).into_iter().filter(|(s, e)| e > s).filter_map(|(s, e)| line.get(s..e)).collect()
}

fn stamp_present(text: &str, iter: &str, stage: &str) -> bool {
    stages::data_lines(text).iter().any(|l| stages::stamp_iteration(l) == iter && stages::stamp_stage(l) == stage)
}

struct Knobs {
    queue: String,
    state: String,
    // spec: lifecycle-kit/SPEC.md §check-stage-entry — the file a finding or help line names: the
    // configured state file, never the positional, which under --enter-stage is a scratch
    // candidate the run deletes
    state_name: String,
    stage_set: Vec<String>,
    predecessor: Vec<(String, String)>,
    drain: String,
    active_sections: Vec<String>,
    audit_stage: String,
    audit_entry_stage: String,
    waiver: String,
    roster_basename: String,
    amendment_glob: String,
    contract_tokens: Vec<String>,
    mirror_root: String,
}

fn knobs(args: &[String]) -> Result<Knobs, String> {
    Ok(Knobs {
        queue: knob_or(args, 0, "LIFECYCLE_KIT_QUEUE_FILE")?,
        state: knob_or(args, 1, "LIFECYCLE_KIT_STATE_FILE")?,
        state_name: walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE")?,
        stage_set: stages::stages()?,
        predecessor: walk::knob_map("LIFECYCLE_KIT_PREDECESSOR")?,
        drain: walk::knob_scalar("LIFECYCLE_KIT_DRAIN_STAGE")?,
        active_sections: walk::knob_array("LIFECYCLE_KIT_ACTIVE_SECTIONS")?,
        audit_stage: walk::knob_scalar("LIFECYCLE_KIT_AUDIT_STAGE")?,
        audit_entry_stage: walk::knob_scalar("LIFECYCLE_KIT_AUDIT_ENTRY_STAGE")?,
        waiver: walk::knob_scalar("LIFECYCLE_KIT_WAIVER_TOKEN")?,
        roster_basename: walk::knob_scalar("LIFECYCLE_KIT_ROSTER_BASENAME")?,
        amendment_glob: walk::knob_scalar("LIFECYCLE_KIT_AMENDMENT_GLOB")?,
        contract_tokens: walk::knob_array("LIFECYCLE_KIT_CONTRACT_TOKENS")?,
        mirror_root: walk::knob_scalar("LIFECYCLE_KIT_MIRROR_ROOT")?,
    })
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — the tree C, D and E scan: prune set applied,
// templates/ paths excluded (a shipped stub is not a live amendment). With a holder its tree is
// scanned too, each walk leaving the other's tree to it.
fn live_tree(holder: Option<&str>) -> Result<Vec<Live>, String> {
    let mut prune = walk::prune_dirs()?;
    if let Some(top) = holder {
        prune = prune.with_dir(top);
    }
    let mut out: Vec<Live> = Vec::new();
    let mut take = |files: Vec<std::path::PathBuf>, rel: &dyn Fn(&str) -> String| {
        for f in &files {
            let at = f.display().to_string();
            let at = at.strip_prefix("./").unwrap_or(&at).to_string();
            let rel = rel(&at);
            if !rel.contains("/templates/") && !rel.starts_with("templates/") {
                out.push(Live { at, rel });
            }
        }
    };
    take(walk::find_pruned(Path::new("."), &prune)?, &|p| p.to_string());
    if let Some(top) = holder {
        let files = walk::find_pruned(Path::new(top), &crate::spec::holder_prune(top)?)?;
        take(files, &|p| walk::rel_under(top, p).unwrap_or(p).to_string());
    }
    Ok(out)
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — one scanned file: `at` opens and names it, `rel`
// is its path under its own root, which the component and glob reads take
struct Live {
    at: String,
    rel: String,
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

// spec: lifecycle-kit/SPEC.md §Layout and configuration — a glob with no `/` matches the
// basename; one carrying `/` matches the repo-relative path component by component
fn is_amendment(glob: &str, p: &str) -> bool {
    if glob.contains('/') {
        walk::dir_glob_match(glob, p)
    } else {
        walk::pattern_match(glob, basename(p))
    }
}

#[derive(Debug, PartialEq)]
enum Marker {
    NotRun { command_empty: bool },
    CannotRun { reason_empty: bool },
}

const NOT_RUN: &str = "**Inferred, not run:**";
const CANNOT_RUN: &str = "**Inferred, cannot run before build:**";

fn tail_empty(rest: &str) -> bool {
    rest.rsplit_once(" — ").map(|(_, t)| t.trim()).unwrap_or("").is_empty()
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — the marker grammar: line start after optional
// indentation and one optional `- ` or `> ` lead; either form's tail is the text after the last ` — `.
fn inferred_marker(line: &str) -> Option<Marker> {
    let s = line.trim_start_matches([' ', '\t']);
    let s = s
        .strip_prefix("- ")
        .or_else(|| s.strip_prefix("> "))
        .unwrap_or(s);
    if let Some(rest) = s.strip_prefix(NOT_RUN) {
        return Some(Marker::NotRun {
            command_empty: tail_empty(rest),
        });
    }
    let rest = s.strip_prefix(CANNOT_RUN)?;
    Some(Marker::CannotRun {
        reason_empty: tail_empty(rest),
    })
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — D and E's queue read: a line is in scope only inside an
// entry of an active section, from its entry heading to the line before the next heading of the
// same or a shallower level, or a `---` rule. Indexed by 0-based line number.
fn active_entry_lines(text: &str, sections: &[String]) -> Vec<bool> {
    let (mut out, mut in_section, mut in_entry) = (Vec::new(), false, false);
    for line in text.lines() {
        let hashes = line.bytes().take_while(|b| *b == b'#').count();
        let heading = hashes > 0 && line[hashes..].starts_with(' ');
        if line.trim_end_matches([' ', '\t']) == "---" || (heading && hashes <= 2) {
            in_entry = false;
            if let Some(rest) = line.strip_prefix("## ") {
                in_section = sections
                    .iter()
                    .any(|s| rest.trim_end_matches([' ', '\t']) == s);
            }
        } else if heading && hashes == 3 {
            in_entry = in_section;
        }
        out.push(in_entry);
    }
    out
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — the start of each bold spelling outside a code span
fn bare_spellings(s: &str) -> Vec<usize> {
    let spans = crate::spec::code_spans(s.as_bytes());
    let mut out = Vec::new();
    for sp in [NOT_RUN, CANNOT_RUN] {
        out.extend(
            s.match_indices(sp)
                .map(|(at, _)| at)
                .filter(|at| !spans.iter().any(|(a, z)| a <= at && at < z)),
        );
    }
    out
}

#[derive(Debug, Default, PartialEq)]
struct MarkerScan {
    malformed: Vec<String>,
    misplaced: Vec<String>,
    residue: Vec<String>,
    carried: usize,
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — a fence line toggles the window no marker is
// read inside, and `in_scope` narrows which lines are read. Findings are `<line>: <text>`; a
// marker lands in exactly one set.
fn scan_markers(text: &str, in_scope: &dyn Fn(usize) -> bool) -> MarkerScan {
    let lines: Vec<&str> = text.lines().collect();
    let (mut scan, mut fenced) = (MarkerScan::default(), crate::spec::Fence::with_tilde());
    for (i, line) in lines.iter().enumerate() {
        if fenced.delimits(line) {
            continue;
        }
        if fenced.is_open() || !in_scope(i) {
            continue;
        }
        match inferred_marker(line) {
            Some(Marker::CannotRun {
                reason_empty: false,
            }) => scan.carried += 1,
            Some(Marker::NotRun {
                command_empty: false,
            }) => scan.residue.push(format!("{}: {}", i + 1, line)),
            Some(_) => scan.malformed.push(format!("{}: {}", i + 1, line)),
            None => {
                let mut bad = !bare_spellings(line).is_empty();
                // spec: lifecycle-kit/SPEC.md §check-stage-entry — a split spelling starts on this
                // line and ends on the next, read joined by one space
                if let Some(next) = lines.get(i + 1).filter(|n| !crate::spec::Fence::with_tilde().delimits(n) && in_scope(i + 1)) {
                    let joined = format!("{} {}", line, next);
                    bad |= bare_spellings(&joined).iter().any(|at| {
                        let len = if joined[*at..].starts_with(NOT_RUN) { NOT_RUN.len() } else { CANNOT_RUN.len() };
                        *at < line.len() && at + len > line.len()
                    });
                }
                if bad {
                    scan.misplaced.push(format!("{}: {}", i + 1, line));
                }
            }
        }
    }
    scan
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — the mirror fold: `<root>/<dir>` counts as `<dir>`
// where `<dir>` is a roster dir, and every other candidate is unchanged.
fn fold_mirror(root: &str, roster: &[String], d: String) -> String {
    let root = root.trim_end_matches('/');
    if root.is_empty() {
        return d;
    }
    match d.strip_prefix(root).and_then(|r| r.strip_prefix('/')) {
        Some(src) if roster.iter().any(|r| r == src) => src.to_string(),
        _ => d,
    }
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — a task-list item citing a section names the
// procedure the item runs, never a surface the amendment changes, so the token is no reach
fn procedure_citation(line: &str, tok: &str) -> bool {
    let item = line.trim_start();
    let Some(item) = ["- ", "* ", "+ "].iter().find_map(|b| item.strip_prefix(b)) else { return false };
    if !["[ ] ", "[x] ", "[X] "].iter().any(|c| item.starts_with(c)) {
        return false;
    }
    let end = tok.as_ptr() as usize - line.as_ptr() as usize + tok.len();
    line[end..].trim_start_matches(['`', ' ']).starts_with('§')
}

// spec: lifecycle-kit/SPEC.md §check-stage-entry — assertion C's signal, or None.
fn audit_signal(k: &Knobs, tree: &[Live]) -> Result<Option<String>, String> {
    let base = |p: &str| basename(p).to_string();
    let dir = |p: &str| match p.rfind('/') {
        Some(i) => p[..i].to_string(),
        None => ".".to_string(),
    };

    let mut roster: Vec<String> = Vec::new();
    let mut amend_dirs: Vec<String> = Vec::new();
    let mut amend_files: Vec<&Live> = Vec::new();
    for f in tree {
        let p = f.rel.as_str();
        if base(p) == k.roster_basename {
            let d = dir(p);
            if !roster.contains(&d) {
                roster.push(d);
            }
        }
        if is_amendment(&k.amendment_glob, p) {
            let d = dir(p);
            if !amend_dirs.contains(&d) {
                amend_dirs.push(d);
            }
            amend_files.push(f);
        }
    }
    amend_dirs.sort();

    if amend_dirs.len() >= 2 {
        return Ok(Some(format!(
            "amendments span {} component dirs: {}",
            amend_dirs.len(),
            amend_dirs.join(" ")
        )));
    }

    let mut alt = String::new();
    for t in &k.contract_tokens {
        if !alt.is_empty() {
            alt.push('|');
        }
        alt.push_str(&t.replace('.', "\\."));
    }
    if alt.is_empty() {
        return Ok(None);
    }
    let re = Ere::compile(&format!("[a-z0-9][a-z0-9/_-]*/({})", alt))
        .map_err(|e| format!("cannot compile the contract-token pattern: {}", e))?;

    for af in &amend_files {
        let text = std::fs::read(&af.at)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let mut comps: Vec<String> = vec![dir(&af.rel)];
        for line in text.lines() {
            for tok in all_matches(&re, line).into_iter().filter(|t| !procedure_citation(line, t)) {
                let mut d = tok.to_string();
                for ct in &k.contract_tokens {
                    if let Some(s) = d.strip_suffix(&format!("/{}", ct)) {
                        d = s.to_string();
                    }
                    let bare = ct.trim_end_matches('/');
                    if let Some(s) = d.strip_suffix(&format!("/{}", bare)) {
                        d = s.to_string();
                    }
                }
                let d = fold_mirror(&k.mirror_root, &roster, d);
                if roster.contains(&d) && !comps.contains(&d) {
                    comps.push(d);
                }
            }
        }
        if comps.len() >= 2 {
            comps.sort();
            return Ok(Some(format!(
                "amendment {} references {} components: {}",
                af.at,
                comps.len(),
                comps.join(" ")
            )));
        }
    }
    Ok(None)
}

pub fn run(args: &[String]) -> i32 {
    let k = match knobs(args) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("check-stage-entry: {}", e);
            return exit::REFUSED;
        }
    };

    for path in [&k.queue, &k.state] {
        if !Path::new(path).is_file() {
            eprintln!("check-stage-entry: file not found: {}", path);
            return exit::REFUSED;
        }
    }

    let qtext = match std::fs::read(&k.queue) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => {
            eprintln!("check-stage-entry: cannot read {}: {}", k.queue, e);
            return exit::INPUT;
        }
    };
    let Some(hdr) = stages::header(&qtext) else {
        println!("STAGE-ENTRY: no '## Iteration:' header in {}", k.queue);
        println!("  help: add '## Iteration: <name>' to {}", k.queue);
        return 1;
    };

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — the two axes, two surfaces: the header
    // names the iteration, the state file's last stamp is the entered stage; with no stamp, no
    // stage was entered, so A to D are not applicable and E alone runs
    let iter = stages::header_iter(hdr);
    let stext = match std::fs::read(&k.state) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => {
            eprintln!("check-stage-entry: cannot read {}: {}", k.state, e);
            return exit::INPUT;
        }
    };
    let stage = stages::current_stage(&stext);
    if iter.is_empty() {
        println!("STAGE-ENTRY: could not parse the iteration from: {}", hdr);
        println!("  help: header must read '## Iteration: <name>'");
        return 1;
    }
    let unstamped = stage.is_empty();
    if unstamped {
        if let Some(fault) = stages::no_cursor(&stext).fault() {
            println!("STAGE-ENTRY: could not parse the entered stage — {} in {}", fault, k.state_name);
            println!("  help: the entered stage is the last '<iter> <stage> <session-id> <YYYY-MM-DD> <head>' stamp below the '---' separator; run the stage skill (it stamps as its first step)");
            return 1;
        }
    }
    if !unstamped && !stages::stage_known(&k.stage_set, &stage) {
        println!(
            "STAGE-ENTRY: cursor stage '{}' is not a lifecycle stage ({})",
            stage,
            k.stage_set.join(" ")
        );
        println!(
            "  help: the last stamp in {} must name one of the configured lifecycle stages",
            k.state_name
        );
        return 1;
    }
    let pred = if unstamped {
        String::new()
    } else {
        walk::knob_in_family(&k.predecessor, &stage).unwrap_or_default()
    };

    let mut errors: Vec<String> = Vec::new();
    let mut c_fired = false;

    // assertion A: the entered stage's mandatory-predecessor stamp exists for this iteration
    if !pred.is_empty() && !stamp_present(&stext, &iter, &pred) {
        errors.push(format!(
            "entering '{}' but no '{} {}' stamp in {} — the mandatory predecessor stage was never invoked (run /{}, or correct the entry stamp)",
            stage, iter, pred, k.state_name, pred
        ));
    }

    // assertion B: drain-entry queue-empty — [drain-exempt:] exempts at drain entry only; the
    // drain successor's entry backstops with no exemption
    let b_drain = !unstamped && !k.drain.is_empty() && stage == k.drain;
    let b_successor = !unstamped
        && !k.drain.is_empty()
        && !b_drain
        && k.predecessor
            .iter()
            .any(|(s, p)| *s == stage && *p == k.drain);
    let mut exempt_detail = String::new();
    if b_drain || b_successor {
        let (mut leftover, mut malformed) = (String::new(), String::new());
        let mut observed = String::new();
        for (ln, text) in active_bullets(&qtext, &k.active_sections) {
            match drain_exempt_reason(&text) {
                Some("") => malformed.push_str(&format!("\n    {}: {}", ln, text)),
                Some(reason) if b_drain => {
                    if !exempt_detail.is_empty() {
                        exempt_detail.push_str("; ");
                    }
                    exempt_detail.push_str(&format!("{}: {}", ln, reason));
                }
                _ if text.contains("[observed-by:") => {
                    observed.push_str(&format!("\n    {}: {}", ln, text))
                }
                _ => leftover.push_str(&format!("\n    {}: {}", ln, text)),
            }
        }
        // spec: lifecycle-kit/SPEC.md §check-stage-entry — an [observed-by:] blocker is named
        // separately because its remedy is not "finish the work": the work can be done and the
        // entry still undrainable, so the refusal cites the placement rule and the split branch
        if !observed.is_empty() {
            errors.push(format!(
                "entering '{}' but the active queue holds [observed-by:] entr(ies) whose completion predicate is an observation of a remote run rather than a tree state — landing the work does not drain them. Place this iteration's FIRST push at or before the stage that lands such an entry's work rather than at the closing stage (lifecycle-kit/SPEC.md §The state machine); where only a release run produces the observation, that entry splits at scope into a produce half and an observe half:{}",
                stage, observed
            ));
        }
        if !leftover.is_empty() {
            if b_drain {
                errors.push(format!(
                    "entering '{}' but the active queue is non-empty (the prior stage is not drained):{}",
                    stage, leftover
                ));
            } else {
                errors.push(format!(
                    "entering '{}' (the drain successor) but the active queue is non-empty — nothing may remain active past '{}', [drain-exempt:] included:{}",
                    stage, k.drain, leftover
                ));
            }
        }
        if !malformed.is_empty() {
            errors.push(format!(
                "[drain-exempt:] with an empty reason is malformed (the reason is the audit trail):{}",
                malformed
            ));
        }
    }

    let ab_fired = !errors.is_empty();
    let at_audit_entry = !unstamped && !k.audit_entry_stage.is_empty() && stage == k.audit_entry_stage;
    // spec: lifecycle-kit/SPEC.md §check-stage-entry — the holder is the configured queue's, a queue
    // operand included: --enter-stage passes one, and its verdict is the commit's
    let holder = match walk::knob_refused("LIFECYCLE_KIT_QUEUE_FILE").and_then(|q| crate::queue::second_holder(&q)) {
        Ok(held) => held.map(|(top, _)| top),
        Err(e) => {
            eprintln!("check-stage-entry: {}", e);
            return e.status();
        }
    };
    let tree = match live_tree(holder.as_deref()) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "check-stage-entry: {} — the check could not run; treating as failure (not clean)",
                e
            );
            return exit::INPUT;
        }
    };

    // assertion C: audit-entry with a cross-component amendment signal and no audit stamp demands
    // that stamp or a recorded waiver (lifecycle-kit/SPEC.md §check-stage-entry)
    if !k.audit_stage.is_empty()
        && at_audit_entry
        && !stamp_present(&stext, &iter, &k.audit_stage)
    {
        match audit_signal(&k, &tree) {
            Err(e) => {
                eprintln!(
                    "check-stage-entry: {} — the check could not run; treating as failure (not clean)",
                    e
                );
                return exit::INPUT;
            }
            Ok(Some(detail)) => {
                if !stamp_present(&stext, &iter, &k.waiver) {
                    c_fired = true;
                    errors.push(format!(
                        "entering '{}' with a cross-component amendment signal and no '{} {}' stamp ({}) — the audit trigger (≥2 components' contracts) was not verified for this iteration",
                        stage, iter, k.audit_stage, detail
                    ));
                }
            }
            Ok(None) => {}
        }
    }

    let (mut malformed, mut misplaced, mut residue) = (String::new(), String::new(), String::new());
    let mut carried = 0usize;
    let mut record = |file: &str, scan: MarkerScan| {
        carried += scan.carried;
        for h in scan.malformed {
            malformed.push_str(&format!("\n    {}:{}", file, h.replacen(": ", ": malformed marker: ", 1)));
        }
        for h in scan.misplaced {
            misplaced.push_str(&format!("\n    {}:{}", file, h.replacen(": ", ": misplaced marker: ", 1)));
        }
        for h in scan.residue {
            residue.push_str(&format!("\n    {}:{}", file, h));
        }
    };
    for af in tree
        .iter()
        .filter(|f| is_amendment(&k.amendment_glob, &f.rel))
        .map(|f| &f.at)
    {
        let text = match std::fs::read(af) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => {
                eprintln!(
                    "check-stage-entry: cannot read {}: {} — the check could not run; treating as failure (not clean)",
                    af, e
                );
                return exit::INPUT;
            }
        };
        record(af, scan_markers(&text, &|_| true));
    }
    let scope = active_entry_lines(&qtext, &k.active_sections);
    record(&k.queue, scan_markers(&qtext, &|i| scope.get(i).copied().unwrap_or(false)));

    // assertion E: the marker grammar, whatever the cursor — a marker whose command or reason is
    // empty, or a misplaced spelling (lifecycle-kit/SPEC.md §check-stage-entry)
    let e_fired = !malformed.is_empty() || !misplaced.is_empty();
    if !malformed.is_empty() {
        errors.push(format!(
            "on-disk amendments or active queue entries carry a malformed inferred-claim marker — a not-run marker with no ' — <command>' or a cannot-run marker with no ' — <reason>':{}",
            malformed
        ));
    }
    if !misplaced.is_empty() {
        errors.push(format!(
            "on-disk amendments or active queue entries carry a bold marker spelling that does not open its line or is split across a line break:{}",
            misplaced
        ));
    }

    // assertion D: audit-entry refuses an on-disk amendment or active queue entry still carrying a
    // well-formed not-run marker, audit stamp or not (lifecycle-kit/SPEC.md §check-stage-entry)
    let d_fired = at_audit_entry && !residue.is_empty();
    if d_fired {
        errors.push(format!(
            "entering '{}' but on-disk amendments or active queue entries carry not-run inferred-claim marker(s) nobody ran:{}",
            stage, residue
        ));
    }

    if !errors.is_empty() {
        if unstamped {
            println!("STAGE-ENTRY: {} marker-grammar issue(s) in '{}', no stage entered:", errors.len(), iter);
        } else {
            println!(
                "STAGE-ENTRY: {} prior-stage readiness issue(s) entering '{}' of '{}':",
                errors.len(),
                stage,
                iter
            );
        }
        for e in &errors {
            println!("  {}", e);
        }
        if c_fired {
            println!("  help: a cross-component {} entry must run /{} (stamps '{} {} <session> <date> <head>'), or — on an explicit user ruling, never self-issued by the entering session — the dispatcher declares the waiver with '--enter-stage --dispatch {} --waive <the ruling>' and this entry then records its '{} {} <session> <date> <head>' line in {}. Respelling a body token so it stops resolving is not a remedy: the token is the amendment's reach. A generated mirror of a roster file is declared with LIFECYCLE_KIT_MIRROR_ROOT, which counts it as the component it mirrors", k.audit_entry_stage, k.audit_stage, iter, k.audit_stage, k.audit_entry_stage, iter, k.waiver, k.state_name);
        } else if ab_fired {
            println!("  help: a stage entry re-verifies the prior stage's static exit — invoke the predecessor skill (it stamps {}) and drain the active queue before entering {}", k.state_name, k.drain);
        }
        if d_fired {
            println!("  help: at the stage the refused entry leaves the cursor at, run each marker's command, correct the passage or entry to what it returned and delete the marker — or rewrite it to '{} <claim> — <reason>' where the claim's subject does not exist until {}. A claim no delta rests on keeps its honest limit, stated in prose, when the marker goes: never delete the limit with the marker", CANNOT_RUN, k.audit_entry_stage);
        }
        if e_fired {
            println!("  help: a marker-grammar finding is fixed at its site, in the commit it refuses — write the missing ' — <command>' or ' — <reason>', move a misplaced marker to open its own line, or write a mention of the spelling in a code span (`{}`)", NOT_RUN);
        }
        return 1;
    }

    if unstamped {
        println!(
            "STAGE-ENTRY: clean (not applicable: {} carries no stamp, so no stage was entered — LIFECYCLE_KIT_STATE_FILE names the file; the marker grammar still held)",
            k.state_name
        );
        return 0;
    }
    let mut detail = if pred.is_empty() {
        format!("'{}' has no mandatory predecessor", stage)
    } else if b_drain {
        let mut d = format!("predecessor '{}' stamped; active queue drained", pred);
        if !exempt_detail.is_empty() {
            d.push_str(&format!(" (drain-exempt residue — {})", exempt_detail));
        }
        d
    } else if b_successor {
        format!("predecessor '{}' stamped; active queue empty (drain-successor backstop, no exemption)", pred)
    } else {
        format!("predecessor '{}' stamped", pred)
    };
    if at_audit_entry && carried > 0 {
        detail.push_str(&format!("; {} cannot-run claim(s) carried", carried));
    }
    println!("STAGE-ENTRY: clean ('{}' / '{}' — {})", iter, stage, detail);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — the section window: an active heading opens
    // it, any other `## ` closes it, and only a `###` entry heading counts, read with its tag line
    #[test]
    fn the_active_window_opens_on_a_section_and_closes_on_any_other_heading() {
        let text = "## New Features\n### a\n\n[drain-exempt: why]\n## Done\n### b\n## Technical Debt  \n### c\n\nprose\n- not an entry\n";
        let secs = vec!["New Features".to_string(), "Technical Debt".to_string()];
        let got: Vec<String> = active_bullets(text, &secs).into_iter().map(|(_, l)| l).collect();
        assert_eq!(got, vec!["### a [drain-exempt: why]", "### c"]);
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — an empty reason is malformed rather than
    // absent, and an unterminated tag is untagged residue rather than an exemption
    #[test]
    fn a_drain_exempt_tag_reports_its_reason_and_distinguishes_empty_from_absent() {
        assert_eq!(drain_exempt_reason("- x [drain-exempt: why]"), Some("why"));
        assert_eq!(drain_exempt_reason("- x [drain-exempt: ]"), Some(""));
        assert_eq!(drain_exempt_reason("- x [drain-exempt:]"), Some(""));
        assert_eq!(drain_exempt_reason("- x"), None);
        assert_eq!(drain_exempt_reason("- x [drain-exempt: unterminated"), None);
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — a marker opens its line; a mid-line or
    // backticked mention, and any line inside a fence, is prose
    #[test]
    fn a_marker_is_read_only_at_line_start_and_outside_a_fence() {
        let run = Some(Marker::NotRun { command_empty: false });
        assert_eq!(inferred_marker("**Inferred, not run:** x — `cmd`"), run);
        assert_eq!(inferred_marker("  - **Inferred, not run:** x — `cmd`"), run);
        assert_eq!(inferred_marker("> **Inferred, not run:** x — `cmd`"), run);
        assert_eq!(inferred_marker("prose **Inferred, not run:** x"), None);
        assert_eq!(inferred_marker("- `**Inferred, not run:**` x"), None);
        assert_eq!(
            inferred_marker("**Inferred, cannot run before build:** x — the gate is unwritten"),
            Some(Marker::CannotRun { reason_empty: false })
        );
        assert_eq!(
            inferred_marker("**Inferred, cannot run before build:** x — "),
            Some(Marker::CannotRun { reason_empty: true })
        );
        assert_eq!(
            inferred_marker("**Inferred, cannot run before build:** x"),
            Some(Marker::CannotRun { reason_empty: true })
        );
        let text = "```\n**Inferred, not run:** a — `c`\n```\n**Inferred, cannot run before build:** b — why\n**Inferred, not run:** d — `c`\n";
        assert_eq!(
            scan_markers(text, &|_| true),
            MarkerScan {
                residue: vec!["5: **Inferred, not run:** d — `c`".to_string()],
                carried: 1,
                ..Default::default()
            }
        );
        let item = "- ```\n  **Inferred, not run:** a — `c`\n  ```\n````\n```\n**Inferred, not run:** b — `c`\n````\n**Inferred, not run:** d — `c`\n";
        assert_eq!(
            scan_markers(item, &|_| true).residue,
            vec!["8: **Inferred, not run:** d — `c`".to_string()],
            "a list-item fence and a longer fence both hold their markers"
        );
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — either form's tail is the text after its last
    // spaced em dash, trimmed; an absent separator or nothing after it is an empty tail
    #[test]
    fn either_marker_tail_is_read_after_the_last_spaced_em_dash() {
        let not_run = |empty| Some(Marker::NotRun { command_empty: empty });
        assert_eq!(inferred_marker("**Inferred, not run:** x — a — `cmd`"), not_run(false));
        assert_eq!(inferred_marker("**Inferred, not run:** x"), not_run(true));
        assert_eq!(inferred_marker("**Inferred, not run:** x — "), not_run(true));
        assert_eq!(inferred_marker("**Inferred, not run:** x—`cmd`"), not_run(true));
        assert_eq!(inferred_marker("**Inferred, not run:** x. `cmd`"), not_run(true));
        assert_eq!(
            inferred_marker("**Inferred, cannot run before build:** x. the gate is unwritten"),
            Some(Marker::CannotRun { reason_empty: true })
        );
        let text = "**Inferred, not run:** a\n**Inferred, cannot run before build:** b\n**Inferred, not run:** c — `x`\n";
        let scan = scan_markers(text, &|_| true);
        assert_eq!(
            scan.malformed,
            vec![
                "1: **Inferred, not run:** a".to_string(),
                "2: **Inferred, cannot run before build:** b".to_string()
            ]
        );
        assert_eq!((scan.residue.len(), scan.carried), (1, 0), "a malformed marker is never also residue");
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — a bold spelling E does not read as a marker is
    // misplaced: mid-line outside a code span, or split across a line break; a line-start marker is
    // read as before and never also counted as misplaced
    #[test]
    fn a_bold_spelling_that_is_no_marker_is_misplaced() {
        let s = scan_markers("prose **Inferred, not run:** x\n", &|_| true);
        assert!(s.residue.is_empty() && s.malformed.is_empty());
        assert_eq!(s.misplaced, vec!["1: prose **Inferred, not run:** x".to_string()]);
        let bad = scan_markers("prose `**Inferred, not run:**` x\nand ``**Inferred, cannot run before build:**`` y\n", &|_| true).misplaced;
        assert!(bad.is_empty(), "{:?}", bad);
        let bad = scan_markers("a claim **Inferred,\nnot run:** x — `c`\n", &|_| true).misplaced;
        assert_eq!(bad, vec!["1: a claim **Inferred,".to_string()]);
        let bad = scan_markers("**Inferred, cannot\nrun before build:** x — why\n", &|_| true).misplaced;
        assert_eq!(bad, vec!["1: **Inferred, cannot".to_string()]);
        let s = scan_markers("**Inferred, not run:** x — `c`\nnext line\n", &|_| true);
        assert_eq!((s.residue.len(), s.misplaced.len()), (1, 0));
        let bad = scan_markers("a claim **Inferred,\n```\nnot run:** x\n```\n", &|_| true).misplaced;
        assert!(bad.is_empty(), "a split across a fence line is not joined: {:?}", bad);
        assert_eq!(crate::spec::code_spans(b"a `b` c ``d`e`` `unclosed"), vec![(2, 5), (8, 15)]);
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — D and E read a queue marker inside an active
    // entry only: a deferred entry's marker, a section preamble's and a fenced one are unread
    #[test]
    fn a_queue_marker_is_read_only_inside_an_active_entry_and_outside_a_fence() {
        let text = "## Technical Debt\n  **Inferred, not run:** preamble — `c`\n### a\n**Inferred, not run:** active — `c`\n#### a-sub\n**Inferred, not run:** sub — `c`\n```\n**Inferred, not run:** fenced — `c`\n```\n## Deferred\n### b\n**Inferred, not run:** deferred — `c`\n";
        let secs = vec!["New Features".to_string(), "Technical Debt".to_string()];
        let scope = active_entry_lines(text, &secs);
        let s = scan_markers(text, &|i| scope.get(i).copied().unwrap_or(false));
        assert_eq!(
            s.residue,
            vec![
                "4: **Inferred, not run:** active — `c`".to_string(),
                "6: **Inferred, not run:** sub — `c`".to_string()
            ]
        );
        assert_eq!(s.carried, 0);
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-entry — `grep -oE` takes every non-overlapping
    // match on the line, not the first: a body naming two components must yield both
    #[test]
    fn the_mirror_fold_resolves_only_a_roster_dir_under_the_declared_root() {
        let roster: Vec<String> = ["a", "b", "site/a", "site/extra"].iter().map(|s| s.to_string()).collect();
        let fold = |root: &str, d: &str| fold_mirror(root, &roster, d.to_string());
        assert_eq!(fold("", "site/a"), "site/a");
        assert_eq!(fold("site", "site/a"), "a");
        assert_eq!(fold("site/", "site/b"), "b");
        assert_eq!(fold("site", "site/extra"), "site/extra");
        assert_eq!(fold("site", "sitex/a"), "sitex/a");
        assert_eq!(fold("site", "a"), "a");
    }

    #[test]
    fn every_contract_token_on_a_line_is_taken_not_just_the_first() {
        let re = Ere::compile("[a-z0-9][a-z0-9/_-]*/(SPEC\\.md|proto/)").expect("compiles");
        assert_eq!(
            all_matches(&re, "folds panel-facade/SPEC.md into widget-service/SPEC.md"),
            vec!["panel-facade/SPEC.md", "widget-service/SPEC.md"]
        );
        assert!(all_matches(&re, "no token here").is_empty());
    }

    #[test]
    fn only_a_task_list_items_section_citation_is_a_procedure_citation() {
        let re = Ere::compile("[a-z0-9][a-z0-9/_-]*/(SPEC\\.md|proto/)").expect("compiles");
        fn citations<'a>(re: &Ere, line: &'a str) -> Vec<&'a str> {
            all_matches(re, line).into_iter().filter(|t| procedure_citation(line, t)).collect()
        }
        let cited = |line: &'static str| citations(&re, line);
        assert_eq!(cited("- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The check holds"), vec!["canon-kit/SPEC.md"]);
        assert_eq!(cited("  * [x] run `canon-kit/SPEC.md` §The check, then a/SPEC.md"), vec!["canon-kit/SPEC.md"]);
        assert!(cited("- [ ] canon-kit/SPEC.md updated").is_empty());
        assert!(cited("every point of canon-kit/SPEC.md §The check holds").is_empty());
        assert!(cited("- every point of canon-kit/SPEC.md §The check holds").is_empty());
    }
}
