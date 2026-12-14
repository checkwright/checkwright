// spec: canon-kit/SPEC.md §check-command-liveness — a command named in an inline code span of the
// declared prose still resolves against the resolvers the consumer selects
use crate::exit::Fault;
use crate::programs::Program;
use crate::spec;
use crate::walk;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

const GLOBS_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_GLOBS";
const EXCLUDE_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_EXCLUDE";
const FILE_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_VERBS_FILE";
const CMD_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_VERBS_CMD";
const TIMEOUT_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT";
const PATH_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_PATH";
const SCRIPT_DIRS_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS";
const FLAGS_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_FLAGS";
const FLAG_ROOT_KNOB: &str = "CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT";
const VALVE: &str = "command-liveness-exempt:";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-command-liveness: {}", e);
            e.status()
        }
    }
}

// spec: canon-kit/SPEC.md §check-command-liveness — the verb tree: every line a path, and every
// prefix of a line a path too; a placeholder marks the path before it as taking an operand
#[derive(Default)]
pub(crate) struct Node {
    pub(crate) children: BTreeMap<String, Node>,
    operand: bool,
}

// spec: canon-kit/SPEC.md §check-command-liveness — the placeholder spelling the verb source and the
// span share: a token wrapped in `<…>`, `[…]` or `{…}`
fn is_placeholder(t: &str) -> bool {
    let b = t.as_bytes();
    b.len() >= 2 && matches!((b[0], b[b.len() - 1]), (b'<', b'>') | (b'[', b']') | (b'{', b'}'))
}

fn parse_verbs(text: &str) -> Result<Node, String> {
    let mut root = Node::default();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let mut n = &mut root;
        for (k, tok) in t.split_whitespace().enumerate() {
            if is_placeholder(tok) {
                if k == 0 {
                    return Err(format!("line {} `{}` opens with a placeholder, which marks no path", i + 1, t));
                }
                n.operand = true;
                break;
            }
            n = n.children.entry(tok.to_string()).or_default();
        }
    }
    Ok(root)
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Off,
    Multi,
    All,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Mode::Off => "off",
            Mode::Multi => "multi",
            Mode::All => "all",
        }
    }
}

// spec: canon-kit/SPEC.md §check-command-liveness — one verb source or none; a source declaring no
// path is a broken generator's silence, never an empty tree
pub(crate) fn load_verbs(root: &str) -> Result<(Node, String), Fault> {
    let file = walk::knob_scalar(FILE_KNOB).map_err(Fault::refused)?;
    // spec: canon-kit/SPEC.md §check-command-liveness — an argv of empty elements only is no command,
    // as the knob table reads it; any other is spawned as it stands, an empty element included
    let mut argv: Vec<String> = spec::command(CMD_KNOB).map_err(Fault::refused)?;
    if argv.iter().all(String::is_empty) {
        argv.clear();
    }
    let (text, label) = if !file.is_empty() {
        let bytes = std::fs::read(Path::new(root).join(&file))
            .map_err(|e| Fault::input(format!("{} = '{}': cannot read the verb list: {}", FILE_KNOB, file, e)))?;
        let text = String::from_utf8(bytes)
            .map_err(|_| Fault::input(format!("{} = '{}': the verb list is not UTF-8", FILE_KNOB, file)))?;
        (text, format!("list {}", file))
    } else if let Some((program, rest)) = argv.split_first() {
        let raw = walk::knob_scalar(TIMEOUT_KNOB).map_err(Fault::refused)?;
        let secs: u64 = spec::knob_int(TIMEOUT_KNOB, &raw)?;
        let args: Vec<&str> = rest.iter().map(String::as_str).collect();
        let prog = Program::consumer("CANON_KIT_COMMAND_LIVENESS_VERBS_CMD", program.as_str());
        let done = crate::proc::run_bounded_capture(&prog, &args, secs, &[], Some(Path::new(root)))
            .map_err(|e| Fault::tool(format!("{}: {}", CMD_KNOB, e)))?;
        let Some((code, bytes)) = done else {
            return Err(Fault::tool(format!(
                "{}: {} outlived its {}-second bound ({}) and was killed — treating as failure (not clean)",
                CMD_KNOB, prog, secs, TIMEOUT_KNOB
            )));
        };
        if code != 0 {
            return Err(Fault::tool(format!(
                "{}: {} exited {} — the verb tree could not be read; treating as failure (not clean)",
                CMD_KNOB, prog, code
            )));
        }
        let text = String::from_utf8(bytes)
            .map_err(|_| Fault::input(format!("{}: {} printed output that is not UTF-8", CMD_KNOB, prog)))?;
        (text, format!("command {}", program))
    } else {
        return Ok((Node::default(), "no verb source".to_string()));
    };
    let tree = parse_verbs(&text).map_err(|why| {
        Fault::input(format!("the {} {} — a broken generator's output; treating as failure (not clean)", label, why))
    })?;
    if tree.children.is_empty() {
        return Err(Fault::input(format!(
            "the {} declares no verb path — a generator that broke prints nothing; treating as failure (not clean)",
            label
        )));
    }
    Ok((tree, label))
}

