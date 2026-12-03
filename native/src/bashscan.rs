// spec: gate-sdk/SPEC.md §port-blockers — the command-position scanner both registry arms are
// built on: a character state machine over quoting, command-substitution frames, heredocs,
// here-strings, double-bracket state, `case` levels, arithmetic and array-literal skipping.

// spec: gate-sdk/SPEC.md §The port-candidate criteria — command position is what excludes the
// attested false positives as a class: an array-literal element, a word inside a string and an
// awk-internal token are all non-command-position, so no per-case exception list is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Cmd,
    Expansion,
    Guard,
    Keyword,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub word: String,
    pub line: usize,
    pub operands: Vec<String>,
}

// spec: canon-kit/SPEC.md §check-fence-paste-unit — what put a command-position word there: a list
// separator, an operator joining it to the command before, or a construct it sits inside
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sep {
    Start,
    Newline,
    Semi,
    Amp,
    Joined,
    Inner,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub word: String,
    pub line: usize,
    pub sep: Sep,
    pub top: bool,
    pub bare_assignment: bool,
}

// spec: gate-sdk/SPEC.md §port-blockers — `command -v <prog>` is this tree's convention for
// announcing exactly this dependency, so a guarded program is a requirement with no inference.
const PROBE_FLAGS: [&str; 4] = ["-v", "-V", "-p", "-P"];

// spec: gate-sdk/SPEC.md §port-blockers — a word reaching command position in one of these keeps
// the next word in command position too; the shapes below it consume their own operand instead.
const RESUMING_KEYWORDS: [&str; 13] = [
    "if", "then", "else", "elif", "do", "while", "until", "!", "time", "fi", "done", "{", "}",
];

const OPERAND_KEYWORDS: [&str; 5] = ["for", "select", "in", "function", "["];

#[derive(Default)]
struct Frame {
    dq: bool,
    word: Vec<u8>,
    inword: bool,
    wcmd: bool,
    wline: usize,
    pending: Option<usize>,
    wsub: bool,
    tick: bool,
    sep: Option<Sep>,
    wsep: Option<Sep>,
}

#[derive(Default)]
struct Scan {
    out: Vec<Token>,
    placed: Vec<Placed>,
    pair_ticks: bool,
    sep: Option<Sep>,
    depth: usize,
    wsub: bool,
    wsep: Option<Sep>,
    cmdpos: bool,
    sq: bool,
    dq: bool,
    dbrack: bool,
    probe: u8,
    heredoc: Option<Vec<u8>>,
    hdstrip: bool,
    inword: bool,
    word: Vec<u8>,
    wcmd: bool,
    wline: usize,
    stack: Vec<Frame>,
    case_state: Vec<u8>,
    line: usize,
    pending: Option<usize>,
}

impl Scan {
    fn emit(&mut self, kind: Kind, word: &str) {
        self.out.push(Token {
            kind,
            word: word.to_string(),
            line: self.wline,
            operands: Vec::new(),
        });
    }

    fn addc(&mut self, bytes: &[u8]) {
        if !self.inword {
            self.inword = true;
            self.word.clear();
            self.wcmd = self.cmdpos;
            self.wline = self.line;
            self.wsub = false;
            self.wsep = self.sep;
        }
        self.word.extend_from_slice(bytes);
    }

    fn top(&self) -> bool {
        self.stack.is_empty() && self.depth == 0 && self.case_state.is_empty()
    }

    // spec: canon-kit/SPEC.md §check-fence-paste-unit — a compound command is one command whatever
    // it holds, so its opener is placed where it stands and everything up to its closer sits inside
    fn place(&mut self, word: &str, line: usize, bare_assignment: bool, sep: Option<Sep>) {
        self.placed.push(Placed {
            word: word.to_string(),
            line,
            sep: sep.unwrap_or(Sep::Start),
            top: self.top(),
            bare_assignment,
        });
        self.sep = Some(Sep::Inner);
        match word {
            "if" | "while" | "until" | "for" | "select" => self.depth += 1,
            "fi" | "done" => self.depth = self.depth.saturating_sub(1),
            _ => {}
        }
    }

    fn substitution(&mut self, opener: &[u8]) {
        self.addc(opener);
        self.wsub = true;
        self.push();
        if let Some(f) = self.stack.last_mut() {
            f.tick = opener == b"`";
        }
        self.cmdpos = true;
        self.sep = Some(Sep::Inner);
    }

