"""Remove the fixed sampling bias and test relative phase weights (#1924)."""

import argparse
import hashlib
import json
import math
import sys
from itertools import groupby
from pathlib import Path

import numpy as np
from scipy.constants import R
from scipy.optimize import brentq
from scipy.special import logsumexp

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import crossing
import fluid
import grand_check as gc
import isobar
import isobar_check
import isobar_windows
import populations
import score
import windows
from study import check, number, read_json, refusal, report

K = crossing.K
LIMIT = 0.5
MIN_ESS = 100


def log_ratio(hist, k=K):
    """Log liquid/vapor probability at the imposed activity."""
    low, high = hist[: k + 1].sum(), hist[k + 1 :].sum()
    check(low > 0 and high > 0, "missing phase", "Sample full trips between the two count landmarks.")
    return math.log(high / low)


def undo(counts, sums, bias):
    # For each stream E_B[h(N) exp(-B(N))] = E[h(N)] Z/Z_B.
    # Both phase sums acquire the SAME multiplier, even after combining streams.
    factor = np.exp(-np.asarray(bias))
    return np.stack((counts * factor, sums * factor, counts * factor**2), axis=-2)


def validate(row, job):
    return validate_stream(row, job, crossing.design(job["tilt"]), K, (6, 89))


def validate_stream(row, job, design, split, core):
    """Check the ledger and count entire trips, including trips spanning several blocks."""
    gc.moments(row, job)
    vapor, liquid = design["vapor"], design["liquid"]
    gap = liquid - vapor
    records = row["records"]
    hits = []
    for b in records:
        counts, energy, side = b["counts"], b["energySums"], b["hits"]
        check(
            isinstance(energy, list)
            and len(energy) == len(counts)
            and all(number(x) and (m > 0 or x == 0) for x, m in zip(energy, counts, strict=True))
            and max(map(abs, energy[:2])) < 1e-5
            and math.isclose(math.fsum(energy) / job["steps"], b["mean_U_K"], rel_tol=1e-10, abs_tol=1e-7),
            "inconsistent energy totals",
        )
        low = sum(counts[: vapor + 1])
        high = sum(counts[liquid:])
        check(
            isinstance(side, str)
            and set(side) <= set("VL")
            and "VV" not in side
            and "LL" not in side
            and (low > 0) == ("V" in side)
            and (high > 0) == ("L" in side)
            and side.count("V") <= low
            and side.count("L") <= high
            and (b["end"] > vapor or side.endswith("V"))
            and (b["end"] < liquid or side.endswith("L"))
            and side.count("VL") * gap <= b["added"]
            and side.count("LV") * gap <= b["removed"],
            "inconsistent phase visits",
        )
        hits.append(side)
    visits = "".join(key for key, _ in groupby("".join(hits)))
    trips = max(0, len(visits) - 1) // 2
    counts = np.array([b["counts"] for b in records])
    energy = np.array([b["energySums"] for b in records])
    weighted = undo(counts, energy, design["bias"])
    hist = counts.sum(axis=0)
    summary = {
        "seed": job["seed"],
        "start": job["initial"],
        **({"tilt": job["tilt"]} if "tilt" in job else {}),
        "round_trips": trips,
        "vapor_to_liquid": visits.count("VL"),
        "liquid_to_vapor": visits.count("LV"),
        "min_core_visits": int(hist[core[0] : core[1] + 1].min()),
        "raw_dense_fraction": float(hist[split + 1 :].sum() / hist.sum()),
        "visits": hist.tolist(),
        "max_drift_K": max(b["drift_K"] for b in records),
    }
    return weighted, summary