// spec: canon-kit/SPEC.md §check-command-liveness — headings, table rows and list items each open
// their own block, and generated regions are held out with the valve's lines
#[derive(Default)]
struct BlockSink {
    held: HashSet<usize>,
    in_gen: bool,
    blocks: Vec<Vec<(usize, String)>>,
}

impl BlockSink {
    fn close(&mut self, cur: &mut Vec<(usize, String)>) {
        if !cur.is_empty() {
            self.blocks.push(std::mem::take(cur));
        }
    }
}

impl spec::ProseSink for BlockSink {
    fn on_line(&mut self, _file: &str, fnr: usize, raw: &str) {
        if spec::is_gen_marker(raw, ":begin") {
            self.in_gen = true;
        }
        if self.in_gen {
            self.held.insert(fnr);
        }
        if spec::is_gen_marker(raw, ":end") {
            self.in_gen = false;
            self.held.insert(fnr);
        }
    }

    fn on_pflush(&mut self, _file: &str, para: &spec::Para) {
        let mut cur: Vec<(usize, String)> = Vec::new();
        let mut depth = 0;
        for (k, line) in para.line.iter().enumerate() {
            let fnr = para.fnr[k];
            if self.held.contains(&fnr) {
                self.close(&mut cur);
                continue;
            }
            let (d, line) = unquoted(line);
            if d != depth {
                self.close(&mut cur);
                depth = d;
            }
            if d > 0 && line.trim().is_empty() {
                self.close(&mut cur);
                continue;
            }
            let single = spec::prose_heading_level(line) > 0 || spec::is_table_row(line);
            if single || spec::is_list_item(line) || paren_item(line) {
                self.close(&mut cur);
            }
            cur.push((fnr, line.to_string()));
            if single {
                self.close(&mut cur);
            }
        }
        self.close(&mut cur);
    }
}

// spec: canon-kit/SPEC.md §check-command-liveness — a line's blockquote markers are container
// syntax, so a span wrapped inside a quote joins without them; a marker indented past
// MARKER_INDENT spaces is no marker, and the depth is the count stripped
const MARKER_INDENT: usize = 3;

pub(crate) fn unquoted(line: &str) -> (usize, &str) {
    let mut rest = line;
    let mut depth = 0;
    loop {
        let pad = rest.bytes().take_while(|&c| c == b' ').count();
        match rest[pad..].strip_prefix('>') {
            Some(r) if pad <= MARKER_INDENT => {
                rest = r.strip_prefix(' ').unwrap_or(r);
                depth += 1;
            }
            _ => break,
        }
    }
    (depth, if depth > 0 { rest } else { line })
}

// spec: canon-kit/SPEC.md §check-command-liveness — an ordered item opens on `1)` as on `1.`
pub(crate) fn paren_item(line: &str) -> bool {
    let t = line.trim_start_matches([' ', '\t']).as_bytes();
    let digits = t.iter().take_while(|c| c.is_ascii_digit()).count();
    digits > 0 && t.get(digits) == Some(&b')') && matches!(t.get(digits + 1), Some(b' ' | b'\t'))
}

fn run_len(b: &[u8], i: usize) -> usize {
    b[i..].iter().take_while(|&&c| c == b'`').count()
}

fn find(b: &[u8], from: usize, pat: &[u8]) -> Option<usize> {
    b.get(from..)?.windows(pat.len()).position(|w| w == pat).map(|o| from + o)
}

// spec: canon-kit/SPEC.md §check-command-liveness — CommonMark inline code spans: a backtick run
// closed by the next run of its own length, an escaped backtick literal, and an inline HTML comment
// unread; each span is its opening offset and its content
fn spans(text: &str) -> Vec<(usize, &str)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            b'<' if b[i..].starts_with(b"<!--") => match find(b, i + 4, b"-->") {
                Some(e) => i = e + 3,
                None => i += 4,
            },
            b'`' => {
                let n = run_len(b, i);
                let mut j = i + n;
                let mut close = None;
                while j < b.len() {
                    if b[j] == b'`' {
                        let m = run_len(b, j);
                        if m == n {
                            close = Some(j);
                            break;
                        }
                        j += m;
                    } else {
                        j += 1;
                    }
                }
                match close {
                    Some(j) => {
                        out.push((i, &text[i + n..j]));
                        i = j + n;
                    }
                    None => i += n,
                }
            }
            _ => i += 1,
        }
    }
    out
}

pub(crate) fn is_assignment(t: &str) -> bool {
    let Some((name, _)) = t.split_once('=') else {
        return false;
    };
    let b = name.as_bytes();
    !b.is_empty() && (b[0].is_ascii_alphabetic() || b[0] == b'_') && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

// spec: canon-kit/SPEC.md §check-command-liveness — ASCII letters, digits, `_` and `-`, not opening
// with `-`
fn is_word(t: &str) -> bool {
    !t.is_empty() && !t.starts_with('-') && t.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

// spec: canon-kit/SPEC.md §check-command-liveness — lowercase ASCII letters, digits, `+` and `-`,
// opening with a letter or digit, then any dot-led digit runs
fn program_shaped(t: &str) -> bool {
    let (head, tail) = t.split_once('.').map_or((t, None), |(h, r)| (h, Some(r)));
    let hb = head.as_bytes();
    let head_ok = !hb.is_empty()
        && (hb[0].is_ascii_lowercase() || hb[0].is_ascii_digit())
        && hb.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'+' || *c == b'-');
    head_ok && tail.map_or(true, |r| r.split('.').all(|d| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit())))
}

