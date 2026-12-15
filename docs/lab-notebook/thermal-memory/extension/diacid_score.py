"""Score all frozen Wang and Hu rows. The abstract composition check is secondary."""
from collections import defaultdict
from itertools import product
import json
from math import log, log1p
from pathlib import Path
import re
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import diacid_trial as trial
from crystal_score import document, fingerprint, metrics, pinned
from lattice_score import blank, checked_value, upper
from mixing import Mixture

FORECAST = "6880745900b61c502ea6bac2fb6dc8d18960377e9e8ab6072e2ebc7c01fddc59"
ARMS = ("ideal", "group")
ALL = (*ARMS, "linear")


def abstract_values(doc):
    # One pair is listed in reverse order in the abstract.
    names = "hexanedioic heptanedioic octanedioic nonanedioic decanedioic".split()
    fields = re.findall(r"(\w+) acid \(1\) \+ (\w+) acid \(2\) \([^()]*?TE = ([\d.]+) K, "
                        r"[^()]*?x1E = ([\d.]+)\)", doc["Citation"]["sAbstract"])
    results = {}
    for a, b, t, x in fields:
        i, j = names.index(a)+1, names.index(b)+1
        ids = tuple(sorted((i, j)))
        assert i != j and ids not in results and 0 < float(x) < 1
        results[ids] = (float(t), float(x) if i < j else 1-float(x))
    assert len(results) == 9
    return results


def errors(rows):
    return {k: metrics([r["error_K"][k] for r in rows]) for k in ALL}


def discriminator(pair, reported_x, gap):
    """Post-reveal. Maximize distance from any branch switch within the unsampled gap."""
    bounds = [pair[k]["eutectic"]["x_first_interval"] for k in ARMS]
    lo, hi = min(b[0] for b in bounds), max(b[1] for b in bounds)
    if not (gap[0] <= min(lo, reported_x) and max(hi, reported_x) <= gap[1]):
        return None
    if lo <= reported_x <= hi:
        return None
    nearest, i = (hi, 0) if reported_x > hi else (lo, 1)
    x = (nearest+reported_x)/2
    return dict(x_first=x, margin_x=abs(nearest-reported_x)/2,
                models_last_carbon=pair["ids"][i]+5, abstract_last_carbon=pair["ids"][1-i]+5)


def challenge(design, results):
    """Check the proposed experiment against the full phase functions of both models."""
    options = [p for p in results if p["discriminator"]]
    if not options:
        return None
    best = max(options, key=lambda p: p["discriminator"]["margin_x"])
    probe = best["discriminator"]
    cards = [design["cards"][n-6] for n in best["carbons"]]
    names = [c["name"] for c in cards]
    phases = {c["name"]: trial.lt.data(c, None, design["pressure_Pa"]) for c in cards}
    counts = {c["name"]: {"CH2": c["carbons"]-2, "COOH": 2} for c in cards}
    center, margin = probe["x_first"], probe["margin_x"]
    xs = [center-margin/2, center, center+margin/2]
    temperatures = {}
    for arm, op in zip(ARMS, ("phase_curve", "group_phase_curve"), strict=True):
        args = dict(pair=names, phases=phases, target_x=xs)
        if arm == "group":
            args.update(parameters=design["parameters"], counts=counts)
        curve = trial.lt.thermal.estimate(dict(operation=op, inputs=args))
        for point in curve["points"]:
            assert {s["smiles"] for s in point["possible_last_solids"]} == {
                names[best["carbons"].index(probe["models_last_carbon"])]}
        temperatures[arm] = [upper(p["liquidus_interval_K"]) for p in curve["points"]]
    return dict(carbons=best["carbons"], **probe, check_x=xs, predicted_K=temperatures,
                basis="Post-reveal design. Single simple eutectic per pair. No measurement uncertainty included.")


