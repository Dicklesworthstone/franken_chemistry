"""Replay the source and phase audit. No fit, no replacement of either historical score."""
from copy import deepcopy
from itertools import product
import json
from math import exp
from pathlib import Path
import re
from statistics import mean, median
import subprocess
import sys
from urllib.parse import parse_qs, urlparse

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from crystal_score import TRANSFER_LOCK, bradley_records, document, fingerprint, pinned, transfer, webbook
from crystal_trial import model, save
import thermal

ROOT = Path("quarantine")
DOI = "10.1016/j.jct.2012.09.019"
LOCK = "e105a5a7d69850762ea520360532acb930c1c5e8a38911f6ec81fed9265de5e2"
ACIDS = {n: "C"*n+"(=O)O" for n in (6, 22)}
BRANCHES = (16, 17, 20, 21, 24, 25, 28, 29, 32, 33, 36, 37, 40, 41)


def project(doc):
    """Use only interior binary observations. A phase without a single assigned crystal is ineligible."""
    assert doc["Citation"]["sDOI"] == DOI
    ids = {row["RegNum"]["nOrgNum"]: row["sStandardInChIKey"] for row in doc["Compound"]}
    assert len(ids) == len(set(ids.values())) == len(doc["Compound"]) == 7
    assert ids[4] == "FUZZWVXGSFPDMH-UHFFFAOYSA-N"
    assert ids[5] == "MNWFXJYAOYHMED-UHFFFAOYSA-N"
    groups = {g["nPureOrMixtureDataNumber"]: g for g in doc["PureOrMixtureData"]}
    assert sorted(groups) == list(range(1, 42)) and len(doc["PureOrMixtureData"]) == 41
    selected = [i for i, g in groups.items() if len(g["Component"]) == 2 and g.get("Variable")]
    assert tuple(sorted(selected)) == BRANCHES
    results = {}
    for i in BRANCHES:
        g = groups[i]
        members = {c["RegNum"]["nOrgNum"] for c in g["Component"]}
        assert len(members) == 2 and members <= ids.keys()
        liq, solid = g["PhaseID"]
        assert liq["ePhase"] == "Liquid" and solid["ePhase"] == "Crystal"
        target = solid["RegNum"]["nOrgNum"]
        assert target in members and "RegNum" not in liq
        constraint, = g["Constraint"]
        assert constraint["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
        pressure = 1000*constraint["nConstraintValue"]
        assert pressure == 101000
        prop, = g["Property"]
        assert prop["ePresentation"] == "Direct value, X" and prop["PropPhaseID"]["ePropPhase"] == "Liquid"
        assert prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"] == (
            "Solid-liquid equilibrium temperature, K")
        uncertainty = prop["CombinedUncertainty"]
        assert uncertainty["nCombUncertLevOfConfid"] == 95
        variable, = g["Variable"]
        assert variable["VarPhaseID"]["eVarPhase"] == "Liquid"
        assert variable["VariableID"]["VariableType"]["eComponentComposition"] == "Mole fraction"
        assert variable["VariableID"]["RegNum"]["nOrgNum"] in members
        rows = []
        for point in g["NumValues"]:
            x, = point["VariableValue"]
            assert x["nVarNumber"] == variable["nVarNumber"] and 0 <= x["nVarValue"] <= 1
            if x["nVarValue"] in (0, 1):
                continue
            y, = point["PropertyValue"]
            u = y["CombinedUncertainty"]
            assert y["nPropNumber"] == prop["nPropNumber"]
            assert u["nCombUncertAssessNum"] == uncertainty["nCombUncertAssessNum"]
            rows.append(dict(pure_crystal=ACIDS[6] if target == 4 else ids[target],
                             pressure_Pa=pressure, T_K=y["nPropValue"],
                             uncertainty_K=u["nCombExpandUncertValue"]))
        assert rows
        results[i] = (target, dict(pressure_Pa=pressure, observations=rows))
    return results


def pure_controls(doc):
    """Read separately only after the floors have been computed."""
    labels = {}
    for i in range(2, 15, 2):
        g = doc["PureOrMixtureData"][i-1]
        c, = g["Component"]
        p, = g["Property"]
        point, = g["NumValues"]
        value, = point["PropertyValue"]
        assert p["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"] == (
            "Normal melting temperature, K")
        assert {phase["ePhase"] for phase in g["PhaseID"]} == {"Crystal", "Liquid", "Air at 1 atmosphere"}
        labels[c["RegNum"]["nOrgNum"]] = value["nPropValue"]
    assert len(labels) == 7
    return labels


