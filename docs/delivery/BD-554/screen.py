"""Compare blends by equilibrium heat, repeated contact and same-use advantages on a finite mass grid."""
import argparse
from collections import deque
from functools import partial
from itertools import product
import json
from math import isfinite, prod
from pathlib import Path
import runpy

HERE = Path(__file__).parent
m = runpy.run_path(str(HERE / "melt_window.py"))
check = m["require"]


def minima(values, axes, radius):
    """Separable sliding minimum on a complete rectangular grid, retaining the witness."""
    if radius == 0:
        return values
    axes = list(axes)
    for axis, span in enumerate(axes):
        out = {}
        for fixed in product(*(axes[:axis]+axes[axis+1:])):
            queue = deque()
            for x in span:
                point = (*fixed[:axis], x, *fixed[axis:])
                trial = values[point]
                while queue and queue[0][0] < x-2*radius:
                    queue.popleft()
                while queue and queue[-1][1] > trial:
                    queue.pop()
                queue.append((x, trial))
                if x >= span.start+2*radius:
                    out[(*fixed[:axis], x-radius, *fixed[axis:])] = queue[0][1]
        axes[axis] = range(span.start+radius, span.stop-radius)
        values = out
    return values


def contact_observables(phases, sessions):
    """Keep the early samples, duty heat and post-rest inventory distinct (§38.1)."""
    for phase, session in zip(phases, sessions, strict=True):
        row = phase.copy()
        touch = []
        for sample in session["contact"][1:]:
            if sample["time_s"] > 10:
                break
            point = dict(time_s=sample["time_s"], cell_scale_unresolved=sample["cell_scale_unresolved"])
            if not point["cell_scale_unresolved"]:
                values = {k: float(sample[k]) for k in ("article_face_K", "probe_face_K", "front_W_m2")}
                check(all(map(isfinite, values.values())), "nonfinite contact observation")
                point.update(values)
            touch.append(point)
        heat = {k: row.pop(k) for k in ("front_J_m2", "sensible_J_m2", "transition_J_m2", "rear_J_m2")}
        heat["time_s"] = session["contact"][-1]["time_s"]
        row["rest_s"] = session["after_rest"]["time_s"]
        yield dict(initial_touch=touch, sustained_absorption=heat, recharge=row)


