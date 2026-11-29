// spec: gate-sdk/SPEC.md §check-rust-orphan-module — every tracked Rust file in a crate is reached
// from one of the crate's targets
use crate::exit::{self, Fault};
use crate::rust_code;
use crate::{listing, walk};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const NAME: &str = "check-rust-orphan-module";
const PATHS_KNOB: &str = "GATE_SDK_RUST_ORPHAN_PATHS";

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — each target kind: its table, its discovery
// key and the directory its discovered roots sit in
const KINDS: &[(&str, &str, &str)] = &[
    ("lib", "autolib", "src"),
    ("bin", "autobins", "src/bin"),
    ("test", "autotests", "tests"),
    ("bench", "autobenches", "benches"),
    ("example", "autoexamples", "examples"),
];
const PACKAGE_KEYS: &[&str] = &["name", "build", "autolib", "autobins", "autotests", "autobenches", "autoexamples"];
const TARGET_KEYS: &[&str] = &["name", "path"];

pub fn run(args: &[String]) -> i32 {
    match inner(args) {
        Ok(code) => code,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

fn parent(p: &str) -> &str {
    p.rfind('/').map_or("", |i| &p[..i])
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a path joined and read lexically, `.` and
// `..` resolved, `\` read as `/`; an absolute path is read as written
fn join(dir: &str, rel: &str) -> String {
    if walk::path_root(rel).is_some() {
        return rel.to_string();
    }
    let rel = rel.replace('\\', "/");
    let mut out: Vec<&str> = dir.split('/').filter(|c| !c.is_empty()).collect();
    for c in rel.split('/') {
        match c {
            "" | "." => {}
            ".." if out.last().is_some_and(|l| *l != "..") => {
                out.pop();
            }
            _ => out.push(c),
        }
    }
    out.join("/")
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Text(String),
    Flag(bool),
}

#[derive(Default, Debug)]
struct Target {
    name: Option<String>,
    path: Option<String>,
}

#[derive(Debug)]
struct Manifest {
    package: Option<String>,
    build: Option<Value>,
    auto: [bool; 5],
    lib: Option<Target>,
    tables: [Vec<Target>; 5],
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a one-line basic or literal string, or a
// boolean, with a trailing comment allowed; None for any other form
fn one_line_value(raw: &str) -> Option<Value> {
    let v = raw.trim();
    let rest_clean = |rest: &str| {
        let rest = rest.trim_start();
        rest.is_empty() || rest.starts_with('#')
    };
    for (word, flag) in [("true", true), ("false", false)] {
        if let Some(rest) = v.strip_prefix(word) {
            if rest_clean(rest) {
                return Some(Value::Flag(flag));
            }
        }
    }
    if v.starts_with("\"\"\"") || v.starts_with("'''") {
        return None;
    }
    if let Some(body) = v.strip_prefix('\'') {
        let end = body.find('\'')?;
        return rest_clean(&body[end + 1..]).then(|| Value::Text(body[..end].to_string()));
    }
    let body = v.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return rest_clean(&body[i + 1..]).then_some(Value::Text(out)),
            '\\' => match chars.next()?.1 {
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a key's dotted segments, each unquoted
fn key_segments(key: &str) -> Vec<String> {
    key.split('.').map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string()).collect()
}

fn header(line: &str) -> Option<(String, bool)> {
    let (inner, array) = match line.strip_prefix("[[") {
        Some(rest) => (rest.split("]]").next()?, true),
        None => (line.strip_prefix('[')?.split(']').next()?, false),
    };
    Some((key_segments(inner).join("."), array))
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a manifest with a `[package]` table, or a
// `package` key above every table header, makes a crate
fn has_package(text: &str) -> bool {
    let mut root = true;
    text.lines().map(str::trim).any(|l| match header(l) {
        Some((name, array)) => {
            root = false;
            !array && name == "package"
        }
        None => root && !l.starts_with('#') && l.find('=').is_some_and(|eq| key_segments(&l[..eq])[0] == "package"),
    })
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — the line-level reader: a table header opens a
// table and a read key is a one-line string or boolean; any other form of a read key is the line
// and the reason it refuses with
fn manifest(text: &str) -> Result<Manifest, (usize, String)> {
    let mut m = Manifest { package: None, build: None, auto: [true; 5], lib: None, tables: Default::default() };
    enum Scope {
        Root,
        Package,
        Lib,
        Kind(usize),
        Other,
    }
    let mut scope = Scope::Root;
    let mut closer: Option<&str> = None;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let n = n + 1;
        if let Some(c) = closer {
            if line.contains(c) {
                closer = None;
            }
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let Some((name, array)) = header(line) else { continue };
            scope = match (name.as_str(), array) {
                ("package", false) => Scope::Package,
                ("lib", false) => {
                    m.lib = Some(Target::default());
                    Scope::Lib
                }
                (t, true) => match KINDS.iter().position(|k| k.0 == t && t != "lib") {
                    Some(i) => {
                        m.tables[i].push(Target::default());
                        Scope::Kind(i)
                    }
                    None => Scope::Other,
                },
                _ => Scope::Other,
            };
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let (key, value) = (&line[..eq], &line[eq + 1..]);
        let v = value.trim_start();
        for opener in ["\"\"\"", "'''"] {
            if let Some(rest) = v.strip_prefix(opener) {
                if !rest.contains(opener) {
                    closer = Some(opener);
                }
            }
        }
        let segs = key_segments(key);
        let read: &[&str] = match scope {
            Scope::Root if segs[0] == "package" || KINDS.iter().any(|k| k.0 == segs[0]) => {
                return Err((n, format!("'{}' writes a target or the package outside its own table header", key.trim())));
            }
            Scope::Root => continue,
            Scope::Package => PACKAGE_KEYS,
            Scope::Lib | Scope::Kind(_) => TARGET_KEYS,
            Scope::Other => continue,
        };
        if !read.contains(&segs[0].as_str()) {
            continue;
        }
        if segs.len() > 1 {
            return Err((n, format!("'{}' is a dotted key — write '{}' as a one-line string or boolean", key.trim(), segs[0])));
        }
        let Some(value) = one_line_value(value) else {
            return Err((n, format!("'{}' is not a one-line string or boolean", segs[0])));
        };
        let key = segs[0].as_str();
        match (&scope, key, value) {
            (Scope::Package, "name", Value::Text(t)) => m.package = Some(t),
            (Scope::Package, "build", v) => m.build = Some(v),
            (Scope::Package, auto, Value::Flag(f)) if auto.starts_with("auto") => {
                if let Some(i) = KINDS.iter().position(|k| k.1 == auto) {
                    m.auto[i] = f;
                }
            }
            (Scope::Lib, "name", Value::Text(t)) => m.lib.get_or_insert_with(Target::default).name = Some(t),
            (Scope::Lib, "path", Value::Text(t)) => m.lib.get_or_insert_with(Target::default).path = Some(t),
            (Scope::Kind(i), "name", Value::Text(t)) => m.tables[*i].last_mut().expect("opened").name = Some(t),
            (Scope::Kind(i), "path", Value::Text(t)) => m.tables[*i].last_mut().expect("opened").path = Some(t),
            _ => return Err((n, format!("'{}' holds the wrong type", key))),
        }
    }
    Ok(m)
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a crate's roots: each kind's discovered files
// its `auto*` key allows bar those a declared table's name takes, each declared table's path or
// the files its name infers, and the build script
fn roots(m: &Manifest, files: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    match &m.lib {
        Some(t) => out.push(t.path.clone().unwrap_or_else(|| "src/lib.rs".into())),
        None if m.auto[0] => out.push("src/lib.rs".into()),
        None => {}
    }
    for (i, (_, _, dir)) in KINDS.iter().enumerate().skip(1) {
        if m.auto[i] {
            let displaced: BTreeSet<&str> = m.tables[i].iter().filter(|t| t.path.is_some()).filter_map(|t| t.name.as_deref()).collect();
            if i == 1 && !m.package.as_deref().is_some_and(|p| displaced.contains(p)) {
                out.push("src/main.rs".into());
            }
            for f in files {
                let Some(rest) = walk::rel_under(dir, f) else { continue };
                let parts: Vec<&str> = rest.split('/').collect();
                let name = match parts[..] {
                    [one] => one.strip_suffix(".rs"),
                    [sub, "main.rs"] => Some(sub),
                    _ => None,
                };
                if name.is_some_and(|n| !displaced.contains(n)) {
                    out.push(f.to_string());
                }
            }
        }
        for t in &m.tables[i] {
            match (&t.path, &t.name) {
                (Some(p), _) => out.push(p.clone()),
                (None, Some(name)) => {
                    out.push(format!("{}/{}.rs", dir, name));
                    out.push(format!("{}/{}/main.rs", dir, name));
                    if i == 1 && m.package.as_deref() == Some(name) {
                        out.push("src/main.rs".into());
                    }
                }
                (None, None) => {}
            }
        }
    }
    match &m.build {
        None | Some(Value::Flag(true)) => out.push("build.rs".into()),
        Some(Value::Text(p)) => out.push(p.clone()),
        Some(Value::Flag(false)) => {}
    }
    out
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — where a file's text is read: the directory
// its `mod` children resolve under, the directory a `#[path]` outside inline modules resolves
// against, and the inline modules it opens inside
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    dir: String,
    base: String,
    inline: Vec<String>,
}

impl Place {
    fn of(file: &str) -> Place {
        Place { dir: parent(file).to_string(), base: parent(file).to_string(), inline: Vec::new() }
    }

    fn module_dir(&self) -> String {
        self.inline.iter().fold(self.dir.clone(), |d, s| join(&d, s))
    }

    fn path_base(&self) -> String {
        if self.inline.is_empty() {
            self.base.clone()
        } else {
            self.module_dir()
        }
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — an inline module's step: its name as a
    // segment, or a `#[path]` directory resolved as a declaration's path is, which then holds
    // what the module declares
    fn enter(&self, step: &Step) -> Place {
        match step {
            Step::Segment(name) => {
                let mut p = self.clone();
                p.inline.push(name.clone());
                p
            }
            Step::Dir(d) => {
                let at = join(&self.path_base(), d);
                Place { dir: at.clone(), base: at, inline: Vec::new() }
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Step {
    Segment(String),
    Dir(String),
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — an identifier byte: ASCII alphanumeric, `_`,
// or any byte of a non-ASCII character
fn ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || !b.is_ascii()
}

fn skip_space(code: &[u8], mut i: usize) -> usize {
    while i < code.len() && code[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn back_space(code: &[u8], mut k: usize) -> usize {
    while k > 0 && code[k - 1].is_ascii_whitespace() {
        k -= 1;
    }
    k
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — an identifier at `i`, a raw `r#` dropped
fn ident_at(code: &[u8], i: usize) -> Option<(String, usize)> {
    let from = if code.get(i..i + 2) == Some(b"r#") { i + 2 } else { i };
    if !code.get(from).is_some_and(|b| ident_byte(*b) && !b.is_ascii_digit()) {
        return None;
    }
    let mut end = from;
    while end < code.len() && ident_byte(code[end]) {
        end += 1;
    }
    Some((String::from_utf8_lossy(&code[from..end]).into_owned(), end))
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a text past its leading whitespace, line
// comments and nested block comments
fn past_comments(mut s: &str) -> &str {
    loop {
        s = s.trim_start();
        if s.starts_with("//") {
            s = s.find('\n').map_or("", |n| &s[n..]);
        } else if s.starts_with("/*") {
            let mut depth = 0usize;
            let mut i = 0;
            let b = s.as_bytes();
            while i + 1 < b.len() {
                match &b[i..i + 2] {
                    b"/*" => {
                        depth += 1;
                        i += 2;
                    }
                    b"*/" => {
                        depth -= 1;
                        i += 2;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => i += 1,
                }
            }
            s = if depth == 0 { &s[i..] } else { "" };
        } else {
            return s;
        }
    }
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a string literal's value read from the
// file's text at `at`, past comments: a plain one with its escapes decoded, None for an escape
// Rust does not define, or a raw one at any hash count
fn literal_at(text: &str, at: usize) -> Option<String> {
    let s = past_comments(text.get(at..)?);
    if let Some(raw) = s.strip_prefix('r') {
        let hashes = raw.len() - raw.trim_start_matches('#').len();
        let body = raw[hashes..].strip_prefix('"')?;
        let close = format!("\"{}", "#".repeat(hashes));
        return Some(body[..body.find(&close)?].to_string());
    }
    let body = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '0' => out.push('\0'),
                e @ ('\\' | '"' | '\'') => out.push(e),
                'x' => {
                    let hex: String = [chars.next()?, chars.next()?].iter().collect();
                    out.push(char::from(u8::from_str_radix(&hex, 16).ok().filter(|v| *v < 0x80)?));
                }
                'u' => {
                    if chars.next()? != '{' {
                        return None;
                    }
                    let mut hex = String::new();
                    loop {
                        match chars.next()? {
                            '}' => break,
                            '_' if !hex.is_empty() => {}
                            h if h.is_ascii_hexdigit() && hex.len() < 6 => hex.push(h),
                            _ => return None,
                        }
                    }
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                '\n' => {
                    while chars.peek().is_some_and(|w| w.is_whitespace()) {
                        chars.next();
                    }
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — the outer attributes before an item at `at`,
// a visibility skipped: each as its `[…]` span
fn attributes_before(code: &[u8], at: usize) -> Vec<(usize, usize)> {
    let mut k = back_space(code, at);
    if k > 0 && code[k - 1] == b')' {
        let mut depth = 0usize;
        let mut j = k;
        while j > 0 {
            j -= 1;
            match code[j] {
                b')' => depth += 1,
                b'(' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
        }
        let w = back_space(code, j);
        if w >= 3 && &code[w - 3..w] == b"pub" {
            k = w;
        }
    }
    let w = back_space(code, k);
    if w >= 3 && &code[w - 3..w] == b"pub" && (w == 3 || !ident_byte(code[w - 4])) {
        k = w - 3;
    }
    let mut out = Vec::new();
    loop {
        let close = back_space(code, k);
        if close == 0 || code[close - 1] != b']' {
            break;
        }
        let mut depth = 0usize;
        let mut j = close;
        let mut open = None;
        while j > 0 {
            j -= 1;
            match code[j] {
                b']' => depth += 1,
                b'[' => {
                    depth -= 1;
                    if depth == 0 {
                        open = Some(j);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(open) = open else { break };
        if open == 0 || code[open - 1] != b'#' {
            break;
        }
        out.push((open + 1, close - 1));
        k = open - 1;
    }
    out
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — the `path = "<p>"` values an attribute names:
// `(Some, exact)` for `#[path]`, and for `#[cfg_attr]` each `path` it names with `exact` false
fn attribute_paths(code: &[u8], text: &str, (from, to): (usize, usize)) -> (Vec<String>, bool) {
    let Some((name, after)) = ident_at(code, skip_space(code, from)) else { return (Vec::new(), false) };
    let path_value = |i: usize| -> Option<String> {
        let eq = skip_space(code, i);
        (code.get(eq) == Some(&b'=')).then(|| literal_at(text, eq + 1)).flatten()
    };
    match name.as_str() {
        "path" => (path_value(after).into_iter().collect(), true),
        "cfg_attr" => {
            let mut found = Vec::new();
            let mut i = after;
            while i < to {
                if ident_byte(code[i]) && (i == 0 || !ident_byte(code[i - 1])) {
                    let mut end = i;
                    while end < to && ident_byte(code[end]) {
                        end += 1;
                    }
                    if &code[i..end] == b"path" {
                        found.extend(path_value(end));
                    }
                    i = end;
                } else {
                    i += 1;
                }
            }
            (found, false)
        }
        _ => (Vec::new(), false),
    }
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — one file a declaration reaches and the place
// its own text is read in
#[derive(Debug, PartialEq)]
struct Reach {
    file: String,
    place: Place,
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a module declaration's `#[path]` and
// `cfg_attr` paths, and whether its default location still compiles under some configuration
fn module_paths(code: &[u8], text: &str, at: usize) -> (Vec<String>, bool) {
    let mut paths = Vec::new();
    let mut default = true;
    for span in attributes_before(code, at) {
        let (found, exact) = attribute_paths(code, text, span);
        if exact && !found.is_empty() {
            default = false;
        }
        paths.extend(found);
    }
    (paths, default)
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — every file a view's declarations reach:
// `mod <name>;` under its `#[path]` or `cfg_attr` paths, an inline module's segment or `#[path]`
// directories for what it holds, and a literal `include!` read in the includer's place
fn declarations(file: &str, view: &rust_code::View, text: &str, place: &Place) -> Vec<Reach> {
    let code = view.code.as_bytes();
    let mut out = Vec::new();
    let mut stack: Vec<Option<Vec<Step>>> = Vec::new();
    let mut pending: Option<Vec<Step>> = None;
    let current = |stack: &[Option<Vec<Step>>]| {
        let mut places = vec![place.clone()];
        for steps in stack.iter().flatten() {
            places = places.iter().flat_map(|p| steps.iter().map(|s| p.enter(s))).collect();
            places.sort();
            places.dedup();
        }
        places
    };
    let mut i = 0;
    while i < code.len() {
        let b = code[i];
        if b == b'{' {
            stack.push(pending.take());
            i += 1;
            continue;
        }
        if b == b'}' {
            stack.pop();
            i += 1;
            continue;
        }
        if !(ident_byte(b) && (i == 0 || !(ident_byte(code[i - 1]) || code[i - 1] == b'#' || code[i - 1] == b'$'))) {
            i += 1;
            continue;
        }
        let mut end = i;
        while end < code.len() && ident_byte(code[end]) {
            end += 1;
        }
        let word = &code[i..end];
        if word == b"mod" {
            let Some((name, after)) = ident_at(code, skip_space(code, end)) else {
                i = end;
                continue;
            };
            let next = skip_space(code, after);
            match code.get(next) {
                Some(b'{') => {
                    let (paths, default) = module_paths(code, text, i);
                    let mut steps: Vec<Step> = paths.into_iter().map(Step::Dir).collect();
                    if default {
                        steps.push(Step::Segment(name));
                    }
                    pending = Some(steps);
                    i = next;
                    continue;
                }
                Some(b';') => {
                    let (paths, default) = module_paths(code, text, i);
                    for here in current(&stack) {
                        for p in &paths {
                            let target = join(&here.path_base(), p);
                            out.push(Reach { place: Place::of(&target), file: target });
                        }
                        if default {
                            let child = join(&here.module_dir(), &name);
                            for target in [format!("{}.rs", child), join(&child, "mod.rs")] {
                                let place = Place { dir: child.clone(), base: parent(&target).to_string(), inline: Vec::new() };
                                out.push(Reach { file: target, place });
                            }
                        }
                    }
                    i = next + 1;
                    continue;
                }
                _ => {}
            }
        } else if word == b"include" {
            let bang = skip_space(code, end);
            if code.get(bang) == Some(&b'!') {
                let open = skip_space(code, bang + 1);
                if code.get(open) == Some(&b'(') {
                    let close = (open + 1..code.len()).find(|&j| code[j] == b')');
                    let literal = close.filter(|&c| {
                        let inner = &code[open + 1..back_space(code, c)];
                        inner.strip_suffix(b",").unwrap_or(inner).iter().all(u8::is_ascii_whitespace)
                    });
                    if let Some(p) = literal.and_then(|_| literal_at(text, open + 1)) {
                        for place in current(&stack) {
                            out.push(Reach { file: join(parent(file), &p), place });
                        }
                    }
                }
            }
        }
        i = end;
    }
    out
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a file read as UTF-8, or the exit-3 fault
fn read_text(path: &str) -> Result<String, Fault> {
    let bytes = std::fs::read(path).map_err(|e| Fault::input(format!("cannot read {}: {}", path, e)))?;
    String::from_utf8(bytes).map_err(|e| Fault::input(format!("{} is not UTF-8: {}", path, e)))
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — every file the roots reach, and the
// `[LINT-PARSE]` record of each reached file that does not parse
fn reach(roots: &[String]) -> Result<(BTreeSet<String>, Vec<String>), Fault> {
    let mut reached = BTreeSet::new();
    let mut unparsed = Vec::new();
    let mut seen: BTreeSet<(String, Place)> = BTreeSet::new();
    let mut work: Vec<Reach> = roots.iter().map(|r| Reach { place: Place::of(r), file: r.clone() }).collect();
    while let Some(Reach { file, place }) = work.pop() {
        if !seen.insert((file.clone(), place.clone())) || !Path::new(&file).is_file() {
            continue;
        }
        reached.insert(file.clone());
        let text = read_text(&file)?;
        match rust_code::read(&text) {
            Ok(view) => work.extend(declarations(&file, &view, &text, &place)),
            Err(line) => unparsed.push(format!("{}:{}: [LINT-PARSE] unparseable span", file, line)),
        }
    }
    Ok((reached, unparsed))
}

fn inner(args: &[String]) -> Result<i32, Fault> {
    if !args.is_empty() {
        return Err(Fault::usage(format!("takes no arguments — its corpus is {}", PATHS_KNOB)));
    }
    let specs = walk::knob_words(PATHS_KNOB).map_err(Fault::refused)?;
    if specs.is_empty() {
        println!("RUST-ORPHAN: clean (not applicable: no Rust path configured)");
        return Ok(0);
    }
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
    let corpus: Vec<String> = listing::tracked(None, &specs)
        .map_err(|e| Fault::tool(e.text()))?
        .into_iter()
        .filter(|p| p.ends_with(".rs") && !walk::path_pruned(p, &prune) && !p.split('/').any(|c| c.starts_with('.')))
        .filter(|p| Path::new(p).is_file())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let tree = listing::tracked(None, &["*.rs", "*Cargo.toml"]).map_err(|e| Fault::tool(e.text()))?;
    let sources: Vec<&str> = tree.iter().map(String::as_str).filter(|p| p.ends_with(".rs")).collect();

    let mut crates: BTreeMap<String, String> = BTreeMap::new();
    for m in tree.iter().filter(|p| *p == "Cargo.toml" || p.ends_with("/Cargo.toml")) {
        if !Path::new(m).is_file() {
            continue;
        }
        let text = read_text(m)?;
        if has_package(&text) {
            crates.insert(parent(m).to_string(), text);
        }
    }
    let owner = |f: &str| -> Option<String> {
        let mut d = parent(f);
        loop {
            if crates.contains_key(d) {
                return Some(d.to_string());
            }
            if d.is_empty() {
                return None;
            }
            d = parent(d);
        }
    };

    let mut judged: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    for f in &corpus {
        read_text(f)?;
        if let Some(c) = owner(f) {
            judged.entry(c).or_default().push(f);
        }
    }
    let (mut records, mut unparsed) = (Vec::new(), Vec::new());
    for (dir, files) in &judged {
        let manifest_path = join(dir, "Cargo.toml");
        let m = manifest(&crates[dir]).map_err(|(line, why)| {
            Fault::input(format!("{}:{}: {} — the manifest reader reads a target's keys on one line under its own table header", manifest_path, line, why))
        })?;
        let local: Vec<&str> = sources
            .iter()
            .filter_map(|s| if dir.is_empty() { Some(*s) } else { walk::rel_under(dir, s) })
            .collect();
        let roots: Vec<String> = roots(&m, &local).iter().map(|r| join(dir, r)).collect();
        let (reached, bad) = reach(&roots)?;
        unparsed.extend(bad);
        let shown = if dir.is_empty() { "." } else { dir.as_str() };
        records.extend(
            files.iter().filter(|f| !reached.contains(**f)).map(|f| (f.to_string(), format!("{}: [RUST-ORPHAN] no target of {} reaches it", f, shown))),
        );
    }
    records.sort();
    if !unparsed.is_empty() {
        unparsed.sort();
        unparsed.dedup();
        for r in records.iter().map(|r| &r.1).chain(&unparsed) {
            println!("{}", r);
        }
        return Ok(exit::INPUT);
    }
    if records.is_empty() {
        let judged_files: usize = judged.values().map(Vec::len).sum();
        println!("RUST-ORPHAN: clean ({} Rust file(s) reached across {} crate(s))", judged_files, judged.len());
        return Ok(0);
    }
    println!("{}: Rust file(s) no target of their crate reaches:", NAME);
    for r in &records {
        println!("{}", r.1);
    }
    println!("  help: declare each file with a `mod` line in the module that owns it, move it under a");
    println!("        target, or delete it; a directory of Rust data takes an exclude pathspec in {}.", PATHS_KNOB);
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reached_from(text: &str, file: &str, place: Place) -> Vec<(String, Place)> {
        let view = rust_code::read(text).expect("reads");
        declarations(file, &view, text, &place).into_iter().map(|r| (r.file, r.place)).collect()
    }

    fn files(text: &str, file: &str) -> Vec<String> {
        let place = if file.ends_with("/lib.rs") || file.ends_with("/main.rs") || file.ends_with("/mod.rs") {
            Place::of(file)
        } else {
            let stem = file.trim_end_matches(".rs").to_string();
            Place { dir: stem, base: parent(file).to_string(), inline: Vec::new() }
        };
        reached_from(text, file, place).into_iter().map(|r| r.0).collect()
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — a lexical join resolves `.` and `..`
    #[test]
    fn a_join_is_lexical() {
        assert_eq!(join("src/a", "../b.rs"), "src/b.rs");
        assert_eq!(join("", "./src/lib.rs"), "src/lib.rs");
        assert_eq!(join("src", "x\\y.rs"), "src/x/y.rs");
        assert_eq!(join("", "../up.rs"), "../up.rs");
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — `mod <name>;` under any visibility and a
    // raw identifier reaches both spellings, a root's children under its directory and a
    // non-mod-rs file's under its stem; one in a comment or string reaches nothing
    #[test]
    fn a_declaration_reaches_both_spellings() {
        let text = "pub(crate) mod a;\npub mod r#b;\n// mod c;\nconst S: &str = \"mod d;\";\nmod e {}\n";
        assert_eq!(files(text, "src/lib.rs"), ["src/a.rs", "src/a/mod.rs", "src/b.rs", "src/b/mod.rs"]);
        assert_eq!(files("mod child;\n", "src/a.rs"), ["src/a/child.rs", "src/a/child/mod.rs"]);
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — an inline module adds its segment, and a
    // `#[path]` inside one resolves under the directory those modules name
    #[test]
    fn an_inline_module_adds_its_segment() {
        let text = "mod inl {\n    mod x;\n    #[path = \"p.rs\"]\n    mod y;\n}\nmod z;\n";
        assert_eq!(files(text, "src/a.rs"), ["src/a/inl/x.rs", "src/a/inl/x/mod.rs", "src/a/inl/p.rs", "src/a/z.rs", "src/a/z/mod.rs"]);
        assert_eq!(files("mod blk {\n    #[path = \"q.rs\"] mod w;\n}\n", "src/lib.rs"), ["src/blk/q.rs"]);
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — `#[path]` replaces the default and is read
    // from the text; `cfg_attr` adds its path beside the default; a `cfg` gate changes nothing
    #[test]
    fn path_attributes_are_read_from_the_text() {
        let text = "/// doc\n#[cfg(test)]\n#[path = \"other/x.rs\"]\npub mod x;\n#[cfg_attr(unix, path = r\"u.rs\")]\nmod y;\n#[cfg(feature = \"z\")]\nmod z;\n";
        assert_eq!(
            files(text, "src/a.rs"),
            ["src/other/x.rs", "src/u.rs", "src/a/y.rs", "src/a/y/mod.rs", "src/a/z.rs", "src/a/z/mod.rs"]
        );
        let got = reached_from("#[path = \"p/loaded.rs\"]\nmod l;\n", "src/lib.rs", Place::of("src/lib.rs"));
        assert_eq!(got[0].1, Place::of("src/p/loaded.rs"));
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — an inline module's `#[path]` names the
    // directory what it declares resolves under: against the file's directory outside inline
    // modules, against theirs inside one, and beside the default under `cfg_attr`
    #[test]
    fn an_inline_module_path_names_its_directory() {
        assert_eq!(files("#[path = \"top\"]\nmod m {\n    mod n {\n        mod k;\n    }\n}\n", "src/lib.rs"), ["src/top/n/k.rs", "src/top/n/k/mod.rs"]);
        let text = "#[path = \"dir\"]\nmod m {\n    mod k;\n    #[path = \"x.rs\"] mod x;\n}\nmod inl {\n    #[path = \"d\"]\n    mod m2 { mod k2; }\n}\n";
        assert_eq!(files(text, "src/a.rs"), ["src/dir/k.rs", "src/dir/k/mod.rs", "src/dir/x.rs", "src/a/inl/d/k2.rs", "src/a/inl/d/k2/mod.rs"]);
        assert_eq!(files("#[cfg_attr(unix, path = \"u\")]\nmod m { mod k; }\n", "src/lib.rs"), ["src/m/k.rs", "src/m/k/mod.rs", "src/u/k.rs", "src/u/k/mod.rs"]);
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — a path literal is read past comments with
    // its escapes decoded, an undefined escape reaching nothing; a module name is read past ASCII
    #[test]
    fn a_literal_is_read_past_comments_and_escapes() {
        assert_eq!(literal_at("= /* a /* b */ */ // c\n \"p.rs\"]", 1).as_deref(), Some("p.rs"));
        assert_eq!(literal_at(" \"\\x70\\u{7_5}\\\\\\\"\\t\\\n   .rs\"", 0).as_deref(), Some("pu\\\"\t.rs"));
        assert_eq!(literal_at(" \"\\q.rs\"", 0), None);
        assert_eq!(literal_at(" \"\\x80.rs\"", 0), None);
        assert_eq!(files("#[path = /* c */ \"\\x70.rs\"]\nmod q;\ninclude!(/* c */ \"inc.rs\");\n", "src/lib.rs"), ["src/p.rs", "src/inc.rs"]);
        assert_eq!(files("#[path = \"u.rs\"]\nmod ü;\nmod naïve;\n", "src/lib.rs"), ["src/u.rs", "src/naïve.rs", "src/naïve/mod.rs"]);
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — a literal `include!` reaches its file in
    // the includer's place; a non-literal one reaches nothing
    #[test]
    fn an_include_is_read_in_place() {
        let place = Place { dir: "src/a".into(), base: "src".into(), inline: Vec::new() };
        let got = reached_from("mod m {\n    include!(\"gen/part.rs\");\n}\ninclude!(concat!(env!(\"OUT_DIR\"), \"/x.rs\"));\n", "src/a.rs", place);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, "src/gen/part.rs");
        assert_eq!(got[0].1.inline, ["m"]);
        assert_eq!(files("include!(\"t.rs\" , );\ninclude!(, \"u.rs\");\n", "src/lib.rs"), ["src/t.rs"]);
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — the manifest reader's tables, keys and
    // refusals
    #[test]
    fn the_manifest_reader_reads_one_line_keys() {
        let m = manifest("[package]\nname = \"p\"\nversion.workspace = true\nbuild = false\nautotests = false # off\ndescription = \"\"\"\nname = \"not\"\n\"\"\"\n[lib]\npath = 'src/l.rs'\n[[bin]]\nname = \"tool\"\n[[test]]\npath = \"t/x.rs\"\n[dependencies]\npath = { path = \"..\" }\n").expect("reads");
        assert_eq!(m.package.as_deref(), Some("p"));
        assert_eq!(m.build, Some(Value::Flag(false)));
        assert!(!m.auto[2] && m.auto[1]);
        assert_eq!(m.lib.as_ref().and_then(|t| t.path.as_deref()), Some("src/l.rs"));
        assert_eq!(m.tables[1][0].name.as_deref(), Some("tool"));
        assert_eq!(m.tables[2][0].path.as_deref(), Some("t/x.rs"));
        assert_eq!(manifest("bin = [{ name = \"x\" }]\n").err().map(|e| e.0), Some(1));
        assert_eq!(manifest("lib.path = \"x.rs\"\n").err().map(|e| e.0), Some(1));
        assert_eq!(manifest("[lib]\npath = \"\"\"\nx.rs\"\"\"\n").err().map(|e| e.0), Some(2));
        assert_eq!(manifest("[package]\nautobins = \"no\"\n").err().map(|e| e.0), Some(2));
        assert!(has_package("[ package ]\n") && !has_package("[workspace]\n[package.metadata]\n"));
        assert!(has_package("package.name = \"t\"\n") && has_package("package = { name = \"t\" }\n"));
        assert!(!has_package("[workspace]\npackage.version = \"1\"\n"));
        assert_eq!(manifest("package.name = \"t\"\n").err().map(|e| e.0), Some(1));
    }

    // spec: gate-sdk/SPEC.md §check-rust-orphan-module — the roots: discovery per kind under its
    // `auto*` key, a declared table's path or its name's inferred files, and the build script
    #[test]
    fn the_roots_cover_every_target_kind() {
        let files = ["src/lib.rs", "src/bin/a.rs", "src/bin/b/main.rs", "src/bin/b/util.rs", "tests/t.rs", "tests/common/mod.rs", "benches/b.rs", "examples/e/main.rs"];
        let m = manifest("[package]\nname = \"p\"\n").expect("reads");
        let r = roots(&m, &files);
        for want in ["src/lib.rs", "src/main.rs", "src/bin/a.rs", "src/bin/b/main.rs", "tests/t.rs", "benches/b.rs", "examples/e/main.rs", "build.rs"] {
            assert!(r.contains(&want.to_string()), "{} in {:?}", want, r);
        }
        assert!(!r.contains(&"src/bin/b/util.rs".to_string()) && !r.contains(&"tests/common/mod.rs".to_string()));
        let m = manifest("[package]\nname = \"p\"\nautotests = false\nautolib = false\nbuild = \"gen.rs\"\n[[test]]\nname = \"only\"\n[[bin]]\nname = \"p\"\n").expect("reads");
        let r = roots(&m, &files);
        assert!(!r.contains(&"tests/t.rs".to_string()) && !r.contains(&"src/lib.rs".to_string()));
        assert!(r.contains(&"tests/only.rs".to_string()) && r.contains(&"gen.rs".to_string()) && !r.contains(&"build.rs".to_string()));
        let m = manifest("[package]\nname = \"p\"\n[[bin]]\nname = \"a\"\npath = \"src/a_main.rs\"\n[[bin]]\nname = \"b\"\npath = \"src/b_main.rs\"\n[[bin]]\nname = \"p\"\npath = \"src/p_main.rs\"\n[[test]]\nname = \"t\"\npath = \"t/real.rs\"\n").expect("reads");
        let r = roots(&m, &files);
        for gone in ["src/bin/a.rs", "src/bin/b/main.rs", "src/main.rs", "tests/t.rs"] {
            assert!(!r.contains(&gone.to_string()), "{} in {:?}", gone, r);
        }
        for want in ["src/a_main.rs", "src/b_main.rs", "src/p_main.rs", "t/real.rs", "benches/b.rs"] {
            assert!(r.contains(&want.to_string()), "{} in {:?}", want, r);
        }
    }
}
