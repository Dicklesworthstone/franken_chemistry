"""Predict the acid diagrams from pure data, without a target file or a list of its pairs."""
import json
import sys
from hashlib import sha256
from itertools import combinations
from math import exp, fsum, isclose, log
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import lipid_trial as model
import liquidus

R = model.melt_window.R
TARGET = "je200800f"
DONORS = {
    "acs.jced.6b00628": "de8b07b1fc9fcb5857432980a9b1bd75a998de1ffa4588b7355a580dcadc0c41",
    "je400686f": "cbc9463501c34b732d3c76eef6b818f5b929e85b2c454068edf63205807f5acf",
    "je200681k": "57e4acfeb23e21a0bc8cc7dabbf25629300f14575fcd7a6a24ce1c456772205f",
}
# Symbol, InChIKey connectivity block, carbon count. Unspecified stereochemistry is a limitation.
SPECIES = {
    "A": ("WNLRTRBMVRJNCN", 6), "P": ("WLJVNTCWHIRURA", 7), "O": ("TYFQFVWCELRYAO", 8),
    "L": ("JFCQEDHGNNZCLN", 5), "D": ("GOHPTLYPQCTZSE", 6), "S": ("KLZYRCVPDWTZLH", 6),
    "H": ("NXDCNRPLRGMKHU", 8), "G": ("XJMMNTGIMDZPMU", 6), "B": ("WPYMKLBDIGXBTP", 7)
}
KEYS = {k+"-UHFFFAOYSA-N": name for name, (k, _) in SPECIES.items()}
PANELS = {TARGET: "APLDHS", "je400686f": "LDSOH", "je200681k": "BPGS"}
SCREEN = "ASDGLPHO"
ARMS = ("ideal", "sites", "fixed_heat", "linear")
BATH = 328.15


def require(condition, message):
    if not condition:
        raise ValueError(message)


def dump(dest, data):
    with Path(dest).open("x", encoding="utf-8") as stream:
        json.dump(data, stream, sort_keys=True, allow_nan=False, separators=(",", ":"))
        stream.write("\n")


def digest(path):
    return sha256(Path(path).read_bytes()).hexdigest()


def pure_inputs(directory):
    """Project only pure compounds. No metadata, phases, pairs or values from mixture groups."""
    out = {}
    for code, pin in DONORS.items():
        path = directory/(code+".json")
        require(digest(path) == pin, "donor digest mismatch")
        record = json.loads(path.read_bytes())
        require(record["Citation"]["sDOI"] == "10.1021/"+code, "donor DOI mismatch")
        names = {c["RegNum"]["nOrgNum"]: KEYS.get(c["sStandardInChIKey"]) for c in record["Compound"]}
        chosen = PANELS.get(code, "AP")
        cards = {k: {"sites": SPECIES[k][1]+(2 if k == "B" else 4)} for k in chosen}
        for g in record["PureOrMixtureData"]:
            if len(g["Component"]) != 1:
                continue
            k = names[model.ids(g)[0]]
            if k not in cards:
                continue
            field, _ = model.prop(g)
            key, factor = {"Normal melting temperature, K": ("tm", 1),
                           model.HEAT: ("h", 1000)}[field]
            point, = g["NumValues"]
            require(key not in cards[k] and "Liquid" in {p["ePhase"] for p in g["PhaseID"]},
                    "nonunique or nonfusion event")
            cards[k][key] = factor*model.value(g, point)
        require(all(set(c) == {"sites", "tm", "h"} for c in cards.values()), "missing pure card")
        out[code] = cards
    return out


def library(data):
    # Fixed source priority. No target-paper endpoints or target-specific corrections.
    return {**data["je200681k"], **data["je400686f"], **data["acs.jced.6b00628"]}


def branch(card, x):
    return 1/(1/card["tm"] - R*log(x)/card["h"])


def at(cards, x):
    a, b = cards
    xs = [x, 1-x]
    ideal, roots = model.predict(cards, xs, "ideal")
    sites, _ = model.predict(cards, xs, "sites")
    for c, amount, root in zip(cards, xs, roots, strict=True):
        require(isclose(root, branch(c, amount), abs_tol=1e-8), "inconsistent phase root")
    fixed = max(branch(dict(c, h=30000), z) for c, z in zip(cards, xs, strict=True))
    return {"ideal": ideal, "sites": sites, "fixed_heat": fixed, "linear": x*a["tm"]+(1-x)*b["tm"],
                "last": 0 if roots[0] > roots[1] else 1 if roots[0] < roots[1] else None}


