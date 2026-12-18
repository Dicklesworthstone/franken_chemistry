"""Offline early decision acceptance. Machine evidence on stdout, run costs on stderr."""

import json
import resource
import sys
import time
from fractions import Fraction as F
from itertools import pairwise
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_selection as s
import test_route_selection as fixture

CODE = "FCHEM-RUNG-OUT-OF-DOMAIN"
# Expected effects are specified independently of the decision predicates.
EXPECTED = {
    "crystal": ("no-build", "persistent competing phase"),
    "no_load": ("unresolved", "missing application load"),
    "exposed": ("refused", "unassigned or missing pitch"),
    "mass_change": ("refused", "changed device, blank, mass, time or differential work"),
    "swapped": ("refused", "wrong bath, arm, preparation or lot"),
    "missing": ("refused", "missing or extra device"),
    "loser": ("no-build", "insufficient simultaneous gain"),
    "late": ("unresolved", "terminal state or heat nonclosure"),
    "solid": ("no-build", "terminal state or heat nonclosure"),
    "background": ("unresolved", "unresolved actuation background"),
    "short": ("no-build", "insufficient simultaneous gain"),
    "near": ("research-candidate", None),
    "reordered": ("research-candidate", None),
    "converted": ("research-candidate", None),
}


def check(condition, msg):
    if not condition:
        raise AssertionError(msg)


def matches(case, decision, stop):
    outcome, reason = EXPECTED[case]
    if outcome != decision:
        return False
    if reason is None:
        return stop is None
    return bool(stop and stop.get("refusal") == CODE and stop.get("cause") == reason and stop.get("fix"))


def challenge(case, req, lock, ledger=None):
    if case in ("crystal", "no_load"):
        return s.freeze(fixture.request(case))
    if case == "exposed":
        data = fixture.request()
        data["timing"]["training"].update(fixture.timing.panel("held"))
        return s.freeze(data)
    released = fixture.release(req, lock, "near" if case in ("converted", "reordered") else case)
    records = released["performance"]
    first, second, *_ = sorted(records)
    if case == "mass_change":
        records[first]["trace"]["active_g"] = ["99"] * 2
    elif case == "swapped":
        records[first], records[second] = records[second], records[first]
    elif case == "missing":
        records.pop(first)
    elif case == "reordered":
        for k, v in released.items():
            released[k] = dict(reversed(list(v.items())))
    elif case == "converted":
        for record in records.values():
            raw = record["trace"]
            # Encode the same raw samples as ms and mW and convert exactly at ingress.
            milli = [[F(x) * 1000 for x in row] for row in raw["samples_s_W_W"]]
            # Independently integrate differential mW × ms. These fixtures have zero baseline.
            energy_J = (
                sum(
                    (t2 - t1) * (p1 - q1 + p2 - q2)
                    for (t1, p1, q1), (t2, p2, q2) in pairwise(milli)
                    if 0 <= t1 < t2 <= 60000
                )
                / 2000000
            )
            raw["samples_s_W_W"] = [[str(x / 1000) for x in row] for row in milli]
            window = s.panel.trace.integrate(raw)["windows"]["60"]
            check(window["corrected_heat_J"] == [str(energy_J)] * 2, "milliunit integration")

    if ledger is not None:
        ledger.update(
            submitted_devices=len(records),
            submitted_timing=len(released["timing"]),
            submitted_splits=len(released["splits"]),
            release_sha256=s.digest(released),
        )
    return s.decide(req, lock["commitment"], released)