def external(doc, design, frozen, adipic_mass_fraction, degrees_c):
    """Conditional diagnostic for a separately reported adipic/sebacic eutectic."""
    assert 0 < adipic_mass_fraction < 1
    cards = [design["cards"][i] for i in (0, 4)]
    names = [c["name"] for c in cards]
    masses = [n*12.011+(2*n-2)*1.008+4*15.999 for n in (6, 10)]
    w = adipic_mass_fraction
    x = (w/masses[0])/(w/masses[0]+(1-w)/masses[1])
    assert abs(x*masses[0]/(x*masses[0]+(1-x)*masses[1])-w) < 1e-14
    t = degrees_c+273.15
    target, = [p for p in frozen["pairs"] if p["ids"] == [1, 5]]
    errors = {}
    for k in ARMS:
        e = target[k]["eutectic"]
        dx = upper(e["x_first_interval"])-x
        dt = upper(e["temperature_interval_K"])-t
        errors[k] = dict(signed_x=dx, signed_K=dt, within_3K=abs(dt) <= 3, within_005=abs(dx) <= .05)

    expanded = {}
    for g in doc["PureOrMixtureData"]:
        ids = trial.lt.component_ids(g)
        if len(ids) == 1 and ids[0] in (1, 5):
            p = g["NumValues"][0]["PropertyValue"][0]
            expanded[ids[0], trial.lt.property_name(g)] = p["CombinedUncertainty"]["nCombExpandUncertValue"]

    def evaluate(dt, dx, offsets):
        phases = {}
        for i, c, (st, sh) in zip((1, 5), cards, offsets, strict=True):
            tm = c["tm_K"]+st*expanded[i, "Normal melting temperature, K"]
            h = c["fusion_J_mol"]+1000*sh*expanded[i, "Molar enthalpy of transition or fusion, kJ/mol"]
            phases[c["name"]] = trial.lt.data(dict(tm_K=tm, fusion_J_mol=h), None, design["pressure_Pa"])
        args = dict(pair=names, pressure_Pa=design["pressure_Pa"], phases=phases,
                    temperature_interval_K=[t-dt, t+dt], x_first_interval=[x-dx, x+dx])
        return trial.lt.thermal.estimate(dict(operation="eutectic_requirements", inputs=args))

    # At fixed T each pure ln a_sat = H*(1/Tm - 1/T)/R is monotone in Tm
    # and affine in H. Take the hull over all corners BEFORE comparing species.
    stress = []
    for dt, dx in ((0, 0), (3, .05)):
        runs = [evaluate(dt, dx, offsets) for offsets in product(product((-1, 1), repeat=2), repeat=2)]
        conditions = []
        for i in (0, 1):
            row = {}
            for field in ("ln_gamma_interval", "omega_over_RT_interval"):
                vals = [r["components"][i][field] for r in runs]
                row[field] = [min(v[0] for v in vals), max(v[1] for v in vals)]
            conditions.append(row)
        a, b = (r["omega_over_RT_interval"] for r in conditions)
        stress.append(dict(delta_K=dt, delta_x=dx, corners=len(runs), components=conditions,
                           regular_excluded=max(a[0], b[0]) > min(a[1], b[1])))
    return trial.model.report(x_first=x, errors=errors, nominal=evaluate(0, 0, [(0, 0)]*2), stress=stress,
                              basis="Exposed diagnostic. Nominal mass assumed to represent a simple eutectic. "
                                    "Constant pure fusion heats. Pressure differences neglected.")


