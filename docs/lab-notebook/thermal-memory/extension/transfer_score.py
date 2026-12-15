"""Verify both prediction locks and re-score untouched source records in local quarantine."""
from collections import defaultdict
from hashlib import sha256
import json
from math import log
from pathlib import Path
import re
from statistics import mean, median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import mixture_trial as mix
import series_trial as series
from crystal_score import TRANSFER_LOCK, bradley, document, fingerprint, metrics, passed, pinned, scores, transfer, webbook
from crystal_trial import CAS as EVEN_CAS, kind, model, observed, save
from liquidus import Groups
from thermal import crystal_curve

SERIES_LOCK = "3b6cfcfe5c3328adbb7fd67406212766b007352213fdcb122a4fa5820ff79635"
MIX_LOCK = "dbf660171de9460e1055e7f79905a573be21db509ed80f41d3c3609e18f6f923"
RAW = Path("quarantine/cust-j.fluid.2017.03.012.json")


def project(doc):
    """Reconstruct the custodian's allowed fields. Never read a mixture property value here."""
    assert doc["Citation"]["sDOI"] == mix.DOI
    compounds = {}
    for c in doc["Compound"]:
        i = c["RegNum"]["nOrgNum"]
        assert i not in compounds
        compounds[i] = dict(id=i, name=c["sCommonName"][0], inchikey=c["sStandardInChIKey"],
                            carbons=int(re.match(r"C([0-9]+)H", c["sFormulaMolec"])[1]))
    groups = doc["PureOrMixtureData"]
    assert [g["nPureOrMixtureDataNumber"] for g in groups] == list(range(1, 24))
    rows, excluded = [], []
    for g in groups:
        index = g["nPureOrMixtureDataNumber"]
        ids = sorted(c["RegNum"]["nOrgNum"] for c in g["Component"])
        if len(ids) == 1:
            if "Liquid" not in [p["ePhase"] for p in g["PhaseID"]]:
                excluded.append(index)
                continue
            prop = kind(g)
            card = compounds[ids[0]]
            assert prop in ("tm_K", "fusion_J_mol") and prop not in card
            point, = g["NumValues"]
            card[prop] = observed(point) * (1000 if prop == "fusion_J_mol" else 1)
            continue
        assert len(ids) == 2 and kind(g) == "last_K"
        constraint, = g["Constraint"]
        assert constraint["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
        assert constraint["nConstraintValue"] == 100
        var, = g["Variable"]
        spec = var["VariableID"]
        assert var["VarPhaseID"]["eVarPhase"] == "Liquid"
        assert spec["VariableType"]["eComponentComposition"] == "Mole fraction"
        assert spec["RegNum"]["nOrgNum"] == ids[0]
        for j, pt in enumerate(g["NumValues"]):
            value, = pt["VariableValue"]
            assert value["nVarNumber"] == var["nVarNumber"]
            x = value["nVarValue"]
            assert 0 < x < 1
            rows.append(dict(group=index, row=j, ids=ids, x=x))
    assert excluded == [4, 6, 10, 12]
    assert len({(*r["ids"], r["x"]) for r in rows}) == len(rows) == 58
    return dict(doi=mix.DOI, sha256=mix.SOURCE, compounds=list(compounds.values()), rows=rows)


def paired(rows):
    by_pair = defaultdict(list)
    for pair, errors in rows:
        by_pair[pair].append(errors)
    result = {}
    for method in ("measured", "copy", "linear", "fixed", "damped"):
        result[method] = {}
        for liquid in ("ideal_K", "unifac_K"):
            losses = [mean(abs(err[method][liquid]) for err in group) for group in by_pair.values()]
            errors = [e[method][liquid] for _, e in rows]
            result[method][liquid] = dict(metrics(errors), pair_mae_K=mean(losses))
    return result


def check_roots(activity, fractions, temps, heats, steps, out, t, errors):
    def drive(temp, mode, include_steps):
        # Check the piecewise equation without the equivalent-slope transformation.
        gamma = [0., 0.] if mode == "ideal_K" else activity.log_gamma(fractions, temp)
        drives = []
        for f, g, tm, h, step in zip(fractions, gamma, temps, heats, steps, strict=True):
            energy = h*(1/temp-1/tm)
            if include_steps and step and temp < step["transition_K"]:
                energy += step["transition_J_mol"]*(1/temp-1/step["transition_K"])
            drives.append(log(f)+g+energy/8.31446261815324)
        return max(drives)

    for mode in ("ideal_K", "unifac_K"):
        y, = out[mode]
        assert y-t >= errors["measured"][mode]
        for root, enabled in ((t+errors["measured"][mode], False), (y, True)):
            assert abs(drive(root, mode, enabled)) < 1e-8
            # Sample the rest of the solver bracket. This cannot exclude a narrow recrossing.
            assert all(drive(root+(500-root)*k/256, mode, enabled) < 0 for k in range(1, 257))


def solid_transitions(cards, groups):
    """Project just the assigned pure solid transitions, excluding all mixture observations."""
    alternate = {}
    for i, indices in [(2, (4, 6)), (4, (10, 12))]:
        measurements = []
        for index, prop in zip(indices, ("Triple point temperature, K",
                                         "Molar enthalpy of transition or fusion, kJ/mol")):
            g = groups[index-1]
            c, = g["Component"]
            assert c["RegNum"]["nOrgNum"] == i
            assert {p["ePhase"] for p in g["PhaseID"]} == {"Crystal 1", "Crystal 2", "Air at 1 atmosphere"}
            p, = g["Property"]
            assert p["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"] == prop
            assert p["PropPhaseID"]["ePropPhase"] == "Crystal 2"
            point, = g["NumValues"]
            measurements.append(observed(point))
        tt, ht = measurements[0], 1000 * measurements[1]
        tm, hf = cards[i]["tm_K"], cards[i]["fusion_J_mol"]
        assert 0 < tt < tm and ht > 0
        assert hf > 0
        alternate[i] = dict(transition_K=tt, transition_J_mol=ht)
    return alternate


def transition_check(design, groups, parameters, rows):
    """Exposed diagnostic only. Compare the two competing solid branches at fixed composition."""
    cards = {c["id"]: c for c in design["compounds"]}
    alternate = solid_transitions(cards, groups)
    changed = defaultdict(list)
    structures = {**mix.CHAINS, 3: "c1ccccc1-c2ccccc2"}
    for point, (ids, errors) in zip(design["rows"], rows, strict=True):
        assert tuple(point["ids"]) == ids
        x = point["x"]
        t = observed(groups[point["group"]-1]["NumValues"][point["row"]])
        original = errors["measured"]["unifac_K"]
        temps = [cards[i]["tm_K"] for i in ids]
        heats = [cards[i]["fusion_J_mol"] for i in ids]
        steps = [alternate.get(i) for i in ids]
        out = crystal_curve([structures[i] for i in ids], [dict(tm_K=v) for v in temps], heats,
                            [x], parameters, exploratory=True, solid_transitions=steps if any(steps) else None)
        activity = Groups(counts=[mix.counts(i) for i in ids], **parameters)
        fractions = [x, 1-x]

        check_roots(activity, fractions, temps, heats, steps, out, t, errors)
        other = out["unifac_K"][0]-t
        if alternate.keys().isdisjoint(ids):
            assert other == original
        changed[ids].append((other, other-original > 1e-8))
    return {f"{a}-{b}": dict(metrics([v for v, _ in samples]), shifted=sum(s for _, s in samples))
            for (a, b), samples in sorted(changed.items())}


def mixture_scores(frozen, design, groups):
    assert fingerprint(frozen) == MIX_LOCK and fingerprint(design) == frozen["design_sha256"]
    rows = []
    for point, row in zip(design["rows"], frozen["rows"], strict=True):
        g, j = row["group"], row["row"]
        assert (g, j) == (point["group"], point["row"])
        t = observed(groups[g-1]["NumValues"][j])
        errors = {k: {method: v-t for method, v in ts.items()} for k, ts in row["predictions"].items()}
        rows.append((tuple(point["ids"]), errors))
    result = paired(rows)
    ideal, activity = (result["measured"][k] for k in ("ideal_K", "unifac_K"))
    reduction = 1-activity["mae_K"]/ideal["mae_K"]
    pairs = sorted({pair for pair, _ in rows})
    assert len(rows) == 58 and len(pairs) == 6
    pair_scores, omitted, deletion_gains, fixed_wins = {}, {}, [], 0
    for pair in pairs:
        single = paired([r for r in rows if r[0] == pair])["measured"]
        pair_scores["-".join(map(str, pair))] = {k: v["mae_K"] for k, v in single.items()}
        other = paired([r for r in rows if r[0] != pair])
        omitted["-".join(map(str, pair))] = {m: other[m]["unifac_K"]["mae_K"]
                                           for m in ("measured", "fixed", "damped")}
        deletion_gains.append(1-other["measured"]["unifac_K"]["mae_K"]/other["measured"]["ideal_K"]["mae_K"])
        fixed_wins += other["fixed"]["unifac_K"]["mae_K"] < other["damped"]["unifac_K"]["mae_K"]
    wins = sum(s["unifac_K"] < s["ideal_K"] for s in pair_scores.values())
    screen = (activity["mae_K"] <= 3 and activity["within_3K"] >= 44 and reduction >= .15
              and activity["pair_mae_K"] < ideal["pair_mae_K"])
    pair_reduction = 1-activity["pair_mae_K"]/ideal["pair_mae_K"]
    parameters = mix.activity_inputs(mix.GROUPS)
    assert fingerprint(parameters) == frozen["parameter_sha256"]
    pure = scores([{k: t-c["tm_K"] for k, t in frozen["pure"][str(c["id"])].items()}
                   for c in design["compounds"] if c["id"] in mix.CHAINS])
    diagnostic = transition_check(design, groups, parameters, rows)
    aggregate = dict(n=len(rows), within_3K=sum(v["within_3K"] for v in diagnostic.values()),
                     shifted=sum(v["shifted"] for v in diagnostic.values()),
                     mae_K=sum(v["n"]*v["mae_K"] for v in diagnostic.values())/len(rows))
    return dict(forecast_sha256=MIX_LOCK, source_sha256=mix.SOURCE, parameters=frozen["parameter_sha256"],
                leave_one_pair_out_unifac_mae_K=omitted, post_reveal_total=aggregate,
                pairs_improved=wins, per_pair_mae_K=pair_scores, pair_reduction=pair_reduction,
                post_reveal_transitions=diagnostic,
                pair_screen=screen and pair_reduction >= .15 and activity["pair_mae_K"] <= 3,
                leave_one_pair_out_gain=[min(deletion_gains), max(deletion_gains)],
                leave_one_pair_out_fixed_wins=fixed_wins,
                measured_pass=screen, relative_reduction=reduction, all_pairs=result, pure=pure,
                alkane_pairs=paired([row for row in rows if row[0][0] != 3]),
                biphenyl_pairs=paired([row for row in rows if row[0][0] == 3]))


def series_scores(frozen):
    assert fingerprint(frozen) == SERIES_LOCK
    rows = frozen["rows"]
    brad, count = bradley(rows)
    raw, reports = {}, {}
    for key, row in rows.items():
        cas = row["cas"]
        page = Path("quarantine", f"C{cas}.html").read_text(encoding="utf-8")
        raw[key] = webbook(page, cas, key)
    book = {k: t for k, (_, t) in raw.items() if t is not None}
    for name, source in [("bradley", brad), ("webbook", book)]:
        reports[name] = {}
        for family, expected in [("acid", 4), ("alcohol", 4), ("alkane", 11)]:
            errors = {k: {m: v-source[k] for m, v in row["estimates_K"].items()}
                      for k, row in rows.items() if row["family"] == family and k in source}
            result = scores(list(errors.values()))
            reports[name][family] = dict(scores=result, passes=passed(result, expected, "damped"),
                                          misses=sorted(k for k, e in errors.items() if abs(e["damped"]) > 3))
            for outside, label in [(True, "outside"), (False, "inside")]:
                reports[name][family][label] = metrics([e["damped"] for k, e in errors.items()
                                                        if rows[k]["extrapolated"] == outside])
    return dict(forecast_sha256=SERIES_LOCK, webbook_sha256=fingerprint(raw), bradley_rows=count,
                gaps_above_3K={k: abs(t-brad[k]) for k, t in book.items() if abs(t-brad[k]) > 3},
                **reports)


def reference_checks(pure):
    """Exposed diagnostics. Keep all frozen panels and gates unchanged."""
    keys = {"C"*n+s for s in EVEN_CAS for n in range(6, 21, 2)}
    prior, _ = bradley(keys | {"C"*22 + series.ACID})
    original = transfer.forecast()
    assert fingerprint(original) == TRANSFER_LOCK
    checks = {}
    for n in (6, 22):
        key = "C"*n + series.ACID
        code = EVEN_CAS[series.ACID][(n-6)//2]
        page = Path("quarantine", f"C{code}.html").read_text(encoding="utf-8")
        _, target = webbook(page, code, key)
        tm = original["panel"][key]["damped"]
        checks[str(n)] = dict(bradley_abs_K=abs(tm-prior[key]), webbook_abs_K=abs(tm-target),
                              source_gap_K=abs(prior[key]-target))
        if n == 6:
            entries = webbook(page, code, key, individual_only=True)
            assert len(entries) == 5
            checks["6"]["individual"] = metrics([tm-v for v in entries])
    stress, improved, misses = defaultdict(list), [], {"2": [], "4": []}
    for suffix, codes in EVEN_CAS.items():
        for n, code in zip(range(6, 15, 2), codes[:5], strict=True):
            key = "C"*n + suffix
            page = Path("quarantine", f"C{code}.html").read_text(encoding="utf-8")
            _, label = webbook(page, code, key)
            errors = {}
            for distance in (2, 4):
                refs = {"C"*i + suffix: prior["C"*i + suffix] for i in (n+distance, n+distance+2)}
                errors[distance] = series.melting(key, refs)["tm_K"] - label
                stress[str(distance)].append(errors[distance])
                if abs(errors[distance]) > 3:
                    misses[str(distance)].append(key)
            improved.append(abs(errors[2]) < abs(errors[4]))
    page = Path("quarantine/C646300-individual.html").read_text(encoding="utf-8")
    assert "CAS Registry Number:</strong> 646-30-0<" in page and "T<sub>fus</sub>" in page
    values = [float(v) for v in re.findall(r'<tr class="exp"><td class="right-nowrap">([0-9.]+)</td>', page)]
    assert len(values) == 6
    t = pure["rows"]["C"*19 + series.ACID]["estimates_K"]["damped"]
    return dict(by_nearest_distance={k: metrics(v) for k, v in stress.items()}, closer_wins=sum(improved),
                distance_misses=misses, original_acid_misses=checks,
                hexanoic_abs_K={k: abs(v[0]) for k, v in stress.items()},
                c19_individual_sha256=fingerprint(values), c19_median_abs_K=abs(t-median(values)),
                c19_entries=len(values), c19_within_3K=sum(abs(t-v) <= 3 for v in values))


def cli_replay(data, frozen):
    """Exercise the public CLI on every measured, one-reference and two-reference curve."""
    design = data["design"]
    cards = {c["id"]: c for c in design["compounds"]}
    structures = dict(mix.CHAINS)
    structures[3] = "c1ccccc1-c2ccccc2"
    by_pair = defaultdict(list)
    for row, expected in zip(design["rows"], frozen["rows"], strict=True):
        by_pair[tuple(row["ids"])].append((row["x"], expected["predictions"]))
    verified = 0
    for ids, points in by_pair.items():
        for name in ("measured", "fixed", "damped"):
            temps = []
            for i in ids:
                if name == "measured" or i == 3:
                    temps.append(dict(tm_K=cards[i]["tm_K"]))
                else:
                    suffix = structures[i].lstrip("C")
                    ns = mix.CALIBRATION[suffix][:1 if name == "fixed" else 2]
                    refs = ["C"*n + suffix for n in ns]
                    temps.append(dict(references_K={k: data["references"][k] for k in refs}))
            args = dict(pair=[structures[i] for i in ids], temperatures=temps, exploratory=True,
                        fusion_J_mol=[cards[i]["fusion_J_mol"] for i in ids], target_x=[p[0] for p in points],
                        parameters=data["parameters"])
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(model.HERE/"thermal.py"), "-"],
                                  input=json.dumps(dict(operation="crystal_curve", inputs=args)), text=True,
                                  stdout=subprocess.PIPE, check=True, timeout=10)
            result = document(proc.stdout.encode("utf-8"))
            assert result["colour"] == "Estimated" and result["admitted"] is False and not result["grants"]
            for method in ("ideal_K", "unifac_K"):
                assert result[method] == [p[name][method] for _, p in points]
                verified += len(points)
    return verified


