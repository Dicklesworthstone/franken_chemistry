"""Carry checked recharge inventories into the same constant-flux bounds as the web calculator."""
from decimal import Decimal
from fractions import Fraction as F
from hashlib import sha256
from itertools import pairwise
import json
from math import ceil, floor, isfinite
from pathlib import Path
import re
import runpy
import subprocess
import sys

SOLVER = Path(__file__).resolve().parents[3] / "web/src/reheat-duty.ts"
KIND = runpy.run_path(str(Path(__file__).with_name("receiver.py")))["KIND"]
FIELDS = {"recipe_blake3", "capsule_id", "heating_source", "area_m2", "thickness_m", "cells", "k_W_mK",
          "resistance_before", "cp_J_kgK", "hot_K", "melt_fraction", "times_s", "step_s"}


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def decode_settings(raw, unique):
    """Keep decimal declarations exact across the shared float-based heating reader."""
    def checked_token(token):
        value = float(token)
        require(len(token) <= 100 and isfinite(value) and Decimal(token) == Decimal(str(value)),
                "use finite heating decimals which round-trip without changing their value")
        return value

    doc = json.loads(raw.decode("utf8"), object_pairs_hook=unique, parse_float=checked_token,
                     parse_constant=checked_token)
    require(isinstance(doc, dict), "supply a JSON object for heating settings or a previous answer")
    return doc


def read_settings(path, unique):
    if path is None:
        return None
    limit = 16 * 1024 * 1024 if path == "-" else 64 * 1024 * 1024
    if path == "-":
        raw = sys.stdin.buffer.read(limit + 1)
    else:
        with Path(path).open("rb") as source:
            raw = source.read(limit + 1)
    require(len(raw) <= limit, "use a file up to 64 MiB or stream an answer up to 16 MiB")
    return decode_settings(raw, unique)


def decimal(s, name):
    require(isinstance(s, str) and re.fullmatch(r"\d{1,12}(?:\.\d{1,12})?", s, flags=re.ASCII) and F(s) > 0,
            f"give positive {name} in W/m² with at most 12 digits on either side of the point")
    return F(s)


def number(x):
    """The heating document declares decimal properties, unlike binary64 model outputs."""
    require(type(x) in (int, float), "give numeric heating properties")
    value = F(str(x))
    require(0 <= value < 10**12 and 10**12 % value.denominator == 0,
            "use nonnegative heating settings with at most 12 digits on each side of the point")
    return value


def named(s):
    return isinstance(s, str) and s.strip() == s and s.isprintable() and 0 < len(s.encode("utf8")) <= 4096


def states(row, ceiling, onset):
    """Keep the outward-rounded Rust interval. Recovery has already been applied in that interval."""
    r = row["report"]
    selection = r["selected_realization"]
    if KIND[r["schema"]] == "recipe":
        require("selected_inventory" not in r, "unexpected weighed inventory on a recipe")
        mass = F(selection["final_mass_g"])
        full = r["thermal_inventory"]["selected_full_melting_capacity"]
        origin = "computed"
    else:
        require(KIND[r["schema"]] == "weighed-article" and "thermal_inventory" not in r,
                "expected a weighed article with one selected inventory")
        mass = F(selection["article_mass_g"])
        full = r["selected_inventory"]["full_melting"]
        origin = r["origin"]
    require(mass > 0 and named(row["source"]) and named(origin), "check the selected article mass, source and origin")
    shares = {s["name"]: F(s["melting_capacity_share"]) for s in r["binding"]["class_melting_shares"]}
    previous, limit = 0, r["coupled"]["controls"]["maximum_work"]
    require(type(limit) is int and 0 < limit <= 20_000_000, "check the declared cooling work allowance")
    for stage, inventory in zip(r["coupled"]["stages"], r["stage_capacities"], strict=True):
        used = stage["numerical_diagnostics"]["work_evaluations"]
        require(type(used) is int and previous < used <= limit, "check the cumulative work at each bath endpoint")
        previous = used
        temperature = F(stage["temperature_k"])
        require(0 < temperature < min(ceiling, onset), "every stage must start below the source ceiling and onset")
        recovery = sum(shares[c["name"]]*F(c["crystallized_fraction"]) for c in stage["classes"])
        available = inventory["next_melt_capacity"]["available_total"]
        lo, hi = F(available["lo"]), F(available["hi"])
        require(0 <= lo <= F(full["lo"])*recovery <= F(full["hi"])*recovery <= hi,
                "available heat must enclose both melting endpoints at the reported class recovery")
        state = dict(source=row["source"], origin=origin, count=row["count"], mass_g=str(mass),
                     initial_K=str(temperature), recovered_fraction=str(recovery), available_J=[str(lo), str(hi)])
        if "receiver" in stage:
            state["receiver"] = stage["receiver"]
        yield state


