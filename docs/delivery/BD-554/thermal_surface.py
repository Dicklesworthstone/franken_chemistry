"""Neutral hydrocarbon / alkanol surface contacts. Units Å, e, K, Pa and J/mol."""
from math import exp, fsum, log, pi

from thermal_equilibrium import identifier
from thermal_estimates import DomainError, R, bounded, check, report

FIX = ("Supply a matched neutral hydrocarbon or alkanol cavity volume and area-weighted "
       "screening charge histogram for each liquid. Measure phase compositions and mixing heat.")
# LVPP GMHB1808. Contact energies are in kcal/mol before conversion.
R_AVG = 1.1
AREA = pi*1.15666741903236**2
ALPHA = .3*(pi*R_AVG**2)**1.5/2.395e-4
POL = .90878894303596
HB = 14171.015505398
CUTOFF = .007700441517255
MODEL = ("LVPP GMHB1808 parameters, alcohol donors and acceptors, volume Flory-Huggins. "
         "Conditional on supplied charge surfaces. ")
BASIS = MODEL+"No pressure correction, vapor, crystals or kinetics."


def _bins(profile):
    check(isinstance(profile, dict) and profile.keys() == {"volume_A3", "bins"}
          and bounded(profile["volume_A3"], 1., 2000.) and isinstance(profile["bins"], list)
          and 1 <= len(profile["bins"]) <= 128, "invalid molecular surface", FIX)
    areas = {}
    for row in profile["bins"]:
        check(isinstance(row, list) and len(row) == 3, "expected [site, sigma_e_A2, area_A2]", FIX)
        site, sigma, a = row
        check(site in ("other", "OH-H", "OH-O") and bounded(sigma, -.03, .03)
              and bounded(a, 1e-14, 2000.) and (site, sigma) not in areas, "invalid charge bin", FIX)
        areas[site, sigma] = a
    check(1 <= fsum(areas.values()) <= 2000, "invalid total surface area", FIX)
    return areas


