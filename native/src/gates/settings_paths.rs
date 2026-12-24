// spec: context-kit/SPEC.md §check-settings-paths — every path the committed settings file tells
// the harness to run resolves in the working tree, and every `--hook` operand is a member
use crate::exit;
use crate::hook::binding::PROJECT_DIR_VAR;
use crate::hook::{self, Registration};
use crate::walk;
use serde_json::Value;

// spec: context-kit/SPEC.md §check-settings-paths — the kit-owned allow-array read, string-typed
// entries only; hand-compiled rather than routed through a path expression
fn allow_entries(doc: &Value) -> Vec<String> {
    hook::binding::allow_array(doc)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

// spec: context-kit/SPEC.md §check-settings-paths — the shell splits with `read -ra` and no
// pathname expansion, so the grant is never globbed against the tree; splitting on ASCII
// whitespace is that property in a language which has no expansion to suppress
fn tokens(inner: &str) -> Vec<&str> {
    inner.split_ascii_whitespace().collect()
}

fn command_token<'a>(tok: &[&'a str]) -> Option<&'a str> {
    hook::command_index(tok).map(|i| tok[i])
}

// spec: context-kit/SPEC.md §check-settings-paths — the extraction predicate's one holder, which
// guard-kit's compare-settings-allow calls for the local overlay and the user-level file
pub fn literal_script_path(entry: &str) -> Option<&str> {
    let inner = hook::binding::shell_rule_inner(entry)?;
    // spec: context-kit/SPEC.md §check-settings-paths — a `*` in the command token makes it a
    // pattern, intentionally polymorphic over files that need not exist today; the `*` twin of a
    // literal grant, a separate token or the closing prefix idiom, stays in scope
    let inner = inner.strip_suffix(hook::binding::PREFIX_IDIOM).unwrap_or(inner);
    let cand = command_token(&tokens(inner))?;
    (cand.ends_with(".sh") && !cand.contains('*')).then_some(cand)
}

#[derive(Debug, PartialEq)]
enum HookPath {
    Literal(String),
    Unresolved,
    Elsewhere,
    NoPath,
}

// spec: context-kit/SPEC.md §check-settings-paths — a hook's candidate: the binary's placeholder
// left unresolved, a root outside the tree (absolute, or any `$` but the project root's), or a path
// carrying a `/` whatever its extension, the leading project-root placeholder stripped
fn hook_path(cand: &str) -> HookPath {
    if cand.contains(hook::BIN_PLACEHOLDER) {
        return HookPath::Unresolved;
    }
    let bare = cand.trim_matches(|c| c == '"' || c == '\'');
    if walk::path_root(bare).is_some() {
        return HookPath::Elsewhere;
    }
    if !cand.contains('/') {
        return HookPath::NoPath;
    }
    let rest = strip_project_root(cand).unwrap_or_else(|| cand.to_string());
    if rest.contains('$') {
        return HookPath::Elsewhere;
    }
    HookPath::Literal(rest)
}

// spec: context-kit/SPEC.md §check-settings-paths — a candidate resolves as a file, or, its file
// name carrying no extension, as the file with the host's executable suffix
fn resolves(root: &str, p: &str, exe_suffix: &str) -> bool {
    let path = format!("{}/{}", root, p);
    if std::path::Path::new(&path).is_file() {
        return true;
    }
    !exe_suffix.is_empty()
        && std::path::Path::new(p).extension().is_none()
        && std::path::Path::new(&format!("{}{}", path, exe_suffix)).is_file()
}

fn strip_project_root(cand: &str) -> Option<String> {
    let (quote, body) = match cand.chars().next() {
        Some(q @ ('"' | '\'')) => (Some(q), &cand[1..]),
        _ => (None, cand),
    };
    let after = body
        .strip_prefix(format!("${{{}}}", PROJECT_DIR_VAR).as_str())
        .or_else(|| body.strip_prefix(format!("${}", PROJECT_DIR_VAR).as_str()))?;
    let (after, quote) = match quote {
        Some(q) if after.starts_with(q) => (&after[1..], None),
        other => (after, other),
    };
    let rest = after.strip_prefix('/')?;
    let rest = match quote {
        Some(q) => rest.strip_suffix(q)?,
        None => rest,
    };
    Some(rest.to_string())
}

