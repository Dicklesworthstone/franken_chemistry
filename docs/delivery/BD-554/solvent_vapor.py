"""Isothermal pressure and vapor composition over the same pair as Lien panel 9."""
from decimal import Decimal
from hashlib import sha256
from math import exp, fsum, log, log1p
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_contact as study
from solvent_contact import trial
from thermal_entropy import entropy_chords, tie_heat, vapor_entropy
from thermal_estimates import DomainError, R, check, report
from thermal_surface import Surface, surface_equilibrium

SOURCE = ("10.1016/j.jct.2012.11.005", "2cdcc973a373f895c1301cec3e7fda2faa4395fb022b956613de45e2b8c560cd")
PAIR = ["cyclohexane", "ethanol"]
T = 323.15
P = 101000
GROUPS = ("original", "dortmund")
ARMS = ("surface", "ideal", *GROUPS)
PURE = {"cyclohexane": ("C110827", "Gaw and Swinton, 1968"),
        "ethanol": ("C64175", "Ambrose and Sprake, 1970")}


def references(component, temperature_K=T):
    cas, author = PURE[component]
    raw = Path("quarantine", cas+".html").read_text(encoding="utf-8")
    check("P = vapor pressure (bar)" in raw and "T = temperature (K)" in raw, "wrong Antoine units")
    table = raw.split('aria-label="Antoine Equation Parameters">')[1].split("</table>")[0]
    chosen, pressures = [], []
    for row in table.split('<tr class="exp">')[1:]:
        cells = re.findall(r'<td class="right-nowrap">([^<]+)</td>', row)
        lo, hi = map(float, cells[0].split(" to "))
        if lo <= temperature_K <= hi:
            a, b, c = map(float, cells[1:])
            p = round(1e5*10**(a-b/(temperature_K+c)), 6)
            pressures.append(p)
            if author in row:
                chosen.append(p)
    check(len(chosen) == 1, "ambiguous pure reference")
    return chosen[0], [min(pressures), max(pressures)]


def panels(doc):
    ids = study.identities(doc)
    check(ids[1] == "XDTMQSROBMDMFD-UHFFFAOYSA-N" and ids[3] == "LFQSCWFLJHTTHZ-UHFFFAOYSA-N",
          "wrong vapor species")
    data = []
    for n in (14, 15):
        g, = (g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == n)
        constraint, = g["Constraint"]
        var, = g["Variable"]
        prop, = g["Property"]
        method = prop["Property-MethodID"]
        check(trial.ids(g) == (1, 3)
              and constraint["ConstraintID"]["ConstraintType"]["eTemperature"] == "Temperature, K"
              and constraint["nConstraintValue"] == Decimal("323.15")
              and var["VariableID"]["VariableType"]["eComponentComposition"] == "Mole fraction"
              and var["VariableID"]["RegNum"]["nOrgNum"] == 1 and var["nVarNumber"] == 1
              and var["VarPhaseID"]["eVarPhase"] == "Liquid" and prop["nPropNumber"] == 1,
              "wrong vapor bath or coordinate")
        if n == 14:
            item = method["PropertyGroup"]["VaporPBoilingTAzeotropTandP"]
            check(item["ePropName"] == "Vapor or sublimation pressure, kPa"
                  and item["eMethodName"] == "Ebulliometric method (Recirculating still)"
                  and prop["PropPhaseID"]["ePropPhase"] == "Liquid", "wrong pressure observable")
        else:
            item = method["PropertyGroup"]["CompositionAtPhaseEquilibrium"]
            check(item["ePropName"] == "Mole fraction" and item["eMethodName"] == "Chromatography"
                  and prop["PropPhaseID"]["ePropPhase"] == "Gas" and method["RegNum"]["nOrgNum"] == 1,
                  "wrong vapor observable")
        rows = {}
        for row in g["NumValues"]:
            v, = row["VariableValue"]
            x = float(v["nVarValue"])
            check(v["nVarNumber"] == 1 and 0 < x < 1 and x not in rows, "ambiguous liquid composition")
            rows[x] = row
        check(len(rows) == 13, "incomplete vapor panel")
        data.append((rows, prop))
    check(data[0][0].keys() == data[1][0].keys(), "unpaired vapor data")
    return data


