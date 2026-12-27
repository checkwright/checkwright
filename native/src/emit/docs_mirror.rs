// spec: canon-kit/SPEC.md §The reference-link grammar — the on-site document mirror, preserving
// mirrored-page links and rewriting only source/directory links to the self-repo blob/tree
// grammar. Its source set is derived from the tree; whether the SPECs ride in it is a knob.
use crate::emit::self_repo_prefix;
use crate::exit::Fault;
use crate::fresh;
use crate::gates::citation_link::links;
use crate::gates::spec_pointer::{link_path, opens_heading, paragraphs, sites, HeadingCache};
use crate::spec;
use crate::walk;
use std::path::Path;

pub const USAGE: &str = "\
usage: --emit docs-mirror [--write|--list|--emit <src>] [--root <dir>]
  --write (default) writes every mirror page under <root>/<CANON_KIT_MIRROR_ROOT>/;
  --list prints the source set; --emit prints one page. The SPECs are in the set
  unless CANON_KIT_MIRROR_SPECS is off.
";

const BLOB_REF_KNOB: &str = "CANON_KIT_DOCS_BLOB_REF";
const SPECS_KNOB: &str = "CANON_KIT_MIRROR_SPECS";

enum Mode {
    Write,
    List,
    One(String),
}

fn parse(args: &[String]) -> Result<(Mode, String), String> {
    let mut mode = Mode::Write;
    let mut root = ".".to_string();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--write" => mode = Mode::Write,
            "--list" => mode = Mode::List,
            "--emit" => {
                mode = Mode::One(args.get(i + 1).cloned().unwrap_or_default());
                i += 1;
            }
            "--root" => {
                root = args
                    .get(i + 1)
                    .cloned()
                    .filter(|r| !r.is_empty())
                    .unwrap_or_else(|| ".".to_string());
                i += 1;
            }
            other => return Err(format!("unknown argument: {}\n{}", other, USAGE)),
        }
        i += 1;
    }
    Ok((mode, root))
}

// spec: canon-kit/SPEC.md §The reference-link grammar — a kit-level SPEC/README or the doctrine
// deliverable: the set this generator emits, and therefore the set whose links stay relative
fn is_mirrored(rel: &str, specs: bool) -> bool {
    if rel == "doctrine-kit/DOCTRINE.md" {
        return true;
    }
    if !((specs && rel.ends_with("/SPEC.md")) || rel.ends_with("/README.md")) {
        return false;
    }
    rel.matches('/').count() == 1
}

struct Ctx {
    root: String,
    abs_root: String,
    blob: String,
    tree: String,
    specs: bool,
}

impl Ctx {
    // spec: gate-sdk/SPEC.md §The port-candidate criteria — an absolute glob's hit outside the root
    // keeps its absolute spelling, so it is read where it is rather than joined under the root
    fn under(&self, rel: &str) -> String {
        if walk::path_root(rel).is_some() {
            return rel.to_string();
        }
        format!("{}/{}", self.root, rel)
    }
}

// spec: canon-kit/SPEC.md §The reference-link grammar — a link into the mirrored set keeps its
// relative target; anything else resolving to a file becomes a blob link and a directory a tree
// link. An unresolved target is left alone, because a fenced example is not a link.
fn rewrite_target(ctx: &Ctx, srcdir: &str, tgt: &str) -> String {
    if tgt.contains("://") || tgt.starts_with("mailto:") || tgt.starts_with('#') || tgt.contains(' ')
    {
        return tgt.to_string();
    }
    let (path, anchor) = match tgt.split_once('#') {
        Some((p, a)) => (p, format!("#{}", a)),
        None => (tgt, String::new()),
    };
    if path.is_empty() {
        return tgt.to_string();
    }
    let res = walk::relative_to(
        &ctx.abs_root,
        &walk::normalize_abs(&format!("{}/{}/{}", ctx.abs_root, srcdir, path)),
    );
    if res.is_empty() {
        return tgt.to_string();
    }
    let on_disk = ctx.under(&res);
    if is_mirrored(&res, ctx.specs) && Path::new(&on_disk).is_file() {
        tgt.to_string()
    } else if Path::new(&on_disk).is_file() {
        format!("{}{}{}", ctx.blob, res, anchor)
    } else if Path::new(&on_disk).is_dir() {
        format!("{}{}/", ctx.tree, res)
    } else {
        tgt.to_string()
    }
}

