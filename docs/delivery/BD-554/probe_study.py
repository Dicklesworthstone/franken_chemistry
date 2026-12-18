"""Compare finite-probe readings before the final use with the heat gain on that use."""
import argparse
import json
import runpy
import subprocess
from fractions import Fraction
from itertools import product
from math import isfinite, ulp
from pathlib import Path

foam = runpy.run_path(str(Path(__file__).with_name("foam_contact.py")))
cycles, check = foam["cycles"], foam["check"]


def signals(cases, controls):
    """Use the same resolved times for every case. Exclude the entire final contact."""
    columns = {}
    for use, session in enumerate(cases[0]["contacts"][:-1], 1):
        for j, sample in enumerate(session["trace"]):
            column = []
            for case in cases:
                control = controls[case["uniform_index"]]
                pair = [item["contacts"][use-1]["trace"][j] for item in (case, control)]
                if any(p["cell_scale_unresolved"] for p in pair):
                    break
                column.append(tuple(p["probe_center_K"] for p in pair))
            else:
                columns[use, "probe_center", sample["time_s"]] = column
        rest = [item["contacts"][use-1] for item in [*cases, *controls]]
        if not any(v["rest_unresolved"] for v in rest):
            columns[use, "rest_face", session["rest_s"]] = [
                (case["contacts"][use-1]["after_rest_face_K"],
                 controls[case["uniform_index"]]["contacts"][use-1]["after_rest_face_K"])
                for case in cases]
    check(any(key[1] == "probe_center" for key in columns), "need resolved readings before the last use")
    return columns


def paired_gap(a, b, error, allowances=2):
    """Maximum temperature gap and overlap of closed error intervals on both articles."""
    gap = max(abs(a[0]-b[0]), abs(a[1]-b[1]))
    limit = allowances * error
    # Binary subtraction can put 300.11 - 300.09 above 0.02. Near the
    # endpoint, decide using the decimal inputs. The guard covers rounding
    # both temperatures, their difference and the limit. It adds no tolerance.
    if abs(gap - limit) <= 4 * ulp(max(*a, *b, limit)):
        exact = max(abs(Fraction(str(x)) - Fraction(str(y))) for x, y in zip(a, b, strict=True))
        return float(exact), exact <= allowances * Fraction(str(error))
    return gap, gap <= limit


def pair_overlaps(sensors, i, j, error):
    """Each bit marks an overlapping sample for one fixed pair of histories."""
    overlaps, peaks = [], []
    for (a, left), (b, right) in product(sensors[i], sensors[j]):
        checks = [paired_gap(x[i], y[j], error) for x, y in zip(left, right, strict=True)]
        gaps = [d for d, _ in checks]
        overlaps.append(sum(1 << k for k, (_, overlap) in enumerate(checks) if overlap))
        peak = max(gaps, default=0.)
        if peak == 0:
            return overlaps, (0., a, b, None)
        peaks.append((peak, a, b, gaps.index(peak)))
    # The hardest grid combination sets the precision needed for this pair.
    return overlaps, min(peaks)


