//! Std-only resource-constrained scheduler (`xtask plan schedule`), optimizer rules, exhaustive
//! small-graph enumerator, scenario reporting, and G-PORT-102 two-directional gate validators
//! (BD-601.04, .05, .08–.13; §54.16; ADR-116).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::json::format_json_string as jstr;
use crate::plan::capacity::{
    BuildPathState, CapacityRegistry, OperationKind, PreemptionRule, RunnerSlotReconciliation,
    ScenarioInputs, ScenarioKind, build_scenario_inputs, classify_spec_edges,
    reconcile_runner_slots,
};
use crate::plan::grants::GrantReport;
use crate::plan::spec::{EdgeKind, PlanSpec};
use crate::plan::status::TestDisposition;

/// Maximum operation count permitted for the exhaustive exact enumerator (BD-601.04 R7 default).
pub const EXACT_ENUMERATOR_CAP: usize = 10;

/// Solver strategy label recorded on every [`ScheduleSolution`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverMode {
    Exact,
    Heuristic,
}

impl SolverMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Heuristic => "heuristic",
        }
    }
}

/// Schedule optimization policy (§54.16 "Capacity tests and reporting").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedulePolicy {
    /// Minimize makespan (and time to decisive information); non-critical ops may shift later
    /// when doing so improves the objective (e.g., A/B fixture `d` moving from 0 to 4).
    Default,
    /// Enforce per-operation start-time monotonicity (`start_new(op) <= start_old(op)`) relative
    /// to `prior_incumbent`.
    StableStartTimes,
}

/// Operation node scheduled by the core RCPSP solver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchedOp {
    pub id: String,
    pub bead_id: String,
    pub phase: String,
    pub kind: OperationKind,
    pub duration: u32,
    pub release_time: u32,
    pub demand: BTreeMap<String, u32>,
    pub preemption: PreemptionRule,
    pub info_value: u32,
    /// Predecessor operation IDs (ONLY `science`, `policy`, and intra-bead sequential order —
    /// NEVER `resource` edges!).
    pub preds: Vec<String>,
}

/// Scheduled intervals for a single operation (1 interval if non-preemptive; >=1 if preempted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledOp {
    pub id: String,
    pub bead_id: String,
    pub phase: String,
    pub start: u32,
    pub finish: u32,
    pub intervals: Vec<(u32, u32)>,
}

/// Concrete schedule solution produced by [`solve_schedule`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleSolution {
    pub solver_mode: SolverMode,
    pub makespan: u32,
    pub time_to_decisive_info: u32,
    pub min_usable_completion: u32,
    pub ops: BTreeMap<String, ScheduledOp>,
    pub critical_path: Vec<String>,
}

/// Options for [`solve_schedule`].
#[derive(Debug, Clone, Default)]
pub struct SolveOpts<'a> {
    pub require_exact: bool,
    pub policy: Option<SchedulePolicy>,
    pub prior_incumbent: Option<&'a ScheduleSolution>,
}

/// Verify that `sol` satisfies all precedence edges, release times, duration sums, preemption
/// continuity, and per-tick cumulative resource slot limits (used for incumbent preservation &
/// CGR-06 self-verification).
///
/// # Errors
/// Returns a descriptive feasibility violation on any broken constraint.
pub fn verify_schedule_feasible(
    ops: &[SchedOp],
    slots: &BTreeMap<String, u32>,
    sol: &ScheduleSolution,
) -> Result<(), String> {
    let op_map: BTreeMap<&str, &SchedOp> = ops.iter().map(|o| (o.id.as_str(), o)).collect();
    if sol.ops.len() != ops.len() {
        return Err(format!(
            "schedule contains {} ops, expected {}",
            sol.ops.len(),
            ops.len()
        ));
    }

    let mut usage: BTreeMap<(u32, &str), u32> = BTreeMap::new();
    let mut calc_makespan = 0u32;

    for op in ops {
        let Some(sc) = sol.ops.get(&op.id) else {
            return Err(format!("missing scheduled operation `{}`", op.id));
        };
        if sc.intervals.is_empty() {
            return Err(format!("operation `{}` has empty intervals", op.id));
        }
        if op.preemption == PreemptionRule::NonPreemptive && sc.intervals.len() != 1 {
            return Err(format!(
                "non-preemptive operation `{}` was split into {} segments",
                op.id,
                sc.intervals.len()
            ));
        }
        let mut total_dur = 0u32;
        let mut prev_end = 0u32;
        for (idx, &(s, e)) in sc.intervals.iter().enumerate() {
            if e <= s {
                return Err(format!(
                    "operation `{}` has invalid interval ({s}, {e})",
                    op.id
                ));
            }
            if idx > 0 && s < prev_end {
                return Err(format!("operation `{}` has overlapping intervals", op.id));
            }
            total_dur = total_dur.saturating_add(e - s);
            prev_end = e;
            for t in s..e {
                for (res, &req) in &op.demand {
                    let cap = slots.get(res).copied().unwrap_or(0);
                    let entry = usage.entry((t, res.as_str())).or_insert(0);
                    *entry = entry.saturating_add(req);
                    if *entry > cap {
                        return Err(format!(
                            "resource `{res}` over-subscribed at tick {t}: used {} > capacity {cap}",
                            *entry
                        ));
                    }
                }
            }
        }
        if total_dur != op.duration {
            return Err(format!(
                "operation `{}` scheduled duration {total_dur} != declared {}",
                op.id, op.duration
            ));
        }
        let first_start = sc.intervals.first().unwrap().0;
        let last_finish = sc.intervals.last().unwrap().1;
        if sc.start != first_start || sc.finish != last_finish {
            return Err(format!(
                "operation `{}` start/finish mismatch with intervals",
                op.id
            ));
        }
        if sc.start < op.release_time {
            return Err(format!(
                "operation `{}` starts at {} before release_time {}",
                op.id, sc.start, op.release_time
            ));
        }
        for p in &op.preds {
            let Some(ps) = sol.ops.get(p) else {
                return Err(format!("unknown predecessor `{p}` of `{}`", op.id));
            };
            if sc.start < ps.finish {
                return Err(format!(
                    "precedence violated: `{}` starts at {} before predecessor `{p}` finishes at {}",
                    op.id, sc.start, ps.finish
                ));
            }
            let _ = op_map.get(p.as_str());
        }
        calc_makespan = calc_makespan.max(sc.finish);
    }

    if sol.makespan != calc_makespan {
        return Err(format!(
            "reported makespan {} != computed {calc_makespan}",
            sol.makespan
        ));
    }
    Ok(())
}

/// Validate that a new schedule does not worsen a feasible prior incumbent (BD-601.04).
///
/// # Errors
/// Fails if `candidate.makespan > prior.makespan`.
pub fn validate_incumbent_not_worsened(
    prior: &ScheduleSolution,
    candidate: &ScheduleSolution,
) -> Result<(), String> {
    if candidate.makespan > prior.makespan {
        return Err(format!(
            "optimizer violated incumbent preservation: candidate makespan {} > prior feasible {}",
            candidate.makespan, prior.makespan
        ));
    }
    Ok(())
}

