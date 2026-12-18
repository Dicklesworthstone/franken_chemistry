"""Second paper. Predict both acids from other homologs before predicting their joint liquidus."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE))
from trial import digest, dump, model, require

import thermal_crystal as crystal
import thermal_estimates as estimates

DONOR = "fb18f380f5f1d9db06da4d24c0025d7cd0f0b53fc37f8d2d8e26517da1a6452d"
BLOCKS = ["GHVNFZFCNZKVNT", "POULHZVOKOAJMA", "TUNFSRHWOTWDNC", "IPCSVZSSVZVIGE", "QIQXTHQIDYTFRH"]
ARMS = ("neighbor", "affine", "fragments", "linear")


def smiles(n):
    return "C"*n+"(=O)O"


def references(source):
    require(digest(source) == DONOR, "wrong donor")
    doc = json.loads(source.read_bytes())
    require(doc["Citation"]["sDOI"] == "10.1016/j.fluid.2017.04.007", "wrong DOI")
    keys = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    out = {}
    for i, block in enumerate(BLOCKS, 4):
        require(keys[i] == block+"-UHFFFAOYSA-N", "wrong homolog")
        n = 2*i+2
        p = {}
        for group in doc["PureOrMixtureData"]:
            if model.ids(group) != (i,):
                continue
            name, _ = model.prop(group)
            if name in ("Normal melting temperature, K", model.HEAT):
                row, = group["NumValues"]
                require(name not in p and {s["ePhase"] for s in group["PhaseID"]}
                        == {"Crystal", "Liquid", "Air at 1 atmosphere"}, "ambiguous pure transition")
                p[name] = model.value(group, row)
        card = estimates.Solid(estimates.structure(smiles(n))[2], p["Normal melting temperature, K"],
                               1000*p[model.HEAT])
        out[smiles(n)] = card
    return out


def components(pair, library):
    require(pair[0] in (8, 10, 12, 14) and pair[1]-pair[0] == 6, "unsupported pair")
    train = {key: v for key, v in library.items() if key not in {smiles(n) for n in pair}}
    train_ns = sorted(estimates.structure(key)[1] for key in train)
    choices = {arm: [] for arm in ARMS if arm != "linear"}
    for n in pair:
        ref = min(train_ns, key=lambda k: (abs(k-n), k))
        base = estimates.chain_card(smiles(n), train)
        require(base["train"] == train_ns and not set(pair).intersection(train_ns), "target in training")
        pure = estimates.Solid(**base["card"])
        tm = crystal.melting(smiles(n), {smiles(ref): train[smiles(ref)].tm_K})["tm_K"]
        choices["neighbor"].append(estimates.Solid(pure.g_mol, tm, pure.fusion_J_mol))
        choices["affine"].append(pure)
        choices["fragments"].append(estimates.Solid(**estimates.fragments(smiles(n))["card"]))
    return train_ns, choices


def point(cards, x):
    values = {k: estimates.binary(components, x) for k, components in cards.items()}
    a, b = cards["neighbor"]
    values["linear"] = x*a.tm_K + (1-x)*b.tm_K
    return values


def predict(source):
    library = references(source)
    curves = {}
    for n in (8, 10, 12, 14):
        train, cards = components((n, n+6), library)
        curves[str(n)] = {"train": train, "crossing_K_x": estimates.invariant(cards["neighbor"]),
                          "grid": [point(cards, x/100) for x in range(101)]}
    return {"colour": "Estimated", "admitted": False, "grants": [], "curves": curves}


if __name__ == "__main__":
    dump(sys.argv[2], predict(Path(sys.argv[1])))
