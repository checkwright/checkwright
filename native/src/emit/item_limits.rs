// spec: drift-kit/SPEC.md §The item limits — each work item's cost and failed rounds against what its
// owner allowed, the item source, the weights and the limits all the consumer's
use super::kpi::{decimal, is_iso_day, today_iso};
use super::stage_economics::{Cell, BOUND};
use super::{file_consult, file_survey, kfric};
use crate::exit::Fault;
use crate::walk;
use std::collections::HashMap;

pub const LIMITS: &str = "DRIFT_KIT_ITEM_LIMITS";
pub const SEVERITIES: &str = "DRIFT_KIT_ITEM_SEVERITIES";
pub const EVENTS_CMD: &str = "DRIFT_KIT_ITEM_EVENTS_CMD";
pub const BREACH_LOG: &str = "DRIFT_KIT_ITEM_BREACH_LOG";

const COST: &str = "cost";
const ROUNDS: &str = "rounds";

// spec: drift-kit/SPEC.md §The item limits — one limit row's defect, which reads after its key, so the
// knob table and the arm refuse one row one way
pub fn limit(reading: &str, value: &str) -> Result<f64, String> {
    if ![COST, ROUNDS].contains(&reading) {
        return Err(format!("names no reading, which is {} or {}", COST, ROUNDS));
    }
    decimal(value).filter(|v| *v > 0.0).ok_or_else(|| format!("'{}' is not a positive decimal", value))
}

pub fn weight(value: &str) -> Result<f64, String> {
    decimal(value).filter(|v| *v >= 0.0).ok_or_else(|| format!("'{}' is not a non-negative decimal", value))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limits {
    pub cost: Option<f64>,
    rounds: Option<f64>,
}

impl Limits {
    pub fn read() -> Result<Limits, Fault> {
        let mut out = Limits::default();
        for (name, value) in walk::knob_map(LIMITS).map_err(Fault::refused)? {
            let v = limit(&name, &value).map_err(|e| Fault::refused(format!("{}[{}] {}", LIMITS, name, e)))?;
            *(if name == COST { &mut out.cost } else { &mut out.rounds }) = Some(v);
        }
        Ok(out)
    }

    pub fn off(&self) -> bool {
        *self == Limits::default()
    }
}

// spec: drift-kit/SPEC.md §The item limits — the item source's three facts, folded per item in
// first-appearance order
#[derive(Debug, Default, PartialEq)]
struct Item {
    name: String,
    open: Option<String>,
    tasks: Vec<String>,
    rounds: Vec<(String, String)>,
}

fn items(stdout: &str) -> (Vec<Item>, usize) {
    let (mut out, mut malformed): (Vec<Item>, usize) = (Vec::new(), 0);
    for line in stdout.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let known = match f[..] {
            [_, "open", day] => is_iso_day(day),
            [_, "task", _] => true,
            [_, "round", day, _] => is_iso_day(day),
            _ => false,
        };
        if !known {
            malformed += 1;
            continue;
        }
        let at = out.iter().position(|i| i.name == f[0]).unwrap_or_else(|| {
            out.push(Item { name: f[0].to_string(), ..Item::default() });
            out.len() - 1
        });
        let item = &mut out[at];
        match f[1] {
            "open" => item.open = item.open.take().max(Some(f[2].to_string())),
            "task" => item.tasks.push(f[2].to_string()),
            _ => item.rounds.push((f[2].to_string(), f[3].to_string())),
        }
    }
    (out, malformed)
}

