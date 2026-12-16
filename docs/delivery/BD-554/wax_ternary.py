"""C36 in two solvents. Keep binary references separate from ternary responses."""
from collections import defaultdict
from fractions import Fraction
from math import exp, fsum, log
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import wax_transfer as wax
from thermal_activity import _boltzmann_bound, insertion_order
from thermal_crystal import solid_shift, solid_steps
from wax_transfer import physics, score, trial
from thermal_estimates import R, bounded, check, report

WAX = 14
GROUPS = {15: (13, 10), 16: (11, 10), 17: (11, 15)}
ARMS = ("ideal", "single_ideal", "sites", "insertion", "mean_log")
PROJECTION = "ed2bcf87812404b7c204b9e65c510c316222d780bb18ed44e755888588f59828"
FORECAST = "2abfae58cafec18ad56923875e5c0d54d422729a60638316d5a289243471cdd5"


def rows(doc):
    """Keep mass fraction of total solution distinct from mass fraction of solvent."""
    records = {}
    for group in doc["PureOrMixtureData"]:
        if len(group["Component"]) != 3:
            continue
        number = group["nPureOrMixtureDataNumber"]
        check(number in GROUPS and trial.prop(group) == (trial.SLE, "VISOBS"), "unexpected ternary event")
        a, b = GROUPS[number]
        check(trial.ids(group) == tuple(sorted([WAX, a, b])), "unexpected ternary identities")
        mix, = [c for c in group["Constraint"] if "eSolventComposition" in c["ConstraintID"]["ConstraintType"]]
        field = mix["ConstraintID"]
        check(field["ConstraintType"]["eSolventComposition"] == "Solvent: Mass fraction"
              and field["RegNum"]["nOrgNum"] == a and mix["ConstraintPhaseID"]["eConstraintPhase"] == "Liquid"
              and 0 < mix["nConstraintValue"] < 1, "wrong solvent composition basis")
        reduced = dict(group, Constraint=[c for c in group["Constraint"] if c is not mix])
        for point in group["NumValues"]:
            key = (number, wax.coordinates(reduced, point, WAX), float(mix["nConstraintValue"]))
            check(key not in records, "ambiguous ternary coordinate")
            records[key] = group, point
    check([sum(k[0] == g for k in records) for g in GROUPS] == [6, 6, 2], "incomplete ternary test")
    return dict(sorted(records.items()))


def project(doc):
    # Only already exposed binaries can supply activity anchors.
    inputs = score.locked(wax.project(score.mask({wax.DOI: doc})[wax.DOI]), wax.PROJECTION)
    formulas = {c["RegNum"]["nOrgNum"]: c["sFormulaMolec"] for c in doc["Compound"]}
    anchors = defaultdict(list)
    for (i, j, w), g, pt in wax.rows(doc):
        if i == WAX:
            anchors[str(j)].append([w, trial.value(g, pt)])
    solvents = sorted(set().union(*GROUPS.values()))
    return dict(card=inputs["cards"][str(WAX)], conditions=[list(k) for k in rows(doc)],
                formulas={str(i): formulas[i] for i in [WAX, *solvents]},
                binary={str(i): sorted(anchors[str(i)]) for i in solvents})


def fractions(w, s, masses):
    check(bounded(w, 0, 1) and 0 < w < 1 and bounded(s, 0, 1) and 0 < s < 1,
          "invalid wax or solvent mass fraction")
    check(len(masses) == 3 and all(bounded(m, 1e-6, 1e9) for m in masses), "invalid ternary molar masses")
    n = [v/m for v, m in zip([w, (1-w)*s, (1-w)*(1-s)], masses, strict=True)]
    return [v/fsum(n) for v in n]


def binary_shift(card, x, t):
    """ln gamma from saturation against the stable pure wax form."""
    check(bounded(t, 1, card["tm"]) and 0 < x < 1, "invalid binary anchor")
    drive = card["h"]/R*(1/t-1/card["tm"])
    steps, = solid_steps([card["tm"]], [card["transitions"]])
    return -log(x)-drive-solid_shift(steps, t)


def transfer(z, ga, gb):
    # Independent local environments add Boltzmann weights. A uniform
    # environment instead averages insertion free energies.
    check(bounded(z, 0, 1) and all(bounded(v, -700, 700) for v in (ga, gb)), "invalid solvent insertion data")
    return -log(z*exp(-ga)+(1-z)*exp(-gb)), z*ga+(1-z)*gb


