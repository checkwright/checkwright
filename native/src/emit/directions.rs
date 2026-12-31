// spec: lifecycle-kit/SPEC.md §The direction forms — the lines a lead journal carries for a captured
// direction, the state they leave it in, and the read of its owner surface
use super::journal;
use crate::exit::Fault;
use crate::gates::{direction_entries, release_change_declared};
use crate::{lexicon, proc, programs, queue, walk};

const CAPTURE: &str = "--direction";
const LANDED: &str = "--landed";
const CLOSED: &str = "--closed";
const LISTED: &str = "--directions";
const ORIGIN: &str = "--origin";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Open,
    Landed(String),
    Closed,
}

// spec: lifecycle-kit/SPEC.md §The direction forms — one name's last capture, the state its last
// line leaves it in, and the index of the segment that capture stands in
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub direction: Captured,
    pub state: State,
    pub segment: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Captured {
    pub name: String,
    pub date: String,
    pub origin: Option<String>,
    pub text: String,
}

impl Captured {
    fn key(&self) -> String {
        key(&self.name)
    }

    // spec: lifecycle-kit/SPEC.md §The direction forms — the captured line, the one spelling the
    // writer, the reader and the refusals share
    pub fn line(&self) -> String {
        format!("- direction: {}: {}", self.stamped(), self.text)
    }

    fn stamped(&self) -> String {
        let origin = self.origin.as_ref().map(|o| format!(", {}", o)).unwrap_or_default();
        format!("**{}** ({}{})", self.name, self.date, origin)
    }
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// spec: lifecycle-kit/SPEC.md §The direction forms — names compare ASCII-case-folded with whitespace
// collapsed
fn key(name: &str) -> String {
    lexicon::fold(&one_line(name))
}

// spec: lifecycle-kit/SPEC.md §The direction forms — backticks and bold marks read as absent
fn unmarked(s: &str) -> String {
    s.replace("**", "").replace('`', "")
}

fn labelled<'a>(line: &'a str, lead: &str) -> Option<(&'a str, &'a str)> {
    let (name, rest) = line.strip_prefix(lead)?.split_once("**")?;
    (!name.trim().is_empty()).then_some((name, rest))
}

fn captured(line: &str) -> Option<Captured> {
    let (name, rest) = labelled(line, "- direction: **")?;
    let (stamp, text) = rest.strip_prefix(" (")?.split_once("):")?;
    let (date, origin) = stamp.split_once(',').unwrap_or((stamp, ""));
    queue::is_calendar_date(date).then(|| Captured {
        name: one_line(name),
        date: date.to_string(),
        origin: Some(one_line(origin)).filter(|o| !o.is_empty()),
        text: one_line(text),
    })
}

fn ended(line: &str) -> Option<(&str, State)> {
    let of = |flag: &str, sep: &str| {
        let (name, rest) = labelled(line, &format!("- {}: **", &flag[2..]))?;
        Some((name, rest.strip_prefix(sep)?.trim())).filter(|(_, rest)| !rest.is_empty())
    };
    of(LANDED, " in ")
        .map(|(name, path)| (name, State::Landed(path.to_string())))
        .or_else(|| of(CLOSED, ": ").map(|(name, _)| (name, State::Closed)))
}

// spec: lifecycle-kit/SPEC.md §The direction forms — state is the last line for a name over the whole
// file, so a second capture opens it again; one entry per name, in the order each was last captured
pub fn ledger<S: AsRef<str>>(segments: &[S]) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for (segment, text) in segments.iter().enumerate() {
        for line in text.as_ref().lines() {
            if let Some(direction) = captured(line) {
                out.retain(|e| e.direction.key() != direction.key());
                out.push(Entry { direction, state: State::Open, segment });
            } else if let Some((name, state)) = ended(line) {
                out.iter_mut().filter(|e| e.direction.key() == key(name)).for_each(|e| e.state = state.clone());
            }
        }
    }
    out
}

