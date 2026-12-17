"""Recompute the conditional examples from the private CLEARING replay inputs."""

import sys
from fractions import Fraction
from math import exp, log, prod
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "docs/delivery/BD-554"))
import clearing_score as data
import clearing_trial as trial
import melt_window as mw
from thermal_estimates import check, report


def study():
    cards = trial.pure(data.fusion())
    branches = data.crystal_branches(data.study())
    mg = {"A_menthol": 51412, "B_thymol": 35642, "A_carrier": 1588, "B_carrier": 11358}
    trial.issued(mg)
    solids = [cards[i] for i in (1, 2, 3)]
    a, b, c = solids
    m, t, d = 51.412, 35.642, 12.946
    nc = d / c.g_mol
    rows = []
    for temp in trial.TEMPS:
        reserve, dissolved = [], []
        for i, mass in enumerate((m, t), 1):
            xx = data.bracket(branches[i, 3], temp, 0.01)
            # Convert the four-place composition limits to rational numbers.
            rr = [Fraction(str(round(v, 4))) for v in xx]
            check(all(abs(u - float(v)) < 1e-12 for u, v in zip(xx, rr)), "changed grid")
            scale = Fraction("12.946") * Fraction(str(cards[i].g_mol)) / Fraction(str(c.g_mol))
            dissolved.append([scale * y / (1 - y) for y in rr])
            reserve.append(float(Fraction(str(mass)) - dissolved[-1][1]))
        check(min(reserve) > 0, "one bed may dissolve completely")
        check(max(a.at(temp)[0], b.at(temp)[0]) < 1 and c.at(temp)[0] > 1, "wrong pure phase")
        final = mw.equilibrium(solids, [m, t, d], temp)[0]

        def q(k, temp=temp, final=final):
            h = mw.equilibrium([a, c], [m, k / 1000], temp)[0] if k else 0.0
            h += mw.equilibrium([b, c], [t, (12946 - k) / 1000], temp)[0] if k < 12946 else 0.0
            return (final - h) / 100

        qm, qt = q(12946), q(0)
        residual = max(abs(q(k) - ((12946 - k) * qt + k * qm) / 12946) for k in range(12947))
        check(residual < 1e-9, "affine control failed")
        rows.append(
            {
                "T_K": temp,
                "reserve_g": reserve,
                "gap_min_g": float(dissolved[0][0] - dissolved[1][1]),
                "ideal_qT_minus_qM_J_g": qt - qm,
                "max_abs_residual_J_g": residual,
            }
        )

    # Mean in reciprocal temperature, with heat positive into the material.
    lo, hi = 1 / max(trial.TEMPS), 1 / min(trial.TEMPS)

    def ratio(u):
        return (1 - a.at(1 / u)[0]) / (1 - b.at(1 / u)[0])

    def analytic(u):
        def loss(s):
            y = s.at(1 / u)[0]
            return y * s.fusion_J_mol / (1 - y)

        return nc * (loss(a) - loss(b)) / 100

    factor = nc * mw.R / (100 * (hi - lo))
    via_ratio = factor * log(ratio(hi) / ratio(lo))
    n = 1024
    direct = sum(
        (1 if i in (0, n) else 4 if i % 2 else 2) * analytic(lo + i * (hi - lo) / n) for i in range(n + 1)
    ) / (3 * n)
    check(abs(direct - via_ratio) < 1e-8, "reciprocal-temperature control failed")
    # Positive ternary entropy penalty. The liquid remains globally convex for k < 4 R T*.
    s = data.ternary_threshold(mg, cards)
    k = 9000
    check(s["crystal"] == 2 and s["k_J_mol"] < k < 4 * mw.R * s["K"], "no convex witness")
    amounts = [m / a.g_mol, t / b.g_mol, nc]
    x = [v / sum(amounts) for v in amounts]

    def total(nt):
        z = [amounts[0], nt, amounts[2]]
        return k * prod(z) / sum(z) ** 2

    step = 1e-6
    perturbation = (total(amounts[1] + step) - total(amounts[1] - step)) / (2 * step)
    advantage = k * x[0] * x[2] * (1 - 2 * x[1]) - s["margin_J_mol"]
    check(abs(perturbation - s["margin_J_mol"] - advantage) < 1e-6 and advantage > 0, "wrong sign")
    return report(
        milligram_splits=len(rows) * 12947,
        baths=rows,
        ideal_mean_J_g=via_ratio,
        direct_mean_J_g=direct,
        contrast_factor=factor,
        unit_ratio=exp(1 / factor),
        worst_one_percent_J_g=2 * factor * log(1.01 / 0.99),
        thymol_drive_J_mol=advantage,
        convex_limit_J_mol=4 * mw.R * s["K"],
        companion_heat_shift_J_g=10000 * prod(x) * sum(amounts) / 100,
    )


if __name__ == "__main__":
    trial.run(study)
