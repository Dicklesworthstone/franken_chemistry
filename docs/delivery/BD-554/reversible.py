"""Off-graph reversible network in a conducting film. All outputs are estimates."""
import argparse
import json
import os
import runpy
from copy import deepcopy
from html import escape
from math import ceil, comb, isclose, sqrt
from pathlib import Path

if __name__ == "__main__":
    # Each process handles one small dense column at a time. Avoid a second
    # layer of parallelism in BLAS, including when launched outside the suite.
    for key in ("OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "VECLIB_MAXIMUM_THREADS",
                "BLIS_NUM_THREADS", "NUMEXPR_NUM_THREADS", "OMP_NUM_THREADS"):
        os.environ[key] = "1"

import numpy as np
from scipy.integrate import BDF, solve_ivp
from scipy.linalg.lapack import dgetrs
from scipy.optimize import brentq

HERE = Path(__file__).parent
slab = runpy.run_path(str(HERE / "slab.py"))
balance = runpy.run_path(str(HERE / "coexist.py"))
feed = slab["common"]
check, real, positive = slab["check"], slab["real"], slab["positive"]


class _FilmBDF(BDF):
    """BDF with a defined initial difference and a single-vector dense solve."""

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        # SciPy 1.18.1 starts at order 1 with only D[0:2] defined. Its first
        # accepted step computes D[3] = d - D[2] before assigning D[2] = d.
        # D[3] is overwritten before order selection, but stale signaling NaNs
        # can already have raised invalid. Keep the state and derivative intact.
        check(getattr(self, "order", None) == 1 and hasattr(self, "D"),
              "check the initial difference layout of this SciPy BDF version")
        self.D[2].fill(0.)
        # The film Jacobian is dense and real. Reuse BDF's own pivoted factors and
        # the same LAPACK operation as lu_solve without redispatching over batches
        # on every Newton correction. Other Jacobian types keep SciPy's solver.
        if isinstance(self.J, np.ndarray) and self.J.dtype == np.float64:
            self.solve_lu = self._solve_real

    @staticmethod
    def _solve_real(factors, rhs):
        lu, piv = factors
        check(rhs.ndim == 1 and rhs.size == lu.shape[0] and np.isfinite(rhs).all(),
              "invalid dense BDF right-hand side")
        result, info = dgetrs(lu, piv, rhs, overwrite_b=True)
        check(info == 0, "invalid dense BDF factorization")
        return result


def fields(obj, names):
    check(isinstance(obj, dict) and obj.keys() == set(names.split()), f"expected fields {names}")


def label(s):
    return isinstance(s, str) and bool(s.strip()) and s.strip() == s


def infinite_paths(pa, pb, fa, fb):
    """Probabilities of reaching the infinite cluster via a site of each family."""
    # Compare in conversion units. Squaring a rounded critical conversion (e.g. sqrt(1/2))
    # can put it one ulp above the threshold and create a spurious positive strand count.
    branches = (fa-1)*(fb-1)
    if sqrt(pa*pb) <= sqrt(1/branches) or pa*pb*branches <= 1:
        return 0., 0.

    def series(x, n):
        # Common diol and tetrol terms, in the same order as the finite sum.
        if n == 1:
            return 1.
        q = 1-x
        if n == 3:
            return sum((1., q, q**2))
        return sum(q**k for k in range(n))

    # Divide by x to remove the trivial zero root. The branches through B
    # use the very same finite sum as the leading factor of the residual.
    pair = pa*pb

    def excess(x):
        via_a = series(x, fa-1)
        via_b = pb*x*via_a
        return pair*via_a*series(via_b, fb-1) - 1

    x = brentq(excess, 0., 1., xtol=1e-15)
    return x, min(1., pb*x*series(x, fa-1))


def cluster_mass(x, y, fa, fb, weight_a):
    return float(weight_a*(1-(1-x)**fa) + (1-weight_a)*(1-(1-y)**fb))


def gel_mass(pa, pb, fa, fb, weight_a):
    return cluster_mass(*infinite_paths(pa, pb, fa, fb), fa, fb, weight_a)


def backbone(c, a, b, fa, fb, weight_a):
    """Gel mass fraction and ideal junction, strand and phantom amounts per kg (§15.2)."""
    if c <= sqrt(a*b/((fa-1)*(fb-1))):
        return 0., 0., 0., 0.
    x, y = infinite_paths(c/a, c/b, fa, fb)
    if not x or not y:
        return 0., 0., 0., 0.
    junctions = strands = phantom = 0.
    for sites, f, path in ((a, fa, x), (b, fb, y)):
        # Each molecule has f sites. At least three infinite paths make a junction.
        for m in range(3, f+1):
            number = sites/f * comb(f, m) * path**m * (1-path)**(f-m)
            junctions += number
            strands += number * (m/2)
            phantom += number * ((m-2)/2)
    return cluster_mass(x, y, fa, fb, weight_a), junctions, strands, phantom


def retention_history(sol, grid, rates, old):
    """Follow each first dissociation without crediting later re-formation.

    Integrate the reverse hazard over the existing dense thermal solution.
    This passive calculation does not perturb the coupled IVP or heat balance.
    """
    n = old.shape[1]
    _, _, lr, er = rates
    # Positive-weight quadrature on every solver/probe interval. Limit dense state storage.
    for start in range(0, len(grid)-1, 512):
        times = grid[start:start+513]
        half = np.diff(times)/2
        mid = times[:-1]+half
        hazard = np.zeros((*old.shape, len(half)))
        # Visit the dense interpolants once per block. Keep every quadrature
        # node, the original addition order and the 512-interval block boundary.
        offset = np.sqrt(.6)*half
        nodes = np.concatenate((mid-offset, mid, mid+offset))
        temperatures = sol.sol(nodes)[:n].reshape(n, 3, -1)
        for temp, weight in zip(temperatures.transpose(1, 0, 2), (5/9, 8/9, 5/9), strict=True):
            check(np.all((temp >= 100) & (temp <= 1500)), "invalid dissociation temperature")
            inv = 1000/(feed["R"]*temp)
            k = np.exp(lr[:, None, None]-er[:, None, None]*inv)
            hazard += weight*k
        cumulative = np.cumsum(hazard*half, axis=-1)
        check(np.isfinite(cumulative).all(), "unresolved dissociation integral")
        remaining = old[:, :, None]*np.exp(-cumulative)
        yield start, remaining
        old = remaining[:, :, -1]