def contact_models(cycles, window, shifts, cases, refine_by, *, article, protocol, freeze_shifts_K=(0.,),
                   relaxation=None, include_instant=False, explain_pair=False, phase_frontier=False):
    """Evaluate one uniform premix with the same chart and probe as an issued formulation."""
    slab = cycles["slab"]
    cold, hot = window
    fields = {"initial_K", "hot_K", "cells", "thickness_m", "k_W_mK", "rho_kg_m3", "cp_J_kgK",
              "resistance_before", "step_s", "times_s", "active_mass_fraction", "grid_K"}
    check(article.keys() == fields and article["initial_K"] == protocol["ambient_K"] == cold
          and all(slab["positive"](x) for x in (article["initial_K"], article["hot_K"], protocol["ambient_K"]))
          and article["hot_K"] == hot, "supply one uniform article and match its temperatures to the window")
    check(isinstance(freeze_shifts_K, (list, tuple)) and 1 <= len(freeze_shifts_K) <= 17
          and all(slab["nonnegative"](s) and s < cold+min(shifts) for s in freeze_shifts_K)
          and len(set(freeze_shifts_K)) == len(freeze_shifts_K), "invalid or duplicate freezing shift")
    check(isinstance(include_instant, bool) and (not include_instant or relaxation is not None),
          "include_instant requires a finite-rate alternative")
    check(isinstance(explain_pair, bool), "explain_pair must be a boolean")
    if relaxation is not None:
        check(isinstance(relaxation, dict) and relaxation.keys() == {"article"},
              "supply relaxation for the uniform article")
        slab["relaxation_times"](relaxation["article"])
    times = article["times_s"]
    check(type(protocol["cycles"]) is int and 1 <= protocol["cycles"] <= 20
          and type(article["cells"]) is int and type(protocol["probe"]["cells"]) is int
          and isinstance(times, (tuple, list)) and 2 <= len(times) <= 500, "check cycles, cells and times")
    check(isinstance(phase_frontier, bool) and (not phase_frontier or protocol["cycles"] >= 2),
          "phase_frontier needs repeated contacts")
    check(slab["positive"](article["step_s"]) and slab["positive"](protocol["rest_step_s"])
          and slab["nonnegative"](times[0]) and times[0] == 0
          and all(slab["positive"](b) and a < b for a, b in zip(times, times[1:])),
          "check contact times and steps")
    check(refine_by is None or (type(refine_by) is int and 2 <= refine_by <= 4),
          "use --refine-by 2, 3 or 4 with contact conditions")
    grids = cycles["resolution_grids"](article, protocol, refine_by)
    histories = cases*len(freeze_shifts_K)
    cycles["check_grid_cost"](grids, [protocol["rest_s"]], outputs=histories,
                              solves=histories*(3 if relaxation is not None else 2),
                              message="reduce the contact search or thermal grid")

    # Start sharing only after charging every modeled history above.
    sensible_controls = cycles["SensibleControls"]()

    def evaluate(article, protocol, components, solids, masses, shift, activity):
        base = dict(article)
        active, grid = base.pop("active_mass_fraction"), base.pop("grid_K")
        low, high = cold+shift, hot+shift
        cell = [(s, [i]) for i, s in enumerate(solids)]
        curve = cycles["ex"]["blend_curve"]([cell], masses, components, low, high, active, grid, activity)
        params = dict(base, initial_K=low, hot_K=high, stack=[("article", 1., curve)])
        score_phase = phase_frontier and len(components) > 1
        trials = []
        for freeze in freeze_shifts_K:
            # An empty chart is a real zero-increment case, even under finite rates.
            report = cycles["contact_run"](params, dict(protocol, ambient_K=low), freeze,
                                           relaxation if curve else None, retain_controls=explain_pair or score_phase,
                                           sensible_controls=sensible_controls)
            ends = [session["contact"][-1] for session in report["sessions"]]
            check(all(not row["cell_scale_unresolved"] for row in ends), "need a resolved observation at contact end")
            # compare() already carries an independent fast history under the same load.
            # Without a transition the two histories coincide exactly.
            columns = {"relaxation" if relaxation is not None else "instant": "front_J_m2"}
            if include_instant:
                columns["instant"] = "instant_control_front_J_m2" if curve else "front_J_m2"
            if explain_pair:
                nulls = report["control_sessions"]["sensible"]
                sensible = list(contact_observables(cycles["phase_history"](nulls), nulls))
            for rate, column in columns.items():
                trace = []
                for row in ends:
                    front, control = float(row[column]), float(row["sensible_control_front_J_m2"])
                    check(isfinite(front-control), "nonfinite contact heat")
                    trace.append(dict(front_J_m2=front, sensible_control_front_J_m2=control,
                                      incremental_front_J_m2=front-control))
                phases = None
                if explain_pair or score_phase:
                    sessions = report["sessions"] if column == "front_J_m2" else report["control_sessions"]["instant"]
                    phases = cycles["phase_history"](sessions)
                if explain_pair:
                    for row, observed, null in zip(trace, contact_observables(phases, sessions), sensible, strict=True):
                        check(observed["sustained_absorption"]["front_J_m2"] == row["front_J_m2"]
                              and null["sustained_absorption"]["front_J_m2"] == row["sensible_control_front_J_m2"],
                              "contact and control histories must match their scores")
                        row.update(article=observed, sensible_control=null)
                worst, use = min((r["incremental_front_J_m2"], k) for k, r in enumerate(trace, 1))
                trials.append((worst, freeze, use, rate, trace, phases))
        # The weakest use of this article need not be the use on which a
        # competing article outperforms it. Keep each rate and freezing case.
        return trials

    return [(a, p, partial(evaluate, a, p)) for a, p in grids]


