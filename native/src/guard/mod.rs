// spec: guard-kit/SPEC.md §The shell guard — the crate's guard: the reader seam and its bash and
// PowerShell readers, the allow-match model, and the `--guard-json` reads and renders.
pub mod bash;
pub mod binary_count;
pub mod confinement;
pub mod engine;
pub mod host;
pub mod powershell;
pub mod prior_art;
pub mod reader;
mod rules;
mod shape;
pub mod text;
pub mod untrusted;

// spec: drift-kit/SPEC.md §Bundled KPIs — the kit-relative file whose presence *is* guard-kit being
// vendored, which is how `kpi-prompt-friction` witnesses the kit.
pub const WITNESS: &str = "templates/guard-config.knobs";

// spec: guard-kit/SPEC.md §check-guard-registration — the rule table as the binary carries it,
// the gate's in-process subject; the rules module stays private.
pub fn rule_table() -> &'static [engine::Rule] {
    rules::TABLE
}

// spec: guard-kit/SPEC.md §guard-primer — the primer rows as `(rule, refused, allowed)`
pub fn primer() -> &'static [(&'static str, &'static str, &'static str)] {
    rules::PRIMER
}

// spec: guard-kit/SPEC.md §scan-prompts — a redirect pair's target on the rules' own fd-word test:
// the file it writes, or `None` for an fd-dup.
pub fn file_target(pair: &str) -> Option<&str> {
    let t = rules::strip_redirect_op(pair);
    (!t.is_empty() && !t.starts_with('&')).then_some(t)
}

