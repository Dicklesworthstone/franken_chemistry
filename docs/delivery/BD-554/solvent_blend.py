"""Liquid equilibria in ethanol and alkanes. Forecast before reading any mixed pressures."""
from decimal import Decimal
from fractions import Fraction
from hashlib import sha256
from math import log
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_bath as bath
from solvent_bath import MODELS, trial
from thermal_activity import binary_vapor, solute_solubility
from thermal_estimates import DomainError, check, report

PURE = "17945556b5418bc81268765f701d3076799dcc12753812c1ffea4e658a9af76e"
MEASURED = "884e9a08b2a605dd486fdc270fdc0faa58940664a60b2c9dcfbb0f1713b24746"
INPUTS = "1c6e17b520486ff7e6c7e269f21ce07992bb565e8ab6be3a96fb2f615f344853"
FORECAST = "2ede06fbe0554013e4ff400c80ecb5d14837a4960968286a04a9de7a401bf5e8"
DYSHIN = "9828440672981c3952332b4c5958be39d265f73589d1c0549cbe0c037a139985"
ALKANES = ("hexane", "heptane", "octane")
ALCOHOL = "ethanol"


def source(name, digest):
    raw = Path("quarantine", name).read_bytes()
    check(sha256(raw).hexdigest() == digest, "transcription digest mismatch")
    return raw.decode("ascii").splitlines()


def projection():
    pressures = {}
    for line, name in zip(source("hongo-pure.tsv", PURE), (ALCOHOL, *ALKANES), strict=True):
        key, pressure = line.split("\t")
        check(key == name, "unexpected pure solvent identity")
        pressures[key] = int(Decimal(pressure)*1000)
    return dict(T_K=298.15, pure_pressure_Pa=pressures, parameters=bath.parameters())


def model_options(inputs, pair, model):
    if model == "ideal":
        return {}
    inventory = bath.counts(model)
    return dict(counts={k: inventory[k] for k in pair}, parameters=inputs["parameters"][model])


def curve(inputs, solvent, model):
    pair = [ALCOHOL, solvent]
    pure = {k: inputs["pure_pressure_Pa"][k] for k in pair}
    opts = model_options(inputs, pair, model)
    points = []
    for i in range(1, 1000):
        try:
            result = binary_vapor(pair, inputs["T_K"], i/1000, pure, **opts)
        except DomainError as error:
            points.append(dict(refusal=error.detail))
            continue
        points.append(dict(Pa=[round(result["partial_pressure_Pa"][k], 6) for k in pair],
                           phases=len(result["liquids"])))
    return points


def predict(inputs):
    return report(curves={s: {m: curve(inputs, s, m) for m in MODELS} for s in ALKANES},
                  basis="Ethanol first. 999 liquid feed thousandths in order. Pure vapor pressures "
                        "from Table 1. Ideal vapor, no solids, equilibrium liquids.")


def pressures(lines, pure):
    """Audit both partial pressures using y and the two reported activity coefficients."""
    result = {}
    for line in lines:
        solvent, *fields = line.split("\t")
        check(solvent in ALKANES and len(fields) == 6, "expected a complete Hongo row")
        x, p, q, y, a, b = map(Decimal, fields)
        check(0 < x < 1 and x*1000 == int(x*1000) and 0 < y < 1 and min(p, q, a, b) > 0,
              "invalid equilibrium record")
        key = solvent, int(x*1000)
        check(key not in result, "duplicate pressure reading")
        p, q = p*1000, q*1000
        # Each p is rounded to 5 Pa, y to 0.0005 and gamma to 0.005.
        # At fixed x, p/(p+q) is largest at p+5, q-5 and vice versa.
        check(abs(p-y*(p+q)) <= 5+Decimal(".0005")*(p+q), "inconsistent vapor composition")
        for z, pressure, gamma, component in ((x, p, a, ALCOHOL), (1-x, q, b, solvent)):
            ideal = z*pure[component]
            check(abs(pressure-ideal*gamma) <= 5+ideal*Decimal(".005"), "inconsistent activity")
        result[key] = (p, q, y)
    return result


