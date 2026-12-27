"""Drive a one-sided heating experiment from an issued blend or recharged article."""
import argparse
import json
from itertools import pairwise
from math import ceil, fsum, isclose
from pathlib import Path
import runpy

import numpy as np

slab = runpy.run_path(str(Path(__file__).with_name("slab.py")))
m = slab["common"]
receiver = runpy.run_path(str(Path(__file__).with_name("receiver.py")))
KIND = receiver["KIND"]
check, read, read_optional, rational, interval = (m[k] for k in ("require", "read", "read_optional", "rational", "interval"))
positive = slab["positive"]


def article_layers(initial_K, thickness_m, k_W_mK, cells, resistance_before, rho_kg_m3, cp_J_kgK, stack):
    check(positive(thickness_m) and type(cells) is int and 1 <= len(stack) <= cells <= 1024,
          "check depth and resolution")
    check(all(positive(f) for _, f, _ in stack) and
          isclose(fsum(f for _, f, _ in stack), 1., rel_tol=1e-12),
          "layer fractions must be positive and sum to one")
    # Allocate whole cells, preserving even very thin layers. Minimize the
    # change in squared rounding error and break ties by identity, not face.
    targets = [cells*f for _, f, _ in stack]
    counts = [max(1, round(x)) for x in targets]
    delta = cells-sum(counts)
    direction = 1 if delta > 0 else -1
    for _ in range(abs(delta)):
        candidates = (i for i, n in enumerate(counts) if n+direction >= 1)
        i = min(candidates, key=lambda j: (direction*(counts[j]-targets[j]), stack[j][0]))
        counts[i] += direction
    layers = []
    for (name, fraction, curve), count in zip(stack, counts, strict=True):
        # Same density and active loading in every layer. Only the spatial
        # discretization is rounded, never the layer mass or thickness.
        layer = dict(name=name, initial_K=initial_K, thickness_m=thickness_m*fraction,
                     k_W_mK=k_W_mK, cells=count,
                     resistance_before=0 if layers else resistance_before,
                     rho_kg_m3=rho_kg_m3, cp_J_kgK=cp_J_kgK)
        if curve:
            layer["melt"] = curve
        layers.append(layer)
    return layers


def heating(initial_K, hot_K, times_s, step_s, thickness_m, k_W_mK, cells, resistance_before,
            rho_kg_m3, cp_J_kgK, stack):
    """Include a matched sensible-only calculation at identical transport properties."""
    layers = article_layers(initial_K, thickness_m, k_W_mK, cells, resistance_before, rho_kg_m3, cp_J_kgK, stack)
    return heat_cases([layers], initial_K, hot_K, times_s, step_s)[0]


def probe_equilibrium(pad, plate):
    """Closed pair at a common temperature. The timescale is outside this energy balance."""
    cold, hot = pad["initial_K"], plate["initial_K"]
    mass = 1000*pad["rho_kg_m3"]*pad["thickness_m"]
    article_c = mass*pad["cp_J_kgK"]/1000
    probe_c = plate["rho_kg_m3"]*plate["cp_J_kgK"]*plate["thickness_m"]
    total = article_c + probe_c
    initial = probe_c*(hot-cold)
    melted = 0.
    fraction = thickness = None
    if pad.get("melt"):
        # Add the probe's sensible storage to the chart before inversion.
        # A vertical segment can store energy at exactly one temperature.
        h, q, _, _ = slab["chart"](pad["melt"], total/mass, cold)
        specific = float(np.interp(initial/mass, h, q))
        melted = mass*specific
        fraction = specific/float(q[-1])
        end = next(t for t, v in pad["melt"] if v == q[-1])
        if hot > end:
            required = article_c*(end-cold) + mass*float(q[-1])
            thickness = required/((hot-end)*plate["rho_kg_m3"]*plate["cp_J_kgK"])
            check(positive(thickness), "unresolved probe thickness")
    temperature = cold+(initial-melted)/total
    check(positive(temperature) and cold <= temperature <= hot, "unresolved probe equilibrium")
    return dict(temperature_K=temperature, transition_J_m2=melted, fraction_of_recovered=fraction,
                minimum_probe_thickness_for_full_melt_m=thickness)


def operating_window(chart, recovered, face_K, margin_K, targets):
    """The margin applies to the pad face. Melting a fraction of the chart does not recharge it."""
    limit = face_K - margin_K
    check(positive(limit), "the transfer margin leaves no physical interface temperature")
    lower, upper = (float(slab["Layer"].at_temperature(limit, chart, side)) for side in (False, True))
    result = dict(margin_K=margin_K, limit_K=limit, melt_fraction_at_limit=dict(lo=lower, hi=upper),
                  recovered_fraction=recovered)
    if targets is not None:
        melt, recover = targets
        # Exactly on a latent jump, temperature alone may not settle this comparison.
        result.update(minimum_melt_fraction=melt, minimum_recovered_fraction=recover,
                      meets_melt=True if lower >= melt else False if upper < melt else None,
                      meets_recovery=recovered >= recover)
    return result


class ContactTrace:
    """Track surface and whole-pad extrema in constant space, excluding the initial discontinuity."""
    def __init__(self):
        self.hottest = None
        self.peak = 0.
        self.peak_time = None
        self.first_full = None

    def __call__(self, col, t0, t1, front, rear):
        pad, sl = col.layers[-1], col.slices[-1]
        j = sl.start
        left = col.t[j-1] if j else front
        flux = (left-col.t[j])*col.g[j]
        face = col.t[j]+pad.half*flux
        opposing = left-col.layers[0].half*flux if j else front
        if pad.contact == 0:
            face = opposing
        if self.hottest is None or face > self.hottest["article_face_K"]:
            self.hottest = dict(time_s=t1, article_face_K=face, opposing_face_K=opposing, front_W_m2=flux)
        if pad.capacity > 0:
            full = bool((col.q[sl] == pad.capacity).all())
            if full and self.first_full is None:
                self.first_full = [t0, t1]
            amount = pad.mass*(pad.n*pad.capacity if full else col.q[sl].sum())
            if amount > self.peak:
                self.peak, self.peak_time = amount, t1

    def summary(self, chart, recovered, margin, targets):
        return dict(hottest_contact=self.hottest, peak_transition_J_m2=self.peak, peak_transition_s=self.peak_time,
                    first_full_interval_s=self.first_full,
                    **operating_window(chart, recovered, self.hottest["article_face_K"], margin, targets))


def probe_contact(layers, probe, forcing, step_s, observe, rear_resistance):
    """Unpowered probe, one contact. Report the inner interface, not the insulated back."""
    check(len(layers) == 1 and layers[0]["name"] == "article", "expected one recharged article")
    plate = dict(probe, name="probe", initial_K=forcing[0][1])
    plate.pop("source")
    column = slab["Column"]([plate, *layers], rear_resistance, front_insulated=True)
    result = slab["drive"](column, forcing, step_s, on_step=observe)
    rows = []
    for state in result["history"]:
        sensor, pad = state["layers"]["probe"], state["layers"]["article"]
        check(sensor["front_J_m2"] == 0 and sensor["rear_J_m2"] == pad["front_J_m2"]
              and (rear_resistance is not None or pad["rear_J_m2"] == 0),
              "inconsistent probe and article transfers")
        rows.append(dict(time_s=state["time_s"], layers=state["layers"], probe_center_K=sensor["center_K"],
                         probe_mean_K=sensor["mean_K"], probe_sensible_J_m2=sensor["sensible_J_m2"],
                         **{k: pad[k] for k in ("front_W_m2", "front_J_m2", "sensible_J_m2", "transition_J_m2",
                                                "rear_J_m2", "residual_J_m2")}))
    equilibrium = probe_equilibrium(layers[0], plate) if rear_resistance is None else None
    return dict(result, probe=probe, equilibrium=equilibrium, history=rows)


