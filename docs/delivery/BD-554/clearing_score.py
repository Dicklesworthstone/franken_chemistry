"""Project input-only coordinates or replay the locked experiment. See CLEARING.md."""

import json
import sys
from copy import deepcopy
from decimal import Decimal
from hashlib import sha256
from math import fsum, isfinite, log, prod
from pathlib import Path
from statistics import mean

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import clearing_trial as trial
import melt_window as mw
from lipid_trial import SLE, conditions, encode, ids, prop, value
from thermal_estimates import check, report

DOI = "10.1016/j.fluid.2015.12.048"
SOURCE = "3167d4173e5ef35742a65b8570f98e6889f47ac1d5b1d775ae13716743f7fddb"
INPUT = "a70ab2969f528e8db09183645235a5c3edb1785f3ff78d7cd1e18da935b170d9"
FORECAST = "264bf9a0771c4f8cc4977dc2b4e63830bc16f1479e7ca776b644f3c73d610e42"
KEYS = [
    "NOOLISFMXDJSKH-KXUCPTDWSA-N",
    "MGSRCZKZVOBKFT-UHFFFAOYSA-N",
    "MWKFXSUHUHTGQN-UHFFFAOYSA-N",
    "WVDDGKGOMKODPV-UHFFFAOYSA-N",
    "QJQZRLXDLORINA-UHFFFAOYSA-N",
    "DIOQZVSQGTUSAI-UHFFFAOYSA-N",
]
PURE = {
    "j.jct.2018.11.004": "3b552c1a047f6a1f93d39d7f12655278acfc80c9aeff54b2b6be7e8015960edc",
    "j.jct.2011.12.005": "8264cd28e2b9b98661704d8c23407f8c2c3b4e59760beb0328f4e0159c2c70aa",
}


def fusion():
    pairs = []
    for name, digest in PURE.items():
        raw = (Path("quarantine") / (name + ".json")).read_bytes()
        check(sha256(raw).hexdigest() == digest, "pure ThermoML input changed")
        tm, heat = json.loads(raw, parse_float=Decimal)["PureOrMixtureData"][:2]
        pairs.append([value(tm, tm["NumValues"][0]), round(1000 * value(heat, heat["NumValues"][0]))])
    pairs.extend(json.loads(Path("quarantine/webbook.json").read_bytes()))
    trial.pure(pairs)
    return pairs


def study():
    raw = (Path("quarantine") / (DOI.split("/")[1] + ".json")).read_bytes()
    check(sha256(raw).hexdigest() == SOURCE, "study bytes changed", "Restore the original ThermoML file.")
    doc = json.loads(raw, parse_float=Decimal)
    keys = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    check(keys == dict(enumerate(KEYS, 1)) and doc["Citation"]["sDOI"] == DOI, "compound or study mismatch")
    return doc["PureOrMixtureData"]


def rows(groups):
    for g in groups:
        if len(ids(g)) == 1:
            continue
        check(prop(g) == (SLE, "VISOBS") and len(ids(g)) == 2, "unexpected method or property")
        for p in g["NumValues"]:
            yield [*ids(g), conditions(g, p, 101)], g, p


def grid(groups):
    return sorted(at for at, _, _ in rows(groups))


def masked(groups):
    redacted = deepcopy([g for g in reversed(groups) if len(ids(g)) > 1])
    for g in redacted:
        g.pop("PhaseID", None)
        g["NumValues"].reverse()
        for p in g["NumValues"]:
            p.pop("PropertyValue", None)
    return redacted


def project(groups):
    check(__debug__, "assertions disabled in archived group parameter reader")
    sys.path.insert(0, str(HERE.parents[1] / "lab-notebook/thermal-memory/extension"))
    from crystal_score import activity_inputs

    params = activity_inputs(
        {
            "CH3": "[1]CH2",
            "CH2": "[1]CH2",
            "CH": "[1]CH2",
            "OH": "[5]OH",
            "ACH": "[3]ACH",
            "ACOH": "[8]ACOH",
            "ACCH3": "[4]ACCH2",
            "ACCH2": "[4]ACCH2",
            "ACCH": "[4]ACCH2",
        }
    )
    return {"grid": grid(groups), "parameters": params}


