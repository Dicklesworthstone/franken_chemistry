"""Offline independent arithmetic checks. Optional private study replays never emit source rows."""

import argparse
import json
import resource
import subprocess
import sys
import time
from decimal import Decimal, localcontext
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "planning/tools"))
import check_research_suite as suite

sys.path.insert(0, str(HERE))
import route_allocation as heat
import test_route_comparison as device
import test_route_decision as decision
import test_route_pitch as timing
import test_route_reference as cycle
import test_route_window as vapor
from thermal_estimates import DomainError, check, report

FIX = "Restore the issued M/T/C doses and every comparison arm. Check the independent path before interpretation."
CODE = "FCHEM-RUNG-OUT-OF-DOMAIN"
ARMS = ("issued", "all_M", "all_T", "isolated")
TOL = 1e-9
# Invented cards for complete offline coverage. The real exposed study is replayed separately.
PARAMETERS = ((310, 14000), (322, 15000), (270, 20000))


def commands(data):
    check(
        isinstance(data, dict)
        and set(data) == {"unit", "slots", "arms"}
        and data["unit"] in ("g", "mg")
        and isinstance(data["slots"], dict)
        and isinstance(data["arms"], list)
        and all(isinstance(v, str) for v in data["arms"])
        and sorted(data["arms"]) == sorted(ARMS),
        "missing or repeated arm",
        FIX,
    )
    scale = 1000 if data["unit"] == "g" else 1
    masses = {k: heat.ledger.number(v) * scale for k, v in data["slots"].items()}
    check(masses == heat.inventory.COMMAND_MG, "different issued command", FIX)
    return [int(masses[k]) for k in ("A_menthol", "B_thymol", "A_carrier", "B_carrier")]


def lever(k, grams):
    # Rational calculation after rounding only the two exponential saturation values at 46 digits.
    m, t, c = grams
    M, T, C = (F("156.269"), F("150.221"), F("158.285"))
    n_m, n_t, n_c = m / M, t / T, c / C
    with localcontext() as ctx:
        ctx.prec = 46
        x, y = (
            F(((1 / Decimal(tm) - 1 / Decimal(k)) * hf / Decimal("8.31446261815324")).exp())
            for tm, hf in PARAMETERS[:2]
        )
    check(
        n_m / (n_m + n_t + n_c) < x < n_m / (n_m + n_c)
        and n_t / (n_m + n_t + n_c) < y < n_t / (n_t + n_c)
        and F(k) > 270,
        "invalid lever branch",
        FIX,
    )
    # Liquid C contributes equally to the terminal state and every initial allocation.
    base = (n_m * 14000 + n_t * 15000) / 100
    return base - n_c * 14000 * x / (1 - x) / 100, base - n_c * 15000 * y / (1 - y) / 100, base


def exercise(mg, stream):
    m, t, cm, ct = mg
    total = cm + ct
    masses = [F(x, 1000) for x in (m, t, total)]
    check(sum(masses) == 100 and total == 12946, "mass closure failed", FIX)
    cards = [heat.mw.Solid(heat.trial.MASS[i], *p) for i, p in enumerate(PARAMETERS, 1)]
    grams = list(map(float, masses))
    summary = {}
    digest = sha256()
    count = 0
    for temp in heat.trial.TEMPS:
        predicted = lever(str(temp), masses)
        actual = [heat.ideal_heat(cards, grams, temp, point) for point in heat.VERTICES]
        check(all(abs(q - float(p)) < TOL for q, p in zip(actual, predicted, strict=True)), "missing vertex", FIX)
        maximum = 0
        interior = []
        for i in range(total + 3):
            if i <= total:
                a, b = i, total - i
                count += 1
            else:
                a, b = ((4315, 4315), (cm, ct - 1000))[i - total - 1]
            c = total - a - b
            exact = (a * predicted[0] + b * predicted[1] + c * predicted[2]) / total
            numeric = heat.ideal_heat(cards, grams, temp, (a / total, b / total))
            residual = abs(numeric - float(exact))
            check(residual < TOL, "independent lever disagreement", FIX)
            item = [str(temp), a, b, c, str(exact), numeric, residual]
            encoded = heat.trial.encode(item).rstrip() + b"\n"
            digest.update(encoded)
            if stream is not None:
                stream.write(encoded)
            if c:
                interior.append(item)
            maximum = max(maximum, residual)
        summary[str(temp)] = {
            "vertices_J_active_g": actual,
            "edge_commands": total + 1,
            "interior": interior,
            "maximum_absolute_error_J_g": maximum,
        }
    check(count == 38841, "wrong edge denominator", FIX)
    return {
        "edge_commands": count,
        "interior_points": 6,
        "tolerance_J_g": TOL,
        "baths": summary,
        "records_sha256": digest.hexdigest(),
        "synthetic_Tm_K_and_fusion_J_mol": PARAMETERS,
    }


