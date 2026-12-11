// spec: drift-kit/SPEC.md §The cache-TTL arm — each dispatched agent type's spend re-priced at both
// prompt-cache TTLs from the row in force per model and request day, the cheaper one suggested and
// a declared TTL measuring dearer flagged
// spec: gate-sdk/SPEC.md §The non-gate arm — `Arm::Emit`: exit is 0 on any report, so no `1` is
// load-bearing
use super::agent_tiers::{definitions, experimental, CACHE_TTL};
use super::context_census::{agent_type, is_agent};
use super::price_coverage::{read_table, table_path, window};
use super::stage_economics::{self, Cell, Incomplete, Prices, Tokens};
use crate::exit::Fault;
use crate::sessions;
use std::collections::{BTreeMap, HashMap};

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_CACHE_TTL_DAYS",
    "DRIFT_KIT_PRICE_TABLE",
    "DRIFT_KIT_STATE_FILE",
    "DRIFT_KIT_AGENT_DIR",
];

// spec: drift-kit/SPEC.md §The cache-TTL arm — the two TTLs a harness offers, in output order
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ttl {
    Five,
    Hour,
}

const TTLS: [Ttl; 2] = [Ttl::Five, Ttl::Hour];

impl Ttl {
    fn name(self) -> &'static str {
        match self {
            Ttl::Five => "5m",
            Ttl::Hour => "1h",
        }
    }

    fn secs(self) -> i64 {
        match self {
            Ttl::Five => 300,
            Ttl::Hour => 3600,
        }
    }

    fn parse(s: &str) -> Option<Ttl> {
        TTLS.into_iter().find(|t| t.name() == s)
    }
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — one message id: the last record's usage and model,
// the first record's instant and day as its start, the last record's instant as its end
#[derive(Debug)]
struct Request {
    model: String,
    tokens: Tokens,
    start: Option<i64>,
    end: Option<i64>,
    day: Option<String>,
}

impl Request {
    // spec: drift-kit/SPEC.md §The cache-TTL arm — a write carrying one TTL's split and nothing else
    fn recorded(&self) -> Option<Ttl> {
        let t = self.tokens;
        match (t.write_5m > 0, t.write_1h > 0, t.write_unsplit > 0) {
            (true, false, false) => Some(Ttl::Five),
            (false, true, false) => Some(Ttl::Hour),
            _ => None,
        }
    }
}

