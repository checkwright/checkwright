// spec: lifecycle-kit/SPEC.md §The peer request channel — the four arms over one channel directory:
// the peer's filing and ready notice, the receiver's list and reply, one writer per file.
use crate::exit::Fault;
use std::path::{Path, PathBuf};

pub const KNOBS: &[&str] = &[KNOB];

const KNOB: &str = "LIFECYCLE_KIT_PEER_CHANNEL";

pub const FILE_USAGE: &str = "usage: --emit peer-file <peer> [--re <id>]\n  files the request on standard input — its ## need, ## repro, ## wanted and ## evidence sections — to the peer channel and prints its id; --re names the asked request it answers";

pub const REPLY_USAGE: &str = "usage: --emit peer-reply <id> filed <slug>\n       --emit peer-reply <id> refused \"<reason>\"\n       --emit peer-reply <id> asked \"<question>\"\n       --emit peer-reply <id> landed [<commit> [<note>]]\n       --emit peer-reply --landed <slug> [<commit> [<note>]]\n       --emit peer-reply --shipped <ref>\n  appends a state change to a request's reply, or moves every request the bulk form matches";

pub const READY_USAGE: &str = "usage: --emit peer-ready <peer> [--repo <dir>]\n  prints one line per request <peer> filed that shipped in a release not shown adopted — in this binary, or in the checkout <dir> by ancestry — and one per question asked of <peer> no follow-up answers";

const REQUEST_HEAD: &str = "# peer-request v1";
const REPLY_HEAD: &str = "# peer-reply v1";
const REQUEST_HEAD_V2: &str = "# peer-request v2";
const REPLY_HEAD_V2: &str = "# peer-reply v2";
const REQUEST_KIND: &str = "# peer-request v";
const REPLY_KIND: &str = "# peer-reply v";
// spec: lifecycle-kit/SPEC.md §The peer request channel — this revision's reader reads up to `v2`
const READS: u32 = 2;
const SECTIONS: [&str; 4] = ["need", "repro", "wanted", "evidence"];
const ID_LINE: &str = "id: ";

// spec: lifecycle-kit/SPEC.md §The peer request channel — `r<YYYYMMDD>-<8 hex>`
fn is_id(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 18
        && b[0] == b'r'
        && b[1..9].iter().all(u8::is_ascii_digit)
        && b[9] == b'-'
        && b[10..].iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
}

fn utc_now() -> String {
    crate::hook::utc_stamp(super::kpi::now_epoch())
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a fence opens on three or more backticks
// or tildes after leading spaces and closes on at least as many of the same character
fn fence(line: &str) -> Option<(u8, usize)> {
    let t = line.trim_start_matches(' ');
    let c = *t.as_bytes().first()?;
    if c != b'`' && c != b'~' {
        return None;
    }
    let n = t.bytes().take_while(|b| *b == c).count();
    (n >= 3).then_some((c, n))
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the four sections in order, each body not
// blank, a `## ` line inside fenced code body text, and nothing but blank lines before the first
fn sections(lines: &[&str]) -> Result<Vec<String>, String> {
    let mut bodies: Vec<String> = Vec::new();
    let mut open: Option<(u8, usize)> = None;
    for line in lines {
        if let Some((c, n)) = open {
            if fence(line).is_some_and(|(d, m)| d == c && m >= n) {
                open = None;
            }
        } else if let Some(f) = fence(line) {
            open = Some(f);
        } else if let Some(name) = line.strip_prefix("## ") {
            let name = name.trim();
            match SECTIONS.get(bodies.len()) {
                None => return Err(format!("a fifth section, `## {}`, follows `## evidence`", name)),
                Some(want) if *want != name => {
                    return Err(format!("`## {}` stands where `## {}` belongs", name, want));
                }
                Some(_) => {}
            }
            bodies.push(String::new());
            continue;
        }
        match bodies.last_mut() {
            Some(b) => {
                b.push_str(line);
                b.push('\n');
            }
            None if line.trim().is_empty() => {}
            None => return Err("text stands before `## need`".to_string()),
        }
    }
    if let Some(missing) = SECTIONS.get(bodies.len()) {
        return Err(format!("`## {}` is missing", missing));
    }
    if let Some(i) = bodies.iter().position(|b| b.trim().is_empty()) {
        return Err(format!("`## {}` has a blank body", SECTIONS[i]));
    }
    if first_line(&bodies[0]).contains('\t') {
        return Err("the first line of `## need` holds a tab, which would split peer-list's row".to_string());
    }
    Ok(bodies)
}

fn first_line(body: &str) -> String {
    body.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default().to_string()
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the id hashes the file's bytes with the id
// line read as `id: `, so it is computed before the id exists and checked after
fn id_of(day: &str, bytes_with_blank_id: &[u8]) -> String {
    format!("r{}-{}", day.replace('-', ""), &crate::sha256::hex(bytes_with_blank_id)[..8])
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a header is `<kind>v<N>`, `<N>` a decimal
// integer from 1 with no leading zero; anything else is malformed
fn header_version(line: &str, kind: &str) -> Result<u32, String> {
    let n = line.strip_prefix(kind).filter(|n| !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()));
    n.and_then(|n| n.parse().ok()).ok_or_else(|| format!("line 1 is not `{}<N>`, <N> a version from 1", kind))
}

fn first_line_of(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == b'\n').unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim_end_matches('\r').to_string()
}

#[derive(Debug, PartialEq)]
struct Request {
    id: String,
    from: String,
    filed: String,
    re: Option<String>,
    need: String,
}

fn parse_request(id: &str, bytes: &[u8]) -> Result<Request, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "it is not UTF-8".to_string())?;
    let lines: Vec<&str> = text.lines().collect();
    let version = header_version(lines.first().copied().unwrap_or_default(), REQUEST_KIND)?;
    if version > READS {
        return Err(format!("it is v{}, and this reader reads up to v{}", version, READS));
    }
    let field = |i: usize, key: &str| -> Result<&str, String> {
        lines
            .get(i)
            .and_then(|l| l.strip_prefix(key))
            .ok_or_else(|| format!("line {} is not `{}<value>`", i + 1, key))
    };
    let named = field(1, ID_LINE)?;
    let from = field(2, "from: ")?;
    let filed = field(3, "filed: ")?;
    if named != id {
        return Err(format!("its id line names {}, not the file's own id", named));
    }
    if !crate::queue::is_slug(from) {
        return Err(format!("from: '{}' is outside [a-z0-9][a-z0-9-]*", from));
    }
    if !crate::release_body::is_instant(filed) {
        return Err(format!("filed: '{}' is not a UTC time in YYYY-MM-DDTHH:MM:SSZ", filed));
    }
    let start = text.find('\n').map(|i| i + 1).unwrap_or(text.len());
    let blank: Vec<u8> = [&bytes[..start], ID_LINE.as_bytes(), &bytes[start + ID_LINE.len() + id.len()..]].concat();
    if id_of(&filed[..10], &blank) != id {
        return Err("its id is not the filing date and hash of its bytes, so it was edited after filing".to_string());
    }
    // spec: lifecycle-kit/SPEC.md §The peer request channel — an optional `re: <id>` line, on a `v2`
    // request only, inside the hashed bytes
    let re = match lines.get(4).and_then(|l| l.strip_prefix("re: ")) {
        Some(_) if version < 2 => return Err(format!("a `re:` line stands under `{}`", REQUEST_HEAD)),
        Some(r) if !is_id(r) => return Err(format!("re: '{}' is not a request id", r)),
        Some(r) => Some(r.to_string()),
        None => None,
    };
    let bodies = sections(&lines[4 + usize::from(re.is_some())..])?;
    Ok(Request { id: id.to_string(), from: from.to_string(), filed: filed.to_string(), re, need: first_line(&bodies[0]) })
}

#[derive(Debug, Clone, PartialEq)]
struct Landing {
    commit: String,
    note: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    Received,
    Filed(String),
    Refused(String),
    Asked(String),
    Landed(Option<Landing>),
    Shipped(String),
}

impl State {
    fn wire(&self) -> String {
        match self {
            State::Received => "received".to_string(),
            State::Filed(s) => format!("filed {}", s),
            State::Refused(r) => format!("refused {}", r),
            State::Asked(q) => format!("asked {}", q),
            State::Landed(None) => "landed".to_string(),
            State::Landed(Some(Landing { commit, note: None })) => format!("landed {}", commit),
            State::Landed(Some(Landing { commit, note: Some(n) })) => format!("landed {} {}", commit, n),
            State::Shipped(t) => format!("shipped {}", t),
        }
    }

