"""Choose or replay paired observations using the published 50 kPa foam simulations."""
import argparse
import hashlib
import json
import re
import runpy
import subprocess
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
ARCHIVE = HERE.parents[1] / "lab-notebook/cooling-rate/probe.jsonl"
SHA256 = "15d657465a99e2fbc5060c8358d97086833281b21eb8346a7442a4a0232e5fd6"
study = runpy.run_path(str(HERE / "probe_study.py"))
offsets = runpy.run_path(str(HERE / "probe_offsets.py"))
check = study["check"]


def archive_runs(path=ARCHIVE):
    """Return both complete records, including the individual front heats."""
    raw = path.read_bytes()
    check(hashlib.sha256(raw).hexdigest() == SHA256, "expected the published cooling-rate/probe.jsonl bytes")
    base, fine = map(json.loads, raw.splitlines()[3:5])
    check(base["refinement"] == study["refinement"](base, fine)
          and all(row["colour"] == "Estimated" and row["admitted"] is False and row["grants"] == []
                  and row["readings"] is None and len(row["cases"]) == 132 for row in (base, fine)),
          "expected the paired 50 kPa simulations")
    return base, fine


def archived(path=ARCHIVE):
    base, fine = archive_runs(path)
    return base, study["sensor_inputs"]([base, fine])


def keys_for(take, grids):
    keys = []
    for value in take:
        use, channel, time = value.split(":")
        key = int(use), channel, float(time)
        check(key not in keys and all(key in cols for _, cols in grids),
              "choose distinct pre-final readings resolved on both grids")
        keys.append(key)
    return sorted(keys)


def synthetic(columns, case, keys):
    return [{"use": u, "channel": c, "time_s": t,
             "candidate_K": columns[u, c, t][case][0], "uniform_K": columns[u, c, t][case][1]}
            for u, c, t in keys]


def tally(gains, decisions):
    """Count a missing fit separately from either sign."""
    groups = {"correct_positive": [], "correct_nonpositive": [], "incorrect": [], "ambiguous": [], "no_fit": []}
    for i, (gain, decision) in enumerate(zip(gains, decisions, strict=True)):
        if decision is None:
            groups["no_fit"].append(i)
        elif decision == "ambiguous":
            groups["ambiguous"].append(i)
        elif (decision == "positive") == (gain > 0):
            groups["correct_" + decision].append(i)
        else:
            groups["incorrect"].append(i)
    return {"total": len(gains), "counts": {k: len(v) for k, v in groups.items()}, "cases": groups,
            "scope": "Finer simulation supplies both readings and target. Both grids enter the forecast."}


def score(grids, error, offset, keys):
    gains, fine = grids[1]
    subset = [(g, {k: cols[k] for k in keys}) for g, cols in grids]
    decisions = []
    for i in range(len(gains)):
        try:
            result = offsets["compare"](subset, error, offset, synthetic(fine, i, keys))
            decisions.append(result["last_use"])
        except offsets["NoFit"]:
            decisions.append(None)
    return tally(gains, decisions)


def compare_schedule(model, keys, offset):
    rows = model.centres(keys, offset)
    gains = model.gains[1]
    points = tally(gains, (r["points"].get("last_use") for r in rows))
    between = tally(gains, (r["between"].get("last_use") for r in rows))
    lost = [r["index"] for r in rows if r["points"].get("last_use") in ("positive", "nonpositive")
            and r["between"]["last_use"] == "ambiguous"]
    return {"samples": [{"use": u, "channel": c, "time_s": t} for u, c, t in keys],
            "fixed_offset_K": offset, "points": points, "between": between, "lost": lost, "cases": rows,
            "scope": "Estimated linear interpolation between simulated resistances. No interpolation error bound."}


def segment_model(base, grids):
    segments = runpy.run_path(str(HERE / "probe_segments.py"))
    return segments["Segments"](base, grids)


def no_fit(error, offset):
    return {"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(error), "fixed_offset_K": offset,
            "repair": "Check thermometer drift and contact resistance independently. Measure both third-contact heats."}


def sampled(grids, error, offset, samples, *, both, plan=False, centres=False):
    try:
        return offsets["compare"](grids, error, offset, samples, plan=plan, both=both and plan, centres=centres)
    except offsets["NoFit"] as err:
        if not both:
            raise
        result = no_fit(err, offset)
    # A fixed sensor can fail even when each individual reading is in bounds.
    # Retain the comparison on exactly these observations, without a joint plan.
    try:
        free = offsets["compare"](grids, error, 0, samples, plan=plan)
    except offsets["NoFit"] as err:
        result["free_error"] = no_fit(err, 0)
    else:
        result["free_error"] = {k: free[k] for k in ("case_indices", "last_use",
                                                     "minimum_gain_J_m2", "maximum_gain_J_m2")}
        if plan:
            result["free_error_plan"] = free["plan"]
    return result


