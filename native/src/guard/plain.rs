// spec: guard-kit/SPEC.md §The plain read — the one reader: a command's segments, each with its words,
// redirects and working directory, in either shell; nothing is run or expanded
use crate::walk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    PowerShell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Open {
    Shut,
    Glob,
    Unread,
}

#[derive(Debug, Clone)]
pub struct Word {
    pub raw: String,
    pub value: String,
    pub open: Open,
    // spec: guard-kit/SPEC.md §The plain read — the literal directory ahead of the first open character
    pub lead: Option<String>,
    pub bare: bool,
    pub process: bool,
}

impl Word {
    pub fn shut(&self) -> bool {
        self.open == Open::Shut
    }
}

#[derive(Debug, Clone)]
pub struct Redirect {
    pub write: bool,
    pub word: Word,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sep {
    Next,
    Pipe,
    Background,
}

#[derive(Debug, Clone)]
pub struct Segment {
    pub shell: Shell,
    pub text: String,
    pub words: Vec<Word>,
    pub at: usize,
    pub program: String,
    pub env: Vec<String>,
    pub redirects: Vec<Redirect>,
    pub dir: Option<String>,
    pub read: bool,
    pub piped: bool,
    // spec: guard-kit/SPEC.md §The unread posture — a shell's `-c` text or an `eval` operand no reader can open
    pub opaque: Option<String>,
}

impl Segment {
    pub fn args(&self) -> &[Word] {
        self.words.get(self.at + 1..).unwrap_or(&[])
    }

    pub fn path(&self, w: &Word) -> Option<String> {
        if w.open == Open::Unread {
            return None;
        }
        self.resolve(&w.value)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — `/tmp` lies where Git Bash mounts it, for a segment bash reads
    pub fn resolve(&self, value: &str) -> Option<String> {
        let temp = (cfg!(windows) && self.shell == Shell::Bash).then(|| std::env::temp_dir().display().to_string());
        walk::shell_word_at(self.dir.as_deref(), value, cfg!(windows), temp.as_deref())
    }

    // spec: guard-kit/SPEC.md §Untrusted downloads — a `/`-led word as Windows names it, where this host is Windows
    pub fn native(&self, value: &str) -> Option<String> {
        Some(value).filter(|v| cfg!(windows) && walk::root_on(v, false).is_some()).and_then(|v| self.resolve(v))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Span {
    Single,
    Double,
    Heredoc,
    Comment,
}

pub struct Call {
    pub segments: Vec<Segment>,
    src: Vec<char>,
    spans: Vec<(usize, usize, Span)>,
}

impl Call {
    pub fn read(text: &str, shell: Shell, dir: &str, home: Option<&str>) -> Call {
        read_at(text, shell, Some(dir.to_string()), home, &[], 0)
    }

    pub fn whole(&self) -> bool {
        self.segments.iter().all(|s| s.read)
    }

    // spec: guard-kit/SPEC.md §Consumer rules — the masked view, comments dropped
    pub fn masked(&self) -> String {
        self.viewed(|k, _| match k {
            Span::Single => "SQ".into(),
            Span::Double => "DQ".into(),
            Span::Heredoc => "HD\n".into(),
            Span::Comment => String::new(),
        })
    }

    pub fn dequoted(&self) -> String {
        self.viewed(|k, t| match k {
            Span::Single | Span::Double => {
                let from = t.iter().position(|c| *c == '\'' || *c == '"').map_or(0, |p| p + 1);
                t[from..t.len().saturating_sub(1).max(from)].iter().collect()
            }
            _ => t.iter().collect(),
        })
    }

    fn viewed(&self, put: impl Fn(Span, &[char]) -> String) -> String {
        let mut out = String::new();
        let mut at = 0;
        for (from, to, kind) in &self.spans {
            out.extend(&self.src[at.min(*from)..*from]);
            out.push_str(&put(*kind, &self.src[*from..*to]));
            at = *to;
        }
        out.extend(&self.src[at..]);
        out
    }
}

fn read_at(text: &str, shell: Shell, dir: Option<String>, home: Option<&str>, env: &[String], depth: u8) -> Call {
    let mut lexer = Lexer {
        c: text.chars().collect(),
        i: 0,
        shell,
        home: home.filter(|h| !h.is_empty()),
        spans: Vec::new(),
        bodies: Vec::new(),
        segments: Vec::new(),
        dir,
        stack: Vec::new(),
        exported: env.to_vec(),
        piped: false,
        depth,
        cur: Draft::default(),
    };
    lexer.run();
    lexer.spans.sort_by_key(|s| s.0);
    Call { segments: lexer.segments, src: lexer.c, spans: lexer.spans }
}

struct Body {
    end: String,
    strip: bool,
    quoted: bool,
}

#[derive(Default)]
struct Draft {
    from: usize,
    words: Vec<Word>,
    redirects: Vec<Redirect>,
    unread: bool,
}

struct Lexer<'a> {
    c: Vec<char>,
    i: usize,
    shell: Shell,
    home: Option<&'a str>,
    spans: Vec<(usize, usize, Span)>,
    bodies: Vec<Body>,
    segments: Vec<Segment>,
    dir: Option<String>,
    stack: Vec<Option<String>>,
    exported: Vec<String>,
    piped: bool,
    depth: u8,
    cur: Draft,
}

const LEADING: &[&str] = &["{", "}", "!", "if", "then", "elif", "else", "do", "done", "fi", "while", "until", "time"];

struct Acc {
    from: usize,
    value: String,
    open: Open,
    lead: Option<String>,
    bare: bool,
    process: bool,
}

impl Acc {
    fn open(&mut self, how: Open, headless: bool) {
        if self.open == Open::Shut {
            let cut = self.value.rfind(['/', '\\']).map_or("", |p| &self.value[..=p]);
            self.lead = (!headless).then(|| cut.to_string());
        }
        self.open = self.open.max(how);
    }
}

impl Lexer<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\0')
    }