def run():
    req = fixture.request()
    lock = s.freeze(req)
    inventory = s.split.heat.inventory.inventory()
    check(
        [F(inventory[k]) for k in ("menthol_g", "thymol_g", "total_carrier_g")]
        == [F("51.412"), F("35.642"), F("12.946")],
        "issued masses",
    )
    check(sum(r["attempted"] for r in lock["phase"].values()) == 288, "screen count")
    check(sum(len(r["traces"]) for r in req["screens"].values()) == 54, "vertex count")
    check(len(lock["timing"]["features"]) == 4, "timing training count")
    cases = {}
    for case in EXPECTED:
        ledger = {"submitted_devices": 0, "submitted_timing": 0, "submitted_splits": 0, "release_sha256": None}
        try:
            out = challenge(case, req, lock, ledger)
        except s.DomainError as exc:
            out = dict(exc.detail, decision="refused", stop=exc.detail)
        check(out["colour"] == "Estimated" and out["admitted"] is False and out["grants"] == [], case)
        stop = out["stop"]
        check(matches(case, out["decision"], stop), (case, out["decision"], stop))
        if case not in ("crystal", "no_load") and EXPECTED[case][0] != "refused":
            check(out["performance"]["receipt"]["independent_reuse"] is False, case)
            panel = out["performance"]
            check(
                panel["attempted"] == panel["observed"] == 81
                and len(panel["counts"]) == 27
                and all(v == {"attempted": 3, "observed": 3} for v in panel["counts"].values()),
                case,
            )
            check(len(out["splits"]) == 3 and len(out["timing"]["observed"]) == 2, case)
            if case == "loser":
                check(
                    all(F(g["diagnostics"]["D_60_J_active_g"][0]) > 0 for g in panel["groups"].values())
                    and all(v["controls"] == ["all_M"] for v in panel["limiting"].values()),
                    case,
                )
            if case in ("short", "near"):
                # 3 complete blocks, exponent 11, pilot variance bound 32/775.
                excess = F((144 if case == "short" else 145) - 60, 130) - F(1, 10)
                check((excess**2 > F(22 * 32, 3 * 775)) == (case == "near"), case)
                check(F(panel["comparisons"]["281.15/issued"]["mean_J_g"]) == excess + F(1, 10), case)
        panel = out.get("performance", {})
        if "release_sha256" in out:
            check(out["release_sha256"] == ledger["release_sha256"], "release identity")
        check(ledger["submitted_devices"] == (0 if case in ("crystal", "no_load", "exposed")
                                             else 80 if case == "missing" else 81), "device denominator")
        cases[case] = {
            **ledger,
            "observed_devices": panel.get("observed", 0),
            "scored_comparisons": len(panel.get("comparisons", {})),
            "decision": out["decision"],
            "refusal": stop["refusal"] if stop else None,
            "cause": stop["cause"] if stop else None,
            "fix": stop["fix"] if stop else None,
            "sha256": s.digest(out),
        }
    check(cases["near"] == cases["reordered"] == cases["converted"], "representation change")
    # Deliberately disable ONE veto during a negative-control run only. The ledger must catch it.
    original = s.panel.diagnostic

    def disabled(*args):
        return dict(original(*args), blank_compatible=True)

    with patch.object(s.panel, "diagnostic", disabled):
        mutant = challenge("background", req, lock)
    check(
        mutant["decision"] == "research-candidate"
        and not matches("background", mutant["decision"], mutant["stop"]),
        "undetected disabled veto",
    )
    return s.report(
        scope="offline synthetic acceptance only",
        origin="synthetic",
        rights="generated fixtures only",
        issued_reports_sha256=inventory["reports_sha256"],
        commitment=lock["commitment"],
        thresholds={k: lock["performance"]["design"][k] for k in (
            "family_size", "risk", "power", "margin_J_g", "scheduled_blocks", "pilot_blocks", "load_J"
        )},
        screen_units=288,
        control_traces=54,
        held_splits=3,
        timing_train=4,
        timing_held=2,
        performance_devices=81,
        comparisons=27,
        cases=cases,
        disabled_veto_detected=True,
        passed=len(cases),
        physical_use=lock["physical_use"],
    )


if __name__ == "__main__":
    start = time.monotonic()
    status = 1
    try:
        check(len(sys.argv) == 1, "no arguments expected")
        print(json.dumps(run(), sort_keys=True, separators=(",", ":")))
        status = 0
    finally:
        rss = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
        print(
            json.dumps(
                {
                    "elapsed_s": round(time.monotonic() - start, 3),
                    "peak_process_bytes": rss if sys.platform == "darwin" else rss * 1024,
                    "exit_status": status,
                }
            ),
            file=sys.stderr,
        )