    // spec: canon-kit/SPEC.md §check-fence-paste-unit — the placement scan pairs a closing backtick
    // with its opener, so the text after a backtick substitution is back at top level; the head scan
    // keeps its own reading, whose output its callers hold
    fn closes_tick(&self) -> bool {
        self.pair_ticks && self.stack.last().is_some_and(|f| f.tick)
    }

    // spec: gate-sdk/SPEC.md §port-blockers — inside `[[ … ]]` the scan tracks state and emits
    // nothing: a conditional's words are operands, and `]]` is what restores command position.
    fn endword(&mut self) {
        if !self.inword {
            return;
        }
        self.inword = false;
        let w = String::from_utf8_lossy(&std::mem::take(&mut self.word)).into_owned();
        if w == "]]" {
            self.dbrack = false;
            self.cmdpos = false;
            return;
        }
        if self.dbrack {
            return;
        }
        if self.wcmd {
            self.pending = None;
        } else if let Some(at) = self.pending {
            self.out[at].operands.push(w.clone());
        }
        if w == "esac" {
            self.pop_case();
            self.cmdpos = true;
            return;
        }
        if self.wcmd {
            self.probe = 0;
            let bare = is_assignment(&w) && !self.wsub;
            self.place(&w, self.wline, bare, self.wsep);
            self.classify(&w);
        } else if w == "in" && self.case_state.last() == Some(&1) {
            *self.case_state.last_mut().expect("case level checked above") = 2;
            self.cmdpos = false;
        } else if self.probe > 0 {
            self.probeword(&w);
        }
    }

    fn probeword(&mut self, t: &str) {
        if PROBE_FLAGS.contains(&t) {
            self.probe = 2;
            return;
        }
        if self.probe == 2 {
            if is_program_word(t) {
                self.emit(Kind::Guard, t);
            }
            self.probe = 0;
        }
    }

    fn pop_case(&mut self) {
        self.case_state.pop();
    }

    // spec: gate-sdk/SPEC.md §port-blockers — knob resolution for a command-position expansion is
    // the third derivation input: the name is reported and the caller resolves it through the one
    // knob resolver, so this report cannot disagree with a dispatched binary's value.
    fn classify(&mut self, t: &str) {
        if is_assignment(t) {
            self.cmdpos = true;
            return;
        }
        if t == "esac" {
            self.pop_case();
            self.cmdpos = true;
            return;
        }
        if t == "case" {
            self.case_state.push(1);
            self.cmdpos = false;
            return;
        }
        if t == "in" && self.case_state.last() == Some(&1) {
            *self.case_state.last_mut().expect("case level checked above") = 2;
            self.cmdpos = false;
            return;
        }
        if RESUMING_KEYWORDS.contains(&t) {
            self.emit(Kind::Keyword, t);
            self.cmdpos = true;
            return;
        }
        if t == "[[" {
            self.dbrack = true;
            self.cmdpos = false;
            return;
        }
        if OPERAND_KEYWORDS.contains(&t) {
            self.cmdpos = false;
            return;
        }
        // spec: canon-kit/SPEC.md §check-fence-run — an expansion head carries its operands too, the
        // first of which names the arm a fence runs the gate binary under
        if let Some(knob) = expansion_name(t) {
            self.emit(Kind::Expansion, &knob);
            self.pending = Some(self.out.len() - 1);
            self.cmdpos = false;
            return;
        }
        if t == "command" {
            self.cmdpos = false;
            self.probe = 1;
            return;
        }
        // spec: canon-kit/SPEC.md §check-fence-command-head — a command-position word that is no
        // program name (a path, a flag, a substitution's opener, `.`) is kept as its own kind with its
        // operands, which the two program readers below drop and the head reader judges
        let kind = if is_program_word(t) { Kind::Cmd } else { Kind::Other };
        self.emit(kind, t);
        self.pending = Some(self.out.len() - 1);
        self.cmdpos = false;
    }

    fn push(&mut self) {
        self.stack.push(Frame {
            dq: self.dq,
            word: std::mem::take(&mut self.word),
            inword: self.inword,
            wcmd: self.wcmd,
            wline: self.wline,
            pending: self.pending.take(),
            wsub: self.wsub,
            tick: false,
            sep: self.sep,
            wsep: self.wsep,
        });
        self.dq = false;
        self.inword = false;
    }

