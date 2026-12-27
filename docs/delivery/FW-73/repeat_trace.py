"""Check the two FW-73 contacts against separate paired interval-mean flux records."""
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
plate = runpy.run_path(str(HERE.parent / "FW-82" / "breathe.py"))
bins = plate["contact"]
check, fields, number = (bins[k] for k in ("check", "fields", "number"))
POOLED = bins["POOLED"]
REPLAY = "FCHEM-GYM-REPLAY-DIFFERS"
COLUMNS = ["start_s", "end_s", "rival_W_m2", "reference_W_m2"]
ROLES = ("rival", "reference")
STAGES = ("first_1800s", "after_rest", "repeat_1800s")
GUIDE = ("Use the same two coupons, meter, signed interval means and FW-73 duty. "
         "See first-rest.json, second-contact.json and ACCURACY.md.")


def read(path, limit):
    if path == "-":
        raw = sys.stdin.buffer.read(limit+1)
    else:
        file = Path(path)
        check(file.is_file(), "Supply a regular file or - for one input")
        with file.open("rb") as stream:
            raw = stream.read(limit+1)
    check(0 < len(raw) <= limit, f"Expected a nonempty record up to {limit} bytes", "FCHEM-WK-BUDGET")
    return raw


def saved_answer(path):
    raw = read(path, 2*plate["LIMIT"])
    try:
        doc = json.loads(raw.decode("utf-8"), object_pairs_hook=plate["unique"])
    except (ValueError, RecursionError) as exc:
        raise bins["Invalid"]("Malformed saved prediction", REPLAY) from exc
    check(isinstance(doc, dict) and "trace" in doc and "rest_meter" in doc and "repeat_check" not in doc,
          "Expected a saved first-contact and rest prediction", REPLAY)
    return raw


def decode(raw, schema, names):
    reject = plate["reject_number"]
    try:
        data = json.loads(raw.decode("utf-8"), object_pairs_hook=plate["unique"],
                          parse_float=reject, parse_int=reject, parse_constant=reject)
    except (UnicodeError, json.JSONDecodeError, RecursionError) as exc:
        raise bins["Invalid"]("Malformed flux record") from exc
    fields(data, "schema origin source flux_columns " + names, "flux record")
    check(data["schema"] == schema and data["origin"] in ("reported", "synthetic")
          and plate["named"](data["source"]), "Give the record format, origin and source")
    check(data["flux_columns"] == COLUMNS, "Give times then rival and reference fluxes in W/m²", POOLED)
    return data


def early(raw, args, scenario, rest_s):
    data = decode(raw, "fchem.first-rest.v1", "articles duty meter error_J_m2 first rest")
    duty = data["duty"]
    room = F(str(scenario["recharge.room_C"])) + F("273.15")
    expected = dict(initial_foam_K=room, contact_s=1800, rest_s=rest_s, rest_K=room,
                    contact_K=F(str(scenario["contact.temperature_C"])) + F("273.15"),
                    contact_resistance_m2K_W=F(str(scenario["contact.resistance_m2K_W"])),
                    rest_resistance_m2K_W=F(str(scenario["recharge.surface_resistance_m2K_W"])),
                    loaded_thickness_m=F(str(scenario["foam.thickness_m"])))
    fields(duty, "initial_branch rear " + " ".join(expected), "first and rest duty")
    check(duty["initial_branch"] == "warming" and duty["rear"] == scenario["contact.rear"]
          and all(number(duty[k]) == v for k, v in expected.items()), "Trace duty differs from the simulation", POOLED)
    fields(data["articles"], "rival reference", "article pair")
    targets = [(args.melting_C, args.fusion_J_g), (F(str(scenario["reference_candidate.melting_point_C"])),
                                                  F(str(scenario["reference_candidate.fusion_heat_J_g"])))]
    for role, point in zip(ROLES, targets, strict=True):
        article = data["articles"][role]
        fields(article, "coupon lot melting_C fusion_J_g", role)
        check(plate["named"](article["lot"])
              and (number(article["melting_C"]), number(article["fusion_J_g"])) == point,
              "Match both materials, lots and roles to this comparison", POOLED)
    check(len({plate["coupon_key"](a["coupon"]) for a in data["articles"].values()}) == 2,
          "Use two distinct contact coupons", POOLED)
    gain, zero = bins["calibration"](data["meter"], plate["named"], F(1))
    error = number(data["error_J_m2"])
    check(error >= 0, "Give the absolute integrated indication error per stage", bins["DOMAIN"])
    first = bins["integrate"](data["first"], expected["contact_s"])
    rest = bins["integrate"](data["rest"], rest_s)
    record = {k: v for k, v in data.items() if k not in ("first", "rest")}
    record.update(input_sha256=sha256(raw).hexdigest(), source_documents_verified=False)
    return record, (*gain, *zero, error), first, rest


