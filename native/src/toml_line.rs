// spec: gate-sdk/SPEC.md §check-rust-orphan-module — the line-level TOML reader a Cargo manifest's
// keys are read through, shared by every reader of one so no second hand-rolled spelling drifts

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Flag(bool),
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a one-line basic or literal string, or a
// boolean, with a trailing comment allowed; None for any other form
pub fn one_line_value(raw: &str) -> Option<Value> {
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
    let (text, end) = quoted(v)?;
    rest_clean(&v[end..]).then_some(Value::Text(text))
}

// spec: installer/SPEC.md §init — a basic string decoded through TOML 1.0's escapes, `\u` and `\U`
// naming a Unicode scalar value, or a literal string taken as written; the text and the offset past
// the closing quote, None for an unclosed string, a refused escape or a forbidden raw control
fn quoted(s: &str) -> Option<(String, usize)> {
    if let Some(body) = s.strip_prefix('\'') {
        let end = body.find('\'')?;
        if body[..end].chars().any(forbidden) {
            return None;
        }
        return Some((body[..end].to_string(), end + 2));
    }
    let body = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, i + 2)),
            '\\' => {
                let (j, e) = chars.next()?;
                let width = match e {
                    'u' => 4,
                    'U' => 8,
                    _ => 0,
                };
                if width > 0 {
                    let hex = body.get(j + 1..j + 1 + width)?;
                    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                        return None;
                    }
                    out.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
                    for _ in 0..width {
                        chars.next();
                    }
                    continue;
                }
                out.push(match e {
                    'b' => '\u{8}',
                    't' => '\t',
                    'n' => '\n',
                    'f' => '\u{c}',
                    'r' => '\r',
                    '"' => '"',
                    '\\' => '\\',
                    _ => return None,
                });
            }
            c if forbidden(c) => return None,
            c => out.push(c),
        }
    }
    None
}

// spec: installer/SPEC.md §init — TOML 1.0 bars U+0000 to U+001F but tab, and U+007F, unescaped in a string
fn forbidden(c: char) -> bool {
    (c < ' ' && c != '\t') || c == '\u{7f}'
}

// spec: gate-sdk/SPEC.md §check-rust-orphan-module — a key's dotted segments, each unquoted and a
// quoted one decoded, a dot inside quotes part of its segment; a segment that does not parse is
// kept as written, so it names no key a reader asks for
pub fn key_segments(key: &str) -> Vec<String> {
    let mut segs = Vec::new();
    let mut rest = key.trim();
    loop {
        let (seg, after) = match rest.starts_with(['"', '\'']).then(|| quoted(rest)).flatten() {
            Some((text, end)) => (text, rest[end..].trim_start()),
            None => {
                let end = rest.find('.').unwrap_or(rest.len());
                (rest[..end].trim().to_string(), &rest[end..])
            }
        };
        segs.push(seg);
        match after.strip_prefix('.') {
            Some(r) => rest = r.trim_start(),
            None => return segs,
        }
    }
}

