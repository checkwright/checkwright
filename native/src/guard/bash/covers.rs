// spec: guard-kit/SPEC.md §The reader and its views — what a redirect behind a group covers: each pipeline of
// the group kept as the comment walk passes it, and the group's redirects by the stream they set
use crate::guard::reader::Covered;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stream {
    In,
    Out,
    Other,
}

const STREAMS: usize = 3;

// spec: guard-kit/SPEC.md §The reader and its views — the lengths of the call the redirects put on commands may
// add up to, past which the commands left have no text of their own
const ADDED: usize = 64;

// spec: guard-kit/SPEC.md §The reader and its views — what opened a span of commands: a mark the reading drops,
// one it keeps, or a compound command's own word
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Opener {
    #[default]
    Kept,
    Dropped,
    If,
    Loop,
    Case,
}

// spec: guard-kit/SPEC.md §The reader and its views — a span of commands with the redirects behind it; the first
// one is the call itself. `residue` is a command of it that is no single one, `after_pipe` a pipe out of one
#[derive(Default)]
struct Span {
    outer: Option<usize>,
    opener: Opener,
    fed: bool,
    piped: bool,
    residue: bool,
    after_pipe: bool,
    first: usize,
    current: Option<usize>,
    tails: [Vec<Range<usize>>; STREAMS],
    bodies: Vec<Range<usize>>,
}

// spec: guard-kit/SPEC.md §The reader and its views — a pipeline of plain commands: where its first member ends
// and its last pipe stands, whether a pipe feeds it or drains it, and the streams its own redirects set
#[derive(Default)]
struct Run {
    span: usize,
    range: Range<usize>,
    first_to: Option<usize>,
    pipe_at: usize,
    fed: bool,
    piped: bool,
    awaiting: bool,
    void: bool,
    joined: Option<usize>,
    owns: [bool; STREAMS],
    bodies: Vec<Range<usize>>,
}

#[derive(Clone, Copy)]
enum Owner {
    Run(usize),
    Span(usize),
    Nothing,
}

#[derive(Clone, Copy)]
enum Slot {
    Unset,
    Elsewhere,
    Set(usize),
}

pub(super) struct Covers {
    pub quiet: bool,
    unsure: bool,
    spans: Vec<Span>,
    open: Vec<usize>,
    runs: Vec<Run>,
    owners: Vec<Owner>,
    behind: Option<usize>,
    tail: Option<(Stream, usize)>,
}

impl Covers {
    pub fn new() -> Covers {
        Covers {
            quiet: false,
            unsure: false,
            spans: vec![Span::default()],
            open: vec![0],
            runs: Vec::new(),
            owners: Vec::new(),
            behind: None,
            tail: None,
        }
    }