def predict(inputs):
    card = inputs["card"]
    single = {k: v for k, v in card.items() if k != "transitions"}
    properties = {int(i): wax.composition(v) for i, v in inputs["formulas"].items()}
    mw = properties[WAX][0]
    binary = {}
    for name, data in inputs["binary"].items():
        ms = properties[int(name)][0]
        binary[int(name)] = [((w/mw)/(w/mw+(1-w)/ms), t) for w, t in data]
    predictions = []
    for g, w, s in inputs["conditions"]:
        a, b = GROUPS[g]
        masses, sizes = zip(*(properties[i] for i in (WAX, a, b)))
        liquid = fractions(w, s, masses)
        x, xa, xb = liquid
        gamma = trial.Sites([dict(sites=n) for n in sizes]).log_gamma(liquid, None)[0]
        anchors = [min(binary[k], key=lambda p: (abs(log(p[0]/x)), p[0])) for k in (a, b)]
        shifts = transfer(xa/(xa+xb), *(binary_shift(card, *anchor) for anchor in anchors))
        temps = {key: round(trial.saturation(single if key == "single_ideal" else card, log(x)+shift), 8)
                 for key, shift in zip(ARMS, (0, 0, gamma, *shifts), strict=True)}
        predictions.append(dict(key=[g, w, s], wax_x=x, anchor_x=[p[0] for p in anchors], K=temps))
    return report(predictions=predictions,
                  basis="C36 saturation only, same pure path, one liquid, 101.3 kPa, pure pressure difference neglected. "
                        "Insertion and mean_log use measured binary anchors with locally constant ln gamma.")


def metrics(records):
    result = {}
    for arm in ARMS:
        errors = [p["K"][arm]-t for p, t, _ in records]
        result[arm] = dict(mae_K=mean(map(abs, errors)), worst_K=max(map(abs, errors)), bias_K=mean(errors),
                           within_3_K=sum(abs(e) <= 3 for e in errors),
                           in_band=sum(lo <= p["K"][arm] <= hi for p, _, (lo, hi) in records))
    return dict(rows=len(records), arms=result)


def mask(doc):
    masked = score.mask({wax.DOI: doc})[wax.DOI]
    # Restore only the earlier binary readings in the masked input.
    masked["PureOrMixtureData"] = [g for g in masked["PureOrMixtureData"] if len(g["Component"]) == 3]
    masked["PureOrMixtureData"].extend(g for g in doc["PureOrMixtureData"] if len(g["Component"]) != 3)
    return masked


def _inverse_gamma(card, x, band):
    """Outer interval for the solvent insertion weight 1/gamma = x exp(D(T))."""
    path, = solid_steps([card["tm"]], [card["transitions"]])
    events = ((card["tm"], card["h"]), *path)
    check(0 < band[0] <= band[1] <= card["tm"] and 0 < x < 1, "invalid insertion interval")

    def bound(t, upper):
        drive = sum(Fraction(q)/Fraction(R)*(1/Fraction(t)-1/Fraction(u)) for u, q in events if t < u)
        return Fraction(x)/_boltzmann_bound(drive, not upper)

    return bound(band[1], False), bound(band[0], True)


def _weight_range(a, b, target):
    """Intersect [0,1] with both necessary linear inequalities, regardless of slope sign."""
    lo, hi = Fraction(0), Fraction(1)
    for slope, intercept in ((a[0]-b[0], target[1]-b[0]), (b[1]-a[1], b[1]-target[0])):
        if slope > 0:
            hi = min(hi, intercept/slope)
        elif slope < 0:
            lo = max(lo, intercept/slope)
        elif intercept < 0:
            return None
    return (lo, hi) if lo <= hi else None


def diagnose(doc, inputs, predictions):
    """After scoring, test whether temperature uncertainty alone permits the frozen weights."""
    card = inputs["card"]
    masses = {int(k): wax.composition(v)[0] for k, v in inputs["formulas"].items()}
    m = masses[WAX]
    binary = {}
    for (i, j, weight), group, pt in wax.rows(doc):
        if i == WAX and j in masses:
            x = (weight/m)/(weight/m+(1-weight)/masses[j])
            check((j, x) not in binary, "ambiguous binary anchor")
            binary[j, x] = _inverse_gamma(card, x, physics.band(group, pt))
    limits = defaultdict(list)
    nominal = {}
    for (key, (group, pt)), prediction in zip(rows(doc).items(), predictions, strict=True):
        number, _, s = key
        check(list(key) == prediction["key"], "different ternary coordinate")
        a, b = GROUPS[number]
        na, nb = Fraction(s)/Fraction(masses[a]), (1-Fraction(s))/Fraction(masses[b])
        z = na/(na+nb)
        check(nominal.setdefault(number, z) == z, "variable solvent composition")
        required = _inverse_gamma(card, prediction["wax_x"], physics.band(group, pt))
        xa, xb = prediction["anchor_x"]
        limits[number].append(_weight_range(binary[a, xa], binary[b, xb], required))
    result = {}
    for k, intervals in limits.items():
        combined = None
        if all(intervals):
            lo = max(v[0] for v in intervals)
            hi = min(v[1] for v in intervals)
            if lo <= hi:
                combined = [physics.outward(lo, True), physics.outward(hi, False)]
        result[k] = dict(rows=len(intervals), solvent=GROUPS[k][0], nominal_mole_share=float(nominal[k]),
                         excluded=sum(v is None or not v[0] <= nominal[k] <= v[1] for v in intervals),
                         necessary_weight_interval=combined)
    return report(groups=result, basis="Post-reveal. Fixed pure path and projected mole fractions. "
                  "Simultaneous binary and ternary temperature bands. Independent row relaxation of shared "
                  "anchors. Intervals give necessary conditions only. No new predictions or fitted weights.")


