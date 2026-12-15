"""Withhold the binary measurements and assignments of nine dicarboxylic acid diagrams."""
from collections import defaultdict
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lattice_trial as lt
from crystal_score import activity_inputs, document, fingerprint, pinned
from crystal_trial import model, save

DOI = "10.1021/acs.jced.6b00628"
RAW = Path("quarantine/acs.jced.6b00628.json")
SOURCE = "de8b07b1fc9fcb5857432980a9b1bd75a998de1ffa4588b7355a580dcadc0c41"
KEYS = "WNLRTRBMVRJNCN WLJVNTCWHIRURA TYFQFVWCELRYAO BDJRBEYXGGNYIS CXMXRPHRNRROMY".split()
INPUT = Path("diacid-input.json")
OUTPUT = Path("diacid-forecast.json")
DESIGN = "e67d23636f4ae74a37c7a7eb482963b24ab4f7b4025d80a564f6904817bce808"


def project(doc):
    assert doc["Citation"]["sDOI"] == DOI
    keys = lt.identifiers(doc)
    assert keys == {i: name+"-UHFFFAOYSA-N" for i, name in enumerate(KEYS, 1)}
    cards, targets = {}, defaultdict(set)
    for c in doc["Compound"]:
        i = c["RegNum"]["nOrgNum"]
        n = i+5
        assert c["sFormulaMolec"] == f"C{n}H{2*n-2}O4" and i not in cards
        cards[i] = dict(name=keys[i], carbons=n)
    for g in doc["PureOrMixtureData"]:
        ids = lt.component_ids(g)
        field = lt.property_name(g)
        if len(ids) == 1:
            assert {p["ePhase"] for p in g["PhaseID"]} == {"Liquid", "Crystal", "Air at 1 atmosphere"}
            entry, = g["NumValues"]
            row, = entry["PropertyValue"]
            assert row["nPropNumber"] == g["Property"][0]["nPropNumber"]
            key, scale = {"Normal melting temperature, K": ("tm_K", 1),
                          "Molar enthalpy of transition or fusion, kJ/mol": ("fusion_J_mol", 1000)}[field]
            assert key not in cards[ids[0]]
            cards[ids[0]][key] = row["nPropValue"]*scale
        elif field == lt.SLE:
            assert len(set(ids)) == len(ids) == 2
            targets[ids].update(lt.fractions(g, ids, 100))
    assert len(cards) == 5 and all(len(card) == 4 for card in cards.values())
    assert len(targets) == 9 and sum(map(len, targets.values())) == 139
    return dict(cards=[cards[i] for i in sorted(cards)], parameters=activity_inputs(
        {"CH2": "[1]CH2", "COOH": "[20]COOH"}), pressure_Pa=100000,
        jobs=[dict(ids=list(ids), target_x=sorted(xs)) for ids, xs in sorted(targets.items())])


def forecast(design):
    assert fingerprint(design) == DESIGN
    results = []
    for job in design["jobs"]:
        cards = [design["cards"][i-1] for i in job["ids"]]
        names = [c["name"] for c in cards]
        phases = {c["name"]: lt.data(c, None, design["pressure_Pa"]) for c in cards}
        args = dict(pair=names, target_x=job["target_x"], phases=phases)
        counts = {c["name"]: {"CH2": c["carbons"]-2, "COOH": 2} for c in cards}
        result = dict(ids=job["ids"], linear_K=[x*cards[0]["tm_K"]+(1-x)*cards[1]["tm_K"]
                                               for x in job["target_x"]])
        for arm, operation in (("ideal", "phase_curve"), ("group", "group_phase_curve")):
            extra = {} if arm == "ideal" else dict(counts=counts, parameters=design["parameters"])
            out = lt.thermal.estimate(dict(operation=operation, inputs=dict(args, **extra)))
            assert not out["admitted"] and not out["grants"]
            result[arm] = dict(points=out["points"], eutectic=out["eutectic"])
        results.append(result)
    return model.report(design=fingerprint(design), pairs=results)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    if sys.argv[1:] == ["project"]:
        result = project(document(pinned(RAW, SOURCE)))
        assert fingerprint(result) == DESIGN
        save(INPUT, result)
    elif sys.argv[1:] == ["predict"]:
        result = forecast(document(pinned(INPUT, DESIGN)))
        save(OUTPUT, result)
    else:
        raise SystemExit("expected project or predict")
    print(fingerprint(result))
