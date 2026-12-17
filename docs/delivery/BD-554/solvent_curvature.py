"""Pressure-response contrasts from densities alone, with no calorimetry in the forecast."""
from decimal import Decimal
from fractions import Fraction
from itertools import product
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from solvent_density import TARGETS, study
from thermal_estimates import check, report
from thermal_pressure import pressure_contrasts

SOURCES = {
    "cyclohexane": ("10.1016/j.jct.2014.01.020", "934762634a22c13e5fa66cb811329dd817d66a915d3f741d481e173f09f0f4bb"),
    "1-hexene": ("10.1021/je301301j", "194acc9991576eaee0f6c2d797e1feadbb0e9d12480c2ea139afdb80a9fb87db"),
}
IDS = {"cyclohexane": "XDTMQSROBMDMFD", "1-hexene": "LIKMAJRDDDTEIG"}
# Dataset number, order of the three columns, species whose mole fraction is tabulated.
DENSITY = {"cyclohexane": (4, "xtp", 1), "1-hexene": (5, "ptx", 2)}
HEAT = {"cyclohexane": (6, "tpx", 1), "1-hexene": (7, "xpt", 1)}
PANELS = {"cyclohexane": ("313.15",), "1-hexene": ("293.15", "313.15")}
INPUTS = "a7c317cbda87045cf695c3985b361f93402a587cda53c4874ca7199dca14ff56"
FORECAST = "2dadd5092d09ce7ea8d43cea4e454808832863cfbca6e89132fdb918038dd033"


def panel(doc, solvent, *, heat, reveal=False):
    """Normalize the axes to x(butanol), T in K, pressure in kPa."""
    keys = {1: "LRHPLDYGYMQRHN-UHFFFAOYSA-N", 2: IDS[solvent]+"-UHFFFAOYSA-N"}
    check(len(doc["Compound"]) == 2 and study.identities(doc) == keys, "different compound identities")
    n, order, owner = (HEAT if heat else DENSITY)[solvent]
    g, = (g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == n)
    prop, = g["Property"]
    methods = prop["Property-MethodID"]["PropertyGroup"]
    method = methods["HeatCapacityAndDerivedProp" if heat else "VolumetricProp"]
    check(study.trial.ids(g) == (1, 2) and not g.get("Constraint") and prop["nPropNumber"] == 1
          and prop["ePresentation"] == "Direct value, X" and prop["PropPhaseID"]["ePropPhase"] == "Liquid"
          and method["ePropName"] == ("Molar heat capacity at constant pressure, J/K/mol" if heat else "Mass density, kg/m3")
          and method["eMethodName"] == ("Flow calorimetry" if heat else "Vibrating tube method"),
          "wrong liquid property or method")
    fields = dict(t=("eTemperature", "Temperature, K"), p=("ePressure", "Pressure, kPa"),
                  x=("eComponentComposition", "Mole fraction"))
    check(len(g["Variable"]) == 3, "wrong axis count")
    for i, (axis, name) in enumerate(zip(g["Variable"], order, strict=True), 1):
        key, unit = fields[name]
        v = axis["VariableID"]
        check(axis["nVarNumber"] == i and axis["VarPhaseID"]["eVarPhase"] == "Liquid"
              and v["VariableType"][key] == unit and (name != "x" or v["RegNum"]["nOrgNum"] == owner),
              "wrong axis or mole fraction owner")
    baths = list(map(Decimal, PANELS[solvent]))
    temperatures = set(baths) if heat else {t+h for t in baths for h in (-20, 0, 20)}
    rows = {}
    for row in g["NumValues"]:
        coords = row["VariableValue"]
        check([v["nVarNumber"] for v in coords] == [1, 2, 3], "ambiguous pressure grid")
        values = {k: v["nVarValue"] for k, v in zip(order, coords, strict=True)}
        x, t, p = values["x"], values["t"], values["p"]
        if owner == 2:
            x = 1-x
        if 0 < x < 1 and t in temperatures and p in TARGETS:
            check((x, t, p) not in rows, "repeated pressure cell")
            rows[x, t, p] = row if not heat or reveal else None
    xs = sorted({x for x, _, _ in rows})
    check(len(xs) == (9 if heat or solvent == "cyclohexane" else 5)
          and rows.keys() == set(product(xs, temperatures, TARGETS)), "incomplete pressure panel")
    if heat and not reveal:
        return xs
    values = study.measure(rows, prop, 1)
    check(all(v > u for v, u in values), "nonpositive property interval")
    return dict(zip(sorted(rows), values, strict=True))