def pure_control(evaluate, cards, shifts, parts, key, index):
    """An exact single-ingredient reference, with no minor dosing or pair interaction."""
    trials, histories = [], {}
    for i, row in enumerate(cards):
        for shift in shifts:
            for value, freeze, use, rate, trace, _ in evaluate([key], [row[index]], [parts], shift, None):
                histories[i, shift, freeze, rate] = trace
                trials.append((value, i, shift, freeze, use, rate, trace))
    value, i, shift, freeze, use, rate, trace = min(trials)
    return dict(component=key, minimum_incremental_front_J_m2=value,
                limiting_contact=dict(scenario_index=i, shift_K=shift, freeze_shift_K=freeze,
                                      use=use, rate=rate, sessions=trace)), histories


def paired_margin(trace, controls):
    """Compare like uses of complete histories. A tie with sensible heat keeps that control."""
    worst = []
    for use, row in enumerate(trace, 1):
        worst.append((row["incremental_front_J_m2"], use, -1))
    for index, control in enumerate(controls):
        for use, (row, pure) in enumerate(zip(trace, control, strict=True), 1):
            check(row["sensible_control_front_J_m2"] == pure["sensible_control_front_J_m2"],
                  "controls must have the same sensible baseline on each use")
            margin = row["front_J_m2"] - pure["front_J_m2"]
            check(isfinite(margin), "nonfinite paired contact heat")
            worst.append((margin, use, index))
    return min(worst)


class ContactGrid:
    """One numerical resolution, with independent histories for each control."""

    def __init__(self, contact, evaluate, components, cards, shifts, parts):
        self.contact, self.evaluate, self.components = contact, evaluate, components
        self.controls, self.histories = [], []
        for k, key in enumerate(components):
            control, traces = pure_control(evaluate, cards, shifts, parts, key, k)
            self.controls.append(control)
            self.histories.append(traces)
        self.gain, self.margin = {}, {}
        self.transition, self.recharge = {}, {}

    def score(self, case, solids, masses, activity):
        i, shift, point, _ = case
        for worst, freeze, use, rate, trace, phases in self.evaluate(self.components, solids, masses, shift, activity):
            trial = (worst, *case, freeze, use, rate, trace)
            self.gain[point] = min(self.gain.get(point, trial), trial)
            paired = (h[i, shift, freeze, rate] for h in self.histories)
            value, when, control = paired_margin(trace, paired)
            trial = (value, *case, freeze, when, rate, control, trace)
            self.margin[point] = min(self.margin.get(point, trial), trial)
            if self.contact.get("phase_frontier"):
                for n, row in enumerate(phases, 1):
                    trial = (row["transition_J_m2"], *case, freeze, n, rate, row)
                    self.transition[point] = min(self.transition.get(point, trial), trial)
                    if n < len(phases):
                        # An unresolved denominator must survive every minimum, even beside negative release.
                        f = row["recharge_fraction"]
                        trial = ((f is not None, f), *case, freeze, n, rate, row)
                        self.recharge[point] = min(self.recharge.get(point, trial), trial)

    def apply_tolerance(self, axes, radius):
        self.gain = minima(self.gain, axes, radius)
        self.margin = minima(self.margin, axes, radius)
        if self.contact.get("phase_frontier"):
            self.transition = minima(self.transition, axes, radius)
            self.recharge = minima(self.recharge, axes, radius)

    def witnesses(self, center, composition):
        value, i, shift, point, j, freeze, use, rate, trace = self.gain[center]
        contact = dict(scenario_index=i, shift_K=shift, parts=composition(point), model_index=j,
                       freeze_shift_K=freeze, use=use, rate=rate, sessions=trace)
        return dict(minimum_incremental_front_J_m2=value, limiting_contact=contact,
                    minimum_paired_margin_J_m2=self.margin[center][0], limiting_pair=self.pair(center, composition))

    def pair(self, center, composition):
        _, i, shift, point, j, freeze, use, rate, k, trace = self.margin[center]
        if k == -1:
            reference, heat, detail = trace, "sensible_control_front_J_m2", "sensible_control"
        else:
            reference, heat, detail = self.histories[k][i, shift, freeze, rate], "front_J_m2", "article"
        sessions = []
        for row, ref in zip(trace, reference, strict=True):
            paired = dict(row, reference_front_J_m2=ref[heat], margin_J_m2=row["front_J_m2"]-ref[heat])
            if "article" in row:
                paired.pop("sensible_control")
                paired["reference"] = ref[detail]
            sessions.append(paired)
        return dict(scenario_index=i, shift_K=shift, parts=composition(point),
                    model_index=j, freeze_shift_K=freeze, use=use, rate=rate,
                    control="sensible" if k == -1 else "pure",
                    component=None if k == -1 else self.components[k], sessions=sessions)


