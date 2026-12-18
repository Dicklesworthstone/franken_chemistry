"""Score only the first complete experimental constants after checking the molecule returned by CCCBDB."""
import json
from pathlib import Path
import re
from statistics import mean
import sys

from rdkit import Chem

sys.path.insert(0, str(Path(__file__).resolve().parent))
from score import CAS, packets, verified


def triple(raw, expected_key):
    html = raw.decode("latin1")
    key = re.search(r"\b[A-Z]{14}-[A-Z]{10}-[A-Z]\b", html)
    if not key or key[0] != expected_key:
        return "wrong identity"
    block = html.split('title="Rotational Constants">', 1)[1].split("</table>", 1)[0]
    if "cm<SUP>-1</SUP>" not in block:
        raise ValueError("Unknown units")
    for row in re.split("<tr>", block, flags=re.I)[1:]:
        vals = re.findall(r"<td>\s*([0-9]+(?:\.[0-9]+)?)\s*</td>", row, flags=re.I)
        if len(vals) == 3:
            return sorted(map(float, vals), reverse=True)
    return "no triple"


def score(data):
    graphs = json.loads(data["blind/graphs.json"])["graphs"]
    rotors = json.loads(data["blind/rotors.json"])
    manifest = Path(__file__).with_name("rotors.sha256")
    hashes = {p: h for h, p in (s.split("  ", 1) for s in manifest.read_text().splitlines())}
    scores = {}
    missing = {}
    if set(rotors) != set(CAS) - {"formaldehyde"}:
        raise ValueError("Panel changed")
    for name, methods in rotors.items():
        path = Path("quarantine", name+".abc.html")
        key = Chem.MolToInchiKey(Chem.MolFromSmiles(graphs[name]["canonical"]))
        ref = triple(verified(path.read_bytes(), hashes[str(path)]), key)
        if isinstance(ref, str):
            missing[name] = ref
            continue
        scores[name] = {method: [100*abs(p-v)/v for p, v in zip(abc, ref, strict=True)]
                        for method, abc in methods.items()}
    avg = {m: mean(mean(s[m]) for s in scores.values()) for m in ("mmff", "pbe")}
    worst = {m: max(max(s[m]) for s in scores.values()) for m in avg}
    passed = len(scores) >= 5 and avg["pbe"] <= 2 and worst["pbe"] <= 5 and avg["pbe"] < avg["mmff"]
    return dict(errors=scores, missing=missing, mape=avg, maximum=worst, passes=passed)


if __name__ == "__main__":
    print(json.dumps(score(packets(sys.argv[1])), allow_nan=False, indent=2))
