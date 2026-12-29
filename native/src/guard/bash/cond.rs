// spec: guard-kit/SPEC.md §The reader and its views — the words of a `[[ … ]]` whose text the shell takes whole: a
// regex and a pattern's group, each read here for the start tracker and through it for the walks
use super::{ansi_c_close, closer, live_dollar, dq_span, PAIR};

// spec: guard-kit/SPEC.md §The reader and its views — what a test's next word is, `Nothing` outside one
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Want {
    #[default]
    Nothing,
    Operand,
    Operator,
    Last,
    Pattern,
    Regex,
    Joint,
}

const UNARY: &[u8] = b"abcdefghknoprstuvwxzGLNORS";

impl Want {
    pub fn past(self, word: &[u8]) -> Want {
        match (self, word) {
            (Want::Nothing, _) => Want::Nothing,
            (Want::Operand, b"!") => Want::Operand,
            (Want::Operand, [b'-', c]) if UNARY.contains(c) => Want::Last,
            (Want::Operand, _) => Want::Operator,
            (Want::Operator, b"=~") => Want::Regex,
            (Want::Operator, b"==" | b"=" | b"!=") => Want::Pattern,
            (Want::Operator, _) => Want::Last,
            _ => Want::Joint,
        }
    }

    // spec: guard-kit/SPEC.md §The reader and its views — behind a newline a test goes on as it stood, and behind
    // an operator with its next operand
    pub fn separated(self, c: u8) -> Want {
        match self {
            Want::Nothing => Want::Nothing,
            kept if c == b'\n' => kept,
            _ => Want::Operand,
        }
    }

    pub fn within(self, inside: Want) -> Want {
        if self == Want::Nothing { self } else { inside }
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — the length of the regex that opens here; `None` where none
// does, or where a backtick or a process substitution in it leaves its end unread
pub(super) fn regex_len(s: &[u8]) -> Option<usize> {
    let mut at = 0;
    while let Some(&c) = s.get(at) {
        at = match (c, s.get(at + 1)) {
            (b'#', _) if at == 0 => return None,
            (b'\\', _) => at + PAIR,
            (b'\'', _) if live_dollar(s, at) => at + PAIR + ansi_c_close(&s[at + 1..])?,
            (b'\'', _) => at + PAIR + s[at + 1..].iter().position(|&c| c == b'\'')?,
            (b'"', _) => dq_span(s, at)?.0 + 1,
            (b'$', Some(&open @ (b'(' | b'{' | b'['))) if live_dollar(s, at + 1) => closer(s, at + 1, open)? + 1,
            (b'(', _) => closer(s, at, b'(')? + 1,
            (b'<' | b'>', Some(b'(')) => return None,
            (b' ' | b'\t' | b'\n' | b';' | b'&' | b'<' | b'>' | b')', _) => break,
            _ => at + 1,
        }
    }
    (at > 0).then(|| at.min(s.len())).filter(|&n| !s[..n].contains(&b'`'))
}
