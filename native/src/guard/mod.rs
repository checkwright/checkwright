// spec: guard-kit/SPEC.md §The shell guard — the crate's guard: the plain read, the list and the one grant,
// the allow-match model, and the `--guard-json` reads and renders.
pub mod confinement;
pub mod git;
pub mod grant;
pub mod host;
pub mod list;
pub mod plain;
pub mod prior_art;
pub mod untrusted;

use plain::{Call, Shell};

// spec: drift-kit/SPEC.md §Bundled KPIs — the kit-relative file whose presence *is* guard-kit being
// vendored, which is how `kpi-prompt-friction` witnesses the kit.
pub const WITNESS: &str = "templates/guard-config.knobs";

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Block(String),
    Allow(String),
    Pass,
}

// spec: guard-kit/SPEC.md §The generic ruleset — the list, then the one grant, with the notes beside them
pub fn judge(host: &host::Host, payload: &serde_json::Value, shell: Shell, cmd: &str) -> (Verdict, Vec<String>) {
    let call = Call::read(cmd, shell, &host.working_dir(), host::home().as_deref());
    let mut notes: Vec<String> = (shell == Shell::Bash).then(|| prior_art::note(host, &call)).flatten().into_iter().collect();
    let (refused, advice) = list::decide(&list::Ctx { host, call: &call, shell, payload });
    notes.extend(advice);
    let verdict = match refused {
        Some(m) => Verdict::Block(m),
        None if shell == Shell::Bash && grant::ro_pipeline(host, &call, cmd) => {
            Verdict::Allow("a read-only pipeline: every program in it is on GUARD_KIT_RO_BINS, and reads inside this checkout or a scratch directory alone [ro_pipeline]".into())
        }
        None => Verdict::Pass,
    };
    (verdict, notes)
}

// spec: guard-kit/SPEC.md §The shell guard — the settings-allow match core and its one compiled
// holder: a closing `:*`, or a closing ` *` that is the rule's only `*`, is the head alone or the
// head, a space, anything.
pub fn allow_match(s: &str, glob: &str) -> bool {
    let (body, tail) = match glob.strip_suffix(')').filter(|b| b.ends_with('*')) {
        Some(b) => (b, ")"),
        None => (glob, ""),
    };
    let head = if let Some(h) = body.strip_suffix(crate::hook::binding::PREFIX_IDIOM) {
        Some(h.replace(crate::hook::binding::PREFIX_IDIOM, "*"))
    } else {
        body.strip_suffix(" *")
            .filter(|h| !h.contains('*'))
            .map(String::from)
    };
    match head {
        Some(head) => {
            crate::walk::glob_match(&format!("{head}{tail}"), s)
                || crate::walk::glob_match(&format!("{head} *{tail}"), s)
        }
        None => crate::walk::glob_match(&glob.replace(crate::hook::binding::PREFIX_IDIOM, "*"), s),
    }
}

// spec: guard-kit/SPEC.md §The shell guard — `--guard-json`'s `field` and
// `field-or-empty` modes; `or_empty` is jq's `// empty`, which fires on false too.
pub fn json_field(payload: Option<&serde_json::Value>, path: &str, or_empty: bool) -> Option<String> {
    use serde_json::Value;
    let v = crate::json::Path::compile(path).ok()?.eval(payload?).ok()?;
    match v {
        Value::String(s) => Some(s),
        Value::Bool(false) if or_empty => None,
        Value::Bool(_) | Value::Number(_) => Some(v.to_string()),
        Value::Null | Value::Object(_) | Value::Array(_) => None,
    }
}

// spec: guard-kit/SPEC.md §The shell guard — the shell a payload's `tool_name` runs; `None` is a tool the
// guard has no reader for
pub fn shell_of(tool: &str) -> Option<Shell> {
    use crate::hook::binding::{TOOL_BASH, TOOL_MONITOR, TOOL_POWERSHELL};
    match tool {
        TOOL_BASH | TOOL_MONITOR => Some(Shell::Bash),
        TOOL_POWERSHELL => Some(Shell::PowerShell),
        _ => None,
    }
}

// spec: guard-kit/SPEC.md §The shell guard — the command the rules read: `tool_input.command`
// with its trailing newlines stripped, as the shell guard's command substitution stripped them; an
// absent or empty command is none.
pub fn command_of(payload: &serde_json::Value) -> Option<&str> {
    use crate::hook::binding::{COMMAND, TOOL_INPUT};
    let cmd = payload.get(TOOL_INPUT)?.get(COMMAND)?.as_str()?.trim_end_matches('\n');
    (!cmd.is_empty()).then_some(cmd)
}