def dry_response(card, study, a_share, temperature, conversion, counts):
    """Instantaneous, frozen-topology shear scales in a single homogeneous dry region."""
    if card is None:
        return None
    reason = None
    if (card["origin"] != "measured" or card["phase"] != "homogeneous_dry"
            or card["precursors"] != study["precursors"]
            or not isclose(card["mass_fraction_A"], float(a_share), rel_tol=1e-12)):
        reason = "unmatched measured composition or phase"
    elif not np.all((card["conversion_A"][0] <= conversion) & (conversion <= card["conversion_A"][1])):
        reason = "conversion outside the declared measurement scope"
    elif card["margin_K"] <= 0 or min(temperature) <= card["tg_K"][1] + card["margin_K"]:
        reason = "temperature does not clear the measured Tg band plus margin"
    if reason:
        return dict(refusal="FCHEM-RUNG-PLATEAU-PREMISE", reason=reason,
                    action="Measure Tg on this dry composition and conversion range. Use a declared "
                    "positive margin above the upper band at every cell.")
    factor = card["dry_kg_m3"]*feed["R"]*temperature
    return dict(affine_Pa_by_cell=(counts[:, 2]*factor).tolist(),
                phantom_Pa_by_cell=(counts[:, 3]*factor).tolist())


def validate_cards(cards, layers):
    check(isinstance(cards, dict) and cards and cards.keys() <= {l["name"] for l in layers},
          "expected dry response cards for named layers")
    for card in cards.values():
        fields(card, "origin phase precursors mass_fraction_A conversion_A tg_K method source "
               "margin_K dry_kg_m3 density_source")
        validate_precursors(card["precursors"])
        check(all(label(card[k]) for k in ("origin", "phase", "method", "source", "density_source"))
              and positive(card["mass_fraction_A"])
              and card["mass_fraction_A"] < 1 and real(card["margin_K"]) and positive(card["dry_kg_m3"]),
              "provide dry density, margin, composition, Tg method and sources")
        lo, hi = slab["numeric_rows"]([card["tg_K"], card["conversion_A"]], 2)
        check(0 < lo[0] <= hi[0] and 0 <= lo[1] <= hi[1] <= 1, "invalid Tg or conversion range")


def validate_precursors(precursors):
    check(isinstance(precursors, list) and len(precursors) == 2,
          "expected an ordered pair of precursor cards")
    ids = []
    for p in precursors:
        fields(p, "id functionality g_per_mol_sites")
        check(label(p["id"]) and type(p["functionality"]) is int and 2 <= p["functionality"] <= 16
              and positive(p["g_per_mol_sites"]), "expected precursor identity, sites and equivalent mass")
        ids.append(p["id"])
    check(len(ids) == len(set(ids)) == 2, "need two distinct precursor identities")
    return ids


def batches(study, record, sample, weighing):
    check(sample is None or weighing is None, "choose joint draws or support witnesses")
    layers = study["layers"]
    check(isinstance(layers, list) and 1 <= len(layers) <= 8, "expected 1 to 8 binary layers")
    ids = validate_precursors(study["precursors"])
    names = []
    for layer in layers:
        fields(layer, "name slots cells resistance_before")
        pair = layer["slots"]
        check(label(layer["name"]) and isinstance(pair, list) and len(pair) == 2 and all(map(label, pair))
              and type(layer["cells"]) is int and layer["cells"] > 0,
              "each layer needs one slot per precursor and a positive cell count")
        names.extend(pair)
    check(len(set(names)) == len(names) and len({l["name"] for l in layers}) == len(layers)
          and sum(l["cells"] for l in layers) <= 48, "duplicate layer, slot or more than 48 cells")
    if record is None:
        grams = study["illustrative_g"]
        check(sample is None and weighing is None and isinstance(grams, dict) and grams.keys() == set(names)
              and all(map(positive, grams.values())), "need all illustrative masses or a bound recipe")
        return dict(basis="illustrative"), grams, {}
    amounts, groups, slots = feed["mass_feed"](record)
    check(set(amounts) == set(names) and {frozenset(g) for g in groups}
          == {frozenset(l["slots"]) for l in layers}, "layer slots must match intact recipe premixes")
    check(all(slots[k]["ingredient"]["id"] == ids[i % 2] for i, k in enumerate(names)),
          "precursor identity or slot order mismatch")
    source = dict(basis="command", formulation_id=record["formulation_id"],
                  recipe_blake3=record["input"]["document_blake3"])
    draws = {}
    if sample is not None:
        values = balance["samples"](sample, record, amounts)
        draws = {k: dict(zip(amounts, v, strict=True)) for k, v in values.items()}
        source.update(sample_source=sample["source"], origin=sample["origin"],
                      weighing_record_blake3=sample["weighing_record_blake3"])
    if weighing is not None:
        support = feed["bind"](record, weighing, amounts)
        digest = weighing["weighing_record_blake3"]
        check("balance_point" not in weighing and "normalization" in weighing
              and weighing["origin"] in ("batch_record", "illustrative")
              and label(weighing["source"]) and label(weighing["calibration"]["source"])
              and feed["digest"](digest),
              "expected a sourced balance support with normalization and no selected point")
        source.update(origin=weighing["origin"], weighing_record_blake3=digest,
                      weighing_source=weighing["source"], ratio_witnesses={})
        for layer in layers:
            points = feed["ratio_witnesses"](amounts, support, *layer["slots"])
            for side, witness in zip(("min", "max"), points, strict=True):
                key = layer["name"] + "_" + side
                draws[key] = witness.pop("mass_g")
                source["ratio_witnesses"][key] = witness
    return source, {k: float(v) for k, v in amounts.items()}, draws


