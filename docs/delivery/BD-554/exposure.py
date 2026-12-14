"""Drive a one-sided heating experiment from an issued blend or recharged article."""
import argparse
import json
from math import ceil, fsum, isclose
from pathlib import Path
import runpy

slab = runpy.run_path(str(Path(__file__).with_name("slab.py")))
m = slab["common"]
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
    check(positive(hot_K) and hot_K > initial_K, "expected a warmer face")
    layers = article_layers(initial_K, thickness_m, k_W_mK, cells, resistance_before, rho_kg_m3, cp_J_kgK, stack)
    forcing = [[t, hot_K, initial_K] for t in times_s]
    sensible = slab["simulate"]([dict(layer, melt=None) for layer in layers], forcing, step_s)
    model = slab["simulate"](layers, forcing, step_s)
    for r, control in zip(model["history"], sensible["history"], strict=True):
        r["sensible_control_front_J_m2"] = control["front_J_m2"]
        r["incremental_front_J_m2"] = r["front_J_m2"] - control["front_J_m2"]
    return dict(**model, layers=layers, hot_K=hot_K, step_s=step_s)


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
    if active_slots is None:
        active = params.pop("active_mass_fraction")
    else:
        # A selected article can include a matrix and unassigned loss. Only
        # explicitly retained active slots supply transition heat.
        model = params.pop("retained_pcm")
        article = weighing["balance_point"]["article"]
        retained = {s["slot"]: rational(s["fraction"]) for s in article["retained"]}
        check(active_slots <= retained.keys() and positive(params["thickness_m"]),
              "require full retention for each active slot and a positive thickness")
        share = sum(retained[s] for s in active_slots)
        active = float(share)
        mass = rational(article["corrected_g"])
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
    source["masses_g" if active_slots is None else "dispensed_masses_g"] = dict(zip(amounts, weights))
    source.update(active_mass_fraction=active, grid_K=grid,
                  model="ideal with first-melt jumps" if activity is None else "sampled "+activity["model"])
    if activity is not None and activity["model"] == "regular":
        source.update(solid_model="regular", interactions=activity)
    return dict(stack=stack, **params), source


def blend(record, cards, test, weighing=None, activity=None):
    params, source = blend_input(record, cards, test, weighing, activity)
    return dict(**heating(**params), **source)


def selected_inventory(report):
    """Recompute the mass denominator at the single shared calibration point."""
    r, w = report["selected_realization"], report["weighing"]
    composition, original = report["composition"], report["original_inventory"]

    def inside(value, bounds, unit):
        lo, hi = interval(bounds, unit)
        check(lo <= value <= hi, "selection outside reported support")
        return value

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
    selected = report["selected_inventory"]
    cp = inside(rational(r["sensible_j_per_g_k"]), report["specific_sensible_capacity"]["quantity"], "J/(g K)")
    dsc = report["melting_dsc"]
    full = tuple(core*h for h in interval(dsc["enthalpy"]["quantity"], "J/g-core"))
    specific = tuple(h/article for h in full)
    check(cp > 0 and full[0] > 0 and dsc["branch"] == "melting"
          and full == interval(selected["full_melting"], "J")
          and specific == interval(selected["full_melting_per_finished_mass"], "J/g-final-article")
          and (cp*article,)*2 == interval(selected["sensible_capacity"]["quantity"], "J/K")
          == interval(report["coupled"]["thermal_body"]["sensible_heat_capacity"]["quantity"], "J/K"),
          "inconsistent selected melting or sensible capacity")
    return float(article), tuple(map(float, specific))


def recovered_fraction(report, mass, specific):
    coupled = report["coupled"]
    last = coupled["stages"][-1]
    shares = m["unique"]((s["name"], rational(s["melting_capacity_share"]))
                         for s in report["binding"]["class_melting_shares"])
    fractions = m["unique"]((s["name"], s["crystallized_fraction"]) for s in last["classes"])
    check(shares.keys() == fractions.keys() and sum(shares.values()) == 1 and min(shares.values()) >= 0
          and all(type(v) in (int, float) and 0 <= v <= 1 for v in fractions.values()),
          "inconsistent class shares or crystallized fractions")
    frac = fsum(float(s)*fractions[name] for name, s in shares.items())
    cap, stage = report["final_next_melt_capacity"], report["stage_capacities"][-1]
    check(stage["label"] == last["label"] and stage["elapsed_s"] == last["elapsed_s"]
          and cap == stage["next_melt_capacity"], "different final recharge stage")
    for field, factor, unit in (("available_total", mass, "J"), ("available_per_final_mass", 1, "J/g-final-article")):
        row = cap[field]
        check(row["unit"] == unit and row["lo"] <= row["hi"] and all(
            isclose(row[k], factor*h*frac, abs_tol=1e-9, rel_tol=1e-10)
            for k, h in zip(("lo", "hi"), specific)), "next-melt inventory does not close")
    return frac


def recharge(report, test):
    params = dict(test)
    coupled = report["coupled"]
    check(report["schema"] == "fchem.weighed-article-coupled-recharge.v1" and report["ok"] is True
          and all(r["admitted"] is False and r["grants"] == [] and r["model_status"] == "Estimated"
                  for r in (report, coupled)), "expected an unadmitted coupled recharge report")
    link = {k: params.pop(k) for k in ("recipe_blake3", "weighing_record_blake3", "capsule_id")}
    check(all(isinstance(v, str) and v.strip() and v == report[k] for k, v in link.items())
          and all(len(v) == 64 and all(c in "0123456789abcdef" for c in v)
                  for k, v in link.items() if k.endswith("_blake3")), "different article")
    source = params.pop("heating_source")
    area, shape = params.pop("area_m2"), params.pop("melt_fraction")
    body = coupled["thermal_body"]
    onset, upper = interval(body["melting_onset"]["quantity"], "K")
    lo, hi = interval(body["temperature_domain"], "K")
    initial = coupled["stages"][-1]["temperature_k"]
    check(isinstance(source, str) and source.strip() and positive(area) and positive(params["thickness_m"])
          and positive(initial) and lo <= initial <= hi and initial < onset == upper
          and shape[0] == [float(onset), 0] and shape[-1][1] == 1,
          "need a sourced heating model and a normalized melting chart starting at the stated onset")
    slab["chart"](shape, 1., initial)
    mass, specific = selected_inventory(report)
    frac = recovered_fraction(report, mass, specific)
    density = mass / (1000*area*params["thickness_m"])
    endpoints = []
    for h in specific:
        curve = [[t, f*h*frac] for t, f in shape] if frac else []
        endpoints.append(heating(initial_K=initial, rho_kg_m3=density, stack=[("article", 1., curve)], **params))
    return dict(colour="Estimated", admitted=False, grants=[], **link, origin=report["origin"],
                heating_source=source, area_m2=area, article_mass_g=mass, full_J_g=specific,
                recovered_fraction=frac, scenarios=endpoints)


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
    r.add_argument("report")
    r.add_argument("test")
    args = cli.parse_args()
    try:
        if args.mode == "blend":
            result = blend(read(args.recipe), read(args.cards), read(args.test),
                           m["read_observations"](args.weighed), read_optional(args.activity))
        else:
            result = recharge(read(args.report), read(args.test))
        print(json.dumps(result, allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, IndexError, AttributeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check the issued report and matched balance selection. Measure heating "
                                     "enthalpy, conductivity and contact resistance for this specimen.")))
        raise SystemExit(2) from err


if __name__ == "__main__":
    main()
