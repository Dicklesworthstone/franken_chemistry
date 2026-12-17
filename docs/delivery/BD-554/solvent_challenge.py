"""Naphthalene in isooctane and five alcohols. The predictor sees no mixed solubilities."""
from decimal import Decimal
from hashlib import sha256
import json
from math import exp, isfinite, log
from pathlib import Path
from statistics import mean
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_bath as bath
from solvent_bath import MODELS, nap, trial
from solvent_blend import source
from thermal_activity import _binary_vapor_liquid, _solute_models, solute_solubility
from thermal_crystal import _ternary_curvature_floor
from thermal_estimates import DomainError, check, report

DOI = "10.1021/je7005049"
TARGET = "79cffc6de015b0a1515c494849797c9f5342af2fc64a8d718f3a6a306efc42f3"
INPUTS = "4c72db33cfabe899f296934e2abc5d6fe8df320b6d6aed1e1e9a3490f575fb63"
FORECAST = "da821d1a3b4277c6241b50e7aad2a5d21131ce3e671d86877b46f52611f98190"
SPLIT = "d0214590bdccac54e60eab1e074d977235f2d631e10ecf7d5542f0498c5d5f46"
CONTACTS = "8e19311276c3546e144ecacf7effa7349d454cbdf261bd6450073a3c73e266d0"
SDS56 = "72c8d6cdd07672003f4bddcd962dd78687cd0f426ebc14f7f29ab4f1478b31d2"
DENSITY = "ea45b90e00e9b890127913cdd80d720f7aecec312f6f86a3a42b8319690d32a3"
LIQUIDS = {
    "10.1021/je2011314": ("de7a46197bcd5f21b51173550724638241dc8b3a1a2e8b7197d062dda8cc120a", [2, 6, 5, 4]),
    "10.1016/j.fluid.2013.06.021": ("131a96a26f86d02092d3e00280f750167cd8b9b037a3ba5f5afd7ee6508fc69f", [7, 3])}
SPECIES = {
    1: ("naphthalene", "UFWIBTONFRDIAS", 128.174), 2: ("isooctane", "NHTMVDHEPJAVLT", 114.232),
    3: ("1-butanol", "LRHPLDYGYMQRHN", 74.123), 4: ("1-propanol", "BDERNNFJNOPAEC", 60.096),
    5: ("ethanol", "LFQSCWFLJHTTHZ", 46.069), 6: ("methanol", "OKKJLVBELUTLKV", 32.042),
    7: ("2-propanol", "KFZMGEQAYNKOFK", 60.096)}
ALCOHOLS = (6, 5, 4, 7, 3)
N, ISO = SPECIES[1][0], SPECIES[2][0]


def identities(doc):
    return {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}


def volumes():
    """Pure molar volumes in cm³/mol at 298.15 K and 101.325 kPa."""
    result = {}
    for doi, (digest, ids) in LIQUIDS.items():
        doc = nap.paper(doi, digest)
        keys = identities(doc)
        for k in ids:
            name, block, mass = SPECIES[k]
            j, = [i for i in keys if keys[i] == block+"-UHFFFAOYSA-N"]
            group, = [g for g in doc["PureOrMixtureData"] if trial.ids(g) == (j,)
                      and g["Property"][0]["Property-MethodID"]["PropertyGroup"].get(
                          "VolumetricProp", {}).get("ePropName") == "Mass density, kg/m3"]
            row, = group["NumValues"]
            value, = row["PropertyValue"]
            check(group["Property"][0]["PropPhaseID"]["ePropPhase"] == "Liquid"
                  and [v["nVarNumber"] for v in row["VariableValue"]] == [1, 2]
                  and [v["VariableID"]["VariableType"][key] for v, key in
                       zip(group["Variable"], ["eTemperature", "ePressure"], strict=True)]
                  == ["Temperature, K", "Pressure, kPa"]
                  and [float(v["nVarValue"]) for v in row["VariableValue"]] == [298.15, 101.325],
                  "density state mismatch")
            result[name] = 1000*mass/float(value["nPropValue"])
    return result