def column(study, grams, pooled):
    area = study["area_m2"]
    prop = study["material"]
    fields(prop, "rho_kg_m3 k_W_mK cp_J_kgK initial_K")
    check(positive(area) and positive(prop["rho_kg_m3"]), "expected positive area and density")
    layers = study["layers"]
    masses = np.array([[grams[k] for k in layer["slots"]] for layer in layers], dtype=float)
    totals = masses.sum(axis=1)
    # The control redistributes only chemical inventory. Geometry and thermal interfaces stay fixed.
    fractions = masses / totals[:, None]
    if pooled:
        fractions[:] = masses.sum(axis=0) / totals.sum()
    specs = [dict(**prop, name=l["name"], cells=l["cells"], resistance_before=l["resistance_before"],
                  thickness_m=g / (1000*area*prop["rho_kg_m3"])) for g, l in zip(totals, layers)]
    col = slab["Column"](specs, study["rear_resistance"])
    w = np.repeat(fractions.T, [p.n for p in col.layers], axis=1)
    eq = np.array([p["g_per_mol_sites"] for p in study["precursors"]], dtype=float)
    sites = 1000*w/eq[:, None]
    check(np.allclose((w @ col.mass)*area, masses.sum(axis=0), rtol=1e-12, atol=0)
          and np.min(sites) >= 1e-5 and np.max(sites) <= 100, "unresolved site inventory or mass balance")
    return col, sites, w[0]


def equilibrium_extent(a, b, rates, temperature):
    """Total adduct at the supplied temperature, independent of preparation history."""
    lf, ef, lr, er = rates
    inv = 1000/(feed["R"]*temperature)
    association = np.exp((lf-lr)[:, None] + (er-ef)[:, None]*inv).sum(axis=0)
    # Smaller root of z = K (a-z)(b-z). Keep the discriminant nonnegative
    # near saturation and avoid squaring 1/K when association is weak.
    d = 1/association
    discriminant = np.hypot(a-b, np.sqrt(d)*np.sqrt(2*(a+b)+d))
    return 2*a*b/(a+b+d+discriminant)


def _film_jacobian(col, forward_slope, kr, thermal_slope=None, dh=None):
    """Local site coupling, face conduction and the integrated boundary flux.

    forward_slope is d(forward_i)/d(total adduct) in each cell. During
    isothermal preparation only the adduct block evolves.
    """
    channels, n = kr.shape
    offset = 0 if thermal_slope is None else n
    size = channels*n + (n+1 if offset else 0)
    jac = np.zeros((size, size))
    sites = np.arange(offset, offset+channels*n).reshape(kr.shape)
    jac[sites[:, None, :], sites[None, :, :]] = forward_slope[:, None, :]
    jac[sites, sites] -= kr
    if not offset:
        return jac

    cells = np.arange(n)
    jac[sites, cells] = thermal_slope
    # Scale the divergence of the face fluxes by each cell's heat capacity.
    capacity = col.mass*col.cp
    jac[cells, cells] = -col.diag/capacity
    jac[cells[1:], cells[:-1]] = col.g[1:-1]/capacity[1:]
    jac[cells[:-1], cells[1:]] = col.g[1:-1]/capacity[:-1]
    # Reaction heat uses exactly the same derivatives as the mass equations.
    jac[:n] -= np.einsum("i,ijk->jk", dh, jac[n:-1].reshape(channels, n, size))/col.cp[:, None]
    jac[-1, 0] -= col.g[0]
    jac[-1, n-1] -= col.g[-1]  # same column for a one-cell film
    return jac


