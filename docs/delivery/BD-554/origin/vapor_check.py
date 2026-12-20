"""Score the locked confined gas forecast with new whole-pair samples only."""

import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anchor
import fluid
import grand_check as gc
import score
import vapor
import vapor_lock
from study import check, refusal, report


def counts(sample, header):
    jobs = header["jobs"]
    rows = gc.rows(sample, header)
    check(len(rows) == len(jobs) == 2 * vapor_lock.PAIRS, "incomplete vapor replicates")
    histograms = []
    for row, job in zip(rows, jobs, strict=True):
        gc.moments(row, job)
        histograms.append(np.sum([b["counts"] for b in row["records"]], axis=0))
    return np.array(histograms).reshape(vapor_lock.PAIRS, 2, vapor_lock.TOP + 1)


def pressure(hist, q, x, scale):
    """Log restricted grand sum from the measured probability of the known prefix."""
    check(
        len(hist) >= len(q) >= 2
        and np.isfinite(hist).all()
        and np.all(hist >= 0)
        and hist[: len(q)].sum() > 0
        and x > 0
        and scale > 0,
        "insufficient vapor support",
        "Resolve the first gas counts in every deletion group.",
    )
    known = np.polynomial.polynomial.polyval(x, q)
    return scale * math.log(known * hist.sum() / hist[: len(q)].sum())


def criterion(lock, value, se, ratio, shift, paired_se):
    prediction = lock["pressure_Pa"]
    diff = value - prediction
    joint = math.hypot(lock["SE_Pa"], se)
    tests = {
        "relative": bool(abs(diff) <= lock["relative_limit"] * prediction),
        "agreement": bool(abs(diff) <= lock["max_sigma"] * joint),
        "precision": bool(0 < se <= lock["max_relative_SE"] * prediction),
        "gain": bool(0 < ratio <= lock["max_SE_ratio"]),
        "paired": bool(abs(shift) <= lock["max_sigma"] * paired_se),
    }
    return {"difference_Pa": diff, "difference_se_Pa": joint, "checks": tests, "within": all(tests.values())}


def estimate(lock, samples, draws):
    volume = lock["length_A"] ** 3
    x = lock["activity_A3_inv"] * volume
    scale = fluid.PA_PER_K_A3 * lock["T_K"] / volume
    total = samples.sum(axis=(0, 1))
    leave = total - samples.sum(axis=1)
    q = anchor.partition(volume, *draws.mean(axis=0).tolist())

    def values(h):
        return np.array([pressure(h, q[:2], x, scale), pressure(h, q, x, scale)])

    old, new = values(total)
    rep = np.array([values(h) for h in leave])
    old_se, sample_se = gc.jackknife(rep)
    check(old_se > 0, "degenerate vapor uncertainty")
    error = gc.jackknife(
        [pressure(total, anchor.partition(volume, *r.tolist()), x, scale) for r in gc.omissions(draws)]
    )
    se = math.hypot(sample_se, error)
    paired = math.hypot(gc.jackknife(rep[:, 1] - rep[:, 0]), error)
    starts = [values(h).tolist() for h in samples.sum(axis=0)]
    return {
        "Q_over_Vn": q.tolist(),
        "by_start_old_new_Pa": starts,
        "old_Pa": old,
        "old_se_Pa": old_se,
        "pressure_Pa": new,
        "se_Pa": se,
        "sample_se_Pa": sample_se,
        "integration_se_Pa": error,
        "se_ratio": se / old_se,
        "shift_Pa": new - old,
        "paired_se_Pa": paired,
        **criterion(lock, new, se, se / old_se, new - old, paired),
    }


def diagnose():
    lock = score.load_diagnostic("vapor-lock.json")
    header, _ = vapor.protocol()
    gas = score.load_diagnostic("dilute.json")
    check(
        gas["numerical_agreement"] is True
        and gas["T_K"] == lock["T_K"]
        and gas["interaction"] == lock["interaction"]
        and gas["cutoff_A"] == lock["cutoff_A"]
        and gas["B2_unit"] == "cm3/mol"
        and gas["B3_unit"] == "cm6/mol2"
        and gas["direct"]["columns"][:2] == ["B2", "isolated_B3"],
        "wrong dilute model",
    )
    samples = counts(score.load_diagnostic("N2.vapor.json"), header)
    draws = anchor.periodic_draws(gas, lock["length_A"])
    methods = {k: estimate(lock, samples, r) for k, r in draws.items()}
    return report(
        schema="fchem.n2.vapor-score.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        lock_sha256=header["lock_sha256"],
        input_sha256=score.DIAGNOSTICS["N2.vapor.json"],
        T_K=lock["T_K"],
        length_A=lock["length_A"],
        activity_A3_inv=lock["activity_A3_inv"],
        upper=lock["upper"],
        predicted_Pa=lock["pressure_Pa"],
        forecast_se_Pa=lock["SE_Pa"],
        pairs=len(samples),
        sweeps=int(samples.sum()),
        visits=samples.sum(axis=(0, 1)).tolist(),
        methods=methods,
        numerical_transfer=all(m["within"] for m in methods.values()),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (ValueError, KeyError, TypeError, IndexError, OSError, ArithmeticError, RuntimeError) as exc:
        refusal(
            exc, "invalid vapor comparison", "Verify the locked schedule, sample ledger and cubic geometry."
        )