/// Solve a resource-constrained operation graph using:
/// - exact exhaustive branch-and-bound when `ops.len() <= EXACT_ENUMERATOR_CAP` (refusing
///   `require_exact` above `EXACT_ENUMERATOR_CAP`), and
/// - serial priority list-scheduling heuristic with incumbent retention above `EXACT_ENUMERATOR_CAP`.
///
/// # Errors
/// Fails on cyclic precedence, unknown predecessor, unsatisfiable resource demand (demand > slots),
/// or `require_exact` requested above `EXACT_ENUMERATOR_CAP`.
pub fn solve_schedule(
    ops: &[SchedOp],
    slots: &BTreeMap<String, u32>,
    opts: &SolveOpts<'_>,
) -> Result<ScheduleSolution, String> {
    let policy = opts.policy.unwrap_or(SchedulePolicy::Default);
    if opts.require_exact && ops.len() > EXACT_ENUMERATOR_CAP {
        return Err(format!(
            "exact enumerator refused: {} operations exceed EXACT_ENUMERATOR_CAP={EXACT_ENUMERATOR_CAP}; rerun without `--exact` for heuristic mode",
            ops.len()
        ));
    }

    // Validate unique IDs, non-zero durations, predecessors, acyclicity, and demand <= slots.
    let mut id_to_idx: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, op) in ops.iter().enumerate() {
        if op.id.trim().is_empty() {
            return Err("operation `id` must be non-empty".to_owned());
        }
        if id_to_idx.insert(op.id.as_str(), i).is_some() {
            return Err(format!("duplicate operation id `{}`", op.id));
        }
        if op.duration == 0 {
            return Err(format!("operation `{}` duration must be >= 1", op.id));
        }
    }
    for op in ops {
        for (res, &req) in &op.demand {
            let cap = slots.get(res).copied().unwrap_or(0);
            if req > cap {
                return Err(format!(
                    "operation `{}` requires {req} slot(s) of `{res}`, but only {cap} slot(s) exist",
                    op.id
                ));
            }
        }
        for p in &op.preds {
            if !id_to_idx.contains_key(p.as_str()) {
                return Err(format!(
                    "operation `{}` references unknown predecessor `{p}`",
                    op.id
                ));
            }
        }
    }
    check_acyclic(ops, &id_to_idx)?;

    if ops.is_empty() {
        return Ok(ScheduleSolution {
            solver_mode: if ops.len() <= EXACT_ENUMERATOR_CAP {
                SolverMode::Exact
            } else {
                SolverMode::Heuristic
            },
            makespan: 0,
            time_to_decisive_info: 0,
            min_usable_completion: 0,
            ops: BTreeMap::new(),
            critical_path: Vec::new(),
        });
    }

    // Check whether a prior incumbent is still feasible under the current slots/ops.
    let feasible_prior = opts
        .prior_incumbent
        .filter(|inc| verify_schedule_feasible(ops, slots, inc).is_ok());

    let max_starts: Option<BTreeMap<String, u32>> = match (policy, feasible_prior) {
        (SchedulePolicy::StableStartTimes, Some(inc)) => {
            Some(inc.ops.iter().map(|(k, v)| (k.clone(), v.start)).collect())
        }
        _ => None,
    };

    let mode = if ops.len() <= EXACT_ENUMERATOR_CAP {
        SolverMode::Exact
    } else {
        SolverMode::Heuristic
    };
    let mut best = if ops.len() <= EXACT_ENUMERATOR_CAP {
        match solve_exact(ops, &id_to_idx, slots, max_starts.as_ref(), feasible_prior) {
            Ok(sol) => sol,
            Err(e) => {
                if let Some(inc) = feasible_prior {
                    let mut retained = inc.clone();
                    retained.solver_mode = mode;
                    retained
                } else {
                    return Err(e);
                }
            }
        }
    } else {
        match solve_heuristic(ops, &id_to_idx, slots, max_starts.as_ref()) {
            Ok(sol) => sol,
            Err(e) => {
                if let Some(inc) = feasible_prior {
                    let mut retained = inc.clone();
                    retained.solver_mode = mode;
                    retained
                } else {
                    return Err(e);
                }
            }
        }
    };

    // Incumbent preservation: if a feasible prior incumbent has strictly better objective, retain it.
    if let Some(inc) = feasible_prior
        && (best.makespan > inc.makespan
            || (best.makespan == inc.makespan
                && best.time_to_decisive_info > inc.time_to_decisive_info))
    {
        best = inc.clone();
        best.solver_mode = mode;
    }

    verify_schedule_feasible(ops, slots, &best)?;
    Ok(best)
}

fn check_acyclic(ops: &[SchedOp], id_to_idx: &BTreeMap<&str, usize>) -> Result<(), String> {
    let n = ops.len();
    let mut indeg = vec![0usize; n];
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, op) in ops.iter().enumerate() {
        for p in &op.preds {
            let pi = id_to_idx[p.as_str()];
            succs[pi].push(i);
            indeg[i] += 1;
        }
    }
    let mut ready: BTreeSet<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut visited = 0usize;
    while let Some(u) = ready.pop_first() {
        visited += 1;
        for &v in &succs[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                ready.insert(v);
            }
        }
    }
    if visited != n {
        return Err("precedence graph contains a cycle".to_owned());
    }
    Ok(())
}

type UsageMap = BTreeMap<String, BTreeMap<u32, u32>>;

fn usage_at(usage: &UsageMap, res: &str, tick: u32) -> u32 {
    usage
        .get(res)
        .and_then(|ticks| ticks.get(&tick))
        .copied()
        .unwrap_or(0)
}

fn add_usage(usage: &mut UsageMap, res: &str, tick: u32, req: u32) {
    if let Some(ticks) = usage.get_mut(res) {
        let entry = ticks.entry(tick).or_insert(0);
        *entry = entry.saturating_add(req);
    } else {
        let mut ticks = BTreeMap::new();
        ticks.insert(tick, req);
        usage.insert(res.to_owned(), ticks);
    }
}

/// Schedule one operation greedily at the earliest feasible time >= `earliest` under `usage`.
fn place_operation(
    op: &SchedOp,
    earliest: u32,
    slots: &BTreeMap<String, u32>,
    usage: &mut UsageMap,
) -> ScheduledOp {
    if op.demand.is_empty() {
        let start = earliest;
        let finish = earliest.saturating_add(op.duration);
        return ScheduledOp {
            id: op.id.clone(),
            bead_id: op.bead_id.clone(),
            phase: op.phase.clone(),
            start,
            finish,
            intervals: vec![(start, finish)],
        };
    }

    match op.preemption {
        PreemptionRule::NonPreemptive => {
            let mut t = earliest;
            loop {
                let mut conflict_tick = None;
                for dt in 0..op.duration {
                    let tick = t.saturating_add(dt);
                    for (res, &req) in &op.demand {
                        let used = usage_at(usage, res, tick);
                        let cap = slots.get(res).copied().unwrap_or(0);
                        if used.saturating_add(req) > cap {
                            conflict_tick = Some(tick);
                            break;
                        }
                    }
                    if conflict_tick.is_some() {
                        break;
                    }
                }
                if let Some(fail_tick) = conflict_tick {
                    // No contiguous window `[t', t' + duration)` with `t <= t' <= fail_tick` can
                    // avoid `fail_tick`, so jumping directly past `fail_tick` is exact.
                    t = fail_tick.saturating_add(1);
                    continue;
                }
                for dt in 0..op.duration {
                    let tick = t.saturating_add(dt);
                    for (res, &req) in &op.demand {
                        add_usage(usage, res, tick, req);
                    }
                }
                let finish = t.saturating_add(op.duration);
                return ScheduledOp {
                    id: op.id.clone(),
                    bead_id: op.bead_id.clone(),
                    phase: op.phase.clone(),
                    start: t,
                    finish,
                    intervals: vec![(t, finish)],
                };
            }
        }
        PreemptionRule::PreemptiveResume => {
            let mut rem = op.duration;
            let mut t = earliest;
            let mut intervals: Vec<(u32, u32)> = Vec::new();
            while rem > 0 {
                let fits = op.demand.iter().all(|(res, &req)| {
                    let used = usage_at(usage, res, t);
                    let cap = slots.get(res).copied().unwrap_or(0);
                    used.saturating_add(req) <= cap
                });
                if fits {
                    for (res, &req) in &op.demand {
                        add_usage(usage, res, t, req);
                    }
                    if let Some(last) = intervals.last_mut()
                        && last.1 == t
                    {
                        last.1 = t.saturating_add(1);
                    } else {
                        intervals.push((t, t.saturating_add(1)));
                    }
                    rem -= 1;
                }
                t = t.saturating_add(1);
            }
            let start = intervals.first().unwrap().0;
            let finish = intervals.last().unwrap().1;
            ScheduledOp {
                id: op.id.clone(),
                bead_id: op.bead_id.clone(),
                phase: op.phase.clone(),
                start,
                finish,
                intervals,
            }
        }
    }
}

