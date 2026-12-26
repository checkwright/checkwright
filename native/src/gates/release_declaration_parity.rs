// spec: gate-sdk/SPEC.md §check-release-declaration-parity — a note under composition equals its surface in
// each surface-declared section, and the platforms-table diff in Platforms, both directions
use crate::exit::{self, Fault};
use crate::declaration;
use crate::declaration::{SectionVerdict, TokenRule};
use crate::gates::install_docs;
use crate::gates::install_platforms::{declarations, platforms_page, Decl, State};
use crate::gates::release_bump::{self, parse_version, read_text, Version};
use crate::release_sections::{self, Role, Section};
use crate::{literals, proc, programs, rust_code};
use crate::walk;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const NAME: &str = "check-release-declaration-parity";

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish(NAME, rule(args))
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — the per-section cost of each direction, which the
// gates pair states for the allowed-red set and the prose sections state for a reconstruction
fn grounds(role: Role) -> (&'static str, &'static str) {
    match role {
        Role::Gates => (
            "tightened and shipping undeclared, which licenses a red the upgrade smoke would wave through",
            "declares a gate that never tightened, sending consumers hunting a reconcile that does not exist",
        ),
        Role::Platforms => (
            "a changed platforms row the note dropped, so an adopter on that platform is never told",
            "a platform the table did not change, announcing support that moved nowhere",
        ),
        _ => (
            "a declared change the note dropped",
            "a change close reconstructed instead of the landing session declaring it — append it to the surface in the composing commit, then transcribe",
        ),
    }
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — the note verdict: an absent section refuses, an
// unparsed one refuses with its lines, and `None` is the empty set
fn note_tokens(text: &str, file: &str, s: &Section, rule: TokenRule) -> Result<Result<Vec<String>, i32>, String> {
    match declaration::section_tokens(text, &s.names(), rule) {
        SectionVerdict::Absent => Err(format!("note {} has no '{}' section, so there is nothing to hold it against (gate-sdk/SPEC.md §check-release-declaration-parity owns the note grammar)", file, s.heading)),
        SectionVerdict::Unparsed(b) => {
            eprintln!("{}: note {}'s '{}' section does not parse, so it would compare as a silently wrong set:", NAME, file, s.heading);
            for line in &b {
                eprintln!("  {}", line);
            }
            Ok(Err(exit::REFUSED))
        }
        SectionVerdict::ExplicitNone => Ok(Ok(Vec::new())),
        SectionVerdict::Tokens(t) => Ok(Ok(t)),
    }
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — the field of every bullet under a token, sorted;
// a bullet whose field is absent or malformed holds `None`, unequal to any well-formed one
type Field = Option<(String, String)>;

fn fields(text: &str, s: &Section, rule: TokenRule) -> BTreeMap<String, Vec<Field>> {
    let mut out: BTreeMap<String, Vec<Field>> = BTreeMap::new();
    for line in declaration::section_bullets(text, &s.names()).unwrap_or_default() {
        if let Some(t) = declaration::bullet_token(line, rule) {
            out.entry(t.to_string()).or_default().push(declaration::field(line, rule));
        }
    }
    for v in out.values_mut() {
        v.sort();
    }
    out
}

fn column(v: &[Field], probe: bool) -> Vec<&str> {
    let mut c: Vec<&str> = v.iter().flatten().map(|(p, q)| if probe { q.as_str() } else { p.as_str() }).collect();
    c.sort_unstable();
    c
}

fn field_drift(note: &BTreeMap<String, Vec<Field>>, surface: &BTreeMap<String, Vec<Field>>) -> Vec<String> {
    let mut out = Vec::new();
    for (t, want) in surface {
        let Some(got) = note.get(t) else { continue };
        if got == want {
            continue;
        }
        let what = if got.len() != want.len() {
            "bullet count under the token"
        } else if want.iter().chain(got).any(Option::is_none) {
            "field missing or malformed on one side"
        } else {
            match (column(want, false) != column(got, false), column(want, true) != column(got, true)) {
                (true, true) => "Problem and Probe",
                (true, false) => "Problem",
                (false, true) => "Probe",
                (false, false) => "Problem and Probe paired across bullets",
            }
        };
        out.push(format!("{} ({})", t, what));
    }
    out
}

type Compared<'a> = (&'a Section, Vec<String>, Vec<String>, Vec<String>);

fn status(s: &State) -> String {
    match s {
        State::Joined => "joined".to_string(),
        State::Held(c) => format!("held: {}", c),
        State::Unreadable(m) => format!("unreadable ({})", m),
    }
}

// spec: installer/SPEC.md §The releases table — a hold is written from the shared opening, so the
// action rule reads the text this derives
fn status_move(before: &State, after: &State) -> String {
    match (before, after) {
        (State::Joined, State::Held(c)) => format!("{}: {}", declaration::PLATFORM_HELD, c),
        _ => format!("Status {} → {}", status(before), status(after)),
    }
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — the previous release is the newest `v*` tag below
// the note's version, ordered as check-release-bump orders notes
fn previous_tag(note_v: &str) -> Result<Option<String>, Fault> {
    let raw = note_v.strip_prefix('v').unwrap_or(note_v);
    let mine = parse_version(raw, "the note under composition").map_err(Fault::refused)?;
    let done = proc::run(&programs::GIT, &["tag", "--list", "v*"]).map_err(Fault::tool)?;
    let out = done.stdout().ok_or_else(|| {
        Fault::tool(format!(
            "git tag --list failed ({}), so the previous release cannot be resolved; treating as failure (not clean)",
            done.failure_report().unwrap_or_default()
        ))
    })?;
    let mut best: Option<(Version, String)> = None;
    for tag in String::from_utf8_lossy(out).lines().map(str::trim).filter(|t| !t.is_empty()) {
        let v = parse_version(tag.strip_prefix('v').unwrap_or(tag), &format!("tag {}", tag)).map_err(Fault::refused)?;
        if v < mine && best.as_ref().map(|(b, _)| v > *b).unwrap_or(true) {
            best = Some((v, tag.to_string()));
        }
    }
    Ok(best.map(|(_, t)| t))
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — the install pages at the previous release, a page
// or a tag absent there reading as the empty table
fn pages_at(tag: &str, pages: &[String]) -> Result<Vec<install_docs::Member>, String> {
    let mut out = Vec::new();
    for page in pages {
        let spec = format!("{}:{}", tag, page.trim_start_matches("./"));
        if proc::run(&programs::GIT, &["cat-file", "-e", &spec])?.code() != Some(0) {
            continue;
        }
        let done = proc::run(&programs::GIT, &["cat-file", "blob", &spec])?;
        match done.stdout() {
            Some(b) => out.push(install_docs::Member {
                path: page.clone(),
                text: String::from_utf8_lossy(b).into_owned(),
            }),
            None => return Err(format!("git cat-file blob {} failed, so the previous platforms table is unreadable; treating as failure (not clean)", spec)),
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — arm K's source: the crate files at one
// state, the tree or the previous release's tag
struct Source<'a> {
    tag: Option<&'a str>,
    tables: String,
}

fn unreadable(tag: &str, why: String) -> Fault {
    Fault::tool(format!("{}, so the knob tables at {} are unreadable; treating as failure (not clean)", why, tag))
}

impl Source<'_> {
    fn new<'a>(tag: Option<&'a str>, dir: &str) -> Source<'a> {
        Source { tag, tables: dir.trim_start_matches("./").trim_end_matches('/').to_string() }
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — every `.rs` file under a directory at
    // this state, sorted; a directory the tag does not hold has none
    fn files(&self, dir: &Path) -> Result<Vec<String>, Fault> {
        let mut out: Vec<String> = match self.tag {
            Some(tag) => {
                let at = dir.to_string_lossy();
                let mut args = vec!["ls-tree", "-r", "-z", "--name-only", tag];
                if !at.is_empty() {
                    args.extend(["--", &at]);
                }
                crate::listing::names(None, &args).map_err(|e| unreadable(tag, e.text_or(|c| crate::fresh::fail_closed("git-ls-tree", c))))?
            }
            None => {
                let at = if dir.as_os_str().is_empty() { Path::new(".") } else { dir };
                let found = walk::find_files(at, &["rs"]).map_err(Fault::input)?;
                found.iter().map(|p| p.to_string_lossy().into_owned()).collect()
            }
        };
        out.retain(|p| p.ends_with(".rs"));
        out.sort();
        Ok(out)
    }

    fn text(&self, path: &str) -> Result<String, Fault> {
        match self.tag {
            Some(tag) => {
                let done = proc::run(&programs::GIT, &["cat-file", "blob", &format!("{}:{}", tag, path)]).map_err(Fault::tool)?;
                let text = done.stdout().map(|b| String::from_utf8_lossy(b).into_owned());
                text.ok_or_else(|| unreadable(tag, format!("git cat-file found no {}", path)))
            }
            None => read_text(path).map_err(|e| Fault::reading(path, e)),
        }
    }

    fn code(&self, path: &str) -> Result<Code, Fault> {
        Code::read(self.text(path)?).map_err(|line| {
            let at = self.tag.map(|t| format!(" at {}", t)).unwrap_or_default();
            Fault::refused(format!("{}:{}{}: a span that does not parse as Rust, so a knob gained or lost could not be told (gate-sdk/SPEC.md §check-release-declaration-parity)", path, line, at))
        })
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — the rows' names and the families'
    // prefixes, a constant read off the module its path names; one that is no single string refuses
    fn knobs(&self) -> Result<BTreeSet<String>, Fault> {
        let tables = Path::new(&self.tables);
        let mut codes: Vec<(String, Code)> = Vec::new();
        for path in self.files(tables)?.into_iter().filter(|p| Path::new(p).parent() == Some(tables)) {
            let code = self.code(&path)?;
            codes.push((path, code));
        }
        let mut out = BTreeSet::new();
        let mut every: Option<Vec<String>> = None;
        for (path, code) in &codes {
            for arg in code.names() {
                let name = match arg.rsplit_once("::") {
                    _ if arg.starts_with('"') => Some(arg.trim_matches('"').to_string()),
                    None => code.constant(&arg).or_else(|| codes.iter().find_map(|(_, c)| c.constant(&arg))),
                    Some((module, name)) => {
                        let module = match module.rsplit("::").next().unwrap_or(module) {
                            "super" => "knobs",
                            m => m,
                        };
                        if every.is_none() {
                            every = Some(self.files(tables.parent().unwrap_or(Path::new("")))?);
                        }
                        let mut found = BTreeSet::new();
                        for f in every.iter().flatten().filter(|f| defines(f, module)) {
                            found.extend(self.code(f)?.constant(name));
                        }
                        (found.len() == 1).then(|| found.into_iter().next()).flatten()
                    }
                };
                out.insert(name.ok_or_else(|| Fault::refused(format!("{}: a knob row or prefix family is named by {}, which no module this gate finds defines as one string, so a knob gained or lost could not be told (gate-sdk/SPEC.md §check-release-declaration-parity)", path, arg)))?);
            }
        }
        Ok(out)
    }
}

fn defines(file: &str, module: &str) -> bool {
    let stem = Path::new(file).with_extension("");
    stem.ends_with(module) || stem.ends_with(walk::child(Path::new(module), "mod"))
}

const TEST_ITEM: &str = "#[cfg(test)]";
const FAMILY: &str = "Family";

// spec: gate-sdk/SPEC.md §The Rust code reader — a table file's text beside its code view
struct Code {
    text: String,
    view: rust_code::View,
}

impl Code {
    fn read(text: String) -> Result<Code, usize> {
        rust_code::read(&text).map(|view| Code { text, view })
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — the first of `stops` at the bracket
    // depth of `at`, or the bracket closing that depth
    fn until(&self, mut at: usize, stops: &[u8]) -> usize {
        let code = self.view.code.as_bytes();
        while at < code.len() && !stops.contains(&code[at]) && !matches!(code[at], b')' | b']' | b'}') {
            at = match code[at] {
                b'(' | b'[' | b'{' => self.view.pairs[&at] + 1,
                _ => at + 1,
            };
        }
        at
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — each test-only item, from its
    // attribute to its closing brace or semicolon, or to the comma where it is a list's element
    fn tests(&self) -> Vec<(usize, usize)> {
        let end = |from: usize| {
            let stop = self.until(from, b"{;");
            match self.view.code.as_bytes().get(stop) {
                Some(b'{') => self.view.pairs[&stop],
                Some(b')' | b']') => self.until(from, b","),
                _ => stop,
            }
        };
        self.view.code.match_indices(TEST_ITEM).map(|(at, _)| (at, end(at + TEST_ITEM.len()))).collect()
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — the first argument of every `Row::`
    // constructor and the prefix of every `Family` literal, outside the test-only items
    fn names(&self) -> Vec<String> {
        let tests = self.tests();
        let row = |c: &rust_code::Call| match c.segments()[..] {
            [.., "Row", ctor] if ctor.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') => c.args.first().map(|a| (a.start, a.end)),
            _ => None,
        };
        let rows = self.view.calls.iter().filter_map(row);
        let families = self.view.code.match_indices(FAMILY).filter_map(|(at, _)| self.prefix(at));
        rows.chain(families).filter(|(at, _)| !tests.iter().any(|(s, e)| s <= at && at < e)).filter_map(|span| self.value(span)).collect()
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — the `prefix` value of the `Family`
    // literal at `at`; the type's own definition is none
    fn prefix(&self, at: usize) -> Option<(usize, usize)> {
        let code = &self.view.code;
        let (head, rest) = (&code[..at], code[at + FAMILY.len()..].trim_start());
        if head.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') || head.trim_end().ends_with("struct") || !rest.starts_with('{') {
            return None;
        }
        let open = code.len() - rest.len();
        let mut from = open + 1;
        while from < self.view.pairs[&open] {
            let end = self.until(from, b",");
            let field = code[from..end].trim_start().strip_prefix("prefix").and_then(|r| r.trim_start().strip_prefix(':'));
            if let Some(value) = field {
                return Some((end - value.len(), end));
            }
            from = end + 1;
        }
        None
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — a quoted string with its quotes, or
    // the expression as written; a constructor's own parameter names no knob
    fn value(&self, (from, to): (usize, usize)) -> Option<String> {
        let code = self.view.code[from..to].trim();
        if code.is_empty() {
            return literals::literals(&self.text[from..to], literals::Lang::Rust).first().map(|l| format!("\"{}\"", l.body));
        }
        let parameter = code.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        (!parameter).then(|| code.to_string())
    }

    fn constant(&self, name: &str) -> Option<String> {
        let code = &self.view.code;
        code.match_indices(name).find_map(|(at, _)| {
            let after = code[at + name.len()..].trim_start();
            if !code[..at].trim_end().ends_with("const") || !after.starts_with(':') {
                return None;
            }
            let eq = self.until(code.len() - after.len(), b"=;");
            if code.as_bytes().get(eq) != Some(&b'=') {
                return None;
            }
            let quoted = self.value((eq + 1, self.until(eq + 1, b";")))?;
            quoted.starts_with('"').then(|| quoted.trim_matches('"').to_string())
        })
    }
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — the tables in the tree, `None` where the
// directory is absent; one that is there and declares no row was not read
fn tables_in(dir: &str) -> Result<Option<BTreeSet<String>>, Fault> {
    if !Path::new(dir).is_dir() {
        return Ok(None);
    }
    let out = Source::new(None, dir).knobs()?;
    if out.is_empty() {
        return Err(Fault::refused(format!("{} holds no knob row this gate reads, so no knob gained or lost could be told from none (gate-sdk/SPEC.md §check-release-declaration-parity)", dir)));
    }
    Ok(Some(out))
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — every knob the section's lines spell whole,
// so a longer name never stands in for a shorter one
fn unnamed<'a>(knobs: impl Iterator<Item = &'a String>, text: &str, s: &Section) -> Vec<String> {
    let lines = declaration::section_lines(text, &s.names()).unwrap_or_default();
    let named: BTreeSet<&str> = lines.iter().flat_map(|l| l.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))).collect();
    knobs.filter(|k| !named.contains(k.as_str())).cloned().collect()
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — the table of the one page carrying the block, and
// the empty table where none does
fn table_of(pages: &[install_docs::Member]) -> Result<(Option<String>, String), Fault> {
    Ok(match platforms_page(pages)? {
        Some(m) => (Some(m.path.clone()), m.text.clone()),
        None => (None, String::new()),
    })
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — a triple is changed when it was added, removed,
// or its Minimum or Status cell moved; each change is printed as the bullet it derives
fn changed(before: &[Decl], after: &[Decl]) -> BTreeMap<String, String> {
    fn index(d: &[Decl]) -> BTreeMap<&str, &Decl> {
        d.iter().map(|x| (x.triple.as_str(), x)).collect()
    }
    let (b, a) = (index(before), index(after));
    let mut out = BTreeMap::new();
    for (t, now) in &a {
        let Some(was) = b.get(t) else {
            out.insert(t.to_string(), format!("added: Minimum {}, Status {}", now.minimum, status(&now.state)));
            continue;
        };
        let mut moved = Vec::new();
        if was.minimum != now.minimum {
            moved.push(format!("{} {} → {}", declaration::PLATFORM_MINIMUM, was.minimum, now.minimum));
        }
        if status(&was.state) != status(&now.state) {
            moved.push(status_move(&was.state, &now.state));
        }
        if !moved.is_empty() {
            out.insert(t.to_string(), moved.join("; "));
        }
    }
    for (t, was) in &b {
        if !a.contains_key(t) {
            out.insert(t.to_string(), format!("{} (was Minimum {}, Status {})", declaration::PLATFORM_REMOVED, was.minimum, status(&was.state)));
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — what follows the derived text continues its
// last value, so the note states another one
fn extends_value(rest: &str) -> bool {
    rest.strip_prefix(['.', '-']).unwrap_or(rest).starts_with(char::is_alphanumeric)
}

// spec: gate-sdk/SPEC.md §check-release-declaration-parity — the triples on both sides with a bullet
// that does not open with the derived text, a longer value sharing its first characters included
fn unopened(text: &str, s: &Section, diff: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = BTreeSet::new();
    for line in declaration::section_bullets(text, &s.names()).unwrap_or_default() {
        let Some((t, want)) = declaration::bullet_token(line, TokenRule::Backticked).and_then(|t| diff.get_key_value(t)) else {
            continue;
        };
        let opens = declaration::after_lead_dash(line)
            .and_then(|got| got.strip_prefix(want.as_str()))
            .is_some_and(|rest| !extends_value(rest));
        if !opens {
            out.insert(t.clone());
        }
    }
    out.into_iter().collect()
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let Some(posts) = crate::emit::release_table::posts_or_skip(args, "RELEASE-DECLARATION-PARITY", "no release note was read and nothing was compared")? else {
        return Ok(0);
    };
    let posts = posts.as_str();
    let decl_file = match args.get(1).filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => format!("{}/release-declarations.md", walk::knob_scalar("GATE_SDK_WORKFLOW_DIR").map_err(Fault::refused)?),
    };
    let decl_file = decl_file.as_str();
    if !Path::new(posts).is_dir() {
        return Err(Fault::refused(format!("posts dir not found: {}", posts)));
    }

    let untagged = release_bump::untagged_notes(Path::new(posts)).map_err(Fault::tool)?;
    if untagged.len() > 1 {
        eprintln!("{}: {} carries more than one untagged release note, a state the release choreography does not admit:", NAME, posts);
        for (v, f) in &untagged {
            eprintln!("  {}\t{}", v, f);
        }
        eprintln!("  help: exactly one note is in flight at a time — tag the released one or remove the stray note.");
        return Ok(exit::REFUSED);
    }
    if untagged.is_empty() {
        println!("RELEASE-DECLARATION-PARITY: dormant (every release note under {} is tagged, so the surface has been drained by contract and there is nothing to compare)", posts);
        return Ok(0);
    }
    let (note_v, note_f) = &untagged[0];

    // spec: gate-sdk/SPEC.md §upgrade-smoke — the surface's required header line, checked before any
    // section is read, so a missing surface refuses here rather than reading as the empty set; a
    // `## ` section heading on the first line is a surface that lost its header, not one carrying it
    let decl_text = crate::exit::read_configured(decl_file, "declaration surface")?;
    if !decl_text.lines().next().unwrap_or("").starts_with("# ") {
        return Err(Fault::refused(format!("{} is missing its required header line, so the declaration surface cannot be established (gate-sdk/SPEC.md §upgrade-smoke owns its contract)", decl_file)));
    }

    let roster = release_sections::roster().map_err(Fault::refused)?;
    let note_text = read_text(note_f).map_err(Fault::input)?;
    let mut sets: Vec<Compared> = Vec::new();
    for s in roster.iter().filter(|s| s.role != Role::Platforms) {
        let Some(token_rule) = s.role.token_rule() else {
            continue;
        };
        let note = match note_tokens(&note_text, note_f, s, token_rule).map_err(Fault::refused)? {
            Ok(t) => t,
            Err(rc) => return Ok(rc),
        };
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — the surface verdict: an absent, `None` or
        // bullet-less section is the empty set, and only an unreadable bullet refuses
        let decl = match declaration::section_tokens(&decl_text, &s.names(), token_rule) {
            SectionVerdict::Tokens(t) => t,
            SectionVerdict::Unparsed(b) if !b.is_empty() => {
                eprintln!("{}: {}'s '{}' section carries unreadable bullet(s), so the surface would compare as a silently wrong set:", NAME, decl_file, s.heading);
                for line in &b {
                    eprintln!("  {}", line);
                }
                return Ok(exit::REFUSED);
            }
            _ => Vec::new(),
        };
        let drift = field_drift(&fields(&note_text, s, token_rule), &fields(&decl_text, s, token_rule));
        sets.push((s, note, decl, drift));
    }

    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — arm P: Platforms is derived at composition
    // from the platforms table, never declared on the surface. The third positional is the page in
    // the tree and the fourth stands in for its previous release's copy, so a fixture holds a base.
    let mut derived: Option<(String, BTreeMap<String, String>)> = None;
    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — with no install page named, arm P
    // is not applicable and the other sections still judge
    let no_pages = !args.get(2).is_some_and(|a| !a.is_empty()) && walk::knob_array(install_docs::KNOB).map_err(Fault::refused)?.is_empty();
    let platforms = release_sections::find(&roster, Role::Platforms).filter(|_| !no_pages);
    if let Some(s) = platforms {
        let page_paths = install_docs::paths(args, 2)?;
        let pages = install_docs::read(&page_paths, "install page not found")?;
        let (carrier, now) = table_of(&pages)?;
        let page = carrier.unwrap_or_else(|| install_docs::names(&pages));
        let (base_name, base) = match args.get(3).filter(|a| !a.is_empty()) {
            Some(b) => (b.clone(), read_text(b).map_err(|e| Fault::reading(b, e))?),
            None => match previous_tag(note_v)? {
                Some(t) => (t.clone(), table_of(&pages_at(&t, &page_paths).map_err(Fault::tool)?)?.1),
                None => ("no previous release".to_string(), String::new()),
            },
        };
        let diff = changed(&declarations(&base), &declarations(&now));
        let note = match note_tokens(&note_text, note_f, s, TokenRule::Backticked).map_err(Fault::refused)? {
            Ok(t) => t,
            Err(rc) => return Ok(rc),
        };
        sets.push((s, note, diff.keys().cloned().collect(), unopened(&note_text, s, &diff)));
        derived = Some((format!("{} against {}", page, base_name), diff));
    }

    let mut report: Vec<String> = Vec::new();
    // spec: gate-sdk/SPEC.md §check-release-declaration-parity — arm K: a knob the tables gained or lost
    // since the previous release is named in the knobs section. The fifth positional is the tables'
    // directory and the sixth stands in for its previous release's copy, as arm P's pair does.
    let mut knobs = String::new();
    if let Some(s) = release_sections::find(&roster, Role::Knobs) {
        let dir = match args.get(4).filter(|a| !a.is_empty()) {
            Some(d) => d.clone(),
            None => format!("{}/knobs", walk::knob_scalar("GATE_SDK_NATIVE_SRC").map_err(Fault::refused)?.trim_end_matches('/')),
        };
        match tables_in(&dir)? {
            None => knobs = format!("; {} not derived: no knob table directory {}", s.heading, dir),
            Some(now) => {
                let (base_name, base) = match args.get(5).filter(|a| !a.is_empty()) {
                    Some(b) => (b.clone(), tables_in(b)?.ok_or_else(|| Fault::refused(format!("base knob tables not found: {}", b)))?),
                    None => match previous_tag(note_v)? {
                        Some(t) => (t.clone(), Source::new(Some(&t), &dir).knobs()?),
                        None => ("no previous release".to_string(), BTreeSet::new()),
                    },
                };
                let gained = unnamed(now.difference(&base), &note_text, s);
                let lost = unnamed(base.difference(&now), &note_text, s);
                for (what, cost, names) in [
                    ("gained", "a reader going by the section misses a knob the release ships", gained),
                    ("lost", "a reader still setting it is never told", lost),
                ] {
                    if !names.is_empty() {
                        report.push(format!("  {}: {} by the knob tables of {} against {}, named nowhere in the section — {}; give each a bullet on the surface and in the note:", s.heading, what, dir, base_name, cost));
                        report.extend(names.iter().map(|k| format!("    {}", k)));
                    }
                }
                knobs = format!("; {} names every knob {} gained or lost against {}", s.heading, dir, base_name);
            }
        }
    }

    // spec: gate-sdk/SPEC.md §The kit-roots `gate_kit_roots` cohort — the two-direction comparison
    // is the set difference the contract states, which is not locale-dependent where a `comm` over
    // two sorted streams is
    let mut total = 0usize;
    let mut platforms_red = false;
    for (s, note_tokens, decl_tokens, drift) in &sets {
        let surface: BTreeSet<&str> = decl_tokens.iter().map(String::as_str).collect();
        let note: BTreeSet<&str> = note_tokens.iter().map(String::as_str).collect();
        total += note.len();
        let only_surface: Vec<&&str> = surface.difference(&note).collect();
        let only_note: Vec<&&str> = note.difference(&surface).collect();
        let (dropped, added) = grounds(s.role);
        let source = if s.role == Role::Platforms { "in the platforms-table diff" } else { "on the surface" };
        if !only_surface.is_empty() {
            report.push(format!("  {}: {}, missing from the note — {}:", s.heading, source, dropped));
            report.extend(only_surface.iter().map(|t| format!("    {}", t)));
        }
        if !only_note.is_empty() {
            let missing = if s.role == Role::Platforms { "missing from the platforms-table diff" } else { "missing from the surface" };
            report.push(format!("  {}: in the note, {} — {}:", s.heading, missing, added));
            report.extend(only_note.iter().map(|t| format!("    {}", t)));
        }
        if !drift.is_empty() {
            let what = if s.role == Role::Platforms {
                "the note's bullet is not its backticked triple, an em dash and the whole derived text, on one line"
            } else {
                "the problem-and-probe field the note carries differs from the surface's — carry the Problem clause and the probe's command over unedited"
            };
            report.push(format!("  {}: on both, {}:", s.heading, what));
            report.extend(drift.iter().map(|t| format!("    {}", t)));
        }
        platforms_red |= s.role == Role::Platforms && !(only_surface.is_empty() && only_note.is_empty() && drift.is_empty());
    }

    if !report.is_empty() {
        println!("{}: note {} (v{}, under composition) and the sets it is composed from disagree:", NAME, note_f, note_v.strip_prefix('v').unwrap_or(note_v));
        for line in report {
            println!("{}", line);
        }
        if let (true, Some((from, diff))) = (platforms_red, &derived) {
            println!("  the platforms-table diff ({}) derives these bullets — transcribe them:", from);
            if diff.is_empty() {
                println!("    None.");
            }
            for (t, what) in diff {
                println!("    - `{}` — {}", t, what);
            }
        }
        println!("  help: the note's declaration-bearing bullets are composed from {}'s bullets, lead tokens unchanged, and its Platforms bullets from the printed diff — bring them into agreement before the drain-and-stamp commit.", decl_file);
        return Ok(1);
    }

    let platforms = match &derived {
        Some((from, _)) => format!("; Platforms equals the platforms-table diff of {}", from),
        None if no_pages && release_sections::find(&roster, Role::Platforms).is_some() => format!("; Platforms not applicable: {} is empty", install_docs::KNOB),
        None => String::new(),
    };
    println!(
        "RELEASE-DECLARATION-PARITY: clean (note {} is under composition and its declaration-bearing sections equal {}, both directions{}{}; {} token(s))",
        note_f, decl_file, platforms, knobs, total
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(rows: &str) -> String {
        format!("<!-- platforms:begin -->\n| System | Minimum | Binary | Status |\n|---|---|---|---|\n{}<!-- platforms:end -->\n", rows)
    }

    #[test]
    fn a_swapped_problem_or_probe_on_a_shared_token_is_drift() {
        let s = &release_sections::parse(&["behavior: B"].map(String::from), &[]).expect("roster")[0];
        let of = |b: &str| fields(&format!("## B\n\n{}\n", b), s, TokenRule::Bolded);
        let surface = of("- **a** — x. Problem: p. Probe: `git log -1` — y.\n- **b** — x. Problem: p. Probe: none, z.");
        assert!(field_drift(&of("- **a** — edited prose. Problem:  p.  Probe: `git log -1` — other words.\n- **b** — x. Problem: p. Probe: none, z."), &surface).is_empty());
        assert_eq!(field_drift(&of("- **a** — x. Problem: p. Probe: `git log -2` — y.\n- **b** — x. Problem: p. Probe: none, z."), &surface), vec!["a (Probe)"]);
        assert_eq!(field_drift(&of("- **a** — x. Problem: q. Probe: `git log -1` — y.\n- **b** — x. Problem: p. Probe: none, z."), &surface), vec!["a (Problem)"]);
        assert_eq!(field_drift(&of("- **a** — x.\n- **b** — x. Problem: p. Probe: none, z."), &surface), vec!["a (field missing or malformed on one side)"]);
    }

    #[test]
    fn every_bullet_sharing_a_token_is_held_not_only_the_first() {
        let s = &release_sections::parse(&["behavior: B"].map(String::from), &[]).expect("roster")[0];
        let of = |b: &str| fields(&format!("## B\n\n{}\n", b), s, TokenRule::Bolded);
        let surface = of("- **a** — x. Problem: p. Probe: `git log -1` — y.\n- **a** — w. Problem: q. Probe: `git log -2` — y.");
        assert!(field_drift(&of("- **a** — w. Problem: q. Probe: `git log -2` — y.\n- **a** — x. Problem: p. Probe: `git log -1` — y."), &surface).is_empty(), "order is not drift");
        assert_eq!(field_drift(&of("- **a** — x. Problem: p. Probe: `git log -1` — y.\n- **a** — w. Problem: q. Probe: `git log -3` — y."), &surface), vec!["a (Probe)"], "the second bullet's probe is read");
        assert_eq!(field_drift(&of("- **a** — x. Problem: p. Probe: `git log -2` — y.\n- **a** — w. Problem: q. Probe: `git log -1` — y."), &surface), vec!["a (Problem and Probe paired across bullets)"]);
        assert_eq!(field_drift(&of("- **a** — x. Problem: p. Probe: `git log -1` — y."), &surface), vec!["a (bullet count under the token)"]);
    }

    #[test]
    fn a_shared_triple_s_bullet_opens_with_the_derived_text() {
        let s = &release_sections::parse(&["platforms: P"].map(String::from), &[]).expect("roster")[0];
        let diff: BTreeMap<String, String> = [("a-1", "removed (was Minimum v1, Status joined)"), ("b-1", "Minimum v1 → v2")]
            .iter()
            .map(|(t, w)| (t.to_string(), w.to_string()))
            .collect();
        let of = |b: &str| unopened(&format!("## P\n\n{}\n", b), s, &diff);
        assert!(of("- `a-1` — removed (was Minimum v1, Status joined)\n- `b-1` — Minimum v1 → v2. Upgrade the host first.").is_empty());
        assert_eq!(of("- `a-1` — no longer built.\n- `b-1` — Minimum v1 → v2"), vec!["a-1"]);
        assert_eq!(of("- `b-1` — Minimum v1 → v20"), vec!["b-1"], "a longer value is another value");
        for longer in ["v2.1", "v2-rc1", "v2.x — upgrade first"] {
            assert_eq!(of(&format!("- `b-1` — Minimum v1 → {}", longer)), vec!["b-1"], "{} is another value", longer);
        }
        for ended in ["v2.", "v2 - upgrade first", "v2; upgrade first", "v2 (upgrade first)"] {
            assert!(of(&format!("- `b-1` — Minimum v1 → {}", ended)).is_empty(), "{} ends the value", ended);
        }
        assert_eq!(of("- `b-1` Minimum v1 → v2"), vec!["b-1"], "the dash is part of the form");
        assert_eq!(of("- `b-1` - Minimum v1 → v2"), vec!["b-1"], "the dash is an em dash");
        assert_eq!(of("- `b-1` — Minimum v1\n  → v2"), vec!["b-1"], "the text stands on one line");
        assert!(of("- `c-1` — a triple outside the diff is the set comparison's finding.").is_empty());
    }

    #[test]
    fn the_table_reader_reads_every_compiled_row_and_family_and_no_other_name() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let read = |dir: &str| tables_in(&walk::child(root, dir).to_string_lossy());
        let compiled: BTreeSet<String> = crate::knobs::STATIC_KITS
            .iter()
            .flat_map(|k| k.rows.iter().map(|r| r.name).chain(k.families.iter().map(|f| f.prefix)))
            .map(str::to_string)
            .collect();
        assert_eq!(read("src/knobs").expect("the tables read"), Some(compiled));
        assert_eq!(read("absent").expect("absent is no fault"), None);
        assert_eq!(read("src/emit").err().map(|f| f.status()), Some(exit::REFUSED), "a directory with no row was not read");
    }

    #[test]
    fn a_name_is_read_off_the_code_and_not_off_a_comment_or_a_test() {
        let names = |text: &str| Code::read(text.to_string()).expect("reads").names();
        assert_eq!(names("/* Row::a(\"K_A\") */ Row::b(\n    // \"K_X\"\n    \"K_B\", \"\"), Row::c(m::K_C), Row::d(name) // Row::e(\"K_E\")\n"), ["\"K_B\"", "m::K_C"]);
        assert_eq!(names("#[cfg(test)]\nuse a::B;\nRow::a(\"K_A\");\n    #[cfg(test)]\n    fn t() { Row::b(\"K_B\"); }\nRow::c(\"K_C\");\n"), ["\"K_A\"", "\"K_C\""]);
        assert_eq!(names("&[#[cfg(test)] Row::a(\"K_A\", \"\"), Row::b(\"K_B\", \"\")]"), ["\"K_B\""]);
        assert_eq!(names("pub struct Family {\n    pub prefix: &'static str,\n}\n&[Family { inputs: &[], prefix: P_ }, k::Family {\n    prefix: \"K_F_\",\n    derive: None,\n}, SubFamily { prefix: \"K_S_\" }]"), ["P_", "\"K_F_\""]);
        assert_eq!(names("Row::a(concat!(\"K\", \"_A\"))"), ["concat!(   ,     )"], "an expression is no name, so the caller refuses it");
    }

    #[test]
    fn a_constant_is_read_wrapped_and_only_where_it_is_one_string() {
        let code = Code::read("// const A: &str = \"old\";\npub const A: &str =\n    \"K_A\";\nconst B: &'static str = \"K_B\";\nconst C: &[&str] = &[\"K_C\"];\nconst D: &str = A;\n".to_string()).expect("reads");
        assert_eq!(["A", "B", "C", "D", "E"].map(|n| code.constant(n)), [Some("K_A".to_string()), Some("K_B".to_string()), None, None, None]);
    }

    #[test]
    fn a_knob_is_named_only_whole_and_only_under_the_section() {
        let s = &release_sections::parse(&["knobs: K"].map(String::from), &[]).expect("roster")[0];
        let knobs: Vec<String> = ["KIT_A", "KIT_B", "KIT_C"].map(String::from).to_vec();
        let of = |t: &str| unnamed(knobs.iter(), t, s);
        assert_eq!(of("## K\n\nNone.\n\n## Other\n\n- `KIT_A`\n"), knobs, "another section names nothing here");
        assert_eq!(of("## K\n\n- `KIT_A_LONGER` — new\n- `KIT_B` → `KIT_C`\n"), vec!["KIT_A"]);
        assert!(of("## K\n\n- `KIT_A` — new, with\n  `KIT_B` and `KIT_C`.\n").is_empty());
    }

    #[test]
    fn a_triple_changes_when_added_removed_or_a_cell_moves() {
        let before = page("| A | v1 | `a-1` | joined |\n| B | v1 | `b-1` | joined |\n| C | v1 | `c-1` | held: x |\n| D | v1 | `d-1` | joined |\n");
        let after = page("| A | v1 | `a-1` | joined |\n| B | v2 | `b-1` | joined |\n| C | v1 | `c-1` | joined |\n| E | v1 | `e-1` | joined |\n");
        let d = changed(&declarations(&before), &declarations(&after));
        assert_eq!(d.keys().map(String::as_str).collect::<Vec<_>>(), vec!["b-1", "c-1", "d-1", "e-1"]);
        assert_eq!(d["b-1"], "Minimum v1 → v2");
        assert_eq!(d["c-1"], "Status held: x → joined");
        assert!(d["d-1"].starts_with("removed"));
        assert!(d["e-1"].starts_with("added"));
        assert!(changed(&declarations(""), &declarations("")).is_empty());
    }

    #[test]
    fn only_a_hold_of_a_joined_platform_derives_a_status_text_that_asks_for_an_act() {
        let asks = |was: &str, now: &str| {
            let row = |st: &str| declarations(&page(&format!("| A | v1 | `a-1` | {} |\n", st)));
            let text = changed(&row(was), &row(now)).remove("a-1").expect("the status moved");
            let act = crate::emit::release_table::bullet_needs_action(Role::Platforms, &format!("- `a-1` — {}", text));
            (text, act)
        };
        assert_eq!(asks("joined", "held: x"), ("Status joined → held: x".to_string(), true));
        assert_eq!(asks("held: x", "joined"), ("Status held: x → joined".to_string(), false));
        assert_eq!(asks("held: x", "held: y"), ("Status held: x → held: y".to_string(), false));
    }
}