    fn slice(&self, from: usize, to: usize) -> String {
        self.c[from.min(self.c.len())..to.min(self.c.len())].iter().collect()
    }

    fn ps(&self) -> bool {
        self.shell == Shell::PowerShell
    }

    fn span(&mut self, from: usize, to: usize, kind: Span) {
        self.spans.retain(|s| s.0 < from);
        self.spans.push((from, to.min(self.c.len()), kind));
    }

    // spec: guard-kit/SPEC.md §The plain read — a blank as the shell splits on one
    fn blank(&self, c: char) -> bool {
        matches!(c, ' ' | '\t') || self.ps() && c.is_whitespace() && c != '\n'
    }

    // spec: guard-kit/SPEC.md §The plain read — a backslash-newline is no character at all, so an operator
    // or a name is joined across one before it is matched
    fn join(&mut self) {
        let mut at = self.i;
        while !self.ps() {
            while self.at(at) == '\\' && self.at(at + 1) == '\n' {
                self.c.drain(at..at + 2);
            }
            let c = self.at(at);
            let name = self.at(self.i) == '$' && (c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '{'));
            if at >= self.c.len() || matches!(c, '\\' | '\'' | '"' | '#' | '\n') || at >= self.i + 2 && !name {
                return;
            }
            at += 1;
        }
    }

    fn run(&mut self) {
        while self.i < self.c.len() {
            self.join();
            let c = self.at(self.i);
            let next = self.at(self.i + 1);
            let head = self.cur.words.is_empty() && self.cur.redirects.is_empty();
            match c {
                '\n' => {
                    self.i += 1;
                    self.flush(Sep::Next);
                    self.bodies();
                }
                c if self.blank(c) => self.i += 1,
                '`' if self.ps() && next == '\n' => self.i += 2,
                ',' if self.ps() => self.i += 1,
                '#' => self.comment(),
                '<' if self.ps() && next == '#' => self.comment(),
                ';' => self.end(1, Sep::Next),
                '|' if next == '|' => self.end(2, Sep::Next),
                '|' if next == '&' => self.end(2, Sep::Pipe),
                '|' => self.end(1, Sep::Pipe),
                '&' if next == '&' => self.end(2, Sep::Next),
                '&' if self.ps() && head => self.i += 1,
                '&' if !self.ps() && next == '>' => self.redirect(1),
                '&' => self.end(1, Sep::Background),
                '(' if head && next == '(' && self.arithmetic() => {}
                '!' if head && next == '(' && !self.ps() => self.i += 1,
                '(' if head => {
                    self.stack.push(self.dir.clone());
                    self.i += 1;
                    self.cur.from = self.i;
                }
                ')' => {
                    self.end(1, Sep::Next);
                    if let Some(d) = self.stack.pop() {
                        self.dir = d;
                    }
                }
                '{' if self.ps() && head => self.end(1, Sep::Next),
                '}' if self.ps() => self.end(1, Sep::Next),
                '<' | '>' if !(!self.ps() && next == '(') => self.redirect(0),
                '*' if self.ps() && next == '>' => self.redirect(1),
                c if c.is_ascii_digit() && self.fd().is_some() => {
                    let n = self.fd().unwrap_or(0);
                    self.redirect(n);
                }
                _ => self.word_in(),
            }
        }
        self.flush(Sep::Next);
    }

    fn end(&mut self, width: usize, sep: Sep) {
        let to = self.i;
        self.i += width;
        self.flush_to(to, sep);
    }

    fn flush(&mut self, sep: Sep) {
        self.flush_to(self.i, sep);
    }

    fn fd(&self) -> Option<usize> {
        let n = (self.i..self.c.len()).take_while(|i| self.at(*i).is_ascii_digit()).count();
        matches!(self.at(self.i + n), '<' | '>').then_some(n)
    }

    fn comment(&mut self) {
        let from = self.i;
        if self.at(from) == '<' {
            while self.i < self.c.len() && !(self.at(self.i) == '#' && self.at(self.i + 1) == '>' && self.i > from + 1) {
                self.i += 1;
            }
            self.i += 2;
        } else {
            while self.i < self.c.len() && self.at(self.i) != '\n' {
                self.i += 1;
            }
        }
        self.i = self.i.min(self.c.len());
        self.span(from, self.i, Span::Comment);
    }

