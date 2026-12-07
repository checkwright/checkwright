// spec: lifecycle-kit/SPEC.md §The filing arm — one findings record's findings, each filed through
// the consumer's command or the gap inbox, or reported below the floor
use crate::exit::{self, Fault};
use crate::gates::audit_findings::{self, Cite, Record};
use crate::gates::audit_roster;
use crate::{proc, programs, stages, walk};

pub const KNOBS: &[&str] = &[
    "LIFECYCLE_KIT_AUDIT_SEVERITIES",
    "LIFECYCLE_KIT_AUDIT_FILE_FLOOR",
    "LIFECYCLE_KIT_AUDIT_FILE_CMD",
    "LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT",
    "LIFECYCLE_KIT_AUDIT_VERDICTS",
    "LIFECYCLE_KIT_AUDIT_ROSTER_FILE",
    "LIFECYCLE_KIT_GAP_INBOX_FILE",
    "LIFECYCLE_KIT_STAGES",
];

const TAG: &str = "audit-file";
const USAGE: &str = "usage: --audit-file <findings record>\n  files each finding of one record through LIFECYCLE_KIT_AUDIT_FILE_CMD, else the gap inbox";

// spec: lifecycle-kit/SPEC.md §The filing arm — the router: every cite filed unless its severity
// ranks under the floor; returns the filed and the reported cites' indexes, in record order
pub(crate) fn route(cites: &[Cite], severities: &[String], floor: &str) -> (Vec<usize>, Vec<usize>) {
    let bar = severities.iter().position(|s| s == floor);
    (0..cites.len()).partition(|&i| match (bar, audit_findings::severity(&cites[i].note, severities)) {
        (Some(b), Some(r)) => r >= b,
        _ => true,
    })
}

// spec: lifecycle-kit/SPEC.md §The filing arm — a gap bullet's prose, the record's rev cut to twelve
pub(crate) fn prose(class: &str, rev: &str, c: &Cite) -> String {
    format!("audit {}: {}:{} {} (rev {})", class, c.path, c.at, c.note, rev.get(..12).unwrap_or(rev))
}

fn carries(inbox: &str, prose: &str) -> bool {
    let tail = format!(" — {}", prose);
    inbox.lines().any(|l| l.starts_with("- ") && l.trim_end().ends_with(&tail))
}

// spec: lifecycle-kit/SPEC.md §The filing arm — A and B as check-audit-findings reads them, the
// verdict against the class's declared set where the roster reads, else the default set
fn refusals(rec: &Record, found: Vec<(usize, String)>, severities: &[String]) -> Result<Vec<(usize, String)>, Fault> {
    let mut found = found;
    let default_set = walk::knob_array("LIFECYCLE_KIT_AUDIT_VERDICTS").map_err(Fault::refused)?;
    let roster = walk::knob_scalar("LIFECYCLE_KIT_AUDIT_ROSTER_FILE").map_err(Fault::refused)?;
    let declared = match (roster.is_empty(), &rec.class) {
        (false, Some((c, _))) => match std::fs::read(&roster) {
            Ok(b) => {
                let stage_roster = stages::stages().map_err(Fault::refused)?;
                let r = audit_roster::read(&String::from_utf8_lossy(&b), &stage_roster);
                r.blocks.iter().find(|b| b.class() == Some(c.as_str())).and_then(|b| b.verdicts())
            }
            Err(_) => None,
        },
        _ => None,
    };
    let (set, from) = match &declared {
        Some(v) => (v.as_slice(), "its class's verdicts set"),
        None => (default_set.as_slice(), "LIFECYCLE_KIT_AUDIT_VERDICTS"),
    };
    found.extend(audit_findings::verdict_in(rec, set, from));
    found.extend(audit_findings::severities_in(rec, severities));
    found.sort_by_key(|x| x.0);
    Ok(found)
}

struct Filer {
    cmd: Vec<String>,
    secs: u64,
    root: String,
    inbox: Option<(String, String)>,
}