def capacities(temp, cards):
    return {k: exp(c["h"]/R*(1/c["tm"]-1/temp)) for k, c in cards.items()}


def capacity(temp, cards, balance):
    """Maximum total amount respecting the ideal saturation ceilings, optionally at mean C6."""
    caps = capacities(temp, cards)
    if not balance:
        return sum(caps.values())
    # L is the only C5. Match with C7 first, which needs only one L per molecule.
    low = caps.get("L", 0)
    single = min(low, caps.get("P", 0))
    double = min((low-single)/2, caps.get("H", 0)+caps.get("O", 0))
    return fsum(caps[k] for k in caps if SPECIES[k][1] == 6)+2*single+3*double


def threshold(ids, cards, balance=False):
    sub = {k: cards[k] for k in ids}
    lo, hi = 200., 500.
    if capacity(hi, sub, balance) < 1:
        return None
    for _ in range(60):
        mid = (lo+hi)/2
        if capacity(mid, sub, balance) < 1:
            lo = mid
        else:
            hi = mid
    require(abs(capacity(hi, sub, balance)-1) < 1e-10, "bad onset")
    return hi


def split(cards, first, second):
    # Each feed has average composition C6H10O4. Match C5 with C7 at 1:1 or C8 at 2:1.
    n = SPECIES[first[1]][1] - 6
    ids = first + second
    options = []
    for high in range(1, 100//(n+1)):
        rest = 100 - high*(n+1)
        for i in range(1, rest):
            amounts = (n*high, high, i, rest-i)
            options.append((max(branch(cards[k], z/100) for k, z in zip(ids, amounts, strict=True)), amounts))
    t, counts = min(options)
    x = dict(zip(ids, [v/100 for v in counts], strict=True))
    feeds = {pair: threshold(pair, cards) for pair in (first, second)}
    expected = liquidus.forecast(list(x.values()), [cards[k]["tm"] for k in x], [cards[k]["h"] for k in x],
                                 [200, 500])
    require(abs(expected["ideal_K"]-t) < 1e-8 and not expected["admitted"] and not expected["grants"],
            "general solver disagrees")
    caps = capacities(BATH, cards)
    return {"x": x, "considered": len(options), "ideal_clear_K": t, "feed_first_melt_K": feeds,
            "min_margin_K": min(BATH-t, min(feeds.values())-BATH),
            "ideal_latent_J_g": fsum(x[k]*cards[k]["h"] for k in x)/146.142,
            "max_activity_coefficients": {k: caps[k]/x[k] for k in x}}


def design(cards):
    designs = {ab+"-"+i+j: split(cards, ab, i+j)
               for ab in ("LP", "LH", "LO") for i, j in combinations("ADSG", 2)}
    winner = max(designs, key=lambda k: designs[k]["min_margin_K"])
    simple = {"+".join(keys): threshold(keys, cards, True) for n in range(1, 5)
              for keys in combinations(SCREEN, n)}
    best = {n: min((v, k) for k, v in simple.items() if k.count("+") < n and v is not None) for n in range(1, 5)}
    return {"winner": winner, "splits": designs, "best_balanced_at_most": best, "bath_K": BATH,
            "mass_basis": "146.142 g/mol of C6H10O4 on average. Heat of mixing and delta Cp zero."}


def freeze(data):
    panels = {}
    for paper, names in PANELS.items():
        bank = library(data) if paper == TARGET else data[paper]
        pairs = {}
        for i, j in combinations(sorted(names), 2):
            cards = [bank[i], bank[j]]
            pairs[i+j] = {"crossing": model.minimum(cards, "ideal"),
                              "grid": [at(cards, k/100) for k in range(1, 100)]}
        panels[paper] = pairs
    return {"colour": "Estimated", "admitted": False, "grants": [], "panels": panels, "candidate": design(library(data)),
                "rule": "Grid for display. Evaluate at exact reported interior x by the same frozen at() function."}


if __name__ == "__main__":
    mode, folder, dest = sys.argv[1:]
    if mode == "project":
        dump(dest, pure_inputs(Path(folder)))
    elif mode == "predict":
        dump(dest, freeze(json.loads(Path(folder).read_bytes())))
    else:
        raise SystemExit("use project QUARANTINE CARDS or predict CARDS FORECAST")
