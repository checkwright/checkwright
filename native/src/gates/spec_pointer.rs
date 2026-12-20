// spec: canon-kit/SPEC.md §check-spec-pointer — every spec:/contract: directive on a governed
// source and every free-prose §<heading> citation on a governed manifest resolves
use crate::exit::Fault;
use crate::spec;
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-spec-pointer: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    if crate::walk::toplevel_in_opt(root).map_err(Fault::tool)?.is_none() {
        return Err(Fault::refused(format!(
            "{} is not a git repository — cannot verify tracked targets",
            root
        )));
    }
    // spec: canon-kit/SPEC.md §check-spec-pointer — the tracked-file membership set, filled once
    // from a single `git ls-files` pass rather than a per-pointer `--error-unmatch` exec
    let raw = crate::listing::tracked(Some(root), &[])
        .map_err(|e| Fault::tool(e.text_or(|_| "git ls-files failed".to_string())))?;
    let tracked: HashSet<&str> = raw.iter().map(String::as_str).collect();

    let whitelist = crate::walk::knob_array("CANON_KIT_COMMENT_WHITELIST").map_err(Fault::refused)?;
    let title_once = title_once()?;
    let tools = crate::walk::knob_array(EXTERNAL).map_err(Fault::refused)?;
    let mut headings: HeadingCache = HeadingCache::default();
    let mut errors: Vec<String> = Vec::new();
    let mut scanned = 0usize;
    let mut pointers = 0usize;
    let mut markers = 0usize;
    let mut withheld = 0usize;
    let mut external = 0usize;
    let spec_name = spec::spec_name().map_err(Fault::refused)?;

    for f in spec::comment_surface(root, false, spec::COMMENT_SURFACE).map_err(Fault::input)? {
        let rel = rel_of(root, &f);
        if spec::comment_whitelisted(&rel, &whitelist) {
            continue;
        }
        scanned += 1;
        let text = spec::read_text(Path::new(&f)).map_err(Fault::input)?;
        for (idx, line) in text.lines().enumerate() {
            let body = match directive_body(line) {
                Some(b) => b,
                None => continue,
            };
            let lineno = idx + 1;
            let is_contract = body.starts_with("contract:");
            let after = if is_contract {
                &body["contract:".len()..]
            } else {
                &body["spec:".len()..]
            };
            // spec: gate-sdk/SPEC.md §The workflow directory — contract: rules two payloads, and
            // the version-marker form names no path to resolve
            if is_contract && is_version_marker(after.trim()) {
                markers += 1;
                continue;
            }
            pointers += 1;
            let lead = if is_contract { ToolLead::Path } else { tool_lead(after, &tools) };
            if matches!(lead, ToolLead::External) {
                external += 1;
                continue;
            }
            let (path, frag) = target(after);
            if matches!(lead, ToolLead::Bare) || path.is_empty() || path.starts_with('§') {
                errors.push(format!(
                    "{}:{}: pointer directive carries no target path: {}",
                    rel, lineno, body
                ));
                continue;
            }
            if !Path::new(&format!("{}/{}", root, path)).is_file() {
                // spec: canon-kit/SPEC.md §check-spec-pointer — a WITHHELD target is not a dangling
                // one: the kit root resolves and only its SPEC file is absent, which is a tree that
                // received the kits from a payload publishing that file rather than packing it
                if withheld_spec(root, &path, &spec_name) {
                    withheld += 1;
                    continue;
                }
                errors.push(format!(
                    "{}:{}: target file not found: {}",
                    rel, lineno, path
                ));
                continue;
            }
            if !tracked.contains(path.as_str()) {
                errors.push(format!("{}:{}: target file untracked: {}", rel, lineno, path));
                continue;
            }
            if !frag.is_empty()
                && !headings
                    .present(&format!("{}/{}", root, path), &frag, Mode::Exact)
                    .map_err(Fault::input)?
            {
                errors.push(format!(
                    "{}:{}: §heading not found in {}: §{}",
                    rel, lineno, path, frag
                ));
            }
        }
    }

    // spec: canon-kit/SPEC.md §check-spec-pointer — the prose-citation pass in prefix mode over
    // the manifest set; an untracked adjacent path is out of scope, an untracked link target
    // drops to the unqualified form
    let manifest_files = spec::manifest_files(root).map_err(Fault::input)?;
    let mut prose_cites = 0usize;
    let mut unqualified = 0usize;
    let manifests = manifest_files.len();
    let mut union: Vec<Heading> = Vec::new();
    for m in &manifest_files {
        let mf = m.display().to_string();
        let hs = headings.headings(&mf).map_err(Fault::input)?;
        union.extend(hs.iter().cloned());
        if !title_once {
            continue;
        }
        // spec: canon-kit/SPEC.md §check-spec-pointer — a title names one section per file
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for h in hs {
            match seen.get(h.stripped.as_str()) {
                Some(first) => errors.push(format!(
                    "{}:{},{}: heading title carried twice in one file: {}",
                    rel_of(root, &mf),
                    first,
                    h.line,
                    h.stripped
                )),
                None => {
                    seen.insert(h.stripped.as_str(), h.line);
                }
            }
        }
    }
    for cite in prose_citations(root, &manifest_files, &tracked).map_err(Fault::input)? {
        let prel = rel_of(root, &cite.file);
        let shown: String = cite.frag.chars().take(50).collect();
        match &cite.path {
            Some(path) => {
                prose_cites += 1;
                if cite.frag.is_empty() {
                    continue;
                }
                if !headings
                    .present(&format!("{}/{}", root, path), &cite.frag, Mode::Prefix)
                    .map_err(Fault::input)?
                {
                    errors.push(format!(
                        "{}:{}: §heading not found in {}: §{}",
                        prel, cite.line, path, shown
                    ));
                }
            }
            None => {
                unqualified += 1;
                if !union.iter().any(|h| h.prefix_of(&cite.frag)) {
                    errors.push(format!(
                        "{}:{}: §heading in no governed file: §{}",
                        prel, cite.line, shown
                    ));
                }
            }
        }
    }

    if !errors.is_empty() {
        println!("SPEC-POINTER: {} dangling pointer(s):", errors.len());
        for e in &errors {
            println!("  {}", e);
        }
        let rename = if title_once {
            ", and a title carried twice in one file is renamed apart"
        } else {
            ""
        };
        println!("  help: a spec:/contract: directive and a free-prose <path>.md §<heading> citation each bind a site to the requirement that governs it — the binding is only live if it resolves. Fix the <path> (repo-relative, tracked) or the §<heading> to name the current target, or drop the § fragment for a file-only pointer; a § with no path must name a heading some governed file carries{}. A renamed heading updates every inbound pointer and citation in the same commit.", rename);
        return Ok(1);
    }
    if scanned == 0 && manifests == 0 {
        println!("SPEC-POINTER: clean (not applicable: no governed source and no manifest file — 0 pointer(s) to resolve)");
        return Ok(0);
    }
    let once = if title_once {
        ", no title carried twice in one file"
    } else {
        ""
    };
    println!(
        "SPEC-POINTER: clean ({} directive pointer(s) across {} governed source(s), {} version-marker header(s) skipped as naming no path, {} naming a withheld kit SPEC, {} citing a declared external tool; {} path-qualified and {} unqualified prose citation(s) across {} manifest file(s); every target file tracked, named §heading present{})",
        pointers, scanned, markers, withheld, external, prose_cites, unqualified, manifests, once
    );
    Ok(0)
}