def minimum_samples(grids, error, *, matches=None, after=None):
    """Preserve every distinguishable opposing pair with the fewest paired observations."""
    check(1 <= len(grids) <= 2 and cycles["nonnegative"](error) and isfinite(2*error),
          "supply one or two grids and a finite absolute sensor error")
    keys = sorted(set.intersection(*(set(columns) for _, columns in grids)))
    n = len(grids[0][0])
    check(0 < n <= 512, "align the sensor cases")
    if after is None:
        check(matches is None and 1 <= len(keys) <= 16, "plan readings with 1 to 16 common resolved sampling times")
        matches = [range(n) for _ in grids]
    else:
        check(after in keys and matches is not None and len(matches) == len(grids),
              "align previous readings and matching grids")
        # Contact precedes rest on the same use, regardless of their durations.
        keys = [k for k in keys if k > after]
        check(len(keys) <= 16, "plan at most 16 remaining resolved sampling times")
    sensors = [[] for _ in range(n)]
    for grid, ((gains, columns), indices) in enumerate(zip(grids, matches, strict=True)):
        check(len(gains) == n and all(map(isfinite, gains)) and all(len(columns[k]) == n for k in keys)
              and 0 < len(indices) == len(set(indices)) <= n
              and all(type(i) is int and 0 <= i < n for i in indices), "align the sensor cases")
        trace = [columns[k] for k in keys]
        check(all(len(pair) == 2 and all(map(foam["positive"], pair)) for column in trace for pair in column),
              "need paired finite temperatures in kelvin")
        for i in indices:
            sensors[i].append((grid, trace))
    wins, losses = set(), set()
    for gains, _ in grids:
        # A change of sign puts the same case on both sides, as in refinement().
        for i, gain in enumerate(gains):
            if sensors[i]:
                (wins if gain > 0 else losses).add(i)

    # A bit represents one paired measurement. For a fixed pair of histories,
    # taking only overlapping readings cannot separate them. Each history stays
    # on one grid throughout, though the two histories may use different grids.
    full = (1 << len(keys)) - 1
    insufficient = bytearray(full+1)
    ambiguous = 0
    identical = 0
    closest = witness = None
    for i, j in product(sorted(wins), sorted(losses)):
        overlaps, (gap, a, b, k) = pair_overlaps(sensors, i, j, error)
        if full in overlaps:
            ambiguous += 1
        else:
            for mask in overlaps:
                insufficient[mask] = 1
        if after is not None:
            if gap == 0:
                identical += 1
            elif closest is None or gap < closest:
                closest = gap
                u, c, t = keys[k]
                witness = {"positive": i, "nonpositive": j, "grids": [a, b], "use": u, "channel": c, "time_s": t}

    # Subsets of an insufficient schedule also fail. Descending order propagates
    # every exclusion once, then the lowest mask breaks ties by earliest finish.
    best = full
    for mask in range(full, -1, -1):
        if insufficient[mask]:
            bits = mask
            while bits:
                insufficient[mask ^ (bits & -bits)] = 1
                bits &= bits-1
        elif mask.bit_count() <= best.bit_count():
            best = mask
    samples = [{"use": u, "channel": c, "time_s": t} for k, (u, c, t) in enumerate(keys) if best & (1 << k)]
    result = {"eligible": len(keys), "samples": samples, "opposite_pairs": len(wins)*len(losses),
              "indistinguishable_pairs": ambiguous}
    if after is not None:
        result.update(after={"use": after[0], "channel": after[1], "time_s": after[2]},
                      matching_cases=len(wins | losses), matching_histories_by_grid=list(map(len, matches)),
                      sign_changes=sorted(wins & losses),
                      precision={"identical_pairs": identical, "smallest_positive_gap_K": closest,
                                 "witness": witness})
    return result


def discrimination(gains, columns, error):
    """Opposite decisions overlap iff every pair of sensor intervals intersects."""
    wins = [i for i, gain in enumerate(gains) if gain > 0]
    losses = [i for i, gain in enumerate(gains) if gain <= 0]
    summary = {"positive": len(wins), "nonpositive": len(losses),
               "opposite_pairs": len(wins)*len(losses), "prefixes": []}
    if not wins or not losses:
        return summary
    pairs = [(a, b) for a in wins for b in losses]
    running = [0.]*len(pairs)
    overlapping = [True]*len(pairs)
    best = None
    times = sorted(columns)
    for i, (use, channel, time) in enumerate(times):
        col = columns[use, channel, time]
        checks = [paired_gap(col[a], col[b], error) for a, b in pairs]
        gaps = [d for d, _ in checks]
        overlapping = [prior and overlap for prior, (_, overlap) in zip(overlapping, checks, strict=True)]
        running = list(map(max, running, gaps))
        # One paired sample means the same channel on both articles.
        if best is None or min(gaps) > best["minimum_gap_K"]:
            best = {"use": use, "channel": channel, "time_s": time, "minimum_gap_K": min(gaps)}
        if i+1 == len(times) or times[i+1][0] != use:
            gap = min(running)
            a, b = pairs[running.index(gap)]
            summary["prefixes"].append({
                "through_use": use, "paired_samples": i+1,
                "indistinguishable_pairs": sum(overlapping),
                "closest_pair": {"positive_index": a, "nonpositive_index": b, "maximum_gap_K": gap},
                "best_single_sample": best,
            })
    return summary


def compatible(gains, columns, error, samples):
    """One complete history must fit every supplied observation of both probes."""
    keep = list(range(len(gains)))
    if samples is not None:
        check(isinstance(samples, list) and 1 <= len(samples) <= len(columns), "supply paired pre-final samples")
        seen = set()
        for row in samples:
            check(isinstance(row, dict) and row.keys() == {"use", "channel", "time_s", "candidate_K", "uniform_K"}
                  and type(row["use"]) is int and row["channel"] in ("probe_center", "rest_face")
                  and all(foam["positive"](row[k]) for k in ("time_s", "candidate_K", "uniform_K")),
                  "need a use number, channel, time and both temperatures in kelvin")
            key = row["use"], row["channel"], row["time_s"]
            check(key in columns and key not in seen, "need distinct resolved sampling times before the final use")
            seen.add(key)
            observed = row["candidate_K"], row["uniform_K"]
            keep = [i for i in keep if paired_gap(columns[key][i], observed, error, allowances=1)[1]]
        check(keep, "no single modeled history fits the paired readings within the declared error")
    return range_summary(keep, [gains[i] for i in keep])


