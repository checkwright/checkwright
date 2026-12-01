// spec: lifecycle-kit/SPEC.md §check-authority-claim — on the consumer's bound surfaces a claim of
// an authority class states that class as the steering vocabulary defines it: a ruling only where
// the record held it, a direction with its stamp, and no bound authority fixed in kit text
use crate::emit::ruling_staleness::ruling_names;
use crate::ere::Ere;
use crate::exit::Fault;
use crate::{proc, programs, spec, walk};
use std::collections::BTreeSet;
use std::path::Path;

const VALVE: &str = "authority-claim-exempt:";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-authority-claim: {}", e);
            e.status()
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Arm {
    A,
    B,
    C,
}

impl Arm {
    fn tag(self) -> &'static str {
        match self {
            Arm::A => "A",
            Arm::B => "B",
            Arm::C => "C",
        }
    }

    fn what(self) -> &'static str {
        match self {
            Arm::A => "a ruling claimed that the ruling record never held",
            Arm::B => "a direction claimed without its ', <YYYY-MM-DD>' stamp",
            Arm::C => "a bound authority fixed in kit text",
        }
    }
}

fn patterns(knob: &str) -> Result<Vec<Ere>, Fault> {
    walk::knob_array(knob)
        .map_err(Fault::refused)?
        .iter()
        .map(|p| Ere::compile(p).map_err(|e| Fault::input(format!("{}: pattern '{}' does not compile: {}", knob, p, e))))
        .collect()
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).filter(|a| !a.is_empty()).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let ruling = patterns("LIFECYCLE_KIT_RULING_CLAIM_RE")?;
    let stamped = patterns("LIFECYCLE_KIT_STAMPED_CLASS_RE")?;
    let bound = patterns("LIFECYCLE_KIT_BOUND_AUTHORITY_RE")?;
    let record = walk::knob_scalar("LIFECYCLE_KIT_RULING_RECORD").map_err(Fault::refused)?;
    if !ruling.is_empty() && record.is_empty() {
        return Err(Fault::refused(
            "LIFECYCLE_KIT_RULING_CLAIM_RE is bound but LIFECYCLE_KIT_RULING_RECORD is empty — a tree that claims rulings and keeps no record contradicts itself",
        ));
    }
    if ruling.is_empty() && stamped.is_empty() && bound.is_empty() {
        println!("AUTHORITY-CLAIM: clean (not applicable: no claim pattern bound — LIFECYCLE_KIT_RULING_CLAIM_RE, LIFECYCLE_KIT_STAMPED_CLASS_RE and LIFECYCLE_KIT_BOUND_AUTHORITY_RE are empty)");
        return Ok(0);
    }

    let mut findings: Vec<String> = Vec::new();
    let mut walked = 0usize;

    let record_path = spec::strip_dot_slash(&Path::new(root).join(&record).display().to_string());
    let names = if ruling.is_empty() { Vec::new() } else { record_names(root, &record, &record_path)? };
    let globs = walk::knob_array("LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS").map_err(Fault::refused)?;
    if !globs.is_empty() && !(ruling.is_empty() && stamped.is_empty()) {
        let mut files: Vec<String> = walk::glob_corpus(Path::new(root), &globs)
            .map_err(Fault::input)?
            .into_iter()
            .filter(|p| p.is_file())
            .map(|p| spec::strip_dot_slash(&p.display().to_string()))
            .filter(|f| record.is_empty() || *f != record_path)
            .collect();
        files.sort();
        files.dedup();
        walked += files.len();
        let arms = [(Arm::A, &ruling[..]), (Arm::B, &stamped[..])];
        scan(&files, &arms, &names, &mut findings)?;
    }
    if !bound.is_empty() {
        let files = kit_text(root)?;
        walked += files.len();
        scan(&files, &[(Arm::C, &bound[..])], &[], &mut findings)?;
    }

    if !findings.is_empty() {
        println!("check-authority-claim: {} claim(s) misstate their authority class:", findings.len());
        for f in &findings {
            println!("{}", f);
        }
        println!("  help: [A] name the ruling as the record declares it, or restate the claim as the class it is — a direction stamped 'operator direction, <date>', a decision unstamped, advice stamped 'consult advice, <date>'.");
        println!("  help: [B] write the stamp: the class phrase followed by ', <YYYY-MM-DD>'.");
        println!("  help: [C] name the slot a consumer binds, never the authority it binds.");
        println!("  help: a deliberate keep tags 'authority-claim-exempt: <reason>' on the flagged line or the one above; the reason is mandatory.");
        return Ok(1);
    }
    println!(
        "AUTHORITY-CLAIM: clean ({} file(s) walked, {} ruling name(s) on record, no misstated claim)",
        walked,
        names.len()
    );
    Ok(0)
}