def apparent_volume(m, neat, saturated):
    """One kg solvent, m moles solute and densities in g/cm³."""
    check(min(m, neat, saturated) > 0, "invalid density reference")
    volume = ((1000+m*SPECIES[1][2])/saturated-1000/neat)/m
    check(isfinite(volume) and volume > 0, "invalid apparent solute volume")
    return volume


def to_molarity(x, solvent_volume, solute_volume):
    return 1000*x/((1-x)*solvent_volume+x*solute_volume)


def to_fraction(c, solvent_volume, solute_volume):
    check(0 < c*solute_volume < 1000 and min(c, solvent_volume) > 0, "incompatible molarity and volumes")
    return c*solvent_volume/(1000-c*solute_volume+c*solvent_volume)


def inventory(model):
    counts = bath.counts(model)
    counts[ISO] = {"CH3": 5, "CH2": 1, "CH": 1, "C": 1}
    if model == "lle":
        # This separate table has no CH3OH subgroup. Its groups 6 and
        # 7 are specific propanols. Only the methanol panel is supported.
        return {N: counts[N], ISO: counts[ISO], "methanol": {"CH3": 1, "OH": 1}}
    counts["methanol"] = {"CH3OH": 1}
    counts["2-propanol"] = {"CH3": 2, "CH": 1, "OH (S)" if model == "dortmund" else "OH": 1}
    return {s: counts[s] for s, _, _ in SPECIES.values()}


def groups(doc):
    """Check compound, endpoint operator, solvent ratio and independent variables."""
    keys = identities(doc)
    check(keys == {k: block+"-UHFFFAOYSA-N" for k, (_, block, _) in SPECIES.items()}
          and len(keys) == len(doc["Compound"]), "unexpected solvent identities")
    binary, ternary = {}, {}
    for g in doc["PureOrMixtureData"]:
        p, = g["Property"]
        prop = p["Property-MethodID"]
        solvents = {r["nOrgNum"] for r in p["Solvent"]["RegNum"]}
        # Binary records omit the property RegNum. The sole nonsolvent
        # must be the identified crystal. Ternary rows name it explicitly.
        check(1 not in solvents and set(trial.ids(g)) == solvents | {1} and len(trial.ids(g)) == len(solvents)+1
              and (prop.get("RegNum", {}).get("nOrgNum") == 1 or (len(solvents) == 1 and "RegNum" not in prop))
              and prop["PropertyGroup"]["CompositionAtPhaseEquilibrium"]["ePropName"]
              == "Amount concentration (molarity), mol/dm3"
              and p["PropPhaseID"]["ePropPhase"] == "Liquid"
              and [(r["ePhase"], r.get("RegNum", {}).get("nOrgNum")) for r in g["PhaseID"]]
              == [("Liquid", None), ("Crystal", 1)], "wrong property or phase")
        if len(solvents) == 1:
            k, = solvents
            row, = g["NumValues"]
            check(k not in binary and [v["VariableID"]["VariableType"][key] for v, key in
                  zip(g["Variable"], ["eTemperature", "ePressure"], strict=True)]
                  == ["Temperature, K", "Pressure, kPa"]
                  and [float(r["nVarValue"]) for r in row["VariableValue"]] == [298.15, 101],
                  "unexpected neat-solvent state")
            binary[k] = row
            continue
        k, = solvents-{2}
        var, = g["Variable"]
        constraints = g["Constraint"]
        check(2 in solvents and k not in ternary and var["VariableID"]["RegNum"]["nOrgNum"] == 2
              and var["VariableID"]["VariableType"]["eSolventComposition"] == "Solvent: Mole fraction"
              and [r["ConstraintID"]["ConstraintType"][key] for r, key in
                   zip(constraints, ["ePressure", "eTemperature"], strict=True)] == ["Pressure, kPa", "Temperature, K"]
              and [float(r["nConstraintValue"]) for r in constraints] == [101, 298.15],
              "different mixture condition or composition basis")
        panel = {}
        for row in g["NumValues"]:
            value, = row["VariableValue"]
            u = float(value["nVarValue"])
            check(value["nVarNumber"] == var["nVarNumber"] and 0 <= u <= 1 and u not in panel,
                  "invalid or duplicate solvent ratio")
            panel[u] = row
        check(len(panel) == 11 and 0 in panel and 1 in panel, "incomplete mixture panel")
        ternary[k] = panel
    check(set(ternary) == set(ALCOHOLS) and set(binary) == set(ALCOHOLS) | {2}, "missing solvent")
    return binary, ternary


