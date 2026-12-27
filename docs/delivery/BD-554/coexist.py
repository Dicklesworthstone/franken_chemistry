"""Off-graph equilibrium heat for a recipe, optionally with joint balance samples."""
import argparse
from itertools import permutations
import json
from math import fsum, isfinite, log
from pathlib import Path
import runpy

HERE = Path(__file__).parent
melt = runpy.run_path(str(HERE / "melt_window.py"))
mix = runpy.run_path(str(HERE / "mixing.py"))
check, dot, R = mix["check"], mix["dot"], mix["R"]
read, read_optional = melt["read"], melt["read_optional"]
Regular = runpy.run_path(str(HERE / "regular.py"))["Regular"]


def regular_pairs(activity):
    check(isinstance(activity, dict) and activity.keys() == {"model", "source", "pairs"}
          and activity["model"] == "regular" and isinstance(activity["source"], str)
          and activity["source"].strip() and isinstance(activity["pairs"], list)
          and 1 <= len(activity["pairs"]) <= 64, "supply regular interaction pairs and source")
    pairs = {}
    for pair in activity["pairs"]:
        check(isinstance(pair, dict) and pair.keys() == {"ingredients", "solid_J_mol", "liquid_J_mol"},
              "expected both regular phase interactions")
        ids = pair["ingredients"]
        check(isinstance(ids, list) and len(ids) == 2
              and all(isinstance(v, str) and v.strip() for v in ids)
              and ids[0] != ids[1] and frozenset(ids) not in pairs, "invalid or duplicate regular pair")
        pairs[frozenset(ids)] = Regular(pair["solid_J_mol"], pair["liquid_J_mol"])
    return pairs


def phase_model(activity, keys):
    """Bind pair interactions to ingredient identities, independent of slot order."""
    if activity is None:
        return None
    check(isinstance(activity, dict), "expected phase model object")
    if activity.get("model") != "regular":
        return mix["Mixture"]([activity["counts"][k] for k in keys], activity["subgroups"],
                              activity["interaction_K"], model=activity["model"])
    pairs = regular_pairs(activity)
    if len(keys) == 1:
        # A retained subset of a premix can leave one pure component.
        return None
    check(len(keys) == 2 and frozenset(keys) in pairs, "need a regular pair for each binary compartment")
    return pairs[frozenset(keys)]


def diagram(cards, activity, cold, hot, fractions):
    """Direct equilibrium sweep, without fabricating a commanded or weighed recipe."""
    models = regular_pairs(activity)
    check(0 < cold < hot and isfinite(hot) and 1 <= len(fractions)*len(models) <= 4096
          and all(type(x) in (float, int) and isfinite(x) and 0 <= x <= 1 for x in fractions),
          "expected increasing kelvin and 1 to 4096 pair/composition points in [0,1]")
    curves = []
    for pair in activity["pairs"]:
        ids = pair["ingredients"]
        solids = [melt["Solid"](**cards[k]) for k in ids]
        model = models[frozenset(ids)]
        points = []
        for x in fractions:
            if x in (0, 1):
                pure = solids[0 if x else 1]
                t = pure.tm_K if cold <= pure.tm_K <= hot else None
                jump = pure.fusion_J_mol/pure.g_mol if t is not None else None
                points.append(dict(x_first=x, solidus_K=t, liquidus_K=t, onset_jump_J_g=jump))
                continue
            feed = model.bind(solids, [x*solids[0].g_mol, (1-x)*solids[1].g_mol])
            bounds = feed.transitions(cold, hot)
            jump = None
            if bounds["solidus_K"] is not None:
                state = feed.at(bounds["solidus_K"])
                jump = state.report("upper")["excess_J_g"] - state.report("lower")["excess_J_g"]
                check(jump >= 0, "negative transition enthalpy")
            points.append(dict(x_first=x, onset_jump_J_g=jump, **bounds))
        curves.append(dict(ingredients=ids, points=points))
    return dict(colour="Estimated", admitted=False, grants=[], interactions=activity,
                window_K=[cold, hot], curves=curves)


def grid(n, steps):
    if n == 1:
        yield (1.,)
    elif n == 2:
        for i in range(steps + 1):
            yield (i / steps, (steps - i) / steps)
    else:
        for i in range(steps + 1):
            for j in range(steps - i + 1):
                yield (i / steps, j / steps, (steps - i - j) / steps)


