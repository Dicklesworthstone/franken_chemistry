"""Replay the local masked comparison. Only derived diagnostics leave quarantine."""
from copy import deepcopy
import json
from math import isfinite
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import triester_trial as trial
from crystal_score import metrics

# fc-bd-001-t0w3r, protocol 1258, pre-reveal lock 1259.
DESIGN = "eefd943a52275cb71de2a5162a438de32ecaa601f95c0c939ca21739ff481da7"
FORECAST = "b9dc1030b2ef1524daa896ec5870767d32357f8a9c0567a4c148ac1d654c3331"
CONTROLS = "51b8215b8ba276dca1622eeb4e68de42d37121d9e9bf7284faef7bcd30b1e013"
ARMS = ("nearest", "card", "one", "crystal", "group", "older_T", "older_heat", "older_both")


def masked(docs):
    copy = deepcopy(docs)
    for doc in copy.values():
        doc["Citation"] = {"sDOI": doc["Citation"]["sDOI"]}
        doc["PureOrMixtureData"].reverse()
        for group in doc["PureOrMixtureData"]:
            if trial.component_ids(group) == (1,) and trial.property_name(group) in (trial.MELT, trial.HEAT):
                continue
            group.pop("PhaseID", None)
            for row in group["NumValues"]:
                row.pop("PropertyValue", None)
    return copy


def locked(value, digest, path):
    if trial.fingerprint(value) != digest:
        raise ValueError(f"Replay differs from pre-reveal lock for {path}")
    if path.exists():
        trial.pinned(path, digest)
    return value


def observations(docs, jobs):
    """Join by article, identity and exact decimal composition, never source order."""
    rows = {key: dict(grid={}, last={}) for key in jobs}
    for key, article in docs.items():
        for group in article["PureOrMixtureData"]:
            ids, field = trial.component_ids(group), trial.property_name(group)
            if ids == (1,):
                continue
            row = rows[f"{key}-{ids[-1]}"]
            if len(ids) == 2 and field == trial.SLE:
                solid, = [p["RegNum"]["nOrgNum"] for p in group["PhaseID"] if p["ePhase"] == "Crystal"]
                assert solid in ids
                for x, y in zip(trial.target_x(group, ids[-1]), trial.values(group), strict=True):
                    assert x not in row["grid"] and isfinite(y) and y > 0
                    row["grid"][x] = y
                    row["last"][x] = "partner" if solid == 1 else "target"
            elif (len(ids) == 1 and field in (trial.MELT, trial.HEAT)) or (
                    ids == (1, ids[-1]) and field == trial.EUTECTIC):
                y, = trial.values(group)
                assert field not in row and isfinite(y) and y > 0
                row[field] = y
    for key, row in rows.items():
        grid = row.pop("grid")
        xs = jobs[key]["target_fractions"]
        assert set(grid) == {0, 1, *xs} and len(grid) == len(xs)+2
        assert row["last"][0] == "partner" and row["last"][1] == "target"
        row[trial.SLE] = [grid[x] for x in xs]
        assert trial.MELT in row and trial.EUTECTIC in row
        assert (trial.HEAT in row) == (key not in ("trilaurin-2", "trilaurin-5"))
    return rows


def gate(panel):
    def passes(endpoint, n):
        scores = panel[endpoint]
        primary = scores["crystal"]
        return (all(scores[arm]["n"] == n for arm in ARMS)
                and primary["mae_K"] <= 3 and 4*primary["within_3K"] >= 3*n
                and primary["mae_K"] < scores["nearest"]["mae_K"])
    return passes("liquidus", 109) and passes("eutectic", 12)


def score(keys, rows, forecast, controls):
    pure = {k: forecast[k]["pure"] for k in keys}
    curves = {k: {**forecast[k]["curves"], **controls[k]} for k in keys}
    result = dict(liquidus={}, eutectic={}, melting={}, fusion={})
    for arm in ARMS:
        liquidus, eutectic = [], []
        for key in keys:
            curve = curves[key][arm]
            if "refusal" in curve:
                continue
            liquidus.extend(p-y for p,y in zip(curve["liquidus_K"], rows[key][trial.SLE], strict=True))
            eutectic.append(curve["eutectic_K"] - rows[key][trial.EUTECTIC])
        for name, errors in (("liquidus", liquidus), ("eutectic", eutectic)):
            result[name][arm] = dict(metrics(errors), bias_K=mean(errors)) if errors else dict(n=0)
    for arm in ("nearest", "card", "one", "crystal"):
        result["melting"][arm] = metrics([pure[k][arm]["tm_K"]-rows[k][trial.MELT] for k in keys])
        heat = [abs(pure[k][arm]["fusion_J_mol"] / (1000*rows[k][trial.HEAT])-1)
                for k in keys if trial.HEAT in rows[k]]
        result["fusion"][arm] = dict(n=len(heat), mape_percent=100*mean(heat)) if heat else dict(n=0)
    return result


def consistency(job, row, radius):
    """Stress the *entire* constant-heat model class over the calculator's solid domain."""
    pair = ["target", "partner"]
    pure = {k: dict(tm_K=[150, 500], fusion_J_mol=[1000, 500000]) for k in pair}
    observations = [dict(pressure_Pa=94600, temperature_K=[y-radius, y+radius],
                         x_first=[x-.005, x+.005], crystal=row["last"][x])
                    for x, y in zip(job["target_fractions"], row[trial.SLE], strict=True)]
    out = trial.thermal.activity.branch_consistency(pair, 94600, pure, observations)
    return {k: out[k] for k in ("ideal_excluded", "regular_excluded", "conflicting_rows")}


