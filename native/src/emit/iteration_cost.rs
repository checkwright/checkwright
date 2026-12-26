// spec: drift-kit/SPEC.md §The iteration-cost arm — each closed iteration's spend split into fixed
// and per-unit cost, joined on the queue-flow windows, with the break-even unit count the mean implies.
// Advisory, so every unmeasurable input is an `n/a (<reason>)` line and exit 0.
use super::queue_flow::{self, Open, Window};
pub use super::stage_economics::LogRow;
use super::stage_economics::{parse_row, Tokens};
use crate::exit::Fault;

pub const KNOBS: &[&str] = &[
    "DRIFT_KIT_STATE_FILE",
    "DRIFT_KIT_QUEUE_FILE",
    "DRIFT_KIT_DEFERRED_SECTION",
    "DRIFT_KIT_ICEBOX_SECTION",
    "DRIFT_KIT_STAGE_ECONOMICS_LOG",
    "DRIFT_KIT_FANOUT_SUFFIX",
    "DRIFT_KIT_UNIT_STAGES",
];

pub const USAGE: &str =
    "usage: --emit iteration-cost [<n>]   (<n> a positive integer, the trailing windows; default 5)";

const BOUND: &str = "≥";

// spec: drift-kit/SPEC.md §The iteration-cost arm — a sum over priced cells; one `n/a` cell spoils it
// and one `≥` cell makes it a lower bound
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Sum {
    usd: f64,
    bound: bool,
    na: bool,
}

impl Sum {
    // spec: drift-kit/SPEC.md §The stage-economics meter — a cell whose counts are all zero prices
    // zero at any rate, so a row logged `n/a` before that rule adds nothing rather than spoiling its sum
    fn add(&mut self, r: &LogRow) {
        if r.tokens == Tokens::default() {
            return;
        }
        match r.priced() {
            Some((c, b)) => {
                self.usd += c;
                self.bound |= b;
            }
            None => self.na = true,
        }
    }

    // spec: drift-kit/SPEC.md §The iteration-cost arm — the whole cents the cell prints, read back off
    // its text so the break-even never disagrees with the figure beside it
    fn cents(&self) -> u64 {
        format!("{:.2}", self.usd).replace('.', "").parse().unwrap_or(0)
    }

    fn cell(&self) -> String {
        if self.na {
            "n/a".to_string()
        } else {
            format!("{}{:.2}", if self.bound { BOUND } else { "" }, self.usd)
        }
    }
}

// spec: drift-kit/SPEC.md §The iteration-cost arm — one window's row and, where it prices, its
// fixed and per-unit figures for the mean and the fixed cost's share of its spend; `na` marks one
// an `n/a` cell alone kept from pricing
struct Priced {
    line: String,
    figures: Option<(Sum, Sum)>,
    share: Option<f64>,
    na: bool,
}

// spec: drift-kit/SPEC.md §The iteration-cost arm — a row joins the window carrying its iteration name
// whose span holds its date, the later one where two such spans share the day; the open iteration
// is later than every window, so a row it dates from its first day joins none
fn owner(windows: &[Window], open: Option<&Open>, r: &LogRow) -> Option<usize> {
    if open.is_some_and(|o| o.label == r.iteration && o.from <= r.date) {
        return None;
    }
    windows.iter().rposition(|w| w.label == r.iteration && w.from <= r.date && r.date <= w.to)
}

fn window_row(w: &Window, rows: Vec<&LogRow>, unit_stages: &[&str], suffix: &str) -> Priced {
    let units = w.drained.max(0);
    if rows.is_empty() {
        return Priced {
            line: format!("{} fixed n/a unit n/a units {} per-unit n/a", w.label, units),
            figures: None,
            share: None,
            na: false,
        };
    }
    let (mut fixed, mut unit) = (Sum::default(), Sum::default());
    for r in rows {
        let stage = r.stage.strip_suffix(suffix).unwrap_or(&r.stage);
        if unit_stages.contains(&stage) {
            unit.add(r);
        } else {
            fixed.add(r);
        }
    }
    let per_unit = (units > 0 && !unit.na).then(|| Sum {
        usd: unit.usd / units as f64,
        ..unit
    });
    let line = format!(
        "{} fixed {} unit {} units {} per-unit {}",
        w.label,
        fixed.cell(),
        unit.cell(),
        units,
        per_unit.map_or_else(|| "n/a".to_string(), |p| p.cell())
    );
    let figures = per_unit.filter(|_| !fixed.na).map(|p| (fixed, p));
    let spend = fixed.usd + unit.usd;
    let share = figures.filter(|_| spend > 0.0).map(|_| (1000.0 * fixed.usd / spend).round() / 10.0);
    Priced { line, figures, share, na: units > 0 && (fixed.na || unit.na) }
}