// spec: installer/SPEC.md §init — the `=` ending a key, the first one outside a quoted segment
fn key_end(line: &str) -> Option<usize> {
    let mut i = 0;
    while i < line.len() {
        let rest = &line[i..];
        if rest.starts_with(['"', '\'']) {
            i += quoted(rest)?.1;
            continue;
        }
        if rest.starts_with('=') {
            return Some(i);
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    None
}

// spec: installer/SPEC.md §init — what a value leaves open past its line: a multi-line string, by
// its closer, and an array's bracket depth, so a body line is never read as a header or a key
#[derive(Default)]
struct Open {
    string: Option<&'static str>,
    depth: usize,
}

impl Open {
    fn any(&self) -> bool {
        self.string.is_some() || self.depth > 0
    }

    fn scan(&mut self, s: &str) {
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if let Some(close) = self.string {
                if close == "\"\"\"" && b[i] == b'\\' {
                    i += 2;
                } else if b[i..].starts_with(close.as_bytes()) {
                    i += close.len();
                    while b.get(i) == Some(&close.as_bytes()[0]) {
                        i += 1;
                    }
                    self.string = None;
                } else {
                    i += 1;
                }
                continue;
            }
            if let Some(opener) = ["\"\"\"", "'''"].into_iter().find(|o| b[i..].starts_with(o.as_bytes())) {
                self.string = Some(opener);
                i += opener.len();
                continue;
            }
            match b[i] {
                b'#' => return,
                b'"' | b'\'' => match quoted(&s[i..]) {
                    Some((_, end)) => i += end,
                    None => return,
                },
                b'[' => {
                    self.depth += 1;
                    i += 1;
                }
                b']' => {
                    self.depth = self.depth.saturating_sub(1);
                    i += 1;
                }
                _ => i += 1,
            }
        }
    }
}

pub fn header(line: &str) -> Option<(String, bool)> {
    let (inner, array) = match line.strip_prefix("[[") {
        Some(rest) => (rest.split("]]").next()?, true),
        None => (line.strip_prefix('[')?.split(']').next()?, false),
    };
    Some((key_segments(inner).join("."), array))
}

// spec: installer/SPEC.md §init — one `[package]` key read as TOML reads it, a quoted key decoded and
// every multi-line string and array body skipped; `Err` is a key in a form other than a one-line
// string, or a string that does not decode
pub fn package_string(text: &str, key: &str) -> Result<Option<String>, String> {
    let mut in_package = false;
    let mut root = true;
    let mut open = Open::default();
    for raw in text.lines() {
        let line = raw.trim();
        if open.any() {
            open.scan(line);
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            if let Some((name, array)) = header(line) {
                root = false;
                in_package = !array && name == "package";
            }
            continue;
        }
        let Some(eq) = key_end(line) else { continue };
        let (k, value) = (&line[..eq], &line[eq + 1..]);
        let segs = key_segments(k);
        let hit = (in_package && segs.len() == 1 && segs[0] == key)
            || (root && segs.len() == 2 && segs[0] == "package" && segs[1] == key);
        if hit {
            return match one_line_value(value) {
                Some(Value::Text(t)) => Ok(Some(t)),
                _ => Err(format!("the [package] {} value {} is not a one-line string", key, value.trim())),
            };
        }
        open.scan(value);
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §init — every TOML spelling of the one key reads the same name
    #[test]
    fn each_toml_spelling_of_the_key_reads_one_name() {
        for toml in [
            "[package]\nname = \"cw\"\n",
            "[package]\nname = \"cw\" # the crate\n",
            "[package]\nname = 'cw'\n",
            "[ package ]\nname = \"cw\"\n",
            "[package] # the crate\nname = \"cw\"\n",
            "package.name = \"cw\"\n[lib]\n",
            "[package]\n\"name\" = \"cw\"\n",
            "[package]\ndescription = \"\"\"\nname = \"not\"\n\"\"\"\nname = \"cw\"\n",
            "[package]\nname = \"c\\u0077\"\n",
            "[package]\nname = \"\\U00000063w\"\n",
            "[package]\n\"n\\u0061me\" = \"cw\"\n",
            "[package]\n'name' = \"cw\"\n",
            "[\"pack\\u0061ge\"]\nname = \"cw\"\n",
            "package.\"name\" = \"cw\"\n",
            "[package]\n\"a=b\" = 1\nname = \"cw\"\n",
            "x = [\"\"\"\n[package]\nname = \"not\"\n\"\"\"]\n[package]\nname = \"cw\"\n",
            "x = [ 1, '''\n[package]\nname = \"not\"\n''' ]\n[package]\nname = \"cw\"\n",
            "x = [\n  \"a\",\n  [\"package\"],\n]\n[package]\nname = \"cw\"\n",
            "a = '''\nname = \"\"\"\n'''\n[package]\nname = \"cw\"\n",
            "[package]\nd = \"\"\"a \\\"\"\" open\nname = \"not\"\n\"\"\"\nname = \"cw\"\n",
            "[package]\nd = \"\"\"x\"\"\"\"\"\nname = \"cw\"\n",
        ] {
            assert_eq!(package_string(toml, "name"), Ok(Some("cw".into())), "{}", toml);
        }
    }

    // spec: installer/SPEC.md §init — an escape TOML refuses, a non-scalar code point, a short `\u`
    // and a multi-line string are no one-line name, so each is an error
    #[test]
    fn a_name_that_does_not_decode_is_an_error() {
        for toml in [
            "[package]\nname = \"c\\u00\"\n",
            "[package]\nname = \"\\uD800\"\n",
            "[package]\nname = \"\\q\"\n",
            "[package]\nname = \"\\U00110000\"\n",
            "[package]\nname = \"\"\"cw\"\"\"\n",
            "[package]\nname = \"cw\n",
            "[package]\nname = \"c\u{1}w\"\n",
            "[package]\nname = 'c\u{1}w'\n",
            "[package]\nname = \"c\u{7f}w\"\n",
            "[package]\nname = 'c\u{0}w'\n",
        ] {
            assert!(package_string(toml, "name").is_err(), "{:?}", toml);
        }
        assert_eq!(package_string("[package]\nname = \"c\tw\"\n", "name"), Ok(Some("c\tw".into())));
        assert_eq!(package_string("[package]\nname = 'c\tw'\n", "name"), Ok(Some("c\tw".into())));
        assert_eq!(package_string("[package]\nname = \"c\\u0001w\"\n", "name"), Ok(Some("c\u{1}w".into())));
        assert_eq!(key_segments(" a . \"b.c\" . 'd' "), vec!["a", "b.c", "d"]);
    }

    // spec: installer/SPEC.md §init — another table's key, an array table and a commented line are
    // not the package's; a non-string value is an error, never a name
    #[test]
    fn only_the_package_table_answers() {
        for toml in [
            "[workspace]\nname = \"cw\"\n[package]\nnamespace = \"y\"\n",
            "[[package]]\nname = \"cw\"\n",
            "[package]\n# name = \"cw\"\n",
            "[package.metadata]\nname = \"cw\"\n",
            "[lib]\npackage.name = \"cw\"\n",
            "[lib]\nx = [\n  [\"package\"],\n]\nname = \"cw\"\n",
            "[lib]\nx = \"\"\"\n[package]\n\"\"\"\nname = \"cw\"\n",
        ] {
            assert_eq!(package_string(toml, "name"), Ok(None), "{}", toml);
        }
        assert!(package_string("[package]\nname = 3\n", "name").is_err());
    }
}