def constraints(doc, legacy):
    branches = project(doc)
    masked = deepcopy(doc)
    for g in masked["PureOrMixtureData"]:
        if g["nPureOrMixtureDataNumber"] not in BRANCHES:
            g["NumValues"] = None
        else:
            for pt in g["NumValues"]:
                if pt["VariableValue"][0]["nVarValue"] in (0, 1):
                    pt["PropertyValue"] = None
    assert project(masked) == branches
    floors = {}
    for i, (target, evidence) in branches.items():
        args = dict(evidence, smiles=evidence["observations"][0]["pure_crystal"])
        floors[i] = thermal.estimate(dict(operation="liquidus_constraint", inputs=args))
    assert [i for i, (target, _) in branches.items() if target == 4] == [40]
    floor = floors[40]
    evidence = branches[40][1]
    # The old model had no pressure dependence. Test it conditionally at the study pressure.
    try:
        thermal.estimate(dict(operation="melting", inputs=dict(smiles=ACIDS[6], references_K=legacy["refs"],
                              reference_pressure_Pa=evidence["pressure_Pa"], liquidus_evidence=evidence)))
    except model.DomainError as e:
        assert "below the pure-crystal equilibrium constraint" in str(e)
    else:
        raise AssertionError("Expected the legacy point to violate the liquidus constraint")
    labels = pure_controls(doc)
    point = legacy["fit"]["tm_K"]
    return dict(study_sha256=LOCK, branches=len(branches), interior=sum(r["rows"] for r in floors.values()),
                pure_controls=len(labels), nominal_below_pure=sum(
                    r["nominal_floor_K"] <= labels[branches[i][0]] for i, r in floors.items()),
                c6_interior=floor["rows"], nominal_excess_K=floor["nominal_floor_K"]-point,
                conditional_excess_K=floor["conditional_floor_K"]-point,
                conditional_excess_over_stress_K=floor["conditional_floor_K"]-legacy["fit"]["reference_stress_K"][1],
                pure_minus_prediction_K=labels[4]-point)


def supplier(records):
    """Join by supplier item, never by proximity to a prediction. Current specification only."""
    row, = [r for r in records if r["source"] == "Alfa Aesar"]
    sku, = parse_qs(urlparse(row["link"]).query)["DSSTK"]
    assert sku == "A12850"
    spec = subprocess.run(["pdftotext", "-layout", str(ROOT/"A12850.pdf"), "-"],
                          check=True, stdout=subprocess.PIPE, text=True, timeout=10).stdout
    spec = " ".join(spec.split())
    assert re.search(r"Catalog Number: " + re.escape(sku) + r"\.0B\b", spec)
    assert "CAS Number: 112-85-6" in spec and "Behenic acid, tech. 85%" in spec
    assert "Melting Point (clear melt)" in spec and "Assay (Silylated GC)" in spec
    return dict(record=row["record"], sku=sku, technical_grade=True, observable="clear melt",
                shares_low_value_with=sum(r["value_K"] == row["value_K"] for r in records)-1,
                is_lowest=row["value_K"] == min(r["value_K"] for r in records),
                historical_lot_known=False, historical_measurement_protocol_known=False)


