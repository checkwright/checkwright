// spec: canon-kit/SPEC.md §check-md-refs — every internal markdown link in the governed doc
// set resolves (relative path to a tracked file/dir, #anchor to a heading slug)
use crate::exit::Fault;
use crate::{proc, programs};
use crate::spec;
use crate::walk;
use super::md_unwrapped::{is_list_marker, scan, setext, Line};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-md-refs: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if crate::walk::toplevel_opt().map_err(Fault::tool)?.is_none() {
        return Err(Fault::refused("not a git repository — cannot verify tracked targets"));
    }

    let exclude = crate::walk::knob_array("CANON_KIT_MDREF_EXCLUDE").map_err(Fault::refused)?;
    let files: Vec<String> = if !args.is_empty() {
        args.to_vec()
    } else {
        spec::configured_manifest_files(".")?
            .into_iter()
            .map(|p| p.display().to_string())
            .filter(|f| !excluded(&exclude, &spec::strip_dot_slash(f)))
            .collect()
    };

    // spec: canon-kit/SPEC.md §check-md-refs — the self-repo blob-link prefix, derived from
    // origin through the shared identity rule; an empty prefix skips the self-repo pass
    let self_repo_prefix = self_repo_prefix(&crate::walk::knob_scalar("CANON_KIT_DOCS_BLOB_REF").map_err(Fault::refused)?).map_err(Fault::tool)?;

    // spec: canon-kit/SPEC.md §check-md-refs — the tracked-file membership set, filled once
    // rather than by a per-link exec
    let tracked: HashSet<String> = crate::listing::tracked(None, &[])
        .map_err(|e| Fault::tool(e.text_or(|_| "git ls-files failed — the tracked set is unknown".to_string())))?
        .into_iter()
        .collect();

    let mut anchors: HashMap<String, Vec<String>> = HashMap::new();
    let mut bad: Vec<String> = Vec::new();
    let mut links = 0usize;
    let mut selfrepo = 0usize;
    let mut red_files: Vec<&str> = Vec::new();

    for f in &files {
        if !Path::new(f).is_file() {
            continue;
        }
        let found = bad.len();
        let base = dirname(f);
        let text = spec::read_text(Path::new(f)).map_err(Fault::input)?;
        for tgt in link_targets(&text) {
            if !self_repo_prefix.is_empty() && tgt.starts_with(&self_repo_prefix) {
                let rest = &tgt[self_repo_prefix.len()..];
                links += 1;
                selfrepo += 1;
                let (path, anchor) = split_anchor(rest);
                if path.is_empty() {
                    bad.push(format!(
                        "{}: self-repo reference link '{}' names no path",
                        f, tgt
                    ));
                } else if !target_resolves(&tracked, &path).map_err(Fault::tool)? {
                    bad.push(format!(
                        "{}: self-repo reference link '{}' → {} is not a git-tracked file",
                        f, tgt, path
                    ));
                } else if !anchor.is_empty()
                    && Path::new(&path).is_file()
                    && !anchor_ok(&mut anchors, &path, &anchor).map_err(Fault::input)?
                {
                    bad.push(format!(
                        "{}: [..]({}) — no heading in {} slugs to '{}'",
                        f, tgt, path, anchor
                    ));
                }
                continue;
            }
            if tgt.contains("://") || tgt.starts_with("mailto:") {
                continue;
            }
            links += 1;
            let (path, anchor) = split_anchor(&tgt);
            if path.is_empty() {
                if !anchor.is_empty() && !anchor_ok(&mut anchors, f, &anchor).map_err(Fault::input)? {
                    bad.push(format!(
                        "{}: [..](#{}) — no heading in this file slugs to '{}'",
                        f, anchor, anchor
                    ));
                }
                continue;
            }
            let p = spec::relative_to_cwd(&format!("{}/{}", base, path));
            if !target_resolves(&tracked, &p).map_err(Fault::tool)? {
                bad.push(format!(
                    "{}: link target '{}' → {} is not a tracked file or directory",
                    f, tgt, p
                ));
                continue;
            }
            if !anchor.is_empty() && Path::new(&p).is_file() && !anchor_ok(&mut anchors, &p, &anchor).map_err(Fault::input)?
            {
                bad.push(format!(
                    "{}: [..]({}) — no heading in {} slugs to '{}'",
                    f, tgt, p, anchor
                ));
            }
        }
        if bad.len() > found {
            red_files.push(f);
        }
    }

    if !bad.is_empty() {
        println!("check-md-refs: unresolved internal markdown link(s) in the governed doc set:");
        for b in &bad {
            println!("  {}", b);
        }
        println!("  help: fix the path (relative to the linking file), track the target, or fix the");
        println!("        #anchor to a real heading slug or HTML anchor. External URLs are out of scope.");
        for d in undeclared_kit_dirs(&red_files).map_err(Fault::refused)? {
            println!("  help: {}/ holds checks/ or smoke/ yet is no kit root, so its docs are governed as yours;", d);
            println!("        declare a kit vendored away from gate-sdk's siblings in GATE_SDK_KIT_DIRS, which");
            println!("        replaces the derived set whole, so list gate-sdk in it too.");
        }
        return Ok(1);
    }
    if files.is_empty() {
        println!("MD-REFS: clean (not applicable: the governed doc set is empty — 0 link(s) to resolve)");
        return Ok(0);
    }
    println!(
        "MD-REFS: clean ({} doc(s), {} internal link(s) all resolve; {} self-repo reference link(s))",
        files.len(),
        links,
        selfrepo
    );
    Ok(0)
}

