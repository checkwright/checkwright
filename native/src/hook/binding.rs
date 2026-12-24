// spec: gate-sdk/SPEC.md §The hook contract — the binding table's spellings every reader reads, a
// hook member or not, and its three envelopes, in one crate site a unit test holds to every row.

use serde_json::Value;

pub const EVENT_BEFORE_TOOL_CALL: &str = "PreToolUse";
pub const EVENT_SESSION_START: &str = "SessionStart";
pub const EVENT_CHILD_TURN_END: &str = "SubagentStop";
pub const EVENT_CHILD_START: &str = "SubagentStart";

pub const TOOL_BASH: &str = "Bash";
pub const TOOL_POWERSHELL: &str = "PowerShell";
pub const TOOL_WRITE: &str = "Write";
pub const TOOL_EDIT: &str = "Edit";
pub const TOOL_MULTI_EDIT: &str = "MultiEdit";
pub const TOOL_NOTEBOOK_EDIT: &str = "NotebookEdit";
pub const TOOL_DISPATCH: &str = "Agent";
pub const TOOL_MESSAGE: &str = "SendMessage";
pub const TOOL_HANDBACK: &str = "SubagentHandback";
pub const TOOL_WAKE: &str = "ScheduleWakeup";
pub const TOOL_CRON: &str = "CronCreate";
pub const TOOL_READ: &str = "Read";
pub const TOOL_GREP: &str = "Grep";
pub const TOOL_GLOB: &str = "Glob";
pub const TOOL_MONITOR: &str = "Monitor";

pub const EVENT_NAME: &str = "hook_event_name";
pub const SESSION_ID: &str = "session_id";
pub const WORKING_DIR: &str = "cwd";
pub const CHILD_ID: &str = "agent_id";
pub const CHILD_TYPE: &str = "agent_type";

// spec: gate-sdk/SPEC.md §The hook contract — the child id marks the nesting as a non-empty string
// only, so a number, an empty string and an absent key are each no child
pub fn child_id(payload: &Value) -> Option<&str> {
    payload.get(CHILD_ID).and_then(Value::as_str).filter(|id| !id.is_empty())
}
pub const TRANSCRIPT_PATH: &str = "transcript_path";

// spec: delegation-kit/SPEC.md §The handback guard — the four routes to a child's own transcript, in
// order, never the session's own
pub fn child_transcript(payload: &Value, child: &str) -> Option<String> {
    let named = |key: &str| payload.get(key).and_then(Value::as_str).filter(|p| !p.is_empty());
    if let Some(p) = named(CHILD_TRANSCRIPT) {
        return Some(p.to_string());
    }
    let session = named(TRANSCRIPT_PATH)?;
    let own = format!("{}{}{}", CHILD_TRANSCRIPT_PREFIX, child, TRANSCRIPT_SUFFIX);
    let (dir, name) = session.rsplit_once(['/', '\\']).unwrap_or(("", session));
    if name == own {
        return Some(session.to_string());
    }
    if dir.rsplit(['/', '\\']).next() == Some(SUBAGENTS_DIR) {
        return Some(format!("{}/{}", dir, own));
    }
    Some(format!("{}/{}", crate::sessions::subagents_dir(session), own))
}

pub const TOOL_NAME: &str = "tool_name";
pub const TOOL_INPUT: &str = "tool_input";
pub const COMMAND: &str = "command";
pub const BACKGROUND: &str = "run_in_background";
pub const CALL_DESCRIPTION: &str = "description";
pub const WRITTEN_PATH: &str = "file_path";
pub const NOTEBOOK_PATH: &str = "notebook_path";
pub const SEARCH_PATH: &str = "path";
pub const SEARCH_PATTERN: &str = "pattern";
pub const MESSAGE_TARGET: &str = "to";
pub const MESSAGE_BODY: &str = "message";
pub const DISPATCH_TYPE: &str = "subagent_type";
pub const DISPATCH_ISOLATION: &str = "isolation";
pub const DISPATCH_MODEL: &str = "model";
pub const DISPATCH_PROMPT: &str = "prompt";