def project(fractions):
    return dict(pair=PAIR, T_K=T, fractions=sorted(fractions),
                pure_pressure_Pa={k: references(k)[0] for k in PAIR},
                parameters=study.select(study.tables(), GROUPS),
                profiles=study.select(study.profiles(), PAIR))


def predict(inputs):
    check(sha256(trial.encode(inputs)).hexdigest() in (INPUTS, OTHER_INPUTS), "different forecast inputs",
          "Use the original masked projection from project or second-inputs.")
    predictions = {}
    for arm in ARMS:
        rows = predictions[arm] = []
        if arm in GROUPS:
            counts = study.select(study.bath.counts(arm), PAIR)
            at, _ = study._solute_models(PAIR, counts, inputs["parameters"][arm])
            model = at(T)
        for x in inputs["fractions"]:
            z = [x, 1-x]
            try:
                if arm == "surface":
                    state = study.surface_liquid(dict(zip(PAIR, z, strict=True)), P, T, inputs["profiles"])
                    ln = [state["ln_gamma"][k] for k in PAIR]
                elif arm == "ideal":
                    ln = [0., 0.]
                else:
                    ln = model.log_gamma(z, T)
                partial = [f*exp(l)*inputs["pure_pressure_Pa"][k] for k, f, l in zip(PAIR, z, ln, strict=True)]
                p = fsum(partial)
                rows.append(dict(x_first=x, pressure_Pa=round(p, 6), y_first=round(partial[0]/p, 10)))
            except DomainError as exc:
                rows.append(dict(x_first=x, refusal=exc.detail["cause"]))
    return report(predictions=predictions, pair=PAIR, T_K=T,
                  basis="Homogeneous liquid and ideal vapor. Neglect pressure corrections and phase selection.")


INPUTS = "18342576c429694897195d938119887d3186be14f5d2463bb47e946461ec59f9"
FORECAST = "6d57b1967d33d4dd5180a639710dcfc4c37b4409b2d730ca3f53cb165800c2ba"


THESIS = "91e5f9ec719aa21c12e9f34405a9651276b32b28892a2a7021c953a81ca7995c"
OTHER_INPUTS = "6de421a90fbe60f4135f0ca592d10b62bda557365b87bd037764dc3ca8747771"
OTHER_FORECAST = "661c189c8bb021691122895e7aeb9ae8f985ade549a08cb3de0938f4c22587a8"


def thesis():
    pdf = Path("quarantine/c4fd1b0d.pdf").read_bytes()
    check(sha256(pdf).hexdigest() == THESIS, "different Hwengwere thesis")
    page = subprocess.run(["pdftotext", "-layout", "-f", "87", "-l", "87", "-", "-"],
                          input=pdf, check=True, capture_output=True, timeout=15).stdout.decode()
    body = page.split("Table 6-3: Vapour-Liquid Equilibrium Data for Cyclohexane (1) + Ethanol (2) at 323.15 K")[1]
    rows = {}
    for line in body.splitlines()[3:12]:
        # The scan inserts spaces within digits in both pressure and x.
        fields = re.sub(r"(?<=[.\d]) (?=[.\d])", "", line).split()
        check(len(fields) in (3, 6), "unexpected thesis columns")
        for i in range(0, len(fields), 3):
            p, x, y = fields[i:i+3]
            x = float(x)
            check(0 <= x <= 1 and x not in rows, "invalid thesis coordinate")
            rows[x] = p, y
    check(len(rows) == 17 and 0 in rows and 1 in rows, "missing thesis observations")
    return {x: value for x, value in rows.items() if 0 < x < 1}


def replication():
    data = thesis()
    inputs = study.locked(project(data), OTHER_INPUTS)
    forecast = study.locked(predict(inputs), OTHER_FORECAST)
    observed = [((1000*Decimal(data[x][0]), None), (Decimal(data[x][1]), None)) for x in sorted(data)]
    return inputs, forecast["predictions"], observed


