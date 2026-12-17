"""Reproduce the masked solubility forecasts before reading the target temperatures."""
from collections import Counter
from hashlib import sha256
from math import log
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_trial as plan
from solvent_trial import activity, trial
from thermal_estimates import DomainError, R, check, report

INPUTS = "b43bac830c0b2bee5f8fbfd72b65465d7d07bbeb760021246f39003c66183541"
PRIMARY = "a9de10b45ab82b786ccc6b40279b7fd5c33f0fd6d0341dd31a3b0f5bae6b34e9"


def locked(data, digest):
    actual = sha256(trial.encode(data)).hexdigest()
    check(actual == digest, f"masked study lock mismatch (expected SHA-256 {digest}, got {actual})",
          "Use the original inputs, ordering, parameters and forecast rules.")
    return data


def secondary(inputs):
    card = inputs["card"]
    rows = []
    for n, x in inputs["conditions"]:
        pair, counts = plan.system(n)
        try:
            result = activity.solute_saturation(pair, 101000, x, card["tm"], card["h"], [150, card["tm"]],
                                                counts=counts, parameters=inputs["parameters"],
                                                liquid_scope="at_saturation")
            rows.append(dict(key=[n, x], K=round(result["saturation_K"], 8)))
        except DomainError as error:
            rows.append(dict(key=[n, x], refusal=error.detail))
    return report(predictions=rows, basis="Secondary only. Require a supporting tangent at saturation.")


SECONDARY = "3b9e2256a8ae96aaad047da6dfe8378bfe478a9b1f156e6fd0a3009330ccef72"


def metrics(rows, arm):
    valid = [(r, r["K"][arm]-r["target"]) for r in rows if arm in r["K"]]
    errors = [e for _, e in valid]
    return dict(n=len(rows), predicted=len(valid), within_3_K=sum(abs(e) <= 3 for e in errors),
                in_band=sum(r["band"][0] <= r["K"][arm] <= r["band"][1] for r, _ in valid),
                refusals=dict(Counter(r["refusals"][arm]["cause"] for r in rows if arm not in r["K"])),
                covered_MAE_K=mean(map(abs, errors)) if errors else None,
                covered_bias_K=mean(errors) if errors else None, covered_max_K=max(map(abs, errors), default=None))


def summarize(rows):
    scores = {}
    for arm in (*plan.ARMS, "secondary"):
        by = {plan.SPECIES[n-1][0]: metrics([r for r in rows if r["group"] == n], arm)
              for n in plan.SIZES}
        s = metrics(rows, arm)
        complete = s["predicted"] == s["n"] == sum(plan.SIZES.values())
        s["equal_solvent_MAE_K"] = mean(v["covered_MAE_K"] for v in by.values()) if complete else None
        if arm in ("unifac", "secondary"):
            s["passed"] = (complete and s["covered_MAE_K"] <= 3 and s["within_3_K"] >= 70
                           and all(s[k] < scores["ideal"][k] for k in ("covered_MAE_K", "equal_solvent_MAE_K")))
        scores[arm] = dict(s, by_solvent=by)
    return scores


def common_bath(rows, t, parameters):
    """Under positive partial fusion heat, cold rows bound ln(a_sat) below, warm rows above."""
    limits = {k: ([], []) for k in ("ideal", "sites", "unifac")}
    unsupported = Counter()
    ranks = Counter()
    for row in rows:
        n, x = row["group"], row["x"]
        ranks[n] += 1
        lo, hi = row["band"]
        if lo <= t <= hi:
            continue
        pair, counts = plan.system(n)
        groups, bulk = activity.group_models(pair, counts, parameters)
        sites = trial.Sites([dict(sites=plan.SPECIES[i][2]) for i in (1, n-1)])
        z = [x, 1-x]
        try:
            activity.check_binary_tangent(x, groups, t, bulk.at(t))
        except DomainError as error:
            unsupported[str(error)] += 1
        # Evaluate the homogeneous equations also where they are physically
        # suspect. Count that premise failure separately. Never drop those rows.
        for key, model in (("ideal", None), ("sites", sites), ("unifac", groups)):
            a = log(x)+(model.log_gamma(z, t)[0] if model else 0.)
            limits[key][int(lo > t)].append((a, pair[1], ranks[n]))

    def compare(cold, warm):
        result = dict(cold=len(cold), warm=len(warm), compatible=None)
        if cold and warm:
            lower, upper = max(cold), min(warm)
            delta = lower[0]-upper[0]
            result.update(compatible=delta < 0, lower_witness=lower[1:], upper_witness=upper[1:],
                          log_activity_overlap=-delta, conflict_J_mol=R*t*max(0., delta))
        return result

    return dict(T_K=t, unifac_support_failures=dict(unsupported),
                bounds={k: compare(*v) for k, v in limits.items()})


