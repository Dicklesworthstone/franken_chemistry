"""Signed isothermal trace integration. See ROUTE_TRACE.md."""

import json
import sys
from bisect import bisect_right
from copy import deepcopy
from fractions import Fraction as F
from hashlib import sha256
from itertools import pairwise
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_uncertainty as ledger
from thermal_estimates import DomainError, check, report

TRACE = (
    "Supply matched calibrated device and hardware-blank power with pretrigger baseline and bounded sample gaps."
)
BUDGET = "Measure differential heat leak, non-PV work and wall storage once and bound sensor response and tail."
MASS = "Measure active and dead mass separately in grams on the same assembled device."


def number(v):
    try:
        return ledger.number(v)
    except DomainError as exc:
        raise DomainError("invalid trace scalar", TRACE) from exc


def band(v):
    check(isinstance(v, list) and len(v) == 2, "expected simultaneous lower and upper limits", BUDGET)
    lo, hi = map(number, v)
    check(lo <= hi, "reversed limits", BUDGET)
    return lo, hi


def strings(v):
    return list(map(str, v))


def specific(q, m):
    values = [x / y for x in q for y in m]
    return strings([min(values), max(values)])


def primitive(times, values):
    """Exact integral of the continuous piecewise-linear interpolant, from times[0]."""
    areas = [F(0)]
    slopes = []
    for i in range(1, len(times)):
        dt = times[i] - times[i - 1]
        slopes.append((values[i] - values[i - 1]) / dt)
        areas.append(areas[-1] + dt * (values[i] + values[i - 1]) / 2)

    def at(t):
        check(times[0] <= t <= times[-1], "window exceeds instrument support", TRACE)
        i = min(bisect_right(times, t) - 1, len(times) - 2)
        d = t - times[i]
        return areas[i] + d * (values[i] + d * slopes[i] / 2)

    return at


def extrema(times, integral, baseline, trigger, duration, gain, drift):
    """Continuous timing uncertainty. On each interval both moving endpoints stay on fixed segments."""
    start, stop = trigger
    u, v = baseline
    center = (u + v) / 2
    mean = (integral(v) - integral(u)) / (v - u)

    def energy(t):
        return integral(t + duration) - integral(t) - mean * duration

    def drift_radius(t):
        return drift * duration * (t + duration / 2 - center)

    cuts = sorted({start, stop} | {z for x in times for z in (x, x - duration) if start < z < stop})
    lows, highs = [], []
    # Include interval endpoints, even for a single known trigger.
    for k in {1 - gain, 1 + gain}:
        for side, values in ((-1, lows), (1, highs)):

            def q(t, k=k, side=side):
                return k * energy(t) + side * drift_radius(t)

            values.extend(q(t) for t in cuts)
            for l, r in pairwise(cuts):
                # q(l + f*(r-l)) = q(l) + B f + A f²
                left, right, mid = q(l), q(r), q((l + r) / 2)
                quad = 2 * (left + right - 2 * mid)
                linear = right - left - quad
                if quad and 0 < (f := -linear / (2 * quad)) < 1:
                    values.append(q(l + f * (r - l)))
    midpoint = (start + stop) / 2
    return (min(lows), max(highs)), {
        "baseline_W": str(mean),
        "center_J": str(energy(midpoint)),
        "trigger_segments": len(cuts) - 1,
        "max_drift_J": str(drift_radius(stop)),
    }


