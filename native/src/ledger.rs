// spec: canon-kit/SPEC.md §check-prose-bounds — the ceiling format, one `<count> <path>` row per line,
// read here alone so every gate over such a file reads the same rows
use crate::exit::Fault;
use crate::spec;
use std::collections::BTreeMap;

// spec: canon-kit/SPEC.md §check-prose-bounds — which characters may follow a count as its unit
pub type UnitLetters = fn(char) -> bool;

pub const NO_UNIT: UnitLetters = |_| false;

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub line: usize,
    pub count: usize,
    pub unit: String,
    pub path: String,
}

impl Row {
    // spec: canon-kit/SPEC.md §check-docs-page-length — the row as its file spells it, for a message
    pub fn spelled(&self) -> String {
        format!("{}{} {}", self.count, self.unit, self.path)
    }
}

// spec: canon-kit/SPEC.md §check-prose-bounds — the numbered lines that owe a row: a blank line and
// one opening `#` owe none
pub fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
}

// spec: canon-kit/SPEC.md §check-prose-bounds — one row: decimal digits, the unit letters the caller
// admits, a space, and the path, which is the rest of the line with its outer blanks off; anything
// else is no row
pub fn row(line: usize, text: &str, units: UnitLetters) -> Option<Row> {
    let (count, path) = text.split_once(' ')?;
    let (digits, unit) = count.split_at(count.bytes().take_while(u8::is_ascii_digit).count());
    let path = path.trim();
    if path.is_empty() || !unit.chars().all(units) {
        return None;
    }
    Some(Row { line, count: digits.parse().ok()?, unit: unit.to_string(), path: spec::strip_dot_slash(path) })
}

// spec: canon-kit/SPEC.md §check-prose-bounds — a ceiling file's rows by path: the count is positive
// and carries no unit, and a malformed row or a repeated path refuses
pub fn ceiling(path: &str, knob: &str) -> Result<BTreeMap<String, Row>, Fault> {
    rows(path, &read(path, knob)?)
}

pub fn read(path: &str, knob: &str) -> Result<String, Fault> {
    std::fs::read_to_string(path).map_err(|e| {
        Fault::reading(path, format!("{} names '{}', which cannot be read: {} — treating as failure (not clean)", knob, path, e))
    })
}

// spec: canon-kit/SPEC.md §check-prose-bounds — a ceiling read from text, so one side of a conflicted
// file goes through the reader the gates use; `path` names the file in a refusal
pub fn rows(path: &str, text: &str) -> Result<BTreeMap<String, Row>, Fault> {
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    for (n, l) in lines(text) {
        let Some(r) = row(n, l, NO_UNIT).filter(|r| r.count > 0) else {
            return Err(Fault::input(format!("{}:{}: '{}' is not a '<n> <path>' row with a positive count — treating as failure (not clean)", path, n, l)));
        };
        let at = r.path.clone();
        if rows.insert(at.clone(), r).is_some() {
            return Err(Fault::input(format!("{}:{}: a second row for '{}' — treating as failure (not clean)", path, n, at)));
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit;

    // spec: canon-kit/SPEC.md §check-prose-bounds — a unit is admitted by the caller alone, and a row
    // that carries one is read whole or not at all
    #[test]
    fn a_unit_is_read_only_where_the_caller_admits_its_letters() {
        let letters: UnitLetters = |c| c.is_ascii_alphabetic();
        let r = row(7, "120cp ./docs/a.md", letters).expect("a row");
        assert_eq!((r.line, r.count, r.unit.as_str(), r.path.as_str()), (7, 120, "cp", "docs/a.md"));
        assert_eq!(r.spelled(), "120cp docs/a.md");
        assert_eq!(row(1, "120cp docs/a.md", NO_UNIT), None);
        assert_eq!(row(1, "120 docs/a.md", letters), row(1, "120 docs/a.md", NO_UNIT));
        for bad in ["cp a.md", "12c3 a.md", "12- a.md", "-1 a.md", "+1 a.md", "12", "12 ", "12\ta.md"] {
            assert_eq!(row(1, bad, letters), None, "{:?}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — the path is the rest of the line, so a blank inside
    // it is the path's, and the row prints back as it was read
    #[test]
    fn a_path_keeps_the_blanks_inside_it_and_loses_the_outer_ones() {
        let r = row(1, "14 site/my  long page.md", NO_UNIT).expect("a row");
        assert_eq!((r.count, r.path.as_str()), (14, "site/my  long page.md"));
        assert_eq!(row(1, &r.spelled(), NO_UNIT), Some(r));
        assert_eq!(row(1, "14   ./my page.md ", NO_UNIT).map(|r| r.path), Some("my page.md".to_string()));
    }

    #[test]
    fn blank_and_comment_lines_owe_no_row_and_keep_the_numbering() {
        let got: Vec<(usize, &str)> = lines("# contract: x\n\n3 a.md\n  # note\n  4 b.md\n").collect();
        assert_eq!(got, vec![(3, "3 a.md"), (5, "4 b.md")]);
    }

    #[test]
    fn a_ceiling_row_is_a_positive_count_and_one_path() {
        let dir = crate::scratch::temp(format!("ledger-ceiling-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let f = dir.join("c.txt");
        let p = f.display().to_string();
        std::fs::write(&f, "# contract: x\n3 a.md\n1 ./b.md\n").expect("write");
        let rows = ceiling(&p, "SOME_KNOB").expect("parses");
        assert_eq!(rows.get("b.md").map(|r| (r.line, r.count)), Some((3, 1)));
        for (bad, line) in [("0 a.md\n", 1), ("x a.md\n", 1), ("3\n", 1), ("\n3cp a.md\n", 2), ("1 a.md\n2 a.md\n", 2)] {
            std::fs::write(&f, bad).expect("write");
            let fault = ceiling(&p, "SOME_KNOB").expect_err(bad);
            assert_eq!(fault.status(), exit::INPUT, "{:?}", bad);
            assert!(fault.message.starts_with(&format!("{}:{}: ", p, line)), "{:?}: {}", bad, fault.message);
        }
        std::fs::remove_file(&f).expect("remove");
        let fault = ceiling(&p, "SOME_KNOB").expect_err("absent");
        assert_eq!(fault.status(), exit::REFUSED);
        assert!(fault.message.starts_with("SOME_KNOB names "), "{}", fault.message);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
