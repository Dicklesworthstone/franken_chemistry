"""Re-match the Q60 illustrative actuator pair on the same clock before comparing recovery."""
import argparse
import json
from math import cos, isfinite, pi, sin
from pathlib import Path
import runpy
import sys

import numpy as np

p = runpy.run_path(str(Path(__file__).resolve().with_name("power_loss.py")))
zero, check = p["zero"], p["check"]
PEAK_MM, TIME_MS = .002, .1
TICKS_PER_MS = 50
STEP_MS = 1./TICKS_PER_MS
MIN_EDGE_TICKS = 10*TICKS_PER_MS


def command(levels):
    """One raised cosine per slot, with independent rise and return durations on both grids."""
    check(len(levels) == 2 and 0 < levels[0][0] <= levels[1][0] <= 50., "invalid soft and firm rail peaks")
    knots = set()
    for _, rise, end in levels:
        check(10. <= rise <= end and 40. <= end <= 80., "unsupported pulse duration")
        for t in (rise, end):
            check(abs(t-round(t/STEP_MS)*STEP_MS) < 1.e-10, "pulse knot outside the common time grid")
            knots.add(t/100.)
        # Even when both knots are on the grid, e.g. 54.02 and 64.02 ms,
        # subtracting in milliseconds can lose the last bit of a 10 ms return.
        check(round(end/STEP_MS)-round(rise/STEP_MS) >= MIN_EDGE_TICKS, "unsupported pulse duration")

    def drive(t):
        if t >= .6:
            return 0., 0.
        slot = int(t*10.)
        v, rise, end = levels[slot % 2]
        ms = 1000.*t-100.*slot
        if ms <= 0. or ms >= end:
            return 0., 0.
        amplitude = zero["net"]["AMP"]*v/50.
        if ms == rise:
            return amplitude, 0.
        width, elapsed = (rise, ms) if ms < rise else (rise-end, ms-end)
        angle = pi*elapsed/width
        return .5*amplitude*(1.-cos(angle)), 500.*pi*amplitude*sin(angle)/width

    drive.knots = tuple(sorted(knots))
    return drive


def trial(levels, sigma, fine):
    return zero["trial"](zero["net"]["source"]()[.32], zero["pkg"]["geometry"](45., 4.2),
                         "reference", True, "B", .1, drive=command(levels), fine=fine,
                         conduction=(sigma, 10.*sigma, 30.))


def motion(row):
    """Keep each cycle's time origin. A second hit cannot be averaged into one."""
    check([s["level"] for s in row["states"]] == ["firm", "soft", "firm", "soft"],
          "unexpected scored slot sequence")
    records = []
    for s in row["states"]:
        enter, leave = s["entries_ms"], s["departures_ms"]
        if len(enter) != 1 or len(leave) != 1 or not 0. <= enter[0] < leave[0] < 100.:
            return None
        check(isfinite(s["peak_mm"]), "unresolved travel")
        records.append((s["peak_mm"], enter[0], leave[0], leave[0]-enter[0]))
    return records


def offsets(row, ref):
    a, b = motion(row), motion(ref)
    if not a or not b:
        return None
    return [[float(x-y) for x, y in zip(r, s, strict=True)] for r, s in zip(a, b, strict=True)]


def differences(row, ref):
    delta = offsets(row, ref)
    if delta is None:
        return None
    return np.array(delta).reshape(2, 2, 4).mean(axis=0)[::-1, :3]


def sensitivity(seed, sigma, ref, initial):
    # Perturb soft and firm together. This gives an approximate local
    # preconditioner only. Acceptance always solves the entire history.
    matrix = np.empty((2, 3, 3))
    base = differences(initial, ref)
    for j, step in enumerate((.25, .8, .8)):
        levels = seed.copy()
        levels[:, j] += step
        change = differences(trial(levels, sigma, False), ref)
        check(change is not None, "pulse perturbation changes contact topology")
        matrix[:, :, j] = (change-base)/step
    check(np.all(np.linalg.cond(matrix) < 1.e4), "unresolved pulse sensitivities")
    return np.linalg.inv(matrix)


def snap_times(update):
    """Project both pulse edges onto allowed ticks, in place."""
    rise, end = np.rint(update[:, 1:]/STEP_MS).T
    end = np.clip(end, 40*TICKS_PER_MS, 80*TICKS_PER_MS)
    update[:, 1] = STEP_MS*np.clip(rise, MIN_EDGE_TICKS, end-MIN_EDGE_TICKS)
    update[:, 2] = STEP_MS*end


def tune(ref, sigma, *, amplitudes_only=False):
    # Both commands start at the slot boundary. Deform the rising and
    # falling portions of the waveform without shifting a measured trace.
    volts = p["load"]("match.json")["Q59"]["soft_firm_V"]
    levels = np.array([[v, 30., 60.] for v in volts])
    inverse = None
    history = []
    for step in range(5):
        row = trial(levels, sigma, False)
        errors = differences(row, ref)
        history.append(dict(soft_firm=levels.tolist(), errors=offsets(row, ref)))
        if errors is None or step == 4:
            break
        if (np.max(abs(errors[:, 0])) < .0001 and
                (amplitudes_only or np.max(abs(errors[:, 1:])) < .01)):
            break
        if amplitudes_only:
            delta = np.zeros_like(levels)
            delta[:, 0] = errors[:, 0]/.045
        else:
            if inverse is None:
                inverse = sensitivity(levels, sigma, ref, row)
            delta = np.einsum("ijk,ik->ij", inverse, errors)
        update = levels-delta
        update[:, 0] = np.clip(update[:, 0], .01, 50.)
        snap_times(update)
        if (update[0, 0] > update[1, 0] or
                (np.max(abs(update[:, 0]-levels[:, 0])) < .001 and
                 np.array_equal(update[:, 1:], levels[:, 1:]))):
            break
        levels = update
    return levels, row, history


