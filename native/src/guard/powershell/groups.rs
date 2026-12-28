// spec: guard-kit/SPEC.md §The reader and its views — the PowerShell reader's ungrouped readings: the marks of
// each group and each statement block the walk passes dropped, so a command inside stands where a plain one does
use super::{comment_end, dq_end, here_string, sq_end};
use crate::guard::reader::Ungrouped;
use crate::guard::text::{spliced, Cut};

// spec: guard-kit/SPEC.md §The reader and its views — the statement words a parenthesis follows, and the ones a
// block follows
const HEADED: &[&str] = &["if", "elseif", "while", "until", "switch", "for", "foreach"];
const BLOCKED: &[&str] = &["else", "try", "finally", "do", "catch", "trap", "begin", "process", "end", "clean", "dynamicparam"];

// spec: guard-kit/SPEC.md §The reader and its views — the words whose block defines a command, and the ones whose
// own grammar the reading does not hold
const DEFINES: &[&str] = &["function", "filter"];
const UNREAD: &[&str] = &["workflow", "configuration", "class", "enum", "data", "parallel", "sequence", "inlinescript"];

// spec: guard-kit/SPEC.md §The reader and its views — the words that hand on the value of the pipeline behind them
const RETURNS: &[&str] = &["return", "throw", "exit"];

// spec: guard-kit/SPEC.md §The reader and its views — the commands that run a script block given them as an argument
const RUNS: &[&str] = &["foreach-object", "foreach", "%", "where-object", "where", "?", "measure-command"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Kept,
    Parameters,
    Group,
    Condition { block: bool, arms: bool },
    Block,
    Loop,
    Body,
    Arms,
}

// spec: guard-kit/SPEC.md §The reader and its views — one open bracket: the cut that dropped it, how many commands
// begin inside, and what the walk stood at outside
struct Frame {
    close: u8,
    kind: Kind,
    cut: Option<usize>,
    commands: usize,
    piped: bool,
    runs: bool,
    more: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Want {
    Nothing,
    Head { block: bool, arms: bool },
    Block { kind: Kind, from: usize },
    Body,
}

struct Walk<'a> {
    b: &'a [u8],
    at: usize,
    lead: bool,
    piped: bool,
    runs: bool,
    looped: bool,
    // spec: guard-kit/SPEC.md §The reader and its views — whether the command ran a block ahead of this one, whether
    // the statement is one an `=` may assign to, and the byte right behind the last mark read
    more: bool,
    value: bool,
    fresh: usize,
    want: Want,
    from: usize,
    sep: Option<usize>,
    many: Option<usize>,
    open: Vec<Frame>,
    commands: usize,
    cuts: Vec<Cut>,
    shared: Vec<Cut>,
}

pub(super) fn ungrouped(cmd: &str) -> Ungrouped {
    if !cmd.contains(['(', '{']) {
        return Ungrouped::default();
    }
    let mut w = Walk {
        b: cmd.as_bytes(),
        at: 0,
        lead: true,
        piped: false,
        runs: false,
        looped: false,
        more: false,
        value: false,
        fresh: 0,
        want: Want::Nothing,
        from: 0,
        sep: None,
        many: None,
        open: Vec::new(),
        commands: 0,
        cuts: Vec::new(),
        shared: Vec::new(),
    };
    while w.at < cmd.len() {
        if w.step().is_none() {
            return Ungrouped::default();
        }
    }
    if !w.open.is_empty() || w.want != Want::Nothing || w.cuts.iter().all(|(r, put)| r.is_empty() && put.is_empty()) {
        return Ungrouped::default();
    }
    let read = |cuts: &[Cut]| spliced(cmd, 0..cmd.len(), cuts).trim_matches([' ', '\t', '\r', '\n']).to_string();
    let mut whole = vec![read(&w.cuts)];
    if !w.shared.is_empty() {
        w.cuts.append(&mut w.shared);
        w.cuts.sort_by_key(|(r, _)| (r.start, r.end));
        whole.push(read(&w.cuts));
    }
    Ungrouped { whole, covered: Vec::new() }
}

