"""Infer finite-box coexistence temperature at imposed pressure from one 100 K run (#1912)."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.constants import R
from scipy.optimize import brentq

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import basis_fluid
import fluid
import matched_fluid
import populations as pop
import response
import score
from study import check, number, read_json, refusal, report

T0 = matched_fluid.TEMP
(L,) = matched_fluid.LENGTHS
TARGETS = (500_000, 1_250_000)
INTERVAL = (85, 110)
LIMITS = {
    "pressure_Pa": 0.03,
    "low_mol_L": 0.08,
    "high_mol_L": 0.03,
    "activity_A3_inv": 0.02,
    "enthalpy_gap_J_mol": 0.05,
}


class Isotherm:
    """Second conditional cumulant of E=U/k at fixed particle count; no bulk EOS input."""

    def __init__(self, log_weights, energy, variance, length=L, t0=T0):
        self.logw, self.u, self.var = (np.asarray(a, dtype=float) for a in (log_weights, energy, variance))
        check(
            number(length)
            and length > 0
            and number(t0)
            and t0 > 0
            and self.logw.ndim == 1
            and self.logw.shape == self.u.shape == self.var.shape
            and len(self.u) > 2
            and np.isfinite([self.logw, self.u, self.var]).all()
            and self.logw[0] == 0
            and np.all(self.u[:2] == 0)
            and np.all(self.var[:2] == 0)
            and np.all(self.var >= 0),
            "inconsistent energy moments",
        )
        self.t0 = t0
        self.volume = length**3
        self.n = np.arange(len(self.u))
        self.split = math.floor(pop.DIVIDER * self.volume)

    @classmethod
    def from_means(cls, means):
        var = means[:, 8] - means[:, 2] ** 2
        check(np.min(var) >= -1e-6, "negative conditional variance")
        return cls(pop.weights(means), means[:, 2], np.maximum(var, 0))

    def at(self, t):
        check(number(t) and INTERVAL[0] <= t <= INTERVAL[1], "temperature outside the local expansion")
        s = 1 / self.t0 - 1 / t
        # d log Z_N / ds = the same tilted energy used for the latent heat.
        logw = self.logw + s * (self.u + (s / 2) * self.var)
        u = self.u + s * self.var
        shift, branch, p = pop.balance(logw, self.split)

        def phase(mask):
            conditional = p[mask] / p[mask].sum()
            count = conditional @ self.n[mask]
            return count, (conditional @ u[mask]) / count

        g, ug = phase(self.n <= self.split)
        l, ul = phase(self.n > self.split)
        p_pa = fluid.PA_PER_K_A3 * t * branch / self.volume
        scale = 1000 * fluid.MOLAR / self.volume
        heat = R * (ug - ul + t * branch * (1 / g - 1 / l))
        return {
            "T_K": t,
            "pressure_Pa": p_pa,
            "activity_A3_inv": pop.P["activity"] * math.exp(shift),
            "low_mol_L": g * scale,
            "high_mol_L": l * scale,
            "enthalpy_gap_J_mol": heat,
            "dP_Pa_K": heat / (t * 0.001 * (1 / g - 1 / l) / scale),
            "peaks": pop.screen(p, self.split),
        }

    def solve(self, target):
        check(number(target) and target > 0, "invalid imposed pressure")

        def residual(t):
            return self.at(t)["pressure_Pa"] - target

        check(
            residual(INTERVAL[0]) < 0 < residual(INTERVAL[1]),
            "pressure outside bracket",
            "Sample closer to the target and check branch stability.",
        )
        t = brentq(residual, *INTERVAL)
        row = self.at(t)
        check(
            math.isclose(row["pressure_Pa"], target, rel_tol=1e-10)
            and row["dP_Pa_K"] > 0
            and row["peaks"]["resolved"],
            "unresolved pressure crossing",
            "Inspect density peaks and branch enthalpy near the imposed pressure.",
        )
        return row


def input_blocks():
    data = (HERE / "diagnostics/N2.pair.windows.json").read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    study = score.load_diagnostic("basis-fluid.json")
    check(
        digest == study["input_sha256"] and study["systems"]["QZ"]["all_peaks_resolved"],
        "changed or unresolved 100 K samples",
    )
    systems = list(basis_fluid.samples(read_json(data)))
    identity, blocks, _ = systems[1]
    check(identity["basis"] == "QZ", "incorrect basis")
    return digest, identity, blocks[L]


def pooled_model(x):
    """Pool in identical count, seed and time order for the diagram and the CLI."""
    return Isotherm.from_means(x.reshape(len(x), -1, x.shape[-1]).mean(axis=1))


def estimate(targets):
    digest, identity, x = input_blocks()
    blocks = x.reshape(len(x), -1, x.shape[-1])
    m = blocks.shape[1]
    means = blocks.mean(axis=1)
    model = pooled_model(x)
    original = pop.estimate(means, L, curve=True, temp=T0)
    reference = response.derivatives(means, L, T0, original)
    check(
        math.isclose(reference["dP_Pa_K"], model.at(T0)["dP_Pa_K"], rel_tol=1e-10),
        "inconsistent thermal derivative",
    )
    omitted = [Isotherm.from_means((blocks.sum(axis=1) - blocks[:, i]) / (m - 1)) for i in range(m)]

    def uncertainty(rows, keys):
        return {k: float(np.std([r[k] for r in rows]) * math.sqrt(m - 1)) for k in keys}

    predictions = []
    for target in targets:
        row = model.solve(target)
        t = row["T_K"]
        fixed_pressure = [alt.solve(target) for alt in omitted]
        fixed_temp = [alt.at(t) for alt in omitted]
        predictions.append(
            {
                "target_Pa": target,
                "prediction": row,
                "SE_fixed_pressure": uncertainty(fixed_pressure, ["T_K", *LIMITS]),
                "SE_fixed_temperature": uncertainty(fixed_temp, LIMITS),
            }
        )
    return report(
        schema="fchem.n2.isobar-prediction.v1",
        post_reveal=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        input_sha256=digest,
        source_T_K=T0,
        length_A=L,
        interaction=identity,
        cutoff_A=matched_fluid.KNOTS[-1],
        interval_K=INTERVAL,
        relative_limits=LIMITS,
        reference_derivatives=reference,
        predictions=predictions,
    )


def freeze():
    return estimate(TARGETS)


def query(target):
    check(
        number(target) and TARGETS[0] <= target <= TARGETS[-1],
        "pressure outside the numerical study",
        "Use 500000 to 1250000 Pa or obtain independent samples bracketing a wider interval.",
    )
    result = estimate([target])
    # User queries are separate from the frozen two-point record, even at an endpoint.
    result.update(schema="fchem.n2.isobar-query.v1", numerical_only=True)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pressure-pa", help="Estimate a single pressure between 500000 and 1250000 Pa.")
    args = parser.parse_args()
    try:
        result = freeze() if args.pressure_pa is None else query(float(args.pressure_pa))
        print(json.dumps(result, allow_nan=False, indent=2))
    except (ArithmeticError, IndexError, TypeError, KeyError, ValueError, OSError, RuntimeError) as exc:
        refusal(exc, "unresolved isobar", "Check energy fluctuations and the imposed pressure interval.")
