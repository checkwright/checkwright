// spec: guard-kit/SPEC.md §Testing — the variant lane's bash deriver, its two relations and its
// limits ledger; the deriver is a lexer of its own and shares no function with the bash reader.
use super::guard_ps_variants;

pub const QUOTE_FORMS: &[&str] = &["sq", "dq", "esc", "part"];
pub const SITE_KINDS: &[&str] = &["lead", "arg"];
pub const SPACING: &[&str] = &["redirect-tight", "redirect-apart", "dup-apart", "word-glued", "separator-tight"];
pub const WRAP: &str = "wrap-command";
pub const ADDED_WRITES: &[(&str, &str)] = &[
    ("added-write", " >tracked.md"),
    ("added-write-glued", ">tracked.md"),
    ("added-append-glued", ">>tracked.md"),
    ("added-dup-glued", ">&tracked.md"),
];
pub const NOCLOBBER_SELF: &str = "added-noclobber";
pub const DECORATIONS: &[(&str, &str, &str)] = &[
    ("comment-ahead", "# note@NL@", ""),
    ("comments-ahead", "# note@NL@# note@NL@", ""),
    ("blank-ahead", "@NL@", ""),
    ("comment-behind", "", " # note"),
    ("comment-below", "", "@NL@# note"),
];
// spec: guard-kit/SPEC.md §Testing — each group with the plain frame it leaves: a name, the text ahead of
// the cell and behind it, then the same two without the group's marks
pub type Grouping = (&'static str, &'static str, &'static str, &'static str, &'static str);
pub const GROUPINGS: &[Grouping] = &[
    ("group", "(", ")", "", ""),
    ("group-spaced", "( ", " )", "", ""),
    ("group-nested", "( (", ") )", "", ""),
    ("group-first", "(", "; true)", "", "; true"),
    ("group-last", "(true; ", ")", "true; ", ""),
    ("group-after-and", "true && (", ")", "true && ", ""),
    ("group-after-pipe", "true | (", ")", "true | ", ""),
    ("group-negated", "! (", ")", "! ", ""),
    ("group-in-if", "if (", "); then true; fi", "if ", "; then true; fi"),
    ("group-in-then", "if true; then (", "); fi", "if true; then ", "; fi"),
    ("group-in-do", "for x in a; do (", "); done", "for x in a; do ", "; done"),
];
pub const BRACES: &[Grouping] = &[
    ("brace", "{ ", "; }", "", ""),
    ("brace-nested", "( { ", "; } )", "", ""),
    ("brace-after-and", "true && { ", "; }", "true && ", ""),
    ("brace-in-if", "if { ", "; }; then true; fi", "if ", "; then true; fi"),
];
// spec: guard-kit/SPEC.md §Testing — each place a command stands behind a keyword, a `!` or a pipe, with
// the plain frame it leaves
pub const HEADS: &[Grouping] = &[
    ("behind-not", "! ", "", "", ""),
    ("behind-if", "if ", "; then true; fi", "", "; true"),
    ("behind-do", "for x in a; do ", "; done", "", "; true"),
    ("behind-pipe", "true | ", "", "true; ", ""),
];
pub const HEAD_PASSED: &str = "behind-passed";
pub const PASSED: &[(&str, &str)] = &[("group", "group-passed"), ("brace", "brace-passed")];

const RESERVED: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac", "in", "function",
    "select", "time", "coproc",
];
const NAME_TAKERS: &[&str] = &["for", "select", "case", "function"];
const STATEMENT_OPENERS: &[&str] = &["if", "then", "else", "elif", "while", "until", "do", "!", "time"];
const TIME_OPTIONS: &[&str] = &["-p", "--"];
const INELIGIBLE: &[&str] = &["\\", "$", "`", "#", "(", ")", "{", "}", "[[", "<<", "@NL@"];
const NO_WORD_END: &[&str] = &["#", "<<", "@NL@"];

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Variant {
    pub transform: String,
    pub cell: String,
}

pub fn is_transform(name: &str) -> bool {
    name == WRAP
        || SPACING.contains(&name)
        || ADDED_WRITES.iter().any(|(added, _)| *added == name)
        || name == NOCLOBBER_SELF
        || DECORATIONS.iter().any(|(added, _, _)| *added == name)
        || GROUPINGS.iter().chain(BRACES).chain(HEADS).any(|(added, ..)| *added == name)
        || name == HEAD_PASSED
        || PASSED.iter().any(|(_, passed)| *passed == name)
        || guard_ps_variants::TRANSFORMS.contains(&name)
        || name
            .split_once('-')
            .is_some_and(|(form, kind)| QUOTE_FORMS.contains(&form) && SITE_KINDS.contains(&kind))
}

pub fn eligible(cell: &str) -> bool {
    !INELIGIBLE.iter().any(|mark| cell.contains(mark)) && outside(cell).is_some()
}

fn quote(b: u8) -> bool {
    b == b'\'' || b == b'"'
}

fn outside(cell: &str) -> Option<Vec<bool>> {
    let bytes = cell.as_bytes();
    let mut mask = vec![true; bytes.len()];
    let mut at = 0;
    while at < bytes.len() {
        if quote(bytes[at]) {
            let close = at + 1 + bytes[at + 1..].iter().position(|&b| b == bytes[at])?;
            mask[at..=close].fill(false);
            at = close;
        }
        at += 1;
    }
    Some(mask)
}

pub fn takes_added_write(cell: &str) -> bool {
    !NO_WORD_END.iter().any(|mark| cell.contains(mark))
        && outside(cell).is_some()
        && cell.as_bytes().last().is_some_and(|&b| plain(b) || quote(b))
}

pub fn added_writes(cell: &str) -> Vec<Variant> {
    if !takes_added_write(cell) {
        return Vec::new();
    }
    ADDED_WRITES
        .iter()
        .map(|(name, text)| Variant { transform: name.to_string(), cell: format!("{}{}", cell, text) })
        .chain(std::iter::once(Variant { transform: NOCLOBBER_SELF.to_string(), cell: format!("{} >| {}", cell, cell) }))
        .collect()
}

pub fn added_relation(got: &str) -> Held {
    match got {
        "block" | "advise" | "fallthrough" => Held::Holds,
        _ if granted(got) => Held::Limitable,
        _ => Held::Never,
    }
}

// spec: guard-kit/SPEC.md §Testing — each comment or blank line put around a row that decides; one put
// after the row needs its end to be neither inside a quote or a heredoc nor joined to the next line
pub fn decorations(want: &str, cell: &str) -> Vec<Variant> {
    if !matches!(want, "block" | "advise" | "rewrite") {
        return Vec::new();
    }
    DECORATIONS
        .iter()
        .filter(|(_, _, after)| after.is_empty() || takes_comment(cell))
        .map(|(name, ahead, after)| Variant { transform: name.to_string(), cell: format!("{}{}{}", ahead, cell, after) })
        .collect()
}

fn takes_comment(cell: &str) -> bool {
    outside(cell).is_some() && !cell.contains("<<") && !cell.ends_with(['\\', '`'])
}

// spec: guard-kit/SPEC.md §Testing — the place a harmless statement takes beside a refused row
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Place {
    Above,
    Beside,
    Behind,
    PsAbove,
}

impl Place {
    fn put(self, statement: &str, cell: &str) -> String {
        match self {
            Place::Above | Place::PsAbove => format!("{}@NL@{}", statement, cell),
            Place::Beside => format!("{}{}{}", statement, if statement.ends_with('&') { " " } else { "; " }, cell),
            Place::Behind => format!("{} {}", cell, statement),
        }
    }

    // spec: guard-kit/SPEC.md §Testing — the plain statement, the frame of its place's others
    fn plain(self) -> Option<&'static str> {
        match self {
            Place::Above => Some("ahead-plain"),
            Place::Beside => Some("beside-plain"),
            Place::Behind => None,
            Place::PsAbove => Some("ps-ahead-plain"),
        }
    }
}

