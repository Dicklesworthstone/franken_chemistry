"""Clean-room replication of the 'Estimates and scoring' section of the liquid-pair protocol.

Reads six ThermoML JSON documents from a raw directory, takes pure-liquid controls from
one-component blocks only, predicts every interior binary state (0 < x < 1) for density,
refractive index and speed of sound, and scores the predictions against the measured mixture
values. Writes aggregate metrics only (no per-row values) to results.json and REPORT.md.

Standard library only. Run with python3 -I.
Usage: python3 -I replicate.py RAW_DIR OUT_DIR
"""
import json
import math
import os
import re
import sys
from decimal import Decimal

PAPERS = [
    "10.1021/je060052p",
    "10.1021/je900481e",
    "10.1021/je0502142",
    "10.1021/je030218b",
    "10.1021/je0500330",
    "10.1016/j.jct.2018.08.029",
]

# Standard atomic weights (IUPAC conventional values) used for molar masses.
ATOMIC_WEIGHT = {"C": 12.011, "H": 1.008, "O": 15.999, "N": 14.007}

PROP_NAMES = {
    "Mass density, kg/m3": "density",
    "Refractive index (Na D-line)": "index",
    "Speed of sound, m/s": "speed",
}

# Nominal atmospheric pressure window (kPa). Values reported in the documents are
# 100, 101, 101.3 and 101.325 kPa; a missing pressure is also accepted ("when given").
P_ATM_LO, P_ATM_HI = 95.0, 107.0
T_MATCH_TOL = 1e-6  # K: reported temperatures must be equal

TOL = {"density": Decimal("5"), "index": Decimal("0.001"), "speed": Decimal("15")}
UNITS = {"density": "kg/m3", "index": "1", "speed": "m/s"}

# Methods per property: (key, description, role)
METHODS = {
    "density": [
        ("additive_volume", "additive volumes: rho = sum(x_i M_i) / sum(x_i M_i / rho_i)", "primary"),
        ("mole_average", "sum(x_i rho_i)", "control"),
        ("mass_average", "sum(w_i rho_i)", "control"),
    ],
    "index": [
        ("lorentz_lorenz_volume", "volume-weighted Lorentz-Lorenz: (n^2-1)/(n^2+2) = sum(phi_i (n_i^2-1)/(n_i^2+2))", "primary"),
        ("mole_average", "sum(x_i n_i)", "control"),
        ("volume_average", "sum(phi_i n_i)", "control"),
    ],
    "speed": [
        ("wood_volume", "Wood: kS = sum(phi_i / (rho_i u_i^2)); u = 1/sqrt(rho_additive kS)", "primary"),
        ("nomoto", "Nomoto: u = (sum(x_i V_i u_i^(1/3)) / sum(x_i V_i))^3, V_i = M_i/rho_i", "comparison"),
        ("mole_average", "sum(x_i u_i)", "control"),
        ("volume_average", "sum(phi_i u_i)", "control"),
    ],
}


def aslist(x):
    if x is None:
        return []
    return x if isinstance(x, list) else [x]


def find_key(o, key):
    out = []
    if isinstance(o, dict):
        for k, v in o.items():
            if k == key:
                out.append(v)
            out.extend(find_key(v, key))
    elif isinstance(o, list):
        for v in o:
            out.extend(find_key(v, key))
    return out


def molar_mass(formula):
    tokens = re.findall(r"([A-Z][a-z]?)(\d*)", formula)
    if "".join(e + n for e, n in tokens) != formula:
        raise ValueError("unparsed formula " + formula)
    total = 0.0
    for el, n in tokens:
        total += ATOMIC_WEIGHT[el] * (int(n) if n else 1)
    return total


def type_of(d):
    keys = [k for k in d if k != "tml_elements"]
    if len(keys) != 1:
        raise ValueError("unexpected type dict %r" % (d,))
    return keys[0], d[keys[0]]


def doc_file(raw_dir, doi):
    return os.path.join(raw_dir, doi.replace("/", "_") + ".json")


