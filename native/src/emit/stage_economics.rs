// spec: drift-kit/SPEC.md §The stage-economics meter — lifecycle spend by stage × model ×
// iteration: WORKFLOW-STATE stamps ⋈ transcripts ⋈ a consumer price table, advisory by
// construction so exit is always 0 and a missing input is a notice rather than a failure.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member on the forced-family test
// (it reads seven consumer knobs), and `Arm::Emit` because exit is always 0, so no `1` is
// load-bearing and the `{0, 2, 3}` collapse costs nothing.
use crate::exit::Fault;
use crate::walk::knob_refused as knob;
use crate::hook::binding::{META_SUFFIX, PARENT_AGENT_ID, SUBAGENTS_DIR, TRANSCRIPT_SUFFIX};
use super::period::{self, Period};
use std::collections::HashMap;

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_METRIC_DIR",
    "DRIFT_KIT_STAGE_ECONOMICS_LOG",
    "DRIFT_KIT_PRICE_TABLE",
    "DRIFT_KIT_STATE_FILE",
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_SUPERVISION_LABEL",
    "DRIFT_KIT_FANOUT_SUFFIX",
];

// spec: drift-kit/SPEC.md §The stage-economics meter — the six counts, carried as one value
// everywhere they travel so a pass cannot fold five of them and drop the sixth.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub write_5m: u64,
    pub write_1h: u64,
    pub write_unsplit: u64,
}

