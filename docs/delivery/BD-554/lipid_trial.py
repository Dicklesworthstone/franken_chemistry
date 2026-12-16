"""Project masked ThermoML inputs or predict from that projection alone. See LIPID.md."""
from collections import defaultdict
from decimal import Decimal
from hashlib import sha256
import json
from math import fsum, isclose, log
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import liquidus
import melt_window
import thermal_crystal
from thermal_estimates import bounded, check, report

LIPID = "10.1021/acs.jced.8b01200"
SOURCES = {
    LIPID: ("587d99a9fc07c6a0f3a805f671cf491d62e7f1fd291bc572c069529cd3982af3",
            94.6, [11, 11, 51, 57, 63], ["NOOLISFMXDJSKH", "MGSRCZKZVOBKFT", "DUXYWXYOBMKGIN",
                                        "PVNIQBQSYATKKL", "DCXXMTOCNZCJGO"]),
    "10.1016/j.tca.2006.03.011": ("c922d83565c1b59c461a8aa611cfb06fdcfa76e6b52b2d38893b38f9bcb8bd2c",
                                 101, [10, 20, 25, 36], ["UFWIBTONFRDIAS", "CBFCDTFDPHXCNY",
                                                        "YKNWIILGEFFOPE", "YDLYQMBWCWFRAI"]),
    "10.1016/j.tca.2016.10.003": ("5ee5720a464d3d7fbbd43243c67cb6f15d8ea77f7ec07cd63522294c92907a6b",
                                 100, [9, 20, 24, 50], ["SIKJAQJRHWYJAI", "CBFCDTFDPHXCNY",
                                                       "POOSGDOYLQNASK", "PFLUOWJPZLHUEA"]),
}
SLE = "Solid-liquid equilibrium temperature, K"
EUT = "Eutectic temperature, K"
HEAT = "Molar enthalpy of transition or fusion, kJ/mol"
MODELS = ("ideal", "sites")
BATHS = (40, 50, 58, 66)
# Nominal g/mol from C=12.011, H=1.008, O=15.999. Index follows ThermoML.
MASS = [12.011*c + 1.008*h + 15.999*o for c, h, o in
        [(10, 20, 1), (10, 14, 1), (45, 86, 6), (51, 98, 6), (57, 110, 6)]]


def encode(value):
    return (json.dumps(value, sort_keys=True, allow_nan=False, separators=(",", ":"))+"\n").encode()


def documents():
    docs = {}
    for doi, (digest, *_) in SOURCES.items():
        raw = (Path("quarantine")/(doi.split("/")[1]+".json")).read_bytes()
        check(sha256(raw).hexdigest() == digest, "source changed", "Restore the original ThermoML file.")
        docs[doi] = json.loads(raw, parse_float=Decimal)
    return docs


def ids(group):
    return tuple(sorted(c["RegNum"]["nOrgNum"] for c in group["Component"]))