def heat_cases(cases, initial_K, hot_K, times_s, step_s, probe=None, window=None, support=None):
    """Only the melting chart may change between cases sharing a control."""
    check(positive(hot_K) and hot_K > initial_K, "expected a warmer face")
    back = initial_K if support is None else support["temperature_K"]
    rear_resistance = None if support is None else support["resistance_m2K_W"]
    forcing = [[t, hot_K, back] for t in times_s]
    reference = [dict(layer, melt=None) for layer in cases[0]]

    def solve(layers, observe=None):
        if probe is not None:
            return probe_contact(layers, probe, forcing, step_s, observe, rear_resistance)
        return slab["drive"](slab["Column"](layers, rear_resistance), forcing, step_s, on_step=observe)

    sensible = solve(reference)
    results = []
    for layers in cases:
        check([dict(layer, melt=None) for layer in layers] == reference, "different sensible control")
        trace = ContactTrace() if window is not None else None
        model = solve(layers, trace)
        if trace is not None:
            model["operating_window"] = trace.summary(*window)
        if support is not None:
            model["support"] = support
        for r, control in zip(model["history"], sensible["history"], strict=True):
            r["sensible_control_front_J_m2"] = control["front_J_m2"]
            r["incremental_front_J_m2"] = r["front_J_m2"] - control["front_J_m2"]
            if probe is not None:
                r["sensible_control_probe_mean_K"] = control["probe_mean_K"]
            if support is not None:
                pad = r["layers"]["article"]
                check(isclose(pad["rear_K"]-back, rear_resistance*pad["rear_W_m2"], abs_tol=1e-9, rel_tol=1e-10),
                      "inconsistent support temperature or flux")
                r.update(rear_W_m2=pad["rear_W_m2"], control_sensible_J_m2=control["sensible_J_m2"],
                         control_rear_J_m2=control["rear_J_m2"],
                         incremental_sensible_J_m2=r["sensible_J_m2"]-control["sensible_J_m2"],
                         incremental_rear_J_m2=r["rear_J_m2"]-control["rear_J_m2"])
            if trace is not None and r["time_s"] > 0:
                opposing = r["layers"]["probe"]["rear_K"] if probe else hot_K
                pad = r["layers"]["article"]
                check(isclose(opposing-pad["front_K"], layers[0]["resistance_before"]*pad["front_W_m2"],
                              abs_tol=1e-9, rel_tol=1e-10), "inconsistent contact resistance or flux")
                r.update(article_face_K=pad["front_K"], opposing_face_K=opposing,
                         sensible_control_article_face_K=control["layers"]["article"]["front_K"],
                         sensible_control_front_W_m2=control["layers"]["article"]["front_W_m2"])
        results.append(dict(**model, layers=layers, hot_K=hot_K, step_s=step_s))
    return results


def first_melt(pure, grams, cold, hot):
    """At sum(s_i)=1, liquid can grow to min(n_i / s_i) at fixed temperature."""
    def saturation(t):
        return fsum(p.at(t)[0] for p in pure) - 1.

    a, b = saturation(cold), saturation(hot)
    check(min(abs(a), abs(b)) > 1e-10, "phase fraction ambiguous at a window endpoint")
    if a > 0 or b < 0:
        return None
    if len(pure) == 1:
        p = pure[0]
        return p.tm_K, grams[0] / p.g_mol * p.fusion_J_mol
    for _ in range(64):
        t = (cold+hot)/2
        if saturation(t) > 0:
            hot = t
        else:
            cold = t
    s, h = zip(*(p.at(t) for p in pure))
    check(abs(fsum(s)-1) < 1e-10, "unresolved first melt")
    liquid = min(g / p.g_mol / x for g, p, x in zip(grams, pure, s))
    return t, liquid * fsum(x*d for x, d in zip(s, h))


def regular_curve(c, cells, weights, species, cold, hot, active, grid, activity):
    """Keep invariant jumps vertical and include both ends of each partial-melt interval."""
    parts, singles, boundaries = [], [], []
    for cell in cells:
        keys = [species[indices[0]] for _, indices in cell]
        grams = [fsum(weights[j] for j in indices) for _, indices in cell]
        model = c["phase_model"](activity, keys)
        if model is None:
            pure = [cell[0][0]]
            jump = first_melt(pure, grams, cold, hot)
            if jump:
                boundaries.append(jump[0])
            singles.append((pure, grams, jump))
            continue
        feed = model.bind([s for s, _ in cell], grams)
        bounds = feed.transitions(cold, hot)
        boundaries.extend(t for t in bounds.values() if t is not None)
        parts.append((feed, fsum(grams), bounds["solidus_K"]))
    mass = fsum(g for _, g, _ in parts) + fsum(g[0] for _, g, _ in singles)
    check(positive(mass), "empty regular solution compartment")
    # Different feeds on one invariant can find the same temperature a few
    # ulps apart. Insert one vertical jump, evaluating each feed at its own root.
    knots = []
    for t in sorted(boundaries):
        if not knots or t - knots[-1] > 1e-9:
            knots.append(t)
    # Never erase a requested endpoint or choose one side of an ambiguous initial state.
    grid = {t for t in grid if t in (cold, hot) or all(abs(t-u) > 1e-9 for u in knots)}
    curve = []
    for t in sorted(grid.union(knots)):
        states = []
        base, latent = [], []
        for pure, grams, jump in singles:
            if jump and t in knots and abs(jump[0]-t) <= 1e-9:
                latent.append(jump[1])
            else:
                base.append(m["equilibrium"](pure, grams, t)[0])
        for feed, grams, onset in parts:
            at_onset = t in knots and cold < t < hot and onset is not None and abs(t-onset) <= 1e-9
            states.append((feed.at(onset if at_onset else t), grams, at_onset))
        sides = ("lower", "upper") if latent or any(on for _, _, on in states) else (None,)
        for side in sides:
            binary = fsum(s.report(side if on else None)["excess_J_g"] * g for s, g, on in states)
            q = (binary + fsum(base) + (fsum(latent) if side == "upper" else 0.)) / mass
            if not curve:
                start = q
            value = active*(q-start)
            if curve:
                check(value >= curve[-1][1]-1e-10, "decreasing excess heat needs a separate heat capacity model")
                value = max(value, curve[-1][1])
                if curve[-1] == [t, value]:
                    continue
            curve.append([t, value])
    return curve if curve[-1][1] else []


def blend_curve(cells, weights, species, cold, hot, active, grid_K, activity):
    check(all(positive(x) for x in (cold, hot, grid_K, active)) and hot > cold and active <= 1,
          "check temperatures, grid and active mass fraction")
    count = ceil((hot-cold)/grid_K)
    check(1 <= count <= (512 if activity else 3000) and len(cells) <= 8, "chart too large")
    grid = {cold, hot, *(cold+(hot-cold)*i/count for i in range(1, count))}
    parts, onsets = [], set()
    if activity is not None:
        check(isinstance(activity, dict) and activity.get("model") in ("original", "dortmund", "regular"),
              "expected original, dortmund or regular interaction parameters")
        c = runpy.run_path(str(Path(__file__).with_name("coexist.py")))
        if activity["model"] == "regular":
            return regular_curve(c, cells, weights, species, cold, hot, active, grid, activity)
    for cell in cells:
        pure = [p for p, _ in cell]
        grams = [fsum(weights[j] for j in indices) for _, indices in cell]
        if activity is None:
            jump = first_melt(pure, grams, cold, hot)
            if jump:
                grid = {t for t in grid if abs(t-jump[0]) > 1e-10}
                onsets.add(jump[0])
            parts.append((pure, grams, jump, None))
        else:
            model = c["phase_model"](activity, [species[indices[0]] for _, indices in cell])
            parts.append((pure, grams, None, model))

    # Reference only the additional heat accessible from the initial state.
    # A nonideal chart is sampled, so its resolution can broaden phase changes.
    curve = []
    mass = fsum(g for _, grams, _, _ in parts for g in grams)
    check(positive(mass), "empty compartment")
    for t in sorted(grid | onsets):
        base, jumps = [], []
        for pure, grams, jump, model in parts:
            if jump and t == jump[0]:
                jumps.append(jump[1])
            elif model is None:
                base.append(m["equilibrium"](pure, grams, t)[0])
            else:
                base.append(fsum(grams)*c["partition"](pure, grams, t, model)["excess_J_g"])
        total = fsum(base)
        if not curve:
            start = total
        curve.append([t, active*(total-start)/mass])
        if jumps:
            curve.append([t, active*(total+fsum(jumps)-start)/mass])
    check(all(a[1] <= b[1] for a, b in zip(curve, curve[1:])),
          "decreasing excess heat needs a separate heat capacity model")
    return curve if curve[-1][1] else []