    fn top(&self) -> usize {
        self.open.last().copied().unwrap_or(0)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a command begins at `i`: behind a pipe it joins the
    // pipeline that feeds it, and the answer is whether one does
    pub fn starts(&mut self, i: usize) -> bool {
        if self.quiet {
            return false;
        }
        let top = self.top();
        let span = &mut self.spans[top];
        if let Some(run) = span.current.map(|r| &mut self.runs[r]) {
            if run.awaiting {
                (run.awaiting, run.piped) = (false, false);
                return true;
            }
            run.void = true;
        }
        let fed = std::mem::take(&mut span.after_pipe);
        span.current = Some(self.runs.len());
        self.runs.push(Run { span: top, range: i..i, fed, ..Run::default() });
        fed
    }

    pub fn opens(&mut self, i: usize, opener: Opener) {
        if self.quiet {
            return;
        }
        let fed = self.starts(i);
        self.behind = None;
        self.open.push(self.spans.len());
        let outer = Some(self.open[self.open.len() - 2]);
        self.spans.push(Span { outer, opener, fed, first: self.runs.len(), ..Span::default() });
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the end at `i` of a span: a group of one command is that
    // command, its own redirects with it, and any other span is no command of the one around it
    pub fn closes(&mut self, i: usize, opener: Opener, many: bool) {
        if self.quiet {
            return;
        }
        self.ends(i);
        let s = self.top();
        if s == 0 || self.spans[s].opener != opener {
            self.unsure = true;
            return;
        }
        self.open.pop();
        let several = many || opener != Opener::Dropped || self.spans[s].residue;
        self.behind = several.then_some(s);
        let top = self.top();
        let first = self.spans[s].first;
        let Some(outer) = self.spans[top].current else { return };
        let joins = self.runs[outer].first_to.is_some();
        if several {
            (self.spans[top].residue, self.spans[top].current) = (true, None);
            let run = &mut self.runs[outer];
            (run.void, run.piped, run.range.end) = (run.void || !joins, true, run.pipe_at);
            return;
        }
        let Some(inner) = self.runs.get_mut(first) else { return };
        inner.joined = Some(outer);
        let (owns, void, first_to) = (inner.owns, inner.void, inner.first_to);
        let run = &mut self.runs[outer];
        run.void |= void;
        for (stream, owned) in owns.into_iter().enumerate() {
            run.owns[stream] |= owned && !(joins && stream == Stream::In as usize);
        }
        run.first_to = run.first_to.or(first_to);
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the end at `i` of a command, or of a redirect behind a span
    fn ends(&mut self, i: usize) {
        if let (Some((stream, from)), Some(s)) = (self.tail.take(), self.behind) {
            self.spans[s].tails[stream as usize].push(from..i);
        }
        let top = self.top();
        if let Some(run) = self.spans[top].current.take().map(|r| &mut self.runs[r]).filter(|r| !r.awaiting) {
            run.range.end = i;
        }
    }

    pub fn parted(&mut self, i: usize) {
        if !self.quiet {
            self.ends(i);
            self.behind = None;
        }
    }

    pub fn separated(&mut self, i: usize, op: &[u8]) {
        if self.quiet {
            return;
        }
        let top = self.top();
        let current = self.spans[top].current;
        if op == b"\n" && (self.spans[top].after_pipe || current.is_some_and(|r| self.runs[r].awaiting)) {
            return;
        }
        self.ends(i);
        let behind = self.behind.take();
        let pipe = matches!(op, b"|" | b"|&");
        self.spans[top].after_pipe = pipe && current.is_none();
        if !pipe {
            return;
        }
        if let Some(s) = behind {
            self.spans[s].piped = true;
        }
        if let Some(run) = current.map(|r| &mut self.runs[r]) {
            (run.pipe_at, run.piped, run.awaiting) = (i, true, true);
            run.first_to.get_or_insert(i);
            run.owns[Stream::Out as usize] = false;
        }
        self.spans[top].current = current;
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the bodies a line's openers left behind it, each given
    // to what opened it; a body inside a pipeline's own text stays there
    pub fn bodies(&mut self, bodies: &[Range<usize>]) {
        let owners = std::mem::take(&mut self.owners);
        self.unsure |= owners.len() != bodies.len();
        let top = self.top();
        let current = self.spans[top].current;
        let within = |o: &Owner| matches!((o, current), (Owner::Run(r), Some(c)) if *r >= c);
        let inside = owners.iter().filter(|o| within(o)).count();
        if let Some(run) = current.filter(|_| inside > 0 && inside < owners.len()) {
            self.runs[run].void = true;
        }
        self.spans[top].residue |= current.is_none() && !bodies.is_empty();
        for (owner, body) in owners.iter().zip(bodies).filter(|(o, _)| !within(o)) {
            match *owner {
                Owner::Run(r) => self.runs[r].bodies.push(body.clone()),
                Owner::Span(s) => self.spans[s].bodies.push(body.clone()),
                Owner::Nothing => {}
            }
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — a redirect whose operator stands at `i`: a span's own
    // where it stands behind one, and else the command's
    pub fn redirect(&mut self, b: &[u8], i: usize) {
        if b[..i].ends_with(b"&>") {
            return;
        }
        let owner = match redirect_at(b, i).filter(|_| !self.quiet) {
            None => Owner::Nothing,
            Some((from, stream)) => self.owned(from, stream),
        };
        if b[i..].starts_with(b"<<") && !b[i..].starts_with(b"<<<") {
            self.owners.push(owner);
        }
    }

    fn owned(&mut self, from: usize, stream: Stream) -> Owner {
        if let Some(s) = self.behind {
            if let Some((earlier, at)) = self.tail.replace((stream, from)) {
                self.spans[s].tails[earlier as usize].push(at..from);
            }
            return Owner::Span(s);
        }
        let Some(r) = self.spans[self.top()].current else { return Owner::Nothing };
        let run = &mut self.runs[r];
        run.owns[stream as usize] |= stream != Stream::In || run.first_to.is_none();
        Owner::Run(r)
    }

    // spec: guard-kit/SPEC.md §The reader and its views — for each stream, the group whose redirect sets it for the
    // commands of each span: the innermost one's, and none's where a pipe or a redirect that is no group's does
    fn slots(&self) -> Vec<[Slot; STREAMS]> {
        let mut slots: Vec<[Slot; STREAMS]> = Vec::with_capacity(self.spans.len());
        for (s, span) in self.spans.iter().enumerate() {
            let mut own = span.outer.map_or([Slot::Unset; STREAMS], |o| slots[o]);
            let piped = [span.fed, span.piped, false];
            for (stream, slot) in own.iter_mut().enumerate() {
                *slot = match span.tails[stream].is_empty() {
                    false if span.opener == Opener::Dropped => Slot::Set(s),
                    true if !piped[stream] => *slot,
                    _ => Slot::Elsewhere,
                };
            }
            slots.push(own);
        }
        slots
    }

    // spec: guard-kit/SPEC.md §The reader and its views — each command a group's redirect covers, as the one
    // command with the redirect on it and without; none where its own redirect or a pipe sets the stream
    pub fn covered(mut self, cmd: &str, text: impl Fn(Range<usize>) -> String) -> Vec<Covered> {
        self.parted(cmd.len());
        if self.unsure || self.spans.iter().all(|s| s.opener != Opener::Dropped || s.tails.iter().all(Vec::is_empty)) {
            return Vec::new();
        }
        let slots = self.slots();
        for r in (0..self.runs.len()).rev() {
            let Some(outer) = self.runs[r].joined else { continue };
            let bodies = std::mem::take(&mut self.runs[r].bodies);
            if self.runs[outer].bodies.is_empty() {
                self.runs[outer].bodies = bodies;
            } else {
                self.runs[outer].void |= !bodies.is_empty();
            }
        }
        let mut left = ADDED * cmd.len();
        let mut out = Vec::new();
        for run in self.runs.iter().filter(|r| !r.void && r.joined.is_none()) {
            let set = |stream: Stream, taken: bool| match slots[run.span][stream as usize] {
                Slot::Set(s) if !taken && !run.owns[stream as usize] => Some(&self.spans[s]),
                _ => None,
            };
            let given = [set(Stream::In, run.fed), set(Stream::Out, run.piped), set(Stream::Other, false)];
            let bodies = given[Stream::In as usize].map_or(&[][..], |s| &s.bodies);
            if given.iter().all(Option::is_none) || !bodies.is_empty() && !run.bodies.is_empty() {
                continue;
            }
            let tails = |stream: Stream| given[stream as usize].map_or(&[][..], |s| &s.tails[stream as usize]);
            let ranges = [Stream::In, Stream::Out, Stream::Other].into_iter().flat_map(tails).chain(bodies);
            let Some(rest) = left.checked_sub(ranges.map(|r| r.len() + 1).sum()) else { break };
            left = rest;
            let spelled = |stream| tails(stream).iter().fold(String::new(), |line, r| line + " " + &text(r.clone()));
            let below = |ranges: &[Range<usize>]| ranges.iter().fold(String::new(), |t, r| t + "\n" + cmd[r.clone()].trim_end_matches('\n'));
            let elsewhere = matches!(slots[run.span][Stream::In as usize], Slot::Elsewhere) && !run.owns[Stream::In as usize];
            let fed = if run.fed || elsewhere { ": | " } else { "" };
            let first_to = run.first_to.unwrap_or(run.range.end).min(run.range.end);
            let (first, last) = (text(run.range.start..first_to), text(first_to..run.range.end));
            let gap = if last.is_empty() { "" } else { " " };
            let own = below(&run.bodies);
            out.push(Covered {
                bare: format!("{fed}{first}{gap}{last}{own}"),
                with: format!(
                    "{fed}{first}{}{gap}{last}{}{}{own}{}",
                    spelled(Stream::In),
                    spelled(Stream::Out),
                    spelled(Stream::Other),
                    below(bodies)
                ),
            });
        }
        out
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — where the redirect whose operator stands at `i` begins, its
// descriptor with it, and the stream it sets; `None` for a process substitution
fn redirect_at(b: &[u8], i: usize) -> Option<(usize, Stream)> {
    if b.get(i + 1) == Some(&b'(') {
        return None;
    }
    let digits = b[..i].iter().rev().take_while(|c| c.is_ascii_digit()).count();
    let apart = |at: usize| at == 0 || b" \t\n;&|(){}<>".contains(&b[at - 1]);
    let read = b[i] == b'<';
    if b[i] != b'&' && digits > 0 && apart(i - digits) {
        let stream = match &b[i - digits..i] {
            b"0" => Stream::In,
            b"1" => Stream::Out,
            _ => Stream::Other,
        };
        return Some((i - digits, stream));
    }
    if b[i] != b'&' && i > 0 && b[i - 1] == b'}' {
        let name = b[..i - 1].iter().rev().take_while(|&&c| c.is_ascii_alphanumeric() || c == b'_').count();
        let from = i - 1 - name;
        if name > 0 && from > 0 && b[from - 1] == b'{' && apart(from - 1) {
            return Some((from - 1, Stream::Other));
        }
    }
    Some((i, if read { Stream::In } else { Stream::Out }))
}
