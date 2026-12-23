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

// spec: context-kit/SPEC.md §The load limits — each import outside code spans, fenced blocks and
// block comments, under its line number
fn imports(text: &str) -> Vec<(usize, String)> {
    let mut fence = spec::Fence::with_tilde();
    let mut comment = false;
    let mut out: Vec<(usize, String)> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        if !comment && (fence.delimits(raw) || fence.is_open()) {
            continue;
        }
        let (mut kept, mut rest) = (String::new(), raw);
        loop {
            if comment {
                let Some(end) = rest.find("-->") else { break };
                rest = &rest[end + 3..];
                comment = false;
                kept.push(' ');
            }
            let masked = spec::mask_code_spans(rest, &[]);
            let Some(open) = masked.find("<!--") else {
                kept.push_str(&masked);
                break;
            };
            kept.push_str(&masked[..open]);
            rest = &rest[open + 4..];
            comment = true;
        }
        out.extend(on_line(&kept).into_iter().map(|p| (n + 1, p)));
    }
    out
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
                found.unresolved.push(Unresolved { file: file.clone(), line, path });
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
    }

    #[test]
    fn a_path_of_one_machine_is_told_from_the_trees() {
        for p in ["~/a.md", "/a.md", "C:/a.md", "\\\\h\\a.md"] {
            assert!(one_machines(p), "{}", p);
        }
        assert!(!one_machines("./a.md") && !one_machines("../a.md"));
    }
}
