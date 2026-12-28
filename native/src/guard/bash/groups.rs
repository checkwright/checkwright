// spec: guard-kit/SPEC.md §The reader and its views — the ungrouped readings: the marks of each group the
// comment walk passes dropped, so a grouped command stands where a plain one does
use super::covers::{Covers, Opener};
use super::{arithmetic_len, blank, plain, run_len, At, CommentWalk, Open};
use crate::guard::reader::Ungrouped;
use crate::guard::text::{spliced, Cut};
use std::ops::Range;

// spec: guard-kit/SPEC.md §The reader and its views — the words a command follows
const LEADS: &[&[u8]] = &[b"if", b"while", b"until", b"elif", b"!", b"time", b"do", b"then", b"else"];

// spec: guard-kit/SPEC.md §The reader and its views — the words whose own grammar the reading does not hold
const UNREAD: &[&[u8]] = &[b"function"];

// spec: guard-kit/SPEC.md §The reader and its views — the words that open and end a compound command
fn compound(word: &[u8]) -> Option<(Opener, bool)> {
    Some(match word {
        b"if" => (Opener::If, true),
        b"while" | b"until" | b"for" | b"select" => (Opener::Loop, true),
        b"fi" => (Opener::If, false),
        b"done" => (Opener::Loop, false),
        _ => return None,
    })
}

// spec: guard-kit/SPEC.md §The reader and its views — one open group: how deep the walk stood at it, whether
// a `{` opened it, whether its marks go, whether it holds more than one command, and the end of a pipe into it
struct Group {
    depth: usize,
    brace: bool,
    dropped: bool,
    begun: bool,
    split: bool,
    many: bool,
    piped: Option<usize>,
}

struct GroupWalk<'a> {
    walk: CommentWalk<'a>,
    lead: bool,
    body: bool,
    closed: Option<bool>,
    groups: Vec<Group>,
    sep: Option<Range<usize>>,
    cuts: Vec<Cut>,
    shared: Vec<Cut>,
    piped: Option<usize>,
    timed: bool,
    marks: usize,
    covers: Covers,
    inner: Option<usize>,
}

// spec: guard-kit/SPEC.md §The reader and its views — the readings of a command with its groups' marks
// dropped: one, or a second with what covers several commands given to none of them; empty where it
// holds no group, or where the walk is not certain of one
pub fn ungrouped(cmd: &str) -> Ungrouped {
    if !cmd.contains(['(', '{']) {
        return Ungrouped::default();
    }
    let mut w = GroupWalk {
        walk: CommentWalk::over(cmd),
        lead: true,
        body: false,
        closed: None,
        groups: Vec::new(),
        sep: None,
        cuts: Vec::new(),
        shared: Vec::new(),
        piped: None,
        timed: false,
        marks: 0,
        covers: Covers::new(),
        inner: None,
    };
    while w.walk.at < cmd.len() {
        if w.step().is_none() {
            return Ungrouped::default();
        }
    }
    let ended = w.groups.is_empty() && w.walk.open.is_empty() && w.walk.heredocs.is_empty() && w.walk.found.is_empty();
    if !ended || w.marks == 0 {
        return Ungrouped::default();
    }
    let covered = w.covers.covered(cmd, |r| respelled(cmd, r.clone(), within(&w.cuts, &r)));
    let mut whole = vec![respelled(cmd, 0..cmd.len(), &w.cuts)];
    if !w.shared.is_empty() {
        w.cuts.append(&mut w.shared);
        w.cuts.sort_by_key(|(r, _)| (r.start, r.end));
        whole.push(respelled(cmd, 0..cmd.len(), &w.cuts));
    }
    Ungrouped { whole, covered }
}

// spec: guard-kit/SPEC.md §The reader and its views — the text with each cut made, and no blank at either end
fn respelled(cmd: &str, range: Range<usize>, cuts: &[Cut]) -> String {
    let out = spliced(cmd, range, cuts);
    let blanks = [' ', '\t', '\n'];
    let mut text = out.trim_start_matches(blanks);
    while let Some(rest) = text.strip_suffix("\\\n").or_else(|| text.strip_suffix(blanks).filter(|t| !t.ends_with('\\'))) {
        text = rest;
    }
    text.to_string()
}

