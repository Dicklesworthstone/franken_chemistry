"""Conditional finite contact of published foam specimens and their unfilled controls."""
import argparse
import json
import runpy
import subprocess
from copy import deepcopy
from itertools import groupby
from math import fsum, isclose, isfinite, sqrt
from pathlib import Path

HERE = Path(__file__).resolve().parent
cycles = runpy.run_path(str(HERE/"cycles.py"))
check, positive = cycles["check"], cycles["positive"]

PE = "fchem-pcm-polym13121987"
PU = "fchem-pcm-ma11101896"
PAIRS = {"PW05": (PE, "P05"), "PW1": (PE, "P1"), "PUF-PCM5.0": (PU, "PUF")}


def inventory():
    """Reuse the full FW-50 seal, rights, provenance and journey checks."""
    return runpy.run_path(str(HERE.parent/"FW-50"/"inspect_anchors.py"))["inventory"]()


def select_pack(report, name):
    source, = (s for s in report["sources"] if s["pack"] == name)
    check(source["journey"] == "J-A-01" and report["grants"] == [], "expected a J-A publication extract")
    rows = cycles["ex"]["m"]["unique"](((r["specimen"], r["property"]), r) for r in source["rows"])
    evidence = {k: v for k, v in source.items() if k != "rows"}
    return rows, dict(evidence, seal=report["seal"], scope=report["scope"], inputs={})


def properties(rows, evidence, specimen):
    """Only join properties on the exact specimen name. No cross-foam imputation."""
    used = evidence["inputs"].setdefault(specimen, [])

    def take(prop, unit, method=None, observation=None):
        row = rows.get((specimen, prop))
        check(row is not None and row["unit"] == unit and row["model"] is None
              and (method is None or row["method"] == method)
              and (observation is None or row["observation"] == observation)
              and not isinstance(row["value"], bool) and positive(float(row["value"])),
              f"missing or incompatible {prop} for {specimen}")
        used.append(row)
        return float(row["value"])

    return take


def material(rows, evidence, specimen, initial_K, thickness_m, cells):
    take = properties(rows, evidence, specimen)
    pe = evidence["pack"] == PE
    k = take("thermal_conductivity_tps" if pe else "thermal_conductivity_kd2pro", "m*kg*s^-3*K^-1")
    cp = take("specific_heat_capacity_dsc_sapphire" if pe else "specific_heat_capacity_sensible", "m^2*s^-2*K^-1")
    layer = dict(name="article", initial_K=initial_K, thickness_m=thickness_m, cells=cells,
                 rho_kg_m3=take("bulk_density", "m^-3*kg"), k_W_mK=k, cp_J_kgK=cp)
    return layer, take


def triangular_chart(low, peak, high, heat, segments=16):
    """Integrate a triangular excess heat capacity through the three DSC temperatures."""
    check(low < peak < high, "inconsistent onset, peak and end temperatures")
    rise = (peak-low)/(high-low)
    left = [[low+(peak-low)*i/segments, heat*rise*(i/segments)**2] for i in range(segments)]
    right = [[high-(high-peak)*i/segments, heat*(1-(1-rise)*(i/segments)**2)]
             for i in reversed(range(segments))]
    return [*left, [peak, heat*rise], *right]