def score(doc, design, frozen):
    assert fingerprint(design) == frozen["design"] == trial.DESIGN and fingerprint(frozen) == FORECAST
    abstract = abstract_values(doc)
    blocks = defaultdict(list)
    for g in doc["PureOrMixtureData"]:
        ids = trial.lt.component_ids(g)
        if len(ids) == 2:
            blocks[ids].append(g)
    assert len(blocks) == len(frozen["pairs"]) == len(design["jobs"]) == 9
    results = []
    for job, pair in zip(design["jobs"], frozen["pairs"], strict=True):
        assert job["ids"] == pair["ids"]
        ids = tuple(job["ids"])
        index = {x: j for j, x in enumerate(job["target_x"])}
        rows = []
        te = uncertainty = None
        for g in blocks.pop(ids):
            field = trial.lt.property_name(g)
            crystals = [p["RegNum"]["nOrgNum"] for p in g["PhaseID"] if p["ePhase"] == "Crystal"]
            if field == "Eutectic temperature, K":
                assert te is None and sorted(crystals) == list(ids)
                point, = g["NumValues"]
                te = checked_value(g, point)
                uncertainty = point["PropertyValue"][0]["CombinedUncertainty"]["nCombExpandUncertValue"]
                continue
            assert field == trial.lt.SLE and g["Property"][0]["PropPhaseID"]["ePropPhase"] == "Liquid"
            solid, = crystals
            assert solid in ids
            species = design["cards"][solid-1]["name"]
            xs = trial.lt.fractions(g, ids, 100)
            for i, (x, point) in enumerate(zip(xs, g["NumValues"], strict=True)):
                j = index[x]
                obs = checked_value(g, point)
                delta = {"linear": pair["linear_K"][j]-obs}
                correct, candidates = {}, {}
                for arm in ARMS:
                    pt = pair[arm]["points"][j]
                    assert pt["x_first"] == x
                    delta[arm] = upper(pt["liquidus_interval_K"])-obs
                    candidates[arm] = sorted({p["smiles"] for p in pt["possible_last_solids"]})
                    correct[arm] = candidates[arm] == [species]
                rows.append(dict(group=g["nPureOrMixtureDataNumber"], index=i, x_first=x, error_K=delta,
                                 endpoint=x in (0, 1), correct=correct, candidates=candidates, assigned=species))
        assert set(index) == {r["x_first"] for r in rows} and te is not None
        interior = [r for r in rows if not r["endpoint"]]
        other_t, other_x = abstract.pop(ids)
        first = design["cards"][ids[0]-1]["name"]
        lo = max(r["x_first"] for r in rows if r["assigned"] != first)
        hi = min(r["x_first"] for r in rows if r["assigned"] == first)
        results.append(dict(carbons=[i+5 for i in ids], interior=errors(interior), rows=rows,
                            table_expanded_K=uncertainty, unobserved_span_x=hi-lo,
                            discriminator=discriminator(pair, other_x, (lo, hi)),
                            abstract_bracketed=lo <= other_x <= hi,
                            predicted_bracketed={k: lo <= upper(pair[k]["eutectic"]["x_first_interval"]) <= hi
                                                 for k in ARMS},
                            signed_eutectic_K={k: upper(pair[k]["eutectic"]["temperature_interval_K"])-te
                                               for k in ARMS}, abstract_minus_table_K=other_t-te,
                            secondary_signed_x={k: upper(pair[k]["eutectic"]["x_first_interval"])-other_x
                                                for k in ARMS}))
    rows = [r for p in results for r in p["rows"]]
    assert len(rows) == 139 and not blocks and not abstract
    interior = [r for r in rows if not r["endpoint"]]
    endpoints = [r for r in rows if r["endpoint"]]
    totals = errors(interior)
    for k in ALL:
        totals[k]["pair_mae_K"] = mean(p["interior"][k]["mae_K"] for p in results)
    for k in ARMS:
        arm = totals[k]
        arm["species_correct"] = sum(r["correct"][k] for r in interior)
        arm["ties"] = sum(len(r["candidates"][k]) != 1 for r in interior)
        arm["eutectics"] = metrics([p["signed_eutectic_K"][k] for p in results])
        arm["secondary_x_hits"] = sum(abs(p["secondary_signed_x"][k]) <= .05 for p in results)
        arm["secondary_abstract_K"] = metrics([p["signed_eutectic_K"][k]-p["abstract_minus_table_K"]
                                               for p in results])
        controls = ["linear"] if k == "ideal" else ["linear", "ideal"]
        arm["passed"] = (all(arm[field] < totals[control][field] for control in controls
                             for field in ("mae_K", "pair_mae_K"))
                         and 4*min(arm["within_3K"], arm["species_correct"]) >= 3*len(interior)
                         and 4*arm["eutectics"]["within_3K"] >= 3*len(results))
    return trial.model.report(doi=trial.DOI, design_sha256=trial.DESIGN, forecast_sha256=FORECAST,
                              pairs=results, interior=totals, endpoints=errors(endpoints) if endpoints else None,
                              basis="Self-operated mixture holdout. Pure controls from the same study.")


