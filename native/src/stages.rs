// spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the sole holder of the stage machine's
// shared surface: the derived stage roster, the two boundary sets, the registration block
use crate::{proc, programs};
use crate::walk;

pub fn stages() -> Result<Vec<String>, String> {
    walk::knob_array("LIFECYCLE_KIT_STAGES")
}

pub fn stage_known(stages: &[String], s: &str) -> bool {
    stages.iter().any(|x| x == s)
}

// spec: lifecycle-kit/SPEC.md §Multi-operator semantics — the iteration-scoped supersede set,
// derived here so check-merge-attrs and check-scratch-citation read one set rather than two
// rosters that could drift; each member as its row gives it, for `held` to find its repository
fn supersede_rows() -> Result<Vec<String>, String> {
    let mut out = vec![
        walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE")?,
        walk::knob_scalar("LIFECYCLE_KIT_LESSON_EVIDENCE_FILE")?,
        walk::knob_scalar("LIFECYCLE_KIT_SURVEY_RECORD_FILE")?,
    ];
    out.extend(walk::knob_array("LIFECYCLE_KIT_BOUNDARY_TRUNCATE")?);
    Ok(out)
}

// spec: lifecycle-kit/SPEC.md §Multi-operator semantics — the union-merge set, the two inboxes,
// distinct from the keep-ours supersede set above, each as its row gives it
fn union_rows() -> Result<Vec<String>, String> {
    Ok(vec![
        walk::knob_scalar("LIFECYCLE_KIT_GAP_INBOX_FILE")?,
        walk::knob_scalar("LIFECYCLE_KIT_CONSULT_INBOX_FILE")?,
    ])
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the supersede set for a reader matching it
// against the subject tree's staged paths, so it is folded
pub fn supersede_set() -> Result<Vec<String>, String> {
    Ok(supersede_rows()?.iter().map(|m| walk::folded(m)).collect())
}

pub fn supersede_held() -> Result<Vec<(Option<String>, String)>, String> {
    held(&supersede_rows()?)
}

pub fn union_held() -> Result<Vec<(Option<String>, String)>, String> {
    held(&union_rows()?)
}

// spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the resident registration block
// rendered from the live config, each path as spelled; the roster is the stage set as skill
// invocations, never hand-listed
pub fn registration_block() -> Result<String, String> {
    let queue = walk::knob_spelled("LIFECYCLE_KIT_QUEUE_FILE")?;
    let survey = walk::knob_spelled("LIFECYCLE_KIT_SURVEY_RECORD_FILE")?;
    let roster: Vec<String> = stages()?.iter().map(|s| format!("`/{}`", s)).collect();
    Ok(render_registration(&queue, &roster.join(" "), &survey))
}

fn render_registration(queue: &str, roster: &str, survey: &str) -> String {
    format!(
        "The repo runs lifecycle-kit's iteration state machine on `{}` — one \
         stage session per stage, each invoking its skill: \
         {}. \
         The state machine, its stamp protocol, and the per-stage contracts: \
         [lifecycle-kit/SPEC.md](lifecycle-kit/SPEC.md).\n\
         \n\
         - **Gap capture (any mid-iteration session):** a gap, task or defect goes to the gate \
         binary's `--emit file-gap \"<gap>\"`, never a queue edit \
         (lifecycle-kit/SPEC.md §The committed gap inbox).\n\
         - **Recurrence stamping (any session that judges one):** stamp a finding that recurred \
         with `--queue recur <slug>`, in the commit you are already making. A session that may not \
         write the queue files the judgment and its grounds as a gap bullet instead \
         (lifecycle-kit/SPEC.md §The committed gap inbox).\n\
         - **Survey capture (any stage session):** read the survey record, `{}`, and run its \
         witness before buying a survey. Land one a later stage will want before acting on it, \
         with `--emit file-survey \"<question>\" \"<corpus>\" \"<oracle>\" \"<inferred>\" \"<finding>\"` \
         (lifecycle-kit/SPEC.md §The survey record).",
        queue, roster, survey
    )
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a member another repository holds is read
// through it: `None` keys the subject, `Some` the holder's toplevel, each member relative to its
// holder; a member no work tree holds is dropped
fn held(rows: &[String]) -> Result<Vec<(Option<String>, String)>, String> {
    let mut out = Vec::new();
    for p in rows {
        out.extend(crate::queue::holding(p).map_err(|f| f.message)?);
    }
    Ok(out)
}

// spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the merge-driver lines, one block per
// holding repository with the subject's first, off the two set derivations above so writer and
// asserter cannot drift
pub fn merge_attrs_blocks() -> Result<Vec<(Option<String>, String)>, String> {
    let mut blocks: Vec<(Option<String>, String)> = vec![(None, String::new())];
    for (set, attr) in [(supersede_held()?, "merge=iteration-scoped"), (union_held()?, "merge=union")] {
        for (holder, p) in set {
            let at = match blocks.iter().position(|(h, _)| *h == holder) {
                Some(i) => i,
                None => {
                    blocks.push((holder, String::new()));
                    blocks.len() - 1
                }
            };
            blocks[at].1.push_str(&format!("{} {}\n", p, attr));
        }
    }
    Ok(blocks)
}

pub fn header(text: &str) -> Option<&str> {
    text.lines().find(|l| l.starts_with("## Iteration:"))
}

// spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the trailing-bracket strip is residual-field
// healing: a pre-upgrade header still carrying [stage:] yields the bare name
pub fn header_iter(hdr: &str) -> String {
    let mut s = hdr.strip_prefix("## Iteration:").unwrap_or(hdr);
    s = s.trim_start_matches([' ', '\t']);
    match s.find("[stage:") {
        Some(i) => s[..i].trim_end_matches([' ', '\t']).to_string(),
        None => s.to_string(),
    }
}

// spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the data lines of the state file: everything
// non-blank below the `---` separator, the one derivation every lifecycle reader shares
pub fn data_lines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut seen = false;
    for line in text.lines() {
        if !seen {
            if line.starts_with("---") && line[3..].chars().all(|c| c == ' ' || c == '\t') {
                seen = true;
            }
            continue;
        }
        if line.split_whitespace().next().is_some() {
            out.push(line);
        }
    }
    out
}

// spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the cursor: the last data line's stage token.
// Empty for both no-cursor shapes (absent file, no data line yet) — "no cursor" is a
// legitimate state, not an error, and each caller decides what it means.
pub fn current_stage(text: &str) -> String {
    match data_lines(text).last() {
        Some(l) => stamp_stage(l).to_string(),
        None => String::new(),
    }
}

// spec: lifecycle-kit/SPEC.md §check-stage-evidence — why a file with an empty cursor reads so;
// only `Unstamped` is the not-applicable shape, every other one hides or lacks a stamp and reds
#[derive(Debug, PartialEq)]
pub enum NoCursor<'a> {
    Unstamped,
    NoSeparator,
    StrayStamp(&'a str),
    NoStageField(&'a str),
}

impl NoCursor<'_> {
    pub fn fault(&self) -> Option<String> {
        match self {
            NoCursor::Unstamped => None,
            NoCursor::NoSeparator => Some("no well-formed '---' separator line opens a data section".to_string()),
            NoCursor::StrayStamp(l) => Some(format!("a stamp-shaped line sits above the '---' separator: {}", l)),
            NoCursor::NoStageField(l) => Some(format!("the last data line carries no stage field: {}", l)),
        }
    }
}

// spec: lifecycle-kit/SPEC.md §check-stage-evidence — a stamp-shaped line is a non-comment line
// whose fourth field is a `YYYY-MM-DD` date, the stamp grammar's one stage-set-free anchor
fn stamp_shaped(line: &str) -> bool {
    if line.trim_start().starts_with('#') {
        return false;
    }
    let date = line.split_whitespace().nth(3).unwrap_or("").as_bytes();
    date.len() == 10
        && date.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

// spec: lifecycle-kit/SPEC.md §check-stage-evidence — read only where `current_stage` is empty
pub fn no_cursor(text: &str) -> NoCursor<'_> {
    if let Some(last) = data_lines(text).last() {
        return NoCursor::NoStageField(last);
    }
    let mut preamble = Vec::new();
    let mut separated = false;
    for line in text.lines() {
        if line.starts_with("---") && line[3..].chars().all(|c| c == ' ' || c == '\t') {
            separated = true;
            break;
        }
        preamble.push(line);
    }
    if let Some(l) = preamble.into_iter().find(|l| stamp_shaped(l)) {
        return NoCursor::StrayStamp(l);
    }
    if separated {
        NoCursor::Unstamped
    } else {
        NoCursor::NoSeparator
    }
}

// spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the iteration-start read's pure half: field five of
// the first data line, and only in the abbreviated-hex shape `--enter-stage` writes, so `none`, a
// four-field line and the no-cursor shapes all read as no commit
pub fn first_head(text: &str) -> String {
    let head = data_lines(text)
        .first()
        .and_then(|l| stamp_head(l))
        .unwrap_or("");
    let hex = head.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    if (7..=40).contains(&head.len()) && hex {
        head.to_string()
    } else {
        String::new()
    }
}

// spec: lifecycle-kit/SPEC.md §check-stamp-subject — the stamp a write adds: the last data line of
// `after` absent from `before` whose stage field is a roster member. The writer names its subject
// from it and the gate asserts against it, so the two cannot disagree about which stage decides.
pub fn last_added_stamp<'a>(after: &'a str, before: &str, stages: &[String]) -> Option<&'a str> {
    last_added_stamp_over(after, &[before], stages)
}

