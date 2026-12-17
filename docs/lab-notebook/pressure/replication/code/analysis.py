#!/usr/bin/env python3
"""Clean-room replication of the primary scored liquidus test.

Usage: python3 -I analysis.py RAW_DIR OUT_DIR

Reads the six ThermoML JSON documents from RAW_DIR, builds the ideal-solution
(competing pure crystals) liquidus predictions described in PROTOCOL.md, scores
them, and writes OUT_DIR/results.json with aggregate metrics only (no per-row
measured or predicted values).
"""
import json
import math
import os
import sys

# CODATA 2018 molar gas constant (exact), J mol^-1 K^-1
R = 8.314462618
AMBIENT_LEVEL_MPA = 0.1
AMBIENT_CUTOFF_MPA = 0.2  # any pressure below this is "atmospheric" (0.1 MPa level)
PURE_TOL = 1e-9
MAE_LIMIT_K = 3.0
MIN_REDUCTION = 0.25
WITHIN_K = 3.0

DOIS = [
    "10.1016/j.tca.2015.12.010",
    "10.1016/j.fluid.2014.09.007",
    "10.1016/j.fluid.2013.10.024",
    "10.1016/j.fluid.2016.01.044",
    "10.1016/j.fluid.2015.09.038",
    "10.1016/j.jct.2016.05.008",
]
PRESSURE_DOI = "10.1016/j.fluid.2014.09.007"
TERNARY_DOI = "10.1016/j.fluid.2013.10.024"

PROP_SLE = "Solid-liquid equilibrium temperature, K"
PROP_TM = "Normal melting temperature, K"
PROP_DH = "Molar enthalpy of transition or fusion, kJ/mol"
PROP_EUT = "Eutectic temperature, K"
PROP_TRIPLE = "Triple point temperature, K"


def raw_name(doi):
    return doi.replace("/", "_") + ".json"


def method_family(m):
    if "Infrared thermography" in m:
        return "IR thermography"
    if m.upper().startswith("DTA"):
        return "DTA"
    if m.upper().startswith("VISOBS"):
        return "VISOBS"
    if m.upper().startswith("DSC"):
        return "DSC"
    return m


def the_key(d):
    ks = [k for k in d if k != "tml_elements"]
    if len(ks) != 1:
        raise ValueError("expected one key, got %r" % ks)
    return ks[0]


def prop_of(pmd):
    props = pmd.get("Property", [])
    if len(props) != 1:
        raise ValueError("expected one property per data set")
    pg = props[0]["Property-MethodID"]["PropertyGroup"]
    g = pg[the_key(pg)]
    return g["ePropName"], g.get("sMethodName") or g.get("eMethodName") or ""


def pressure_level(mpa):
    if mpa < AMBIENT_CUTOFF_MPA:
        return AMBIENT_LEVEL_MPA
    return round(mpa, 6)


class Doc:
    def __init__(self, doi, path):
        self.doi = doi
        with open(path, "r", encoding="utf-8") as fh:
            self.d = json.load(fh)
        self.key = {}   # nOrgNum -> InChIKey
        self.name = {}  # InChIKey -> common name
        for c in self.d["Compound"]:
            n = c["RegNum"]["nOrgNum"]
            ik = c["sStandardInChIKey"]
            self.key[n] = ik
            names = c.get("sCommonName") or [ik]
            self.name[ik] = names[-1] if len(names) > 1 and len(names[-1]) < len(names[0]) else names[0]
        self.pmds = self.d["PureOrMixtureData"]


def var_map(pmd):
    out = {}
    for v in pmd.get("Variable", []):
        vt = v["VariableID"]["VariableType"]
        out[v["nVarNumber"]] = (vt[the_key(vt)], v["VariableID"].get("RegNum", {}).get("nOrgNum"))
    return out


def constraint_pressure_mpa(pmd):
    for c in pmd.get("Constraint", []):
        ct = c["ConstraintID"]["ConstraintType"]
        name = ct[the_key(ct)]
        if name == "Pressure, kPa":
            return c["nConstraintValue"] / 1000.0
        if name == "Pressure, MPa":
            return c["nConstraintValue"]
    return None