def solve(study, grams, pooled, rates, schedule, *, cell_criteria=None, preparations=None, _ramp=None):
    col, (a, b), weight = column(study, grams, pooled)
    n = col.n
    fa, fb = [p["functionality"] for p in study["precursors"]]
    # One column per rate parameter broadcasts over all the film cells.
    log_f, ef, log_r, er = rates[:, :, None]
    dh = rates[1]-rates[3]  # Ef-Er in kJ/mol for a reversible channel with constant prefactors
    calls = 0

    def kinetics(t, z, *, jacobian=False, isothermal=False):
        nonlocal calls
        calls += 1
        check(calls <= 50000, "unresolved stiffness after 50000 kinetic evaluations")
        check(((t >= 100) & (t <= 1500)).all(), "temperature outside 100 to 1500 K")
        bound = z.sum(axis=0)
        inv = 1000 / (feed["R"] * t)
        kf = np.exp(log_f-ef*inv)
        kr = np.exp(log_r-er*inv)
        forward = kf*((a-bound)*(b-bound))
        reverse = kr*z
        if not jacobian:
            return forward-reverse
        slope = -kf*((a-bound)+(b-bound))
        if isothermal:
            return _film_jacobian(col, slope, kr)
        thermal = (ef*forward-er*reverse)*(inv/t)
        return _film_jacobian(col, slope, kr, thermal, dh)

    def feasible(z):
        check(np.min(z) >= -1e-10 and np.all(z.sum(axis=0) <= np.minimum(a, b)[:, None] + 1e-10),
              "reaction outside available site inventory")

    # Preparation is isothermal, starting from separate unreacted feeds.
    base = np.zeros((len(dh), n))
    age = study["age_s"]
    # Before the plate program starts, the isothermal IVP depends only on
    # the rates, age, initial temperatures and site inventories. Keep the
    # two layouts separate and charge the same work to every candidate.
    key = None
    if age and preparations is not None:
        key = (pooled, age, rates.tobytes(), col.t.tobytes(), a.tobytes(), b.tobytes())
    if key is not None and key in preparations:
        base, calls = preparations[key]
    elif age:
        cold = solve_ivp(lambda s, y: kinetics(col.t, y.reshape(base.shape)).ravel(),
                         (0., age), base.ravel(), method=_FilmBDF, rtol=1e-10, atol=1e-13,
                         jac=lambda s, y: kinetics(col.t, y.reshape(base.shape), jacobian=True, isothermal=True))
        check(cold.success, f"unresolved isothermal preparation: {cold.message}")
        feasible(cold.y.reshape(len(dh), n, -1))
        base = cold.y[:, -1].reshape(base.shape)
        if key is not None:
            # Retain only the endpoint, never the solver's entire trajectory.
            preparations[key] = (base.copy(), calls)
    state = np.r_[col.t, base.ravel(), 0.]
    times, front, rear = schedule
    last_time = None
    boundary = None

    def derivative(s, y):
        nonlocal last_time, boundary
        t = y[:n]
        # Newton iterates at one time share the prescribed plate temperatures.
        # Fluxes, cell temperatures and rates still change at every iteration.
        if s != last_time:
            boundary = np.interp(s, times, front), np.interp(s, times, rear)
            last_time = s
        flow = col.flux(t, *boundary)
        dz = kinetics(t, y[n:-1].reshape(base.shape))
        # (kJ/mol)(mol/kg) = J/g. Negative dh releases heat on association.
        dt = (-(flow[1:]-flow[:-1])/col.mass - dh @ dz)/col.cp
        return np.concatenate((dt, dz.ravel(), [flow[0]-flow[-1]]))

    def jacobian(s, y):
        return kinetics(y[:n], y[n:-1].reshape(base.shape), jacobian=True)

    failures = study["ineffective"]
    threshold = np.sqrt(a*b/((fa-1)*(fb-1)))
    # The smaller stoichiometric inventory caps the extent. Even a tiny integrator
    # overshoot must never create an infinite network in a purely linear system.
    limit = np.minimum(a, b)
    attainable = (fa-1)*(fb-1)*limit/np.maximum(a, b)
    events = [[[] for _ in range(n)] for _ in failures]
    losses = [[None]*n for _ in failures]
    knots = []
    reference = study.get("track_from_knot", 0)
    old = at_reference = None
    residual = 0.
    min_index = np.full(n, np.inf)
    max_index = np.zeros(n)

    def above_threshold(index, loss):
        return (index*(1-loss) > 1) & (attainable[:, None]*(1-loss)**2 > 1)

    def margin(s, sol, grid, index, j, k, loss):
        # Use the same accepted endpoints and physical bounds as the probe
        # classification, including at a shared knot between plate segments.
        if s == grid[k] or s == grid[k+1]:
            value = index[j, k if s == grid[k] else k+1]
        else:
            extent = sol.sol(s)[n+j:-1:n].sum()
            value = np.clip(extent, 0., limit[j])/threshold[j]
        return value*(1-loss) - 1

    # Every interval starts a new integrator. At the start of a variable hold the
    # preceding evolution is identical for this grid, batch and layout. Restore
    # the observations and work already charged, never a live solver or its dense
    # trajectories. Each alternative must be free to mutate its own history.
    start_at = 0
    if _ramp is not None:
        shared_intervals, saved, key = _ramp
        if key in saved:
            start_at = shared_intervals
            (state, calls, residual, min_index, max_index, events, losses, knots,
             old, at_reference) = deepcopy(saved[key])

    for lo, hi in zip(times[start_at:-1], times[start_at+1:]):
        step = study["probe_s"]
        sol = solve_ivp(derivative, (lo, hi), state, method=_FilmBDF, rtol=1e-9, atol=1e-12,
                        dense_output=True, max_step=step, jac=jacobian)
        check(sol.success, f"heat and reaction integration failed at {sol.t[-1]} s: {sol.message}")
        grid = np.union1d(sol.t, np.linspace(lo, hi, ceil((hi-lo)/step)+1))
        y = sol.sol(grid)
        # Share exactly one accepted state across adjacent pieces, including a root at a knot.
        y[:, 0], y[:, -1] = state, sol.y[:, -1]
        t = y[:n]
        z = y[n:-1].reshape(len(dh), n, -1)
        feasible(z)
        check(np.isfinite(y).all() and np.min(t) >= 100 and np.max(t) <= 1500,
              "invalid coupled state")
        energy = (col.mass*col.cp) @ (t-col.initial[:, None]) + col.mass @ np.einsum(
            "i,ijk->jk", dh, z-base[:, :, None])
        residual = max(residual, float(np.max(np.abs(energy-y[-1]))))
        check(residual <= .01, "energy imbalance above 0.01 J/m2")
        index = np.clip(z.sum(axis=0), 0., limit[:, None])/threshold[:, None]
        min_index = np.minimum(min_index, index.min(axis=1))
        max_index = np.maximum(max_index, index.max(axis=1))
        for row, loss in zip(events, failures):
            above = above_threshold(index, loss)
            for j, k in zip(*np.nonzero(above[:, :-1] != above[:, 1:])):
                root = brentq(margin, grid[k], grid[k+1], args=(sol, grid, index, j, k, loss))
                local = t[j, k] if root == grid[k] else t[j, k+1] if root == grid[k+1] else sol.sol(root)[j]
                row[j].append(dict(time_s=root, change="gain" if above[j, k+1] else "loss",
                                   local_K=float(local)))
                check(len(row[j]) <= 128, "too many local crossings")
        for k in ([0, -1] if not knots else [-1]):
            eq = equilibrium_extent(a, b, rates, t[:, k])
            if len(knots) == reference:
                old = np.maximum(z[:, :, k], 0.)
                at_reference = index[:, [k]]
            elif old is not None:
                for start, remaining in retention_history(sol, grid, rates, old):
                    stop = start + remaining.shape[-1]
                    check(np.all(remaining <= z[:, :, start+1:stop+1] + 1e-8),
                          "surviving inventory exceeds total. Reduce probe_s to resolve dissociation")
                    amounts = np.column_stack((old.sum(axis=0), remaining.sum(axis=0)))
                    retained = np.minimum(amounts, limit[:, None])/threshold[:, None]
                    for row, loss in zip(losses, failures):
                        above = above_threshold(retained, loss)
                        for cell, j in zip(*np.nonzero(above[:, :-1] & ~above[:, 1:])):
                            row[cell] = grid[start+j:start+j+2].tolist()
                    old = remaining[:, :, -1]
            knots.append(dict(time_s=float(grid[k]), temperature_K=t[:, k].tolist(),
                              extent_mol_kg=z[:, :, k].tolist(), net_in_J_m2=float(y[-1, k]),
                              surviving_mol_kg=None if old is None else old.tolist(),
                              equilibrium_total_mol_kg=eq.tolist()))
        state = sol.y[:, -1]
        if _ramp is not None and len(knots) == shared_intervals+1:
            saved[key] = deepcopy((state, calls, residual, min_index, max_index,
                                   events, losses, knots, old, at_reference))

    initial_index = np.clip(base.sum(axis=0), 0., limit)/threshold
    cases = []
    for row, lost, loss in zip(events, losses, failures):
        regions = {}
        active = above_threshold(initial_index[:, None], loss)[:, 0]
        at_start = above_threshold(at_reference, loss)[:, 0]
        for layer, sl in zip(col.layers, col.slices):
            card = study.get("dry_response", {}).get(layer.name)
            current, original, response = layer_history(
                knots, sl, a[sl], b[sl], weight[sl], col.mass[sl], loss, study, card,
                skin_cells=cell_criteria is not None and layer.name == cell_criteria["skin"],
                body_cells=cell_criteria is not None and layer.name == cell_criteria["body"])
            regions[layer.name] = dict(first_cell=sl.start, events_by_cell=row[sl],
                                       initially_above=active[sl].tolist(),
                                       above_at_reference=at_start[sl].tolist(),
                                       first_survivor_loss_interval_s_by_cell=lost[sl],
                                       gel_mass_fraction_at_knots=[s["gel_mass_fraction"] for s in current],
                                       network_at_knots=current, surviving_network_at_knots=original,
                                       min_index=float(min_index[sl].min()*(1-loss)),
                                       max_index=float(max_index[sl].max()*(1-loss)))
            if response:
                regions[layer.name]["frozen_shear_at_knots"] = response
        cases.append(dict(ineffective=loss, layers=regions))
    result = {"mass_g_m2": col.mass.tolist(), "sites_mol_kg": [a.tolist(), b.tolist()],
              "track_from_knot": reference, "peak_abs_balance_J_m2": residual, "knots": knots, "cases": cases}
    if cell_criteria is not None:
        # g/m² divided by kg/m³ gives mm. Depth increases away from the front plate.
        width_um = 1000 * col.mass / study["material"]["rho_kg_m3"]
        result["cell_depth_um"] = (np.cumsum(width_um) - width_um/2).tolist()
    return result