    fn pop(&mut self) {
        match self.stack.pop() {
            Some(f) => {
                self.dq = f.dq;
                self.word = f.word;
                self.inword = f.inword;
                self.wcmd = f.wcmd;
                self.wline = f.wline;
                self.pending = f.pending;
                self.wsub = f.wsub;
                self.sep = f.sep;
                self.wsep = f.wsep;
            }
            None => self.dq = false,
        }
    }

    fn in_case(&self) -> bool {
        self.dbrack || self.case_state.last() == Some(&2)
    }
}

fn at(b: &[u8], i: usize) -> u8 {
    if i < b.len() {
        b[i]
    } else {
        0
    }
}

// spec: gate-sdk/SPEC.md §port-blockers — an arithmetic or array-literal body is skipped whole
// rather than scanned, on the balance of its own delimiter; an unbalanced one runs to end of line.
fn skip_balanced(b: &[u8], mut k: usize, open: u8, close: u8, quotes: bool) -> usize {
    let mut depth = 1usize;
    while k < b.len() {
        let c = b[k];
        if quotes && (c == b'\'' || c == b'"') {
            k += 1;
            while k < b.len() && b[k] != c {
                k += 1;
            }
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return k + 1;
            }
        }
        k += 1;
    }
    k
}

fn is_assignment(t: &str) -> bool {
    let b = t.as_bytes();
    if b.is_empty() || !(b[0].is_ascii_alphabetic() || b[0] == b'_') {
        return false;
    }
    let mut i = 1usize;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
        i += 1;
    }
    if at(b, i) == b'[' {
        match b[i..].iter().position(|c| *c == b']') {
            Some(j) => i += j + 1,
            None => return false,
        }
    }
    if at(b, i) == b'+' {
        i += 1;
    }
    at(b, i) == b'='
}

// spec: gate-sdk/SPEC.md §port-blockers — a program word is the shape the report names: a shell
// name, never a path, an operator or a substituted fragment.
fn is_program_word(t: &str) -> bool {
    let b = t.as_bytes();
    !b.is_empty()
        && (b[0].is_ascii_alphabetic() || b[0] == b'_')
        && b[1..]
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'+' | b'-'))
}

// spec: gate-sdk/SPEC.md §port-blockers — a `"${KNOB[@]}"` or `"$KNOB"` at the head of a command is
// the knob whose resolved value's command word is the requirement; the name is what is reported.
fn expansion_name(t: &str) -> Option<String> {
    let b = t.as_bytes();
    let mut i = 0usize;
    let quoted = at(b, i) == b'"';
    if quoted {
        i += 1;
    }
    if at(b, i) != b'$' {
        return None;
    }
    i += 1;
    let braced = at(b, i) == b'{';
    if braced {
        i += 1;
    }
    if !(at(b, i).is_ascii_alphabetic() || at(b, i) == b'_') {
        return None;
    }
    let start = i;
    i += 1;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
        i += 1;
    }
    let name = String::from_utf8_lossy(&b[start..i]).into_owned();
    if at(b, i) == b'[' && matches!(at(b, i + 1), b'@' | b'*') && at(b, i + 2) == b']' {
        i += 3;
    }
    if braced {
        if at(b, i) != b'}' {
            return None;
        }
        i += 1;
    }
    if quoted {
        if at(b, i) != b'"' {
            return None;
        }
        i += 1;
    }
    if i == b.len() {
        Some(name)
    } else {
        None
    }
}

