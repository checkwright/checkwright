// spec: guard-kit/SPEC.md §The reader and its views — the PowerShell reader: quoting, comments,
// escapes and separators in PowerShell's grammar, and every other construct read as live.
use super::reader::{Opener, Reader, Ungrouped, View, Word, WordAcc, DQ_MARK, HD_MARK, SQ_MARK};
use super::text;

mod groups;

pub struct PowerShell;

#[derive(Clone, Copy, Default)]
struct Wants {
    sq: bool,
    dq: bool,
    hd: bool,
    hdq: bool,
}

impl Reader for PowerShell {
    fn view(&self, t: &str, view: View) -> Option<String> {
        let w = |sq, dq, hd, hdq| Wants { sq, dq, hd, hdq };
        let wants = match view {
            View::Raw => return Some(t.to_string()),
            View::Dequoted => return dequoted(t),
            View::Body => return Some(String::new()),
            View::Sq => w(true, false, false, false),
            View::Hdq => w(false, false, false, true),
            View::SqHdq => w(true, false, false, true),
            View::SqDqHd => w(true, true, true, false),
            View::SqDqHdq => w(true, true, false, true),
        };
        Some(text::chomp(&scan(t, wants).0).to_string())
    }

    fn bodies(&self, t: &str) -> Vec<String> {
        scan(t, Wants::default()).1.iter().map(|b| text::chomp(b).to_string()).collect()
    }

    fn segments(&self, t: &str) -> Vec<String> {
        split_on(t, COMPOUND_SEPS)
    }

    fn segment_ends(&self, t: &str) -> Vec<String> {
        split_ends(t, COMPOUND_SEPS).1
    }

    fn statements(&self, t: &str) -> Vec<String> {
        split_on(t, &[b"||", b"&&", b";", b"\n"])
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a here-string is a value inside its
    // statement, so no statement carries residue.
    fn residue_statements(&self, t: &str) -> Vec<String> {
        self.statements(t)
    }

    fn pipes(&self, t: &str) -> Vec<String> {
        split_on(t, &[b"|"])
    }

    fn redirect_pairs(&self, t: &str) -> Vec<String> {
        text::grep_o(REDIRECT_RE_SRC, t)
    }

    fn heredoc_openers(&self, _: &str) -> Vec<Opener> {
        Vec::new()
    }

    fn without_heredocs(&self, _: &str) -> Option<String> {
        None
    }

    // spec: guard-kit/SPEC.md §The reader and its views — every skeleton view here blanks a comment.
    fn without_comments(&self, _: &str) -> Option<String> {
        None
    }

    fn ungrouped(&self, t: &str) -> Ungrouped {
        groups::ungrouped(t)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — no wrapper strip is documented for the
    // PowerShell matcher.
    fn harness_view<'a>(&self, seg: &'a str) -> &'a str {
        seg
    }

    fn word_read(&self, t: &str) -> Option<Vec<Vec<Word>>> {
        word_read(t)
    }
}

const COMPOUND_SEPS: &[&[u8]] = &[b"||", b"&&", b";", b"|", b"\n"];

// spec: guard-kit/SPEC.md §The reader and its views — the redirect pair: an operator, blanks, then
// an fd-dup or a target word; PowerShell reserves `<`.
const REDIRECT_RE_SRC: &str = "[1-6*]?>>?[[:space:]]*(&[1-6]|[^[:space:]|;&<>]+)";

// spec: guard-kit/SPEC.md §The reader and its views — a split over a skeleton, the two-character
// separators taken whole; a backtick escapes the byte after it, so that byte separates nothing.
fn split_on(cmd: &str, seps: &[&[u8]]) -> Vec<String> {
    split_ends(cmd, seps).0
}

fn split_ends(cmd: &str, seps: &[&[u8]]) -> (Vec<String>, Vec<String>) {
    let b = cmd.as_bytes();
    let mut segs: Vec<Vec<u8>> = vec![Vec::new()];
    let mut ends: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        let open = segs.last_mut().expect("one segment is always open");
        if b[i] == b'`' {
            open.extend_from_slice(&b[i..(i + 2).min(b.len())]);
            i += 2;
            continue;
        }
        match seps.iter().find(|s| b[i..].starts_with(s)) {
            Some(s) => {
                segs.push(Vec::new());
                ends.push(String::from_utf8_lossy(s).into_owned());
                i += s.len();
            }
            None => {
                open.push(b[i]);
                i += 1;
            }
        }
    }
    (segs.iter().map(|s| String::from_utf8_lossy(s).into_owned()).collect(), ends)
}