def layer_history(knots, sl, a, b, weight, masses, loss, study, card, *, skin_cells=False, body_cells=False):
    """Use each cell's own reference strands, including when the reference is nonisothermal."""
    fa, fb = [p["functionality"] for p in study["precursors"]]
    limit = np.minimum(a, b)

    def local_counts(z):
        extent = np.clip(z, 0., limit)*(1-loss)
        return np.array([backbone(c, u, v, fa, fb, w) for c, u, v, w
                         in zip(extent, a, b, weight, strict=True)])

    current, original, response = [], [], []
    baseline = None
    for i, knot in enumerate(knots):
        total = np.sum(knot["extent_mol_kg"], axis=0)[sl]
        counts = local_counts(total)
        if i == study.get("track_from_knot", 0):
            baseline = counts[:, 2]
        current.append(summarize(counts, masses, baseline, cells=skin_cells))
        survivors = knot["surviving_mol_kg"]
        if survivors is None:
            original.append(None)
        else:
            remaining = local_counts(np.sum(survivors, axis=0)[sl])
            original.append(summarize(remaining, masses, baseline, cells=body_cells))
        if card is not None:
            conversion = np.clip(total/a, 0., 1.)
            response.append(dry_response(card, study, weight[0], np.array(knot["temperature_K"][sl]),
                                         conversion, counts))
    return current, original, response


def summarize(counts, masses, baseline=None, *, cells=False):
    gel, junctions, strands, phantom = np.average(counts, axis=0, weights=masses)
    relative = None
    if baseline is not None and np.all(baseline > 0):
        relative = float(np.min(counts[:, 2]/baseline))
    result = {"gel_mass_fraction": float(gel), "junction_mol_kg": float(junctions),
              "strand_mol_kg": float(strands), "phantom_strand_mol_kg": float(phantom),
              "min_cell_strand_mol_kg": float(np.min(counts[:, 2])),
              "min_cell_strand_ratio_to_reference": relative,
              "all_cells_have_strands": bool(np.all(counts[:, 2] > 0))}
    if cells:
        result["strand_mol_kg_by_cell"] = counts[:, 2].tolist()
        result["strand_ratio_to_reference_by_cell"] = [
            None if baseline is None or baseline[i] == 0 else float(value/baseline[i])
            for i, value in enumerate(counts[:, 2])]
    return result


def counted_networks(law, draws):
    """Compare connectivity in the same layers and draws, at the final plate knot."""
    result = dict(law.summary)
    first = next(iter(draws.values()))
    for layout in ("layered", "pooled_control"):
        if layout not in first:
            continue
        cases = []
        for i, model in enumerate(first[layout]["cases"]):
            layers = {}
            for name in model["layers"]:
                current, original = {}, {}
                for label, draw in draws.items():
                    region = draw[layout]["cases"][i]["layers"][name]
                    current[label] = region["network_at_knots"][-1]
                    original[label] = region["surviving_network_at_knots"][-1]
                layers[name] = dict(
                    mean_gel_mass_fraction=law.mean({k: v["gel_mass_fraction"] for k, v in current.items()}),
                    connected_fraction=law.frequency({k: v["all_cells_have_strands"] for k, v in current.items()}),
                    original_connected_fraction=law.frequency(
                        {k: v["all_cells_have_strands"] for k, v in original.items()}),
                    connected_without_original_fraction=law.frequency(
                        {k: v["all_cells_have_strands"] and not original[k]["all_cells_have_strands"]
                         for k, v in current.items()}))
            cases.append(dict(ineffective=model["ineffective"], layers=layers))
        result[layout] = cases
    return result


def validate_pulse(pulse, study, ref):
    fields(pulse, "skin body interrupt_knot minimum_skin_recovery minimum_body_retention")
    names = {layer["name"] for layer in study["layers"]}
    check(all(label(pulse[k]) and pulse[k] in names for k in ("skin", "body"))
          and pulse["skin"] != pulse["body"], "choose distinct skin and body layers from the study")
    stop = pulse["interrupt_knot"]
    check(type(stop) is int and ref < stop < len(study["plates_s_K_K"])-1,
          "interrupt_knot must follow the tracking reference and precede an observation")
    check(all(real(x) and 0 <= x <= 1 for x in
              (pulse["minimum_skin_recovery"], pulse["minimum_body_retention"])),
          "give both minimum strand fractions in [0,1]")


