"""Finite-domain equilibrium and kinetics for a conditional dry polar network.

No transition rates are inferred from electronic energies. All energies for the
finite-state solver are in kBT. Row probabilities multiply propagators on the left.
"""
from dataclasses import dataclass
from functools import lru_cache
from math import exp, isfinite, log2, ceil

import numpy as np
from scipy.optimize import minimize_scalar
from scipy.special import expit, rel_entr, softmax


KT = 1.380649e-23 * 298.15
GRID = (0., .5, 1., 1.5, 2., 2.5, 3., 4.)


def check(test, reason):
    if not test:
        raise ValueError(reason)


@dataclass(frozen=True)
class Film:
    volume_nm3: float = 125.
    dp: float = .004         # C/m²
    step: float = .10        # fractional shortening
    midpoint: float = 5e6    # V/m
    modulus: float = 15e6    # Pa
    low: float = -10e6
    high: float = 20e6

    def __post_init__(self):
        check(all(isfinite(x) for x in vars(self).values()) and self.volume_nm3 > 0 and
              self.modulus > 0 and 0 < self.step < 1 and self.dp > 0 and self.high > self.low,
              "nonphysical film or reversed field range")

    @property
    def beta(self):
        return self.volume_nm3 * 1e-27 / KT

    def bias(self, field, stress):
        return self.beta * (self.dp * (field - self.midpoint) - stress * self.step)

    def screen(self):
        """Independent rigid domains. Constant load on, no load on reset."""
        start = expit(self.bias(self.low, 0.))

        def stroke(stress):
            return self.step * (expit(self.bias(self.high, stress)) - start) - stress / self.modulus

        end = self.dp * (self.high - self.low) / self.step
        result = minimize_scalar(lambda s: -s * stroke(s), bounds=(0, end), method="bounded")
        check(result.success, "constant-load optimization failed")
        return dict(volume_nm3=self.volume_nm3, stress_kPa=result.x/1000, strain=stroke(result.x),
                    work_kJ_m3=-result.fun/1000)


@lru_cache(maxsize=4)
def states(n):
    check(isinstance(n, int) and 2 <= n <= 8, "enumeration requires 2 to 8 sites")
    ids = np.arange(1 << n)
    masks = 1 << np.arange(n)
    occ = ((ids[:, None] & masks) > 0).astype(float)
    return occ, 2*occ - 1, ids[:, None] ^ masks


def propagate(event, attempts):
    """Poisson uniformization with scaling and squaring. Positive stochastic steps.

    One event chooses a uniformly random site and redraws it conditional on
    the others. Attempts includes redraws which leave that site unchanged.
    """
    check(isfinite(attempts) and 0 < attempts <= 1.e12, "unresolved lifetime or frequency")
    check(np.min(event) >= -1.e-15 and np.max(abs(event.sum(axis=1)-1)) < 1.e-12,
          "uniformized event not stochastic")
    scale = max(0, ceil(log2(attempts)))
    mu = attempts / (1 << scale)
    term = np.eye(len(event)) * exp(-mu)
    total = term.copy()
    for r in range(1, 20):  # at mu <= 1, remaining Poisson tail < 2e-19
        term = (term @ event) * (mu / r)
        total += term
    for _ in range(scale):
        total = total @ total
        total /= total.sum(axis=1, keepdims=True)
    check(np.max(abs(total.sum(axis=1) - 1.)) < 1.e-8, "propagator lost probability")
    return total / total.sum(axis=1, keepdims=True)


def periodic(up, down):
    period = up @ down
    system = period.T - np.eye(len(period))
    system[-1, :] = 1.
    rhs = np.zeros(len(period))
    rhs[-1] = 1.
    before = np.linalg.solve(system, rhs)
    after = before @ up
    check(np.max(abs(after @ down - before)) < 1.e-11 and abs(before.sum()-1) < 1.e-11
          and min(before.min(), after.min()) > -1.e-12, "periodic state did not close")
    return before, after


