// spec: drift-kit/SPEC.md §Bundled KPIs — kpi-always-loaded: standing per-session surface via
// context-kit, read as figures from an in-crate call rather than parsed off a spawn's stdout, and
// measured from the report's own iteration start so the row and the header name one start.
use super::{na, sibling_tool, Ctx};
use crate::emit::{always_loaded, queue_flow};

const LABEL: &str = "always-loaded";

// spec: drift-kit/SPEC.md §Bundled KPIs — the presence witness is the kit's config template, never
// the surface the measurement reads: a knob file is no port candidate, so no later cut can delete
// it out from under this row.
const WITNESS: &str = "templates/context-config.knobs";

// spec: drift-kit/SPEC.md §The statistics view — the always-loaded line takes this same witness
pub(crate) fn present(kit_roots: &[String]) -> bool {
    sibling_tool(kit_roots, WITNESS).is_some()
}

// spec: drift-kit/SPEC.md §Bundled KPIs — the surface count in the baseline row each closed
// iteration left, read at the next one's start; an iteration that left no row is no event
pub fn review(ctx: &Ctx) -> Option<String> {
    if !present(&ctx.kit_roots) {
        return None;
    }
    let mut h = queue_flow::history(&ctx.state_file, None).ok()?.ok()?;
    let closes: Vec<(String, String)> = h.starts.windows(2).map(|w| (w[0].label.clone(), w[1].head.clone())).collect();
    let mut out = String::new();
    for (label, head) in closes {
        if let Some(n) = h.at(&head, &ctx.baseline_file).ok()?.as_deref().and_then(always_loaded::baseline_surface) {
            out.push_str(&format!("{}\t{}\n", label, n));
        }
    }
    Some(out)
}

pub fn run(ctx: &Ctx, trend: bool) -> Option<String> {
    if !present(&ctx.kit_roots) {
        return na("lead", LABEL, "context-kit absent", trend);
    }
    let m = match always_loaded::measure(&ctx.iteration_start) {
        Ok(m) => m,
        Err(_) => return na("lead", LABEL, "meter failed", trend),
    };
    if trend {
        let mark = if m.stale() { " stale" } else { "" };
        return Some(match m.base_total {
            Some(base) => format!(
                "loaded {}cp {:+}{}\n",
                m.total,
                m.total as i64 - base as i64,
                mark
            ),
            None => format!("loaded {}cp{}\n", m.total, mark),
        });
    }
    Some(format!(
        "lead\t{}\t{}\n",
        LABEL,
        always_loaded::line(&m)
    ))
}