fn blank(c: Option<&u8>) -> bool {
    matches!(c, Some(b' ' | b'\t' | b'\r'))
}

fn blanks(b: &[u8]) -> usize {
    b.iter().take_while(|&c| blank(Some(c))).count()
}

// spec: guard-kit/SPEC.md §The reader and its views — the first byte at or after `i` that is no blank, no block
// comment and no line a backtick joins
fn past_blanks(b: &[u8], mut i: usize) -> usize {
    loop {
        i += blanks(&b[i..]);
        i = match &b[i..] {
            [b'<', b'#', ..] => match comment_end(b, i) {
                Some(end) => end,
                None => return i,
            },
            [b'`'] => i + 1,
            [b'`', b'\n', ..] => i + 2,
            [b'`', b'\r', b'\n', ..] => i + 3,
            _ => return i,
        };
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — whether an invoked script block opens at `i`
fn invokes(b: &[u8], i: usize) -> bool {
    matches!(b.get(i), Some(b'&' | b'.')) && b.get(i + 1 + blanks(&b[i + 1..])) == Some(&b'{')
}

// spec: guard-kit/SPEC.md §The reader and its views — the word at `i` in lower case, and the byte it ends at
fn word_at(b: &[u8], i: usize) -> (String, usize) {
    let end = i + b[i..].iter().take_while(|&&c| !b" \t\r\n;|&(){}<>'\"`,".contains(&c)).count();
    (String::from_utf8_lossy(&b[i..end]).to_ascii_lowercase(), end)
}

// spec: guard-kit/SPEC.md §The reader and its views — a typographic quote, which PowerShell reads as a plain one
// and this reader as text
fn typographic(b: &[u8]) -> bool {
    matches!(b, [0xe2, 0x80, 0x98..=0x9e, ..])
}

impl Walk<'_> {
    // spec: guard-kit/SPEC.md §The reader and its views — one token; `None` where the walk is not certain of it
    fn step(&mut self) -> Option<()> {
        let (b, i) = (self.b, self.at);
        let c = b[i];
        if let Some(end) = comment_end(b, i) {
            self.at = end;
            return Some(());
        }
        if c == b'#' && i > 0 && i == self.fresh {
            self.at += b[i..].iter().take_while(|&&c| c != b'\n').count();
            return Some(());
        }
        if typographic(&b[i..]) || c == b'#' && i > 0 && b"{}),&=".contains(&b[i - 1]) {
            return None;
        }
        if blank(Some(&c)) {
            self.at += 1;
            return Some(());
        }
        if b[i..].starts_with(b"`\n") || b[i..].starts_with(b"`\r\n") {
            self.at += if b[i + 1] == b'\n' { 2 } else { 3 };
            return Some(());
        }
        let kept = matches!(self.open.last(), Some(f) if matches!(f.kind, Kind::Kept | Kind::Parameters));
        if kept {
            return self.inside(c);
        }
        if self.want != Want::Nothing {
            return self.wanted(c);
        }
        if matches!(self.open.last(), Some(f) if f.kind == Kind::Arms) {
            return self.arm(c);
        }
        match c {
            b'\n' | b';' | b'|' => self.separated(i),
            b'&' if !self.lead => self.separated(i),
            b')' | b'}' => self.closes(c),
            b'>' => self.redirected(i),
            b'=' if self.value && !self.lead => self.assigned(i),
            _ if self.lead => self.begins(i),
            _ => self.inside(c),
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a token that begins no command: a quoted span or a
    // here-string whole, and a bracket, whose text is kept up to its match
    fn inside(&mut self, c: u8) -> Option<()> {
        let (b, i) = (self.b, self.at);
        self.at = match c {
            b'`' => i + 2,
            b'\'' => sq_end(b, i)?,
            b'"' => dq_end(b, i)?,
            b'@' if matches!(b.get(i + 1), Some(b'\'' | b'"')) => here_string(b, i)?.0,
            b'{' if self.runs && i > 0 && !b"$@`".contains(&b[i - 1]) && self.top_reads() => {
                self.cut(i, 1, "; ");
                self.push(b'}', Kind::Block, Some(self.cuts.len() - 1));
                return Some(());
            }
            b'(' => return self.keeps(b')'),
            b'{' => return self.keeps(b'}'),
            b')' | b'}' => return self.closes(c),
            b'-' if b[i..].starts_with(b"--%") => return None,
            _ => {
                if let Some(at) = self.many.take().filter(|_| (b'1'..=b'6').contains(&c) || c == b'*') {
                    if b.get(i + 1) == Some(&b'>') {
                        self.shared.push((at..at, "; "));
                    }
                }
                i + 1
            }
        };
        Some(())
    }

    fn top_reads(&self) -> bool {
        !matches!(self.open.last(), Some(f) if matches!(f.kind, Kind::Kept | Kind::Parameters))
    }

    // spec: guard-kit/SPEC.md §The reader and its views — an assignment's `=`: a script block invoked behind it, or a
    // statement whose output it takes, begins as a statement does, and a value is left as the text it is
    fn assigned(&mut self, i: usize) -> Option<()> {
        let b = self.b;
        let from = past_blanks(b, i + 1);
        let named = b.get(from).is_some_and(u8::is_ascii_alphabetic);
        let (word, end) = if named { word_at(b, from) } else { (String::new(), from) };
        let next = b[end..].iter().find(|c| !b" \t\r\n".contains(c)).copied();
        let headed = next == Some(b'(') && HEADED.contains(&word.as_str());
        let blocked = next == Some(b'{') && matches!(word.as_str(), "try" | "do");
        self.value = matches!(b.get(from), Some(b'$' | b'['));
        self.at = i + 1;
        if invokes(b, from) || headed || blocked || word == "switch" && next == Some(b'-') {
            self.leads(from);
        }
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a statement of its own begins at `i`, inside another's text
    fn leads(&mut self, i: usize) {
        self.cuts.push((i..i, "; "));
        (self.at, self.lead) = (i, true);
    }

    fn keeps(&mut self, close: u8) -> Option<()> {
        self.push(close, Kind::Kept, None);
        self.at += 1;
        Some(())
    }

    fn push(&mut self, close: u8, kind: Kind, cut: Option<usize>) {
        let reads = !matches!(kind, Kind::Kept | Kind::Parameters);
        let outer = Frame { close, kind, cut, commands: self.commands, piped: self.piped, runs: self.runs, more: self.more };
        self.open.push(outer);
        if reads {
            (self.lead, self.piped, self.runs, self.commands, self.sep, self.many) = (true, false, false, 0, None, None);
            (self.more, self.value) = (false, false);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a mark of `len` bytes at `i` dropped with the blanks behind it
    fn cut(&mut self, i: usize, len: usize, put: &'static str) {
        self.at = i + len + blanks(&self.b[i + len..]);
        self.cuts.push((i..self.at, put));
    }

    fn separated(&mut self, i: usize) -> Option<()> {
        let b = self.b;
        let pair = b[i..].starts_with(b"&&") || b[i..].starts_with(b"||");
        let pipe = b[i] == b'|' && !pair;
        let droppable = matches!(b[i], b'\n' | b';');
        self.at += 1 + usize::from(pair);
        if b[i] == b'\n' && self.piped {
            return Some(());
        }
        if let Some(at) = self.many.take().filter(|_| pipe) {
            self.shared.push((at..at, "; "));
        }
        self.sep = if droppable { self.sep.or(Some(i)) } else { None };
        (self.lead, self.piped, self.runs, self.more, self.value) = (true, pipe, false, false, false);
        Some(())
    }

    fn redirected(&mut self, i: usize) -> Option<()> {
        if let Some(at) = self.many.take() {
            self.shared.push((at..at, "; "));
        }
        (self.lead, self.sep) = (false, None);
        self.at += self.b[i..].iter().take_while(|&&c| c == b'>').count();
        self.at += usize::from(self.b.get(self.at) == Some(&b'&'));
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a statement or a pipe's next command begins: a group, an
    // invoked script block, a statement word or a plain command
    fn begins(&mut self, i: usize) -> Option<()> {
        let b = self.b;
        let behind_pipe = self.piped;
        (self.sep, self.many, self.more) = (None, None, false);
        self.value = !behind_pipe && matches!(b[i], b'$' | b'[');
        if b[i] == b'(' && !behind_pipe {
            self.cut(i, 1, "");
            self.push(b')', Kind::Group, Some(self.cuts.len() - 1));
            return Some(());
        }
        if invokes(b, i) {
            self.cut(i, 2 + blanks(&b[i + 1..]), "");
            self.push(b'}', Kind::Block, Some(self.cuts.len() - 1));
            return Some(());
        }
        let (word, end) = word_at(b, i);
        let end = b[i..end].iter().position(|&c| self.value && c == b'=').map_or(end, |k| i + k);
        let len = end - i;
        let next = b[i + len..].iter().find(|c| !b" \t\r\n".contains(c)).copied();
        let word = word.as_str();
        if !behind_pipe {
            if UNREAD.contains(&word) && next.is_some_and(|c| !b"=|;".contains(&c)) {
                return None;
            }
            if word == "param" && next == Some(b'(') {
                (self.at, self.lead) = (i + len + b[i + len..].iter().take_while(|&&c| c != b'(').count() + 1, false);
                self.push(b')', Kind::Parameters, None);
                return Some(());
            }
            if DEFINES.contains(&word) && len < b.len() - i {
                (self.at, self.want) = (i + len, Want::Body);
                return Some(());
            }
            let headed = HEADED.contains(&word) && (next == Some(b'(') || word == "switch" && next == Some(b'-'));
            if headed {
                let ends = word == "until" || word == "while" && std::mem::take(&mut self.looped);
                self.want = Want::Head { block: !ends, arms: word == "switch" };
                (self.from, self.at) = (i, i + len);
                return Some(());
            }
            if BLOCKED.contains(&word) && (next == Some(b'{') || matches!(word, "catch" | "trap") && next == Some(b'[')) {
                let kind = if word == "do" { Kind::Loop } else { Kind::Block };
                self.want = Want::Block { kind, from: i };
                self.at = i + len;
                return Some(());
            }
        }
        self.commands += usize::from(!behind_pipe);
        (self.lead, self.piped, self.looped) = (false, false, false);
        self.runs = RUNS.contains(&word);
        if len == 0 {
            return if b[i] == b'&' { self.at += 1; Some(()) } else { self.inside(b[i]) };
        }
        if word == "--%" {
            return None;
        }
        self.at = i + len;
        let from = past_blanks(b, self.at);
        if RETURNS.contains(&word) && !behind_pipe && (b.get(from) == Some(&b'(') || invokes(b, from)) {
            self.leads(from);
        }
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — what a statement word leaves the walk waiting for: its
    // parenthesis, its block, or a definition's body
    fn wanted(&mut self, c: u8) -> Option<()> {
        let i = self.at;
        match self.want {
            Want::Nothing => return None,
            Want::Head { block, arms } => {
                if c == b'\n' || arms && c != b'(' {
                    self.at += 1;
                    return Some(());
                }
                if c != b'(' {
                    return None;
                }
                self.cut_from(i);
                self.want = Want::Nothing;
                self.push(b')', Kind::Condition { block, arms }, None);
                self.loops_over();
            }
            Want::Block { kind, from } => {
                if c != b'{' {
                    let named = c == b'\n' || b"[],.*+_".contains(&c) || c.is_ascii_alphanumeric();
                    self.at += 1;
                    return named.then_some(());
                }
                let put = if self.b[from] == b')' { "; " } else { "" };
                self.at = i + 1 + blanks(&self.b[i + 1..]);
                self.cuts.push((from..self.at, put));
                self.want = Want::Nothing;
                self.push(b'}', kind, None);
            }
            Want::Body => match c {
                b'{' => {
                    self.want = Want::Nothing;
                    self.push(b'}', Kind::Body, None);
                    self.at += 1;
                }
                b'(' => return self.keeps(b')'),
                b';' | b'|' | b'&' | b')' | b'}' => return None,
                _ => self.at += 1,
            },
        }
        Some(())
    }

    fn cut_from(&mut self, i: usize) {
        self.at = i + 1 + blanks(&self.b[i + 1..]);
        self.cuts.push((self.from..self.at, ""));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `foreach` head's variable and its `in`, dropped with the
    // mark so the pipeline behind them stands alone
    fn loops_over(&mut self) {
        let b = self.b;
        if b.get(self.at) != Some(&b'$') {
            return;
        }
        let name = self.at + 1 + b[self.at + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
        let word = name + blanks(&b[name..]);
        if word > name && b[word..].len() > 2 && b[word..word + 2].eq_ignore_ascii_case(b"in") && blank(b.get(word + 2)) {
            let from = self.at;
            self.cut(from, word + 2 - from, "");
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `switch`'s next arm, its pattern dropped with the mark
    // that opens the arm's block; a pattern that is a script block is read as the block it is
    fn arm(&mut self, c: u8) -> Option<()> {
        let (b, i) = (self.b, self.at);
        if matches!(c, b'\n' | b';') {
            self.at += 1;
            return Some(());
        }
        if c == b'}' {
            return self.closes(c);
        }
        if c == b'{' {
            self.cut(i, 1, "");
            self.push(b'}', Kind::Block, None);
            return Some(());
        }
        while let Some(&c) = b.get(self.at).filter(|&&c| c != b'{') {
            self.at = match c {
                b'\'' => sq_end(b, self.at)?,
                b'"' => dq_end(b, self.at)?,
                b';' | b'|' | b'&' | b'(' | b')' | b'}' | b'#' | b'`' => return None,
                _ => self.at + 1,
            };
        }
        if self.at == i || self.at >= b.len() {
            return None;
        }
        self.at += 1 + blanks(&b[self.at + 1..]);
        self.cuts.push((i..self.at, ""));
        self.push(b'}', Kind::Block, None);
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — where the cut of a closing mark begins: at the separator
    // that alone stands ahead of it, else at its blanks
    fn closing_from(&mut self, i: usize) -> usize {
        let blanks = self.b[..i].iter().rev().take_while(|&c| blank(Some(c))).count();
        let from = self.sep.take().unwrap_or(i - blanks);
        let from = if from > 0 && self.b[from - 1] == b'`' { i } else { from };
        from.max(self.cuts.last().map_or(0, |(r, _)| r.end))
    }

    fn closes(&mut self, c: u8) -> Option<()> {
        let i = self.at;
        let inside = self.commands;
        let f = self.open.pop().filter(|f| f.close == c)?;
        self.at += 1;
        match f.kind {
            Kind::Kept => {
                self.lead = false;
                return Some(());
            }
            Kind::Parameters => {
                self.cuts.push((self.at..self.at, "; "));
                self.lead = true;
                return Some(());
            }
            _ => {}
        }
        let from = self.closing_from(i);
        self.fresh = self.at;
        self.commands = f.commands + inside;
        (self.piped, self.runs, self.sep) = (false, f.runs, None);
        let behind = &self.b[past_blanks(self.b, self.at)..];
        let glued = self.b.get(self.at) == Some(&b'#');
        let redirect = matches!(behind, [b'>', ..] | [b'1'..=b'6' | b'*', b'>', ..]);
        let ends = redirect || matches!(behind, [] | [b';' | b'|' | b'&' | b'\n' | b')' | b'}' | b'#', ..]);
        let several = inside > 1 || f.more;
        match f.kind {
            Kind::Group if !ends => {
                if let Some(cut) = f.cut.and_then(|k| self.cuts.get_mut(k)) {
                    *cut = (cut.0.start..cut.0.start, "");
                }
                self.lead = false;
                return Some(());
            }
            Kind::Condition { block: true, arms } => {
                self.want = Want::Block { kind: if arms { Kind::Arms } else { Kind::Block }, from: i };
                self.cuts.push((from..i, ""));
                return Some(());
            }
            Kind::Body => {
                self.lead = true;
                return Some(());
            }
            _ => {}
        }
        let argument = f.runs && f.kind == Kind::Block;
        self.cuts.push((from..self.at, if !ends { "; " } else if glued { " " } else { "" }));
        self.looped = f.kind == Kind::Loop;
        self.lead = !ends && !argument || f.kind == Kind::Loop;
        self.more = argument;
        if f.kind != Kind::Loop && several && ends {
            self.many = Some(self.at);
            if let Some(cut) = f.cut.and_then(|k| self.cuts.get(k)).filter(|_| f.piped && f.kind == Kind::Block) {
                self.shared.push((cut.0.end..cut.0.end, "; "));
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::ungrouped;

    // spec: guard-kit/SPEC.md §Testing — a reading compared by its words: a run of blanks is one, and none stands
    // ahead of a `;`
    fn read(cmd: &str) -> Vec<String> {
        let whole = ungrouped(cmd).whole;
        whole.iter().map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ").replace(" ;", ";")).collect()
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a group, an invoked script block, a statement's condition
    // and block, and a block a command runs, each read as the commands inside
    #[test]
    fn the_marks_of_each_group_and_each_run_block_are_dropped() {
        let rows = [
            ("(git stash)", "git stash"),
            ("( ( git stash ) )", "git stash"),
            ("(git stash;)", "git stash"),
            ("(\n  git stash\n)", "git stash"),
            ("ls; (git stash); wc", "ls; git stash; wc"),
            ("(git stash) | wc", "git stash | wc"),
            ("(git stash) > f", "git stash > f"),
            ("(git stash) 2> f", "git stash 2> f"),
            ("(git stash) && ls", "git stash && ls"),
            ("& { git stash }", "git stash"),
            ("&{git stash}", "git stash"),
            (". { git stash; ls }", "git stash; ls"),
            ("& { param($a) git stash }", "param($a); git stash"),
            ("& { (git stash) }", "git stash"),
            ("if (git stash) { ls }", "git stash; ls"),
            ("if (Test-Path a) { git stash }", "Test-Path a; git stash"),
            ("IF(ls){git stash}", "ls; git stash"),
            ("if ($a) { ls } elseif (git stash) { wc } else { git stash }", "$a; ls; git stash; wc; git stash"),
            ("if ($a)\n{\n  git stash\n}\nelse\n{\n  ls\n}", "$a; git stash ls"),
            ("try { git stash } catch { ls } finally { wc }", "git stash; ls; wc"),
            ("try { git stash } catch [IO.IOException], [X] { ls }", "git stash; ls"),
            ("while (git stash) { ls }", "git stash; ls"),
            ("do { git stash } while ($true)", "git stash; $true"),
            ("do { ls } until (git stash)", "ls; git stash"),
            ("foreach ($f in ls) { git stash }", "ls; git stash"),
            ("foreach ($f in $a) { rm $f }", "$a; rm $f"),
            ("for ($i = 0; $i -lt 3; $i++) { git stash }", "$i = 0; $i -lt 3; $i++; git stash"),
            ("switch ($x) { a { git stash } 'b c' { wc } default { ls } }", "$x; git stash; wc; ls"),
            ("ls | ForEach-Object { git stash }", "ls | ForEach-Object; git stash"),
            ("ls | % { rm $_ }", "ls | %; rm $_"),
            ("ls | %{ rm $_ }", "ls | %; rm $_"),
            ("ls | Where-Object { git stash }", "ls | Where-Object; git stash"),
            ("(echo ')'; git stash)", "echo ')'; git stash"),
            ("(echo \"$(ls)\"; git stash)", "echo \"$(ls)\"; git stash"),
            ("(git stash) # it's (", "git stash # it's ("),
            ("$h = @{ a = 1 }; (git stash)", "$h = @{ a = 1 }; git stash"),
            ("ls | % { ls } -End { git stash }", "ls | %; ls; -End; git stash"),
            ("ls | % { ls } { git stash }", "ls | %; ls;; git stash"),
            ("ls | % { ls }{ git stash }", "ls | %; ls;; git stash"),
            ("ls | % -Begin { } -Process { git stash }", "ls | % -Begin;; -Process; git stash"),
            ("ls | % -Process:{ git stash }", "ls | % -Process:; git stash"),
            ("ls | % { ls } <# c #> { git stash }", "ls | %; ls; <# c #>; git stash"),
            ("ls | % { ls } `\n -End { git stash }", "ls | %; ls; ` -End; git stash"),
            ("ls | % { ls } @{ a = 1 }", "ls | %; ls; @{ a = 1 }"),
            ("(git stash) <# why #>", "git stash <# why #>"),
            ("(git stash) <# why #> | sort", "git stash <# why #> | sort"),
            ("(git stash)#why", "git stash #why"),
            ("(git stash)<# a #>#b\nls", "git stash <# a #>#b ls"),
            ("& { git stash }#why", "git stash #why"),
            ("if (ls)#why\n{ git stash }", "ls; git stash"),
            ("$x = & { git stash }", "$x =; git stash"),
            ("$x=& { git stash }", "$x=; git stash"),
            ("$x += . { git stash }", "$x +=; git stash"),
            ("[int]$x = & { git stash }", "[int]$x =; git stash"),
            ("$x = $y = & { git stash }", "$x = $y =; git stash"),
            ("$x = <# c #> & { git stash }", "$x = <# c #>; git stash"),
            ("$x = if (ls) { git stash }", "$x =; ls; git stash"),
            ("$x = foreach ($i in ls) { git stash }", "$x =; ls; git stash"),
            ("$x = try { git stash } catch { ls }", "$x =; git stash; ls"),
            ("$x = switch -Regex (ls) { a { git stash } }", "$x =; ls; git stash"),
            ("return & { git stash }", "return; git stash"),
            ("return (git stash)", "return; git stash"),
            ("return (git stash).Count", "return; (git stash).Count"),
            ("throw & { git stash }", "throw; git stash"),
            ("switch (ls) { { $_ -gt 1 } { git stash } }", "ls; $_ -gt 1; git stash"),
            ("switch (ls) { a { wc } {$_}{ git stash } }", "ls; wc; $_; git stash"),
        ];
        let off: Vec<_> = rows.into_iter().filter(|(cmd, flat)| read(cmd) != [*flat]).map(|(cmd, flat)| (cmd, flat, read(cmd))).collect();
        assert!(off.is_empty(), "{off:#?}");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a redirect or a pipe over a block of several commands is
    // read both as one command's and as no command's
    #[test]
    fn what_covers_several_commands_gives_two_readings() {
        for (cmd, last, none) in [
            ("(ls; wc) > f", "ls; wc > f", "ls; wc; > f"),
            ("& { ls; wc } > f", "ls; wc > f", "ls; wc; > f"),
            ("& { ls; wc } 2> f", "ls; wc 2> f", "ls; wc; 2> f"),
            ("& { ls; wc } | sort", "ls; wc | sort", "ls; wc; | sort"),
            ("if (ls) { wc } > f", "ls; wc > f", "ls; wc > f"),
        ] {
            let got = read(cmd);
            assert_eq!(got.first().map(String::as_str), Some(last), "{:?}", cmd);
            assert_eq!(got.last().map(String::as_str), Some(none), "{:?}", cmd);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a bracket that groups no command run where it stands is no
    // mark, and a call the walk is not certain of has no reading
    #[test]
    fn what_runs_no_command_keeps_its_marks() {
        let rows = [
            "ls",
            "@{ a = 1 }",
            "$h = @{ a = (git stash); b = { git stash } }",
            "Set-X @{ a = (git stash) }",
            "$x = { git stash }",
            "$x = (git stash)",
            "$x = @(git stash)",
            "$x -eq 1",
            "$x = Start-Job { git stash }",
            "ls $x = & { git stash }",
            "return $x",
            "& <# c #> { git stash }",
            "{ git stash }",
            "Start-Job { git stash }",
            "function f { git stash }",
            "filter f { git stash }; ls",
            "echo '(git stash)'",
            "echo \"(git stash) { git stash }\"",
            "echo \"$(git stash)\"",
            "echo $(git stash)",
            "$(git stash)",
            "@(git stash)",
            "Write-Output (git stash)",
            "(git stash).Count",
            "(git stash) -join ','",
            "$a.Where({ $_ })",
            "${a b}",
            "echo {a,b}",
            "& $x",
            "& git stash",
            "echo a`(git stash`)",
            "echo @'\n(git stash)\n'@",
            "# (git stash)",
            "<# (git stash) #> ls",
            "(git stash",
            "& { git stash",
            "git stash)",
            "(git stash}",
            "if (git stash)",
            "(cmd --% git stash)",
            "(echo \u{2018}; git stash)",
        ];
        let off: Vec<_> = rows.into_iter().filter(|cmd| !read(cmd).is_empty()).map(|cmd| (cmd, read(cmd))).collect();
        assert!(off.is_empty(), "{off:#?}");
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a call twice as long takes no four times as long
    #[test]
    fn a_long_call_is_read_in_time_that_grows_with_its_length() {
        use crate::guard::engine::{decide, Cmd, Shell};
        use crate::guard::powershell::PowerShell;
        let _knobs = crate::knobenv::lock();
        let host = crate::guard::host::Host::load(false).expect("the guard's knobs load");
        type Shape = fn(usize) -> String;
        let shapes: [(&str, Shape); 18] = [
            ("nested groups", |n| "(".repeat(n) + "ls" + &")".repeat(n)),
            ("nested groups apart", |n| "( ".repeat(n) + "ls" + &" )".repeat(n)),
            ("nested blocks", |n| "& { ".repeat(n) + "ls" + &" }".repeat(n)),
            ("groups in a row", |n| "(ls); ".repeat(n) + "ls"),
            ("open groups", |n| "(".repeat(n) + "ls"),
            ("a statement chain", |n| "if (ls) { ls } ".repeat(n)),
            ("piped blocks", |n| "ls".to_string() + &" | % { ls; ls }".repeat(n)),
            ("a long word ahead of a group", |n| format!("(ls {})", "a".repeat(8 * n))),
            ("record writes", |n| "echo 'tree=/r' >> .tmp/a.run; ".repeat(n)),
            ("comments behind a group", |n| "(ls)".to_string() + &" <# a #>".repeat(n)),
            ("comments behind each group", |n| "(".repeat(n) + "ls" + &") <# a #> ".repeat(n)),
            ("a long comment behind a group", |n| format!("(ls)#{}", "a".repeat(8 * n))),
            ("joined lines behind a group", |n| "(ls)".to_string() + &" `\n".repeat(n)),
            ("an assignment chain", |n| "$a = ".repeat(n) + "& { ls }"),
            ("an assignment chain of one word", |n| "$a=".repeat(n) + "ls"),
            ("a long name assigned", |n| format!("${}=& {{ ls }}", "a".repeat(8 * n))),
            ("blocks in a row", |n| "ls | %".to_string() + &" { ls }".repeat(n)),
            ("script-block patterns", |n| format!("switch (ls) {{ {}}}", "{ $_ } { ls } ".repeat(n))),
        ];
        let took = |call: &str| {
            let cmd = Cmd::new(call);
            let once = || {
                let from = std::time::Instant::now();
                let _ = decide(&PowerShell, Shell::PowerShell, &host, &cmd, &mut Vec::new());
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
}