def crystal_label(doc, pmd):
    """Archive crystal label of a data set: InChIKey if exactly one crystal phase that names one
    pure component, otherwise None (ambiguous)."""
    crystals = []
    for ph in pmd.get("PhaseID", []):
        name = ph.get("ePhase", "")
        if name.startswith("Crystal"):
            crystals.append((name, ph.get("RegNum", {}).get("nOrgNum")))
    if len(crystals) == 1 and crystals[0][0] == "Crystal" and crystals[0][1] is not None:
        return doc.key[crystals[0][1]]
    return None


def extract(doc):
    """Return pure inputs, scored SLE rows, eutectic records and excluded records of one document."""
    pure_tm = {}      # InChIKey -> list of (method, value)
    pure_dh = {}      # InChIKey -> list of (method, value kJ/mol)
    pure_series = {}  # InChIKey -> {level: value}  (pure SLE vs pressure)
    rows, eut, excluded = [], [], []
    for pmd in doc.pmds:
        comps = [doc.key[c["RegNum"]["nOrgNum"]] for c in pmd["Component"]]
        prop, method = prop_of(pmd)
        setnum = pmd.get("nPureOrMixtureDataNumber")
        vm = var_map(pmd)
        if len(comps) == 1:
            ik = comps[0]
            for r in pmd["NumValues"]:
                val = r["PropertyValue"][0]["nPropValue"]
                if prop == PROP_TM:
                    pure_tm.setdefault(ik, []).append((method, val))
                elif prop == PROP_DH:
                    pure_dh.setdefault(ik, []).append((method, val))
                elif prop == PROP_SLE:
                    pv = {vm[z["nVarNumber"]][0]: z["nVarValue"] for z in r.get("VariableValue", [])}
                    if "Pressure, kPa" not in pv:
                        raise ValueError("pure SLE row without pressure")
                    lvl = pressure_level(pv["Pressure, kPa"] / 1000.0)
                    if lvl in pure_series.setdefault(ik, {}):
                        raise ValueError("duplicate pure pressure level")
                    pure_series[ik][lvl] = (method, val)
                else:
                    excluded.append({"set": setnum, "property": prop, "reason": "unused pure property"})
            continue
        if prop == PROP_TRIPLE:
            excluded.append({"set": setnum, "property": prop, "rows": len(pmd["NumValues"]),
                             "reason": "triple point names another observable (protocol exclusion)"})
            continue
        if prop == PROP_EUT:
            for i, r in enumerate(pmd["NumValues"]):
                eut.append({"doi": doc.doi, "set": setnum, "row": i, "method": method,
                            "family": method_family(method), "system": tuple(sorted(comps)),
                            "obs": r["PropertyValue"][0]["nPropValue"],
                            "phase": [p.get("ePhase") for p in pmd.get("PhaseID", [])]})
            continue
        if prop != PROP_SLE:
            excluded.append({"set": setnum, "property": prop, "reason": "not an SLE temperature"})
            continue
        cpress = constraint_pressure_mpa(pmd)
        label = crystal_label(doc, pmd)
        phase_names = [p.get("ePhase") for p in pmd.get("PhaseID", []) if p.get("ePhase", "").startswith("Crystal")]
        for i, r in enumerate(pmd["NumValues"]):
            x = {}
            p_mpa = cpress
            for z in r.get("VariableValue", []):
                vname, regnum = vm[z["nVarNumber"]]
                if vname == "Mole fraction":
                    x[doc.key[regnum]] = float(z["nVarValue"])
                elif vname == "Pressure, kPa":
                    p_mpa = z["nVarValue"] / 1000.0
                elif vname == "Pressure, MPa":
                    p_mpa = z["nVarValue"]
                else:
                    raise ValueError("unexpected variable %s" % vname)
            missing = [c for c in comps if c not in x]
            if len(missing) > 1:
                raise ValueError("composition underdetermined")
            if missing:
                x[missing[0]] = 1.0 - sum(x.values())
            if p_mpa is None:
                p_mpa = 0.101325  # unstated: normal pressure
            rec = {"doi": doc.doi, "set": setnum, "row": i, "method": method,
                   "family": method_family(method), "system": tuple(sorted(comps)),
                   "x": x, "level": pressure_level(p_mpa), "label": label,
                   "crystal_phases": phase_names,
                   "obs": r["PropertyValue"][0]["nPropValue"]}
            if max(x.values()) >= 1.0 - PURE_TOL:
                excluded.append({"set": setnum, "row": i, "reason": "pure endpoint"})
                continue
            if min(x.values()) < -PURE_TOL:
                raise ValueError("negative inferred mole fraction")
            rows.append(rec)
    return pure_tm, pure_dh, pure_series, rows, eut, excluded