    // spec: guard-kit/SPEC.md §The plain read — `((…))` is arithmetic where its two marks close together,
    // else two groups
    fn arithmetic(&mut self) -> bool {
        let (inner, shut) = self.paren(self.i + 2);
        if !shut || self.at(inner) != ')' {
            return false;
        }
        self.i = inner + 1;
        self.cur.unread = true;
        self.cur.words.push(opaque(self.slice(self.cur.from, self.i)));
        true
    }

    // spec: guard-kit/SPEC.md §The plain read — a heredoc's body is data
    fn bodies(&mut self) {
        for body in std::mem::take(&mut self.bodies) {
            let from = self.i;
            self.i = self.body(from, &body);
            self.span(from, self.i, Span::Heredoc);
        }
        self.cur.from = self.i;
    }

    // spec: guard-kit/SPEC.md §The plain read — the end word is a word whose quotes are removed and which is
    // never expanded, and only a quoted one makes the body literal
    fn delimiter(&mut self) -> Body {
        let strip = self.at(self.i) == '-';
        self.i += usize::from(strip);
        self.blanks();
        let home = self.home.take();
        let w = self.word();
        self.home = home;
        Body { end: w.value, strip, quoted: w.raw.contains(['\'', '"', '\\']) }
    }

    fn body(&self, mut i: usize, body: &Body) -> usize {
        let mut line = String::new();
        while i < self.c.len() {
            let stop = (i..self.c.len()).find(|j| self.at(*j) == '\n').unwrap_or(self.c.len());
            line.push_str(&self.slice(i, stop));
            i = (stop + 1).min(self.c.len());
            if !body.quoted && line.chars().rev().take_while(|c| *c == '\\').count() % 2 == 1 {
                line.pop();
                continue;
            }
            if (if body.strip { line.trim_start_matches('\t') } else { &line }) == body.end {
                break;
            }
            line.clear();
        }
        i
    }

    fn redirect(&mut self, skip: usize) {
        let from = self.i;
        self.i += skip;
        let write = self.at(self.i) == '>';
        let run = (self.i..self.c.len()).take_while(|i| matches!(self.at(*i), '<' | '>')).count();
        let ops = self.slice(self.i, self.i + run);
        self.i += run;
        if ops == "<<" {
            let body = self.delimiter();
            self.bodies.push(body);
            return;
        }
        let dup = self.at(self.i) == '&';
        if dup || self.at(self.i) == '|' {
            self.i += 1;
        }
        self.blanks();
        if self.i >= self.c.len() || matches!(self.at(self.i), '\n' | ';' | '|') {
            self.cur.unread = true;
            self.i = self.i.max(from + 1);
            return;
        }
        let word = self.word();
        if ops == "<<<" || dup && word.value.chars().all(|c| c.is_ascii_digit() || c == '-') {
            return;
        }
        self.cur.redirects.push(Redirect { write: write || ops == "<>", word });
    }

    fn blanks(&mut self) {
        while matches!(self.at(self.i), ' ' | '\t') {
            self.i += 1;
        }
    }

    fn word_in(&mut self) {
        let w = self.word();
        if self.cur.words.is_empty() && self.cur.redirects.is_empty() {
            let timed = w.value == "time" && self.slice(self.i, self.i + 2) == " -";
            if w.bare && LEADING.contains(&w.value.as_str()) && !timed {
                self.cur.from = self.i;
                return;
            }
            if w.bare && w.value == "[[" && !self.ps() {
                let close = (self.i..self.c.len()).find(|i| self.slice(*i, i + 3) == " ]]");
                self.i = close.map_or(self.c.len(), |i| i + 3);
                self.cur.unread = true;
            }
        }
        self.cur.words.push(w);
    }

    // spec: guard-kit/SPEC.md §The plain read — one word: its value, whether it is open, and its lead
    fn word(&mut self) -> Word {
        let mut a =
            Acc { from: self.i, value: String::new(), open: Open::Shut, lead: None, bare: true, process: false };
        while self.i < self.c.len() {
            self.join();
            let c = self.at(self.i);
            let next = self.at(self.i + 1);
            let start = self.i == a.from;
            match c {
                '<' | '>' if start && next == '(' => {
                    a.process = true;
                    self.expand(&mut a, 2);
                }
                '(' if self.ps() => self.expand(&mut a, 1),
                '(' => {
                    self.cur.unread = true;
                    self.expand(&mut a, 1);
                }
                '{' if self.ps() => self.braces(&mut a),
                '@' if self.ps() && start && matches!(next, '\'' | '"') => self.here_string(&mut a, next),
                '@' if self.ps() && next == '(' => self.expand(&mut a, 2),
                '}' | ',' if self.ps() => break,
                _ if self.breaks(self.i) => break,
                '\'' => self.single(&mut a),
                '"' => self.double(&mut a),
                '\\' if !self.ps() => self.escape(&mut a),
                '`' if self.ps() => self.escape(&mut a),
                '`' => {
                    let to = self.ticks(self.i + 1);
                    self.take(&mut a, to);
                }
                '$' => self.dollar(&mut a, false),
                '~' if start => {
                    let sep = self.at(self.i + 1);
                    match self.home {
                        Some(h) if sep == '/' || self.breaks(self.i + 1) || self.ps() && sep == '\\' => {
                            a.value.push_str(h);
                            self.i += 1;
                        }
                        _ => {
                            a.open(Open::Unread, true);
                            a.value.push('~');
                            self.i += 1;
                        }
                    }
                }
                '{' if self.brace_list() => {
                    a.open(Open::Unread, a.value.is_empty());
                    let to = self.shut_brace(self.i + 1);
                    self.take(&mut a, to);
                }
                '*' | '?' => {
                    a.open(Open::Glob, false);
                    a.value.push(c);
                    self.i += 1;
                }
                '[' if (self.i + 2..self.c.len()).take_while(|i| !self.breaks(*i)).any(|i| self.at(i) == ']') => {
                    a.open(Open::Glob, false);
                    a.value.push(c);
                    self.i += 1;
                }
                _ => {
                    a.value.push(c);
                    self.i += 1;
                }
            }
        }
        if self.i == a.from {
            self.i += 1;
            self.cur.unread = true;
        }
        Word {
            raw: self.slice(a.from, self.i),
            value: a.value,
            open: a.open,
            lead: a.lead,
            bare: a.bare,
            process: a.process,
        }
    }

