"""Cold-bath screen, separate split forecast and synthetic reveal. See ROUTE_DECISION.md."""

import json
import sys
from fractions import Fraction as F
from functools import partial
from hashlib import sha256
from hmac import compare_digest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_allocation as heat
import route_endpoint as endpoint
import route_history as history
import route_power as power
import route_stack as stack
import route_trace as trace
from thermal_estimates import DomainError, check, report

BATH, STRESS = "281.15", "0.01"
HOLD = (
    "Reserve a new unseeded split with an independent blank. Supply its trace only after witnessing the forecast."
)
CLOSE = "Check phase, charge, actuator work and wall corrections before repeating the held comparison."
SPLIT = "Weigh the two issued carrier doses with bounded transfers and the same total C."
FIELDS = {"nonce", "screen", "controls", "traces", "carrier_readings"}


def freeze(packet, request, *, bath=BATH):
    return _prepare(packet, request, bath=bath)[0]


def _prepare(packet, request, *, bath):
    """Prepare the public record and a scorer valid only in this invocation."""
    check(isinstance(request, dict) and set(request) == FIELDS, "unexpected data before forecast", HOLD)
    plan = history.schedule(bath, request["nonce"])
    data = request["screen"]
    out = report(
        scope="synthetic early decision",
        phase=None,
        forecast=None,
        decision_to_test=None,
        stop=None,
        physical_use=DomainError("no measured load or independent release", power.LOAD + " " + stack.NOGO).detail,
    )
    if data is None:
        return dict(out, stop=DomainError("missing two-history screen", endpoint.FIX).detail), None
    assessment = endpoint._assess(packet, plan, STRESS, data)
    phase, histories = assessment
    check(phase["origin"] == "synthetic", "this rehearsal accepts synthetic data only", HOLD)
    out["phase"] = phase
    if phase["single_liquid"] == "rejected":
        return dict(out, stop=DomainError("persistent competing phase", history.ASSAY).detail), None
    if phase["heat_cancellation"] != "conditional" or phase["single_liquid"] != "no_detection_within_limits":
        return dict(out, stop=DomainError("inconclusive phase or mass closure", endpoint.FIX).detail), None
    if any(request[k] is None for k in ("traces", "controls", "carrier_readings")):
        return dict(out, stop=DomainError("missing vertex or split weighing", trace.TRACE + " " + SPLIT).detail), None

    controls = request["traces"]
    result = endpoint._from_traces(packet, plan, STRESS, data, request["controls"], controls, assessment)
    total = F(packet["inventory"]["total_carrier_g"])
    positions = heat.weighed_targets(request["carrier_readings"], total)
    nominal = heat.issued(packet)
    check(
        all(a + b == 1 and abs(a - nominal[0]) * total <= endpoint.MASS_MARGIN for a, b in positions),
        "not the issued split",
        SPLIT,
    )
    model = result["issued"]
    # from_traces disallows additional gain. Each vertex bound already includes its work and wall allowance.
    intervals = {
        heat.point(p): tuple(map(F, v))
        for p, v in zip(model["supported_triangle"], model["anchor_q_J_g"], strict=True)
    }
    limits = [
        a * intervals[1, 0][s] + b * intervals[0, 1][s] + (1 - a - b) * intervals[0, 0][s]
        for a, b in positions
        for s in (0, 1)
    ]
    register = stack.schedule(bath, request["nonce"])
    hidden = {
        k: history.digest([request["nonce"], bath, "fresh-split", k])[:24]
        for k in ("device", "blank", "preparation")
    }
    used = (
        set(plan["private"]["key"])
        | set(register["private"])
        | {r["blank"] for r in register["private"].values()}
    )
    used.update(v["blank"] for v in controls.values())
    used.update(v["preparation"] for v in data["history"]["records"])
    check(len(set(hidden.values())) == 3 and used.isdisjoint(hidden.values()), "reused target or blank", HOLD)
    forecast = report(
        scope="conditional terminal split enthalpy per active gram",
        resolution_J_g=str(history.WIDTH["heat_J_g"]),
        pressure_kPa=101,
        bath_K=bath,
        support_sha256=phase["support_sha256"],
        inputs_sha256=history.digest(request),
        algorithm_sha256={
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (__file__, heat.__file__, endpoint.__file__, history.__file__, trace.__file__)
        },
        register_sha256=register["commitment"],
        reserved_pitch=register["policy"]["reserved"],
        hardware=next(iter(controls.values()))["hardware"],
        held=hidden,
        locations=[trace.strings(p) for p in positions],
        vertices_J_g=[trace.strings(intervals[p]) for p in heat.VERTICES],
        q_J_g=trace.strings([min(limits), max(limits)]),
    )
    frozen = dict(
        out,
        forecast=forecast,
        commitment=history.digest(forecast),
        decision_to_test=report(scope="synthetic only", next="independent issued split", rate="sealed"),
    )
    return frozen, partial(_score, packet, plan["private"], histories, frozen)


