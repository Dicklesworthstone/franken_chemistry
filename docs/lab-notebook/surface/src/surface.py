"""Equilibrium Butler model for a single liquid. SI units. Conditional estimates only."""
from math import isfinite
from pathlib import Path
import runpy

import numpy as np
from scipy.optimize import brentq, root
from scipy.special import logsumexp, xlogy

coexist = runpy.run_path(str(Path(__file__).with_name("coexist.py")))
mix = coexist["mix"]
R, check = mix["R"], mix["check"]
NA = 6.02214076e23


def array(values):
    check(all(type(v) in (int, float, np.float64) and isfinite(v) and v > 0 for v in values),
          "supply positive finite values. Omit absent species")
    return np.asarray(values, float)


def surface(x, temperature_K, molar_mass_g_mol, density_kg_m3, tension_N_m, groups=None):
    """Set the chemical potentials of an exchangeable monolayer from the bulk activities.

    The surface and bulk have the same excess Gibbs law. Excess surface free energy is
    measured relative to a hypothetical surface with the pure tensions and pure molar areas.
    """
    bulk, mass, rho, sigma = map(array, [x, molar_mass_g_mol, density_kg_m3, tension_N_m])
    n = len(bulk)
    check(1 <= n <= 3 and all(a.shape == (n,) for a in (bulk, mass, rho, sigma)),
          "one to three present constituents with complete pure inputs required")
    mix["simplex"](bulk)
    t = float(array([temperature_K])[0])
    volumes = mass*.001/rho
    areas = NA**(1/3) * volumes**(2/3)
    b = areas/(R*t)
    ln_x = np.log(bulk)
    # Ideal Butler: every possible tension implies one surface inventory.
    # Its total is strictly increasing; normalization gives the unique tension.
    def balance(s):
        return logsumexp(ln_x+b*(s-sigma))

    if np.ptp(sigma) == 0:
        ideal = float(sigma[0])
    else:
        ideal = brentq(balance, min(sigma)-1e-10, max(sigma)+1e-10, xtol=1e-15)
    initial = ln_x+b*(ideal-sigma)
    answer = dict(colour="Estimated", admitted=False, grants=[], ideal_N_m=ideal,
                  ideal_surface_x=np.exp(initial).tolist(), area_m2_mol=areas.tolist(),
                  additive_density_kg_m3=float((bulk@mass)*.001/(bulk@volumes)))
    if groups is None:
        return answer
    check(len(groups["counts"]) == n, "check group order against components")
    model = mix["_common"]["Groups"](**groups)
    g = mix["Mixture"](**groups).at(t)
    def ln_gamma(y):
        return np.asarray(model.log_gamma(y, t))

    mu = ln_x+ln_gamma(bulk)
    def residual(z):
        ln_s = z[:-1]-logsumexp(z[:-1])
        return np.r_[ln_s+ln_gamma(np.exp(ln_s))-mu-b*(z[-1]-sigma), logsumexp(z[:-1])]

    solutions = []
    for start in (initial, ln_x):
        result = root(residual, np.r_[start, ideal], tol=1e-11)
        if np.max(np.abs(residual(result.x))) < 1e-8:
            solutions.append((result.x[-1], np.exp(result.x[:-1])))
    check(solutions, "unresolved nonideal surface chemical potentials")
    tension, y = min(solutions, key=lambda v: v[0])
    check(isfinite(tension) and tension > 0, "surface tension outside physical domain")

    # Independently check macroscopic free energy and the surface grand potential on a
    # simplex grid, including pure boundaries. This is a diagnostic, not a stability proof.
    def tangent(q):
        v = np.asarray(q)
        d = xlogy(v, v).sum()+g(v)[0]/(R*t)-v@mu
        return d, d+v@(b*(sigma-tension))

    check(abs(tangent(bulk)[0]) < 1e-8 and abs(tangent(y)[1]) < 1e-8,
          "free energy inconsistent with chemical potentials")
    gap = np.min([tangent(q) for q in coexist["grid"](n, 24)], axis=0)
    check(min(gap) >= -1e-8, "competing phase or lower surface free energy on test mesh")
    answer.update(unifac_N_m=float(tension), unifac_surface_x=y.tolist(),
                  grid_bulk_surface_min_RT=gap.tolist())
    return answer
