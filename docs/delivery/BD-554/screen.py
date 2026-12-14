"""Choose blends by worst equilibrium heat or weakest repeated contact on a finite mass grid."""
import argparse
from collections import deque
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


def contact_model(window, shifts, cases, *, article, protocol, freeze_shifts_K=(0.,), relaxation=None,
                  include_instant=False):
    """Evaluate one uniform premix with the same chart and probe as an issued formulation."""
    cycles = runpy.run_path(str(HERE / "cycles.py"))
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
    check(type(include_instant) is bool and (not include_instant or relaxation is not None),
          "include_instant requires a finite-rate alternative")
    if relaxation is not None:
        check(isinstance(relaxation, dict) and relaxation.keys() == {"article"},
              "supply relaxation for the uniform article")
        slab["relaxation_times"](relaxation["article"])
    times = article["times_s"]
    check(type(protocol["cycles"]) is int and 1 <= protocol["cycles"] <= 20
          and type(article["cells"]) is int and type(protocol["probe"]["cells"]) is int
          and isinstance(times, (tuple, list)) and 2 <= len(times) <= 500, "check cycles, cells and times")
    steps = cycles["step_count"](times, article["step_s"], protocol["rest_s"], protocol["rest_step_s"])
    size = article["cells"]+protocol["probe"]["cells"]
    uses = cases*len(freeze_shifts_K)*protocol["cycles"]
    work = uses*steps*(3 if relaxation is not None else 2)
    check(uses*len(times) <= 10000 and work <= 300000 and work*size <= 40000000,
          "reduce the contact search or thermal grid")
    base = dict(article)
    active, grid = base.pop("active_mass_fraction"), base.pop("grid_K")

    def evaluate(components, solids, masses, shift, activity):
        low, high = cold+shift, hot+shift
        cell = [(s, [i]) for i, s in enumerate(solids)]
        curve = cycles["ex"]["blend_curve"]([cell], masses, components, low, high, active, grid, activity)
        params = dict(base, initial_K=low, hot_K=high, stack=[("article", 1., curve)])
        trials = []
        for freeze in freeze_shifts_K:
            # An empty chart is a real zero-increment case, even under finite rates.
            report = cycles["contact_run"](params, dict(protocol, ambient_K=low), freeze,
                                           relaxation if curve else None)
            ends = [session["contact"][-1] for session in report["sessions"]]
            check(all(not row["cell_scale_unresolved"] for row in ends), "need a resolved observation at contact end")
            # compare() already carries an independent fast history under the same load.
            # Without a transition the two histories coincide exactly.
            columns = {"relaxation" if relaxation is not None else "instant": "front_J_m2"}
            if include_instant:
                columns["instant"] = "instant_control_front_J_m2" if curve else "front_J_m2"
            for rate, column in columns.items():
                trace = []
                for row in ends:
                    front, control = float(row[column]), float(row["sensible_control_front_J_m2"])
                    check(isfinite(front-control), "nonfinite contact heat")
                    trace.append(dict(front_J_m2=front, sensible_control_front_J_m2=control,
                                      incremental_front_J_m2=front-control))
                worst, use = min((r["incremental_front_J_m2"], k) for k, r in enumerate(trace, 1))
                trials.append((worst, freeze, use, rate, trace))
        return min(trials)

    return evaluate


def pure_control(evaluate, cards, shifts, parts, key, index):
    """An exact single-ingredient reference, with no minor dosing or pair interaction."""
    trials = []
    for i, row in enumerate(cards):
        for shift in shifts:
            value, *history = evaluate([key], [row[index]], [parts], shift, None)
            trials.append((value, i, shift, *history))
    value, i, shift, freeze, use, rate, trace = min(trials)
    return dict(component=key, minimum_incremental_front_J_m2=value,
                limiting_contact=dict(scenario_index=i, shift_K=shift, freeze_shift_K=freeze,
                                      use=use, rate=rate, sessions=trace))


