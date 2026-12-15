"""Project compositions only, then forecast from four independent pure-substance tables."""
from html import unescape
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from phase_replay import data, thermal
from crystal_score import document, fingerprint, pinned
from crystal_trial import model, save
from webbook_snapshot import read_page

DOI = "10.1016/j.fluid.2019.04.023"
LOCK = "55e44602199c3ce3a978bb99a5df4bd8019540fefdbcffa081d1cf0f065eb612"
DESIGN = "5f9585d0d19e2412fdb2d8aab4b177b02c6d70fd551e4ed6dfd2e090f9479fc9"
ROOT = Path("quarantine")
RAW = ROOT/"j.fluid.2019.04.023.json"
REFERENCES = [
    ("112403", "SNRUBQQJIBEYMU", "2b3e84e85e513bc000f2091b0defa8ecc486a4572d57cc91e4a365af623f12ce"),
    ("629505", "IIYFAKIEWZDVMP", "6e19e3473384e03bb38d52c701d72f24074f33e31a09ebe0b60fbe1941dac1a1"),
    ("629594", "BGHCVCJVXZWKCC", "84f8eff430fbb43bfc15a8fb01fadce09f07336c4ba77821f79d07f4202c890a"),
    ("629629", "YCOZIPAWZNQLMR", "06e4ea6ac728915dce24405ce8693ab69e868a2e822d9c0be7ead298083a6f06"),
]
PAIRS = [(1, 3), (2, 4)]
INPUT = Path("paraffin-input.json")
OUTPUT = Path("paraffin-forecast.json")


def reference(n, cas, key, sha):
    page = read_page(ROOT/f"C{cas}.html", sha)
    assert key+"-UHFFFAOYSA-N" in page
    mass = float(re.search(r"Molecular weight</a>:</strong> ([\d.]+)", page)[1])
    kind = "phase transition" if n % 2 else "fusion"
    table = page.split(f'aria-label="Enthalpy of {kind}">')[1].split("</table>")[0]
    rows = []
    for tr in re.findall(r"<tr[^>]*>(.*?)</tr>", table, re.S):
        cells = [" ".join(unescape(re.sub(r"<[^>]+>", "", cell)).split())
                 for cell in re.findall(r"<td[^>]*>(.*?)</td>", tr, re.S)]
        if any(c.startswith("Finke, Gross, et al., 1954") for c in cells):
            rows.append(cells)
    assert len(rows) == 1+n%2 and "kJ/mol" in table and "Temperature (K)" in table
    transition = None
    if n % 2:
        assert rows[0][2:4] == ["crystaline, II", "crystaline, I"]
        assert rows[1][2:4] == ["crystaline, I", "liquid"]
        transition = dict(transition_K=float(rows[0][1]), transition_J_mol=float(rows[0][0])*1000)
    return dict(name="C"*n, mass=mass, tm_K=float(rows[-1][1]),
                fusion_J_mol=float(rows[-1][0])*1000, transition=transition)


def project(doc):
    assert doc["Citation"]["sDOI"] == DOI
    ids = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    assert len(doc["Compound"]) == 4
    assert ids == {i: k+"-UHFFFAOYSA-N" for i, (_, k, _) in enumerate(REFERENCES, 1)}
    groups = doc["PureOrMixtureData"]
    assert [g["nPureOrMixtureDataNumber"] for g in groups] == list(range(1, 17))
    weights = []
    for idx, (light, heavy) in enumerate(PAIRS):
        # Discard phase identity, group boundaries, all pure and mixture labels.
        w = []
        for g in groups[10+4*idx:12+4*idx]:
            assert sorted(c["RegNum"]["nOrgNum"] for c in g["Component"]) == [light, heavy]
            constraint, = g["Constraint"]
            assert constraint["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
            assert constraint["nConstraintValue"] == 101
            var, = g["Variable"]
            assert var["VarPhaseID"]["eVarPhase"] == "Liquid"
            assert var["VariableID"]["VariableType"]["eComponentComposition"] == "Mass fraction"
            assert var["VariableID"]["RegNum"]["nOrgNum"] == heavy
            for pt in g["NumValues"]:
                entry, = pt["VariableValue"]
                assert entry["nVarNumber"] == var["nVarNumber"] and 0 <= entry["nVarValue"] <= 1
                w.append(entry["nVarValue"])
        weights.append(w)
    assert list(map(len, weights)) == [18, 17]
    return dict(source=LOCK, weights=weights,
                pure=[reference(n, *ref) for n, ref in enumerate(REFERENCES, 12)])


def heavy_mass(x, a, b):
    return (1-x)*b["mass"]/(x*a["mass"]+(1-x)*b["mass"])


def forecast(design):
    assert design["source"] == LOCK and fingerprint(design) == DESIGN
    trials = []
    for (i, j), weights in zip(PAIRS, design["weights"], strict=True):
        a, b = (design["pure"][k-1] for k in (i, j))
        names = [a["name"], b["name"]]
        xs = [(1-w)/a["mass"]/((1-w)/a["mass"]+w/b["mass"]) for w in weights]
        assert all(abs(heavy_mass(x, a, b)-w) < 1e-14 for x, w in zip(xs, weights, strict=True))
        trial = dict(linear_K=[x*a["tm_K"]+(1-x)*b["tm_K"] for x in xs])
        for tag in ("single", "competing"):
            phases = {c["name"]: data(c, c["transition"] if tag == "competing" else None, 101000)
                      for c in (a, b)}
            args = dict(pair=names, phases=phases, target_x=xs)
            out = thermal.estimate(dict(operation="phase_curve", inputs=args))
            eut = out["eutectic"]
            trial[tag] = dict(points=out["points"], eutectic_K=eut["temperature_interval_K"],
                              heavy_mass_fraction=[heavy_mass(x, a, b) for x in reversed(eut["x_first_interval"])])
        trials.append(trial)
    return model.report(design=fingerprint(design), trials=trials)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep validation assertions on")
    if sys.argv[1:] == ["project"]:
        result = project(document(pinned(RAW, LOCK)))
        assert fingerprint(result) == DESIGN
        save(INPUT, result)
    elif sys.argv[1:] == ["predict"]:
        result = forecast(document(pinned(INPUT, DESIGN)))
        save(OUTPUT, result)
    else:
        raise SystemExit("expected project or predict")
    print(fingerprint(result))