def required_activities(records):
    """Conditional cross-check at one atmosphere. Use all four independently reported ranges."""
    doc = document(pinned(ROOT/"je300902c.json", "8225a4236ee6406207479c0e30143ae5d4c0e2229dfea8f23eb4453ceb5d2c7c"))
    assert doc["Citation"]["sDOI"] == "10.1021/je300902c"
    target, = [c for c in doc["Compound"] if c["sStandardInChIKey"] == "UKMSUNONTOPOIO-UHFFFAOYSA-N"]
    heat = "Molar enthalpy of transition or fusion, kJ/mol"
    specs = [(27, "Triple point temperature, K"), (28, "Normal melting temperature, K"), (29, heat), (30, heat)]
    inputs = []
    for i, name in specs:
        group = doc["PureOrMixtureData"][i-1]
        component, = group["Component"]
        assert group["nPureOrMixtureDataNumber"] == i
        assert component["RegNum"]["nOrgNum"] == target["RegNum"]["nOrgNum"]
        expected = {"Crystal 2", "Crystal 1"} if i in (27, 30) else {"Liquid", "Crystal"}
        assert {v["ePhase"] for v in group["PhaseID"]} == expected | {"Air at 1 atmosphere"}
        prop, = group["Property"]
        assert prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"] == name
        row, = group["NumValues"]
        value, = row["PropertyValue"]
        uncertainty = value["CombinedUncertainty"]
        assert value["nPropNumber"] == prop["nPropNumber"]
        assert prop["CombinedUncertainty"]["nCombUncertLevOfConfid"] == 95
        assert uncertainty["nCombUncertAssessNum"] == prop["CombinedUncertainty"]["nCombUncertAssessNum"]
        central, width = value["nPropValue"], uncertainty["nCombExpandUncertValue"]
        assert 0 < width < central
        inputs.append([v*(1000 if name == heat else 1) for v in (central, central-width, central+width)])

    def branch(g, h):
        return dict(g_ref_J_mol=[g, g], h_J_mol=[[h, h], [h, h]])

    def calculate(tt, tm, hf, ht):
        assert 330 < tt < tm < 370
        data = dict(grid_K=[330, 370], pressure_Pa=101325, liquid=branch(hf*(1-330/tm), hf),
                    crystals={"high": branch(0, 0), "low": branch(-ht*(1-330/tt), -ht)})
        args = dict(smiles=ACIDS[22], phase_data=data, temperatures_K=[r["value_K"] for r in records])
        result = thermal.estimate(dict(operation="phase_activity", inputs=args))
        for point in result["points"]:
            t = point["T_K"]
            direct = -(hf*(1/t-1/tm)+ht*max(0, 1/t-1/tt))/model.R
            assert max(abs(x-direct) for x in point["ln_activity_interval"]) < 1e-12
            assert point["possible_solids"] == ["high"]
        return result["points"]

    central = calculate(*(v[0] for v in inputs))
    # At fixed T on a known branch the extrema occur at the box corners.
    corners = [calculate(*args) for args in product(*(v[1:] for v in inputs))]
    assert len(corners) == 16
    results = []
    for j, (record, point) in enumerate(zip(records, central, strict=True)):
        values = [exp(y) for c in corners for y in c[j]["ln_activity_interval"]]
        results.append(dict(record=record["record"], required_activity=exp(point["ln_activity_interval"][0]),
                            input_stress=[min(values), max(values)], above_pure_throughout=min(values) > 1))
    return dict(inputs="Wilson and Chickos pure DSC, constant phase enthalpies, one atmosphere assumed",
                limits="ThermoML expanded uncertainties varied jointly. No joint confidence or specimen inference.",
                records=results)


def check_catalog_grade(item, notes):
    """Bind the printed grade to the supplier's general table, never to a lot assay."""
    if not re.search(r"^A12850 Behenic acid, tech\. 85%(?!\w)", item) or "[112-85-6]" not in item:
        raise ValueError("Expected the technical behenic acid entry")
    thresholds = re.findall(r"\bTech\.\s+85%\s*([<>]=?)\s*([0-9.]+)%", notes)
    if thresholds != [(">", "83.0")]:
        raise ValueError("Expected a single strict lower threshold for the technical grade")
    if not all(phrase in notes for phrase in ("PRODUCT GRADES", "typical", "melting point", "particular lot")):
        raise ValueError("Missing supplier notes on typical properties and lot information")


