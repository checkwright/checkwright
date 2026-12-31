// spec: guard-kit/SPEC.md §The generic ruleset — the one grant, `ro_pipeline`, and the write forms a
// read-only program declares
use super::git::{self, options};
use super::host::{landing, spellings, under, Host, Landing};
use super::plain::{Call, Segment, Word};

pub const NAME: &str = "ro_pipeline";

// spec: guard-kit/SPEC.md §The generic ruleset — a program with the options that only read: short flags,
// short options that take a value, then the long ones, `:` marking a value; none here names a file
type Reads = (&'static str, &'static str, &'static str, &'static str);

const GREP: (&str, &str, &str) = (
    "abcEFGhHiILlnoPqrsTUvwxyzZ0123456789",
    "eABCm",
    "--include: --exclude: --exclude-dir: --regexp: --after-context: --before-context: --max-count: --label: --binary-files: \
     --context --color --colour --line-number --ignore-case --no-ignore-case --invert-match --count --files-with-matches \
     --files-without-match --only-matching --quiet --silent --no-messages --no-filename --with-filename --extended-regexp \
     --fixed-strings --basic-regexp --perl-regexp --word-regexp --line-regexp --text --recursive --null --null-data \
     --byte-offset --initial-tab --line-buffered",
);

const READS: &[Reads] = &[
    ("grep", GREP.0, GREP.1, GREP.2),
    ("egrep", GREP.0, GREP.1, GREP.2),
    ("fgrep", GREP.0, GREP.1, GREP.2),
    (
        "rg",
        "acFHIilNnoPpqSsUuvwx0",
        "egtTABCmMrj",
        "--regexp: --glob: --iglob: --type: --type-not: --after-context: --before-context: --context: --max-count: \
         --max-columns: --max-depth: --replace: --color: --colors: --sort: --sortr: --threads: --files --hidden --no-ignore \
         --no-ignore-vcs --heading --no-heading --line-number --no-line-number --ignore-case --case-sensitive --smart-case \
         --files-with-matches --files-without-match --count --count-matches --only-matching --fixed-strings --word-regexp \
         --line-regexp --invert-match --multiline --pcre2 --no-messages --no-filename --with-filename --column --vimgrep \
         --json --stats --trim --text --null --passthru --quiet --pretty --no-config",
    ),
    ("head", "qvz0123456789", "nc", "--lines: --bytes: --quiet --silent --verbose --zero-terminated"),
    ("tail", "qvzfFr0123456789", "nc", "--lines: --bytes: --follow --retry --quiet --silent --verbose --zero-terminated"),
    ("cat", "nAbeEstTuv", "", "--number --number-nonblank --show-all --show-ends --show-tabs --show-nonprinting --squeeze-blank"),
    ("wc", "lcwmL", "", "--lines --bytes --chars --words --max-line-length"),
    (
        "sort",
        "nrubdfghiMVscCmzR",
        "kt",
        "--key: --field-separator: --parallel: --sort: --numeric-sort --reverse --unique --version-sort --human-numeric-sort \
         --general-numeric-sort --month-sort --ignore-case --ignore-leading-blanks --dictionary-order --stable --check --merge \
         --zero-terminated",
    ),
    ("uniq", "cduDiz", "fsw", "--skip-fields: --skip-chars: --check-chars: --count --repeated --unique --ignore-case --zero-terminated"),
    ("cut", "snz", "bcfd", "--bytes: --characters: --fields: --delimiter: --output-delimiter: --complement --only-delimited --zero-terminated"),
    ("tr", "cCdst", "", "--complement --delete --squeeze-repeats --truncate-set1"),
    ("nl", "p", "bnwsvihfdl", ""),
    ("rev", "", "", ""),
    ("tac", "br", "s", "--separator: --before --regex"),
    ("paste", "sz", "d", "--delimiters: --serial --zero-terminated"),
    ("comm", "123iz", "", "--output-delimiter: --check-order --nocheck-order --total --zero-terminated"),
    ("column", "tx", "sco", "--separator: --output-separator: --output-width: --table --fillrows"),
    (
        "diff",
        "uqbwBiyNctTspdaEZ0123456789",
        "UCWxI",
        "--exclude: --label: --width: --ignore-matching-lines: --unified --context --brief --side-by-side --new-file --text \
         --minimal --color --ignore-all-space --ignore-space-change --ignore-blank-lines --ignore-case --ignore-trailing-space \
         --strip-trailing-cr --suppress-common-lines --report-identical-files --normal",
    ),
    (
        "jq",
        "rcnseSajMCR",
        "",
        "--indent: --raw-output --compact-output --null-input --slurp --exit-status --sort-keys --ascii-output --join-output \
         --monochrome-output --color-output --raw-input --tab --seq --stream",
    ),
    (
        "ls",
        "laA1htrRSdFispngoGXUCcuxmkqQNbBv",
        "",
        "--time-style: --time: --sort: --format: --block-size: --all --almost-all --human-readable --recursive --reverse \
         --directory --size --inode --color --classify --full-time --group-directories-first --numeric-uid-gid --no-group",
    ),
    ("sed", "nEr", "e", ""),
    ("awk", "", "Fv", ""),
];

