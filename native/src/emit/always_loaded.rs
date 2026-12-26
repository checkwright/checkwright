// spec: context-kit/SPEC.md §The always-loaded meter — the standing per-session surface against
// the committed baseline. Two levels: `measure` produces the figures and `emit` renders the three
// modes over them, which is what lets `kpi-always-loaded` read them as data (§bin/footprint).
use crate::exit::Fault;
use crate::history::Blobs;
use crate::{proc, programs};
use crate::section;
use crate::stages;
use crate::walk;

// spec: context-kit/SPEC.md §The always-loaded meter — the meter's context-kit rows; the two
// `GATE_SDK_*` names they derive from are deliberately absent, since the closure carries them.
pub const KNOBS: &[&str] = &[
    "CONTEXT_KIT_SURFACES",
    "CONTEXT_KIT_HOOK_CMD",
    "CONTEXT_KIT_BASELINE_FILE",
    "CONTEXT_KIT_GROWTH_PATHS",
    "CONTEXT_KIT_CEILING_FILE",
    "CONTEXT_KIT_RATCHET_PATHS",
    "CONTEXT_KIT_STATE_FILE",
    "GATE_SDK_NATIVE_BIN",
];

// spec: context-kit/SPEC.md §The always-loaded meter — the usage an unrecognized mode operand
// prints, the half of the bin/-tool contract that does not retire to the front-end.
pub const USAGE: &str = "usage: --emit always-loaded [--growth | --update-baseline | --ceiling]\n  bare: the total, its per-part split, the delta since the baseline and the surfaces' delta since the iteration start; --growth: per-file net growth since the iteration start, else since the baseline commit; --update-baseline: rewrite the baseline row; --ceiling: rewrite the ceiling file to current sizes";

const BASELINE_HEADER: &str = "# contract: context-kit/SPEC.md §The always-loaded meter";

pub const CEILING_HEADER: &str = "# contract: context-kit/SPEC.md §The surface ratchet";

// spec: context-kit/SPEC.md §The always-loaded meter — the measurement, read by the arm and by
// `kpi-always-loaded`. The baseline row's fourth field is not one — its only reader is the update
// mode's rewrite, which reads the row.
pub struct Measurement {
    pub surface: u64,
    pub hook: u64,
    pub total: u64,
    pub base_total: Option<u64>,
    pub base_commit: String,
    pub base_surface: Option<u64>,
    pub start_commit: String,
    pub start_surface: Option<u64>,
    pub legacy: bool,
}

impl Measurement {
    // spec: context-kit/SPEC.md §The always-loaded meter — stale: the row's surface count is not
    // the surfaces' size at the iteration start; the surface half only
    pub fn stale(&self) -> bool {
        matches!((self.base_surface, self.start_surface), (Some(b), Some(s)) if b != s)
    }
}

// spec: context-kit/SPEC.md §The always-loaded meter — `[[:space:]]` as the holder's `grep -E`
// reads it inside one line, so a carriage return or a form feed leads a blank line here too.
fn trim_space(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\u{b}', '\u{c}', '\r'])
}

// spec: context-kit/SPEC.md §The always-loaded meter — `read -r total surface commit extra` over the
// baseline row: three whitespace-delimited fields and then the remainder verbatim, which is what
// preserves a consumer's fourth field through the update mode's rewrite.
fn split_row(line: &str) -> Row {
    let mut rest = line.trim_start_matches([' ', '\t', '\u{b}', '\u{c}', '\r']);
    let mut fields: Vec<String> = Vec::new();
    for _ in 0..3 {
        let end = rest
            .find([' ', '\t', '\u{b}', '\u{c}', '\r'])
            .unwrap_or(rest.len());
        fields.push(rest[..end].to_string());
        rest = rest[end..].trim_start_matches([' ', '\t', '\u{b}', '\u{c}', '\r']);
    }
    Row {
        total: fields[0].clone(),
        surface: fields[1].clone(),
        commit: fields[2].clone(),
        extra: trim_space(rest).to_string(),
    }
}

struct Row {
    total: String,
    surface: String,
    commit: String,
    extra: String,
}