def historical_sources():
    """Compare the published book, catalog and workbook without replacing any target."""
    def page(pdf, number):
        text = subprocess.run(["pdftotext", "-layout", "-f", str(number), "-l", str(number), "-", "-"],
                              input=pdf, capture_output=True, check=True, timeout=20).stdout
        return " ".join(text.decode("utf8").split())

    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    catalog = pinned(ROOT/"alfa-biochemicals.pdf", "d0d00f0a9b9a7feaa97594e14e4b200024fe369bcc65a539e9a4d533b535a09a")
    book = pinned(ROOT/"onsmp029.pdf", "eccd7c61b5e2ff1e9e4e4e6aeb9391ac6c2318eabbe07af862ca967fd1924db3")
    original = transfer.forecast()
    assert fingerprint(original) == TRANSFER_LOCK
    records = bradley_records([ACIDS[22]])[ACIDS[22]]
    by_id = {r["record"]: r for r in records}
    assert len(records) == 3 and set(by_id) == {6406, 15763, 20339}
    assert parse_qs(urlparse(by_id[6406]["link"]).query)["DSSTK"] == ["A12850"]
    assert by_id[15763]["link"] == "http://msds.chem.ox.ac.uk/"
    assert [by_id[k]["source"] for k in (6406, 15763, 20339)] == ["Alfa Aesar", "academic website", "PHYSPROP"]
    listing = page(catalog, 132)
    assert listing.count("A12850") == 1
    item = listing[listing.index("A12850"):][:250]
    check_catalog_grade(item, page(catalog, 8))
    limits = re.search(r"m\.p\. (\d+)-(\d+)", item)
    low, high = map(int, limits.groups())
    assert low < high and (low+high)/2 + 273.15 == by_id[6406]["value_K"]
    preface = page(book, 2)
    assert "identical values are assumed" in preface
    entry = page(book, 505).split("docosanoic acid C22H44O2", 1)[1].split("dodecane", 1)[0]
    assert "CSID 7923 " in entry and "UKMSUNONTOPOIO-" in entry
    sources = re.findall(r"(\d+\.\d+) (Alfa Aesar|Oxford University MSDS|PHYSPROP)", entry)
    assert [s for _, s in sources] == ["Alfa Aesar", "Oxford University MSDS", "PHYSPROP"]
    values = [float(v)+273.15 for v, _ in sources]
    assert values == [by_id[i]["value_K"] for i in (6406, 15763, 20339)]
    printed = float(re.search(r"Melting point [\d.]+ °C ([\d.]+) K", entry).group(1))
    assert abs(printed - mean(values)) < .005
    predicted = original["panel"][ACIDS[22]]["damped"]
    return model.report(matched_book_rows=len(sources), catalog_midpoint_match=True,
                        equilibrium_diagnostic=required_activities(records),
                        signed_vs_printed_book_K=predicted-printed,
                        signed_vs_workbook_median_K=predicted-median(values),
                        independently_identified_lots=0, academic_source="Oxford University MSDS",
                        basis="A range midpoint match does not prove extraction method or sample identity.")


def run():
    if not __debug__:
        raise ValueError("Keep validation assertions enabled")
    original = transfer.forecast()
    assert fingerprint(original) == TRANSFER_LOCK
    cards, _ = transfer.library()
    cases = {}
    for n, key in ACIDS.items():
        refs = transfer.trial.neighbors(key, {k: v.tm_K for k, v in cards.items()})
        fit = thermal.melting(key, refs)
        assert fit["tm_K"] == original["panel"][key]["damped"]
        cases[n] = dict(refs=refs, fit=fit)
    physical = constraints(document(pinned(ROOT/"j.jct.2012.09.019.json", LOCK)), cases[6])
    records = bradley_records(ACIDS.values())
    diagnostics = {}
    for n, cas in [(6, "142621"), (22, "112856")]:
        key = ACIDS[n]
        values = [row["value_K"] for row in records[key]]
        page = (ROOT/f"C{cas}.html").read_text(encoding="utf-8")
        _, reference = webbook(page, cas, key)
        fit = cases[n]["fit"]
        # Influence analysis only. Every original record remains in the frozen score.
        omitted = [abs(fit["tm_K"]-median(values[:i]+values[i+1:])) for i in range(len(values))]
        diagnostics[str(n)] = dict(records=len(values), distinct_values=len(set(values)),
                                   omit_one_abs_error_K=[min(omitted), max(omitted)],
                                   within_3K=sum(abs(v-fit["tm_K"]) <= 3 for v in values),
                                   source_spread_K=max(values)-min(values),
                                   median_minus_webbook_K=median(values)-reference,
                                   reference_carbons=fit["reference_carbons"], local_weight=fit["local_weight"],
                                   signed_vs_webbook_K={k: fit[k]-reference for k in ("local_K", "fixed_K", "tm_K")},
                                   signed_vs_bradley_K=fit["tm_K"]-median(values))
    return model.report(original_lock=TRANSFER_LOCK, diagnostic=diagnostics, liquidus=physical,
                        label_scope="Compilation comparisons only. No phase-resolved pure specimen identified by the sheet.",
                        supplier=supplier(records[ACIDS[22]]))


if __name__ == "__main__":
    if sys.argv[1:] == ["--sources"]:
        print(json.dumps(historical_sources(), indent=2, allow_nan=False))
        raise SystemExit(0)
    result = run()
    if sys.argv[1:] == ["--save"]:
        save(Path("acid-checks.json"), result)
    elif not sys.argv[1:]:
        if result != document((HERE/"acid-checks.json").read_bytes()):
            raise ValueError("Acid audit replay mismatch")
        print(json.dumps(result, indent=2, allow_nan=False))
    else:
        raise SystemExit("use no arguments to replay, --sources for the historical PDFs or --save for a local comparison")
