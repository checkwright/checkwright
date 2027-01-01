// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — one declaration per member,
// descriptor/subcommand parity both ways, a disposition for every substrate-sensitive member,
// no implementation source in the vendoring set, and one owner for the target roster
use crate::bashscan::{self, Kind, Token};
use crate::exit::Fault;
use crate::fresh;
use crate::gates;
use crate::registry;
use crate::section;
use crate::walk;
use std::path::Path;

const SECTION: &str = "## Meta-gate conservation for the binary substrate";

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion B's owner column: a kit
// directory basename, or this sentinel for a member the consumer's own gates directory declares
const CONSUMER_OWNER: &str = "-";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-gate-substrate-parity: {}", e);
            e.status()
        }
    }
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("cannot read {}: {}", path, e))
}

fn ltrim(s: &str) -> &str {
    s.trim_start_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r'])
}

fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r'])
}

// spec: gate-sdk/SPEC.md §Meta-gate conservation for the binary substrate — the one disposition
// surface, opened by exact heading equality and closed at the next level-2 heading, so a nested
// subsection stays inside the body assertion B and assertion C both read
fn conservation_body(text: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut inb = false;
    for line in section::split_lines(text) {
        if line == SECTION {
            inb = true;
            continue;
        }
        if inb && line.starts_with("## ") {
            inb = false;
        }
        if inb {
            out.push(line);
        }
    }
    out.join("\n")
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion H opens the section the
// declaration's own pointer names, so the depth is the matched heading's own and the body runs to
// the next heading at that depth or shallower: the two live heading levels need no special case
fn spec_section_body(text: &str, want: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut inb = false;
    let mut lvl = 0usize;
    for line in section::split_lines(text) {
        let level = section::heading_level(line);
        if level > 0 {
            if inb && level <= lvl {
                inb = false;
            }
            let t = trim(line.trim_start_matches('#'));
            if !inb && t == want {
                inb = true;
                lvl = level;
                continue;
            }
        }
        if inb {
            out.push(line);
        }
    }
    out.join("\n")
}

fn count_field(text: &str, field: &str) -> usize {
    section::split_lines(text)
        .into_iter()
        .filter(|l| field_payload(l, field).is_some())
        .count()
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — a header field is a comment leader, optional
// space, the field name and its colon; everything after the colon is the payload
fn field_payload<'a>(line: &'a str, field: &str) -> Option<&'a str> {
    let rest = line.strip_prefix('#')?;
    let rest = rest.trim_start_matches([' ', '\t']);
    rest.strip_prefix(field)?.strip_prefix(':')
}

fn first_payload<'a>(text: &'a str, field: &str) -> Option<&'a str> {
    section::split_lines(text)
        .into_iter()
        .find_map(|l| field_payload(l, field))
}

struct Ctx {
    findings: Vec<String>,
}

