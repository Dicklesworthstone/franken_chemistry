"""Replay the locked temperature study. Source bytes and individual observations stay in quarantine."""
from collections import defaultdict
from hashlib import sha256
from hmac import compare_digest
from html import unescape
from io import BytesIO, StringIO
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
from cold_start import library, model, save
import short_chain
from short_score import LOCK as SHORT_LOCK
from thermal import fragment_pair

MASK = "ab7cff837461204993463667699184f5543467d0d0b54951678c91b15c7a6609"
LOCK = "479fd3776c867f30a2566eae279fa70b7c62a917b6c2ab360f82675fee062d5a"
TRANSFER_LOCK = "536ca519a9b5a27b64ebfc618d87d7abaf1194f50d442d389c90f88c7c0a1b03"


def pinned(path, expected):
    """The parser must consume the same bytes that were checked."""
    raw = path.read_bytes()
    if not compare_digest(sha256(raw).hexdigest(), expected):
        raise ValueError(f"Source changed: {path}")
    return raw


def document(raw):
    return model.mw["document"](StringIO(raw.decode("utf-8")))


def fingerprint(obj):
    return sha256((json.dumps(obj, allow_nan=False, sort_keys=True, indent=1) + "\n").encode()).hexdigest()


def webbook(page, cas, key, *, individual_only=False):
    """Check exact chain connectivity and CAS. Only Tfus in K, never a triple point."""
    n, suffix = trial.chain(key, exploratory=True)
    path = "-".join(map(str, range(1, n + 1)))
    if not suffix:
        # The two ends of a linear alkane get the lowest InChI indices.
        path = "-".join(map(str, [*range(1, n+1, 2), *range(n-n%2, 0, -2)]))
        identity = f"C{n}H{2*n+2}/c{path}"
    elif suffix == "O":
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
    if individual_only:
        assert individual and not averages
        return individual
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
    summary = dict(observations_sha256=fingerprint(evidence), missing=missing, available=all_scores,
                   outside=scores(outer), familiar=scores(familiar),
                   full_pass=passed(all_scores, 20), outside_pass=passed(scores(outer), 8))
    return summary, {panel[cas]["smiles"]: t for cas, (_, t) in evidence.items() if t is not None}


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


def activity_inputs(groups=None):
    """Read the requested original UNIFAC subgroups and both directions of every interaction."""
    path = Path("quarantine/unifac.html")
    page = pinned(path, "3c876c0e64f614adee34e3bfac72abbb86bf2151dd404ef9d70d99958cc3e9ad").decode("utf-8")
    if groups is None:
        groups = {"CH3": "[1]CH2", "CH2": "[1]CH2", "OH": "[5]OH", "CH3CO": "[9]CH2CO"}
    main = {k: re.fullmatch(r"\[([0-9]+)\].+", v)[1] for k, v in groups.items()}
    subgroups = {}
    interactions = {k: {} for k in sorted(set(main.values()))}
    for row in re.findall(r"<tr\b[^>]*>(.*?)</tr>", page, re.S):
        cells = [c.strip() for c in re.findall(r"<td\b[^>]*>(.*?)</td>", row, re.S)]
        if len(cells) == 5 and cells[1] in groups:
            _, name, group, r, q = cells
            assert groups[name] == group and name not in subgroups
            subgroups[name] = [main[name], float(r), float(q)]
        if len(cells) == 4 and all(k in interactions for k in cells[:2]):
            a, b, ab, ba = cells
            assert a != b and a not in interactions[b]
            interactions[a][b], interactions[b][a] = float(ab), float(ba)
    assert subgroups.keys() == groups.keys()
    assert all(v.keys() == interactions.keys() - {k} for k, v in interactions.items())
    return dict(subgroups=subgroups, interaction_K=interactions)


