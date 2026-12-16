// spec: gate-sdk/SPEC.md §lib/declaration.sh — the declaration grammar's compiled holder, pure
// over text so the caller keeps the *missing file is the empty set* rule and this module reaches
// no filesystem
// spec: gate-sdk/SPEC.md §lib/declaration.sh — the trichotomy is a type here rather than the
// shell's status code, so a caller cannot reach a token list without having matched the
// resolved-empty arm; nothing else about the grammar changes
// spec: gate-sdk/SPEC.md §lib/declaration.sh — the grammar's only holder since the 2026-09-03 cut
// deleted the shell form: every "shell holder" below names the implementation this one was ported
// from, never a live second side to hold equal

// spec: gate-sdk/SPEC.md §lib/declaration.sh — awk's `[[:space:]]` in the C locale, as a byte
// class: a Unicode predicate would classify bytes the shell holder never treats as blank
fn is_blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\x0b' | b'\x0c')
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — awk's record split, which keeps a `\r` inside the
// record and processes a final unterminated line; `str::lines` strips the `\r` and would let a
// CRLF token pass here while the shell holder refused it
fn split_lines(text: &str) -> Vec<&str> {
    let mut v: Vec<&str> = text.split('\n').collect();
    if v.last() == Some(&"") {
        v.pop();
    }
    v
}

fn has_content(line: &str) -> bool {
    line.bytes().any(|b| !is_blank(b))
}

