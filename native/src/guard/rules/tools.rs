// spec: guard-kit/SPEC.md §The generic ruleset — the tool steers: a shell spelling of what a dedicated
// tool or a kit arm does better, and the waits and process queries that cannot end.
use super::{
    block, command_read, command_word, git_read, git_walk_of, has_expansion, unread, has_substitution, is_banner, lead_keyword, loop_span, passed_read, past_keywords, printf_assignment, past_wrappers, pipe_members, segment_depths,
    moves_repository, names_command, names_stdin, on_ro_roster, passed_words, plain_word, ro_invocation_clear, unheredoc, unopened, GitWalk,
};
use crate::ere::Ere;
use crate::evidence::{WAIT_DONE, WAIT_LIMIT, WAIT_PID, WAIT_RECORD};
use crate::guard::engine::{Cmd, Ctx, Decided, Fault, Outcome, Selector, Verdict};
use crate::guard::reader::View::SqDqHd;
use crate::guard::reader::{View, Word};
use crate::guard::text::{self, grep_q, head_word, trim_start, words};

#[derive(Default)]
struct Program {
    prog: String,
    inplace: bool,
    inline: bool,
    operands: Vec<String>,
    scripts: Vec<String>,
    code: Vec<String>,
    from_file: bool,
    unmodelled: Option<String>,
}

// spec: guard-kit/SPEC.md §The rule roster — rule `ro_pipeline`'s `sed` discriminator: the options
// that take no argument and change no command a script can reach.
fn sed_plain_option(t: &str) -> bool {
    matches!(
        t,
        "-n" | "--quiet"
            | "--silent"
            | "-E"
            | "-r"
            | "--regexp-extended"
            | "-s"
            | "--separate"
            | "-u"
            | "--unbuffered"
            | "-z"
            | "--null-data"
            | "--posix"
            | "--debug"
            | "--sandbox"
    ) || t.strip_prefix('-').is_some_and(|o| o.len() > 1 && o.chars().all(|c| "nErsuz".contains(c)))
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `sed_file`'s one program-then-operands walk,
// per tool: the program word, its file operands and every program text on the command line; `None`
// on an awk, perl, python, node or ruby option the table does not carry.
fn program_operands(tool: &str, seg: &str) -> Option<Program> {
    program_walk(tool, words(seg).into_iter().skip(1).map(text::unsentinel).collect())
}

// spec: guard-kit/SPEC.md §The generic ruleset — the walk over the words after the tool's own, as
// the caller reads them.
fn program_walk(tool: &str, toks: Vec<String>) -> Option<Program> {
    let mut p = Program::default();
    let (mut skip, mut ends, mut have_prog) = ("", false, false);
    let digit_op = |t: &str, op: &str| t.len() == 1 + op.len() && t.as_bytes()[0].is_ascii_digit() && &t[1..] == op;
    for tok in toks {
        let t = tok.as_str();
        if !skip.is_empty() {
            if skip == "prog" {
                have_prog = true;
            }
            if skip == "script" {
                p.scripts.push(tok.clone());
                have_prog = true;
            }
            if skip == "code" {
                p.code.push(tok.clone());
                have_prog = true;
            }
            if skip == "text" {
                p.code.push(tok.clone());
                p.prog = tok.clone();
                p.inline = true;
                have_prog = true;
                ends = true;
            }
            skip = "";
            continue;
        }
        if !ends {
            if t == "--" && matches!(tool, "awk" | "perl" | "node" | "ruby") {
                ends = true;
                continue;
            }
            if t == "-" && matches!(tool, "python" | "node" | "ruby") {
                have_prog = true;
                ends = true;
                continue;
            }
            let handled = match tool {
                "sed" => {
                    if t == "-i" || t.starts_with("-i") || t.starts_with("--in-place") {
                        p.inplace = true;
                    } else if t == "-e" || t == "--expression" {
                        skip = "script";
                    } else if t == "-f" || t == "--file" {
                        skip = "prog";
                        p.from_file = true;
                    } else if let Some(x) = t.strip_prefix("--expression=") {
                        p.scripts.push(x.to_string());
                        have_prog = true;
                    } else if t.starts_with("--file=") {
                        have_prog = true;
                        p.from_file = true;
                    } else if t.len() >= 2 && t.starts_with('-') && !t[1..].starts_with('-') && t.contains('i') {
                        p.inplace = true;
                    } else if t.len() > 2 && !t.starts_with("--") && t.ends_with('e') && sed_plain_option(&t[..t.len() - 1]) {
                        skip = "script";
                    } else if t.len() >= 2 && t.starts_with('-') && !sed_plain_option(t) {
                        p.unmodelled.get_or_insert(format!("the sed option '{}'", t));
                    }
                    t.len() >= 2 && t.starts_with('-')
                }
                "awk" => match t {
                    "-F" | "-v" => {
                        skip = "arg";
                        true
                    }
                    "-f" => {
                        skip = "prog";
                        p.from_file = true;
                        true
                    }
                    _ if t.len() > 2 && (t.starts_with("-F") || t.starts_with("-v")) => true,
                    _ if t.len() > 2 && t.starts_with("-f") => {
                        have_prog = true;
                        p.from_file = true;
                        true
                    }
                    _ if t.starts_with('-') => return None,
                    _ => false,
                },
                "perl" => match t {
                    "-" => return None,
                    _ if t.starts_with("--") => return None,
                    _ if t.starts_with('-') => {
                        if !walk_bundle(&PERL_BUNDLE, &t[1..], &mut p, &mut skip, &mut have_prog) {
                            return None;
                        }
                        true
                    }
                    _ => false,
                },
                "python" => match t {
                    "-c" => {
                        skip = "text";
                        true
                    }
                    "-u" | "-B" | "-E" | "-I" | "-s" | "-S" | "-O" | "-q" => true,
                    "-W" | "-X" => {
                        skip = "arg";
                        true
                    }
                    "<<" | "<<-" | "<" | ">" | ">>" => {
                        skip = "arg";
                        true
                    }
                    _ if digit_op(t, ">") || digit_op(t, ">>") => {
                        skip = "arg";
                        true
                    }
                    _ if t.starts_with('<') || t.starts_with('>') => true,
                    _ if t.len() >= 2 && t.as_bytes()[0].is_ascii_digit() && t[1..].starts_with('>') => true,
                    _ if t.starts_with('-') => return None,
                    _ => false,
                },
                "node" => match t {
                    "-e" | "--eval" | "-p" | "--print" | "-pe" => {
                        skip = "code";
                        true
                    }
                    _ if t.starts_with("--eval=") || t.starts_with("--print=") => {
                        p.code.push(t.split_once('=').map_or("", |(_, v)| v).to_string());
                        have_prog = true;
                        true
                    }
                    _ if NODE_VALUED.contains(&t) => {
                        skip = "arg";
                        true
                    }
                    _ if t.starts_with("--") && NODE_VALUED.contains(&t.split_once('=').map_or("", |(o, _)| o)) => true,
                    _ if NODE_SWITCHES.contains(&t) => true,
                    _ if t.starts_with('-') => return None,
                    _ => false,
                },
                "ruby" => match t {
                    _ if t.starts_with("--") => {
                        if !RUBY_LONG.iter().any(|o| t == *o || (o.ends_with('=') && t.starts_with(o))) {
                            return None;
                        }
                        true
                    }
                    _ if t.starts_with('-') => {
                        if !walk_bundle(&RUBY_BUNDLE, &t[1..], &mut p, &mut skip, &mut have_prog) {
                            return None;
                        }
                        true
                    }
                    _ => false,
                },
                _ => false,
            };
            if handled {
                continue;
            }
        }
        if !have_prog {
            p.scripts.push(tok.clone());
            p.prog = tok;
            have_prog = true;
            ends |= matches!(tool, "node" | "ruby" | "perl" | "python");
        } else {
            p.operands.push(tok);
        }
    }
    Some(p)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `inline_eval`'s node walk: the options taking a value,
// separate or after `=`, and the switches taking none.
const NODE_VALUED: &[&str] =
    &["-r", "--require", "--import", "--input-type", "-C", "--conditions", "--loader", "--experimental-loader", "--env-file", "--title"];
const NODE_SWITCHES: &[&str] = &[
    "--no-warnings",
    "--no-deprecation",
    "--trace-warnings",
    "--trace-deprecation",
    "--trace-uncaught",
    "--enable-source-maps",
    "--preserve-symlinks",
    "--experimental-vm-modules",
    "--abort-on-uncaught-exception",
];

// spec: guard-kit/SPEC.md §The rule roster — rule `inline_eval`'s ruby walk: the long options, a
// trailing `=` taking its value glued.
const RUBY_LONG: &[&str] = &[
    "--disable-gems",
    "--disable-did_you_mean",
    "--jit",
    "--yjit",
    "--verbose",
    "--disable=",
    "--enable=",
    "--encoding=",
    "--external-encoding=",
    "--internal-encoding=",
];

// spec: guard-kit/SPEC.md §The rule roster — rule `inline_eval`'s short-flag bundle table, one walk per
// language; a letter in no set rejects the invocation.
struct Bundle {
    plain: &'static str,
    digits: &'static str,
    glued: &'static str,
    valued: &'static str,
    code: &'static str,
    inplace: &'static str,
}

const PERL_BUNDLE: Bundle = Bundle { plain: "acnpstTuUwWX", digits: "0l", glued: "", valued: "", code: "eE", inplace: "i" };
const RUBY_BUNDLE: Bundle = Bundle { plain: "acdlnpsvwySU", digits: "0TW", glued: "FKx", valued: "rICE", code: "e", inplace: "" };

fn walk_bundle(b: &Bundle, mut bundle: &str, p: &mut Program, skip: &mut &'static str, have_prog: &mut bool) -> bool {
    while let Some(letter) = bundle.chars().next() {
        bundle = &bundle[letter.len_utf8()..];
        if b.plain.contains(letter) {
            continue;
        }
        if b.digits.contains(letter) {
            bundle = bundle.trim_start_matches(|c: char| c.is_ascii_digit());
        } else if b.glued.contains(letter) {
            bundle = "";
        } else if b.valued.contains(letter) {
            if bundle.is_empty() {
                *skip = "arg";
            }
            bundle = "";
        } else if b.code.contains(letter) {
            if bundle.is_empty() {
                *skip = "code";
            } else {
                p.code.push(bundle.to_string());
                *have_prog = true;
            }
            bundle = "";
        } else if b.inplace.contains(letter) {
            p.inplace = true;
            bundle = "";
        } else {
            return false;
        }
    }
    true
}

enum Spelling {
    Call(&'static str),
    Readline,
    DoPath,
}
use Spelling::{Call, DoPath, Readline};

struct Language {
    names: &'static [&'static str],
    versioned: Option<&'static str>,
    evaluations: &'static [Spelling],
    reads: &'static [Spelling],
    loaders: &'static [Spelling],
}

// spec: guard-kit/SPEC.md §The rule roster — rule `inline_eval`'s language table, the roster item's
// spellings; a spelling change edits both in one commit.
const LANGUAGES: &[Language] = &[
    Language {
        names: &["python", "python3"],
        versioned: Some("python3."),
        evaluations: &[Call("exec("), Call("eval("), Call("compile(")],
        reads: &[Call("open("), Call(".read_text("), Call(".read_bytes("), Call("sys.stdin"), Call("urlopen(")],
        loaders: &[Call("runpy.run_path(")],
    },
    Language {
        names: &["node", "nodejs"],
        versioned: None,
        evaluations: &[
            Call("eval("),
            Call("Function("),
            Call("vm.runInContext("),
            Call("vm.runInNewContext("),
            Call("vm.runInThisContext("),
            Call("vm.Script("),
        ],
        reads: &[
            Call("readFileSync("),
            Call(".readFileSync("),
            Call("readFile("),
            Call(".readFile("),
            Call("process.stdin"),
            Call("fetch("),
        ],
        loaders: &[],
    },
    Language {
        names: &["perl"],
        versioned: None,
        evaluations: &[Call("eval")],
        reads: &[Call("open"), Readline, Call("STDIN")],
        loaders: &[DoPath],
    },
    Language {
        names: &["ruby"],
        versioned: None,
        evaluations: &[Call("eval"), Call("instance_eval"), Call("class_eval"), Call("binding.eval")],
        reads: &[
            Call("File.read"),
            Call("IO.read"),
            Call("File.open"),
            Call("STDIN"),
            Call("$stdin"),
            Call("gets"),
            Call("ARGF"),
        ],
        loaders: &[Call("load")],
    },
];

impl Language {
    fn named(&self, program: &str) -> bool {
        self.names.contains(&program)
            || self.versioned.is_some_and(|v| program.strip_prefix(v).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())))
    }

    fn fires(&self, code: &str) -> bool {
        let any = |set: &[Spelling]| set.iter().any(|s| spelled(code, s));
        any(self.loaders) || (any(self.evaluations) && any(self.reads))
    }
}

