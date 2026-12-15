"""Masked binary test. Only pure controls and sorted unique liquid compositions enter the forecast."""
from collections import defaultdict
from decimal import Decimal
from html import unescape
import json
from pathlib import Path
import re
from statistics import median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from crystal_score import document, fingerprint, pinned
from crystal_trial import model, save
from phase_replay import data, thermal
from webbook_snapshot import read_page

ROOT = Path("quarantine")
INPUT = Path("lattice-input.json")
OUTPUT = Path("lattice-forecast.json")
DESIGN = "127dface4855623a3f05e196a62bd37e5750f1a23ec826eabe0e1740f01e8cf7"
ACIDS = "10.1016/j.fluid.2018.12.035"
SOURCES = {
    "10.1016/j.jct.2013.01.019": ("f51f378354222b8c1e7c153ad5c9a81756b57d824434014ffd2a7db05f48555c",
                                 "RZJRJXONCZWCBN LQZZUXJYWNFBMV", 101),
    "10.1021/je100749m": ("c2776fb3ac356f01e2245ac490a57ba3842df35bafefb7c478826a6a36d8ce8b",
                          "WNLRTRBMVRJNCN WPYMKLBDIGXBTP JFCQEDHGNNZCLN", 101),
    "10.1016/j.jct.2014.03.029": ("7ea3a8a7c28feafb81d34a02d8265502b59694520a012109b8807f08c2166d47",
                                 "USIUVYZYUHIAEV ZUOUZKKEUPVFJK", 100),
    ACIDS: ("c0f5292c6161916be0de076e78680dabb7a6f8dd3f9f2d3868dd0db613078e0e",
            "BDAGIHXWWSANSR QTBSBXVTEAMEQO XBDQKXXYIPTUBI FERIUCNNQQJTOY NQPDZGIKBAWPEJ", 84.5),
}
WEBBOOK = [
    ("64186", "072fee5b058dcf1d9a912562f310c1efe08e823c4a5be0633ef15efea6943381"),
    ("64197", "d9f3ee88063bdf69f39bea05e3d1346b3d4ed45c8b81122ed4debf4fc1b37da9"),
    ("79094", "2e88a979976472e4abfd51e314c60fbd4e08bf68b4d22af8a20cb4cc2d4fd6a7"),
    ("107926", "1d7e39d8d4fb09167c20e007f80d89fef4752f50f7ee120f6a3ebbfedcf75d4e"),
    ("109524", "71182ffb5723846954152f797b593ebb5a4d8c54f10edd5cf58bffe98effd289"),
]
SLE = "Solid-liquid equilibrium temperature, K"


def acid_card(key, cas, digest):
    page = read_page(ROOT/f"C{cas}.html", digest)
    assert key in page and f"CAS Registry Number:</strong> {cas[:-3]}-{cas[-3:-1]}-{cas[-1]}<" in page
    table = page.split('aria-label="Enthalpy of fusion">')[1].split("</table>")[0]
    assert "kJ/mol" in table

    def rows(text):
        for tr in re.findall(r"<tr\b[^>]*>(.*?)</tr>", text, flags=re.S):
            cells = [unescape(re.sub("<[^>]+>", "", s)).strip()
                     for s in re.findall(r"<td\b[^>]*>(.*?)</td>", tr, flags=re.S)]
            if cells:
                yield cells

    heats = [float(row[0].split("±")[0]) for row in rows(table)]
    temps = [float(row[1].split("±")[0]) for row in rows(page)
             if len(row) >= 3 and row[0] == "Tfus" and row[2] == "K"]
    assert heats and temps
    return dict(tm_K=median(temps), fusion_J_mol=1000*median(heats))


def read_sources():
    return {doi: document(pinned(ROOT/(doi.split("/")[1]+".json"), spec[0])) for doi, spec in SOURCES.items()}


def identifiers(doc):
    return {s["RegNum"]["nOrgNum"]: s["sStandardInChIKey"] for s in doc["Compound"]}


def component_ids(group):
    return tuple(sorted(s["RegNum"]["nOrgNum"] for s in group["Component"]))