def scores(measured, predictions):
    shared = [k for k in measured if all("Pa" in predictions[m][k] for m in MODELS)]
    results = {}
    for m in MODELS:
        hit = close = covered = 0
        errors, vapor, splits = {}, [], {}
        for key, (p, q, y) in measured.items():
            row = predictions[m][key]
            if "Pa" not in row:
                check("refusal" in row, "missing pressure or refusal")
                continue
            covered += 1
            a, b = (Decimal(str(v)) for v in row["Pa"])
            check(min(a, b) > 0, "invalid predicted pressure")
            pairs = ((p, a), (q, b))
            hit += all(10*max(u, v) <= 11*min(u, v) for u, v in pairs)
            close += all(50*abs(u-v) <= u for u, v in pairs)
            if row["phases"] == 2:
                splits.setdefault(key[0], []).append((p, q))
            if key in shared:
                errors[key] = mean(abs(log(float(v/u))) for u, v in pairs)
                vapor.append(float(abs(y-a/(a+b))))
        by_solvent = {}
        for solvent in sorted({s for s, _ in measured}):
            subset = [e for (s, _), e in errors.items() if s == solvent]
            if subset:
                by_solvent[solvent] = mean(subset)
        results[m] = dict(n=len(measured), covered=covered, both_factor_1_10=hit, both_within_2_pct=close,
                          shared=len(shared), mean_abs_ln=mean(errors.values()) if shared else None,
                          equal_pair_mean_abs_ln=mean(by_solvent.values()) if shared else None,
                          mean_abs_ln_by_solvent=by_solvent, vapor_mae=mean(vapor) if shared else None,
                          split_rows={s: len(v) for s, v in splits.items()})
    d = results["dortmund"]
    d["passed"] = (d["covered"] == len(measured) and 5*d["both_factor_1_10"] >= 4*len(measured)
                   and bool(shared) and len(d["mean_abs_ln_by_solvent"]) == len(set(s for s, _ in measured))
                   and all(d[k] < results[m][k] for m in ("ideal", "original")
                           for k in ("mean_abs_ln", "equal_pair_mean_abs_ln")))
    return results


def plateau(inputs, measured, predictions):
    """Post-reveal. Do measured pressures allow a single tie line where a model predicts one?"""
    results = {}
    for model, points in predictions.items():
        intervals = {}
        for (s, i), row in points.items():
            if row.get("phases") != 2:
                continue
            pair = [ALCOHOL, s]
            state = binary_vapor(pair, inputs["T_K"], i/1000, {k: inputs["pure_pressure_Pa"][k] for k in pair},
                                 **model_options(inputs, pair, model))
            lo, hi = (p["x_first"] for p in state["liquids"])
            check(lo < (i-.5)/1000 and (i+.5)/1000 < hi, "composition rounding reaches a phase boundary")
            # Never pool readings from separate miscibility gaps.
            limits, rows = intervals.setdefault(s, ((lo, hi), []))
            check(max(abs(lo-limits[0]), abs(hi-limits[1])) < 1e-9, "different tie lines")
            rows.append(measured[s, i][:2])
        results[model] = {}
        for s, (_, rows) in intervals.items():
            gaps = [max(Decimal(0), Decimal(".98")*max(v)-Decimal("1.02")*min(v)-10)
                    for v in zip(*rows, strict=True)]
            results[model][s] = dict(rows=len(rows), incompatible=any(gaps), gap_Pa=list(map(float, gaps)))
    return results