fn evaluate_order(
    ops: &[SchedOp],
    order: &[usize],
    slots: &BTreeMap<String, u32>,
    solver_mode: SolverMode,
    max_starts: Option<&BTreeMap<String, u32>>,
) -> Option<ScheduleSolution> {
    let mut usage: UsageMap = BTreeMap::new();
    let mut scheduled: BTreeMap<String, ScheduledOp> = BTreeMap::new();
    let mut makespan = 0u32;

    for &idx in order {
        let op = &ops[idx];
        let mut earliest = op.release_time;
        for p in &op.preds {
            earliest = earliest.max(scheduled[p].finish);
        }
        let sc = place_operation(op, earliest, slots, &mut usage);
        if let Some(ms) = max_starts
            && let Some(&bound) = ms.get(&op.id)
            && sc.start > bound
        {
            return None;
        }
        makespan = makespan.max(sc.finish);
        scheduled.insert(op.id.clone(), sc);
    }

    let (time_to_decisive_info, min_usable_completion, critical_path) =
        compute_metrics(ops, &scheduled, makespan);
    Some(ScheduleSolution {
        solver_mode,
        makespan,
        time_to_decisive_info,
        min_usable_completion,
        ops: scheduled,
        critical_path,
    })
}

fn compute_metrics(
    ops: &[SchedOp],
    scheduled: &BTreeMap<String, ScheduledOp>,
    makespan: u32,
) -> (u32, u32, Vec<String>) {
    // Time to decisive information: earliest finish of the highest-`info_value` operation.
    let max_info = ops.iter().map(|o| o.info_value).max().unwrap_or(0);
    let time_to_decisive_info = ops
        .iter()
        .filter(|o| o.info_value == max_info)
        .map(|o| scheduled[&o.id].finish)
        .min()
        .unwrap_or(makespan);

    // Minimum usable completion: finish of the earliest-finishing phase (or overall makespan).
    let mut phase_finish: BTreeMap<&str, u32> = BTreeMap::new();
    for sc in scheduled.values() {
        phase_finish
            .entry(sc.phase.as_str())
            .and_modify(|f| *f = (*f).max(sc.finish))
            .or_insert(sc.finish);
    }
    let min_usable_completion = phase_finish.values().copied().min().unwrap_or(makespan);

    // Reconstruct a critical path ending at an operation finishing at `makespan`.
    let op_map: BTreeMap<&str, &SchedOp> = ops.iter().map(|o| (o.id.as_str(), o)).collect();
    let mut critical_path = Vec::new();
    let mut curr = scheduled
        .values()
        .filter(|s| s.finish == makespan)
        .map(|s| s.id.as_str())
        .min();
    let mut visited = BTreeSet::new();
    while let Some(cid) = curr {
        if !visited.insert(cid) {
            break;
        }
        critical_path.push(cid.to_owned());
        let sc = &scheduled[cid];
        let op = op_map[cid];
        // Prefer a tight precedence predecessor, else a resource-tight predecessor finishing at sc.start.
        let prec_pred = op
            .preds
            .iter()
            .filter(|p| scheduled[*p].finish == sc.start)
            .map(String::as_str)
            .min();
        if prec_pred.is_some() {
            curr = prec_pred;
        } else {
            // Resource blocker finishing at `sc.start` sharing a demanded resource.
            let res_pred = ops
                .iter()
                .filter(|other| {
                    other.id != cid
                        && scheduled[&other.id].finish == sc.start
                        && other.demand.keys().any(|r| op.demand.contains_key(r))
                })
                .map(|o| o.id.as_str())
                .min();
            curr = res_pred;
        }
    }
    critical_path.reverse();
    (time_to_decisive_info, min_usable_completion, critical_path)
}

fn solve_exact(
    ops: &[SchedOp],
    id_to_idx: &BTreeMap<&str, usize>,
    slots: &BTreeMap<String, u32>,
    max_starts: Option<&BTreeMap<String, u32>>,
    feasible_prior: Option<&ScheduleSolution>,
) -> Result<ScheduleSolution, String> {
    let n = ops.len();
    let mut indeg = vec![0usize; n];
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut pred_indices: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, op) in ops.iter().enumerate() {
        for p in &op.preds {
            let pi = id_to_idx[p.as_str()];
            succs[pi].push(i);
            pred_indices[i].push(pi);
            indeg[i] += 1;
        }
    }

    // Seed incumbent from heuristic or feasible prior for tighter branch-and-bound pruning.
    let mut best: Option<ScheduleSolution> =
        solve_heuristic_opt(ops, id_to_idx, slots, max_starts, SolverMode::Exact);
    if let Some(prior) = feasible_prior {
        let take_prior = best.as_ref().is_none_or(|b| {
            prior.makespan < b.makespan
                || (prior.makespan == b.makespan
                    && prior.time_to_decisive_info < b.time_to_decisive_info)
        });
        if take_prior {
            let mut seeded = prior.clone();
            seeded.solver_mode = SolverMode::Exact;
            best = Some(seeded);
        }
    }

    let mut chosen = Vec::with_capacity(n);
    let mut used = vec![false; n];
    let mut usage: UsageMap = BTreeMap::new();
    let mut finishes = vec![0u32; n];
    let mut scheduled: Vec<Option<ScheduledOp>> = vec![None; n];

    #[allow(clippy::too_many_arguments)]
    fn dfs(
        ops: &[SchedOp],
        succs: &[Vec<usize>],
        pred_indices: &[Vec<usize>],
        indeg: &mut [usize],
        used: &mut [bool],
        chosen: &mut Vec<usize>,
        usage: &mut UsageMap,
        finishes: &mut [u32],
        scheduled: &mut [Option<ScheduledOp>],
        slots: &BTreeMap<String, u32>,
        max_starts: Option<&BTreeMap<String, u32>>,
        cur_makespan: u32,
        best: &mut Option<ScheduleSolution>,
    ) {
        if let Some(b) = best.as_ref()
            && cur_makespan > b.makespan
        {
            return;
        }
        let n = ops.len();
        if chosen.len() == n {
            let mut map = BTreeMap::new();
            for (i, sc) in scheduled.iter().enumerate() {
                if let Some(s) = sc {
                    map.insert(ops[i].id.clone(), s.clone());
                }
            }
            let (ttdi, muc, cp) = compute_metrics(ops, &map, cur_makespan);
            let cand = ScheduleSolution {
                solver_mode: SolverMode::Exact,
                makespan: cur_makespan,
                time_to_decisive_info: ttdi,
                min_usable_completion: muc,
                ops: map,
                critical_path: cp,
            };
            let better = best.as_ref().is_none_or(|b| {
                cand.makespan < b.makespan
                    || (cand.makespan == b.makespan
                        && cand.time_to_decisive_info < b.time_to_decisive_info)
            });
            if better {
                *best = Some(cand);
            }
            return;
        }

        // Enumerate every ready operation (sorted by high info_value then id for fast pruning).
        let mut ready: Vec<usize> = (0..n).filter(|&i| !used[i] && indeg[i] == 0).collect();
        ready.sort_by(|&a, &b| {
            ops[b]
                .info_value
                .cmp(&ops[a].info_value)
                .then_with(|| ops[a].id.cmp(&ops[b].id))
        });

        for idx in ready {
            let op = &ops[idx];
            let mut earliest = op.release_time;
            for &pi in &pred_indices[idx] {
                earliest = earliest.max(finishes[pi]);
            }
            let mut snapshot = Vec::new();
            let sc = place_operation_undoable(op, earliest, slots, usage, &mut snapshot);
            if max_starts
                .and_then(|ms| ms.get(&op.id))
                .is_some_and(|&bound| sc.start > bound)
            {
                undo_usage(usage, &snapshot);
                continue;
            }
            let next_mk = cur_makespan.max(sc.finish);
            if best.as_ref().is_some_and(|b| next_mk > b.makespan) {
                undo_usage(usage, &snapshot);
                continue;
            }

            used[idx] = true;
            finishes[idx] = sc.finish;
            scheduled[idx] = Some(sc);
            chosen.push(idx);
            for &v in &succs[idx] {
                indeg[v] -= 1;
            }

            dfs(
                ops,
                succs,
                pred_indices,
                indeg,
                used,
                chosen,
                usage,
                finishes,
                scheduled,
                slots,
                max_starts,
                next_mk,
                best,
            );

            for &v in &succs[idx] {
                indeg[v] += 1;
            }
            chosen.pop();
            scheduled[idx] = None;
            finishes[idx] = 0;
            used[idx] = false;
            undo_usage(usage, &snapshot);
        }
    }

    dfs(
        ops,
        &succs,
        &pred_indices,
        &mut indeg,
        &mut used,
        &mut chosen,
        &mut usage,
        &mut finishes,
        &mut scheduled,
        slots,
        max_starts,
        0,
        &mut best,
    );

    best.ok_or_else(|| "no feasible schedule found satisfying start-time bounds".to_owned())
}

