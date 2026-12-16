"""Project composition-only jobs, then forecast in a separate directory without the papers."""
import argparse
from collections import defaultdict
from decimal import Decimal
from pathlib import Path
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "lab-notebook/thermal-memory/extension")]
import thermal
from cold_start import library, molar_mass, save
from crystal_score import activity_inputs, document, fingerprint, pinned
from lattice_trial import component_ids, identifiers, property_name

model = thermal.model
SOURCES = {
    "triolein": ("j.fluid.2015.06.015", "601f38cd3ee3aec348ac6fd1c3494e1d2d236ce5a2d156f2edc85cf27c1f9feb",
                 "PHYFQTYBJUILEZ-IUPFWZBJSA-N", "C57H104O6", "CCCCCCC/C=C\\CCCCCCCC", 10),
    "trilaurin": ("j.fluid.2016.04.008", "9140b9cb62e6206f795867946a1eb545e7a8a5ff2b72adaa335fe55b6df6aaef",
                  "VMPHSYLJUKZBJJ-UHFFFAOYSA-N", "C39H74O6", "CCCCCCCCCCC", 14),
}
MELT = "Normal melting temperature, K"
HEAT = "Molar enthalpy of transition or fusion, kJ/mol"
SLE = "Solid-liquid equilibrium temperature, K"
EUTECTIC = "Eutectic temperature, K"
INPUT = Path("triester-input.json")
OUTPUT = Path("triester-forecast.json")


def papers():
    return {key: document(pinned(Path("quarantine", name+".json"), digest))
            for key, (name, digest, *_) in SOURCES.items()}


def values(group):
    prop, = group["Property"]
    for row in group["NumValues"]:
        entry, = row["PropertyValue"]
        assert entry["nPropNumber"] == prop["nPropNumber"]
        yield entry["nPropValue"]


