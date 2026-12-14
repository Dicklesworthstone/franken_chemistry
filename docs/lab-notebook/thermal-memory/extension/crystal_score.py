"""Replay the locked temperature study. Source bytes and individual observations stay in quarantine."""
from collections import defaultdict
from hashlib import sha256
from html import unescape
import json
from pathlib import Path
import re
from statistics import mean, median
import sys
from xml.etree import ElementTree
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import crystal_trial as trial
import crystal_transfer as transfer
from cold_start import digest, library, model, save
import short_chain
from thermal import fragment_pair

MASK = "ab7cff837461204993463667699184f5543467d0d0b54951678c91b15c7a6609"
LOCK = "479fd3776c867f30a2566eae279fa70b7c62a917b6c2ab360f82675fee062d5a"
TRANSFER_LOCK = "536ca519a9b5a27b64ebfc618d87d7abaf1194f50d442d389c90f88c7c0a1b03"


def fingerprint(obj):
    return sha256((json.dumps(obj, allow_nan=False, sort_keys=True, indent=1) + "\n").encode()).hexdigest()


def webbook(page, cas, key):
    """Check exact chain connectivity and CAS. Only Tfus in K, never a triple point."""
    n, suffix = trial.chain(key)
    path = "-".join(map(str, range(1, n + 1)))
    if suffix == "O":
        identity = f"C{n}H{2*n+2}O/c{path}-{n+1}"
    else:
        identity = f"C{n}H{2*n}O2/c{path}({n+1}){n+2}"
    assert f"InChI=1S/{identity}/h" in page
    assert f"CAS Registry Number:</strong> {cas[:-3]}-{cas[-3:-1]}-{cas[-1]}<" in page
    assert "</html>" in page.lower()
    averages, individual = [], []
    for row in re.findall(r"<tr\b[^>]*>(.*?)</tr>", page, flags=re.S):
        cells = [unescape(re.sub("<[^>]+>", "", s)).strip()
                 for s in re.findall(r"<td\b[^>]*>(.*?)</td>", row, flags=re.S)]
        if cells[:1] != ["Tfus"] or len(cells) < 3:
            continue
        assert cells[2] == "K" and len(cells) >= 4
        value = float(cells[1].split("±")[0].strip())
        assert 150 < value < 400
        (averages if cells[3] == "AVG" else individual).append(value)
    assert len(averages) <= 1
    if averages:
        return "average", averages[0]
    if individual:
        return "median", median(individual)
    assert "T<sub>fus</sub>" not in page
    return "missing", None


def metrics(errors):
    absolute = list(map(abs, errors))
    return dict(n=len(errors), mae_K=mean(absolute), worst_K=max(absolute),
                within_3K=sum(e <= 3 for e in absolute))


def scores(rows):
    methods = rows[0].keys()
    assert all(row.keys() == methods for row in rows)
    return {k: metrics([r[k] for r in rows]) for k in methods}


def passed(panel, count, method="reciprocal"):
    s = panel[method]
    return (s["n"] == count and s["mae_K"] <= 3 and 4*s["within_3K"] >= 3*count
            and s["mae_K"] < min(panel[k]["mae_K"] for k in ("copy", "linear")))


def pure_panel(panel):
    evidence, missing, rows, outer, familiar = {}, [], [], [], []
    for cas, case in panel.items():
        key = case["smiles"]
        page = Path("quarantine", f"C{cas}.html").read_text(encoding="utf-8")
        evidence[cas] = webbook(page, cas, key)
        _, t = evidence[cas]
        if t is None:
            missing.append(cas)
            continue
        row = {k: v - t for k, v in case["temperatures"].items()}
        (familiar if 8 <= trial.chain(key)[0] <= 18 else outer).append(row)
        rows.append(row)
    all_scores = scores(rows)
    return dict(observations_sha256=fingerprint(evidence), missing=missing, available=all_scores,
                outside=scores(outer), familiar=scores(familiar),
                full_pass=passed(all_scores, 20), outside_pass=passed(scores(outer), 8))


