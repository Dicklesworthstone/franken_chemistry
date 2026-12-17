"""Masked vapor forecasts at the temperature of the ethanol heat-capacity test."""
from decimal import Decimal
from hashlib import sha256
from math import exp, fsum
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_vapor as prior
from solvent_vapor import GROUPS, PAIR, references, study, trial
from thermal_activity import binary_vapor
from thermal_entropy import tie_vapor, vapor_reference_ceiling
from thermal_estimates import DomainError, R, check, report
from thermal_response import surface_response, tie_drift
from thermal_surface import surface_equilibrium

SOURCE = "40b3538ffeecbf16f73d9d45529965c53ad7b2b1221b92533e7b16a3308807c4"
INPUTS = "fb2dd40b95e4c9f2c226802f912f55fcf74f87e3ae01eb200042c5ae9750f924"
FORECAST = "e5534d61d2c3d54548b679a11e262a122f5a087c565a6204e379f9572f9594d2"
T = 313.15
P = 100000
ARMS = ("surface", "homogeneous", "ideal", *GROUPS)
SCALES = (1, 2, 5)


def table():
    pdf = Path("quarantine/63ba1e3b.pdf").read_bytes()
    check(sha256(pdf).hexdigest() == SOURCE, "different Avoseh thesis")
    page = subprocess.run(["pdftotext", "-layout", "-f", "104", "-l", "104", "-", "-"],
                          input=pdf, check=True, capture_output=True, timeout=15).stdout.decode()
    title = "Table 5-14: Vapour-liquid equilibrium data for cyclohexane (1) + ethanol (2) at 313.15"
    check(page.count(title) == 1, "wrong phase table")
    lines = page.split(title)[1].splitlines()
    check(len(lines) > 21 and lines[1].strip() == "K.a"
          and lines[2].split() == ["P(kPa)", "x1", "y1", "γ1", "γ2"]
          and lines[21].strip() == "a", "unexpected table layout")
    return [line.split() for line in lines[3:21]]


def fractions(rows):
    check([len(r) for r in rows] == [4]+[5]*16+[4], "unexpected phase columns")
    xs = [float(r[1]) for r in rows]
    check(xs[0] == 0 and xs[-1] == 1 and all(a < b for a, b in zip(xs[:-1], xs[1:], strict=True)),
          "missing or ambiguous liquid fractions")
    return xs[1:-1]


def project(rows):
    offsets = sorted({0, *SCALES, *(-k for k in SCALES)})
    grid = [round(T+i*0.06, 2) for i in offsets]
    return dict(pair=PAIR, T_K=T, fractions=fractions(rows),
                grid=[dict(T_K=t, pure_pressure_Pa={k: references(k, t)[0] for k in PAIR}) for t in grid],
                parameters=study.select(study.bath.parameters(), GROUPS),
                counts={k: study.select(study.bath.counts(k), PAIR) for k in GROUPS},
                profiles=study.profiles(names=PAIR))


def point(inputs, arm, x, state):
    t, pure = state["T_K"], state["pure_pressure_Pa"]
    try:
        if arm == "homogeneous":
            mix = dict(zip(PAIR, [x, 1-x], strict=True))
            ln = study.surface_liquid(mix, P, t, inputs["profiles"])["ln_gamma"]
            partial = [mix[k]*exp(ln[k])*pure[k] for k in PAIR]
            p = fsum(partial)
            y, liquids = partial[0]/p, [x]
        else:
            if arm == "surface":
                result = surface_equilibrium(PAIR, x, P, t, inputs["profiles"], pure_pressure_Pa=pure)
            else:
                args = {} if arm == "ideal" else dict(counts=inputs["counts"][arm],
                                                       parameters=inputs["parameters"][arm])
                result = binary_vapor(PAIR, t, x, pure, **args)
            p, y = result["condensable_pressure_Pa"], result["y_first"]
            liquids = [round(r["x_first"], 9) for r in result["liquids"]]
        return dict(x_first=x, pressure_Pa=round(p, 5), y_first=round(y, 9), liquids=liquids)
    except DomainError as exc:
        return dict(x_first=x, refusal=exc.detail["cause"])