// spec: canon-kit/SPEC.md §Layout and configuration — `CANON_KIT_SPEC_POINTER_TITLE_ONCE` is `off`
// or `on`, and any other value refuses rather than resolving to either
fn title_once() -> Result<bool, Fault> {
    match crate::walk::knob_scalar("CANON_KIT_SPEC_POINTER_TITLE_ONCE").map_err(Fault::refused)?.as_str() {
        "off" => Ok(false),
        "on" => Ok(true),
        v => Err(Fault::refused(format!(
            "CANON_KIT_SPEC_POINTER_TITLE_ONCE must be off|on (got '{}')",
            v
        ))),
    }
}

fn rel_of(root: &str, f: &str) -> String {
    spec::strip_dot_slash(crate::walk::rel_under(root, f).unwrap_or(f))
}

// spec: canon-kit/SPEC.md §check-spec-pointer — the withheld predicate: the target is a kit root's
// own SPEC file, that root is a directory here, and only the file is missing. A path naming no
// resolvable root, or anything other than that root's SPEC, is a dangling pointer as before.
fn withheld_spec(root: &str, path: &str, spec_name: &str) -> bool {
    let Some((dir, file)) = path.rsplit_once('/') else {
        return false;
    };
    if file != spec_name || dir.is_empty() {
        return false;
    }
    Path::new(&format!("{}/{}", root, dir)).is_dir()
}