fn digits(field: &str) -> bool {
    !field.is_empty() && field.bytes().all(|c| c.is_ascii_digit())
}

// spec: context-kit/SPEC.md §The always-loaded meter — `^[0-9]+cp$`: a field that is not a
// non-negative code-point figure carries no figure, rather than one read off a partial parse.
fn count(field: &str) -> Option<u64> {
    field.strip_suffix("cp").filter(|d| digits(d)).and_then(|d| d.parse::<u64>().ok())
}

// spec: context-kit/SPEC.md §The always-loaded meter — a figure with no `cp` suffix is a line-unit
// row from before the re-unit: the discontinuity is read where the reader meets it
fn legacy(field: &str) -> bool {
    digits(field)
}

// spec: context-kit/SPEC.md §The always-loaded meter — the meter's measure, shared with the
// ratchet: the code-point count of the text (section::cp_size), so a reflow moves nothing
pub fn cp_of(b: &[u8]) -> u64 {
    let text = String::from_utf8_lossy(b);
    section::cp_size(text.lines()) as u64
}

// spec: context-kit/SPEC.md §The always-loaded meter — the baseline row is the file's first line
// that is neither blank nor a comment; an absent file has no row, which is the no-delta reading.
fn baseline_row(path: &str) -> Option<Row> {
    let text = std::fs::read(path).ok()?;
    row_in(&String::from_utf8_lossy(&text))
}

// spec: drift-kit/SPEC.md §Bundled KPIs — the surface count a revision's baseline row holds
pub(crate) fn baseline_surface(text: &str) -> Option<u64> {
    count(&row_in(text)?.surface)
}

fn row_in(text: &str) -> Option<Row> {
    let line = text
        .lines()
        .find(|l| {
            let t = trim_space(l);
            !t.is_empty() && !t.starts_with('#')
        })?
        .to_string();
    Some(split_row(&line))
}

// spec: context-kit/SPEC.md §The always-loaded meter — the mark the meter's spawn of the hook body
// carries, read by the session-context hook
pub const METERED_VAR: &str = "CHECKWRIGHT_BRIEF_METERED";

// spec: context-kit/SPEC.md §The always-loaded meter — the hook body is the code points the knob's
// command writes, spawned with the metered mark: the knob is a consumer command seam, so the spawn is
// the contract rather than an implementation detail.
pub(crate) fn hook_body(argv: &[String]) -> Vec<u8> {
    let Some((program, rest)) = argv.split_first() else {
        return Vec::new();
    };
    let args: Vec<&str> = rest.iter().map(String::as_str).collect();
    let program = programs::Program::consumer("CONTEXT_KIT_HOOK_CMD", program.as_str());
    let mark = [(METERED_VAR.to_string(), "1".to_string())];
    match proc::run_with_env(&program, &args, &mark) {
        Ok(o) => o.streams().0.to_vec(),
        // spec: context-kit/SPEC.md §The always-loaded meter — a hook command that could not run
        // contributes nothing, the holder's `|| true`: its stdout is read whatever its status, so
        // a failing command that still printed is counted on what it printed.
        Err(_) => Vec::new(),
    }
}

