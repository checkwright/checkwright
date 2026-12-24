// spec: context-kit/SPEC.md §The clear verdict — the launches a transcript records and what ended each
// one: the one reader that the clear verdict, the session brief and the handback guard share.
use crate::hook::binding::*;
use serde_json::Value;
use std::collections::HashMap;
use std::io::BufRead;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Agent,
    Command,
    Monitor,
    Unknown,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Agent => "agent",
            Kind::Command => "command",
            Kind::Monitor => "monitor",
            Kind::Unknown => "launch",
        }
    }
}

// spec: context-kit/SPEC.md §The clear verdict — a notification keeps its record's time, which an
// agent's transcript is compared with
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    Stopped,
    Notified(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Launch {
    pub kind: Kind,
    pub id: String,
    // spec: context-kit/SPEC.md §The clear verdict — a command whole, or an agent's type and description
    pub what: String,
    pub at: String,
    // spec: context-kit/SPEC.md §The clear verdict — the first second in which a notice with no status
    // can be a bounded monitor's last
    pub until: Option<i64>,
    // spec: context-kit/SPEC.md §The clear verdict — the call has no result yet, and `id` is the call's own
    pub pending: bool,
    pub end: Option<End>,
    // spec: delegation-kit/SPEC.md §The handback guard — the guard's own end for a launch of unknown
    // status alone: a stop call that names its id, whatever came of it
    pub named: bool,
}

#[derive(Debug, Default)]
pub struct Reading {
    pub launches: Vec<Launch>,
    // spec: context-kit/SPEC.md §The handover notes — the first record's time, when the session began
    pub began: Option<String>,
}

#[derive(Debug)]
pub enum Unread {
    File(std::io::Error),
    Line(usize),
}

struct Call {
    id: String,
    tool: String,
    what: String,
    at: String,
    background: bool,
    order: usize,
    stops: Option<String>,
}

#[derive(Default)]
struct Reader {
    reading: Reading,
    calls: HashMap<String, Call>,
    order: usize,
}

// spec: context-kit/SPEC.md §The clear verdict — every line parses or the read fails, numbered from
// one; `writing` spares a last line with no newline, which the harness is still writing
pub fn read(mut from: impl BufRead, writing: bool) -> Result<Reading, Unread> {
    let mut reader = Reader::default();
    let (mut line, mut n) = (Vec::new(), 0);
    loop {
        line.clear();
        if from.read_until(b'\n', &mut line).map_err(Unread::File)? == 0 {
            return Ok(reader.done());
        }
        n += 1;
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        match serde_json::from_slice::<Value>(&line) {
            Ok(v) => reader.record(&v),
            Err(_) if writing && !line.ends_with(b"\n") => {}
            Err(_) => return Err(Unread::Line(n)),
        }
    }
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

impl Reader {
    fn record(&mut self, v: &Value) {
        let at = text(v, RECORD_TIME).unwrap_or_default().to_string();
        if self.reading.began.is_none() && !at.is_empty() {
            self.reading.began = Some(at.clone());
        }
        let mut answered = None;
        let line = v.get(RECORD_TYPE).and_then(Value::as_str);
        for b in message_blocks(v) {
            match (line, b.get(RECORD_TYPE).and_then(Value::as_str)) {
                (Some(RECORD_ASSISTANT), Some(TOOL_USE_BLOCK)) => self.call(b, &at),
                (Some(RECORD_USER), Some(TOOL_RESULT_BLOCK)) => {
                    let call = text(b, TOOL_RESULT_CALL).and_then(|id| self.calls.remove(id));
                    if let Some(id) = call.as_ref().and_then(|c| c.stops.as_deref()) {
                        self.stopped(id, b);
                    }
                    answered = answered.or(call);
                }
                _ => {}
            }
        }
        let result = v.get(LAUNCH_RESULT);
        if let Some((r, (kind, id))) = result.and_then(|r| Some((r, launched(r, answered.as_ref())?))) {
            self.launch(kind, id, r, answered.as_ref(), at);
        } else if let Some(s) = notification(v) {
            for e in elements(s) {
                self.notified(e, &at);
            }
        }
    }

    fn call(&mut self, block: &Value, at: &str) {
        let (Some(id), Some(tool)) = (text(block, TOOL_USE_ID), text(block, "name")) else { return };
        let none = Value::Null;
        let input = block.get("input").unwrap_or(&none);
        let what = match tool {
            TOOL_DISPATCH => match (text(input, DISPATCH_TYPE), text(input, CALL_DESCRIPTION)) {
                (Some(t), Some(d)) => format!("{} ({})", t, d),
                (one, other) => one.or(other).unwrap_or_default().to_string(),
            },
            TOOL_MESSAGE => format!("message to {}", text(input, MESSAGE_TARGET).unwrap_or("an agent")),
            _ => text(input, COMMAND).unwrap_or_default().to_string(),
        };
        let stops = (tool == TOOL_TASK_STOP).then(|| text(input, STOP_TASK_ID).unwrap_or_default().to_string());
        if let Some(id) = &stops {
            self.of(id).filter(|l| l.kind == Kind::Unknown).for_each(|l| l.named = true);
        }
        self.order += 1;
        let background = input.get(BACKGROUND).and_then(Value::as_bool) == Some(true);
        let call = Call { id: id.to_string(), tool: tool.to_string(), what, at: at.to_string(), background, order: self.order, stops };
        self.calls.insert(id.to_string(), call);
    }

    fn of<'a>(&'a mut self, id: &'a str) -> impl Iterator<Item = &'a mut Launch> + 'a {
        self.reading.launches.iter_mut().filter(move |l| l.id == id)
    }

    // spec: context-kit/SPEC.md §The clear verdict — a stop ends its task once its result says so: a
    // success, or an error saying that no such task runs; a refused stop ends nothing
    fn stopped(&mut self, id: &str, result: &Value) {
        let failed = result.get(TOOL_RESULT_ERROR).and_then(Value::as_bool) == Some(true);
        let said = content_text(result.get(RECORD_CONTENT)).unwrap_or_default();
        let gone = !said.contains(REFUSAL_TAIL) && (said.contains(STOP_NOT_RUNNING) || said.contains(STOP_NOT_FOUND));
        if !failed || gone {
            self.of(id).for_each(|l| l.end = Some(End::Stopped));
        }
    }

    // spec: context-kit/SPEC.md §The clear verdict — a second launch under an id, an agent's revival,
    // opens it again
    fn launch(&mut self, kind: Kind, id: &str, result: &Value, call: Option<&Call>, at: String) {
        let until = (kind == Kind::Monitor).then(|| first_second(result, &at)).flatten();
        if let Some(l) = self.of(id).next() {
            (l.end, l.named, l.at, l.until) = (None, false, at, until);
            return;
        }
        let mut what = call.map(|c| c.what.clone()).unwrap_or_default();
        if kind == Kind::Unknown {
            let status = text(result, TASK_STATUS).unwrap_or_default();
            what = format!("status {} is not known here{}{}", status, if what.is_empty() { "" } else { ", " }, what);
        }
        self.reading.launches.push(Launch { kind, id: id.to_string(), what, at, until, pending: false, end: None, named: false });
    }

    // spec: context-kit/SPEC.md §The clear verdict — the element's own ids and status stand before the
    // text it quotes; one with no status is a monitor's event, or at its bound its end
    fn notified(&mut self, element: &str, at: &str) {
        let quoted = [NOTIFICATION, NOTIFICATION_RESULT, NOTIFICATION_EVENT, NOTIFICATION_SUMMARY].iter().filter_map(|t| element.find(&format!("<{}>", t))).min();
        let head = &element[..quoted.unwrap_or(element.len())];
        let (ended, second) = (tagged(head, TASK_STATUS).next().is_some(), crate::emit::kpi::date_epoch(at));
        for id in tagged(head, NOTIFICATION_TASK_ID) {
            for l in self.of(id) {
                let last = l.until.zip(second).is_some_and(|(until, second)| second >= until);
                if (ended || last) && l.end != Some(End::Stopped) {
                    l.end = Some(End::Notified(at.to_string()));
                }
            }
        }
    }

    fn done(self) -> Reading {
        let mut reading = self.reading;
        let mut open: Vec<(usize, Launch)> = self
            .calls
            .into_iter()
            .filter_map(|(id, c)| {
                let kind = c.leaves()?;
                Some((c.order, Launch { kind, id, what: c.what, at: c.at, until: None, pending: true, end: None, named: false }))
            })
            .collect();
        open.sort_by_key(|(order, _)| *order);
        reading.launches.extend(open.into_iter().map(|(_, l)| l));
        reading
    }
}

impl Call {
    // spec: context-kit/SPEC.md §The clear verdict — the kind of work a call can leave running
    fn leaves(&self) -> Option<Kind> {
        match self.tool.as_str() {
            TOOL_DISPATCH | TOOL_MESSAGE => Some(Kind::Agent),
            TOOL_MONITOR => Some(Kind::Monitor),
            TOOL_BASH | TOOL_POWERSHELL if self.background => Some(Kind::Command),
            _ => None,
        }
    }
}

// spec: gate-sdk/SPEC.md §The hook contract — the launch a result line records; a task id is a
// monitor's only where its call is not known to be another tool's, and a launch whose status none of
// these names is kept as unknown
fn launched<'a>(result: &'a Value, call: Option<&'a Call>) -> Option<(Kind, &'a str)> {
    if let Some(id) = text(result, LAUNCH_TASK_ID) {
        return Some((Kind::Command, id));
    }
    let (agent, task, status) = (text(result, LAUNCH_AGENT_ID), text(result, LAUNCH_MONITOR_ID), text(result, TASK_STATUS));
    let away = match status {
        Some(LAUNCH_ASYNC) => agent.or(task),
        Some(LAUNCH_REMOTE) => task.or(agent),
        _ => text(result, LAUNCH_REVIVED_ID),
    };
    if let Some(id) = away {
        return Some((Kind::Agent, id));
    }
    if let Some(id) = task.filter(|_| call.map_or(true, |c| c.tool == TOOL_MONITOR)) {
        return Some((Kind::Monitor, id));
    }
    status.filter(|s| *s != LAUNCH_DONE)?;
    let own = match call {
        Some(c) => c.leaves().is_some().then_some(c.id.as_str()),
        None => agent,
    };
    own.map(|id| (Kind::Unknown, agent.or(task).unwrap_or(id)))
}

