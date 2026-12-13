// spec: guard-kit/SPEC.md §guard-primer — the header line, then one line per primer row

use crate::exit::Fault;

pub const KNOBS: &[&str] = &[];

pub const HEADER: &str = "Shell guard — refused form → allowed form:";

pub fn render(rows: &[(&str, &str, &str)]) -> String {
    let mut out = format!("{HEADER}\n");
    for (_, refused, allowed) in rows {
        out.push_str(&format!("  • {refused} → {allowed}\n"));
    }
    out
}

pub fn emit(_args: &[String]) -> Result<String, Fault> {
    Ok(render(crate::guard::primer()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §guard-primer — the header, then one line per row and nothing else
    #[test]
    fn the_primer_prints_its_header_and_one_line_per_row() {
        let out = emit(&[]).expect("the arm reads nothing that can fail");
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], HEADER);
        assert_eq!(lines.len(), crate::guard::primer().len() + 1);
        assert!(lines[1..].iter().all(|l| l.starts_with("  • ") && l.contains(" → ")));
        assert_eq!(render(&[("r", "a", "b")]), format!("{HEADER}\n  • a → b\n"));
    }

    // spec: guard-kit/SPEC.md §guard-primer — each row is keyed to a live roster rule, so a renamed or
    // retired rule cannot leave a stale row
    #[test]
    fn every_primer_row_names_a_roster_rule() {
        let names: Vec<&str> = crate::guard::rule_table().iter().map(|r| r.name).collect();
        for (rule, refused, _) in crate::guard::primer() {
            assert!(names.contains(rule), "the row for {refused} names no roster rule: {rule}");
        }
    }
}