def mixtures(data, test):
    _, groups = trial.study()
    labels = {}
    for g in groups.values():
        if trial.kind(g) == "tm_K":
            component, = g["Component"]
            b = str(component["RegNum"]["nOrgNum"])
            if b in data["alcohols"]:
                assert b not in labels
                row, = g["NumValues"]
                labels[b] = trial.observed(row)
    assert labels.keys() == test["pure"].keys()
    pure = scores([{k: v-labels[b] for k, v in preds.items()} for b, preds in test["pure"].items()])
    rows, pairs = [], defaultdict(list)
    for design, result in zip(data["rows"], test["rows"], strict=True):
        index, j, a, b, x = design
        assert result[:2] == [index, j]
        obs = trial.observed(groups[index]["NumValues"][j])
        oracle = trial.liquidus(data["partners"][a], data["alcohols"][b], x, labels[b])
        errors = {k: t-obs for k, t in result[2].items()}
        errors["measured_T"] = oracle-obs
        rows.append(errors)
        pairs[a, b].append(errors)
    all_scores = scores(rows)
    per_pair = [scores(group) for group in pairs.values()]
    equal_weight = {k: mean(s[k]["mae_K"] for s in per_pair) for k in all_scores}
    return dict(pure=pure, pure_pass=passed(pure, 3), liquidus=all_scores, liquidus_pass=passed(all_scores, 297),
                pair_mean_mae_K=equal_weight, pairs=len(pairs),
                pairs_beating_linear=sum(s["reciprocal"]["mae_K"] < s["linear"]["mae_K"] for s in per_pair))


def exposed(anchors):
    cards, _ = library()
    training = []
    for key, card in cards.items():
        others = {k: v for k, v in cards.items() if k != key}
        values = transfer.predictions(key, trial.neighbors(key, anchors))
        values["HS"] = model.chain_card(key, others)["card"]["tm_K"]
        training.append({k: v-card.tm_K for k, v in values.items()})
    design = short_chain.mask()
    original = json.loads((HERE/"short-forecast.json").read_bytes())
    assert design["sha256"] == original["source_sha256"]
    groups = {g["nPureOrMixtureDataNumber"]: g for g in
              json.loads(short_chain.SOURCE.read_bytes())["PureOrMixtureData"]}
    panels = defaultdict(list)
    for row, old in zip(design["rows"], original["rows"], strict=True):
        kind, keys, x = row["kind"], row["keys"], row["x"]
        assert all(row[k] == old[k] for k in ("group", "row", "kind"))
        if kind == "fusion_J_mol":
            continue
        label = trial.observed(groups[row["group"]]["NumValues"][row["row"]])
        refs = [trial.neighbors(k, anchors, 12) for k in keys]
        values = [transfer.predictions(k, r) for k, r in zip(keys, refs)]
        if kind == "tm_K":
            results = values[0]
        else:
            heat_refs = [dict(smiles=k, card=design["c12"][k]) for k in ("C"*12 + trial.chain(s)[1] for s in keys)]
            fractions = [x] if kind == "last_K" else [0.5]

            def run(**kwargs):
                out = fragment_pair(keys, fractions, anchors=heat_refs, **kwargs)
                return out["liquidus_K"][0] if kind == "last_K" else out["eutectic_K"]

            results = {name: run(melting_K=[v[name] for v in values]) for name in values[0]}
            assert results["damped"] == run(references_K=refs)
        assert results["increment"] == old["predictions"]["one_anchor"]
        panels[kind].append({k: v-label for k, v in results.items()})
    return dict(development=scores(training), short={k: scores(v) for k, v in panels.items()})


def bradley(panel):
    """Read only the pinned legacy spreadsheet. Drop flagged entries before grouping by structure."""
    path = Path("quarantine/BradleyMeltingPointDataset.xlsx")
    assert digest(path) == transfer.BRADLEY
    with ZipFile(path) as z:
        strings = ["".join(s.itertext()) for s in ElementTree.fromstring(z.read("xl/sharedStrings.xml"))]
        rows = ElementTree.fromstring(z.read("xl/worksheets/sheet1.xml")).findall(".//{*}row")
    assert len(rows) == 28646

    def cells(row):
        out = {}
        for cell in row:
            value = cell.findtext("{*}v", "")
            out[cell.get("r")[:-len(row.get("r"))]] = strings[int(value)] if cell.get("t") == "s" else value
        return out

    header = cells(rows[0])
    assert [header[k] for k in "CDHI"] == ["smiles", "mpC", "donotuse", "donotusebecause"]
    aliases = {key: key for key in panel}
    for key in panel:
        n, group = trial.chain(key)
        if group == "(=O)O":
            aliases["O=C(O)" + "C"*(n-1)] = key
            aliases["C"*n + "(O)=O"] = key
        else:
            aliases["O" + "C"*n] = key
    observations = defaultdict(list)
    for row in rows[1:]:
        fields = cells(row)
        key = aliases.get(fields.get("C"))
        if key and not fields.get("H") and not fields.get("I"):
            observations[key].append(float(fields["D"]) + 273.15)
    assert observations.keys() == panel.keys()
    return {k: median(v) for k, v in observations.items()}, sum(map(len, observations.values()))