fn open(text: &str) -> Vec<Captured> {
    ledger(&[text]).into_iter().filter(|e| e.state == State::Open).map(|e| e.direction).collect()
}

struct Operands<'a> {
    first: &'a str,
    second: &'a str,
    origin: Option<&'a str>,
}

// spec: lifecycle-kit/SPEC.md §The direction forms — two fields and, for a capture, one origin; a
// missing field is a usage refusal and never a read of standard input
fn operands<'a>(flag: &str, what: &str, args: &'a [String]) -> Result<Operands<'a>, Fault> {
    let usage = |m: String| Fault::usage(format!("{}\n{}", m, journal::USAGE));
    let mut fields: Vec<&str> = Vec::new();
    let mut origin = None;
    let mut rest = args.iter().map(String::as_str);
    while let Some(a) = rest.next() {
        match a {
            "--" => fields.extend(rest.by_ref()),
            ORIGIN if flag == CAPTURE && origin.is_none() => {
                origin = Some(rest.next().ok_or_else(|| usage(format!("{} takes a value", ORIGIN)))?);
            }
            _ if a.starts_with('-') => {
                return Err(usage(format!(
                    "unrecognized option for {}: {} — a field beginning with \"-\" is passed after a \"--\" separator",
                    flag, a
                )))
            }
            _ => fields.push(a),
        }
    }
    match fields[..] {
        [first, second] => Ok(Operands { first, second, origin }),
        _ => Err(usage(format!("{} takes {}, and {} field(s) were given", flag, what, fields.len()))),
    }
}

fn origin_field(value: &str) -> Result<String, Fault> {
    let o = one_line(value);
    let plain = |c: char| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_');
    if o.chars().all(plain) && direction_entries::is_origin(&o) == Ok(true) {
        return Ok(o);
    }
    Err(Fault::usage(format!(
        "'{}' is no origin — {} takes enforced, \"on <role> proposal\" or \"on consult advice\", and a direction given without one is captured without the flag",
        o, ORIGIN
    )))
}

fn compose(op: &Operands, date: &str) -> Result<Captured, Fault> {
    let d = Captured {
        name: one_line(op.first),
        date: date.to_string(),
        origin: op.origin.map(origin_field).transpose()?,
        text: one_line(op.second),
    };
    if unmarked(&d.name).trim().is_empty() || d.text.is_empty() {
        return Err(Fault::usage(format!("the name or the text is blank, so nothing was captured\n{}", journal::USAGE)));
    }
    // spec: lifecycle-kit/SPEC.md §The direction forms — a name its own bold label would cut short is
    // refused, so the line read back is the line written
    if captured(&d.line()).as_ref() != Some(&d) {
        return Err(Fault::usage(format!(
            "the name '{}' holds \"**\" or ends in \"*\", which its bold label cannot carry, so nothing was captured",
            d.name
        )));
    }
    Ok(d)
}

fn named(journal_text: &str, name: &str) -> Result<Captured, Fault> {
    let open = open(journal_text);
    if let Some(d) = open.iter().find(|d| d.key() == key(name)) {
        return Ok(d.clone());
    }
    let have = match open.is_empty() {
        true => "none is open".to_string(),
        false => format!("open: {}", open.iter().map(|d| format!("**{}**", d.name)).collect::<Vec<_>>().join(", ")),
    };
    Err(Fault::refused(format!(
        "the lead journal holds no open direction named '{}', so nothing was recorded ({}) — capture it first with {}",
        one_line(name),
        have,
        CAPTURE
    )))
}

struct Surface {
    rel: String,
    text: String,
    committed: bool,
}

