"""A target-free control panel for extrapolation to odd chains and normal paraffins."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from crystal_score import bradley, document, fingerprint, pinned
from crystal_trial import chain, model, save
# Preserve the locked comparison including the odd acids now refused by the calculator.
from thermal import _trial_melting as melting
from thermal_crystal import LIMIT_K, melting as local

# Separate anchor and target sets. The predictor rejects even one extra measurement.
ACID = "(=O)O"
ANCHORS = {s: (9, 13, 17) for s in (ACID, "O")}
ANCHORS[""] = (8, 9, 12, 13, 16, 17, 20, 21)
CAS = {
    ACID: {7: "111148", 11: "112378", 15: "1002842", 19: "646300"},
    "O": {7: "111706", 11: "112425", 15: "629765", 19: "1454848"},
    "": {6: "110543", 7: "142825", 10: "124185", 11: "1120214", 14: "629594",
         15: "629629", 18: "593453", 19: "629925", 22: "629970", 23: "638675", 24: "646311"},
}
INPUT = Path("series-input.json")
OUTPUT = Path("series-forecast.json")


def structures(spec):
    return {"C"*n + group for group, counts in spec.items() for n in counts}


def mask():
    allowed = structures(ANCHORS)
    assert len(allowed) == 14 and allowed.isdisjoint(structures(CAS))
    return bradley(allowed)[0]


def forecast(anchors):
    model.check(isinstance(anchors, dict) and anchors.keys() == structures(ANCHORS),
                "calibration panel changed or contains a target")
    rows = {}
    for key in sorted(structures(CAS)):
        n, group = chain(key, exploratory=True)
        candidates = [i for i in ANCHORS[group] if i % 2 == n % 2]
        i, j = sorted(candidates, key=lambda i: (abs(i-n), i))[:2]
        a, b = ("C"*k + group for k in (i, j))
        refs = {a: anchors[a], b: anchors[b]}
        fit = melting(key, refs, exploratory=True)
        predictions = dict(copy=refs[a], linear=refs[a] + (n-i)*(refs[b]-refs[a])/(j-i),
                           fixed=melting(key, {a: refs[a]}, exploratory=True)["tm_K"],
                           reciprocal=local(key, refs, exploratory=True)["tm_K"], damped=fit["tm_K"])
        if not group:
            predictions["alkane_no_anchor"] = LIMIT_K * (n-1.5)/(n+5)
        rows[key] = dict(cas=CAS[group][n], family=fit["family"], references=[i, j],
                         extrapolated=fit["extrapolated"], estimates_K=predictions)
    return model.report(rows=rows, input_sha256=fingerprint(anchors))


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep the input checks enabled")
    if sys.argv[1:] == ["mask"]:
        data = mask()
        save(INPUT, data)
    elif sys.argv[1:] == ["predict"]:
        data = forecast(document(pinned(INPUT, "1db589640506fe79b62794cf8130c8a803f8d0351d7d9094870834f4c624822a")))
        save(OUTPUT, data)
    else:
        raise SystemExit("expected mask or predict")
    print(fingerprint(data))
