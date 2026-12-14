"""Off-graph reversible network in a conducting film. All outputs are estimates."""
import argparse
from copy import deepcopy
import json
from math import ceil, comb, isclose, sqrt
from pathlib import Path
import runpy

import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq

HERE = Path(__file__).parent
slab = runpy.run_path(str(HERE / "slab.py"))
balance = runpy.run_path(str(HERE / "coexist.py"))
feed = slab["common"]
check, real, positive = slab["check"], slab["real"], slab["positive"]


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
        return sum((1-x)**k for k in range(n))

    # x and y are probabilities of reaching the infinite cluster via a site.
    # Divide by x analytically to eliminate the always-present zero solution.
    def through_b(x):
        return pb*x*series(x, fa-1)

    def excess(x):
        return pa*pb*series(x, fa-1)*series(through_b(x), fb-1) - 1

    x = brentq(excess, 0., 1., xtol=1e-15)
    return x, min(1., through_b(x))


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
        for node, weight in ((-np.sqrt(.6), 5/9), (0., 8/9), (np.sqrt(.6), 5/9)):
            temp = sol.sol(mid+node*half)[:n]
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


def solve(study, grams, pooled, rates, schedule):
    col, (a, b), weight = column(study, grams, pooled)
    n = col.n
    fa, fb = [p["functionality"] for p in study["precursors"]]
    log_f, ef, log_r, er = rates
    dh = ef-er  # kJ/mol for a reversible elementary channel with constant prefactors
    calls = 0

    def rate(t, z):
        nonlocal calls
        calls += 1
        check(calls <= 50000 and np.all((t >= 100) & (t <= 1500)),
              "unresolved stiffness or temperature outside 100 to 1500 K")
        bound = z.sum(axis=0)
        inv = 1000 / (feed["R"] * t)
        return (np.exp(log_f[:, None]-ef[:, None]*inv)*((a-bound)*(b-bound))
                - np.exp(log_r[:, None]-er[:, None]*inv)*z)

    def feasible(z):
        check(np.min(z) >= -1e-10 and np.all(z.sum(axis=0) <= np.minimum(a, b)[:, None] + 1e-10),
              "reaction outside available site inventory")

    # Preparation is isothermal, starting from separate unreacted feeds.
    base = np.zeros((len(dh), n))
    age = study["age_s"]
    if age:
        cold = solve_ivp(lambda s, y: rate(col.t, y.reshape(base.shape)).ravel(),
                         (0., age), base.ravel(), method="BDF", rtol=1e-10, atol=1e-13)
        check(cold.success, "unresolved isothermal preparation")
        feasible(cold.y.reshape(len(dh), n, -1))
        base = cold.y[:, -1].reshape(base.shape)
    state = np.r_[col.t, base.ravel(), 0.]
    times, front, rear = schedule

    def derivative(s, y):
        t = y[:n]
        flow = col.flux(t, np.interp(s, times, front), np.interp(s, times, rear))
        dz = rate(t, y[n:-1].reshape(base.shape))
        # (kJ/mol)(mol/kg) = J/g. Negative dh releases heat on association.
        dt = (-np.diff(flow)/col.mass - dh @ dz)/col.cp
        return np.r_[dt, dz.ravel(), flow[0]-flow[-1]]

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
    old = None
    residual = 0.
    min_index = np.full(n, np.inf)
    max_index = np.zeros(n)

    def above_threshold(index, loss):
        return (index*(1-loss) > 1) & (attainable[:, None]*(1-loss)**2 > 1)

    for lo, hi in zip(times[:-1], times[1:]):
        step = study["probe_s"]
        sol = solve_ivp(derivative, (lo, hi), state, method="BDF", rtol=1e-9, atol=1e-12,
                        dense_output=True, max_step=step)
        check(sol.success, "heat and reaction integration failed")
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
                def margin(s):
                    if s == grid[k] or s == grid[k+1]:
                        return index[j, k if s == grid[k] else k+1]*(1-loss) - 1
                    return sol.sol(s)[n+j:-1:n].sum()/threshold[j]*(1-loss) - 1

                root = brentq(margin, grid[k], grid[k+1])
                row[j].append(dict(time_s=root, change="gain" if above[j, k+1] else "loss",
                                   local_K=float(sol.sol(root)[j])))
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

    initial_index = np.clip(base.sum(axis=0), 0., limit)/threshold
    cases = []
    for row, lost, loss in zip(events, losses, failures):
        regions = {}
        active = above_threshold(initial_index[:, None], loss)[:, 0]
        at_start = above_threshold(at_reference, loss)[:, 0]
        for layer, sl in zip(col.layers, col.slices):
            card = study.get("dry_response", {}).get(layer.name)
            current, original, response = layer_history(
                knots, sl, a[sl], b[sl], weight[sl], col.mass[sl], loss, study, card)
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
    return dict(mass_g_m2=col.mass.tolist(), sites_mol_kg=[a.tolist(), b.tolist()], track_from_knot=reference,
                peak_abs_balance_J_m2=residual, knots=knots, cases=cases)


