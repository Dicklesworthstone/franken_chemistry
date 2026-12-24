"""Quiet muscles. Conditional, rate-independent compression of a free-area dielectric.

The two spectral functions share the same uniaxial excess curvature. The single
voltage endpoint fixes one weighted integral of its allocation. A task or a
compression reading adds only two cut points, so no material grid is needed.
All stresses are nominal and in Pa. Lengths are in m and forces in N.
"""
from dataclasses import dataclass
from math import isfinite
from pathlib import Path
import runpy
import warnings

import numpy as np
from scipy.optimize import OptimizeWarning, brentq, linprog

HERE = Path(__file__).resolve().parent
ev = runpy.run_path(str(HERE/"evaluate.py"))
ring = ev["model"]("annulus")
S, UNIT, SOFT, HARD = (ring[k] for k in ("PRESSURE", "UNIT", "KL", "KH"))
PITCH = ring["REF"][4]*1.e-6
END = (1.+ring["REF"][6])**-2
G = 5000.
GAP = .0001
# Changes of slope of the assumed *nominal tangent*. The three central
# values after 1 are from Table 2, doi:10.1021/acsami.2c23026, exo-E62 prime.
KNOTS = ((1., 40000.), (1.1, -37500.), (1.5, -500.), (2., -2000.))
TASKS = (("touch", SOFT, .0015*SOFT), ("grip", HARD, 8.175))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def residual(x):
    """R, R' and R'' after removing the neo-Hookean energy on the tension path."""
    require(isfinite(x) and x > 0., "expected a finite positive stretch")
    if x <= 1.:
        return 0., 0., 0.
    # With the small-strain tangent 3G the residual starts at cubic order.
    w = G*(x-1.)**3/x
    p = G*(x-1.)**2*(2.*x+1.)/x**2
    k = 2.*G*(1.-x**-3)
    for knot, change in KNOTS:
        dx = max(x-knot, 0.)
        w += change*dx**3/6.
        p += change*dx**2/2.
        k += change*dx
    return w, p, k


@dataclass(frozen=True)
class Law:
    """V''/R'' in successive intervals from 1. Extend the last share beyond the fit."""
    cuts: tuple
    shares: tuple

    def __post_init__(self):
        require(len(self.cuts) == len(self.shares)+1 and len(self.shares) > 0 and self.cuts[0] == 1.
                and all(a < b and isfinite(b) for a, b in zip(self.cuts, self.cuts[1:]))
                and all(0. <= f <= 1. for f in self.shares), "invalid cofactor split")

    def split(self, x):
        """Value and derivative of V, integrating each interval with its own initial slope."""
        value = slope = 0.
        for i, share in enumerate(self.shares):
            l = self.cuts[i]
            if x <= l:
                break
            r = x if i == len(self.shares)-1 else min(x, self.cuts[i+1])
            wl, pl, _ = residual(l)
            wr, pr, _ = residual(r)
            value += share*(wr-wl-pl*(r-l)+(x-r)*(pr-pl))
            slope += share*(pr-pl)
        return value, slope

    def energy(self, F):
        """Mechanical energy per reference volume for an isochoric 3×3 deformation."""
        F = np.asarray(F, dtype=float)
        require(F.shape == (3, 3) and np.isfinite(F).all() and abs(np.linalg.det(F)-1.) < 1.e-9,
                "expected a volume preserving deformation")
        stretches = np.linalg.svd(F, compute_uv=False)
        cofactors = np.linalg.svd(np.linalg.inv(F).T, compute_uv=False)
        return (.5*G*(np.sum(F*F)-3.)
                + sum(residual(x)[0]-self.split(x)[0] for x in stretches)
                + .5*sum(self.split(y*y)[0] for y in cofactors))

    def compression(self, c):
        """Positive resisting stress at thickness ratio c with free lateral edges."""
        require(END <= c <= 1., "compression outside the free comparison interval")
        a = c**(-.5)
        return (G*(c**-2-c) + (residual(a)[1]-self.split(a)[1])/c**1.5
                + self.split(c**-2)[1]/c**3)