def parse_document(path):
    """Return compounds, pure rows and mixture rows of the density/index/speed blocks."""
    d = json.load(open(path, encoding="utf-8"))
    compounds = {}
    for c in aslist(d.get("Compound")):
        org = c["RegNum"]["nOrgNum"]
        names = aslist(c.get("sCommonName"))
        compounds[org] = {
            "formula": c["sFormulaMolec"],
            "name": names[-1] if names else c["sFormulaMolec"],
            "names": names,
            "inchikey": c.get("sStandardInChIKey"),
        }
    pure, mix = [], []
    stats = {"blocks_used": 0, "blocks_skipped_other_property": 0}
    for b in aslist(d.get("PureOrMixtureData")):
        props = aslist(b.get("Property"))
        pnames = find_key(props, "ePropName")
        if len(props) != 1 or len(pnames) != 1 or pnames[0] not in PROP_NAMES:
            stats["blocks_skipped_other_property"] += 1
            continue
        prop = PROP_NAMES[pnames[0]]
        stats["blocks_used"] += 1
        if props[0].get("ePresentation") not in (None, "Direct value, X"):
            raise ValueError("unexpected presentation %r" % props[0].get("ePresentation"))
        phases = find_key(b.get("PhaseID"), "ePhase")
        prop_phase = find_key(props, "ePropPhase")
        if prop_phase != ["Liquid"] or "Liquid" not in phases or not set(phases) <= {"Liquid", "Air at 1 atmosphere"}:
            raise ValueError("unexpected phases %r / %r" % (phases, prop_phase))
        air_phase = "Air at 1 atmosphere" in phases
        if air_phase:
            stats["blocks_with_air_at_1_atm_phase"] = stats.get("blocks_with_air_at_1_atm_phase", 0) + 1
        comps = [c["RegNum"]["nOrgNum"] for c in aslist(b.get("Component"))]
        cond = {}
        for c in aslist(b.get("Constraint")):
            k, v = type_of(c["ConstraintID"]["ConstraintType"])
            if k == "eTemperature" and v == "Temperature, K":
                cond["T"] = float(c["nConstraintValue"])
            elif k == "ePressure" and v == "Pressure, kPa":
                cond["P"] = float(c["nConstraintValue"])
            elif k == "eMiscellaneous" and v == "Frequency, MHz":
                cond["f"] = float(c["nConstraintValue"])
            else:
                raise ValueError("unhandled constraint %r %r" % (k, v))
        varmap = {}
        for v in aslist(b.get("Variable")):
            k, val = type_of(v["VariableID"]["VariableType"])
            if k == "eTemperature" and val == "Temperature, K":
                varmap[v["nVarNumber"]] = ("T", None)
            elif k == "ePressure" and val == "Pressure, kPa":
                varmap[v["nVarNumber"]] = ("P", None)
            elif k == "eComponentComposition" and val == "Mole fraction":
                varmap[v["nVarNumber"]] = ("x", v["VariableID"]["RegNum"]["nOrgNum"])
            else:
                raise ValueError("unhandled variable %r %r" % (k, val))
        for nv in aslist(b.get("NumValues")):
            row = dict(cond)
            xorg = None
            for vv in aslist(nv.get("VariableValue")):
                kind, org = varmap[vv["nVarNumber"]]
                row[kind] = float(vv["nVarValue"])
                if kind == "x":
                    xorg = org
            pvs = aslist(nv.get("PropertyValue"))
            if len(pvs) != 1:
                raise ValueError("expected one property value per row")
            row["value"] = float(pvs[0]["nPropValue"])
            row["prop"] = prop
            row["block"] = b["nPureOrMixtureDataNumber"]
            if len(comps) == 1:
                row["org"] = comps[0]
                pure.append(row)
            elif len(comps) == 2:
                if xorg is None or xorg not in comps:
                    raise ValueError("binary row without composition")
                other = [c for c in comps if c != xorg][0]
                first = min(comps)  # first component by numeric registry id
                second = max(comps)
                x_first = row["x"] if xorg == first else 1.0 - row["x"]
                row["pair"] = (first, second)
                row["x1"] = x_first
                row["x_reported_for"] = xorg
                del row["x"]
                _ = other
                mix.append(row)
            else:
                raise ValueError("more than two components")
    return compounds, pure, mix, stats


def nominal_atm(p):
    return p is None or (P_ATM_LO <= p <= P_ATM_HI)