// spec: canon-kit/SPEC.md §check-md-refs — a link target is the text between `](` and the next
// `)`, the shape check-md-refs and check-docs-link-convention key on
fn rewrite_line(ctx: &Ctx, srcdir: &str, line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find("](") {
        let (pre, after) = (&rest[..at], &rest[at + 2..]);
        match after.find(')') {
            Some(close) => {
                let new = rewrite_target(ctx, srcdir, &after[..close]);
                out.push_str(pre);
                out.push_str("](");
                out.push_str(&new);
                out.push(')');
                rest = &after[close + 1..];
            }
            None => {
                out.push_str(pre);
                out.push_str("](");
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

// spec: canon-kit/SPEC.md §The reference-link grammar — a copy of the source whose fences, fenced
// lines, headings and HTML comments are blanked byte for byte, so the citation reader's paragraphs
// see prose only and every offset it reports is an offset in the source line
fn prose_mask(lines: &[&str]) -> Vec<String> {
    let blank = |l: &str| " ".repeat(l.len());
    let mut out: Vec<String> = Vec::new();
    let mut fence = spec::Fence::default();
    let mut comment = false;
    for line in lines {
        if !comment && fence.delimits(line) {
            out.push(blank(line));
            continue;
        }
        if fence.is_open() || (!comment && spec::prose_heading_level(line) > 0) {
            out.push(blank(line));
            continue;
        }
        let mut b = line.as_bytes().to_vec();
        let mut i = 0usize;
        while i < b.len() {
            if !comment && b[i..].starts_with(b"<!--") {
                comment = true;
            }
            if comment {
                if b[i..].starts_with(b"-->") {
                    b[i..i + 3].fill(b' ');
                    i += 3;
                    comment = false;
                    continue;
                }
                b[i] = b' ';
            }
            i += 1;
        }
        out.push(String::from_utf8(b).unwrap_or_else(|_| blank(line)));
    }
    out
}

// spec: canon-kit/SPEC.md §The reference-link grammar — one insertion or replacement in a source
// line, applied right to left so earlier columns hold
struct Splice {
    line: usize,
    from: usize,
    to: usize,
    text: String,
}

// spec: canon-kit/SPEC.md §The reference-link grammar — the governed files a path-less citation
// may resolve into, keyed as the heading reader opens them
struct Governed {
    files: Vec<String>,
    headings: HeadingCache,
}

fn governed(ctx: &Ctx) -> Result<Governed, Fault> {
    let mut files: Vec<String> = Vec::new();
    for p in spec::configured_manifest_files(&ctx.root)? {
        let shown = p.display().to_string();
        let rel = spec::rel_to_root(&ctx.root, &shown);
        let key = ctx.under(&rel);
        if !files.contains(&key) {
            files.push(key);
        }
    }
    Ok(Governed {
        files,
        headings: HeadingCache::default(),
    })
}

// spec: canon-kit/SPEC.md §The reference-link grammar — each resolvable section citation becomes a
// link, its own text through the matched heading prefix, targeting the heading's anchor in the cited
// file; `rewrite_line` then carries the target to its mirrored or blob form
fn cite_splices(ctx: &Ctx, src: &str, lines: &[&str], gov: &mut Governed) -> Result<Vec<Splice>, Fault> {
    let srcdir = src.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let masked = prose_mask(lines);
    let text = masked.join("\n");
    let citing = ctx.under(src);
    let mut out: Vec<Splice> = Vec::new();
    for para in paragraphs(&text) {
        let j = para.joined.as_str();
        let spans = links(j);
        let at_col = |at: usize| {
            let (li, off) = para.locate(at);
            let line = para.lines[li] - 1;
            let indent = if li > 0 {
                masked[line].len() - masked[line].trim_start().len()
            } else {
                0
            };
            (line, off + indent)
        };
        let mut last_end = 0usize;
        for site in sites(j) {
            if !opens_heading(&site.frag)
                || j.as_bytes()[..site.at].iter().filter(|&&c| c == b'`').count() % 2 == 1
                || spans.iter().any(|(s, e, _)| *s <= site.at && site.at < *e)
            {
                continue;
            }
            let (start, fold, file, m) = if let Some((start, path)) = &site.path {
                let quoted = *start > 0 && j.as_bytes()[start - 1] == b'`';
                let file = ctx.under(path);
                if !Path::new(&file).is_file() {
                    continue;
                }
                match gov.headings.resolve(&file, &site.frag).map_err(Fault::input)? {
                    Some(m) => (if quoted { start - 1 } else { *start }, None, path.clone(), m),
                    None => continue,
                }
            } else if let Some((open, target)) = &site.link {
                let Some(path) = link_path(src, target) else { continue };
                let file = ctx.under(&path);
                let Some((_, close, _)) = spans.iter().find(|(s, _, _)| *s == open + 1) else {
                    continue;
                };
                if !Path::new(&file).is_file() || at_col(*close).0 != at_col(site.at).0 {
                    continue;
                }
                match gov.headings.resolve(&file, &site.frag).map_err(Fault::input)? {
                    Some(m) => (*open, Some(*close), path, m),
                    None => continue,
                }
            } else if site.bare {
                match gov.headings.resolve_bare(&citing, &gov.files, &site.frag).map_err(Fault::input)? {
                    Some((file, m)) => {
                        let rel = spec::rel_to_root(&ctx.root, &file);
                        (site.at, None, rel, m)
                    }
                    None => continue,
                }
            } else {
                continue;
            };
            if start < last_end {
                continue;
            }
            let end = site.at + "§".len() + m.prefix;
            last_end = end;
            let anchor = spec::anchor_slug(&m.heading);
            let target = if file == src {
                format!("#{}", anchor)
            } else {
                format!("{}#{}", walk::relative_to(srcdir, &file), anchor)
            };
            match fold {
                Some(close) => {
                    let (line, from) = at_col(close);
                    out.push(Splice { line, from, to: at_col(site.at).1, text: " ".to_string() });
                }
                None => {
                    let (line, from) = at_col(start);
                    out.push(Splice { line, from, to: from, text: "[".to_string() });
                }
            }
            let (line, at) = at_col(end);
            out.push(Splice { line, from: at, to: at, text: format!("]({})", target) });
        }
    }
    Ok(out)
}

fn apply(lines: &[&str], mut splices: Vec<Splice>) -> Vec<String> {
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    splices.sort_by_key(|s| std::cmp::Reverse((s.line, s.from)));
    for s in splices {
        out[s.line].replace_range(s.from..s.to, &s.text);
    }
    out
}

fn emit_one(ctx: &Ctx, src: &str, gov: &mut Governed) -> Result<String, Fault> {
    let (srcdir, base) = match src.rsplit_once('/') {
        Some((d, b)) => (d, b),
        None => ("", src),
    };
    let title = match base {
        // consumer-value-exempt: the kit layout's member names, which every kit root carries
        "README.md" => "README",
        "SPEC.md" => "SPEC",
        "DOCTRINE.md" => "DOCTRINE",
        _ => return Err(Fault::refused(format!("not a mirrored source: {}", src))),
    };

    let text = fresh::read_captured(&ctx.under(src)).map_err(Fault::input)?;
    if carries_raw_close(&text) {
        return Err(Fault::input(format!(
            "{}: carries a Liquid raw-block closing tag, which would end the mirror's raw block early",
            src
        )));
    }
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("title: {}\n", title));
    out.push_str("generated: true\n");
    out.push_str("---\n");
    out.push_str(&format!(
        // door-contributor: the mirror banner's regeneration recipe, read by the contributor who regenerates it
        "<!-- Generated by `bash gate-sdk/bin/run-gates.sh --emit docs-mirror --write` from {}. \
         Do not edit; run the generator. -->\n",
        src
    ));
    // spec: guard-kit/SPEC.md §check-door-binding — the file-scoped declaration stands before the
    // first heading, and the emitter writes it because one written into emitted output by hand is
    // erased by the next regeneration
    out.push_str(
        "<!-- door-contributor: a generated mirror of a kit's own contributor source; every door on \
         the page is that source's, and the banner above is the regeneration recipe -->\n",
    );
    out.push_str(RAW_OPEN);
    let lines: Vec<&str> = fresh::file_lines(&text);
    // spec: canon-kit/SPEC.md §The reference-link grammar — a mirrored README's citations are hand
    // links check-citation-link already holds, so only a SPEC and the doctrine are rendered
    let body: Vec<String> = if title == "README" {
        lines.iter().map(|l| l.to_string()).collect()
    } else {
        apply(&lines, cite_splices(ctx, src, &lines, gov)?)
    };
    for line in &body {
        out.push_str(&rewrite_line(ctx, srcdir, line));
        out.push('\n');
    }
    out.push_str(RAW_CLOSE);
    Ok(out)
}

// spec: canon-kit/SPEC.md §The reference-link grammar — the body is a Liquid raw block, its tags
// inside HTML comments so a markdown-only reader renders nothing for them
const RAW_OPEN: &str = "<!-- {% raw %} -->\n";
const RAW_CLOSE: &str = "<!-- {% endraw %} -->\n";

fn carries_raw_close(text: &str) -> bool {
    let mut rest = text;
    while let Some(i) = rest.find("{%") {
        let tag = rest[i + 2..].trim_start_matches('-').trim_start();
        if tag.starts_with("endraw") {
            return true;
        }
        rest = &rest[i + 2..];
    }
    false
}

// spec: canon-kit/SPEC.md §The reference-link grammar — every mirrored source path, repo-relative,
// in byte order: one directory level down, a SPEC.md where the mirror carries them and its optional
// README.md, plus the doctrine deliverable. Derived from the tree, so a new kit joins by existing.
fn sources(ctx: &Ctx) -> Result<Vec<String>, Fault> {
    let mut dirs: Vec<String> = Vec::new();
    for (name, is_dir) in walk::list_dir(Path::new(&ctx.root)).map_err(Fault::input)? {
        if is_dir && !name.starts_with('.') {
            dirs.push(name);
        }
    }
    dirs.sort();
    let mut out: Vec<String> = Vec::new();
    for d in dirs {
        if !Path::new(&ctx.under(&format!("{}/SPEC.md", d))).is_file() {
            continue;
        }
        if ctx.specs {
            out.push(format!("{}/SPEC.md", d));
        }
        if Path::new(&ctx.under(&format!("{}/README.md", d))).is_file() {
            out.push(format!("{}/README.md", d));
        }
    }
    if Path::new(&ctx.under("doctrine-kit/DOCTRINE.md")).is_file() {
        out.push("doctrine-kit/DOCTRINE.md".to_string());
    }
    Ok(out)
}

fn context(root: &str) -> Result<Ctx, Fault> {
    let root = fresh::strip_trailing_slash(root).to_string();
    if !fresh::is_dir(&root) {
        return Err(Fault::input(format!("not a directory: {}", root)));
    }
    let here = walk::cwd().map_err(Fault::tool)?;
    let abs_root = walk::abs_against(&here, &root);
    let blob = self_repo_prefix(&walk::knob_scalar(BLOB_REF_KNOB).map_err(Fault::refused)?);
    let tree = blob.replace("/blob/", "/tree/");
    let specs = walk::knob_scalar(SPECS_KNOB).map_err(Fault::refused)? != "off";
    Ok(Ctx {
        root,
        abs_root,
        blob,
        tree,
        specs,
    })
}

// spec: gate-sdk/SPEC.md §The non-gate arm — the three modes ride the arm's own argv tail, so one
// member serves the freshness comparator (`--list`, `--emit <src>`) and the regen command
// (`--write`) exactly as the one shell tool did.
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let (mode, root) = parse(args).map_err(Fault::usage)?;
    let ctx = context(&root)?;

    match mode {
        Mode::List => {
            let mut out = String::new();
            for s in sources(&ctx)? {
                out.push_str(&s);
                out.push('\n');
            }
            Ok(out)
        }
        Mode::One(src) => {
            if src.is_empty() {
                return Err(Fault::usage(format!("--emit needs a source path\n{}", USAGE)));
            }
            if !Path::new(&ctx.under(&src)).is_file() {
                return Err(Fault::refused(format!("source not found: {}", ctx.under(&src))));
            }
            emit_one(&ctx, &src, &mut governed(&ctx)?)
        }
        Mode::Write => {
            let srcs = sources(&ctx)?;
            let mirror = spec::mirror_root().map_err(Fault::refused)?;
            let mut gov = governed(&ctx)?;
            let mut pages: Vec<(String, String)> = Vec::new();
            for src in &srcs {
                pages.push((ctx.under(&format!("{}/{}", mirror, src)), emit_one(&ctx, src, &mut gov)?));
            }
            super::rewrite::writable_all(pages.iter().map(|(dest, _)| dest))?;
            for (dest, _) in &pages {
                if let Some((dir, _)) = dest.rsplit_once('/') {
                    std::fs::create_dir_all(dir)
                        .map_err(|e| Fault::tool(format!("cannot create {}: {}", dir, e)))?;
                }
            }
            super::rewrite::write_all(&pages)?;
            Ok(format!(
                "docs-mirror: wrote {} mirror page(s) under {}/{}/\n",
                srcs.len(),
                ctx.root,
                mirror
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The non-gate arm — `--help` is no per-arm help flag: it is the
    // member's shape refusal, which carries the usage
    #[test]
    fn help_is_a_refusal_carrying_the_usage() {
        let _knobs = crate::knobenv::lock();
        for help in ["--help", "-h"] {
            let err = emit(&[help.to_string()]).expect_err("help must refuse");
            assert!(err.contains(help) && err.contains(USAGE), "{}", err);
        }
    }

    // spec: canon-kit/SPEC.md §The reference-link grammar — the mirrored set is exactly one
    // directory level of SPEC/README plus the doctrine deliverable, so a nested or root-level
    // page is not topology-preserved and takes a blob link instead
    #[test]
    fn the_mirrored_set_is_one_directory_level_plus_the_doctrine_deliverable() {
        for specs in [true, false] {
            assert_eq!(is_mirrored("gate-sdk/SPEC.md", specs), specs);
            assert!(is_mirrored("gate-sdk/README.md", specs));
            assert!(is_mirrored("doctrine-kit/DOCTRINE.md", specs));
            assert!(!is_mirrored("SPEC.md", specs));
            assert!(!is_mirrored("a/b/SPEC.md", specs));
            assert!(!is_mirrored("gate-sdk/SPEC-amendment.md", specs));
        }
    }

    // spec: canon-kit/SPEC.md §The reference-link grammar — with the SPECs left out, a directory
    // still joins by holding one, its README is still mirrored, and a link to the SPEC takes the
    // blob form with its section kept
    #[test]
    fn leaving_the_specs_out_keeps_the_readmes_and_links_to_the_repository() {
        let _knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-mirror-specs.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for (rel, body) in [
            ("a/SPEC.md", "# a\n\n## Gamma\n"),
            ("a/README.md", "# a\n"),
            ("b/README.md", "# b\n"),
            ("doctrine-kit/DOCTRINE.md", "# d\n"),
        ] {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        }
        let root = d.display().to_string();
        let ctx = |specs| Ctx {
            root: root.clone(),
            abs_root: root.clone(),
            blob: "https://example.test/blob/master/".to_string(),
            tree: "https://example.test/tree/master/".to_string(),
            specs,
        };
        let line = "See [the section](SPEC.md#gamma) and [the page](README.md).";
        assert_eq!(sources(&ctx(true)).unwrap(), ["a/SPEC.md", "a/README.md", "doctrine-kit/DOCTRINE.md"]);
        assert_eq!(rewrite_line(&ctx(true), "a", line), line);
        assert_eq!(sources(&ctx(false)).unwrap(), ["a/README.md", "doctrine-kit/DOCTRINE.md"]);
        assert_eq!(
            rewrite_line(&ctx(false), "a", line),
            "See [the section](https://example.test/blob/master/a/SPEC.md#gamma) and [the page](README.md)."
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — a tree that binds nothing mirrors its
    // SPECs, so the knob's arrival changes no adopter's site; a value outside the two refuses
    #[test]
    fn a_tree_that_binds_nothing_mirrors_its_specs() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-mirror-default.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let gates = d.join("gates");
        std::fs::create_dir_all(&gates).expect("scratch");
        std::fs::create_dir_all(d.join("tree/a")).expect("scratch");
        std::fs::write(d.join("tree/a/SPEC.md"), "# a\n").expect("write");
        std::fs::write(d.join("tree/a/README.md"), "# a\n").expect("write");
        knobs.set("GATE_SDK_GATES_DIR", &gates.display().to_string());
        knobs.remove("CANON_KIT_KNOB_FILE");
        knobs.remove("CANON_KIT_LOCAL_KNOB_FILE");
        knobs.remove(SPECS_KNOB);
        let root = walk::child(&d, "tree").display().to_string();
        let list = |config: &str| {
            std::fs::write(gates.join("canon-config.knobs"), config).expect("write");
            crate::knobs::reset(&knobs);
            emit(&["--list".to_string(), "--root".to_string(), root.clone()])
        };
        let every = "a/SPEC.md\na/README.md\n";
        assert_eq!(list("").expect("unbound"), every);
        assert_eq!(list("CANON_KIT_MIRROR_SPECS = on\n").expect("on"), every);
        assert_eq!(list("CANON_KIT_MIRROR_SPECS = off\n").expect("off"), "a/README.md\n");
        let refused = list("CANON_KIT_MIRROR_SPECS = no\n").expect_err("a malformed value refuses");
        assert!(refused.contains("CANON_KIT_MIRROR_SPECS must be on|off (got 'no')"), "{}", refused);
        assert_eq!(refused.status(), 2);
        // spec: canon-kit/SPEC.md §Layout and configuration — a copy left behind by the switch to
        // `off` is an orphan the freshness gate reds, and removing it is the whole of the repair
        let fresh = || crate::gates::docs_mirror_fresh::run(std::slice::from_ref(&root));
        list("").expect("unbound");
        emit(&["--write".to_string(), "--root".to_string(), root.clone()]).expect("the mirror writes");
        assert_eq!(fresh(), 0);
        list("CANON_KIT_MIRROR_SPECS = off\n").expect("off");
        assert_eq!(fresh(), 1);
        std::fs::remove_file(d.join("tree/docs/a/SPEC.md")).expect("the leftover copy");
        assert_eq!(fresh(), 0);
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §The non-gate arm — the crate path arithmetic that replaces
    // `realpath -m --relative-to`, including the climb-out the shell form also produced
    #[test]
    fn a_target_resolves_relative_to_the_root_and_may_climb_out_of_it() {
        assert_eq!(walk::relative_to("/r", &walk::normalize_abs("/r/a/../b/c")), "b/c");
        assert_eq!(walk::relative_to("/r", &walk::normalize_abs("/r/a/./b")), "a/b");
        assert_eq!(walk::relative_to("/r/x", &walk::normalize_abs("/r/x/../y")), "../y");
        assert_eq!(walk::relative_to("/r", &walk::normalize_abs("/r")), ".");
    }

    // spec: canon-kit/SPEC.md §The reference-link grammar — each citation form, the bare
    // resolution order, an ambiguous bare citation, a lead-clause match anchored on the whole
    // heading, a citation broken by a wrap, and the sites left plain
    #[test]
    fn each_resolvable_citation_renders_as_a_link_to_its_section() {
        let d = crate::scratch::temp(format!("checkwright-mirror-cite.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let put = |rel: &str, body: &str| {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        };
        put("b/SPEC.md", "# b\n\n## Gamma\n\n## Delta\n");
        put("c/README.md", "# c\n\n## Delta\n");
        let src = "# a\n\n## Alpha — the first\n\n## Beta\n\n\
            Cites §Beta, a/SPEC.md §Alpha here, `b/SPEC.md` §Gamma and [b](../b/SPEC.md) §Gamma rest.\n\n\
            Bare §Gamma, §Delta and §Nowhere.\n\n\
            A wrapped §Alpha\n  — the first continues.\n\n\
            Plain: `§Beta`, [see §Beta](x.md) <!-- §Beta -->.\n\n\
            ```\n§Beta\n```\n";
        put("a/SPEC.md", src);
        let root = d.display().to_string();
        let ctx = Ctx {
            root: root.clone(),
            abs_root: root.clone(),
            blob: "https://example.test/blob/master/".to_string(),
            tree: "https://example.test/tree/master/".to_string(),
            specs: true,
        };
        let mut gov = Governed {
            files: ["a/SPEC.md", "b/SPEC.md", "c/README.md"].iter().map(|r| ctx.under(r)).collect(),
            headings: HeadingCache::default(),
        };
        let lines: Vec<&str> = fresh::file_lines(src);
        let got = apply(&lines, cite_splices(&ctx, "a/SPEC.md", &lines, &mut gov).unwrap());
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(
            got[6],
            "Cites [§Beta](#beta), [a/SPEC.md §Alpha](#alpha--the-first) here, \
             [`b/SPEC.md` §Gamma](../b/SPEC.md#gamma) and [b §Gamma](../b/SPEC.md#gamma) rest."
        );
        assert_eq!(got[8], "Bare [§Gamma](../b/SPEC.md#gamma), §Delta and §Nowhere.");
        assert_eq!(got[10], "A wrapped [§Alpha");
        assert_eq!(got[11], "  — the first](#alpha--the-first) continues.");
        assert_eq!(got[13], lines[13]);
        assert_eq!(got[2], lines[2]);
        assert_eq!(got[16], lines[16]);
    }

    // spec: canon-kit/SPEC.md §The reference-link grammar — a source may carry any Liquid-looking
    // text except the raw block's closing tag, in either whitespace-control spelling
    #[test]
    fn only_a_raw_close_tag_is_refused() {
        assert!(!carries_raw_close("runs-on: `${{ matrix.runner }}` and an unbalanced `${{`"));
        assert!(!carries_raw_close("{% raw %} and {% include x %}"));
        assert!(carries_raw_close("a {% endraw %} here"));
        assert!(carries_raw_close("a {%- endraw -%} here"));
        assert!(RAW_OPEN.starts_with("<!--") && RAW_CLOSE.trim_end().ends_with("-->"));
    }
}
