"""Exposed two-cell design comparison. Requires the 2014 and 2019 sources outside Git."""
import json
from itertools import product
from math import exp
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from witness import HERE, OLD, check_digest, chord_window, model, recipe
from mask import extract, read
from phase_replay import data
from score import application, observations
from thermal import estimate
from thermal_history import assay_window


SCALES = (None, 0, 1, 2, 3, 4, 6, 10)
PRESSURE = 94600


def scenario(lo, hi):
    if lo is None:
        return {}
    return dict(solid_model="regular_lattices",
                solid_interaction_J_mol={"high": [k*model.R*305.15 for k in (lo, hi)]})


def inputs():
    if not __debug__:
        raise ValueError("Replay with assertions enabled")
    cards, _, grams = recipe()
    reader = model.mw["read"]
    check_digest(HERE/"challenge.json", "23c53b5585b9ac00dcc44c2d25ce6ee880d90372241dce64fd74f81728d60dc5")
    old = reader(HERE/"challenge.json")
    assert old["route"]["original"]["grams"] == grams
    pair = reader(OLD/"routes.json")["split"]["species"]
    command = dict(recipe=reader(HERE/"split-report.json"), packages=["A","B"])
    args = dict(pair=pair, hot_K=315.15, read_K=305.15, guard_K=1, separation_K=4, hot_s=60, exchange_g_s=1,
                molar_masses_g_mol={k: c.g_mol for k,c in zip(pair, cards, strict=True)},
                phases={k: data(vars(c), None, PRESSURE) for k,c in zip(pair, cards, strict=True)},
                source="2019 pure inputs, negligible pressure shift. Assumed exchange and solid interactions.")
    doc, digest = read("2014")
    groups = {g["nPureOrMixtureDataNumber"]: g for g in doc["PureOrMixtureData"]}
    study = extract("2014")
    assert digest == study["sha256"]
    for idx in (19, 20):
        g = groups[idx]
        assert [p["RegNum"]["nOrgNum"] for p in g["PhaseID"] if p["ePhase"] == "Crystal"] == [[1,4][idx-19]]
        c, = g["Constraint"]
        assert c["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
        assert c["nConstraintValue"]*1000 == PRESSURE
        for row in g["NumValues"]:
            p, = row["PropertyValue"]
            assert p["CombinedUncertainty"]["nCombExpandUncertValue"] == .7
    obs = observations({"2014":study})
    assert {r["group"] for r in obs.values() if r["ids"] == [1,4] and r["x"] is not None} == {19,20}
    constraint = dict(first_mass_window=chord_window(cards, 304.15),
                      source="Exposed 2014 branches, 31 C with reported temperature uncertainty added")
    return old, command, args, constraint, obs


def design_request():
    _, command, args, constraint, _ = inputs()
    return dict(operation="phase_design",
                inputs=dict(args, **command, **scenario(2,10), increment_g=.001, additional_window=constraint))


def clearing(point):
    lo, hi = point["liquidus_interval_K"]
    assert hi-lo < 1e-7
    return dict(x_acid=point["x_first"], last_C=hi-273.15)


def compare(result, obs, observed_window):
    states = {key: clearing(point) for key, point in zip(("A","B","pooled"),
              result["intact"]+result["pooled"]["points"], strict=True)}
    response = result["partial"]
    case = result["windows"]["conservative"]
    contact = case.get("contact")
    row = dict(hot=result["hot_path"]["status"], pooled=result["pooled"]["status"],
               pooled_C=states["pooled"]["last_C"], partial=response.get("status", "refused"),
               entry_g_s=contact["entry_g_s"] if contact else None, blocking_lattice=result["blocking_lattice"])
    if "refusal" in response:
        row["cause"] = response["cause"]
    else:
        for i, point in enumerate(response["points"]):
            states[f"after_{i}"] = clearing(point)
        row["partial_C"] = [states[f"after_{i}"]["last_C"] for i in range(2)]
        if contact:
            ws = case["first_mass_window"]
            span = [max(ws[0], observed_window[0]), min(ws[1], observed_window[1])]
            mixed = response["exchange"]["mixed_g"]
            if span[0] < span[1]:
                row["simulated_B"] = {}
                for loss in (0, .1):
                    assay = dict(fraction=mixed[1][0]/sum(mixed[1]), error=.003, unrecovered_g=loss)
                    decision = assay_window(mixed, span, [None,assay], 0., "simulated recovered B only")
                    row["simulated_B"][str(loss)] = decision["status"]
    interp = application(states, obs)
    if "unresolved" in interp:
        row["unresolved"] = interp
    else:
        rows = interp["cells"]
        row.update(max_error_K=max(abs(v["error_K"]) for v in rows.values()),
                   within_2K=interp["accurate"], interpolated_pool_screen=interp["screen"],
                   largest_width=max(v["width"] for v in rows.values()))
        if "partial_C" in row:
            low = min(rows[k]["interp_C"] for k in ("A","B"))
            high = max(rows[k]["interp_C"] for k in ("pooled","after_0","after_1"))
            row["interpolated_clearance_K"] = min(low-33, 31-high, low-high-4)
            row["widened_clearance_K"] = min(low-33-.7, 31-high-.7, low-high-4-1.4)
    return row


def grid(grams, solution, seconds):
    """Directly propagate both concentrations at the analytical threshold and proposed rate."""
    a, b = [r[0]/sum(r) for r in grams]
    lo, hi = solution["first_mass_window"]
    assert a < lo < hi < b and sum(map(sum, grams)) == 100
    rate = solution["continuous"]["contact"]["entry_g_s"]

    def clearance(m, k):
        pool = ((100-m)*a+m*b)/100
        decay = exp(-seconds*k*(1/m+1/(100-m)))
        return min(pool+(a-pool)*decay-lo, hi-pool-(b-pool)*decay)

    best = sum(solution["continuous"]["grams"][1])
    assert abs(clearance(best,rate)) < 1e-12
    scores = [clearance(i/2,rate) for i in range(1,200)]
    assert max(scores) < 1e-12
    return dict(checked=len(scores), best_grid_clearance_at_boundary=max(scores), high_stock_g=best,
                inside_at_one_g_s=sum(clearance(i/2,1) > 0 for i in range(1,200)))


def audit_projection(pair, bounds, entries, result):
    """Check the eliminated inequalities with a five-variable floating point LP."""
    from scipy.optimize import linprog

    # Variables are H_A, S_A, H_B, S_B and the liquid interaction.
    from math import isclose, log
    a, b, box = [], [], []
    for i, key in enumerate(pair):
        box.extend((bounds[key]["fusion_J_mol"], (0,None)))
        for sign, tm in zip((-1,1), bounds[key]["tm_K"], strict=True):
            row = [0.]*5
            row[2*i:2*i+2] = [sign, -tm*sign]
            a.append(row)
            b.append(0.)
        for p in entries:
            low, high = p["x_first"]
            if i:
                low, high = 1-high, 1-low
            cold, warm = p["temperature_K"]
            row = [0.]*5
            row[2*i] = -1
            row[-1] = -(1-high)**2
            a.append(row)
            b.append(0.)
            for sign, x, t in ((1, low, warm), (-1, high, cold)):
                if sign < 0 and p["crystal"] != key:
                    continue
                row = [0.]*5
                row[2*i:2*i+2] = [sign, -sign*t]
                row[-1] = sign*(1-x)**2
                a.append(row)
                b.append(-sign*model.R*t*log(x))
    cap = min(2*model.R*p["temperature_K"][1] for p in entries)
    for sign in (0, 1, -1):
        opt = linprog([0,0,0,0,sign], A_ub=a, b_ub=b, bounds=box+[(None,cap) if sign else (0,0)])
        assert opt.status in (0,2), opt.message
        assert (opt.status == 2) == result["regular_excluded" if sign else "ideal_excluded"]
        if sign and opt.success:
            expected = result["necessary_interaction_J_mol"][0 if sign > 0 else 1]
            assert isclose(opt.x[4], expected, abs_tol=1e-5)


def common_reference(pair, cards, study, errors, rows):
    """Test both assigned branches together and separately, without choosing a fit."""
    previous = extract("2014")
    bounds = {}
    for key, card, k, j in zip(pair, cards, (3,9), (1,4), strict=True):
        assert study["pure"][k]["key"] == previous["pure"][j]["key"]
        assert card.fusion_J_mol == study["pure"][k]["fusion_J_mol"]
        bounds[key] = dict(tm_K=[card.tm_K+s*errors[k,"tm"] for s in (-1,1)],
                           fusion_J_mol=[card.fusion_J_mol+s*errors[k,"h"] for s in (-1,1)])

    def project(points):
        return estimate(dict(operation="branch_consistency",
                             inputs=dict(pair=pair, pressure_Pa=PRESSURE, pure=bounds, observations=points)))

    comparisons = []
    for (dt, dx), groups in product(((.7,0), (.7,.001), (.7,.01), (2,0), (3,0)), ((19,), (20,), (19,20))):
        subset = [p for p in rows if p["group"] in groups]
        entries = [dict(crystal=pair[p["group"]-19], x_first=[p["x"]-dx,p["x"]+dx], pressure_Pa=PRESSURE,
                        temperature_K=[p["t"]-dt,p["t"]+dt]) for p in subset]
        result = project(entries)
        audit_projection(pair, bounds, entries, result)
        indices = result["conflicting_rows"]
        if indices:
            assert project([entries[i] for i in indices])["regular_excluded"]
        comparisons.append(dict(half_width_K=dt, half_width_x=dx, groups=groups, n=len(entries),
                                ideal_excluded=result["ideal_excluded"], regular_excluded=result["regular_excluded"],
                                conflict_group_and_row=[[subset[i]["group"],subset[i]["row"]+1] for i in indices]))
    return comparisons


def sensitivity(args, proposal, obs):
    """Expose the effect of pure input errors without changing any design parameter."""
    cards, keys, _ = recipe()
    study = extract("2019")
    doc, stamp = read("2019")
    assert stamp == study["sha256"]
    errors = {}
    for g in doc["PureOrMixtureData"]:
        ids = [v["RegNum"]["nOrgNum"] for v in g["Component"]]
        if ids not in ([3], [9]):
            continue
        k = ids[0]
        assert study["pure"][k]["tm_K"] == cards[(3,9).index(k)].tm_K
        prop, = g["Property"]
        field = prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"]
        name, scale = {"Normal melting temperature, K": ("tm",1),
                       "Molar enthalpy of transition or fusion, kJ/mol": ("h",1000)}[field]
        assert (k,name) not in errors
        value, = g["NumValues"][0]["PropertyValue"]
        errors[k,name] = scale*value["CombinedUncertainty"]["nCombExpandUncertValue"]
    assert len(errors) == 4
    rows = [p for p in obs.values() if p["ids"] == [1,4] and p["x"] not in (0,1,None)]
    assert len(rows) == 13 and len(keys) == 2

    def floor(pair):
        # Any accessible pure solid remains an option for the first crystal.
        # Adding other solids cannot lower this ideal-liquid last-solid temperature.
        return [model.binary(pair,p["x"])-p["t"] for p in rows]

    scenarios, deltas = [], []
    for signs in product((-1,1), repeat=4):
        trial = [model.Solid(c.g_mol, c.tm_K+signs[2*i]*errors[k,"tm"],
                             c.fusion_J_mol+signs[2*i+1]*errors[k,"h"])
                 for i,(k,c) in enumerate(zip((3,9),cards,strict=True))]
        deltas.append(floor(trial))
        phases = {k: data(vars(c), None, PRESSURE) for k,c in zip(args["pair"],trial,strict=True)}
        for z, delay in product((None,2), (0,20)):
            feed = dict(args, phases=phases, grams=proposal, delay_s=delay, **scenario(z,z))
            try:
                value = estimate(dict(operation="phase_witness", inputs=feed))
            except model.DomainError as error:
                scenarios.append(dict(z=z, seconds=60-delay, signs=signs, status="refused", reason=error.detail))
                continue
            scenarios.append(dict(z=z, seconds=60-delay, signs=signs, hot=value["hot_path"]["status"],
                                  pooled=value["pooled"]["status"], status=value["partial"].get("status","refused"),
                                  margin_K=value["partial"].get("margin_interval_K"),
                                  blocking_lattice=value["blocking_lattice"]))
    assert len(scenarios) == 64
    # For each pure branch T = 1/(1/Tm - R ln(x)/H) increases with Tm
    # and H. The maximum of both branches preserves that ordering.
    limits = []
    for i,(point, nominal) in enumerate(zip(rows, floor(cards), strict=True)):
        minimum = min(case[i] for case in deltas)
        assert minimum == deltas[0][i]
        limits.append(dict(group=point["group"], row=point["row"]+1, x=point["x"],
                           nominal_above_upper_K=nominal-.7, favorable_above_upper_K=minimum-.7))

    necessary = []
    for t in (304.15, 303.45):
        query = dict(pair=args["pair"], phases=args["phases"], temperature_K=t, x_first=.5, **scenario(2,2))
        r = estimate(dict(operation="phase_window", inputs=query))
        minimum = r["necessary_interactions"]["high"]["minimum_solid_J_mol"]
        necessary.append(dict(temperature_K=t, necessary_z=minimum/(model.R*305.15),
                              minimum_excess_J_mol=None if not r["blocking_lattice"] else
                              r["blocking_lattice"]["minimum_excess_over_RT"]*model.R*t))
    return dict(corners=scenarios, pure_crystal_floor=limits, any_composition=necessary,
                common_reference=common_reference(args["pair"], cards, study, errors, rows),
                basis="Separate pure bounds with no probability weights. Thermal margins at corners only.")


def run():
    old, command, args, constraint, obs = inputs()
    loads = {name: row["grams"] for name, row in old["route"].items()}
    assert set(loads) == {"original", "centered", "simultaneous"}
    plans = {}
    for delay in (0,20):
        inputs_for_design = dict(args, **command, **scenario(2,10), increment_g=.001,
                                 additional_window=constraint, delay_s=delay)
        out = estimate(dict(operation="phase_design", inputs=inputs_for_design))
        assert out["command"]["grams"] == loads["original"]
        assert loads.setdefault("proposed",out["proposed_g"]) == out["proposed_g"]
        plans[60-delay] = dict(window=out["first_mass_window"], grid=grid(loads["original"],out,60-delay),
                               delay_limit_s=out["delay_limit_s"], meets_design_screen=out["meets_design_screen"],
                               boundary_g_s=out["continuous"]["contact"]["entry_g_s"],
                               rounded_contact=out["proposed_contact"], status=out["proposed"]["partial"]["status"],
                               pooled=out["proposed"]["pooled"]["status"])
    cases = []
    checks = 0
    for name, feed in loads.items():
        source = command if name == "original" else dict(grams=feed)
        for z in SCALES:
            for delay in (0,20):
                req = dict(operation="phase_witness", inputs=dict(args, **source, **scenario(z,z), delay_s=delay))
                r = estimate(req)
                assert not r["admitted"] and not r["grants"]
                if name != "proposed" and z is not None and not delay:
                    archived = old["mixed_crystals"][str(z)]["decisions"][name]
                    for p, c in zip(r["intact"]+r["pooled"]["points"],
                                    archived["intact_C"]+[archived["pooled_C"]], strict=True):
                        assert abs(clearing(p)["last_C"]-c) < 1e-7
                        checks += 1
                cases.append(dict(load=name, z=z, seconds=60-delay,
                                  **compare(r, obs, constraint["first_mass_window"])))
    assert len(cases) == 64 and checks == 63
    return model.report(grams=loads, plans=plans, cases=cases, archived_temperature_checks=checks,
                        sensitivity=sensitivity(args, loads["proposed"], obs),
                        basis="Exposed conditional design and interpolation. No measurements of the proposed load.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--request"]):
        raise SystemExit("expected no arguments or --request")
    print(json.dumps(design_request() if sys.argv[1:] else run(), sort_keys=True, allow_nan=False, indent=1))