def range_summary(keep, values):
    low, high = min(values), max(values)
    return {"case_indices": keep, "minimum_gain_J_m2": low, "maximum_gain_J_m2": high,
            "last_use": "positive" if low > 0 else "nonpositive" if high <= 0 else "ambiguous"}


def paired_samples(readings, specimen, name, test):
    if readings is None:
        return None
    protocol = test["protocol"]
    duty = {"pressure_Pa": protocol["pressure_Pa"], "contact_s": test["times_s"][-1],
            "rest_s": protocol["rest_s"]}
    check(readings.keys() == {"source", "specimen", "profile", "samples", *duty}
          and isinstance(readings["source"], str) and readings["source"].strip()
          and readings["specimen"] == specimen and readings["profile"] == name
          and all(foam["positive"](readings[k]) and readings[k] == v for k, v in duty.items())
          and isinstance(readings["samples"], list) and readings["samples"],
          "supply paired readings with a source, matching specimen, profile, pressure and duty")
    return readings["samples"]


def forecast(report, specimen, test, layout, study, compression=None, readings=None):
    required = {"profile", "face_grid_m2K_W", "freeze_grid_s", "error_K", "source"}
    check(study.keys() == required and isinstance(study["source"], str) and study["source"].strip(),
          "supply a profile, surface grid, freezing grid, sensor error and source")
    name, faces, error = study["profile"], study["face_grid_m2K_W"], study["error_K"]
    check(layout.keys() == {"profiles", "parts", "uniform", "interface_m2K_W", "source"}
          and isinstance(layout["profiles"], dict) and isinstance(name, str)
          and name.strip() and name != "uniform" and name in layout["profiles"],
          "select a named profile from a layout without surface overrides")
    check(isinstance(faces, list) and 1 <= len(faces) <= 32 and all(map(cycles["nonnegative"], faces))
          and len(set(faces)) == len(faces) and cycles["nonnegative"](error) and isfinite(2*error),
          "use distinct nonnegative surface resistances and an absolute error per sensor reading")
    check(isinstance(study["freeze_grid_s"], list), "supply an explicit grid of freezing times")
    rates = foam["freezing_times"](test["relaxation"], study["freeze_grid_s"])
    count = 2*len(rates)*len(layout["interface_m2K_W"])*len(faces)
    protocol = test["protocol"]
    check(type(protocol["cycles"]) is int and count <= 512
          and count*count*len(test["times_s"])*protocol["cycles"] <= 8000000,
          "reduce the number of sensor comparisons")
    samples = paired_samples(readings, specimen, name, test)
    surface = {f"surface-{i}": r for i, r in enumerate(sorted(faces))}
    design = dict(layout, profiles=dict.fromkeys(surface, layout["profiles"][name]), face_resistance_m2K_W=surface)
    out, options, mechanics = foam["layout_histories"](report, specimen, test, design, rates,
                                                        compression, record_probe=True)
    if mechanics is not None:
        out["compression"] = mechanics
    out["layout"] = dict(layout, profiles={name: layout["profiles"][name]})
    controls, cases, gains = out["uniform"], [], []
    for label, resistance in surface.items():
        for trial in options[label]:
            control = controls[trial["uniform_index"]]
            differences = [a["front_J_m2"]-b["front_J_m2"]
                           for a, b in zip(trial["contacts"], control["contacts"], strict=True)]
            check(all(map(isfinite, differences)), "need finite paired heat differences")
            cases.append(dict(trial, face_resistance_m2K_W=resistance, gain_J_m2=differences))
            gains.append(differences[-1])
    columns = signals(cases, controls)
    probe_only = {k: v for k, v in columns.items() if k[1] == "probe_center"}
    out.update(study=study, cases=cases, probe_only=discrimination(gains, probe_only, error),
               with_rest_face=discrimination(gains, columns, error),
               readings=readings, compatible=compatible(gains, columns, error, samples))
    return out