def pcm_slots(test):
    if "retained_pcm" not in test:
        return None
    model = test["retained_pcm"]
    check(isinstance(model, dict) and model.keys() == {"slots", "source", "area_m2"}
          and isinstance(model["source"], str) and model["source"].strip() and positive(model["area_m2"])
          and isinstance(model["slots"], list) and model["slots"]
          and all(isinstance(s, str) and s.strip() for s in model["slots"])
          and len(set(model["slots"])) == len(model["slots"]),
          "supply distinct retained PCM slots, face area and the source of the inert matrix assumption")
    check(not {"rho_kg_m3", "active_mass_fraction", "front_to_back"}.intersection(test),
          "retained PCM uses the measured whole mass and uniform loading, omit density, loading and layer order")
    return set(model["slots"])


def blend_input(record, cards, test, weighing=None, activity=None):
    active_slots = pcm_slots(test)
    check((active_slots is not None) == (weighing is not None and "article" in weighing),
          "pair a finished article weighing with a retained_pcm model")
    amounts, groups, cells, species = m["prepare"](record, cards, active_slots=active_slots)
    weights = list(map(float, amounts.values()))
    source = dict(basis="programmed", formulation_id=record["formulation_id"],
                  recipe_blake3=record["input"]["document_blake3"], compartments=groups)
    if weighing is not None:
        weights = m["selected_feed"](record, weighing, amounts)
        source.update(basis="joint selection", point=weighing["balance_point"]["source"],
                      origin=weighing["origin"], weighing_record_blake3=weighing["weighing_record_blake3"])
    params = dict(test)
    grid = params.pop("grid_K")
    source["masses_g" if active_slots is None else "dispensed_masses_g"] = dict(zip(amounts, weights))
    if active_slots is None:
        active = params.pop("active_mass_fraction")
    else:
        # A selected article can include a matrix and unassigned loss. Only
        # explicitly retained active slots supply transition heat.
        model = params.pop("retained_pcm")
        article = weighing["balance_point"]["article"]
        retained = {s["slot"]: rational(s["fraction"]) for s in article["retained"]}
        check(active_slots <= retained.keys() and all(retained[s] > 0 for s in active_slots)
              and positive(params["thickness_m"]),
              "require positive retention for each active slot and a positive thickness")
        share = sum(retained[s] for s in active_slots)
        active = float(share)
        mass = rational(article["corrected_g"])
        if "net_loss_g" in article:
            # Recompute within-cell mole ratios too. Changing only the loading
            # would preserve the original feed's melting curve after selective loss.
            weights = [float(retained[k]*mass) if k in active_slots else 0. for k in amounts]
            source["conditional_retention"] = {r["slot"]: r["retained_input_fraction"]
                                               for r in weighing["article"]["retained"]
                                               if "retained_input_fraction" in r}
        params["rho_kg_m3"] = float(mass)/(1000*model["area_m2"]*params["thickness_m"])
        check(positive(params["rho_kg_m3"]), "invalid mass per article volume")
        source.update(basis="whole-finished-article", article_source=weighing["article"]["source"],
                      retention_sources={s["slot"]: s["retention_source"] for s in weighing["article"]["retained"]},
                      retained_pcm=model, article=article, active_mass_g=str(share*mass))
    order = params.pop("front_to_back", None)
    locations = [("article", cells, 1.)]
    if order is not None:
        packages = {slot["name"]: slot["package"] for slot in record["slots"]}
        by_name = {packages[group[0]]: cell for group, cell in zip(groups, cells, strict=True)}
        check(isinstance(order, list) and len(order) == len(cells) == len(by_name) > 1
              and set(order) == by_name.keys(), "need each isolated premix exactly once, front to back")
        locations = []
        for name in order:
            cell = by_name[name]
            fraction = fsum(weights[j] for _, indices in cell for j in indices)/fsum(weights)
            locations.append((name, [cell], fraction))
    stack = [(name, fraction, blend_curve(region, weights, species, params["initial_K"], params["hot_K"],
                                         active, grid, activity)) for name, region, fraction in locations]
    source.update(active_mass_fraction=active, grid_K=grid,
                  model="ideal with first-melt jumps" if activity is None else "sampled "+activity["model"])
    if activity is not None and activity["model"] == "regular":
        source.update(solid_model="regular", interactions=activity)
    return dict(stack=stack, **params), source


def blend(record, cards, test, weighing=None, activity=None):
    params, source = blend_input(record, cards, test, weighing, activity)
    return dict(**heating(**params), **source)


def inside(value, bounds, unit):
    lo, hi = interval(bounds, unit)
    check(lo <= value <= hi, "selection outside reported support")
    return value


def check_reaction(gas, reaction, escaped):
    """Replay the PU-CONV-1 allocation at one point. No allocation follows from gas loss alone."""
    receipt = gas["generation_receipt"]
    bounds = m["unique"]((row["name"], row["quantity"]) for row in receipt["inputs"])
    water, other, nco = (inside(rational(reaction[k+"_eq"]), bounds[k], "eq")
                         for k in ("water_demand", "nonwater_demand", "supplied_nco"))
    extent = inside(rational(reaction["water_extent_mol"]), gas["water_extent"], "mol")
    retention = inside(rational(reaction["retained_fraction"]), gas["retained_co2_fraction"]["quantity"], "1")
    reacted = min(water+other, nco)
    generated = extent*rational("44.009")
    retained = generated*retention
    check(receipt["authority"] == "unadmitted" and receipt["convention"]["id"] == "PU-CONV-1"
          and receipt["output"] == gas["generated_co2"]
          and all(bounds[k] == gas[k] for k in ("nonwater_demand", "supplied_nco"))
          and gas["water_reaction"] == "exhaust-limiting-reagent" and gas["loss_model"] == "co2-only"
          and min(water, other, nco) >= 0 and 0 <= retention <= 1 and 0 <= 2*extent <= water
          and 0 <= reacted-2*extent <= other
          and rational(reaction["reacted_nonwater_eq"]) == reacted-2*extent
          and rational(reaction["remaining_nco_eq"]) == nco-reacted
          and rational(reaction["generated_co2_g"]) == inside(generated, gas["generated_co2"], "g")
          and rational(reaction["retained_co2_g"]) == inside(retained, gas["retained_co2"], "g")
          and rational(reaction["escaped_co2_g"]) == generated-retained == escaped,
          "inconsistent reaction allocation or gas balance")