// spec: gate-sdk/SPEC.md §port-blockers — the standing blind spot carried forward, not discharged:
// the scan reads a member's own declaration text and does not follow a call into a kit library, so
// a requirement reached through a shared helper stays invisible (port-blockers-library-mediated-scan).
pub fn command_positions(text: &str) -> Vec<Token> {
    let mut out = command_words(text);
    out.retain(|t| t.kind != Kind::Keyword);
    out
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F's reader: every command word
// with its operands, and the reserved words that reached command position, so a caller can see
// which alternative of an `if` chain a command sits in
pub fn command_words(text: &str) -> Vec<Token> {
    let mut out = command_heads(text);
    out.retain(|t| t.kind != Kind::Other);
    out
}

// spec: canon-kit/SPEC.md §check-fence-command-head — every word the scan reached in command
// position, whatever its shape, so a word that names no program is visible rather than dropped
pub fn command_heads(text: &str) -> Vec<Token> {
    scan(text, false).out
}

// spec: canon-kit/SPEC.md §check-fence-paste-unit — every command-position word, assignments and
// compound openers included, with the separator that placed it and whether it sits at top level
pub fn command_placements(text: &str) -> Vec<Placed> {
    scan(text, true).placed
}

#[derive(Clone, Copy, PartialEq)]
enum Ctx {
    Dq,
    Sub(usize),
    Tick,
}

// spec: canon-kit/SPEC.md §check-docs-cmd — one line is many commands, cut at `;`, `&`, `&&`, `||`, `|`
// and `|&` where the shell reads a separator: outside quotes and escapes, a substitution's body
// included, so a separator a string quotes stays inside its command
pub fn split_commands(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let (mut out, mut stack, mut sq, mut ansi) = (Vec::new(), Vec::<Ctx>::new(), false, false);
    let (mut start, mut i) = (0usize, 0usize);
    while i < b.len() {
        let c = b[i];
        if sq {
            if ansi && c == b'\\' {
                i += 2;
                continue;
            }
            sq = c != b'\'';
            ansi &= sq;
            i += 1;
            continue;
        }
        if c == b'\\' {
            i += 2;
            continue;
        }
        let top = stack.last().copied();
        if c == b'$' && at(b, i + 1) == b'(' {
            stack.push(Ctx::Sub(0));
            i += 2;
            continue;
        }
        if c == b'`' {
            if top == Some(Ctx::Tick) {
                stack.pop();
            } else {
                stack.push(Ctx::Tick);
            }
            i += 1;
            continue;
        }
        if top == Some(Ctx::Dq) {
            if c == b'"' {
                stack.pop();
            }
            i += 1;
            continue;
        }
        if c == b'$' && at(b, i + 1) == b'\'' {
            (sq, ansi) = (true, true);
            i += 2;
            continue;
        }
        let width = match c {
            b'\'' => {
                sq = true;
                0
            }
            b'"' => {
                stack.push(Ctx::Dq);
                0
            }
            b'(' => {
                if let Some(Ctx::Sub(n)) = stack.last_mut() {
                    *n += 1;
                }
                0
            }
            b')' => {
                match stack.last_mut() {
                    Some(Ctx::Sub(0)) => {
                        stack.pop();
                    }
                    Some(Ctx::Sub(n)) => *n -= 1,
                    _ => {}
                }
                0
            }
            b'&' if at(b, i + 1) == b'&' => b"&&".len(),
            b'|' if matches!(at(b, i + 1), b'|' | b'&') => b"||".len(),
            b';' | b'&' | b'|' => b";".len(),
            _ => 0,
        };
        if width > 0 {
            out.push(line[start..i].to_string());
            start = i + width;
        }
        i += width.max(1);
    }
    out.push(line[start..].to_string());
    out
}

fn scan(text: &str, pair_ticks: bool) -> Scan {
    let mut s = Scan {
        cmdpos: true,
        pair_ticks,
        ..Scan::default()
    };
    let mut cont = false;
    for (idx, raw) in text.lines().enumerate() {
        s.line = idx + 1;
        let b = raw.as_bytes();
        let n = b.len();

        // spec: gate-sdk/SPEC.md §port-blockers — a heredoc body is skipped to its delimiter, the
        // `<<-` form matching a delimiter after leading blanks; the body is data, never source.
        if let Some(delim) = s.heredoc.clone() {
            let t = if s.hdstrip {
                raw.trim_start_matches([' ', '\t'])
            } else {
                raw
            };
            if t.as_bytes() == delim.as_slice() {
                s.heredoc = None;
                s.cmdpos = true;
            }
            continue;
        }

        let mut pend: Option<Vec<u8>> = None;
        let mut i = 0usize;
        while i < n {
            let c = b[i];

            if s.sq {
                s.addc(&b[i..i + 1]);
                if c == b'\'' {
                    s.sq = false;
                }
                i += 1;
                continue;
            }

            if s.dq {
                if c == b'\\' {
                    let end = (i + 2).min(n);
                    s.addc(&b[i..end]);
                    i += 2;
                    continue;
                }
                if c == b'$' && at(b, i + 1) == b'(' && at(b, i + 2) == b'(' {
                    i = skip_balanced(b, i + 3, b'(', b')', false);
                    continue;
                }
                if c == b'$' && at(b, i + 1) == b'{' {
                    let j = skip_balanced(b, i + 2, b'{', b'}', false);
                    s.addc(&b[i..j]);
                    i = j;
                    continue;
                }
                if c == b'$' && at(b, i + 1) == b'(' {
                    s.substitution(b"$(");
                    i += 2;
                    continue;
                }
                if c == b'`' {
                    s.substitution(b"`");
                    i += 1;
                    continue;
                }
                s.addc(&b[i..i + 1]);
                if c == b'"' {
                    s.dq = false;
                }
                i += 1;
                continue;
            }

            if c == b' ' || c == b'\t' {
                s.endword();
                i += 1;
                continue;
            }
            if c == b'\\' {
                if i + 1 == n {
                    cont = true;
                    i += 1;
                    continue;
                }
                s.addc(&b[i..i + 2]);
                i += 2;
                continue;
            }
            if c == b'#' && !s.inword {
                break;
            }
            if c == b'\'' {
                s.addc(b"'");
                s.sq = true;
                i += 1;
                continue;
            }
            if c == b'"' {
                s.addc(b"\"");
                s.dq = true;
                i += 1;
                continue;
            }

            // spec: gate-sdk/SPEC.md §port-blockers — a here-string is consumed whole as a single
            // redirection operator, **ahead of** the heredoc branch: an operator consumed whole
            // cannot be re-entered part-way, which is what makes that repair total.
            if c == b'<' && at(b, i + 1) == b'<' && at(b, i + 2) == b'<' {
                s.endword();
                i += 3;
                s.cmdpos = false;
                continue;
            }

            if c == b'<' && at(b, i + 1) == b'<' && at(b, i + 2) != b'<' {
                s.endword();
                let mut j = i + 2;
                s.hdstrip = at(b, j) == b'-';
                if s.hdstrip {
                    j += 1;
                }
                while at(b, j) == b' ' {
                    j += 1;
                }
                let q = at(b, j);
                let mut delim: Vec<u8> = Vec::new();
                if q == b'\'' || q == b'"' {
                    j += 1;
                    while j < n && b[j] != q {
                        delim.push(b[j]);
                        j += 1;
                    }
                    j += 1;
                } else {
                    while j < n && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                        delim.push(b[j]);
                        j += 1;
                    }
                }
                pend = Some(delim);
                i = j;
                s.cmdpos = false;
                continue;
            }

            if c == b'$' && at(b, i + 1) == b'(' && at(b, i + 2) == b'(' {
                i = skip_balanced(b, i + 3, b'(', b')', false);
                continue;
            }
            if c == b'$' && at(b, i + 1) == b'{' {
                let j = skip_balanced(b, i + 2, b'{', b'}', false);
                s.addc(&b[i..j]);
                i = j;
                continue;
            }
            if c == b'$' && at(b, i + 1) == b'(' {
                s.substitution(b"$(");
                i += 2;
                continue;
            }
            if c == b'<' && at(b, i + 1) == b'(' {
                s.endword();
                s.push();
                s.cmdpos = true;
                s.sep = Some(Sep::Inner);
                i += 2;
                continue;
            }
            if c == b'`' && s.closes_tick() {
                s.endword();
                s.pop();
                s.addc(b"`");
                s.cmdpos = false;
                i += 1;
                continue;
            }
            if c == b'`' {
                s.substitution(b"`");
                i += 1;
                continue;
            }
            if c == b'(' && at(b, i + 1) == b'(' && !s.inword {
                if s.cmdpos {
                    s.place("((", s.line, false, s.sep);
                }
                i = skip_balanced(b, i + 2, b'(', b')', false);
                s.cmdpos = false;
                continue;
            }
            if c == b'(' && s.inword && s.word.last() == Some(&b'=') {
                s.endword();
                let j = skip_balanced(b, i + 1, b'(', b')', true);
                let body = &b[i..j];
                if body.windows(2).any(|w| w == b"$(") || body.contains(&b'`') {
                    if let Some(last) = s.placed.last_mut() {
                        last.bare_assignment = false;
                    }
                }
                i = j;
                s.cmdpos = true;
                continue;
            }

            if c == b';' && at(b, i + 1) == b';' {
                s.endword();
                if s.case_state.last() == Some(&3) {
                    *s.case_state.last_mut().expect("case level checked above") = 2;
                }
                s.cmdpos = !s.in_case();
                s.sep = Some(Sep::Inner);
                i += 2;
                continue;
            }
            if c == b';' || c == b'&' || c == b'|' {
                s.endword();
                s.cmdpos = !s.in_case();
                s.sep = Some(separator(b, i));
                i += 1;
                continue;
            }
            if c == b'{' || c == b'(' {
                s.endword();
                if s.cmdpos {
                    s.place(if c == b'(' { "(" } else { "{" }, s.line, false, s.sep);
                }
                if c == b'(' {
                    s.push();
                } else {
                    s.depth += 1;
                }
                s.cmdpos = true;
                s.sep = Some(Sep::Inner);
                i += 1;
                continue;
            }
            // spec: gate-sdk/SPEC.md §port-blockers — **inside `[[ … ]]` only**, a `)` pops a
            // pushed substitution frame ahead of any case-pattern reading: the unscoped form was
            // tried and caught stealing a genuine `case` pattern's frame.
            if c == b')' {
                s.endword();
                if s.dbrack && !s.stack.is_empty() {
                    s.pop();
                    s.cmdpos = false;
                } else if s.in_case() {
                    if let Some(st) = s.case_state.last_mut() {
                        *st = 3;
                    }
                    s.cmdpos = true;
                    s.sep = Some(Sep::Inner);
                } else {
                    s.pop();
                    s.cmdpos = false;
                }
                i += 1;
                continue;
            }
            if c == b'}' {
                s.endword();
                s.depth = s.depth.saturating_sub(1);
                s.cmdpos = true;
                s.sep = Some(Sep::Inner);
                i += 1;
                continue;
            }
            // spec: canon-kit/SPEC.md §check-fence-command-head — an `&` or `|` fused to a
            // redirection operator (`2>&1`, `<&0`, `>|`) is that operator's, never a separator
            if c == b'>' || c == b'<' {
                s.endword();
                s.cmdpos = false;
                i += 1;
                if matches!(at(b, i), b'&' | b'|') {
                    i += 1;
                }
                continue;
            }

            s.addc(&b[i..i + 1]);
            i += 1;
        }
        s.endword();
        if let Some(d) = pend {
            s.heredoc = Some(d);
        }
        if !s.sq && !s.dq && !cont {
            s.cmdpos = !s.in_case();
            if s.sep != Some(Sep::Joined) {
                s.sep = Some(Sep::Newline);
            }
        }
        cont = false;
    }
    s
}