def score():
    doc = plan.paper(plan.DOI, plan.SOURCE)
    inputs = locked(plan.project(plan.mask(doc)), INPUTS)
    primary = locked(plan.predict(inputs), PRIMARY)
    extra = locked(secondary(inputs), SECONDARY)
    rows = []
    for ((n, x), (group, point)), first, second in zip(plan.rows(doc).items(), primary["predictions"],
                                                       extra["predictions"], strict=True):
        check(first["key"] == second["key"] == [n, x], "changed forecast axis")
        estimates, refusals = first["K"].copy(), first["refusals"].copy()
        if "K" in second:
            estimates["secondary"] = second["K"]
        else:
            refusals["secondary"] = second["refusal"]
        check(estimates.keys().isdisjoint(refusals) and estimates.keys() | refusals.keys()
              == {*plan.ARMS, "secondary"}, "incomplete comparison")
        rows.append(dict(group=n, x=x, target=trial.value(group, point), band=plan.physics.band(group, point),
                         K=estimates, refusals=refusals))
    return report(source=plan.DOI, projection_sha256=INPUTS, forecast_sha256=PRIMARY,
                  secondary_sha256=SECONDARY, scores=summarize(rows),
                  baths=[common_bath(rows, t, inputs["parameters"]) for t in (300, 310, 320)],
                  basis="Local historical comparison. Positive partial fusion heat, homogeneous liquid, "
                        "one common solute solid per bath and exact compositions assumed. Witness ranks "
                        "start at one in increasing solute fraction. No validation or independent custody.")


def order():
    """Post-reveal only. Allow any common positive-heat pure fusion law."""
    from fractions import Fraction

    doc = plan.paper(plan.DOI, plan.SOURCE)
    inputs = locked(plan.project(plan.mask(doc)), INPUTS)
    counts = {name: groups for name, _, _, groups in plan.SPECIES.values()}

    def bounds(lo, hi, margin):
        return activity._out((Fraction(lo)-margin, Fraction(hi)+margin))

    def scenario(stress):
        rows = []
        for (group, x), (g, p) in plan.rows(doc).items():
            variable, = g["Variable"]
            item, = p["VariableValue"]
            check(variable["VariableID"]["RegNum"]["nOrgNum"] == 1 and float(item["nVarValue"]) == x,
                  "expected solute mole fraction")
            value, = p["PropertyValue"]
            temp = value["nPropValue"]
            window = plan.physics.band(g, p) if stress else (temp, temp)
            rows.append(dict(solvent=plan.SPECIES[group-1][0], temperature_K=bounds(*window, 3),
                             x_solute=bounds(item["nVarValue"], item["nVarValue"], Fraction(int(stress), 1000))))
        results = {}
        for arm, params in (("ideal", {}), ("unifac", dict(counts=counts, parameters=inputs["parameters"]))):
            result = activity.solute_order("naphthalene", 101000, rows, **params)
            results[arm] = {k: result[k] for k in ("rows", "maximum_possible_hits_upper_bound",
                                                   "minimum_misses_lower_bound", "conflicting_chains")}
        return results

    return report(source=plan.DOI, projection_sha256=INPUTS, nominal=scenario(False), stress=scenario(True),
                  basis="Post-reveal diagnostic. Allow 3 K in each direction. Stress adds the expanded "
                        "temperature band and an assumed absolute 0.001 mole fraction allowance. Zero-based "
                        "row indices in projection order. One common pure solid, positive fusion heat.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "extra":
        result = secondary(locked(trial.melt_window.document(sys.stdin), INPUTS))
    elif mode == "score":
        result = score()
    elif mode == "order":
        result = order()
    else:
        raise SystemExit("expected extra, score or order")
    sys.stdout.buffer.write(trial.encode(result))