fn skip_blanks(line: &str) -> &str {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() && is_blank(b[i]) {
        i += 1;
    }
    &line[i..]
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — `^##[[:space:]]`: a container heading, which a
// deeper heading is not, so a subsection does not close the section being read
fn is_container_heading(line: &str) -> bool {
    let b = line.as_bytes();
    b.len() >= 3 && b[0] == b'#' && b[1] == b'#' && is_blank(b[2])
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — `^##[[:space:]]+<name>[[:space:]]*$`, with the
// name matched literally where the shell holder interpolates it into an ERE: the two agree for
// every name without an ERE metacharacter, which a fixed heading in a governed grammar is.
// spec: gate-sdk/SPEC.md §lib/declaration.sh — a section arrives as its name set, a heading and its
// aliases, and a container heading opens it when it names any member
fn heading_names(line: &str, names: &[&str]) -> bool {
    let rest = &line[2..];
    let named = skip_blanks(rest);
    if named.len() == rest.len() {
        return false;
    }
    names.iter().any(|n| match named.strip_prefix(n) {
        Some(tail) => !has_content(tail),
        None => false,
    })
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — `^[[:space:]]*[-*][[:space:]]+`, the container's
// whole predicate: what follows the marker is the token predicate's business, never this one's
fn bullet_body(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() && is_blank(b[i]) {
        i += 1;
    }
    if i >= b.len() || (b[i] != b'-' && b[i] != b'*') {
        return None;
    }
    i += 1;
    let marker_end = i;
    while i < b.len() && is_blank(b[i]) {
        i += 1;
    }
    if i == marker_end {
        return None;
    }
    line.get(i..)
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — a backticked lead is the span *directly* after the
// marker: anything else yields no token rather than a stripped one, which is what keeps the bolded
// spellings visible instead of silent
fn lead_split(line: &str) -> Option<(&str, &str)> {
    let body = bullet_body(line)?;
    let inner = body.strip_prefix('`')?;
    let end = inner.find('`')?;
    Some((inner.get(..end)?, inner.get(end + 1..)?))
}

fn lead_token(line: &str) -> Option<&str> {
    lead_split(line).map(|(t, _)| t)
}

// spec: installer/SPEC.md §The releases table — what a knob bullet carries after its lead token,
// where a rename's or a removal's arrow stands
pub fn after_lead_token(line: &str) -> Option<&str> {
    lead_split(line).map(|(_, rest)| rest)
}

// spec: installer/SPEC.md §The releases table — the openings of a derived platforms bullet that ask for
// an act, which check-release-declaration-parity writes its text from
pub const PLATFORM_REMOVED: &str = "removed";
pub const PLATFORM_MINIMUM: &str = "Minimum";
pub const PLATFORM_HELD: &str = "Status joined → held";

// spec: installer/SPEC.md §The releases table — a bullet's own text, its lead token and the dash after
// it gone; none where no dash follows the token
pub fn after_lead_dash(line: &str) -> Option<&str> {
    after_lead_token(line)?.trim_start().strip_prefix('—').map(str::trim)
}

// spec: installer/SPEC.md §impact — a bullet's text before its problem-and-probe field, the corpus a
// reader of the change's own text takes, so a probe's command never widens it
pub fn declaration(bullet: &str) -> &str {
    bullet.find(PROBLEM).map_or(bullet, |i| &bullet[..i])
}

pub const PROBLEM: &str = "Problem: ";
pub const PROBE: &str = "Probe: ";

// spec: installer/SPEC.md §The upgrade contract — what follows a bullet's lead token under its role's
// rule, the closing delimiter included in the lead, so a label inside the token is never the field's
pub fn after_lead(line: &str, rule: TokenRule) -> Option<&str> {
    rule_token(line, rule)?;
    match rule {
        TokenRule::Bolded => {
            let inner = bullet_body(line)?.strip_prefix("**")?;
            inner.get(inner.find("**")? + 2..)
        }
        _ => after_lead_token(line),
    }
}

// spec: installer/SPEC.md §The upgrade contract — the problem-and-probe field after the lead token,
// each label at its first occurrence; returns the Problem clause and the probe's command or `none`,
// whitespace collapsed
pub fn field(line: &str, rule: TokenRule) -> Option<(String, String)> {
    let rest = after_lead(line, rule)?;
    let (p, q) = (rest.find(PROBLEM)?, rest.find(PROBE)?);
    let clause_at = p + PROBLEM.len();
    if q < clause_at {
        return None;
    }
    let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let problem = squash(&rest[clause_at..q]);
    if problem.is_empty() {
        return None;
    }
    let probe = &rest[q + PROBE.len()..];
    let meant = |r: &str| r.chars().any(char::is_alphanumeric);
    if let Some(span) = probe.strip_prefix('`') {
        let e = span.find('`')?;
        let command = squash(&span[..e]);
        return (!command.is_empty() && meant(&span[e + 1..])).then_some((problem, command));
    }
    let reason = probe.strip_prefix("none").filter(|r| !r.starts_with(|c: char| c.is_alphanumeric()))?;
    meant(reason).then(|| (problem, "none".to_string()))
}

// spec: gate-sdk/SPEC.md §check-tightened-gates-grammar — whether a probe command runs the gate: after
// the leading words and any assignment that only picks the binary, a program word naming the gate
// binary or a front end, then the gate as an operand of a running form
pub fn probe_runs_gate(command: &str, gate: &str) -> bool {
    crate::bashscan::split_commands(command).iter().any(|segment| {
        let words: Vec<&str> = segment.split_whitespace().map(|w| w.trim_matches(['"', '\''])).collect();
        let mut rest = words.as_slice();
        while let [word, after @ ..] = rest {
            rest = match *word {
                "bash" | "sh" | "env" => after,
                "pwsh" => &after[after.iter().position(|w| w.eq_ignore_ascii_case("-File")).map_or(0, |i| i + 1)..],
                w if w.starts_with("GATE_SDK_NATIVE_BIN=") => after,
                _ => break,
            };
        }
        let [program, operands @ ..] = rest else { return false };
        let file = program.rsplit(['/', '\\']).next().unwrap_or_default();
        !program.contains('=')
            && matches!(file, "checkwright-gates" | "checkwright-gates.exe" | "run-gates.sh" | "run-gates.ps1")
            && names_run_gate(operands, gate)
    })
}

// spec: gate-sdk/SPEC.md §check-tightened-gates-grammar — the running forms: the gate as the first
// operand, or named to the battery's own options short of `--for` and `--`; any other arm only reads
// the name
fn names_run_gate(operands: &[&str], gate: &str) -> bool {
    const BATTERY: &[&str] = &["--run", "--json", "--require-applicable", "--gates-dir", "--only"];
    let Some(first) = operands.first() else { return false };
    *first == gate
        || BATTERY.contains(&first.split('=').next().unwrap_or_default())
            && operands
                .iter()
                .take_while(|w| !matches!(**w, "--" | "--for"))
                .any(|w| w.trim_start_matches("--only=").split(',').any(|n| n == gate))
}

fn bold_lead(line: &str) -> Option<&str> {
    let body = bullet_body(line)?;
    let inner = body.strip_prefix("**")?;
    let end = inner.find("**")?;
    let b = inner.as_bytes();
    let (mut s, mut e) = (0, end);
    while s < e && is_blank(b[s]) {
        s += 1;
    }
    while e > s && is_blank(b[e - 1]) {
        e -= 1;
    }
    inner.get(s..e)
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — each declaration-bearing section's lead-token rule;
// the caller names the rule with the section, so the holder still carries no section name
#[derive(Clone, Copy)]
pub enum TokenRule {
    GateName,
    Backticked,
    Bolded,
}

fn rule_token(line: &str, rule: TokenRule) -> Option<&str> {
    let t = match rule {
        TokenRule::GateName => return lead_token(line).filter(|t| is_token(t)),
        TokenRule::Backticked => lead_token(line)?,
        TokenRule::Bolded => bold_lead(line)?,
    };
    if has_content(t) {
        Some(t)
    } else {
        None
    }
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — one bullet's lead token under a section's rule, the
// read `section_tokens` takes per bullet, for a caller that needs the token beside its own bullet
pub fn bullet_token(line: &str, rule: TokenRule) -> Option<&str> {
    rule_token(line, rule)
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — the first container heading that opens the section,
// as the text spells the name it matched, alias or not
pub fn section_heading<'a>(text: &'a str, section: &[&str]) -> Option<&'a str> {
    split_lines(text)
        .into_iter()
        .find(|l| is_container_heading(l) && heading_names(l, section))
        .map(|l| {
            let named = skip_blanks(&l[2..]);
            let b = named.as_bytes();
            let mut e = b.len();
            while e > 0 && is_blank(b[e - 1]) {
                e -= 1;
            }
            &named[..e]
        })
}

fn is_token(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !b[0].is_ascii_alphabetic() {
        return false;
    }
    b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'-')
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — an explicit `None` body, read off the first line
// carrying content inside the named container
fn opens_with_none(line: &str) -> bool {
    let t = skip_blanks(line);
    let rest = match t.strip_prefix("None").or_else(|| t.strip_prefix("none")) {
        Some(r) => r,
        None => return false,
    };
    match rest.as_bytes().first() {
        None => true,
        Some(b) => !b.is_ascii_alphanumeric(),
    }
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — every line the container holds, for the caller that
// reads a section's non-bullet grammar. `None` is *the section is absent*.
pub fn section_lines<'a>(text: &'a str, section: &[&str]) -> Option<Vec<&'a str>> {
    let mut found = false;
    let mut inside = false;
    let mut out: Vec<&str> = Vec::new();
    for line in split_lines(text) {
        if is_container_heading(line) {
            inside = heading_names(line, section);
            found |= inside;
            continue;
        }
        if inside {
            out.push(line);
        }
    }
    if found {
        Some(out)
    } else {
        None
    }
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — the container arm alone, for the caller that needs
// bullets without the token predicate. `None` is *the section is absent*, which the shell holder
// reports as a status rather than as a value.
pub fn section_bullets<'a>(text: &'a str, section: &[&str]) -> Option<Vec<&'a str>> {
    section_lines(text, section).map(|l| l.into_iter().filter(|l| bullet_body(l).is_some()).collect())
}

// spec: gate-sdk/SPEC.md §check-break-declared — every top-level bullet under any container
// heading, its marker at column zero
pub fn top_level_bullets(text: &str) -> Vec<&str> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in split_lines(text) {
        if is_container_heading(line) {
            inside = true;
        } else if inside && !line.starts_with(|c: char| c.is_whitespace()) && bullet_body(line).is_some() {
            out.push(line);
        }
    }
    out
}

fn section_is_none(text: &str, section: &[&str]) -> bool {
    let mut found = false;
    let mut inside = false;
    let mut seen = false;
    let mut none = false;
    for line in split_lines(text) {
        if is_container_heading(line) {
            inside = heading_names(line, section);
            found |= inside;
            continue;
        }
        if inside && !seen && has_content(line) {
            seen = true;
            none = opens_with_none(line);
        }
    }
    found && none
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — the markdown arm's verdict; `Tokens` is non-empty
// by construction and `Unparsed` is the caller's finding list, empty where the container held no
// bullet at all.
// spec: gate-sdk/SPEC.md §lib/declaration.sh — `Unparsed` leads with any token the shell holder
// had already printed before it met the first offender: that holder emits tokens as it walks and
// appends the offenders, and a port reproduces the rules it ports rather than fixing them.
pub enum SectionVerdict {
    Absent,
    ExplicitNone,
    Tokens(Vec<String>),
    Unparsed(Vec<String>),
}

pub fn section_tokens(text: &str, section: &[&str], rule: TokenRule) -> SectionVerdict {
    let bullets = match section_bullets(text, section) {
        None => return SectionVerdict::Absent,
        Some(b) => b,
    };
    if bullets.is_empty() && section_is_none(text, section) {
        return SectionVerdict::ExplicitNone;
    }
    let mut tokens: Vec<String> = Vec::new();
    let mut bad: Vec<String> = Vec::new();
    for line in bullets {
        if !has_content(line) {
            continue;
        }
        match rule_token(line, rule) {
            Some(t) => tokens.push(t.to_string()),
            None => bad.push(line.to_string()),
        }
    }
    if bad.is_empty() && !tokens.is_empty() {
        return SectionVerdict::Tokens(tokens);
    }
    tokens.extend(bad);
    SectionVerdict::Unparsed(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORPUS: &str = "\
## Alpha

- `alpha-one` — resolved.
- `alpha-two` — resolved.

### Deeper

- `alpha-three` — a deeper heading does not close the container.

## Beta

None, and the trailing clause rides the explicit empty set.

## Gamma

## Delta

- **delta-one** — bolded, so no token is read here.
- **`delta-two`** — bold-and-backticked, the same silence by a second spelling.

## Epsilon

- `epsilon-one` — readable.
- see `epsilon-two` — a lead token not directly after the marker.

## Zeta

Prose only: not `None`, and no bullet at all, so the parse resolves to an empty
set the section contradicts.

## Eta

- `eta-one` — resolved.

None of the above reaches a vendored tree that shadows it.
";

    fn gate_tokens(section: &str) -> SectionVerdict {
        section_tokens(CORPUS, &[section], TokenRule::GateName)
    }

    #[test]
    fn the_container_arm_reports_absence_as_a_value_and_collects_across_subheadings() {
        assert!(section_bullets(CORPUS, &["Missing"]).is_none());
        assert_eq!(section_bullets(CORPUS, &["Alpha"]).expect("absent").len(), 3);
        assert_eq!(section_bullets(CORPUS, &["Gamma"]).expect("absent").len(), 0);
    }

    #[test]
    fn every_arm_of_the_trichotomy_is_reachable_and_distinct() {
        assert!(matches!(
            gate_tokens("Missing"),
            SectionVerdict::Absent
        ));
        assert!(matches!(
            gate_tokens("Beta"),
            SectionVerdict::ExplicitNone
        ));
        match gate_tokens("Alpha") {
            SectionVerdict::Tokens(t) => assert_eq!(t, vec!["alpha-one", "alpha-two", "alpha-three"]),
            _ => panic!("a resolving container did not report tokens"),
        }
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — both spellings the corpus actually carried,
        // bolded and bold-and-backticked, refused in one container rather than one at a time.
        match gate_tokens("Delta") {
            SectionVerdict::Unparsed(b) => {
                assert!(b[0].starts_with("- **delta-one"));
                assert!(b[1].starts_with("- **`delta-two`"));
                assert_eq!(b.len(), 2);
            }
            _ => panic!("an unreadable lead token did not report as unparsed"),
        }
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — the preserved conflation: a bare token
        // first, a whole bullet line second.
        match gate_tokens("Epsilon") {
            SectionVerdict::Unparsed(b) => {
                assert_eq!(b[0], "epsilon-one");
                assert!(b[1].starts_with("- see "));
                assert_eq!(b.len(), 2);
            }
            _ => panic!("a container mixing a readable and an unreadable bullet resolved"),
        }
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — the silently-empty declaration the
        // grammar refuses, carrying no offending line.
        match gate_tokens("Gamma") {
            SectionVerdict::Unparsed(b) => assert!(b.is_empty()),
            _ => panic!("an empty container resolved instead of refusing"),
        }
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — a prose-only container is the same refusal
        // by a different route: content, but no bullet and no `None` body, so the empty offender
        // list is what the container's own text contradicts.
        match gate_tokens("Zeta") {
            SectionVerdict::Unparsed(b) => assert!(b.is_empty()),
            _ => panic!("a prose-only container resolved instead of refusing"),
        }
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — `None` is read off the container's first
        // line carrying content, so a later line opening with the word leaves a real declaration
        // resolving rather than emptying it.
        match gate_tokens("Eta") {
            SectionVerdict::Tokens(t) => assert_eq!(t, vec!["eta-one"]),
            _ => panic!("a later `None` line emptied a resolving container"),
        }
    }

    // spec: gate-sdk/SPEC.md §lib/declaration.sh — a body opening with `None.` that also holds a
    // bullet is read by its bullets, never skipped as the empty set
    #[test]
    fn a_none_opening_does_not_skip_the_bullets_that_follow_it() {
        let text = "## Mixed\n\nNone.\n\n- `mixed-one` — kept.\n\n## Bad\n\nNone.\n\n- unreadable.\n";
        match section_tokens(text, &["Mixed"], TokenRule::GateName) {
            SectionVerdict::Tokens(t) => assert_eq!(t, vec!["mixed-one"]),
            _ => panic!("a `None.` opening skipped its bullets"),
        }
        assert!(matches!(section_tokens(text, &["Bad"], TokenRule::GateName), SectionVerdict::Unparsed(_)));
    }

    #[test]
    fn the_field_follows_the_lead_token_and_a_probe_command_carries_its_meaning() {
        let ok = field("- `k` — new. Problem: a miss. Probe: `git log -1` — an error means affected.", TokenRule::Backticked);
        assert_eq!(ok, Some(("a miss.".to_string(), "git log -1".to_string())));
        assert_eq!(
            field("- **x** — y. Problem: a miss. Probe: none, every consumer meets it.", TokenRule::Bolded),
            Some(("a miss.".to_string(), "none".to_string()))
        );
        assert!(field("- **Problem: p. Probe: `git log -1` — y.** — z.", TokenRule::Bolded).is_none());
        assert!(field("- `Problem: p. Probe: none, y` — z.", TokenRule::Backticked).is_none());
        assert!(field("- `k` — new. Problem: a miss. Probe: `git log -1`", TokenRule::Backticked).is_none());
        assert!(field("- `k` — new. Problem: a miss. Probe: `git log -1`.", TokenRule::Backticked).is_none());
    }

    #[test]
    fn a_probe_runs_the_gate_only_where_the_gate_program_takes_it_as_an_argument() {
        for runs in [
            "checkwright-gates check-x",
            "./scripts/checkwright-gates.exe check-x docs",
            "scripts\\checkwright-gates.exe check-x",
            "bash gate-sdk/bin/run-gates.sh --run --only check-a check-x",
            "\"gate-sdk/bin/run-gates.sh\" --only check-a,check-x",
            "checkwright-gates check-x | grep FAIL",
            "git status; checkwright-gates check-x",
            "checkwright-gates --only=check-x",
            "checkwright-gates --run --only=check-a,check-x",
            "checkwright-gates --run check-x",
            "checkwright-gates --json --only check-x",
            "GATE_SDK_NATIVE_BIN=./scripts/checkwright-gates bash gate-sdk/bin/run-gates.sh check-x",
            "env GATE_SDK_NATIVE_BIN=native/checkwright-gates sh gate-sdk/bin/run-gates.sh check-x",
            "env checkwright-gates check-x",
            "gate-sdk/bin/run-gates.ps1 check-x",
            "pwsh gate-sdk\\bin\\run-gates.ps1 --only check-x",
            "pwsh -NoProfile -File gate-sdk/bin/run-gates.ps1 check-x",
        ] {
            assert!(probe_runs_gate(runs, "check-x"), "{}", runs);
        }
        for passes in [
            "grep check-x scripts/gates.list",
            "checkwright-gates --emit feature-roster | grep check-x",
            "npx checkwright@<version> impact",
            "none",
            "checkwright-gates --run",
            "checkwright-gates check-x-long",
            "checkwright-gates --only pre-check-x",
            "GATE=on checkwright-gates check-x",
            "env GATE=on checkwright-gates check-x",
            "GATE_SDK_NATIVE_BIN=native/checkwright-gates GATE=on bash gate-sdk/bin/run-gates.sh check-x",
            "checkwright-gates --reads check-x",
            "checkwright-gates --needs check-x",
            "checkwright-gates --queue recur check-x",
            "bash gate-sdk/bin/run-gates.sh --list check-x",
            "checkwright-gates check-a check-x",
            "checkwright-gates --run --for check-x",
            "checkwright-gates --only check-a -- check-x",
            "bash -c 'checkwright-gates check-x'",
            "printf '%s' 'a; checkwright-gates check-x'",
        ] {
            assert!(!probe_runs_gate(passes, "check-x"), "{}", passes);
        }
    }

    #[test]
    fn a_lead_token_is_read_only_directly_after_the_marker() {
        assert_eq!(lead_token("- `alpha-one` — x"), Some("alpha-one"));
        assert_eq!(lead_token("  * `alpha-one`"), Some("alpha-one"));
        assert_eq!(lead_token("- **`alpha-one`** — x"), None);
        assert_eq!(lead_token("- see `alpha-one`"), None);
        assert_eq!(lead_token("-`alpha-one`"), None);
        assert_eq!(lead_token("- `alpha one`"), Some("alpha one"));
        assert!(!is_token("alpha one"));
        assert!(!is_token("1alpha"));
        assert!(!is_token(""));
    }

    // spec: gate-sdk/SPEC.md §lib/declaration.sh — a section is its name set, so a container under
    // either name opens it and a name outside the set leaves it absent
    #[test]
    fn a_section_opens_under_any_name_in_its_set() {
        let text = "## Former\n\n- `one`\n\n## Other\n\n- `two`\n";
        match section_tokens(text, &["Current", "Former"], TokenRule::GateName) {
            SectionVerdict::Tokens(t) => assert_eq!(t, vec!["one"]),
            _ => panic!("a container under an alias did not open the section"),
        }
        assert!(section_bullets(text, &["Current"]).is_none());
        assert_eq!(section_lines(text, &["Other"]).expect("absent"), vec!["", "- `two`"]);
        assert_eq!(section_heading(text, &["Current", "Former"]), Some("Former"));
        assert_eq!(section_heading("##  Other \t\r\n", &["Other"]), Some("Other"));
        assert_eq!(section_heading(text, &["Current"]), None);
    }

    #[test]
    fn a_bullet_token_reads_one_bullet_under_its_rule() {
        assert_eq!(bullet_token("- `check-x` — new.", TokenRule::GateName), Some("check-x"));
        assert_eq!(bullet_token("- `KIT_A` → `KIT_B`", TokenRule::Backticked), Some("KIT_A"));
        assert_eq!(bullet_token("- **`kit/bin/t.sh`** refuses", TokenRule::Bolded), Some("`kit/bin/t.sh`"));
        assert_eq!(bullet_token("- **x** y", TokenRule::GateName), None);
    }

    #[test]
    fn a_declaration_stops_at_the_problem_label() {
        assert_eq!(declaration("- `K` — new. Problem: x. Probe: `a → b` — y."), "- `K` — new. ");
        assert_eq!(declaration("- `K` → `L` — renamed."), "- `K` → `L` — renamed.");
    }

    // spec: gate-sdk/SPEC.md §lib/declaration.sh — a drained surface is its header line alone, so
    // every section reads `Absent`, which the surface's readers take as the empty set
    #[test]
    fn a_header_only_surface_holds_no_section() {
        let drained = "# contract: x.md §y\n";
        for rule in [TokenRule::GateName, TokenRule::Backticked, TokenRule::Bolded] {
            assert!(matches!(
                section_tokens(drained, &["Alpha"], rule),
                SectionVerdict::Absent
            ));
        }
    }

    const PROSE: &str = "\
## Knob changes

- `KIT_OLD_KNOB` → `KIT_NEW_KNOB` — renamed.
- `[tag:]` → ∅ — removed.
- **`KIT_BOLD`** → `KIT_X` — bolded, which this section refuses.

## Behavior changes

- **`kit/bin/tool.sh`** refuses a bare pair — prose after the bold.
- ** a surface phrase ** — trimmed.
- `kit/bin/other.sh` — backticked, which this section refuses.
- **** — an empty bold.
";

    #[test]
    fn the_prose_sections_take_their_own_lead_rules() {
        match section_tokens(PROSE, &["Knob changes"], TokenRule::Backticked) {
            SectionVerdict::Unparsed(b) => {
                assert_eq!(b[0], "KIT_OLD_KNOB");
                assert_eq!(b[1], "[tag:]");
                assert!(b[2].starts_with("- **`KIT_BOLD`**"));
                assert_eq!(b.len(), 3);
            }
            _ => panic!("a bolded knob lead resolved"),
        }
        match section_tokens(PROSE, &["Behavior changes"], TokenRule::Bolded) {
            SectionVerdict::Unparsed(b) => {
                assert_eq!(b[0], "`kit/bin/tool.sh`");
                assert_eq!(b[1], "a surface phrase");
                assert!(b[2].starts_with("- `kit/bin/other.sh`"));
                assert!(b[3].starts_with("- ****"));
                assert_eq!(b.len(), 4);
            }
            _ => panic!("an unbolded or empty behavior lead resolved"),
        }
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — the gate-name predicate refuses the
        // underscore and bracket a knob lead legitimately carries, which is why the rule is per section
        assert!(matches!(
            section_tokens(PROSE, &["Knob changes"], TokenRule::GateName),
            SectionVerdict::Unparsed(_)
        ));
        let clean = "## Knob changes\n\n- `KIT_OLD` → `KIT_NEW`\n";
        match section_tokens(clean, &["Knob changes"], TokenRule::Backticked) {
            SectionVerdict::Tokens(t) => assert_eq!(t, vec!["KIT_OLD"]),
            _ => panic!("a canonical knob lead did not resolve"),
        }
    }
}
