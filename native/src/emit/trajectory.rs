// spec: drift-kit/SPEC.md §The published-evidence extractor — the governed-trajectory table, a
// pure function of committed history. The stage roster and the evidence-surface pair are the
// consumer's vocabulary and are knobs; not one stage name is written here.
use crate::history::{Blobs, Git};
use crate::walk;
use std::collections::{HashMap, HashSet};

const SURFACES_KNOB: &str = "DRIFT_KIT_TRAJECTORY_SURFACES";
const GATES_KNOB: &str = "DRIFT_KIT_GATES_FILE";
const STAGES_KNOB: &str = "DRIFT_KIT_STAGES";

// spec: drift-kit/SPEC.md §The published-evidence extractor — the close stamp is the row's
// existence condition, so the stage that closes an iteration is the one fixed name the table's
// shape depends on rather than a roster member it renders
const CLOSE_STAGE: &str = "close";

pub const LIMITS: &str = "No controlled ungoverned baseline exists: every row is the governed arm's own \
history, so the table shows a trajectory, not an effect measured against a control.\n\n\
Knowledge-friction counts are excluded: their log is gitignored per-iteration scratch, not \
committed history, so the extractor cannot harvest them.\n";

// spec: gate-sdk/SPEC.md §The consumer remainder cohort — the extractor anchored itself with a
// `cd` to the toplevel and fell back to the cwd outside a repository, where every git read then
// fails and the table degrades to its one n/a row. Both halves are reproduced.
fn toplevel() -> String {
    crate::walk::toplevel()
        .or_else(|_| crate::walk::cwd())
        .unwrap_or_else(|_| ".".to_string())
}


// spec: drift-kit/SPEC.md §The published-evidence extractor — each stage's slot label is its
// shortest prefix unique among the roster; header legend and cells read this one map so they
// cannot drift, and a non-colliding roster reduces every label to its single letter.
fn abbreviations(stages: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in stages {
        let chars: Vec<char> = s.chars().collect();
        let mut len = 1usize;
        while len < chars.len() {
            let pfx: String = chars[..len].iter().collect();
            let collide = stages
                .iter()
                .any(|o| o != s && o.chars().take(len).collect::<String>() == pfx);
            if !collide {
                break;
            }
            len += 1;
        }
        out.push(chars[..len.min(chars.len())].iter().collect());
    }
    out
}

