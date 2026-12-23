// spec: drift-kit/SPEC.md §Bundled KPIs — kpi-iteration-cost: the fixed cost's share of a closed
// iteration's spend, over §The iteration-cost arm's own windows and its own split
use super::{na, Ctx};
use crate::emit::{iteration_cost, queue_flow};

const LABEL: &str = "iteration cost";

fn listed(ctx: &Ctx, windows: &[queue_flow::Window], open: &queue_flow::Open, log: &[iteration_cost::LogRow]) -> Vec<Option<f64>> {
    let stages: Vec<&str> = ctx.unit_stages.split_whitespace().collect();
    iteration_cost::shares(windows, Some(open), log, &stages, &ctx.fanout_suffix)
}

pub fn run(ctx: &Ctx, trend: bool) -> Option<String> {
    let degrade = |reason: &str| na("lead", LABEL, reason.lines().next().unwrap_or(""), trend);
    let log = match iteration_cost::log(&ctx.stage_economics_log) {
        Some(l) => l,
        None => return degrade("no stage-economics log"),
    };
    let (windows, open) = match queue_flow::scan_in(&ctx.queue(), Some(queue_flow::DEFAULT_WINDOWS)) {
        Ok(Ok(w)) => w,
        Ok(Err(reason)) => return degrade(&reason),
        Err(f) => return degrade(&f.message),
    };
    let shares: Vec<f64> = listed(ctx, &windows, &open, &log).into_iter().flatten().collect();
    if shares.is_empty() {
        return degrade("no closed iteration priced");
    }
    let mean = shares.iter().sum::<f64>() / shares.len() as f64;
    if trend {
        return Some(format!("fix {:.1}%\n", mean));
    }
    Some(format!("lead\t{}\t{:.1}% fixed (mean of {} closes)\n", LABEL, mean, shares.len()))
}

// spec: drift-kit/SPEC.md §Bundled KPIs — an iteration the arm cannot price is no event
pub fn review(ctx: &Ctx) -> Option<String> {
    let log = iteration_cost::log(&ctx.stage_economics_log)?;
    let (names, windows, open) = queue_flow::readable(&ctx.queue())?;
    let priced = names.iter().zip(listed(ctx, &windows, &open, &log));
    Some(priced.filter_map(|(n, s)| s.map(|s| format!("{}\t{:.1}\n", n, s))).collect())
}

// spec: drift-kit/SPEC.md §Bundled KPIs — the closed iterations an `n/a` cost alone keeps from being
// events, which the review names
pub fn unpriced(ctx: &Ctx) -> Option<Vec<String>> {
    let log = iteration_cost::log(&ctx.stage_economics_log)?;
    let (names, windows, open) = queue_flow::readable(&ctx.queue())?;
    let stages: Vec<&str> = ctx.unit_stages.split_whitespace().collect();
    let na = iteration_cost::unpriced(&windows, Some(&open), &log, &stages, &ctx.fanout_suffix);
    Some(names.into_iter().zip(na).filter_map(|(n, na)| na.then_some(n)).collect())
}