def diagnostic(data, original):
    """Post-reveal comparison. Change only activity and alcohol temperature."""
    parameters = activity_inputs()
    _, groups = trial.study()
    labels = {}
    for index in (17, 19, 21):
        g = groups[index]
        component, = g["Component"]
        assert trial.kind(g) == "tm_K"
        row, = g["NumValues"]
        labels[str(component["RegNum"]["nOrgNum"])] = trial.observed(row)
    temps = {}
    for b, card in data["alcohols"].items():
        key = card["smiles"]
        refs = trial.neighbors(key, data["anchors"], trial.chain(key)[0]+2)
        predicted = transfer.predictions(key, refs)
        assert all(predicted[k] == v for k, v in original["pure"][b].items())
        temps[b] = {k: predicted[k] for k in ("fixed", "reciprocal", "damped", "increment")}
    pure = scores([{k: v-labels[b] for k, v in estimates.items()} for b, estimates in temps.items()])
    panels = defaultdict(list)
    pairs = defaultdict(list)
    for index, row, a, b, x in data["rows"]:
        observed = trial.observed(groups[index]["NumValues"][row])
        partner, alcohol = data["partners"][a], data["alcohols"][b]
        # InChI keys and order checked in trial.study. CH3CO already contains two carbons.
        n = (7, 9, 11, 12, 13)[int(a)-1]
        assert abs(partner["g_mol"] - (12.011*n + 1.008*2*n + 15.999)) < 0.001
        counts = [{"CH3": 1, "CH2": n-3, "CH3CO": 1},
                  {"CH3": 1, "CH2": trial.chain(alcohol["smiles"])[0]-1, "OH": 1}]
        heats = [partner["fusion_J_mol"], alcohol["fusion_J_mol"]]
        errors = {"ideal_K": {}, "unifac_K": {}}
        for k, t in dict(temps[b], measured_T=labels[b]).items():
            result = model.forecast([x, 1-x], [partner["tm_K"], t], heats, [150., 500.],
                                    activity=dict(parameters, counts=counts))
            assert abs(result["ideal_K"] - trial.liquidus(partner, alcohol, x, t)) < 1e-8
            for tag in errors:
                errors[tag][k] = result[tag]-observed
        for tag, values in errors.items():
            panels[tag].append(values)
        pairs[a, b].append(errors["unifac_K"])
    by_pair = [scores(v) for v in pairs.values()]
    return dict(parameter_sha256=fingerprint(parameters), pure=pure,
                liquidus={k: scores(v) for k, v in panels.items()},
                ideal_below_measured=sum(row["measured_T"] < 0 for row in panels["ideal_K"]),
                unifac_pair_mean_mae_K={k: mean(s[k]["mae_K"] for s in by_pair) for k in by_pair[0]})


def short_mixture(keys, refs, c12, values, x, kind):
    names = ["C"*12 + trial.chain(k)[1] for k in keys]
    heat_refs = [dict(smiles=k, card=c12[k]) for k in names]

    def run(**kwargs):
        out = fragment_pair(keys, [x] if kind == "last_K" else [.5], anchors=heat_refs, **kwargs)
        return out["liquidus_K"][0] if kind == "last_K" else out["eutectic_K"]

    results = {name: run(melting_K=[v[name] for v in values]) for name in values[0]}
    assert results["damped"] == run(references_K=refs)
    return results


def exposed(anchors):
    cards, _ = library()
    training = []
    for key, card in cards.items():
        others = {k: v for k, v in cards.items() if k != key}
        values = transfer.predictions(key, trial.neighbors(key, anchors))
        values["HS"] = model.chain_card(key, others)["card"]["tm_K"]
        training.append({k: v-card.tm_K for k, v in values.items()})
    design = short_chain.mask()
    original = document(pinned(HERE/"short-forecast.json", SHORT_LOCK))
    assert design["sha256"] == original["source_sha256"]
    groups = {g["nPureOrMixtureDataNumber"]: g for g in
              document(pinned(short_chain.SOURCE, design["sha256"]))["PureOrMixtureData"]}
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
            results = short_mixture(keys, refs, design["c12"], values, x, kind)
        assert results["increment"] == old["predictions"]["one_anchor"]
        panels[kind].append({k: v-label for k, v in results.items()})
    return dict(development=scores(training), short={k: scores(v) for k, v in panels.items()})