def project(doc):
    binary, ternary = groups(doc)
    inputs = bath.transfer.score.locked(bath.project(), bath.INPUTS)
    inputs["parameters"] = bath.parameters(branched=True)
    inputs["pressure_Pa"] = 101000
    del inputs["solvents"]
    refs = []
    for line in source("dyshin-density.tsv", DENSITY):
        zero, neat, m, sat = map(float, line.split("\t"))
        check(zero == 0, "wrong neat-solvent row")
        refs.append(apparent_volume(m, neat, sat))
    neat = {}
    for k, row in binary.items():
        prop, = row["PropertyValue"]
        neat[SPECIES[k][0]] = float(prop["nPropValue"])
    ratios = {SPECIES[k][0]: sorted(u for u in panel if 0 < u < 1) for k, panel in ternary.items()}
    return dict(inputs, v=volumes(), solute_v=refs, neat=neat, ratios=ratios)


def panel(inputs, alcohol, model, reference, solute_volume, *, split=False, contacts=None):
    check(model != "lle" or alcohol == "methanol", "LLE transfer is limited to methanol")
    opts = {}
    if model != "ideal":
        counts = inventory(model)
        opts.update(counts={k: counts[k] for k in (N, alcohol, ISO)}, parameters=inputs["parameters"][model])
    va, vi = inputs["v"][alcohol], inputs["v"][ISO]
    if reference:
        c = inputs["neat"][alcohol]
        opts["reference"] = dict(solvent=alcohol, x_first=to_fraction(c, va, solute_volume))
    else:
        opts.update(tm_K=inputs["tm_K"], fusion_J_mol=inputs["fusion_J_mol"])
    predictions = []
    for u in inputs["ratios"][alcohol]:
        try:
            state = solute_solubility([N, alcohol], inputs["pressure_Pa"], inputs["T_K"],
                                       cosolvent=dict(solvent=ISO, x_in_solvents=u), allow_liquid_split=split, **opts)
        except DomainError as error:
            predictions.append(dict(refusal=error.detail))
            continue
        c = to_molarity(state["x_first"], (1-u)*va+u*vi, solute_volume)
        point = dict(c=round(c, 10))
        if "liquids" in state:
            point["phase_count"] = len(state["liquids"])
            if contacts is not None:
                contacts.append([phase["mole_fractions"][k] for phase in state["liquids"]
                                 for k in (N, alcohol, ISO)])
        predictions.append(point)
    return predictions


def predict(inputs, *, split=False):
    results = {}
    for name, ratios in inputs["ratios"].items():
        ca, ci = inputs["neat"][name], inputs["neat"][ISO]
        rows = {"two_endpoints": [dict(c=round(exp((1-u)*log(ca)+u*log(ci)), 10)) for u in ratios]}
        for model in MODELS:
            for reference in (True, False):
                arm = ("one_" if reference else "pure_")+model
                rows[arm] = panel(inputs, name, model, reference, mean(inputs["solute_v"]), split=split)
                if model == "dortmund" and reference:
                    for i, v in enumerate(inputs["solute_v"]):
                        rows[f"volume_{i}"] = panel(inputs, name, model, reference, v, split=split)
        results[name] = rows
    phase = "one or two equilibrium liquids" if split else "homogeneous liquid"
    return report(predictions=results, basis="Naphthalene mol/dm3 in increasing isooctane solvent mole fraction. "
                  f"One solute solid and {phase}. Estimated additive volumes, near-ambient pressure.")