// spec: canon-kit/SPEC.md §check-md-refs — the nearest ancestor of a red file holding `checks/` or
// `smoke/`, kept where it is no kit root: the shape of a kit vendored under a prefix
fn undeclared_kit_dirs(files: &[&str]) -> Result<Vec<String>, String> {
    let norm = |p: &str| spec::strip_dot_slash(p).trim_end_matches('/').to_string();
    let roots: Vec<String> = walk::kit_roots()?.iter().map(|r| norm(r)).collect();
    let mut out: Vec<String> = Vec::new();
    for f in files {
        let mut d = dirname(&norm(&spec::relative_to_cwd(f)));
        while d != "." && d != "/" && !d.is_empty() && !d.starts_with("..") {
            let dir = Path::new(&d);
            if walk::child(dir, "checks").is_dir() || walk::child(dir, "smoke").is_dir() {
                if !roots.contains(&d) && !out.contains(&d) {
                    out.push(d);
                }
                break;
            }
            d = dirname(&d);
        }
    }
    Ok(out)
}

fn excluded(globs: &[String], rel: &str) -> bool {
    globs.iter().any(|g| walk::pattern_match(g, rel))
}

fn dirname(p: &str) -> String {
    match p.rfind('/') {
        Some(0) => "/".to_string(),
        Some(i) => p[..i].to_string(),
        None => ".".to_string(),
    }
}

fn split_anchor(t: &str) -> (String, String) {
    match t.find('#') {
        Some(i) => (t[..i].to_string(), t[i + 1..].to_string()),
        None => (t.to_string(), String::new()),
    }
}

// spec: canon-kit/SPEC.md §check-md-refs — a link token is matched **within one line**, so
// a `](` whose `)` sits on a later line is not one; that is how a prose sentence quoting
// the token itself stays out of the corpus
fn link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        line_link_targets(line, &mut out);
    }
    out
}