// spec: guard-kit/SPEC.md §compare-settings-allow — what a wildcard after a read-only tool lets in: the
// forms rule `ro_pipeline`'s lookup declares and what its discriminator reads, `find` excepted
pub fn write_forms(consumer: &[(String, String)], bin: &str) -> Option<String> {
    if bin == "find" {
        return None;
    }
    let declared = rules::ro_forms_declared(consumer, bin).map(text::words).unwrap_or_default();
    let built_in = match bin {
        "sed" | "awk" => Some("a program that writes or executes"),
        "xargs" => Some("the command it runs"),
        _ => None,
    };
    let forms: Vec<String> = declared
        .into_iter()
        .filter(|f| *f != "none")
        .map(|f| f.strip_prefix("pos:").map_or(f.to_string(), |n| format!("an output file as operand {n}")))
        .chain(built_in.map(String::from))
        .collect();
    (!forms.is_empty()).then(|| forms.join(", "))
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

// spec: guard-kit/SPEC.md §The shell guard — the reader a payload's `tool_name` selects, with the
// shell the rule table filters on; `None` is a tool no reader serves.
pub fn reader_for(tool: &str) -> Option<(&'static dyn reader::Reader, engine::Shell)> {
    match tool {
        crate::hook::binding::TOOL_BASH | crate::hook::binding::TOOL_MONITOR => Some((&bash::Bash, engine::Shell::Bash)),
        crate::hook::binding::TOOL_POWERSHELL => Some((&powershell::PowerShell, engine::Shell::PowerShell)),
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

// spec: guard-kit/SPEC.md §The shell guard — the rewrite envelope
pub fn rewrite_envelope(cmd: &str, reason: &str) -> String {
    rewrite_envelope_with(cmd, reason, None)
}

pub fn rewrite_envelope_with(cmd: &str, reason: &str, context: Option<&str>) -> String {
    crate::hook::binding::allow_envelope(reason, Some(cmd), context)
}

// spec: guard-kit/SPEC.md §Consumer rules — the one key of a consumer rule's note, guard-kit's own and
// read by no harness
pub const NOTE_KEY: &str = "guardKitNote";

pub fn note_object(msg: &str) -> String {
    serde_json::json!({ NOTE_KEY: msg }).to_string()
}


// spec: guard-kit/SPEC.md §Consumer rules — the preamble of the three `--guard-json` views: the tool
// name and the command, none for an absent payload or command or a command carrying a control byte.
fn payload_command(payload: Option<&serde_json::Value>) -> Option<(&str, &str)> {
    let p = payload?;
    let tool = p.get("tool_name")?.as_str()?;
    let cmd = command_of(p)?;
    reader::control_byte(cmd).is_none().then_some((tool, cmd))
}

// spec: guard-kit/SPEC.md §Consumer rules — `--guard-json view`: nothing for each case that section
// lists, or for a dequoted view the skeleton cannot be aligned with.
pub fn json_view(payload: Option<&serde_json::Value>, view: reader::View) -> Option<String> {
    let (tool, cmd) = payload_command(payload)?;
    let (reader, _) = reader_for(tool)?;
    let bare = reader::judged(reader, cmd).filter(|_| view != reader::View::Raw);
    reader.view(bare.as_deref().unwrap_or(cmd), view).map(|v| reader::unmark(&v))
}

// spec: guard-kit/SPEC.md §Consumer rules — `--guard-json words`: the word read's values over the
// command `view` reads, one line per segment; nothing wherever `view` prints nothing or the read
// answers nothing.
pub fn json_words(payload: Option<&serde_json::Value>) -> Option<Vec<String>> {
    let (tool, cmd) = payload_command(payload)?;
    let (reader, _) = reader_for(tool)?;
    let segs = reader.word_read(reader::judged(reader, cmd).as_deref().unwrap_or(cmd))?;
    let line = |ws: &[reader::Word]| {
        let vals: Vec<String> = ws.iter().map(|w| reader::unmark(&w.value).replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")).collect();
        vals.join("\t")
    };
    Some(segs.iter().map(|ws| line(ws)).collect())
}

// spec: guard-kit/SPEC.md §Consumer rules — `--guard-json calls`: the bash command's calls as one JSON
// object; nothing wherever there is no bash command to read, and `Err` where the word read refuses it.
pub fn json_calls(payload: Option<&serde_json::Value>) -> Result<Option<String>, String> {
    use serde_json::json;
    let Some((tool, cmd)) = payload_command(payload) else { return Ok(None) };
    if !matches!(reader_for(tool), Some((_, engine::Shell::Bash))) {
        return Ok(None);
    }
    let calls = bash::calls(cmd).ok_or_else(|| {
        "the word read answers nothing for this command (an unterminated quoted span among the cases), so no call was read".to_string()
    })?;
    let rendered: Vec<serde_json::Value> = calls
        .iter()
        .map(|c| {
            let words: Vec<serde_json::Value> = c
                .words
                .iter()
                .map(|w| {
                    let m = w.marks;
                    json!({"value": w.value, "marks": {"quoted": m.quoted, "escaped": m.escaped, "expanded": m.expanded, "brace_expanded": m.brace_expanded}})
                })
                .collect();
            let mut call = json!({"count": words.len(), "words": words, "heredoc": c.heredoc});
            if let Some(s) = &c.separator {
                call["separator"] = json!(s);
            }
            call
        })
        .collect();
    Ok(Some(json!({"schema": 1, "count": rendered.len(), "calls": rendered}).to_string()))
}

// spec: guard-kit/SPEC.md §Consumer rules — `--guard-json <mode> [<arg>…]`, the reads and renders a
// consumer rule command calls; every mode exits 0 but a usage error, which exits 2, and the `calls`
// refusal, which exits 3.
pub fn json_arm(args: &[String]) -> i32 {
    let usage = "  usage: checkwright-gates --guard-json field <path> | --guard-json field-or-empty <path> | --guard-json view <view> | --guard-json words | --guard-json calls | --guard-json allow-entries <settings-file> | --guard-json advise <msg> | --guard-json note <msg> | --guard-json allow <reason> | --guard-json rewrite <cmd> <reason>";
    let arg = |i: usize| args.get(i).map(String::as_str);
    // spec: guard-kit/SPEC.md §Consumer rules — a view is named by its declaration spelling, as one
    // operand or as its words; `body` names no view of a whole command, since it takes an index.
    let view = (arg(0) == Some("view"))
        .then(|| reader::View::from_spelling(&args[1..].join(" ")))
        .flatten()
        .filter(|v| *v != reader::View::Body);
    let out = match (arg(0), arg(1), arg(2)) {
        (Some("view"), Some(_), _) if view.is_some() => {
            let payload = crate::hook::read_payload();
            view.and_then(|v| json_view(payload.as_ref(), v)).map(|v| vec![v])
        }
        (Some("words"), None, None) => {
            let payload = crate::hook::read_payload();
            json_words(payload.as_ref())
        }
        (Some("calls"), None, None) => match json_calls(crate::hook::read_payload().as_ref()) {
            Ok(line) => line.map(|l| vec![l]),
            Err(why) => {
                eprintln!("checkwright-gates: --guard-json calls: {} — nothing could be read; treating as failure (not clean)", why);
                return crate::exit::INPUT;
            }
        },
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

    // spec: guard-kit/SPEC.md §Consumer rules — the view is the reader's, read off the command as the
    // member reads it, and nothing for a tool no reader serves or a command there is not
    #[test]
    fn a_view_is_read_through_the_tool_s_reader_or_not_at_all() {
        let doc = |s: &str| serde_json::from_str::<serde_json::Value>(s).expect("the fixture must parse");
        let bash = doc(r#"{"tool_name":"Bash","tool_input":{"command":"git commit -m \"x\"\n\n"}}"#);
        assert_eq!(json_view(Some(&bash), reader::View::SqDqHd).as_deref(), Some("git commit -m DQ"));
        assert_eq!(json_view(Some(&bash), reader::View::Raw).as_deref(), Some("git commit -m \"x\""));
        let read = doc(r#"{"tool_name":"Read","tool_input":{"command":"ls"}}"#);
        assert_eq!(json_view(Some(&read), reader::View::Raw), None);
        let monitor = doc(r#"{"tool_name":"Monitor","tool_input":{"command":"echo \"x\""}}"#);
        assert_eq!(json_view(Some(&monitor), reader::View::SqDqHd).as_deref(), Some("echo DQ"));
        let empty = doc(r#"{"tool_name":"Bash","tool_input":{"command":"\n"}}"#);
        assert_eq!(json_view(Some(&empty), reader::View::Raw), None);
        assert_eq!(json_view(None, reader::View::Raw), None);
        let forged = doc(r#"{"tool_name":"Bash","tool_input":{"command":"echo \u0001 'x'"}}"#);
        assert_eq!(json_view(Some(&forged), reader::View::Raw), None);
        assert_eq!(json_view(Some(&forged), reader::View::SqDqHd), None);
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `emitter_write`'s steer names a quoted tracked
    // target by its value and never a placeholder's letters
    #[test]
    fn an_emitter_write_steer_names_a_quoted_target_by_its_value() {
        let _knobs = crate::knobenv::lock();
        let host = host::Host::load(false).expect("the guard's knobs load");
        for cmd in ["echo x > \"README.md\"", "printf x >> 'README.md'", "cat >> \"README.md\" <<'EOF'\nx\nEOF"] {
            match engine::decide(&bash::Bash, engine::Shell::Bash, &host, &engine::Cmd::new(cmd), &mut Vec::new()) {
                Some(engine::Verdict::Block(m)) => {
                    assert!(m.contains("'README.md'"), "{}: {}", cmd, m);
                    assert!(!m.contains('\0') && !m.contains("'DQ'") && !m.contains("'SQ'"), "{}: {}", cmd, m);
                }
                v => panic!("{}: {:?}", cmd, v),
            }
        }
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `bounded_wait`'s arm (B0) grants a canonical launch
    // whose tree statement is empty and withholds its grant from the same launch stating none
    #[test]
    fn arm_b0_withholds_its_grant_from_the_none_statement() {
        let _knobs = crate::knobenv::lock();
        let mut host = host::Host::load(false).expect("the guard's knobs load");
        let dir = crate::scratch::temp(format!("b0-none-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch dir");
        let settings = crate::walk::child(&dir, "settings.json");
        std::fs::write(&settings, r#"{"permissions":{"allow":["Bash(git status:*)"]}}"#).expect("settings");
        host.settings = settings.to_string_lossy().into_owned();
        let home = host.scratch_homes().into_iter().next().expect("a scratch home");
        let launch = |tree: &str| {
            let c = format!("git status > {home}/k.log 2>&1 & echo \"pid=$! run=k\" > {home}/k.run; echo \"tree={tree}\" >> {home}/k.run; wait; rm -f {home}/k.run");
            engine::decide(&bash::Bash, engine::Shell::Bash, &host, &engine::Cmd::new(c), &mut Vec::new())
        };
        let granted = launch("");
        let withheld = launch("none");
        assert!(matches!(&granted, Some(engine::Verdict::Allow(r)) if r.starts_with("recorded launch")), "{:?}", granted);
        assert!(!matches!(&withheld, Some(engine::Verdict::Allow(_))), "{:?}", withheld);
    }

    // spec: guard-kit/SPEC.md §The rule roster — rule `shell_wrapper` blocks a wait loop behind a
    // stripped wrapper with the wait steer spelling the operand's loop, and keeps the generic steer
    // for a wrapped body that is no wait
    #[test]
    fn a_wrapped_wait_loop_takes_the_wait_steer_spelling_its_loop() {
        let _knobs = crate::knobenv::lock();
        let host = host::Host::load(false).expect("the guard's knobs load");
        let steer = |c: &str| match engine::decide(&bash::Bash, engine::Shell::Bash, &host, &engine::Cmd::new(c.to_string()), &mut Vec::new()) {
            Some(engine::Verdict::Block(m)) => m,
            other => panic!("{} decided {:?}", c, other),
        };
        let lp = "while kill -0 2147483646 2>/dev/null; do sleep 10; done";
        let limited = "while kill -0 2147483646 2>/dev/null && [[ SECONDS -lt <n> ]]; do sleep 10; done";
        for c in [
            format!("timeout 600 bash -c '{lp}'; date +%T"),
            format!("timeout 600 bash -c '{lp}; date +%T'"),
            format!("nice -n 5 bash -c '{lp}'"),
            format!("bash -c '{lp}'"),
        ] {
            let m = steer(&c);
            assert!(m.starts_with("don't wrap a wait loop in 'bash -c'"), "{}: {}", c, m);
            assert!(m.contains(&format!("wait: {limited}. Its time limit")), "{}: {}", c, m);
        }
        let m = steer("timeout 600 sh -c 'until [ -f .tmp/x ]; do sleep 10; done'");
        assert!(m.contains("'sh -c'") && m.contains("wait: until [ -f .tmp/x ] || [[ SECONDS -ge <n> ]]; do sleep 10; done."), "{}", m);
        let own = "until [ -f .tmp/x ] || [[ SECONDS -ge 90 ]]; do sleep 10; done";
        let m = steer(&format!("bash -c '{own}'"));
        assert!(m.contains(&format!("wait: {own}. Its")), "{}", m);
        for (own, spelled) in [
            ("until [ -f .tmp/x ] || [ SECONDS -ge 600 ]", "until [ -f .tmp/x ] || [[ SECONDS -ge 600 ]]"),
            ("while kill -0 2147483646 && [ SECONDS -lt 600 ]", "while kill -0 2147483646 && [[ SECONDS -lt 600 ]]"),
            ("until [[ SECONDS -ge 600 ]]", "until [[ SECONDS -ge 600 ]]"),
            ("until grep -q SECONDS .tmp/log", "until grep -q SECONDS .tmp/log || [[ SECONDS -ge <n> ]]"),
            ("until [ -f .tmp/x ] && [[ SECONDS -ge 600 ]]", "until [ -f .tmp/x ] && [[ SECONDS -ge 600 ]] || [[ SECONDS -ge <n> ]]"),
            ("until [ -f .tmp/x ] || [[ SECONDS -lt 600 ]]", "until [ -f .tmp/x ] || [[ SECONDS -lt 600 ]] || [[ SECONDS -ge <n> ]]"),
            ("until [[ SECONDS -ge 600 ]] && [ -f .tmp/x ]", "until [[ SECONDS -ge 600 ]] && [ -f .tmp/x ] || [[ SECONDS -ge <n> ]]"),
            ("while kill -0 2147483646 || [[ SECONDS -lt 600 ]]", "while kill -0 2147483646 || [[ SECONDS -lt 600 ]] && [[ SECONDS -lt <n> ]]"),
        ] {
            let m = steer(&format!("timeout 600 bash -c '{own}; do sleep 5; done'"));
            assert!(m.contains(&format!("wait: {spelled}; do sleep 5; done. Its")), "{}: {}", own, m);
            assert!(m.contains(crate::evidence::WAIT_RECORD), "{}: {}", own, m);
        }
        let m = steer("bash -c 'while kill -0 2147483646; do make; done'");
        assert!(m.starts_with("don't wrap a command in 'bash -c'"), "{}", m);
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — a corrective that teaches the done loop names the
    // record rule `wait_no_producer` asks a backgrounded file test for
    #[test]
    fn a_corrective_teaching_the_done_loop_names_the_record_it_needs() {
        let _knobs = crate::knobenv::lock();
        let host = host::Host::load(false).expect("the guard's knobs load");
        for c in ["sleep 30", "until pgrep -f 'make all'; do sleep 5; done"] {
            match engine::decide(&bash::Bash, engine::Shell::Bash, &host, &engine::Cmd::new(c.to_string()), &mut Vec::new()) {
                Some(engine::Verdict::Block(m)) => {
                    assert!(m.contains(crate::evidence::WAIT_LIMIT) && m.contains(crate::evidence::WAIT_RECORD), "{}: {}", c, m)
                }
                other => panic!("{} decided {:?}", c, other),
            }
        }
    }

    // spec: delegation-kit/SPEC.md §The delegation model — the wait loops the correctives teach are
    // forms rule `bounded_wait` grants, whatever fills their slots
    #[test]
    fn the_taught_wait_loops_are_granted() {
        let _knobs = crate::knobenv::lock();
        let host = host::Host::load(false).expect("the guard's knobs load");
        for done in ["[ -f .tmp/x ]", "grep -q DONE .tmp/x.log"] {
            for taught in [crate::evidence::WAIT_DONE, crate::evidence::WAIT_PID] {
                let c = taught.replace("<done>", done).replace("<pid>", "2147483646").replace("<n>", "600").replace("sleep N", "sleep 5");
                let decided = engine::decide(&bash::Bash, engine::Shell::Bash, &host, &engine::Cmd::new(c.clone()), &mut Vec::new());
                assert!(matches!(decided, Some(engine::Verdict::Allow(_))), "{} decided {:?}", c, decided);
            }
        }
    }

    // spec: guard-kit/SPEC.md §Consumer rules — the word read's values, one line per segment, a
    // backslash and a tab encoded, and nothing where the read answers nothing
    #[test]
    fn words_print_the_word_read_s_values_per_segment() {
        let words = |command: &str| {
            let p = serde_json::json!({"tool_name": "Bash", "tool_input": {"command": command}});
            json_words(Some(&p))
        };
        let one = |l: &str| Some(vec![l.to_string()]);
        assert_eq!(words("git 'clean' -fd\n"), one("git\tclean\t-fd"));
        assert_eq!(words("git \\clean -\"X\""), one("git\tclean\t-X"));
        assert_eq!(words("git cl'ea'n -X"), one("git\tclean\t-X"));
        assert_eq!(
            words("git commit -m x; echo --no-verify"),
            Some(vec!["git\tcommit\t-m\tx".to_string(), "echo\t--no-verify".to_string()])
        );
        assert_eq!(words("echo 'a\tb'"), one("echo\ta\\tb"));
        assert_eq!(words("echo 'a\\b'"), one("echo\ta\\\\b"));
        assert_eq!(words("echo $'a\\nb'"), one("echo\ta\\nb"));
        let ps = serde_json::json!({"tool_name": "PowerShell", "tool_input": {"command": "git `clean -X"}});
        assert_eq!(json_words(Some(&ps)), one("git\tclean\t-X"));
        assert_eq!(
            words("git commit -F - <<'MSG'\nx\nMSG"),
            Some(vec!["git\tcommit\t-F\t-\t<<'MSG'".to_string(), "HD".to_string(), "MSG".to_string()])
        );
        let read = serde_json::json!({"tool_name": "Read", "tool_input": {"command": "ls"}});
        assert_eq!(json_words(Some(&read)), None);
        assert_eq!(words("\n"), None);
        assert_eq!(words("echo \u{1} 'x'"), None);
        assert_eq!(json_words(None), None);
    }

    // spec: guard-kit/SPEC.md §The shell guard — every C0 byte but tab, line feed and carriage return
    // is refused, and the refusal names the first one
    #[test]
    fn a_control_byte_is_found_and_the_whitespace_controls_are_not() {
        assert_eq!(reader::control_byte("a\tb\r\nc"), None);
        assert_eq!(reader::control_byte("a\u{0}SQ"), Some(0));
        assert_eq!(reader::control_byte("a\u{1f}b\u{1}"), Some(0x1f));
        assert_eq!(reader::control_byte("a\u{7f}"), None);
        assert_eq!(reader::unmark(&format!("x {} y", reader::DQ_MARK)), "x DQ y");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — every view reads back from its own spelling
    #[test]
    fn a_view_spelling_round_trips() {
        for v in reader::View::ALL {
            assert_eq!(reader::View::from_spelling(v.spelling()), Some(v));
        }
        assert_eq!(reader::View::from_spelling("dq"), None);
        assert_eq!(reader::View::from_spelling("hd sq dq"), None);
    }

    // spec: guard-kit/SPEC.md §Consumer rules — a fault rides after every key the library printed
    #[test]
    fn a_fault_context_is_the_envelope_s_last_key() {
        let a = allow_envelope_with("why", Some("fault"));
        assert!(a.starts_with(&allow_envelope("why")[..allow_envelope("why").len() - 2]));
        assert!(a.ends_with(r#","additionalContext":"fault"}}"#));
        let r = rewrite_envelope_with("c", "why", Some("fault"));
        assert!(r.ends_with(r#""updatedInput":{"command":"c"},"additionalContext":"fault"}}"#));
        assert_eq!(allow_envelope_with("why", None), allow_envelope("why"));
    }

    // spec: guard-kit/SPEC.md §Consumer rules — `calls` prints one object with a schema, a count per
    // array, a separator where one ends the call, and four marks on every word; nothing where there is
    // no bash command, and a refusal where the word read answers nothing
    #[test]
    fn calls_print_one_object_or_nothing_or_refuse() {
        let calls = |tool: &str, command: &str| {
            let p = serde_json::json!({"tool_name": tool, "tool_input": {"command": command}});
            json_calls(Some(&p))
        };
        let line = calls("Bash", "git -C x status && echo \"$y\"\n").expect("read").expect("a line");
        assert!(!line.contains('\n'));
        let v: serde_json::Value = serde_json::from_str(&line).expect("the line must parse");
        assert_eq!(v["schema"], 1);
        assert!(v["schema"].is_number());
        assert_eq!(v["count"], 2);
        assert_eq!(v["calls"][0]["count"], 4);
        assert_eq!(v["calls"][0]["separator"], "&&");
        assert!(v["calls"][1].get("separator").is_none());
        assert_eq!(v["calls"][0]["heredoc"], false);
        assert_eq!(v["calls"][1]["words"][1]["value"], "$y");
        let marks = &v["calls"][1]["words"][1]["marks"];
        for (k, want) in [("quoted", true), ("escaped", false), ("expanded", true), ("brace_expanded", false)] {
            assert_eq!(marks[k], want, "{k}");
        }
        assert_eq!(calls("PowerShell", "git status"), Ok(None));
        assert!(calls("Monitor", "tail -f x | grep y").is_ok_and(|l| l.is_some()), "a Monitor command is a bash command");
        assert_eq!(calls("Read", "ls"), Ok(None));
        assert_eq!(calls("Bash", "\n"), Ok(None));
        assert_eq!(calls("Bash", "echo \u{1} x"), Ok(None));
        assert_eq!(json_calls(None), Ok(None));
        assert!(calls("Bash", "echo \"x").is_err());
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
