"""Build six inputs. No PropertyValue from any ternary block, including boundary rows."""
from collections import defaultdict
from decimal import Decimal
from hashlib import sha256
from itertools import combinations
from pathlib import Path
import json
import re

if not __debug__:
    raise RuntimeError("Assertions must be enabled")
PAPERS = ["10.1021/"+name for name in
          ("acs.jced.7b00429", "acs.jced.8b00176", "je050010l", "je050538q", "je201009c")]
PAPERS.append("10.1016/j.fluid.2018.10.024")
PROPS = {"Mass density, kg/m3": "rho", "Speed of sound, m/s": "c", "Refractive index (Na D-line)": "n"}
ATOMIC = dict(C=12.011, H=1.008, O=15.999, F=18.998403, N=14.007, S=32.06, Cl=35.45)


def molar_mass(formula):
    terms = re.findall(r"([A-Z][a-z]?)([0-9]*)", formula)
    assert terms and "".join(a+b for a, b in terms) == formula
    return round(sum(ATOMIC[a]*int(b or "1") for a, b in terms) / 1000, 10)


def read(doi):
    data = (Path("quarantine")/(doi.split("/")[-1]+".json")).read_bytes()
    doc = json.loads(data, parse_float=Decimal)
    assert doc["Citation"]["sDOI"].lower() == doi
    return doc, sha256(data).hexdigest()


def conditions(block, row, ids):
    variables = {v["nVarNumber"]: v["VariableID"] for v in block.get("Variable", [])}
    entries = [(v["ConstraintID"], "ConstraintType", v["nConstraintValue"]) for v in block.get("Constraint", [])]
    entries += [(variables[v["nVarNumber"]], "VariableType", v["nVarValue"]) for v in row.get("VariableValue", [])]
    x, state = {}, {}
    for key, label, value in entries:
        kind, = [v for k, v in key[label].items() if k.startswith("e")]
        if kind == "Mole fraction":
            i = key["RegNum"]["nOrgNum"]
            assert i in ids and i not in x
            x[i] = Decimal(value)
        else:
            assert kind in ("Temperature, K", "Pressure, kPa", "Frequency, MHz") and kind not in state
            state[kind] = float(value)
    last, = set(ids) - x.keys()
    x[last] = 1-sum(x.values())
    assert min(x.values()) >= 0 and max(x.values()) <= 1
    return state, x


def extract(doi, strip=False):
    doc, digest = read(doi)
    compounds = {v["RegNum"]["nOrgNum"]: v for v in doc["Compound"]}
    assert set(compounds) == {1, 2, 3}
    names = {i: c["sStandardInChIKey"] for i, c in compounds.items()}
    assert len(set(names.values())) == 3
    controls = defaultdict(list)
    targets = defaultdict(dict)
    occurrences = defaultdict(int)
    blocks, pressures, frequencies = set(), set(), set()
    for b in doc["PureOrMixtureData"]:
        block = b["nPureOrMixtureDataNumber"]
        assert block not in blocks
        blocks.add(block)
        prop, = b["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = PROPS.get(spec["ePropName"])
        if k is None:
            continue
        assert [v["ePhase"] for v in b["PhaseID"]] == ["Liquid"]
        ids = sorted(v["RegNum"]["nOrgNum"] for v in b["Component"])
        assert len(ids) == len(set(ids)) and set(ids) <= names.keys()
        for j, row in enumerate(b["NumValues"]):
            state, x = conditions(b, row, ids)
            t, p = state["Temperature, K"], state["Pressure, kPa"]
            assert 100 <= p <= 101.325
            pressures.add(p)
            if k == "c":
                frequencies.add(state.get("Frequency, MHz"))
            if len(ids) == 3:
                if strip:
                    del row["PropertyValue"]
                if min(x.values()) > 0:
                    fractions = tuple(x[i] for i in ids)
                    loc = targets[t, fractions, occurrences[t, fractions, k]]
                    occurrences[t, fractions, k] += 1
                    loc[k] = [block, j]
                continue
            active = tuple(i for i in ids if x[i] > 0)
            obs, = row["PropertyValue"]
            assert prop["nPropNumber"] == obs["nPropNumber"]
            controls[t, active, x[active[0]], k].append((len(ids), p, float(obs["nPropValue"])))
    assert targets and len(frequencies) <= 1
    fields = ("rho", "c" if frequencies else "n")
    assert all(set(loc) == set(fields) for loc in targets.values())
    freq = next(iter(frequencies), None)
    models, rows = [], []
    differences = defaultdict(float)
    for index, temp in enumerate(sorted({t for t, _, _ in targets})):
        def card(ids, x):
            out = {}
            for k in fields:
                candidates = sorted(controls[temp, ids, x, k])
                assert candidates, (doi, temp, ids, x, k, "missing control")
                # Duplicate endpoints must agree, regardless of the source block.
                assert len({v for _, _, v in candidates}) == 1, (doi, temp, ids, k, "conflicting controls")
                out[k] = candidates[0][-1]
                for _, _, v in candidates:
                    differences[k] = max(differences[k], abs(out[k]-v))
            return out

        pure = {names[i]: dict(kg_mol=molar_mass(c["sFormulaMolec"]), **card((i,), Decimal(1)))
                for i, c in sorted(compounds.items())}
        pairs = []
        for a, b in combinations(sorted(names), 2):
            points = sorted({x for t, pair, x, _ in controls if t == temp and pair == (a, b)})
            assert len(points) >= 3, (doi, temp, a, b)
            pairs.append(dict(ids=[names[a], names[b]],
                              samples=[dict(x=float(x), **card((a, b), x)) for x in points]))
        models.append(dict(components=pure, pairs=pairs, temperature_K=temp,
                           pressure_kPa=min(pressures), frequency_MHz=freq))
        for (t, fractions, _), loc in sorted(targets.items()):
            if t == temp:
                rows.append(dict(model=index, x={names[i]: float(v) for i, v in enumerate(fractions, 1)}, loc=loc))
    return dict(doi=doi, source_sha256=digest, models=models, rows=rows,
                pressure_range=sorted(pressures), duplicate_control_spread=dict(differences))


if __name__ == "__main__":
    docs = [extract(d) for d in PAPERS]
    assert docs == [extract(d, strip=True) for d in PAPERS]
    for d in docs:
        print(d["doi"], len(d["rows"]), len(d["models"]), d["duplicate_control_spread"])
    with Path("isolated/controls.json").open("x") as fp:
        json.dump(docs, fp, sort_keys=True, allow_nan=False)
