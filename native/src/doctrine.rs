// spec: doctrine-kit/SPEC.md §install-doctrine — idempotent insert/replace of the doctrine
// reference block between fixed markers in the always-loaded agent file, carrying the consumer's
// declared trims across the rewrite. Here: the digest and the preservation rule, nothing else.
use crate::exit::Fault;
use crate::marker;
use crate::walk;

const BEGIN: &str = "<!-- doctrine-kit:begin -->";
pub const END: &str = "<!-- doctrine-kit:end -->";

// spec: installer/SPEC.md §Selecting kits and gates — the agent file carries the block's markers
pub fn holds_block(agent_text: &str) -> bool {
    let has = |m: &str| agent_text.lines().any(|l| l.trim() == m);
    has(BEGIN) && has(END)
}

// spec: installer/SPEC.md §uninstall — a begin marker on a line of its own, paired or not, so a file
// whose pair the consumer broke is still read as one the block went into
pub fn opens_block(text: &[u8]) -> bool {
    marker::byte_lines(text).iter().any(|l| marked(l, BEGIN))
}

fn marked(line: &[u8], marker: &str) -> bool {
    line.strip_suffix(b"\r").unwrap_or(line) == marker.as_bytes()
}

// spec: doctrine-kit/SPEC.md §install-doctrine — one block, ending the file, is the block as the
// append left it, so the append's separator before it is this tool's too
fn closes(text: &[u8]) -> bool {
    let lines = marker::byte_lines(text);
    lines.iter().filter(|l| marked(l, BEGIN)).count() == 1 && lines.last().is_some_and(|l| marked(l, END))
}

// spec: installer/SPEC.md §uninstall — the bytes the file held before the append, `None` where text
// follows the block or a second block stands
pub fn before_block(path: &str, text: &[u8]) -> Result<Option<Vec<u8>>, String> {
    if closes(text) {
        marker::uninstalled(path, text, BEGIN, END)
    } else {
        Ok(None)
    }
}

// spec: doctrine-kit/SPEC.md §check-doctrine-registration — the doctrine-side section heading is
// kit mechanism (the kit ships DOCTRINE.md), never config.
const METH_SECTION: &str = "## Methodology-maintenance rules";

fn hlevel(line: &str) -> usize {
    let n = line.chars().take_while(|c| *c == '#').count();
    if n == 0 {
        return 0;
    }
    match line.chars().nth(n) {
        Some(c) if c.is_whitespace() => n,
        _ => 0,
    }
}

// spec: doctrine-kit/SPEC.md §install-doctrine — a rule opens on `<n>. **`, read exactly as
// check-doctrine-registration assertion C reads it: the bold lead-in, its trailing period dropped.
fn rule_name(line: &str) -> Option<String> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &line[digits..];
    let rest = rest.strip_prefix('.')?;
    let spaces = rest.chars().take_while(|c| c.is_whitespace()).count();
    if spaces == 0 {
        return None;
    }
    let rest = rest[spaces..].strip_prefix("**")?;
    let name = match rest.find("**") {
        Some(i) => &rest[..i],
        None => rest,
    };
    Some(name.trim_end_matches('.').to_string())
}

// spec: doctrine-kit/SPEC.md §install-doctrine — a rule's summary is read from its own `*Digest:*`
// trailer exactly as check-doctrine-registration assertion E counts it.
fn digest_trailer(line: &str) -> Option<String> {
    let body = line.trim_start().strip_prefix("*Digest:*")?;
    Some(body.trim().to_string())
}

struct Rule {
    name: String,
    trailers: usize,
    summary: String,
}

