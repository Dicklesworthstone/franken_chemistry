"""Classical orientation integration and fluid coexistence from one Helmholtz energy.

Pressure in Pa, lengths in angstroms, temperatures in K, number densities per cubic angstrom.
The pressure and chemical potential paths have no measured fluid constants.
"""

import math
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from scipy.constants import Avogadro, Boltzmann, R
from scipy.interpolate import PchipInterpolator
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import DomainError, check

PA_PER_K_A3 = Boltzmann * 1e30  # Pa per K per molecule/angstrom^3
MOLAR = 1e24 / Avogadro  # molecules/angstrom^3 to mol/cm^3


class PairFluid:
    """Closed core below the mesh and zero interaction beyond. No fitted asymptote."""

    def __init__(self, radii, energies, weights, *, linear=False, order=16):
        r = np.asarray(radii, dtype=float)
        u = np.asarray(energies, dtype=float)
        w = np.asarray(weights, dtype=float)
        check(
            r.ndim == w.ndim == 1
            and len(r) >= 3
            and u.shape == (len(w), len(r))
            and np.isfinite(u).all()
            and np.isfinite(r).all()
            and r[0] > 0
            and min(np.diff(r)) > 0
            and np.all(w > 0)
            and abs(w.sum() - 1.0) < 1e-12
            and np.all(u[:, 0] > 0)
            and type(order) is int
            and 2 <= order <= 64,
            "invalid or unclosed pair mesh",
            "Check radial order, quadrature normalization, repulsive core and every electronic result.",
        )
        # Integrate r² dr independently on each knot interval to resolve the repulsive wall.
        nodes, weight = np.polynomial.legendre.leggauss(order)
        half = np.diff(r)[:, None] / 2
        grid = r[:-1, None] + half * (1 + nodes)
        self.u = PchipInterpolator(r, u, axis=1)(grid).ravel()
        self.volume = (2 * math.pi * w[:, None, None] * half * weight * grid**2).ravel()
        self.core = 2 * math.pi * r[0] ** 3 / 3
        self.linear = linear

    def state(self, t):
        check(
            not isinstance(t, (bool, np.bool_)) and 0 < t < 1.0e5 and np.min(self.u) > -600 * t,
            "unresolved Boltzmann weights",
            "Check the temperature and inspect the most attractive dimer energy.",
        )
        z = self.u / t
        rep = self.core + self.volume @ (-np.expm1(-np.maximum(z, 0)))
        neg = np.minimum(z, 0)
        attr = self.volume @ (-neg if self.linear else np.expm1(-neg))
        # B2 = rep - attr. The HS second virial is four times the sphere volume.
        return State(t, rep / 4, attr / (rep / 4))


def zhs(eta):
    return (1 + eta + eta**2 - eta**3) / (1 - eta) ** 3


def dhs(eta):
    """d(eta Z_HS)/d eta."""
    return (1 + 4 * eta + 4 * eta**2 - 4 * eta**3 + eta**4) / (1 - eta) ** 4


# The spinodals merge at the minimum of dhs/(2 eta).
ETA_C = brentq(lambda e: e**5 - 5 * e**4 + 4 * e**3 + 20 * e**2 + 5 * e - 1, 0, 0.5)
A_C = dhs(ETA_C) / (2 * ETA_C)


@dataclass(frozen=True)
class State:
    t: float
    volume: float
    attraction: float

    @property
    def b2(self):
        return self.volume * (4 - self.attraction)

    def free(self, e):
        """Residual Helmholtz energy per particle divided by kT."""
        return e * (4 - 3 * e) / (1 - e) ** 2 - self.attraction * e

    def pressure(self, e):
        return e * (zhs(e) - self.attraction * e)

    def mu(self, e):
        # A density-independent reference cancels at fixed temperature.
        return math.log(e) + self.free(e) + zhs(e) - 1 - self.attraction * e

    def stiffness(self, e):
        return dhs(e) - 2 * self.attraction * e

    def pascals(self, e):
        return PA_PER_K_A3 * self.t / self.volume * self.pressure(e)

    def coexist(self):
        """Find the unique stable roots sharing pressure and chemical potential."""
        check(
            self.attraction > A_C * (1 + 1e-10),
            "single fluid or critical degeneracy",
            "Resolve the subcritical temperature range before separating densities.",
        )
        try:
            return self._stable_roots()
        except DomainError:
            raise
        except (ArithmeticError, RuntimeError, ValueError) as exc:
            raise DomainError(
                "coexistence outside numerical resolution",
                "Inspect spinodal separation and resolve pressure and chemical potential.",
            ) from exc

    def _stable_roots(self):
        gas = brentq(self.stiffness, 0.0, ETA_C)
        liquid = brentq(self.stiffness, ETA_C, 0.999)
        low, high = max(0.0, self.pressure(liquid)), self.pressure(gas)

        def roots(p):
            eg = brentq(lambda e: self.pressure(e) - p, 0.0, gas, xtol=1e-100, maxiter=250)
            el = brentq(lambda e: self.pressure(e) - p, liquid, 0.999, xtol=1e-15)
            return eg, el

        def delta(logp):
            eg, el = roots(math.exp(logp))
            return self.mu(eg) - self.mu(el)

        # Stay inside the three-root interval after the log/exp round trip near the critical point.
        margin = max((high - low) * 1e-6, 8 * math.ulp(high))
        lower = math.log(low + margin) if low else -95.0
        upper = math.log(high - margin)
        check(
            lower < upper and delta(lower) < 0 < delta(upper),
            "stable coexistence unresolved",
            "Inspect the two spinodals and pressure resolution.",
        )
        eg, el = roots(math.exp(brentq(delta, lower, upper, xtol=1e-13)))
        check(
            0 < eg < gas < liquid < el < 1
            and self.stiffness(eg) > 0
            and self.stiffness(el) > 0
            and abs(self.mu(eg) - self.mu(el)) < 1e-8
            and abs(self.pressure(eg) - self.pressure(el)) < min(1e-10, 1e-5 * self.pressure(eg)),
            "coexistence residual too large",
            "Increase pressure resolution before interpreting the dilute vapor endpoint.",
        )
        return eg, el