def materials(report, specimen, thickness_m, cells, hot_K, protocol, relaxation, freeze_shift_K):
    check(specimen in PAIRS and isinstance(relaxation, dict), "select a paired foam and state relaxation assumptions")
    check(positive(thickness_m) and type(cells) is int and 1 <= cells <= 1024, "invalid article thickness or grid")
    name, foil = PAIRS[specimen]
    rows, evidence = select_pack(report, name)
    initial = protocol["ambient_K"]
    check(positive(initial) and positive(hot_K) and initial < hot_K, "expected a warmer probe")
    check("strain" not in protocol and "loaded_k_W_mK" not in protocol,
          "use zero strain or --compression without overriding strain or conductivity")
    layer, take = material(rows, evidence, specimen, initial, thickness_m, cells)
    plain, _ = material(rows, evidence, foil, initial, thickness_m, cells)
    if name == PE:
        # Table 5 fresh material only. The similarly labelled leakage checkpoint
        # in Table 6 and the higher-temperature polymer peaks are different data.
        check(freeze_shift_K is None, "use the paired cooling temperature for this specimen")
        melt = take("paraffin_melting_temperature_dsc", "K")
        freeze = take("paraffin_crystallization_temperature_dsc", "K")
        heat = take("paraffin_melting_enthalpy_dsc", "m^2*s^-2")/1000
        release = take("paraffin_crystallization_enthalpy_dsc", "m^2*s^-2")/1000
        check(295 <= initial < freeze < melt and hot_K <= 340, "use a cold start in the paraffin-only window")
        layer.update(melt=[[melt, 0.], [melt, heat]], freeze=[[freeze, 0.], [freeze, heat]])
        model = dict(shape="fresh paraffin peaks as isothermal jumps", cooling_minus_melting_J_g=release-heat)
    else:
        check(cycles["nonnegative"](freeze_shift_K), "supply an assumed cooling shift for the heating-only scan")
        low, peak, high = (take("melting_"+key+"_temperature_dsc", "K") for key in ("onset", "peak", "end"))
        heat = take("latent_heat_melting_dsc", "m^2*s^-2")/1000
        check(288.15 <= initial < low and hot_K <= 303.15 and freeze_shift_K < low,
              "start solid below onset and stay in the heating scan window")
        curve = triangular_chart(low, peak, high, heat)
        layer.update(melt=curve, freeze=[[t-freeze_shift_K, q] for t, q in curve])
        model = dict(shape="triangular excess heat capacity", assumed_freeze_shift_K=freeze_shift_K)
    # Both DSC heats are per mass of composite. Use one reversible energy
    # budget and expose the cooling mismatch rather than creating net heat.
    layer.update(initial_J_g=0., relaxation=relaxation)
    return layer, plain, foil, model, evidence


def compression_model(report, evidence, specimen, foil, pressure, assumptions):
    """Use only the common measured stress range, even for a mixed article."""
    if assumptions is None:
        return None
    check(evidence["pack"] == PU, "need paired PU compression measurements for both grades")
    check(isinstance(assumptions, dict) and assumptions.keys() == {"curve", "sharing", "transport", "source"}
          and assumptions["curve"] in ("secant", "rational")
          and assumptions["sharing"] in ("equal_stress", "equal_strain")
          and assumptions["transport"] in ("fixed_k", "fixed_diffusivity")
          and isinstance(assumptions["source"], str) and assumptions["source"].strip(),
          "specify the compression curve, load sharing, transport and assumptions source")
    rows, _ = select_pack(report, PU)

    def grade(name):
        take = properties(rows, evidence, name)
        # The PU pack ties both compression rows to the density observation in Table 3.
        origin = rows[name, "bulk_density"]["observation"]
        check(isinstance(origin, str) and origin, "missing compression observation")
        stress = take("compressive_stress_10pct", "m^-1*kg*s^-2", "uniaxial_compression_foam", origin)
        check(positive(pressure) and pressure <= stress,
              f"need positive pressure at most {stress:g} Pa for {name} or an extended stress curve")
        # Normalized stress y = g*x/(1+(g-1)*x), x = strain/0.1.
        # The secant needs no modulus. The rational curve uses it as initial slope.
        g = 1.
        if assumptions["curve"] == "rational":
            modulus = take("compressive_young_modulus", "m^-1*kg*s^-2", "uniaxial_compression_foam", origin)
            g = .1*modulus/stress
        r = pressure/stress
        strain = .1*(r/(g*(1-r)+r))
        check(positive(g) and positive(strain) and strain <= .1, "unresolved compression curve")
        return {"specimen": name, "stress_10pct_Pa": stress, "slope_ratio": g, "strain": strain}

    return {"assumptions": assumptions, "pressure_Pa": pressure, "filled": grade(specimen), "plain": grade(foil)}