// spec: lifecycle-kit/SPEC.md §check-authority-claim — arm A is an existence test: every name a
// `ruling:` line of the record ever carried, history and live, lowercased for the substring lookup
fn record_names(root: &str, record: &str, record_path: &str) -> Result<Vec<String>, Fault> {
    let live = crate::exit::read_configured(record_path, "ruling record")?;
    let mut names: BTreeSet<String> = BTreeSet::new();
    for set in ruling_names(&live) {
        names.extend(set.into_iter().map(|n| n.to_ascii_lowercase()));
    }
    if walk::toplevel_in_opt(root).map_err(Fault::tool)?.is_some() {
        let log = proc::run(&programs::GIT, &["-C", root, "log", "--format=", "-p", "-U0", "--", record]).map_err(Fault::tool)?;
        let out = log
            .stdout()
            .ok_or_else(|| Fault::tool(format!("git log of the ruling record {} failed", record_path)))?;
        for line in String::from_utf8_lossy(out).lines() {
            if let Some(added) = line.strip_prefix('+').filter(|l| !l.starts_with("++")) {
                for set in ruling_names(added) {
                    names.extend(set.into_iter().map(|n| n.to_ascii_lowercase()));
                }
            }
        }
    }
    Ok(names.into_iter().collect())
}

// spec: lifecycle-kit/SPEC.md §check-authority-claim — arm C's corpus is derived: every markdown file
// under a resolved kit root, less `gate-tests/` and the amendment set
fn kit_text(root: &str) -> Result<Vec<String>, Fault> {
    let here = walk::cwd().map_err(Fault::tool)?;
    let anchor = walk::abs_against(&here, root);
    let amendment = walk::knob_scalar("LIFECYCLE_KIT_AMENDMENT_GLOB").map_err(Fault::refused)?;
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    let mut files: Vec<String> = Vec::new();
    for kr in walk::kit_roots_at(&anchor).map_err(Fault::refused)? {
        if kr.is_empty() {
            continue;
        }
        let dir = Path::new(root).join(&kr);
        if !dir.is_dir() {
            continue;
        }
        let found = walk::find_with_prune(&dir, &|n| n == "gate-tests" || prune.iter().any(|d| d == n)).map_err(Fault::input)?;
        for p in found {
            let base = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !base.ends_with(".md") || walk::glob_match(&amendment, base) {
                continue;
            }
            files.push(spec::strip_dot_slash(&p.display().to_string()));
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

// spec: lifecycle-kit/SPEC.md §check-authority-claim — the valve's window: a reasoned valve holds
// its own line and the one below, and a reasonless one holds nothing and is itself a finding
fn valves(files: &[String], out: &mut Vec<String>) -> Result<BTreeSet<(String, usize)>, Fault> {
    let mut held: BTreeSet<(String, usize)> = BTreeSet::new();
    for f in files {
        let text = spec::read_text(Path::new(f)).map_err(Fault::input)?;
        for (i, l) in text.lines().enumerate() {
            match super::task_path_claim::valve_reason(l, VALVE) {
                Some(r) if r.is_empty() => out.push(format!("  {}:{}: 'authority-claim-exempt:' carries no reason", f, i + 1)),
                Some(_) => {
                    held.insert((f.clone(), i + 1));
                    held.insert((f.clone(), i + 2));
                }
                None => {}
            }
        }
    }
    Ok(held)
}

// spec: lifecycle-kit/SPEC.md §check-authority-claim — the paragraph is the unit, whitespace-
// normalized and ASCII-lowercased; an inline code span is blanked byte for byte, so the offsets
// still map to physical lines
fn mask_code(s: &str) -> String {
    let mut b = s.as_bytes().to_vec();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'`' {
            if let Some(off) = b[i + 1..].iter().position(|&c| c == b'`') {
                let end = i + 1 + off + 1;
                for c in &mut b[i..end] {
                    *c = b' ';
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    String::from_utf8_lossy(&b).into_owned()
}

// spec: lifecycle-kit/SPEC.md §check-authority-claim — arm B's discharge: the match followed at once
// by `, <YYYY-MM-DD>`
fn stamped_after(hay: &str, end: usize) -> bool {
    let Some(rest) = hay.get(end..).and_then(|r| r.strip_prefix(", ")) else {
        return false;
    };
    let d = rest.as_bytes();
    d.len() >= 10
        && d[..10]
            .iter()
            .enumerate()
            .all(|(k, c)| if k == 4 || k == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

fn hits(hay: &str, re: &Ere) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0usize;
    while from <= hay.len() {
        let Some((s, e)) = re.find_from(hay, from) else { break };
        out.push((s, e));
        from = if e > s { e } else { s + 1 };
    }
    out
}

fn scan(files: &[String], arms: &[(Arm, &[Ere])], names: &[String], out: &mut Vec<String>) -> Result<(), Fault> {
    let held = valves(files, out)?;
    struct Sink<'a> {
        arms: &'a [(Arm, &'a [Ere])],
        names: &'a [String],
        held: &'a BTreeSet<(String, usize)>,
        out: &'a mut Vec<String>,
    }
    impl spec::ProseSink for Sink<'_> {
        fn on_pflush(&mut self, file: &str, para: &spec::Para) {
            if para.len() == 0 {
                return;
            }
            let flat = spec::flatten_para(para);
            let hay = mask_code(&flat.text).to_ascii_lowercase();
            let mut seen: BTreeSet<(&'static str, usize)> = BTreeSet::new();
            for (arm, res) in self.arms {
                // assertion A: a ruling claim names a ruling the record declares or ever declared
                if *arm == Arm::A && self.names.iter().any(|n| hay.contains(n.as_str())) {
                    continue;
                }
                for re in res.iter() {
                    for (s, e) in hits(&hay, re) {
                        // assertion B: a stamped-class claim carries its `, <date>` stamp
                        if *arm == Arm::B && stamped_after(&hay, e) {
                            continue;
                        }
                        // assertion C: kit text names the slot, never the authority it binds
                        let line = flat.line_at(s);
                        if self.held.contains(&(file.to_string(), line)) || !seen.insert((arm.tag(), s)) {
                            continue;
                        }
                        self.out.push(format!(
                            "  {}:{}: [{}] {}: '{}'",
                            file,
                            line,
                            arm.tag(),
                            arm.what(),
                            &flat.text[s..e]
                        ));
                    }
                }
            }
        }
    }
    let mut sink = Sink { arms, names, held: &held, out };
    spec::walk_prose(files, &[], spec::ProseReader { tilde: true, front_matter: false }, &mut sink).map_err(Fault::input)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: lifecycle-kit/SPEC.md §check-authority-claim — a stamp quoted as grammar is shown, not
    // made: the code span is blanked in place, so the offsets past it are unmoved
    #[test]
    fn a_code_span_is_blanked_byte_for_byte() {
        let s = "a `operator ruled` b";
        let m = mask_code(s);
        assert_eq!(m.len(), s.len());
        assert_eq!(m, format!("a {} b", " ".repeat("`operator ruled`".len())));
        assert_eq!(mask_code("an `unclosed span"), "an `unclosed span");
    }

    // spec: lifecycle-kit/SPEC.md §check-authority-claim — arm B's stamp is the comma form alone
    #[test]
    fn only_the_comma_date_form_is_a_stamp() {
        let hay = "operator direction, 2026-09-01 and operator direction of 2026-09-01 and operator direction, lead";
        let ends: Vec<usize> = hay.match_indices("operator direction").map(|(i, m)| i + m.len()).collect();
        assert!(stamped_after(hay, ends[0]));
        assert!(!stamped_after(hay, ends[1]));
        assert!(!stamped_after(hay, ends[2]));
        assert!(!stamped_after("operator direction, 2026-9-01", "operator direction".len()));
    }
}