def check_projection(row, unit, masses, heats, denominators):
    """Check outer and attained bounds over the whole segment with rational arithmetic."""
    m0, m1 = masses
    h0, h1 = heats
    d0, d1 = denominators
    check(min(d0, d1) > 0, "nonpositive segment denominator")
    curvature = (m1-m0)*(h1-h0)

    def residual(bound):
        # D is positive, so the sign of M(t) H(t) - bound D(t) decides the
        # inequality even when the optimum of the ratio is irrational.
        left, right = m0*h0-bound*d0, m1*h1-bound*d1
        values = [left, right]
        if curvature:
            slope = right-left-curvature
            t = -slope/(2*curvature)
            if 0 < t < 1:
                values.append(left+t*(slope+t*curvature))
        return min(values), max(values)

    lo, hi = interval(row["bounds"], unit)
    inner_lo, inner_hi = interval(row["attained"], unit)
    check(residual(lo)[0] >= 0 and residual(hi)[1] <= 0, "segment range excludes feasible heat")
    for value in (inner_lo, inner_hi):
        low, high = residual(value)
        check(low <= 0 <= high, "unattainable joint melting heat")
    gap = max(inner_lo-lo, hi-inner_hi)
    method = ("linear-fractional-endpoints" if not curvature else
              "quadratic-stationary-point" if d0 == d1 else "rational-interval-subdivision")
    n = row["subdivisions"]
    check(row["method"] == method and type(n) is int and 1 <= n <= 65536
          and (method == "rational-interval-subdivision" or (n == 1 and gap == 0))
          and gap == rational(row["residual_gap"])
          and row["status"] == ("Conservative" if gap else "Exact"), "inconsistent melting enclosure")


def segment_heat(report, feed, capsule, escaped, share):
    """Replay one declared segment exactly. Projected energy bounds cannot select a state."""
    foam = report["foam"]
    latent, scan = foam["latent_budget"], report["melting_dsc"]
    support, segment = foam["composition"]["joint_support"], latent["joint_segment"]
    selected = report["selected_realization"].get("melting_segment")
    check(foam["point"] is None and isinstance(selected, dict) and isinstance(segment, dict)
          and segment["support_kind"] == "closed-line-segment" and segment["law"] is None
          and segment["authority"] == "unadmitted" and isinstance(segment["source"], str)
          and segment["source"].strip() and len(segment["source"].encode()) <= 512
          and selected["source"] == segment["source"], "expected one sourced joint melting selection")
    card = latent["card"]
    check(all(card[k] == scan[k] for k in ("revision", "declared_tier", "scan_rate_k_per_min", "thermal_history"))
          and card["cycle"] == scan["cycle_index"] and card["source"] == scan["enthalpy"]["source"],
          "different joint melting scan")
    t = rational(selected["coordinate"])
    heat = rational(selected["enthalpy_j_per_g_core"])
    check(0 <= t <= 1, "joint melting coordinate outside segment")
    start, end = segment["start"], segment["end"]
    for key, bounds, unit, value in (
        ("escaped_co2_g", support["escaped_co2_mass"], "g", escaped),
        ("core_share", support["capsule_core_share"], "1", share),
        ("enthalpy_j_per_g_core", card["enthalpy"], "J/g-core", heat),
    ):
        a, b = (inside(rational(row[key]), bounds, unit) for row in (start, end))
        check(a + t*(b-a) == value, "inconsistent joint melting coordinate")
    gas = interval(support["escaped_co2_mass"], "g")
    shares = interval(support["capsule_core_share"], "1")
    heats = interval(card["enthalpy"], "J/g-core")
    original = tuple(capsule*s*h for s, h in zip(shares, heats))
    check(0 <= gas[0] and gas[1] <= feed-capsule and 0 <= shares[0] <= shares[1] <= 1 and heats[0] > 0
          and original == interval(latent["total_batch"], "J")
          == interval(report["thermal_inventory"]["original_full_melting_capacity"], "J")
          and feed-max(rational(row["escaped_co2_g"]) for row in (start, end))
          == rational(segment["denominator_lower_g"]), "inconsistent original melting support")
    core = [capsule*rational(row["core_share"]) for row in (start, end)]
    energy = [rational(row["enthalpy_j_per_g_core"]) for row in (start, end)]
    mass = [feed-rational(row["escaped_co2_g"]) for row in (start, end)]
    check_projection(segment["total_batch"], "J", core, energy, (1, 1))
    check_projection(segment["per_final_mass"], "J/g-final-article", core, energy, mass)
    return heat


def recipe_inventory(report, link):
    """Reconstruct a conditional foam point from the embedded recipe, with no weighing or sample law."""
    foam, binding, selected = report["foam"], report["binding"], report["selected_realization"]
    bound, composition, point = foam["bound_pu"], foam["composition"], foam["point"]
    design = bound["design"]
    doc = design["recipe_document"]
    slot, formulation = binding["capsule_slot"], binding["formulation_id"]
    check(all(item["ok"] is True and item["authority"] == "unadmitted"
              for item in (report, foam, bound, design, doc))
          and doc["admitted"] is False and doc["input"]["source_documents_verified"] is False
          and design["grants"] == [] and design["physical_batch"]["weighed"] is False
          and report["capsule_state"]["conserved_core_is_a_model_assumption"] is True
          and selected["original_supports_retained"] is True
          and selected["uncertainty_propagated_through_thermal_history"] is False
          and foam["schema"] == "fchem.foam.v1" and doc["schema"] == "fchem.recipe.report.v1"
          and link["recipe_blake3"] == doc["input"]["document_blake3"]
          and isinstance(selected["source"], str) and selected["source"].strip()
          and doc["formulation_id"] == bound["expected_formulation"] == design["recipe"]["id"] == formulation
          and link["capsule_slot"] == slot == composition["capsule_slot"], "different recipe or foam binding")
    entries = m["unique"]((s["name"], s) for s in doc["slots"])
    ingredient = entries[slot]["ingredient"]
    model = m["unique"]((s["name"], s) for s in design["recipe"]["slots"])[slot]
    check(model["role"] == "pcm-capsule" and model["ingredient"]["kind"] == "pcm-subassembly"
          and model["ingredient"]["core_mass_fraction"] == ingredient["subassembly"]["core_mass_fraction"],
          "different modeled capsule")
    scale = rational(design["physical_batch"]["grams_per_entry_unit"])
    masses = {k: rational(v["commanded_amount"]["value"])*scale for k, v in entries.items()}
    feed, capsule = sum(masses.values()), masses[slot]
    check(scale > 0 and min(masses.values()) >= 0 and composition["basis"] == "final-after-co2"
          and all(v["commanded_amount"]["unit"] == doc["entry_basis"]["amount_unit"] for v in entries.values())
          and feed == rational(composition["feed_mass_g"]) == rational(bound["batch_mass_g"])
          == rational(design["physical_batch"]["mass_g"])
          and masses == {k: rational(v) for k, v in bound["slot_masses_g"].items()}
          and capsule == rational(composition["capsule_mass_g"]) and ingredient["kind"] == "pcm-subassembly"
          and link["capsule_id"] == binding["capsule_id"] == ingredient["id"], "inconsistent commanded batch")
    support = composition["joint_support"]
    escaped = inside(rational(selected["escaped_co2_mass_g"]), support["escaped_co2_mass"], "g")
    share = inside(rational(selected["capsule_core_share"]), support["capsule_core_share"], "1")
    inside(escaped, foam["gas"]["escaped_co2"], "g")
    inside(share, ingredient["subassembly"]["core_mass_fraction"], "1")
    mass, core = feed-escaped, capsule*share
    parts = dict(core=core, shell=capsule-core, matrix=mass-capsule)
    check(support["law"] is None and 0 < core <= capsule <= mass <= feed
          and mass == rational(selected["final_mass_g"])
          and all(v == rational(selected[k+"_mass_g"]) for k, v in parts.items()),
          "inconsistent selected foam masses")
    if point is not None:
        check(escaped == rational(point["escaped_co2_g"]) and share == rational(point["capsule_core_share"])
              and mass == rational(point["final_mass_g"]) and capsule/mass == rational(point["capsule_fraction"])
              and all(v == rational(point[k+"_mass_g"]) and v/mass == rational(point[k+"_fraction"])
                      for k, v in parts.items()), "different foam and thermal selections")
        if "reaction" in point:
            check_reaction(foam["gas"], point["reaction"], escaped)
    latent, scan = foam["latent_budget"], report["melting_dsc"]
    check(latent["point"] is None and latent["authority"] == "unadmitted"
          and latent["core"] == scan["core"] and latent["card"]["branch"] == "melting"
          and model["ingredient"]["core"] == scan["core"]
          and latent["card"]["document_blake3"] == scan["document_blake3"]
          and latent["card"]["enthalpy"] == scan["enthalpy"]["quantity"], "different melting reference")
    if latent["joint_segment"] is not None:
        check(support["escaped_co2_mass"] == foam["gas"]["escaped_co2"]
              and support["capsule_core_share"] == ingredient["subassembly"]["core_mass_fraction"],
              "different joint parent supports")
        heat = segment_heat(report, feed, capsule, escaped, share)
        return mass, core, (heat, heat)
    check("melting_segment" not in selected, "missing joint melting support")
    return mass, core, interval(scan["enthalpy"]["quantity"], "J/g-core")