fn place_operation_undoable(
    op: &SchedOp,
    earliest: u32,
    slots: &BTreeMap<String, u32>,
    usage: &mut UsageMap,
    undo: &mut Vec<(String, u32, u32)>,
) -> ScheduledOp {
    let sc = place_operation(op, earliest, slots, usage);
    for &(s, e) in &sc.intervals {
        for t in s..e {
            for (res, &req) in &op.demand {
                undo.push((res.clone(), t, req));
            }
        }
    }
    sc
}

fn undo_usage(usage: &mut UsageMap, undo: &[(String, u32, u32)]) {
    for (res, t, req) in undo {
        if let Some(ticks) = usage.get_mut(res.as_str()) {
            if let Some(v) = ticks.get_mut(t) {
                *v = v.saturating_sub(*req);
                if *v == 0 {
                    ticks.remove(t);
                }
            }
            if ticks.is_empty() {
                usage.remove(res.as_str());
            }
        }
    }
}

fn solve_heuristic(
    ops: &[SchedOp],
    id_to_idx: &BTreeMap<&str, usize>,
    slots: &BTreeMap<String, u32>,
    max_starts: Option<&BTreeMap<String, u32>>,
) -> Result<ScheduleSolution, String> {
    solve_heuristic_opt(ops, id_to_idx, slots, max_starts, SolverMode::Heuristic).ok_or_else(|| {
        "heuristic found no feasible schedule satisfying start-time bounds".to_owned()
    })
}

fn build_priority_order(
    ops: &[SchedOp],
    succs: &[Vec<usize>],
    base_indeg: &[usize],
    cmp: impl Fn(usize, usize) -> std::cmp::Ordering,
) -> Vec<usize> {
    let n = ops.len();
    let mut indeg = base_indeg.to_vec();
    let mut ready: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while !ready.is_empty() {
        ready.sort_by(|&a, &b| cmp(a, b));
        let u = ready.remove(0);
        order.push(u);
        for &v in &succs[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                ready.push(v);
            }
        }
    }
    order
}

fn solve_heuristic_opt(
    ops: &[SchedOp],
    id_to_idx: &BTreeMap<&str, usize>,
    slots: &BTreeMap<String, u32>,
    max_starts: Option<&BTreeMap<String, u32>>,
    mode: SolverMode,
) -> Option<ScheduleSolution> {
    // Deterministic multi-rule serial list scheduling: pull forward high `info_value` and
    // longest downstream chain (`remaining_work`), plus earliest stable-start bound when active.
    let n = ops.len();
    let mut base_indeg = vec![0usize; n];
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, op) in ops.iter().enumerate() {
        for p in &op.preds {
            let pi = id_to_idx[p.as_str()];
            succs[pi].push(i);
            base_indeg[i] += 1;
        }
    }

    // Compute longest downstream chain duration per op via reverse topological order.
    let topo = build_priority_order(ops, &succs, &base_indeg, |a, b| ops[a].id.cmp(&ops[b].id));
    let mut rem_work = vec![0u32; n];
    for &u in topo.iter().rev() {
        let best_succ = succs[u].iter().map(|&v| rem_work[v]).max().unwrap_or(0);
        rem_work[u] = ops[u].duration.saturating_add(best_succ);
    }

    let mut orders = vec![
        build_priority_order(ops, &succs, &base_indeg, |a, b| {
            ops[b]
                .info_value
                .cmp(&ops[a].info_value)
                .then_with(|| rem_work[b].cmp(&rem_work[a]))
                .then_with(|| ops[a].id.cmp(&ops[b].id))
        }),
        build_priority_order(ops, &succs, &base_indeg, |a, b| {
            rem_work[b]
                .cmp(&rem_work[a])
                .then_with(|| ops[b].info_value.cmp(&ops[a].info_value))
                .then_with(|| ops[a].id.cmp(&ops[b].id))
        }),
    ];
    if let Some(ms) = max_starts {
        orders.push(build_priority_order(ops, &succs, &base_indeg, |a, b| {
            let ma = ms.get(&ops[a].id).copied().unwrap_or(u32::MAX);
            let mb = ms.get(&ops[b].id).copied().unwrap_or(u32::MAX);
            ma.cmp(&mb)
                .then_with(|| ops[b].info_value.cmp(&ops[a].info_value))
                .then_with(|| ops[a].id.cmp(&ops[b].id))
        }));
    }

    let mut best: Option<ScheduleSolution> = None;
    for order in &orders {
        if let Some(cand) = evaluate_order(ops, order, slots, mode, max_starts) {
            let better = best.as_ref().is_none_or(|b| {
                cand.makespan < b.makespan
                    || (cand.makespan == b.makespan
                        && cand.time_to_decisive_info < b.time_to_decisive_info)
            });
            if better {
                best = Some(cand);
            }
        }
    }
    best
}

/// Phase exit summary produced for each scenario (`BD-601.05`; §54.0 rule 8; ADR-017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseExitSchedule {
    pub phase: String,
    pub latest_close_hours: Option<u32>,
    pub earliest_exit_hours: Option<u32>,
    pub blocked_reason: Option<String>,
    pub fail_closed_note: Option<String>,
    pub held_beads: Vec<String>,
    pub schedule_deficit_hours: u32,
    /// Operations scheduled in this phase, and their hours.
    pub scheduled_operations: usize,
    pub scheduled_hours: u32,
    /// `None` when nothing is scheduled: a phase without work has no date to be feasible (BD-075.12).
    pub feasible_under_scenario: Option<bool>,
}