def match_pure(pure, org, prop, row, log):
    """Pure-control lookup: compound, reported temperature, nominal pressure, frequency when given."""
    cands = []
    for p in pure:
        if p["org"] != org or p["prop"] != prop:
            continue
        if "T" not in p or abs(p["T"] - row["T"]) > T_MATCH_TOL:
            continue
        if not nominal_atm(p.get("P")):
            continue
        if prop == "speed":  # sound frequency is matched for speed-of-sound controls only
            if "f" in p and "f" in row:
                if abs(p["f"] - row["f"]) > 1e-9:
                    continue
                log["speed_controls_frequency_matched"] += 1
            elif ("f" in p) != ("f" in row):
                log["speed_controls_frequency_given_on_one_side_only"] += 1
        if "P" not in p:
            log["pure_pressure_missing_accepted"] += 1
        cands.append(p["value"])
    if not cands:
        return None
    if len(set(cands)) > 1:
        log["ambiguous_pure_matches_averaged"] += 1
        return sum(cands) / len(cands)
    return cands[0]


def ll(n):
    return (n * n - 1.0) / (n * n + 2.0)


def ll_inverse(r):
    # r = (n^2-1)/(n^2+2) -> n^2 = (1+2r)/(1-r)
    return math.sqrt((1.0 + 2.0 * r) / (1.0 - r))


def predict(prop, x, M, pure):
    """x, M: two-element lists; pure: dict prop -> two-element list of pure values."""
    xm = [x[i] * M[i] for i in range(2)]
    w = [xm[i] / sum(xm) for i in range(2)]  # mass fractions: mass x mole fraction, normalised
    rho = pure["density"]
    vol = [w[i] / rho[i] for i in range(2)]  # specific volumes per unit mixture mass
    phi = [vol[i] / sum(vol) for i in range(2)]  # ideal (additive) volume fractions
    rho_add = 1.0 / sum(vol)
    out = {}
    if prop == "density":
        out["additive_volume"] = rho_add
        out["mole_average"] = x[0] * rho[0] + x[1] * rho[1]
        out["mass_average"] = w[0] * rho[0] + w[1] * rho[1]
    elif prop == "index":
        n = pure["index"]
        out["lorentz_lorenz_volume"] = ll_inverse(phi[0] * ll(n[0]) + phi[1] * ll(n[1]))
        out["mole_average"] = x[0] * n[0] + x[1] * n[1]
        out["volume_average"] = phi[0] * n[0] + phi[1] * n[1]
    elif prop == "speed":
        u = pure["speed"]
        ks = [1.0 / (rho[i] * u[i] * u[i]) for i in range(2)]
        ks_mix = phi[0] * ks[0] + phi[1] * ks[1]
        out["wood_volume"] = 1.0 / math.sqrt(rho_add * ks_mix)
        V = [M[i] / rho[i] for i in range(2)]
        R = [V[i] * u[i] ** (1.0 / 3.0) for i in range(2)]
        out["nomoto"] = ((x[0] * R[0] + x[1] * R[1]) / (x[0] * V[0] + x[1] * V[1])) ** 3
        out["mole_average"] = x[0] * u[0] + x[1] * u[1]
        out["volume_average"] = phi[0] * u[0] + phi[1] * u[1]
    return out


def needed(prop):
    return {"density": ["density"], "index": ["density", "index"], "speed": ["density", "speed"]}[prop]


def within(pred, obs, tol):
    # decimal difference of the two reported/computed numbers, inclusive tolerance
    return abs(Decimal(repr(pred)) - Decimal(repr(obs))) <= tol


def summarise(errs, flags, tol):
    n = len(errs)
    if n == 0:
        return {"n": 0}
    t = float(tol)
    return {
        "n": n,
        "mae": sum(abs(e) for e in errs) / n,
        "signed_mean": sum(errs) / n,
        "worst_abs": max(abs(e) for e in errs),
        "n_within": sum(1 for f in flags if f),
        # boundary checks: float comparison count and states within 1e-9 relative of the tolerance
        "n_within_float_check": sum(1 for e in errs if abs(e) <= t),
        "n_near_tolerance_boundary": sum(1 for e in errs if abs(abs(e) - t) <= 1e-9 * t),
    }


# Two binaries whose primary-method density errors are an order of magnitude above every other
# binary; identified after scoring, used ONLY in the labelled outside-protocol sensitivity block.
POSTHOC_ANOMALOUS = [
    ("10.1021/je900481e", ("BDERNNFJNOPAEC-UHFFFAOYSA-N", "LZCLXQDLBQLTDK-UHFFFAOYSA-N")),  # sorted keys
    ("10.1021/je030218b", ("XEKOWRVHYACXOJ-UHFFFAOYSA-N", "ZXEKIIBDNHEJCQ-UHFFFAOYSA-N")),
]