def pick_dta(lst):
    vals = [(m, v) for m, v in lst if method_family(m) == "DTA"]
    if len(vals) != 1:
        return None, vals
    return vals[0], vals


# ---------------------------------------------------------------- physics

def branch_T(x, tm, dh_kj):
    """Closed-form ideal-solubility temperature of pure crystal i at liquid mole fraction x."""
    if x <= 0.0:
        return -math.inf
    return 1.0 / (1.0 / tm - R * math.log(x) / (dh_kj * 1000.0))


def liquidus_closed(x, inp):
    best, who = -math.inf, None
    for ik, xi in sorted(x.items()):
        t = branch_T(xi, inp[ik][0], inp[ik][1])
        if t > best:
            best, who = t, ik
    return best, who


def ln_xsat(T, tm, dh_kj):
    return -(dh_kj * 1000.0 / R) * (1.0 / T - 1.0 / tm)


def liquidus_numeric(x, inp):
    """Independent check: bisection on max_i [ln x_i - ln x_i,sat(T)] = 0 (decreasing in T)."""
    def g(T):
        return max(math.log(xi) - ln_xsat(T, inp[ik][0], inp[ik][1]) for ik, xi in x.items() if xi > 0)
    lo, hi = 1.0, max(inp[ik][0] for ik in x)
    if g(hi) > 0:
        raise ValueError("bracket")
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if g(mid) > 0:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def eutectic_T(system, inp):
    """Invariant temperature where the pure saturation mole fractions sum to one."""
    def s(T):
        return sum(math.exp(ln_xsat(T, inp[ik][0], inp[ik][1])) for ik in system) - 1.0
    lo, hi = 1.0, min(inp[ik][0] for ik in system)
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if s(mid) < 0:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def control_linear(x, inp):
    return sum(xi * inp[ik][0] for ik, xi in x.items())


def control_first_order(x, inp):
    """First-order expansion of each branch in ln x: T ~ Tm + R Tm^2 ln x / dH; liquidus = max."""
    best = -math.inf
    for ik, xi in x.items():
        if xi <= 0:
            continue
        tm, dh = inp[ik]
        best = max(best, tm + R * tm * tm * math.log(xi) / (dh * 1000.0))
    return best


# ---------------------------------------------------------------- metrics

def tag_of(r):
    return {"doi": r["doi"], "data_set": r["set"], "row_index": r["row"], "method": r["method"]}


def metrics(items, key_pred="pred"):
    """items: list of dicts with obs and key_pred. Aggregates only."""
    n = len(items)
    if n == 0:
        return {"n": 0}
    errs = [it[key_pred] - it["obs"] for it in items]
    abs_e = [abs(e) for e in errs]
    w = max(range(n), key=lambda k: abs_e[k])
    return {
        "n": n,
        "mae_K": round(sum(abs_e) / n, 4),
        "bias_K": round(sum(errs) / n, 4),
        "worst_abs_K": round(abs_e[w], 4),
        "worst_tag": tag_of(items[w]),
        "frac_within_3K": round(sum(1 for a in abs_e if a <= WITHIN_K) / n, 4),
    }


def mae(items, k):
    return sum(abs(it[k] - it["obs"]) for it in items) / len(items) if items else None


