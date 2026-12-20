"""Score fresh simulator runs against the frozen 135 K derivative prediction. No experimental data."""

import argparse
import hashlib
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.special import logsumexp

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import populations as pop
import response
import windows
from study import DomainError, check, read_json, refusal, report

DATA = HERE / "diagnostics"
FROZEN = "f4cc147f0853bb11ed04a88411b6f5a319564eb4efde7b3b90871e510f97e02f"


def evaluate(predicted, observed, predicted_se, observed_se, limit):
    check(observed > 0, "nonpositive numerical target")
    delta = (predicted - observed) / observed
    return {
        "estimate": predicted,
        "direct": observed,
        "signed_pct": 100 * delta,
        "SE_difference": math.hypot(predicted_se, observed_se),
        "within": bool(abs(delta) <= limit),
    }


def compare(raw):
    forecast = (DATA / "response.json").read_bytes()
    check(hashlib.sha256(forecast).hexdigest() == FROZEN, "changed response prediction")
    lock = read_json(forecast)
    length = lock["length_A"]
    boxes = []
    tests = []
    for pred, uncertainty, sample in zip(lock["predictions"], lock["block_SE"], read_json(raw), strict=True):
        t = pred["T_K"]
        x = pop.samples(sample, t)[length]
        box = pop.summarize(length, x, temp=t)
        box["T_K"] = t
        boxes.append(box)
        tests.append(
            {
                name: evaluate(
                    pred[name], box["primary"][name], uncertainty[name], box["block_SE"][name], limit
                )
                for name, limit in lock["relative_limits"].items()
            }
        )
    lo, hi = boxes
    dt = hi["T_K"] - lo["T_K"]
    secant = (hi["primary"]["pressure_Pa"] - lo["primary"]["pressure_Pa"]) / dt
    se = math.hypot(*(box["block_SE"]["pressure_Pa"] for box in boxes)) / dt
    slope = evaluate(
        lock["derivatives"]["dP_Pa_K"],
        secant,
        lock["derivative_SE"]["dP_Pa_K"],
        se,
        lock["slope_relative_limit"],
    )
    resolved = all(r["resolved"] for box in boxes for r in [box["primary"], *box["seed_runs"]])
    within = all(row["within"] for test in tests for row in test.values()) and slope["within"]
    return report(
        schema="fchem.n2.thermal-test.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        numerical_only=True,
        prediction_sha256=FROZEN,
        input_sha256=hashlib.sha256(raw).hexdigest(),
        tests=tests,
        slope_Pa_K=slope,
        all_peaks_resolved=resolved,
        within_numerical_limits=within and resolved,
        boxes=boxes,
    )


class Thermal(unittest.TestCase):
    def test_exact_finite_sum(self):
        # Two energy levels per count, with different heat capacities on each branch.
        # Evaluate the entire distribution again at T ± h, without the response formulas.
        t = 135
        v = 18.5**3
        n = np.arange(100, dtype=float)
        u = np.column_stack((-n * n * 4, -n * n * 4 + 3 * n + 70))
        logp = np.log(np.exp(-(((n - 7) / 3) ** 2)) + np.exp(-(((n - 74) / 7) ** 2)) + 1e-10)
        weights = logp[:, None] - logsumexp(-u / t, axis=1)[:, None]

        def direct(temp):
            levels = weights - u / temp
            logw = logsumexp(levels, axis=1)
            # The vacuum has exactly one microstate with zero energy.
            logw[0] = 0
            a, branch, p = pop.balance(logw, 39)
            e = np.exp(levels - logsumexp(levels, axis=1)[:, None])
            mean = (e * u).sum(axis=1)
            var2 = (e * u**2).sum(axis=1)
            g, h = 2 * p[:40], 2 * p[40:]
            ng, nl = g @ n[:40], h @ n[40:]
            return (a, fluid.PA_PER_K_A3 * temp * branch / v, ng, nl), p, mean, var2, branch

        u[0] = 0
        base, p, mean, second, branch = direct(t)
        _, pressure, g, l = base
        h = 0.02
        plus, minus = np.array(direct(t + h)[0]), np.array(direct(t - h)[0])
        scale = 1000 * fluid.MOLAR / v
        gap = 2 * p[:40] @ mean[:40] / g - 2 * p[40:] @ mean[40:] / l
        obs = {
            "resolved": True,
            "probability": p,
            "split_after": 39,
            "pressure_Pa": pressure,
            "enthalpy_gap_J_mol": pop.R * (gap + t * branch * (1 / g - 1 / l)),
            "low_mol_L": scale * g,
            "high_mol_L": scale * l,
        }
        moments = np.zeros((len(n), 9))
        moments[:, 2], moments[:, 8] = mean, second
        d = response.derivatives(moments, 18.5, t, obs)
        np.testing.assert_allclose(
            [d["dlogz_K"], d["dP_Pa_K"], d["dlow_mol_L_K"] / scale, d["dhigh_mol_L_K"] / scale],
            (plus - minus) / (2 * h),
            rtol=1e-6,
        )
        np.testing.assert_allclose(
            [d["ddlogz_K2"], d["ddP_Pa_K2"]], ((plus + minus - 2 * np.array(base)) / h**2)[:2], rtol=1e-5
        )
        self.assertRaises(DomainError, response.derivatives, moments, 18.5, t, {**obs, "resolved": False})

    def test_freeze(self):
        self.assertEqual(response.freeze(), read_json((DATA / "response.json").read_bytes()))
        seeds = [j["seed"] for t in (131, 135, 139) for j in windows.tasks(t)]
        self.assertEqual(len(set(seeds)), 656 + 512)

    def test_numerical_holdout(self):
        raw = (DATA / "N2.neighbors.json").read_bytes()
        result = compare(raw)
        self.assertEqual(result, read_json((DATA / "thermal.json").read_bytes()))
        self.assertTrue(result["numerical_only"])
        self.assertEqual(result["grants"], [])
        self.assertFalse(result["admitted"])
        self.assertRaises(DomainError, compare, json.dumps(read_json(raw)[::-1]))
        self.assertFalse(evaluate(10, 1, 100, 100, 0.1)["within"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--score", type=Path)
    args, rest = parser.parse_known_args()
    if args.score:
        try:
            print(json.dumps(compare(args.score.read_bytes()), allow_nan=False, indent=2))
        except (ValueError, TypeError, ArithmeticError, OSError, KeyError, IndexError, RuntimeError) as exc:
            refusal(exc, "thermal check unresolved", "Inspect the numerical samples, order and precision.")
    else:
        unittest.main(argv=[sys.argv[0], *rest])