def property_name(group):
    prop, = group["Property"]
    tags = prop["Property-MethodID"]["PropertyGroup"]
    section, = [v for v in tags.values() if isinstance(v, dict)]
    return section["ePropName"]


def fractions(group, pair, pressure):
    constraint, = group["Constraint"]
    assert constraint["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
    assert constraint["nConstraintValue"] == pressure
    variable, = group["Variable"]
    assert variable["VarPhaseID"]["eVarPhase"] == "Liquid"
    assert variable["VariableID"]["VariableType"]["eComponentComposition"] == "Mole fraction"
    focus = variable["VariableID"]["RegNum"]["nOrgNum"]
    assert focus in pair
    for pt in group["NumValues"]:
        row, = pt["VariableValue"]
        assert row["nVarNumber"] == variable["nVarNumber"]
        x = row["nVarValue"]
        assert 0 <= x <= 1
        yield float(x if focus == pair[0] else 1-Decimal(str(x)))


def project(sources):
    assert sources.keys() == SOURCES.keys()
    pairs = []
    for doi, (_, expected, pressure) in SOURCES.items():
        doc = sources[doi]
        assert doc["Citation"]["sDOI"] == doi
        keys = identifiers(doc)
        assert len(doc["Compound"]) == len(keys)
        assert keys == {i: k+"-UHFFFAOYSA-N" for i, k in enumerate(expected.split(), 1)}
        cards, xs = defaultdict(dict), defaultdict(set)
        if doi == ACIDS:
            cards.update({i: acid_card(keys[i], *source) for i, source in enumerate(WEBBOOK, 1)})
        for g in doc["PureOrMixtureData"]:
            ids = component_ids(g)
            name = property_name(g)
            if len(ids) == 2 and name == SLE:
                xs[ids].update(fractions(g, ids, pressure))
            if len(ids) == 1 and name in ("Normal melting temperature, K",
                                          "Molar enthalpy of transition or fusion, kJ/mol"):
                assert doi != ACIDS and {p["ePhase"] for p in g["PhaseID"]} == (
                    {"Crystal", "Liquid", "Air at 1 atmosphere"})
                point, = g["NumValues"]
                obs, = point["PropertyValue"]
                assert obs["nPropNumber"] == g["Property"][0]["nPropNumber"]
                field = "tm_K" if name.startswith("Normal") else "fusion_J_mol"
                assert field not in cards[ids[0]]
                cards[ids[0]][field] = obs["nPropValue"]*(1 if field == "tm_K" else 1000)
        assert len(xs) == len(keys)*(len(keys)-1)//2
        for ids, concentrations in sorted(xs.items()):
            assert all(cards[i].keys() == {"tm_K", "fusion_J_mol"} for i in ids)
            pairs.append(dict(pair=[keys[i] for i in ids], cards=[cards[i] for i in ids],
                              pressure_Pa=pressure*1000, target_x=sorted(concentrations)))
    assert len(pairs) == 15
    return pairs


def forecast(design):
    assert fingerprint(design) == DESIGN
    results = []
    for job in design:
        names, cards, xs = job["pair"], job["cards"], job["target_x"]
        phases = {name: data(card, None, job["pressure_Pa"]) for name, card in zip(names, cards, strict=True)}
        args = dict(pair=names, phases=phases, target_x=xs)
        primary = thermal.estimate(dict(operation="phase_curve", inputs=args))
        shared = thermal.estimate(dict(operation="phase_curve", inputs=dict(args, solid_model="shared_lattices")))
        linear = [x*cards[0]["tm_K"]+(1-x)*cards[1]["tm_K"] for x in xs]
        results.append(dict(pair=names, primary=primary["points"], eutectic=primary["eutectic"],
                            linear_K=linear, shared=shared["points"]))
    return model.report(design=fingerprint(design), pairs=results)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    if sys.argv[1:] == ["project"]:
        result = project(read_sources())
        assert fingerprint(result) == DESIGN
        save(INPUT, result)
    elif sys.argv[1:] == ["predict"]:
        result = forecast(json.loads(pinned(INPUT, DESIGN)))
        save(OUTPUT, result)
    else:
        raise SystemExit("expected project or predict")
    print(fingerprint(result))