    fn breaks(&self, i: usize) -> bool {
        i >= self.c.len() || self.blank(self.at(i)) || matches!(self.at(i), '\n' | ';' | '|' | '&' | '<' | '>' | ')')
    }

    // spec: guard-kit/SPEC.md §The plain read — text no reader expands is kept as written
    fn take(&mut self, a: &mut Acc, to: usize) {
        a.open(Open::Unread, a.value.is_empty());
        let text = self.slice(self.i, to);
        a.value.push_str(&text);
        self.i = to.min(self.c.len());
    }

    fn expand(&mut self, a: &mut Acc, width: usize) {
        let (to, shut) = self.paren(self.i + width);
        self.cur.unread |= !shut;
        self.take(a, to);
    }

    fn escape(&mut self, a: &mut Acc) {
        a.bare = false;
        if self.at(self.i + 1) != '\n' && self.i + 1 < self.c.len() {
            a.value.push(self.at(self.i + 1));
        }
        self.i = (self.i + 2).min(self.c.len());
    }

    fn single(&mut self, a: &mut Acc) {
        let from = self.i;
        a.bare = false;
        self.i += 1;
        loop {
            if self.i >= self.c.len() {
                self.cur.unread = true;
                break;
            }
            let c = self.at(self.i);
            self.i += 1;
            if c == '\'' {
                if !(self.ps() && self.at(self.i) == '\'') {
                    break;
                }
                self.i += 1;
            }
            a.value.push(c);
        }
        self.span(from, self.i, Span::Single);
    }

    // spec: guard-kit/SPEC.md §The plain read — `$'…'` decoded through its plain escapes, any other open
    fn ansi(&mut self, a: &mut Acc) {
        let from = self.i;
        a.bare = false;
        self.i += 2;
        while self.i < self.c.len() && self.at(self.i) != '\'' {
            let mut c = self.at(self.i);
            if c == '\\' {
                self.i += 1;
                c = match self.at(self.i) {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    c @ ('\\' | '\'' | '"') => c,
                    c => {
                        a.open(Open::Unread, a.value.is_empty());
                        c
                    }
                };
            }
            a.value.push(c);
            self.i += 1;
        }
        self.cur.unread |= self.i >= self.c.len();
        self.i = (self.i + 1).min(self.c.len());
        self.span(from, self.i, Span::Single);
    }

    fn double(&mut self, a: &mut Acc) {
        let from = self.i;
        a.bare = false;
        self.i += 1;
        let esc = if self.ps() { '`' } else { '\\' };
        loop {
            self.join();
            let c = self.at(self.i);
            let next = self.at(self.i + 1);
            if self.i >= self.c.len() {
                self.cur.unread = true;
                break;
            }
            if c == '"' {
                self.i += 1;
                if self.ps() && next == '"' {
                    a.value.push('"');
                    self.i += 1;
                    continue;
                }
                break;
            }
            if c == esc && (self.ps() || matches!(next, '$' | '"' | '\\' | '`' | '\n')) {
                if next != '\n' {
                    a.value.push(next);
                }
                self.i += 2;
            } else if c == '$' {
                self.dollar(a, true);
            } else if c == '`' {
                let to = self.ticks(self.i + 1);
                self.take(a, to);
            } else {
                a.value.push(c);
                self.i += 1;
            }
        }
        self.i = self.i.min(self.c.len());
        self.span(from, self.i, Span::Double);
    }

    fn here_string(&mut self, a: &mut Acc, quote: char) {
        let from = self.i;
        a.bare = false;
        let close = (from..self.c.len()).find(|i| self.at(*i) == '\n' && self.at(i + 1) == quote && self.at(i + 2) == '@');
        self.cur.unread |= close.is_none();
        let body = self.slice(from + 2, close.unwrap_or(self.c.len())).trim_start_matches(['\r', '\n']).to_string();
        if quote == '"' && body.contains('$') {
            a.open(Open::Unread, true);
        }
        a.value.push_str(&body);
        self.i = close.map_or(self.c.len(), |i| i + 3);
        self.span(from, self.i, if quote == '"' { Span::Double } else { Span::Single });
    }

