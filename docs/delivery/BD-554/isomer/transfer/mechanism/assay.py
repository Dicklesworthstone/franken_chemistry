"""Score a future decoded panel, retaining missing, unresolved and contrary results."""

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import audit
import diagnose
import phase
import records
import study
from phase import bounded, check

import branches

PANEL = "diacid-phase-v1"
# Fraction of the first named component, in moles. None denotes an invariant search.
TARGETS = {
    "DG": 0.229146706,
    "DG40": 0.4,
    "DP": 0.4,
    "AB": 0.3,
    "AL": 0.3,
    "AN": 0.3,
    "LNT": None,
    "ANT": None,
    "ALN": None,
    "ALNT": None,
    "ALT": None,
}
SLOTS = {f"{case}-{i}": case for case in TARGETS for i in range(1, 4)}


def blank():
    return {"protocol": PANEL, "runs": dict.fromkeys(SLOTS)}


def forecasts(work):
    q = work / "quarantine"
    first, second = audit.locks(q, work / "lock")
    papers = {k: records.read(q, k) for k in records.PINS}
    steps = records.transitions(q)
    check(abs(diagnose.summarize(q)["probe"]["x_first"] - TARGETS["DG"]) < 1e-7, "probe drift")
    audit.verify(q / "binary.html", "885ed7260d923b8682b78d502573bccd5fe92148381037914b2d6434127753f5")
    # Only the AN binary is needed from the 2015 transcription.
    old = branches.pinned_json(q / "ant.json", "fdccfdc6d90a41cc47683420fbec339611d9f7b3bbc225b97ba6244195cc2620")[
        "AN"
    ]
    source = {"2015": audit.reference("AN", old[0], old[1:]), "2020": audit.binary(q)["AN"]}
    table = {}
    for case, x in TARGETS.items():
        arms = table[case] = {}
        if x is None:
            arms["path"] = second[case]["path"]
            if case == "LNT":
                arms["transfer"] = first[case]["transfer"]
            continue
        pair = case[:2]
        (name,) = [n for n, p in papers.items() if pair in p.diagrams]
        models, _ = study.for_paper(papers, name, steps)
        for arm in ("path", "transfer"):
            t, idx = phase.liquidus([models[arm][k] for k in pair], [x, 1 - x])
            arms[arm] = {"C": t - 273.15, "last": "".join(pair[i] for i in idx)}
        doc = branches.pinned_json(q / (name + ".json"), records.PINS[name])
        anchors = {"abstract": branches.abstracts(doc, papers[name].diagrams)[pair]}
        if case == "AN":
            anchors.update({s: (v["C"] + 273.15, v["x"][0]) for s, v in source.items()})
        for s, (te, xe) in anchors.items():
            pred, _ = branches.kernel(models["transfer"], pair, te, xe, "joined")
            t, last = pred(x)
            arms["conditioned_" + s] = {"C": t - 273.15, "last": last}
    return table


def compare(case, row, arms):
    binary = TARGETS[case] is not None
    species = case[:2] if binary else case
    endpoint = "clear_K" if binary else "invariant_K"
    fields = {endpoint, "onset_K", "u_K", "x", "u_x", "solids", "assay", "heat_J_g", "u_heat_J_g"}
    check(
        isinstance(row, dict) and row.keys() == fields,
        "wrong endpoint or fields",
        "Separate first onset, final disappearance and identified invariant temperature.",
    )
    t, x, ux, u = row[endpoint], row["x"], row["u_x"], row["u_K"]
    check(
        bounded(t, 150, 600) and bounded(u, 1e-9, 30) and bounded(row["onset_K"], 150, t + u),
        "invalid thermal observations",
    )
    check(
        isinstance(x, list)
        and len(x) == len(species)
        and all(bounded(z, 0, 1) for z in x)
        and abs(sum(x) - 1) < 1e-8
        and bounded(ux, 1e-9, 0.1)
        and min(x) > ux,
        "invalid mole fractions",
    )
    if binary:
        check(
            abs(x[0] - TARGETS[case]) + ux <= 0.001 + 1e-12,
            "off-target liquid composition",
            "Retain the result and repeat at the registered liquid composition with tighter uncertainty.",
        )
    method, solid = row["assay"], row["solids"]
    check(
        method in ("diffraction", "microscopy", "unresolved")
        and solid in ("unresolved", "other", "mixed", species, *species),
        "unrecognized phase evidence",
    )
    known = method != "unresolved" and solid != "unresolved"
    h, uh = row["heat_J_g"], row["u_heat_J_g"]
    check((h is None and uh is None) or (bounded(h, 0, 1000) and bounded(uh, 1e-9, 1000)), "incomplete heat result")
    out = {}
    for name, arm in arms.items():
        dt = arm["C"] + 273.15 - t
        match = solid == arm.get("last", species) if known else None
        result = {
            "temperature_error_K": dt,
            "within_3K": abs(dt) <= 3,
            "within_3K_including_uncertainty": abs(dt) + u <= 3,
            "phase_match": match,
        }
        if not binary:
            dx = max(abs(a - b) for a, b in zip(arm["x"], x, strict=True))
            result.update(max_dx=dx, within_005=dx <= 0.05, within_005_including_uncertainty=dx + ux <= 0.05)
            if "ideal_fusion_J_g" in arm and h is not None:
                dh = arm["ideal_fusion_J_g"] - h
                result.update(heat_error_J_g=dh, within_heat_uncertainty=abs(dh) <= uh)
        out[name] = result
    return {"status": "observed" if known else "unresolved_phase", "comparisons": out}


