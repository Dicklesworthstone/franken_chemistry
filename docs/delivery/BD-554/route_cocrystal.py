"""Composition challenge and conditional crystal margins. See ROUTE_COCRYSTAL.md."""

import json
import sys
from copy import deepcopy
from fractions import Fraction
from hashlib import sha256
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
from route_inventory import inventory
from thermal_estimates import DomainError, check, report

M, T, C = (Fraction(str(trial.MASS[k])) for k in (1, 2, 3))
Z = Fraction("0.12620818")
RATIOS = ("0.58", "0.60", "0.62", "0.25")
SOLIDS = {"M": (1, 0), "T": (0, 1), "3:2": (3, 2), "1:3": (1, 3)}
SEEDS = ("3:2", "1:3")
WEIGH = "Record corrected grams, simultaneous balance and assay bounds, and dry identified seed within 100 g."
PHASE = ("Measure liquid activities and solid free energies on one reference with joint bounds. "
         "Check both histories with powder diffraction, liquid assay and calorimetry.")


def number(value):
    check(isinstance(value, str) and 0 < len(value) <= 96 and all(c in "0123456789.-/" for c in value),
          "expected a short decimal or rational string")
    try:
        return Fraction(value)
    except (ValueError, ZeroDivisionError) as exc:
        raise DomainError("invalid number", "Use decimal or fraction strings.") from exc


def strings(values):
    return [str(v) for v in values]


def target(r):
    grams = [(1 - Z) * r * M, (1 - Z) * (1 - r) * T, Z * C]
    return tuple(100 * g / sum(grams) for g in grams)


def seed_parts(name, grams):
    a, b = SOLIDS[name]
    amount = grams / (a * M + b * T)
    return a * M * amount, b * T * amount


def coordinates(m, t, c):
    u, v, w = m / M, t / T, c / C
    total = u + v + w
    return {"r": u / (u + v), "x_M": u / total, "x_T": v / total, "z": w / total}


def dose(grams, seed_g):
    m, t, c = grams
    x = coordinates(m, t, c)
    feeds = {}
    products = {}
    for name in SEEDS:
        dm, dt = seed_parts(name, seed_g)
        check(0 < dm < m and 0 < dt < t, "seed exceeds component budget", WEIGH)
        feeds[name] = strings([m - dm, t - dt, c])
        a, b = SOLIDS[name]
        products[name] = str(x["x_M"] ** a * x["x_T"] ** b)
    return {"total_g": strings(grams), "seeded_feed_g": feeds,
            "ideal_activity_products": products, "coordinates": {k: str(v) for k, v in x.items()}}


def supports_target(expected, support, control):
    """The same seed mass must reconcile both feed deficits simultaneously."""
    if isinstance(control, dict):
        lo, hi = support[3]
        for desired, (left, right), share in zip(expected[:2], support[:2],
                                                  seed_parts(control["formula"], 1), strict=True):
            lo = max(lo, (desired - right) / share)
            hi = min(hi, (desired - left) / share)
        return lo <= hi and support[2][0] <= expected[2] <= support[2][1]
    return all(lo <= x <= hi for x, (lo, hi) in zip(expected, support, strict=True))


