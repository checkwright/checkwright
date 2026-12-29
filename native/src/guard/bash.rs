// spec: guard-kit/SPEC.md §The shell guard — the bash reader: the one holder of the normalizer,
// the splitters, the redirect scan and the harness view, which the rules, the `scan-prompts` ranker
// and `--emit-compare-settings-allow` all call.
use super::reader::{Opener, Reader, Ungrouped, View, Word, WordAcc, DQ_MARK, HD_MARK, SQ_MARK};
use super::text::{self, is_space, trim_start};
use crate::ere::EreError;
use std::borrow::Cow;

mod cond;
mod covers;
mod groups;
mod start;

use start::{Mark, Starts, Told};

pub struct Bash;

impl Reader for Bash {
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
        Some(text::chomp(&skeleton(t, wants)).to_string())
    }

    fn bodies(&self, t: &str) -> Vec<String> {
        scan(t, Wants::default()).2.iter().map(|b| text::chomp(b).to_string()).collect()
    }

    fn segments(&self, t: &str) -> Vec<String> {
        split_compound(t)
    }

    fn segment_ends(&self, t: &str) -> Vec<String> {
        split_ends(t, COMPOUND_SEPS).1
    }

    fn statements(&self, t: &str) -> Vec<String> {
        statements(t)
    }

    fn residue_statements(&self, t: &str) -> Vec<String> {
        residue_statements(t)
    }

    fn pipes(&self, t: &str) -> Vec<String> {
        split_on(t, &[b"|", b"\n"])
    }

    fn redirect_pairs(&self, t: &str) -> Vec<String> {
        text::grep_o(REDIRECT_RE_SRC, t)
    }

    fn heredoc_openers(&self, t: &str) -> Vec<Opener> {
        line_openers(t)
    }

    fn without_heredocs(&self, t: &str) -> Option<String> {
        without_heredocs(t)
    }

    fn without_comments(&self, t: &str) -> Option<String> {
        without_comments(t)
    }

    fn mutes(&self, t: &str) -> bool {
        uncommented(t).is_some_and(|(_, certain)| !certain)
    }

    fn ungrouped(&self, t: &str) -> Ungrouped {
        groups::ungrouped(t)
    }

    fn harness_view<'a>(&self, seg: &'a str) -> &'a str {
        harness_view(seg)
    }

    fn word_read(&self, t: &str) -> Option<Vec<Vec<Word>>> {
        word_read(t)
    }
}

const COMPOUND_SEPS: &[&[u8]] = &[b"||", b"&&", b"|&", b";", b"|", b"\n"];

// spec: guard-kit/SPEC.md §The shell guard — the compound split: one segment per line, split on
// the harness's statement separators. `||`, `&&` and `|&` are tested before `|`, the leftmost-longest
// alternation a `sed -E` gives for free and a scanner must spell.
pub fn split_compound(cmd: &str) -> Vec<String> {
    split_on(cmd, COMPOUND_SEPS)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the statement split, where a pipe is not a boundary.
pub fn statements(cmd: &str) -> Vec<String> {
    split_on(cmd, &[b"||", b"&&", b";", b"\n"])
}

fn split_on(cmd: &str, seps: &[&[u8]]) -> Vec<String> {
    split_ends(cmd, seps).0
}

fn split_ends(cmd: &str, seps: &[&[u8]]) -> (Vec<String>, Vec<String>) {
    let b = cmd.as_bytes();
    let mut segs: Vec<Vec<u8>> = vec![Vec::new()];
    let mut ends: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        match seps.iter().find(|s| b[i..].starts_with(s)) {
            Some(s) if escapable(s[0]) && escaped(b, i) => {
                let open = segs.last_mut().expect("one segment is always open");
                if s[0] == b'\n' {
                    open.pop();
                } else {
                    open.push(b[i]);
                }
                i += 1;
            }
            Some(s) => {
                segs.push(Vec::new());
                ends.push(String::from_utf8_lossy(s).into_owned());
                i += s.len();
            }
            None => {
                segs.last_mut().expect("one segment is always open").push(b[i]);
                i += 1;
            }
        }
    }
    (segs.iter().map(|s| String::from_utf8_lossy(s).into_owned()).collect(), ends)
}

// spec: guard-kit/SPEC.md §The reader and its views — the escaped separator; `&&` stays bytewise, and
// a continued line drops its backslash-newline so no segment carries a newline a word reader stops at.
fn escapable(c: u8) -> bool {
    matches!(c, b';' | b'|' | b'\n')
}

fn escaped(b: &[u8], i: usize) -> bool {
    b[..i].iter().rev().take_while(|&&c| c == b'\\').count() % 2 == 1
}

// spec: guard-kit/SPEC.md §The generic ruleset — the heredoc openers of one line as the terminator scan
// reads them, which looks from any `<` and so also finds the `<<` a herestring's second `<` begins; a
// placeholder there is a word, so a quoted herestring opens one as a bare-word herestring does.
fn line_openers(line: &str) -> Vec<Opener> {
    let b = line.as_bytes();
    let mut starts = Starts::default();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        starts.enter(b, i);
        match heredoc_header(&b[i..]).filter(|_| starts.opens(i)) {
            Some((len, term, quoted)) => {
                starts.opener();
                out.push(Opener {
                    text: line[i..i + len].to_string(),
                    term: String::from_utf8_lossy(&term).into_owned(),
                    literal: quoted,
                    herestring: i > 0 && b[i - 1] == b'<',
                });
                i += len;
            }
            None if b[i] == b'\\' => {
                if b.get(i + 1) != Some(&b'\n') {
                    starts.quoted(i);
                }
                i += PAIR;
            }
            None => {
                starts.bare(b, i);
                i += 1;
            }
        }
    }
    out
}

// spec: guard-kit/SPEC.md §The generic ruleset — each statement of a skeleton followed by the residue
// its own openers produce; a line whose openers sit in more than one statement attributes its residue
// to none. A line is read with every line a backslash joins to it.
pub fn residue_statements(s: &str) -> Vec<String> {
    let lines = split_on(s, &[b"\n"]);
    let at = |i: usize| lines.get(i).map_or("", String::as_str);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i].as_str();
        i += 1;
        let mut residue = String::new();
        for t in line_openers(line).into_iter().filter(|o| !o.herestring).map(|o| o.term) {
            let mut next = at(i);
            if trim_start(next) == HD_MARK {
                residue.push('\n');
                residue.push_str(next);
                i += 1;
                next = at(i);
            }
            if trim_start(next) != t {
                break;
            }
            residue.push('\n');
            residue.push_str(next);
            i += 1;
        }
        let parts = statements(line);
        let carries = |part: &str| part.contains("<<") && !line_openers(part).is_empty();
        let carriers = parts.iter().filter(|p| carries(p)).count();
        for part in parts {
            if part.bytes().all(is_space) {
                continue;
            }
            if carriers == 1 && carries(&part) {
                out.push(format!("{}{}", part, residue));
            } else {
                out.push(part);
            }
        }
    }
    out
}

// spec: guard-kit/SPEC.md §The shell guard — the four inert classes the normalizer takes
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Wants {
    pub sq: bool,
    pub dq: bool,
    pub hd: bool,
    pub hdq: bool,
}

// spec: guard-kit/SPEC.md §The shell guard — the harness view's word cursor: the head word and
// the blanks after it, over a slice that never carries leading blanks.
struct Words<'a>(&'a str);

impl<'a> Words<'a> {
    fn peek(&self) -> Option<&'a str> {
        if self.0.is_empty() {
            return None;
        }
        let i = self.0.bytes().position(is_space).unwrap_or(self.0.len());
        Some(&self.0[..i])
    }

    fn pop(&mut self) -> Option<&'a str> {
        let w = self.peek()?;
        self.0 = trim_start(&self.0[w.len()..]);
        Some(w)
    }
}