// spec: context-kit/SPEC.md §The clear verdict — the second before a monitor's bound, for its last
// notice can be recorded just ahead of it; none for a persistent one or a bound that does not read
fn first_second(result: &Value, at: &str) -> Option<i64> {
    let bounded = result.get(MONITOR_PERSISTENT).and_then(Value::as_bool) == Some(false);
    let ms = result.get(MONITOR_BOUND).and_then(Value::as_u64).filter(|ms| bounded && *ms > 0)?;
    crate::emit::kpi::date_epoch(at)?.checked_add(i64::try_from(ms / 1000).ok()? - 1)
}

// spec: delegation-kit/SPEC.md §The handback guard — a notification's text, read off its two
// recorded shapes only, so a record echoing one completes nothing; a marked user line counts by the
// harness's own opening alone, since another agent's text is marked too, and a compaction's summary quotes them
fn notification(v: &Value) -> Option<&str> {
    let open = format!("<{}>", NOTIFICATION);
    let marked = |key: &str| v.get(key).and_then(Value::as_bool) == Some(true);
    match v.get(RECORD_TYPE).and_then(Value::as_str) {
        Some(RECORD_USER) if marked(RECORD_SUMMARY) => None,
        Some(RECORD_USER) => v
            .get(RECORD_MESSAGE)
            .and_then(|m| m.get(RECORD_CONTENT))
            .and_then(Value::as_str)
            .filter(|s| s.trim_start().starts_with(if marked(RECORD_META) { NOTIFICATION_PREAMBLE } else { &open })),
        Some(RECORD_ATTACHMENT) => v
            .get(RECORD_ATTACHMENT)
            .filter(|a| a.get(RECORD_TYPE).and_then(Value::as_str) == Some(ATTACHMENT_QUEUED))
            .and_then(|a| a.get(ATTACHMENT_PROMPT))
            .and_then(Value::as_str)
            .filter(|s| s.trim_start().starts_with(&open)),
        _ => None,
    }
}

