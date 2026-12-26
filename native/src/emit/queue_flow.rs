// spec: drift-kit/SPEC.md §The queue-flow arm — the trailing per-iteration inflow and drain of the
// design-pending pool, `kpi-queue-net-delta`'s definitions read over consecutive iteration-start
// commits. Advisory, so every unmeasurable input is an `n/a (<reason>)` line and exit 0.
use super::kpi::distinct;
use super::kpi::queue_net_delta::{flow, pool, Pool};
use crate::exit::Fault;
use crate::history::{Blobs, Git};
use crate::stages;

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_STATE_FILE",
    "DRIFT_KIT_QUEUE_FILE",
    "DRIFT_KIT_DEFERRED_SECTION",
    "DRIFT_KIT_ICEBOX_SECTION",
];

pub const DEFAULT_WINDOWS: usize = 5;

pub const USAGE: &str =
    "usage: --emit queue-flow [<n>]   (<n> a positive integer, the trailing windows; default 5)";

// spec: drift-kit/SPEC.md §The iteration-cost arm — the two window arms share one count grammar,
// each refusing with its own usage line
pub fn windows_arg(args: &[String], usage: &'static str) -> Result<usize, Fault> {
    match args {
        [] => Ok(DEFAULT_WINDOWS),
        [n] => match n.parse::<usize>() {
            Ok(v) if v > 0 && n.bytes().all(|b| b.is_ascii_digit()) => Ok(v),
            _ => Err(Fault::usage(usage)),
        },
        _ => Err(Fault::usage(usage)),
    }
}

// spec: drift-kit/SPEC.md §Layout and configuration — a set queue path that names nothing, said on
// stderr by each arm that reads the queue, its document and exit unmoved
pub fn say_absent_queue() -> Result<(), Fault> {
    const QUEUE: &str = "DRIFT_KIT_QUEUE_FILE";
    if let Some(line) = crate::knobs::dead_path::absent_line(QUEUE, &crate::walk::knob_refused(QUEUE)?) {
        eprintln!("{}", line);
    }
    Ok(())
}

// spec: drift-kit/SPEC.md §The queue-flow arm — a git path is repo-relative, so a knob spelled
// absolute under the toplevel is re-rooted rather than handed to git as a path it cannot address.
fn repo_path(top: &str, path: &str) -> String {
    crate::walk::rel_under(top, path).unwrap_or(path).to_string()
}

// spec: drift-kit/SPEC.md §The queue-flow arm — one iteration start: the head it is keyed on, the
// label of the newest version carrying it and the date of its first stamp
#[derive(Debug, PartialEq)]
pub struct Start {
    pub head: String,
    pub label: String,
    pub date: String,
}

// spec: drift-kit/SPEC.md §The queue-flow arm — the iteration starts, newest first, keyed on the
// head, labelled by the newest committed version carrying that head and dated by its first stamp
pub fn starts(versions: &[String], want: usize) -> Vec<Start> {
    let mut out: Vec<Start> = Vec::new();
    for text in versions {
        let head = stages::first_head(text);
        if head.is_empty() || out.iter().any(|s| s.head == head) {
            continue;
        }
        let lines = stages::data_lines(text);
        let field = |l: Option<&&str>, n: usize| l.and_then(|l| l.split_whitespace().nth(n)).unwrap_or("").to_string();
        out.push(Start { head, label: field(lines.last(), 0), date: field(lines.first(), 3) });
        if out.len() == want {
            break;
        }
    }
    out
}

// spec: drift-kit/SPEC.md §The statistics view — one harvest, two renderers: a window's row,
// the name the measure review lists it under, and its span, the start stamp's date through the next start's
pub struct Window {
    pub label: String,
    pub name: String,
    pub filed: i64,
    pub drained: i64,
    pub from: String,
    pub to: String,
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let n = windows_arg(args, USAGE)?;
    say_absent_queue()?;
    let rows = match windows(Some(n))? {
        Ok(rows) => rows,
        Err(reason) => return Ok(format!("n/a ({})\n", reason)),
    };
    let mut out = String::new();
    let mut filed_sum = 0i64;
    for w in &rows {
        filed_sum += w.filed;
        out.push_str(&format!("{} filed {} drained {}\n", w.label, w.filed, w.drained));
    }
    out.push_str(&format!("mean-filed {:.1}\n", filed_sum as f64 / rows.len() as f64));
    Ok(out)
}