def layer_history(knots, sl, a, b, weight, masses, loss, study, card):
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
        current.append(summarize(counts, masses, baseline))
        survivors = knot["surviving_mol_kg"]
        if survivors is None:
            original.append(None)
        else:
            remaining = local_counts(np.sum(survivors, axis=0)[sl])
            original.append(summarize(remaining, masses, baseline))
        if card is not None:
            conversion = np.clip(total/a, 0., 1.)
            response.append(dry_response(card, study, weight[0], np.array(knot["temperature_K"][sl]),
                                         conversion, counts))
    return current, original, response


def summarize(counts, masses, baseline=None):
    gel, junctions, strands, phantom = np.average(counts, axis=0, weights=masses)
    relative = None
    if baseline is not None and np.all(baseline > 0):
        relative = float(np.min(counts[:, 2]/baseline))
    return dict(gel_mass_fraction=float(gel), junction_mol_kg=float(junctions),
                strand_mol_kg=float(strands), phantom_strand_mol_kg=float(phantom),
                min_cell_strand_mol_kg=float(np.min(counts[:, 2])),
                min_cell_strand_ratio_to_reference=relative,
                all_cells_have_strands=bool(np.all(counts[:, 2] > 0)))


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


def simulate(study, record=None, sample=None, weighing=None, *, empirical=None):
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
    if "dry_response" in study:
        validate_cards(study["dry_response"], study["layers"])
    paired = len(study["layers"]) > 1
    runs = (1 + len(draws)) * (1 + int(paired))
    check(runs <= 24 and step >= times[-1]/48000
          and runs*sum(ceil(dt/step) for dt in np.diff(times)) <= 48000,
          "reduce sample size or increase probe interval")

    def predict(weights):
        result = dict(grams=weights, layered=solve(study, weights, False, rates, schedule))
        if paired:
            result["pooled_control"] = solve(study, weights, True, rates, schedule)
        return result

    with np.errstate(over="raise", divide="raise", invalid="raise"):
        result = dict(colour="Estimated", admitted=False, grants=[], inputs=source, protocol=study,
                      command=predict(masses), draws={k: predict(g) for k, g in draws.items()})
        if law is not None:
            result["empirical"] = counted_networks(law, result["draws"])
        return result


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("study")
    cli.add_argument("--feed")
    group = cli.add_mutually_exclusive_group()
    group.add_argument("--sample", help="Joint sample of weighing reports, or - for stdin")
    group.add_argument("--empirical", help="Counted whole-batch observations with their source, or - for stdin")
    group.add_argument("--weighed", help="Normalized weighing support without a selected point, or - for stdin")
    args = cli.parse_args()
    try:
        report = simulate(feed["read"](args.study), feed["read_optional"](args.feed),
                          feed["read_observations"](args.sample), feed["read_observations"](args.weighed),
                          empirical=feed["read_observations"](args.empirical))
        print(json.dumps(report, allow_nan=False))
    except (ValueError, TypeError, AttributeError, ArithmeticError, KeyError, IndexError, OSError, RuntimeError) as err:
        print(json.dumps(dict(admitted=False, grants=[], refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                              reason=str(err), action="Check the complete weighed feed, site equivalents, "
                              "kinetic data and plate history. Refine unresolved steps.")))
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