// spec: guard-kit/SPEC.md §The shell guard — `guard_allow`'s envelope, in the binding's key order
pub fn allow_envelope(reason: &str) -> String {
    allow_envelope_with(reason, None)
}

// spec: guard-kit/SPEC.md §Consumer rules — an envelope carrying a consumer fault adds it as
// `additionalContext`, after every key the library printed.
pub fn allow_envelope_with(reason: &str, context: Option<&str>) -> String {
    crate::hook::binding::allow_envelope(reason, None, context)
}

// spec: guard-kit/SPEC.md §Consumer rules — the rewrite envelope a consumer's rule prints
pub fn rewrite_envelope(cmd: &str, reason: &str) -> String {
    crate::hook::binding::allow_envelope(reason, Some(cmd), None)
}

// spec: guard-kit/SPEC.md §Consumer rules — the one key of a consumer rule's note, guard-kit's own and
// read by no harness
pub const NOTE_KEY: &str = "guardKitNote";

pub fn note_object(msg: &str) -> String {
    serde_json::json!({ NOTE_KEY: msg }).to_string()
}

// spec: guard-kit/SPEC.md §Consumer rules — the plain read of a payload's command, none for a tool the
// guard has no reader for or a call with no command
fn payload_call(payload: Option<&serde_json::Value>) -> Option<(&str, Call)> {
    let p = payload?;
    let shell = shell_of(p.get(crate::hook::binding::TOOL_NAME)?.as_str()?)?;
    let cmd = command_of(p)?;
    let dir = p.get(crate::hook::binding::WORKING_DIR).and_then(serde_json::Value::as_str).unwrap_or("/");
    Some((cmd, Call::read(cmd, shell, dir, host::home().as_deref())))
}

// spec: guard-kit/SPEC.md §Consumer rules — `--guard-json view`: the command raw, dequoted or masked
pub fn json_view(payload: Option<&serde_json::Value>, view: &str) -> Option<String> {
    let (cmd, call) = payload_call(payload)?;
    Some(match view {
        "raw" => cmd.to_string(),
        "dequoted" => call.dequoted(),
        _ => call.masked(),
    })
}

// spec: guard-kit/SPEC.md §Consumer rules — `--guard-json words`: one line per segment, and nothing where
// any segment is unread
pub fn json_words(payload: Option<&serde_json::Value>) -> Option<Vec<String>> {
    let (_, call) = payload_call(payload).filter(|(_, c)| c.whole())?;
    let escaped = |w: &plain::Word| {
        let v = if w.shut() { &w.value } else { &w.raw };
        v.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
    };
    Some(call.segments.iter().map(|s| s.words.iter().map(escaped).collect::<Vec<_>>().join("\t")).collect())
}

const VIEWS: &[&str] = &["raw", "dequoted", "masked", "sq", "hdq", "sq hdq", "sq dq hd", "sq dq hdq"];