def travel(force, stiffness, gap=GAP):
    require(0. <= gap <= .0004 and force >= 0. and stiffness > 0., "invalid gap, force or stiffness")
    return gap + force/stiffness + .00025*(force/5.)**(2./3.)


def geometry(layers, gap=GAP):
    require(type(layers) is int and 130 <= layers <= 360, "expected 130 to 360 whole layers")
    height = layers*PITCH
    ratios = [1.-travel(f, k, gap)/height for _, k, f in TASKS]
    require(min(ratios) >= END, "target beyond the compression endpoint")
    return height, ratios


def equilibrium(law, layers, units, stiffness, gap=GAP):
    """Solve for receiver force directly, without using the target inequality."""
    height, _ = geometry(layers, gap)
    require(type(units) in (int, float) and isfinite(units) and units > 0.
            and stiffness in (SOFT, HARD), "unsupported receiver")
    area = units*UNIT/height

    def margin(force):
        c = 1.-travel(force, stiffness, gap)/height
        if c < END:
            # A continuous extension for bracketing only. The endpoint is
            # already beyond charge-controlled free motion for every fitted law.
            c = END
        return area*(S*c-law.compression(c))-force

    require(margin(0.) > 0. and margin(stiffness*height) < 0., "unbracketed receiver force")
    force = brentq(margin, 0., stiffness*height, xtol=1.e-13)
    c = 1.-travel(force, stiffness, gap)/height
    require(c > END and abs(margin(force)) < 1.e-8, "unresolved receiver equilibrium")
    return force


def target_row(c, cuts):
    """Constant and weights on the V' increments in c³ times compressive stress."""
    require(END <= c <= 1., "compression outside the fitted interval")
    a, b = c**(-.5), c**-2
    base = G*(c-c**4) + c**1.5*residual(a)[1]
    right = np.asarray(cuts[1:])
    weights = (right <= b).astype(float) - c**1.5*(right <= a)
    return base, weights


def solve(cost, capacities, constraint, rhs, limits, bounds, *, optional=False):
    """Small continuous linear program. Do not use the host's default thread pool."""
    with warnings.catch_warnings():
        warnings.filterwarnings("ignore", message=r"Unrecognized options detected: .*threads.*", category=OptimizeWarning)
        result = linprog(cost, A_ub=limits, b_ub=bounds, A_eq=[constraint], b_eq=[rhs],
                         bounds=[(0., x) for x in capacities], method="highs",
                         options={"threads": 1, "primal_feasibility_tolerance": 1.e-9,
                                  "dual_feasibility_tolerance": 1.e-9})
    if result.status == 2 and optional:
        return None
    require(result.success, "inconsistent compression data or unresolved linear program")
    x = result.x
    require(abs(constraint@x-rhs) < 1.e-6 and min(x) >= -1.e-7
            and all(y is None or v <= y+1.e-7 for v, y in zip(x, capacities, strict=True))
            and (limits is None or max(limits@x-bounds) < 1.e-6), "infeasible allocation")
    return x


