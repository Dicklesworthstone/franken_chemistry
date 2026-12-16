"""Retest the exposed lattice study without using a colder crystal assignment."""
from fractions import Fraction
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lab-notebook/thermal-memory/extension"))
import lattice_score as study
from thermal_equilibrium import outward


def interval(value, radius):
    center = Fraction(str(value))
    return [outward(center-radius,True), outward(center+radius,False)]


def enumerate_conflicts(rows):
    """Independent all-pairs check. Retain a second result with strictly disjoint temperatures."""
    bounds = []
    for r in rows:
        lo,hi = map(Fraction,r["x_first"])
        a,b = r["pair"]
        bounds.append({a:(lo,hi), b:(1-hi,1-lo)})
    inclusive, separated = set(), {}
    for i, warm in enumerate(rows):
        keys = [warm["last_solid"]] if "last_solid" in warm else warm["pair"]
        ratios = []
        for key in keys:
            rich = bounds[i][key][1]
            cold = [(bounds[j][key][0]/rich, warm["temperature_K"][0] > r["temperature_K"][1])
                    for j,r in enumerate(rows) if j != i and key in bounds[j]
                    and r["temperature_K"][1] <= warm["temperature_K"][0] and bounds[j][key][0] >= rich]
            if not any(r > 1 or gap for r,gap in cold):
                break
            ratios.append(max((r for r,gap in cold if gap),default=0))
        else:
            inclusive.add(i)
            if min(ratios):
                separated[i] = outward(min(ratios),True)
    return inclusive, separated


def screen(pressure, entries, use_assignment):
    rows, labels = [], []
    for label, solid, row in entries:
        labels.append(label)
        rows.append(dict(row, last_solid=solid) if use_assignment else row)
    out = study.trial.thermal.estimate(dict(operation="liquidus_transfer", inputs=dict(
        pressure_Pa=pressure, observations=rows)))
    assert not out["admitted"] and not out["grants"]
    assert out["readings"] == len(entries) and out["assigned"] == (len(entries) if use_assignment else 0)
    hits = out["ideal"]["conflicts"]
    assert bool(hits) == out["ideal"]["excluded"]
    inclusive, separated = enumerate_conflicts(rows)
    assert inclusive == {hit["warmer_index"] for hit in hits}
    for hit in hits:
        i = hit.pop("warmer_index")
        hit["warmer"] = labels[i]
        hit["disjoint_ratio_lower"] = separated.get(i)
        for blocker in hit["blockers"].values():
            blocker["colder"] = labels[blocker.pop("colder_index")]
    return hits


def compare(doc, pairs, pressure, radius):
    groups = {g["nPureOrMixtureDataNumber"]:g for g in doc["PureOrMixtureData"]}
    entries, separate = [], []
    for pair in pairs:
        observations = []
        for r in pair["rows"]:
            if r["endpoint"]:
                continue
            group = groups[r["group"]]
            temperature = study.checked_value(group, group["NumValues"][r["index"]])
            lo,hi = interval(r["x_first"],radius)
            row = dict(pair=pair["pair"], x_first=[max(0,lo),min(1,hi)], pressure_Pa=pressure,
                       temperature_K=interval(temperature,3))
            observations.append(([r["group"],r["index"]+1],r["assigned"],row))
        entries.extend(observations)
        separate.append(dict(pair=pair["pair"], unassigned=screen(pressure,observations,False),
                             assigned=screen(pressure,observations,True)))
    return dict(pressure_Pa=pressure, readings=len(entries), individual=separate,
                unassigned=screen(pressure,entries,False), assigned=screen(pressure,entries,True))


def replay():
    # Reconstruct the original masked design, predictions and failed score before
    # the new diagnostic. No crystal labels or pure inputs enter the unknown arm.
    original = study.run()
    assert not original["screen_passed"] and not original["admitted"] and not original["grants"]
    reports = {}
    for doi, doc in study.trial.read_sources().items():
        pairs = [p for p in original["pairs"] if p["doi"] == doi]
        pressure = study.trial.SOURCES[doi][2]*1000
        reports[doi] = dict(nominal=compare(doc,pairs,pressure,0),
                            stress=compare(doc,pairs,pressure,Fraction(1,20)))
    assert sum(r["nominal"]["readings"] for r in reports.values()) == 346
    return study.trial.model.report(post_reveal=True, independent_custody_verified=False,
        original_screen_passed=original["screen_passed"], forecast_sha256=study.FORECAST,
        original_assigned_comparison=original["post_reveal"]["activity_order"], studies=reports,
        basis="Interior rows only. Indices are group and one-based row. Ideal liquid, stable pure "
              "phases, positive fusion heat. Separate studies. Each temperature varies by 3 K. "
              "Stress permits 0.05 in each mole fraction. Only the warmer assignment is used "
              "in each assigned comparison. No experiment or validation.")


if __name__ == "__main__":
    print(json.dumps(replay(), allow_nan=False, sort_keys=True, indent=1))