def refinement(base, fine):
    """Retain both heat predictions for any history compatible on either grid."""
    def identity(run, case):
        control = run["uniform"][case["uniform_index"]]
        return case["face_resistance_m2K_W"], case["interface_m2K_W"], control["mixing"], control["freeze_s"]

    keep = sorted(set(base["compatible"]["case_indices"]) | set(fine["compatible"]["case_indices"]))
    flips, fine_gains, values = [], [], []
    for i, (a, b) in enumerate(zip(base["cases"], fine["cases"], strict=True)):
        check(identity(base, a) == identity(fine, b), "unaligned surface or control during grid refinement")
        x, y = a["gain_J_m2"][-1], b["gain_J_m2"][-1]
        if (x > 0) != (y > 0):
            flips.append(i)
        if i in keep:
            values.extend((x, y))
        fine_gains.append(y)
    return {"test": fine["base_test"], "last_gain_J_m2": fine_gains, "sign_changes": flips,
            "fine_compatible": fine["compatible"], "combined": range_summary(keep, values)}


def sensor_inputs(grids):
    return [([c["gain_J_m2"][-1] for c in grid["cases"]], signals(grid["cases"], grid["uniform"]))
            for grid in grids]


def fixed_sensors(inputs, error, offset, samples=None, *, plan_readings=False, plan_next=False):
    compare = runpy.run_path(str(Path(__file__).with_name("probe_offsets.py")))["compare"]
    result = compare(inputs, error, offset, samples, plan=plan_next or (samples is None and plan_readings))
    if plan_next:
        result["next_plan"] = result.pop("plan")
    if plan_readings:
        result["reading_plan"] = (result.pop("plan") if samples is None else
                                  compare(inputs, error, offset, plan=True)["plan"])
    return result


def run(report, specimen, test, layout, study, compression=None, readings=None, *, refine=False, plan_readings=False,
        plan_next=False, offset_K=None):
    check(not plan_next or readings is not None, "--plan-next requires --readings")
    if offset_K is not None:
        check(cycles["nonnegative"](offset_K) and offset_K <= study["error_K"],
              "the fixed offset must be between zero and the total sensor error")
    base = forecast(report, specimen, test, layout, study, compression, readings)
    grids = [base]
    if refine:
        finer, protocol = cycles["resolution_grids"](test, test["protocol"], 2)[1]
        fine = forecast(report, specimen, dict(finer, protocol=protocol), layout, study, compression, readings)
        base["refinement"] = refinement(base, fine)
        grids.append(fine)
    if plan_readings or plan_next or offset_K is not None:
        inputs = sensor_inputs(grids)
    if offset_K is not None:
        base["fixed_sensors"] = fixed_sensors(inputs, study["error_K"], offset_K,
                                              None if readings is None else readings["samples"],
                                              plan_readings=plan_readings, plan_next=plan_next)
    if plan_readings:
        base["reading_plan"] = minimum_samples(inputs, study["error_K"])
    if plan_next:
        after = max((s["use"], s["channel"], s["time_s"]) for s in readings["samples"])
        matches = [grid["compatible"]["case_indices"] for grid in grids]
        base["next_plan"] = minimum_samples(inputs, study["error_K"], matches=matches, after=after)
    return base


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("specimen", help="PW05, PW1 or PUF-PCM5.0")
    cli.add_argument("test", help="foam contact test JSON")
    cli.add_argument("layout", help="layout file containing the selected profile")
    cli.add_argument("study", help="sensor and surface assumptions JSON")
    cli.add_argument("--compression", help="optional reversible compression model")
    cli.add_argument("--readings", help="paired probe midpoint or rest face temperatures from earlier uses")
    cli.add_argument("--refine", action="store_true", help="also evaluate twice the cells at half the time steps")
    cli.add_argument("--plan-readings", action="store_true",
                     help="find the fewest paired readings preserving every separable last-use sign comparison")
    cli.add_argument("--plan-next", action="store_true",
                     help="plan only future readings among histories still compatible with --readings")
    cli.add_argument("--offset-K", help="allocate this much of error_K to a fixed offset per article and channel")
    args = cli.parse_args()
    try:
        read, optional = cycles["read"], cycles["read_optional"]
        result = run(foam["inventory"](), args.specimen, read(args.test), read(args.layout), read(args.study),
                     optional(args.compression), optional(args.readings), refine=args.refine,
                     plan_readings=args.plan_readings, plan_next=args.plan_next,
                     offset_K=None if args.offset_K is None else float(args.offset_K))
        print(json.dumps(result, allow_nan=False))
    except (OSError, ImportError, subprocess.SubprocessError, ArithmeticError, KeyError, TypeError,
            IndexError, AttributeError, ValueError, RuntimeError) as err:
        print(json.dumps({"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(err),
                          "admitted": False, "grants": [],
                          "repair": "Check the test and sensor times. Measure both surface contacts, the join, "
                                    "loaded conductivity, phase curves and probe uncertainty. Use independent "
                                    "calorimetry on the final contact to test the forecast."}))
        raise SystemExit(2) from err
