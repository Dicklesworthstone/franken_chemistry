"""Replay the exposed DG design. A structural cross-check cannot authenticate a historical specimen."""

import argparse
import json
import sys
from dataclasses import dataclass
from itertools import combinations, product
from math import exp, isfinite, log, log1p
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import assay
import audit
import branches
import diagnose
import phase
import records
import study
from phase import check

SOURCES = (records.TARGET, "je200681k", "je400686f", "je500684w")
STRUCTURES = {
    "A": "OC(=O)CCCCC(=O)O",
    "L": "OC(=O)CCCC(=O)O",
    "P": "OC(=O)CCCCCC(=O)O",
    "O": "OC(=O)CCCCCCC(=O)O",
    "N": "OC(=O)CCCCCCCC(=O)O",
    "T": "OC(=O)CCCCCCCCC(=O)O",
    "D": "OC(=O)C(C)(C)CC(=O)O",
    "G": "OC(=O)CC(C)CC(=O)O",
    "H": "OC(=O)CC(C)CCCC(=O)O",
    "S": "OC(=O)C(C)C(C)C(=O)O",
    "B": "OC(=O)c1ccccc1",
}
FIX = "Recover component labels, lot assays, stereochemistry and the original thermal and phase records."
DX, LIMIT, DT = 0.001, 3.0, 0.20


def structures(docs):
    """Optional RDKit check from independently specified connectivity, including unspecified stereo."""
    from rdkit import Chem, rdBase
    from rdkit.Chem import rdMolDescriptors

    labels, checked, counts = {}, 0, {}
    for name in SOURCES:
        doc = docs[name]
        ids = records.identify(doc)
        counts[name] = len(ids)
        for c in doc["Compound"]:
            key = ids[c["RegNum"]["nOrgNum"]]
            mol = Chem.MolFromSmiles(STRUCTURES[key])
            check(mol is not None, "invalid connectivity", FIX)
            check(
                Chem.MolToInchiKey(mol) == c["sStandardInChIKey"]
                and Chem.MolToInchi(mol, logLevel=None) == c["sStandardInChI"]
                and rdMolDescriptors.CalcMolFormula(mol) == c["sFormulaMolec"],
                "structure discrepancy",
                FIX,
            )
            labels[key] = sum(
                label == "?" for _, label in Chem.FindMolChiralCenters(mol, includeUnassigned=True)
            )
            checked += 1
    return {
        "rdkit": rdBase.rdkitVersion,
        "assignments": checked,
        "counts": counts,
        "unspecified_centers": labels,
    }


def compare_sources(doc, paper):
    abstract, archive = diagnose.abstract(doc), diagnose.compositions(doc)
    check(abstract.keys() == archive.keys() == paper.diagrams.keys(), "diagram coverage", FIX)
    comparison = {}
    for pair, diagram in paper.diagrams.items():
        low = max(x for x, _, k in diagram.points if k == pair[1])
        high = min(x for x, _, k in diagram.points if k == pair[0])
        check(low < high, "interleaved or unresolved reported phases", FIX)
        te, xe = abstract[pair]
        x, label = archive[pair]
        check(label == "Crystal", "changed archive basis", FIX)
        comparison[pair] = {
            "archive_minus_abstract_K": diagram.eutectic - te,
            "archive_minus_abstract_x": x - xe,
            "archive_property_phase": label,
            "abstract_in_gap": low < xe < high,
            "archive_in_gap": low < x < high,
            "complement_in_gap": low < 1 - x < high,
            "complement_minus_abstract_x": 1 - x - xe,
        }
    return comparison


def component_fraction(w, other, d_assay=1.0, other_assay=1.0):
    """Two active components only. No assumption about any omitted impurity's thermodynamics."""
    check(
        other in ("G", "H")
        and phase.bounded(w, 0, 1)
        and all(phase.bounded(v, 1e-12, 1) for v in (d_assay, other_assay)),
        "invalid active mass ratio",
        FIX,
    )
    left, right = w * d_assay / records.molar_mass("D"), (1 - w) * other_assay / records.molar_mass(other)
    return left / (left + right)