// spec: gate-sdk/SPEC.md §The non-gate arm — `date -d` over git's own `--date=short` output was a
// day-difference dressed as an epoch subtraction, so it becomes a civil-date-to-day-count helper
// needing no dependency; it is also exact where the shell form truncated across a DST boundary.
// spec: drift-kit/SPEC.md §The install-evidence projection — the sibling projection's day spans are
// the same civil-date arithmetic, so it imports this one rather than a second implementation.
pub(super) fn days_from_civil(date: &str) -> Option<i64> {
    let mut it = date.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    if it.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

#[derive(Default)]
struct Iteration {
    stages: Vec<String>,
    close: Option<String>,
    close_date: String,
    feat: usize,
    debt: usize,
    amendments: usize,
    max_lag: i64,
    val_suites: usize,
    val_fail: i64,
    val_present: bool,
    gates: Option<usize>,
}

// spec: drift-kit/SPEC.md §The statistics view — one harvest, two renderers: a closed iteration's
// harvested fields, read by this arm's table and by the statistics view in process
pub struct Closed {
    pub name: String,
    pub close: String,
    pub close_date: String,
    pub stages: Vec<String>,
    pub feat: usize,
    pub debt: usize,
    pub amendments: usize,
    pub max_lag: i64,
    pub val_present: bool,
    pub val_suites: usize,
    pub val_fail: i64,
    pub gates: Option<usize>,
}

pub struct Harvest {
    pub top: String,
    pub state_file: String,
    pub state_present: bool,
    pub roster: Vec<String>,
    pub closed: Vec<Closed>,
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — the harvest's stamp grammar, the
// `^\+<iter> <stage> ` the shell form pre-filtered its diff with: one space each side of the
// stage token and a kebab iteration, which is what keeps a `+++ b/...` header out.
fn added_stamp<'a>(line: &'a str, stages: &[String]) -> Option<(&'a str, &'a str)> {
    let rest = line.strip_prefix('+')?;
    let space = rest.find(' ')?;
    let (iter, tail) = (&rest[..space], &rest[space + 1..]);
    if iter.is_empty()
        || !iter
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return None;
    }
    for s in stages {
        if let Some(after) = tail.strip_prefix(s.as_str()) {
            if after.starts_with(' ') {
                return Some((iter, &tail[..s.len()]));
            }
        }
    }
    None
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — iteration+stages harvest; the state
// file truncates at scope, so history keeps every stamp and the committed file keeps only the
// live one. Order is first-seen, which is chronological under `--reverse`.
fn harvest_stamps(
    git: &Git,
    state_file: &str,
    stages: &[String],
    order: &mut Vec<String>,
    iters: &mut HashMap<String, Iteration>,
) {
    if !git.has(&["cat-file", "-e", &format!("HEAD:{}", state_file)]) {
        return;
    }
    for (commit, line) in crate::history::added_lines(git, state_file) {
        let (iter, stage) = match added_stamp(&line, stages) {
            Some(v) => v,
            None => continue,
        };
        let e = iters.entry(iter.to_string()).or_insert_with(|| {
            order.push(iter.to_string());
            Iteration::default()
        });
        if !e.stages.iter().any(|s| s == stage) {
            e.stages.push(stage.to_string());
        }
        // spec: drift-kit/SPEC.md §The statistics view — the deferred age counts to the close
        // stamp's own date, its fourth field: the last close stamp's, as the commit is
        if stage == CLOSE_STAGE {
            e.close = Some(commit.clone());
            e.close_date = line[1..].split(' ').nth(3).unwrap_or_default().to_string();
        }
    }
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — HEAD's commit graph from one log walk,
// each commit's parents and subject, so every range is a set difference taken in process
#[derive(Default)]
struct Graph {
    ids: HashMap<String, usize>,
    hashes: Vec<String>,
    subjects: Vec<String>,
    parents: Vec<Vec<usize>>,
}

impl Graph {
    fn parse(log: &str) -> Graph {
        let mut g = Graph::default();
        let mut named: Vec<Vec<String>> = Vec::new();
        for line in log.lines() {
            let mut f = line.splitn(3, '\x1f');
            let h = f.next().unwrap_or_default();
            if h.is_empty() || g.ids.contains_key(h) {
                continue;
            }
            g.ids.insert(h.to_string(), g.hashes.len());
            g.hashes.push(h.to_string());
            named.push(f.next().unwrap_or_default().split_whitespace().map(String::from).collect());
            g.subjects.push(f.next().unwrap_or_default().to_string());
        }
        g.parents = named
            .iter()
            .map(|ps| ps.iter().filter_map(|p| g.ids.get(p).copied()).collect())
            .collect();
        g
    }

    // spec: drift-kit/SPEC.md §The published-evidence extractor — the commits reachable from `from`
    // and outside `stop`, which is `git log <prev>..<from>` when `stop` is `<prev>`'s ancestry, and
    // whether the walk met `mark`
    fn walk(&self, from: usize, stop: &[bool], mark: Option<usize>) -> (Vec<usize>, bool) {
        let mut seen = vec![false; self.hashes.len()];
        let (mut stack, mut out, mut met) = (vec![from], Vec::new(), false);
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            met |= mark == Some(i);
            if stop[i] {
                continue;
            }
            out.push(i);
            stack.extend(&self.parents[i]);
        }
        (out, met)
    }

    fn ancestry(&self, from: Option<usize>) -> Vec<bool> {
        let none = vec![false; self.hashes.len()];
        let mut set = none.clone();
        for i in from.map(|c| self.walk(c, &none, None).0).unwrap_or_default() {
            set[i] = true;
        }
        set
    }
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — every range-scoped column freezes at
// (close(N-1), close(N)]; the first row's boundary is the empty one, so it takes every ancestor up
// to its own close commit. A boundary this clone cannot resolve leaves the row's range empty.
fn harvest_ranges(
    git: &Git,
    order: &[String],
    iters: &mut HashMap<String, Iteration>,
) -> HashMap<String, String> {
    let graph = git
        .read(&["log", "--format=%H%x1f%P%x1f%s", "HEAD"])
        .map(|l| Graph::parse(&l))
        .unwrap_or_default();
    let mut owner: HashMap<String, String> = HashMap::new();
    let mut prev: Option<String> = None;
    let mut below = vec![false; graph.hashes.len()];
    for it in order {
        let close = match iters.get(it).and_then(|e| e.close.clone()) {
            Some(c) => c,
            None => continue,
        };
        let at = graph.ids.get(&close).copied();
        let bound = prev.as_ref().map(|p| graph.ids.get(p).copied());
        let (mut feat, mut debt) = (0usize, 0usize);
        match (at, bound) {
            (Some(c), None | Some(Some(_))) => {
                let (range, met) = graph.walk(c, &below, bound.flatten());
                for &i in &range {
                    owner.insert(graph.hashes[i].clone(), it.clone());
                    let subj = &graph.subjects[i];
                    if subj.starts_with("feat") {
                        feat += 1;
                    } else if subj.starts_with("fix") || subj.starts_with("refactor") {
                        debt += 1;
                    }
                }
                if met || bound.is_none() {
                    for i in range {
                        below[i] = true;
                    }
                } else {
                    below = graph.ancestry(at);
                }
            }
            _ => below = graph.ancestry(at),
        }
        if let Some(e) = iters.get_mut(it) {
            e.feat = feat;
            e.debt = debt;
        }
        prev = Some(close);
    }
    owner
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — amendment-latency harvest: the span
// from the commit that added an amendment to the one that deleted it, attributed to the closed
// iteration owning the deletion. Fixture and template paths are neither, so both are excluded.
fn harvest_amendments(
    git: &Git,
    owner: &HashMap<String, String>,
    iters: &mut HashMap<String, Iteration>,
) {
    let log = match git.read(&[
        "log",
        "--reverse",
        "--format=COMMIT %H %ad",
        "--date=short",
        "--diff-filter=AD",
        "--name-status",
        "--",
        "*/SPEC-*.md",
        "SPEC-*.md",
    ]) {
        Some(l) => l,
        None => return,
    };
    let mut added: HashMap<String, String> = HashMap::new();
    let mut commit = String::new();
    let mut date = String::new();
    for line in log.lines() {
        if let Some(rest) = line.strip_prefix("COMMIT ") {
            let mut f = rest.split_whitespace();
            commit = f.next().unwrap_or_default().to_string();
            date = f.next().unwrap_or_default().to_string();
            continue;
        }
        let (kind, path) = match line.split_once('\t') {
            Some(v) => v,
            None => continue,
        };
        if path.contains("/gate-tests/") || path.contains("/templates/") {
            continue;
        }
        match kind {
            "A" => {
                added.insert(path.to_string(), date.clone());
            }
            "D" => {
                let add_date = match added.get(path) {
                    Some(d) => d,
                    None => continue,
                };
                let it = match owner.get(&commit) {
                    Some(i) => i.clone(),
                    None => continue,
                };
                let (a, d) = match (days_from_civil(add_date), days_from_civil(&date)) {
                    (Some(a), Some(d)) => (a, d),
                    _ => continue,
                };
                if let Some(e) = iters.get_mut(&it) {
                    e.amendments += 1;
                    e.max_lag = e.max_lag.max(d - a);
                }
            }
            _ => {}
        }
    }
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — validate-attestation harvest: the
// evidence manifest truncates at scope too, so the union over every committed revision of it is
// what the whole history attested, deduplicated because a stamp survives across commits.
fn harvest_validate(
    git: &Git,
    blobs: &mut Option<Blobs>,
    evidence_file: &str,
    iters: &mut HashMap<String, Iteration>,
) {
    if evidence_file.is_empty()
        || !git.has(&["cat-file", "-e", &format!("HEAD:{}", evidence_file)])
    {
        return;
    }
    let revs = match git.read(&["log", "--format=%H", "--", evidence_file]) {
        Some(r) => r,
        None => return,
    };
    let mut seen: HashSet<String> = HashSet::new();
    for c in revs.split_whitespace() {
        let blob = match blob_at(blobs, c, evidence_file) {
            Some(b) => b,
            None => continue,
        };
        for line in blob.lines() {
            if is_attestation(line) {
                seen.insert(line.to_string());
            }
        }
    }
    for stamp in seen {
        let mut f = stamp.splitn(3, ' ');
        let it = f.next().unwrap_or_default();
        let _suite = f.next();
        let rest = f.next().unwrap_or_default();
        if it.is_empty() {
            continue;
        }
        let e = iters.entry(it.to_string()).or_default();
        e.val_present = true;
        e.val_suites += 1;
        e.val_fail += fail_count(rest);
    }
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — the failures one line attests: the
// value after its last `fail=`, so the fields a later manifest major appends past the eighth leave it
fn fail_count(rest: &str) -> i64 {
    if rest.contains("fail=0 ") {
        return 0;
    }
    let Some(at) = rest.rfind("fail=") else { return 0 };
    let v = rest[at + 5..].split(' ').next().unwrap_or_default();
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }
    v.parse::<i64>().unwrap_or(0)
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — every committed blob the harvest reads
// through one batched reader; a reader that failed answers nothing from then on, as a failed read does
fn blob_at(blobs: &mut Option<Blobs>, rev: &str, path: &str) -> Option<String> {
    match blobs.as_mut()?.at(rev, path) {
        Ok(b) => b,
        Err(_) => {
            *blobs = None;
            None
        }
    }
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — `^[a-z0-9-]+ [a-z_]+ sha256=`: the
// attestation grammar, so a comment or a header line in the manifest is not counted as a suite
fn is_attestation(line: &str) -> bool {
    let (a, rest) = match line.split_once(' ') {
        Some(v) => v,
        None => return false,
    };
    if a.is_empty()
        || !a
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return false;
    }
    let (b, rest) = match rest.split_once(' ') {
        Some(v) => v,
        None => return false,
    };
    if b.is_empty() || !b.bytes().all(|c| c.is_ascii_lowercase() || c == b'_') {
        return false;
    }
    rest.starts_with("sha256=")
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — gate-roster growth: the registry's
// member count at the iteration's own close commit, so the column is history and not today's
fn harvest_gate_counts(blobs: &mut Option<Blobs>, gates_file: &str, iters: &mut HashMap<String, Iteration>) {
    for e in iters.values_mut() {
        let close = match &e.close {
            Some(c) => c.clone(),
            None => continue,
        };
        e.gates = blob_at(blobs, &close, gates_file)
            .map(|roster| {
                roster
                    .lines()
                    .filter(|l| {
                        let t = l.trim_start_matches([' ', '\t']);
                        !t.is_empty() && !t.starts_with('#')
                    })
                    .count()
            });
    }
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — one slot per configured stage in
// roster order, present as its roster-unique abbreviation or absent as '·'
fn render_stages(seen: &[String], stages: &[String], abbr: &[String]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for (i, s) in stages.iter().enumerate() {
        if seen.iter().any(|x| x == s) {
            out.push(&abbr[i]);
        } else {
            out.push("·");
        }
    }
    out.join(" ")
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — the *bare* arm prints the committed
// projection and `--human` prepends the advisory header, inverting the shell tool's default: an
// arm returns the document, else the comparator compares against a banner.
pub fn emit(args: &[String]) -> Result<String, crate::exit::Fault> {
    let human = args.iter().any(|a| a == "--human");
    let h = harvest().map_err(crate::exit::Fault::refused)?;
    let abbr = abbreviations(&h.roster);
    let legend = abbr.join(" ");

    let mut out = String::new();
    if human {
        out.push_str("=== Governed trajectory (advisory — this repo's own committed history) ===\n");
        out.push_str(
            "One row per closed iteration; pure function of committed history (drift-kit/SPEC.md).\n",
        );
        out.push('\n');
    }
    // spec: drift-kit/SPEC.md §The published-evidence extractor — both limits ride every path
    out.push_str(LIMITS);
    out.push('\n');
    out.push_str(&format!(
        "| iteration | stages ({}) | commits (feat/debt) | amendments (merged · max lag) | validate (suites) | gates.list |\n",
        legend
    ));
    out.push_str("| --- | --- | --- | --- | --- | --- |\n");

    if !h.state_present {
        out.push_str(&format!("| n/a (no {}) | · | · | · | · | · |\n", h.state_file));
        return Ok(out);
    }

    for e in &h.closed {
        let amend = if e.amendments == 0 {
            "0".to_string()
        } else {
            format!("{} · ≤{}d", e.amendments, e.max_lag)
        };
        let val = if e.val_present {
            if e.val_fail == 0 {
                format!("{}s clean", e.val_suites)
            } else {
                format!("{}s {}✗", e.val_suites, e.val_fail)
            }
        } else {
            "n/a (pre-evidence-kit)".to_string()
        };
        out.push_str(&format!(
            "| {} | {} | {}f/{}d | {} | {} | {} |\n",
            e.name,
            render_stages(&e.stages, &h.roster, &abbr),
            e.feat,
            e.debt,
            amend,
            val,
            e.gates.map_or_else(|| "n/a".to_string(), |g| g.to_string())
        ));
    }
    Ok(out)
}

// spec: drift-kit/SPEC.md §The published-evidence extractor — the closed iterations in emission
// order with every harvested field; an absent state file reads `state_present` false and no row
pub fn harvest() -> Result<Harvest, String> {
    let surfaces = walk::knob_scalar(SURFACES_KNOB)?;
    let mut fields = surfaces.split_whitespace();
    let state = fields.next().unwrap_or_default().to_string();
    let evidence_file = fields.next().unwrap_or_default().to_string();
    let gates_file = walk::knob_scalar(GATES_KNOB)?;
    let roster = walk::knob_array(STAGES_KNOB)?;

    // spec: gate-sdk/SPEC.md §Layout and configuration — every surface is a `HEAD:` path in the
    // repository that holds the state file, so each is read relative to that repository's toplevel
    let (top, state_file) = crate::queue::git_held_or(&state, &toplevel()).map_err(|f| f.message)?;
    let held = |p: &str| -> Result<String, String> {
        Ok(crate::queue::held_in(&top, p).map_err(|f| f.message)?.unwrap_or_else(|| walk::folded(p)))
    };
    let (evidence_file, gates_file) = (held(&evidence_file)?, held(&gates_file)?);
    let git = Git { top: top.clone() };
    let state_present = git.has(&["cat-file", "-e", &format!("HEAD:{}", state_file)]);
    let mut order: Vec<String> = Vec::new();
    let mut iters: HashMap<String, Iteration> = HashMap::new();
    harvest_stamps(&git, &state_file, &roster, &mut order, &mut iters);
    let owner = harvest_ranges(&git, &order, &mut iters);
    harvest_amendments(&git, &owner, &mut iters);
    let mut blobs = Blobs::open(&git.top).ok();
    harvest_validate(&git, &mut blobs, &evidence_file, &mut iters);
    harvest_gate_counts(&mut blobs, &gates_file, &mut iters);

    let mut closed = Vec::new();
    if state_present {
        for name in order {
            if let Some(e) = iters.remove(&name).filter(|e| e.close.is_some()) {
                closed.push(Closed {
                    name,
                    close: e.close.unwrap_or_default(),
                    close_date: e.close_date,
                    stages: e.stages,
                    feat: e.feat,
                    debt: e.debt,
                    amendments: e.amendments,
                    max_lag: e.max_lag,
                    val_present: e.val_present,
                    val_suites: e.val_suites,
                    val_fail: e.val_fail,
                    gates: e.gates,
                });
            }
        }
    }
    Ok(Harvest {
        top,
        state_file,
        state_present,
        roster,
        closed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The published-evidence extractor — a non-colliding roster reduces
    // every label to its single letter, and a colliding pair grows only until it separates
    #[test]
    fn a_slot_label_is_the_shortest_prefix_unique_among_the_roster() {
        let five: Vec<String> = ["scope", "align", "build", "validate", "close"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(abbreviations(&five), vec!["s", "a", "b", "v", "c"]);
        let six: Vec<String> = ["scope", "spec", "align", "build", "validate", "close"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(abbreviations(&six), vec!["sc", "sp", "a", "b", "v", "c"]);
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the day count the `date -d` subtraction stood
    // for, including the leap day the shell form's epoch arithmetic also crossed
    #[test]
    fn a_civil_date_converts_to_a_day_count_and_a_malformed_one_to_nothing() {
        let a = days_from_civil("2026-08-16").expect("a valid date");
        let b = days_from_civil("2026-08-18").expect("a valid date");
        assert_eq!(b - a, 2);
        assert_eq!(
            days_from_civil("2024-03-01").unwrap() - days_from_civil("2024-02-28").unwrap(),
            2,
            "2024 is a leap year"
        );
        assert_eq!(days_from_civil("1970-01-01"), Some(0));
        assert!(days_from_civil("not-a-date").is_none());
        assert!(days_from_civil("2026-13-01").is_none());
    }

    // spec: drift-kit/SPEC.md §The published-evidence extractor — the pre-filter the harvest ran
    // its diff through: a `+++ b/...` header and a stamp naming an unconfigured stage are both
    // outside the grammar, which is what keeps the harvest from reading diff furniture as history
    #[test]
    fn only_an_added_stamp_naming_a_configured_stage_is_harvested() {
        let stages: Vec<String> = ["scope", "build", "close"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            added_stamp("+my-iter build abc123 2026-01-01", &stages),
            Some(("my-iter", "build"))
        );
        assert!(added_stamp("+++ b/.workflow/WORKFLOW-STATE.txt", &stages).is_none());
        assert!(added_stamp("+my-iter deploy abc 2026-01-01", &stages).is_none());
        assert!(added_stamp("+my-iter buildx abc 2026-01-01", &stages).is_none());
        assert!(added_stamp("+My-Iter build abc 2026-01-01", &stages).is_none());
        assert!(added_stamp("-my-iter build abc 2026-01-01", &stages).is_none());
        assert!(added_stamp("+my-iter build", &stages).is_none());
    }

    // spec: drift-kit/SPEC.md §The published-evidence extractor — `^[a-z0-9-]+ [a-z_]+ sha256=`
    #[test]
    fn an_attestation_is_three_fields_the_third_a_sha256() {
        assert!(is_attestation("my-iter gate_tests sha256=abc fail=0 "));
        assert!(!is_attestation("# a comment line"));
        assert!(!is_attestation("my-iter gate_tests md5=abc"));
        assert!(!is_attestation("My-Iter gate_tests sha256=abc"));
        assert!(!is_attestation("my-iter unit control=c scenario=t witnessed=red 2026-01-01 commit=- cmd=abc"));
    }

    // spec: drift-kit/SPEC.md §The published-evidence extractor — a v2 suite line's appended fields
    // spell no `fail=`, so it is an attestation and its fail sum is the eighth-field reading
    #[test]
    fn a_v2_suite_line_reads_as_its_v1_prefix() {
        let tail = format!("commit={} tree=clean cmd={} origin=imported", "a".repeat(40), "b".repeat(64));
        let v2 = format!("my-iter unit sha256={} pass=4 fail=3 ignore=0 verdict=new-failures 2026-01-01 {}", "c".repeat(64), tail);
        assert!(is_attestation(&v2));
        let rest = v2.splitn(3, ' ').nth(2).unwrap();
        assert_eq!(fail_count(rest), 3);
        let clean = v2.replace("fail=3", "fail=0");
        assert_eq!(fail_count(clean.splitn(3, ' ').nth(2).unwrap()), 0);
    }

    // spec: drift-kit/SPEC.md §The published-evidence extractor — the in-process range is `git log
    // <prev>..<close>` over a merge: the side branch joins the range its merge closes, and a walk
    // from a close off the previous one's line meets no boundary
    #[test]
    fn a_range_is_the_ancestry_difference_a_range_log_would_list() {
        let g = Graph::parse("d\x1fb c\x1fmerge\nc\x1fa\x1ffeat: c\nb\x1fa\x1ffix: b\na\x1f\x1ffeat: a\ne\x1fa\x1fside\n");
        let names = |ids: Vec<usize>| {
            let mut v: Vec<&str> = ids.into_iter().map(|i| g.hashes[i].as_str()).collect();
            v.sort();
            v
        };
        let b = g.ids["b"];
        let (range, met) = g.walk(g.ids["d"], &g.ancestry(Some(b)), Some(b));
        assert_eq!((names(range), met), (vec!["c", "d"], true));
        let (range, met) = g.walk(g.ids["e"], &g.ancestry(Some(b)), Some(b));
        assert_eq!((names(range), met), (vec!["e"], false));
        assert_eq!(names(g.walk(b, &g.ancestry(None), None).0), vec!["a", "b"]);
        assert_eq!(g.subjects[g.ids["c"]], "feat: c");
    }
}
