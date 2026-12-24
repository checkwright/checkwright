// spec: drift-kit/SPEC.md §The measure review — a bound measure read against its target once enough
// events are in, and the one recorded decision each review ends in
use super::drift_report::{self, Report};
use super::kpi::{self, decimal, Ctx};
use super::{file_survey, queue_flow};
use crate::exit::Fault;
use crate::{stages, walk};

// spec: drift-kit/SPEC.md §The measure review — the members a review runs are the report's own, so
// their reads are its reads
pub const KNOBS: &[&str] = drift_report::KNOBS;

pub const DECIDE_USAGE: &str = "usage: --emit kpi-decide [--] <name> <type> \"<why>\" [<ref>]\n  <type>: changed | reverted | fault, each with a <ref>, or none | retired; \"--\" files a field beginning with \"-\"";

const TARGETS: &str = "DRIFT_KIT_KPI_TARGETS";
const DECISIONS: &str = "DRIFT_KIT_KPI_DECISIONS";
pub const IDLE_LIMIT: &str = "DRIFT_KIT_KPI_IDLE_LIMIT";
const HEADER: &str = "# contract: drift-kit/SPEC.md §The measure review\n";
const LEAD: &str = "decision: ";
const ABSENT: &str = "-";

const CHANGED: &str = "changed";
const REVERTED: &str = "reverted";
const FAULT: &str = "fault";
const NONE: &str = "none";
const RETIRED: &str = "retired";
const TYPES: &[&str] = &[CHANGED, REVERTED, FAULT, NONE, RETIRED];

// spec: drift-kit/SPEC.md §The measure review — one row of the binding, each number held as written
#[derive(Debug)]
pub struct Target {
    baseline: String,
    target: String,
    revert: String,
    every: usize,
    from: String,
    last: bool,
    paused: bool,
    objective: String,
}

const REQUIRED: &[&str] = &["baseline", "target", "revert", "every", "from"];
const OPTIONAL: &[&str] = &["read", "state"];

// spec: drift-kit/SPEC.md §The measure review — the binding's grammar; the error reads after the
// key it is about, so the knob table and the arms name one row one way
pub fn target(value: &str) -> Result<Target, String> {
    let mut words: Vec<(&str, &str)> = Vec::new();
    let mut rest = value.trim();
    let objective = loop {
        if let Some(o) = rest.strip_prefix("objective=") {
            break o.trim();
        }
        if rest.is_empty() {
            break "";
        }
        let (word, tail) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let (name, v) = word.split_once('=').ok_or_else(|| format!("holds '{}', which is no key=value word", word))?;
        if !REQUIRED.contains(&name) && !OPTIONAL.contains(&name) {
            return Err(format!("has the unknown word '{}='", name));
        }
        if words.iter().any(|(n, _)| *n == name) {
            return Err(format!("repeats '{}='", name));
        }
        words.push((name, v));
        rest = tail.trim_start();
    };
    let get = |name: &str| words.iter().find(|(n, _)| *n == name).map_or("", |(_, v)| *v);
    if let Some(name) = REQUIRED.iter().find(|n| get(n).is_empty()) {
        return Err(format!("has no '{}='", name));
    }
    if objective.is_empty() {
        return Err("has no 'objective='".to_string());
    }
    let number = |name: &str| decimal(get(name)).ok_or_else(|| format!("'{}={}' is no decimal number", name, get(name)));
    number("baseline")?;
    if number("target")? == number("revert")? {
        return Err("puts 'revert=' on 'target=', so neither direction is worse".to_string());
    }
    let every = Some(get("every"))
        .filter(|e| e.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|e| e.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("'every={}' is no positive integer", get("every")))?;
    let either = |name: &str, first: &str, second: &str| match words.iter().find(|(n, _)| *n == name) {
        None => Ok(false),
        Some((_, v)) if *v == first => Ok(false),
        Some((_, v)) if *v == second => Ok(true),
        Some((_, v)) => Err(format!("'{}={}' is neither {} nor {}", name, v, first, second)),
    };
    Ok(Target {
        baseline: get("baseline").to_string(),
        target: get("target").to_string(),
        revert: get("revert").to_string(),
        every,
        from: get("from").to_string(),
        last: either("read", "mean", "last")?,
        paused: either("state", "live", "paused")?,
        objective: objective.to_string(),
    })
}

type Event = (String, String);

impl Target {
    // spec: drift-kit/SPEC.md §The measure review — the side of the target the revert line lies on is
    // the worse direction, and the printed reading is the one compared
    fn past(&self, reading: &str) -> bool {
        match (decimal(&self.target), decimal(&self.revert), decimal(reading)) {
            (Some(t), Some(r), Some(x)) if r > t => x > r,
            (Some(_), Some(r), Some(x)) => x < r,
            _ => false,
        }
    }

    fn reading(&self, new: &[Event]) -> Option<String> {
        let (_, newest) = new.last()?;
        if self.last {
            return Some(newest.clone());
        }
        let places = new.iter().map(|(_, v)| v.split_once('.').map_or(0, |(_, f)| f.len())).max().unwrap_or(0).max(1);
        let sum: f64 = new.iter().filter_map(|(_, v)| decimal(v)).sum();
        let text = format!("{:.*}", places, sum / new.len() as f64);
        Some(match text.strip_prefix('-') {
            Some(bare) if decimal(bare) == Some(0.0) => bare.to_string(),
            _ => text,
        })
    }
}

// spec: drift-kit/SPEC.md §The measure review — one recorded decision, an absent field written `-`
#[derive(Debug, PartialEq)]
struct Decision {
    name: String,
    kind: String,
    iteration: String,
    event: String,
    reading: String,
    reference: String,
    why: String,
}

impl Decision {
    fn line(&self) -> String {
        format!(
            "{}{} {} {} {} {} {} {}",
            LEAD, self.name, self.kind, self.iteration, self.event, self.reading, self.reference, self.why
        )
    }
}

