"""Load-line checks with the quiet-muscles mounting convention. SI except labeled outputs."""
from dataclasses import dataclass
from functools import lru_cache
from math import hypot, isfinite, pi

import numpy as np
from scipy.optimize import brentq
from scipy.special import i0e

KT = 1.380649e-23 * 298.15
D = 3.33564e-30
EPS0 = 8.8541878128e-12
G = 90 / 15.4
PASSIVE = .45 / .09**2
LOADED = PASSIVE + 70.20485265117246 * (1/.1 + 1/.552)
TARGET = .0015
LENGTH = .01334086
AREA = 5e-6 / LENGTH
SERIES = 1.e5
ETA = .85


@lru_cache(maxsize=6)
def grid(count):
    if not isinstance(count, int) or not 64 <= count <= 4096:
        raise ValueError("angular resolution out of scope")
    t = (np.arange(count) + .5) * (pi / (2 * count))
    return np.cos(t), np.sin(t), (t - pi/6)**2 / 2


@dataclass(frozen=True)
class Rods:
    forward: float = 1.
    dipole_D: float = 100.
    bend: float = 30.
    path_nm2: float = 64.
    cone: bool = False
    count: int = 500

    def __post_init__(self):
        if not (all(isfinite(x) for x in (self.forward, self.dipole_D, self.bend, self.path_nm2))
                and 0 <= self.forward <= 1 and self.dipole_D >= 0 and self.path_nm2 > 0 and self.bend >= 0):
            raise ValueError("invalid orientation, dipole, footprint or stiffness")

    def weights(self, field_MVm, stress_kPa):
        c, s, bend = grid(self.count)
        mech = stress_kPa * 1e3 * self.path_nm2 * 1e-18 * 10e-9 / KT
        h = 2 * self.dipole_D * D * field_MVm * 1e6 / KT
        # Pair plane fixed to one side, or freely turning about the tensile axis.
        bias = s*h
        if self.cone:
            bias = abs(bias) + np.log(i0e(bias)) + np.log(s)
        logw = c * mech - self.bend * bend + bias
        prob = np.exp(logw - logw.max())
        return prob / prob.sum()

    def span(self, field_MVm, stress_kPa):
        c = grid(self.count)[0]
        w = self.weights(field_MVm, stress_kPa)
        if self.forward < 1.:
            w = self.forward*w + (1 - self.forward)*self.weights(-field_MVm, stress_kPa)
        return 10. * float(c @ w)

    def slope(self):
        """dP/d(shortening) at zero stress and field, from a covariance ratio."""
        if self.cone:
            return 0.
        c, s, _ = grid(self.count)
        prob = self.weights(0., 0.)
        dl = 10. * (c - c @ prob)
        dp = 2*self.dipole_D * (s - s @ prob)
        return -(2*self.forward-1) * float(prob @ (dl*dp) / (prob @ (dl*dl))) * D*1.e27/self.path_nm2

    def stroke(self, ms, released, hz=10., eta=ETA, spring=SERIES, preload=5., parallel=250.):
        """Mean span of series paths. Return is an endpoint convention, not contact dynamics."""
        if (not all(isfinite(x) for x in (ms, hz, eta, spring, preload, parallel))
                or ms < 0 or hz <= 0 or not 0 < eta <= 1 or spring <= 0 or preload < 0 or parallel < 0):
            raise ValueError("invalid filter or load")
        bias = 15. / hypot(1., 2*pi*hz*ms/1000)
        start = self.span(-10., preload)

        def tip(field, stiffness, factor):
            def mismatch(mm):
                f = G * stiffness * mm / 1000
                strain = (mm / (1000 * G) + f / spring) / LENGTH
                stress = preload + parallel * strain + factor * f / (1000 * AREA)
                return self.span(field, stress) / start - 1 + strain

            # A negative mathematical root means the tensile-only fixture has gone slack.
            if mismatch(0.) >= -1.e-14:
                return 0.
            return brentq(mismatch, 0., 8.)

        peak = tip(5 + bias, LOADED, 1 / eta)
        rest = tip(5 - bias, PASSIVE if released else LOADED, eta)
        return dict(forward=self.forward, dipole_D=self.dipole_D, lag_ms=ms, released=released,
                    peak_mm=peak, residual_mm=rest, range_mm=peak-rest)