pub type Statement = (&'static str, Place, &'static str);
pub const STATEMENTS: &[Statement] = &[
    ("ahead-plain", Place::Above, "true"),
    ("ahead-text", Place::Above, "echo 'a@NL@b'"),
    ("ahead-regex", Place::Above, "[[ x =~ (PR)#42 ]]"),
    ("ahead-test", Place::Above, "[[ x =~ a|b ]]"),
    ("ahead-math", Place::Above, "((1<<2))"),
    ("ahead-index", Place::Above, "a[1<<2]=5"),
    ("ahead-comment", Place::Above, "true # x <<E"),
    ("ahead-mark", Place::Above, "true # alias a=("),
    ("ahead-heredoc", Place::Above, "cat <<E@NL@a@NL@E"),
    ("ahead-herestring", Place::Above, "cat <<<a"),
    ("ahead-background", Place::Above, "true >.tmp/a.run &"),
    ("ahead-case", Place::Above, "case a in a) true;; esac"),
    ("ahead-regex-index", Place::Above, "[[ x =~ (PR)#42 ]]@NL@a[1<<2]=5"),
    ("ahead-comment-test", Place::Above, "true # x <<E@NL@[[ x == x &&@NL@x == x ]]"),
    ("beside-plain", Place::Beside, "true"),
    ("beside-regex", Place::Beside, "[[ x =~ (PR)#42 ]]"),
    ("beside-math", Place::Beside, "((1<<2))"),
    ("beside-index", Place::Beside, "a[1<<2]=5"),
    ("beside-herestring", Place::Beside, "cat <<<a"),
    ("beside-background", Place::Beside, "true >.tmp/a.run &"),
    ("comment-after", Place::Behind, "# a) <<E"),
    ("ps-ahead-plain", Place::PsAbove, "Write-Output a"),
    ("ps-ahead-text", Place::PsAbove, "Write-Output 'a@NL@b'"),
    ("ps-ahead-herestring", Place::PsAbove, "Write-Output @'@NL@a@NL@'@"),
    ("ps-ahead-comment", Place::PsAbove, "Write-Output a # x @'"),
];

fn statement(name: &str) -> Option<&'static Statement> {
    STATEMENTS.iter().find(|(known, ..)| *known == name)
}

// spec: guard-kit/SPEC.md §Testing — the statements one shell's rows are asked beside
pub fn statements(bash: bool) -> impl Iterator<Item = &'static Statement> {
    STATEMENTS.iter().filter(move |(_, place, _)| (*place == Place::PsAbove) != bash)
}

// spec: guard-kit/SPEC.md §Testing — each harmless statement put beside a refused row
pub fn stated(want: &str, cell: &str, bash: bool) -> Vec<Variant> {
    if want != "block" {
        return Vec::new();
    }
    statements(bash)
        .filter(|(_, place, _)| *place != Place::Behind || takes_comment(cell))
        .map(|(name, place, text)| Variant { transform: name.to_string(), cell: place.put(text, cell) })
        .collect()
}

// spec: guard-kit/SPEC.md §Testing — a refused row beside a statement still blocks, but where the plain
// statement of its place takes the refusal off; a line of the statement table admits no grant
pub fn stated_relation(got: &str, frame: Option<&str>) -> Held {
    match got {
        "block" => Held::Holds,
        "fallthrough" | "advise" | "note" if frame.is_some_and(|f| f != "block") => Held::Holds,
        "fallthrough" | "advise" | "note" => Held::Limitable,
        _ => Held::Never,
    }
}

pub fn decorated_relation(base: &str, got: &str) -> Held {
    match got {
        "block" => Held::Holds,
        _ if got == base => Held::Holds,
        "fallthrough" | "allow" | "rewrite" => Held::Limitable,
        _ => Held::Never,
    }
}

// spec: guard-kit/SPEC.md §Testing — each group put around a row: every form around one that decides, the
// first form alone, under a name of its own, around any other; a row a closing word cannot follow on its line
// takes none, nor does a carriage return, and a blank keeps two opening marks from reading as arithmetic
pub fn grouped(want: &str, cell: &str, forms: &[Grouping]) -> Vec<Variant> {
    if !closes(cell) {
        return Vec::new();
    }
    let ended = cell.ends_with([';', '&', '|']);
    let decides = matches!(want, "block" | "advise" | "rewrite");
    let named = |name: &'static str| match PASSED.iter().find(|(form, _)| !decides && *form == name) {
        Some((_, passed)) => passed.to_string(),
        None => name.to_string(),
    };
    forms
        .iter()
        .take(if decides { forms.len() } else { 1 })
        .filter(|(_, _, after, _, _)| !(ended && after.starts_with(';')))
        .map(|(name, ahead, after, _, _)| {
            let gap = if ahead.ends_with('(') && cell.starts_with('(') { " " } else { "" };
            Variant { transform: named(name), cell: format!("{}{}{}{}", ahead, gap, cell, after) }
        })
        .collect()
}

// spec: guard-kit/SPEC.md §Testing — a closing word can follow the cell on its line
fn closes(cell: &str) -> bool {
    outside(cell).is_some_and(|mask| !comments(cell, &mask)) && !cell.contains("<<") && !cell.contains("@CR@") && !cell.ends_with(['\\', '`'])
}

// spec: guard-kit/SPEC.md §Testing — each command head put ahead of a row, under one name where the row is
// not refused; a cell opening on a comment or an empty line has no command there, and `!` opens no pipe member,
// where a `time` is a program's name and a shift behind it opens a heredoc
pub fn headed(want: &str, cell: &str) -> Vec<Variant> {
    if cell.starts_with(['#', '@']) {
        return Vec::new();
    }
    HEADS
        .iter()
        .filter(|(_, _, after, ..)| after.is_empty() || (closes(cell) && !cell.ends_with([';', '&', '|'])))
        .filter(|(name, ..)| *name != "behind-pipe" || !(cell.starts_with('!') || cell.starts_with("time ") && cell.contains("<<")))
        .map(|(name, ahead, after, ..)| Variant {
            transform: if refused(want) { name.to_string() } else { HEAD_PASSED.to_string() },
            cell: format!("{}{}{}", ahead, cell, after),
        })
        .collect()
}

fn refused(verdict: &str) -> bool {
    matches!(verdict, "block" | "advise" | "rewrite")
}

// spec: guard-kit/SPEC.md §Testing — a row behind a command head: a refused row stays refused, but where its
// plain frame is not; a row that is not refused stays so, but where its frame is; and a head earns no grant
pub fn headed_relation(base: &str, got: &str, frame: Option<&str>) -> Held {
    let framed = frame.is_some_and(|f| refused(f) == refused(got));
    match got {
        "allow" if base != "allow" => Held::Never,
        "block" | "advise" | "rewrite" | "fallthrough" | "allow" if framed || !refused(base) && !refused(got) => Held::Holds,
        "block" | "advise" if refused(base) && (got == "block" || base != "block") => Held::Holds,
        "block" | "advise" | "rewrite" | "fallthrough" | "allow" => Held::Limitable,
        _ => Held::Never,
    }
}

// spec: guard-kit/SPEC.md §Testing — a derived row's plain frame: a group's text without its marks, or the
// plain statement of a statement's place
pub fn framed(transform: &str, cell: &str) -> Option<String> {
    if let Some((name, place, _)) = statement(transform) {
        let (_, _, plain) = statement(place.plain().filter(|plain| plain != name)?)?;
        return Some(place.put(plain, cell));
    }
    if transform == HEAD_PASSED {
        return Some(format!("{}{}true", cell, if cell.ends_with([';', '&', '|']) { " " } else { "; " }));
    }
    let (_, _, _, ahead, after) = GROUPINGS.iter().chain(BRACES).chain(HEADS).find(|(name, ..)| *name == transform)?;
    Some(format!("{}{}{}", ahead, cell, after))
}

fn comments(cell: &str, mask: &[bool]) -> bool {
    let bytes = cell.as_bytes();
    (0..bytes.len()).any(|at| bytes[at] == b'#' && mask[at] && (at == 0 || b" \t;&|()@".contains(&bytes[at - 1])))
}

