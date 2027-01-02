// spec: canon-kit/SPEC.md §check-md-refs — every internal markdown link in the governed doc
// set resolves (relative path to a tracked file/dir, #anchor to a heading slug)
use crate::exit::Fault;
use crate::{proc, programs};
use crate::spec;
use crate::walk;
use super::md_unwrapped::{is_link_def, is_list_marker, scan, setext, tag, Kind, Line};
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

    let mut anchors: HashMap<String, HashSet<String>> = HashMap::new();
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
    cache: &mut HashMap<String, HashSet<String>>,
    file: &str,
    anchor: &str,
) -> Result<bool, String> {
    if !cache.contains_key(file) {
        let text = spec::read_text(Path::new(file))?;
        cache.insert(file.to_string(), anchors_of(&text).into_iter().collect());
    }
    Ok(cache[file].contains(anchor))
}

// spec: canon-kit/SPEC.md §check-md-refs — every anchor a file offers an `#anchor` link: its headings'
// slugs in order, an equal one numbered, then its HTML anchors. The slug itself is `spec::anchor_slug`
fn anchors_of(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let blocks = scan(text, &[]);
    let prose = |i: &usize| blocks[*i].kind == Kind::Text;
    let labels: HashSet<String> = (0..lines.len())
        .filter(prose)
        .map(|i| lines[i].trim_start())
        .filter(|l| is_link_def(l))
        .filter_map(|l| Some(l[1..l.find("]:")?].to_lowercase()))
        .collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::new();
    for i in (0..lines.len()).filter(prose) {
        let Some(heading) = atx_text(lines[i]).or_else(|| underlined_text(&lines, &blocks, i)) else { continue };
        let slug = spec::anchor_slug(&rendered(&heading, &labels));
        let n = seen.entry(slug.clone()).or_default();
        out.push(if *n == 0 { slug } else { format!("{}-{}", slug, n) });
        *n += 1;
    }
    let mut at = 0;
    while at < lines.len() {
        let kind = blocks[at].kind;
        let more = blocks[at + 1..].iter().take_while(|b| !b.start && b.kind == kind).count();
        if kind != Kind::Code {
            html_anchors(&lines[at..=at + more].join("\n"), kind == Kind::Text, &mut out);
        }
        at += more + 1;
    }
    out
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
    let first = (0..at).rev().take_while(|&k| blocks[k].para).find(|&k| blocks[k].start)?;
    let text: Vec<&str> = lines[first..at].iter().map(|l| l.trim()).collect();
    (!text.iter().any(|l| is_list_marker(l) || l.starts_with('>'))).then(|| text.join("\n"))
}

// spec: canon-kit/SPEC.md §check-md-refs — a heading's text as GitHub shows it: a link leaves its own
// text, an image nothing, and a code span its content as written
fn rendered(t: &str, labels: &HashSet<String>) -> String {
    let pairs = bracket_pairs(t);
    let mut ends: HashMap<usize, usize> = HashMap::new();
    let mut out = String::new();
    let mut i = 0usize;
    while let Some(c) = t[i..].chars().next() {
        let image = t[i..].starts_with("![");
        let open = i + usize::from(image);
        let link = pairs.get(&open).and_then(|&close| Some((close, link_end(t, close + 1, &pairs, labels)?)));
        i = if let Some(end) = verbatim(t, i) {
            out.push_str(&t[i..end]);
            end
        } else if let Some(end) = ends.remove(&i) {
            end
        } else if let Some((close, end)) = link {
            if image {
                end
            } else {
                ends.insert(close, end);
                open + 1
            }
        } else {
            out.push(c);
            i + c.len_utf8()
        };
    }
    out
}

// spec: canon-kit/SPEC.md §check-md-refs — the offset past a code span or an escaped character at `at`; a
// backtick run no equal one closes is text
fn verbatim(t: &str, at: usize) -> Option<usize> {
    let run = |i: usize| t[i..].bytes().take_while(|&b| b == b'`').count();
    match t.as_bytes()[at] {
        b'`' => {
            let text = at + run(at);
            let mut i = text;
            while let Some(off) = t[i..].find('`') {
                let n = run(i + off);
                i += off + n;
                if n == text - at {
                    return Some(i);
                }
            }
            Some(text)
        }
        b'\\' => Some(at + 1 + t[at + 1..].chars().next().map_or(0, char::len_utf8)),
        _ => None,
    }
}

fn bracket_pairs(t: &str) -> HashMap<usize, usize> {
    let mut open = Vec::new();
    let mut out = HashMap::new();
    let mut i = 0usize;
    while let Some(c) = t[i..].chars().next() {
        if c == '[' {
            open.push(i);
        } else if c == ']' {
            out.extend(open.pop().map(|at| (at, i)));
        }
        i = verbatim(t, i).unwrap_or(i + c.len_utf8());
    }
    out
}