def weighing(x):
    low = component_fraction(x, "G", 0.99, 1)
    high = component_fraction(x, "G", 1, 0.99)
    return {
        "if_H_instead": component_fraction(x, "H"),
        "hypothetical_active_D": [low, high],
        "inside_panel_band": x - DX <= low and high <= x + DX,
        "minimum_relative_assay": (x - DX) * (1 - x) / (x * (1 - x + DX)),
        "maximum_relative_assay": (x + DX) * (1 - x) / (x * (1 - x - DX)),
    }


@dataclass(frozen=True)
class Arm:
    name: str
    models: dict
    switch: float
    activities: object

    def point(self, x):
        """Closed form for the H/Tm path without solid transitions on DG only."""
        check(0 < x < 1, "expected interior xD", FIX)
        values = self.activities(x)
        temperatures = []
        for k, la in zip("DG", values, strict=True):
            phase_k = self.models[k]
            p = phase_k.pure
            check(
                not phase_k.steps
                and p.delta_cp_J_mol_K > 0
                and isfinite(la)
                and abs(p.delta_cp_J_mol_K * p.tm_K - p.fusion_J_mol) < 1e-7,
                "unsupported fusion path",
                FIX,
            )
            temperatures.append(p.tm_K * exp(phase.R * la / p.delta_cp_J_mol_K))
        t = max(temperatures)
        check(150 < t < 600, "temperature outside phase domain", FIX)
        return t, "".join(k for k, v in zip("DG", temperatures, strict=True) if abs(v - t) < 1e-8)

    def window(self, x):
        # Strictly convex joined and ideal mixing energies give increasing a_D and decreasing a_G.
        # Their maximum clearing temperature can have a minimum only at the switch or an endpoint.
        lo, hi = x - DX, x + DX
        samples = [self.point(lo), self.point(hi)]
        if lo <= self.switch <= hi:
            samples.append(self.point(self.switch))
        values, phases = zip(*samples, strict=True)
        return {"K": [min(values), max(values)], "last": sorted(set(phases))}


def ideal(x):
    return log(x), log1p(-x)


def design(models, target, doc):
    arms = []
    for name in ("path", "transfer"):
        model = models[name]
        _, (x, _) = phase.eutectic([model[k] for k in "DG"])
        arms.append(Arm(name, model, x, ideal))
    t, x = diagnose.abstract(doc)["DG"]
    z, _ = diagnose.compositions(doc)["DG"]
    for name, te, xe in (("abstract", t, x), ("archive", target.diagrams["DG"].eutectic, z)):
        _, activities = branches.kernel(models["transfer"], "DG", te, xe, "joined")
        arms.append(Arm(name, models["transfer"], xe, activities))
    return arms


def expanded(doc):
    ids = records.identify(doc)
    radii = {}
    for g in doc["PureOrMixtureData"]:
        if sorted(ids[o] for o in records.model.ids(g)) != list("DG"):
            continue
        field = records.model.prop(g)[0]
        if field not in (records.model.EUT, "Eutectic composition: mole fraction"):
            continue
        (info,) = g["Property"]
        (point,) = g["NumValues"]
        meta = info["CombinedUncertainty"]
        value = point["PropertyValue"][0]["CombinedUncertainty"]
        check(
            meta["sCombUncertEvaluator"] == "Data file compiler"
            and meta["nCombUncertLevOfConfid"] == 95
            and meta["nCombUncertAssessNum"] == value["nCombUncertAssessNum"]
            and info["PropPhaseID"]["ePropPhase"] == "Crystal"
            and field not in radii
            and value["nCombExpandUncertValue"] > 0,
            "unresolved compiler radius",
            FIX,
        )
        radii[field] = value["nCombExpandUncertValue"]
    return radii[records.model.EUT], radii["Eutectic composition: mole fraction"]


@dataclass(frozen=True)
class Envelope:
    name: str
    corners: tuple

    def window(self, x):
        low = min(c.switch for c in self.corners)
        high = max(c.switch for c in self.corners)
        if x + DX >= low - 1e-12 and x - DX <= high + 1e-12:
            return {"K": None, "last": ["unresolved"]}
        windows = [c.window(x) for c in self.corners]
        check(all(w["last"] == windows[0]["last"] for w in windows), "branch disagreement", FIX)
        return {
            "K": [min(w["K"][0] for w in windows), max(w["K"][1] for w in windows)],
            "last": windows[0]["last"],
        }