def weighed(row, expected=None):
    """Simultaneous outer box. An uncertain seed contributes one shared extent."""
    check(isinstance(row, dict) and set(row) == {"menthol", "control", "feed_g"}
          and row["menthol"] == "L-menthol", "require L-menthol and identified control", WEIGH)
    control, feed = row["control"], row["feed_g"]
    seeded = isinstance(control, dict)
    if seeded:
        check(set(control) == {"formula", "menthol", "dry_pxrd_confirmed"} and control["formula"] in SEEDS
              and control["menthol"] == "L-menthol" and control["dry_pxrd_confirmed"] is True,
              "unsupported seed, chirality or trapped liquid", WEIGH)
    check((seeded or control in ("unseeded", "sham")) and isinstance(feed, list)
          and len(feed) == 3 + seeded, "wrong control or number of doses", WEIGH)
    gross = radius = 0
    support = []
    masses = []
    pure_possible = True
    for reading in feed:
        check(isinstance(reading, list) and len(reading) == 4, "wrong weighing fields", WEIGH)
        g, err, low, high = map(number, reading)
        check(g > err >= 0 and 0 < low <= high <= 1, "invalid grams or assay bounds", WEIGH)
        gross += g
        radius += err
        masses.append((g - err, g + err))
        pure_possible &= high == 1
        support.append(((g - err) * low, (g + err) * high))
    points = []
    for m, t, c, *seed in product(*support):
        if seeded:
            dm, dt = seed_parts(control["formula"], seed[0])
            m, t = m + dm, t + dt
        points.append(dict(coordinates(m, t, c), active_g=m + t + c))
    bounds = {k: strings([min(p[k] for p in points), max(p[k] for p in points)]) for k in points[0]}
    result = {"gross_g": strings([gross - radius, gross + radius]), "bounds": bounds,
              "corners": len(points), "input": deepcopy(row)}
    missing = [] if gross - radius <= 100 <= gross + radius else ["gross_g"]
    if expected is not None:
        targets = dict(coordinates(*expected), active_g=sum(expected))
        for k, target_value in targets.items():
            lo, hi = map(Fraction, bounds[k])
            if not lo <= target_value <= hi:
                missing.append(k)
        # A 100 g active target at 100 g gross requires every positive dose to be fully active
        # in the same realization. Separate marginal intervals can hide a contradiction.
        check(sum(expected) == 100, "expected a 100 g active design", WEIGH)
        if not missing and not (pure_possible and supports_target(expected, masses, control)):
            missing.append("joint gross and active masses")
    if missing:
        result["mismatch"] = DomainError("target outside support for " + ", ".join(missing), WEIGH).detail
    return result


def interval(values):
    check(isinstance(values, list) and len(values) == 2, "missing energy bounds", PHASE)
    lo, hi = map(number, values)
    check(lo <= hi, "reversed energy bounds", PHASE)
    return lo, hi


def margin(name, liquid, solid):
    """g_s - a mu_M - b mu_T. Both cards use pure liquid component zeros at this T,P."""
    check(isinstance(name, str) and name in SOLIDS and isinstance(liquid, dict) and isinstance(solid, dict),
          "missing crystal or liquid support", PHASE)
    state = {"menthol", "reference", "temperature_K", "pressure_kPa"}
    check(set(liquid) == state | {"mu_M_J_mol", "mu_T_J_mol"} and set(solid) == state | {"MT", "unit", "g"}
          and all(liquid[k] == solid[k] for k in state) and liquid["menthol"] == "L-menthol"
          and liquid["reference"] == "pure_liquids" and liquid["temperature_K"] in trial.TEMPS
          and liquid["pressure_kPa"] == 101, "incompatible reference, state or chirality", PHASE)
    a, b = SOLIDS[name]
    check(solid["MT"] == [a, b] and all(type(v) is int for v in solid["MT"])
          and solid["unit"] in ("J/mol_formula", "J/mol_constituent"), "wrong formula or energy basis", PHASE)
    scale = 1 if solid["unit"] == "J/mol_formula" else a + b
    ml, mh = interval(liquid["mu_M_J_mol"])
    tl, th = interval(liquid["mu_T_J_mol"])
    gl, gh = interval(solid["g"])
    lo, hi = scale * gl - a * mh - b * th, scale * gh - a * ml - b * tl
    if lo <= 0 <= hi:
        result = DomainError("margin includes zero", PHASE).detail
        result["sign"] = "unresolved"
    else:
        result = report(sign="favors_precipitation" if hi < 0 else "opposes_precipitation")
    return dict(result, margin_J_mol_formula=strings([lo, hi]), multiplier=scale)


def witness():
    state = {"menthol": "L-menthol", "temperature_K": 281.15, "pressure_kPa": 101, "reference": "pure_liquids"}
    liquid = dict(state, mu_M_J_mol=["-101", "-99"], mu_T_J_mol=["-51", "-49"])
    energy = {"M": ["-91", "-89"], "T": ["-41", "-39"], "3:2": ["-411", "-409"], "1:3": ["-251", "-249"]}
    cards = {k: dict(state, MT=list(SOLIDS[k]), unit="J/mol_formula", g=g) for k, g in energy.items()}
    return {"liquid": liquid, "solids": cards, "tests": {k: margin(k, liquid, v) for k, v in cards.items()}}


