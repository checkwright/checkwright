// spec: drift-kit/SPEC.md §The stage-economics meter — The period: the one reading of `--since` and
// `--until`, each a UTC calendar day inside the period it bounds
pub const SINCE: &str = "--since";
pub const UNTIL: &str = "--until";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Period {
    pub since: Option<String>,
    pub until: Option<String>,
}

impl Period {
    pub fn is_open(&self) -> bool {
        self.since.is_none() && self.until.is_none()
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — The period: as a report names it, nothing when open
    pub fn text(&self) -> String {
        let end = |word: &str, day: &Option<String>| day.as_ref().map_or_else(String::new, |d| format!(" {} {}", word, d));
        end("since", &self.since) + &end("until", &self.until)
    }

    pub fn holds(&self, day: &str) -> bool {
        self.since.as_deref().map_or(true, |s| day >= s) && self.until.as_deref().map_or(true, |u| day <= u)
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — The period: the flags an arm names come off its
// arguments, and one it does not name stays among the rest for the arm to refuse
pub fn take(args: &[String], names: &[&str]) -> Result<(Period, Vec<String>), String> {
    let (mut period, mut rest) = (Period::default(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if !names.contains(&a.as_str()) {
            rest.push(a.clone());
            continue;
        }
        let end = if a == SINCE { &mut period.since } else { &mut period.until };
        if end.is_some() {
            return Err(format!("{} given twice", a));
        }
        let day = it.next().filter(|d| super::kpi::is_iso_day(d));
        *end = Some(day.ok_or_else(|| format!("{} takes a UTC date, YYYY-MM-DD", a))?.clone());
    }
    match (&period.since, &period.until) {
        (Some(s), Some(u)) if s > u => Err(format!("{} {} is later than {} {}", SINCE, s, UNTIL, u)),
        _ => Ok((period, rest)),
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — The period: a record falls in it by the UTC day
// its time leads with, none where the time is absent or no calendar day
pub fn day(time: Option<&str>) -> Option<String> {
    time.and_then(|t| t.get(..10)).filter(|d| super::kpi::is_iso_day(d)).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(raw: &[&str], names: &[&str]) -> Result<(Period, Vec<String>), String> {
        take(&raw.iter().map(|s| s.to_string()).collect::<Vec<_>>(), names)
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — The period: both ends are inside it, and an
    // end not given is open
    #[test]
    fn both_ends_are_inside_the_period() {
        let (p, rest) = at(&["x", UNTIL, "2026-02-03", "y", SINCE, "2026-02-01"], &[SINCE, UNTIL]).unwrap();
        assert_eq!(rest, ["x", "y"]);
        let held: Vec<bool> =
            ["2026-01-31", "2026-02-01", "2026-02-03", "2026-02-04"].iter().map(|d| p.holds(d)).collect();
        assert_eq!(held, [false, true, true, false]);
        assert!(!p.is_open() && Period::default().is_open() && Period::default().holds("1999-01-01"));
        assert!(at(&[SINCE, "2026-02-01", UNTIL, "2026-02-01"], &[SINCE, UNTIL]).unwrap().0.holds("2026-02-01"));
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — The period: each usage error, and a flag the
    // arm does not name left for it to refuse
    #[test]
    fn a_repeat_a_word_that_is_no_day_and_ends_out_of_order_are_refused() {
        let both = [SINCE, UNTIL];
        for (raw, why) in [
            (&[SINCE, "2026-02-01", SINCE, "2026-02-01"][..], "--since given twice"),
            (&[UNTIL, "2026-02-01", UNTIL, "2026-02-01"], "--until given twice"),
            (&[SINCE], "--since takes a UTC date, YYYY-MM-DD"),
            (&[SINCE, "today"], "--since takes a UTC date, YYYY-MM-DD"),
            (&[SINCE, "2026-02-30"], "--since takes a UTC date, YYYY-MM-DD"),
            (&[UNTIL, "2026-2-1"], "--until takes a UTC date, YYYY-MM-DD"),
            (&[SINCE, "2026-02-02", UNTIL, "2026-02-01"], "--since 2026-02-02 is later than --until 2026-02-01"),
        ] {
            assert_eq!(at(raw, &both).unwrap_err(), why, "{:?}", raw);
        }
        let (p, rest) = at(&[UNTIL, "2026-02-01"], &[SINCE]).unwrap();
        assert!(p.is_open());
        assert_eq!(rest, [UNTIL, "2026-02-01"]);
    }
}