def reference(z):
    """Reconstruct fixed-z uncertainty without re-solving equal mass in each omission."""
    stored = score.load_diagnostic("isobar-test.json")
    blob = (HERE / "diagnostics/N2.isobar.windows.json").read_bytes()
    check(hashlib.sha256(blob).hexdigest() == stored["input_sha256"], "changed canonical windows")
    header, jobs, *_ = list(isobar_windows.cases())[-1]
    rows = gc.rows(read_json(blob)[-1], header)
    x = populations.validated_blocks(rows, (crossing.L,), jobs)[crossing.L]
    blocks = x.reshape(len(x), -1, x.shape[-1]).transpose(1, 0, 2)
    tilt = np.arange(len(x)) * math.log(z / windows.PARAMS["activity"])

    def at(means):
        logw = populations.weights(means) + tilt
        return float(logsumexp(logw[K + 1 :]) - logsumexp(logw[: K + 1]))

    original = at(blocks.mean(axis=0))
    check(abs(original) < 1e-9, "wrong reference activity")
    se = float(gc.jackknife([at(b) for b in gc.omissions(blocks)]))
    return original, se, stored["cases"][-1]["simulation"]


def shift_for_probability(count, target, k=K):
    """Tilt a finite count law by exp(s N) until the dense branch has mass target."""
    n = np.arange(len(count))
    check(
        number(target)
        and 0 < target < 1
        and np.isfinite(count).all()
        and np.all(count >= 0)
        and count[: k + 1].sum() > 0
        and count[k + 1 :].sum() > 0,
        "incomplete count support",
        "Resolve both phases and supply a probability strictly between zero and one.",
    )
    goal = math.log(target / (1 - target))
    mask = count > 0
    logw = np.full(len(count), -np.inf)
    logw[mask] = np.log(count[mask])

    def imbalance(s):
        v = logw + s * n
        return float(logsumexp(v[k + 1 :]) - logsumexp(v[: k + 1])) - goal

    check(imbalance(-1) < 0 < imbalance(1), "no local probability crossing")
    return brentq(imbalance, -1, 1, xtol=1e-14)


def coexistence(weighted, z, t, length, k=K):
    """Recover both branches and the vacuum normalization from exchange samples alone."""
    count, energy = weighted[:2]
    check(count[:2].sum() > 0, "missing vacuum anchor", "Resolve the vacuum or singleton in all groups.")
    n = np.arange(len(count))
    s = shift_for_probability(count, 0.5, k)
    factor = np.exp(s * n)
    h = count * factor
    v = length**3
    activity = z * math.exp(s)
    # Relative to N=0, the N=0 and N=1 terms sum to 1+zV exactly.
    ln_gas = math.log(h[: k + 1].sum() / h[:2].sum()) + math.log1p(activity * v)

    def phase(sel):
        particles = h[sel] @ n[sel]
        check(particles > 0, "empty phase")
        return particles / h[sel].sum(), (factor[sel] @ energy[sel]) / particles

    g, ug = phase(n <= k)
    l, ul = phase(n > k)
    scale = 1000 * fluid.MOLAR / v
    return {
        "activity_A3_inv": activity,
        "pressure_Pa": float(fluid.PA_PER_K_A3 * t * ln_gas / v),
        "low_mol_L": float(g * scale),
        "high_mol_L": float(l * scale),
        "enthalpy_gap_J_mol": float(R * (ug - ul + t * ln_gas * (1 / g - 1 / l))),
    }


def deletions(groups):
    # Sum retained groups explicitly to keep empty histogram bins at exactly zero.
    return [np.delete(groups, i, axis=0).sum(axis=0) for i in range(len(groups))]


def coverage(streams):
    return {
        "trips_each": all(r["round_trips"] >= 5 for r in streams),
        "trips_total": sum(r["round_trips"] for r in streams) >= 100,
        "count_overlap": all(r["min_core_visits"] >= 100 for r in streams),
    }


def unresolved(result):
    result.update(
        resolved=False,
        refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
        cause="insufficient independent interphase sampling",
        fix="Resolve both directions, all intervening counts and the declared effective sample sizes.",
    )
    return result


def omissions(x):
    by_stream = x.sum(axis=1)
    by_batch = x.reshape(len(x), 8, 4, *x.shape[2:]).sum(axis=2).reshape(-1, *x.shape[2:])
    return [deletions(a) for a in (by_stream, by_batch)]


def sample_blocks(blob):
    header, _ = crossing.protocol()
    rows = gc.rows(read_json(blob), header)
    jobs = header["jobs"]
    check(len(rows) == len(jobs) == 6, "missing crossing streams")
    checked = [validate(r, j) for r, j in zip(rows, jobs, strict=True)]
    x = np.stack([pair[0] for pair in checked])
    streams = [pair[1] for pair in checked]
    return header, x, streams