def expected(action, cause):
    try:
        stop = action()["stop"]
    except DomainError as exc:
        stop = exc.detail
    check(
        bool(stop and stop["refusal"] == CODE and stop["cause"] == cause and stop["fix"]),
        "missed control: " + cause,
        FIX,
    )
    return stop


def heat_paths():
    checks = {}
    packet = heat.support.illustration()
    checks["crystal"] = expected(
        lambda: decision.d.freeze(packet, decision.case(packet, "3:2")), "persistent competing phase"
    )
    req = cycle.cycle()
    req["paths"]["pooled"]["states"][1]["phase"] = "different"
    checks["pool"] = expected(lambda: cycle.r.freeze(req), "unsupported phase or incomplete equilibration")
    req = cycle.cycle()
    seg = req["paths"]["separate"]["scans"][1]
    seg["transitions"] = []
    seg["sensible_J_K"].pop()
    checks["peak"] = expected(lambda: cycle.r.freeze(req), "missing transition or different terminal branch")
    paths = {}
    for ref in ("275.15", "303.15"):
        req = cycle.cycle(ref)
        frozen = cycle.r.freeze(req)
        for k, value in frozen["forecasts"].items():
            # Evaluate the two state functions directly, with a 160 J jump in the separate path.
            delta = 20 * (F(k) - F(ref)) + 160 * (int(F(ref) > 290) - int(F(k) > 290))
            expected_heat = (300 + delta) / 100
            pred = value["delta_H_J_active_g"]
            check(
                F(pred["center"]) == expected_heat and pred["effects"] == {"@reference": "1/100"},
                "reference direction or baseline",
                FIX,
            )
            paths[ref + "/" + k] = str(expected_heat)
        check(
            all(not v["effects"] for v in frozen["differences_J_active_g"].values()),
            "shared reference did not cancel",
            FIX,
        )
    req, observed = vapor.nonideal()
    frozen = vapor.w.freeze(req)
    result = vapor.w.compare(req, frozen["commitment"], observed)
    check(
        not result["stop"] and max(abs(F(x)) for x in result["residual_J_active_g"]) < F(1, 10**8),
        "nonideal heat integral failed",
        FIX,
    )
    reversed_req = vapor.case(("T", "M"))
    forward = F(frozen["mean_J_active_g"][0])
    reverse = F(vapor.w.freeze(reversed_req)["mean_J_active_g"][1])
    check(0 < forward and abs(forward + reverse) < F(1, 10**12), "vapor sign reversal", FIX)
    req["headspace"]["rows"][0]["censored"] = True
    checks["censored"] = expected(lambda: vapor.w.freeze(req), "censored carrier response")
    training = timing.panel("train")
    clock = timing.p.freeze(timing.NONCE, training)
    opened = timing.panel("held")
    timed = timing.p.score(timing.NONCE, training, clock["commitment"], opened)
    check(
        len(timed["observed"]) == 2
        and all(F(v["heat_s"][0]) <= 9 <= F(v["heat_s"][1]) for v in timed["observed"].values()),
        "incorrect triangular half integral",
        FIX,
    )
    next(iter(opened.values()))["trace"]["activation_s"] = ["0", "0.01"]
    checks["cutoff"] = expected(
        lambda: timing.p.score(timing.NONCE, training, clock["commitment"], opened),
        "missing baseline or incomplete late trace",
    )
    next(iter(opened.values()))["trace"]["activation_s"] = ["-0.01", "0"]
    checks["timing"] = expected(
        lambda: timing.p.score(timing.NONCE, training, clock["commitment"], opened),
        "unsupported asynchronous power",
    )
    checks["hardware"] = expected(lambda: device.compare("background"), "unresolved actuation background")
    checks["vertex"] = expected(lambda: device.compare("loser"), "insufficient simultaneous gain")
    controls = device.compare("clear")
    check(controls["all_clear"] and len(controls["comparisons"]) == 24, "positive stack control failed", FIX)
    return {
        "rejections": checks,
        "reference_J_active_g": paths,
        "vapor_J_active_g": frozen["mean_J_active_g"],
        "thermal_residual_J_active_g": result["residual_J_active_g"],
        "held_half_heat_s": "9",
        "histories": ["warm_to_cold", "cold_to_warm"],
        "differential_work_J": "0",
        "stack_limits": controls["limiting"],
    }