class Surface:
    """Symmetric segment contacts on a shared basis for two or three liquids."""
    def __init__(self, names, profiles):
        try:
            import numpy as np
        except ImportError as exc:
            raise DomainError("missing NumPy for surface contacts", "Install NumPy for this calculation.") from exc
        self.np = np
        check(isinstance(profiles, dict) and 2 <= len(names) <= 3 and all(identifier(k) for k in names)
              and len(set(names)) == len(names) and set(names) == profiles.keys(), "different surface identities", FIX)
        rows = [_bins(profiles[k]) for k in names]
        keys = sorted(set().union(*rows))
        check(len(keys) <= 128, "too many distinct charge bins", FIX)
        self.volume = np.array([profiles[k]["volume_A3"] for k in names], dtype=float)
        self.areas = np.array([[r.get(k, 0.) for k in keys] for r in rows])
        self.size = self.areas.sum(axis=1)
        sigma = np.array([s for _, s in keys])
        accept = np.array([max(0., s-CUTOFF) if k == "OH-O" else 0. for k, s in keys])
        donate = np.array([min(0., s+CUTOFF) if k == "OH-H" else 0. for k, s in keys])
        hb = np.outer(accept, donate)
        misfit = .5*POL*ALPHA*(sigma[:, None]+sigma)**2
        self.misfit = 4184*misfit
        self.energy = 4184*(misfit+HB*(hb+hb.T))
        # Young's inequality bounds W_ij between the means of the two
        # corresponding site floors and ceilings. Both contact marginals
        # equal the area fractions, so the molar bounds are affine in x.
        self.site_floor = -4184*HB*(accept**2+donate**2)
        self.site_ceiling = self.misfit.diagonal()

    def _contacts(self, x, t):
        # The pair probabilities C_ij = p_i p_j Gamma_i Gamma_j exp(-W_ij/RT)
        # must have both marginals p. Solve all compositions together.
        np = self.np
        area = x @ self.areas
        p = area / (x @ self.size)[:, None]
        w = np.exp(-self.energy/(R*t))
        gamma = np.ones_like(p)
        for _ in range(512):
            sums = (p*gamma) @ w
            if np.max(np.abs(gamma*sums-1)) <= 2e-13:
                return np.log(gamma), p*gamma, w
            gamma = np.sqrt(gamma/sums)
        raise DomainError("surface contact balance did not converge", FIX)

    def states(self, x, t):
        """ln gamma and H^E relative to each pure liquid at the same T."""
        np = self.np
        z = np.vstack((np.eye(len(self.size)), x))
        ln, weighted, w = self._contacts(z, t)
        n = len(self.size)
        pure = np.sum(ln[:n]*self.areas, axis=1)
        ratio = self.volume/(x @ self.volume)[:, None]
        activity = np.log(ratio)+1-ratio+(ln[n:] @ self.areas.T-pure)/AREA
        # Differentiate the contact normalization w.r.t. 1/(RT).
        # Symmetry gives 2 sum p_i d ln Gamma_i = sum C_ij W_ij d(1/RT).
        # Subtract the same pure-liquid references as in ln gamma.
        h = (z @ self.size)/(2*AREA)*np.sum((weighted @ (w*self.energy))*weighted, axis=1)
        return activity, h[n:]-x @ h[:n]

    def tangent(self, feed, steps):
        """Minimum sampled binary tangent distance in RT units, excluding the feed."""
        np = self.np
        y = np.arange(1, steps)/steps
        y = np.unique(np.append(y[abs(y-feed) > 1e-5], [feed-.001, feed+.001]))
        y = y[(y > 0) & (y < 1)]
        a = np.append(y, feed)
        z = np.column_stack((a, 1-a))
        # All pure reference terms cancel in a tangent distance.
        ratio = self.volume/(z @ self.volume)[:, None]
        base = np.log(z*ratio)+1-ratio

        def minimum(t):
            ln, _, _ = self._contacts(z, t)
            mu = base+ln @ self.areas.T/AREA
            gap = np.sum(z[:-1]*(mu[:-1]-mu[-1]), axis=1)
            i = int(np.argmin(gap))
            return float(gap[i]), float(y[i])

        return minimum


def _conditions(pressure_Pa, t):
    check(bounded(pressure_Pa, 1, 1e7) and bounded(t, 150., 600.), "invalid surface bath", FIX)


def surface_liquid(mole_fractions, pressure_Pa, T_K, profiles):
    """Homogeneous branch at the supplied composition. Phase selection is separate."""
    _conditions(pressure_Pa, T_K)
    check(isinstance(mole_fractions, dict) and all(bounded(v, 1e-9, 1) for v in mole_fractions.values())
          and abs(fsum(mole_fractions.values())-1) <= 1e-12, "invalid liquid fractions", FIX)
    names = sorted(mole_fractions)
    model = Surface(names, profiles)
    x = model.np.array([[mole_fractions[k] for k in names]])
    ln, h = model.states(x, T_K)
    return report(mole_fractions=mole_fractions, pressure_Pa=pressure_Pa, T_K=T_K,
                  ln_gamma=dict(zip(names, ln[0].tolist(), strict=True)),
                  excess_G_J_mol=float(R*T_K*(x[0] @ ln[0])), excess_H_J_mol=float(h[0]),
                  basis="Homogeneous liquid, phase stability untested. "+BASIS)


def _surface_grid(m, grid, t):
    from thermal_activity import _lower_chain

    np = m.np
    x = np.array(grid)
    z = np.column_stack((x, 1-x))
    ln, h = m.states(z, t)
    # Pure end points contribute zero mixing entropy by continuity.
    g = R*t*np.sum(z*(np.log(np.where(z > 0, z, 1))+ln), axis=1)
    energies = dict(zip(grid, g.tolist(), strict=True))
    heat = dict(zip(grid, h.tolist(), strict=True))
    return energies, heat, _lower_chain(energies.items())