// spec: canon-kit/SPEC.md §check-spec-pointer — shape-only extraction of the directive lines
// across the hash and slash comment surfaces: the colon needs trailing whitespace or
// end-of-line, which parts a pointer from prose that merely opens with the keyword
pub(crate) fn directive_body(line: &str) -> Option<String> {
    let b = line.as_bytes();
    let mut i = lead_space(b, 0);
    let mut n = 0usize;
    if i < b.len() && b[i] == b'#' {
        while i < b.len() && b[i] == b'#' {
            i += 1;
            n += 1;
        }
    } else if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'/' {
        while i < b.len() && b[i] == b'/' {
            i += 1;
            n += 1;
        }
        if n < 2 {
            return None;
        }
    } else if i < b.len() && b[i] == b'*' {
        i += 1;
        n = 1;
    }
    if n == 0 {
        return None;
    }
    let rest_at = lead_space(b, i);
    let rest = &line[rest_at..];
    for kw in ["spec:", "contract:"] {
        if let Some(after) = rest.strip_prefix(kw) {
            if after.is_empty() || after.starts_with(' ') || after.starts_with('\t') {
                return Some(rest.to_string());
            }
        }
    }
    None
}

fn lead_space(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    i
}

// spec: gate-sdk/SPEC.md §The workflow directory — `^[a-z0-9-]+ v[0-9]+$`, the wire-format
// version its owning gate parses
fn is_version_marker(payload: &str) -> bool {
    let (name, ver) = match payload.split_once(' ') {
        Some(v) => v,
        None => return false,
    };
    if name.is_empty()
        || !name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return false;
    }
    match ver.strip_prefix('v') {
        Some(d) => !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()),
        None => false,
    }
}

fn significant(after: &str) -> &str {
    let mut sig = after;
    if let Some(p) = sig.find(" — ") {
        sig = &sig[..p];
    }
    if let Some(p) = sig.find(" -- ") {
        sig = &sig[..p];
    }
    sig.trim_matches(|c: char| c == ' ' || c == '\t')
}

pub const EXTERNAL: &str = "CANON_KIT_SPEC_POINTER_EXTERNAL";

// spec: canon-kit/SPEC.md §Layout and configuration — an element that could never lead a directive
pub fn external_refusal(token: &str) -> Option<String> {
    (token.is_empty() || token.contains(|c: char| c.is_whitespace() || c == '@' || c == '§'))
        .then(|| format!("{} element '{}' is empty or carries a blank, '@' or '§'", EXTERNAL, token))
}

enum ToolLead {
    External,
    Bare,
    Path,
}

// spec: canon-kit/SPEC.md §check-spec-pointer — a listed token leads an external directive with
// more text after it or `@` and a non-empty rest; alone, or with an empty rest, it names nothing
fn tool_lead(after: &str, tools: &[String]) -> ToolLead {
    let sig = significant(after);
    let (word, rest) = match sig.find([' ', '\t']) {
        Some(p) => (&sig[..p], sig[p..].trim()),
        None => (sig, ""),
    };
    for t in tools {
        if word == t {
            return if rest.is_empty() { ToolLead::Bare } else { ToolLead::External };
        }
        if let Some(v) = word.strip_prefix(t.as_str()).and_then(|r| r.strip_prefix('@')) {
            return if v.is_empty() { ToolLead::Bare } else { ToolLead::External };
        }
    }
    ToolLead::Path
}

// spec: canon-kit/SPEC.md §check-spec-pointer — the directive's payload: the significant head
// ends at the em-dash prose tail, the first whitespace-separated word is the path, and a §
// fragment may ride either that word or the words after it
pub(crate) fn target(after: &str) -> (String, String) {
    let sig = significant(after);
    let (mut path, prest) = match sig.find([' ', '\t']) {
        Some(p) => (
            sig[..p].to_string(),
            sig[p..].trim_matches(|c: char| c == ' ' || c == '\t').to_string(),
        ),
        None => (sig.to_string(), String::new()),
    };
    let mut frag = String::new();
    if let Some(p) = path.find('§') {
        frag = path[p + '§'.len_utf8()..].to_string();
        path = path[..p].to_string();
    } else if let Some(p) = prest.find('§') {
        frag = prest[p + '§'.len_utf8()..].to_string();
    }
    (
        path,
        frag.trim_matches(|c: char| c == ' ' || c == '\t').to_string(),
    )
}