// spec: guard-kit/SPEC.md §Testing — a grouped row: a refusal or an advisory holds, a rewrite is refused,
// no other row is, and none is granted; a refusal its plain frame does not get either is none the group lost
pub fn grouped_relation(base: &str, got: &str, frame: Option<&str>) -> Held {
    match (base, got) {
        _ if granted(got) => Held::Never,
        (_, "fallthrough") if frame.is_some_and(|f| !refused(f)) => Held::Holds,
        ("block" | "advise" | "rewrite", "block") | ("advise", "advise") => Held::Holds,
        ("block" | "advise" | "rewrite", "fallthrough") => Held::Limitable,
        (_, "fallthrough") => Held::Holds,
        ("block" | "rewrite", _) => Held::Never,
        (_, "block" | "advise") => Held::Limitable,
        _ => Held::Never,
    }
}

fn blank(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

fn plain(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"_./:%+,-".contains(&b)
}

fn operator_char(b: u8) -> bool {
    b";|&<>".contains(&b)
}

fn tokens(cell: &str, mask: &[bool]) -> Vec<(usize, usize)> {
    let bytes = cell.as_bytes();
    let parts = |at: usize| blank(bytes[at]) && mask[at];
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if parts(at) {
            at += 1;
            continue;
        }
        let start = at;
        while at < bytes.len() && !parts(at) {
            at += 1;
        }
        out.push((start, at));
    }
    out
}

fn closes_statement(token: &str) -> bool {
    if token.ends_with(">&") || token.ends_with("<&") {
        return false;
    }
    token.ends_with(';') || token.ends_with('|') || token.ends_with('&')
}

struct Site {
    start: usize,
    len: usize,
    lead: bool,
}

fn sites(cell: &str, mask: &[bool]) -> Vec<Site> {
    let toks = tokens(cell, mask);
    let (mut out, mut timed) = (Vec::new(), false);
    for (i, &(start, end)) in toks.iter().enumerate() {
        let token = &cell[start..end];
        let behind_time = timed;
        timed = token == "time" || timed && TIME_OPTIONS.contains(&token);
        let prev = i.checked_sub(1).map(|p| &cell[toks[p].0..toks[p].1]);
        let len = token.bytes().take_while(|&b| plain(b)).count();
        let (head, rest) = token.split_at(len);
        let descriptor = head.bytes().all(|b| b.is_ascii_digit()) && rest.starts_with(['<', '>']);
        if token.contains(['@', '\'', '"'])
            || len < 2
            || RESERVED.contains(&head)
            || !rest.bytes().next().map_or(true, operator_char)
            || descriptor
            || prev.is_some_and(|p| NAME_TAKERS.contains(&p))
            || behind_time && timed
        {
            continue;
        }
        let lead = behind_time || prev.map_or(true, |p| STATEMENT_OPENERS.contains(&p) || closes_statement(p));
        out.push(Site { start, len, lead });
    }
    out
}

fn spliced(cell: &str, from: usize, to: usize, with: &str) -> String {
    format!("{}{}{}", &cell[..from], with, &cell[to..])
}

fn quote_variants(cell: &str, mask: &[bool], out: &mut Vec<Variant>) {
    for site in sites(cell, mask) {
        let head = &cell[site.start..site.start + site.len];
        let (front, back) = head.split_at(site.len / 2);
        let kind = if site.lead { "lead" } else { "arg" };
        for (form, text) in [
            ("sq", format!("'{}'", head)),
            ("dq", format!("\"{}\"", head)),
            ("esc", format!("\\{}", head)),
            ("part", format!("{}'{}'", front, back)),
        ] {
            out.push(Variant {
                transform: format!("{}-{}", form, kind),
                cell: spliced(cell, site.start, site.start + site.len, &text),
            });
        }
    }
}

fn blanks_before(bytes: &[u8], at: usize) -> usize {
    bytes[..at].iter().rev().take_while(|&&b| blank(b)).count()
}

fn blanks_after(bytes: &[u8], at: usize) -> usize {
    bytes[at..].iter().take_while(|&&b| blank(b)).count()
}

fn redirect_variants(cell: &str, mask: &[bool], out: &mut Vec<Variant>) {
    let bytes = cell.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if !mask[at] || (bytes[at] != b'<' && bytes[at] != b'>') {
            at += 1;
            continue;
        }
        let start = at;
        let mut end = at + 1;
        if bytes[start] == b'>' && bytes.get(end) == Some(&b'>') {
            end += 1;
        }
        at = end;
        if start > 0 && b"&<>".contains(&bytes[start - 1]) {
            continue;
        }
        let next = bytes.get(end).copied();
        if next == Some(b'&') {
            let digits = bytes[end + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
            let after = bytes.get(end + 1 + digits).copied();
            if end == start + 1 && bytes[start] == b'>' && digits > 0 && after.map_or(true, |b| blank(b) || b";|&".contains(&b))
            {
                out.push(Variant { transform: "dup-apart".to_string(), cell: spliced(cell, end + 1, end + 1, " ") });
            }
            continue;
        }
        if next.is_some_and(operator_char) {
            continue;
        }
        let gap = blanks_after(bytes, end);
        if bytes.get(end + gap).is_some_and(|&b| !operator_char(b)) {
            let (name, with) = if gap > 0 { ("redirect-tight", "") } else { ("redirect-apart", " ") };
            out.push(Variant { transform: name.to_string(), cell: spliced(cell, end, end + gap, with) });
        }
        let lead = blanks_before(bytes, start);
        let word_end = start - lead;
        if lead > 0 && word_end > 0 && plain(bytes[word_end - 1]) && !bytes[word_end - 1].is_ascii_digit() {
            out.push(Variant { transform: "word-glued".to_string(), cell: spliced(cell, word_end, start, "") });
        }
    }
}

fn separator_variants(cell: &str, mask: &[bool], out: &mut Vec<Variant>) {
    let bytes = cell.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let prev = at.checked_sub(1).map(|p| bytes[p]);
        let next = bytes.get(at + 1).copied();
        let len = match bytes[at] {
            _ if !mask[at] => 0,
            b';' if next != Some(b';') && next != Some(b'&') && prev != Some(b';') => 1,
            b'&' if next == Some(b'&') && prev.map_or(true, |b| !b"&<>|".contains(&b)) => 2, // status-literal-exempt: an operator's byte length
            b'|' if prev != Some(b'>') && prev != Some(b'|') => match next {
                Some(b'|') | Some(b'&') => 2, // status-literal-exempt: an operator's byte length
                _ => 1,
            },
            _ => 0,
        };
        if len == 0 {
            at += 1;
            continue;
        }
        let (start, end) = (at, at + len);
        at = end;
        if bytes.get(end).is_some_and(|&b| b"&|;".contains(&b)) {
            continue;
        }
        let (lead, trail) = (blanks_before(bytes, start), blanks_after(bytes, end));
        if lead + trail > 0 && start > lead {
            out.push(Variant {
                transform: "separator-tight".to_string(),
                cell: format!("{}{}{}", &cell[..start - lead], &cell[start..end], &cell[end + trail..]),
            });
        }
    }
}