// spec: canon-kit/SPEC.md §check-fence-paste-unit — `&&`, `||`, `|` and `|&` join a command to the one
// before it, and an `&` beside a redirection (`2>&1`, `&>`) belongs to that redirection
fn separator(b: &[u8], i: usize) -> Sep {
    let prev = if i > 0 { b[i - 1] } else { 0 };
    let next = at(b, i + 1);
    match b[i] {
        b';' => Sep::Semi,
        b'|' => Sep::Joined,
        _ if next == b'&' || prev == b'&' || prev == b'|' => Sep::Joined,
        _ if prev == b'>' || prev == b'<' || next == b'>' => Sep::Inner,
        _ => Sep::Amp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: canon-kit/SPEC.md §check-docs-cmd — the split cuts at a separator the shell reads, never
    // at one a string quotes or an escape guards, and cuts inside a substitution's body as before
    #[test]
    fn the_split_cuts_outside_quotes_and_inside_substitutions() {
        let s = |l: &str| split_commands(l);
        assert_eq!(s("a; b && c || d | e |& f & g"), vec!["a", " b ", " c ", " d ", " e ", " f ", " g"]);
        assert_eq!(s(r#"bash "bin/a;b.sh" | x"#), vec![r#"bash "bin/a;b.sh" "#, " x"]);
        assert_eq!(s("echo 'a|b&c'; y"), vec!["echo 'a|b&c'", " y"]);
        assert_eq!(s(r"find . -exec rm {} \; ; z"), vec![r"find . -exec rm {} \; ", " z"]);
        assert_eq!(s(r#"x="$(a; bash bin/b.sh)""#), vec![r#"x="$(a"#, r#" bash bin/b.sh)""#]);
        assert_eq!(s("v=`a | b`; c"), vec!["v=`a ", " b`", " c"]);
        assert_eq!(s(r#"echo "$(f "q;r")"; g"#), vec![r#"echo "$(f "q;r")""#, " g"]);
        assert_eq!(s("$(a (b; c)); d"), vec!["$(a (b", " c))", " d"]);
    }

    // spec: canon-kit/SPEC.md §check-docs-cmd — an ANSI-C string `$'...'` reads its backslash escapes, so
    // an escaped apostrophe does not close it and the command after it is a segment of its own
    #[test]
    fn an_ansi_c_string_keeps_an_escaped_apostrophe_inside() {
        let s = |l: &str| split_commands(l);
        assert_eq!(s(r"echo $'it\'s'; bash bin/missing.sh"), vec![r"echo $'it\'s'", " bash bin/missing.sh"]);
        assert_eq!(s(r"echo $'a\\'; b"), vec![r"echo $'a\\'", " b"]);
        assert_eq!(s(r"echo $'a;b\'c|d'; e"), vec![r"echo $'a;b\'c|d'", " e"]);
        assert_eq!(s(r#"echo "$'a;b"; c"#), vec![r#"echo "$'a;b""#, " c"]);
        assert_eq!(s(r"echo \$'a;b'; c"), vec![r"echo \$'a;b'", " c"]);
    }

    fn words(text: &str, kind: Kind) -> Vec<String> {
        command_positions(text)
            .into_iter()
            .filter(|t| t.kind == kind)
            .map(|t| t.word)
            .collect()
    }

    // spec: gate-sdk/SPEC.md §The port-candidate criteria — command position excludes the attested
    // false positives as a class: an array-literal element, a word inside a string, an awk-internal
    // token. One test over all three, because one rule removes all three.
    #[test]
    fn only_a_word_at_the_head_of_a_simple_command_is_a_command() {
        assert_eq!(words("jq --raw-output .\n", Kind::Cmd), vec!["jq"]);
        assert_eq!(words("ARR=(jq shellcheck ruby)\n", Kind::Cmd), Vec::<String>::new());
        assert_eq!(words("echo \"run jq here\"\n", Kind::Cmd), vec!["echo"]);
        assert_eq!(
            words("awk '{ print length($0) }' file\n", Kind::Cmd),
            vec!["awk"]
        );
        assert_eq!(
            words("printf '%s' \"$x\" | jq .\n", Kind::Cmd),
            vec!["printf", "jq"]
        );
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the `command -v` guard is a requirement with no
    // inference, and `declare -F`'s mirror is the caller's filter rather than the scan's.
    #[test]
    fn a_command_v_guard_reports_its_program_however_it_is_spelled() {
        assert_eq!(words("command -v jq >/dev/null\n", Kind::Guard), vec!["jq"]);
        assert_eq!(words("command -V shellcheck\n", Kind::Guard), vec!["shellcheck"]);
        assert_eq!(words("command -v jq\n", Kind::Cmd), Vec::<String>::new());
    }

    // spec: gate-sdk/SPEC.md §port-blockers — a command-position expansion is reported by knob
    // name, in every spelling the report resolves: bare, braced, quoted, array-subscripted.
    #[test]
    fn a_command_position_expansion_is_reported_by_knob_name() {
        assert_eq!(words("\"$RENDERER\" --check\n", Kind::Expansion), vec!["RENDERER"]);
        assert_eq!(words("${RENDERER} --check\n", Kind::Expansion), vec!["RENDERER"]);
        assert_eq!(
            words("\"${RENDERER[@]}\" --check\n", Kind::Expansion),
            vec!["RENDERER"]
        );
        assert_eq!(
            words("VAR=1 \"$RENDERER\" x\n", Kind::Expansion),
            vec!["RENDERER"],
            "an assignment prefix keeps the next word in command position"
        );
        assert_eq!(
            words("echo \"$RENDERER\"\n", Kind::Expansion),
            Vec::<String>::new()
        );
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the here-string repair, carried forward by name: an
    // operator consumed whole cannot be re-entered part-way, and the pre-repair scan abandoned the
    // rest of the declaration and reported the unread remainder as *clean*.
    #[test]
    fn a_here_string_is_consumed_whole_and_the_scan_continues_past_it() {
        let text = "grep -q x <<<\"$payload\"\njq --version\n";
        assert_eq!(words(text, Kind::Cmd), vec!["grep", "jq"]);
        let heredoc = "cat <<'EOF'\njq is not a command here\nEOF\nshellcheck x\n";
        assert_eq!(words(heredoc, Kind::Cmd), vec!["cat", "shellcheck"]);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the double-bracket scoping is load-bearing: inside
    // `[[ … ]]` a `)` is never a case-pattern close, while a genuine `case` pattern inside a
    // command substitution must keep its frame. The negative control rides the same test.
    #[test]
    fn a_paren_pops_a_frame_only_inside_double_brackets() {
        let text = "if [[ \"$(printf x)\" == x ]]; then jq .; fi\nshellcheck y\n";
        assert_eq!(
            words(text, Kind::Cmd),
            vec!["jq", "shellcheck"],
            "the conditional stole the frame and the rest of the declaration was lost"
        );
        let control = "v=$( case \"$x\" in a) echo hi ;; esac )\njq .\n";
        assert_eq!(words(control, Kind::Cmd), vec!["echo", "jq"]);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — an end-of-file balance check cannot see an early
    // pop: the real closing `)` lands on an empty stack and the file balances by coincidence while
    // everything after the `case` is lost. So the assertion is on what follows, not on the depth.
    #[test]
    fn a_case_block_restores_command_position_for_everything_after_it() {
        let text = "case \"$x\" in\n  a) jq . ;;\n  b) shellcheck y ;;\nesac\nruby -e 1\n";
        assert_eq!(words(text, Kind::Cmd), vec!["jq", "shellcheck", "ruby"]);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — a backslash continuation keeps the next line in the
    // operand position the current command left it in, rather than restarting a command.
    #[test]
    fn a_continuation_does_not_restart_a_command() {
        let text = "jq \\\n  --raw-output \\\n  .\nshellcheck y\n";
        assert_eq!(words(text, Kind::Cmd), vec!["jq", "shellcheck"]);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — a comment runs to end of line and a substitution
    // frame restores the quoting state it was pushed under, so the scan never leaks either.
    #[test]
    fn a_comment_and_a_substitution_frame_both_close_cleanly() {
        assert_eq!(words("jq . # shellcheck is prose here\n", Kind::Cmd), vec!["jq"]);
        assert_eq!(
            words("x=\"$(shellcheck -f json y)\"\njq .\n", Kind::Cmd),
            vec!["shellcheck", "jq"]
        );
        assert_eq!(words("x=`ruby -e 1`\njq .\n", Kind::Cmd), vec!["ruby", "jq"]);
    }

    // spec: gate-sdk/SPEC.md §port-blockers — the row's line number is the word's own start line,
    // which is what makes the evidence column a `<file>:<line>` a reader can open.
    #[test]
    fn a_token_carries_the_line_its_word_started_on() {
        let toks = command_positions("jq .\n\nshellcheck \\\n  y\n");
        assert_eq!(toks.len(), 2);
        assert_eq!(toks[0].line, 1);
        assert_eq!(toks[1].line, 3);
    }

    // spec: canon-kit/SPEC.md §check-fence-paste-unit — each placement carries the separator that
    // put it there and whether it sits at top level; a closed backtick substitution is left behind
    #[test]
    fn a_placement_carries_its_separator_its_level_and_its_assignment_shape() {
        let got: Vec<(String, Sep, bool, bool)> =
            command_placements("v=1 a && b; c\n( d )\nw=`e` f\n")
                .into_iter()
                .map(|p| (p.word, p.sep, p.top, p.bare_assignment))
                .collect();
        let want = [
            ("v=1", Sep::Start, true, true),
            ("a", Sep::Inner, true, false),
            ("b", Sep::Joined, true, false),
            ("c", Sep::Semi, true, false),
            ("(", Sep::Newline, true, false),
            ("d", Sep::Inner, false, false),
            ("e", Sep::Inner, false, false),
            ("w=``", Sep::Newline, true, false),
            ("f", Sep::Inner, true, false),
        ];
        let want: Vec<(String, Sep, bool, bool)> = want
            .iter()
            .map(|(w, s, t, b)| (w.to_string(), *s, *t, *b))
            .collect();
        assert_eq!(got, want);
    }

    // spec: canon-kit/SPEC.md §check-fence-command-head — a redirection's fused `&` or `|` places no head
    #[test]
    fn a_fused_redirection_operator_places_no_head() {
        let heads: Vec<String> = command_heads("ls 2>&1 >&2 <&0 >| f\nwc -l\n")
            .into_iter()
            .map(|t| t.word)
            .collect();
        assert_eq!(heads, vec!["ls", "wc"]);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — a command carries its own operands and
    // never a substitution's, and the reserved words reach command_words but not command_positions
    #[test]
    fn a_command_carries_its_operands_and_keywords_stay_out_of_the_program_scan() {
        let toks = command_words("if x; then sha256sum \"$(basename a)\" -c y > z; fi\n");
        let sha = toks.iter().find(|t| t.word == "sha256sum").expect("sha256sum scanned");
        assert_eq!(sha.operands, vec!["\"$(\"", "-c", "y", "z"]);
        let kw: Vec<&str> = toks
            .iter()
            .filter(|t| t.kind == Kind::Keyword)
            .map(|t| t.word.as_str())
            .collect();
        assert_eq!(kw, vec!["if", "then", "fi"]);
        assert_eq!(words("if x; then jq .; fi\n", Kind::Keyword), Vec::<String>::new());
    }
}
