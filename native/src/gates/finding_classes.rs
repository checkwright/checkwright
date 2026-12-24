// spec: lifecycle-kit/SPEC.md §check-finding-classes — the ledger and the disposition record in
// their grammar, every `rule` file tracked, every `task` slug a live or closed task, and under
// `block` no class held
use crate::emit::kpi::civil_days;
use crate::exit::{self, Fault};
use crate::gates::audit_roster::word;
use crate::{listing, queue, spec, walk};
use std::collections::BTreeMap;

const NAME: &str = "check-finding-classes";
const CITATION: &str = "lifecycle-kit/SPEC.md §The finding-class ledger";
const RECORD_HEADER: &str =
    "# contract: lifecycle-kit/SPEC.md §The finding-class ledger — <YYYY-MM-DD> <class> rule <file>|task <slug>|discard <reason> — <note>";
const SEP: &str = " — ";
const REMEDY: &str = "rule <file>, task <slug> or discard <reason>";

pub struct Config {
    pub classes: Vec<String>,
    pub threshold: Option<usize>,
    pub window: Option<i64>,
    pub block: bool,
}

pub struct Finding<'a> {
    pub day: i64,
    pub class: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Kind<'a> {
    Rule(&'a str),
    Task(&'a str),
    Discard,
}

pub struct Disposition<'a> {
    pub line: usize,
    pub day: i64,
    pub class: &'a str,
    pub kind: Kind<'a>,
}

pub struct Hold<'a> {
    pub class: &'a str,
    pub count: usize,
    pub since: Option<i64>,
}

// spec: lifecycle-kit/SPEC.md §The finding-class ledger — both files open with a `# contract:`
// header citing the section; the records are every later non-blank line, numbered from one
fn records<'a>(path: &str, text: &'a str, faults: &mut Vec<String>, record: bool) -> Vec<(usize, &'a str)> {
    let mut lines = text.lines().enumerate();
    let header = lines.next().map(|(_, l)| l.trim_end()).unwrap_or("");
    let cites = header
        .strip_prefix("# contract: ")
        .and_then(|h| h.strip_prefix(CITATION))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(" —"));
    if record && header != RECORD_HEADER {
        faults.push(format!("  {}:1: [header] the disposition record opens with {}", path, RECORD_HEADER));
    } else if !record && !cites {
        faults.push(format!("  {}:1: [header] no '# contract:' header citing {}", path, CITATION));
    }
    lines.filter(|(_, l)| !l.trim().is_empty()).map(|(i, l)| (i + 1, l)).collect()
}

fn day(tok: &str) -> Option<i64> {
    queue::is_calendar_date(tok).then(|| civil_days(tok)).flatten()
}

// spec: lifecycle-kit/SPEC.md §The finding-class ledger — the class grammar, and the closed set
// where one is configured; the error names the field
fn class_fault(class: &str, cfg: &Config) -> Option<String> {
    if !word(class) {
        Some(format!("[class] '{}' is off the grammar [a-z][a-z0-9-]*", class))
    } else if !cfg.classes.is_empty() && !cfg.classes.iter().any(|c| c == class) {
        Some(format!("[class] '{}' is not in LIFECYCLE_KIT_FINDING_CLASSES", class))
    } else {
        None
    }
}

// spec: lifecycle-kit/SPEC.md §The finding-class ledger — `<date> TAB <class> TAB <location> [TAB
// <note>]`, each field non-empty
pub fn finding<'a>(line: &'a str, cfg: &Config) -> Result<Finding<'a>, String> {
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() != 3 && f.len() != 4 {
        return Err(format!("[fields] {} tab-separated field(s) — a finding has 3 or 4", f.len()));
    }
    let day = day(f[0]).ok_or_else(|| format!("[date] '{}' is not a calendar YYYY-MM-DD", f[0]))?;
    if let Some(e) = class_fault(f[1], cfg) {
        return Err(e);
    }
    if f[2].trim().is_empty() {
        return Err("[location] the location field is empty".to_string());
    }
    if f.get(3).is_some_and(|n| n.trim().is_empty()) {
        return Err("[note] the fourth field is present and empty".to_string());
    }
    Ok(Finding { day, class: f[1] })
}