def compare(blob):
    header, x, streams = sample_blocks(blob)
    jobs = header["jobs"]
    z, t = jobs[0]["activity"], jobs[0]["temperature"]
    ref, ref_se, archive = reference(z)
    gates = coverage(streams)
    total = x.sum(axis=(0, 1))
    result = report(
        schema="fchem.n2.crossing-test.v1",
        post_reveal=True,
        finite_boxes_only=True,
        numerical_only=True,
        writes_to_chemdb=False,
        reference_sha256=header["reference_sha256"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        interaction=header["interaction"],
        T_K=t,
        length_A=crossing.L,
        activity_A3_inv=z,
        split_after=K,
        cutoff_A=header["cutoff_A"],
        streams=streams,
        gates=gates,
        round_trips=sum(r["round_trips"] for r in streams),
        production_sweeps=jobs[0]["steps"] * x.shape[0] * x.shape[1],
    )
    if not all(gates.values()):
        return unresolved(result)
    for i, r in enumerate(streams):
        r["log_ratio"] = log_ratio(x[i, :, 0].sum(axis=0))
    omit = omissions(x)
    ratio = log_ratio(total[0])
    se_parts = [float(gc.jackknife([log_ratio(w[0]) for w in group])) for group in omit]
    se = max(se_parts)
    ess = [
        float(total[0, sel].sum() ** 2 / total[2, sel].sum())
        for sel in (slice(None, K + 1), slice(K + 1, None))
    ]
    # 4 / variance is the independent balanced Bernoulli sample size with
    # equivalent log-odds precision. Zero jackknife variance is not evidence.
    effective = min(result["production_sweeps"], 4 / se**2) if se > 0 else 0
    gates.update(kish=min(ess) >= 1000, precision=effective >= MIN_ESS)
    result.update(
        log_ratio=ratio,
        SE_stream=se_parts[0],
        SE_batch=se_parts[1],
        SE=se,
        kish_vapor=ess[0],
        kish_liquid=ess[1],
        balance_ESS=effective,
        by_tilt=[log_ratio(x[i : i + 2, :, 0].sum(axis=(0, 1))) for i in (0, 2, 4)],
        by_start=[log_ratio(x[i::2, :, 0].sum(axis=(0, 1))) for i in (0, 1)],
        by_time=[log_ratio(a[:, :, 0].sum(axis=(0, 1))) for a in np.split(x, 2, axis=1)],
    )
    if not all(gates.values()):
        return unresolved(result)
    diff = ratio - ref
    combined = math.hypot(se, ref_se)
    result.update(
        resolved=True,
        reference_log_ratio=ref,
        reference_SE=ref_se,
        difference=diff,
        SE_difference=combined,
        limit=LIMIT,
        within=abs(diff) <= LIMIT,
        beyond_3SE=abs(diff) > 3 * combined,
        unbiased_probability=(total[0] / total[0].sum()).tolist(),
    )
    if any(w[0, :2].sum() <= 0 for group in omit for w in group):
        result["secondary"] = {
            "refusal": "FCHEM-RUNG-OUT-OF-DOMAIN",
            "cause": "insufficient vacuum anchor",
            "fix": "Sample more singleton or empty states in each independent run.",
        }
        return result
    predictions = coexistence(total, z, t, crossing.L)
    repeats = [[coexistence(w, z, t, crossing.L) for w in group] for group in omit]
    secondary = {}
    for key, limit in isobar.LIMITS.items():
        sigma = max(float(gc.jackknife([r[key] for r in group])) for group in repeats)
        test = isobar_check.evaluate(
            predictions[key], archive["primary"][key], sigma, archive["block_SE"][key], limit
        )
        secondary[key] = {**test, "exchange_SE": sigma}
    result["secondary"] = secondary
    return result


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("samples", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(compare(args.samples.read_bytes()), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(
            exc,
            "unresolved crossing test",
            "Check the original windows, bias settings, ledgers and count support.",
        )