def critical(fluid, low=30.0, high=600.0):
    check(
        not any(isinstance(x, (bool, np.bool_)) for x in (low, high)) and 0 < low < high < 1.0e5,
        "invalid temperature interval",
    )

    def gap(t):
        return fluid.state(t).attraction - A_C

    scan = np.geomspace(low, high, 33)
    # A root on either edge still belongs to the interval. Reject a second
    # crossing, including an isolated tangency sampled above a resolved loop.
    signs = [np.sign(gap(float(t))) for t in scan]
    if all(x < 0 for x in signs):
        return None
    check(
        signs[-1] <= 0 and signs.count(0) <= 1 and signs == sorted(signs, reverse=True),
        "ambiguous critical crossing",
        "Extend the temperature interval or test for reentrant behavior.",
    )
    return fluid.state(brentq(gap, low, high))


def sat(fluid, t, dt=0.001):
    check(
        not isinstance(dt, (bool, np.bool_)) and 0 < dt < t and t - dt < t < t + dt,
        "invalid enthalpy difference step",
        "Use a resolvable temperature step with two positive temperatures.",
    )
    s = fluid.state(t)
    g, l = s.coexist()

    # d(alpha_res)/dT must be at constant NUMBER DENSITY, not constant packing.
    def enthalpy(e):
        def residual(state):
            return state.free(e * state.volume / s.volume)

        slope = (residual(fluid.state(t + dt)) - residual(fluid.state(t - dt))) / (2 * dt)
        return R * t * (s.pressure(e) / e - t * slope)

    return {
        "T_K": t,
        "pressure_Pa": s.pascals(g),
        "vapor_mol_L": 1000 * MOLAR * g / s.volume,
        "liquid_mol_L": 1000 * MOLAR * l / s.volume,
        "heat_J_mol": enthalpy(g) - enthalpy(l),
        "liquid_packing": l,
    }


def boiling(fluid, tc, pressure=101325.0):
    check(
        not isinstance(pressure, (bool, np.bool_)) and 0 < pressure < math.inf,
        "invalid boiling pressure",
        "Supply a positive finite absolute pressure in pascals.",
    )
    critical_state = fluid.state(tc)
    check(
        math.isclose(critical_state.attraction, A_C, rel_tol=1.0e-10),
        "wrong critical temperature",
        "Compute the critical point of this pair model first.",
    )
    pc = critical_state.pascals(ETA_C)
    if pressure >= pc:
        return None

    def residual(t):
        if t == tc:
            return pc - pressure
        s = fluid.state(t)
        return s.pascals(s.coexist()[0]) - pressure

    def crossing(low, high):
        root = brentq(residual, low, high)
        result = sat(fluid, root)
        check(
            math.isclose(result["pressure_Pa"], pressure, rel_tol=1.0e-8),
            "unresolved saturation pressure",
            "Resolve the pressure root at higher precision.",
        )
        return result

    high = tc * (1 - 1e-4)
    if residual(high) <= 0:
        # Use the known limiting pressure without attempting two distinct roots at Tc.
        return crossing(high, tc)
    for f in np.arange(0.95, 0.04, -0.05):
        low = float(tc * f)
        if residual(low) <= 0:
            return crossing(low, high)
        high = low
    raise DomainError(
        "saturation pressure not bracketed", "Extend the temperature search and pressure precision."
    )