def shared_strain(model, a, b):
    """Invert the area-weighted stress at common strain between the pure solutions."""
    filled, plain = model["filled"], model["plain"]

    def stress(grade, strain):
        x, g = strain/.1, grade["slope_ratio"]
        return grade["stress_10pct_Pa"]*(g*x/(1-x+g*x))

    lo, hi = sorted((filled["strain"], plain["strain"]))
    for _ in range(56):
        mid = (lo+hi)/2
        if a*stress(filled, mid)+b*stress(plain, mid) < model["pressure_Pa"]:
            lo = mid
        else:
            hi = mid
    return (lo+hi)/2


def conductivity(a, b, ka, kb, mixing):
    if a == 0 or b == 0:
        return ka if a else kb
    return a*ka+b*kb if mixing == "parallel" else 1/(a/ka+b/kb)


def compressed(model, layers, profile, parts, mixing, filled, plain):
    """Keep each region's mass and energy chart. Only geometry and transport change."""
    strain, k = {}, {}
    assumptions = model["assumptions"]
    for layer, (amount, _) in zip(layers, groupby(profile), strict=True):
        a, b = amount/parts, (parts-amount)/parts
        ea, eb = model["filled"]["strain"], model["plain"]["strain"]
        if a and b and assumptions["sharing"] == "equal_strain":
            ea = eb = shared_strain(model, a, b)
        name = layer["name"]
        strain[name] = a*ea+b*eb
        # Recompute volume fractions after differential compression. Mass fractions
        # for cp and latent heat stay exactly as in the relaxed stack.
        va, vb = a*(1-ea), b*(1-eb)
        ka, kb = filled["k_W_mK"], plain["k_W_mK"]
        if assumptions["transport"] == "fixed_diffusivity":
            ka, kb = ka/(1-ea), kb/(1-eb)
        k[name] = conductivity(va/(va+vb), vb/(va+vb), ka, kb, mixing)
    depth = fsum(p["thickness_m"]*(1-strain[p["name"]]) for p in layers)
    return {"strain": strain, "loaded_k_W_mK": k, "loaded_thickness_m": depth}


def conditions(protocol, layers, load):
    if load is None:
        return dict(protocol, strain=0., loaded_k_W_mK={p["name"]: p["k_W_mK"] for p in layers})
    return dict(protocol, strain=load["strain"], loaded_k_W_mK=load["loaded_k_W_mK"])


def simulate(report, specimen, *, thickness_m, cells, hot_K, times_s, step_s, protocol, relaxation,
             freeze_shift_K=None, compression=None):
    layer, plain, foil, model, evidence = materials(report, specimen, thickness_m, cells, hot_K,
                                                    protocol, relaxation, freeze_shift_K)

    mechanics = compression_model(report, evidence, specimen, foil, protocol["pressure_Pa"], compression)
    filled_load = plain_load = None
    if mechanics is not None:
        filled_load = compressed(mechanics, [layer], [1], 1, "series", layer, plain)
        plain_load = compressed(mechanics, [plain], [0], 1, "series", layer, plain)
    result = cycles["compare"]([layer], hot_K, times_s, step_s, conditions(protocol, [layer], filled_load))
    reference = cycles["history"]([plain], hot_K, times_s, step_s, **conditions(protocol, [plain], plain_load))
    if mechanics is not None:
        result.update(compression=mechanics, load=filled_load, foil_load=plain_load)
    for trial, baseline in zip(result["sessions"], reference, strict=True):
        for v, b in zip(trial["contact"], baseline["contact"], strict=True):
            v["foil_front_J_m2"] = b["front_J_m2"]
            v["minus_foil_front_J_m2"] = v["front_J_m2"]-b["front_J_m2"]
    result.update(specimen=specimen, foil=foil, foil_layer=plain, phase_model=model, evidence=evidence)
    return result


def freezing_times(law, freezing):
    _, default, _ = cycles["slab"]["relaxation_times"](law)
    rates = [default] if freezing is None else freezing
    check(isinstance(rates, (tuple, list)) and 1 <= len(rates) <= 16
          and all(map(cycles["nonnegative"], rates)) and len(set(rates)) == len(rates),
          "need distinct nonnegative freezing times")
    return sorted(rates)