def score_property(rows, prop):
    pm = {}
    for key, desc, role in METHODS[prop]:
        by_paper = {}
        all_e, all_f = [], []
        for doi in PAPERS:
            e = [s["preds"][key] - s["obs"] for s in rows if s["doi"] == doi]
            f = [within(s["preds"][key], s["obs"], TOL[prop]) for s in rows if s["doi"] == doi]
            by_paper[doi] = summarise(e, f, TOL[prop])
            all_e.extend(e)
            all_f.extend(f)
        pooled = summarise(all_e, all_f, TOL[prop])
        if rows:  # worst-error location by labels only (no values)
            ws = max(rows, key=lambda s: abs(s["preds"][key] - s["obs"]))
            pooled["worst_location"] = {"paper": ws["doi"], "binary": ws["label"], "temperature_K": ws["T"]}
        papers_with = [by_paper[d] for d in PAPERS if by_paper[d]["n"] > 0]
        eq = {
            "n_papers": len(papers_with),
            "mae": sum(p["mae"] for p in papers_with) / len(papers_with),
            "signed_mean": sum(p["signed_mean"] for p in papers_with) / len(papers_with),
            "worst_abs_mean_of_papers": sum(p["worst_abs"] for p in papers_with) / len(papers_with),
            "fraction_within_mean_of_papers": sum(p["n_within"] / p["n"] for p in papers_with) / len(papers_with),
        }
        pm[key] = {"role": role, "formula": desc, "by_paper": by_paper, "pooled": pooled, "equal_paper": eq}
    return pm


def verdict(pm, prop, method):
    controls = [k for k, _, r in METHODS[prop] if r == "control"]
    v = {}
    for c in controls:
        bp = pm[method]["pooled"]["mae"] < pm[c]["pooled"]["mae"]
        be = pm[method]["equal_paper"]["mae"] < pm[c]["equal_paper"]["mae"]
        v[c] = {"beats_pooled_mae": bp, "beats_equal_paper_mae": be, "beats_both": bp and be}
    return {"method": method, "vs_controls": v, "adds_predictive_value": all(x["beats_both"] for x in v.values())}


def build_results(states, binaries, excluded, excluded_by, log, parse_stats):
    results = {
        "description": "Aggregate scores of pure-control predictions for interior binary states (0<x<1). Errors are prediction minus observation.",
        "papers": PAPERS,
        "tolerances": {k: str(v) for k, v in TOL.items()},
        "units": UNITS,
        "within_rule": "n_within counts |prediction - observation| <= tolerance, the difference taken in decimal from the shortest float reprs",
        "n_states": {},
        "states_by_binary": binaries,
        "metrics": {},
        "verdicts": {},
        "supplementary": {},
        "outside_protocol_sensitivity": {},
        "exclusions": {"totals": excluded, "by_paper": excluded_by},
        "matching_log": log,
        "parse": parse_stats,
    }
    for prop in ("density", "index", "speed"):
        rows = [s for s in states if s["prop"] == prop]
        by_t = {}
        for s in rows:
            k = "%.2f" % s["T"]
            by_t[k] = by_t.get(k, 0) + 1
        results["n_states"][prop] = {"pooled": len(rows), "by_paper": {d: sum(1 for s in rows if s["doi"] == d) for d in PAPERS},
                                     "by_temperature_K": by_t}
        pm = score_property(rows, prop)
        results["metrics"][prop] = pm
        primary = [k for k, _, r in METHODS[prop] if r == "primary"][0]
        results["verdicts"][prop] = verdict(pm, prop, primary)
        if prop == "speed":
            results["supplementary"]["nomoto_vs_speed_controls"] = verdict(pm, prop, "nomoto")
            results["supplementary"]["wood_vs_nomoto"] = {
                "wood_lower_pooled_mae": pm["wood_volume"]["pooled"]["mae"] < pm["nomoto"]["pooled"]["mae"],
                "wood_lower_equal_paper_mae": pm["wood_volume"]["equal_paper"]["mae"] < pm["nomoto"]["equal_paper"]["mae"],
            }
        # Outside the protocol (post hoc): drop the two anomalous binaries, re-score MAE and verdicts.
        keep = [s for s in rows if (s["doi"], s["pair_keys"]) not in POSTHOC_ANOMALOUS]
        spm = score_property(keep, prop)
        sens = {"n_states": len(keep), "mae": {k: {"pooled": v["pooled"]["mae"], "equal_paper": v["equal_paper"]["mae"]} for k, v in spm.items()},
                "verdict": verdict(spm, prop, primary)}
        if prop == "speed":
            sens["nomoto_verdict"] = verdict(spm, prop, "nomoto")
        results["outside_protocol_sensitivity"][prop] = sens
    results["outside_protocol_sensitivity"]["note"] = (
        "Post hoc, not part of the protocol: the same scoring with the two binaries listed in "
        "excluded_binaries removed. Shown only to say whether the verdicts depend on them.")
    results["outside_protocol_sensitivity"]["excluded_binaries"] = [{"paper": d, "inchikeys": list(k)} for d, k in POSTHOC_ANOMALOUS]
    return results