// spec: lifecycle-kit/SPEC.md §The finding-class ledger — `<date> <class> rule <file>|task
// <slug>|discard <reason> — <note>`, the argument and the note each non-empty
pub fn disposition<'a>(line: &'a str, n: usize, cfg: &Config) -> Result<Disposition<'a>, String> {
    let (head, note) = line.split_once(SEP).ok_or("[note] no ' — ' before the note")?;
    if note.trim().is_empty() {
        return Err("[note] the note after ' — ' is empty".to_string());
    }
    let mut it = head.splitn(4, ' ');
    let (date, class, kind, arg) = (it.next().unwrap_or(""), it.next(), it.next(), it.next());
    let day = day(date).ok_or_else(|| format!("[date] '{}' is not a calendar YYYY-MM-DD", date))?;
    let class = class.ok_or("[class] no class after the date")?;
    if let Some(e) = class_fault(class, cfg) {
        return Err(e);
    }
    let arg = arg.map(str::trim).filter(|a| !a.is_empty());
    let kind = match (kind, arg) {
        (Some("rule"), Some(f)) => Kind::Rule(f),
        (Some("task"), Some(s)) if !s.contains(char::is_whitespace) => Kind::Task(s),
        (Some("task"), Some(s)) => return Err(format!("[task] '{}' is not one slug", s)),
        (Some("discard"), Some(_)) => Kind::Discard,
        (Some(k @ ("rule" | "task" | "discard")), None) => return Err(format!("[{}] the {} kind names nothing", k, k)),
        (k, _) => {
            return Err(format!("[kind] '{}' is none of rule, task or discard", k.unwrap_or("")));
        }
    };
    Ok(Disposition { line: n, day, class, kind })
}

// spec: lifecycle-kit/SPEC.md §The finding-class ledger — a class's count is its findings after its
// newest disposition, inside the window anchored to the ledger's newest date; held at the threshold
pub fn holds<'a>(findings: &[Finding<'a>], disps: &[Disposition<'_>], cfg: &Config) -> Vec<Hold<'a>> {
    let Some(threshold) = cfg.threshold else {
        return Vec::new();
    };
    let newest = findings.iter().map(|f| f.day).max();
    let floor = cfg.window.zip(newest).map(|(n, d)| d - n);
    let mut by: BTreeMap<&str, (usize, Option<i64>)> = BTreeMap::new();
    for f in findings {
        let since = disps.iter().filter(|d| d.class == f.class).map(|d| d.day).max();
        let e = by.entry(f.class).or_insert((0, since));
        if since.map_or(true, |s| f.day > s) && floor.map_or(true, |fl| f.day >= fl) {
            e.0 += 1;
        }
    }
    by.into_iter()
        .filter(|(_, (c, _))| *c >= threshold)
        .map(|(class, (count, since))| Hold { class, count, since })
        .collect()
}

fn iso(d: i64) -> String {
    crate::emit::kpi::iso_day(d)
}

fn hold_line(ledger: &str, record: &str, h: &Hold<'_>, cfg: &Config, newest: Option<i64>) -> String {
    let window = match (cfg.window, newest) {
        (Some(n), Some(d)) => format!("{} days to {}", n, iso(d)),
        _ => "off".to_string(),
    };
    let since = h.since.map_or_else(|| "with no disposition".to_string(), |s| format!("after the disposition of {}", iso(s)));
    format!(
        "  {}: [held] class '{}' counts {} finding(s) {}, threshold {}, window {} — append a disposition for it to {}: {}",
        ledger,
        h.class,
        h.count,
        since,
        cfg.threshold.unwrap_or(0),
        window,
        record,
        REMEDY
    )
}

// spec: lifecycle-kit/SPEC.md §Layout and configuration — the mode, class set, threshold and window
// the kit's table validated, read by name
fn config() -> Result<Config, Fault> {
    Ok(Config {
        classes: walk::knob_array("LIFECYCLE_KIT_FINDING_CLASSES").map_err(Fault::refused)?,
        threshold: spec::knob_int_or_off("LIFECYCLE_KIT_FINDING_THRESHOLD")?,
        window: spec::knob_int_or_off("LIFECYCLE_KIT_FINDING_WINDOW_DAYS")?.map(|n| n as i64),
        block: walk::knob_refused("LIFECYCLE_KIT_FINDING_MODE")? == "block",
    })
}

// spec: lifecycle-kit/SPEC.md §check-finding-classes — every `rule` file in the index, read through
// the one tracked listing, each pathspec literal
fn untracked<'a>(rules: &[&'a str]) -> Result<Vec<&'a str>, Fault> {
    if rules.is_empty() {
        return Ok(Vec::new());
    }
    match walk::toplevel_opt() {
        Ok(Some(_)) => {}
        Ok(None) => return Err(Fault::refused("not a git repository — a 'rule' disposition names a tracked file")),
        Err(e) => return Err(Fault::tool(e)),
    }
    let specs: Vec<String> = rules.iter().map(|r| format!(":(literal){}", r)).collect();
    let refs: Vec<&str> = specs.iter().map(String::as_str).collect();
    let listed = listing::tracked(None, &refs).map_err(|r| Fault::tool(format!("the index could not be read: {}", r.text())))?;
    Ok(rules.iter().copied().filter(|r| !listed.iter().any(|l| l == r)).collect())
}