def required(fn, left, right):
    """The signed target difference is nonpositive at the lower bracket."""
    if fn(left) >= 0:
        return left
    if fn(right) < 0:
        return None
    return brentq(fn, left, right)


def response():
    # This is the separate 50 mm quasistatic mirror laminate. Do not inherit the short strip's transfer.
    L, section, field, kappa, perm = .05, 1.e-4, 20.e6, 120., 3*EPS0
    tendon = LOADED * TARGET * G
    u = .5*perm*field**2
    strain = TARGET / (G * L)
    proxy = Rods().slope()
    needed = (tendon/section + (1.e6 + u*kappa)*strain) / field
    # Fixed free charge adds s²/epsilon in the ideal reversible short-/open-circuit comparison.
    # Leakage through a parallel resistor replaces that increment by complex stiffness.
    values = []
    for slope in (proxy, needed):
        for stray, tau_ms in ((0., .5), (0., 5.), (0., 50.), (1., 5.)):
            ratio = 2*pi*10*tau_ms/1000 * (1+stray)
            gain = slope**2 / (perm*(1+stray))
            values.append(dict(s_mC_m2=slope*1000, stray_ratio=stray, bare_RC_ms=tau_ms,
                               clamped_charge_kPa=gain/1e3, storage_kPa=gain*ratio**2/(1+ratio**2)/1e3,
                               loss_kPa=gain*ratio/(1+ratio**2)/1e3))
    hand = LOADED * TARGET
    benchmark = []
    for ratio in (1., G):
        for eta in (.70, .65):
            force = hand * ratio
            extension = TARGET / ratio + force/SERIES
            benchmark.append(dict(travel_ratio=ratio, eta=eta, force_N=force/eta, travel_mm=extension*1e3,
                                  multiplier_min=force/(eta*1.962), multiplier_max=.00198/extension,
                                  direct_force_margin_N=eta*1.962-force))
    return dict(proxy_mC_m2=proxy*1000, need_mC_m2=needed*1000, field_stiffness_kPa=u*kappa/1e3,
                baseline_at_tip_N=hand, leakage=values, static_silicone=benchmark)


def study():
    aligned = Rods()
    cone = Rods(cone=True)
    compare = [Rods(forward=f).stroke(ms, released) for f in (1., .99, .95)
               for ms in (0., 5.) for released in (False, True)]
    thresholds = []
    for released in (False, True):
        for lag in (0., 2., 4., 5.):
            def margin(rods):
                return rods.stroke(lag, released)["range_mm"] - 1.e3*TARGET
            thresholds.append(dict(released=released, lag_ms=lag,
                                   forward_min=required(lambda f: margin(Rods(forward=f)), .5, 1.),
                                   aligned_D_min=required(lambda d: margin(Rods(dipole_D=d)), 10., 180.)))

    def lag_limit(release):
        return brentq(lambda ms: 1000*TARGET-aligned.stroke(ms, release)["range_mm"], 0., 20.)

    return dict(length_mm=LENGTH*1000, area_mm2=AREA*1e6, loaded_N_m=LOADED, free_N_m=PASSIVE,
                spans_nm=[dict(field_MVm=f, fixed=aligned.span(f, 5.), cone=cone.span(f, 5.),
                               balanced=Rods(forward=.5).span(f, 5.)) for f in (-10., 0., 10., 20.)],
                thresholds=thresholds, cases=compare, cone_return=cone.stroke(0., True),
                limits_ms=dict(retained=lag_limit(False), released=lag_limit(True)),
                score=dict(f95_zero_released_misses=Rods(forward=.95).stroke(0., True)["range_mm"] < 1.5,
                           f99_five_retained_misses=Rods(forward=.99).stroke(5., False)["range_mm"] < 1.5),
                mirror=response())