def paper_values(panel):
    tags = {"(=O)O": "FUZZWVXGSFPDMH WWZKQHOCKIZLMA GHVNFZFCNZKVNT POULHZVOKOAJMA TUNFSRHWOTWDNC "
                     "IPCSVZSSVZVIGE QIQXTHQIDYTFRH VKOBVWXKNCXXDE UKMSUNONTOPOIO QZZGJDVWLFXDLK",
            "O": "ZSIAUFGUXNUGDI KBPLFHHGFOOTCA MWKFXSUHUHTGQN LQZZUXJYWNFBMV HLZKNKRTKFSKGZ "
                 "BXWNKGSJHAJOGX GLDOVTGHNKAZLK BTFJIXJJCSYFAL NOPFSRXAKWQILS TYWMIZZBOVGFOV"}
    keys = {tag + "-UHFFFAOYSA-N": "C"*n+suffix for suffix, names in tags.items()
            for n, tag in zip(range(6, 25, 2), names.split(), strict=True)}
    assert set(keys.values()) == panel.keys()
    hashes, labels = {}, []
    for doi, count in transfer.PAPERS.items():
        path = Path("quarantine", doi.split("/")[-1] + ".json")
        hashes[doi] = digest(path)
        doc = json.loads(path.read_bytes())
        assert doc["Citation"]["sDOI"] == doi
        names = {v["RegNum"]["nOrgNum"]: keys.get(v["sStandardInChIKey"]) for v in doc["Compound"]}
        values = {}
        for g in doc["PureOrMixtureData"]:
            if len(g["Component"]) != 1:
                continue
            key = names[g["Component"][0]["RegNum"]["nOrgNum"]]
            if not key:
                continue
            if trial.kind(g) != "tm_K":
                continue
            assert {"Crystal", "Liquid", "Air at 1 atmosphere"} == {p["ePhase"] for p in g["PhaseID"]}
            row, = g["NumValues"]
            assert key not in values and not g.get("Variable")
            values[key] = trial.observed(row)
        assert len(values) == count
        labels.extend(values.items())
    return hashes, labels


def second_trial(frozen):
    panel = frozen["panel"]
    targets, count = bradley(panel)
    hashes, papers = paper_values(panel)

    def test(predictions, data, expected):
        errors = [{k: v - t for k, v in predictions[name].items()} for name, t in data]
        result = scores(errors)
        return dict(scores=result, passes=passed(result, expected, "damped"))

    outside = [(k, t) for k, t in targets.items() if trial.chain(k)[0] not in range(8, 19)]
    joint = frozen["joint"]
    return dict(forecast_sha256=TRANSFER_LOCK, paper_sha256=hashes, bradley_sha256=transfer.BRADLEY,
                bradley_rows=count, bradley=test(panel, targets.items(), 20),
                outside=test(panel, outside, 8), joint=test(joint, [(k, targets[k]) for k in joint], 3),
                papers=test(panel, papers, 16), different_molecules=len({key for key, _ in papers}))


def run():
    if not __debug__:
        raise ValueError("Keep identity and replay checks enabled")
    data = trial.mask()
    assert fingerprint(data) == MASK
    predictions = trial.forecast(data)
    assert fingerprint(predictions) == LOCK
    second = transfer.forecast()
    assert fingerprint(second) == TRANSFER_LOCK
    return model.report(mask_sha256=MASK, forecast_sha256=LOCK, study_sha256=trial.SOURCE,
                        transfer=second_trial(second),
                        webbook=pure_panel(predictions["webbook"]),
                        ketones={k: mixtures(data, v) for k, v in predictions["ketones"].items()},
                        exposed=exposed(data["anchors"]))


if __name__ == "__main__":
    if sys.argv[1:] == ["--save"]:
        save(Path("crystal-scores.json"), run())
    elif len(sys.argv) == 1:
        if run() != json.loads((HERE/"crystal-scores.json").read_bytes()):
            raise ValueError("Crystal replay mismatch")
        print("Matched temperature predictions, WebBook observations, mixture panels and controls.")
    else:
        raise SystemExit("expected no arguments (check) or --save (new file in working directory)")