def selected_inventory(report):
    """Recompute the mass denominator at the single shared calibration point."""
    r, w = report["selected_realization"], report["weighing"]
    composition, original = report["composition"], report["original_inventory"]

    a = inside(rational(r["scale"]), w["scale"], "1")
    offset = inside(rational(r["offset_g"]), w["offset"], "g")
    article = inside(rational(r["indicated_article_g"]), w["indicated_article"], "g")*a + offset
    share = inside(rational(r["capsule_core_share"]), original["capsule_core_share"], "1")
    feed = {k: inside(rational(s["selected_g"]), s["indicated_support"], "g")*a + offset
            for k, s in r["feed_readings"].items()}
    core = feed[report["capsule_slot"]]*share
    check(r["uncertainty_propagated_through_thermal_history"] is False
          and a > 0 and 0 < share <= 1 and feed.keys() == composition["programmed_g"].keys()
          and min(feed.values()) >= 0 and 0 < core <= feed[report["capsule_slot"]] <= article <= sum(feed.values())
          and article == rational(r["article_mass_g"]) and core == rational(r["core_mass_g"])
          and sum(feed.values())-article == rational(composition["selected_net_loss_g"])
          and 1-feed[report["capsule_slot"]]/article == rational(composition["selected_remainder_fraction"]),
          "inconsistent joint feed, article or retained core")
    return article, core, feed


def melting_inventory(report, article, core, recipe, heats):
    selected = report["thermal_inventory" if recipe else "selected_inventory"]
    r = report["selected_realization"]
    key = "specific_sensible_capacity_j_per_g_k" if recipe else "sensible_j_per_g_k"
    cp = inside(rational(r[key]), report["specific_sensible_capacity"]["quantity"], "J/(g K)")
    dsc = report["melting_dsc"]
    full = tuple(core*h for h in heats)
    specific = tuple(h/article for h in full)
    check(cp > 0 and full[0] > 0 and dsc["branch"] == "melting"
          and full == interval(selected["selected_full_melting_capacity" if recipe else "full_melting"], "J")
          and specific == interval(selected["selected_full_melting_per_final_mass" if recipe
                                           else "full_melting_per_finished_mass"], "J/g-final-article")
          and (cp*article,)*2 == interval(selected["sensible_capacity"]["quantity"], "J/K")
          == interval(report["coupled"]["thermal_body"]["sensible_heat_capacity"]["quantity"], "J/K"),
          "inconsistent selected melting or sensible capacity")
    return tuple(map(float, specific))


def recovered_fraction(report, mass, specific, last, stage):
    shares = m["unique"]((s["name"], rational(s["melting_capacity_share"]))
                         for s in report["binding"]["class_melting_shares"])
    fractions = m["unique"]((s["name"], s["crystallized_fraction"]) for s in last["classes"])
    check(shares.keys() == fractions.keys() and sum(shares.values()) == 1 and min(shares.values()) >= 0
          and all(type(v) in (int, float) and 0 <= v <= 1 for v in fractions.values()),
          "inconsistent class shares or crystallized fractions")
    frac = fsum(float(s)*fractions[name] for name, s in shares.items())
    remaining = fsum(float(s)*(1-fractions[name]) for name, s in shares.items())
    cap = stage["next_melt_capacity"]
    check(stage["label"] == last["label"] and stage["elapsed_s"] == last["elapsed_s"], "different recharge stage")
    for part, share in (("available", frac), ("unrecharged", remaining)):
        for key, factor, unit in (("_total", mass, "J"), ("_per_final_mass", 1, "J/g-final-article")):
            row = cap[part+key]
            check(row["unit"] == unit and slab["nonnegative"](row["lo"]) and slab["nonnegative"](row["hi"])
                  and row["lo"] <= row["hi"] and all(
                isclose(row[k], factor*h*share, abs_tol=1e-9, rel_tol=1e-10)
                for k, h in zip(("lo", "hi"), specific)), "next-melt inventory does not close")
    residual = cap["capacity_balance_residual"]
    check(residual["unit"] == "J" and slab["real"](residual["lo"]) and slab["real"](residual["hi"])
          and residual["lo"] <= 0 <= residual["hi"], "inconsistent capacity balance residual")
    return frac


def prepare_reheat(report, test, after_stage):
    params = dict(test)
    coupled = report["coupled"]
    recipe = KIND[report["schema"]] == "recipe"
    check((recipe or KIND[report["schema"]] == "weighed-article") and report["ok"] is True
          and report["authority"] == "unadmitted" and report["source_documents_verified"] is False
          and all(r["admitted"] is False and r["grants"] == [] and r["model_status"] == "Estimated"
                  for r in (report, coupled)), "expected an unadmitted coupled recharge report")
    binding = "capsule_slot" if recipe else "weighing_record_blake3"
    link = {k: params.pop(k, None) for k in ("recipe_blake3", binding, "capsule_id")}
    check(all(isinstance(v, str) and v.strip() for v in link.values())
          and "weighing_record_blake3" not in params and "capsule_slot" not in params
          and all(m["digest"](v) for k, v in link.items() if k.endswith("_blake3")), "different article binding")
    if recipe:
        article, core, heats = recipe_inventory(report, link)
        feed, origin = None, "computed"
        link.update(formulation_id=report["binding"]["formulation_id"],
                    selected_realization=report["selected_realization"],
                    reaction=(report["foam"]["point"] or {}).get("reaction"))
        if "melting_segment" in report["selected_realization"]:
            link["joint_segment"] = report["foam"]["latent_budget"]["joint_segment"]
    else:
        check(all(v == report[k] for k, v in link.items()), "different article")
        article, core, feed = selected_inventory(report)
        check("melting_segment" not in report["selected_realization"], "unexpected foam selection")
        heats = interval(report["melting_dsc"]["enthalpy"]["quantity"], "J/g-core")
        origin = report["origin"]
    source = params.pop("heating_source")
    area, shape = params.pop("area_m2"), params.pop("melt_fraction")
    body = coupled["thermal_body"]
    onset, upper = interval(body["melting_onset"]["quantity"], "K")
    lo, hi = interval(body["temperature_domain"], "K")
    stages = coupled["stages"]
    check(isinstance(stages, list) and 1 <= len(stages) <= 64, "expected 1 to 64 coupled bath stages")
    index = -1
    if after_stage is not None:
        found = [i for i, s in enumerate(stages) if s["label"] == after_stage]
        check(isinstance(after_stage, str) and after_stage.strip() and len(found) == 1,
              "select one unique cooling stage label")
        index = found[0]
        link["after_stage"] = dict(label=after_stage, elapsed_s=stages[index]["elapsed_s"])
    initial = stages[index]["temperature_k"]
    check(isinstance(source, str) and source.strip() and positive(area) and positive(params["thickness_m"])
          and positive(initial) and lo <= initial <= hi and initial < onset == upper
          and all(s["temperature_k"] < onset for s in stages)
          and shape[0] == [float(onset), 0] and shape[-1][1] == 1,
          "need a sourced heating model and a normalized melting chart starting at the stated onset")
    slab["chart"](shape, 1., initial)
    specific = melting_inventory(report, article, core, recipe, heats)
    check(report["final_next_melt_capacity"] == report["stage_capacities"][-1]["next_melt_capacity"],
          "different final recharge stage")
    mass = float(article)
    fractions = [recovered_fraction(report, mass, specific, stage, capacity)
                 for stage, capacity in zip(stages, report["stage_capacities"], strict=True)]
    check_cooling(report, recipe)
    density = mass / (1000*area*params["thickness_m"])
    duty = {k: params.pop(k) for k in ("hot_K", "times_s", "step_s")}

    def at_stage(i=None):
        """Reuse one checked inventory. Materialize only the requested thermal state."""
        k = index if i is None else i
        start, frac = stages[k]["temperature_k"], fractions[k]
        cases = []
        for h in specific:
            curve = [[t, f*h*frac] for t, f in shape] if frac else []
            cases.append(article_layers(initial_K=start, rho_kg_m3=density, stack=[("article", 1., curve)], **params))
        details = dict(colour="Estimated", admitted=False, grants=[], **link, origin=origin,
                       heating_source=source, area_m2=area, article_mass_g=mass, full_J_g=specific,
                       recovered_fraction=frac)
        if "receiver" in stages[k]:
            details["receiver"] = stages[k]["receiver"]
        return details, dict(cases=cases, initial_K=start, **duty)

    return at_stage, feed, article