def locked(item, digest):
    check(
        sha256(encode(item)).hexdigest() == digest,
        "changed frozen calculation",
        "Restore the original inputs and prediction. Score any revision as a separate experiment.",
    )
    return item


def summary(points):
    scores = {}
    for model in ("ideal_K", "unifac_K", "linear_K"):
        errors = [p[model] - obs for p, obs in points]
        scores[model] = {
            "mae": mean(map(abs, errors)),
            "bias": mean(errors),
            "worst": max(map(abs, errors)),
            "within_5K": sum(abs(e) <= 5 for e in errors),
        }
    return dict(n=len(points), **scores)


def score(groups, prediction):
    rule = prediction["rule"]
    obs = sorted((at, value(g, p)) for at, g, p in rows(groups))
    exact, floors, feeds = [], [], []
    for (at, y), point in zip(obs, prediction["points"], strict=True):
        check(at == point["at"] and isfinite(y) and y > 0, "coordinate or observation mismatch")
        i, j, x = at
        if j == 5:
            floors.append(point["ideal_floor_K"] - y)
            continue
        exact.append((point, y))
        if j == 3 and x == prediction["candidate"]["feed_x"][i - 1]:
            error = point[rule["primary"]] - y
            feeds.append(
                {
                    "at": at,
                    "error_K": error,
                    "above_warm": y > rule["both_feeds_above_K"],
                    "within": abs(error) <= rule["feed_max_absolute_error_K"],
                }
            )
    check(
        len(exact) == 158 and len(floors) == 32 and [r["at"][0] for r in feeds] == [1, 2],
        "incomplete challenge",
    )
    panel = summary(exact)
    primary = panel[rule["primary"]]
    passed = (
        primary["mae"] <= rule["max_mae_K"]
        and primary["within_5K"] / len(exact) >= rule["min_within_5K"]
        and primary["mae"] < panel[rule["beat"]]["mae"]
    )
    pairs = {
        f"{i}-{j}": summary([(p, y) for p, y in exact if p["at"][:2] == [i, j]])
        for i in (1, 2)
        for j in (3, 4, 6)
    }
    return report(
        source=SOURCE,
        projection=INPUT,
        forecast=FORECAST,
        panel=panel,
        panel_pass=passed,
        pairs=pairs,
        feeds=feeds,
        feeds_pass=all(r["above_warm"] and r["within"] for r in feeds),
        floor_only=len(floors),
        below_floor=sum(v > 0 for v in floors),
        candidate=prediction["candidate"],
        ternary_measured=False,
    )


def bracket(curve, t, dx):
    """Bracket a monotone rising crystal branch. No interpolation or ideal-liquid assumption."""
    check(
        0 <= dx < 1 and all(0 < x < 1 and y > 0 and u >= 0 for x, y, u in curve),
        "invalid branch or uncertainty",
    )
    low = max((x - dx for x, y, u in curve if y + u < t), default=0)
    high = min((x + dx for x, y, u in curve if y - u > t), default=1)
    check(
        0 < low < high < 1,
        "unbracketed or inconsistent saturation",
        "Measure the same pure crystal at compositions on both sides of the bath.",
    )
    return low, high


def crystal_branches(groups):
    branches = {(i, j): [] for i in (1, 2) for j in (3, 4, 5, 6)}
    for (i, j, x), g, p in rows(groups):
        crystals = [h["RegNum"]["nOrgNum"] for h in g["PhaseID"] if h["ePhase"] == "Crystal"]
        if crystals == [i]:
            u = float(p["PropertyValue"][0]["CombinedUncertainty"]["nCombExpandUncertValue"])
            branches[i, j].append((x, value(g, p), u))
    return branches


def contrasts(branches, dx):
    """The unknown solid fugacity cancels for the same compound at common T and P."""
    result = {}
    for i in (1, 2):
        ranges = {j: bracket(branches[i, j], max(trial.TEMPS), dx) for j in (3, 4, 5, 6)}
        a, b = ranges[3]
        c, d = ranges[6]
        result[str(i)] = {"saturation_x": ranges, "decane_over_decanol_gamma": [a / d, b / c]}
    return result


