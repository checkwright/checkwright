// spec: lifecycle-kit/SPEC.md §The journal arm — the append affordance: the caller's own stamp names
// the journal, so a stage session journals without spelling the path its entry printed.
use crate::exit::Fault;
use crate::stages;
use crate::walk;

pub const KNOBS: &[&str] = &[
    "LIFECYCLE_KIT_STATE_FILE",
    "LIFECYCLE_KIT_STAGES",
    "LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN",
    "LIFECYCLE_KIT_LEAD_JOURNAL_FILE",
    "GATE_SDK_TMP_DIR",
];

const LEAD: &str = "--lead";

pub const USAGE: &str = "usage: --emit journal [--] \"<text>\"\n       --emit journal --lead [--] \"<text>\"\n       --emit journal --lead --direction \"<name>\" [--origin \"<origin>\"] \"<text>\"\n       --emit journal --lead --landed \"<name>\" <path>\n       --emit journal --lead --closed \"<name>\" \"<reason>\"\n       --emit journal --lead --directions\n  appends the text, or standard input when no text is given, to the resume journal of the stage the calling session entered, or with --lead as the first argument to the lead journal --enter-stage --open-lead-journal opened; \"--\" admits a text beginning with \"-\"\n  --direction captures an operator direction, with an origin of enforced, \"on <role> proposal\" or \"on consult advice\"; --landed records it once the committed file at <path> holds its name, date and origin; --closed ends one no file will carry; --directions writes nothing and prints the captured ones, the open ones first";

// spec: lifecycle-kit/SPEC.md §The journal arm — verbatim is the bytes: the blank test reads a
// lossy view and the append never does, one closing newline added where the text lacks one; a
// text with nothing but whitespace is refused, never appended
fn shape(text: &[u8]) -> Result<Vec<u8>, String> {
    if String::from_utf8_lossy(text).trim().is_empty() {
        return Err(format!("the text is empty, so nothing was appended\n{}", USAGE));
    }
    let mut body = text.to_vec();
    if !body.ends_with(b"\n") {
        body.push(b'\n');
    }
    Ok(body)
}

// spec: lifecycle-kit/SPEC.md §The journal arm — refused in a linked worktree, where the scratch
// dir is that worktree's own and no reader of the main checkout's journal sees the line
fn worktree_refusal(main: Option<&str>) -> Result<(), String> {
    match main {
        None => Ok(()),
        Some(m) => Err(format!(
            "this checkout is a linked worktree of `{}`, so a journal line written here never \
             reaches the journal the main checkout's readers open. Hand the finding back to your \
             dispatcher in your report.",
            m
        )),
    }
}

// spec: lifecycle-kit/SPEC.md §The journal arm — an absent state file carries no stamp, so it
// reaches the refusal naming the id and the remedy; any other read failure stays an I/O error
fn stamps(anchored: &str) -> Result<String, String> {
    if std::path::Path::new(anchored).exists() {
        super::read_text(anchored)
    } else {
        Ok(String::new())
    }
}

// spec: lifecycle-kit/SPEC.md §The journal arm — the caller: the derived id where a stamp carries
// it, else the first id down the derivation's own scan that one does, so a live child's newer
// transcript does not unseat the stamped session that dispatched it
fn caller(state_text: &str, derived: &str, scan: &[String], stages: &[String]) -> Option<(String, String)> {
    std::iter::once(derived.to_string())
        .chain(scan.iter().map(|p| crate::sessions::key(p)))
        .find_map(|id| stages::caller_stage(state_text, &id, stages).map(|s| (id, s)))
}

struct Seen {
    id: String,
    born: std::time::SystemTime,
    modified: std::time::SystemTime,
}

