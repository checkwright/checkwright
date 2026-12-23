// spec: gate-sdk/SPEC.md §check-path-dialect — the test-spelling arm's reading of one Rust file: the
// path spellings its tests compare that hold on one host and fail on another
use crate::literals::{self, Lang};
use crate::rust_code::{Call, View};
use std::collections::{HashMap, HashSet};

// spec: gate-sdk/SPEC.md §check-path-dialect — the crosser's one reading of a one-letter directory as
// a drive, and the spelling by which shipped code asks which host it runs on
const DRIVE: &str = "msys_drive";
const THIS_HOST: &str = "cfg!(windows)";
// spec: gate-sdk/SPEC.md §check-path-dialect — the methods that turn a path into text
const TEXTS: &[&str] = &["display", "to_string_lossy", "to_str"];
// spec: gate-sdk/SPEC.md §check-path-dialect — the wrappers that keep a value's spelling
const KEEPS: &[&str] = &[
    "to_string", "to_owned", "into_owned", "as_str", "as_ref", "as_path", "to_path_buf", "clone", "unwrap", "unwrap_or_default", "expect", "into",
    "borrow", "as_deref",
];
// spec: gate-sdk/SPEC.md §check-path-dialect — the calls a compared text may sit inside
const COMPARES: &[&str] = &[
    "contains", "starts_with", "ends_with", "strip_prefix", "strip_suffix", "eq", "Some", "Ok", "Err", "is_some_and", "is_ok_and", "is_err_and", "any",
    "all", "find", "position", "filter",
];
// spec: gate-sdk/SPEC.md §check-path-dialect — each assertion macro with the operands it compares
const ASSERTS: &[(&str, usize)] = &[("assert", 1), ("assert_eq", 2), ("debug_assert", 1), ("debug_assert_eq", 2)];
// spec: gate-sdk/SPEC.md §check-path-dialect — the crate's scratch roots, a path as the temp root spells it
const SCRATCHES: &[&str] = &["temp", "temp_spelled", "temp_dir"];
// spec: gate-sdk/SPEC.md §check-path-dialect — names followed before a value is left unread
const DEPTH: usize = 8;
// spec: gate-sdk/SPEC.md §check-path-dialect — a backslash as a `replace` names it, and the slash it
// is replaced by
const BACKSLASHES: &[&str] = &[r"'\\'", r#""\\""#, r#"r"\""#];
const SLASH: &str = r#""/""#;

type Span = (usize, usize);
type Names = Vec<(String, usize)>;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Form {
    Joined,
    Drive,
    Scratch,
}

struct Func {
    name: String,
    start: usize,
    method: bool,
    body: Span,
}

struct Bind {
    name: String,
    at: usize,
    value: Span,
}

pub struct Reader<'a> {
    text: &'a str,
    view: &'a View,
    // spec: gate-sdk/SPEC.md §check-path-dialect — the code view with each name a template captures
    // written back between its braces, and where those braces stand
    code: String,
    holes: HashSet<usize>,
    whole: bool,
    tests: Vec<Span>,
    mate: HashMap<usize, usize>,
    by_open: HashMap<usize, usize>,
    funcs: Vec<Func>,
    binds: Vec<Bind>,
    splits: HashSet<String>,
    asserts: Vec<(Span, usize)>,
}

fn ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn wraps(call: &Call) -> bool {
    COMPARES.contains(&call.name()) || KEEPS.contains(&call.name())
}

