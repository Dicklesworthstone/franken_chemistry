"""Compare the frozen chain model with the archive and independently with Costa et al. Tables 1–3."""
import json
import re
import subprocess
import sys
from collections import Counter, defaultdict
from decimal import Decimal
from pathlib import Path
from statistics import mean

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chain
from trial import HERE, digest, dump, model, require

LOCK = "0ec485b9f589a84ef5c46e53979e8cee91f830a9394ee4a66648211c7991e5bf"
ARCHIVE = "b46ca64b7a3b391508ac00239c185832d4bbded6871af1de1572cb852c05a815"
PAPER = "d9bec059144a4a588baf47d77b17e9d561d9052d8433bb9174140685199c4424"


def verify(forecast):
    manifest = HERE/"chain.sha256"
    require(digest(manifest) == LOCK, "changed chain manifest")
    for line in manifest.read_text().splitlines():
        hashed, name = line.split()
        path = HERE.parent/name if name == "mixing.py" else HERE/name
        require(digest(forecast if name == "chain.json" else path) == hashed, "changed file "+name)
    for line in (HERE/"manifest.sha256").read_text().splitlines():
        hashed, name = line.split()
        if name.endswith(".py"):
            require(digest(HERE/name if name == "trial.py" else HERE.parent/name) == hashed, "changed "+name)


def original(path):
    require(digest(path) == PAPER, "original PDF mismatch")
    text = subprocess.run(["pdftotext", "-layout", str(path), "-"], timeout=15, capture_output=True,
                          check=True, text=True).stdout
    rows = {}
    for i, n in enumerate((12, 8, 10), 1):
        tail = text.split(f"Table {i}\n")
        require(len(tail) == 2, "ambiguous table")
        block = tail[1].split("\n\n", 2)[-1].split("\n\n", 1)[0]
        data = re.findall(r"^([01]\.\d{4})\s+(\d{3}\.\d+)", block, re.MULTILINE)
        require(len(data) == (11 if n == 8 else 14) and data[0][0] == "0.0000" and data[-1][0] == "1.0000",
                "check pdftotext layout or incomplete table")
        rows[n] = [(Decimal(x), Decimal(y), None) for x, y in data]
    return rows


def archive(path):
    require(digest(path) == ARCHIVE, "ThermoML digest mismatch")
    doc = json.loads(path.read_bytes(), parse_float=Decimal)
    require(doc["Citation"]["sDOI"] == "10.1016/j.tca.2009.06.018", "DOI")
    keys = {k+"-UHFFFAOYSA-N": n for n, k in zip(range(8, 20, 2), ["WWZKQHOCKIZLMA", *chain.BLOCKS], strict=True)}
    counts = {c["RegNum"]["nOrgNum"]: keys[c["sStandardInChIKey"]] for c in doc["Compound"]}
    series = defaultdict(list)
    for g in doc["PureOrMixtureData"]:
        if len(g["Component"]) != 2:
            continue
        n, m = sorted(counts[j] for j in model.ids(g))
        require(m-n == 6 and 8 <= n <= 14 and model.prop(g)[0] == model.SLE, "uncovered pair or property")
        solid, = [counts[p["RegNum"]["nOrgNum"]] for p in g["PhaseID"] if p["ePhase"] == "Crystal"]
        require(solid in (n, m), "crystal identity")
        for pt in g["NumValues"]:
            x = Decimal(str(model.conditions(g, pt, 101)))
            if counts[model.ids(g)[0]] != n:
                x = 1-x
            require(pt["PropertyValue"][0]["nPropNumber"] == g["Property"][0]["nPropNumber"], "value")
            series[n].append((x, Decimal(pt["PropertyValue"][0]["nPropValue"]), solid))
    require(set(series) == {8, 10, 12}, "missing pairs")
    return series


def metrics(rows):
    mse = {k: mean(abs(r[k]) for r in rows) for k in chain.ARMS}
    return {"n": len(rows), "mae_K": mse, "bias_K": mean(r["neighbor"] for r in rows),
            "worst_K": max(abs(r["neighbor"]) for r in rows),
            "within_3K": sum(abs(r["neighbor"]) <= 3 for r in rows)}


def evaluate(sources, training):
    rows, per_pair, endpoints, endpoint_conflicts = [], {}, [], []
    for n, observations in sources.items():
        _, cards = chain.components((n, n+6), training)
        _, crossing = chain.estimates.invariant(cards["neighbor"])
        group = []
        for fraction, measured, label in observations:
            x = float(fraction)
            predictions = chain.point(cards, x)
            row = {k: v-float(measured) for k, v in predictions.items()}
            row.update(x=x, short=n)
            if label is not None:
                row["crystal_match"] = label == (n if x > crossing else n+6)
            if 0 < x < 1:
                group.append(row)
            else:
                endpoints.append(row)
                if not row.get("crystal_match", True):
                    endpoint_conflicts.append([n, x])
        per_pair[n] = metrics(group)
        rows.extend(group)
    result = metrics(rows)
    mae = result["mae_K"]
    screening = (mae["neighbor"] <= 3 and 5*result["within_3K"] >= 4*len(rows)
                 and all(mae["neighbor"] < mae[k] for k in chain.ARMS if k != "neighbor"))
    return {**result, "rows": rows, "systems": per_pair, "endpoint_metrics": metrics(endpoints),
            "endpoint_conflicts": endpoint_conflicts, "pass": screening,
            "mean_pair_mae_K": mean(s["mae_K"]["neighbor"] for s in per_pair.values()),
            "crystal_matches": sum(r["crystal_match"] for r in rows) if "crystal_match" in rows[0] else None}


def audit(root, forecast):
    verify(forecast)
    pure = root/"acids.json"
    frozen = json.loads(forecast.read_bytes())
    require(json.loads(json.dumps(chain.predict(pure))) == frozen, "drift")
    training = chain.references(pure)
    raw, pdf = archive(root/"target2.json"), original(root/"source.pdf")
    differences = {}
    for n, readings in pdf.items():
        a = Counter((x, y) for x, y, _ in raw[n])
        p = Counter((x, y) for x, y, _ in readings)
        differences[n] = {"archive_only": sum((a-p).values()), "table_only": sum((p-a).values())}
    return {"colour": "Estimated", "admitted": False, "grants": [], "discrepancies": differences,
            "as_archived": evaluate(raw, training), "original_tables": evaluate(pdf, training)}


if __name__ == "__main__":
    folder, grid, out = map(Path, sys.argv[1:])
    dump(out, audit(folder, grid))
