// spec: drift-kit/SPEC.md §The cache-TTL arm — each dispatched agent type's spend re-priced at both
// prompt-cache TTLs from the row in force per model and request day, the cheaper one suggested and
// a declared TTL measuring dearer flagged
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run`: it spawns a consumer's fetch and its
// exit 1 on an all-unpriced report carries meaning beyond the `--emit-` collapse
use super::agent_tiers::{definitions, experimental, CACHE_TTL};
use super::context_census::{agent_type, is_agent};
use super::price_coverage::{fetch_page, page_timeout, parse_page, read_table, table_path, window};
use super::price_refresh::validate;
use super::stage_economics::{self, Cell, Incomplete, Prices, Tokens};
use crate::exit::{self, Fault};
use crate::walk::knob_refused as knob;
use crate::sessions;
use std::collections::{BTreeMap, HashMap};

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_CACHE_TTL_DAYS",
    "DRIFT_KIT_PRICE_TABLE",
    "DRIFT_KIT_STATE_FILE",
    "DRIFT_KIT_AGENT_DIR",
    "DRIFT_KIT_PRICE_PAGE_CMD",
    "DRIFT_KIT_PRICE_PARSE_CMD",
    "DRIFT_KIT_PRICE_PAGE_TIMEOUT",
];

const PAGE_CMD: &str = "DRIFT_KIT_PRICE_PAGE_CMD";
const PARSE_CMD: &str = "DRIFT_KIT_PRICE_PARSE_CMD";
const UNPRICED: i32 = 1;
type FetchCmds = (Vec<String>, Vec<String>);

pub fn run(args: &[String]) -> i32 {
    if let Some(a) = args.first() {
        eprintln!(
            "checkwright-gates: --cache-ttl: takes no argument (got: {})",
            a
        );
        return exit::USAGE;
    }
    match measure() {
        Ok(Outcome::Report(out, code)) => {
            print!("{}", out);
            code
        }
        Ok(Outcome::Failed(cause, help)) => {
            eprintln!("cache-ttl: price fetch failed: {}", cause);
            eprintln!("  help: {}", help);
            exit::TOOL
        }
        Err(e) => {
            eprintln!("checkwright-gates: --cache-ttl: {}", e);
            e.status()
        }
    }
}

enum Outcome {
    Report(String, i32),
    Failed(String, String),
}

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
// none once any request in it reads `n/a`, with the models of the requests it could not price in
// first-seen order
#[derive(Clone, Default)]
struct Tally {
    agents: usize,
    requests: usize,
    recorded: [bool; 2],
    cost: [Option<f64>; 2],
    unpriced: [Vec<String>; 2],
}

fn note(ids: &mut Vec<String>, id: &str) {
    if !ids.iter().any(|i| i == id) {
        ids.push(id.to_string());
    }
}

impl Tally {
    fn new() -> Tally {
        Tally {
            cost: [Some(0.0); 2],
            ..Tally::default()
        }
    }

    fn add(&mut self, o: &Tally) {
        self.agents += o.agents;
        self.requests += o.requests;
        for k in 0..2 {
            self.recorded[k] |= o.recorded[k];
            self.cost[k] = self.cost[k].zip(o.cost[k]).map(|(a, b)| a + b);
            for id in &o.unpriced[k] {
                note(&mut self.unpriced[k], id);
            }
        }
    }

    fn priced_none(&self) -> bool {
        self.requests > 0 && self.cost.iter().all(Option::is_none)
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
            if cost.is_none() {
                note(&mut tally.unpriced[k], &r.model);
            }
            tally.cost[k] = tally.cost[k].zip(cost).map(|(a, b)| a + b);
        }
    }
    (tally, untimed)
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
        // spec: drift-kit/SPEC.md §The cache-TTL arm — an `n/a` cost names its unpriced models,
        // comma-joined with no blank so the line keeps one blank-separated field per key
        let text = t.cost[k].map_or_else(|| format!("n/a({})", t.unpriced[k].join(",")), |c| format!("{:.4}", c));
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

// spec: drift-kit/SPEC.md §The cache-TTL arm — the two fetch knobs where both are set, the attempt's
// precondition
fn fetch_knobs() -> Result<Option<FetchCmds>, Fault> {
    let page = crate::walk::knob_array(PAGE_CMD).map_err(Fault::refused)?;
    let parse = crate::walk::knob_array(PARSE_CMD).map_err(Fault::refused)?;
    Ok((!page.is_empty() && !parse.is_empty()).then_some((page, parse)))
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — every transcript priced once, with its count of
// untimed requests
fn tally_all(read: &[(String, Vec<Request>)], prices: &Prices, today: &str) -> Vec<(Tally, usize)> {
    read.iter().map(|(_, reqs)| price(reqs, prices, today)).collect()
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — the models of every request unpriced at either TTL,
// in first-seen order
fn unpriced_models(tallied: &[(Tally, usize)]) -> Vec<String> {
    let mut ids = Vec::new();
    for (t, _) in tallied {
        for id in t.unpriced.iter().flatten() {
            note(&mut ids, id);
        }
    }
    ids
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — Missing prices are obtained first: the page fetched
// and parsed once, each candidate read as §The price-refresh arm reads one against a table dating no
// row, and an unpriced model's candidate pricing it on every day for this run alone
fn attempt(
    (page_cmd, parse_cmd): &FetchCmds,
    missing: &[String],
    prices: &mut Prices,
    secs: u64,
    today: &str,
) -> Result<Vec<String>, (String, &'static str)> {
    let page = fetch_page(page_cmd, secs).map_err(|m| (m, PAGE_CMD))?;
    let parsed = parse_page(parse_cmd, secs, &page).map_err(|m| (m, PARSE_CMD))?;
    let candidates = validate(&parsed, &Prices::default(), today).map_err(|r| (r.join("; "), PARSE_CMD))?;
    let mut fetched = Vec::new();
    for id in missing {
        if let Some(c) = candidates.iter().find(|c| c.model == id) {
            prices.supply(id, c.rate);
            fetched.push(id.clone());
        }
    }
    Ok(fetched)
}

fn measure() -> Result<Outcome, Fault> {
    let days: u64 = knob("DRIFT_KIT_CACHE_TTL_DAYS")?
        .parse()
        .map_err(|_| Fault::refused("DRIFT_KIT_CACHE_TTL_DAYS is not a non-negative integer"))?;
    let inputs = stage_economics::inputs()?;
    let table = table_path()?;
    let mut prices = read_table(&table)?.as_deref().map(Prices::parse).unwrap_or_default();
    let fetch = match fetch_knobs()? {
        Some(cmds) => Some((cmds, page_timeout()?)),
        None => None,
    };
    let agent_dir = knob("DRIFT_KIT_AGENT_DIR")?;
    let state_file = knob("DRIFT_KIT_STATE_FILE")?;
    let dir = sessions::sessions_dir(&inputs);
    if !std::path::Path::new(&dir).is_dir() {
        return Ok(Outcome::Report(
            format!("{}  no sessions dir {} — set DRIFT_KIT_SESSIONS_DIR\n", head(0, 0, 0, days), dir),
            0,
        ));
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
    let mut read: Vec<(String, Vec<Request>)> = Vec::new();
    for t in window(&inputs, days).into_iter().filter(|t| is_agent(t)) {
        let body = std::fs::read(&t).map_err(|e| Fault::input(format!("cannot read {}: {}", t, e)))?;
        let reqs = requests(&String::from_utf8_lossy(&body));
        read.push((t, reqs));
    }
    let mut out = String::new();
    let mut tallied = tally_all(&read, &prices, &today);
    let missing = unpriced_models(&tallied);
    if let (Some((cmds, secs)), false) = (&fetch, missing.is_empty()) {
        match attempt(cmds, &missing, &mut prices, *secs, &today) {
            Err((cause, knob)) => {
                let help = format!("fix {}, or price {} in {} by hand", knob, missing.join(", "), table);
                return Ok(Outcome::Failed(cause, help));
            }
            Ok(fetched) if !fetched.is_empty() => {
                out.push_str(&format!(
                    "fetched prices for {} — this run only; keep them with --price-refresh --write\n",
                    fetched.join(", ")
                ));
                tallied = tally_all(&read, &prices, &today);
            }
            Ok(_) => {}
        }
    }
    let mut types: Types = BTreeMap::new();
    let mut untimed = 0;
    for ((t, _), (tally, n)) in read.iter().zip(&tallied) {
        untimed += n;
        let (total, stages) = types.entry(agent_type(t)).or_insert_with(|| (Tally::new(), BTreeMap::new()));
        total.add(tally);
        let key = sessions::key(t);
        let stage = stamped.get(key.as_str()).filter(|_| sessions::find(&inputs, &key).as_deref() == Some(t.as_str()));
        if let Some(stage) = stage {
            stages.entry(stage.to_string()).or_insert_with(Tally::new).add(tally);
        }
    }
    let pricing = Pricing {
        table: &table,
        present: prices.present,
        fetch: fetch.is_some(),
    };
    let (body, code) = report(&types, &declared, untimed, days, &pricing);
    out.push_str(&body);
    Ok(Outcome::Report(out, code))
}

type Types = BTreeMap<String, (Tally, BTreeMap<String, Tally>)>;

// spec: drift-kit/SPEC.md §The cache-TTL arm — what the all-unpriced repair is chosen by
struct Pricing<'a> {
    table: &'a str,
    present: bool,
    fetch: bool,
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — Every row unpriced is a failure: the repair named by
// whether a table exists and whether the fetch knobs are set
fn repair(p: &Pricing, ids: &str) -> String {
    match (p.present, p.fetch) {
        (false, _) => format!("copy the kit's templates/price-table.tsv to {} and fill the rows for {}", p.table, ids),
        (true, true) => format!(
            "price {} in {} by hand, since the page lists none of them, or extend {} to list them",
            ids, p.table, PARSE_CMD
        ),
        (true, false) => format!(
            "price {} in {}, or set {} and {} to fetch them (drift-kit/SPEC.md §The price-refresh arm)",
            ids, p.table, PAGE_CMD, PARSE_CMD
        ),
    }
}

fn report(
    types: &Types,
    declared: &HashMap<String, Option<Ttl>>,
    untimed: usize,
    days: u64,
    pricing: &Pricing,
) -> (String, i32) {
    let (agents, reqs) = types.values().fold((0, 0), |(a, r), (t, _)| (a + t.agents, r + t.requests));
    let mut out = head(types.len(), agents, reqs, days);
    if !types.is_empty() && types.values().all(|(t, _)| t.priced_none()) {
        let mut ids = Vec::new();
        for id in types.values().flat_map(|(t, _)| t.unpriced.iter().flatten()) {
            note(&mut ids, id);
        }
        let ids = ids.join(", ");
        out.push_str(&format!("cache-ttl: no type priced — unpriced: {} in {}\n", ids, pricing.table));
        out.push_str(&format!("  help: {}\n", repair(pricing, &ids)));
        return (out, UNPRICED);
    }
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
    (out, 0)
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
        assert_eq!(t.unpriced, [Vec::<String>::new(), vec!["m".to_string()]]);
    }

    #[test]
    fn the_declared_ttl_reads_dearer_where_the_other_costs_less() {
        let t = Tally {
            agents: 1,
            requests: 1,
            recorded: [true, false],
            cost: [Some(2.0), Some(1.0)],
            ..Tally::default()
        };
        let mut inc = Incomplete::default();
        assert!(row("x", &t, Some(Ttl::Five), &mut inc).ends_with(" suggest=1h dearer\n"));
        assert!(row("x", &t, Some(Ttl::Hour), &mut inc).ends_with(" suggest=1h\n"));
    }

    // spec: drift-kit/SPEC.md §The cache-TTL arm — an `n/a` cost names each model it could not
    // price at that TTL, in first-seen order, comma-joined with no blank
    #[test]
    fn an_unpriced_cost_names_its_models() {
        let other = line("b", "10:01:00", 0, 5, 0).replace("\"model\":\"m\"", "\"model\":\"x\"");
        let third = line("c", "10:02:00", 0, 5, 0).replace("\"model\":\"m\"", "\"model\":\"y\"");
        let body = [line("a", "10:00:00", 0, 100, 0), other, third].join("\n");
        let (t, _) = price(&requests(&body), &prices(), "2026-12-01");
        assert_eq!(t.cost, [None, None]);
        let text = row("t", &t, None, &mut Incomplete::default());
        assert!(text.contains(" 5m=n/a(x,y) 1h=n/a(x,y) suggest=-"), "{}", text);
    }

    // spec: drift-kit/SPEC.md §The cache-TTL arm — Every row unpriced is a failure: exit 1 naming
    // the ids and the repair; one priced type or an empty population is a report
    #[test]
    fn every_type_unpriced_fails_and_one_priced_reports() {
        let unpriced = |id: &str| Tally {
            requests: 1,
            unpriced: [vec![id.to_string()], vec![id.to_string()]],
            ..Tally::default()
        };
        let pricing = Pricing {
            table: "t.tsv",
            present: true,
            fetch: false,
        };
        let mut types: Types = BTreeMap::new();
        types.insert("a".to_string(), (unpriced("x"), BTreeMap::new()));
        types.insert("b".to_string(), (unpriced("y"), BTreeMap::new()));
        let (out, code) = report(&types, &HashMap::new(), 0, 28, &pricing);
        assert_eq!(code, UNPRICED);
        assert!(out.contains("\ncache-ttl: no type priced — unpriced: x, y in t.tsv\n  help: price x, y in t.tsv, or set"), "{}", out);
        let absent = Pricing { present: false, ..pricing };
        assert!(report(&types, &HashMap::new(), 0, 28, &absent).0.contains("help: copy the kit's templates/price-table.tsv to t.tsv"));
        let mut priced = Tally::new();
        priced.requests = 1;
        types.insert("c".to_string(), (priced, BTreeMap::new()));
        assert_eq!(report(&types, &HashMap::new(), 0, 28, &pricing).1, 0);
        assert_eq!(report(&Types::new(), &HashMap::new(), 0, 28, &pricing).1, 0);
    }
}