struct HookEntry<'a> {
    at: String,
    shown: String,
    tokens: Vec<&'a str>,
}

// spec: context-kit/SPEC.md §check-settings-paths — every `type: command` hook under `hooks`,
// whatever its event; events iterate sorted, groups and hooks in registration order
fn hook_entries(doc: &Value) -> Vec<HookEntry<'_>> {
    let mut out = Vec::new();
    let Some(events) = doc.get("hooks").and_then(Value::as_object) else {
        return out;
    };
    for (event, groups) in events {
        for (i, g) in groups.as_array().into_iter().flatten().enumerate() {
            let hooks = g.get("hooks").and_then(Value::as_array);
            for (j, h) in hooks.into_iter().flatten().enumerate() {
                if h.get("type").and_then(Value::as_str) != Some("command") {
                    continue;
                }
                let tokens = hook::command_tokens(h);
                let shown = match h.get(hook::binding::WIRING_ARGS) {
                    Some(_) => tokens.join(" "),
                    None => h.get(hook::binding::COMMAND).and_then(Value::as_str).unwrap_or("").to_string(),
                };
                out.push(HookEntry {
                    at: format!("hooks.{}[{}].hooks[{}]", event, i, j),
                    shown,
                    tokens,
                });
            }
        }
    }
    out
}

