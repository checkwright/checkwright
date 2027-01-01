// spec: drift-kit/SPEC.md §The compaction census — per transcript, the compactions the shared reader
// returns, logged one line each and summarized on stdout.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads consumer knobs,
// and `Arm::Emit` because exit is 0 bar a refusal, so no `1` is load-bearing.
use super::install_evidence::median;
use super::overhead_meter::Target;
use crate::exit::{Fault, Lookup};
use crate::hook::binding::{SUBAGENTS_DIR, TRANSCRIPT_SUFFIX};
use crate::sessions::{between, compactions, key, normalize, Between, Compaction, Scan};

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_METRIC_DIR",
    "DRIFT_KIT_COMPACTION_LOG",
];

pub const USAGE: &str = "usage: --emit compaction-census [--all | transcript.jsonl | session8]\n       \
     --emit compaction-census --split <date>[,<date>...]\n  \
     session8: an eight-character session id, read with its children's transcripts\n  --all: \
     every transcript under DRIFT_KIT_SESSIONS_DIR\n  bare: a top-level session's own \
     transcript and its children's; a delegated session must pass the operand\n  --split: the \
     log's medians before, between and from these UTC days, YYYY-MM-DD and rising; it reads the log alone";

const ALL: &str = "--all";

const SPLIT: &str = "--split";

const NAME: &str = "compaction-census";

fn delegated(name: &str) -> String {
    format!(
        "{0}: a delegated session cannot identify its own transcript — pass it: --emit {0} \
         <transcript.jsonl | session8>\n  help: the usual operand is this session's own stage stamp id.\n",
        name
    )
}

enum Scope {
    All,
    Alone(String),
    Family(Option<String>),
}

// spec: drift-kit/SPEC.md §The compaction census — a `.jsonl` or existing path is read alone, a
// session8 is eight characters of an id, and anything else names no transcript
fn operand(word: &str) -> Option<Scope> {
    if word.ends_with(TRANSCRIPT_SUFFIX) || std::path::Path::new(word).is_file() {
        return Some(Scope::Alone(word.to_string()));
    }
    crate::sessions::is_session8(word).then(|| Scope::Family(Some(word.to_string())))
}

fn scope(name: &str, usage: &str, args: &[String]) -> Result<Scope, Fault> {
    match args {
        [] => Ok(Scope::Family(None)),
        [a] if a == ALL => Ok(Scope::All),
        [a] => operand(a).ok_or_else(|| {
            Fault::usage(format!("{}: '{}' is neither a transcript path, a session8 nor --all\n{}", name, a, usage))
        }),
        _ => Err(Fault::usage(usage)),
    }
}

// spec: drift-kit/SPEC.md §The compaction census — a transcript under `subagents/` is a dispatched
// agent's, keyed by its parent session and itself; any other is a session's own
pub(crate) fn keys(path: &str) -> (String, String) {
    let p = std::path::Path::new(path);
    let parent = p.parent();
    if parent.and_then(|d| d.file_name()).is_some_and(|n| n == SUBAGENTS_DIR) {
        let session = parent
            .and_then(|d| d.parent())
            .and_then(|d| d.file_name())
            .map(|n| normalize(&n.to_string_lossy()))
            .unwrap_or_else(|| "-".to_string());
        return (session, key(path));
    }
    (key(path), "-".to_string())
}

// spec: drift-kit/SPEC.md §The compaction census — a session's transcript with its children's: a
// top-level session's whole `subagents/` dir, a dispatched agent's descendants by their meta edges;
// a `subagents/` dir that is there and cannot be listed is a failure, never a session with no agent
pub(crate) fn family(path: &str, dir: &str) -> Result<Vec<String>, Fault> {
    let mut out = vec![path.to_string()];
    let p = std::path::Path::new(path);
    let sub = p.parent().filter(|d| d.file_name().is_some_and(|n| n == SUBAGENTS_DIR));
    let agents = |d: &str| {
        crate::walk::glob_entries_listed(&format!("{}/*{}", d, TRANSCRIPT_SUFFIX))
            .map_err(|e| Fault::input(format!("cannot list the agents' transcripts in {}: {}", d, e)))
    };
    match sub {
        None => out.extend(agents(&crate::sessions::subagents_dir(path))?),
        Some(sub) => {
            let beside = agents(&sub.display().to_string())?;
            let walk = super::stage_economics::ParentWalk::read(dir);
            out.extend(
                beside
                    .into_iter()
                    .filter(|c| c != path && walk.nearest(c, |x| x == path).is_some()),
            );
        }
    }
    Ok(out)
}