class Support:
    """All fitted splits for a layer count and optional readings (c, low Pa, high Pa)."""

    def __init__(self, layers, readings=(), *, gap=GAP):
        self.layers = layers
        self.height, self.ratios = geometry(layers, gap)
        self.readings = tuple(readings)
        for c, lo, hi in self.readings:
            require(all(isfinite(q) for q in (c, lo, hi)) and END <= c <= 1. and lo <= hi,
                    "invalid compression observation")
        ratios = [END, *self.ratios, *(c for c, _, _ in self.readings)]
        self.cuts = tuple(sorted({1., *(c**p for c in ratios for p in (-.5, -2))}))
        self.cap = np.diff([residual(x)[1] for x in self.cuts])
        base, self.eq = target_row(END, self.cuts)
        self.rhs = S-base
        require(min(self.cap) >= 0. and min(self.eq) > 0. and 0. < self.rhs < self.eq@self.cap,
                "free endpoint incompatible with tension")
        matrices, bounds = [], []
        for c, lo, hi in self.readings:
            bias, row = target_row(c, self.cuts)
            matrices.extend([row, -row])
            bounds.extend([hi*c**3-bias, bias-lo*c**3])
        self.limits = np.array(matrices).reshape(-1, len(self.cap))
        self.bounds = np.array(bounds)
        self.bases, self.rows = [], []
        for c in self.ratios:
            bias, row = target_row(c, self.cuts)
            self.bases.append(bias/c**3)
            self.rows.append(row/c**3)
        self.rows = np.array(self.rows)
        self.demand = np.array([f*self.height/UNIT for _, _, f in TASKS])
        self.available = S*np.array(self.ratios)-self.bases

    def law(self, x):
        v = np.divide(x, self.cap, where=self.cap > 0., out=np.zeros_like(self.cap))
        law = Law(self.cuts, tuple(np.clip(v, 0., 1.)))
        require(abs(END**3*law.compression(END)-S) < 1.e-6 and
                all(lo-1.e-6 <= law.compression(c) <= hi+1.e-6 for c, lo, hi in self.readings),
                "rounded allocation violates the observations")
        return law

    def extreme(self, task, high):
        """Sharp marginal extremum. Without observations also check by greedy filling."""
        cost = self.rows[task]*(-1. if high else 1.)
        x = solve(cost, self.cap, self.eq, self.rhs,
                  self.limits if self.readings else None, self.bounds if self.readings else None)
        if not self.readings:
            rest = self.rhs
            greedy = np.zeros_like(x)
            for j in np.argsort(cost/self.eq, kind="stable"):
                greedy[j] = min(self.cap[j], max(0., rest)/self.eq[j])
                rest -= greedy[j]*self.eq[j]
            require(abs(rest) < 1.e-6 and abs(cost@(greedy-x)) < 1.e-6, "greedy and linear bounds disagree")
            x = greedy
        law = self.law(x)
        value = self.bases[task]+self.rows[task]@x
        require(abs(law.compression(self.ratios[task])-value) < 1.e-6, "stress witness failed")
        return value, law

    def joint(self):
        """Maximize 1 / units with the *same* allocation supporting touch and grip."""
        limits = np.vstack((np.column_stack((self.limits, np.zeros(len(self.limits)))),
                            np.column_stack((self.rows, self.demand))))
        x = solve(np.r_[np.zeros(len(self.cap)), -1.], [*self.cap, None],
                  np.r_[self.eq, 0.], self.rhs, limits, np.r_[self.bounds, self.available], optional=True)
        if x is None or x[-1] <= 0.:
            return None
        law = self.law(x[:-1])
        for i, c in enumerate(self.ratios):
            require(law.compression(c)+self.demand[i]*x[-1] <= S*c+1.e-6, "no common stress witness")
        return 1./x[-1]

    def thresholds(self):
        limits = [[self.extreme(i, high)[0] for high in (False, True)] for i in range(2)]
        worst = S*np.array(self.ratios)-np.array(limits)[:, 1]
        robust = max(self.demand/worst) if min(worst) > 0. else None
        possible = self.joint()
        require(robust is None or (possible is not None and possible <= robust+1.e-7), "inverted joint limits")
        return dict(layers=self.layers, thickness_ratios=self.ratios, resistance_Pa=limits,
                    possible_units=possible, robust_units=robust)


def verdict(row, units):
    require(type(units) is int and 1 <= units <= 20, "expected 1 to 20 whole volumes")
    for key, label in (("robust_units", "all"), ("possible_units", "mixed")):
        cut = row[key]
        if cut is not None and units >= cut:
            return label
    return "none"