// spec: drift-kit/SPEC.md §The measure review — a decision line that does not read is an error and
// never a skipped one, since the count and the idle limit both start from it
fn decisions(text: &str) -> Result<Vec<Decision>, (usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let Some(rest) = line.strip_prefix(LEAD) else { continue };
        let f: Vec<&str> = rest.splitn(7, ' ').collect();
        if f.len() < 7 || f.iter().any(|w| w.trim().is_empty()) || !TYPES.contains(&f[1]) {
            return Err((i + 1, line.to_string()));
        }
        out.push(Decision {
            name: f[0].to_string(),
            kind: f[1].to_string(),
            iteration: f[2].to_string(),
            event: f[3].to_string(),
            reading: f[4].to_string(),
            reference: f[5].to_string(),
            why: f[6].to_string(),
        });
    }
    Ok(out)
}

// spec: drift-kit/SPEC.md §The measure review — the closed iterations, oldest first, each with the
// date the next one opened, and the open one, a start or a name not committed yet included
#[derive(Default)]
struct Closes {
    closed: Vec<(String, String)>,
    open: String,
}

impl Closes {
    fn read(state_file: &str) -> Closes {
        let Ok(Ok(h)) = queue_flow::history(state_file, None) else { return Closes::default() };
        let text = kpi::read(state_file).unwrap_or_default();
        let (head, label) = (stages::first_head(&text), iteration(&text));
        let mut labels: Vec<&str> = h.starts.iter().filter(|s| s.head != head).map(|s| s.label.as_str()).collect();
        labels.push(label);
        Closes {
            closed: h.names().into_iter().zip(h.starts.iter().skip(1).map(|s| s.date.clone())).collect(),
            open: kpi::distinct(labels.into_iter()).pop().unwrap_or_default(),
        }
    }

    fn at(&self, name: &str) -> Option<usize> {
        self.closed.iter().position(|(l, _)| l == name)
    }

    // spec: drift-kit/SPEC.md §The measure review — an event naming an iteration or a date places
    // itself among the closes; one of any other name does not
    fn after_event(&self, event: &str) -> usize {
        match self.at(event) {
            Some(i) => self.closed.len() - i - 1,
            None if kpi::is_iso_day(event) => self.closed.iter().filter(|(_, to)| to.as_str() > event).count(),
            None => 0,
        }
    }

    // spec: drift-kit/SPEC.md §The measure review — the closes after the event the count starts from,
    // or the last `quiet` of them where that event places nothing
    fn since(&self, event: &str, quiet: usize) -> Vec<&str> {
        let place = self.at(event);
        let after = |(i, (_, to)): &(usize, &(String, String))| match place {
            Some(p) => *i > p,
            None if kpi::is_iso_day(event) => to.as_str() > event,
            None => i + quiet >= self.closed.len(),
        };
        self.closed.iter().enumerate().filter(after).map(|(_, (l, _))| l.as_str()).collect()
    }

    fn after_decision(&self, d: &Decision) -> usize {
        if d.iteration == self.open {
            return 0;
        }
        self.at(&d.iteration).map_or_else(|| self.after_event(&d.event), |i| self.closed.len() - i)
    }
}

fn iteration(state: &str) -> &str {
    stages::data_lines(state).last().map_or("", |l| stages::stamp_iteration(l))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Waiting,
    Due,
    Unread,
    Paused,
    Retired,
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::Waiting => "waiting",
            State::Due => "due",
            State::Unread => "unread",
            State::Paused => "paused",
            State::Retired => RETIRED,
        }
    }
}

struct Review {
    state: State,
    reading: Option<String>,
    past: bool,
    count: usize,
    since: String,
    quiet: usize,
}

fn position(events: &[Event], name: &str) -> Option<usize> {
    events.iter().position(|(e, _)| e == name)
}

// spec: drift-kit/SPEC.md §The measure review — the count starts after `from=`, or after the last
// decision where that is later; a start the member does not list leaves nothing to count
fn review(t: &Target, events: &[Event], last: Option<&Decision>, closes: &Closes) -> Review {
    let from = position(events, &t.from);
    let (start, since, quiet) = match last {
        None => (from.map(|i| i + 1), t.from.clone(), closes.after_event(&t.from)),
        Some(d) if d.event == ABSENT => match from {
            Some(i) => (Some(i + 1), t.from.clone(), closes.after_decision(d)),
            None => (Some(0), "the last decision".to_string(), closes.after_decision(d)),
        },
        Some(d) => match (position(events, &d.event), from) {
            (Some(i), Some(f)) if f > i => (Some(f + 1), t.from.clone(), closes.after_event(&t.from)),
            (i, _) => (i.map(|i| i + 1), d.event.clone(), closes.after_decision(d)),
        },
    };
    let new = start.map_or(&[][..], |s| &events[s..]);
    let reading = t.reading(new);
    let state = if last.is_some_and(|d| d.kind == RETIRED) {
        State::Retired
    } else if t.paused {
        State::Paused
    } else if start.is_none() || (new.is_empty() && quiet >= t.every) {
        State::Unread
    } else if new.len() >= t.every {
        State::Due
    } else {
        State::Waiting
    };
    let past = reading.as_deref().is_some_and(|r| t.past(r));
    Review { state, reading, past, count: new.len(), since, quiet }
}

// spec: drift-kit/SPEC.md §The measure review — the closing run of `none` decisions taken past
// `from=`, so a re-aimed binding starts the run anew
fn idle(t: &Target, events: &[Event], of: &[&Decision]) -> usize {
    let from = position(events, &t.from);
    of.iter()
        .rev()
        .take_while(|d| d.kind == NONE && !matches!((position(events, &d.event), from), (Some(i), Some(f)) if i <= f))
        .count()
}

// spec: drift-kit/SPEC.md §The measure review — why `none` is closed to a measure, where it is
fn none_closed(t: &Target, r: &Review, run: usize, limit: Option<usize>) -> Option<String> {
    if r.state == State::Unread {
        return Some("the measure is unread".to_string());
    }
    if r.past {
        return Some(format!("its reading {} is past the revert line {}", r.reading.as_deref().unwrap_or(ABSENT), t.revert));
    }
    limit
        .filter(|l| run >= *l)
        .map(|l| format!("its last {} decision(s) were none, and {} is {}", run, IDLE_LIMIT, l))
}

struct Bench {
    report: Report,
    bound: Vec<(String, Target)>,
    decisions: Vec<Decision>,
    closes: Closes,
    limit: Option<usize>,
    path: String,
    spelled: String,
}

