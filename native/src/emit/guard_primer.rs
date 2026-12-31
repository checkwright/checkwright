// spec: guard-kit/SPEC.md §guard-primer — the header line, one line per listed act with its exit, and the
// notice where the configuration still holds something removed

use crate::exit::Fault;
use crate::guard::list::RULES;

pub const KNOBS: &[&str] = crate::guard::host::KNOBS;

pub const HEADER: &str = "Shell guard — refused act → its exit:";

fn render() -> String {
    let lines: String = RULES.iter().map(|r| format!("  • {} → {} [{}]\n", r.act, r.exit, r.name)).collect();
    format!("{HEADER}\n{lines}")
}

pub fn emit(_args: &[String]) -> Result<String, Fault> {
    Ok(render() + &crate::knobs::guard_kit::notice().map_err(Fault::refused)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §guard-primer — the header, then one line for each rule in roster order
    #[test]
    fn the_primer_prints_its_header_and_one_line_per_rule() {
        let out = render();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], HEADER);
        assert_eq!(lines.len(), RULES.len() + 1);
        for (line, rule) in lines[1..].iter().zip(RULES) {
            assert!(line.starts_with("  • ") && line.contains(" → ") && line.ends_with(&format!("[{}]", rule.name)), "{}", line);
        }
    }
}
