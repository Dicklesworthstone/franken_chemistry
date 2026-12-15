"""Score the locked alkane challenge, retaining both measurements at a repeated composition."""
from copy import deepcopy
import json
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import paraffin_trial as trial
from crystal_score import document, fingerprint, metrics, pinned

DESIGN = trial.DESIGN
FORECAST = "442756ad4cb83c648916de15c2b3b04e918d2e41157604f035a14a455b67df6f"


def checked_value(group, point):
    prop, = group["Property"]
    value, = point["PropertyValue"]
    assert prop["ePresentation"] == "Direct value, X" and prop["nPropNumber"] == value["nPropNumber"]
    return value["nPropValue"]


def eutectic(groups, light, heavy):
    result = []
    for i, (section, field) in enumerate([("PhaseTransition", "Eutectic temperature, K"),
                                          ("CompositionAtPhaseEquilibrium", "Eutectic composition: mass fraction")]):
        g = groups[i]
        assert sorted(c["RegNum"]["nOrgNum"] for c in g["Component"]) == [light, heavy]
        assert sorted(p["ePhase"] for p in g["PhaseID"]) == ["Air at 1 atmosphere", "Crystal", "Crystal", "Liquid"]
        prop, = g["Property"]
        method = prop["Property-MethodID"]
        assert method["PropertyGroup"][section]["ePropName"] == field
        if i:
            # PropPhaseID identifies a solid. The property itself is for the heavier component.
            assert method["RegNum"]["nOrgNum"] == heavy
        point, = g["NumValues"]
        result.append(checked_value(g, point))
    assert result[0] > 0 and 0 < result[1] < 1
    return result


def upper(bounds):
    a, b = bounds
    assert 0 <= b-a < 1e-8
    return b


def score(doc, design, forecast):
    assert fingerprint(design) == DESIGN and forecast["design"] == DESIGN and fingerprint(forecast) == FORECAST
    groups = doc["PureOrMixtureData"]
    pool = {k: [] for k in ("linear", "single", "competing")}
    endpoints, pairs = [], []
    for i, (light, heavy) in enumerate(trial.PAIRS):
        block = groups[8+4*i:12+4*i]
        te, we = eutectic(block, light, heavy)
        y, assigned = [], []
        for g in block[2:]:
            prop, = g["Property"]
            assert prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"] == (
                "Solid-liquid equilibrium temperature, K")
            assert prop["PropPhaseID"]["ePropPhase"] == "Liquid"
            solid, = [p["RegNum"]["nOrgNum"] for p in g["PhaseID"] if p["ePhase"] == "Crystal"]
            assert solid in (light, heavy)
            for point in g["NumValues"]:
                y.append(checked_value(g, point))
                assigned.append(design["pure"][solid-1]["name"])
        frozen = forecast["trials"][i]
        weights = design["weights"][i]
        assert len(y) == len(weights) == len(frozen["linear_K"])
        interior = [j for j, w in enumerate(weights) if 0 < w < 1]
        assert len(y)-len(interior) == 2
        linear = [frozen["linear_K"][j]-y[j] for j in interior]
        pool["linear"].extend(linear)
        pair = dict(light_carbons=light+11, heavy_carbons=heavy+11, linear=metrics(linear),
                    rows=[dict(index=j, endpoint=w in (0, 1), linear_error_K=frozen["linear_K"][j]-y[j])
                          for j, w in enumerate(weights)])
        for tag in ("single", "competing"):
            arm = frozen[tag]
            assert len(arm["points"]) == len(y)
            errors = [upper(p["liquidus_interval_K"])-v for p, v in zip(arm["points"], y, strict=True)]
            for record, error in zip(pair["rows"], errors, strict=True):
                record[tag+"_error_K"] = error
            delta = [errors[j] for j in interior]
            pool[tag].extend(delta)
            if tag == "competing":
                endpoints.extend(err for err, w in zip(errors, weights, strict=True) if w in (0, 1))
            correct = sum(assigned[j] in {s["smiles"] for s in arm["points"][j]["possible_last_solids"]}
                          for j in interior)
            pair[tag] = dict(metrics(delta), signed_eutectic_K=upper(arm["eutectic_K"])-te,
                             signed_heavy_mass=upper(arm["heavy_mass_fraction"])-we,
                             assigned_species_in_candidates=correct)
        pairs.append(pair)
    scores = {k: dict(metrics(v), pair_mae_K=mean(p[k]["mae_K"] for p in pairs)) for k, v in pool.items()}
    main = scores["competing"]
    assert main["n"] == 31 and len(endpoints) == 4
    passed = all(p["competing"]["mae_K"] < p["linear"]["mae_K"]
                 and abs(p["competing"]["signed_eutectic_K"]) <= 3
                 and abs(p["competing"]["signed_heavy_mass"]) <= .05 for p in pairs)
    return trial.model.report(doi=trial.DOI, design_sha256=DESIGN, forecast_sha256=FORECAST,
                              pairs=pairs, interior=scores, endpoints=metrics(endpoints),
                              screen_passed=passed and 4*main["within_3K"] >= 3*main["n"],
                              basis="Masked response values. Phase metadata visible. No independent custody.")