enum Read {
    Unread,
    Tree(Option<String>),
    Flag(Option<String>),
    Path(Option<String>),
}

struct Arms<'a> {
    tree: &'a Node,
    mode: Mode,
    flags: Flags,
    flag_root: Option<&'a str>,
    on_path: &'a dyn Fn(&str) -> bool,
    scripts: &'a Scripts,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Flags {
    Off,
    Closed,
}

impl Flags {
    fn name(self) -> &'static str {
        match self {
            Flags::Off => "off",
            Flags::Closed => "closed",
        }
    }
}

// spec: canon-kit/SPEC.md §Layout and configuration — the flag mode is validated by the kit's knob
// table before a gate reads it, so an unknown one here is a validator bug
pub(crate) fn flag_mode() -> Result<Flags, Fault> {
    match walk::knob_scalar(FLAGS_KNOB).map_err(Fault::refused)?.as_str() {
        "off" => Ok(Flags::Off),
        "closed" => Ok(Flags::Closed),
        m => Err(Fault::refused(format!("{} is '{}', not off|closed despite table validation", FLAGS_KNOB, m))),
    }
}

// spec: canon-kit/SPEC.md §check-command-liveness — a flag is `-` or `--`, an ASCII letter, then
// letters, digits, `-` and `_`, read with any trailing `=value` dropped
fn flag_name(t: &str) -> Option<&str> {
    let name = t.split_once('=').map_or(t, |(n, _)| n);
    let body = name.strip_prefix("--").or_else(|| name.strip_prefix('-'))?;
    let b = body.as_bytes();
    let shaped = !b.is_empty()
        && b[0].is_ascii_alphabetic()
        && b.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'));
    shaped.then_some(name)
}

// spec: canon-kit/SPEC.md §check-command-liveness — a shell operator is a control operator or a
// redirection, a leading file-descriptor number allowed
fn shell_operator(t: &str) -> bool {
    let r = t.trim_start_matches(|c: char| c.is_ascii_digit());
    !is_placeholder(t) && (r.starts_with(['>', '<']) || (!r.is_empty() && r.chars().all(|c| "|&;()".contains(c))))
}

fn has_verbs(node: &Node) -> bool {
    node.children.keys().any(|k| flag_name(k).is_none())
}

// spec: canon-kit/SPEC.md §check-command-liveness — the walk under the consumer's flag mode, the
// same walk §check-procedure-declaration's arm D takes
pub(crate) fn walk_tree(tree: &Node, toks: &[&str], flags: Flags) -> Option<String> {
    match flags {
        Flags::Off => walk_open(tree, toks),
        Flags::Closed => walk_closed(tree, toks),
    }
}

// spec: canon-kit/SPEC.md §check-command-liveness — under `closed` a path's verbs are its children
// that are not flags and its flags the children that are; the walk reads past a leaf and an operand,
// holding each later flag to the deepest path, until a shell operator or `--` alone
fn walk_closed(tree: &Node, toks: &[&str]) -> Option<String> {
    let mut node = tree.children.get(toks[0])?;
    let mut path: Vec<&str> = vec![toks[0]];
    let mut descending = true;
    let mut rest = toks[1..].iter();
    while let Some(&t) = rest.next() {
        if t == "--" || shell_operator(t) {
            return None;
        }
        if let Some(f) = flag_name(t) {
            match node.children.get(f) {
                Some(n) if !n.children.is_empty() => {
                    node = n;
                    path.push(f);
                    descending = true;
                }
                Some(n) => {
                    if n.operand && !t.contains('=') {
                        rest.next();
                    }
                }
                None => {
                    let takes: Vec<&str> = node.children.keys().map(String::as_str).filter(|k| flag_name(k).is_some()).collect();
                    let takes = if takes.is_empty() { "it takes none".to_string() } else { format!("its flags: {}", takes.join(", ")) };
                    return Some(format!("`{}` takes no flag `{}` ({})", path.join(" "), f, takes));
                }
            }
            continue;
        }
        if !descending {
            continue;
        }
        if let Some(n) = node.children.get(t) {
            node = n;
            path.push(t);
            continue;
        }
        if !has_verbs(node) || node.operand || is_placeholder(t) || !is_word(t) {
            descending = false;
            continue;
        }
        let verbs: Vec<&str> = node.children.keys().map(String::as_str).filter(|k| flag_name(k).is_none()).collect();
        return Some(format!("`{}` has no verb `{}` (its verbs: {})", path.join(" "), t, verbs.join(", ")));
    }
    None
}