// spec: canon-kit/SPEC.md §check-md-refs — the offset past what makes the bracket closed before `at` a link:
// a destination and a title in parentheses, or a label the file defines
fn link_end(t: &str, at: usize, pairs: &HashMap<usize, usize>, labels: &HashSet<String>) -> Option<usize> {
    let b = t.as_bytes();
    if b.get(at) != Some(&b'(') {
        let close = *pairs.get(&at)?;
        return labels.contains(&t[at + 1..close].to_lowercase()).then_some(close + 1);
    }
    let blanks = |i: usize| i + b[i.min(b.len())..].iter().take_while(|c| is_space(**c)).count();
    let mut i = blanks(at + 1);
    if b.get(i) == Some(&b'<') {
        i += 1 + b[i + 1..].iter().position(|c| matches!(c, b'<' | b'>' | b'\n'))?;
        if b[i] != b'>' {
            return None;
        }
        i += 1;
    } else {
        let mut depth = 0usize;
        loop {
            match *b.get(i)? {
                b')' if depth == 0 => break,
                b')' => depth -= 1,
                b'(' if depth == NESTED_PARENS => return None,
                b'(' => depth += 1,
                b'\\' => i += 1,
                c if is_space(c) => break,
                _ => {}
            }
            i += 1;
        }
        if depth > 0 {
            return None;
        }
    }
    let mut end = blanks(i);
    let quote = match b.get(end)? {
        b'(' => Some(b')'),
        q => Some(*q).filter(|q| matches!(q, b'"' | b'\'')),
    };
    if let Some(quote) = quote.filter(|_| end > i) {
        end += 1;
        while *b.get(end)? != quote {
            end += 1 + usize::from(b[end] == b'\\');
        }
        end = blanks(end + 1);
    }
    (b.get(end) == Some(&b')')).then_some(end + 1)
}

// spec: canon-kit/SPEC.md §check-md-refs — how deep GitHub's own reader takes the parentheses of a destination
const NESTED_PARENS: usize = 32;

// spec: canon-kit/SPEC.md §check-md-refs — every `name=` and `id=` value of a tag in one block, outside a
// code span, which only Markdown holds, and a comment. GitHub folds it to lower case and resolves a link in
// either spelling
fn html_anchors(t: &str, markdown: bool, out: &mut Vec<String>) {
    let mut i = 0usize;
    while let Some(off) = t[i..].find(|c| c == '<' || markdown && matches!(c, '`' | '\\')) {
        i += off;
        let rest = &t[i..];
        i = if !rest.starts_with('<') {
            verbatim(t, i).unwrap_or(i + 1)
        } else if rest.starts_with("<!--") {
            rest.find("-->").map_or(t.len(), |e| i + e + 3)
        } else {
            let (values, len) = tag(rest).unwrap_or_default();
            out.extend(values.iter().flat_map(|v| [v.to_lowercase(), v.to_string()]));
            i + len.max(1)
        };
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
    use super::anchors_of;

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
            ("# U\n<!--\n# U\n-->\n<div>\n# U\n</div>\n\n<a></a> x\n# U\n", "u u-1"),
            ("## f[x](a, b)\n## g[x](<a, b>)\n## h[x](a b 'c')\n## i[x]( a (b) )\n", "fxa-b gx hxa-b-c ix"),
            ("## [a](b) [d](e\n## `` a ` [b](c)\n", "a-de -a--b"),
        ] {
            assert_eq!(anchors_of(text).join(" "), want, "{text}");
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
            "```\n    ```\n# x\n```\n# T\n",
            "1) ```sh\n   # x\n   ```\n# T\n",
            "- a\n  ```\n  # x\n# T\n",
            "- ```\n  # x\n\n\n# T\n",
            "1. a\n\n       ```\n\n# T\n",
            "<!--\n```\n-->\n# T\n",
            "<pre>\n\n```\n</pre>\n# T\n",
            "    ```\n\n# T\n",
            "a\n    ```\n# T\n",
            "<b>a</b>\n```\n\n# x\n```\n# T\n",
        ] {
            assert_eq!(anchors_of(text), ["t"], "{text}");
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
            ("    <a id=\"v\">\n\n- a\n\n      <a id=\"w\">\n", ""),
            ("<td>` <a id=\"v\"> `</td>\n\n- `a\n- <a id=\"w\"> `\n", "v v w w"),
            ("<a id=\"odd`\"></a> `` <a id=\"c\"> ` `` <a id=\"d\">\n", "odd` odd` d d"),
        ] {
            assert_eq!(anchors_of(text).join(" "), want, "{text}");
        }
    }

    // spec: canon-kit/SPEC.md §check-md-refs — the cost is in proportion to the size. Each text is long
    // enough that a second pass over the rest of it at each line would not end in the suite's time
    #[test]
    fn a_long_file_is_read_in_proportion_to_its_length() {
        for line in ["- if i<n then\n", "if i<n then\n", "| `a` | `b` |\n", "<a b=\"<a c='\n", "[a](b([", "\\`[``", "## [a][b]\n"] {
            let text = format!("# {}\n\n> end\n", line.repeat(1_000_000 / line.len()));
            assert!(!anchors_of(&text).is_empty(), "{line}");
        }
    }
}
