"""Classical phase sensitivity on the same inner hydrogen model, with and without the matched tail."""

import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fluid
import forecast
import matched_tail as model
import score
from study import check, refusal, report


class MatchedFluid(fluid.PairFluid):
    """Use the original thermodynamics. Replace only its radial quadrature samples, including the exterior."""

    def __init__(self, inner, coeff, start, order=32):
        knots = inner.r
        super().__init__(knots, inner.spline(knots), inner.w, order=order)
        nodes, w = np.polynomial.legendre.leggauss(order)
        half = np.diff(knots)[:, None] / 2
        r = (knots[:-1, None] + half * (nodes + 1)).ravel()
        inside = self.u.reshape(len(inner.w), -1)
        mask = r >= start
        for cell, row in enumerate(inside):
            row[mask] += model.blend(r[mask], start) * (model.outer(coeff, r[mask], cell) - row[mask])
        # The additional integral uses x = 19/r on (0,1), including the whole tail.
        x = (nodes + 1) / 2
        exterior = model.plan.predict(coeff, model.EDGE / x)
        extra = np.pi * model.EDGE**3 * inner.w[:, None] * w / x**4
        self.u = np.concatenate((inside.ravel(), exterior.ravel()))
        self.volume = np.concatenate((self.volume, extra.ravel()))
        check(
            self.u.shape == self.volume.shape and np.isfinite(self.u).all() and np.all(self.volume > 0),
            "invalid matched quadrature",
        )


def curves(inner, coeff, order=32):
    return {
        "h2_19": fluid.PairFluid(inner.r, inner.spline(inner.r), inner.w, order=order),
        "h2_tail": MatchedFluid(inner, coeff, model.STARTS[0], order),
    }


def endpoints(result):
    normal, critical = result["normal"], result["critical"]
    check(normal and critical and 0 < normal["T_K"] < critical["T_K"], "missing hydrogen endpoint")
    return np.array([normal["T_K"], critical["T_K"], critical["pressure_Pa"]])


def evaluate():
    lock, inner, coeff, prior = model.inputs()
    shift = score.load_diagnostic("H2.matched-tail.json")
    check(
        shift["source"] == score.DIAGNOSTICS["H2.asymptote-score.json"]
        and shift["inner_sha256"] == score.DIAGNOSTICS["H2.5z-score.json"]
        and shift["within"] is True,
        "unsupported hydrogen match",
        "Review the outer energy, path and join sensitivity checks.",
    )
    pairs = curves(inner, coeff)
    records = {k: forecast.solve(pair, floor=8) for k, pair in pairs.items()}
    differences = {}
    for k, pair in curves(inner, coeff, 64).items():
        differences[k] = (endpoints(forecast.solve(pair, floor=8)) / endpoints(records[k]) - 1).tolist()
    for t, old, new in zip(lock["T_K"], prior["rows"], shift["rows"], strict=True):
        check(
            t == old["T_K"] == new["T_K"]
            and abs(records["h2_19"]["B2_cm3_mol"][str(t)] - old["classical"]["five"]) < 1e-8
            and abs(records["h2_tail"]["B2_cm3_mol"][str(t)] - new["classical"]) < 1e-8,
            "inconsistent potential and virial coefficient",
        )
    delta = endpoints(records["h2_tail"]) / endpoints(records["h2_19"]) - 1
    return report(
        schema="fchem.h2.phase-tail.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.matched-tail.json"],
        classical=records,
        endpoints=["Tb_K", "Tc_K", "Pc_Pa"],
        order_64_over_32_minus_one=differences,
        matched_over_inner_minus_one=delta.tolist(),
        within=bool(np.max(abs(delta)) < 0.01),
    )


def models():
    """Expose the two surface objects and the exact archived endpoints to the offline explorer."""
    record = score.load_diagnostic("H2.phase-tail.json")
    check(record["source"] == score.DIAGNOSTICS["H2.matched-tail.json"], "unmatched phase calculation")
    _, inner, coeff, _ = model.inputs()
    return {k: (pair, record["classical"][k]) for k, pair in curves(inner, coeff).items()}


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), allow_nan=False, indent=2))
    except (OSError, ValueError, TypeError, IndexError, KeyError, ArithmeticError, RuntimeError) as exc:
        refusal(
            exc,
            "invalid hydrogen phase controls",
            "Check the electronic and matching diagnostics and phase endpoints.",
        )