// spec: canon-kit/SPEC.md §check-command-liveness — the walk descends while a token names a child;
// a word naming none reds unless the path is marked, and any other token, a leaf or the span's end
// resolves
fn walk_open(tree: &Node, toks: &[&str]) -> Option<String> {
    let mut node = tree.children.get(toks[0])?;
    let mut path: Vec<&str> = vec![toks[0]];
    for t in &toks[1..] {
        if node.children.is_empty() {
            return None;
        }
        if let Some(n) = node.children.get(*t) {
            node = n;
            path.push(t);
            continue;
        }
        if node.operand || is_placeholder(t) || !is_word(t) {
            return None;
        }
        let verbs: Vec<&str> = node.children.keys().map(String::as_str).collect();
        return Some(format!("`{}` has no verb `{}` (its verbs: {})", path.join(" "), t, verbs.join(", ")));
    }
    None
}

fn classify(content: &str, arms: &Arms) -> Read {
    let (tree, mode, on_path) = (arms.tree, arms.mode, arms.on_path);
    let toks: Vec<&str> = content.split_whitespace().skip_while(|t| is_assignment(t)).collect();
    let Some(first) = toks.first() else {
        return Read::Unread;
    };
    // spec: canon-kit/SPEC.md §check-command-liveness — the flag-root arm walks a flag-led span as
    // if the named root opened it
    if let Some(root) = arms.flag_root.filter(|_| flag_name(first).is_some()) {
        let walked: Vec<&str> = std::iter::once(root).chain(toks.iter().copied()).collect();
        return Read::Flag(walk_tree(tree, &walked, arms.flags));
    }
    if tree.children.contains_key(*first) {
        return Read::Tree(walk_tree(tree, &toks, arms.flags));
    }
    let admitted = match mode {
        Mode::Off => false,
        Mode::Multi => toks.len() >= 2,
        Mode::All => true,
    };
    if !admitted || !program_shaped(first) {
        return Read::Unread;
    }
    if super::fence_command_head::SHELL_WORDS.contains(first) || on_path(first) {
        return Read::Path(None);
    }
    Read::Path(Some(format!("no PATH directory holds `{}`", first)))
}

// spec: canon-kit/SPEC.md §check-command-liveness — the script token: the first token, or the first
// non-flag token after a shell host word, one `[A-Za-z0-9._-]` segment ending `.sh` or `.ps1` once
// a leading `./` is stripped
fn script_token(content: &str) -> Option<&str> {
    let toks: Vec<&str> = content.split_whitespace().skip_while(|t| is_assignment(t)).collect();
    let first = *toks.first()?;
    let tok = if matches!(first, "bash" | "sh" | "source" | ".") {
        *toks[1..].iter().find(|t| !t.starts_with('-'))?
    } else {
        first
    };
    let bare = tok.strip_prefix("./").unwrap_or(tok);
    let stem = bare.strip_suffix(".sh").or_else(|| bare.strip_suffix(".ps1"))?;
    let shaped = !stem.is_empty() && bare.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'));
    shaped.then_some(bare)
}

// spec: canon-kit/SPEC.md §check-command-liveness — the named directories and the tracked paths
// directly under them, listed once per process
#[derive(Default)]
struct Scripts {
    dirs: Vec<String>,
    tracked: HashSet<String>,
}

