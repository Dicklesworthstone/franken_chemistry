"""Conditional Gibbs-energy counterexamples, with homogeneous liquid and fixed solid references."""

import sys
from math import fsum, isclose, isfinite, prod
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_score
import clearing_trial as trial
import melt_window as mw
from route_inventory import COMMAND_MG
from thermal_estimates import check, report

T_STAR = min(trial.TEMPS)
SHARP_LIMIT = 8 * mw.R * T_STAR


def composition(moles):
    check(len(moles) == 3 and all(isfinite(v) and v >= 0 for v in moles) and fsum(moles) > 0,
          "expected three nonnegative mole amounts with a positive total")
    return tuple(v / fsum(moles) for v in moles)


def shifts(moles, temperature, *, entropy=0, heat=0, transverse=0):
    """Changes in molar g, h and partial molar g in J/mol. All three coefficients are J/mol.

    For f(x) the partial derivative of n f is f + (e_i - x) · grad f.
    Products excluding i keep the excess insertion potential defined on a binary face.
    The transverse term scales with T so it contributes no homogeneous enthalpy.
    """
    check(all(isfinite(v) for v in (temperature, entropy, heat, transverse)) and temperature > 0,
          "expected finite coefficients and positive kelvin")
    x = composition(moles)
    phi = prod(x)
    d = x[0] - x[1]
    scale = temperature / T_STAR
    k = scale * (entropy + transverse * d**2) + heat * (1 - scale)
    mu = tuple(
        k * x[(i + 1) % 3] * x[(i + 2) % 3] * (1 - 2 * x[i])
        + 2 * scale * transverse * phi * d * (s - d)
        for i, s in enumerate((1, -1, 0))
    )
    return k * phi, heat * phi, mu


def curvature(moles, direction, temperature, entropy):
    """Directional Hessian for ideal mixing plus K(T/T*)φ in the open simplex."""
    x = composition(moles)
    check(min(x) > 0 and len(direction) == 3 and isclose(fsum(direction), 0, abs_tol=1e-14)
          and all(isfinite(v) for v in (temperature, entropy, *direction)) and temperature > 0,
          "expected an interior point, a composition tangent and positive kelvin")
    return temperature * fsum((mw.R / xi + entropy / T_STAR * (2 * xi - 1)) * vi**2
                              for xi, vi in zip(x, direction, strict=True))


def separator(delta, half_width):
    """Two closed, independently bounded observation bands separate only at a strict gap."""
    check(isfinite(delta) and isfinite(half_width) and half_width >= 0, "invalid observation interval")
    return {"shift": delta, "individual_error_must_be_below": abs(delta) / 2,
            "disjoint_at_supplied_error": abs(delta) > 2 * half_width, "assumed_error": half_width}


def compare(moles, fill_g, ideal_margin):
    """Expose one extra scalar for each otherwise invisible perturbation at T*."""
    x = composition(moles)
    check(min(x) > 0 and isfinite(fill_g) and fill_g > 0 and isfinite(ideal_margin) and ideal_margin > 0,
          "need a ternary liquid, positive fill mass and positive ideal thymol margin")
    phase_cases = []
    for k in (9000, 18000):
        _, h, mu = shifts(moles, T_STAR, entropy=k)
        margin = ideal_margin - mu[1]
        check(0 < k < SHARP_LIMIT and margin < 0 and h == 0, "no strictly convex sign reversal",
              "Check the fixed reference state, phase margin and composition before reusing this witness.")
        phase_cases.append({
            "K_J_mol": k, "solid_minus_liquid_J_mol": margin, "homogeneous_heat_shift_J_mol": h,
            "mu_shift_J_mol": mu, "thymol_activity_RT_log_ratio_J_mol": separator(mu[1], 50),
        })
    g, h, mu = shifts(moles, T_STAR, heat=10000)
    check(g == 0 and not any(mu), "enthalpy witness leaked into the isothermal phase map")
    _, _, on_line = shifts((2, 2, 1), T_STAR, transverse=9000)
    _, _, off_line = shifts(x, T_STAR, transverse=9000)
    return report(
        scope="mathematical alternatives on an ideal reference, no physical parameter inference",
        T_K=T_STAR, x_M_T_C=x, ideal_solid_minus_liquid_J_mol=ideal_margin,
        strict_curvature_limit_J_mol=SHARP_LIMIT, phase_witnesses=phase_cases,
        heat_witness={"isothermal_mu_shift_J_mol": mu,
                      "homogeneous_heat_J_g": separator(h * fsum(moles) / fill_g, 0.5)},
        transverse_witness={"equimolar_mu_shift_J_mol": on_line,
                            "off_line_mu_M_minus_mu_T_J_mol": separator(off_line[0] - off_line[1], 10)},
        physical_status="unresolved until independent activities, heat and phase identity are available",
    )


def study():
    """Use the frozen private pure inputs, without loading the measured mixture panel."""
    check(not sys.argv[1:], "expected no arguments")
    trial.issued(COMMAND_MG)
    cards = trial.pure(clearing_score.fusion())
    ref = clearing_score.ternary_threshold(COMMAND_MG, cards)
    check(ref["crystal"] == 2 and ref["K"] == T_STAR, "changed reference or limiting crystal")
    masses = (COMMAND_MG["A_menthol"], COMMAND_MG["B_thymol"],
              COMMAND_MG["A_carrier"] + COMMAND_MG["B_carrier"])
    moles = tuple(m / (1000 * trial.MASS[i]) for i, m in enumerate(masses, 1))
    return compare(moles, sum(masses) / 1000, ref["margin_J_mol"])


if __name__ == "__main__":
    trial.run(study)
