"""Second study. No response, pure or binary, from the target article enters any forecast.

Predict all 128 reported ternary temperatures, with multiplicity, using pre-2004
WebBook fusion rows. Primary original UNIFAC, controls ideal and linear. Require
at least 75% within 3 K AND strictly better MAE than each control overall and
in both solvents. Report per-solvent and total signed errors, MAE, worst error.
No calibration. Exclude nothing. Fail on incomplete predictions. No new grants.
"""
from copy import deepcopy
from html import unescape
import json
from pathlib import Path
import re
from statistics import median
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import liquidus as fc

TARGET = "007887fcbd406c7e2e236c91eb7d015f888f2e476e287136f688d4c9fe19f980"
WEB = [
    ("581420", "YGYNBBAUIYTWBF", "7d1008d324007e8573cd6b02f4ff1cdb6b28d247e994de79f634469cdd39b19b"),
    ("582161", "LRQYSMQNJLZKPS", "9f8f1e102e054d1b52fe55e042542fd33364343c24dbbcb96a373819a8513f39"),
    ("67561", "OKKJLVBELUTLKV", "1bc341a0dd210569ba3f15b3486342535b4bbfce35e3731b4e00da141b6397a5"),
    ("64175", "LFQSCWFLJHTTHZ", "35bbe13dfc31c35560d15765eb391170939aafa9180ce2e4ccf04397d417d776"),
]
AROMATIC = dict(AC=2, ACH=6, ACCH3=2)
COUNTS = [AROMATIC, AROMATIC, dict(CH3OH=1), dict(CH3=1, CH2=1, OH=1)]


def pure(pin):
    result = []
    for cas, key, digest in WEB:
        html = pin(Path("quarantine", "C"+cas+".html"), digest).decode()
        assert key+"-UHFFFAOYSA-N" in html and "je049607b" not in html.lower()
        table = html.split('aria-label="Enthalpy of fusion">')[1].split("</table>")[0]
        assert "kJ/mol" in table and "Temperature (K)" in table
        fusion, temperatures = [], []
        for row in re.findall(r"<tr\b[^>]*>(.*?)</tr>", table, re.S):
            cells = [unescape(re.sub("<[^>]+>", "", cell)).strip()
                     for cell in re.findall(r"<td\b[^>]*>(.*?)</td>", row, re.S)]
            if cells:
                year, = re.findall(r"\b(?:19|20)\d{2}\b", cells[-2])
                if int(year) < 2004:
                    fusion.append(float(cells[0])*1000)
                    temperatures.append(float(cells[1]))
        result.append((median(temperatures), median(fusion)))
    return result


def groups(mask):
    doc = json.loads(mask.pinned(Path("quarantine/je049607b.json"), TARGET))
    assert int(doc["Citation"]["yrPubYr"]) == 2005
    assert {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]} == {
        i: k+"-UHFFFAOYSA-N" for i, (_, k, _) in enumerate(WEB, 1)}
    return [g for g in doc["PureOrMixtureData"] if len(g["Component"]) == 3]


def design(records, mask):
    points = []
    for g in records:
        i, j, solvent = mask.component_ids(g)
        assert (i, j) == (1, 2) and solvent in (3, 4) and mask.property_name(g) == mask.SLE
        for v in g["Variable"]:
            assert v["VariableID"]["VariableType"]["eComponentComposition"] == "Mole fraction"
            assert v["VarPhaseID"]["eVarPhase"] == "Liquid"
            assert v["nVarNumber"] == v["VariableID"]["RegNum"]["nOrgNum"]
        assert len(g["NumValues"]) == 64
        for row in g["NumValues"]:
            values = {v["nVarNumber"]: v["nVarValue"] for v in row["VariableValue"]}
            assert set(values) == {1, 2} and min(values.values()) >= 0 and sum(values.values()) <= 1
            points.append((solvent, values[1], values[2]))
    assert len(points) == 128 and {p[0] for p in points} == {3, 4}
    return sorted(points)


def project():
    from contact import mask
    records = groups(mask)
    data = design(records, mask)
    scrambled = deepcopy(records[::-1])
    for g in scrambled:
        g["NumValues"].reverse()
        g["PhaseID"] = None
        for row in g["NumValues"]:
            row["PropertyValue"] = None
    assert data == design(scrambled, mask)
    parameters = mask.activity_inputs(dict(AC="[3]ACH", ACH="[3]ACH", ACCH3="[4]ACCH2",
                                           CH3OH="[6]CH3OH", CH3="[1]CH2", CH2="[1]CH2", OH="[5]OH"))
    return dict(controls=pure(mask.pinned), rows=data, parameters=parameters)


def forecast(data):
    result = []
    for solvent, a, b in data["rows"]:
        # Zeros are exact boundaries. An absent species cannot be a last solid.
        feed = [(i, v) for i, v in ((0, a), (1, b), (solvent-1, 1-(a+b))) if v > 0]
        tm, h = zip(*(data["controls"][i] for i, _ in feed), strict=True)
        activity = dict(counts=[COUNTS[i] for i, _ in feed], **data["parameters"])
        result.append(fc.forecast([v for _, v in feed], tm, h, [100., 650.], activity))
    return result


if __name__ == "__main__":
    if not __debug__ or sys.argv[1:] not in (["project"], ["forecast"]):
        raise SystemExit("Run without -O and choose project or forecast.")
    obj = project() if sys.argv[1] == "project" else forecast(json.loads(Path("external.json").read_bytes()))
    print(json.dumps(obj, allow_nan=False, sort_keys=True))