def verdict(m_model, m_ctrl):
    if m_model is None or m_ctrl is None:
        return {"pass": None, "reason": "not computable"}
    red = (m_ctrl - m_model) / m_ctrl if m_ctrl > 0 else None
    ok_mae = m_model <= MAE_LIMIT_K
    ok_red = red is not None and red >= MIN_REDUCTION
    return {"pass": bool(ok_mae and ok_red), "mae_le_3K": ok_mae,
            "reduction_vs_control": None if red is None else round(red, 4),
            "reduction_ge_25pct": ok_red}


def system_name(sys_key, names):
    return " + ".join(names.get(ik, ik) for ik in sys_key)


def equal_weight(items, names, keys=("pred", "ctrl", "fo")):
    by = {}
    for it in items:
        by.setdefault(it["system"], []).append(it)
    per = []
    for s in sorted(by, key=lambda z: system_name(z, names)):
        g = by[s]
        ent = {"system": system_name(s, names), "n": len(g)}
        for k in keys:
            v = mae(g, k)
            ent["mae_%s_K" % k] = None if v is None else round(v, 4)
        ent["bias_pred_K"] = round(sum(it["pred"] - it["obs"] for it in g) / len(g), 4)
        per.append(ent)
    out = {"n_systems": len(per), "per_system": per}
    for k in keys:
        vals = [p["mae_%s_K" % k] for p in per if p["mae_%s_K" % k] is not None]
        out["equal_weight_mae_%s_K" % k] = round(sum(vals) / len(vals), 4) if vals else None
    return out


def block(items, names, with_systems=True):
    m = metrics(items)
    if not items:
        return m
    mc, mm, mf = mae(items, "ctrl"), mae(items, "pred"), mae(items, "fo")
    m["control_linear_mae_K"] = round(mc, 4)
    m["control_linear_bias_K"] = round(sum(it["ctrl"] - it["obs"] for it in items) / len(items), 4)
    m["first_order_log_x_mae_K"] = round(mf, 4)
    m["first_order_log_x_bias_K"] = round(sum(it["fo"] - it["obs"] for it in items) / len(items), 4)
    m["verdict"] = verdict(mm, mc)
    m["reduction_vs_first_order"] = round((mf - mm) / mf, 4) if mf > 0 else None
    if with_systems:
        m["by_system"] = equal_weight(items, names)
    return m


def by_field(items, names, field):
    groups = {}
    for it in items:
        groups.setdefault(str(it[field]), []).append(it)
    return {k: block(v, names, with_systems=False) for k, v in sorted(groups.items())}


# ---------------------------------------------------------------- main

