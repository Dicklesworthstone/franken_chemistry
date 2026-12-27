"""Stress the archived three-reading foam forecast with shifted resistance and finer heat solves."""
import argparse
import hashlib
import json
import runpy
import subprocess
from collections import Counter
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
replay = runpy.run_path(str(HERE / "probe_replay.py"))
study, check, offsets = replay["study"], replay["check"], replay["offsets"]
segments = runpy.run_path(str(HERE / "probe_segments.py"))
KEYS = [(1, "probe_center", 60), (1, "rest_face", 300), (2, "probe_center", 300)]
MIDPOINTS = [m / 2000 for m in range(61, 81, 2)]


def shifted(reference):
    """Change only the simulated contact resistances on the specified grid."""
    design = {**reference["study"], "face_grid_m2K_W": MIDPOINTS,
              "source": "Ten simulated midpoints of the dense 50 kPa resistance grid. No observations."}
    return study["run"](study["foam"]["inventory"](), reference["specimen"], reference["base_test"],
                        reference["layout"], design, reference["compression"]["assumptions"])


def selected(run):
    gains, signals = study["sensor_inputs"]([run])[0]
    return gains, {k: signals[k] for k in KEYS}


def variant(run, case):
    return segments["identity"](run, case), Fraction(str(case["face_resistance_m2K_W"]))


def check_target(base, target, faces, factor):
    test = base["base_test"]
    fine, protocol = study["cycles"]["resolution_grids"](test, test["protocol"], factor)[-1]
    check(target["base_test"] == dict(fine, protocol=protocol)
          and target["study"]["face_grid_m2K_W"] == faces
          and all(target["study"][k] == base["study"][k] for k in ("profile", "error_K", "freeze_grid_s"))
          and all(target[key] == base[key] for key in ("layout", "specimen", "phase_model", "foil", "compression",
                                                       "inventory", "evidence"))
          and target["colour"] == "Estimated" and target["admitted"] is False and target["grants"] == []
          and target["readings"] is None, "test, inventory or evidence differs from the reference")
    identities = {segments["identity"](base, c) for c in base["cases"]}
    expected = {(key, Fraction(str(r))) for key in identities for r in faces}
    check(len(identities) == 12 and len(target["cases"]) == len(expected)
          and {variant(target, c) for c in target["cases"]} == expected,
          "include all and only the expected resistance and control combinations")
    for c in target["cases"]:
        control = target["uniform"][c["uniform_index"]]
        check(c["gain_J_m2"][-1] == c["contacts"][2]["front_J_m2"] - control["contacts"][2]["front_J_m2"],
              "third contact gain differs from raw paired heat")


def error_at_target(model, key, face, gain, readings):
    # Compare only the correct physical variant on the 48-cell reference.
    # At a 96-cell target this includes discretization error.
    for i, j in model.pairs:
        a, b = model.faces[i], model.faces[j]
        if key != model.identities[i] or not a <= face <= b:
            continue
        t = (face-a)/(b-a)
        columns, gains = model.grids[1][1], model.gains[1]
        prediction = segments["lerp"](gains[i], gains[j], t)
        peak = 0
        for k, pair in zip(KEYS, readings, strict=True):
            for side, label in enumerate(("candidate_K", "uniform_K")):
                u, v = (Fraction(str(columns[k][m][side])) for m in (i, j))
                peak = max(peak, abs(segments["lerp"](u, v, t) - Fraction(str(pair[label]))))
        return {"gain_error_J_m2": float(prediction-gain), "peak_temperature_error_K": float(peak),
                "sign_disagrees": (prediction > 0) != (gain > 0)}
    raise ValueError("target outside modeled resistance range")


def decision(lo, hi, target, covered):
    sign = "positive" if lo > 0 else "nonpositive" if hi <= 0 else "ambiguous"
    outcome = "ambiguous" if sign == "ambiguous" else (
        "correct" if (sign == "positive") == (target > 0) else "wrong")
    return {"outcome": outcome, "last_use": sign, "gain_range_J_m2": [float(lo), float(hi)],
            "outside": not lo <= target <= hi, "true_variant_fits": covered}


def points(grids, variants, target, offset, prepared):
    # The two error models are scored separately in compare_set. Each needs
    # only its own fits here, without the opponent or next-measurement plan.
    try:
        match, _, _ = offsets["_evaluate"](grids, .01, offset, False, False, *prepared)
    except offsets["NoFit"] as exc:
        return {"outcome": "no_fit", "reason": str(exc)}
    key, face, gain = target
    return decision(Fraction(str(match["minimum_gain_J_m2"])), Fraction(str(match["maximum_gain_J_m2"])), gain,
                    any(variants[i] == (key, face) for i in match["case_indices"]))