struct Cite {
    file: String,
    line: usize,
    path: Option<String>,
    frag: String,
}

// spec: canon-kit/SPEC.md §check-spec-pointer — shape-only extraction of the three prose citation
// forms over the blank-line paragraph join, fenced code skipped; the fragment is the whole tail
// after the §, which the prefix-mode resolver reads a heading off
fn prose_citations(
    root: &str,
    files: &[std::path::PathBuf],
    tracked: &HashSet<&str>,
) -> Result<Vec<Cite>, String> {
    let mut out: Vec<Cite> = Vec::new();
    for p in files {
        let f = p.display().to_string();
        let rel = rel_of(root, &f);
        let text = spec::read_text(p)?;
        for para in paragraphs(&text) {
            for site in sites(&para.joined) {
                if let Some((start, path)) = site.path {
                    if tracked.contains(path.as_str()) {
                        out.push(Cite {
                            file: f.clone(),
                            line: para.line_of(start),
                            path: Some(path),
                            frag: site.frag,
                        });
                    }
                    continue;
                }
                let mut at_line = site.at;
                if let Some((start, target)) = &site.link {
                    at_line = *start;
                    if let Some(path) =
                        link_path(&rel, target).filter(|p| tracked.contains(p.as_str()))
                    {
                        out.push(Cite {
                            file: f.clone(),
                            line: para.line_of(*start),
                            path: Some(path),
                            frag: site.frag,
                        });
                        continue;
                    }
                }
                if site.bare {
                    out.push(Cite {
                        file: f.clone(),
                        line: para.line_of(at_line),
                        path: None,
                        frag: site.frag,
                    });
                }
            }
        }
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-spec-pointer — one prose paragraph, its physical lines joined with
// one space, each line's start offset kept so a joined offset reports on its physical line
pub(crate) struct Para {
    pub(crate) lines: Vec<usize>,
    pub(crate) joined: String,
    lstart: Vec<usize>,
}

impl Para {
    pub(crate) fn line_of(&self, at: usize) -> usize {
        let mut li = 0usize;
        for (i, s) in self.lstart.iter().enumerate() {
            if *s <= at {
                li = i;
            }
        }
        self.lines[li]
    }

    // spec: canon-kit/SPEC.md §The reference-link grammar — a joined offset as its physical line's
    // index in the paragraph and its byte offset in that line: from the first line's start, and
    // past a continued line's stripped indent, since the join keeps only the first line's
    pub(crate) fn locate(&self, at: usize) -> (usize, usize) {
        let from = |i: usize| if i > 0 { self.lstart[i] + 1 } else { self.lstart[i] };
        let mut li = 0usize;
        for i in 0..self.lstart.len() {
            if from(i) <= at {
                li = i;
            }
        }
        (li, at - from(li))
    }
}

// spec: canon-kit/SPEC.md §check-spec-pointer — the blank-line paragraph join, fenced code skipped
pub(crate) fn paragraphs(text: &str) -> Vec<Para> {
    let mut out: Vec<Para> = Vec::new();
    let mut fence = spec::Fence::default();
    let mut para: Vec<(usize, &str)> = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        if fence.delimits(raw) {
            join_para(&mut para, &mut out);
            continue;
        }
        if fence.is_open() ||spec::is_blank(raw) {
            join_para(&mut para, &mut out);
            continue;
        }
        para.push((idx + 1, raw));
    }
    join_para(&mut para, &mut out);
    out
}

fn join_para(para: &mut Vec<(usize, &str)>, out: &mut Vec<Para>) {
    if para.is_empty() {
        return;
    }
    let mut joined = String::new();
    let mut lstart: Vec<usize> = Vec::new();
    // spec: canon-kit/SPEC.md §check-spec-pointer — the line's start offset is taken *before*
    // the joining space is appended, so a citation opening a continued line reports on that
    // line; the asymmetry is the awk driver's and is reproduced rather than tidied
    for (i, (_, text)) in para.iter().enumerate() {
        lstart.push(joined.len());
        if i > 0 {
            joined.push(' ');
            joined.push_str(text.trim_start());
        } else {
            joined.push_str(text);
        }
    }
    out.push(Para {
        lines: para.iter().map(|(n, _)| *n).collect(),
        joined,
        lstart,
    });
    para.clear();
}

// spec: canon-kit/SPEC.md §check-spec-pointer — one § in a joined paragraph, read by shape alone:
// the `.md` path adjacent to it, else the link closing before it, and whether its bare reading
// passes the placeholder and code-span rules
pub(crate) struct Site {
    pub(crate) at: usize,
    pub(crate) frag: String,
    pub(crate) path: Option<(usize, String)>,
    pub(crate) link: Option<(usize, String)>,
    pub(crate) bare: bool,
}

pub(crate) fn sites(joined: &str) -> Vec<Site> {
    let b = joined.as_bytes();
    let mut out: Vec<Site> = Vec::new();
    for (at, _) in joined.match_indices('§') {
        let frag = joined[at + "§".len()..].to_string();
        let gap = back_space(b, at);
        let path = adjacent_path(b, gap);
        let link = if path.is_none() { link_target(b, gap) } else { None };
        // spec: canon-kit/SPEC.md §check-spec-pointer — a fragment not opening with a letter, a
        // digit or a backtick is a placeholder or the mark itself, and so is a § quoted inside a
        // code span; with no path, one opening with an ASCII digit is a section-number mark
        let in_span = b[..at].iter().filter(|&&c| c == b'`').count() % 2 == 1;
        let bare = !in_span && opens_heading(&frag) && !frag.starts_with(|c: char| c.is_ascii_digit());
        out.push(Site {
            at,
            frag,
            path,
            link,
            bare,
        });
    }
    out
}

pub(crate) fn opens_heading(frag: &str) -> bool {
    frag.chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '`')
}