pub fn derive(cell: &str) -> Vec<Variant> {
    let mut out = Vec::new();
    let Some(mask) = outside(cell).filter(|_| eligible(cell)) else {
        return out;
    };
    let mask = mask.as_slice();
    quote_variants(cell, mask, &mut out);
    redirect_variants(cell, mask, &mut out);
    separator_variants(cell, mask, &mut out);
    let first = tokens(cell, mask).first().map(|t| t.0);
    if sites(cell, mask).first().is_some_and(|s| Some(s.start) == first) {
        out.push(Variant { transform: WRAP.to_string(), cell: format!("command {}", cell) });
    }
    out
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Held {
    Holds,
    Limitable,
    Never,
}

pub fn relation(base: &str, got: &str, transform: &str) -> Held {
    if granted(base) && granted(got) && quoting(transform) {
        return Held::Never;
    }
    let holds: &[&str] = match base {
        "advise" => &["advise", "block"],
        "note" => &["note", "block"],
        "fallthrough" => &["fallthrough", "block"],
        "allow" | "rewrite" => &["allow", "rewrite", "fallthrough", "block"],
        _ => &["block"],
    };
    if holds.contains(&got) {
        Held::Holds
    } else if granted(got) || got == "fallthrough" {
        Held::Limitable
    } else {
        Held::Never
    }
}

// spec: guard-kit/SPEC.md §Testing — a transform adding a quote or a backslash, which the literal test
// refuses a grant on.
fn quoting(transform: &str) -> bool {
    transform.split_once('-').is_some_and(|(form, kind)| QUOTE_FORMS.contains(&form) && SITE_KINDS.contains(&kind))
}

fn granted(got: &str) -> bool {
    got == "allow" || got == "rewrite"
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Admit {
    Admitted,
    NoLimit,
    BelowFloor,
}

struct Limit {
    grants: bool,
    rule: String,
    transform: String,
    failed: bool,
    granted: bool,
}

pub struct Ledger {
    limits: Vec<Limit>,
}

impl Ledger {
    pub fn parse(rows: &[Vec<String>], path: &str) -> Result<Ledger, String> {
        let mut limits: Vec<Limit> = Vec::new();
        for row in rows {
            let (floor, rule, transform) = (row[0].as_str(), row[1].as_str(), row[2].as_str());
            let grants = match floor {
                "allow" => true,
                "fallthrough" => false,
                _ => return Err(format!("{}: floor '{}' is neither 'fallthrough' nor 'allow'", path, floor)),
            };
            if !is_transform(transform) {
                return Err(format!("{}: '{}' (rule {}) names no transform of the variant lane", path, transform, rule));
            }
            if limits.iter().any(|l| l.rule == rule && l.transform == transform) {
                return Err(format!("{}: rule {} and transform {} are named by two rows", path, rule, transform));
            }
            limits.push(Limit {
                grants,
                rule: rule.to_string(),
                transform: transform.to_string(),
                failed: false,
                granted: false,
            });
        }
        Ok(Ledger { limits })
    }

    pub fn len(&self) -> usize {
        self.limits.len()
    }

    pub fn admit(&mut self, section: Option<&str>, transform: &str, got: &str) -> Admit {
        let Some(limit) = self
            .limits
            .iter_mut()
            .find(|l| Some(l.rule.as_str()) == section && l.transform == transform)
        else {
            return Admit::NoLimit;
        };
        limit.failed = true;
        limit.granted |= granted(got);
        if granted(got) && !limit.grants {
            Admit::BelowFloor
        } else {
            Admit::Admitted
        }
    }

    pub fn stale(&self) -> Vec<String> {
        let mut out = Vec::new();
        for l in &self.limits {
            if !l.failed {
                out.push(format!(
                    "limit row '{} {}' admits a re-spelling that no longer fails: delete the row",
                    l.rule, l.transform
                ));
            } else if l.grants && !l.granted {
                out.push(format!(
                    "limit row '{} {}' has floor 'allow' and no failing re-spelling under it is granted: tighten it to 'fallthrough'",
                    l.rule, l.transform
                ));
            }
        }
        out
    }
}

struct Listed {
    at: usize,
    rule: String,
    row: String,
    transforms: Vec<(String, bool)>,
    held: bool,
}

impl Listed {
    fn lost(&self) -> Vec<&str> {
        self.transforms.iter().filter(|(_, lost)| *lost).map(|(name, _)| name.as_str()).collect()
    }
}

#[derive(Default)]
struct Group {
    comment: String,
    rows: String,
    has_rows: bool,
}

// spec: guard-kit/SPEC.md §Testing — the statement table: each row a statement may hide, held from both
// sides, beside the rows lost in this run that it does not list
pub struct Listing {
    lines: Vec<Listed>,
    opened: Vec<(String, String, Vec<String>)>,
}

impl Listing {
    // spec: guard-kit/SPEC.md §Testing — each row beside the index of its line in the file
    pub fn parse(rows: Vec<(usize, Vec<String>)>, path: &str) -> Result<Listing, String> {
        let mut lines: Vec<Listed> = Vec::new();
        for (at, cells) in rows {
            let [rule, names, row] = cells.as_slice() else {
                return Err(format!("{}: line {} is no row of three columns", path, at + 1));
            };
            if row.is_empty() {
                return Err(format!("{}: line {} (rule {}) names no row", path, at + 1, rule));
            }
            if lines.iter().any(|l| l.rule == *rule && l.row == *row) {
                return Err(format!("{}: '{}' is named by two lines of rule {}", path, row, rule));
            }
            let mut transforms: Vec<(String, bool)> = Vec::new();
            for name in names.split(',') {
                if statement(name).is_none() {
                    return Err(format!("{}: '{}' (rule {}) names no statement of the variant lane", path, name, rule));
                }
                if transforms.iter().any(|(known, _)| known == name) {
                    return Err(format!("{}: '{}' names {} twice", path, row, name));
                }
                transforms.push((name.to_string(), false));
            }
            lines.push(Listed { at, rule: rule.to_string(), row: row.to_string(), transforms, held: false });
        }
        Ok(Listing { lines, opened: Vec::new() })
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    fn line(&mut self, section: Option<&str>, row: &str) -> Option<&mut Listed> {
        self.lines.iter_mut().find(|l| Some(l.rule.as_str()) == section && l.row == row)
    }

    pub fn hold(&mut self, section: Option<&str>, row: &str) {
        if let Some(line) = self.line(section, row) {
            line.held = true;
        }
    }

    // spec: guard-kit/SPEC.md §Testing — whether the table lists a lost row under its statement
    pub fn admit(&mut self, section: Option<&str>, row: &str, transform: &str) -> bool {
        let listed = self.line(section, row).and_then(|l| l.transforms.iter_mut().find(|(name, _)| name == transform));
        listed.map(|(_, lost)| *lost = true).is_some()
    }

    pub fn open(&mut self, section: &str, row: &str, transform: &str) {
        match self.opened.iter_mut().find(|(rule, at, _)| rule == section && at == row) {
            Some((.., names)) if names.iter().any(|name| name == transform) => {}
            Some((.., names)) => names.push(transform.to_string()),
            None => self.opened.push((section.to_string(), row.to_string(), vec![transform.to_string()])),
        }
    }

    // spec: guard-kit/SPEC.md §Testing — the closed side: a statement that hides its row no longer, and a
    // line that names no row
    pub fn closed(&self) -> Vec<String> {
        let mut out = Vec::new();
        for l in &self.lines {
            if !l.held {
                out.push(format!("'{}' names no row of rule {} in any table — drop the line", l.row, l.rule));
                continue;
            }
            let gone: Vec<&str> = l.transforms.iter().filter(|(_, lost)| !lost).map(|(name, _)| name.as_str()).collect();
            if !gone.is_empty() {
                let whole = gone.len() == l.transforms.len();
                let act = if whole { "drop the line" } else { "drop it from the line" };
                out.push(format!("'{}' no longer needs {} — {}", l.row, gone.join(", "), act));
            }
        }
        out
    }

    // spec: guard-kit/SPEC.md §Testing — each opened row as the line that would list it, joined to what its
    // line lists already
    pub fn unlisted(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        for (rule, row, opened) in std::mem::take(&mut self.opened) {
            let mut names: Vec<String> =
                self.line(Some(&rule), &row).map_or(Vec::new(), |l| l.lost().iter().map(|n| n.to_string()).collect());
            names.extend(opened);
            out.push(format!("{}\t{}\t{}", rule, names.join(","), row));
        }
        out
    }

    // spec: guard-kit/SPEC.md §Testing — the table without its closed side: it takes names and lines out and
    // adds none, and a comment goes with the last line under it
    pub fn shrunk(&self, body: &str) -> String {
        let mut groups: Vec<Group> = Vec::new();
        for (at, text) in body.lines().enumerate() {
            let line = self.lines.iter().find(|l| l.at == at);
            if groups.last().map_or(true, |g| line.is_none() && (g.has_rows || text.trim().is_empty())) {
                groups.push(Group::default());
            }
            let Some(last) = groups.last_mut() else { continue };
            let Some(line) = line else {
                last.comment.push_str(&format!("{}\n", text));
                continue;
            };
            last.has_rows = true;
            if !line.lost().is_empty() {
                last.rows.push_str(&format!("{}\t{}\t{}\n", line.rule, line.lost().join(","), line.row));
            }
        }
        groups.iter().filter(|g| !g.has_rows || !g.rows.is_empty()).map(|g| format!("{}{}", g.comment, g.rows)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(cell: &str, transform: &str) -> Vec<String> {
        derive(cell).into_iter().filter(|v| v.transform == transform).map(|v| v.cell).collect()
    }

    // spec: guard-kit/SPEC.md §Testing — each statement on a literal row, in its place
    #[test]
    fn each_statement_stands_beside_a_refused_row() {
        let shown = |cell: &str, bash: bool| -> Vec<(String, String)> {
            stated("block", cell, bash).into_iter().map(|v| (v.transform, v.cell)).collect()
        };
        let want = |rows: &[(&str, &str)]| -> Vec<(String, String)> {
            rows.iter().map(|(name, cell)| (name.to_string(), cell.to_string())).collect()
        };
        assert_eq!(
            shown("rm f", true),
            want(&[
                ("ahead-plain", "true@NL@rm f"),
                ("ahead-text", "echo 'a@NL@b'@NL@rm f"),
                ("ahead-regex", "[[ x =~ (PR)#42 ]]@NL@rm f"),
                ("ahead-test", "[[ x =~ a|b ]]@NL@rm f"),
                ("ahead-math", "((1<<2))@NL@rm f"),
                ("ahead-index", "a[1<<2]=5@NL@rm f"),
                ("ahead-comment", "true # x <<E@NL@rm f"),
                ("ahead-mark", "true # alias a=(@NL@rm f"),
                ("ahead-heredoc", "cat <<E@NL@a@NL@E@NL@rm f"),
                ("ahead-herestring", "cat <<<a@NL@rm f"),
                ("ahead-background", "true >.tmp/a.run &@NL@rm f"),
                ("ahead-case", "case a in a) true;; esac@NL@rm f"),
                ("ahead-regex-index", "[[ x =~ (PR)#42 ]]@NL@a[1<<2]=5@NL@rm f"),
                ("ahead-comment-test", "true # x <<E@NL@[[ x == x &&@NL@x == x ]]@NL@rm f"),
                ("beside-plain", "true; rm f"),
                ("beside-regex", "[[ x =~ (PR)#42 ]]; rm f"),
                ("beside-math", "((1<<2)); rm f"),
                ("beside-index", "a[1<<2]=5; rm f"),
                ("beside-herestring", "cat <<<a; rm f"),
                ("beside-background", "true >.tmp/a.run & rm f"),
                ("comment-after", "rm f # a) <<E"),
            ])
        );
        assert_eq!(
            shown("cat f", false),
            want(&[
                ("ps-ahead-plain", "Write-Output a@NL@cat f"),
                ("ps-ahead-text", "Write-Output 'a@NL@b'@NL@cat f"),
                ("ps-ahead-herestring", "Write-Output @'@NL@a@NL@'@@NL@cat f"),
                ("ps-ahead-comment", "Write-Output a # x @'@NL@cat f"),
            ])
        );
        for cell in ["cat <<E@NL@a@NL@E", "rm f\\", "echo 'a"] {
            assert!(!shown(cell, true).iter().any(|(name, _)| name == "comment-after"), "{} takes no comment behind it", cell);
        }
        for want in ["fallthrough", "advise", "allow", "rewrite", "note"] {
            assert!(stated(want, "rm f", true).is_empty(), "{} is no refusal", want);
        }
        assert!(STATEMENTS.iter().all(|(name, ..)| !is_transform(name)), "a limit row names no statement");
    }

    // spec: guard-kit/SPEC.md §Testing — the frame is the plain statement of the same place, and a row it
    // frees is held behind no other statement there
    #[test]
    fn a_statement_is_judged_against_the_plain_one_of_its_place() {
        assert_eq!(framed("ahead-regex", "rm f").as_deref(), Some("true@NL@rm f"));
        assert_eq!(framed("beside-background", "rm f").as_deref(), Some("true; rm f"));
        assert_eq!(framed("ps-ahead-comment", "rm f").as_deref(), Some("Write-Output a@NL@rm f"));
        for name in ["ahead-plain", "beside-plain", "ps-ahead-plain", "comment-after"] {
            assert_eq!(framed(name, "rm f"), None, "{}", name);
        }
        assert_eq!(stated_relation("block", None), Held::Holds);
        for got in ["fallthrough", "advise", "note"] {
            assert_eq!(stated_relation(got, None), Held::Limitable, "{}", got);
            assert_eq!(stated_relation(got, Some("block")), Held::Limitable, "{}", got);
            assert_eq!(stated_relation(got, Some("fallthrough")), Held::Holds, "{}", got);
        }
        for got in ["allow", "rewrite", "exit3", "unknown"] {
            assert_eq!(stated_relation(got, Some("fallthrough")), Held::Never, "{}", got);
        }
    }

    fn listing(body: &str) -> Result<Listing, String> {
        let rows = body.lines().enumerate().filter(|(_, l)| l.contains('\t'));
        Listing::parse(rows.map(|(at, l)| (at, l.splitn(3, '\t').map(str::to_string).collect())).collect(), "t.tsv")
    }

    // spec: guard-kit/SPEC.md §Testing — the table is held from both sides, and made smaller it never
    // grows: a name or a line that closed goes, with the comment of an emptied group
    #[test]
    fn a_statement_table_is_held_from_both_sides_and_only_shrinks() {
        let body = "# head\n\n# one\nr\tahead-regex,ahead-math\trm f\nr\tahead-regex\ttrue\trm g\n# two\nr\tahead-test\trm h\ns\tahead-test\trm f\n";
        let mut table = listing(body).expect("parses");
        table.hold(Some("r"), "rm f");
        table.hold(Some("r"), "true\trm g");
        table.hold(Some("r"), "rm h");
        assert!(table.admit(Some("r"), "rm f", "ahead-math"));
        assert!(table.admit(Some("r"), "true\trm g", "ahead-regex"));
        assert!(!table.admit(Some("r"), "rm f", "ahead-index"), "a listed row lists its own statements alone");
        assert!(!table.admit(Some("s"), "rm g", "ahead-regex") && !table.admit(None, "rm f", "ahead-math"));
        table.open("r", "rm f", "ahead-index");
        table.open("r", "rm f", "ahead-case");
        table.open("s", "rm i", "ahead-test");
        assert_eq!(
            table.closed(),
            [
                "'rm f' no longer needs ahead-regex — drop it from the line",
                "'rm h' no longer needs ahead-test — drop the line",
                "'rm f' names no row of rule s in any table — drop the line",
            ]
        );
        assert_eq!(table.unlisted(), ["r\tahead-math,ahead-index,ahead-case\trm f", "s\tahead-test\trm i"]);
        assert_eq!(table.shrunk(body), "# head\n\n# one\nr\tahead-math\trm f\nr\tahead-regex\ttrue\trm g\n");
    }

    #[test]
    fn a_statement_table_it_cannot_read_is_refused() {
        for (body, why) in [
            ("r\tsq-lead\trm f", "names no statement"),
            ("r\tahead-regex,\trm f", "names no statement"),
            ("r\tahead-regex,ahead-regex\trm f", "twice"),
            ("r\tahead-regex\trm f\nr\tahead-math\trm f", "two lines"),
            ("r\tahead-regex\t", "names no row"),
        ] {
            let said = listing(body).err().unwrap_or_default();
            assert!(said.contains(why), "{:?}: {:?}", body, said);
        }
        assert!(listing("r\tahead-regex\trm f\ns\tahead-regex\trm f").is_ok(), "a row may stand under two rules");
    }

    #[test]
    fn each_quote_form_respells_a_lead_and_an_arg_site() {
        assert_eq!(cells("cd deploy", "sq-lead"), ["'cd' deploy"]);
        assert_eq!(cells("cd deploy", "dq-lead"), ["\"cd\" deploy"]);
        assert_eq!(cells("cd deploy", "esc-lead"), ["\\cd deploy"]);
        assert_eq!(cells("cd deploy", "part-lead"), ["c'd' deploy"]);
        assert_eq!(cells("cd deploy", "sq-arg"), ["cd 'deploy'"]);
        assert_eq!(cells("cd deploy", "dq-arg"), ["cd \"deploy\""]);
        assert_eq!(cells("cd deploy", "esc-arg"), ["cd \\deploy"]);
        assert_eq!(cells("cd deploy", "part-arg"), ["cd dep'loy'"]);
        assert_eq!(cells("git stash", "part-arg"), ["git st'ash'"], "the cut is half the length, rounded down");
    }

    #[test]
    fn a_site_is_a_lead_where_its_token_opens_a_statement() {
        assert_eq!(cells("cd deploy && ls", "sq-lead"), ["'cd' deploy && ls", "cd deploy && 'ls'"]);
        assert_eq!(cells("ls; cat notes.md", "sq-lead"), ["'ls'; cat notes.md", "ls; 'cat' notes.md"]);
        assert_eq!(cells("grep -q x f | wc -l", "sq-lead").len(), 2);
        assert_eq!(cells("sleep 60 & echo hi", "sq-lead").len(), 2);
        assert_eq!(
            cells("until test -f x.run; do sleep 5; done", "sq-lead"),
            ["until 'test' -f x.run; do sleep 5; done", "until test -f x.run; do 'sleep' 5; done"]
        );
        assert_eq!(cells("! grep -q x f", "sq-lead"), ["! 'grep' -q x f"]);
        assert_eq!(cells("ls >& out.txt", "sq-lead"), ["'ls' >& out.txt"], "a dup operator closes no statement");
        assert_eq!(cells("ls >& out.txt", "sq-arg"), ["ls >& 'out.txt'"]);
    }

    #[test]
    fn a_head_keeps_the_separator_or_redirect_glued_after_it() {
        assert_eq!(cells("ls; pwd", "sq-lead"), ["'ls'; pwd", "ls; 'pwd'"]);
        assert_eq!(cells("echo hi>out.txt", "dq-arg"), ["echo \"hi\">out.txt"]);
    }

    #[test]
    fn what_is_no_site() {
        assert!(cells("for item in aa bb; do ls; done", "sq-arg").iter().all(|c| !c.contains("'item'")), "a name after for");
        assert!(derive("if ls; then pwd; fi").iter().all(|v| !v.cell.contains("'if'") && !v.cell.contains("'then'")));
        assert_eq!(cells("ls a", "sq-arg"), Vec::<String>::new(), "a one-character head");
        assert_eq!(cells("ls 22>out.txt", "sq-arg"), Vec::<String>::new(), "a file descriptor");
        assert_eq!(cells("ls 22;", "sq-arg"), ["ls '22';"]);
        assert_eq!(cells("ls notes*.md", "sq-arg"), Vec::<String>::new(), "a head with a glob after it");
        assert_eq!(cells("time -p -- ls -p", "sq-lead"), ["time -p -- 'ls' -p"], "an option of the keyword `time`");
        assert_eq!(cells("time -p -- ls -p", "sq-arg"), ["time -p -- ls '-p'"]);
        assert_eq!(cells("FOO=bar", "sq-lead"), Vec::<String>::new(), "an assignment");
        assert_eq!(cells("cat @ROOT@/notes.md", "sq-arg"), Vec::<String>::new(), "a word carrying a substitution token");
        assert_eq!(cells("ls;@ROOT@/x", "sq-lead"), Vec::<String>::new());
    }

    #[test]
    fn an_ineligible_row_derives_nothing() {
        for cell in [
            "echo 'a b", "echo \"a", "echo 'a\" b", "echo a\\ b", "echo $HOME", "echo `pwd`", "ls # note", "(ls)", "ls {a,b}",
            "[[ -f x ]]", "cat <<EOF@NL@x@NL@EOF", "printf x@NL@ls",
        ] {
            assert!(!eligible(cell), "{}", cell);
            assert!(derive(cell).is_empty(), "{}", cell);
        }
    }

    #[test]
    fn a_quoted_span_is_part_of_its_token_and_no_transform_reads_inside_it() {
        assert_eq!(cells("echo 'a b' deploy", "sq-arg"), ["echo 'a b' 'deploy'"], "a blank in a span ends no token");
        assert_eq!(cells("echo 'a b' deploy", "sq-lead"), ["'echo' 'a b' deploy"]);
        assert_eq!(cells("grep 'x; ls' notes.md", "sq-lead"), ["'grep' 'x; ls' notes.md"], "a separator in a span opens no statement");
        assert_eq!(cells("echo \"it's\" deploy", "dq-arg"), ["echo \"it's\" \"deploy\""], "the other quote is text in a span");
        assert_eq!(cells("echo hi'x'", "sq-arg"), Vec::<String>::new(), "a token carrying a quote is no site");
        assert_eq!(cells("echo hi;'x y'", "sq-arg"), Vec::<String>::new());
        assert_eq!(cells("echo 'a > b' > out.txt", "redirect-tight"), ["echo 'a > b' >out.txt"]);
        assert_eq!(cells("echo 'a > b' > out.txt", "word-glued"), Vec::<String>::new(), "a closing quote is no plain word end");
        assert_eq!(cells("echo hi > 'out file.txt'", "redirect-tight"), ["echo hi >'out file.txt'"]);
        assert_eq!(cells("echo 'a ; b' ; ls", "separator-tight"), ["echo 'a ; b';ls"]);
        assert_eq!(cells("echo 'a 2>&1 b'", "dup-apart"), Vec::<String>::new());
        assert_eq!(cells("git commit -m 'x y'", WRAP), ["command git commit -m 'x y'"]);
        assert_eq!(cells("'git' status", WRAP), Vec::<String>::new(), "a quoted first token is no lead site");
    }

    #[test]
    fn the_added_writes_append_to_a_cell_whose_end_a_redirect_can_follow() {
        let got: Vec<(String, String)> = added_writes("ls").into_iter().map(|v| (v.transform, v.cell)).collect();
        let want = [
            ("added-write", "ls >tracked.md"),
            ("added-write-glued", "ls>tracked.md"),
            ("added-append-glued", "ls>>tracked.md"),
            ("added-dup-glued", "ls>&tracked.md"),
            ("added-noclobber", "ls >| ls"),
        ];
        assert_eq!(got, want.map(|(t, c)| (t.to_string(), c.to_string())));
        assert_eq!(added_writes("echo \"$HOME\"")[1].cell, "echo \"$HOME\">tracked.md", "an expansion is no exclusion here");
        assert_eq!(added_writes("git status | head")[4].cell, "git status | head >| git status | head");
        assert_eq!(added_writes(": > .tmp/a").len(), 5);
        for cell in ["ls # note", "cat <<EOF@NL@x@NL@EOF", "printf x@NL@ls", "echo 'a", "ls &", "ls;", "(ls)", "ls |", ""] {
            assert!(added_writes(cell).is_empty(), "{}", cell);
        }
        for (name, _) in ADDED_WRITES {
            assert!(is_transform(name), "{}", name);
        }
        assert!(is_transform(NOCLOBBER_SELF));
    }

    #[test]
    fn a_comment_or_a_blank_line_is_put_around_a_row_that_decides() {
        let around = |want: &str, cell: &str| decorations(want, cell).into_iter().map(|v| v.cell).collect::<Vec<_>>();
        let every = ["# note@NL@ls", "# note@NL@# note@NL@ls", "@NL@ls", "ls # note", "ls@NL@# note"];
        for want in ["block", "advise", "rewrite"] {
            assert_eq!(around(want, "ls"), every, "{}", want);
        }
        for want in ["allow", "fallthrough", "note"] {
            assert!(around(want, "ls").is_empty(), "{}", want);
        }
        for cell in ["cat <<EOF@NL@x@NL@EOF", "echo 'a", "ls \\", "echo `ls`"] {
            assert_eq!(around("block", cell).len(), 3, "{}", cell);
        }
        for (name, _, _) in DECORATIONS {
            assert!(is_transform(name), "{}", name);
        }
        for (base, got, want) in [
            ("block", "block", Held::Holds),
            ("advise", "advise", Held::Holds),
            ("advise", "block", Held::Holds),
            ("rewrite", "rewrite", Held::Holds),
            ("rewrite", "allow", Held::Limitable),
            ("rewrite", "fallthrough", Held::Limitable),
            ("block", "fallthrough", Held::Limitable),
            ("block", "allow", Held::Limitable),
            ("block", "advise", Held::Never),
            ("block", "exit3", Held::Never),
        ] {
            assert_eq!(decorated_relation(base, got), want, "{} -> {}", base, got);
        }
    }

    #[test]
    fn a_group_is_put_around_every_row_its_closing_mark_can_follow() {
        let around = |want: &str, cell: &str, forms: &[Grouping]| {
            grouped(want, cell, forms).into_iter().map(|v| v.cell).collect::<Vec<_>>()
        };
        let every = [
            "(ls)",
            "( ls )",
            "( (ls) )",
            "(ls; true)",
            "(true; ls)",
            "true && (ls)",
            "true | (ls)",
            "! (ls)",
            "if (ls); then true; fi",
            "if true; then (ls); fi",
            "for x in a; do (ls); done",
        ];
        for want in ["block", "advise", "rewrite"] {
            assert_eq!(around(want, "ls", GROUPINGS), every, "{}", want);
            assert_eq!(around(want, "ls", BRACES), ["{ ls; }", "( { ls; } )", "true && { ls; }", "if { ls; }; then true; fi"], "{}", want);
        }
        for want in ["allow", "fallthrough", "note"] {
            assert_eq!(around(want, "ls", GROUPINGS), ["(ls)"], "{}", want);
            assert_eq!(around(want, "ls", BRACES), ["{ ls; }"], "{}", want);
        }
        assert_eq!(grouped("allow", "ls", GROUPINGS)[0].transform, "group-passed");
        assert_eq!(grouped("fallthrough", "ls", BRACES)[0].transform, "brace-passed");
        assert_eq!(grouped("block", "ls", BRACES)[0].transform, "brace");
        assert!(PASSED.iter().all(|(form, passed)| is_transform(form) && is_transform(passed)));
        for cell in ["cat <<EOF@NL@x@NL@EOF", "echo 'a", "ls \\", "ls # a", "ls a@CR@b"] {
            assert!(around("block", cell, GROUPINGS).is_empty(), "{}", cell);
        }
        assert!(around("block", "ls &", BRACES).is_empty(), "a closing separator follows no other");
        assert!(!around("block", "ls &", GROUPINGS).contains(&"(ls &; true)".to_string()));
        assert_eq!(around("block", "(ls)", GROUPINGS)[..3], ["( (ls))", "( (ls) )", "( ( (ls)) )"]);
        for (name, ahead, after, bare, behind) in GROUPINGS.iter().chain(BRACES) {
            assert!(is_transform(name), "{}", name);
            let unmarked = |s: &str| s.replace(['(', ')', '{', '}'], "").split([' ', ';']).collect::<String>();
            assert_eq!(unmarked(ahead) + &unmarked(after), unmarked(bare) + &unmarked(behind), "{}", name);
        }
        assert_eq!(framed("group-in-if", "ls").as_deref(), Some("if ls; then true; fi"));
        assert_eq!(framed("comment-below", "ls"), None);
        for (base, frame, want) in [
            ("block", "block", Held::Limitable),
            ("block", "rewrite", Held::Limitable),
            ("block", "fallthrough", Held::Holds),
            ("rewrite", "allow", Held::Holds),
        ] {
            assert_eq!(grouped_relation(base, "fallthrough", Some(frame)), want, "{} beside {}", base, frame);
            assert_eq!(grouped_relation(base, "allow", Some(frame)), Held::Never);
        }
        for (base, got, want) in [
            ("block", "block", Held::Holds),
            ("advise", "advise", Held::Holds),
            ("advise", "block", Held::Holds),
            ("rewrite", "block", Held::Holds),
            ("rewrite", "rewrite", Held::Never),
            ("rewrite", "fallthrough", Held::Limitable),
            ("block", "fallthrough", Held::Limitable),
            ("block", "allow", Held::Never),
            ("block", "advise", Held::Never),
            ("allow", "allow", Held::Never),
            ("allow", "fallthrough", Held::Holds),
            ("allow", "block", Held::Limitable),
            ("fallthrough", "block", Held::Limitable),
            ("fallthrough", "advise", Held::Limitable),
            ("block", "exit3", Held::Never),
        ] {
            assert_eq!(grouped_relation(base, got, None), want, "{} -> {}", base, got);
        }
    }

    // spec: guard-kit/SPEC.md §Testing — the heads: a keyword only where a word can follow the cell, no head ahead
    // of a comment, no pipe ahead of a `!`, and one name for every row that is not refused
    #[test]
    fn a_head_is_put_ahead_of_every_row_that_can_stand_behind_it() {
        let cells = |want: &str, cell: &str| headed(want, cell).into_iter().map(|v| (v.transform, v.cell)).collect::<Vec<_>>();
        let all = |a: &str, b: &str, c: &str, d: &str| vec![
            (a.to_string(), "! cat f".to_string()),
            (b.to_string(), "if cat f; then true; fi".to_string()),
            (c.to_string(), "for x in a; do cat f; done".to_string()),
            (d.to_string(), "true | cat f".to_string()),
        ];
        for want in ["block", "advise", "rewrite"] {
            assert_eq!(cells(want, "cat f"), all("behind-not", "behind-if", "behind-do", "behind-pipe"), "{want}");
        }
        for want in ["fallthrough", "allow"] {
            assert_eq!(cells(want, "cat f"), all(HEAD_PASSED, HEAD_PASSED, HEAD_PASSED, HEAD_PASSED), "{want}");
        }
        let names = |cell: &str| headed("block", cell).into_iter().map(|v| v.transform).collect::<Vec<_>>();
        for cell in ["cat f &", "cat f;", "cat f # a", "cat <<E@NL@a@NL@E", "echo 'a"] {
            assert_eq!(names(cell), ["behind-not", "behind-pipe"], "{cell}");
        }
        assert_eq!(names("! cat f"), ["behind-not", "behind-if", "behind-do"]);
        assert_eq!(names("time a[1<<n]=5"), ["behind-not"]);
        assert!(names("time cat f").contains(&"behind-pipe".to_string()));
        assert!(names("# a@NL@cat f").is_empty() && names("@NL@cat f").is_empty());
        assert_eq!(framed("behind-not", "cat f").as_deref(), Some("cat f"));
        assert_eq!(framed("behind-if", "cat f").as_deref(), Some("cat f; true"));
        assert_eq!(framed("behind-pipe", "cat f").as_deref(), Some("true; cat f"));
        assert_eq!(framed(HEAD_PASSED, "cat f").as_deref(), Some("cat f; true"));
        assert_eq!(framed(HEAD_PASSED, "cat f &").as_deref(), Some("cat f & true"));
    }

    // spec: guard-kit/SPEC.md §Testing — a head loses no refusal and adds none its plain frame lacks, and earns
    // no grant
    #[test]
    fn a_head_moves_no_verdict_its_plain_frame_does_not() {
        for (base, got, frame, held) in [
            ("block", "block", None, Held::Holds),
            ("block", "advise", None, Held::Limitable),
            ("block", "fallthrough", None, Held::Limitable),
            ("block", "fallthrough", Some("block"), Held::Limitable),
            ("block", "fallthrough", Some("fallthrough"), Held::Holds),
            ("block", "allow", Some("allow"), Held::Never),
            ("advise", "advise", None, Held::Holds),
            ("advise", "block", None, Held::Holds),
            ("rewrite", "fallthrough", Some("block"), Held::Limitable),
            ("fallthrough", "fallthrough", None, Held::Holds),
            ("fallthrough", "block", None, Held::Limitable),
            ("fallthrough", "block", Some("block"), Held::Holds),
            ("fallthrough", "block", Some("fallthrough"), Held::Limitable),
            ("fallthrough", "allow", Some("allow"), Held::Never),
            ("allow", "allow", None, Held::Holds),
            ("allow", "fallthrough", None, Held::Holds),
            ("allow", "block", Some("allow"), Held::Limitable),
            ("block", "error", None, Held::Never),
        ] {
            let read = headed_relation(base, got, frame);
            assert!(std::mem::discriminant(&read) == std::mem::discriminant(&held), "{base} {got} {frame:?}");
        }
    }

    #[test]
    fn an_added_write_is_never_granted_whatever_its_row() {
        use Held::*;
        for (got, want) in [
            ("block", Holds),
            ("advise", Holds),
            ("fallthrough", Holds),
            ("allow", Limitable),
            ("rewrite", Limitable),
            ("exit3", Never),
            ("unknown", Never),
        ] {
            assert_eq!(added_relation(got), want, "{}", got);
        }
    }

    #[test]
    fn the_spacing_transforms_each_respell_one_occurrence() {
        assert_eq!(cells("ls > out.txt 2> err.txt", "redirect-tight"), ["ls >out.txt 2> err.txt", "ls > out.txt 2>err.txt"]);
        assert_eq!(cells("ls >>out.txt <in.txt", "redirect-apart"), ["ls >> out.txt <in.txt", "ls >>out.txt < in.txt"]);
        assert_eq!(cells("ls >out.txt 2>&1", "dup-apart"), ["ls >out.txt 2>& 1"]);
        assert_eq!(cells("ls 2>&1 | wc -l", "redirect-apart"), Vec::<String>::new(), "a dup is no redirect operator");
        assert_eq!(cells("ls &>out.txt", "redirect-apart"), Vec::<String>::new());
        assert_eq!(cells("ls >| out.txt", "redirect-tight"), Vec::<String>::new());
        assert_eq!(cells("echo hi > out.txt", "word-glued"), ["echo hi> out.txt"]);
        assert_eq!(cells("echo 5 > out.txt", "word-glued"), Vec::<String>::new(), "a digit would become a descriptor");
        assert_eq!(cells("echo hi 2> out.txt", "word-glued"), Vec::<String>::new(), "a descriptor would join the word");
        assert_eq!(cells("ls ; > out.txt", "word-glued"), Vec::<String>::new(), "a separator is no word");
        assert_eq!(
            cells("ls ; pwd && id || ls | wc |& cat", "separator-tight"),
            [
                "ls;pwd && id || ls | wc |& cat",
                "ls ; pwd&&id || ls | wc |& cat",
                "ls ; pwd && id||ls | wc |& cat",
                "ls ; pwd && id || ls|wc |& cat",
                "ls ; pwd && id || ls | wc|&cat",
            ]
        );
        assert_eq!(cells("ls;pwd", "separator-tight"), Vec::<String>::new());
        assert_eq!(cells("sleep 5 & ls", "separator-tight"), Vec::<String>::new(), "a lone & is not in the set");
    }

    #[test]
    fn command_leads_a_row_whose_first_token_is_a_lead_site() {
        assert_eq!(cells("cd deploy && ls", WRAP), ["command cd deploy && ls"]);
        assert_eq!(cells("! ls", WRAP), Vec::<String>::new());
        assert_eq!(cells("if ls; then pwd; fi", WRAP), Vec::<String>::new());
        assert_eq!(cells("FOO=bar ls", WRAP), Vec::<String>::new());
    }

    #[test]
    fn every_derived_name_is_a_transform() {
        for v in derive("cd deploy && echo hi > out.txt 2>&1 ; ls >err.txt") {
            assert!(is_transform(&v.transform), "{}", v.transform);
        }
        assert!(!is_transform("sq"));
        assert!(!is_transform("sq-word"));
        assert!(!is_transform("wrap"));
    }

    #[test]
    fn the_relation_is_one_sided() {
        use Held::*;
        for (base, got, want) in [
            ("block", "block", Holds),
            ("block", "fallthrough", Limitable),
            ("block", "allow", Limitable),
            ("block", "advise", Never),
            ("advise", "advise", Holds),
            ("advise", "block", Holds),
            ("advise", "fallthrough", Limitable),
            ("note", "note", Holds),
            ("note", "block", Holds),
            ("note", "fallthrough", Limitable),
            ("note", "advise", Never),
            ("fallthrough", "fallthrough", Holds),
            ("fallthrough", "block", Holds),
            ("fallthrough", "allow", Limitable),
            ("fallthrough", "rewrite", Limitable),
            ("fallthrough", "advise", Never),
            ("allow", "fallthrough", Holds),
            ("allow", "block", Holds),
            ("allow", "rewrite", Holds),
            ("rewrite", "allow", Holds),
            ("rewrite", "advise", Never),
            ("allow", "exit3", Never),
            ("allow", "unknown", Never),
        ] {
            assert_eq!(relation(base, got, "redirect-tight"), want, "{} -> {}", base, got);
        }
        for (base, got, want) in [
            ("allow", "allow", Never),
            ("allow", "rewrite", Never),
            ("rewrite", "allow", Never),
            ("allow", "fallthrough", Holds),
            ("allow", "block", Holds),
            ("fallthrough", "allow", Limitable),
        ] {
            for form in QUOTE_FORMS {
                for kind in SITE_KINDS {
                    let transform = format!("{}-{}", form, kind);
                    assert_eq!(relation(base, got, &transform), want, "{} -> {} under {}", base, got, transform);
                }
            }
        }
        assert_eq!(relation("allow", "allow", WRAP), Holds, "a wrap adds no quote");
    }

    fn row(floor: &str, rule: &str, transform: &str) -> Vec<String> {
        vec![floor.to_string(), rule.to_string(), transform.to_string()]
    }

    #[test]
    fn a_limit_admits_up_to_its_floor_under_its_own_section_and_transform() {
        let mut ledger =
            Ledger::parse(&[row("fallthrough", "cd_compound", "sq-lead"), row("allow", "cat_file", "esc-arg")], "t").unwrap();
        assert_eq!(ledger.admit(Some("cd_compound"), "sq-lead", "fallthrough"), Admit::Admitted);
        assert_eq!(ledger.admit(Some("cd_compound"), "sq-lead", "allow"), Admit::BelowFloor);
        assert_eq!(ledger.admit(Some("cd_compound"), "dq-lead", "fallthrough"), Admit::NoLimit);
        assert_eq!(ledger.admit(None, "sq-lead", "fallthrough"), Admit::NoLimit);
        assert_eq!(ledger.admit(Some("cat_file"), "esc-arg", "allow"), Admit::Admitted);
        assert_eq!(ledger.admit(Some("cat_file"), "esc-arg", "fallthrough"), Admit::Admitted);
        assert!(ledger.stale().is_empty());
    }

    #[test]
    fn a_limit_nothing_needs_and_an_allow_floor_nothing_reaches_are_stale() {
        let mut ledger =
            Ledger::parse(&[row("fallthrough", "cd_compound", "sq-lead"), row("allow", "cat_file", "esc-arg")], "t").unwrap();
        assert_eq!(ledger.stale().len(), 2);
        ledger.admit(Some("cat_file"), "esc-arg", "fallthrough");
        let stale = ledger.stale();
        assert!(stale[0].contains("delete the row"), "{:?}", stale);
        assert!(stale[1].contains("tighten it"), "{:?}", stale);
    }

    #[test]
    fn a_table_the_lane_cannot_read_is_refused() {
        assert!(Ledger::parse(&[row("block", "cd_compound", "sq-lead")], "t").is_err());
        assert!(Ledger::parse(&[row("allow", "cd_compound", "sq")], "t").is_err());
        assert!(Ledger::parse(&[row("allow", "cd_compound", "sq-lead"), row("fallthrough", "cd_compound", "sq-lead")], "t").is_err());
    }
}