def envelope(model, temperatures, compositions):
    """Check convexity over the entire rectangle. See DIACID_IDENTITY.md for corner monotonicity."""
    t0, t1 = temperatures
    x0, x1 = compositions
    check(
        150 < t0 <= t1 < min(model[k].pure.tm_K for k in "DG") and 0 < x0 <= x1 < 1,
        "invalid anchor rectangle",
        FIX,
    )
    for k, z0, z1 in (("D", x0, x1), ("G", 1 - x1, 1 - x0)):
        # Upper bound of h = (log_sat(T_e) - log(z_e))/(1-z_e)^2 on the whole anchor box.
        numerator = model[k].log_sat(t1) - log(z0)
        upper = numerator / (1 - (z1 if numerator >= 0 else z0)) ** 2
        near = max(0.5, z0)
        check(1 / (near * (1 - near)) - 2 * upper > 1e-9, "convexity unresolved in uncertainty box", FIX)
    corners = []
    for t, x in product(temperatures, compositions):
        _, activities = branches.kernel(model, "DG", t, x, "joined")
        corners.append(Arm("corner", model, x, activities))
    return Envelope("conditioned", tuple(corners))


def gap(a, b):
    return max(b[0] - a[1], a[0] - b[1])


def evaluate(arms, x):
    windows = {m.name: m.window(x) for m in arms}
    check(
        len(windows) == len(arms)
        and set(windows)
        in ({"path", "transfer", "abstract", "archive"}, {"path", "transfer", "conditioned"}),
        "missing hypothesis",
        FIX,
    )
    if any(w["K"] is None for w in windows.values()):
        return {
            "xD": x,
            "arms": windows,
            "resolved": False,
            "thermal": False,
            "with_phase": False,
            "refusal": "FCHEM-RUNG-OUT-OF-DOMAIN",
            "fix": "Measure the switch and phase over this target band.",
        }
    comparisons = {}
    for a, b in combinations(windows, 2):
        if {a, b} == {"abstract", "archive"}:
            continue  # nuisance readings of one conditioned arm
        p, q = windows[a], windows[b]
        comparisons[a + "/" + b] = {
            "gap_K": gap(p["K"], q["K"]),
            "different_phase": set(p["last"]).isdisjoint(q["last"]),
        }
    worst = min(v["gap_K"] for v in comparisons.values())
    same = [v["gap_K"] for v in comparisons.values() if not v["different_phase"]]
    resolved = all(len(v["last"]) == 1 and v["last"][0] in ("D", "G") for v in windows.values())
    check(same or not resolved, "inconsistent phase partition", FIX)
    return {
        "xD": x,
        "arms": windows,
        "pairs": comparisons,
        "resolved": resolved,
        "min_gap_K": worst,
        "same_phase_gap_K": min(same) if resolved else None,
        "thermal": resolved and worst > 2 * (LIMIT + DT),
        "with_phase": resolved and min(same) > 2 * (LIMIT + DT),
    }


def grid(arms):
    rows = [evaluate(arms, j / 1000) for j in range(2, 999)]
    eligible = [r for r in rows if r["resolved"]]
    check(eligible, "all compositions touch phase switches", FIX)
    return {
        "probes": len(rows),
        "switch_ambiguous": len(rows) - len(eligible),
        "thermal": sum(r["thermal"] for r in rows),
        "with_phase": sum(r["with_phase"] for r in rows),
        "best_thermal": max(eligible, key=lambda r: r["min_gap_K"]),
        "best_with_phase": max(eligible, key=lambda r: r["same_phase_gap_K"]),
    }


def sensitive(models, target, doc):
    dt, dx = expanded(doc)
    t, x = diagnose.abstract(doc)["DG"]
    other = target.diagrams["DG"].eutectic
    z, _ = diagnose.compositions(doc)["DG"]
    box = envelope(
        models["transfer"], (min(t, other) - dt, max(t, other) + dt), (min(x, z) - dx, max(x, z) + dx)
    )
    return design(models, target, doc)[:2] + [box]