def recovery(report, specimen, test, rests, freezing=None, minimum_gain=0., retain_fraction=0., compression=None,
             *, minimum_transition=None, recharge_fraction=None, refine_by=None):
    """Shortest sampled rest with an advantage over the unfilled foil on every use and rate."""
    protocol, law = test["protocol"], test["relaxation"]
    rates = freezing_times(law, freezing)
    targets = cycles["phase_targets"](minimum_transition, recharge_fraction)
    times, uses = test["times_s"], protocol["cycles"]
    check(cycles["nonnegative"](retain_fraction) and retain_fraction <= 1, "require a fraction from zero to one")
    check(type(uses) is int and 2 <= uses <= 20 and positive(protocol["rest_s"])
          and 2 <= len(times) <= 500 and cycles["nonnegative"](minimum_gain),
          "supply at least two uses, a valid rest schedule and a nonnegative heat target")
    check(isinstance(rests, (tuple, list)) and 1 <= len(rests) <= 64 and all(map(positive, rests))
          and len(set(rests)) == len(rests), "need distinct positive rest times")
    grids = cycles["resolution_grids"](test, protocol, refine_by)
    # One filled history per rate. The sensible, instantaneous and unfilled controls
    # each need a separate history per rest but none depends on the freezing time.
    cycles["check_grid_cost"](grids, rests, outputs=len(rates), solves=len(rates)+3,
                              message="reduce the recovery grid")

    def evaluate(article, duty):
        return _recovery_grid(report, specimen, dict(article, protocol=duty), rests, rates, minimum_gain,
                              retain_fraction, compression, targets, compare_grids=refine_by is not None)

    base = evaluate(*grids[0])
    if refine_by is not None:
        fine = evaluate(*grids[1])
        compare_rates(base, fine, rates)
        base["refinement"] = dict(factor=refine_by, **fine)
    return base


def compare_rates(base, fine, rates):
    """Pair each assumed time with itself. The scenarios have no occurrence weights."""
    def outcomes(row):
        histories = row["histories"]
        passed = {h["freeze_s"]: h["meets_targets"] for h in histories}
        check(len(histories) == len(rates) and passed.keys() == set(rates), "align freezing times on both grids")
        check(all(passed.values()) == row["meets_targets"], "inconsistent recovery results across freezing times")
        return passed

    fine["shortest_on_both_s"] = None
    for a, b in zip(base["schedules"], fine["schedules"], strict=True):
        check(a["rest_s"] == b["rest_s"], "align rest times on both grids")
        x, y = outcomes(a), outcomes(b)
        b["changed_freeze_s"] = [tau for tau in rates if x[tau] != y[tau]]
        if a["meets_targets"] and b["meets_targets"] and fine["shortest_on_both_s"] is None:
            fine["shortest_on_both_s"] = b["rest_s"]


