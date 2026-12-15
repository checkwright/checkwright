// spec: canon-kit/SPEC.md §check-procedure-declaration — a procedure section says whether one command
// runs it, a long procedure names that command, and a declared command still resolves where the tree
// decides it
use super::command_liveness::{flag_mode, load_verbs, walk_tree, Flags};
use super::docs_cmd::invocations;
use super::fence_command_head::{dirname, tracked_files, tracked_path, Ctx};
use crate::bashscan;
use crate::exit::Fault;
use crate::spec;
use crate::walk;
use std::collections::HashSet;
use std::path::Path;

const GLOBS_KNOB: &str = "CANON_KIT_PROCEDURE_GLOBS";
const HEADINGS_KNOB: &str = "CANON_KIT_PROCEDURE_HEADINGS";
const STEPS_KNOB: &str = "CANON_KIT_PROCEDURE_STEPS_MAX";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-procedure-declaration: {}", e);
            e.status()
        }
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Declaration {
    None,
    Steps,
    Command(String),
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — the shared reader's answer for one section:
// its heading, its declaration, its own body's step count, and the `Procedure:` lines it holds past
// the first
#[derive(Debug)]
pub(crate) struct Section {
    pub(crate) line: usize,
    pub(crate) heading: String,
    pub(crate) declaration: Declaration,
    pub(crate) steps: usize,
    pub(crate) stray: Vec<usize>,
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — `^#{2,6}[[:space:]]+`; `Some` carries the
// heading text
fn heading_text(line: &str) -> Option<&str> {
    let run = line.bytes().take_while(|b| *b == b'#').count();
    let next = line.as_bytes().get(run)?;
    if !(2..=6).contains(&run) || !matches!(next, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r') {
        return None;
    }
    Some(line[run..].trim_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']))
}

fn procedure_rest(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("Procedure:")?;
    if rest.trim().is_empty() {
        return Some("");
    }
    rest.starts_with([' ', '\t']).then_some(rest)
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — one code span wrapping the whole command is
// removed, so the rendered and the plain spelling declare one command; the closing run is matched
// before any slice, so a multibyte last character is never cut
fn command_of(rest: &str) -> String {
    let t = rest.trim();
    let run = t.bytes().take_while(|b| *b == b'`').count();
    let ticks = &t[..run];
    if run > 0 && t.len() > 2 * run && t.ends_with(ticks) && t.as_bytes()[t.len() - run - 1] != b'`' {
        let inner = &t[run..t.len() - run];
        if !inner.contains(ticks) {
            return inner.trim().to_string();
        }
    }
    t.to_string()
}

fn is_step(line: &str) -> bool {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let b = line.as_bytes();
    (1..=9).contains(&digits)
        && matches!(b.get(digits), Some(b'.' | b')'))
        && matches!(b.get(digits + 1), Some(b' ' | b'\t'))
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — the one reader of the declaration grammar,
// pure over a file's text; the gate and guard-kit's prior-art advisory both call it
pub(crate) fn sections(text: &str) -> Vec<Section> {
    let lines: Vec<&str> = text.lines().collect();
    let skip = spec::front_matter_span(&lines);
    let mut out: Vec<Section> = Vec::new();
    let mut fence = spec::Fence::with_tilde();
    let mut first_seen = false;
    for (idx, raw) in lines.iter().enumerate().skip(skip) {
        let ln = idx + 1;
        let was_open = fence.is_open();
        if fence.delimits(raw) {
            first_seen = true;
            continue;
        }
        if was_open {
            continue;
        }
        if let Some(h) = heading_text(raw) {
            out.push(Section { line: ln, heading: h.to_string(), declaration: Declaration::None, steps: 0, stray: Vec::new() });
            first_seen = false;
            continue;
        }
        let Some(s) = out.last_mut() else {
            continue;
        };
        if raw.trim().is_empty() {
            continue;
        }
        let rest = procedure_rest(raw);
        if !first_seen {
            first_seen = true;
            if let Some(r) = rest {
                s.declaration = if r.trim() == "steps" { Declaration::Steps } else { Declaration::Command(command_of(r)) };
                continue;
            }
        }
        if rest.is_some() {
            s.stray.push(ln);
        } else if is_step(raw) {
            s.steps += 1;
        }
    }
    out
}

fn relative_path(w: &str) -> bool {
    w.contains('/')
        && walk::path_root(w).is_none()
        && !w.starts_with('~')
        && !w.contains(['$', '<', '>', '{', '}', '*', '?', '[', ']', '`'])
}

struct Verbs {
    tree: super::command_liveness::Node,
    source: String,
    flags: Flags,
}

#[derive(Default)]
struct Tally {
    commands: usize,
    steps: usize,
    by_path: usize,
    by_arm: usize,
    found: Vec<String>,
    arms: HashSet<char>,
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — a segment's program word is one shell word
// read by the crate's shell scanner, its quotes removed, with the words after it as the scanner
// left them
fn program_word(segment: &str) -> Option<(String, Vec<String>)> {
    let head = bashscan::command_heads(segment).into_iter().next()?;
    let mut operands = head.operands;
    let word = if matches!(head.word.as_str(), "bash" | "sh" | "source" | ".") {
        let at = operands.iter().position(|w| !w.starts_with('-'))?;
        let rest = operands.split_off(at + 1);
        let word = operands.pop()?;
        operands = rest;
        word
    } else {
        head.word
    };
    Some((quotes_removed(&word), operands))
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — the shell's quote removal: a quote pair
// and a backslash outside single quotes escaping the byte after it
fn quotes_removed(word: &str) -> String {
    let (mut out, mut sq, mut dq) = (String::new(), false, false);
    let mut chars = word.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' if !dq => sq = !sq,
            '"' if !sq => dq = !dq,
            '\\' if !sq => match chars.next() {
                Some(n) if !dq || matches!(n, '$' | '`' | '"' | '\\') => out.push(n),
                Some(n) => {
                    out.push('\\');
                    out.push(n);
                }
                None => out.push('\\'),
            },
            _ => out.push(c),
        }
    }
    out
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — arm D: each segment's program word, by the
// path check against the index and by the arm check down the verb tree
fn judge_command(ctx: &Ctx, verbs: &Verbs, docdir: &str, cmd: &str) -> (bool, bool, Vec<String>) {
    let (mut by_path, mut by_arm) = (false, false);
    let mut found = Vec::new();
    for inv in invocations(cmd, true) {
        let Some((word, operands)) = program_word(&inv.segment) else {
            continue;
        };
        let prog = word.strip_prefix("./").unwrap_or(&word);
        if relative_path(prog) {
            by_path = true;
            if tracked_path(ctx, docdir, prog).is_none() {
                found.push(format!("path: `{}`: `{}` names no file the index tracks", inv.segment, prog));
            }
        }
        if verbs.tree.children.contains_key(prog) {
            by_arm = true;
            let toks: Vec<&str> = std::iter::once(prog).chain(operands.iter().map(String::as_str)).collect();
            if let Some(why) = walk_tree(&verbs.tree, &toks, verbs.flags) {
                found.push(format!("arm: `{}`: {}", inv.segment, why));
            }
        }
    }
    (by_path, by_arm, found)
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — arms A to C, read off the section alone
fn shape_findings(s: &Section, bound: Option<usize>, headings: &[crate::ere::Ere]) -> Vec<(char, String)> {
    let mut out: Vec<(char, String)> =
        s.stray.iter().map(|ln| ('C', format!("a `Procedure:` line at line {}, past the section's first line", ln))).collect();
    match &s.declaration {
        Declaration::Steps if s.steps == 0 => out.push(('A', "a steps procedure with no step".to_string())),
        Declaration::Steps => {
            if let Some(max) = bound.filter(|m| s.steps > *m) {
                out.push(('A', format!("a steps procedure of {} steps, past the bound of {}", s.steps, max)));
            }
        }
        Declaration::Command(c) if c.is_empty() => out.push(('C', "a command declaration with no command".to_string())),
        Declaration::Command(_) => {}
        Declaration::None => {
            if s.steps > 0 && headings.iter().any(|re| re.is_match(&s.heading)) {
                out.push(('B', format!("{} step(s) under a selected heading, with no declaration", s.steps)));
            }
        }
    }
    out
}

// spec: canon-kit/SPEC.md §check-procedure-declaration — read only when the corpus declares a
// command: no repository refuses, and the verb source's own exits stand
fn resolvers(top: Option<String>, root: &str) -> Result<(Ctx, Verbs), Fault> {
    let top = top.ok_or_else(|| Fault::refused("not a git repository — a command declaration's path cannot be held to the index"))?;
    let flags = flag_mode()?;
    let (tree, source) = load_verbs(root)?;
    let ctx = Ctx {
        tracked: tracked_files(&top).map_err(Fault::tool)?,
        cwd: walk::cwd().map_err(Fault::tool)?,
        top,
        programs: HashSet::new(),
    };
    Ok((ctx, Verbs { tree, source, flags }))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let globs = crate::walk::knob_array(GLOBS_KNOB).map_err(Fault::refused)?;
    let headings: Vec<crate::ere::Ere> = crate::walk::knob_array(HEADINGS_KNOB)
        .map_err(Fault::refused)?
        .iter()
        .map(|p| spec::compile_pattern(p, HEADINGS_KNOB))
        .collect::<Result<_, _>>()
        .map_err(Fault::refused)?;
    let raw_bound = walk::knob_scalar(STEPS_KNOB).map_err(Fault::refused)?;
    let bound: Option<usize> = match raw_bound.as_str() {
        "off" => None,
        b => Some(b.parse().map_err(|_| {
            Fault::refused(format!("{} is '{}', not a non-negative integer or off despite table validation", STEPS_KNOB, b))
        })?),
    };
    let mut files: Vec<String> = if globs.is_empty() {
        Vec::new()
    } else {
        walk::glob_corpus(Path::new(root), &globs)
            .map_err(Fault::input)?
            .into_iter()
            .filter(|p| p.is_file())
            .map(|p| spec::strip_dot_slash(&p.display().to_string()))
            .collect()
    };
    files.sort();
    files.dedup();

    let mut read: Vec<(String, Vec<Section>)> = Vec::new();
    for f in &files {
        let text = spec::read_text(Path::new(f)).map_err(|e| Fault::input(format!("cannot read {}: {}", f, e)))?;
        read.push((f.clone(), sections(&text)));
    }
    let declares_command = read.iter().flat_map(|(_, s)| s).any(|s| matches!(s.declaration, Declaration::Command(_)));
    let resolvers = if declares_command { Some(resolvers(walk::toplevel_opt().map_err(Fault::tool)?, root)?) } else { None };

    let mut t = Tally::default();
    for (f, secs) in &read {
        for s in secs {
            let at = format!("  {}:{}: '{}'", f, s.line, s.heading);
            for (arm, why) in shape_findings(s, bound, &headings) {
                t.arms.insert(arm);
                t.found.push(format!("{}: arm {}: {}", at, arm, why));
            }
            match &s.declaration {
                Declaration::Steps => t.steps += 1,
                Declaration::Command(c) => {
                    t.commands += 1;
                    if let Some((ctx, verbs)) = resolvers.as_ref().filter(|_| !c.is_empty()) {
                        let (by_path, by_arm, found) = judge_command(ctx, verbs, &dirname(f), c);
                        t.by_path += usize::from(by_path);
                        t.by_arm += usize::from(by_arm);
                        for why in found {
                            t.arms.insert('D');
                            t.found.push(format!("{}: arm D: {}", at, why));
                        }
                    }
                }
                Declaration::None => {}
            }
        }
    }

    if !t.found.is_empty() {
        println!("check-procedure-declaration: {} procedure finding(s) across {} file(s):", t.found.len(), files.len());
        for f in &t.found {
            println!("{}", f);
        }
        let help = [
            ('A', "name the command that runs the steps: `Procedure: <command>`"),
            ('B', "open the section with `Procedure: <command>`, or `Procedure: steps` for a short list"),
            ('C', "move the declaration to the section's first line, with its command"),
            ('D', "correct the declared command to one the tree carries, or restore what it names"),
        ];
        for (arm, line) in help {
            if t.arms.contains(&arm) {
                println!("  help: {}", line);
            }
        }
        return Ok(1);
    }
    if files.is_empty() {
        println!("PROCEDURE-DECLARATION: clean (not applicable: no file in the corpus — 0 procedure(s) to read)");
        return Ok(0);
    }
    let source = resolvers.as_ref().map_or("no command declared", |(_, v)| v.source.as_str());
    println!(
        "PROCEDURE-DECLARATION: clean ({} file(s); {} command procedure(s), {} steps procedure(s); {} judged by the path check, {} by the arm check ({}))",
        files.len(),
        t.commands,
        t.steps,
        t.by_path,
        t.by_arm,
        source
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Section {
        let mut s = sections(text);
        assert_eq!(s.len(), 1, "{:?}", s);
        s.remove(0)
    }

    // spec: canon-kit/SPEC.md §check-procedure-declaration — the hand-read heading is the kit
    // literal's match
    #[test]
    fn the_heading_reader_is_the_kit_literal() {
        let re = crate::ere::Ere::compile("^#{2,6}[[:space:]]+").unwrap();
        for l in ["## A", "###\tB", "###### C", "####### D", "# E", "##F", "##", "## ", " ## G", "##\x0bH"] {
            assert_eq!(heading_text(l).is_some(), re.is_match(l), "{:?}", l);
        }
        assert_eq!(heading_text("##  Install  "), Some("Install"));
    }

    #[test]
    fn the_declaration_is_the_own_bodys_first_non_blank_line() {
        assert_eq!(one("## R\n\nProcedure: `make release`\n").declaration, Declaration::Command("make release".into()));
        assert_eq!(one("## R\nProcedure: make release\n").declaration, Declaration::Command("make release".into()));
        assert_eq!(one("## R\nProcedure: ``a `b` c``\n").declaration, Declaration::Command("a `b` c".into()));
        assert_eq!(one("## R\nProcedure: `a` and `b`\n").declaration, Declaration::Command("`a` and `b`".into()));
        assert_eq!(one("## R\nProcedure: steps\n1. a\n").declaration, Declaration::Steps);
        assert_eq!(one("## R\nProcedure:\n").declaration, Declaration::Command(String::new()));
        assert_eq!(one("## R\nProcedure: ``\n").declaration, Declaration::Command("``".into()));
        assert_eq!(one("## R\nProcedure: `make café`\n").declaration, Declaration::Command("make café".into()));
        assert_eq!(one("## R\nProcedure: `make café\n").declaration, Declaration::Command("`make café".into()));
        assert_eq!(one("## R\nProcedure: `é`\n").declaration, Declaration::Command("é".into()));
        assert_eq!(one("## R\nProcedure: ``é`\n").declaration, Declaration::Command("``é`".into()));
        assert_eq!(one("## R\nProcedure: `é``\n").declaration, Declaration::Command("`é``".into()));
        assert_eq!(one("## R\nProcedures: x\n").declaration, Declaration::None);
        assert_eq!(one("## R\n```\nProcedure: x\n```\n").declaration, Declaration::None);
        let later = one("## R\nText.\n\nProcedure: x\n");
        assert_eq!(later.declaration, Declaration::None);
        assert_eq!(later.stray, vec![4]);
    }

    #[test]
    fn a_step_is_an_unindented_ordered_item_outside_a_fence() {
        let s = one("## R\n1. a\n2) b\n   3. nested\n- c\n10.x\n```\n4. fenced\n```\n123456789. d\n1234567890. e\n");
        assert_eq!(s.steps, 3);
    }

    #[test]
    fn a_subsection_owns_its_steps_and_a_level_one_line_is_no_heading() {
        let s = sections("---\n## not a heading\n---\n# Top\n1. pre\n## A\n1. a\n### B\nProcedure: steps\n1. b\n2. c\n# one\n3. d\n");
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].line, s[0].heading.as_str(), s[0].steps), (6, "A", 1));
        assert_eq!((s[1].line, s[1].heading.as_str(), s[1].steps), (8, "B", 3));
        assert_eq!(s[1].declaration, Declaration::Steps);
    }

    #[test]
    fn the_bound_reds_a_long_steps_procedure_and_off_keeps_the_empty_one() {
        let long = one("## R\nProcedure: steps\n1. a\n2. b\n3. c\n");
        let empty = one("## R\nProcedure: steps\n");
        let arms = |s: &Section, b| shape_findings(s, b, &[]).into_iter().map(|(a, _)| a).collect::<Vec<_>>();
        assert_eq!(arms(&long, Some(2)), vec!['A']);
        assert_eq!(arms(&long, Some(3)), Vec::<char>::new());
        assert_eq!(arms(&long, None), Vec::<char>::new());
        assert_eq!(arms(&empty, None), vec!['A']);
        let undeclared = one("## Install it\n1. a\n");
        let set = [crate::ere::Ere::compile("^Install").unwrap()];
        assert_eq!(shape_findings(&undeclared, Some(2), &set).len(), 1);
        assert!(shape_findings(&undeclared, Some(2), &[]).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-procedure-declaration — the both-sources refusal is the knob
    // table's, held by its own test
    #[test]
    fn arm_ds_resolvers_refuse_no_repository_and_fail_an_unreadable_verb_list() {
        let knobs = crate::knobenv::lock();
        knobs.set("CANON_KIT_COMMAND_LIVENESS_VERBS_FILE", "no-such-verbs.txt");
        let none = resolvers(None, ".").err().map(|e| e.status());
        let unreadable = resolvers(Some(".".into()), ".").err().map(|e| e.status());
        knobs.remove("CANON_KIT_COMMAND_LIVENESS_VERBS_FILE");
        assert_eq!(none, Some(crate::exit::REFUSED));
        assert_eq!(unreadable, Some(crate::exit::INPUT));
    }

    // spec: canon-kit/SPEC.md §check-procedure-declaration — arm D reads each segment's program word
    // after an assignment prefix and through an interpreter head
    #[test]
    fn arm_d_reads_each_segments_program_word() {
        let words = |c: &str| invocations(c, true).into_iter().filter_map(|i| program_word(&i.segment)).map(|(w, _)| w).collect::<Vec<_>>();
        assert_eq!(words("A=1 B=2 ./bin/x.sh run && bash -e lib/y.sh | make"), vec!["./bin/x.sh", "lib/y.sh", "make"]);
        assert_eq!(words("source tools/env; . other/env"), vec!["tools/env", "other/env"]);
        assert_eq!(words("bash -x"), Vec::<String>::new());
        assert!(invocations("A=1 bin/x.sh", false)[0].words[0] == "A=1");
        assert_eq!(words(r#"bash "bin/my tool.sh" run; 'lib/a b.sh'; A="x y" bin/my\ tool.sh"#), vec!["bin/my tool.sh", "lib/a b.sh", "bin/my tool.sh"]);
        assert_eq!(words(r#""bin/a\"b" && 'c\d'/e"#), vec!["bin/a\"b", "c\\d/e"]);
        assert_eq!(program_word(r#"bin/tool.sh "two words" run"#).map(|(_, o)| o), Some(vec!["\"two words\"".to_string(), "run".to_string()]));
        for (w, judged) in [
            ("bin/x.sh", true),
            ("x.sh", false),
            ("/opt/x.sh", false),
            ("~/x.sh", false),
            ("$ROOT/x.sh", false),
            ("<dir>/x.sh", false),
            ("C:/x.sh", false),
        ] {
            assert_eq!(relative_path(w), judged, "{}", w);
        }
    }
}
