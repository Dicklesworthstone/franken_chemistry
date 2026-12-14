"""Replay the two masked challenges, pressure sensitivity, input substitutions and split redesign."""
from collections import defaultdict
import json
from math import exp, expm1, log1p
from pathlib import Path
from statistics import mean, median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import HERE, digest, model, save
from cold_score import check_digest
from comparisons import panel
import heat_transfer
from mask import extract
from regular import Regular
from score import application, observations
import short_chain
import short_score
from thermal import estimate, fragment_pair
from witness import recipe, scenarios

HEAT_LOCK = "3dd28612f2ea796de2cbdef26c936ea15661879dcb7774d0cd7a5958a06add53"


def metrics(errors, limit=3):
    return dict(n=len(errors), mae=mean(map(abs, errors)), bias=mean(errors),
                within=sum(abs(x) <= limit for x in errors), worst=max(map(abs, errors)))


def fusion():
    frozen = HERE / "heat-forecast.json"
    check_digest(frozen, HEAT_LOCK)
    pred = json.loads(frozen.read_bytes())
    assert heat_transfer.predict() == pred
    errors = defaultdict(list)
    hashes = {}
    seen = set()
    _, identities = heat_transfer.library()
    identities["C"*8 + "O"] = "KBPLFHHGFOOTCA-UHFFFAOYSA-N"
    for row in pred["rows"]:
        assert row["key"] == identities[row["structure"]] and row["reference"] != row["structure"]
        doi = row["doi"]
        path = Path("quarantine", doi.split("/")[-1] + ".json")
        hashes[doi] = digest(path)
        doc = json.loads(path.read_bytes())
        assert doc["Citation"]["sDOI"] == doi and row["key"] not in seen
        seen.add(row["key"])
        i, = [c["RegNum"]["nOrgNum"] for c in doc["Compound"] if c["sStandardInChIKey"] == row["key"]]
        g, = [g for g in doc["PureOrMixtureData"] if [c["RegNum"]["nOrgNum"] for c in g["Component"]] == [i]
              and short_chain.kind(g) == "fusion_J_mol"]
        assert {"Liquid", "Crystal"} <= {p["ePhase"] for p in g["PhaseID"]}
        pt, = g["NumValues"]
        v, = pt["PropertyValue"]
        for method, y in row["J_mol"].items():
            e = 100*(y/(1000*v["nPropValue"])-1)
            errors[method].append(e)
            errors[method + "/" + model.structure(row["structure"])[0]].append(e)
    assert len(seen) == 8
    return dict(sources=hashes, percent={k: metrics(v, 10) for k, v in errors.items()})


def substitutions():
    """Post-reveal only. Distinguish a poor pure-input forecast from an equilibrium error."""
    design = short_chain.mask()
    groups = {g["nPureOrMixtureDataNumber"]: g for g in
              json.loads(short_chain.SOURCE.read_bytes())["PureOrMixtureData"]}
    properties = defaultdict(dict)
    queries = []
    for row in design["rows"]:
        group = groups[row["group"]]
        value, = group["NumValues"][row["row"]]["PropertyValue"]
        y = value["nPropValue"]
        k = row["kind"]
        if len(row["keys"]) == 1:
            properties[row["keys"][0]][k] = y * (1000 if k == "fusion_J_mol" else 1)
        else:
            queries.append((row, y, any("intercomponent" in p["ePhase"] for p in group["PhaseID"])))
    errors = defaultdict(list)
    for row, y, compound in queries:
        pair, x, k = row["keys"], row["x"], row["kind"]
        refs = ["C"*12 + s.lstrip("C") for s in pair]
        anchors = [dict(smiles=s, card=design["c12"][s]) for s in refs]
        tm = [properties[s]["tm_K"] for s in pair]
        for tag, ref in [("Tm_only", None), ("Tm_anchor", anchors)]:
            r = fragment_pair(pair, [.5 if x is None else x], melting_K=tm, anchors=ref)
            errors[tag+"/"+k].append((r["eutectic_K"] if x is None else r["liquidus_K"][0])-y)
        for tag in ("H_anchor", "both"):
            cards = []
            for s, a in zip(pair, anchors):
                t = properties[s]["tm_K"] if tag == "both" else model.fragments(s, a)["card"]["tm_K"]
                cards.append(model.Solid(model.structure(s)[2], t, properties[s]["fusion_J_mol"]))
            e = (model.invariant(cards)[0] if x is None else model.binary(cards, x))-y
            errors[tag+"/"+k].append(e)
            if tag == "both" and x is not None:
                errors["both/compound_K" if compound else "both/simple_K"].append(e)
        if x is not None:
            errors["linear/last_K"].append(x*tm[0] + (1-x)*tm[1] - y)
            errors["max/last_K"].append(max(tm)-y)
    return {k: metrics(e) for k, e in errors.items()}


