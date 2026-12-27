"""Free-edge dimensions and mass collected on matched sister cuts above the end of melting.

This optional measurement is attached by contact_balance.py. The collector
blank, sensitivity and recovery fraction are common to both cuts.
"""
from fractions import Fraction as F
from itertools import product

GUIDE = "Use HOT_SHAPE.md and hot-shape.json. Supply a free-edge hold and matched collector controls."
HOT = ("Record the upper end of the melting interval and the coldest part of the cut throughout a hotter "
       "hold. A thermostat setting or the first touch temperature is insufficient.")
CONTROL = ("Repeat a blank and a known recovery dose over the same collection path. Resolve the blank, "
           "the positive collected dose, the balance gain and any mass losses from the collector.")


def deformation(before, hot):
    """Signed percent change at each gauge and sharp largest absolute change."""
    changes, deviations = [], []
    for (u, v), (a, b) in zip(before, hot, strict=True):
        lo, hi = 100*(a/v - 1), 100*(b/u - 1)
        changes.append((lo, hi))
        deviations.append((max(F(0), lo, -hi), max(-lo, hi)))
    worst = tuple(map(max, zip(*deviations, strict=True)))
    return changes, worst


def collection(gain, dose, blank, spiked, reference, candidate):
    """Project two releases jointly using the same blank and recovery control.

    Changes are indicated mg. At a fixed blank b, mass per indicated mg
    x = dose/(spiked-b) = gain/recovery. Restrict recovery to (0, 1] and
    each true release to be nonnegative.
    """
    g, h = gain
    m, n = dose
    c, d = spiked
    low = max(blank[0], c-n/g)
    high = min(blank[1], reference[1], candidate[1])
    if c <= blank[1] or low > high:
        return None

    # At either limit on x each extreme release or difference is affine
    # or linear-fractional in b between these changes of active bound.
    knots = {low, high}
    for point in (d-m/g, reference[0], candidate[0]):
        if low < point < high:
            knots.add(point)
    rows = []
    for b in sorted(knots):
        for x in (max(g, m/(d-b)), n/(c-b)):
            used = max(m, x*(c-b))
            factor = min(h, x)
            for r, s in product((max(b, reference[0]), reference[1]), (max(b, candidate[0]), candidate[1])):
                rows.append(dict(reference=x*(r-b), candidate=x*(s-b), candidate_minus_reference=x*(s-r),
                                 recovery=factor/x, gain=factor, dose_mg=used, spiked_change_mg=b+used/x,
                                 blank_change_mg=b, reference_change_mg=r, candidate_change_mg=s))
    result = {}
    for field in ("reference", "candidate", "candidate_minus_reference"):
        a, b = (op(rows, key=lambda row: row[field]) for op in (min, max))
        result[field] = dict(release_mg=(a[field], b[field]), low_example=a, high_example=b)
    result["bounds_restricted"] = (h*(d-blank[0]) > m or min(candidate[0], reference[0]) < blank[1])
    result["blank_change_mg"] = low, high
    return result


def limit(interval, target, *, minimum=False):
    low, high = interval
    if minimum:
        return "inside" if low > target else "outside" if high < target else "unresolved"
    return "inside" if high < target else "outside" if low > target else "unresolved"


def trial_limits(touch, limits):
    plate = touch["plate"]
    plate["check"](isinstance(limits, (list, tuple)) and len(limits) == 3,
                   "Give all three limits with the hot hold", plate["SCHEMA"], GUIDE)
    values = tuple(map(plate["number"], limits))
    plate["check"](min(values) >= 0, "Trial limits must be nonnegative", plate["DOMAIN"], GUIDE)
    return values