def compare(packet, request, commitment, release, *, bath=BATH):
    _, score = _prepare(packet, request, bath=bath)
    check(score is not None, "unavailable or changed forecast", HOLD)
    return score(request, commitment, release)


def _score(packet, proto, prior, frozen, request, commitment, release):
    f = frozen["forecast"]
    check(
        isinstance(commitment, str) and commitment.isascii()
        and compare_digest(commitment, frozen["commitment"])
        and compare_digest(commitment, history.digest(f))
        and compare_digest(history.digest(request), f["inputs_sha256"]),
        "unavailable or changed forecast",
        HOLD,
    )
    check(
        isinstance(release, dict)
        and set(release) == {"trace", "initial", "history", "origin"}
        and release["origin"] == "synthetic",
        "wrong release",
        HOLD,
    )
    row = release["history"]
    uid = f["held"]["device"]
    record = release["trace"]
    integrated = trace.integrate(record)
    endpoint.matched_apparatus([*request["traces"].values(), record])
    screen = request["screen"]["history"]["records"]
    check(
        isinstance(row, dict)
        and row.get("unit") == uid
        and row.get("preparation") == f["held"]["preparation"]
        and row.get("lot") == screen[0]["lot"]
        and record["device"] == uid
        and record["blank"] == f["held"]["blank"]
        and record["hardware"] == f["hardware"]
        and all(abs(F(x) - 100) <= endpoint.MASS_MARGIN for x in record["active_g"])
        and record["origin"] == "synthetic",
        "unmatched release identities or conditions",
        HOLD,
    )
    bath = proto["bath_K"]
    label = {"arm": "issued", "history": "warm_to_cold", "control": "unseeded"}
    measured = history.timeline(row, label, proto)
    check(
        measured["phase"] == "below_detection" and "endpoint" in measured, "held state unsupported", history.ASSAY
    )
    region = endpoint.region_for(packet, bath, STRESS)
    entry = endpoint.initial_check(release["initial"], uid, label, proto, region, 0)
    endpoint.terminal_check(measured, entry)
    endpoint.check_terminal_join(uid, integrated, release["initial"], measured["endpoint"])
    fields = history.WIDTH.keys() - {"heat_J_g"}
    # The comparison uses exactly the timelines that produced the checked forecast.
    observations = [measured["endpoint"], *(prior["timelines"][r["unit"]]["endpoint"] for r in screen)]
    history.check_span(
        [{k: tuple(map(F, v[k])) for k in fields} for v in observations],
        [uid, *(r["unit"] for r in screen)],
        fields,
    )
    entries = [entry]
    for code, identity in proto["key"].items():
        if identity["control"] == "unseeded":
            entries.append(
                endpoint.initial_check(request["screen"]["initial"][code], code, identity, proto, region, 0)
            )
    endpoint.matched(entries)
    terminal = integrated["windows"]["terminal"]
    observed = tuple(map(F, terminal["delta_H_J_per_active_g"]))
    predicted = tuple(map(F, f["q_J_g"]))
    residual = stack.difference(observed, predicted)
    compatible = residual[0] <= 0 <= residual[1]
    stop = None
    if not compatible:
        stop = DomainError("terminal nonclosure", CLOSE).detail
    elif residual[1] - residual[0] > F(f["resolution_J_g"]):
        stop = DomainError("insufficient resolution", trace.BUDGET).detail
    return report(
        scope="synthetic split comparison only",
        commitment=commitment,
        release_sha256=history.digest(release),
        observed_J_g=trace.strings(observed),
        predicted_J_g=f["q_J_g"],
        residual_J_g=trace.strings(residual),
        compatible=compatible,
        stop=stop,
        decision_to_test=report(
            scope="conditional rehearsal only",
            next="load_and_pilot" if stop is None else "repeat_assays",
            rate="sealed",
        ),
        physical_use=frozen["physical_use"],
    )


def main():
    raw = sys.stdin.buffer.read(2097153)
    check(len(raw) <= 2097152 and len(sys.argv) == 1, "expected private input under 2 MiB", HOLD)
    try:
        data = json.loads(raw, object_pairs_hook=history.ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid decision request", HOLD) from exc
    check(isinstance(data, dict), "missing decision inputs", HOLD)
    packet = endpoint.support.replay()
    if set(data) == {"request", "commitment", "release"}:
        return compare(packet, **data)
    return freeze(packet, data)


if __name__ == "__main__":
    trial.run(main)