def main():
    raw_dir, out_dir = sys.argv[1], sys.argv[2]
    log = {
        "speed_controls_frequency_matched": 0,
        "speed_controls_frequency_given_on_one_side_only": 0,
        "pure_pressure_missing_accepted": 0,
        "ambiguous_pure_matches_averaged": 0,
    }
    parse_stats = {}
    compounds_all = {}
    molar_masses = {}
    states = []  # dicts: doi, label, prop, T, obs, preds, pair_keys
    excluded = {"endpoint_rows": 0, "non_atmospheric_rows": 0, "missing_pure_control": 0}
    excluded_by = {}
    binaries = {}
    for doi in PAPERS:
        comps, pure, mix, st = parse_document(doc_file(raw_dir, doi))
        parse_stats[doi] = dict(st, pure_rows=len(pure), mixture_rows=len(mix))
        compounds_all[doi] = {str(k): {"name": v["name"], "formula": v["formula"], "inchikey": v["inchikey"]} for k, v in comps.items()}
        for org, c in comps.items():
            molar_masses[c["inchikey"]] = {"name": c["name"], "formula": c["formula"], "M_g_per_mol": molar_mass(c["formula"])}
        for row in mix:
            prop = row["prop"]
            a, b = row["pair"]
            label = comps[a]["name"] + " + " + comps[b]["name"]
            if not (0.0 < row["x1"] < 1.0):
                excluded["endpoint_rows"] += 1
                excluded_by.setdefault(doi, {}).setdefault(prop, {}).setdefault("endpoint", 0)
                excluded_by[doi][prop]["endpoint"] += 1
                continue
            if not nominal_atm(row.get("P")):
                excluded["non_atmospheric_rows"] += 1
                continue
            pv = {}
            ok = True
            for q in needed(prop):
                vals = [match_pure(pure, a, q, row, log), match_pure(pure, b, q, row, log)]
                if None in vals:
                    ok = False
                    break
                pv[q] = vals
            if not ok:
                excluded["missing_pure_control"] += 1
                excluded_by.setdefault(doi, {}).setdefault(prop, {}).setdefault("missing_pure", 0)
                excluded_by[doi][prop]["missing_pure"] += 1
                continue
            x = [row["x1"], 1.0 - row["x1"]]
            M = [molar_mass(comps[a]["formula"]), molar_mass(comps[b]["formula"])]
            preds = predict(prop, x, M, pv)
            states.append({"doi": doi, "label": label, "prop": prop, "T": row["T"], "obs": row["value"], "preds": preds,
                           "pair_keys": tuple(sorted((comps[a]["inchikey"], comps[b]["inchikey"])))})
            binaries.setdefault(doi, {}).setdefault(label, {}).setdefault(prop, 0)
            binaries[doi][label][prop] += 1

    results = build_results(states, binaries, excluded, excluded_by, log, parse_stats)
    results["molar_masses"] = molar_masses
    results["atomic_weights"] = ATOMIC_WEIGHT
    results["python"] = sys.version
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, "results.json"), "w", encoding="utf-8") as fh:
        json.dump(results, fh, indent=1, sort_keys=False)
        fh.write("\n")
    return results


if __name__ == "__main__":
    main()