// spec: drift-kit/SPEC.md §The queue-flow arm — the trailing `limit` windows oldest first, every
// window where `limit` is none; the inner error is the degrade's `n/a` reason
pub fn windows(limit: Option<usize>) -> Result<Result<Vec<Window>, String>, Fault> {
    Ok(scan(limit)?.map(|(closed, _)| closed))
}

// spec: drift-kit/SPEC.md §The iteration-cost arm — the iteration the newest start opens, never a
// window, named by its label and the date it opened so a join can keep its rows from a closed window
pub struct Open {
    pub label: String,
    pub from: String,
}

// spec: drift-kit/SPEC.md §The queue-flow arm — what a window is read from: the state file whose
// history dates it and the queue file with its pool sections
pub struct Queue<'a> {
    pub state_file: &'a str,
    pub queue_file: &'a str,
    pub deferred: &'a str,
    pub icebox: &'a str,
}

// spec: drift-kit/SPEC.md §The queue-flow arm — the committed iteration starts, oldest first, and the
// blobs a reader takes at their heads
pub struct History {
    pub starts: Vec<Start>,
    top: String,
    blobs: Blobs,
    path: Option<(String, String)>,
}

impl History {
    fn heads(&self) -> Vec<String> {
        self.starts.iter().map(|s| s.head.clone()).collect()
    }

    // spec: drift-kit/SPEC.md §The measure review — each start's own name, over the whole history, so
    // an iteration a member leaves out still counts
    pub fn names(&self) -> Vec<String> {
        distinct(self.starts.iter().map(|s| s.label.as_str()))
    }

    pub fn at(&mut self, head: &str, file: &str) -> Result<Option<String>, Fault> {
        if !matches!(&self.path, Some((spelled, _)) if spelled == file) {
            let there = crate::queue::held_in(&self.top, file)?;
            let rel = there.unwrap_or_else(|| repo_path(&self.top, &crate::walk::toplevel_relative(file)));
            self.path = Some((file.to_string(), rel));
        }
        let path = self.path.as_ref().map_or(file, |(_, rel)| rel);
        self.blobs.at(head, path).map_err(Fault::tool)
    }

    // spec: drift-kit/SPEC.md §The queue-flow arm — one window per pair of consecutive starts whose
    // pools were both read
    fn windows(&self, pools: &[Option<Pool>]) -> Vec<Window> {
        self.starts
            .windows(2)
            .zip(self.names())
            .zip(pools.windows(2))
            .filter_map(|((s, name), p)| {
                let (filed, drained) = flow(p[0].as_ref()?, p[1].as_ref()?);
                Some(Window { label: s[0].label.clone(), name, filed, drained, from: s[0].date.clone(), to: s[1].date.clone() })
            })
            .collect()
    }

    fn open(&self) -> Option<Open> {
        self.starts.last().map(|s| Open { label: s.label.clone(), from: s.date.clone() })
    }
}

// spec: drift-kit/SPEC.md §The queue-flow arm — the scan stops at the n+1th start, so a long history
// buys only the blobs of the windows it prints; no limit reads the whole of it
pub fn history(state_file: &str, limit: Option<usize>) -> Result<Result<History, String>, Fault> {
    let here = crate::walk::toplevel().or_else(|_| crate::walk::cwd()).map_err(Fault::tool)?;
    let (top, state_path) = crate::queue::git_held_or(state_file, &here)?;
    let git = Git { top: top.clone() };
    let revs = match git.read(&["log", "--format=%H", "--", &state_path]) {
        Some(l) if !l.trim().is_empty() => l,
        _ => return Ok(Err(format!("no committed state file at {}", state_path))),
    };
    let mut blobs = match Blobs::open(&top) {
        Ok(b) => b,
        Err(e) => return Ok(Err(e)),
    };
    let mut found: Vec<Start> = Vec::new();
    for rev in revs.lines() {
        let text = match blobs.at(rev, &state_path).map_err(Fault::tool)? {
            Some(t) => t,
            None => continue,
        };
        for s in starts(&[text], 1) {
            if !found.iter().any(|f| f.head == s.head) {
                found.push(s);
            }
        }
        if limit.is_some_and(|n| found.len() == n + 1) {
            break;
        }
    }
    found.reverse();
    Ok(Ok(History { starts: found, top, blobs, path: None }))
}