fn word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

// spec: guard-kit/SPEC.md §The rule roster — rule `inline_eval`'s call form at a word start: no word
// byte or `.` before it unless it opens with `.`, and no word byte after one ending in a word byte.
fn call_at(code: &str, sp: &str) -> Vec<usize> {
    let b = code.as_bytes();
    code.match_indices(sp)
        .filter(|&(i, _)| sp.starts_with('.') || i == 0 || !(word_byte(b[i - 1]) || b[i - 1] == b'.'))
        .map(|(i, _)| i + sp.len())
        .filter(|&end| !sp.bytes().last().is_some_and(word_byte) || !b.get(end).is_some_and(|&c| word_byte(c)))
        .collect()
}

fn spelled(code: &str, sp: &Spelling) -> bool {
    match sp {
        Call(s) => !call_at(code, s).is_empty(),
        DoPath => call_at(code, "do").into_iter().any(|end| matches!(code[end..].trim_start().bytes().next(), Some(b'"' | b'\'' | b'$'))),
        Readline => code.match_indices('<').any(|(i, _)| {
            let rest = code[i + 1..].strip_prefix('$').unwrap_or(&code[i + 1..]);
            rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').starts_with('>')
        }),
    }
}

// spec: guard-kit/SPEC.md §The rule roster — rule `inline_eval`: each segment's program by value past a
// wrapper, off the command read or the dequoted view's words where the word read answers nothing, and
// its code arguments judged against its language's spellings.
pub fn inline_eval(ctx: &Ctx) -> Decided {
    let mode = ctx.host().selector(Selector::InlineEval);
    let c = ctx.cmd();
    let segments: Vec<Vec<Word>> = if ctx.word_read(c)?.is_some() {
        command_read(ctx, c)?
    } else if let Some(v) = ctx.dequoted(c)? {
        ctx.segments(&v)
            .iter()
            .map(|seg| past_wrappers(ctx, words(trim_start(seg)).into_iter().map(|w| plain_word(&text::unsentinel(w))).collect()))
            .collect()
    } else {
        return Ok(None);
    };
    let mut unmodelled = None;
    for ws in segments {
        let Some((head, args)) = ws.split_first() else { continue };
        let program = head.value.rsplit('/').next().unwrap_or("");
        let Some(lang) = LANGUAGES.iter().find(|l| l.named(program)) else { continue };
        let Some(p) = program_walk(lang.names[0], args.iter().map(|w| text::unsentinel(&w.value)).collect()) else {
            if unmodelled.is_none() && args.iter().any(|w| lang.fires(&text::unsentinel(&w.value))) {
                unmodelled = Some(format!("an option of '{}' its walk does not model, ahead of a code word that loads code at run time", program));
            }
            continue;
        };
        if !p.code.iter().any(|code| lang.fires(code)) {
            continue;
        }
        return Ok(Some(Outcome::from(if mode == "advise" {
            Verdict::Advise(format!("this inline '{p}' code argument evaluates code it reads at run time, so the approver saw a loader and not the code that runs. Run the file as a named script instead: '{p} <file>'.", p = program))
        } else {
            Verdict::Block(format!("don't let an inline '{p}' code argument evaluate code it reads at run time — the approver sees a loader, not the code that runs. Run the file as a named script: '{p} <file>' shows the file it runs. If you genuinely need the inline loader, run it yourself with !<command>.", p = program))
        })));
    }
    unmodelled.map_or(Ok(None), unread)
}

