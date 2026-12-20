"""Normalize the sampled finite gas using molecular integrals for the first four counts."""

import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import crossing
import crossing_check as exchange
import fluid
import grand_check
import score
from study import check, number, refusal, report

FIELDS = ("pressure_Pa", "enthalpy_gap_J_mol")


def partition(volume, b2, b3):
    """Invert the coefficients of log Xi/V. Arguments B2 and B3 are molar."""
    check(all(map(number, [volume, b2, b3])) and volume > 0, "invalid finite cluster data")
    u = b2 * fluid.MOLAR / volume
    v = b3 * (fluid.MOLAR / volume) ** 2
    a = 0.5 - u
    b = 1 / 6 - u + 2 * u * u - v / 2
    check(0 < a < math.inf and 0 < b < math.inf, "nonpositive or unbounded partition weight")
    return np.array([1.0, 1.0, a, b])


def clusters(result, ref):
    """Preserve the covariance between B2, isolated B3 and the periodic shift."""
    check(
        result["crossing_sha256"] == score.DIAGNOSTICS["crossing.json"]
        and result["numerical_agreement"] is True
        and ref["resolved"] is True
        and ref["length_A"] == crossing.L == result["boxes"][0]["length_A"]
        and ref["split_after"] == crossing.K
        and result["interaction"] == ref["interaction"]
        and result["cutoff_A"] == ref["cutoff_A"]
        and result["T_K"] == ref["T_K"]
        and result["B2_unit"] == "cm3/mol"
        and result["B3_unit"] == "cm6/mol2"
        and result["direct"]["columns"] == ["B2", "isolated_B3", "shift_18.5", "shift_21.5"],
        "incompatible finite gas and cluster estimates",
        "Use the QZ 18.5 Å exchange run and resolved matched dilute test.",
    )
    return periodic_draws(result, crossing.L)


def periodic_draws(result, length):
    """Pair the correct cubic image shells and Cartesian shifts by box length."""
    check(length in (18.5, 21.5), "unsupported cluster volume")
    index = (18.5, 21.5).index(length)
    box = result["boxes"][index]
    raw = np.array(result["direct"]["replicates"])
    fine = np.array(result["meshes"][-1]["replicate_B3"])
    images = box["shells"]
    check(
        raw.shape == (result["scrambles"], 4)
        and fine.shape == (len(raw),)
        and box["length_A"] == length
        and result["direct"]["columns"][2 + index] == f"shift_{length}"
        and [r["count"] for r in images] == ([6, 12] if index == 0 else [6]),
        "incomplete periodic samples",
    )
    periodic = fine + np.sum([r["replicate_B3"] for r in images], axis=0)
    a = np.column_stack((np.full_like(fine, result["gauss_B2"]), periodic))
    b = np.column_stack((raw[:, 0], raw[:, 1] + raw[:, 2 + index]))
    for key, values in (("A", a), ("B", b)):
        summary = box["periodic_" + key]
        check(
            math.isclose(values[:, 1].mean(), summary["mean"], rel_tol=1e-12)
            and math.isclose(values[:, 1].std(ddof=1) / math.sqrt(len(values)), summary["se"], rel_tol=1e-12),
            "wrong periodic combination",
        )
    return {"A": a, "B": b}


def baseline(weighted, z, t, length, k):
    """Reweight every sampled state at equal mass, including counts above three."""
    check(
        3 <= k and np.all(weighted[0, :4] > 0),
        "missing low-count support",
        "Sample all four anchor counts on the vapor side of the split.",
    )
    old = exchange.coexistence(weighted, z, t, length, k)
    x = old["activity_A3_inv"] * length**3
    count = weighted[0, :4] * (old["activity_A3_inv"] / z) ** np.arange(4)
    # The common multiplier on all counts cancels. Keep the original
    # conditional energies and densities when changing the pressure anchor.
    scale = fluid.PA_PER_K_A3 * t / length**3
    dv = (1 / old["low_mol_L"] - 1 / old["high_mol_L"]) / 1000
    return {
        "activity_A3_inv": old["activity_A3_inv"],
        "zV": x,
        "observed_01_given_03": count[:2].sum() / count.sum(),
        "old": np.array([old[f] for f in FIELDS]),
        "per_log_unit": np.array([scale, scale * dv]),
    }


