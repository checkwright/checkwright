// spec: gate-sdk/SPEC.md §check-action-pinning — every ref a scanned surface runs is immutable:
// a `uses:` ref a full 40-hex commit SHA or a repo-local ./ path git pins at checkout, and an
// image ref a digest
use crate::actions_run::{actions_shaped, records};
use crate::exit;
use crate::walk;
use std::path::Path;

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | 0x0b | 0x0c)
}

// spec: gate-sdk/SPEC.md §check-action-pinning — the ref-bearing line grammar:
// optional indent, an optional comment leader (a commented-out `uses:` still names a
// ref a reviewer may uncomment), an optional list dash, then `uses:`.
fn uses_value(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() && is_space(b[i]) {
        i += 1;
    }
    if i < b.len() && b[i] == b'#' {
        i += 1;
        while i < b.len() && is_space(b[i]) {
            i += 1;
        }
    }
    if i < b.len() && b[i] == b'-' {
        let save = i;
        i += 1;
        let mut n = 0;
        while i < b.len() && is_space(b[i]) {
            i += 1;
            n += 1;
        }
        if n == 0 {
            i = save;
        }
    }
    if !line.get(i..)?.starts_with("uses:") {
        return None;
    }
    i += "uses:".len();
    while i < b.len() && is_space(b[i]) {
        i += 1;
    }
    let rest = line.get(i..)?;
    let end = rest
        .bytes()
        .position(is_space)
        .unwrap_or(rest.len());
    Some(rest[..end].trim_matches(|c| c == '\'' || c == '"'))
}

fn lower_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

// spec: gate-sdk/SPEC.md §check-action-pinning — immutable iff a repo-local ./ path
// (the checkout pins it) or a trailing @ plus exactly 40 lowercase hex; a `docker://` ref is an
// image ref, and holding an expansion it stays red.
fn is_immutable(r: &str) -> bool {
    if r.starts_with("./") {
        return true;
    }
    if let Some(image) = r.strip_prefix("docker://") {
        return !image.contains('$') && digest_pinned(image);
    }
    match r.len().checked_sub(41) {
        Some(at) => r.as_bytes()[at] == b'@' && lower_hex(&r[at + 1..], 40),
        None => false,
    }
}

// spec: gate-sdk/SPEC.md §check-action-pinning — an image ref ends `@sha256:` plus 64 lowercase
// hex, a tag before the digest admitted since the digest alone decides what is pulled
fn digest_pinned(r: &str) -> bool {
    match r.rfind("@sha256:") {
        Some(at) => at > 0 && lower_hex(&r[at + "@sha256:".len()..], 64),
        None => false,
    }
}

// spec: gate-sdk/SPEC.md §check-action-pinning — YAML opens a comment at a `#` after any
// whitespace, a tab as much as a space
fn uncommented(raw: &str) -> &str {
    raw.as_bytes()
        .windows(2)
        .position(|w| matches!(w[0], b' ' | b'\t') && w[1] == b'#')
        .map_or(raw, |c| &raw[..c])
}

fn scalar(raw: &str) -> &str {
    uncommented(raw).trim().trim_matches(|c| c == '\'' || c == '"')
}

// spec: gate-sdk/SPEC.md §check-action-pinning — a flow mapping's `image:` entry, the one
// spelling of `container:` or a service that is not a block mapping or a string
fn flow_image(v: &str) -> Option<&str> {
    let inner = uncommented(v).strip_prefix('{')?.trim_end().strip_suffix('}')?;
    inner.split(',').find_map(|kv| kv.trim().strip_prefix("image:").map(scalar))
}

// spec: gate-sdk/SPEC.md §check-action-pinning — one block-YAML key: its 1-based line, its key path
// with a list item as a `-` segment, and its raw value
struct Key<'a> {
    line: usize,
    path: Vec<String>,
    raw: &'a str,
}