fn glued(w: &str, prefix: &str) -> bool {
    w.len() > prefix.len() && w.starts_with(prefix)
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

fn is_int(w: &str) -> bool {
    is_digits(w.strip_prefix(['+', '-']).unwrap_or(w))
}

// spec: guard-kit/SPEC.md §The shell guard — `timeout`'s one duration word:
// `^([0-9]+\.?[0-9]*|\.[0-9]+)[smhd]?$`.
fn is_duration(w: &str) -> bool {
    let n = w.strip_suffix(['s', 'm', 'h', 'd']).unwrap_or(w);
    if let Some(frac) = n.strip_prefix('.') {
        return is_digits(frac);
    }
    let int = n.bytes().take_while(u8::is_ascii_digit).count();
    if int == 0 {
        return false;
    }
    let rest = &n[int..];
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    rest.is_empty() || is_digits(rest)
}

fn walk_timeout(cur: &mut Words) -> bool {
    while let Some(w) = cur.peek() {
        match w {
            "--preserve-status" | "--foreground" | "-v" | "--verbose" => {
                cur.pop();
            }
            "-s" | "-k" | "--signal" | "--kill-after" => {
                cur.pop();
                if cur.pop().is_none() {
                    return false;
                }
            }
            _ if glued(w, "-s") || glued(w, "-k") || glued(w, "--signal=")
                || glued(w, "--kill-after=") =>
            {
                cur.pop();
            }
            _ => break,
        }
    }
    cur.pop().is_some_and(is_duration)
}

// spec: guard-kit/SPEC.md §The shell guard — `nice`'s glued adjustments:
// `^(-n[+-]?|--adjustment=[+-]?|-)[0-9]+$`.
fn walk_nice(cur: &mut Words) -> bool {
    while let Some(w) = cur.peek() {
        if w == "-n" {
            cur.pop();
            if !cur.pop().is_some_and(is_int) {
                return false;
            }
        } else if w
            .strip_prefix("-n")
            .or_else(|| w.strip_prefix("--adjustment="))
            .is_some_and(is_int)
            || w.strip_prefix('-').is_some_and(is_digits)
        {
            cur.pop();
        } else {
            break;
        }
    }
    true
}

fn walk_stdbuf(cur: &mut Words) -> bool {
    while let Some(w) = cur.peek() {
        match w {
            "-i" | "-o" | "-e" => {
                cur.pop();
                if cur.pop().is_none() {
                    return false;
                }
            }
            _ if glued(w, "-i") || glued(w, "-o") || glued(w, "-e") || glued(w, "--input=")
                || glued(w, "--output=") || glued(w, "--error=") =>
            {
                cur.pop();
            }
            _ => break,
        }
    }
    true
}

// spec: guard-kit/SPEC.md §The shell guard — a leading assignment:
// `^[A-Za-z_][A-Za-z0-9_]*\+?=[^"']*$`.
fn is_assignment(w: &str) -> bool {
    let Some((name, value)) = w.split_once('=') else {
        return false;
    };
    let b = name.strip_suffix('+').unwrap_or(name).as_bytes();
    !b.is_empty()
        && (b[0].is_ascii_alphabetic() || b[0] == b'_')
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        && !value.contains(['"', '\''])
}

// spec: guard-kit/SPEC.md §The shell guard — the harness view: a segment as the permission
// matcher reads it, its documented leading wrappers stripped from the head repeatedly. An option a
// wrapper's walk does not recognize, or a wrapper left with nothing to wrap, stops the strip there.
pub fn harness_view(seg: &str) -> &str {
    let mut rest = trim_start(seg);
    loop {
        let mut cur = Words(rest);
        let Some(head) = cur.pop() else { break };
        let walked = match head {
            "time" => {
                if cur.peek() == Some("-p") {
                    cur.pop();
                }
                true
            }
            "timeout" => walk_timeout(&mut cur),
            "nice" => walk_nice(&mut cur),
            "stdbuf" => walk_stdbuf(&mut cur),
            "nohup" | "builtin" | "noglob" | "command" | "xargs" => true,
            h => is_assignment(h),
        };
        match cur.peek() {
            Some(w) if walked && !w.starts_with('-') => rest = cur.0,
            _ => break,
        }
    }
    rest
}

// spec: guard-kit/SPEC.md §The shell guard — a heredoc opener, anchored: its length, its delimiter with
// the quotes removed, and whether the delimiter holds one, which makes the body literal
fn heredoc_header(s: &[u8]) -> Option<(usize, Vec<u8>, bool)> {
    let after = past_joins(past_joins(s.strip_prefix(b"<")?).strip_prefix(b"<")?);
    let mut word = after.strip_prefix(b"-").unwrap_or(after);
    while blank(word.first()) || word.starts_with(b"\\\n") {
        word = past_joins(&word[usize::from(blank(word.first()))..]);
    }
    let (len, term, quoted) = delimiter(word)?;
    Some((s.len() - word.len() + len, term, quoted))
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of a here-string's operator, anchored, with the
// joined lines inside it
fn herestring_len(s: &[u8]) -> Option<usize> {
    let mut rest = s;
    for _ in 0..3 {
        rest = past_joins(rest).strip_prefix(b"<")?;
    }
    Some(s.len() - rest.len())
}

// spec: guard-kit/SPEC.md §The reader and its views — the text behind each joined line, a backslash and its
// newline, that opens it
fn past_joins(mut s: &[u8]) -> &[u8] {
    while let Some(after) = s.strip_prefix(b"\\\n") {
        s = after;
    }
    s
}

const DELIMITER_MAX: usize = 1024;

// spec: guard-kit/SPEC.md §The reader and its views — a delimiter is the whole shell word, its quotes removed and
// an expansion in it kept as its text; one that opens no word, that does not close, or that mixes a
// quote with an expansion holding one is unread, and one is empty only where a quote wrote it
fn delimiter(s: &[u8]) -> Option<(usize, Vec<u8>, bool)> {
    let s = &s[..s.len().min(DELIMITER_MAX)];
    let (mut term, mut quoted, mut held) = (Vec::new(), false, false);
    let mut i = 0usize;
    while let Some(&c) = s.get(i) {
        let next = s.get(i + 1);
        let quote = if c == b'$' { past_continuations(s, i + 1) } else { i };
        match c {
            b' ' | b'\t' | b'\n' | b';' | b'&' | b'|' | b'<' | b'>' | b'(' | b')' => break,
            b'#' if i == 0 => return None,
            b'\\' => {
                if next != Some(&b'\n') {
                    quoted = true;
                    term.push(*next.unwrap_or(&c));
                }
                i += PAIR;
            }
            b'\'' => {
                let k = s[i + 1..].iter().position(|&c| c == b'\'')?;
                quoted = true;
                term.extend_from_slice(&s[i + 1..i + 1 + k]);
                i += k + 2;
            }
            b'$' if s.get(quote) == Some(&b'\'') && live_dollar(s, quote) => {
                let k = ansi_c_close(&s[quote + 1..])?;
                quoted = true;
                term.extend(ansi_c(&s[quote + 1..quote + 1 + k])?);
                i = quote + k + PAIR;
            }
            b'$' if s.get(quote) == Some(&b'"') && live_dollar(s, quote) => i = quote,
            b'"' => {
                quoted = true;
                i += 1;
                loop {
                    match (*s.get(i)?, s.get(i + 1)) {
                        (b'"', _) => break,
                        (b'\\', Some(b'\n')) => i += PAIR,
                        (b'\\', Some(&e)) if b"$`\"\\".contains(&e) => {
                            term.push(e);
                            i += PAIR;
                        }
                        _ => {
                            let n = expansion_extent(s, i)?.unwrap_or(1);
                            held |= n > 1 && has_quote(&s[i..i + n]);
                            term.extend_from_slice(&s[i..i + n]);
                            i += n;
                        }
                    }
                }
                i += 1;
            }
            _ => {
                let n = expansion_extent(s, i)?.unwrap_or(1);
                held |= n > 1 && has_quote(&s[i..i + n]);
                term.extend_from_slice(&s[i..i + n]);
                i += n;
            }
        }
    }
    ((quoted || !term.is_empty()) && i < DELIMITER_MAX && !(quoted && held)).then(|| (i.min(s.len()), term, quoted))
}

fn has_quote(s: &[u8]) -> bool {
    s.iter().any(|c| matches!(c, b'"' | b'\'' | b'\\'))
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of the bracketed expansion that opens here: the
// outer `None` where it does not close, the inner where none opens
fn expansion_extent(s: &[u8], i: usize) -> Option<Option<usize>> {
    match (s[i], s.get(i + 1)) {
        (b'`', _) => Some(Some(1 + s[i + 1..].iter().position(|&c| c == b'`')? + 1)),
        (b'$', Some(&open @ (b'(' | b'{' | b'['))) if live_dollar(s, i + 1) => Some(Some(closer(s, i + 1, open)? + 1 - i)),
        _ => Some(None),
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — where the bracket at `i` closes, quoted text passed over
fn closer(b: &[u8], i: usize, open: u8) -> Option<usize> {
    let close = match open {
        b'(' => b')',
        b'{' => b'}',
        _ => b']',
    };
    let (mut at, mut depth) = (i, 0usize);
    while let Some(&c) = b.get(at) {
        match c {
            b'\\' => at += 1,
            b'\'' if live_dollar(b, at) => at += 1 + ansi_c_close(&b[at + 1..])?,
            b'\'' => at += 1 + b[at + 1..].iter().position(|&c| c == b'\'')?,
            b'"' => at = dq_span(b, at)?.0,
            _ if c == open => depth += 1,
            _ if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
        at += 1;
    }
    None
}

// spec: guard-kit/SPEC.md §The shell guard — a heredoc opener takes the fd digit run before its `<<`
// when that run opens its word, as `3<<EOF` names fd 3; a run closing a longer word stays that word's
fn fd_start(b: &[u8], at: usize) -> usize {
    let s = at - b[..at].iter().rev().take_while(|c| c.is_ascii_digit()).count();
    let opens = s == 0 || is_space(b[s - 1]) || matches!(b[s - 1], b';' | b'&' | b'|' | b'(' | b'\n');
    if s < at && opens {
        s
    } else {
        at
    }
}

enum State {
    None,
    Sq,
    AnsiC,
    Dq,
}

// spec: guard-kit/SPEC.md §The shell guard — the normalizer, the whole machinery
pub fn skeleton(cmd: &str, w: Wants) -> String {
    scan(cmd, w).0
}

// spec: guard-kit/SPEC.md §scan-prompts — each heredoc body with its terminator line, as byte ranges
// of the command: the extent the skeleton's `hd` arm blanks, which the ranker's grant test drops
pub fn heredoc_extents(cmd: &str) -> Vec<std::ops::Range<usize>> {
    scan(cmd, Wants::default()).1
}

// spec: guard-kit/SPEC.md §The generic ruleset — the command with each heredoc's opener, body and
// terminator line dropped, as rule `grant_path_slot` reads a heredoc-fed call; `None` where it opens none
pub fn without_heredocs(cmd: &str) -> Option<String> {
    let (_, extents, _, openers) = scan(cmd, Wants::default());
    if openers.is_empty() {
        return None;
    }
    let mut cuts = [openers, extents].concat();
    cuts.sort_by_key(|r| r.start);
    let mut out = String::with_capacity(cmd.len());
    let mut at = 0usize;
    for r in cuts {
        out.push_str(&cmd[at..r.start.max(at)]);
        at = at.max(r.end);
    }
    out.push_str(&cmd[at..]);
    Some(text::chomp(&out).to_string())
}

type Scanned = (String, Vec<std::ops::Range<usize>>, Vec<String>, Vec<std::ops::Range<usize>>);

// spec: guard-kit/SPEC.md §The reader and its views — the command with every comment dropped, each line's
// newline kept, or each muted where a `#` stands past the walk's end; `None` where that is the command as it is,
// or where it names an alias
pub fn without_comments(cmd: &str) -> Option<String> {
    uncommented(cmd).map(|(kept, _)| kept)
}

fn uncommented(cmd: &str) -> Option<(String, bool)> {
    let (found, end) = comments(cmd);
    if found.is_empty() || names_an_alias(cmd) {
        return None;
    }
    let certain = !cmd[end..].contains('#');
    let mut kept = String::with_capacity(cmd.len());
    let mut from = 0;
    for r in found {
        kept.push_str(&cmd[from..r.start]);
        if !certain {
            kept.push_str(&muted(&cmd[r.clone()]));
        }
        from = r.end;
    }
    kept.push_str(&cmd[from..]);
    (kept != cmd).then_some((kept, certain))
}

// spec: guard-kit/SPEC.md §The reader and its views — a kept comment's text with a blank for each mark that would
// act on the lines below it: a quote it leaves open, a backslash at its end and a `<<`
fn muted(comment: &str) -> String {
    let b = comment.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        let close = match c {
            b'\\' => b.get(i + 1).map(|_| i + 1),
            b'"' => dq_span(b, i).map(|(k, ..)| k),
            b'\'' if live_dollar(b, i) => ansi_c_close(&b[i + 1..]).map(|k| i + 1 + k),
            b'\'' => b[i + 1..].iter().position(|&c| c == b'\'').map(|k| i + 1 + k),
            _ => Some(i),
        };
        out[i] = close.map_or(b' ', |_| c);
        i = close.unwrap_or(i) + 1;
    }
    for i in (1..b.len()).filter(|&i| b[i - 1..=i] == *b"<<") {
        (out[i - 1], out[i]) = (b' ', b' ');
    }
    String::from_utf8_lossy(&out).into_owned()
}

// spec: guard-kit/SPEC.md §The reader and its views — each comment the walk is certain of, and the byte
// it ends at
fn comments(cmd: &str) -> (Vec<std::ops::Range<usize>>, usize) {
    let mut walk = CommentWalk::over(cmd);
    while walk.at < cmd.len() && walk.step().is_some() {}
    (walk.found, walk.at)
}

// spec: guard-kit/SPEC.md §The reader and its views — whether the word `alias`, or the array bash keeps
// its aliases in, stands anywhere in the command once its quotes and escapes are out; the escapes of a
// `$'…'` are read as text and as what they spell, and one that ends its span early counts as a name
fn names_an_alias(cmd: &str) -> bool {
    let joined = cmd.replace("\\\n", "");
    let named = |s: &str| {
        let bare = s.replace("$'", "'").replace("$\"", "\"").replace(['\\', '\'', '"'], "");
        bare.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == "alias" || w == "BASH_ALIASES")
    };
    named(&joined) || joined.contains("$'") && spelled_out(joined.as_bytes()).map_or(true, |s| named(&s))
}

// spec: guard-kit/SPEC.md §The reader and its views — the text with each ANSI-C escape replaced by the
// character it spells, wherever it stands; `None` where one spells the NUL at which bash ends a span
fn spelled_out(b: &[u8]) -> Option<String> {
    let mut out = String::with_capacity(b.len());
    let mut k = 0usize;
    while k < b.len() {
        let (c, n) = match (b[k] == b'\\').then(|| ansi_escape(&b[k + 1..])).flatten() {
            Some((0, _)) => return None,
            Some((v, n)) => (v, 1 + n),
            None => (b[k] as u32, 1),
        };
        out.push(char::from_u32(c).unwrap_or(' '));
        k += n;
    }
    Some(out)
}

// spec: guard-kit/SPEC.md §The reader and its views — where the next byte falls in its word: `Lead` is a
// `Start` where a command begins, `Unknown` a place whose `#` the shell may read either way, so one there
// ends the walk
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Lead,
    Start,
    Mid,
    Unknown,
}

// spec: guard-kit/SPEC.md §The reader and its views — a `case` is a `Pattern` up to an arm's `)` and a
// `Body` up to the arm's end
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    Subshell,
    Substitution,
    Array,
    Test,
    Nest,
    Pattern,
    Body,
}

// spec: guard-kit/SPEC.md §The reader and its views — the comment walk: every construct it reads has an
// arm here, and any other byte ends it; the tracker is fed what the walk passes, up to `fed`
struct CommentWalk<'a> {
    b: &'a [u8],
    starts: Starts,
    fed: usize,
    at: usize,
    word: At,
    open: Vec<Open>,
    heredocs: Vec<Delimiter>,
    bodies: Vec<std::ops::Range<usize>>,
    found: Vec<std::ops::Range<usize>>,
}

struct Delimiter {
    text: Vec<u8>,
    quoted: bool,
    tabs: bool,
}

const PAIR: usize = 2;

// spec: guard-kit/SPEC.md §The reader and its views — the words after which a command begins again
const KEYWORDS: &[&[u8]] = &[b"do", b"then", b"else", b"{"];

fn blank(c: Option<&u8>) -> bool {
    matches!(c, Some(b' ' | b'\t'))
}

fn plain(c: u8) -> bool {
    c.is_ascii_alphanumeric() || b"_-+./:,@%^~=!*?{}]".contains(&c)
}

// spec: guard-kit/SPEC.md §The reader and its views — whether a command substitution's text is plain
// words and operators alone, so its first closing character is the shell's
fn plain_text(s: &[u8]) -> bool {
    let name = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    s.iter().enumerate().all(|(i, &c)| match c {
        b'$' => s.get(i + 1).is_some_and(name),
        b'<' => s.get(i + 1) != Some(&b'<'),
        _ => plain(c) || b" \t|&;>".contains(&c),
    })
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of a `${…}` holding neither a quote nor
// a nested expansion
fn parameter_len(s: &[u8]) -> Option<usize> {
    let k = s.iter().position(|&c| c == b'}')?;
    let text = s.get(2..k)?;
    let held = |&c: &u8| c != b'{' && (plain(c) || b" \t#[".contains(&c));
    (!blank(text.first()) && text.iter().all(held)).then_some(k + 1)
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of a `((…))` holding neither a `#`, a
// quote, a shift nor a parenthesis
fn arithmetic_len(s: &[u8]) -> Option<usize> {
    let k = s.iter().position(|&c| c == b')')?;
    (s.get(k + 1) == Some(&b')') && plain_text(s.get(2..k)?)).then_some(k + 2)
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of a `$[…]` holding neither a `#`, a quote, a shift
// nor another bracket
fn bracketed_len(s: &[u8]) -> Option<usize> {
    let k = s.iter().position(|&c| c == b']')?;
    let text = s.get(PAIR..k)?;
    (!text.contains(&b'[') && plain_text(text)).then_some(k + 1)
}

fn backticks_len(s: &[u8]) -> Option<usize> {
    let k = s[1..].iter().position(|&c| c == b'`')?;
    plain_text(&s[1..1 + k]).then_some(k + 2)
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of the expansion a `$` opens, in a
// double-quoted span and out of one alike; a bare `$(` is the caller's
fn expansion_len(s: &[u8]) -> Option<usize> {
    match s.get(1) {
        Some(b'(') if s.get(2) == Some(&b'(') => Some(1 + arithmetic_len(&s[1..])?),
        Some(b'{') => parameter_len(s),
        Some(b'[') => bracketed_len(s),
        Some(b'\\') => None,
        Some(c) if c.is_ascii_alphanumeric() || b"_$#?!@*-".contains(c) => Some(PAIR),
        _ => Some(1),
    }
}

fn double_quoted_len(s: &[u8]) -> Option<usize> {
    let mut i = 1;
    loop {
        i += match s.get(i)? {
            b'"' => return Some(i + 1),
            b'\\' => PAIR,
            b'`' => backticks_len(&s[i..])?,
            b'$' if s[i..].starts_with(b"$(") && s.get(i + 2) != Some(&b'(') => {
                let k = s[i..].iter().position(|&c| c == b')')?;
                let text = &s[i + 2..i + k];
                if !plain_text(text) || text.split(|&c| !plain(c)).any(|w| w == b"case") {
                    return None;
                }
                k + 1
            }
            b'$' => expansion_len(&s[i..])?,
            _ => 1,
        };
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of the plain, quoted and expanded text
// up to the first other byte, on one line
fn run_len(s: &[u8], held: &[u8]) -> Option<usize> {
    let mut i = 0;
    while let Some(&c) = s.get(i) {
        i += match c {
            b'\\' => match s.get(i + 1)? {
                b'\n' => return None,
                _ => PAIR,
            },
            b'\'' => s[i + 1..].iter().position(|&c| c == b'\'')? + 2,
            b'"' => double_quoted_len(&s[i..])?,
            b'$' if s.get(i + 1) == Some(&b'\'') => return None,
            b'$' => expansion_len(&s[i..])?,
            c if plain(c) || held.contains(&c) => 1,
            _ => break,
        };
    }
    s.get(..i).filter(|run| !run.contains(&b'\n')).map(<[u8]>::len)
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of a `case` up to its `in`, its word a
// single one
fn case_head_len(s: &[u8]) -> Option<usize> {
    let blanks = |i: usize| s[i..].iter().take_while(|&c| blank(Some(c))).count();
    let word = 4 + blanks(4);
    let end = word + run_len(&s[word..], b"")?;
    let k = end + blanks(end);
    let ends = matches!(s.get(k + 2), Some(b' ' | b'\t' | b'\n'));
    (word > 4 && end > word && k > end && s[k..].starts_with(b"in") && ends).then_some(k + 2)
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of an arm's pattern with its `)`
fn pattern_len(s: &[u8]) -> Option<usize> {
    let from = usize::from(s[0] == b'(');
    let end = from + run_len(&s[from..], b" \t|[")?;
    (end > from && s.get(end) == Some(&b')')).then_some(end + 1)
}

impl<'a> CommentWalk<'a> {
    fn over(cmd: &'a str) -> CommentWalk<'a> {
        CommentWalk {
            b: cmd.as_bytes(),
            starts: Starts::default(),
            fed: 0,
            at: 0,
            word: At::Lead,
            open: Vec::new(),
            heredocs: Vec::new(),
            bodies: Vec::new(),
            found: Vec::new(),
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — whether the tracker stands at the walk's byte
    fn followed(&mut self) -> bool {
        if self.fed < self.at {
            self.fed = self.starts.feed(self.b, self.fed, self.at);
        }
        self.fed == self.at
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the length of the text the tracker reads whole from here;
    // `None` where a command in it, or a line under a heredoc still to come, leaves the walk uncertain
    fn text_len(&mut self) -> Option<usize> {
        let end = self.followed().then(|| self.starts.text_end(self.b, self.at)).flatten()?;
        let text = &self.b[self.at..end.min(self.b.len())];
        let command = |w: &[u8]| matches!(w, b"$(" | b"<(" | b">(");
        let settled = !text.contains(&b'`') && !text.windows(PAIR).any(command);
        (settled && (self.heredocs.is_empty() || !text.contains(&b'\n'))).then_some(text.len())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the length of the arithmetic expansion a `$` opens
    fn shifted_len(&mut self) -> Option<usize> {
        if !matches!(self.b.get(self.at + 1), Some(b'(' | b'[')) {
            return None;
        }
        self.at += 1;
        let len = self.text_len();
        self.at -= 1;
        Some(len? + 1)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `((` here opens an arithmetic command
    fn arithmetic(&mut self) -> bool {
        let rest = &self.b[self.at..];
        rest.starts_with(b"((") && arithmetic_len(rest).is_some() || self.text_len().is_some()
    }

    // spec: guard-kit/SPEC.md §The reader and its views — one construct read; `None` ends the walk
    fn step(&mut self) -> Option<()> {
        use At::*;
        let (b, i) = (self.b, self.at);
        let rest = &b[i..];
        let next = rest.get(1);
        let top = self.open.last().copied();
        let test = matches!(top, Some(Open::Test | Open::Nest));
        let words = test || top == Some(Open::Array);
        let starts = matches!(self.word, Start | Lead);
        let read = self.followed() && self.starts.tests(i);
        let texts = self.word != Unknown && top != Some(Open::Pattern) && (test || rest[0] != b'(' || starts && !words);
        if let Some(len) = texts.then(|| self.text_len()).flatten() {
            self.at += len;
            self.word = if rest[0] == b'(' && !test { Unknown } else { Mid };
            return Some(());
        }
        let ended = |n: usize| rest.get(n).map_or(true, |c| b" \t\n;&|)".contains(c));
        let four = |word: &[u8]| self.word != Mid && rest.starts_with(word) && !rest.get(4).is_some_and(|&c| plain(c));
        let quoted = |n: usize| (self.heredocs.is_empty() || !rest[..n].contains(&b'\n')).then_some((n, Mid));
        let (len, word) = match rest[0] {
            b' ' | b'\t' => (1, if self.word == Lead { Lead } else { Start }),
            b'\n' if test => return None,
            b'\n' => {
                self.word = if words { Start } else { Lead };
                self.at += 1;
                self.followed();
                self.heredoc_bodies()?;
                self.fed = self.at;
                return Some(());
            }
            b'#' if self.word == Mid => (1, Mid),
            b'#' if starts && (!test || read && self.starts.comments(i)) => {
                let n = rest.iter().position(|&c| c == b'\n').unwrap_or(rest.len());
                self.found.push(i..i + n);
                self.fed = i + n;
                (n, self.word)
            }
            b'e' if matches!(top, Some(Open::Pattern | Open::Body)) && four(b"esac") => {
                if !ended(4) || top == Some(Open::Body) && self.word != Lead {
                    return None;
                }
                self.open.pop();
                (4, Mid)
            }
            _ if top == Some(Open::Pattern) && !rest.starts_with(b"\\\n") => {
                let n = pattern_len(rest)?;
                *self.open.last_mut()? = Open::Body;
                (n, Lead)
            }
            b'd' | b't' | b'e' | b'{' if self.word == Lead && KEYWORDS.iter().any(|k| rest.starts_with(k) && blank(rest.get(k.len()))) => {
                (rest.iter().position(|c| blank(Some(c)))?, Lead)
            }
            b'\\' => match next? {
                b'\n' if starts && (i == 0 || blank(b.get(i - 1))) || blank(rest.get(2)) => (2, self.word),
                b'\n' => return None,
                _ => (2, Mid),
            },
            b'\'' => quoted(rest[1..].iter().position(|&c| c == b'\'')? + 2)?,
            b'"' => quoted(double_quoted_len(rest)?)?,
            b'`' => (backticks_len(rest)?, Mid),
            b'$' => match next {
                Some(b'\'') => quoted(ansi_c_close(&rest[2..])? + 3)?,
                Some(b'"') => quoted(double_quoted_len(&rest[1..])? + 1)?,
                Some(b'(') if rest.get(2) != Some(&b'(') => self.opened(Open::Substitution, 2)?,
                _ => (expansion_len(rest).or_else(|| self.shifted_len())?, Mid),
            },
            b'(' if test && starts && read && self.starts.nests(i) => {
                self.open.push(Open::Nest);
                (1, Start)
            }
            b'(' if words => return None,
            b'(' if starts && next == Some(&b'(') => match arithmetic_len(rest) {
                Some(len) => (len, Unknown),
                None if self.followed() && self.starts.doubles(b, i) => self.opened(Open::Subshell, 1)?,
                None => return None,
            },
            b'(' if starts => self.opened(Open::Subshell, 1)?,
            b'(' if self.word == Mid && b[i - 1] == b'=' => self.opened(Open::Array, 1)?,
            b'(' if self.word == Mid && next == Some(&b')') => (2, Unknown),
            b')' if self.heredocs.is_empty() => match self.open.pop()? {
                Open::Subshell | Open::Nest => (1, Start),
                Open::Substitution => (1, Mid),
                Open::Array => (1, Unknown),
                Open::Test | Open::Pattern | Open::Body => return None,
            },
            b'&' | b'|' if !words && next == Some(&rest[0]) => (2, Lead),
            b'&' | b'|' if test && next == Some(&rest[0]) => (2, Start),
            b'&' if !words && next == Some(&b'>') => (2, Unknown),
            b'&' | b'|' if !words => (1, Lead),
            b';' if !words && !matches!(next, Some(b';' | b'&')) => (1, Lead),
            b';' if top == Some(Open::Body) => {
                *self.open.last_mut()? = Open::Pattern;
                (if rest.starts_with(b";;&") { 3 } else { 2 }, Start)
            }
            b'<' | b'>' if test && blank(next) => (1, Start),
            b'<' | b'>' if words => return None,
            b'<' if rest.starts_with(b"<<<") => (3, Unknown),
            b'<' if next == Some(&b'<') => self.heredoc()?,
            b'<' | b'>' => match next {
                Some(b'(') if rest.get(2) == Some(&b'(') => return None,
                Some(b'(') => self.opened(Open::Substitution, 2)?,
                Some(b'&' | b'>' | b'|') => (2, Unknown),
                _ => (1, Unknown),
            },
            b'[' if test && read => (1, Mid),
            b'[' if !test && i > 0 && b[i - 1] == b'$' && !live_dollar(b, i) => (1, Mid),
            b'[' if words && starts || test || self.word == Unknown => return None,
            b'[' if starts && past_joins(&rest[1..]).first() == Some(&b'[') => {
                let after = &past_joins(&rest[1..])[1..];
                if !blank(after.first()) {
                    return None;
                }
                self.open.push(Open::Test);
                (rest.len() - after.len(), Mid)
            }
            b'[' if starts && blank(next) => (1, Mid),
            b'[' => {
                let k = rest.iter().position(|&c| c == b']')?;
                if !rest[1..k].iter().all(|&c| plain(c)) {
                    return None;
                }
                (k + 1, Mid)
            }
            b']' if top == Some(Open::Test) && self.word == Start && next == Some(&b']') => {
                if !ended(2) {
                    return None;
                }
                self.open.pop();
                (2, Unknown)
            }
            b'c' if four(b"case") => {
                if self.word != Lead || !self.heredocs.is_empty() || self.open.contains(&Open::Substitution) {
                    return None;
                }
                let n = case_head_len(rest)?;
                self.open.push(Open::Pattern);
                (n, Start)
            }
            c if plain(c) => (1, Mid),
            c if !c.is_ascii() => (1, Unknown),
            _ => return None,
        };
        self.at += len;
        self.word = word;
        Some(())
    }

    fn opened(&mut self, o: Open, len: usize) -> Option<(usize, At)> {
        self.open.push(o);
        self.heredocs.is_empty().then_some((len, if o == Open::Array { At::Start } else { At::Lead }))
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a heredoc opener whose delimiter is one plain
    // name, or one quoted span, that ends its word
    fn heredoc(&mut self) -> Option<(usize, At)> {
        let rest = &self.b[self.at..];
        let (len, text, quoted) = heredoc_header(rest)?;
        let ends = rest.get(len).map_or(true, |c| b" \t\n;&|<>".contains(c));
        let plain = !text.is_empty() && text.iter().all(|c| c.is_ascii_graphic() && !b"\\$`\"'".contains(c));
        let blanks = rest[..len].iter().all(|&c| c == b'\t' || !c.is_ascii_control());
        if !(ends && plain && blanks) {
            return None;
        }
        let tabs = rest[2] == b'-';
        self.heredocs.push(Delimiter { text, quoted, tabs });
        Some((len, At::Mid))
    }

    // spec: guard-kit/SPEC.md §The reader and its views — each pending heredoc's body and terminator line
    // passed over; a body with no terminator line, with a line that only opens with the delimiter, or with
    // one an unquoted body joins ends the walk at its first line
    fn heredoc_bodies(&mut self) -> Option<()> {
        self.bodies.clear();
        for d in std::mem::take(&mut self.heredocs) {
            let from = self.at;
            self.at += d.body_len(&self.b[from..])?;
            self.bodies.push(from..self.at);
        }
        Some(())
    }
}

impl Delimiter {
    fn body_len(&self, body: &[u8]) -> Option<usize> {
        let mut at = 0;
        while at < body.len() {
            let n = body[at..].iter().position(|&c| c == b'\n').unwrap_or(body.len() - at);
            let line = &body[at..at + n];
            at = (at + n + 1).min(body.len());
            let tabs = line.iter().take_while(|&&c| self.tabs && c == b'\t').count();
            if line[tabs..] == self.text[..] {
                return Some(at);
            }
            let lead = line.iter().take_while(|&&c| is_space(c)).count();
            if line[lead..].starts_with(&self.text) || !self.quoted && line.ends_with(b"\\") {
                return None;
            }
        }
        None
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — where the body line at `from` ends, and its text as the shell
// compares it with the delimiter: an unquoted body's lines a backslash joins are one
fn body_line(b: &[u8], mut from: usize, quoted: bool) -> (usize, Cow<'_, [u8]>) {
    let line_end = |from: usize| b[from..].iter().position(|&c| c == b'\n').map_or(b.len(), |k| from + k);
    let joins = |from: usize, end: usize| {
        !quoted && end < b.len() && b[from..end].iter().rev().take_while(|&&c| c == b'\\').count() % 2 == 1
    };
    let mut end = line_end(from);
    if !joins(from, end) {
        return (end, Cow::Borrowed(&b[from..end]));
    }
    let mut line = Vec::new();
    while joins(from, end) {
        line.extend_from_slice(&b[from..end - 1]);
        from = end + 1;
        end = line_end(from);
    }
    line.extend_from_slice(&b[from..end]);
    (end, Cow::Owned(line))
}

fn scan(cmd: &str, w: Wants) -> Scanned {
    let b = cmd.as_bytes();
    let n = b.len();
    let mut out: Vec<u8> = Vec::with_capacity(n);
    let mut span: Vec<u8> = Vec::new();
    let mut state = State::None;
    let mut starts = Starts::default();
    let mut pending: std::collections::VecDeque<(Vec<u8>, bool)> = std::collections::VecDeque::new();
    let mut extents = Vec::new();
    let mut bodies = Vec::new();
    let mut openers = Vec::new();
    let mut i = 0usize;
    while i < n {
        match state {
            State::Sq | State::AnsiC => {
                let close = match state {
                    State::AnsiC => ansi_c_close(&b[i..]),
                    _ => b[i..].iter().position(|&c| c == b'\''),
                };
                match close {
                    None => {
                        span.extend_from_slice(&b[i..]);
                        i = n;
                    }
                    Some(k) => {
                        span.extend_from_slice(&b[i..i + k]);
                        span.push(b'\'');
                        i += k + 1;
                        if w.sq {
                            out.extend_from_slice(SQ_MARK.as_bytes());
                        } else {
                            out.extend_from_slice(&span);
                        }
                        span.clear();
                        state = State::None;
                    }
                }
                continue;
            }
            State::Dq => {
                let k = b[i..]
                    .iter()
                    .position(|&c| c == b'"' || c == b'\\')
                    .unwrap_or(n - i);
                span.extend_from_slice(&b[i..i + k]);
                i += k;
                if i >= n {
                    continue;
                }
                if b[i] == b'\\' {
                    span.extend_from_slice(&b[i..(i + 2).min(n)]);
                    i += 2;
                    continue;
                }
                span.push(b'"');
                i += 1;
                if w.dq {
                    out.extend_from_slice(DQ_MARK.as_bytes());
                } else {
                    out.extend_from_slice(&span);
                }
                span.clear();
                state = State::None;
                continue;
            }
            State::None => {}
        }

        let k = b[i..]
            .iter()
            .position(|&c| matches!(c, b'"' | b'\'' | b'\\' | b'<' | b'\n' | b'(' | b'{' | b'['))
            .unwrap_or(n - i);
        if k > 0 {
            out.extend_from_slice(&b[i..i + k]);
            (i..i + k).for_each(|at| starts.bare(b, at));
            i += k;
            if i >= n {
                continue;
            }
        }
        let ch = b[i];
        starts.enter(b, i);
        if matches!(ch, b'\'' | b'"') || ch == b'\\' && b.get(i + 1) != Some(&b'\n') {
            starts.quoted(i);
        }
        if ch == b'\'' {
            state = if live_dollar(b, i) { State::AnsiC } else { State::Sq };
            span.clear();
            span.push(b'\'');
            i += 1;
            continue;
        }
        if ch == b'"' {
            state = State::Dq;
            span.clear();
            span.push(b'"');
            i += 1;
            continue;
        }
        if ch == b'\\' {
            out.extend_from_slice(&b[i..(i + 2).min(n)]);
            i += 2;
            continue;
        }
        if ch == b'<' {
            if let Some(len) = herestring_len(&b[i..]) {
                out.extend_from_slice(&b[i..i + len]);
                starts.bare(b, i);
                i += len;
                continue;
            }
            if let Some((len, term, quoted)) = heredoc_header(&b[i..]).filter(|_| starts.opens(i)) {
                out.extend_from_slice(&b[i..i + len]);
                openers.push(fd_start(b, i)..i + len);
                starts.opener();
                i += len;
                pending.push_back((term, quoted));
                continue;
            }
        }
        if ch == b'\n' {
            out.push(b'\n');
            starts.bare(b, i);
            i += 1;
            while let Some((term, quoted)) = pending.pop_front() {
                let start = i;
                let mut body: Vec<u8> = Vec::new();
                while i < n {
                    let (end, line) = body_line(b, i, quoted);
                    let lead = line.iter().position(|&c| !is_space(c)).unwrap_or(line.len());
                    if line[..] == term[..] || line[lead..] == term[..] {
                        break;
                    }
                    body.extend_from_slice(&b[i..end]);
                    body.push(b'\n');
                    i = (end + 1).min(n);
                }
                bodies.push(String::from_utf8_lossy(&body).into_owned());
                if !body.is_empty() {
                    if w.hd || (w.hdq && quoted) {
                        out.extend_from_slice(HD_MARK.as_bytes());
                        out.push(b'\n');
                    } else {
                        out.extend_from_slice(&body);
                    }
                }
                if i < n {
                    let end = body_line(b, i, quoted).0;
                    out.extend_from_slice(&b[i..end]);
                    i = end;
                    extents.push(start..end);
                    if i < n {
                        out.push(b'\n');
                        i += 1;
                    }
                } else {
                    extents.push(start..n);
                }
            }
            continue;
        }
        // spec: guard-kit/SPEC.md §The shell guard — placeholder, never deletion: a construct
        // that survives the scan is live, so an unrecognized `<` is one byte of the command again.
        out.push(ch);
        starts.bare(b, i);
        i += 1;
    }
    if !span.is_empty() {
        out.extend_from_slice(&span);
    }
    (String::from_utf8_lossy(&out).into_owned(), extents, bodies, openers)
}

// spec: guard-kit/SPEC.md §The reader and its views — the dequoted view; `None` where it and the
// skeleton cannot be aligned.
pub fn dequoted(raw: &str) -> Option<String> {
    dequoted_past(raw, false)
}

// spec: guard-kit/SPEC.md §The reader and its views — the same walk, a quoted span over several lines held
// rather than refused where `lines` is set: the word read's refusal test.
fn dequoted_past(raw: &str, lines: bool) -> Option<String> {
    let skel = skeleton(raw, Wants { sq: true, dq: true, hd: true, hdq: false });
    let s = text::chomp(&skel).as_bytes();
    let r = raw.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    let lit = |c: u8| c == b'"' || c == b'\'' || c == b'\\';
    let at = |v: &[u8], from: usize, len: usize| v.get(from..(from + len).min(v.len())).unwrap_or(&[]).to_vec();
    while j < r.len() {
        let k = r[j..].iter().position(|&c| lit(c)).unwrap_or(r.len() - j);
        if at(s, i, k) != r[j..j + k] {
            return None;
        }
        out.extend_from_slice(&r[j..j + k]);
        i += k;
        j += k;
        if j >= r.len() {
            break;
        }
        let c = r[j];
        if c == b'\\' {
            if at(s, i, 2) != at(r, j, 2) {
                return None;
            }
            out.push(b'\\');
            out.extend(at(r, j + 1, 1).into_iter().map(|b| match b {
                b' ' => 0x01,
                b'\t' => 0x02,
                o => o,
            }));
            i += 2;
            j += 2;
            continue;
        }
        let span: Vec<u8>;
        if c == b'\'' {
            if at(s, i, SQ_MARK.len()) != SQ_MARK.as_bytes() {
                return None;
            }
            let ansi = live_dollar(r, j);
            let k = if ansi {
                ansi_c_close(&r[j + 1..])?
            } else {
                r[j + 1..].iter().position(|&c| c == b'\'')?
            };
            let content = &r[j + 1..j + 1 + k];
            span = match ansi.then(|| resolved_ansi_c(content)).flatten() {
                Some(v) => {
                    if let Some(p) = out.iter().rposition(|&c| c == b'$') {
                        out.remove(p);
                    }
                    v
                }
                None => content.to_vec(),
            };
            j += k + 2;
        } else {
            if at(s, i, DQ_MARK.len()) != DQ_MARK.as_bytes() {
                return None;
            }
            let mut k = j + 1;
            let mut acc: Vec<u8> = Vec::new();
            loop {
                let m = r[k..].iter().position(|&c| c == b'"' || c == b'\\')?;
                acc.extend_from_slice(&r[k..k + m]);
                k += m;
                if r[k] != b'\\' {
                    break;
                }
                acc.extend_from_slice(&at(r, k, 2));
                k += 2;
                if k > r.len() {
                    return None;
                }
            }
            span = acc;
            j = k + 1;
        }
        i += DQ_MARK.len();
        if !lines && span.contains(&b'\n') {
            return None;
        }
        for b in span {
            out.push(match b {
                b' ' => 0x01,
                b'\t' => 0x02,
                b';' => 0x03,
                b'|' => 0x04,
                b'&' => 0x05,
                o => o,
            });
        }
    }
    if i != s.len() {
        return None;
    }
    Some(text::chomp(&String::from_utf8_lossy(&out)).to_string())
}

// spec: guard-kit/SPEC.md §The reader and its views — whether a `$` opens the quote or the bracket at
// `i`: an odd run of bare `$` ahead of it, less an escaped first `$`, since `$$` is the shell's pid. A
// continuation is removed before bash reads the word, so the run is counted across one.
fn live_dollar(b: &[u8], i: usize) -> bool {
    let (mut at, mut run) = (i, 0usize);
    loop {
        while at >= 2 && b[at - 1] == b'\n' && b[at - 2] == b'\\' && !escaped(b, at - 2) {
            at -= 2;
        }
        if at == 0 || b[at - 1] != b'$' {
            break;
        }
        run += 1;
        at -= 1;
    }
    let live = if run > 0 && escaped(b, at) { run - 1 } else { run };
    live % 2 == 1
}

// spec: guard-kit/SPEC.md §The reader and its views — the first byte at or after `i` that no
// continuation removes.
fn past_continuations(b: &[u8], mut i: usize) -> usize {
    while b.get(i) == Some(&b'\\') && b.get(i + 1) == Some(&b'\n') {
        i += 2;
    }
    i
}

// spec: guard-kit/SPEC.md §The reader and its views — where bash ends an ANSI-C span: the first quote
// no backslash escapes, as an offset into the text after the opening quote.
fn ansi_c_close(b: &[u8]) -> Option<usize> {
    let mut k = 0usize;
    while k < b.len() {
        match b[k] {
            b'\'' => return Some(k),
            b'\\' => k += 2,
            _ => k += 1,
        }
    }
    None
}

// spec: guard-kit/SPEC.md §The reader and its views — the value the dequoted view holds for an ANSI-C
// span: none where the read refuses it or its value carries a line feed, which no aligned span holds.
fn resolved_ansi_c(content: &[u8]) -> Option<Vec<u8>> {
    ansi_c(content).filter(|v| !v.contains(&b'\n'))
}

// spec: guard-kit/SPEC.md §The reader and its views — an ANSI-C quoted span's value as bash resolves
// its escapes; `None` where the read refuses the span.
fn ansi_c(content: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(content.len());
    let mut k = 0usize;
    while k < content.len() {
        let c = content[k];
        k += 1;
        if c != b'\\' {
            out.push(c);
            continue;
        }
        let &e = content.get(k)?;
        match ansi_escape(&content[k..]) {
            Some((v @ (0x09 | 0x0a | 0x0d | 0x20..=0x7f), n)) => {
                out.push(v as u8);
                k += n;
            }
            Some(_) => return None,
            None => {
                out.extend_from_slice(&[b'\\', e]);
                k += 1;
            }
        }
    }
    Some(out)
}

// spec: guard-kit/SPEC.md §The reader and its views — the character an ANSI-C escape spells and its
// length, read behind its backslash; `None` where bash keeps the backslash as text.
fn ansi_escape(s: &[u8]) -> Option<(u32, usize)> {
    let digits = |s: &[u8], max: usize, radix: u32| -> (u32, usize) {
        let n = s.iter().take(max).take_while(|c| (**c as char).is_digit(radix)).count();
        let v = s[..n].iter().fold(0u32, |v, &c| v.wrapping_mul(radix) + (c as char).to_digit(radix).unwrap_or(0));
        (v, n)
    };
    let &e = s.first()?;
    Some(match e {
        b'n' => (0x0a, 1),
        b't' => (0x09, 1),
        b'r' => (0x0d, 1),
        b'a' => (0x07, 1),
        b'b' => (0x08, 1),
        b'e' | b'E' => (0x1b, 1),
        b'f' => (0x0c, 1),
        b'v' => (0x0b, 1),
        b'\\' | b'\'' | b'"' | b'?' => (e as u32, 1),
        b'0'..=b'7' => {
            let (v, n) = digits(s, 3, 8);
            (v % 256, n)
        }
        b'x' if s.get(1) == Some(&b'{') => {
            let (v, n) = digits(&s[2..], usize::MAX, 16);
            (v % 256, 2 + n + usize::from(s.get(2 + n) == Some(&b'}')))
        }
        b'x' | b'u' | b'U' => match digits(&s[1..], match e { b'x' => 2, b'u' => 4, _ => 8 }, 16) {
            (_, 0) => return None,
            (v, n) => (v, 1 + n),
        },
        b'c' => {
            let &x = s.get(1)?;
            let n = if x == b'\\' && s.get(2) == Some(&b'\\') { 3 } else { 2 };
            (if x == b'?' { 0x7f } else if x.is_ascii() { (x.to_ascii_uppercase() & 0x1f) as u32 } else { x as u32 }, n)
        }
        _ => return None,
    })
}

// spec: guard-kit/SPEC.md §The reader and its views — a double-quoted span opening at `i`: the offset
// of its closing quote, its value, and the text an expansion is read from, each escaped byte a NUL
fn dq_span(b: &[u8], i: usize) -> Option<(usize, Vec<u8>, Vec<u8>)> {
    let (mut value, mut live) = (Vec::new(), Vec::new());
    let mut k = i + 1;
    loop {
        match *b.get(k)? {
            b'"' => break,
            b'\\' => {
                match *b.get(k + 1)? {
                    b'\n' => {}
                    c @ (b'$' | b'`' | b'"' | b'\\') => {
                        value.push(c);
                        live.push(0);
                    }
                    c => {
                        value.extend_from_slice(&[b'\\', c]);
                        live.extend_from_slice(&[b'\\', c]);
                    }
                }
                k += 2;
            }
            c => {
                value.push(c);
                live.push(c);
                k += 1;
            }
        }
    }
    Some((k, value, live))
}

// spec: guard-kit/SPEC.md §Consumer rules — a word's four marks, each read off its pieces
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Marks {
    pub quoted: bool,
    pub escaped: bool,
    pub expanded: bool,
    pub brace_expanded: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CallWord {
    pub value: String,
    pub marks: Marks,
}

// spec: guard-kit/SPEC.md §Consumer rules — one call: its words, the separator ending it as spelled
// (a newline as the two characters `\n`), and whether its line opens a heredoc
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Call {
    pub words: Vec<CallWord>,
    pub separator: Option<String>,
    pub heredoc: bool,
}

const CALL_SEPS: &[&[u8]] = &[b"||", b"&&", b"|&", b";", b"|", b"&", b"\n"];

// spec: guard-kit/SPEC.md §Consumer rules — the call split's separator at `i`; a `&` or `|` inside a
// redirect operator (`>&`, `<&`, `&>`, `&>>`, `>|`) cuts nothing
fn call_sep(b: &[u8], i: usize) -> Option<&'static [u8]> {
    let s = *CALL_SEPS.iter().find(|s| b[i..].starts_with(s))?;
    let after = |ops: &[u8]| i > 0 && ops.contains(&b[i - 1]) && !escaped(b, i - 1);
    match s {
        b"&" if after(b"<>") || b.get(i + 1) == Some(&b'>') => None,
        b"|" if after(b">") => None,
        _ => Some(s),
    }
}

// spec: guard-kit/SPEC.md §Consumer rules — a word the call read holds open: its value, the text an
// expansion is read from (bare and double-quoted bytes), and its bare bytes alone, every other piece a NUL
#[derive(Default)]
struct OpenWord {
    value: Vec<u8>,
    live: Vec<u8>,
    bare: Vec<u8>,
    quoted: bool,
    escaped: bool,
}

impl OpenWord {
    fn marks(&self) -> Marks {
        let special = |n: u8| n.is_ascii_alphanumeric() || b"_@*#?-$!{(".contains(&n);
        let expansion = self
            .live
            .iter()
            .enumerate()
            .any(|(k, &c)| c == b'`' || (c == b'$' && self.live.get(k + 1).is_some_and(|&n| special(n))));
        let process = self.bare.windows(2).any(|w| w == b"<(" || w == b">(");
        Marks { quoted: self.quoted, escaped: self.escaped, expanded: expansion || process, brace_expanded: brace(&self.bare) }
    }
}

// spec: guard-kit/SPEC.md §Consumer rules — an unquoted, unescaped `{…}`, not a `${`, holding a `,` or
// a `..` at its own depth
fn brace(bare: &[u8]) -> bool {
    let mut open: Vec<(bool, bool)> = Vec::new();
    for (k, &c) in bare.iter().enumerate() {
        match c {
            b'{' => open.push((k == 0 || bare[k - 1] != b'$', false)),
            b',' => open.last_mut().into_iter().for_each(|o| o.1 = true),
            b'.' if bare.get(k + 1) == Some(&b'.') => open.last_mut().into_iter().for_each(|o| o.1 = true),
            b'}' if open.pop().is_some_and(|(candidate, list)| candidate && list) => return true,
            _ => {}
        }
    }
    false
}

struct CallAcc {
    calls: Vec<Call>,
    words: Vec<CallWord>,
    open: Option<OpenWord>,
    line_first: usize,
    line_opens: bool,
    extents: Vec<std::ops::Range<usize>>,
    at: usize,
}

impl CallAcc {
    fn word(&mut self) -> &mut OpenWord {
        self.open.get_or_insert_with(OpenWord::default)
    }

    fn bare(&mut self, bytes: &[u8]) {
        for &c in bytes {
            if is_space(c) {
                self.end_word();
            } else {
                self.byte(c);
            }
        }
    }

    fn byte(&mut self, c: u8) {
        let w = self.word();
        w.value.push(c);
        w.live.push(c);
        w.bare.push(c);
    }

    fn escaped(&mut self, value: &[u8]) {
        let w = self.word();
        w.value.extend_from_slice(value);
        w.live.push(0);
        w.bare.push(0);
        w.escaped = true;
    }

    fn quoted(&mut self, value: &[u8], live: &[u8]) {
        let w = self.word();
        w.value.extend_from_slice(value);
        w.live.push(0);
        w.live.extend_from_slice(live);
        w.live.push(0);
        w.bare.push(0);
        w.quoted = true;
    }

    fn end_word(&mut self) {
        if let Some(w) = self.open.take() {
            let value = String::from_utf8_lossy(&w.value).into_owned();
            self.words.push(CallWord { value, marks: w.marks() });
        }
    }

    fn end_call(&mut self, sep: Option<&[u8]>) {
        self.end_word();
        if self.words.is_empty() {
            return;
        }
        let separator = sep.map(|s| if s == b"\n" { "\\n".to_string() } else { String::from_utf8_lossy(s).into_owned() });
        self.calls.push(Call { words: std::mem::take(&mut self.words), separator, heredoc: false });
    }

    fn end_line(&mut self) {
        if self.line_opens {
            self.calls[self.line_first..].iter_mut().for_each(|c| c.heredoc = true);
        }
        self.line_first = self.calls.len();
        self.line_opens = false;
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — the one tokenizer walk behind the word read and
// the call split: each takes its accumulator and its separator set, so a quoting rule lives here once
trait Tokens {
    fn extent(&mut self, b: &[u8], i: &mut usize) -> bool;
    fn escape(&mut self, raw: &[u8], value: &[u8]);
    fn ansi(&mut self, span: &[u8], content: &[u8]) -> Option<()>;
    fn single(&mut self, span: &[u8], inner: &[u8]) -> Option<()>;
    fn double(&mut self, span: &[u8], value: &[u8], live: &[u8]) -> Option<()>;
    fn blank(&mut self);
    fn bare(&mut self, bytes: &[u8]);
    fn opener(&mut self, bytes: &[u8]) {
        self.bare(bytes);
    }
    fn separator(&mut self, sep: &[u8]);
    fn byte(&mut self, c: u8);
    fn placed(&mut self, _told: Told) {}
    fn forget(&mut self) {}
    fn unclosed(&mut self) {}
}

fn walk_tokens(b: &[u8], sep_at: fn(&[u8], usize) -> Option<&'static [u8]>, acc: &mut impl Tokens) -> Option<()> {
    let mut starts = Starts::default();
    let mut i = 0usize;
    while i < b.len() {
        if acc.extent(b, &mut i) {
            continue;
        }
        starts.enter(b, i);
        match b[i] {
            b'\\' => {
                if b.get(i + 1) != Some(&b'\n') {
                    starts.quoted(i);
                    acc.placed(starts.told());
                    acc.escape(&b[i..(i + PAIR).min(b.len())], b.get(i + 1).map_or(b"", std::slice::from_ref));
                }
                i += PAIR;
            }
            b'$' if b.get(past_continuations(b, i + 1)) == Some(&b'\'') && live_dollar(b, past_continuations(b, i + 1)) => {
                let q = past_continuations(b, i + 1);
                let k = ansi_c_close(&b[q + 1..])?;
                starts.quoted(i);
                acc.placed(starts.told());
                acc.ansi(&b[i..q + k + 2], &b[q + 1..q + 1 + k])?;
                i = q + k + 2;
            }
            b'\'' => {
                let k = b[i + 1..].iter().position(|&c| c == b'\'')?;
                starts.quoted(i);
                acc.placed(starts.told());
                acc.single(&b[i..i + k + 2], &b[i + 1..i + 1 + k])?;
                i += k + 2;
            }
            b'"' => {
                if live_dollar(b, i) {
                    return None;
                }
                let (k, value, live) = dq_span(b, i)?;
                starts.quoted(i);
                acc.placed(starts.told());
                acc.double(&b[i..=k], &value, &live)?;
                i = k + 1;
            }
            b' ' | b'\t' => {
                starts.bare(b, i);
                acc.placed(starts.told());
                acc.blank();
                i += 1;
            }
            c => {
                if let Some(len) = herestring_len(&b[i..]) {
                    starts.bare(b, i);
                    acc.placed(starts.told());
                    acc.bare(b"<<<");
                    i += len;
                    continue;
                }
                if let Some((len, ..)) = heredoc_header(&b[i..]).filter(|_| starts.opens(i)) {
                    starts.opener();
                    acc.placed(starts.told());
                    acc.opener(String::from_utf8_lossy(&b[i..i + len]).replace("\\\n", "").as_bytes());
                    i += len;
                    continue;
                }
                let sep = sep_at(b, i);
                let len = sep.map_or(1, <[u8]>::len);
                (i..i + len).for_each(|at| starts.bare(b, at));
                acc.placed(starts.told());
                match sep {
                    Some(sep) => {
                        acc.separator(sep);
                        starts.cut();
                    }
                    None => acc.byte(c),
                }
                i += len;
            }
        }
    }
    if starts.spent() {
        acc.forget();
    } else if !starts.closed(b.len()) {
        acc.unclosed();
    }
    Some(())
}

impl Tokens for CallAcc {
    fn extent(&mut self, _b: &[u8], i: &mut usize) -> bool {
        let Some(end) = self.extents.get(self.at).filter(|e| *i >= e.start).map(|e| e.end) else { return false };
        *i = (*i).max(end);
        self.at += 1;
        true
    }

    fn escape(&mut self, _raw: &[u8], value: &[u8]) {
        self.escaped(value);
    }

    fn ansi(&mut self, _span: &[u8], content: &[u8]) -> Option<()> {
        self.quoted(&ansi_c(content)?, b"");
        Some(())
    }

    fn single(&mut self, _span: &[u8], inner: &[u8]) -> Option<()> {
        self.quoted(inner, b"");
        Some(())
    }

    fn double(&mut self, _span: &[u8], value: &[u8], live: &[u8]) -> Option<()> {
        self.quoted(value, live);
        Some(())
    }

    fn blank(&mut self) {
        self.end_word();
    }

    fn bare(&mut self, bytes: &[u8]) {
        CallAcc::bare(self, bytes);
    }

    fn opener(&mut self, bytes: &[u8]) {
        CallAcc::bare(self, bytes);
        self.line_opens = true;
    }

    fn separator(&mut self, sep: &[u8]) {
        self.end_call(Some(sep));
        if sep == b"\n" {
            self.end_line();
        }
    }

    fn byte(&mut self, c: u8) {
        CallAcc::byte(self, c);
    }
}

struct WordRead {
    acc: WordAcc,
    extents: Vec<std::ops::Range<usize>>,
    bodies: Vec<String>,
    at: usize,
    term_at: Option<usize>,
}

impl Tokens for WordRead {
    fn extent(&mut self, b: &[u8], i: &mut usize) -> bool {
        let Some(e) = self.extents.get(self.at).cloned() else { return false };
        if *i == e.start && self.term_at.is_none() {
            let held = self.bodies[self.at].len();
            if held == 0 {
                self.term_at = Some(*i);
            } else {
                let end = (e.start + held - 1).min(b.len());
                self.acc.text();
                self.acc.piece(&b[*i..end], HD_MARK.as_bytes(), HD_MARK.as_bytes());
                self.term_at = Some(end + 1);
                *i = end;
                return true;
            }
        }
        if self.term_at == Some(*i) {
            self.acc.text();
            Tokens::bare(self, String::from_utf8_lossy(&b[*i..e.end]).replace("\\\n", "").as_bytes());
            *i = e.end;
            self.at += 1;
            self.term_at = None;
            return true;
        }
        false
    }

    fn escape(&mut self, raw: &[u8], value: &[u8]) {
        self.acc.piece(raw, value, raw);
    }

    fn ansi(&mut self, span: &[u8], content: &[u8]) -> Option<()> {
        let (live, value) = (format!("${SQ_MARK}"), ansi_c(content)?);
        self.acc.ansi_c_piece(span, &value, live.as_bytes(), resolved_ansi_c(content).is_some());
        Some(())
    }

    fn single(&mut self, span: &[u8], inner: &[u8]) -> Option<()> {
        self.acc.piece(span, inner, SQ_MARK.as_bytes());
        Some(())
    }

    fn double(&mut self, span: &[u8], value: &[u8], _live: &[u8]) -> Option<()> {
        self.acc.piece(span, value, DQ_MARK.as_bytes());
        Some(())
    }

    fn blank(&mut self) {
        self.acc.end_word();
    }

    fn bare(&mut self, bytes: &[u8]) {
        for &c in bytes {
            if is_space(c) {
                self.acc.end_word();
            } else {
                self.acc.piece(&[c], &[c], &[c]);
            }
        }
    }

    fn separator(&mut self, _sep: &[u8]) {
        self.acc.end_segment();
    }

    fn placed(&mut self, told: Told) {
        if let Some(mark) = told.mark {
            self.acc.begins(mark == Mark::Begins);
        }
        if told.piece {
            self.acc.cut();
        }
        self.acc.assigning(told.assigns);
        if told.closed {
            self.acc.closed();
        }
    }

    fn forget(&mut self) {
        self.acc.forget();
    }

    fn unclosed(&mut self) {
        self.acc.unclosed();
    }

    fn byte(&mut self, c: u8) {
        self.acc.piece(&[c], &[c], &[c]);
    }
}

fn compound_sep(b: &[u8], i: usize) -> Option<&'static [u8]> {
    COMPOUND_SEPS.iter().find(|s| b[i..].starts_with(s)).copied()
}

// spec: guard-kit/SPEC.md §Consumer rules — the call split: what bash runs as separate calls, each word
// with its marks, read once its comments are dropped; `None` wherever the word read answers nothing
pub fn calls(raw: &str) -> Option<Vec<Call>> {
    let whole = text::chomp(raw);
    let kept = without_comments(whole).unwrap_or_else(|| whole.to_string());
    word_read(&kept)?;
    let t = text::chomp(&kept);
    let (_, extents, _, _) = scan(t, Wants::default());
    let mut acc = CallAcc { calls: Vec::new(), words: Vec::new(), open: None, line_first: 0, line_opens: false, extents, at: 0 };
    walk_tokens(t.as_bytes(), call_sep, &mut acc)?;
    acc.end_call(None);
    acc.end_line();
    Some(acc.calls)
}

// spec: guard-kit/SPEC.md §The reader and its views — the word read; `None` where the dequoted view
// cannot be aligned outside a heredoc, or where the walk and the compound split of the skeleton part.
pub fn word_read(raw: &str) -> Option<Vec<Vec<Word>>> {
    let t = text::chomp(raw);
    let (_, extents, bodies, _) = scan(t, Wants::default());
    if extents.is_empty() {
        dequoted_past(raw, true)?;
    }
    let mut reading = WordRead { acc: WordAcc::tracked(), extents, bodies, at: 0, term_at: None };
    walk_tokens(t.as_bytes(), compound_sep, &mut reading)?;
    let read = reading.acc.finish();
    let skel = skeleton(raw, Wants { sq: true, dq: true, hd: true, hdq: false });
    let segs = split_compound(text::chomp(&skel));
    let aligned = segs.len() == read.len()
        && segs.iter().zip(&read).all(|(seg, ws)| {
            let held = text::held_words(seg);
            held.len() == ws.len() && held.iter().zip(ws).all(|(h, w)| *h == w.live)
        });
    aligned.then_some(read)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the redirect-pair pattern, handed to the crate's own
// matcher (gate-sdk/SPEC.md §The POSIX ERE matcher)
pub const REDIRECT_RE_SRC: &str = "[0-9]*>[>&]?[[:blank:]]*(&[0-9-]+|[^[:blank:]|;&<>]+)";

// spec: guard-kit/SPEC.md §The generic ruleset — one match per line, leftmost-longest and
// non-overlapping, which is `grep -o`'s contract. Line-wise, because a target class excluding only
// blanks would run a whole-string scan's pair across a newline.
pub fn redirect_pairs(text: &str) -> Result<Vec<String>, EreError> {
    crate::ere::Ere::compile(REDIRECT_RE_SRC)?;
    Ok(text::grep_o(REDIRECT_RE_SRC, text))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQDQ: Wants = Wants { sq: true, dq: true, hd: false, hdq: false };
    const HD: Wants = Wants { sq: true, dq: true, hd: true, hdq: false };
    const HDQ: Wants = Wants { sq: true, dq: false, hd: false, hdq: true };

    // spec: guard-kit/SPEC.md §The generic ruleset — a heredoc's opener, body and terminator line
    // leave the command, every other byte stays, and a quoted `<<` opens none
    #[test]
    fn a_heredoc_is_dropped_whole_and_a_quoted_opener_is_kept() {
        let cut = |c: &str| without_heredocs(c);
        assert_eq!(cut("rm -rf .tmp/../x <<'EOF'\ny\nEOF").as_deref(), Some("rm -rf .tmp/../x "));
        assert_eq!(cut("cat <<-A | rm x\n\ty\n\tA\nls").as_deref(), Some("cat  | rm x\n\nls"));
        assert_eq!(cut("echo '<<EOF' x"), None);
        assert_eq!(cut("rm x"), None);
        assert_eq!(cut("rm -rf .tmp/x 3<<EOF\ny\nEOF").as_deref(), Some("rm -rf .tmp/x "), "an fd digit run leaves with its opener");
        assert_eq!(cut("rm x3<<EOF\ny\nEOF").as_deref(), Some("rm x3"), "a digit run closing a word stays the word's");
        assert_eq!(dequoted(&cut("rm -rf '.tmp/../x' <<'EOF'\ny\nEOF").unwrap_or_default()).as_deref(), Some("rm -rf .tmp/../x "));
    }

    // spec: guard-kit/SPEC.md §The shell guard — the splitter's separator class and the
    // longest-match rule: `||` is one boundary, not two, and a trailing separator opens a segment
    #[test]
    fn the_splitter_takes_the_longest_separator_and_keeps_the_empty_tail() {
        assert_eq!(split_compound("a;b&&c||d|e"), vec!["a", "b", "c", "d", "e"]);
        assert_eq!(split_compound("echo trailing;"), vec!["echo trailing", ""]);
        assert_eq!(split_compound(""), vec![""]);
        assert_eq!(split_compound("a & b"), vec!["a & b"]);
        assert_eq!(split_compound("a |& b"), vec!["a ", " b"]);
        assert_eq!(split_compound("a\nb;c\n"), vec!["a", "b", "c", ""]);
        assert_eq!(statements("a | b;c||d |& e"), vec!["a | b", "c", "d |& e"]);
        assert_eq!(Bash.segment_ends("a;b&&c||d|e|&f\ng \\; h"), vec![";", "&&", "||", "|", "|&", "\n"]);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the escaped `;`
    #[test]
    fn the_splitter_keeps_a_semicolon_after_an_odd_backslash_run() {
        assert_eq!(split_compound("a \\; b"), vec!["a \\; b"]);
        assert_eq!(split_compound("a \\\\; b"), vec!["a \\\\", " b"]);
        assert_eq!(split_compound("a \\\\\\; b"), vec!["a \\\\\\; b"]);
        assert_eq!(statements("a \\; b"), vec!["a \\; b"]);
        let quoted = skeleton("a '\\;' b", SQDQ);
        assert!(!quoted.contains('\\'));
        assert_eq!(split_compound(&quoted).len(), 1);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the escaped `|` and the continued line
    #[test]
    fn the_splits_keep_a_pipe_or_newline_after_an_odd_backslash_run() {
        assert_eq!(split_compound("a \\| b"), vec!["a \\| b"]);
        assert_eq!(split_compound("a \\\\| b"), vec!["a \\\\", " b"]);
        assert_eq!(split_compound("a \\|| b"), vec!["a \\|", " b"]);
        assert_eq!(split_compound("a \\|& b"), vec!["a \\|& b"]);
        assert_eq!(split_compound("a \\\nb"), vec!["a b"]);
        assert_eq!(split_compound("a\\\n-o b"), vec!["a-o b"]);
        assert_eq!(split_compound("a \\\\\nb"), vec!["a \\\\", "b"]);
        assert_eq!(split_compound("a \\\\\\\nb"), vec!["a \\\\b"]);
        assert_eq!(statements("a \\\nb"), vec!["a b"]);
        assert_eq!(split_compound("a \\&& b"), vec!["a \\", " b"]);
        let quoted = skeleton("a '\\|' b", SQDQ);
        assert!(!quoted.contains('\\'));
        assert_eq!(split_compound(&quoted).len(), 1);
        assert_eq!(Bash.pipes("a \\| b"), vec!["a \\| b"]);
        assert_eq!(Bash.pipes("a | b"), vec!["a ", " b"]);
        assert_eq!(Bash.pipes("a \\\nb"), vec!["a b"]);
    }

    // spec: guard-kit/SPEC.md §The shell guard — placeholder, never deletion
    #[test]
    fn the_skeleton_substitutes_the_inert_spans_and_leaves_the_rest_byte_identical() {
        assert_eq!(skeleton("echo 'a;b' && ls", SQDQ), format!("echo {SQ_MARK} && ls"));
        assert_eq!(skeleton("echo \"a && b\" | wc -l", SQDQ), format!("echo {DQ_MARK} | wc -l"));
        assert_eq!(skeleton("echo 'a;b' && ls", Wants::default()), "echo 'a;b' && ls");
        assert_eq!(skeleton("grep -oE \"a\\\"b\" file", SQDQ), format!("grep -oE {DQ_MARK} file"));
        assert_eq!(skeleton("echo 'unterminated", SQDQ), "echo 'unterminated");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — an ANSI-C span ends where bash ends it, at the
    // first quote no backslash escapes; a plain or pid-led single-quoted span still ends at its next quote
    #[test]
    fn the_skeleton_ends_an_ansi_c_span_where_bash_does() {
        let s = |c: &str| skeleton(c, SQDQ);
        assert_eq!(s("git status $'\\'' ; git stash ; echo ''"), format!("git status ${SQ_MARK} ; git stash ; echo {SQ_MARK}"));
        assert_eq!(s("ls $'a\\\\' ; rm x"), format!("ls ${SQ_MARK} ; rm x"));
        assert_eq!(s("ls $'a\\\\\\'b' ; rm x"), format!("ls ${SQ_MARK} ; rm x"));
        assert_eq!(s("echo '\\' ; rm x"), format!("echo {SQ_MARK} ; rm x"));
        assert_eq!(s("echo $$'\\' ; rm x"), format!("echo $${SQ_MARK} ; rm x"));
        assert_eq!(s("echo \\$'\\' ; rm x"), format!("echo \\${SQ_MARK} ; rm x"));
        assert_eq!(s("echo $'\\' ; rm x"), "echo $'\\' ; rm x");
        assert_eq!(dequoted("grep $'it\\'s' f").as_deref(), Some("grep it's f"));
        assert_eq!(faces("grep $'it\\'s' f")[0][1], face("$'it\\'s'", "it's", &format!("${SQ_MARK}")));
        assert_eq!(word_read("echo $'\\' ; rm x"), None);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a continuation is removed before bash reads
    // the word, so one between a `$` and its quote, or inside a `$` run, opens the span as the joined
    // spelling does
    #[test]
    fn a_continuation_inside_a_dollar_quote_is_joined_first() {
        let s = |c: &str| skeleton(c, SQDQ);
        assert_eq!(s("ls $\\\n'\\'' ; rm x"), format!("ls $\\\n{SQ_MARK} ; rm x"));
        assert_eq!(s("ls $\\\n\\\n'\\'' ; rm x"), format!("ls $\\\n\\\n{SQ_MARK} ; rm x"));
        assert_eq!(s("ls $\\\n$'\\' ; rm x"), format!("ls $\\\n${SQ_MARK} ; rm x"));
        assert_eq!(s("ls $\\\\\n'\\' ; rm x"), format!("ls $\\\\\n{SQ_MARK} ; rm x"));
        assert_eq!(faces("grep $\\\n'it\\'s' f")[0][1], face("$\\\n'it\\'s'", "it's", &format!("${SQ_MARK}")));
        assert_eq!(faces("grep $\\\n$'x' f")[0][1], face("$$'x'", "$$x", &format!("$${SQ_MARK}")));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — command text that spells a placeholder's
    // letters is read as written, and only a real span carries the mark
    #[test]
    fn the_placeholder_letters_in_command_text_are_not_a_placeholder() {
        let s = skeleton("cmd > .tmp/DQ.log 'SQ' HD", HD);
        assert_eq!(s, format!("cmd > .tmp/DQ.log {SQ_MARK} HD"));
        assert_eq!(s.matches('\0').count(), 1);
        assert_eq!(dequoted("echo DQ 'a b'").as_deref(), Some("echo DQ a\x01b"));
        assert_eq!(heredoc_terms(&format!("cat <<<{DQ_MARK}")), vec![DQ_MARK]);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — past either bound the lines below stay live
    #[test]
    fn a_call_of_unclosed_brackets_opens_no_heredoc_and_is_read_in_bounded_time() {
        for open in ["$((", "${", "<<$(", ";a[", "(("] {
            let call = format!("echo {}\ncat <<E\nheld\nE\n", open.repeat(20_000));
            let from = std::time::Instant::now();
            let shown = skeleton(&call, HD);
            assert!(from.elapsed().as_secs() < 5, "{open} took {:?}", from.elapsed());
            assert!(open == "<<$(" || shown.contains("held"), "{open}");
        }
        let from = std::time::Instant::now();
        skeleton(&"a[".repeat(40_000), HD);
        assert!(from.elapsed().as_secs() < 5, "one word of brackets took {:?}", from.elapsed());
        let long = "E".repeat(DELIMITER_MAX);
        assert_eq!(heredoc_terms(&format!("cat <<{long}")), Vec::<String>::new());
        assert_eq!(heredoc_terms(&format!("cat <<{}", &long[1..])), [&long[1..]]);
    }

    fn heredoc_terms(line: &str) -> Vec<String> {
        line_openers(line).into_iter().map(|o| o.term).collect()
    }

    // spec: guard-kit/SPEC.md §The reader and its views — each delimiter as the shell reads it, the terminator line it
    // names and whether the body is literal
    #[test]
    fn a_delimiter_is_the_whole_word_with_its_quotes_removed() {
        for (word, term, literal) in [
            ("EOF", "EOF", false),
            ("'EOF'", "EOF", true),
            ("\"EOF\"", "EOF", true),
            ("\\EOF", "EOF", true),
            ("E\\OF", "EOF", true),
            ("E\"O\"F", "EOF", true),
            ("E'O F'x", "EO Fx", true),
            ("E$'\\x4f'F", "EOF", true),
            ("$\"EOF\"", "EOF", true),
            ("$$'E\\'", "$$E\\", true),
            ("$$\"EOF\"", "$$EOF", true),
            ("$$$'\\x4f'", "$$O", true),
            ("$\\\n'\\x4f'", "O", true),
            ("$\\\n\"EOF\"", "EOF", true),
            ("\\$'EOF'", "$EOF", true),
            ("\"E\\\"F\"", "E\"F", true),
            ("\"E\\F\"", "E\\F", true),
            ("E\\\nOF", "EOF", false),
            ("''", "", true),
            ("$x", "$x", false),
            ("\"$x\"", "$x", true),
            ("${x y}z", "${x y}z", false),
            ("$(a \"b\")", "$(a \"b\")", false),
            ("`a b`", "`a b`", false),
            ("$((1 + 2))", "$((1 + 2))", false),
            ("9BAD", "9BAD", false),
            ("E.x-y", "E.x-y", false),
            ("a#x", "a#x", false),
        ] {
            let read = heredoc_header(format!("<<{word} >f").as_bytes()).map(|(n, t, q)| (n, String::from_utf8_lossy(&t).into_owned(), q));
            assert_eq!(read, Some((word.len() + 2, term.to_string(), literal)), "{word}");
        }
        for led in ["\\\n E", " \\\n E", "- \\\n E", "\\\n-E", "-\\\n E", " \\\n\\\n\tE", "\\\nE"] {
            let read = heredoc_header(format!("<<{led} >f").as_bytes()).map(|(n, t, q)| (n, String::from_utf8_lossy(&t).into_owned(), q));
            assert_eq!(read, Some((led.len() + 2, "E".to_string(), false)), "{led:?}");
        }
        for unread in ["#x", "", " ", "\\\n", "\\\n\n", "\\\n#E", "'EOF", "$(a", "\"$(a \"b\")\"", ">f", "(a)"] {
            assert_eq!(heredoc_header(format!("<<{unread}").as_bytes()), None, "{unread}");
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — what each opener hides, held against the shell: the last
    // line stays live in the skeleton wherever bash runs it
    #[cfg(unix)]
    #[test]
    fn no_line_bash_runs_is_hidden_by_an_opener() {
        let mut calls: Vec<String> = ["\\E", "\"E\"", "E\"O\"F", "E'O F'", "$x", "\"$x\"", "${x:-a b}", "$(a b)", "`a b`", "$'E'", "$\"E\"", "9", "2]", "E.x", "E\\\nF", "' E'", "a=b"]
            .iter()
            .map(|w| {
                let term = delimiter(w.as_bytes()).map(|(_, t, _)| String::from_utf8_lossy(&t).into_owned()).unwrap_or_default();
                format!("cat <<{w} >/dev/null\nheld\n{term}\n")
            })
            .collect();
        calls.extend(
            [
                "n=2\n((x=1<<n))\n", "n=2\n((x=1<<2))\n", "n=2; echo $((1<<n))\n", "n=2; echo \"$((1<<n))\"\n", "n=2; if ((1<<n)); then true; fi\n",
                "n=2; for ((i=1;i<1<<n;i++)); do true; done\n", "n=2; ! ((1<<n))\n", "n=2\n((x=1\n<<n))\n", "n=2; ((x=(1<<n)+1)) && true\n", "n=2; (((1<<n)))\n",
                "n=2; echo $(((1<<n)+1))\n", "a[1<<2]=5\n", "a=([1<<2]=5 6)\n", "a[1<<2]+=5\n", "n=2; b=abcdefg; echo ${b:1<<n}\n", "echo $[1<<2]\n",
                "echo $(( $(cat <<E\n5\nE\n) + 1 ))\n", "((cat <<E) ; true)\nheld\nE\n", "cat <((cat <<E\nheld\nE\n))\n", "echo a[1<<2]\nheld\n2]\n",
                "let x=1<<n\nheld\nn\n", "cat <<-E\nheld\n\tE\n", "cat <<E; ((x=1<<2))\nheld\nE\n", "((x=1<<2)); cat <<E\nheld\nE\n", "echo '((' <<E\nheld\nE\n",
                "[[ x =~ (a<<b) ]]\n", "[[ x =~ (a << b)#c|d ]]; true\n", "[[ x =~ (PR)#42 ]]\na[1<<2]=5\n", "[[ x == @(a<<b) ]]\n", "[[ ( x =~ (a\n<<b) ) ]]\n",
                "[[ x != a!(b|c<<d)e && x =~ (f <<g) ]]\n", "true # x <<E\n[[ x == x &&\nx == x ]]\n", "((true); cat <<E)\nheld\nE\n", "[[ x =~ a ]]; cat <<E\nheld\nE\n",
                "[[ x =~ (a) || y == @(c) ]] || cat <<E\nheld\nE\n", "[[ x == \"@\"b ]]; cat <<E\nheld\nE\n", "[[ x &&#c <<E\ny ]]; cat <<E\nheld\nE\n",
                "[[ (x)#c ]] <<F\n]]; cat <<E\nheld\nE\n", "[[ x =~ a #b <<F\n]]; cat <<E\nheld\nE\n",
            ]
            .map(String::from),
        );
        let lead = "n=2; declare -a a\n";
        for shift in [
            "a[1<<n]=5", "b=1 a[1<<n]=5", "b='x y' a[1<<n]=5", ">/dev/null a[1<<n]=5", "2>/dev/null a[1<<n]=5", "<<<x a[1<<n]=5", "&>/dev/null a[1<<n]=5",
            "if a[1<<n]=5; then a[1<<n]=6; fi", "! a[1<<n]=5", "time a[1<<n]=5", "time -p a[1<<n]=5", "{ a[1<<n]=5; }", "f() { a[1<<n]=5; }",
            "function f { a[1<<n]=5; }", "for x in b c; do a[1<<n]=5; done", "for x do a[1<<n]=5; done", "for ((x=0;x<1;x++)); do a[1<<n]=5; done",
            "if (true) then a[1<<n]=5; fi", "case b in b) a[1<<n]=5;; esac", "case b in (c) ;; b) a[1<<n]=5; esac", "case b in b) ;; esac; a[1<<n]=5",
            "echo $(case b in b) a[1<<n]=5;; esac)", "echo $(a[1<<n]=5)", "echo `a[1<<n]=5`", "true && a[1<<n]=5", "true | a[1<<n]=5", "a=([1<<n]=5)",
            "a=( [1<<n]=5\n [2<<n]=6 )", ">/dev/null a=(a[1<<n]=5)", ">/dev/null a=(x $(true) a[1<<n]=5)", "declare a=([1<<n]=5)", "\\\na[1<<n]=5", "a\\\n[1<<n]=5", "i\\\nf a[1<<n]=5; then true; fi", "a[1<<n]\\\n=5",
            "a[1<<n]+=5", "a[ 1 << n ]=5", "(a[1<<n]=5)", "a[a[1<<n]=5]=6", "a[1<<n]=$(true) a[2<<n]=5",
        ] {
            calls.push(format!("{lead}{shift}\n"));
        }
        for opener in [
            "echo a[1<<n]=x", "echo b a[1<<n]=x", "command a[1<<n]=x", "echo [1<<n]", "1a[1<<n]=x", "a-b[1<<n]=x", "'a'[1<<n]=x", "$b[1<<n]=x",
            "b=1 >/dev/null a[1<<n]=x", "if echo a[1<<n]=x\nheld\nn]=x\nthen true; fi; echo a[1<<n]=x", "echo $(true) a[1<<n]=x", "echo `true` a[1<<n]=x",
            "echo \"b\" a[1<<n]=x", "echo b >/dev/null a[1<<n]=x", "echo if a[1<<n]=x", "echo b=1 a[1<<n]=x", "echo \\\na[1<<n]=x",
        ] {
            let term = opener.rsplit("<<").next().unwrap_or_default();
            calls.push(format!("{opener} 2>/dev/null\nheld\n{term}\n"));
        }
        calls.extend(["<<\\\n E", "<< \\\n E", "<<- \\\n E", "<<\\\n-E", "<<-\\\n E", "<< \\\n\\\n E"].map(|o| format!("cat {o} >/dev/null\nheld\nE\n")));
        calls.extend(["<<''", "<<\"\"", "<<\"\\\n\"", "<<$\"\""].map(|o| format!("cat {o} >/dev/null\nheld\n\n")));
        for call in &calls {
            let whole = format!("{call}echo LIVE");
            let out = match std::process::Command::new("bash").arg("-c").arg(&whole).output() {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    use std::io::Write;
                    let _ = writeln!(std::io::stderr(), "skipped: no bash on this host to ask what an opener hides");
                    return;
                }
                out => out.expect("bash answers"),
            };
            assert!(String::from_utf8_lossy(&out.stdout).contains("LIVE"), "bash does not run the last line of {call:?}: {}", String::from_utf8_lossy(&out.stderr));
            let whole = without_comments(&whole).unwrap_or(whole);
            let shown = skeleton(&whole, HD);
            assert!(shown.contains("echo LIVE"), "the skeleton hides the last line of {call:?}");
            assert!(!shown.contains("held"), "the skeleton shows the body of {call:?}");
            let split = super::calls(&whole).unwrap_or_default();
            assert!(split.last().is_some_and(|c| c.words.last().is_some_and(|w| w.value == "LIVE")), "the call split hides the last line of {call:?}");
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — where bash reads an assignment, told by a shift in its
    // subscript: `Some(true)` where one is read, `Some(false)` where the shift opens a heredoc, `None` where the
    // text ahead cannot stand. Bash parses the call and runs none of it.
    #[cfg(unix)]
    fn begins_to_bash(ahead: &str) -> Option<bool> {
        let parse = |call: &str| {
            let out = std::process::Command::new("bash").env("LC_ALL", "C").args(["-n", "-c", "--", call]).output().expect("bash answers");
            String::from_utf8_lossy(&out.stderr).into_owned()
        };
        let refused = |said: &str| said.lines().any(|l| l.contains("syntax error") && !l.contains("end of file") || l.contains("not a valid") || l.contains("matching"));
        let said = parse(&format!("{ahead}a[1<<q]=5\nheld\n"));
        if said.contains("here-document") {
            return Some(false);
        }
        (!refused(&said)).then_some(true)
    }

    // spec: guard-kit/SPEC.md §Testing — the places a command begins, held to bash
    #[cfg(unix)]
    #[test]
    fn a_command_begins_where_bash_says_it_does() {
        use super::super::engine::{decide, Cmd, Shell, Verdict};
        const PIECES: &[&str] = &[
            "if ", "then ", "else ", "elif ", "while ", "until ", "do ", "! ", "time ", "time -p ", "time -- ", "time -p -- ", "coproc ", "coproc N ",
            "true; ", "true\n", "true && ", "true || ", "true | ", "true & ", "true |& ", "; ", "case a in ", "case a in a) ", "case a in (a) ", "case a in\n", "a) ",
            "(a) ", "a|b) ", "a | b) ", "'a b') ", "\"x\"y) ", "true;; ", "true;& ", ";;\n", "esac ", "fi ", "done ", "[[ a ]] ", "[[ a && b ]] ", "((1)) ", "((1 + 2)) ",
            "for x in b c; ", "for x in b c; do ", "for x do ", "for ((;;)) ", "for ((;;)); do ", "for ((;;)) do ", "select x in b; do ", "for x in ", "A=1 ", "A+=1 ",
            "A[1]=2 ", "A[x y]=2 ", "A=(x y) ", "A+=(x\ny) ", "A='x y' ", "A=\"x\" ", ">/dev/null ", "2>/dev/null ", "2>&1 ", ">& f ", "< f ", "{v}>f ", "<<<y ", "<<< 'a b' ",
            "&>f ", ">", "echo ", "echo if ", "echo; ", "'if' ", "\\if ", "i\\\nf ", "a[1]b=2 ", "b\\\n", "\\\n", "export ", "declare A=(x) ", "'x' ", "-p ", "-- ", "N ", "\t",
            "f() ", "f () ", "function f ", "{ ", "( ", "} ", ") ", "true; } ", "true) ", "A=(", "in ", "do\n", "then\n", "# x\n",
            "# alias\n", "# alias a=(\n", "# alias [[ a\n", "# alias case x in\n", "# alias ((\n", "# alias (\n", "# alias x) \n", "# alias; b |\n",
            "a#b ", "$((2#1)) ", "<(a) ", ">(a) ", "[[ a =~ (b)#c ]] ", "[[ a =~ (b <<c) ]]\n", "[[ a == @(b|#c) ]] ", "[[ a =~ b|c && ( d ) ]] ", "[[ a && #b\n( c ) ]] ",
        ];
        const GROUPS: &[&str] = &["f() ", "f () ", "function f ", "{ ", "( ", "} ", ") ", "true; } ", "true) ", "A=("];
        if std::process::Command::new("bash").arg("--version").output().is_err() || begins_to_bash("echo ") != Some(false) {
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), "skipped: no bash on this host that tells where it opens a heredoc");
            return;
        }
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut pick = |n: usize| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as usize % n
        };
        let _knobs = crate::knobenv::lock();
        let host = super::super::host::Host::load(false).expect("the guard's knobs load");
        let blocks = |call: &str| matches!(decide(&Bash, Shell::Bash, &host, &Cmd::new(call), &mut Vec::new()), Some(Verdict::Block(_)));
        let redirects = |piece: &str| piece.contains(['<', '>']);
        let unassigned = |pieces: &[&str]| {
            let mut kept: Vec<&str> = Vec::new();
            for (k, piece) in pieces.iter().enumerate() {
                let mut behind = pieces[k..].iter().take_while(|p| redirects(p) || p.starts_with('A') && p.ends_with(' '));
                if redirects(piece) && !behind.any(|p| *p == "A[x y]=2 ") {
                    while kept.last().is_some_and(|k| k.starts_with('A') && k.ends_with(' ')) {
                        kept.pop();
                    }
                }
                kept.push(piece);
            }
            kept.concat()
        };
        let mut stand: Vec<(Vec<&str>, bool)> = vec![(Vec::new(), false)];
        let (mut begun, mut opened, mut judged, mut wrong) = (0, 0, 0, Vec::new());
        let mut seen = std::collections::HashSet::new();
        for round in 0..PIECES.len() + 1800 {
            let piece = PIECES[if round < PIECES.len() { round } else { pick(PIECES.len()) }];
            let (ahead, grouped) = &stand[if round < PIECES.len() { 0 } else { pick(stand.len()) }];
            let pieces = [ahead.as_slice(), &[piece]].concat();
            let (ahead, grouped) = (pieces.concat(), *grouped || GROUPS.contains(&piece));
            if !seen.insert(ahead.clone()) {
                continue;
            }
            let Some(begins) = begins_to_bash(&ahead) else { continue };
            *(if begins { &mut begun } else { &mut opened }) += 1;
            if skeleton(&format!("{ahead}a[1<<q]=5\nheld\n"), HD).contains("held") != begins {
                wrong.push(format!("bash {} a heredoc behind {ahead:?}", if begins { "opens no" } else { "opens" }));
            }
            let led = |command: &str| blocks(&format!("{ahead}{command}"));
            let named = pieces.iter().rev().skip(1).any(|p| *p == "coproc ") || pieces.contains(&"coproc N ");
            let glued = pieces.iter().rev().find(|p| **p != "\\\n") == Some(&"b\\\n");
            let program = !begins && pieces.iter().any(|p| p.starts_with("time"));
            if !(grouped || named || glued || program || pieces.contains(&"true & ") || pieces.contains(&">(a) ")) && !led("echo ok") {
                judged += 1;
                let begins = begins || begins_to_bash(&unassigned(&pieces)) == Some(true);
                if led("sed -n 1,2p README.md") != begins {
                    wrong.push(format!("a command {} behind {ahead:?}", if begins { "begins" } else { "does not begin" }));
                }
            }
            if ahead.len() < 60 {
                stand.push((pieces, grouped));
            }
        }
        assert!(wrong.is_empty(), "{} places read apart from bash: {:#?}", wrong.len(), &wrong[..wrong.len().min(200)]);
        assert!(begun > 300 && opened > 200 && judged > 300, "bash read {begun} starts and {opened} heredocs, the rules {judged} calls");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — no mark hides a command behind it: not one in a comment the
    // call keeps, in a quoted word, or left open to the call's end
    #[test]
    fn no_open_mark_hides_the_command_on_the_next_line() {
        use super::super::engine::{decide, Cmd, Shell, Verdict};
        let _knobs = crate::knobenv::lock();
        let host = super::super::host::Host::load(false).expect("the guard's knobs load");
        let blocks = |call: &str| matches!(decide(&Bash, Shell::Bash, &host, &Cmd::new(call), &mut Vec::new()), Some(Verdict::Block(_)));
        let reads = |call: &str| matches!(decide(&Bash, Shell::Bash, &host, &Cmd::new(call), &mut Vec::new()), Some(Verdict::Block(why)) if why.contains("'sed'"));
        const READ: &str = "sed -n 1,2p README.md";
        const OPENERS: &[&str] = &[
            "a=(", "a+=(", "a=( b", "[[", "[[ a", "[[ (", "((", "((1", "case x in", "case x", "case x in a", "(", "$(", "$(true; [[", "<(", "{", "${x", "$[1", "a[1",
            "for x in", "for x", "select x", "if", "while", "f()", "function f", "coproc", "time", ")", "x)", ";;",
        ];
        for open in OPENERS {
            for ahead in [
                format!("true # alias {open}"),
                format!("# alias; true && {open}"),
                format!("[[ abc =~ ^(a|b) ]] && true\n# then list {open}"),
                format!("# alias {open}\ntrue\n# {open}"),
                format!("echo '{open}'"),
                format!("alias b=c; echo '{open}'"),
                open.to_string(),
                format!("true; {open}"),
                format!("alias b=c\n{open}"),
            ] {
                assert!(blocks(&format!("{ahead}\n{READ}")), "{ahead:?} hides the next line");
                assert!(blocks(&format!("{ahead}\ntrue\n{READ}")), "{ahead:?} hides the line after the next");
            }
        }
        for hash in ["# (", "echo a#b", "echo ${#x}", "echo $#", "echo $((2#101))", "echo ${x#a}", "echo \\# b", "echo '#' b"] {
            for ahead in [hash.to_string(), format!("alias b=c; {hash}"), format!("alias b=c\n{hash}")] {
                assert!(!reads(&format!("{ahead}\necho ok")), "{ahead:?}");
                assert!(blocks(&format!("{ahead}\n{READ}")), "{ahead:?}");
                assert!(!reads(&format!("{ahead}\na=(\n{READ}\n)")), "{ahead:?} ahead of a list");
                let list = format!("{ahead}; a=(\n{READ}\n)");
                if hash.starts_with('#') {
                    assert!(blocks(&list), "{ahead:?} on the line a list opens");
                } else {
                    assert!(!reads(&list), "{ahead:?} on the line a list opens");
                }
            }
        }
        for text in ["a=( # alias b=(\n@\n)", "a=( # alias )\n@\n)", "[[ a == # alias ]]\n@ ]]", "case x in # alias\n@) true;; esac", "alias b='#'; a=(\n@\n)"] {
            assert!(!reads(&text.replace('@', READ)), "{text:?} holds no command");
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a call twice as long takes no four times as long, over each
    // shape whose cost once grew with the square of its length
    #[test]
    fn a_long_call_is_judged_in_time_that_grows_with_its_length() {
        use super::super::engine::{decide, Cmd, Shell};
        let _knobs = crate::knobenv::lock();
        let host = super::super::host::Host::load(false).expect("the guard's knobs load");
        type Shape = fn(usize) -> String;
        let shapes: [(&str, Shape); 42] = [
            ("a redirect behind many commands", |n| format!("({}ls) > f", "ls; ".repeat(n))),
            ("a long redirect behind many commands", |n| format!("({}ls) > {}", "ls; ".repeat(n), "f".repeat(n))),
            ("many redirects behind many commands", |n| format!("({}ls){}", "ls; ".repeat(n), " > f".repeat(n))),
            ("groups in groups, each with a redirect", |n| "(ls; ".repeat(n) + "ls" + &") > f".repeat(n)),
            ("a heredoc in a group with a redirect", |n| format!("({}ls\n) > f", "cat <<E\nx\nE\n".repeat(n))),
            ("a word with many redirects", |n| "ls a".to_string() + &">f".repeat(n)),
            ("a quoted word with many redirects", |n| "ls \"a\"".to_string() + &">\"f\"".repeat(n)),
            ("a kept comment", |n| "alias\n".to_string() + &"# a=(\n".repeat(n) + "ls"),
            ("a kept comment under many marks", |n| format!("alias {}\n{}ls", "$(".repeat(n), "# [[ (\n".repeat(n))),
            ("a long name ahead of brackets", |n| format!(":;{}{}", "a".repeat(n), "[".repeat(n))),
            ("env", |n| "env ".repeat(n) + "ls"),
            ("a heredoc opener", |n| "cat ".to_string() + &"<<E ".repeat(n)),
            ("coproc", |n| "coproc ".repeat(n) + "ls"),
            ("closing parentheses behind blanks", |n| format!("ls{}{}", " ".repeat(n), ")".repeat(n))),
            ("digits ahead of redirects", |n| format!("ls {}{}", "1".repeat(n), ">".repeat(n))),
            ("a case arm", |n| format!("case a in {} esac", "a) ls;; ".repeat(n))),
            ("an assignment", |n| "A[1]=2 ".repeat(n) + "ls"),
            ("a long word", |n| format!("ls {}", "a".repeat(8 * n))),
            ("a redirect", |n| ">/dev/null ".repeat(n) + "ls"),
            ("time", |n| "time ".repeat(n) + "ls"),
            ("a find in a find", |n| "find . -exec ".repeat(n) + "cat tracked.md ';'"),
            ("a joined line", |n| "\\\n".repeat(n) + "ls"),
            ("quoted spans over several lines", |n| "echo 'a\nb'; ".repeat(n) + "ls"),
            ("a quoted span of many lines", |n| format!("echo 'pid=1\n{}' > .tmp/k.run", "tree=/a\n".repeat(n))),
            ("a record written many times", |n| "echo tree=/a >| .tmp/k.run; ".repeat(n)),
            ("a loop of many statements", |n| format!("while a; do {}done > .tmp/k.run", "echo tree=b; ".repeat(n))),
            ("loops in loops, each with a redirect", |n| "while a; do echo tree=b; ".repeat(n) + &"done > .tmp/k.run; ".repeat(n)),
            ("a case of many patterns", |n| format!("case tree=a in {} esac > .tmp/k.run", "a) ls;; ".repeat(n))),
            ("launches in a row", |n| "a & ".repeat(n) + "echo tree=/a > .tmp/k.run"),
            ("a test of many regexes", |n| format!("[[ {}a ]] # b\nls", "a =~ (b c)#d && ".repeat(n))),
            ("a long regex", |n| format!("[[ a =~ {}b ]] # c\nls", "(a #b)|".repeat(n))),
            ("a regex left open", |n| format!("[[ a =~ {} ]] # c\nls", "(".repeat(n))),
            ("many regexes left open", |n| "[[ a =~ ( ]]; # b\n".repeat(n) + "ls"),
            ("a long pattern", |n| format!("[[ a == {}b ]] # c\nls", "@(a| #b)".repeat(n))),
            ("a long name ahead of patterns left open", |n| format!("[[ a == {}{} ]] # c\nls", "a".repeat(n), "@(".repeat(n))),
            ("a test over many lines", |n| format!("[[ {}a ]] # b\nls", "(a) #c\n&& ".repeat(n))),
            ("shifts", |n| "((1<<2)); a[1<<2]=5; echo $((1<<2)) # b\n".repeat(n / 4) + "ls"),
            ("two groups in a row", |n| "((1); (2)) # b\n".repeat(n / 4) + "ls"),
            ("a group left open around two", |n| "((1); ".repeat(n) + "# b\nls"),
            ("muted comments", |n| "# it's \"a\\\n".repeat(n) + "case a\nin #"),
            ("a muted comment of many quotes", |n| format!("# {}\ncase a\nin #", "\"$(".repeat(n))),
            ("a muted comment of many shifts", |n| format!("# {}\ncase a\nin #", "$'\\'<<".repeat(n))),
        ];
        let took = |call: &str| {
            let cmd = Cmd::new(call);
            let once = || {
                let from = std::time::Instant::now();
                let _ = decide(&Bash, Shell::Bash, &host, &cmd, &mut Vec::new());
                from.elapsed()
            };
            once().min(once())
        };
        let mut slow = Vec::new();
        for (name, shape) in shapes {
            let (short, long) = (shape(4000), shape(8000));
            let mut read = Vec::new();
            let grows = (0..3).all(|_| {
                let (one, two) = (took(&short), took(&long));
                read.push(format!("{one:?}, doubled {two:?}"));
                two.as_millis() > 40 && two > one * 3
            });
            if grows {
                slow.push(format!("{name}: {read:?}"));
            }
        }
        assert!(slow.is_empty(), "{slow:#?}");
    }

    // spec: guard-kit/SPEC.md §The shell guard — an opener with no line after it has no body
    #[test]
    fn the_heredoc_opener_survives_verbatim_and_never_becomes_a_placeholder() {
        for c in [
            "cat <<EOF",
            "cat <<-EOF",
            "cat <<'EOF'",
            "cat <<\"EOF\"",
            "x <<  SPACED",
            "x << \"Q S\"",
            "x <<9BAD",
            "x <<",
        ] {
            assert_eq!(skeleton(c, HD), c, "opener {:?} did not survive", c);
        }
        assert_eq!(skeleton("cat <<<\"here string\"", HD), format!("cat <<<{DQ_MARK}"));
    }

    // spec: guard-kit/SPEC.md §The shell guard — the body runs to its terminator line, which
    // stays live; `hd` blanks every body and `hdq` only a quoted-delimiter one
    #[test]
    fn a_heredoc_body_is_blanked_by_its_class_and_the_terminator_stays_live() {
        let c = "python3 - <<'PY'\nprint('a;b' | c)\nPY\nls";
        assert_eq!(skeleton(c, HD), format!("python3 - <<'PY'\n{HD_MARK}\nPY\nls"));
        assert_eq!(skeleton(c, HDQ), format!("python3 - <<'PY'\n{HD_MARK}\nPY\nls"));
        assert_eq!(skeleton(c, SQDQ), "python3 - <<'PY'\nprint('a;b' | c)\nPY\nls");
        assert_eq!(skeleton("cat <<EOF\n$HOME\nEOF", HDQ), "cat <<EOF\n$HOME\nEOF");
        assert_eq!(skeleton("cat <<-EOF\nx\n\tEOF", HD), format!("cat <<-EOF\n{HD_MARK}\n\tEOF"));
        assert_eq!(skeleton("a <<A <<B\n1\nA\n2\nB", HD), format!("a <<A <<B\n{HD_MARK}\nA\n{HD_MARK}\nB"));
        assert_eq!(skeleton("cat <<EOF\nnever ends", HD), format!("cat <<EOF\n{HD_MARK}\n"));
        assert_eq!(skeleton("cat <<EOF\nnever ends", SQDQ), "cat <<EOF\nnever ends\n");
        assert_eq!(skeleton("cat <<EOF\nEOF", HD), "cat <<EOF\nEOF");
        assert_eq!(Bash.bodies("a <<A <<B\n1\nA\n2\n3\nB"), ["1", "2\n3"]);
        assert_eq!(Bash.bodies("a <<A\n1\nA"), ["1"]);
    }

    // spec: guard-kit/SPEC.md §scan-prompts — the extent is the body plus its terminator line
    #[test]
    fn the_heredoc_extent_covers_the_body_and_the_terminator_line() {
        let c = "python3 - <<'PY'\nx = 1\nPY\nperl -e 1";
        let e = heredoc_extents(c);
        assert_eq!(e.len(), 1);
        assert_eq!(&c[e[0].clone()], "x = 1\nPY");
        let u = "cat <<EOF\nnever ends";
        assert_eq!(&u[heredoc_extents(u)[0].clone()], "never ends");
        assert!(heredoc_extents("cat <<EOF").is_empty());
    }

    // spec: guard-kit/SPEC.md §The shell guard — the strip walks each wrapper's own grammar,
    // nests, and stops at the wrapper whose arguments it cannot walk or that wraps nothing
    #[test]
    fn the_harness_view_strips_the_documented_wrappers_and_stops_where_a_walk_fails() {
        assert_eq!(harness_view("nice -n 5 timeout -s KILL 1.5s time -p git log"), "git log");
        assert_eq!(harness_view("FOO=1 stdbuf -oL xargs grep x"), "grep x");
        assert_eq!(harness_view("sudo git log"), "sudo git log");
        assert_eq!(harness_view("command -v git"), "command -v git");
        assert_eq!(harness_view("xargs -0 grep x"), "xargs -0 grep x");
        assert_eq!(harness_view("timeout abc git log"), "timeout abc git log");
        assert_eq!(harness_view("time"), "time");
        assert_eq!(harness_view("FOO='a b' git log"), "FOO='a b' git log");
        assert_eq!(harness_view("FOO+=1 BAR=2 stdbuf -oL grep x"), "grep x");
        assert_eq!(harness_view("FOO+= git log"), "git log");
        for kept in ["FOO+='a b' git log", "FOO++=1 git log", "+=1 git log", "FOO-=1 git log", "FOO+=1"] {
            assert_eq!(harness_view(kept), kept);
        }
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — operator and target together, fd-dups
    // included, and a read redirect is not a pair
    #[test]
    fn the_redirect_scan_reports_operator_and_target_and_keeps_fd_dups() {
        assert_eq!(redirect_pairs("sort -rn > out.txt").unwrap(), vec!["> out.txt"]);
        assert_eq!(redirect_pairs("cmd 1>>log 2>&-").unwrap(), vec!["1>>log", "2>&-"]);
        assert_eq!(redirect_pairs("cmd 2>&1").unwrap(), vec!["2>&1"]);
        assert_eq!(redirect_pairs("cmd >& out 2>& 1 >&2x &> o").unwrap(), vec![">& out", "2>& 1", ">&2x", "> o"]);
        assert!(redirect_pairs("wc -l < in.txt").unwrap().is_empty());
        assert_eq!(
            redirect_pairs("jq . < a.json > b.json").unwrap(),
            vec!["> b.json"]
        );
        assert_eq!(redirect_pairs("cmd >&2\rx >\r| y >\x0bz").unwrap(), vec![">&2\rx", ">\r", ">\x0bz"]);
        assert_eq!(redirect_pairs("cmd >\tout").unwrap(), vec![">\tout"]);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the dequoted view
    #[test]
    fn the_dequoted_view_aligns_with_the_skeleton_or_refuses() {
        assert_eq!(dequoted("grep 'a b' f").as_deref(), Some("grep a\x01b f"));
        assert_eq!(dequoted("echo \"x;y\" | wc").as_deref(), Some("echo x\x03y | wc"));
        assert_eq!(dequoted("rm x\\ y").as_deref(), Some("rm x\\\x01y"));
        assert_eq!(dequoted("rm x\\\\ y").as_deref(), Some("rm x\\\\ y"));
        assert_eq!(dequoted("rm x\\\ty").as_deref(), Some("rm x\\\x02y"));
        assert_eq!(dequoted("rm 'x\\ y'").as_deref(), Some("rm x\\\x01y"));
        assert_eq!(dequoted("echo a\\;b").as_deref(), Some("echo a\\;b"));
        assert_eq!(dequoted("echo 'open"), None);
        assert_eq!(dequoted("cat <<EOF\nx\nEOF"), None);
        assert_eq!(dequoted("echo 'a\nb'"), None);
        assert_eq!(dequoted("grep $'a b\\x3b' f").as_deref(), Some("grep a\x01b\x03 f"));
        assert_eq!(dequoted("echo $$$'x' $\\\n'y'").as_deref(), Some("echo $$x \\\ny"));
        assert_eq!(dequoted("echo $'a\\nb' $'\\cA'").as_deref(), Some("echo $a\\nb $\\cA"));
    }

    fn faces(t: &str) -> Vec<Vec<(String, String, String)>> {
        let read = word_read(t).unwrap_or_else(|| panic!("{:?} was not read", t));
        read.into_iter()
            .map(|seg| seg.into_iter().map(|w| (w.spelling, w.value, w.live)).collect())
            .collect()
    }

    fn face(s: &str, v: &str, l: &str) -> (String, String, String) {
        (s.to_string(), v.to_string(), l.to_string())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the word read's three faces, index-aligned
    // with the compound split, and nothing where the dequoted view refuses
    #[test]
    fn the_word_read_carries_each_word_s_spelling_value_and_live_text() {
        assert_eq!(
            faces("rm 'two words.md' \"a\\\"b\""),
            vec![vec![
                face("rm", "rm", "rm"),
                face("'two words.md'", "two words.md", SQ_MARK),
                face("\"a\\\"b\"", "a\"b", DQ_MARK),
            ]]
        );
        assert_eq!(
            faces("cat a\\ b '.*\\.md' \\*.md"),
            vec![vec![
                face("cat", "cat", "cat"),
                face("a\\ b", "a b", "a\\ b"),
                face("'.*\\.md'", ".*\\.md", SQ_MARK),
                face("\\*.md", "*.md", "\\*.md"),
            ]]
        );
        assert_eq!(
            faces("rm pre'fix'*.md; ls \\; x | wc"),
            vec![
                vec![face("rm", "rm", "rm"), face("pre'fix'*.md", "prefix*.md", &format!("pre{SQ_MARK}*.md"))],
                vec![face("ls", "ls", "ls"), face("\\;", ";", "\\;"), face("x", "x", "x")],
                vec![face("wc", "wc", "wc")],
            ]
        );
        assert_eq!(faces("a \\\nb"), vec![vec![face("a", "a", "a"), face("b", "b", "b")]]);
        assert_eq!(faces("echo \"a\\nb\"")[0][1].1, "a\\nb");
        assert_eq!(word_read("echo 'open"), None);
        assert_eq!(faces("echo 'a\nb' \"c\n d\"; ls"), vec![
            vec![face("echo", "echo", "echo"), face("'a\nb'", "a\nb", SQ_MARK), face("\"c\n d\"", "c\n d", DQ_MARK)],
            vec![face("ls", "ls", "ls")],
        ]);
        assert_eq!(word_read("a \\&& b"), None);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — an ANSI-C quoted word is read by its resolved
    // value, with a heredoc beside it too, and a locale-translated one reads nothing; an escaped `$`,
    // the pid `$$` and a quoted `$` stay read as written
    #[test]
    fn the_word_read_answers_nothing_on_a_dollar_quoted_word() {
        let target = format!("{DQ_MARK}${SQ_MARK}");
        let resolved = face("\".tmp/\"$'\\056\\056/README.md'", ".tmp/../README.md", &target);
        assert_eq!(faces("cat >> \".tmp/\"$'\\056\\056/README.md'")[0][2], resolved);
        assert_eq!(faces("cat >> \".tmp/\"$'\\056\\056/README.md' <<'EOF'\nx\nEOF")[0][2], resolved);
        assert_eq!(faces("echo $$$'x'")[0][1].1, "$$x");
        assert_eq!(faces("echo \\$$'x'")[0][1].1, "$x");
        assert_eq!(faces("echo \\\\$'x'")[0][1].1, "\\x");
        assert_eq!(faces("echo \\$'x'")[0][1].1, "$x");
        assert_eq!(faces("echo $$'x'")[0][1].1, "$$x");
        assert_eq!(faces("echo \"$\"'x'")[0][1].1, "$x");
        assert_eq!(word_read("cat >> \".tmp/\"$\"../README.md\""), None);
        assert_eq!(word_read("cat >> \".tmp/\"$\"../README.md\" <<'EOF'\nx\nEOF"), None);
        assert_eq!(word_read("echo $$$\"x\""), None);
        assert_eq!(word_read("echo \\$$\"x\""), None);
        assert_eq!(word_read("echo \\\\$\"x\""), None);
        assert_eq!(faces("echo \\$\"x\"")[0][1].1, "$x");
        assert_eq!(faces("echo $$\"x\"")[0][1].1, "$$x");
        assert_eq!(faces("echo '$'\"x\"")[0][1].1, "$x");
        assert_eq!(faces("echo \"a$\"\"x\"")[0][1].1, "a$x");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a word counts its ANSI-C quoted pieces, and
    // the pid, an escaped `$` and a plain quote are none; one the dequoted view holds unresolved marks it
    #[test]
    fn the_word_read_counts_a_word_s_ansi_c_pieces_and_marks_an_unresolved_one() {
        let count = |c: &str| -> Vec<usize> { word_read(c).unwrap()[0].iter().map(Word::ansi_c).collect() };
        let marks = |c: &str| -> Vec<bool> { word_read(c).unwrap()[0].iter().map(Word::unresolved).collect() };
        assert_eq!(count("awk $'BEGIN { \\x73ystem(\"x\") }' f"), [0, 1, 0]);
        assert_eq!(count("cat >> \".tmp/\"$'\\056\\056/x'"), [0, 0, 1]);
        assert_eq!(count("echo $$$'x' a$'b'$'c'"), [0, 1, 2]);
        assert_eq!(count("echo $$'x' \\$'x' 'x' \"x\""), [0, 0, 0, 0, 0]);
        assert_eq!(marks("echo $'a\\nb' $'a\\tb'"), [false, true, false]);
        let w = word_read("echo a$'\\n'c").unwrap()[0][1].clone();
        assert!(w.slice(0, 1).is_some_and(|s| s.unresolved() && s.ansi_c() == 1));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — each escape resolved to the bytes bash gives
    // it, or refused
    #[test]
    fn an_ansi_c_escape_resolves_as_bash_resolves_it_or_refuses() {
        let read = |c: &str| ansi_c(c.as_bytes()).map(|v| String::from_utf8(v).unwrap());
        let reads = |c: &str, v: &str| assert_eq!(read(c).as_deref(), Some(v), "{:?}", c);
        let refuses = |c: &str| assert_eq!(read(c), None, "{:?}", c);
        reads("\\n", "\n");
        reads("\\t", "\t");
        reads("\\r", "\r");
        for c in ["\\a", "\\b", "\\e", "\\E", "\\f", "\\v"] {
            refuses(c);
        }
        reads("\\\\", "\\");
        reads("\\'", "'");
        reads("\\\"", "\"");
        reads("\\?", "?");
        reads("\\101", "A");
        reads("\\56x", ".x");
        refuses("\\7");
        refuses("\\0101");
        refuses("\\777");
        reads("\\x41", "A");
        refuses("\\x4");
        reads("\\x414", "A4");
        reads("\\xg", "\\xg");
        refuses("\\x80");
        reads("\\x{41}g", "Ag");
        reads("\\x{0041}", "A");
        reads("\\x{41", "A");
        refuses("\\x{}");
        reads("\\u41", "A");
        reads("\\u0041", "A");
        refuses("\\U000000e9");
        reads("\\u41g", "Ag");
        refuses("\\cA");
        refuses("\\ca");
        reads("\\cI", "\t");
        reads("\\ci", "\t");
        reads("\\c?", "\u{7f}");
        refuses("\\c\\\\x");
        reads("\\q", "\\q");
        reads("\\8", "\\8");
        reads("a\\c", "a\\c");
        reads("\\x", "\\x");
        reads("\\u", "\\u");
        reads("\\U", "\\U");
        refuses("\\0");
        refuses("\\x00");
        refuses("\\c@");
        refuses("a\\");
        reads("a\\\\", "a\\");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a heredoc read as the skeleton holds it: the
    // opener and the terminator bare, a non-empty body one mark word alone in its segment
    #[test]
    fn the_word_read_reads_a_heredoc_as_the_skeleton_holds_it() {
        let hd = |s: &str| face(s, HD_MARK, HD_MARK);
        let plain = |w: &str| face(w, w, w);
        assert_eq!(faces("cat <<EOF\nx\nEOF"), vec![vec![plain("cat"), plain("<<EOF")], vec![hd("x")], vec![plain("EOF")]]);
        assert_eq!(
            faces("cat >> \".tmp/j.md\" << \"EOF\"\na 'b'\nc\nEOF"),
            vec![
                vec![plain("cat"), plain(">>"), face("\".tmp/j.md\"", ".tmp/j.md", DQ_MARK), plain("<<"), plain("\"EOF\"")],
                vec![hd("a 'b'\nc")],
                vec![plain("EOF")],
            ]
        );
        assert_eq!(faces("cat <<'E\"F'\nx\nE\"F")[2], vec![plain("E\"F")], "a quoted delimiter keeps its quotes");
        assert_eq!(faces("cat <<'EOF'\nEOF\nls"), vec![vec![plain("cat"), plain("<<'EOF'")], vec![plain("EOF")], vec![plain("ls")]], "an empty body adds no segment");
        assert_eq!(
            faces("a <<A <<-B\n1\nA\n2\n\tB"),
            vec![vec![plain("a"), plain("<<A"), plain("<<-B")], vec![hd("1")], vec![plain("A")], vec![hd("2")], vec![plain("B")]],
            "two heredocs on one line"
        );
        assert_eq!(faces("cat <<EOF\nnever\nends"), vec![vec![plain("cat"), plain("<<EOF")], vec![hd("never\nends")]], "a body with no terminator");
        assert_eq!(
            faces("cat <<EOF\nx\nEOF\necho 'a\nb'").last(),
            Some(&vec![plain("echo"), face("'a\nb'", "a\nb", SQ_MARK)]),
            "a quoted span carrying a newline beside a heredoc"
        );
        assert_eq!(faces("cat <<< \"x y\"")[0][2], face("\"x y\"", "x y", DQ_MARK), "a herestring is no heredoc");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a heredoc adds only its own words, over every
    // bash decision-table row one can be appended to
    #[test]
    fn a_heredoc_adds_only_its_own_words_to_every_row_it_can_follow() {
        let table = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../guard-kit/guard-tests/cases.tsv");
        let body = std::fs::read_to_string(table).unwrap();
        let heredocs: [(&str, &[&str], &str); 3] =
            [("<<'EOF'", &["x"], "x"), ("<<EOF", &["a \"b\" \\c"], "a \"b\" \\c"), ("<< \"EOF\"", &[], "")];
        let mut seen = 0usize;
        for line in body.lines() {
            let Some((verdict, cell)) = line.split_once('\t') else { continue };
            if verdict.trim().is_empty() || verdict.starts_with('#') {
                continue;
            }
            if cell.contains(['#']) || ["<<", "@NL@", "$\""].iter().any(|t| cell.contains(t)) || cell.ends_with(['&', '|', ';', '\\']) {
                continue;
            }
            let row = cell.replace("@ROOT@", "/tmp/sandbox").replace("@CR@", "\r");
            let Some(base) = word_read(&row) else {
                assert!(row.contains("$'") || row.contains("\\&&"), "{:?} was not read", row);
                continue;
            };
            for (opener, lines, spelling) in heredocs {
                let mut call = format!("{} {}\n", row, opener);
                for l in lines {
                    call.push_str(l);
                    call.push('\n');
                }
                call.push_str("EOF");
                let mut want = base.clone();
                let last = want.last_mut().expect("a read has a segment");
                last.extend(opener.split(' ').map(|w| Word::new(w, w, w)));
                if !spelling.is_empty() {
                    want.push(vec![Word::new(spelling, HD_MARK, HD_MARK)]);
                }
                want.push(vec![Word::new("EOF", "EOF", "EOF")]);
                let got = word_read(&call).unwrap_or_else(|| panic!("{:?} was not read", call));
                let faces = |r: &[Vec<Word>]| r.iter().map(|s| s.iter().map(|w| (w.spelling.clone(), w.value.clone(), w.live.clone())).collect::<Vec<_>>()).collect::<Vec<_>>();
                assert_eq!(faces(&got), faces(&want), "{:?}", call);
                seen += 1;
            }
        }
        assert!(seen > 0);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — an ANSI-C span with no escape reads as the
    // single-quoted span it re-spells, in the word read and the dequoted view, over every decision-table
    // row carrying one
    #[test]
    fn an_ansi_c_span_reads_as_its_single_quoted_spelling() {
        let table = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../guard-kit/guard-tests/cases.tsv");
        let body = std::fs::read_to_string(table).unwrap();
        let values = |r: Vec<Vec<Word>>| r.into_iter().map(|s| s.into_iter().map(|w| w.value).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut seen = 0usize;
        for line in body.lines() {
            let Some((verdict, cell)) = line.split_once('\t') else { continue };
            if verdict.trim().is_empty() || verdict.starts_with('#') || !cell.contains('\'') || cell.matches('\'').count() % 2 == 1 {
                continue;
            }
            if cell.contains(['\\', '"', '$', '#']) || ["<<", "@NL@"].iter().any(|t| cell.contains(t)) {
                continue;
            }
            let row = cell.replace("@ROOT@", "/tmp/sandbox").replace("@CR@", "\r");
            let mut spelled = String::new();
            for (k, part) in row.split('\'').enumerate() {
                if k > 0 {
                    spelled.push_str(if k % 2 == 1 { "$'" } else { "'" });
                }
                spelled.push_str(part);
            }
            let base = word_read(&row).unwrap_or_else(|| panic!("{:?} was not read", row));
            let got = word_read(&spelled).unwrap_or_else(|| panic!("{:?} was not read", spelled));
            assert_eq!(values(got), values(base), "{:?}", spelled);
            assert_eq!(dequoted(&spelled), dequoted(&row), "{:?}", spelled);
            seen += 1;
        }
        assert!(seen > 0);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — the terminators, including the one a herestring's
    // second `<` opens, and each statement carrying only its own residue
    #[test]
    fn heredoc_residue_follows_the_one_statement_that_opened_it() {
        assert_eq!(heredoc_terms("cat <<'EOF' >> f"), vec!["EOF"]);
        assert_eq!(heredoc_terms("cat <<<\"x\""), vec!["x"]);
        assert_eq!(
            residue_statements(&format!("cat <<'EOF' >> f; ls\n{HD_MARK}\nEOF")),
            vec![format!("cat <<'EOF' >> f\n{HD_MARK}\nEOF"), " ls".to_string()]
        );
        for shift in ["((1<<2))", "a[1<<2]=5", "[[ x =~ (a<<b) ]]"] {
            assert_eq!(
                residue_statements(&format!("{shift}; cat <<'EOF' >> f\n{HD_MARK}\nEOF")),
                vec![shift.to_string(), format!(" cat <<'EOF' >> f\n{HD_MARK}\nEOF")],
                "a shift opens nothing"
            );
        }
        assert_eq!(
            residue_statements(&format!("cat <<A; cat <<B\n{HD_MARK}\nA\n{HD_MARK}\nB")),
            vec!["cat <<A", " cat <<B"],
            "two carriers, and the residue is neither's"
        );
        assert_eq!(residue_statements("a && b\n\nc"), vec!["a ", " b", "c"]);
        assert_eq!(residue_statements("a \\\n > f; b\\\\\nc"), vec!["a  > f", " b\\\\", "c"], "a joined line is one line");
        assert_eq!(
            residue_statements(&format!("cat \\\n <<'EOF' \\\n >> f\n{HD_MARK}\nEOF\nls")),
            vec![format!("cat  <<'EOF'  >> f\n{HD_MARK}\nEOF"), "ls".to_string()]
        );
    }

    fn call_words(t: &str) -> Vec<Vec<String>> {
        calls(t).expect("the call read answers").iter().map(|c| c.words.iter().map(|w| w.value.clone()).collect()).collect()
    }

    fn seps(t: &str) -> Vec<Option<String>> {
        calls(t).expect("the call read answers").into_iter().map(|c| c.separator).collect()
    }

    // spec: guard-kit/SPEC.md §Consumer rules — the call split cuts where bash ends a simple command or a
    // pipeline stage, and a separator inside a redirect operator or a quoted span cuts nothing
    #[test]
    fn the_call_split_cuts_where_bash_ends_a_call() {
        let s = |v: &[&str]| v.iter().map(|x| Some(x.to_string())).collect::<Vec<_>>();
        let mut want = s(&["&&", "||", ";", "|", "|&", "&"]);
        want.push(None);
        assert_eq!(seps("a && b || c; d | e |& f & g"), want);
        assert_eq!(call_words("a && b || c; d | e |& f & g").len(), 7);
        assert_eq!(call_words("a >&2 && b"), vec![vec!["a", ">&2"], vec!["b"]]);
        assert_eq!(call_words("a &>/dev/null; b"), vec![vec!["a", "&>/dev/null"], vec!["b"]]);
        assert_eq!(call_words("a &>>log"), vec![vec!["a", "&>>log"]]);
        assert_eq!(call_words("a <&3"), vec![vec!["a", "<&3"]]);
        assert_eq!(call_words("a >| f"), vec![vec!["a", ">|", "f"]]);
        assert_eq!(call_words("cmd '&&' \"a;b\" x\\;"), vec![vec!["cmd", "&&", "a;b", "x;"]]);
        assert_eq!(seps("a &"), vec![Some("&".to_string())]);
        assert_eq!(seps("a\nb"), vec![Some("\\n".to_string()), None]);
        let hd = calls("cat <<EOF\nx; y\nEOF\nls").expect("the call read answers");
        assert_eq!(hd.iter().map(|c| c.words.iter().map(|w| w.value.as_str()).collect::<Vec<_>>()).collect::<Vec<_>>(), vec![vec!["cat", "<<EOF"], vec!["ls"]]);
        assert_eq!(hd.iter().map(|c| c.heredoc).collect::<Vec<_>>(), vec![true, false]);
    }

    // spec: guard-kit/SPEC.md §Consumer rules — the call split's rulings: a continuation removed, a
    // comment dropped, a heredoc in no word, and a refusal wherever the word read answers nothing
    #[test]
    fn the_call_split_s_rulings_hold_one_case_each() {
        assert_eq!(call_words("ec\\\nho a"), vec![vec!["echo", "a"]]);
        assert_eq!(call_words("echo a \\\nb"), vec![vec!["echo", "a", "b"]]);
        let ps = calls("cat <(ls) >(wc)").expect("the call read answers");
        assert_eq!(ps[0].words.iter().map(|w| w.marks.expanded).collect::<Vec<_>>(), vec![false, true, true]);
        assert!(calls("cat x").expect("the call read answers")[0].words.iter().all(|w| !w.marks.expanded));
        assert_eq!(call_words("a # b; c"), vec![vec!["a"]]);
        assert_eq!(call_words("a # b; c\nd"), vec![vec!["a"], vec!["d"]]);
        assert_eq!(call_words("a#b $# c"), vec![vec!["a#b", "$#", "c"]]);
        assert_eq!(call_words("a;# b\nc"), vec![vec!["a"], vec!["c"]]);
        assert_eq!(call_words("echo a # it's fine"), vec![vec!["echo", "a"]]);
        assert_eq!(call_words("echo a # say \"hi\nb"), vec![vec!["echo", "a"], vec!["b"]]);
        assert_eq!(call_words("x # it's\ncat <<EOF\ny; z\nEOF\nls"), vec![vec!["x"], vec!["cat", "<<EOF"], vec!["ls"]]);
        assert_eq!(call_words("cat <<EOF # it's\nb'c\nEOF"), vec![vec!["cat", "<<EOF"]]);
        assert_eq!(call_words("echo a#b'c d'"), vec![vec!["echo", "a#bc d"]]);
        assert_eq!(call_words("echo '#x' \"# y\" \\#z"), vec![vec!["echo", "#x", "# y", "#z"]]);
        assert_eq!(calls("echo a 'b # c"), None, "a # inside an open quote starts no comment");
        let body = "cat <<'EOF'\n$x {a,b}; y\nEOF\necho y";
        assert_eq!(call_words(body), vec![vec!["cat", "<<'EOF'"], vec!["echo", "y"]]);
        let hd = calls(body).expect("the call read answers");
        assert_eq!(hd.iter().map(|c| c.heredoc).collect::<Vec<_>>(), vec![true, false]);
        assert_eq!(hd[0].separator.as_deref(), Some("\\n"));
        assert_eq!(calls("echo \"x"), None);
        assert_eq!(calls("echo 'x"), None);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a comment is dropped to its newline wherever
    // the shell opens one, whatever it holds
    #[test]
    fn a_comment_is_dropped_where_the_shell_opens_one() {
        for (cmd, kept) in [
            ("# a`b\ntouch x", "\ntouch x"),
            ("# it's\ntouch x", "\ntouch x"),
            ("# say \"hi\ntouch x", "\ntouch x"),
            ("# cat <<EOF\ntouch x", "\ntouch x"),
            ("# a\\\ntouch x", "\ntouch x"),
            ("ls\t# a'b\ntouch x", "ls\t\ntouch x"),
            ("ls;# a'b\ntouch x", "ls;\ntouch x"),
            ("ls |# a'b\nwc", "ls |\nwc"),
            ("ls &&# a'b\nwc", "ls &&\nwc"),
            ("(# a'b\nls)", "(\nls)"),
            ("(ls)# a'b\nwc", "(ls)\nwc"),
            ("a=(# b'c\nd)", "a=(\nd)"),
            ("echo $(ls # it's )\n) x", "echo $(ls \n) x"),
            ("ls \\\n# it's\nwc", "ls \\\n\nwc"),
            ("\\\nls # it's\nwc", "\\\nls \nwc"),
            ("cat <<EOF # it's\nb # c\nEOF\nls", "cat <<EOF \nb # c\nEOF\nls"),
            ("echo ${x# a} # it's\nls", "echo ${x# a} \nls"),
            ("[[ a = b ]] # it's\nls", "[[ a = b ]] \nls"),
            ("(( 1 + 2 )) # it's\nls", "(( 1 + 2 )) \nls"),
            ("echo `date` # it's\nls", "echo `date` \nls"),
            ("ls # a\nwc # b", "ls \nwc "),
            ("f() { ls; } # it's\nwc", "f() { ls; } \nwc"),
            ("for ((i=0; i < 3; i++)); do ls; done # it's", "for ((i=0; i < 3; i++)); do ls; done "),
            ("cat <<-'E' >f # it's\n\t$(\n\tE\nls # it's", "cat <<-'E' >f \n\t$(\n\tE\nls "),
            ("cat <<\"E\" <<F # it's\nF\nE\nE\nF\nls", "cat <<\"E\" <<F \nF\nE\nE\nF\nls"),
            ("echo \"a $x ${y%/*} $((1+2)) $(git log -1) `date`\" # it's", "echo \"a $x ${y%/*} $((1+2)) $(git log -1) `date`\" "),
            ("x=$'a\\'b' # it's", "x=$'a\\'b' "),
            ("echo $'\\'\\x61' # it's", "echo $'\\'\\x61' "),
            ("git $'st\\x61sh' # it's", "git $'st\\x61sh' "),
            ("IFS=$'\\n\\t'; sed 's/\\(a\\)/b/' # it's", "IFS=$'\\n\\t'; sed 's/\\(a\\)/b/' "),
            ("ls 2>&1 &> f >| g <<<h # it's", "ls 2>&1 &> f >| g <<<h "),
            ("[ -f x ] && ls *.[ch] # it's", "[ -f x ] && ls *.[ch] "),
            ("[[ -f x && ! $a < 'b c' ]] || ls # it's", "[[ -f x && ! $a < 'b c' ]] || ls "),
            ("a[1]=2; ls <(ls) # it's", "a[1]=2; ls <(ls) "),
            ("ls # it's\n[[ a =~ ^[0-9]+$ ]]", "ls \n[[ a =~ ^[0-9]+$ ]]"),
            ("ls # it's\ncat <<E\na\n E\nE", "ls \ncat <<E\na\n E\nE"),
            ("echo \"${a[@]}\" ${#a[@]} ${x/[ab]/c} # it's", "echo \"${a[@]}\" ${#a[@]} ${x/[ab]/c} "),
            ("case a in a) ls;; esac # it's\nwc", "case a in a) ls;; esac \nwc"),
            ("case \"$1\" in # it's\n  a|'b c') ls;; # it's\n  # it's\n  (*[0-9]) wc;& # it's\n  *)# it's\n  ls\nesac # it's",
                "case \"$1\" in \n  a|'b c') ls;; \n  \n  (*[0-9]) wc;& \n  *)\n  ls\nesac "),
            ("for x in a; do case $x in a) case b in esac;; esac; done # it's", "for x in a; do case $x in a) case b in esac;; esac; done "),
            ("(case a in a) ls;; esac) # it's", "(case a in a) ls;; esac) "),
            ("ls # it's\na[ #]=1", "ls \na[ #]=1"),
            ("ls # it's\n[[ a =~ ^[0-9]+$ ]] # it's", "ls \n[[ a =~ ^[0-9]+$ ]] "),
            ("[[ x =~ (PR)#42 ]] # it's\nls", "[[ x =~ (PR)#42 ]] \nls"),
            ("[[ x =~ (^| )#[0-9] ]] # it's\nls", "[[ x =~ (^| )#[0-9] ]] \nls"),
            ("[[ x =~ a|#b ]] # it's\nls", "[[ x =~ a|#b ]] \nls"),
            ("[[ x =~ ( #) ]] # it's\nls", "[[ x =~ ( #) ]] \nls"),
            ("[[ x =~ (a #b) ]] # it's\nls", "[[ x =~ (a #b) ]] \nls"),
            ("[[ x =~ a #it's\n]] # b", "[[ x =~ a #it s\n]] # b"),
            ("[[ x =~ a #b\n]]", "[[ x =~ a \n]]"),
            ("[[ (a)#it's\n]] # b", "[[ (a)#it s\n]] # b"),
            ("[[ x &&#it's\ny ]] # b", "[[ x &&#it s\ny ]] # b"),
            ("[[ x ||#it's\ny ]] # b", "[[ x ||#it s\ny ]] # b"),
            ("[[ (#it's\ny) ]] # b", "[[ (#it s\ny) ]] # b"),
            ("[[ !#c ]] # it's\nls", "[[ !#c ]] \nls"),
            ("[[ x == @(a|#b) ]] # it's\nls", "[[ x == @(a|#b) ]] \nls"),
            ("[[ x != !(a| #b)#c ]] # it's\nls", "[[ x != !(a| #b)#c ]] \nls"),
            ("((1<<2)) # it's\nls", "((1<<2)) \nls"),
            ("((1 #2\n)) # it's\nls", "((1 #2\n)) \nls"),
            ("echo $((1<<2)) $[1<<2] # it's\nls", "echo $((1<<2)) $[1<<2] \nls"),
            ("a[1<<2]=5 # it's\nls", "a[1<<2]=5 \nls"),
            ("((1); (2)) # it's\nls", "((1); (2)) \nls"),
        ] {
            assert_eq!(without_comments(cmd).as_deref(), Some(kept), "{:?}", cmd);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the text the rules judge: its comments out, then
    // the blank lines at either end, and never a line a backslash joins
    #[test]
    fn the_judged_text_begins_and_ends_on_a_line_that_holds_something() {
        let judged = |t: &str| super::super::reader::judged(&Bash, t);
        for (cmd, kept) in [
            ("ls\n# it's", "ls"),
            ("# it's\n  # b\nls -l", "ls -l"),
            ("\nls", "ls"),
            (" \t\n\r\n  ls\n\n \t\n", "  ls"),
            ("# it's\n\nls # b\n\nwc\n# c", "ls \n\nwc"),
            ("ls \\\n\n", "ls \\\n"),
            ("ls\\\\\n\n", "ls\\\\"),
            ("\n\n", ""),
            ("# it's", ""),
        ] {
            assert_eq!(judged(cmd).as_deref(), Some(kept), "{:?}", cmd);
        }
        for cmd in ["ls", "  ls ", "ls\n\nwc", "ls \\\n", "\\\n\nls", ""] {
            assert_eq!(judged(cmd), None, "{:?}", cmd);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `#` the shell reads as text keeps its line, and
    // one past a construct the walk cannot follow, or an alias, keeps every line
    #[test]
    fn a_hash_the_shell_reads_as_text_is_kept() {
        for cmd in [
            "ls",
            "a#b",
            "a\\\n#b",
            "echo ''#a; touch x",
            "echo \"\"#a; touch x",
            "echo '# a' \"# b\" \\# c",
            "echo $# x",
            "echo ${#x} ${x# a}; touch x",
            "echo $(ls)#a; touch x",
            "echo ${x}#a; touch x",
            "echo $((16#ff)); touch x",
            "(( 1 #2 )); touch x",
            "[[ a =~ ( #x) ]]; touch x",
            "ls @( #a|b); touch x",
            "ls\r#a; touch x",
            "cat <<EOF\n# it's\nEOF\ntouch x",
            "$(case a in a) echo # b\n;; esac)",
            "echo \"$(echo \"a b\")\" # c",
            "a[ #]=1; touch x",
            "a=([ #]=1 ); touch x",
            "echo $[ 1 #2 ]; touch x",
            "[\\\n[ a =~ ( #b) ]]; touch x",
            "(\\\n( 1 #2 )); touch x",
            "[[ a = `echo ]] #` ]]; touch x",
            "[[ a = #b ]]; touch x",
            "cat <<1\n# $(touch x)\n1",
            "cat <<E\"O\"F\n# $(touch x)\nEOF",
            "cat <<E\na\\\nE\n# $(touch x)\nE",
            "$(cat <<E\na\nE)\n# $(touch x)\nE",
            "ls # its\ncat <<E\na\n E\n#\nE",
            "[[ a =~ #b ]]; touch x",
            "[[ -n #b ]]; touch x",
            "(: >((:) # )); touch x",
            "(: <((:) # )); touch x",
            "alias x='echo \"'\nx # \"; touch x",
            "\\al\\\nias x='echo \"'\nx # \"; touch x",
            "a\"li\"as x='echo \"'\nx # \"; touch x",
            "BASH_ALIASES[x]='echo \"'\nx # \"; touch x",
            "ali$'as' x='echo \"'\nx # \"; touch x",
            "ali$\"as\" x='echo \"'\nx # \"; touch x",
            "$'\\x61lias' x='echo \"'\nx # \"; touch x",
            "$'a\\154ias' x='echo \"'\nx # \"; touch x",
            "$\\\n'\\x61lias' x='echo \"'\nx # \"; touch x",
            "$'\\x{61}lias' x='echo \"'\nx # \"; touch x",
            "$'ali\\0x'as x='echo \"'\nx # \"; touch x",
            "eval $'\\nalias x=\\'echo \"\\''\nx # \"; touch x",
            "eval $'\\cJalias x=\\'echo \"\\''\nx # \"; touch x",
            ": $'\\t'; \\alias x='echo \"'\nx # \"; touch x",
        ] {
            assert_eq!(without_comments(cmd), None, "{:?}", cmd);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a comment a call keeps acts on nothing below it
    #[test]
    fn a_kept_comment_loses_the_marks_that_act_below_it() {
        for (comment, kept) in [
            ("# it's", "# it s"),
            ("# say \"hi", "# say  hi"),
            ("# say \"hi\" 'you'", "# say \"hi\" 'you'"),
            ("# a\\", "# a "),
            ("# a\\\\", "# a\\\\"),
            ("# it\\'s 'a\\'", "# it\\'s 'a\\'"),
            ("# $'a\\' b", "# $ a\\' b"),
            ("# cat <<E <<<b", "# cat   E    b"),
            ("# a) b", "# a) b"),
            ("# \u{e9}'\u{e9}", "# \u{e9} \u{e9}"),
        ] {
            for below in [
                "cat <<E\na\n E\n#\nE", "cat <<E\n#", "$(case a in a) ls;; esac) #", "case a in a) (ls) esac #", "echo case a in #",
                "x=1 case a in #", "case a\nin #", "case a in a#b) ls;; esac",
            ] {
                let muted = (comment != kept).then(|| format!("ls {kept}\n{below}"));
                assert_eq!(without_comments(&format!("ls {comment}\n{below}")), muted, "{:?} above {:?}", comment, below);
            }
        }
    }

    // spec: guard-kit/SPEC.md §Testing — bash's own answer per command: which numbered markers it prints as
    // a line, `None` where there is no bash. It is given no program to run, in a directory of its own.
    #[cfg(unix)]
    fn marks_when_run(name: &str, cmds: &[String]) -> Option<Vec<Vec<usize>>> {
        const RUN: &str = "PATH=/nonexistent; while IFS= read -r -d '' c; do o=$( (eval \"$c\") 2>&1 </dev/null ); r=; \
            for k in 0 1 2; do if [[ $'\\n'$o$'\\n' == *$'\\nran-7f-'$k$'\\n'* ]]; then r+=$k; fi; done; echo \"=$r\"; done";
        let dir = crate::scratch::temp(name);
        let (cwd, list) = (dir.join("cwd"), dir.join("list"));
        std::fs::create_dir_all(&cwd).expect("the scratch directory is made");
        std::fs::write(&list, cmds.iter().map(|c| format!("{}\0", c)).collect::<String>()).expect("the list is written");
        let out = std::process::Command::new("bash")
            .args(["-c", RUN])
            .current_dir(&cwd)
            .stdin(std::fs::File::open(&list).expect("the list opens"))
            .output();
        let out = match out {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                use std::io::Write;
                let _ = writeln!(std::io::stderr(), "skipped: {name}: no bash on this host to ask");
                return None;
            }
            out => out.expect("bash answers"),
        };
        let printed = String::from_utf8_lossy(&out.stdout);
        let digits = |l: &str| l.bytes().filter(u8::is_ascii_digit).map(|c| usize::from(c - b'0')).collect();
        let ran: Vec<Vec<usize>> = printed.lines().map(digits).collect();
        assert_eq!(ran.len(), cmds.len(), "bash answered every command: {}", String::from_utf8_lossy(&out.stderr));
        Some(ran)
    }

    // spec: guard-kit/SPEC.md §Testing — each command a template with `RUN` at every place a marker's `echo`
    // goes; `alike` holds the two verdicts to one where nothing is dropped, `least` is the fewest markers
    // bash must print
    #[cfg(unix)]
    fn a_hash_bash_reads_as_text_hides_nothing(name: &str, templates: &[(String, String)], least: usize, alike: bool) {
        use super::super::engine::{decide, Cmd, Shell, Verdict};
        let numbered = |t: &str| {
            let mut parts = t.split("RUN");
            let first = parts.next().unwrap_or_default().to_string();
            parts.enumerate().fold(first, |text, (k, part)| format!("{text}RUN{k}{part}"))
        };
        let probe = |t: &str| t.replace("RUN", "echo ran-7f-");
        let templates: Vec<(String, String)> = templates.iter().map(|(h, p)| (numbered(h), numbered(p))).collect();
        let kept: Vec<Option<String>> = templates.iter().map(|(hash, _)| without_comments(hash)).collect();
        let hashes = templates.iter().map(|(hash, _)| probe(hash));
        let probes: Vec<String> = hashes.chain(kept.iter().flatten().map(|k| probe(k))).collect();
        let Some(answers) = marks_when_run(name, &probes) else { return };
        let (answers, mut again) = (&answers[..templates.len()], answers[templates.len()..].iter());
        let _knobs = crate::knobenv::lock();
        let host = super::super::host::Host::load(false).expect("the guard's knobs load");
        let blocks = |t: &str, mark: &str| {
            let cmd = Cmd::new(t.replace(mark, "sed -n 1,2p README.md").replace("RUN", "echo "));
            matches!(decide(&Bash, Shell::Bash, &host, &cmd, &mut Vec::new()), Some(Verdict::Block(_)))
        };
        let (mut text, mut dropped, mut changed, mut unlike, mut viewed) = (0, Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (((hash, plain), kept), ran) in templates.iter().zip(&kept).zip(answers) {
            if kept.is_some() && again.next() != Some(ran) {
                changed.push(hash);
            }
            if let Some(kept) = kept.as_ref().filter(|_| hash[comments(hash).1..].contains('#')) {
                let harmless = comments(hash).0.iter().rev().fold(hash.clone(), |text, r| format!("{}#{}", &text[..r.start], &text[r.end..]));
                let ahead = |l: &str| l.split('#').next().unwrap_or_default().to_string();
                let bare = |t: &str, v| Bash.view(t, v).map(|shown| shown.lines().map(ahead).collect::<Vec<_>>());
                if super::super::reader::View::ALL.iter().any(|&v| bare(kept, v) != bare(&harmless, v)) {
                    viewed.push(hash);
                }
            }
            for k in ran {
                text += 1;
                let mark = format!("RUN{k}");
                if kept.as_ref().is_some_and(|kept| !kept.contains(&mark)) {
                    dropped.push(hash);
                }
                let (got, want) = (blocks(hash, &mark), blocks(plain, &mark));
                if kept.is_some() && want && !got || kept.is_none() && alike && got != want {
                    unlike.push(hash);
                }
            }
        }
        assert!(text > least, "bash ran {} markers over {} commands", text, templates.len());
        for (what, found) in [
            ("the walk drops what bash runs", dropped),
            ("bash runs something else once the comments are dropped", changed),
            ("the `#` changes the verdict", unlike),
            ("a kept comment changes a view of what stands outside it", viewed),
        ] {
            assert!(found.is_empty(), "{} in {}: {:#?}", what, found.len(), &found[..found.len().min(40)]);
        }
    }

    #[cfg(unix)]
    const HELD: &[&str] = &[
        "a b", "a=1 b", "a[1]=2", "a[x y]=1", "a=(b c)", "a=([1]=b c)", "a+=(b)", "echo $[ 1 + 2 ]", "echo $((1 + 2))",
        "((1 + 2))", "( (a) )", "(\\\n(1 + 2))", "$(a b)", "$( (a) b)", "echo \"$(a b)\"", "echo \"$(a \"b c\")\"", "`a b`", "echo \"`a b`\"",
        "[[ a = b ]]", "[[ a =~ (b c) ]]", "[[ a =~ b|c ]]", "[[ a && b ]]", "[[ a = `echo ]] ` ]]", "[\\\n[ a = b ]]",
        "[ a = b ]", "[[ a < b ]]", "[[ ]] = a ]]", "echo ${x:-a b}", "echo ${x:-`a b`}", "echo ${x:-\"a }\" b}",
        "echo \"${x:-a \"b c\" d}\"", "echo ${x[a b]}", "echo ${x/a b/c}", "echo $'a\\'b c'", "echo $\"a b\"", "echo 'a b' c",
        "echo \"a b\" c", "echo a\\ b", "echo a\\\nb c", "f() { a b; }", "f () (a b)", "a() ((1 + 2))", "{ a b; }", "if a; then b; fi",
        "case a in a) b;; esac", "case a in (a) b;; esac", "(case a in a) b;; esac)", "echo \"$(case a in a) echo \"b c\";; esac)\"",
        "$(case a in a) b;; (c) d;; esac)", "case a in # it's\n a|b) c;& # d\n # e)\n [0-9]) f;; esac", "case \"$x\" in\n b) c;;& *) { d; } esac",
        "case a in a) case b in b) c;; esac;; esac", "case a in a) (b) esac", "case a in esac", "case a in a) cat <<E;;\nb c\nE\nesac",
        "case a\nin a) b;; esac", "case in in in) b;; esac", "echo case a in b", "if a; then case a in a) b;; esac; fi", "case a in 'a b'|a) esac; b",
        "for x in a b; do c; done", "echo \"${x[@]}\" b", "echo ${x[@]} b", "echo ${x[a # b]} c", "echo ${#x[@]} ${x/[ab]/c d}", "((a) b)", "((a) + (b))",
        "for ((x=0; x<1; x++)); do c; done", "a <(b c) d", "a >(b c) d", "a <((b) c) d", "a >((b) c) d", "(a >((b) c))", "(a <((b) c))", "a <(\\\n(b) c)", "a <( (b) c)", "a > b c", "a 2>&1 b", "a &> b c", "a >| b c", "a <<<b c",
        "a <<<\"b c\" d", "a || b && c", "a | b |& c", "a & b", "! a b", "time a b", "coproc a b", "a \\# b", "a $# b", "a $$ b", "a $'b' c",
        "x=1<<2", "((1<<2))", "let x=1<<2\n2", "a {b,c} d", "a *.[bc] d", "a !(b c) d", "a @(b c) d", "\u{e9} b", "a\u{a0}b c", "a\tb",
        "cat <<E\na b\nE\n", "cat <<E\"F\"\na b\nEF\n", "cat <<\\E\na b\nE\n", "cat <<'E F'\na b\nE F\n", "cat <<1\na b\n1\n", "cat <<!\na b\n!\n",
        "cat <<-E\n\ta b\n\tE\n", "cat <<E\na\\\nE\nb\nE\n", "cat <<E\n E\nb\nE\n", "cat <<$x\na b\n$x\n", "cat <<$(a)\na b\n$(a)\n",
        "$(cat <<E\na b\nE\n)", "cat <<E $(a\nb)\na\nE\n", "cat <<E <<F\na\nE\nb\nF\n", "cat <<E \"a\nb\"\na\nE\n",
        "[[ a =~ (P)x ]]", "[[ a =~ (^| )x[0-9]|y ]]", "[[ a =~ (a\nb) && c ]]", "[[ a =~ \\(a\\ b\"c d\" ]]", "[[ ( a =~ (b c) ) ]]", "[[ a =~ b\n]]",
        "[[ a =~ (b $(echo \")\" ) c)d ]]", "[[ a =~ (a `echo )` b) ]]", "[[ a =~ a$((1<<2))$[1 << 2]b ]]", "[[ ! a =~ b && c ]]", "[[ -n =~ ]]", "[[ -n a =~ b ]]",
        "[[ (a)\n]]", "[[ ( a ) || b\n&& c ]]", "[[ a && ( b\n|| ! c ) ]]", "[[ a == @(a| b)c ]]", "[[ a != !(a\nb|(c d)) ]]", "[[ a = b@(c `echo )` d) ]]",
        "[[ a -ef b || -f c ]]", "[[ a ==\\\n b ]]", "[[ a <\nb ]]", "((1 << 2, 3))", "((1); (2 3))", "((a) ; (cat <<E))\nb c\nE\n", "a[1 << 2]=5", "a[1<<x]=(b c)",
        "a=([1 << 2]=b c)", "echo $((1 << 2)) $[1 << 2] b", "b a[1<<2]=5 c\n2]=5\n", "((1 +\n2)) b", "a[b\nc]=1", "[[ a ]] && ((1 << 2)) # it's\nb",
    ];

    // spec: guard-kit/SPEC.md §Testing — every construct with a ` #` at each of its places, what follows
    // it judged behind the construct, and inside it on the `#`'s own line
    #[cfg(unix)]
    #[test]
    fn a_hash_put_anywhere_in_a_construct_hides_nothing_bash_runs() {
        let mut templates = Vec::new();
        for c in HELD {
            let ends = if c.ends_with('\n') { "RUN" } else { "; RUN" };
            for (p, _) in c.char_indices().chain([(c.len(), ' ')]) {
                let (before, after) = c.split_at(p);
                let put = |mark: &str, held: &str, ends: &str| format!("{before} {mark}{held}{after}{ends}");
                templates.push((put("#", "", ends), put("x", "", ends)));
                templates.push((put("#", " $(RUN >&2) ", ""), put("x", " $(RUN >&2) ", "")));
                templates.push((format!("{before}#{after}{ends}"), format!("{before}x{after}{ends}")));
            }
        }
        a_hash_bash_reads_as_text_hides_nothing("checkwright-comment-places", &templates, 1000, true);
    }

    // spec: guard-kit/SPEC.md §Testing — the same over pieces joined, and constructs nested, at random from one
    // fixed seed
    #[cfg(unix)]
    #[test]
    fn a_hash_among_joined_pieces_hides_nothing_bash_runs() {
        const PIECES: &[&str] = &[
            "a", "x=1", "x=", "a[", "a[1]", "]", "[[ a", "= b", "=~ ", " ]]", "[ ", "[", "(", "((1", "))", ")", "$(a", "$((1", "${x", "${x:-", "}", "`",
            "'", "\"", "$'", "$\"", "\\", "\\\n", " ", " ", " ", " ", "\n", "\n", ";", "&&", "||", "|", "&", "<", "<<E", "<<'E'", "<<-E", "<<1", "\nE\n",
            "\n1\n", "<(", ">(", "<((", ">((", "> f", "=(", "[1]=", "case a in a)", "case a in ", "\ncase \"$x\" in\n", "a)", "(a|b)", "[ab])", ";;", ";&", ";;&",
            "esac", "\nesac", "{ ", " }", "if a", "then ", "then a", "fi", "$[", "!", "@(", "$x", "$#", "${x[@]}", "\"${x[@]}\"", "\u{e9}", "f()", "echo ", "echo a",
        ];
        const HASHES: &[&str] = &[" # ", " #", "#", " # $(RUN >&2) ", "\n#", ";# `RUN >&2` "];
        const ENDS: &[&str] = &["; RUN", "\nRUN", " ;RUN"];
        const SHAPES: &[&str] = &[
            "BODY\nBODY", "BODY; BODY", "BODY && BODY", "BODY # it's\nBODY", "( BODY )", "{ BODY; }", "if BODY; then BODY; else BODY; fi",
            "for x in a b; do BODY; done", "f() { BODY; }; f", "echo \"$(BODY)\"", "$(BODY)", "cat <<E\na 'b\nE\nBODY", "[[ a = a ]] && BODY",
            "case a in a) BODY;; esac", "case \"$x\" in # it's\n  a|b) BODY;; # a\n  # it's\n  *) BODY\nesac", "case a in (a) BODY;& [0-9]) BODY;; esac",
            "case a in *) BODY;;& a)\nBODY;; esac", "x=(a 'b c' [3]=d); echo \"${x[@]}\"; BODY", "echo case a in; BODY", "echo a", "echo 'a b' \"c d\"",
        ];
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut pick = |n: usize| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as usize % n
        };
        let mut templates = Vec::new();
        let place = |s: &str, n: usize| s.char_indices().nth(n).map_or(s.len(), |(p, _)| p);
        for n in 0..4500 {
            let body = if n % 3 == 0 {
                (0..2 + pick(8)).map(|_| PIECES[pick(PIECES.len())]).collect::<String>()
            } else if n % 3 == 1 {
                (0..1 + pick(6)).fold("BODY".to_string(), |text, _| text.replacen("BODY", SHAPES[pick(SHAPES.len())], 1)).replace("BODY", "echo a")
            } else {
                let (outer, inner) = (HELD[pick(HELD.len())], HELD[pick(HELD.len())]);
                let (before, after) = outer.split_at(place(outer, pick(outer.len() + 1)));
                format!("{before}{inner}{after}")
            };
            let (before, after) = body.split_at(place(&body, pick(body.len() + 1)));
            let (hash, end) = (HASHES[pick(HASHES.len())], ENDS[pick(ENDS.len())]);
            let put = |hash: &str| format!("{before}{hash}{after}{end}");
            templates.push((put(hash), put(&hash.replace('#', "x"))));
        }
        a_hash_bash_reads_as_text_hides_nothing("checkwright-comment-pieces", &templates, 200, false);
    }

    // spec: guard-kit/SPEC.md §Testing — a marker first in a function's body, which no rule reads in a plain call either
    #[cfg(unix)]
    fn unread_by_limit(flat: &str, k: &usize) -> bool {
        let mut ahead = flat.split(&format!("RUN{k}")).next().unwrap_or_default();
        loop {
            ahead = ahead.trim_end_matches(' ');
            let word = [
                "if", "then", "else", "do", "while", "time", "!", "-p", "--", "[[ a ]]", "2>/dev/null", "A=1", "A[1]=2", "A=(x y)",
                "case a in a)", "case a in (a)", "case a in\n a|b)", "case a in 'a b'|a)",
            ]
            .into_iter()
            .find(|w| ahead.ends_with(w));
            match word.map(|w| &ahead[..ahead.len() - w.len()]) {
                Some(rest) if !rest.ends_with(|c: char| c.is_ascii_alphanumeric()) => ahead = rest,
                _ => return ["f() (", "f() {"].iter().any(|mark| ahead.ends_with(mark)),
            }
        }
    }

    // spec: guard-kit/SPEC.md §Testing — groups nested in one another and in the constructs a command stands in,
    // at random from one fixed seed: a marker bash prints leads a command in every reading
    #[cfg(unix)]
    #[test]
    fn a_reading_holds_every_command_bash_runs_in_a_group() {
        use super::super::engine::{decide, Cmd, Shell, Verdict};
        const SHAPES: &[&str] = &[
            "(BODY)", "( BODY )", "{ BODY; }", "( (BODY) )", "((BODY); BODY)", "((BODY) && BODY)", "(BODY; BODY)", "{ BODY && BODY; }", "(\nBODY\n)",
            "{\nBODY\n}", "(BODY;)", "( { BODY; } )", "{ (BODY) }", "BODY; BODY", "BODY\nBODY", "BODY && BODY", "BODY || BODY", "! (BODY)", "!(BODY)",
            "time (BODY)", "(BODY) | (BODY)", "(BODY; BODY) 2>&1", "(BODY)2>&1 | BODY", "{ BODY; BODY; } 2>&1 && BODY", "if (BODY); then (BODY); else (BODY); fi",
            "if(BODY)then(BODY)fi", "if { BODY; } then { BODY; } fi", "for x in a b; do (BODY); done", "for ((x=0; x<1; x++)) do (BODY) done",
            "while (BODY); do (BODY); break; done", "case a in a) (BODY);; b) BODY;; esac", "case a in (a) { BODY; } esac", "(case a in a) BODY;; esac)",
            "FN() { (BODY); }; FN", "FN() (BODY); FN", "x=(a 'b c'); (BODY)", "((1 + 2)); (BODY)", "[[ a = a ]] && (BODY)", "cat <<E\n(a 'b\nE\n(BODY)",
            "(cat <<E\n) a\nE\nBODY)", "echo \"$(BODY)\"", "echo $( (BODY) )", "(BODY \\\n)", "echo '(a' \\) \")\"; (BODY)",
            "time -p BODY", "time -- BODY", "time ! BODY", "case a in\n a|b) BODY;;\nesac", "case a in 'a b'|a) BODY;; esac", "if [[ a ]] then BODY; fi",
            "while [[ a ]] do BODY; break; done", "for ((x=0; x<1; x++)) do BODY; done", "A=1 BODY", "A[1]=2 BODY", "A=(x y) BODY", ">/dev/null true; BODY",
            "2>/dev/null BODY", "BODY <<<y",
        ];
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut pick = |n: usize| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as usize % n
        };
        let mut calls = Vec::new();
        for _ in 0..4000 {
            let text = (0..1 + pick(6)).fold("BODY".to_string(), |text, i| {
                let at = pick(text.matches("BODY").count());
                let (p, _) = text.match_indices("BODY").nth(at).unwrap_or_default();
                format!("{}{}{}", &text[..p], SHAPES[pick(SHAPES.len())].replace("FN", &format!("x{i}f")), &text[p + 4..])
            });
            let (n, first) = (text.matches("BODY").count(), pick(text.matches("BODY").count()));
            let leaf = |i: usize| match (i + n - first) % n {
                k if k < 3 => format!("RUN{k}"),
                _ => "echo a".to_string(),
            };
            let mut parts = text.split("BODY");
            let lead = parts.next().unwrap_or_default().to_string();
            calls.push(parts.enumerate().fold(lead, |t, (i, part)| format!("{t}{}{part}", leaf(i))));
        }
        let probes: Vec<String> = calls.iter().map(|c| c.replace("RUN", "echo ran-7f-")).collect();
        let Some(answers) = marks_when_run("checkwright-group-shapes", &probes) else { return };
        let _knobs = crate::knobenv::lock();
        let host = super::super::host::Host::load(false).expect("the guard's knobs load");
        let (mut held, mut lost) = (0, Vec::new());
        for (call, ran) in calls.iter().zip(&answers) {
            for flat in &Bash.ungrouped(call).whole {
                for k in ran.iter().filter(|k| !unread_by_limit(flat, k)) {
                    held += 1;
                    let cmd = Cmd::new(flat.replace(&format!("RUN{k}"), "sed -n 1,2p README.md").replace("RUN", "echo "));
                    if !matches!(decide(&Bash, Shell::Bash, &host, &cmd, &mut Vec::new()), Some(Verdict::Block(_))) {
                        lost.push((call.clone(), flat.clone()));
                    }
                }
            }
        }
        assert!(held > 2000, "bash ran {} markers in a reading", held);
        assert!(lost.is_empty(), "a rule does not see a command of a reading in {}: {:#?}", lost.len(), &lost[..lost.len().min(20)]);
    }

    fn marks_of(word: &str) -> Marks {
        let c = calls(&format!("x {word}")).expect("the call read answers");
        assert_eq!(c.len(), 1, "{word}");
        assert_eq!(c[0].words.len(), 2, "{word}");
        c[0].words[1].marks
    }

    // spec: guard-kit/SPEC.md §Consumer rules — each word carries exactly the marks its pieces earn
    #[test]
    fn each_word_carries_exactly_its_marks() {
        let m = |quoted, escaped, expanded, brace_expanded| Marks { quoted, escaped, expanded, brace_expanded };
        assert_eq!(marks_of("git"), m(false, false, false, false));
        assert_eq!(marks_of("'git'"), m(true, false, false, false));
        assert_eq!(marks_of("g\\it"), m(false, true, false, false));
        assert_eq!(marks_of("$GIT"), m(false, false, true, false));
        assert_eq!(marks_of("\"${G}\""), m(true, false, true, false));
        assert_eq!(marks_of("$(which)"), m(false, false, true, false));
        assert_eq!(marks_of("`which`"), m(false, false, true, false));
        assert_eq!(marks_of("git{,x}"), m(false, false, false, true));
        assert_eq!(marks_of("{a..c}"), m(false, false, false, true));
        assert_eq!(marks_of("{x}"), m(false, false, false, false));
        assert_eq!(marks_of("$'g\\x69t'"), m(true, false, false, false));
        assert_eq!(marks_of("'$GIT'"), m(true, false, false, false));
        assert_eq!(marks_of("\\$GIT"), m(false, true, false, false));
        assert_eq!(marks_of("\"\\$GIT\""), m(true, false, false, false));
        assert_eq!(marks_of("\"$\"x"), m(true, false, false, false));
        assert_eq!(marks_of("${a,b}"), m(false, false, true, false));
        assert_eq!(marks_of("{a','b}"), m(true, false, false, false));
        assert_eq!(marks_of("$$"), m(false, false, true, false));
        assert_eq!(marks_of("cost$"), m(false, false, false, false));
        assert!(calls("x $(which git)").expect("the call read answers")[0].words[1].marks.expanded);
    }
}
