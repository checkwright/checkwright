// spec: guard-kit/SPEC.md §The declared confinement root — the one reader of a declaration, shared by
// write-confinement-guard, rule `worktree_confinement` and delegation-kit's D8.
use crate::hook::binding::{
    child_id, child_transcript, content_text, CHILD_TRANSCRIPT, RECORD_CONTENT, RECORD_MESSAGE, RECORD_TYPE, RECORD_USER,
    TRANSCRIPT_PATH,
};
use serde_json::Value;
use std::io::BufRead;

pub const KEY: &str = "confinement-root:";

#[derive(Debug, Clone, PartialEq)]
pub enum Declaration {
    Absent,
    Declared(String),
    Malformed(String),
    Unread(String),
}

// spec: guard-kit/SPEC.md §The declared confinement root — a prompt's declaration: the first line
// opening with the key after leading blanks, its rooted value folded; a relative value or a second
// line is malformed, carrying the line and its fault
pub fn parse(prompt: &str) -> Declaration {
    parse_key(KEY, prompt)
}

// spec: guard-kit/SPEC.md §The declared confinement root — the same grammar under the key a sharer
// owns
pub fn parse_key(key: &str, prompt: &str) -> Declaration {
    let mut found: Option<&str> = None;
    for line in prompt.lines() {
        let l = line.trim_start();
        if !l.starts_with(key) {
            continue;
        }
        if let Some(first) = found {
            return Declaration::Malformed(format!(
                "'{}' is a second {} line after '{}'",
                l.trim_end(),
                key,
                first.trim_end()
            ));
        }
        found = Some(l);
    }
    let Some(l) = found else { return Declaration::Absent };
    let value = l[key.len()..].trim();
    if !super::host::rooted(value) {
        return Declaration::Malformed(format!("'{}' names no absolute path", l.trim_end()));
    }
    Declaration::Declared(super::host::lexical_against("", value))
}

// spec: guard-kit/SPEC.md §The declared confinement root — a payload carrying `agent_id` is a
// child's, its transcript found by the binding's shared routes; no transcript there, or one holding
// no readable prompt, is an unread declaration naming the path
pub fn read(payload: &Value) -> Declaration {
    read_key(KEY, payload)
}

// spec: guard-kit/SPEC.md §The declared confinement root — the same read under the key a sharer owns
pub fn read_key(key: &str, payload: &Value) -> Declaration {
    let Some(id) = child_id(payload) else {
        return Declaration::Absent;
    };
    let Some(path) = child_transcript(payload, id) else {
        return Declaration::Unread(format!("the payload's {} and {} (both absent)", CHILD_TRANSCRIPT, TRANSCRIPT_PATH));
    };
    match first_prompt(&path) {
        Some(prompt) => parse_key(key, &prompt),
        None => Declaration::Unread(path),
    }
}