def pulse_outcome(layers, pulse, ref, knot):
    """The skin may reconnect through new bonds. Only unbroken bonds count in the body."""
    skin = layers[pulse["skin"]]["network_at_knots"]
    body = layers[pulse["body"]]["surviving_network_at_knots"]
    connected = skin[ref]["all_cells_have_strands"] and body[ref]["all_cells_have_strands"]
    # Every cell has positive mass and nonnegative strand count. A zero minimum alone
    # would accept loss at a single cell, including cases where the rest never disconnect.
    off = skin[pulse["interrupt_knot"]]["strand_mol_kg"] == 0
    recovery = skin[knot]["min_cell_strand_ratio_to_reference"]
    retention = body[knot]["min_cell_strand_ratio_to_reference"]
    recovered = (skin[knot]["all_cells_have_strands"] and recovery is not None
                 and recovery >= pulse["minimum_skin_recovery"])
    retained = (body[knot]["all_cells_have_strands"] and retention is not None
                and retention >= pulse["minimum_body_retention"])
    return dict(connected_at_reference=connected, all_skin_off=off,
                skin_recovery=recovery, body_retention=retention,
                skin_recovered=recovered, body_retained=retained,
                passes=connected and off and recovered and retained)


def refined_study(study, factor):
    check(type(factor) is int and 2 <= factor <= 4, "use refine_by factors 2, 3 or 4")
    check(sum(layer["cells"] for layer in study["layers"])*factor <= 48,
          "refinement exceeds 48 cells")
    fine = deepcopy(study)
    fine["probe_s"] /= factor
    for layer in fine["layers"]:
        layer["cells"] *= factor
    return fine


def pulse_observations(result, pulse, law, refined=None):
    """Intersect complete batches and loss scenarios at each common plate time."""
    study = result["protocol"]
    times = [row[0] for row in study["plates_s_K_K"]]
    ref = study.get("track_from_knot", 0)
    stop = pulse["interrupt_knot"]
    grids = [(1, result)]
    if refined is not None:
        levels = refined if isinstance(refined, list) else [refined]
        check(levels, "supply at least one refined grid")
        for level in levels:
            protocol = level["protocol"]
            factor = protocol["layers"][0]["cells"] // study["layers"][0]["cells"]
            check(factor > grids[-1][0] and protocol == refined_study(study, factor)
                  and level["inputs"] == result["inputs"]
                  and level["command"]["grams"] == result["command"]["grams"]
                  and level["draws"].keys() == result["draws"].keys()
                  and all(row["grams"] == result["draws"][k]["grams"] for k, row in level["draws"].items()),
                  "align pulse programs, refinement factors and whole batches")
            grids.append((factor, level))

    def score(batch, i, knot):
        check(all(batch[key]["cases"][i]["ineffective"] == study["ineffective"][i]
                  for key in ("layered", "pooled_control")), "align pulse loss scenarios")
        pair = {key: pulse_outcome(batch[key]["cases"][i]["layers"], pulse, ref, knot)
                for key in ("layered", "pooled_control")}
        pair["layered_only"] = pair["layered"]["passes"] and not pair["pooled_control"]["passes"]
        return pair

    def compare(i, knot, draw=None):
        pairs = [(factor, score(run["command"] if draw is None else run["draws"][draw], i, knot))
                 for factor, run in grids]
        base = pairs[0][1]
        if len(pairs) == 1:
            return base
        # The pooled control must fail separately on every grid. Negating
        # its joint success would credit a single control miss as enough.
        joint = {"layered_only": all(pair["layered_only"] for _, pair in pairs)}
        conditions = ("connected_at_reference", "all_skin_off", "skin_recovered", "body_retained")
        for key in ("layered", "pooled_control"):
            changed = [flag for flag in (*conditions, "passes")
                       if any(pair[key][flag] != base[key][flag] for _, pair in pairs[1:])]
            joint[key] = {"passes": all(pair[key]["passes"] for _, pair in pairs), "changed": changed}
            if len(pairs) > 2:
                joint[key]["failures"] = [
                    {"factor": factor, "conditions": [flag for flag in conditions if not pair[key][flag]]}
                    for factor, pair in pairs if not pair[key]["passes"]]
                # A missing reference on any grid leaves that minimum undefined.
                for measure in ("skin_recovery", "body_retention"):
                    values = [pair[key][measure] for _, pair in pairs]
                    joint[key]["min_" + measure] = None if None in values else min(values)
        return joint

    def passed(pair, key):
        return pair[key] if key == "layered_only" else pair[key]["passes"]

    first = dict(layered=None, pooled_control=None, layered_only=None)
    observations = []
    for knot in range(stop+1, len(times)):
        cases = []
        pairs = []
        for i, loss in enumerate(study["ineffective"]):
            command = compare(i, knot)
            draws = {k: compare(i, knot, k) for k in result["draws"]}
            case = dict(ineffective=loss, command=command, draws=draws)
            if law is not None:
                case["empirical_fraction"] = {
                    key: law.frequency({k: passed(pair, key) for k, pair in draws.items()})
                    for key in first}
            cases.append(case)
            pairs.extend([command, *draws.values()])
        shared = {key: all(passed(pair, key) for pair in pairs) for key in first}
        for key, ok in shared.items():
            if ok and first[key] is None:
                first[key] = knot
        observations.append(dict(knot=knot, time_s=times[knot], since_interrupt_s=times[knot]-times[stop],
                                 cases=cases, shared=shared))
    return dict(criteria=deepcopy(pulse), reference_knot=ref, reference_s=times[ref],
                interrupt_s=times[stop], observations=observations, first_shared_knot=first)


def hold_programs(plates, pulse, ends):
    """Vary one constant-temperature dwell. Preserve both ramps and every recovery interval."""
    check(pulse is not None and isinstance(ends, list) and 1 <= len(ends) <= 12,
          "supply pulse criteria and 1 to 12 hold end times")
    stop = pulse["interrupt_knot"]
    check(plates[stop][1:] == plates[stop-1][1:], "the interruption must end a hold on both plates")
    previous = plates[stop-1][0]
    original = plates[stop][0]
    programs = []
    for end in ends:
        check(real(end) and previous < end <= 86400, "hold ends must increase strictly after the preceding knot")
        shifted = deepcopy(plates)
        if end != original:
            shifted[stop:] = [[end+(s-original), front, rear] for s, front, rear in plates[stop:]]
        schedule = slab["numeric_rows"](shifted, 3)
        check(np.all(np.diff(schedule[0]) > 0) and schedule[0, -1] <= 86400,
              "shifted hold must preserve increasing plate times within one day")
        programs.append((shifted, schedule))
        previous = end
    return programs