impl Tokens {
    pub fn add(&mut self, o: Tokens) {
        self.input += o.input;
        self.output += o.output;
        self.cache_read += o.cache_read;
        self.write_5m += o.write_5m;
        self.write_1h += o.write_1h;
        self.write_unsplit += o.write_unsplit;
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the write total, the trend log's `cw`
    pub fn cache_write(&self) -> u64 {
        self.write_5m + self.write_1h + self.write_unsplit
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — insertion order is load-bearing in four
// places the shell held with explicit `*_ORDER` vectors, because bash maps are unordered: which
// anchor is recorded first and which iteration takes an apportionment remainder both read it.
struct Ordered<V> {
    order: Vec<String>,
    map: HashMap<String, V>,
}

impl<V> Default for Ordered<V> {
    fn default() -> Self {
        Ordered {
            order: Vec::new(),
            map: HashMap::new(),
        }
    }
}

impl<V> Ordered<V> {
    fn get(&self, k: &str) -> Option<&V> {
        self.map.get(k)
    }
    fn contains(&self, k: &str) -> bool {
        self.map.contains_key(k)
    }
    fn insert_new(&mut self, k: &str, v: V) -> bool {
        if self.map.contains_key(k) {
            return false;
        }
        self.order.push(k.to_string());
        self.map.insert(k.to_string(), v);
        true
    }
    fn set(&mut self, k: &str, v: V) {
        if !self.map.contains_key(k) {
            self.order.push(k.to_string());
        }
        self.map.insert(k.to_string(), v);
    }
    fn entry_mut(&mut self, k: &str, seed: V) -> &mut V {
        if !self.map.contains_key(k) {
            self.order.push(k.to_string());
            self.map.insert(k.to_string(), seed);
        }
        self.map.get_mut(k).expect("just inserted")
    }
    fn iter(&self) -> impl Iterator<Item = (&String, &V)> {
        self.order.iter().map(|k| (k, &self.map[k]))
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the id of a record that carries none
const NO_ID: &str = "?";

// spec: drift-kit/SPEC.md §The stage-economics meter — one transcript line read as an assistant
// record: its message id, model, usage and top-level effort. A line that is not one, or carries no
// usage, is none. The meter and delegation-kit's `--model-verdict` both read records through this.
// spec: drift-kit/SPEC.md §The task-economics arm — `day` is the ISO day of the line's timestamp,
// none where the line carries none
// spec: drift-kit/SPEC.md §The cache-TTL arm — `at` is the timestamp's instant in epoch seconds,
// the request's start and end
pub struct Record {
    pub id: String,
    pub model: String,
    pub tokens: Tokens,
    pub effort: Option<String>,
    pub day: Option<String>,
    pub at: Option<i64>,
}

pub fn record(line: &str) -> Option<Record> {
    let v = serde_json::from_str::<serde_json::Value>(line).ok()?;
    if v.get("type").and_then(|t| t.as_str()) != Some("assistant") {
        return None;
    }
    let msg = v.get("message")?;
    let usage = msg.get("usage").filter(|u| !u.is_null())?;
    let n = |k: &str| usage.get(k).and_then(|x| x.as_u64()).unwrap_or(0);
    let split = |k: &str| {
        usage.get("cache_creation").and_then(|c| c.get(k)).and_then(|x| x.as_u64()).unwrap_or(0)
    };
    let (write_5m, write_1h) = (split("ephemeral_5m_input_tokens"), split("ephemeral_1h_input_tokens"));
    let stamp = v.get("timestamp").and_then(|x| x.as_str());
    Some(Record {
        id: msg.get("id").and_then(|x| x.as_str()).unwrap_or(NO_ID).to_string(),
        model: msg.get("model").and_then(|x| x.as_str()).unwrap_or("?").to_string(),
        tokens: Tokens {
            input: n("input_tokens"),
            output: n("output_tokens"),
            cache_read: n("cache_read_input_tokens"),
            write_5m,
            write_1h,
            write_unsplit: n("cache_creation_input_tokens").saturating_sub(write_5m + write_1h),
        },
        effort: v.get("effort").and_then(|x| x.as_str()).filter(|e| !e.is_empty()).map(str::to_string),
        day: period::day(stamp),
        at: stamp.and_then(super::kpi::date_epoch),
    })
}

// spec: drift-kit/SPEC.md §The stage-economics meter — a streaming transcript repeats a message id
// across lines with input and cache constant and output growing, so the **last** record per id is
// kept and raw lines are never summed; an unreadable line is skipped rather than fatal.
pub fn usage_by_model(body: &str) -> Vec<(String, Tokens)> {
    usage_dated(&requests(body)).0
}

// spec: drift-kit/SPEC.md §The task-economics arm — the same usage read off a transcript's requests,
// with the latest day any usage-bearing line carries
pub fn usage_dated(requests: &[Request]) -> (Vec<(String, Tokens)>, Option<String>) {
    let mut by_model: Ordered<Tokens> = Ordered::default();
    for r in requests {
        by_model.entry_mut(&r.model, Tokens::default()).add(r.tokens);
    }
    let latest = requests.iter().filter_map(|r| r.latest.clone()).max();
    (by_model.iter().map(|(m, t)| (m.clone(), *t)).collect(), latest)
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — one message id: the last record's usage and model,
// the first record's instant and day as its start, the last record's instant as its end
// spec: drift-kit/SPEC.md §The task-economics arm — `line` is the first record's 0-based line, which
// places the request against the transcript's compactions, and `latest` the latest day of its records
#[derive(Debug)]
pub struct Request {
    pub id: String,
    pub model: String,
    pub tokens: Tokens,
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub day: Option<String>,
    pub latest: Option<String>,
    pub line: usize,
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — a transcript's requests in the order they first appear
pub fn requests(body: &str) -> Vec<Request> {
    let mut out: Vec<Request> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for (line, r) in body.lines().enumerate().filter_map(|(n, l)| Some((n, record(l)?))) {
        match at.get(&r.id) {
            Some(&i) => {
                let q = &mut out[i];
                q.model = r.model;
                q.tokens = r.tokens;
                q.end = r.at;
                q.latest = q.latest.take().max(r.day);
            }
            None => {
                at.insert(r.id.clone(), out.len());
                out.push(Request {
                    id: r.id,
                    model: r.model,
                    tokens: r.tokens,
                    start: r.at,
                    end: r.at,
                    day: r.day.clone(),
                    latest: r.day,
                    line,
                });
            }
        }
    }
    out
}

type Timed = Vec<(Option<i64>, Tokens)>;

// spec: drift-kit/SPEC.md §The stage-economics meter — the usage read again with each message's
// instant kept (none where unreadable), per model in first-appearance order, by the same
// last-record-per-id rule, so a lead's usage can be split by time
pub fn usage_timed(body: &str) -> Vec<(String, Timed)> {
    let mut ids: Ordered<(String, Option<i64>, Tokens)> = Ordered::default();
    for r in body.lines().filter_map(record) {
        ids.set(&r.id, (r.model, r.at, r.tokens));
    }
    let mut by_model: Ordered<Timed> = Ordered::default();
    for (_, (model, at, t)) in ids.iter() {
        by_model.entry_mut(model, Vec::new()).push((*at, *t));
    }
    by_model.iter().map(|(m, v)| (m.clone(), v.clone())).collect()
}

// spec: drift-kit/SPEC.md §The stage-economics meter — a transcript's start: the instant of its first
// usage record that carries a readable one, none where no record does
fn first_at(body: &str) -> Option<i64> {
    body.lines().filter_map(record).find_map(|r| r.at)
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the window an instant falls in: the latest
// start at or before it, and the first window for an instant before every start, so the first window
// reaches back to the lead's own start. `starts` ascends.
fn window_of(starts: &[i64], at: i64) -> usize {
    starts.iter().rposition(|s| *s <= at).unwrap_or(0)
}

// spec: drift-kit/SPEC.md §The stage-economics meter — one model's usage split across a lead's
// iterations: a timed record goes whole to its window, the rest are summed and apportioned once by
// the dispatch-count key, so the parts re-sum to the whole
fn split_timed(records: &[(Option<i64>, Tokens)], starts: &[i64], counts: &[u64]) -> (Vec<Tokens>, usize) {
    let mut parts = vec![Tokens::default(); counts.len().max(1)];
    let (mut loose, mut fell) = (Tokens::default(), 0usize);
    for (at, t) in records {
        match at.filter(|_| !starts.is_empty()) {
            Some(at) => parts[window_of(starts, at)].add(*t),
            None => {
                loose.add(*t);
                fell += 1;
            }
        }
    }
    if fell > 0 {
        for (part, share) in parts.iter_mut().zip(apportion(loose, counts)) {
            part.add(share);
        }
    }
    (parts, fell)
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the apportionment key: an integer split in
// proportion to the given counts, remainder to the **first**, so the parts re-sum to the whole
// exactly. The caller's order is the split's order and the first slot is where the remainder lands.
pub fn split_tokens(total: u64, counts: &[u64]) -> Vec<u64> {
    let sum: u64 = counts.iter().sum();
    if sum == 0 {
        return vec![total];
    }
    let mut parts: Vec<u64> = counts.iter().map(|n| total * n / sum).collect();
    let acc: u64 = parts.iter().sum();
    parts[0] += total - acc;
    parts
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the price table is consumer config (the
// provenance seam). Blank rows, `#` comments and the `model` header are skipped; a model with no
// row degrades that cell rather than failing, so an absent table degrades and never errors.
#[derive(Default)]
pub struct Prices {
    pub present: bool,
    pub malformed: Vec<usize>,
    rows: HashMap<String, Vec<Dated>>,
}

// spec: drift-kit/SPEC.md §The stage-economics meter — input 3's five classes: columns 2 to 5 in
// `base`, the 1-hour write of column 7 none where the row carries no such cell
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rate {
    pub base: [f64; 4],
    pub write_1h: Option<f64>,
}

type Dated = (Option<String>, Rate);

// spec: drift-kit/SPEC.md §The stage-economics meter — the lower-bound mark a cell and a logged cost
// lead with
pub const BOUND: &str = "≥";

// spec: drift-kit/SPEC.md §The stage-economics meter — a priced cell: `cost` none is `n/a`, `wt`
// none where `cost` is or the input price is zero, and `bound` marks both `≥`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub cost: Option<f64>,
    pub wt: Option<u64>,
    pub bound: bool,
}

impl Cell {
    fn mark(&self) -> &'static str {
        if self.bound {
            BOUND
        } else {
            ""
        }
    }

    pub fn cost_text(&self) -> String {
        self.cost.map_or_else(|| "n/a".to_string(), |c| format!("{}{:.4}", self.mark(), c))
    }

    pub fn wt_text(&self) -> String {
        self.wt.map_or_else(|| "n/a".to_string(), |w| format!("{}{}", self.mark(), w))
    }
}

fn price_cell(v: Option<&&str>) -> Option<f64> {
    v.and_then(|v| v.trim().parse::<f64>().ok()).filter(|p| p.is_finite() && *p >= 0.0)
}

// spec: drift-kit/SPEC.md §The stage-economics meter — one line of input 3's row grammar, the one
// reader the meter and the price-refresh arm share
#[derive(Debug, PartialEq)]
pub enum Row<'a> {
    Skipped,
    Malformed,
    Priced {
        model: &'a str,
        from: Option<&'a str>,
        rate: Rate,
    },
}

pub fn read_row(line: &str) -> Row<'_> {
    let f: Vec<&str> = line.split('\t').collect();
    let m = f[0];
    if m.is_empty() || m.starts_with('#') || m == "model" {
        return Row::Skipped;
    }
    let from = f.get(5).map(|v| v.trim()).filter(|v| !v.is_empty());
    let cells: Option<Vec<f64>> = (1..5).map(|i| price_cell(f.get(i))).collect();
    let hour = f.get(6).filter(|v| !v.trim().is_empty());
    let write_1h = hour.map(|v| price_cell(Some(v)));
    let (Some(cells), false, false) = (
        cells,
        from.is_some_and(|d| !super::kpi::is_iso_day(d)),
        write_1h.is_some_and(|p| p.is_none()),
    ) else {
        return Row::Malformed;
    };
    Row::Priced {
        model: m,
        from,
        rate: Rate {
            base: [cells[0], cells[1], cells[2], cells[3]],
            write_1h: write_1h.flatten(),
        },
    }
}

impl Prices {
    // spec: drift-kit/SPEC.md §The stage-economics meter — input 3's row grammar; a row that
    // prices nothing is kept by its 1-based line
    pub fn parse(text: &str) -> Prices {
        let mut rows: HashMap<String, Vec<Dated>> = HashMap::new();
        let mut malformed = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let (m, from, price) = match read_row(line) {
                Row::Skipped => continue,
                Row::Malformed => {
                    malformed.push(n + 1);
                    continue;
                }
                Row::Priced { model, from, rate } => (model, from, rate),
            };
            let from = from.map(str::to_string);
            let dated = rows.entry(m.to_string()).or_default();
            match dated.iter_mut().find(|(d, _)| *d == from) {
                Some(slot) => slot.1 = price,
                None => dated.push((from, price)),
            }
        }
        Prices {
            present: true,
            malformed,
            rows,
        }
    }

    // spec: drift-kit/SPEC.md §The cache-TTL arm — a fetched candidate prices its model on every day,
    // in this run's table alone
    pub fn supply(&mut self, model: &str, rate: Rate) {
        self.rows.insert(model.to_string(), vec![(None, rate)]);
    }

    pub fn holds(&self, model: &str) -> bool {
        self.rows.contains_key(model)
    }

    pub fn models(&self) -> impl Iterator<Item = &str> {
        self.rows.keys().map(String::as_str)
    }

    // spec: drift-kit/SPEC.md §The price-refresh arm — the latest `effective_from` the table holds
    // for `model`, an open start holding none
    pub fn latest_dated(&self, model: &str) -> Option<&str> {
        self.rows.get(model)?.iter().filter_map(|(d, _)| d.as_deref()).max()
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the row in force on `day`: the latest
    // `effective_from` on or before it, an open start being earliest
    pub fn in_force(&self, model: &str, day: &str) -> Option<&Rate> {
        self.rows
            .get(model)?
            .iter()
            .filter(|(from, _)| from.as_deref().map_or(true, |d| d <= day))
            .max_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, p)| p)
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the cost cell's term order; a zero
    // count adds no term, or a cost's last digit can differ from the series already logged
    // spec: drift-kit/SPEC.md §The stage-economics meter — Degradation: no tokens price at
    // zero before any lookup, so a placeholder-id turn never degrades a cell
    pub fn cell(&self, model: &str, t: Tokens, day: &str) -> Cell {
        let weighed = self.weigh(model, t, day);
        Cell {
            cost: weighed.map(|(cost, _)| cost),
            wt: weighed.and_then(|(_, weight)| weight).map(|w| w.round() as u64),
            bound: weighed.is_some() && t.write_unsplit > 0,
        }
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — The sessions mode: the cost and the weight
    // before either is rounded, none where a class that has tokens has no price
    fn weigh(&self, model: &str, t: Tokens, day: &str) -> Option<(f64, Option<f64>)> {
        if t == Tokens::default() {
            return Some((0.0, Some(0.0)));
        }
        let r = self.in_force(model, day)?;
        let p = r.base;
        let unsplit = r.write_1h.map(|h| p[3].min(h));
        let terms = [
            (t.input, Some(p[0])),
            (t.output, Some(p[1])),
            (t.cache_read, Some(p[2])),
            (t.write_5m, Some(p[3])),
            (t.write_1h, r.write_1h),
            (t.write_unsplit, unsplit),
        ];
        let (mut cost, mut weighted) = (0.0f64, 0.0f64);
        for (count, price) in terms.into_iter().filter(|(c, _)| *c > 0) {
            let price = price?;
            cost += count as f64 * price;
            weighted += count as f64 * (price / p[0]);
        }
        Some((cost, (p[0] > 0.0).then_some(weighted)))
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the stdout row's token and price fields
pub fn stdout_fields(t: Tokens, c: &Cell) -> String {
    fields_text(t, "", &c.cost_text(), &c.wt_text())
}

// spec: drift-kit/SPEC.md §The task-economics arm — one spelling for the stage and the task rows. A fed
// row's given cost stands beside the table's weighted reading, so the two cells arrive apart, and
// `split` is the task row's two counts, each led by a blank, empty in the stage meter's row
pub fn fields_text(t: Tokens, split: &str, cost: &str, wt: &str) -> String {
    format!(
        "in={} out={} cr={} cw={} (5m={} 1h={} unsplit={}){} cost={} wt={}",
        t.input,
        t.output,
        t.cache_read,
        t.cache_write(),
        t.write_5m,
        t.write_1h,
        t.write_unsplit,
        split,
        cost,
        wt
    )
}

// spec: drift-kit/SPEC.md §The stage-economics meter — Degradation: the incomplete-pricing caveat,
// the `n/a` cells and, on their own line, the `≥` cells
#[derive(Default)]
pub struct Incomplete {
    pub na: usize,
    pub bound: usize,
}

impl Incomplete {
    pub fn note(&mut self, c: &Cell) {
        if c.cost.is_none() {
            self.na += 1;
        } else if c.bound {
            self.bound += 1;
        }
    }

    pub fn caveat(&self) -> String {
        let mut out = String::new();
        if self.na > 0 {
            out.push_str(&format!(
                "  total pricing incomplete — {} cost cell(s) degraded to n/a (unpriced model or \
                 class, or absent table)\n",
                self.na
            ));
        }
        if self.bound > 0 {
            out.push_str(&format!(
                "  {} cost cell(s) a lower bound ({}) — a cache write with no TTL split priced at the \
                 lesser write price\n",
                self.bound, BOUND
            ));
        }
        out
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — an anchor is a transcript that already holds
// a row, carrying the apportionment its own row was split by, so a lead's fan-out and its
// supervision row can never disagree about which iteration the lead belonged to.
// spec: drift-kit/SPEC.md §The stage-economics meter — `starts` is the lead's windows, one start per
// iteration in the iterations' order, empty where the lead was split by the dispatch-count key alone
struct Anchor {
    label: String,
    iters: Vec<String>,
    counts: Vec<u64>,
    starts: Vec<i64>,
    who: String,
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: a row's `date` is the latest stamp date of the stage it
// prices, never the day of the run: ISO dates order as strings, so the latest is the greatest.
#[derive(Default)]
pub struct StampDates {
    stage: HashMap<(String, String), String>,
    iteration: HashMap<String, String>,
}

impl StampDates {
    pub fn note(&mut self, iter: &str, stage: &str, date: &str) {
        if !super::kpi::is_iso_day(date) {
            return;
        }
        let later = |slot: &mut String| {
            if date > slot.as_str() {
                *slot = date.to_string();
            }
        };
        later(
            self.stage
                .entry((iter.to_string(), stage.to_string()))
                .or_default(),
        );
        later(self.iteration.entry(iter.to_string()).or_default());
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — a fan-out row dates by its anchor with the
    // suffix removed, and a supervision anchor (a lead stamps nothing) by its whole iteration's latest.
    pub fn row(&self, iter: &str, stage: &str, supervision: &str, suffix: &str) -> Option<&str> {
        let base = match stage.strip_suffix(suffix) {
            Some(b) if !suffix.is_empty() => b,
            _ => stage,
        };
        if base == supervision {
            return self.iteration.get(iter).map(String::as_str);
        }
        self.stage
            .get(&(iter.to_string(), base.to_string()))
            .map(String::as_str)
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: every line the run writes back is re-dated, not only the
// re-measured ones, so a row whose transcript aged out heals too; `None` is a line no stamp dates.
fn redated(line: &str, dates: &StampDates, supervision: &str, suffix: &str) -> Option<String> {
    let (_, rest) = line.split_once(' ')?;
    let mut f = rest.splitn(3, ' ');
    let (iter, stage) = (f.next()?, f.next()?);
    f.next()?;
    let date = dates.row(iter, stage, supervision, suffix)?;
    Some(format!("{} {}", date, rest))
}

// spec: drift-kit/SPEC.md §The manual-operation meter — one transcript's row-key assignment, as the
// passes below make it: the iterations it bills to and its stage-or-role value
pub struct Attributed {
    pub transcript: String,
    pub iterations: Vec<String>,
    pub row: String,
}

struct Run {
    today: String,
    log: String,
    supervision: String,
    fanout_suffix: String,
    prices: Prices,
    inputs: crate::sessions::Inputs,
    out: String,
    rows: usize,
    incomplete: Incomplete,
    kept: Vec<String>,
    dates: StampDates,
    writes: bool,
    billed: Vec<Attributed>,
}

impl Run {
    fn say(&mut self, line: &str) {
        self.out.push_str(line);
        self.out.push('\n');
    }

    fn bill(&mut self, transcript: &str, iterations: &[String], row: &str) {
        self.billed.push(Attributed {
            transcript: transcript.to_string(),
            iterations: iterations.to_vec(),
            row: row.to_string(),
        });
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the log's dedup key is the
    // `<iteration> <stage> <model>` triple, filtered on append exactly as `session8` is in the
    // sibling meter.
    // comment-tier-exempt: the buffering is this implementation's alone and no section asserts a
    // per-row rewrite — the run reads the log once and writes it once, which is observationally
    // the shell's read-filter-rewrite per row and cheaper by the number of rows
    fn emit_row(&mut self, iter: &str, stage: &str, who: &str, model: &str, t: Tokens) {
        let day = self
            .dates
            .row(iter, stage, &self.supervision, &self.fanout_suffix)
            .unwrap_or(&self.today)
            .to_string();
        let cell = self.prices.cell(model, t, &day);
        self.incomplete.note(&cell);
        self.say(&format!("  {} {} {} [{}]: {}", iter, stage, who, model, stdout_fields(t, &cell)));
        let cost = cell.cost_text();
        let marker = format!("{} {} {} in=", iter, stage, model);
        let line = row_line(&LogRow {
            date: self.today.clone(),
            iteration: iter.to_string(),
            stage: stage.to_string(),
            model: model.to_string(),
            tokens: t,
            cost,
        });
        replace_in_place(&mut self.kept, &marker, line);
        self.rows += 1;
    }

    fn read(&self, transcript: &str) -> String {
        match std::fs::read(transcript) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(_) => String::new(),
        }
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the trend log's row, the one shape its
// writer formats and its readers parse, so the two directions are one grammar
#[derive(Clone, Debug, PartialEq)]
pub struct LogRow {
    pub date: String,
    pub iteration: String,
    pub stage: String,
    pub model: String,
    pub tokens: Tokens,
    pub cost: String,
}

pub fn row_line(r: &LogRow) -> String {
    let t = r.tokens;
    format!(
        "{} {} {} {} in={} out={} cr={} cw={} cost={}",
        r.date,
        r.iteration,
        r.stage,
        r.model,
        t.input,
        t.output,
        t.cache_read,
        t.cache_write(),
        r.cost
    )
}

// spec: drift-kit/SPEC.md §The statistics view — the inverse of `row_line`: a line off its grammar
// is none, so a hand-edited or truncated line drops out rather than charting a guessed figure. The
// log keeps no split, so `cw` reads back as the unsplit write.
pub fn parse_row(line: &str) -> Option<LogRow> {
    let f: Vec<&str> = line.split(' ').collect();
    let [date, iteration, stage, model, i, o, cr, cw, cost] = f[..] else {
        return None;
    };
    let n = |field: &str, key: &str| -> Option<u64> {
        let v = field.strip_prefix(key)?;
        v.bytes().all(|b| b.is_ascii_digit()).then(|| v.parse().ok())?
    };
    let cost = cost.strip_prefix("cost=")?;
    if cost != "n/a" && cost.strip_prefix(BOUND).unwrap_or(cost).parse::<f64>().is_err() {
        return None;
    }
    Some(LogRow {
        date: date.to_string(),
        iteration: iteration.to_string(),
        stage: stage.to_string(),
        model: model.to_string(),
        tokens: Tokens {
            input: n(i, "in=")?,
            output: n(o, "out=")?,
            cache_read: n(cr, "cr=")?,
            write_unsplit: n(cw, "cw=")?,
            ..Tokens::default()
        },
        cost: cost.to_string(),
    })
}

// spec: drift-kit/SPEC.md §The statistics view — a logged cost cell's read: none for `n/a`, else the
// figure and whether it is a `≥` bound
pub fn priced(cell: &str) -> Option<(f64, bool)> {
    let bare = cell.strip_prefix(BOUND);
    let figure = bare.unwrap_or(cell).parse().ok().filter(|v: &f64| v.is_finite())?;
    Some((figure, bare.is_some()))
}

impl LogRow {
    pub fn priced(&self) -> Option<(f64, bool)> {
        priced(&self.cost)
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — a logged line belongs to a row key when the
// key matches at the line's own field boundaries: the date field splits off and the triple matches
// as a prefix of the remainder terminated by ` in=`, never as a free substring.
fn logged_under(line: &str, marker: &str) -> bool {
    matches!(line.split_once(' '), Some((_, rest)) if rest.starts_with(marker))
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: replace in place: the key's
// first line is rewritten where it stands and a later duplicate dropped, so an unchanged re-run is
// byte-identical; only a key new to the log appends.
pub fn replace_in_place(kept: &mut Vec<String>, marker: &str, line: String) {
    match kept.iter().position(|l| logged_under(l, marker)) {
        Some(at) => {
            kept[at] = line;
            let mut n = 0usize;
            kept.retain(|l| {
                n += 1;
                n <= at + 1 || !logged_under(l, marker)
            });
        }
        None => kept.push(line),
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — Degradation: the price table's two notices,
// an absent table and its skipped rows
pub fn price_notices(prices: &Prices, price_table: &str) -> String {
    let mut out = String::new();
    if !prices.present {
        out.push_str(&format!(
            "  no price table ({}) — token-only, cost=n/a (degraded, not failed)\n",
            price_table
        ));
    }
    if !prices.malformed.is_empty() {
        out.push_str(&format!(
            "  {} price-table row(s) skipped — short of four numeric price cells, an \
             effective_from that is not an ISO day, or a cache_write_1h cell that is no price, so \
             they price nothing\n",
            prices.malformed.len()
        ));
    }
    out
}

// spec: drift-kit/SPEC.md §The overhead meter — the shared sessions inputs, drift-kit's own knob
// resolved and handed in
pub fn inputs() -> Result<crate::sessions::Inputs, Fault> {
    let var = |n: &str| std::env::var(n).unwrap_or_default();
    let pwd = var("PWD");
    let here = if pwd.is_empty() {
        crate::walk::cwd().map_err(Fault::tool)?
    } else {
        pwd
    };
    Ok(crate::sessions::Inputs {
        session_id: String::new(),
        harness_id: String::new(),
        child: String::new(),
        sessions_dir: knob("DRIFT_KIT_SESSIONS_DIR")?,
        config_home: var(crate::hook::binding::CONFIG_DIR_VAR),
        home: var(crate::sessions::HOME_VAR),
        here,
    })
}

fn run(writes: bool) -> Result<Run, Fault> {
    Ok(Run {
        today: super::kpi::today_iso(),
        log: if writes {
            knob("DRIFT_KIT_STAGE_ECONOMICS_LOG")?
        } else {
            String::new()
        },
        supervision: knob("DRIFT_KIT_SUPERVISION_LABEL")?,
        fanout_suffix: knob("DRIFT_KIT_FANOUT_SUFFIX")?,
        prices: Prices::default(),
        inputs: inputs()?,
        out: String::new(),
        rows: 0,
        incomplete: Incomplete::default(),
        kept: Vec::new(),
        dates: StampDates::default(),
        writes,
        billed: Vec::new(),
    })
}

// spec: drift-kit/SPEC.md §The stage-economics meter — a trend log's lines before a run rewrites it:
// none for an absent log, a refusal for one that cannot be read, so no run drops the rows it holds
pub(super) fn kept_lines(log: &str, what: &str) -> Result<Vec<String>, Fault> {
    let text = crate::exit::read_optional(&crate::walk::capture_path(log), what)?.unwrap_or_default();
    Ok(text.lines().map(str::to_string).collect())
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    if let Some(period) = mode(args)? {
        return by_session(&period);
    }
    let state_file = knob("DRIFT_KIT_STATE_FILE")?;
    let price_table = knob("DRIFT_KIT_PRICE_TABLE")?;
    let mut r = run(true)?;
    if let Ok(t) = std::fs::read_to_string(&price_table) {
        r.prices = Prices::parse(&t);
    }
    r.kept = kept_lines(&r.log, "stage-economics log")?;
    measure(&mut r, &state_file, &price_table)
}

pub const USAGE: &str = "\
usage: --emit stage-economics [--sessions [--since <date>] [--until <date>]]
  spend per lifecycle stage, model and iteration from the stamps, the
  transcripts and the price table, with the trend log written

  --sessions  price the top-level sessions instead, by session and model with a
              total, reading no stamp and no trend log and writing nothing
  --since, --until
              the first and the last UTC calendar day read, YYYY-MM-DD, each
              inside the period; with --sessions alone";

const SESSIONS: &str = "--sessions";

// spec: drift-kit/SPEC.md §The stage-economics meter — The sessions mode: none for the bare arm, and a
// period without the mode is a usage error
fn mode(args: &[String]) -> Result<Option<Period>, Fault> {
    let usage = |why: String| Fault::usage(format!("stage-economics: {}\n{}", why, USAGE));
    let (period, rest) = period::take(args, &[period::SINCE, period::UNTIL]).map_err(usage)?;
    match rest.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] if period.is_open() => Ok(None),
        [] => Err(usage(format!("{} and {} read with {} alone", period::SINCE, period::UNTIL, SESSIONS))),
        [SESSIONS] => Ok(Some(period)),
        [SESSIONS, SESSIONS, ..] => Err(usage(format!("{} given twice", SESSIONS))),
        [SESSIONS, word, ..] | [word, ..] => Err(usage(format!("unknown argument '{}'", word))),
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — The sessions mode: the top-level sessions priced
// with no stamp, reading neither the state file nor the log
fn by_session(period: &Period) -> Result<String, Fault> {
    let price_table = knob("DRIFT_KIT_PRICE_TABLE")?;
    let prices = std::fs::read_to_string(&price_table).map(|t| Prices::parse(&t)).unwrap_or_default();
    let inputs = inputs()?;
    let mut read = Vec::new();
    for t in crate::sessions::every_transcript_listed(&inputs)?.transcripts {
        let (session8, agent) = super::compaction_census::keys(&t);
        if agent == "-" {
            read.push(Session::read(&t, session8, &super::failure_census::body(&t)?));
        }
    }
    let mut out = session_report(read, period, &prices, &price_table);
    if let Some(notice) = super::overhead_meter::no_sessions_dir(&inputs) {
        out.push_str(&format!("  {}\n", notice));
    }
    Ok(out)
}

struct Session {
    id: String,
    session8: String,
    first: Option<i64>,
    requests: Vec<Request>,
}

impl Session {
    fn read(path: &str, session8: String, body: &str) -> Session {
        let mut requests = requests(body);
        requests.retain(|r| r.tokens != Tokens::default());
        Session {
            id: path.rsplit(['/', '\\']).next().unwrap_or(path).to_string(),
            session8,
            first: first_at(body),
            requests,
        }
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — The sessions mode: requests summed at their own
// days' prices, unrounded until the cell is printed
#[derive(Default)]
struct Spend {
    requests: usize,
    unpriced: usize,
    tokens: Tokens,
    cost: Option<f64>,
    weight: f64,
    unweighed: bool,
    unsplit: bool,
}

impl Spend {
    fn add(&mut self, r: &Request, price: Option<(f64, Option<f64>)>) {
        self.requests += 1;
        self.tokens.add(r.tokens);
        let Some((cost, weight)) = price else {
            self.unpriced += 1;
            return;
        };
        self.cost = Some(self.cost.unwrap_or(0.0) + cost);
        self.weight += weight.unwrap_or(0.0);
        self.unweighed |= weight.is_none();
        self.unsplit |= r.tokens.write_unsplit > 0;
    }

    fn cell(&self) -> Cell {
        Cell {
            cost: self.cost,
            wt: (self.cost.is_some() && !self.unweighed).then(|| self.weight.round() as u64),
            bound: self.cost.is_some() && (self.unpriced > 0 || self.unsplit),
        }
    }

    fn line(&self, who: &str) -> String {
        format!("  {} requests={} {}\n", who, self.requests, stdout_fields(self.tokens, &self.cell()))
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — The sessions mode: an id two sessions share is
// the first one's whose record of it has a day, else the first one's, before the period is cut
fn owners(read: &[Session]) -> HashMap<&str, (usize, Option<&str>)> {
    let mut out: HashMap<&str, (usize, Option<&str>)> = HashMap::new();
    for (at, s) in read.iter().enumerate() {
        for r in s.requests.iter().filter(|r| r.id != NO_ID) {
            let held = out.entry(&r.id).or_insert((at, r.day.as_deref()));
            if held.1.is_none() && r.day.is_some() {
                *held = (at, r.day.as_deref());
            }
        }
    }
    out
}

// spec: drift-kit/SPEC.md §The stage-economics meter — The sessions mode: the rows, the total and a
// line for each thing no row holds
fn session_report(mut read: Vec<Session>, period: &Period, prices: &Prices, price_table: &str) -> String {
    read.sort_by(|a, b| (a.first.is_none(), a.first, &a.id).cmp(&(b.first.is_none(), b.first, &b.id)));
    let owners = owners(&read);
    let (mut shared, mut moved, mut undated, mut rows) = (0usize, 0usize, 0usize, String::new());
    let (mut total, mut unsplit, mut unpriced) = (Spend::default(), Incomplete::default(), Ordered::<usize>::default());
    for (at, s) in read.iter().enumerate() {
        let mut by_model: Ordered<Spend> = Ordered::default();
        for r in &s.requests {
            if let Some((_, day)) = owners.get(r.id.as_str()).filter(|(owner, _)| *owner != at) {
                let asked = r.day.as_deref().map(|d| period.holds(d));
                match day {
                    Some(d) if period.holds(d) => shared += usize::from(asked != Some(false)),
                    _ => moved += usize::from(asked == Some(true)),
                }
                continue;
            }
            let Some(day) = &r.day else {
                undated += 1;
                continue;
            };
            if !period.holds(day) {
                continue;
            }
            let price = prices.weigh(&r.model, r.tokens, day);
            if price.is_none() {
                *unpriced.entry_mut(&r.model, 0) += 1;
            }
            by_model.entry_mut(&r.model, Spend::default()).add(r, price);
            total.add(r, price);
        }
        for (model, spend) in by_model.iter() {
            if spend.unsplit {
                unsplit.bound += 1;
            }
            rows.push_str(&spend.line(&format!("{} {}", s.session8, model)));
        }
    }
    let mut out = format!(
        "stage-economics: {} top-level session(s) read, {} request(s){}\n",
        read.len(),
        total.requests,
        period.text()
    );
    out.push_str(&price_notices(prices, price_table));
    out.push_str(&rows);
    if total.requests > 0 {
        out.push_str(&total.line("total"));
    }
    out.push_str(&unsplit.caveat());
    if total.unpriced > 0 {
        let models: Vec<&str> = unpriced.iter().map(|(m, _)| m.as_str()).collect();
        out.push_str(&format!(
            "  {} request(s) the price table has no price for on their day — {}: their tokens are in the rows, their cost in none\n",
            total.unpriced,
            models.join(", ")
        ));
    }
    if undated > 0 {
        out.push_str(&format!("  {} request(s) with no readable time — in no row, since no day prices them\n", undated));
    }
    if shared > 0 {
        out.push_str(&format!(
            "  {} message(s) left out of a session — another session holds the same id, and its row counts them\n",
            shared
        ));
    }
    if moved > 0 {
        out.push_str(&format!(
            "  {} message(s) in no row — another session holds the same id on a day outside the period, where they count\n",
            moved
        ));
    }
    let empty = read.iter().filter(|s| s.requests.is_empty()).count();
    if empty > 0 {
        out.push_str(&format!("  {} session(s) hold no request\n", empty));
    }
    out.push_str(
        "  (a top-level session's own turns alone: no dispatched agent is in a row, so these share no transcript with \
         --task-economics, whose report has no period; they never add to the stage log)\n",
    );
    out
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the meter's own attribution, run with no
// price table, no log read and no log write, its report discarded
pub fn attribution() -> Result<Vec<Attributed>, Fault> {
    let state_file = knob("DRIFT_KIT_STATE_FILE")?;
    let mut r = run(false)?;
    measure(&mut r, &state_file, "")?;
    Ok(r.billed)
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the attribution invariant: one transcript,
// one (iteration, stage). The stamp pass keys on the **session**, not the stamp, so a session
// bearing two stamps resolves to its last and the yielded stamps take no row.
pub struct StampPass {
    sessions: Ordered<(String, String)>,
    yielded: HashMap<String, String>,
    dates: StampDates,
    stamps: usize,
    label_collision: bool,
    suffix_collision: bool,
}

impl StampPass {
    // spec: drift-kit/SPEC.md §The cache-TTL arm — each stamped session8 with the stage its last
    // stamp names
    pub fn stages(&self) -> impl Iterator<Item = (&str, &str)> {
        self.sessions.iter().map(|(s, (_, stage))| (s.as_str(), stage.as_str()))
    }
}

pub fn stamp_pass(state_file: &str, supervision: &str, fanout_suffix: &str) -> StampPass {
    let mut stamp_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut p = StampPass {
        sessions: Ordered::default(),
        yielded: HashMap::new(),
        dates: StampDates::default(),
        stamps: 0,
        label_collision: false,
        suffix_collision: false,
    };
    for line in crate::history::stamp_lines(state_file) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() || f[0].starts_with('#') || f[0] == "---" || f.len() < 3 {
            continue;
        }
        let (iter, stage, session8) = (f[0], f[1], f[2]);
        if let Some(date) = f.get(3) {
            p.dates.note(iter, stage, date);
        }
        if !stamp_seen.insert(format!("{}/{}/{}", iter, stage, session8)) {
            continue;
        }
        p.stamps += 1;
        if stage == supervision {
            p.label_collision = true;
        }
        if !fanout_suffix.is_empty() && stage.ends_with(fanout_suffix) {
            p.suffix_collision = true;
        }
        let prior = p.sessions.get(session8).map(|(i, s)| format!("{} {}", i, s));
        if let Some(prior) = prior {
            p.yielded
                .entry(session8.to_string())
                .or_default()
                .push_str(&format!("{}; ", prior));
        }
        p.sessions.set(session8, (iter.to_string(), stage.to_string()));
    }
    p
}

fn measure(r: &mut Run, state_file: &str, price_table: &str) -> Result<String, Fault> {
    let mut head = String::new();
    if !std::path::Path::new(&state_file).is_file() {
        head.push_str(&format!(
            "stage-economics: no live state file ({}) — reading committed history alone\n",
            state_file
        ));
    }
    head.push_str(&format!("stage-economics: {}\n", r.today));
    head.push_str(&price_notices(&r.prices, price_table));

    let StampPass {
        sessions,
        yielded,
        dates,
        stamps,
        label_collision,
        suffix_collision,
    } = stamp_pass(state_file, &r.supervision, &r.fanout_suffix);
    r.dates = dates;
    if stamps == 0 {
        head.push_str(&format!(
            "stage-economics: no stamps in either source (committed history or {}) — nothing to \
             read\n  help: set DRIFT_KIT_STATE_FILE to the WORKFLOW-STATE path carrying the stage \
             stamps.\n",
            state_file
        ));
        return Ok(head);
    }

    let mut attributed: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut anchors: Ordered<Anchor> = Ordered::default();
    let mut dispatch: HashMap<String, u64> = HashMap::new();
    let mut first_dispatch: HashMap<String, i64> = HashMap::new();
    let mut leads: Vec<String> = Vec::new();
    let mut unmatched = 0usize;

    // spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: the stage pass
    // accumulates per row key and emits once, the fan-out pass's own shape, so the writer's
    // replace can never annihilate a sibling session's row.
    let mut stage_rows: Ordered<(Tokens, String, usize)> = Ordered::default();
    let mut stage_row_key: Vec<(String, String, String)> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();

    let session_order: Vec<String> = sessions.order.clone();
    for session8 in &session_order {
        let (iter, stage) = sessions.map[session8].clone();
        let Some(transcript) = crate::sessions::find(&r.inputs, session8) else {
            // spec: drift-kit/SPEC.md §The stage-economics meter — unbounded history makes a
            // per-stamp skip notice unbounded output, so unmatched stamps are counted, not listed.
            unmatched += 1;
            continue;
        };
        attributed.insert(transcript.clone());
        r.bill(&transcript, std::slice::from_ref(&iter), &stage);
        // spec: drift-kit/SPEC.md §The stage-economics meter — a stage anchors on the stamp
        // resolving, not on a row being emitted: a stamped stage whose transcript carries no usage
        // is still a real, placeable (iteration, stage) for its subtree.
        anchors.insert_new(
            &transcript,
            Anchor {
                label: stage.clone(),
                iters: vec![iter.clone()],
                counts: vec![1],
                starts: Vec::new(),
                who: session8.clone(),
            },
        );
        // spec: drift-kit/SPEC.md §The stage-economics meter — a nested-tier transcript names its
        // supervising lead in its own path, which is what makes the supervision row derivable with
        // no stamp and no lifecycle change.
        let body = r.read(&transcript);
        if let Some((head_path, _)) = transcript.rsplit_once(&format!("/{}/", SUBAGENTS_DIR)) {
            let lead = head_path.rsplit('/').next().unwrap_or(head_path).to_string();
            let key = format!("{} {}", lead, iter);
            if let Some(at) = first_at(&body) {
                let start = first_dispatch.entry(key.clone()).or_insert(at);
                *start = (*start).min(at);
            }
            *dispatch.entry(key).or_insert(0) += 1;
            if !leads.contains(&lead) {
                leads.push(lead);
            }
        }
        let usage = usage_by_model(&body);
        if usage.is_empty() {
            skipped.push(format!(
                "  {} {} {}: no assistant-turn usage found (skipped)",
                iter, stage, session8
            ));
            continue;
        }
        for (model, t) in usage {
            let rk = format!("{}\u{1}{}\u{1}{}", iter, stage, model);
            if stage_rows.insert_new(&rk, (t, session8.clone(), 1)) {
                stage_row_key.push((iter.clone(), stage.clone(), model.clone()));
            } else {
                let e = stage_rows.entry_mut(&rk, (Tokens::default(), session8.clone(), 0));
                e.0.add(t);
                e.2 += 1;
            }
        }
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: one row per accumulated
    // key, its `who` degrading to a session count where the fold was non-trivial, so a folded row
    // is never read as one session's.
    for (iter, stage, model) in &stage_row_key {
        let rk = format!("{}\u{1}{}\u{1}{}", iter, stage, model);
        let (t, who, count) = stage_rows.get(&rk).expect("the row key was just recorded").clone();
        let who = if count == 1 {
            who
        } else {
            format!("{} sessions", count)
        };
        r.emit_row(iter, stage, &who, model, t);
    }
    for line in &skipped {
        r.say(line);
    }

    for session8 in &session_order {
        if let Some(y) = yielded.get(session8) {
            let (iter, stage) = &sessions.map[session8];
            r.say(&format!(
                "  {}: one session, several stamps — attributed to \"{} {}\"; yielded (no row): {}",
                session8,
                iter,
                stage,
                y.trim_end_matches("; ")
            ));
        }
    }

    supervision_pass(
        r,
        &leads,
        &dispatch,
        &first_dispatch,
        label_collision,
        &mut attributed,
        &mut anchors,
        &mut unmatched,
    );
    let scan = crate::sessions::every_transcript(&r.inputs);
    let (fanout_rows, fanout_unresolved, fanout_no_meta) =
        fanout_pass(r, suffix_collision, &mut attributed, &anchors, &scan);

    if fanout_no_meta {
        r.say(
            "  no dispatch-attribution records beside the transcripts — no fan-out rows this run; \
             every other row is unchanged (degraded, not failed)",
        );
    }
    if fanout_unresolved > 0 {
        r.say(&format!(
            "  {} dispatched transcript(s) resolved no anchor (absent or dangling attribution \
             record, or an over-long chain) — each stays in the unstamped bound below, never \
             guessed",
            fanout_unresolved
        ));
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the under-count bound: the unmatched
    // counter reports stamps with no transcript and is structurally blind to the inverse, so the
    // inverse is counted too. A bound, never an attribution.
    let unstamped = scan.transcripts.iter().filter(|f| !attributed.contains(*f)).count();

    if unmatched > 0 {
        r.say(&format!(
            "  {} stamp(s) had no matching transcript (skipped — session transcripts age out of \
             the sessions dir)",
            unmatched
        ));
    }
    if unstamped > 0 {
        r.say(&format!(
            "  {} transcript(s) in the sessions dir match no stamp and resolved no anchor, so they \
             bill to no row — an upper bound on the unstamped-continuation under-count, not an \
             attribution",
            unstamped
        ));
    }
    if let Some(l) = scan.left_out() {
        r.say(&format!("  {}", l));
    }
    let caveat = r.incomplete.caveat();
    r.out.push_str(&caveat);
    r.say(
        "  (cr=cache-read is the headline burn lever; one transcript bills to exactly one row key \
         — an (iteration, stage-or-role) pair or that pair's fan-out value — so a session bearing \
         several stamps is attributed to its last and the yielded stamps are named above, never \
         billed twice)",
    );
    if fanout_rows > 0 {
        let suffix = r.fanout_suffix.clone();
        r.say(&format!(
            "  a per-stage figure above excludes its own fan-out: the subtree is the adjacent \
             \"{}\" row, an aggregate over every dispatch shape (a fork and a typed dispatch fold \
             into one total)",
            suffix
        ));
    }
    let (log, rows) = (r.log.clone(), r.rows);
    if rows > 0 {
        let mut undated = 0usize;
        let (supervision, suffix) = (r.supervision.clone(), r.fanout_suffix.clone());
        for l in r.kept.iter_mut().filter(|l| !l.is_empty()) {
            match redated(l, &r.dates, &supervision, &suffix) {
                Some(d) => *l = d,
                None => undated += 1,
            }
        }
        if undated > 0 {
            r.say(&format!(
                "  {} row(s) dated by measurement — no dated stamp names their (iteration, stage)",
                undated
            ));
        }
    }
    r.say(&format!("  logged: {} ({} row(s))", log, rows));

    // spec: drift-kit/SPEC.md §The stage-economics meter — the log is touched only where a row was
    // emitted, so a run that priced nothing neither creates nor rewrites it.
    if rows > 0 && r.writes {
        let at = crate::walk::capture_path(&log);
        if let Some(dir) = std::path::Path::new(&at).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut body = r.kept.join("\n");
        if !body.is_empty() {
            body.push('\n');
        }
        super::rewrite::write_over(&at, body.as_bytes()).map_err(|e| Fault::tool(format!("cannot write {}: {}", log, e)))?;
    }
    head.push_str(&r.out);
    Ok(head)
}

// spec: drift-kit/SPEC.md §The stage-economics meter — supervision is its own row, never an
// apportionment across stages: the lead's burn carries no stamp, and folding it into stage rows
// would need an allocation key grounded in nothing measured.
#[allow(clippy::too_many_arguments)]
fn supervision_pass(
    r: &mut Run,
    leads: &[String],
    dispatch: &HashMap<String, u64>,
    first_dispatch: &HashMap<String, i64>,
    label_collision: bool,
    attributed: &mut std::collections::HashSet<String>,
    anchors: &mut Ordered<Anchor>,
    unmatched: &mut usize,
) {
    if leads.is_empty() {
        return;
    }
    if label_collision {
        let label = r.supervision.clone();
        r.say(&format!(
            "  a stamp names the stage \"{}\", colliding with DRIFT_KIT_SUPERVISION_LABEL — no \
             supervision row emitted this run",
            label
        ));
        return;
    }
    let dir = crate::sessions::sessions_dir(&r.inputs);
    for lead in leads {
        let lead_path = format!("{}/{}{}", dir, lead, TRANSCRIPT_SUFFIX);
        if attributed.contains(&lead_path) {
            continue;
        }
        if !std::path::Path::new(&lead_path).is_file() {
            *unmatched += 1;
            continue;
        }
        // spec: drift-kit/SPEC.md §The stage-economics meter — the tie-break is explicit and never
        // a default sort: numeric descending on the dispatch count, then lexicographic ascending on
        // the iteration name, so the remainder lands on a determined iteration.
        let mut split: Vec<(u64, String)> = dispatch
            .iter()
            .filter_map(|(k, n)| {
                k.strip_prefix(&format!("{} ", lead))
                    .map(|iter| (*n, iter.to_string()))
            })
            .collect();
        split.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let mut counts: Vec<u64> = split.iter().map(|(n, _)| *n).collect();
        let mut iters: Vec<String> = split.iter().map(|(_, i)| i.clone()).collect();
        let timed = usage_timed(&r.read(&lead_path));
        if timed.is_empty() {
            continue;
        }
        // spec: drift-kit/SPEC.md §The stage-economics meter — a lead spanning several iterations
        // is split by time where each has a readable start, windows in start order, the counts
        // following so the fallback's remainder lands on the earliest
        let mut starts: Vec<i64> = Vec::new();
        if iters.len() > 1 {
            let got: Option<Vec<i64>> = iters
                .iter()
                .map(|i| first_dispatch.get(&format!("{} {}", lead, i)).copied())
                .collect();
            if let Some(got) = got {
                let mut order: Vec<usize> = (0..iters.len()).collect();
                order.sort_by(|&a, &b| got[a].cmp(&got[b]).then_with(|| iters[a].cmp(&iters[b])));
                starts = order.iter().map(|&i| got[i]).collect();
                counts = order.iter().map(|&i| counts[i]).collect();
                iters = order.iter().map(|&i| iters[i].clone()).collect();
            }
        }
        let rows: Vec<(String, Vec<Tokens>, usize)> = timed
            .iter()
            .map(|(model, records)| {
                let (parts, fell) = split_timed(records, &starts, &counts);
                (model.clone(), parts, fell)
            })
            .collect();
        if iters.len() > 1 {
            let shown: Vec<String> = counts.iter().map(u64::to_string).collect();
            let fell: usize = rows.iter().map(|(_, _, f)| f).sum();
            let who = crate::sessions::normalize(lead);
            if starts.is_empty() {
                r.say(&format!(
                    "  {} supervised {} iterations — apportioned by dispatch count ({}), remainder to \
                     {}",
                    who,
                    iters.len(),
                    shown.join(" "),
                    iters[0]
                ));
            } else if fell == 0 {
                r.say(&format!(
                    "  {} supervised {} iterations — apportioned by time window, each from its first \
                     dispatched session to the next one's",
                    who,
                    iters.len()
                ));
            } else {
                r.say(&format!(
                    "  {} supervised {} iterations — apportioned by time window, each from its first \
                     dispatched session to the next one's; {} record(s) with no readable time by \
                     dispatch count ({}), remainder to {}",
                    who,
                    iters.len(),
                    fell,
                    shown.join(" "),
                    iters[0]
                ));
            }
        }
        let label = r.supervision.clone();
        let who = crate::sessions::normalize(lead);
        for (model, parts, _) in &rows {
            for (i, iter) in iters.iter().enumerate() {
                r.emit_row(iter, &label, &who, model, parts[i]);
            }
        }
        attributed.insert(lead_path.clone());
        r.bill(&lead_path, &iters, &label);
        anchors.insert_new(
            &lead_path,
            Anchor {
                label,
                iters,
                counts,
                starts,
                who,
            },
        );
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the six counts split by one key, and
// `split_tokens`' re-sum-to-the-whole property is why it exists rather than a per-field rounding.
fn apportion(t: Tokens, counts: &[u64]) -> Vec<Tokens> {
    let (i, o, cr) = (
        split_tokens(t.input, counts),
        split_tokens(t.output, counts),
        split_tokens(t.cache_read, counts),
    );
    let (w5, w1, wu) = (
        split_tokens(t.write_5m, counts),
        split_tokens(t.write_1h, counts),
        split_tokens(t.write_unsplit, counts),
    );
    let at = |v: &Vec<u64>, n: usize| v.get(n).copied().unwrap_or(0);
    (0..counts.len().max(1))
        .map(|n| Tokens {
            input: at(&i, n),
            output: at(&o, n),
            cache_read: at(&cr, n),
            write_5m: at(&w5, n),
            write_1h: at(&w1, n),
            write_unsplit: at(&wu, n),
        })
        .collect()
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the fan-out row: the path cannot carry the
// parent edge, so it comes from the harness's sibling meta record and the walk stops at the
// **nearest** anchor, bounded by a visited set and by the transcript population.
// spec: drift-kit/SPEC.md §The task-economics arm — the task join walks the same edges
pub struct ParentWalk {
    parent: HashMap<String, String>,
    have: std::collections::HashSet<String>,
    nested: usize,
}

// spec: drift-kit/SPEC.md §The task-economics arm — an agent id resolves in one `subagents/`
// directory, `agent-<id>` first and the bare id the fallback
pub fn agent_transcript(sub: &str, id: &str) -> Option<String> {
    [format!("{}/agent-{}{}", sub, id, TRANSCRIPT_SUFFIX), format!("{}/{}{}", sub, id, TRANSCRIPT_SUFFIX)]
        .into_iter()
        .find(|p| std::path::Path::new(p).is_file())
}

pub fn subagent_dirs(dir: &str) -> Vec<String> {
    crate::walk::glob_entries_soft(&format!("{}/*/{}", dir, SUBAGENTS_DIR))
}

impl ParentWalk {
    pub fn read(dir: &str) -> ParentWalk {
        let mut walk = ParentWalk {
            parent: HashMap::new(),
            have: std::collections::HashSet::new(),
            nested: 0,
        };
        for sub in subagent_dirs(dir) {
            let metas = crate::walk::glob_entries_soft(&format!("{}/*{}", sub, META_SUFFIX));
            walk.nested += crate::walk::glob_entries_soft(&format!("{}/*{}", sub, TRANSCRIPT_SUFFIX)).len();
            for meta in metas {
                let Some(stem) = meta.strip_suffix(META_SUFFIX) else {
                    continue;
                };
                let transcript = format!("{}{}", stem, TRANSCRIPT_SUFFIX);
                walk.have.insert(transcript.clone());
                let pid = std::fs::read_to_string(&meta)
                    .ok()
                    .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                    .and_then(|v| {
                        v.get(PARENT_AGENT_ID)
                            .and_then(|x| x.as_str())
                            .map(str::to_string)
                    })
                    .unwrap_or_default();
                // spec: drift-kit/SPEC.md §The stage-economics meter — an absent `parentAgentId`
                // means a direct child of the root session; a named agent with no transcript is
                // counted, never guessed, so the edge is left empty and the walk fails at it.
                let resolved = if pid.is_empty() {
                    format!("{}{}", sub.trim_end_matches(&format!("/{}", SUBAGENTS_DIR)), TRANSCRIPT_SUFFIX)
                } else {
                    agent_transcript(&sub, &pid).unwrap_or_default()
                };
                walk.parent.insert(transcript, resolved);
            }
        }
        walk
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — Degradation: nested transcripts with no
    // meta record beside any of them
    pub fn no_meta(&self) -> bool {
        self.nested > 0 && self.have.is_empty()
    }

    pub fn nearest(&self, from: &str, is_anchor: impl Fn(&str) -> bool) -> Option<String> {
        let mut cur = from.to_string();
        let mut hops = 0usize;
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        loop {
            if is_anchor(&cur) {
                return Some(cur);
            }
            hops += 1;
            if hops > self.nested || !seen.insert(cur.clone()) || !self.have.contains(&cur) {
                return None;
            }
            match self.parent.get(&cur) {
                Some(p) if !p.is_empty() => cur = p.clone(),
                _ => return None,
            }
        }
    }
}

fn fanout_pass(
    r: &mut Run,
    suffix_collision: bool,
    attributed: &mut std::collections::HashSet<String>,
    anchors: &Ordered<Anchor>,
    scan: &crate::sessions::Scan,
) -> (usize, usize, bool) {
    if anchors.order.is_empty() {
        return (0, 0, false);
    }
    if suffix_collision {
        let suffix = r.fanout_suffix.clone();
        r.say(&format!(
            "  a stamp names a stage ending in \"{}\", colliding with DRIFT_KIT_FANOUT_SUFFIX — no \
             fan-out rows emitted this run",
            suffix
        ));
        return (0, 0, false);
    }
    let dir = crate::sessions::sessions_dir(&r.inputs);
    let walk = ParentWalk::read(&dir);
    if walk.no_meta() {
        return (0, 0, true);
    }
    // spec: drift-kit/SPEC.md §The stage-economics meter — A copied agent transcript: a walk that
    // reaches a left-out copy has reached the one kept for it
    let walk_anchor = |from: &str| {
        walk.nearest(from, |t| anchors.contains(scan.kept(t))).map(|a| scan.kept(&a).to_string())
    };

    let mut unresolved = 0usize;
    let mut fanout: Ordered<Vec<Tokens>> = Ordered::default();
    let mut fell = 0usize;
    let mut fanout_key: Vec<(String, String)> = Vec::new();
    for f in scan.transcripts.iter().filter(|t| super::context_census::is_agent(t)) {
        if anchors.contains(f) || attributed.contains(f) {
            continue;
        }
        let Some(anchor) = walk_anchor(f) else {
            unresolved += 1;
            continue;
        };
        attributed.insert(f.clone());
        if let Some(a) = anchors.get(&anchor) {
            let row = format!("{}{}", a.label, r.fanout_suffix);
            let iters = a.iters.clone();
            r.bill(f, &iters, &row);
        }
        // spec: drift-kit/SPEC.md §The stage-economics meter — a dispatched transcript takes the
        // window its first record falls in, whole, where its anchor was split by time; one with no
        // readable time takes the anchor's dispatch-count split
        let body = r.read(f);
        let a = anchors.get(&anchor).expect("a walk's anchor is an anchor");
        let window = first_at(&body).filter(|_| !a.starts.is_empty()).map(|at| window_of(&a.starts, at));
        if window.is_none() && !a.starts.is_empty() {
            fell += 1;
        }
        let (counts, width) = (a.counts.clone(), a.counts.len().max(1));
        for (model, t) in usage_by_model(&body) {
            let key = format!("{}\u{1}{}", anchor, model);
            let shares = match window {
                Some(w) => {
                    let mut v = vec![Tokens::default(); width];
                    v[w] = t;
                    v
                }
                None => apportion(t, &counts),
            };
            if fanout.insert_new(&key, shares.clone()) {
                fanout_key.push((anchor.clone(), model.clone()));
            } else {
                for (sum, share) in fanout.entry_mut(&key, Vec::new()).iter_mut().zip(shares) {
                    sum.add(share);
                }
            }
        }
    }

    if fell > 0 {
        r.say(&format!(
            "  {} dispatched transcript(s) with no readable time apportioned by dispatch count, \
             beside the time windows",
            fell
        ));
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — several anchors, one row: apportion
    // first and fold second, since the split is the anchor's property and the row is not.
    let mut rows: Ordered<(Tokens, String, usize)> = Ordered::default();
    let mut row_key: Vec<(String, String, String)> = Vec::new();
    for (anchor, model) in &fanout_key {
        let parts = fanout
            .get(&format!("{}\u{1}{}", anchor, model))
            .expect("the fan-out key was just recorded")
            .clone();
        let a = anchors.get(anchor).expect("an anchor key names an anchor");
        let (label, iters, who) = (a.label.clone(), a.iters.clone(), a.who.clone());
        for (i, iter) in iters.iter().enumerate() {
            let rk = format!("{}\u{1}{}\u{1}{}", iter, label, model);
            if rows.insert_new(&rk, (parts[i], who.clone(), 1)) {
                row_key.push((iter.clone(), label.clone(), model.clone()));
            } else {
                let e = rows.entry_mut(&rk, (Tokens::default(), who.clone(), 0));
                e.0.add(parts[i]);
                e.2 += 1;
            }
        }
    }

    let mut emitted = 0usize;
    let suffix = r.fanout_suffix.clone();
    for (iter, label, model) in &row_key {
        let rk = format!("{}\u{1}{}\u{1}{}", iter, label, model);
        let (t, who, count) = rows.get(&rk).expect("the row key was just recorded").clone();
        let who = if count == 1 {
            who
        } else {
            format!("{} anchors", count)
        };
        r.emit_row(iter, &format!("{}{}", label, suffix), &who, model, t);
        emitted += 1;
    }
    (emitted, unresolved, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The statistics view — the row parse is the format string's inverse,
    // for a priced and an `n/a` cost alike, and a line off the grammar parses to nothing
    #[test]
    fn a_logged_row_parses_back_to_the_row_it_was_formatted_from() {
        for cost in ["12.0664", "n/a", "0.0000", "≥3.5000"] {
            let row = LogRow {
                date: "2026-10-18".to_string(),
                iteration: "alpha".to_string(),
                stage: "build+fanout".to_string(),
                model: "m-1".to_string(),
                tokens: Tokens {
                    input: 1,
                    output: 2,
                    cache_read: 3,
                    write_unsplit: 4,
                    ..Tokens::default()
                },
                cost: cost.to_string(),
            };
            let line = row_line(&row);
            assert_eq!(parse_row(&line), Some(row), "{}", line);
        }
        for bad in [
            "2026-10-18 alpha build m in=1 out=2 cr=3 cw=4",
            "2026-10-18 alpha build m in=1 out=2 cr=x cw=4 cost=0.1",
            "2026-10-18 alpha build m in=1 out=2 cr=3 cw=4 cost=free",
            "2026-10-18 alpha build m in=1 out=2 cr=3 cw=4 cost=≥n/a",
            "2026-10-18 alpha build m in=1 out=2 cr=3 cw=4 cost=≥",
            "2026-10-18 alpha build m in=1 out=2 cw=3 cr=4 cost=0.1",
            "2026-10-18 alpha build m in=1 out=2 cr=3 cw=4 cost=0.1 extra",
            "",
        ] {
            assert!(parse_row(bad).is_none(), "{}", bad);
        }
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the message-id dedup is not an
    // optimisation: a streaming transcript repeats an id with input and cache constant and output
    // growing, so summing raw lines multi-counts. The last record per id is the one kept.
    #[test]
    fn a_repeated_message_id_keeps_its_last_record_rather_than_summing() {
        let body = "{\"type\":\"assistant\",\"message\":{\"id\":\"m1\",\"model\":\"x\",\"usage\":\
                    {\"input_tokens\":10,\"output_tokens\":5,\"cache_read_input_tokens\":100,\
                    \"cache_creation_input_tokens\":20}}}\n\
                    {\"type\":\"assistant\",\"message\":{\"id\":\"m1\",\"model\":\"x\",\"usage\":\
                    {\"input_tokens\":10,\"output_tokens\":8,\"cache_read_input_tokens\":100,\
                    \"cache_creation_input_tokens\":20}}}\n\
                    {\"type\":\"assistant\",\"message\":{\"id\":\"m2\",\"model\":\"x\",\"usage\":\
                    {\"input_tokens\":4,\"output_tokens\":3,\"cache_read_input_tokens\":50,\
                    \"cache_creation_input_tokens\":10}}}\n";
        assert_eq!(
            usage_by_model(body),
            vec![(
                "x".to_string(),
                Tokens {
                    input: 14,
                    output: 11,
                    cache_read: 150,
                    write_unsplit: 30,
                    ..Tokens::default()
                }
            )]
        );
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — input 2's split: the two TTL counts
    // read where present, the unsplit write the total's remainder above them, never negative
    #[test]
    fn the_usage_reader_splits_a_write_by_its_ttl_and_keeps_the_remainder_unsplit() {
        let rec = |id: &str, total: u64, five: u64, hour: u64| {
            format!(
                "{{\"type\":\"assistant\",\"message\":{{\"id\":\"{}\",\"model\":\"x\",\"usage\":\
                 {{\"cache_creation_input_tokens\":{},\"cache_creation\":\
                 {{\"ephemeral_5m_input_tokens\":{},\"ephemeral_1h_input_tokens\":{}}}}}}}}}\n",
                id, total, five, hour
            )
        };
        let body = format!("{}{}{}", rec("a", 10, 4, 6), rec("b", 9, 2, 3), rec("c", 1, 2, 0));
        let t = usage_by_model(&body)[0].1;
        assert_eq!((t.write_5m, t.write_1h, t.write_unsplit), (8, 9, 4));
        assert_eq!(t.cache_write(), 21);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — a line the parser cannot read is skipped
    // rather than fatal, and a non-assistant turn or a null usage contributes nothing.
    #[test]
    fn unreadable_and_usage_less_lines_are_skipped_rather_than_fatal() {
        let body = "not json at all\n\
                    {\"type\":\"user\",\"message\":{\"content\":\"hi\"}}\n\
                    {\"type\":\"assistant\",\"message\":{\"id\":\"a\",\"usage\":null}}\n\
                    {\"type\":\"assistant\",\"message\":{\"id\":\"b\",\"model\":\"m\",\"usage\":\
                    {\"input_tokens\":1}}}\n";
        assert_eq!(
            usage_by_model(body),
            vec![(
                "m".to_string(),
                Tokens {
                    input: 1,
                    ..Tokens::default()
                }
            )]
        );
        assert!(usage_by_model("").is_empty());
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — per-model row order is deterministic
    // where awk's array iteration was unspecified; the log's dedup key is the triple, so no row's
    // identity depends on the order, but the emission's does and it is pinned here.
    #[test]
    fn per_model_rows_come_out_in_first_appearance_order() {
        let line = |id: &str, model: &str| {
            format!(
                "{{\"type\":\"assistant\",\"message\":{{\"id\":\"{}\",\"model\":\"{}\",\
                 \"usage\":{{\"input_tokens\":1}}}}}}\n",
                id, model
            )
        };
        let body = format!("{}{}{}", line("1", "beta"), line("2", "alpha"), line("3", "beta"));
        let models: Vec<String> = usage_by_model(&body).into_iter().map(|(m, _)| m).collect();
        assert_eq!(models, vec!["beta".to_string(), "alpha".to_string()]);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the apportionment re-sums to the whole
    // exactly, remainder to the first slot, which is the property the split exists for.
    #[test]
    fn the_split_re_sums_to_the_whole_with_the_remainder_first() {
        assert_eq!(split_tokens(10, &[1, 1, 1]), vec![4, 3, 3]);
        assert_eq!(split_tokens(10, &[1, 1, 1]).iter().sum::<u64>(), 10);
        assert_eq!(split_tokens(7, &[3, 1]), vec![6, 1]);
        assert_eq!(split_tokens(5, &[1]), vec![5]);
        assert_eq!(split_tokens(5, &[0, 0]), vec![5], "a zero split cannot divide");
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — a window is the latest start at or before
    // an instant, the first reaching back to the lead's start; a record with no readable time takes the
    // dispatch-count key, and the parts re-sum to the whole either way.
    #[test]
    fn a_lead_is_split_by_window_with_the_unreadable_by_count_and_sums_to_the_whole() {
        let starts = [100, 200, 300];
        assert_eq!(window_of(&starts, 5), 0, "before every start, the first window");
        assert_eq!(window_of(&starts, 100), 0);
        assert_eq!(window_of(&starts, 250), 1);
        assert_eq!(window_of(&starts, 9_999), 2, "after the last start, the last window");
        let t = |n: u64| Tokens { input: n, output: n * 10, ..Tokens::default() };
        let records = [(Some(150), t(4)), (Some(50), t(2)), (Some(350), t(8)), (None, t(7)), (None, t(1))];
        let (parts, fell) = split_timed(&records, &starts, &[3, 1, 1]);
        assert_eq!(fell, 2);
        assert_eq!(parts.iter().map(|p| p.input).collect::<Vec<_>>(), vec![12, 1, 9]);
        let sum = parts.iter().fold(Tokens::default(), |mut a, p| {
            a.add(*p);
            a
        });
        assert_eq!((sum.input, sum.output), (22, 220), "the parts re-sum to the whole");
        let (counted, fell) = split_timed(&records, &[], &[3, 1, 1]);
        assert_eq!(fell, 5, "no windows is the count key alone");
        assert_eq!(counted.iter().map(|p| p.input).sum::<u64>(), 22);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the timed usage read keeps the last record
    // per message id with that record's instant, and a transcript's start is its first readable one
    #[test]
    fn the_timed_usage_read_keeps_each_messages_last_instant() {
        let line = |id: &str, out: u64, at: &str| {
            format!(
                "{{\"type\":\"assistant\",\"timestamp\":\"{}\",\"message\":{{\"id\":\"{}\",\"model\":\"x\",\
                 \"usage\":{{\"input_tokens\":1,\"output_tokens\":{}}}}}}}\n",
                at, id, out
            )
        };
        let body = format!(
            "{}{}{}",
            line("m1", 5, "2026-01-01T00:00:10Z"),
            line("m1", 8, "2026-01-01T00:00:12Z"),
            line("m2", 3, "2026-01-01T00:01:00Z")
        );
        let got = usage_timed(&body);
        assert_eq!(got.len(), 1);
        let at = |s: &str| crate::emit::kpi::date_epoch(s);
        let rows = &got[0].1;
        assert_eq!(rows.iter().map(|(_, t)| t.output).collect::<Vec<_>>(), vec![8, 3]);
        assert_eq!(rows[0].0, at("2026-01-01T00:00:12Z"));
        assert!(rows[0].0.is_some() && rows[0].0 < rows[1].0);
        assert_eq!(first_at(&body), at("2026-01-01T00:00:10Z"));
        assert_eq!(first_at("{\"type\":\"assistant\"}\nnot json\n"), None);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the log's replace-on-append matches the
    // dedup triple at the logged line's field boundaries, so a key that is a space-joined substring
    // of another's line leaves that line standing.
    #[test]
    fn the_logs_replace_matches_the_triple_at_its_field_boundaries() {
        let line = "2026-01-01 alpha build m in=1 out=2 cr=3 cw=4 cost=0.1";
        assert!(logged_under(line, "alpha build m in="), "its own key matches");
        assert!(
            !logged_under(line, "build m in="),
            "a key that is a mid-line substring must not match: iteration/stage/model are unquoted"
        );
        assert!(
            !logged_under(line, "alpha build m2 in="),
            "a longer model sharing the shorter one's prefix must not match"
        );
        assert!(
            logged_under(
                "2026-01-01 alph a build m in=1 out=2 cr=3 cw=4 cost=0.1",
                "alph a build m in="
            ),
            "a field carrying a space still matches its own key verbatim"
        );
        assert!(!logged_under("nodatefield", "alpha build m in="));
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: the stage fold keys on a
    // control-character-joined triple, so no two distinct keys can alias through a field carrying a
    // space, and the accumulator sums a key's sessions before any write.
    #[test]
    fn the_stage_fold_sums_a_key_and_cannot_alias_two() {
        let key = |i: &str, s: &str, m: &str| format!("{}\u{1}{}\u{1}{}", i, s, m);
        assert_ne!(key("a b", "c", "m"), key("a", "b c", "m"));
        let mut rows: Ordered<(Tokens, String, usize)> = Ordered::default();
        let one = Tokens {
            input: 10,
            output: 20,
            cache_read: 30,
            write_5m: 40,
            write_1h: 1,
            write_unsplit: 2,
        };
        let two = Tokens {
            input: 5,
            output: 6,
            cache_read: 7,
            write_5m: 8,
            write_1h: 3,
            write_unsplit: 4,
        };
        let rk = key("it", "build", "m");
        assert!(rows.insert_new(&rk, (one, "s1".to_string(), 1)));
        let e = rows.entry_mut(&rk, (Tokens::default(), "s2".to_string(), 0));
        e.0.add(two);
        e.2 += 1;
        let (t, who, count) = rows.get(&rk).expect("just recorded").clone();
        assert_eq!(
            t,
            Tokens {
                input: 15,
                output: 26,
                cache_read: 37,
                write_5m: 48,
                write_1h: 4,
                write_unsplit: 6
            }
        );
        assert_eq!(who, "s1", "the first session's id survives for a one-session key");
        assert_eq!(count, 2, "the contributing session count is what degrades the column");
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: a stage row takes its own stage's latest stamp date, a
    // fan-out row its anchor's, a supervision row (and its fan-out) its iteration's latest; a
    // non-ISO date contributes nothing and an unstamped key keeps the date it has
    #[test]
    fn a_row_is_dated_by_the_latest_stamp_of_what_it_prices() {
        let mut d = StampDates::default();
        d.note("it", "build", "2026-01-02");
        d.note("it", "build", "2026-01-05");
        d.note("it", "build", "2026-01-03");
        d.note("it", "close", "2026-01-09");
        d.note("it", "scope", "none");
        let row = |stage: &str| d.row("it", stage, "supervision", "+fanout");
        assert_eq!(row("build"), Some("2026-01-05"), "latest, not first");
        assert_eq!(row("build+fanout"), Some("2026-01-05"));
        assert_eq!(row("supervision"), Some("2026-01-09"));
        assert_eq!(row("supervision+fanout"), Some("2026-01-09"));
        assert_eq!(row("scope"), None, "a non-ISO date field dates nothing");
        let line = "2099-12-31 it build m in=1 out=2 cr=3 cw=4 cost=0.1";
        assert_eq!(
            redated(line, &d, "supervision", "+fanout").as_deref(),
            Some("2026-01-05 it build m in=1 out=2 cr=3 cw=4 cost=0.1")
        );
        assert_eq!(redated("2099-12-31 other build m in=1", &d, "supervision", "+fanout"), None);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: a re-measured key is rewritten where it stands and a
    // legacy duplicate dropped, so the log's order survives a re-run; a new key appends
    #[test]
    fn a_re_measured_row_is_replaced_in_place_and_its_duplicates_dropped() {
        let mut r = Run {
            today: "2026-01-01".to_string(),
            log: String::new(),
            supervision: "supervision".to_string(),
            fanout_suffix: "+fanout".to_string(),
            prices: Prices::default(),
            inputs: crate::sessions::Inputs {
                session_id: String::new(),
                harness_id: String::new(),
                child: String::new(),
                sessions_dir: String::new(),
                config_home: String::new(),
                home: String::new(),
                here: String::new(),
            },
            out: String::new(),
            rows: 0,
            incomplete: Incomplete::default(),
            kept: vec![
                "2025-01-01 a build m in=9".to_string(),
                "2025-01-01 b build m in=9".to_string(),
                "2025-01-01 a build m in=8".to_string(),
                "2025-01-01 c build m in=9".to_string(),
            ],
            dates: StampDates::default(),
            writes: true,
            billed: Vec::new(),
        };
        let t = Tokens {
            input: 1,
            ..Tokens::default()
        };
        r.emit_row("a", "build", "s", "m", t);
        r.emit_row("d", "build", "s", "m", t);
        let keys: Vec<&str> = r.kept.iter().map(|l| &l[11..17]).collect();
        assert_eq!(keys, vec!["a buil", "b buil", "c buil", "d buil"]);
        assert!(r.kept[0].contains(" in=1 "), "the first line is the one rewritten");
    }

    fn cost(p: &Prices, model: &str, t: Tokens, day: &str) -> String {
        p.cell(model, t, day).cost_text()
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the table's skipped rows, and the
    // term order the cost must sum in: in, out, cache-read, 5-minute write.
    #[test]
    fn the_price_table_skips_its_non_rows_and_prices_in_the_shells_term_order() {
        let p = Prices::parse(
            "# comment\nmodel\tinput\toutput\tcache_read\tcache_write_5m\teffective_from\t\
             cache_write_1h\n\ntest-model\t1\t2\t3\t4\t\t5\n",
        );
        assert!(p.present);
        let t = Tokens {
            input: 14,
            output: 11,
            cache_read: 150,
            write_5m: 30,
            ..Tokens::default()
        };
        let day = "2026-01-01";
        assert_eq!(cost(&p, "test-model", t, day), "606.0000");
        assert_eq!(cost(&p, "model", t, day), "n/a", "the header row is not a priced model");
        assert_eq!(cost(&p, "unpriced", t, day), "n/a");
        assert_eq!(cost(&Prices::default(), "test-model", t, day), "n/a");
        assert!(p.malformed.is_empty());
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — input 3: each write TTL prices at its
    // own column, never one derived from another
    #[test]
    fn a_split_write_prices_each_ttl_at_its_own_column() {
        let p = Prices::parse("m\t1\t0\t0\t4\t\t9\n");
        let t = Tokens {
            write_5m: 2,
            write_1h: 3,
            ..Tokens::default()
        };
        let c = p.cell("m", t, "2026-01-01");
        assert_eq!(c.cost_text(), "35.0000");
        assert_eq!(c.wt_text(), "35");
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — an unsplit write prices at the lesser
    // write price and bounds its cell, the weighted reading with it
    #[test]
    fn an_unsplit_write_prices_at_the_lesser_write_price_as_a_lower_bound() {
        let p = Prices::parse("m\t2\t0\t0\t6\t\t5\n");
        let t = Tokens {
            input: 1,
            write_unsplit: 4,
            ..Tokens::default()
        };
        let c = p.cell("m", t, "2026-01-01");
        assert_eq!(c.cost_text(), "≥22.0000");
        assert_eq!(c.wt_text(), "≥11");
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — a non-zero class with no price in the
    // row in force reads `n/a`, which wins over `≥`; a six-column row prices a 5-minute write
    #[test]
    fn a_class_the_row_lacks_degrades_the_cell_to_n_a() {
        let p = Prices::parse("m\t1\t0\t0\t4\t2026-01-01\n");
        let hour = Tokens {
            write_1h: 1,
            ..Tokens::default()
        };
        let unsplit = Tokens {
            write_unsplit: 1,
            ..Tokens::default()
        };
        let five = Tokens {
            write_5m: 1,
            ..Tokens::default()
        };
        assert_eq!(p.cell("m", hour, "2026-02-01").cost_text(), "n/a");
        assert_eq!(p.cell("m", hour, "2026-02-01").wt_text(), "n/a");
        assert_eq!(p.cell("m", unsplit, "2026-02-01").cost_text(), "n/a", "n/a wins over ≥");
        assert_eq!(p.cell("m", five, "2026-02-01").cost_text(), "4.0000");
        assert!(p.malformed.is_empty(), "a six-column row is not malformed");
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — the weighted reading against a
    // hand-computed sum: each count times its price over the input price, rounded once; a zero
    // input price leaves it `n/a` while the cost stands
    #[test]
    fn the_weighted_reading_is_each_count_scaled_by_its_price_over_input() {
        let p = Prices::parse("m\t0.000004\t0.00002\t0.0000002\t0.000005\t\t0.000008\nfree\t0\t1\t0\t0\t\t0\n");
        let t = Tokens {
            input: 100,
            output: 10,
            cache_read: 1000,
            write_5m: 20,
            write_1h: 30,
            write_unsplit: 0,
        };
        assert_eq!(p.cell("m", t, "2026-01-01").wt_text(), "285");
        let f = p.cell("free", Tokens { output: 3, ..Tokens::default() }, "2026-01-01");
        assert_eq!((f.cost_text().as_str(), f.wt_text().as_str()), ("3.0000", "n/a"));
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — a non-empty column 7 that is no price
    // prices its row nothing; columns past 7 are ignored
    #[test]
    fn a_seventh_cell_that_is_no_price_prices_its_row_nothing() {
        let p = Prices::parse("bad\t1\t0\t0\t0\t\tsoon\nneg\t1\t0\t0\t0\t\t-1\nok\t1\t0\t0\t0\t\t2\tnote\n");
        assert_eq!(p.malformed, vec![1, 2]);
        assert_eq!(
            p.in_force("ok", "2026-01-01"),
            Some(&Rate {
                base: [1.0, 0.0, 0.0, 0.0],
                write_1h: Some(2.0)
            })
        );
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — input 3's `effective_from`: the row in
    // force is the latest start on or before the day, an open start earliest; a day before every
    // row has none; a repeated (model, date) replaces; a non-ISO date prices nothing and is counted
    #[test]
    fn the_row_in_force_is_the_latest_effective_from_on_or_before_the_day() {
        let p = Prices::parse(
            "model\tinput\toutput\tcache_read\tcache_creation\teffective_from\n\
             m\t1\t0\t0\t0\n\
             m\t2\t0\t0\t0\t2026-03-01\n\
             m\t3\t0\t0\t0\t2026-06-01\n\
             m\t9\t0\t0\t0\t2026-06-01\n\
             late\t5\t0\t0\t0\t2026-05-01\n\
             bad\t7\t0\t0\t0\tsoon\n",
        );
        let t = Tokens {
            input: 1,
            ..Tokens::default()
        };
        assert_eq!(cost(&p, "m", t, "2026-01-01"), "1.0000", "open start");
        assert_eq!(cost(&p, "m", t, "2026-03-01"), "2.0000", "on the day");
        assert_eq!(cost(&p, "m", t, "2026-05-31"), "2.0000");
        assert_eq!(cost(&p, "m", t, "2026-07-01"), "9.0000", "a repeat replaces");
        assert_eq!(cost(&p, "late", t, "2026-04-30"), "n/a", "before its every row");
        assert_eq!(cost(&p, "late", t, "2026-05-01"), "5.0000");
        assert_eq!(cost(&p, "bad", t, "2026-07-01"), "n/a", "a malformed date prices nothing");
        assert_eq!(p.malformed, vec![7]);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — a row short of four numeric price
    // cells prices nothing and is counted, so a dropped tab never prices its model at zero
    #[test]
    fn a_short_or_unparsable_price_row_prices_nothing_and_is_counted() {
        let p = Prices::parse(
            "fused 0.000001\t0.000005\t0.0000001\t0.00000125\n\
             blank\t1\t\t0\t0\n\
             word\t1\tfree\t0\t0\n\
             ok\t1\t0\t0\t0\n",
        );
        let t = Tokens {
            input: 1,
            ..Tokens::default()
        };
        for id in ["fused 0.000001", "blank", "word"] {
            assert_eq!(cost(&p, id, t, "2026-01-01"), "n/a", "{id}");
        }
        assert_eq!(cost(&p, "ok", t, "2026-01-01"), "1.0000");
        assert_eq!(p.malformed, vec![1, 2, 3]);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — a price that parses as a float but is no
    // finite non-negative price, and a date shaped like a day but on no calendar, price nothing
    #[test]
    fn a_non_finite_negative_or_impossible_dated_row_prices_nothing_and_is_counted() {
        let p = Prices::parse(
            "nan\tNaN\t0\t0\t0\n\
             inf\t1\tinf\t0\t0\n\
             neg\t1\t0\t-1\t0\n\
             nodate\t1\t0\t0\t0\t2026-00-00\n\
             ok\t1\t0\t0\t0\t2026-02-28\n",
        );
        let t = Tokens {
            input: 1,
            ..Tokens::default()
        };
        for id in ["nan", "inf", "neg", "nodate"] {
            assert_eq!(cost(&p, id, t, "2026-03-01"), "n/a", "{id}");
        }
        assert_eq!(cost(&p, "ok", t, "2026-03-01"), "1.0000");
        assert_eq!(p.malformed, vec![1, 2, 3, 4]);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — Degradation: six zero counts price
    // `0.0000` at any rate, a missing row and an absent table included
    #[test]
    fn a_zero_token_cell_prices_at_zero_without_a_row() {
        let z = Tokens::default();
        assert_eq!(cost(&Prices::default(), "x", z, "2026-01-01"), "0.0000");
        assert_eq!(cost(&Prices::parse(""), "x", z, "2026-01-01"), "0.0000");
    }

    fn turn(id: &str, model: &str, day: &str, input: u64) -> String {
        let time = if day.is_empty() { String::new() } else { format!(r#""timestamp":"{}T10:00:00Z","#, day) };
        format!(r#"{{"type":"assistant",{}"message":{{"id":"{}","model":"{}","usage":{{"input_tokens":{}}}}}}}"#, time, id, model, input)
    }

    fn sessions_mode(held: &[(&str, &[String])], flags: &[&str], table: &str) -> String {
        let read = held
            .iter()
            .map(|(id, lines)| Session::read(&format!("/s/{}.jsonl", id), id.to_string(), &lines.join("\n")))
            .collect();
        let args: Vec<String> = flags.iter().map(|f| f.to_string()).collect();
        let (period, rest) = period::take(&args, &[period::SINCE, period::UNTIL]).unwrap();
        assert!(rest.is_empty());
        session_report(read, &period, &Prices::parse(table), "prices.tsv")
    }

    fn rows(report: &str) -> Vec<String> {
        report
            .lines()
            .filter(|l| l.contains(" requests="))
            .map(|l| {
                let field = |k: &str| l.split(' ').find(|w| w.starts_with(k)).unwrap_or("").to_string();
                let who = l.trim_start().split(" requests=").next().unwrap_or("");
                format!("{} {} {} {} {}", who, field("requests="), field("in="), field("cost="), field("wt="))
            })
            .collect()
    }

    const TWO: &str = "m\t2\t1\t1\t1\nn\t3\t1\t1\t1\n";

    // spec: drift-kit/SPEC.md §Testing — the sessions mode: a row per session and model in the order of
    // the first record, and a total by a hand-computed sum
    #[test]
    fn a_session_prices_by_model_and_the_total_sums_the_rows() {
        let late = [turn("c", "m", "2026-02-05", 7)];
        let early = [turn("a", "m", "2026-02-01", 10), turn("b", "n", "2026-02-02", 4), turn("z", "m", "2026-02-02", 0)];
        let out = sessions_mode(&[("aaaa0001", &late[..]), ("bbbb0001", &early[..])], &[], TWO);
        assert_eq!(
            rows(&out),
            [
                "bbbb0001 m requests=1 in=10 cost=20.0000 wt=10",
                "bbbb0001 n requests=1 in=4 cost=12.0000 wt=4",
                "aaaa0001 m requests=1 in=7 cost=14.0000 wt=7",
                "total requests=3 in=21 cost=46.0000 wt=21",
            ]
        );
        assert!(out.starts_with("stage-economics: 2 top-level session(s) read, 3 request(s)\n"), "{}", out);
        for absent in ["has no price for", "no readable time", "left out", "hold no request"] {
            assert!(!out.contains(absent), "{}", out);
        }
    }

    // spec: drift-kit/SPEC.md §Testing — the sessions mode: both ends' own days are inside the period, and
    // a period holding nothing says so
    #[test]
    fn a_period_cuts_the_requests_and_an_empty_one_prints_no_total() {
        let held: Vec<String> =
            (1..=5).map(|d| turn(&format!("i{}", d), "m", &format!("2026-02-0{}", d), 10u64.pow(d))).collect();
        let cut = |flags: &[&str]| sessions_mode(&[("aaaa0001", &held[..])], flags, TWO);
        assert!(rows(&cut(&["--since", "2026-02-02", "--until", "2026-02-04"]))[0].contains("requests=3 in=11100 "));
        assert!(rows(&cut(&["--since", "2026-02-04"]))[0].contains("requests=2 in=110000 "));
        assert!(rows(&cut(&["--until", "2026-02-01"]))[0].contains("requests=1 in=10 "));
        let none = cut(&["--since", "2026-03-01"]);
        assert!(rows(&none).is_empty());
        assert!(none.starts_with("stage-economics: 1 top-level session(s) read, 0 request(s) since 2026-03-01\n"), "{}", none);
    }

    // spec: drift-kit/SPEC.md §Testing — the sessions mode: a price change inside one session and model,
    // and a cost of less than a printed digit that only an unrounded sum keeps
    #[test]
    fn each_request_is_priced_on_its_own_day_and_summed_unrounded() {
        let table = "m\t1\t1\t1\t1\t2026-01-01\nm\t3\t1\t1\t1\t2026-02-02\ns\t0.00004\t1\t1\t1\n";
        let held = [
            turn("a", "m", "2026-02-01", 10),
            turn("b", "m", "2026-02-02", 10),
            turn("c", "s", "2026-02-02", 1),
            turn("d", "s", "2026-02-02", 1),
        ];
        let out = sessions_mode(&[("aaaa0001", &held[..])], &[], table);
        assert_eq!(rows(&out)[..2], ["aaaa0001 m requests=2 in=20 cost=40.0000 wt=20", "aaaa0001 s requests=2 in=2 cost=0.0001 wt=2"]);
    }

    // spec: drift-kit/SPEC.md §Testing — the sessions mode: shared ids stand in the earlier session alone,
    // whatever order the files come in and whatever the period, and a record with no id is matched to none
    #[test]
    fn a_message_two_sessions_share_is_priced_once() {
        let first = [turn("a", "m", "2026-02-01", 1), turn("b", "m", "2026-02-03", 10)];
        let copy = [turn("b", "m", "2026-02-03", 10), turn("c", "m", "2026-02-04", 100)];
        let note = "  1 message(s) left out of a session ";
        for held in [[("zzzz0001", &first[..]), ("aaaa0001", &copy[..])], [("aaaa0001", &copy[..]), ("zzzz0001", &first[..])]] {
            let out = sessions_mode(&held, &[], TWO);
            assert!(rows(&out)[0].starts_with("zzzz0001 m requests=2 in=11 "), "{}", out);
            assert!(rows(&out)[1].starts_with("aaaa0001 m requests=1 in=100 "), "{}", out);
            assert!(rows(&out)[2].starts_with("total requests=3 in=111 ") && out.contains(note), "{}", out);
            let cut = sessions_mode(&held, &["--since", "2026-02-02"], TWO);
            assert!(rows(&cut)[0].starts_with("zzzz0001 m requests=1 in=10 "), "{}", cut);
            let late = sessions_mode(&held, &["--since", "2026-02-04"], TWO);
            assert!(rows(&late)[0].starts_with("aaaa0001 m requests=1 in=100 "), "{}", late);
            assert!(!late.contains("message(s)"), "{}", late);
        }
        let tied = sessions_mode(&[("bbbb0001", &first[..]), ("aaaa0001", &first[..])], &[], TWO);
        assert_eq!(rows(&tied).len(), 2, "{}", tied);
        assert!(rows(&tied)[0].starts_with("aaaa0001 "), "{}", tied);
        let bare = [turn("a", "m", "2026-02-01", 5).replace(r#""id":"a","#, "")];
        let out = sessions_mode(&[("aaaa0001", &bare[..]), ("bbbb0001", &bare[..])], &[], TWO);
        assert!(rows(&out)[2].starts_with("total requests=2 in=10 ") && !out.contains("left out"), "{}", out);
    }

    // spec: drift-kit/SPEC.md §Testing — the sessions mode: a copy never names a row that is not there, a
    // message whose session's day lies outside the period is said, and one that only a copy dates is priced
    #[test]
    fn a_shared_message_is_lost_to_no_period_and_points_at_no_missing_row() {
        let first = [turn("a", "m", "2026-02-01", 1), turn("b", "m", "2026-02-02", 10)];
        let moved = [turn("b", "m", "2026-02-04", 10), turn("c", "m", "2026-02-05", 100)];
        let held = [("aaaa0001", &first[..]), ("bbbb0001", &moved[..])];
        let out = sessions_mode(&held, &["--since", "2026-02-03"], TWO);
        assert_eq!(rows(&out).len(), 2, "{}", out);
        assert!(rows(&out)[1].starts_with("total requests=1 in=100 ") && !out.contains("left out"), "{}", out);
        assert!(out.contains("  1 message(s) in no row — another session holds the same id on a day outside the period"), "{}", out);
        let rest = sessions_mode(&held, &["--until", "2026-02-02"], TWO);
        assert!(rows(&rest).last().unwrap().starts_with("total requests=2 in=11 ") && !rest.contains("message(s)"), "{}", rest);

        let undated = [turn("a", "m", "2026-02-01", 1), turn("b", "m", "", 10)];
        let held = [("aaaa0001", &undated[..]), ("bbbb0001", &moved[..])];
        for flags in [&[][..], &["--since", "2026-02-01"]] {
            let out = sessions_mode(&held, flags, TWO);
            assert!(rows(&out)[0].starts_with("aaaa0001 m requests=1 in=1 "), "{}", out);
            assert!(rows(&out)[1].starts_with("bbbb0001 m requests=2 in=110 "), "{}", out);
            assert!(out.contains("  1 message(s) left out of a session ") && !out.contains("no readable time"), "{}", out);
        }
    }

    // spec: drift-kit/SPEC.md §Testing — the sessions mode: an undated request, a model with no price
    // beside one that has and alone, an unsplit write and an absent table, each on its own line
    #[test]
    fn what_the_mode_cannot_price_is_counted_and_never_a_zero() {
        let held = [turn("a", "m", "", 1), turn("b", "m", "2026-02-01", 2), turn("c", "x", "2026-02-01", 4)];
        let none = [turn("", "x", "", 0)];
        let out = sessions_mode(&[("aaaa0001", &held[..]), ("bbbb0001", &none[..])], &["--since", "2026-02-01"], TWO);
        assert_eq!(
            rows(&out),
            [
                "aaaa0001 m requests=1 in=2 cost=4.0000 wt=2",
                "aaaa0001 x requests=1 in=4 cost=n/a wt=n/a",
                "total requests=2 in=6 cost=≥4.0000 wt=≥2",
            ]
        );
        for line in ["  1 request(s) the price table has no price for on their day — x:", "  1 request(s) with no readable time ", "  1 session(s) hold no request\n"] {
            assert!(out.contains(line), "{}", out);
        }
        assert!(!out.contains("lower bound"), "a partly priced total is no unsplit write: {}", out);
        let from_march = "m\t2\t1\t1\t1\t2026-03-01\n";
        let two = [turn("a", "m", "2026-02-01", 1), turn("b", "m", "2026-03-01", 2)];
        assert_eq!(rows(&sessions_mode(&[("aaaa0001", &two[..])], &[], from_march))[0], "aaaa0001 m requests=2 in=3 cost=≥4.0000 wt=≥2");
        let unsplit = [turn("a", "m", "2026-02-01", 1).replace(r#""input_tokens":1"#, r#""cache_creation_input_tokens":3"#)];
        let out = sessions_mode(&[("aaaa0001", &unsplit[..])], &[], "m\t2\t1\t1\t1\t\t4\n");
        assert!(rows(&out)[0].contains("cost=≥3.0000") && out.contains("  1 cost cell(s) a lower bound (≥)"), "{}", out);
        let read = vec![Session::read("/s/aaaa0001.jsonl", "aaaa0001".to_string(), &held.join("\n"))];
        let out = session_report(read, &Period::default(), &Prices::default(), "prices.tsv");
        assert!(out.contains("  no price table (prices.tsv)") && rows(&out).iter().all(|r| r.ends_with("cost=n/a wt=n/a")), "{}", out);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — The sessions mode: a period reads with the
    // mode alone, and an argument neither names is refused
    #[test]
    fn a_period_without_the_mode_and_an_unknown_argument_are_usage_errors() {
        let at = |raw: &[&str]| mode(&raw.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(at(&[]).unwrap(), None);
        assert_eq!(at(&[SESSIONS]).unwrap(), Some(Period::default()));
        assert!(!at(&["--since", "2026-02-01", SESSIONS]).unwrap().expect("the mode").is_open());
        for bad in [&["--since", "2026-02-01"][..], &["--until", "2026-02-01"], &["x"], &[SESSIONS, "x"], &[SESSIONS, SESSIONS], &[SESSIONS, "--since"]] {
            let f = at(bad).unwrap_err();
            assert!(f.status() == 2 && f.contains("usage: --emit stage-economics"), "{:?}: {}", bad, f);
        }
    }
}