fn requests(body: &str) -> Vec<Request> {
    let mut out: Vec<Request> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for r in body.lines().filter_map(stage_economics::record) {
        match at.get(&r.id) {
            Some(&i) => {
                let q = &mut out[i];
                q.model = r.model;
                q.tokens = r.tokens;
                q.end = r.at;
            }
            None => {
                at.insert(r.id, out.len());
                out.push(Request {
                    model: r.model,
                    tokens: r.tokens,
                    start: r.at,
                    end: r.at,
                    day: r.day,
                });
            }
        }
    }
    out
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — the request's classes at `at`: carried where it is
// alive at `at` and not at its recorded TTL, rewritten the other way round, else as recorded; every
// write lands in `at`'s own split
fn repriced(r: &Request, prev: Option<&Request>, gap: Option<i64>, at: Ttl) -> Tokens {
    let alive = |ttl: Ttl| gap.is_some_and(|g| g <= ttl.secs());
    let (mut read, mut write) = (r.tokens.cache_read, r.tokens.cache_write());
    if let (Some(rec), Some(p)) = (r.recorded(), prev) {
        if alive(at) && !alive(rec) {
            let carried = write.min(p.tokens.cache_read + p.tokens.cache_write());
            read += carried;
            write -= carried;
        } else if alive(rec) && !alive(at) {
            write += read;
            read = 0;
        }
    }
    let (write_5m, write_1h) = match at {
        Ttl::Five => (write, 0),
        Ttl::Hour => (0, write),
    };
    Tokens {
        input: r.tokens.input,
        output: r.tokens.output,
        cache_read: read,
        write_5m,
        write_1h,
        write_unsplit: 0,
    }
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — a row's evidence and its cost at each TTL, a cost
// none once any request in it reads `n/a`
#[derive(Clone, Copy)]
struct Tally {
    agents: usize,
    requests: usize,
    recorded: [bool; 2],
    cost: [Option<f64>; 2],
}

impl Tally {
    fn new() -> Tally {
        Tally {
            agents: 0,
            requests: 0,
            recorded: [false; 2],
            cost: [Some(0.0); 2],
        }
    }

    fn add(&mut self, o: &Tally) {
        self.agents += o.agents;
        self.requests += o.requests;
        for k in 0..2 {
            self.recorded[k] |= o.recorded[k];
            self.cost[k] = self.cost[k].zip(o.cost[k]).map(|(a, b)| a + b);
        }
    }

    fn recorded(&self) -> &'static str {
        match self.recorded {
            [true, true] => "mixed",
            [true, false] => Ttl::Five.name(),
            [false, true] => Ttl::Hour.name(),
            [false, false] => "-",
        }
    }

    fn single(&self) -> Option<Ttl> {
        match self.recorded {
            [true, false] => Some(Ttl::Five),
            [false, true] => Some(Ttl::Hour),
            _ => None,
        }
    }

    // spec: drift-kit/SPEC.md §The cache-TTL arm — the cheaper TTL, none where a cost is `n/a` or the
    // two are equal
    fn suggest(&self) -> Option<Ttl> {
        let [Some(five), Some(hour)] = self.cost else {
            return None;
        };
        match five.partial_cmp(&hour)? {
            std::cmp::Ordering::Less => Some(Ttl::Five),
            std::cmp::Ordering::Greater => Some(Ttl::Hour),
            std::cmp::Ordering::Equal => None,
        }
    }
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — one transcript priced, with its count of requests
// whose gap a missing timestamp leaves unmeasured
fn price(reqs: &[Request], prices: &Prices, today: &str) -> (Tally, usize) {
    let mut tally = Tally {
        agents: 1,
        requests: reqs.len(),
        ..Tally::new()
    };
    let mut untimed = 0;
    for (i, r) in reqs.iter().enumerate() {
        let prev = i.checked_sub(1).map(|j| &reqs[j]);
        let gap = prev.and_then(|p| Some(r.start? - p.end?));
        untimed += usize::from(prev.is_some() && gap.is_none());
        if let Some(rec) = r.recorded() {
            tally.recorded[TTLS.iter().position(|t| *t == rec).unwrap_or(0)] = true;
        }
        let day = r.day.as_deref().unwrap_or(today);
        for (k, at) in TTLS.into_iter().enumerate() {
            let cost = prices.cell(&r.model, repriced(r, prev, gap, at), day).cost;
            tally.cost[k] = tally.cost[k].zip(cost).map(|(a, b)| a + b);
        }
    }
    (tally, untimed)
}

fn knob(name: &str) -> Result<String, Fault> {
    crate::walk::knob_scalar(name).map_err(Fault::refused)
}

fn head(types: usize, agents: usize, requests: usize, days: u64) -> String {
    format!(
        "cache-ttl: {} type(s), {} agent transcript(s), {} request(s) of the last {}d\n",
        types, agents, requests, days
    )
}

fn row(name: &str, t: &Tally, declared: Option<Ttl>, incomplete: &mut Incomplete) -> String {
    let mut costs = Vec::new();
    for (k, at) in TTLS.into_iter().enumerate() {
        incomplete.note(&Cell {
            cost: t.cost[k],
            wt: None,
            bound: false,
        });
        let text = t.cost[k].map_or_else(|| "n/a".to_string(), |c| format!("{:.4}", c));
        costs.push(format!("{}={}", at.name(), text));
    }
    let suggest = t.suggest();
    let dearer = declared.is_some_and(|d| suggest.is_some_and(|s| s != d));
    format!(
        "{} agents={} requests={} recorded={} declared={} {} suggest={}{}\n",
        name,
        t.agents,
        t.requests,
        t.recorded(),
        declared.map_or("-", Ttl::name),
        costs.join(" "),
        suggest.map_or("-", Ttl::name),
        if dearer { " dearer" } else { "" }
    )
}

pub fn emit(_args: &[String]) -> Result<String, Fault> {
    let days: u64 = knob("DRIFT_KIT_CACHE_TTL_DAYS")?
        .parse()
        .map_err(|_| Fault::refused("DRIFT_KIT_CACHE_TTL_DAYS is not a non-negative integer"))?;
    let inputs = stage_economics::inputs()?;
    let prices = read_table(&table_path()?)?.as_deref().map(Prices::parse).unwrap_or_default();
    let agent_dir = knob("DRIFT_KIT_AGENT_DIR")?;
    let state_file = knob("DRIFT_KIT_STATE_FILE")?;
    let dir = sessions::sessions_dir(&inputs);
    if !std::path::Path::new(&dir).is_dir() {
        return Ok(format!("{}  no sessions dir {} — set DRIFT_KIT_SESSIONS_DIR\n", head(0, 0, 0, days), dir));
    }
    let mut declared: HashMap<String, Option<Ttl>> = HashMap::new();
    for d in definitions(agent_dir.trim_end_matches('/'))? {
        declared
            .entry(d.ty)
            .or_insert_with(|| experimental(&d.text, CACHE_TTL).and_then(|v| Ttl::parse(&v)));
    }
    let pass = stage_economics::stamp_pass(&state_file, "", "");
    let stamped: HashMap<&str, &str> = pass.stages().collect();
    let today = super::kpi::today_iso();
    let mut types: BTreeMap<String, (Tally, BTreeMap<String, Tally>)> = BTreeMap::new();
    let mut untimed = 0;
    for t in window(&inputs, days).into_iter().filter(|t| is_agent(t)) {
        let body = std::fs::read(&t).map_err(|e| Fault::input(format!("cannot read {}: {}", t, e)))?;
        let (tally, n) = price(&requests(&String::from_utf8_lossy(&body)), &prices, &today);
        untimed += n;
        let (total, stages) = types.entry(agent_type(&t)).or_insert_with(|| (Tally::new(), BTreeMap::new()));
        total.add(&tally);
        let key = sessions::key(&t);
        let stage = stamped.get(key.as_str()).filter(|_| sessions::find(&inputs, &key).as_deref() == Some(t.as_str()));
        if let Some(stage) = stage {
            stages.entry(stage.to_string()).or_insert_with(Tally::new).add(&tally);
        }
    }
    Ok(report(&types, &declared, untimed, days))
}

type Types = BTreeMap<String, (Tally, BTreeMap<String, Tally>)>;

fn report(types: &Types, declared: &HashMap<String, Option<Ttl>>, untimed: usize, days: u64) -> String {
    let (agents, reqs) = types.values().fold((0, 0), |(a, r), (t, _)| (a + t.agents, r + t.requests));
    let mut out = head(types.len(), agents, reqs, days);
    let mut incomplete = Incomplete::default();
    let mut overridden: Vec<(Ttl, Ttl, Vec<&str>)> = Vec::new();
    for (name, (total, stages)) in types {
        let decl = declared.get(name).copied().flatten();
        out.push_str(&row(name, total, decl, &mut incomplete));
        for (stage, t) in stages {
            out.push_str(&format!("  {}", row(&format!("{}/{}", name, stage), t, decl, &mut incomplete)));
        }
        if let (Some(rec), Some(d)) = (total.single(), decl) {
            if rec != d {
                match overridden.iter_mut().find(|(r, x, _)| *r == rec && *x == d) {
                    Some((_, _, names)) => names.push(name),
                    None => overridden.push((rec, d, vec![name])),
                }
            }
        }
    }
    for (rec, d, names) in &overridden {
        out.push_str(&format!("recorded {} where declared {}: {}\n", rec.name(), d.name(), names.join(", ")));
    }
    if untimed > 0 {
        out.push_str(&format!(
            "  {} request(s) untimed — it or the request before it carries no timestamp, so it is priced as recorded\n",
            untimed
        ));
    }
    out.push_str(&incomplete.caveat());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: &str, at: &str, read: u64, w5: u64, w1: u64) -> String {
        let ts = if at.is_empty() {
            String::new()
        } else {
            format!(",\"timestamp\":\"2026-12-01T{}Z\"", at)
        };
        format!(
            "{{\"type\":\"assistant\"{},\"message\":{{\"id\":\"{}\",\"model\":\"m\",\"usage\":{{\"input_tokens\":10,\"output_tokens\":20,\
             \"cache_read_input_tokens\":{},\"cache_creation_input_tokens\":{},\"cache_creation\":{{\"ephemeral_5m_input_tokens\":{},\
             \"ephemeral_1h_input_tokens\":{}}}}}}}}}",
            ts,
            id,
            read,
            w5 + w1,
            w5,
            w1
        )
    }

    fn prices() -> Prices {
        Prices::parse("m\t1\t2\t0.5\t3\t\t6\n")
    }

    fn costs(body: &str) -> [Option<f64>; 2] {
        price(&requests(body), &prices(), "2026-12-01").0.cost
    }

    #[test]
    fn a_request_alive_at_both_or_neither_prices_as_recorded() {
        let body = [line("a", "10:00:00", 0, 100, 0), line("b", "10:01:00", 100, 5, 0)].join("\n");
        let base = 10.0 + 40.0;
        let five = base + 100.0 * 3.0 + base + 100.0 * 0.5 + 5.0 * 3.0;
        let hour = base + 100.0 * 6.0 + base + 100.0 * 0.5 + 5.0 * 6.0;
        assert_eq!(costs(&body), [Some(five), Some(hour)]);
        let far = [line("a", "10:00:00", 0, 100, 0), line("b", "12:00:00", 0, 105, 0)].join("\n");
        let five = base + 100.0 * 3.0 + base + 105.0 * 3.0;
        let hour = base + 100.0 * 6.0 + base + 105.0 * 6.0;
        assert_eq!(costs(&far), [Some(five), Some(hour)]);
    }

    #[test]
    fn a_five_minute_request_after_a_longer_gap_carries_its_prefix_at_one_hour() {
        let body = [line("a", "10:00:00", 0, 100, 0), line("b", "10:10:00", 0, 120, 0)].join("\n");
        let base = 10.0 + 40.0;
        let five = base + 100.0 * 3.0 + base + 120.0 * 3.0;
        let hour = base + 100.0 * 6.0 + base + 100.0 * 0.5 + 20.0 * 6.0;
        assert_eq!(costs(&body), [Some(five), Some(hour)]);
    }

    #[test]
    fn a_one_hour_request_after_a_longer_gap_rewrites_its_read_at_five_minutes() {
        let body = [line("a", "10:00:00", 0, 0, 100), line("b", "10:10:00", 100, 0, 20)].join("\n");
        let base = 10.0 + 40.0;
        let five = base + 100.0 * 3.0 + base + 120.0 * 3.0;
        let hour = base + 100.0 * 6.0 + base + 100.0 * 0.5 + 20.0 * 6.0;
        assert_eq!(costs(&body), [Some(five), Some(hour)]);
    }

    #[test]
    fn a_first_or_untimed_request_has_no_gap_and_the_untimed_one_is_counted() {
        let reqs = requests(&[line("a", "", 0, 100, 0), line("b", "10:10:00", 0, 120, 0)].join("\n"));
        assert_eq!(repriced(&reqs[0], None, None, Ttl::Hour).write_1h, 100);
        let (t, untimed) = price(&reqs, &prices(), "2026-12-01");
        assert_eq!(untimed, 1);
        let base = 10.0 + 40.0;
        assert_eq!(t.cost[1], Some(base + 100.0 * 6.0 + base + 120.0 * 6.0));
    }

    #[test]
    fn a_mixed_write_records_no_ttl_and_prices_as_recorded() {
        let body = [line("a", "10:00:00", 0, 100, 0), line("b", "10:10:00", 0, 60, 60)].join("\n");
        let reqs = requests(&body);
        assert_eq!(reqs[1].recorded(), None);
        let base = 10.0 + 40.0;
        assert_eq!(costs(&body)[0], Some(base + 100.0 * 3.0 + base + 120.0 * 3.0));
    }

    #[test]
    fn a_repeated_id_keeps_its_first_start_and_last_end_and_usage() {
        let body = [line("a", "10:00:00", 0, 1, 0), line("a", "10:00:30", 0, 100, 0)].join("\n");
        let reqs = requests(&body);
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].end.zip(reqs[0].start).map(|(e, s)| e - s), Some(30));
        assert_eq!(reqs[0].tokens.write_5m, 100);
    }

    #[test]
    fn a_six_column_table_prices_every_one_hour_cost_n_a() {
        let reqs = requests(&line("a", "10:00:00", 0, 100, 0));
        let (t, _) = price(&reqs, &Prices::parse("m\t1\t2\t0.5\t3\n"), "2026-12-01");
        assert_eq!(t.cost, [Some(10.0 + 40.0 + 300.0), None]);
        assert_eq!(t.suggest(), None);
    }

    #[test]
    fn the_declared_ttl_reads_dearer_where_the_other_costs_less() {
        let t = Tally {
            agents: 1,
            requests: 1,
            recorded: [true, false],
            cost: [Some(2.0), Some(1.0)],
        };
        let mut inc = Incomplete::default();
        assert!(row("x", &t, Some(Ttl::Five), &mut inc).ends_with(" suggest=1h dearer\n"));
        assert!(row("x", &t, Some(Ttl::Hour), &mut inc).ends_with(" suggest=1h\n"));
    }
}