fn back_space(b: &[u8], mut k: usize) -> usize {
    while k > 0 && matches!(b[k - 1], b' ' | b'\t') {
        k -= 1;
    }
    k
}

// spec: canon-kit/SPEC.md §check-spec-pointer — `[A-Za-z0-9._/-]+\.md[[:space:]]*§`: the maximal
// path-token run ending at the gap before the § must end in `.md`, bare or as a whole code span
fn adjacent_path(b: &[u8], gap: usize) -> Option<(usize, String)> {
    let tok = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'/' | b'-');
    let quoted = gap > 0 && b[gap - 1] == b'`';
    let end = if quoted { gap - 1 } else { gap };
    let mut i = end;
    while i > 0 && tok(b[i - 1]) {
        i -= 1;
    }
    if quoted && (i == 0 || b[i - 1] != b'`') {
        return None;
    }
    if end - i > 3 && b[..end].ends_with(b".md") {
        return Some((i, String::from_utf8_lossy(&b[i..end]).into_owned()));
    }
    None
}

// spec: canon-kit/SPEC.md §check-spec-pointer — a markdown link `[..](<target>)` closing at the gap
// before the §; the target is the link's first space-separated word, as check-md-refs reads it
fn link_target(b: &[u8], end: usize) -> Option<(usize, String)> {
    if end == 0 || b[end - 1] != b')' {
        return None;
    }
    let close = end - 1;
    let mut q = close;
    while q >= 2 {
        q -= 1;
        if b[q] == b')' {
            return None;
        }
        if b[q] == b'(' && b[q - 1] == b']' {
            let inner = String::from_utf8_lossy(&b[q + 1..close]).into_owned();
            let tgt = inner.split(' ').next().unwrap_or("").to_string();
            let open = b[..q - 1].iter().rposition(|&c| c == b'[').unwrap_or(q - 1);
            return (!tgt.is_empty()).then_some((open, tgt));
        }
    }
    None
}

// spec: canon-kit/SPEC.md §check-spec-pointer — the link target resolved from the citing file's
// directory with its `#anchor` stripped; a URL or a path climbing out of the tree resolves to none
pub(crate) fn link_path(citing_rel: &str, target: &str) -> Option<String> {
    if target.contains("://") || target.starts_with("mailto:") {
        return None;
    }
    let path = target.split('#').next().unwrap_or("");
    if path.is_empty() {
        return None;
    }
    let dir = citing_rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let mut stack: Vec<&str> = Vec::new();
    let climbed = crate::walk::fold_up(&mut stack, 0, dir, &['/']) + crate::walk::fold_up(&mut stack, 0, path, &['/']);
    (climbed == 0).then(|| stack.join("/"))
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Exact,
    Prefix,
}