def reveal():
    data = panels(study.nap.paper(*SOURCE))
    inputs = study.locked(project(data[0][0]), INPUTS)
    forecast = study.locked(predict(inputs), FORECAST)
    pressures, vapor = (study.measure(rows, prop, scale) for (rows, prop), scale in zip(data, (1000, 1), strict=True))
    check(all(p > u for p, u in pressures) and all(0 < y < 1 for y, _ in vapor), "invalid measurements")
    return inputs, forecast["predictions"], list(zip(pressures, vapor, strict=True))


def compare(xs, rows, measured):
    errors = []
    passed = 0
    for x, row, ((p, _), (y, _)) in zip(xs, rows, measured, strict=True):
        check(x == row["x_first"], "wrong forecast order")
        if "refusal" in row:
            continue
        dp = abs(Decimal(str(row["pressure_Pa"]))-p)
        dy = abs(Decimal(str(row["y_first"]))-y)
        passed += int(dp <= p*Decimal(".05") and dy <= Decimal(".03"))
        errors.append((dp, dy))
    return dict(total=len(xs), predicted=len(errors), joint=passed,
                MAE_Pa=float(sum(e[0] for e in errors)/len(errors)) if errors else None,
                MAE_y=float(sum(e[1] for e in errors)/len(errors)) if errors else None)


def score(secondary=False):
    inputs, predictions, measured = replication() if secondary else reveal()
    results = {k: compare(inputs["fractions"], predictions[k], measured) for k in ARMS}
    primary = results["surface"]
    n = 15 if secondary else 13
    passed = (all(results[k]["predicted"] == n for k in ("surface", *GROUPS)) and primary["joint"] >= n-2
              and all(primary[m] < results[k][m] for m in ("MAE_Pa", "MAE_y") for k in GROUPS))
    return report(results=results, passed=passed, inputs=OTHER_INPUTS if secondary else INPUTS,
                  forecast=OTHER_FORECAST if secondary else FORECAST,
                  basis="Local masked comparison only. MAEs on covered rows, joint misses include refusals.")


def comparison_inputs(inputs, measured, width, dx, correction, vary_pure):
    """Compare at one nominal T and common pressure. The liquid axes are reversed."""
    settings, heat, prop = study.records("alcohol", study.nap.paper(*study.SOURCES["alcohol"]))["9"]
    check(settings["pair"] == PAIR[::-1] and settings["T_K"] == T and settings["pressure_Pa"] == P,
          "different heat reference")
    pure = {k: references(k)[1] if vary_pure else [p, p] for k, p in inputs["pure_pressure_Pa"].items()}

    def interval(v, u):
        return [float(v-width*u), float(v+width*u)]

    vapor = [dict(x_first=[x-dx, x+dx], pressure_Pa=interval(p, dp), y_first=interval(y, dy),
                  ln_correction={k: [-correction, correction] for k in PAIR})
             for x, ((p, dp), (y, dy)) in zip(inputs["fractions"], measured, strict=True)]
    readings = []
    for x, (h, u) in zip(sorted(heat), study.measure(heat, prop, 1000), strict=True):
        z = 1-x
        readings.append(dict(x_first=[z-dx, z+dx], excess_H_J_mol=interval(h, u)))
    return dict(pair=PAIR, T_K=T, pressure_Pa=P, pure_pressure_Pa=pure, vapor=vapor, calorimetry=readings[::-1])


def entropies(inputs, boxes, steps, pair=PAIR, t=T):
    """Numerical model sensitivity, not interval arithmetic."""
    check(type(steps) is int and 1 <= steps <= 256 and 0 < t
          and all(0 < l <= h < 1 for l, h in boxes), "invalid entropy sensitivity grid")
    xs = [l+(h-l)*i/steps for l, h in boxes for i in range(steps+1)]
    model = Surface(pair, study.select(inputs["profiles"], pair))
    np = model.np
    z = np.array([[x, 1-x] for x in xs])
    ln, h = model.states(z, t)
    ideal = [-R*(x*log(x)+(1-x)*log1p(-x)) for x in xs]
    values = {"ideal": ideal, "surface": (h/t-R*np.sum(z*ln, axis=1)+ideal).tolist()}
    for arm in GROUPS:
        counts = study.select(study.bath.counts(arm), pair)
        _, bulk = study._solute_models(pair, counts, inputs["parameters"][arm])
        energy = bulk.at(t)
        values[arm] = []
        for x, s in zip(xs, ideal, strict=True):
            g, h = energy([x, 1-x])[:2]
            values[arm].append(s+(h-g)/t)

    def bands(v):
        chunks = [v[i:i+steps+1] for i in range(0, len(v), steps+1)]
        return [(min(c), max(c)) for c in chunks]

    return {arm: bands(v) for arm, v in values.items()}