pub const LOOP_GUARD: &str = "stop_hook_active";
pub const LIVE_TASKS: &str = "background_tasks";
pub const TASK_ID: &str = "id";
pub const TASK_KIND: &str = "type";
pub const TASK_KIND_CHILD: &str = "subagent";
pub const TASK_KIND_SHELL: &str = "shell";
pub const TASK_STATUS: &str = "status";
pub const TASK_RUNNING: &str = "running";
pub const CHILD_TRANSCRIPT: &str = "agent_transcript_path";

pub const START_SOURCE: &str = "source";
pub const START_SOURCE_COMPACT: &str = "compact";
pub const START_SOURCE_CLEAR: &str = "clear";

pub const PROJECT_DIR_VAR: &str = "CLAUDE_PROJECT_DIR";
pub const SESSION_ID_VAR: &str = "CLAUDE_CODE_SESSION_ID";
pub const CHILD_SESSION_VAR: &str = "CLAUDE_CODE_CHILD_SESSION";
pub const CONFIG_DIR_VAR: &str = "CLAUDE_CONFIG_DIR";
// consumer-value-exempt: the harness's config-home default, a binding spelling and no consumer path
pub const CONFIG_HOME_DEFAULT: &str = ".claude";

pub const WIRING_ARGS: &str = "args";
pub const WIRING_MATCHER: &str = "matcher";
pub const WIRING_HOOKS: &str = "hooks";
pub const WIRING_TYPE: &str = "type";
pub const HARNESS: &str = "Claude Code";
pub const EXEC_FORM_FLOOR: &str = "2.1.139";
pub const SETTINGS_FILE: &str = "settings.json";

pub const PROJECTS_DIR: &str = "projects";
pub const SUBAGENTS_DIR: &str = "subagents";
pub const TRANSCRIPT_SUFFIX: &str = ".jsonl";
pub const META_SUFFIX: &str = ".meta.json";
pub const META_AGENT_TYPE: &str = "agentType";
pub const PARENT_AGENT_ID: &str = "parentAgentId";
pub const TOOL_USE_BLOCK: &str = "tool_use";
pub const TOOL_USE_ID: &str = "id";
pub const TOOL_RESULT_BLOCK: &str = "tool_result";
pub const TOOL_RESULT_CALL: &str = "tool_use_id";
pub const TOOL_RESULT_ERROR: &str = "is_error";
pub const REFUSAL_TAIL: &str = " hook error:";
pub const REJECTION: &str = "The user doesn't want to proceed with this tool use.";
pub const RECORD_TYPE: &str = "type";
pub const RECORD_USER: &str = "user";
pub const RECORD_ASSISTANT: &str = "assistant";
pub const RECORD_ATTACHMENT: &str = "attachment";
pub const ATTACHMENT_QUEUED: &str = "queued_command";
pub const ATTACHMENT_PROMPT: &str = "prompt";
pub const ATTACHMENT_HOOK: &str = "hook_success";
pub const ATTACHMENT_HOOK_NAME: &str = "hookName";
pub const ATTACHMENT_STDOUT: &str = "stdout";

// spec: gate-sdk/SPEC.md §The hook contract — the record a session-start hook left, with the source
// the start came from; `named` is the text a line must hold before it is parsed
pub fn session_start(line: &str, named: &str) -> Option<(Value, String)> {
    if !line.contains(named) {
        return None;
    }
    let v = serde_json::from_str::<Value>(line).ok()?;
    let left = v.get(RECORD_ATTACHMENT)?;
    let text = |key: &str| left.get(key).and_then(Value::as_str);
    let source = text(ATTACHMENT_HOOK_NAME)?.strip_prefix(EVENT_SESSION_START)?.strip_prefix(':')?.to_string();
    (text(RECORD_TYPE) == Some(ATTACHMENT_HOOK) && !source.is_empty()).then_some((v, source))
}