def earliest_observations(candidates):
    """Rank complete programs by elapsed observation time, then by shorter hold."""
    earliest = dict(layered=None, pooled_control=None, layered_only=None)
    for run in candidates:
        pulse = run["refinement"]["joint"] if "refinement" in run else run["pulse"]
        for key, knot in pulse["first_shared_knot"].items():
            if knot is None:
                continue
            end = pulse["interrupt_s"]
            time = run["protocol"]["plates_s_K_K"][knot][0]
            best = earliest[key]
            if best is None or (time, end) < (best["time_s"], best["hold_end_s"]):
                earliest[key] = dict(hold_end_s=end, knot=knot, time_s=time)
    return earliest


COLUMN_ERRORS = (ValueError, TypeError, AttributeError, ArithmeticError, KeyError, IndexError, OSError, RuntimeError)


def _column_search(grid, weights, pooled, rates, programs, criteria, common):
    """Keep one layout and its preparation and ramp on one process for the full search."""
    rows, preparations, ramps = [], {}, {}
    with np.errstate(over="raise", divide="raise", invalid="raise"):
        for program, schedule in programs:
            try:
                rows.append(solve(dict(grid, plates_s_K_K=program), weights, pooled, rates, schedule,
                                  cell_criteria=criteria, preparations=preparations,
                                  _ramp=(common, ramps, None) if common else None))
            except COLUMN_ERRORS as error:
                # Read failures in program, grid, batch and layout order in the parent.
                rows.append(ValueError(str(error)))
                break
    return rows


def _parallel_columns(study, levels, masses, draws, rates, programs, criteria, common):
    from concurrent.futures import ProcessPoolExecutor
    from multiprocessing import get_context

    # Most cells first. The parent starts on the finest grid while at most
    # two children start up.
    jobs = [((factor, draw, pooled), (grid, weights, pooled, rates, programs, criteria, common))
            for factor, grid in [*reversed(levels), (1, study)]
            for draw, weights in [(None, masses), *draws.items()] for pooled in (False, True)]
    processes = 3 if len(programs) > 1 and len(jobs) >= 6 else 2
    local = set(range(0, len(jobs), processes))
    if len(programs) == 1:
        # Startup costs about as much as two fine-grid solves. Keep both
        # finest columns for the first batch here to cover the worker import.
        local.add(1)
    with ProcessPoolExecutor(max_workers=processes-1, mp_context=get_context("spawn")) as pool:
        pending = {key: pool.submit(_column_search, *args) for i, (key, args) in enumerate(jobs) if i not in local}
        results = {key: _column_search(*args) for i, (key, args) in enumerate(jobs) if i in local}
        results.update((key, future.result()) for key, future in pending.items())
    return results


def simulate(study, record=None, sample=None, weighing=None, *, empirical=None, pulse=None, refine_by=None,
             hold_ends_s=None, pulse_cells=False, _parallel=False):
    # The returned protocol and illustrative masses must survive later edits by a caller.
    study = deepcopy(study)
    fields({k: v for k, v in study.items() if k not in ("track_from_knot", "dry_response")},
           "source precursors layers area_m2 material rear_resistance channels age_s "
           "plates_s_K_K probe_s ineffective" + (" illustrative_g" if record is None else ""))
    check(label(study["source"]), "give the model input source")
    age, step = study["age_s"], study["probe_s"]
    check(real(age) and 0 <= age <= 365*86400 and positive(step),
          "expected up to a year of isothermal aging and a positive probe interval")
    loss = study["ineffective"]
    check(isinstance(loss, list) and 1 <= len(loss) <= 12 and all(real(x) and 0 <= x <= 1 for x in loss)
          and len(set(loss)) == len(loss) and 0 in loss, "include zero and distinct fractions in [0,1]")
    channels = study["channels"]
    check(isinstance(channels, list) and 1 <= len(channels) <= 4, "expected 1 to 4 reversible channels")
    keys = "ln_Af_kg_mol_s Ef_kJ_mol ln_Ar_per_s Er_kJ_mol"
    for channel in channels:
        fields(channel, keys)
    rates = slab["numeric_rows"]([[row[k] for k in keys.split()] for row in channels], 4)
    check(np.max(abs(rates[::2])) <= 80 and np.min(rates[1::2]) >= 0 and np.max(rates[1::2]) <= 300,
          "check log prefactors and activation energies in kJ/mol")
    plates = study["plates_s_K_K"]
    check(isinstance(plates, list) and 2 <= len(plates) <= 128, "expected 2 to 128 plate knots")
    schedule = slab["numeric_rows"](plates, 3)
    times = schedule[0]
    check(times[0] == 0 and np.all(np.diff(times) > 0) and times[-1] <= 86400
          and np.all((schedule[1:] >= 100) & (schedule[1:] <= 1500)), "check plate times and temperatures")
    law = None
    if empirical is not None:
        check(record is not None and sample is None and weighing is None,
              "use a counted sample with one recipe and no other selection")
        law = runpy.run_path(str(HERE / "joint.py"))["Empirical"](
            empirical, record, feed["mass_feed"](record)[0], balance)
        sample = law.sample
    source, masses, draws = batches(study, record, sample, weighing)
    ref = study.get("track_from_knot", 0)
    check(type(ref) is int and 0 <= ref < len(plates), "track_from_knot must index the plate program")
    check(type(pulse_cells) is bool and (not pulse_cells or pulse is not None),
          "supply --pulse criteria with --pulse-cells")
    if pulse is not None:
        validate_pulse(pulse, study, ref)
    programs = [(plates, schedule)] if hold_ends_s is None else hold_programs(plates, pulse, hold_ends_s)
    if "dry_response" in study:
        validate_cards(study["dry_response"], study["layers"])
    paired = len(study["layers"]) > 1
    solves = (1 + len(draws)) * (1 + int(paired))
    levels = []
    if refine_by is not None:
        factors = refine_by if isinstance(refine_by, list) else [refine_by]
        check(pulse is not None and 1 <= len(factors) <= 3
              and all(type(f) is int and 2 <= f <= 4 for f in factors)
              and factors == sorted(set(factors)), "use increasing refine_by factors 2, 3 or 4 with pulse criteria")
        levels = [(f, refined_study(study, f)) for f in factors]
    steps = [step, *(fine["probe_s"] for _, fine in levels)]
    check(solves*len(steps)*len(programs) <= 24 and min(steps) > 0
          and all(min(steps) >= s[0, -1]/48000 for _, s in programs)
          and solves*sum(ceil(dt/h) for _, s in programs for h in steps for dt in np.diff(s[0])) <= 48000,
          "reduce sample size, hold count or resolution, or increase probe interval")

    preparations = {} if len(programs) > 1 else None

    # This cache lives inside one search. hold_programs only shifts plate
    # knots from interrupt_knot onward. There is no shared ramp at knot 1.
    common = pulse["interrupt_knot"]-1 if len(programs) > 1 else 0
    ramps = {}

    def evaluate(grid, schedule, factor=1, index=0):
        def predict(weights, draw=None):
            def history(pooled):
                if columns:
                    row = columns[factor, draw, pooled][index]
                    if isinstance(row, ValueError):
                        raise row
                    return row
                ramp = (common, ramps, (factor, draw, pooled)) if common else None
                return solve(grid, weights, pooled, rates, schedule, cell_criteria=pulse if pulse_cells else None,
                             preparations=preparations, _ramp=ramp)
            result = {"grams": weights.copy(), "layered": history(False)}
            if paired:
                result["pooled_control"] = history(True)
            return result

        # Keep the reported histories independent. Editing a returned draw or
        # plate knot on one grid must never change its comparison partner.
        result = {"colour": "Estimated", "admitted": False, "grants": [], "inputs": deepcopy(source),
                  "protocol": deepcopy(grid), "command": predict(masses),
                  "draws": {k: predict(g, k) for k, g in draws.items()}}
        if law is not None:
            result["empirical"] = counted_networks(law, result["draws"])
        if pulse is not None:
            result["pulse"] = pulse_observations(result, pulse, law)
        return result

    def run(program, schedule, index=0):
        result = evaluate(dict(study, plates_s_K_K=program), schedule, index=index)
        if levels:
            runs = [{"factor": f, "refined": evaluate(dict(fine, plates_s_K_K=program), schedule, f, index)}
                    for f, fine in levels]
            joint = pulse_observations(result, pulse, law, [row["refined"] for row in runs])
            # Keep the original two-grid output exactly for single-factor callers.
            result["refinement"] = dict(runs[0], joint=joint) if len(runs) == 1 else {"levels": runs, "joint": joint}
        return result

    with np.errstate(over="raise", divide="raise", invalid="raise"):
        columns = {}
        # A single pulse can also require several full columns per process
        # when both layouts are repeated on refined grids or intact draws.
        if _parallel and paired and levels and (len(programs) > 1 or solves*len(steps) >= 6):
            columns = _parallel_columns(study, levels, masses, draws, rates, programs,
                                        pulse if pulse_cells else None, common)
        if hold_ends_s is None:
            return run(*programs[0])
        candidates = [run(*program, i) for i, program in enumerate(programs)]
        return dict(colour="Estimated", admitted=False, grants=[], inputs=source, protocol=study,
                    candidates=candidates, earliest=earliest_observations(candidates))