def surface_split(pair, x_first, pressure_Pa, T_K, profiles):
    """Construct a feasible counterexample to a homogeneous binary liquid."""
    _conditions(pressure_Pa, T_K)
    check(isinstance(pair, list) and len(pair) == 2 and bounded(x_first, 1e-6, 1-1e-6),
          "invalid split request", FIX)
    m = Surface(pair, profiles)
    grid = sorted({i/512 for i in range(513)} | {x_first})
    energies, heat, hull = _surface_grid(m, grid, T_K)
    witness = None
    for (a, ga), (b, gb) in zip(hull, hull[1:]):
        if a < x_first < b:
            right = (x_first-a)/(b-a)
            left = 1-right
            dg = left*ga+right*gb-energies[x_first]
            dh = left*heat[a]+right*heat[b]-heat[x_first]
            if dg < -1e-5:
                witness = dict(x_first=[a, b], mole_shares=[left, right], delta_G_J_mol=dg, delta_H_J_mol=dh,
                               delta_S_J_mol_K=(dh-dg)/T_K)
            break
    return report(pair=pair, x_first=x_first, pressure_Pa=pressure_Pa, T_K=T_K,
                  status="lower_energy_split" if witness else "unresolved", witness=witness,
                  basis="Split minus homogeneous per mole of feed. Feasible grid alternatives only, "
                        "no equilibrium or stability guarantee. "+BASIS)


def _surface_phases(model, feed, t, steps):
    """A hull proposes contacts. Only a common supporting line can supply activities."""
    np = model.np
    grid = sorted({i/steps for i in range(steps+1)} | {feed} |
                  {v for k in range(2, 11) for v in (10.**-k, 1-10.**-k, feed-10.**-k, feed+10.**-k)
                   if 1e-12 <= v <= 1-1e-12})
    energies, heats, hull = _surface_grid(model, grid, t)
    fix = "Measure coexisting liquid fractions and check the vapor above each layer."

    def state(xs):
        z = np.array([[x, 1-x] for x in xs])
        ln, h = model.states(z, t)
        return np.log(z)+ln, h

    def supported(mu):
        return min(g/(R*t)-x*mu[0]-(1-x)*mu[1] for x, g in energies.items()) >= -1e-10

    mu = state([feed])[0][0]
    if supported(mu):
        return [(feed, 1.)], mu.tolist(), heats[feed]

    try:
        from scipy.optimize import least_squares
        from scipy.special import expit, logit
    except ImportError as exc:
        raise DomainError("missing SciPy for liquid phase selection", "Install SciPy for this calculation.") from exc

    def difference(q):
        left, right = state(expit(q))[0]
        return left-right

    indices = {x: i for i, x in enumerate(grid)}
    for (a, _), (b, _) in zip(hull, hull[1:]):
        if not (0 < a <= feed <= b < 1) or indices[b] == indices[a]+1:
            continue
        # Solve in log odds to keep dilute endpoints resolvable. Separating
        # the roots avoids accepting a trivial single-point solution.
        mid = logit((a+b)/2)
        result = least_squares(difference, logit([a, b]), bounds=([-32., mid], [mid, 32.]),
                               xtol=1e-13, ftol=1e-13, gtol=1e-13, max_nfev=50)
        l, h = expit(result.x).tolist()
        if not (result.success and l < feed < h and h-l > 1e-7):
            continue
        (left, right), heat = state([l, h])
        if np.max(np.abs(left-right)) > 1e-9 or not supported(left) or not supported(right):
            continue
        w = (h-feed)/(h-l)
        check(0 < w < 1 and abs(w*l+(1-w)*h-feed) <= 1e-12, "unresolved liquid shares", fix)
        return [(l, w), (h, 1-w)], left.tolist(), float(w*heat[0]+(1-w)*heat[1])
    raise DomainError("unresolved liquid surface contacts", fix)