def residuals(rows, estimates):
    # For each feed, form allowed S_actual - S_model. A gap between any
    # two intervals rules out even a shared additive entropy offset.
    ranges = [(lo-b, hi-a) for (lo, hi), (a, b) in zip(rows, estimates, strict=True)]
    left, right = max(a for a, _ in ranges), min(b for _, b in ranges)
    return dict(model_low=sum(a > 1e-8 for a, _ in ranges), model_high=sum(b < -1e-8 for _, b in ranges),
                largest_gap_J_mol_K=round(max(0, left, -right), 6),
                contrast_gap_J_mol_K=round(max(0, left-right), 6))


def diagnostic(steps=16):
    inputs, _, measured = reveal()
    results = {}
    for name, args in {
        "nominal": (0, 0., 0., False),
        "reported": (1, 0., 0., False),
        "composition": (1, .005, 0., False),
        "references": (1, .005, 0., True),
        "corrections": (1, .005, .02, True),
        "wide": (2, .005, .05, True),
    }.items():
        request = comparison_inputs(inputs, measured, *args)
        if name == "nominal":
            try:
                vapor_entropy(**request)
            except DomainError as exc:
                check(exc.detail["cause"] == "no vapor composition respects both pure liquids",
                      "unexpected nominal refusal")
                results[name] = dict(refusal=exc.detail["cause"])
                continue
        rows = vapor_entropy(**request)["rows"]
        bands = [row["mixing_S_J_mol_K"] for row in rows]
        estimates = entropies(inputs, [row["x_first"] for row in rows], steps if args[1] else 1)
        results[name] = dict(feeds=len(rows), models={k: residuals(bands, estimates[k]) for k in ARMS})
    return report(results=results, subdivisions=steps, basis="Post-reveal sensitivity only. "
                  "Numerical sampling within each model composition interval. Pressure transfer, vapor "
                  "fugacity, phase identity and joint uncertainty coverage are unverified.")


def composition(steps=16):
    docs = study.documents()
    inputs = study.locked(study.project(docs), study.INPUTS)
    results = {}
    for name in ("aromatic", "alcohol"):
        for panel, (settings, rows, prop) in study.records(name, docs[name]).items():
            results[panel] = {}
            pair, t, p = (settings[k] for k in ("pair", "T_K", "pressure_Pa"))
            heats = [[float(v-2*u), float(v+2*u)] for v, u in study.measure(rows, prop, 1000)]
            for dx in (0., .0005, .005):
                boxes = [[x-dx, x+dx] for x in settings["fractions"]]
                counts = results[panel][str(dx)] = {}
                for arm, bounds in entropies(inputs, boxes, steps if dx else 1, pair, t).items():
                    readings = [dict(x_first=x, excess_H_J_mol=h, mixing_S_J_mol_K=list(b))
                                for x, h, b in zip(boxes, heats, bounds, strict=True)]
                    counts[arm] = len(entropy_chords(pair, t, p, readings)["blocked_indices"])
    return report(results=results, subdivisions=steps, basis="Doubled heat widths. Symmetric mole fraction "
                  "sensitivity cases. Sampled entropy ranges only. Conditional on homogeneity and equilibrium.")


def _contacts(observed, liquids):
    if len(liquids) == 2:
        pair = [r["x_first"] for r in liquids]
        if not observed:
            observed.extend(pair)
        check(max(abs(a-b) for a, b in zip(pair, observed, strict=True)) < 1e-7,
              "cannot pool different predicted tie lines")


def _vapor_plateau(xs, measured, tie, dx, width):
    selected = [row for x, row in zip(xs, measured, strict=True) if tie[0] <= x-dx and x+dx <= tie[1]]
    check(len(selected) >= 2, "insufficient vapor samples on tie line")

    def gap(series):
        return float(max(Decimal(0), max(v-width*u for v, u in series)-min(v+width*u for v, u in series)))

    p, y = zip(*selected, strict=True)
    return dict(included=len(selected), gap_Pa=gap(p), gap_y=gap(y))