def project(doc, solvent):
    rho = panel(doc, solvent, heat=False)
    xs = sorted({x for x, _, _ in rho})
    feeds = [float(x) for x in panel(doc, solvent, heat=True) if xs[0] <= x <= xs[-1]]
    check(len(feeds) == (9 if solvent == "cyclohexane" else 8), "changed density overlap")
    panels = {}
    for bath in PANELS[solvent]:
        temps = [Decimal(bath)+h for h in (-20, 0, 20)]
        profiles = []
        for x in xs:
            rows = []
            for p in TARGETS:
                bounds = [[float(v-u), float(v+u)] for v, u in (rho[x, t, p] for t in temps)]
                rows.append(dict(pressure_Pa=p*1000, density_kg_m3=bounds))
            profiles.append(dict(x_first=float(x), isobars=rows))
        panels[bath] = dict(pair=["1-butanol", solvent], molar_mass_g_mol={"1-butanol": 74.123, solvent: 84.162},
                            T_K=list(map(float, temps)), profiles=profiles, feeds=feeds)
    return panels


def inputs():
    return {s: project(study.nap.paper(*source), s) for s, source in SOURCES.items()}


def predict(data):
    study.locked(data, INPUTS)
    return {s: {t: pressure_contrasts(**args) for t, args in group.items()} for s, group in data.items()}


def compare(data, predictions, obs):
    """Use exact decimal coordinates and values for inclusive threshold ties."""
    t = Decimal(str(data["T_K"][1]))
    feeds = [Decimal(str(x)) for x in data["feeds"]]
    a, b = feeds[0], feeds[-1]
    check(predictions["reference_Pa"] == 1000*TARGETS[0] and predictions["anchors"] == [float(a), float(b)],
          "different reference conditions")
    todo = set(product(feeds[1:-1], TARGETS[1:]))
    errors, baseline = [], []
    resolved = directional = 0
    for row in predictions["path"]:
        x, p = Decimal(str(row["x_first"])), Fraction(row["pressure_Pa"], 1000)
        check((x, p) in todo, "unplanned pressure contrast")
        todo.remove((x, p))
        w = Fraction(x-a)/Fraction(b-a)
        contrast = radius = Fraction(0)
        for z, weight in ((x, 1), (a, w-1), (b, -w)):
            end, de = obs[z, t, p]
            start, ds = obs[z, t, TARGETS[0]]
            contrast += weight*Fraction(end-start)
            radius += abs(weight)*Fraction(de+ds)
        errors.append(abs(Fraction(str(row["estimate"]))-contrast))
        baseline.append(abs(contrast))
        resolved += abs(contrast) > radius
        lo, hi = row["interval"]
        directional += lo > 0 or hi < 0
    check(not todo and errors, "missing pressure contrast")
    n = len(errors)
    hits = sum(e <= 1 for e in errors)
    return dict(n=n, hits=hits, zero_hits=sum(e <= 1 for e in baseline),
                mae=float(sum(errors)/n), zero_mae=float(sum(baseline)/n), max_error=float(max(errors)),
                observation_band_excludes_zero=resolved, density_band_excludes_zero=directional,
                passed=5*hits >= 4*n and sum(errors) < sum(baseline))


def score():
    data = inputs()
    forecast = study.locked(predict(data), FORECAST)
    results = {}
    for s, source in SOURCES.items():
        obs = panel(study.nap.paper(*source), s, heat=True, reveal=True)
        results[s] = {t: compare(data[s][t], forecast[s][t], obs) for t in PANELS[s]}
    return report(inputs=INPUTS, forecast=FORECAST, panels=results,
                  passed=all(v["passed"] for group in results.values() for v in group.values()),
                  basis="Local masking. Each bath requires 80% within 1 J/mol/K and lower MAE than zero "
                        "curvature. Contrasts share anchors. Bands vary source cells independently, "
                        "with no joint coverage or interpolation guarantee.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = inputs()
    elif mode == "predict":
        result = predict(study.trial.melt_window.document(sys.stdin))
    elif mode == "score":
        result = score()
    else:
        raise SystemExit("expected project, predict or score")
    sys.stdout.buffer.write(study.trial.encode(result))
