// spec: drift-kit/SPEC.md §The item limits — each work item's cost and failed rounds against what its
// owner allowed, the item source, the weights and the limits all the consumer's
use super::kpi::{decimal, is_iso_day, today_iso};
use super::stage_economics::{priced, Cell};
use super::{file_consult, file_survey, kfric};
use crate::exit::{self, Fault};
use crate::{proc, walk};
use std::collections::HashMap;

pub const LIMITS: &str = "DRIFT_KIT_ITEM_LIMITS";
pub const SEVERITIES: &str = "DRIFT_KIT_ITEM_SEVERITIES";
pub const EVENTS_CMD: &str = "DRIFT_KIT_ITEM_EVENTS_CMD";
pub const BREACH_LOG: &str = "DRIFT_KIT_ITEM_BREACH_LOG";
pub const BREACH_CMD: &str = "DRIFT_KIT_ITEM_BREACH_CMD";
pub const BREACH_TIMEOUT: &str = "DRIFT_KIT_ITEM_BREACH_TIMEOUT";

const COST: &str = "cost";
const ROUNDS: &str = "rounds";

const OFF: &str = "off";

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    reading: &'static str,
    class: Option<String>,
    limit: Option<f64>,
}

// spec: drift-kit/SPEC.md §The item limits — one limit row, its defect reading after its key, so the
// knob table and the arm refuse one row one way
pub fn limit(key: &str, value: &str) -> Result<Row, String> {
    let (named, class) = match key.split_once(':') {
        Some((r, c)) => (r, Some(c)),
        None => (key, None),
    };
    let Some(reading) = [COST, ROUNDS].into_iter().find(|r| *r == named) else {
        return Err(format!("names no reading, which is {} or {}", COST, ROUNDS));
    };
    if class == Some("") {
        return Err("names an empty class".to_string());
    }
    if class.is_some_and(|c| c.contains(char::is_whitespace)) {
        return Err("names a class holding whitespace, which no item can carry".to_string());
    }
    let shape = if class.is_some() { "neither a positive decimal nor off" } else { "not a positive decimal" };
    let limit = match value {
        OFF if class.is_some() => None,
        _ => Some(decimal(value).filter(|v| *v > 0.0).ok_or_else(|| format!("'{}' is {}", value, shape))?),
    };
    Ok(Row { reading, class: class.map(str::to_string), limit })
}

pub fn weight(value: &str) -> Result<f64, String> {
    decimal(value).filter(|v| *v >= 0.0).ok_or_else(|| format!("'{}' is not a non-negative decimal", value))
}

#[derive(Debug, PartialEq)]
pub struct Limits(Vec<Row>);

impl Limits {
    pub fn read() -> Result<Limits, Fault> {
        let row = |(name, value): (String, String)| {
            limit(&name, &value).map_err(|e| Fault::refused(format!("{}[{}] {}", LIMITS, name, e)))
        };
        let rows = walk::knob_map(LIMITS).map_err(Fault::refused)?;
        Ok(Limits(rows.into_iter().map(row).collect::<Result<_, _>>()?))
    }

    pub fn off(&self) -> bool {
        self.0.iter().all(|r| r.limit.is_none())
    }

    pub fn reads_cost(&self) -> bool {
        self.0.iter().any(|r| r.reading == COST && r.limit.is_some())
    }

    // spec: drift-kit/SPEC.md §The item limits — a class row replaces the plain row for its reading,
    // `off` included
    fn of(&self, reading: &str, class: Option<&str>) -> Option<f64> {
        let row = |class: Option<&str>| self.0.iter().find(|r| r.reading == reading && r.class.as_deref() == class);
        class.and_then(|c| row(Some(c))).or_else(|| row(None)).and_then(|r| r.limit)
    }

    fn unnamed(&self, class: &str) -> bool {
        let mut named = self.0.iter().filter_map(|r| r.class.as_deref()).peekable();
        named.peek().is_some() && !named.any(|c| c == class)
    }
}

// spec: drift-kit/SPEC.md §The item limits — the item source's three facts, folded per item in
// first-appearance order
#[derive(Debug, Default, PartialEq)]
struct Item {
    name: String,
    open: Option<(String, Option<String>)>,
    tasks: Vec<String>,
    rounds: Vec<(String, String)>,
}