def recalibrate(papers, models, k, removed):
    """Preserve the path and exclude the target paper and its pairs exactly as in study.for_paper."""
    others = {n: p for n, p in papers.items() if n != records.TARGET}
    train = study.training(others, set(papers[records.TARGET].diagrams), k)
    check(set(removed) <= train.keys(), "unknown training partner", FIX)
    remaining = [(t, pts) for pair, (_, t, pts) in train.items() if pair not in removed]
    updated = phase.calibrate(models["path"][k], remaining)
    return {**models, "transfer": {**models["transfer"], k: updated}}


def controls(papers, models, training, target, doc):
    cases = {}
    for k in "DG":
        for pair in sorted(training[k]["train"]):
            try:
                fit = recalibrate(papers, models, k, {pair})
                response = sensitive(fit, target, doc)
                submitted = evaluate(response, assay.TARGETS["DG"])
                candidates = grid(response)
                cases[pair] = {
                    "thermal": candidates["thermal"],
                    "with_phase": candidates["with_phase"],
                    "original": submitted,
                    "transfer_switch": response[1].switch,
                }
            except audit.DomainError as exc:
                cases[pair] = exc.detail
    return cases


def phase_pair(intervals):
    """Select a second composition by phase separation only, holding the historical target fixed."""
    check(
        set(intervals) == {"path", "conditioned", "transfer"}
        and all(0 < lo <= hi < 1 for lo, hi in intervals.values()),
        "unresolved switch range",
        FIX,
    )

    def signature(x):
        phases, margins = {}, []
        for arm, (lo, hi) in intervals.items():
            margins.append(max(lo - x, x - hi) - DX)
            if margins[-1] <= 1e-12:
                return None
            phases[arm] = "G" if x < lo else "D"
        return phases, min(margins)

    primary = assay.TARGETS["DG"]
    reference = signature(primary)
    check(reference is not None, "original probe straddles a possible phase switch", FIX)
    second, fixed = reference
    eligible = []
    for j in range(2, 999):
        x = j / 1000
        candidate = signature(x)
        if not candidate or abs(x - primary) <= 2 * DX:
            continue
        first, margin = candidate
        patterns = {a: first[a] + second[a] for a in first}
        if len(set(patterns.values())) == 3:
            eligible.append((min(fixed, margin), margin, -x, patterns))
    check(eligible, "no common two-probe separation", FIX)
    worst, margin, minus_x, patterns = max(eligible, key=lambda v: v[:3])
    return {
        "eligible": len(eligible),
        "companion_xD": -minus_x,
        "original_xD": primary,
        "companion_first": patterns,
        "switch_intervals": intervals,
        "companion_clearance": margin,
        "original_clearance": fixed,
        "worst_clearance": worst,
    }


def paired(stress, omissions):
    """The transfer arm requires its only G donor. No substitute for a missing calibration."""
    check(
        set(omissions) == {"DL", "DO", "DN", "DT", "BG"}
        and omissions["BG"].get("cause") == "no other partner",
        "unexpected calibration provenance",
        FIX,
    )
    switches = [stress[1].switch]
    for k, row in omissions.items():
        if k != "BG":
            check("transfer_switch" in row, "unresolved removal of a D partner", FIX)
            switches.append(row["transfer_switch"])
    joined = [arm.switch for arm in stress[2].corners]
    return phase_pair(
        {
            "path": [stress[0].switch] * 2,
            "transfer": [min(switches), max(switches)],
            "conditioned": [min(joined), max(joined)],
        }
    )