// spec: doctrine-kit/SPEC.md §install-doctrine — the rule walk, derived once rather than inside the
// digest renderer: a malformed doctrine must refuse the whole run, never leak through as a silently
// short digest. `None` is *no such section*, which the caller reports on its own terms.
fn walk_rules(text: &str) -> Option<Vec<Rule>> {
    let mut seen = false;
    let mut insec = false;
    let mut start_lvl = 0;
    let mut out: Vec<Rule> = Vec::new();
    for line in text.lines() {
        let lvl = hlevel(line);
        if !insec {
            if lvl > 0 && line.starts_with(METH_SECTION) {
                insec = true;
                seen = true;
                start_lvl = lvl;
            }
            continue;
        }
        if lvl > 0 && lvl <= start_lvl {
            insec = false;
            continue;
        }
        if let Some(name) = rule_name(line) {
            out.push(Rule {
                name,
                trailers: 0,
                summary: String::new(),
            });
        } else if let Some(value) = digest_trailer(line) {
            if let Some(cur) = out.last_mut() {
                cur.trailers += 1;
                if cur.trailers == 1 {
                    cur.summary = value;
                }
            }
        }
    }
    if !seen {
        return None;
    }
    Some(out)
}

// spec: doctrine-kit/SPEC.md §install-doctrine — the untrimmed digest: the always-loaded shape
// applied to the doctrine itself, a one-line-per-rule digest plus the markdown link to the file.
fn digest(doctrine_file: &str, rules: &[Rule]) -> Vec<String> {
    let mut out = vec![
        "## Delivery doctrine".to_string(),
        String::new(),
        format!(
            "The cross-kit delivery rules live in [{}]({}) — re-vendor to upgrade. The \
             always-loaded maintenance rules, one line each; the doctrine adds an \
             engineering-craft section behind the link:",
            doctrine_file, doctrine_file
        ),
        String::new(),
    ];
    for r in rules {
        out.push(format!("- **{}** — {}", r.name, r.summary));
    }
    out
}

// spec: doctrine-kit/SPEC.md §install-doctrine — a digest bullet's rule name, extracted exactly as
// check-doctrine-registration extracts it (assertion C), so the substitution keys on the same
// string the gate keys on.
fn bullet_name(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("- **")?;
    let close = rest.find("**")?;
    Some(&rest[..close])
}

// spec: doctrine-kit/SPEC.md §install-doctrine — the declared-trim grammar read exactly as
// check-doctrine-registration reads it (assertion B), so installer and gate never disagree about
// which rule a marker names.
fn trim_name(line: &str) -> Option<String> {
    let i = line.find("doctrine-digest-trim:")?;
    let rest = &line[i + "doctrine-digest-trim:".len()..];
    let rest = rest.trim_start();
    let name = match rest.find('—') {
        Some(j) => &rest[..j],
        None => rest,
    };
    Some(name.trim_end().to_string())
}

pub struct Report {
    pub line: String,
    pub findings: Vec<String>,
}

pub fn install(agent_file: &str, doctrine_file: &str) -> Result<Report, String> {
    place(std::path::Path::new(""), agent_file, doctrine_file, None, marker::install_block_asked)
}

// spec: gate-sdk/SPEC.md §lib/inject.sh — the arm's writer or the installer's, the one difference
// between their two installs
type InstallsBlock = fn(&str, &str, &str, &str) -> Result<String, String>;

// spec: doctrine-kit/SPEC.md §install-doctrine — the two paths are the block's SPELLING as well as
// its operands, so a caller installing into a tree it is not standing in passes the base separately
// and the two spellings unresolved; `link` is a spelling apart from the path read
pub fn install_in(
    base: &std::path::Path,
    agent_file: &str,
    doctrine_file: &str,
    link: Option<&str>,
) -> Result<Report, String> {
    place(base, agent_file, doctrine_file, link, marker::install_block)
}