def _recovery_grid(report, specimen, test, rests, rates, minimum_gain, retain_fraction, compression, targets,
                   *, compare_grids):
    protocol, law, times = test["protocol"], test["relaxation"], test["times_s"]
    schedules = []
    for rest in sorted(rests):
        histories, scores, retained = [], [], []
        phases = {}
        params = dict(test, protocol=dict(protocol, rest_s=rest), relaxation=dict(law, freeze_s=rates[0]))
        run = simulate(report, specimen, compression=compression, **params)
        layer, = run["layers"]
        for tau in rates:
            sessions = run["sessions"]
            if tau != rates[0]:
                filled = dict(layer, relaxation=dict(law, freeze_s=tau))
                sessions = cycles["history"]([filled], run["hot_K"], times, run["step_s"], **run["protocol"])
            rows = []
            heat_pass = True
            for use, (session, reference) in enumerate(zip(sessions, run["sessions"], strict=True), 1):
                end = session["contact"][-1]
                controls = reference["contact"][-1]
                heat, foil = end["front_J_m2"], controls["foil_front_J_m2"]
                row = dict(front_J_m2=float(heat), foil_front_J_m2=float(foil),
                           minus_foil_front_J_m2=float(heat-foil),
                           incremental_front_J_m2=float(heat-controls["sensible_control_front_J_m2"]),
                           instant_control_front_J_m2=float(controls["instant_control_front_J_m2"]))
                check(not end["cell_scale_unresolved"] and all(map(isfinite, row.values())),
                      "need a resolved finite contact endpoint")
                rows.append(row)
                first_heat = rows[0]["front_J_m2"]
                check(first_heat > 0, "need positive first-contact heat for the recovery fraction")
                fraction = row["front_J_m2"]/first_heat
                check(isfinite(fraction), "nonfinite recovery fraction")
                scores.append((row["minus_foil_front_J_m2"], tau, use))
                retained.append((fraction, tau, use))
                heat_pass &= row["minus_foil_front_J_m2"] > minimum_gain and fraction >= retain_fraction
            history = dict(freeze_s=tau, contacts=rows)
            if compare_grids:
                history["meets_targets"] = heat_pass
            if targets is not None:
                phases[tau] = cycles["phase_history"](sessions)
                history["phase_by_use"] = phases[tau]
            histories.append(history)
        value, freeze, weakest = min(scores)
        fraction, slow, use = min(retained)
        row = dict(rest_s=rest, minimum_minus_foil_J_m2=value, limiting_freeze_s=freeze,
                   limiting_use=weakest, minimum_fraction_of_first=fraction,
                   fraction_limiting_freeze_s=slow, fraction_limiting_use=use,
                   meets_targets=value > minimum_gain and fraction >= retain_fraction, histories=histories)
        if targets is not None:
            row["phase"], phase_pass = cycles["phase_score"](phases, targets, "freeze_s")
            row["meets_heat_targets"] = row["meets_targets"]
            row["meets_targets"] = row["meets_heat_targets"] and row["phase"]["meets_targets"]
            if compare_grids:
                for history in histories:
                    history["meets_targets"] &= phase_pass[history["freeze_s"]]
        schedules.append(row)
    # No interpolation or assumption that every longer rest succeeds.
    first = next((r["rest_s"] for r in schedules if r["meets_targets"]), None)
    advantage = next((r["rest_s"] for r in schedules if r["minimum_minus_foil_J_m2"] > minimum_gain), None)
    details = {k: run[k] for k in ("compression", "load", "foil_load") if k in run}
    if targets is not None:
        details["phase_targets"] = targets
    return dict(colour="Estimated", admitted=False, grants=[], specimen=specimen, foil=run["foil"], **details,
                evidence=run["evidence"], phase_model=run["phase_model"], base_test=test,
                target_J_m2=minimum_gain, retain_fraction=retain_fraction, schedules=schedules,
                shortest_for_gain_alone_s=advantage, shortest_sampled_rest_s=first)


