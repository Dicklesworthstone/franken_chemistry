"""Independent reading of the diagram summaries after the temperature study."""
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phase
import records
import study
from phase import check


def abstract(doc):
    # The published abstract reverses the order of components for some diagrams.
    names = {"heptanedioic acid": "P", "pentanedioic acid": "L", "hexanedioic acid": "A",
             "2,3-dimethylbutanedioic acid": "S", "2,2-dimethylbutanedioic acid": "D",
             "3-methylpenetandioic acid": "G"}
    rows = {}
    pat = r"([\w,-]+ acid) \(1\) \+ ([\w,-]+ acid) \(2\) \([^()]*TE = ([\d.]+) K, [^()]*x1E = ([\d.]+)\)"
    for first, second, t, x in re.findall(pat, doc["Citation"]["sAbstract"]):
        a, b = names[first], names[second]
        rows["".join(sorted((a, b)))] = (float(t), float(x) if a < b else 1-float(x))
    check(len(rows) == 6, "missing abstract data")
    return rows


def compositions(doc):
    ids = records.identify(doc)
    rows = {}
    for g in doc["PureOrMixtureData"]:
        if records.model.prop(g)[0] != "Eutectic composition: mole fraction":
            continue
        field, = g["Property"]
        pair = "".join(sorted(ids[k] for k in records.model.ids(g)))
        species = ids[field["Property-MethodID"]["RegNum"]["nOrgNum"]]
        check(species in pair and pair not in rows, "unresolved composition reference")
        point, = g["NumValues"]
        x = records.model.value(g, point)
        rows[pair] = (x if pair[0] == species else 1-x, field["PropPhaseID"]["ePropPhase"])
    return rows


def summarize(folder):
    papers = {k: records.read(folder, k) for k in records.PINS}
    target = records.TARGET
    doc = json.loads((folder/(target+".json")).read_bytes())
    source, structured = abstract(doc), compositions(doc)
    models, _ = study.for_paper(papers, target, records.transitions(folder))
    output = {}
    for pair, diagram in papers[target].diagrams.items():
        lo = max(x for x, _, k in diagram.points if k == pair[1])
        hi = min(x for x, _, k in diagram.points if k == pair[0])
        te, xe = source[pair]
        x, label = structured[pair]
        row = {"archive_phase": label, "archive_in_gap": lo < x < hi, "abstract_in_gap": lo < xe < hi}
        if not row["archive_in_gap"]:
            row.update(refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                       fix="Resolve composition order with the original table and phase analysis.")
        for arm in ("ideal", "path", "transfer"):
            t, fractions = phase.eutectic([models[arm][k] for k in pair])
            row[arm] = {"abstract_dT": t-te, "archive_dT": t-diagram.eutectic,
                        "abstract_dx": fractions[0]-xe, "archive_dx": fractions[0]-x, "switch": fractions[0]}
        output[pair] = row
    # An interior experiment maximizing the distance to the nearer of the two phase switches.
    winner = max(output, key=lambda k: abs(output[k]["path"]["switch"]-output[k]["transfer"]["switch"]))
    x = (output[winner]["path"]["switch"]+output[winner]["transfer"]["switch"])/2
    arms = {a: phase.predict([models[a][k] for k in winner], [x, 1-x]) for a in ("ideal", "path", "transfer")}
    return phase.report(exposed=True, comparisons=output, probe={"pair": winner, "x_first": x, "models": arms})


if __name__ == "__main__":
    result = summarize(Path(sys.argv[1]))
    with Path(sys.argv[2]).open("x") as f:
        json.dump(result, f, sort_keys=True, allow_nan=False)
        f.write("\n")
