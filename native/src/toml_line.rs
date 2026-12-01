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
pub fn key_segments(key: &str) -> Vec<String> {
    key.split('.').map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string()).collect()
}

pub fn header(line: &str) -> Option<(String, bool)> {
    let (inner, array) = match line.strip_prefix("[[") {
        Some(rest) => (rest.split("]]").next()?, true),
        None => (line.strip_prefix('[')?.split(']').next()?, false),
    };
    Some((key_segments(inner).join("."), array))
}

// spec: installer/SPEC.md §init — one `[package]` key read as TOML reads it, under a spaced or
// commented header or as a root `package.<key>`, skipping multi-line string bodies; `Err` is a key
// present in a form other than a one-line string
pub fn package_string(text: &str, key: &str) -> Result<Option<String>, String> {
    let mut in_package = false;
    let mut root = true;
    let mut closer: Option<&str> = None;
    for raw in text.lines() {
        let line = raw.trim();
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
            if let Some((name, array)) = header(line) {
                root = false;
                in_package = !array && name == "package";
            }
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let (k, value) = (&line[..eq], &line[eq + 1..]);
        let v = value.trim_start();
        for opener in ["\"\"\"", "'''"] {
            if let Some(rest) = v.strip_prefix(opener) {
                if !rest.contains(opener) {
                    closer = Some(opener);
                }
            }
        }
        let segs = key_segments(k);
        let hit = (in_package && segs.len() == 1 && segs[0] == key)
            || (root && segs.len() == 2 && segs[0] == "package" && segs[1] == key);
        if hit {
            return match one_line_value(value) {
                Some(Value::Text(t)) => Ok(Some(t)),
                _ => Err(format!("the [package] {} value {} is not a one-line string", key, value.trim())),
            };
        }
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
        ] {
            assert_eq!(package_string(toml, "name"), Ok(Some("cw".into())), "{}", toml);
        }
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
        ] {
            assert_eq!(package_string(toml, "name"), Ok(None), "{}", toml);
        }
        assert!(package_string("[package]\nname = 3\n", "name").is_err());
    }
}