def bradley_records(panel):
    """Keep provenance and specimen ambiguity available before any historical aggregation."""
    path = Path("quarantine/BradleyMeltingPointDataset.xlsx")
    with ZipFile(BytesIO(pinned(path, transfer.BRADLEY))) as z:
        strings = ["".join(s.itertext()) for s in ElementTree.fromstring(z.read("xl/sharedStrings.xml"))]
        rows = ElementTree.fromstring(z.read("xl/worksheets/sheet1.xml")).findall(".//{*}row")
    assert len(rows) == 28646

    def cells(row):
        out = {}
        for cell in row:
            value = cell.findtext("{*}v", "")
            column = cell.get("r").rstrip("0123456789")
            out[column] = strings[int(value)] if cell.get("t") == "s" else value
        return out

    header = cells(rows[0])
    assert [header[k] for k in "ACDFGHI"] == ["key", "smiles", "mpC", "link", "source",
                                             "donotuse", "donotusebecause"]
    aliases = {key: key for key in panel}
    for key in panel:
        n, group = trial.chain(key, exploratory=True)
        if group == "(=O)O":
            aliases["O=C(O)" + "C"*(n-1)] = key
            aliases["C"*n + "(O)=O"] = key
        elif group == "O":
            aliases["O" + "C"*n] = key
    observations = defaultdict(list)
    for row in rows[1:]:
        fields = cells(row)
        key = aliases.get(fields.get("C"))
        if key and not fields.get("H") and not fields.get("I"):
            observations[key].append(dict(record=int(fields["A"]), source=fields.get("G"),
                                          link=fields.get("F"), value_K=float(fields["D"]) + 273.15))
    assert observations.keys() == set(panel)
    return dict(observations)


def bradley(panel):
    """Legacy scoring convention only. Identical structures need not be identical specimens."""
    observations = bradley_records(panel)
    return ({k: median(row["value_K"] for row in v) for k, v in observations.items()},
            sum(map(len, observations.values())))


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
        raw = path.read_bytes()
        hashes[doi] = sha256(raw).hexdigest()
        doc = document(raw)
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


def second_trial(frozen, webbook_targets):
    panel = frozen["panel"]
    targets, count = bradley(panel)
    hashes, papers = paper_values(panel)

    def test(predictions, data, expected):
        errors = [{k: v - t for k, v in predictions[name].items()} for name, t in data]
        result = scores(errors)
        return dict(scores=result, passes=passed(result, expected, "damped"))

    outside = [(k, t) for k, t in targets.items() if trial.chain(k)[0] not in range(8, 19)]
    joint = frozen["joint"]
    discrepancies = {k: abs(t-targets[k]) for k, t in webbook_targets.items()}
    misses = sorted(k for k, t in targets.items() if abs(panel[k]["damped"]-t) > 3)
    return dict(forecast_sha256=TRANSFER_LOCK, paper_sha256=hashes, bradley_sha256=transfer.BRADLEY,
                bradley_rows=count, bradley=test(panel, targets.items(), 20),
                bradley_misses=misses, shared_structures=len(discrepancies),
                source_gaps_above_3K={k: d for k, d in discrepancies.items() if d > 3},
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
    webbook_summary, targets = pure_panel(predictions["webbook"])
    return model.report(mask_sha256=MASK, forecast_sha256=LOCK, study_sha256=trial.SOURCE,
                        transfer=second_trial(second, targets),
                        posthoc=diagnostic(data, predictions["ketones"]["next"]),
                        webbook=webbook_summary,
                        ketones={k: mixtures(data, v) for k, v in predictions["ketones"].items()},
                        exposed=exposed(data["anchors"]))


if __name__ == "__main__":
    if sys.argv[1:] == ["--save"]:
        save(Path("crystal-scores.json"), run())
    elif len(sys.argv) == 1:
        if run() != document((HERE/"crystal-scores.json").read_bytes()):
            raise ValueError("Crystal replay mismatch")
        print("Matched temperature predictions, WebBook observations, mixture panels and controls.")
    else:
        raise SystemExit("expected no arguments (check) or --save (new file in working directory)")
