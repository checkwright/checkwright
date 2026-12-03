// spec: drift-kit/SPEC.md §The stage-economics meter — lifecycle spend by stage × model ×
// iteration: WORKFLOW-STATE stamps ⋈ transcripts ⋈ a consumer price table, advisory by
// construction so exit is always 0 and a missing input is a notice rather than a failure.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member on the forced-family test
// (it reads seven consumer knobs), and `Arm::Emit` because exit is always 0, so no `1` is
// load-bearing and the `{0, 2, 3}` collapse costs nothing.
use crate::exit::Fault;
use crate::hook::binding::{META_SUFFIX, PARENT_AGENT_ID, SUBAGENTS_DIR, TRANSCRIPT_SUFFIX};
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

// spec: drift-kit/SPEC.md §The stage-economics meter — the four token categories, carried as one
// value everywhere they travel so a pass cannot fold three of them and drop the fourth.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

impl Tokens {
    pub fn add(&mut self, o: Tokens) {
        self.input += o.input;
        self.output += o.output;
        self.cache_read += o.cache_read;
        self.cache_write += o.cache_write;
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

// spec: drift-kit/SPEC.md §The stage-economics meter — one transcript line read as an assistant
// record: its message id, model, usage and top-level effort. A line that is not one, or carries no
// usage, is none. The meter and delegation-kit's `--model-verdict` both read records through this.
// spec: drift-kit/SPEC.md §The task-economics arm — `day` is the ISO day of the line's timestamp,
// none where the line carries none
pub struct Record {
    pub id: String,
    pub model: String,
    pub tokens: Tokens,
    pub effort: Option<String>,
    pub day: Option<String>,
}

pub fn record(line: &str) -> Option<Record> {
    let v = serde_json::from_str::<serde_json::Value>(line).ok()?;
    if v.get("type").and_then(|t| t.as_str()) != Some("assistant") {
        return None;
    }
    let msg = v.get("message")?;
    let usage = msg.get("usage").filter(|u| !u.is_null())?;
    let n = |k: &str| usage.get(k).and_then(|x| x.as_u64()).unwrap_or(0);
    Some(Record {
        id: msg.get("id").and_then(|x| x.as_str()).unwrap_or("?").to_string(),
        model: msg.get("model").and_then(|x| x.as_str()).unwrap_or("?").to_string(),
        tokens: Tokens {
            input: n("input_tokens"),
            output: n("output_tokens"),
            cache_read: n("cache_read_input_tokens"),
            cache_write: n("cache_creation_input_tokens"),
        },
        effort: v.get("effort").and_then(|x| x.as_str()).filter(|e| !e.is_empty()).map(str::to_string),
        day: v
            .get("timestamp")
            .and_then(|x| x.as_str())
            .and_then(|t| t.get(..10))
            .filter(|d| super::kpi::is_iso_day(d))
            .map(str::to_string),
    })
}

// spec: drift-kit/SPEC.md §The stage-economics meter — a streaming transcript repeats a message id
// across lines with input and cache constant and output growing, so the **last** record per id is
// kept and raw lines are never summed; an unreadable line is skipped rather than fatal.
pub fn usage_by_model(body: &str) -> Vec<(String, Tokens)> {
    usage_dated(body).0
}

// spec: drift-kit/SPEC.md §The task-economics arm — the same usage read, with the latest day any
// usage-bearing line carries
pub fn usage_dated(body: &str) -> (Vec<(String, Tokens)>, Option<String>) {
    let mut ids: Ordered<(String, Tokens)> = Ordered::default();
    let mut latest: Option<String> = None;
    for r in body.lines().filter_map(record) {
        if r.day.as_deref() > latest.as_deref() {
            latest = r.day.clone();
        }
        ids.set(&r.id, (r.model, r.tokens));
    }
    let mut by_model: Ordered<Tokens> = Ordered::default();
    for (_, (model, t)) in ids.iter() {
        by_model.entry_mut(model, Tokens::default()).add(*t);
    }
    (by_model.iter().map(|(m, t)| (m.clone(), *t)).collect(), latest)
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

type Dated = (Option<String>, [f64; 4]);

impl Prices {
    // spec: drift-kit/SPEC.md §The stage-economics meter — input 3's row shape: several rows per
    // model, a repeated (model, date) replacing the first; a short row, a cell that is no finite
    // non-negative number, or a non-ISO date prices nothing and is kept by its 1-based line
    pub fn parse(text: &str) -> Prices {
        let mut rows: HashMap<String, Vec<Dated>> = HashMap::new();
        let mut malformed = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let f: Vec<&str> = line.split('\t').collect();
            let m = f[0];
            if m.is_empty() || m.starts_with('#') || m == "model" {
                continue;
            }
            let from = f.get(5).map(|v| v.trim()).filter(|v| !v.is_empty());
            let cells: Option<Vec<f64>> = (1..5)
                .map(|i| f.get(i).and_then(|v| v.trim().parse::<f64>().ok()).filter(|p| p.is_finite() && *p >= 0.0))
                .collect();
            let (Some(cells), false) = (cells, from.is_some_and(|d| !super::kpi::is_iso_day(d))) else {
                malformed.push(n + 1);
                continue;
            };
            let from = from.map(str::to_string);
            let dated = rows.entry(m.to_string()).or_default();
            let price = [cells[0], cells[1], cells[2], cells[3]];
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

    // spec: drift-kit/SPEC.md §The stage-economics meter — the row in force on `day`: the latest
    // `effective_from` on or before it, an open start being earliest
    pub fn in_force(&self, model: &str, day: &str) -> Option<&[f64; 4]> {
        self.rows
            .get(model)?
            .iter()
            .filter(|(from, _)| from.as_deref().map_or(true, |d| d <= day))
            .max_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, p)| p)
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — floating-point addition is not
    // associative, so the four terms sum in the shell's own left-to-right order (in, out,
    // cache-read, cache-creation) or a cost's last digit can differ from the series already logged.
    // spec: drift-kit/SPEC.md §The stage-economics meter — Degradation: no tokens price at
    // zero before any lookup, so a placeholder-id turn never degrades a cell
    pub fn cell(&self, model: &str, t: Tokens, day: &str) -> Option<String> {
        if t == Tokens::default() {
            return Some(format!("{:.4}", 0.0));
        }
        let p = self.in_force(model, day)?;
        let cost = t.input as f64 * p[0]
            + t.output as f64 * p[1]
            + t.cache_read as f64 * p[2]
            + t.cache_write as f64 * p[3];
        Some(format!("{:.4}", cost))
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — an anchor is a transcript that already holds
// a row, carrying the apportionment its own row was split by, so a lead's fan-out and its
// supervision row can never disagree about which iteration the lead belonged to.
struct Anchor {
    label: String,
    iters: Vec<String>,
    counts: Vec<u64>,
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
    incomplete: bool,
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
        let cost = self
            .prices
            .cell(model, t, &day)
            .unwrap_or_else(|| "n/a".to_string());
        if cost == "n/a" {
            self.incomplete = true;
        }
        self.say(&format!(
            "  {} {} {} [{}]: in={} out={} cr={} cw={} cost={}",
            iter, stage, who, model, t.input, t.output, t.cache_read, t.cache_write, cost
        ));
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

    fn usage(&self, transcript: &str) -> Vec<(String, Tokens)> {
        match std::fs::read(transcript) {
            Ok(b) => usage_by_model(&String::from_utf8_lossy(&b)),
            Err(_) => Vec::new(),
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
        r.date, r.iteration, r.stage, r.model, t.input, t.output, t.cache_read, t.cache_write, r.cost
    )
}

// spec: drift-kit/SPEC.md §The statistics view — the inverse of `row_line`: a line off its grammar
// is none, so a hand-edited or truncated line drops out rather than charting a guessed figure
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
    if cost != "n/a" && cost.parse::<f64>().is_err() {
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
            cache_write: n(cw, "cw=")?,
        },
        cost: cost.to_string(),
    })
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
            "  {} price-table row(s) skipped — short of four numeric price cells or an \
             effective_from that is not an ISO day, so they price nothing\n",
            prices.malformed.len()
        ));
    }
    out
}