fn priced(windows: &[Window], open: Option<&Open>, log: &[LogRow], unit_stages: &[&str], suffix: &str) -> Vec<Priced> {
    windows
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let rows = log.iter().filter(|r| owner(windows, open, r) == Some(i)).collect();
            window_row(w, rows, unit_stages, suffix)
        })
        .collect()
}

// spec: drift-kit/SPEC.md §Bundled KPIs — each priced window's fixed cost as a percentage of its
// spend, to one decimal; an unpriced window has none, and a lower bound counts as its figure
pub fn shares(windows: &[Window], open: Option<&Open>, log: &[LogRow], unit_stages: &[&str], suffix: &str) -> Vec<Option<f64>> {
    priced(windows, open, log, unit_stages, suffix).into_iter().map(|p| p.share).collect()
}

// spec: drift-kit/SPEC.md §Bundled KPIs — each window an `n/a` cost alone keeps out of `shares`
pub fn unpriced(windows: &[Window], open: Option<&Open>, log: &[LogRow], unit_stages: &[&str], suffix: &str) -> Vec<bool> {
    priced(windows, open, log, unit_stages, suffix).into_iter().map(|p| p.na).collect()
}

pub fn log(path: &str) -> Option<Vec<LogRow>> {
    let b = std::fs::read(crate::walk::capture_path(path)).ok()?;
    Some(String::from_utf8_lossy(&b).lines().filter_map(parse_row).collect())
}

// spec: drift-kit/SPEC.md §The iteration-cost arm — the mean of the priced windows' fixed and
// per-unit figures, and the smallest unit count whose fixed cost per unit is at most the per-unit cost,
// taken over the whole cents the row prints so no float residue lifts the ceiling
fn mean_row(priced: &[(Sum, Sum)]) -> String {
    if priced.is_empty() {
        return "mean n/a (no window priced)".to_string();
    }
    let k = priced.len() as f64;
    let fold = |pick: fn(&(Sum, Sum)) -> Sum| Sum {
        usd: priced.iter().map(|p| pick(p).usd).sum::<f64>() / k,
        bound: priced.iter().any(|p| pick(p).bound),
        na: false,
    };
    let (x, y) = (fold(|p| p.0), fold(|p| p.1));
    let (x_cents, y_cents) = (x.cents(), y.cents());
    let b = match x_cents.saturating_add(y_cents.saturating_sub(1)).checked_div(y_cents) {
        None => "n/a (no per-unit cost)".to_string(),
        Some(q) => {
            let n = q.max(1);
            match (x.bound, y.bound) {
                (false, false) => n.to_string(),
                (true, false) => format!("{}{}", BOUND, n),
                (false, true) => format!("≤{}", n),
                (true, true) => "n/a (both means are lower bounds)".to_string(),
            }
        }
    };
    format!("mean fixed {} per-unit {} break-even {}", x.cell(), y.cell(), b)
}