def pulse_page(report):
    """Embed a completed study. The page only selects results, never rescoring them."""
    earliest = report["earliest"] if "candidates" in report else earliest_observations([report])
    first = earliest["layered"]
    if first is None:
        summary = "No shared recovery for the layered film at the sampled times."
    else:
        summary = (f"Layered film meets both targets at {first['time_s']:,} s "
                   f"with the pulse ending at {first['hold_end_s']:,} s.")
    # JSON in a script element ends at a literal closing tag, even inside a string.
    payload = json.dumps(report, allow_nan=False, separators=(",", ":")).replace("<", r"\u003c")
    template = (HERE / "pulse.html").read_text(encoding="utf-8")
    return template.replace("{{summary}}", escape(summary)).replace("{{report}}", payload)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("study")
    cli.add_argument("--feed")
    cli.add_argument("--serial", action="store_true",
                     help="Run multi-grid pulse calculations in one process (otherwise up to three)")
    cli.add_argument("--pulse", help="JSON criteria for skin interruption, recovery and original body strands")
    cli.add_argument("--pulse-html", action="store_true",
                     help="With --pulse, print an offline page including the complete downloadable JSON study")
    cli.add_argument("--pulse-cells", action="store_true",
                     help="With --pulse, retain cell depths, current skin strands and original body strands")
    cli.add_argument("--refine-by", action="append", help="With --pulse, refine cells and probe interval by one "
                     "factor or a comma-separated increasing list, e.g. 2,3,4. Require agreement across all grids.")
    cli.add_argument("--hold-ends-s", nargs="+", help="With --pulse, test increasing hold end times from start")
    group = cli.add_mutually_exclusive_group()
    group.add_argument("--sample", help="Joint sample of weighing reports, or - for stdin")
    group.add_argument("--empirical", help="Counted whole-batch observations with their source, or - for stdin")
    group.add_argument("--weighed", help="Normalized weighing support without a selected point, or - for stdin")
    args = cli.parse_args()
    try:
        check(not args.pulse_html or args.pulse is not None, "supply --pulse criteria with --pulse-html")
        issued = runpy.run_path(str(HERE / "issued.py"))["issued"]
        report = simulate(feed["read"](args.study), issued(feed["read_optional"](args.feed), "recipe"),
                          issued(feed["read_observations"](args.sample), "sample"),
                          issued(feed["read_observations"](args.weighed), "weighed"),
                          empirical=issued(feed["read_observations"](args.empirical), "empirical"),
                          pulse=feed["read_optional"](args.pulse),
                          pulse_cells=args.pulse_cells, _parallel=not args.serial,
                          refine_by=([int(f) for group in args.refine_by for f in group.split(",")]
                                     if args.refine_by else None),
                          hold_ends_s=list(map(float, args.hold_ends_s)) if args.hold_ends_s else None)
        print(pulse_page(report) if args.pulse_html else json.dumps(report, allow_nan=False))
    except COLUMN_ERRORS as err:
        print(json.dumps(dict(admitted=False, grants=[], refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                              reason=str(err), action="Check the complete weighed feed, site equivalents, "
                              "kinetic data, plate history and any pulse criteria. Refine unresolved steps.")))
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
