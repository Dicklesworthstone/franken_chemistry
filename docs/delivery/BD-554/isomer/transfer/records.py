"""Read pinned ThermoML papers and separate WebBook solid-transition tables in quarantine."""
import json
import re
import sys
from collections import defaultdict
from dataclasses import dataclass
from hashlib import sha256
from hmac import compare_digest
from pathlib import Path
from statistics import median

from phase import Solid, check

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from score import OUTCOMES
from trial import DONORS, KEYS, SPECIES, TARGET, model

LINEAR = "acs.jced.6b00628"
PINS = {
    **DONORS, **OUTCOMES,
    "je500684w": "f8e2beae071461d15aaa495b243e8d25b63a26ef54c9a667d3325503f7fc6dc7",
    "je100749m": "c2776fb3ac356f01e2245ac490a57ba3842df35bafefb7c478826a6a36d8ce8b",
}
COUNTS = {TARGET: (6, 96), "je400686f": (6, 96), "je200681k": (3, 50), LINEAR: (9, 121),
          "je500684w": (6, 99), "je100749m": (3, 51)}
IDS = {**KEYS, "BDJRBEYXGGNYIS-UHFFFAOYSA-N": "N", "CXMXRPHRNRROMY-UHFFFAOYSA-N": "T"}
CARBONS = {**{k: v[1] for k, v in SPECIES.items()}, "N": 9, "T": 10}
BOOK = {"L": "C110941", "P": "C111160", "O": "C505486"}


@dataclass(frozen=True)
class Diagram:
    points: tuple  # x of lexically first species, temperature K, reported crystal
    endpoints: dict
    eutectic: float


@dataclass(frozen=True)
class Paper:
    pure: dict
    diagrams: dict


def identify(doc):
    ids = {}
    for c in doc["Compound"]:
        key = IDS.get(c["sStandardInChIKey"])
        ref = c["RegNum"]["nOrgNum"]
        check(key and ref not in ids and key not in ids.values(), "ambiguous compound",
              "Acquire unambiguous full InChIKeys and resolve stereochemistry and lot identity.")
        n = CARBONS[key]
        formula = "C7H6O2" if key == "B" else f"C{n}H{2*n-2}O4"
        check(formula == c["sFormulaMolec"], "structure/formula discrepancy",
              "Reconcile the article, formula and full structure key before estimating a curve.")
        ids[ref] = key
    return ids


def molar_mass(key):
    n = CARBONS[key]
    return 12.011*n + (6*1.008+2*15.999 if key == "B" else (2*n-2)*1.008+4*15.999)


def read(directory, name):
    raw = (directory/(name+".json")).read_bytes()
    check(compare_digest(sha256(raw).hexdigest(), PINS[name]), "changed archive",
          "Compare the new ThermoML revision with the pinned study before scoring.")
    doc = json.loads(raw)
    check(doc["Citation"]["sDOI"] == "10.1021/"+name, "wrong DOI")
    ids = identify(doc)
    melting, heat, eut = {}, {}, {}
    rows, ends = defaultdict(list), defaultdict(dict)
    for g in doc["PureOrMixtureData"]:
        field, method = model.prop(g)
        pair = "".join(sorted(ids[j] for j in model.ids(g)))
        phases = [p["ePhase"] for p in g["PhaseID"]]
        check("Liquid" in phases, "unexpected phase")
        if len(pair) == 1:
            pt, = g["NumValues"]
            check(field in (model.HEAT, "Normal melting temperature, K")
                  and phases[0] in ("Crystal", "Crystal 1"), "unexpected pure event")
            dest = heat if field == model.HEAT else melting
            check(pair not in dest, "duplicate pure value")
            dest[pair] = model.value(g, pt)*(1000 if dest is heat else 1)
            continue
        check(len(pair) == 2, "unexpected mixture size")
        if field == "Eutectic composition: mole fraction":
            continue
        crystals = [ids[p["RegNum"]["nOrgNum"]] for p in g["PhaseID"] if p["ePhase"] in ("Crystal", "Crystal 1")]
        if field == model.EUT:
            check("".join(sorted(crystals)) == pair and pair not in eut
                  and "Air at 1 atmosphere" in phases, "ambiguous eutectic")
            pt, = g["NumValues"]
            eut[pair] = model.value(g, pt)
            continue
        check(field == model.SLE and method.startswith("DTA") and len(crystals) == 1 and crystals[0] in pair
              and g["Property"][0]["PropPhaseID"]["ePropPhase"] == "Liquid", "unexpected liquidus")
        crystal, = crystals
        for pt in g["NumValues"]:
            x = model.conditions(g, pt, 100 if name == LINEAR else 101)
            if ids[model.ids(g)[0]] != pair[0]:
                x = 1-x
            y = model.value(g, pt)
            if 0 < x < 1:
                rows[pair].append((x, y, crystal))
            else:
                check(crystal == pair[0 if x == 1 else 1] and crystal not in ends[pair], "endpoint discrepancy")
                ends[pair][crystal] = y
    check(rows.keys() == eut.keys() == ends.keys() and all(set(pair) == ends[pair].keys() for pair in ends)
          and (len(rows), sum(map(len, rows.values()))) == COUNTS[name], "diagram coverage")
    check(set(ids.values()) == heat.keys(), "incomplete fusion data")
    if name == "je500684w":
        check(not melting, "unexpected melting data")
        melting = {k: median(d[k] for d in ends.values() if k in d) for k in heat}
    check(melting.keys() == heat.keys(), "incomplete melting data")
    return Paper({k: Solid(molar_mass(k), melting[k], heat[k]) for k in heat},
                 {p: Diagram(tuple(sorted(rows[p])), ends[p], eut[p]) for p in rows})


def transitions(directory):
    """Select one literature series by reference and phase, never the adjacent entropy table."""
    steps = {}
    for key, cas in BOOK.items():
        text = (directory/(cas+".html")).read_text()
        keys = [k for k in IDS if k in text]
        check(len(keys) == 1 and IDS[keys[0]] == key, "WebBook compound mismatch")
        tables = re.findall(r'<table [^>]*aria-label="Enthalpy of phase transition"[^>]*>(.*?)</table>', text, re.DOTALL)
        check(len(tables) == 1 and "(kJ/mol)" in tables[0] and "Temperature (K)" in tables[0],
              "check transition units and table")
        found = []
        for line in re.findall(r"<tr[^>]*>(.*?)</tr>", tables[0], re.DOTALL):
            fields = [re.sub("<[^>]+>", "", f).strip() for f in re.findall(r"<td[^>]*>(.*?)</td>", line, re.DOTALL)]
            if fields[2:5] == ["crystaline, II", "crystaline, I", "Cingolani and Berchiesi, 1974"]:
                found.append((float(fields[1]), 1000*float(fields[0])))
        check(len(found) == 1, "ambiguous solid transition", "Check the cited II to I calorimetry series.")
        steps[key] = tuple(found)
    return steps