def foam_stack(loaded, plain, profile, parts, mixing, interface, freeze_s):
    """Equal-depth bins contain volume parts of the two published composites."""
    check(type(parts) is int and parts > 0 and profile and all(type(x) is int and 0 <= x <= parts for x in profile)
          and mixing in ("parallel", "series") and loaded["cells"] % len(profile) == 0
          and cycles["nonnegative"](interface) and cycles["nonnegative"](freeze_s),
          "check the bulk law, depth grid, interface and freezing assumptions")
    layers = []
    for i, (amount, group) in enumerate(groupby(profile)):
        count = sum(1 for _ in group)
        # Heat capacity and DSC curves are per mass. Conductivity mixes by volume.
        a = amount/parts
        b = (parts-amount)/parts
        ra, rb = a*loaded["rho_kg_m3"], b*plain["rho_kg_m3"]
        density = ra+rb
        ka, kb = loaded["k_W_mK"], plain["k_W_mK"]
        k = conductivity(a, b, ka, kb, mixing)
        layer = dict(name=f"region-{i}", initial_K=loaded["initial_K"],
                     cells=(loaded["cells"]//len(profile))*count,
                     thickness_m=loaded["thickness_m"]*(count/len(profile)),
                     rho_kg_m3=density, k_W_mK=k, resistance_before=interface if i else 0.,
                     cp_J_kgK=(ra*loaded["cp_J_kgK"]+rb*plain["cp_J_kgK"])/density)
        if amount:
            for branch in ("melt", "freeze"):
                layer[branch] = [[t, (ra/density)*q] for t, q in loaded[branch]]
            layer.update(initial_J_g=0., relaxation=dict(loaded["relaxation"], freeze_s=freeze_s))
        layers.append(layer)
    return layers


def layout_inventory(layers):
    masses = [p["rho_kg_m3"] * p["thickness_m"] for p in layers]
    return dict(mass_kg_m2=fsum(masses), thickness_m=fsum(p["thickness_m"] for p in layers),
                sensible_J_m2K=fsum(m*p["cp_J_kgK"] for m, p in zip(masses, layers, strict=True)),
                latent_J_m2=fsum(1000*m*p["melt"][-1][1] for m, p in zip(masses, layers, strict=True)
                                  if "melt" in p))


def layout_contacts(layers, test, inventory, load=None, *, record_probe=False):
    return _layout_sweep(layers, test, inventory, load, record_probe, None)[0]


def _layout_sweep(layers, test, inventory, load, record_probe, faces):
    actual = layout_inventory(layers)
    check(all(isclose(actual[k], expected, rel_tol=1e-12) for k, expected in inventory.items()),
          "layout changed material inventory")
    histories = cycles["surface_histories"](layers, test["hot_K"], test["times_s"], test["step_s"], faces,
                                            record_probe=record_probe, **conditions(test["protocol"], layers, load))
    return [_contact_rows(history, test, layers, record_probe) for history in histories]


def _contact_rows(history, test, layers, record_probe):
    contacts = list(cycles["energy_rows"](history))
    if record_probe:
        for row, session in zip(contacts, history, strict=True):
            rest = session["after_rest"]
            # The initial condition is discontinuous. Keep only positive-time readings,
            # including the resolution flag that determines their eligibility.
            fields = ("time_s", "probe_center_K", "probe_mean_K", "probe_face_K", "article_face_K",
                      "front_W_m2", "front_J_m2", "remaining_chart_J_m2", "probe_supply_J_m2")
            row["trace"] = [{**{k: float(v[k]) for k in fields}, "cell_scale_unresolved": v["cell_scale_unresolved"]}
                            for v in session["contact"][1:]]
            # Rest restores the original face and its transport properties.
            face = layers[0]
            alpha = face["k_W_mK"]/(face["rho_kg_m3"]*face["cp_J_kgK"])
            rest_s = test["protocol"]["rest_s"]
            row.update(rest_s=rest_s, after_rest_face_K=float(rest["article_face_K"]),
                       rest_unresolved=bool(rest_s <= 1 or sqrt(alpha*rest_s) <= test["protocol"]["cell_size_m"]))
    return contacts


def layout_histories(report, specimen, test, design, freezing, compression, *, record_probe):
    """Share the same duty, bulk law and control without ranking measurement scenarios."""
    required = {"cells", "thickness_m", "hot_K", "times_s", "step_s", "protocol", "relaxation"}
    check(test.keys() in (required, required | {"freeze_shift_K"}), "check published foam test fields")
    fields = {"parts", "uniform", "profiles", "interface_m2K_W", "source"}
    check(design.keys() in (fields, fields | {"face_resistance_m2K_W"})
          and isinstance(design["source"], str) and design["source"].strip(), "supply layout assumptions and source")
    parts, uniform, profiles = (design[k] for k in ("parts", "uniform", "profiles"))
    check(type(parts) is int and type(uniform) is int and 0 < uniform < parts <= 1000000
          and isinstance(profiles, dict) and 1 <= len(profiles) <= 32, "check layout fractions and count")
    faces = design.get("face_resistance_m2K_W", dict.fromkeys(profiles, test["protocol"]["contact_resistance"]))
    check(isinstance(faces, dict) and faces.keys() == profiles.keys()
          and all(map(cycles["nonnegative"], faces.values())),
          "give one nonnegative probe contact resistance per named profile")
    cells = test["cells"]
    check(type(cells) is int and 1 <= cells <= 1024, "invalid article grid")
    seen = set()
    bins = None
    for name, values in profiles.items():
        check(isinstance(name, str) and name.strip() and name != "uniform" and isinstance(values, list)
              and 2 <= len(values) <= 31 and cells % len(values) == 0
              and (bins is None or len(values) == bins), "need equal bins dividing the grid and distinct named designs")
        bins = len(values)
        identity = (tuple(values), faces[name] if record_probe else None)
        check(all(type(x) is int and 0 <= x <= parts for x in values)
              and sum(values) == bins*uniform and len(set(values)) > 1 and identity not in seen,
              "duplicate, uniform or unequal inventory profile")
        seen.add(identity)
    interfaces = design["interface_m2K_W"]
    check(isinstance(interfaces, list) and 1 <= len(interfaces) <= 16 and 0 in interfaces
          and all(map(cycles["nonnegative"], interfaces)) and len(set(interfaces)) == len(interfaces),
          "give distinct nonnegative interface resistances including zero")
    law, protocol, times = test["relaxation"], test["protocol"], test["times_s"]
    # Surface composition can change probe contact at fixed nominal pressure.
    # The original protocol always describes the uniform reference.
    groups = {}
    for name, values in profiles.items():
        groups.setdefault(tuple(values), []).append(name)
    rates = freezing_times(law, freezing)
    uses = protocol["cycles"]
    check(type(uses) is int and 2 <= uses <= 20 and type(protocol["probe"]["cells"]) is int
          and 2 <= len(times) <= 500, "check repeat count, probe grid and time points")
    steps = cycles["step_count"](times, test["step_s"], protocol["rest_s"], protocol["rest_step_s"])
    # A stack of unmixed slabs has no local mixing law. Run its physics once,
    # but still compare it against both uniform controls and count both outputs.
    pure = {name for name, values in profiles.items() if all(x in (0, parts) for x in values)}
    comparisons = uses*2*len(rates)*(1+len(interfaces)*len(profiles))
    work = steps*(comparisons - uses*len(rates)*len(interfaces)*len(pure))
    check(comparisons*len(times) <= 10000 and work <= 300000
          and work*(cells+protocol["probe"]["cells"]) <= 40000000, "reduce the layout grid")
    loaded, plain, foil, model, evidence = materials(report, specimen, test["thickness_m"], cells,
                                                    test["hot_K"], protocol, law, test.get("freeze_shift_K"))
    mechanics = compression_model(report, evidence, specimen, foil, protocol["pressure_Pa"], compression)
    baseline = [uniform]*bins
    # Establish the common budget from the unblended quantities, independently of the mixing code.
    depth = test["thickness_m"]
    a = depth*loaded["rho_kg_m3"]*(uniform/parts)
    b = depth*plain["rho_kg_m3"]*((parts-uniform)/parts)
    budget = dict(mass_kg_m2=a+b, thickness_m=depth, sensible_J_m2K=a*loaded["cp_J_kgK"]+b*plain["cp_J_kgK"],
                  latent_J_m2=1000*a*loaded["melt"][-1][1])

    def trials(values, mixing, resistance, tau, surface=None):
        layers = foam_stack(loaded, plain, values, parts, mixing, resistance, tau)
        load = None if mechanics is None else compressed(mechanics, layers, values, parts, mixing, loaded, plain)
        contacts = _layout_sweep(layers, test, budget, load, record_probe, surface)
        return [dict(contacts=row, load=deepcopy(load)) if load is not None else dict(contacts=row)
                for row in contacts]

    controls, unmixed = [], {}
    options = {name: [] for name in profiles}
    for mixing in ("series", "parallel"):
        for tau in rates:
            control, = trials(baseline, mixing, 0., tau)
            controls.append(dict(mixing=mixing, freeze_s=tau, **control))
            for names in groups.values():
                first = names[0]
                for resistance in sorted(interfaces):
                    key = (first, resistance, tau)
                    if key in unmixed:
                        cases = unmixed[key]
                    else:
                        cases = trials(profiles[first], mixing, resistance, tau, [faces[name] for name in names])
                        if first in pure:
                            unmixed[key] = cases
                    for name, case in zip(names, cases, strict=True):
                        options[name].append(dict(uniform_index=len(controls)-1, interface_m2K_W=resistance, **case))
    out = {"colour": "Estimated", "admitted": False, "grants": [], "specimen": specimen, "foil": foil,
           "evidence": evidence, "phase_model": model, "base_test": test, "layout": design,
           "inventory": budget, "uniform": controls}
    return out, options, mechanics


def layouts(report, specimen, test, design, freezing=None, compression=None):
    """Compare every design to the uniform control under exactly the same duty and bulk law."""
    out, options, mechanics = layout_histories(report, specimen, test, design, freezing, compression,
                                               record_probe=False)

    def worst(rows, key):
        deltas = []
        for index, trial in enumerate(rows):
            matched = out["uniform"][trial["uniform_index"]]["contacts"]
            for use, (v, w) in enumerate(zip(trial["contacts"], matched, strict=True), 1):
                deltas.append((v[key]-w[key], index, use))
        value, index, use = min(deltas)
        return dict(difference_J_m2=value, case_index=index, use=use)

    designs = {name: dict(cases=rows, worst_contact=worst(rows, "front_J_m2"),
                          worst_available_after_rest=worst(rows, "after_rest_available_J_m2"))
               for name, rows in options.items()}
    scores = {name: row["worst_contact"]["difference_J_m2"] for name, row in designs.items()}
    scores["uniform"] = 0.
    choice = min(scores, key=lambda name: (-scores[name], name != "uniform", name))
    out.update(designs=designs, choice_by_minimum_paired_heat=choice)
    if mechanics is not None:
        out["compression"] = mechanics
    return out


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("specimen", help="PW05, PW1 or PUF-PCM5.0")
    cli.add_argument("test", help="JSON with geometry, probe history and phase assumptions")
    cli.add_argument("--rest-grid-s", nargs="+", type=float, help="compare these constant rests between uses")
    cli.add_argument("--freeze-grid-s", nargs="+", type=float, help="test each assumed freezing time at every rest")
    cli.add_argument("--minimum-gain-J-m2", type=float, help="require strictly more than this gain over the foil")
    cycles["add_recovery_options"](cli)
    cli.add_argument("--layout", help="compare volume profiles with a uniform article of equal inventory")
    cli.add_argument("--compression", help="JSON assumptions for reversible compression of the paired PU foams")
    args = cli.parse_args()
    try:
        test = cycles["read"](args.test)
        compression = cycles["read_optional"](args.compression)
        check("compression" not in test, "supply the compression model only through --compression")
        check((args.minimum_transition_J_m2 is None and args.recharge_fraction is None and args.refine_by is None)
              or (args.rest_grid_s is not None and args.layout is None),
              "supply --rest-grid-s without --layout for transition targets or refinement")
        if args.layout is not None:
            check(args.rest_grid_s is None and args.minimum_gain_J_m2 is None and args.retain_fraction is None,
                  "compare layouts at a fixed duty without recovery search options")
            result = layouts(inventory(), args.specimen, test, cycles["read"](args.layout), args.freeze_grid_s,
                             compression)
        elif args.rest_grid_s is None:
            check(args.freeze_grid_s is None and args.minimum_gain_J_m2 is None and args.retain_fraction is None,
                  "supply --rest-grid-s")
            result = simulate(inventory(), args.specimen, compression=compression, **test)
        else:
            target = 0. if args.minimum_gain_J_m2 is None else args.minimum_gain_J_m2
            retain = 0. if args.retain_fraction is None else args.retain_fraction
            result = recovery(inventory(), args.specimen, test, args.rest_grid_s, args.freeze_grid_s, target, retain,
                              compression, minimum_transition=args.minimum_transition_J_m2,
                              recharge_fraction=args.recharge_fraction, refine_by=args.refine_by)
        print(json.dumps(result, allow_nan=False))
    except (OSError, ImportError, subprocess.SubprocessError, ArithmeticError, KeyError, TypeError,
            IndexError, AttributeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check the pinned specimen, scan range and initial phase. Measure both "
                                     "transition branches, time constants, bulk conductivity and contact and "
                                     "interface resistances for the proposed article. For compression measure "
                                     "stress versus strain, recovery and conductivity under the proposed load.")))
        raise SystemExit(2) from err
