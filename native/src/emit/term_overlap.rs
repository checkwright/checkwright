// spec: gate-sdk/SPEC.md §The lexicon — `--emit term-overlap`: the words a tree shares with its tools,
// each row for a reader to judge, since sense is semantic
use crate::exit::Fault;
use crate::lexicon::{self, Lexicon, Row};
use std::collections::BTreeSet;

pub const KNOBS: &[&str] = &[lexicon::OWN_KNOB, lexicon::TOOL_KNOB];
pub const USAGE: &str = "usage: --emit term-overlap [<file>…]";

fn cell(r: &Row) -> String {
    format!("{}: {}", r.context, r.meaning)
}

// spec: gate-sdk/SPEC.md §The lexicon — an own row and a tool row naming one term with another
// context or meaning, sorted by folded term
fn shared(own: &[Lexicon], tool: &[Lexicon]) -> Vec<String> {
    let mut out: Vec<(String, String)> = Vec::new();
    for o in own.iter().flat_map(|l| l.rows.iter()) {
        for t in tool.iter().flat_map(|l| l.rows.iter()) {
            if o.key() == t.key() && (o.context != t.context || !o.same_meaning(t)) {
                out.push((o.key(), format!("{}\t{}\t{}", o.term, cell(o), cell(t))));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.into_iter().map(|(_, r)| r).collect()
}

// spec: gate-sdk/SPEC.md §The lexicon — the opt-in reading: a tool term no own lexicon defines, at
// its first hit in each operand file, files in operand order and terms by folded term
fn mentioned(own: &[Lexicon], tool: &[Lexicon], files: &[(String, String)]) -> Vec<String> {
    let owned: BTreeSet<String> = own.iter().flat_map(|l| l.rows.iter()).map(Row::key).collect();
    let mut terms: Vec<&Row> = tool.iter().flat_map(|l| l.rows.iter()).filter(|r| !owned.contains(&r.key())).collect();
    terms.sort_by_key(|r| r.key());
    let mut out = Vec::new();
    for (name, text) in files {
        let lines = crate::fresh::file_lines(text);
        for t in &terms {
            if let Some(at) = lines.iter().position(|l| lexicon::mentions(l, &t.term)) {
                out.push(format!("{}\t{}:{}\t{}", t.term, name, at + 1, cell(t)));
            }
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §The lexicon — two tool lexicons defining one term in one context with two
// meanings, which §check-tree-terms leaves unjudged
fn tool_against_tool(tool: &[Lexicon]) -> Vec<String> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (i, a) in tool.iter().enumerate() {
        for b in &tool[i + 1..] {
            for ra in &a.rows {
                for rb in b.rows.iter().filter(|rb| rb.key() == ra.key() && rb.context == ra.context) {
                    if !ra.same_meaning(rb) {
                        out.push((ra.key(), format!("{}\t{}\t{}", ra.term, cell(ra), cell(rb))));
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.into_iter().map(|(_, r)| r).collect()
}

fn render(own: &[Lexicon], tool: &[Lexicon], files: &[(String, String)]) -> String {
    if tool.is_empty() {
        return String::new();
    }
    let rows: Vec<String> =
        shared(own, tool).into_iter().chain(mentioned(own, tool, files)).chain(tool_against_tool(tool)).collect();
    rows.iter().map(|r| format!("{}\n", r)).collect()
}

// spec: gate-sdk/SPEC.md §The lexicon — an operand is a required file, split by its lookup
// (§Output contract)
fn read_operand(f: &str) -> Result<(String, String), Fault> {
    let unread = |e: std::io::Error| Fault::input(format!("cannot read {}: {}", f, e));
    match crate::exit::lookup(std::path::Path::new(f)) {
        crate::exit::Lookup::Absent => return Err(Fault::refused(format!("no file at {}", f))),
        crate::exit::Lookup::Unreached(e) => return Err(unread(e)),
        crate::exit::Lookup::File => {}
    }
    let bytes = std::fs::read(f).map_err(unread)?;
    Ok((f.to_string(), String::from_utf8_lossy(&bytes).into_owned()))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let operands = super::file_survey::positionals(args, "file operand")
        .map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    let files = operands.iter().map(|f| read_operand(f)).collect::<Result<Vec<_>, _>>()?;
    let (own, tool) = lexicon::read_both()?;
    Ok(render(&own, &tool, &files))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex(named: &str, text: &str) -> Lexicon {
        Lexicon { named: named.into(), path: named.into(), rows: lexicon::parse(text).expect("well formed") }
    }

    #[test]
    fn nothing_prints_while_no_tool_lexicon_is_declared() {
        let own = vec![lex("own", "gate\tbilling\tA payment step.\n")];
        let files = vec![("a.md".to_string(), "the gate opens\n".to_string())];
        assert_eq!(render(&own, &[], &files), "");
    }

    #[test]
    fn a_shared_word_prints_one_row_per_pair_sorted_by_folded_term() {
        let own = vec![lex("own", "Zone\tops\tA region.\ngate\tbilling\tA payment step.\nkit\tcheckwright\tA bundle.\n")];
        let tool = vec![lex("tool", "gate\tcheckwright\tA check.\nzone\tops\tA region.\nkit\tcheckwright\tA  bundle.\n")];
        assert_eq!(render(&own, &tool, &[]), "gate\tbilling: A payment step.\tcheckwright: A check.\n");
        let tool = vec![lex("tool", "zone\tops\tAn area.\ngate\tcheckwright\tA check.\n")];
        assert_eq!(
            render(&own, &tool, &[]),
            "gate\tbilling: A payment step.\tcheckwright: A check.\nZone\tops: A region.\tops: An area.\n"
        );
    }

    #[test]
    fn a_file_operand_adds_each_unowned_tool_terms_first_hit() {
        let own = vec![lex("own", "gate\tbilling\tA payment step.\n")];
        let tool = vec![lex("tool", "stage\tcheckwright\tA step.\ngate\tcheckwright\tA check.\nknob\tcheckwright\tA setting.\n")];
        let files = vec![("a.md".to_string(), "none\nthe Stage  ran\na gate and a stage\n".to_string())];
        assert_eq!(
            render(&own, &tool, &files),
            "gate\tbilling: A payment step.\tcheckwright: A check.\nstage\ta.md:2\tcheckwright: A step.\n"
        );
    }

    #[test]
    fn two_tools_disagreeing_print_after_the_rest_with_a_tool_cell_in_both_columns() {
        let own = vec![lex("own", "gate\tbilling\tA payment step.\n")];
        let tool = vec![
            lex("t1", "lane\tci\tA job.\ngate\tcheckwright\tA check.\n"),
            lex("t2", "lane\tci\tA queue.\nlane\tother\tA road.\n"),
        ];
        assert_eq!(
            render(&own, &tool, &[]),
            "gate\tbilling: A payment step.\tcheckwright: A check.\nlane\tci: A job.\tci: A queue.\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn an_operand_under_a_regular_file_is_refused() {
        let dir = std::env::temp_dir().join(format!("term-overlap-under-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        std::fs::write(dir.join("plain"), "x\n").expect("cannot write the scratch file");
        let under = crate::walk::child(&dir, "plain/a.md").display().to_string();
        assert_eq!(read_operand(&under).unwrap_err().kind, crate::exit::Kind::Refused);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
