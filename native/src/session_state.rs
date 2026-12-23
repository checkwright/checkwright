// spec: context-kit/SPEC.md §The session state format — the one writer and reader of a state line,
// the cut that shortens a reading, and the answer that closes one.

pub const AGENT: &str = "agent";
pub const JOB: &str = "job";
pub const WORK: &str = "work";
pub const DUTY: &str = "duty";
pub const UNSURE: &str = "unsure";
pub const ASK: &str = "ask";
pub const NOTE: &str = "note";
pub const FACT: &str = "fact";
pub const STATE: &str = "state";
pub const CLEAR: &str = "clear";

pub const NOTHING: &str = "-";
const NONE: &str = "none";

// spec: context-kit/SPEC.md §The session state format — the table's order; the empty place is any kind
// the table does not hold, the last of those that answer no
const ORDER: &[&str] = &[AGENT, JOB, WORK, DUTY, UNSURE, ASK, "", NOTE, FACT, STATE];
const UNKNOWN: usize = 6;

// spec: context-kit/SPEC.md §The session state format — one line, every field held in its escaped
// spelling, so what a command printed is printed again as it stood
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub kind: String,
    pub subject: String,
    pub value: String,
    pub source: String,
    pub time: String,
}

impl Line {
    pub fn new(kind: &str, subject: &str, value: &str, source: &str, time: &str) -> Line {
        Line::held(kind, &escape(subject.as_bytes()), &escape(value.as_bytes()), source, time)
    }

    // spec: context-kit/SPEC.md §The session state format — for a subject or value built from pieces
    // already escaped
    pub fn held(kind: &str, subject: &str, value: &str, source: &str, time: &str) -> Line {
        let field = |s: &str| if s.is_empty() { NOTHING.to_string() } else { s.to_string() };
        Line {
            kind: kind.to_string(),
            subject: field(subject),
            value: field(value),
            source: field(&escape(source.as_bytes())),
            time: field(time),
        }
    }

    pub fn render(&self) -> String {
        [&self.kind, &self.subject, &self.value, &self.source, &self.time].map(String::as_str).join("\t") + "\n"
    }

    fn rank(&self) -> usize {
        ORDER.iter().position(|k| *k == self.kind).unwrap_or(UNKNOWN)
    }

    pub fn blocks(&self, answered: &[String]) -> bool {
        self.rank() <= UNKNOWN && !(self.kind == ASK && answered.contains(&self.subject))
    }
}

// spec: context-kit/SPEC.md §The session state format — the field escapes, over bytes, so a path that
// is not UTF-8 has a spelling
pub fn escape(mut field: &[u8]) -> String {
    let mut out = String::new();
    loop {
        let (good, bad) = match std::str::from_utf8(field) {
            Ok(_) => (field, 0),
            Err(e) => (&field[..e.valid_up_to()], e.error_len().unwrap_or(field.len() - e.valid_up_to())),
        };
        for c in std::str::from_utf8(good).unwrap_or_default().chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '\t' => out.push_str("\\t"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                c if c.is_control() => hex(&mut out, c.encode_utf8(&mut [0; 4]).as_bytes()),
                c => out.push(c),
            }
        }
        if bad == 0 {
            return out;
        }
        hex(&mut out, &field[good.len()..good.len() + bad]);
        field = &field[good.len() + bad..];
    }
}

fn hex(out: &mut String, bytes: &[u8]) {
    for b in bytes {
        out.push_str(&format!("\\x{:02x}", b));
    }
}

// spec: context-kit/SPEC.md §The session state format — what is wrong with a field, none where it reads
fn fault(field: &str) -> Option<&'static str> {
    if field.is_empty() {
        return Some("an empty field");
    }
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        if c.is_control() {
            return Some("a control character that is not escaped");
        }
        if c != '\\' {
            continue;
        }
        let known = match chars.next() {
            Some('\\' | 't' | 'n' | 'r') => true,
            Some('x') => (0..2).all(|_| chars.next().is_some_and(|h| h.is_ascii_hexdigit())),
            _ => false,
        };
        if !known {
            return Some("a backslash pair that is no escape");
        }
    }
    None
}