// spec: lifecycle-kit/SPEC.md §check-finding-classes — a `task` slug resolves through the lookup
// command where one is set, else the shared queue adapter's live and done slug lists
fn unresolved<'a>(tasks: &[&'a str], lookup: Option<&spec::TaskLookup>) -> Result<(String, Vec<&'a str>), Fault> {
    if tasks.is_empty() {
        return Ok((String::new(), Vec::new()));
    }
    if let Some(lookup) = lookup {
        let mut lost = Vec::new();
        for t in tasks.iter().copied() {
            if lookup.resolve(t)? == spec::Task::Unknown {
                lost.push(t);
            }
        }
        return Ok((lookup.source(), lost));
    }
    let path = walk::knob_refused("LIFECYCLE_KIT_QUEUE_FILE")?;
    let text = exit::read_configured(&path, "queue file (LIFECYCLE_KIT_QUEUE_FILE)")?;
    let sec = queue::Sections::with_done().map_err(Fault::refused)?;
    let mut known = queue::live_slugs(&text, &sec);
    known.extend(queue::done_slugs(&text, &sec));
    Ok((path, tasks.iter().copied().filter(|t| !known.iter().any(|k| k == t)).collect()))
}

fn judge() -> Result<i32, Fault> {
    let ledger = walk::knob_refused("LIFECYCLE_KIT_FINDING_LEDGER_FILE")?;
    if ledger.is_empty() {
        println!("FINDING-CLASSES: clean (not applicable: LIFECYCLE_KIT_FINDING_LEDGER_FILE is empty — no finding-class ledger)");
        return Ok(0);
    }
    let cfg = config()?;
    let text = exit::read_configured(&ledger, "finding-class ledger (LIFECYCLE_KIT_FINDING_LEDGER_FILE)")?;
    let record = walk::knob_refused("LIFECYCLE_KIT_FINDING_DISPOSITION_FILE")?;
    let rtext = exit::read_optional(&record, "disposition record (LIFECYCLE_KIT_FINDING_DISPOSITION_FILE)")?;

    let mut faults: Vec<String> = Vec::new();
    let mut findings: Vec<Finding<'_>> = Vec::new();
    for (n, line) in records(&ledger, &text, &mut faults, false) {
        match finding(line, &cfg) {
            Ok(f) => findings.push(f),
            Err(e) => faults.push(format!("  {}:{}: {}", ledger, n, e)),
        }
    }
    let mut disps: Vec<Disposition<'_>> = Vec::new();
    if let Some(rt) = rtext.as_deref() {
        for (n, line) in records(&record, rt, &mut faults, true) {
            match disposition(line, n, &cfg) {
                Ok(d) => disps.push(d),
                Err(e) => faults.push(format!("  {}:{}: {}", record, n, e)),
            }
        }
    }
    let rules: Vec<&str> = disps.iter().filter_map(|d| if let Kind::Rule(f) = d.kind { Some(f) } else { None }).collect();
    let tasks: Vec<&str> = disps.iter().filter_map(|d| if let Kind::Task(s) = d.kind { Some(s) } else { None }).collect();
    let lost = untracked(&rules)?;
    let lookup = spec::gate_task_lookup(".")?;
    let (source, orphans) = unresolved(&tasks, lookup.as_ref())?;
    for d in &disps {
        match d.kind {
            Kind::Rule(f) if lost.contains(&f) => {
                faults.push(format!("  {}:{}: [rule] '{}' is not a tracked file", record, d.line, f));
            }
            Kind::Task(s) if orphans.contains(&s) => {
                let unasked = if lookup.is_some() { spec::unasked(s) } else { "" };
                faults.push(format!("  {}:{}: [task] '{}' names no live or done entry in {}{}", record, d.line, s, source, unasked));
            }
            _ => {}
        }
    }

    let newest = findings.iter().map(|f| f.day).max();
    let held: Vec<String> = holds(&findings, &disps, &cfg).iter().map(|h| hold_line(&ledger, &record, h, &cfg, newest)).collect();
    let red_holds = if cfg.block { held.len() } else { 0 };
    if !cfg.block {
        for h in &held {
            eprintln!("{}: advisory: {}", NAME, h.trim_start());
        }
    }
    if faults.is_empty() && red_holds == 0 {
        println!(
            "FINDING-CLASSES: clean ({} finding(s) in {}, {} disposition(s), {} class(es) held, mode {})",
            findings.len(),
            ledger,
            disps.len(),
            held.len(),
            if cfg.block { "block" } else { "advise" }
        );
        return Ok(0);
    }
    println!("{}: {} finding(s) over {} and {}:", NAME, faults.len() + red_holds, ledger, record);
    for f in &faults {
        println!("{}", f);
    }
    if cfg.block {
        for h in &held {
            println!("{}", h);
        }
    }
    if !faults.is_empty() {
        println!("  help: fix each named line to its file's grammar ({}): a finding is '<YYYY-MM-DD> TAB <class> TAB <location> [TAB <note>]'; a disposition is '<YYYY-MM-DD> <class> {} — <note>', its rule file tracked and its task slug {}. A malformed line drops out of the count, so the grammar is never only advised.", CITATION, REMEDY, if lookup.is_some() { "a live or closed task" } else { "a live or done queue entry" });
    }
    if red_holds > 0 {
        println!("  help: under LIFECYCLE_KIT_FINDING_MODE=block a held class owes a disposition — append one line per held class to {}, dated today: '<YYYY-MM-DD> <class> rule <file> — <note>' where a tracked file now holds the class, 'task <slug>' for the queue entry filed to answer it, or 'discard <reason>'.", record);
    }
    Ok(1)
}