def solid_inventory(branches, command, t, dx):
    """Lever rule for a binary premix with a pure crystal and all carrier dissolved."""
    amounts = []
    for i, key, solvent in ((1, "A_menthol", "A_carrier"), (2, "B_thymol", "B_carrier")):
        m, c = command[key] / 1000, command[solvent] / 1000
        limits = bracket(branches[i, 3], t, dx)
        amounts.append([max(0, m - c * trial.MASS[i] / trial.MASS[3] * x / (1 - x)) for x in reversed(limits)])
    return {"K": t, "solid_g": amounts, "total_solid_g": list(map(fsum, zip(*amounts, strict=True)))}


def controls(command, solids, params):
    """Same final mass and composition for three allocations. Compare also a carrier-free binary."""
    m, t = command["A_menthol"] / 1000, command["B_thymol"] / 1000
    carrier = (command["A_carrier"] + command["B_carrier"]) / 1000
    a, b, c = (solids[i] for i in (1, 2, 3))
    n = [m / a.g_mol, t / b.g_mol]
    dry = trial.temperatures([1, 2], [v / fsum(n) for v in n], params, solids)
    heats = []
    for temp in trial.TEMPS:
        # The pure solutes are solid and pure decanol liquid at all three temperatures.
        check(c.tm_K < temp < min(a.tm_K, b.tm_K), "control phase changed")
        after = mw.equilibrium([a, b, c], [m, t, carrier], temp)[0]

        def release(cards, grams, after=after, temp=temp):
            return (after - mw.equilibrium(cards, grams, temp)[0]) / (m + t + carrier)

        heats.append(
            {
                "K": temp,
                "carrier_in_A": release([a, c], [m, carrier]),
                "carrier_in_B": release([b, c], [t, carrier]),
                "three_cells": release([c], [carrier]),
                "dry_binary": mw.equilibrium([a, b], [m, t], temp)[0] / (m + t),
            }
        )
    return {"ideal_J_g": heats, "dry_binary": dry}


def ternary_threshold(command, solids):
    """Smallest positive coefficient of g^E = k*x1*x2*x3 giving a pure crystal zero driving force."""
    t = min(trial.TEMPS)
    n = [
        command["A_menthol"] / trial.MASS[1],
        command["B_thymol"] / trial.MASS[2],
        (command["A_carrier"] + command["B_carrier"]) / trial.MASS[3],
    ]
    x = [v / fsum(n) for v in n]
    thresholds = []
    for i, xi in enumerate(x, 1):
        margin = mw.R * t * (solids[i].fusion(t)[0] - log(xi))
        check(margin > 0, "ideal control already supersaturated")
        slope = prod(x) / xi * (1 - 2 * xi)  # derivative of n*g^E w.r.t. n_i divided by k
        if slope > 0:
            thresholds.append((margin / slope, i, margin))
    k, crystal, margin = min(thresholds)
    return {"K": t, "crystal": crystal, "k_J_mol": k, "excess_G_J_mol": k * prod(x), "margin_J_mol": margin}


def replay():
    groups = study()
    inputs = locked(project(masked(groups)), INPUT)
    check(grid(groups) == inputs["grid"], "projection depends on hidden data or source order")
    solids = trial.pure(fusion())
    forecast = locked(trial.predict(inputs, solids), FORECAST)
    result = score(groups, forecast)
    command = forecast["candidate"]["mg"]
    branches = crystal_branches(groups)
    result["post_reveal"] = {
        "contrasts": {str(dx): contrasts(branches, dx) for dx in (0.001, 0.01)},
        "inventory_dx_0p001": [solid_inventory(branches, command, t, 0.001) for t in trial.TEMPS],
        "controls": controls(command, solids, inputs["parameters"]),
        "ternary_sensitivity": ternary_threshold(command, solids),
    }
    return result


def main():
    if sys.argv[1:] == ["project"]:
        return locked(project(masked(study())), INPUT)
    if sys.argv[1:] == ["fusion"]:
        return fusion()
    check(sys.argv[1:] in ([], ["score"]), "expected project, fusion or score")
    return replay()


if __name__ == "__main__":
    trial.run(main)
