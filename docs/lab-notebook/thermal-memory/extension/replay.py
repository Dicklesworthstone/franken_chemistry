"""Read only from a local quarantine and compare outcomes with the saved calculations."""
from pathlib import Path
import json
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import BD, HERE, TARGETS, library, partner, source
from cold_score import check_digest, score
from comparisons import evaluate
from viewer import display
from witness import scenarios


def check_cli():
    """Replay in target-first order, comparing both estimators to the pre-reveal predictions."""
    cards, _ = library()
    partners = {"alkane": "C"*18, "ester": "C"*18+"(=O)OCCCC", "recovery": "C"*10+"O"}
    frozen = json.loads((HERE / "cold.json").read_bytes())["rows"]
    checked = 0
    for study, targets in TARGETS.items():
        doc, _ = source(study)
        groups = {r["nPureOrMixtureDataNumber"]: r for r in doc["PureOrMixtureData"]}
        for i, key in targets.items():
            rows = [r for r in frozen if r["study"] == study and r["target"] == key]
            inputs = dict(smiles=key, library={k: vars(v) for k,v in cards.items() if k != key})
            fractions = []
            for r in rows:
                if r["kind"] != "last_K":
                    continue
                group = groups[r["group"]]
                variable, = group["Variable"]
                field = variable["VariableID"]
                point, = group["NumValues"][r["row"]]["VariableValue"]
                x = point["nVarValue"]
                fractions.append(x if field["RegNum"]["nOrgNum"] == i else 1-x)
            if fractions:
                inputs.update(partner_smiles=partners[study], partner=vars(partner(study, doc, cards)),
                              basis="mass" if study == "ester" else "mole", target_fractions=fractions)
            request = dict(operation="mixture" if fractions else "chain", inputs=inputs)
            result = subprocess.run([sys.executable, "-IB", "-Werror", str(BD / "thermal.py"), "-"],
                                    input=json.dumps(request, allow_nan=False), text=True,
                                    stdout=subprocess.PIPE, timeout=10)
            if result.returncode:
                raise ValueError(result.stdout)
            answer = json.loads(result.stdout)
            assert answer["colour"] == "Estimated" and answer["admitted"] is False and not answer["grants"]
            for tag in ("card", "nearest"):
                predicted = dict(answer.get("pure", answer)[tag])
                points = iter(())
                if fractions:
                    curve = answer["curves"][tag]
                    x = curve["eutectic_target_x"]
                    predicted.update(te_K=curve["eutectic_K"], x1=x if i == 1 else 1-x)
                    points = iter(curve["liquidus_K"])
                for r in rows:
                    value = next(points) if r["kind"] == "last_K" else predicted[r["kind"]]
                    assert abs(value-r[tag]) < 1e-9, (study, key, tag, r["group"], r["row"])
                    checked += 1
                assert next(points, None) is None
    assert checked == 2 * len(frozen) == 116
    print("CLI matched both predictors for all 44 masked and 14 recovery targets.")


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep assertions enabled")
    check_digest(HERE/"plan.md", "971a831ab46dbca72772abe8db26e0a89aedbabe3dd50e94b95904d5a10fa12c")
    check_digest(HERE/"cold_start.py", "0aa3d4648477ce4fc71f62f036332b77aaf0ec1152333e9b59667da70570c49d")
    for file, run in [("cold-scores.json", score), ("comparisons.json", evaluate),
                      ("witness.json", scenarios), ("design.html", display)]:
        expected = (HERE/file).read_text()
        actual = run()
        if file.endswith(".json"):
            actual = json.dumps(actual, sort_keys=True, indent=1, allow_nan=False) + "\n"
        if actual != expected:
            raise ValueError(f"{file} changed. Check data bytes, runtime and model versions.")
        print(file, "matched")
    check_cli()
    print("Estimated calculations only. No new observations or validation.")
