// spec: canon-kit/SPEC.md §check-spec-embedded-source — a canonical spec's fenced block must not
// verbatim-copy a tracked source file
use crate::exit::Fault;
use crate::spec;
use crate::walk;
use std::collections::BTreeMap;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-spec-embedded-source: {}", e);
            e.status()
        }
    }
}

fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_ascii_whitespace())
}

// spec: canon-kit/SPEC.md §check-spec-embedded-source — a punctuation-only line is not evidence
// of a copy, so it counts toward neither side of the fraction
fn trivial(s: &str) -> bool {
    matches!(s, "" | "{" | "}" | "(" | ")" | "..." | "};" | "});" | "//" | "#")
}

struct Langs {
    lang2kind: BTreeMap<String, String>,
    ext2kind: BTreeMap<String, String>,
    base2kind: BTreeMap<String, String>,
    globs: Vec<String>,
}

// spec: canon-kit/SPEC.md §check-spec-embedded-source — the language roster is consumer config,
// each entry `<kind>|<aliases>|<globs>`; the illustrative list then drops a fence language from
// the map while leaving its file globs in the candidate index
// spec: gate-sdk/SPEC.md §The `# graph:` manifest — the fields are read through the row's declared
// packing, the parser the `knob:CANON_KIT_EMBED_LANGS.file-globs` projection also reads
fn langs() -> Result<Langs, String> {
    let mut l = Langs {
        lang2kind: BTreeMap::new(),
        ext2kind: BTreeMap::new(),
        base2kind: BTreeMap::new(),
        globs: Vec::new(),
    };
    for entry in crate::knobs::unpack("CANON_KIT_EMBED_LANGS")? {
        let field = |name: &str| -> Vec<String> {
            entry.iter().find(|(f, _)| *f == name).map(|(_, m)| m.clone()).unwrap_or_default()
        };
        let kind = field("kind").concat();
        for a in field("fence-langs") {
            l.lang2kind.insert(a, kind.clone());
        }
        for g in field("file-globs") {
            l.globs.push(g.to_string());
            match g.strip_prefix("*.") {
                Some(ext) if !ext.is_empty() => {
                    l.ext2kind.insert(ext.to_string(), kind.clone());
                }
                _ => {
                    l.base2kind.insert(g.to_string(), kind.clone());
                }
            }
        }
    }
    for i in walk::knob_array("CANON_KIT_EMBED_ILLUSTRATIVE")? {
        l.lang2kind.remove(&i);
    }
    Ok(l)
}

impl Langs {
    fn file_kind(&self, path: &str) -> String {
        let b = path.rsplit('/').next().unwrap_or(path);
        if let Some(k) = self.base2kind.get(b) {
            return k.clone();
        }
        let e = match b.rfind('.') {
            Some(i) => &b[i + 1..],
            None => b,
        };
        self.ext2kind.get(e).cloned().unwrap_or_default()
    }
}

// spec: canon-kit/SPEC.md §check-spec-embedded-source — a spec is never a source: a candidate
// named as the configured canonical spec or matching the amendment glob stays out of the index
fn is_spec_name(path: &str, spec_name: &str, amendment_glob: &str) -> bool {
    let b = path.rsplit('/').next().unwrap_or(path);
    b == spec_name || walk::pattern_match(amendment_glob, b)
}

// spec: canon-kit/SPEC.md §check-spec-embedded-source — a block's language is a bare alphabetic
// info string and nothing else; a richer opener still opens its block, which then has no
// language and is never judged
fn block_lang(opener: &str) -> String {
    let info = opener.trim_start_matches('`').trim_matches(|c: char| c.is_ascii_whitespace());
    if info.bytes().all(|c| c.is_ascii_alphabetic() || c == b'+') {
        info.to_ascii_lowercase()
    } else {
        String::new()
    }
}