def surface_equilibrium(pair, x_first, pressure_Pa, T_K, profiles, *, pure_pressure_Pa=None):
    """Interpret x as overall inventory, before any vapor is withdrawn."""
    _conditions(pressure_Pa, T_K)
    check(isinstance(pair, list) and len(pair) == 2 and bounded(x_first, 1e-6, 1-1e-6),
          "expected binary liquid feed", FIX)
    m = Surface(pair, profiles)
    if pure_pressure_Pa is not None:
        check(isinstance(pure_pressure_Pa, dict) and pure_pressure_Pa.keys() == set(pair)
              and all(bounded(p, 1e-9, 1e10) for p in pure_pressure_Pa.values()),
              "invalid pure pressures", "Supply both pure vapor pressures at the liquid temperature in Pa.")
    prior, old_mu, old_h = _surface_phases(m, x_first, T_K, 256)
    phases, mu, h = _surface_phases(m, x_first, T_K, 512)
    check(len(prior) == len(phases) and abs(old_h-h) < 1e-4
          and max(abs(a-b) for a, b in zip(old_mu, mu, strict=True)) < 1e-8
          and all(abs(a-b) < 1e-6 and abs(v-w) < 1e-6
                  for (a, v), (b, w) in zip(prior, phases, strict=True)),
          "grid-sensitive surface equilibrium", FIX)
    vapor = {}
    if pure_pressure_Pa is not None:
        partial = {k: pure_pressure_Pa[k]*exp(v) for k, v in zip(pair, mu, strict=True)}
        total = fsum(partial.values())
        check(all(p > 0 for p in partial.values()), "unresolved vapor pressure", FIX)
        vapor = dict(partial_pressure_Pa=partial, condensable_pressure_Pa=total, y_first=partial[pair[0]]/total)
    return report(pair=pair, x_first=x_first, pressure_Pa=pressure_Pa, T_K=T_K,
                  liquids=[dict(x_first=x, mole_share=w) for x, w in phases],
                  ln_activity=dict(zip(pair, mu, strict=True)), excess_H_J_mol=h, **vapor,
                  basis=MODEL+"Overall liquid feed, at most two liquid phases. Numerical tangent on two "
                        "grids. Narrow gaps may be missed. Optional ideal vapor gives bubble pressure, "
                        "ignoring liquid pressure dependence. No vapor inventory, crystals or kinetics.")


def _entropy_slack(points, t):
    """Least common ± change to interior mixing entropies for sampled convexity.

    Each lower G limit must lie below every chord between upper limits.
    Sufficiency follows by taking the lower convex hull of the upper limits.
    Widening S by e shifts each interior G limit out by T*e, leaving both
    pure reference energies fixed. The tightest chord determines e.
    """
    from itertools import combinations

    need, witness = 0., None
    blocked = set()
    for (a, _, ga), (x, gx, _), (b, _, gb) in combinations(points, 3):
        left, right = (b-x)/(b-a), (x-a)/(b-a)
        gap = gx-left*ga-right*gb
        if gap <= 1e-7:
            continue
        blocked.add(x)
        slack = gap/(t*(1+left*(a > 0)+right*(b < 1)))
        if slack > need:
            need = slack
            witness = dict(x_first=[a, x, b], chord_shares=[left, right], gap_J_mol=gap)
    return dict(status="incompatible" if witness else "unresolved", blocked_feeds=len(blocked),
                minimum_entropy_radius_J_mol_K=need, witness=witness)


def _heat_bands(pair, pressure_Pa, T_K, calorimetry):
    _conditions(pressure_Pa, T_K)
    check(isinstance(pair, list) and len(pair) == 2 and all(map(identifier, pair)) and pair[0] != pair[1]
          and isinstance(calorimetry, list)
          and 1 <= len(calorimetry) <= 128, "invalid entropy comparison", FIX)
    readings = {}
    for row in calorimetry:
        check(isinstance(row, dict) and row.keys() == {"x_first", "excess_H_J_mol"},
              "expected mole fraction and heat interval", FIX)
        x, band = row["x_first"], row["excess_H_J_mol"]
        check(bounded(x, 1e-6, 1-1e-6) and x not in readings and isinstance(band, list) and len(band) == 2
              and all(bounded(h, -1e7, 1e7) for h in band) and band[0] <= band[1],
              "invalid heat interval or duplicate fraction", FIX)
        readings[x] = band
    return dict(sorted(readings.items()))