def observations(doc):
    binary, ternary = groups(doc)
    for g in doc["PureOrMixtureData"]:
        p, = g["Property"]
        uncertainty = p["CombinedUncertainty"]
        check(p["nPropNumber"] == uncertainty["nCombUncertAssessNum"] == 1
              and uncertainty["nCombUncertLevOfConfid"] == 95, "unexpected uncertainty definition")

    def read(row):
        value, = row["PropertyValue"]
        unc = value["CombinedUncertainty"]
        c, width = value["nPropValue"], unc["nCombExpandUncertValue"]
        check(value["nPropNumber"] == unc["nCombUncertAssessNum"] == 1
              and c > 0 and width > 0, "wrong concentration or uncertainty")
        return Decimal(c), Decimal(width)

    result = {}
    for k, points in ternary.items():
        for u, solvent in ((0, k), (1, 2)):
            check(read(points[u])[0] == read(binary[solvent])[0], "inconsistent pure-solvent endpoints")
        result[SPECIES[k][0]] = [read(points[u]) for u in sorted(points) if 0 < u < 1]
    return result


def metrics(rows, *, percent=100):
    # Scale the volume, not the amount. Cross multiply at the tolerance boundary.
    errors = []
    hits = bands = splits = 0
    for (c, width), prediction in rows:
        if "refusal" in prediction:
            continue
        a, b = Decimal(str(prediction["c"]))*100, c*percent
        hits += 5*max(a, b) <= 6*min(a, b)
        bands += abs(a-b) <= width*percent
        errors.append(abs(log(a/b)))
        splits += prediction.get("phase_count") == 2
    return dict(n=len(rows), covered=len(errors), refused=len(rows)-len(errors), splits=splits,
                factor_1_20=hits, in_band=bands, mean_abs_log=mean(errors) if errors else None)


def summarize(obs, forecasts):
    check(obs.keys() == forecasts.keys(), "solvent mismatch")
    results = {}
    arms = ["two_endpoints", "volume_0", "volume_1"]
    for prefix in ("one_", "pure_"):
        arms.extend(prefix+m for m in MODELS)
    for arm in arms:
        by = {name: list(zip(values, forecasts[name][arm], strict=True)) for name, values in obs.items()}
        rows = [r for part in by.values() for r in part]
        results[arm] = dict(metrics(rows), solvents={s: metrics(part) for s, part in by.items()})
        if arm in ("one_dortmund", "volume_0", "volume_1"):
            results[arm]["volume_stress"] = {str(p): metrics(rows, percent=p) for p in (98, 102)}
    for prefix in ("one_", "pure_"):
        keys = [prefix+m for m in MODELS]
        common = [(s, i) for s, values in obs.items() for i in range(len(values))
                  if all("c" in forecasts[s][key][i] for key in keys)]
        for key in keys:
            results[key]["shared"] = metrics([(obs[s][i], forecasts[s][key][i]) for s, i in common])
        d = results[prefix+"dortmund"]
        d["passed"] = (d["covered"] == d["n"] == 45 and d["factor_1_20"] >= 36
                       and d["mean_abs_log"] <= log(1.2) and bool(common)
                       and all(d["shared"]["mean_abs_log"] < results[prefix+m]["shared"]["mean_abs_log"]
                               for m in ("ideal", "original")))
    return results


def shape_test(rows):
    """Necessary conditions with fixed T, P, phase identities and tie endpoints."""
    bands = [(c-width, c+width) for c, width in rows]
    # For a nondecreasing selection every earlier lower endpoint must
    # be <= every later upper endpoint. Reversing tests a decreasing one.
    def gap(seq):
        return max([Decimal(0)] + [lo-hi for i, (lo, _) in enumerate(seq) for _, hi in seq[i+1:]])

    # A single phase sampled consistently must fit every band. Even if
    # the sampled phase changes, only two concentrations are available.
    chosen = []
    for lo, hi in sorted(bands, key=lambda p: p[1]):
        if not chosen or chosen[-1] < lo:
            chosen.append(hi)
    up, down = gap(bands), gap(bands[::-1])
    return dict(n=len(rows), rising_gap=float(up), falling_gap=float(down),
                monotone_possible=min(up, down) == 0, minimum_distinct_readings=len(chosen))