def later(raw, trace):
    data = decode(raw, "fchem.second-contact.v1", "first_rest_sha256 coupons contact_s direction repeat")
    check(data["first_rest_sha256"] == trace["input_sha256"] and data["origin"] == trace["origin"]
          and data["coupons"] == {r: trace["articles"][r]["coupon"] for r in ROLES},
          "Repeat trace belongs to a different earlier record, origin or pair", POOLED)
    duration = number(data["contact_s"])
    check(duration == number(trace["duty"]["contact_s"]) and data["direction"] == "into-foam",
          "Repeat duty or flux direction differs", POOLED)
    return data["source"], bins["integrate"](data["repeat"], duration)

def sign(interval):
    lo, hi = interval
    return "rival" if lo > 0 else "reference" if hi < 0 else "unresolved"


def measured(indicated, meter, duration):
    """Independent of the forecast. Positive gain and equal times cancel the zero in the contrast."""
    g0, g1, z0, z1, error = meter
    gains, errors = (g0, g1), (-error, error)
    heats = {}
    for role, value in zip(ROLES, indicated, strict=True):
        readings = [g*(value-duration*z-e) for g, z, e in product(gains, (z0, z1), errors)]
        heats[role] = min(readings), max(readings)
    delta = [g*(indicated[0]-indicated[1]-a+b) for g, a, b in product(gains, errors, errors)]
    contrast = min(delta), max(delta)
    return dict(indicated_J_m2=dict(zip(ROLES, indicated, strict=True)), calibrated_J_m2=heats,
                rival_minus_reference_J_m2=contrast, leader=sign(contrast))


def histories(report, prepared, api, repeat=None):
    """Never combine stages from different meshes. Keep the wider sensitivity exercise separate."""
    _, meter, first, rest = prepared
    contact = report["protocol"]["contact_s"]
    seconds = (contact, report["protocol"]["rest_s"], contact)
    readings = (first, rest, repeat or (None, None))
    tolerance = F(str(report["balance_tolerance_J_m2"]))

    def fit(heats):
        settings, conflict = api["calibration"](heats, meter, seconds, readings)
        if conflict:
            return dict(compatible=False, conflict_by_stage=conflict)
        if repeat is not None:
            witness = api["witness"](settings[0], heats, seconds, readings, meter[-1])
            return dict(compatible=True, witness=witness)
        pairs = api["possible_pairs"](settings, heats[STAGES[-1]], contact, readings[-1], meter[-1])
        return dict(compatible=True, repeat_indicated_pairs_J_m2=pairs)

    def one_grid(grid):
        heats = {}
        for stage in STAGES:
            pair = [F(str(grid[r][stage]["front_J_m2"])) for r in ROLES]
            heats[stage] = [(q, q) for q in pair]
        delta = heats["repeat_1800s"][0][0]-heats["repeat_1800s"][1][0]
        return dict(cells=grid["cells"], repeat_difference_J_m2=delta,
                    repeat_leader=sign((delta-2*tolerance, delta+2*tolerance)), **fit(heats))

    answers = []
    for case in report["cases"]:
        wide = {s: [api["stress"](case, s, r, tolerance) for r in ROLES] for s in STAGES}
        answers.append(dict(rival_shift_K=case["rival_shift_K"], reference_shift_K=case["reference_shift_K"],
                            grids=[one_grid(g) for g in case["grids"]], sensitivity=fit(wide)))
    return answers


def predict(report, prepared, api):
    sources = ("repeat.py", "rest_meter.py", "repeat_trace.py", "accuracy.py", "decision.py",
               "../FW-82/breathe.py", "../FW-82/contact_gains.py", "../FW-82/recharged.py",
               "../BD-554/slab.py", "../BD-554/melt_window.py")
    return dict(prepared[0], source_sha256={f: sha256((HERE / f).read_bytes()).hexdigest() for f in sources},
                forecasts=histories(report, prepared, api),
                scope="Each grid carries its own state and one meter through both contacts and the rest. "
                      "The separate sensitivity ranges admit additional heat combinations. "
                      "Totals only. No test of within-stage shape, custody, comfort or latent recovery.")