def integrate(panel):
    check(
        isinstance(panel, dict)
        and set(panel)
        == {
            "origin",
            "device",
            "blank",
            "hardware",
            "blank_hardware",
            "active_g",
            "dead_g",
            "baseline_s",
            "activation_s",
            "terminal_s",
            "max_gap_s",
            "samples_s_W_W",
            "calibration",
            "budgets",
            "interpolation",
        }
        and panel["origin"] in ("synthetic", "observed")
        and panel["interpolation"] == "linear"
        and all(map(ledger.identifier, (panel["device"], panel["blank"], panel["hardware"])))
        and panel["device"] != panel["blank"]
        and panel["hardware"] == panel["blank_hardware"],
        "unmatched hardware, reused trace or unspecified interpolation",
        TRACE,
    )
    active, dead = band(panel["active_g"]), band(panel["dead_g"])
    check(active[0] > 0 and dead[0] >= 0, "nonphysical mass", MASS)
    whole = tuple(x + y for x, y in zip(active, dead, strict=True))
    samples = panel["samples_s_W_W"]
    check(
        isinstance(samples, list)
        and 3 <= len(samples) <= 512
        and all(isinstance(r, list) and len(r) == 3 and None not in r for r in samples),
        "missing, censored or oversized trace",
        TRACE,
    )
    t, p, b = (list(map(number, col)) for col in zip(*samples, strict=True))
    gap = number(panel["max_gap_s"])
    check(all(0 < y - x <= gap for x, y in pairwise(t)), "duplicate time or unsupported gap", TRACE)
    base = band(panel["baseline_s"])
    trigger = band(panel["activation_s"])
    terminal = number(panel["terminal_s"])
    check(
        t[0] <= base[0] < base[1] <= trigger[0] and terminal > 60 and trigger[1] + terminal <= t[-1],
        "missing baseline or incomplete late trace",
        TRACE,
    )
    cal = panel["calibration"]
    check(
        isinstance(cal, dict)
        and set(cal) == {"common_gain", "common_drift_W_s", "device_drift_W_s", "blank_drift_W_s"},
        "missing calibration",
        TRACE,
    )
    gain, shared, dp, db = (
        number(cal[k]) for k in ("common_gain", "common_drift_W_s", "device_drift_W_s", "blank_drift_W_s")
    )
    check(min(gain, shared, dp, db) >= 0 and gain < 1, "invalid calibration bounds", TRACE)
    device, blank = primitive(t, p), primitive(t, b)

    def difference(x):
        return device(x) - blank(x)

    budgets = panel["budgets"]
    check(isinstance(budgets, dict) and set(budgets) == {"60", "terminal"}, "missing energy budget", BUDGET)
    results = {}
    for label, duration in (("60", F(60)), ("terminal", terminal)):
        budget = budgets[label]
        check(
            isinstance(budget, dict)
            and set(budget)
            == {
                "work_in_J",
                "leak_in_J",
                "wall_storage_J",
                "response_device_J",
                "response_blank_J",
                "tail_device_J",
                "tail_blank_J",
                "independent_delta_H_J",
            },
            "unbounded or duplicate blank correction",
            BUDGET,
        )
        rp, rb, tp, tb = (
            number(budget[k]) for k in ("response_device_J", "response_blank_J", "tail_device_J", "tail_blank_J")
        )
        check(
            min(rp, rb, tp, tb) >= 0 and (label == "terminal" or tp == tb == 0),
            "invalid response or tail",
            BUDGET,
        )
        obs, raw_trace = extrema(t, device, base, trigger, duration, gain, shared + dp)
        ref, ref_trace = extrema(t, blank, base, trigger, duration, gain, shared + db)
        # Shared drift cancels before bounding. Optimize the actual contrast, not marginal intervals.
        diff, trace = extrema(t, difference, base, trigger, duration, gain, dp + db)
        work, leak, wall = (band(budget[k]) for k in ("work_in_J", "leak_in_J", "wall_storage_J"))
        raw = (obs[0] - rp - tp, obs[1] + rp + tp)
        blank_raw = (ref[0] - rb - tb, ref[1] + rb + tb)
        radius = rp + rb + tp + tb
        net = (diff[0] - radius, diff[1] + radius)
        absorbed = (net[0] + leak[0] - wall[1], net[1] + leak[1] - wall[0])
        enthalpy = (absorbed[0] + work[0], absorbed[1] + work[1])
        ref_enthalpy = budget["independent_delta_H_J"]
        if ref_enthalpy is not None:
            low, high = band(ref_enthalpy)
            check(low <= enthalpy[1] and high >= enthalpy[0], "energy imbalance at " + label, BUDGET)
        results[label] = {
            "cutoff_s": str(duration),
            "device_J": strings(raw),
            "blank_J": strings(blank_raw),
            "net_bath_J": strings(net),
            "corrected_heat_J": strings(absorbed),
            "delta_H_J": strings(enthalpy),
            "device_bath_J_per_device_g": specific(raw, whole),
            "corrected_J_per_active_g": specific(absorbed, active),
            "corrected_J_per_device_g": specific(absorbed, whole),
            "delta_H_J_per_active_g": specific(enthalpy, active),
            "independent_closure": "untested" if ref_enthalpy is None else "compatible",
            "raw": raw_trace,
            "reference": ref_trace,
            "differential": trace,
            "budget": deepcopy(budget),
        }
    return report(
        scope="conditional signed area under stated instrument support",
        origin=panel["origin"],
        inputs_sha256=sha256(trial.encode(panel)).hexdigest(),
        active_g=strings(active),
        whole_g=strings(whole),
        calibration=cal.copy(),
        activation_s=strings(trigger),
        baseline_s=strings(base),
        windows=results,
    )


def main():
    raw = sys.stdin.buffer.read(131073)
    check(len(sys.argv) == 1 and len(raw) <= 131072, "expected at most 128 KiB on stdin", TRACE)
    try:
        return integrate(json.loads(raw, object_pairs_hook=ledger.unique))
    except DomainError:
        raise
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid trace", TRACE) from exc


if __name__ == "__main__":
    trial.run(main)