def order(doc, inputs, predictions):
    """Use only the frozen compositions, anchor choices and observed temperature intervals."""
    masses = {int(k): wax.composition(v)[0] for k, v in inputs["formulas"].items()}
    mw = masses[WAX]
    binary, mixtures, counts = {}, {}, defaultdict(int)

    def reading(group, pt, x):
        crystals = [p for p in group["PhaseID"] if p["ePhase"] == "Crystal"]
        check(len(crystals) == 1 and crystals[0]["RegNum"]["nOrgNum"] == WAX,
              "expected the C36 crystal annotation")
        g = group["nPureOrMixtureDataNumber"]
        counts[g] += 1
        return f"{g}/{counts[g]}", dict(temperature_K=physics.band(group, pt), x_solute=[x, x])

    for (i, j, w), g, pt in sorted(wax.rows(doc), key=lambda row: row[0]):
        if i == WAX and j in masses:
            x = (w/mw)/(w/mw+(1-w)/masses[j])
            check((j, x) not in binary, "ambiguous binary coordinate")
            name, row = reading(g, pt, x)
            binary[j, x] = name, dict(row, solvent=str(j))
    anchors = {}
    for (key, (group, pt)), pred in zip(rows(doc).items(), predictions, strict=True):
        check(list(key) == pred["key"], "unmatched insertion coordinate")
        g, _, s = key
        a, b = GROUPS[g]
        na, nb = Fraction(s)/Fraction(masses[a]), (1-Fraction(s))/Fraction(masses[b])
        z = na/(na+nb)
        pair = []
        for j, x in zip((a, b), pred["anchor_x"], strict=True):
            name, row = binary[j, x]
            anchors[name] = row
            pair.append(name)
        name, row = reading(group, pt, pred["wax_x"])
        mixtures[name] = dict(row, binary=pair, first_share=[physics.outward(z, True), physics.outward(z, False)])

    def stress(records):
        result = {}
        for name, row in records.items():
            x = Fraction(row["x_solute"][0])
            result[name] = dict(row, x_solute=[physics.outward(x*19/20, True), physics.outward(x*21/20, False)])
        return result

    return report(nominal=insertion_order("C36", 101300, anchors, mixtures),
                  stress=insertion_order("C36", 101300, stress(anchors), stress(mixtures)),
                  basis="Post-reveal. IDs are group/row in increasing wax mass fraction, starting at one. "
                        "Stress allows ±5% relative solute mole fractions at fixed selected anchors and solvent shares. "
                        "ThermoML crystal annotations are conditional, not independent identification.")


def replay(*, diagnostic=False, check_order=False):
    doc = wax.document()
    inputs = score.locked(project(mask(doc)), PROJECTION)
    out = score.locked(predict(inputs), FORECAST)
    check(project(doc) == inputs, "ternary response leakage")
    if check_order:
        return order(doc, inputs, out["predictions"])
    if diagnostic:
        return diagnose(doc, inputs, out["predictions"])
    records, by_group = [], defaultdict(list)
    for (key, (group, pt)), prediction in zip(rows(doc).items(), out["predictions"], strict=True):
        check(key == tuple(prediction["key"]), "unmatched ternary prediction")
        record = prediction, trial.value(group, pt), physics.band(group, pt)
        records.append(record)
        by_group[key[0]].append(record)
    result = metrics(records)
    for arm, values in result["arms"].items():
        values["passes"] = (values["mae_K"] <= 3 and values["within_3_K"] >= 12 and
                            (arm not in ("insertion", "mean_log") or values["mae_K"] < result["arms"]["ideal"]["mae_K"]))
    return report(**result, groups={k: metrics(v) for k, v in by_group.items()},
                  basis="Same-paper historical transfer. Binary observations exposed. No independent custody. "
                        "The gate uses all 14 ternary readings. " + out["basis"])


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        output = project(mask(wax.document()))
    elif mode == "predict":
        output = predict(score.locked(trial.melt_window.document(sys.stdin), PROJECTION))
    elif mode == "score":
        output = replay()
    elif mode == "diagnose":
        output = replay(diagnostic=True)
    elif mode == "order":
        output = replay(check_order=True)
    else:
        raise SystemExit("expected project, predict, score, diagnose or order")
    sys.stdout.buffer.write(trial.encode(output))