fn dash(n: Option<u64>) -> String {
    n.map_or_else(|| "-".to_string(), |n| n.to_string())
}

fn log_line(session: &str, agent: &str, n: usize, c: &Compaction, b: &Between) -> String {
    let prepared = match c.prepared {
        Some(true) => "yes",
        Some(false) => "no",
        None => "-",
    };
    format!(
        "{} {} {} {} trigger={} pre={} post={} summary={} wait={} prepared={} turns={}",
        c.date.as_deref().unwrap_or("-"),
        session,
        agent,
        n,
        c.trigger,
        dash(c.pre),
        dash(c.post),
        dash(b.summary),
        dash(c.wait),
        prepared,
        b.turns
    )
}

fn summary_line(session: &str, agent: &str, found: &[Compaction]) -> String {
    let count = |w: &str| found.iter().filter(|c| c.trigger == w).count();
    let pre: Vec<String> = found.iter().map(|c| dash(c.pre)).collect();
    format!(
        "{} {} compactions={} auto={} manual={} pre={}\n",
        session,
        agent,
        found.len(),
        count("auto"),
        count("manual"),
        pre.join(",")
    )
}

// spec: drift-kit/SPEC.md §The compaction census — a re-measure replaces each `(session8, agent8)`
// key's lines where its first one stood, and appends a key not yet logged
fn rewritten(existing: &str, fresh: &[((String, String), Vec<String>)]) -> String {
    let key_of = |l: &str| {
        let mut f = l.split(' ').skip(1);
        Some((f.next()?.to_string(), f.next()?.to_string()))
    };
    let mut placed = std::collections::HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for l in existing.lines().filter(|l| !l.is_empty()) {
        match key_of(l).and_then(|k| fresh.iter().find(|(fk, _)| *fk == k)) {
            Some((k, lines)) => {
                if placed.insert(k.clone()) {
                    out.extend(lines.iter().cloned());
                }
            }
            None => out.push(l.to_string()),
        }
    }
    for (k, lines) in fresh {
        if !placed.contains(k) {
            out.extend(lines.iter().cloned());
        }
    }
    out.iter().map(|l| format!("{}\n", l)).collect()
}

fn write_log(log: &str, fresh: &[((String, String), Vec<String>)]) -> Result<(), Fault> {
    let path = std::path::PathBuf::from(crate::walk::capture_path(log));
    let existing = crate::exit::read_optional(&path.display().to_string(), "compaction log")?.unwrap_or_default();
    let next = rewritten(&existing, fresh);
    if next == existing {
        return Ok(());
    }
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    super::rewrite::write_over(&path, next.as_bytes()).map_err(|e| Fault::tool(format!("cannot write {}: {}", log, e)))
}

// spec: drift-kit/SPEC.md §The compaction census — the transcripts an operand names and whether it
// was `--all`, or the report standing in for them where none is read; the failure census reads the same
pub(crate) enum Read {
    Transcripts(Scan, bool),
    Report(String),
}

pub(crate) fn read(name: &str, usage: &str, args: &[String]) -> Result<Read, Fault> {
    resolved(name, scope(name, usage, args)?)
}

// spec: drift-kit/SPEC.md §The manual-operation meter — one word read as an operand of the census,
// none where it is neither a transcript path nor a session8
pub(crate) fn named(name: &str, word: &str) -> Result<Option<Read>, Fault> {
    operand(word).map(|scope| resolved(name, scope)).transpose()
}

fn resolved(name: &str, scope: Scope) -> Result<Read, Fault> {
    let i = super::overhead_meter::inputs()?;
    resolved_in(name, scope, &i)
}