def shift(base, q):
    x = base["zV"]
    predicted = (1 + x) / np.polynomial.polynomial.polyval(x, q)
    return base["per_log_unit"] * math.log(base["observed_01_given_03"] / predicted)


def estimate(groups, full, reference, draws):
    volume = crossing.L**3
    q = partition(volume, *draws.mean(axis=0).tolist())
    delta = shift(full, q)
    # For each deletion on the sampling side solve for equal mass again.
    # Pair old and new estimates before computing the jackknife SE.
    parts = []
    for group in groups:
        old = np.array([r["old"] for r in group])
        shifts = np.array([shift(r, q) for r in group])
        parts.append(np.stack([grand_check.jackknife(x) for x in (old, shifts, old + shifts)]))
    integration = grand_check.jackknife(
        [shift(full, partition(volume, *c.tolist())) for c in grand_check.omissions(draws)]
    )
    out = {"Q_over_Vn": q.tolist()}
    for i, field in enumerate(FIELDS):
        source = reference["secondary"][field]
        old_se, paired_se, sampling_se = np.maximum(*parts)[:, i]
        check(
            math.isclose(source["prediction"], full["old"][i], rel_tol=1e-12)
            and math.isclose(old_se, source["exchange_SE"], rel_tol=1e-10),
            "failed to reconstruct previous pressure or enthalpy",
        )
        value = full["old"][i] + delta[i]
        se = math.hypot(sampling_se, integration[i])
        shift_se = math.hypot(paired_se, integration[i])
        # The archived comparison combined the old exchange and independent
        # window errors. Replace only the first variance.
        window_se = math.sqrt(source["SE_difference"] ** 2 - old_se**2)
        diff = value - source["simulation"]
        diff_se = math.hypot(se, window_se)
        out[field] = {
            "old": full["old"][i],
            "old_se": old_se,
            "new": value,
            "se": se,
            "stream_se": parts[0][2, i],
            "batch_se": parts[1][2, i],
            "integration_se": integration[i],
            "paired_shift": delta[i],
            "paired_se": shift_se,
            "canonical": source["simulation"],
            "canonical_se": window_se,
            "difference": diff,
            "difference_se": diff_se,
            "se_ratio": se / old_se,
            "consistent": bool(abs(delta[i]) <= 3 * shift_se and abs(diff) <= 3 * diff_se),
        }
    return out


def diagnose():
    ref = score.load_diagnostic("crossing.json")
    result = score.load_diagnostic("dilute.json")
    draws = clusters(result, ref)
    blob = (HERE / "diagnostics" / "N2.crossing.json").read_bytes()
    check(hashlib.sha256(blob).hexdigest() == ref["input_sha256"], "changed crossing trajectories")
    header, samples, _ = exchange.sample_blocks(blob)
    args = (ref["activity_A3_inv"], ref["T_K"], crossing.L, crossing.K)
    check(
        header["interaction"] == ref["interaction"]
        and all(job["activity"] == args[0] and job["temperature"] == args[1] for job in header["jobs"]),
        "changed exchange protocol",
    )
    full = baseline(samples.sum(axis=(0, 1)), *args)
    groups = [[baseline(row, *args) for row in group] for group in exchange.omissions(samples)]
    methods = {name: estimate(groups, full, ref, values) for name, values in draws.items()}
    pressures = [row["pressure_Pa"] for row in methods.values()]
    return report(
        schema="fchem.n2.pressure-anchor.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        crossing_sha256=score.DIAGNOSTICS["crossing.json"],
        dilute_sha256=score.DIAGNOSTICS["dilute.json"],
        length_A=crossing.L,
        T_K=args[1],
        activity_A3_inv=full["activity_A3_inv"],
        observed_01_given_03=full["observed_01_given_03"],
        methods=methods,
        precision_gain=all(r["se_ratio"] <= 0.8 and r["consistent"] for r in pressures),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), indent=2, allow_nan=False))
    except (ValueError, KeyError, TypeError, IndexError, OSError, ArithmeticError, RuntimeError) as exc:
        refusal(
            exc,
            "invalid pressure normalization",
            "Check the finite cluster estimates and sampled phase weights.",
        )
