"""Score only the five declared invariant groups. The replay never fits the forecast."""
import json
from math import inf, nextafter
from pathlib import Path
from statistics import mean, median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import alcohol_trial as trial
from thermal_estimates import bounded, report

ARTICLE = "j.fluid.2011.01.028"
SOURCE = "60ebbcf282954e1524140ad0e2e95cfbdb34987a84e485262abb29237810d281"
DESIGN = "74d1d563cc5f096f916b44d49607437e39a5052c92bd5387062357b3d6591e00"
FORECAST = "d796d5dcf6fd23b7c84e60137a073a27e35c781f521248bb134abf00df4af4d2"
CONTROL = "4131ba6cef537ad3c631f7ad581e1d2fd27408c3d40d78e09bbaf6a3bce3c619"
ARMS = ("crystal", "nearest", "card", "one", "group", "measured_T")


def locked():
    design = trial.project()
    assert trial.fingerprint(design) == DESIGN
    predicted = trial.forecast(design)
    assert trial.fingerprint(predicted) == FORECAST
    controls = trial.controls(design, predicted)
    assert trial.fingerprint(controls) == CONTROL
    return design["jobs"], predicted["jobs"], controls["temperatures_K"]


TRIPLE_COUNTS = {1:13, 3:20, 5:20, 7:20, 9:12}


def series(doc, *, triple, fractions_only=False):
    """Bind each fraction to its component before optionally reading a temperature."""
    assert doc["Citation"]["sDOI"] == "10.1016/" + ARTICLE
    _, known = trial.library()
    expected = {1: trial.OCTANOL} | {i: known[trial.alcohol(6+2*i)] for i in range(2, 7)}
    assert len(doc["Compound"]) == 6 and trial.identifiers(doc) == expected
    groups = {g["nPureOrMixtureDataNumber"]: g for g in doc["PureOrMixtureData"]}
    assert len(groups) == len(doc["PureOrMixtureData"]) == 10
    assert {i for i, g in groups.items() if trial.property_name(g) == "Eutectic temperature, K"} == {2,4,6,8,10}
    assert {i for i, g in groups.items() if trial.property_name(g) == "Triple point temperature, K"} == set(TRIPLE_COUNTS)
    result = {}
    for number, n, m, count in trial.SYSTEMS:
        if triple:
            number -= 1
            count = TRIPLE_COUNTS[number]
        group = groups[number]
        pair = (n//2-3, m//2-3)
        assert trial.component_ids(group) == pair and not group.get("Constraint")
        assert sorted(p["ePhase"] for p in group["PhaseID"]) == ["Crystal", "Crystal", "Liquid"]
        assert sorted(p["RegNum"]["nOrgNum"] for p in group["PhaseID"] if p["ePhase"] == "Crystal") == list(pair)
        var, = group["Variable"]
        assert var["VariableID"]["VariableType"]["eComponentComposition"] == "Mole fraction"
        assert var["VariableID"]["RegNum"]["nOrgNum"] == pair[0] and var["VarPhaseID"]["eVarPhase"] == "Liquid"
        prop, = group["Property"]
        assert prop["PropPhaseID"]["ePropPhase"] == "Liquid"
        assert prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["sMethodName"] == "DTA"
        rows = []
        for row in group["NumValues"]:
            x, = row["VariableValue"]
            assert x["nVarNumber"] == var["nVarNumber"] and bounded(x["nVarValue"], 0, 1)
            fraction = x["nVarValue"]
            if fractions_only:
                rows.append(fraction)
                continue
            entry, = row["PropertyValue"]
            assert entry["nPropNumber"] == prop["nPropNumber"]
            value, width = entry["nPropValue"], entry["CombinedUncertainty"]["nCombExpandUncertValue"]
            assert bounded(value, 150, 500) and bounded(width, 0, 100)
            rows.append((fraction, value, width))
        assert len(rows) == count
        result[str(number)] = sorted(rows)
    return result


def readings(doc):
    return {k:sorted((t,w) for _,t,w in rows) for k,rows in series(doc, triple=False).items()}


def metrics(errors):
    return dict(n=len(errors), mae_K=mean(map(abs, errors)), bias_K=mean(errors),
                worst_K=max(map(abs, errors)), within_3K=sum(abs(e) <= 3 for e in errors))


def score(predicted, controls, rows):
    expected = {str(g): count for g, _, _, count in trial.SYSTEMS}
    assert set(predicted) == set(rows) == set(controls) == set(expected)
    assert {k:len(v) for k,v in rows.items()} == expected
    results = {}
    for arm in ARMS:
        errors, pointwise = {}, []
        for k in expected:
            t = controls[k] if arm == "measured_T" else predicted[k]["temperatures_K"][arm]
            assert bounded(t, 1, 1000)
            ys = [value for value, _ in rows[k]]
            errors[k] = t - median(ys)
            pointwise.extend(t-y for y in ys)
        results[arm] = dict(pairs=metrics(list(errors.values())), errors_K=errors, rows=metrics(pointwise),
                            octanol=metrics([errors["2"], errors["4"]]))
    primary = results["crystal"]["pairs"]
    passed = (primary["n"] == 5 and primary["mae_K"] <= 3 and primary["within_3K"] >= 4
              and primary["mae_K"] < results["nearest"]["pairs"]["mae_K"])
    return dict(passed=passed, scores=results)


def inverse(jobs, predicted, rows, radius):
    targets = {}
    for k, job in jobs.items():
        target, partner = job["smiles"], job["partner_smiles"]
        c = predicted[k]["target_card"]
        args = targets.setdefault(target, dict(heat=c["fusion_J_mol"], tm=c["tm_K"], partners={}, observations=[]))
        assert args["heat"] == c["fusion_J_mol"] and args["tm"] == c["tm_K"]
        args["partners"][partner] = {name:[job["partner"][name]]*2 for name in ("tm_K", "fusion_J_mol")}
        for t, width in rows[k]:
            w = width if radius is None else radius
            interval = [nextafter(t-w, -inf), nextafter(t+w, inf)]
            args["observations"].append(dict(partner=partner, pressure_Pa=trial.P, temperature_K=interval))
    out = {}
    for target, args in sorted(targets.items()):
        heat, tm = args.pop("heat"), args.pop("tm")
        out[target] = {}
        for mode, temperatures, heats in (("frozen", [tm]*2, [heat]*2),
                                          ("vary_T", [150,500], [heat]*2),
                                          ("vary_both", [150,500], [1000,500000])):
            inputs = dict(target=target, pressure_Pa=trial.P, tm_K=temperatures, fusion_J_mol=heats, **args)
            out[target][mode] = trial.thermal.estimate(dict(operation="eutectic_bounds", inputs=inputs))
    return out


def replay():
    # The test file is opened only after all three locks have been reproduced.
    jobs, predicted, controls = locked()
    doc = trial.document(trial.pinned(Path("quarantine", ARTICLE+".json"), SOURCE))
    rows = readings(doc)
    doc["PureOrMixtureData"].reverse()
    for group in doc["PureOrMixtureData"]:
        group["NumValues"].reverse()
    assert readings(doc) == rows
    return report(independent_custody_verified=False, protocol_comment=1280, source_sha256=SOURCE,
                  forecast_sha256=FORECAST, control_sha256=CONTROL, **score(predicted, controls, rows),
                  reported=inverse(jobs, predicted, rows, None), stress=inverse(jobs, predicted, rows, 3))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    print(json.dumps(replay(), allow_nan=False, sort_keys=True, indent=1))
