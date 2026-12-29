// spec: guard-kit/SPEC.md §The reader and its views — the one tracker of where a command begins, which the
// skeleton's heredoc scan, the terminator scan and the word read all feed
use super::cond::{regex_len, Want};
use super::{ansi_c_close, closer, live_dollar, dq_span, heredoc_header, herestring_len, past_joins, PAIR};

use crate::guard::shape::{Form, Shape};

// spec: guard-kit/SPEC.md §The reader and its views — the tracker over a whole call: the spans where `<<` opens no
// heredoc (arithmetic, a `${…}`, an assignment's subscript, a test's regex or pattern group), each with the
// place outside it, a command substitution inside one starting from a place of its own
#[derive(Default)]
pub(super) struct Starts {
    open: Vec<(usize, Option<Place>)>,
    from: usize,
    place: Place,
    // spec: guard-kit/SPEC.md §The reader and its views — in a comment, the place the call stands at ahead of it
    ahead: Option<Place>,
    last: u8,
    read: usize,
    spent: bool,
}

// spec: guard-kit/SPEC.md §The reader and its views — what the byte just fed says of the words read so far
#[derive(Default)]
pub(super) struct Told {
    pub mark: Option<Mark>,
    pub piece: bool,
    pub assigns: bool,
    pub closed: bool,
}

// spec: guard-kit/SPEC.md §The reader and its views — a command begins at the byte, or all that stands ahead of it is
// the shell's own syntax and no command
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mark {
    Begins,
    Syntax,
}

// spec: guard-kit/SPEC.md §The reader and its views — the reads of the whole call that looking for closes may
// cost, past which no opener is read and no word is marked
const CLOSE_READS: usize = 64;

impl Starts {
    pub fn opens(&mut self, i: usize) -> bool {
        while self.open.last().is_some_and(|&(end, _)| i >= end) {
            if let Some((_, Some(outer))) = self.open.pop() {
                self.place = outer;
            }
        }
        !self.spent && self.open.last().map_or(true, |(_, outer)| outer.is_some())
    }

    pub fn spent(&self) -> bool {
        self.spent
    }