struct Line {
    name: String,
    state: State,
    text: String,
}

impl Bench {
    fn load() -> Result<Bench, Fault> {
        let report = Report::load()?;
        let mut bound = Vec::new();
        for (name, value) in walk::knob_map(TARGETS).map_err(Fault::refused)? {
            if !report.registry.contains(&name) {
                return Err(Fault::refused(format!("{}[{}] names no member of the KPI registry", TARGETS, name)));
            }
            let t = target(&value).map_err(|e| Fault::refused(format!("{}[{}] {}", TARGETS, name, e)))?;
            bound.push((name, t));
        }
        let (path, spelled) = file_survey::anchored_fault(DECISIONS)?;
        let decisions = decisions(&kpi::read(&path).unwrap_or_default())
            .map_err(|(n, l)| Fault::refused(format!("{}:{}: not a decision line: {}", spelled, n, l)))?;
        let closes = if bound.is_empty() { Closes::default() } else { Closes::read(&report.ctx.state_file) };
        let limit = walk::knob_refused(IDLE_LIMIT)?.parse().ok();
        Ok(Bench { report, bound, decisions, closes, limit, path, spelled })
    }

    fn of(&self, name: &str) -> Vec<&Decision> {
        self.decisions.iter().filter(|d| d.name == name).collect()
    }

    fn iteration(&self) -> String {
        iteration(&kpi::read(&self.report.ctx.state_file).unwrap_or_default()).to_string()
    }

    // spec: drift-kit/SPEC.md §The measure review — one line per bound measure, then each registry
    // member that is retired and not yet removed
    fn lines(&self) -> Vec<Line> {
        let mut out = Vec::new();
        for (name, t) in &self.bound {
            let of = self.of(name);
            let last = of.last().copied();
            let r = review(t, &self.report.events(name), last, &self.closes);
            let unpriced = match r.state {
                State::Retired => Vec::new(),
                _ => self.report.unpriced(name),
            };
            let mut passed = self.closes.since(&r.since, r.quiet);
            passed.retain(|c| unpriced.iter().any(|u| u == c));
            out.push(Line { name: name.clone(), state: r.state, text: line(name, t, &r, &passed, last) });
        }
        for name in &self.report.registry {
            let retired = self.of(name).last().is_some_and(|d| d.kind == RETIRED);
            if retired && !self.bound.iter().any(|(n, _)| n == name) {
                out.push(Line { name: name.clone(), state: State::Retired, text: retired_line(name) });
            }
        }
        out
    }

    // spec: drift-kit/SPEC.md §The measure review — the file is created by its first line, its
    // contract line before it
    fn append(&self, line: &str) -> Result<(), Fault> {
        let path = std::path::Path::new(&self.path);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body = match kpi::read(&self.path) {
            None => format!("{}{}\n", HEADER, line),
            Some(t) if t.is_empty() || t.ends_with('\n') => format!("{}\n", line),
            Some(_) => format!("\n{}\n", line),
        };
        super::kfric::append_creating(path, &body).map_err(|e| Fault::tool(format!("cannot append to {}: {}", self.spelled, e)))
    }

    // spec: drift-kit/SPEC.md §The measure review — the line the boundary reads, refused while a
    // measure owes its decision
    fn record(&self) -> Result<String, Fault> {
        let lines = self.lines();
        let owed: Vec<String> = lines
            .iter()
            .filter(|l| matches!(l.state, State::Due | State::Unread))
            .map(|l| format!("{} is {}", l.name, l.state.word()))
            .collect();
        if !owed.is_empty() {
            return Err(Fault::refused(format!(
                "no review is recorded while a measure owes its decision: {} \u{2014} settle each with --emit kpi-decide",
                owed.join(", ")
            )));
        }
        let iteration = self.iteration();
        if iteration.is_empty() {
            return Err(Fault::refused(format!("no stamp in {} names the iteration to record", self.report.ctx.state_file)));
        }
        let states: Vec<String> = lines.iter().map(|l| format!("{}={}", l.name, l.state.word())).collect();
        let states = if states.is_empty() { ABSENT.to_string() } else { states.join(" ") };
        let record = format!("{} reviewed {}", iteration, states);
        self.append(&record)?;
        Ok(format!("kpi-review: {}\n", record))
    }

    // spec: drift-kit/SPEC.md §The measure review — a refusal names the types still open and writes
    // nothing
    fn decide(&self, name: &str, kind: &str, why: &str, reference: Option<&str>) -> Result<String, Fault> {
        if !self.report.registry.iter().any(|n| n == name) {
            return Err(Fault::refused(format!("no decision written: {} is no member of the KPI registry, so no type is open", name)));
        }
        let of = self.of(name);
        let (event, reading, closed) = match self.bound.iter().find(|(n, _)| n == name) {
            None => (None, None, None),
            Some((_, t)) => {
                let events = self.report.events(name);
                let r = review(t, &events, of.last().copied(), &self.closes);
                let closed = none_closed(t, &r, idle(t, &events, &of), self.limit);
                (events.last().map(|(e, _)| e.clone()), r.reading, Some(closed))
            }
        };
        let open: Vec<&str> = match &closed {
            None => vec![RETIRED],
            Some(c) => TYPES.iter().copied().filter(|t| *t != NONE || c.is_none()).collect(),
        };
        let why = why.trim();
        let defect = if !TYPES.contains(&kind) {
            Some(format!("'{}' is no decision type", kind))
        } else if !open.contains(&kind) {
            Some(match &closed {
                Some(Some(c)) => format!("none is closed, since {}", c),
                _ => format!("it is bound to no target, and {} needs one", kind),
            })
        } else if why.is_empty() || why.contains(['\n', '\r']) {
            Some("the reason is one line of text, and this one is empty or spans lines".to_string())
        } else {
            reference_defect(&self.report.ctx, kind, reference)
        };
        if let Some(defect) = defect {
            return Err(Fault::refused(format!("no decision written for {}: {} \u{2014} open: {}", name, defect, open.join(", "))));
        }
        let field = |v: Option<String>| v.filter(|v| !v.is_empty()).unwrap_or_else(|| ABSENT.to_string());
        let d = Decision {
            name: name.to_string(),
            kind: kind.to_string(),
            iteration: field(Some(self.closes.open.clone()).filter(|o| !o.is_empty()).or_else(|| Some(self.iteration()))),
            event: field(event),
            reading: field(reading),
            reference: field(reference.map(str::to_string)),
            why: why.to_string(),
        };
        self.append(&d.line())?;
        Ok(format!("kpi-decide: {}\n", d.line()))
    }
}