def main():
    raw_dir, out_dir = sys.argv[1], sys.argv[2]
    docs = {doi: Doc(doi, os.path.join(raw_dir, raw_name(doi))) for doi in DOIS}
    names = {}
    for dd in docs.values():
        for ik, nm in dd.name.items():
            names.setdefault(ik, nm)

    ext = {doi: extract(docs[doi]) for doi in DOIS}
    p_tm, p_dh, p_series, _, _, _ = ext[PRESSURE_DOI]

    provenance = {}
    missing = []
    inputs = {}  # doi -> {InChIKey: (Tm, dH)}  (ambient inputs)
    for doi in DOIS:
        tm_l, dh_l, series, rows, eut, excl = ext[doi]
        comps = sorted(set(docs[doi].key.values()))
        inp, prov = {}, {}
        for ik in comps:
            own, cands = pick_dta(tm_l.get(ik, []))
            if own is not None:
                tm, tm_src = own[1], "own document, %s normal melting temperature" % own[0]
            else:
                tr, _ = pick_dta(p_tm.get(ik, []))
                if tr is not None and doi != PRESSURE_DOI:
                    tm, tm_src = tr[1], "transferred from %s by exact InChIKey (%s)" % (PRESSURE_DOI, tr[0])
                else:
                    tm, tm_src = None, "MISSING"
            dl = dh_l.get(ik, [])
            if len(dl) == 1:
                dh, dh_src = dl[0][1], "own document, %s" % dl[0][0]
            elif not dl and len(p_dh.get(ik, [])) == 1 and doi != PRESSURE_DOI:
                dh, dh_src = p_dh[ik][0][1], "transferred from %s by exact InChIKey (%s)" % (PRESSURE_DOI, p_dh[ik][0][0])
            else:
                dh, dh_src = None, "MISSING" if not dl else "AMBIGUOUS (%d values)" % len(dl)
            if tm is None or dh is None:
                missing.append({"doi": doi, "compound": names[ik], "tm": tm_src, "dh": dh_src})
            inp[ik] = (tm, dh)
            prov[names[ik]] = {"InChIKey": ik, "Tm_source": tm_src, "dH_source": dh_src}
        inputs[doi] = inp
        provenance[doi] = prov

    # pressure-series inputs for the pressure paper
    press_inputs = {}
    for ik, ser in p_series.items():
        for lvl, (m, v) in ser.items():
            press_inputs.setdefault(lvl, {})[ik] = (v, inputs[PRESSURE_DOI][ik][1])
    for ik in inputs[PRESSURE_DOI]:
        provenance[PRESSURE_DOI][names[ik]]["pressure_series"] = \
            "own document, VISOBS pure SLE temperature at levels %s MPa (constant DSC fusion enthalpy)" % \
            sorted(p_series.get(ik, {}).keys())

    def predict(r, inp):
        pred, who = liquidus_closed(r["x"], inp)
        num = liquidus_numeric(r["x"], inp)
        it = dict(r)
        it.update({"pred": pred, "who": who, "num": num,
                   "ctrl": control_linear(r["x"], inp), "fo": control_first_order(r["x"], inp)})
        return it

    max_closed_vs_numeric = 0.0
    scored = {}
    ablation, sens_dta = [], []
    not_computable = []
    for doi in DOIS:
        rows = ext[doi][3]
        out = []
        for r in rows:
            if doi == PRESSURE_DOI:
                inp = press_inputs.get(r["level"])
                if inp is None or any(ik not in inp for ik in r["x"]):
                    not_computable.append({"doi": doi, "set": r["set"], "row": r["row"],
                                           "reason": "no pure melting temperature at matching pressure"})
                    continue
                ablation.append(predict(r, press_inputs[AMBIENT_LEVEL_MPA]))
                if r["level"] == AMBIENT_LEVEL_MPA:
                    sens_dta.append(predict(r, inputs[PRESSURE_DOI]))
            else:
                inp = inputs[doi]
                if any(inp[ik][0] is None or inp[ik][1] is None for ik in r["x"]):
                    not_computable.append({"doi": doi, "set": r["set"], "row": r["row"], "reason": "missing pure input"})
                    continue
            it = predict(r, inp)
            max_closed_vs_numeric = max(max_closed_vs_numeric, abs(it["pred"] - it["num"]))
            out.append(it)
        scored[doi] = out

    results = {
        "description": "Primary scored liquidus test, clean-room replication. Aggregates only.",
        "constants": {"R_J_per_mol_K": R, "mae_limit_K": MAE_LIMIT_K, "min_reduction_vs_linear_control": MIN_REDUCTION,
                      "within_threshold_K": WITHIN_K, "ambient_level_MPa": AMBIENT_LEVEL_MPA,
                      "atmospheric_cutoff_MPa": AMBIENT_CUTOFF_MPA},
        "pure_input_provenance": provenance,
        "missing_inputs": missing,
        "not_computable_rows": not_computable,
        "per_paper": {},
    }

    all_items = []
    for doi in DOIS:
        items = scored[doi]
        all_items.extend(items)
        b = block(items, names)
        b["title"] = docs[doi].d["Citation"]["sTitle"]
        b["by_method"] = by_field(items, names, "family")
        b["excluded_records"] = {}
        for e in ext[doi][5]:
            b["excluded_records"][e["reason"]] = b["excluded_records"].get(e["reason"], 0) + e.get("rows", 1)
        results["per_paper"][doi] = b

    # pressure paper extras
    pp = scored[PRESSURE_DOI]
    abl = block(ablation, names, with_systems=False)
    # ablation scored against the primary (matching-pressure) control for the verdict
    abl["verdict_vs_primary_matching_pressure_control"] = verdict(mae(ablation, "pred"), mae(pp, "ctrl"))
    shift_items = []
    amb = {}
    dup = 0
    for it in pp:
        if it["level"] == AMBIENT_LEVEL_MPA:
            k = (it["system"], tuple(sorted(it["x"].items())))
            if k in amb:
                dup += 1
            amb[k] = it
    for it in pp:
        if it["level"] == AMBIENT_LEVEL_MPA:
            continue
        k = (it["system"], tuple(sorted(it["x"].items())))
        if k not in amb:
            continue
        a = amb[k]
        shift_items.append({"level": it["level"],
                            "pred_shift": it["pred"] - a["pred"], "obs_shift": it["obs"] - a["obs"]})
    def shift_block(items):
        if not items:
            return {"n": 0}
        e = [s["pred_shift"] - s["obs_shift"] for s in items]
        z = [abs(s["obs_shift"]) for s in items]
        return {"n": len(items), "mae_shift_K": round(sum(abs(v) for v in e) / len(e), 4),
                "bias_shift_K": round(sum(e) / len(e), 4), "worst_abs_shift_error_K": round(max(abs(v) for v in e), 4),
                "frac_within_3K": round(sum(1 for v in e if abs(v) <= WITHIN_K) / len(e), 4),
                "zero_shift_comparator_mae_K": round(sum(z) / len(z), 4)}
    shifts_by_level = {}
    for s in shift_items:
        shifts_by_level.setdefault(str(s["level"]), []).append(s)
    results["pressure_paper"] = {
        "doi": PRESSURE_DOI,
        "by_pressure_level_MPa": by_field(pp, names, "level"),
        "ablation_all_pressures_with_0p1MPa_pure_inputs": abl,
        "pressure_shift_vs_0p1MPa_matched_compositions": {
            "all": shift_block(shift_items),
            "by_level_MPa": {k: shift_block(v) for k, v in sorted(shifts_by_level.items())},
            "duplicate_ambient_keys": dup},
        "sensitivity_0p1MPa_rows_with_DTA_normal_melting_instead_of_VISOBS_series":
            block(sens_dta, names, with_systems=False),
    }
    mixed = [it for it in pp if it["level"] != AMBIENT_LEVEL_MPA] + sens_dta
    sb = block(mixed, names, with_systems=False)
    results["pressure_paper"]["sensitivity_whole_paper_with_DTA_at_0p1MPa"] = {
        "n": sb["n"], "mae_K": sb["mae_K"], "control_linear_mae_K": sb["control_linear_mae_K"],
        "verdict": sb["verdict"]}

    # true ternary rows of the ambient ternary paper
    tern = [it for it in scored[TERNARY_DOI] if len(it["x"]) == 3 and min(it["x"].values()) > PURE_TOL]
    results["ternary_true_rows"] = {"doi": TERNARY_DOI, **block(tern, names, with_systems=False)}
    binary_part = [it for it in scored[TERNARY_DOI] if it not in tern]
    results["ternary_paper_binary_rows"] = block(binary_part, names, with_systems=False)

    # pooled
    pooled = block(all_items, names)
    pooled["papers_passing"] = sum(1 for doi in DOIS if results["per_paper"][doi].get("verdict", {}).get("pass"))
    pooled["papers_scored"] = sum(1 for doi in DOIS if results["per_paper"][doi].get("n", 0) > 0)
    pooled["equal_weight_by_paper_mae_K"] = round(
        sum(results["per_paper"][d]["mae_K"] for d in DOIS) / len(DOIS), 4)
    pooled["equal_weight_by_paper_control_mae_K"] = round(
        sum(results["per_paper"][d]["control_linear_mae_K"] for d in DOIS) / len(DOIS), 4)
    pooled["note"] = "Pooled verdict is exploratory; the protocol's primary endpoint is per paper."
    results["pooled"] = pooled

    # eutectic / invariant temperatures
    eut_all = []
    max_eut_check = 0.0
    max_eut_sum = 0.0
    eut_pred_cache = {}
    for doi in DOIS:
        inp = inputs[doi]  # ambient (DTA) inputs; the pressure paper reports no eutectic records
        for e in ext[doi][4]:
            s = e["system"]
            ck = (doi, s)
            if ck not in eut_pred_cache:
                te = eutectic_T(s, inp)
                xs = {ik: math.exp(ln_xsat(te, inp[ik][0], inp[ik][1])) for ik in s}
                for ik in s:
                    max_eut_check = max(max_eut_check, abs(branch_T(xs[ik], inp[ik][0], inp[ik][1]) - te))
                max_eut_sum = max(max_eut_sum, abs(sum(xs.values()) - 1.0))
                eut_pred_cache[ck] = te
            it = dict(e)
            it["pred"] = eut_pred_cache[ck]
            it["ctrl"] = min(inp[ik][0] for ik in s)
            it["fo"] = it["pred"]
            eut_all.append(it)

    def eut_block(items):
        m = metrics(items)
        if not items:
            return m
        mc = mae(items, "ctrl")
        m["control_lowest_pure_mae_K"] = round(mc, 4)
        m["control_lowest_pure_bias_K"] = round(sum(it["ctrl"] - it["obs"] for it in items) / len(items), 4)
        m["verdict_exploratory"] = verdict(mae(items, "pred"), mc)
        m["n_systems"] = len(set((it["doi"], it["system"]) for it in items))
        return m

    eut_res = {"per_paper": {}, "pooled": eut_block(eut_all), "by_method": {}}
    for doi in DOIS:
        its = [it for it in eut_all if it["doi"] == doi]
        eut_res["per_paper"][doi] = eut_block(its)
        if its:
            per_sys = []
            for s in sorted(set(it["system"] for it in its), key=lambda z: system_name(z, names)):
                g = [it for it in its if it["system"] == s]
                per_sys.append({"system": system_name(s, names), "n_records": len(g),
                                "mae_K": round(mae(g, "pred"), 4),
                                "bias_K": round(sum(it["pred"] - it["obs"] for it in g) / len(g), 4),
                                "control_mae_K": round(mae(g, "ctrl"), 4)})
            eut_res["per_paper"][doi]["by_system"] = per_sys
    fam = {}
    for it in eut_all:
        fam.setdefault(it["family"], []).append(it)
    eut_res["by_method"] = {k: eut_block(v) for k, v in sorted(fam.items())}
    results["eutectic"] = eut_res

    # diagnostic: predicted first crystal vs unambiguous archive labels
    diag = {}
    tot = {"rows": 0, "unambiguous": 0, "agree": 0}
    for doi in DOIS:
        its = scored[doi]
        un = [it for it in its if it["label"] is not None]
        ag = sum(1 for it in un if it["label"] == it["who"])
        diag[doi] = {"rows": len(its), "unambiguous_labels": len(un), "agree": ag,
                     "agreement_fraction": round(ag / len(un), 4) if un else None}
        tot["rows"] += len(its)
        tot["unambiguous"] += len(un)
        tot["agree"] += ag
    tot["agreement_fraction"] = round(tot["agree"] / tot["unambiguous"], 4) if tot["unambiguous"] else None
    results["diagnostic_first_crystal"] = {"per_paper": diag, "pooled": tot,
                                           "note": "Diagnostic only; labels are not used for prediction."}

    results["verification"] = {
        "max_abs_closed_form_minus_bisection_liquidus_K": max_closed_vs_numeric,
        "max_abs_eutectic_branch_closed_form_minus_bisection_K": max_eut_check,
        "max_abs_eutectic_saturation_sum_minus_one": max_eut_sum,
        "liquidus_rows_checked": len(all_items),
    }
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, "results.json"), "w", encoding="utf-8") as fh:
        json.dump(results, fh, indent=1, sort_keys=False)
        fh.write("\n")


if __name__ == "__main__":
    main()