def predict(inputs):
    study.locked(inputs, INPUTS)
    nominal, = (s for s in inputs["grid"] if s["T_K"] == T)
    forecasts = {k: [point(inputs, k, x, nominal) for x in inputs["fractions"]] for k in ARMS}
    grid = [dict(T_K=s["T_K"], **point(inputs, "surface", .5, s)) for s in inputs["grid"]]
    return report(pair=PAIR, T_K=T, predictions=forecasts, midpoint=grid,
                  basis="Overall liquid fractions before vapor withdrawal. Ideal vapor, negligible liquid "
                        "pressure dependence. Homogeneous surface control suppresses phase selection.")


def reveal():
    rows = table()
    inputs = project(rows)
    forecast = study.locked(predict(inputs), FORECAST)
    measured = [((1000*Decimal(r[0]), Decimal(20)), (Decimal(r[2]), Decimal(".002"))) for r in rows[1:-1]]
    check(all(p > dp and dy < y < 1-dy for (p, dp), (y, dy) in measured), "invalid vapor observations")
    return inputs, forecast, measured, (rows[-1], rows[0])


def passes(results):
    primary = results["surface"]
    return (all(results[k]["predicted"] == results[k]["total"] == 16 for k in ARMS)
            and primary["joint"] >= 13
            and all(primary[m] < results[k][m] for m in ("MAE_Pa", "MAE_y") for k in GROUPS))


def score():
    inputs, forecast, measured, _ = reveal()
    results = {k: prior.compare(inputs["fractions"], forecast["predictions"][k], measured) for k in ARMS}
    return report(results=results, passed=passes(results), inputs=INPUTS, forecast=FORECAST,
                  basis="Local masked comparison. Refusals count as misses. MAEs on returned rows only.")


def bands(xs, measured, dx, scale):
    def interval(v, half):
        return [float(v-half), float(v+half)]

    return [dict(x_first=interval(Decimal(str(x)), dx), pressure_Pa=interval(p, dp*scale),
                 y_first=interval(y, dy*scale))
            for x, ((p, dp), (y, dy)) in zip(xs, measured, strict=True)]


def sensitivity(inputs, grid, boxes, scale):
    # Restrict to the common interior over the sampled temperatures.
    # A Lipschitz bound L would allow a range at most 2 L delta_T.
    dt = scale*0.06
    samples = [r for r in grid if round(abs(r["T_K"]-T), 2) <= dt]
    check(all(len(r.get("liquids", [])) == 2 for r in samples), "unresolved split across temperature grid")
    tie = [max(r["liquids"][0] for r in samples), min(r["liquids"][1] for r in samples)]
    test = tie_vapor(PAIR, T, tie, boxes)
    result = dict(tie=tie, interior_rows=test["interior_rows"])
    for field in ("pressure_Pa", "y_first"):
        required = 2*test["bulk"][field]["extra_half_width"]
        values = [r[field] for r in samples]
        result[field] = dict(required_span=round(required, 10), minimum_rate_per_K=round(required/(2*dt), 10),
                             sampled_span=round(max(values)-min(values), 10))
    # Both selected Antoine functions increase across the interval.
    # Pad the rounded pure inputs by a micro-Pa on each side.
    temp = [samples[0]["T_K"], samples[-1]["T_K"]]
    cold, hot = [s["pure_pressure_Pa"] for s in inputs["grid"] if s["T_K"] in temp]
    pure = {k: [cold[k]-1e-6, hot[k]+1e-6] for k in PAIR}
    selected = [boxes[i] for i in test["interior_rows"]]
    check(len(selected) >= 2, "insufficient vapor samples inside the split")
    width = max(r["x_first"][0] for r in selected)-min(r["x_first"][1] for r in selected)
    check(width > 0, "overlapping feed boxes")
    result["minimum_width_covering_feeds"] = width
    result["drift"] = {}
    for correction in (0, .05, .1):
        limit = tie_drift(PAIR, temp, [r["y_first"] for r in selected], pure, correction,
                          profiles=inputs["profiles"])
        result["drift"][str(correction)] = dict(
            peak_at_least_J_mol=round(limit["minimum_peak_abs_heat_slope_J_mol"], 5),
            minimum_width_at_most=round(limit["surface"]["upper_bound_on_minimum_width"], 9))
        if correction == 0:
            spans = limit["surface"]["contact_span_J_mol"].values()
            cap = max(spans)/width+min(spans)
            result["peak_at_most_if_covering_J_mol"] = round(cap, 5)
            result["necessary_correction_span_if_covering"] = round(max(
                0., limit["minimum_log_odds_span"]-limit["pure_log_ratio_allowance"]
                -cap*(temp[1]-temp[0])/(R*temp[0]*temp[1])), 9)
    return result