// spec: gate-sdk/SPEC.md §The hook contract — the characters of one hook's output the harness
// shows; past it the session sees a head and a file path
pub const HOOK_OUTPUT_LIMIT: usize = 10_000;
pub const RECORD_MESSAGE: &str = "message";
pub const RECORD_CONTENT: &str = "content";
pub const RECORD_TEXT: &str = "text";
pub const CHILD_TRANSCRIPT_PREFIX: &str = "agent-";
pub const LAUNCH_RESULT: &str = "toolUseResult";
pub const LAUNCH_TASK_ID: &str = "backgroundTaskId";
pub const LAUNCH_ASYNC: &str = "async_launched";
pub const LAUNCH_REMOTE: &str = "remote_launched";
pub const LAUNCH_DONE: &str = "completed";
pub const LAUNCH_AGENT_ID: &str = "agentId";
pub const LAUNCH_REVIVED_ID: &str = "resumedAgentId";
pub const LAUNCH_MONITOR_ID: &str = "taskId";
pub const MONITOR_BOUND: &str = "timeoutMs";
pub const MONITOR_PERSISTENT: &str = "persistent";
pub const RECORD_META: &str = "isMeta";
pub const RECORD_SUMMARY: &str = "isCompactSummary";
pub const RECORD_TIME: &str = "timestamp";
pub const META_WORKTREE: &str = "worktreePath";
pub const NOTIFICATION: &str = "task-notification";
pub const NOTIFICATION_TASK_ID: &str = "task-id";
pub const NOTIFICATION_PREAMBLE: &str = "[SYSTEM NOTIFICATION";
pub const TOOL_TASK_STOP: &str = "TaskStop";
pub const STOP_TASK_ID: &str = "task_id";
pub const STOP_NOT_RUNNING: &str = "is not running";
pub const STOP_NOT_FOUND: &str = "No task found";
// spec: gate-sdk/SPEC.md §The hook contract — the elements that quote what a task printed, which its own id
// and status stand before
pub const NOTIFICATION_RESULT: &str = "result";
pub const NOTIFICATION_EVENT: &str = "event";
pub const NOTIFICATION_SUMMARY: &str = "summary";