def continuous(model, target, offset, prepared, take=None):
    _, readings, _, units = prepared
    if take is not None:
        readings = {key: readings[key] for key in take}
    try:
        spans = model._spans(readings, units, offset)
    except model.NoFit as exc:
        return {"outcome": "no_fit", "reason": str(exc)}
    key, face, gain = target
    covered = any(model.identities[i] == key and model.resistance(i, j, lo) <= face <= model.resistance(i, j, hi)
                  for _, i, j, lo, hi in spans)
    low, high = model.limits(spans)
    return decision(low[0], high[0], gain, covered)


def summary(rows, method):
    counts = Counter(r[method]["outcome"] for r in rows)
    return {"counts": {k: counts[k] for k in ("correct", "wrong", "ambiguous", "no_fit")},
            "outside_given_fit": [r["case"] for r in rows if r[method].get("outside")],
            "true_variant_fits": sum(1 for r in rows if r[method].get("true_variant_fits")),
            "wrong": [r["case"] for r in rows if r[method]["outcome"] == "wrong"]}


def compare_set(model, run, offset, expanded=None):
    rows = []
    gains, signals = selected(run)
    original = list(zip(model.identities, model.faces, strict=True))
    test = run["base_test"]
    protocol = test["protocol"]
    samples = [replay["synthetic"](signals, i, KEYS) for i in range(len(gains))]
    prepared = offsets["_prepare_many"](model.grids, model.error, offset, samples)
    if expanded is not None:
        widened = offsets["_prepare_many"](expanded[0], model.error, offset, samples)
    for i, case in enumerate(run["cases"]):
        key, face = variant(run, case)
        gain = Fraction(str(gains[i]))
        target = key, face, gain
        readings = samples[i]
        doc = {"source": f"Illustrative {test['cells']}-cell simulation, case {i}, R={float(face)} m² K/W",
               "specimen": run["specimen"], "profile": run["study"]["profile"], "pressure_Pa": protocol["pressure_Pa"],
               "contact_s": test["times_s"][-1], "rest_s": protocol["rest_s"], "samples": readings}
        row = {"case": i, "face_resistance_m2K_W": float(face), "target_gain_J_m2": float(gain),
               "mixing": key[0], "freeze_s": key[1], "interface_m2K_W": key[2], "readings": doc,
               "error_at_target": error_at_target(model, key, face, gain, readings),
               "points": points(model.grids, original, target, offset, prepared[i]),
               "between": continuous(model, target, offset, prepared[i])}
        if expanded is not None:
            row["expanded"] = points(*expanded, target, offset, widened[i])
        rows.append(row)
    methods = ["points", "between"] + (["expanded"] if expanded is not None else [])
    errors = [r["error_at_target"] for r in rows]
    return {"total": len(rows), "fixed_offset_K": offset,
            "summary": {method: summary(rows, method) for method in methods},
            "peak_abs_gain_error_J_m2": max(abs(e["gain_error_J_m2"]) for e in errors),
            "peak_abs_temperature_error_K": max(e["peak_temperature_error_K"] for e in errors),
            "sign_disagreement_at_true_variant": [r["case"] for r in rows if r["error_at_target"]["sign_disagrees"]],
            "cases": rows}