// spec: guard-kit/SPEC.md §The declared confinement root — the first user record's content, a string
// or the text of its blocks; a record ahead of it that does not parse ends the read, and nothing
// after it is read
fn first_prompt(path: &str) -> Option<String> {
    let mut prompt = None;
    for line in std::io::BufReader::new(std::fs::File::open(path).ok()?).lines() {
        let record: Value = serde_json::from_str(&line.ok()?).ok()?;
        if record.get(RECORD_TYPE).and_then(Value::as_str) == Some(RECORD_USER) {
            prompt = Some(record);
            break;
        }
    }
    content_text(prompt?.get(RECORD_MESSAGE)?.get(RECORD_CONTENT))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::binding::{SUBAGENTS_DIR, TRANSCRIPT_SUFFIX};
    use serde_json::json;

    // spec: guard-kit/SPEC.md §The declared confinement root — the transcript is found by the
    // binding's shared routes, so a nested child's beside its dispatching agent's file and one the
    // child-transcript key names declare as a top-level dispatch's child does
    #[test]
    fn a_nested_child_reads_its_own_transcript() {
        let dir = crate::scratch::temp(format!("confinement-nested-{}", std::process::id()));
        let sub = dir.join("sess").join(SUBAGENTS_DIR);
        std::fs::create_dir_all(&sub).expect("mkdir");
        let prompt = |root: &str| json!({"type":"user","message":{"content":format!("confinement-root: {}", root)}});
        std::fs::write(sub.join("agent-parent.jsonl"), format!("{}\n", prompt("/w/parent"))).expect("write");
        std::fs::write(sub.join("agent-kid.jsonl"), format!("{}\n", prompt("/w/kid"))).expect("write");
        let own = dir.join("own.jsonl");
        std::fs::write(&own, format!("{}\n", prompt("/w/keyed"))).expect("write");
        let parent = format!("{}/agent-parent{}", sub.display(), TRANSCRIPT_SUFFIX);
        let nested = read(&json!({"agent_id": "kid", "transcript_path": parent}));
        let keyed = read(&json!({"agent_id": "kid", "transcript_path": parent, "agent_transcript_path": own.display().to_string()}));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(nested, Declaration::Declared("/w/kid".into()), "the child's file beside the dispatching agent's");
        assert_eq!(keyed, Declaration::Declared("/w/keyed".into()), "the child-transcript key first");
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the grammar: one rooted line after
    // leading blanks, trimmed and folded; a relative value and a second line are malformed
    #[test]
    fn a_prompt_declares_one_rooted_line() {
        assert_eq!(parse("do the work\n"), Declaration::Absent);
        assert_eq!(parse("brief\n  confinement-root:  /w/a/../b/ \nmore"), Declaration::Declared("/w/b".into()));
        assert_eq!(parse("say confinement-root: /x"), Declaration::Absent, "the key opens its line");
        assert!(matches!(parse("confinement-root: w/x"), Declaration::Malformed(m) if m.contains("names no absolute path")));
        assert!(matches!(parse("confinement-root:"), Declaration::Malformed(_)));
        assert!(matches!(
            parse("confinement-root: /a\nconfinement-root: /a"),
            Declaration::Malformed(m) if m.contains("second")
        ));
    }

    // spec: guard-kit/SPEC.md §The declared confinement root — the read: no child id is undeclared,
    // a missing transcript, an unparseable record ahead of the prompt and a transcript with no user
    // record are unread, and the first user record alone is read, whatever stands ahead of it
    #[test]
    fn a_child_reads_its_transcripts_first_user_record() {
        let dir = crate::scratch::temp(format!("confinement-read-{}", std::process::id()));
        let sub = dir.join("sess").join(SUBAGENTS_DIR);
        std::fs::create_dir_all(&sub).expect("mkdir");
        let session = format!("{}/sess{}", dir.display(), TRANSCRIPT_SUFFIX);
        let first = json!({"type":"user","message":{"role":"user","content":"x\nconfinement-root: /w/t\n"}});
        let later = json!({"type":"user","message":{"content":"confinement-root: /other"}});
        std::fs::write(sub.join("agent-c1.jsonl"), format!("{}\n{}\n", first, later)).expect("write");
        let blocks = json!({"type":"user","message":{"content":[{"type":"text","text":"confinement-root: /w/u"}]}});
        std::fs::write(sub.join("agent-c2.jsonl"), format!("{}\n", blocks)).expect("write");
        std::fs::write(sub.join("agent-c3.jsonl"), format!("not json\n{}\n", first)).expect("write");
        let queued = json!({"type":"attachment","attachment":{"type":"queued_command","prompt":"confinement-root: /w/q"}});
        std::fs::write(sub.join("agent-c5.jsonl"), format!("{}\n{}\n{}\n{}\n", queued, queued, first, later)).expect("write");
        let plain = json!({"type":"user","message":{"content":"do the work"}});
        std::fs::write(sub.join("agent-c6.jsonl"), format!("{}\n{}\n{}\n", queued, plain, later)).expect("write");
        std::fs::write(sub.join("agent-c7.jsonl"), format!("{}\n", queued)).expect("write");
        let call = |id: &str| json!({"agent_id": id, "transcript_path": session});
        let got = [read(&json!({})), read(&call("c1")), read(&call("c2")), read(&call("c3")), read(&call("c4"))];
        let led = [read(&call("c5")), read(&call("c6")), read(&call("c7"))];
        let bare = read(&json!({"agent_id":"c1"}));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(got[0], Declaration::Absent);
        assert_eq!(got[1], Declaration::Declared("/w/t".into()));
        assert_eq!(got[2], Declaration::Declared("/w/u".into()));
        assert!(matches!(&got[3], Declaration::Unread(p) if p.ends_with("agent-c3.jsonl")));
        assert!(matches!(&got[4], Declaration::Unread(p) if p.ends_with("agent-c4.jsonl")));
        assert_eq!(led[0], Declaration::Declared("/w/t".into()), "an attachment's own text declares nothing");
        assert_eq!(led[1], Declaration::Absent, "a prompt with no line is undeclared, whatever a later record holds");
        assert!(matches!(&led[2], Declaration::Unread(p) if p.ends_with("agent-c7.jsonl")));
        assert!(matches!(bare, Declaration::Unread(p) if p.contains("transcript_path")));
    }
}