// spec: guard-kit/SPEC.md §The reader and its views — a single-quoted span's end, past its closing
// quote; a doubled `''` is one literal quote. `None` when it never closes.
fn sq_end(b: &[u8], from: usize) -> Option<usize> {
    let mut j = from + 1;
    loop {
        let k = j + b.get(j..)?.iter().position(|&c| c == b'\'')?;
        if b.get(k + 1) == Some(&b'\'') {
            j = k + 2;
            continue;
        }
        return Some(k + 1);
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — an expandable span's end: a doubled `""` and
// a backtick-escaped byte do not end it, and a `$(` inside it is not modelled.
fn dq_end(b: &[u8], from: usize) -> Option<usize> {
    let mut j = from + 1;
    loop {
        let k = j + b.get(j..)?.iter().position(|&c| c == b'"' || c == b'`')?;
        if b[k] == b'`' || b.get(k + 1) == Some(&b'"') {
            j = k + 2;
            continue;
        }
        return Some(k + 1);
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — a here-string at `@`: its opener ends its line,
// and its terminator begins a later line after optional blanks. The literal's end, its body, and
// whether it is verbatim; `None` when this `@` opens no terminated here-string.
fn here_string(b: &[u8], at: usize) -> Option<(usize, String, bool)> {
    let q = *b.get(at + 1).filter(|c| matches!(c, b'\'' | b'"'))?;
    let nl = at + 2 + b[at + 2..].iter().position(|&c| c == b'\n')?;
    if !b[at + 2..nl].iter().all(|&c| matches!(c, b' ' | b'\t' | b'\r')) {
        return None;
    }
    let start = nl + 1;
    let mut ls = start;
    while ls <= b.len() {
        let le = b[ls..].iter().position(|&c| c == b'\n').map_or(b.len(), |k| ls + k);
        let lead = b[ls..le].iter().position(|&c| c != b' ' && c != b'\t').unwrap_or(le - ls);
        if b[ls + lead..le].starts_with(&[q, b'@']) {
            let body = if ls > start { &b[start..ls - 1] } else { &b[start..start] };
            return Some((ls + lead + 2, String::from_utf8_lossy(body).into_owned(), q == b'\''));
        }
        if le == b.len() {
            return None;
        }
        ls = le + 1;
    }
    None
}

// spec: guard-kit/SPEC.md §The reader and its views — a `#` opens a line comment only where it
// begins a token.
fn token_start(b: &[u8], i: usize) -> bool {
    i == 0 || matches!(b[i - 1], b'\n' | b' ' | b'\t' | b';' | b'|' | b'(')
}

// spec: guard-kit/SPEC.md §The reader and its views — a comment's extent from `i`, or `None` where no
// comment opens: a line comment runs to its line's end, a block comment through its `#>`.
fn comment_end(b: &[u8], i: usize) -> Option<usize> {
    if b[i] == b'<' && b.get(i + 1) == Some(&b'#') {
        let close = b[i + 2..].windows(2).position(|w| w == b"#>");
        return Some(close.map_or(b.len(), |k| i + 2 + k + 2));
    }
    if b[i] == b'#' && token_start(b, i) {
        return Some(b[i..].iter().position(|&c| c == b'\n').map_or(b.len(), |k| i + k));
    }
    None
}

// spec: guard-kit/SPEC.md §The reader and its views — the skeleton and every here-string body. A
// comment becomes one blank, a wanted class its placeholder, and an unterminated span stays live.
fn scan(cmd: &str, w: Wants) -> (String, Vec<String>) {
    let b = cmd.as_bytes();
    let n = b.len();
    let mut out: Vec<u8> = Vec::with_capacity(n);
    let mut bodies = Vec::new();
    let mut i = 0usize;
    while i < n {
        let c = b[i];
        if c == b'`' {
            out.extend_from_slice(&b[i..(i + 2).min(n)]);
            i += 2;
            continue;
        }
        if let Some(end) = comment_end(b, i) {
            out.push(b' ');
            i = end;
            continue;
        }
        if c == b'@' {
            if let Some((end, body, verbatim)) = here_string(b, i) {
                bodies.push(body);
                if w.hd || (w.hdq && verbatim) {
                    out.extend_from_slice(HD_MARK.as_bytes());
                } else {
                    out.extend_from_slice(&b[i..end]);
                }
                i = end;
                continue;
            }
        }
        let span = match c {
            b'\'' => Some((sq_end(b, i), w.sq, SQ_MARK)),
            b'"' => Some((dq_end(b, i), w.dq, DQ_MARK)),
            _ => None,
        };
        match span {
            Some((None, _, _)) => {
                out.extend_from_slice(&b[i..]);
                i = n;
            }
            Some((Some(end), wanted, mark)) => {
                if wanted {
                    out.extend_from_slice(mark.as_bytes());
                } else {
                    out.extend_from_slice(&b[i..end]);
                }
                i = end;
            }
            None => {
                out.push(c);
                i += 1;
            }
        }
    }
    (String::from_utf8_lossy(&out).into_owned(), bodies)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a quoted span's blanks and separators held as the
// dequoted view's sentinels.
fn sentinel(c: u8) -> u8 {
    match c {
        b' ' => 0x01,
        b'\t' => 0x02,
        b';' => 0x03,
        b'|' => 0x04,
        b'&' => 0x05,
        o => o,
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — a single-quoted span's content, each doubled
// `''` one quote.
fn sq_value(inner: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(inner.len());
    let mut k = 0usize;
    while k < inner.len() {
        v.push(inner[k]);
        k += if inner[k] == b'\'' { 2 } else { 1 };
    }
    v
}

// spec: guard-kit/SPEC.md §The reader and its views — the characters a backtick turns into a
// control character rather than protecting.
const CONTROL_ESCAPES: &[u8] = b"0abefnrtuv";

// spec: guard-kit/SPEC.md §The reader and its views — an expandable span's content, its doubled `""`
// and backtick escapes undone; `None` on an escape that spells a control character.
fn dq_value(inner: &[u8]) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(inner.len());
    let mut k = 0usize;
    while k < inner.len() {
        match inner[k] {
            b'`' => {
                let e = *inner.get(k + 1)?;
                if CONTROL_ESCAPES.contains(&e) {
                    return None;
                }
                v.push(e);
                k += 2;
            }
            b'"' => {
                v.push(b'"');
                k += 2;
            }
            o => {
                v.push(o);
                k += 1;
            }
        }
    }
    Some(v)
}

// spec: guard-kit/SPEC.md §The reader and its views — a word's escape or quoted span at `i`, fed to
// the accumulator face by face, and the offset past it; `i` itself where the byte stands bare, and
// `None` where the read refuses.
fn feed_quoting(b: &[u8], i: usize, acc: &mut WordAcc) -> Option<usize> {
    match b[i] {
        b'`' => {
            let pair = &b[i..(i + 2).min(b.len())];
            if pair[1..].iter().any(|e| *e == b'\n' || CONTROL_ESCAPES.contains(e)) {
                return None;
            }
            acc.piece(pair, &pair[1..], pair);
            Some(i + 2)
        }
        b'\'' => {
            let end = sq_end(b, i)?;
            acc.piece(&b[i..end], &sq_value(&b[i + 1..end - 1]), SQ_MARK.as_bytes());
            Some(end)
        }
        b'"' => {
            let end = dq_end(b, i)?;
            acc.piece(&b[i..end], &dq_value(&b[i + 1..end - 1])?, DQ_MARK.as_bytes());
            Some(end)
        }
        _ => Some(i),
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — one word's array elements, cut at each comma
// that stands bare, each with the word read's three faces; `None` where the word read refuses.
pub fn array_elements(spelling: &str) -> Option<Vec<Word>> {
    let b = spelling.as_bytes();
    let mut acc = WordAcc::new();
    let mut i = 0usize;
    while i < b.len() {
        let next = feed_quoting(b, i, &mut acc)?;
        if next != i {
            i = next;
            continue;
        }
        match b[i] {
            b',' => acc.end_word(),
            c => acc.piece(&[c], &[c], &[c]),
        }
        i += 1;
    }
    Some(acc.finish().into_iter().flatten().collect())
}

// spec: guard-kit/SPEC.md §The rule roster — what a literal write is read by: a word's value and whether a quote
// opens it, a redirect of the output, a pipe, and a statement's or a block's end
#[derive(Debug, PartialEq)]
pub enum Token {
    Word { value: String, quoted: bool },
    Redirect,
    Pipe,
    End,
}

// spec: guard-kit/SPEC.md §The rule roster — an expandable span's text as a write puts it out: a line break and a
// tab spelled by an escape made, any other escape kept as spelled
fn written(inner: &str) -> String {
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match (c, c == '`' || c == '"') {
            ('`', _) => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(q @ ('"' | '\'')) => out.push(q),
                o => out.extend([c].into_iter().chain(o)),
            },
            (_, true) => out.extend(chars.next()),
            _ => out.push(c),
        }
    }
    out
}

// spec: guard-kit/SPEC.md §The rule roster — the tokens of a call whose writes a rule reads, a parenthesis and a
// comma parting two words; `None` on a span that never closes
pub fn write_tokens(raw: &str) -> Option<Vec<Token>> {
    let b = raw.as_bytes();
    let mut out: Vec<Token> = Vec::new();
    let mut word: Option<(String, bool)> = None;
    let mut i = 0usize;
    fn end(word: &mut Option<(String, bool)>, out: &mut Vec<Token>) {
        out.extend(word.take().map(|(value, quoted)| Token::Word { value, quoted }));
    }
    while i < b.len() {
        if let Some(to) = comment_end(b, i) {
            end(&mut word, &mut out);
            i = to;
            continue;
        }
        let span = match b[i] {
            b'\'' => sq_end(b, i).map(|to| Some((to, raw[i + 1..to - 1].replace("''", "'"))))?,
            b'"' => dq_end(b, i).map(|to| Some((to, written(&raw[i + 1..to - 1]))))?,
            b'@' if word.is_none() => here_string(b, i).map(|(to, body, single)| (to, if single { body } else { written(&body.replace('"', "\"\"")) })),
            _ => None,
        };
        if let Some((to, text)) = span {
            word.get_or_insert_with(|| (String::new(), true)).0.push_str(&text);
            i = to;
            continue;
        }
        let c = raw[i..].chars().next()?;
        let pair = matches!(raw.get(i..i + 2), Some("&&" | "||" | ">>"));
        match c {
            ' ' | '\t' | '\r' | ',' | ')' => end(&mut word, &mut out),
            '(' => {
                word = word.filter(|(w, quoted)| *quoted || w != "@" && w != "$");
                end(&mut word, &mut out);
            }
            '>' => {
                let stream = match &word {
                    Some((w, false)) if matches!(w.as_str(), "*" | "1" | "2" | "3" | "4" | "5" | "6") => word.take(),
                    _ => None,
                };
                end(&mut word, &mut out);
                if stream.map_or(true, |(w, _)| w == "*" || w == "1") {
                    out.push(Token::Redirect);
                }
            }
            '\n' if word.is_none() && out.last() == Some(&Token::Pipe) => {}
            '|' if !pair => {
                end(&mut word, &mut out);
                out.push(Token::Pipe);
            }
            ';' | '\n' | '&' | '|' | '{' | '}' => {
                end(&mut word, &mut out);
                out.push(Token::End);
            }
            '`' => {
                let next = raw[i + 1..].chars().next()?;
                if next == '\n' || next == '\r' {
                    end(&mut word, &mut out);
                } else {
                    word.get_or_insert_with(Default::default).0.push(next);
                }
                i += next.len_utf8();
            }
            _ => word.get_or_insert_with(Default::default).0.push(c),
        }
        i += c.len_utf8() + usize::from(pair);
    }
    end(&mut word, &mut out);
    Some(out)
}

// spec: guard-kit/SPEC.md §The reader and its views — the word read, a here-string one `hd`-marked
// piece; `None` where the dequoted view refuses on anything else, on a backtick-continued line, on a
// bare escape that spells a control character, or where the walk and the compound split part.
fn word_read(raw: &str) -> Option<Vec<Vec<Word>>> {
    dequoted_past(raw, true)?;
    let b = text::chomp(raw).as_bytes();
    let mut acc = WordAcc::new();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        let next = feed_quoting(b, i, &mut acc)?;
        if next != i {
            i = next;
            continue;
        }
        if let Some((end, _, _)) = (c == b'@').then(|| here_string(b, i)).flatten() {
            acc.piece(&b[i..end], HD_MARK.as_bytes(), HD_MARK.as_bytes());
            i = end;
            continue;
        }
        if let Some(end) = comment_end(b, i) {
            acc.end_word();
            i = end;
            continue;
        }
        match c {
            b' ' | b'\t' => {
                acc.end_word();
                i += 1;
            }
            _ => match COMPOUND_SEPS.iter().find(|s| b[i..].starts_with(s)) {
                Some(s) => {
                    acc.end_segment();
                    i += s.len();
                }
                None => {
                    acc.piece(&[c], &[c], &[c]);
                    i += 1;
                }
            },
        }
    }
    let read = acc.finish();
    let skel = scan(raw, Wants { sq: true, dq: true, hd: true, hdq: false }).0;
    let segs = split_on(text::chomp(&skel), COMPOUND_SEPS);
    let solid = |s: &str| s.replace([' ', '\t'], "");
    let aligned = segs.len() == read.len()
        && segs.iter().zip(&read).all(|(seg, ws)| {
            solid(seg) == ws.iter().map(|w| solid(&w.live)).collect::<String>()
        });
    aligned.then_some(read)
}

// spec: guard-kit/SPEC.md §The reader and its views — the dequoted view, aligned with the `sq dq hd`
// skeleton: the quotes dropped and their escapes undone. `None` on a here-string, an unterminated
// span, a newline inside quotes, or an escape that spells a control character.
fn dequoted(raw: &str) -> Option<String> {
    dequoted_past(raw, false)
}

// spec: guard-kit/SPEC.md §The reader and its views — the same walk, a here-string held as the `hd` mark and
// a quoted span over several lines held too, rather than refused, where `held` is set: the word read's
// refusal test.
fn dequoted_past(raw: &str, held: bool) -> Option<String> {
    let b = raw.as_bytes();
    let n = b.len();
    let mut out: Vec<u8> = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        let c = b[i];
        if c == b'`' {
            out.extend_from_slice(&b[i..(i + 2).min(n)]);
            i += 2;
            continue;
        }
        if let Some(end) = comment_end(b, i) {
            out.push(b' ');
            i = end;
            continue;
        }
        if let Some((end, _, _)) = (c == b'@').then(|| here_string(b, i)).flatten() {
            if !held {
                return None;
            }
            out.extend_from_slice(HD_MARK.as_bytes());
            i = end;
            continue;
        }
        let content: Vec<u8> = match c {
            b'\'' => {
                let end = sq_end(b, i)?;
                let v = sq_value(&b[i + 1..end - 1]);
                i = end;
                v
            }
            b'"' => {
                let end = dq_end(b, i)?;
                let v = dq_value(&b[i + 1..end - 1])?;
                i = end;
                v
            }
            _ => {
                out.push(c);
                i += 1;
                continue;
            }
        };
        if !held && content.contains(&b'\n') {
            return None;
        }
        out.extend(content.into_iter().map(sentinel));
    }
    Some(text::chomp(&String::from_utf8_lossy(&out)).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guard::bash::Bash;

    fn sk(t: &str) -> String {
        PowerShell.view(t, View::SqDqHd).unwrap()
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the four inert classes in PowerShell's
    // grammar: a doubled quote and a backtick escape keep a span open
    #[test]
    fn each_inert_class_maps_to_its_powershell_span() {
        assert_eq!(sk("echo 'a''; cd x' ; ls"), format!("echo {SQ_MARK} ; ls"));
        assert_eq!(sk("echo \"a`\"; cd x\" ; ls"), format!("echo {DQ_MARK} ; ls"));
        assert_eq!(sk("echo \"a\"\"; cd x\" ; ls"), format!("echo {DQ_MARK} ; ls"));
        assert_eq!(sk("echo 'a'''; cd x'"), format!("echo {SQ_MARK}; cd x'"));
        let verbatim = "@'\n$x; cd y\n'@ | git commit -F -";
        let expandable = "@\"\n$x\n  \"@ | git commit -F -";
        assert_eq!(sk(verbatim), format!("{HD_MARK} | git commit -F -"));
        assert_eq!(sk(expandable), format!("{HD_MARK} | git commit -F -"));
        assert_eq!(PowerShell.view(verbatim, View::SqHdq).unwrap(), format!("{HD_MARK} | git commit -F -"));
        assert_eq!(PowerShell.view(expandable, View::SqHdq).unwrap(), expandable);
        assert_eq!(PowerShell.view("echo 'a' \"b\"", View::Sq).unwrap(), format!("echo {SQ_MARK} \"b\""));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a here-string is one placeholder, opener to
    // terminator, so its statement stays on one skeleton line; no terminator leaves it live
    #[test]
    fn a_here_string_is_one_placeholder_or_none_at_all() {
        let c = "@'\ncd x; rm tracked.md\n'@ | git commit -F -";
        assert_eq!(PowerShell.segments(&sk(c)), vec![HD_MARK.to_string() + " ", " git commit -F -".to_string()]);
        assert_eq!(PowerShell.bodies(c), ["cd x; rm tracked.md"]);
        assert_eq!(PowerShell.bodies("@'\n'@"), [""]);
        assert_eq!(sk("@' trailing\nx\n'@"), format!("@{SQ_MARK}@"));
        assert_eq!(sk("@'\nnever closes"), "@'\nnever closes");
        assert!(PowerShell.heredoc_openers(c).is_empty());
        assert_eq!(PowerShell.residue_statements("a; b | c"), vec!["a", " b | c"]);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a comment is one blank in every skeleton and
    // kept in the raw view; a `#` inside a word opens nothing
    #[test]
    fn a_comment_becomes_one_blank_and_raw_keeps_it() {
        assert_eq!(sk("# cd x; ls"), " ");
        assert_eq!(sk("git status # cd x; ls"), "git status  ");
        assert_eq!(sk("<# cd x; ls\n#> git status"), "  git status");
        assert_eq!(sk("ls a#b;c"), "ls a#b;c");
        assert_eq!(sk("ls;# x"), "ls; ");
        assert_eq!(sk("a<#x#>b"), "a b");
        assert_eq!(PowerShell.view("# cd x; ls", View::Raw).unwrap(), "# cd x; ls");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a backtick escapes the next byte: no span
    // opens, no separator cuts, and a line continues
    #[test]
    fn a_backtick_escape_opens_no_span_and_cuts_no_segment() {
        assert_eq!(PowerShell.segments("git status `; cd x"), vec!["git status `; cd x"]);
        assert_eq!(PowerShell.segments("a `| b"), vec!["a `| b"]);
        assert_eq!(PowerShell.segments("git log `\n --oneline"), vec!["git log `\n --oneline"]);
        assert_eq!(sk("echo `'; cd x"), "echo `'; cd x");
        assert_eq!(sk("echo 'a`'; cd x"), format!("echo {SQ_MARK}; cd x"));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the three splits and the separators they
    // take; a trailing `&` separates nothing
    #[test]
    fn the_splits_cut_on_the_documented_separators() {
        assert_eq!(PowerShell.segments("a||b&&c;d|e\nf"), vec!["a", "b", "c", "d", "e", "f"]);
        assert_eq!(PowerShell.segments("a &"), vec!["a &"]);
        assert_eq!(PowerShell.segment_ends("a||b&&c;d|e\nf`;g"), vec!["||", "&&", ";", "|", "\n"]);
        assert_eq!(PowerShell.statements("a | b;c||d"), vec!["a | b", "c", "d"]);
        assert_eq!(PowerShell.pipes("a | b"), vec!["a ", " b"]);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — PowerShell's redirect operators and no read
    // redirect
    #[test]
    fn the_redirect_pairs_take_powershell_s_operators() {
        assert_eq!(
            PowerShell.redirect_pairs("git status *> out.log 2>&1 3>> x"),
            vec!["*> out.log", "2>&1", "3>> x"]
        );
        assert!(PowerShell.redirect_pairs("sort < in.txt").is_empty());
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the dequoted view undoes each span's own
    // escapes, holds its separators as sentinels, and refuses what it cannot align
    #[test]
    fn the_dequoted_view_undoes_the_escapes_or_refuses() {
        assert_eq!(dequoted("rm 'a''b c'").as_deref(), Some("rm a'b\x01c"));
        assert_eq!(dequoted("rm \"a`\"b\"\"c;\"").as_deref(), Some("rm a\"b\"c\x03"));
        assert_eq!(dequoted("git status `; x").as_deref(), Some("git status `; x"));
        assert_eq!(dequoted("ls # 'x").as_deref(), Some("ls  "));
        assert_eq!(dequoted("@'\nx\n'@"), None);
        assert_eq!(dequoted("echo 'open"), None);
        assert_eq!(dequoted("echo \"a\nb\""), None);
        assert_eq!(dequoted("echo \"a`nb\""), None);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the word read's three faces under
    // PowerShell's quoting, a here-string one piece, and nothing where the dequoted view refuses on
    // anything else or a line is continued
    #[test]
    fn the_word_read_carries_each_word_s_spelling_value_and_live_text() {
        let faces = |t: &str| -> Vec<Vec<(String, String, String)>> {
            let read = word_read(t).unwrap_or_else(|| panic!("{:?} was not read", t));
            read.into_iter().map(|seg| seg.into_iter().map(|w| (w.spelling, w.value, w.live)).collect()).collect()
        };
        let face = |s: &str, v: &str, l: &str| (s.to_string(), v.to_string(), l.to_string());
        assert_eq!(
            faces("del 'it''s.md' \"a`\"b\" # gone"),
            vec![vec![
                face("del", "del", "del"),
                face("'it''s.md'", "it's.md", SQ_MARK),
                face("\"a`\"b\"", "a\"b", DQ_MARK),
            ]]
        );
        assert_eq!(
            faces("rm pre'fix'*.md; ls a` b | wc"),
            vec![
                vec![face("rm", "rm", "rm"), face("pre'fix'*.md", "prefix*.md", &format!("pre{SQ_MARK}*.md"))],
                vec![face("ls", "ls", "ls"), face("a` b", "a b", "a` b")],
                vec![face("wc", "wc", "wc")],
            ]
        );
        assert_eq!(
            faces("@'\nx; y | z\n'@ | wc"),
            vec![vec![face("@'\nx; y | z\n'@", HD_MARK, HD_MARK)], vec![face("wc", "wc", "wc")]]
        );
        assert_eq!(
            faces("git 'stash' push; $h = @\"\na\n\"@"),
            vec![
                vec![face("git", "git", "git"), face("'stash'", "stash", SQ_MARK), face("push", "push", "push")],
                vec![face("$h", "$h", "$h"), face("=", "=", "="), face("@\"\na\n\"@", HD_MARK, HD_MARK)],
            ]
        );
        assert_eq!(word_read("@'\nx\n'@; echo 'open"), None);
        assert_eq!(faces("@'\nx\n'@; echo \"a\nb\"")[1], vec![face("echo", "echo", "echo"), face("\"a\nb\"", "a\nb", DQ_MARK)]);
        assert_eq!(word_read("echo 'open"), None);
        assert_eq!(word_read("git log `\n --oneline"), None);
        assert_eq!(faces("del trac`ked.md a`,b `'x"), vec![vec![
            face("del", "del", "del"),
            face("trac`ked.md", "tracked.md", "trac`ked.md"),
            face("a`,b", "a,b", "a`,b"),
            face("`'x", "'x", "`'x"),
        ]]);
        assert_eq!(word_read("del `tracked.md"), None);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a word parts into elements at a bare comma
    // alone, and an element keeps its own spelling
    #[test]
    fn a_word_parts_into_elements_at_a_bare_comma() {
        let parts = |t: &str| -> Vec<(String, String)> {
            array_elements(t).unwrap().into_iter().map(|w| (w.spelling, w.value)).collect()
        };
        let pair = |s: &str, v: &str| (s.to_string(), v.to_string());
        assert_eq!(parts("a,'b c',,d"), vec![pair("a", "a"), pair("'b c'", "b c"), pair("d", "d")]);
        assert_eq!(parts("'a,b'"), vec![pair("'a,b'", "a,b")]);
        assert_eq!(parts("\"a,b\",c`,d"), vec![pair("\"a,b\"", "a,b"), pair("c`,d", "c,d")]);
        assert_eq!(array_elements("a,'open"), None);
        assert_eq!(array_elements("a,`n"), None);
    }

    // spec: guard-kit/SPEC.md §The rule roster — the words, output redirects, pipes and ends a literal write is
    // read by, a line break made from its escape and any other escape in a span kept as spelled
    #[test]
    fn a_write_is_read_by_its_words_and_its_redirects() {
        let word = |value: &str| Token::Word { value: value.to_string(), quoted: false };
        let quoted = |value: &str| Token::Word { value: value.to_string(), quoted: true };
        let mut wrong = Vec::new();
        for (cmd, tokens) in [
            ("echo tree=a >> b.run", vec![word("echo"), word("tree=a"), Token::Redirect, word("b.run")]),
            ("'tree=a'>b.run", vec![quoted("tree=a"), Token::Redirect, word("b.run")]),
            ("echo x 2>e 1>f *>g", vec![word("echo"), word("x"), word("e"), Token::Redirect, word("f"), Token::Redirect, word("g")]),
            ("\"p=$PID`ntree=a`n\" | sc b.run", vec![quoted("p=$PID\ntree=a\n"), Token::Pipe, word("sc"), word("b.run")]),
            ("\"a`$b\"\"c\"", vec![quoted("a`$b\"c")]),
            ("'a''b' ('c','d')", vec![quoted("a'b"), quoted("c"), quoted("d")]),
            ("ac b.run @'\ntree=a\n'@", vec![word("ac"), word("b.run"), quoted("tree=a")]),
            ("ls # > b.run\nls", vec![word("ls"), Token::End, word("ls")]),
            ("& { ls } && ls || ls", vec![Token::End, Token::End, word("ls"), Token::End, Token::End, word("ls"), Token::End, word("ls")]),
            ("ls |\n wc `\n -l", vec![word("ls"), Token::Pipe, word("wc"), word("-l")]),
            ("ac b`.run tr\"ee\"=a", vec![word("ac"), word("b.run"), word("tree=a")]),
        ] {
            if write_tokens(cmd).as_ref() != Some(&tokens) {
                wrong.push(format!("{cmd:?} -> {:?}", write_tokens(cmd)));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        for open in ["echo 'a", "echo \"a", "echo a`"] {
            assert_eq!(write_tokens(open), None, "{open:?}");
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the harness view is the identity
    #[test]
    fn the_harness_view_strips_nothing() {
        assert_eq!(PowerShell.harness_view("timeout 5 git log"), "timeout 5 git log");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the reader's stated bounds: typographic
    // quotes read live, and an expandable span ends at its first unescaped quote inside `$(`
    #[test]
    fn the_stated_bounds_hold() {
        assert_eq!(sk("echo ‘a; b’"), "echo ‘a; b’");
        assert_eq!(sk("echo \"$(x \"y\")\""), format!("echo {DQ_MARK}y{DQ_MARK}"));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — where the two grammars differ, the same text
    // reads differently through each reader
    #[test]
    fn the_two_readers_part_where_the_grammars_do() {
        let both = |t: &str| (Bash.view(t, View::SqDqHd).unwrap(), sk(t));
        assert_eq!(both("echo 'a''b'"), (format!("echo {SQ_MARK}{SQ_MARK}"), format!("echo {SQ_MARK}")));
        assert_eq!(both("echo \"a\\\"b\"").0, format!("echo {DQ_MARK}"));
        assert_eq!(both("echo \"a\\\"b\"").1, format!("echo {DQ_MARK}b\""));
        assert_eq!(Bash.segments("a `; b").len(), 2);
        assert_eq!(PowerShell.segments("a `; b").len(), 1);
        assert_eq!(Bash.segments("a |& b").len(), 2);
        assert_eq!(PowerShell.segments("a |& b"), vec!["a ", "& b"]);
    }
}