def _check_entropy(pair, pressure_Pa, T_K, readings, ts, basis):
    points = [(0., 0., 0.)]
    for (x, (low, high)), shift in zip(readings.items(), ts, strict=True):
        check(bounded(shift, -1e10, 1e10), "unresolved mixing entropy", FIX)
        points.append((x, low-shift, high-shift))
    points.append((1., 0., 0.))
    return report(pair=pair, pressure_Pa=pressure_Pa, T_K=T_K, **_entropy_slack(points, T_K),
                  basis="Post-measurement diagnostic. Retain modeled mixing entropy and vary integral "
                        "heat within each interval. Exact compositions, pure anchors and one bath. "
                        "The radius allows independent entropy shifts on this grid only. No validation. "+basis)


def surface_entropy(pair, pressure_Pa, T_K, profiles, calorimetry):
    """Can homogeneous equilibrium at all feeds coexist with this model's entropy?"""
    readings = _heat_bands(pair, pressure_Pa, T_K, calorimetry)
    model = Surface(pair, profiles)
    np = model.np
    xs = list(readings)
    z = np.array([[x, 1-x] for x in xs])
    ln, h = model.states(z, T_K)
    ts = h-R*T_K*np.sum(z*(np.log(z)+ln), axis=1)
    return _check_entropy(pair, pressure_Pa, T_K, readings, ts.tolist(), BASIS)


def liquid_entropy(pair, pressure_Pa, T_K, calorimetry, *, counts=None, parameters=None):
    """Apply the same stability test to ideal or UNIFAC mixing entropy."""
    from thermal_activity import _solute_models

    readings = _heat_bands(pair, pressure_Pa, T_K, calorimetry)
    check((counts is None) == (parameters is None), "incomplete entropy model", FIX)
    energy = None
    basis = "Ideal mixing entropy."
    if counts is not None:
        _, bulk = _solute_models(pair, counts, parameters)
        energy = bulk.at(T_K)
        basis = "Dortmund UNIFAC entropy." if bulk.modified else "Original UNIFAC form for entropy."
    ts = []
    for x in readings:
        z = [x, 1-x]
        g, h = energy(z)[:2] if energy else (0., 0.)
        ts.append(h-g-R*T_K*fsum(v*log(v) for v in z))
    return _check_entropy(pair, pressure_Pa, T_K, readings, ts, basis)


def surface_cloud(pair, x_first, pressure_Pa, bracket_K, profiles):
    """Numerical binary cooling onset. Mesh agreement is not an enclosure."""
    check(isinstance(pair, list) and len(pair) == 2 and bounded(x_first, .001, .999)
          and isinstance(bracket_K, list) and len(bracket_K) == 2, "invalid surface cloud request", FIX)
    low, high = bracket_K
    for t in bracket_K:
        _conditions(pressure_Pa, t)
    check(low < high, "reversed surface temperature interval", FIX)
    model = Surface(pair, profiles)
    fix = "Measure coexisting liquids over a bracket isolating one cooling onset at this pressure."

    def crossing(steps):
        distance = model.tangent(x_first, steps)
        grid = [low+(high-low)*i/8 for i in range(9)]
        split = [distance(t)[0] < -1e-11 for t in grid]
        check(split[0] and not split[-1] and split == sorted(split, reverse=True),
              "no single cooling onset resolved on the temperature grid", fix)
        i = split.index(False)
        a, b = grid[i-1], grid[i]
        for _ in range(18):
            m = (a+b)/2
            if distance(m)[0] < -1e-11:
                a = m
            else:
                b = m
        return (a+b)/2

    fine = crossing(256)
    change = abs(fine-crossing(128))
    check(change < .05, "cloud temperature sensitive to composition grid", fix)
    return report(pair=pair, x_first=x_first, pressure_Pa=pressure_Pa, cloud_K=fine, grid_change_K=change,
                  basis="Sampled liquid tangent, one cooling transition assumed. Narrow gaps may be missed. "+BASIS)