    fn dollar(&mut self, a: &mut Acc, quoted: bool) {
        let next = self.at(self.i + 1);
        let name = |from: usize| {
            from + (from..self.c.len()).take_while(|i| self.at(*i).is_ascii_alphanumeric() || self.at(*i) == '_').count()
        };
        match next {
            '\'' if !quoted && !self.ps() => return self.ansi(a),
            '"' if !quoted && !self.ps() => self.i += 1,
            '(' => self.expand(a, 2),
            '{' => {
                let to = self.shut_brace(self.i + 2);
                self.cur.unread |= to > self.c.len();
                match self.home {
                    Some(h) if a.value.is_empty() && self.slice(self.i, to) == "${HOME}" => {
                        a.value.push_str(h);
                        self.i = to;
                    }
                    _ => self.take(a, to),
                }
            }
            c if c.is_ascii_alphanumeric() || c == '_' => {
                let mut to = if c.is_ascii_digit() { self.i + 2 } else { name(self.i + 1) };
                if self.ps() && self.at(to) == ':' {
                    to = name(to + 1);
                }
                let spelled = self.slice(self.i, to);
                let homely = spelled == "$HOME"
                    || self.ps() && ["$home", "$env:userprofile", "$env:home"].contains(&spelled.to_lowercase().as_str());
                match self.home {
                    Some(h) if a.value.is_empty() && homely => {
                        a.value.push_str(h);
                        self.i = to;
                    }
                    _ => self.take(a, to),
                }
            }
            '@' | '*' | '#' | '?' | '$' | '!' | '-' if !self.ps() => self.take(a, self.i + 2),
            _ => {
                a.value.push('$');
                self.i += 1;
            }
        }
        a.bare = false;
    }

    fn ticks(&self, mut i: usize) -> usize {
        while i < self.c.len() && self.at(i) != '`' {
            i += if self.at(i) == '\\' { 2 } else { 1 };
        }
        i + 1
    }

    fn shut_brace(&self, mut i: usize) -> usize {
        let mut depth = 1;
        while i < self.c.len() {
            match self.at(i) {
                '\\' => i += 1,
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            i += 1;
            if depth == 0 {
                return i;
            }
        }
        self.c.len() + 1
    }

    fn braces(&mut self, a: &mut Acc) {
        let to = self.shut_brace(self.i + 1);
        self.cur.unread |= to > self.c.len();
        self.take(a, to);
    }

    fn brace_list(&self) -> bool {
        let mut depth = 0;
        for i in self.i..self.c.len() {
            match self.at(i) {
                '{' => depth += 1,
                '}' if depth == 1 => return false,
                '}' => depth -= 1,
                ',' if depth == 1 => return self.shut_brace(self.i + 1) <= self.c.len(),
                '.' if depth == 1 && self.at(i + 1) == '.' => return self.shut_brace(self.i + 1) <= self.c.len(),
                '\'' | '"' => {}
                c if self.blank(c) || matches!(c, '\n' | ';' | '|' | '&') => return false,
                _ => {}
            }
        }
        false
    }

    // spec: guard-kit/SPEC.md §The plain read — the end of a `(…)` read from inside it, its quotes, comments
    // and heredocs stepped over, and whether it closed
    fn paren(&mut self, mut i: usize) -> (usize, bool) {
        let mut depth = 1;
        let mut bodies: Vec<Body> = Vec::new();
        let esc = if self.ps() { '`' } else { '\\' };
        while i < self.c.len() {
            let c = self.at(i);
            match c {
                c if c == esc => i += 1,
                '\'' | '"' => {
                    let at = std::mem::replace(&mut self.i, i);
                    let mut skipped = Acc {
                        from: i,
                        value: String::new(),
                        open: Open::Shut,
                        lead: None,
                        bare: false,
                        process: false,
                    };
                    if c == '"' {
                        self.double(&mut skipped);
                    } else {
                        self.single(&mut skipped);
                    }
                    i = std::mem::replace(&mut self.i, at);
                    continue;
                }
                '`' => {
                    i = self.ticks(i + 1);
                    continue;
                }
                '#' if self.breaks(i.wrapping_sub(1)) => {
                    while i < self.c.len() && self.at(i) != '\n' {
                        i += 1;
                    }
                    continue;
                }
                '<' if self.at(i + 1) == '<' && self.at(i + 2) != '<' && self.at(i.wrapping_sub(1)) != '<' && !self.ps() => {
                    let from = (i + 2..self.c.len()).find(|j| !matches!(self.at(*j), '-' | ' ' | '\t')).unwrap_or(self.c.len());
                    if !self.breaks(from) && !self.at(from).is_ascii_digit() {
                        let at = std::mem::replace(&mut self.i, i + 2);
                        bodies.push(self.delimiter());
                        i = std::mem::replace(&mut self.i, at);
                        continue;
                    }
                }
                '\n' => {
                    i += 1;
                    for body in std::mem::take(&mut bodies) {
                        i = self.body(i, &body);
                    }
                    continue;
                }
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return (i + 1, true);
                    }
                }
                _ => {}
            }
            i += 1;
        }
        (self.c.len(), false)
    }

    fn flush_to(&mut self, to: usize, sep: Sep) {
        let draft = std::mem::take(&mut self.cur);
        self.cur.from = self.i;
        let piped = std::mem::replace(&mut self.piped, sep == Sep::Pipe);
        if draft.words.is_empty() && draft.redirects.is_empty() && !draft.unread {
            self.piped |= piped;
            return;
        }
        let mut seg = Segment {
            shell: self.shell,
            text: self.slice(draft.from, to).trim().to_string(),
            words: draft.words,
            at: 0,
            program: String::new(),
            env: self.exported.clone(),
            redirects: draft.redirects,
            dir: self.dir.clone(),
            read: !draft.unread,
            piped,
            opaque: None,
        };
        find_program(&mut seg, self.shell);
        if seg.program == "cd" {
            if !piped && sep == Sep::Next {
                self.dir = moved(&seg, self.home);
            }
        } else if matches!(seg.program.as_str(), "pushd" | "popd") {
            self.dir = None;
        } else if seg.program == "export" {
            let set = seg.args().iter().filter_map(|w| assigned(&w.raw));
            self.exported.extend(set.map(str::to_string));
        }
        let nested = if self.depth == 0 { self.nested(&mut seg) } else { None };
        self.segments.push(seg);
        self.segments.extend(nested.into_iter().flatten());
    }

    // spec: guard-kit/SPEC.md §The plain read — a literal `-c` text, read one level down
    fn nested(&mut self, seg: &mut Segment) -> Option<Vec<Segment>> {
        if seg.program == "eval" {
            seg.opaque = seg.args().iter().find(|w| !w.shut()).map(|w| w.raw.clone());
            return None;
        }
        if !matches!(seg.program.as_str(), "bash" | "sh" | "zsh") {
            return None;
        }
        let mut args = seg.args().iter();
        while let Some(w) = args.next() {
            if !w.value.starts_with(['-', '+']) {
                return None;
            }
            let short = !w.value.starts_with("--");
            if short && w.value.contains('c') {
                let text = args.find(|w| !w.value.starts_with('-'))?.clone();
                if !text.shut() {
                    seg.opaque = Some(text.raw);
                    return None;
                }
                let call = read_at(&text.value, Shell::Bash, seg.dir.clone(), self.home, &seg.env, 1);
                return Some(call.segments);
            }
            if short && w.value.ends_with(['o', 'O']) {
                args.next();
            }
        }
        None
    }
}