def solve_resistance(base, grids, samples, offset, resistance, *, both=False):
    """Add one real solver knot and compare the observations to the enlarged set of histories."""
    faces = base["study"]["face_grid_m2K_W"]
    check(type(resistance) in (int, float) and min(faces) < resistance < max(faces) and resistance not in faces,
          "choose a new contact resistance strictly between two archived values")
    design = {**base["study"], "face_grid_m2K_W": [resistance],
              "source": "Additional simulated resistance requested for the 50 kPa paired comparison."}
    inventory = study["foam"]["inventory"]()
    runs = [study["forecast"](inventory, base["specimen"], test, base["layout"], design,
                              base["compression"]["assumptions"])
            for test in (base["base_test"], base["refinement"]["test"])]
    study["refinement"](*runs)  # Check that both resolutions pair the same variants.
    check(all(run["evidence"] == base["evidence"] and run["inventory"] == base["inventory"]
              and run["admitted"] is False and run["grants"] == [] for run in runs),
          "new simulation differs from the archived specimen or evidence")
    extra = study["sensor_inputs"](runs)
    merged = []
    for (gains, signals), (new_gains, new_signals) in zip(grids, extra, strict=True):
        check(signals.keys() == new_signals.keys(), "additional resistance changes resolved sampling times")
        merged.append((gains + new_gains, {k: old + new_signals[k] for k, old in signals.items()}))
    combined = sampled(merged, design["error_K"], offset, samples, both=both)
    if "refusal" in combined:
        return {"face_resistance_m2K_W": resistance, "combined": combined}
    first = len(base["cases"])
    keys = sorted((s["use"], s["channel"], s["time_s"]) for s in samples)
    alternatives = []
    for i, case in enumerate(runs[0]["cases"]):
        control = runs[0]["uniform"][case["uniform_index"]]
        alternatives.append({"case": first+i, "mixing": control["mixing"], "freeze_s": control["freeze_s"],
                             "interface_m2K_W": case["interface_m2K_W"],
                             "gain_J_m2_by_grid": [g[i] for g, _ in extra],
                             "predictions_by_grid": [synthetic(cols, i, keys) for _, cols in extra],
                             "matching_grids": [k for k, matches in enumerate(combined["matches_by_grid"])
                                                if any(row["case"] == first+i for row in matches)]})
    return {"face_resistance_m2K_W": resistance, "extra_cases": alternatives, "combined": combined,
            "scope": "Estimated heat solves added to both original grids. The new point is not a measurement."}


FACE = "layered_face_m2K_W"


def face_range(values, base):
    """Parse the written limits without rounding them through binary floating point."""
    check(isinstance(values, list) and len(values) == 2
          and all(isinstance(v, str) and re.fullmatch(r"0?\.[0-9]{1,18}", v) for v in values),
          f"give {FACE} as two decimal strings in m² K/W, e.g. [\"0.033\", \"0.0335\"]")
    lo, hi = map(Fraction, values)
    knots = base["study"]["face_grid_m2K_W"]
    check(Fraction(str(min(knots))) <= lo <= hi <= Fraction(str(max(knots))),
          "use ordered layered face limits within 0.030 to 0.040 m² K/W at 50 kPa")
    return lo, hi