const FIND_FLAGS: &[&str] = &[
    "-print", "-print0", "-ls", "-depth", "-xdev", "-mount", "-prune", "-quit", "-empty", "-true", "-false", "-readable",
    "-writable", "-executable", "-daystart", "-nouser", "-nogroup", "-not", "-a", "-and", "-o", "-or", "!", "(", ")", ",",
];
const FIND_VALUED: &[&str] = &[
    "-name", "-iname", "-path", "-ipath", "-wholename", "-iwholename", "-regex", "-iregex", "-regextype", "-lname", "-ilname",
    "-type", "-xtype", "-size", "-mtime", "-mmin", "-atime", "-amin", "-ctime", "-cmin", "-newermt", "-maxdepth", "-mindepth",
    "-perm", "-user", "-group", "-uid", "-gid", "-links", "-inum", "-printf",
];
const FIND_PATHS: &[&str] = &["-newer", "-anewer", "-cnewer", "-samefile"];

fn kit_forms(bin: &str) -> Option<&'static str> {
    Some(match bin {
        "sort" => "-o --output --compress-program",
        "uniq" => "pos:2",
        "find" => "-delete -rm -exec -execdir -ok -okdir -fprint -fprint0 -fprintf -fls",
        "sed" => "-i --in-place",
        "rg" => "--pre --hostname-bin",
        _ if bin == "xargs" || READS.iter().any(|r| r.0 == bin) => "none",
        _ => return None,
    })
}

// spec: guard-kit/SPEC.md §The generic ruleset — the consumer's declaration, else the kit's
fn declared<'a>(consumer: &'a [(String, String)], bin: &str) -> Option<&'a str> {
    consumer.iter().find(|(k, _)| k == bin).map(|(_, v)| v.as_str()).or_else(|| kit_forms(bin))
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the forms in which a granted program writes or runs
pub fn write_forms(consumer: &[(String, String)], bin: &str) -> Option<String> {
    if bin == "find" {
        return None;
    }
    let built_in = match bin {
        "sed" | "awk" => Some("a program that writes or executes"),
        "xargs" => Some("the command it runs"),
        _ => None,
    };
    let forms: Vec<String> = declared(consumer, bin)
        .unwrap_or_default()
        .split_whitespace()
        .filter(|f| *f != "none")
        .map(|f| f.strip_prefix("pos:").map_or(f.to_string(), |n| format!("an output file as operand {n}")))
        .chain(built_in.map(String::from))
        .collect();
    (!forms.is_empty()).then(|| forms.join(", "))
}