def reference_test(forecast, measured):
    results = {}
    for name, rows in forecast["predictions"].items():
        panel = []
        for row, ((p, _), (y, _)) in zip(rows, measured, strict=True):
            panel.append(dict(predicted_pressure_Pa=row["pressure_Pa"], predicted_y_first=row["y_first"],
                              pressure_Pa=[float(p*Decimal(".95")), float(p*Decimal("1.05"))],
                              y_first=[float(y-Decimal(".03")), float(y+Decimal(".03"))]))
        results[name] = vapor_reference_ceiling(PAIR, T, panel)["maximum_joint_hits"]
    singles = [Decimal(str(row["y_first"]))-y
               for row, (_, (y, _)) in zip(forecast["predictions"]["surface"], measured, strict=True)
               if len(row["liquids"]) == 1]
    return dict(joint_ceilings=results, single_liquid_rows=len(singles),
                single_liquid_y_error_range=[float(f(singles)) for f in (min, max)])


def diagnostic():
    inputs, forecast, measured, endpoints = reveal()
    references_tested = reference_test(forecast, measured)
    mid = forecast["midpoint"]
    nominal, = (r for r in mid if r["T_K"] == T)
    check(len(nominal.get("liquids", [])) == 2, "missing nominal tie")
    slopes = []
    for r in mid:
        a, b = surface_response(PAIR, .5, P, r["T_K"], inputs["profiles"])["liquids"]
        slopes.append((b["excess_H_J_mol"]-a["excess_H_J_mol"])/(b["x_first"]-a["x_first"]))
    avoseh = {}
    for k in SCALES:
        boxes = bands(inputs["fractions"], measured, k*Decimal(".002"), k)
        avoseh[str(k)] = dict(fixed=tie_vapor(PAIR, T, nominal["liquids"], boxes, anchor=.5),
                              temperature=sensitivity(inputs, mid, boxes, k))
    # Exposed pure endpoint comparison. Never enter these pressures in the forecast.
    pure, = (s["pure_pressure_Pa"] for s in inputs["grid"] if s["T_K"] == T)
    offsets = {name: round(float(1000*Decimal(row[0]))-pure[name], 6)
               for name, row in zip(PAIR, endpoints, strict=True)}
    old, _, measured = prior.reveal()
    state = surface_equilibrium(PAIR, .5, prior.P, prior.T, old["profiles"])
    tie = [round(r["x_first"], 9) for r in state["liquids"]]
    reddy = {str(k): tie_vapor(PAIR, prior.T, tie, bands(old["fractions"], measured, Decimal(".005"), k),
                               anchor=.5) for k in (1, 2)}
    return report(avoseh=avoseh, reddy=reddy, avoseh_minus_reference_Pa=offsets, reference_test=references_tested,
                  sampled_heat_slope_J_mol=[round(f(slopes), 5) for f in (min, max)],
                  basis="Exposed diagnostic. Avoseh multiples of standard u, Reddy multiples of reported "
                        "widths at fixed x +/-0.005. Separate isotherms. Drift estimates require the "
                        "branch to persist. Sampled temperature spans are not continuous bounds. "
                        "No transfer to calorimetry pressure or proof of phase identity.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        out = project(table())
    elif mode == "predict":
        out = predict(trial.melt_window.document(sys.stdin))
    elif mode == "score":
        out = score()
    elif mode == "diagnostic":
        out = diagnostic()
    else:
        raise SystemExit("expected project, predict, score or diagnostic")
    sys.stdout.buffer.write(trial.encode(out))
