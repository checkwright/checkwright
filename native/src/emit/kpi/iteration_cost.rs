// spec: drift-kit/SPEC.md §Bundled KPIs — kpi-iteration-cost: the fixed cost's share of a closed
// iteration's spend, over §The iteration-cost arm's own windows and its own split
use super::{na, Ctx};
use crate::emit::{iteration_cost, queue_flow};

const LABEL: &str = "iteration cost";

fn listed(ctx: &Ctx, windows: &[queue_flow::Window], open: &queue_flow::Open, log: &[iteration_cost::LogRow]) -> Vec<(String, f64)> {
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
    let shares = listed(ctx, &windows, &open, &log);
    if shares.is_empty() {
        return degrade("no closed iteration priced");
    }
    let mean = shares.iter().map(|(_, s)| s).sum::<f64>() / shares.len() as f64;
    if trend {
        return Some(format!("fix {:.1}%\n", mean));
    }
    Some(format!("lead\t{}\t{:.1}% fixed (mean of {} closes)\n", LABEL, mean, shares.len()))
}

// spec: drift-kit/SPEC.md §Bundled KPIs — an iteration the arm cannot price is no event
pub fn review(ctx: &Ctx) -> Option<String> {
    let log = iteration_cost::log(&ctx.stage_economics_log)?;
    let (windows, open) = queue_flow::readable(&ctx.queue())?;
    Some(listed(ctx, &windows, &open, &log).iter().map(|(l, s)| format!("{}\t{:.1}\n", l, s)).collect())
}