// spec: lifecycle-kit/SPEC.md §The direction forms — a directory, a submodule or a symbolic link
// `HEAD` holds and the working tree may lack; the tree entry names its mode and type where the object
// itself may be absent, and a link's blob is its target path and no surface's text
fn no_file_at_head(top: &str, rel: &str) -> Result<Option<&'static str>, Fault> {
    let out = proc::run(&programs::GIT, &["-C", top, "ls-tree", "-z", "HEAD", "--", rel]).map_err(Fault::tool)?;
    let row = String::from_utf8_lossy(out.stdout().unwrap_or_default()).into_owned();
    let mut fields = row.split_whitespace();
    Ok(match (fields.next(), fields.next()) {
        (Some(crate::since_base::LINK), _) => Some("a symbolic link"),
        (_, Some("tree")) => Some("a directory"),
        (_, Some("commit")) => Some("a submodule"),
        _ => None,
    })
}

// spec: lifecycle-kit/SPEC.md §The direction forms — the owner surface is read at `HEAD`, and from
// the working tree only where `HEAD` lacks it and git ignores it; the scratch directory holds none,
// and the lead journal is none wherever it lives
fn surface(path: &str, journal: &str) -> Result<Surface, Fault> {
    let refused = |why: String| Fault::refused(format!("{}, so no landing was recorded", why));
    if path.trim().is_empty() || path.chars().any(char::is_control) {
        return Err(refused(format!("'{}' names no file", path.escape_debug())));
    }
    let top = walk::toplevel_fault()?;
    let abs = walk::abs_against(&top, path);
    let rel = walk::toplevel_relative(&abs);
    if walk::host_absolute(&rel) {
        return Err(refused(format!("{} names no file in this repository", path)));
    }
    let scratch = walk::abs_against(&top, &walk::knob_refused("GATE_SDK_TMP_DIR")?);
    let held = |by: &str| {
        let linked = walk::canonicalize(by).zip(walk::canonicalize(&abs));
        walk::at_or_under(by, &abs) || linked.is_some_and(|(b, p)| walk::at_or_under(&b, &p))
    };
    if held(&scratch) {
        return Err(refused(format!("{} is under the scratch directory, which is no owner surface", rel)));
    }
    if held(journal) {
        return Err(refused(format!("{} is the lead journal, which is no owner surface", rel)));
    }
    if std::path::Path::new(&abs).is_dir() {
        return Err(refused(format!("{} is a directory", rel)));
    }
    if let Some(what) = no_file_at_head(&top, &rel)? {
        return Err(refused(format!("{} is {} at HEAD", rel, what)));
    }
    if let Some(text) = release_change_declared::git_blob(&format!("HEAD:{}", rel)).map_err(Fault::tool)? {
        return Ok(Surface { rel, text, committed: true });
    }
    let ci = proc::run(&programs::GIT, &["-C", &top, "check-ignore", "-q", "--", &rel]).map_err(Fault::tool)?;
    match ci.code() {
        Some(0) => {
            let text = crate::exit::read_configured(&abs, "ignored owner surface")?;
            Ok(Surface { rel, text, committed: false })
        }
        Some(1) => Err(refused(format!("HEAD has no {} and git does not ignore it — commit the landing first", rel))),
        // spec: lifecycle-kit/SPEC.md §The direction forms — a path inside a submodule or past a
        // symbolic link, which git answers for with its fatal status
        Some(128) => Err(refused(format!(
            "git reads {} as no file of this repository ({})",
            rel,
            one_line(&String::from_utf8_lossy(ci.streams().1))
        ))),
        other => Err(Fault::tool(format!("git check-ignore exited {} on {}", other.unwrap_or(-1), rel))),
    }
}

// spec: lifecycle-kit/SPEC.md §The direction forms — one unit holds the name, the captured date and
// the captured origin; `Err` names what is missing, beside the name where a unit carries it
fn missing(d: &Captured, units: &[String]) -> Result<(), Option<Vec<String>>> {
    let name = lexicon::collapse(&unmarked(&d.name));
    let mut want = vec![(d.date.clone(), format!("date {}", d.date))];
    want.extend(d.origin.iter().map(|o| (lexicon::collapse(&unmarked(o)), format!("origin '{}'", o))));
    let lacks = |unit: &String| -> Option<Vec<String>> {
        let unit = unmarked(unit);
        lexicon::mentions(&unit, &name)
            .then(|| want.iter().filter(|(w, _)| !lexicon::mentions(&unit, w)).map(|(_, say)| say.clone()).collect())
    };
    match units.iter().filter_map(lacks).min_by_key(Vec::len) {
        Some(m) if m.is_empty() => Ok(()),
        found => Err(found),
    }
}