fn retired_line(name: &str) -> String {
    format!("{} {}: remove its lines\n", name, RETIRED)
}

fn line(name: &str, t: &Target, r: &Review, passed: &[&str], last: Option<&Decision>) -> String {
    let mut out = if r.state == State::Retired {
        retired_line(name)
    } else {
        format!(
            "{} {}{}: {} (baseline {}, target {}, revert {}), {}/{} events since {}; {}\n",
            name,
            r.state.word(),
            if r.state == State::Due && r.past { " past revert" } else { "" },
            r.reading.as_deref().unwrap_or("n/a"),
            t.baseline,
            t.target,
            t.revert,
            r.count,
            t.every,
            r.since,
            t.objective
        )
    };
    if !passed.is_empty() {
        out.push_str(&format!("  unpriced: {} \u{2014} no event until each has a cost\n", passed.join(", ")));
    }
    if let Some(d) = last {
        let reference = if d.reference == ABSENT { String::new() } else { format!(", {}", d.reference) };
        out.push_str(&format!(
            "  last decision: {} in {} at {}, reading {}{}: {}\n",
            d.kind, d.iteration, d.event, d.reading, reference, d.why
        ));
    }
    out
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let b = Bench::load()?;
    if args.iter().any(|a| a == "--record") {
        return b.record();
    }
    let lines = b.lines();
    if lines.is_empty() {
        return Ok(format!("kpi-review: no measure is bound ({} is empty)\n", TARGETS));
    }
    Ok(lines.into_iter().map(|l| l.text).collect())
}

pub fn decide(args: &[String]) -> Result<String, Fault> {
    let fields = file_survey::positionals(args, "field").map_err(|e| Fault::usage(format!("{}\n{}", e, DECIDE_USAGE)))?;
    match fields {
        [n, k, w] => Bench::load()?.decide(n, k, w, None),
        [n, k, w, r] => Bench::load()?.decide(n, k, w, Some(r)),
        _ => Err(Fault::usage(DECIDE_USAGE)),
    }
}

// spec: drift-kit/SPEC.md §The measure review — a live queue entry is an entry heading in any section
// but the done one
fn live_entry(ctx: &Ctx, slug: &str) -> bool {
    let done = format!("## {}", ctx.done_section);
    let mut skip = false;
    kpi::read(&ctx.queue_file).unwrap_or_default().lines().any(|l| {
        if l.starts_with("## ") {
            skip = !ctx.done_section.is_empty() && l.trim_end() == done;
            return false;
        }
        !skip && kpi::queue_net_delta::entry_slug(l) == Some(slug)
    })
}

fn commit(reference: &str) -> bool {
    (7..=40).contains(&reference.len())
        && reference.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        && walk::toplevel().is_ok_and(|top| stages::commit_resolves_in(&top, reference))
}