def ledger(row, port):
    # Four scored slots last 0.4 s. Receiver transfer is internal to
    # storage + damping and must not be billed a second time.
    def watts(key):
        return .0025*sum(s[key] for s in row["states"])

    losses = dict(relaxation_W=watts("heat_mJ"), damping_W=watts("viscous_mJ"),
                  opening_W=watts("opening_mJ"), compression_W=watts("compression_uJ")*.001,
                  joule_W=port["joule_W"])
    stored = watts("stored_mJ")
    gross, returned = port["gross_W"], port["returned_W"]
    gap = gross-returned-stored-sum(losses.values())
    check(gross > returned >= 0. and abs(gap) < 1.e-5, "electrical and mechanical ledgers differ")
    # Include absolute timings so an early and a late hit remain visible,
    # even in a rejected comparison where no unique durations exist.
    slots = [{key: s[key] for key in ("cycle", "level", "peak_mm", "peak_N",
                                      "entries_ms", "departures_ms", "R_um")} for s in row["states"]]
    return dict(slots=slots, gross_W=gross, returned_W=returned, storage_change_W=stored, **losses,
                residual_W=gap, receiver_W=row["load_W"], peak_A=port["peak_A"],
                field_MVm=row["max_field_MVm"], interlayer_MVm=row["interlayer_MVm"],
                strict=row["strict"], idle=row["idle"], worst_um=row["worst_um"])


def compare(polar, ordinary, sigma):
    terminal = p["match"]["account"](polar)
    terminal["joule_W"] = polar["joule_W"]
    return dict(errors=offsets(polar, ordinary),
                polar=dict(ledger(polar, terminal), final_q_mC_m2=polar["final_q_mC_m2"]),
                ordinary=ledger(ordinary, p["loss"](ordinary["port"], sigma)))


def mismatch(grid):
    if any(not grid[arm][key] for arm in ("ordinary", "polar") for key in ("strict", "idle")):
        return "contact sequence, reset or idle failed"
    errors = grid["errors"]
    if errors is None:
        return "missing or repeated contact"
    if max(abs(row[0]) for row in errors) > PEAK_MM:
        return "peak mismatch"
    if max(abs(t) for row in errors for t in row[1:]) > TIME_MS:
        return "contact timing mismatch"
    return None


def recovery(coarse, fine):
    """Return two model estimates only after accepting the same command on both grids."""
    for grid in (coarse, fine):
        reason = mismatch(grid)
        if reason:
            return None, reason
    for arm in ("ordinary", "polar"):
        for key in ("gross_W", "returned_W"):
            if not abs(coarse[arm][key]-fine[arm][key]) < 1.e-5:
                return None, "power drift on refinement"
    values = []
    slopes = []
    for grid in (coarse, fine):
        ordinary, polar = grid["ordinary"], grid["polar"]
        slope = ordinary["returned_W"]-polar["returned_W"]
        if abs(slope) <= 2.e-5:
            return None, "unresolved recovery sensitivity"
        cut = (ordinary["gross_W"]-polar["gross_W"])/slope
        if not 0. <= cut <= 1.:
            return None, "no common recovery crossover on both grids"
        values.append(cut)
        slopes.append(slope)
    if slopes[0]*slopes[1] <= 0. or abs(values[0]-values[1]) > .0001:
        return None, "crossover drift on refinement"
    return values, None


def rematch(ordinary, sigma, *, amplitudes_only=False):
    levels, coarse, trace = tune(ordinary[0], sigma, amplitudes_only=amplitudes_only)
    fine = trial(levels, sigma, True)
    zero["skin"]["resolved"](coarse, fine)
    grids = [compare(a, b, sigma) for a, b in zip((coarse, fine), ordinary, strict=True)]
    cuts, reason = recovery(*grids)
    return dict(sigma_S_m=sigma, soft_firm=levels.tolist(), tuning=trace, grids=grids,
                crossover_by_grid=cuts, unresolved=reason)


def study(sigmas, *, amplitudes_only=False):
    check(sigmas and all(s in p["SIGMA"] for s in sigmas), "use a Q60 conductivity")
    ordinary = [p["bench"](3., fine) for fine in (False, True)]
    zero["skin"]["resolved"](*ordinary)
    return dict(schema="quiet.rematch.v1", status="Estimated", admitted=False, grants=[],
                scope="Q60 hypothetical 10% B surface, ordinary k=3. Four scored slots, common return credit. "
                      "No driver overhead, rated data, usable field limit or whole-cycle efficiency claim.",
                amplitudes_only=amplitudes_only, peak_tolerance_mm=PEAK_MM, timing_tolerance_ms=TIME_MS,
                grid_order=["coarse", "fine"], soft_firm_columns=["volts", "peak_ms", "end_ms"],
                error_convention="polar minus ordinary, in slot order",
                error_columns=["peak_mm", "entry_ms", "departure_ms", "duration_ms"],
                cases=[rematch(ordinary, s, amplitudes_only=amplitudes_only) for s in sigmas])


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sigma", type=float, help="one Q60 conductivity in S/m (default: all five)")
    parser.add_argument("--amplitudes-only", action="store_true", help="retain the original 60 ms pulse shape")
    args = parser.parse_args(argv)
    try:
        result = study(p["SIGMA"] if args.sigma is None else [args.sigma],
                       amplitudes_only=args.amplitudes_only)
        print(json.dumps(result, allow_nan=False, default=lambda x: x.item()))
    except (ValueError, OSError, ArithmeticError, KeyError, RuntimeError, TypeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", admitted=False, grants=[],
                              reason=str(error), next="Check the Q60 grid, contact history and energy balance.")),
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