impl Filer {
    fn file(&self, class: &str, rev: &str, c: &Cite) -> Result<bool, Fault> {
        let at = format!("{}:{}", c.path, c.at);
        if let Some((path, spelled)) = &self.inbox {
            let p = prose(class, rev, c);
            let text = match std::fs::read(path) {
                Ok(b) => String::from_utf8_lossy(&b).into_owned(),
                Err(e) if exit::names_nothing(&e) => String::new(),
                Err(e) => return Err(Fault::input(format!("the gap inbox {} is not readable: {}", spelled, e))),
            };
            if carries(&text, &p) {
                return Ok(false);
            }
            super::file_gap::append_bullet(std::path::Path::new(path), spelled, &p)?;
            return Ok(true);
        }
        let failed = |what: String| Fault::tool(format!("LIFECYCLE_KIT_AUDIT_FILE_CMD {} for {} — stopped; the findings filed before it stand", what, at));
        let mut args: Vec<&str> = self.cmd[1..].iter().map(String::as_str).collect();
        args.extend([class, rev, at.as_str(), c.note.as_str()]);
        let prog = programs::Program::consumer("LIFECYCLE_KIT_AUDIT_FILE_CMD", self.cmd[0].as_str());
        let done = proc::run_bounded_capture(&prog, &args, self.secs, &[], Some(std::path::Path::new(&self.root)))
            .map_err(|e| failed(format!("could not run: {}", e)))?;
        match done {
            None => Err(failed(format!("outlived its {}-second bound (LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT) and was killed", self.secs))),
            Some((0, _)) => Ok(true),
            Some((code, out)) => Err(failed(format!("exited {}, printing '{}'", code, String::from_utf8_lossy(&out).trim_end()))),
        }
    }
}

fn filer() -> Result<Filer, Fault> {
    let cmd = walk::knob_array("LIFECYCLE_KIT_AUDIT_FILE_CMD").map_err(Fault::refused)?;
    let secs = walk::knob_scalar("LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT")
        .map_err(Fault::refused)?
        .parse::<u64>()
        .ok()
        .filter(|s| *s > 0)
        .ok_or_else(|| Fault::refused("LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT is not a positive integer"))?;
    let root = match walk::toplevel_opt() {
        Ok(Some(r)) => r,
        Ok(None) => ".".to_string(),
        Err(e) => return Err(Fault::tool(e)),
    };
    if !cmd.is_empty() {
        return Ok(Filer { cmd, secs, root, inbox: None });
    }
    if walk::knob_scalar("LIFECYCLE_KIT_GAP_INBOX_FILE").map_err(Fault::refused)?.is_empty() {
        return Err(Fault::refused(
            "LIFECYCLE_KIT_GAP_INBOX_FILE is empty and LIFECYCLE_KIT_AUDIT_FILE_CMD is unset — the findings have nowhere to go",
        ));
    }
    super::file_survey::refuse_in_linked_worktree("LIFECYCLE_KIT_GAP_INBOX_FILE")?;
    let inbox = super::file_survey::anchored_fault("LIFECYCLE_KIT_GAP_INBOX_FILE")?;
    Ok(Filer { cmd, secs, root, inbox: Some(inbox) })
}