pub fn run(args: &[String]) -> i32 {
    let mut fixture: Option<String> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--fixture" => {
                fixture = args.get(i + 1).cloned();
                if fixture.is_none() {
                    eprintln!("check-settings-paths: --fixture needs a directory");
                    return exit::USAGE;
                }
                i += 2;
            }
            a => {
                eprintln!("check-settings-paths: unexpected argument: {}", a);
                return exit::USAGE;
            }
        }
    }

    let (settings_file, root) = match &fixture {
        Some(d) => {
            if !std::path::Path::new(d).is_dir() {
                eprintln!("check-settings-paths: fixture dir not found: {}", d);
                return exit::REFUSED;
            }
            (format!("{}/settings.json", d), d.clone())
        }
        None => {
            let sf = match walk::knob_scalar("CONTEXT_KIT_SETTINGS_FILE") {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("check-settings-paths: {}", e);
                    return exit::REFUSED;
                }
            };
            (sf, ".".to_string())
        }
    };

    // spec: context-kit/SPEC.md §check-settings-paths — the settings file is the sole subject and
    // the sibling gate reads it on the same terms, so an absent or unparseable one is fail-closed
    // here too, never a clean skip
    let text = match exit::read_configured(&settings_file, "settings file (CONTEXT_KIT_SETTINGS_FILE)") {
        Ok(t) => t,
        Err(e) => {
            eprintln!("check-settings-paths: {}", e);
            return e.status();
        }
    };
    let doc: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => {
            eprintln!("check-settings-paths: {} is not valid JSON", settings_file);
            return exit::INPUT;
        }
    };

    let mut dead: Vec<String> = Vec::new();
    let mut checked = 0usize;
    for entry in allow_entries(&doc) {
        let Some(cand) = literal_script_path(&entry) else {
            continue;
        };
        checked += 1;
        if !std::path::Path::new(&format!("{}/{}", root, cand)).is_file() {
            dead.push(format!("{} — no such file: {}", entry, cand));
        }
    }

    let (mut hooks_checked, mut hooks_skipped, mut bad_member, mut unresolved, mut malformed, mut relative) =
        (0usize, 0usize, false, false, false, false);
    let mut relative_project = false;
    for h in hook_entries(&doc) {
        if let Some(cand) = command_token(&h.tokens) {
            match hook_path(cand) {
                HookPath::Literal(p) => {
                    hooks_checked += 1;
                    if !resolves(&root, &p, std::env::consts::EXE_SUFFIX) {
                        dead.push(format!("{}: {} — no such file: {}", h.at, h.shown, p));
                    }
                }
                HookPath::Unresolved => {
                    hooks_checked += 1;
                    unresolved = true;
                    dead.push(format!(
                        "{}: {} — unresolved placeholder: {}",
                        h.at,
                        h.shown,
                        hook::BIN_PLACEHOLDER
                    ));
                }
                HookPath::Elsewhere => hooks_skipped += 1,
                HookPath::NoPath => {}
            }
        }
        match hook::registration(&h.tokens) {
            Registration::Member { name, .. } | Registration::Malformed { name, .. }
                if !hook::members().contains(&name) =>
            {
                bad_member = true;
                dead.push(format!("{}: {} — no such hook member: {}", h.at, h.shown, name));
            }
            Registration::Malformed { token, .. } => {
                malformed = true;
                dead.push(format!("{}: {} — hook registration outside the --hook grammar: {}", h.at, h.shown, token));
            }
            Registration::Member { knobs: Some(k), .. } if crate::walk::path_root(k).is_none() => {
                relative = true;
                dead.push(format!("{}: {} — --knobs names a relative path: {}", h.at, h.shown, k));
            }
            Registration::Member { project: Some(p), .. } if crate::walk::path_root(p).is_none() => {
                relative_project = true;
                dead.push(format!("{}: {} — --project names a relative path: {}", h.at, h.shown, p));
            }
            Registration::NoOperand => {
                bad_member = true;
                dead.push(format!("{}: {} — --hook names no member", h.at, h.shown));
            }
            _ => {}
        }
    }

    if !dead.is_empty() {
        println!(
            "check-settings-paths: {} names a path or hook member that does not resolve:",
            settings_file
        );
        for d in &dead {
            println!("  {}", d);
        }
        println!("  help: repoint each entry at the path that replaced it, or drop the entry if the");
        println!("        grant is spent — a port that replaces checks/<gate>.sh with <gate>.gate");
        println!("        strands both the bare form and its '*' twin; swap a hook's registration");
        println!("        before deleting the script it runs, or its guard fails open silently.");
        if unresolved {
            let Some(door) =
                super::door_or_report("check-settings-paths", "--emit knob-values GATE_SDK_NATIVE_BIN")
            else {
                return exit::REFUSED;
            };
            println!(
                "  help: a hook merged from a kit template skipped its placeholder step — replace {}",
                hook::BIN_PLACEHOLDER
            );
            println!("        with the GATE_SDK_NATIVE_BIN value, less any executable suffix; left as it is");
            println!("        the hook starts no program and its guard is off. The value: {}", door);
        }
        if bad_member {
            println!("  help: this binary carries: {}", hook::members().join(", "));
        }
        if malformed {
            println!("  help: the grammar: {}", hook::GRAMMAR);
        }
        if relative {
            println!("  help: write --knobs <absolute file>; the arm reads no repository to resolve a relative one against");
        }
        if relative_project {
            println!("  help: write --project <absolute dir>; the arm refuses a relative designation on every firing");
        }
        return 1;
    }

    println!(
        "SETTINGS-PATHS: clean ({} literal .sh grant(s) and {} hook path(s) in {} resolve; {} hook(s) skipped for a `$` root or an absolute path)",
        checked, hooks_checked, settings_file, hooks_skipped
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: context-kit/SPEC.md §check-settings-paths — the command token walk, which is what a
    // vacuously-matching predicate would silently skip; the checked count is what the fixture
    // pair pins and this is its unit-level twin
    #[test]
    fn the_command_token_skips_an_env_prefix_and_an_interpreter_word() {
        assert_eq!(command_token(&tokens("bash scripts/x.sh")), Some("scripts/x.sh"));
        assert_eq!(command_token(&tokens("scripts/x.sh --flag")), Some("scripts/x.sh"));
        assert_eq!(
            command_token(&tokens("env FOO=1 BAR=2 bash scripts/x.sh")),
            Some("scripts/x.sh")
        );
        assert_eq!(command_token(&tokens("env FOO=1 scripts/x.sh")), Some("scripts/x.sh"));
        assert_eq!(command_token(&tokens("A=/x /bin/sh -c true")), Some("/bin/sh"));
        assert_eq!(command_token(&tokens("A=1 B=2 bash scripts/x.sh")), Some("scripts/x.sh"));
        assert_eq!(command_token(&tokens("scripts/a=b.sh")), Some("scripts/a=b.sh"));
        assert_eq!(command_token(&tokens("sh scripts/x.sh")), Some("scripts/x.sh"));
        assert_eq!(command_token(&tokens("git status")), Some("git"));
        assert_eq!(command_token(&tokens("")), None);
    }

    #[test]
    fn the_literal_script_path_is_scoped_to_a_literal_sh_command_token() {
        assert_eq!(literal_script_path("Read(scripts/x.sh)"), None);
        assert_eq!(literal_script_path("Bash(git status)"), None);
        assert_eq!(literal_script_path("Bash(bash scripts/*.sh)"), None);
        assert_eq!(literal_script_path("Bash(bash scripts/x.sh)"), Some("scripts/x.sh"));
        assert_eq!(
            literal_script_path("Bash(env FOO=1 bash scripts/x.sh)"),
            Some("scripts/x.sh")
        );
        assert_eq!(literal_script_path("Bash(scripts/x.sh --flag)"), Some("scripts/x.sh"));
        for literal in ["Bash(bash scripts/x.sh *)", "Bash(bash scripts/x.sh:*)", "Bash(scripts/x.sh --flag:*)"] {
            assert_eq!(literal_script_path(literal), Some("scripts/x.sh"), "{}", literal);
        }
        for pattern in ["Bash(bash scripts/*.sh:*)", "Bash(bash scripts/x.sh*)", "Bash(bash scripts/x.sh:* y)", "Bash(git:*)"] {
            assert_eq!(literal_script_path(pattern), None, "{}", pattern);
        }
    }

    // spec: gate-sdk/SPEC.md §Output contract — a link loop is a file left unreached, so input; a
    // dangling link names nothing, so a refusal
    #[cfg(unix)]
    #[test]
    fn a_lookup_that_fails_other_than_as_absent_is_input() {
        let _knobs = crate::knobenv::lock();
        for (target, status) in [("settings.json", exit::INPUT), ("gone.json", exit::REFUSED)] {
            let dir = crate::scratch::temp(format!("cw-paths-link-{}-{}", status, std::process::id()));
            std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
            std::os::unix::fs::symlink(target, dir.join("settings.json")).expect("cannot link the fixture");
            assert_eq!(run(&["--fixture".to_string(), dir.display().to_string()]), status, "{}", target);
            std::fs::remove_dir_all(&dir).ok();
        }
    }

    #[test]
    fn a_hook_path_strips_only_the_project_root_placeholder() {
        let lit = |s: &str| HookPath::Literal(s.to_string());
        assert_eq!(hook_path("scripts/x.sh"), lit("scripts/x.sh"));
        assert_eq!(hook_path("scripts/x.py"), lit("scripts/x.py"));
        assert_eq!(hook_path("${CLAUDE_PROJECT_DIR}/scripts/x.sh"), lit("scripts/x.sh"));
        assert_eq!(hook_path("$CLAUDE_PROJECT_DIR/scripts/x.sh"), lit("scripts/x.sh"));
        assert_eq!(hook_path("\"$CLAUDE_PROJECT_DIR\"/scripts/x.sh"), lit("scripts/x.sh"));
        assert_eq!(hook_path("\"${CLAUDE_PROJECT_DIR}/scripts/x.sh\""), lit("scripts/x.sh"));
        assert_eq!(hook_path("${CLAUDE_PLUGIN_ROOT}/x.sh"), HookPath::Elsewhere);
        assert_eq!(hook_path("$CLAUDE_PROJECT_DIRX/x.sh"), HookPath::Elsewhere);
        assert_eq!(hook_path("node"), HookPath::NoPath);
    }

    // spec: context-kit/SPEC.md §check-settings-paths — an absolute candidate names a root outside
    // the tree in either dialect, and the binary's placeholder is unresolved wherever it sits
    #[test]
    fn an_absolute_candidate_is_elsewhere_and_the_binary_placeholder_is_unresolved() {
        assert_eq!(hook_path("/opt/tools/checkwright-gates"), HookPath::Elsewhere);
        assert_eq!(hook_path("\"/opt/tools/checkwright-gates\""), HookPath::Elsewhere);
        assert_eq!(hook_path("C:\\tools\\checkwright-gates.exe"), HookPath::Elsewhere);
        assert_eq!(hook_path("C:/tools/checkwright-gates"), HookPath::Elsewhere);
        let placeholder = hook::BIN_PLACEHOLDER;
        assert_eq!(
            hook_path(&format!("${{CLAUDE_PROJECT_DIR}}/{}", placeholder)),
            HookPath::Unresolved
        );
        assert_eq!(hook_path(placeholder), HookPath::Unresolved);
        assert_eq!(
            hook_path("${CLAUDE_PROJECT_DIR}/native/target/release/checkwright-gates"),
            HookPath::Literal("native/target/release/checkwright-gates".to_string())
        );
    }

    // spec: context-kit/SPEC.md §check-settings-paths — a suffix-less candidate resolves against
    // the file carrying the host's executable suffix, and a candidate with an extension does not
    #[test]
    fn a_suffixless_candidate_resolves_against_the_suffixed_file() {
        let dir = crate::scratch::temp(format!("settings-paths-suffix.{}", std::process::id()));
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin").join("gates.exe"), "").unwrap();
        std::fs::write(dir.join("bin").join("plain"), "").unwrap();
        let root = dir.display().to_string();
        assert!(resolves(&root, "bin/gates", ".exe"));
        assert!(!resolves(&root, "bin/gates", ""));
        assert!(resolves(&root, "bin/plain", ""));
        assert!(resolves(&root, "bin/plain", ".exe"));
        assert!(!resolves(&root, "bin/gates.sh", ".exe"));
        assert!(!resolves(&root, "bin/absent", ".exe"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_hook_event_is_read_with_its_location() {
        let doc: Value = serde_json::from_str(
            r#"{"hooks":{"Stop":[{"hooks":[{"type":"prompt","prompt":"x"},{"type":"command","command":"bash a/b.sh"}]}],
               "PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"node","args":["c/d.js","--x"]}]}]}}"#,
        )
        .unwrap();
        let got: Vec<(String, String)> =
            hook_entries(&doc).into_iter().map(|h| (h.at, h.shown)).collect();
        assert_eq!(
            got,
            vec![
                ("hooks.PreToolUse[0].hooks[0]".to_string(), "node c/d.js --x".to_string()),
                ("hooks.Stop[0].hooks[1]".to_string(), "bash a/b.sh".to_string()),
            ]
        );
    }

    #[test]
    fn only_string_typed_allow_entries_are_read() {
        let doc: Value = serde_json::from_str(
            r#"{"permissions":{"allow":["Bash(bash a.sh)", 7, {"x":1}, "Bash(bash b.sh)"]}}"#,
        )
        .unwrap();
        assert_eq!(
            allow_entries(&doc),
            vec!["Bash(bash a.sh)".to_string(), "Bash(bash b.sh)".to_string()]
        );
        let none: Value = serde_json::from_str("{}").unwrap();
        assert!(allow_entries(&none).is_empty());
    }
}
