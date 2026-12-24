// spec: gate-sdk/SPEC.md §check-gate-budget — the gate count stays within what the consumer set
use crate::exit::Fault;
use crate::knobs::gate_sdk::count;
use crate::{registry, walk};

const NAME: &str = "check-gate-budget";
const KNOB: &str = "GATE_SDK_GATE_BUDGET";
const COUNTS: [&str; 2] = ["registered", "own"];

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(code) => code,
        Err(fault) => {
            let fault = fault.prefixed(NAME);
            eprintln!("{}", fault);
            fault.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §check-gate-budget — the caps in `COUNTS` order, `None` where a count has
// none; any other key or value is refused naming it
fn caps(pairs: &[(String, String)]) -> Result<[Option<usize>; 2], Fault> {
    let mut out = [None; 2];
    for (key, value) in pairs {
        let Some(i) = COUNTS.iter().position(|c| c == key) else {
            return Err(Fault::refused(format!("{}[{}] names no count — the counts are {}", KNOB, key, COUNTS.join(" and "))));
        };
        let cap = count(value).ok_or_else(|| Fault::refused(format!("{}[{}] must be a whole number (got '{}')", KNOB, key, value)))?;
        out[i] = Some(cap);
    }
    Ok(out)
}

struct Tally {
    counts: [usize; 2],
    unresolved: usize,
}

// spec: gate-sdk/SPEC.md §check-gate-budget — the names registered, those the first resolve dir (the
// gates dir) declares, and those no dir does
fn tally(registry_text: &str, resolve_dirs: &[String]) -> Tally {
    let mut names = registry::members(registry_text);
    names.sort();
    names.dedup();
    let at: Vec<Option<usize>> = names.iter().map(|n| registry::resolve_at(n, resolve_dirs).map(|(i, _)| i)).collect();
    let of = |want: Option<usize>| at.iter().filter(|a| **a == want).count();
    Tally { counts: [names.len(), of(Some(0))], unresolved: of(None) }
}

fn over(tally: &Tally, caps: &[Option<usize>; 2]) -> Vec<String> {
    (0..COUNTS.len())
        .filter_map(|i| {
            let cap = caps[i].filter(|cap| tally.counts[i] > *cap)?;
            Some(format!("over budget: {} {} of {}", COUNTS[i], tally.counts[i], cap))
        })
        .collect()
}

fn clean(tally: &Tally, caps: &[Option<usize>; 2]) -> String {
    let counts: Vec<String> = (0..COUNTS.len())
        .map(|i| match caps[i] {
            Some(cap) => format!("{} {} of {}", COUNTS[i], tally.counts[i], cap),
            None => format!("{} {}, no cap", COUNTS[i], tally.counts[i]),
        })
        .collect();
    format!("GATE-BUDGET: clean ({}; {} registered name(s) resolving nowhere)", counts.join("; "), tally.unresolved)
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    if let Some(a) = args.first() {
        return Err(Fault::usage(format!("unexpected argument {} — usage: {}", a, NAME)));
    }
    let pairs = walk::knob_map(KNOB).map_err(Fault::refused)?;
    if pairs.is_empty() {
        println!("GATE-BUDGET: clean (not applicable: {} is empty, so no cap is set and nothing was counted)", KNOB);
        return Ok(0);
    }
    let caps = caps(&pairs)?;
    let gates_dir = crate::knobs::gates_dir();
    let list = registry::list_path(&gates_dir);
    let text = crate::exit::read_configured(&list, "registry")?;
    let kit_roots = walk::kit_roots().map_err(Fault::refused)?;
    let tally = tally(&text, &registry::resolve_dirs(&gates_dir, &kit_roots));
    let findings = over(&tally, &caps);
    if findings.is_empty() {
        println!("{}", clean(&tally, &caps));
        return Ok(0);
    }
    for f in &findings {
        println!("{}", f);
    }
    println!(
        "  help: best first — remove a gate's cause and the gate with it; stop registering a gate another check already covers; or raise {} in the same commit. \
         lifecycle-kit's `gate-retirement` audit class is the review that finds the first two (gate-sdk/SPEC.md §check-gate-budget)",
        KNOB
    );
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(k, c)| (k.to_string(), c.to_string())).collect()
    }

    // spec: gate-sdk/SPEC.md §check-gate-budget — the dormant arm, which no fixture can hold
    #[test]
    fn with_no_cap_set_nothing_is_counted() {
        let env = crate::knobenv::lock();
        let empty = crate::scratch::temp(format!("checkwright-gate-budget-dormant.{}", std::process::id()));
        std::fs::write(&empty, "").expect("an empty knob file");
        env.set("GATE_SDK_KNOB_FILE", &empty.display().to_string());
        crate::knobs::reset(&env);
        let dormant = rule(&[]);
        env.remove("GATE_SDK_KNOB_FILE");
        crate::knobs::reset(&env);
        assert_eq!(dormant.expect("dormant"), 0);
    }

    // spec: gate-sdk/SPEC.md §Output contract — with a cap set, a registry that is absent or a directory
    // is refused
    #[test]
    fn a_registry_that_is_no_regular_file_is_refused() {
        let env = crate::knobenv::lock();
        let s = crate::scratch::temp(format!("checkwright-gate-budget-registry.{}", std::process::id()));
        std::fs::create_dir_all(s.join("isdir/gates.list")).expect("scratch");
        std::fs::create_dir_all(s.join("absent")).expect("scratch");
        let file = s.join("caps.knobs");
        env.set("GATE_SDK_KNOB_FILE", &file.display().to_string());
        std::fs::write(&file, "GATE_SDK_GATE_BUDGET[own] = 1\n").expect("knobs");
        let ends: Vec<Result<i32, Fault>> = ["absent", "isdir"]
            .iter()
            .map(|d| {
                env.set("GATE_SDK_GATES_DIR", &walk::child(&s, d).to_string_lossy());
                crate::knobs::reset(&env);
                rule(&[])
            })
            .collect();
        env.remove("GATE_SDK_GATES_DIR");
        env.remove("GATE_SDK_KNOB_FILE");
        crate::knobs::reset(&env);
        let _ = std::fs::remove_dir_all(&s);
        for end in ends {
            let refused = end.expect_err("no registry to count");
            assert_eq!(refused.status(), 2, "{}", refused);
            assert!(refused.to_string().contains("no registry at "), "{}", refused);
        }
    }

    #[test]
    fn a_key_or_value_outside_the_grammar_is_refused_by_name() {
        for (key, value, why) in [
            ("kit", "3", "GATE_SDK_GATE_BUDGET[kit] names no count"),
            ("Own", "3", "GATE_SDK_GATE_BUDGET[Own] names no count"),
            ("own", "", "GATE_SDK_GATE_BUDGET[own] must be a whole number (got '')"),
            ("own", "-1", "(got '-1')"),
            ("registered", "1.5", "GATE_SDK_GATE_BUDGET[registered] must be a whole number (got '1.5')"),
            ("registered", "off", "(got 'off')"),
        ] {
            let refused = caps(&pairs(&[("registered", "9"), (key, value)])).expect_err(why);
            assert_eq!(refused.status(), 2);
            assert!(refused.to_string().contains(why), "{} -> {}", why, refused);
        }
    }

    // spec: gate-sdk/SPEC.md §check-gate-budget — one cap alone judges its own count, `0` is a cap, and
    // a name resolving nowhere is registered and never own
    #[test]
    fn each_cap_judges_its_own_count_and_an_unresolved_name_is_registered_alone() {
        let s = crate::scratch::temp(format!("checkwright-gate-budget-tally.{}", std::process::id()));
        let dirs: Vec<String> = ["gates", "kit"].iter().map(|d| format!("{}/{}", s.display(), d)).collect();
        for d in &dirs {
            std::fs::create_dir_all(d).expect("scratch");
        }
        for (d, f) in [(0, "check-own.gate"), (0, "check-shadow.sh"), (1, "check-shadow.gate"), (1, "check-kit.gate")] {
            std::fs::write(format!("{}/{}", dirs[d], f), "# graph:\n").expect("a declaration");
        }
        let t = tally("# a comment\ncheck-own\ncheck-shadow\n\ncheck-kit\ncheck-none\n# unregistered: check-x — why\n", &dirs);
        assert_eq!((t.counts, t.unresolved), ([4, 2], 1));
        let judged = |c: &[(&str, &str)]| over(&t, &caps(&pairs(c)).expect("caps"));
        assert_eq!(judged(&[("own", "1")]), ["over budget: own 2 of 1"]);
        assert_eq!(judged(&[("registered", "3")]), ["over budget: registered 4 of 3"]);
        assert_eq!(judged(&[("own", "0"), ("registered", "0")]), ["over budget: registered 4 of 0", "over budget: own 2 of 0"]);
        assert_eq!(judged(&[("own", "2"), ("registered", "4")]), Vec::<String>::new());
        assert_eq!(
            clean(&t, &caps(&pairs(&[("own", "2")])).expect("caps")),
            "GATE-BUDGET: clean (registered 4, no cap; own 2 of 2; 1 registered name(s) resolving nowhere)"
        );
        assert_eq!(tally("", &dirs).counts, [0, 0]);
        assert!(over(&tally("", &dirs), &[Some(0), Some(0)]).is_empty(), "nothing registered is within a cap of 0");
    }
}