// spec: drift-kit/SPEC.md §The measure review — which reference a type takes, the error the defect
fn reference_defect(ctx: &Ctx, kind: &str, reference: Option<&str>) -> Option<String> {
    let owes = matches!(kind, CHANGED | REVERTED | FAULT);
    match (reference, owes) {
        (None, false) => None,
        (Some(r), false) => Some(format!("{} takes no <ref>, and '{}' was given", kind, r)),
        (None, true) => Some(format!("{} takes a <ref>, and none was given", kind)),
        (Some(r), true) if live_entry(ctx, r) || (kind != FAULT && commit(r)) => None,
        (Some(r), true) if kind == FAULT => Some(format!("'{}' is no live queue entry", r)),
        (Some(r), true) => Some(format!("'{}' is neither a live queue entry nor a commit this clone holds", r)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: &str = "baseline=3 target=1 revert=5 every=2 from=e1 objective=fewer of them";

    fn events(list: &[(&str, &str)]) -> Vec<Event> {
        list.iter().map(|(e, v)| (e.to_string(), v.to_string())).collect()
    }

    fn closes(closed: &[(&str, &str)], open: &str) -> Closes {
        Closes { closed: events(closed), open: open.to_string() }
    }

    fn said(kind: &str, iteration: &str, event: &str) -> Decision {
        decisions(&format!("decision: kpi-x {} {} {} 3.0 - because\n", kind, iteration, event)).unwrap().remove(0)
    }

    // spec: drift-kit/SPEC.md §The measure review — the binding's words in any order, `objective=` the
    // rest of the line, and each malformed row named by what is wrong with it
    #[test]
    fn a_binding_reads_its_words_and_names_its_defect() {
        let t = target("  from=e1  every=2 read=last state=paused baseline=-3.5 revert=+5 target=1 objective= a = b, c ").unwrap();
        assert_eq!((t.every, t.last, t.paused, t.objective.as_str()), (2, true, true, "a = b, c"));
        assert_eq!((t.baseline.as_str(), t.revert.as_str(), t.from.as_str()), ("-3.5", "+5", "e1"));
        let t = target(ROW).unwrap();
        assert!(!t.last && !t.paused);
        for (row, want) in [
            (ROW.replace("baseline=3 ", ""), "has no 'baseline='"),
            (ROW.replace("target=1 ", ""), "has no 'target='"),
            (ROW.replace("revert=5 ", ""), "has no 'revert='"),
            (ROW.replace("every=2 ", ""), "has no 'every='"),
            (ROW.replace("from=e1 ", ""), "has no 'from='"),
            (ROW.replace("from=e1", "from="), "has no 'from='"),
            (ROW.replace(" objective=fewer of them", ""), "has no 'objective='"),
            (ROW.replace("fewer of them", ""), "has no 'objective='"),
            (ROW.replace("every=2", "every=0"), "'every=0' is no positive integer"),
            (ROW.replace("every=2", "every=+2"), "'every=+2' is no positive integer"),
            (ROW.replace("target=1", "target=1e3"), "'target=1e3' is no decimal number"),
            (ROW.replace("revert=5", "revert=1.0"), "puts 'revert=' on 'target=', so neither direction is worse"),
            (ROW.replace("from=e1", "from=e1 from=e2"), "repeats 'from='"),
            (ROW.replace("from=e1", "from=e1 goal=2"), "has the unknown word 'goal='"),
            (ROW.replace("from=e1", "from=e1 stray"), "holds 'stray', which is no key=value word"),
            (ROW.replace("from=e1", "from=e1 read=sum"), "'read=sum' is neither mean nor last"),
            (ROW.replace("from=e1", "from=e1 state=off"), "'state=off' is neither live nor paused"),
            (String::new(), "has no 'baseline='"),
        ] {
            assert_eq!(target(&row).unwrap_err(), want, "{}", row);
        }
    }

    // spec: drift-kit/SPEC.md §The measure review — the reading over the new events alone, and the
    // worse direction the side of the target the revert line lies on
    #[test]
    fn a_reading_is_the_mean_or_the_last_and_is_compared_as_printed() {
        let t = target(ROW).unwrap();
        assert_eq!(t.reading(&events(&[("a", "1"), ("b", "2")])).as_deref(), Some("1.5"));
        assert_eq!(t.reading(&events(&[("a", "1.25"), ("b", "2")])).as_deref(), Some("1.62"));
        assert_eq!(t.reading(&events(&[("a", "-0.03"), ("b", "0.01")])).as_deref(), Some("-0.01"), "the widest fraction decides");
        assert_eq!(t.reading(&events(&[("a", "-1"), ("b", "1")])).as_deref(), Some("0.0"));
        assert_eq!(t.reading(&[]), None);
        assert!(t.past("5.1") && !t.past("5.0") && !t.past("-9"));
        let up = target(&ROW.replace("target=1", "target=9").replace("objective", "read=last objective")).unwrap();
        assert!(up.past("4.9") && !up.past("5") && !up.past("10"));
        assert_eq!(up.reading(&events(&[("a", "1"), ("b", "2.50")])).as_deref(), Some("2.50"));
    }

    // spec: drift-kit/SPEC.md §The measure review — each state, the count from `from=` or the last
    // decision, whichever is later
    #[test]
    fn each_state_is_reached_from_the_events_and_the_last_decision() {
        let t = target(ROW).unwrap();
        let four = events(&[("e0", "9"), ("e1", "9"), ("e2", "6"), ("e3", "5")]);
        let none = Closes::default();
        let read = |events: &[Event], last: Option<&Decision>, closes: &Closes| {
            let r = review(&t, events, last, closes);
            line("kpi-x", &t, &r, &[], None).split_once(" (").unwrap().0.to_string() + &format!(" {}/{}", r.count, r.since)
        };
        assert_eq!(read(&four[..3], None, &none), "kpi-x waiting: 6.0 1/e1");
        assert_eq!(read(&four, None, &none), "kpi-x due past revert: 5.5 2/e1");
        assert_eq!(read(&four[..2], None, &none), "kpi-x waiting: n/a 0/e1");
        assert_eq!(read(&four[2..], None, &none), "kpi-x unread: n/a 0/e1", "the member no longer lists the start");
        assert_eq!(read(&four, Some(&said("none", "i", "e2")), &none), "kpi-x waiting: 5.0 1/e2");
        assert_eq!(read(&four, Some(&said("none", "i", "e0")), &none), "kpi-x due past revert: 5.5 2/e1", "a re-aimed from= is later");
        assert_eq!(read(&four, Some(&said("none", "i", "gone")), &none), "kpi-x unread: n/a 0/gone");
        assert_eq!(read(&four[2..], Some(&said("fault", "i", "-")), &none), "kpi-x due past revert: 5.5 2/the last decision");

        let quiet = closes(&[("e1", "2026-01-02"), ("e2", "2026-01-03"), ("e3", "2026-01-04")], "e4");
        assert_eq!(read(&four[..2], None, &quiet), "kpi-x unread: n/a 0/e1", "two closed since the start and none listed");
        let at_e3 = said("fault", "e3", "e1");
        assert_eq!(read(&four[..2], Some(&at_e3), &quiet), "kpi-x waiting: n/a 0/e1", "one closed since the decision");
        assert_eq!(read(&four[..2], Some(&said("fault", "e2", "e1")), &quiet), "kpi-x unread: n/a 0/e1");
        assert_eq!(read(&four[..2], Some(&said("fault", "e4", "e1")), &quiet), "kpi-x waiting: n/a 0/e1", "the open iteration");
        assert_eq!((quiet.after_event("2026-01-02"), quiet.after_event("v1.2")), (2, 0));

        let paused = target(&ROW.replace("objective", "state=paused objective")).unwrap();
        assert_eq!(review(&paused, &four, None, &none).state, State::Paused);
        let r = review(&paused, &four, Some(&said("retired", "i", "e3")), &none);
        assert_eq!(line("kpi-x", &paused, &r, &[], None), "kpi-x retired: remove its lines\n");
    }

    // spec: drift-kit/SPEC.md §The measure review — the run of `none` ends at any other decision, and
    // a binding aimed anew does not count the ones before it
    #[test]
    fn the_idle_run_counts_none_decisions_since_the_start() {
        let t = target(ROW).unwrap();
        let ev = events(&[("e0", "1"), ("e1", "1"), ("e2", "1"), ("e3", "1"), ("e4", "1")]);
        let run = |list: &[Decision]| idle(&t, &ev, &list.iter().collect::<Vec<_>>());
        assert_eq!(run(&[]), 0);
        assert_eq!(run(&[said("none", "i", "e2"), said("none", "i", "e3")]), 2);
        assert_eq!(run(&[said("none", "i", "e2"), said("changed", "i", "e3"), said("none", "i", "e4")]), 1);
        assert_eq!(run(&[said("none", "i", "e0"), said("none", "i", "e1"), said("none", "i", "e2")]), 1);
    }

    // spec: drift-kit/SPEC.md §The measure review — a decision line round-trips, another line is not
    // one, and a line that opens as one and does not read is an error at its number
    #[test]
    fn a_decision_line_round_trips_and_a_broken_one_is_an_error() {
        let d = said("none", "i", "e2");
        assert_eq!(decisions(&format!("{}i reviewed kpi-x=waiting\n\n{}\n", HEADER, d.line())).unwrap(), [d]);
        for bad in ["decision: kpi-x none i e2 3.0 -", "decision: kpi-x shrug i e2 3.0 - why", "decision: kpi-x none  e2 3.0 - why"] {
            assert_eq!(decisions(&format!("# c\n{}\n", bad)).unwrap_err().0, 2, "{}", bad);
        }
    }

    struct Dir(std::path::PathBuf, #[allow(dead_code)] crate::scratch::Scratch);

    impl Dir {
        fn new(name: &str) -> Dir {
            let d = crate::scratch::temp(format!("kpi-review-{}-{}", name, std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            Dir(walk::strip_extended_prefix(&walk::canonicalize(&d).unwrap()).into(), d)
        }

        fn at(&self, name: &str) -> String {
            walk::child(&self.0, name).display().to_string()
        }

        fn put(&self, name: &str, text: &str) -> String {
            std::fs::write(self.at(name), text).unwrap();
            self.at(name)
        }
    }

    // spec: drift-kit/SPEC.md §The measure review — a bench over a series file of the given values, the
    // decisions file as a run before this one left it
    fn bench(dir: &Dir, values: &[&str], row: Option<&str>, limit: Option<usize>) -> Bench {
        let points: String = values.iter().enumerate().map(|(i, v)| format!("2026-01-0{}\t{}\n", i + 1, v)).collect();
        dir.put("kpi-x.series", &format!("label: x\nsection: lead\nsource: s\n{}", points));
        let ctx = Ctx {
            state_file: dir.put("state", "# h\n---\nalpha scope s 2026-01-01 none\nalpha close s 2026-01-02 none\n"),
            queue_file: dir.put("queue", "# Q\n## Next\n### live-entry\n## Done\n### done-entry\n"),
            done_section: "Done".to_string(),
            ..Ctx::default()
        };
        let path = dir.at("decisions");
        Bench {
            report: Report::over(ctx, &["kpi-x", "kpi-y"], &dir.0.display().to_string()),
            bound: row.map(|r| ("kpi-x".to_string(), target(&r.replace("from=e1", "from=2026-01-01")).unwrap())).into_iter().collect(),
            decisions: decisions(&kpi::read(&path).unwrap_or_default()).unwrap(),
            closes: Closes::default(),
            limit,
            spelled: path.clone(),
            path,
        }
    }

    fn refused(r: Result<String, Fault>) -> String {
        r.expect_err("a refusal").message
    }

    // spec: drift-kit/SPEC.md §The measure review — each type's reference and each refusal, naming what
    // stays open and writing nothing
    #[test]
    fn each_type_takes_its_reference_and_a_refusal_writes_nothing() {
        let _g = crate::knobenv::lock();
        let dir = Dir::new("types");
        let b = bench(&dir, &["9", "2", "3"], Some(ROW), None);
        let head = crate::history::Git { top: walk::toplevel().unwrap() }.read(&["rev-parse", "HEAD"]).unwrap();
        let head = head.trim();
        for (kind, reference, want) in [
            ("changed", None, "changed takes a <ref>, and none was given"),
            ("changed", Some("done-entry"), "'done-entry' is neither a live queue entry nor a commit this clone holds"),
            ("reverted", Some("0123456"), "'0123456' is neither a live queue entry nor a commit this clone holds"),
            ("fault", Some(head), "is no live queue entry"),
            ("none", Some("live-entry"), "none takes no <ref>, and 'live-entry' was given"),
            ("retired", Some("live-entry"), "retired takes no <ref>"),
            ("shrug", None, "'shrug' is no decision type"),
        ] {
            let m = refused(b.decide("kpi-x", kind, "why", reference));
            assert!(m.contains(want) && m.ends_with("open: changed, reverted, fault, none, retired"), "{}: {}", kind, m);
        }
        for why in ["", "  ", "two\nlines"] {
            assert!(refused(b.decide("kpi-x", "none", why, None)).contains("one line of text"), "{:?}", why);
        }
        assert!(refused(b.decide("kpi-z", "retired", "why", None)).contains("kpi-z is no member of the KPI registry"));
        assert!(refused(b.decide("kpi-y", "none", "why", None)).ends_with("bound to no target, and none needs one \u{2014} open: retired"));
        assert_eq!(kpi::read(&b.path), None, "a refusal wrote");

        b.decide("kpi-x", "changed", " a why  of words ", Some("live-entry")).unwrap();
        b.decide("kpi-x", "reverted", "why", Some(head)).unwrap();
        b.decide("kpi-x", "fault", "why", Some("live-entry")).unwrap();
        b.decide("kpi-x", "none", "why", None).unwrap();
        b.decide("kpi-y", "retired", "why", None).unwrap();
        assert_eq!(
            kpi::read(&b.path).unwrap(),
            format!(
                "{}decision: kpi-x changed alpha 2026-01-03 2.5 live-entry a why  of words\ndecision: kpi-x reverted alpha 2026-01-03 2.5 {} why\ndecision: kpi-x fault alpha 2026-01-03 2.5 live-entry why\ndecision: kpi-x none alpha 2026-01-03 2.5 - why\ndecision: kpi-y retired alpha - - - why\n",
                HEADER, head
            )
        );
    }

    // spec: drift-kit/SPEC.md §The measure review — `none` is closed past the revert line, for an
    // unread measure and past the idle limit, and the other types stay open
    #[test]
    fn none_is_closed_past_the_revert_line_unread_and_past_the_idle_limit() {
        let open = "open: changed, reverted, fault, retired";
        let dir = Dir::new("none");
        let past = bench(&dir, &["9", "6"], Some(ROW), None);
        let m = refused(past.decide("kpi-x", "none", "why", None));
        assert!(m.contains("its reading 6.0 is past the revert line 5") && m.ends_with(open), "{}", m);

        let gone = bench(&dir, &["9", "2"], Some(&ROW.replace("from=e1", "from=2025-01-01")), None);
        let m = refused(gone.decide("kpi-x", "none", "why", None));
        assert!(m.contains("the measure is unread") && m.ends_with(open), "{}", m);

        bench(&dir, &["9", "2"], Some(ROW), Some(2)).decide("kpi-x", "none", "one", None).unwrap();
        bench(&dir, &["9", "2", "2"], Some(ROW), Some(2)).decide("kpi-x", "none", "two", None).unwrap();
        let m = refused(bench(&dir, &["9", "2", "2", "2"], Some(ROW), Some(2)).decide("kpi-x", "none", "three", None));
        assert!(m.contains("its last 2 decision(s) were none") && m.ends_with(open), "{}", m);
        bench(&dir, &["9", "2", "2", "2"], Some(ROW), None).decide("kpi-x", "none", "no limit", None).unwrap();
        bench(&dir, &["9", "2", "2", "2"], Some(ROW), Some(2)).decide("kpi-x", "changed", "moved", Some("live-entry")).unwrap();
        bench(&dir, &["9", "2", "2", "2", "2"], Some(ROW), Some(2)).decide("kpi-x", "none", "the run began anew", None).unwrap();
    }

    // spec: drift-kit/SPEC.md §The measure review — the record is refused while a decision is owed and
    // names each, then lists every state; a retired member stays until its lines are gone
    #[test]
    fn the_record_line_waits_for_every_decision() {
        let dir = Dir::new("record");
        let due = bench(&dir, &["9", "2", "2"], Some(ROW), None);
        assert!(refused(due.record()).contains("kpi-x is due"));
        assert_eq!(kpi::read(&due.path), None);
        due.decide("kpi-x", "none", "it holds", None).unwrap();
        due.decide("kpi-y", "retired", "it decided nothing", None).unwrap();
        let settled = bench(&dir, &["9", "2", "2"], Some(ROW), None);
        let text: String = settled.lines().into_iter().map(|l| l.text).collect();
        assert_eq!(
            text,
            "kpi-x waiting: n/a (baseline 3, target 1, revert 5), 0/2 events since 2026-01-03; fewer of them\n  last decision: none in alpha at 2026-01-03, reading 2.0: it holds\nkpi-y retired: remove its lines\n"
        );
        assert_eq!(settled.record().unwrap(), "kpi-review: alpha reviewed kpi-x=waiting kpi-y=retired\n");
        assert!(kpi::read(&settled.path).unwrap().ends_with("\nalpha reviewed kpi-x=waiting kpi-y=retired\n"));

        let bare = Dir::new("record-bare");
        assert_eq!(bench(&bare, &["9"], None, None).record().unwrap(), "kpi-review: alpha reviewed -\n");
        bare.put("decisions", "# no newline at the end");
        bench(&bare, &["9"], None, None).record().unwrap();
        assert_eq!(kpi::read(&bare.at("decisions")).unwrap(), "# no newline at the end\nalpha reviewed -\n");
        let b = bench(&bare, &["9"], None, None);
        bare.put("state", "# h\n---\n");
        assert!(refused(b.record()).contains("names the iteration to record"));
    }

    // spec: drift-kit/SPEC.md §Bundled KPIs — the three members' lists over a scripted history: one
    // event per closed iteration, an iteration without its input left out, the open one never listed
    #[test]
    fn the_bundled_members_list_one_event_per_closed_iteration() {
        let _g = crate::knobenv::lock();
        let dir = Dir::new("members");
        git(&dir, &["init", "-q"]);
        land(&dir, "early", "2026-01-01", None, None);
        land(&dir, "one", "2026-01-01", Some("## Deferred\n### a\n### b\n"), None);
        land(&dir, "two", "2026-01-01", Some("## Deferred\n### b\n### c\n### d\n"), Some("# baseline\n120cp 100cp abc\n"));
        land(&dir, "three", "2026-01-01", Some("## Deferred\n### b\n"), Some("# baseline\n90cp 80cp abc\n"));
        let ctx = over(&dir, &[("one", "build", "2.00"), ("one", "scope", "6.00"), ("three", "scope", "1.00")], "2026-01-01");
        assert_eq!(kpi::queue_net_delta::review(&ctx).as_deref(), Some("one\t1\ntwo\t-2\n"));
        assert_eq!(kpi::iteration_cost::review(&ctx).as_deref(), Some("one\t75.0\n"));
        assert_eq!(kpi::always_loaded::review(&ctx), None, "no context-kit among the roots");
        let kit = dir.at("context-kit/templates");
        std::fs::create_dir_all(&kit).unwrap();
        dir.put("context-kit/templates/context-config.knobs", "");
        let ctx = Ctx { kit_roots: vec![dir.at("context-kit")], ..ctx };
        assert_eq!(kpi::always_loaded::review(&ctx).as_deref(), Some("one\t100\ntwo\t80\n"));
        let closed = Closes::read(&ctx.state_file);
        assert_eq!(closed.closed.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), ["early", "one", "two"]);
        assert_eq!(closed.open, "three");
    }

    // spec: drift-kit/SPEC.md §The measure review — a repeated name is told apart by its occurrence, in
    // every member's list, in the closes and in a decision, so a start resolves to one event
    #[test]
    fn a_repeated_iteration_name_is_told_apart() {
        let _g = crate::knobenv::lock();
        let dir = Dir::new("repeated");
        git(&dir, &["init", "-q"]);
        for (i, label) in ["hardening", "two", "three", "hardening", "five"].iter().enumerate() {
            let (queue, baseline) = (format!("## Deferred\n### q{}\n", i), format!("# b\n9cp {}cp a\n", i + 10));
            land(&dir, label, &format!("2026-01-0{}", i + 1), Some(&queue), Some(&baseline));
        }
        std::fs::create_dir_all(dir.at("context-kit/templates")).unwrap();
        dir.put("context-kit/templates/context-config.knobs", "");
        let ctx = Ctx { kit_roots: vec![dir.at("context-kit")], ..over(&dir, &[("hardening", "build", "1.00"), ("hardening", "scope", "1.00")], "2026-01-01") };
        let events = kpi::events(&kpi::queue_net_delta::review(&ctx).unwrap());
        let names = |of: &[Event]| of.iter().map(|(e, _)| e.clone()).collect::<Vec<_>>();
        let closes = Closes::read(&ctx.state_file);
        let at = |from: &str| target(&format!("baseline=3 target=1 revert=5 every=3 from={} objective=o", from)).unwrap();
        let read = |t: &Target, last: Option<&Decision>| {
            let r = review(t, &events, last, &closes);
            (r.state, r.count)
        };
        assert_eq!(read(&at("hardening"), None), (State::Due, 3), "the start is the first of the name");
        assert_eq!(read(&at("two"), Some(&said("none", "two", "hardening"))), (State::Waiting, 2), "the decision is at the first");
        assert_eq!(read(&at("hardening#2"), None), (State::Waiting, 0));

        let four = ["hardening", "two", "three", "hardening#2"];
        assert_eq!(names(&events), four);
        assert_eq!(names(&closes.closed), four);
        assert_eq!(names(&kpi::events(&kpi::always_loaded::review(&ctx).unwrap())), four);
        assert_eq!(kpi::iteration_cost::review(&ctx).as_deref(), Some("hardening\t50.0\n"), "a row joins the one its date falls in");
        assert_eq!(names(&kpi::events("x\t1\ny\t2\nx\t3\nx\t4\n")), ["x", "y", "x#2", "x#3"], "a plugin's own list");

        assert_eq!(closes.open, "five");
        let text = kpi::read(&ctx.state_file).unwrap();
        dir.put("state", &text.replace("five", "two"));
        assert_eq!(Closes::read(&ctx.state_file).open, "two#2", "a name not committed yet");
        dir.put("state", "# h\n---\nfive scope s 2026-01-06 abcdef0\n");
        assert_eq!(Closes::read(&ctx.state_file).open, "five#2", "a start not committed yet");
    }

    // spec: drift-kit/SPEC.md §The measure review — a closed iteration only an `n/a` cost keeps from
    // being an event is named under the state, from the count's start on; one with no spend logged or
    // no unit drained is not, and a price takes the line away
    #[test]
    fn an_unpriced_iteration_is_named_beside_the_state() {
        let _g = crate::knobenv::lock();
        let dir = Dir::new("unpriced");
        git(&dir, &["init", "-q"]);
        let pools = ["a b c d e", "b c d e", "c d e", "d e", "d e", "e", "e"];
        for (label, pool) in ["zero", "one", "two", "three", "four", "five", "six"].iter().zip(pools) {
            let entries: String = pool.split(' ').map(|s| format!("### {}\n", s)).collect();
            land(&dir, label, "2026-01-01", Some(&format!("## Deferred\n{}", entries)), None);
        }
        let spent = [("zero", "n/a"), ("one", "2.00"), ("two", "n/a"), ("three", "n/a")];
        let read = |spent: &[(&str, &str)], last: Vec<Decision>| {
            let rows: Vec<(&str, &str, &str)> = spent.iter().map(|(l, usd)| (*l, "build", *usd)).collect();
            let ctx = over(&dir, &rows, "2026-01-01");
            let b = Bench {
                closes: Closes::read(&ctx.state_file),
                report: Report::over(ctx, &["kpi-iteration-cost"], &dir.at("no-kpis")),
                bound: vec![("kpi-iteration-cost".to_string(), target(&ROW.replace("from=e1", "from=one")).unwrap())],
                decisions: last,
                limit: None,
                path: String::new(),
                spelled: String::new(),
            };
            b.lines().into_iter().map(|l| l.text).collect::<String>()
        };
        let text = read(&spent, vec![]);
        assert!(text.starts_with("kpi-iteration-cost unread: n/a ") && text.contains("0/2 events since one;"), "{}", text);
        assert!(text.ends_with("\n  unpriced: two \u{2014} no event until each has a cost\n"), "three drained no unit, four and five logged no spend: {}", text);
        let decided = Decision { name: "kpi-iteration-cost".to_string(), ..said("changed", "three", "one") };
        let text = read(&spent, vec![decided]);
        assert!(text.contains("unpriced: two \u{2014} no event until each has a cost\n  last decision: changed in three"), "{}", text);
        let retired = Decision { name: "kpi-iteration-cost".to_string(), ..said("retired", "three", "one") };
        assert!(!read(&spent, vec![retired]).contains("unpriced"));
        assert!(!read(&[("zero", "n/a"), ("one", "2.00"), ("two", "3.00")], vec![]).contains("unpriced"), "zero closed before the start");

        let at = closes(&[("e1", "2026-01-02"), ("e2", "2026-01-03"), ("e3", "2026-01-04")], "e4");
        assert_eq!(at.since("2026-01-02", 0), ["e2", "e3"]);
        assert_eq!(at.since("the last decision", 1), ["e3"]);
        assert!(at.since("v1.2", 0).is_empty());
    }

    fn git(dir: &Dir, args: &[&str]) -> String {
        let o = std::process::Command::new("git")
            .args(["-C", &dir.0.display().to_string(), "-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(o.status.success(), "git {:?}: {}", args, String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }

    // spec: drift-kit/SPEC.md §The queue-flow arm — one iteration start: the queue and the baseline as
    // the last one left them, then a stamp whose head is that commit
    fn land(dir: &Dir, label: &str, day: &str, queue: Option<&str>, baseline: Option<&str>) {
        for (file, text) in [("queue", queue), ("baseline", baseline)] {
            if let Some(t) = text {
                dir.put(file, t);
            }
        }
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-q", "--allow-empty", "-m", "work"]);
        dir.put("state", &format!("# h\n---\n{} scope s {} {}\n", label, day, git(dir, &["rev-parse", "HEAD"])));
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-q", "-m", "stamp"]);
    }

    fn over(dir: &Dir, spent: &[(&str, &str, &str)], day: &str) -> Ctx {
        let rows: String = spent
            .iter()
            .map(|(label, stage, usd)| format!("{} {} {} m in=1 out=1 cr=0 cw=0 cost={}\n", day, label, stage, usd))
            .collect();
        Ctx {
            state_file: dir.at("state"),
            queue_file: dir.at("queue"),
            baseline_file: dir.at("baseline"),
            deferred_section: "Deferred".to_string(),
            icebox_section: "Icebox".to_string(),
            unit_stages: "build".to_string(),
            fanout_suffix: "+fanout".to_string(),
            stage_economics_log: dir.put("log", &rows),
            ..Ctx::default()
        }
    }
}