def nondominated(scores):
    """Keep ties. Compare only commands with three defined minima."""
    complete = {p: s for p, s in scores.items() if s[2] is not None}
    return [p for p, (m, t, r) in complete.items()
            if not any(a >= m and b >= t and c >= r and (a > m or b > t or c > r)
                       for a, b, c in complete.values())]


def phase_selection(rows, targets):
    """Filter every command, then maximize the paired margin. Ties keep minor-component order."""
    heat, release = targets["minimum_transition_J_m2"], targets["recharge_fraction"]
    matching = []
    for row in rows:
        fraction = row["minimum_recharge_fraction"]
        if release is not None:
            check(fraction is not None, f"cannot score recharge for {row['command_parts']} without resolved "
                  "transition inventory at release. Inspect --phase-frontier without a recharge target")
            if fraction < release:
                continue
        if heat is None or row["minimum_transition_J_m2"] >= heat:
            matching.append(row)
    best = max(matching, key=lambda row: row["minimum_paired_margin_J_m2"], default=None)
    return dict(targets=targets, matching_parts=[r["command_parts"] for r in matching],
                positive_margin_parts=[r["command_parts"] for r in matching if r["minimum_paired_margin_J_m2"] > 0],
                best_matching_parts=best["command_parts"] if best else None,
                best_matching_margin_J_m2=best["minimum_paired_margin_J_m2"] if best else None)


def phase_tradeoffs(grids, composition, targets, refine_by=None):
    """Combine each command's limits across resolutions before comparing commands."""
    base = grids[0]
    check(all(g.margin.keys() == g.transition.keys() == g.recharge.keys() == base.margin.keys() for g in grids),
          "align all phase and contact commands")

    def limit(trials):
        index, trial = min(enumerate(trials), key=lambda pair: pair[1][0])
        value, i, shift, point, j, freeze, use, rate, row = trial
        case = dict(scenario_index=i, shift_K=shift, parts=composition(point), model_index=j,
                    freeze_shift_K=freeze, use=use, rate=rate)
        if refine_by is not None:
            case["factor"] = 1 if index == 0 else refine_by
        return value, case, row

    scores, rows = {}, []
    for center in sorted(base.margin):
        grid = min(grids, key=lambda g: g.margin[center][0])
        margin = grid.margin[center][0]
        pair = grid.pair(center, composition)
        session = pair.pop("sessions")[pair["use"]-1]
        pair.update({k: session[k] for k in ("front_J_m2", "reference_front_J_m2")})
        if refine_by is not None:
            pair["factor"] = 1 if grid is base else refine_by
        heat, uptake, row = limit(g.transition[center] for g in grids)
        uptake.update({key: row[key] for key in ("front_J_m2", "sensible_J_m2", "transition_J_m2", "rear_J_m2")})
        (_, fraction), release, row = limit(g.recharge[center] for g in grids)
        release["after_use"] = release.pop("use")
        release.update({key: row[key] for key in ("end_inventory_J_m2", "after_rest_inventory_J_m2", "recharged_J_m2")})
        scores[center] = margin, heat, fraction
        rows.append(dict(command_parts=composition(center), minimum_paired_margin_J_m2=margin,
                         minimum_transition_J_m2=heat, minimum_recharge_fraction=fraction,
                         margin_limit=pair, transition_limit=uptake, recharge_limit=release))
    result = dict(commands=rows, nondominated_parts=[composition(p) for p in nondominated(scores)],
                  unresolved_recharge_parts=[composition(p) for p, s in scores.items() if s[2] is None])
    if targets is not None:
        result["selection"] = phase_selection(rows, targets)
    return result