fn opaque(raw: String) -> Word {
    Word { value: raw.clone(), raw, open: Open::Unread, lead: None, bare: false, process: false }
}

fn moved(seg: &Segment, home: Option<&str>) -> Option<String> {
    let mut to = seg.args().iter().filter(|w| !matches!(w.value.as_str(), "--" | "-P" | "-L" | "-Path" | "-LiteralPath"));
    let Some(w) = to.next() else { return home.map(str::to_string) };
    (seg.read && w.shut() && w.value != "-" && to.next().is_none()).then(|| seg.resolve(&w.value)).flatten()
}

fn assigned(raw: &str) -> Option<&str> {
    let n = raw.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))?;
    let named = n > 0 && !raw.starts_with(|c: char| c.is_ascii_digit());
    let rest = raw[n..].strip_prefix('+').unwrap_or(&raw[n..]);
    (named && (rest.starts_with('=') || rest.starts_with('['))).then_some(&raw[..n])
}

// spec: guard-kit/SPEC.md §The plain read — the wrappers, each with its options that take no value, those
// that take one, and its count of leading operands
const WRAPPERS: &[(&str, &[&str], &[&str], usize)] = &[
    ("command", &["-p"], &[], 0),
    ("nohup", &[], &[], 0),
    ("time", &["-p", "-v", "-a"], &["-f", "-o"], 0),
    ("env", &["-i", "-", "-0", "-v", "--ignore-environment"], &["-u", "--unset", "-C", "--chdir"], 0),
    ("sudo", &["-E", "-n", "-H", "-S", "-k", "-b", "-i", "-s"], &["-u", "-g", "-h", "-p"], 0),
    ("timeout", &["--foreground", "--preserve-status", "-v", "--verbose"], &["-k", "--kill-after", "-s", "--signal"], 1),
];

const REMOVE_ITEM: &[&str] = &["remove-item", "ri", "rm", "rmdir", "del", "erase", "rd"];
const SET_LOCATION: &[&str] = &["set-location", "sl", "chdir", "cd"];

fn base(value: &str, shell: Shell) -> String {
    let name = value.rsplit(if cfg!(windows) || shell == Shell::PowerShell { &['/', '\\'][..] } else { &['/'][..] });
    let name = name.into_iter().next().unwrap_or(value);
    let cut = name.len().saturating_sub(4);
    let name = if name.get(cut..).is_some_and(|x| x.eq_ignore_ascii_case(".exe")) { &name[..cut] } else { name };
    if shell == Shell::Bash {
        return name.to_string();
    }
    let name = name.to_lowercase();
    match name.as_str() {
        n if REMOVE_ITEM.contains(&n) => "rm".into(),
        n if SET_LOCATION.contains(&n) => "cd".into(),
        _ => name,
    }
}

