"""Exposed acid diagnostics. The freezing curves cannot serve as independent liquid activities."""
from collections import defaultdict
from math import exp
from pathlib import Path
import json
import re
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lattice_trial as trial
from crystal_score import activity_inputs, document, metrics, pinned
from lattice_score import checked_value, upper
from thermal_activity import group_models, group_support
from webbook_snapshot import read_page

PRESSURE = 84500
ARMS = ("ideal", "group")


def counts(n):
    if n == 1:
        return {"HCOOH": 1}
    return {"CH3": 1, "COOH": 1, **({"CH2": n-2} if n > 2 else {})}


def purity_limits(x, molar_mass, solvent_mass, q=.01, minimum_mass=18):
    """Worst dilution or cross-contamination for nominal amounts x and 1-x."""
    assert 0 < x < 1 and 0 <= q < 1 and 0 < minimum_mass <= min(molar_mass, solvent_mass)
    minimum = x*(1-q)/(1-q+q*(x*molar_mass+(1-x)*solvent_mass)/minimum_mass)
    maximum_target = x+q*(1-x)*solvent_mass/molar_mass
    return minimum, maximum_target/(maximum_target+(1-q)*(1-x))


def witness(groups, keys, parameters, masses):
    states = []
    for group, index, partner in [(26, 7, 5), (13, 9, 1)]:
        g = groups[group]
        ids = trial.component_ids(g)
        assert ids == tuple(sorted([partner, 4])) and all(c["nSampleNm"] == 1 for c in g["Component"])
        assert [p["RegNum"]["nOrgNum"] for p in g["PhaseID"] if p["ePhase"] == "Crystal"] == [4]
        point = g["NumValues"][index]
        t = checked_value(g, point)
        uncertainty = point["PropertyValue"][0]["CombinedUncertainty"]["nCombExpandUncertValue"]
        assert uncertainty == 2
        x = list(trial.fractions(g, ids, PRESSURE/1000))[index]
        names = [keys[i] for i in ids]
        models = group_models(names, {keys[i]: counts(i) for i in ids}, parameters)
        gamma = group_support(names, PRESSURE, t, x, models)[ids.index(4)]
        z = x if ids[0] == 4 else 1-x
        intervals = [purity_limits(z+dx, masses[4], masses[partner]) for dx in [-.05, .05]]
        states.append(dict(group=group, index=index, t=t, u=uncertainty, x=z, log_gamma=gamma,
                           dilution=purity_limits(z, masses[4], masses[partner]),
                           combined=(intervals[0][0], intervals[1][1])))
    a, b = states
    assert a["t"]+3 < b["t"]-3
    return dict(groups=[[s["group"], s["index"]] for s in states],
                expanded_gap_K=b["t"]-b["u"]-a["t"]-a["u"],
                nominal_ratio=a["x"]/b["x"], dilution_ratio=a["dilution"][0]/b["dilution"][1],
                combined_ratio=a["combined"][0]/b["combined"][1],
                warm_solid_activity_upper_if_ideal=b["combined"][1]/a["combined"][0],
                nominal_group_ratio=exp(b["log_gamma"]-a["log_gamma"]))


def run():
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    doc = document(pinned(trial.ROOT/"j.fluid.2018.12.035.json", trial.SOURCES[trial.ACIDS][0]))
    assert doc["Citation"]["sDOI"] == trial.ACIDS
    keys = trial.identifiers(doc)
    assert keys == {i: k+"-UHFFFAOYSA-N" for i, k in enumerate(trial.SOURCES[trial.ACIDS][1].split(), 1)}
    masses, phases = {}, {}
    for c in doc["Compound"]:
        i = c["RegNum"]["nOrgNum"]
        sample, = c["Sample"]
        stated, prep = sample["purity"]
        assert sample["nSampleNm"] == 1 and stated["eAnalMeth"] == ["Stated by supplier"]
        assert stated["nPurityMass"] == 99 and prep["ePurifMethod"] == ["None used"]
        cas, digest = trial.WEBBOOK[i-1]
        page = read_page(trial.ROOT/f"C{cas}.html", digest)
        masses[i] = float(re.search(r"Molecular weight</a>:</strong> ([\d.]+)", page)[1])
        phases[i] = trial.data(trial.acid_card(keys[i], cas, digest), None, PRESSURE)
    params = activity_inputs({"CH3": "[1]CH2", "CH2": "[1]CH2", "COOH": "[20]COOH", "HCOOH": "[20]COOH"})
    groups = {g["nPureOrMixtureDataNumber"]: g for g in doc["PureOrMixtureData"]}
    rows, eutectics = defaultdict(list), {}
    for g in groups.values():
        ids = trial.component_ids(g)
        if trial.property_name(g) == trial.SLE:
            solid, = [p["RegNum"]["nOrgNum"] for p in g["PhaseID"] if p["ePhase"] == "Crystal"]
            assert solid in ids
            for x, pt in zip(trial.fractions(g, ids, PRESSURE/1000), g["NumValues"], strict=True):
                rows[ids].append((x, checked_value(g, pt), keys[solid]))
        elif trial.property_name(g) == "Eutectic temperature, K":
            assert ids not in eutectics
            pt, = g["NumValues"]
            eutectics[ids] = checked_value(g, pt)
    assert len(rows) == 10 and rows.keys() == eutectics.keys()
    assert sum(map(len, rows.values())) == 281
    results = {}
    for arm, op in zip(ARMS, ("phase_curve", "group_phase_curve"), strict=True):
        pooled, pairs, te, ends, correct, refused = [], [], [], [], 0, []
        for ids, observations in sorted(rows.items()):
            xs = sorted({x for x, _, _ in observations})
            args = dict(pair=[keys[i] for i in ids], target_x=xs, phases={keys[i]: phases[i] for i in ids})
            if arm == "group":
                args.update(parameters=params, counts={keys[i]: counts(i) for i in ids})
            try:
                out = trial.thermal.estimate(dict(operation=op, inputs=args))
            except trial.model.DomainError as error:
                refused.append(dict(ids=ids, error=error.detail, n=len(observations)))
                continue
            te.append(upper(out["eutectic"]["temperature_interval_K"])-eutectics[ids])
            lookup = {pt["x_first"]: pt for pt in out["points"]}
            errors = []
            for x, t, name in observations:
                pt = lookup[x]
                delta = upper(pt["liquidus_interval_K"])-t
                if x in (0, 1):
                    ends.append(delta)
                    continue
                correct += {p["smiles"] for p in pt["possible_last_solids"]} == {name}
                errors.append(delta)
            pairs.append(dict(ids=ids, **metrics(errors)))
            pooled.extend(errors)
        assert len(pooled)+len(ends)+sum(r["n"] for r in refused) == 281
        results[arm] = dict(interior=metrics(pooled) if pooled else None, species=correct,
                            pair_mae_K=mean(p["mae_K"] for p in pairs) if pairs else None, pairs=pairs,
                            endpoints=metrics(ends) if ends else None, eutectic=metrics(te) if te else None,
                            refused=refused)
    return trial.model.report(doi=trial.ACIDS, scores=results, witness=witness(groups, keys, params, masses),
                              basis="Post-reveal. Purity assumptions conditional. No independent activity evidence.")


if __name__ == "__main__":
    print(json.dumps(run(), allow_nan=False, sort_keys=True, indent=1))
