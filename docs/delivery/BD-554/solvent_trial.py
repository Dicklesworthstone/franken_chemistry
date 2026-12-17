"""Solute-only, cross-paper naphthalene trial. Prediction takes only a masked projection."""
from decimal import Decimal
from hashlib import sha256
import json
from math import log
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import lipid_physics as physics
import lipid_trial as trial
import thermal_activity as activity
from thermal_estimates import DomainError, check, report

DOI = "10.1021/je800628a"
SOURCE = "af2f5c2865ae15e62aa61a3dc7ec66e45680451578782b999bb715828f497a2a"
PURE = "10.1016/j.tca.2006.03.011"
# name, connectivity block, heavy atoms, original UNIFAC counts
SPECIES = {
    1: ("naphthalene", "UFWIBTONFRDIAS", 10, {"ACH": 8, "AC": 2}),
    2: ("acetone", "CSCPPACGZOOCGX", 4, {"CH3CO": 1, "CH3": 1}),
    3: ("ethanol", "LFQSCWFLJHTTHZ", 3, {"CH3": 1, "CH2": 1, "OH": 1}),
    4: ("toluene", "YXFVVABEGXRONW", 7, {"ACH": 5, "ACCH3": 1}),
    5: ("heptane", "IMNFDUFMRHMDMM", 7, {"CH3": 2, "CH2": 5}),
    6: ("1-butanol", "LRHPLDYGYMQRHN", 5, {"CH3": 1, "CH2": 3, "OH": 1}),
}
SIZES = {3: 18, 4: 19, 5: 12, 6: 21, 7: 17}
ARMS = ("ideal", "sites", "frozen_gamma", "unifac")


def paper(doi, digest):
    raw = (Path("quarantine")/(doi.split("/")[1]+".json")).read_bytes()
    check(sha256(raw).hexdigest() == digest, "source digest mismatch")
    doc = json.loads(raw, parse_float=Decimal)
    check(doc["Citation"]["sDOI"] == doi, f"expected ThermoML study {doi}")
    return doc


def mask(doc):
    """Drop all same-study pure data, phase labels, responses and paper text."""
    return dict(Compound=[{k: c[k] for k in ("RegNum", "sStandardInChIKey")} for c in doc["Compound"]],
                PureOrMixtureData=[
                    {**{k: g[k] for k in ("Component", "nPureOrMixtureDataNumber", "Constraint", "Variable")},
                     "Property": [{"Property-MethodID": p["Property-MethodID"]} for p in g["Property"]],
                     "NumValues": [{"VariableValue": p["VariableValue"]} for p in reversed(g["NumValues"])]}
                    for g in reversed(doc["PureOrMixtureData"]) if len(g["Component"]) > 1])


def rows(doc):
    ids = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    check(ids == {i: info[1]+"-UHFFFAOYSA-N" for i, info in SPECIES.items()}
          and len(ids) == len(doc["Compound"]), "unexpected compound identities")
    records = {}
    for g in doc["PureOrMixtureData"]:
        if len(g["Component"]) == 1:
            continue
        n = g["nPureOrMixtureDataNumber"]
        check(n in SIZES and trial.ids(g) == (1, n-1) and trial.prop(g)[0] == trial.SLE
              and len(g["NumValues"]) == SIZES[n], "different binary solubility experiment")
        for p in g["NumValues"]:
            x = trial.conditions(g, p, 101)
            check(0 < x < 1 and (n, x) not in records, "ambiguous solute fraction")
            records[n, x] = g, p
    check(len(records) == sum(SIZES.values()) and {n for n, _ in records} == SIZES.keys(), "missing solvent")
    return dict(sorted(records.items()))


def project(doc):
    check(__debug__, "keep the published parameter checks enabled")
    sys.path.insert(0, str(HERE.parents[1] / "lab-notebook/thermal-memory/extension"))
    from crystal_score import activity_inputs

    pure = paper(PURE, trial.SOURCES[PURE][0])
    solute, = [c for c in pure["Compound"] if c["RegNum"]["nOrgNum"] == 1]
    check(solute["sStandardInChIKey"] == SPECIES[1][1]+"-UHFFFAOYSA-N", "wrong pure solute")
    fusion, steps, _ = physics.pure_path([g for g in pure["PureOrMixtureData"] if trial.ids(g) == (1,)])
    check(not steps, "additional solid transition")
    parameters = activity_inputs(dict(CH3="[1]CH2", CH2="[1]CH2", ACH="[3]ACH", AC="[3]ACH",
                                      ACCH3="[4]ACCH2", OH="[5]OH", CH3CO="[9]CH2CO"))
    return dict(conditions=[list(k) for k in rows(doc)], parameters=parameters,
                card=dict(h=fusion["transition_J_mol"], tm=fusion["transition_K"]))


def system(group):
    components = [SPECIES[1], SPECIES[group-1]]
    return [c[0] for c in components], {name: groups for name, _, _, groups in components}


def predict(inputs):
    card, parameters = inputs["card"], inputs["parameters"]
    predictions = []
    for n, x in inputs["conditions"]:
        pair, counts = system(n)
        sites = trial.Sites([dict(sites=SPECIES[i][2]) for i in (1, n-1)])
        args = dict(pair=pair, pressure_Pa=101000, x_first=x, tm_K=card["tm"],
                    fusion_J_mol=card["h"], bracket_K=[150, card["tm"]])
        estimate = dict(ideal=trial.saturation(card, log(x)),
                        sites=trial.saturation(card, log(x)+sites.log_gamma([x, 1-x], None)[0]))
        refusals = {}
        for name in ("frozen_gamma", "unifac"):
            try:
                if name == "frozen_gamma":
                    groups, _ = activity.group_models(pair, counts, parameters)
                    shift = groups.log_gamma([x, 1-x], card["tm"])[0]
                    estimate[name] = trial.saturation(card, log(x)+shift)
                else:
                    result = activity.solute_saturation(**args, counts=counts, parameters=parameters)
                    estimate[name] = result["saturation_K"]
            except DomainError as error:
                refusals[name] = error.detail
        predictions.append(dict(key=[n, x], K={a: round(t, 8) for a, t in estimate.items()}, refusals=refusals))
    return report(predictions=predictions, basis="Pure naphthalene from a separate paper. Constant fusion heat. "
                  "Solute branch only. Neglect pure pressure difference. No temperature fit or solvent solid.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = project(mask(paper(DOI, SOURCE)))
    elif mode == "predict":
        result = predict(trial.melt_window.document(sys.stdin))
    else:
        raise SystemExit("expected project or predict")
    sys.stdout.buffer.write(trial.encode(result))
