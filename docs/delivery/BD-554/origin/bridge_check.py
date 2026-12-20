"""Score the locked whole-box nitrogen test at fixed activity, then solve for equal mass."""

import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anchor
import bridge
import crossing_check as exchange
import crossing_response
import fluid
import grand_check as gc
import isobar_check
import score
import vapor_check
from study import check, refusal, report


def estimate(value, groups):
    """Delete each stream and each contiguous four-block batch. Keep both errors."""
    reps = [[value(w) for w in group] for group in groups]
    streams, batches = [float(gc.jackknife(r)) for r in reps]
    return {
        "stream_se": streams,
        "batch_se": batches,
        "se": max(streams, batches),
        "leave_stream_out": reps[0],
        "leave_batch_range": [min(reps[1]), max(reps[1])],
    }


def pressure(lock, hist, groups, draws):
    """Restricted vapor pressure at imposed z. The sampling weights are already corrected."""
    volume = lock["length_A"] ** 3
    x = lock["activity_A3_inv"] * volume
    scale = fluid.PA_PER_K_A3 * lock["T_K"] / volume
    end = lock["split_after"] + 1
    limits = lock["limits"]
    ref = lock["pressure_Pa"]
    sigma = limits["sigma"]

    def p(h, q):
        return vapor_check.pressure(h[:end], q, x, scale)

    def method(q, integration_se):
        value = p(hist, q)
        error = estimate(lambda h: p(h, q), groups)
        se = math.hypot(error["se"], integration_se)
        joint = math.hypot(se, lock["pressure_se_Pa"])
        return {
            "pressure_Pa": value,
            "sampling_Pa": error,
            "integration_se_Pa": integration_se,
            "se_Pa": se,
            "difference_Pa": value - ref,
            "difference_se_Pa": joint,
            "precise": 0 < se <= limits["max_relative_pressure_se"] * ref,
            "within": abs(value - ref) <= min(limits["relative_pressure"] * ref, sigma * joint),
        }

    short = [1, 1]
    old = method(short, 0.0)
    methods = {"S01": old}
    for name, samples in draws.items():
        q = anchor.partition(volume, *samples.mean(axis=0).tolist())
        err = float(
            gc.jackknife([p(hist, anchor.partition(volume, *d.tolist())) for d in gc.omissions(samples)])
        )
        new = method(q, err)
        delta = new["pressure_Pa"] - old["pressure_Pa"]
        paired = estimate(lambda h, prefix=q: p(h, prefix) - p(h, short), groups)
        paired_se = math.hypot(paired["se"], err)
        methods["S03_" + name] = {
            **new,
            "paired_shift_Pa": delta,
            "paired_se_Pa": paired_se,
            "paired_within": abs(delta) <= sigma * paired_se,
        }
    precise = all(m["precise"] for m in methods.values())
    if not precise:
        return {
            "resolved": False,
            "refusal": "FCHEM-RUNG-OUT-OF-DOMAIN",
            "cause": "inadequate pressure precision",
            "fix": "Resolve the first four count probabilities in independent exchange trajectories.",
            "se_Pa": {k: m["se_Pa"] for k, m in methods.items()},
        }
    return {
        "resolved": True,
        "methods": methods,
        "within": all(m["within"] and m.get("paired_within", True) for m in methods.values()),
    }


def equal_mass(lock, total, groups):
    """Re-solve for the crossing in every deletion. Use S01 as in the smaller box."""
    args = lock["activity_A3_inv"], lock["T_K"], lock["length_A"], lock["split_after"]
    point = exchange.coexistence(total, *args)
    reps = [[exchange.coexistence(w, *args) for w in group] for group in groups]
    out = {}
    for field, limit in lock["limits"]["equal_mass_relative"].items():
        se = max(float(gc.jackknife([r[field] for r in group])) for group in reps)
        row = isobar_check.evaluate(
            point[field], lock["equal_mass"][field], se, lock["equal_mass_se"][field], limit
        )
        out[field] = {
            **row,
            "exchange_SE": se,
            "beyond_3SE": abs(row["difference"]) > lock["limits"]["sigma"] * row["SE_difference"],
        }
    return out