fn place(
    base: &std::path::Path,
    agent_file: &str,
    doctrine_file: &str,
    link: Option<&str>,
    writer: InstallsBlock,
) -> Result<Report, String> {
    let agent_at = crate::walk::onto(base, agent_file).to_string_lossy().into_owned();
    let doctrine_at = crate::walk::onto(base, doctrine_file).to_string_lossy().into_owned();
    marker::target(&agent_at)?;
    if !std::path::Path::new(&agent_at).is_file() {
        return Err(format!(
            "agent file not found: {} — nothing to install into",
            agent_at
        ));
    }
    if !std::path::Path::new(&doctrine_at).is_file() {
        return Err(format!(
            "doctrine file not found: {} — nothing to derive the digest from",
            doctrine_at
        ));
    }
    let text = crate::fresh::read_captured(&doctrine_at)?;
    let rules = walk_rules(&text).ok_or_else(|| {
        format!(
            "no '{}' section in {} — cannot derive the digest from an unreadable rule set",
            METH_SECTION, doctrine_file
        )
    })?;
    for r in &rules {
        if r.trailers != 1 {
            return Err(format!(
                "methodology rule '{}' carries {} *Digest:* trailer(s) in {}, want exactly one — \
                 refusing to emit a digest missing or double-sourcing its bullet",
                r.name, r.trailers, doctrine_file
            ));
        }
    }
    if rules.is_empty() {
        return Err(format!(
            "no methodology rules found under '{}' in {} — refusing to install an empty digest",
            METH_SECTION, doctrine_file
        ));
    }

    // spec: doctrine-kit/SPEC.md §install-doctrine — the round-trip's read half: the block as it
    // stands is the only record of what the consumer declared, so it is harvested before the
    // rewrite that would erase it.
    let agent_text = crate::fresh::read_captured(&agent_at)?;
    let current = marker::read_block(&agent_text, BEGIN, END);
    let mut order: Vec<String> = Vec::new();
    let mut lines: Vec<(String, String)> = Vec::new();
    let mut dupes: Vec<String> = Vec::new();
    for line in current.lines() {
        let Some(name) = trim_name(line) else { continue };
        if name.is_empty() {
            continue;
        }
        if order.contains(&name) {
            dupes.push(name);
            continue;
        }
        lines.push((name.clone(), line.to_string()));
        order.push(name);
    }
    let trim_of = |name: &str| {
        lines
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, l)| l.clone())
    };

    let link = link.unwrap_or(doctrine_file);
    let body_lines = digest(link, &rules);
    let orphans: Vec<String> = order
        .iter()
        .filter(|n| !rules.iter().any(|r| r.name == **n))
        .cloned()
        .collect();

    // spec: doctrine-kit/SPEC.md §install-doctrine — the emit: a trimmed rule's marker replaces its
    // bullet *in place*, because a block carrying both would satisfy the gate while handing back
    // the rule the consumer removed.
    let mut block: Vec<String> = Vec::new();
    for line in &body_lines {
        match bullet_name(line).and_then(trim_of) {
            Some(marker_line) => block.push(marker_line),
            None => block.push(line.clone()),
        }
    }
    // spec: doctrine-kit/SPEC.md §install-doctrine — a trim naming no live rule has no bullet
    // position to take, so it is carried at the digest's end rather than dropped.
    for name in &orphans {
        if let Some(l) = trim_of(name.as_str()) {
            block.push(l);
        }
    }

    let action = writer(&agent_at, BEGIN, END, &format!("{}\n", block.join("\n")))?;

    // spec: doctrine-kit/SPEC.md §install-doctrine — findings go to stderr, the one channel the
    // install path does not discard, so a reconciliation the consumer owes is never silent.
    let mut findings: Vec<String> = Vec::new();
    for name in &orphans {
        findings.push(format!(
            "declared trim names '{}', which no rule in the current doctrine digest matches — \
             carried forward unchanged; adopt the renamed rule or drop the marker",
            name
        ));
    }
    for name in &dupes {
        findings.push(format!(
            "duplicate declared trim for '{}' — the first is carried, the duplicate dropped",
            name
        ));
    }

    let mut tail = String::new();
    if !orphans.is_empty() {
        tail.push_str(&format!(", {} unmatched", orphans.len()));
    }
    if !dupes.is_empty() {
        tail.push_str(&format!(", {} duplicate", dupes.len()));
    }
    Ok(Report {
        line: format!(
            "{} the doctrine reference block in {} (link → {}); {} declared trim(s) carried{}",
            action,
            agent_file,
            link,
            order.len(),
            tail
        ),
        findings,
    })
}