// spec: drift-kit/SPEC.md §The queue-flow arm — the closed windows and, with them, the open
// iteration's label and start date
pub fn scan(limit: Option<usize>) -> Result<Result<(Vec<Window>, Open), String>, Fault> {
    let knob = crate::walk::knob_refused;
    let (state_file, queue_file) = (knob("DRIFT_KIT_STATE_FILE")?, knob("DRIFT_KIT_QUEUE_FILE")?);
    let (deferred, icebox) = (
        knob("DRIFT_KIT_DEFERRED_SECTION")?,
        knob("DRIFT_KIT_ICEBOX_SECTION")?,
    );
    let q = Queue { state_file: &state_file, queue_file: &queue_file, deferred: &deferred, icebox: &icebox };
    scan_in(&q, limit)
}

pub fn scan_in(q: &Queue, limit: Option<usize>) -> Result<Result<(Vec<Window>, Open), String>, Fault> {
    let mut h = match history(q.state_file, limit)? {
        Ok(h) => h,
        Err(reason) => return Ok(Err(reason)),
    };
    let open = match h.open() {
        Some(o) if h.starts.len() > 1 => o,
        _ => return Ok(Err("fewer than two iteration-start commits in reach".to_string())),
    };
    let mut pools = Vec::new();
    for head in h.heads() {
        if !stages::commit_resolves_in(&h.top, &head) {
            return Ok(Err(format!("head {} does not resolve in this clone", head)));
        }
        match h.at(&head, q.queue_file)? {
            Some(t) => pools.push(Some(pool(&t, q.deferred, q.icebox))),
            None => return Ok(Err(format!("queue absent at {}", head))),
        }
    }
    Ok(Ok((h.windows(&pools), open)))
}

// spec: drift-kit/SPEC.md §Bundled KPIs — every window in the history that can be read, for a member
// listing its events, each under its own name: one this clone cannot read is left out rather than
// ending the list
pub fn readable(q: &Queue) -> Option<(Vec<Window>, Open)> {
    let mut h = history(q.state_file, None).ok()?.ok()?;
    let open = h.open()?;
    let mut pools = Vec::new();
    for head in h.heads() {
        pools.push(h.at(&head, q.queue_file).ok()?.map(|t| pool(&t, q.deferred, q.icebox)));
    }
    Some((h.windows(&pools), open))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The queue-flow arm — `<n>` is a positive integer defaulting to five;
    // anything else is a usage error rather than a silently substituted default
    #[test]
    fn the_window_count_is_a_positive_integer_defaulting_to_five() {
        let w = |a: &[&str]| windows_arg(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>(), USAGE);
        assert_eq!(w(&[]), Ok(5));
        assert_eq!(w(&["3"]), Ok(3));
        assert!(w(&["0"]).is_err());
        assert!(w(&["+3"]).is_err());
        assert!(w(&["x"]).is_err());
        assert!(w(&["1", "2"]).is_err());
    }

    // spec: drift-kit/SPEC.md §The queue-flow arm — keyed on the head, labelled by the newest
    // version's last stamp, so a rename inside an iteration labels the window by its final name, and
    // dated by its first stamp
    #[test]
    fn a_start_is_keyed_on_its_head_and_labelled_by_the_newest_versions_last_stamp() {
        let hdr = "# h\n---\n\n";
        let versions = vec![
            format!("{}beta scope s3 2026-01-03 bbbbbbb\n", hdr),
            format!("{}renamed scope s1 2026-01-01 aaaaaaa\nrenamed build s2 2026-01-02 ccccccc\n", hdr),
            format!("{}alpha scope s1 2026-01-01 aaaaaaa\n", hdr),
            format!("{}older scope s0 2026-01-01 none\n", hdr),
        ];
        assert_eq!(
            starts(&versions, 9),
            vec![
                Start { head: "bbbbbbb".into(), label: "beta".into(), date: "2026-01-03".into() },
                Start { head: "aaaaaaa".into(), label: "renamed".into(), date: "2026-01-01".into() }
            ]
        );
        assert_eq!(starts(&versions, 1).len(), 1);
    }
}