def extension(base, grids, targets, sets):
    """Find the smallest addition preserving every eight-reading segment decision."""
    model = segments["Segments"](base, grids)
    keys = sorted(set.intersection(*(set(c) for _, c in grids)))
    extras = [k for k in keys if k not in KEYS]
    check(len(keys) == 8 and len(extras) == 5, "expected the original three and five optional pairs")
    schedules = [sorted(KEYS + [k for j, k in enumerate(extras) if mask & (1 << j)])
                 for mask in range(1 << len(extras))]
    keep = set(range(len(schedules)))
    groups = []
    for name, run in targets.items():
        gains, signals = study["sensor_inputs"]([run])[0]
        samples = [replay["synthetic"](signals, i, keys) for i in range(len(gains))]
        for report in sets[name]:
            offset = report["fixed_offset_K"]
            # Every schedule is a restriction of these same eight observations.
            # Share one decimal scale, never a decision or an offset fit.
            prepared = offsets["_prepare_many"](grids, model.error, offset, samples)
            rows, changed = [], []
            misses = [[] for _ in schedules]
            for row in report["cases"]:
                i = row["case"]
                target = (*variant(run, run["cases"][i]), Fraction(str(gains[i])))
                full = continuous(model, target, offset, prepared[i])
                before = row["between"]
                check("last_use" in full and "last_use" in before,
                      f"cannot rank schedules without a fit on both grids for {name} case {i}")
                rows.append({"case": i, "full": full, "target": target})
                # With a fit on each grid, deleting constraints can only widen
                # the heat range. Equal endpoint decisions fix every superset
                # of the triple, even when both endpoints are ambiguous.
                if before["last_use"] == full["last_use"]:
                    continue
                check(before["last_use"] == "ambiguous", "inconsistent nested temperature fits")
                changed.append({"case": i, "samples": samples[i], "full": full})
                for mask, take in enumerate(schedules):
                    match = continuous(model, target, offset, prepared[i], take)
                    check("last_use" in match, "subset lost a full fit")
                    if match["last_use"] != full["last_use"]:
                        misses[mask].append(i)
                        keep.discard(mask)
            group = {"set": name, "fixed_offset_K": offset, "original": report["summary"]["between"],
                     "full": summary(rows, "full"), "changed": changed, "misses_by_mask": misses}
            groups.append((group, rows, prepared))

    # Keys sort by use, then probe before rest, then time within that phase.
    best = min(keep, key=lambda m: (m.bit_count(), schedules[m][-1], m))
    for group, rows, prepared in groups:
        for row in rows:
            match = continuous(model, row["target"], group["fixed_offset_K"],
                               prepared[row["case"]], schedules[best])
            check(match.get("last_use") == row["full"]["last_use"], "selected schedule lost a decision")
            row["selected"] = match
        group["selected"] = summary(rows, "selected")
    return {"scope": "Post hoc sign preservation for these simulated cases, conditional on keeping the triple.",
            "optional": extras, "preserving_masks": sorted(keep), "selected_mask": best,
            "samples": schedules[best], "added": [k for k in schedules[best] if k not in KEYS],
            "comparisons": [group for group, _, _ in groups]}


def challenge(shift=False, extend=False):
    base, all_grids = replay["archived"]()
    raw = replay["ARCHIVE"].read_bytes()
    check(hashlib.sha256(raw).hexdigest() == replay["SHA256"], "check the published foam experiment")
    fine, finest = map(json.loads, raw.splitlines()[4:6])
    check(base["study"]["error_K"] == .01, "expected the 0.010 K absolute error comparison")
    check_target(base, fine, base["study"]["face_grid_m2K_W"], 2)
    check_target(base, finest, [.034, .035, .036], 4)
    original = [selected(base), selected(fine)]
    model = segments["Segments"](base, original)
    targets = {"centres": fine, "finer": finest}
    expanded = None
    if shift:
        coarse, middle = shifted(base), shifted(fine)
        check_target(base, coarse, MIDPOINTS, None)
        check_target(base, middle, MIDPOINTS, 2)
        study["refinement"](coarse, middle)
        targets["midpoints"] = middle
        # Post hoc stress on original observations only. Keep the primary
        # shifted test disjoint from these added hypotheses.
        grids = [(g+h, {k: x[k]+y[k] for k in KEYS}) for (g, x), (h, y) in
                 zip(original, [selected(coarse), selected(middle)], strict=True)]
        expanded = grids, [variant(r, c) for r in (base, coarse) for c in r["cases"]]
    result = {"colour": "Estimated", "admitted": False, "grants": [], "attribution": base["evidence"]["attribution"],
              "scope": "Numerical comparison only. Observations and target use the same thermal model. "
                       "Primary hypotheses use records 4 and 5 only. Expanded adds shifted solves on original centres.",
              "archive_sha256": replay["SHA256"], "samples": KEYS, "error_K": model.error,
              "sets": {name: [compare_set(model, run, offset, expanded if name == "centres" else None)
                              for offset in (0, .008)] for name, run in targets.items()}}
    if extend:
        result["extension"] = extension(base, all_grids, targets, result["sets"])
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--midpoints", action="store_true", help="also run new thermal solves between knots")
    parser.add_argument("--extend", action="store_true", help="find the fewest extra pairs to match eight-pair decisions")
    args = parser.parse_args()
    try:
        print(json.dumps(challenge(args.midpoints, args.extend), allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, IndexError, AttributeError, ValueError,
            ImportError, subprocess.SubprocessError, RuntimeError) as err:
        print(json.dumps({"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(err),
                          "admitted": False, "grants": [],
                          "repair": "Check the simulation archive and data inventory. Use measured contact resistance "
                                    "and independently measured third-contact heats to test these scenarios."}))
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
