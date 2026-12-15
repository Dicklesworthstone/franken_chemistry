"""Score frozen binary predictions against all mixture observations, including repeats."""
from collections import defaultdict
from copy import deepcopy
from decimal import Decimal
import json
from math import exp, log
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lattice_trial as trial
from crystal_score import document, fingerprint, metrics, pinned
from paraffin_score import checked_value

FORECAST = "3ac221f471a94fc2b3e7e85fc9337d1cc5eaa7bb18c6fc38dd4a1741374069b0"
ARMS = ("primary", "linear", "shared")


def upper(bounds):
    a, b = bounds
    assert 0 <= b-a < 1e-7
    return b


def blank(sources):
    docs = deepcopy(sources)
    for doi, doc in docs.items():
        doc["Citation"] = {"sDOI": doi}
        doc["PureOrMixtureData"].reverse()
        for group in doc["PureOrMixtureData"]:
            if len(group["Component"]) == 2:
                del group["PhaseID"]
                group["NumValues"].reverse()
                for prop in group["Property"]:
                    prop.pop("PropPhaseID", None)
                    prop["Property-MethodID"].pop("RegNum", None)
                for pt in group["NumValues"]:
                    del pt["PropertyValue"]
    return docs


def assess(rows):
    return {k: metrics([r["error_K"][k] for r in rows]) for k in ARMS}


def pair_score(doi, ids, keys, groups, arm):
    names = [keys[i] for i in ids]
    lookup = {p["x_first"]: (p, s, linear) for p, s, linear in
              zip(arm["primary"], arm["shared"], arm["linear_K"], strict=True)}
    assert len(lookup) == len(arm["primary"]) and arm["pair"] == names
    rows, observed = [], {}
    for g in groups:
        field = trial.property_name(g)
        crystals = [p["RegNum"]["nOrgNum"] for p in g["PhaseID"] if p["ePhase"] == "Crystal"]
        if field == trial.SLE:
            solid, = crystals
            assert solid in ids and g["Property"][0]["PropPhaseID"]["ePropPhase"] == "Liquid"
            xs = trial.fractions(g, ids, trial.SOURCES[doi][2])
            for index, (x, pt) in enumerate(zip(xs, g["NumValues"], strict=True)):
                p, s, linear = lookup[x]
                assert x == s["x_first"]
                candidates = sorted({item["smiles"] for item in p["possible_last_solids"]})
                assert candidates and set(candidates) <= set(names)
                t = checked_value(g, pt)
                primary, shared = (upper(item["liquidus_interval_K"]) for item in (p, s))
                assert shared >= primary-1e-8
                rows.append(dict(group=g["nPureOrMixtureDataNumber"], index=index, x_first=x,
                                 endpoint=x in (0, 1), candidates=candidates, assigned=keys[solid],
                                 correct=candidates == [keys[solid]],
                                 error_K=dict(primary=primary-t, linear=linear-t, shared=shared-t)))
        elif field in ("Eutectic temperature, K", "Eutectic composition: mole fraction"):
            assert sorted(crystals) == list(ids)
            pt, = g["NumValues"]
            value = checked_value(g, pt)
            if field.startswith("Eutectic composition"):
                # PropPhaseID can identify a different solid. Use the property component.
                focus = g["Property"][0]["Property-MethodID"]["RegNum"]["nOrgNum"]
                assert focus in ids and 0 < value < 1 and "x" not in observed
                observed["x"] = value if focus == ids[0] else 1-value
            else:
                assert value > 0 and "t" not in observed
                observed["t"] = value
        else:
            assert field == "Molar heat capacity at constant pressure, J/K/mol"
    assert set(lookup) == {r["x_first"] for r in rows}
    dt = upper(arm["eutectic"]["temperature_interval_K"])-observed["t"]
    dx = upper(arm["eutectic"]["x_first_interval"])-observed["x"]
    interior = [r for r in rows if not r["endpoint"]]
    return dict(doi=doi, ids=ids, pair=names, rows=rows, interior=assess(interior),
                species_correct=sum(r["correct"] for r in interior),
                signed_eutectic_K=dt, signed_x_first=dx, joint_hit=abs(dt) <= 3 and abs(dx) <= .05)