fn main_rule_dirs(gates_dir: &str, kit_roots: &[String]) -> (Vec<String>, Vec<String>) {
    let mut dirs = vec![gates_dir.to_string()];
    let mut names: Vec<String> = Vec::new();
    for k in kit_roots {
        if k.is_empty() {
            continue;
        }
        let k = k.trim_end_matches('/');
        dirs.push(format!("{}/checks", k));
        names.push(k.rsplit('/').next().unwrap_or(k).to_string());
    }
    (dirs, names)
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion B's two-clause scope rule: a
// kit-owned subcommand is in scope iff this tree vendored that kit, and a consumer-declared one
// iff this is the tree that declared it, which is the tree carrying the crate's tracked source
fn subcommand_in_scope(owner: &str, kit_names: &[String], publishing: bool) -> bool {
    if owner == CONSUMER_OWNER {
        return publishing;
    }
    kit_names.iter().any(|k| k == owner)
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion B's roster half, as a value
// rather than as a walk: the descriptor set, the roster and the two scope inputs are everything
// it reads, so the configurations no committed fixture can manufacture are unit-testable
struct RosterVerdict {
    in_scope: usize,
    out_of_scope: usize,
    refonly: usize,
    findings: Vec<String>,
}

fn roster_parity(
    descriptors: &[String],
    roster: &[(String, String)],
    kit_names: &[String],
    publishing: bool,
    section_body: &str,
) -> RosterVerdict {
    let mut v = RosterVerdict {
        in_scope: 0,
        out_of_scope: 0,
        refonly: 0,
        findings: Vec::new(),
    };
    let names: Vec<&str> = roster.iter().map(|(s, _)| s.as_str()).collect();
    for g in descriptors {
        if !names.contains(&g.as_str()) {
            v.findings.push(format!(
                "descriptor names no subcommand: {}.gate declares a gate the binary does not carry",
                g
            ));
        // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the consumer clause's other
        // direction: a vendored tree can never hold a descriptor for a consumer-declared member
        } else if !publishing && roster.iter().any(|(s, o)| s == g && o == CONSUMER_OWNER) {
            v.findings.push(format!(
                "consumer-declared descriptor in a non-publishing tree: {}.gate declares a subcommand no kit ships and this tree does not publish — a vendored tree cannot hold it, so the declaration promises nothing",
                g
            ));
        }
    }
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the roster half speaks only for what
    // this tree declared: a subcommand from an unvendored kit, or consumer-declared elsewhere, is
    // out of scope rather than stranded, and it is counted rather than dropped silently
    for (s, owner) in roster {
        if !subcommand_in_scope(owner, kit_names, publishing) {
            v.out_of_scope += 1;
            continue;
        }
        v.in_scope += 1;
        if descriptors.iter().any(|d| d == s) {
            continue;
        }
        let quoted = format!("`{}`", s);
        if section_body
            .lines()
            .any(|l| l.contains(&quoted) && l.to_lowercase().contains("reference-only"))
        {
            v.refonly += 1;
            continue;
        }
        v.findings.push(format!(
            "subcommand nothing declares: the binary carries '{}' with no {}.gate descriptor and no reference-only disposition in {}",
            s, s, SECTION
        ));
    }
    v
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion I as a value rather than as a
// walk, for assertion B's own reason: the rosters, the declarations and the two scope inputs are
// everything it reads, so the divergences no committed fixture can manufacture are unit-testable.
struct RegistrationVerdict {
    declared: usize,
    findings: Vec<String>,
}

fn registration_parity(
    list: &str,
    members: &[String],
    dispatching_registration: &[String],
    roster: &[(String, String)],
    declarations: &[(String, String)],
    kit_names: &[String],
    publishing: bool,
) -> RegistrationVerdict {
    let mut v = RegistrationVerdict {
        declared: 0,
        findings: Vec::new(),
    };
    for (name, reason) in declarations {
        if name.is_empty() || reason.is_empty() {
            v.findings.push(format!("declaration missing a field: {} carries an '# unregistered:' line without both a gate name and a reason — both fields are read", list));
            continue;
        }
        if members.iter().any(|m| m == name) {
            v.findings.push(format!("stale unregistered declaration: {} declares '{}' unregistered and registers it — a declaration surface's failure mode is going stale", list, name));
        }
    }
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — scoped by assertion B's own test and
    // for its reason: one binary serves every adopter, so a subcommand from a kit this tree did
    // not vendor is out of scope rather than an undeclared residue member
    for (s, owner) in roster {
        if !subcommand_in_scope(owner, kit_names, publishing) || members.iter().any(|m| m == s) {
            continue;
        }
        if declarations.iter().any(|(n, r)| n == s && !r.is_empty()) {
            v.declared += 1;
            continue;
        }
        v.findings.push(format!("registered nowhere: the binary carries '{}' and {} neither registers it nor declares it '# unregistered: {} — <reason>' — a dispatchable member the battery cannot reach records why in the file that would have reached it", s, list, s));
    }
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the reverse arm takes the registrations
    // that dispatch to the binary, because a consumer's own shell gate is registered, carried by no
    // subcommand and entirely lawful; the caller's resolution is what tells the two apart
    for m in dispatching_registration {
        if roster.iter().any(|(n, _)| n == m) {
            continue;
        }
        v.findings.push(format!("registration names no subcommand: {} registers '{}', which dispatches to the binary and the binary does not carry — a battery that cannot run its own registration", list, m));
    }
    v
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion J for one kit, as a value: the
// smoke script's text, the roster and the kit's own shell members are everything it reads
struct SmokeVerdict {
    registered: usize,
    declared: usize,
    findings: Vec<String>,
}

fn smoke_registry_parity(
    kit: &str,
    smoke: &str,
    text: &str,
    roster: &[(String, String)],
    own_shell: &[String],
) -> SmokeVerdict {
    let owned: Vec<(String, String)> = roster.iter().filter(|(_, o)| o == kit).cloned().collect();
    let mut v = SmokeVerdict {
        registered: 0,
        declared: 0,
        findings: Vec::new(),
    };
    let bodies = registry::smoke_registry_bodies(text);
    let body = match bodies.as_slice() {
        [b] => b,
        [] if owned.is_empty() => return v,
        [] => {
            v.findings.push(format!("no smoke registry: {} carries no `cat … gates.list <<` heredoc, but {} owns {} subcommand(s) — the kit's slice of the scratch consumer's registry is written nowhere a commit can read", smoke, kit, owned.len()));
            return v;
        }
        _ => {
            v.findings.push(format!("{} smoke registries: {} carries {} `cat … gates.list <<` heredocs where a kit writes its slice of the scratch consumer's registry once", bodies.len(), smoke, bodies.len()));
            return v;
        }
    };
    let members = registry::members(body);
    let declarations = registry::unregistered_declarations(body);
    let reg = registration_parity(smoke, &members, &[], &owned, &declarations, &[kit.to_string()], true);
    v.declared = reg.declared;
    v.findings = reg.findings;
    v.registered = owned.iter().filter(|(n, _)| members.contains(n)).count();
    for m in &members {
        if owned.iter().any(|(n, _)| n == m) || own_shell.contains(m) {
            continue;
        }
        v.findings.push(format!("foreign smoke registration: {} registers '{}', which {} does not own — no leg registers another kit's member", smoke, m, kit));
    }
    v
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion G's report, one finding per
// shape fault, in the gate's existing per-finding shape. One formatter for both corpora, so a
// malformed declaration reads the same wherever it sits.
fn shape_finding(path: &str, fault: &walk::ShapeFault) -> String {
    match fault {
        walk::ShapeFault::DoubledCause(n) => format!("more than one port declaration: {} carries {} '# no-port:' lines — a declaration carries at most one", path, n),
        walk::ShapeFault::EmptyCause => format!("port declaration with no cause: {} carries a bare '# no-port:' line — the cause names the ruling that makes the member permanent, and is the field's whole payload", path),
        walk::ShapeFault::DoubledHold(n) => format!("more than one hold declaration: {} carries {} '# port-until:' lines — a declaration carries at most one", path, n),
        walk::ShapeFault::EmptySlug => format!("hold declaration with no slug: {} carries a bare '# port-until:' line — the slug names the live queue entry that owns the blocker, and is the field's whole payload", path),
        walk::ShapeFault::BothFields => format!("contradictory port declarations: {} carries both '# no-port:' and '# port-until:' — permanent and temporarily-held are opposite verdicts about the same member", path),
    }
}

fn ind(line: &str) -> i64 {
    match line.bytes().position(|b| b != b' ') {
        Some(n) => n as i64,
        None => -1,
    }
}

fn matrix_key(line: &str) -> Option<bool> {
    let t = ltrim(line);
    let rest = t.strip_prefix("matrix:")?;
    Some(!ltrim(rest).is_empty())
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, roster-derived matrix: every
// value in a matrix declaration is a GitHub expression, never a literal
fn matrix_literals(text: &str) -> (usize, Vec<(usize, String)>) {
    let mut declarations = 0usize;
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut inb = false;
    let mut keycol: i64 = -1;
    for (i, line) in section::split_lines(text).iter().enumerate() {
        let fnr = i + 1;
        if inb {
            if section::blank(line) {
                continue;
            }
            if ind(line) > keycol {
                if !ltrim(line).starts_with('#') && !line.contains("${{") {
                    out.push((fnr, (*line).to_string()));
                }
                continue;
            }
            inb = false;
        }
        match matrix_key(line) {
            Some(false) => {
                inb = true;
                keycol = ind(line);
                declarations += 1;
            }
            Some(true) => {
                declarations += 1;
                if !line.contains("${{") {
                    out.push((fnr, (*line).to_string()));
                }
            }
            None => {}
        }
    }
    (declarations, out)
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, one producer per digest: a
// job computes at most one, and a job that downloads a run artifact and uploads none computes none
struct JobDigests {
    job: String,
    computed: usize,
    downloads: bool,
    uploads: bool,
}

fn uses_action(line: &str, action: &str) -> bool {
    let mut from = 0usize;
    while let Some(at) = line[from..].find("uses:") {
        let after = ltrim(&line[from + at + "uses:".len()..]);
        let token = after.split([' ', '\t']).next().unwrap_or("");
        if token.contains(action) {
            return true;
        }
        from += at + "uses:".len();
    }
    false
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, a digest is computed by a
// hasher in command position carrying no verification operand, never by a mention of its name
const DIGEST_TOOLS: [&str; 2] = ["sha256sum", "shasum"];

const SCRIPT_SHELLS: [&str; 2] = ["bash", "sh"];

fn computes_digest(t: &Token) -> bool {
    t.kind == Kind::Cmd
        && DIGEST_TOOLS.contains(&t.word.as_str())
        && !t.operands.iter().any(|o| o.starts_with("-c") || o == "--check")
}

fn called_script(t: &Token) -> Option<&str> {
    if t.kind != Kind::Cmd || !SCRIPT_SHELLS.contains(&t.word.as_str()) {
        return None;
    }
    let path = t.operands.iter().find(|o| !o.starts_with('-'))?;
    Path::new(path).is_file().then_some(path.as_str())
}

fn add_producers(chains: &mut [Vec<usize>], top: &mut usize, n: usize) {
    match chains.last_mut().and_then(|c| c.last_mut()) {
        Some(arm) => *arm += n,
        None => *top += n,
    }
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, one producer per digest:
// the alternatives of one `if` chain are one emission, and a `run:` step's called script is read
// one hop deep with the same counter
fn digest_producers(body: &str, follow: bool, followed: &mut Vec<String>) -> Result<usize, String> {
    let mut chains: Vec<Vec<usize>> = Vec::new();
    let mut top = 0usize;
    for t in bashscan::command_words(body) {
        match (t.kind, t.word.as_str()) {
            (Kind::Keyword, "if") => chains.push(vec![0]),
            (Kind::Keyword, "elif" | "else") => {
                if let Some(c) = chains.last_mut() {
                    c.push(0);
                }
            }
            (Kind::Keyword, "fi") => {
                if let Some(c) = chains.pop() {
                    let n = c.into_iter().max().unwrap_or(0);
                    add_producers(&mut chains, &mut top, n);
                }
            }
            (Kind::Cmd, _) => {
                if computes_digest(&t) {
                    add_producers(&mut chains, &mut top, 1);
                } else if let Some(script) = called_script(&t).filter(|_| follow) {
                    let text = read(script)?;
                    followed.push(script.to_string());
                    let n = digest_producers(&text, false, followed)?;
                    add_producers(&mut chains, &mut top, n);
                }
            }
            _ => {}
        }
    }
    while let Some(c) = chains.pop() {
        let n = c.into_iter().max().unwrap_or(0);
        add_producers(&mut chains, &mut top, n);
    }
    Ok(top)
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F reads a step's shell body: the
// inline value after `run:`, or the block under `run: |` or `run: >` indented past the key
fn run_body(lines: &[&str], i: usize) -> Option<(String, usize)> {
    let t = ltrim(lines[i]);
    let t = t.strip_prefix("- ").map(ltrim).unwrap_or(t);
    let value = trim(t.strip_prefix("run:")?);
    let keycol = (lines[i].len() - t.len()) as i64;
    if value.starts_with('|') || value.starts_with('>') {
        let mut j = i + 1;
        let mut body: Vec<&str> = Vec::new();
        while j < lines.len() && (section::blank(lines[j]) || ind(lines[j]) > keycol) {
            body.push(lines[j]);
            j += 1;
        }
        return Some((body.join("\n"), j - i - 1));
    }
    let b = value.as_bytes();
    let unquoted = if b.len() >= 2 && b[0] == b'\'' && b[b.len() - 1] == b'\'' {
        value[1..value.len() - 1].replace("''", "'")
    } else if b.len() >= 2 && b[0] == b'"' && b[b.len() - 1] == b'"' {
        value[1..value.len() - 1].to_string()
    } else {
        value.to_string()
    };
    Some((unquoted, 0))
}

fn job_name(line: &str) -> Option<String> {
    let rest = line.strip_prefix("  ")?;
    if rest.starts_with(' ') {
        return None;
    }
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    if name.is_empty() {
        return None;
    }
    let tail = &rest[name.len()..];
    let tail = tail.strip_prefix(':')?;
    if trim(tail).is_empty() {
        Some(name)
    } else {
        None
    }
}

fn workflow_digests(text: &str, followed: &mut Vec<String>) -> Result<Vec<JobDigests>, String> {
    let mut out: Vec<JobDigests> = Vec::new();
    let mut injobs = false;
    let mut cur: Option<JobDigests> = None;
    let lines = section::split_lines(text);
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        if trim(line) == "jobs:" && line.starts_with("jobs:") {
            injobs = true;
            continue;
        }
        if injobs {
            if let Some(name) = job_name(line) {
                if let Some(j) = cur.take() {
                    out.push(j);
                }
                cur = Some(JobDigests {
                    job: name,
                    computed: 0,
                    downloads: false,
                    uploads: false,
                });
                continue;
            }
            let first = line.as_bytes().first().copied();
            if matches!(first, Some(b) if b != b' ' && b != b'\t' && b != b'#') {
                if let Some(j) = cur.take() {
                    out.push(j);
                }
                injobs = false;
            }
        }
        if let Some(j) = cur.as_mut() {
            if let Some((body, consumed)) = run_body(&lines, i - 1) {
                j.computed += digest_producers(&body, true, followed)?;
                i += consumed;
                continue;
            }
            if uses_action(line, "download-artifact") {
                j.downloads = true;
            }
            if uses_action(line, "upload-artifact") {
                j.uploads = true;
            }
        }
    }
    if let Some(j) = cur.take() {
        out.push(j);
    }
    Ok(out)
}

// assertion K: an `# exec:` field sits alone in a gates-directory descriptor and names a target of an
// admitted class, a PowerShell one tracked — true when held in place, a finding for each red otherwise
// spec: gate-sdk/SPEC.md §check-gate-substrate-parity
fn exec_placement(
    desc: &str,
    in_gates_dir: bool,
    found: Result<registry::Substrate, String>,
    findings: &mut Vec<String>,
) -> Result<bool, String> {
    let value = match found {
        Ok(registry::Substrate::Exec(v)) => v,
        Ok(_) => return Ok(false),
        Err(e) => {
            findings.push(format!("malformed exec field: {} {}", desc, e));
            return Ok(false);
        }
    };
    if !in_gates_dir {
        findings.push(format!("exec field outside the gates directory: {} carries '{}' — a kit's gates reach a consumer compiled, so only a descriptor directly under the consumer gates directory names its implementation (gate-sdk/SPEC.md §The gate-authoring surface)", desc, registry::EXEC));
        return Ok(false);
    }
    let target = registry::exec_target(desc, &value);
    match crate::substrate::target_class(&target) {
        None => {
            findings.push(format!("exec target of no admitted class: {} names {} — the admitted target classes are a PowerShell script (.ps1) and an executable, whose name carries no `.`", desc, target));
            return Ok(false);
        }
        // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — an executable is a build output, so
        // K never looks for it
        Some(crate::substrate::TargetClass::Executable) => return Ok(true),
        Some(crate::substrate::TargetClass::PowerShell) => {}
    }
    let (dir, base) = target.rsplit_once('/').unwrap_or((".", target.as_str()));
    let tracked = Path::new(&target).is_file()
        && !crate::listing::tracked(Some(dir), &[base]).map_err(|r| r.text())?.is_empty();
    if !tracked {
        findings.push(format!("exec target not tracked: {} names {}, which is not a tracked regular file", desc, target));
        return Ok(false);
    }
    Ok(true)
}

// assertion D's scan: the files read, each manifest-class line a finding
// spec: gate-sdk/SPEC.md §check-gate-substrate-parity
fn annotations(impl_dir: &str, prune: &walk::Prune, findings: &mut Vec<String>) -> Result<usize, Fault> {
    let files = walk::find_pruned(Path::new(impl_dir), prune).map_err(Fault::input)?;
    for f in &files {
        let p = f.display().to_string();
        let text = read(&p).map_err(Fault::input)?;
        for (i, line) in section::split_lines(&text).iter().enumerate() {
            if manifest_class(line) {
                findings.push(format!("manifest-class annotation in implementation source: {}:{} — the '# graph:' manifest belongs to the declaration path alone", p, i + 1));
            }
        }
    }
    Ok(files.len())
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let gates_dir = match args.first() {
        Some(a) => a.clone(),
        None => walk::knob_scalar("GATE_SDK_GATES_DIR").map_err(Fault::refused)?,
    };
    let doc_given = args.get(1).is_some();
    let doc = match args.get(1) {
        Some(a) => a.clone(),
        None => format!(
            "{}/SPEC.md",
            walk::sdk_root().trim_end_matches('/')
        ),
    };
    let list = registry::list_path(&gates_dir);

    if !Path::new(&list).is_file() {
        return Err(Fault::refused(format!("no registry at {}", list)));
    }

    let crate_dir = walk::knob_scalar("GATE_SDK_NATIVE_CRATE").map_err(Fault::refused)?;
    let crate_dir = crate_dir.trim_end_matches('/').to_string();
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the publishing test is computed once
    // and read three times: by the conservation doc's absent-doc refusal, assertion B's
    // consumer-declared scope clause and assertion F's missing-roster arm. One holder, shared with
    // §check-gate-exemption-tasks' scope rule.
    let publishing = walk::authoring_tree(&crate_dir);

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the conservation doc is owed by the
    // tree that authors the dispositions
    let doc_present = Path::new(&doc).is_file();
    if !doc_present && (doc_given || publishing) {
        return Err(Fault::refused(format!("conservation doc not found: {}", doc)));
    }
    let list_text = read(&list).map_err(Fault::input)?;
    let members = registry::members(&list_text);
    if members.is_empty() {
        return Err(Fault::input(format!("{} names no gates", list)));
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the working-directory spelling, so the check
    // dirs resolve off disk and the couples expansion paired with them matches tree paths
    let kit_roots = walk::kit_roots().map_err(Fault::refused)?;
    let (resolve_dirs, kit_names) = main_rule_dirs(&gates_dir, &kit_roots);

    let section_body = if doc_present {
        let body = conservation_body(&read(&doc).map_err(Fault::input)?);
        if body.is_empty() {
            return Err(Fault::input(format!("no '{}' section in {}", SECTION, doc)));
        }
        Some(body)
    } else {
        None
    };

    let mut ctx = Ctx {
        findings: Vec::new(),
    };

    // assertion A: each member resolves to exactly one declaration — a dir carrying
    // both <name>.sh and <name>.gate is ambiguous dispatch, never resolved by order
    let mut declared = 0usize;
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — a descriptor on disk is a declaration;
    // a registered member resolving to one is a dispatch, and only a dispatch makes the binary
    // load-bearing. Derived here because assertion A already resolves every member.
    let mut dispatching = 0usize;
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion G's two counters, derived in
    // assertion A's own loop because the declaration set and its spelling are exactly its output
    let mut declpaths_shell = 0usize;
    let mut noport_declared = 0usize;
    let mut portuntil_declared = 0usize;
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion H's one new datum: the count
    // of held declarations whose ground was verified, read by the session choosing the next cohort
    // cut, for which a zero in a tree that declares holds is the vacuous-pass tell
    let mut portuntil_grounded = 0usize;
    let mut declpaths: Vec<String> = Vec::new();
    let mut unresolved = 0usize;
    for m in &members {
        for d in &resolve_dirs {
            if Path::new(&format!("{}/{}.sh", d, m)).is_file()
                && Path::new(&format!("{}/{}.gate", d, m)).is_file()
            {
                ctx.findings.push(format!(
                    "ambiguous dispatch: {} carries both {}.sh and {}.gate",
                    d, m, m
                ));
            }
        }
        let Some(src) = registry::resolve(m, &resolve_dirs) else {
            unresolved += 1;
            continue;
        };
        declpaths.push(src.clone());
        if registry::substrate(&src) == Ok(registry::Substrate::Compiled) {
            dispatching += 1;
        }
        declared += 1;

        let text = read(&src).map_err(Fault::input)?;
        // assertion G: the port declaration lives on the shell spelling and carries a cause —
        // a descriptor's existence is already the dispatch declaration, so a `# no-port:` line
        // there asserts the negation of the file it sits in
        // spec: gate-sdk/SPEC.md §check-gate-substrate-parity
        let noport = count_field(&text, "no-port");
        // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the held field's clauses are the
        // permanent field's over a second spelling, plus the one neither owns alone: a declaration
        // asserting both makes the two exclusion counts in port-blockers' trailer overlap
        let portuntil = count_field(&text, "port-until");
        if src.ends_with(".gate") {
            if noport > 0 {
                ctx.findings.push(format!("port declaration on a descriptor: {} carries a '# no-port:' line — a descriptor's existence is the dispatch declaration, so the field's domain is the <name>.sh spelling alone", src));
            }
            if portuntil > 0 {
                ctx.findings.push(format!("port declaration on a descriptor: {} carries a '# port-until:' line — a descriptor's existence is the dispatch declaration, so a ported member has no port question left to declare", src));
            }
            continue;
        }

        declpaths_shell += 1;
        // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — clauses 2 through 5 read the shared
        // shape verdict rather than a second implementation of it, over this half's whole-file scan
        // scope, which a widening may not narrow
        for fault in walk::shape(&text).faults {
            ctx.findings.push(shape_finding(&src, &fault));
        }
        if noport == 1 {
            noport_declared += 1;
        }
        if portuntil == 1 {
            portuntil_declared += 1;

            // assertion H: a held declaration's ground is reachable in one hop — the section
            // the declaration's own `# spec:` field names states the hold, so a reader arriving
            // at the declaration reaches the ground without resolving anything else
            // spec: gate-sdk/SPEC.md §check-gate-substrate-parity
            let specfield = first_payload(&text, "spec");
            let target = specfield
                .map(|t| trim(t.split(" — ").next().unwrap_or(t)))
                .unwrap_or("");
            if specfield.is_none() || !target.contains('§') {
                ctx.findings.push(format!("hold ground unreachable: {} carries '# port-until:' but no '# spec:' header field naming a section — a held member's ground lives in its own SPEC section, one hop from the declaration", src));
            } else {
                let (specpath, spechead) = target.split_once('§').unwrap_or((target, ""));
                let specpath = specpath.trim_end_matches([' ', '\t']);
                let spechead = ltrim(spechead);
                if std::fs::File::open(specpath).is_err() {
                    return Err(Fault::input(format!("{} points its '# spec:' field at {}, which is unreadable — assertion H could not read its corpus; treating as failure (not clean)", src, specpath)));
                }
                let body = spec_section_body(&read(specpath).map_err(Fault::input)?, spechead);
                if body.contains("port-until") {
                    portuntil_grounded += 1;
                } else {
                    ctx.findings.push(format!("hold ground not in the pointed-at section: {} declares '# port-until:' and points at {} §{}, whose body never names the field — the section a reader reaches from the declaration is where the hold's ground lives", src, specpath, spechead));
                }
            }
        }
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion G's tree half: the corpus is
    // the union of the declaration set above and §port-blockers' tracked-shell-tree rule,
    // de-duplicated against the declaration set (assertion A resolves one set, so the sibling's
    // two-half dedup collapses to this). Scoped to the publishing tree on assertion F's own
    // predicate: a vendored kit's malformed cause is the kit author's to fix.
    let mut tree_scanned = 0usize;
    let mut tree_declared = 0usize;
    let mut tree_state = "out of scope here, this tree having authored no declaration it carries";
    if publishing {
        tree_state = "walked";
        for f in walk::tracked_shell_tree().map_err(Fault::tool)? {
            if declpaths.contains(&f) {
                continue;
            }
            // spec: gate-sdk/SPEC.md §port-blockers — the header block alone over this corpus: it
            // carries scripts that *write* shell, and a line-anywhere scan cannot tell a
            // declaration from a heredoc literal
            let Ok(bytes) = std::fs::read(Path::new(&f)) else {
                continue;
            };
            let header = walk::header_block(&String::from_utf8_lossy(&bytes));
            tree_scanned += 1;
            let sh = walk::shape(&header);
            if sh.declared.is_some() {
                tree_declared += 1;
            }
            for fault in sh.faults {
                ctx.findings.push(shape_finding(&f, &fault));
            }
        }
    }

    // assertion B: the .gate descriptors on disk and the binary's own subcommand roster are the
    // same set, with 'reference-only' the one dispositioned exception
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — compiled descriptors only: an exec
    // descriptor names no subcommand by design, and a malformed one is assertion K's to report
    let mut descriptors: Vec<String> = Vec::new();
    let mut exec_placed = 0usize;
    for d in &resolve_dirs {
        if !fresh::is_dir(d) {
            continue;
        }
        for f in walk::glob_entries(&format!("{}/*.gate", d)).map_err(Fault::input)? {
            if !Path::new(&f).is_file() {
                continue;
            }
            let base = f.rsplit('/').next().unwrap_or(&f);
            let Some(stem) = base.strip_suffix(".gate") else {
                continue;
            };
            match registry::exec_field(&read(&f).map_err(Fault::input)?) {
                Ok(registry::Substrate::Compiled) => descriptors.push(stem.to_string()),
                found => {
                    if exec_placement(&f, d == &gates_dir, found, &mut ctx.findings).map_err(Fault::tool)? {
                        exec_placed += 1;
                    }
                }
            }
        }
    }
    descriptors.sort();
    descriptors.dedup();

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the roster is this binary's own
    // registry, read in process. The spawn the shell form needed is gone rather than answered:
    // a gate dispatched by the binary cannot skew against the roster that binary carries.
    let mut roster: Vec<(String, String)> = gates::names_with_owners()
        .into_iter()
        .map(|(n, o)| (n.to_string(), o.to_string()))
        .collect();
    roster.sort();
    roster.dedup();
    let verdict = roster_parity(
        &descriptors,
        &roster,
        &kit_names,
        publishing,
        section_body.as_deref().unwrap_or(""),
    );
    ctx.findings.extend(verdict.findings);

    // assertion I: the crate's dispatch roster against the battery's registration — the one pair
    // of rosters nothing joined, so a member could be asserted crate-side and invisible to the
    // battery. The residue takes a declaration in the consumer's own file, never a kit table.
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity
    let declarations = registry::unregistered_declarations(&list_text);
    let dispatching_registration: Vec<String> = members
        .iter()
        .filter(|m| registry::resolve(m, &resolve_dirs).is_some_and(|p| registry::substrate(&p) == Ok(registry::Substrate::Compiled)))
        .cloned()
        .collect();
    let reg = registration_parity(
        &list,
        &members,
        &dispatching_registration,
        &roster,
        &declarations,
        &kit_names,
        publishing,
    );
    let unregistered_declared = reg.declared;
    ctx.findings.extend(reg.findings);

    // assertion J: each kit's smoke registry heredoc against the kit's owned subcommands, read in
    // the publishing tree where assertion I only ever reads it second-hand, inside the scratch
    // consumer
    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity
    let (mut j_kits, mut j_registered, mut j_declared, mut j_smokeless) = (0usize, 0usize, 0usize, 0usize);
    if publishing {
        for root in &kit_roots {
            let root = root.trim_end_matches('/');
            let kit = root.rsplit('/').next().unwrap_or(root);
            let smoke = format!("{}/smoke/install.sh", root);
            if !Path::new(&smoke).is_file() {
                j_smokeless += 1;
                continue;
            }
            j_kits += 1;
            let own_shell: Vec<String> = walk::glob_entries(&format!("{}/checks/*.sh", root))
                .map_err(Fault::input)?
                .iter()
                .filter_map(|f| f.rsplit('/').next()?.strip_suffix(".sh").map(String::from))
                .collect();
            let v = smoke_registry_parity(kit, &smoke, &read(&smoke).map_err(Fault::input)?, &roster, &own_shell);
            j_registered += v.registered;
            j_declared += v.declared;
            ctx.findings.extend(v.findings);
        }
    }
    let j_state = if publishing {
        format!("assertion J read {j_kits} kit smoke registry script(s), {j_registered} owned member(s) registered there and {j_declared} declared '# unregistered:' with none omitted or foreign, {j_smokeless} kit root(s) shipping no smoke script")
    } else {
        "assertion J out of scope here, this tree publishing no kit smoke registry: 0 kit smoke registry script(s) read".to_string()
    };

    // assertion C: every derived substrate-sensitive member carries a disposition in
    // the conservation section — the anti-vacuity assertion, so a new meta-gate over
    // gate source reds until its disposition is recorded
    let mut sensitive = 0usize;
    for m in &members {
        let Some(src) = registry::resolve(m, &resolve_dirs) else {
            continue;
        };
        let text = read(&src).map_err(Fault::input)?;
        let Some(man) = registry::manifest_line(&text) else {
            continue;
        };
        let couples = registry::field(&registry::manifest_fields(man), "couples");
        if couples.is_empty() {
            continue;
        }
        let expanded = registry::expand_couples(&couples, &kit_roots).map_err(Fault::refused)?;
        let hit = expanded
            .split(',')
            .any(|g| declpaths.iter().any(|p| registry::couple_matches(p, g)));
        if !hit {
            continue;
        }
        sensitive += 1;
        let Some(body) = &section_body else {
            continue;
        };
        if !body.contains(&format!("`{}`", m)) {
            ctx.findings.push(format!("no recorded disposition: {} is substrate-sensitive (its couples= covers a gate declaration path) but {} does not name it", m, SECTION));
        }
    }

    // assertion D: manifest-class annotations live in the declaration only — a second
    // writable copy in the implementation is an SSOT violation that drifts silently,
    // and the manifest must stay readable with no build and no execution
    let impl_dir = walk::knob_scalar("GATE_SDK_NATIVE_SRC").map_err(Fault::refused)?;
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    let impl_scanned = if fresh::is_dir(&impl_dir) { annotations(&impl_dir, &prune, &mut ctx.findings)? } else { 0 };

    // assertion E: opacity is held by structure — a ported gate's implementation source
    // may not reach the vendoring set, whose members are exactly the kit roots
    // spec: gate-sdk/SPEC.md §Consumer payload
    let mut kit_scanned = 0usize;
    for root in &kit_roots {
        let root = root.trim_end_matches('/');
        if walk::at_or_under(root, &crate_dir) {
            ctx.findings.push(format!("crate root inside the vendoring set: {} sits under kit root {} — a kit root vendors whole, so the implementation source would ship with it", crate_dir, root));
        }
        if descriptors.is_empty() || !fresh::is_dir(root) {
            continue;
        }
        kit_scanned += 1;
        for f in walk::find_pruned(Path::new(root), &prune).map_err(Fault::input)? {
            let p = f.display().to_string();
            let base = p.rsplit('/').next().unwrap_or(&p);
            let Some((stem, ext)) = base.rsplit_once('.') else {
                // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — an extensionless name is
                // out of reach by contract, and .gate/.sh are owned by the descriptor itself and
                // by assertion A
                continue;
            };
            if ext == "gate" || ext == "sh" {
                continue;
            }
            if descriptors.iter().any(|d| d == stem) {
                ctx.findings.push(format!("implementation sibling in the vendoring set: {} shares its name with the {}.gate descriptor — a ported gate's implementation may not sit under a kit root", p, stem));
            }
        }
    }

    // assertion F: the target roster has one owner and the publish path derives from it
    // — the roster is what asserts platform support, so a second spelling of it (a
    // platform literal in the build matrix) or a second producer of a published digest
    // is the failure this assertion exists to make impossible
    // spec: gate-sdk/SPEC.md §Consumer payload
    let roster_file = walk::knob_scalar("GATE_SDK_NATIVE_TARGETS_FILE").map_err(Fault::refused)?;
    let mut roster_targets = 0usize;
    let mut roster_state = "absent";
    if Path::new(&roster_file).is_file() {
        roster_state = "read";
        let targets = registry::members(&read(&roster_file).map_err(Fault::input)?);
        if targets.is_empty() {
            ctx.findings.push(format!("empty target roster: {} declares no target — a roster asserting no platform support cannot be the surface that asserts it", roster_file));
        }
        for t in &targets {
            roster_targets += 1;
            if !well_formed_triple(t) {
                ctx.findings.push(format!(
                    "malformed target triple: '{}' in {} is not <arch>-<vendor>-<os>[-<env>]",
                    t, roster_file
                ));
            }
        }
    } else if dispatching > 0 && publishing {
        // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F rides the corrected
        // predicate *and* the publishing-tree test, a consumer receiving kit roots but never
        // the crate
        ctx.findings.push(format!("no target roster: {} is absent, but {} registered member(s) dispatch to the binary and {} carries tracked source here — a tree that builds the artifact declares the platforms it carries one for", roster_file, dispatching, crate_dir));
    }

    let workflows = walk::knob_words("GATE_SDK_NATIVE_PUBLISH_WORKFLOW").map_err(Fault::refused)?;
    let mut wf_read: Vec<&str> = Vec::new();
    let mut wf_absent: Vec<&str> = Vec::new();
    let mut wf_matrix = 0usize;
    let mut wf_jobs = 0usize;
    let mut wf_followed: Vec<String> = Vec::new();
    for workflow in &workflows {
        if !Path::new(workflow).is_file() {
            wf_absent.push(workflow);
            continue;
        }
        wf_read.push(workflow);
        let text = read(workflow).map_err(Fault::input)?;
        let (declarations, literals) = matrix_literals(&text);
        wf_matrix += declarations;
        for (lno, line) in literals {
            ctx.findings.push(format!("matrix declaration not roster-derived: {}:{} '{}' is a literal where an expression over {} belongs — a hand-written platform in a build matrix is a second spelling of the support commitment", workflow, lno, ltrim(&line), roster_file));
        }
        for j in workflow_digests(&text, &mut wf_followed).map_err(Fault::input)? {
            wf_jobs += 1;
            if j.computed > 1 {
                ctx.findings.push(format!("digest recomputed: job '{}' in {} carries {} digest emissions — each is emitted once, where its bytes are produced, and moved thereafter", j.job, workflow, j.computed));
            } else if j.computed > 0 && j.downloads && !j.uploads {
                ctx.findings.push(format!("digest computed by a consumer: job '{}' in {} downloads a run artifact, produces none, and still computes a digest — it must move the sidecar it received, never re-derive it", j.job, workflow));
            }
        }
    }
    wf_followed.sort();
    wf_followed.dedup();
    let list_or_none = |v: &[&str]| if v.is_empty() { "none".to_string() } else { v.join(" ") };
    let wf_read_list = list_or_none(&wf_read);
    let wf_absent_list = list_or_none(&wf_absent);
    let wf_followed_n = wf_followed.len();

    let dispositioned = if section_body.is_some() {
        "all dispositioned"
    } else {
        "not dispositioned here, the conservation doc being absent in a tree that publishes no crate"
    };
    let skipped = registry::unresolved_skipped(unresolved);
    if !ctx.findings.is_empty() {
        println!("check-gate-substrate-parity: the gate substrate seam is not conserved{}:", skipped);
        for f in &ctx.findings {
            println!("  {}", f);
        }
        for line in help_lines(&doc) {
            println!("{}", line);
        }
        return Ok(1);
    }

    println!(
        "GATE-SUBSTRATE-PARITY: clean ({declared} member(s) with one declaration each, {dispatching} of them dispatching to the binary{skipped};{noport_declared} of the {declpaths_shell} shell declaration(s) declare '# no-port:' with a cause and {portuntil_declared} declare '# port-until:' with a slug, neither on any descriptor nor both on one declaration; the tracked shell tree beyond that set {tree_state}, {tree_scanned} file(s) read for header-declaration shape and {tree_declared} of them declaring, counted apart from the declaration set so an empty one stays visible; {portuntil_grounded} of those held declaration(s) reach their ground in one hop, the section their own '# spec:' field names stating the hold; {ndesc} descriptor(s) in parity with the {nsub}-subcommand roster ({in_scope} in scope, {out_of_scope} out of scope — an unvendored kit, or a consumer declaration from another tree), {refonly} reference-only; {exec_placed} exec descriptor(s) in the gates directory, each naming a target of an admitted class; {unregistered_declared} in-scope subcommand(s) unregistered in {list} with a declared reason and none undeclared, the reverse direction empty; {j_state}; {sensitive} substrate-sensitive member(s) {dispositioned}; {impl_scanned} implementation source(s) free of manifest-class annotation; {kit_scanned} kit root(s) scanned for an implementation sibling, crate root {crate_dir} outside every kit root; target roster {roster_state} at {roster_file} with {roster_targets} well-formed target(s); publish workflow(s) read: {wf_read_list}; absent: {wf_absent_list}; {wf_matrix} matrix declaration(s) roster-derived across {wf_jobs} job(s) with one producer per digest, {wf_followed_n} called script(s) read one hop deep)",
        ndesc = descriptors.len(),
        nsub = roster.len(),
        in_scope = verdict.in_scope,
        out_of_scope = verdict.out_of_scope,
        refonly = verdict.refonly,
    );
    Ok(0)
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — the comment leader is matched as `#`, `//` or
// `/*`, so assertion D holds for whatever language sits behind a descriptor, not for Rust alone
fn manifest_class(line: &str) -> bool {
    let t = ltrim(line);
    for lead in ["#", "//", "/*"] {
        let Some(rest) = t.strip_prefix(lead) else {
            continue;
        };
        let rest = rest.trim_start_matches([' ', '\t']);
        if let Some(after) = rest.strip_prefix("graph:") {
            if after.starts_with([' ', '\t']) {
                return true;
            }
        }
    }
    false
}

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F's well-formedness:
// <arch>-<vendor>-<os>[-<env>], each segment word characters with dots allowed after the first
pub(crate) fn well_formed_triple(t: &str) -> bool {
    let parts: Vec<&str> = t.split('-').collect();
    if !(3..=4).contains(&parts.len()) {
        return false;
    }
    if parts[0].is_empty()
        || !parts[0]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return false;
    }
    parts[1..].iter().all(|p| {
        !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
    })
}

fn help_lines(doc: &str) -> Vec<String> {
    vec![
        "  help: one declaration per member — delete the stale .sh or .gate where a dir".to_string(),
        "        carries both. Keep the descriptor set and the binary's own subcommand roster equal:".to_string(),
        "        add the missing .gate, or drop the subcommand nothing declares — or,".to_string(),
        "        for an implementation deliberately kept ahead of any live port, give it".to_string(),
        format!("        a 'reference-only' disposition naming it in {}.", SECTION),
        "        A substrate-sensitive member with no disposition is recorded in".to_string(),
        format!("        {} {} — say ported, retained, or retired with cause;", doc, SECTION),
        "        an unrecorded one silently stops asserting when a gate ports.".to_string(),
        "  help: delete a manifest-class annotation from implementation source — the".to_string(),
        "        '# graph:' manifest has exactly one writable home, the declaration".to_string(),
        "        path, so that every reader of it works with no build and no execution.".to_string(),
        "  help: move a ported gate's implementation out of every kit root, and keep the".to_string(),
        "        crate root outside them too — a kit root vendors whole, so anything".to_string(),
        "        under one ships, and the payload withholds the predicate by structure.".to_string(),
        "  help: the target roster is the one surface asserting platform support — keep".to_string(),
        "        every live line a well-formed target triple, derive the publish".to_string(),
        "        workflow's matrix from it rather than spelling a platform there, and".to_string(),
        "        emit each artifact's digest in exactly one step, where its bytes are".to_string(),
        "        produced. A runner mapping may name a platform; a matrix may not.".to_string(),
        "  help: a '# no-port:' line declares a member the port will never take — it goes on".to_string(),
        "        the <name>.sh declaration only, at most once, and its cause names the SPEC".to_string(),
        "        section ruling the member permanent. A ported member has no port question".to_string(),
        "        left to declare, so drop the line rather than copying it into a descriptor.".to_string(),
        "  help: a '# port-until: <slug>' line declares a member the port still owes but cannot".to_string(),
        "        take yet, and names the live queue entry owning the blocker. Same domain and".to_string(),
        "        cardinality as '# no-port:', and never both on one declaration — permanent and".to_string(),
        "        temporarily-held are opposite verdicts about the same member.".to_string(),
        "  help: a held member's ground lives in its own SPEC section, one hop from the".to_string(),
        "        declaration — give the declaration a '# spec: <path> §<section>' field and".to_string(),
        "        state the hold in that section, naming 'port-until'. A ground reachable".to_string(),
        "        only through a queue entry or a shared worked-example passage is the one".to_string(),
        "        placement the field must not normalise.".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    fn rows(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter()
            .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
            .collect()
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion K's tracked half, which a
    // committed fixture cannot seed: an untracked target reds and the same target tracked holds
    #[test]
    fn an_exec_target_holds_only_once_tracked() {
        let d = crate::scratch::temp(format!("cw-parity-k-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let dir = walk::cross_arg(&d.display().to_string());
        let git = |args: &[&str]| {
            let mut a = vec!["-C", dir.as_str()];
            a.extend(args);
            crate::proc::run(&crate::programs::GIT, &a).expect("git");
        };
        git(&["init", "-q"]);
        std::fs::write(d.join("check-x.ps1"), "exit 0\n").expect("target");
        let desc = format!("{}/check-x.gate", dir);
        let exec = || Ok(registry::Substrate::Exec("check-x.ps1".to_string()));
        let mut untracked = Vec::new();
        let first = exec_placement(&desc, true, exec(), &mut untracked);
        git(&["add", "check-x.ps1"]);
        let mut tracked = Vec::new();
        let second = exec_placement(&desc, true, exec(), &mut tracked);
        let mut misplaced = Vec::new();
        let third = exec_placement(&desc, false, exec(), &mut misplaced);
        let mut unbuilt = Vec::new();
        let program = exec_placement(&desc, true, Ok(registry::Substrate::Exec("bin/check-x".to_string())), &mut unbuilt);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(program, Ok(true), "an untracked, unbuilt executable holds");
        assert!(unbuilt.is_empty(), "{:?}", unbuilt);
        assert_eq!(first, Ok(false));
        assert!(untracked[0].starts_with("exec target not tracked"), "{:?}", untracked);
        assert_eq!(second, Ok(true));
        assert!(tracked.is_empty(), "{:?}", tracked);
        assert_eq!(third, Ok(false));
        assert!(misplaced[0].starts_with("exec field outside the gates directory"), "{:?}", misplaced);
    }

    const DISPOSITION: &str = "| `check-reference` | Reference-only — carried by the binary with no descriptor. |";

    fn reg(
        members: &[&str],
        dispatching: &[&str],
        roster: &[(&str, &str)],
        decls: &[(&str, &str)],
    ) -> RegistrationVerdict {
        registration_parity(
            "scripts/gates.list",
            &strs(members),
            &strs(dispatching),
            &rows(roster),
            &rows(decls),
            &strs(&["kitroot"]),
            false,
        )
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion I's forward arm: a
    // dispatchable member the battery cannot reach is a finding until the registration file it is
    // missing from says why. The declared instance is counted rather than dropped silently.
    #[test]
    fn an_in_scope_subcommand_the_registration_omits_is_a_finding_until_it_is_declared() {
        let v = reg(
            &["check-listed"],
            &["check-listed"],
            &[("check-listed", "kitroot"), ("check-residue", "kitroot")],
            &[],
        );
        assert_eq!(v.declared, 0);
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].starts_with("registered nowhere: the binary carries 'check-residue'"));

        let v = reg(
            &["check-listed"],
            &["check-listed"],
            &[("check-listed", "kitroot"), ("check-residue", "kitroot")],
            &[("check-residue", "this tree declares no glossary")],
        );
        assert!(v.findings.is_empty(), "{:?}", v.findings);
        assert_eq!(v.declared, 1);
    }

    fn smoke(body: &str, roster: &[(&str, &str)], own_shell: &[&str]) -> SmokeVerdict {
        let text = format!("#!/usr/bin/env bash\ncat >> scripts/gates.list <<'EOF'\n{}EOF\n", body);
        smoke_registry_parity("kitroot", "kitroot/smoke/install.sh", &text, &rows(roster), &strs(own_shell))
    }

    const KIT_ROSTER: &[(&str, &str)] =
        &[("check-one", "kitroot"), ("check-two", "kitroot"), ("check-other", "otherkit")];

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion J's forward arm over the whole
    // owned roster: registered or declared clears, omitted reds, and another kit's member is no
    // member of this kit's roster at all
    #[test]
    fn a_kit_smoke_registry_covers_its_owned_subcommands_and_only_those() {
        let v = smoke("check-one\n# unregistered: check-two — needs a surface\n", KIT_ROSTER, &[]);
        assert!(v.findings.is_empty(), "{:?}", v.findings);
        assert_eq!((v.registered, v.declared), (1, 1));

        let v = smoke("check-one\n", KIT_ROSTER, &[]);
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].starts_with("registered nowhere: the binary carries 'check-two' and kitroot/smoke/install.sh"));

        let v = smoke("check-one\ncheck-two\ncheck-other\ncheck-shell\n", KIT_ROSTER, &["check-shell"]);
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].starts_with("foreign smoke registration: kitroot/smoke/install.sh registers 'check-other'"));

        let v = smoke("check-one\ncheck-two\n# unregistered: check-two — stale\n", KIT_ROSTER, &[]);
        assert!(v.findings.iter().any(|f| f.starts_with("stale unregistered declaration")), "{:?}", v.findings);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — a kit owning subcommands owes exactly one
    // registry heredoc, and a kit owning none owes none
    #[test]
    fn an_owning_kit_carries_exactly_one_smoke_registry() {
        let roster = rows(KIT_ROSTER);
        let none = smoke_registry_parity("kitroot", "s", "#!/usr/bin/env bash\n", &roster, &[]);
        assert!(none.findings[0].starts_with("no smoke registry: s"), "{:?}", none.findings);
        let one = "cat >> scripts/gates.list <<'EOF'\ncheck-one\ncheck-two\nEOF\n";
        let two = smoke_registry_parity("kitroot", "s", &format!("{}{}", one, one), &roster, &[]);
        assert!(two.findings[0].starts_with("2 smoke registries: s"), "{:?}", two.findings);
        let owns_none = smoke_registry_parity("emptykit", "s", "#!/usr/bin/env bash\n", &roster, &[]);
        assert!(owns_none.findings.is_empty());
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the scope clause is assertion B's, so
    // a subcommand from a kit this tree did not vendor owes no declaration: the unscoped equality
    // would demand one per unvendored member in every consumer of the shared binary.
    #[test]
    fn a_subcommand_from_an_unvendored_kit_owes_no_registration_declaration() {
        let v = reg(&[], &[], &[("check-foreign", "otherkit")], &[]);
        assert!(v.findings.is_empty(), "{:?}", v.findings);
        assert_eq!(v.declared, 0);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the two stale shapes, which are what
    // make the declaration a surface rather than a comment: a declaration naming a member that is
    // in fact registered, and one missing a field neither reader can do without.
    #[test]
    fn a_stale_or_half_written_declaration_is_a_finding() {
        let v = reg(
            &["check-listed"],
            &["check-listed"],
            &[("check-listed", "kitroot")],
            &[("check-listed", "a reason for a member that is registered")],
        );
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].starts_with("stale unregistered declaration:"));

        let v = reg(&[], &[], &[], &[("check-residue", "")]);
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].starts_with("declaration missing a field:"));
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the reverse arm and its scope, both
    // rows: the unlawful dispatching registration and the lawful shell gate beside it, because a
    // rule asserted on one row alone is half-asserted.
    #[test]
    fn a_registration_the_binary_does_not_carry_reds_only_where_it_dispatches() {
        let v = reg(&["check-gone"], &["check-gone"], &[], &[]);
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].starts_with("registration names no subcommand:"));

        let v = reg(&["check-shell"], &[], &[], &[]);
        assert!(v.findings.is_empty(), "{:?}", v.findings);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the subset vendoring: a subcommand
    // whose owning kit is absent is not a stranded implementation; it is out of scope, counted,
    // and said so. Every consumer is in this configuration once a second kit ports.
    #[test]
    fn a_subcommand_from_an_unvendored_kit_is_out_of_scope_and_counted() {
        let v = roster_parity(
            &strs(&["check-vendored"]),
            &rows(&[("check-vendored", "kitroot"), ("check-foreign", "otherkit")]),
            &strs(&["kitroot"]),
            false,
            "",
        );
        assert!(v.findings.is_empty(), "{:?}", v.findings);
        assert_eq!((v.in_scope, v.out_of_scope, v.refonly), (1, 1, 0));
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the near miss: the scoping must narrow
    // what the assertion speaks for and nothing else. A rule that scoped by "no descriptor" rather
    // than by owner passes the case above and this one too.
    #[test]
    fn an_in_scope_kit_missing_a_descriptor_still_reds() {
        let v = roster_parity(
            &strs(&["check-vendored"]),
            &rows(&[("check-vendored", "kitroot"), ("check-orphan", "kitroot")]),
            &strs(&["kitroot"]),
            false,
            "",
        );
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].contains("the binary carries 'check-orphan' with no check-orphan.gate descriptor"));
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the consumer sentinel in an adopter,
    // which holds the subcommand the payload shipped and can never hold a descriptor for it
    #[test]
    fn a_consumer_declared_subcommand_is_out_of_scope_in_an_adopter() {
        let v = roster_parity(
            &strs(&["check-vendored"]),
            &rows(&[("check-vendored", "kitroot"), ("check-consumer", "-")]),
            &strs(&["kitroot"]),
            false,
            "",
        );
        assert!(v.findings.is_empty(), "{:?}", v.findings);
        assert_eq!((v.in_scope, v.out_of_scope), (1, 1));
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the consumer clause's other direction:
    // an adopter writing its own descriptor for a consumer-declared member reds naming it, while
    // the publishing tree holding the same descriptor and a kit-owned shadow stay clean
    #[test]
    fn a_consumer_declared_descriptor_reds_in_an_adopter_only() {
        let roster = rows(&[("check-vendored", "kitroot"), ("check-consumer", "-")]);
        let adopter = roster_parity(&strs(&["check-consumer", "check-vendored"]), &roster, &strs(&["kitroot"]), false, "");
        assert_eq!(adopter.findings.len(), 1, "{:?}", adopter.findings);
        assert!(adopter.findings[0].starts_with("consumer-declared descriptor in a non-publishing tree: check-consumer.gate"));
        let publisher = roster_parity(&strs(&["check-consumer", "check-vendored"]), &roster, &strs(&["kitroot"]), true, "");
        assert!(publisher.findings.is_empty(), "{:?}", publisher.findings);
        let shadow = roster_parity(&strs(&["check-vendored"]), &roster, &strs(&["kitroot"]), false, "");
        assert!(shadow.findings.is_empty(), "{:?}", shadow.findings);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — and in scope in the publishing tree,
    // which is the only tree where a stranded implementation can be created: ruling these members
    // permanently out of scope would end, for the whole consumer-declared corpus, the one
    // assertion this half exists for.
    #[test]
    fn the_same_sentinel_is_in_scope_in_a_publishing_tree_and_clears_with_a_descriptor() {
        let red = roster_parity(
            &strs(&["check-vendored"]),
            &rows(&[("check-vendored", "kitroot"), ("check-consumer", "-")]),
            &strs(&["kitroot"]),
            true,
            "",
        );
        assert_eq!(red.findings.len(), 1, "{:?}", red.findings);
        assert!(red.findings[0].contains("the binary carries 'check-consumer' with no check-consumer.gate descriptor"));
        let green = roster_parity(
            &strs(&["check-consumer", "check-vendored"]),
            &rows(&[("check-vendored", "kitroot"), ("check-consumer", "-")]),
            &strs(&["kitroot"]),
            true,
            "",
        );
        assert!(green.findings.is_empty(), "{:?}", green.findings);
        assert_eq!((green.in_scope, green.out_of_scope), (2, 0));
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the other direction stays
    // unrestricted, the obvious implementation restricting one loop and accidentally both
    #[test]
    fn a_descriptor_naming_no_subcommand_reds_under_the_scoped_path() {
        let v = roster_parity(
            &strs(&["check-extra", "check-vendored"]),
            &rows(&[("check-vendored", "kitroot"), ("check-foreign", "otherkit")]),
            &strs(&["kitroot"]),
            false,
            "",
        );
        assert_eq!(v.findings.len(), 1, "{:?}", v.findings);
        assert!(v.findings[0].contains("descriptor names no subcommand: check-extra.gate"));
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the reference-only allowance, and the
    // post-revert configuration it is what keeps live: zero descriptors, where the roster half is
    // the only half with anything to say.
    #[test]
    fn a_reference_only_disposition_excuses_a_subcommand_nothing_declares() {
        let v = roster_parity(
            &[],
            &rows(&[("check-reference", "kitroot")]),
            &strs(&["kitroot"]),
            false,
            DISPOSITION,
        );
        assert!(v.findings.is_empty(), "{:?}", v.findings);
        assert_eq!((v.in_scope, v.refonly), (1, 1));
        let undisposed = roster_parity(
            &[],
            &rows(&[("check-reference", "kitroot")]),
            &strs(&["kitroot"]),
            false,
            "| `check-reference` | Ported. |",
        );
        assert_eq!(undisposed.findings.len(), 1, "{:?}", undisposed.findings);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion H resolves the
    // declaration's own pointer and nothing else, over the two live heading levels
    #[test]
    fn a_pointed_at_section_is_read_at_its_own_depth() {
        let doc = "# top\n## check-held\nthe hold is port-until: blocked\n### deeper\nstill inside\n## next\nout\n";
        assert!(spec_section_body(doc, "check-held").contains("port-until"));
        assert!(spec_section_body(doc, "check-held").contains("still inside"));
        assert!(!spec_section_body(doc, "check-held").contains("out"));
        assert_eq!(spec_section_body(doc, "absent"), "");
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, roster-derived matrix:
    // an expression passes, a literal is reported with its line, and the declaration is counted
    // either way
    #[test]
    fn a_matrix_literal_is_reported_and_an_expression_is_not() {
        let wf = "jobs:\n  build:\n    strategy:\n      matrix:\n        target: ${{ fromJson(x) }}\n        os: ubuntu-latest\n";
        let (n, lits) = matrix_literals(wf);
        assert_eq!(n, 1);
        assert_eq!(lits.len(), 1);
        assert!(lits[0].1.contains("ubuntu-latest"));
        assert_eq!(matrix_literals("      matrix: ${{ x }}\n").1.len(), 0);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, one producer per digest:
    // verification is unrestricted, and a job's own counters end at the next job
    #[test]
    fn a_digest_is_counted_per_job_and_verification_is_not_a_computation() {
        let wf = "jobs:\n  a:\n    steps:\n      - run: sha256sum x > x.sha256\n      - run: sha256sum y > y.sha256\n  b:\n    steps:\n      - uses: actions/download-artifact@v4\n      - run: sha256sum -c x.sha256\n";
        let jobs = workflow_digests(wf, &mut Vec::new()).unwrap();
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].computed, 2);
        assert_eq!(jobs[1].computed, 0);
        assert!(jobs[1].downloads && !jobs[1].uploads);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, a digest is an invocation:
    // a presence-loop word, a string and a comment name the tool without running it, and a block
    // body is read to the end of its indentation
    #[test]
    fn a_mention_of_the_hasher_is_not_a_computation() {
        let wf = "jobs:\n  smoke:\n    steps:\n      - uses: actions/download-artifact@v4\n      - run: |\n          for t in bash sha256sum \\\n                   shasum tar; do\n            command -v \"$t\" || echo \"no sha256sum\"\n          done\n          # sha256sum x > x.sha256\n          shasum -a 256 -c x.sha256\n      - run: 'echo sha256sum'\n";
        let jobs = workflow_digests(wf, &mut Vec::new()).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].computed, 0);
        let block = "jobs:\n  a:\n    steps:\n      - run: >\n          ( cd out && sha256sum \"$(basename \"$b\")\" > \"$b.sha256\" )\n      - run: shasum -a 256 y > y.sha256\n";
        assert_eq!(workflow_digests(block, &mut Vec::new()).unwrap()[0].computed, 2);
    }

    // spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion F, the alternatives of one
    // `if` chain are one emission, while two emissions in one arm, or one beside the chain, are two
    #[test]
    fn a_hasher_branch_pair_is_one_producer() {
        let pair = "if command -v sha256sum >/dev/null; then\n  ( sha256sum b > b.sha256 )\nelse\n  ( shasum -a 256 b > b.sha256 )\nfi\n";
        assert_eq!(digest_producers(pair, false, &mut Vec::new()).unwrap(), 1);
        let beside = format!("{}sha256sum b > b.sha256\n", pair);
        assert_eq!(digest_producers(&beside, false, &mut Vec::new()).unwrap(), 2);
        let twice = "if x; then sha256sum a > a.s; sha256sum b > b.s; else shasum a > a.s; fi\n";
        assert_eq!(digest_producers(twice, false, &mut Vec::new()).unwrap(), 2);
    }

    #[test]
    fn a_target_triple_takes_three_or_four_segments() {
        assert!(well_formed_triple("x86_64-unknown-linux-gnu"));
        assert!(well_formed_triple("aarch64-apple-darwin"));
        assert!(!well_formed_triple("linux"));
        assert!(!well_formed_triple("a-b-c-d-e"));
        assert!(!well_formed_triple("a-b-"));
    }
}