def binary_minimum(target, prices, x):
    """Lower convex chain and its supporting line at a specified composition."""
    import numpy as np

    chain = []
    for k in sorted(range(len(x)), key=lambda i: (x[i], prices[i])):
        if chain and x[chain[-1]] == x[k]:
            continue
        while len(chain) >= 2:
            a, b = chain[-2:]
            if (prices[b] - prices[a]) * (x[k] - x[b]) < (prices[k] - prices[b]) * (x[b] - x[a]):
                break
            chain.pop()
        chain.append(k)
    check(x[chain[0]] <= target <= x[chain[-1]], "feed outside phase hull")
    weights = np.zeros(len(x))
    if len(chain) == 1:
        weights[chain[0]] = 1.
        return weights, prices - prices[chain[0]]
    j = next(i for i in range(1, len(chain)) if x[chain[i]] >= target)
    a, b = chain[j-1:j+1]
    slope = (prices[b] - prices[a]) / (x[b] - x[a])
    weights[b] = (target - x[a]) / (x[b] - x[a])
    weights[a] = 1 - weights[b]
    return weights, prices - prices[a] - (x - x[a]) * slope


def hull(z, mw, liquid, steps, crystals=True):
    """Minimize Gibbs energy per mole of feed over phase amounts on a refined mesh."""
    import numpy as np

    n = len(z)
    # Each column consumes a mole of constituent molecules. Separate crystals
    # have zero G and H by convention at this T. No limit of one liquid phase.
    columns = [(x, 0., 0., 0.) for x in grid(n, 1)] if crystals else []
    start = len(columns)
    seen = set()

    def add(x):
        if x not in seen:
            seen.add(x)
            g, h = liquid(x)
            check(isfinite(g) and isfinite(h), "nonfinite liquid property")
            columns.append((x, g, h, dot(mw, x)))

    for x in grid(n, steps):
        add(x)
    add(tuple(z))

    def solve(cost, a):
        if n <= 2:
            return (*binary_minimum(z[0], np.asarray(cost), a[0]), None)
        from scipy.optimize import linprog

        result = linprog(cost, A_eq=a, b_eq=z, method="highs-ds",
                         options={"primal_feasibility_tolerance": 1e-9,
                                  "dual_feasibility_tolerance": 1e-8})
        check(result.success and np.min(result.x) >= -1e-9
              and np.max(abs(a @ result.x - z)) < 1e-8, "phase balance unresolved")
        dual = result.eqlin.marginals
        return result.x, np.asarray(cost) - dual @ a, dual

    depth = 0
    for _ in range(128):
        facts, g, h, grams = zip(*columns)
        a = np.asarray(facts).T
        weights, gap, dual = solve(g, a)
        check(min(gap) >= -1e-6 and np.max(abs(a @ weights - z)) < 1e-8, "unstable phase selection")
        if n == 1 or depth == 15:
            break
        # Also refine the most competitive absent liquid, e.g. just below
        # a eutectic where an initial coarse mesh can miss the first melt.
        active = {k for k in range(start, len(columns)) if weights[k] > 1e-10}
        best = start + int(np.argmin(gap[start:]))
        active.add(best)
        step = 1 / (steps * 2**(depth + 1))
        before = len(columns)
        for k in sorted(active):
            for i, j in permutations(range(n), 2):
                y = list(facts[k])
                if y[i] >= step:
                    y[i] -= step
                    y[j] += step
                    add(tuple(y))
        # One move per scale can exhaust the remaining travel before the
        # tangent is reached. Walk at the current resolution while a new
        # column improves on the best liquid's reduced cost.
        if n == 3 and len(columns) > before:
            if min(cost - dot(y, dual) for y, cost, _, _ in columns[before:]) < gap[best] - 1e-8:
                continue
        depth += 1
    else:
        raise ValueError("unresolved phase refinement")

    mass = dot(z, mw)
    # A unique minimum free energy need not determine an enthalpy. Check
    # other combinations on the same supporting plane, including pure melts.
    tight = (gap <= 5e-7) | (weights > 1e-10)
    for values, limit in ((h, .25), (grams, .002)):
        v = np.asarray(values)[tight] / mass
        width = dot(v, solve(-v, a[:, tight])[0] - solve(v, a[:, tight])[0])
        check(-1e-6 <= width <= limit, "ambiguous coexistence at endpoint")
    fraction = dot(weights, grams) / mass
    check(-1e-8 <= fraction <= 1 + 1e-8, "liquid mass did not close")
    return dict(excess_J_g=dot(weights, h) / mass, liquid_mass_fraction=min(1., max(0., fraction)),
                gibbs_J_mol=dot(weights, g),
                phases=[dict(kind="liquid" if grams[i] else "crystal", mole_share=float(v), x=facts[i])
                        for i, v in enumerate(weights) if v > 1e-10])