def challenge(papers, target, doc, steps, proposal):
    """Try to break the fixed phase signatures without selecting a new companion."""
    others = {k: p for k, p in papers.items() if k != records.TARGET}
    donors = study.training(others, set(target.diagrams), "G")
    check(set(donors) == {"BG"}, "changed G partners", FIX)
    _, tm, points = donors["BG"]
    check(len(points) == 6, "unexpected G branch length", FIX)
    xs = [proposal["companion_xD"], proposal["original_xD"]]
    cases = []
    for local in (False, True):
        base, training = study.for_paper(papers, records.TARGET, steps, local=local)
        for drop, row in product([None, *sorted(training["D"]["train"])], range(len(points) + 1)):
            detail = {"pure": "local" if local else "external", "drop_D": drop, "drop_BG_row": row or None}
            cases.append(detail)
            try:
                fit = recalibrate(papers, base, "D", {drop}) if drop else base
                use = [pt for i, pt in enumerate(points, 1) if i != row]
                g = phase.calibrate(base["path"]["G"], [(tm, use)])
                model = {**fit, "transfer": {**fit["transfer"], "G": g}}
                arms = sensitive(model, target, doc)
                results = [evaluate(arms, x) for x in xs]
                if not all(r["resolved"] for r in results):
                    detail.update(
                        refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                        cause="possible switch in a probe",
                        fix="Resolve the last solid throughout the liquid composition interval.",
                    )
                    continue
                patterns = {
                    arm.name: "".join(r["arms"][arm.name]["last"][0] for r in results) for arm in arms
                }
                detail.update(
                    patterns=patterns,
                    retained=patterns == proposal["companion_first"],
                    primary_same_phase_gap_K=results[1]["same_phase_gap_K"],
                    primary_separates=results[1]["with_phase"],
                    switches=[arms[0].switch, arms[1].switch],
                )
            except audit.DomainError as exc:
                detail.update(exc.detail)
    return cases


def run(work, with_structures=False):
    q = work / "quarantine"
    papers = {k: records.read(q, k) for k in records.PINS}
    docs = {k: branches.pinned_json(q / (k + ".json"), records.PINS[k]) for k in SOURCES}
    doc = docs[records.TARGET]
    target = papers[records.TARGET]
    check(
        "3-Methylheptanedioic Acid" in doc["Citation"]["sTitle"]
        and "G" in target.pure
        and "H" not in target.pure,
        "target name discrepancy changed",
        FIX,
    )
    check(
        all(
            c["Sample"][0]["purity"][0]["nPurityMass"] == 99
            and c["Sample"][0]["purity"][0]["eAnalMeth"] == ["Stated by supplier"]
            for c in doc["Compound"]
        ),
        "source assay metadata changed",
        FIX,
    )
    steps = records.transitions(q)
    models, training = study.for_paper(papers, records.TARGET, steps)
    arms = design(models, target, doc)
    old = assay.forecasts(work)["DG"]
    x = assay.TARGETS["DG"]
    for m in arms[:3]:
        t, last = m.point(x)
        entry = old["conditioned_abstract" if m.name == "abstract" else m.name]
        check(abs(t - 273.15 - entry["C"]) < 1e-8 and last == entry["last"], "registered arm drift", FIX)
    nominal = grid(arms)
    stress = sensitive(models, target, doc)
    checked = structures(docs) if with_structures else None
    omissions = controls(papers, models, training, target, doc)
    proposal = paired(stress, omissions)
    return phase.report(
        exposed=True,
        independent_custody=False,
        specimen_verified=False,
        assignments=checked,
        target="DG",
        source_conflict=True,
        rows={k: len(d.points) for k, d in target.diagrams.items()},
        missing_in_original=sum(len(d.points) for k, d in target.diagrams.items() if "G" in k),
        pure_G_H_gap_K=abs(papers["je200681k"].pure["G"].tm_K - papers["je400686f"].pure["H"].tm_K),
        comparisons=compare_sources(doc, target),
        weighing=weighing(x),
        training={k: training[k]["train"] for k in "DG"},
        original=evaluate(arms, x),
        nominal=nominal,
        stress={
            "original": evaluate(stress, x),
            "nominal_winner": evaluate(stress, nominal["best_thermal"]["xD"]),
            "grid": grid(stress),
        },
        omissions=omissions,
        conditional_pair=proposal,
        challenge=challenge(papers, target, doc, steps, proposal),
        fix=FIX,
    )


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("work", type=Path)
    cli.add_argument(
        "--structures", action="store_true", help="cross-check all four paper assignments with RDKit"
    )
    args = cli.parse_args()
    try:
        print(json.dumps(run(args.work, args.structures), allow_nan=False, indent=2, sort_keys=True))
    except audit.DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
        return 2
    except (OSError, ValueError, ArithmeticError, LookupError, ImportError):
        print(
            json.dumps(
                phase.report(
                    refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                    cause="incomplete DG replay",
                    fix="Check the pinned sources, forecast locks and requested RDKit installation.",
                )
            ),
            file=sys.stderr,
        )
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