def tie_lines(inputs, obs, forecasts):
    """Post-reveal check. A volume-weighted mean of two fixed molarities is monotone in the feed."""
    result = {}
    for name, arms in forecasts.items():
        for arm in ("one_dortmund", "one_original", "pure_dortmund", "pure_original"):
            rows = [value for value, point in zip(obs[name], arms[arm], strict=True)
                    if point.get("phase_count") == 2]
            if not rows:
                continue
            basis, model = arm.split("_")
            contacts = []
            points = panel(inputs, name, model, basis == "one", mean(inputs["solute_v"]),
                           split=True, contacts=contacts)
            check(points == arms[arm] and len(contacts) == len(rows)
                  and all(max(x)-min(x) < 1e-9 for x in zip(*contacts, strict=True)), "different tie lines")
            result.setdefault(name, {})[arm] = shape_test(rows)
    return result


def score():
    doc = nap.paper(DOI, TARGET)
    locked = bath.transfer.score.locked
    inputs = locked(project(doc), INPUTS)
    primary = locked(predict(inputs), FORECAST)
    split = locked(predict(inputs, split=True), SPLIT)
    obs = observations(doc)
    return report(source=DOI, source_sha256=TARGET, projection_sha256=INPUTS, primary_sha256=FORECAST,
                  secondary_sha256=SPLIT, primary=summarize(obs, primary["predictions"]),
                  secondary=summarize(obs, split["predictions"]),
                  post_reveal_tie_lines=tie_lines(inputs, obs, split["predictions"]),
                  basis="Mixed concentrations only. All ten endpoint copies agree. One means measured alcohol "
                        "reference. Pure uses fusion. Two endpoints interpolates log molarity. For predicted splits "
                        "only overall molarity is compared. The measurement may sample a single phase. "
                        "Tie-line gaps in mol/dm3 use the reported expanded bands at fixed conditions and feeds. "
                        "No verified phase identity or exclusion from parameter training.")


def carrier_contacts(inputs, t):
    """Isooctane mole fractions at the two contacts, before introducing any solute."""
    result = {}
    names = [ISO, "methanol"]
    for model in ("original", "dortmund"):
        groups = inventory(model)
        at, bulk = _solute_models(names, {k: groups[k] for k in names}, inputs["parameters"][model])
        liquid, profile = at(t), bulk.at(t)
        pairs = set()
        for i in range(1, 100):
            _, phases = _binary_vapor_liquid(i/100, liquid, profile, t)
            if len(phases) == 2:
                pairs.add(tuple(round(x, 10) for x, _ in phases))
        check(len(pairs) == 1, "expected a single resolved methanol miscibility gap")
        result[model] = sorted(pairs)
    return result


def cloud_points(francis, kiser):
    """SDS 56 printed pp 200 and 202 use different component conventions."""
    def row(text, author):
        check(text.split()[0] == {"Francis": "200", "Kiser": "202"}[author] and author in text
              and "Methanol;" in text and "Trimethylpentane;" in text, "wrong binary cloud point page")
        line, = [r.split() for r in text.splitlines() if r.split()[:1] == ["25"]]
        return list(map(Decimal, line[1:]))

    def audit(mass_pct, x_iso):
        m = mass_pct/Decimal("114.232")
        n = (100-mass_pct)/Decimal("32.042")
        check(0 < mass_pct < 100 and 0 < x_iso < 1 and abs(x_iso-m/(m+n)) < Decimal(".001"),
              "inconsistent cloud point mass and mole fractions")

    w1, w2, x1, x2 = row(francis, "Francis")
    _, w, x = row(kiser, "Kiser")
    # Francis gives methanol, hydrocarbon-rich liquid first. Kiser
    # gives isooctane in the methanol-rich liquid only.
    audit(100-w1, 1-x1)
    audit(100-w2, 1-x2)
    audit(w, x)
    check(x1 < x2, "reversed liquid phase assignment")
    return (1-x2, 1-x1), x