def common_recharge(report):
    """The weighing, material, class model and bath program must be shared across observations."""
    def without(data, key):
        return {k: v for k, v in data.items() if k != key}

    coupled = report["coupled"]
    common = {k: report[k] for k in ("origin", "formulation_id", "capsule_slot", "weighing", "binding",
                                     "melting_dsc", "crystallization_dsc", "specific_sensible_capacity",
                                     "original_inventory")}
    fields = ("label", "elapsed_s", "duration", "conductance")
    if report["schema"] in receiver["FINITE"]:
        common["receiver"] = report["finite_bath"]["bath"]
    else:
        fields += ("bath_temperature",)
    return dict(**common, programmed=report["composition"]["programmed_g"],
                indications={k: v["indicated_support"] for k, v in report["selected_realization"]["feed_readings"].items()},
                body=without(coupled["thermal_body"], "sensible_heat_capacity"),
                classes=[without(c, "full_crystallization_energy_j") for c in coupled["classes"]],
                controls=without(coupled["controls"], "maximum_work"),
                bath=[{k: s[k] for k in fields} for s in coupled["stages"]])


def check_cooling(report, recipe):
    """Check the selected cooling ledger separately from the next melting budget."""
    coupled, point = report["coupled"], report["selected_realization"]
    body, card = coupled["thermal_body"], report["crystallization_dsc"]
    lo, hi = interval(card["enthalpy"]["quantity"], "J/g-core")
    heat = rational(point["crystallization_enthalpy_j_per_g_core" if recipe else "crystallization_j_per_g_core"])
    full = heat*rational(point["core_mass_g"])
    inventory = report["thermal_inventory" if recipe else "selected_inventory"]
    check(coupled["initial_state"] == "fully-remelted" and coupled["physical_uncertainty_enclosure"] is False
          and card["branch"] == "crystallization" and card["core"] == report["melting_dsc"]["core"]
          and lo <= heat <= hi and full > 0
          and interval(coupled["crystallization_energy"]["quantity"], "J/specimen") == (full, full)
          and interval(inventory["crystallization_energy"]["quantity"], "J") == (full, full),
          "inconsistent crystallization input")
    weights = m["unique"]((c["name"], rational(c["crystallization_energy_share"])) for c in coupled["classes"])
    check(sum(weights.values()) == 1 and min(weights.values()) >= 0
          and all(rational(c["full_crystallization_energy_j"]) == full*weights[c["name"]]
                  for c in coupled["classes"]), "inconsistent crystallization shares")
    start, upper = interval(body["initial_temperature"]["quantity"], "K")
    low, high = interval(body["temperature_domain"], "K")
    check(0 < low <= start == upper <= high, "invalid starting temperature")
    capacity = float(interval(body["sensible_heat_capacity"]["quantity"], "J/K")[0])
    tolerance = coupled["controls"]["energy_tolerance_j"]
    check(positive(tolerance), "invalid cooling energy tolerance")
    previous = dict.fromkeys(weights, 0.)
    elapsed = 0
    for stage in coupled["stages"]:
        lo, hi = interval(stage["duration"]["quantity"], "s")
        elapsed += lo
        check(0 < lo == hi and rational(stage["elapsed_s"]) == elapsed, "different bath duration or elapsed time")
        temp = stage["temperature_k"]
        states = {c["name"]: c["crystallized_fraction"] for c in stage["classes"]}
        check(positive(temp) and low <= temp <= high and states.keys() == weights.keys()
              and all(previous[k] <= states[k] for k in weights), "inconsistent cooling history")
        previous = states
        fraction = fsum(float(w)*states[k] for k, w in weights.items())
        released = float(full)*fraction
        sensible = capacity*(temp-float(start))
        residual = stage["energy_residual_j"]
        check(slab["real"](residual) and abs(residual) <= tolerance, "cooling residual exceeds tolerance")
        for name, expected in (("crystallized_energy_fraction", fraction),
                               ("released_crystallization_energy_j", released),
                               ("sensible_energy_change_j", sensible),
                               ("boundary_heat_into_specimen_j", sensible-released-residual)):
            check(slab["real"](stage[name]) and isclose(stage[name], expected, rel_tol=1e-10, abs_tol=1e-8),
                  "inconsistent stage heat or temperature")


def check_stage_means(sample, rows):
    """Compare the native outward-rounded means with the supplied individual trajectories."""
    stages = sample["stage_means"]
    check(isinstance(stages, list) and len(stages) == len(rows[0]["report"]["coupled"]["stages"]),
          "incomplete counted stage means")
    for i, mean in enumerate(stages):
        traces = [r["report"]["coupled"]["stages"][i] for r in rows]
        capacities = [r["report"]["stage_capacities"][i]["next_melt_capacity"] for r in rows]
        stage = traces[0]
        check(mean["label"] == stage["label"] and mean["elapsed_s"] == stage["elapsed_s"],
              "different bath stage or elapsed time")
        if sample["schema"] in receiver["FINITE"]:
            receiver["check_means"](mean, rows, sample["count"], traces)
        for field, unit, key in (("temperature", "K", "temperature_k"),
                                 ("released_crystallization_energy", "J", "released_crystallization_energy_j"),
                                 ("available_total", "J", None),
                                 ("available_per_final_mass", "J/g-final-article", None)):
            span = mean[field]
            check(span["unit"] == unit and span["lo"] <= span["hi"], "wrong counted stage unit or interval")
            for side in ("lo", "hi"):
                values = [t[key] for t in traces] if key else [c[field][side] for c in capacities]
                check(all(map(slab["nonnegative"], values)) and slab["nonnegative"](span[side]),
                      "need finite nonnegative stage quantities")
                value = fsum(r["count"]/sample["count"]*x for r, x in zip(rows, values, strict=True))
                check(isclose(value, span[side], abs_tol=1e-9, rel_tol=1e-10), "inconsistent counted stage mean")