pub fn ro_pipeline(host: &Host, call: &Call, text: &str) -> bool {
    let conf = host.confinement();
    let roots = host.roots();
    let checkout = if roots.own.is_empty() { &roots.cwd } else { &roots.own };
    let named = crate::walk::config_root().ok().flatten().unwrap_or_default();
    let bases = [checkout, &conf.home, &roots.main, &named];
    let homes = host.scratch_homes().into_iter().map(|h| host.anchored(&h)).filter(|h| !linked(h, &bases));
    let scratch: Vec<String> = homes.flat_map(|h| spellings(&h)).collect();
    let mut places: Vec<String> = [&conf.own, checkout].into_iter().filter(|p| !p.is_empty()).flat_map(|p| spellings(p)).collect();
    places.extend(scratch.iter().cloned());
    literal(text) && !call.segments.is_empty() && call.segments.iter().all(|s| granted(host, s, &places, &scratch)) && own_project(host)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the knob file read is the working directory's, so it grants
// only in a work tree of the session's own repository
fn own_project(host: &Host) -> bool {
    let common = |dir: &str| crate::walk::work_tree_at(dir, &[]).map(|t| t.common);
    let here = host.roots().cwd.as_str();
    host.project.as_deref().is_some_and(|p| p == here || common(p).is_some_and(|c| common(here) == Some(c)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — a scratch member that is a link, or stands behind one in
// the tree that holds it, is no place
fn linked(home: &str, bases: &[&String]) -> bool {
    let held = |a: &str| a == home || bases.iter().any(|b| !b.is_empty() && a != b.as_str() && under(a, b));
    let mut parts = std::path::Path::new(home).ancestors().take_while(|a| a.to_str().is_some_and(held));
    parts.any(std::path::Path::is_symlink)
}

// spec: guard-kit/SPEC.md §The generic ruleset — the whole text, judged before any of it is parsed
fn literal(text: &str) -> bool {
    if text.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\t') || !c.is_ascii() && c.is_whitespace()) {
        return false;
    }
    let mut quote = None;
    let mut starts = true;
    let mut c = text.chars().peekable();
    while let Some(ch) = c.next() {
        let next = c.peek().copied();
        match (quote, ch) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => {}
            (_, '$' | '`') => return false,
            (_, '\\') if matches!(next, None | Some('\n' | '$' | '`')) => return false,
            (_, '\\') => drop(c.next()),
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(ch),
            (None, '{' | '~') => return false,
            (None, '<') if next == Some('<') => return false,
            (None, '#') if starts => while c.next_if(|n| *n != '\n').is_some() {},
            _ => {}
        }
        starts = quote.is_none() && matches!(ch, ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>');
    }
    quote.is_none()
}

fn granted(host: &Host, seg: &Segment, places: &[String], scratch: &[String]) -> bool {
    let Some(program) = seg.words.first().filter(|_| seg.read && seg.at == 0 && seg.env.is_empty()) else { return false };
    let null = |w: &Word| w.value == "/dev/null";
    let inside = |w: &Word| null(w) || !dotted(&w.value) && seg.path(w).is_some_and(|p| within(places, &p).is_some());
    let sent = |w: &Word| !dotted(&w.value) && seg.path(w).is_some_and(|p| into_scratch(scratch, &p));
    let opens = |w: &Word, write: bool| w.shut() && if write { null(w) || sent(w) } else { inside(w) };
    let args = seg.args();
    seg.words.iter().all(Word::shut)
        && seg.dir.as_deref().is_some_and(|d| within(places, d).is_some())
        && seg.redirects.iter().all(|r| opens(&r.word, r.write))
        && match program.value.as_str() {
            "echo" | "true" => true,
            "printf" => prints(args),
            bin if !host.ro_bins.iter().any(|b| b == bin) => false,
            bin => reads_only(&host.ro_forms, bin, seg, &inside),
        }
}

fn dotted(value: &str) -> bool {
    value.split(['/', '\\']).any(|part| part == "..")
}

// spec: guard-kit/SPEC.md §The generic ruleset — a path inside one of the places as spelled and as it lands
fn within(places: &[String], path: &str) -> Option<String> {
    let held = |p: &str| places.iter().any(|root| under(p, root));
    let Landing::At(real) = landing(path) else { return None };
    (held(path) && held(&real)).then_some(real)
}

fn into_scratch(scratch: &[String], path: &str) -> bool {
    let Some(real) = within(scratch, path) else { return false };
    let git = real.split('/').any(|part| part.eq_ignore_ascii_case(".git"));
    !git && !scratch.iter().any(|h| h == path || *h == real) && untracked(path) && (path == real || untracked(&real))
}

// spec: guard-kit/SPEC.md §The generic ruleset — asked of git in the file's own directory, so another
// repository's file is found too, and no answer withholds the grant
fn untracked(path: &str) -> bool {
    let path = std::path::Path::new(path);
    let (Some(dir), Some(name)) = (path.parent().and_then(|d| d.to_str()), path.file_name().and_then(|n| n.to_str())) else { return false };
    git::ask(dir, &["--literal-pathspecs", "ls-files", "-z", "--", name]).is_some_and(|said| said.is_empty())
}

// spec: guard-kit/SPEC.md §The generic ruleset — bash's `printf` writes a variable under `-v` and `%n`
fn prints(args: &[Word]) -> bool {
    let counts = |f: &str| {
        let mut parts = f.split('%').skip(1);
        parts.any(|p| p.trim_start_matches(|c| "#'-+ 0123456789.*hjlLtz".contains(c)).starts_with('n'))
    };
    match args {
        [dashes, format, ..] if dashes.value == "--" => !counts(&format.value),
        [format, ..] => !format.value.starts_with('-') && !counts(&format.value),
        [] => true,
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the kit's table says what a program reads by, and the
// consumer's declaration only narrows it
fn reads_only(consumer: &[(String, String)], bin: &str, seg: &Segment, inside: &dyn Fn(&Word) -> bool) -> bool {
    let args = seg.args();
    let words: Vec<&str> = args.iter().map(|w| w.value.as_str()).collect();
    let own = consumer.iter().find(|(k, _)| k == bin).map(|(_, v)| v.trim());
    // spec: guard-kit/SPEC.md §The generic ruleset — a word after `--` that opens with a dash is an operand
    // no option reader names, and awk ends its options at its program
    let late = |from: Option<usize>| from.is_some_and(|n| words[n + 1..].iter().any(|w| w.starts_with('-')));
    if late(words.iter().position(|w| *w == "--")) {
        return false;
    }
    if bin == "xargs" || own.is_some_and(|f| f.is_empty() || f.split_whitespace().any(|form| meets(form, &words))) {
        return false;
    }
    if bin == "find" {
        return finds(args, inside);
    }
    let Some((_, flags, valued, long)) = READS.iter().find(|r| r.0 == bin) else {
        // spec: guard-kit/SPEC.md §The generic ruleset — a member outside the kit's table has no list of
        // options that read, so a declared form leaves it none
        let free = own == Some("none");
        let slot = |w: &Word| if w.value.starts_with('-') { free && !w.value.contains('/') } else { inside(w) };
        return own.is_some() && args.iter().all(slot);
    };
    let long: Vec<&str> = long.split_whitespace().collect();
    let mut takes: Vec<String> = valued.chars().map(|c| format!("-{c}")).collect();
    takes.extend(long.iter().filter_map(|l| l.strip_suffix(':')).map(String::from));
    let takes: Vec<&str> = takes.iter().map(String::as_str).collect();
    let o = options(args, &takes);
    let known = |f: &str| takes.contains(&f) || long.contains(&f) || !f.starts_with("--") && flags.contains(&f[1..]);
    let program = o.operands.first().and_then(|w| args.iter().position(|a| std::ptr::eq(a, *w)));
    if !o.flags.iter().all(|(f, _)| known(f)) || bin == "awk" && late(program) {
        return false;
    }
    let first = o.operands.first().map_or("", |w| w.value.as_str());
    let apart = o.has(&["-e", "--regexp", "--files"]);
    let lead = match bin {
        "tr" => return true,
        "awk" | "jq" => 1,
        "grep" | "egrep" | "fgrep" | "rg" | "sed" => usize::from(!apart),
        _ => 0,
    };
    // spec: guard-kit/SPEC.md §The generic ruleset — a getopt that stops at the first operand reads a later
    // option's value as a file, so each word from there on is judged as one
    let from = o.operands.get(lead).and_then(|w| args.iter().position(|a| std::ptr::eq(a, *w))).unwrap_or(args.len());
    let files = args[from..].iter().filter(|w| !w.value.starts_with('-'));
    files.clone().all(inside)
        && match bin {
            "sed" if apart => o.flags.iter().filter(|(f, _)| f == "-e").all(|(_, v)| v.as_deref().is_some_and(sed_reads)),
            "sed" => sed_reads(first),
            "awk" => !AWK_REACHES.iter().any(|x| first.contains(x)),
            "jq" => !JQ_REACHES.iter().any(|x| first.contains(x)),
            "uniq" => o.operands.len() < 2,
            "diff" => !files.clone().any(|w| seg.path(w).is_some_and(|p| std::path::Path::new(&p).is_dir())),
            _ => true,
        }
}

const AWK_REACHES: &[&str] = &["system", "getline", "|", ">", "@", "ENVIRON", "ARGV", "ARGC", "PROCINFO", "SYMTAB", "FUNCTAB"];
const JQ_REACHES: &[&str] = &["env", "ENV", "import", "include", "modulemeta"];

// spec: guard-kit/SPEC.md §The generic ruleset — a `find` of known tests and actions that only print
fn finds(args: &[Word], inside: &dyn Fn(&Word) -> bool) -> bool {
    let roots = args.iter().take_while(|w| !w.value.starts_with(['-', '(', '!'])).count();
    let mut rest = args[roots..].iter();
    while let Some(w) = rest.next() {
        let ok = match w.value.as_str() {
            v if FIND_FLAGS.contains(&v) => true,
            v if FIND_VALUED.contains(&v) => rest.next().is_some(),
            v if FIND_PATHS.contains(&v) => rest.next().is_some_and(inside),
            _ => false,
        };
        if !ok {
            return false;
        }
    }
    args[..roots].iter().all(inside)
}

// spec: guard-kit/SPEC.md §The generic ruleset — whether an invocation takes a declared form; a form no
// arm knows is taken
fn meets(form: &str, words: &[&str]) -> bool {
    if form == "none" {
        return false;
    }
    if let Some(n) = form.strip_prefix("pos:") {
        let operands = words.iter().filter(|w| w.len() < 2 || !w.starts_with('-')).count();
        return n.parse::<usize>().map_or(true, |n| n == 0 || operands >= n);
    }
    if let Some(long) = form.strip_prefix("--").filter(|l| !l.is_empty()) {
        return words.iter().any(|w| {
            let head = w.split('=').next().unwrap_or(w);
            head.len() > 2 && head.strip_prefix("--").is_some_and(|h| long.starts_with(h))
        });
    }
    match form.strip_prefix('-') {
        Some(c) if c.len() == 1 => words.iter().any(|w| w.starts_with('-') && !w.starts_with("--") && w.contains(c)),
        Some(c) if !c.is_empty() => words.contains(&form),
        _ => true,
    }
}

fn sed_reads(program: &str) -> bool {
    substitutes(program) || program.split(';').all(addressed)
}

fn addressed(command: &str) -> bool {
    let c = command.trim();
    let Some(addr) = c.strip_suffix(['p', 'd', 'q', '=']) else { return false };
    let line = |a: &str| a == "$" || !a.is_empty() && a.bytes().all(|b| b.is_ascii_digit());
    let addr = addr.trim_end();
    addr.is_empty() || addr.split_once(',').map_or_else(|| line(addr), |(a, b)| line(a) && line(b))
}

fn substitutes(program: &str) -> bool {
    let mut c = program.strip_prefix('s').unwrap_or("").chars();
    let Some(mark) = c.next().filter(|m| m.is_ascii_punctuation() && *m != '\\') else { return false };
    let mut parts = 0;
    let mut flags = String::new();
    let mut escaped = false;
    for ch in c {
        if ch == '\n' {
            return false;
        }
        if parts == 2 {
            flags.push(ch);
        } else if !std::mem::take(&mut escaped) {
            escaped = ch == '\\';
            parts += usize::from(ch == mark);
        }
    }
    parts == 2 && flags.chars().all(|f| f.is_ascii_digit() || matches!(f, 'g' | 'p' | 'i' | 'I'))
}

#[cfg(test)]
mod tests {
    use super::super::plain::Shell;
    use super::*;

    #[test]
    fn a_declared_form_is_met_in_each_spelling_it_takes() {
        for (form, words, met) in [
            ("none", vec!["-o"], false),
            ("-o", vec!["-uo", "x"], true),
            ("-o", vec!["--or"], false),
            ("--output", vec!["--out=x"], true),
            ("--output", vec!["--unique"], false),
            ("-exec", vec!["-exec"], true),
            ("-exec", vec!["-e"], false),
            ("pos:2", vec!["a"], false),
            ("pos:2", vec!["-", "b"], true),
            ("pos:x", vec![], true),
            ("odd", vec![], true),
        ] {
            assert_eq!(meets(form, &words), met, "{form} {words:?}");
        }
    }

    #[test]
    fn a_sed_program_is_granted_only_where_it_can_only_read() {
        for (p, ok) in [
            ("1,5p", true),
            ("$d", true),
            ("3q;4p", true),
            ("s/a/b/g2", true),
            ("s|a\\|b|c|", true),
            ("s/a/b/w x", false),
            ("s/a/b/e", false),
            ("1e rm x", false),
            ("w out", false),
            ("/x/p", false),
            ("s/a/b/;w x", false),
            ("s/a/b\nw x", false),
        ] {
            assert_eq!(sed_reads(p), ok, "{p}");
        }
    }

    #[test]
    fn the_text_is_judged_whole_before_it_is_parsed() {
        for (text, ok) in [
            ("grep 'a$b`{~' x | head -5 # it's $HOME\ncat \"a {b}\"", true),
            ("cat \"$X\"", false),
            ("echo a#$X", false),
            ("echo \"\\$X\"", false),
            ("echo `x`", false),
            ("cat a\\\nb", false),
            ("cat <<'E'\nx\nE", false),
            ("cat {a,b}", false),
            ("cat ~/x", false),
            ("echo a\r# ; x", false),
            ("cat a\u{a0}b", false),
            ("cat a\u{0}", false),
            ("echo 'x", false),
        ] {
            assert_eq!(literal(text), ok, "{text:?}");
        }
    }

    #[test]
    fn an_invocation_is_granted_by_the_options_it_may_take() {
        let forms = [("own", "none"), ("some", "-o"), ("odd", ""), ("cat", "-n")].map(|(k, v)| (k.to_string(), v.to_string()));
        for (text, ok) in [
            ("grep -rn -A3 --include='*.rs' /x src", true),
            ("grep x src -e /etc/x", false),
            ("grep --inc=x y src", false),
            ("grep -f a b", false),
            ("grep -R x src", false),
            ("rg --files src", true),
            ("rg --files /src", false),
            ("rg --hostname-bin x y", false),
            ("rg -z x y", false),
            ("sort -t: -k2,2 a", true),
            ("sort -T /tmp a", false),
            ("diff -l a b", false),
            ("diff -r a b", false),
            ("uniq -f 1 a", true),
            ("uniq a b", false),
            ("jq -r '.a[0]' a", true),
            ("jq -n env", false),
            ("jq -n '$ENV.X'", false),
            ("awk -F: '{print $1}' a", true),
            ("awk 'BEGIN{print ENVIRON[1]}'", false),
            ("awk -f a", false),
            ("awk 1 a", true),
            ("awk 1 -v /etc/x", false),
            ("awk -v x=1 1 a -v y=2", false),
            ("cat -- a", true),
            ("cat -- -link", false),
            ("own -- -link", false),
            ("find -- -link", false),
            ("awk '{print > \"x\"}' a", false),
            ("awk '{system(1)}' a", false),
            ("awk '@load \"x\"' a", false),
            ("sed -ne 1p -e 2p a", true),
            ("sed -n 1p a", true),
            ("sed -ni 1p a", false),
            ("find a -name '*.x' -o -newer b -printf %p", true),
            ("find a -newer /b", false),
            ("find a -rm", false),
            ("find -L a", false),
            ("find -name x /etc", false),
            ("own -x --y a", true),
            ("own --y=/a", false),
            ("some a", true),
            ("some -x a", false),
            ("odd a", false),
            ("new a", false),
            ("cat -A a", true),
            ("cat -n a", false),
            ("xargs cat", false),
        ] {
            let call = Call::read(text, Shell::Bash, "/w", None);
            let seg = &call.segments[0];
            // path-dialect-exempt: a word of this table, never a path of the host
            let inside = |w: &Word| !w.value.starts_with('/');
            assert_eq!(reads_only(&forms, &seg.program, seg, &inside), ok, "{text}");
        }
        for (text, ok) in [("printf '%s\\n' a", true), ("printf -v x a", false), ("printf -- %5n x", false), ("printf %ln x", false)] {
            assert_eq!(prints(Call::read(text, Shell::Bash, "/w", None).segments[0].args()), ok, "{text}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_scratch_member_behind_a_link_is_no_place() {
        let d = crate::scratch::temp(format!("checkwright-grant-linked.{}", std::process::id()));
        std::fs::create_dir_all(d.join("in/real")).expect("mkdir");
        std::os::unix::fs::symlink("/etc", d.join("in/out")).expect("link");
        std::os::unix::fs::symlink("in", d.join("to")).expect("link");
        let at = |p: &str| crate::walk::child(&d, p).display().to_string();
        let (base, through) = (at("in"), at("to"));
        for (home, base, want) in [
            (at("in/real"), &base, false),
            (at("in/new"), &base, false),
            (at("in/out"), &base, true),
            (at("in/out/x"), &base, true),
            (at("in/out/x"), &String::new(), false),
            (at("to/real"), &through, false),
            (at("to"), &base, true),
        ] {
            assert_eq!(linked(&home, &[base]), want, "{home}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_path_is_inside_as_spelled_and_as_it_lands() {
        let d = crate::scratch::temp(format!("checkwright-grant-within.{}", std::process::id()));
        std::fs::create_dir_all(d.join("in")).expect("mkdir");
        std::os::unix::fs::symlink("/etc", d.join("in/out")).expect("link");
        let at = |p: &str| crate::walk::child(&d, p).display().to_string();
        let places = spellings(&at("in"));
        assert!(within(&places, &at("in/new")).is_some());
        assert!(within(&places, &at("in/out/passwd")).is_none() && within(&places, &at("inner")).is_none());
    }
}