fn find_program(seg: &mut Segment, shell: Shell) {
    let mut at = 0;
    let mut env = Vec::new();
    loop {
        while let Some(n) = seg.words.get(at).and_then(|w| assigned(&w.raw)).filter(|_| shell == Shell::Bash) {
            env.push(n.to_string());
            at += 1;
        }
        let Some(w) = seg.words.get(at) else { break };
        if !w.shut() {
            break;
        }
        seg.program = base(&w.value, shell);
        let Some((name, plain, valued, operands)) =
            WRAPPERS.iter().find(|(n, ..)| *n == seg.program && shell == Shell::Bash)
        else {
            break;
        };
        let mut next = at + 1;
        while let Some(o) = seg.words.get(next).filter(|w| w.value.starts_with('-')) {
            let (key, glued) = o.value.split_once('=').map_or((o.value.as_str(), None), |(k, v)| (k, Some(v)));
            let short = valued.iter().find(|v| v.len() == 2 && key.len() > 2 && key.starts_with(**v));
            let value = if o.value == "--" || plain.contains(&key) {
                None
            } else if valued.contains(&key) {
                next += usize::from(glued.is_none());
                glued.or_else(|| seg.words.get(next).filter(|w| w.shut()).map(|w| w.value.as_str())).map(str::to_string)
            } else if let Some(v) = short {
                Some(o.value[v.len()..].to_string())
            } else {
                seg.read &= *name == "command" && matches!(key, "-v" | "-V");
                seg.at = at;
                seg.env.extend(env);
                return;
            };
            if *name == "env" && matches!(key.get(..2), Some("-C")) || key == "--chdir" {
                seg.dir = value.and_then(|v| seg.resolve(&v));
            }
            next += 1;
        }
        next += operands;
        if next >= seg.words.len() {
            break;
        }
        seg.program.clear();
        at = next;
    }
    seg.at = at.min(seg.words.len());
    seg.env.extend(env);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bash(text: &str) -> Call {
        Call::read(text, Shell::Bash, "/work", Some("/hm"))
    }

    fn shown(call: &Call) -> Vec<String> {
        let words = |s: &Segment| s.words[s.at.min(s.words.len())..].iter().map(|w| w.value.clone()).collect::<Vec<_>>();
        call.segments.iter().map(|s| format!("{}{}", if s.read { "" } else { "?" }, words(s).join("|"))).collect()
    }

    #[test]
    fn segments_split_at_unquoted_operators_and_step_over_keywords_and_groups() {
        assert_eq!(shown(&bash("a 'x;y' && b||c |& d; if e; then f; fi")), ["a|x;y", "b", "c", "d", "e", "f"]);
        assert_eq!(shown(&bash("((git commit -m x --no-verify); ls)")), ["git|commit|-m|x|--no-verify", "ls"]);
        assert_eq!(shown(&bash("!(git push) & # rm -rf /\nls")), ["git|push", "ls"]);
        assert_eq!(shown(&bash("cat <<'E' | wc\nrm -rf / 'x\nE\nls <<<'a b'")), ["cat", "wc", "ls"]);
        assert_eq!(shown(&bash("x=$(cat <<'E'\nit's ) \"\nE\n); ls")), ["", "ls"]);
        assert_eq!(shown(&bash("a |\n# c\n\nb; c")), ["a", "b", "c"]);
        assert!(bash("a |\n# c\n\nb").segments[1].piped && !bash("a | b\nc").segments[2].piped);
    }

    #[test]
    fn a_word_splits_where_bash_splits_it_and_joins_across_a_backslash_newline() {
        assert_eq!(shown(&bash("echo a\r# ; git push -f")), ["echo|a\r#", "git|push|-f"]);
        assert_eq!(shown(&bash("a\u{a0}b c\u{b}")), ["a\u{a0}b|c\u{b}"]);
        assert_eq!(shown(&bash("a &\\\n& g\\\nit x |\\\n| c \"$HO\\\nME\" $HO\\\nME/x '\\\n' \\\\\nd")), [
            "a",
            "git|x",
            "c|/hm|/hm/x|\\\n|\\",
            "d"
        ]);
        assert_eq!(shown(&bash("cat <\\\n<E\nE\\\n\nb")), ["cat", "b"]);
        assert_eq!(shown(&bash("cat <<'E'\nx\\\nE\nb")), ["cat", "b"]);
        assert_eq!(shown(&bash("cat <<$X\nE\n$X\nb")), ["cat", "b"]);
        for end in ["$'EOF'", "$\"EOF\"", "E'O'F", "\\EOF", "\"EO\"F"] {
            assert_eq!(shown(&bash(&format!("cat <<{end}\na\nEOF\nb"))), ["cat", "b"], "{end}");
            assert_eq!(shown(&bash(&format!("x=$(cat <<{end}\na )\nEOF\n); b"))), ["", "b"], "{end}");
        }
        assert_eq!(shown(&bash("cat <<\"E\\\"F\"\na\nE\"F\nb")), ["cat", "b"]);
        assert_eq!(shown(&bash("cat <<\"E F\"\na\nE F\nb; x=$(cat <<'E F'\n)\nE F\n); c")), ["cat", "b", "", "c"]);
        assert_eq!(shown(&bash("cat <<$HOME\na\n$HOME\nb")), ["cat", "b"]);
        assert_eq!(shown(&bash("cat <<E\nE\r\nb\nE\nc")), ["cat", "c"]);
    }

    #[test]
    fn a_word_has_a_value_or_is_open_with_its_lead() {
        let call = bash("p a\\ b'c'\"d\" src/$X ~/* \"$HOME/x\" $X/y {a,b} HEAD@{1} a[1]b ${HOME}");
        let args = call.segments[0].args();
        let seen: Vec<_> = args.iter().map(|w| (w.value.as_str(), w.open, w.lead.as_deref())).collect();
        assert_eq!(
            seen,
            [
                ("a bcd", Open::Shut, None),
                ("src/$X", Open::Unread, Some("src/")),
                ("/hm/*", Open::Glob, Some("/hm/")),
                ("/hm/x", Open::Shut, None),
                ("$X/y", Open::Unread, None),
                ("{a,b}", Open::Unread, None),
                ("HEAD@{1}", Open::Shut, None),
                ("a[1]b", Open::Glob, Some("")),
                ("/hm", Open::Shut, None),
            ]
        );
    }

    #[test]
    fn the_program_stands_after_assignments_and_wrappers() {
        for (text, program) in [
            ("A=1 timeout -k 5 60 /usr/bin/git x", "git"),
            ("env -u X B=2 nohup rm x", "rm"),
            ("sudo -u me git x", "git"),
            ("command -v git", "command"),
            ("time -p git x", "git"),
            ("$X git", ""),
        ] {
            assert_eq!(bash(text).segments[0].program, program, "{text}");
        }
        assert!(!bash("timeout --odd 5 git x").whole());
        assert_eq!(bash("env -C sub git x").segments[0].dir.as_deref(), Some("/work/sub"));
    }

    #[test]
    fn the_directory_moves_with_a_literal_cd_and_returns_with_its_group() {
        let dirs = |t: &str| bash(t).segments.iter().map(|s| s.dir.clone().unwrap_or("?".into())).collect::<Vec<_>>();
        assert_eq!(dirs("(cd a && b); c"), ["/work", "/work/a", "/work"]);
        assert_eq!(dirs("cd a/../b; c; cd $X; d; cd /else; e"), ["/work", "/work/b", "/work/b", "?", "?", "/else"]);
        assert_eq!(dirs("cd; a; cd x | b; c"), ["/work", "/hm", "/hm", "/hm", "/hm"]);
    }

    #[test]
    fn a_literal_c_text_is_read_one_level_down() {
        assert_eq!(shown(&bash("bash -lc 'cd x; rm y'")), ["bash|-lc|cd x; rm y", "cd|x", "rm|y"]);
        assert!(bash("sh -c \"$X\"").segments[0].opaque.is_some());
    }

    #[test]
    fn a_construct_outside_the_read_leaves_its_segment_unread() {
        for text in ["a 'x", "a \"x", "f() { x; }", "[[ -f a && b ]] && c", "((1 + 2))", "a > ;", "a $(b"] {
            assert!(!bash(text).whole(), "{text}");
        }
        assert!(bash("[[ -f a ]] && c").segments[1].read);
    }

    #[test]
    fn redirects_keep_their_targets_and_drop_descriptors() {
        let call = bash("a >x 2>>y 2>&1 &>z <in >&2 <>both");
        let seen: Vec<_> = call.segments[0].redirects.iter().map(|r| (r.write, r.word.value.as_str())).collect();
        assert_eq!(seen, [(true, "x"), (true, "y"), (true, "z"), (false, "in"), (true, "both")]);
    }

    #[test]
    fn the_views_mask_or_drop_the_quotes() {
        let call = bash("a 'b c' \"d $(e 'f')\" # g\ncat <<E\nh\nE\ni");
        assert_eq!(call.masked(), "a SQ DQ \ncat <<E\nHD\ni");
        assert_eq!(bash("a 'b c' \"d\"").dequoted(), "a b c d");
    }

    #[test]
    fn powershell_differs_in_escape_quoting_and_names() {
        let ps = |t: &str| Call::read(t, Shell::PowerShell, "/work", Some("/hm"));
        assert_eq!(shown(&ps("Remove-Item -Recurse 'a''b', c`;d; & git x")), ["Remove-Item|-Recurse|a'b|c;d", "git|x"]);
        assert_eq!(ps("DEL x").segments[0].program, "rm");
        assert_eq!(shown(&ps("if ($a) { rm $env:USERPROFILE } <# rm / #>"))[1], "rm|/hm");
        assert_eq!(shown(&ps("git commit -m @'\nrm -rf /\n'@ -q")), ["git|commit|-m|rm -rf /|-q"]);
    }

    #[test]
    fn no_text_panics() {
        let odd = ["é", "'", "\"", "$(", "${", "`", "<<", "((", "{", "\\", "&>", "$'", "@'", "<#", "[[", ">", "~", "\0", "=", "(", ")"];
        for a in odd {
            for b in odd {
                for t in [format!("{a}{b}"), format!("rm {a} x{b}\n{a}"), format!("é{a}é{b}é")] {
                    for shell in [Shell::Bash, Shell::PowerShell] {
                        let call = Call::read(&t, shell, "/work", None);
                        let _ = (call.masked(), call.dequoted());
                    }
                }
            }
        }
    }
}
