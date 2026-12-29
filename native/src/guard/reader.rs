// spec: guard-kit/SPEC.md §The shell guard — the reader seam: everything the engine and the rules
// read of a command comes through this interface, one implementation per shell.

// spec: guard-kit/SPEC.md §The generic ruleset — a view: the command as received, a skeleton named by
// its inert classes, the dequoted view, or a heredoc body.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Raw,
    Sq,
    Hdq,
    SqHdq,
    SqDqHd,
    SqDqHdq,
    Dequoted,
    Body,
}

impl View {
    pub const ALL: [View; 8] = [
        View::Raw,
        View::Sq,
        View::Hdq,
        View::SqHdq,
        View::SqDqHd,
        View::SqDqHdq,
        View::Dequoted,
        View::Body,
    ];

    // spec: guard-kit/SPEC.md §The generic ruleset — the view a declaration's spelling names.
    pub fn from_spelling(s: &str) -> Option<View> {
        View::ALL.into_iter().find(|v| v.spelling() == s)
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a view spelled as a declaration writes it.
    pub fn spelling(self) -> &'static str {
        match self {
            View::Raw => "raw",
            View::Sq => "sq",
            View::Hdq => "hdq",
            View::SqHdq => "sq hdq",
            View::SqDqHd => "sq dq hd",
            View::SqDqHdq => "sq dq hdq",
            View::Dequoted => "dequoted",
            View::Body => "body",
        }
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — the skeleton's placeholders: NUL, then the
// class's two letters. Every reader emits these and every rule tests these, never the bare letters.
pub const SQ_MARK: &str = "\0SQ";
pub const DQ_MARK: &str = "\0DQ";
pub const HD_MARK: &str = "\0HD";

// spec: guard-kit/SPEC.md §The generic ruleset — one heredoc opener: as spelled, the terminator its quotes
// removed, whether its body is literal, and whether a herestring's own `<` stands before it
pub struct Opener {
    pub text: String,
    pub term: String,
    pub literal: bool,
    pub herestring: bool,
}

// spec: guard-kit/SPEC.md §The reader and its views — a skeleton-derived string as it leaves the
// process: each placeholder prints as its two letters.
pub fn unmark(s: &str) -> String {
    s.replace('\0', "")
}

// spec: guard-kit/SPEC.md §The reader and its views — the text the rules judge: the comments dropped or muted,
// then every line at either end holding nothing but blanks; `None` where that is the text received
pub fn judged(reader: &dyn Reader, text: &str) -> Option<String> {
    let bare = reader.without_comments(text);
    let kept = between_blank_lines(bare.as_deref().unwrap_or(text));
    (kept != text).then(|| kept.to_string())
}

pub fn between_blank_lines(text: &str) -> &str {
    let empty = |line: &str| line.bytes().all(|c| matches!(c, b' ' | b'\t' | b'\r'));
    let joined = |above: &str| above.bytes().rev().take_while(|c| matches!(c, b'\\' | b'`')).count() % 2 == 1;
    let mut kept = text;
    while let Some((_, below)) = kept.split_once('\n').filter(|(line, _)| empty(line)) {
        kept = below;
    }
    while let Some((above, _)) = kept.rsplit_once('\n').filter(|(above, line)| empty(line) && !joined(above)) {
        kept = above;
    }
    kept
}

// spec: guard-kit/SPEC.md §The shell guard — the first C0 control byte a command carries other than
// tab, line feed and carriage return; such a command is blocked before any rule reads it.
pub fn control_byte(s: &str) -> Option<u8> {
    s.bytes().find(|&c| c < 0x20 && !matches!(c, b'\t' | b'\n' | b'\r'))
}

// spec: guard-kit/SPEC.md §The reader and its views — the word read's entry: one word as the command
// spells it, as the shell passes it, and as the skeleton holds it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Word {
    pub spelling: String,
    pub value: String,
    pub live: String,
    seams: Vec<(usize, usize, usize)>,
    ansi_c: usize,
    unresolved: bool,
    ahead: Option<usize>,
    assigns: bool,
}

impl Word {
    pub fn new(spelling: &str, value: &str, live: &str) -> Word {
        Word {
            spelling: spelling.to_string(),
            value: value.to_string(),
            live: live.to_string(),
            seams: Vec::new(),
            ansi_c: 0,
            unresolved: false,
            ahead: None,
            assigns: false,
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — how much of the live word stands ahead of its command:
    // the whole of a word that is the shell's own syntax, none of a command's word; `None` where no tracker read it
    pub fn ahead(&self) -> Option<usize> {
        self.ahead
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the word is part of an assignment ahead of its command
    pub fn assigns(&self) -> bool {
        self.assigns
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a word standing where `of` stands
    pub fn placed_as(mut self, of: &Word) -> Word {
        (self.ahead, self.assigns) = (of.ahead, of.assigns);
        self
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the word with no answer to where its command begins, as a
    // rule that grants reads it
    pub fn unplaced(mut self) -> Word {
        (self.ahead, self.assigns) = (None, false);
        self
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the ANSI-C quoted pieces the word carries, each
    // one live `$` of the skeleton; a slice keeps its word's answer.
    pub fn ansi_c(&self) -> usize {
        self.ansi_c
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the word carries an ANSI-C quoted piece whose
    // value the dequoted view holds unresolved; a slice keeps its word's answer.
    pub fn unresolved(&self) -> bool {
        self.unresolved
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the value of what a word holds ahead of
    // the live offset `at`; `None` where `at` falls inside a piece.
    pub fn value_before(&self, at: usize) -> Option<&str> {
        if self.value == self.live {
            return self.value.get(..at);
        }
        if at == 0 {
            return Some("");
        }
        self.seams.iter().rev().find(|&&(live, _, _)| live == at).and_then(|&(_, value, _)| self.value.get(..value))
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the spelling of what a word holds ahead of
    // the live offset `at`; `None` where `at` falls inside a piece.
    pub fn spelling_before(&self, at: usize) -> Option<&str> {
        if self.spelling == self.live {
            return self.spelling.get(..at);
        }
        if at == 0 {
            return Some("");
        }
        self.seams.iter().rev().find(|&&(live, _, _)| live == at).and_then(|&(_, _, s)| self.spelling.get(..s))
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the value of what a word holds from the
    // live offset `at` on; `None` where `at` falls inside a piece.
    pub fn value_after(&self, at: usize) -> Option<&str> {
        let before = self.value_before(at)?;
        self.value.get(before.len()..)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the word a word holds between the live
    // offsets `from` and `to`, its seams kept; `None` where either falls inside a piece.
    pub fn slice(&self, from: usize, to: usize) -> Option<Word> {
        let ends = |at: usize| {
            if at == self.live.len() {
                return Some((self.value.len(), self.spelling.len()));
            }
            Some((self.value_before(at)?.len(), self.spelling_before(at)?.len()))
        };
        let ((v0, s0), (v1, s1)) = (ends(from)?, ends(to)?);
        let seams = self
            .seams
            .iter()
            .filter(|s| s.0 > from && s.0 <= to)
            .map(|s| (s.0 - from, s.1.saturating_sub(v0), s.2.saturating_sub(s0)));
        Some(Word {
            spelling: self.spelling.get(s0..s1)?.to_string(),
            value: self.value.get(v0..v1)?.to_string(),
            live: self.live.get(from..to)?.to_string(),
            seams: seams.collect(),
            ansi_c: self.ansi_c,
            unresolved: self.unresolved,
            ahead: self.ahead.map(|ahead| ahead.clamp(from, to) - from),
            assigns: self.assigns,
        })
    }
}

#[derive(Default)]
struct Piece {
    first: usize,
    start: Option<(usize, usize)>,
}

// spec: guard-kit/SPEC.md §The reader and its views — the word read's accumulator: a reader feeds it
// the pieces of a word, face by face, and closes words and segments where its grammar does.
pub struct WordAcc {
    segs: Vec<Vec<Word>>,
    open: Option<[Vec<u8>; 3]>,
    seams: Vec<(usize, usize, usize)>,
    ansi_c: usize,
    unresolved: bool,
    tracked: bool,
    pieces: Vec<Piece>,
    assigns: bool,
    held: Vec<(usize, std::ops::Range<usize>)>,
    unclosed: bool,
}

impl WordAcc {
    pub fn new() -> WordAcc {
        WordAcc {
            segs: vec![Vec::new()],
            open: None,
            seams: Vec::new(),
            ansi_c: 0,
            unresolved: false,
            tracked: false,
            pieces: Vec::new(),
            assigns: false,
            held: Vec::new(),
            unclosed: false,
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the accumulator of a reader that tells where each command
    // begins
    pub fn tracked() -> WordAcc {
        WordAcc { tracked: true, pieces: vec![Piece::default()], ..WordAcc::new() }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a command begins at the next byte, or, without `here`, all
    // read so far is the shell's own syntax
    pub fn begins(&mut self, here: bool) {
        let at = (self.segs.last().map_or(0, Vec::len), self.open.as_ref().map_or(0, |w| w[2].len()));
        if let Some(piece) = self.pieces.last_mut() {
            piece.start = here.then_some(at);
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — another command's words follow in the same segment
    pub fn cut(&mut self) {
        if !self.pieces.is_empty() {
            let first = self.segs.last().map_or(0, Vec::len) + usize::from(self.open.is_some());
            self.pieces.push(Piece { first, start: None });
        }
    }

    pub fn assigning(&mut self, assigns: bool) {
        self.assigns |= assigns;
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the open segment is no code, so none of it is placed
    pub fn text(&mut self) {
        self.pieces.clear();
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the tracker gave up, so no word is placed
    pub fn forget(&mut self) {
        (self.tracked, self.pieces) = (false, Vec::new());
        self.segs.iter_mut().flatten().for_each(|w| (w.ahead, w.assigns) = (None, false));
    }

    // spec: guard-kit/SPEC.md §The reader and its views — no mark stands open here, so each piece that began no
    // command so far began none
    pub fn closed(&mut self) {
        self.held.clear();
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a mark stands open at the call's end, so no piece behind it
    // that began no command is placed
    pub fn unclosed(&mut self) {
        self.unclosed = true;
    }

    fn place(&mut self) {
        let fresh = if self.tracked { vec![Piece::default()] } else { Vec::new() };
        let pieces = std::mem::replace(&mut self.pieces, fresh);
        let seg = self.segs.len() - 1;
        let Some(words) = self.segs.last_mut() else { return };
        for (n, piece) in pieces.iter().enumerate() {
            let to = pieces.get(n + 1).map_or(words.len(), |next| next.first.min(words.len()));
            if piece.start.is_none() && piece.first < to {
                self.held.push((seg, piece.first..to));
            }
            for (k, w) in words.iter_mut().enumerate().take(to).skip(piece.first) {
                let len = w.live.len();
                w.ahead = Some(match piece.start {
                    Some((at, _)) if k > at => 0,
                    Some((at, off)) if k == at => off.min(len),
                    _ => len,
                });
            }
        }
    }

    pub fn piece(&mut self, spelling: &[u8], value: &[u8], live: &[u8]) {
        let w = self.open.get_or_insert_with(Default::default);
        w[0].extend_from_slice(spelling);
        w[1].extend_from_slice(value);
        w[2].extend_from_slice(live);
        self.seams.push((w[2].len(), w[1].len(), w[0].len()));
    }

    pub fn ansi_c_piece(&mut self, spelling: &[u8], value: &[u8], live: &[u8], resolved: bool) {
        self.piece(spelling, value, live);
        self.ansi_c += 1;
        self.unresolved |= !resolved;
    }

    pub fn end_word(&mut self) {
        if let Some([s, v, l]) = self.open.take() {
            let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();
            let seams = std::mem::take(&mut self.seams);
            let (ansi_c, unresolved) = (std::mem::take(&mut self.ansi_c), std::mem::take(&mut self.unresolved));
            let word = Word { spelling: text(s), value: text(v), live: text(l), seams, ansi_c, unresolved, ahead: None, assigns: self.assigns };
            self.segs.last_mut().expect("one segment is always open").push(word);
        }
        self.assigns = false;
    }

    pub fn end_segment(&mut self) {
        self.end_word();
        self.place();
        self.segs.push(Vec::new());
    }

    pub fn finish(mut self) -> Vec<Vec<Word>> {
        self.end_word();
        self.place();
        for (seg, piece) in self.held.drain(..).filter(|_| self.unclosed) {
            self.segs[seg][piece].iter_mut().for_each(|w| (w.ahead, w.assigns) = (None, false));
        }
        self.segs
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — the readings of a call without its groups' marks: the whole
// call's, all of which must be refused alike, and each command a group's redirect covers
#[derive(Debug, Default)]
pub struct Ungrouped {
    pub whole: Vec<String>,
    pub covered: Vec<Covered>,
}

// spec: guard-kit/SPEC.md §The reader and its views — one command with its group's redirect on it, and without
#[derive(Debug, PartialEq, Eq)]
pub struct Covered {
    pub bare: String,
    pub with: String,
}

pub trait Reader {
    // spec: guard-kit/SPEC.md §The shell guard — a view of `text`; `None` only for a dequoted view
    // the skeleton cannot be aligned with. A skeleton never ends in a newline.
    fn view(&self, text: &str, view: View) -> Option<String>;
    // spec: guard-kit/SPEC.md §The generic ruleset — the body of each heredoc, in the openers' order.
    fn bodies(&self, text: &str) -> Vec<String>;
    // spec: guard-kit/SPEC.md §The shell guard — the compound split, one segment per boundary.
    fn segments(&self, text: &str) -> Vec<String>;
    // spec: guard-kit/SPEC.md §The generic ruleset — the separator ending each segment of the compound
    // split, one per boundary, so one fewer than the segments.
    fn segment_ends(&self, text: &str) -> Vec<String>;
    // spec: guard-kit/SPEC.md §The generic ruleset — statements, split where a pipe is not a boundary.
    fn statements(&self, text: &str) -> Vec<String>;
    // spec: guard-kit/SPEC.md §The generic ruleset — statements each carrying the heredoc residue its
    // own openers produce.
    fn residue_statements(&self, text: &str) -> Vec<String>;
    // spec: guard-kit/SPEC.md §The generic ruleset — one statement's pipeline members.
    fn pipes(&self, text: &str) -> Vec<String>;
    // spec: guard-kit/SPEC.md §The generic ruleset — every redirect, operator and target together.
    fn redirect_pairs(&self, text: &str) -> Vec<String>;
    // spec: guard-kit/SPEC.md §The generic ruleset — each heredoc opener a line carries.
    fn heredoc_openers(&self, text: &str) -> Vec<Opener>;
    // spec: guard-kit/SPEC.md §The generic ruleset — the command with its heredocs dropped, opener,
    // body and terminator line; `None` where it opens none.
    fn without_heredocs(&self, text: &str) -> Option<String>;
    // spec: guard-kit/SPEC.md §The reader and its views — the command with its comments dropped; `None`
    // where it opens none, or where the reader's own views blank them.
    fn without_comments(&self, text: &str) -> Option<String>;
    // spec: guard-kit/SPEC.md §The reader and its views — whether a comment is kept there with its marks muted
    fn mutes(&self, _text: &str) -> bool {
        false
    }
    // spec: guard-kit/SPEC.md §The reader and its views — the command's readings with its groups' marks
    // dropped; empty where it holds none, or where the reader is not certain of one.
    fn ungrouped(&self, text: &str) -> Ungrouped;
    // spec: guard-kit/SPEC.md §The shell guard — a segment as the permission matcher reads it.
    fn harness_view<'a>(&self, seg: &'a str) -> &'a str;
    // spec: guard-kit/SPEC.md §The reader and its views — the word read: each compound-split segment's
    // words; `None` where the dequoted view cannot be aligned outside a heredoc, or where the walk and
    // the compound split of the skeleton part.
    fn word_read(&self, text: &str) -> Option<Vec<Vec<Word>>>;
}