def bulk_bracket(names, phases, model, x, pressure):
    """Use only a sampled Gibbs surface to bracket the model's liquidus."""
    args = dict(pair=names, phases=phases, pressure_Pa=pressure, x_first=x)
    tables = {}
    step = min(1/65536, x/4, (1-x)/4)

    def state(t):
        bulk = model.at(t)
        rows = []
        for z in (x-step, x, x+step):
            g = bulk([z, 1-z])[0]+trial.model.R*t*(z*log(z)+(1-z)*log1p(-z))
            rows.append(dict(x_first=z, mixing_G_J_mol=[g, g]))
        tables[t] = rows
        return trial.lt.thermal.estimate(dict(operation="liquid_support",
                                              inputs=dict(args, samples=rows, T_K=t)))["pure_crystals"]

    a, b = 150, 500
    assert state(a) == "liquid_excluded" and state(b) == "undersaturated"
    for _ in range(14):
        m = (a+b)/2
        choice = state(m)
        if choice == "liquid_excluded":
            a = m
        elif choice == "undersaturated":
            b = m
        else:
            if state((a+m)/2) == "liquid_excluded":
                a = (a+m)/2
            if state((b+m)/2) == "undersaturated":
                b = (b+m)/2
    args.update(temperatures_K=sorted(tables), tables=[tables[t] for t in sorted(tables)])
    return trial.lt.thermal.estimate(dict(operation="liquidus_from_gibbs", inputs=args))["liquidus_interval_K"]


def audit(design, frozen):
    """An exposed numerical comparison against analytical chemical potentials."""
    widths, excluded, unresolved = [], [], []
    for job, pair in zip(design["jobs"], frozen["pairs"], strict=True):
        cards = [design["cards"][i-1] for i in job["ids"]]
        pressure = design["pressure_Pa"]
        names = [c["name"] for c in cards]
        phases = {c["name"]: trial.lt.data(c, None, pressure) for c in cards}
        bulk = Mixture(counts=[dict(CH2=c["carbons"]-2, COOH=2) for c in cards], **design["parameters"])
        for j, x in enumerate(job["target_x"]):
            if x in (0, 1):
                continue
            try:
                lo, hi = bulk_bracket(names, phases, bulk, x, pressure)
            except trial.model.DomainError as exc:
                unresolved.append(dict(ids=job["ids"], index=j, error=exc.detail))
                continue
            widths.append(hi-lo)
            reference = upper(pair["group"]["points"][j]["liquidus_interval_K"])
            if not lo <= reference <= hi:
                excluded.append(dict(ids=job["ids"], index=j))
    assert len(widths)+len(unresolved) == 121
    return dict(n=len(widths), excluded=excluded, unresolved=unresolved,
                largest_width_K=max(widths, default=None), mean_width_K=mean(widths) if widths else None)


def run(with_audit=False, observation=None):
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    doc = document(pinned(trial.RAW, trial.SOURCE))
    design = document(pinned(Path("isolated")/trial.INPUT, trial.DESIGN))
    frozen = document(pinned(Path("isolated")/trial.OUTPUT, FORECAST))
    stripped = blank({trial.DOI: doc})[trial.DOI]
    assert trial.project(doc) == trial.project(stripped) == design
    assert fingerprint(trial.forecast(design)) == FORECAST
    changed = dict(design, cards=list(reversed(design["cards"])))
    try:
        trial.forecast(changed)
    except AssertionError:
        pass
    else:
        raise ValueError("permuted species passed design lock")
    if observation is not None:
        return external(doc, design, frozen, *observation)
    out = score(doc, design, frozen)
    if with_audit:
        out["numerical_audit"] = audit(design, frozen)
        out["post_reveal_experiment"] = challenge(design, out["pairs"])
    return out


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--audit", action="store_true")
    mode.add_argument("--reported", nargs=2, type=float, metavar=("ADIPIC_MASS_FRACTION", "TEMPERATURE_C"))
    args = parser.parse_args()
    print(json.dumps(run(args.audit, args.reported), allow_nan=False, sort_keys=True, indent=1))