def score(sources, design, frozen):
    assert fingerprint(design) == frozen["design"] == trial.DESIGN and fingerprint(frozen) == FORECAST
    lookup = {tuple(p["pair"]): p for p in frozen["pairs"]}
    assert len(lookup) == len(frozen["pairs"]) == len(design)
    pairs = []
    for doi, doc in sources.items():
        keys = trial.identifiers(doc)
        groups = defaultdict(list)
        for g in doc["PureOrMixtureData"]:
            ids = trial.component_ids(g)
            if len(ids) == 2:
                groups[ids].append(g)
        for ids, block in sorted(groups.items()):
            arm = lookup.pop(tuple(keys[i] for i in ids))
            pairs.append(pair_score(doi, ids, keys, block, arm))
    assert not lookup
    rows = [r for p in pairs for r in p["rows"]]
    interior = [r for r in rows if not r["endpoint"]]
    ends = [r for r in rows if r["endpoint"]]
    assert len(rows) == 366 and len(pairs) == 15
    scores = assess(interior)
    for k in ARMS:
        scores[k]["pair_mae_K"] = mean(p["interior"][k]["mae_K"] for p in pairs)
    correct = sum(r["correct"] for r in interior)
    joint = sum(p["joint_hit"] for p in pairs)
    main = scores["primary"]
    checks = dict(lower_mae=all(main[k] < scores["linear"][k] for k in ("mae_K", "pair_mae_K")),
                  liquidus=4*main["within_3K"] >= 3*len(interior), species=4*correct >= 3*len(interior),
                  eutectic=4*joint >= 3*len(pairs))
    return trial.model.report(design_sha256=trial.DESIGN, forecast_sha256=FORECAST, pairs=pairs,
                              interior=scores, endpoints=assess(ends), species_correct=correct,
                              predicted_ties=sum(len(r["candidates"]) > 1 for r in interior),
                              joint_hits=joint, checks=checks, screen_passed=all(checks.values()),
                              basis="Pure controls and masked mixture outcomes. Self-operated.")


def contrast(observations, width):
    rows = []
    for row, t, pressure, x in observations:
        lo = float(max(0, x-Decimal(str(width))))
        hi = float(min(1, x+Decimal(str(width))))
        rows.append(dict(pure_crystal=row["assigned"], pressure_Pa=pressure, T_K=t, uncertainty_K=3,
                         x_interval=[lo, hi]))
    out = trial.thermal.estimate(dict(operation="liquidus_constraint",
                                      inputs=dict(smiles=rows[0]["pure_crystal"],
                                                  pressure_Pa=rows[0]["pressure_Pa"], observations=rows)))
    witness = out["ideality_conflict"]
    # Independent enumeration. Do not count every pair as a separate experiment.
    ratios = [a["x_interval"][0]/b["x_interval"][1] for a in rows for b in rows
              if a["T_K"]+6 < b["T_K"] and a["x_interval"][0] >= b["x_interval"][1]]
    assert bool(witness) == bool(ratios)
    if not witness:
        return None
    ratio = exp(witness["ln_gamma_warm_over_cold_lower"])
    assert abs(ratio-max(ratios)) < 1e-10
    references = []
    for k in ("colder_index", "warmer_index"):
        row = observations[witness[k]][0]
        references.append([row["group"], row["index"]])
    return dict(ratio_lower=ratio, temperature_gap_K=witness["temperature_gap_K"], cold_warm=references,
                comparisons=len(ratios))