def replay(offset, *, case=None, readings=None, take=None, score_all=False, both=False, centres=False,
           between=False, resistance=None, check_opposite=False, layered_face=None, plan_between=None):
    check(not check_opposite or resistance is None, "choose automatic or explicit resistance")
    # Only this replay consumes a face measurement. Never silently forward it
    # to the sampled planner or the solver that adds a hypothetical alternative.
    if isinstance(readings, dict) and FACE in readings:
        check(layered_face is None, "give the layered face range once, in the readings or on the command line")
        readings = readings.copy()
        layered_face = readings.pop(FACE)
        check(layered_face is not None, f"expected two decimal strings for {FACE}")
    if layered_face is not None:
        check(case is not None or readings is not None, "a layered face range requires --case or --readings")
        check(resistance is None and not check_opposite,
              "run an additional thermal solve separately from a layered face constraint")
    if plan_between is not None:
        check(plan_between in ("future", "archive"), "choose future or archive pairs")
        check(case is not None or readings is not None, "--plan-between requires --case or --readings")
        check(resistance is None and not check_opposite, "plan additional pairs separately from a new thermal solve")
    between = between or check_opposite or layered_face is not None or plan_between is not None
    base, grids = archived()
    test = base["base_test"]
    face = face_range(layered_face, base) if layered_face is not None else None
    profile, error = base["study"]["profile"], base["study"]["error_K"]
    result = {"colour": "Estimated", "admitted": False, "grants": [],
              "simulation": {"archive_sha256": SHA256, "records": [4, 5], "specimen": base["specimen"],
                             "profile": profile, "attribution": base["evidence"]["attribution"],
                             "protocol": test["protocol"], "error_K": error}}
    check(not take or case is not None or score_all, "--take requires --case or --score")
    check(not check_opposite or case is not None or readings is not None,
          "--check-opposite requires --case or --readings")
    check(not between or score_all or case is not None or readings is not None,
          "--between requires --score, --case or --readings")
    check(resistance is None or case is not None or readings is not None,
          "--check-resistance requires --case or --readings")
    check(not centres or (not take and readings is None), "--centres chooses the initial schedule")
    check(sum([case is not None, readings is not None, score_all]) <= 1, "choose one reading source")
    if case is not None or score_all:
        check(case is None or type(case) is int and 0 <= case < len(grids[1][0]), "choose a case from 0 through 131")
        if take:
            keys = keys_for(take, grids)
        else:
            planning = offsets["compare"](grids, error, offset, plan=True, both=both, centres=centres)
            schedule = planning.get("schedule", planning["plan"])["samples"]
            keys = [(s["use"], s["channel"], s["time_s"]) for s in schedule]
            check(keys, "no separable pairs at this precision, specify --take to replay a particular schedule")
        result["samples"] = [{"use": u, "channel": c, "time_s": t} for u, c, t in keys]
        if score_all:
            result["fixed_offset_K"] = offset
            model = segment_model(base, grids) if between else None
            for prefix, bound in [("", offset)] + ([("free_error_", 0)] if both else []):
                if model is None:
                    result[prefix+"score"] = score(grids, error, bound, keys)
                else:
                    comparison = compare_schedule(model, keys, bound)
                    result[prefix+"score"] = comparison["points"]
                    result[prefix+"comparison"] = comparison
            return result
        result["case"] = case
        readings = {"source": f"Illustrative simulation, record 5, case {case}", "profile": profile,
                    "specimen": base["specimen"], "pressure_Pa": test["protocol"]["pressure_Pa"],
                    "contact_s": test["times_s"][-1], "rest_s": test["protocol"]["rest_s"],
                    "samples": synthetic(grids[1][1], case, keys)}
    samples = study["paired_samples"](readings, base["specimen"], profile, test)
    result["readings"] = readings
    if face is not None:
        result["readings"] = dict(readings, layered_face_m2K_W=layered_face)
        result["constraint"] = {
            FACE: layered_face, "uniform_face_m2K_W": test["protocol"]["contact_resistance"],
            "scope": "Only conditioned results use the supplied range. One layered face resistance "
                     "for all three contacts at 50 kPa. No extrapolation or independent verification."}
    try:
        result["fixed_sensors"] = sampled(grids, error, offset, samples, plan=True, both=both,
                                          centres=centres and case is None)
    except offsets["NoFit"] as err:
        if not between and resistance is None:
            raise
        result["fixed_sensors"] = {"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(err),
                                   "repair": "Check additional resistances and measure contact resistance independently."}
    if resistance is not None:
        result["direct"] = solve_resistance(base, grids, samples, offset, resistance, both=both)
    if between:
        model = segment_model(base, grids)
        try:
            result["between"] = model.describe(samples, offset)
        except model.NoFit as err:
            if not both and resistance is None and face is None:
                raise
            result["between"] = no_fit(err, offset)
        if both:
            try:
                result["between_free_error"] = model.describe(samples, 0)
            except model.NoFit as err:
                result["between_free_error"] = no_fit(err, 0)
        if face is not None:
            for suffix, bias in [("", offset)] + ([("_free_error", 0)] if both else []):
                try:
                    result["conditioned"+suffix] = model.describe(samples, bias, face=face)
                except model.NoFit as err:
                    result["conditioned"+suffix] = no_fit(err, bias)
        if plan_between is not None:
            follow = runpy.run_path(str(HERE / "probe_followup.py"))["plan"]
            target = "conditioned" if face is not None else "between"
            for suffix, bias in [("", offset)] + ([("_free_error", 0)] if both else []):
                row = result[target+suffix]
                if "refusal" not in row:
                    row["follow_up"] = follow(model, samples, bias, plan_between, face=face)
        decision = result["fixed_sensors"].get("last_use")
        if decision in ("positive", "nonpositive") and result["between"].get("last_use") == "ambiguous":
            proposal = model.opposing_point(model.fit(samples, offset), decision)
            result["between"]["opposing_point"] = proposal
        else:
            proposal = None
        if check_opposite and proposal is not None:
            direct = solve_resistance(base, grids, samples, offset, proposal["face_resistance_m2K_W"])
            candidate, = [row for row in direct["extra_cases"] if all(
                row[k] == proposal[k] for k in ("mixing", "freeze_s", "interface_m2K_W"))]
            gain = candidate["gain_J_m2_by_grid"][proposal["gain_grid"]]
            fits = proposal["fit_grid"] in candidate["matching_grids"]
            opposite_fits = [k for k in candidate["matching_grids"]
                             if (candidate["gain_J_m2_by_grid"][k] > 0) != (decision == "positive")]
            direct["opposing_case"] = {"case": candidate["case"], "fits": fits, "gain_J_m2": gain,
                                       "opposite_on_fitting_grids": opposite_fits,
                                       "opposite_reproduced": fits and (gain > 0) != (decision == "positive")}
            result["direct"] = direct
        elif check_opposite:
            result["direct"] = {"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN",
                                "reason": "no interior opposing point for a definite sampled sign",
                                "repair": "Measure the contact resistance and both third-contact heats."}
    # An interpolated fit can exist without a sampled fit. A direct solve
    # can likewise add a new fit. Never replace the requested model by a
    # successful free-error comparison when deciding the command status.
    primary = result["direct"]["combined"] if resistance is not None else result.get("between", result["fixed_sensors"])
    if face is not None:
        primary = result["conditioned"]
    if "refusal" in primary.get("follow_up", {}):
        primary = primary["follow_up"]
    if "refusal" in primary:
        result.update({k: primary[k] for k in ("refusal", "reason", "repair")})
    return result


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--offset-K", default="0", help="fixed component of the 0.010 K error per article and channel")
    cli.add_argument("--both", action="store_true",
                     help="plan at both offsets or also report free error when the requested offset has no fit")
    cli.add_argument("--centres", action="store_true",
                     help="also preserve full-schedule decisions at unperturbed finer-grid readings (retrospective)")
    cli.add_argument("--between", action="store_true",
                     help="fit a continuous piecewise-linear resistance model to --case, --readings or --score")
    cli.add_argument("--layered-face-m2K-W", dest="layered_face", action="append", nargs=2, metavar=("LO", "HI"),
                     help="restrict the interpolated histories to this closed range of layered front contact "
                          "resistance (m² K/W, 0.030 to 0.040). Requires --case or --readings")
    cli.add_argument("--plan-between", action="append", metavar="{future,archive}",
                     help="find the fewest extra pairs that settle the sign for all two-grid fits, or show "
                          "opposite histories. Use future for later times, archive to include earlier log entries")
    solve = cli.add_mutually_exclusive_group()
    solve.add_argument("--check-resistance", help="add one new thermal solve on each grid at this resistance in m² K/W")
    solve.add_argument("--check-opposite", action="store_true",
                       help="use --between and re-solve a proposed reversal of the sampled sign if available")
    source = cli.add_mutually_exclusive_group()
    source.add_argument("--case", help="use synthetic finer-grid readings from a zero-based case")
    source.add_argument("--readings", help="paired readings JSON for the same protocol, or - for stdin")
    source.add_argument("--score", action="store_true", help="replay all 132 finer-grid simulations")
    cli.add_argument("--take", nargs="+", help="use:channel:time_s entries for --case or --score (default: minimum plan)")
    args = cli.parse_args()
    try:
        check(not args.layered_face or len(args.layered_face) == 1, "give one layered face range")
        check(not args.plan_between or len(args.plan_between) == 1, "choose a single --plan-between mode")
        result = replay(float(args.offset_K), case=int(args.case) if args.case is not None else None,
                        readings=study["cycles"]["read_observations"](args.readings),
                        take=args.take, score_all=args.score, both=args.both, centres=args.centres, between=args.between,
                        resistance=None if args.check_resistance is None else float(args.check_resistance),
                        check_opposite=args.check_opposite, layered_face=args.layered_face and args.layered_face[0],
                        plan_between=args.plan_between and args.plan_between[0])
        print(json.dumps(result, allow_nan=False))
        if "refusal" in result:
            return 2
    except (OSError, ArithmeticError, KeyError, TypeError, IndexError, AttributeError, ValueError,
            ImportError, subprocess.SubprocessError, RuntimeError) as err:
        print(json.dumps({"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(err),
                          "admitted": False, "grants": [],
                          "repair": "Check the 50 kPa protocol, archive, paired readings and calibration bounds. "
                                    "Measure both third-contact heats independently to test the forecast."}))
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