def liquid_split(x, temperature_K, activity):
    """Binary liquid tie line. Affine pure-liquid terms cancel at fixed inventory."""
    mix["simplex"](x)
    check(len(x) == 2 and min(x) > 1e-7, "expected a binary feed away from trace limits")
    properties = mix["Mixture"](**activity).at(temperature_K)

    def liquid(y):
        ge, he, _ = properties(y)
        return R * temperature_K * fsum(v * log(v) for v in y if v) + ge, he

    def endpoints(steps):
        state = hull(x, [1., 1.], liquid, steps, crystals=False)
        return sorted(state["phases"], key=lambda phase: phase["x"][0])

    coarse, fine = endpoints(32), endpoints(63)
    check(len(coarse) == len(fine) and all(abs(p["x"][0] - q["x"][0]) <= 1e-4
          for p, q in zip(coarse, fine)), "unresolved liquid tie line")
    return dict(colour="Estimated", admitted=False, grants=[], phases=fine)


def partition(solids, grams, t, model=None):
    check(1 <= len(solids) == len(grams) <= 3 and all(isfinite(g) and g > 0 for g in grams)
          and isfinite(t) and t > 0, "expected 1 to 3 components, positive grams and kelvin")
    if isinstance(model, Regular):
        return model.bind(solids, grams).at(t).report()
    mw = [s.g_mol for s in solids]
    amounts = [g / w for g, w in zip(grams, mw)]
    total = fsum(amounts)
    z = [v / total for v in amounts]
    check(min(z) > 1e-7, "trace species unresolved")
    saturation, heat = zip(*(s.fusion(t) for s in solids))
    properties = model.at(t) if model is not None else None

    def liquid(x):
        ge, he, _ = properties(x) if properties else (0., 0., 0.)
        ideal = fsum(y * log(y) for y in x if y)
        return R * t * (ideal - dot(x, saturation)) + ge, dot(x, heat) + he

    coarse, fine = (hull(z, mw, liquid, k) for k in (16, 31))
    for key, limit in (("excess_J_g", .05), ("liquid_mass_fraction", .0005), ("gibbs_J_mol", .001)):
        error = abs(coarse[key] - fine[key])
        check(error <= limit, f"mesh disagreement in {key}")
        fine[key + "_mesh_difference"] = error
    return fine


def samples(receipt, record, amounts):
    """Every row must be one complete, identified draw from the same declared support."""
    source = receipt["source"]
    digest = receipt["weighing_record_blake3"]
    rows = receipt["reports"]
    check(receipt["origin"] in ("batch_record", "illustrative")
          and isinstance(source, str) and source.strip() and isinstance(rows, list)
          and 1 <= len(rows) <= 64 and isinstance(digest, str) and len(digest) == 64
          and all(ch in "0123456789abcdef" for ch in digest), "expected sourced joint reports")
    draws = {}
    for row in rows:
        masses = melt["selected_feed"](record, row, amounts)
        label = row["balance_point"]["source"]
        check(label.strip() == label and label not in draws and label != "modeled-window-extreme",
              "expected a distinct sourced conditional sample per report")
        check(all(isinstance(v, str) and v.strip() for v in (row["source"], row["calibration"]["source"]))
              and row["weighing_record_blake3"] == digest and row["origin"] == receipt["origin"]
              and row.get("article") == rows[0].get("article")
              and all(row[key] == rows[0][key] for key in ("source", "calibration", "slots")),
              "mixed weighing records")
        draws[label] = masses
    return draws