def prepare_counted(sample, test, after_stage):
    """Bind the entire Rust sample before beginning any new heating solve."""
    identifier = runpy.run_path(str(Path(__file__).with_name("joint.py")))["identifier"]
    records = sample["observations"]
    check(sample["ok"] is True and sample["authority"] == "unadmitted" and sample["admitted"] is False
          and sample["model_status"] == "Estimated" and sample["grants"] == []
          and sample["scope"] == "declared finite sample only" and identifier(sample["source"])
          and isinstance(records, list) and type(sample["distinct"]) is int
          and 1 <= len(records) == sample["distinct"] <= 64, "expected a counted recharge sample")
    distinct = m["unique"]((r["source"], r) for r in records)
    check(all(identifier(k) and k != "modeled-window-extreme" and type(r["count"]) is int
              and 1 <= r["count"] <= 2**32-1 for k, r in distinct.items())
          and type(sample["count"]) is int and sum(r["count"] for r in records) == sample["count"],
          "invalid counted recharge labels or counts")
    rows = [distinct[k] for k in sorted(distinct)]
    common = common_recharge(rows[0]["report"])
    slot = sample["capsule_slot"]
    limit = sample["maximum_work"]
    check(type(limit) is int and limit > 0, "invalid recharge work allowance")
    used = 0
    feed_share = article_share = 0
    prepared = []
    for row in rows:
        r = row["report"]
        coupled = r["coupled"]
        check(KIND[r["schema"]] == "weighed-article"
              and r["selected_realization"]["source"] == row["source"] and r["capsule_slot"] == slot
              and common_recharge(r) == common, "different weighing, observation or recharge program")
        remaining = coupled["controls"]["maximum_work"]
        cost = coupled["stages"][-1]["numerical_diagnostics"]["work_evaluations"]
        check(type(remaining) is int and remaining == limit-used and type(cost) is int and 0 < cost <= remaining,
              "inconsistent shared recharge work")
        used += cost
        at_stage, feed, article = prepare_reheat(r, test, after_stage)
        feed_share += row["count"]*feed[slot]/sum(feed.values())
        article_share += row["count"]*feed[slot]/article
        prepared.append((row["source"], row["count"], at_stage))
    means = sample["mean_capsule_fraction"]
    check(type(sample["work_evaluations"]) is int and sample["work_evaluations"] == used,
          "inconsistent cumulative recharge work")
    check(feed_share/sample["count"] == rational(means["feed"])
          and article_share/sample["count"] == rational(means["finished"]), "inconsistent capsule fraction means")
    check_stage_means(sample, rows)
    return prepared


def check_sample_cost(test, cases, probe, factors):
    """Charge two DSC endpoints and their common control on every requested grid."""
    times, step, cells = test["times_s"], test["step_s"], test["cells"]
    sensor = probe["cells"] if probe is not None else 0
    check(type(cells) is int and 1 <= cells and max(cells, sensor)*max(factors) <= 1024 and positive(step)
          and 2 <= len(times) and cases*len(times)*len(factors) <= 10000 and all(map(slab["nonnegative"], times))
          and times[0] == 0 and all(a < b for a, b in pairwise(times)), "check counted heating grid")
    work = cell_steps = 0
    for factor in factors:
        dt = step/factor
        check(positive(dt), "unresolved heating step")
        steps = sum(max(1, ceil((b-a)/dt)) for a, b in pairwise(times))
        work += cases*steps
        cell_steps += cases*steps*(cells+sensor)*factor
    check(work <= 300000 and cell_steps <= 40000000, "reduce the counted heating grid")


def counted_reheat(report, test, probe, rows):
    means = []
    for i, side in enumerate(("lo", "hi")):
        histories = [r["report"]["scenarios"][i]["history"] for r in rows]
        history = []
        for states in zip(*histories, strict=True):
            mean = dict(time_s=states[0]["time_s"])
            pairs = list(zip(rows, states, strict=True))
            if probe is not None:
                for field in ("probe_center_K", "probe_mean_K", "sensible_control_probe_mean_K"):
                    mean[field] = fsum(r["count"]/report["count"]*s[field] for r, s in pairs)
            energy = ("front_J_m2", "sensible_control_front_J_m2", "incremental_front_J_m2", "transition_J_m2")
            if "control_rear_J_m2" in states[0]:
                energy += ("rear_J_m2", "sensible_J_m2", "control_sensible_J_m2", "control_rear_J_m2",
                           "incremental_sensible_J_m2", "incremental_rear_J_m2")
            for field in energy:
                mean[field] = fsum(r["count"]/report["count"]*s[field] for r, s in pairs)
                if field in ("incremental_front_J_m2", "transition_J_m2"):
                    mean[field.removesuffix("_m2")+"_g_finished"] = fsum(
                        r["count"]/report["count"]*s[field]*test["area_m2"]/r["report"]["article_mass_g"]
                        for r, s in pairs)
            history.append(mean)
        means.append(dict(melting_endpoint=side, history=history))
    return dict(colour="Estimated", admitted=False, grants=[], scope=report["scope"], source=report["source"],
                count=report["count"], distinct=len(rows), observations=rows, scenario_means=means)


def compare_heat(base, fine):
    """A mean can hide a missed transition in one article. Compare before aggregation."""
    changes = []
    for side, left, right in zip(("lo", "hi"), base["scenarios"], fine["scenarios"], strict=True):
        pairs = list(zip(left["history"], right["history"], strict=True))
        check(all(a["time_s"] == b["time_s"] for a, b in pairs), "unaligned exposure grids")
        flips = [dict(time_s=a["time_s"], base_J_m2=a["transition_J_m2"], refined_J_m2=b["transition_J_m2"])
                 for a, b in pairs if (a["transition_J_m2"] > 0) != (b["transition_J_m2"] > 0)]
        changes.append(dict(
            melting_endpoint=side, transition_changes=flips,
            max_transition_delta_J_m2=max(abs(a["transition_J_m2"]-b["transition_J_m2"]) for a, b in pairs),
            max_gain_delta_J_m2=max(abs(a["incremental_front_J_m2"]-b["incremental_front_J_m2"]) for a, b in pairs)))
    return changes


def joint_decision(checks):
    """A definite miss settles a conjunction, even with a temperature on a latent jump."""
    outcomes = set(checks)
    return False if False in outcomes else None if None in outcomes else True


def contact_decision(rows, floor):
    cases = []
    for row in rows:
        for side, model in zip(("lo", "hi"), row["report"]["scenarios"], strict=True):
            window = model["operating_window"]
            end = model["history"][-1]
            gain = float(end["incremental_front_J_m2"])
            checks = dict(melt=window["meets_melt"], recovery=window["meets_recovery"], gain=gain > floor)
            cases.append(dict(source=row["source"], count=row["count"], melting_endpoint=side,
                              recovered_fraction=window["recovered_fraction"],
                              melt_fraction_at_limit=window["melt_fraction_at_limit"],
                              incremental_front_J_m2=gain, transition_J_m2=end["transition_J_m2"],
                              checks=checks, meets_targets=joint_decision(checks.values())))
            if "receiver" in row["report"]:
                cases[-1]["receiver"] = row["report"]["receiver"]
    return dict(cases=cases, meets_targets=joint_decision(c["meets_targets"] for c in cases))


def select_rest(stages, factors, evaluate, floor):
    """Check all stages in time order. Neither surface gain nor window coverage has to be monotone."""
    labels = [stage["label"] for stage in stages]
    check(all(isinstance(k, str) and k.strip() for k in labels) and len(set(labels)) == len(labels),
          "rest search needs distinct nonempty bath labels")
    results = []
    first = None
    for i, stage in enumerate(stages):
        grids = [dict(factor=f, **contact_decision(evaluate(f, i), floor)) for f in factors]
        meets = joint_decision(g["meets_targets"] for g in grids)
        key = dict(label=stage["label"], elapsed_s=stage["elapsed_s"])
        if first is None and meets is True:
            first = key
        results.append(dict(**key, grids=grids, meets_targets=meets))
    return dict(earliest_tested=first, stages=results)