struct Block {
    lang: String,
    kind: String,
    start: usize,
    nb: usize,
    lines: Vec<String>,
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("scan root not found: {}", root)));
    }
    let l = langs().map_err(Fault::refused)?;
    let threshold: f64 = walk::knob_scalar("CANON_KIT_EMBED_THRESHOLD")
        .map_err(Fault::refused)?
        .parse()
        .unwrap_or(0.0);
    let minlines: usize = walk::knob_scalar("CANON_KIT_EMBED_MINLINES")
        .map_err(Fault::refused)?
        .parse()
        .unwrap_or(0);
    let wirekind = walk::knob_scalar("CANON_KIT_EMBED_WIRE_KIND").map_err(Fault::refused)?;

    let queue = walk::knob_scalar("CANON_KIT_QUEUE_FILE").map_err(Fault::refused)?;
    let holder = crate::queue::holder_root(args.first(), &queue)?;
    let mut prune = walk::prune_dirs().map_err(Fault::refused)?;
    if let Some(top) = &holder {
        prune = prune.with_dir(top);
    }
    let sorted = |found: Vec<std::path::PathBuf>| -> Vec<String> {
        let mut out: Vec<String> = found.iter().map(|p| spec::strip_dot_slash(&p.display().to_string())).collect();
        out.sort();
        out.dedup();
        out
    };
    let mut candidates = sorted(walk::find_matching(Path::new(root), &prune, &l.globs).map_err(Fault::input)?);
    // spec: canon-kit/SPEC.md §check-spec-embedded-source — the holder's sources follow the
    // subject's: a canonical spec is read against its own tree's part, an amendment against both
    let ours = candidates.len();
    if let Some(top) = &holder {
        let prune = spec::holder_prune(top).map_err(Fault::refused)?;
        candidates.extend(sorted(walk::find_matching(Path::new(top), &prune, &l.globs).map_err(Fault::input)?));
    }

    let mut amendfiles: Vec<String> = spec::amendments_held(root, holder.as_deref())
        .map_err(Fault::input)?
        .iter()
        .map(|p| spec::strip_dot_slash(p))
        .collect();
    amendfiles.sort();
    amendfiles.dedup();

    // spec: canon-kit/SPEC.md §check-spec-embedded-source — a holder nested under the root has its
    // canonical specs in this walk, each a file of the holder and spelled as one
    let here = walk::cwd().map_err(Fault::tool)?;
    let nested = holder.as_deref().filter(|top| walk::under(&here, top));
    let of_nested = |f: &str| nested.is_some_and(|top| walk::under(top, f));
    let mut specs: Vec<String> = spec::canonical_specs(root)
        .map_err(Fault::input)?
        .into_iter()
        .map(|p| {
            let at = p.display().to_string();
            let abs = walk::abs_against(&here, &at);
            if of_nested(&abs) { abs } else { spec::strip_dot_slash(&at) }
        })
        .collect();
    specs.extend(amendfiles.iter().cloned());
    specs.retain(|s| !s.is_empty());
    specs.sort();
    specs.dedup();

    if specs.is_empty() {
        println!("SPEC-EMBEDDED-SOURCE: clean (not applicable: 0 spec files found)");
        return Ok(0);
    }

    // spec: canon-kit/SPEC.md §check-spec-embedded-source — the candidate index: one entry per
    // distinct non-trivial trimmed line, naming every source file carrying it
    let mut idx: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut fkind: BTreeMap<String, String> = BTreeMap::new();
    let spec_name = spec::spec_name().map_err(Fault::refused)?;
    let amendment_glob = walk::knob_scalar("CANON_KIT_AMENDMENT_GLOB").map_err(Fault::refused)?;
    for f in &candidates {
        if is_spec_name(f, &spec_name, &amendment_glob) {
            continue;
        }
        let text = match std::fs::read(Path::new(f)) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => return Err(Fault::input(format!("cannot read {}: {}", f, e))),
        };
        let mut seen: Vec<String> = Vec::new();
        for line in text.lines() {
            let s = trim(line);
            if trivial(s) {
                continue;
            }
            if !seen.iter().any(|x| x == s) {
                seen.push(s.to_string());
                idx.entry(s.to_string()).or_default().push(f.clone());
            }
            fkind
                .entry(f.clone())
                .or_insert_with(|| l.file_kind(f));
        }
    }

    let mut flagged: Vec<String> = Vec::new();
    for f in &specs {
        let text = match std::fs::read(Path::new(f)) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) => return Err(Fault::input(format!("cannot read {}: {}", f, e))),
        };
        // spec: canon-kit/SPEC.md §check-spec-embedded-source — the exemption is a path-identity
        // test against the amendment set rather than a name pattern, which is what re-arms it the
        // moment the amendment is deleted
        let is_amendment = amendfiles.iter().any(|a| a == f);
        let sources = match (is_amendment, of_nested(f)) {
            (true, _) => &candidates[..],
            (false, true) => &candidates[ours..],
            (false, false) => &candidates[..ours],
        };
        let mut block: Option<Block> = None;
        let mut skipblock = false;
        let mut lastnb = String::new();
        let mut fence = spec::Fence::default();
        for (idx0, line) in text.lines().enumerate() {
            let fnr = idx0 + 1;
            let opener = if fence.is_open() { None } else { spec::fence_opening(line) };
            let delimits = fence.delimits(line);
            match block.as_mut() {
                None => {
                    if let Some(lang) = opener.map(block_lang) {
                        skipblock = lastnb.contains("spec-embedded-source-exempt:");
                        let kind = l.lang2kind.get(&lang).cloned().unwrap_or_default();
                        block = Some(Block {
                            lang,
                            kind,
                            start: fnr,
                            nb: 0,
                            lines: Vec::new(),
                        });
                        continue;
                    }
                    if !trim(line).is_empty() {
                        lastnb = line.to_string();
                    }
                }
                Some(b) => {
                    if delimits {
                        if !skipblock {
                            if let Some(hit) = emit_block(
                                b, f, &idx, &fkind, sources, minlines, threshold, &wirekind,
                                is_amendment,
                            ) {
                                flagged.push(hit);
                            }
                        }
                        block = None;
                        lastnb = String::new();
                        continue;
                    }
                    let s = trim(line);
                    if trivial(s) {
                        continue;
                    }
                    b.nb += 1;
                    if !b.lines.iter().any(|x| x == s) {
                        b.lines.push(s.to_string());
                    }
                }
            }
        }
    }

    if !flagged.is_empty() {
        println!("check-spec-embedded-source: spec fenced block(s) verbatim-copy a tracked source");
        println!("file (the file is the home of the body); cite the path instead, or bless a");
        println!("genuinely-illustrative block:");
        println!();
        for l in &flagged {
            println!("{}", l);
        }
        println!("  help: replace the embedded body with a path reference to the cited source file, or, if the block is a genuine illustrative shape/schema example, add '<!-- spec-embedded-source-exempt: <reason> -->' on the line directly above the opening fence");
        return Ok(1);
    }
    println!(
        "SPEC-EMBEDDED-SOURCE: clean ({} spec file(s) scanned; no fenced block copies a tracked source)",
        specs.len()
    );
    Ok(0)
}