// spec: guard-kit/SPEC.md §The reader and its views — the cuts inside a part of the text, none that only parts it
// from its neighbour
fn within<'a>(cuts: &'a [Cut], range: &Range<usize>) -> &'a [Cut] {
    let from = cuts.partition_point(|(r, _)| r.start < range.start || r.end <= range.start);
    let to = cuts.partition_point(|(r, _)| r.end < range.end || r.end == range.end && r.start < r.end);
    &cuts[from..to.max(from)]
}

impl GroupWalk<'_> {
    // spec: guard-kit/SPEC.md §The reader and its views — a step, with the substitution it opens or ends and the
    // `case` it ends told to what the redirects cover
    fn step(&mut self) -> Option<()> {
        let (i, depth) = (self.walk.at, self.walk.open.len());
        let top = self.walk.open.last().copied();
        self.construct()?;
        let now = self.walk.open.len();
        if self.inner.is_none() && now > depth && self.walk.open.last() == Some(&Open::Substitution) {
            self.inner = Some(depth);
        }
        self.inner = self.inner.filter(|&d| now > d);
        self.covers.quiet = self.inner.is_some();
        if now < depth && matches!(top, Some(Open::Pattern | Open::Body)) {
            self.covers.closes(i, Opener::Case, true);
        }
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — one construct of the comment walk, with what it
    // does to the groups; `None` where the walk is not certain of it
    fn construct(&mut self) -> Option<()> {
        let (b, i) = (self.walk.b, self.walk.at);
        let rest = &b[i..];
        let top = self.walk.open.last().copied();
        if matches!(top, Some(Open::Test | Open::Array | Open::Pattern)) {
            let depth = self.walk.open.len();
            self.walk.step()?;
            self.lead = top == Some(Open::Pattern) && self.walk.open.len() == depth && self.walk.open.last() == Some(&Open::Body);
            return Some(());
        }
        match rest[0] {
            b' ' | b'\t' => self.walk.step(),
            _ if rest.starts_with(b"\\\n") && matches!(self.walk.word, At::Lead | At::Start) => {
                self.walk.at += 2;
                Some(())
            }
            _ if rest.starts_with(b"\\\n") => self.walk.step(),
            b'\n' | b';' | b'&' | b'|' if !rest.starts_with(b"&>") => self.separated(i),
            b'&' | b'<' | b'>' => self.redirected(i),
            b')' => self.closing(i, top),
            b'(' if self.walk.word == At::Mid => {
                self.walk.step()?;
                if self.walk.word == At::Unknown {
                    (self.lead, self.body) = (true, true);
                }
                Some(())
            }
            _ if self.walk.word == At::Mid => self.passed(),
            b'(' => self.parenthesis(i),
            _ => self.word(i),
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a step of the comment walk inside a word, a
    // substitution it opens reading as commands of its own
    fn passed(&mut self) -> Option<()> {
        let depth = self.walk.open.len();
        self.walk.step()?;
        self.lead = self.walk.open.len() > depth && self.walk.open.last() == Some(&Open::Substitution);
        Some(())
    }

    fn separated(&mut self, i: usize) -> Option<()> {
        let droppable = matches!(self.walk.b[i], b'\n' | b';');
        self.walk.step()?;
        let end = self.walk.at;
        let gap = |r: &Range<usize>| self.walk.b[r.end..i].iter().all(|c| blank(Some(c)));
        self.sep = match self.sep.take().filter(gap) {
            _ if !droppable || end > i + 1 => None,
            Some(r) => Some(r.start..end),
            None => Some(i..end),
        };
        if let Some(g) = self.groups.last_mut() {
            g.split |= g.begun && self.walk.b[i] != b'|' || self.walk.b[i..end] == *b"||";
        }
        let op = &self.walk.b[i..end];
        let pipe = matches!(op, b"|" | b"|&");
        if self.closed.take() == Some(true) && (pipe || op == b"&") {
            self.shared.push(if pipe { (i..i, "; : ") } else { (i..end, ";") });
        }
        if self.walk.b[i] == b'\n' {
            self.covers.separated(i, b"\n");
            self.covers.bodies(&self.walk.bodies);
        } else {
            self.covers.separated(i, op);
        }
        self.piped = if pipe { Some(end) } else { self.piped.filter(|_| op == b"\n") };
        self.lead = true;
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a redirect, noted where it stands behind a group of
    // more than one command
    fn redirected(&mut self, i: usize) -> Option<()> {
        if self.closed.take() == Some(true) {
            self.shared.push((i..i, "; "));
        }
        if self.lead {
            self.covers.starts(i);
        }
        self.covers.redirect(self.walk.b, i);
        self.begins();
        self.passed()
    }

    fn begins(&mut self) {
        (self.sep, self.piped, self.timed) = (None, None, false);
        if let Some(g) = self.groups.last_mut() {
            g.many |= g.split;
            g.begun = true;
        }
    }

    fn opening(&mut self, i: usize, brace: bool) {
        let dropped = !std::mem::take(&mut self.body) && !self.walk.open.contains(&Open::Substitution);
        let piped = self.piped.take();
        self.covers.opens(i, if dropped { Opener::Dropped } else { Opener::Kept });
        self.begins();
        if dropped {
            let gap = self.walk.b[i + 1..].iter().take_while(|&c| blank(Some(c))).count();
            self.cuts.push((i..i + 1 + gap, ""));
            self.marks += 1;
        }
        if !brace {
            self.walk.open.push(Open::Subshell);
        }
        self.groups.push(Group { depth: self.walk.open.len(), brace, dropped, begun: false, split: false, many: false, piped });
        (self.walk.at, self.walk.word, self.lead) = (i + 1, At::Lead, true);
    }

    fn closing(&mut self, i: usize, top: Option<Open>) -> Option<()> {
        if top == Some(Open::Subshell) {
            self.closes(i, false)?;
            return self.walk.step();
        }
        self.walk.step()?;
        if self.groups.last().is_some_and(|g| g.depth > self.walk.open.len()) {
            return None;
        }
        (self.lead, self.closed, self.sep) = (false, None, None);
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — where the blanks ahead of a closing mark begin, an
    // escaped one and an earlier cut kept
    fn gap_before(&self, i: usize) -> usize {
        let from = i - self.walk.b[..i].iter().rev().take_while(|&c| blank(Some(c))).count();
        let from = if from > 0 && self.walk.b[from - 1] == b'\\' { i } else { from };
        from.max(self.cuts.last().map_or(0, |(r, _)| r.end))
    }

    fn closes(&mut self, i: usize, brace: bool) -> Option<()> {
        let g = self.groups.pop().filter(|g| g.brace == brace && g.depth == self.walk.open.len())?;
        self.covers.closes(i, if g.dropped { Opener::Dropped } else { Opener::Kept }, g.many);
        if g.dropped {
            let from = match self.sep.take() {
                Some(r) => r.start,
                None => self.gap_before(i),
            };
            self.cuts.push((from..i + 1, ""));
            if let Some(at) = g.piped.filter(|_| g.many) {
                self.shared.push((at..at, " : ; "));
            }
        }
        if let Some(outer) = self.groups.last_mut() {
            outer.many |= g.many;
        }
        (self.lead, self.sep) = (false, None);
        self.closed = Some(g.many && g.dropped);
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `(` that opens a word: an arithmetic command, a
    // function's `()`, or a group; two in a row open two groups where the inner one ends on its own
    fn parenthesis(&mut self, i: usize) -> Option<()> {
        let rest = &self.walk.b[i..];
        if rest.get(1) == Some(&b'(') {
            if arithmetic_len(rest).is_some() {
                if self.lead {
                    self.covers.starts(i);
                }
                self.begins();
                self.walk.step()?;
                (self.lead, self.closed) = (false, Some(false));
                return Some(());
            }
            let end = 2 + run_len(&rest[2..], b" \t|&;<>")?;
            if rest.get(end) != Some(&b')') || matches!(rest.get(end + 1), None | Some(b')')) {
                return None;
            }
        }
        if !self.lead {
            let gap = rest[1..].iter().take_while(|&c| blank(Some(c))).count();
            if self.closed.is_some() || rest.get(1 + gap) != Some(&b')') {
                return None;
            }
            (self.walk.at, self.walk.word, self.lead, self.body) = (i + gap + 2, At::Start, true, true);
            return Some(());
        }
        if !self.walk.heredocs.is_empty() {
            return None;
        }
        self.opening(i, false);
        Some(())
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a word begun outside a parenthesis: behind a group
    // it is the shell's own word, parted from the group's last command
    fn word(&mut self, i: usize) -> Option<()> {
        let rest = &self.walk.b[i..];
        let len = rest.iter().take_while(|&&c| plain(c)).count();
        let (word, next) = (&rest[..len], rest.get(len));
        let ends = next.map_or(true, |c| b" \t\n".contains(c));
        if self.closed.is_some() {
            let descriptor = word.iter().all(u8::is_ascii_digit) || word.starts_with(b"{");
            if len > 0 && descriptor && matches!(next, Some(b'<' | b'>')) {
                if self.closed.take() == Some(true) {
                    self.shared.push((i..i, "; "));
                }
                (self.walk.at, self.walk.word) = (i + len, At::Mid);
                return Some(());
            }
            if word != b"}" {
                self.covers.parted(i);
                self.cuts.push((i..i, "; "));
            }
            (self.closed, self.lead) = (None, true);
        }
        if !self.lead {
            return self.passed();
        }
        if word == b"}" && next.map_or(true, |c| b" \t\n;&|)<>".contains(c)) {
            self.closes(i, true)?;
            (self.walk.at, self.walk.word) = (i + 1, At::Start);
            return Some(());
        }
        if word == b"{" && ends {
            self.opening(i, true);
            return Some(());
        }
        if UNREAD.contains(&word) {
            return None;
        }
        let own = compound(word).filter(|_| next.map_or(true, |c| b" \t\n;&|()<>".contains(c)));
        match own {
            Some((opener, true)) => self.covers.opens(i, opener),
            Some((opener, false)) => self.covers.closes(i, opener, true),
            None if word == b"case" => self.covers.opens(i, Opener::Case),
            None if self.walk.open.last() == Some(&Open::Body) && word == b"esac" || LEADS.contains(&word) => {}
            None => {
                self.covers.starts(i);
            }
        }
        let option = self.timed && matches!(word, b"-p" | b"--") && ends;
        self.begins();
        self.body = false;
        if option || LEADS.contains(&word) && (ends || next == Some(&b'(')) {
            self.timed = option || word == b"time";
            (self.walk.at, self.walk.word) = (i + len, At::Lead);
            return Some(());
        }
        self.passed()
    }
}

#[cfg(test)]
mod tests {
    use super::ungrouped;

    // spec: guard-kit/SPEC.md §The reader and its views — each mark goes wherever a command begins, the
    // separator ahead of a closing one with it
    #[test]
    fn a_groups_marks_are_dropped_where_a_command_begins() {
        for (cmd, flat) in [
            ("(rm x)", "rm x"),
            ("( rm x )", "rm x"),
            ("(rm x; ls)", "rm x; ls"),
            ("(ls; rm x;)", "ls; rm x"),
            ("(\n  rm x\n)", "rm x"),
            ("( ( rm x ) )", "rm x"),
            ("((rm x); ls)", "rm x; ls"),
            ("((rm \"a b\") ; ls)", "rm \"a b\" ; ls"),
            ("{ rm x; }", "rm x"),
            ("{\nrm x\n}", "rm x"),
            ("{ rm x & }", "rm x &"),
            ("( { rm x; } )", "rm x"),
            ("{ (rm x) }", "rm x"),
            ("ls&&(rm x)", "ls&&rm x"),
            ("ls; (rm x); wc", "ls; rm x; wc"),
            ("ls | (rm x)|wc", "ls | rm x|wc"),
            ("ls || { rm x; }", "ls || rm x"),
            ("(rm x) &", "rm x &"),
            ("! (rm x)", "! rm x"),
            ("!(rm x)", "! rm x"),
            ("time (rm x)", "time rm x"),
            ("time -p (rm x)", "time -p rm x"),
            ("time -p -- { rm x; }", "time -p -- rm x"),
            ("if (rm x); then (ls); else (wc); fi", "if rm x; then ls; else wc; fi"),
            ("if (rm x) then (ls) fi", "if rm x ; then ls ; fi"),
            ("if(rm x)then(ls)fi", "if rm x ; then ls ; fi"),
            ("while ! (ls)\ndo (rm x)\ndone", "while ! ls\ndo rm x\ndone"),
            ("for x in a; do (rm x); done", "for x in a; do rm x; done"),
            ("for ((i=0; i < 3; i++)) do (rm x); done", "for ((i=0; i < 3; i++)) ; do rm x; done"),
            ("(echo 2)>f", "echo 2 >f"),
            ("(ls) 2>&1 | wc", "ls 2>&1 | wc"),
            ("(cat <<E\n(a\nE\n)", "cat <<E\n(a\nE"),
            ("cat <<E | wc\n(a)\nE\n(rm x)", "cat <<E | wc\n(a)\nE\nrm x"),
            ("(rm x\\ ); ls", "rm x\\ ; ls"),
            ("(case a in a) rm x;; esac)", "case a in a) rm x;; esac"),
            ("case a in (a) (rm x);; b) { ls; };; esac", "case a in (a) rm x;; b) ls;; esac"),
            ("(ls \\\n  -l)", "ls \\\n  -l"),
            ("(\\\nrm x)", "\\\nrm x"),
            ("(rm x \\\n)", "rm x"),
            ("(rm x\\ )", "rm x\\ "),
            ("ls;\\\n(rm x) \\\n&& wc", "ls;\\\nrm x \\\n&& wc"),
        ] {
            assert_eq!(ungrouped(cmd).whole, [flat], "{:?}", cmd);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a redirect, a pipe or an `&` over a group of several
    // commands is read both as one command's and as no command's
    #[test]
    fn what_covers_several_commands_gives_two_readings() {
        for (cmd, last, none) in [
            ("(make; echo a) > f", "make; echo a > f", "make; echo a ; > f"),
            ("{ make; echo a; } >f 2>&1", "make; echo a >f 2>&1", "make; echo a ; >f 2>&1"),
            ("(make && echo a) 2>f | wc", "make && echo a 2>f | wc", "make && echo a ; 2>f | wc"),
            ("(read x\ncat) < f", "read x\ncat < f", "read x\ncat ; < f"),
            ("( (make; ls) ) &> f", "make; ls &> f", "make; ls ; &> f"),
            ("(make & ls) {n}> f", "make & ls {n}> f", "make & ls ; {n}> f"),
            ("(make; ls) | wc", "make; ls | wc", "make; ls ; : | wc"),
            ("{ make; ls; }|& wc", "make; ls|& wc", "make; ls; : |& wc"),
            ("(make; ls) & wc", "make; ls & wc", "make; ls ; wc"),
            ("(make && ls)&", "make && ls&", "make && ls;"),
            ("ls | (read x; wc)", "ls | read x; wc", "ls | : ;  read x; wc"),
            ("ls |\n( (read x; wc) )", "ls |\nread x; wc", "ls | : ; \nread x; wc"),
            ("(a; b) | (c; d) | e", "a; b | c; d | e", "a; b ; : | : ;  c; d ; : | e"),
        ] {
            assert_eq!(ungrouped(cmd).whole, [last, none], "{:?}", cmd);
        }
        for one in [
            "(ls) > f",
            "(ls | wc) > f",
            "(ls;) > f",
            "(ls > f; wc)",
            "(ls) | wc",
            "(ls) & wc",
            "(make; ls) || wc",
            "(make; ls) && wc",
            "(make; ls); wc | sort",
            "ls | (wc)",
            "ls | wc; (make; ls)",
        ] {
            assert_eq!(ungrouped(one).whole.len(), 1, "{:?}", one);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a redirect behind a group is given to each pipeline in it
    // whose stream nothing nearer sets, a heredoc's body with it and the redirect on the opener's line
    #[test]
    fn a_groups_redirect_is_given_to_each_command_in_it() {
        let mut wrong = Vec::new();
        for (cmd, each) in [
            ("(echo x; make) > f", &[("echo x", "echo x > f"), ("make", "make > f")][..]),
            ("{ echo x; make; } >f 2>g", &[("echo x", "echo x >f 2>g"), ("make", "make >f 2>g")]),
            ("(a | b; c) < f", &[("a | b", "a < f | b"), ("c", "c < f")]),
            ("(a | b; c) > f", &[("a | b", "a | b > f"), ("c", "c > f")]),
            ("(a > g; b) > f", &[("b", "b > f")]),
            ("(a 2> g; b) > f", &[("a 2> g", "a 2> g > f"), ("b", "b > f")]),
            ("(a; (b; c) > g) > f", &[("a", "a > f"), ("b", "b > g"), ("c", "c > g")]),
            ("(a; (b; c) < g) > f", &[("a", "a > f"), ("b", "b < g > f"), ("c", "c < g > f")]),
            ("(a; b) > f | wc", &[("a", "a > f"), ("b", "b > f")]),
            ("(a; b) > f; wc > g", &[("a", "a > f"), ("b", "b > f")]),
            ("(a; cat <<E\nx\nE\n) > f", &[("a", "a > f"), ("cat <<E\nx\nE", "cat <<E > f\nx\nE")]),
            ("(cat <<E\nx\nE\n) > f", &[("cat <<E\nx\nE", "cat <<E > f\nx\nE")]),
            ("(a; cat) <<E\nx\nE", &[("a", "a <<E\nx\nE"), ("cat", "cat <<E\nx\nE")]),
            ("(if a; then b; fi; c) > f", &[("a", "a > f"), ("b", "b > f"), ("c", "c > f")]),
            ("(for x in a; do b; done) > f", &[("b", "b > f")]),
        ] {
            let got = ungrouped(cmd).covered;
            let got: Vec<(&str, &str)> = got.iter().map(|c| (c.bare.as_str(), c.with.as_str())).collect();
            if got != each {
                wrong.push(format!("{cmd:?} -> {got:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        for cmd in ["(a; b)", "(a) > f", "(a; b) | wc > f", "(a > f; b)", "f() { a; b; } > f", "(a; b) && c > f", "echo $( (a; b) > f)"] {
            assert!(ungrouped(cmd).covered.is_empty(), "{:?} -> {:?}", cmd, ungrouped(cmd).covered);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a parenthesis or a brace that opens no group is no
    // mark, and a call the walk is not certain of has no reading
    #[test]
    fn what_is_no_group_keeps_its_marks() {
        for cmd in [
            "ls",
            "echo '(rm x)'",
            "echo \"(rm x)\" \\(a\\)",
            "echo $(rm x)",
            "echo $( (rm x) )",
            "echo \"$(rm x)\"",
            "diff <(ls a) <(ls b)",
            "echo $((1 + 2)) ${x}",
            "((1 + 2)) && ls",
            "((rm x))",
            "a=(rm x); ls",
            "f() { rm x; }; f",
            "f () { rm x; }",
            "f()\n{\nrm x\n}",
            "f() (rm x)",
            "case a in a) rm x;; esac",
            "case a in (a) rm x;; esac",
            "[[ ( -f x ) ]]",
            "echo {a,b} { }",
            "find . -exec ls {} +",
            "cat <<E\n(rm x)\nE",
            "function f { (rm x); }",
            "coproc (rm x)",
            "echo (rm x)",
            "make -p (rm x)",
            "time make -p (rm x)",
            "(rm x",
            "{ rm x; )",
            "rm x)",
            "(ls) (rm x)",
            "cat <<E | (wc)\na\nE",
            "(rm x) # it's",
            "ls @(a|b); (rm x)",
        ] {
            assert!(ungrouped(cmd).whole.is_empty(), "{:?} -> {:?}", cmd, ungrouped(cmd).whole);
        }
        assert_eq!(ungrouped("f() { (rm x); ls; }").whole, ["f() { rm x; ls; }"]);
        assert_eq!(ungrouped("a=(1 2); (ls $((1 + 2)))").whole, ["a=(1 2); ls $((1 + 2))"]);
    }
}
