// spec: canon-kit/SPEC.md §check-md-unwrapped — no paragraph in the governed markdown set is
// broken across physical lines; the block scanner here is the one `--emit md-unwrap` joins by
use crate::exit::Fault;
use crate::spec;

const NAME: &str = "check-md-unwrapped";

// spec: canon-kit/SPEC.md §check-md-unwrapped — one line's verdict: `soft` marks a paragraph continuation,
// `para` any line of paragraph text, `start` one that goes on with no block above it, and `content` is the
// byte offset its text starts at past the quote prefix and the indentation, which is what the join keeps
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub soft: bool,
    pub para: bool,
    pub content: usize,
    pub start: bool,
    pub kind: Kind,
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — what a line is read as: Markdown, text shown as it stands
// (a fence, an indented code block, the front matter) or an HTML block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Code,
    Html,
}

fn indent(s: &str) -> usize {
    column(s, 0)
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the column the text of `s` starts at, where `s` starts at
// column `n`
fn column(s: &str, mut n: usize) -> usize {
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

// spec: canon-kit/SPEC.md §check-md-unwrapped — a backtick opener has no later backtick, or it is a code span
fn fence_open(t: &str) -> Option<(u8, usize)> {
    fence_marker(t).filter(|&(c, n)| c == b'~' || !t[n..].contains('`'))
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
    marker_width(t).is_some()
}

fn marker_width(t: &str) -> Option<usize> {
    let b = t.as_bytes();
    if b.is_empty() {
        return None;
    }
    let after = if matches!(b[0], b'-' | b'*' | b'+') {
        1
    } else {
        let d = b.iter().take_while(|x| x.is_ascii_digit()).count();
        if d == 0 || d > 9 || !matches!(b.get(d), Some(b'.') | Some(b')')) {
            return None;
        }
        d + 1
    };
    matches!(b.get(after), None | Some(b' ') | Some(b'\t')).then_some(after)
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

// spec: canon-kit/SPEC.md §check-md-unwrapped — what an HTML block runs to: one of the closing texts on a
// line, or with none a blank line
type Ends = &'static [&'static str];

const RAW: &[&str] = &["pre", "script", "style", "textarea"];
// path-dialect-exempt: markdown source text, where `</` opens a closing HTML tag
const RAW_ENDS: &[&str] = &["</pre>", "</script>", "</style>", "</textarea>"];
const BLOCKS: &[&str] = &[
    "address", "article", "aside", "base", "basefont", "blockquote", "body", "caption", "center", "col", "colgroup", "dd", "details",
    "dialog", "dir", "div", "dl", "dt", "fieldset", "figcaption", "figure", "footer", "form", "frame", "frameset", "h1", "h2", "h3",
    "h4", "h5", "h6", "head", "header", "hr", "html", "iframe", "legend", "li", "link", "main", "menu", "menuitem", "nav", "noframes",
    "ol", "optgroup", "option", "p", "param", "section", "source", "summary", "table", "tbody", "td", "tfoot", "th", "thead", "title",
    "tr", "track", "ul",
];

// spec: canon-kit/SPEC.md §check-md-unwrapped — the HTML block a line that is led by a tag opens. A tag of
// another name opens one only where it stands alone on its line and ends no paragraph
fn html_block(t: &str, continues: bool) -> Option<Ends> {
    if t.starts_with("<!--") {
        return Some(&["-->"]);
    }
    // path-dialect-exempt: markdown source text, where `</` opens a closing HTML tag
    let (closes, rest) = t[1..].strip_prefix('/').map_or((false, &t[1..]), |r| (true, r));
    let len = rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(rest.len());
    let name = rest[..len].to_ascii_lowercase();
    let whole = rest[len..].chars().next().map_or(true, |c| c.is_whitespace() || matches!(c, '>' | '/'));
    if whole && !closes && RAW.contains(&name.as_str()) {
        return Some(RAW_ENDS);
    }
    let alone = || !continues && tag(t).is_some_and(|(_, n)| t[n..].trim().is_empty());
    (whole && BLOCKS.contains(&name.as_str()) || alone()).then_some(&[])
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the block left open after `line` of it
fn html_after(ends: Ends, line: &str) -> Option<Ends> {
    let line = line.to_ascii_lowercase();
    (!ends.iter().any(|e| line.contains(e))).then_some(ends)
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the HTML tag `t` opens with: its `name=` and `id=` values
// and its length. No part but a quoted value holds a `<`, so a stray one is given up at the next
pub(crate) fn tag(t: &str) -> Option<(Vec<&str>, usize)> {
    // path-dialect-exempt: markdown source text, where `</` opens a closing HTML tag
    let mut i = 1 + usize::from(t[1..].starts_with('/'));
    if !t[i..].starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut out = Vec::new();
    i += t[i..].find(|c: char| !c.is_ascii_alphanumeric() && c != '-')?;
    if !t[i..].starts_with(|c: char| c.is_whitespace() || matches!(c, '>' | '/')) {
        return None;
    }
    loop {
        i += t[i..].find(|c: char| !c.is_whitespace() && c != '/')?;
        if t[i..].starts_with('>') {
            return Some((out, i + 1));
        }
        let name = &t[i..i + t[i..].find(|c: char| c.is_whitespace() || matches!(c, '=' | '<' | '>' | '/'))?];
        i += name.len();
        let eq = i + t[i..].find(|c: char| !c.is_whitespace())?;
        if t[eq..].starts_with('<') {
            return None;
        }
        if !t[eq..].starts_with('=') {
            continue;
        }
        i = eq + 1 + t[eq + 1..].find(|c: char| !c.is_whitespace())?;
        let quote = t[i..].chars().next().filter(|c| matches!(c, '"' | '\''));
        i += usize::from(quote.is_some());
        let len = t[i..].find(|c: char| quote.map_or(c.is_whitespace() || matches!(c, '<' | '>'), |q| c == q))?;
        if matches!(name.to_ascii_lowercase().as_str(), "name" | "id") && len > 0 {
            out.push(&t[i..i + len]);
        }
        i += len + usize::from(quote.is_some());
    }
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — an open fence: its character and run length, its quote
// depth, and the column a line must reach to stay in it, that of the list item holding it
struct Fence {
    marker: (u8, usize),
    depth: usize,
    col: usize,
}

impl Fence {
    // spec: canon-kit/SPEC.md §check-md-unwrapped — `None` past the fence's end, else whether it goes on.
    // A quoted one ends where its quote depth drops
    fn goes_on(&self, line: &str) -> Option<bool> {
        let (got, at) = strip_quotes_upto(line, self.depth);
        let t = line[at..].trim_matches([' ', '\t']);
        let ind = indent(&line[at..]);
        if got != self.depth || ind < self.col && !t.is_empty() {
            return None;
        }
        let (c, n) = self.marker;
        Some(!(ind < self.col + 4 && t.len() >= n && t.bytes().all(|b| b == c)))
    }
}

// spec: canon-kit/SPEC.md §check-md-unwrapped — the block scanner, a CommonMark subset: one
// verdict per input line, in order
pub fn scan(text: &str, leads: &[String]) -> Vec<Line> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    let mut fence: Option<Fence> = None;
    // spec: canon-kit/SPEC.md §check-md-unwrapped — the open HTML block and its quote depth, and whether
    // a tag has led a line since the last blank one, which leaves none of the lines after it a paragraph's
    let mut html: Option<(Ends, usize)> = None;
    let mut tagged = false;
    let mut para: Option<usize> = None;
    // spec: canon-kit/SPEC.md §check-md-unwrapped — the open list items, each by its quote depth and the
    // column its content starts at
    let mut items: Vec<(usize, usize)> = Vec::new();
    let mut exempt_next = false;
    let start = spec::front_matter_span(&lines);
    out.extend((0..start).map(|_| Line { soft: false, para: false, content: 0, start: true, kind: Kind::Code }));
    let mut table = Table::default();
    for (i, line) in lines.iter().enumerate().skip(start) {
        let (depth, qat) = strip_quotes(line);
        let body = &line[qat..];
        let ind = indent(body);
        let t = body.trim_start_matches([' ', '\t']);
        let content = line.len() - t.len();
        let mut verdict = Line { soft: false, para: false, content, start: true, kind: Kind::Text };
        if let Some(open) = fence.as_ref().and_then(|f| f.goes_on(line)) {
            fence = fence.filter(|_| open);
            out.push(Line { kind: Kind::Code, ..verdict });
            continue;
        }
        fence = None;
        let inside = |d: usize, col: usize| depth >= d && (t.is_empty() || indent(&line[strip_quotes_upto(line, d).1..]) >= col);
        let kept = items.iter().take_while(|&&(d, col)| inside(d, col)).count();
        let base = items[..kept].last().filter(|i| i.0 == depth).map_or(0, |i| i.1);
        let deep = ind >= base + 4;
        let blank = |d: usize| line[strip_quotes_upto(line, d).1..].trim().is_empty();
        if let Some((ends, d)) = html.filter(|h| depth >= h.1 && kept == items.len() && !(h.0.is_empty() && blank(h.1))) {
            html = html_after(ends, line).map(|e| (e, d));
            out.push(Line { start: false, kind: Kind::Html, ..verdict });
            continue;
        }
        html = None;
        let row = table.row(&lines, i, depth, t);
        if t.is_empty() {
            para = None;
            exempt_next = false;
            tagged = false;
            out.push(verdict);
            continue;
        }
        let continues = para.is_some_and(|d| depth <= d);
        let code = deep && !continues;
        let underline = continues && setext(t, ind);
        let opens = !code
            && (underline
                || is_atx(t)
                || fence_open(t).is_some()
                || t.starts_with('|')
                || row
                || is_rule(t)
                || is_list_marker(t)
                || is_html_start(t)
                || is_link_def(t)
                || is_declared_lead(t, leads));
        let quote_start = para.is_some_and(|d| depth > d);
        if continues && !opens && !quote_start {
            verdict.soft = !exempt_next && !tagged;
            verdict.para = !tagged;
            verdict.start = false;
            exempt_next = hard_break(line);
            out.push(verdict);
            continue;
        }
        exempt_next = false;
        para = None;
        items.truncate(kept);
        if code {
            out.push(Line { kind: Kind::Code, ..verdict });
            continue;
        }
        if let Some(marker) = fence_open(t) {
            fence = Some(Fence { marker, depth, col: if deep { ind } else { base } });
            verdict.kind = Kind::Code;
            table.close();
        } else if is_html_start(t) {
            table.close();
            tagged |= deep || !t.starts_with("<!--");
            if let Some(ends) = html_block(t, continues).filter(|_| !deep) {
                html = html_after(ends, t).map(|e| (e, depth));
                verdict.kind = Kind::Html;
            } else {
                verdict.start = !continues;
                para = Some(depth);
            }
        } else if is_list_marker(t) && !is_rule(t) && !underline {
            let (mut rest, mut at, mut col) = (t, ind, base);
            while let Some(w) = marker_width(rest).filter(|_| at < col + 4) {
                let after = column(&rest[w..], at + w);
                rest = rest[w..].trim_start_matches([' ', '\t']);
                col = if rest.is_empty() || after > at + w + 4 { at + w + 1 } else { after };
                at = after;
                items.push((depth, col));
            }
            if at >= col + 4 && !deep && !rest.is_empty() {
                verdict.kind = Kind::Code;
            } else if let Some(ends) = is_html_start(rest).then(|| html_block(rest, false)).flatten().filter(|_| !deep) {
                html = html_after(ends, rest).map(|e| (e, depth));
                verdict.kind = Kind::Html;
            } else if let Some(marker) = fence_open(rest).filter(|_| !deep) {
                fence = Some(Fence { marker, depth, col });
                verdict.kind = Kind::Code;
            } else {
                para = Some(depth);
                exempt_next = hard_break(line);
                verdict.para = !tagged;
            }
        } else if !(underline || is_atx(t) || t.starts_with('|') || row || is_rule(t) || is_link_def(t)) {
            para = Some(depth);
            exempt_next = hard_break(line);
            verdict.para = !tagged;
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
    fn a_fence_ends_with_its_list_item_and_opens_on_the_marker_line() {
        assert!(soft("- ```sh\n  a\n  b\n\n  c\n  ```\n").is_empty());
        assert_eq!(soft("- x\n  ```\n  a\n  b\n\npara\nmore\n"), vec![7]);
        assert_eq!(soft("```\n    ```\na\nb\n```\nc\nd\n"), vec![7]);
        assert_eq!(soft("``` a`b\nc\n"), vec![2]);
    }

    #[test]
    fn a_tag_leaves_the_lines_to_the_next_blank_one_unread() {
        assert!(soft("<b>a</b> b\nc\n- d\n  e\n").is_empty());
        assert!(soft("a\n<https://example.com>\nb\n").is_empty());
        assert!(soft("<div\n  id=\"a\"\n>\na\nb\n").is_empty());
        assert_eq!(soft("<!-- a -->\nb\nc\n"), vec![3]);
        assert!(soft("<pre>\na\n\nb\nc\n</pre>\nd\n").is_empty());
        assert_eq!(soft("- <div>\n  a\n\n  b\n  c\n"), vec![5]);
    }

    #[test]
    fn code_is_indented_from_its_list_item() {
        let code = |text: &str| scan(text, &[]).iter().enumerate().filter(|(_, v)| v.kind == Kind::Code).map(|(i, _)| i + 1).collect::<Vec<_>>();
        assert_eq!(code("- a\n\n      code\n\n    text\n\n    - text\n"), vec![3]);
        assert_eq!(code("10. a\n\n    text\n\n        code\n"), vec![5]);
        assert_eq!(code("- a\n\nb\n\n    code\n"), vec![5]);
        assert_eq!(code("-     code\n\n- 1) ```\n     code\n\n> - a\n>\n>       code\n"), vec![1, 3, 4, 5, 8]);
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