def screen(components, scenarios, window_K, parts, bounds, tolerance_parts=0, shifts_K=(0.,),
           models=("ideal",), contact=None):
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
    evaluate = None
    if contact is not None:
        references = len(components)*len(cards)*len(shifts_K)
        evaluate = contact_model(window_K, shifts_K, cases+references, **contact)

    def composition(minors):
        return [parts - sum(minors), *minors]

    # Minimize over complete cases at each actual mass before sliding over nearby commands.
    heat, ideal, gain = {}, {}, {}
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
                    if evaluate is not None:
                        worst, *history = evaluate(components, solids, masses, shift, activities[j])
                        trial = (worst, *case, *history)
                        gain[point] = min(gain.get(point, trial), trial)

    def choice(table):
        return min(table, key=lambda p: (-table[p][0], p))

    heat = minima(heat, axes, d)
    if gain:
        gain = minima(gain, axes, d)

    def result(center):
        q, i, shift, point, j = heat[center]
        out = dict(command_parts=composition(center), minimum_sampled_J_g=q, limiting_scenario_index=i,
                   limiting_shift_K=shift, limiting_parts=composition(point), limiting_model_index=j)
        if gain:
            value, i, shift, point, j, freeze, use, rate, trace = gain[center]
            out.update(minimum_incremental_front_J_m2=value,
                       limiting_contact=dict(scenario_index=i, shift_K=shift, parts=composition(point),
                                             model_index=j, freeze_shift_K=freeze, use=use, rate=rate, sessions=trace))
        return out

    out = dict(colour="Estimated", admitted=False, grants=[], models=models, tolerance_parts=d,
               model="ideal liquid, pure crystals" if phases == [None] else "specified crystal models",
               candidates=candidates, scenarios=len(cards), offsets_per_candidate=(2*d+1)**len(bounds),
               components=components, parts=parts, window_K=window_K, shifts_K=shifts_K,
               objective="minimum_incremental_front_J_m2" if gain else "minimum_sampled_J_g",
               **result(choice(gain or heat)))
    if gain:
        controls = [pure_control(evaluate, cards, shifts_K, parts, key, k) for k, key in enumerate(components)]
        best = max(0., *(r["minimum_incremental_front_J_m2"] for r in controls))
        out.update(contact=contact, contact_end_s=contact["article"]["times_s"][-1],
                   equilibrium_choice=result(choice(heat)),
                   pure_controls=controls, margin_over_controls_J_m2=out["minimum_incremental_front_J_m2"]-best)
    if ideal:
        ideal = minima(ideal, axes, d)
        center = choice(ideal)
        out["ideal_choice"] = dict(**result(center), ideal_minimum_sampled_J_g=ideal[center][0])
    return out


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input")
    cli.add_argument("--activity", action="append", help="repeat for each phase model, ideal or a regular JSON file")
    cli.add_argument("--contact", nargs=2, metavar=("ARTICLE", "PROTOCOL"))
    cli.add_argument("--freeze-shift-K", type=float, action="append")
    cli.add_argument("--relaxation")
    cli.add_argument("--include-instant", action="store_true", help="also score the fast limit of --relaxation")
    args = cli.parse_args()
    read = m["read"]
    try:
        spec = read(args.input)
        if args.activity:
            check("models" not in spec, "supply phase models once")
            spec["models"] = ["ideal" if v == "ideal" else read(v) for v in args.activity]
        if args.contact:
            check("contact" not in spec, "supply contact conditions once")
            article, protocol = map(read, args.contact)
            spec["contact"] = dict(article=article, protocol=protocol, freeze_shifts_K=args.freeze_shift_K or [0.],
                                   relaxation=m["read_optional"](args.relaxation), include_instant=args.include_instant)
        else:
            check(args.freeze_shift_K is None and args.relaxation is None and not args.include_instant,
                  "these options need --contact")
        print(json.dumps(screen(**spec), allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, AttributeError, ValueError, IndexError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE", reason=str(err),
                              admitted=False, grants=[],
                              repair="Check mass bounds and pure cards. Measure phase fractions at ambiguous "
                                     "endpoints and contact heat over repeated uses, or reduce the search.")))
        raise SystemExit(2) from err
