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
use crate::sessions;

pub const KNOBS: &[&str] = &["DELEGATION_KIT_CONTEXT_HANDOFF", "DELEGATION_KIT_SESSIONS_DIR"];

pub const USAGE: &str = "usage: --emit context-census [--all | <session8 | transcript.jsonl>...]\n  \
     bare: every agent the resolved session dispatched\n  --all: every agent transcript under \
     DELEGATION_KIT_SESSIONS_DIR\n  session8: an eight-character session id, read for the agents it \
     dispatched\n  transcript.jsonl: one agent's transcript, read as given";

const ALL: &str = "--all";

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
fn children(session: &str, dir: &str) -> Vec<String> {
    family(session, dir).into_iter().filter(|c| c != session && is_agent(c)).collect()
}

fn transcripts(scope: Scope) -> Result<Vec<String>, Fault> {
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
    match scope {
        Scope::All => Ok(sessions::every_transcript_listed(&i)?.into_iter().filter(|t| is_agent(t)).collect()),
        Scope::Bare => {
            let s = model_verdict::transcript(None, &i).ok_or_else(|| unresolved(" from this environment"))?;
            Ok(children(&s, &dir))
        }
        Scope::Named(ops) => {
            let mut out = Vec::new();
            for op in ops {
                match op {
                    Operand::Path(p) if std::path::Path::new(&p).is_file() => out.push(p),
                    Operand::Path(p) => return Err(unresolved(&format!(": no transcript at {}", p))),
                    Operand::Session(k) => {
                        let s = sessions::find(&i, &k).ok_or_else(|| unresolved(&format!(" for {}", k)))?;
                        out.extend(children(&s, &dir));
                    }
                }
            }
            Ok(out)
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
// crossing and the compactions after it
#[derive(Debug, PartialEq)]
struct Past {
    past: bool,
    after: usize,
    compacted: usize,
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

fn measure(path: &str, body: &str, size: Option<u64>) -> Agent {
    let readings: Vec<Reading> = context_size::readings(body);
    let mut tokens = Tokens::default();
    for r in &readings {
        tokens.add(r.tokens);
    }
    let first = body.lines().find_map(stamp);
    let last = body.lines().rev().find_map(stamp);
    let past = size.map(|s| match readings.iter().position(|r| r.context >= s) {
        None => Past { past: false, after: 0, compacted: 0 },
        Some(at) => Past {
            past: true,
            after: readings.len() - at - 1,
            compacted: sessions::compactions(body).iter().filter(|c| c.line > readings[at].line).count(),
        },
    });
    let (session, agent) = keys(path);
    Agent {
        session,
        agent,
        kind: agent_type(path),
        first,
        wall: first.zip(last).map(|(a, b)| b - a),
        peak: readings.iter().map(|r| r.context).max().unwrap_or(0),
        tokens,
        past,
    }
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

fn summary(agents: &[Agent], size: Option<u64>) -> String {
    let n = agents.len();
    match size {
        None => format!("context-census: {} agent(s), - past -, - no-handoff\n", n),
        Some(s) => {
            let count = |f: fn(&Past) -> bool| agents.iter().filter(|a| a.past.as_ref().is_some_and(f)).count();
            format!(
                "context-census: {} agent(s), {} past {}, {} no-handoff\n",
                n,
                count(|p| p.past),
                s,
                count(|p| p.compacted > 0)
            )
        }
    }
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let scope = scope(args)?;
    let size = context_size::size().map_err(Fault::refused)?;
    let mut paths = transcripts(scope)?;
    paths.sort();
    paths.dedup();
    let mut agents = Vec::new();
    for p in &paths {
        let body = std::fs::read(p).map_err(|e| Fault::input(format!("cannot read the transcript {}: {}", p, e)))?;
        agents.push((p, measure(p, &String::from_utf8_lossy(&body), size)));
    }
    agents.sort_by(|(pa, a), (pb, b)| (a.first.is_none(), a.first, pa).cmp(&(b.first.is_none(), b.first, pb)));
    let agents: Vec<Agent> = agents.into_iter().map(|(_, a)| a).collect();
    let mut out: String = agents.iter().map(line).collect();
    out.push_str(&summary(&agents, size));
    Ok(out)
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
        let a = measure(path, &body, Some(100));
        assert_eq!(
            line(&a),
            "11112222 aaaabbbb - peak=130 in=31 out=20 cr=280 cw=0 wall=210 past=yes after=2 compacted=1 no-handoff\n"
        );
        let ok = measure(path, &body.replace(&compaction(), "{}"), Some(100));
        assert!(line(&ok).ends_with("past=yes after=2 compacted=0 ok\n"), "{}", line(&ok));
        let below = measure(path, &body, Some(1000));
        assert!(line(&below).ends_with("past=no after=0 compacted=0 ok\n"), "{}", line(&below));
        let off = measure(path, &body, None);
        assert!(line(&off).ends_with("past=- after=- compacted=- -\n"), "{}", line(&off));
        assert_eq!(summary(&[a, ok, below], Some(100)), "context-census: 3 agent(s), 2 past 100, 1 no-handoff\n");
        assert_eq!(summary(&[off], None), "context-census: 1 agent(s), - past -, - no-handoff\n");
    }

    // spec: delegation-kit/SPEC.md §The context-size check — the type is the meta file's, `-` without
    // one, and a transcript with no timestamp has no wall time
    #[test]
    fn the_type_reads_the_meta_file_and_dashes_without_one() {
        let dir = std::env::temp_dir().join(format!("ctx-census-meta-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        let t = crate::walk::child(&dir, "agent-x.jsonl").display().to_string();
        assert_eq!(agent_type(&t), "-");
        std::fs::write(dir.join("agent-x.meta.json"), r#"{"agentType":"stage-session"}"#).expect("meta");
        assert_eq!(agent_type(&t), "stage-session");
        let _ = std::fs::remove_dir_all(&dir);
        let none = measure(&t, &assistant("a", 1, 0, 1, 1).replace(r#""timestamp":"2026-01-02T03:04:05.000Z","#, ""), None);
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