// spec: doctrine-kit/SPEC.md §install-doctrine — `--remove` is the insert path reversed over the
// same marker pair. It harvests no trims and derives no digest — a removal has nothing to carry
// forward — and reports what it did on the same channel the insert path reports on.
// spec: installer/SPEC.md §uninstall — a block still ending the file takes its separator with it, so
// a file the append went into reads its own bytes again
pub fn remove(agent_file: &str) -> Result<String, String> {
    if std::fs::read(agent_file).is_ok_and(|t| closes(&t)) {
        return take_out(agent_file, marker::uninstall_block);
    }
    take_out(agent_file, marker::remove_block)
}

// spec: installer/SPEC.md §uninstall — the removal's refusals, readable before a caller's first
// deletion: it answers as `remove` would and writes nothing
pub fn removable(agent_file: &str) -> Result<(), String> {
    present(agent_file)?;
    marker::installable(agent_file, BEGIN, END)
}

fn present(agent_file: &str) -> Result<(), String> {
    marker::target(agent_file)?;
    if !std::path::Path::new(agent_file).is_file() {
        return Err(format!(
            "agent file not found: {} — nothing to remove",
            agent_file
        ));
    }
    Ok(())
}

fn take_out(agent_file: &str, writer: fn(&str, &str, &str) -> Result<bool, String>) -> Result<String, String> {
    present(agent_file)?;
    if writer(agent_file, BEGIN, END)? {
        Ok(format!(
            "removed the doctrine reference block from {}",
            agent_file
        ))
    } else {
        Ok(format!(
            "no doctrine reference block found in {} — nothing to remove",
            agent_file
        ))
    }
}

// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` on `--install-lifecycle`'s
// precedent: the member mutates a file and emits no document, and it reads two knobs a
// hardcoded flag would hide from the knob-file derivation.
pub const KNOBS: &[&str] = &["DOCTRINE_KIT_AGENT_FILE", "DOCTRINE_KIT_DOCTRINE_FILE"];

pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok(report) => {
            for f in &report.findings {
                eprintln!("install-doctrine: {}", f);
            }
            println!("install-doctrine: {}", report.line);
            0
        }
        Err(e) => {
            eprintln!("install-doctrine: {}", e);
            e.status()
        }
    }
}