def solvent_exchange(inputs, model, observed):
    """Can a homogeneous liquid be locally stable anywhere in each concentration band?"""
    names = [N, "methanol", ISO]
    counts = inventory(model)
    at, _ = _solute_models(names, {k: counts[k] for k in names}, inputs["parameters"][model])
    t = inputs["T_K"]
    bounds = _ternary_curvature_floor(at(t), t)
    result = []
    for i, (u, (c, width)) in enumerate(zip(inputs["ratios"]["methanol"], observed, strict=True), 1):
        volume = (1-u)*inputs["v"]["methanol"]+u*inputs["v"][ISO]
        # Inverting c with a volume multiplier f is equivalent to
        # inverting f*c in the additive model. z increases with c and V_s.
        lo = to_fraction(float(c-width)*.98, volume, min(inputs["solute_v"]))
        hi = to_fraction(float(c+width)*1.02, volume, max(inputs["solute_v"]))
        grid = [lo+(hi-lo)*j/64 for j in range(65)]
        points = [[z, (1-z)*(1-u), (1-z)*u] for z in grid]
        upper = max(bounds([a, b], exchange_upper=True) for a, b in zip(points, points[1:]))
        check(isfinite(upper), "unresolved solvent curvature")
        if upper < 0:
            result.append(dict(interior_row=i, curvature_upper=round(upper, 8)))
    return result


def carrier():
    doc = nap.paper(DOI, TARGET)
    inputs = bath.transfer.score.locked(project(doc), INPUTS)
    t = inputs["T_K"]
    contacts = carrier_contacts(inputs, t)
    raw = (json.dumps(contacts, sort_keys=True)+"\n").encode()
    check(sha256(raw).hexdigest() == CONTACTS, "binary solvent forecast changed")
    source_pdf = Path("quarantine/SDS-56.pdf").read_bytes()
    check(sha256(source_pdf).hexdigest() == SDS56, "SDS print digest mismatch")
    pages = subprocess.run(["pdftotext", "-layout", "-f", "224", "-l", "226", "-", "-"],
                           input=source_pdf, check=True, stdout=subprocess.PIPE, timeout=60).stdout.decode().split("\f")
    pair, other = cloud_points(pages[0], pages[2])
    observations_at_feed = observations(doc)["methanol"]
    stress = [carrier_contacts(inputs, t+delta) for delta in (-.2, .2)]
    results = {}
    for model, (predicted,) in contacts.items():
        low, high = map(lambda z: Decimal(str(z)), predicted)
        errors = [low-pair[0], high-pair[1]]
        results[model] = dict(contacts=predicted, francis_signed_errors=list(map(float, errors)),
                              both_within_0_05=all(abs(e) <= Decimal(".05") for e in errors),
                              kiser_signed_error=float(low-other),
                              temperature_stress=[p[model][0] for p in stress],
                              unstable_with_solute=solvent_exchange(inputs, model, observations_at_feed))
    return report(forecast_sha256=CONTACTS, print_sha256=SDS56, ternary_sha256=TARGET, models=results,
                  basis="Binary solvent contacts at 298.15 K, isooctane mole fraction, predicted minus measured. "
                        "Ideal predicts no split. Pressure, dryness and training exclusion unconfirmed. "
                        "Post-reveal checks at -0.2 and +0.2 K and solvent exchange in homogeneous saturated "
                        "mixtures at nominal feeds, expanded concentration bands and volume sensitivity. "
                        "Negative curvature rules out local stability in the model. Other rows remain unresolved.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = project(nap.paper(DOI, TARGET))
    elif mode in ("predict", "split"):
        result = predict(trial.melt_window.document(sys.stdin), split=mode == "split")
    elif mode == "score":
        result = score()
    elif mode == "carrier":
        result = carrier()
    else:
        raise SystemExit("expected project, predict, split, score or carrier")
    sys.stdout.buffer.write(trial.encode(result))