fn items(stdout: &str) -> (Vec<Item>, usize) {
    let (mut out, mut malformed): (Vec<Item>, usize) = (Vec::new(), 0);
    for line in stdout.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let known = match f[..] {
            [_, "open", day] | [_, "open", day, _] => is_iso_day(day),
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
            // spec: drift-kit/SPEC.md §The item limits — the last printed of two latest opens counts,
            // its class with it
            "open" if item.open.as_ref().is_some_and(|(day, _)| day.as_str() > f[2]) => {}
            "open" => item.open = Some((f[2].to_string(), f.get(3).map(|c| c.to_string()))),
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
        match priced(cell) {
            Some((v, least)) => {
                sum = Some(sum.unwrap_or(0.0) + v);
                bound |= least;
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
    let (mut text, mut breaches) = (String::new(), Vec::new());
    let (mut unopened, mut unlimited, mut unnamed) = (0usize, 0usize, 0usize);
    for i in &items {
        let Some((open, class)) = &i.open else {
            unopened += 1;
            continue;
        };
        let class = class.as_deref();
        unnamed += usize::from(class.is_some_and(|c| limits.unnamed(c)));
        let (cost_limit, rounds_limit) = (limits.of(COST, class), limits.of(ROUNDS, class));
        if cost_limit.is_none() && rounds_limit.is_none() {
            unlimited += 1;
            continue;
        }
        let (mut past, mut cells) = (String::new(), String::new());
        let mut hold = |reading: &'static str, printed: String, value: Option<f64>, bound: bool, limit: f64| {
            cells.push_str(&format!(" {}={}/{}", reading, printed, limit));
            if let Some(v) = value.filter(|v| *v > limit) {
                past.push_str(&format!(" {}", reading));
                breaches.push(Breach { item: i.name.clone(), open: open.clone(), reading, limit, times: v / limit, bound });
            }
        };
        if let Some(limit) = cost_limit {
            let c = cost(log, |k| claimed.get(k).is_some_and(|by| by[..] == [i.name.as_str()]), open);
            hold(COST, c.cost_text(), c.cost, c.bound, limit);
        }
        if let Some(limit) = rounds_limit {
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
        (unlimited, "item(s) with no limit on either reading, not read"),
        (unnamed, "item(s) of a class no DRIFT_KIT_ITEM_LIMITS row names"),
    ] {
        if n > 0 {
            text.push_str(&format!("  {} {}\n", n, what));
        }
    }
    Read { text, breaches }
}

fn unlogged<'a>(breaches: &'a [Breach], log: &'a str) -> impl Iterator<Item = &'a Breach> {
    breaches.iter().filter(move |b| !log.lines().any(|l| l.split_once(' ').is_some_and(|(_, rest)| rest == b.key())))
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
    let mut out = String::new();
    for b in unlogged(breaches, log) {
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

// spec: drift-kit/SPEC.md §The item limits — each breach the log does not already hold is handed over
// and then recorded; the first failure stops the run, the hand-overs before it carried on its fault
fn hand_over(
    breaches: &[Breach],
    log: &str,
    give: impl Fn(&Breach) -> Result<(), Fault>,
    keep: impl Fn(&str) -> Result<(), Fault>,
) -> Result<String, Fault> {
    let mut out = String::new();
    for b in unlogged(breaches, log) {
        give(b).map_err(|f| f.with_stdout(out.as_str()))?;
        out.push_str(&format!("  handed over: {} {}\n", b.item, b.reading));
        keep(&format!("{} {}", today_iso(), b.key())).map_err(|f| f.with_stdout(out.as_str()))?;
    }
    Ok(out)
}

// spec: drift-kit/SPEC.md §The item limits — the breach command's run: the log read first, so one that
// cannot be read hands over nothing, then one bounded spawn a breach from the toplevel
fn command(breaches: &[Breach], cmd: &[String]) -> Result<String, Fault> {
    let secs = walk::knob_secs(BREACH_TIMEOUT)?;
    let log = breach_log()?;
    let root = walk::toplevel_opt().map_err(Fault::tool)?.unwrap_or_else(|| ".".to_string());
    let give = |b: &Breach| {
        let frame = |what: String| {
            format!(
                "{} {} for {} {} — stopped; the breaches handed over before it stand, and this one and each after it are offered again at the next --consult",
                BREACH_CMD, what, b.item, b.reading
            )
        };
        let (limit, question) = (b.limit.to_string(), b.prose());
        let mut args: Vec<&str> = cmd[1..].iter().map(String::as_str).collect();
        args.extend([b.item.as_str(), b.open.as_str(), b.reading, limit.as_str(), question.as_str()]);
        proc::consumer_spawn(BREACH_CMD, BREACH_TIMEOUT, &cmd[0], &args, secs, std::path::Path::new(&root), frame).map(|_| ())
    };
    hand_over(breaches, &log, give, record)
}

// spec: drift-kit/SPEC.md §The item limits — a fault carrying output prints what the run already
// printed before it, and one carrying none stays as it is
pub fn after(before: String, then: Result<String, Fault>) -> Result<String, Fault> {
    match then {
        Ok(text) => Ok(before + &text),
        Err(Fault { stdout: Some(text), kind, message }) => Err(Fault { stdout: Some(before + &text), kind, message }),
        Err(f) => Err(f),
    }
}

// spec: drift-kit/SPEC.md §The item limits — an absent breach log is empty, and one that cannot be read
// stops the run, since every breach it holds would be sent again
fn breach_log() -> Result<String, Fault> {
    Ok(exit::read_optional(&file_survey::anchored_capture_fault(BREACH_LOG)?.0, "breach log")?.unwrap_or_default())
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
    let log = match limits.reads_cost() {
        true => capture(&walk::knob_refused("DRIFT_KIT_TASK_ECONOMICS_LOG")?),
        false => String::new(),
    };
    let Read { text, breaches } = read(stdout, limits, &weights, &log);
    if !consult {
        return Ok(text);
    }
    let printing = |f: Fault| if f.stdout.is_some() { f } else { f.with_stdout("") };
    let cmd = walk::knob_array(BREACH_CMD).map_err(Fault::refused)?;
    if !cmd.is_empty() {
        return after(text, command(&breaches, &cmd).map_err(printing));
    }
    let filed = breach_log().and_then(|log| settle(&breaches, &log, walk::main_checkout_root().is_some(), file_consult::file, record));
    after(text, filed.map_err(printing))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(of: &[(&str, &str)]) -> Limits {
        Limits(of.iter().map(|(k, v)| limit(k, v).unwrap()).collect())
    }

    fn both() -> Limits {
        rows(&[("cost", "10"), ("rounds", "2")])
    }

    // spec: drift-kit/SPEC.md §The item limits — the source's three shapes, the latest open standing,
    // and every other shape counted
    #[test]
    fn the_item_source_reads_three_facts_a_line() {
        let (read, malformed) = items(
            "a open 2026-01-02\na open 2026-01-05\na open 2026-01-03\n  a   task  t1 \na round 2026-01-06 none\nb task t2\n",
        );
        assert_eq!(malformed, 0);
        assert_eq!(read.len(), 2);
        assert_eq!((&read[0].open, &read[0].tasks[..]), (&Some(("2026-01-05".to_string(), None)), &["t1".to_string()][..]));
        assert_eq!(read[0].rounds, [("2026-01-06".to_string(), "none".to_string())]);
        assert_eq!((read[1].name.as_str(), &read[1].open), ("b", &None));
        for bad in [
            "",
            "a open",
            "a open 2026-02-30",
            "a open 2026-01-01 heavy more",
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
        let r = read(source, &both(), &weights, log);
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

    // spec: drift-kit/SPEC.md §The item limits — the cost is the log line's last field, so a line from
    // before the two cache-write counts and one with them, measured or fed, sum alike
    #[test]
    fn a_log_line_with_and_without_the_two_counts_sums_alike() {
        let log = "2026-01-02 t m in=1 out=1 cr=1 cw=9 cost=1.5\n2026-01-02 t n in=1 out=1 cr=1 cw=9 cwre=4 cwcp=5 cost=2\n\
                   2026-01-02 u m in=1 out=1 cr=1 cw=9 cwre=n/a cwcp=n/a cost=≥3\n";
        let sum = |key: &str| {
            let c = cost(log, |k| k == key, "2026-01-01");
            (c.cost, c.bound)
        };
        assert_eq!((sum("t"), sum("u")), ((Some(3.5), false), (Some(3.0), true)));
    }

    // spec: drift-kit/SPEC.md §The item limits — a class row over the plain one, `off` leaving its
    // reading unread, a class no row names and a classless item both taking the plain rows
    #[test]
    fn a_class_row_replaces_the_plain_row_for_its_reading() {
        let l = rows(&[("cost", "10"), ("cost:a", "5"), ("cost:a:b", "7"), ("cost:free", "off"), ("rounds:a", "1"), ("rounds:late", "3")]);
        for (class, cost, rounds) in [
            (None, Some(10.0), None),
            (Some("a"), Some(5.0), Some(1.0)),
            (Some("a:b"), Some(7.0), None),
            (Some("free"), None, None),
            (Some("late"), Some(10.0), Some(3.0)),
            (Some("odd"), Some(10.0), None),
        ] {
            assert_eq!((l.of(COST, class), l.of(ROUNDS, class)), (cost, rounds), "{:?}", class);
        }
        assert!(!l.unnamed("free") && !l.unnamed("late") && l.unnamed("odd"));
        assert!(!both().unnamed("odd"), "no class row is bound");
        assert!(l.reads_cost() && !l.off());

        let quiet = rows(&[("cost:a", "off"), ("rounds:b", "off")]);
        assert!(quiet.off() && !quiet.reads_cost() && rows(&[]).off());
        assert!(!rows(&[("cost:a", "off"), ("rounds", "2")]).reads_cost());
        assert!(rows(&[("cost:a", "4")]).reads_cost());
    }

    // spec: drift-kit/SPEC.md §The item limits — the latest open line counts with its class, the last
    // printed of two on one date, and one with no class leaves the item with none
    #[test]
    fn the_counting_open_line_carries_the_class() {
        for (lines, class) in [
            ("a open 2026-01-02 x\n", Some("x")),
            ("a open 2026-01-02 x\na open 2026-01-02 y\n", Some("y")),
            ("a open 2026-01-02 x\na open 2026-01-02\n", None),
            ("a open 2026-01-02\na open 2026-01-02 y\n", Some("y")),
            ("a open 2026-01-02 x\na open 2026-01-03\n", None),
            ("a open 2026-01-03 x\na open 2026-01-02 y\n", Some("x")),
        ] {
            let (read, malformed) = items(lines);
            assert_eq!((read[0].open.as_ref().unwrap().1.as_deref(), malformed), (class, 0), "{:?}", lines);
        }
    }

    // spec: drift-kit/SPEC.md §The item limits — each count prints over zero alone, and the applied
    // limit is the one the state line and the breach carry
    #[test]
    fn an_unlimited_item_and_an_unnamed_class_are_counted() {
        let source = "a open 2026-01-02 tight\na round 2026-01-02 x\na round 2026-01-02 x\nb open 2026-01-02 free\nb round 2026-01-02 x\n\
                      c open 2026-01-02 odd\nc round 2026-01-02 x\n";
        let r = read(source, &rows(&[("rounds", "9"), ("rounds:tight", "1"), ("rounds:free", "off")]), &HashMap::new(), "");
        assert_eq!(
            r.text,
            "a past rounds since 2026-01-02: rounds=2/1\nc within since 2026-01-02: rounds=1/9\n\
             \x20 1 item(s) with no limit on either reading, not read\n  1 item(s) of a class no DRIFT_KIT_ITEM_LIMITS row names\n"
        );
        assert_eq!(r.breaches.iter().map(Breach::key).collect::<Vec<_>>(), ["a 2026-01-02 rounds 1"]);
        let only = read(source, &rows(&[("rounds:tight", "1")]), &HashMap::new(), "");
        assert!(only.text.contains("  2 item(s) with no limit") && only.text.contains("  2 item(s) of a class"), "{}", only.text);
        let plain = read(source, &rows(&[("rounds", "9")]), &HashMap::new(), "");
        assert!(!plain.text.contains("item(s)"), "{}", plain.text);
    }

    // spec: drift-kit/SPEC.md §The item limits — filed once per item, window, reading and limit; in a
    // linked worktree nothing is filed or recorded and the bullet is printed
    #[test]
    fn a_breach_is_filed_once_and_never_from_a_linked_worktree() {
        let _g = crate::knobenv::lock();
        let source = "a open 2026-01-02\na round 2026-01-02 x\na round 2026-01-02 x\na round 2026-01-02 x\n";
        let breaches = read(source, &both(), &HashMap::new(), "").breaches;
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

    // spec: drift-kit/SPEC.md §The item limits — a hand-over is recorded after its command succeeds, and
    // the first failure stops the run with the hand-overs before it printed and recorded
    #[test]
    fn a_breach_is_handed_over_once_and_a_failure_loses_none() {
        let source = "a open 2026-01-02\na round 2026-01-02 x\na round 2026-01-02 x\nb open 2026-01-02\nb round 2026-01-02 x\n\
                      b round 2026-01-02 x\nc open 2026-01-02\nc round 2026-01-02 x\nc round 2026-01-02 x\n";
        let breaches = read(source, &rows(&[("rounds", "1")]), &HashMap::new(), "").breaches;
        let log = std::cell::RefCell::new(String::new());
        let keep = |line: &str| {
            log.borrow_mut().push_str(&format!("{}\n", line));
            Ok(())
        };
        let given = std::cell::RefCell::new(Vec::new());
        let failing = |b: &Breach| {
            given.borrow_mut().push(b.item.clone());
            if b.item == "b" { Err(Fault::tool("no store")) } else { Ok(()) }
        };
        let stopped = hand_over(&breaches, "", failing, keep).unwrap_err();
        assert_eq!((stopped.status(), stopped.stdout.as_deref()), (3, Some("  handed over: a rounds\n")));
        assert_eq!(*given.borrow(), ["a", "b"], "nothing after the failure is offered");
        let held = log.borrow().clone();
        assert!(held.ends_with(" a 2026-01-02 rounds 1\n") && held.lines().count() == 1, "{}", held);

        let taking = |b: &Breach| {
            given.borrow_mut().push(b.item.clone());
            Ok(())
        };
        given.borrow_mut().clear();
        assert_eq!(hand_over(&breaches, &held, taking, keep).unwrap(), "  handed over: b rounds\n  handed over: c rounds\n");
        assert_eq!(*given.borrow(), ["b", "c"]);
        let held = log.borrow().clone();
        assert_eq!(hand_over(&breaches, &held, |_| panic!("handed over again"), keep).unwrap(), "");

        let unwritten = hand_over(&breaches, "", |_| Ok(()), |_| Err(Fault::tool("cannot append"))).unwrap_err();
        assert_eq!(unwritten.stdout.as_deref(), Some("  handed over: a rounds\n"));
        assert_eq!(after("x\n".to_string(), Err(unwritten)).unwrap_err().stdout.as_deref(), Some("x\n  handed over: a rounds\n"));
        assert_eq!(after("x\n".to_string(), Err(Fault::tool("y"))).unwrap_err().stdout, None);
    }

    // spec: drift-kit/SPEC.md §The item limits — a limit is a positive decimal under a known reading, a
    // weight a non-negative one
    #[test]
    fn a_limit_or_a_weight_off_its_shape_is_refused() {
        assert_eq!((limit("cost", "12.5").unwrap().limit, limit("rounds:heavy", "3").unwrap().limit), (Some(12.5), Some(3.0)));
        assert_eq!(
            limit("cost:a:b", "off"),
            Ok(Row { reading: COST, class: Some("a:b".to_string()), limit: None })
        );
        assert_eq!((weight("0"), weight("0.5")), (Ok(0.0), Ok(0.5)));
        for (reading, value) in [("tokens", "3"), ("cost", "0"), ("cost", "-1"), ("rounds", "x"), ("rounds", ""), ("cost", "$5"),
            ("cost:", "3"), ("cost:", "off"), ("rounds: h", "3"), ("cost:a b", "off"), ("tokens:a", "3"), (":a", "3"), ("cost", "off"), ("cost:a", "0"), ("cost:a", ""), ("cost:a", "OFF"),
        ] {
            assert!(limit(reading, value).is_err(), "{}={}", reading, value);
        }
        for bad in ["-1", "x", ""] {
            assert!(weight(bad).is_err(), "{}", bad);
        }
    }
}
