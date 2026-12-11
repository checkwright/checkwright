// spec: drift-kit/SPEC.md §The price-refresh arm — the consumer's parser turns the fetched page
// into candidate rows; the arm validates them with the meter's own row reader and appends each
// rostered one that changes a price, dated, never editing a row the table already holds.
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run`: it spawns a consumer's fetch and parser
use super::price_coverage::{
    hash_object, page_timeout, read_table, read_window, section, spawn_knob, table_path, unpriced,
};
use super::stage_economics::{read_row, Prices, Rate, Row};
use crate::exit::{self, Fault};
use crate::walk;
use std::collections::{HashMap, HashSet};

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_PRICE_TABLE",
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_PRICE_COVERAGE_DAYS",
    "DRIFT_KIT_PRICE_PAGE_CMD",
    "DRIFT_KIT_PRICE_PAGE_SECTION",
    "DRIFT_KIT_PRICE_PAGE_TIMEOUT",
    "DRIFT_KIT_PRICE_PARSE_CMD",
];

const REFUSED: i32 = 1;

pub fn run(args: &[String]) -> i32 {
    let mut write = false;
    for a in args {
        if a == "--write" && !write {
            write = true;
        } else {
            eprintln!(
                "checkwright-gates: --price-refresh: unexpected operand '{}' — usage: --price-refresh [--write]",
                a
            );
            return exit::USAGE;
        }
    }
    match refresh(write) {
        Ok((out, code)) => {
            print!("{}", out);
            code
        }
        Err(e) => {
            eprintln!("checkwright-gates: --price-refresh: {}", e);
            e.status()
        }
    }
}

fn command(knob: &str) -> Result<Vec<String>, Fault> {
    let cmd = walk::knob_array(knob).map_err(Fault::refused)?;
    if cmd.is_empty() {
        return Err(Fault::refused(format!("{} is empty — the arm is off until it is set", knob)));
    }
    Ok(cmd)
}

fn refresh(write: bool) -> Result<(String, i32), Fault> {
    let page_cmd = command("DRIFT_KIT_PRICE_PAGE_CMD")?;
    let parse_cmd = command("DRIFT_KIT_PRICE_PARSE_CMD")?;
    let secs = page_timeout()?;
    let heading = walk::knob_scalar("DRIFT_KIT_PRICE_PAGE_SECTION").map_err(Fault::refused)?;
    let table_path = table_path()?;
    let window = read_window()?;

    let page = spawn_knob("DRIFT_KIT_PRICE_PAGE_CMD", &page_cmd, secs, None)
        .map_err(|s| Fault::tool(format!("the page fetch failed: {}", s)))?;
    let hash = page_hash(&String::from_utf8_lossy(&page), &heading)?;
    let parsed = spawn_knob("DRIFT_KIT_PRICE_PARSE_CMD", &parse_cmd, secs, Some(&page))
        .map_err(|s| Fault::tool(format!("the parser failed: {}", s)))?;
    let parsed = String::from_utf8_lossy(&parsed).into_owned();
    let table = read_table(&table_path)?.ok_or_else(|| {
        Fault::input(format!("no price table at {} — the arm refreshes a table and never creates one", table_path))
    })?;
    let prices = Prices::parse(&table);
    let today = super::kpi::today_iso();

    let mut out = String::new();
    let candidates = match validate(&parsed, &prices, &today) {
        Ok(c) => c,
        Err(refusals) => {
            for r in &refusals {
                out.push_str(&format!("refused: {}\n", r));
            }
            out.push_str(&format!(
                "price-refresh: {} candidate line(s) refused — nothing written\n",
                refusals.len()
            ));
            return Ok((out, REFUSED));
        }
    };
    let missing = uncovered(&candidates, &prices, &today);
    if !missing.is_empty() {
        for id in &missing {
            out.push_str(&format!("refused: no candidate line for {}, which the table prices in force today\n", id));
        }
        out.push_str(&format!(
            "price-refresh: {} priced id(s) without a candidate line — nothing written\n",
            missing.len()
        ));
        return Ok((out, REFUSED));
    }
    let rostered: HashSet<String> = unpriced(&window.ids, Some(&prices), &today).into_iter().map(|(id, _)| id).collect();
    let (mut appended, mut unchanged, mut skipped) = (Vec::new(), 0usize, 0usize);
    for c in &candidates {
        if !(prices.holds(c.model) || rostered.contains(c.model)) {
            skipped += 1;
        } else if prices.in_force(c.model, &today) == Some(&c.rate) {
            unchanged += 1;
        } else {
            appended.push(row_text(c.text, &today));
        }
    }
    for r in &appended {
        out.push_str(&format!("+ {}\n", r));
    }
    if skipped > 0 {
        out.push_str(&format!("skipped: {} id(s) not in the table or the window\n", skipped));
    }
    let tally = format!("price-refresh: {} appended, {} unchanged, {} skipped", appended.len(), unchanged, skipped);
    if !write {
        out.push_str(&format!("{} — dry run, nothing written\n", tally));
        return Ok((out, 0));
    }
    let body = refreshed(&table, &appended, &today, &hash);
    if body != table {
        crate::install::rewrite_atomically(std::path::Path::new(&table_path), body.as_bytes()).map_err(Fault::tool)?;
    }
    out.push_str(&format!("{} — {} priced-as-of {}\n", tally, table_path, today));
    Ok((out, 0))
}

// spec: drift-kit/SPEC.md §The price-refresh arm — the hash the page half computes; a run that
// cannot compute it writes nothing, so a dry run fails where `--write` would
fn page_hash(page: &str, heading: &str) -> Result<String, Fault> {
    if heading.is_empty() {
        return Err(Fault::tool(
            "cannot compute the page hash: DRIFT_KIT_PRICE_PAGE_SECTION is empty".to_string(),
        ));
    }
    let s = section(page, heading).ok_or_else(|| {
        Fault::tool(format!(
            "cannot compute the page hash: the page has no line '{}' (DRIFT_KIT_PRICE_PAGE_SECTION)",
            heading
        ))
    })?;
    hash_object(s.as_bytes())
}

struct Candidate<'a> {
    text: &'a str,
    model: &'a str,
    rate: Rate,
}

// spec: drift-kit/SPEC.md §The price-refresh arm — Validation: every refused line, each with its
// 1-based line number, or the candidates when none is refused
fn validate<'a>(parsed: &'a str, prices: &Prices, today: &str) -> Result<Vec<Candidate<'a>>, Vec<String>> {
    let (mut kept, mut refusals) = (Vec::new(), Vec::new());
    let mut first: HashMap<&str, usize> = HashMap::new();
    for (i, line) in parsed.lines().enumerate() {
        let n = i + 1;
        let (model, from, rate) = match read_row(line) {
            Row::Skipped => continue,
            Row::Malformed => {
                refusals.push(format!("line {} prices nothing in the row grammar: {}", n, line));
                continue;
            }
            Row::Priced { model, from, rate } => (model, from, rate),
        };
        if let Some(m) = first.get(model) {
            refusals.push(format!("line {} is a second row for {}, after line {}: {}", n, model, m, line));
            continue;
        }
        first.insert(model, n);
        let date = from.unwrap_or(today);
        if let Some(latest) = prices.latest_dated(model).filter(|l| date < *l) {
            refusals.push(format!(
                "line {} dates {} at {}, before the table's latest dated row for it, {}: {}",
                n, model, date, latest, line
            ));
            continue;
        }
        kept.push(Candidate { text: line, model, rate });
    }
    if refusals.is_empty() {
        Ok(kept)
    } else {
        Err(refusals)
    }
}

// spec: drift-kit/SPEC.md §The price-refresh arm — Validation: every id the table prices in force
// today that no candidate line names, sorted, since the headers certify each one re-verified
fn uncovered(candidates: &[Candidate], prices: &Prices, today: &str) -> Vec<String> {
    let named: HashSet<&str> = candidates.iter().map(|c| c.model).collect();
    let mut out: Vec<String> = prices
        .models()
        .filter(|m| !named.contains(m) && prices.in_force(m, today).is_some())
        .map(str::to_string)
        .collect();
    out.sort();
    out
}

// spec: drift-kit/SPEC.md §The price-refresh arm — the appended row: its own cells, its
// `effective_from` today where the parser left it empty, column 7 only where it carries a price
fn row_text(line: &str, today: &str) -> String {
    let f: Vec<&str> = line.split('\t').map(str::trim).collect();
    let cell = |i: usize| f.get(i).copied().unwrap_or("");
    let from = Some(cell(5)).filter(|d| !d.is_empty()).unwrap_or(today);
    let mut cells = vec![cell(0), cell(1), cell(2), cell(3), cell(4), from];
    if !cell(6).is_empty() {
        cells.push(cell(6));
    }
    cells.join("\t")
}

// spec: drift-kit/SPEC.md §The price-refresh arm — The headers: each rewritten in place or inserted
// after the leading comment block, then the rows appended at the table's end; each line keeps its
// own terminator, a new line takes the table's first, and the final-newline state stands
fn refreshed(table: &str, appended: &[String], today: &str, hash: &str) -> String {
    let mut lines: Vec<(String, &str)> = table
        .split_inclusive('\n')
        .map(|l| match l.strip_suffix("\r\n").map(|b| (b, "\r\n")).or_else(|| l.strip_suffix('\n').map(|b| (b, "\n"))) {
            Some((body, end)) => (body.to_string(), end),
            None => (l.to_string(), ""),
        })
        .collect();
    let eol = lines.iter().map(|(_, end)| *end).find(|end| !end.is_empty()).unwrap_or("\n");
    let final_newline = lines.last().map_or(true, |(_, end)| !end.is_empty());
    let mut at = lines.iter().position(|(l, _)| !l.starts_with('#')).unwrap_or(lines.len());
    for (field, value) in [("priced-as-of", today), ("price-page-hash", hash)] {
        if !set_header(lines.iter_mut().map(|(l, _)| l), field, value) {
            lines.insert(at, (format!("# {}: {}", field, value), eol));
            at += 1;
        }
    }
    lines.extend(appended.iter().map(|r| (r.clone(), eol)));
    let last = lines.len().saturating_sub(1);
    for (i, (_, end)) in lines.iter_mut().enumerate() {
        if end.is_empty() && (i < last || final_newline) {
            *end = eol;
        } else if i == last && !final_newline {
            *end = "";
        }
    }
    lines.iter().map(|(l, end)| format!("{}{}", l, end)).collect()
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the first header line as the dating headers are
// read, its value token replaced and the rest of the line kept
fn set_header<'a>(lines: impl IntoIterator<Item = &'a mut String>, field: &str, value: &str) -> bool {
    let want = format!("{}:", field);
    for line in lines {
        let Some(rest) = line.strip_prefix('#') else { continue };
        let body = rest.trim_start_matches([' ', '\t']);
        let Some(v) = body.strip_prefix(&want) else { continue };
        let start = line.len() - v.len();
        let lead = v.len() - v.trim_start_matches([' ', '\t']).len();
        let token = &v[lead..];
        let end = start + lead + token.find([' ', '\t']).unwrap_or(token.len());
        let sep = if lead == 0 { " " } else { "" };
        *line = format!("{}{}{}{}", &line[..start + lead], sep, value, &line[end..]);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "# head\n# priced-as-of: 2026-01-01 — note\nm-a\t1\t1\t1\t1\t\t2\nm-b\t1\t1\t1\t1\t2026-03-01\n";

    fn refusals(parsed: &str) -> Vec<String> {
        validate(parsed, &Prices::parse(TABLE), "2026-06-01").err().unwrap_or_default()
    }

    // spec: drift-kit/SPEC.md §The price-refresh arm — Validation: a malformed line, a second line
    // for one id and a date before the id's latest dated row are each refused by its line number;
    // blank and `#` lines are skipped
    #[test]
    fn each_refusal_class_names_its_line() {
        assert!(refusals("# c\n\nm-a\t1\t1\t1\t1\n").is_empty());
        let r = refusals("m-a\t1\t1\t1\nm-b\t1\t1\t1\t1\nm-b\t2\t2\t2\t2\nm-b\t1\t1\t1\t1\t2026-02-01\n");
        assert_eq!(r.len(), 3, "{:?}", r);
        assert!(r[0].starts_with("line 1 prices nothing"), "{}", r[0]);
        assert!(r[1].starts_with("line 3 is a second row for m-b, after line 2"), "{}", r[1]);
        assert!(r[2].starts_with("line 4 is a second row"), "{}", r[2]);
        let dated = refusals("m-b\t1\t1\t1\t1\t2026-02-01\n");
        assert!(dated[0].starts_with("line 1 dates m-b at 2026-02-01, before the table's latest dated row for it, 2026-03-01"));
        assert!(refusals("m-b\t1\t1\t1\t1\t2026-03-01\n").is_empty(), "a date equal to the latest is no refusal");
    }

    // spec: drift-kit/SPEC.md §The price-refresh arm — The append: the parser's date kept, today's
    // where it left none, column 7 only where it carries a price
    #[test]
    fn the_appended_row_is_dated() {
        assert_eq!(row_text("m\t1\t2\t3\t4", "2026-06-01"), "m\t1\t2\t3\t4\t2026-06-01");
        assert_eq!(row_text("m\t1\t2\t3\t4\t\t5", "2026-06-01"), "m\t1\t2\t3\t4\t2026-06-01\t5");
        assert_eq!(row_text("m\t1\t2\t3\t4\t2026-05-01\t5", "2026-06-01"), "m\t1\t2\t3\t4\t2026-05-01\t5");
    }

    // spec: drift-kit/SPEC.md §The price-refresh arm — The headers: a present header's value token is
    // replaced in place, the rest of its line kept; an absent one lands after the leading comment block
    #[test]
    fn the_headers_are_set_in_place_or_inserted() {
        let body = refreshed(TABLE, &["m-c\t1\t1\t1\t1\t2026-06-01".to_string()], "2026-06-01", "abc");
        assert_eq!(
            body,
            "# head\n# priced-as-of: 2026-06-01 — note\n# price-page-hash: abc\nm-a\t1\t1\t1\t1\t\t2\n\
             m-b\t1\t1\t1\t1\t2026-03-01\nm-c\t1\t1\t1\t1\t2026-06-01\n"
        );
        let again = refreshed(&body, &[], "2026-06-01", "abc");
        assert_eq!(again, body, "a refresh changing nothing leaves the table byte-identical");
        let mut bare = vec!["# priced-as-of:".to_string()];
        assert!(set_header(&mut bare, "priced-as-of", "2026-06-01"));
        assert_eq!(bare[0], "# priced-as-of: 2026-06-01");
    }

    // spec: drift-kit/SPEC.md §The price-refresh arm — The headers: each line keeps its terminator and
    // the table its final-newline state; an inserted header and an appended row take the table's
    #[test]
    fn the_rebuild_keeps_the_table_terminators() {
        let crlf = TABLE.replace('\n', "\r\n");
        let once = refreshed(&crlf, &["m-c\t1\t1\t1\t1\t2026-06-01".to_string()], "2026-06-01", "abc");
        assert!(!once.replace("\r\n", "").contains('\n'), "a bare LF in a CRLF table: {:?}", once);
        assert_eq!(once.matches("\r\n").count(), 6, "{:?}", once);
        assert_eq!(refreshed(&once, &[], "2026-06-01", "abc"), once, "a CRLF refresh changing nothing is byte-identical");
        let open = TABLE.trim_end_matches('\n');
        let set = refreshed(open, &[], "2026-06-01", "abc");
        assert!(!set.ends_with('\n') && set.ends_with("2026-03-01"), "{:?}", set);
        assert_eq!(refreshed(&set, &[], "2026-06-01", "abc"), set, "a table without a final newline keeps none");
        let grown = refreshed(&set, &["m-c\t1\t1\t1\t1\t2026-06-01".to_string()], "2026-06-01", "abc");
        assert!(grown.ends_with("2026-03-01\nm-c\t1\t1\t1\t1\t2026-06-01"), "{:?}", grown);
        assert_eq!(refreshed("", &[], "2026-06-01", "abc"), "# priced-as-of: 2026-06-01\n# price-page-hash: abc\n");
    }

    // spec: drift-kit/SPEC.md §The price-refresh arm — Validation: a run whose candidates leave an id
    // the table prices in force today unnamed refuses it; an id only dated after today needs none
    #[test]
    fn every_id_priced_in_force_needs_a_candidate() {
        let prices = Prices::parse(&format!("{}m-later\t1\t1\t1\t1\t2027-01-01\n", TABLE));
        let read = |parsed: &str| uncovered(&validate(parsed, &prices, "2026-06-01").ok().unwrap(), &prices, "2026-06-01");
        assert_eq!(read(""), ["m-a", "m-b"]);
        assert_eq!(read("m-b\t1\t1\t1\t1\n"), ["m-a"]);
        assert!(read("m-a\t1\t1\t1\t1\nm-b\t1\t1\t1\t1\n").is_empty());
    }
}