// spec: delegation-kit/SPEC.md §The handback guard — each notification element of a record, from its
// opening tag to its closing one or the record's end, so an id quoted outside one counts for nothing
// and an element quoted inside one is that one's text
fn elements(s: &str) -> Vec<&str> {
    let (open, close) = (format!("<{}>", NOTIFICATION), format!("</{}>", NOTIFICATION));
    let mut tags: Vec<(usize, bool)> = s.match_indices(&open).map(|(at, _)| (at, true)).collect();
    tags.extend(s.match_indices(&close).map(|(at, _)| (at, false)));
    tags.sort_unstable();
    let (mut out, mut depth, mut from) = (Vec::new(), 0usize, 0);
    for (at, opens) in tags {
        match (opens, depth) {
            (true, 0) => (depth, from) = (1, at + open.len()),
            (true, _) => depth += 1,
            (false, 0) => {}
            (false, _) => {
                depth -= 1;
                if depth == 0 {
                    out.push(&s[from..at]);
                }
            }
        }
    }
    if depth > 0 {
        out.push(&s[from..]);
    }
    out
}

fn tagged<'a>(s: &'a str, tag: &str) -> impl Iterator<Item = &'a str> {
    let (open, close) = (format!("<{}>", tag), format!("</{}>", tag));
    let found: Vec<&str> = s
        .split(open.as_str())
        .skip(1)
        .filter_map(|r| r.split_once(close.as_str()).map(|(v, _)| v.trim()))
        .collect();
    found.into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const T1: &str = "2026-01-31T14:00:00.000Z";
    const T2: &str = "2026-01-31T14:01:00.000Z";

    fn call(id: &str, tool: &str, input: Value) -> Value {
        json!({"type": "assistant", "timestamp": T1, "message": {"content": [{"type": "tool_use", "id": id, "name": tool, "input": input}]}})
    }

    fn result(id: &str, tool_use_result: Value) -> Value {
        json!({"type": "user", "timestamp": T1, "toolUseResult": tool_use_result,
               "message": {"content": [{"type": "tool_result", "tool_use_id": id, "content": "ok"}]}})
    }

    fn stop(id: &str, task: &str, error: Option<&str>) -> [Value; 2] {
        let mut block = json!({"type": "tool_result", "tool_use_id": id, "content": error.unwrap_or("stopped")});
        if error.is_some() {
            block["is_error"] = json!(true);
        }
        [call(id, "TaskStop", json!({"task_id": task})), json!({"type": "user", "timestamp": T1, "message": {"content": [block]}})]
    }

    fn note(body: &str) -> Value {
        json!({"type": "user", "timestamp": T2, "message": {"content": format!("<task-notification>\n{}\n</task-notification>", body)}})
    }

    fn reading(lines: &[Value]) -> Reading {
        let body: String = lines.iter().map(|l| format!("{}\n", l)).collect();
        read(body.as_bytes(), false).expect("the transcript reads")
    }

    fn live(lines: &[Value]) -> Vec<String> {
        reading(lines).launches.into_iter().filter(|l| l.end.is_none()).map(|l| l.id).collect()
    }

    #[test]
    fn each_launch_form_is_read_with_its_kind_and_what_it_runs() {
        let r = reading(&[
            call("c1", "Bash", json!({"command": "make all", "run_in_background": true})),
            result("c1", json!({"backgroundTaskId": "b1", "stdout": ""})),
            call("c2", "Agent", json!({"subagent_type": "auditor", "description": "read the docs"})),
            result("c2", json!({"isAsync": true, "status": "async_launched", "agentId": "a1"})),
            call("c3", "Monitor", json!({"command": "tail -f log"})),
            result("c3", json!({"taskId": "m1", "timeoutMs": 5, "persistent": false})),
            call("c4", "TaskUpdate", json!({"taskId": "7"})),
            result("c4", json!({"success": true, "taskId": "7"})),
            call("c5", "Agent", json!({"subagent_type": "auditor"})),
            result("c5", json!({"status": "completed", "agentId": "a2"})),
        ]);
        let got: Vec<(Kind, &str, &str)> = r.launches.iter().map(|l| (l.kind, l.id.as_str(), l.what.as_str())).collect();
        assert_eq!(got, [(Kind::Command, "b1", "make all"), (Kind::Agent, "a1", "auditor (read the docs)"), (Kind::Monitor, "m1", "tail -f log")]);
        assert_eq!(r.began.as_deref(), Some(T1));
    }

    #[test]
    fn a_call_with_no_result_is_a_launch_only_for_a_tool_that_leaves_work_running() {
        let r = reading(&[
            call("c1", "Bash", json!({"command": "ls"})),
            call("c2", "Bash", json!({"command": "make", "run_in_background": true})),
            call("c3", "Read", json!({"file_path": "a"})),
            call("c4", "Monitor", json!({"command": "watch"})),
            call("c5", "SendMessage", json!({"to": "a1"})),
            call("c6", "Agent", json!({"description": "look"})),
        ]);
        let got: Vec<(&str, bool)> = r.launches.iter().map(|l| (l.id.as_str(), l.pending)).collect();
        assert_eq!(got, [("c2", true), ("c4", true), ("c5", true), ("c6", true)]);
    }

    // spec: gate-sdk/SPEC.md §The hook contract — a line of another type that repeats a call's block
    // opens nothing a second time
    #[test]
    fn a_line_repeating_a_call_after_its_result_is_no_call() {
        let ask = call("c1", "SendMessage", json!({"to": "a1"}));
        let mut echo = ask.clone();
        echo["type"] = json!("api-request-blob");
        assert!(live(&[ask, result("c1", json!({"success": true})), echo]).is_empty());
    }

    #[test]
    fn a_task_notified_twice_keeps_the_later_time() {
        let mut first = note("<task-id>a1</task-id>\n<status>completed</status>");
        let later = first.clone();
        first["timestamp"] = json!(T1);
        let r = reading(&[result("c1", json!({"status": "async_launched", "agentId": "a1"})), first, later]);
        assert_eq!(r.launches[0].end, Some(End::Notified(T2.to_string())));
    }

    #[test]
    fn a_notification_ends_the_one_task_its_head_names_and_a_revival_opens_it_again() {
        let one = result("c1", json!({"status": "async_launched", "agentId": "a1"}));
        let two = result("c2", json!({"backgroundTaskId": "b1"}));
        let done = note("<task-id>a1</task-id>\n<status>completed</status>\n<result><task-id>b1</task-id><status>x</status></result>");
        let r = reading(&[one.clone(), two.clone(), done.clone()]);
        assert_eq!(r.launches[0].end, Some(End::Notified(T2.to_string())));
        assert_eq!((&r.launches[1].end, r.launches[1].named), (&None, false), "a quoted id ends nothing for either reader");
        let event = reading(&[two, note("<task-id>b1</task-id>\n<summary>s</summary>\n<event>a line</event>")]);
        assert_eq!((&event.launches[0].end, event.launches[0].named), (&None, false), "nor does a notice with no status");
        assert_eq!(live(&[one, done, result("c3", json!({"success": true, "resumedAgentId": "a1"}))]), ["a1"]);
    }

    #[test]
    fn a_monitors_event_leaves_it_live_and_its_end_does_not() {
        let launch = [call("c1", "Monitor", json!({"command": "w"})), result("c1", json!({"taskId": "m1", "timeoutMs": 5}))];
        let event = note("<task-id>m1</task-id>\n<summary>s</summary>\n<event><status>completed</status></event>");
        let end = note("<task-id>m1</task-id>\n<status>completed</status>\n<summary>s</summary>");
        let [a, b] = launch;
        assert_eq!(live(&[a.clone(), b.clone(), event.clone()]), ["m1"]);
        assert!(live(&[a, b, event, end]).is_empty());
    }

    #[test]
    fn a_bounded_monitor_ends_by_a_notice_at_its_bound_and_never_by_what_it_prints() {
        let launch = |persistent: bool| result("c1", json!({"taskId": "m1", "timeoutMs": 60_500, "persistent": persistent}));
        let says = |id: &str, at: &str| {
            let mut n = note(&format!("<task-id>{}</task-id>\n<summary>s</summary>\n<event>[Monitor expired after 1m with no events delivered.]</event>", id));
            n["timestamp"] = json!(at);
            n
        };
        let (early, near) = ("2026-01-31T14:00:58.900Z", "2026-01-31T14:01:00.460Z");
        assert_eq!(live(&[launch(false)]), ["m1"], "the clock alone ends nothing");
        assert_eq!(live(&[launch(false), says("m1", early)]), ["m1"]);
        assert!(live(&[launch(false), says("m1", near)]).is_empty(), "a notice can be recorded just before the bound");
        assert_eq!(live(&[launch(false), says("m2", near)]), ["m1"]);
        for held in [launch(true), result("c1", json!({"taskId": "m1", "timeoutMs": 5}))] {
            assert_eq!(live(&[held, says("m1", near)]), ["m1"]);
        }
    }

    #[test]
    fn a_notice_naming_several_tasks_ends_each_and_a_quoted_notice_ends_none() {
        let two = [result("c1", json!({"backgroundTaskId": "b1"})), result("c2", json!({"backgroundTaskId": "b2"}))];
        let with = |more: Value| live(&[two[0].clone(), two[1].clone(), more]);
        let both = "<task-id>b1</task-id>\n<task-id>b2</task-id>\n<status>killed</status>";
        assert!(with(note(both)).is_empty());
        assert_eq!(with(note("<task-id>b1</task-id>\n<status>x</status>\n<summary><task-id>b2</task-id></summary>")), ["b2"]);
        let mut quoted = note(both);
        quoted["message"]["content"] = json!(format!("it said {}", quoted["message"]["content"].as_str().expect("text")));
        assert_eq!(with(quoted.clone()), ["b1", "b2"]);
        quoted["isMeta"] = json!(true);
        assert_eq!(with(quoted), ["b1", "b2"], "a marked line can be another agent's text");
        let told = |body: &str| json!({"type": "user", "isMeta": true, "timestamp": T2, "message": {"content": format!("[SYSTEM NOTIFICATION - x]\n{}", body)}});
        let one = |id: &str, more: &str| format!("<task-notification>\n<task-id>{}</task-id>\n<status>completed</status>{}\n</task-notification>", id, more);
        assert!(with(told(&format!("{}\n{}", one("b1", ""), one("b2", "")))).is_empty(), "the harness's own line can hold several");
        let inner = format!("\n<result>it said {}</result>", one("b2", ""));
        assert_eq!(with(told(&one("b1", &inner))), ["b2"], "a notice quoted inside another ends nothing");
        let lone = "\n<result>it opens with <task-notification> and names <task-id>b2</task-id></result>";
        assert_eq!(with(told(&one("b1", lone))), ["b2"], "a quoted opening tag with no closing one hides nothing");
        assert_eq!(with(note("<task-id>b1</task-id>\n<status>x</status>\n<task-notification><task-id>b2</task-id>")), ["b2"]);
        assert_eq!(with(note("<task-notification><task-id>b2</task-id></task-notification>\n<task-id>b1</task-id>\n<status>x</status>")), ["b1", "b2"]);
        let mut summary = note(both);
        summary["isCompactSummary"] = json!(true);
        assert_eq!(with(summary), ["b1", "b2"]);
    }

    #[test]
    fn a_remote_agent_is_an_agent_and_a_status_not_known_is_kept() {
        let ask = call("c1", "Agent", json!({"description": "look"}));
        let read = |r: Value| reading(&[ask.clone(), result("c1", r)]).launches.into_iter().map(|l| (l.kind, l.id, l.what)).collect::<Vec<_>>();
        let one = |kind, id: &str, what: &str| vec![(kind, id.to_string(), what.to_string())];
        assert_eq!(read(json!({"status": "remote_launched", "taskId": "r1"})), one(Kind::Agent, "r1", "look"));
        for (r, id) in [
            (json!({"status": "later"}), "c1"),
            (json!({"status": "later", "taskId": "x1"}), "x1"),
            (json!({"status": "later", "agentId": "x2"}), "x2"),
        ] {
            assert_eq!(read(r), one(Kind::Unknown, id, "status later is not known here, look"));
        }
        assert_eq!(read(json!({"status": "async_launched"})), one(Kind::Unknown, "c1", "status async_launched is not known here, look"));
        assert!(read(json!({"status": "completed", "agentId": "a1"})).is_empty());
        let shown = [call("c2", "TaskUpdate", json!({"taskId": "7"})), result("c2", json!({"status": "later", "taskId": "7"}))];
        assert!(reading(&shown).launches.is_empty(), "a tool that leaves nothing running launches nothing");
    }

    #[test]
    fn a_stop_ends_its_task_unless_the_stop_was_refused_or_is_unanswered() {
        let launch = result("c1", json!({"backgroundTaskId": "b1"}));
        let refused = "PreToolUse:TaskStop hook error: b1 is not running here";
        for (error, want) in [
            (None, false),
            (Some("Task b1 is not running (status: completed)"), false),
            (Some("No task found with ID: b1"), false),
            (Some(refused), true),
            (Some("The user doesn't want to proceed with this tool use."), true),
        ] {
            let [ask, told] = stop("s1", "b1", error);
            assert_eq!(!live(&[launch.clone(), ask, told]).is_empty(), want, "{:?}", error);
        }
        let [ask, _] = stop("s1", "b1", None);
        let r = reading(&[launch, ask]);
        assert_eq!((&r.launches[0].end, r.launches[0].named), (&None, false));
        for (error, end) in [(Some(refused), None), (None, Some(End::Stopped))] {
            let [ask, told] = stop("s1", "x1", error);
            let r = reading(&[result("c1", json!({"status": "later", "agentId": "x1"})), ask, told]);
            assert_eq!((&r.launches[0].end, r.launches[0].named), (&end, true), "a launch of unknown status is marked whatever came of its stop");
        }
    }

    #[test]
    fn a_line_that_does_not_parse_fails_the_read_except_a_last_one_being_written() {
        let whole = format!("{}\n{{\"type\":", result("c1", json!({"backgroundTaskId": "b1"})));
        assert_eq!(read(whole.as_bytes(), true).expect("reads").launches.len(), 1);
        assert!(matches!(read(whole.as_bytes(), false), Err(Unread::Line(2))));
        let broken = format!("{}\n", whole);
        assert!(matches!(read(broken.as_bytes(), true), Err(Unread::Line(2))));
    }
}