def half(film, bonds, offsets, field, stress, dwell_ratio):
    """j_i couples i and i+1. The final bond closes the ring, or is zero for a free end."""
    n = len(bonds)
    occ, spins, other = states(n)
    logw = (spins * np.roll(spins, -1, axis=1)) @ bonds
    logw += occ @ film.bias(field - offsets, stress) / n
    stationary = softmax(logw)
    rows = np.arange(len(occ))[:, None]
    event = np.zeros((len(occ), len(occ)))
    event[rows, other] = expit(logw[other] - logw[:, None]) / n
    np.fill_diagonal(event, 1. - event.sum(axis=1))
    flux = stationary[:, None] * event
    check(np.max(abs(flux - flux.T)) < 1.e-13 and event.min() >= -1.e-15, "detailed balance")
    return stationary, propagate(event, n * dwell_ratio)


def cycle(j, *, end=None, n=8, film=Film(), stress=200000., hz=10., tau_ms=.5, offsets_MVm=None):
    """One periodic square cycle. Heat is checked independently by KL contraction."""
    check(all(isfinite(x) for x in (stress, hz, tau_ms, j)) and 0 <= j <= 4 and stress >= 0
          and hz > 0 and tau_ms > 0, "invalid cycle inputs")
    occ = states(n)[0].mean(axis=1)
    bonds = np.full(n, float(j))
    if end is not None:
        check(isfinite(end) and 0 <= end <= 4, "closing bond outside grid")
        bonds[-1] = end
    offsets = np.zeros(n) if offsets_MVm is None else np.asarray(offsets_MVm, dtype=float)*1e6
    check(offsets.shape == (n,) and np.isfinite(offsets).all(), "one finite midpoint offset per site")
    dwell = 500. / hz / tau_ms
    lo, down = half(film, bonds, offsets, film.low, 0., dwell)
    hi, up = half(film, bonds, offsets, film.high, stress, dwell)
    before, after = periodic(up, down)
    swing = float((after - before) @ occ)
    static = float((hi - lo) @ occ)
    first = float((lo @ up - lo) @ occ)

    def relax(p, q, eq):
        # A term can be a few ulp negative in the stationary linear solve.
        return float((rel_entr(np.maximum(p, 0.), eq) - rel_entr(np.maximum(q, 0.), eq)).sum())

    loss = (relax(before, after, hi) + relax(after, before, lo)) / film.beta
    electric = film.dp * (film.high - film.low) * swing
    transformation = stress * film.step * swing
    check(loss > -1.e-6 and abs(loss - (electric - transformation)) < 1.e-5, "first-law residual")
    # Dead-load engagement at fixed state costs sigma²/Y for the two dissipative load switches together.
    penalty = stress**2 / film.modulus
    return dict(j=float(j), closing_j=float(bonds[-1]), tau_ms=tau_ms, hz=hz, stress_kPa=stress/1000,
                static_du=static, first_du=first, periodic_du=swing, u_low=float(before @ occ),
                u_high=float(after @ occ), input_kJ_m3=electric/1000, heat_switch_kJ_m3=loss/1000,
                engage_kJ_m3=penalty/1000, reversible_load_kJ_m3=transformation/1000,
                static_kJ_m3=(stress * film.step * static - penalty)/1000,
                delivered_kJ_m3=(transformation - penalty)/1000)


def study():
    ring = [cycle(j) for j in GRID]
    chain = [cycle(j, end=0.) for j in GRID]
    key = "delivered_kJ_m3"

    def interior(rows):
        return max(x[key] for x in rows[1:-1]) > max(rows[0][key], rows[-1][key])

    scores = dict(ring_interior=interior(ring), chain_interior=interior(chain),
                  ring_j4_frozen=ring[-1]["periodic_du"] < .1*ring[-1]["static_du"],
                  seam_j2_advantage=chain[4][key] - ring[4][key] > 1.,
                  seam_j1_static_loss=chain[2]["static_du"] < ring[2]["static_du"])
    return dict(assumptions=vars(Film()), kBT_J=KT, n=8, rigid=[Film(v).screen() for v in (15.625, 125., 500.)],
                ring=ring, chain=chain, score=scores,
                rate=[cycle(2., end=end, tau_ms=t) for t in (.05, .1, 1., 5.) for end in (None, 0.)],
                seam=[cycle(2., end=end) for end in (.25, .5, .75, 1., 1.25, 1.5, 1.75)],
                # Same ±10 MV/m offsets and mean, different spatial correlations.
                disorder=[dict(pattern=name, **cycle(2., end=0., offsets_MVm=offsets))
                          for name, offsets in [("alternating", [-10, 10]*4), ("blocks", [-10]*4+[10]*4),
                                                ("ends_low", [-10]*2+[10]*4+[-10]*2)]])