// spec: guard-kit/SPEC.md §Consumer rules — `--guard-json <mode> [<arg>…]`, the reads and renders a
// consumer rule command calls; every mode exits 0 but a usage error, which exits 2.
pub fn json_arm(args: &[String]) -> i32 {
    let usage = "  usage: checkwright-gates --guard-json field <path> | --guard-json field-or-empty <path> | --guard-json view <view> | --guard-json words | --guard-json allow-entries <settings-file> | --guard-json advise <msg> | --guard-json note <msg> | --guard-json allow <reason> | --guard-json rewrite <cmd> <reason>";
    let arg = |i: usize| args.get(i).map(String::as_str);
    let view = args.get(1..).unwrap_or(&[]).join(" ");
    let out = match (arg(0), arg(1), arg(2)) {
        (Some("view"), Some(_), _) if VIEWS.contains(&view.as_str()) => {
            json_view(crate::hook::read_payload().as_ref(), &view).map(|v| vec![v])
        }
        (Some("words"), None, None) => {
            let payload = crate::hook::read_payload();
            json_words(payload.as_ref())
        }
        (Some(m @ ("field" | "field-or-empty")), Some(path), None) => {
            let payload = crate::hook::read_payload();
            json_field(payload.as_ref(), path, m == "field-or-empty").map(|v| vec![v])
        }
        (Some("allow-entries"), Some(file), None) => match crate::emit::compare_settings_allow::read_allow(file) {
            crate::emit::compare_settings_allow::AllowRead::Entries(e) => Some(e),
            _ => None,
        },
        (Some("advise"), Some(msg), None) => Some(vec![crate::hook::advise_envelope(msg)]),
        (Some("note"), Some(msg), None) => Some(vec![note_object(msg)]),
        (Some("allow"), Some(reason), None) => Some(vec![allow_envelope(reason)]),
        (Some("rewrite"), Some(cmd), Some(reason)) if args.len() == 3 => {
            Some(vec![rewrite_envelope(cmd, reason)])
        }
        _ => {
            eprintln!("checkwright-gates: --guard-json needs a mode and exactly its operands — nothing could be read or rendered; treating as failure (not clean)");
            eprintln!("{}", usage);
            return crate::exit::USAGE;
        }
    };
    for line in out.unwrap_or_default() {
        println!("{}", line);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §The shell guard — the field read's rendering per JSON type,
    // and the one place `field-or-empty` differs from `field`
    #[test]
    fn a_field_renders_each_json_type_as_the_library_reads_it() {
        let doc: serde_json::Value = serde_json::from_str(
            r#"{"tool_input":{"command":"a\r\nb","n":4.5,"t":true,"f":false,"z":null,"o":{"k":1},"a":[1]},"arr":["x"]}"#,
        )
        .expect("the fixture must parse");
        let f = |p: &str, e: bool| json_field(Some(&doc), p, e);
        assert_eq!(f(".tool_input.command", false).as_deref(), Some("a\r\nb"), "a CR is read verbatim");
        assert_eq!(f(".tool_input.n", false).as_deref(), Some("4.5"));
        assert_eq!(f(".tool_input.t", true).as_deref(), Some("true"));
        assert_eq!(f(".tool_input.f", false).as_deref(), Some("false"));
        assert_eq!(f(".tool_input.f", true), None, "// empty fires on false");
        assert_eq!(f(".tool_input.z", false), None);
        assert_eq!(f(".tool_input.o", false), None);
        assert_eq!(f(".tool_input.a", false), None);
        assert_eq!(f(".tool_input.missing", false), None);
        assert_eq!(f(".arr[0]", false).as_deref(), Some("x"));
        assert_eq!(f(".tool_input[\"command\"]", true).as_deref(), Some("a\r\nb"));
        assert_eq!(f(".tool_input.command | length", false), None, "a filter reads as absent");
        assert_eq!(f(".tool_input.command.deeper", false), None, "a type error reads as absent");
        assert_eq!(json_field(None, ".tool_input.command", true), None);
    }

    // spec: guard-kit/SPEC.md §The shell guard — the envelopes parse, carry every
    // interpolated value back unchanged, and keep the key order the library printed
    #[test]
    fn every_envelope_serializes_its_values_and_keeps_its_key_order() {
        let hostile = "a \"quoted\" \\ back\nslash\ttab \u{1}";
        let allow = allow_envelope(hostile);
        let v: serde_json::Value = serde_json::from_str(&allow).expect("allow must parse");
        assert_eq!(v["hookSpecificOutput"]["permissionDecisionReason"], hostile);
        assert!(allow.starts_with(r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow","permissionDecisionReason":"#));
        let rw = rewrite_envelope(hostile, "why");
        let v: serde_json::Value = serde_json::from_str(&rw).expect("rewrite must parse");
        assert_eq!(v["hookSpecificOutput"]["updatedInput"]["command"], hostile);
        assert!(rw.ends_with(r#""permissionDecisionReason":"why","updatedInput":{"command":"a \"quoted\" \\ back\nslash\ttab \u0001"}}}"#));
        let adv = crate::hook::advise_envelope(hostile);
        let v: serde_json::Value = serde_json::from_str(&adv).expect("advise must parse");
        assert_eq!(v["hookSpecificOutput"]["additionalContext"], hostile);
        let note = note_object(hostile);
        let v: serde_json::Value = serde_json::from_str(&note).expect("note must parse");
        assert_eq!(v[NOTE_KEY], hostile);
        assert_eq!(v.as_object().map(serde_json::Map::len), Some(1), "a note is its one key");
        assert!(!allow.contains('\n') && !rw.contains('\n') && !adv.contains('\n') && !note.contains('\n'));
    }

    // spec: guard-kit/SPEC.md §Consumer rules — a view and the words of one payload, and nothing for a tool
    // the guard has no reader for or a command there is not
    #[test]
    fn a_payload_s_command_is_viewed_and_split_or_answers_nothing() {
        let doc = |tool: &str, cmd: &str| serde_json::json!({"tool_name": tool, "tool_input": {"command": cmd}});
        let view = |tool: &str, cmd: &str, v: &str| json_view(Some(&doc(tool, cmd)), v);
        assert_eq!(view("Bash", "git commit -m \"x\"\n\n", "sq dq hd").as_deref(), Some("git commit -m DQ"));
        assert_eq!(view("Bash", "git commit -m \"x\"", "raw").as_deref(), Some("git commit -m \"x\""));
        assert_eq!(view("Monitor", "echo \"x\"", "dequoted").as_deref(), Some("echo x"));
        assert_eq!((view("Read", "ls", "raw"), view("Bash", "\n", "raw"), json_view(None, "raw")), (None, None, None));
        let words = |tool: &str, cmd: &str| json_words(Some(&doc(tool, cmd)));
        let some = |l: &[&str]| Some(l.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(words("Bash", "git 'clean' \\-fd; echo 'a\tb\\c'"), some(&["git\tclean\t-fd", "echo\ta\\tb\\\\c"]));
        assert_eq!(words("Bash", "echo $'a\\nb' \"$X\""), some(&["echo\ta\\nb\t\"$X\""]));
        assert_eq!(words("Bash", "git commit -F - <<'MSG'\nx y\nMSG"), some(&["git\tcommit\t-F\t-"]));
        assert_eq!(words("PowerShell", "git `clean -X"), some(&["git\tclean\t-X"]));
        assert_eq!((words("Bash", "ls; f() { y; }"), words("Read", "ls"), json_words(None)), (None, None, None));
    }

    // spec: guard-kit/SPEC.md §Consumer rules — a fault rides after every key the library printed
    #[test]
    fn a_fault_context_is_the_envelope_s_last_key() {
        let a = allow_envelope_with("why", Some("fault"));
        assert!(a.starts_with(&allow_envelope("why")[..allow_envelope("why").len() - 2]));
        assert!(a.ends_with(r#","additionalContext":"fault"}}"#));
        assert_eq!(allow_envelope_with("why", None), allow_envelope("why"));
    }

    // spec: guard-kit/SPEC.md §Consumer rules — a usage error exits 2
    #[test]
    fn a_malformed_invocation_is_the_one_exit_2() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(json_arm(&s(&[])), 2);
        assert_eq!(json_arm(&s(&["nope", "x"])), 2);
        assert_eq!(json_arm(&s(&["rewrite", "only-one"])), 2);
        assert_eq!(json_arm(&s(&["allow", "a", "b"])), 2);
        assert_eq!(json_arm(&s(&["view"])), 2);
        assert_eq!(json_arm(&s(&["view", "body"])), 2);
        assert_eq!(json_arm(&s(&["view", "dq"])), 2);
        assert_eq!(json_arm(&s(&["view", "sq", "dq"])), 2);
        assert_eq!(json_arm(&s(&["words", "sq"])), 2);
        assert_eq!(json_arm(&s(&["calls", "x"])), 2);
        assert_eq!(json_arm(&s(&["allow-entries", "/no/such/settings.json"])), 0);
    }

    // spec: guard-kit/SPEC.md §The shell guard — a closing `:*` grants the head alone or the
    // head and a space, never a glued continuation, in both the inner and the wrapped rule form
    #[test]
    fn a_closing_colon_star_is_bounded_by_a_space_or_the_end() {
        for s in ["touch f", "touch f g"] {
            assert!(allow_match(s, "touch f:*"), "{s}");
        }
        for s in ["touch fg", "touch f-g", "touch f.g"] {
            assert!(!allow_match(s, "touch f:*"), "{s}");
        }
        assert!(!allow_match("python3 -c x", "python3 -:*"));
        assert!(allow_match("Bash(git status)", "Bash(git status:*)"));
        assert!(allow_match("Bash(git status --short)", "Bash(git status:*)"));
        assert!(!allow_match("Bash(git statusx)", "Bash(git status:*)"));
        assert!(allow_match("touch fg", "touch f*"));
    }

    // spec: guard-kit/SPEC.md §The shell guard — a closing ` *` that is the rule's only `*`
    // grants the bare head too; beside another `*` it does not
    #[test]
    fn a_sole_trailing_space_star_also_grants_the_bare_head() {
        assert!(allow_match("git status", "git status *"));
        assert!(allow_match("Bash(git status)", "Bash(git status *)"));
        assert!(allow_match("touch f", "touch f *"));
        assert!(!allow_match("touch fg", "touch f *"));
        assert!(!allow_match("git -C . status", "git -C * status *"));
        assert!(allow_match("git -C . status --short", "git -C * status *"));
    }
}