// spec: drift-kit/SPEC.md §The compaction census — no transcript is absent until the place it would
// stand in was read
fn resolved_in(name: &str, scope: Scope, i: &crate::sessions::Inputs) -> Result<Read, Fault> {
    let dir = crate::sessions::sessions_dir(i);
    Ok(match scope {
        Scope::All => Read::Transcripts(crate::sessions::every_transcript_listed(i)?, true),
        Scope::Alone(path) => match crate::exit::lookup(std::path::Path::new(&path)) {
            Lookup::File => Read::Transcripts(Scan::named(vec![path]), false),
            Lookup::Absent => Read::Report(absent(name, &path)),
            Lookup::Unreached(e) => return Err(Fault::input(format!("cannot read the transcript {}: {}", path, e))),
        },
        Scope::Family(given) => match super::overhead_meter::target(given.as_deref(), i) {
            Target::Measure(path, _) => Read::Transcripts(Scan::named(family(&path, &dir)?), false),
            Target::Absent(named) => {
                crate::sessions::listed(i)?;
                Read::Report(absent(name, &named))
            }
            Target::Delegated => Read::Report(delegated(name)),
        },
    })
}

// spec: drift-kit/SPEC.md §The compaction census — `--split` stands alone with one list of rising
// calendar days; `None` is a call without the flag, whose operands the shared grammar reads
fn split_days(args: &[String]) -> Result<Option<Vec<&str>>, Fault> {
    if !args.iter().any(|a| a == SPLIT) {
        return Ok(None);
    }
    let usage = |why: String| Fault::usage(format!("{}: {}\n{}", NAME, why, USAGE));
    let [_, list] = args else {
        return Err(usage(format!("{} takes one list of dates and no other operand", SPLIT)));
    };
    if args[0] != SPLIT {
        return Err(usage(format!("{} takes no operand beside its dates: '{}'", SPLIT, args[0])));
    }
    let days: Vec<&str> = list.split(',').collect();
    if let Some(bad) = days.iter().find(|d| !super::kpi::is_iso_day(d)) {
        return Err(usage(format!("{}: '{}' is no calendar day, YYYY-MM-DD", SPLIT, bad)));
    }
    if let Some(pair) = days.windows(2).find(|p| p[0] >= p[1]) {
        return Err(usage(format!("{}: {} does not come after {}", SPLIT, pair[1], pair[0])));
    }
    Ok(Some(days))
}

#[derive(Default)]
struct Period {
    compactions: usize,
    summary: Vec<i64>,
    post: Vec<i64>,
    wait: Vec<i64>,
}

impl Period {
    fn count(&mut self, readings: &[&str]) {
        self.compactions += 1;
        for (name, into) in [("summary=", &mut self.summary), ("post=", &mut self.post), ("wait=", &mut self.wait)] {
            into.extend(
                readings
                    .iter()
                    .find_map(|r| r.strip_prefix(name))
                    .filter(|v| v.bytes().all(|b| b.is_ascii_digit()))
                    .and_then(|v| v.parse::<i64>().ok()),
            );
        }
    }

    fn line(&mut self, start: &str, end: &str, kind: &str) -> String {
        let middle = |v: &mut Vec<i64>| {
            v.sort_unstable();
            median(v).map_or_else(|| "-".to_string(), |n| n.to_string())
        };
        format!(
            "period={}..{} kind={} compactions={} measured={} summary={} post-measured={} post={} wait-measured={} wait={}\n",
            start,
            end,
            kind,
            self.compactions,
            self.summary.len(),
            middle(&mut self.summary),
            self.post.len(),
            middle(&mut self.post),
            self.wait.len(),
            middle(&mut self.wait)
        )
    }
}

// spec: drift-kit/SPEC.md §The compaction census — the log's text cut at `days`, each period's
// sessions and agents apart, then the row count with the rows no period holds
fn split(text: &str, days: &[&str], log: &str) -> String {
    let rows: Vec<Vec<&str>> =
        text.lines().filter(|l| !l.trim().is_empty()).map(|l| l.split(' ').collect()).collect();
    if rows.is_empty() {
        return format!("{0}: no compaction logged in {1}\n  help: fill the log with --emit {0} {2}\n", NAME, log, ALL);
    }
    let mut periods: Vec<[Period; 2]> = (0..=days.len()).map(|_| Default::default()).collect();
    let mut undated = 0usize;
    for row in &rows {
        match row.as_slice() {
            [day, _, agent, readings @ ..] if super::kpi::is_iso_day(day) => {
                let at = days.iter().filter(|d| *d <= day).count();
                periods[at][usize::from(*agent != "-")].count(readings);
            }
            _ => undated += 1,
        }
    }
    let mut out = String::new();
    for (i, kinds) in periods.iter_mut().enumerate() {
        let start = if i == 0 { "-" } else { days[i - 1] };
        let end = days.get(i).copied().unwrap_or("-");
        for (kind, period) in ["session", "agent"].iter().zip(kinds) {
            out.push_str(&period.line(start, end, kind));
        }
    }
    out.push_str(&format!("{}: {} row(s), {} undated\n", NAME, rows.len(), undated));
    out
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    if let Some(days) = split_days(args)? {
        let log = crate::walk::knob_scalar("DRIFT_KIT_COMPACTION_LOG").map_err(Fault::refused)?;
        let text = crate::exit::read_optional(&crate::walk::capture_path(&log), "compaction log")?;
        return Ok(split(&text.unwrap_or_default(), &days, &log));
    }
    let read = read(NAME, USAGE, args)?;
    let log = crate::walk::knob_scalar("DRIFT_KIT_COMPACTION_LOG").map_err(Fault::refused)?;
    match read {
        Read::Transcripts(scan, all) => {
            let mut out = census(&scan, all, &log)?;
            if all {
                out.extend(super::overhead_meter::absent_dir_line(NAME)?);
            }
            Ok(out)
        }
        Read::Report(r) => Ok(r),
    }
}