// spec: gate-sdk/SPEC.md §check-action-pinning — every key outside a block scalar's body, read by
// indentation
fn yaml_keys(text: &str) -> Vec<Key<'_>> {
    let mut out = Vec::new();
    let mut path: Vec<(usize, String)> = Vec::new();
    let mut block: Option<usize> = None;
    for (n, line) in records(text).into_iter().enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let body = line.trim_start();
        let mut indent = line.len() - body.len();
        if block.is_some_and(|b| body.is_empty() || indent > b) {
            continue;
        }
        block = None;
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        let mut body = body;
        if let Some(item) = body.strip_prefix("- ") {
            path.retain(|(i, _)| *i < indent);
            path.push((indent, "-".to_string()));
            let rest = item.trim_start();
            indent += body.len() - rest.len();
            body = rest;
        }
        let Some(colon) = body.find(':').filter(|&c| body[c + 1..].is_empty() || body[c + 1..].starts_with([' ', '\t'])) else {
            continue;
        };
        let key = scalar(&body[..colon]).to_string();
        let raw = Some(body[colon + 1..].trim()).filter(|r| !r.starts_with('#')).unwrap_or("");
        path.retain(|(i, _)| *i < indent);
        let keys: Vec<String> = path.iter().map(|(_, k)| k.clone()).chain([key.clone()]).collect();
        out.push(Key { line: n + 1, path: keys, raw });
        if raw.starts_with('|') || raw.starts_with('>') {
            block = Some(indent);
        } else if raw.is_empty() {
            path.push((indent, key));
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-action-pinning — a job's container and service images and a Docker
// action's `docker://` `runs.image`, as `(line, ref)`, read by key path: a list item opens a step
// and holds none of them, and a block scalar's body is no key
fn workflow_images(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for k in yaml_keys(text) {
        let keys: Vec<&str> = k.path.iter().map(String::as_str).collect();
        let value = scalar(k.raw);
        let image = match keys.as_slice() {
            ["jobs", _, "container"] if k.raw.starts_with('{') => flow_image(k.raw),
            ["jobs", _, "container"] => Some(value),
            ["jobs", _, "services", _] => flow_image(k.raw),
            ["jobs", _, "container", "image"] | ["jobs", _, "services", _, "image"] => Some(value),
            ["runs", "image"] if value.starts_with("docker://") => Some(value),
            _ => None,
        };
        if let Some(r) = image.filter(|r| !r.is_empty()) {
            out.push((k.line, r.to_string()));
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-action-pinning — the scalar values a dotted key path reaches, a `*`
// segment matching any one key or list item; a flow collection and a block scalar are no scalar
fn source_values(text: &str, key: &str) -> Vec<(usize, String)> {
    let want: Vec<&str> = key.split('.').collect();
    yaml_keys(text)
        .into_iter()
        .filter(|k| k.path.len() == want.len() && k.path.iter().zip(&want).all(|(got, w)| *w == "*" || got == w))
        .filter(|k| !k.raw.starts_with(['|', '>', '{', '[']))
        .map(|k| (k.line, scalar(k.raw).to_string()))
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

type SourceRef = (String, usize, String);

// spec: gate-sdk/SPEC.md §check-action-pinning — each `<file>:<key>` source, split at its last `:`,
// as `(file, line, ref)`; an entry with no `:`, a file the tree lacks and a key reaching no scalar
// refuse the run
fn named_sources(root: &Path, entries: &[String]) -> Result<Vec<SourceRef>, (i32, String)> {
    let mut out = Vec::new();
    for entry in entries {
        let Some((name, key)) = entry.rsplit_once(':') else {
            return Err((exit::REFUSED, format!("GATE_SDK_IMAGE_REFS entry {} names no key: write it <file>:<key>", entry)));
        };
        let p = root.join(name);
        if !p.is_file() {
            return Err((
                exit::REFUSED,
                format!("GATE_SDK_IMAGE_REFS entry {} names {}, which is not a file under {}", entry, name, root.display()),
            ));
        }
        let text = std::fs::read_to_string(&p).map_err(|e| {
            (
                exit::INPUT,
                format!("cannot read {} ({}) — the check could not run; treating as failure (not clean)", p.display(), e),
            )
        })?;
        let values = source_values(&text, key);
        if values.is_empty() {
            return Err((
                exit::REFUSED,
                format!("GATE_SDK_IMAGE_REFS entry {}: the key {} reaches no scalar value in {}", entry, key, p.display()),
            ));
        }
        out.extend(values.into_iter().map(|(n, r)| (p.display().to_string(), n, r)));
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-action-pinning — each `FROM` ref of a Dockerfile, as `(line,
// ref)`, past any `--platform=` option; `scratch` and an earlier stage's alias are exempt
fn dockerfile_froms(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut aliases: Vec<String> = Vec::new();
    for (n, line) in records(text).iter().enumerate() {
        let mut words = line.split_whitespace();
        if !words.next().is_some_and(|w| w.eq_ignore_ascii_case("FROM")) {
            continue;
        }
        let mut words = words.skip_while(|w| w.starts_with("--platform="));
        let Some(r) = words.next() else { continue };
        let exempt = r.eq_ignore_ascii_case("scratch") || aliases.contains(&r.to_ascii_lowercase());
        if words.next().is_some_and(|w| w.eq_ignore_ascii_case("AS")) {
            if let Some(alias) = words.next() {
                aliases.push(alias.to_ascii_lowercase());
            }
        }
        if !exempt {
            out.push((n + 1, r.to_string()));
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-action-pinning — `off` and `on` are the two readings; any other
// value is refused rather than read as either
fn pinning_value(raw: &str) -> Result<bool, &str> {
    match raw.trim() {
        "off" => Ok(false),
        "on" => Ok(true),
        v => Err(v),
    }
}

// spec: gate-sdk/SPEC.md §check-action-pinning — each named Dockerfile under the scan root, the
// first one the tree lacks refusing the run
fn named_dockerfiles(root: &Path, names: &[String]) -> Result<Vec<(String, String)>, (i32, String)> {
    let mut out = Vec::new();
    for name in names {
        let p = root.join(name);
        if !p.is_file() {
            return Err((exit::REFUSED, format!("GATE_SDK_DOCKERFILES names {}, which is not a file under {}", name, root.display())));
        }
        match std::fs::read_to_string(&p) {
            Ok(t) => out.push((p.display().to_string(), t)),
            Err(e) => {
                return Err((
                    exit::INPUT,
                    format!("cannot read {} ({}) — the check could not run; treating as failure (not clean)", p.display(), e),
                ))
            }
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-action-pinning — an image ref holding an expansion cannot be read
// statically, so it is counted and passes; any other is a finding unless digest-pinned
fn is_finding(r: &str, expansion: &str, unresolved: &mut usize) -> bool {
    if r.contains(expansion) {
        *unresolved += 1;
        return false;
    }
    !digest_pinned(r)
}

pub fn run(args: &[String]) -> i32 {
    let scanroot = args.first().map(String::as_str).unwrap_or(".");
    let root = Path::new(scanroot);
    if !root.is_dir() {
        eprintln!("check-action-pinning: scan root not found: {}", scanroot);
        return exit::REFUSED;
    }

    let pinning = match walk::knob_scalar("GATE_SDK_IMAGE_PINNING").and_then(|v| {
        pinning_value(&v).map_err(|v| format!("GATE_SDK_IMAGE_PINNING must be on or off, not '{}'", v))
    }) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("check-action-pinning: {}", e);
            return exit::REFUSED;
        }
    };
    let dockerfiles = match walk::knob_words("GATE_SDK_DOCKERFILES")
        .map_err(|e| (exit::REFUSED, e))
        .and_then(|names| named_dockerfiles(root, &names))
    {
        Ok(d) => d,
        Err((code, e)) => {
            eprintln!("check-action-pinning: {}", e);
            return code;
        }
    };
    let sources = match walk::knob_words("GATE_SDK_IMAGE_REFS")
        .map_err(|e| (exit::REFUSED, e))
        .and_then(|entries| named_sources(root, &entries))
    {
        Ok(s) => s,
        Err((code, e)) => {
            eprintln!("check-action-pinning: {}", e);
            return code;
        }
    };

    let files = match walk::find_files(root, &["yml", "yaml"]) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("check-action-pinning: {} — the check could not run; treating as failure (not clean)", e);
            return exit::INPUT;
        }
    };

    if files.is_empty() && dockerfiles.is_empty() && sources.is_empty() {
        println!(
            "ACTION-PINNING: clean (not applicable: no YAML under {} — 0 uses: refs to pin)",
            scanroot
        );
        return 0;
    }

    let (mut refs, mut images, mut unresolved) = (0usize, 0usize, 0usize);
    let mut stray: Vec<String> = Vec::new();
    let mut stray_images: Vec<String> = Vec::new();
    for (path, text) in &dockerfiles {
        for (n, r) in dockerfile_froms(text) {
            images += 1;
            if is_finding(&r, "$", &mut unresolved) {
                stray_images.push(format!("{}:{}: {}", path, n, r));
            }
        }
    }
    for (path, n, r) in &sources {
        images += 1;
        if is_finding(r, "$", &mut unresolved) {
            stray_images.push(format!("{}:{}: {}", path, n, r));
        }
    }
    for f in &files {
        let text = match std::fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!(
                    "check-action-pinning: cannot read {} ({}) — the check could not run; treating as failure (not clean)",
                    f.display(),
                    e
                );
                return exit::INPUT;
            }
        };
        let mut file_images: Vec<(usize, String)> = Vec::new();
        for (n, line) in text.lines().enumerate() {
            if let Some(v) = uses_value(line) {
                if v.is_empty() {
                    continue;
                }
                refs += 1;
                if !is_immutable(v) {
                    if v.starts_with("docker://") {
                        file_images.push((n + 1, v.to_string()));
                    } else {
                        stray.push(format!("{}:{}: {}", f.display(), n + 1, v));
                    }
                }
            }
        }
        if pinning && actions_shaped(&text) {
            for (n, r) in workflow_images(&text) {
                images += 1;
                // spec: gate-sdk/SPEC.md §check-action-pinning — an action's `docker://` image is
                // judged as `uses: docker://` is, so an expansion in it stays red
                let red = if r.starts_with("docker://") { !is_immutable(&r) } else { is_finding(&r, "${{", &mut unresolved) };
                if red {
                    file_images.push((n, r));
                }
            }
        }
        file_images.sort();
        stray_images.extend(file_images.into_iter().map(|(n, r)| format!("{}:{}: {}", f.display(), n, r)));
    }

    if !stray.is_empty() {
        println!("check-action-pinning: mutable action ref — a tag or branch is repointable by");
        println!("whoever owns it, so the code a run executes is not the code that was reviewed:");
        for s in &stray {
            println!("  {}", s);
        }
        println!("  help: replace the ref with the full 40-hex commit SHA the tag resolves to,");
        println!("        keeping the tag as a trailing comment (uses: owner/repo@<sha> # v1.2.3).");
        println!("        A repo-local ./ action needs no pin — the checkout already pins it.");
    }
    if !stray_images.is_empty() {
        println!("check-action-pinning: mutable image ref:");
        for s in &stray_images {
            println!("  {}", s);
        }
        println!("  help: pin each image by its digest, keeping the tag readable:");
        println!("        <name>:<tag>@sha256:<digest>.");
    }
    if !stray.is_empty() || !stray_images.is_empty() {
        return 1;
    }

    let image_note = if pinning || !dockerfiles.is_empty() || !sources.is_empty() {
        format!(
            "; {} image ref(s) across the YAML and {} Dockerfile(s) pinned by digest, {} unresolved",
            images,
            dockerfiles.len(),
            unresolved
        )
    } else {
        String::new()
    };
    println!(
        "ACTION-PINNING: clean ({} uses: ref(s) across {} YAML file(s) under {}, all immutable{})",
        refs,
        files.len(),
        scanroot,
        image_note
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn line_grammar_matches_the_shell_prefix() {
        assert_eq!(uses_value("uses: a/b@v1"), Some("a/b@v1"));
        assert_eq!(uses_value("  uses: a/b@v1"), Some("a/b@v1"));
        assert_eq!(uses_value("  - uses: a/b@v1"), Some("a/b@v1"));
        assert_eq!(uses_value("  # uses: a/b@v1"), Some("a/b@v1"));
        assert_eq!(uses_value("  #uses: a/b@v1"), Some("a/b@v1"));
        assert_eq!(uses_value("  # - uses: a/b@v1"), Some("a/b@v1"));
        assert_eq!(uses_value("-uses: a/b@v1"), None);
        assert_eq!(uses_value("name: uses: not-a-ref"), None);
        assert_eq!(uses_value("run: echo uses:"), None);
    }

    #[test]
    fn value_stops_at_whitespace_and_sheds_quotes() {
        assert_eq!(uses_value("uses: 'a/b@v1'  # comment"), Some("a/b@v1"));
        assert_eq!(uses_value("uses: \"a/b@v1\""), Some("a/b@v1"));
        assert_eq!(uses_value("uses:"), Some(""));
    }

    #[test]
    fn immutability_is_forty_lowercase_hex_or_a_local_path() {
        assert!(is_immutable(&format!("owner/action@{}", SHA)));
        assert!(is_immutable("./.github/actions/local"));
        assert!(!is_immutable("owner/action@v5"));
        assert!(!is_immutable("owner/action@main"));
        assert!(!is_immutable(&format!("owner/action@{}", &SHA[..39])));
        assert!(!is_immutable(&format!("owner/action@{}", SHA.to_uppercase())));
    }

    fn digest() -> String {
        format!("{}{}", SHA, &SHA[..24])
    }

    #[test]
    fn a_digest_is_sixty_four_lowercase_hex_after_sha256() {
        let d = digest();
        assert!(digest_pinned(&format!("alpine@sha256:{}", d)));
        assert!(!digest_pinned(&format!("alpine@sha256:{}", &d[..63])));
        assert!(!digest_pinned(&format!("alpine@sha256:{}", d.to_uppercase())));
        assert!(!digest_pinned(&format!("alpine@sha512:{}", d)));
        assert!(!digest_pinned(&format!("@sha256:{}", d)));
        assert!(!digest_pinned("alpine:3.20"));
    }

    #[test]
    fn a_tag_may_stand_before_the_digest() {
        assert!(digest_pinned(&format!("ghcr.io/o/i:1.2@sha256:{}", digest())));
        assert!(is_immutable(&format!("docker://alpine:3.20@sha256:{}", digest())));
        assert!(!is_immutable("docker://alpine:3.20"));
    }

    // spec: gate-sdk/SPEC.md §check-action-pinning — a `docker://` ref holding an expansion stays
    // red even with a digest, never counted unresolved
    #[test]
    fn a_docker_uses_ref_holding_an_expansion_stays_red() {
        assert!(!is_immutable(&format!("docker://${{{{ env.R }}}}@sha256:{}", digest())));
    }

    #[test]
    fn the_workflow_image_positions_are_read_by_key_path() {
        let text = concat!(
            "jobs:\n",
            "  a:\n",
            "    container: node:20\n",
            "    steps:\n",
            "      - image: not-a-position\n",
            "      - run: |\n",
            "          container: not-a-key\n",
            "  b:\n",
            "    container:\n",
            "      image: 'alpine:3' # tag\n",
            "    services:\n",
            "      db:\n",
            "        image: postgres:16\n",
            "      cache: { image: redis:7, ports: [6379] } # store\n",
            "  c:\n",
            "    container: { image: node:22 } # runtime\n",
            "image: top-level-not-a-position\n",
        );
        let got: Vec<(usize, String)> = workflow_images(text);
        let want: Vec<(usize, String)> = [(3, "node:20"), (10, "alpine:3"), (13, "postgres:16"), (14, "redis:7"), (16, "node:22")]
            .map(|(n, r)| (n, r.to_string()))
            .to_vec();
        assert_eq!(got, want);
    }

    // spec: gate-sdk/SPEC.md §check-action-pinning — a Docker action's `runs.image` is a position
    // where it opens `docker://`; a Dockerfile it builds is not, nor an `image:` under another key
    #[test]
    fn a_docker_action_image_is_read_where_it_names_a_registry_image() {
        let pulled = concat!("runs:\n", "  using: docker\n", "  image: 'docker://alpine:3'\n");
        assert_eq!(workflow_images(pulled), vec![(3, "docker://alpine:3".to_string())]);
        let built = concat!("runs:\n", "  using: docker\n", "  image: Dockerfile\n");
        assert!(workflow_images(built).is_empty());
        let elsewhere = concat!("inputs:\n", "  image: docker://alpine:3\n");
        assert!(workflow_images(elsewhere).is_empty());
    }

    // spec: gate-sdk/SPEC.md §check-action-pinning — a declared key path reaches block scalars only,
    // a `*` segment matching one key or one list item, and never a plain list scalar
    #[test]
    fn a_source_key_reaches_the_scalars_its_path_names() {
        let text = concat!(
            "default:\n",
            "  image: node:20 # runtime\n",
            "jobs:\n",
            "  lint:\n",
            "    image: alpine:3\n",
            "  test:\n",
            "    image: ${IMAGE}\n",
            "  flow: { image: not-read }\n",
            "images:\n",
            "  - ref: busybox:1\n",
            "plain:\n",
            "  - node:20\n",
        );
        let at = |key: &str| source_values(text, key);
        assert_eq!(at("default.image"), vec![(2, "node:20".to_string())]);
        assert_eq!(at("jobs.*.image"), vec![(5, "alpine:3".to_string()), (7, "${IMAGE}".to_string())]);
        assert_eq!(at("images.*.ref"), vec![(10, "busybox:1".to_string())]);
        assert!(at("jobs.flow").is_empty());
        assert!(at("plain.*").is_empty());
        assert!(at("default").is_empty());
        let mut unresolved = 0;
        assert!(!is_finding("${IMAGE}", "$", &mut unresolved));
        assert_eq!(unresolved, 1);
    }

    // spec: gate-sdk/SPEC.md §check-action-pinning — the entry splits at its last `:`, and each of the
    // three malformed declarations refuses at exit 2
    #[test]
    fn a_source_entry_splits_at_its_last_colon_and_refuses_three_ways() {
        let refused = |root: &Path, entry: &str| match named_sources(root, &[entry.to_string()]) {
            Err((code, msg)) => (code, msg),
            Ok(v) => panic!("{} read {} value(s) rather than refusing", entry, v.len()),
        };
        let (code, msg) = refused(Path::new("no-such-scan-root"), "a:b.yml:default.image");
        assert_eq!(code, exit::REFUSED);
        assert!(msg.contains("names a:b.yml,"), "{}", msg);
        assert_eq!(refused(Path::new("."), "no-colon.yml").0, exit::REFUSED);
        let good = walk::fixture_case_dirs("check-action-pinning")
            .into_iter()
            .find(|d| d.ends_with("good"))
            .expect("the check-action-pinning pair has no good case")
            .join("tree");
        assert_eq!(refused(&good, "ci.yml:default.nope").0, exit::REFUSED);
        let read = named_sources(&good, &["ci.yml:pipelines.*.image".to_string()]).expect("the good source reads");
        assert_eq!(read.len(), 2);
    }

    // spec: gate-sdk/SPEC.md §check-action-pinning — `scratch` and an earlier stage's alias are
    // exempt, case-insensitively; a later alias does not exempt an earlier `FROM`
    #[test]
    fn a_from_skips_platform_and_exempts_scratch_and_earlier_aliases() {
        let text = concat!(
            "# syntax=docker/dockerfile:1\n",
            "FROM --platform=$BUILDPLATFORM golang:1.22 AS Build\n",
            "from build AS test\n",
            "FROM SCRATCH\n",
            "FROM later\n",
            "FROM alpine:3 AS later\n",
        );
        let got: Vec<String> = dockerfile_froms(text).into_iter().map(|(n, r)| format!("{}:{}", n, r)).collect();
        assert_eq!(got, vec!["2:golang:1.22", "5:later", "6:alpine:3"]);
    }

    #[test]
    fn the_pinning_knob_refuses_a_value_outside_on_and_off() {
        assert_eq!(pinning_value("off"), Ok(false));
        assert_eq!(pinning_value(" on "), Ok(true));
        assert_eq!(pinning_value("yes"), Err("yes"));
        assert_eq!(pinning_value(""), Err(""));
    }

    #[test]
    fn a_named_dockerfile_the_tree_lacks_refuses_at_exit_2() {
        let got = named_dockerfiles(Path::new("no-such-scan-root"), &["Dockerfile".to_string()]);
        assert_eq!(got.map_err(|(code, _)| code), Err(exit::REFUSED));
    }
}