// spec: doctrine-kit/SPEC.md §install-doctrine — the positional overrides
// `[agent-file [doctrine-file]]` and `--remove [agent-file]`; each names the file the rule writes
// into rather than selecting where configuration comes from, so each arrives as argv.
fn dispatch(args: &[String]) -> Result<Report, Fault> {
    let removing = args.first().map(String::as_str) == Some("--remove");
    let rest: &[String] = if removing { &args[1..] } else { args };
    if let Some(a) = rest.first().filter(|a| a.starts_with('-')) {
        return Err(Fault::usage(format!("unknown option: {}", a)));
    }
    let agent = match rest.first().filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => walk::knob_scalar("DOCTRINE_KIT_AGENT_FILE").map_err(Fault::refused)?,
    };
    if removing {
        return take_out(&agent, marker::remove_block_asked)
            .map(|line| Report {
                line,
                findings: Vec::new(),
            })
            .map_err(Fault::input);
    }
    let doctrine = match rest.get(1).filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => walk::knob_scalar("DOCTRINE_KIT_DOCTRINE_FILE").map_err(Fault::refused)?,
    };
    install(&agent, &doctrine).map_err(Fault::input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCTRINE: &str = "\
# Doctrine

## Methodology-maintenance rules

1. **First rule.** Body text.

   *Digest:* the first rule's one-liner.

2. **Second rule.** More body.

   *Digest:* the second rule's one-liner.

## Something else

3. **Not a rule.** Outside the section.
";

    fn scratch(label: &str) -> crate::scratch::Scratch {
        let dir = crate::scratch::temp(format!(
            "cw-doctrine-{}.{}",
            label,
            std::process::id()
        ));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("cannot make the scratch tree");
        dir
    }

    // spec: doctrine-kit/SPEC.md §install-doctrine — installing under a base renders the consumer's
    // own relative link and never the installing machine's absolute path.
    #[test]
    fn installing_under_a_base_renders_the_relative_link_and_not_the_base() {
        let dir = scratch("base");
        std::fs::create_dir_all(dir.join("doctrine-kit")).expect("cannot make the kit dir");
        std::fs::write(dir.join("doctrine-kit/DOCTRINE.md"), DOCTRINE).expect("cannot seed doctrine");
        std::fs::write(dir.join("CLAUDE.md"), "# CLAUDE.md\n\nx\n").expect("cannot seed the agent file");
        install_in(&dir, "CLAUDE.md", "doctrine-kit/DOCTRINE.md", None).expect("the install refused");
        let got = std::fs::read_to_string(dir.join("CLAUDE.md")).expect("cannot read the agent file");
        assert!(got.contains("[doctrine-kit/DOCTRINE.md](doctrine-kit/DOCTRINE.md)"));
        assert!(!got.contains(&dir.to_string_lossy().into_owned()));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: doctrine-kit/SPEC.md §install-doctrine — a link spelling apart from the read path is what
    // the block links, the digest still derived from the file read
    #[test]
    fn a_link_spelling_apart_from_the_read_path_is_what_the_block_links() {
        let dir = scratch("linked");
        let read = dir.join("payload-DOCTRINE.md");
        std::fs::write(&read, DOCTRINE).expect("cannot seed doctrine");
        std::fs::write(dir.join("CLAUDE.md"), "# CLAUDE.md\n").expect("cannot seed the agent file");
        let url = "https://example.invalid/blob/abc/doctrine-kit/DOCTRINE.md";
        let report = install_in(&dir, "CLAUDE.md", &read.to_string_lossy(), Some(url)).expect("the install refused");
        let got = std::fs::read_to_string(dir.join("CLAUDE.md")).expect("cannot read the agent file");
        assert!(got.contains(&format!("[{}]({})", url, url)), "{}", got);
        assert!(got.contains("- **First rule** —"), "{}", got);
        assert!(!got.contains(&read.to_string_lossy().into_owned()), "{}", got);
        assert!(report.line.contains(url), "{}", report.line);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — the CLAUDE.md-to-AGENTS.md link stands and its file
    // carries the block, and a dangling one is the link refusal, not an absent agent file
    #[cfg(unix)]
    #[test]
    fn a_linked_agent_file_takes_the_block_through_its_link() {
        let dir = scratch("link");
        std::fs::create_dir_all(dir.join(".git")).expect("cannot make the repository marker");
        std::fs::create_dir_all(dir.join("doctrine-kit")).expect("cannot make the kit dir");
        std::fs::write(dir.join("doctrine-kit/DOCTRINE.md"), DOCTRINE).expect("cannot seed doctrine");
        std::fs::write(dir.join("AGENTS.md"), "# AGENTS.md\n").expect("cannot seed the agent file");
        std::os::unix::fs::symlink("AGENTS.md", dir.join("CLAUDE.md")).expect("cannot link");
        std::os::unix::fs::symlink("gone.md", dir.join("GONE.md")).expect("cannot link");
        install_in(&dir, "CLAUDE.md", "doctrine-kit/DOCTRINE.md", None).expect("the install refused");
        assert!(std::fs::symlink_metadata(dir.join("CLAUDE.md")).expect("stat").file_type().is_symlink());
        let got = std::fs::read_to_string(dir.join("AGENTS.md")).expect("cannot read the agent file");
        assert!(got.contains(BEGIN), "{}", got);
        let Err(err) = install_in(&dir, "GONE.md", "doctrine-kit/DOCTRINE.md", None) else {
            panic!("a dangling link installed");
        };
        assert!(err.contains("resolves to no file"), "{}", err);
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: doctrine-kit/SPEC.md §install-doctrine — the walk reads a rule's name as assertion C
    // does and its summary off the rule's own trailer, and it stops at the next heading of the
    // section's own level or above.
    #[test]
    fn the_walk_reads_the_rules_of_that_section_and_no_others() {
        let rules = walk_rules(DOCTRINE).expect("the section was not found");
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].name, "First rule");
        assert_eq!(rules[0].summary, "the first rule's one-liner.");
        assert_eq!(rules[0].trailers, 1);
        assert_eq!(rules[1].name, "Second rule");
        assert!(walk_rules("# no such section\n").is_none());
        assert_eq!(rule_name("1. **Named.** rest"), Some("Named".to_string()));
        assert_eq!(rule_name("- **Not numbered**"), None);
        assert_eq!(hlevel("#no-space"), 0);
    }

    // spec: doctrine-kit/SPEC.md §install-doctrine — the round trip: a declared trim replaces its
    // bullet in place on the next run, a duplicate is dropped with a finding, and a trim naming no
    // live rule is carried at the digest's end rather than lost.
    #[test]
    fn a_declared_trim_takes_its_bullets_place_and_an_orphan_is_carried() {
        let dir = scratch("trim");
        let doc = walk::child(&dir, "DOCTRINE.md").display().to_string();
        let agent = walk::child(&dir, "AGENT.md").display().to_string();
        std::fs::write(&doc, DOCTRINE).expect("cannot write the scratch doctrine");
        std::fs::write(&agent, "# Agent\n\nResident.\n").expect("cannot write the scratch agent");

        let first = install(&agent, &doc).expect("the first install failed");
        assert!(first.line.starts_with("appended "), "{}", first.line);
        let body = std::fs::read_to_string(&agent).expect("cannot read back");
        assert!(body.contains("- **First rule** — the first rule's one-liner."));

        let trimmed = body.replace(
            "- **First rule** — the first rule's one-liner.",
            "<!-- doctrine-digest-trim: First rule — not our practice -->\n<!-- doctrine-digest-trim: First rule — a duplicate -->\n<!-- doctrine-digest-trim: Gone rule — an orphan -->",
        );
        std::fs::write(&agent, trimmed).expect("cannot write the trimmed agent");

        let second = install(&agent, &doc).expect("the second install failed");
        assert!(second.line.starts_with("replaced "), "{}", second.line);
        assert!(second.line.contains("2 declared trim(s) carried, 1 unmatched, 1 duplicate"));
        assert_eq!(second.findings.len(), 2);
        let body = std::fs::read_to_string(&agent).expect("cannot read back");
        assert!(
            !body.contains("- **First rule** —"),
            "the trimmed rule's bullet came back"
        );
        assert!(body.contains("doctrine-digest-trim: First rule — not our practice"));
        assert!(body.contains("doctrine-digest-trim: Gone rule — an orphan"));
        assert!(body.contains("- **Second rule** — the second rule's one-liner."));
        assert_eq!(
            body.matches("doctrine-digest-trim: First rule").count(),
            1,
            "the duplicate trim was carried too"
        );

        // spec: doctrine-kit/SPEC.md §install-doctrine — the removal path, idempotent, and a
        // reinstall afterwards restores the block.
        assert!(remove(&agent).expect("the removal failed").starts_with("removed "));
        assert!(remove(&agent)
            .expect("the second removal failed")
            .starts_with("no doctrine reference block"));
        assert!(install(&agent, &doc).is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — the arm refuses a rewrite of a file its mode denies and
    // passes one that changes nothing; the installer's verbs replace that file, as installer/SPEC.md rules,
    // where a rename asks the directory alone: on Windows it refuses a read-only target
    #[test]
    fn the_arm_refuses_a_denied_file_and_the_installers_verbs_replace_it() {
        let _knobs = crate::knobenv::lock();
        let dir = scratch("denied");
        let doc = walk::child(&dir, "DOCTRINE.md").display().to_string();
        let agent = walk::child(&dir, "AGENT.md").display().to_string();
        let read = || std::fs::read_to_string(&agent).expect("cannot read the scratch agent");
        std::fs::write(&doc, DOCTRINE).expect("cannot write the scratch doctrine");
        std::fs::write(&agent, "# Agent\n").expect("cannot write the scratch agent");
        let case = "the_arm_refuses_a_denied_file_and_the_installers_verbs_replace_it";
        let Some(held) = crate::emit::rewrite::tests::Denied::new(&agent, case) else { return };
        let on_agent = |flag: Option<&str>| run(&flag.into_iter().chain([agent.as_str()]).map(String::from).collect::<Vec<_>>());
        assert_eq!(on_agent(Some("--remove")), 0, "a removal with no block to remove asked for the file");
        assert!(install(&agent, &doc).err().expect("the arm replaced a denied file").contains("nothing written"));
        assert_eq!(read(), "# Agent\n");
        let verb = || install_in(std::path::Path::new(""), &agent, &doc, None);
        let held = if cfg!(windows) {
            assert!(verb().is_err(), "a rename replaced a read-only file");
            assert_eq!(read(), "# Agent\n");
            drop(held);
            assert!(verb().is_ok(), "the installer's verb refused");
            None
        } else {
            assert!(verb().is_ok(), "the installer's verb refused");
            Some(held)
        };
        let placed = read();
        assert!(placed.contains(BEGIN), "{}", placed);
        drop(held);
        let held = crate::emit::rewrite::tests::Denied::new(&agent, case);
        install(&agent, &doc).expect("an install that changes nothing asked for the file");
        assert_eq!(on_agent(Some("--remove")), crate::exit::TOOL);
        assert_eq!(read(), placed);
        if cfg!(windows) {
            assert!(remove(&agent).is_err(), "a rename replaced a read-only file");
            assert_eq!(read(), placed);
            drop(held);
        }
        remove(&agent).expect("the installer's verb refused");
        assert!(!read().contains(BEGIN));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: doctrine-kit/SPEC.md §install-doctrine — a rule carrying no trailer, or two, refuses
    // the whole run rather than emitting a digest missing or double-sourcing its bullet.
    #[test]
    fn a_rule_without_exactly_one_trailer_refuses_the_run() {
        let _knobs = crate::knobenv::lock();
        let dir = scratch("refuse");
        let doc = walk::child(&dir, "DOCTRINE.md").display().to_string();
        let agent = walk::child(&dir, "AGENT.md").display().to_string();
        std::fs::write(&agent, "# Agent\n").expect("cannot write the scratch agent");
        std::fs::write(
            &doc,
            "## Methodology-maintenance rules\n\n1. **Bare.** No trailer.\n",
        )
        .expect("cannot write the scratch doctrine");
        assert!(install(&agent, &doc).is_err());
        std::fs::write(
            &doc,
            "## Methodology-maintenance rules\n\n1. **Twice.** Body.\n\n   *Digest:* one.\n\n   *Digest:* two.\n",
        )
        .expect("cannot write the scratch doctrine");
        assert!(install(&agent, &doc).is_err());
        std::fs::write(&doc, "## Methodology-maintenance rules\n\nNo rules here.\n")
            .expect("cannot write the scratch doctrine");
        assert!(install(&agent, &doc).is_err());
        assert!(install("/checkwright-no-such-agent", &doc).is_err());
        assert_eq!(run(&["--nope".to_string()]), 2);
        std::fs::remove_dir_all(&dir).ok();
    }
}
