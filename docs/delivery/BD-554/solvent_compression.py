"""Out-of-publication test of the locked 5 MPa mixture Cp transfer."""
from decimal import Decimal
from itertools import product
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from solvent_density import SECOND_ARMS, TARGETS, passes, study, summarize, transfer
from thermal_estimates import check, report

SOURCE = ("10.1016/j.jct.2011.08.012", "39e6c048e60aafcd5d6cc94028cb0ad67626b9a971e6e6894a7bdb3d1250739c")
KEYS = {1: "JVSWJIKNEAIKJW-UHFFFAOYSA-N", 2: "LRHPLDYGYMQRHN-UHFFFAOYSA-N"}
# The paper title says iso-octane, the archive specifies 2-methylheptane.
# This protocol uses the common formula mass and no isomer-specific model.
PAIR = ["1-butanol", "C8H18"]
MASSES = dict(zip(PAIR, [74.123, 114.232], strict=True))
TEMPS = tuple(map(Decimal, ("273.15", "293.15", "313.15", "333.15")))
BATHS = TEMPS[1:3]
INPUTS = "15d54f880787a2ec9c6e2957d012f2d0d8ce321c8e210bc5738e5ebe8229bb7d"
FORECAST = "601a0b42eae7c14d26ecf7029cb2f1e32267fe0eec0305944cbe05cc65310270"


def source():
    return study.nap.paper(*SOURCE)


def panel(doc, n, *, reveal=False):
    """Read only selected cells, with pressure in kPa and x defined by butanol."""
    components = {1: (1,), 2: (1,), 3: (2,), 4: (2,), 6: (1, 2), 7: (1, 2)}[n]
    heat = n in (1, 3, 6)
    g, = (r for r in doc["PureOrMixtureData"] if r["nPureOrMixtureDataNumber"] == n)
    prop, = g["Property"]
    methods = prop["Property-MethodID"]["PropertyGroup"]
    spec = methods["HeatCapacityAndDerivedProp" if heat else "VolumetricProp"]
    check(study.trial.ids(g) == components and prop["nPropNumber"] == 1 and not g.get("Constraint")
          and prop["ePresentation"] == "Direct value, X" and prop["PropPhaseID"]["ePropPhase"] == "Liquid"
          and spec["ePropName"] == ("Molar heat capacity at constant pressure, J/K/mol" if heat else "Mass density, kg/m3")
          and spec["eMethodName"] == ("Flow calorimetry" if heat else "Vibrating tube method"),
          "different pressure study observable")
    axes = [("eTemperature", "Temperature, K"), ("ePressure", "Pressure, kPa")]
    if len(components) == 2:
        axes.append(("eComponentComposition", "Mole fraction"))
        check(g["Variable"][-1]["VariableID"]["RegNum"]["nOrgNum"] == 2, "expected butanol fractions")
    check(len(g["Variable"]) == len(axes), "wrong number of pressure study axes")
    for i, (axis, (key, units)) in enumerate(zip(g["Variable"], axes, strict=True), 1):
        check(axis["nVarNumber"] == i and axis["VarPhaseID"]["eVarPhase"] == "Liquid"
              and axis["VariableID"]["VariableType"][key] == units, "incorrect pressure study units")
    temps = BATHS if heat else TEMPS
    levels = TARGETS if n != 6 else TARGETS[1:] if reveal else TARGETS[:1]
    rows = {}
    for row in g["NumValues"]:
        coord = row["VariableValue"]
        check([v["nVarNumber"] for v in coord] == list(range(1, 1+len(axes))), "wrong coordinate order")
        t, p, *feed = (v["nVarValue"] for v in coord)
        if t in temps and p in levels:
            x = feed[0] if feed else components[0]-1
            check((not feed or 0 < x < 1) and (x, t, p) not in rows, "ambiguous pressure cell")
            rows[x, t, p] = row
    xs = {x for x, _, _ in rows}
    check(len(xs) == (9 if len(components) == 2 else 1) and rows.keys() == set(product(xs, temps, levels)),
          "incomplete pressure grid")
    values = study.measure(rows, prop, 1)
    check(all(v > u for v, u in values), "nonpositive density or Cp interval")
    return dict(zip(sorted(rows), values, strict=True))


def project(doc):
    check(len(doc["Compound"]) == 2 and study.identities(doc) == KEYS, "changed butanol study identity")
    rho = panel(doc, 2) | panel(doc, 4) | panel(doc, 7)
    pure = panel(doc, 1) | panel(doc, 3)
    initial = panel(doc, 6)

    def interval(z, t, p):
        v, u = rho[z, t, p]
        return [float(v-u), float(v+u)]

    out = {}
    for index, bath in enumerate(BATHS):
        temps = TEMPS[index:index+3]
        profiles = []
        for x in sorted({z for z, _, _ in rho}):
            rows = [dict(pressure_Pa=1000*p, density_kg_m3=[interval(x, t, p) for t in temps]) for p in TARGETS]
            profiles.append(dict(x_first=float(x), isobars=rows))
        feeds = [dict(x_first=float(x), initial_Cp=float(v)) for (x, t, _), (v, _) in sorted(initial.items())
                 if t == bath]
        out[str(bath)] = dict(pair=PAIR, T_K=list(map(float, temps)), profiles=profiles, feeds=feeds,
                              pure_Cp=[[float(pure[z, bath, p][0]) for p in TARGETS] for z in (1, 0)])
    return dict(molar_mass_g_mol=MASSES, panels=out)


def predict(inputs):
    study.locked(inputs, INPUTS)
    predictions = {k: transfer(dict(inputs, T_K=v["T_K"]), v, TARGETS) for k, v in inputs["panels"].items()}
    return report(predictions=predictions, basis="5 MPa mixture Cp plus measured pure Cp changes and integrated "
                  "excess volume from three temperatures. x is 1-butanol. C8H18 identity unresolved. J/mol/K.")


def compare(observations, predictions):
    targets = {(float(x), str(t), int(p)*1000): v for (x, t, p), (v, _) in observations.items()}
    errors = {}
    for t, rows in predictions.items():
        errors[t] = []
        for row in rows:
            coord = (row["x_first"], t, row["pressure_Pa"])
            check(coord in targets, "duplicate or unknown target")
            observed = targets.pop(coord)
            errors[t].append((row["matched"], {k: Decimal(str(row[k]))-observed for k in SECOND_ARMS}))
    check(not targets and set(errors) == set(map(str, BATHS)), "incomplete replication")
    pooled = [r for group in errors.values() for r in group]
    matched = [r for r in pooled if r[0]]
    check(len(matched) == 12, "different exact-x subset")
    results = {key: summarize(group, SECOND_ARMS) for key, group in errors.items()}
    return report(panels=results, overall=summarize(pooled, SECOND_ARMS), matched=summarize(matched, SECOND_ARMS),
                  passed=all(passes(r, {}, SECOND_ARMS, 27, 22) for r in results.values()),
                  inputs=INPUTS, forecast=FORECAST, basis="Each temperature requires 22/27 within 1 J/mol/K "
                  "and strictly smaller MAE than every control. Local masking. No isomer or phase claim.")


def score():
    doc = source()
    forecast = study.locked(predict(project(doc)), FORECAST)
    return compare(panel(doc, 6, reveal=True), forecast["predictions"])


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = project(source())
    elif mode == "predict":
        result = predict(study.trial.melt_window.document(sys.stdin))
    elif mode == "score":
        result = score()
    else:
        raise SystemExit("expected project, predict or score")
    sys.stdout.buffer.write(study.trial.encode(result))