// spec: context-kit/SPEC.md §The surface ratchet — the governed set is the configured surfaces plus
// every *tracked* file the ratchet pathspecs match, so an untracked scratch copy of a template
// never enters it; `git ls-files` resolves the pathspecs rather than a walk re-implementing them.
// spec: gate-sdk/SPEC.md §Fail-closed contract — a `git` that could not list is an error rather
// than an empty match, which would silently shrink the governed set to the surfaces alone.
pub fn governed() -> Result<Vec<(String, u64)>, Fault> {
    let surfaces = walk::knob_array("CONTEXT_KIT_SURFACES").map_err(Fault::refused)?;
    let specs = walk::knob_array("CONTEXT_KIT_RATCHET_PATHS").map_err(Fault::refused)?;
    let specs: Vec<&str> = specs.iter().map(String::as_str).filter(|s| !s.is_empty()).collect();
    let mut out: Vec<(String, u64)> = Vec::new();
    for p in surfaces.iter().filter(|p| !p.is_empty()) {
        out.push((p.clone(), cp_of(&surface_bytes(p)?)));
    }
    if !specs.is_empty() {
        let matched = crate::listing::tracked(None, &specs)
            .map_err(|e| Fault::tool(e.text_or(|_| "git ls-files could not list the ratchet pathspecs".to_string())))?;
        // spec: context-kit/SPEC.md §The surface ratchet — a matched file absent from the working
        // tree is a deletion the commit makes
        for p in matched {
            if p.is_empty() || out.iter().any(|(q, _)| *q == p) || !std::path::Path::new(&p).is_file() {
                continue;
            }
            let b = std::fs::read(&p).map_err(|e| Fault::input(format!("cannot read the governed file {}: {}", p, e)))?;
            out.push((p, cp_of(&b)));
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

// spec: context-kit/SPEC.md §The always-loaded meter — a surface is a configured file on the output
// contract's split: no regular file at its path is refused, a failed lookup or read is input, and
// no surface is ever counted as zero
pub(crate) fn surface_bytes(p: &str) -> Result<Vec<u8>, Fault> {
    let unread = |e: std::io::Error| Fault::input(format!("cannot read the always-loaded surface {}: {}", p, e));
    match crate::exit::lookup(std::path::Path::new(p)) {
        crate::exit::Lookup::Absent => Err(Fault::refused(format!(
            "CONTEXT_KIT_SURFACES names {}, which is no file \u{2014} set the knob to the surface you mean, or create the file",
            p
        ))),
        crate::exit::Lookup::Unreached(e) => Err(unread(e)),
        crate::exit::Lookup::File => std::fs::read(p).map_err(unread),
    }
}

// spec: context-kit/SPEC.md §The surface ratchet — the ceiling file: `<n>cp <path>` rows under a
// `# contract:` header; an unparsable or line-unit row is refused, since a dropped row is a surface
// silently ungoverned
pub fn ceiling_rows(path: &str) -> Result<Vec<(u64, String)>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read the ceiling file {}: {}", path, e))?;
    let mut rows: Vec<(u64, String)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let t = trim_space(line);
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let bad = || format!("{}:{}: unparsable ceiling row: {}", path, n + 1, t);
        let (size, rest) = t.split_at(t.find([' ', '\t']).ok_or_else(bad)?);
        let file = trim_space(rest);
        if legacy(size) {
            let cause = format!("{}:{}: ceiling row in the retired line unit: {}", path, n + 1, t);
            let door = crate::gates::door_command("--emit always-loaded --ceiling")
                .map_err(|e| format!("{} — {}", cause, e))?;
            return Err(format!("{} — re-stamp with `{}`", cause, door));
        }
        let size: u64 = count(size).ok_or_else(bad)?;
        if file.is_empty() {
            return Err(bad());
        }
        rows.push((size, file.to_string()));
    }
    Ok(rows)
}

// spec: context-kit/SPEC.md §The surface ratchet — the writer: every row rewritten to the current
// size, so one act raises a grown file and locks a cut made beside it. Rows come out sorted by
// path because the governed set is. The write is checked, the baseline arm's own refusal shape.
pub fn write_ceiling(path: &str) -> Result<String, Fault> {
    let rows = governed()?;
    let mut body = String::from(CEILING_HEADER);
    body.push('\n');
    for (file, size) in &rows {
        body.push_str(&format!("{}cp {}\n", size, file));
    }
    super::rewrite::write_over(path, body.as_bytes()).map_err(|e| Fault::tool(format!("cannot write {}: {}", path, e)))?;
    Ok(format!(
        "surface ceiling updated: {} governed file(s) in {}\n",
        rows.len(),
        path
    ))
}

// spec: context-kit/SPEC.md §The always-loaded meter — the surfaces' size at a past commit, read
// through one batched blob reader the caller holds, so a reader of many commits spawns one `git`;
// a path the commit does not carry counts zero, since a surface added since had no size at it.
// spec: drift-kit/SPEC.md §The statistics view — the always-loaded line reads each close commit here
pub(crate) fn surface_at(blobs: &mut Blobs, commit: &str, surfaces: &[String]) -> u64 {
    surfaces
        .iter()
        .filter_map(|p| blobs.at(commit, p).ok().flatten())
        .map(|t| cp_of(t.as_bytes()))
        .sum()
}

// spec: context-kit/SPEC.md §The always-loaded meter — the reader `surface_at` takes, opened at the
// toplevel; `None` where `git` cannot start, which every past-commit figure reads as absent
pub(crate) fn blobs() -> Option<Blobs> {
    let top = walk::toplevel().or_else(|_| walk::cwd()).ok()?;
    Blobs::open(&top).ok()
}

// spec: context-kit/SPEC.md §The always-loaded meter — `start` is the iteration-start commit the
// caller read, empty when there is none, which leaves every start figure absent.
pub fn measure(start: &str) -> Result<Measurement, Fault> {
    let surfaces = walk::knob_array("CONTEXT_KIT_SURFACES").map_err(Fault::refused)?;
    let mut surface = 0u64;
    for f in surfaces.iter().filter(|f| !f.is_empty()) {
        surface += cp_of(&surface_bytes(f)?);
    }
    let hook = cp_of(&hook_body(&walk::knob_array("CONTEXT_KIT_HOOK_CMD").map_err(Fault::refused)?));
    let row = baseline_row(&walk::knob_scalar("CONTEXT_KIT_BASELINE_FILE").map_err(Fault::refused)?);
    let start_surface = if start.is_empty() {
        None
    } else {
        Some(blobs().map_or(0, |mut b| surface_at(&mut b, start, &surfaces)))
    };
    Ok(Measurement {
        surface,
        hook,
        total: surface + hook,
        base_total: row.as_ref().and_then(|r| count(&r.total)),
        base_commit: row.as_ref().map_or(String::new(), |r| r.commit.clone()),
        base_surface: row.as_ref().and_then(|r| count(&r.surface)),
        start_commit: start.to_string(),
        start_surface,
        legacy: row.as_ref().is_some_and(|r| legacy(&r.total)),
    })
}

// spec: context-kit/SPEC.md §The always-loaded meter — `${commit:0:8}`, the short form both the
// bare line's delta suffix and the update mode's confirmation carry.
fn short(commit: &str) -> String {
    commit.chars().take(8).collect()
}

// spec: context-kit/SPEC.md §The always-loaded meter — the per-part parenthetical, shared by the
// bare line and the update mode's confirmation so the two cannot render one figure two ways.
fn parts(m: &Measurement) -> String {
    format!(
        "{}cp (surfaces {}cp \u{b7} hook {}cp)",
        m.total, m.surface, m.hook
    )
}

// spec: context-kit/SPEC.md §The always-loaded meter — the default invocation; with no start
// commit the line must stay byte-identical to the baseline-only reading.
pub fn line(m: &Measurement) -> String {
    let mut out = match m.base_total {
        _ if m.legacy => format!(
            "{}  baseline in retired line unit \u{2014} re-stamp with --update-baseline",
            parts(m)
        ),
        Some(base) => format!(
            "{}  {:+} since {}",
            parts(m),
            m.total as i64 - base as i64,
            short(&m.base_commit)
        ),
        None => parts(m),
    };
    if let Some(start) = m.start_surface {
        out.push_str(&format!(
            " \u{b7} surfaces {:+} since iteration start {}",
            m.surface as i64 - start as i64,
            short(&m.start_commit)
        ));
    }
    if m.stale() {
        out.push_str(" (baseline stale)");
    }
    out
}

// spec: context-kit/SPEC.md §The always-loaded meter — the growth worklist, from the iteration
// start else the baseline commit; a tie breaks by descending path bytes, `sort -rn`'s last resort.
fn growth(m: &Measurement, baseline_file: &str) -> Result<String, Fault> {
    let (from, label) = if !m.start_commit.is_empty() {
        (m.start_commit.as_str(), format!("iteration start {}", short(&m.start_commit)))
    } else if m.base_commit.is_empty() || !stages::commit_resolves(&m.base_commit) {
        return Ok(format!(
            "growth: no resolvable baseline commit in {}\n",
            baseline_file
        ));
    } else {
        (m.base_commit.as_str(), short(&m.base_commit))
    };
    let paths = walk::knob_array("CONTEXT_KIT_GROWTH_PATHS").map_err(Fault::refused)?;
    let mut args: Vec<&str> = vec!["diff", "-z", "--name-only", "--no-renames", from, "--"];
    args.extend(paths.iter().map(String::as_str));
    let changed = match crate::listing::names(None, &args) {
        Ok(names) => names,
        Err(crate::listing::Refusal::NotUtf8(e)) => return Err(Fault::input(e)),
        Err(_) => Vec::new(),
    };
    // spec: context-kit/SPEC.md §The always-loaded meter — net growth is the file's code-point size
    // now less its size at the start commit, a path absent on either side counting zero
    let mut rows: Vec<(i64, String)> = Vec::new();
    for f in &changed {
        let now = std::fs::read(f).map_or(0, |b| cp_of(&b)) as i64;
        let then = proc::run(&programs::GIT, &["show", &format!("{}:{}", from, f)])
            .ok()
            .and_then(|c| c.stdout().map(cp_of))
            .unwrap_or(0) as i64;
        if now > then {
            rows.push((now - then, f.to_string()));
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    let net: i64 = rows.iter().map(|(d, _)| d).sum();
    let mut out = format!(
        "growth since {}: {} file(s) grew, +{}cp net\n",
        label,
        rows.len(),
        net
    );
    if let (true, Some(b), Some(s)) = (m.stale(), m.base_surface, m.start_surface) {
        out.push_str(&format!(
            "baseline {} is stale: its surfaces count {}cp, the iteration opened at {}cp \u{2014} re-stamp with --update-baseline at close\n",
            short(&m.base_commit),
            b,
            s
        ));
    }
    for (d, f) in &rows {
        out.push_str(&format!("  +{}cp\t{}\n", d, f));
    }
    Ok(out)
}

// spec: context-kit/SPEC.md §The always-loaded meter — the close-stage act: the header, the
// `<total> <surface> <commit>` row and a consumer's trailing extra fields carried verbatim; the
// write is checked, so no confirmation line can report a rewrite that did not happen.
fn update_baseline(m: &Measurement, baseline_file: &str) -> Result<String, Fault> {
    // spec: context-kit/SPEC.md §The surface ratchet — close lowers an armed ratchet's ceilings in
    // the same act, and only where the file already exists: seeding one here would arm the gate on
    // a consumer that never asked for it.
    let ceiling_file = walk::knob_scalar("CONTEXT_KIT_CEILING_FILE").map_err(Fault::refused)?;
    let armed = std::path::Path::new(&ceiling_file).is_file();
    super::rewrite::writable_all([Some(baseline_file), armed.then_some(ceiling_file.as_str())].into_iter().flatten())?;
    let ceiling = if armed {
        Some(write_ceiling(&ceiling_file)?)
    } else {
        None
    };
    let commit = proc::run(&programs::GIT, &["rev-parse", "HEAD"])
        .ok()
        .and_then(|c| c.stdout().map(|o| String::from_utf8_lossy(o).trim().to_string()))
        .unwrap_or_else(|| "unknown".to_string());
    let extra = baseline_row(baseline_file).map_or(String::new(), |r| r.extra);
    let mut row = format!("{}cp {}cp {}", m.total, m.surface, commit);
    if !extra.is_empty() {
        row.push(' ');
        row.push_str(&extra);
    }
    super::rewrite::write_over(baseline_file, format!("{}\n{}\n", BASELINE_HEADER, row).as_bytes())
        .map_err(|e| Fault::tool(format!("cannot write {}: {}", baseline_file, e)))?;
    Ok(format!(
        "always-loaded baseline updated: {} @ {}\n{}",
        parts(m),
        short(&commit),
        ceiling.unwrap_or_default()
    ))
}

// spec: context-kit/SPEC.md §The always-loaded meter — the modes are operands drawn from a closed
// set, and one outside it is a refusal: a typo of `--update-baseline` would otherwise print an
// ordinary meter line at exit 0 while writing no baseline at all.
fn mode(args: &[String]) -> Result<Option<&str>, String> {
    let mut chosen: Option<&str> = None;
    for a in args {
        if a.is_empty() {
            continue;
        }
        if a != "--growth" && a != "--update-baseline" && a != "--ceiling" {
            return Err(format!("unrecognized mode: {}\n{}", a, USAGE));
        }
        if chosen.is_none() {
            chosen = Some(a.as_str());
        }
    }
    Ok(chosen)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let selected = mode(args).map_err(Fault::usage)?;
    // spec: context-kit/SPEC.md §The always-loaded meter — the ceiling reads no hook body, so its
    // command is not run
    if selected == Some("--ceiling") {
        return write_ceiling(&walk::knob_scalar("CONTEXT_KIT_CEILING_FILE").map_err(Fault::refused)?);
    }
    let state = walk::knob_scalar("CONTEXT_KIT_STATE_FILE").map_err(Fault::refused)?;
    let m = measure(&stages::iteration_start(&state))?;
    let baseline_file = walk::knob_scalar("CONTEXT_KIT_BASELINE_FILE").map_err(Fault::refused)?;
    match selected {
        Some("--growth") => growth(&m, &baseline_file),
        Some("--update-baseline") => update_baseline(&m, &baseline_file),
        _ => Ok(format!("always-loaded: {}\n", line(&m))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    // spec: context-kit/SPEC.md §The always-loaded meter — the mode operand is drawn from a closed
    // set, so a misspelling is refused rather than absorbed into the bare reading; an empty operand
    // is the holder's own `${1:-}` reading and selects the bare mode
    #[test]
    fn an_unrecognized_mode_operand_is_refused_and_an_empty_one_is_the_bare_reading() {
        for bad in ["--growht", "--help", "-h", "--update-baselines", "growth"] {
            let err = mode(&argv(&[bad]))
                .expect_err("a mode operand outside the closed set fell through to the bare mode");
            assert!(err.contains(bad), "the refusal named no offender: {}", err);
            assert!(err.contains("usage:"), "the refusal printed no usage: {}", err);
        }
        assert_eq!(mode(&argv(&[])).expect("an empty argv was refused"), None);
        assert_eq!(mode(&argv(&[""])).expect("an empty operand was refused"), None);
        assert_eq!(
            mode(&argv(&["--growth"])).expect("a legitimate mode was refused"),
            Some("--growth")
        );
        assert_eq!(
            mode(&argv(&["--ceiling"])).expect("the ratchet's writing mode was refused"),
            Some("--ceiling")
        );
    }

    // spec: context-kit/SPEC.md §The surface ratchet — the ceiling file's grammar: a `# contract:`
    // header and blank lines carry no row, and a row the reader cannot parse is an error rather
    // than a row dropped, which would leave a governed surface silently ungoverned
    #[test]
    fn the_ceiling_file_parses_its_rows_and_refuses_one_it_cannot_read() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("ck-ceiling-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        let path = dir.join("surface-ceiling.txt");
        let p = path.to_string_lossy().to_string();

        std::fs::write(&path, format!("{}\n\n194cp CLAUDE.md\n 40cp\tkit/templates/a.md \n", CEILING_HEADER))
            .expect("cannot write the scratch ceiling file");
        assert_eq!(
            ceiling_rows(&p).expect("a well-formed ceiling file was refused"),
            vec![
                (194u64, "CLAUDE.md".to_string()),
                (40u64, "kit/templates/a.md".to_string()),
            ]
        );

        for bad in ["CLAUDE.md\n", "x CLAUDE.md\n", "194cp\n", "194cp \n", "12xcp CLAUDE.md\n"] {
            std::fs::write(&path, format!("{}\n{}", CEILING_HEADER, bad))
                .expect("cannot write the scratch ceiling file");
            let err = ceiling_rows(&p)
                .expect_err("an unparsable ceiling row was absorbed rather than refused");
            assert!(err.contains("unparsable"), "the refusal named no cause: {}", err);
        }
        std::fs::write(&path, format!("{}\n194 CLAUDE.md\n", CEILING_HEADER)).expect("cannot write");
        let err = ceiling_rows(&p).expect_err("a line-unit ceiling row was read as code points");
        assert!(err.contains("retired line unit") && err.contains("--ceiling"), "{}", err);

        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: context-kit/SPEC.md §The always-loaded meter — the baseline row's fourth field is the
    // consumer's own and survives the split, and a row shorter than three fields reads as empty
    // rather than as a mis-assigned commit
    #[test]
    fn the_baseline_row_splits_three_fields_and_keeps_the_remainder_verbatim() {
        let fields = |r: Row| (r.total, r.surface, r.commit, r.extra);
        let s = |v: &str| v.to_string();
        assert_eq!(
            fields(split_row("213cp 203cp de046195 41 extra")),
            (s("213cp"), s("203cp"), s("de046195"), s("41 extra"))
        );
        assert_eq!(
            fields(split_row("  213   203   de046195  ")),
            (s("213"), s("203"), s("de046195"), String::new())
        );
        assert_eq!(
            fields(split_row("213 203")),
            (s("213"), s("203"), String::new(), String::new())
        );
        assert_eq!(count("203cp"), Some(203));
        assert_eq!(count("203"), None);
        assert!(legacy("203") && !legacy("203cp"));
        assert_eq!(count("-3cp"), None);
        assert_eq!(count(""), None);
    }

    // spec: context-kit/SPEC.md §The always-loaded meter — the start figures: the surfaces' delta
    // since the iteration start rides the line, and the stale mark fires only when both surface
    // counts exist and differ
    #[test]
    fn the_bare_line_adds_the_start_delta_and_marks_a_baseline_that_missed_the_start() {
        let m = Measurement {
            surface: 203,
            hook: 10,
            total: 213,
            base_total: Some(211),
            base_commit: "de0461952f".to_string(),
            base_surface: Some(201),
            start_commit: "d57c4fec11".to_string(),
            start_surface: Some(201),
            legacy: false,
        };
        assert!(!m.stale());
        assert_eq!(
            line(&m),
            "213cp (surfaces 203cp \u{b7} hook 10cp)  +2 since de046195 \u{b7} surfaces +2 since iteration start d57c4fec"
        );
        let m = Measurement {
            base_surface: Some(190),
            ..m
        };
        assert!(m.stale());
        assert_eq!(
            line(&m),
            "213cp (surfaces 203cp \u{b7} hook 10cp)  +2 since de046195 \u{b7} surfaces +2 since iteration start d57c4fec (baseline stale)"
        );
        let m = Measurement {
            base_surface: None,
            ..m
        };
        assert!(!m.stale(), "a row with no surface count was marked stale");
    }

    // spec: context-kit/SPEC.md §The always-loaded meter — the default invocation's line, and a
    // baseline whose total is not a number carries no delta rather than a nonsense one
    #[test]
    fn the_bare_line_carries_the_parts_and_only_a_numeric_baseline_adds_a_delta() {
        let m = Measurement {
            surface: 203,
            hook: 10,
            total: 213,
            base_total: Some(211),
            base_commit: "de0461952f".to_string(),
            base_surface: Some(1),
            start_commit: String::new(),
            start_surface: None,
            legacy: false,
        };
        assert_eq!(line(&m), "213cp (surfaces 203cp \u{b7} hook 10cp)  +2 since de046195");
        let m = Measurement {
            base_total: None,
            ..m
        };
        assert_eq!(line(&m), "213cp (surfaces 203cp \u{b7} hook 10cp)");
        let m = Measurement {
            base_total: Some(227),
            ..m
        };
        assert_eq!(line(&m), "213cp (surfaces 203cp \u{b7} hook 10cp)  -14 since de046195");
        let m = Measurement { legacy: true, ..m };
        assert_eq!(
            line(&m),
            "213cp (surfaces 203cp \u{b7} hook 10cp)  baseline in retired line unit \u{2014} re-stamp with --update-baseline"
        );
    }
}
