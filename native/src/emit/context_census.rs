// spec: delegation-kit/SPEC.md §The context-size check — the census: per dispatched agent, its peak
// context, per-class tokens and wall time, and whether it passed the size and ran on until compacted.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads consumer knobs,
// and `Arm::Emit` because exit is 0 bar a refusal, so no `1` is load-bearing.
use super::compaction_census::{family, keys};
use super::stage_economics::Tokens;
use crate::exit::Fault;
use crate::hook::binding::{META_AGENT_TYPE, META_SUFFIX, SUBAGENTS_DIR, TRANSCRIPT_SUFFIX};
use crate::hook::context_size::{self, Reading};
use crate::hook::model_verdict;
use crate::sessions::{self, Scan};

pub const KNOBS: &[&str] = &["DELEGATION_KIT_CONTEXT_HANDOFF", "DELEGATION_KIT_SESSIONS_DIR"];

pub const USAGE: &str = "usage: --emit context-census [--all | <session8 | transcript.jsonl>...] \
     [--since <N>h|<N>d]\n  bare: every agent the resolved session dispatched\n  --all: every agent \
     transcript under DELEGATION_KIT_SESSIONS_DIR\n  session8: an eight-character session id, read for \
     the agents it dispatched\n  transcript.jsonl: one agent's transcript, read as given\n  --since: \
     only the agents with a timestamped record in the last <N> hours or days, their token sums over \
     that window alone";

const ALL: &str = "--all";
const SINCE: &str = "--since";

// spec: delegation-kit/SPEC.md §The context census — the window's reach in seconds off `<N>h` or
// `<N>d`, `<N>` a positive decimal with no leading zero; a reach past the clock's range saturates
fn reach(v: &str) -> Option<i64> {
    let (digits, unit) = match v.as_bytes().last()? {
        b'h' => (&v[..v.len() - 1], 3_600u64),
        b'd' => (&v[..v.len() - 1], 86_400u64),
        _ => return None,
    };
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = digits.parse::<u64>().unwrap_or(u64::MAX);
    Some(i64::try_from(n.saturating_mul(unit)).unwrap_or(i64::MAX))
}

// spec: delegation-kit/SPEC.md §The context census — `--since` and its value lifted out of the
// operands wherever they sit; a missing, malformed or repeated one is the usage refusal
fn since(args: &[String]) -> Result<(Vec<String>, Option<i64>), Fault> {
    let refuse = |why: String| Fault::usage(format!("context-census: {}\n{}", why, USAGE));
    let (mut rest, mut found) = (Vec::new(), None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a != SINCE {
            rest.push(a.clone());
            continue;
        }
        if found.is_some() {
            return Err(refuse(format!("{} is given more than once", SINCE)));
        }
        let v = it.next().ok_or_else(|| refuse(format!("{} takes <N>h or <N>d", SINCE)))?;
        found = Some(reach(v).ok_or_else(|| refuse(format!("{} '{}' is not <N>h or <N>d", SINCE, v)))?);
    }
    Ok((rest, found))
}

// spec: delegation-kit/SPEC.md §The context census — the window ends at the run's clock and reaches
// back its span, both ends inside it
#[derive(Clone, Copy, Debug, PartialEq)]
struct Window {
    from: i64,
    to: i64,
}

impl Window {
    fn at(now: i64, reach: i64) -> Window {
        Window { from: now.saturating_sub(reach), to: now }
    }

    fn holds(self, t: Option<i64>) -> bool {
        t.is_some_and(|t| (self.from..=self.to).contains(&t))
    }
}

enum Operand {
    Session(String),
    Path(String),
}

enum Scope {
    Bare,
    All,
    Named(Vec<Operand>),
}