def prepare(touch, data):
    """Check all hot measurements that can be decided before the heat record arrives."""
    plate = touch["plate"]
    number, pair, positive = (plate[k] for k in ("number", "bounds", "positive"))
    named = touch["named"]

    def check(condition, why, code=plate["DOMAIN"], action=GUIDE):
        plate["check"](condition, why, code, action)

    def fields(row, names):
        check(isinstance(row, dict) and row.keys() == set(names.split()),
              f"Expected exactly these fields · {names}", plate["SCHEMA"])

    def masses(rows):
        check(isinstance(rows, list) and len(rows) == 2, "Give the initial and final pad masses")
        first, last = map(pair, rows)
        check(min(first[0], last[0]) > 0, "Give the gross mass in mg at both weighings")
        return plate["difference"](last, first)

    fields(data, "schema origin source balance_sha256 hold_s mounting temperature_basis geometry height_points "
           "collector reference candidate")
    check(data["schema"] == "fchem.hot-shape.v1" and named(data["source"]) and named(data["geometry"]),
          "Identify the warm trial and dimension measurements", plate["SCHEMA"])
    check(data["origin"] in ("synthetic", "reported") and plate["digest_id"](data["balance_sha256"]),
          "Identify the original heat balance and its origin", plate["POOLED"])
    check(data["mounting"] == "flat-base-free-edges-self-weight" and number(data["hold_s"]) > 0
          and data["temperature_basis"] == "whole-cut-throughout-hold",
          "State an unconfined hot hold under self-weight on a flat base", plate["AXIS"], HOT)
    points = data["height_points"]
    check(isinstance(points, list) and 1 <= len(points) <= 64 and all(map(named, points))
          and len(set(points)) == len(points), "Name 1 to 64 distinct positions for thickness", plate["AXIS"])
    gauges = ["length", "width", *("height at "+p for p in points)]
    coupon_key = plate["coupon_key"]
    cuts, samples = set(), {}
    for role in plate["ROLES"]:
        cut = data[role]
        fields(cut, "coupon contact_coupon material state temperature_source end_of_melting_K hold_K "
              "before_mm hot_mm collector_mg")
        key = coupon_key(cut["coupon"])
        check(key not in cuts and all(named(cut[k]) for k in ("contact_coupon", "state", "material")),
              "Name the contact and preparation and use a distinct sister cut", plate["POOLED"])
        cuts.add(key)
        last, hold = pair(cut["end_of_melting_K"]), pair(cut["hold_K"])
        check(named(cut["temperature_source"]) and 100 <= last[0] and last[1] < hold[0],
              "The cut may not have stayed above the end of melting", plate["DOMAIN"], HOT)
        before, hot = cut["before_mm"], cut["hot_mm"]
        check(all(isinstance(x, list) and len(x) == len(gauges) for x in (before, hot)),
              "Supply length, width and thickness at every point before and at the end of the hold", plate["AXIS"])
        before, hot = list(map(pair, before)), list(map(pair, hot))
        check(all(p[0] > 0 for p in before) and all(p[0] >= 0 for p in hot), "Invalid free dimensions in mm")
        changes, worst = deformation(before, hot)
        samples[role] = dict(coupon=cut["coupon"], contact_coupon=cut["contact_coupon"],
                             minimum_margin_K=hold[0]-last[1], signed_change_percent=changes,
                             largest_absolute_percent=worst, collector_change_mg=masses(cut["collector_mg"]))

    meter = data["collector"]
    fields(meter, "source recovery_basis spike_source dose_mg gain blank_mg spiked_mg")
    check(named(meter["source"]) and named(meter["spike_source"]) and meter["recovery_basis"] == "common",
          "Describe the shared balance, known dose and matched collection path", plate["AXIS"], CONTROL)
    collected = collection(positive(meter, "gain"), positive(meter, "dose_mg"),
                           masses(meter["blank_mg"]), masses(meter["spiked_mg"]),
                           *(samples[k]["collector_change_mg"] for k in plate["ROLES"]))
    check(collected is not None, "Unresolved recovery dose or no physical common collection setting",
          plate["DOMAIN"], CONTROL)
    return dict(record=data, gauges=gauges, samples=samples, collector=collected)


def match_balance(plate, data, digest, origin, coupons):
    plate["check"](data["origin"] == origin and data["balance_sha256"] == digest
                   and all(data[k]["contact_coupon"] == coupons[k] for k in plate["ROLES"]),
                   "Use the same two contacts and origin as the original heat balance", plate["POOLED"], GUIDE)


def match_plate(plate, data, original):
    key = plate["coupon_key"]
    cuts = {key(c) for k in plate["ROLES"] for c in original[k]["coupons"].values()}
    for role in plate["ROLES"]:
        cut, arm = data[role], original[role]
        plate["check"](data["origin"] == original["origin"] and key(cut["coupon"]) not in cuts
                       and cut["contact_coupon"] == arm["coupons"]["contact"]
                       and all(cut[k] == arm[k] for k in ("state", "material")),
                       "Match the contact and preparation and use a distinct sister cut", plate["POOLED"], GUIDE)


def assess(touch, prepared, report, original, limits):
    data, samples, collected = prepared["record"], prepared["samples"], prepared["collector"]
    plate = touch["plate"]
    match_plate(plate, data, original)
    match_balance(plate, data, report["input_sha256"], report["origin"],
                  {k: report["samples"][k]["coupon"] for k in plate["ROLES"]})
    trial = None
    if limits is not None:
        heat, change, release = limits
        trial = dict(min_front_J_m2=heat, max_change_percent=change, max_release_mg=release)
        for role, cut in samples.items():
            cut["comparison"] = dict(front=limit(report["samples"][role]["front_J_m2"], heat, minimum=True),
                                     shape=limit(cut["largest_absolute_percent"], change),
                                     release=limit(collected[role]["release_mg"], release))
    return dict(**prepared, trial=trial,
                scope="Hot sister cuts under self-weight. Dimensions only at the stated points and end of hold. "
                      "Release is total mass per cut assuming common recovery. No identification or lifetime rating.",
                next_action="Check the coldest region, edge collapse and pad recovery with matched blanks and doses. "
                            "Identify collected material independently.")


def display(result, describe):
    record = result["record"]
    collector = result["collector"]
    lines = [f"Hot hold · {record['hold_s']} s · free edges, self-weight"]
    if (limits := result["trial"]) is not None:
        lines.append(f"Trial · front ≥ {limits['min_front_J_m2']} J/m² · change ≤ {limits['max_change_percent']}% · "
                     f"release ≤ {limits['max_release_mg']} mg")
    for role, cut in result["samples"].items():
        values = cut["signed_change_percent"]
        i = max(range(len(values)), key=lambda j: max(map(abs, values[j])))
        lines.append(f"{cut['coupon']} with {cut['contact_coupon']} · at least {cut['minimum_margin_K']} K "
                     f"above end of melting · release {describe(collector[role]['release_mg'])} mg")
        lines.append(f"  Largest change {describe(cut['largest_absolute_percent'])}% · "
                     f"{result['gauges'][i]} {describe(values[i])}%")
        if "comparison" in cut:
            lines.append("  " + " · ".join(k+" "+v for k, v in cut["comparison"].items()))
    lines.append("Release, candidate minus reference · "
                 + describe(collector["candidate_minus_reference"]["release_mg"]) + " mg")
    if collector["bounds_restricted"]:
        lines.append("Some input combinations would require negative release or recovery above 100%. "
                     "The ranges include only physical combinations.")
    return lines + [result["scope"], result["next_action"]]
