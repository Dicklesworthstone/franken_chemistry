"""Unfitted multicomponent prediction from pure data. See FOUR.md."""
import json
import sys
from dataclasses import replace
from hashlib import sha256
from hmac import compare_digest
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phase
import records


def project(directory, name):
    raw = (directory/(name+".json")).read_bytes()
    phase.check(compare_digest(sha256(raw).hexdigest(), records.PINS[name]), "changed pure source")
    doc = json.loads(raw)
    ids = records.identify(doc)
    values = {}
    for g in doc["PureOrMixtureData"]:
        if len(g["Component"]) != 1:
            continue
        k = ids[records.model.ids(g)[0]]
        if k not in "ALNT":
            continue
        field, _ = records.model.prop(g)
        pt, = g["NumValues"]
        card = values.setdefault(k, {})
        phase.check(field not in card and {p["ePhase"] for p in g["PhaseID"]} ==
                    {"Crystal", "Liquid", "Air at 1 atmosphere"}, "ambiguous pure input")
        card[field] = records.model.value(g, pt)
    return {k: phase.Solid(records.molar_mass(k), c["Normal melting temperature, K"],
                           1000*c[records.model.HEAT]) for k, c in values.items()}


def calculate(pure, steps):
    result = {}
    for n in (2, 3, 4):
        for keys in combinations("ALNT", n):
            rows = {}
            for arm in ("path", "ideal"):
                components = []
                for k in keys:
                    p = pure[k]
                    if arm == "path":
                        p = replace(p, delta_cp_J_mol_K=p.fusion_J_mol/p.tm_K)
                    components.append(phase.Phase(p, steps.get(k, ()) if arm == "path" else ()))
                t, x = phase.eutectic(components)
                m = [z*p.pure.g_mol for p, z in zip(components, x, strict=True)]
                heat = 0.
                for p, z in zip(components, x, strict=True):
                    phase.check(all(t != u for u, _ in p.steps), "ambiguous latent heat at transition")
                    heat += z*(p.pure.fusion(t)[1]+sum(h for u, h in p.steps if t < u))
                rows[arm] = {"C": t-273.15, "x": x, "w": [v/sum(m) for v in m],
                             "ideal_fusion_J_g": heat/sum(m)}
            result["".join(keys)] = rows
    return phase.report(systems=result, primary="path")


def forecast(q):
    steps = records.transitions(q)
    phase.check(compare_digest(sha256(json.dumps(steps, sort_keys=True).encode()).hexdigest(),
                               "008a3a65d4ccc9a9a1b5f4bdccf6d4dcfe287a86a5085468c055e65fd520acca"),
                "unexpected solid transition data")
    return calculate({**project(q, records.LINEAR), **project(q, "je400686f")}, steps)


if __name__ == "__main__":
    with Path(sys.argv[2]).open("x") as out:
        json.dump(forecast(Path(sys.argv[1])), out, sort_keys=True, allow_nan=False)
        out.write("\n")
