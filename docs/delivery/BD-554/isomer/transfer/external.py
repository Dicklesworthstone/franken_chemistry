"""Pre-read binary and ternary predictions for the glutaric, azelaic and sebacic paper."""
import json
import sys
from hashlib import sha256
from hmac import compare_digest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phase
import records
import study

SETS = ("LN", "LT", "NT", "LNT")


def forecast(q):
    papers = {k: records.read(q, k) for k in records.PINS}
    pure = {k: papers["je400686f" if k == "L" else records.LINEAR].pure[k] for k in "LNT"}
    steps = records.transitions(q)
    phase.check(compare_digest(sha256(json.dumps(steps, sort_keys=True).encode()).hexdigest(),
                               "008a3a65d4ccc9a9a1b5f4bdccf6d4dcfe287a86a5085468c055e65fd520acca"),
                "unexpected solid transition data")
    models, audit = study.fit(papers, set(SETS), pure, steps)
    for item in audit.values():
        phase.check(set(SETS).isdisjoint(item["train"]), "outcome entered calibration")
    curves = {}
    for key in SETS:
        curves[key] = {}
        for arm, model in models.items():
            phases = [model[k] for k in key]
            te, xe = phase.eutectic(phases)
            mass = [p.pure.g_mol*x for p, x in zip(phases, xe, strict=True)]
            curves[key][arm] = {"C": te-273.15, "x": xe, "w": [m/sum(mass) for m in mass]}
    return phase.report(systems=curves, calibration=audit, primary="transfer")


if __name__ == "__main__":
    with Path(sys.argv[2]).open("x") as out:
        json.dump(forecast(Path(sys.argv[1])), out, sort_keys=True, allow_nan=False)
        out.write("\n")