#[allow(clippy::too_many_arguments)]
fn emit_block(
    b: &Block,
    file: &str,
    idx: &BTreeMap<String, Vec<String>>,
    fkind: &BTreeMap<String, String>,
    candidates: &[String],
    minlines: usize,
    threshold: f64,
    wirekind: &str,
    is_amendment: bool,
) -> Option<String> {
    if b.kind.is_empty() || b.nb < minlines {
        return None;
    }
    // spec: canon-kit/SPEC.md §check-spec-embedded-source — the amendment wire-delta exemption is
    // scoped to the configured wire kind, never to amendments generally
    if b.kind == wirekind && is_amendment {
        return None;
    }
    let nd = b.lines.len();
    if nd < minlines {
        return None;
    }
    let mut hits: BTreeMap<&str, usize> = BTreeMap::new();
    for line in &b.lines {
        if let Some(files) = idx.get(line) {
            for f in files {
                if fkind.get(f).map(|k| k == &b.kind).unwrap_or(false) {
                    *hits.entry(f.as_str()).or_insert(0) += 1;
                }
            }
        }
    }
    // spec: canon-kit/SPEC.md §check-spec-embedded-source — the best-match scan runs the candidate
    // set in its own sorted order, so a tie resolves to one named file rather than to whichever
    // one a hash happened to yield first
    let mut best = 0.0f64;
    let mut bestf = "";
    for c in candidates {
        if let Some(n) = hits.get(c.as_str()) {
            let frac = *n as f64 / nd as f64;
            if frac > best {
                best = frac;
                bestf = c.as_str();
            }
        }
    }
    if best >= threshold {
        return Some(format!(
            "  {}:{}  [{}] ~{}% of {} lines copied from {}",
            file,
            b.start,
            b.lang,
            (best * 100.0 + 0.5) as i64,
            nd,
            bestf
        ));
    }
    None
}