// spec: drift-kit/SPEC.md §The item limits — the cost reading over the task log's rows: a `≥` row and
// an `n/a` row each make the sum a lower bound, and no priced row at all is `n/a`
fn cost(log: &str, claims: impl Fn(&str) -> bool, open: &str) -> Cell {
    let (mut sum, mut bound) = (None, false);
    for row in log.lines() {
        let f: Vec<&str> = row.split_whitespace().collect();
        let [day, key, .., last] = f[..] else { continue };
        let Some(cell) = last.strip_prefix("cost=").filter(|_| day >= open && claims(key)) else { continue };
        let bare = cell.strip_prefix(BOUND);
        match bare.unwrap_or(cell).parse::<f64>().ok().filter(|v| v.is_finite()) {
            Some(v) => {
                sum = Some(sum.unwrap_or(0.0) + v);
                bound |= bare.is_some();
            }
            None => bound = true,
        }
    }
    Cell { cost: sum.map(|v| rounded(v, 1e4)), wt: None, bound: bound && sum.is_some() }
}

// spec: drift-kit/SPEC.md §The item limits — a reading is compared as printed, so no float residue
// puts an item past a limit its own line shows it at
fn rounded(v: f64, places: f64) -> f64 {
    (v * places).round() / places
}

#[derive(Debug, PartialEq)]
struct Breach {
    item: String,
    open: String,
    reading: &'static str,
    limit: f64,
    times: f64,
    bound: bool,
}

impl Breach {
    fn key(&self) -> String {
        format!("{} {} {} {}", self.item, self.open, self.reading, self.limit)
    }

    // spec: drift-kit/SPEC.md §The item limits — a ratio and never a sum, since the inbox is committed
    fn prose(&self) -> String {
        format!(
            "**`{}` is past its {} limit**, at {}{:.2} times it, in the window open since {}. Advice asked: carry on, narrow, split or stop the item?",
            self.item,
            self.reading,
            if self.bound { "at least " } else { "" },
            self.times,
            self.open
        )
    }
}

struct Read {
    text: String,
    breaches: Vec<Breach>,
}

fn read(stdout: &str, limits: &Limits, weights: &HashMap<String, f64>, log: &str) -> Read {
    let (items, malformed) = items(stdout);
    let mut claimed: HashMap<&str, Vec<&str>> = HashMap::new();
    for i in &items {
        for t in &i.tasks {
            let by = claimed.entry(t).or_default();
            if !by.contains(&i.name.as_str()) {
                by.push(&i.name);
            }
        }
    }
    let (mut text, mut breaches, mut unopened) = (String::new(), Vec::new(), 0usize);
    for i in &items {
        let Some(open) = &i.open else {
            unopened += 1;
            continue;
        };
        let (mut past, mut cells) = (String::new(), String::new());
        let mut hold = |reading: &'static str, printed: String, value: Option<f64>, bound: bool, limit: f64| {
            cells.push_str(&format!(" {}={}/{}", reading, printed, limit));
            if let Some(v) = value.filter(|v| *v > limit) {
                past.push_str(&format!(" {}", reading));
                breaches.push(Breach { item: i.name.clone(), open: open.clone(), reading, limit, times: v / limit, bound });
            }
        };
        if let Some(limit) = limits.cost {
            let c = cost(log, |k| claimed.get(k).is_some_and(|by| by[..] == [i.name.as_str()]), open);
            hold(COST, c.cost_text(), c.cost, c.bound, limit);
        }
        if let Some(limit) = limits.rounds {
            let of = i.rounds.iter().filter(|(day, _)| day >= open);
            let n = rounded(of.fold(0.0, |n, (_, s)| n + weights.get(s).copied().unwrap_or(1.0)), 1e6);
            hold(ROUNDS, n.to_string(), Some(n), false, limit);
        }
        let state = if past.is_empty() { "within".to_string() } else { format!("past{}", past) };
        text.push_str(&format!("{} {} since {}:{}\n", i.name, state, open, cells));
    }
    let twice = claimed.values().filter(|by| by.len() > 1).count();
    for (n, what) in [
        (malformed, "item-source line(s) off the line grammar (skipped)"),
        (unopened, "item(s) with no `open` line, not read"),
        (twice, "task key(s) two items claim, counted for neither"),
    ] {
        if n > 0 {
            text.push_str(&format!("  {} {}\n", n, what));
        }
    }
    Read { text, breaches }
}