/// Marginal bottleneck effect / shadow price of adding +1 slot to a scarce resource (§54.16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarginalBottleneck {
    pub resource: String,
    pub baseline_makespan: u32,
    pub plus_one_makespan: u32,
    pub hours_saved: u32,
}

/// Complete report for one scenario (`optimistic`, `base`, or `stress`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioScheduleReport {
    pub inputs: ScenarioInputs,
    pub solution: ScheduleSolution,
    pub proceeding_beads: Vec<String>,
    pub held_beads: Vec<String>,
    pub worker_gate_dispositions: BTreeMap<String, TestDisposition>,
    pub phase_exits: Vec<PhaseExitSchedule>,
    pub marginal_bottlenecks: Vec<MarginalBottleneck>,
    /// Scheduled operations a lab delay can move. Zero means the delay was not tested, not that it is harmless.
    pub lab_exposed_operations: usize,
}

/// Full three-scenario report emitted by `cargo xtask plan schedule` (BD-601.05, .06).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanScheduleReport {
    pub optimistic: ScenarioScheduleReport,
    pub base: ScenarioScheduleReport,
    pub stress: ScenarioScheduleReport,
    pub base_feasible: bool,
    pub capacity_improvement_claim_permitted: bool,
    pub runner_reconciliation: RunnerSlotReconciliation,
    /// The live claims checked against captured grants, when a ledger was given (BD-075.11).
    pub operation_grants: Option<GrantReport>,
}

impl PlanScheduleReport {
    /// The base schedule is feasible, runner slots reconcile and every live claim is granted.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.base_feasible
            && self.runner_reconciliation.ok
            && self.operation_grants.as_ref().is_none_or(GrantReport::ok)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let fmt_sc = |r: &ScenarioScheduleReport| -> String {
            let cp: Vec<String> = r.solution.critical_path.iter().map(|s| jstr(s)).collect();
            let proc: Vec<String> = r.proceeding_beads.iter().map(|s| jstr(s)).collect();
            let held: Vec<String> = r.held_beads.iter().map(|s| jstr(s)).collect();
            let wg: Vec<String> = r
                .worker_gate_dispositions
                .iter()
                .map(|(k, v)| format!("{}:{}", jstr(k), jstr(v.as_str())))
                .collect();
            let pe: Vec<String> = r
                .phase_exits
                .iter()
                .map(|p| {
                    let ee = p
                        .earliest_exit_hours
                        .map_or_else(|| "null".to_owned(), |v| v.to_string());
                    let lc = p
                        .latest_close_hours
                        .map_or_else(|| "null".to_owned(), |v| v.to_string());
                    let br = p
                        .blocked_reason
                        .as_deref()
                        .map_or_else(|| "null".to_owned(), jstr);
                    let fcn = p
                        .fail_closed_note
                        .as_deref()
                        .map_or_else(|| "null".to_owned(), jstr);
                    let hb: Vec<String> = p.held_beads.iter().map(|b| jstr(b)).collect();
                    let feasible = p
                        .feasible_under_scenario
                        .map_or_else(|| "null".to_owned(), |v| v.to_string());
                    format!(
                        "{{\"phase\":{},\"latest_close_hours\":{lc},\"earliest_exit_hours\":{ee},\"blocked_reason\":{br},\"fail_closed_note\":{fcn},\"held_beads\":[{}],\"schedule_deficit_hours\":{},\"scheduled_operations\":{},\"scheduled_hours\":{},\"feasible\":{feasible}}}",
                        jstr(&p.phase),
                        hb.join(","),
                        p.schedule_deficit_hours,
                        p.scheduled_operations,
                        p.scheduled_hours
                    )
                })
                .collect();
            let mb: Vec<String> = r
                .marginal_bottlenecks
                .iter()
                .map(|m| {
                    format!(
                        "{{\"resource\":{},\"baseline_makespan\":{},\"plus_one_makespan\":{},\"hours_saved\":{}}}",
                        jstr(&m.resource),
                        m.baseline_makespan,
                        m.plus_one_makespan,
                        m.hours_saved
                    )
                })
                .collect();
            format!(
                "{{\"scenario\":{},\"effective_source\":{},\"open_port_100_fail_closed\":{},\"solver_mode\":{},\"makespan_hours\":{},\"time_to_decisive_info_hours\":{},\"min_usable_completion_hours\":{},\"critical_path\":[{}],\"proceeding_beads\":[{}],\"held_beads\":[{}],\"worker_gate_dispositions\":{{{}}},\"phase_exits\":[{}],\"marginal_bottlenecks\":[{}],\"lab_exposed_operations\":{}}}",
                jstr(r.inputs.scenario.as_str()),
                jstr(r.inputs.effective_source.as_str()),
                r.inputs.open_port_100_fail_closed,
                jstr(r.solution.solver_mode.as_str()),
                r.solution.makespan,
                r.solution.time_to_decisive_info,
                r.solution.min_usable_completion,
                cp.join(","),
                proc.join(","),
                held.join(","),
                wg.join(","),
                pe.join(","),
                mb.join(","),
                r.lab_exposed_operations
            )
        };
        let viols: Vec<String> = self
            .runner_reconciliation
            .violations
            .iter()
            .map(|v| jstr(v))
            .collect();
        let grants = self
            .operation_grants
            .as_ref()
            .map_or_else(|| "null".to_owned(), GrantReport::to_json);
        let ok = self.ok();
        format!(
            "{{\"ok\":{ok},\"gate\":\"G-PORT-102\",\"base_feasible\":{},\"capacity_improvement_claim_permitted\":{},\"runner_reconciliation\":{{\"ok\":{},\"violations\":[{}],\"live_allocator_handoff\":{}}},\"operation_grants\":{grants},\"scenarios\":{{\"optimistic\":{},\"base\":{},\"stress\":{}}}}}",
            self.base_feasible,
            self.capacity_improvement_claim_permitted,
            self.runner_reconciliation.ok,
            viols.join(","),
            jstr(&self.runner_reconciliation.live_allocator_handoff),
            fmt_sc(&self.optimistic),
            fmt_sc(&self.base),
            fmt_sc(&self.stress)
        )
    }
}

impl fmt::Display for PlanScheduleReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{status} G-PORT-102 plan schedule (base_feasible={}, runner_reconciliation_ok={}, capacity_claim_permitted={})",
            self.base_feasible,
            self.runner_reconciliation.ok,
            self.capacity_improvement_claim_permitted
        )?;
        for sc in [&self.optimistic, &self.base, &self.stress] {
            writeln!(
                f,
                "  scenario {} [effective={}, solver={}]: makespan={}h, decisive_info={}h, proceeding={}, held={}",
                sc.inputs.scenario.as_str(),
                sc.inputs.effective_source.as_str(),
                sc.solution.solver_mode.as_str(),
                sc.solution.makespan,
                sc.solution.time_to_decisive_info,
                sc.proceeding_beads.len(),
                sc.held_beads.len()
            )?;
            for pe in &sc.phase_exits {
                let desc = match (
                    &pe.blocked_reason,
                    pe.earliest_exit_hours,
                    &pe.fail_closed_note,
                ) {
                    (Some(reason), _, _) => format!("BLOCKED ({reason})"),
                    (None, Some(h), Some(note)) if pe.schedule_deficit_hours > 0 => format!(
                        "INFEASIBLE ({h}h > latest_close={}h, deficit={}h; {note})",
                        pe.latest_close_hours.unwrap_or(0),
                        pe.schedule_deficit_hours
                    ),
                    (None, Some(h), None) if pe.schedule_deficit_hours > 0 => format!(
                        "INFEASIBLE ({h}h > latest_close={}h, deficit={}h)",
                        pe.latest_close_hours.unwrap_or(0),
                        pe.schedule_deficit_hours
                    ),
                    (None, Some(h), Some(note)) => format!("feasible ({h}h; {note})"),
                    (None, Some(h), None) => format!("feasible ({h}h)"),
                    (None, None, Some(note)) => format!("held ({note})"),
                    (None, None, None) => "empty".to_owned(),
                };
                writeln!(f, "    phase {}: {desc}", pe.phase)?;
            }
        }
        for v in &self.runner_reconciliation.violations {
            writeln!(f, "  RUNNER-SLOT FAIL: {v}")?;
        }
        for o in self.operation_grants.iter().flat_map(|g| &g.offences) {
            writeln!(
                f,
                "  GRANT FAIL: `{}` attempt {}: {} {}",
                o.operation,
                o.attempt,
                o.fault.as_str(),
                o.detail
            )?;
        }
        Ok(())
    }
}

