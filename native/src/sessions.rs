// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the session derivation's one in-crate holder.
// That section keeps ownership of the *contract*; this module is where the contract's single
// implementation lives, promoted out of `emit/session_id.rs` rather than written a second time.
// spec: drift-kit/SPEC.md §The overhead meter — the rule that both drift meters adopt
// one derivation is satisfied by sharing this module: a copy beside it would be the divergence the
// rule refuses, relocated from two shell scripts into two Rust modules.
// spec: gate-sdk/SPEC.md §lib/gate.sh — nothing here reads the environment. Every input arrives on
// `Inputs`, so each *arm* resolves its own kit's knobs and hands the answer in, and this module
// declares no knob roster of its own.
use crate::hook::binding::{
    content_text, message_blocks, ATTACHMENT_PROMPT, ATTACHMENT_QUEUED, COMMAND_TAGS, CONFIG_HOME_DEFAULT, ORIGINS_OTHER,
    ORIGIN_KIND, ORIGIN_PERSON, PROJECTS_DIR, RECORD_ATTACHMENT, RECORD_CONTENT, RECORD_MESSAGE, RECORD_ORIGIN, RECORD_TIME,
    RECORD_TYPE, RECORD_USER, RECORD_UUID, SUBAGENTS_DIR, TOOL_RESULT_BLOCK, TRANSCRIPT_SUFFIX,
};
use serde_json::Value;
use std::time::SystemTime;

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — every input the derivation order reads, taken
// as a value so the rule is exercised without writing the process environment. The sessions dir is
// a **field** rather than a knob name, which is the seam a second kit reads it through.
pub struct Inputs {
    pub session_id: String,
    pub harness_id: String,
    pub child: String,
    pub sessions_dir: String,
    pub config_home: String,
    pub home: String,
    pub here: String,
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the shared normalization: strip a leading
// `agent-` token if present, then take the first 8 characters.
pub fn normalize(id: &str) -> String {
    id.strip_prefix("agent-")
        .unwrap_or(id)
        .chars()
        .take(8)
        .collect()
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the composition `normalize(basename(path))`,
// held here rather than spelled at each of its readers, on gate-sdk/SPEC.md §lib/gate.sh's *exactly
// one place a value is computed*. A bare id passes through it unchanged.
pub fn key(path: &str) -> String {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    normalize(base.strip_suffix(TRANSCRIPT_SUFFIX).unwrap_or(base))
}

// spec: drift-kit/SPEC.md §The compaction census — the `session8` operand: eight letters, digits or
// hyphens, the one predicate every reader of the operand calls
pub fn is_session8(s: &str) -> bool {
    s.chars().count() == 8 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the harness's own cut and hash, values it owns,
// so neither is a knob
const SLUG_CAP: usize = 200;

fn harness_hash(units: &[u16]) -> i32 {
    units
        .iter()
        .fold(0i32, |h, &c| (h << 5).wrapping_sub(h).wrapping_add(i32::from(c)))
}

fn base36(mut n: u32) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(char::from_digit(n % 36, 36).unwrap_or('0'));
        n /= 36;
        if n == 0 {
            break;
        }
    }
    digits.iter().rev().collect()
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the cwd slug is the harness's encoder: every
// UTF-16 unit outside ASCII `[A-Za-z0-9]` maps to `-`, and past the cap the slug is cut and
// suffixed with `-` and the base-36 absolute value of the raw path's 32-bit hash
pub(crate) fn slug(path: &str) -> String {
    let units: Vec<u16> = path.encode_utf16().collect();
    let folded: String = units
        .iter()
        .map(|&u| match u8::try_from(u) {
            Ok(b) if b.is_ascii_alphanumeric() => char::from(b),
            _ => '-',
        })
        .collect();
    if units.len() <= SLUG_CAP {
        return folded;
    }
    format!("{}-{}", &folded[..SLUG_CAP], base36(harness_hash(&units).unsigned_abs()))
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — source 3's sessions dir: the override, else
// `<config-home>/projects/<cwd-slug>` with `$CLAUDE_CONFIG_DIR` or `~/.claude` as the home. The
// override arrives as a field, so each kit resolves its own knob and hands the answer in.
pub fn sessions_dir(i: &Inputs) -> String {
    if !i.sessions_dir.is_empty() {
        return i.sessions_dir.clone();
    }
    format!("{}/{}/{}", config_home(&i.config_home, &i.home), PROJECTS_DIR, slug(&i.here))
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the variable `~` is read from, one name for
// every reader of the harness's home
pub const HOME_VAR: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the harness's config home, `$CLAUDE_CONFIG_DIR`
// when set non-empty, else `~/.claude`: the one derivation every reader of that home shares
pub fn config_home(config_dir: &str, home: &str) -> String {
    if config_dir.is_empty() {
        format!("{}/{}", home, CONFIG_HOME_DEFAULT)
    } else {
        config_dir.to_string()
    }
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the two-tier candidate layout, in one place, so
// a change to it moves one glob rather than one per caller: the flat tier and the nested subagent
// tier, which `resolve`'s widened branch walks.
fn candidate_globs(dir: &str) -> [String; 2] {
    [
        format!("{}/*{}", dir, TRANSCRIPT_SUFFIX),
        format!("{}/*/{}/*{}", dir, SUBAGENTS_DIR, TRANSCRIPT_SUFFIX),
    ]
}

type Age = (SystemTime, SystemTime);

fn modified(meta: &std::fs::Metadata) -> Age {
    let m = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    (m, m)
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the narrowed scan's order: creation time where
// the filesystem reports it, else modification time, which also breaks a creation tie
pub fn born(meta: &std::fs::Metadata) -> Age {
    let m = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    (meta.created().unwrap_or(m), m)
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — advance the candidate across one (possibly
// empty) glob, keeping bash's own `-e` skip and its `-nt` replacement on a *strictly* newer
// age, so a tie leaves the earlier glob-sorted candidate standing.
fn pick(newest: &mut Option<(String, Age)>, pattern: &str, age: fn(&std::fs::Metadata) -> Age) {
    for f in crate::walk::glob_entries_soft(pattern) {
        if let Ok(meta) = std::fs::metadata(&f) {
            keep_newer(newest, f, age(&meta));
        }
    }
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the replacement step: a candidate displaces the
// standing one only when strictly newer
fn keep_newer(newest: &mut Option<(String, Age)>, f: String, when: Age) {
    if newest.as_ref().map_or(true, |(_, best)| when > *best) {
        *newest = Some((f, when));
    }
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the child-flag verification as its own verdict.
// `Delegated` carries the narrowed scan's newest pick, which is source 3's answer and never the
// delegated session's own transcript: the overhead meter must not measure it.
pub enum Delegation {
    TopLevel(String),
    Delegated(String),
    Undetermined,
}

pub fn delegation(i: &Inputs) -> Delegation {
    if i.harness_id.is_empty() {
        return Delegation::Undetermined;
    }
    if i.child.is_empty() {
        return Delegation::TopLevel(i.harness_id.clone());
    }
    let dir = sessions_dir(i);
    let mut newest: Option<(String, Age)> = None;
    pick(&mut newest, &narrowed_glob(&dir, &i.harness_id), born);
    if let Some((path, _)) = newest {
        return Delegation::Delegated(path);
    }
    if std::path::Path::new(&top_level(&dir, &i.harness_id)).exists() {
        return Delegation::TopLevel(i.harness_id.clone());
    }
    Delegation::Undetermined
}

// spec: drift-kit/SPEC.md §The compaction census — a top-level session's `subagents/` dir, beside
// its transcript under the transcript's stem
pub fn subagents_dir(transcript: &str) -> String {
    format!("{}/{}", transcript.strip_suffix(TRANSCRIPT_SUFFIX).unwrap_or(transcript), SUBAGENTS_DIR)
}

fn narrowed_glob(dir: &str, harness_id: &str) -> String {
    format!("{}/{}/{}/*{}", dir, harness_id, SUBAGENTS_DIR, TRANSCRIPT_SUFFIX)
}

// spec: lifecycle-kit/SPEC.md §The journal arm — the candidates of the scan `resolve` selects
// from, newest first, a tie keeping glob order as `pick` does; empty where `resolve` answers from
// the environment and scans nothing
pub fn scan_newest_first(i: &Inputs) -> Vec<String> {
    if !i.session_id.is_empty() || (!i.harness_id.is_empty() && i.child.is_empty()) {
        return Vec::new();
    }
    let dir = sessions_dir(i);
    let (globs, age): (Vec<String>, fn(&std::fs::Metadata) -> Age) = if i.harness_id.is_empty() {
        (candidate_globs(&dir).to_vec(), modified)
    } else {
        (vec![narrowed_glob(&dir, &i.harness_id)], born)
    };
    let mut found: Vec<(String, Age)> = globs
        .iter()
        .flat_map(|g| crate::walk::glob_entries_soft(g))
        .filter_map(|f| {
            let when = age(&std::fs::metadata(&f).ok()?);
            Some((f, when))
        })
        .collect();
    found.sort_by_key(|a| std::cmp::Reverse(a.1));
    found.into_iter().map(|(f, _)| f).collect()
}

pub fn top_level(dir: &str, harness_id: &str) -> String {
    format!("{}/{}{}", dir, harness_id, TRANSCRIPT_SUFFIX)
}

// spec: context-kit/SPEC.md §The clear verdict — the session the harness names to its shells, or why
// none is named; a working directory other than the one the harness filed the transcript under is
// answered by the id, which names one file
pub fn own_transcript(i: &Inputs) -> Result<String, String> {
    let id = &i.harness_id;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err(format!("no session to read: {} is '{}'", crate::hook::binding::SESSION_ID_VAR, id));
    }
    let here = top_level(&sessions_dir(i), id);
    if std::path::Path::new(&here).exists() || !i.sessions_dir.is_empty() {
        return Ok(here);
    }
    let every = format!("{}/{}/*", config_home(&i.config_home, &i.home), PROJECTS_DIR);
    Ok(match &crate::walk::glob_entries_soft(&top_level(&every, id))[..] {
        [one] => one.clone(),
        _ => here,
    })
}

pub fn newest(i: &Inputs) -> Option<String> {
    let dir = sessions_dir(i);
    let mut newest: Option<(String, Age)> = None;
    for g in candidate_globs(&dir) {
        pick(&mut newest, &g, modified);
    }
    newest.map(|(p, _)| p)
}

// spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the derivation order and its exit-3 errors,
// returning the *winning path* rather than the normalized key, so a caller needing the transcript
// does not re-glob for the id it was handed. `key` is the identity on the two early returns.
pub fn resolve(i: &Inputs) -> Result<String, String> {
    if !i.session_id.is_empty() {
        return Ok(i.session_id.clone());
    }
    let verdict = delegation(i);
    if let (Delegation::TopLevel(id), true) = (&verdict, i.child.is_empty()) {
        return Ok(id.clone());
    }
    let dir = sessions_dir(i);
    if !std::path::Path::new(&dir).is_dir() {
        return Err(format!(
            "sessions dir not found: {}\n  help: set LIFECYCLE_KIT_SESSIONS_DIR to the agent \
             transcript directory for this tree.",
            dir
        ));
    }
    match verdict {
        Delegation::TopLevel(id) => Ok(top_level(&dir, &id)),
        Delegation::Delegated(path) => Ok(path),
        Delegation::Undetermined if !i.harness_id.is_empty() => Err(format!(
            "no subagent transcript under {}/{}/{} and no top-level {}\n  help: confirm \
             this is the right sessions dir (LIFECYCLE_KIT_SESSIONS_DIR).",
            dir,
            i.harness_id,
            SUBAGENTS_DIR,
            top_level(&dir, &i.harness_id)
        )),
        Delegation::Undetermined => newest(i).ok_or_else(|| {
            format!(
                "no transcript (*{}) under {}\n  help: confirm this is the right sessions \
                 dir (LIFECYCLE_KIT_SESSIONS_DIR).",
                TRANSCRIPT_SUFFIX,
                dir
            )
        }),
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the inverse lookup: which transcript does
// this `session8` name. It walks the same `candidate_globs` `resolve` does — never its own copy of
// the two patterns — normalizes each candidate's basename with `key`, and keeps the newest match.
// spec: drift-kit/SPEC.md §The stage-economics meter — the raw-prefix trap the shell's own comment
// was written against: a stage session's transcript is named `agent-<hex>.jsonl` while its stamp is
// `<hex>` truncated, so the *candidate* is normalized and never the pattern.
pub fn find(i: &Inputs, session8: &str) -> Option<String> {
    let dir = sessions_dir(i);
    if !std::path::Path::new(&dir).is_dir() {
        return None;
    }
    let mut newest: Option<(String, Age)> = None;
    for g in candidate_globs(&dir) {
        for f in crate::walk::glob_entries_soft(&g) {
            if key(&f) != session8 {
                continue;
            }
            if let Ok(meta) = std::fs::metadata(&f) {
                keep_newer(&mut newest, f, modified(&meta));
            }
        }
    }
    newest.map(|(p, _)| p)
}

// spec: drift-kit/SPEC.md §The stage-economics meter — the whole two-tier transcript population,
// which the under-count bound walks. A third reader of `candidate_globs` rather than a third copy
// of the two patterns, which is what *one glob, not two* has to mean to be true.
// spec: gate-sdk/SPEC.md §Output contract — a readout takes the soft walk, so one unreachable
// subtree drops its own transcripts and never zeroes the population
pub fn every_transcript(i: &Inputs) -> Scan {
    Scan::of(candidate_globs(&sessions_dir(i)).iter().flat_map(|g| crate::walk::glob_entries_soft(g)).collect())
}

// spec: drift-kit/SPEC.md §The stage-economics meter — A copied agent transcript: the population with
// each left-out copy beside the transcript kept for it
#[derive(Debug, Default)]
pub struct Scan {
    pub transcripts: Vec<String>,
    copies: std::collections::BTreeMap<String, String>,
}

impl Scan {
    // spec: drift-kit/SPEC.md §The stage-economics meter — A copied agent transcript: the operand's
    // own transcripts, none left out
    pub fn named(transcripts: Vec<String>) -> Scan {
        Scan { transcripts, ..Scan::default() }
    }

    fn of(found: Vec<String>) -> Scan {
        let mut by_id: std::collections::BTreeMap<String, Vec<&String>> = std::collections::BTreeMap::new();
        for t in found.iter().filter(|t| crate::emit::context_census::is_agent(t)) {
            let name = t.rsplit(['/', '\\']).next().unwrap_or(t);
            by_id.entry(name.to_string()).or_default().push(t);
        }
        let copies = by_id.into_values().filter(|same| same.len() > 1).flat_map(|same| copies(&same)).collect();
        let mut scan = Scan { transcripts: found, copies };
        let copies = &scan.copies;
        scan.transcripts.retain(|t| !copies.contains_key(t));
        scan
    }

    pub fn retain(&mut self, keep: impl Fn(&str) -> bool) {
        self.transcripts.retain(|t| keep(t));
        self.copies.retain(|left, _| keep(left));
    }

    pub fn copies(&self) -> impl Iterator<Item = &str> {
        self.copies.keys().map(String::as_str)
    }

    pub fn kept<'a>(&'a self, t: &'a str) -> &'a str {
        self.copies.get(t).map_or(t, String::as_str)
    }

    pub fn left_out(&self) -> Option<String> {
        (!self.copies.is_empty())
            .then(|| format!("{} copied agent transcript(s) left out — each has the bytes of one that was read", self.copies.len()))
    }
}

// spec: drift-kit/SPEC.md §The stage-economics meter — A copied agent transcript: the kept one is the
// one `find` answers, and a transcript that cannot be read is no copy
fn copies(same: &[&String]) -> Vec<(String, String)> {
    let mut aged: Vec<(&String, std::fs::Metadata)> =
        same.iter().filter_map(|t| Some((*t, std::fs::metadata(t).ok()?))).collect();
    aged.sort_by_key(|(_, meta)| std::cmp::Reverse(modified(meta)));
    let mut kept: Vec<(&String, u64)> = Vec::new();
    let mut out = Vec::new();
    for (t, meta) in aged {
        match kept.iter().find(|(k, size)| *size == meta.len() && same_bytes(k, t)) {
            Some((k, _)) => out.push((t.clone(), k.to_string())),
            None => kept.push((t, meta.len())),
        }
    }
    out
}

fn same_bytes(a: &str, b: &str) -> bool {
    matches!((std::fs::read(a), std::fs::read(b)), (Ok(a), Ok(b)) if a == b)
}

// spec: gate-sdk/SPEC.md §Output contract — the census arms' listing: a sessions dir, a session's
// `subagents` dir, or a transcript under either that exists and cannot be listed or reached is a
// failure, never an empty corpus; one that names nothing is empty
pub fn every_transcript_listed(i: &Inputs) -> Result<Scan, crate::exit::Fault> {
    listed(i).map(Scan::of)
}

// spec: gate-sdk/SPEC.md §Output contract — that listing before any copy is left out
pub fn listed(i: &Inputs) -> Result<Vec<String>, crate::exit::Fault> {
    walked(i).map_err(|e| crate::exit::Fault::input(format!("cannot list the sessions dir {}: {}", sessions_dir(i), e)))
}

fn walked(i: &Inputs) -> Result<Vec<String>, String> {
    let dir = sessions_dir(i);
    let mut found = Vec::new();
    for g in candidate_globs(&dir) {
        found.extend(crate::walk::glob_entries_listed(&g)?);
    }
    Ok(found)
}

// spec: drift-kit/SPEC.md §The manual-operation meter — a transcript record is a JSON object naming its `type`
pub fn holds_record(body: &str) -> bool {
    body.lines().any(|line| {
        serde_json::from_str::<serde_json::Value>(line)
            .ok()
            .is_some_and(|v| v.get("type").is_some_and(|t| t.is_string()))
    })
}

// spec: drift-kit/SPEC.md §The compaction census — the harness's record shape, measured on real
// transcripts; the one place it is spelled
const COMPACT_SUBTYPE: &str = "compact_boundary";
const COMPACT_META: &str = "compactMetadata";
const COMPACT_SUMMARY: &str = "isCompactSummary";

// spec: drift-kit/SPEC.md §The compaction census — `trigger` is the read word, `?` or `-`, and any
// other field is `None` where the line reads `-`
#[derive(Debug, PartialEq, Eq)]
pub struct Compaction {
    pub line: usize,
    pub date: Option<String>,
    pub trigger: String,
    pub pre: Option<u64>,
    pub post: Option<u64>,
    pub wait: Option<u64>,
    pub prepared: Option<bool>,
}

// spec: drift-kit/SPEC.md §The compaction census — the one reader, in transcript order
pub fn compactions(body: &str) -> Vec<Compaction> {
    body.lines()
        .enumerate()
        .filter(|(_, l)| l.contains(COMPACT_SUBTYPE))
        .filter_map(|(n, l)| compaction(n, l))
        .collect()
}

// spec: drift-kit/SPEC.md §The typed-turn census — who a record came from, by the harness's mark alone;
// `Unnamed` is a mark whose kind the hook contract does not name
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sender {
    Person,
    Other,
    Unnamed,
    Command,
    Unmarked,
}

impl Sender {
    pub fn is_marked(self) -> bool {
        !matches!(self, Sender::Command | Sender::Unmarked)
    }
}

pub struct Turn {
    pub sender: Sender,
    pub time: Option<String>,
    pub uuid: Option<String>,
    pub line: usize,
}

fn sender(origin: Option<&str>, said: Option<&Value>) -> Sender {
    match origin {
        Some(ORIGIN_PERSON) => Sender::Person,
        Some(k) if ORIGINS_OTHER.contains(&k) => Sender::Other,
        Some(_) => Sender::Unnamed,
        None => {
            let said = content_text(said).unwrap_or_default();
            let tag = said.strip_prefix('<').and_then(|s| s.split_once('>')).map_or("", |(tag, _)| tag);
            if COMMAND_TAGS.contains(&tag) { Sender::Command } else { Sender::Unmarked }
        }
    }
}

// spec: drift-kit/SPEC.md §The typed-turn census — the one reader of who a record came from, over the
// `user` lines and the queued turns; an unmarked tool result is the model's own traffic and no member
pub fn turns(body: &str) -> Vec<Turn> {
    let [user, queued, mark, result] =
        [RECORD_USER, ATTACHMENT_QUEUED, RECORD_ORIGIN, TOOL_RESULT_BLOCK].map(|word| format!("\"{}\"", word));
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_string);
    let read = |(n, l): (usize, &str)| {
        if !(l.contains(&user) || l.contains(&queued)) || (l.contains(&result) && !l.contains(&mark)) {
            return None;
        }
        let v: Value = serde_json::from_str(l).ok()?;
        let (holder, said) = match v.get(RECORD_TYPE)?.as_str()? {
            RECORD_USER => (&v, v.get(RECORD_MESSAGE).and_then(|m| m.get(RECORD_CONTENT))),
            RECORD_ATTACHMENT => {
                let a = v.get(RECORD_ATTACHMENT).filter(|a| text(a, RECORD_TYPE).as_deref() == Some(ATTACHMENT_QUEUED))?;
                (a, a.get(ATTACHMENT_PROMPT))
            }
            _ => return None,
        };
        let origin = holder.get(RECORD_ORIGIN).and_then(|o| text(o, ORIGIN_KIND));
        if origin.is_none() && message_blocks(&v).iter().any(|b| text(b, RECORD_TYPE).as_deref() == Some(TOOL_RESULT_BLOCK)) {
            return None;
        }
        let instant = text(&v, RECORD_TIME).filter(|t| t.ends_with('Z')).and_then(|t| crate::emit::kpi::date_epoch(&t));
        Some(Turn {
            sender: sender(origin.as_deref(), said),
            time: instant.map(crate::hook::utc_stamp),
            uuid: text(&v, RECORD_UUID),
            line: n + 1,
        })
    };
    body.lines().enumerate().filter_map(read).collect()
}

fn compaction(line: usize, text: &str) -> Option<Compaction> {
    let v = serde_json::from_str::<serde_json::Value>(text).ok()?;
    let field = |k: &str| v.get(k).and_then(|x| x.as_str());
    if field("type") != Some("system") || field("subtype") != Some(COMPACT_SUBTYPE) {
        return None;
    }
    let meta = v.get(COMPACT_META);
    let count = |k: &str| meta.and_then(|m| m.get(k)).and_then(|x| x.as_u64());
    let trigger = match meta.and_then(|m| m.get("trigger")) {
        None => "-",
        Some(t) => t
            .as_str()
            .filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase()))
            .unwrap_or("?"),
    };
    Some(Compaction {
        line,
        date: field("timestamp")
            .and_then(|t| t.get(..10))
            .filter(|d| crate::emit::kpi::is_iso_day(d))
            .map(str::to_string),
        trigger: trigger.to_string(),
        pre: count("preTokens"),
        post: count("postTokens"),
        wait: count("durationMs"),
        prepared: meta.and_then(|m| m.get("precomputed")).and_then(|x| x.as_bool()),
    })
}

// spec: drift-kit/SPEC.md §The compaction census — Between two compactions: the summary's characters,
// `None` where the line reads `-`, and the turns
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Between {
    pub summary: Option<u64>,
    pub turns: usize,
}

// spec: drift-kit/SPEC.md §The compaction census — one reading for each compaction `found` in `body`,
// which only the census pays for; the first flagged record decides, readable or not
pub fn between(body: &str, found: &[Compaction]) -> Vec<Between> {
    let lines: Vec<&str> = body.lines().collect();
    let ends = found.iter().skip(1).map(|c| c.line).chain([lines.len()]);
    found
        .iter()
        .zip(ends)
        .map(|(c, end)| {
            let after = &lines[c.line + 1..end];
            let ids: std::collections::HashSet<String> =
                after.iter().filter_map(|l| crate::emit::stage_economics::record(l)).map(|r| r.id).collect();
            Between {
                summary: after.iter().find_map(|l| summary_chars(l)).flatten(),
                turns: ids.len(),
            }
        })
        .collect()
}

fn summary_chars(text: &str) -> Option<Option<u64>> {
    if !text.contains(COMPACT_SUMMARY) {
        return None;
    }
    let v = serde_json::from_str::<serde_json::Value>(text).ok()?;
    if v.get(COMPACT_SUMMARY).and_then(|x| x.as_bool()) != Some(true) {
        return None;
    }
    let content = v.get("message").and_then(|m| m.get("content")).and_then(|x| x.as_str());
    Some(content.map(|s| s.chars().count() as u64))
}

#[cfg(test)]
mod tests {
    use super::{between, compactions, is_session8, key, slug, Between, Compaction};

    // spec: drift-kit/SPEC.md §The compaction census — eight letters, digits or hyphens, counted in
    // characters
    #[test]
    fn a_session8_is_eight_letters_digits_or_hyphens() {
        for ok in ["1111aaaa", "ab-12-cd", "ABCDEFGH"] {
            assert!(is_session8(ok), "{}", ok);
        }
        for bad in ["", "1111aaa", "1111aaaaa", "ab_12_cd", "ab*12*cd", "a b c d e", "ééééééééé", "ab/cd/ef"] {
            assert!(!is_session8(bad), "{}", bad);
        }
    }
    #[cfg(unix)]
    use super::{every_transcript_listed, Inputs};

    #[cfg(unix)]
    fn inputs_at(dir: &str) -> Inputs {
        Inputs {
            session_id: String::new(),
            harness_id: String::new(),
            child: String::new(),
            sessions_dir: dir.to_string(),
            config_home: String::new(),
            home: String::new(),
            here: String::new(),
        }
    }

    // spec: gate-sdk/SPEC.md §Output contract — the census listing: a dir naming nothing is an
    // empty corpus, one that exists and cannot be listed is exit 3, a listable one lists
    #[cfg(unix)]
    #[test]
    fn a_sessions_dir_that_cannot_be_listed_is_input_not_empty() {
        let s = crate::exit::sealed::Sealed::new("sessions-listing");
        assert_eq!(every_transcript_listed(&inputs_at(&s.absent())).unwrap().transcripts, Vec::<String>::new());
        assert_eq!(every_transcript_listed(&inputs_at(&s.plain())).unwrap().transcripts, Vec::<String>::new());
        let dir = crate::walk::child(s.root(), "live").display().to_string();
        let top = std::path::Path::new(&dir).join("abc12345/subagents");
        std::fs::create_dir_all(&top).expect("cannot make the agent dir");
        std::fs::write(top.join("agent-x.jsonl"), "\n").expect("cannot write the transcript");
        assert_eq!(every_transcript_listed(&inputs_at(&dir)).unwrap().transcripts.len(), 1);
        if let Some(behind) = s.behind() {
            let sealed = std::path::Path::new(&behind).parent().expect("the sealed dir").display().to_string();
            let f = every_transcript_listed(&inputs_at(&sealed)).unwrap_err();
            assert_eq!(f.status(), 3, "{}", f);
            assert!(f.contains("cannot list the sessions dir"), "{}", f);
        }
    }

    // spec: delegation-kit/SPEC.md §The context-size check — a dir readable but not searchable lists
    // clean and hides every transcript under it: exit 3 for the census, and for the meters the
    // transcripts outside it alone
    #[cfg(unix)]
    #[test]
    fn a_transcript_dir_that_lists_but_cannot_be_searched_is_input_not_empty() {
        let s = crate::exit::sealed::Sealed::new("sessions-searching");
        let reached = [Vec::<String>::new(), vec![s.listable_nest_reachable()]];
        for (dir, want) in [s.listable_only(), s.listable_only_nested()].into_iter().zip(reached) {
            let Some(dir) = dir else { continue };
            let f = every_transcript_listed(&inputs_at(&dir)).unwrap_err();
            assert_eq!(f.status(), 3, "{}", f);
            assert!(f.contains("cannot list the sessions dir"), "{}", f);
            assert_eq!(super::every_transcript(&inputs_at(&dir)).transcripts, want);
        }
    }

    // spec: drift-kit/SPEC.md §The stage-economics meter — A copied agent transcript: one agent id and
    // the same bytes, whichever of the two is missing keeping both; the kept one is the one `find`
    // answers; a top-level transcript is never a copy
    #[cfg(unix)]
    #[test]
    fn a_scan_leaves_out_an_agent_copy_alone_and_keeps_the_one_find_answers() {
        let s = crate::exit::sealed::Sealed::new("sessions-copies");
        let dir = crate::walk::child(s.root(), "live").display().to_string();
        let put = |at: &str, text: &str, age: u64| {
            let p = std::path::Path::new(&dir).join(at);
            std::fs::create_dir_all(p.parent().expect("a parent")).expect("cannot make the dir");
            std::fs::write(&p, text).expect("cannot write the transcript");
            let when = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000 - age);
            std::fs::File::options().write(true).open(&p).and_then(|f| f.set_modified(when)).expect("cannot age it");
            p.display().to_string()
        };
        put("lead0001.jsonl", "same\n", 0);
        put("lead0002.jsonl", "same\n", 0);
        let older = put("lead0001/subagents/agent-aaaa0001.jsonl", "one\n", 9);
        let newer = put("lead0002/subagents/agent-aaaa0001.jsonl", "one\n", 1);
        let grown = put("lead0003/subagents/agent-aaaa0001.jsonl", "two\n", 5);
        let first = put("lead0001/subagents/agent-bbbb0001.jsonl", "one\n", 3);
        let tied = put("lead0002/subagents/agent-bbbb0001.jsonl", "one\n", 3);
        let i = inputs_at(&dir);
        for scan in [every_transcript_listed(&i).unwrap(), super::every_transcript(&i)] {
            assert_eq!(scan.copies().collect::<Vec<_>>(), [older.as_str(), tied.as_str()]);
            assert_eq!(scan.transcripts.len(), 5, "{:?}", scan);
            assert!(scan.transcripts.contains(&grown));
            assert_eq!([scan.kept(&older), scan.kept(&tied), scan.kept(&grown)], [&newer, &first, &grown]);
            assert!(scan.left_out().is_some_and(|l| l.starts_with("2 copied agent transcript(s) left out")));
        }
        assert_eq!(super::find(&i, "aaaa0001"), Some(newer.clone()));
        assert_eq!(super::find(&i, "bbbb0001"), Some(first));
        let mut top = every_transcript_listed(&i).unwrap();
        top.retain(|t| !t.contains("subagents"));
        assert_eq!((top.transcripts.len(), top.left_out()), (2, None));
        if let Some(_held) = crate::exit::sealed::Locked::lock(std::path::Path::new(&newer), "an unreadable copy") {
            let scan = every_transcript_listed(&i).unwrap();
            assert!(scan.transcripts.contains(&newer) && scan.transcripts.contains(&older), "{:?}", scan);
        };
    }

    // spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the narrowed scan takes the newest-created
    // child, so a running sibling that keeps writing does not win the entering child's stamp
    #[cfg(unix)]
    #[test]
    fn the_narrowed_scan_orders_by_creation_where_the_filesystem_reports_it() {
        let s = crate::exit::sealed::Sealed::new("sessions-born");
        let dir = crate::walk::child(s.root(), "live").display().to_string();
        let sub = std::path::Path::new(&dir).join("lead0001/subagents");
        std::fs::create_dir_all(&sub).expect("cannot make the agent dir");
        let (running, entering) = (sub.join("agent-aaaa0001.jsonl"), sub.join("agent-bbbb0001.jsonl"));
        std::fs::write(&running, "\n").expect("cannot write the running sibling");
        std::thread::sleep(std::time::Duration::from_millis(50));
        std::fs::write(&entering, "\n").expect("cannot write the entering child");
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(&running).and_then(|f| f.set_modified(later)).expect("cannot age the sibling");
        let born = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.created()).ok();
        let (Some(a), Some(b)) = (born(&running), born(&entering)) else { return };
        if b <= a {
            return;
        }
        let i = Inputs { harness_id: "lead0001".into(), child: "1".into(), ..inputs_at(&dir) };
        match super::delegation(&i) {
            super::Delegation::Delegated(p) => assert_eq!(key(&p), "bbbb0001"),
            _ => panic!("the narrowed scan did not answer a child"),
        }
        assert_eq!(super::scan_newest_first(&i).iter().map(|p| key(p)).collect::<Vec<_>>(), ["bbbb0001", "aaaa0001"]);
    }

    // spec: drift-kit/SPEC.md §The compaction census — the record's recognition and its fields
    #[test]
    fn the_reader_takes_each_compaction_in_order_with_its_line() {
        let body = [
            r#"{"type":"system","subtype":"compact_boundary","timestamp":"2026-11-26T08:37:00Z","compactMetadata":{"trigger":"auto","preTokens":167215,"postTokens":25802}}"#,
            r#"{"type":"system","subtype":"other","content":"compact_boundary"}"#,
            r#"{"type":"system","subtype":"compact_boundary"#,
            r#"{"type":"system","subtype":"compact_boundary","timestamp":"x","compactMetadata":{"trigger":"manual","preTokens":"12","postTokens":7}}"#,
            r#"{"type":"system","subtype":"compact_boundary"}"#,
            r#"{"type":"system","subtype":"compact_boundary","compactMetadata":{"trigger":"overflow"}}"#,
            r#"{"type":"system","subtype":"compact_boundary","compactMetadata":{"trigger":"Auto Now","preTokens":1.5}}"#,
        ]
        .join("\n");
        let c = |line, date: Option<&str>, trigger: &str, pre, post| Compaction {
            line,
            date: date.map(str::to_string),
            trigger: trigger.to_string(),
            pre,
            post,
            wait: None,
            prepared: None,
        };
        assert_eq!(
            compactions(&body),
            vec![
                c(0, Some("2026-11-26"), "auto", Some(167215), Some(25802)),
                c(3, None, "manual", None, Some(7)),
                c(4, None, "-", None, None),
                c(5, None, "overflow", None, None),
                c(6, None, "?", None, None),
            ]
        );
    }

    // spec: drift-kit/SPEC.md §The compaction census — a recorded 0 is 0, and a field absent or of
    // another type is unread
    #[test]
    fn the_wait_and_the_prepared_flag_are_read_only_off_their_own_types() {
        let read = |meta: &str| {
            let c = compactions(&format!(r#"{{"type":"system","subtype":"compact_boundary","compactMetadata":{{{}}}}}"#, meta));
            (c[0].wait, c[0].prepared)
        };
        assert_eq!(read(r#""durationMs":0,"precomputed":true"#), (Some(0), Some(true)));
        assert_eq!(read(r#""durationMs":4200,"precomputed":false"#), (Some(4200), Some(false)));
        assert_eq!(read(r#""durationMs":"4200","precomputed":"true""#), (None, None));
        assert_eq!(read(r#""durationMs":1.5,"precomputed":1"#), (None, None));
        assert_eq!(read(""), (None, None));
    }

    // spec: drift-kit/SPEC.md §The compaction census — Between two compactions
    #[test]
    fn a_compaction_reads_its_first_flagged_record_and_its_turns_up_to_the_next() {
        let boundary = r#"{"type":"system","subtype":"compact_boundary"}"#;
        let flagged = |content: &str| format!(r#"{{"type":"user","isCompactSummary":true,"message":{{"content":{}}}}}"#, content);
        let turn = |id: &str| format!(r#"{{"type":"assistant","message":{{"id":"{}","usage":{{"input_tokens":1}}}}}}"#, id);
        let read = |records: &[String]| {
            let body = records.join("\n");
            between(&body, &compactions(&body))
        };
        let b = |summary, turns| Between { summary, turns };

        let other = r#"{"type":"user","isCompactSummary":false,"message":{"content":"isCompactSummary"}}"#.to_string();
        let no_usage = r#"{"type":"assistant","message":{"id":"m9"}}"#.to_string();
        assert_eq!(
            read(&[
                flagged(r#""before any""#),
                turn("m0"),
                boundary.to_string(),
                other.clone(),
                flagged(r#""é✓z""#),
                turn("m1"),
                turn("m1"),
                no_usage,
                flagged(r#""a later one""#),
                turn("m2"),
                boundary.to_string(),
                turn("m3"),
                turn("m1"),
                boundary.to_string(),
                flagged(r#"[{"type":"text","text":"an array"}]"#),
                flagged(r#""never stands in""#),
                turn("m4"),
            ]),
            vec![b(Some(3), 2), b(None, 2), b(None, 1)]
        );
        assert_eq!(read(&[boundary.to_string(), flagged(r#""""#)]), vec![b(Some(0), 0)]);
        assert_eq!(read(&[boundary.to_string(), other]), vec![b(None, 0)]);
        assert_eq!(read(&[boundary.to_string()]), vec![b(None, 0)]);
        assert_eq!(read(&[turn("m1")]), vec![]);
    }

    // spec: lifecycle-kit/SPEC.md §bin/session-id.sh — a reader spelling `HOME` itself misses the
    // harness's home on Windows, so every reader names `HOME_VAR`
    #[test]
    fn no_reader_spells_the_home_variable_itself() {
        let _knobs = crate::knobenv::lock();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = crate::walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate's sources");
        assert!(!files.is_empty(), "no crate source found to scan");
        let hits: Vec<_> = files
            .iter()
            .filter(|f| std::fs::read_to_string(f).is_ok_and(|s| s.contains("var(\"HOME\")")))
            .collect();
        assert!(hits.is_empty(), "{:?}", hits);
    }

    // spec: lifecycle-kit/SPEC.md §bin/session-id.sh — each case is a spelling the harness was seen
    // to create: the Linux root from an unauthenticated run, the Windows one from the CI probe of
    // a checkout at `D:\a\checkwright\checkwright`
    #[test]
    fn the_slug_is_the_harness_encoder() {
        assert_eq!(slug("/srv/my_proj dir.x"), "-srv-my-proj-dir-x");
        assert_eq!(slug("D:/a/checkwright/checkwright"), "D--a-checkwright-checkwright");
        assert_eq!(slug(r"D:\a\checkwright\checkwright"), "D--a-checkwright-checkwright");
        assert_eq!(slug("/x/\u{1F600}y"), "-x---y");
    }

    // spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the suffix is the harness's own expression,
    // evaluated with `node -e 'function fQ(t){let e=0;for(let n=0;n<t.length;n++)e=(e<<5)-e+t.charCodeAt(n)|0;return e}console.log(Math.abs(fQ("/"+"a".repeat(259))).toString(36))'`
    #[test]
    fn a_slug_past_the_cap_is_cut_and_hash_suffixed() {
        let path = format!("/{}", "a".repeat(259));
        assert_eq!(slug(&path), format!("-{}-z255qm", "a".repeat(199)));
    }

    // spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the basename under either separator, so a
    // Windows transcript path keys by its file name rather than its drive
    #[test]
    fn a_key_takes_the_basename_under_either_separator() {
        assert_eq!(key("/s/lead/subagents/agent-abcdef1234.jsonl"), "abcdef12");
        assert_eq!(key(r"C:\s\lead\subagents\agent-abcdef1234.jsonl"), "abcdef12");
        assert_eq!(key("0123456789ab"), "01234567");
    }
}
