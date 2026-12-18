"""Translate a replayed early decision into a bounded synthetic observation request."""

import sys
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_selection as selection
import route_selector as selector
from route_selector import custody, obs
from thermal_estimates import DomainError, check, report

FIX = "Reproduce the early decision with its own held cohort. Supply independent supported costs and limits."
# Coordinates are illustrative opposing states. A diagnostic does not clear a failed control.
QUESTIONS = {
    "excess": (
        "g",
        "Residual starting crystal after the prescribed hold",
        "0",
        "1",
        "0.1",
        "repeat bed assay",
        "stop depleted bed",
    ),
    "liquid": (
        "g",
        "Persistent final solid after two histories",
        "0.5",
        "0",
        "0.05",
        "repeat independent phase assay",
        "reject single liquid",
    ),
    "heat": (
        "J/active_g",
        "Terminal split residual relative to frozen vertices",
        "0.2",
        "0",
        "0.02",
        "repeat energy comparison",
        "investigate nonclosure",
    ),
    "early": (
        "J/device_g",
        "60 s paired gain above the required margin",
        "-0.1",
        "0.3",
        "0.05",
        "repeat matched load comparison",
        "stop for insufficient gain",
    ),
    "transport": (
        "1",
        "Half-pitch time divided by coarse time, after actuator delay",
        "1",
        "0.25",
        "0.05",
        "test diffusion scaling",
        "retain wall alternative",
    ),
}
UNMET = "Restore the missing load, state and instrument evidence before interpreting a resolving design."


def reasons(result):
    if result["decision"] == "no-build":
        return []
    stop = result["stop"]
    if stop is None:
        return ["transport"] if result["timing"]["unresolved"] else []
    cause = stop["cause"]
    if cause == "missing application load":
        return []
    if cause == "inconclusive phase or mass closure":
        if any(phase and set(phase["failure_details"]) == {"timelines"} for phase in result["phase"].values()):
            return ["liquid"]
        return ["excess", "liquid"]
    if cause == "missing two-history screen":
        return ["excess", "liquid"]
    if cause in (
        "missing vertex or split weighing",
        "terminal nonclosure",
        "insufficient resolution",
        "terminal control transfer failed",
        "terminal state or heat nonclosure",
    ):
        return ["heat"]
    if cause in ("unresolved actuation background", "incomplete paired panel"):
        return ["early"]
    return []


def alternatives(key):
    unit, support, bad, good, radius, yes, no = QUESTIONS[key]
    signal = {"failure": bad, "supported": good}
    shared = {"calibration": str(abs(F(good) - F(bad)) * F(3, 4))}
    rows = {
        "reading": obs.row(unit, support, signal, radius, shared),
        "reference": obs.row(
            unit, "Known reference at the same calibration", dict.fromkeys(signal, 0), radius, shared
        ),
        "direct": obs.row(unit, "Independent resolved " + support, signal, radius),
        "simulation": obs.row(
            unit, "Unqualified microscopic proxy without a directional contrast", dict.fromkeys(signal, 0), radius
        ),
    }
    actions = {"failure": {key: no}, "supported": {key: yes}}
    matrix = report(
        origin="synthetic",
        scope="opposing control hypotheses",
        actions=actions,
        opposite=obs.pairs(actions),
        rows=rows,
    )
    return dict(matrix, commitment=custody.digest(matrix))


def choose(key, resources):
    matrix = alternatives(key)
    check(
        isinstance(resources, dict) and set(resources) == {"budget", "batch", "wall_s", "prices"},
        "invalid resources",
        FIX,
    )
    frozen = selector.freeze(matrix, dict(resources, loss={key: 1}))
    rows = matrix["rows"]
    pair = matrix["opposite"][0]
    limits = obs.diagnose(rows, [pair])[0]
    gap = abs(F(rows["reading"]["prediction"]["failure"]) - F(rows["reading"]["prediction"]["supported"]))
    return {
        "question": key,
        "opposing": matrix["actions"],
        "observation_table": rows,
        "discrimination": limits,
        "equal_individual_error_for_pair_strictly_below": str(gap / 4),
        "selection": frozen,
        "simulation_recommended": False,
    }


def proposal(result, resources):
    check(
        isinstance(resources, dict) and set(resources) == {"budget", "batch", "wall_s", "prices"},
        "invalid resources",
        FIX,
    )
    selector.space(alternatives("early")["rows"], dict(resources, loss={"early": 1}))
    topics = reasons(result)
    # Multiple failed preconditions are sequential. Never promise the same budget twice.
    target = topics[0] if topics else None
    requested = choose(target, resources) if target else None
    prior = result["stop"]
    if result["decision"] == "no-build":
        status = "negative"
    elif target:
        status = "unresolved" if requested["selection"]["stop"] else "conditional design"
    elif prior:
        status = "missing prerequisite"
    else:
        status = "no opposing pair in catalog"
    out = report(
        scope="synthetic research request only",
        decision=result["decision"],
        source_stop=prior,
        source_sha256=custody.digest(result),
        resources_sha256=custody.digest(resources),
        status=status,
        design=requested,
        deferred=topics[1:],
        physical_spend_authorized=False,
        physical_use=DomainError("pending physical inputs", prior["fix"] if prior else UNMET).detail,
    )
    return dict(out, commitment=custody.digest(out))


def replay(data):
    check(
        isinstance(data, dict)
        and set(data) in ({"request", "resources"}, {"request", "resources", "commitment", "release"}),
        "unknown decision packet",
        FIX,
    )
    if "release" in data:
        result = selection.decide(data["request"], data["commitment"], data["release"])
    else:
        result = selection.freeze(data["request"])
        check(result["stop"] is not None, "held panel still sealed", FIX)
    return proposal(result, data["resources"])


def example():
    return {
        "budget": 2,
        "batch": 2,
        "wall_s": 120,
        "prices": {"reading": [1, 60], "reference": [1, 60], "direct": [3, 60], "simulation": [8, 120]},
    }


def main():
    if sys.argv[1:] == ["--example"]:
        import test_route_selection as fixture

        req = fixture.request()
        lock = selection.freeze(req)
        return replay(
            {
                "request": req,
                "resources": example(),
                "commitment": lock["commitment"],
                "release": fixture.release(req, lock, "background"),
            }
        )
    return replay(selector.io.read())


if __name__ == "__main__":
    selection.split.trial.run(main)
