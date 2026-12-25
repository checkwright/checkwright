// spec: drift-kit/SPEC.md §The compaction census — per transcript, the compactions the shared reader
// returns, logged one line each and summarized on stdout.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads consumer knobs,
// and `Arm::Emit` because exit is 0 bar a refusal, so no `1` is load-bearing.
use super::overhead_meter::Target;
use crate::exit::Fault;
use crate::hook::binding::{SUBAGENTS_DIR, TRANSCRIPT_SUFFIX};
use crate::sessions::{between, compactions, key, normalize, Between, Compaction};

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_METRIC_DIR",
    "DRIFT_KIT_COMPACTION_LOG",
];

pub const USAGE: &str = "usage: --emit compaction-census [--all | transcript.jsonl | session8]\n  \
     session8: an eight-character session id, read with its children's transcripts\n  --all: \
     every transcript under DRIFT_KIT_SESSIONS_DIR\n  bare: a top-level session's own \
     transcript and its children's; a delegated session must pass the operand";

const ALL: &str = "--all";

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
// session8 is eight characters of an id, and anything else is refused
fn scope(name: &str, usage: &str, args: &[String]) -> Result<Scope, Fault> {
    match args {
        [] => Ok(Scope::Family(None)),
        [a] if a == ALL => Ok(Scope::All),
        [a] if a.ends_with(TRANSCRIPT_SUFFIX) || std::path::Path::new(a).is_file() => {
            Ok(Scope::Alone(a.clone()))
        }
        [a] if crate::sessions::is_session8(a) => {
            Ok(Scope::Family(Some(a.clone())))
        }
        [a] => Err(Fault::usage(format!(
            "{}: '{}' is neither a transcript path, a session8 nor --all\n{}",
            name, a, usage
        ))),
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
// top-level session's whole `subagents/` dir, a dispatched agent's descendants by their meta edges
pub(crate) fn family(path: &str, dir: &str) -> Vec<String> {
    let mut out = vec![path.to_string()];
    let p = std::path::Path::new(path);
    let sub = p.parent().filter(|d| d.file_name().is_some_and(|n| n == SUBAGENTS_DIR));
    let glob = |d: &str| crate::walk::glob_entries_soft(&format!("{}/*{}", d, TRANSCRIPT_SUFFIX));
    match sub {
        None => out.extend(glob(&crate::sessions::subagents_dir(path))),
        Some(sub) => {
            let walk = super::stage_economics::ParentWalk::read(dir);
            out.extend(
                glob(&sub.display().to_string())
                    .into_iter()
                    .filter(|c| c != path && walk.nearest(c, |x| x == path).is_some()),
            );
        }
    }
    out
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
    Transcripts(Vec<String>, bool),
    Report(String),
}

pub(crate) fn read(name: &str, usage: &str, args: &[String]) -> Result<Read, Fault> {
    let scope = scope(name, usage, args)?;
    let i = super::overhead_meter::inputs()?;
    let dir = crate::sessions::sessions_dir(&i);
    Ok(match scope {
        Scope::All => Read::Transcripts(crate::sessions::every_transcript_listed(&i)?, true),
        Scope::Alone(path) if std::path::Path::new(&path).is_file() => Read::Transcripts(vec![path], false),
        Scope::Alone(path) => Read::Report(absent(name, &path)),
        Scope::Family(given) => match super::overhead_meter::target(given.as_deref(), &i) {
            Target::Measure(path, _) => Read::Transcripts(family(&path, &dir), false),
            Target::Absent(named) => Read::Report(absent(name, &named)),
            Target::Delegated => Read::Report(delegated(name)),
        },
    })
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let read = read(NAME, USAGE, args)?;
    let log = crate::walk::knob_scalar("DRIFT_KIT_COMPACTION_LOG").map_err(Fault::refused)?;
    match read {
        Read::Transcripts(transcripts, all) => census(&transcripts, all, &log),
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

fn census(transcripts: &[String], all: bool, log: &str) -> Result<String, Fault> {
    let mut out = String::new();
    let mut fresh = Vec::new();
    let (mut total, mut holding) = (0usize, 0usize);
    for t in transcripts {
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
    write_log(log, &fresh)?;
    out.push_str(&format!(
        "compaction-census: {} compaction(s) in {} of {} transcript(s)\n",
        total,
        holding,
        transcripts.len()
    ));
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