pub fn sed_file(ctx: &Ctx) -> Decided {
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    let door = &ctx.host().door;
    let mut unmodelled = None;
    for passed in passed_read(ctx, ctx.cmd())? {
        let Some((tool, toks)) = segment_tool(ctx, &passed, &["sed", "perl"]) else { continue };
        let Some(p) = program_walk(tool, toks) else { continue };
        if p.inplace && (tool == "sed" || !p.operands.is_empty()) {
            return block(format!("don't rewrite a file with '{} -i' — use the rewrite arm: '{} --rewrite [--regex] [--expect <n>] [--] <find> <replace> <file>…' replaces a literal (or, with --regex, a line-scoped POSIX ERE) with fixed text across every named file and prints each changed span. For an edit a fixed replacement cannot express (a capture group, a deletion keyed on context), use the Edit tool. If you genuinely need the in-place edit, run it yourself with !<command>.", tool, door));
        }
        if tool == "sed" && !p.operands.is_empty() {
            match p.unmodelled {
                None => return block("don't read a file through 'sed' — use the Read tool (offset/limit for a line range): it returns numbered lines and registers the file for a later Edit. For a markdown section, the consumer's section extractor beats a line range. If you genuinely need sed, pipe into it or run it yourself with !<command>."),
                Some(what) => unmodelled = unmodelled.or(Some(what)),
            }
        }
    }
    if let Some(v) = awk_read(ctx, ctx.cmd(), &s)? {
        return Ok(Some(v.into()));
    }
    if let Some(v) = stream_range(ctx, ctx.cmd(), &s)? {
        return Ok(Some(v.into()));
    }
    match python_rewrite(ctx, ctx.cmd(), &s)? {
        None => unmodelled.map_or(Ok(None), unread),
        decided => Ok(decided),
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — `<word>[[:space:]]*`, the word then a blank.
fn starts_word(seg: &str, w: &str) -> bool {
    seg.strip_prefix(w).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_whitespace() || c == '\x0b'))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `sed_file`'s tool at one segment's command read: the
// tool its command word names past a matcher-stripped wrapper other than `xargs`, and the values of
// the words after it.
fn segment_tool(ctx: &Ctx, passed: &[Word], tools: &[&'static str]) -> Option<(&'static str, Vec<String>)> {
    let ws = past_wrappers(ctx, passed.to_vec());
    if passed[..passed.len() - ws.len()].iter().any(|w| w.value == "xargs") {
        return None;
    }
    let (head, args) = ws.split_first()?;
    let tool = *tools.iter().find(|t| names_command(head, t))?;
    Some((tool, args.iter().map(|w| text::unsentinel(&w.value)).collect()))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `sed_file`'s pipe members, statement by statement,
// each read by `segment_tool` where the statement and pipe splits pair with the compound split, and
// off the dequoted view's words where they do not.
type ToolMember = Option<(&'static str, Vec<String>)>;
fn tool_members(ctx: &Ctx, c: &Cmd, s: &str, tools: &[&'static str]) -> Result<Vec<Vec<ToolMember>>, Fault> {
    if let Some(members) = pipe_members(ctx, s) {
        let passed = passed_read(ctx, c)?;
        let read = |at: usize| passed.get(at).and_then(|p| segment_tool(ctx, p, tools));
        return Ok(members.iter().map(|ms| ms.iter().map(|(at, _)| read(*at)).collect()).collect());
    }
    let Some(v) = ctx.dequoted(c)? else { return Ok(Vec::new()) };
    let member = |seg: &str| {
        let toks: Vec<String> = words(seg).into_iter().map(text::unsentinel).collect();
        let tool = *tools.iter().find(|t| toks.first().map(String::as_str) == Some(**t))?;
        Some((tool, toks[1..].to_vec()))
    };
    Ok(ctx.statements(&v).iter().map(|stmt| ctx.pipes(stmt).iter().map(|seg| member(seg)).collect()).collect())
}

// spec: guard-kit/SPEC.md §The rule roster — rule `sed_file`'s `NR`-comparison pattern, blanks
// squeezed out, with no action or the print-all action.
fn nr_range(prog: &str) -> bool {
    let squeezed: String = prog.chars().filter(|c| !c.is_ascii_whitespace() && *c != '\x0b').collect();
    text::matches(
        "^NR(==|>=|<=|>|<)[0-9]+(&&NR(==|>=|<=|>|<)[0-9]+)*(,NR(==|>=|<=|>|<)[0-9]+(&&NR(==|>=|<=|>|<)[0-9]+)*)?(\\{print(\\$0)?\\})?$",
        &squeezed,
    )
}

// spec: guard-kit/SPEC.md §The rule roster — rule `sed_file`'s awk arm (i): an awk at any place in a
// pipeline with exactly one file operand whose program is a line range.
fn awk_read(ctx: &Ctx, c: &Cmd, s: &str) -> Result<Option<Verdict>, Fault> {
    for (_, toks) in tool_members(ctx, c, s, &["awk"])?.into_iter().flatten().flatten() {
        let Some(p) = program_walk("awk", toks) else { continue };
        if p.prog.is_empty() || p.operands.len() != 1 {
            continue;
        }
        let operand = &p.operands[0];
        if operand == "-" || operand == "/dev/stdin" {
            continue;
        }
        if nr_range(&p.prog) {
            return Ok(Some(Verdict::Block(format!("don't read a line range through 'awk' — use the Read tool with offset/limit: it returns numbered lines and registers the file for a later Edit. For a markdown section, '{} --emit md-section <file> \"<heading>\"' prints exactly the section under that heading. An awk program carrying an action, read from a program file, or given a second operand is a transform or a filter and untouched. If you genuinely need awk, run it yourself with !<command>.", ctx.host().door))));
        }
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `sed_file`'s stream arm (ii): a piped-into `sed -n`
// whose whole script is a range print, or a piped-into awk whose program is arm (i)'s pattern, each
// with no operand.
fn stream_range(ctx: &Ctx, c: &Cmd, s: &str) -> Result<Option<Verdict>, Fault> {
    for stmt in tool_members(ctx, c, s, &["sed", "awk"])? {
        for (tool, toks) in stmt.into_iter().skip(1).flatten() {
            let Some(p) = program_walk(tool, toks.clone()) else { continue };
            if !p.operands.is_empty() || p.from_file || p.unmodelled.is_some() || p.inplace || p.scripts.len() != 1 {
                continue;
            }
            let range = match tool {
                "sed" => {
                    let quiet = toks.iter().any(|w| {
                        w == "--quiet" || w == "--silent" || (w.starts_with('-') && !w.starts_with("--") && w.contains('n'))
                    });
                    let squeezed: String = p.scripts[0].chars().filter(|c| !c.is_ascii_whitespace()).collect();
                    quiet && text::matches("^[0-9]+(,[0-9]+)?p$", &squeezed)
                }
                _ => nr_range(&p.scripts[0]),
            };
            if range {
                return Ok(Some(Verdict::Block(format!("don't print a stream's line range through '{t}' — pipe into 'head -n <B> | tail -n +<A>' (or 'head -n <A> | tail -n 1' for one line) instead: the read-only roster's spelling of the same lines, granted with no permission decision. A {t} program doing anything beyond the range print is a filter and untouched. If you genuinely need {t}, run it yourself with !<command>.", t = tool))));
            }
        }
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `ro_pipeline`'s program discriminator: a `sed` or
// `awk` segment whose every program text is on the command line and clears the static check.
pub(super) fn program_clear(tool: &str, dseg: &str) -> bool {
    let Some(p) = program_operands(tool, dseg) else { return false };
    if p.from_file || p.unmodelled.is_some() || p.inplace || p.scripts.is_empty() {
        return false;
    }
    p.scripts.iter().all(|s| match tool {
        "sed" => sed_script_clear(s),
        "awk" => awk_program_clear(s),
        _ => false,
    })
}

// spec: guard-kit/SPEC.md §The rule roster — the `sed` check: each command walked by its address,
// `!` and letter; `w`, `W`, `e` and an `s` flag carrying `w` or `e` withhold, as does a letter the
// walk does not model.
fn sed_script_clear(script: &str) -> bool {
    let b: Vec<char> = script.chars().collect();
    let n = b.len();
    let blank = |c: char| c == ' ' || c == '\t';
    let to_eol = |mut i: usize| {
        while i < n && b[i] != '\n' {
            i += 1;
        }
        i
    };
    let field = |mut i: usize, d: char| -> Option<usize> {
        while i < n {
            if b[i] == '\\' {
                i += 2;
                continue;
            }
            if b[i] == '\n' {
                return None;
            }
            if b[i] == d {
                return Some(i + 1);
            }
            i += 1;
        }
        None
    };
    let address = |mut i: usize| -> Option<usize> {
        if i < n && b[i].is_ascii_digit() {
            while i < n && b[i].is_ascii_digit() {
                i += 1;
            }
            if i < n && b[i] == '~' {
                i += 1;
                while i < n && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
        } else if i < n && b[i] == '$' {
            i += 1;
        } else if i < n && (b[i] == '/' || b[i] == '\\') {
            let d = if b[i] == '\\' {
                i += 1;
                *b.get(i)?
            } else {
                '/'
            };
            i = field(i + 1, d)?;
            while i < n && (b[i] == 'I' || b[i] == 'M') {
                i += 1;
            }
        }
        Some(i)
    };
    let mut i = 0usize;
    let mut depth = 0i32;
    loop {
        while i < n && (blank(b[i]) || b[i] == '\n' || b[i] == ';') {
            i += 1;
        }
        if i >= n {
            return depth == 0;
        }
        if b[i] == '#' {
            i = to_eol(i);
            continue;
        }
        let start = i;
        let Some(j) = address(i) else { return false };
        i = j;
        if i > start && i < n && b[i] == ',' {
            i += 1;
            if i < n && (b[i] == '+' || b[i] == '~') {
                i += 1;
                while i < n && b[i].is_ascii_digit() {
                    i += 1;
                }
            } else {
                let Some(k) = address(i) else { return false };
                i = k;
            }
        }
        while i < n && blank(b[i]) {
            i += 1;
        }
        if i < n && b[i] == '!' {
            i += 1;
            while i < n && blank(b[i]) {
                i += 1;
            }
        }
        let Some(&cmd) = b.get(i) else { return false };
        i += 1;
        match cmd {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            's' | 'y' => {
                let Some(&d) = b.get(i) else { return false };
                if d == '\n' || d == '\\' {
                    return false;
                }
                let Some(k) = field(i + 1, d) else { return false };
                let Some(k) = field(k, d) else { return false };
                i = k;
                while cmd == 's' && i < n && !matches!(b[i], ';' | '\n' | '}') {
                    let flag = b[i].is_ascii_digit() || matches!(b[i], 'g' | 'p' | 'i' | 'I' | 'm' | 'M') || blank(b[i]);
                    if !flag {
                        return false;
                    }
                    i += 1;
                }
            }
            'a' | 'i' | 'c' | 'r' | 'R' => i = to_eol(i),
            'b' | 't' | 'T' | ':' => {
                while i < n && !matches!(b[i], ';' | '\n') {
                    i += 1;
                }
            }
            'q' | 'Q' | 'l' => {
                while i < n && (blank(b[i]) || b[i].is_ascii_digit()) {
                    i += 1;
                }
            }
            'p' | 'P' | 'd' | 'D' | 'n' | 'N' | 'g' | 'G' | 'h' | 'H' | 'x' | 'z' | 'F' | '=' => {}
            _ => return false,
        }
    }
}

// spec: guard-kit/SPEC.md §The rule roster — the `awk` check: the program tokenized with strings,
// regex literals and comments skipped; `system`, a lone `|`, `@`, an output redirect in a print
// statement and an unterminated literal withhold.
fn awk_program_clear(prog: &str) -> bool {
    let b: Vec<char> = prog.chars().collect();
    let n = b.len();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut print_depth: Option<i32> = None;
    let mut operand = false;
    while i < n {
        let c = b[i];
        if c == '"' {
            i += 1;
            while i < n && b[i] != '"' {
                if b[i] == '\\' {
                    i += 1;
                }
                if i < n && b[i] == '\n' {
                    return false;
                }
                i += 1;
            }
            if i >= n {
                return false;
            }
            i += 1;
            operand = true;
            continue;
        }
        if c == '/' && !operand {
            i += 1;
            let mut class = false;
            while i < n && (b[i] != '/' || class) {
                match b[i] {
                    '\\' => i += 1,
                    '[' => class = true,
                    ']' => class = false,
                    '\n' => return false,
                    _ => {}
                }
                i += 1;
            }
            if i >= n {
                return false;
            }
            i += 1;
            operand = true;
            continue;
        }
        if c == '#' {
            while i < n && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < n && (b[i].is_ascii_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            let word: String = b[start..i].iter().collect();
            match word.as_str() {
                "system" => return false,
                "print" | "printf" => {
                    print_depth = Some(depth);
                    operand = false;
                }
                "return" | "in" | "case" | "do" | "else" => operand = false,
                _ => operand = true,
            }
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && b.get(i + 1).is_some_and(char::is_ascii_digit)) {
            while i < n && (b[i].is_ascii_alphanumeric() || b[i] == '.') {
                i += 1;
            }
            operand = true;
            continue;
        }
        match c {
            '@' => return false,
            '|' if b.get(i + 1) == Some(&'|') => {
                i += 2;
                operand = false;
                continue;
            }
            '|' => return false,
            '>' if print_depth == Some(depth) => return false,
            '(' | '[' => {
                depth += 1;
                operand = false;
            }
            ')' | ']' => {
                depth -= 1;
                operand = true;
            }
            ';' | '\n' | '{' | '}' => {
                if print_depth.is_some_and(|d| depth <= d) {
                    print_depth = None;
                }
                operand = false;
            }
            '+' | '-' if b.get(i + 1) == Some(&c) => {
                i += 2;
                continue;
            }
            ' ' | '\t' => {}
            _ => operand = false,
        }
        i += 1;
    }
    true
}

// spec: guard-kit/SPEC.md §The generic ruleset — the literal-rewrite test on a python body: it writes
// a file, calls `.replace(` and carries no computed-text construct; `live` is an unquoted-delimiter
// body, where a `$` is computed text.
fn is_literal_rewrite(b: &str, live: bool) -> bool {
    if !b.contains(".replace(") {
        return false;
    }
    let open = text::matches(
        "open\\(([^)]*,)?[[:space:]]*(mode[[:space:]]*=[[:space:]]*)?[\"'][rbtx+]*[wa][rbtx+]*[\"'][[:space:]]*[,)]",
        b,
    );
    if !open && !b.contains(".write_text(") {
        return false;
    }
    if text::matches(
        "(^|[^A-Za-z0-9_])[rRbB]?[fF][rR]?[\"']|[\"'][[:space:]]*%|(^|[^A-Za-z0-9_])re\\.|(^|[^A-Za-z0-9_])import([^A-Za-z0-9_]|$)|\\.(format|index|find|join|split)\\(|\\[[^]]*:[^]]*\\]|(^|[^A-Za-z0-9_])input\\(|(^|[^A-Za-z0-9_])sys\\.",
        b,
    ) {
        return false;
    }
    !(live && b.contains('$'))
}

fn python_block(door: &str) -> Decided {
    block(format!("don't rewrite a file with an inline python body — use the rewrite arm: '{} --rewrite [--expect <n>] [--] <find> <replace> <file>…' replaces a literal across every named file and prints each changed span; --expect <n> is the count assertion, one call per find/replace pair, and '\\n' escapes carry a multi-line literal on one line. For a multi-line literal you would rather not escape, use the Edit tool. If the program is intended as written, run it yourself with !<command>.", door))
}

fn is_python(seg: &str) -> bool {
    starts_word(seg, "python") || starts_word(seg, "python3")
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `sed_file`'s python arm: a python segment whose
// -c argument or stdin heredoc is a literal rewrite.
fn python_rewrite(ctx: &Ctx, c: &Cmd, s: &str) -> Decided {
    if !s.contains("python") {
        return Ok(None);
    }
    let door = &ctx.host().door;
    let dequoted = ctx.dequoted(c)?;
    let read = dequoted.is_some() || unheredoc(ctx, s).is_some();
    let commands = if read { passed_read(ctx, c)? } else { Vec::new() };
    if let Some(v) = dequoted {
        let (segs, live) = (ctx.segments(&v), ctx.segments(s));
        let paired = segs.len() == live.len();
        for (i, seg) in segs.iter().enumerate() {
            let seg = trim_start(past_keywords(if paired { &live[i] } else { "" }, seg));
            if !is_python(seg) {
                continue;
            }
            let Some(p) = program_operands("python", seg) else { continue };
            if p.inline && is_literal_rewrite(&p.prog, false) {
                return python_block(door);
            }
        }
    }
    for passed in &commands {
        let Some((head, args)) = passed.split_first() else { continue };
        if !matches!(head.value.as_str(), "python" | "python3") {
            continue;
        }
        let Some(p) = program_walk("python", args.iter().map(|w| text::unsentinel(&w.value)).collect()) else { continue };
        if p.inline && is_literal_rewrite(&p.prog, false) {
            return python_block(door);
        }
    }
    let mut k = 0usize;
    let mut bodies = None;
    for (at, seg) in ctx.segments(s).iter().enumerate() {
        let seg = trim_start(past_keywords(seg, seg));
        let behind = commands.get(at).and_then(|ws| ws.first()).filter(|w| !is_python(seg) && is_python(&w.live));
        let seg = behind.and_then(|w| seg.find(w.live.as_str())).map_or(seg, |from| &seg[from..]);
        let openers: Vec<_> = ctx.heredoc_openers(seg).into_iter().filter(|o| !o.herestring).collect();
        let feeds_stdin = openers.first().is_some_and(|o| !seg.split_once(o.text.as_str()).is_some_and(|(ahead, _)| ahead.ends_with(|c: char| c.is_ascii_digit())));
        if is_python(seg) && feeds_stdin {
            if let Some(p) = program_operands("python", seg) {
                if !p.inline && p.prog.is_empty() {
                    let read = match bodies.take() {
                        Some(read) => read,
                        None => ctx.bodies(c)?,
                    };
                    let live = !openers[0].literal;
                    if bodies.insert(read).get(k).is_some_and(|body| is_literal_rewrite(body, live)) {
                        return python_block(door);
                    }
                }
            }
        }
        k += openers.len();
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a `;`-compound skeleton is a batched read when every
// segment is a bare read or a literal banner, and at least one is a read.
fn is_read_batch(ctx: &Ctx, s: &str, read: &[Vec<Word>], residue: &[bool], pred: impl Fn(usize, &str) -> bool) -> bool {
    let mut reads = 0usize;
    for (i, seg) in ctx.segments(s).iter().enumerate() {
        let seg = trim_start(seg);
        if seg.is_empty() || residue.get(i) == Some(&true) {
            continue;
        }
        let ws = read.get(i).map_or(&[][..], |ws| ws);
        let assigning = printf_assignment(ws).is_some();
        let banner = ws.first().is_some_and(|w| names_command(w, "echo") || (names_command(w, "printf") && !assigning));
        if pred(i, seg) {
            reads += 1;
        } else if !banner && !is_banner(seg, assigning) {
            return false;
        }
    }
    reads >= 1
}

// spec: guard-kit/SPEC.md §The rule roster — the composition test rules `find_glob`, `cat_file` and
// `git_grep` share: `re` finds nothing in the skeleton, read past a heredoc where the word read answers
// and no word names its stdin; the heredoc residue's segments flagged, or `None` where it composes.
fn uncomposed(ctx: &Ctx, c: &Cmd, s: &str, re: &'static str) -> Result<Option<Vec<bool>>, Fault> {
    let Some(u) = unheredoc(ctx, s) else { return Ok((!grep_q(re, s)).then(Vec::new)) };
    let read = ctx.word_read(c)?;
    Ok((!grep_q(re, &u.bare) && read.is_some_and(|r| !names_stdin(&r))).then_some(u.residue))
}

fn has_search_tool(ctx: &Ctx, t: &str) -> bool {
    ctx.host().search_tools.iter().any(|x| x == t)
}

pub fn find_glob(ctx: &Ctx) -> Decided {
    if !has_search_tool(ctx, "Glob") || has_substitution(ctx.raw(ctx.cmd())?) {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    let Some(residue) = uncomposed(ctx, ctx.cmd(), &s, r"(&&|\|\||\||&|<|>)")? else { return Ok(None) };
    let h = ctx.host();
    let read = command_read(ctx, ctx.cmd())?;
    let listing =|i: usize, _: &str| match read.get(i).and_then(|ws| ws.split_first()) {
        Some((head, args)) => names_command(head, "find") && {
            let rest = held_values(args);
            ro_invocation_clear(h, "find", &rest, &rest, false)
        },
        None => false,
    };
    if !is_read_batch(ctx, &s, &read, &residue, listing) {
        return Ok(None);
    }
    block("don't list files with a bare 'find' — use the Glob tool: it returns matching paths (registered for a later Read) and needs no permission decision at all. If your toolset carries no Glob tool, keep 'find' and pipe the listing into a read-only consumer ('find <dir> -type f | sort'), which the read-only pipeline grant allows. This fires on a lone listing and on a ';'-sequence of them (a literal echo/printf banner between them is fine); a 'find' carrying an action predicate (-exec/-delete/…), piped into a consumer, or redirected is untouched. If you genuinely need find, run it yourself with !<command>.")
}

// spec: guard-kit/SPEC.md §The rule roster — rule `find_exec`'s read of one `find` segment's words: the
// `-exec` word, its terminator and whether it runs per file, each tested by value; `None` where the
// xargs spelling would run something else.
fn exec_form(ws: &[Word]) -> Option<(usize, usize, bool)> {
    let val = |k: usize| ws[k].value.as_str();
    let mut execs = (0..ws.len()).filter(|&k| val(k) == "-exec");
    let e = execs.next()?;
    if execs.next().is_some() {
        return None;
    }
    let t = (e + 1..ws.len()).find(|&k| matches!(val(k), ";" | "+"))?;
    let placed = t + 1 == ws.len() && t >= e + 3 && val(t - 1) == "{}" && !(e + 1..t - 1).any(|k| val(k).contains("{}"));
    placed.then_some((e, t, val(t) == ";"))
}

// spec: guard-kit/SPEC.md §The rule roster — rule `find_exec`'s steer: the predicate words and the
// executed command's words as the command spelled them.
fn exec_steer(ws: &[Word], e: usize, t: usize, per_file: bool) -> String {
    let spelled = |ws: &[Word]| ws.iter().map(|w| w.spelling.as_str()).collect::<Vec<_>>().join(" ");
    format!(
        "find {} -print0 | xargs -0 {}{}",
        spelled(&ws[1..e]),
        if per_file { "-n 1 " } else { "" },
        spelled(&ws[e + 1..t - 1])
    )
}

// spec: guard-kit/SPEC.md §The reader and its views — word values joined as the declared-forms reader
// takes a dequoted segment: a blank or a newline inside a value held as the view's sentinel.
fn held_values(ws: &[Word]) -> String {
    ws.iter().map(|w| w.value.replace([' ', '\n'], "\x01").replace('\t', "\x02")).collect::<Vec<_>>().join(" ")
}

pub fn find_exec(ctx: &Ctx) -> Decided {
    let c = ctx.cmd();
    let s = ctx.view(c, SqDqHd)?;
    if !s.contains("-exec") {
        return Ok(None);
    }
    let Some(read) = ctx.word_read(c)? else {
        if ctx.segments(&s).iter().any(|seg| head_word(&command_word(seg)) == "find" && !seg.contains("{}")) {
            return unread("a 'find' whose words the word read cannot align".to_string());
        }
        return Ok(None);
    };
    let h = ctx.host();
    let heredoc = unheredoc(ctx, &s);
    if heredoc.is_some() && names_stdin(&read) {
        return Ok(None);
    }
    let escape = super::escape_char(ctx);
    for (seg, ws) in ctx.segments(&s).iter().zip(&read) {
        let seg = past_keywords(seg, seg);
        if seg.contains("{}") {
            continue;
        }
        let led = head_word(seg) == "find";
        let passed: Vec<Word> = passed_words(ws, escape).into_iter().skip_while(Word::assigns).collect();
        if !led && (seg.contains(['<', '>']) || !passed.first().is_some_and(|w| w.live == "find")) {
            continue;
        }
        let ws = &ws[ws.iter().take_while(|w| lead_keyword(&w.live)).count()..];
        let unopened_ws;
        let ws = match &heredoc {
            _ if !led => &passed[..],
            Some(_) if unopened(ctx, seg).contains(['<', '>']) => continue,
            Some(_) => {
                unopened_ws = passed_words(ws, escape);
                &unopened_ws
            }
            None => ws,
        };
        let Some((e, t, per_file)) = exec_form(ws) else { continue };
        let preds = held_values(&ws[1..e]);
        if !ro_invocation_clear(h, "find", &preds, &preds, false) {
            continue;
        }
        let bin = ws[e + 1].value.as_str();
        if bin == "xargs" || !on_ro_roster(h, bin) || !ro_invocation_clear(h, bin, &held_values(&ws[e + 2..t - 1]), "", true) {
            continue;
        }
        if matches!(bin, "sed" | "awk") && !program_clear(bin, &held_values(&ws[e + 1..t - 1])) {
            continue;
        }
        return block(format!("don't run a read-only command through 'find -exec' — pipe the listing into xargs instead: '{}' runs the same command over the same files, and the read-only pipeline grant allows it with no permission decision, while -exec is one of find's execute forms and costs one. A find carrying any other action (-execdir, -ok, -delete, -fprint), running a command outside the read-only roster, or carrying more than one -exec is untouched. If you genuinely need -exec, run it yourself with !<command>.", exec_steer(ws, e, t, per_file)));
    }
    Ok(None)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `cat_file`'s operand count: a dash-led word is an
// option until `--`, and every word behind it is a file.
fn cat_operands<'a>(args: impl Iterator<Item = &'a str>) -> usize {
    let mut ended = false;
    args.filter(|w| {
        if !ended && *w == "--" {
            ended = true;
            return false;
        }
        ended || !w.starts_with('-')
    })
    .count()
}

pub fn cat_file(ctx: &Ctx) -> Decided {
    if has_substitution(ctx.raw(ctx.cmd())?) {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    let Some(residue) = uncomposed(ctx, ctx.cmd(), &s, r"(&&|\|\||\||&|<|>)")? else { return Ok(None) };
    let read = command_read(ctx, ctx.cmd())?;
    let cat_read =|i: usize, _: &str| match read.get(i).and_then(|ws| ws.split_first()) {
        Some((head, args)) => names_command(head, "cat") && cat_operands(args.iter().map(|w| w.value.as_str())) == 1,
        None => false,
    };
    if !is_read_batch(ctx, &s, &read, &residue, cat_read) {
        return Ok(None);
    }
    block("don't read files with a bare 'cat' — use the Read tool: it returns numbered lines registered for a later Edit, and needs no permission decision at all. This fires on a lone 'cat <file>' and on a ';'-sequence of them (a literal echo/printf banner between reads is fine — batch them into one Read); a 'cat' feeding a pipe, reading a heredoc, redirecting, or concatenating multiple files in one command is composition and untouched. If you genuinely need cat, run it yourself with !<command>.")
}

pub fn git_grep(ctx: &Ctx) -> Decided {
    if !has_search_tool(ctx, "Grep") || ctx.expands(ctx.cmd(), View::Raw, has_substitution)? {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    let Some(residue) = uncomposed(ctx, ctx.cmd(), &s, r"(&&|\|\||;|\||&|<|>)")? else { return Ok(None) };
    let words = command_read(ctx, ctx.cmd())?;
    let read: Vec<Option<Vec<String>>> = git_read(ctx, ctx.cmd())?
        .into_iter()
        .enumerate()
        .filter(|(i, _)| residue.get(*i) != Some(&true) && words.get(*i).map_or(true, |ws| !ws.is_empty()))
        .map(|(_, r)| r)
        .collect();
    let [Some(passed)] = read.as_slice() else { return Ok(None) };
    let moved = match git_walk_of(passed, GitWalk::Globals) {
        Ok(globals) => globals.map_or(true, |g| g.iter().any(|g| moves_repository(g))),
        Err(what) if passed.iter().any(|w| w == "grep") => return unread(what),
        Err(_) => true,
    };
    let toks = git_walk_of(passed, GitWalk::Args).ok().flatten().unwrap_or_default();
    if moved || toks.first().map(String::as_str) != Some("grep") {
        return Ok(None);
    }
    let (mut positionals, mut want_arg, mut pat_opt) = (0usize, false, false);
    for tok in &toks[1..] {
        if want_arg {
            want_arg = false;
            continue;
        }
        match tok.as_str() {
            "--" => break,
            "--cached" | "--staged" | "--no-index" | "--untracked" => return Ok(None),
            "-e" | "-f" => {
                pat_opt = true;
                want_arg = true;
            }
            "-m" | "-A" | "-B" | "-C" | "--max-depth" | "--max-count" | "--threads" | "--context"
            | "--after-context" | "--before-context" => want_arg = true,
            t if t.starts_with('-') => {}
            _ => positionals += 1,
        }
    }
    let working_tree = if pat_opt { positionals == 0 } else { positionals == 1 };
    if !working_tree {
        return Ok(None);
    }
    block("don't search with 'git grep' over the working tree — use the Grep tool: it returns matching lines (files registered for a later Read) and needs no permission decision at all. If your toolset carries no Grep tool, bare 'grep -rn <pattern> <path>' searches the same working tree. A 'git grep' naming a revision, searching the index (--cached), or piped into a consumer is untouched — those reach beyond the working tree the Grep tool sees. If you genuinely need git grep, run it yourself with !<command>.")
}

// spec: guard-kit/SPEC.md §The generic ruleset — rule `pgrep_self_match`'s `-f` ERE with its case flag;
// `None` where `-x`/`-v` void the self-match argument or no `-f` carries the walk, `Err` naming an
// unmodelled option under `-f` (§The unread posture).
fn pgrep_pattern(toks: &[&str], spelled: bool) -> Result<Option<(bool, String)>, String> {
    let full = toks.iter().any(|t| *t == "--full" || (t.len() > 1 && t.starts_with('-') && !t.starts_with("--") && t.contains('f')));
    let unmodelled = |t: &str| if full { Err(format!("the option '{}' ahead of a '-f' pattern", t)) } else { Ok(None) };
    let (mut pat, mut have_f, mut skip, mut icase) = (String::new(), false, false, false);
    let mut open: Option<char> = None;
    for &tok in toks {
        if let Some(q) = open {
            pat.push(' ');
            pat.push_str(tok);
            if tok.ends_with(q) {
                open = None;
            }
            continue;
        }
        if skip {
            skip = false;
            continue;
        }
        if let Some(alone) = super::reach::redirect_word(tok).filter(|_| spelled) {
            skip = alone;
            continue;
        }
        match tok {
            "--full" => have_f = true,
            "--exact" | "--inverse" => return Ok(None),
            "--ignore-case" => icase = true,
            "--count" | "--newest" | "--oldest" | "--list-name" | "--list-full" | "--lightweight" => {}
            "--signal" | "--parent" | "--pgroup" | "--group" | "--session" | "--terminal" | "--euid" | "--uid"
            | "--delimiter" => skip = true,
            t if t.starts_with("--") => return unmodelled(t),
            t if t.len() >= 2 && t.starts_with('-') && t.as_bytes()[1].is_ascii_digit() => {}
            "-d" | "-P" | "-g" | "-G" | "-s" | "-t" | "-u" | "-U" => skip = true,
            t if t.starts_with('-') => {
                if t[1..].contains(['v', 'x']) {
                    return Ok(None);
                }
                for ch in t[1..].chars() {
                    match ch {
                        'f' => have_f = true,
                        'i' => icase = true,
                        'a' | 'c' | 'l' | 'n' | 'o' | 'w' => {}
                        _ => return unmodelled(t),
                    }
                }
            }
            t => {
                if !pat.is_empty() {
                    return Ok(None);
                }
                pat = t.to_string();
                for q in ['\'', '"'].into_iter().filter(|_| spelled) {
                    if t.starts_with(q) && !(t.len() > 1 && t.ends_with(q)) {
                        open = Some(q);
                    }
                }
            }
        }
    }
    if !have_f || pat.is_empty() || open.is_some() {
        return Ok(None);
    }
    if !spelled {
        return Ok(Some((icase, pat)));
    }
    for q in ['\'', '"'] {
        if pat.len() >= 2 && pat.starts_with(q) && pat.ends_with(q) {
            pat = pat[1..pat.len() - 1].to_string();
            break;
        }
    }
    if pat.is_empty() || pat.contains(['\'', '"']) {
        return Ok(None);
    }
    Ok(Some((icase, pat)))
}

pub fn pgrep_self_match(ctx: &Ctx) -> Decided {
    let raw = ctx.raw(ctx.cmd())?;
    if has_expansion(raw) {
        return Ok(None);
    }
    let mut found: Vec<(bool, String)> = Vec::new();
    let mut unmodelled = None;
    let mut take = |walked: Result<Option<(bool, String)>, String>| match walked {
        Ok(pattern) => found.extend(pattern),
        Err(what) => {
            unmodelled.get_or_insert(what);
        }
    };
    for seg in ctx.segments(raw).iter().flat_map(|s| s.split('&').map(String::from).collect::<Vec<_>>()) {
        let cmdseg = command_word(&seg);
        let toks = words(&cmdseg);
        if matches!(toks.first(), Some(&"pgrep") | Some(&"pkill")) {
            take(pgrep_pattern(&toks[1..], true));
        }
    }
    if ctx.word_read(ctx.cmd())?.is_some() {
        for passed in passed_read(ctx, ctx.cmd())? {
            for group in passed.split(|w| w.live == "&") {
                let ws = past_wrappers(ctx, group.to_vec());
                let Some((head, args)) = ws.split_first() else { continue };
                if names_command(head, "pgrep") || names_command(head, "pkill") {
                    let values: Vec<&str> = args.iter().map(|w| w.value.as_str()).collect();
                    take(pgrep_pattern(&values, false));
                }
            }
        }
    }
    for (icase, pat) in found {
        let (re_src, hay) = if icase { (pat.to_ascii_lowercase(), raw.to_ascii_lowercase()) } else { (pat.clone(), raw.to_string()) };
        let Ok(re) = Ere::compile(&re_src) else { continue };
        if !hay.split('\n').any(|l| re.is_match(l)) {
            continue;
        }
        return block(format!("don't query process liveness with 'pgrep -f {}' — '-f' matches full argv, and the harness runs this command through a wrapper whose argv carries the whole command text, pattern included, so the pattern always finds at least that wrapper: a wait loop never exits, a one-shot query always answers running, and a pkill signals its own wrapper. Nothing reds: the work finishes and the only symptom is the foreground cap absorbing an unbounded wait. Wait on the work's own artifact instead (an evidence file, a lock, an exit marker the work itself writes), or — where liveness genuinely is the condition — '{WAIT_PID}' against a PID you recorded, whoever started that producer: a child you backgrounded yourself counts, and its PID is the one you recorded at launch, one line 'pid=<n> run=<key>' in a '<key>.run' file under your gitignored scratch dir. {WAIT_LIMIT} {WAIT_RECORD} A pattern is a guess about a process table that includes the guesser; a PID is an identity. If you genuinely need pgrep, run it yourself with !<command>.", pat));
    }
    unmodelled.map_or(Ok(None), unread)
}

// spec: guard-kit/SPEC.md §The rule roster — rule `watch_interval`'s interval option.
fn carries_interval(args: &[&str]) -> bool {
    let opts = args.iter().position(|a| *a == "--").map_or(args, |end| &args[..end]);
    opts.iter().enumerate().any(|(i, a)| match *a {
        "-i" | "--interval" => i + 1 < opts.len(),
        a => (a.starts_with("-i") && !a.starts_with("--")) || a.starts_with("--interval="),
    })
}

pub fn watch_interval(ctx: &Ctx) -> Decided {
    for ws in command_read(ctx, ctx.cmd())? {
        let Some((head, args)) = ws.split_first() else { continue };
        let args: Vec<&str> = args.iter().map(|w| w.value.as_str()).collect();
        if !names_command(head, "gh") || args.get(..2) != Some(&["run", "watch"][..]) || carries_interval(&args[2..]) {
            continue;
        }
        return Ok(Some(Verdict::Advise("this 'gh run watch' carries no --interval, so it polls on gh's 3-second default tick, several REST reads per tick against the hourly limit every session on the account shares. Re-issue it as 'gh run watch <run> --interval <seconds>', one watch per run and never one per job; the interval is rule bounded_wait's calibration (guard-kit/SPEC.md §The rule roster).".to_string()).into()));
    }
    Ok(None)
}

pub fn bare_sleep(ctx: &Ctx) -> Decided {
    if has_expansion(ctx.raw(ctx.cmd())?) {
        return Ok(None);
    }
    let s = ctx.view(ctx.cmd(), SqDqHd)?;
    let commands = command_read(ctx, ctx.cmd())?;
    let sleeps = commands.iter().any(|ws| ws.first().is_some_and(|w| names_command(w, "sleep")));
    let unattributed = || if sleeps { unread("a 'sleep' the loop walk cannot attribute to a span or outside one".to_string()) } else { Ok(None) };
    let Some(span) = loop_span(&s) else { return unattributed() };
    let bare = span.iter().any(|(depth, cmdpos, tok)| tok == "sleep" && *cmdpos && *depth == 0)
        || match segment_depths(&s, ctx.segments(&s).len()) {
            Some(depths) => {
                commands.iter().zip(depths).any(|(ws, d)| d == Some(0) && ws.first().is_some_and(|w| names_command(w, "sleep")))
            }
            None => return unattributed(),
        };
    if !bare {
        return Ok(None);
    }
    block(format!("don't wait by sleeping in the foreground — a wait ends when its condition goes true, where a bare sleep ends on its duration alone and spends a full-price turn doing nothing. Background a command that *exits* on the condition ('run_in_background' wrapping '{WAIT_DONE}') and take its completion notification: it fires the moment the loop ends. {WAIT_LIMIT} {WAIT_RECORD} A dispatched agent is awaited by its own completion notification and never by a path on disk. The harness's event-stream form stays armed to its deadline after its event fires when the command it was armed with is unbounded, so it is the second choice for a single completion. Mind the polarity: 'until' takes a done predicate ('until [ -f marker ]'), while a PID's liveness is a still-running one and takes 'while' ('{WAIT_PID}') — inverted, the loop exits at once with the producer still running. Spell that PID as the literal number you read out of the .run record: a '\"$var\"' expansion in the condition is refused by the expansion rule before this steer can be followed, and the literal form is the one the bounded-wait grant recognizes. A sleep inside a condition loop is untouched — that is the sanctioned form. If you genuinely need the settle, run it yourself with !<command>."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_words(ws: &[(&str, &str)]) -> Vec<Word> {
        ws.iter().map(|(s, v)| Word::new(s, v, "")).collect()
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `cat_file`'s operand count
    #[test]
    fn a_double_dash_ends_cat_s_options() {
        let count = |ws: &[&str]| cat_operands(ws.iter().copied());
        assert_eq!(count(&["-n", "a"]), 1);
        assert_eq!(count(&["--", "-n", "a"]), 2);
        assert_eq!(count(&["-n", "--", "-n"]), 1);
        assert_eq!(count(&["a", "--", "--"]), 2);
        assert_eq!(count(&["--"]), 0);
    }

    // spec: guard-kit/SPEC.md §The rule roster — the steer prints an escaped blank, a single-quoted
    // regex backslash and an escaped glob as the command spelled them
    #[test]
    fn the_exec_steer_prints_the_words_as_spelled() {
        let ws = find_words(&[
            ("find", "find"),
            (".", "."),
            ("-regex", "-regex"),
            ("'.*\\.md'", ".*\\.md"),
            ("-name", "-name"),
            ("\\*.md", "*.md"),
            ("-exec", "-exec"),
            ("cat", "cat"),
            ("a\\ b", "a b"),
            ("'{}'", "{}"),
            ("\\;", ";"),
        ]);
        let (e, t, per_file) = exec_form(&ws).unwrap();
        assert!(per_file);
        assert_eq!(
            exec_steer(&ws, e, t, per_file),
            "find . -regex '.*\\.md' -name \\*.md -print0 | xargs -0 -n 1 cat a\\ b"
        );
        assert_eq!(held_values(&ws[e + 1..t - 1]), "cat a\x01b");
    }

    // spec: guard-kit/SPEC.md §The rule roster — the terminator is the word whose value is `;` or
    // `+`, so a quoted backslash-semicolon ends nothing and an escaped command word is its name
    #[test]
    fn the_exec_form_reads_values() {
        let quoted = find_words(&[("find", "find"), (".", "."), ("-exec", "-exec"), ("cat", "cat"), ("'{}'", "{}"), ("'\\;'", "\\;")]);
        assert_eq!(exec_form(&quoted), None);
        let escaped = find_words(&[("find", "find"), (".", "."), ("-exec", "-exec"), ("\\cat", "cat"), ("'{}'", "{}"), ("+", "+")]);
        assert_eq!(exec_form(&escaped), Some((2, 5, false)));
        let twice = find_words(&[("find", "find"), ("-exec", "-exec"), ("cat", "cat"), ("'{}'", "{}"), ("+", "+"), ("-exec", "-exec")]);
        assert_eq!(exec_form(&twice), None);
        let trailing = find_words(&[("find", "find"), ("-exec", "-exec"), ("cat", "cat"), ("'{}'", "{}"), ("+", "+"), ("-print", "-print")]);
        assert_eq!(exec_form(&trailing), None);
    }

    // spec: guard-kit/SPEC.md §The rule roster — the sed check clears a read and withholds every write
    // or execute spelling, and every command letter it does not model
    #[test]
    fn the_sed_check_withholds_every_write_and_execute_spelling() {
        for ok in ["5,10p", "s/a/b/g", "/x/,/y/p", "$!N;P;D", "1~2{p;d}", "y/ab/cd/", "s|a|b|2", "0,/re/I p", "r notes.md"] {
            assert!(sed_script_clear(ok), "{} should clear", ok);
        }
        for no in ["w out", "s/a/b/w out", "s/a/b/e", "1e ls", "W out", "v", "s/a/b", "{p", "L"] {
            assert!(!sed_script_clear(no), "{} should withhold", no);
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — the awk check skips strings, regexes and comments, and
    // withholds `system`, a pipe, `@`, a print redirect and an unterminated literal
    #[test]
    fn the_awk_check_withholds_every_write_and_execute_spelling() {
        for ok in [
            "{s+=$1} END {print s}",
            "{print \"a > b | c\"}",
            "/^## A/,/^## B/",
            "NR==3||NR==13",
            "{print ($1 > 2)}",
            "$1 > 5 {print}",
            "{x = y / 2; print x} # > out",
            "{getline line < \"f\"; print line}",
        ] {
            assert!(awk_program_clear(ok), "{} should clear", ok);
        }
        for no in [
            "BEGIN {system(\"ls\")}",
            "{print > \"out\"}",
            "{printf(\"%s\", $1) >> \"out\"}",
            "{print | \"sort\"}",
            "{\"date\" | getline d}",
            "{print |& \"cmd\"}",
            "@include \"x\"",
            "{print \"open",
            "/open",
        ] {
            assert!(!awk_program_clear(no), "{} should withhold", no);
        }
    }

    fn code_of(tool: &str, args: &str) -> Option<Vec<String>> {
        program_walk(tool, args.split(' ').map(String::from).collect()).map(|p| p.code)
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `inline_eval` reads every code argument its walk sizes
    #[test]
    fn the_code_walks_record_each_inline_argument() {
        assert_eq!(code_of("perl", "-e X -E Y"), Some(vec!["X".into(), "Y".into()]));
        assert_eq!(code_of("perl", "-neX"), Some(vec!["X".into()]));
        assert_eq!(code_of("perl", "-pi.bak -e X f"), Some(vec!["X".into()]));
        assert_eq!(code_of("node", "--no-warnings -r ts-node -e X"), Some(vec!["X".into()]));
        assert_eq!(code_of("node", "--eval=X"), Some(vec!["X".into()]));
        assert_eq!(code_of("node", "x.js -e X"), Some(vec![]));
        assert_eq!(code_of("node", "--inspect -e X"), None);
        assert_eq!(code_of("ruby", "-rjson -ne X"), Some(vec!["X".into()]));
        assert_eq!(code_of("ruby", "-I lib -W0 -eX"), Some(vec!["X".into()]));
        assert_eq!(code_of("ruby", "--disable-gems -e X"), Some(vec!["X".into()]));
        assert_eq!(code_of("ruby", "-h"), None);
        assert_eq!(code_of("python", "-I -c X"), Some(vec!["X".into()]));
        assert_eq!(code_of("python", "x.py -c X"), Some(vec![]));
        assert_eq!(code_of("perl", "x.pl -e X"), Some(vec![]));
        assert_eq!(code_of("ruby", "x.rb -e X"), Some(vec![]));
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `watch_interval`'s interval option, up to a `--`
    #[test]
    fn an_interval_option_is_read_in_each_spelling_before_the_end_of_options() {
        for (args, want) in [
            (&["123", "--interval", "30"][..], true),
            (&["--interval=30", "123"][..], true),
            (&["-i", "30", "123"][..], true),
            (&["-i30", "123"][..], true),
            (&["123", "--exit-status"][..], false),
            (&["123", "-i"][..], false),
            (&["123", "--", "-i30"][..], false),
            (&["--interval-x", "123"][..], false),
        ] {
            assert_eq!(carries_interval(args), want, "{args:?}");
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — a spelling is a call form at a word start, never a substring
    #[test]
    fn a_spelling_matches_only_as_a_call_form_at_a_word_start() {
        let lang = |name: &str| LANGUAGES.iter().find(|l| l.named(name)).expect("a table language");
        assert!(lang("python3.12").fires("exec(open(f).read())"));
        assert!(lang("python").fires("import runpy; runpy.run_path(f)"));
        assert!(lang("python3").fires("eval(sys.stdin.read())"));
        assert!(!lang("python3").fires("ast.literal_eval(open(f).read())"));
        assert!(!lang("python3").fires("re.compile(p); open(f)"));
        assert!(!lang("python3").fires("eval(\"1+1\")"));
        assert!(!lang("python3").fires("print(open(f).read())"));
        assert!(LANGUAGES.iter().all(|l| !l.named("python3.") && !l.named("python3.x") && !l.named("deno")));
        assert!(lang("node").fires("eval(require(\"fs\").readFileSync(\"x.js\"))"));
        assert!(lang("nodejs").fires("vm.runInNewContext(readFileSync(f))"));
        assert!(!lang("node").fires("JSON.parse(require(\"fs\").readFileSync(f))"));
        assert!(lang("perl").fires("eval do { local $/; open my $f, \"<\", \"x.pl\"; <$f> }"));
        assert!(lang("perl").fires("do \"x.pl\""));
        assert!(lang("perl").fires("eval <STDIN>"));
        assert!(!lang("perl").fires("do { 1 }; open my $f, \"<\", \"x\""));
        assert!(lang("ruby").fires("eval(File.read(\"x.rb\"))"));
        assert!(lang("ruby").fires("load \"x.rb\""));
        assert!(!lang("ruby").fires("evaluate(gets)"));
        assert!(!lang("ruby").fires("loaded = File.read(f)"));
    }
}
