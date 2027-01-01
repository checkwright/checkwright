// spec: drift-kit/SPEC.md §The price-coverage arm — which running model ids the price table cannot
// price, and, where the consumer opts in, whether the pricing page's section moved since it was
// transcribed. Advisory: exit 0 on every reading, 2 on an operand or a configuration refusal, 3 on a tool error.
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` although its exit grammar is the
// `--emit-` collapse: its page half spawns a consumer's fetch, and that family is fence-safe.
use super::kpi::price_table_age::header_value;
use super::stage_economics::{usage_by_model, Prices, Rate, Tokens};
use crate::exit::{self, Fault};
use crate::proc;
use crate::programs::{self, Program};
use crate::walk;

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_PRICE_TABLE",
    "DRIFT_KIT_SESSIONS_DIR",
    "DRIFT_KIT_PRICE_COVERAGE_DAYS",
    "DRIFT_KIT_PRICE_PAGE_CMD",
    "DRIFT_KIT_PRICE_PAGE_SECTION",
    "DRIFT_KIT_PRICE_PAGE_TIMEOUT",
    "DRIFT_KIT_PRICE_PARSE_CMD",
];

pub fn run(args: &[String]) -> i32 {
    if let Some(a) = args.first() {
        eprintln!(
            "checkwright-gates: --price-coverage: takes no argument (got: {}) — usage: --price-coverage   (it takes no argument)",
            a
        );
        return exit::USAGE;
    }
    match report() {
        Ok(out) => {
            print!("{}", out);
            0
        }
        Err(e) => {
            eprintln!("checkwright-gates: --price-coverage: {}", e);
            e.status()
        }
    }
}

pub fn table_path() -> Result<String, Fault> {
    walk::knob_scalar("DRIFT_KIT_PRICE_TABLE").map_err(Fault::refused)
}

// spec: drift-kit/SPEC.md §The price-coverage arm — an absent table is `None`, never an error
pub fn read_table(path: &str) -> Result<Option<String>, Fault> {
    if !std::path::Path::new(path).exists() {
        return Ok(None);
    }
    std::fs::read(path)
        .map(|b| Some(String::from_utf8_lossy(&b).into_owned()))
        .map_err(|e| Fault::input(format!("cannot read the price table {}: {}", path, e)))
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the roster half's window: the sessions dir,
// whether it is one, the transcripts read and each id with usage among them
pub struct Window {
    pub days: u64,
    pub dir: String,
    pub is_dir: bool,
    pub transcripts: usize,
    pub left_out: Option<String>,
    pub ids: Vec<(String, Tokens)>,
}

pub fn read_window() -> Result<Window, Fault> {
    let days: u64 = walk::knob_scalar("DRIFT_KIT_PRICE_COVERAGE_DAYS")
        .map_err(Fault::refused)?
        .parse()
        .map_err(|_| Fault::refused("DRIFT_KIT_PRICE_COVERAGE_DAYS is not a non-negative integer"))?;
    let inputs = super::stage_economics::inputs()?;
    let dir = crate::sessions::sessions_dir(&inputs);
    let scan = window(&inputs, days);
    Ok(Window {
        days,
        is_dir: std::path::Path::new(&dir).is_dir(),
        dir,
        transcripts: scan.transcripts.len(),
        left_out: scan.left_out(),
        ids: used_ids(&scan.transcripts),
    })
}

// spec: drift-kit/SPEC.md §The price-coverage arm — each id the table cannot price today, with the
// class its row in force lacks where it has one, in first-seen order
pub fn unpriced(ids: &[(String, Tokens)], prices: Option<&Prices>, today: &str) -> Vec<(String, Option<&'static str>)> {
    ids.iter()
        .filter_map(|(id, t)| match prices.and_then(|p| p.in_force(id, today)) {
            None => Some((id.clone(), None)),
            Some(r) => unpriced_class(r, t).map(|c| (id.clone(), Some(c))),
        })
        .collect()
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the remedy a verdict ends with names the
// price-refresh arm where its parse knob is set
fn refresh_on() -> Result<bool, Fault> {
    Ok(!walk::knob_array("DRIFT_KIT_PRICE_PARSE_CMD").map_err(Fault::refused)?.is_empty())
}

const REFRESH_REMEDY: &str = " — run --price-refresh";

fn report() -> Result<String, Fault> {
    let table_path = table_path()?;
    let table = read_table(&table_path)?;
    let prices = table.as_deref().map(Prices::parse);
    let refresh = refresh_on()?;
    let w = read_window()?;
    let today = super::kpi::today_iso();
    let mut out = format!(
        "price-coverage: {} model id(s) with usage in {} transcript(s) of the last {}d\n",
        w.ids.len(),
        w.transcripts,
        w.days
    );
    if !w.is_dir {
        out.push_str(&format!("  no sessions dir {} — set DRIFT_KIT_SESSIONS_DIR\n", w.dir));
    } else {
        let unpriced: Vec<String> = unpriced(&w.ids, prices.as_ref(), &today)
            .into_iter()
            .map(|(id, class)| match class {
                None => id,
                Some(c) => format!("{} (no {} price)", id, c),
            })
            .collect();
        if unpriced.is_empty() {
            out.push_str("  all priced\n");
        } else if prices.is_none() {
            out.push_str(&format!(
                "  unpriced: {} — no price table ({})\n",
                unpriced.join(", "),
                table_path
            ));
        } else {
            out.push_str(&format!(
                "  unpriced: {} — no row in force today prices its usage in {}{}\n",
                unpriced.join(", "),
                table_path,
                if refresh { REFRESH_REMEDY } else { "" }
            ));
        }
    }
    out.extend(w.left_out.iter().map(|l| format!("  {}\n", l)));
    if let Some(rows) = prices.as_ref().map(|p| &p.malformed).filter(|m| !m.is_empty()) {
        let lines: Vec<String> = rows.iter().map(usize::to_string).collect();
        out.push_str(&format!(
            "  unpriced row(s): line {} of {} — short of four numeric prices, an effective_from \
             that is not an ISO day, or a cache_write_1h cell that is no price\n",
            lines.join(", "),
            table_path
        ));
    }
    out.push_str(&format!("price-page: {}\n", page(table.as_deref().unwrap_or(""), refresh)?));
    Ok(out)
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the shared two-tier population narrowed by
// modification time, `0` reading every transcript
pub fn window(inputs: &crate::sessions::Inputs, days: u64) -> crate::sessions::Scan {
    let cutoff = std::time::SystemTime::now()
        .checked_sub(std::time::Duration::from_secs(days.saturating_mul(86_400)));
    let mut scan = crate::sessions::every_transcript(inputs);
    scan.retain(|f| {
        days == 0
            || std::fs::metadata(f)
                .and_then(|m| m.modified())
                .is_ok_and(|when| cutoff.map_or(true, |c| when >= c))
    });
    scan
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the meter's own reader, summed per id across
// the window; an id counts only where its six summed counts are not all zero, in first-seen order
fn used_ids(transcripts: &[String]) -> Vec<(String, Tokens)> {
    let mut order: Vec<String> = Vec::new();
    let mut sums: std::collections::HashMap<String, Tokens> = std::collections::HashMap::new();
    for f in transcripts {
        let Ok(b) = std::fs::read(f) else { continue };
        for (model, t) in usage_by_model(&String::from_utf8_lossy(&b)) {
            sums.entry(model.clone())
                .or_insert_with(|| {
                    order.push(model.clone());
                    Tokens::default()
                })
                .add(t);
        }
    }
    order
        .into_iter()
        .filter(|m| sums[m] != Tokens::default())
        .map(|m| {
            let t = sums[&m];
            (m, t)
        })
        .collect()
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the class a row in force lacks for the usage
// it would price; column 5 is mandatory, so only the 1-hour write can be absent, and an unsplit
// write needs it too
fn unpriced_class(r: &Rate, t: &Tokens) -> Option<&'static str> {
    (r.write_1h.is_none() && t.write_1h + t.write_unsplit > 0).then_some("1h-write")
}

pub fn page_timeout() -> Result<u64, Fault> {
    walk::knob_secs("DRIFT_KIT_PRICE_PAGE_TIMEOUT")
}

// spec: drift-kit/SPEC.md §The price-coverage arm — a consumer command knob's program and arguments,
// the one build every drift-kit arm spawning a consumer's command takes
pub fn consumer_argv<'a>(knob: &'static str, cmd: &'a [String]) -> (Program, Vec<&'a str>) {
    (Program::consumer(knob, cmd[0].as_str()), cmd[1..].iter().map(String::as_str).collect())
}

// spec: drift-kit/SPEC.md §The price-coverage arm — a spawn error read as its cause, the clause
// before the error's own help
pub fn spawn_cause(e: &str) -> &str {
    e.split(" — ").next().unwrap_or(e)
}

// spec: drift-kit/SPEC.md §The price-coverage arm — one bounded consumer command knob's run: its
// stdout, or the status a failed run reads as (`exit <n>`, `timed out after <n>s`, the spawn error)
pub fn spawn_knob(knob: &'static str, cmd: &[String], secs: u64, input: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let (program, rest) = consumer_argv(knob, cmd);
    let done = match input {
        Some(bytes) => proc::run_bounded_capture_input(&program, &rest, secs, bytes),
        None => proc::run_bounded_capture(&program, &rest, secs, &[], None),
    };
    match done {
        Err(e) => Err(spawn_cause(&e).to_string()),
        Ok(None) => Err(format!("timed out after {}s", secs)),
        Ok(Some((code, _))) if code != 0 => Err(format!("exit {}", code)),
        Ok(Some((_, bytes))) => Ok(bytes),
    }
}

// spec: drift-kit/SPEC.md §The price-refresh arm — the fetch half of a fetch-and-parse, the failure
// naming its stage: the page command's stdout
pub fn fetch_page(cmd: &[String], secs: u64) -> Result<Vec<u8>, String> {
    spawn_knob("DRIFT_KIT_PRICE_PAGE_CMD", cmd, secs, None).map_err(|s| format!("the page fetch failed: {}", s))
}

// spec: drift-kit/SPEC.md §The price-refresh arm — the parse half: the page on the parser's stdin,
// the failure naming its stage
pub fn parse_page(cmd: &[String], secs: u64, page: &[u8]) -> Result<String, String> {
    spawn_knob("DRIFT_KIT_PRICE_PARSE_CMD", cmd, secs, Some(page))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|s| format!("the parser failed: {}", s))
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the page half's one verdict, `off` where the
// command knob is empty; this arm reads the stored hash and never writes it
fn page(table: &str, refresh: bool) -> Result<String, Fault> {
    let cmd = walk::knob_array("DRIFT_KIT_PRICE_PAGE_CMD").map_err(Fault::refused)?;
    if cmd.is_empty() {
        return Ok("off".to_string());
    }
    let heading = walk::knob_scalar("DRIFT_KIT_PRICE_PAGE_SECTION").map_err(Fault::refused)?;
    if heading.is_empty() {
        return Ok("n/a (no section heading configured)".to_string());
    }
    let secs = page_timeout()?;
    let body = match spawn_knob("DRIFT_KIT_PRICE_PAGE_CMD", &cmd, secs, None) {
        Err(status) => return Ok(format!("n/a (fetch failed: {})", status)),
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
    };
    let Some(section) = section(&body, &heading) else {
        return Ok("n/a (section heading not found)".to_string());
    };
    let hash = hash_object(section.as_bytes())?;
    let as_of = header_value(table, "priced-as-of").unwrap_or_else(|| "?".to_string());
    let remedy = |hand: String| if refresh { REFRESH_REMEDY.to_string() } else { hand };
    Ok(match header_value(table, "price-page-hash") {
        None => format!(
            "n/a (no price-page-hash: header){}",
            remedy(format!(" — record: # price-page-hash: {}", hash))
        ),
        Some(stored) if stored == hash => format!("unchanged since priced-as-of {}", as_of),
        Some(_) => format!(
            "CHANGED since priced-as-of {}{}",
            as_of,
            remedy(format!(" — re-verify the rows, then record: # price-page-hash: {}", hash))
        ),
    })
}

fn level(line: &str) -> usize {
    line.bytes().take_while(|b| *b == b'#').count()
}

// spec: drift-kit/SPEC.md §The price-coverage arm — the section: the first line equal to the
// heading, up to the line before the next heading with as many or fewer `#`; CRLF reads as LF
pub fn section(page: &str, heading: &str) -> Option<String> {
    let lines: Vec<&str> = page.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let start = lines.iter().position(|l| *l == heading)?;
    let top = level(heading);
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate().skip(start) {
        let n = level(l);
        if i > start && n > 0 && n <= top.max(1) && l[n..].starts_with([' ', '\t']) {
            break;
        }
        if i + 1 == lines.len() && l.is_empty() {
            break;
        }
        out.push_str(l);
        out.push('\n');
    }
    Some(out)
}

