// spec: context-kit/SPEC.md §The load limits — the harness's import syntax, one reader for the
// check's unresolved-import red and the report's delivery block
use crate::exit::Fault;
use crate::gates::rust_orphan_module::join;
use crate::{proc, programs, spec, walk};
use std::path::Path;

const DEPTH: usize = 4;

pub struct Unresolved {
    pub file: String,
    pub line: usize,
    pub path: String,
}

#[derive(Default)]
pub struct Imports {
    pub surfaces: usize,
    pub resolved: usize,
    pub unresolved: Vec<Unresolved>,
}

fn blank(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

// spec: context-kit/SPEC.md §The load limits — the text a path reads as: `./` or `../` first, or a
// last segment ending in an extension; anything else is a mention
fn reads_as_path(text: &str) -> bool {
    let named = text.rsplit('/').next().and_then(|s| s.rsplit_once('.')).map_or("", |(_, ext)| ext);
    text.starts_with("./") || text.starts_with("../") || (!named.is_empty() && named.bytes().all(|b| b.is_ascii_alphanumeric()))
}

// spec: context-kit/SPEC.md §The load limits — `@` at the line's start or after a blank, its path
// ending at a blank no backslash escapes
fn on_line(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let opens = b[i] == b'@' && (i == 0 || blank(b[i - 1]));
        i += 1;
        if !opens {
            continue;
        }
        let start = i;
        while i < b.len() && (!blank(b[i]) || b[i - 1] == b'\\') {
            i += 1;
        }
        let path = line[start..i].replace("\\ ", " ");
        if reads_as_path(&path) {
            out.push(path);
        }
    }
    out
}

// spec: context-kit/SPEC.md §The load report — a line that is an import and nothing else
pub fn sole(line: &str) -> bool {
    let line = line.trim();
    matches!(&on_line(line)[..], [one] if line.len() == 1 + one.replace(' ', "\\ ").len())
}

fn lead(line: &str) -> &str {
    line.trim_start_matches([' ', '\t'])
}

// spec: context-kit/SPEC.md §The load limits — the column a line's text starts at, a tab running to
// the next multiple of four
fn column(line: &str) -> usize {
    line.bytes().take_while(|b| blank(*b)).fold(0, |c, b| if b == b'\t' { c + 4 - c % 4 } else { c + 1 })
}

// spec: context-kit/SPEC.md §The load limits — a line past its quote markers, at most `held` of them,
// and how many it opened with; `deep` is a line whose indentation is no code
fn unquoted(mut line: &str, held: usize, deep: bool) -> (usize, &str) {
    let mut depth = 0;
    while depth < held && (deep || depth > 0 || column(line) < CODE) {
        let Some(rest) = lead(line).strip_prefix('>') else { break };
        line = rest.strip_prefix(' ').unwrap_or(rest);
        depth += 1;
    }
    (depth, line)
}

// spec: context-kit/SPEC.md §The load limits — a paragraph with its code spans and the comments closed
// on their own line blanked, whichever opens first, every line break kept; an escaped backtick opens no
// span
fn readable(text: &str) -> String {
    let mut b = text.as_bytes().to_vec();
    let mut at = 0;
    while at < b.len() {
        let tick = text[at..].find('`').map(|t| at + t);
        let comment = text[at..].find("<!--").map(|c| at + c);
        let (start, end, next) = match (tick, comment) {
            (Some(t), c) if c.map_or(true, |c| t < c) => {
                let escaped = b[at..t].iter().rev().take_while(|x| **x == b'\\').count() % 2 == 1;
                let run = b[t..].iter().take_while(|x| **x == b'`').count();
                match spec::code_spans(&b[t..]).first() {
                    _ if escaped => (t, t, t + 1),
                    Some((0, e)) => (t, t + e, t + e),
                    _ => (t, t, t + run),
                }
            }
            (_, Some(c)) => match text[c..].lines().next().and_then(|l| l.find("-->")) {
                Some(close) => (c, c + close + 3, c + close + 3),
                None => (c, c, c + 4),
            },
            _ => break,
        };
        b[start..end].iter_mut().filter(|x| **x != b'\n').for_each(|x| *x = b' ');
        at = next;
    }
    String::from_utf8_lossy(&b).into_owned()
}