/// Schedule all three scenarios (`optimistic`, `base`, `stress`) from a compiled `PlanSpec` and
/// `CapacityRegistry` (BD-601.05, .06).
///
/// # Errors
/// Fails on invalid capacity coverage, cyclic precedence, or invalid solver configuration.
pub fn generate_schedule_report(
    spec: &PlanSpec,
    reg: &CapacityRegistry,
    lab_delay_hours: u32,
    force_no_linux_runner: bool,
    require_exact: bool,
    policy: SchedulePolicy,
) -> Result<PlanScheduleReport, String> {
    if let Err(edge_errs) = classify_spec_edges(spec) {
        return Err(format!(
            "edge classification failed: {}",
            edge_errs.join("; ")
        ));
    }
    if let Err(missing) = reg.check_bead_coverage(spec) {
        return Err(format!(
            "capacity registry missing bead coverage for: {}",
            missing.join(", ")
        ));
    }
    let runner_reconciliation = reconcile_runner_slots(spec, reg);
    let optimistic = run_scenario(
        spec,
        reg,
        ScenarioKind::Optimistic,
        lab_delay_hours,
        force_no_linux_runner,
        require_exact,
        policy,
    )?;
    let base = run_scenario(
        spec,
        reg,
        ScenarioKind::Base,
        lab_delay_hours,
        force_no_linux_runner,
        require_exact,
        policy,
    )?;
    let stress = run_scenario(
        spec,
        reg,
        ScenarioKind::Stress,
        lab_delay_hours,
        force_no_linux_runner,
        require_exact,
        policy,
    )?;

    // §54.0 rule 8: phase dates are feasible ONLY under the base scenario's schedule!
    // A phase without work decides nothing, and a schedule without any work is not feasible.
    let verdicts = || {
        base.phase_exits
            .iter()
            .filter_map(|p| p.feasible_under_scenario)
    };
    let base_feasible =
        runner_reconciliation.ok && verdicts().all(|v| v) && verdicts().next().is_some();

    Ok(PlanScheduleReport {
        optimistic,
        base,
        stress,
        base_feasible,
        capacity_improvement_claim_permitted: reg.calendars_and_observed_controls_present,
        runner_reconciliation,
        operation_grants: None,
    })
}