fn absent(name: &str, named: &str) -> String {
    format!(
        "{}: no transcript to read{}\n  help: pass a transcript path or a session8, \
         or set DRIFT_KIT_SESSIONS_DIR to the agent transcript dir.\n",
        name,
        if named.is_empty() {
            String::new()
        } else {
            format!(": {}", named)
        }
    )
}

fn census(scan: &Scan, all: bool, log: &str) -> Result<String, Fault> {
    let mut out = String::new();
    let mut fresh = Vec::new();
    let (mut total, mut holding) = (0usize, 0usize);
    for t in &scan.transcripts {
        let body = std::fs::read(t)
            .map_err(|e| Fault::input(format!("cannot read the transcript {}: {}", t, e)))?;
        let body = String::from_utf8_lossy(&body);
        let found = compactions(&body);
        let (session, agent) = keys(t);
        let lines = found
            .iter()
            .zip(between(&body, &found))
            .enumerate()
            .map(|(n, (c, b))| log_line(&session, &agent, n + 1, c, &b))
            .collect();
        if !found.is_empty() {
            total += found.len();
            holding += 1;
            if !all {
                out.push_str(&summary_line(&session, &agent, &found));
            }
        }
        fresh.push(((session, agent), lines));
    }
    // spec: drift-kit/SPEC.md §The compaction census — a left-out copy's key loses the lines logged for it
    for left in scan.copies().map(keys) {
        if !fresh.iter().any(|(k, _)| *k == left) {
            fresh.push((left, Vec::new()));
        }
    }
    write_log(log, &fresh)?;
    out.push_str(&format!(
        "compaction-census: {} compaction(s) in {} of {} transcript(s)\n",
        total,
        holding,
        scan.transcripts.len()
    ));
    out.extend(scan.left_out().map(|l| format!("compaction-census: {}\n", l)));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The compaction census — an agent keys by its parent session and its
    // own id, a session by its own id and `-`
    #[test]
    fn a_transcript_keys_by_its_session_and_agent() {
        assert_eq!(
            keys("/s/11112222-3333/subagents/agent-aaaabbbb00.jsonl"),
            ("11112222".to_string(), "aaaabbbb".to_string())
        );
        assert_eq!(keys("/s/11112222-3333.jsonl"), ("11112222".to_string(), "-".to_string()));
    }

    // spec: drift-kit/SPEC.md §The compaction census — a place that is there and cannot be read is exit 3
    // for a session's agents, for the sessions dir and for a named transcript, and one that is not there
    // has nothing in it
    #[cfg(unix)]
    #[test]
    fn a_place_that_cannot_be_read_is_never_a_session_with_no_agent_or_no_transcript() {
        let _knobs = crate::knobenv::lock();
        let s = crate::exit::sealed::Sealed::new("census-family");
        let inputs = |dir: &str| crate::sessions::Inputs {
            session_id: String::new(),
            harness_id: String::new(),
            child: String::new(),
            sessions_dir: dir.to_string(),
            config_home: String::new(),
            home: String::new(),
            here: String::new(),
        };
        let answer = |dir: &str, scope: Scope| resolved_in(NAME, scope, &inputs(dir));
        let input = |r: Result<Read, Fault>, want: &str| {
            let f = r.err().unwrap_or_else(|| panic!("no fault where \"{}\" was due", want));
            assert!(f.status() == 3 && f.contains(want), "{}", f);
        };
        let live = crate::walk::child(s.root(), "live").display().to_string();
        let (lead, sub) = (format!("{}/aaaa0001.jsonl", live), format!("{}/aaaa0001/subagents", live));
        std::fs::create_dir_all(&live).expect("cannot make the sessions dir");
        std::fs::write(&lead, "x\n").expect("cannot write the transcript");
        let family_of = |key: &str| Scope::Family(Some(key.to_string()));
        assert!(matches!(answer(&live, family_of("aaaa0001")), Ok(Read::Transcripts(scan, false)) if scan.transcripts == [lead.as_str()]));
        for dir in [live.clone(), s.absent()] {
            assert!(matches!(answer(&dir, family_of("nosuch01")), Ok(Read::Report(_))));
        }
        assert!(matches!(answer(&live, Scope::Alone(format!("{}/gone.jsonl", live))), Ok(Read::Report(_))));

        let Some(behind) = s.behind() else { return };
        let sealed = std::path::Path::new(&behind).parent().expect("the sealed dir").display().to_string();
        input(answer(&sealed, family_of("aaaa0001")), "cannot list the sessions dir");
        input(answer(&live, Scope::Alone(behind)), "cannot read the transcript");
        let nest = s.listable_only_nested().expect("the nested dir");
        for path in [format!("{}/s.jsonl", nest), format!("{}/s/subagents/agent-bbbb0001.jsonl", nest)] {
            let f = family(&path, &nest).expect_err("an agents' dir that cannot be searched");
            assert!(f.status() == 3 && f.contains("cannot list the agents' transcripts in"), "{}", f);
        }
        std::fs::create_dir_all(&sub).expect("cannot make the agents' dir");
        let mode = |m: u32| std::fs::set_permissions(&sub, std::os::unix::fs::PermissionsExt::from_mode(m)).expect("cannot set the mode");
        mode(0o000);
        let got = answer(&live, family_of("aaaa0001"));
        mode(0o755);
        input(got, "cannot list the agents' transcripts in");
    }

    // spec: drift-kit/SPEC.md §The compaction census — the operand grammar and its refusals
    #[test]
    fn the_operand_is_a_path_a_session8_or_all_and_nothing_else() {
        let a = |s: &[&str]| scope(NAME, USAGE, &s.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert!(matches!(a(&[]), Ok(Scope::Family(None))));
        assert!(matches!(a(&["--all"]), Ok(Scope::All)));
        assert!(matches!(a(&["x/missing.jsonl"]), Ok(Scope::Alone(_))));
        assert!(matches!(a(&["aaaabbbb"]), Ok(Scope::Family(Some(_)))));
        for bad in [&["not-a-key"][..], &["aaaa bbb"], &["--every"], &["aaaabbbb", "--all"]] {
            assert!(matches!(a(bad), Err(f) if f.status() == 2), "{:?} was not refused", bad);
        }
    }

    // spec: drift-kit/SPEC.md §The compaction census — a key's lines are replaced where they stood,
    // another key's stand, and a transcript holding none drops its old lines
    #[test]
    fn a_re_measure_replaces_its_keys_lines_in_place() {
        let k = |s: &str, a: &str| (s.to_string(), a.to_string());
        let existing = "d s1 - 1 trigger=auto pre=1 post=1\nd s2 - 1 trigger=auto pre=2 post=2\n\
                        d s1 - 2 trigger=auto pre=3 post=3\n";
        let fresh = vec![
            (k("s1", "-"), vec!["d s1 - 1 trigger=manual pre=9 post=9".to_string()]),
            (k("s3", "a1"), vec!["d s3 a1 1 trigger=auto pre=4 post=4".to_string()]),
            (k("s2", "-"), Vec::new()),
        ];
        assert_eq!(
            rewritten(existing, &fresh),
            "d s1 - 1 trigger=manual pre=9 post=9\nd s3 a1 1 trigger=auto pre=4 post=4\n"
        );
    }

    // spec: drift-kit/SPEC.md §The compaction census — the log line's grammar, each reading's absent
    // form included
    #[test]
    fn a_line_ends_in_the_four_readings_in_their_order() {
        let c = |wait, prepared| Compaction {
            line: 0,
            date: Some("2026-01-02".to_string()),
            trigger: "auto".to_string(),
            pre: Some(9),
            post: None,
            wait,
            prepared,
        };
        assert_eq!(
            log_line("s1", "-", 1, &c(Some(0), Some(true)), &Between { summary: Some(7), turns: 3 }),
            "2026-01-02 s1 - 1 trigger=auto pre=9 post=- summary=7 wait=0 prepared=yes turns=3"
        );
        assert_eq!(
            log_line("s1", "a1", 2, &c(None, Some(false)), &Between::default()),
            "2026-01-02 s1 a1 2 trigger=auto pre=9 post=- summary=- wait=- prepared=no turns=0"
        );
        assert!(log_line("s1", "-", 1, &c(None, None), &Between::default()).ends_with(" wait=- prepared=- turns=0"));
    }

    // spec: drift-kit/SPEC.md §The compaction census — a line written before the four readings existed
    // is keyed as any other: a re-measure replaces it, and one not measured again stands as it was
    #[test]
    fn a_line_without_the_four_readings_is_replaced_or_kept_as_any_other() {
        let old = |s: &str| format!("d {} - 1 trigger=auto pre=1 post=1", s);
        let new = |s: &str| format!("{} summary=5 wait=0 prepared=- turns=2", old(s));
        let existing = format!("{}\n{}\n{}\n", old("s1"), new("s2"), old("s3"));
        let fresh = vec![(("s1".to_string(), "-".to_string()), vec![new("s1")])];
        assert_eq!(rewritten(&existing, &fresh), format!("{}\n{}\n{}\n", new("s1"), new("s2"), old("s3")));
    }

    fn days(list: &str) -> Vec<&str> {
        list.split(',').collect()
    }

    // spec: drift-kit/SPEC.md §The compaction census — a date belongs to the period it opens, two
    // dates make three periods, and both kinds print where one is empty
    #[test]
    fn a_row_on_a_boundary_falls_once_in_the_period_it_opens() {
        let row = |d: &str, agent: &str, n: u32| {
            format!("{} s1 {} 1 trigger=auto pre=9 post={} summary={} wait={} prepared=- turns=0\n", d, agent, n, n, n)
        };
        let log = [
            row("2026-01-01", "-", 1),
            row("2026-01-02", "-", 2),
            row("2026-01-03", "a1", 3),
            row("2026-01-04", "-", 4),
        ]
        .concat();
        assert_eq!(
            split(&log, &days("2026-01-02,2026-01-04"), "l"),
            "period=-..2026-01-02 kind=session compactions=1 measured=1 summary=1 post-measured=1 post=1 wait-measured=1 wait=1\n\
             period=-..2026-01-02 kind=agent compactions=0 measured=0 summary=- post-measured=0 post=- wait-measured=0 wait=-\n\
             period=2026-01-02..2026-01-04 kind=session compactions=1 measured=1 summary=2 post-measured=1 post=2 wait-measured=1 wait=2\n\
             period=2026-01-02..2026-01-04 kind=agent compactions=1 measured=1 summary=3 post-measured=1 post=3 wait-measured=1 wait=3\n\
             period=2026-01-04..- kind=session compactions=1 measured=1 summary=4 post-measured=1 post=4 wait-measured=1 wait=4\n\
             period=2026-01-04..- kind=agent compactions=0 measured=0 summary=- post-measured=0 post=- wait-measured=0 wait=-\n\
             compaction-census: 4 row(s), 0 undated\n"
        );
    }

    // spec: drift-kit/SPEC.md §The compaction census — each median rests on its own count of rows, the
    // lower middle at an even one, and a line without a field counts as a compaction alone
    #[test]
    fn a_median_rests_on_the_rows_that_hold_its_field() {
        let log = "2026-01-01 s1 - 1 trigger=auto pre=9\n\
                   2026-01-01 s1 - 2 trigger=auto pre=9 post=30 summary=- wait=+5\n\
                   2026-01-01 s1 - 3 trigger=auto pre=9 post=10 summary=8 wait=70\n\
                   2026-01-01 s1 - 4 trigger=auto pre=9 post=20 summary=6 wait=\n\
                   2026-01-01 s1 - 5 trigger=auto pre=9 post=40 summa\n";
        let out = split(log, &["2027-01-01"], "l");
        assert_eq!(
            out.lines().next(),
            Some(
                "period=-..2027-01-01 kind=session compactions=5 measured=2 summary=6 post-measured=4 post=20 \
                 wait-measured=1 wait=70"
            )
        );
    }

    // spec: drift-kit/SPEC.md §The compaction census — a row with no calendar day first, or cut off
    // before its agent field, counts in the closing line and in no period
    #[test]
    fn a_row_no_period_holds_is_counted_undated() {
        let log = "- s1 - 1 trigger=auto post=1\n2026-02-30 s1 - 1 trigger=auto post=1\n2026-01-01 s1\n\n\
                   2026-01-01 s1 - 1 trigger=auto post=1\n";
        let out = split(log, &["2026-01-01"], "l");
        assert_eq!(out.matches(" compactions=1 ").count(), 1, "{}", out);
        assert!(out.ends_with("compaction-census: 4 row(s), 3 undated\n"), "{}", out);
    }

    // spec: drift-kit/SPEC.md §The compaction census — a log holding no row names itself and what fills it
    #[test]
    fn an_empty_log_names_itself_and_the_form_that_fills_it() {
        for text in ["", "\n"] {
            let out = split(text, &["2026-01-01"], "m/log.txt");
            assert!(out.contains("m/log.txt") && out.contains("--emit compaction-census --all"), "{}", out);
            assert!(!out.contains("period="), "{}", out);
        }
    }

    // spec: drift-kit/SPEC.md §The compaction census — the split's operand grammar and its refusals
    #[test]
    fn the_split_takes_rising_calendar_days_and_nothing_else() {
        let run = |s: &[&str]| {
            let args: Vec<String> = s.iter().map(|x| x.to_string()).collect();
            split_days(&args).map(|d| d.map(|d| d.len())).map_err(|f| f.status())
        };
        assert_eq!(run(&["--all"]), Ok(None));
        assert_eq!(run(&["--split", "2026-01-01,2026-01-02"]), Ok(Some(2)));
        for bad in [
            &["--split"][..],
            &["--split", "2026-02-30"],
            &["--split", "2026-01-01,2026-01-01"],
            &["--split", "2026-01-02,2026-01-01"],
            &["--split", "2026-01-01,"],
            &["--split", ""],
            &["--split", "2026-01-01", "aaaabbbb"],
            &["aaaabbbb", "--split", "2026-01-01"],
            &["2026-01-01", "--split"],
            &["--split", "--split"],
            &["--split", "2026-01-01", "--split", "2026-01-02"],
        ] {
            assert_eq!(run(bad), Err(2), "{:?} was not refused", bad);
        }
    }

    // spec: drift-kit/SPEC.md §The compaction census — a missing log starts empty, every other
    // failure to read it is 3 with the log untouched
    #[cfg(unix)]
    #[test]
    fn a_log_that_cannot_be_read_is_exit_3_and_left_alone() {
        let dir = crate::scratch::temp(format!("compaction-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        let fresh = vec![(("s1".to_string(), "-".to_string()), vec!["d s1 - 1 trigger=auto pre=1 post=1".to_string()])];
        let fresh_log = dir.join("fresh.txt");
        assert!(write_log(&fresh_log.display().to_string(), &fresh).is_ok());
        assert_eq!(std::fs::read_to_string(&fresh_log).expect("written"), "d s1 - 1 trigger=auto pre=1 post=1\n");
        let non_utf8 = dir.join("binary.txt");
        std::fs::write(&non_utf8, [0xffu8, 0xfe]).expect("cannot write the scratch log");
        let f = write_log(&non_utf8.display().to_string(), &fresh).unwrap_err();
        assert_eq!(f.status(), 3, "{}", f);
        assert_eq!(std::fs::read(&non_utf8).expect("kept"), vec![0xffu8, 0xfe]);
        let locked = dir.join("locked.txt");
        std::fs::write(&locked, "d s2 - 1 trigger=auto pre=2 post=2\n").expect("cannot write the scratch log");
        if let Some(_held) = crate::exit::sealed::Locked::lock(&locked, "a-locked-compaction-log") {
            let f = write_log(&locked.display().to_string(), &fresh).unwrap_err();
            assert_eq!(f.status(), 3, "{}", f);
        }
        assert_eq!(std::fs::read_to_string(&locked).expect("kept"), "d s2 - 1 trigger=auto pre=2 post=2\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