def score(panel, table):
    check(
        isinstance(panel, dict)
        and panel.keys() == {"protocol", "runs"}
        and panel["protocol"] == PANEL
        and isinstance(panel["runs"], dict)
        and panel["runs"].keys() == SLOTS.keys(),
        "incomplete or unknown panel",
        "Keep every registered sample ID. Use null for missing observations.",
    )
    rows = panel["runs"]
    result = {}
    for slot, case in SLOTS.items():
        if rows[slot] is None:
            result[slot] = {"status": "missing"}
            continue
        try:
            result[slot] = compare(case, rows[slot], table[case])
        except audit.DomainError as e:
            result[slot] = {"status": "unscored", **e.detail}
    contrasts = {}
    for a, b in (("DG40", "DP"), ("AB", "AL"), ("ALNT", "LNT")):
        for i in range(1, 4):
            p, q = f"{a}-{i}", f"{b}-{i}"
            if not all(
                result[k]["status"] == "observed" and result[k]["comparisons"]["path"]["phase_match"] for k in (p, q)
            ):
                continue
            l, r = rows[p], rows[q]
            if a == "ALNT":
                contrasts[f"{p}/{q}"] = {
                    "reversed_including_uncertainty": l["invariant_K"] + l["u_K"] < r["invariant_K"] - r["u_K"]
                    and l["x"][-1] - l["u_x"] > r["x"][-1] + r["u_x"]
                }
            else:
                dt = l["clear_K"] - r["clear_K"]
                contrasts[f"{p}/{q}"] = {
                    "delta_K": dt,
                    "temperature_radius_K": l["u_K"] + r["u_K"],
                    "delta_x": l["x"][0] - r["x"][0],
                    "x_radius": l["u_x"] + r["u_x"],
                }
    return phase.report(planned=len(SLOTS), runs=result, contrasts=contrasts, custody_checked=False)


def unique(items):
    d = dict(items)
    check(len(d) == len(items), "repeated field or sample ID")
    return d


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("work", type=Path, nargs="?")
    mode = cli.add_mutually_exclusive_group(required=True)
    mode.add_argument("--blank", action="store_true")
    mode.add_argument("--forecasts", action="store_true")
    mode.add_argument("--score", type=Path)
    args = cli.parse_args()
    if args.blank:
        print(json.dumps(blank(), indent=2))
        return
    if not args.work:
        cli.error("supply the replay work directory")
    try:
        table = forecasts(args.work)
        if args.score is None:
            data = phase.report(target_x=TARGETS, models=table, custody_checked=False)
        else:
            data = score(json.loads(args.score.read_bytes(), object_pairs_hook=unique), table)
    except audit.DomainError as e:
        data = e.detail
    except (ValueError, KeyError, IndexError, OSError) as e:
        data = phase.report(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=str(e), fix="Check the panel JSON and the locked input files."
        )
    print(json.dumps(data, sort_keys=True, allow_nan=False, indent=2))
    if "refusal" in data or any(r["status"] != "observed" for r in data.get("runs", {}).values()):
        sys.exit(2)


if __name__ == "__main__":
    main()
