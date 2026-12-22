"""Binary symmetric regular solutions. Equilibrium only, referenced to separate pure crystals."""
from dataclasses import dataclass
from math import asinh, exp, fsum, isfinite, log, log1p, sqrt, tanh
from pathlib import Path
import runpy

common = runpy.run_path(str(Path(__file__).with_name("melt_window.py")))
R, check = common["R"], common["require"]


def root(fn, a, b):
    from scipy.optimize import brentq

    return brentq(fn, min(a, b), max(a, b), xtol=1e-12)


@dataclass(frozen=True)
class Phase:
    """Molar G = x gA + (1-x) gB + RT sum(x ln x) + omega x(1-x)."""
    rt: float
    omega: float
    ga: float = 0.
    gb: float = 0.

    def support(self, slope):
        """Intercept and touching compositions of the lowest supporting line of this slope."""
        tilt = slope - (self.ga - self.gb)
        chi = self.omega / self.rt
        # By symmetry the global minimum favors A iff tilt is positive. Solve
        # on the convex outer branch in absolute log odds, beyond the spinodal.
        bias = abs(tilt) / self.rt
        if not chi or (chi <= 2 and not bias):
            odds = bias
        else:
            # acosh(sqrt(chi/2)) rounds to zero one float above the
            # critical point, admitting the unstable central stationary point.
            lo = 2 * asinh(sqrt((chi-2)/2)) if chi > 2 else 0.

            def residual(y):
                z = y/2
                if z < .01 and 1 < chi < 3:
                    # Resolve z - tanh(z) without subtracting near equals.
                    # The omitted O(z^13) term is below 1e-18 of z^3 here.
                    q = z*z
                    tail = 1/3 + q*(-2/15 + q*(17/315 + q*(-62/2835 + q*1382/155925)))
                    return (2-chi)*z + chi*z*q*tail - bias
                return y - chi*tanh(z) - bias

            odds = root(residual, lo, bias + max(chi, 0.) + 1)
        ratio = exp(-odds)
        minor = ratio / (1 + ratio)
        major = 1 - minor
        # For m = minor, the entropy term is log(1-m) - m*odds.
        # Evaluate the objective at the computed contact. Substituting the
        # stationarity equation here amplifies root error, and log(major)
        # loses the entire mixing gain when 1-m rounds to one.
        correction = minor * fsum((bias, -odds, chi, -chi*minor))
        mixing = log1p(-minor) + correction
        intercept = min(self.gb, self.ga - slope) + self.rt * mixing
        if not tilt and chi > 2:
            return intercept, minor, major
        x = major if tilt > 0 else minor
        return intercept, x, x

    def slope_at(self, z):
        # The convex envelope is flat (apart from the linear pure contribution)
        # between the conjugate phases. A homogeneous local tangent there is unstable.
        linear = self.ga - self.gb
        if self.omega > 2*self.rt:
            _, lo, hi = self.support(linear)
            if lo <= z <= hi:
                return linear
        return linear + self.rt * log(z/(1-z)) + self.omega * (1-2*z)


@dataclass(frozen=True)
class Regular:
    solid_J_mol: float
    liquid_J_mol: float

    def __post_init__(self):
        check(all(type(v) in (float, int) and isfinite(v)
                  for v in (self.solid_J_mol, self.liquid_J_mol)),
              "supply finite solid and liquid interactions in J/mol")

    def bind(self, solids, grams):
        return Binary(self, solids, grams)


class Binary:
    def __init__(self, model, solids, grams):
        check(len(solids) == len(grams) == 2 and all(isfinite(v) and v > 0 for v in grams),
              "regular solution needs two positive component masses")
        self.model, self.solids = model, solids
        self.ma, self.mb = (s.g_mol for s in solids)
        a, b = grams[0]/self.ma, grams[1]/self.mb
        self.z = a/(a+b)
        check(1e-7 < self.z < 1-1e-7, "trace species unresolved")
        self.mass = self.z*self.ma + (1-self.z)*self.mb

    def at(self, t):
        return State(self, t)

    def transitions(self, cold, hot):
        """Crossings within this window only. Positive fusion bounds rule out re-entry."""
        check(0 < cold < hot and isfinite(hot), "check regular solution temperature range")
        low, high = self.at(cold), self.at(hot)
        ws, wl = max(self.model.solid_J_mol, 0.), max(-self.model.liquid_J_mol, 0.)
        # Differentiate each supporting-line gap divided by T with respect to
        # 1/T. Tangent projections of x(1-x) are in [0,1], actual values <=1/4.
        check(min(*low.heat, *high.heat) > max(ws + wl/4, wl + ws/4),
              "fusion heat does not guarantee a single melting interval")

        def transition(key):
            a, b = getattr(low, key), getattr(high, key)
            if a * b > 0:
                return None
            t = root(lambda t: getattr(self.at(t), key), cold, hot)
            check(abs(getattr(self.at(t), key)) <= 1e-6, "unresolved melting boundary")
            return t

        onset, finish = transition("onset"), transition("finish")
        if onset is not None and finish is not None and abs(finish-onset) <= 1e-9:
            # A narrow interval can have two tiny free-energy residuals without
            # a common tangent at the feed. Do not turn it into latent heat.
            state = self.at(onset)
            check(state.congruent(), "melting interval too narrow to resolve")
            finish = onset
        check(onset is None or finish is None or onset <= finish, "reversed melting boundaries")
        return dict(solidus_K=onset, liquidus_K=finish)