    fn parse(s: &str) -> Option<State> {
        let (word, operand) = s.split_once(' ').unwrap_or((s, ""));
        match (word, operand) {
            ("filed", o) if crate::queue::is_slug(o) => Some(State::Filed(o.to_string())),
            ("refused", o) if is_prose(o) => Some(State::Refused(o.to_string())),
            ("asked", o) if is_prose(o) => Some(State::Asked(o.to_string())),
            ("landed", "") => Some(State::Landed(None)),
            ("landed", o) => match o.split(' ').collect::<Vec<_>>()[..] {
                [c] if is_commit(c) => Some(State::Landed(Some(Landing { commit: c.to_string(), note: None }))),
                [c, n] if is_commit(c) && is_tag(n) => {
                    Some(State::Landed(Some(Landing { commit: c.to_string(), note: Some(n.to_string()) })))
                }
                _ => None,
            },
            ("shipped", o) if is_tag(o) => Some(State::Shipped(o.to_string())),
            _ => None,
        }
    }
}

fn is_prose(o: &str) -> bool {
    !o.trim().is_empty() && !o.contains('\t')
}

fn is_tag(t: &str) -> bool {
    !t.is_empty() && !t.chars().any(char::is_whitespace)
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a token of 40 or 64 lowercase hex digits is
// a commit id, and any other token is a tag
fn is_commit(t: &str) -> bool {
    (t.len() == 40 || t.len() == 64) && t.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the legal moves; `refused` and `shipped`
// are final
fn legal(from: &State, to: &State) -> bool {
    matches!(
        (from, to),
        (State::Received, State::Filed(_) | State::Refused(_) | State::Asked(_))
            | (State::Filed(_), State::Filed(_) | State::Asked(_) | State::Landed(_))
            | (State::Asked(_), State::Filed(_) | State::Refused(_) | State::Asked(_))
            | (State::Landed(_), State::Shipped(_))
    )
}

#[derive(Debug, Default, PartialEq)]
struct Reply {
    last: Option<(String, State)>,
    note: Option<String>,
    asked: usize,
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a request's state is its last reply line,
// and its date that line's; a request with no line past the header is received. `v2` moves read
// under either header; the last `landed` line's note and the count of `asked` lines ride beside it
fn parse_reply(text: &str) -> Result<Reply, String> {
    let mut lines = text.lines();
    let version = header_version(lines.next().unwrap_or_default(), REPLY_KIND)?;
    if version > READS {
        return Err(format!("it is v{}, and this reader reads up to v{}", version, READS));
    }
    let mut reply = Reply::default();
    for (n, line) in lines.enumerate() {
        let parsed = line
            .split_once(' ')
            .filter(|(d, _)| super::kpi::is_iso_day(d))
            .and_then(|(d, s)| State::parse(s).filter(|s| *s != State::Received).map(|s| (d.to_string(), s)));
        match parsed {
            Some((d, s)) => {
                match &s {
                    State::Asked(_) => reply.asked += 1,
                    State::Landed(l) => reply.note = l.as_ref().and_then(|l| l.note.clone()),
                    _ => {}
                }
                reply.last = Some((d, s));
            }
            None => return Err(format!("line {} is not `<YYYY-MM-DD> <state>`: {}", n + 2, line)),
        }
    }
    Ok(reply)
}

struct Entry {
    request: Request,
    date: String,
    state: State,
    note: Option<String>,
    asked: usize,
    reply: PathBuf,
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a file naming a version above the reader's
// is skipped and named in one standard-error line, and its request with it
#[derive(Debug, PartialEq)]
struct Skip {
    id: String,
    file: String,
    version: u32,
}

impl Skip {
    fn line(&self) -> String {
        format!("{}: v{}, this reader reads up to v{}", self.file, self.version, READS)
    }
}

struct Channel {
    entries: Vec<Entry>,
    skipped: Vec<Skip>,
}

impl Channel {
    fn refuse_skipped(&self, id: &str) -> Result<(), Fault> {
        match self.skipped.iter().find(|s| s.id == id) {
            Some(s) => Err(Fault::refused(format!(
                "request {} is skipped: {} — upgrade this binary to read it, or move the file aside",
                id,
                s.line()
            ))),
            None => Ok(()),
        }
    }
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the channel value is refused when relative,
// missing, not a directory, or inside a git work tree; unset is `None`
fn channel() -> Result<Option<PathBuf>, Fault> {
    let value = crate::walk::knob_scalar(KNOB).map_err(Fault::refused)?;
    if value.is_empty() {
        return Ok(None);
    }
    let refuse = |why: &str| Err(Fault::refused(format!("{} is '{}', which {} — set it to an absolute directory outside every git work tree", KNOB, value, why)));
    if !crate::walk::host_absolute(&value) {
        return refuse("is relative");
    }
    let path = Path::new(&value);
    if !path.exists() {
        return refuse("does not exist");
    }
    if !path.is_dir() {
        return refuse("is not a directory");
    }
    match crate::walk::toplevel_in_opt(&value) {
        Ok(None) => {}
        Ok(Some(top)) => {
            return refuse(&format!("is inside the git work tree {}, where a commit could publish a request body", top));
        }
        Err(e) => return Err(Fault::tool(format!("{} is '{}', a directory git refuses: {}", KNOB, value, e))),
    }
    Ok(Some(path.to_path_buf()))
}

fn bound() -> Result<PathBuf, Fault> {
    channel()?.ok_or_else(|| Fault::refused(format!("{} is unset, so there is no channel to write — bind it to an absolute directory outside every git work tree", KNOB)))
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a skipped file is read no further than its
// first line, and a malformed header or a known version's broken body still refuses
fn scan(dir: &Path) -> Result<Channel, Fault> {
    let mut ids: Vec<String> = crate::walk::list_dir(dir)
        .map_err(Fault::input)?
        .into_iter()
        .filter(|(_, is_dir)| !is_dir)
        .filter_map(|(n, _)| n.strip_suffix(".md").filter(|s| is_id(s)).map(str::to_string))
        .collect();
    ids.sort_unstable();
    let mut channel = Channel { entries: Vec::new(), skipped: Vec::new() };
    let malformed = |path: &Path, e: String| Fault::input(format!("{} is malformed: {}", path.display(), e));
    for id in ids {
        let path = dir.join(format!("{}.md", id));
        let bytes = std::fs::read(&path).map_err(|e| Fault::input(format!("cannot read {}: {}", path.display(), e)))?;
        let version = header_version(&first_line_of(&bytes), REQUEST_KIND).map_err(|e| malformed(&path, e))?;
        if version > READS {
            channel.skipped.push(Skip { file: format!("{}.md", id), id, version });
            continue;
        }
        let request = parse_request(&id, &bytes).map_err(|e| malformed(&path, e))?;
        let reply = dir.join(format!("{}.reply", id));
        let read = match std::fs::read(&reply) {
            Ok(b) => {
                let version = header_version(&first_line_of(&b), REPLY_KIND).map_err(|e| malformed(&reply, e))?;
                if version > READS {
                    channel.skipped.push(Skip { file: format!("{}.reply", id), id, version });
                    continue;
                }
                parse_reply(&String::from_utf8_lossy(&b)).map_err(|e| malformed(&reply, e))?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Reply::default(),
            Err(e) => return Err(Fault::input(format!("cannot read {}: {}", reply.display(), e))),
        };
        let (date, state) = read.last.unwrap_or_else(|| (request.filed[..10].to_string(), State::Received));
        channel.entries.push(Entry { request, date, state, note: read.note, asked: read.asked, reply });
    }
    Ok(channel)
}

fn open(dir: &Path) -> Result<Channel, Fault> {
    let channel = scan(dir)?;
    for s in &channel.skipped {
        eprintln!("{}", s.line());
    }
    Ok(channel)
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the two peer arms run from any directory:
// with no repository they raise the tree-free mark, so only an absolute locator configures them
fn stand_free() -> Result<(), Fault> {
    if crate::walk::toplevel_opt().map_err(Fault::tool)?.is_none() {
        crate::hook::raise_tree_free();
    }
    Ok(())
}

fn stdin() -> Result<Vec<u8>, Fault> {
    use std::io::Read;
    let mut buf = Vec::new();
    std::io::stdin().read_to_end(&mut buf).map_err(|e| Fault::input(format!("cannot read standard input: {}", e)))?;
    Ok(buf)
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the header the filing arm stamps over the
// peer's sections, the id line blank for the hash; `v2` only on a request carrying a `re:` line
fn request_bytes(peer: &str, filed: &str, id: &str, re: Option<&str>, body: &str) -> Vec<u8> {
    let head = if re.is_some() { REQUEST_HEAD_V2 } else { REQUEST_HEAD };
    let re = re.map(|r| format!("re: {}\n", r)).unwrap_or_default();
    let mut out = format!("{}\n{}{}\nfrom: {}\nfiled: {}\n{}\n{}", head, ID_LINE, id, peer, filed, re, body);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.into_bytes()
}

pub fn file(args: &[String]) -> Result<String, Fault> {
    file_with(args, stdin, utc_now)
}

fn file_with(
    args: &[String],
    read: impl FnOnce() -> Result<Vec<u8>, Fault>,
    now: impl FnOnce() -> String,
) -> Result<String, Fault> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let (peer, re) = match a[..] {
        [peer] => (peer, None),
        [peer, "--re", id] if is_id(id) => (peer, Some(id)),
        [_, "--re", id] => {
            return Err(Fault::usage(format!("--re '{}' is not a request id, r<YYYYMMDD>-<8 hex>\n{}", id, FILE_USAGE)));
        }
        _ => return Err(Fault::usage(FILE_USAGE)),
    };
    if !crate::queue::is_slug(peer) {
        return Err(Fault::usage(format!("the peer '{}' is outside [a-z0-9][a-z0-9-]*\n{}", peer, FILE_USAGE)));
    }
    stand_free()?;
    let dir = bound()?;
    let raw = read()?;
    let body = std::str::from_utf8(&raw).map_err(|_| Fault::input("standard input is not UTF-8"))?;
    sections(&body.lines().collect::<Vec<_>>()).map_err(|e| Fault::input(format!("the request is malformed: {}", e)))?;
    let filed = now();
    let id = id_of(&filed[..10], &request_bytes(peer, &filed, "", re, body));
    if let Some(re) = re {
        let target = dir.join(format!("{}.md", id));
        if std::fs::symlink_metadata(&target).is_ok() {
            return Err(filed_already(&target, &id));
        }
        answered_by(&open(&dir)?, &dir, re, peer)?;
    }
    create_exclusive(&dir, &id, &request_bytes(peer, &filed, &id, re, body))?;
    Ok(format!("{}\n", id))
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the follow-ups naming a request, its own
// peer's, the one count the filing check and the asked notice both take
fn follow_ups(entries: &[Entry], e: &Entry) -> usize {
    entries
        .iter()
        .filter(|f| f.request.from == e.request.from && f.request.re.as_deref() == Some(e.request.id.as_str()))
        .count()
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — `--re` names a request in the channel that
// the same peer filed and that holds an open question, and one the reader skips is refused naming its file
fn answered_by(channel: &Channel, dir: &Path, re: &str, peer: &str) -> Result<(), Fault> {
    channel.refuse_skipped(re)?;
    let e = channel
        .entries
        .iter()
        .find(|e| e.request.id == re)
        .ok_or_else(|| Fault::refused(format!("--re {}: no request {} is in the channel {}", re, re, dir.display())))?;
    if e.request.from != peer {
        return Err(Fault::refused(format!(
            "--re {}: another peer filed request {}, so {} cannot answer it",
            re, re, peer
        )));
    }
    let answers = follow_ups(&channel.entries, e);
    if !matches!(e.state, State::Asked(_)) || answers >= e.asked {
        let state = e.state.wire();
        return Err(Fault::refused(format!(
            "--re {}: request {} is {}, with {} follow-up(s) to {} `asked` line(s), so it holds no open question — file the answer without --re",
            re,
            re,
            state.split(' ').next().unwrap_or_default(),
            answers,
            e.asked
        )));
    }
    Ok(())
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a linked temporary file, so a collision
// refuses rather than overwrites, still where it lands after the pre-check; the temporary is installer/SPEC.md §The install boundary's exclusive create, never written through
fn create_exclusive(dir: &Path, id: &str, bytes: &[u8]) -> Result<(), Fault> {
    let target = dir.join(format!("{}.md", id));
    let tmp = dir.join(format!(".{}.{}.tmp", id, std::process::id()));
    let tmp = crate::install::stage_at(tmp, |f| std::io::Write::write_all(f, bytes)).map_err(Fault::tool)?;
    let linked = std::fs::hard_link(&tmp, &target);
    let _ = std::fs::remove_file(&tmp);
    match linked {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(filed_already(&target, id)),
        Err(e) => Err(Fault::tool(format!("cannot create {}: {}", target.display(), e))),
    }
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the collision, the one refusal that
// prints, the existing id alone; the pre-check and the link both return it
fn filed_already(target: &Path, id: &str) -> Fault {
    Fault::refused(format!(
        "{} already exists, as the same ask filed in the same second does, so the ask is filed already as {}",
        target.display(),
        id
    ))
    .with_stdout(id)
}

fn row(e: &Entry) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\n",
        e.request.id,
        e.request.from,
        e.date,
        e.state.wire(),
        e.request.need,
        e.request.re.as_deref().unwrap_or("-")
    )
}

pub fn list(_args: &[String]) -> Result<String, Fault> {
    let Some(dir) = channel()? else { return Ok(String::new()) };
    Ok(open(&dir)?.entries.iter().map(row).collect())
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the first move writes the reply's header,
// `v2` when it is `asked`; a later move appends under the header the reply already has
fn append(e: &Entry, to: &State) -> Result<String, Fault> {
    use std::io::Write;
    let line = format!("{} {}\n", &utc_now()[..10], to.wire());
    let fresh = !e.reply.exists();
    let head = if matches!(to, State::Asked(_)) { REPLY_HEAD_V2 } else { REPLY_HEAD };
    let text = if fresh { format!("{}\n{}", head, line) } else { line };
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&e.reply)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|err| Fault::tool(format!("cannot append to {}: {}", e.reply.display(), err)))?;
    Ok(format!("{} {}\n", e.request.id, to.wire()))
}

type Given<'a> = Option<(&'a str, Option<&'a str>)>;

fn given<'a>(rest: &[&'a str]) -> Option<Given<'a>> {
    let rev = |r: &str| is_tag(r) && !r.starts_with('-');
    match *rest {
        [] => Some(None),
        [c] if rev(c) => Some(Some((c, None))),
        [c, n] if rev(c) && is_tag(n) => Some(Some((c, Some(n)))),
        _ => None,
    }
}

enum Move<'a> {
    One(&'a str, State, Given<'a>),
    Landed(&'a str, Given<'a>),
    Shipped(&'a str),
}

fn git_in(top: &str, args: &[&str]) -> Result<crate::proc::Completed, Fault> {
    let mut argv = vec!["-C", top];
    argv.extend(args);
    crate::proc::run(&crate::programs::GIT, &argv).map_err(Fault::tool)
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — ancestry by `git merge-base --is-ancestor`,
// whose 1 is "not contained" and whose every other failure is git's to report
fn is_ancestor(top: &str, commit: &str, of: &str) -> Result<bool, Fault> {
    let c = git_in(top, &["merge-base", "--is-ancestor", commit, of])?;
    match c.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(Fault::tool(
            c.failure_report().map_or_else(|| "git merge-base failed".to_string(), |r| format!("git merge-base failed: {}", r)),
        )),
    }
}

fn receiver() -> Result<Option<String>, Fault> {
    crate::walk::toplevel_opt().map_err(Fault::tool)
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — a `landed` commit is any revision the
// receiving tree resolves, written as its full id, and its note a file at that commit; nothing is
// resolved where no commit is given
fn landing(given: Given, tree: impl FnOnce() -> Result<Option<String>, Fault>) -> Result<Option<Landing>, Fault> {
    let Some((rev, note)) = given else { return Ok(None) };
    let Some(top) = tree()? else {
        return Err(Fault::refused(format!("not in a git repository, so the commit '{}' resolves to nothing — run it in the receiving tree", rev)));
    };
    let commit = crate::since_base::commit_of(&top, rev)?
        .ok_or_else(|| Fault::refused(format!("'{}' resolves to no commit in {} — give a commit carrying the change", rev, top)))?;
    if let Some(n) = note {
        let no_file = || {
            Fault::refused(format!("the install note '{}' names no file at {} — give its path from the repository root", n, commit))
        };
        let object = crate::since_base::object_of(&top, &format!("{}:{}", commit, n))?.ok_or_else(no_file)?;
        let kind = git_in(&top, &["cat-file", "-t", &object])?;
        let kind = kind.stdout().ok_or_else(|| {
            Fault::tool(kind.failure_report().map_or_else(|| "git cat-file failed".to_string(), |r| format!("git cat-file failed: {}", r)))
        })?;
        if String::from_utf8_lossy(kind).trim() != "blob" {
            return Err(no_file());
        }
    }
    Ok(Some(Landing { commit, note: note.map(str::to_string) }))
}

pub fn reply(args: &[String]) -> Result<String, Fault> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let tabbed = |what: &str| {
        Fault::usage(format!(
            "the {} holds a tab, which would split peer-list's row — give one line of prose with no tab",
            what
        ))
    };
    let prose = |p: &str| !p.trim().is_empty() && !p.contains('\n');
    let mv = match a.as_slice() {
        ["--landed", slug, rest @ ..] if crate::queue::is_slug(slug) => given(rest).map(|g| Move::Landed(slug, g)),
        ["--shipped", r] if is_tag(r) && !r.starts_with('-') => Some(Move::Shipped(r)),
        [id, "filed", slug] if crate::queue::is_slug(slug) => Some(Move::One(id, State::Filed(slug.to_string()), None)),
        [_, "refused", reason] if reason.contains('\t') => return Err(tabbed("reason")),
        [_, "asked", question] if question.contains('\t') => return Err(tabbed("question")),
        [id, "refused", reason] if prose(reason) => Some(Move::One(id, State::Refused(reason.to_string()), None)),
        [id, "asked", question] if prose(question) => Some(Move::One(id, State::Asked(question.to_string()), None)),
        [id, "landed", rest @ ..] => given(rest).map(|g| Move::One(id, State::Landed(None), g)),
        _ => None,
    };
    let Some(mv) = mv else { return Err(Fault::usage(REPLY_USAGE)) };
    // spec: lifecycle-kit/SPEC.md §The peer request channel — an unbound channel holds no request for a
    // bulk form to move, while a targeted move names one and refuses
    let dir = match mv {
        Move::One(..) => bound()?,
        _ => match channel()? {
            Some(dir) => dir,
            None => return Ok(String::new()),
        },
    };
    let ch = open(&dir)?;
    match mv {
        Move::Landed(slug, g) => {
            let matched: Vec<&Entry> = ch.entries.iter().filter(|e| e.state == State::Filed(slug.to_string())).collect();
            if matched.is_empty() {
                return Ok(String::new());
            }
            let to = State::Landed(landing(g, receiver)?);
            matched.into_iter().map(|e| append(e, &to)).collect()
        }
        Move::Shipped(r) => shipped(&ch.entries, r, receiver),
        Move::One(id, to, g) => {
            ch.refuse_skipped(id)?;
            let e = ch
                .entries
                .iter()
                .find(|e| e.request.id == id)
                .ok_or_else(|| Fault::refused(format!("no request {} is in the channel {}", id, dir.display())))?;
            if !legal(&e.state, &to) {
                return Err(Fault::refused(format!(
                    "request {} is {}, and the move to {} is not legal",
                    id,
                    e.state.wire(),
                    to.wire()
                )));
            }
            let to = if let State::Landed(_) = to { State::Landed(landing(g, receiver)?) } else { to };
            append(e, &to)
        }
    }
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — `--shipped` moves a bare `landed` as before
// and one carrying a commit only when `<ref>` contains it; `<ref>` is written as given when it is a
// tag, else as the commit it resolves to, and resolving to none refuses only while a commit needs it
fn shipped(entries: &[Entry], r: &str, tree: impl FnOnce() -> Result<Option<String>, Fault>) -> Result<String, Fault> {
    let landed: Vec<&Entry> = entries.iter().filter(|e| matches!(e.state, State::Landed(_))).collect();
    if landed.is_empty() {
        return Ok(String::new());
    }
    let carrier = landed.iter().find_map(|e| match &e.state {
        State::Landed(Some(l)) => Some((e.request.id.as_str(), l.commit.as_str())),
        _ => None,
    });
    let top = tree()?;
    let target = match &top {
        Some(top) => crate::since_base::commit_of(top, r)?,
        None => None,
    };
    let tag = match &top {
        Some(top) => crate::since_base::object_of(top, &format!("refs/tags/{}", r))?.is_some(),
        None => false,
    };
    let written = match (&target, tag) {
        (Some(c), false) => c.clone(),
        _ => r.to_string(),
    };
    if let (Some((id, commit)), None) = (carrier, &target) {
        return Err(Fault::refused(format!(
            "'{}' resolves to no commit in the receiving tree, and request {} landed at {} — give the release's tag or commit",
            r, id, commit
        )));
    }
    let mut moving = Vec::new();
    for e in landed {
        let contained = match (&e.state, &top, &target) {
            (State::Landed(Some(l)), Some(top), Some(t)) => is_ancestor(top, &l.commit, t)?,
            _ => true,
        };
        if contained {
            moving.push(e);
        }
    }
    let to = State::Shipped(written);
    moving.into_iter().map(|e| append(e, &to)).collect()
}

fn version(v: &str) -> Option<(u64, u64, u64)> {
    let mut parts = v.strip_prefix('v').unwrap_or(v).split('.');
    let mut field = || parts.next().filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))?.parse().ok();
    let triple = (field()?, field()?, field()?);
    parts.next().is_none().then_some(triple)
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — the stamp the notice prints where `tag` is
// a later release than the binary's, `unknown` where either side does not parse, none where adopted
fn unadopted(tag: &str, stamp: &str) -> Option<String> {
    let base = if crate::release_stamp::has_distance(stamp) { stamp.rsplitn(3, '-').nth(2).unwrap_or(stamp) } else { stamp };
    match (version(tag), version(base)) {
        (Some(t), Some(s)) => (t > s).then(|| stamp.to_string()),
        _ => Some("unknown".to_string()),
    }
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — what a shipped ref is compared against: the
// running binary's stamp, or with `--repo` the peer's checkout of the receiver's product by ancestry
enum Against {
    Binary(String),
    Checkout { dir: String, top: String, head: Option<String> },
}

impl Against {
    fn unadopted(&self, r: &str) -> Result<Option<String>, Fault> {
        match self {
            Against::Binary(stamp) => {
                let shown = if is_commit(r) { Some("unknown".to_string()) } else { unadopted(r, stamp) };
                Ok(shown.map(|s| format!("this binary ({})", s)))
            }
            Against::Checkout { dir, top, head } => {
                let resolved = match head {
                    Some(h) => crate::since_base::commit_of(top, r)?.map(|c| (c, h)),
                    None => None,
                };
                match resolved {
                    Some((c, h)) => Ok((!is_ancestor(top, &c, h)?).then(|| format!("{} ({})", dir, h))),
                    None => Ok(Some(format!("{} (unknown)", dir))),
                }
            }
        }
    }

    fn checkout(dir: &str) -> Result<Against, Fault> {
        let none = || Fault::refused(format!("--repo '{}' is no git repository — name your checkout of the receiver's product", dir));
        if !Path::new(dir).is_dir() {
            return Err(none());
        }
        let top = crate::walk::toplevel_in_opt(dir)
            .map_err(|e| Fault::tool(format!("--repo '{}' is a directory git refuses: {}", dir, e)))?
            .ok_or_else(none)?;
        let head = crate::since_base::commit_of(&top, "HEAD")?;
        Ok(Against::Checkout { dir: dir.to_string(), top, head })
    }
}

// spec: lifecycle-kit/SPEC.md §The peer request channel — an `asked` request prints while it holds an
// open question
fn notices(entries: &[Entry], peer: &str, against: impl Fn(&str) -> Result<Option<String>, Fault>) -> Result<String, Fault> {
    let mut out = String::new();
    for e in entries.iter().filter(|e| e.request.from == peer) {
        match &e.state {
            State::Shipped(r) => {
                if let Some(at) = against(r)? {
                    let note = e.note.as_ref().map(|n| format!(", install note {}", n)).unwrap_or_default();
                    out.push_str(&format!(
                        "peer request {} shipped in {}, not in {}{}: {}\n",
                        e.request.id, r, at, note, e.request.need
                    ));
                }
            }
            State::Asked(q) if follow_ups(entries, e) < e.asked => {
                out.push_str(&format!("peer request {} asked: {}\n", e.request.id, q));
            }
            _ => {}
        }
    }
    Ok(out)
}

pub fn ready(args: &[String]) -> Result<String, Fault> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let (peer, repo) = match a[..] {
        [peer] => (peer, None),
        [peer, "--repo", dir] if !dir.is_empty() => (peer, Some(dir)),
        _ => return Err(Fault::usage(READY_USAGE)),
    };
    if !crate::queue::is_slug(peer) {
        return Err(Fault::usage(format!("the peer '{}' is outside [a-z0-9][a-z0-9-]*\n{}", peer, READY_USAGE)));
    }
    stand_free()?;
    let against = match repo {
        Some(dir) => Against::checkout(dir)?,
        None => Against::Binary(env!("CHECKWRIGHT_RELEASE").to_string()),
    };
    let Some(dir) = channel()? else { return Ok(String::new()) };
    notices(&open(&dir)?.entries, peer, |r| against.unadopted(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "## need\nthe gate refuses a path\n\n## repro\nrun it\n\n## wanted\nadmit it\n\n## evidence\nthe log\n";

    fn lines(s: &str) -> Vec<&str> {
        s.lines().collect()
    }

    fn filed(peer: &str, at: &str, body: &str) -> (String, Vec<u8>) {
        filed_re(peer, at, None, body)
    }

    fn filed_re(peer: &str, at: &str, re: Option<&str>, body: &str) -> (String, Vec<u8>) {
        let id = id_of(&at[..10], &request_bytes(peer, at, "", re, body));
        let bytes = request_bytes(peer, at, &id, re, body);
        (id, bytes)
    }

    const C40: &str = "0123456789abcdef0123456789abcdef01234567";

    fn landed(note: Option<&str>) -> State {
        State::Landed(Some(Landing { commit: C40.into(), note: note.map(String::from) }))
    }

    fn entry(id: &str, bytes: &[u8], state: State) -> Entry {
        Entry { request: parse_request(id, bytes).unwrap(), date: "2026-11-30".into(), state, note: None, asked: 0, reply: PathBuf::new() }
    }

    fn channel_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cw-peer-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the four sections in order, none blank,
    // and a `## ` line in a fence is body text
    #[test]
    fn the_section_grammar_names_each_defect() {
        assert_eq!(sections(&lines(BODY)).map(|b| first_line(&b[0])), Ok("the gate refuses a path".to_string()));
        let fenced = BODY.replace("run it\n", "```\n## not a heading\n```\n");
        assert!(sections(&lines(&fenced)).is_ok(), "a fenced heading split the section");
        let cases = [
            (BODY.replace("## repro", "## wanted"), "`## wanted` stands where `## repro` belongs"),
            (format!("{}## extra\nmore\n", BODY), "a fifth section, `## extra`"),
            (BODY.replace("## evidence\nthe log\n", ""), "`## evidence` is missing"),
            (BODY.replace("admit it", "  "), "`## wanted` has a blank body"),
            (format!("preamble\n{}", BODY), "text stands before `## need`"),
        ];
        for (text, want) in cases {
            let err = sections(&lines(&text)).expect_err(want);
            assert!(err.contains(want), "{:?} gave {}", want, err);
        }
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the id is the filing day and the hash of
    // the bytes with a blank id line, and a byte edited after filing is caught
    #[test]
    fn a_filed_request_parses_and_an_edit_after_filing_is_refused() {
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        assert!(is_id(&id) && id.starts_with("r20261124-"), "{}", id);
        let r = parse_request(&id, &bytes).expect("a filed request did not parse");
        assert_eq!((r.from.as_str(), r.need.as_str()), ("peer-a", "the gate refuses a path"));
        let edited = String::from_utf8(bytes.clone()).unwrap().replace("admit it", "admit all");
        assert!(parse_request(&id, edited.as_bytes()).unwrap_err().contains("edited after filing"));
        let (other, _) = filed("peer-a", "2026-11-24T10:20:31Z", BODY);
        assert_ne!(id, other, "two filings a second apart shared an id");
        assert!(parse_request("r20261124-00000000", &bytes).unwrap_err().contains("not the file's own id"));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the legal moves and nothing else
    #[test]
    fn only_the_legal_moves_are_admitted() {
        let f = || State::Filed("a".into());
        let x = || State::Refused("no".into());
        let s = || State::Shipped("v1.0.0".into());
        let q = || State::Asked("which path?".into());
        let l = || State::Landed(None);
        let legal_moves = [
            (State::Received, f()),
            (State::Received, x()),
            (State::Received, q()),
            (f(), f()),
            (f(), q()),
            (f(), l()),
            (f(), landed(Some("NOTE.md"))),
            (q(), f()),
            (q(), x()),
            (q(), q()),
            (l(), s()),
            (landed(None), s()),
        ];
        for (from, to) in legal_moves {
            assert!(legal(&from, &to), "{:?} -> {:?} was refused", from, to);
        }
        for (from, to) in [(State::Received, l()), (x(), f()), (s(), s()), (l(), f()), (f(), s()), (l(), q()), (q(), l()), (x(), q())] {
            assert!(!legal(&from, &to), "{:?} -> {:?} was admitted", from, to);
        }
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the last line is the state, and a line
    // outside the grammar is refused
    #[test]
    fn a_reply_reads_its_last_line() {
        let text = format!("{}\n2026-11-24 filed a-slug\n2026-11-25 landed\n", REPLY_HEAD);
        assert_eq!(parse_reply(&text).map(|r| r.last), Ok(Some(("2026-11-25".into(), State::Landed(None)))));
        assert_eq!(parse_reply(&format!("{}\n", REPLY_HEAD)), Ok(Reply::default()));
        assert!(parse_reply("2026-11-24 landed\n").is_err());
        assert!(parse_reply(&format!("{}\n2026-11-24 received\n", REPLY_HEAD)).is_err());
        assert!(parse_reply(&format!("{}\n2026-11-24 filed Bad_Slug\n", REPLY_HEAD)).is_err());
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a later release prints, the binary's own
    // or an earlier one does not, a distance suffix compares by its base, and an unparseable side is
    // `unknown`
    #[test]
    fn the_notice_compares_against_the_binary_stamp() {
        assert_eq!(unadopted("v0.37.0", "0.36.0"), Some("0.36.0".into()));
        assert_eq!(unadopted("v0.37.0", "0.36.0-6-gabc1234"), Some("0.36.0-6-gabc1234".into()));
        assert_eq!(unadopted("v0.36.0", "0.36.0-6-gabc1234"), None);
        assert_eq!(unadopted("0.35.9", "0.36.0"), None);
        assert_eq!(unadopted("v0.37.0", ""), Some("unknown".into()));
        assert_eq!(unadopted("v0.37.0-rc1", "0.36.0"), Some("unknown".into()));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the list row and the notice line
    #[test]
    fn the_row_and_the_notice_carry_their_fields() {
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        let e = |state: State| entry(&id, &bytes, state);
        assert_eq!(row(&e(State::Landed(None))), format!("{}\tpeer-a\t2026-11-30\tlanded\tthe gate refuses a path\t-\n", id));
        let shipped = [e(State::Shipped("v9.0.0".into()))];
        let binary = Against::Binary("0.36.0".into());
        assert_eq!(
            notices(&shipped, "peer-a", |r| binary.unadopted(r)),
            Ok(format!("peer request {} shipped in v9.0.0, not in this binary (0.36.0): the gate refuses a path\n", id))
        );
        assert_eq!(notices(&shipped, "peer-b", |r| binary.unadopted(r)), Ok(String::new()));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — arity and shape misuse is a usage
    // refusal before any channel is read
    #[test]
    fn misuse_is_refused_before_the_channel_is_read() {
        let _knobs = crate::knobenv::lock();
        let argv = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for a in [&[][..], &["Bad_Peer"][..], &["a", "b"][..]] {
            assert!(file(&argv(a)).is_err(), "{:?}", a);
            assert!(ready(&argv(a)).is_err(), "{:?}", a);
        }
        for a in [&[][..], &["r1", "filed"][..], &["r1", "refused", ""][..], &["--landed"][..], &["--shipped", "a b"][..], &["r1", "shipped", "v1"][..]] {
            assert_eq!(reply(&argv(a)), Err(Fault::usage(REPLY_USAGE)), "{:?}", a);
        }
        for a in [&["r1", "landed", "a", "b", "c"][..], &["--landed", "s", "-x"][..], &["r1", "asked", ""][..], &["r1", "landed", "c", "a note"][..]] {
            assert_eq!(reply(&argv(a)), Err(Fault::usage(REPLY_USAGE)), "{:?}", a);
        }
        for a in [&["peer-a", "--repo"][..], &["peer-a", "--re", "x"][..], &["peer-a", "--repo", ""][..]] {
            assert!(ready(&argv(a)).is_err(), "{:?}", a);
        }
        assert_eq!(file(&argv(&["peer-a", "--re", "x"])).map_err(|f| f.status()), Err(2));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a filing time with a multibyte character
    // across byte 10 is malformed, never a panic
    #[test]
    fn a_multibyte_filing_time_is_malformed() {
        let skewed = "2026-11-2é10:20:30Z";
        assert_eq!(skewed.len(), 20);
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        let text = String::from_utf8(bytes).unwrap().replace("2026-11-24T10:20:30Z", skewed);
        assert!(parse_request(&id, text.as_bytes()).unwrap_err().contains("is not a UTC time"));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a filing time is a real UTC instant, so an
    // out-of-range clock is malformed
    #[test]
    fn an_out_of_range_filing_time_is_malformed() {
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        let text = String::from_utf8(bytes).unwrap().replace("2026-11-24T10:20:30Z", "2026-11-24T99:20:30Z");
        assert!(parse_request(&id, text.as_bytes()).unwrap_err().contains("is not a UTC time"));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the need line and a refused reason carry
    // no tab, since peer-list prints both into a tab-separated row
    #[test]
    fn a_tab_is_refused_where_a_row_prints_it() {
        let _knobs = crate::knobenv::lock();
        let tabbed = BODY.replace("the gate refuses a path", "the gate\trefuses a path");
        assert!(sections(&lines(&tabbed)).unwrap_err().contains("holds a tab"));
        assert!(sections(&lines(&BODY.replace("run it", "run\tit"))).is_ok(), "a tab off the need line was refused");
        assert_eq!(State::parse("refused out\tof scope"), None);
        let argv = ["r20261124-00000000", "refused", "out\tof scope"].map(String::from);
        assert!(reply(&argv).unwrap_err().contains("holds a tab"));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the same ask from one peer in one second
    // hashes to one id, and the second filing refuses, leaving the first byte-identical
    #[test]
    fn a_same_second_refiling_collides_and_refuses() {
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        assert_eq!(filed("peer-a", "2026-11-24T10:20:30Z", BODY).0, id);
        let dir = std::env::temp_dir().join(format!("cw-peer-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = create_exclusive(&dir, &id, &bytes);
        let second = create_exclusive(&dir, &id, b"other");
        let kept = std::fs::read(dir.join(format!("{}.md", id)));
        let left = crate::walk::list_dir(&dir).map(|d| d.len());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(first, Ok(()));
        assert!(second.unwrap_err().contains("already exists"));
        assert_eq!(kept.unwrap(), bytes);
        assert_eq!(left.unwrap(), 1, "a temporary file was left behind");
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a collision is exit 2 with the existing
    // id alone on stdout, and every other refusal or error of the arm prints nothing there
    #[test]
    fn a_collision_is_exit_2_with_the_id_alone_on_stdout() {
        let env = crate::knobenv::lock();
        let dir = std::env::temp_dir().join(format!("cw-peer-collide-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        env.set(KNOB, &dir.display().to_string());
        let at = "2026-11-24T10:20:30Z";
        let peer = ["peer-a".to_string()];
        let body = || Ok(BODY.as_bytes().to_vec());
        let first = file_with(&peer, body, || at.to_string());
        let again = file_with(&peer, body, || at.to_string());
        let malformed = file_with(&peer, || Ok(b"no sections\n".to_vec()), || at.to_string());
        let outside = file_with(&["Bad_Peer".to_string()], body, || at.to_string());
        let (other_id, _) = filed("peer-a", "2026-11-24T10:20:31Z", BODY);
        std::fs::create_dir(dir.join(format!(".{}.{}.tmp", other_id, std::process::id()))).unwrap();
        let unwritable = file_with(&peer, body, || "2026-11-24T10:20:31Z".to_string());
        env.remove(KNOB);
        let unbound = file_with(&peer, body, || at.to_string());
        let _ = std::fs::remove_dir_all(&dir);
        let id = first.expect("the first filing was refused");
        let again = again.expect_err("the same ask in the same second filed twice");
        assert_eq!(again.status(), 2);
        assert_eq!(again.stdout.as_deref().map(|l| format!("{}\n", l)), Some(id), "stdout is the id and a newline");
        for (name, r, status) in [("unbound", unbound, 2), ("malformed", malformed, 3), ("outside", outside, 2), ("unwritable", unwritable, 3)] {
            let f = r.expect_err(name);
            assert_eq!((f.status(), f.stdout), (status, None), "{}: {}", name, f.message);
        }
    }

    // spec: installer/SPEC.md §The install boundary — a hard link, or a symbolic one on unix, at the
    // request's temporary is unlinked, the file it reaches left byte-identical, and the request filed
    #[test]
    fn a_link_at_the_request_temporary_is_never_written_through() {
        let dir = std::env::temp_dir().join(format!("cw-peer-tmplink-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let outside = dir.join("outside");
        std::fs::write(&outside, "not the channel's\n").unwrap();
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut plants: Vec<fn(&Path, &Path) -> std::io::Result<()>> = vec![|v, t| std::fs::hard_link(v, t)];
        #[cfg(unix)]
        plants.push(|v, t| std::os::unix::fs::symlink(v, t));
        for (i, plant) in plants.into_iter().enumerate() {
            let (id, bytes) = filed("peer-a", &format!("2026-11-24T10:20:3{}Z", i), BODY);
            let tmp = dir.join(format!(".{}.{}.tmp", id, std::process::id()));
            plant(&outside, &tmp).unwrap();
            create_exclusive(&dir, &id, &bytes).expect("the filing was refused");
            assert_eq!(std::fs::read_to_string(&outside).unwrap(), "not the channel's\n");
            assert_eq!(std::fs::read(dir.join(format!("{}.md", id))).unwrap(), bytes);
            assert!(std::fs::symlink_metadata(&tmp).is_err(), "the temporary stayed");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a fence closes only on its own character
    #[test]
    fn a_fence_closes_on_its_own_character() {
        assert_eq!(fence("```rust"), Some((b'`', 3)));
        assert_eq!(fence("  ~~~~"), Some((b'~', 4)));
        assert_eq!(fence("``"), None);
        let text = BODY.replace("run it\n", "~~~\n```\n## inside\n~~~\n");
        assert!(sections(&lines(&text)).is_ok());
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — `v2` is a superset: a `v1` request and
    // reply read as written, a `re:` line stands under `v2` only, and the writers stamp `v2` only on a
    // request carrying one
    #[test]
    fn a_v1_file_reads_under_v2_and_a_re_line_needs_v2() {
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        assert!(bytes.starts_with(b"# peer-request v1\n"), "a plain request was not filed v1");
        assert_eq!(parse_request(&id, &bytes).map(|r| r.re), Ok(None));
        let (fid, fbytes) = filed_re("peer-a", "2026-11-25T10:20:30Z", Some(&id), BODY);
        assert!(fbytes.starts_with(b"# peer-request v2\n"), "a --re request was not filed v2");
        assert_eq!(parse_request(&fid, &fbytes).map(|r| r.re), Ok(Some(id.clone())));
        let downgraded = String::from_utf8(fbytes).unwrap().replacen("# peer-request v2", "# peer-request v1", 1);
        let blank = downgraded.replacen(&format!("id: {}", fid), "id: ", 1);
        let rid = id_of("2026-11-25", blank.as_bytes());
        let under_v1 = downgraded.replacen(&fid, &rid, 1);
        assert!(parse_request(&rid, under_v1.as_bytes()).unwrap_err().contains("a `re:` line stands under"));
        let v1 = format!("{}\n2026-11-24 filed a-slug\n", REPLY_HEAD);
        assert_eq!(parse_reply(&v1).map(|r| r.last), Ok(Some(("2026-11-24".into(), State::Filed("a-slug".into())))));
        let v2_moves = format!("{}\n2026-11-24 filed a-slug\n2026-11-25 landed {} NOTE.md\n", REPLY_HEAD, C40);
        let read = parse_reply(&v2_moves).unwrap();
        assert_eq!((read.last.map(|l| l.1), read.note), (Some(landed(Some("NOTE.md"))), Some("NOTE.md".into())));
        let asked = format!("{}\n2026-11-24 asked which path?\n2026-11-25 asked and the other?\n", REPLY_HEAD_V2);
        assert_eq!(parse_reply(&asked).map(|r| r.asked), Ok(2));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a header is `v<N>`, `<N>` from 1 with no
    // leading zero, and anything else is malformed
    #[test]
    fn a_header_names_its_version_or_is_malformed() {
        assert_eq!(header_version(REQUEST_HEAD, REQUEST_KIND), Ok(1));
        assert_eq!(header_version(REPLY_HEAD_V2, REPLY_KIND), Ok(2));
        assert_eq!(header_version("# peer-request v3", REQUEST_KIND), Ok(3));
        for bad in ["# peer-request v0", "# peer-request vx", "# peer-request v01", "# peer-request v", "# peer-reply v1"] {
            assert!(header_version(bad, REQUEST_KIND).is_err(), "{} was admitted", bad);
        }
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the first move writes the header, `v2`
    // only when it is `asked`, and a later `v2` move appends under the header the reply already has
    #[test]
    fn the_first_move_picks_the_reply_header() {
        let dir = channel_dir("heads");
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        let at = |name: &str, state: State| Entry { reply: dir.join(name), ..entry(&id, &bytes, state) };
        append(&at("filed.reply", State::Received), &State::Filed("a-slug".into())).unwrap();
        append(&at("filed.reply", State::Filed("a-slug".into())), &landed(None)).unwrap();
        append(&at("asked.reply", State::Received), &State::Asked("which path?".into())).unwrap();
        let filed = std::fs::read_to_string(dir.join("filed.reply")).unwrap();
        let asked = std::fs::read_to_string(dir.join("asked.reply")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(filed.starts_with("# peer-reply v1\n") && filed.lines().nth(2).unwrap().ends_with(&format!(" landed {}", C40)), "{}", filed);
        assert_eq!(parse_reply(&filed).map(|r| r.last.map(|l| l.1)), Ok(Some(landed(None))));
        assert!(asked.starts_with("# peer-reply v2\n"), "{}", asked);
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a token of 40 or 64 lowercase hex digits
    // is a commit id, and any other token a tag
    #[test]
    fn a_commit_id_is_told_from_a_tag_by_shape() {
        assert!(is_commit(C40));
        assert!(is_commit(&format!("{}{}", C40, &C40[..24])));
        assert!(!is_commit(&C40[..39]), "39 digits read as a commit");
        assert!(!is_commit(&C40.to_uppercase()), "upper case read as a commit");
        assert!(!is_commit("v1.2.3"));
        assert_eq!(Against::Binary("0.36.0".into()).unadopted(C40), Ok(Some("this binary (unknown)".into())));
        assert_eq!(State::parse(&format!("landed {} a note", C40)), None, "a note with a space was admitted");
        assert_eq!(State::parse("landed main"), None, "a landed operand that is no full commit id was admitted");
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the list's sixth column is the id a
    // `re:` line names, else `-`, and an asked question prints until its follow-ups match its asks
    #[test]
    fn the_re_column_and_the_asked_notice() {
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        let (fid, fbytes) = filed_re("peer-a", "2026-11-25T10:20:30Z", Some(&id), BODY);
        assert!(row(&entry(&fid, &fbytes, State::Received)).ends_with(&format!("\tthe gate refuses a path\t{}\n", id)));
        let asked = Entry { asked: 2, ..entry(&id, &bytes, State::Asked("which path?".into())) };
        let follow = entry(&fid, &fbytes, State::Received);
        let binary = Against::Binary("0.36.0".into());
        let both = [asked, follow];
        assert_eq!(notices(&both, "peer-a", |r| binary.unadopted(r)), Ok(format!("peer request {} asked: which path?\n", id)));
        let [mut asked, follow] = both;
        asked.asked = 1;
        assert_eq!(notices(&[asked, follow], "peer-a", |r| binary.unadopted(r)), Ok(String::new()));
        let shipped = Entry { note: Some("NOTE.md".into()), ..entry(&id, &bytes, State::Shipped("v9.0.0".into())) };
        assert_eq!(
            notices(&[shipped], "peer-a", |r| binary.unadopted(r)),
            Ok(format!("peer request {} shipped in v9.0.0, not in this binary (0.36.0), install note NOTE.md: the gate refuses a path\n", id))
        );
    }

    fn repo(name: &str) -> (PathBuf, String, String) {
        let dir = channel_dir(name);
        let top = dir.display().to_string();
        let git = |args: &[&str]| {
            let mut all = vec!["-C", top.as_str(), "-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false"];
            all.extend_from_slice(args);
            let c = crate::proc::run(&crate::programs::GIT, &all).expect("git spawns");
            String::from_utf8_lossy(c.stdout().expect("git failed")).trim().to_string()
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("NOTE.md"), format!("install {}\n", name)).unwrap();
        git(&["add", "NOTE.md"]);
        git(&["commit", "-q", "-m", "first"]);
        let first = git(&["rev-parse", "HEAD"]);
        git(&["commit", "-q", "--allow-empty", "-m", "second"]);
        git(&["tag", "v1.0.0"]);
        let second = git(&["rev-parse", "HEAD"]);
        (dir, first, second)
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a landed commit resolves to its full id,
    // a note must be a file at it, nothing resolves where no commit is given, and `--shipped` moves a
    // landed commit only when the ref contains it, writing a tag as given and any other ref as its commit
    #[test]
    fn landed_commits_resolve_and_ship_by_ancestry() {
        let (dir, first, second) = repo("landed");
        let top = || Ok(Some(dir.display().to_string()));
        let full = landing(Some(("HEAD~1", Some("NOTE.md"))), top);
        let bare = landing(None, || panic!("a bare landed resolved a tree"));
        let bad_note = landing(Some(("HEAD", Some("NOPE.md"))), top);
        let bad_rev = landing(Some(("no-such-rev", None)), top);
        let no_tree = landing(Some(("HEAD", None)), || Ok(None));
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        let (id2, bytes2) = filed("peer-a", "2026-11-24T10:20:31Z", BODY);
        let ch = channel_dir("landed-ch");
        let at = |id: &str, bytes: &[u8], commit: &str| Entry {
            reply: ch.join(format!("{}.reply", id)),
            ..entry(id, bytes, State::Landed(Some(Landing { commit: commit.into(), note: None })))
        };
        let newer = channel_dir("landed-newer");
        let (dir2, _, later) = repo("landed-later");
        let fetched = crate::proc::run(&crate::programs::GIT, &["-C", &dir.display().to_string(), "fetch", "-q", &dir2.display().to_string(), "HEAD"]);
        let by_tag = shipped(&[at(&id, &bytes, &first), at(&id2, &bytes2, &later)], "v1.0.0", top);
        let by_head = shipped(&[at(&id2, &bytes2, &second)], "HEAD", top);
        let unresolved = shipped(&[at(&id, &bytes, &first)], "v9.9.9", top);
        let bare_only = shipped(&[Entry { reply: newer.join("b.reply"), ..entry(&id, &bytes, State::Landed(None)) }], "v9.9.9", || Ok(None));
        for d in [&dir, &ch, &newer, &dir2] {
            let _ = std::fs::remove_dir_all(d);
        }
        assert!(fetched.is_ok());
        assert_eq!(full, Ok(Some(Landing { commit: first.clone(), note: Some("NOTE.md".into()) })));
        assert_eq!(bare, Ok(None));
        for (name, r) in [("bad note", bad_note), ("bad rev", bad_rev), ("no tree", no_tree)] {
            assert_eq!(r.map_err(|f| f.status()), Err(2), "{}", name);
        }
        assert_eq!(by_tag, Ok(format!("{} shipped v1.0.0\n", id)), "the release lacked one commit and must leave it landed");
        assert_eq!(by_head, Ok(format!("{} shipped {}\n", id2, second)));
        assert_eq!(unresolved.map_err(|f| f.status()), Err(2));
        assert_eq!(bare_only, Ok(format!("{} shipped v9.9.9\n", id)));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — with `--repo` a ref is adopted when it
    // resolves to an ancestor of the checkout's head, and one that does not resolve reads `unknown`
    #[test]
    fn a_named_checkout_compares_by_ancestry() {
        let (dir, first, second) = repo("checkout");
        let _env = crate::knobenv::lock();
        let against = Against::checkout(&dir.display().to_string());
        let missing = Against::checkout(&crate::walk::child(&dir, "absent").display().to_string()).err().map(|f| f.status());
        let plain = channel_dir("checkout-plain");
        let not_repo = Against::checkout(&plain.display().to_string()).err().map(|f| f.status());
        let shown = |r: &str| against.as_ref().unwrap().unadopted(r);
        let (adopted, tag, unknown) = (shown(&first), shown("v1.0.0"), shown(&C40.replace('0', "f")));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&plain);
        assert_eq!((adopted, tag), (Ok(None), Ok(None)), "an ancestor of {} printed", second);
        assert_eq!(unknown, Ok(Some(format!("{} (unknown)", dir.display()))));
        assert_eq!((missing, not_repo), (Some(2), Some(2)));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a file above the reader's version is
    // skipped and named, every other file still read, a targeted move on it refused, and a malformed
    // header or a known version's broken body still refused
    #[test]
    fn a_newer_file_is_skipped_and_named() {
        let dir = channel_dir("skip");
        let (id, bytes) = filed("peer-a", "2026-11-24T10:20:30Z", BODY);
        let (id3, bytes3) = filed("peer-a", "2026-11-24T10:20:31Z", BODY);
        let (idr, bytesr) = filed("peer-a", "2026-11-24T10:20:32Z", BODY);
        std::fs::write(dir.join(format!("{}.md", id)), &bytes).unwrap();
        let v3 = String::from_utf8(bytes3).unwrap().replacen("v1", "v3", 1) + "## a v3 section\n";
        std::fs::write(dir.join(format!("{}.md", id3)), v3).unwrap();
        std::fs::write(dir.join(format!("{}.md", idr)), &bytesr).unwrap();
        std::fs::write(dir.join(format!("{}.reply", idr)), "# peer-reply v3\n2026-11-24 pondered\n").unwrap();
        let read = scan(&dir);
        let env = crate::knobenv::lock();
        env.set(KNOB, &dir.display().to_string());
        let targeted = reply(&[id3.clone(), "filed".into(), "a-slug".into()]);
        let answered = file_with(&["peer-a".into(), "--re".into(), idr.clone()], || Ok(BODY.as_bytes().to_vec()), utc_now);
        env.remove(KNOB);
        let mut headers = Vec::new();
        for head in ["# peer-request v0", "# peer-request vx"] {
            std::fs::write(dir.join(format!("{}.md", id3)), format!("{}\nrest\n", head)).unwrap();
            headers.push(scan(&dir).err().map(|f| f.status()));
        }
        let (bid, bbytes) = filed_re("peer-a", "2026-11-24T10:20:33Z", Some(&id), &BODY.replace("## repro", "## wanted"));
        std::fs::remove_file(dir.join(format!("{}.md", id3))).unwrap();
        std::fs::write(dir.join(format!("{}.md", bid)), bbytes).unwrap();
        let broken = scan(&dir).err().map(|f| f.status());
        let _ = std::fs::remove_dir_all(&dir);
        let read = read.expect("a newer file stopped the channel");
        assert_eq!(read.entries.iter().map(|e| e.request.id.clone()).collect::<Vec<_>>(), vec![id]);
        let mut lines: Vec<String> = read.skipped.iter().map(Skip::line).collect();
        let mut want = vec![format!("{}.md: v3, this reader reads up to v2", id3), format!("{}.reply: v3, this reader reads up to v2", idr)];
        lines.sort();
        want.sort();
        assert_eq!(lines, want);
        for (name, r) in [("targeted", targeted), ("--re", answered)] {
            let f = r.expect_err(name);
            assert!(f.status() == 2 && f.message.contains("v3, this reader reads up to v2"), "{}: {}", name, f.message);
        }
        assert_eq!(headers, vec![Some(3), Some(3)]);
        assert_eq!(broken, Some(3));
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — `--re` names a request the same peer
    // filed, and the follow-up is filed `v2` with the `re:` line
    #[test]
    fn a_follow_up_names_its_own_peers_request() {
        let dir = channel_dir("re");
        let env = crate::knobenv::lock();
        env.set(KNOB, &dir.display().to_string());
        let body = || Ok(BODY.as_bytes().to_vec());
        let first = file_with(&["peer-a".into()], body, || "2026-11-24T10:20:30Z".into()).unwrap();
        let first = first.trim().to_string();
        std::fs::write(dir.join(format!("{}.reply", first)), format!("{}\n2026-11-24 asked which path?\n", REPLY_HEAD_V2)).unwrap();
        let other = file_with(&["peer-b".into(), "--re".into(), first.clone()], body, utc_now);
        let absent = file_with(&["peer-a".into(), "--re".into(), "r20261124-00000000".into()], body, utc_now);
        let follow = file_with(&["peer-a".into(), "--re".into(), first.clone()], body, || "2026-11-25T10:20:30Z".into());
        env.remove(KNOB);
        let follow = follow.expect("the follow-up was refused");
        let text = std::fs::read_to_string(dir.join(format!("{}.md", follow.trim())));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(other.map_err(|f| f.status()), Err(2));
        assert_eq!(absent.map_err(|f| f.status()), Err(2));
        let text = text.unwrap();
        assert!(text.starts_with("# peer-request v2\n") && text.contains(&format!("\nre: {}\n", first)), "{}", text);
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — `--re` needs an open question: a received,
    // a filed and an answered request refuse at exit 2 naming the state and both counts, with nothing on
    // stdout, and a request asked twice takes a second follow-up
    #[test]
    fn a_follow_up_needs_an_open_question() {
        let dir = channel_dir("open");
        let env = crate::knobenv::lock();
        env.set(KNOB, &dir.display().to_string());
        let body = || Ok(BODY.as_bytes().to_vec());
        let at = |s: u32| move || format!("2026-11-24T10:20:{:02}Z", s);
        let filing = |re: Option<&str>, s: u32| {
            let mut argv = vec!["peer-a".to_string()];
            if let Some(re) = re {
                argv.extend(["--re".to_string(), re.to_string()]);
            }
            file_with(&argv, body, at(s))
        };
        let reply = |id: &str, lines: &str| std::fs::write(dir.join(format!("{}.reply", id)), format!("{}\n{}", REPLY_HEAD_V2, lines)).unwrap();
        let received = filing(None, 1).unwrap().trim().to_string();
        let filed = filing(None, 2).unwrap().trim().to_string();
        reply(&filed, "2026-11-24 filed a-slug\n");
        let asked = filing(None, 3).unwrap().trim().to_string();
        reply(&asked, "2026-11-24 asked which path?\n");
        let on_received = filing(Some(&received), 4);
        let on_filed = filing(Some(&filed), 5);
        let first = filing(Some(&asked), 6);
        let answered = filing(Some(&asked), 7);
        reply(&asked, "2026-11-24 asked which path?\n2026-11-24 asked and which file?\n");
        let second = filing(Some(&asked), 8);
        env.remove(KNOB);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(first.is_ok() && second.is_ok(), "{:?} {:?}", first, second);
        for (name, r, want) in [
            ("received", on_received, "is received, with 0 follow-up(s) to 0 `asked` line(s)"),
            ("filed", on_filed, "is filed, with 0 follow-up(s) to 0 `asked` line(s)"),
            ("answered", answered, "is asked, with 1 follow-up(s) to 1 `asked` line(s)"),
        ] {
            let f = r.expect_err(name);
            assert_eq!((f.status(), &f.stdout), (2, &None), "{}: {}", name, f.message);
            assert!(f.message.contains(want), "{}: {}", name, f.message);
        }
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — the collision is judged before every `--re`
    // refusal: a same-second retry of a filed follow-up reads its id back, a later one is refused with
    // nothing on stdout, and a malformed body is the body's refusal whatever `--re` names
    #[test]
    fn a_same_second_retry_of_a_follow_up_reads_its_id_back() {
        let dir = channel_dir("retry");
        let env = crate::knobenv::lock();
        env.set(KNOB, &dir.display().to_string());
        let body = || Ok(BODY.as_bytes().to_vec());
        let at = |s: u32| move || format!("2026-11-24T10:20:{:02}Z", s);
        let asked = file_with(&["peer-a".into()], body, at(1)).unwrap().trim().to_string();
        std::fs::write(dir.join(format!("{}.reply", asked)), format!("{}\n2026-11-24 asked which path?\n", REPLY_HEAD_V2)).unwrap();
        let argv = vec!["peer-a".to_string(), "--re".to_string(), asked.clone()];
        let first = file_with(&argv, body, at(2));
        let retry = file_with(&argv, body, at(2));
        let later = file_with(&argv, body, at(3));
        let unfileable = vec!["peer-a".to_string(), "--re".to_string(), "r20261124-00000000".to_string()];
        let malformed = file_with(&unfileable, || Ok(b"no sections\n".to_vec()), at(4));
        env.remove(KNOB);
        let _ = std::fs::remove_dir_all(&dir);
        let first = first.expect("the follow-up was refused");
        let retry = retry.expect_err("the retry was filed twice");
        assert_eq!((retry.status(), retry.stdout.as_deref()), (2, Some(first.trim())), "{}", retry.message);
        let later = later.expect_err("a later refile was filed");
        assert_eq!((later.status(), &later.stdout), (2, &None), "{}", later.message);
        assert!(later.message.contains("holds no open question"), "{}", later.message);
        let malformed = malformed.expect_err("a malformed body was filed");
        assert_eq!(malformed.status(), 3, "{}", malformed.message);
        assert!(malformed.message.contains("the request is malformed"), "{}", malformed.message);
    }

    // spec: lifecycle-kit/SPEC.md §The peer request channel — a git command that fails is exit 3, never a
    // commit or note the receiving tree lacks
    #[test]
    fn a_git_failure_is_exit_3_never_an_absent_object() {
        let (dir, first, second) = repo("broken");
        let top = || Ok(Some(dir.display().to_string()));
        let object = |id: &str| {
            let path = dir.join(".git/objects").join(&id[..2]).join(&id[2..]);
            let mut perms = std::fs::metadata(&path).expect("a loose object").permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perms.set_readonly(false);
            std::fs::set_permissions(&path, perms).unwrap();
            path
        };
        let blob = crate::since_base::object_of(&dir.display().to_string(), &format!("{}:NOTE.md", first)).unwrap().unwrap();
        std::fs::remove_file(object(&blob)).unwrap();
        let missing_blob = landing(Some((first.as_str(), Some("NOTE.md"))), top);
        let absent_note = landing(Some((first.as_str(), Some("NOPE.md"))), top);
        std::fs::write(object(&second), "not a zlib stream").unwrap();
        let corrupt = landing(Some(("HEAD", None)), top);
        let absent_rev = landing(Some(("no-such-rev", None)), top);
        let _ = std::fs::remove_dir_all(&dir);
        for (name, r, status) in [("missing blob", missing_blob, 3), ("absent note", absent_note, 2), ("corrupt", corrupt, 3), ("absent rev", absent_rev, 2)] {
            assert_eq!(r.map_err(|f| f.status()), Err(status), "{}", name);
        }
    }
}