def compare(sample, header, lock):
    rows = gc.rows(sample, header)
    jobs = header["jobs"]
    k = lock["split_after"]
    limits = lock["limits"]
    design = header["crossing"]
    core = design["vapor"], design["liquid"]
    check(len(rows) == len(jobs) == 6, "missing exchange streams")
    checked = [exchange.validate_stream(r, j, design, k, core) for r, j in zip(rows, jobs, strict=True)]
    streams = [s for _, s in checked]
    x = np.stack([w for w, _ in checked])
    hist = x[:, :, 0]
    total = x.sum(axis=(0, 1))
    counts = np.array([s["visits"] for s in streams])
    trips = sum(s["round_trips"] for s in streams)
    gates = {
        "trips_each": all(s["round_trips"] >= limits["trips_per_stream"] for s in streams),
        "trips_total": trips >= limits["trips"],
        "count_overlap": all(s["min_core_visits"] >= limits["core_visits_per_stream"] for s in streams),
    }
    result = report(
        schema="fchem.n2.bridge-score.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        lock_sha256=header["lock_sha256"],
        length_A=lock["length_A"],
        T_K=lock["T_K"],
        activity_A3_inv=lock["activity_A3_inv"],
        split_after=k,
        reference_log_ratio=lock["reference_log_ratio"],
        reference_se=lock["reference_se"],
        streams=streams,
        production_sweeps=int(counts.sum()),
        round_trips=trips,
        gates=gates,
    )
    if not all(gates.values()):
        return exchange.unresolved(result)

    def odds(h):
        return exchange.log_ratio(h, k)

    halves = np.split(hist, 2, axis=1)
    if any((a[:, :, : k + 1].sum() == 0 or a[:, :, k + 1 :].sum() == 0) for a in halves):
        gates["both_halves"] = False
        return exchange.unresolved(result)
    for stream, h in zip(streams, hist, strict=True):
        stream["log_ratio"] = odds(h.sum(axis=0))
    starts = [odds(hist[i::2].sum(axis=(0, 1))) for i in (0, 1)]
    times = [odds(a.sum(axis=(0, 1))) for a in halves]
    groups = exchange.omissions(x)
    hgroups = [[w[0] for w in group] for group in groups]
    error = estimate(odds, hgroups)
    se = error["se"]
    effective = min(float(counts.sum()), 4 / se**2) if se > 0 else 0
    kish = [float(total[0, sl].sum() ** 2 / total[2, sl].sum()) for sl in (slice(k + 1), slice(k + 1, None))]
    gates.update(
        kish=min(kish) >= limits["kish_per_phase"],
        precision=effective >= limits["balance_ESS"],
        starts=abs(starts[0] - starts[1]) <= limits["start_or_half_spread"],
        halves=abs(times[0] - times[1]) <= limits["start_or_half_spread"],
    )
    result.update(
        by_start=starts,
        by_time=times,
        kish_vapor=kish[0],
        kish_liquid=kish[1],
        balance_ESS=effective,
        log_ratio_error=error,
    )
    if not all(gates.values()):
        return exchange.unresolved(result)
    ratio = odds(total[0])
    diff = ratio - lock["reference_log_ratio"]
    joint = math.hypot(se, lock["reference_se"])
    p = total[0] / total[0].sum()
    z, t = lock["activity_A3_inv"], lock["T_K"]
    result.update(
        resolved=True,
        log_ratio=ratio,
        difference=diff,
        difference_se=joint,
        within=abs(diff) <= min(limits["absolute_log_odds"], limits["sigma"] * joint),
        unbiased_probability=p.tolist(),
        vapor_probability=float(p[: k + 1].sum()),
        liquid_probability=float(p[k + 1 :].sum()),
        exploratory_targets=crossing_response.estimates(
            crossing_response.TARGETS, total[0], hgroups, z, t, k
        ),
    )
    if counts[:, :4].min() < limits["min_visits_each_0_to_3_per_stream"]:
        result["pressure"] = {
            "resolved": False,
            "refusal": "FCHEM-RUNG-OUT-OF-DOMAIN",
            "cause": "inadequate low-count coverage",
            "fix": "Resolve all four anchor counts in every stream before comparing absolute pressures.",
        }
        return result
    gas = score.load_diagnostic("dilute.json")
    check(
        lock["references"]["dilute.json"] == score.DIAGNOSTICS["dilute.json"]
        and gas["numerical_agreement"] is True
        and gas["T_K"] == t
        and gas["interaction"] == lock["interaction"]
        and gas["cutoff_A"] == lock["cutoff_A"]
        and gas["B2_unit"] == "cm3/mol"
        and gas["B3_unit"] == "cm6/mol2",
        "mismatched periodic cluster model",
    )
    draws = anchor.periodic_draws(gas, lock["length_A"])
    result["pressure"] = pressure(lock, total[0], hgroups, draws)
    result["equal_mass"] = equal_mass(lock, total, groups)
    return result


def diagnose():
    header, _, lock = bridge.protocol()
    result = compare(score.load_diagnostic("N2.bridge.json"), header, lock)
    result["input_sha256"] = score.DIAGNOSTICS["N2.bridge.json"]
    return result


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(
            exc, "unresolved exchange test", "Check the original forecast, count ledgers and phase support."
        )