fn landing_refusal(d: &Captured, s: &Surface) -> Result<(), Fault> {
    let Err(found) = missing(d, &direction_entries::flat_units(&s.rel, &s.text)) else { return Ok(()) };
    let read = if s.committed { format!("{} at HEAD", s.rel) } else { s.rel.clone() };
    let uncommitted = if s.committed { "; an uncommitted edit has not landed" } else { "" };
    Err(Fault::refused(match found {
        None => format!(
            "no list item or paragraph of {} names **{}**, so no landing was recorded{} — land it there as \
             `- **{}** (<stamp>): <text>`, or name the surface that carries it",
            read, d.name, uncommitted, d.name
        ),
        Some(m) => format!(
            "{} names **{}** without the captured {} beside it, so no landing was recorded{} — correct the \
             surface, or capture the direction again as it now stands",
            read,
            d.name,
            m.join(" and "),
            uncommitted
        ),
    }))
}

// spec: lifecycle-kit/SPEC.md §The direction forms — one line, opened on a line of its own where a
// raw append left the last one unclosed
fn record(target: &journal::LeadJournal, line: &str) -> Result<String, Fault> {
    let lead = if target.text.is_empty() || target.text.ends_with('\n') { "" } else { "\n" };
    journal::append(&target.path, format!("{}{}\n", lead, line).as_bytes()).map_err(Fault::tool)?;
    Ok(format!("journal: {} lead\n{}\n", target.path, line))
}

fn capture(args: &[String]) -> Result<String, Fault> {
    let op = operands(CAPTURE, "a name and a text", args)?;
    let today = super::kpi::iso_day(super::kpi::now_epoch().div_euclid(86_400));
    let d = compose(&op, &today)?;
    record(&journal::lead_target()?, &d.line())
}

fn land(args: &[String]) -> Result<String, Fault> {
    let op = operands(LANDED, "a name and a path", args)?;
    let target = journal::lead_target()?;
    let d = named(&target.text, op.first)?;
    let s = surface(op.second, &target.path)?;
    landing_refusal(&d, &s)?;
    record(&target, &format!("- landed: **{}** in {}", d.name, s.rel))
}

fn close(args: &[String]) -> Result<String, Fault> {
    let op = operands(CLOSED, "a name and a reason", args)?;
    let reason = one_line(op.second);
    if reason.is_empty() {
        return Err(Fault::usage(format!("the reason is blank, so nothing was closed\n{}", journal::USAGE)));
    }
    let target = journal::lead_target()?;
    let d = named(&target.text, op.first)?;
    record(&target, &format!("- closed: **{}**: {}", d.name, reason))
}

// spec: lifecycle-kit/SPEC.md §The direction forms — the open ones first, then the ended, each group
// oldest first; a capture in a disposed segment is its lead's settled business
fn listing(text: &str) -> String {
    let (segments, disposed): (Vec<String>, Vec<bool>) = super::enter_stage::lead_segment_texts(text).into_iter().unzip();
    let mut entries = ledger(&segments);
    entries.retain(|e| !disposed[e.segment]);
    entries.sort_by_key(|e| e.state != State::Open);
    let row = |e: &Entry| {
        let stamped = e.direction.stamped();
        match &e.state {
            State::Open => format!("direction open: {}: {}\n", stamped, e.direction.text),
            State::Landed(path) => format!("direction landed in {}: {}\n", path, stamped),
            State::Closed => format!("direction closed: {}\n", stamped),
        }
    };
    entries.iter().map(row).collect()
}