def articles(report):
    if KIND[report["schema"]] == "counted-article":
        return sorted(report["observations"], key=lambda r: r["source"])
    return [dict(report=report, count=1, source=report["selected_realization"]["source"])]


def retained_scan(report):
    """Keep the selected point if the scan, core share and escaping mass are tied."""
    selection = report["selected_realization"]
    if "melting_segment" in selection:
        heat = F(selection["melting_segment"]["enthalpy_j_per_g_core"])
        return heat, heat
    scan = report["melting_dsc"]["enthalpy"]["quantity"]
    return F(scan["lo"]), F(scan["hi"])


def scan_ranges(lo, hi, necessary, sufficient):
    """Partition a closed support. None in a threshold means it is unreachable."""
    def band(left, end):
        if left is None or left > hi or (end is not None and end <= max(lo, left)):
            return None
        inclusive = end is None or end > hi
        a, b = max(lo, left), hi if inclusive else end
        first, last = ceil(100*a), floor(100*b) if inclusive else ceil(100*b)-1
        # Show only decimal values inside the exact band. Never round across a strict tie.
        hundredths = ([f"{v//100}.{v%100:02d}" for v in (first, last)] if first <= last else None)
        return dict(lo=str(a), hi=str(b), hi_inclusive=inclusive, at_hundredths=hundredths)

    require(0 < lo <= hi and (sufficient is None or (necessary is not None and necessary <= sufficient)),
            "inconsistent melting heat thresholds")
    return dict(excluded=band(lo, necessary), unresolved=band(necessary, sufficient),
                sufficient=band(sufficient, None))


def per_core(raw, weight):
    """No amount of core enthalpy can replace a positive heat requirement at zero recovery."""
    if raw is None:
        return None
    threshold = F(raw)
    require(threshold >= 0, "invalid recovered heat threshold")
    if weight == 0:
        return None if threshold else F(0)
    return threshold / weight


def project_scan(report, stages):
    """Vary only full melting enthalpy. Cooling used a separate crystallization input."""
    rows = articles(report)
    lo, hi = retained_scan(rows[0]["report"])
    require(all(retained_scan(r["report"]) == (lo, hi) for r in rows), "need one common melting scan")
    for stage in stages:
        limits = {}
        for row, obs in zip(rows, stage["observations"], strict=True):
            require(obs["source"] == row["source"] and obs["count"] == row["count"], "different scan observation")
            core = F(row["report"]["selected_realization"]["core_mass_g"])
            weight = core * F(obs["recovered_fraction"])
            require(0 <= weight <= core, "invalid available melting share")
            bounds = [per_core(obs["heat_targets"][k], weight) for k in ("necessary_J", "sufficient_J")]
            limits[obs["source"]] = bounds
            obs["core_mass_g"] = str(core)
            obs["scan_targets"] = scan_ranges(lo, hi, *bounds)

        # Every article has to work at the same scan value. Counts do not pool their heat.
        common, binding = [], []
        for values in zip(*limits.values(), strict=True):
            maximum = None if None in values else max(values)
            common.append(maximum)
            binding.append([k for k, v in zip(limits, values, strict=True) if v == maximum])
        stage["scan_targets"] = dict(**scan_ranges(lo, hi, *common),
                                     necessary_set_by=binding[0], sufficient_set_by=binding[1])
    return dict(unit="J/g-core", retained=[str(lo), str(hi)],
                joint_selection="melting_segment" in rows[0]["report"]["selected_realization"],
                scope="Only the requested flux. Change just the shared full melting heat within its retained support. "
                      "Keep the selected mass, computed recovery, temperature and normalized heating chart fixed. "
                      "Each band includes its lower endpoint. A null band is empty. at_hundredths gives the first "
                      "and last included multiples of 0.01 J/g-core, or null if none. A null article threshold in J "
                      "means no finite recovered heat reaches that test. An unresolved band needs tighter heat "
                      "transfer bounds or a direct trial at the specified flux. No new observation or grant.")