fn seen(scan: &[String]) -> Vec<Seen> {
    scan.iter()
        .filter_map(|p| {
            let meta = std::fs::metadata(p).ok()?;
            meta.modified().ok()?;
            let (born, modified) = crate::sessions::born(&meta);
            Some(Seen { id: crate::sessions::key(p), born, modified })
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §The journal arm — an ambiguous caller: two or more of the scan's
// sessions stamped in the cursor's stage run, an older one written after the newest was born
fn ambiguous(state_text: &str, scan: &[Seen], stages: &[String]) -> Option<(String, Vec<String>)> {
    let lines: Vec<&str> = stages::data_lines(state_text)
        .into_iter()
        .filter(|l| stages::stage_known(stages, stages::stamp_stage(l)))
        .collect();
    fn head(l: &str) -> (&str, &str) {
        (stages::stamp_iteration(l), stages::stamp_stage(l))
    }
    let last = head(lines.last()?);
    let run: Vec<&str> = lines.iter().rev().take_while(|l| head(l) == last).filter_map(|l| stages::stamp_id(l)).collect();
    let mut members: Vec<&Seen> = Vec::new();
    for s in scan {
        if run.contains(&s.id.as_str()) && !members.iter().any(|m| m.id == s.id) {
            members.push(s);
        }
    }
    let (newest, older) = members.split_first()?;
    let live: Vec<String> = older.iter().filter(|m| m.modified > newest.born).map(|m| m.id.clone()).collect();
    (!live.is_empty()).then(|| (last.1.to_string(), std::iter::once(newest.id.clone()).chain(live).collect()))
}

fn text_of(args: &[String]) -> Result<Vec<u8>, Fault> {
    let fields = super::file_survey::positionals(args, "text").map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    match fields {
        [] => {
            use std::io::Read;
            let mut buf = Vec::new();
            std::io::stdin()
                .read_to_end(&mut buf)
                .map_err(|e| Fault::input(format!("cannot read standard input: {}", e)))?;
            Ok(buf)
        }
        [one] => Ok(one.clone().into_bytes()),
        _ => Err(Fault::usage(format!("one text is taken, and {} were given\n{}", fields.len(), USAGE))),
    }
}

pub(super) fn append(path: &str, body: &[u8]) -> Result<(), String> {
    use std::io::Write;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| f.write_all(body))
        .map_err(|e| format!("cannot append to {}: {}", path, e))
}

// spec: lifecycle-kit/SPEC.md §The journal arm — the lead form's own refusals: an absent journal
// and a disposed last segment, each naming the opener as the remedy
fn lead_refusal(path: &str, text: Option<&str>) -> Result<(), String> {
    const REMEDY: &str = "run --enter-stage --open-lead-journal first";
    match text {
        None => Err(format!("the lead journal {} does not exist, so nothing was appended — {}", path, REMEDY)),
        Some(t) if super::enter_stage::lead_journal_last_disposed(t) => Err(format!(
            "the last segment of the lead journal {} is disposed (its last non-empty line is {}), and a line after the mark would turn it back into an undisposed one, so nothing was appended — {}",
            path,
            super::enter_stage::DISPOSITION_MARK,
            REMEDY
        )),
        Some(_) => Ok(()),
    }
}

pub(super) struct LeadJournal {
    pub(super) path: String,
    pub(super) text: String,
}

// spec: lifecycle-kit/SPEC.md §The journal arm — the lead form: the knob names the file, so no
// stamp is read and no id derived
pub(super) fn lead_path() -> Result<String, Fault> {
    let spelled = super::enter_stage::lead_journal_spelled(
        &walk::knob_scalar("GATE_SDK_TMP_DIR").map_err(Fault::refused)?,
        &walk::knob_scalar("LIFECYCLE_KIT_LEAD_JOURNAL_FILE").map_err(Fault::refused)?,
    );
    super::enter_stage::repo_anchored(&spelled).map_err(Fault::tool)
}

// spec: lifecycle-kit/SPEC.md §The journal arm — the refusals every write into the lead journal takes
pub(super) fn lead_target() -> Result<LeadJournal, Fault> {
    worktree_refusal(walk::main_checkout_root().as_deref()).map_err(Fault::refused)?;
    let path = lead_path()?;
    let text = std::fs::read(&path).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
    lead_refusal(&path, text.as_deref()).map_err(Fault::refused)?;
    Ok(LeadJournal { path, text: text.unwrap_or_default() })
}

fn emit_lead(args: &[String]) -> Result<String, Fault> {
    if let Some(answer) = super::directions::form(args) {
        return answer;
    }
    let body = shape(&text_of(args)?).map_err(Fault::usage)?;
    let target = lead_target()?;
    super::directions::disposal_refusal(
        &super::enter_stage::lead_last_segment(&target.text),
        &String::from_utf8_lossy(&body),
    )
    .map_err(Fault::refused)?;
    append(&target.path, &body).map_err(Fault::tool)?;
    Ok(format!("journal: {} lead\n", target.path))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    if args.first().map(String::as_str) == Some(LEAD) {
        return emit_lead(&args[1..]);
    }
    let body = shape(&text_of(args)?).map_err(Fault::usage)?;
    worktree_refusal(walk::main_checkout_root().as_deref()).map_err(Fault::refused)?;

    let inputs = super::session_id::inputs().map_err(Fault::tool)?;
    let derived = super::session_id::derive(&inputs).map_err(Fault::input)?;
    let state = walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE").map_err(Fault::refused)?;
    let state_text = stamps(&super::enter_stage::repo_anchored(&state).map_err(Fault::tool)?).map_err(Fault::input)?;
    let scan = crate::sessions::scan_newest_first(&inputs);
    let stage_names = stages::stages().map_err(Fault::refused)?;
    if let Some((stage, ids)) = ambiguous(&state_text, &seen(&scan), &stage_names) {
        return Err(Fault::refused(format!(
            "this session's id is ambiguous: sessions {} entered the {} stage and ran at once, and \
             the derivation cannot tell which one called, so nothing was appended — pass your own \
             stamp id in LIFECYCLE_KIT_SESSION_ID and run again",
            ids.join(", "),
            stage
        )));
    }
    let Some((id, stage)) = caller(&state_text, &derived, &scan, &stage_names) else {
        return Err(Fault::refused(format!(
            "no stage stamp in {} carries this session's id ({}), so it has no journal to append \
             to — run --enter-stage <stage> first",
            state, derived
        )));
    };

    let spelled =
        super::enter_stage::journal_path(&walk::knob_scalar("LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN").map_err(Fault::refused)?, &stage);
    let path = super::enter_stage::repo_anchored(&spelled).map_err(Fault::tool)?;
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| Fault::tool(format!("cannot create {}: {}", dir.display(), e)))?;
    }
    append(&path, &body).map_err(Fault::tool)?;
    Ok(format!("journal: {} {} {}\n", path, stage, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: lifecycle-kit/SPEC.md §The journal arm — the closing newline is added once and never
    // doubled, a multi-line text keeps its inner lines, and `DONE` can stand as a last line
    #[test]
    fn a_closing_newline_is_added_once_and_never_doubled() {
        assert_eq!(shape(b"a finding").as_deref(), Ok(&b"a finding\n"[..]));
        assert_eq!(shape(b"a finding\n").as_deref(), Ok(&b"a finding\n"[..]));
        assert_eq!(shape(b"one\ntwo").as_deref(), Ok(&b"one\ntwo\n"[..]));
        assert_eq!(shape(b"DONE").as_deref(), Ok(&b"DONE\n"[..]));
    }

    #[test]
    fn a_byte_that_is_no_utf8_is_kept_and_never_replaced() {
        assert_eq!(shape(b"a\xffb").as_deref(), Ok(&b"a\xffb\n"[..]));
    }

    #[test]
    fn an_absent_state_file_reads_as_no_stamp() {
        assert_eq!(stamps("/no/such/dir/stamps.txt").as_deref(), Ok(""));
    }

    // spec: lifecycle-kit/SPEC.md §The journal arm — a stamped derived id is taken with no walk,
    // an unstamped one yields to the newest stamped candidate, and no stamped candidate is no caller
    #[test]
    fn an_unstamped_derived_id_walks_the_scan_to_the_first_stamped_one() {
        let stages: Vec<String> = ["scope", "build"].iter().map(|s| s.to_string()).collect();
        let state = "---\ndemo scope aaaaaaaa 2026-06-01 none\ndemo build bbbbbbbb 2026-06-02 none\n";
        let scan: Vec<String> = ["agent-cccccccc00", "agent-bbbbbbbb00", "agent-aaaaaaaa00"]
            .iter()
            .map(|n| format!("/s/lead/subagents/{}.jsonl", n))
            .collect();
        let got = |derived: &str, scan: &[String]| caller(state, derived, scan, &stages);
        assert_eq!(got("aaaaaaaa", &scan), Some(("aaaaaaaa".to_string(), "scope".to_string())));
        assert_eq!(got("cccccccc", &scan), Some(("bbbbbbbb".to_string(), "build".to_string())));
        assert_eq!(got("cccccccc", &scan[..1]), None);
        assert_eq!(got("cccccccc", &[]), None);
    }

    // spec: lifecycle-kit/SPEC.md §The journal arm — siblings in the cursor's stage run are
    // ambiguous only while an older one is written after the newest was born; a serial batch, an
    // earlier stage's session and an unstamped child are not
    #[test]
    fn a_sibling_written_after_the_newest_was_born_makes_the_caller_ambiguous() {
        use std::time::{Duration, SystemTime};
        let t = |s: u64| SystemTime::UNIX_EPOCH + Duration::from_secs(s);
        let s = |id: &str, born: u64, modified: u64| Seen { id: id.to_string(), born: t(born), modified: t(modified) };
        let stages: Vec<String> = ["scope", "build"].iter().map(|s| s.to_string()).collect();
        let state = "---\ndemo scope aaaaaaaa 2026-06-01 none\ndemo build bbbbbbbb 2026-06-02 none\ndemo build cccccccc 2026-06-02 none\n";
        let parallel = [s("cccccccc", 20, 30), s("bbbbbbbb", 10, 25), s("aaaaaaaa", 5, 40)];
        assert_eq!(
            ambiguous(state, &parallel, &stages),
            Some(("build".to_string(), vec!["cccccccc".to_string(), "bbbbbbbb".to_string()]))
        );
        let serial = [s("cccccccc", 20, 30), s("bbbbbbbb", 10, 15), s("aaaaaaaa", 5, 40)];
        assert_eq!(ambiguous(state, &serial, &stages), None);
        let one = [s("dddddddd", 30, 30), s("cccccccc", 20, 30), s("aaaaaaaa", 5, 40)];
        assert_eq!(ambiguous(state, &one, &stages), None);
        let waived = format!("{}demo build-waived cccccccc 2026-06-02 none\n", state);
        assert!(ambiguous(&waived, &parallel, &stages).is_some());
        assert_eq!(ambiguous("", &parallel, &stages), None);
    }

    #[test]
    fn an_empty_or_blank_text_is_refused() {
        for t in ["", "\n", "  \t\n"] {
            let err = shape(t.as_bytes()).expect_err("a blank text was shaped");
            assert!(err.contains("usage: --emit journal"), "{}", err);
        }
    }

    #[test]
    fn a_linked_worktree_is_refused_naming_the_main_checkout() {
        assert!(worktree_refusal(None).is_ok());
        let err = worktree_refusal(Some("/main")).expect_err("a linked worktree was admitted");
        assert!(err.contains("`/main`"), "{}", err);
    }

    #[test]
    fn the_lead_form_refuses_an_absent_journal_and_a_disposed_last_segment() {
        let absent = lead_refusal("/s/lead.md", None).expect_err("an absent journal was admitted");
        assert!(absent.contains("--open-lead-journal"), "{}", absent);
        let disposed = lead_refusal("/s/lead.md", Some("## lead-journal opened after k\nprose\nDISPOSED\n\n"))
            .expect_err("a disposed last segment was admitted");
        assert!(disposed.contains("--open-lead-journal") && disposed.contains("DISPOSED"), "{}", disposed);
        assert!(lead_refusal("/s/lead.md", Some("")).is_ok());
        assert!(lead_refusal("/s/lead.md", Some("early\nDISPOSED\n## lead-journal opened after k\nprose\n")).is_ok());
    }

    #[test]
    fn a_second_text_and_a_dash_led_one_are_refused_and_a_separator_admits_it() {
        let argv = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<String>>();
        assert!(text_of(&argv(&["one", "two"])).is_err());
        assert!(text_of(&argv(&["--list"])).is_err());
        assert_eq!(text_of(&argv(&["--", "-led"])).as_deref(), Ok(&b"-led"[..]));
    }
}
