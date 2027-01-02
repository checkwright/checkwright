// spec: canon-kit/SPEC.md §check-md-unwrapped — no paragraph in the governed markdown set is
// broken across physical lines; the block scanner here is the one `--emit md-unwrap` joins by
use crate::exit::Fault;
use crate::spec;

const NAME: &str = "check-md-unwrapped";

// spec: canon-kit/SPEC.md §check-md-unwrapped — one line's verdict: `soft` marks a paragraph
// continuation, `para` any line of paragraph text, and `content` is the byte offset its text
// starts at once the quote prefix and the indentation are dropped, which is what the join keeps
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub soft: bool,
    pub para: bool,
    pub content: usize,
}

fn indent(s: &str) -> usize {
    let mut n = 0usize;
    for c in s.chars() {
        match c {
            ' ' => n += 1,
            '\t' => n += 4 - n % 4,
            _ => break,
        }
    }
    n
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the block-quote prefix: each `>` (with up to three
// spaces before it and one optional space after) is one level of quoting
pub(crate) fn strip_quotes(line: &str) -> (usize, usize) {
    strip_quotes_upto(line, usize::MAX)
}

// spec: canon-kit/SPEC.md §check-md-line-width — at most `max` levels, so a quoted fence's content
// keeps a `>` past its own depth
pub(crate) fn strip_quotes_upto(line: &str, max: usize) -> (usize, usize) {
    let b = line.as_bytes();
    let mut depth = 0usize;
    let mut at = 0usize;
    loop {
        let mut i = at;
        while i < b.len() && i - at < 4 && b[i] == b' ' {
            i += 1;
        }
        if depth < max && i < b.len() && b[i] == b'>' && i - at < 4 {
            depth += 1;
            at = i + 1;
            if at < b.len() && b[at] == b' ' {
                at += 1;
            }
        } else {
            return (depth, at);
        }
    }
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — a row's cells, split on its unescaped pipes, the
// outer pipes optional
fn cells(t: &str) -> Vec<&str> {
    let t = t.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = match t.strip_suffix('|') {
        Some(r) if !r.ends_with('\\') => r,
        _ => t,
    };
    let b = t.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..b.len() {
        if b[i] == b'|' && (i == 0 || b[i - 1] != b'\\') {
            out.push(&t[start..i]);
            start = i + 1;
        }
    }
    out.push(&t[start..]);
    out
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — a delimiter row: a pipe, and cells of dashes each
// with an optional colon either side
fn is_delimiter_row(t: &str) -> bool {
    t.contains('|')
        && cells(t).iter().all(|c| {
            let c = c.trim();
            let c = c.strip_prefix(':').unwrap_or(c);
            let c = c.strip_suffix(':').unwrap_or(c);
            !c.is_empty() && c.bytes().all(|b| b == b'-')
        })
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the GFM table span both markdown gates read: the
// quote depth of the open table, if any
#[derive(Default)]
pub(crate) struct Table(Option<usize>);

impl Table {
    pub(crate) fn close(&mut self) {
        self.0 = None;
    }

    // spec: canon-kit/SPEC.md §check-md-unwrapped — line `i`, at quote depth `depth` with content
    // `t`, is a row of an open table: one opens at a header whose cell count the delimiter row
    // under it matches, and closes at a blank line, a heading, a list item or a change of depth
    pub(crate) fn row(&mut self, lines: &[&str], i: usize, depth: usize, t: &str) -> bool {
        let starts = t.trim_end().is_empty() || is_atx(t) || is_list_marker(t);
        if starts || self.0.is_some_and(|d| d != depth) {
            self.0 = None;
        }
        if self.0.is_none() && !starts {
            let opens = lines.get(i + 1).is_some_and(|l| {
                let (d, a) = strip_quotes(l);
                d == depth && is_delimiter_row(&l[a..]) && cells(&l[a..]).len() == cells(t).len()
            });
            if opens {
                self.0 = Some(depth);
            }
        }
        self.0.is_some()
    }
}

fn fence_marker(t: &str) -> Option<(u8, usize)> {
    let b = t.as_bytes();
    let c = *b.first()?;
    if c != b'`' && c != b'~' {
        return None;
    }
    let n = b.iter().take_while(|&&x| x == c).count();
    if n >= 3 {
        Some((c, n))
    } else {
        None
    }
}

pub(crate) fn is_atx(t: &str) -> bool {
    let n = t.bytes().take_while(|&b| b == b'#').count();
    (1..=6).contains(&n) && matches!(t.as_bytes().get(n), None | Some(b' ') | Some(b'\t'))
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — a rule line: one of `-`, `*`, `_`, `=` repeated
// at least three times, spaces allowed between
pub(crate) fn is_rule(t: &str) -> bool {
    let body: Vec<u8> = t.bytes().filter(|&b| b != b' ' && b != b'\t').collect();
    match body.first() {
        Some(&c) if matches!(c, b'-' | b'*' | b'_' | b'=') => body.len() >= 3 && body.iter().all(|&b| b == c),
        _ => false,
    }
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — a setext underline, read only under paragraph
// text: one run of `=` or of `-`, any length, at most three columns in, blanks after it
pub(crate) fn setext(t: &str, ind: usize) -> bool {
    let run = t.trim_end_matches([' ', '\t']);
    ind <= 3 && matches!(run.as_bytes().first(), Some(b'=' | b'-')) && run.bytes().all(|b| b == run.as_bytes()[0])
}

pub(crate) fn is_list_marker(t: &str) -> bool {
    let b = t.as_bytes();
    if b.is_empty() {
        return false;
    }
    let after = if matches!(b[0], b'-' | b'*' | b'+') {
        1
    } else {
        let d = b.iter().take_while(|x| x.is_ascii_digit()).count();
        if d == 0 || d > 9 || !matches!(b.get(d), Some(b'.') | Some(b')')) {
            return false;
        }
        d + 1
    };
    matches!(b.get(after), None | Some(b' ') | Some(b'\t'))
}

fn is_html_start(t: &str) -> bool {
    let rest = match t.strip_prefix('<') {
        Some(r) => r,
        None => return false,
    };
    // path-dialect-exempt: markdown source text, where `</` opens a closing HTML tag
    rest.starts_with("!--") || rest.starts_with('/') || rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
}

pub(crate) fn is_link_def(t: &str) -> bool {
    t.starts_with('[') && t.find("]:").is_some_and(|i| i > 1)
}

const LEADS_KNOB: &str = "CANON_KIT_UNWRAP_DECLARATION_LEADS";

// spec: canon-kit/SPEC.md §check-md-unwrapped — the one block start taken from configuration
// rather than from CommonMark, tested on the same content the CommonMark starts are
fn is_declared_lead(t: &str, leads: &[String]) -> bool {
    leads.iter().any(|lead| t.starts_with(lead.as_str()))
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — an empty member is malformed config, refused at
// exit 2 rather than silently opening a block at every line
fn validate_leads(leads: Vec<String>) -> Result<Vec<String>, String> {
    match leads.iter().position(String::is_empty) {
        Some(i) => Err(format!(
            "{} member {} is empty — a lead is the text a declaration line starts with, \
             and an empty one opens a block at every line",
            LEADS_KNOB,
            i + 1
        )),
        None => Ok(leads),
    }
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the gate and `--emit md-unwrap` resolve the lead
// set through this one reader, so the two can never disagree about what opens a block
pub fn declaration_leads() -> Result<Vec<String>, String> {
    validate_leads(crate::walk::knob_array(LEADS_KNOB)?)
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — a hard break: two trailing spaces, or a trailing
// backslash outside an open code span
fn hard_break(line: &str) -> bool {
    if line.ends_with("  ") {
        return true;
    }
    line.ends_with('\\') && line.bytes().filter(|&b| b == b'`').count() % 2 == 0
}

enum Html {
    Comment,
    Block,
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the block scanner, a CommonMark subset: one
// verdict per input line, in order
pub fn scan(text: &str, leads: &[String]) -> Vec<Line> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    let mut fence: Option<(u8, usize, usize)> = None;
    let mut html: Option<Html> = None;
    let mut para: Option<usize> = None;
    let mut list_open = false;
    let mut exempt_next = false;
    let start = spec::front_matter_span(&lines);
    out.extend((0..start).map(|_| Line { soft: false, para: false, content: 0 }));
    let mut table = Table::default();
    for (i, line) in lines.iter().enumerate().skip(start) {
        let (depth, qat) = strip_quotes(line);
        let body = &line[qat..];
        let ind = indent(body);
        let t = body.trim_start_matches([' ', '\t']);
        let content = line.len() - t.len();
        let mut verdict = Line { soft: false, para: false, content };
        // spec: canon-kit/SPEC.md §check-md-unwrapped — a quoted fence closes where its quote depth drops
        if let Some((c, n, d)) = fence {
            let (got, at) = strip_quotes_upto(line, d);
            if got == d {
                let ft = line[at..].trim_start_matches([' ', '\t']);
                if fence_marker(ft).is_some_and(|(c2, n2)| c2 == c && n2 >= n) && ft.trim_end().bytes().all(|b| b == c) {
                    fence = None;
                }
                out.push(verdict);
                continue;
            }
            fence = None;
        }
        if let Some(h) = &html {
            match h {
                Html::Comment => {
                    if line.contains("-->") {
                        html = None;
                    }
                }
                Html::Block => {
                    if t.is_empty() {
                        html = None;
                    }
                }
            }
            out.push(verdict);
            continue;
        }
        let row = table.row(&lines, i, depth, t);
        if t.is_empty() {
            para = None;
            exempt_next = false;
            out.push(verdict);
            continue;
        }
        let continues = para.is_some_and(|d| depth <= d);
        let code = !list_open && !continues && ind >= 4;
        let underline = continues && setext(t, ind);
        let opens = !code
            && (underline
                || is_atx(t)
                || fence_marker(t).is_some()
                || t.starts_with('|')
                || row
                || is_rule(t)
                || is_list_marker(t)
                || is_html_start(t)
                || is_link_def(t)
                || is_declared_lead(t, leads));
        let quote_start = para.is_some_and(|d| depth > d);
        if continues && !opens && !quote_start {
            verdict.soft = !exempt_next;
            verdict.para = true;
            exempt_next = hard_break(line);
            out.push(verdict);
            continue;
        }
        exempt_next = false;
        para = None;
        if code {
            out.push(verdict);
            continue;
        }
        if let Some((c, n)) = fence_marker(t) {
            fence = Some((c, n, depth));
            table.close();
        } else if is_html_start(t) {
            table.close();
            if t.starts_with("<!--") {
                if !t.contains("-->") {
                    html = Some(Html::Comment);
                }
            } else {
                html = Some(Html::Block);
            }
        } else if is_list_marker(t) && !is_rule(t) && !underline {
            list_open = true;
            para = Some(depth);
            exempt_next = hard_break(line);
            verdict.para = true;
        } else if !(underline || is_atx(t) || t.starts_with('|') || row || is_rule(t) || is_link_def(t)) {
            if ind == 0 && depth == 0 {
                list_open = false;
            }
            para = Some(depth);
            exempt_next = hard_break(line);
            verdict.para = true;
        } else if ind == 0 && depth == 0 {
            list_open = false;
        }
        out.push(verdict);
    }
    out
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the join the arm performs: each soft break onto
// its predecessor with one space, the continuation's indentation and quote prefix dropped
pub fn unwrap(text: &str, leads: &[String]) -> String {
    let verdicts = scan(text, leads);
    let mut out: Vec<String> = Vec::with_capacity(verdicts.len());
    for (line, v) in text.lines().zip(&verdicts) {
        match (v.soft, out.last_mut()) {
            (true, Some(prev)) => {
                let kept = prev.trim_end_matches([' ', '\t']).len();
                prev.truncate(kept);
                prev.push(' ');
                prev.push_str(&line[v.content..]);
            }
            _ => out.push(line.to_string()),
        }
    }
    let mut s = out.join("\n");
    if text.ends_with('\n') {
        s.push('\n');
    }
    s
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the corpus: tracked files matching the include
// globs less the exclude globs, both as git pathspecs
pub(crate) fn corpus(include: &[String], exclude: &[String]) -> Result<Vec<String>, String> {
    let mut specs: Vec<String> = include.to_vec();
    specs.extend(exclude.iter().map(|e| format!(":(exclude){}", e)));
    let refs: Vec<&str> = specs.iter().map(String::as_str).collect();
    crate::listing::tracked(None, &refs).map(|l| crate::listing::on_disk(None, l)).map_err(|e| {
        e.text_or(|code| {
            format!(
                "git ls-files exited {} — the governed markdown set could not be enumerated",
                code.unwrap_or(-1)
            )
        })
    })
}

fn head(s: &str) -> String {
    let h: String = s.chars().take(40).collect();
    if s.chars().count() > 40 {
        format!("{}…", h)
    } else {
        h
    }
}

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish(NAME, rule(args))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let leads = declaration_leads().map_err(Fault::refused)?;
    let files = if !args.is_empty() {
        args.to_vec()
    } else {
        let include = crate::walk::knob_array("CANON_KIT_UNWRAP_GLOBS").map_err(Fault::refused)?;
        if include.is_empty() {
            println!("MD-UNWRAPPED: clean (not applicable: CANON_KIT_UNWRAP_GLOBS is unset; nothing scanned)");
            return Ok(0);
        }
        let exclude = crate::walk::knob_array("CANON_KIT_UNWRAP_EXCLUDE").map_err(Fault::refused)?;
        corpus(&include, &exclude).map_err(Fault::tool)?
    };
    let mut findings: Vec<String> = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).map_err(|e| Fault::input(format!("cannot read {}: {}", f, e)))?;
        for (i, (line, v)) in text.lines().zip(scan(&text, &leads)).enumerate() {
            if v.soft {
                findings.push(format!("  {}:{}: {}", f, i + 1, head(&line[v.content..])));
            }
        }
    }
    if !findings.is_empty() {
        println!("{}: paragraph(s) broken across lines (each line continues the one above):", NAME);
        for f in &findings {
            println!("{}", f);
        }
        println!("  help: join each paragraph onto one line —");
        println!("        {}", super::door_command("--emit md-unwrap --write <file>…").map_err(Fault::refused)?);
        return Ok(1);
    }
    println!("MD-UNWRAPPED: clean ({} file(s); no paragraph broken across lines)", files.len());
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soft(text: &str) -> Vec<usize> {
        soft_with(text, &[])
    }

    fn soft_with(text: &str, leads: &[String]) -> Vec<usize> {
        scan(text, leads).iter().enumerate().filter(|(_, v)| v.soft).map(|(i, _)| i + 1).collect()
    }

    fn leads(of: &[&str]) -> Vec<String> {
        of.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_wrapped_paragraph_list_item_and_quote_are_soft_breaks() {
        assert_eq!(soft("one\ntwo\n"), vec![2]);
        assert_eq!(soft("- one\n  two\n"), vec![2]);
        assert_eq!(soft("> one\n> two\n"), vec![2]);
        assert_eq!(soft("> one\ntwo\n"), vec![2]);
        assert_eq!(soft("- one\nlazy\n"), vec![2]);
    }

    #[test]
    fn a_block_start_never_continues_a_paragraph() {
        for next in ["# h", "```", "| a |", "---", "- x", "1. x", "2) x", "<div>", "<!-- c -->", "[a]: b", "> # q"] {
            let text = format!("para\n{}\n", next);
            assert!(soft(&text).is_empty(), "{:?}", next);
        }
    }

    #[test]
    fn a_setext_underline_of_any_length_ends_the_paragraph_above_it() {
        for under in ["=", "==", "-", "--", "===", "   --  "] {
            let text = format!("Some heading text\n{}\n", under);
            assert!(soft(&text).is_empty(), "{:?}", under);
            assert_eq!(unwrap(&text, &[]), text, "{:?}", under);
        }
        assert_eq!(soft("text\n= =\n"), vec![2]);
        assert_eq!(soft("text\n    --\n"), vec![2]);
        assert_eq!(soft("--\nnext\n"), vec![2]);
        assert_eq!(soft("\n--\nnext\n"), vec![3]);
    }

    #[test]
    fn paragraph_text_is_marked_on_every_line_it_spans() {
        let para = |text: &str| scan(text, &[]).iter().map(|v| v.para).collect::<Vec<_>>();
        assert_eq!(para("# h\n\none\ntwo  \nthree\n- item\n```\ncode\n```\n"), [false, false, true, true, true, true, false, false, false]);
        assert_eq!(para("text\n==\n> quoted\n"), [true, false, true]);
    }

    #[test]
    fn a_table_without_outer_pipes_is_read_as_a_table() {
        assert!(soft("a | b\n--- | :---:\nc | d\n").is_empty());
        assert!(soft("one\n|---|\ntwo\n").is_empty());
        assert!(soft("> a | b\n> --- | ---\n> c | d\n").is_empty());
        assert_eq!(soft("a | b\n--- | ---\n\npara\nmore\n"), vec![5]);
        assert_eq!(soft("a | b\nc | d\n"), vec![2]);
    }

    #[test]
    fn a_quoted_fence_closes_where_its_quote_ends() {
        assert_eq!(soft("> ```\n> a\n\npara\nmore\n"), vec![5]);
        assert_eq!(soft("> ```\n> a\nlazy\nmore\n"), vec![4]);
        assert!(soft("> ```\n> a\n> b\n> ```\n").is_empty());
        assert!(soft("> > ```\n> > a\n> > b\n").is_empty());
    }

    #[test]
    fn exempt_interiors_are_outside_the_grammar() {
        assert!(soft("```\na\nb\n```\n").is_empty());
        assert!(soft("<!--\na\nb\n-->\n").is_empty());
        assert!(soft("<div>\na\nb\n</div>\n").is_empty());
        assert!(soft("---\ntitle: a\nb: c\n---\n").is_empty());
        assert!(soft("---\ntitle: a\nb: c\n...\n").is_empty());
        assert_eq!(soft("---\ntitle: a\n...\n\nx\ny\n\n---\n"), vec![6]);
        assert!(soft("    code\n    more\n").is_empty());
        assert!(soft("a  \nb\n").is_empty());
        assert!(soft("a\\\nb\n").is_empty());
    }

    #[test]
    fn a_nested_list_continuation_joins_the_innermost_item() {
        assert_eq!(soft("- a\n  - b\n    c\n"), vec![3]);
        assert_eq!(soft("- a\n\n      more\n"), Vec::<usize>::new());
    }

    #[test]
    fn the_join_is_the_gate_s_clean_verdict_and_deletes_no_word() {
        let text = "Intro line\n  continues here.\n\n- item one\n  wraps\n    again\n> quoted\n> more\n\n```\nkeep\nme\n```\n";
        let joined = unwrap(text, &[]);
        assert_eq!(
            joined,
            "Intro line continues here.\n\n- item one wraps again\n> quoted more\n\n```\nkeep\nme\n```\n"
        );
        assert!(soft(&joined).is_empty());
        let words = |s: &str| s.split_whitespace().filter(|w| *w != ">").map(String::from).collect::<Vec<_>>();
        assert_eq!(words(text), words(&joined));
    }

    #[test]
    fn the_join_holds_its_postcondition_over_both_fixture_trees() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for case in ["good", "bad"] {
            let p = root.join("../canon-kit/gate-tests/check-md-unwrapped").join(case).join("doc.md");
            let text = std::fs::read_to_string(&p).expect("fixture");
            for set in [leads(&[]), leads(&["note:"])] {
                assert!(soft_with(&unwrap(&text, &set), &set).is_empty(), "{} {:?}", p.display(), set);
            }
        }
    }

    #[test]
    fn a_declared_lead_opens_a_block_and_the_join_leaves_its_line_alone() {
        let text = "A paragraph.\nnote: a declaration the reader keys on.\n";
        assert_eq!(soft(text), vec![2]);
        assert_eq!(unwrap(text, &[]), "A paragraph. note: a declaration the reader keys on.\n");
        let set = leads(&["note:"]);
        assert!(soft_with(text, &set).is_empty());
        assert_eq!(unwrap(text, &set), text);
        // spec: canon-kit/SPEC.md §check-md-unwrapped — the lead is read after the indentation and
        // the block-quote markers, and it opens a paragraph a later continuation still reds
        assert!(soft_with("A paragraph.\n>   note: indented, quoted.\n", &set).is_empty());
        assert_eq!(soft_with("note: a declaration\nwrapped onto a second line.\n", &set), vec![2]);
        assert_eq!(soft_with(text, &leads(&["ruling:"])), vec![2]);
    }

    #[test]
    fn an_empty_declaration_lead_is_malformed_config() {
        let e = validate_leads(leads(&["note:", ""])).expect_err("empty member");
        assert!(e.contains(LEADS_KNOB) && e.contains("member 2"), "{}", e);
        assert_eq!(validate_leads(leads(&["note:"])).expect("valid"), leads(&["note:"]));
    }
}