// spec: lifecycle-kit/SPEC.md §check-stamp-subject — a merge inherits the stamps its parents carry,
// so the prior set is the union of every prior version's data lines
pub fn last_added_stamp_over<'a>(after: &'a str, befores: &[&str], stages: &[String]) -> Option<&'a str> {
    let prior: Vec<&str> = befores.iter().flat_map(|b| data_lines(b)).collect();
    data_lines(after)
        .into_iter()
        .rfind(|l| !prior.contains(l) && stage_known(stages, stamp_stage(l)))
}

fn marker_raw(text: &str) -> Vec<&str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).collect()
}

fn marker_stage(line: &str) -> &str {
    line.split_whitespace().next().unwrap_or("")
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a waiver-bearing line is `<stage>
// <waiver-token> <reason>`; `Some(reason)` for one, `None` for a bare line or an empty token
fn marker_reason(line: &str, token: &str) -> Option<String> {
    let f: Vec<&str> = line.split_whitespace().collect();
    (!token.is_empty() && f.get(1) == Some(&token)).then(|| f[2..].join(" "))
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the stage each marker line names, read off its
// first field; its writer and check-dispatch-entry read this one spelling
pub fn marker_lines(text: &str) -> Vec<&str> {
    marker_raw(text).into_iter().map(marker_stage).collect()
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the line a discharge of `stage` removes: a
// waiver-bearing one before a bare one
fn marker_pick(lines: &[&str], stage: &str, token: &str) -> Option<usize> {
    let named = |l: &&str| marker_stage(l) == stage;
    lines
        .iter()
        .position(|l| named(l) && marker_reason(l, token).is_some())
        .or_else(|| lines.iter().position(named))
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the waiver reason the entry of `stage` would
// consume, read without removing anything
pub fn marker_waiver(text: &str, stage: &str, token: &str) -> Option<String> {
    let lines = marker_raw(text);
    marker_pick(&lines, stage, token).and_then(|at| marker_reason(lines[at], token))
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the marker with one line naming `stage`
// removed, and that line's waiver reason if it bore one; `None` when no line names it
pub fn marker_without(text: &str, stage: &str, token: &str) -> Option<(Vec<String>, Option<String>)> {
    let lines = marker_raw(text);
    let at = marker_pick(&lines, stage, token)?;
    let kept = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != at)
        .map(|(_, l)| l.to_string())
        .collect();
    Some((kept, marker_reason(lines[at], token)))
}

// spec: lifecycle-kit/SPEC.md §The state machine — the evidence file's data line, whose fields by
// position every reader takes from here
pub fn stamp_iteration(line: &str) -> &str {
    line.split_whitespace().next().unwrap_or("")
}

pub fn stamp_stage(line: &str) -> &str {
    line.split_whitespace().nth(1).unwrap_or("")
}

pub fn stamp_id(line: &str) -> Option<&str> {
    line.split_whitespace().nth(2)
}

pub fn stamp_head(line: &str) -> Option<&str> {
    line.split_whitespace().nth(4)
}

// spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the caller-stage read: a session's stage
// is its last stamp's, so a waiver line carrying its id is not a stage it entered
pub fn caller_stage(text: &str, id: &str, stages: &[String]) -> Option<String> {
    data_lines(text)
        .into_iter()
        .rfind(|l| stamp_id(l) == Some(id) && stage_known(stages, stamp_stage(l)))
        .map(|l| stamp_stage(l).to_string())
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the subjects the writer prints, one per
// stamp-writing path, each scoped to the stage the gate will read off the added stamp
pub fn entry_subject(stage: &str) -> String {
    format!("chore({}): stamp the {} stage entry", stage, stage)
}

pub fn boundary_subject(stage: &str) -> String {
    format!("{} at the iteration boundary", entry_subject(stage))
}

pub fn rename_subject(stage: &str, name: &str) -> String {
    format!("chore({}): name the iteration {}", stage, name)
}

pub fn commit_resolves(commit: &str) -> bool {
    commit_resolves_in(".", commit)
}

pub fn commit_resolves_in(dir: &str, commit: &str) -> bool {
    proc::run(
        &programs::GIT,
        &["-C", dir, "rev-parse", "-q", "--verify", &format!("{}^{{commit}}", commit)],
    )
    .map(|c| c.stdout().is_some())
    .unwrap_or(false)
}

// spec: lifecycle-kit/SPEC.md §The state machine — the iteration-start commit as the repository
// holding the state file resolves it, the repository whose HEAD `--enter-stage` stamps, with that
// repository's toplevel; `None` in every no-commit case
pub fn iteration_start_held(state_file: &str) -> Result<Option<(String, String)>, String> {
    let Ok(b) = std::fs::read(state_file) else {
        return Ok(None);
    };
    let head = first_head(&String::from_utf8_lossy(&b));
    if head.is_empty() {
        return Ok(None);
    }
    let Some((top, _)) = crate::queue::git_held(state_file).map_err(|f| f.message)? else {
        return Ok(None);
    };
    Ok(commit_resolves_in(&top, &head).then_some((top, head)))
}

// spec: lifecycle-kit/SPEC.md §The state machine — the iteration-start commit, empty in every
// no-commit case that section lists; the caller hands in the path its own knob resolved
pub fn iteration_start(state_file: &str) -> String {
    let text = match std::fs::read(state_file) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(_) => return String::new(),
    };
    let head = first_head(&text);
    if head.is_empty() || !commit_resolves(&head) {
        return String::new();
    }
    head
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the header run stops at a markdown '## '
// section heading as well as at the first data line: on a markdown surface whose blocks are '## '
// headings (the survey record) a bare /^#/ predicate reads the first block's heading as header
fn is_header_line(l: &str) -> bool {
    let mut b = l.bytes();
    b.next() == Some(b'#') && b.next() != Some(b'#')
}

pub fn truncate_to_header(text: &str) -> String {
    let mut out = String::new();
    let mut pend = String::new();
    for l in text.split_inclusive('\n') {
        let end = if l.ends_with('\n') { "" } else { crate::marker::eol(text) };
        if l.trim().is_empty() {
            pend.push_str(l);
            pend.push_str(end);
            continue;
        }
        if is_header_line(l) {
            out.push_str(&pend);
            pend.clear();
            out.push_str(l);
            out.push_str(end);
            continue;
        }
        break;
    }
    out
}

// spec: lifecycle-kit/SPEC.md §The close-surfaces emit arm — `empty` is the truncate's own header
// run read as a predicate, so a surface the boundary truncated reads as drained
pub fn header_only(text: &str) -> bool {
    text.lines().all(|l| l.trim().is_empty() || is_header_line(l))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §Layout and configuration — the split layout's state surfaces seeded in
    // the designated repository and committed, the state file then stamped with that commit, which
    // it returns: every member of both derived sets exists in the holder
    pub(crate) fn seed_split_state(s: &crate::knobs::Split) -> String {
        let members: Vec<String> = supersede_rows().and_then(|a| union_rows().map(|b| [a, b].concat())).expect("the derived sets");
        let held: Vec<&String> = members.iter().filter(|m| crate::walk::under(&s.root, m)).collect();
        assert!(!held.is_empty(), "no state surface follows the designation");
        for m in &held {
            s.write(&m[s.root.len() + 1..], "# header\n");
        }
        let state = walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE").expect("the state file");
        let head = s.commit_all("state");
        std::fs::write(&state, format!("# state\n---\nsplit build abcd1234 2026-12-22 {}\n", head)).expect("the stamp");
        head
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a state surface another repository holds is
    // keyed by that holder and spelled relative to its toplevel, and the iteration start is the
    // holder's commit; the subject resolves no such start, the honest limit its readers carry
    #[test]
    fn a_designated_repository_holds_the_state_surfaces_and_resolves_their_iteration_start() {
        let env = crate::knobenv::lock();
        crate::knobs::split_layout(&env, "stages-held", |s| {
            let head = seed_split_state(s);
            let state = walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE").expect("the state file");
            let blocks = merge_attrs_blocks().expect("the blocks");
            assert_eq!(blocks[0].0, None, "the subject's block leads");
            assert!(!blocks[0].1.contains(&s.root), "the subject's block names a holder path: {}", blocks[0].1);
            let holders: Vec<&(Option<String>, String)> = blocks.iter().filter(|(h, _)| h.is_some()).collect();
            assert_eq!(holders.len(), 1, "one holder: {:?}", blocks);
            let state_rel = &state[s.root.len() + 1..];
            assert!(
                holders[0].1.lines().any(|l| l == format!("{} merge=iteration-scoped", state_rel)),
                "the holder's block lacks the state file: {}",
                holders[0].1
            );
            let (top, start) = iteration_start_held(&state).expect("the read").expect("the holder resolves its start");
            assert_eq!(start, head);
            assert!(commit_resolves_in(&top, &head) && !commit_resolves_in(&top, "0123456789abcdef"));
            assert_eq!(iteration_start(&state), "", "the subject resolves the holder's commit");
        });
    }

    // spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the caller's stage is its last
    // stamp's, a waiver line carrying its id is skipped, and an unstamped id has none
    #[test]
    fn a_callers_stage_is_its_last_stamp_and_a_waiver_line_is_not_one() {
        let stages: Vec<String> = ["scope", "spec", "align", "build"].iter().map(|s| s.to_string()).collect();
        let state = "# c\n\n---\n\ndemo scope aaaaaaaa 2026-06-01 none\ndemo spec aaaaaaaa 2026-06-01 none\ndemo align-waived aaaaaaaa 2026-06-02 none\ndemo build bbbbbbbb 2026-06-02 none\n";
        assert_eq!(caller_stage(state, "aaaaaaaa", &stages).as_deref(), Some("spec"));
        assert_eq!(caller_stage(state, "bbbbbbbb", &stages).as_deref(), Some("build"));
        assert_eq!(caller_stage(state, "cccccccc", &stages), None);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a discharge removes one line naming the
    // stage, never every such line, and leaves a marker naming no such line alone
    #[test]
    fn a_marker_discharge_removes_exactly_one_line_naming_the_stage() {
        assert_eq!(marker_lines("build\n\n  spec \n"), vec!["build", "spec"]);
        assert_eq!(marker_without("build\nspec\nbuild\n", "build", "align-waived"), Some((vec!["spec".to_string(), "build".to_string()], None)));
        assert_eq!(marker_without("build\n", "build", "align-waived"), Some((Vec::new(), None)));
        assert_eq!(marker_without("spec\n", "build", "align-waived"), None);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a waiver-bearing line names its stage in
    // its first field, a discharge takes it ahead of a bare line naming the same stage, and an
    // empty token reads every line as bare
    #[test]
    fn a_waiver_bearing_line_is_read_by_its_first_field_and_discharged_first() {
        let m = "build\nbuild align-waived the operator ruled it\nspec\n";
        assert_eq!(marker_lines(m), vec!["build", "build", "spec"]);
        assert_eq!(marker_waiver(m, "build", "align-waived").as_deref(), Some("the operator ruled it"));
        assert_eq!(marker_waiver(m, "spec", "align-waived"), None);
        assert_eq!(
            marker_without(m, "build", "align-waived"),
            Some((vec!["build".to_string(), "spec".to_string()], Some("the operator ruled it".to_string())))
        );
        assert_eq!(marker_waiver(m, "build", ""), None);
    }

    // spec: lifecycle-kit/SPEC.md §The state machine — the start is the *first* stamp's head, never
    // the cursor's, and every malformed or absent head reads as no commit
    #[test]
    fn the_iteration_start_is_the_first_stamps_head_and_the_no_commit_shapes_are_empty() {
        let hdr = "# hdr\n---\n\n";
        assert_eq!(
            first_head(&format!("{}a scope s1 2026-09-14 d57c4fec\na build s2 2026-09-14 fe2e2066\n", hdr)),
            "d57c4fec"
        );
        assert_eq!(first_head(""), "");
        assert_eq!(first_head("# hdr\n---\n\n"), "");
        assert_eq!(first_head(&format!("{}a scope s1 2026-09-14 none\n", hdr)), "");
        assert_eq!(first_head(&format!("{}a scope s1 2026-09-14\n", hdr)), "");
        assert_eq!(first_head(&format!("{}a scope s1 2026-09-14 D57C4FEC\n", hdr)), "");
        assert_eq!(first_head(&format!("{}a scope s1 2026-09-14 d57c4f\n", hdr)), "");

        let dir = crate::scratch::temp(format!("cw-start-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        let absent = dir.join("absent.txt");
        assert_eq!(iteration_start(&absent.display().to_string()), "");
        let unresolvable = dir.join("state.txt");
        std::fs::write(&unresolvable, format!("{}a scope s1 2026-09-14 0000000\n", hdr))
            .expect("cannot write the fixture state file");
        assert_eq!(iteration_start(&unresolvable.display().to_string()), "");
        let head = proc::run(&programs::GIT, &["rev-parse", "--short", "HEAD"])
            .ok()
            .and_then(|c| c.stdout().map(|o| String::from_utf8_lossy(o).trim().to_string()))
            .expect("the crate's tests run inside a work tree");
        std::fs::write(&unresolvable, format!("{}a scope s1 2026-09-14 {}\n", hdr, head))
            .expect("cannot write the fixture state file");
        assert_eq!(iteration_start(&unresolvable.display().to_string()), head);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the header run stops at a '## ' heading as
    // well as at the first data line, and the retained blank run does not grow by one per boundary
    #[test]
    fn the_truncate_stops_at_a_section_heading_and_holds_blanks_pending() {
        let rec = "# contract: x\n\n## 2026-01-01 scope — q?\n- finding: body\n";
        assert_eq!(truncate_to_header(rec), "# contract: x\n");
        assert_eq!(truncate_to_header(&truncate_to_header(rec)), "# contract: x\n");
        let two = "# a\n# b\n\ndata\n";
        assert_eq!(truncate_to_header(two), "# a\n# b\n");
        assert!(header_only(&truncate_to_header(rec)));
        assert!(header_only(""));
        assert!(!header_only(rec));
        assert!(!header_only(two));
    }

    // spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the block is the pointer paragraph,
    // one blank line, then one bullet per any-session obligation, the survey line naming the
    // record the knob resolves to
    #[test]
    fn the_block_carries_the_three_capture_lines_and_the_survey_records_path() {
        let block = render_registration("Q.md", "`/scope` `/build`", "notes/surveys.md");
        let lines: Vec<&str> = block.lines().collect();
        assert_eq!(lines.len(), 5);
        assert!(lines[0].starts_with("The repo runs lifecycle-kit's iteration state machine on `Q.md`"));
        assert!(lines[0].contains("skill: `/scope` `/build`. "));
        assert_eq!(lines[1], "");
        assert!(lines[2].starts_with("- **Gap capture (any mid-iteration session):** "));
        assert!(lines[2].contains("`--emit file-gap \"<gap>\"`"));
        assert!(lines[3].starts_with("- **Recurrence stamping (any session that judges one):** "));
        assert!(lines[3].contains("`--queue recur <slug>`"));
        assert!(lines[4].starts_with("- **Survey capture (any stage session):** read the survey record, `notes/surveys.md`, "));
        assert!(lines[2..].iter().all(|l| l.ends_with(").") && l.contains("(lifecycle-kit/SPEC.md §")));
    }

    #[test]
    fn the_cursor_is_the_last_data_lines_stage_and_absent_shapes_are_empty() {
        assert_eq!(current_stage("# hdr\n---\n\na b c d\ne f g h\n"), "f");
        assert_eq!(current_stage("# hdr\na b c d\n"), "");
        assert_eq!(current_stage(""), "");
        assert_eq!(current_stage("---\nonlyonefield\n"), "");
    }

    // spec: lifecycle-kit/SPEC.md §check-stage-evidence — only the seeded shape is unstamped; a
    // mangled separator, a stamp above the separator and a stageless last line each red
    #[test]
    fn only_a_separated_stampless_file_reads_as_unstamped() {
        let seeded = "# contract: x\n# One data line per invocation: <iteration> <stage> <session-id> <date> <head>.\n\n---\n\n";
        assert_eq!(no_cursor(seeded), NoCursor::Unstamped);
        assert_eq!(no_cursor("# hdr\n---  \n"), NoCursor::Unstamped);
        assert_eq!(no_cursor(""), NoCursor::NoSeparator);
        assert_eq!(no_cursor("# hdr\n--\ndemo scope s1 2026-06-12 none\n"), NoCursor::StrayStamp("demo scope s1 2026-06-12 none"));
        assert_eq!(no_cursor("# hdr\n-- -\n\n"), NoCursor::NoSeparator);
        assert_eq!(no_cursor("# hdr\ndemo scope s1 2026-06-12 none\n---\n"), NoCursor::StrayStamp("demo scope s1 2026-06-12 none"));
        assert_eq!(no_cursor("# hdr\n---\nonlyonefield\n"), NoCursor::NoStageField("onlyonefield"));
        assert!(NoCursor::Unstamped.fault().is_none());
        assert!(NoCursor::NoSeparator.fault().is_some());
    }

    // spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the residual [stage:] field is healed away
    // rather than reported, so a consumer upgrades mid-iteration without a red
    #[test]
    fn the_iteration_name_survives_a_residual_stage_field() {
        assert_eq!(header_iter("## Iteration: alpha"), "alpha");
        assert_eq!(header_iter("## Iteration:   alpha  [stage: build]"), "alpha");
        assert_eq!(header_iter("## Iteration: —"), "—");
    }
}