// spec: canon-kit/SPEC.md §check-spec-pointer — one resolver, two callers: the directive pass
// matches the fragment whole, the prose pass as a boundary-anchored prefix that also takes a lead
// clause; both tolerate a trailing "(qualifier)"
#[derive(Clone)]
struct Heading {
    line: usize,
    text: String,
    stripped: String,
    lead: Option<Lead>,
}

#[derive(Clone)]
struct Lead {
    text: String,
    sep: String,
}

impl Heading {
    fn prefix_of(&self, frag: &str) -> bool {
        self.prefix_len(frag).is_some()
    }

    // spec: canon-kit/SPEC.md §check-spec-pointer — the length of the fragment prefix the heading
    // matched: its whole title, its qualifier-stripped title or its lead clause, longest first
    fn prefix_len(&self, frag: &str) -> Option<usize> {
        if is_prefix(frag, &self.text) {
            return Some(self.text.len());
        }
        if is_prefix(frag, &self.stripped) {
            return Some(self.stripped.len());
        }
        self.lead
            .as_ref()
            .filter(|l| is_prefix(frag, &l.text) && !frag[l.text.len()..].starts_with(l.sep.as_str()))
            .map(|l| l.text.len())
    }
}

// spec: canon-kit/SPEC.md §The reference-link grammar — the heading a citation resolved to, whole,
// and how much of the citing fragment it matched
pub(crate) struct Matched {
    pub(crate) heading: String,
    pub(crate) prefix: usize,
}

#[derive(Default)]
pub(crate) struct HeadingCache {
    files: HashMap<String, Vec<Heading>>,
}

impl HeadingCache {
    fn headings(&mut self, file: &str) -> Result<&Vec<Heading>, String> {
        if !self.files.contains_key(file) {
            let text = spec::read_text(Path::new(file))?;
            let markdown = file.ends_with(".md");
            let mut fence = spec::Fence::default();
            let mut v: Vec<Heading> = Vec::new();
            for (idx, line) in text.lines().enumerate() {
                // spec: canon-kit/SPEC.md §check-spec-pointer — a fenced line of a markdown file is
                // never a heading
                if markdown && fence.delimits(line) {
                    continue;
                }
                if fence.is_open() {
                    continue;
                }
                if let Some(h) = heading_text(line) {
                    let stripped = strip_qualifier(&h);
                    let lead = lead_clause(&h);
                    v.push(Heading {
                        line: idx + 1,
                        text: h,
                        stripped,
                        lead,
                    });
                }
            }
            // spec: canon-kit/SPEC.md §check-spec-pointer — a lead another heading in the file
            // shares names none of them
            let mut leads: HashMap<String, usize> = HashMap::new();
            for l in v.iter().filter_map(|h| h.lead.as_ref()) {
                *leads.entry(l.text.clone()).or_default() += 1;
            }
            for h in &mut v {
                if h.lead.as_ref().is_some_and(|l| leads[&l.text] > 1) {
                    h.lead = None;
                }
            }
            self.files.insert(file.to_string(), v);
        }
        Ok(self.files.get(file).expect("heading set just inserted"))
    }

    fn present(&mut self, file: &str, frag: &str, mode: Mode) -> Result<bool, String> {
        Ok(self.matched(file, frag, mode)?.is_some())
    }

    fn matched(&mut self, file: &str, frag: &str, mode: Mode) -> Result<Option<Matched>, String> {
        let stripped = strip_qualifier(frag);
        let hs = self.headings(file)?;
        Ok(hs.iter().find_map(|h| {
            let prefix = if mode == Mode::Prefix {
                h.prefix_len(frag)?
            } else if h.text == frag || h.stripped == frag || h.text == stripped || h.stripped == stripped {
                frag.len()
            } else {
                return None;
            };
            Some(Matched {
                heading: h.text.clone(),
                prefix,
            })
        }))
    }

    // spec: canon-kit/SPEC.md §The reference-link grammar — a prose citation naming its file
    // resolves there, in the prefix mode the prose pass uses
    pub(crate) fn resolve(&mut self, file: &str, frag: &str) -> Result<Option<Matched>, String> {
        self.matched(file, frag, Mode::Prefix)
    }