fn run_scenario(
    spec: &PlanSpec,
    reg: &CapacityRegistry,
    scenario: ScenarioKind,
    lab_delay_hours: u32,
    force_no_linux_runner: bool,
    require_exact: bool,
    policy: SchedulePolicy,
) -> Result<ScenarioScheduleReport, String> {
    let inputs = build_scenario_inputs(reg, scenario, lab_delay_hours, force_no_linux_runner);

    // Determine which beads are held vs proceeding under this scenario, tracking hold causes
    // separately so phase exit summaries distinguish build-path holds from runner/lab/zero-slot holds.
    let mut held_beads: BTreeSet<String> = BTreeSet::new();
    let mut build_held_beads: BTreeSet<String> = BTreeSet::new();
    let mut runner_held_beads: BTreeSet<String> = BTreeSet::new();
    let mut lab_held_beads: BTreeSet<String> = BTreeSet::new();
    let mut zero_slot_held_beads: BTreeSet<String> = BTreeSet::new();
    let mut bead_caps: BTreeMap<String, crate::plan::capacity::BeadCapacity> = BTreeMap::new();
    for bead in &spec.beads {
        if let Some(cap) = reg.resolve_bead_capacity(&bead.id) {
            let build_held =
                inputs.build_path == BuildPathState::NothingBuilds && cap.build_dependent;
            let runner_held = !inputs.linux_runner_available
                && (cap.requires_qualified_linux_runner
                    || cap
                        .operations
                        .iter()
                        .any(|op| op.demand.contains_key("qualified_linux_runner")));
            let lab_slots = inputs.slots.get("lab").copied().unwrap_or(0);
            let lab_held = lab_slots == 0
                && (cap.requires_lab
                    || cap
                        .operations
                        .iter()
                        .any(|op| op.demand.contains_key("lab")));
            let zero_slot_held = cap.operations.iter().any(|op| {
                op.demand
                    .keys()
                    .any(|res| inputs.slots.get(res).copied().unwrap_or(0) == 0)
            });
            if build_held {
                build_held_beads.insert(bead.id.clone());
            }
            if runner_held {
                runner_held_beads.insert(bead.id.clone());
            }
            if lab_held {
                lab_held_beads.insert(bead.id.clone());
            }
            if zero_slot_held && !runner_held && !lab_held {
                zero_slot_held_beads.insert(bead.id.clone());
            }
            if build_held || runner_held || lab_held || zero_slot_held {
                held_beads.insert(bead.id.clone());
            }
            bead_caps.insert(bead.id.clone(), cap);
        }
    }

    // Propagate held status:
    // - `build_held` (`OPEN-OWN-01` nothing-builds default) propagates across `science` and `policy`
    //   edges, blocking phase exits on the build path (§54.16).
    // - Resource-absence holds (`runner`, `lab`, `zero_slot`) propagate ONLY along `science` edges
    //   (never `policy` phase-control edges or `resource` edges), so fail-closed phase records
    //   (`BD-142`, `BD-143`, `BD-180`) and all surviving worker-free/lab-free work still proceed.
    let mut changed = true;
    while changed {
        changed = false;
        for bead in &spec.beads {
            for edge in &bead.edges {
                if !matches!(edge.kind, EdgeKind::Science | EdgeKind::Policy) {
                    continue;
                }
                if build_held_beads.contains(&edge.to) && build_held_beads.insert(bead.id.clone()) {
                    held_beads.insert(bead.id.clone());
                    changed = true;
                }
                if edge.kind != EdgeKind::Science {
                    continue;
                }
                if runner_held_beads.contains(&edge.to) && runner_held_beads.insert(bead.id.clone())
                {
                    held_beads.insert(bead.id.clone());
                    changed = true;
                }
                if lab_held_beads.contains(&edge.to) && lab_held_beads.insert(bead.id.clone()) {
                    held_beads.insert(bead.id.clone());
                    changed = true;
                }
                if zero_slot_held_beads.contains(&edge.to)
                    && zero_slot_held_beads.insert(bead.id.clone())
                {
                    held_beads.insert(bead.id.clone());
                    changed = true;
                }
            }
        }
    }

    let mut proceeding_beads: Vec<String> = spec
        .beads
        .iter()
        .filter(|b| !held_beads.contains(&b.id) && bead_caps.contains_key(&b.id))
        .map(|b| b.id.clone())
        .collect();
    proceeding_beads.sort();

    // Build SchedOp list for proceeding beads.
    let mut last_op_by_bead: BTreeMap<String, String> = BTreeMap::new();
    for bid in &proceeding_beads {
        if let Some(cap) = bead_caps.get(bid)
            && let Some(last) = cap.operations.last()
        {
            last_op_by_bead.insert(bid.clone(), last.id.clone());
        }
    }

    let bead_map: BTreeMap<&str, _> = spec.beads.iter().map(|b| (b.id.as_str(), b)).collect();
    let mut ops = Vec::new();
    let mut lab_exposed_operations = 0usize;
    for bid in &proceeding_beads {
        let bead = bead_map[bid.as_str()];
        let cap = &bead_caps[bid];
        let mut inter_bead_preds = BTreeSet::new();
        for edge in &bead.edges {
            if matches!(edge.kind, EdgeKind::Science | EdgeKind::Policy)
                && let Some(pred_op) = last_op_by_bead.get(&edge.to)
            {
                inter_bead_preds.insert(pred_op.clone());
            }
        }

        let mut prev_op: Option<String> = None;
        for op in &cap.operations {
            let duration = match inputs.effective_source {
                ScenarioKind::Optimistic => op.min_hours,
                ScenarioKind::Base => op.base_hours,
                ScenarioKind::Stress => op.max_hours,
            };
            let mut preds = Vec::new();
            if let Some(ref po) = prev_op {
                preds.push(po.clone());
            } else {
                preds.extend(inter_bead_preds.iter().cloned());
            }
            let release_time = if cap.requires_lab || op.demand.contains_key("lab") {
                lab_exposed_operations += 1;
                inputs.lab_delay_hours
            } else {
                0
            };
            ops.push(SchedOp {
                id: op.id.clone(),
                bead_id: bid.clone(),
                phase: bead.phase.clone(),
                kind: op.kind,
                duration,
                release_time,
                demand: op.demand.clone(),
                preemption: op.preemption,
                info_value: op.info_value,
                preds,
            });
            prev_op = Some(op.id.clone());
        }
    }

    let solve_opts = SolveOpts {
        require_exact,
        policy: Some(policy),
        prior_incumbent: None,
    };
    let solution = solve_schedule(&ops, &inputs.slots, &solve_opts)?;

    // Worker gate dispositions: when no qualified Linux runner exists, worker gates MUST be
    // recorded `Unavailable` — NEVER `CriterionNotMet` (BD-601.03, BD-601.09).
    let mut worker_gate_dispositions = BTreeMap::new();
    for gate in &spec.gates {
        let is_worker_gate = gate.family == "G-WK"
            || gate.id.starts_with("G-WK-")
            || gate.owner_crate.contains("worker");
        if is_worker_gate && !inputs.linux_runner_available {
            worker_gate_dispositions.insert(gate.id.clone(), TestDisposition::Unavailable);
        }
    }

    // Per-phase exits and feasibility.
    let deadline_map: BTreeMap<&str, u32> = reg
        .phase_deadlines
        .iter()
        .map(|d| (d.phase.as_str(), d.latest_close_hours))
        .collect();
    let mut phases: BTreeSet<&str> = spec.phase_tables.iter().map(|p| p.id.as_str()).collect();
    for b in &spec.beads {
        phases.insert(b.phase.as_str());
    }

    let mut phase_exits = Vec::new();
    for phase in phases {
        let latest_close = deadline_map.get(phase).copied();
        let mut phase_held: Vec<String> = spec
            .beads
            .iter()
            .filter(|b| b.phase == phase && held_beads.contains(&b.id))
            .map(|b| b.id.clone())
            .collect();
        phase_held.sort();
        let build_blocked = spec
            .beads
            .iter()
            .any(|b| b.phase == phase && build_held_beads.contains(&b.id));
        if build_blocked {
            phase_exits.push(PhaseExitSchedule {
                phase: phase.to_owned(),
                latest_close_hours: latest_close,
                earliest_exit_hours: None,
                blocked_reason: Some("blocked on build path (OPEN-OWN-01)".to_owned()),
                fail_closed_note: None,
                held_beads: phase_held,
                schedule_deficit_hours: 0,
                scheduled_operations: 0,
                scheduled_hours: 0,
                feasible_under_scenario: Some(false),
            });
            continue;
        }
        let mut notes = Vec::new();
        if spec
            .beads
            .iter()
            .any(|b| b.phase == phase && runner_held_beads.contains(&b.id))
        {
            notes.push("fail-closed worker form (worker gates Unavailable)");
        }
        if spec
            .beads
            .iter()
            .any(|b| b.phase == phase && lab_held_beads.contains(&b.id))
        {
            notes.push("lab-bound beads held (lab slots = 0)");
        }
        if spec
            .beads
            .iter()
            .any(|b| b.phase == phase && zero_slot_held_beads.contains(&b.id))
        {
            notes.push("zero-slot scarce resource beads held");
        }
        let fail_closed_note = if notes.is_empty() {
            None
        } else {
            Some(notes.join("; "))
        };
        let in_phase = || solution.ops.values().filter(|o| o.phase == phase);
        let finish = in_phase().map(|o| o.finish).max();
        let (deficit, feasible) = match (finish, latest_close) {
            (Some(f), Some(lc)) if f > lc => (f - lc, Some(false)),
            (Some(_), _) => (0, Some(true)),
            (None, _) => (0, None),
        };
        phase_exits.push(PhaseExitSchedule {
            phase: phase.to_owned(),
            latest_close_hours: latest_close,
            earliest_exit_hours: finish,
            blocked_reason: None,
            fail_closed_note,
            held_beads: phase_held,
            schedule_deficit_hours: deficit,
            scheduled_operations: in_phase().count(),
            scheduled_hours: in_phase().map(scheduled_hours).sum(),
            feasible_under_scenario: feasible,
        });
    }

    // Marginal bottleneck shadow prices (+1 slot on each scarce resource).
    let mut marginal_bottlenecks = Vec::new();
    for rc in &reg.resource_classes {
        if !rc.scarce {
            continue;
        }
        let cur = inputs.slots.get(&rc.id).copied().unwrap_or(0);
        if cur == 0 || !ops.iter().any(|o| o.demand.contains_key(&rc.id)) {
            continue;
        }
        let mut plus_slots = inputs.slots.clone();
        plus_slots.insert(rc.id.clone(), cur + 1);
        let plus_opts = SolveOpts {
            require_exact: false,
            policy: Some(policy),
            prior_incumbent: Some(&solution),
        };
        if let Ok(plus_sol) = solve_schedule(&ops, &plus_slots, &plus_opts) {
            marginal_bottlenecks.push(MarginalBottleneck {
                resource: rc.id.clone(),
                baseline_makespan: solution.makespan,
                plus_one_makespan: plus_sol.makespan,
                hours_saved: solution.makespan.saturating_sub(plus_sol.makespan),
            });
        }
    }

    let held_vec: Vec<String> = held_beads.into_iter().collect();
    Ok(ScenarioScheduleReport {
        inputs,
        solution,
        proceeding_beads,
        held_beads: held_vec,
        worker_gate_dispositions,
        phase_exits,
        marginal_bottlenecks,
        lab_exposed_operations,
    })
}

fn scheduled_hours(op: &ScheduledOp) -> u32 {
    op.intervals.iter().map(|&(s, e)| e - s).sum()
}

/// G-PORT-102 arm validator (BD-075.12): `after` is a speedup over `before` only if it does all of the same work.
/// Losing the Linux runner shortens the live optimistic schedule because it drops beads.
///
/// # Errors
/// Names the first operation that is missing or cut short, or says that `after` is not shorter.
pub fn validate_speedup_claim(
    before: &ScheduleSolution,
    after: &ScheduleSolution,
) -> Result<(), String> {
    for (id, op) in &before.ops {
        let need = scheduled_hours(op);
        let done = after.ops.get(id).map_or(0, scheduled_hours);
        if done < need {
            return Err(format!(
                "G-PORT-102: `{id}` has {done} of its {need} hours in the shorter schedule"
            ));
        }
    }
    if after.makespan >= before.makespan {
        return Err(format!(
            "G-PORT-102: {}h is not shorter than {}h",
            after.makespan, before.makespan
        ));
    }
    Ok(())
}