// spec: gate-sdk/SPEC.md §The hook contract — a transcript record's message content blocks, none where
// its content is no array
pub fn message_blocks(record: &Value) -> &[Value] {
    record
        .get(RECORD_MESSAGE)
        .and_then(|m| m.get(RECORD_CONTENT))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

// spec: gate-sdk/SPEC.md §The hook contract — a content field read as text: the string itself, or the
// text of its blocks joined by newlines; none for any other shape
pub fn content_text(content: Option<&Value>) -> Option<String> {
    match content? {
        Value::String(s) => Some(s.clone()),
        Value::Array(blocks) => Some(blocks.iter().filter_map(|b| b.get(RECORD_TEXT).and_then(Value::as_str)).collect::<Vec<_>>().join("\n")),
        _ => None,
    }
}

// spec: gate-sdk/SPEC.md §The hook contract — the file-writing tools, each with the input field
// naming the path it writes: the one roster the manual-operation meter and write-confinement-guard read
pub const EDIT_TOOLS: &[(&str, &str)] = &[
    (TOOL_EDIT, WRITTEN_PATH),
    (TOOL_MULTI_EDIT, WRITTEN_PATH),
    (TOOL_WRITE, WRITTEN_PATH),
    (TOOL_NOTEBOOK_EDIT, NOTEBOOK_PATH),
];

pub const PERMISSIONS: &str = "permissions";
pub const ALLOW_LIST: &str = "allow";
pub const PREFIX_IDIOM: &str = ":*";

pub const AUTO_MODE: &str = "autoMode";
pub const AUTO_MODE_ENVIRONMENT: &str = "environment";
pub const AUTO_MODE_ALLOW: &str = "allow";
pub const AUTO_MODE_SOFT_DENY: &str = "soft_deny";
pub const AUTO_MODE_HARD_DENY: &str = "hard_deny";
pub const DEFAULTS_SPLICE: &str = "$defaults";
pub const MODEL_MAP: &str = "modelSettings";
pub const EFFORT_LEVEL: &str = "effortLevel";
pub const MAX_EFFORT_LEVEL: &str = "maxEffortLevel";
pub const COMPACT_WINDOW: &str = "autoCompactWindow";
pub const SUBAGENT_CACHE_TTL: &str = "subagentPromptCacheTtl";

// spec: gate-sdk/SPEC.md §The hook contract — the auto-mode block's lists, and the per-model map's keys
pub const AUTO_MODE_LISTS: &[&str] = &[AUTO_MODE_ENVIRONMENT, AUTO_MODE_ALLOW, AUTO_MODE_SOFT_DENY, AUTO_MODE_HARD_DENY];
pub const MODEL_KEYS: &[&str] = &[EFFORT_LEVEL, MAX_EFFORT_LEVEL, COMPACT_WINDOW];

pub const HOOK_SPECIFIC_OUTPUT: &str = "hookSpecificOutput";
pub const ENVELOPE_EVENT: &str = "hookEventName";
pub const ADDITIONAL_CONTEXT: &str = "additionalContext";
pub const PERMISSION_DECISION: &str = "permissionDecision";
pub const DECISION_ALLOW: &str = "allow";
pub const PERMISSION_DECISION_REASON: &str = "permissionDecisionReason";
pub const UPDATED_INPUT: &str = "updatedInput";
pub const SYSTEM_MESSAGE: &str = "systemMessage";
pub const TURN_END_DECISION: &str = "decision";
pub const DECISION_BLOCK: &str = "block";

// spec: gate-sdk/SPEC.md §The hook contract — the rows' spellings no reader reads, held here so the
// test can hold those rows whole; read by the test alone
#[cfg_attr(not(test), allow(dead_code))]
pub const UNREAD: &[&str] = &[
    "Stop",
    "permission_mode",
    "prompt_id",
    "effort",
    "timeout",
    "last_assistant_message",
    "session_crons",
    "CLAUDE_PLUGIN_ROOT",
    "onFailure",
    "spawnDepth",
    "isFork",
    "reason",
    "startup",
    "resume",
    "fork",
];

// spec: gate-sdk/SPEC.md §The hook contract — the allow list a settings document carries, `None`
// where it is absent or not a list
pub fn allow_array(doc: &Value) -> Option<&Vec<Value>> {
    doc.get(PERMISSIONS)?.get(ALLOW_LIST)?.as_array()
}

// spec: gate-sdk/SPEC.md §The hook contract — a shell rule's pattern past the tool's name and its
// opening parenthesis, the closing one left on
pub fn shell_rule_open(entry: &str) -> Option<&str> {
    entry.strip_prefix(TOOL_BASH)?.strip_prefix('(')
}

// spec: gate-sdk/SPEC.md §The hook contract — a shell rule's pattern, `None` for any other entry
pub fn shell_rule_inner(entry: &str) -> Option<&str> {
    shell_rule_open(entry)?.strip_suffix(')')
}

// spec: gate-sdk/SPEC.md §The hook contract — the second shell rule's pattern, kept apart because the
// grant readers above answer for the first shell alone
pub fn powershell_rule_inner(entry: &str) -> Option<&str> {
    entry.strip_prefix(TOOL_POWERSHELL)?.strip_prefix('(')?.strip_suffix(')')
}

// spec: gate-sdk/SPEC.md §The hook contract — the context envelope, naming the event it answers; its
// braces stay a format so the key order is the one every substrate printed
pub fn context_envelope(event: &str, text: &str) -> String {
    format!(
        r#"{{"{}":{{"{}":{},"{}":{}}}}}"#,
        HOOK_SPECIFIC_OUTPUT,
        ENVELOPE_EVENT,
        super::quote(event),
        ADDITIONAL_CONTEXT,
        super::quote(text)
    )
}

// spec: gate-sdk/SPEC.md §The hook contract — the allow envelope, a rewrite when it carries the
// changed command, and a context after every key the guard library printed
pub fn allow_envelope(reason: &str, rewrite: Option<&str>, context: Option<&str>) -> String {
    let input = rewrite.map(|c| format!(r#"{{"{}":{}}}"#, COMMAND, super::quote(c)));
    allow_envelope_input(reason, input.as_deref(), context)
}

// spec: gate-sdk/SPEC.md §The hook contract — a rewrite carrying the whole tool input, its command
// replaced, for a tool whose input carries fields beside the command
pub fn rewrite_input_envelope(reason: &str, input: &Value, command: &str, context: Option<&str>) -> String {
    let mut whole = input.clone();
    if let Some(o) = whole.as_object_mut() {
        o.insert(COMMAND.to_string(), Value::String(command.to_string()));
    }
    allow_envelope_input(reason, Some(&whole.to_string()), context)
}

fn allow_envelope_input(reason: &str, input: Option<&str>, context: Option<&str>) -> String {
    let rewrite = input.map_or(String::new(), |i| format!(r#","{}":{}"#, UPDATED_INPUT, i));
    let context = context.map_or(String::new(), |c| {
        format!(r#","{}":{}"#, ADDITIONAL_CONTEXT, super::quote(c))
    });
    format!(
        r#"{{"{}":{{"{}":"{}","{}":"{}","{}":{}{}{}}}}}"#,
        HOOK_SPECIFIC_OUTPUT,
        ENVELOPE_EVENT,
        EVENT_BEFORE_TOOL_CALL,
        PERMISSION_DECISION,
        DECISION_ALLOW,
        PERMISSION_DECISION_REASON,
        super::quote(reason),
        rewrite,
        context
    )
}

pub fn notice_envelope(text: &str) -> String {
    format!(r#"{{"{}":{}}}"#, SYSTEM_MESSAGE, super::quote(text))
}

// spec: gate-sdk/SPEC.md §The hook contract — one event's exec-form registration, the fragment a
// user-scope settings file's `hooks` object takes: the event key over one group, its matcher key
// written only where the matcher is non-empty, whose `hooks` array holds one command entry
pub fn wiring_fragment(event: &str, matcher: &str, command: &str, args: &[&str]) -> String {
    let matcher = if matcher.is_empty() {
        String::new()
    } else {
        format!("{}:{},", super::quote(WIRING_MATCHER), super::quote(matcher))
    };
    format!(
        r#"{{{}:[{{{}{}:[{{{}:{},{}:{},{}:[{}]}}]}}]}}"#,
        super::quote(event),
        matcher,
        super::quote(WIRING_HOOKS),
        super::quote(WIRING_TYPE),
        super::quote(COMMAND),
        super::quote(COMMAND),
        super::quote(command),
        super::quote(WIRING_ARGS),
        args.iter().map(|a| super::quote(a)).collect::<Vec<_>>().join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    // spec: gate-sdk/SPEC.md §The hook contract — every row of the binding table
    const ROWS: &[&str] = &[
        "- Events:",
        "- Tools:",
        "- Common payload:",
        "- Tool call:",
        "- Child turn end:",
        "- Session start:",
        "- Envelopes:",
        "- Variables:",
        "- Wiring:",
        "- Transcript:",
        "- Transcript launches:",
        "- Transcript notices:",
        "- Permission rules:",
        "- Settings keys:",
    ];

    fn atoms(s: &str) -> impl Iterator<Item = &str> {
        s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|a| !a.is_empty())
    }

    // spec: gate-sdk/SPEC.md §The hook contract — a `<placeholder>` names a role the prose fills in,
    // never a spelling
    fn without_placeholders(span: &str) -> String {
        let mut out = String::new();
        let mut open = false;
        for c in span.chars() {
            match c {
                '<' => open = true,
                '>' if open => open = false,
                _ if !open => out.push(c),
                _ => {}
            }
        }
        out
    }

    fn table_atoms() -> (BTreeSet<String>, BTreeSet<String>) {
        let spec = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/SPEC.md");
        let text = std::fs::read_to_string(&spec).expect("gate-sdk/SPEC.md must read");
        let table = text
            .split("**The binding table, Claude Code.**")
            .nth(1)
            .and_then(|t| t.split("**The measured record.**").next())
            .expect("the binding table must sit between its heading and the measured record");
        let mut seen = BTreeSet::new();
        let mut spans = BTreeSet::new();
        let mut rows = 0;
        assert_eq!(
            table.lines().filter(|l| l.starts_with("- ")).count(),
            ROWS.len(),
            "every row of the table must be named in ROWS"
        );
        for line in table.lines().filter(|l| ROWS.iter().any(|r| l.starts_with(r))) {
            rows += 1;
            let line = line.split("<!--").next().unwrap_or(line);
            for span in line.split('`').skip(1).step_by(2) {
                spans.insert(span.to_string());
                let span = without_placeholders(span);
                // spec: gate-sdk/SPEC.md §The hook contract — a JSON literal is a value, never a spelling
                seen.extend(atoms(&span).filter(|a| !matches!(*a, "true" | "false" | "null")).map(String::from));
            }
        }
        assert_eq!(rows, ROWS.len(), "each row must be found once in the table");
        (seen, spans)
    }

    fn module_spellings() -> BTreeSet<String> {
        let src = include_str!("binding.rs");
        let body = src.split("#[cfg(test)]\nmod tests").next().expect("the module body");
        let mut held: BTreeSet<String> = UNREAD.iter().flat_map(|s| atoms(s)).map(String::from).collect();
        for line in body.lines().filter(|l| l.starts_with("pub const ") && l.contains(": &str = \"")) {
            held.extend(line.split('"').nth(1).into_iter().flat_map(atoms).map(String::from));
        }
        held
    }

    // spec: gate-sdk/SPEC.md §The hook contract — the table's rows and this module name the same
    // spellings, so a renamed key moves this module and reds here until the table moves too
    #[test]
    fn the_table_rows_and_the_module_name_the_same_spellings() {
        let (table, spans) = table_atoms();
        assert!(spans.contains(PREFIX_IDIOM), "the prefix idiom is no atom, so its span is held whole");
        assert!(spans.contains(DEFAULTS_SPLICE), "the splice's sigil is no atom, so its span is held whole");
        let module = module_spellings();
        assert!(module.contains("tool_input") && module.contains("Grep"), "the source read must reach both lists");
        let unheld: Vec<_> = table.difference(&module).collect();
        let unlisted: Vec<_> = module.difference(&table).collect();
        assert!(unheld.is_empty(), "spelled in the table, held by no constant here: {:?}", unheld);
        assert!(unlisted.is_empty(), "held here, spelled by no member row of the table: {:?}", unlisted);
    }

    // spec: gate-sdk/SPEC.md §The hook contract — a child id is a non-empty string and nothing else
    #[test]
    fn only_a_non_empty_string_is_a_child_id() {
        let read = |s: &str| child_id(&serde_json::from_str::<Value>(s).expect("parses")).map(String::from);
        assert_eq!(read(r#"{"agent_id":"a1"}"#), Some("a1".to_string()));
        assert_eq!(read(r#"{"agent_id":7}"#), None);
        assert_eq!(read(r#"{"agent_id":""}"#), None);
        assert_eq!(read(r#"{"agent_id":null}"#), None);
        assert_eq!(read(r#"{}"#), None);
    }

    // spec: gate-sdk/SPEC.md §The hook contract — the envelopes keep the byte order every substrate
    // printed
    #[test]
    fn each_envelope_keeps_its_key_order() {
        assert_eq!(
            context_envelope(EVENT_BEFORE_TOOL_CALL, "a\"b"),
            r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"a\"b"}}"#
        );
        assert_eq!(
            context_envelope(EVENT_CHILD_START, "r"),
            r#"{"hookSpecificOutput":{"hookEventName":"SubagentStart","additionalContext":"r"}}"#
        );
        assert_eq!(
            allow_envelope("r", Some("c"), Some("f")),
            r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow","permissionDecisionReason":"r","updatedInput":{"command":"c"},"additionalContext":"f"}}"#
        );
        assert_eq!(notice_envelope("n"), r#"{"systemMessage":"n"}"#);
    }

    // spec: gate-sdk/SPEC.md §The hook contract — a whole-input rewrite keeps every field beside the
    // command it replaces
    #[test]
    fn a_whole_input_rewrite_keeps_the_fields_beside_the_command() {
        let input: Value = serde_json::from_str(r#"{"command":"a","description":"d","timeout_ms":5}"#).expect("parses");
        let out = rewrite_input_envelope("r", &input, "b", None);
        let v: Value = serde_json::from_str(&out).expect("the envelope parses");
        assert_eq!(v[HOOK_SPECIFIC_OUTPUT][UPDATED_INPUT], serde_json::json!({"command":"b","description":"d","timeout_ms":5}));
        assert_eq!(v[HOOK_SPECIFIC_OUTPUT][PERMISSION_DECISION], DECISION_ALLOW);
    }

    // spec: gate-sdk/SPEC.md §The hook contract — the registration fragment is JSON the harness's
    // exec form reads, every path escaped, a Windows separator included
    #[test]
    fn the_wiring_fragment_is_the_exec_form_registration() {
        let f = wiring_fragment(EVENT_CHILD_TURN_END, "", "C:\\u\\b.exe", &["--hook", "m"]);
        assert_eq!(
            f,
            r#"{"SubagentStop":[{"hooks":[{"type":"command","command":"C:\\u\\b.exe","args":["--hook","m"]}]}]}"#
        );
        let v: Value = serde_json::from_str(&f).expect("the fragment parses");
        assert_eq!(v["SubagentStop"][0]["hooks"][0]["command"], "C:\\u\\b.exe");
        let g = wiring_fragment(EVENT_BEFORE_TOOL_CALL, "ScheduleWakeup|CronCreate", "/b", &["--hook", "m"]);
        assert_eq!(
            g,
            r#"{"PreToolUse":[{"matcher":"ScheduleWakeup|CronCreate","hooks":[{"type":"command","command":"/b","args":["--hook","m"]}]}]}"#
        );
    }

    // spec: gate-sdk/SPEC.md §The hook contract — each route to a child's own transcript, a nested
    // agent's found beside its dispatching agent's file rather than in a second subagents directory
    #[test]
    fn each_route_reaches_the_childs_own_transcript() {
        let at = |path: &str| serde_json::json!({ TRANSCRIPT_PATH: path });
        assert_eq!(child_transcript(&at("/p/s.jsonl"), "c").as_deref(), Some("/p/s/subagents/agent-c.jsonl"), "the session's");
        assert_eq!(
            child_transcript(&at("/p/s/subagents/agent-c.jsonl"), "c").as_deref(),
            Some("/p/s/subagents/agent-c.jsonl"),
            "a path already the child's"
        );
        assert_eq!(
            child_transcript(&at("/p/s/subagents/agent-parent.jsonl"), "c").as_deref(),
            Some("/p/s/subagents/agent-c.jsonl"),
            "a dispatching agent's path"
        );
        let mut named = at("/p/s.jsonl");
        named[CHILD_TRANSCRIPT] = Value::from("/q/own.jsonl");
        assert_eq!(child_transcript(&named, "c").as_deref(), Some("/q/own.jsonl"), "the child transcript key");
        assert_eq!(child_transcript(&serde_json::json!({}), "c"), None);
    }
}