pub fn render(windows: &[Window], open: Option<&Open>, log: &[LogRow], unit_stages: &[&str], suffix: &str) -> String {
    let mut out = String::new();
    let mut figures = Vec::new();
    for p in priced(windows, open, log, unit_stages, suffix) {
        out.push_str(&p.line);
        out.push('\n');
        figures.extend(p.figures);
    }
    out.push_str(&mean_row(&figures));
    out.push('\n');
    out
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let n = queue_flow::windows_arg(args, USAGE)?;
    queue_flow::say_absent_queue()?;
    let knob = crate::walk::knob_refused;
    let (log_path, suffix) = (knob("DRIFT_KIT_STAGE_ECONOMICS_LOG")?, knob("DRIFT_KIT_FANOUT_SUFFIX")?);
    let unit_stages = knob("DRIFT_KIT_UNIT_STAGES")?;
    let log = match log(&log_path) {
        Some(l) => l,
        None => return Ok(format!("n/a (no stage-economics log at {})\n", log_path)),
    };
    let (windows, open) = match queue_flow::scan(Some(n))? {
        Ok(w) => w,
        Err(reason) => return Ok(format!("n/a ({})\n", reason)),
    };
    let stages: Vec<&str> = unit_stages.split_whitespace().collect();
    Ok(render(&windows, Some(&open), &log, &stages, &suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(label: &str, drained: i64) -> Window {
        Window { label: label.to_string(), name: label.to_string(), filed: 0, drained, from: "2026-01-01".to_string(), to: "2026-01-01".to_string() }
    }

    fn log(lines: &[&str]) -> Vec<LogRow> {
        lines.iter().filter_map(|l| parse_row(l)).collect()
    }

    fn row(it: &str, stage: &str, cost: &str) -> String {
        format!("2026-01-01 {} {} m in=1 out=1 cr=1 cw=1 cost={}", it, stage, cost)
    }

    // spec: drift-kit/SPEC.md §The iteration-cost arm — a unit stage's rows, its fan-out with the
    // suffix removed, are unit cost; every other row, supervision included, is fixed cost
    #[test]
    fn the_unit_stages_split_from_every_other_row_fanout_folded_to_its_stage() {
        let l: Vec<String> = vec![
            row("a", "build", "3.0"),
            row("a", "build+fanout", "1.0"),
            row("a", "scope", "4.0"),
            row("a", "supervision", "1.5"),
            row("a", "supervision+fanout", "0.5"),
            row("b", "build", "2.0"),
            row("b", "close", "5.0"),
        ];
        let refs: Vec<&str> = l.iter().map(String::as_str).collect();
        let out = render(&[w("a", 2), w("b", 1)], None, &log(&refs), &["build"], "+fanout");
        assert_eq!(
            out,
            "a fixed 6.00 unit 4.00 units 2 per-unit 2.00\n\
             b fixed 5.00 unit 2.00 units 1 per-unit 2.00\n\
             mean fixed 5.50 per-unit 2.00 break-even 3\n"
        );
    }

    // spec: drift-kit/SPEC.md §Bundled KPIs — a window's share is its fixed cost over its spend, a
    // lower bound taken as its figure; an unpriced window has none
    #[test]
    fn a_share_is_the_fixed_cost_over_the_spend_of_each_priced_window() {
        let l: Vec<String> = vec![
            row("a", "build", "2.0"),
            row("a", "scope", "≥1.0"),
            row("b", "build", "n/a"),
            row("b", "scope", "1.0"),
            row("c", "build", "3.0"),
            row("d", "build", "3.0"),
            row("d", "close", "1.0"),
        ];
        let refs: Vec<&str> = l.iter().map(String::as_str).collect();
        let got = shares(&[w("a", 1), w("b", 1), w("c", 0), w("d", 2), w("e", 1)], None, &log(&refs), &["build"], "+fanout");
        assert_eq!(got, [Some(33.3), None, None, Some(25.0), None]);
    }

    // spec: drift-kit/SPEC.md §The iteration-cost arm — `≥` marks the sum and the mean; `n/a` marks
    // the sum and drops its window from the mean, as do a window with no row and one with no unit
    #[test]
    fn bound_and_unpriced_cells_mark_their_sums_and_unpriced_windows_leave_the_mean() {
        let l: Vec<String> = vec![
            row("a", "build", "2.0"),
            row("a", "scope", "≥4.0"),
            row("b", "build", "n/a"),
            row("b", "scope", "1.0"),
            row("c", "build", "1.0"),
            row("c", "scope", "1.0"),
            "2026-01-01 a close <synthetic> in=0 out=0 cr=0 cw=0 cost=n/a".to_string(),
        ];
        let refs: Vec<&str> = l.iter().map(String::as_str).collect();
        let out = render(
            &[w("a", 1), w("b", 1), w("c", 0), w("d", 3)],
            None,
            &log(&refs),
            &["build"],
            "+fanout",
        );
        assert_eq!(
            out,
            "a fixed ≥4.00 unit 2.00 units 1 per-unit 2.00\n\
             b fixed 1.00 unit n/a units 1 per-unit n/a\n\
             c fixed 1.00 unit 1.00 units 0 per-unit n/a\n\
             d fixed n/a unit n/a units 3 per-unit n/a\n\
             mean fixed ≥4.00 per-unit 2.00 break-even ≥2\n"
        );
        assert_eq!(
            render(&[w("d", 3)], None, &[], &["build"], "+fanout"),
            "d fixed n/a unit n/a units 3 per-unit n/a\nmean n/a (no window priced)\n"
        );
    }

    // spec: drift-kit/SPEC.md §The iteration-cost arm — the break-even is the ceiling of the mean
    // fixed cost over the mean per-unit cost
    #[test]
    fn the_break_even_is_the_ceiling_of_fixed_over_per_unit() {
        let s = |usd: f64| Sum { usd, ..Sum::default() };
        assert_eq!(mean_row(&[(s(10.0), s(3.0))]), "mean fixed 10.00 per-unit 3.00 break-even 4");
        assert_eq!(mean_row(&[(s(9.0), s(3.0))]), "mean fixed 9.00 per-unit 3.00 break-even 3");
        assert_eq!(
            mean_row(&[(s(9.0), s(3.0)), (s(11.0), s(1.0))]),
            "mean fixed 10.00 per-unit 2.00 break-even 5"
        );
        assert_eq!(
            mean_row(&[(s(4.0), s(0.0))]),
            "mean fixed 4.00 per-unit 0.00 break-even n/a (no per-unit cost)"
        );
        let b = Sum { usd: 3.0, bound: true, na: false };
        assert_eq!(mean_row(&[(s(9.0), b)]), "mean fixed 9.00 per-unit ≥3.00 break-even ≤3");
        assert!(s(0.07).usd / s(0.01).usd > 7.0, "the pair is a float-boundary one");
        assert_eq!(mean_row(&[(s(0.07), s(0.01))]), "mean fixed 0.07 per-unit 0.01 break-even 7");
        assert_eq!(
            mean_row(&[(s(0.07), s(0.004))]),
            "mean fixed 0.07 per-unit 0.00 break-even n/a (no per-unit cost)"
        );
    }

    // spec: drift-kit/SPEC.md §The iteration-cost arm — the break-even reads the cents the mean's cell
    // prints, so a tie the format rounds down is priced down
    #[test]
    fn the_break_even_prices_the_printed_cents() {
        let s = |usd: f64| Sum { usd, ..Sum::default() };
        assert_eq!(s(0.125).cell(), "0.12");
        assert_eq!(s(0.125).cents(), 12);
        assert_eq!(mean_row(&[(s(0.125), s(0.04))]), "mean fixed 0.12 per-unit 0.04 break-even 3");
    }

    // spec: drift-kit/SPEC.md §The iteration-cost arm — two windows sharing a name each take the rows
    // their span dates, the later one a shared boundary day's, and a row no span holds joins none
    #[test]
    fn same_named_windows_join_on_their_dates() {
        let span = |label: &str, from: &str, to: &str| Window {
            label: label.to_string(),
            name: label.to_string(),
            filed: 0,
            drained: 1,
            from: from.to_string(),
            to: to.to_string(),
        };
        let at = |date: &str, stage: &str, cost: &str| format!("{} a {} m in=1 out=1 cr=1 cw=1 cost={}", date, stage, cost);
        let l: Vec<String> = vec![
            at("2026-01-02", "build", "1.0"),
            at("2026-01-02", "scope", "2.0"),
            at("2026-01-05", "build", "3.0"),
            at("2026-01-05", "scope", "4.0"),
            at("2026-01-09", "close", "8.0"),
        ];
        let refs: Vec<&str> = l.iter().map(String::as_str).collect();
        let windows = [span("a", "2026-01-01", "2026-01-05"), span("a", "2026-01-05", "2026-01-07")];
        assert_eq!(
            render(&windows, None, &log(&refs), &["build"], "+fanout"),
            "a fixed 2.00 unit 1.00 units 1 per-unit 1.00\n\
             a fixed 4.00 unit 3.00 units 1 per-unit 3.00\n\
             mean fixed 3.00 per-unit 2.00 break-even 2\n"
        );
    }

    // spec: drift-kit/SPEC.md §The iteration-cost arm — the open iteration's rows from its first day
    // join no closed window, even one that carries its name and holds that day
    #[test]
    fn an_open_iteration_reusing_a_closed_name_takes_its_rows_from_its_first_day() {
        let closed = Window {
            label: "a".to_string(),
            name: "a".to_string(),
            filed: 0,
            drained: 1,
            from: "2026-01-01".to_string(),
            to: "2026-01-05".to_string(),
        };
        let at = |date: &str, stage: &str, cost: &str| format!("{} a {} m in=1 out=1 cr=1 cw=1 cost={}", date, stage, cost);
        let l: Vec<String> = vec![
            at("2026-01-02", "build", "1.0"),
            at("2026-01-05", "build", "9.0"),
            at("2026-01-05", "scope", "9.0"),
        ];
        let refs: Vec<&str> = l.iter().map(String::as_str).collect();
        let open = Open { label: "a".to_string(), from: "2026-01-05".to_string() };
        let windows = [closed];
        let held = render(&windows, Some(&open), &log(&refs), &["build"], "+fanout");
        assert!(held.starts_with("a fixed 0.00 unit 1.00 units 1 per-unit 1.00\n"), "{}", held);
        let joined = render(&windows, None, &log(&refs), &["build"], "+fanout");
        assert!(joined.starts_with("a fixed 9.00 unit 10.00 units 1 per-unit 10.00\n"), "{}", joined);
    }
}