def joint_choice(base, fine):
    """A compromise may win even when neither separate search selects it."""
    check(base and base.keys() == fine.keys(), "align all commands before comparing resolutions")
    return min(base, key=lambda p: (-min(base[p][0], fine[p][0]), p))


def screen(components, scenarios, window_K, parts, bounds, tolerance_parts=0, shifts_K=(0.,),
           models=("ideal",), contact=None, refine_by=None):
    """The first component makes up the balance. Each other component has an inclusive grid."""
    check(isinstance(window_K, (list, tuple)) and len(window_K) == 2, "expected two window endpoints")
    cold, hot = window_K
    check(all(type(t) in (int, float) and isfinite(t) for t in (cold, hot)) and 0 < cold < hot,
          "expected increasing kelvin endpoints")
    check(isinstance(shifts_K, (tuple, list)) and 1 <= len(shifts_K) <= 17
          and 0 in shifts_K and len(set(shifts_K)) == len(shifts_K)
          and all(type(s) in (int, float) and isfinite(hot+s) and 0 < cold+s < hot+s for s in shifts_K),
          "expected finite, distinct temperature shifts including zero")
    check(isinstance(components, (list, tuple)) and 2 <= len(components) <= 3
          and all(isinstance(k, str) and k.strip() for k in components) and len(set(components)) == len(components)
          and len(bounds) == len(components)-1 and 1 <= len(scenarios) <= 64,
          "expected distinct components, one interval per minor and 1 to 64 scenarios")
    check(type(parts) is int and 1 <= parts <= 10**6
          and type(tolerance_parts) is int and tolerance_parts >= 0, "invalid mass grid")
    d = tolerance_parts
    for lo, hi in bounds:
        check(type(lo) is int and type(hi) is int and d < lo <= hi, "minor can vanish or has invalid bounds")
    check(sum(hi+d for _, hi in bounds) < parts, "balance component can vanish")
    check(isinstance(models, (list, tuple)) and 1 <= len(models) <= 16 and
          all(v == "ideal" or (isinstance(v, dict) and v.get("model") == "regular") for v in models),
          "supply ideal or binary regular models")
    axes = [range(lo-d, hi+d+1) for lo, hi in bounds]
    candidates = prod(hi-lo+1 for lo, hi in bounds)
    cases = prod(map(len, axes))*len(scenarios)*len(shifts_K)*len(models)
    check(candidates <= 50000 and cases <= 500000, "screen too large")
    activities = [None if v == "ideal" else v for v in models]
    if any(activities):
        check(cases <= 10000, "reduce the regular solution search")
        bind = runpy.run_path(str(HERE / "coexist.py"))["phase_model"]
        phases = [bind(v, components) for v in activities]
    else:
        phases = [None]*len(models)
    check(len(set(phases)) == len(phases), "duplicate phase model for these ingredients")
    cards = [[m["Solid"](**row[k]) for k in components] for row in scenarios]
    check(all(len({p.g_mol for p in species}) == 1 for species in zip(*cards)),
          "inconsistent molar masses across scenarios")
    grids = []
    check(refine_by is None or contact is not None, "use --refine-by with a contact test")
    if contact is not None:
        cycles = runpy.run_path(str(HERE / "cycles.py"))
        options = {**contact}
        targets = cycles["phase_targets"](options.pop("minimum_transition_J_m2", None),
                                          options.pop("recharge_fraction", None))
        if targets is not None:
            check(options.get("phase_frontier", True) is True, "phase targets require the phase frontier")
            options = dict(options, phase_frontier=True)
            contact = dict(contact, phase_frontier=True)
        references = len(components)*len(cards)*len(shifts_K)
        for a, p, evaluate in contact_models(cycles, window_K, shifts_K, cases+references, refine_by, **options):
            grids.append(ContactGrid(dict(contact, article=a, protocol=p), evaluate, components, cards, shifts_K, parts))

    def composition(minors):
        return [parts - sum(minors), *minors]

    # Minimize over complete cases at each actual mass before sliding over nearby commands.
    heat, ideal = {}, {}
    for point in product(*axes):
        masses = composition(point)
        for i, solids in enumerate(cards):
            for j, phase in enumerate(phases):
                feed = phase.bind(solids, masses) if phase is not None else None
                for shift in shifts_K:
                    low, high = cold+shift, hot+shift
                    if feed is None:
                        value = (m["equilibrium"](solids, masses, high)[0]
                                 - m["equilibrium"](solids, masses, low)[0])/parts
                    else:
                        feed.transitions(low, high)
                        value = feed.at(high).report()["excess_J_g"] - feed.at(low).report()["excess_J_g"]
                    check(isfinite(value), "unresolved window heat")
                    case = (i, shift, point, j)
                    trial = (value, *case)
                    heat[point] = min(heat.get(point, trial), trial)
                    if feed is None and len(models) > 1:
                        ideal[point] = min(ideal.get(point, trial), trial)
                    for grid in grids:
                        grid.score(case, solids, masses, activities[j])

    def choice(table):
        return min(table, key=lambda p: (-table[p][0], p))

    heat = minima(heat, axes, d)
    if ideal:
        ideal = minima(ideal, axes, d)
    for grid in grids:
        grid.apply_tolerance(axes, d)

    def result(center, grid):
        q, i, shift, point, j = heat[center]
        out = dict(command_parts=composition(center), minimum_sampled_J_g=q, limiting_scenario_index=i,
                   limiting_shift_K=shift, limiting_parts=composition(point), limiting_model_index=j)
        if grid is not None:
            out.update(grid.witnesses(center, composition))
        return out

    def report(grid):
        out = dict(colour="Estimated", admitted=False, grants=[], models=models, tolerance_parts=d,
                   model="ideal liquid, pure crystals" if phases == [None] else "specified crystal models",
                   candidates=candidates, scenarios=len(cards), offsets_per_candidate=(2*d+1)**len(bounds),
                   components=components, parts=parts, window_K=window_K, shifts_K=shifts_K,
                   objective="minimum_incremental_front_J_m2" if grid else "minimum_sampled_J_g",
                   **result(choice(grid.gain if grid else heat), grid))
        if grid is not None:
            best = max(0., *(r["minimum_incremental_front_J_m2"] for r in grid.controls))
            out.update(contact=grid.contact, contact_end_s=grid.contact["article"]["times_s"][-1],
                       equilibrium_choice=result(choice(heat), grid), paired_choice=result(choice(grid.margin), grid),
                       pure_controls=grid.controls, margin_over_controls_J_m2=out["minimum_incremental_front_J_m2"]-best)
            if grid.contact.get("phase_frontier"):
                out["phase_frontier"] = phase_tradeoffs([grid], composition, targets)
        if ideal:
            center = choice(ideal)
            out["ideal_choice"] = dict(**result(center, grid), ideal_minimum_sampled_J_g=ideal[center][0])
        return out

    if not grids:
        return report(None)
    out = report(grids[0])
    if refine_by is not None:
        base, fine = grids

        def both(left, right):
            center = joint_choice(left, right)
            a, b = left[center][0], right[center][0]
            return dict(command_parts=composition(center), minimum_on_both_J_m2=min(a, b),
                        limiting_factor=1 if a <= b else refine_by,
                        base=result(center, base), fine=result(center, fine))

        changes = [dict(command_parts=composition(p), base_J_m2=base.margin[p][0], fine_J_m2=fine.margin[p][0])
                   for p in sorted(base.margin) if (base.margin[p][0] > 0) != (fine.margin[p][0] > 0)]
        out["refinement"] = dict(factor=refine_by, fine=report(fine),
                                 gain_choice=both(base.gain, fine.gain), paired_choice=both(base.margin, fine.margin),
                                 paired_sign_changes=changes)
        if base.contact.get("phase_frontier"):
            out["refinement"]["phase_frontier"] = phase_tradeoffs(grids, composition, targets, refine_by)
    return out


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input")
    cli.add_argument("--shift-K", action="append", type=float,
                     help="shift both test temperatures together, repeat for each offset including zero")
    cli.add_argument("--activity", action="append", help="repeat for each phase model, ideal or a regular JSON file")
    cli.add_argument("--contact", nargs=2, metavar=("ARTICLE", "PROTOCOL"))
    cli.add_argument("--explain-pair", action="store_true",
                     help="show early touch, heat balance and recharge for both sides of the comparison")
    cli.add_argument("--phase-frontier", action="store_true",
                     help="compare each command by worst paired front margin, transition uptake and recharge")
    cli.add_argument("--minimum-transition-J-m2", type=float, help="minimum net transition uptake on every use")
    cli.add_argument("--recharge-fraction", type=float, help="minimum fraction released between consecutive uses")
    cli.add_argument("--refine-by", type=int, help="choose one command across both contact grids (2, 3 or 4)")
    cli.add_argument("--freeze-shift-K", type=float, action="append")
    cli.add_argument("--relaxation")
    cli.add_argument("--include-instant", action="store_true", help="also score the fast limit of --relaxation")
    args = cli.parse_args()
    read = m["read"]
    try:
        spec = read(args.input)
        if args.refine_by is not None:
            check("refine_by" not in spec, "supply the refinement factor once")
            spec["refine_by"] = args.refine_by
        if args.shift_K is not None:
            check("shifts_K" not in spec, "supply temperature shifts once")
            spec["shifts_K"] = args.shift_K
        if args.activity:
            check("models" not in spec, "supply phase models once")
            spec["models"] = ["ideal" if v == "ideal" else read(v) for v in args.activity]
        if args.contact:
            check("contact" not in spec, "supply contact conditions once")
            article, protocol = map(read, args.contact)
            spec["contact"] = dict(article=article, protocol=protocol, freeze_shifts_K=args.freeze_shift_K or [0.],
                                   relaxation=m["read_optional"](args.relaxation), include_instant=args.include_instant)
            if args.explain_pair:
                spec["contact"]["explain_pair"] = True
            if args.phase_frontier:
                spec["contact"]["phase_frontier"] = True
            for key in ("minimum_transition_J_m2", "recharge_fraction"):
                value = getattr(args, key)
                if value is not None:
                    spec["contact"][key] = value
        else:
            check(args.freeze_shift_K is None and args.relaxation is None and not args.include_instant
                  and not args.explain_pair and not args.phase_frontier and args.minimum_transition_J_m2 is None
                  and args.recharge_fraction is None,
                  "these options need --contact")
        print(json.dumps(screen(**spec), allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, AttributeError, ValueError, IndexError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE", reason=str(err),
                              admitted=False, grants=[],
                              repair="Check mass bounds and pure cards. Measure phase fractions at ambiguous "
                                     "endpoints and contact heat over repeated uses, or reduce the search.")))
        raise SystemExit(2) from err