pub(crate) fn line_link_targets(line: &str, out: &mut Vec<String>) {
    let b = line.as_bytes();
    let mut i = 0usize;
    while i + 1 < b.len() {
        if b[i] == b']' && b[i + 1] == b'(' {
            if let Some(off) = b[i + 2..].iter().position(|&c| c == b')') {
                if off > 0 {
                    let inner = String::from_utf8_lossy(&b[i + 2..i + 2 + off]).into_owned();
                    let tgt = inner.split(' ').next().unwrap_or("").to_string();
                    if !tgt.is_empty() {
                        out.push(tgt);
                    }
                    i = i + 2 + off + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
}

fn target_resolves(tracked: &HashSet<String>, p: &str) -> Result<bool, String> {
    if p.starts_with("..") {
        return Ok(false);
    }
    if Path::new(p).is_file() {
        if tracked.contains(p) {
            return Ok(true);
        }
        let ci = proc::run(&programs::GIT, &["check-ignore", "-q", "--", p])?;
        return Ok(ci.code() == Some(0));
    }
    if !Path::new(p).is_dir() {
        return Ok(false);
    }
    let ls = proc::run(&programs::GIT, &["ls-files", "-z", "--", p])?;
    Ok(ls.stdout().map(|o| !o.is_empty()).unwrap_or(false))
}

// spec: canon-kit/SPEC.md §check-md-refs — a target file's slug set is memoized on first use
fn anchor_ok(
    cache: &mut HashMap<String, Vec<String>>,
    file: &str,
    anchor: &str,
) -> Result<bool, String> {
    if !cache.contains_key(file) {
        let text = spec::read_text(Path::new(file))?;
        cache.insert(file.to_string(), heading_slugs(&text));
    }
    Ok(cache[file].iter().any(|s| s == anchor))
}

// spec: canon-kit/SPEC.md §check-md-refs — every anchor a file offers an `#anchor` link: its headings'
// slugs in order, an equal one numbered, then its HTML anchors. The slug itself is `spec::anchor_slug`
fn heading_slugs(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let blocks = scan(text, &[]);
    let fenced = fenced(&lines);
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate().filter(|(i, _)| !fenced[*i]) {
        let Some(heading) = atx_text(line).or_else(|| underlined_text(&lines, &blocks, i)) else { continue };
        let slug = spec::anchor_slug(&rendered(&heading, text));
        let n = seen.entry(slug.clone()).or_default();
        out.push(if *n == 0 { slug } else { format!("{}-{}", slug, n) });
        *n += 1;
    }
    let prose: Vec<&str> = lines.iter().zip(&fenced).filter(|(_, f)| !**f).map(|(l, _)| *l).collect();
    html_anchors(&prose.join("\n"), &mut out);
    out
}

// spec: canon-kit/SPEC.md §check-md-refs — the lines a fence holds, its delimiters among them. A
// backtick opener carries no later backtick and a closer nothing but its run, as GitHub reads them
fn fenced(lines: &[&str]) -> Vec<bool> {
    let mut open: Option<(char, usize)> = None;
    lines
        .iter()
        .map(|line| {
            if let Some((c, n)) = open {
                let t = line.trim();
                if t.len() >= n && t.chars().all(|x| x == c) {
                    open = None;
                }
                return true;
            }
            let t = spec::fence_text(line, true);
            let Some(c) = t.chars().next() else { return false };
            let info = t.trim_start_matches(c);
            if c == '`' && info.contains('`') {
                return false;
            }
            open = Some((c, t.len() - info.len()));
            true
        })
        .collect()
}

fn atx_text(line: &str) -> Option<String> {
    let rest = line.trim_start_matches('#');
    let run = line.len() - rest.len();
    let text = rest.trim_matches(|c: char| c.is_ascii() && is_space(c as u8));
    ((1..=6).contains(&run) && rest.bytes().next().is_some_and(is_space) && !text.is_empty()).then(|| text.to_string())
}

// spec: canon-kit/SPEC.md §check-md-refs — the paragraph an underline at line `at` makes a heading,
// every line of it. Under a list item or a quote the line is a rule outside it, so there is none
fn underlined_text(lines: &[&str], blocks: &[Line], at: usize) -> Option<String> {
    let t = lines[at].trim_start_matches(' ');
    if !setext(t, lines[at].len() - t.len()) || blocks[at].para {
        return None;
    }
    let first = (0..at).rev().take_while(|&k| blocks[k].para).last()?;
    let text: Vec<&str> = lines[first..at].iter().map(|l| l.trim()).collect();
    (!text.iter().any(|l| is_list_marker(l) || l.starts_with('>'))).then(|| text.join("\n"))
}

// spec: canon-kit/SPEC.md §check-md-refs — a heading's text as GitHub shows it: a link leaves its own
// text, an image nothing, and a code span its content as written
fn rendered(t: &str, file: &str) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while let Some(c) = t[i..].chars().next() {
        let verbatim = match c {
            '`' => code_end(t, i),
            '\\' => t[i + 1..].chars().next().map(|n| i + 1 + n.len_utf8()),
            _ => None,
        };
        let image = t[i..].starts_with("![");
        if let Some(end) = verbatim {
            out.push_str(&t[i..end]);
            i = end;
        } else if let Some((inner, end)) = link_at(t, i + usize::from(image), file) {
            if !image {
                out.push_str(&rendered(inner, file));
            }
            i = end;
        } else {
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

// spec: canon-kit/SPEC.md §check-md-refs — the text of the link opening at `at` and the offset past
// it: an inline link, or a reference whose label the file defines
fn link_at<'a>(t: &'a str, at: usize, file: &str) -> Option<(&'a str, usize)> {
    let close = closing(t, at, '[', ']')?;
    let text = &t[at + 1..close];
    if let Some(end) = closing(t, close + 1, '(', ')') {
        return Some((text, end + 1));
    }
    let end = closing(t, close + 1, '[', ']')?;
    let label = format!("[{}]:", t[close + 2..end].to_lowercase());
    file.lines().any(|l| l.trim_start().to_lowercase().starts_with(&label)).then_some((text, end + 1))
}

fn closing(t: &str, at: usize, open: char, close: char) -> Option<usize> {
    if !t[at..].starts_with(open) {
        return None;
    }
    let mut depth = 0usize;
    let mut i = at;
    while let Some(c) = t[i..].chars().next() {
        if c == close && depth == 1 {
            return Some(i);
        }
        depth = if c == open { depth + 1 } else { depth - usize::from(c == close) };
        i = match c {
            '`' => code_end(t, i).unwrap_or(i + 1),
            '\\' => i + 1 + t[i + 1..].chars().next().map_or(0, char::len_utf8),
            _ => i + c.len_utf8(),
        };
    }
    None
}

// spec: canon-kit/SPEC.md §check-md-refs — the offset past the code span a backtick run at `at`
// opens, `None` where no equal run closes it before a blank line
fn code_end(t: &str, at: usize) -> Option<usize> {
    let run = |i: usize| t[i..].bytes().take_while(|&b| b == b'`').count();
    let n = run(at);
    let stop = t[at..].find("\n\n").map_or(t.len(), |e| at + e);
    let mut i = at + n;
    while i < stop {
        i += t[i..stop].find('`')?;
        let m = run(i);
        i += m;
        if m == n {
            return Some(i);
        }
    }
    None
}

// spec: canon-kit/SPEC.md §check-md-refs — every `name=` and `id=` value of a tag outside a code span
// and a comment. GitHub folds it to lower case and resolves a link in either spelling
fn html_anchors(t: &str, out: &mut Vec<String>) {
    let mut i = 0usize;
    while let Some(off) = t[i..].find(['<', '`', '\\']) {
        i += off;
        let rest = &t[i..];
        i += if rest.starts_with('`') {
            code_end(t, i).map_or(rest.len() - rest.trim_start_matches('`').len(), |e| e - i)
        } else if let Some(escaped) = rest.strip_prefix('\\') {
            1 + escaped.chars().next().map_or(0, char::len_utf8)
        } else if rest.starts_with("<!--") {
            rest.find("-->").map_or(rest.len(), |e| e + 3)
        } else {
            let (values, len) = tag_anchors(rest).unwrap_or_default();
            out.extend(values.iter().flat_map(|v| [v.to_lowercase(), v.to_string()]));
            len.max(1)
        };
    }
}

fn tag_anchors(t: &str) -> Option<(Vec<&str>, usize)> {
    if !t[1..].starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut out = Vec::new();
    let mut i = t.find(|c: char| c.is_whitespace() || c == '>')?;
    loop {
        i += t[i..].find(|c: char| !c.is_whitespace() && c != '/')?;
        if t[i..].starts_with('>') {
            return Some((out, i + 1));
        }
        let name = &t[i..i + t[i..].find(|c: char| c.is_whitespace() || matches!(c, '=' | '>' | '/'))?];
        i += name.len();
        let eq = i + t[i..].find(|c: char| !c.is_whitespace())?;
        if !t[eq..].starts_with('=') {
            continue;
        }
        i = eq + 1 + t[eq + 1..].find(|c: char| !c.is_whitespace())?;
        let quote = t[i..].chars().next().filter(|c| matches!(c, '"' | '\''));
        i += usize::from(quote.is_some());
        let len = t[i..].find(|c: char| quote.map_or(c.is_whitespace() || c == '>', |q| c == q))?;
        if matches!(name.to_ascii_lowercase().as_str(), "name" | "id") && len > 0 {
            out.push(&t[i..i + len]);
        }
        i += len + usize::from(quote.is_some());
    }
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\x0b' | b'\x0c' | b'\r' | b'\n')
}

// spec: gate-sdk/SPEC.md §lib/gate.sh — `gate_self_repo_prefix`: the git@ and https remote
// forms normalize to one https identity, so no kit ships a repo name
pub(crate) fn self_repo_prefix(git_ref: &str) -> Result<String, String> {
    let out = proc::run(&programs::GIT, &["remote", "get-url", "origin"])?;
    let origin = match out.stdout() {
        Some(o) => String::from_utf8_lossy(o).trim().to_string(),
        None => return Ok(String::new()),
    };
    if origin.is_empty() {
        return Ok(String::new());
    }
    let mut id = origin.strip_suffix(".git").unwrap_or(&origin).to_string();
    id = id.trim_end_matches('/').to_string();
    if let Some(rest) = id.strip_prefix("git@") {
        match rest.find(':') {
            Some(i) => id = format!("https://{}/{}", &rest[..i], &rest[i + 1..]),
            None => return Ok(String::new()),
        }
    } else if !id.starts_with("https://") && !id.starts_with("http://") {
        return Ok(String::new());
    }
    Ok(format!("{}/blob/{}/", id, git_ref))
}

#[cfg(test)]
mod tests {
    use super::heading_slugs;

    // spec: canon-kit/SPEC.md §check-md-refs — each form of heading GitHub anchors, and what only looks
    // like one
    #[test]
    fn a_heading_slugs_as_it_shows_and_an_equal_one_is_numbered() {
        for (text, want) in [
            ("# A b\n#\n#x\n####### seven\n", "a-b"),
            ("Under Lined\n===\n\ntwo\nlines  \n ---\n", "under-lined twolines"),
            ("- item\n---\n\n> quote\n---\n\n***\n\n| a |\n|---|\n\n---\n", ""),
            ("---\ntitle: x\n---\n\n# T\n", "t"),
            ("## [Linked](a_(b).md \"t\") x\n## [`f](x)`](y)\n", "linked-x fx"),
            ("## [Ref][R] a\n## [Ref][none] b\n## [short]\n\n[r]: u\n", "ref-a refnone-b short"),
            ("# [Name](u) and [![b](i)](l) ![c](j)\n", "name-and--"),
            ("## `[a](b)` \\[c](d) [open(\n", "ab-cd-open"),
            ("# U\n## U\n```\n# U\n```\n### U\n", "u u-1 u-2"),
        ] {
            assert_eq!(heading_slugs(text).join(" "), want, "{text}");
        }
    }

    // spec: canon-kit/SPEC.md §check-md-refs — a fence ends where GitHub ends it, or each heading after
    // it would read as fenced
    #[test]
    fn a_fence_ends_where_github_ends_it() {
        for text in [
            "```md\n```js\n# x\n```\n# T\n",
            "```a``` b\n# T\n",
            "~~~\n```\n# x\n~~~~\n# T\n",
            "- ```sh\n  # x\n  ```\n\n# T\n",
            "````\n```\n# x\n````  \n# T\n",
        ] {
            assert_eq!(heading_slugs(text), ["t"], "{text}");
        }
    }

    // spec: canon-kit/SPEC.md §check-md-refs — an HTML anchor is a tag's own `name=` or `id=` value
    #[test]
    fn an_html_anchor_is_read_outside_code_and_comments() {
        for (text, want) in [
            ("<a name=\"Top\"></a> <h2 class='c' ID='own'>x</h2> <a name=bare>\n", "top Top own own bare bare"),
            ("<a\n  href=\"#a>b\" hidden id = \"multi\" />\n", "multi multi"),
            ("`<a name=\"x\">` <!-- <a id=\"y\"> --> \\<a id=\"z\">\n```\n<a id=\"w\">\n```\n", ""),
            ("a < b <a data-id=\"x\" name=\"\"> <1 id=\"n\"> <a id=\"open\n", ""),
            ("<a id=\"odd`\"></a> `` <a id=\"c\"> ` `` <a id=\"d\">\n", "odd` odd` d d"),
        ] {
            assert_eq!(heading_slugs(text).join(" "), want, "{text}");
        }
    }
}