// spec: context-kit/SPEC.md §The session state format — UTC to the second, or the mark of a field with
// nothing to say
fn timed(time: &str) -> bool {
    let shape = b"0000-00-00T00:00:00Z";
    time == NOTHING
        || (time.len() == shape.len()
            && time.bytes().zip(shape).all(|(b, s)| if *s == b'0' { b.is_ascii_digit() } else { b == *s })
            && crate::queue::is_calendar_date(&time[..10])
            && &time[11..13] < "24"
            && &time[14..16] < "60"
            && &time[17..19] <= "60")
}

#[derive(Debug, Default, PartialEq)]
pub struct Parsed {
    pub lines: Vec<Line>,
    // spec: context-kit/SPEC.md §The clear verdict — each malformed line, numbered from one, and why
    pub faults: Vec<(usize, String)>,
}

pub fn parse(text: &[u8]) -> Parsed {
    let text = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text);
    let mut out = Parsed::default();
    for (n, raw) in text.split_inclusive(|b| *b == b'\n').enumerate() {
        match line(raw) {
            Ok(l) => out.lines.push(l),
            Err(why) => out.faults.push((n + 1, why)),
        }
    }
    out
}

fn line(raw: &[u8]) -> Result<Line, String> {
    let raw = raw.strip_suffix(b"\n").ok_or("no newline at its end")?;
    let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
    let text = std::str::from_utf8(raw).map_err(|_| "a byte that is not UTF-8")?;
    let fields: Vec<&str> = text.split('\t').collect();
    let [kind, subject, value, source, time] = fields[..] else {
        return Err(format!("{} fields, not 5", fields.len()));
    };
    if let Some(why) = fields.iter().find_map(|f| fault(f)) {
        return Err(why.to_string());
    }
    if !timed(time) {
        return Err("a time that is not UTC to the second".to_string());
    }
    if kind == STATE && (subject, value) != (NONE, NOTHING) {
        return Err("a state line that does not read none".to_string());
    }
    Ok(Line { kind: kind.into(), subject: subject.into(), value: value.into(), source: source.into(), time: time.into() })
}

// spec: context-kit/SPEC.md §The session state format — blocking lines first, in the table's order,
// each kind's own lines in the order they were read
pub fn sorted(mut lines: Vec<Line>) -> Vec<Line> {
    lines.sort_by_key(Line::rank);
    lines
}

pub fn render(lines: &[Line]) -> String {
    lines.iter().map(Line::render).collect()
}

fn size(lines: &[Line]) -> usize {
    lines.iter().map(|l| l.render().len()).sum()
}

// spec: context-kit/SPEC.md §The session state format — the cut: facts from the end, counted in one
// fact, then any other kind from the end, counted in one `unsure` naming the producer
pub fn cut(lines: Vec<Line>, limit: usize, producer: &str, time: &str) -> Vec<Line> {
    let lines = sorted(lines);
    if size(&lines) <= limit {
        return lines;
    }
    let (mut facts, mut others): (Vec<Line>, Vec<Line>) = lines.into_iter().partition(|l| l.kind == FACT);
    let (mut counted, mut gone) = (Vec::new(), 0);
    while size(&facts) + size(&others) + size(&counted) > limit && facts.pop().is_some() {
        gone += 1;
        counted = vec![Line::new(FACT, "cut", &format!("{} fact lines cut", gone), producer, time)];
    }
    facts.append(&mut counted);
    let (mut lost, mut dropped) = (Vec::new(), 0);
    while size(&facts) + size(&others) + size(&lost) > limit && others.pop().is_some() {
        dropped += 1;
        let value = format!("{} lines of {} do not fit in {} bytes", dropped, producer, limit);
        lost = vec![Line::new(UNSURE, "cut", &value, producer, time)];
    }
    others.append(&mut lost);
    others.append(&mut facts);
    sorted(others)
}