// spec: drift-kit/SPEC.md §The item limits — each breach the log does not already hold is filed and
// then recorded; in a linked worktree neither happens and the bullet is printed to be handed back
fn settle(
    breaches: &[Breach],
    log: &str,
    linked: bool,
    file: impl Fn(&str) -> Result<String, Fault>,
    record: impl Fn(&str) -> Result<(), Fault>,
) -> Result<String, Fault> {
    let filed = |b: &&Breach| !log.lines().any(|l| l.split_once(' ').is_some_and(|(_, rest)| rest == b.key()));
    let mut out = String::new();
    for b in breaches.iter().filter(filed) {
        if linked {
            out.push_str(&format!(
                "  not filed from a linked worktree, hand it back: {}\n",
                file_consult::bullet(&today_iso(), &b.prose())
            ));
            continue;
        }
        out.push_str(&format!("  filed: {}\n", file(&b.prose())?));
        record(&format!("{} {}", today_iso(), b.key()))?;
    }
    Ok(out)
}

fn record(line: &str) -> Result<(), Fault> {
    let (path, spelled) = file_survey::anchored_capture_fault(BREACH_LOG)?;
    let path = std::path::Path::new(&path);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    kfric::append_creating(path, &format!("{}\n", line))
        .map_err(|e| Fault::tool(format!("cannot append to {}: {}", spelled, e)))
}