    // spec: canon-kit/SPEC.md §The reference-link grammar — a path-less citation resolves to the
    // citing file first, then to the one other file holding the heading; several or none is
    // nothing, while the gate's liveness verdict stays the union
    pub(crate) fn resolve_bare(
        &mut self,
        citing: &str,
        others: &[String],
        frag: &str,
    ) -> Result<Option<(String, Matched)>, String> {
        if let Some(m) = self.resolve(citing, frag)? {
            return Ok(Some((citing.to_string(), m)));
        }
        let mut found: Option<(String, Matched)> = None;
        for f in others.iter().filter(|f| f.as_str() != citing) {
            if let Some(m) = self.resolve(f, frag)? {
                if found.is_some() {
                    return Ok(None);
                }
                found = Some((f.clone(), m));
            }
        }
        Ok(found)
    }
}

// spec: canon-kit/SPEC.md §check-spec-pointer — the text before the first comma, em dash or colon,
// kept only when it is shorter than the heading; the separator is kept as the heading spells it,
// since a fragment continuing past the lead with it cites the whole heading
fn lead_clause(h: &str) -> Option<Lead> {
    let (cut, sep) = [", ", " — ", ": "]
        .iter()
        .filter_map(|sep| h.find(sep).map(|at| (at, *sep)))
        .min()?;
    let lead = h[..cut].trim_end();
    (!lead.is_empty()).then(|| Lead {
        text: lead.to_string(),
        sep: h[lead.len()..cut + sep.len()].to_string(),
    })
}

fn heading_text(line: &str) -> Option<String> {
    let b = line.as_bytes();
    let mut n = 0usize;
    while n < b.len() && b[n] == b'#' {
        n += 1;
    }
    if n == 0 || n > 6 || n >= b.len() || !matches!(b[n], b' ' | b'\t') {
        return None;
    }
    let mut s = n;
    while s < b.len() && matches!(b[s], b' ' | b'\t') {
        s += 1;
    }
    Some(
        line[s..]
            .trim_end_matches([' ', '\t'])
            .to_string(),
    )
}

// spec: canon-kit/SPEC.md §check-spec-pointer — `[[:space:]]*\([^)]*\)[[:space:]]*$`, awk's
// leftmost match of that anchored shape
fn strip_qualifier(s: &str) -> String {
    let b = s.as_bytes();
    for i in 0..b.len() {
        let mut j = i;
        while j < b.len() && matches!(b[j], b' ' | b'\t') {
            j += 1;
        }
        if b.get(j) != Some(&b'(') {
            continue;
        }
        j += 1;
        while j < b.len() && b[j] != b')' {
            j += 1;
        }
        if b.get(j) != Some(&b')') {
            continue;
        }
        j += 1;
        let mut k = j;
        while k < b.len() && matches!(b[k], b' ' | b'\t') {
            k += 1;
        }
        if k == b.len() {
            return s[..i].to_string();
        }
    }
    s.to_string()
}

fn is_prefix(text: &str, h: &str) -> bool {
    if h.is_empty() || !text.starts_with(h) {
        return false;
    }
    match text[h.len()..].chars().next() {
        None => true,
        Some(c) => !c.is_alphanumeric(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lead(after: &str) -> &'static str {
        match tool_lead(after, &["rfc".to_string(), "openapi".to_string()]) {
            ToolLead::External => "external",
            ToolLead::Bare => "bare",
            ToolLead::Path => "path",
        }
    }

    // spec: canon-kit/SPEC.md §check-spec-pointer — a listed token with more text, or `@` and a
    // non-empty rest, is external; alone or with an empty rest it names nothing; else a path
    #[test]
    fn a_listed_tool_token_leads_an_external_directive() {
        assert_eq!(lead(" rfc 9110 §5.3 — the content-negotiation rule"), "external");
        assert_eq!(lead(" openapi@3.1 §Paths"), "external");
        assert_eq!(lead(" rfc"), "bare");
        assert_eq!(lead(" rfc — prose only"), "bare");
        assert_eq!(lead(" openapi@ §Paths"), "bare");
        assert_eq!(lead(" x@1 §Thing"), "path");
        assert_eq!(lead(" rfcs/9110.md §5.3"), "path");
        assert_eq!(lead(" SPEC.md §rfc"), "path");
        assert!(matches!(tool_lead(" rfc 9110", &[]), ToolLead::Path));
    }

    // spec: canon-kit/SPEC.md §Layout and configuration — an element that could never lead a
    // directive refuses the knob
    #[test]
    fn a_malformed_external_element_is_refused() {
        assert_eq!(external_refusal("rfc"), None);
        for bad in ["", "two words", "openapi@3", "x§y"] {
            assert!(external_refusal(bad).is_some_and(|m| m.contains(EXTERNAL)), "{:?}", bad);
        }
    }
}