def score(*, diagnostic=False):
    inputs = bath.transfer.score.locked(projection(), INPUTS)
    curves = bath.transfer.score.locked(predict(inputs), FORECAST)["curves"]
    measured = pressures(source("hongo.tsv", MEASURED), inputs["pure_pressure_Pa"])
    check([sum(s == solvent for s, _ in measured) for solvent in ALKANES] == [17, 19, 21],
          "incomplete equilibrium tables")
    predictions = {m: {(s, i): curves[s][m][i-1] for s, i in measured} for m in MODELS}
    if diagnostic:
        return report(source="10.1021/je00016a010", measured_sha256=MEASURED, forecast_sha256=FORECAST,
                      plateaus=plateau(inputs, measured, predictions),
                      basis="Post-reveal. Each tie line requires one constant pair of partial pressures. "
                            "Allow 2% of each measurement plus 5 Pa rounding. Ethanol gap first. "
                            "Overlap does not prove a split.")
    return report(source="10.1021/je00016a010", pure_sha256=PURE, measured_sha256=MEASURED,
                  projection_sha256=INPUTS, forecast_sha256=FORECAST, scores=scores(measured, predictions),
                  basis="Local masking, ethanol and alkane partial pressures. Both components per hit. "
                        "Scores on shared rows, refusals miss. Published parameters may reuse measurements. "
                        "Carrier solvents alone do not identify a dissolved solute's activity.")


def blend_compositions(lines):
    """Solute-free heptane mole fraction and moles of naphthalene per kg of solvent."""
    check(len(lines) == 5, "incomplete Dyshin table")
    endpoints = bath.neat_endpoints(lines[0]+"\n"+lines[-1])
    result = {}
    for line in lines[1:-1]:
        u, m = map(Fraction, line.split("\t"))
        check(0 < u < 1 and m > 0 and u not in result, "invalid or duplicate solvent blend")
        mass = (1-u)*46069+u*100205  # mg per mole of solvent blend
        result[u] = m/(m+1000000/mass)
    return result, {name: x for name, (x, _) in endpoints.items()}


def blend_prediction(inputs, model, u, reference):
    names = [bath.SOLUTE, ALCOHOL, "heptane"]
    opts = model_options(inputs, names, model)
    if reference is None:
        opts.update(tm_K=inputs["tm_K"], fusion_J_mol=inputs["fusion_J_mol"])
    else:
        solvent, z = reference
        opts["reference"] = dict(solvent=solvent, x_first=float(z))
    try:
        out = solute_solubility(names[:2], inputs["pressure_Pa"], inputs["T_K"],
                                cosolvent=dict(solvent=names[2], x_in_solvents=float(u)), **opts)
        return dict(x=round(out["x_first"], 12))
    except DomainError as error:
        return dict(refusal=error.detail)


def saturation():
    inputs = bath.transfer.score.locked(bath.project(), bath.INPUTS)
    blends, endpoints = blend_compositions(source("dyshin.tsv", DYSHIN))
    earlier = bath.measurements()
    refs = {"pure": None, "Chang": ("heptane", earlier[98]), "Dickhut": (ALCOHOL, earlier[200]),
            **{"Dyshin_"+k: (k, z) for k, z in endpoints.items()}}
    measured = {u: Decimal(v.numerator)/Decimal(v.denominator) for u, v in blends.items()}
    summary = {}
    for name, ref in refs.items():
        summary[name] = {}
        for model in MODELS:
            guesses = {u: blend_prediction(inputs, model, u, ref) for u in blends}
            summary[name][model] = dict(bath.metrics(measured, guesses), predictions=list(guesses.values()))
    return report(source="10.1134/S0036024408080037", transcription_sha256=DYSHIN,
                  print_sha256=bath.PRINT, projection_sha256=bath.INPUTS, scores=summary,
                  basis="Post-reveal. Three interior mixtures in Table 1 order. Fixed solvent mole ratio "
                        "at 298.15 K, common crystal. Reference arms require a measured saturated solution. "
                        "Predictions are solute mole fractions. No phase confirmation.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = projection()
    elif mode == "predict":
        result = predict(trial.melt_window.document(sys.stdin))
    elif mode in ("score", "plateau"):
        result = score(diagnostic=mode == "plateau")
    elif mode == "saturation":
        result = saturation()
    else:
        raise SystemExit("expected project, predict, score, plateau or saturation")
    sys.stdout.buffer.write(trial.encode(result))