class State:
    def __init__(self, feed, t):
        check(isfinite(t) and t > 0, "expected positive kelvin")
        self.feed = feed
        rt = R*t
        check(feed.model.liquid_J_mol < 2*rt, "regular model requires a convex liquid")
        logs, self.heat = zip(*(s.fusion(t) for s in feed.solids))
        self.s = Phase(rt, feed.model.solid_J_mol)
        self.l = Phase(rt, feed.model.liquid_J_mol, -rt*logs[0], -rt*logs[1])
        self.ms, self.ml = self.s.slope_at(feed.z), self.l.slope_at(feed.z)
        self.onset, self.finish = self.gap(self.ms), self.gap(self.ml)
        check(isfinite(self.onset) and isfinite(self.finish) and self.onset <= self.finish + 1e-7,
              "unresolved phase stability")

    def gap(self, slope):
        return self.l.support(slope)[0] - self.s.support(slope)[0]

    def congruent(self):
        return abs(self.ms-self.ml) < 1e-8 and abs(self.l.support(self.ms)[1]-self.feed.z) < 1e-10

    def phases(self, side):
        """Return (liquid?, x, mole share). At an invariant, choose a limit only for chart knots."""
        z = self.feed.z

        def lever(a, b, liquid):
            check(abs(b-a) > 1e-12, "indeterminate tie line")
            share = (z-a)/(b-a)
            check(-1e-8 <= share <= 1+1e-8, "tie line does not span the feed")
            share = max(0., min(1., share))
            return [(False, a, 1-share), (liquid, b, share)]

        tol = 1e-7
        if abs(self.onset) <= tol:
            _, a, b = self.s.support(self.ms)
            liquid = self.l.support(self.ms)[1]
            if abs(self.finish) <= tol or a < z < b:
                check(a < z < b or self.congruent(), "melting interval too narrow to resolve")
                check(side in ("lower", "upper"), "ambiguous coexistence at endpoint")
                if side == "upper":
                    if self.congruent():
                        return [(True, z, 1.)]
                    return lever(a if z < liquid else b, liquid, True)
        if self.onset >= -tol:
            _, a, b = self.s.support(self.ms)
            return lever(a, b, False) if a < z < b else [(False, z, 1.)]
        if self.finish <= tol:
            return [(True, z, 1.)]
        # The two phase-only slopes bracket the common tangent. Between
        # them the two touching compositions lie on opposite sides of z.
        slope = root(self.gap, self.ms, self.ml)
        check(abs(self.gap(slope)) <= 1e-6, "unresolved common tangent")
        _, a, b = self.s.support(slope)
        liquid = self.l.support(slope)[1]
        return lever(a if z < liquid else b, liquid, True)

    def report(self, side=None):
        phases = self.phases(side)
        check(abs(fsum(x*w for _, x, w in phases) - self.feed.z) <= 1e-8,
              "phase composition did not close")
        gibbs, enthalpy, melted = [], [], []
        for liquid, x, w in phases:
            phase = self.l if liquid else self.s
            mixing = phase.omega * x*(1-x)
            entropy = fsum(y*log(y) for y in (x, 1-x) if y)
            gibbs.append(w*(phase.rt*entropy + mixing + x*phase.ga + (1-x)*phase.gb))
            enthalpy.append(w*(mixing + (x*self.heat[0] + (1-x)*self.heat[1] if liquid else 0.)))
            if liquid:
                melted.append(w*(x*self.feed.ma + (1-x)*self.feed.mb))
        h, g, fraction = fsum(enthalpy)/self.feed.mass, fsum(gibbs), fsum(melted)/self.feed.mass
        check(isfinite(h) and isfinite(g) and 0 <= fraction <= 1+1e-8, "unresolved phase amounts")
        return dict(excess_J_g=h, gibbs_J_mol=g, liquid_mass_fraction=min(1., fraction),
                    phases=[dict(kind="liquid" if liquid else "crystal", x=[x, 1-x], mole_share=w)
                            for liquid, x, w in phases if w > 0])