def archives(directory):
    if directory is None:
        return DomainError(
            "local study files unavailable",
            "Use --study-dir with the original private clearing and transfer inputs.",
        ).detail
    results = {}
    for name in ("clearing", "clearing-transfer"):
        proc = subprocess.run(
            [sys.executable, "-IB", "-Werror", str(suite.REPLAYS[name])],
            check=False,
            cwd=directory,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            timeout=120,
        )
        check(
            proc.returncode == 0 and not proc.stderr and suite.check_output(name, proc.stdout) is None,
            "exposed study mismatch: " + name,
            FIX,
        )
        results[name] = sha256(proc.stdout).hexdigest()
    return results


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--commands", action="store_true", help="read the full command and arm list from standard input"
    )
    parser.add_argument("--ledger", type=Path, help="new path for all synthetic edge and interior checks")
    parser.add_argument("--study-dir", type=Path, help="optional local clearing and transfer workspace")
    args = parser.parse_args()
    data = {"slots": {k: str(v) for k, v in heat.inventory.COMMAND_MG.items()}, "unit": "mg", "arms": list(ARMS)}
    if args.commands:
        raw = sys.stdin.buffer.read(8193)
        check(len(raw) <= 8192, "oversized command", FIX)
        data = json.loads(raw, object_pairs_hook=heat.ledger.unique)
    mg = commands(data)
    check(
        mg
        == commands(
            {
                "unit": "g",
                "slots": {k: str(F(v, 1000)) for k, v in reversed(list(heat.inventory.COMMAND_MG.items()))},
                "arms": list(reversed(ARMS)),
            }
        ),
        "slot or unit mismatch",
        FIX,
    )
    inv = heat.inventory.inventory()
    if args.ledger is None:
        replay = exercise(mg, None)
    else:
        with args.ledger.open("xb") as ledger:
            replay = exercise(mg, ledger)
    diagnostics = heat_paths()
    studies = archives(args.study_dir)
    smoke = subprocess.run(
        [sys.executable, "-IB", "-Werror", str(HERE / "check_route_decision.py")],
        check=False,
        capture_output=True,
        stdin=subprocess.DEVNULL,
        timeout=200,
    )
    check(smoke.returncode == 0, "early decision failed", FIX)
    result = suite.read_report(smoke.stdout)
    check(
        result["passed"] == 14
        and result["disabled_veto_detected"]
        and result["admitted"] is False
        and not result["grants"],
        "unexpected decision receipt",
        FIX,
    )
    return report(
        scope="synthetic arithmetic and separate historical replay only",
        formulation_id=inv["formulation_id"],
        issued_reports_sha256=inv["reports_sha256"],
        route_ids={k: r["route_id"] for k, r in inv["issued"].items()},
        slot_mg=heat.inventory.COMMAND_MG,
        total_mg=sum(mg),
        cases=replay,
        diagnostics=diagnostics,
        exposed_reports=studies,
        decision_sha256=sha256(smoke.stdout).hexdigest(),
        decision_cases=result["passed"],
        decision_receipt=result,
        measured_heat=DomainError("independent experiments pending", vapor.w.THERMAL).detail,
    )


if __name__ == "__main__":
    start = time.monotonic()
    status = 2
    try:
        heat.trial.run(run)
        status = 0
    finally:
        print(
            json.dumps(
                {
                    "elapsed_s": round(time.monotonic() - start, 3),
                    "exit_status": status,
                    "peak_process_bytes": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
                    * (1 if sys.platform == "darwin" else 1024),
                }
            ),
            file=sys.stderr,
        )