def prop(group):
    field, = group["Property"]
    description, = (v for v in field["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict))
    return description["ePropName"], description.get("sMethodName")


def value(group, point):
    result, = point["PropertyValue"]
    check(result["nPropNumber"] == group["Property"][0]["nPropNumber"], "property mismatch")
    return float(result["nPropValue"])


def conditions(group, pt, pressure):
    pair = ids(group)
    variables = {v["nVarNumber"]: v for v in group["Variable"]}
    values = pt["VariableValue"]
    check(len(variables) == len(values) == len(group["Variable"])
          and variables.keys() == {v["nVarNumber"] for v in values}, "ambiguous independent variables")
    pressures, fractions = [], []
    for item in group.get("Constraint", []):
        check(item["ConstraintID"]["ConstraintType"].get("ePressure") == "Pressure, kPa", "wrong constraint")
        pressures.append(item["nConstraintValue"])
    for item in values:
        var = variables[item["nVarNumber"]]
        key = var["VariableID"]
        units = key["VariableType"]
        if units.get("ePressure") == "Pressure, kPa":
            pressures.append(item["nVarValue"])
        else:
            who = key["RegNum"]["nOrgNum"]
            check(units.get("eComponentComposition") == "Mole fraction" and who in pair
                  and var["VarPhaseID"]["eVarPhase"] == "Liquid", "not a liquid mole fraction")
            x = Decimal(str(item["nVarValue"]))
            fractions.append(x if who == pair[0] else 1-x)
    check(pressures == [Decimal(str(pressure))] and len(fractions) == 1 and 0 <= fractions[0] <= 1,
          "invalid pressure or composition")
    return float(fractions[0])


def project(docs):
    """No mixture PropertyValue, phase IDs, group order, abstracts or eutectic coordinates."""
    check(docs.keys() == SOURCES.keys(), "incomplete source set")
    projected = {}
    for doi, doc in docs.items():
        _, pressure, sizes, names = SOURCES[doi]
        keys = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"][:14] for c in doc["Compound"]}
        check(doc["Citation"]["sDOI"] == doi and keys == dict(enumerate(names, 1)), "identity mismatch")
        cards = [dict(sites=s) for s in sizes]
        grid = defaultdict(set)
        tm = "Triple point temperature, K" if doi == LIPID else "Normal melting temperature, K"
        for group in doc["PureOrMixtureData"]:
            pair = ids(group)
            name, method = prop(group)
            if len(pair) == 1 and name in (HEAT, tm):
                phases = {p["ePhase"] for p in group["PhaseID"]}
                if "Liquid" not in phases:
                    continue
                check(phases in ({"Crystal", "Liquid", "Air at 1 atmosphere"},
                                 {"Crystal 1", "Liquid", "Air at 1 atmosphere"}), "ambiguous pure event")
                pt, = group["NumValues"]
                card = cards[pair[0]-1]
                field = "h" if name == HEAT else "tm"
                check(field not in card, "ambiguous pure property")
                card[field] = value(group, pt)*(1000 if field == "h" else 1)
            if len(pair) == 2 and name == SLE:
                check(method == "DTA", "unexpected method")
                for pt in group["NumValues"]:
                    x = conditions(group, pt, pressure)
                    if 0 < x < 1:
                        grid[pair].add(x)
        expected = {(1, 2), (1, 3), (1, 4)} if doi != LIPID else {(1, 3), (1, 4), (1, 5), (2, 4)}
        check(grid.keys() == expected and all(c.keys() == {"h", "tm", "sites"} for c in cards),
              "incomplete phase panel")
        projected[doi] = dict(cards=cards, curves=[dict(pair=list(pair), x=sorted(grid[pair]))
                                                  for pair in sorted(grid)])
    return projected


class Sites:
    """Athermal lattice entropy, one equal-volume site per non-hydrogen atom."""
    def __init__(self, cards):
        self.sizes = [c["sites"] for c in cards]
        check(self.sizes and all(type(n) is int and 1 <= n <= 10**6 for n in self.sizes),
              "expected positive integer lattice site counts")

    def log_gamma(self, x, t):
        check(len(x) == len(self.sizes) and all(bounded(z, 0, 1) for z in x)
              and abs(fsum(x)-1) <= 1e-10, "invalid lattice mole fractions")
        mean = liquidus.dot(x, self.sizes)
        return [log(r/mean)+1-r/mean for r in self.sizes]


def saturation(card, ln_activity):
    """Highest saturation temperature among constant-heat crystal continuations."""
    check(bounded(card["h"], 1e-6, 1e9) and bounded(card["tm"], 1e-6, 1e6)
          and bounded(ln_activity, -1e9, 0), "invalid pure data or activity")
    h = card["h"]
    s = h/card["tm"] - melt_window.R*ln_activity
    result = 1/(1/card["tm"]-melt_window.R*ln_activity/h)
    path = card.get("transitions")
    steps, = thermal_crystal.solid_steps([card["tm"]], [path] if path is not None else None)
    for t, q in steps:
        h += q
        s += q/t
        result = max(result, h/s)
    return result


def predict(cards, x, model):
    check(model in MODELS, "unknown entropy model")
    tms, heats = ([c[k] for c in cards] for k in ("tm", "h"))
    sites = Sites(cards) if model == "sites" else None
    transitions = [c.get("transitions") for c in cards]
    temp = thermal_crystal.path_liquidus(x, tms, heats, (1., max(tms)+1), groups=sites,
                                         solid_transitions=transitions if any(p is not None for p in transitions) else None)
    # Closed form independently checks the zero found by chemical-potential bisection.
    gamma = sites.log_gamma(x, temp) if sites else [0]*len(x)
    branches = [saturation(c, log(z)+g) for c, z, g in zip(cards, x, gamma, strict=True)]
    check(isclose(temp, max(branches), rel_tol=1e-11), "inconsistent root")
    return round(temp, 8), branches


def minimum(cards, model):
    """Find the pure-crystal crossing on the binary liquidus."""
    l, r = 0., 1.
    for _ in range(50):
        x = (l+r)/2
        t, (a, b) = predict(cards, [x, 1-x], model)
        if a > b:
            r = x
        else:
            l = x
    check(abs(a-b) < 1e-7, "unresolved crossing")
    return dict(x=round(x, 8), K=t)


def forecast(projection):
    studies = {}
    for doi, study in projection.items():
        curves = []
        for curve in study["curves"]:
            pair = curve["pair"]
            cards = [study["cards"][i-1] for i in pair]
            tms = [c["tm"] for c in cards]
            estimates = []
            for x in curve["x"]:
                fractions = [x, 1-x]
                row = dict(x=x, linear=round(liquidus.dot(fractions, tms), 8), high=max(tms))
                for model in MODELS:
                    t, (a, b) = predict(cards, fractions, model)
                    row[model] = t
                    row[model+"_last"] = pair[int(b > a)]
                estimates.append(row)
            curves.append(dict(pair=pair, temperatures=estimates,
                               crossing={m: minimum(cards, m) for m in MODELS} if doi == LIPID else {}))
        studies[doi] = curves
    return report(studies=studies, candidate=design(projection[LIPID]["cards"]))


def margin(temp_K, stage):
    # Stage 1 must clear after the first bath and by the second, etc.
    return min((temp_K-273.15-bath)*(1 if i < stage else -1) for i, bath in enumerate(BATHS))


def design(cards):
    stock = cards[:2]
    result = {}
    for model in MODELS:
        stock_t, _ = predict(stock, [.5, .5], model)
        cells = []
        for i in (3, 4, 5):
            solids = [*stock, cards[i-1]]
            ratios = []
            for dose in (3.92, 4., 4.08):
                moles = [dose/2, dose/2, 1.]
                mass = [n*MASS[j] for n, j in zip(moles, (0, 1, i-1), strict=True)]
                temp, branches = predict(solids, [n/fsum(moles) for n in moles], model)
                row = dict(dose=dose, K=temp, margin_K=round(margin(temp, i-2), 8),
                           last=[1, 2, i][branches.index(max(branches))])
                if dose == 4:
                    row["mass_percent"] = [round(100*g/fsum(mass), 6) for g in mass]
                    if model == "ideal":
                        paths = [c.get("transitions") for c in solids]
                        states = thermal_crystal.transition_partition(
                            mass, [MASS[j] for j in (0, 1, i-1)], [c["tm"] for c in solids],
                            [c["h"] for c in solids], [b+273.15 for b in BATHS],
                            paths if any(p is not None for p in paths) else None)["states"]
                        row["liquid_mass_fraction"] = [round(s["liquid_mass_fraction"][0], 8) for s in states]
                ratios.append(row)
            cells.append(dict(lipid=i, estimates=ratios))
        result[model] = dict(stock_K=stock_t, cells=cells,
                             passes=stock_t < 298.15 and all(r["margin_K"] >= 1 for c in cells
                                                              for r in c["estimates"]))
    return result


if __name__ == "__main__":
    if sys.argv[1:] == ["project"]:
        output = project(documents())
    elif sys.argv[1:] == ["predict"]:
        output = forecast(melt_window.document(sys.stdin))
    else:
        raise SystemExit("usage: lipid_trial.py project | lipid_trial.py predict")
    sys.stdout.buffer.write(encode(output))