fn mates(code: &[u8]) -> HashMap<usize, usize> {
    let (mut open, mut out) = (Vec::new(), HashMap::new());
    for (i, c) in code.iter().enumerate() {
        match c {
            b'(' | b'[' | b'{' => open.push(i),
            b')' | b']' | b'}' => {
                if let Some(o) = open.pop() {
                    out.insert(o, i);
                    out.insert(i, o);
                }
            }
            _ => {}
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-path-dialect — the bodies of the literals a macro reads as its
// template: the first in its parentheses, past the operands an assertion compares
fn templates(code: &[u8], spans: &[literals::Span]) -> Vec<Span> {
    let mut strings = spans.iter().filter(|s| matches!(s.kind, literals::Kind::Str { .. })).peekable();
    let (mut open, mut out): (Vec<(bool, usize)>, Vec<Span>) = (Vec::new(), Vec::new());
    for (i, c) in code.iter().enumerate() {
        if let Some(s) = strings.next_if(|s| s.start <= i) {
            if let Some((reads, 0)) = open.last_mut().filter(|(reads, _)| *reads) {
                *reads = false;
                out.push(s.body);
            }
        }
        match c {
            b'(' | b'[' | b'{' => {
                let owed = ASSERTS.iter().find(|(m, _)| code[..i].ends_with(format!("{}!", m).as_bytes())).map_or(0, |(_, n)| *n);
                open.push((*c == b'(' && code[..i].ends_with(b"!"), owed));
            }
            b')' | b']' | b'}' => {
                open.pop();
            }
            b',' => {
                if let Some((_, owed)) = open.last_mut() {
                    *owed = owed.saturating_sub(1);
                }
            }
            _ => {}
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-path-dialect — each `{name}` and `{name:…}` of a template, its
// opening brace, the name's end and its closing brace
fn captures(text: &[u8], (mut i, end): Span) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    while i < end {
        let name = (i + 1..end).find(|&j| !ident(text[j])).unwrap_or(end);
        let named = name > i + 1 && !text[i + 1].is_ascii_digit() && matches!(text.get(name), Some(b'}' | b':'));
        match (text[i], text.get(i + 1)) {
            (b'{', Some(b'{')) => i += 1,
            (b'{', _) if named => {
                if let Some(close) = (name..end).find(|&j| text[j] == b'}') {
                    out.push((i, name, close));
                    i = close;
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

impl<'a> Reader<'a> {
    // spec: gate-sdk/SPEC.md §check-path-dialect — `whole` is a file that is test code from end to
    // end, where no item declares it
    pub fn new(text: &'a str, view: &'a View, whole: bool) -> Reader<'a> {
        let (mut bytes, mut holes) = (view.code.clone().into_bytes(), HashSet::new());
        for body in templates(view.code.as_bytes(), &literals::lex(text, Lang::Rust).spans) {
            for (open, name, close) in captures(text.as_bytes(), body) {
                bytes[open..name].copy_from_slice(&text.as_bytes()[open..name]);
                bytes[close] = b'}';
                holes.extend([open, close]);
            }
        }
        let own = String::from_utf8_lossy(&bytes).into_owned();
        let code = own.as_bytes();
        let by_open = view
            .calls
            .iter()
            .enumerate()
            .filter_map(|(n, c)| {
                let end = c.args.first().map_or(code.len(), |a| a.start);
                let mut parens = (c.start..end).filter(|&i| code[i] == b'(');
                let open = if c.args.is_empty() { parens.next() } else { parens.next_back() };
                open.map(|o| (o, n))
            })
            .collect();
        let mut r = Reader {
            text,
            view,
            mate: mates(code),
            code: String::new(),
            holes,
            whole,
            tests: Vec::new(),
            by_open,
            funcs: Vec::new(),
            binds: Vec::new(),
            splits: HashSet::new(),
            asserts: Vec::new(),
        };
        r.code = own;
        r.tests = r.test_items();
        r.funcs = r.functions();
        r.binds = r.bindings();
        r.splits = r.split_handles();
        r.asserts = r.assertions();
        r
    }

    fn code(&self) -> &[u8] {
        self.code.as_bytes()
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — each item under `#[cfg(test)]`, or under an `all`
    // naming `test`, from its attribute to its closing brace or semicolon
    fn test_items(&self) -> Vec<Span> {
        let read = |at: usize| {
            let open = at + "#[cfg".len();
            let mut asked = self.trim((open + 1, self.mate(open)));
            if self.code[asked.0..asked.1].starts_with("all(") {
                asked = self.commas(asked.0 + "all".len()).into_iter().map(|s| self.trim(s)).find(|s| &self.code[s.0..s.1] == "test")?;
            }
            let mut from = self.skip(self.mate(at + 1) + 1);
            while self.code[from..].starts_with("#[") {
                from = self.skip(self.mate(from + 1) + 1);
            }
            let end = self.until(from, b"{;");
            (&self.code[asked.0..asked.1] == "test").then(|| (at, self.mate(end)))
        };
        self.code.match_indices("#[cfg(").filter_map(|(at, _)| read(at)).collect()
    }

    fn tested(&self, at: usize) -> bool {
        self.whole || self.tests.iter().any(|(s, e)| *s <= at && at < *e)
    }

    fn mate(&self, at: usize) -> usize {
        self.mate.get(&at).copied().unwrap_or(at)
    }

    fn word_at(&self, at: usize) -> &str {
        let end = (at..self.code().len()).find(|&i| !ident(self.code()[i])).unwrap_or(self.code().len());
        &self.code[at..end]
    }

    fn words(&self, word: &str) -> Vec<usize> {
        let c = self.code();
        let whole = |i: usize| (i == 0 || !ident(c[i - 1])) && c.get(i + word.len()).map_or(true, |b| !ident(*b));
        self.code.match_indices(word).map(|(i, _)| i).filter(|&i| whole(i)).collect()
    }

    fn skip(&self, mut at: usize) -> usize {
        while self.code().get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        at
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the first of `stops` at the bracket depth of
    // `from`, or the bracket closing that depth
    fn until(&self, from: usize, stops: &[u8]) -> usize {
        let c = self.code();
        let mut i = from;
        while i < c.len() {
            if stops.contains(&c[i]) || matches!(c[i], b')' | b']' | b'}') {
                return i;
            }
            i = match c[i] {
                b'(' | b'[' | b'{' => self.mate(i) + 1,
                _ => i + 1,
            };
        }
        c.len()
    }

    fn functions(&self) -> Vec<Func> {
        let read = |at: usize| {
            let from = self.skip(at + 2);
            let name = self.word_at(from).to_string();
            let open = self.until(from, b"{;");
            if name.is_empty() || self.code().get(open) != Some(&b'{') {
                return None;
            }
            let params = self.until(from, b"(").min(open);
            let first = &self.code[params..self.until((params + 1).min(open), b",").max(params)];
            let method = first.trim_start_matches(['(', '&', ' ']).trim_start_matches("mut ").starts_with("self");
            Some(Func { name, start: at, method, body: (open + 1, self.mate(open)) })
        };
        self.words("fn").into_iter().filter_map(read).collect()
    }

    fn bindings(&self) -> Vec<Bind> {
        let read = |at: usize| {
            let mut from = self.skip(at + 3);
            if self.word_at(from) == "mut" {
                from = self.skip(from + 3);
            }
            let name = self.word_at(from).to_string();
            let eq = self.until(from, b"=;");
            let binds = !name.is_empty() && self.code().get(eq) == Some(&b'=');
            binds.then(|| Bind { name, at, value: (eq + 1, self.until(eq + 1, b";")) })
        };
        self.words("let").into_iter().filter_map(read).collect()
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the name a split layout's closure gives its scratch
    fn split_handles(&self) -> HashSet<String> {
        let handle = |c: &Call| c.args.last()?.text.strip_prefix('|')?.split_once('|').map(|(p, _)| p.trim().to_string());
        self.view.calls.iter().filter(|c| c.name() == "split_layout").filter_map(handle).collect()
    }

    fn assertions(&self) -> Vec<(Span, usize)> {
        let mut out = Vec::new();
        for (name, n) in ASSERTS {
            for at in self.words(name) {
                let open = at + name.len() + 1;
                if self.code[at + name.len()..].starts_with("!(") {
                    out.push(((open, self.mate(open)), *n));
                }
            }
        }
        out.sort();
        out
    }

    fn func_at(&self, at: usize) -> Option<&Func> {
        self.funcs.iter().filter(|f| f.body.0 <= at && at < f.body.1).max_by_key(|f| f.start)
    }

    fn bound(&self, name: &str, at: usize) -> Option<&Bind> {
        let f = self.func_at(at)?;
        self.binds.iter().filter(|b| b.name == name && b.at < at && f.body.0 <= b.at).max_by_key(|b| b.at)
    }

    fn helper(&self, call: &Call) -> Option<&Func> {
        let own = call.method() || call.segments().len() == 1 || call.segments()[0] == "Self";
        self.funcs.iter().rev().find(|f| own && f.name == call.name() && f.method == call.method())
    }

    fn trim(&self, (mut s, mut e): Span) -> Span {
        let c = self.code();
        loop {
            while s < e && (c[s].is_ascii_whitespace() || matches!(c[s], b'&' | b'*')) {
                s += 1;
            }
            while e > s && (c[e - 1].is_ascii_whitespace() || c[e - 1] == b'?') {
                e -= 1;
            }
            if !self.code[s..e].starts_with("mut ") {
                return (s, e);
            }
            s += 4;
        }
    }

    fn plain_name(&self, (s, e): Span) -> Option<&str> {
        let t = &self.code[s..e];
        t.bytes().next().is_some_and(|b| !b.is_ascii_digit() && t.bytes().all(ident)).then_some(t)
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the call whose closing parenthesis ends the value
    fn last_call(&self, (s, e): Span) -> Option<&Call> {
        if e == s || self.code()[e - 1] != b')' {
            return None;
        }
        let call = &self.view.calls[*self.by_open.get(&self.mate(e - 1))?];
        (call.start >= s).then_some(call)
    }

    fn arg(&self, call: &Call, n: usize) -> Option<Span> {
        call.args.get(n).map(|a| (a.start, a.end))
    }

    fn tail(&self, f: &Func) -> Span {
        let mut s = f.body.0;
        loop {
            let semi = self.until(s, b";");
            if semi >= f.body.1 {
                return (s, f.body.1);
            }
            s = semi + 1;
        }
    }

    fn commas(&self, open: usize) -> Vec<Span> {
        let (mut out, mut s) = (Vec::new(), open + 1);
        loop {
            let e = self.until(s, b",");
            out.push((s, e));
            if self.code().get(e) != Some(&b',') {
                return out;
            }
            s = e + 1;
        }
    }

    fn format_args(&self, (s, e): Span) -> Option<Vec<Span>> {
        let rest = self.code[s..e].strip_prefix("format!(")?;
        let open = e - rest.len() - 1;
        (self.mate(open) + 1 == e).then(|| self.commas(open))
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a path `Path::join` closes, with the names it was
    // read through: a binding, a clone or a helper of the same file
    fn joined(&self, span: Span, depth: usize) -> Option<Names> {
        let (s, e) = self.trim(span);
        let deeper = depth.checked_sub(1)?;
        if let Some(name) = self.plain_name((s, e)) {
            return self.through(name, s, |value| self.joined(value, deeper));
        }
        let call = self.last_call((s, e))?;
        if call.method() && call.name() == "join" && call.args.len() == 1 {
            return Some(Names::new());
        }
        if call.method() && KEEPS.contains(&call.name()) {
            return self.joined((s, call.start), deeper);
        }
        if call.name() == "child" {
            return self.over_child(self.arg(call, 0)?, deeper).then(Names::new);
        }
        self.joined(self.tail(self.helper(call)?), deeper).map(|_| Names::new())
    }

    fn through(&self, name: &str, at: usize, read: impl Fn(Span) -> Option<Names>) -> Option<Names> {
        let b = self.bound(name, at)?;
        let mut names = read(b.value)?;
        names.push((name.to_string(), b.at));
        Some(names)
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — text a joined path became, whole or inside a template
    fn joined_text(&self, span: Span, depth: usize) -> Option<Names> {
        let (s, e) = self.trim(span);
        let deeper = depth.checked_sub(1)?;
        if let Some(name) = self.plain_name((s, e)) {
            return self.through(name, s, |value| self.joined_text(value, deeper));
        }
        if self.format_args((s, e)).is_some() {
            return self.texts((s, e)).into_iter().filter(|(at, _)| !self.slashed((s, e), *at)).find_map(|(_, x)| self.site(x, deeper));
        }
        let call = self.last_call((s, e)).filter(|c| c.method())?;
        let head = (s, call.start);
        if TEXTS.contains(&call.name()) {
            return self.joined(head, deeper);
        }
        KEEPS.contains(&call.name()).then(|| self.joined_text(head, deeper))?
    }

    fn site(&self, x: Span, depth: usize) -> Option<Names> {
        if self.code().get(x.1) == Some(&b'.') {
            self.joined(x, depth)
        } else {
            self.joined_text(x, depth)
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the call a value resolves to, with its start
    fn closing(&self, span: Span, depth: usize) -> Option<(usize, &Call)> {
        let (s, e) = self.trim(span);
        let deeper = depth.checked_sub(1)?;
        if let Some(name) = self.plain_name((s, e)) {
            return self.closing(self.bound(name, s)?.value, deeper);
        }
        let call = self.last_call((s, e))?;
        if call.method() && KEEPS.contains(&call.name()) {
            return self.closing((s, call.start), deeper);
        }
        match self.helper(call) {
            Some(f) if !matches!(call.name(), "join" | "child") => self.closing(self.tail(f), deeper),
            _ => Some((s, call)),
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a `Path::join` laid over a path `walk::child` closed,
    // the two joiners in one spelling
    fn over_child(&self, span: Span, depth: usize) -> bool {
        let Some((s, call)) = self.closing(span, depth) else { return false };
        match (call.name(), depth.checked_sub(1)) {
            ("join", Some(deeper)) if call.method() => self.closing((s, call.start), deeper).is_some_and(|(_, c)| c.name() == "child"),
            ("child", Some(deeper)) => self.arg(call, 0).is_some_and(|a| self.over_child(a, deeper)),
            _ => false,
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a value spelled from the scratch root and resolved by
    // nothing on the way, with the names it was read through
    fn scratch(&self, span: Span, depth: usize) -> Option<Names> {
        let (s, e) = self.trim(span);
        let deeper = depth.checked_sub(1)?;
        if let Some(name) = self.plain_name((s, e)) {
            return self.through(name, s, |value| self.scratch(value, deeper));
        }
        if self.code[s..e].split_once('.').is_some_and(|(head, field)| field == "root" && self.splits.contains(head)) {
            return Some(Names::new());
        }
        if let Some(args) = self.format_args((s, e)) {
            let first = s + self.text[s..e].find('"')? + 1;
            if self.holes.contains(&first) {
                return self.scratch((first + 1, first + 1 + self.word_at(first + 1).len()), deeper);
            }
            return self.text[first..e].starts_with("{}").then(|| self.scratch(*args.get(1)?, deeper))?;
        }
        let call = self.last_call((s, e))?;
        if !call.method() {
            if SCRATCHES.contains(&call.name()) && call.segments().len() > 1 {
                return Some(Names::new());
            }
            return (call.name() == "child").then(|| self.scratch(self.arg(call, 0)?, deeper))?;
        }
        if matches!(call.name(), "path" | "write") && self.splits.contains(&self.code[s..call.start]) {
            return Some(Names::new());
        }
        let spelled = call.name() == "join" || KEEPS.contains(&call.name()) || TEXTS.contains(&call.name());
        spelled.then(|| self.scratch((s, call.start), deeper))?
    }

    fn idents(&self, (s, e): Span) -> Vec<usize> {
        let c = self.code();
        (s..e).filter(|&i| ident(c[i]) && (i == 0 || !ident(c[i - 1]))).collect()
    }

    fn chain_start(&self, end: usize) -> usize {
        let c = self.code();
        let mut i = end;
        while i > 0 {
            match c[i - 1] {
                b')' | b']' if self.mate(i - 1) < i - 1 => i = self.mate(i - 1),
                b if ident(b) || matches!(b, b'.' | b':' | b'?') => i -= 1,
                b if b.is_ascii_whitespace() && c.get(self.skip(i)) == Some(&b'.') => i -= 1,
                _ => break,
            }
        }
        i
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the texts an operand holds: what a path's text
    // method is called on, each bare name, and a split layout's own root
    fn texts(&self, operand: Span) -> Vec<(usize, Span)> {
        let c = self.code();
        let inside = |call: &&Call| operand.0 <= call.start && call.start < operand.1;
        let escaped = self.view.calls.iter().filter(inside).filter(|x| x.method() && TEXTS.contains(&x.name()));
        let mut out: Vec<(usize, Span)> = escaped.map(|x| (x.start, (self.chain_start(x.start), x.start))).collect();
        for i in self.idents(operand) {
            let end = i + self.word_at(i).len();
            let after = self.skip(end);
            let lone = after >= operand.1 || matches!(c[after], b')' | b',' | b'}' | b']');
            let field = i > 0 && c[i - 1] == b'.';
            if lone && !field {
                out.push((i, (i, end)));
            } else if lone && self.word_at(i) == "root" {
                out.push((i, (self.chain_start(i), end)));
            }
        }
        out
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the brackets open around `at`, innermost first, back
    // to `from`
    fn around(&self, at: usize, from: usize) -> Vec<usize> {
        let (mut i, mut out) = (at, Vec::new());
        while i > from {
            i -= 1;
            match self.code()[i] {
                b')' | b']' | b'}' => i = self.mate(i),
                b'(' | b'[' | b'{' => out.push(i),
                _ => {}
            }
        }
        out
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — nothing but a comparison or a wrapper stands between
    // a text and the operand holding it, and no comparison on the way is negated
    fn compares(&self, operand: Span, at: usize) -> bool {
        let mut held = at;
        for open in self.around(at, operand.0) {
            if self.differs((open + 1, self.mate(open)), held) {
                return false;
            }
            held = open;
            if self.code()[open] != b'(' {
                continue;
            }
            match self.by_open.get(&open) {
                Some(n) => {
                    let call = &self.view.calls[*n];
                    let head = self.chain_start(call.start);
                    if !wraps(call) || head > operand.0 && self.code()[head - 1] == b'!' {
                        return false;
                    }
                }
                None => {
                    let head = &self.code[..open];
                    if head.ends_with('!') && !head.ends_with("format!") && !head.ends_with("matches!") {
                        return false;
                    }
                }
            }
        }
        !self.differs(operand, held)
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a `!=` at the depth of `at`, in the same term of the
    // condition
    fn differs(&self, (from, end): Span, at: usize) -> bool {
        let c = self.code();
        let (mut i, mut out) = (from, false);
        while i < end {
            match (c[i], c.get(i + 1)) {
                (b'!', Some(b'=')) => out = true,
                (b'&', Some(b'&')) | (b'|', Some(b'|')) | (b',' | b';', _) => {
                    if i > at {
                        break;
                    }
                    out = false;
                }
                (b'(' | b'[' | b'{', _) => i = self.mate(i),
                _ => {}
            }
            i += 1;
        }
        out
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the fields and calls chained from `from`, each name
    // with where it ends, and where the chain does
    fn links(&self, from: usize) -> (Vec<(&str, usize)>, usize) {
        let c = self.code();
        let (mut out, mut i) = (Vec::new(), self.skip(from));
        loop {
            let at = self.skip(i + 1);
            match c.get(i) {
                Some(b'?') => i = at,
                Some(b'.') if at < c.len() && ident(c[at]) => {
                    let name = self.word_at(at);
                    let end = at + name.len();
                    out.push((name, end));
                    i = self.skip(if c.get(end) == Some(&b'(') { self.mate(end) + 1 } else { end });
                }
                _ => return (out, i),
            }
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a text whose backslashes are replaced by slashes on
    // its way to the comparison, itself or the template holding it
    fn slashed(&self, operand: Span, at: usize) -> bool {
        let own = if self.code()[at] == b'.' { at } else { at + self.word_at(at).len() };
        let replaces = |(name, open): &(&str, usize)| {
            let call = self.by_open.get(open).filter(|_| *name == "replace").map(|n| &self.view.calls[*n]);
            call.is_some_and(|c| matches!(&c.args[..], [from, to] if BACKSLASHES.contains(&from.text.as_str()) && to.text == SLASH))
        };
        let ends = self.around(at, operand.0).into_iter().map(|open| self.mate(open) + 1);
        std::iter::once(own).chain(ends).any(|end| self.links(end).0.iter().any(replaces))
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the test handed the name's spelling on before
    // `end`, itself or through a name spelled from it, so the text compared there is an echo
    fn handed(&self, name: &str, at: usize, end: usize, depth: usize) -> bool {
        let (Some(deeper), Some(f)) = (depth.checked_sub(1), self.func_at(at)) else { return false };
        let own = self.bindings_end(at);
        let uses = self.words(name).into_iter().filter(|&i| own < i && i < end.min(f.body.1) && self.names_it(i, name));
        uses.into_iter().any(|i| self.handed_at(i, end, f, deeper))
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a word that is the binding, not a field, a path's
    // segment, a field's label or a function of the same name
    fn names_it(&self, i: usize, name: &str) -> bool {
        let c = self.code();
        let after = self.skip(i + name.len());
        let field = c[i - 1] == b'.' && c[i - 2] != b'.';
        let label = c.get(after) == Some(&b':');
        !field && !label && c[i - 1] != b':' && c.get(after) != Some(&b'(')
    }

    fn bindings_end(&self, at: usize) -> usize {
        self.binds.iter().find(|b| b.at == at).map_or(at, |b| b.value.1)
    }

    fn handed_at(&self, i: usize, end: usize, f: &Func, depth: usize) -> bool {
        let c = self.code();
        let mut k = i;
        let mut arm: Option<usize> = None;
        while k > f.body.0 {
            k -= 1;
            match c[k] {
                b'}' if self.ends_statement(k) => return self.statement_hands(k + 1, i, end, depth),
                b')' | b']' | b'}' => k = self.mate(k),
                b';' => return self.statement_hands(k + 1, i, end, depth),
                b'=' if c.get(k + 1) == Some(&b'>') && arm.is_none() => arm = Some(k + 2),
                b'{' if self.opens_block(k) => {
                    if self.statement_hands(arm.take().unwrap_or(k + 1), i, end, depth) {
                        return true;
                    }
                    if !self.yielded(i) {
                        return false;
                    }
                }
                b'(' => match self.by_open.get(&k) {
                    Some(n) => {
                        let call = &self.view.calls[*n];
                        if call.segments().iter().any(|s| matches!(*s, "fs" | "File")) {
                            let body = call.name() == "write" && call.args.get(1).is_some_and(|a| a.start <= i);
                            return body || call.name() == "symlink";
                        }
                        let spells = matches!(call.name(), "child" | "join" | "from") || call.path.ends_with("Path::new");
                        if !wraps(call) && !spells {
                            return true;
                        }
                    }
                    None if self.asserts.iter().any(|(a, _)| a.0 == k) => return false,
                    None => {}
                },
                _ => {}
            }
        }
        self.statement_hands(k, i, end, depth)
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a closing brace ends its statement unless what
    // follows carries the expression on, or it closes an arm's block
    fn ends_statement(&self, close: usize) -> bool {
        if self.code[..self.mate(close)].trim_end().ends_with("=>") {
            return false;
        }
        let next = self.skip(close + 1);
        let on = match (self.code().get(next), self.code().get(next + 1)) {
            (Some(b'&'), Some(b'&')) | (Some(b'!'), Some(b'=')) => true,
            (Some(b), _) => b".?,;:+-/%^|=<>".contains(b),
            (None, _) => false,
        };
        !on && !self.holes.contains(&close) && !matches!(self.word_at(next), "else" | "as" | "in")
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a brace opens a block of statements or arms, where a
    // struct literal's and a template's do not
    fn opens_block(&self, open: usize) -> bool {
        let head = self.code[..open].trim_end();
        let kind = head[self.chain_start(head.len())..].rsplit(':').next();
        let typed = kind.is_some_and(|w| w.starts_with(|x: char| x.is_ascii_uppercase()));
        !self.holes.contains(&open) && (!typed || self.headed(open))
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the brace a loop's, an `if`'s or a `match`'s header
    // runs to, where no struct literal can stand
    fn headed(&self, open: usize) -> bool {
        let c = self.code();
        let mut k = open;
        while k > 0 {
            k -= 1;
            match c[k] {
                b'}' if self.ends_statement(k) => return false,
                b')' | b']' | b'}' => k = self.mate(k),
                b';' | b',' | b'(' | b'[' | b'{' => return false,
                b'>' if k > 0 && c[k - 1] == b'=' => return false,
                b if ident(b) && (k == 0 || !ident(c[k - 1])) && matches!(self.word_at(k), "if" | "for" | "while" | "match") => return true,
                _ => {}
            }
        }
        false
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the name, or a spelling of it, is its block's or its
    // arm's value
    fn yielded(&self, i: usize) -> bool {
        let (links, end) = self.links(i + self.word_at(i).len());
        let spells = |(name, _): &(&str, usize)| *name == "join" || KEEPS.contains(name) || TEXTS.contains(name);
        links.iter().all(spells) && matches!(self.code().get(end), Some(b'}' | b',' | b')' | b']'))
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — an assignment between `at` and `i`, a comparison, a
    // range or an arm's `=>` being none
    fn assigned(&self, at: usize, i: usize) -> bool {
        let c = self.code();
        let mut j = at;
        loop {
            j = self.until(j, b"=;");
            if j >= i || c[j] != b'=' {
                return false;
            }
            match (c[j - 1], c[j + 1]) {
                (_, b'=' | b'>') => j += 2,
                (b'!' | b'<' | b'>' | b'.', _) => j += 1,
                _ => return true,
            }
        }
    }

    fn statement_hands(&self, start: usize, i: usize, end: usize, depth: usize) -> bool {
        let at = self.skip(start);
        match self.word_at(at) {
            "let" => match self.binds.iter().find(|b| b.at == at) {
                Some(b) => i >= b.value.0 && self.handed(&b.name, b.at, end, depth),
                None => true,
            },
            "for" => i < self.until(at, b"{"),
            _ => self.assigned(at, i),
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a literal in a call, or an assertion, that injects
    // the host's answer, so what it reads as follows no host
    fn host_injected(&self, at: usize) -> bool {
        let injects = |c: &&Call| c.args.iter().any(|a| matches!(a.text.as_str(), "true" | "false"));
        let holds = |c: &Call| c.args.first().is_some_and(|a| a.start <= at) && c.args.last().is_some_and(|a| at < a.end);
        let asserted = self.asserts.iter().map(|(a, _)| a).find(|a| a.0 <= at && at < a.1);
        let beside = |c: &Call| asserted.is_some_and(|a| a.0 <= c.start && c.start < a.1);
        self.view.calls.iter().filter(injects).any(|c| holds(c) || beside(c))
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — the shipped functions that ask which host they run
    // on and reach the crosser's drive reading, themselves or through a function of their own file
    pub fn drive_readers(&self) -> HashSet<String> {
        let shipped: Vec<&Func> = self.funcs.iter().filter(|f| !self.tested(f.start)).collect();
        let mut reach = HashSet::from([DRIVE.to_string()]);
        loop {
            let more: Vec<String> =
                shipped.iter().filter(|f| !reach.contains(&f.name) && self.calls_one_of(f, &reach)).map(|f| f.name.clone()).collect();
            if more.is_empty() {
                break;
            }
            reach.extend(more);
        }
        let judges = |f: &&&Func| reach.contains(&f.name) && self.code[f.body.0..f.body.1].contains(THIS_HOST);
        shipped.iter().filter(judges).map(|f| f.name.clone()).collect()
    }

    fn calls_one_of(&self, f: &Func, names: &HashSet<String>) -> bool {
        self.view.calls.iter().any(|c| f.body.0 <= c.start && c.start < f.body.1 && names.contains(c.name()))
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a literal holding a path under a one-letter
    // directory, at its start or after a `=`
    fn drive_literals(&self, readers: &HashSet<String>) -> Vec<usize> {
        let tests: Vec<&Func> = self.funcs.iter().filter(|f| self.tested(f.start) && self.calls_one_of(f, readers)).collect();
        if tests.is_empty() {
            return Vec::new();
        }
        let source = self.text.as_bytes();
        let drive = |b: &[u8]| {
            let at = |i: usize| b[i] == b'/' && b[i + 1].is_ascii_alphabetic() && b[i + 2] == b'/';
            (1..b.len().saturating_sub(2)).any(|i| matches!(b[i - 1], b'"' | b'=') && at(i))
        };
        literals::lex(self.text, Lang::Rust)
            .spans
            .iter()
            .filter(|s| tests.iter().any(|f| f.body.0 <= s.start && s.end <= f.body.1))
            .filter(|s| drive(&source[s.start..s.end]))
            .map(|s| s.start)
            .filter(|at| !self.host_injected(*at))
            .collect()
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — every finding in the file's test code, one per line
    // and form; a replaced backslash leaves the scratch root's own spelling a finding
    pub fn sites(&self, readers: &HashSet<String>) -> Vec<(usize, Form)> {
        let mut out: Vec<(usize, Form)> =
            self.drive_literals(readers).into_iter().map(|at| (self.view.line_of(at), Form::Drive)).collect();
        for ((open, close), n) in &self.asserts {
            if !self.tested(*open) {
                continue;
            }
            for operand in self.commas(*open).into_iter().take(*n) {
                for (at, x) in self.texts(operand).into_iter().filter(|(at, _)| self.compares(operand, *at)) {
                    let echoed = |names: &Names| names.iter().any(|(n, b)| self.handed(n, *b, *close, DEPTH));
                    if !self.slashed(operand, at) && self.site(x, DEPTH).is_some_and(|names| !echoed(&names)) {
                        out.push((self.view.line_of(at), Form::Joined));
                    }
                    if self.scratch(x, DEPTH).is_some_and(|names| !echoed(&names)) {
                        out.push((self.view.line_of(at), Form::Scratch));
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rust_code;

    fn read(shipped: &str, test: &str) -> Vec<(usize, Form)> {
        let text = format!("{}\n#[cfg(test)]\nmod tests {{\nfn t() {{\n{}\n}}\n}}\n", shipped, test);
        let view = rust_code::read(&text).expect("the sample reads");
        let r = Reader::new(&text, &view, false);
        let first = shipped.split('\n').count() + 3;
        r.sites(&r.drive_readers()).into_iter().map(|(l, f)| (l - first, f)).collect()
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a joined text is a finding only where it is compared
    // and the path was handed to nothing, through a name, a clone, a template or a helper
    #[test]
    fn a_joined_text_is_read_where_it_is_compared_and_handed_to_nothing() {
        for red in [
            r#"let p = d.join("a"); assert!(said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a").clone(); assert_eq!(said, format!("at {}", p.display()));"#,
            r#"let p = d.join("a"); let want = format!("at {}", p.display()); assert!(said.ends_with(&want), "{}", said);"#,
            r#"std::fs::write(&p, "x"); let p = d.join("a"); std::fs::create_dir(&p); assert!(got.is_some_and(|g| g == p.to_string_lossy()));"#,
            r#"let run = walk::child(&d, "a").join("b"); let p = walk::child(&run, "c"); assert_eq!(said, p.display().to_string());"#,
            r#"let p = d.join("a"); let s = p.display().to_string(); assert_eq!(said, format!("at {s}"));"#,
            r#"let p = d.join("a"); let s = p.display().to_string(); assert!(said.contains(&format!("{{x}} {n} {s:>9}", n = 1)));"#,
            r#"let p = d.join("a"); assert!(ok != 1 && said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); assert!(said.replace('\\', "/").contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); assert!(said.contains(&p.display().to_string().replace("one", "two")));"#,
            r#"let p = d.join("a"); assert!(said.contains(&p.display().to_string().replace('\\', "\\\\")));"#,
        ] {
            assert_eq!(read("", red), vec![(1, Form::Joined)], "{}", red);
        }
        for green in [
            r#"let p = walk::child(&d, "a"); assert!(said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); let said = report(&p); assert!(said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); let args = [p.display().to_string()]; rule(&args); assert!(said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); let run = Run { dir: p.clone() }; go(run); assert!(said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); std::fs::write(&cfg, format!("dir={}", p.display())); assert!(said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); assert!(report(&p).contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); assert!(ok, "{}", p.display());"#,
            r#"let p = d.join("a"); assert_eq!(count(&p.display().to_string()), 3);"#,
            r#"let p = d.join("a"); assert!(!said.contains(&p.display().to_string()));"#,
            r#"let p = d.join("a"); assert_eq!(got, p);"#,
            r#"let p = d.join("a"); assert!(said != p.display().to_string());"#,
            r#"let p = d.join("a"); assert!(all.iter().all(|x| *x != p.display().to_string()));"#,
            r#"let p = d.join("a"); assert!(said.contains(&p.display().to_string().replace('\\', "/")));"#,
            r#"let p = d.join("a"); assert_eq!(said, format!("at {}", p.display()).replace("\\", "/"));"#,
            r#"let p = d.join("a"); let s = p.display().to_string(); go(&format!("dir={s}")); assert!(said.contains(&s));"#,
            r#"let p = d.join("a"); let s = p.display().to_string(); assert!(ok, "at {s}");"#,
        ] {
            assert_eq!(read("", green), Vec::new(), "{}", green);
        }
        let helper = "impl R { fn dir(&self) -> PathBuf { self.root.join(\"a\") } }";
        assert_eq!(read(helper, "assert_eq!(said, r.dir().display().to_string());"), vec![(1, Form::Joined)]);
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a use that hands the path to nothing leaves the
    // comparison a finding, and an assignment, a loop's header or a call after a block does not
    #[test]
    fn a_use_beside_the_comparison_is_an_echo_only_where_it_hands_the_path_on() {
        let around = |used: &str| read("", &format!("let {} assert!(said().contains(&p.display().to_string()));", used));
        for red in [
            r#"p = d().join("a"); if code() == 0 && p.exists() { note(); }"#,
            r#"p = d().join("a"); for x in [1] { note(x); } p.metadata();"#,
            r#"p = d().join("a"); if code() == 0 { note(); } p.metadata();"#,
            r#"p = d().join("a"); let seen = match mode() { M::A => p.exists(), _ => false };"#,
            r#"p = d().join("a"); while code() != 0 && p.exists() { note(); }"#,
            r#"p = d().join("a"); match mode() { M::A => { note(); } _ => { p.metadata(); } }"#,
            r#"p = d().join("a"); match mode() { M::A => total += 1, M::B => { note(); } _ => p.metadata(), };"#,
            r#"p = d().join("a"); if code() == LIMIT { p.metadata(); }"#,
            r#"p = d().join("a"); for x in LIST { p.metadata(); }"#,
            r#"p = d().join("a"); let near = code() <= 1 && p.exists();"#,
            r#"p = d().join("a"); go(other.p);"#,
            r#"p = d().join("a"); go(kinds::p);"#,
            r#"p = d().join("a"); go(Run { p: made() });"#,
        ] {
            assert_eq!(around(red), vec![(1, Form::Joined)], "{}", red);
        }
        for green in [
            r#"p = d().join("a"); if code() == 0 { note(); } go(&p);"#,
            r#"p = d().join("a"); let run; if code() == 0 { run = p.clone(); }"#,
            r#"p = d().join("a"); for x in [&p] { go(x); }"#,
            r#"p = d().join("a"); let all = match mode() { M::A => Run { dir: p.clone() }, _ => none() }.start(); go(all);"#,
            r#"p = d().join("a"); let mut line = String::new(); line += &p.display().to_string();"#,
            r#"p = d().join("a"); go(Run { p });"#,
            r#"p = d().join("a"); let at = if code() == 0 { p.clone() } else { none() }; go(&at);"#,
            r#"p = d().join("a"); match mode() { M::A => p.exists(), _ => { seen = p.clone(); } };"#,
            r#"p = d().join("a"); go(0..p.len());"#,
            r#"p = d().join("a"); let at = match mode() { M::A => { note(); none() } _ => p.clone() }; go(&at);"#,
        ] {
            assert_eq!(around(green), Vec::new(), "{}", green);
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a scratch spelling is a finding only where no name it
    // is spelled from was handed on
    #[test]
    fn a_scratch_spelling_is_read_where_no_name_it_comes_from_was_handed_on() {
        for red in [
            r#"split_layout(&env, "x", |s| { let half = cut(&a); let held = s.write(ATTRS, &half); let said = go(); assert!(said.starts_with(&held)); for f in [&held] { put(f); } });"#,
            r#"split_layout(&env, "x", |s| { assert_eq!(top(), s.root); });"#,
            r#"let d = scratch::temp("x"); let f = walk::child(&d, "a"); assert!(said.contains(&f.display().to_string()));"#,
            r#"let d = std::env::temp_dir(); assert_eq!(cwd(), format!("{}/a", d.display()));"#,
            r#"split_layout(&env, "x", |s| { let held = s.write(A, "b"); assert!(said.starts_with(&format!("{held}: "))); });"#,
            r#"split_layout(&env, "x", |s| { let held = s.write(A, "b"); let want = format!("{held}: "); assert!(said.starts_with(&want)); });"#,
        ] {
            assert_eq!(read("", red), vec![(1, Form::Scratch)], "{}", red);
        }
        for green in [
            r#"split_layout(&env, "x", |s| { let held = s.write(A, "b"); assert!(said.starts_with(&walk::physical_against(".", &held))); });"#,
            r#"split_layout(&env, "x", |s| { let held = s.write(A, "b"); let said = go(&held); assert!(said.starts_with(&held)); });"#,
            r#"split_layout(&env, "x", |s| { assert!(!said.contains(&s.root)); });"#,
            r#"let d = scratch::temp("x"); let f = walk::child(&d, "a"); let said = go(&d); assert!(said.contains(&f.display().to_string()));"#,
            r#"let d = scratch::temp("x"); std::fs::write(&d, "y"); assert_eq!(std::fs::read(&d), "y");"#,
        ] {
            assert_eq!(read("", green), Vec::new(), "{}", green);
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — a one-letter directory is a finding only in a test
    // that calls a function judging this host's drive, and only where no host answer is injected
    #[test]
    fn a_one_letter_directory_is_read_only_beside_a_host_judged_drive_reader() {
        let shipped = "fn tree(l: &str, windows: bool) -> String { if windows { msys_drive(l) } else { l.into() } }\n\
                       pub fn lock(p: &str) -> String { tree(p, cfg!(windows)) }\n";
        for red in [r#"put("tree=/w/a\n"); lock("k");"#, r#"assert_eq!(lock("/w/a"), "x");"#] {
            assert_eq!(read(shipped, red), vec![(1, Form::Drive)], "{}", red);
        }
        for green in [
            r#"put("tree=/work/a\n"); lock("k");"#,
            r#"assert_eq!(tree("/w/a", true), "w:/a");"#,
            r#"assert_eq!(tree("/w/a", false), "/w/a"); lock("k");"#,
            r#"lock("k"); let s = "a/w/b";"#,
        ] {
            assert_eq!(read(shipped, green), Vec::new(), "{}", green);
        }
    }

    // spec: gate-sdk/SPEC.md §check-path-dialect — shipped code is every function outside a test
    // item, so a reader below one is derived and its own literals are not a test's
    #[test]
    fn a_drive_reader_below_a_test_item_is_shipped_code() {
        let beside = "struct H;\nimpl H {\n    #[cfg(test)]\n    fn set(&mut self) {}\n    #[cfg(test)]\n    const N: [u8; 1] = [0];\n}\n\
                      fn lock(p: &str) -> String { msys_drive(p, cfg!(windows)) }\n\
                      fn root() -> String { lock(\"/w/a\") }\n";
        assert_eq!(read(beside, r#"assert_eq!(lock("/w/a"), "x");"#), vec![(1, Form::Drive)]);
        assert_eq!(read(beside, r#"assert_eq!(lock("/work/a"), "x");"#), Vec::new());
        assert_eq!(read("#[cfg(all(test, unix))]\nfn lock(p: &str) -> String { msys_drive(p, cfg!(windows)) }\n", r#"lock("/w/a");"#), Vec::new());
    }
}