def compare_cards(job, curves, old, measured, parameters):
    """Recheck phase switches for three paired choices of target constants."""
    pair = [job["smiles"], job["partner_smiles"]]
    partner = trial.model.Solid(**job["partner"])
    xs = job["target_fractions"]
    ideal = [curves["crystal"]["eutectic_target_x"]]
    group = [curves["group"]["eutectic_target_x"]]
    for card in (old, measured):
        reference = dict(target=pair[0], partner=pair[1], pure=dict(card=card), target_x=xs)
        checked = trial.thermal.group_mixture(reference, partner, parameters, 94600)
        direct = trial.ideal(card, job)
        ideal.append(direct["eutectic_target_x"])
        group.extend(checked["eutectic"]["x_first_interval"])
        # Independently solve the maximum driving force instead of each branch.
        second = trial.thermal.crystal_curve(
            pair, [dict(tm_K=card["tm_K"]), dict(tm_K=partner.tm_K)],
            [card["fusion_J_mol"], partner.fusion_J_mol], xs, parameters)
        for p, q, u, v in zip(checked["points"], second["unifac_K"], direct["liquidus_K"],
                              second["ideal_K"], strict=True):
            assert max(abs(t-q) for t in p["liquidus_interval_K"]) < 1e-7 and abs(u-v) < 1e-7
    masses = {pair[0]: measured["g_mol"], pair[1]: partner.g_mol}
    contrast = trial.thermal.liquid_contrast(pair, 94600, masses, [min(ideal), max(ideal)],
                                              [min(group), max(group)], .001)
    return second, contrast


def strongest(contrasts):
    best = max(contrasts, key=lambda k: contrasts[k]["maximin"]["minimum_primary_mass_fraction"])
    design = contrasts[best]
    return dict(resolved=len(contrasts), pair=best, low_model=design["low_model"], high_model=design["high_model"],
                mass_fraction_error=design["mass_fraction_error"], **design["maximin"])


def diagnostic(design, frozen, rows):
    """Post-reveal only. No selection or replacement of primary results."""
    errors = {arm: [] for arm in ("crystal", "group", "measured_ideal", "measured_group")}
    correct = {"crystal": 0, "group": 0}
    checks, contrasts, sensitivity = {}, {}, {}
    old, _ = trial.library()
    for k, job in design["jobs"].items():
        curves = frozen["jobs"][k]["curves"]
        row, xs = rows[k], job["target_fractions"]
        for arm in correct:
            split = curves[arm]["eutectic_target_x"]
            for x in xs:
                assert abs(x-split) > 1e-10
                correct[arm] += (x > split) == (row["last"][x] == "target")
        check = checks[k] = {f"stress_{r}K": consistency(job, row, r) for r in (1, 3)}
        request = dict(parameters=design["parameters"], pressure_Pa=94600, contrast_mass_fraction_error=.001)
        out = trial.thermal.estimate(dict(operation="mixture", inputs=dict(job, group_liquid=request)))
        contrast = out["group_liquid"]["contrast"]
        if "refusal" in contrast:
            check["contrast_refusal"] = contrast["refusal"]
        else:
            contrasts[k] = contrast
        if trial.HEAT not in row:
            continue
        previous = vars(old[job["smiles"]])
        measured = dict(previous, tm_K=row[trial.MELT], fusion_J_mol=1000*row[trial.HEAT])
        matched, robust = compare_cards(job, curves, previous, measured, design["parameters"])
        if "refusal" in robust:
            check["sensitivity_refusal"] = robust["refusal"]
        else:
            sensitivity[k] = robust
        forecasts = dict(crystal=curves["crystal"]["liquidus_K"], group=curves["group"]["liquidus_K"],
                         measured_ideal=matched["ideal_K"], measured_group=matched["unifac_K"])
        for arm, values in forecasts.items():
            residuals = [p-y for p,y in zip(values, row[trial.SLE], strict=True)]
            errors[arm].extend(residuals)
            check[arm] = metrics(residuals)
    return dict(last_solid_correct=correct, pairs=checks, matched={k: metrics(v) for k,v in errors.items()},
                distinguishing_feed=strongest(contrasts), three_cards=strongest(sensitivity))


def locked_trial():
    docs = trial.papers()
    isolated = Path("isolated")
    design = locked(trial.project(masked(docs)), DESIGN, isolated / trial.INPUT)
    assert trial.project(docs) == design
    frozen = locked(trial.forecast(design), FORECAST, isolated / trial.OUTPUT)
    controls = locked(trial.controls(design, frozen), CONTROLS, Path("triester-controls.json"))
    rows = observations(docs, design["jobs"])
    assert len(rows) == 12 and sum(len(r[trial.SLE]) for r in rows.values()) == 109
    return docs, design, frozen, controls, rows


def replay():
    docs, design, frozen, controls, rows = locked_trial()

    def panel(keys):
        return score(keys, rows, frozen["jobs"], controls["jobs"])

    pooled = panel(list(rows))
    return trial.model.report(design_sha256=DESIGN, forecast_sha256=FORECAST, controls_sha256=CONTROLS,
                              independent_custody_verified=False, passed=gate(pooled), pooled=pooled,
                              post_reveal=diagnostic(design, frozen, rows),
                              papers={p: panel([k for k in rows if k.startswith(p+"-")]) for p in docs},
                              pairs={k: panel([k]) for k in rows})


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    print(json.dumps(replay(), sort_keys=True, allow_nan=False))