fn run_with(args: &[String]) -> Result<String, Fault> {
    let [record] = args else {
        return Err(Fault::usage(USAGE));
    };
    if record.starts_with('-') {
        return Err(Fault::usage(USAGE));
    }
    let text = std::fs::read(record)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| Fault::input(format!("record not readable: {}: {}", record, e)))?;
    let severities = walk::knob_array("LIFECYCLE_KIT_AUDIT_SEVERITIES").map_err(Fault::refused)?;
    let floor = walk::knob_scalar("LIFECYCLE_KIT_AUDIT_FILE_FLOOR").map_err(Fault::refused)?;
    let (rec, found) = audit_findings::read(&text);
    let Some(rec) = rec else {
        let why: Vec<String> = found.iter().map(|(l, m)| format!("{}:{}: {}", record, l, m)).collect();
        return Err(Fault::refused(format!("check-audit-findings refuses the record:\n  {}", why.join("\n  "))));
    };
    let found = refusals(&rec, found, &severities)?;
    if !found.is_empty() {
        let why: Vec<String> = found.iter().map(|(l, m)| format!("{}:{}: {}", record, l, m)).collect();
        return Err(Fault::refused(format!(
            "check-audit-findings refuses the record, so nothing is filed:\n  {}",
            why.join("\n  ")
        )));
    }
    let class = rec.class.as_ref().map(|c| c.0.clone()).unwrap_or_default();
    let rev = rec.rev.as_ref().map(|r| r.0.clone()).unwrap_or_default();
    let (filed, reported) = route(&rec.cites, &severities, &floor);
    let filer = if filed.is_empty() { None } else { Some(filer()?) };
    let mut out = String::new();
    let mut count = 0usize;
    for i in &filed {
        let c = &rec.cites[*i];
        if filer.as_ref().expect("a filer for a filed finding").file(&class, &rev, c).map_err(|f| f.with_stdout(out.trim_end()))? {
            out.push_str(&format!("filed: {} {}:{}\n", class, c.path, c.at));
            count += 1;
        } else {
            out.push_str(&format!("already filed: {} {}:{}\n", class, c.path, c.at));
        }
    }
    for i in &reported {
        let c = &rec.cites[*i];
        out.push_str(&format!("report: {} {}:{} {}\n", class, c.path, c.at, c.note));
    }
    out.push_str(&format!("{}: {} filed, {} reported\n", TAG, count, reported.len()));
    Ok(out)
}

pub fn run(args: &[String]) -> i32 {
    match run_with(args) {
        Ok(out) => {
            print!("{}", out);
            0
        }
        Err(e) => {
            if let Some(o) = e.stdout.as_deref().filter(|o| !o.is_empty()) {
                println!("{}", o);
            }
            eprintln!("{}: {}", TAG, e.message);
            e.status()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cites(notes: &[&str]) -> Vec<Cite> {
        notes.iter().enumerate().map(|(i, n)| Cite { line: i + 5, path: "a.rs".into(), at: i + 1, note: n.to_string() }).collect()
    }

    fn set(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| s.to_string()).collect()
    }

    // spec: lifecycle-kit/SPEC.md §The filing arm — the router over each floor placement
    #[test]
    fn the_router_files_at_or_above_the_floor_and_reports_below() {
        let c = cites(&["low x", "mid y", "high z"]);
        let s = set(&["low", "mid", "high"]);
        assert_eq!(route(&c, &[], ""), (vec![0, 1, 2], vec![]));
        assert_eq!(route(&c, &s, ""), (vec![0, 1, 2], vec![]));
        assert_eq!(route(&c, &s, "low"), (vec![0, 1, 2], vec![]));
        assert_eq!(route(&c, &s, "mid"), (vec![1, 2], vec![0]));
        assert_eq!(route(&c, &s, "high"), (vec![2], vec![0, 1]));
        assert_eq!(route(&cites(&["a note"]), &s, "mid"), (vec![0], vec![]));
        assert_eq!(route(&[], &s, "mid"), (vec![], vec![]));
    }

    // spec: lifecycle-kit/SPEC.md §The filing arm — the bullet prose, and the re-run skip it keys
    #[test]
    fn a_bullet_prose_cuts_the_rev_and_a_carried_prose_is_skipped() {
        let c = &cites(&["high a leak"])[0];
        let p = prose("weekly", "0123456789abcdef0123456789abcdef01234567", c);
        assert_eq!(p, "audit weekly: a.rs:1 high a leak (rev 0123456789ab)");
        assert!(carries(&format!("# contract: x\n- 2026-12-07 — {}\n", p), &p));
        assert!(!carries("# contract: x\n- 2026-12-07 — audit weekly: a.rs:1 other (rev 0123456789ab)\n", &p));
    }
}