def target_x(group, target):
    """ThermoML switches between fixed pressure and a pressure column across branches."""
    assert component_ids(group) == (1, target) and property_name(group) == SLE
    variables = {v["nVarNumber"]: v for v in group["Variable"]}
    assert len(variables) == len(group["Variable"])
    for pt in group["NumValues"]:
        pressure, x = [], None
        for c in group.get("Constraint", []):
            assert c["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
            pressure.append(c["nConstraintValue"])
        numbers = [v["nVarNumber"] for v in pt["VariableValue"]]
        assert sorted(numbers) == sorted(variables)
        for v in pt["VariableValue"]:
            var = variables[v["nVarNumber"]]
            ident = var["VariableID"]
            kind = ident["VariableType"]
            if kind.get("ePressure") == "Pressure, kPa":
                pressure.append(v["nVarValue"])
            else:
                assert x is None and kind["eComponentComposition"] == "Mole fraction"
                assert var["VarPhaseID"]["eVarPhase"] == "Liquid"
                i = ident["RegNum"]["nOrgNum"]
                f = Decimal(str(v["nVarValue"]))
                assert i in (1, target) and 0 <= f <= 1
                x = float(f if i == target else 1-f)
        assert pressure == [94.6] and x is not None
        yield x


def project(docs):
    """Only the pure partner's liquid transitions and sorted composition sets cross from new papers."""
    cards, keys = library()
    parameters = activity_inputs({"CH3":"[1]CH2", "CH2":"[1]CH2", "CH":"[1]CH2", "CH=CH":"[2]C=C",
                                  "OH":"[5]OH", "COOH":"[20]COOH", "CH2COO":"[11]CCOO"})
    jobs = {}
    for key, (name, _, partner_id, formula, tail, first) in SOURCES.items():
        doc = docs[key]
        assert doc["Citation"]["sDOI"] == "10.1016/" + name
        targets = {i: "C"*(first+2*((i-2)%3)) + ("(=O)O" if i <= 4 else "O") for i in range(2, 8)}
        assert len(doc["Compound"]) == 7
        assert identifiers(doc) == {1:partner_id, **{i:keys[s] for i,s in targets.items()}}
        compounds = {c["RegNum"]["nOrgNum"]: c["sFormulaMolec"] for c in doc["Compound"]}
        assert compounds[1] == formula
        xs, pure = defaultdict(list), defaultdict(list)
        for group in doc["PureOrMixtureData"]:
            ids, field = component_ids(group), property_name(group)
            if ids == (1,) and field in (MELT, HEAT):
                assert "Liquid" in {p["ePhase"] for p in group["PhaseID"]}
                pure[field].extend(values(group))
            elif len(ids) == 2 and field == SLE:
                xs[ids[1]].extend(target_x(group, ids[1]))
        assert (len(pure[MELT]), len(pure[HEAT])) == ((1, 1) if key == "triolein" else (2, 3))
        partner = dict(g_mol=molar_mass(formula), tm_K=median(pure[MELT]), fusion_J_mol=1000*median(pure[HEAT]))
        for i, smiles in targets.items():
            assert abs(molar_mass(compounds[i]) - model.structure(smiles)[2]) < 1e-9
            grid = sorted(xs[i])
            assert len(set(grid)) == len(grid) == (12 if key == "trilaurin" and i == 4 else 11)
            assert grid[0] == 0 and grid[-1] == 1
            family = model.structure(smiles)[0]
            refs = {s:vars(c) for s,c in cards.items() if s != smiles and model.structure(s)[0] == family}
            assert len(refs) == 4
            jobs[f"{key}-{i}"] = dict(smiles=smiles, library=refs, basis="mole", target_fractions=grid[1:-1],
                                       partner_smiles=f"O=C(OCC(OC(=O){tail})COC(=O){tail}){tail}", partner=partner,
                                       include_crystal=True)
    return dict(jobs=jobs, parameters=parameters)


def ideal(card, inputs):
    pair = [model.Solid(**card), model.Solid(**inputs["partner"])]
    t, x = model.invariant(pair)
    return dict(eutectic_K=t, eutectic_target_x=x,
                liquidus_K=[model.binary(pair, w) for w in inputs["target_fractions"]])


def predict(inputs, parameters):
    """Exactly one held-out structure per call. No old target card or article response enters here."""
    out = thermal.estimate(dict(operation="mixture", inputs=inputs))
    assert not out["admitted"] and not out["grants"]
    pure = out["pure"]
    curves = out["curves"]
    near = min(inputs["library"], key=lambda k: (abs(len(k)-len(inputs["smiles"])), len(k)))
    one = thermal.melting(inputs["smiles"], {near:inputs["library"][near]["tm_K"]})
    pure["one"] = dict(pure["card"], tm_K=one["tm_K"])
    curves["one"] = ideal(pure["one"], inputs)
    try:
        extra = dict(group_liquid=dict(parameters=parameters, pressure_Pa=94600))
        group = thermal.estimate(dict(operation="mixture", inputs=dict(inputs, **extra)))["group_liquid"]
        assert group["temperature_input"] == "crystal" and not group["admitted"]
        curves["group"] = dict(eutectic_K=group["eutectic"]["temperature_interval_K"][0],
                               eutectic_target_x=group["eutectic"]["x_first_interval"][0],
                               liquidus_K=[p["liquidus_interval_K"][0] for p in group["points"]])
    except model.DomainError as exc:
        curves["group"] = exc.detail
    return dict(curves=curves, pure={k:pure[k] for k in ("nearest", "one", "card", "crystal")})


def forecast(design):
    return model.report(design=fingerprint(design),
                        jobs={k:predict(v, design["parameters"]) for k,v in design["jobs"].items()})


def controls(design, result):
    """More expensive controls, run only after freezing the missing-target forecasts."""
    assert result["design"] == fingerprint(design)
    cards, _ = library()
    jobs = {}
    for k, job in design["jobs"].items():
        old = vars(cards[job["smiles"]])
        pure = result["jobs"][k]["pure"]["crystal"]
        jobs[k] = {name:ideal(card, job) for name,card in (
            ("older_T", dict(pure, tm_K=old["tm_K"])),
            ("older_heat", dict(pure, fusion_J_mol=old["fusion_J_mol"])), ("older_both", old))}
    return model.report(forecast=fingerprint(result), jobs=jobs)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=["mask", "forecast"])
    step = parser.parse_args().step
    if step == "mask":
        save(INPUT, project(papers()))
    else:
        save(OUTPUT, forecast(document(INPUT.read_bytes())))