def prepare_histories(report, test, after_stage=None):
    """Validate every bath and observation before either kind of heating calculation."""
    report = receiver["view"](report, m)
    if KIND[report["schema"]] == "counted-article":
        prepared = prepare_counted(report, test, after_stage)
        return prepared, report["observations"][0]["report"]["coupled"]["stages"], report
    at_stage, _, _ = prepare_reheat(report, test, after_stage)
    return [(report["selected_realization"]["source"], 1, at_stage)], report["coupled"]["stages"], report


def recharge(report, test, probe=None, refine_by=None, *, margin_K=None, targets=None, after_stage=None, support=None,
             select_above=None):
    search = select_above is not None
    check(not search or (slab["nonnegative"](select_above) and targets is not None and after_stage is None),
          "rest search requires a nonnegative heat gain floor, window targets and no fixed stage")
    if support is not None:
        check(isinstance(support, dict) and support.keys() == {"temperature_K", "resistance_m2K_W", "source"}
              and positive(support["temperature_K"]) and slab["nonnegative"](support["resistance_m2K_W"])
              and isinstance(support["source"], str) and support["source"].strip(), "check the rear support properties")
    check(margin_K is None or slab["nonnegative"](margin_K), "supply a nonnegative heat-transfer margin in K")
    check(targets is None or (margin_K is not None and isinstance(targets, (tuple, list)) and len(targets) == 2
                              and all(slab["nonnegative"](x) and x <= 1 for x in targets)),
          "window targets require --window-margin-K and two fractions in [0,1]")
    if probe is not None:
        fields = {"cells", "k_W_mK", "thickness_m", "cp_J_kgK", "rho_kg_m3", "source"}
        check(isinstance(probe, dict) and probe.keys() == fields and type(probe["cells"]) is int
              and 1 <= probe["cells"] <= 1024 and isinstance(probe["source"], str) and probe["source"].strip()
              and all(positive(probe[k]) for k in fields-{"cells", "source"}), "check the finite probe properties")
    check(refine_by is None or (type(refine_by) is int and 2 <= refine_by <= 4), "use --refine-by 2, 3 or 4")
    prepared, stages, report = prepare_histories(report, test, after_stage)
    counted = KIND[report["schema"]] == "counted-article"
    factors = [1] if refine_by is None else [1, refine_by]
    if counted or refine_by is not None or search:
        solves = 3*len(prepared)*(len(stages) if search else 1)
        check_sample_cost(test, solves, probe, factors)

    def evaluate(factor, stage=None):
        sensor = dict(probe, cells=probe["cells"]*factor) if probe else None
        rows = []
        for source, count, materialize in prepared:
            info, args = materialize(stage)
            if factor != 1:
                cases = [[dict(p, cells=p["cells"]*factor) for p in layers] for layers in args["cases"]]
                args = dict(args, cases=cases, step_s=args["step_s"]/factor)
            window = None if margin_K is None else (test["melt_fraction"], info["recovered_fraction"], margin_K, targets)
            row = dict(**info, scenarios=heat_cases(**args, probe=sensor, window=window, support=support))
            rows.append(dict(source=source, count=count, report=row))
        return rows

    if search:
        evidence = select_rest(stages, factors, evaluate, select_above)
        return dict(colour="Estimated", admitted=False, grants=[], scope="tested bath endpoints only",
                    test=test, probe=probe, support=support, window_margin_K=margin_K,
                    minimum_melt_fraction=targets[0], minimum_recovered_fraction=targets[1],
                    gain_above_J_m2=select_above, **evidence)

    def summarize(rows):
        result = counted_reheat(report, test, probe, rows) if counted else rows[0]["report"]
        if counted and after_stage is not None:
            result["after_stage"] = rows[0]["report"]["after_stage"]
        return result

    rows = evaluate(1)
    base = summarize(rows)
    if refine_by is not None:
        refined = evaluate(refine_by)
        differences = [dict(source=a["source"], scenarios=compare_heat(a["report"], b["report"]))
                       for a, b in zip(rows, refined, strict=True)]
        base["refinement"] = dict(factor=refine_by, report=summarize(refined), differences=differences)
    return base


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    modes = cli.add_subparsers(dest="mode", required=True)
    b = modes.add_parser("blend")
    b.add_argument("recipe")
    b.add_argument("cards")
    b.add_argument("test")
    b.add_argument("--weighed", help="Individual weighing report, or - for stdin")
    b.add_argument("--activity")
    r = modes.add_parser("recharge")
    r.add_argument("report", help="Recipe, single or counted recharge against a prescribed or finite bath, or -")
    r.add_argument("test")
    r.add_argument("--probe", help="Use an insulated finite probe initially at hot_K instead of a fixed face")
    r.add_argument("--support", help="JSON with rear temperature_K, resistance_m2K_W and source (default insulated)")
    r.add_argument("--refine-by", type=int, help="Repeat with 2, 3 or 4 times the cells and time resolution")
    r.add_argument("--after-stage", help="Begin heating after this cooling stage label (default: last stage)")
    r.add_argument("--select-rest-above-J-m2", type=float, dest="select_above", metavar="GAIN",
                   help="Find the first bath meeting both window targets and strictly exceeding this end gain everywhere")
    r.add_argument("--window-margin-K", type=float, help="Read the melt chart below the hottest resolved pad face")
    r.add_argument("--window-targets", type=float, nargs=2, metavar=("MIN_MELT", "MIN_RECOVERY"),
                   help="Compare two declared fractions separately, with --window-margin-K")
    d = modes.add_parser("duty", help="Bound a constant flux after each listed bath (requires Bun)")
    d.add_argument("report", help="Prescribed or finite bath recharge JSON, or - for stdin")
    d.add_argument("test", help="Heating JSON. hot_K is the source ceiling, the last time is the duration")
    d.add_argument("flux", help="Positive constant inward flux in W/m²")
    d.add_argument("--flux-step", help="Check positive controller steps up to the request, in W/m²")
    d.add_argument("--scan-targets", action="store_true",
                   help="Which values of the shared melting heat could settle the request at fixed recovery?")
    d.add_argument("--check", help="Recompute and compare a previous duty answer, or - for stdin")
    args = cli.parse_args()
    try:
        issued = runpy.run_path(str(Path(__file__).with_name("issued.py")))["issued"]
        if args.mode == "blend":
            result = blend(issued(read(args.recipe), "recipe"), read(args.cards), read(args.test),
                           issued(m["read_observations"](args.weighed), "weighed"), read_optional(args.activity))
        elif args.mode == "duty":
            check(args.report != "-" or args.check != "-", "read only one document from stdin")
            solver = runpy.run_path(str(Path(__file__).with_name("reheat_duty.py")))
            report = issued(m["read_observations"](args.report), "recharge")
            check(args.test != "-", "supply the heating document as a file")
            test = solver["read_settings"](args.test, m["unique"])
            saved = solver["read_settings"](args.check, m["unique"])
            _, _, view = prepare_histories(report, test)
            result = solver["solve"](view, test, args.flux, args.flux_step, saved,
                                     original=report, scan_targets=args.scan_targets)
        else:
            report = issued(m["read_observations"](args.report), "recharge")
            result = recharge(report, read(args.test), read_optional(args.probe),
                              refine_by=args.refine_by, margin_K=args.window_margin_K, targets=args.window_targets,
                              after_stage=args.after_stage, support=read_optional(args.support),
                              select_above=args.select_above)
        print(json.dumps(result, allow_nan=False))
        if "refusal" in result:
            raise SystemExit(2)
    except (OSError, ArithmeticError, KeyError, TypeError, IndexError, AttributeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check the issued report and matched recipe or balance selection. Measure heating "
                                     "enthalpy, conductivity and contact resistance for this specimen.")))
        raise SystemExit(2) from err


if __name__ == "__main__":
    main()