// spec: delegation-kit/SPEC.md §The context-size check — `--all` alone, else any number of session8s
// and `.jsonl` paths; anything else is a malformed operand
fn scope(args: &[String]) -> Result<Scope, Fault> {
    match args {
        [] => return Ok(Scope::Bare),
        [a] if a == ALL => return Ok(Scope::All),
        _ => {}
    }
    args.iter()
        .map(|a| {
            if a.ends_with(TRANSCRIPT_SUFFIX) {
                Ok(Operand::Path(a.clone()))
            } else if sessions::is_session8(a) {
                Ok(Operand::Session(a.clone()))
            } else {
                Err(Fault::usage(format!(
                    "context-census: '{}' is neither a transcript path, a session8 nor a lone --all\n{}",
                    a, USAGE
                )))
            }
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Scope::Named)
}

// spec: delegation-kit/SPEC.md §The context-size check — a dispatched agent's transcript sits in a
// subagents directory
pub fn is_agent(path: &str) -> bool {
    std::path::Path::new(path)
        .parent()
        .and_then(|d| d.file_name())
        .is_some_and(|n| n == SUBAGENTS_DIR)
}

// spec: delegation-kit/SPEC.md §The context-size check — a resolved session's agents: its own
// transcript's family, itself excluded
fn children(session: &str, dir: &str) -> Result<Vec<String>, Fault> {
    Ok(family(session, dir)?.into_iter().filter(|c| c != session && is_agent(c)).collect())
}

fn transcripts(scope: Scope) -> Result<Scan, Fault> {
    let named_paths = matches!(&scope, Scope::Named(ops) if ops.iter().all(|o| matches!(o, Operand::Path(_))));
    let i = model_verdict::inputs().map_err(Fault::refused)?;
    let dir = sessions::sessions_dir(&i);
    if !named_paths && !std::path::Path::new(&dir).is_dir() {
        return Err(Fault::input(format!(
            "context-census: cannot read the sessions dir {}\n  help: set DELEGATION_KIT_SESSIONS_DIR to the agent transcript dir.",
            dir
        )));
    }
    let unresolved = |what: &str| {
        Fault::refused(format!(
            "context-census: no session resolves{}\n  help: pass a session8 or a transcript path.",
            what
        ))
    };
    // spec: delegation-kit/SPEC.md §The context-size check — no session is missing until the dir it would stand in was listed
    let unfound = |what: &str| sessions::listed(&i).map_or_else(|f| f, |_| unresolved(what));
    match scope {
        Scope::All => {
            let mut scan = sessions::every_transcript_listed(&i)?;
            scan.retain(is_agent);
            Ok(scan)
        }
        Scope::Bare => {
            let s = model_verdict::transcript(None, &i).ok_or_else(|| unfound(" from this environment"))?;
            Ok(Scan::named(children(&s, &dir)?))
        }
        Scope::Named(ops) => {
            let mut out = Vec::new();
            for op in ops {
                match op {
                    Operand::Path(p) if std::path::Path::new(&p).is_file() => out.push(p),
                    Operand::Path(p) => return Err(unresolved(&format!(": no transcript at {}", p))),
                    Operand::Session(k) => {
                        let s = sessions::find(&i, &k).ok_or_else(|| unfound(&format!(" for {}", k)))?;
                        out.extend(children(&s, &dir)?);
                    }
                }
            }
            Ok(Scan::named(out))
        }
    }
}

// spec: delegation-kit/SPEC.md §The context-size check — the agent's type off its sibling meta file
pub fn agent_type(path: &str) -> String {
    let meta = format!("{}{}", path.strip_suffix(TRANSCRIPT_SUFFIX).unwrap_or(path), META_SUFFIX);
    std::fs::read(&meta)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v.get(META_AGENT_TYPE).and_then(|t| t.as_str()).map(str::to_string))
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

fn stamp(line: &str) -> Option<i64> {
    if !line.contains("\"timestamp\"") {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    super::kpi::date_epoch(v.get("timestamp")?.as_str()?)
}

// spec: delegation-kit/SPEC.md §The context-size check — past the size, the records after the
// crossing, the compactions after it, and whether one came before the size was ever reached
#[derive(Debug, PartialEq)]
struct Past {
    past: bool,
    after: usize,
    compacted: usize,
    short: bool,
}

#[derive(Debug, PartialEq)]
struct Agent {
    session: String,
    agent: String,
    kind: String,
    first: Option<i64>,
    wall: Option<i64>,
    peak: u64,
    tokens: Tokens,
    past: Option<Past>,
}

// spec: delegation-kit/SPEC.md §The context census — `None` where a window holds none of the
// agent's timestamped lines; the window narrows the token sums alone
fn measure(path: &str, body: &str, size: Option<u64>, window: Option<Window>) -> Option<Agent> {
    let lines: Vec<&str> = body.lines().collect();
    if let Some(w) = window {
        if !lines.iter().any(|l| w.holds(stamp(l))) {
            return None;
        }
    }
    let readings: Vec<Reading> = context_size::readings(body);
    let mut tokens = Tokens::default();
    for r in readings.iter().filter(|r| window.map_or(true, |w| w.holds(lines.get(r.line).and_then(|l| stamp(l))))) {
        tokens.add(r.tokens);
    }
    let first = lines.iter().find_map(|l| stamp(l));
    let last = lines.iter().rev().find_map(|l| stamp(l));
    let compactions = sessions::compactions(body);
    let past = size.map(|s| match readings.iter().position(|r| r.context >= s) {
        None => Past { past: false, after: 0, compacted: 0, short: !compactions.is_empty() },
        Some(at) => Past {
            past: true,
            after: readings.len() - at - 1,
            compacted: compactions.iter().filter(|c| c.line > readings[at].line).count(),
            short: compactions.iter().any(|c| c.line < readings[at].line),
        },
    });
    let (session, agent) = keys(path);
    Some(Agent {
        session,
        agent,
        kind: agent_type(path),
        first,
        wall: first.zip(last).map(|(a, b)| b - a),
        peak: readings.iter().map(|r| r.context).max().unwrap_or(0),
        tokens,
        past,
    })
}

fn line(a: &Agent) -> String {
    let dash = || "-".to_string();
    let (past, after, compacted, flag) = match &a.past {
        None => (dash(), dash(), dash(), dash()),
        Some(p) => (
            if p.past { "yes" } else { "no" }.to_string(),
            p.after.to_string(),
            p.compacted.to_string(),
            if p.compacted > 0 { "no-handoff" } else { "ok" }.to_string(),
        ),
    };
    format!(
        "{} {} {} peak={} in={} out={} cr={} cw={} wall={} past={} after={} compacted={} {}\n",
        a.session,
        a.agent,
        a.kind,
        a.peak,
        a.tokens.input,
        a.tokens.output,
        a.tokens.cache_read,
        a.tokens.cache_write(),
        a.wall.map_or_else(dash, |w| w.to_string()),
        past,
        after,
        compacted,
        flag
    )
}

// spec: delegation-kit/SPEC.md §The context census — the counts, the short-of-size count and the
// largest printed peak, then the advisory where any agent was compacted short of the size
fn summary(agents: &[Agent], size: Option<u64>) -> String {
    let n = agents.len();
    let peak = agents.iter().map(|a| a.peak).max().map_or_else(|| "-".to_string(), |m| m.to_string());
    match size {
        None => format!("context-census: {} agent(s), - past -, - no-handoff, - short of -, peak {}\n", n, peak),
        Some(s) => {
            let count = |f: fn(&Past) -> bool| agents.iter().filter(|a| a.past.as_ref().is_some_and(f)).count();
            let short = count(|p| p.short);
            let mut out = format!(
                "context-census: {} agent(s), {} past {}, {} no-handoff, {} short of {}, peak {}\n",
                n,
                count(|p| p.past),
                s,
                count(|p| p.compacted > 0),
                short,
                s,
                peak
            );
            if short > 0 {
                out.push_str(&format!(
                    "context-census: advisory: {} agent(s) compacted before reaching {}; a hand-off size at or \
                     above the context where the harness compacts never fires.\n",
                    short, s
                ));
            }
            out
        }
    }
}

fn census(paths: &[String], size: Option<u64>, window: Option<Window>) -> Result<String, Fault> {
    let mut agents = Vec::new();
    for p in paths {
        let body = std::fs::read(p).map_err(|e| Fault::input(format!("cannot read the transcript {}: {}", p, e)))?;
        if let Some(a) = measure(p, &String::from_utf8_lossy(&body), size, window) {
            agents.push((p, a));
        }
    }
    agents.sort_by(|(pa, a), (pb, b)| (a.first.is_none(), a.first, pa).cmp(&(b.first.is_none(), b.first, pb)));
    let agents: Vec<Agent> = agents.into_iter().map(|(_, a)| a).collect();
    let mut out: String = agents.iter().map(line).collect();
    out.push_str(&summary(&agents, size));
    Ok(out)
}

// spec: delegation-kit/SPEC.md §The context census — the clock is the caller's, so a test injects it
fn report(args: &[String], clock: impl Fn() -> i64) -> Result<String, Fault> {
    let (args, reach) = since(args)?;
    let scope = scope(&args)?;
    let size = context_size::size().map_err(Fault::refused)?;
    let mut scan = transcripts(scope)?;
    scan.transcripts.sort();
    scan.transcripts.dedup();
    let mut out = census(&scan.transcripts, size, reach.map(|r| Window::at(clock(), r)))?;
    out.extend(scan.left_out().map(|l| format!("context-census: {}\n", l)));
    Ok(out)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    report(args, super::kpi::now_epoch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::context_size::tests::assistant;

    fn compaction() -> String {
        r#"{"type":"system","subtype":"compact_boundary","timestamp":"2026-01-02T03:10:00.000Z","compactMetadata":{"trigger":"auto","preTokens":130}}"#.to_string()
    }

    fn at(line: String, ts: &str) -> String {
        line.replace("2026-01-02T03:04:05.000Z", ts)
    }

    // spec: delegation-kit/SPEC.md §The context-size check — past the size with a compaction after the
    // crossing is no-handoff, past it with none is ok, below it is ok, and an empty size dashes the
    // flag columns
    #[test]
    fn the_flag_is_a_compaction_after_the_crossing() {
        let path = "/s/11112222-x/subagents/agent-aaaabbbbcc.jsonl";
        let body = [
            at(assistant("a", 10, 0, 40, 5), "2026-01-02T03:00:00.000Z"),
            compaction(),
            at(assistant("b", 10, 0, 100, 5), "2026-01-02T03:01:00.000Z"),
            at(assistant("c", 10, 0, 120, 5), "2026-01-02T03:02:00.000Z"),
            compaction(),
            at(assistant("d", 1, 0, 20, 5), "2026-01-02T03:03:30.000Z"),
        ]
        .join("\n");
        let m = |body: &str, size| measure(path, body, size, None).expect("no window drops nothing");
        let a = m(&body, Some(100));
        assert_eq!(
            line(&a),
            "11112222 aaaabbbb - peak=130 in=31 out=20 cr=280 cw=0 wall=210 past=yes after=2 compacted=1 no-handoff\n"
        );
        let ok = m(&body.replace(&compaction(), "{}"), Some(100));
        assert!(line(&ok).ends_with("past=yes after=2 compacted=0 ok\n"), "{}", line(&ok));
        let below = m(&body.replace(&compaction(), "{}"), Some(1000));
        assert!(line(&below).ends_with("past=no after=0 compacted=0 ok\n"), "{}", line(&below));
        let off = m(&body, None);
        assert!(line(&off).ends_with("past=- after=- compacted=- -\n"), "{}", line(&off));
        assert_eq!(
            summary(&[a, ok, below], Some(100)),
            "context-census: 3 agent(s), 2 past 100, 1 no-handoff, 1 short of 100, peak 130\n\
             context-census: advisory: 1 agent(s) compacted before reaching 100; a hand-off size at or above \
             the context where the harness compacts never fires.\n"
        );
        assert_eq!(summary(&[off], None), "context-census: 1 agent(s), - past -, - no-handoff, - short of -, peak 130\n");
    }

    // spec: delegation-kit/SPEC.md §The context census — short of the size is a compaction before the
    // first record at or past it, or a compaction and no such record; one after the crossing alone, or
    // none, is not; the advisory speaks above zero only, and an empty size dashes the count
    #[test]
    fn short_of_size_counts_a_compaction_before_the_size_was_reached() {
        let path = "/s/11112222-x/subagents/agent-aaaabbbbcc.jsonl";
        let reading = |id: &str, ctx: u64| assistant(id, 0, 0, ctx, 1);
        let agent = |lines: &[String]| measure(path, &lines.join("\n"), Some(100), None).expect("no window drops nothing");
        let before = agent(&[reading("a", 90), compaction(), reading("b", 30), reading("c", 110)]);
        let never_reached = agent(&[reading("a", 90), compaction(), reading("b", 40)]);
        let after = agent(&[reading("a", 110), compaction(), reading("b", 30)]);
        let never = agent(&[reading("a", 40), reading("b", 120)]);
        let short = |a: &Agent| a.past.as_ref().map(|p| (p.short, p.compacted > 0));
        assert_eq!(short(&before), Some((true, false)));
        assert_eq!(short(&never_reached), Some((true, false)));
        assert_eq!(short(&after), Some((false, true)));
        assert_eq!(short(&never), Some((false, false)));
        let advisory = "context-census: advisory: 2 agent(s) compacted before reaching 100;";
        let all = summary(&[before, never_reached, after, never], Some(100));
        assert!(all.starts_with("context-census: 4 agent(s), 3 past 100, 1 no-handoff, 2 short of 100, peak 120\n"), "{}", all);
        assert!(all.lines().nth(1).is_some_and(|l| l.starts_with(advisory)), "{}", all);
        let none = summary(&[agent(&[reading("a", 110), compaction()]), agent(&[reading("a", 50)])], Some(100));
        assert_eq!(none, "context-census: 2 agent(s), 1 past 100, 1 no-handoff, 0 short of 100, peak 110\n");
        let dashed = summary(&[measure(path, &compaction(), None, None).expect("kept")], None);
        assert_eq!(dashed, "context-census: 1 agent(s), - past -, - no-handoff, - short of -, peak 0\n");
        assert_eq!(summary(&[], Some(100)), "context-census: 0 agent(s), 0 past 100, 0 no-handoff, 0 short of 100, peak -\n");
    }

    // spec: delegation-kit/SPEC.md §The context census — the window drops an agent with no timestamped
    // line inside it, sums only its in-window records, and keeps the whole agent's peak, past and flag;
    // the clock is injected, never read
    #[test]
    fn the_window_narrows_the_sums_and_keeps_the_whole_agent() {
        let path = "/s/11112222-x/subagents/agent-aaaabbbbcc.jsonl";
        let body = [
            at(assistant("a", 10, 0, 120, 5), "2026-01-02T01:00:00.000Z"),
            compaction(),
            at(assistant("b", 1, 0, 20, 7), "2026-01-02T03:30:00.000Z"),
        ]
        .join("\n");
        let now = crate::emit::kpi::date_epoch("2026-01-02T04:00:00.000Z").expect("parses");
        let hour = Window::at(now, reach("1h").expect("1h"));
        let whole = measure(path, &body, Some(100), None).expect("kept");
        let narrowed = measure(path, &body, Some(100), Some(hour)).expect("a record sits in the last hour");
        assert_eq!((narrowed.tokens.input, narrowed.tokens.output, narrowed.tokens.cache_read), (1, 7, 20));
        assert_eq!((whole.tokens.input, whole.tokens.output, whole.tokens.cache_read), (11, 12, 140));
        assert_eq!((narrowed.peak, narrowed.wall, &narrowed.past), (whole.peak, whole.wall, &whole.past));
        assert!(line(&narrowed).ends_with("peak=130 in=1 out=7 cr=20 cw=0 wall=9000 past=yes after=1 compacted=1 no-handoff\n"), "{}", line(&narrowed));
        let early = Window::at(crate::emit::kpi::date_epoch("2026-01-02T01:30:00.000Z").expect("parses"), reach("1h").expect("1h"));
        assert!(measure(path, &body, Some(100), Some(early)).is_some(), "a record half an hour back is inside the hour");
        let late = Window::at(now + 86_400 * 2, reach("1d").expect("1d"));
        assert_eq!(measure(path, &body, Some(100), Some(late)), None, "an agent with no record in the window drops out");
        let s = crate::scratch::temp(format!("ctx-census-window-{}", std::process::id()));
        std::fs::create_dir_all(&s).expect("cannot make the fixture dir");
        let t = crate::walk::child(&s, "agent-aaaabbbbcc.jsonl");
        std::fs::write(&t, &body).expect("transcript");
        let paths = [t.display().to_string()];
        let out = census(&paths, Some(100), Some(late)).expect("reads");
        assert_eq!(out, "context-census: 0 agent(s), 0 past 100, 0 no-handoff, 0 short of 100, peak -\n");
        let kept = census(&paths, Some(100), Some(hour)).expect("reads");
        assert!(kept.contains(" peak=130 in=1 out=7 cr=20 ") && kept.contains("\ncontext-census: 1 agent(s), "), "{}", kept);
    }

    // spec: delegation-kit/SPEC.md §The context census — the short-of-size count describes the whole
    // agent under a window, so a compaction before the window still counts it
    #[test]
    fn the_short_of_size_count_reads_the_whole_agent_under_a_window() {
        let path = "/s/11112222-x/subagents/agent-aaaabbbbcc.jsonl";
        let body = [
            at(assistant("a", 0, 0, 90, 1), "2026-01-02T01:00:00.000Z"),
            compaction().replace("03:10:00", "01:10:00"),
            at(assistant("b", 0, 0, 110, 1), "2026-01-02T03:30:00.000Z"),
        ]
        .join("\n");
        let now = crate::emit::kpi::date_epoch("2026-01-02T04:00:00.000Z").expect("parses");
        let hour = Window::at(now, reach("1h").expect("1h"));
        let narrowed = measure(path, &body, Some(100), Some(hour)).expect("a record sits in the last hour");
        assert_eq!(narrowed.past.as_ref().map(|p| p.short), Some(true), "the compaction before the window was dropped");
        let out = summary(&[narrowed], Some(100));
        assert!(out.starts_with("context-census: 1 agent(s), 1 past 100, 0 no-handoff, 1 short of 100, peak 110\n"), "{}", out);
    }

    // spec: delegation-kit/SPEC.md §The context census — `--since` takes `<N>h` or `<N>d`, `<N>` a
    // positive decimal with no leading zero, once, anywhere among the operands; anything else is the
    // usage refusal
    #[test]
    fn since_takes_hours_or_days_once_and_refuses_the_rest() {
        let s = |a: &[&str]| since(&a.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert!(matches!(s(&[]), Ok((r, None)) if r.is_empty()));
        assert!(matches!(s(&["--since", "2h"]), Ok((r, Some(7_200))) if r.is_empty()));
        assert!(matches!(s(&["--all", "--since", "30d"]), Ok((r, Some(2_592_000))) if r == ["--all"]));
        assert!(matches!(s(&["--since", "10h", "aaaabbbb", "x.jsonl"]), Ok((r, Some(36_000))) if r.len() == 2));
        assert_eq!(reach("99999999999999999999999d"), Some(i64::MAX), "a reach past the clock saturates");
        for bad in [
            &["--since"][..],
            &["--since", "0h"],
            &["--since", "01h"],
            &["--since", "h"],
            &["--since", "1w"],
            &["--since", "1.5h"],
            &["--since", "-1h"],
            &["--since", "1H"],
            &["--since", "1h", "--since", "2h"],
        ] {
            assert!(matches!(s(bad), Err(f) if f.status() == 2), "{:?} was not refused", bad);
        }
    }

    // spec: delegation-kit/SPEC.md §The context-size check — the type is the meta file's, `-` without
    // one, and a transcript with no timestamp has no wall time
    #[test]
    fn the_type_reads_the_meta_file_and_dashes_without_one() {
        let dir = crate::scratch::temp(format!("ctx-census-meta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        let t = crate::walk::child(&dir, "agent-x.jsonl").display().to_string();
        assert_eq!(agent_type(&t), "-");
        std::fs::write(dir.join("agent-x.meta.json"), r#"{"agentType":"stage-session"}"#).expect("meta");
        assert_eq!(agent_type(&t), "stage-session");
        let _ = std::fs::remove_dir_all(&dir);
        let none = measure(&t, &assistant("a", 1, 0, 1, 1).replace(r#""timestamp":"2026-01-02T03:04:05.000Z","#, ""), None, None)
            .expect("no window drops nothing");
        assert_eq!(none.wall, None);
        assert!(line(&none).contains(" wall=- "), "{}", line(&none));
    }

    // spec: delegation-kit/SPEC.md §The context-size check — the operand grammar and its refusals
    #[test]
    fn the_operand_is_all_alone_or_session8s_and_paths() {
        let a = |s: &[&str]| scope(&s.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert!(matches!(a(&[]), Ok(Scope::Bare)));
        assert!(matches!(a(&["--all"]), Ok(Scope::All)));
        assert!(matches!(a(&["aaaabbbb", "x/y.jsonl"]), Ok(Scope::Named(v)) if v.len() == 2));
        for bad in [&["not-a-key"][..], &["--every"], &["aaaabbbb", "--all"], &["x.json"]] {
            assert!(matches!(a(bad), Err(f) if f.status() == 2), "{:?} was not refused", bad);
        }
    }
}