#[derive(Default)]
struct Paragraph<'a> {
    lines: Vec<(usize, &'a str)>,
    found: Vec<(usize, String)>,
}

impl<'a> Paragraph<'a> {
    fn end(&mut self) {
        let text: Vec<&str> = self.lines.iter().map(|(_, l)| *l).collect();
        let text = readable(&text.join("\n"));
        for ((n, _), line) in self.lines.drain(..).zip(text.split('\n')) {
            self.found.extend(on_line(line).into_iter().map(|p| (n, p)));
        }
    }

    fn whole(&mut self, n: usize, line: &'a str) {
        self.end();
        self.lines.push((n, line));
        self.end();
    }
}

const CODE: usize = 4;

// spec: context-kit/SPEC.md §The load limits — a rule: three or more of one mark, blanks between them
// or none
fn rule(line: &str) -> bool {
    ["-", "*", "_"].iter().any(|m| line.matches(m).count() > 2 && line.trim_matches(|c| blank_or(c, m)).is_empty())
}

fn blank_or(c: char, mark: &str) -> bool {
    c == ' ' || c == '\t' || mark.contains(c)
}

fn underline(line: &str) -> bool {
    let t = line.trim();
    t.len() > 2 && t.bytes().all(|b| b == b'=')
}

// spec: context-kit/SPEC.md §The load limits — a line past the block comments it opens with, none
// where one of them stays open
fn past_comments(mut line: &str) -> Option<&str> {
    while let Some(body) = lead(line).strip_prefix("<!--") {
        line = &body[body.find("-->")? + 3..];
    }
    Some(line)
}

// spec: context-kit/SPEC.md §The load limits — a block that starts left of an item's text ends the item
fn leave(items: &mut Vec<usize>, at: usize) {
    while items.last().is_some_and(|i| at < *i) {
        items.pop();
    }
}

// spec: context-kit/SPEC.md §The load limits — each import outside code spans, code blocks and block
// comments, under its line number
fn imports(text: &str) -> Vec<(usize, String)> {
    let mut fence = spec::Fence::with_tilde();
    let (mut comment, mut held, mut depth) = (false, 0, 0);
    let mut lists: [Vec<usize>; 2] = Default::default();
    let mut para = Paragraph::default();
    for (n, raw) in text.lines().enumerate().map(|(i, l)| (i + 1, l)) {
        let inside = comment || fence.is_open();
        let deep = depth > 0 || !lists[0].is_empty() || !para.lines.is_empty();
        let (quotes, mut line) = unquoted(raw, if inside { held } else { usize::MAX }, deep);
        if inside && quotes < held {
            fence.reset();
            comment = false;
        }
        if fence.is_open() {
            fence.delimits(line);
            continue;
        }
        if comment {
            let Some(close) = line.find("-->") else { continue };
            let rest = past_comments(&line[close + 3..]);
            comment = rest.is_none();
            para.whole(n, rest.unwrap_or(""));
            continue;
        }
        if quotes > 0 {
            leave(&mut lists[0], column(raw));
        }
        if quotes != depth {
            para.end();
            if quotes > 0 {
                lists[1].clear();
            }
            depth = quotes;
        }
        let items = &mut lists[usize::from(depth > 0)];
        if lead(line).is_empty() {
            para.end();
            continue;
        }
        let mut at = column(line);
        let opens = |items: &Vec<usize>, at: usize| at < items.last().map_or(0, |i| *i) + CODE;
        if para.lines.is_empty() {
            leave(items, at);
        }
        while opens(items, at) && !rule(line) {
            let Some(end) = spec::list_marker_end(line) else { break };
            let mark = lead(&line[..end]).trim_end();
            if !para.lines.is_empty() && items.is_empty() && mark.len() > 1 && !matches!(mark, "1." | "1)") {
                break;
            }
            para.end();
            leave(items, at);
            let rest = &line[end..];
            let (after, gap) = (at + mark.len() + 1, column(rest));
            line = rest;
            at = after + gap;
            items.push(if gap < CODE { at } else { after });
        }
        if !opens(items, at) {
            if !para.lines.is_empty() {
                para.lines.push((n, line));
            }
            continue;
        }
        let spanned = lead(line).starts_with("```") && lead(line).trim_start_matches('`').contains('`');
        if !spanned && fence.delimits(line) {
            para.end();
            leave(items, at);
            held = depth;
            continue;
        }
        let comments = lead(line).starts_with("<!--");
        let heading = spec::prose_heading_level(line) > 0;
        if comments || heading || rule(line) {
            leave(items, at);
        }
        if comments {
            held = depth;
            let rest = past_comments(line);
            comment = rest.is_none();
            para.whole(n, rest.unwrap_or(""));
        } else if heading || rule(line) || underline(line) || spec::is_table_row(line) {
            para.whole(n, line);
        } else {
            para.lines.push((n, line));
        }
    }
    para.end();
    para.found
}


