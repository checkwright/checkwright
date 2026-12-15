// spec: drift-kit/SPEC.md §Bundled KPIs — kpi-deprecated-surface: live deprecation-marker lines over the comment surface canon-kit's check-deprecation-task scans
use super::{na, read, Ctx};
use crate::spec;

const LABEL: &str = "deprecated surface";
const MARKERS: &str = "CANON_KIT_DEPRECATION_MARKERS";

// spec: drift-kit/SPEC.md §Bundled KPIs — a marker line is one the joined alternation matches, the
// pattern check-deprecation-task compiles from the same roster
pub fn marker_lines(texts: &[String], markers: &[String]) -> Result<usize, String> {
    let re = spec::compile_pattern(&markers.join("|"), MARKERS)?;
    Ok(texts
        .iter()
        .map(|t| t.lines().filter(|l| re.find(l).is_some()).count())
        .sum())
}

// spec: drift-kit/SPEC.md §Bundled KPIs — the surface is the one the deprecation gate selects, its own knob first
fn surface_lines(root: &str, markers: &[String]) -> Result<usize, String> {
    let surface = spec::comment_surface(root, false, spec::DEPRECATION_SURFACE)?;
    let texts: Vec<String> = surface.iter().filter_map(|f| read(f)).collect();
    marker_lines(&texts, markers)
}

pub fn run(_ctx: &Ctx, trend: bool) -> Option<String> {
    let markers = crate::walk::knob_array(MARKERS).ok()?;
    if markers.is_empty() {
        return na("lead", LABEL, "no CANON_KIT_DEPRECATION_MARKERS roster", trend);
    }
    let count = surface_lines(".", &markers).ok()?;
    if trend {
        return Some(if count > 0 {
            format!("deprecated-surface {}\n", count)
        } else {
            String::new()
        });
    }
    Some(format!(
        "lead\t{}\t{} live marker(s) — decommission or re-justify at the next major\n",
        LABEL, count
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: drift-kit/SPEC.md §Bundled KPIs — the count is lines, so two markers on one line are one
    // and a line no marker matches is none
    #[test]
    fn a_line_counts_once_however_many_markers_it_carries() {
        let texts = vec![
            "# DEPRECATED: a\nplain\n# LEGACY and DEPRECATED\n".to_string(),
            "# LEGACY: b\n".to_string(),
        ];
        let markers = vec!["DEPRECATED".to_string(), "LEGACY".to_string()];
        assert_eq!(marker_lines(&texts, &markers), Ok(3));
        assert_eq!(marker_lines(&[], &markers), Ok(0));
    }

    // spec: drift-kit/SPEC.md §Bundled KPIs — a set deprecation selector is the surface the trend counts,
    // in place of the shared one
    #[test]
    fn the_trend_counts_over_the_deprecation_gates_own_selection() {
        let knobs = crate::knobenv::lock();
        let d = std::env::temp_dir().join(format!("checkwright-kpi-deprecated.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (gates, tree) = (d.join("gates"), d.join("tree"));
        std::fs::create_dir_all(&gates).expect("scratch");
        std::fs::create_dir_all(&tree).expect("scratch");
        std::fs::write(tree.join("a.rs"), "// DEPRECATED: a\n").expect("write");
        std::fs::write(tree.join("b.py"), "# DEPRECATED: b\n# DEPRECATED: c\n").expect("write");
        knobs.set("GATE_SDK_GATES_DIR", &gates.display().to_string());
        for k in ["CANON_KIT_KNOB_FILE", "CANON_KIT_LOCAL_KNOB_FILE", "CANON_KIT_COMMENT_ACTIONS", spec::COMMENT_SURFACE, spec::DEPRECATION_SURFACE] {
            knobs.remove(k);
        }
        let markers = vec!["DEPRECATED".to_string()];
        let root = tree.display().to_string();
        std::fs::write(gates.join("canon-config.knobs"), "CANON_KIT_COMMENT_SURFACE[] = *.rs\n").expect("write");
        crate::knobs::reset(&knobs);
        assert_eq!(surface_lines(&root, &markers), Ok(1), "an unset selector did not take the shared selection");
        std::fs::write(
            gates.join("canon-config.knobs"),
            "CANON_KIT_COMMENT_SURFACE[] = *.rs\nCANON_KIT_DEPRECATION_SURFACE[] = *.py\n",
        )
        .expect("write");
        crate::knobs::reset(&knobs);
        assert_eq!(surface_lines(&root, &markers), Ok(2), "the trend did not count over the gate's own selection");
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
    }
}