def audit():
    """Run negative controls on real inputs, without modifying the sources or frozen files."""
    from copy import deepcopy

    def rejects(fn, *args):
        try:
            fn(*args)
        except (AssertionError, model.DomainError):
            return
        raise ValueError("a corrupted control was accepted")

    doc = document(pinned(RAW, mix.SOURCE))
    design = project(doc)
    blank = deepcopy(doc)
    for group in blank["PureOrMixtureData"][14:]:
        for point in group["NumValues"]:
            point["PropertyValue"] = None
    masked = project(blank)
    assert masked == design
    data = mix.inputs(masked)
    groups = doc["PureOrMixtureData"]
    frozen = mix.forecast(data)
    assert fingerprint(frozen) == MIX_LOCK
    changed = deepcopy(design)
    changed["rows"][0]["x"] = 1 - changed["rows"][0]["x"]
    rejects(mixture_scores, frozen, changed, groups)
    rejects(mixture_scores, dict(frozen, rows=frozen["rows"][:-1]), design, groups)
    frozen["rows"][0]["predictions"]["measured"]["ideal_K"] += 0.01
    rejects(mixture_scores, frozen, design, groups)
    first = blank["PureOrMixtureData"][14]
    first["Variable"][0]["VariableID"]["RegNum"]["nOrgNum"] = 4
    rejects(project, blank)
    anchors = series.mask()
    for key in series.structures(series.CAS):
        rejects(series.forecast, dict(anchors, **{key: 300}))
    trial = series.forecast(anchors)
    key = next(iter(trial["rows"]))
    assert fingerprint(trial) == SERIES_LOCK
    rejects(series_scores, dict(trial, rows={k: v for k, v in trial["rows"].items() if k != key}))
    trial["rows"][key]["estimates_K"]["damped"] += .01
    rejects(series_scores, trial)
    print("Blanked all 58 mixture outcomes. Rejected reversed x, changed component, missing and altered")
    print("predictions in both trials and insertion of any of the 19 target structures into calibration.")


def run():
    if not __debug__:
        raise ValueError("Keep validation assertions on")
    doc = document(pinned(RAW, mix.SOURCE))
    design = project(doc)
    assert sha256((json.dumps(design, indent=2)+"\n").encode()).hexdigest() == mix.DESIGN
    data = mix.inputs(design)
    blend = mix.forecast(data)
    pure = series.forecast(series.mask())
    assert fingerprint(pure) == SERIES_LOCK and fingerprint(blend) == MIX_LOCK
    return model.report(series=series_scores(pure),
                        mixture=mixture_scores(blend, design, doc["PureOrMixtureData"]),
                        diagnostics=reference_checks(pure), cli_verified=cli_replay(data, blend))


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Keep validation assertions on")
    if sys.argv[1:] == ["--audit"]:
        audit()
    elif sys.argv[1:] == ["--save"]:
        save(Path("transfer-checks.json"), run())
    elif len(sys.argv) == 1:
        if run() != document((HERE/"transfer-checks.json").read_bytes()):
            raise ValueError("Transfer replay mismatch")
        print("Matched 19 structures on both panels and 58 mixture rows across six pairs.")
    else:
        raise SystemExit("use no arguments to check, --audit for negative controls or --save to write new scores")
