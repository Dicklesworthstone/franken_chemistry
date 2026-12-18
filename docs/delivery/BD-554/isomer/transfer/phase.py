"""Ideal liquid, separate pure solids. Energies in J/mol and temperatures in kelvin."""
import sys
from dataclasses import dataclass
from math import exp, fsum, isfinite, log
from pathlib import Path
from statistics import median

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from thermal_crystal import R, Solid, bounded, check, solid_shift, solid_steps
from thermal_estimates import report


@dataclass(frozen=True)
class Phase:
    pure: Solid
    steps: tuple = ()

    def __post_init__(self):
        p = self.pure
        check(bounded(p.tm_K, 150, 600) and bounded(p.fusion_J_mol, 1000, 250000)
              and 0 <= p.delta_cp_J_mol_K <= p.fusion_J_mol / p.tm_K,
              "unsupported fusion or heat capacity",
              "Measure the fusion path and positive temperature-dependent heat over the relevant interval.")
        if self.steps:
            solid_steps([p.tm_K], [[{"transition_K": t, "transition_J_mol": h} for t, h in self.steps]])

    def log_sat(self, t):
        # Pure solid vs liquid chemical potential difference divided by RT.
        # All compositions <= 1 are undersaturated above the pure melting point.
        return self.pure.fusion(t)[0] - solid_shift(self.steps, t)


def crossing(residual, upper):
    """Increasing continuous residual with a unique root on the declared temperature range."""
    lo, hi = 150., upper
    check(lo <= hi and residual(lo) <= 0 <= residual(hi), "unbracketed equilibrium",
          "Check low-temperature phases and the pure reference values before extrapolating below 150 K.")
    for _ in range(55):
        mid = (lo+hi)/2
        if residual(mid) < 0:
            lo = mid
        else:
            hi = mid
    return hi


def liquidus(phases, fractions):
    """Mixture clears when all active crystals are undersaturated. No observed branch input."""
    check(1 <= len(phases) == len(fractions) <= 32 and all(bounded(x, 0, 1) for x in fractions)
          and abs(fsum(fractions)-1) <= 1e-12, "invalid liquid composition",
          "Supply normalized liquid mole fractions for every component.")
    active = [(i, p, log(x)) for i, (p, x) in enumerate(zip(phases, fractions, strict=True)) if x]
    if len(active) == 1:
        i, p, _ = active[0]
        return p.pure.tm_K, (i,)

    def residual(t):
        return min(p.log_sat(t)-lx for _, p, lx in active)

    t = crossing(residual, max(p.pure.tm_K for _, p, _ in active))
    return t, tuple(i for i, p, lx in active if abs(p.log_sat(t)-lx) <= 1e-10)


def eutectic(phases):
    """At coexistence of all pure solids the saturation mole fractions sum to one."""
    check(2 <= len(phases) <= 32, "expected at least two phases")
    def caps(t):
        return [exp(p.log_sat(t)) for p in phases]

    t = crossing(lambda v: fsum(caps(v))-1, min(p.pure.tm_K for p in phases))
    return t, caps(t)


def slope(points, tm, steps):
    """Estimate one effective entropy per branch with an endpoint anchor and no intercept.

    u = -ln(T/Tm), v = -R(ln x + solid_shift). Minimize sum |v - s*u|.
    The weighted median of v/u has weights u, so near-pure noisy secants have little leverage.
    """
    items = []
    for x, t in points:
        check(bounded(x, 0, 1) and x not in (0, 1) and bounded(t, 150, 600),
              "bad interior observation", "Verify the component and measured liquid composition.")
        u = log(tm/t)
        if u != 0:
            items.append((-R*(log(x)+solid_shift(steps, t))/u, abs(u)))
    total = fsum(w for _, w in items)
    check(total > 0, "uninformative branch", "Measure a mixture away from the pure endpoint.")
    acc = 0.
    for s, w in sorted(items):
        acc += w
        if acc >= total/2:
            check(isfinite(s) and s > 0, "branch incompatible with positive effective entropy",
                  "Measure phase identities, activities and pure transitions independently.")
            return s
    raise ArithmeticError("unresolved weighted median")


def calibrate(phase, branches):
    """Median of partner estimates. Never overwrite the measured pure input."""
    check(bool(branches), "no other partner", "Acquire a disjoint binary diagram or use pure inputs only.")
    s = median(slope(points, tm, phase.steps) for tm, points in branches)
    p = phase.pure
    h = p.tm_K*s
    return Phase(Solid(p.g_mol, p.tm_K, h, h/p.tm_K), phase.steps)


def predict(phases, fractions):
    t, solids = liquidus(phases, fractions)
    te, xe = eutectic(phases)
    return report(liquidus_K=t, last_solid_indices=solids, eutectic_K=te, eutectic_x=xe,
                  assumptions="Ideal liquid, pure solids, equilibrium. No kinetics or phase identification.")