// spec: context-kit/SPEC.md §The load limits — a path from the home directory or the filesystem
// root belongs to one machine
fn one_machines(path: &str) -> bool {
    path.starts_with('~') || walk::path_root(path).is_some()
}

fn beside(file: &str, path: &str) -> String {
    let dir = file.rsplit_once('/').map_or("", |(d, _)| d);
    format!("{}{}", if walk::path_root(file) == Some("") { "/" } else { "" }, join(dir, path))
}

fn ignored(path: &str) -> Result<bool, Fault> {
    let asked = proc::run(&programs::GIT, &["check-ignore", "-q", "--", path]).map_err(Fault::tool)?;
    Ok(asked.code() == Some(0))
}

// spec: context-kit/SPEC.md §The load limits — every import the surfaces reach, nearest first, a file
// read once; a surface that does not exist holds none
pub fn scan(surfaces: &[String]) -> Result<Imports, Fault> {
    let mut found = Imports::default();
    let mut files: Vec<(String, usize)> = Vec::new();
    for s in surfaces.iter().filter(|s| Path::new(s).is_file()) {
        files.push((s.clone(), 0));
    }
    found.surfaces = files.len();
    let mut at = 0;
    while let Some((file, depth)) = files.get(at).cloned() {
        at += 1;
        if depth == DEPTH {
            continue;
        }
        let bytes = std::fs::read(&file).map_err(|e| Fault::input(format!("cannot read {}: {}", file, e)))?;
        for (line, path) in imports(&String::from_utf8_lossy(&bytes)) {
            let target = beside(&file, &path);
            if one_machines(&path) || ignored(&target)? {
                continue;
            }
            if !Path::new(&target).is_file() {
                if path.contains('/') || path.ends_with(".md") {
                    found.unresolved.push(Unresolved { file: file.clone(), line, path });
                }
                continue;
            }
            found.resolved += 1;
            if !files.iter().any(|(f, _)| *f == target) {
                files.push((target, depth + 1));
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(text: &str) -> Vec<String> {
        imports(text).into_iter().map(|(n, p)| format!("{}:{}", n, p)).collect()
    }

    // spec: context-kit/SPEC.md §The load limits — an import is `@` and a path after a blank or at a
    // line's start, and `@name` is a mention
    #[test]
    fn an_import_is_a_path_and_a_name_is_a_mention() {
        assert_eq!(paths("@docs/rules.md\nsee @a.md and @./b\n"), ["1:docs/rules.md", "2:a.md", "2:./b"]);
        assert_eq!(paths("@../up/with\\ blank.md x\n"), ["1:../up/with blank.md"]);
        assert_eq!(paths("@reviewer, @org/team and me@host.com (@a.md)\n@docs/rules.md.\n@\n"), Vec::<String>::new());
    }

    // spec: context-kit/SPEC.md §The load limits — code spans, fenced blocks and block comments hold none
    #[test]
    fn code_and_comments_hold_no_import() {
        let text = "`@a.md`\n```\n@b.md\n```\n~~~\n@c.md\n~~~\n<!-- @d.md\n```\n@e.md --> @f.md\n`<!--` @g.md\n";
        assert_eq!(paths(text), ["10:f.md", "11:g.md"]);
    }

    // spec: context-kit/SPEC.md §The load limits — a code span runs over its paragraph's lines and no
    // further
    #[test]
    fn a_code_span_is_read_over_its_paragraph() {
        assert_eq!(paths("the `span opens\n@a.md closes` here @b.md\n"), ["2:b.md"]);
        assert_eq!(paths("a `tick\n\n@a.md `tick\n"), ["3:a.md"]);
        for between in ["# Head", "- item", "1. item", "| cell |", "> quote", "```\ncode\n```"] {
            let line = 2 + between.lines().count();
            assert_eq!(paths(&format!("a ` tick\n{}\n@a.md ` tick\n", between)), [format!("{}:a.md", line)], "{}", between);
        }
        assert_eq!(paths("- the `span\n  @a.md` @b.md\n- @c.md\n"), ["2:b.md", "3:c.md"]);
        assert_eq!(paths("a `span\n2. two @a.md`\n1. one `tick\n2. two @b.md `tick\n"), ["4:b.md"]);
        assert_eq!(paths("```a``` @a.md\n@b.md\n"), ["1:a.md", "2:b.md"]);
    }

    // spec: context-kit/SPEC.md §The load limits — a comment runs over lines only where it opens its line
    #[test]
    fn a_comment_that_opens_mid_line_ends_on_it() {
        assert_eq!(paths("a bare <!-- in a line\n@a.md\n"), ["2:a.md"]);
        assert_eq!(paths("one <!-- @a.md --> @b.md <!-- @c.md\n@d.md -->\n"), ["1:b.md", "1:c.md", "2:d.md"]);
        assert_eq!(paths("  <!-- @a.md\n\n@b.md\n--> @c.md\n@d.md\n"), ["4:c.md", "5:d.md"]);
        assert_eq!(paths("<!-- @a.md --> @b.md\n<!-- ` --> @c.md `\n"), ["1:b.md", "2:c.md"]);
        assert_eq!(paths("> <!-- @a.md\n> @b.md -->\n> @c.md\n"), ["3:c.md"]);
        assert_eq!(paths("> <!-- @a.md\n\n@b.md\n"), ["3:b.md"]);
    }

    // spec: context-kit/SPEC.md §The load limits — a fence inside a quote is a fence, and an indented
    // code block is code
    #[test]
    fn a_quoted_fence_and_an_indented_block_hold_no_import() {
        assert_eq!(paths("> ```\n> @a.md\n> ```\n> @b.md\n"), ["4:b.md"]);
        assert_eq!(paths("> > ~~~\n> > @a.md\n@b.md\n"), ["3:b.md"]);
        assert_eq!(paths("```\n> ```\n@a.md\n```\n@b.md\n"), ["5:b.md"]);
        assert_eq!(paths("para\n\n    @a.md\n\n\t@b.md\n@c.md\n"), ["6:c.md"]);
        assert_eq!(paths("para\n    @a.md\n"), ["2:a.md"]);
        assert_eq!(paths("- item\n\n    @a.md\n\n      @b.md\n\n  @c.md\n\n    @d.md\n"), ["3:a.md", "7:c.md", "9:d.md"]);
        assert_eq!(paths("1. one\n   - two\n\n     @a.md\n\n   @b.md\n\n@c.md\n\n    @d.md\n"), ["4:a.md", "6:b.md", "8:c.md"]);
    }

    // spec: context-kit/SPEC.md §The load limits — a comment leaves no paragraph open behind it
    #[test]
    fn an_indented_block_after_a_comment_is_code() {
        assert_eq!(paths("<!-- note -->\n    @gone.md\n@a.md\n"), ["3:a.md"]);
        assert_eq!(paths("<!-- one\ntwo -->\n    @gone.md\n"), Vec::<String>::new());
        assert_eq!(paths("<!-- one --> @a.md\n    @gone.md\n"), ["1:a.md"]);
        assert_eq!(paths("<!-- one --> <!-- two\n@gone.md --> @a.md\n    @gone.md\n@b.md\n"), ["2:a.md", "4:b.md"]);
        assert_eq!(paths("- item\n  <!-- one\n  two -->\n\n    @a.md\n"), ["5:a.md"]);
    }

    // spec: context-kit/SPEC.md §The load limits — a block that starts left of an item's text ends its
    // list, a paragraph's own next line does not
    #[test]
    fn a_block_left_of_an_items_text_ends_its_list() {
        for block in ["# Head", "***", "---", "* * *", "- - -", "> quote", "```\ncode\n```", "<!-- note -->"] {
            let after = 3 + block.lines().count();
            let text = format!("- item\n{}\n\n    @gone.md\n\n@a.md\n", block);
            assert_eq!(paths(&text), [format!("{}:a.md", after + 2)], "{}", block);
            let inner = block.lines().map(|l| format!("  {}\n", l)).collect::<String>();
            assert_eq!(paths(&format!("- item\n{}\n    @a.md\n", inner)), [format!("{}:a.md", after)], "{}", block);
        }
        assert_eq!(paths("- item\nruns on\n\n    @a.md\n"), ["4:a.md"]);
        assert_eq!(paths("- item\n> one\n> two\n\n  @a.md\n"), ["5:a.md"]);
    }

    // spec: context-kit/SPEC.md §The load limits — a rule spelled with blanks opens no item
    #[test]
    fn a_rule_with_blanks_is_no_list_item() {
        for rule in ["* * *", "- - -", "_ _ _", "*  *  *  *", "-\t-\t-"] {
            assert_eq!(paths(&format!("{}\n\n    @gone.md\n", rule)), Vec::<String>::new(), "{}", rule);
        }
        assert_eq!(paths("* * item\n\n    @a.md\n"), ["3:a.md"]);
        assert_eq!(paths("a `tick\n* * *\n@a.md `tick\n"), ["3:a.md"]);
    }

    // spec: context-kit/SPEC.md §The load limits — a backtick a backslash escapes opens no span; one
    // inside a span closes it
    #[test]
    fn an_escaped_backtick_opens_no_code_span() {
        assert_eq!(paths("a \\` tick\n@a.md and \\` two\n"), ["2:a.md"]);
        assert_eq!(paths("a \\` tick @a.md ` one\n"), ["1:a.md"]);
        assert_eq!(paths("a \\\\` tick @gone.md ` one\n"), Vec::<String>::new());
        assert_eq!(paths("a `span\\` @a.md `two @gone.md`\n"), ["1:a.md"]);
        assert_eq!(paths("a \\``tick @gone.md ` one\n"), Vec::<String>::new());
        assert_eq!(paths("a ``` tick \\` @a.md ` one\n"), ["1:a.md"]);
    }

    #[test]
    fn a_line_that_is_one_import_is_told_from_prose_holding_one() {
        assert!(sole("  @docs/a\\ b.md "));
        assert!(!sole("read @docs/a.md"));
        assert!(!sole("@docs/a.md @docs/b.md"));
        assert!(!sole("@reviewer"));
    }

    // spec: context-kit/SPEC.md §The load limits — an import resolves against the file holding it, to
    // the depth the harness reads, and a cycle ends
    #[test]
    fn imports_resolve_beside_their_file_to_the_depth_read() {
        assert_eq!(beside("a/b/c.md", "../d.md"), "a/d.md");
        assert_eq!(beside("c.md", "./../d.md"), "../d.md");
        assert_eq!(beside("/r/c.md", "d.md"), "/r/d.md");
        let dir = crate::scratch::temp(format!("checkwright-imports-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch dir");
        let at = |n: &str| walk::child(&dir, n).display().to_string();
        for (n, next) in [("0", "@1.md\n@gone.md"), ("1", "@2.md\n@0.md"), ("2", "@3.md"), ("3", "@4.md\n@deep.md"), ("4", "@too-deep.md")] {
            std::fs::write(at(&format!("{}.md", n)), next).expect("write");
        }
        let found = scan(&[at("0.md"), at("absent.md")]).expect("scan");
        assert_eq!((found.surfaces, found.resolved), (1, 5));
        let red: Vec<(usize, &str)> = found.unresolved.iter().map(|u| (u.line, u.path.as_str())).collect();
        assert_eq!(red, [(2, "gone.md"), (2, "deep.md")]);

        let bare = "@v4.1 and @4.17.21\nask @jane.doe or @9.md\n@gone.txt @docs/gone.txt @./gone\n";
        std::fs::write(at("bare.md"), bare).expect("write");
        let found = scan(&[at("bare.md")]).expect("scan");
        let red: Vec<(usize, &str)> = found.unresolved.iter().filter(|u| u.file == at("bare.md")).map(|u| (u.line, u.path.as_str())).collect();
        assert_eq!(red, [(2, "9.md"), (3, "docs/gone.txt"), (3, "./gone")]);
    }

    #[test]
    fn a_path_of_one_machine_is_told_from_the_trees() {
        for p in ["~/a.md", "/a.md", "C:/a.md", "\\\\h\\a.md"] {
            assert!(one_machines(p), "{}", p);
        }
        assert!(!one_machines("./a.md") && !one_machines("../a.md"));
    }
}