pub fn run(args: &[String]) -> i32 {
    if let Some(a) = args.iter().find(|a| !a.is_empty()) {
        eprintln!("{}: unexpected argument '{}' — the gate reads its files from the LIFECYCLE_KIT_FINDING_* knobs", NAME, a);
        return exit::USAGE;
    }
    exit::finish(NAME, judge())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(threshold: Option<usize>, window: Option<i64>) -> Config {
        Config { classes: Vec::new(), threshold, window, block: true }
    }

    // spec: lifecycle-kit/SPEC.md §The finding-class ledger — a header cites this section of this
    // document, and the disposition record opens with the spelled line
    #[test]
    fn a_header_citing_another_document_is_a_fault() {
        let faults = |text: &str, record: bool| {
            let mut f = Vec::new();
            records("f", text, &mut f, record);
            f.len()
        };
        let ledger = format!("# contract: {} — a tail\nrow\n", CITATION);
        assert_eq!(faults(&ledger, false), 0);
        assert_eq!(faults(&format!("# contract: {}\n", CITATION), false), 0);
        assert_eq!(faults("# contract: unrelated.md §The finding-class ledger\n", false), 1);
        assert_eq!(faults(&format!("# contract: {}x\n", CITATION), false), 1);
        assert_eq!(faults(&format!("{}\nrow\n", RECORD_HEADER), true), 0);
        assert_eq!(faults(&format!("# contract: {} — a tail\n", CITATION), true), 1);
        assert_eq!(faults("", true), 1);
    }

    #[test]
    fn each_ledger_field_fault_is_named() {
        let closed = Config { classes: vec!["stale-count".to_string()], ..cfg(Some(3), None) };
        for (line, field) in [
            ("2026-01-01\tstale-count", "[fields]"),
            ("2026-01-01\tstale-count\ta\tb\tc", "[fields]"),
            ("2026-02-30\tstale-count\tdocs/a.md", "[date]"),
            ("2026-01-01\tStale\tdocs/a.md", "[class]"),
            ("2026-01-01\tdead-link\tdocs/a.md", "not in LIFECYCLE_KIT_FINDING_CLASSES"),
            ("2026-01-01\tstale-count\t ", "[location]"),
            ("2026-01-01\tstale-count\tdocs/a.md\t", "[note]"),
        ] {
            let err = finding(line, &closed).err().unwrap_or_else(|| panic!("accepted: {}", line));
            assert!(err.contains(field), "{} -> {}", line, err);
        }
        assert!(finding("2026-01-01\tstale-count\tdocs/a.md\twhy", &closed).is_ok());
    }

    #[test]
    fn each_disposition_field_fault_is_named() {
        let c = cfg(Some(3), None);
        for (line, field) in [
            ("2026-01-01 x rule a.md", "[note]"),
            ("2026-01-01 x rule a.md — ", "[note]"),
            ("2026-13-01 x rule a.md — n", "[date]"),
            ("2026-01-01 X rule a.md — n", "[class]"),
            ("2026-01-01 x adopt a.md — n", "[kind]"),
            ("2026-01-01 x rule — n", "[rule]"),
            ("2026-01-01 x task two words — n", "[task]"),
            ("2026-01-01 x discard — n", "[discard]"),
        ] {
            let err = disposition(line, 2, &c).err().unwrap_or_else(|| panic!("accepted: {}", line));
            assert!(err.contains(field), "{} -> {}", line, err);
        }
        let d = disposition("2026-01-01 x discard not worth it — n", 2, &c).unwrap();
        assert_eq!(d.kind, Kind::Discard);
        assert_eq!(disposition("2026-01-01 x task some-slug — n", 2, &c).unwrap().kind, Kind::Task("some-slug"));
    }

    fn led(lines: &[&'static str]) -> Vec<Finding<'static>> {
        let c = cfg(None, None);
        lines.iter().map(|l| finding(l, &c).unwrap()).collect()
    }

    #[test]
    fn a_disposition_restarts_its_class_count_from_its_own_date() {
        let f = led(&["2026-01-01\tx\ta", "2026-01-02\tx\ta", "2026-01-03\tx\ta", "2026-01-04\tx\ta"]);
        assert_eq!(holds(&f, &[], &cfg(Some(3), None))[0].count, 4);
        let d = vec![disposition("2026-01-02 x discard r — n", 2, &cfg(None, None)).unwrap()];
        assert!(holds(&f, &d, &cfg(Some(3), None)).is_empty());
        assert_eq!(holds(&f, &d, &cfg(Some(2), None))[0].count, 2);
        assert!(holds(&f, &d, &cfg(None, None)).is_empty());
    }

    #[test]
    fn the_window_is_anchored_to_the_ledger_s_newest_date() {
        let f = led(&["2026-01-01\tx\ta", "2026-01-10\tx\ta", "2026-01-11\tx\ta", "2026-03-01\ty\ta"]);
        assert!(holds(&f, &[], &cfg(Some(3), Some(60))).len() == 1);
        assert!(holds(&f, &[], &cfg(Some(2), Some(30))).is_empty());
        let h = holds(&f, &[], &cfg(Some(2), Some(50)));
        assert_eq!((h[0].class, h[0].count), ("x", 2));
    }

    #[test]
    fn a_missing_header_is_named_and_the_records_still_read() {
        let mut faults = Vec::new();
        let r = records("l", "2026-01-01\tx\ta\n\n2026-01-02\tx\ta\n", &mut faults, false);
        assert_eq!(faults.len(), 1);
        assert_eq!(r, vec![(3, "2026-01-02\tx\ta")]);
        faults.clear();
        let r = records("l", "# contract: lifecycle-kit/SPEC.md §The finding-class ledger\n2026-01-01\tx\ta\n", &mut faults, false);
        assert!(faults.is_empty());
        assert_eq!(r.len(), 1);
    }
}