def regular_conflict(job, rows, upper_temperatures):
    """Necessary inequalities only. Never use their intersection to predict a temperature."""
    lower, upper = [], []
    for r, high in zip(rows, upper_temperatures, strict=True):
        x = r["x_first"]
        for name, card, z in zip(job["pair"], job["cards"], [x, 1-x], strict=True):
            # Pure stability requires omega <= f(T). Assigned coexistence
            # requires equality, and f increases strictly with T.
            slope = card["fusion_J_mol"]/card["tm_K"]-trial.model.R*log(z)
            weight = (1-z)**2
            ref = (r["group"], r["index"], name)
            upper.append(((slope*high-card["fusion_J_mol"])/weight, ref))
            if name == r["assigned"]:
                lower.append(((slope*(high-6)-card["fusion_J_mol"])/weight, ref))
    lo, first = max(lower)
    hi, second = min(upper)
    if lo > hi:
        return dict(lower_witness=first, upper_witness=second, separation_J_mol=lo-hi)
    return None


def limits(sources, design, results):
    """Exposed falsifiers. No saturated activity or error is fed back into the forecast."""
    jobs = {tuple(p["pair"]): p for p in design}
    grouped = defaultdict(list)
    conflicts = []
    incompatible = []
    above_shared = 0
    for pair in results["pairs"]:
        doi = pair["doi"]
        job = jobs[tuple(pair["pair"])]
        pressure = job["pressure_Pa"]
        groups = {g["nPureOrMixtureDataNumber"]: g for g in sources[doi]["PureOrMixtureData"]}
        rows = [r for r in pair["rows"] if not r["endpoint"]]
        temperatures = []
        for r in rows:
            g = groups[r["group"]]
            t = checked_value(g, g["NumValues"][r["index"]])
            temperatures.append(t+3)
            x = Decimal(str(r["x_first"]))
            if r["assigned"] == pair["pair"][1]:
                x = 1-x
            grouped[doi, r["assigned"]].append((r, t, pressure, x))
        conflict = regular_conflict(job, rows, temperatures)
        if conflict:
            incompatible.append(dict(doi=doi, ids=pair["ids"], **conflict))
        saturation = []
        for name, card in zip(pair["pair"], job["cards"], strict=True):
            args = dict(smiles=name, phase_data=trial.data(card, None, pressure), temperatures_K=temperatures)
            points = trial.thermal.estimate(dict(operation="phase_activity", inputs=args))["points"]
            saturation.append([p["ln_activity_interval"][1] for p in points])
        for row, sa, sb in zip(rows, *saturation, strict=True):
            x = row["x_first"]
            # At any T <= observed+3, ln(gamma) <= ln(a_sat) - ln(x).
            requirements = [sa-log(x), sb-log(1-x)]
            assert (min(requirements) < 0) == (row["error_K"]["primary"] > 3)
            if min(requirements) < 0:
                i = requirements.index(min(requirements))
                conflicts.append(dict(doi=doi, group=row["group"], index=row["index"],
                                      species=pair["pair"][i], gamma_upper=exp(requirements[i])))
            above_shared += row["error_K"]["shared"] < -3
    order = []
    for (doi, name), entries in grouped.items():
        order.append(dict(doi=doi, species=name, n=len(entries), nominal=contrast(entries, 0),
                          stress=contrast(entries, .05)))
    n = sum(v["n"] for v in order)
    assert n == results["interior"]["primary"]["n"]
    return dict(pure_conflicts=conflicts, above_shared=above_shared, ideal_hit_ceiling=n-len(conflicts),
                activity_order=order, constant_liquid_conflicts=incompatible)


def run():
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    design = json.loads(pinned(Path("isolated")/trial.INPUT, trial.DESIGN))
    frozen = document(pinned(Path("isolated")/trial.OUTPUT, FORECAST))
    sources = trial.read_sources()
    masked = trial.project(blank(sources))
    assert masked == trial.project(sources) == design
    assert fingerprint(trial.forecast(masked)) == FORECAST
    changed = deepcopy(design)
    changed[0]["pair"].reverse()
    try:
        trial.forecast(changed)
    except AssertionError:
        pass
    else:
        raise ValueError("swapped components passed the forecast lock")
    results = score(sources, design, frozen)
    results["post_reveal"] = limits(sources, design, results)
    return results


if __name__ == "__main__":
    print(json.dumps(run(), allow_nan=False, sort_keys=True, indent=1))