def compare_pair(forecast, indicated, geometry):
    """Distance from the held record to the untouched earlier prediction, in indicated J/m²."""
    if not forecast["compatible"]:
        return dict(compatible=False, conflict_by_stage=forecast["conflict_by_stage"])
    pairs = forecast["repeat_indicated_pairs_J_m2"]
    separate = {}
    for role, value, axis in zip(ROLES, indicated, zip(*pairs, strict=True), strict=True):
        separate[role] = min(axis) <= value <= max(axis)
    gap = geometry["least_error"](pairs, [indicated], [(F(0), F(0))])
    return dict(compatible=gap == 0, individual_fit=separate, minimum_worst_gap_J_m2=gap)


def check_forecasts(earlier, fits, indicated, api):
    for predicted, observed in zip(earlier, fits, strict=True):
        for prior, trial in zip([*predicted["grids"], predicted["sensitivity"]],
                                [*observed["grids"], observed["sensitivity"]], strict=True):
            result = compare_pair(prior, indicated, api["geometry"])
            if result["compatible"] != trial["compatible"]:
                raise ArithmeticError("forecast region and shared meter reconstruction disagree")
            trial.update(result)


def against(report, prepared, api, saved, second, expected):
    check(saved in (expected, expected+b"\n", expected+b"\r\n"),
          "Saved first-contact and rest forecast differs", REPLAY)
    check(report["rest_meter"]["repeat_leader"] is not None,
          "No compatible earlier history to test", bins["DOMAIN"])
    raw = read(second, plate["LIMIT"])
    return dict(score(report, prepared, api, raw), forecast_sha256=sha256(saved).hexdigest())


def score(report, prepared, api, raw):
    forecast = report["rest_meter"]["repeat_leader"]
    source, samples = later(raw, report["trace"])
    observed = measured(samples, prepared[1], report["protocol"]["contact_s"])
    actual = observed["leader"]
    verdict = ("unresolved" if "unresolved" in (forecast, actual) else
               "agrees" if actual == forecast else "disagrees")
    fits = histories(report, prepared, api, samples)
    check_forecasts(report["trace"]["forecasts"], fits, samples, api)
    return dict(input_sha256=sha256(raw).hexdigest(), source=source, observed=observed,
                sign_check=verdict, cases=fits,
                any_grid_fit=any(g["compatible"] for c in fits for g in c["grids"]),
                sensitivity_fit=any(c["sensitivity"]["compatible"] for c in fits),
                next_step="Check the absolute heat on each face and the unloaded zero through all three stages. "
                          "Measure the melt fraction separately before attributing any change to freezing.")


def display(report):
    trace = report["trace"]
    ids = " and ".join(trace["articles"][k]["coupon"] for k in ROLES)
    lines = [f"Paired traces · {trace['origin']} · {ids}", trace["scope"]]
    for case in trace["forecasts"]:
        cells = [str(g["cells"]) for g in case["grids"] if g["compatible"]]
        shifts = f"{case['rival_shift_K']:.12g}, {case['reference_shift_K']:.12g}"
        lines.append(f"Shifts {shifts} K · grids matching both earlier stages (cells) · {', '.join(cells) or 'none'}")
    if "repeat_check" not in report:
        if report["rest_meter"]["repeat_leader"] is None:
            return lines + ["No compatible earlier history. Check the records before testing a second contact."]
        return lines + ["Save this result with --json before inspecting the second contact."]
    comparison = report["repeat_check"]
    observed = comparison["observed"]
    lo, hi = observed["rival_minus_reference_J_m2"]
    lines.append(f"Repeat trace · rival minus reference [{lo}, {hi}] J/m² · {observed['leader']} · "
                 f"sign check {comparison['sign_check']}")
    lines.append(f"All six totals at one setting · any grid {comparison['any_grid_fit']} · "
                 f"sensitivity {comparison['sensitivity_fit']}")
    for case in comparison["cases"]:
        for row in [*case["grids"], case["sensitivity"]]:
            if "minimum_worst_gap_J_m2" not in row:
                continue
            stage = f"{row['cells']} cells" if "cells" in row else "sensitivity"
            shifts = f"{case['rival_shift_K']:.12g}, {case['reference_shift_K']:.12g}"
            gap = float(row["minimum_worst_gap_J_m2"])
            lines.append(f"Shifts {shifts} K · {stage} · closest worst gap {gap:.7g} J/m²")
    return lines + [comparison["next_step"]]