def challenge(panel=None):
    issued = inventory()
    original = tuple(Fraction(issued[k]) for k in ("menthol_g", "thymol_g", "total_carrier_g"))
    targets = {"original": original, **{k: target(Fraction(k)) for k in RATIOS}}
    seed_g = Fraction("0.01")  # illustrative design only
    rows = {}
    if panel is not None:
        check(isinstance(panel, dict) and set(panel) == {"origin", "support", "arms"}
              and panel["origin"] in ("synthetic", "weighed") and panel["support"] == "simultaneous_box"
              and isinstance(panel["arms"], dict) and panel["arms"] and panel["arms"].keys() <= targets.keys(),
              "expected one weighing per named arm", WEIGH)
        rows = {k: weighed(row, targets[k]) for k, row in panel["arms"].items()}
    extra_058 = "coalesce_with_original"
    contrast_refusal = None
    if any("mismatch" in rows[k] for k in ("original", "0.58") if k in rows):
        extra_058 = "off_target"
    elif {"original", "0.58"} <= rows.keys():
        low, extra = rows["original"], rows["0.58"]
        if low["input"]["control"] != extra["input"]["control"]:
            extra_058 = "unmatched_controls"
            contrast_refusal = DomainError("unmatched controls", "Repeat both arms with the same control.").detail
        elif Fraction(extra["bounds"]["r"][1]) < Fraction(low["bounds"]["r"][0]):
            extra_058 = "separate_r_only"
    return report(
        scope="conditional composition challenge only", order=["L-menthol", "thymol", "1-decanol"],
        g_mol=strings([M, T, C]), issued_sha256=issued["reports_sha256"], issued_split=issued["issued_split"],
        target_z=str(Z), illustrative_seed_g=str(seed_g), doses={k: dose(v, seed_g) for k, v in targets.items()},
        low_arm="original", extra_058=extra_058, contrast_refusal=contrast_refusal,
        sentinel="0.25", weighing_origin=panel["origin"] if panel else None, weighings=rows,
        inputs_sha256=sha256(trial.encode(panel)).hexdigest(), script_sha256=sha256(Path(__file__).read_bytes()).hexdigest(),
        synthetic_witness=witness(),
        ideal_only="At fixed z, x_M^a x_T^b peaks at r=a/(a+b). Check for the corresponding solid by diffraction.",
        candidates_MT={k: list(v) for k, v in SOLIDS.items()},
        additional_candidates=["solid solutions", "carrier crystal", "liquid split"],
        request={
            "temperature_K": list(trial.TEMPS), "pressure_kPa": 101, "histories": ["warm_to_cold", "cold_to_warm"],
            "masked_controls": ["unseeded", "sham", *SEEDS],
            "reject_at_281_15_K": "Persistent independently identified second phase above detection and "
                                   "seed carryover bounds rejects that single-liquid endpoint.",
            "inconclusive": "Keep both solids open. Repeat fixed holds with improved detection and recovery.",
        },
        phase=DomainError("ternary solid data and equilibrium histories absent", PHASE).detail,
    )


def unique(pairs):
    check(len(dict(pairs)) == len(pairs), "duplicate JSON key", WEIGH)
    return dict(pairs)


def main():
    if len(sys.argv) == 1:
        return challenge()
    check(sys.argv[1:] == ["--weighed"], "expected optional --weighed with JSON on stdin", WEIGH)
    raw = sys.stdin.buffer.read(32769)
    check(len(raw) <= 32768, "weighing panel exceeds 32 KiB", WEIGH)
    try:
        panel = json.loads(raw, object_pairs_hook=unique)
    except DomainError:
        raise
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid weighing JSON", WEIGH) from exc
    check(panel is not None, "missing weighing panel", WEIGH)
    return challenge(panel)


if __name__ == "__main__":
    trial.run(main)