pub struct Answer {
    pub yes: bool,
    pub line: Line,
}

// spec: context-kit/SPEC.md §The session state format — the last line, its reason the first blocking
// line's kind, subject and value, over lines already in their printed order
pub fn answer(lines: &[Line], answered: &[String], source: &str, time: &str) -> Answer {
    let mut blocking = lines.iter().filter(|l| l.blocks(answered));
    let Some(first) = blocking.next() else {
        let reason = match answered {
            [] => "nothing open".to_string(),
            some => format!("nothing open; answered: {}", some.join(", ")),
        };
        return Answer { yes: true, line: Line::held(CLEAR, "yes", &reason, source, time) };
    };
    let more = match blocking.count() {
        0 => String::new(),
        n => format!(", and {} more", n),
    };
    let reason = format!("{} {}: {}{}", first.kind, first.subject, first.value, more);
    let mut line = Line::held(CLEAR, "no", &reason, "", time);
    line.source = first.source.clone();
    Answer { yes: false, line }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "2026-01-31T14:05:09Z";

    fn l(kind: &str, subject: &str) -> Line {
        Line::new(kind, subject, "v", "s", AT)
    }

    fn one(text: &str) -> Result<Line, String> {
        let p = parse(text.as_bytes());
        match (&p.lines[..], &p.faults[..]) {
            ([l], []) => Ok(l.clone()),
            ([], [(1, why)]) => Err(why.clone()),
            _ => panic!("{:?} is not one line", p),
        }
    }

    #[test]
    fn every_escape_is_written_and_reads_back_as_itself() {
        assert_eq!(escape(b"a\\b\tc\nd\re\x07f\xffg"), "a\\\\b\\tc\\nd\\re\\x07f\\xffg");
        assert_eq!(escape("\u{85}\u{e9}".as_bytes()), "\\xc2\\x85\u{e9}");
        assert_eq!(escape(b"cut \xe2\x82"), "cut \\xe2\\x82");
        let written = Line::new(NOTE, "n\\1", "tab\there", "the user", AT);
        assert_eq!(one(&written.render()), Ok(written));
        for subject in ["a\\qb", "a\\x1", "a\\", "a\u{7}", "\\xg0"] {
            assert!(one(&format!("note\t{}\tv\ts\t{}\n", subject, AT)).is_err(), "{:?} must not read", subject);
        }
        assert_eq!(Line::new(FACT, "", "", "", "").render(), "fact\t-\t-\t-\t-\n");
    }

    #[test]
    fn a_malformed_line_is_named_and_the_others_still_read() {
        for bad in [
            format!("note\t\tv\ts\t{}\n", AT),
            format!("note\tv\ts\t{}\n", AT),
            format!("note\ta\tv\ts\t{}\textra\n", AT),
            "note\ta\tv\ts\tyesterday\n".to_string(),
            "note\ta\tv\ts\t2026-01-31T24:05:09Z\n".to_string(),
            "note\ta\tv\ts\t2026-13-31T14:05:09Z\n".to_string(),
            "note\ta\tv\ts\t2026-01-31T14:05:09+00:00\n".to_string(),
            format!("note\ta\tv\ts\t{}", AT),
            "\n".to_string(),
            format!("state\tall\t-\ts\t{}\n", AT),
        ] {
            assert!(one(&bad).is_err(), "{:?} must not read", bad);
        }
        assert!(one("note\ta\tv\ts\t-\n").is_ok(), "a time with nothing to say");
        let p = parse(format!("fact\ta\tv\ts\t{}\nbroken\nfact\tb\tw\ts\t{}\n", AT, AT).as_bytes());
        assert_eq!((p.lines.len(), p.faults[0].0), (2, 2));
        assert_eq!(parse(b"fact\ta\t\xff\ts\t-\n").faults.len(), 1, "a raw byte that is not UTF-8");
        assert_eq!(parse(b""), Parsed::default());
    }

    #[test]
    fn a_carriage_return_and_a_byte_order_mark_are_dropped_once() {
        let p = parse(format!("\u{feff}fact\ta\tv\ts\t{}\r\nfact\tb\tv\ts\t{}\r\n", AT, AT).as_bytes());
        assert_eq!(p.lines, vec![l(FACT, "a"), l(FACT, "b")]);
        assert_eq!(parse(format!("fact\ta\tv\ts\t{}\r\r\n", AT).as_bytes()).faults.len(), 1);
    }

    #[test]
    fn an_unknown_kind_answers_no_and_prints_with_the_blocking_lines() {
        let lines = sorted(vec![l(FACT, "f"), l("omen", "o"), l(ASK, "chat")]);
        assert_eq!(lines.iter().map(|l| l.kind.as_str()).collect::<Vec<_>>(), [ASK, "omen", FACT]);
        let a = answer(&lines, &["chat".to_string()], "session", AT);
        assert!(!a.yes);
        assert_eq!(a.line.value, "omen o: v");
    }

    #[test]
    fn the_answer_names_the_first_blocking_line_and_counts_the_rest() {
        let lines = sorted(vec![l(ASK, "chat"), l(WORK, "."), l(AGENT, "a1"), l(FACT, "f")]);
        let a = answer(&lines, &[], "session", AT);
        assert_eq!(a.line.render(), format!("clear\tno\tagent a1: v, and 2 more\ts\t{}\n", AT));
        let quiet = answer(&[l(ASK, "chat"), l(FACT, "f")], &["chat".to_string()], "session", AT);
        assert_eq!(quiet.line.render(), format!("clear\tyes\tnothing open; answered: chat\tsession\t{}\n", AT));
        for kind in [AGENT, JOB, WORK, DUTY, UNSURE, ASK] {
            assert!(l(kind, "x").blocks(&[]), "{}", kind);
        }
        for kind in [NOTE, FACT, STATE] {
            assert!(!l(kind, "x").blocks(&[]), "{}", kind);
        }
        assert!(l(WORK, "x").blocks(&["x".to_string()]), "an answer settles an ask alone");
    }

    #[test]
    fn facts_go_first_and_one_line_counts_them() {
        let facts: Vec<Line> = (0..9).map(|n| l(FACT, &format!("f{}", n))).collect();
        assert_eq!(cut(facts.clone(), 10_000, "p", AT), facts);
        let kept = cut(facts, 120, "p", AT);
        assert!(size(&kept) <= 120);
        let last = kept.last().expect("a line");
        assert_eq!((last.kind.as_str(), last.subject.as_str()), (FACT, "cut"));
        assert_eq!(last.value, format!("{} fact lines cut", 9 - (kept.len() - 1)));
        assert_eq!(kept[0].subject, "f0", "a fact goes from the end");
    }

    #[test]
    fn a_blocking_line_is_never_cut_for_a_fact_nor_without_an_unsure() {
        let mut lines: Vec<Line> = (0..3).map(|n| l(WORK, &format!("w{}", n))).collect();
        lines.extend((0..9).map(|n| l(FACT, &format!("f{}", n))));
        let kept = cut(lines.clone(), 170, "p", AT);
        assert_eq!(kept.iter().filter(|l| l.kind == WORK).count(), 3);
        assert!(kept.iter().all(|l| l.kind != UNSURE));
        assert_eq!(kept.last().map(|l| l.value.as_str()), Some("9 fact lines cut"));
        lines.extend((3..20).map(|n| l(WORK, &format!("w{}", n))));
        let kept = cut(lines, 300, "p", AT);
        assert!(size(&kept) <= 300);
        let works = kept.iter().filter(|l| l.kind == WORK).count();
        let lost: Vec<&Line> = kept.iter().filter(|l| l.kind == UNSURE).collect();
        assert_eq!(lost.len(), 1);
        assert_eq!(lost[0].value, format!("{} lines of p do not fit in 300 bytes", 20 - works));
        assert!(!answer(&kept, &[], "session", AT).yes);
    }
}