def mixing_diagnostic(doc, design, forecast):
    """Exposed test. Two distinct lattice assumptions, no fitted interaction parameters."""
    results = []
    for i, (light, heavy) in enumerate(trial.PAIRS):
        cards = [design["pure"][k-1] for k in (light, heavy)]
        points = forecast["trials"][i]["competing"]["points"]
        args = dict(pair=[c["name"] for c in cards], solid_model="shared_lattices",
                    phases={c["name"]: trial.data(c, c["transition"], 101000) for c in cards},
                    target_x=[p["x_first"] for p in points])
        outcome = trial.thermal.estimate(dict(operation="phase_curve", inputs=args))
        assert "eutectic" not in outcome
        groups = doc["PureOrMixtureData"][10+4*i:12+4*i]
        actual = [checked_value(g, pt) for g in groups for pt in g["NumValues"]]
        errors = {"separate": [], "shared": [], "linear": []}
        for j, (pt, other, y) in enumerate(zip(points, outcome["points"], actual, strict=True)):
            separate, mixed = upper(pt["liquidus_interval_K"]), upper(other["liquidus_interval_K"])
            assert mixed+1e-8 >= separate
            if pt["x_first"] in (0, 1):
                assert abs(separate-mixed) < 1e-8
                continue
            errors["separate"].append(separate-y)
            errors["shared"].append(mixed-y)
            errors["linear"].append(forecast["trials"][i]["linear_K"][j]-y)
        results.append(dict(between_models=sum(a <= 0 <= b for a, b in zip(
            errors["separate"], errors["shared"], strict=True)),
            scores={k: dict(metrics(v), bias_K=mean(v)) for k, v in errors.items()}))
    return results


def run(mixing=False):
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    doc = document(pinned(trial.RAW, trial.LOCK))
    masked = deepcopy(doc)
    for group in masked["PureOrMixtureData"]:
        group["PhaseID"] = None
        for pt in group["NumValues"]:
            pt["PropertyValue"] = None
    design = trial.project(masked)
    assert design == trial.project(doc) and fingerprint(design) == DESIGN
    forecast = trial.forecast(design)
    assert forecast == document(pinned(Path("isolated")/trial.OUTPUT, FORECAST))
    assert design == document(pinned(Path("isolated")/trial.INPUT, DESIGN))
    changed = deepcopy(design)
    changed["weights"][0].reverse()
    try:
        trial.forecast(changed)
    except AssertionError:
        pass
    else:
        raise ValueError("forecast accepted a changed composition order")
    result = score(doc, design, forecast)
    if mixing:
        result["post_reveal_shared_lattices"] = mixing_diagnostic(doc, design, forecast)
    return result


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--mixing"]):
        raise SystemExit("use no arguments to replay or --mixing for the exposed comparison")
    print(json.dumps(run(bool(sys.argv[1:])), indent=2, allow_nan=False))
