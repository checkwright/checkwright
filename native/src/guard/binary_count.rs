// spec: guard-kit/SPEC.md §The binary-count note — a bare grep count or existence test is noted with
// the binary skip and the `-a` that defeats it; never a decision.
use super::bash::{self, Bash, Wants};
use super::host::Host;
use super::reader::Reader;
use super::text;

pub const NOTE: &str = "binary-count note: this grep may skip a file holding a NUL byte, so a 0 count or a false test can mean not read rather than absent; `-a` (`--text`) reads such a file as text.";

// spec: guard-kit/SPEC.md §The binary-count note — the short options whose argument follows them, so
// the rest of a cluster after one is that argument and never an option letter.
const TAKES_ARG: &[u8] = b"efmABCdD";

const COUNTS: &[&str] = &["--count", "--quiet", "--silent", "--files-with-matches", "--files-without-match"];

pub fn note(host: &Host, cmd: &str) -> Option<String> {
    (host.grep_binary_note != "off" && fires(cmd)).then(|| NOTE.to_string())
}

// spec: guard-kit/SPEC.md §The binary-count note — a pipeline member whose first word's whole value is
// `grep`, asking a count or an existence answer by option or by a following `wc -l`, and choosing no
// binary reading; silent where the word read declines the call.
pub(crate) fn fires(cmd: &str) -> bool {
    let Some(read) = bash::word_read(cmd) else { return false };
    let values: Vec<Vec<&str>> = read.iter().map(|ws| ws.iter().map(|w| w.value.as_str()).collect()).collect();
    let skel = bash::skeleton(cmd, Wants { sq: true, dq: true, hd: true, hdq: false });
    let mut at = 0usize;
    let members: Vec<Vec<usize>> = bash::statements(text::chomp(&skel))
        .iter()
        .map(|statement| {
            Bash.pipes(statement)
                .iter()
                .map(|_| {
                    at += 1;
                    at - 1
                })
                .collect()
        })
        .collect();
    if at != values.len() {
        return false;
    }
    members.iter().any(|pipeline| {
        pipeline.iter().enumerate().any(|(k, &i)| {
            let Some((&"grep", opts)) = values[i].split_first() else { return false };
            let (count, binary) = read_options(opts);
            !binary && (count || pipeline.get(k + 1).is_some_and(|&j| values[j] == ["wc", "-l"]))
        })
    })
}

// spec: guard-kit/SPEC.md §The binary-count note — whether the options ask a count or an existence
// answer, and whether they choose how binary input is read; `--` ends them.
fn read_options(opts: &[&str]) -> (bool, bool) {
    let (mut count, mut binary) = (false, false);
    let mut skip = false;
    for w in opts {
        if std::mem::take(&mut skip) {
            continue;
        }
        if *w == "--" {
            break;
        }
        if let Some(long) = w.strip_prefix("--") {
            count |= COUNTS.contains(w);
            binary |= long == "text" || long.starts_with("binary-files");
            continue;
        }
        let Some(cluster) = w.strip_prefix('-').filter(|c| !c.is_empty()) else { continue };
        for (k, c) in cluster.bytes().enumerate() {
            count |= matches!(c, b'c' | b'q' | b'l' | b'L');
            binary |= c == b'a';
            if TAKES_ARG.contains(&c) {
                skip = k + 1 == cluster.len();
                break;
            }
        }
    }
    (count, binary)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §The binary-count note — the firing shapes, a count by option and by a
    // following `wc -l`, under any spelling whose value is the bare word
    #[test]
    fn a_bare_count_or_existence_test_fires() {
        for cmd in [
            "grep -c ERROR app.log",
            "grep -q needle data.bin && echo hit",
            "grep --count x f",
            "grep -ic x f",
            "grep x f | wc -l",
            "grep x f | wc -l | sort",
            "grep -l x src/*",
            "grep -L x f",
            "grep --files-with-matches x f",
            "make; grep -rq 'a b' f",
            "grep -e -a -c f",
            "\"grep\" -c x f",
            "'grep' -c x f",
            "\\grep -c x f",
            "gr\"ep\" -c x f",
            "grep '-c' x f",
            "grep x f | 'wc' -l",
        ] {
            assert!(fires(cmd), "{:?}", cmd);
        }
    }

    // spec: guard-kit/SPEC.md §The binary-count note — a chosen binary reading, a word whose value is
    // not the bare `grep`, a grep that asks no count, and an option letter inside another's argument
    #[test]
    fn a_chosen_reading_or_another_spelling_is_silent() {
        for cmd in [
            "grep -ac ERROR app.log",
            "grep --binary-files=text -c x f",
            "grep --text -q x f",
            "command grep -c x f",
            "/usr/bin/grep -c x f",
            "grep -n foo f",
            "ssh host grep -c x f",
            "grep -n x f | wc -c",
            "grep -eclq f",
            "grep -m 1 x f",
            "grep -- -c f",
            "echo 'grep -c x f'",
            "grep x f; wc -l g",
        ] {
            assert!(!fires(cmd), "{:?}", cmd);
        }
    }
}