impl Scripts {
    fn holds(&self, name: &str) -> bool {
        self.dirs.iter().any(|d| self.tracked.contains(&if d == "." { name.to_string() } else { format!("{}/{}", d, name) }))
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — read while a directory is named; a token
    // no named directory holds directly reds, naming the directories read
    fn read(&self, content: &str) -> Option<Option<String>> {
        if self.dirs.is_empty() {
            return None;
        }
        let tok = script_token(content)?;
        Some((!self.holds(tok)).then(|| format!("no script directory holds `{}` (read: {})", tok, self.dirs.join(" "))))
    }
}

// spec: canon-kit/SPEC.md §check-command-liveness — a named directory is read by its path components,
// so `bin/.`, `././bin` and `bin//sub` name the directories they spell; no component left reads `.`
fn normal_dir(word: &str) -> String {
    let slashed = word.replace('\\', "/");
    let parts: Vec<&str> = slashed.split('/').filter(|c| !c.is_empty() && *c != ".").collect();
    if parts.is_empty() {
        return ".".to_string();
    }
    parts.join("/")
}

fn load_scripts(root: &str) -> Result<Scripts, Fault> {
    let mut dirs: Vec<String> = Vec::new();
    for w in walk::knob_words(SCRIPT_DIRS_KNOB).map_err(Fault::refused)? {
        let d = normal_dir(&w);
        if !Path::new(root).join(&d).is_dir() {
            return Err(Fault::refused(format!(
                "{} names '{}', which is not a directory under {}: a misspelled directory would red every script it should hold",
                SCRIPT_DIRS_KNOB, w, root
            )));
        }
        dirs.push(d);
    }
    if dirs.is_empty() {
        return Ok(Scripts::default());
    }
    let specs: Vec<&str> = dirs.iter().map(String::as_str).collect();
    let tracked = crate::listing::tracked_files(Some(root), &specs).map_err(|e| Fault::tool(e.text()))?;
    Ok(Scripts { dirs, tracked: tracked.into_iter().collect() })
}

struct Finding {
    rel: String,
    line: usize,
    span: String,
    why: String,
    reasonless: bool,
}

#[derive(Default)]
struct Tally {
    tree: usize,
    flag: usize,
    path: usize,
    script: usize,
    found: Vec<Finding>,
}

// spec: canon-kit/SPEC.md §check-command-liveness — both reader options, a reasoned valve holding
// out its line and the one below, a reasonless one holding nothing; each span reported at the line
// it opens on
fn judge_doc(full: &str, rel: &str, arms: &Arms, tally: &mut Tally) -> Result<(), Fault> {
    let text = spec::read_text(Path::new(full)).map_err(Fault::input)?;
    let mut sink = BlockSink::default();
    let (held, reasonless) = super::task_path_claim::valve_windows(&text, VALVE);
    sink.held.extend(held);
    let reader = spec::ProseReader { tilde: true, front_matter: true };
    spec::walk_prose(&[full.to_string()], &[], reader, &mut sink).map_err(Fault::input)?;
    for block in &sink.blocks {
        let mut joined = String::new();
        let mut starts: Vec<usize> = Vec::new();
        for (k, (_, l)) in block.iter().enumerate() {
            if k > 0 {
                joined.push('\n');
            }
            starts.push(joined.len());
            joined.push_str(l);
        }
        for (at, content) in spans(&joined) {
            let line = block[starts.partition_point(|s| *s <= at) - 1].0;
            // spec: canon-kit/SPEC.md §check-command-liveness — the script arm reads beside the other
            // two, so a host word's span is read by both
            let mut whys: Vec<Option<String>> = Vec::new();
            match classify(content, arms) {
                Read::Unread => {}
                Read::Tree(w) => {
                    tally.tree += 1;
                    whys.push(w);
                }
                Read::Flag(w) => {
                    tally.flag += 1;
                    whys.push(w);
                }
                Read::Path(w) => {
                    tally.path += 1;
                    whys.push(w);
                }
            }
            if let Some(w) = arms.scripts.read(content) {
                tally.script += 1;
                whys.push(w);
            }
            for why in whys.into_iter().flatten() {
                tally.found.push(Finding {
                    rel: rel.to_string(),
                    line,
                    span: content.split_whitespace().collect::<Vec<_>>().join(" "),
                    why,
                    reasonless: reasonless.contains(&line),
                });
            }
        }
    }
    Ok(())
}

fn expand(root: &str, globs: &[String]) -> Result<Vec<(String, String)>, Fault> {
    let globs: Vec<String> = globs.iter().filter(|g| !g.is_empty()).cloned().collect();
    if globs.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<(String, String)> = walk::glob_corpus(Path::new(root), &globs)
        .map_err(Fault::input)?
        .into_iter()
        .map(|p| {
            let full = p.display().to_string();
            let rel = spec::strip_dot_slash(walk::rel_under(root, &full).unwrap_or(&full));
            (full, rel)
        })
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    let mut seen: HashSet<PathBuf> = HashSet::new();
    out.retain(|(full, _)| seen.insert(identity(full)));
    Ok(out)
}

fn identity(full: &str) -> PathBuf {
    walk::canonical_path(full).unwrap_or_else(|| PathBuf::from(full))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    // spec: canon-kit/SPEC.md §Layout and configuration — the mode is validated by the kit's knob
    // table before this gate reads it, so an unknown one here is a validator bug
    let raw_mode = walk::knob_scalar(PATH_KNOB).map_err(Fault::refused)?;
    let mode = match raw_mode.as_str() {
        "off" => Mode::Off,
        "multi" => Mode::Multi,
        "all" => Mode::All,
        m => return Err(Fault::refused(format!("{} is '{}', not off|multi|all despite table validation", PATH_KNOB, m))),
    };
    let scripts = load_scripts(root)?;
    let excluded: HashSet<PathBuf> = expand(root, &walk::knob_array(EXCLUDE_KNOB).map_err(Fault::refused)?)?
        .into_iter()
        .map(|f| identity(&f.0))
        .collect();
    let files: Vec<(String, String)> = expand(root, &walk::knob_array(GLOBS_KNOB).map_err(Fault::refused)?)?
        .into_iter()
        .filter(|f| !excluded.contains(&identity(&f.0)))
        .collect();
    if files.is_empty() {
        println!("COMMAND-LIVENESS: clean (not applicable: 0 file(s); nothing read)");
        return Ok(0);
    }
    let flags = flag_mode()?;
    let raw_root = walk::knob_scalar(FLAG_ROOT_KNOB).map_err(Fault::refused)?;
    let flag_root = Some(raw_root.trim()).filter(|r| !r.is_empty());
    let (tree, source) = load_verbs(root)?;
    // spec: canon-kit/SPEC.md §check-command-liveness — a flag root the tree does not hold would walk
    // every flag-led span through nothing
    if let Some(r) = flag_root.filter(|r| !tree.children.contains_key(*r)) {
        return Err(Fault::refused(format!(
            "{} names '{}', which is no root of the verb tree ({}): every flag-led span would walk nothing",
            FLAG_ROOT_KNOB, r, source
        )));
    }
    let on_path = |p: &str| crate::proc::which(p).is_some();
    let arms = Arms { tree: &tree, mode, flags, flag_root, on_path: &on_path, scripts: &scripts };
    let mut tally = Tally::default();
    for (full, rel) in &files {
        judge_doc(full, rel, &arms, &mut tally)?;
    }
    if tally.found.is_empty() {
        let dirs = if scripts.dirs.is_empty() { "off".to_string() } else { scripts.dirs.join(" ") };
        println!(
            "COMMAND-LIVENESS: clean ({} file(s); {} span(s) read by the verb tree ({}), {} by the PATH arm ({}), {} by the script arm ({}), {} by the flag-root arm ({}); flags {})",
            files.len(),
            tally.tree,
            source,
            tally.path,
            mode.name(),
            tally.script,
            dirs,
            tally.flag,
            flag_root.unwrap_or("off"),
            flags.name()
        );
        return Ok(0);
    }
    println!(
        "check-command-liveness: {} span(s) naming a command that does not resolve, across {} file(s):",
        tally.found.len(),
        files.len()
    );
    for f in &tally.found {
        let valve = if f.reasonless { " (its command-liveness-exempt valve carries no reason)" } else { "" };
        println!("{}:{}: `{}`: {}{}", f.rel, f.line, f.span, f.why, valve);
    }
    println!("  help: correct the span to a command the tool carries or a script a named directory holds, or regenerate the list; a span that is no command takes the valve '<!-- command-liveness-exempt: <reason> -->' on its line or the one above. The verb source is {} or {} (canon-kit/SPEC.md §check-command-liveness).", FILE_KNOB, CMD_KNOB);
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Node {
        parse_verbs("# a comment\ntool job pool run\ntool item close\n\ntool --emit journal\nmake\n").unwrap()
    }

    fn red(content: &str, mode: Mode) -> Option<String> {
        read_as(content, mode, Flags::Off, None, &tree())
    }

    fn read_as(content: &str, mode: Mode, flags: Flags, flag_root: Option<&str>, tree: &Node) -> Option<String> {
        let held = |p: &str| p == "git";
        let scripts = Scripts::default();
        let arms = Arms { tree, mode, flags, flag_root, on_path: &held, scripts: &scripts };
        match classify(content, &arms) {
            Read::Unread => None,
            Read::Tree(w) | Read::Flag(w) | Read::Path(w) => Some(w.unwrap_or_default()),
        }
    }

    fn flagged() -> Node {
        parse_verbs(concat!(
            "tool --emit journal\n",
            "tool --emit file-gap\n",
            "tool --cache-ttl\n",
            "tool job run\n",
            "tool job run --force\n",
            "tool job run --mode <m>\n",
            "tool job --dry-run\n",
            "tool item close <id>\n",
            "tool item close --force\n",
        ))
        .unwrap()
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — under `closed` each flag is held to the flags
    // its path spells, past a leaf and an operand, and `off` keeps a flag the end of the walk
    #[test]
    fn the_closed_flag_mode_holds_each_flag_to_its_path() {
        let t = flagged();
        let closed = |s: &str| read_as(s, Mode::Off, Flags::Closed, None, &t);
        let off = |s: &str| read_as(s, Mode::Off, Flags::Off, None, &t);
        for ok in [
            "tool job --dry-run",
            "tool job --dry-run run",
            "tool job run --force",
            "tool job run --mode fast --force",
            "tool job run --mode=fast",
            "tool job run 42 --force",
            "tool item close <id> --force",
            "tool item close 42 --force",
            "tool --emit journal",
            "tool --emit=journal",
            "tool --cache-ttl",
            "tool job run --force | grep --nope",
            "tool job run 2>&1 --nope",
            "tool job run -- --anything",
        ] {
            assert_eq!(closed(ok), Some(String::new()), "{}", ok);
        }
        assert_eq!(closed("tool job run --forse").unwrap(), "`tool job run` takes no flag `--forse` (its flags: --force, --mode)");
        assert_eq!(closed("tool job --dry-rn").unwrap(), "`tool job` takes no flag `--dry-rn` (its flags: --dry-run)");
        assert_eq!(closed("tool item close 42 --forse=1").unwrap(), "`tool item close` takes no flag `--forse` (its flags: --force)");
        assert_eq!(closed("tool --emit journal --x").unwrap(), "`tool --emit journal` takes no flag `--x` (it takes none)");
        assert_eq!(closed("tool --emit jornal").unwrap(), "`tool --emit` has no verb `jornal` (its verbs: file-gap, journal)");
        assert_eq!(closed("tool jbo").unwrap(), "`tool` has no verb `jbo` (its verbs: item, job)");
        for unarmed in ["tool job run --forse", "tool job --dry-rn", "tool item close 42 --forse=1", "tool --emit=jornal"] {
            assert_eq!(off(unarmed), Some(String::new()), "{}", unarmed);
        }
        for flag in ["-x", "--dry-run", "--emit=journal", "-abc", "--a_b-2"] {
            assert!(flag_name(flag).is_some(), "{}", flag);
        }
        for not in ["-", "--", "-1", "--=x", "---x", "x--", "--é"] {
            assert!(flag_name(not).is_none(), "{}", not);
        }
        for op in ["|", "&&", ";", ">", "2>&1", ">>out", "<in"] {
            assert!(shell_operator(op), "{}", op);
        }
        for not in ["<id>", "2", "a|b", ""] {
            assert!(!shell_operator(not), "{}", not);
        }
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — a flag-led span walks under the flag root, its
    // misspelt verb red in either mode and its bare unspelled flag red under `closed` alone
    #[test]
    fn the_flag_root_walks_a_flag_led_span_under_the_named_program() {
        let t = flagged();
        let at = |s: &str, flags: Flags, root: Option<&str>| read_as(s, Mode::Off, flags, root, &t);
        assert_eq!(at("--emit file-gap", Flags::Off, Some("tool")), Some(String::new()));
        assert_eq!(at("--cache-ttl", Flags::Closed, Some("tool")), Some(String::new()));
        for flags in [Flags::Off, Flags::Closed] {
            assert_eq!(at("--emit jornal", flags, Some("tool")).unwrap(), "`tool --emit` has no verb `jornal` (its verbs: file-gap, journal)");
        }
        assert_eq!(at("--cache-tty", Flags::Off, Some("tool")), Some(String::new()));
        assert_eq!(at("--cache-tty", Flags::Closed, Some("tool")).unwrap(), "`tool` takes no flag `--cache-tty` (its flags: --cache-ttl, --emit)");
        assert_eq!(at("--emit jornal", Flags::Closed, None), None);
        assert_eq!(at("-1 x", Flags::Closed, Some("tool")), None);
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — every prefix of a line is a path, and a
    // flag, placeholder, operand after a leaf or a list-spelled flag segment resolves
    #[test]
    fn the_tree_arm_walks_while_a_token_names_a_child() {
        for ok in [
            "tool job pool run",
            "tool job",
            "tool",
            "tool job --dry-run",
            "tool item close <id>",
            "tool item close 42 extra",
            "tool --emit journal",
            "tool --emit=journal",
            "make all install",
            "FOO=1 BAR=x tool job pool",
            "tool job | head",
            "tool job \"quoted\"",
        ] {
            assert_eq!(red(ok, Mode::Off), Some(String::new()), "{}", ok);
        }
        assert_eq!(red("tool jbo run", Mode::Off).unwrap(), "`tool` has no verb `jbo` (its verbs: --emit, item, job)");
        assert_eq!(red("tool job pol", Mode::Off).unwrap(), "`tool job` has no verb `pol` (its verbs: pool)");
        assert_eq!(red("tool --emit jornal", Mode::Off).unwrap(), "`tool --emit` has no verb `jornal` (its verbs: journal)");
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — the PATH arm's span selection by mode, its
    // program shape, and the shell's own words
    #[test]
    fn the_path_arm_reads_the_spans_its_mode_selects() {
        assert!(red("git status", Mode::Off).is_none());
        assert_eq!(red("git status", Mode::Multi), Some(String::new()));
        assert!(red("git", Mode::Multi).is_none());
        assert_eq!(red("git", Mode::All), Some(String::new()));
        assert_eq!(red("nosuchprog --x", Mode::Multi).unwrap(), "no PATH directory holds `nosuchprog`");
        assert_eq!(red("cd somewhere", Mode::Multi), Some(String::new()));
        assert_eq!(red("off", Mode::All).unwrap(), "no PATH directory holds `off`");
        for never in [
            "--emit file-gap",
            "./tool job",
            "docs/a.md x",
            "CANON_KIT_SPEC_NAME y",
            "$ tool job",
            "spec::walk x",
            "run_bounded x",
            "fn() x",
            "Program x",
            "GIT_DIR=x",
        ] {
            assert!(red(never, Mode::All).is_none(), "{}", never);
        }
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — the script token's position, shape and
    // resolution against the tracked paths directly under a named directory
    #[test]
    fn the_script_arm_reads_a_bare_script_token_against_its_directories() {
        for (span, tok) in [
            ("attach.sh", "attach.sh"),
            ("./attach.ps1 --dry-run", "attach.ps1"),
            ("bash attach.sh", "attach.sh"),
            ("sh -x attach.sh arg", "attach.sh"),
            (". attach.sh", "attach.sh"),
            ("source ./attach.sh", "attach.sh"),
            ("FOO=1 attach.sh", "attach.sh"),
        ] {
            assert_eq!(script_token(span), Some(tok), "{}", span);
        }
        for none in ["bin/attach.sh", "attach.py", ".sh", "tool attach.sh", "bash -x", "a$b.sh", "pwsh -File attach.ps1"] {
            assert_eq!(script_token(none), None, "{}", none);
        }
        let scripts = Scripts {
            dirs: vec!["bin".to_string(), ".".to_string()],
            tracked: ["bin/attach.sh", "top.sh", "bin/sub/deep.sh"].iter().map(|s| s.to_string()).collect(),
        };
        assert_eq!(scripts.read("attach.sh"), Some(None));
        assert_eq!(scripts.read("bash top.sh"), Some(None));
        assert_eq!(scripts.read("deep.sh").unwrap().unwrap(), "no script directory holds `deep.sh` (read: bin .)");
        assert_eq!(scripts.read("tool job"), None);
        assert_eq!(Scripts::default().read("attach.sh"), None);
    }

    #[test]
    fn a_program_shape_takes_dot_led_digit_runs_only() {
        for ok in ["python3.12", "g++", "x86-64", "7z", "python3.12.1"] {
            assert!(program_shaped(ok), "{}", ok);
        }
        for bad in ["Make", "-x", "a.b", "a.", "a_b", "a/b", "", "+x"] {
            assert!(!program_shaped(bad), "{}", bad);
        }
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — a span closes on a run of its own length,
    // an escaped backtick and an inline HTML comment open none, and an unclosed run is literal
    #[test]
    fn spans_follow_the_commonmark_backtick_runs() {
        let contents = |t: &str| spans(t).into_iter().map(|s| s.1.to_string()).collect::<Vec<_>>();
        assert_eq!(contents("a `x y` b ``p ` q`` c"), vec!["x y", "p ` q"]);
        assert_eq!(contents("`a\nb` c"), vec!["a\nb"]);
        assert_eq!(contents("<!-- `hid` --> `z`"), vec!["z"]);
        assert_eq!(contents("\\`no` `yes`"), vec![" "]);
        assert_eq!(contents("<!-- unclosed `x`"), vec!["x"]);
        assert_eq!(spans("ab ``a ` b`` x").into_iter().map(|s| s.0).collect::<Vec<_>>(), vec![3]);
        assert!(contents("`unclosed").is_empty());
    }

    #[test]
    fn container_markers_are_stripped_and_a_paren_item_opens() {
        assert_eq!(unquoted("> a `b"), (1, "a `b"));
        assert_eq!(unquoted("  > > c"), (2, "c"));
        assert_eq!(unquoted(">d"), (1, "d"));
        assert_eq!(unquoted(">"), (1, ""));
        assert_eq!(unquoted("  plain > text"), (0, "  plain > text"));
        assert_eq!(unquoted("   > three spaces quote"), (1, "three spaces quote"));
        assert_eq!(unquoted("    > four spaces are code"), (0, "    > four spaces are code"));
        assert_eq!(unquoted("> >     > the third is indented past the bound"), (2, "    > the third is indented past the bound"));
        assert_eq!(unquoted("\t> a tab is past the bound"), (0, "\t> a tab is past the bound"));
        for item in ["1) x", "12)\ty", "  3) z"] {
            assert!(paren_item(item), "{}", item);
        }
        for not in ["1)x", ") x", "a) x", "1. x"] {
            assert!(!paren_item(not), "{}", not);
        }
    }

    #[test]
    fn an_empty_or_comment_only_list_declares_no_path() {
        assert!(parse_verbs("# nothing\n\n   \n").unwrap().children.is_empty());
    }

    // spec: canon-kit/SPEC.md §check-command-liveness — a placeholder marks the path before it as
    // taking an operand: a child still descends, any other word is the operand, and the line's
    // tokens after the placeholder are unread
    #[test]
    fn a_placeholder_marks_its_path_as_taking_an_operand() {
        let t = parse_verbs("tool land go\ntool land drop\ntool land <branch> extra\ntool job pool\ntool {x}\n").unwrap();
        for ok in ["tool land main", "tool land go", "tool land dorp", "tool land <b>", "tool anything", "tool land go x"] {
            assert_eq!(walk_tree(&t, &ok.split_whitespace().collect::<Vec<_>>(), Flags::Off), None, "{}", ok);
        }
        assert!(!t.children["tool"].children["land"].children.contains_key("extra"));
        assert_eq!(
            walk_tree(&t, &["tool", "job", "BRANCH"], Flags::Off).unwrap(),
            "`tool job` has no verb `BRANCH` (its verbs: pool)"
        );
        assert_eq!(walk_tree(&t, &["tool", "land", "go", "x"], Flags::Off), None);
        let bare = parse_verbs("tool land go\ntool land <branch>\n").unwrap();
        assert!(bare.children["tool"].children["land"].operand);
        assert!(!bare.children["tool"].children["land"].children.contains_key("<branch>"));
        for opens in ["<x> y\n", "tool\n[opt]\n", "{a}\n"] {
            assert!(parse_verbs(opens).err().unwrap_or_default().contains("opens with a placeholder"), "{:?}", opens);
        }
        for shape in ["<a>", "[b]", "{c}", "<>"] {
            assert!(is_placeholder(shape), "{}", shape);
        }
        for not in ["<a", "a>", "<a]", "x", "<"] {
            assert!(!is_placeholder(not), "{}", not);
        }
    }
}