/// G-PORT-102 arm validator (`BD-601.10`): reject any claim that a phase date is feasible from
/// graph acyclicity alone when the base resource-constrained schedule is infeasible.
///
/// # Errors
/// Fails when `claimed_feasible` contradicts `report.base_feasible`.
pub fn validate_graph_order_feasibility_claim(
    report: &PlanScheduleReport,
    claimed_feasible: bool,
) -> Result<(), String> {
    if claimed_feasible && !report.base_feasible {
        return Err(
            "G-PORT-102: date claimed feasible from graph order alone while base resource-constrained schedule is infeasible"
                .to_owned(),
        );
    }
    Ok(())
}

/// G-PORT-102 arm validator (`BD-601.08`): verify that a lab delay (`delay_hours`) propagates
/// to lab-bound operations (start `>= max(baseline_start, delay_hours)` and makespan never
/// improves) while naming the work that still proceeds.
///
/// # Errors
/// Fails if `lab_op_id` starts earlier than `max(baseline_start, delay_hours)`, if makespan
/// decreased under the delay, or if proceeding work is omitted.
pub fn validate_lab_delay_consequences(
    baseline: &ScenarioScheduleReport,
    delayed: &ScenarioScheduleReport,
    lab_op_id: &str,
    delay_hours: u32,
) -> Result<(), String> {
    let base_start = baseline
        .solution
        .ops
        .get(lab_op_id)
        .map(|o| o.start)
        .ok_or_else(|| format!("baseline missing lab op `{lab_op_id}`"))?;
    let del_start = delayed
        .solution
        .ops
        .get(lab_op_id)
        .map(|o| o.start)
        .ok_or_else(|| format!("delayed schedule missing lab op `{lab_op_id}`"))?;
    let min_expected = base_start.max(delay_hours);
    if del_start < min_expected {
        return Err(format!(
            "G-PORT-102: lab delay of {delay_hours}h failed to propagate to `{lab_op_id}` (baseline start {base_start}, delayed start {del_start}, min expected {min_expected})"
        ));
    }
    if delayed.solution.makespan < baseline.solution.makespan {
        return Err(format!(
            "G-PORT-102: lab delay reduced makespan from {}h to {}h",
            baseline.solution.makespan, delayed.solution.makespan
        ));
    }
    if delayed.proceeding_beads.is_empty() {
        return Err("G-PORT-102: delayed-lab schedule omitted proceeding work".to_owned());
    }
    Ok(())
}

/// G-PORT-102 arm validator (`BD-601.09`): verify unavailable Linux runner holds worker beads and
/// marks every worker gate `Unavailable` (NEVER `CriterionNotMet` / measured miss).
///
/// # Errors
/// Fails if any worker gate is marked `CriterionNotMet` or if worker-free proceeding work is missing.
pub fn validate_linux_runner_loss(
    report: &ScenarioScheduleReport,
    expected_worker_beads: &[&str],
) -> Result<(), String> {
    if report.inputs.linux_runner_available {
        return Err("expected unavailable Linux runner scenario".to_owned());
    }
    for (gate_id, &disp) in &report.worker_gate_dispositions {
        if disp != TestDisposition::Unavailable {
            return Err(format!(
                "G-PORT-102: worker gate `{gate_id}` reported `{}` instead of `Unavailable` (must never be a measured miss)",
                disp.as_str()
            ));
        }
    }
    for wb in expected_worker_beads {
        if !report.held_beads.iter().any(|b| b == wb) {
            return Err(format!(
                "G-PORT-102: worker bead `{wb}` was not held when Linux runner is unavailable"
            ));
        }
    }
    if report.proceeding_beads.is_empty() {
        return Err(
            "G-PORT-102: runner-loss schedule omitted worker-free proceeding work".to_owned(),
        );
    }
    Ok(())
}

/// G-PORT-102 arm validator (`BD-601.11`): verify excess reviews on a 1-slot reviewer calendar
/// queue sequentially and never overlap.
///
/// # Errors
/// Fails if any two review operations overlap in time on a 1-slot reviewer calendar.
pub fn validate_reviewer_queue_no_overlap(
    sol: &ScheduleSolution,
    review_op_ids: &[&str],
) -> Result<(), String> {
    let mut spans: Vec<(u32, u32, &str)> = Vec::new();
    for &id in review_op_ids {
        let sc = sol
            .ops
            .get(id)
            .ok_or_else(|| format!("missing review op `{id}` in schedule"))?;
        for &(s, e) in &sc.intervals {
            spans.push((s, e, id));
        }
    }
    spans.sort();
    for w in spans.windows(2) {
        if w[1].0 < w[0].1 {
            return Err(format!(
                "G-PORT-102: excess reviews `{}` ({}..{}) and `{}` ({}..{}) overlapped on 1-slot reviewer calendar",
                w[0].2, w[0].0, w[0].1, w[1].2, w[1].0, w[1].1
            ));
        }
    }
    Ok(())
}

/// G-PORT-102 arm validator (`BD-601.12`): verify replacing a 3-week owner reservation with a
/// 1-hour owner ruling + external wait allows an unrelated eligible ruling to run during the
/// released window without violating any science edge, and withholds capacity-improvement claims
/// when calendars/observed controls are absent.
///
/// # Errors
/// Fails if the unrelated ruling cannot run inside the external-wait window, if science precedence
/// is broken, or if a feasibility claim is made without calendars/observed controls.
pub fn validate_owner_ruling_release(
    ops: &[SchedOp],
    slots: &BTreeMap<String, u32>,
    sol: &ScheduleSolution,
    wait_op_id: &str,
    unrelated_ruling_id: &str,
    calendars_present: bool,
    claimed_improvement_feasible: bool,
) -> Result<(), String> {
    verify_schedule_feasible(ops, slots, sol)?;
    if claimed_improvement_feasible && !calendars_present {
        return Err(
            "G-PORT-102: capacity-improvement feasibility claimed without calendars or observed controls"
                .to_owned(),
        );
    }
    let wait_spec = ops
        .iter()
        .find(|o| o.id == wait_op_id)
        .ok_or_else(|| format!("missing external wait spec `{wait_op_id}`"))?;
    if wait_spec.kind != OperationKind::ExternalWait {
        return Err(format!(
            "G-PORT-102: `{wait_op_id}` has kind `{}` instead of `external_wait`",
            wait_spec.kind.as_str()
        ));
    }
    if wait_spec.demand.contains_key("owner") {
        return Err(format!(
            "G-PORT-102: external wait `{wait_op_id}` still occupies `owner` instead of releasing owner time"
        ));
    }
    let wait = sol
        .ops
        .get(wait_op_id)
        .ok_or_else(|| format!("missing external wait op `{wait_op_id}`"))?;
    let unrelated = sol
        .ops
        .get(unrelated_ruling_id)
        .ok_or_else(|| format!("missing unrelated ruling `{unrelated_ruling_id}`"))?;
    if unrelated.start < wait.start || unrelated.start >= wait.finish {
        return Err(format!(
            "G-PORT-102: unrelated ruling `{unrelated_ruling_id}` ({}..{}) did not run inside external wait `{wait_op_id}` ({}..{}) (released owner time unused)",
            unrelated.start, unrelated.finish, wait.start, wait.finish
        ));
    }
    Ok(())
}