def equilibrium():
    """Post-reveal comparison. Assume reported x denotes total liquid inventory."""
    vapor, calorimetry = {}, {}
    for label, source in (("reddy", reveal), ("hwengwere", replication)):
        inputs, predictions, measured = source()
        xs = inputs["fractions"]
        rows, splits, tie = [], 0, []
        for x in xs:
            try:
                out = surface_equilibrium(PAIR, x, P, T, inputs["profiles"],
                                          pure_pressure_Pa=inputs["pure_pressure_Pa"])
            except DomainError as exc:
                rows.append(dict(x_first=x, refusal=exc.detail["cause"]))
            else:
                _contacts(tie, out["liquids"])
                splits += len(out["liquids"]) == 2
                rows.append(dict(x_first=x, pressure_Pa=round(out["condensable_pressure_Pa"], 6),
                                 y_first=round(out["y_first"], 10)))
        vapor[label] = dict(splits=splits, homogeneous=compare(xs, predictions["surface"], measured),
                            equilibrium=compare(xs, rows, measured))
        if label == "reddy" and tie:
            vapor[label]["plateau"] = {str(k): _vapor_plateau(xs, measured, tie, .005, k) for k in (1, 2)}
    docs = study.documents()
    inputs = study.locked(study.project(docs), study.INPUTS)
    frozen = study.locked(study.predict(inputs), study.FORECAST)["predictions"]
    for name in ("aromatic", "alcohol"):
        for panel, (settings, rows, prop) in study.records(name, docs[name]).items():
            pair, t, p = (settings[k] for k in ("pair", "T_K", "pressure_Pa"))
            results, splits, tie = [], 0, []
            for x in settings["fractions"]:
                try:
                    out = surface_equilibrium(pair, x, p, t, study.select(inputs["profiles"], pair))
                except DomainError as exc:
                    results.append(dict(refusal=exc.detail["cause"]))
                else:
                    _contacts(tie, out["liquids"])
                    splits += len(out["liquids"]) == 2
                    results.append(dict(estimate=round(out["excess_H_J_mol"], 6)))
            both = dict(surface=results, homogeneous=frozen[name][panel]["surface"])
            stats = study.compare(study.measure(rows, prop, 1000), both, 200)["models"]
            calorimetry[panel] = dict(splits=splits, pair=pair, homogeneous=stats["homogeneous"],
                                      equilibrium=stats["surface"])
            if tie:
                cases = {}
                for k in (1, 2):
                    readings = [dict(x_first=[x-.005, x+.005], excess_H_J_mol=[float(v-k*u), float(v+k*u)])
                                for x, (v, u) in zip(sorted(rows), study.measure(rows, prop, 1000), strict=True)]
                    test = tie_heat(pair, t, p, tie, readings)
                    cases[str(k)] = dict(included=len(test["included_indices"]), status=test["status"],
                                         extra_J_mol=round(test["extra_half_width_J_mol"], 6))
                calorimetry[panel]["lever_rule"] = cases
    return report(vapor=vapor, heat=calorimetry,
                  basis="Exposed diagnostic only. Treat liquid compositions as bulk feeds. A measured "
                        "layer coordinate alone cannot determine inventory. Numerical phase selection, "
                        "ideal vapor, heat in J/mol, no pressure transfer or phase identification.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "predict":
        out = predict(trial.melt_window.document(sys.stdin))
    elif mode == "project":
        out = project(panels(study.nap.paper(*SOURCE))[0][0])
    elif mode == "second-inputs":
        out = project(thesis())
    elif mode == "replication":
        out = score(secondary=True)
    elif mode == "score":
        out = score()
    elif mode == "entropy":
        out = diagnostic()
    elif mode == "chords":
        out = composition()
    elif mode == "equilibrium":
        out = equilibrium()
    else:
        raise SystemExit("expected project, predict, score, second-inputs, replication, entropy, chords or equilibrium")
    sys.stdout.buffer.write(trial.encode(out))