fn knob(name: &str) -> Result<String, Fault> {
    crate::walk::knob_scalar(name).map_err(Fault::refused)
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
        incomplete: false,
        kept: Vec::new(),
        dates: StampDates::default(),
        writes,
        billed: Vec::new(),
    })
}

pub fn emit(_args: &[String]) -> Result<String, Fault> {
    let state_file = knob("DRIFT_KIT_STATE_FILE")?;
    let price_table = knob("DRIFT_KIT_PRICE_TABLE")?;
    let mut r = run(true)?;
    if let Ok(t) = std::fs::read_to_string(&price_table) {
        r.prices = Prices::parse(&t);
    }
    if let Ok(b) = std::fs::read(crate::walk::capture_path(&r.log)) {
        r.kept = String::from_utf8_lossy(&b)
            .lines()
            .map(str::to_string)
            .collect();
    }
    measure(&mut r, &state_file, &price_table)
}

// spec: drift-kit/SPEC.md §The manual-operation meter — the meter's own attribution, run with no
// price table, no log read and no log write, its report discarded
pub fn attribution() -> Result<Vec<Attributed>, Fault> {
    let state_file = knob("DRIFT_KIT_STATE_FILE")?;
    let mut r = run(false)?;
    measure(&mut r, &state_file, "")?;
    Ok(r.billed)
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

    // spec: drift-kit/SPEC.md §The stage-economics meter — the attribution invariant: one
    // transcript, one (iteration, stage). The stamp pass keys on the **session**, not the stamp, so
    // a session bearing two stamps resolves to its last and the yielded stamps take no row.
    let mut stamp_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut sessions: Ordered<(String, String)> = Ordered::default();
    let mut yielded: HashMap<String, String> = HashMap::new();
    let (mut label_collision, mut suffix_collision, mut stamps) = (false, false, 0usize);
    for line in crate::history::stamp_lines(state_file) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() || f[0].starts_with('#') || f[0] == "---" || f.len() < 3 {
            continue;
        }
        let (iter, stage, session8) = (f[0], f[1], f[2]);
        if let Some(date) = f.get(3) {
            r.dates.note(iter, stage, date);
        }
        if !stamp_seen.insert(format!("{}/{}/{}", iter, stage, session8)) {
            continue;
        }
        stamps += 1;
        if stage == r.supervision {
            label_collision = true;
        }
        if !r.fanout_suffix.is_empty() && stage.ends_with(&r.fanout_suffix) {
            suffix_collision = true;
        }
        let prior = sessions.get(session8).map(|(i, s)| format!("{} {}", i, s));
        if let Some(prior) = prior {
            yielded
                .entry(session8.to_string())
                .or_default()
                .push_str(&format!("{}; ", prior));
        }
        sessions.set(session8, (iter.to_string(), stage.to_string()));
    }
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
    let mut leads: Vec<String> = Vec::new();
    let (mut unmatched, mut unstamped) = (0usize, 0usize);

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
                who: session8.clone(),
            },
        );
        // spec: drift-kit/SPEC.md §The stage-economics meter — a nested-tier transcript names its
        // supervising lead in its own path, which is what makes the supervision row derivable with
        // no stamp and no lifecycle change.
        if let Some((head_path, _)) = transcript.rsplit_once(&format!("/{}/", SUBAGENTS_DIR)) {
            let lead = head_path.rsplit('/').next().unwrap_or(head_path).to_string();
            *dispatch.entry(format!("{} {}", lead, iter)).or_insert(0) += 1;
            if !leads.contains(&lead) {
                leads.push(lead);
            }
        }
        let usage = r.usage(&transcript);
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
        label_collision,
        &mut attributed,
        &mut anchors,
        &mut unmatched,
    );
    let (fanout_rows, fanout_unresolved, fanout_no_meta) =
        fanout_pass(r, suffix_collision, &mut attributed, &anchors);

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
    for f in crate::sessions::every_transcript(&r.inputs) {
        if !attributed.contains(&f) {
            unstamped += 1;
        }
    }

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
    if r.incomplete {
        r.say(
            "  total pricing incomplete — one or more model cost cells degraded to n/a (unpriced \
             model or absent table)",
        );
    }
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
        std::fs::write(&at, body).map_err(|e| Fault::tool(format!("cannot write {}: {}", log, e)))?;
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
        let counts: Vec<u64> = split.iter().map(|(n, _)| *n).collect();
        let iters: Vec<String> = split.iter().map(|(_, i)| i.clone()).collect();
        let usage = r.usage(&lead_path);
        if usage.is_empty() {
            continue;
        }
        if iters.len() > 1 {
            let shown: Vec<String> = counts.iter().map(u64::to_string).collect();
            r.say(&format!(
                "  {} supervised {} iterations — apportioned by dispatch count ({}), remainder to \
                 {}",
                crate::sessions::normalize(lead),
                iters.len(),
                shown.join(" "),
                iters[0]
            ));
        }
        let label = r.supervision.clone();
        let who = crate::sessions::normalize(lead);
        for (model, t) in usage {
            let parts = apportion(t, &counts);
            for (i, iter) in iters.iter().enumerate() {
                r.emit_row(iter, &label, &who, &model, parts[i]);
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
                who,
            },
        );
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the four categories split by one key, and
// `split_tokens`' re-sum-to-the-whole property is why it exists rather than a per-field rounding.
fn apportion(t: Tokens, counts: &[u64]) -> Vec<Tokens> {
    let (i, o, cr, cw) = (
        split_tokens(t.input, counts),
        split_tokens(t.output, counts),
        split_tokens(t.cache_read, counts),
        split_tokens(t.cache_write, counts),
    );
    let at = |v: &Vec<u64>, n: usize| v.get(n).copied().unwrap_or(0);
    (0..counts.len().max(1))
        .map(|n| Tokens {
            input: at(&i, n),
            output: at(&o, n),
            cache_read: at(&cr, n),
            cache_write: at(&cw, n),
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
    let walk_anchor = |from: &str, anchors: &Ordered<Anchor>| walk.nearest(from, |t| anchors.contains(t));

    let mut unresolved = 0usize;
    let mut fanout: Ordered<Tokens> = Ordered::default();
    let mut fanout_key: Vec<(String, String)> = Vec::new();
    for f in crate::walk::glob_entries_soft(&format!("{}/*/{}/*{}", dir, SUBAGENTS_DIR, TRANSCRIPT_SUFFIX)) {
        if anchors.contains(&f) || attributed.contains(&f) {
            continue;
        }
        let Some(anchor) = walk_anchor(&f, anchors) else {
            unresolved += 1;
            continue;
        };
        attributed.insert(f.clone());
        if let Some(a) = anchors.get(&anchor) {
            let row = format!("{}{}", a.label, r.fanout_suffix);
            let iters = a.iters.clone();
            r.bill(&f, &iters, &row);
        }
        for (model, t) in r.usage(&f) {
            let key = format!("{}\u{1}{}", anchor, model);
            if fanout.insert_new(&key, t) {
                fanout_key.push((anchor.clone(), model.clone()));
            } else {
                fanout.entry_mut(&key, Tokens::default()).add(t);
            }
        }
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — several anchors, one row: apportion
    // first and fold second, since the split is the anchor's property and the row is not.
    let mut rows: Ordered<(Tokens, String, usize)> = Ordered::default();
    let mut row_key: Vec<(String, String, String)> = Vec::new();
    for (anchor, model) in &fanout_key {
        let t = *fanout
            .get(&format!("{}\u{1}{}", anchor, model))
            .expect("the fan-out key was just recorded");
        let a = anchors.get(anchor).expect("an anchor key names an anchor");
        let (label, iters, who) = (a.label.clone(), a.iters.clone(), a.who.clone());
        let parts = apportion(t, &a.counts);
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
        for cost in ["12.0664", "n/a", "0.0000"] {
            let row = LogRow {
                date: "2026-10-18".to_string(),
                iteration: "alpha".to_string(),
                stage: "build+fanout".to_string(),
                model: "m-1".to_string(),
                tokens: Tokens {
                    input: 1,
                    output: 2,
                    cache_read: 3,
                    cache_write: 4,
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
                    cache_write: 30
                }
            )]
        );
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
            cache_write: 40,
        };
        let two = Tokens {
            input: 5,
            output: 6,
            cache_read: 7,
            cache_write: 8,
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
                cache_write: 48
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
            incomplete: false,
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

    // spec: drift-kit/SPEC.md §The stage-economics meter — the table's skipped rows, and the
    // term order the cost must sum in: in, out, cache-read, cache-creation.
    #[test]
    fn the_price_table_skips_its_non_rows_and_prices_in_the_shells_term_order() {
        let p = Prices::parse("# comment\nmodel\tinput\toutput\tcache_read\tcache_creation\n\n\
                               test-model\t1\t2\t3\t4\n");
        assert!(p.present);
        let t = Tokens {
            input: 14,
            output: 11,
            cache_read: 150,
            cache_write: 30,
        };
        let day = "2026-01-01";
        assert_eq!(p.cell("test-model", t, day).as_deref(), Some("606.0000"));
        assert_eq!(p.cell("model", t, day), None, "the header row is not a priced model");
        assert_eq!(p.cell("unpriced", t, day), None);
        assert_eq!(Prices::default().cell("test-model", t, day), None);
        assert!(p.malformed.is_empty());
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
        assert_eq!(p.cell("m", t, "2026-01-01").as_deref(), Some("1.0000"), "open start");
        assert_eq!(p.cell("m", t, "2026-03-01").as_deref(), Some("2.0000"), "on the day");
        assert_eq!(p.cell("m", t, "2026-05-31").as_deref(), Some("2.0000"));
        assert_eq!(p.cell("m", t, "2026-07-01").as_deref(), Some("9.0000"), "a repeat replaces");
        assert_eq!(p.cell("late", t, "2026-04-30"), None, "before its every row");
        assert_eq!(p.cell("late", t, "2026-05-01").as_deref(), Some("5.0000"));
        assert_eq!(p.cell("bad", t, "2026-07-01"), None, "a malformed date prices nothing");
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
            assert_eq!(p.cell(id, t, "2026-01-01"), None, "{id}");
        }
        assert_eq!(p.cell("ok", t, "2026-01-01").as_deref(), Some("1.0000"));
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
            assert_eq!(p.cell(id, t, "2026-03-01"), None, "{id}");
        }
        assert_eq!(p.cell("ok", t, "2026-03-01").as_deref(), Some("1.0000"));
        assert_eq!(p.malformed, vec![1, 2, 3, 4]);
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — Degradation: four zero counts price
    // `0.0000` at any rate, a missing row and an absent table included
    #[test]
    fn a_zero_token_cell_prices_at_zero_without_a_row() {
        let z = Tokens::default();
        assert_eq!(Prices::default().cell("x", z, "2026-01-01").as_deref(), Some("0.0000"));
        assert_eq!(Prices::parse("").cell("x", z, "2026-01-01").as_deref(), Some("0.0000"));
    }
}