fn list(args: &[String]) -> Result<String, Fault> {
    if !args.is_empty() {
        return Err(Fault::usage(format!("{} takes no further argument\n{}", LISTED, journal::USAGE)));
    }
    let path = journal::lead_path()?;
    match std::fs::read(&path) {
        Ok(b) => Ok(listing(&String::from_utf8_lossy(&b))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(Fault::input(format!("cannot read the lead journal {}: {}", path, e))),
    }
}

// spec: lifecycle-kit/SPEC.md §The direction forms — the flag is the lead form's second argument; a
// form answers for itself, so one that reads takes neither standard input nor the worktree refusal
pub fn form(args: &[String]) -> Option<Result<String, Fault>> {
    let (flag, rest) = args.split_first()?;
    match flag.as_str() {
        CAPTURE => Some(capture(rest)),
        LANDED => Some(land(rest)),
        CLOSED => Some(close(rest)),
        LISTED => Some(list(rest)),
        _ => None,
    }
}

// spec: lifecycle-kit/SPEC.md §The direction forms — the disposition mark waits for each direction
// the last segment captured, read in the bytes the file will hold, since a raw append may have left
// the last line unclosed
pub fn disposal_refusal(last_segment: &str, body: &str) -> Result<(), String> {
    let after = format!("{}{}", last_segment, body);
    if ![body, &after].iter().any(|t| super::enter_stage::ends_disposed(t.lines())) {
        return Ok(());
    }
    let open = open(&after);
    if open.is_empty() {
        return Ok(());
    }
    let rows: String = open.iter().map(|d| format!("  {}\n", d.line())).collect();
    Err(format!(
        "{} direction(s) captured in this segment are open, so the {} mark was not written:\n{}record a \
         landing with {} \"<name>\" <path>, or end one no surface will carry with {} \"<name>\" \"<reason>\"",
        open.len(),
        super::enter_stage::DISPOSITION_MARK,
        rows,
        LANDED,
        CLOSED
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn composed(a: &[&str]) -> Result<Captured, Fault> {
        let args = argv(a);
        compose(&operands(CAPTURE, "a name and a text", &args)?, "2026-01-02")
    }

    fn names(text: &str) -> Vec<String> {
        open(text).into_iter().map(|d| d.name).collect()
    }

    #[test]
    fn a_capture_is_one_line_with_its_origin_where_one_was_given() {
        let line = |a: &[&str]| composed(a).map(|d| d.line()).map_err(|f| f.message);
        assert_eq!(line(&["A  name", "its\ntext  here"]).unwrap(), "- direction: **A name** (2026-01-02): its text here");
        assert_eq!(
            line(&["A", "--origin", "on  lead proposal", "t"]).unwrap(),
            "- direction: **A** (2026-01-02, on lead proposal): t"
        );
        for o in ["enforced", "on consult advice"] {
            assert_eq!(line(&["--origin", o, "A", "t"]).unwrap(), format!("- direction: **A** (2026-01-02, {}): t", o));
        }
        assert_eq!(line(&["--", "-a", "--origin"]).unwrap(), "- direction: **-a** (2026-01-02): --origin");
    }

    #[test]
    fn each_capture_argument_error_is_a_refusal_of_exit_2() {
        for bad in [
            &["A"][..],
            &[],
            &["A", "b", "c"],
            &["A", " \n"],
            &["  ", "t"],
            &["``", "t"],
            &["a ** b", "t"],
            &["a*", "t"],
            &["A", "t", "--origin"],
            &["A", "t", "--origin", "suggested"],
            &["A", "t", "--origin", "on proposal"],
            &["A", "t", "--origin", "on the lead proposal"],
            &["A", "t", "--origin", "on a): proposal"],
            &["A", "t", "--origin", "on a,b proposal"],
            &["A", "t", "--origin", "enforced", "--origin", "enforced"],
            &["A", "t", "--other"],
        ] {
            let err = composed(bad).expect_err(&format!("{:?} was captured", bad));
            assert_eq!(err.status(), 2, "{:?}", bad);
        }
        assert!(operands(CLOSED, "", &argv(&["A", "r", "--origin", "enforced"])).is_err());
    }

    #[test]
    fn the_state_is_the_last_line_for_a_name() {
        let a = "- direction: **A** (2026-01-02): t\n";
        assert_eq!(names(a), ["A"]);
        assert_eq!(names(&format!("{}- landed: **a** in x.md\n", a)), [""; 0]);
        assert_eq!(names(&format!("{}- closed: **A**: withdrawn\n", a)), [""; 0]);
        assert_eq!(names(&format!("{}- landed: **A** in x.md\n- direction: **a** (2026-01-03): t2\n", a)), ["a"]);
        let revised = format!("{}- direction: **B** (2026-01-02): t\n- direction: **A** (2026-01-03, enforced): t2\n", a);
        let open = open(&revised);
        assert_eq!(open.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["B", "A"]);
        assert_eq!((open[1].date.as_str(), open[1].origin.as_deref()), ("2026-01-03", Some("enforced")));
    }

    #[test]
    fn the_listing_puts_open_ones_first_and_leaves_a_disposed_segment_out() {
        let seg = |key: &str, body: &str| format!("## lead-journal opened after {}\n{}", key, body);
        let d = |name: &str| format!("- direction: **{}** (2026-01-02, enforced): t\n", name);
        let first = seg("a", &format!("{}{}{}- landed: **A** in docs/x.md\n", d("A"), d("B"), d("C")));
        let second = seg("b", &format!("- closed: **c**: withdrawn\n{}", d("D")));
        assert_eq!(
            listing(&format!("{}{}", first, second)),
            "direction open: **B** (2026-01-02, enforced): t\n\
             direction open: **D** (2026-01-02, enforced): t\n\
             direction landed in docs/x.md: **A** (2026-01-02, enforced)\n\
             direction closed: **C** (2026-01-02, enforced)\n"
        );
        let disposed = seg("a", &format!("{}- closed: **E**: r\nDISPOSED\n", d("E")));
        assert_eq!(listing(&format!("{}{}", disposed, seg("b", &d("F")))), "direction open: **F** (2026-01-02, enforced): t\n");
        for silent in ["", "prose\n", disposed.as_str(), "## lead-journal opened after k\n## roster\nprose\n"] {
            assert_eq!(listing(silent), "", "{}", silent);
        }
    }

    #[test]
    fn a_direction_captured_again_belongs_to_the_later_segment() {
        let a = "- direction: **A** (2026-01-02): t\n";
        let at = |segs: &[&str]| ledger(segs).iter().map(|e| (e.segment, e.state.clone())).collect::<Vec<_>>();
        assert_eq!(at(&[a, a]), [(1, State::Open)]);
        assert_eq!(at(&[a, "- landed: **A** in x.md\n"]), [(0, State::Landed("x.md".to_string()))]);
    }

    #[test]
    fn a_line_outside_the_grammar_is_prose() {
        for prose in [
            "direction: **A** (2026-01-02): t",
            "  - direction: **A** (2026-01-02): t",
            "- direction: **A** (2026-13-02): t",
            "- direction: **A**: t",
            "- direction: ** ** (2026-01-02): t",
            "- direction: A (2026-01-02): t",
        ] {
            assert!(names(prose).is_empty(), "{}", prose);
        }
        for prose in ["- landed: **A**", "- landed: **A** in  ", "- closed: **A** withdrawn", "- closed: **A**: "] {
            assert_eq!(names(&format!("- direction: **A** (2026-01-02): t\n{}\n", prose)), ["A"], "{}", prose);
        }
    }

    #[test]
    fn a_name_with_no_open_direction_is_refused_naming_the_open_ones() {
        let text = "- direction: **One  two** (2026-01-02): t\n- direction: **B** (2026-01-02): t\n- closed: **B**: r\n";
        assert_eq!(named(text, "ONE two").unwrap().name, "One two");
        let err = named(text, "b").expect_err("a closed direction was found open");
        assert!(err.message.contains("**One two**") && err.status() == 2, "{}", err.message);
    }

    fn check(d: &Captured, text: &str) -> Result<(), Option<Vec<String>>> {
        missing(d, &direction_entries::flat_units("x.md", text))
    }

    #[test]
    fn one_unit_holds_the_name_the_date_and_the_origin() {
        let d = composed(&["Push `cadence`", "--origin", "on lead proposal", "t"]).unwrap();
        for held in [
            "- **Push cadence** (`class, 2026-01-02, on lead proposal`): text",
            "1. other\n2. **push\n   CADENCE** (class, 2026-01-02,\n   on lead proposal): text",
            "Prose on the push cadence, class, 2026-01-02, on lead proposal, in a paragraph.",
        ] {
            assert_eq!(check(&d, held), Ok(()), "{}", held);
        }
        for absent in [
            "- **Push cadences** (class, 2026-01-02, on lead proposal): text",
            "```\n- **Push cadence** (class, 2026-01-02, on lead proposal): text\n```",
            "",
        ] {
            assert_eq!(check(&d, absent), Err(None), "{}", absent);
        }
        let lacks = |text: &str| check(&d, text).unwrap_err().unwrap().join(" and ");
        assert_eq!(lacks("- **Push cadence** (class, 2026-01-01, on lead proposal): t"), "date 2026-01-02");
        assert_eq!(lacks("- **Push cadence** (class, 2026-01-02, enforced): t"), "origin 'on lead proposal'");
        assert_eq!(
            lacks("- **Push cadence**: t\n- other (class, 2026-01-02, on lead proposal): t"),
            "date 2026-01-02 and origin 'on lead proposal'"
        );
    }

    #[test]
    fn a_direction_captured_without_an_origin_lands_beside_any() {
        let d = composed(&["A", "t"]).unwrap();
        assert_eq!(check(&d, "- **A** (class, 2026-01-02, enforced): t"), Ok(()));
        assert_eq!(check(&d, "- **A** (class, 2026-01-02): t"), Ok(()));
    }

    #[test]
    fn the_mark_waits_for_the_last_segments_open_directions() {
        let seg = "## lead-journal opened after k\n- direction: **A** (2026-01-02): t\n";
        let err = disposal_refusal(seg, "all done\nDISPOSED\n\n").expect_err("the mark was admitted over an open direction");
        assert!(err.contains("**A**") && err.contains(LANDED) && err.contains(CLOSED), "{}", err);
        assert!(disposal_refusal(seg, "not DISPOSED\n").is_ok());
        assert!(disposal_refusal(seg, "DISPOSED\nmore\n").is_ok());
        assert!(disposal_refusal(seg, "- closed: **A**: withdrawn\nDISPOSED\n").is_ok());
        assert!(disposal_refusal("## lead-journal opened after k\nprose\n", "DISPOSED\n").is_ok());
        assert!(disposal_refusal("", "- direction: **B** (2026-01-02): t\nDISPOSED\n").is_err());
    }

    #[test]
    fn the_mark_is_judged_on_the_bytes_the_file_will_hold() {
        let unclosed = "## lead-journal opened after k\n- direction: **Q** (2026-01-02): t";
        assert!(disposal_refusal(unclosed, "- closed: **Q**: r\nDISPOSED\n").is_err(), "a joined line ended Q");
        assert!(disposal_refusal(unclosed, "DISPOSED\n").is_err());
        assert!(disposal_refusal(unclosed, "\n- closed: **Q**: r\nDISPOSED\n").is_ok());
        assert!(disposal_refusal("## lead-journal opened after k\nunclosed", "DISPOSED\n").is_ok());
    }
}