fn capture(path: &str) -> String {
    std::fs::read(walk::capture_path(path)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

pub fn report(stdout: &str, limits: &Limits, consult: bool) -> Result<String, Fault> {
    let mut weights = HashMap::new();
    for (name, value) in walk::knob_map(SEVERITIES).map_err(Fault::refused)? {
        let w = weight(&value).map_err(|e| Fault::refused(format!("{}[{}] {}", SEVERITIES, name, e)))?;
        weights.insert(name, w);
    }
    let log = match limits.cost {
        Some(_) => capture(&walk::knob_refused("DRIFT_KIT_TASK_ECONOMICS_LOG")?),
        None => String::new(),
    };
    let Read { mut text, breaches } = read(stdout, limits, &weights, &log);
    if consult {
        let filed = capture(&walk::knob_refused(BREACH_LOG)?);
        text.push_str(&settle(&breaches, &filed, walk::main_checkout_root().is_some(), file_consult::file, record)?);
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS_BOTH: Limits = Limits { cost: Some(10.0), rounds: Some(2.0) };

    // spec: drift-kit/SPEC.md §The item limits — the source's three shapes, the latest open standing,
    // and every other shape counted
    #[test]
    fn the_item_source_reads_three_facts_a_line() {
        let (read, malformed) = items(
            "a open 2026-01-02\na open 2026-01-05\na open 2026-01-03\n  a   task  t1 \na round 2026-01-06 none\nb task t2\n",
        );
        assert_eq!(malformed, 0);
        assert_eq!(read.len(), 2);
        assert_eq!((read[0].open.as_deref(), &read[0].tasks[..]), (Some("2026-01-05"), &["t1".to_string()][..]));
        assert_eq!(read[0].rounds, [("2026-01-06".to_string(), "none".to_string())]);
        assert_eq!((read[1].name.as_str(), read[1].open.as_deref()), ("b", None));
        for bad in [
            "",
            "a open",
            "a open 2026-02-30",
            "a open 2026-01-01 more",
            "a task",
            "a task t u",
            "a round 2026-01-01",
            "a round x none",
            "a round 2026-01-01 none more",
            "a closed 2026-01-01",
        ] {
            let (read, malformed) = items(&format!("{}\n", bad));
            assert_eq!((read.len(), malformed), (0, 1), "{:?}", bad);
        }
    }

    // spec: drift-kit/SPEC.md §The item limits — a lower bound over the limit is past it, an `n/a` never
    // is, and a reading at its limit is within
    #[test]
    fn a_reading_is_past_only_over_its_limit() {
        let log = "2026-01-02 t1 m in=1 cost=9.9\n2026-01-02 t1 n in=1 cost=≥0.1\n2026-01-02 t2 m in=1 cost=n/a\n\
                   2026-01-02 t3 m in=1 cost=≥10.5\n2026-01-01 t3 m in=1 cost=5\n";
        let source = "a open 2026-01-02\na task t1\na round 2026-01-02 x\na round 2026-01-02 y\nb open 2026-01-02\n\
                      b task t2\nc open 2026-01-02\nc task t3\nc round 2026-01-01 x\nc round 2026-01-02 heavy\nd open 2026-01-02\n";
        let weights = HashMap::from([("heavy".to_string(), 2.5)]);
        let r = read(source, &LIMITS_BOTH, &weights, log);
        assert_eq!(
            r.text,
            "a within since 2026-01-02: cost=≥10.0000/10 rounds=2/2\nb within since 2026-01-02: cost=n/a/10 rounds=0/2\n\
             c past cost rounds since 2026-01-02: cost=≥10.5000/10 rounds=2.5/2\nd within since 2026-01-02: cost=n/a/10 rounds=0/2\n"
        );
        let past: Vec<String> = r.breaches.iter().map(Breach::key).collect();
        assert_eq!(past, ["c 2026-01-02 cost 10", "c 2026-01-02 rounds 2"]);
        assert!(r.breaches[0].prose().contains("at least 1.05 times"), "{}", r.breaches[0].prose());
        assert!(!r.breaches[0].prose().contains("10.5"), "{}", r.breaches[0].prose());
    }

    // spec: drift-kit/SPEC.md §The item limits — filed once per item, window, reading and limit; in a
    // linked worktree nothing is filed or recorded and the bullet is printed
    #[test]
    fn a_breach_is_filed_once_and_never_from_a_linked_worktree() {
        let _g = crate::knobenv::lock();
        let source = "a open 2026-01-02\na round 2026-01-02 x\na round 2026-01-02 x\na round 2026-01-02 x\n";
        let breaches = read(source, &LIMITS_BOTH, &HashMap::new(), "").breaches;
        let recorded = std::cell::RefCell::new(String::new());
        let file = |prose: &str| Ok(format!("- {}", prose));
        let record = |line: &str| {
            recorded.borrow_mut().push_str(&format!("{}\n", line));
            Ok(())
        };
        let first = settle(&breaches, "", false, file, record).unwrap();
        assert!(first.starts_with("  filed: - **`a` is past its rounds limit**, at 1.50 times it"), "{}", first);
        let log = recorded.borrow().clone();
        assert!(log.ends_with(" a 2026-01-02 rounds 2\n"), "{}", log);
        assert_eq!(settle(&breaches, &log, false, file, record).unwrap(), "");
        assert!(!settle(&breaches, "2026-01-03 a 2026-01-02 rounds 1\n", false, file, record).unwrap().is_empty());

        let refuse = |_: &str| -> Result<String, Fault> { panic!("filed from a linked worktree") };
        let linked = settle(&breaches, "", true, refuse, |_| panic!("recorded from a linked worktree")).unwrap();
        assert!(linked.contains("hand it back: - ") && linked.contains("`a` is past its rounds limit"), "{}", linked);
    }

    // spec: drift-kit/SPEC.md §The item limits — a limit is a positive decimal under a known reading, a
    // weight a non-negative one
    #[test]
    fn a_limit_or_a_weight_off_its_shape_is_refused() {
        assert_eq!((limit("cost", "12.5"), limit("rounds", "3")), (Ok(12.5), Ok(3.0)));
        assert_eq!((weight("0"), weight("0.5")), (Ok(0.0), Ok(0.5)));
        for (reading, value) in [("tokens", "3"), ("cost", "0"), ("cost", "-1"), ("rounds", "x"), ("rounds", ""), ("cost", "$5")] {
            assert!(limit(reading, value).is_err(), "{}={}", reading, value);
        }
        for bad in ["-1", "x", ""] {
            assert!(weight(bad).is_err(), "{}", bad);
        }
    }
}