def pure_check(study, anchors):
    """Score pure melting lines separately, never passing the high points to the mixture law."""
    doc = json.loads(Path("quarantine", study + ".json").read_bytes())
    errors = defaultdict(list)
    seen = set()
    for group in doc["PureOrMixtureData"]:
        if len(group["Component"]) != 1 or not group.get("Variable"):
            continue
        var, = group["Variable"]
        assert var["VariableID"]["VariableType"]["ePressure"] == "Pressure, kPa"
        assert short_chain.kind(group) == "last_K"
        i = group["Component"][0]["RegNum"]["nOrgNum"]
        t, u = anchors[i]
        for pt in group["NumValues"]:
            v, = pt["VariableValue"]
            assert v["nVarNumber"] == var["nVarNumber"]
            p = v["nVarValue"]
            if p <= 20000:
                continue
            assert (i, p) not in seen and p in (40000, 60000, 80000)
            seen.add((i, p))
            value, = pt["PropertyValue"]
            scale = (p-100)/19900
            errors["linear"].append(t+(u-t)*scale-value["nPropValue"])
            errors["log"].append(t*(u/t)**scale-value["nPropValue"])
    assert len(seen) == 3*len(anchors)
    return {k: metrics(e) for k, e in errors.items()}


def pressures(study, family):
    stamp, cards, anchors, traces = panel(study)
    shift, absolute = defaultdict(list), defaultdict(list)
    for (pair, x), observed in traces.items():
        for p in (20000, 40000, 60000, 80000):
            r = model.pressure([cards[i] for i in pair], pair, x, p/1000, anchors,
                               family=family, extrapolation="log_pool")
            base = r["ambient_K"]
            estimates = dict(zero=base, component=r["component_K"], pooled=r["pooled_K"],
                             median=base + (p-100)/19900*median(t-s for s, t in anchors.values()),
                             log_pool=r["estimate_K"])
            estimates.update({"omit_"+str(k): y for k, y in r["omitted_shift_anchor_K"].items()})
            increments = {k: t*expm1(log1p((u-t)/t)*((p-100)/19900)) for k, (t, u) in anchors.items()}
            estimates["pair_only"] = base + mean(increments[k] for k in pair)
            estimates["omit_pair"] = base + mean(v for k, v in increments.items() if k not in pair)
            for key, y in estimates.items():
                groups = [key+"/20"] if p == 20000 else [key]
                if p > 20000 and key == "log_pool":
                    groups += [key+"/"+str(p//1000), key+"/pair_"+"-".join(map(str, pair))]
                for group in groups:
                    shift[group].append((y-base) - (observed[p]-observed[100]))
                    absolute[group].append(y-observed[p])
    assert len(shift["log_pool"]) == (117 if family == "fatty_alcohol" else 69)
    return dict(sha256=stamp, pure_K=pure_check(study, anchors),
                scores={k: dict(shift_K=metrics(e), absolute_K=metrics(absolute[k])) for k, e in shift.items()})


def route():
    cards, keys, grams = recipe()
    s = scenarios()
    window = s["acid_mass_window"]
    assumptions = s["assumptions"]
    designs = estimate(dict(operation="rebalance", inputs=dict(grams=grams, acid_window=window, hold_s=60)))
    outputs = {}
    for name in ("original", "centered", "simultaneous"):
        feed = grams if name == "original" else [[round(v, 3) for v in row] for row in designs[name]["grams"]]
        assert round(sum(map(sum, feed)), 3) == 100
        cases = {}
        for rate, delay in [(0, 0), (.4, 0), (.6, 0), (1, 0), (1, 20)]:
            inputs = dict(assumptions, grams=feed, library={k: vars(p) for k, p in zip(keys, cards)},
                          exchange_g_s=rate, delay_s=delay, acid_window=window)
            r = estimate(dict(operation="history", inputs=inputs))
            mix = r["exchange"]
            fractions = [a/(a+b) for a, b in mix["mixed_g"]]
            # Simulated assays centered at the illustrative composition. Loss can be selective.
            tests = {}
            for loss in (0, .1):
                assay = dict(fraction=fractions[1], error=.003, unrecovered_g=loss)
                test = estimate(dict(operation="assay_window", inputs=dict(grams=feed, acid_window=window,
                                inventory_error_g=0, source="simulated B only", assays=[None, assay])))
                tests[str(loss)] = test["status"]
            cases[f"{rate}@{delay}"] = dict(fractions=fractions, contact=mix["contact"]["status"],
                    paired=r["readout"]["both_visible_then_clear"], B_screen=tests,
                    last_K=[c["last_K"] for c in r["cells"]], entry_g_s=mix["contact"]["entry_g_s"])
        outputs[name] = dict(grams=feed, cases=cases)
    return outputs


def guard_checks(splits, solid_scale=None):
    """Reuse the original 33/31 °C and 4 K separation rules on each new inventory."""
    cards, _, _ = recipe()
    obs = observations({"2014": extract("2014")})

    def cell(row):
        n, m = [g/p.g_mol for g, p in zip(row, cards)]
        x = n/(n+m)
        if solid_scale is None:
            t = model.binary(cards, x)
        else:
            # Hold omega fixed in J/mol throughout each curve, including the temperature search.
            law = Regular(solid_scale*model.R*305.15, 0.)
            t = law.bind(cards, row).transitions(250., 350.)["liquidus_K"]
            assert t is not None
            if solid_scale == 0:
                # Ideal solid at incipient crystallization. Each solid fraction is x_liq/x_sat.
                assert abs(sum(w*exp(-p.fusion(t)[0]) for w, p in zip((x, 1-x), cards))-1) < 1e-9
            if solid_scale == 10:
                assert abs(t-model.binary(cards, x)) < .01
        return dict(x_acid=x, last_C=t-273.15)

    results = {}
    for name, split in splits.items():
        a, b = split["grams"]
        mixed = [sum(column) for column in zip(a, b)]
        states = dict(A=cell(a), B=cell(b), pooled=cell(mixed))
        r = application(states, obs)
        assert "unresolved" not in r
        worst = max(abs(c["error_K"]) for c in r["cells"].values())
        if solid_scale is None:
            results[name] = dict(gap_K=r["gap_K"], screen=r["screen"], accurate=r["accurate"],
                                 pooled_C=r["cells"]["pooled"]["interp_C"], max_error_K=worst)
        else:
            start = [states[k]["last_C"] for k in ("A", "B")]
            finish = states["pooled"]["last_C"]
            results[name] = dict(intact_C=start, pooled_C=finish, hot_liquid=max(start) < 42,
                                 model_screen=min(start) >= 33 and finish <= 31 and min(start)-finish >= 4,
                                 accurate=r["accurate"], max_error_K=worst)
    if solid_scale is not None:
        errors = []
        for point in obs.values():
            x = point["x"]
            if point["ids"] == [1, 4] and x not in (None, 0., 1.):
                row = [cards[0].g_mol*x, cards[1].g_mol*(1-x)]
                errors.append(cell(row)["last_C"]+273.15-point["t"])
        assert len(errors) == 13
        return dict(interior_K=metrics(errors), decisions=results)
    return results


def run():
    if not __debug__:
        raise ValueError("Keep the identity, count and replay checks enabled")
    assert short_score.score() == json.loads((HERE/"short-scores.json").read_bytes())
    splits = route()
    return model.report(heat=fusion(), substitutions=substitutions(), route=splits, guards=guard_checks(splits),
                        mixed_crystals={str(z): guard_checks(splits, z) for z in (0, 1, 2, 3, 4, 6, 10)},
                        alcohol=pressures("acs.jced.5b00330", "fatty_alcohol"),
                        ester=pressures("j.fluid.2014.09.007", "ethyl_ester"))


if __name__ == "__main__":
    if sys.argv[1:] == ["--save"]:
        save(Path("challenge.json"), run())
    elif len(sys.argv) == 1:
        if run() != json.loads((HERE/"challenge.json").read_bytes()):
            raise ValueError("Challenge mismatch. Check source digests, Python version and implementation.")
        print("Matched both masked forecasts, scores, pressure panels, input substitutions and route cases.")
    else:
        raise SystemExit("expected no arguments (check) or --save (new file in working directory)")