def prepare(report, test, flux, step):
    """Called only after exposure.prepare_histories has checked the entire native report."""
    q = decimal(flux, "heat flux")
    increment = None if step is None else decimal(step, "controller step")
    ticks = q/increment if increment else F(0)
    require(ticks.denominator == 1 and ticks <= 10**12, "use 1 to 10^12 whole controller steps up to the request")
    recipe = KIND[report["schema"]] == "recipe"
    binding = "capsule_slot" if recipe else "weighing_record_blake3"
    require(test.keys() == FIELDS | {binding} and named(test["heating_source"]),
            "give only the corresponding single-layer heating inputs and their source")
    times = test["times_s"]
    require(type(test["cells"]) is int and 1 <= test["cells"] <= 1024 and number(test["step_s"]) > 0
            and isinstance(times, list) and 2 <= len(times) <= 10000 and number(times[0]) == 0
            and all(number(a) < number(b) for a, b in pairwise(times)),
            "use the heating schedule from zero through the requested duration in seconds")
    area, thickness, cp, k, resistance, ceiling = (number(test[key]) for key in
        ("area_m2", "thickness_m", "cp_J_kgK", "k_W_mK", "resistance_before", "hot_K"))
    require(min(area, thickness, k) > 0 and cp >= 50 and ceiling >= 100,
            "check area, depth in m, conductivity, heat capacity in J/(kg K) (minimum 50) and ceiling in K")
    require(isinstance(test["melt_fraction"], list) and 2 <= len(test["melt_fraction"]) <= 32,
            "use 2 to 32 chart knots")
    chart = [(number(t), number(f)) for t, f in test["melt_fraction"]]
    require(chart[0][1] == 0 and chart[-1][1] == 1
            and all(a < b and f <= g for (a, f), (b, g) in pairwise(chart)),
            "use 2 to 32 increasing temperatures and a continuous, nondecreasing fraction from 0 to 1")
    rows = articles(report)
    first = rows[0]["report"]["coupled"]
    require(chart[0][0] == F(first["thermal_body"]["melting_onset"]["quantity"]["lo"]),
            "start the chart at the exact melting onset")
    stages = first["stages"]
    labels = [s["label"] for s in stages]
    require(all(map(named, labels)) and len(set(labels)) == len(labels), "use distinct, named bath stages")
    size = len(rows)*len(stages)
    require(size <= 2048 and size*len(chart)*(4+2*ticks.numerator.bit_length()) <= 1000000,
            "reduce the number of articles, stages, chart segments or dial settings")
    histories = [states(r, ceiling, chart[0][0]) for r in rows]
    return dict(area_m2=str(area), depth_mm=str(1000*thickness), cp_J_kgK=str(cp), k_W_mK=str(k),
                resistance_m2K_W=str(resistance), ceiling_K=str(ceiling), duration_s=str(number(times[-1])),
                flux_W_m2=str(q), step_W_m2=None if increment is None else str(increment),
                chart=[[str(t), str(f)] for t, f in chart],
                stages=[dict(label=stage["label"], elapsed_s=stage["elapsed_s"], articles=list(items))
                        for stage, items in zip(stages, zip(*histories, strict=True), strict=True)])


def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("ascii")


def solve(report, test, flux, step, saved=None, *, original=None, scan_targets=False):
    request = prepare(report, test, flux, step)
    if scan_targets:
        request["scan_targets"] = True
    try:
        result = subprocess.run(["bun", str(SOLVER)], input=canonical(request), capture_output=True, timeout=120)
        if result.returncode:
            raise ValueError("heat-duty calculation failed")
        body = json.loads(result.stdout)
        require(len(body["stages"]) == len(request["stages"]), "missing duty stage")
        if scan_targets:
            body["scan"] = project_scan(report, body["stages"])
    except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as err:
        return dict(refusal="FCHEM-IO-BRIDGE", admitted=False, grants=[], reason=str(err),
                    repair="Check Bun and web/src/reheat-duty.ts in the same checkout. Try a shorter bath program.")
    answer = dict(calculation="reheat-duty", colour="Estimated", admitted=False, grants=[],
                  product_verdict="Indeterminate", source_schema=report["schema"],
                  sample_source=report["source"] if KIND[report["schema"]] == "counted-article" else None,
                  report_sha256=sha256(canonical(report if original is None else original)).hexdigest(), heating=test,
                  duty={k: v for k, v in request.items() if k not in ("stages", "chart")}, **body,
                  scope="Cover every listed article at a common constant inward flux. Each listed bath endpoint "
                        "starts a separate use at its computed uniform temperature. The source can adjust up to hot_K. "
                        "One uniform pad, fixed heating properties, insulated rear and sides. Only the recovered "
                        "inventory melts along the continuous linear segments. Heating properties are supplied "
                        "separately from the cooling model. No propagation of cooling solver error, additional "
                        "freezing, work or flow. "
                        "No inference between stages, across unlisted articles, or over further cycles.",
                  next_measurement="Check the initial profile, next melting curve, conductivity and contact resistance "
                                   "on these articles after the same rest. Measure heat flux and both faces during use.")
    if saved is not None and canonical(saved) != canonical(answer):
        return dict(refusal="FCHEM-GYM-WITNESS-SCOPE", admitted=False, grants=[],
                    reason="Different recharge, heating model, requested duty or calculated answer.",
                    repair="Use the original inputs and answer, or recompute for the changed duty.")
    return answer