    // spec: guard-kit/SPEC.md §The reader and its views — one bare byte; a span where `<<` is no opener is one piece
    // of the word it stands in
    pub fn bare(&mut self, b: &[u8], i: usize) {
        let last = std::mem::replace(&mut self.last, b[i]);
        self.uncomment(b[i]);
        self.regex(b, i);
        if self.opens(i) {
            if b[i] == b'#' && self.ahead.is_none() && self.open.is_empty() && self.place.at.word.is_none() {
                let text = self.place.comment();
                self.ahead = Some(std::mem::replace(&mut self.place, text));
            }
            self.place.byte(b, i, last);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a comment ends at its newline, or at the backtick that
    // closes the substitution it stands in, and no mark opened in it is held past it
    fn uncomment(&mut self, c: u8) {
        let ends = |place: &Place| c == b'\n' || c == b'`' && place.ticks > 0;
        if self.ahead.as_ref().is_some_and(ends) {
            self.open.clear();
            self.place = self.ahead.take().unwrap_or_default();
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — whether the call ends with every mark it opened closed
    pub fn closed(&mut self, end: usize) -> bool {
        self.opens(end);
        self.uncomment(b'\n');
        self.place.ends();
        self.place.outer.is_empty()
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a quote or an escaped character, part of a word
    pub fn quoted(&mut self, i: usize) {
        self.last = 0;
        if self.opens(i) {
            self.place.part(None);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a heredoc opener, its delimiter read with it
    pub fn opener(&mut self) {
        self.last = 0;
        self.place.redirect(false);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the reader cut a segment here, so a command's words are
    // looked for again
    pub fn cut(&mut self) {
        self.place.cut();
    }

    pub fn told(&mut self) -> Told {
        Told {
            mark: self.place.mark.take(),
            piece: std::mem::take(&mut self.place.piece),
            assigns: self.place.assigning(),
            closed: self.open.is_empty() && self.ahead.as_ref().unwrap_or(&self.place).outer.is_empty(),
        }
    }

    fn close(&mut self, b: &[u8], i: usize) -> Option<usize> {
        let end = closer(b, i, b[i]);
        self.charge(end.unwrap_or(b.len()) - i, b);
        end
    }

    fn charge(&mut self, read: usize, b: &[u8]) {
        self.read += read;
        self.spent = self.read > CLOSE_READS * b.len();
    }

    fn text(&mut self, from: usize, end: usize) {
        self.from = from;
        self.open.push((end, None));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the end of the text opening at `i`, for the walks
    pub fn text_end(&mut self, b: &[u8], i: usize) -> Option<usize> {
        self.enter(b, i);
        self.open.last().filter(|(_, outer)| outer.is_none() && self.from == i).map(|&(end, _)| end).filter(|&end| end > i)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — whether the byte stands in a test, outside its texts
    pub fn tests(&mut self, i: usize) -> bool {
        self.opens(i) && self.place.at.want != Want::Nothing
    }

    // spec: guard-kit/SPEC.md §The reader and its views — whether a comment here is one the shell reads on past: a
    // test that ends its line where a word is owed is an error
    pub fn comments(&mut self, i: usize) -> bool {
        self.tests(i) && !matches!(self.place.at.want, Want::Last | Want::Pattern | Want::Regex)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — whether a `(` here opens a group of the test
    pub fn nests(&mut self, i: usize) -> bool {
        self.tests(i) && self.place.at.want == Want::Operand
    }

    // spec: guard-kit/SPEC.md §The reader and its views — whether the `((` here is two groups, the inner one ending
    // on its own
    pub fn doubles(&mut self, b: &[u8], i: usize) -> bool {
        let inner = b.len() - past_joins(&b[i + 1..]).len();
        !self.spent && self.close(b, inner).is_some_and(|k| past_joins(&b[k + 1..]).first() != Some(&b')'))
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a regex, from its first byte
    fn regex(&mut self, b: &[u8], i: usize) {
        if self.place.at.want != Want::Regex || self.place.at.word.is_some() || !self.opens(i) {
            return;
        }
        if matches!(b[i], b' ' | b'\t' | b'\n') || b[i..].starts_with(b"\\\n") {
            return;
        }
        let len = regex_len(&b[i..]);
        self.charge(len.unwrap_or(b.len() - i), b);
        if let Some(len) = len {
            self.place.part(None);
            self.text(i, i + len);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the text the comment walk passed, fed as the skeleton's
    // scan feeds it, with the heredoc openers it holds and no body; the byte it stops at
    pub fn feed(&mut self, b: &[u8], from: usize, to: usize) -> usize {
        let mut i = from;
        while i < to {
            self.enter(b, i);
            i += match b[i] {
                b'\\' if b.get(i + 1) == Some(&b'\n') => PAIR,
                b'\\' => {
                    self.quoted(i);
                    PAIR
                }
                c @ (b'\'' | b'"') => {
                    self.quoted(i);
                    let close = match c {
                        b'"' => dq_span(b, i).map(|(k, ..)| k - i),
                        _ if live_dollar(b, i) => ansi_c_close(&b[i + 1..]).map(|k| k + 1),
                        _ => b[i + 1..].iter().position(|&c| c == b'\'').map(|k| k + 1),
                    };
                    close.map_or(b.len(), |k| k + 1)
                }
                b'<' => match (herestring_len(&b[i..]), heredoc_header(&b[i..]).filter(|_| self.opens(i))) {
                    (None, Some((len, ..))) => {
                        self.opener();
                        len
                    }
                    (len, _) => {
                        self.bare(b, i);
                        len.unwrap_or(1)
                    }
                },
                _ => {
                    self.bare(b, i);
                    1
                }
            }
        }
        i
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a span opening at `i`, asked ahead of the byte itself
    pub fn enter(&mut self, b: &[u8], i: usize) {
        if self.spent {
            return;
        }
        self.regex(b, i);
        if !matches!(b[i], b'(' | b'{' | b'[') {
            return;
        }
        let opens = self.opens(i);
        let past = |k: usize| b.len() - past_joins(&b[k..]).len();
        let paired = |k: usize, c: u8| Some(past(k)).filter(|&k| b.get(k) == Some(&c));
        let want = self.place.at.want;
        let last = if self.last == b'$' && !live_dollar(b, i) { 0 } else { self.last };
        match (b[i], last) {
            (b'(', b'?' | b'*' | b'+' | b'@' | b'!') if opens && want == Want::Pattern && self.place.at.word.is_some() => {
                if let Some(end) = self.close(b, i).filter(|&end| !b[i..end].contains(&b'`')) {
                    self.text(i, end + 1);
                }
            }
            // spec: guard-kit/SPEC.md §The reader and its views — in a test it is two groups, unless a `<<` stands in it,
            // where a quote or a comment holds it too
            (b'(', last) if opens && !matches!(last, b'<' | b'>') && paired(i + 1, b'(').is_some() => {
                let end = self.close(b, past(i + 1)).and_then(|k| paired(k + 1, b')'));
                let shifts = |end: usize| (i..end).any(|k| b[k] == b'<' && paired(k + 1, b'<').is_some());
                if let Some(end) = end.filter(|&end| want == Want::Nothing || last == b'$' || shifts(end)) {
                    self.place.arithmetic(last == b'$');
                    self.text(i, end + 1);
                }
            }
            (b'(', b'$') if !opens && paired(i + 1, b'(').is_none() => {
                if let Some(end) = self.close(b, i) {
                    let inside = Place { barred: true, ..Place::default() };
                    self.open.push((end, Some(std::mem::replace(&mut self.place, inside))));
                }
            }
            (b'{' | b'[', b'$') if opens => {
                if let Some(end) = self.close(b, i) {
                    self.text(i, end);
                }
            }
            (b'[', _) if opens && self.place.subscript() => {
                if let Some(end) = self.close(b, i) {
                    self.place.part(Some(b'['));
                    if paired(end + 1, b'=').is_some() || paired(end + 1, b'+').is_some_and(|k| paired(k + 1, b'=').is_some()) {
                        self.place.element();
                    }
                    self.text(i, end);
                }
            }
            _ => {}
        }
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — where the walk stands in its command, and where it stood
// ahead of each mark still open
#[derive(Default)]
struct Place {
    at: Stand,
    outer: Vec<(Held, Stand)>,
    groups: usize,
    ticks: usize,
    base: usize,
    barred: bool,
    begun: bool,
    assigned_at: Option<usize>,
    mark: Option<Mark>,
    piece: bool,
    remark: bool,
}

#[derive(Clone, Copy, Default)]
struct Stand {
    phase: Phase,
    taken: bool,
    assigned: bool,
    shut: bool,
    seen: bool,
    piped: bool,
    want: Want,
    word: Option<Shape>,
}

// spec: guard-kit/SPEC.md §The reader and its views — what the next word is: a reserved word is read at
// `Lead`, `Timed`, `Coproc`, `Named` and `Closed`; at `Plain` a command word is still to come, and `Text` is a
// test's, a pattern's or a list's
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Lead,
    Timed,
    Coproc,
    Named,
    Closed,
    Plain,
    Args,
    LoopName,
    LoopIn,
    CaseWord,
    CaseIn,
    FunctionName,
    Text,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Group,
    Substitution,
    Tick,
    Array,
    Test,
    Nest,
    Pattern,
    Body,
}

impl Place {
    // spec: guard-kit/SPEC.md §The reader and its views — the place a comment's text is read at, as the code it is
    // where an alias quotes its `#`: this one, holding no mark but the text the comment stands in
    fn comment(&self) -> Place {
        let nested = |held| matches!(held, Held::Group | Held::Substitution | Held::Tick);
        let plain = |at: Stand| Stand { want: Want::Nothing, ..at };
        let held = self.outer.last().filter(|&&(held, _)| !nested(held));
        let outer: Vec<(Held, Stand)> = held.map(|&(held, at)| (held, plain(at))).into_iter().collect();
        let assigned_at = self.assigned_at.filter(|_| !outer.is_empty()).map(|_| 0);
        let at = plain(self.at);
        Place { at, outer, remark: true, barred: !self.reads(), begun: self.begun, assigned_at, ..Place::default() }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `[` that opens an assignment's subscript: a name before
    // it where the shell takes an assignment, or a word start in an array's list, and a name in the list of the
    // first assignment behind a redirect
    fn subscript(&self) -> bool {
        let Some(word) = self.at.word else { return self.top() == Some(Held::Array) };
        let taken = match self.outer.last() {
            Some((Held::Array, ahead)) => ahead.phase == Phase::Plain && !ahead.assigned,
            _ => !self.at.taken && !self.at.shut && self.ahead_of_command(),
        };
        word.form == Form::Name && taken
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the subscript just opened is an element's that is assigned to
    fn element(&mut self) {
        if let Some(word) = self.at.word.as_mut() {
            word.form = Form::Assignment;
        }
    }

    fn ahead_of_command(&self) -> bool {
        matches!(self.at.phase, Phase::Lead | Phase::Timed | Phase::Coproc | Phase::Named | Phase::Plain)
    }

    fn top(&self) -> Option<Held> {
        self.outer.last().map(|&(held, _)| held)
    }

    fn cut(&mut self) {
        (self.base, self.barred, self.begun) = (self.groups, false, false);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a word is part of an assignment ahead of its command: the
    // word itself, or one its list or its substitution holds
    fn assigning(&self) -> bool {
        self.assigned_at.is_some() || self.assignment()
    }

    fn assignment(&self) -> bool {
        self.reads()
            && !self.at.taken
            && self.at.word.is_some_and(|w| w.form == Form::Assignment)
            && matches!(self.at.phase, Phase::Lead | Phase::Timed | Phase::Coproc | Phase::Plain)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a command is marked at the segment's own depth: one inside
    // a group, behind a `{` or in a function's body is read off the grouped readings
    fn reads(&self) -> bool {
        !self.barred && self.groups <= self.base
    }

    fn begins(&mut self) {
        let here = match self.at.phase {
            Phase::Lead | Phase::Timed | Phase::Coproc => true,
            Phase::Plain | Phase::LoopIn | Phase::CaseIn => !self.begun,
            _ => false,
        };
        if here && self.reads() {
            (self.mark, self.begun) = (Some(Mark::Begins), true);
        }
    }

    fn syntax(&mut self) {
        if self.reads() {
            (self.mark, self.begun) = (Some(Mark::Syntax), false);
        }
    }

    fn byte(&mut self, b: &[u8], i: usize, last: u8) {
        let apart = self.at.word.is_none();
        let operator = self.at.taken && apart && matches!(last, b'<' | b'>');
        match b[i] {
            b' ' | b'\t' => self.ends(),
            // spec: guard-kit/SPEC.md §The reader and its views — a `<(…)` or a `>(…)` is a piece of a word and no redirect
            b'<' | b'>' if !operator && past_joins(&b[i + 1..]).first() == Some(&b'(') => self.part(None),
            b'<' | b'>' => self.redirect(true),
            b'&' if operator || past_joins(&b[i + 1..]).first() == Some(&b'>') => {}
            b'|' if operator => {}
            b'&' | b';' if last == b';' && apart && self.top() == Some(Held::Body) => self.arm(Held::Pattern, Phase::Text),
            c @ (b'\n' | b';' | b'&' | b'|') => {
                self.ends();
                self.separated(c, last);
            }
            b'`' => self.tick(),
            b'(' => self.opening(last),
            b')' => self.closing(),
            c => self.part(Some(c)),
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a byte of a word, `None` for a quoted piece
    fn part(&mut self, c: Option<u8>) {
        if self.at.word.is_none() && !self.at.taken {
            self.begins();
        }
        self.at.seen = true;
        self.at.word.get_or_insert_with(Shape::default).push(c);
    }

    fn separated(&mut self, c: u8, last: u8) {
        let piped = match c {
            b'\n' => self.at.piped && self.at.phase == Phase::Lead,
            _ => (c == b'|') != (last == b'|'),
        };
        let phase = match (self.top(), self.at.phase) {
            (Some(Held::Array | Held::Test | Held::Nest | Held::Pattern), _) => Phase::Text,
            (_, kept @ (Phase::LoopIn | Phase::CaseIn)) if c == b'\n' => kept,
            _ => Phase::Lead,
        };
        self.at = Stand { phase, seen: true, piped, want: self.at.want.separated(c), ..Stand::default() };
        if c == b'&' {
            self.cut();
            self.piece = true;
        }
    }

    fn arm(&mut self, held: Held, phase: Phase) {
        self.at = Stand { phase, ..Stand::default() };
        if let Some(top) = self.outer.last_mut() {
            top.0 = held;
        }
    }

    fn hold(&mut self, held: Held, phase: Phase) {
        if self.assigned_at.is_none() && self.assignment() {
            self.assigned_at = Some(self.outer.len());
        }
        self.at.seen = true;
        let want = match held {
            _ if self.remark => Want::Nothing,
            Held::Test => Want::Operand,
            Held::Nest => self.at.want.within(Want::Operand),
            _ => Want::Nothing,
        };
        if held == Held::Nest {
            self.at.want = self.at.want.within(Want::Joint);
        }
        self.outer.push((held, self.at));
        self.at = Stand { phase, want, ..Stand::default() };
        self.groups += usize::from(matches!(held, Held::Group | Held::Substitution | Held::Tick));
        self.ticks += usize::from(held == Held::Tick);
    }

    fn release(&mut self) -> Option<Held> {
        let (held, at) = self.outer.pop()?;
        self.at = at;
        self.assigned_at = self.assigned_at.filter(|&from| from < self.outer.len());
        self.groups -= usize::from(matches!(held, Held::Group | Held::Substitution | Held::Tick));
        self.ticks -= usize::from(held == Held::Tick);
        self.base = self.base.min(self.groups);
        Some(held)
    }

    fn tick(&mut self) {
        if self.ticks == 0 {
            self.part(None);
            return self.hold(Held::Tick, Phase::Lead);
        }
        while self.release().is_some_and(|held| held != Held::Tick) {}
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `(`: a substitution's, an array's, one inside a test or a
    // pattern, or a group's, ahead of which a glued reserved word ends
    fn opening(&mut self, last: u8) {
        if matches!(last, b'$' | b'<' | b'>') {
            self.at.word.get_or_insert_with(Shape::default).push(None);
            return self.hold(Held::Substitution, Phase::Lead);
        }
        if last == b'=' && self.at.word.is_some() {
            return self.hold(Held::Array, Phase::Text);
        }
        if self.at.phase == Phase::Text {
            if self.at.word.is_some() || self.top() != Some(Held::Pattern) {
                self.hold(Held::Nest, Phase::Text);
            }
            return;
        }
        if self.at.word.is_some_and(|w| self.reserves() && !self.at.taken && RESERVED.contains(&w.text())) {
            self.ends();
        }
        if self.at.word.is_none() {
            self.begins();
        }
        self.hold(Held::Group, Phase::Lead);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a `)`: behind a pattern, a subshell or a function's empty
    // pair a command may begin, and behind any other the word it stands in goes on
    fn closing(&mut self) {
        let empty = !self.at.seen && self.at.word.is_none();
        self.ends();
        match self.top() {
            Some(Held::Pattern) => {
                self.arm(Held::Body, Phase::Lead);
                self.syntax();
            }
            Some(Held::Group) => {
                self.release();
                if empty {
                    self.at = Stand { seen: true, ..Stand::default() };
                    self.barred = true;
                } else if self.at.word.is_none() {
                    self.at.phase = Phase::Closed;
                }
            }
            Some(Held::Substitution | Held::Array | Held::Nest) => {
                self.release();
            }
            Some(Held::Tick | Held::Body | Held::Test) => {}
            // spec: guard-kit/SPEC.md §The reader and its views — in a comment it takes no command off the line ahead
            None if self.remark => {}
            None => {
                self.at = Stand { seen: true, ..Stand::default() };
                self.syntax();
            }
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — an arithmetic command, or the expansion a `$` opens
    fn arithmetic(&mut self, expansion: bool) {
        if expansion {
            return;
        }
        self.ends();
        self.begins();
        self.at.seen = true;
        if self.reserves() || self.at.phase == Phase::LoopName {
            self.at.phase = Phase::Closed;
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a redirect ends the word ahead of it, a descriptor's
    // digits or `{name}` being none, and takes the next word unless the walk has read it
    fn redirect(&mut self, takes: bool) {
        if self.at.word.is_some_and(Shape::descriptor) && !self.at.taken {
            self.at.word = None;
        } else {
            self.ends();
            if self.at.phase != Phase::Text {
                self.begins();
            }
        }
        self.at.seen = true;
        self.at.shut |= self.at.assigned;
        self.at.phase = match self.at.phase {
            Phase::Text => {
                self.at.want = self.at.want.past(b"<");
                return;
            }
            Phase::Lead | Phase::Timed | Phase::Coproc => Phase::Plain,
            Phase::Named | Phase::Closed => Phase::Args,
            kept => kept,
        };
        self.at.taken = takes;
    }

    fn reserves(&self) -> bool {
        matches!(self.at.phase, Phase::Lead | Phase::Timed | Phase::Coproc | Phase::Named | Phase::Closed)
    }

    fn ends(&mut self) {
        let Some(word) = self.at.word.take() else { return };
        if std::mem::take(&mut self.at.taken) {
            return;
        }
        let text = word.text();
        match self.at.phase {
            Phase::Args => {}
            Phase::Text => match (self.top(), text) {
                (Some(Held::Test), b"]]") | (Some(Held::Pattern), b"esac") => {
                    self.release();
                }
                _ => self.at.want = self.at.want.past(text),
            },
            Phase::LoopName => self.at.phase = Phase::LoopIn,
            Phase::CaseWord => self.at.phase = Phase::CaseIn,
            Phase::FunctionName => (self.at.phase, self.barred) = (Phase::Lead, true),
            Phase::LoopIn if text == b"in" => self.at.phase = Phase::Args,
            Phase::CaseIn if text == b"in" => {
                self.at.phase = Phase::Closed;
                self.hold(Held::Pattern, Phase::Text);
            }
            Phase::Plain => self.takes(word),
            _ => self.reserved(word),
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a word that is no reserved one: an assignment, behind which
    // the command is still to come, else the command's own
    fn takes(&mut self, word: Shape) {
        if word.form == Form::Assignment {
            (self.at.phase, self.at.assigned) = (Phase::Plain, true);
        } else {
            self.at.phase = Phase::Args;
        }
    }

    fn reserved(&mut self, word: Shape) {
        let phase = self.at.phase;
        let piped = std::mem::take(&mut self.at.piped);
        match word.text() {
            b"!" | b"if" | b"then" | b"else" | b"elif" | b"while" | b"until" | b"do" => self.leads(Phase::Lead),
            b"time" => {
                self.at.shut |= piped || phase == Phase::Named;
                self.leads(Phase::Timed);
            }
            b"-p" if phase == Phase::Timed => self.leads(Phase::Timed),
            b"--" if phase == Phase::Timed => self.leads(Phase::Lead),
            b"coproc" => self.leads(Phase::Coproc),
            b"{" => (self.at.phase, self.barred) = (Phase::Lead, true),
            b"esac" if self.top() == Some(Held::Body) => {
                self.release();
            }
            b"}" | b"fi" | b"done" | b"esac" => self.at.phase = Phase::Closed,
            b"for" | b"select" => self.at.phase = Phase::LoopName,
            b"case" => self.at.phase = Phase::CaseWord,
            b"function" => self.at.phase = Phase::FunctionName,
            b"[[" => {
                self.at.phase = Phase::Closed;
                self.hold(Held::Test, Phase::Text);
            }
            _ if phase == Phase::Coproc && word.form != Form::Assignment => self.at.phase = Phase::Named,
            _ if phase == Phase::Named && word.form != Form::Assignment => self.at.phase = Phase::Args,
            _ if phase != Phase::Closed => self.takes(word),
            _ => self.at.phase = Phase::Args,
        }
    }

    fn leads(&mut self, phase: Phase) {
        self.at.phase = phase;
        self.syntax();
    }
}

const RESERVED: &[&[u8]] = &[
    b"!", b"if", b"then", b"else", b"elif", b"fi", b"while", b"until", b"do", b"done", b"esac", b"{", b"}", b"time", b"--", b"-p",
    b"coproc",
];

