"""Predict nearby finite-box isotherms using only the number and energy moments at 135 K."""

import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import populations as pop
import score
from study import check, read_json, refusal, report

LENGTH = 18.5
TEMP = 135
TARGETS = (131, 139)


def derivatives(means, length, temperature, r):
    """Differentiate both equal-weight restricted grand sums. Energy in K excludes kinetic terms."""
    p = np.asarray(r["probability"])
    n = np.arange(len(p))
    k = r["split_after"]
    check(
        r["resolved"] and np.allclose([p[: k + 1].sum(), p[k + 1 :].sum()], 0.5, atol=1e-10, rtol=0),
        "unresolved equilibrium branch",
        "Resolve both peaks with longer independent sampling.",
    )
    t = temperature

    def branch(mask):
        q = p[mask] / p[mask].sum()
        count = n[mask]
        u = means[mask, 2]
        avg = q @ count
        energy = q @ u
        return (
            avg,
            energy,
            q @ ((count - avg) ** 2),
            q @ means[mask, 8] - energy**2,
            q @ ((count - avg) * (u - energy)),
        )

    low = branch(n <= k)
    high = branch(n > k)
    gap = high[0] - low[0]
    # a=log z. Along equal weights, both first derivatives of log Ξ must match.
    da = (low[1] - high[1]) / (t**2 * gap)

    def second(row):
        _, u, varn, varu, cov = row
        return -2 * u / t**3 + varu / t**4 + 2 * da * cov / t**2 + da**2 * varn

    dda = (second(low) - second(high)) / gap
    scale = fluid.PA_PER_K_A3 / length**3
    first = low[1] / t**2 + da * low[0]
    dp = r["pressure_Pa"] / t + t * scale * first
    ddp = scale * (2 * first + t * (second(low) + low[0] * dda))
    clapeyron = r["enthalpy_gap_J_mol"] / (t * 0.001 * (1 / r["low_mol_L"] - 1 / r["high_mol_L"]))
    check(math.isclose(clapeyron, dp, rel_tol=1e-10), "inconsistent branch enthalpy")

    def density(row):
        return 1000 * fluid.MOLAR / length**3 * (row[4] / t**2 + da * row[2])

    return {
        "dP_Pa_K": dp,
        "ddP_Pa_K2": ddp,
        "dlogz_K": da,
        "ddlogz_K2": dda,
        "dlow_mol_L_K": density(low),
        "dhigh_mol_L_K": density(high),
    }


def predict(means):
    r = pop.estimate(means, LENGTH, curve=True, temp=TEMP)
    d = derivatives(means, LENGTH, TEMP, r)
    rows = []
    for target in TARGETS:
        dt = target - TEMP
        rows.append(
            {
                "T_K": target,
                "pressure_Pa": r["pressure_Pa"] + d["dP_Pa_K"] * dt + 0.5 * d["ddP_Pa_K2"] * dt**2,
                "activity_A3_inv": r["activity_A3_inv"]
                * math.exp(d["dlogz_K"] * dt + 0.5 * d["ddlogz_K2"] * dt**2),
                "low_mol_L": r["low_mol_L"] + d["dlow_mol_L_K"] * dt,
                "high_mol_L": r["high_mol_L"] + d["dhigh_mol_L_K"] * dt,
            }
        )
    return d, rows


def freeze():
    data = (HERE / "diagnostics/N2.windows.json").read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    check(digest == score.load_diagnostic("populations.json")["input_sha256"], "changed 135 K samples")
    x = pop.samples(read_json(data))[LENGTH]
    blocks = x.reshape(len(x), -1, x.shape[-1])
    d, rows = predict(blocks.mean(axis=1))
    m = blocks.shape[1]
    total = blocks.sum(axis=1)
    trials = [predict((total - blocks[:, i]) / (m - 1)) for i in range(m)]

    def errors(samples):
        return {
            k: float(np.std([r[k] for r in samples])) * math.sqrt(m - 1) for k in samples[0] if k != "T_K"
        }

    return report(
        schema="fchem.n2.thermal-prediction.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        input_sha256=digest,
        length_A=LENGTH,
        temperature_K=TEMP,
        derivatives=d,
        derivative_SE=errors([a for a, _ in trials]),
        predictions=rows,
        block_SE=[errors([a[i] for _, a in trials]) for i in range(len(rows))],
        relative_limits={"pressure_Pa": 0.03, "low_mol_L": 0.08, "high_mol_L": 0.03, "activity_A3_inv": 0.02},
        slope_relative_limit=0.10,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(freeze(), allow_nan=False, indent=2))
    except (ArithmeticError, OSError, ValueError, TypeError, KeyError, RuntimeError, IndexError) as exc:
        refusal(exc, "thermal response unresolved", "Check the central samples and the two finite branches.")