pub fn hash_object(bytes: &[u8]) -> Result<String, Fault> {
    let done = proc::run_with_stdin(&programs::GIT, &["hash-object", "--stdin"], bytes).map_err(Fault::tool)?;
    done.stdout()
        .map(|o| String::from_utf8_lossy(o).trim().to_string())
        .filter(|h| !h.is_empty())
        .ok_or_else(|| Fault::tool("git hash-object --stdin failed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §The price-coverage arm — the section runs to the next heading of the
    // same or a higher level, a deeper one staying inside, and CRLF hashes as LF
    #[test]
    fn the_section_stops_at_the_next_heading_of_its_level_or_higher() {
        let page = "# Top\n## Model pricing\n| m | 1 |\n### Detail\nx\n## Other\ny\n";
        assert_eq!(
            section(page, "## Model pricing").as_deref(),
            Some("## Model pricing\n| m | 1 |\n### Detail\nx\n")
        );
        let crlf = page.replace('\n', "\r\n");
        assert_eq!(section(&crlf, "## Model pricing"), section(page, "## Model pricing"));
        let last = "## Model pricing\n| m | 1 |\n# Next\n";
        assert_eq!(section(last, "## Model pricing").as_deref(), Some("## Model pricing\n| m | 1 |\n"));
        assert_eq!(section(page, "## Absent"), None);
        assert_eq!(
            section("## Model pricing\n#hashtag\n", "## Model pricing").as_deref(),
            Some("## Model pricing\n#hashtag\n"),
            "a `#` run with no space after it is no heading"
        );
    }

    // spec: drift-kit/SPEC.md §The price-coverage arm — an id counts only where its summed counts
    // are not all zero, in first-seen order across the window
    #[test]
    fn a_zero_usage_id_is_never_counted() {
        let dir = crate::scratch::temp(format!("price-coverage-test.{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let line = |id: &str, model: &str, n: u64| {
            format!(
                "{{\"type\":\"assistant\",\"message\":{{\"id\":\"{}\",\"model\":\"{}\",\
                 \"usage\":{{\"input_tokens\":{}}}}}}}\n",
                id, model, n
            )
        };
        let a = dir.join("a.jsonl");
        let b = dir.join("b.jsonl");
        std::fs::write(&a, format!("{}{}", line("1", "beta", 1), line("2", "<synthetic>", 0))).expect("a");
        std::fs::write(&b, format!("{}{}", line("3", "alpha", 2), line("4", "beta", 1))).expect("b");
        let ids: Vec<String> = used_ids(&[a.display().to_string(), b.display().to_string()])
            .into_iter()
            .map(|(m, _)| m)
            .collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(ids, vec!["beta".to_string(), "alpha".to_string()]);
    }

    // spec: drift-kit/SPEC.md §The price-coverage arm — a row in force with no column 7 leaves a
    // 1-hour or an unsplit write unpriced; a 5-minute write it prices
    #[test]
    fn a_six_column_row_lacks_the_1h_write_class() {
        let six = Rate {
            base: [1.0; 4],
            write_1h: None,
        };
        let seven = Rate {
            write_1h: Some(1.0),
            ..six
        };
        let t = |five, hour, unsplit| Tokens {
            input: 1,
            write_5m: five,
            write_1h: hour,
            write_unsplit: unsplit,
            ..Tokens::default()
        };
        assert_eq!(unpriced_class(&six, &t(1, 0, 0)), None);
        assert_eq!(unpriced_class(&six, &t(0, 1, 0)), Some("1h-write"));
        assert_eq!(unpriced_class(&six, &t(0, 0, 1)), Some("1h-write"));
        assert_eq!(unpriced_class(&seven, &t(1, 1, 1)), None);
    }
}
