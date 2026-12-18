"""Predict without loading ThermoML, its group structure, labels or response data."""
from itertools import combinations
import json
from math import exp, fsum
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import liquidus as fc

R = 8.31446261815324
ACID = "je500684w"
GROUPS = {
    1: dict(CH2=7, COOH=2),
    2: dict(CH2=4, CH=1, CH3=1, COOH=2),
    3: dict(CH2=1, C=1, CH3=2, COOH=2),
    4: dict(CH=2, CH3=2, COOH=2),
    5: dict(CH2=8, COOH=2),
}
CARBONS = {1: 9, 2: 8, 3: 6, 4: 6, 5: 10}


def setup(card, ids):
    tm = [card["tm"][str(i)] for i in ids]
    heat = [card["heat"][str(i)] for i in ids] if card["heat"] else [3*R*t for t in tm]
    activity = (dict(counts=[GROUPS[i] for i in ids], **card["parameters"])
                if "parameters" in card else None)
    return dict(tm_K=tm, fusion_J_mol=heat, bracket_K=[100., 650.], activity=activity)


def minimum(tm_K, fusion_J_mol, bracket_K, activity):
    """Intersect all pure-solid saturation curves, then independently check the last-solid root."""
    groups = fc.Groups(**activity) if activity else None
    lo, hi = bracket_K[0], min(tm_K)
    for _ in range(55):
        t = (lo + hi)/2
        potentials = [h/R*(1/m - 1/t) for h, m in zip(fusion_J_mol, tm_K, strict=True)]
        x = [1/len(tm_K)] * len(tm_K)
        for _ in range(100):
            gamma = groups.log_gamma(x, t) if groups else [0.]*len(x)
            amounts = [exp(p-g) for p, g in zip(potentials, gamma, strict=True)]
            total = fsum(amounts)
            new = [a/total for a in amounts]
            if max(abs(a-b) for a, b in zip(x, new, strict=True)) < 1e-13:
                break
            x = new
        else:
            raise ValueError("Unresolved activity fixed point")
        if total > 1:
            hi = t
        else:
            lo = t
    root = fc.liquidus(new, tm_K, fusion_J_mol, bracket_K, groups)
    if abs(total-1) > 1e-10 or abs(root-t) > 1e-7:
        raise ValueError("Unresolved coexistence")
    return dict(x=new, K=root)


def minima(card):
    result = {}
    for pair in card["pairs"]:
        data = setup(card, pair)
        row = {"ideal_K": minimum(**dict(data, activity=None))}
        if data["activity"]:
            row["unifac_K"] = minimum(**data)
        result[tuple(pair)] = row
    return result


def normalized(values):
    return [v/fsum(values) for v in values]


def screen(card, binaries):
    candidates = []
    for a, b in combinations(binaries, 2):
        ids = sorted(set(a + b))
        if len(ids) != 3:
            continue
        common, = set(a) & set(b)
        data = setup(card, ids)
        x = minimum(**dict(data, activity=None))["x"]
        mixed = fc.forecast(x=x, **data)
        ceiling = min(v["K"] for pair in (a, b) for v in binaries[pair].values())
        floor = max(mixed[k] for k in ("ideal_K", "unifac_K"))
        test = round((ceiling+floor)/2-273.15)
        grams = [v*(12.011*n + 1.008*(2*n-2) + 4*15.999)
                 for v, n in zip(x, map(CARBONS.get, ids), strict=True)]
        # Equal mole fraction of common acid in both precursor deposits.
        shared = x[ids.index(common)]
        films = []
        for pair in (a, b):
            other, = set(pair) - {common}
            j = ids.index(other)
            shared_g = grams[ids.index(common)]*x[j]/(1-shared)
            films.append(dict(other=other, other_g=grams[j], common_g=shared_g))
        candidates.append(dict(ids=ids, common=common, x=x, mass_fraction=normalized(grams),
                               films_per_mol=films, precursors=[a, b], mixed=mixed, first_onset_K=ceiling,
                               gap_K=ceiling-floor, test_C=test,
                               screen=min(ceiling-test-273.15, test+273.15-floor) >= 3))
    if len(candidates) != 9:
        raise ValueError("Incomplete screen")
    return sorted(candidates, key=lambda c: (-c["gap_K"], c["ids"]))


def predict(cards, design=None):
    result = dict(colour="Estimated", admitted=False, grants=[])
    if design is None:
        for key, card in cards.items():
            binary = minima(card)
            result[key] = [[*pair, row] for pair, row in binary.items()]
            if key == ACID:
                result["ranking"] = screen(card, binary)
    else:
        for key, rows in design.items():
            result[key] = [[i, j, x, fc.forecast(x=[x, 1-x], **setup(cards[key], [i, j]))]
                           for i, j, x in rows]
    return result


if __name__ == "__main__":
    if sys.argv[1:] not in (["pure"], ["design"]):
        raise SystemExit("Choose pure or design.")
    coordinates = json.loads(Path("design.json").read_bytes()) if sys.argv[1] == "design" else None
    print(json.dumps(predict(json.loads(Path("pure.json").read_bytes()), coordinates),
                     sort_keys=True, allow_nan=False))