def simulate(record, cards, cold, hot, activity=None, sample=None):
    check(isfinite(cold) and isfinite(hot) and 0 < cold < hot, "expected increasing kelvin endpoints")
    amounts, groups, cells, species = melt["prepare"](record, cards)
    check(len(cells) <= 8, "at most eight isolated compartments")
    phases = []
    for cell in cells:
        keys = [species[indices[0]] for _, indices in cell]
        phases.append((keys, phase_model(activity, keys), cell))

    def state(weights, t):
        parts = []
        for keys, model, cell in phases:
            mass = [fsum(weights[j] for j in indices) for _, indices in cell]
            result = partition([s for s, _ in cell], mass, t, model)
            parts.append(dict(ingredients=keys, mass_g=fsum(mass), **result))
        totals = {k: fsum(p["mass_g"] * p[k] for p in parts) / fsum(weights)
                  for k in ("excess_J_g", "liquid_mass_fraction")}
        return dict(K=t, cells=parts, **totals)

    def evaluate(weights):
        low, high = (state(weights, t) for t in (cold, hot))
        result = dict(cold=low, hot=high, window_J_g=high["excess_J_g"] - low["excess_J_g"])
        if activity is not None and activity["model"] == "regular":
            result["transitions_in_window"] = []
            for keys, model, cell in phases:
                if model is None:
                    t = cell[0][0].tm_K
                    bounds = dict.fromkeys(("solidus_K", "liquidus_K"), t if cold <= t <= hot else None)
                else:
                    mass = [fsum(weights[j] for j in indices) for _, indices in cell]
                    feed = model.bind([s for s, _ in cell], mass)
                    bounds = feed.transitions(cold, hot)
                result["transitions_in_window"].append(dict(ingredients=keys, **bounds))
        return result

    draws = samples(sample, record, amounts) if sample is not None else {}
    result = dict(colour="Estimated", admitted=False, grants=[], formulation_id=record["formulation_id"],
                  recipe_blake3=record["input"]["document_blake3"], compartments=groups,
                  liquid_model=activity["model"] if activity is not None else "ideal",
                  reference="separate pure crystals at each endpoint",
                  command=evaluate(list(map(float, amounts.values()))))
    if activity is not None and activity["model"] == "regular":
        result.update(solid_model="regular", interactions=activity)
    if draws:
        reports = {k: evaluate(weights) for k, weights in draws.items()}
        values = [r["window_J_g"] for r in reports.values()]
        result["sample"] = dict(source=sample["source"], origin=sample["origin"],
                                weighing_record_blake3=sample["weighing_record_blake3"], draws=reports,
                                sample_mean_J_g=fsum(values) / len(values),
                                sample_range_J_g=[min(values), max(values)])
    return result


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    modes = cli.add_subparsers(dest="mode", required=True)
    modes.add_parser("split", help="Binary liquid equilibrium").add_argument("input")
    sweep = modes.add_parser("diagram", help="Regular binary melting onset, completion and onset jump")
    sweep.add_argument("pure_cards")
    sweep.add_argument("interactions")
    sweep.add_argument("cold_K", type=float)
    sweep.add_argument("hot_K", type=float)
    sweep.add_argument("x_first", nargs="+", type=float, help="Mole fractions of each pair's first ingredient")
    window = modes.add_parser("window", help="Melt interval for a compiled recipe")
    window.add_argument("recipe_report")
    window.add_argument("pure_cards")
    window.add_argument("cold_K", type=float)
    window.add_argument("hot_K", type=float)
    window.add_argument("--activity", help="Original or Dortmund liquid groups, or regular solid/liquid pairs")
    window.add_argument("--sample", help="Joint sample of complete weighing reports, or - for stdin")
    args = cli.parse_args()
    try:
        if args.mode == "split":
            result = liquid_split(**read(args.input))
        elif args.mode == "diagram":
            result = diagram(read(args.pure_cards), read(args.interactions), args.cold_K, args.hot_K, args.x_first)
        else:
            issued = runpy.run_path(str(HERE / "issued.py"))["issued"]
            result = simulate(issued(read(args.recipe_report), "recipe"), read(args.pure_cards), args.cold_K,
                              args.hot_K, read_optional(args.activity),
                              issued(melt["read_observations"](args.sample), "sample"))
        print(json.dumps(result, allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, AttributeError, ValueError, ImportError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE", admitted=False,
                              grants=[], reason=str(err),
                              repair="Check recipe, sample, DSC and phase interaction data. Measure phase "
                                     "fractions and blend enthalpies at unresolved endpoints.")))
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
