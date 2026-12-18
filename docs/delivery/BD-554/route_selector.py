"""Exact finite experiment selection on the FW-53 design-space interface."""

import sys
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import fixture_schema as schema
import route_baseline as io
import route_observables as obs
from route_observables import custody
from thermal_estimates import DomainError, check, report

SPACE = schema.load_json(HERE.parent / "FW-53/schemas/experiment_design_space.v1.schema.json")
FIX = "Specify matched assays, independent costs, time, loss priorities and joint calibration bounds."
UNRESOLVED = "Resolve the stated opposing pair with a new contrast or a narrower supported uncertainty set."


def example():
    costs = {
        "binary": 1,
        "line": 2,
        "trace": 4,
        "off_axis": 2,
        "phase": 5,
        "temperature": 4,
        "zero": 1,
        "heat": 2,
        "early": 3,
    }
    return {
        "budget": 8,
        "wall_s": 3600,
        "batch": 9,
        "prices": {k: [v, 60] for k, v in costs.items()},
        "loss": {"phase": 4, "heat": 2, "early": 1},
    }


def space(rows, request):
    check(
        isinstance(request, dict)
        and set(request) == {"budget", "wall_s", "batch", "prices", "loss"}
        and type(request["budget"]) is int
        and 0 <= request["budget"] <= 10**9
        and type(request["wall_s"]) is int
        and 0 < request["wall_s"] <= 3600
        and type(request["batch"]) is int
        and 1 <= request["batch"] <= 16
        and isinstance(request["prices"], dict)
        and set(request["prices"]) <= set(rows)
        and len(rows) <= 10,
        "invalid catalog or resource limit",
        FIX,
    )
    assays = []
    unavailable = []
    for name in sorted(rows):
        cost = request["prices"].get(name)
        if cost is None:
            unavailable.append(name)
            continue
        check(
            isinstance(cost, list)
            and len(cost) == 2
            and all(type(v) is int and v > 0 for v in cost)
            and cost[1] <= 3600,
            "missing cost or elapsed time",
            FIX,
        )
        assays.append({"assay_id": name, "cost": cost[0], "wall_s": cost[1], "observables": [name]})
    if not assays or not request["budget"]:
        return None, unavailable
    data = {
        "schema": "fchem.oed.design-space.v1",
        "space_id": "BD-554-synthetic",
        "factors": [
            {"name": "assay_id", "unit": "1", "kind": "discrete", "values": [a["assay_id"] for a in assays]}
        ],
        "assays": assays,
        "cost_budget": request["budget"],
        "wall_budget_s": request["wall_s"],
        "max_batch_size": request["batch"],
    }
    check(not list(schema.field_errors(SPACE, data, "design_space")), "invalid FW-53 design space", FIX)
    return data, unavailable


def freeze(matrix, request):
    check(
        isinstance(matrix, dict)
        and matrix.get("origin") == "synthetic"
        and custody.matches(
            matrix.get("commitment"), custody.digest({k: v for k, v in matrix.items() if k != "commitment"})
        ),
        "changed observation table",
        FIX,
    )
    rows = matrix["rows"]
    decisions = matrix["actions"]
    check(
        2 <= len(decisions) <= 16 and matrix["opposite"] == obs.pairs(decisions), "incomplete decision pairs", FIX
    )
    plan, missing = space(rows, request)
    loss = request["loss"]
    check(
        isinstance(loss, dict)
        and all(set(v) == set(loss) for v in decisions.values())
        and all(type(v) is int and v > 0 for v in loss.values()),
        "missing decision losses",
        FIX,
    )
    check(
        all(
            set(r["prediction"]) == set(decisions) and F(r["individual"]) >= 0 and r["support"] and r["unit"]
            for r in rows.values()
        ),
        "incomplete measurement support",
        FIX,
    )
    choices = {} if plan is None else {a["assay_id"]: a for a in plan["assays"]}
    alternatives = matrix["opposite"]
    tested = 0
    winners = []
    key = None
    trace = []
    skipped = 0
    for size in range(1 + min(request["batch"], len(choices))):
        for ids in combinations(sorted(choices), size):
            cost = sum(choices[i]["cost"] for i in ids)
            duration = sum(choices[i]["wall_s"] for i in ids)
            if cost > request["budget"] or duration > request["wall_s"]:
                skipped += 1
                continue
            selected = [rows[i] for i in ids]
            unresolved = []
            solved = {}
            for pair in alternatives:
                identity = (pair["left"], pair["right"])
                if identity not in solved:
                    solved[identity] = obs.joint(selected, *identity)
                if solved[identity] is not None:
                    unresolved.append({**pair, "offset_difference": solved[identity]})
            worst = max((loss[p["decision"]] for p in unresolved), default=0)
            rank = (worst, len(unresolved), cost)
            tested += 1
            trace.append([ids, rank])
            if key is None or rank < key:
                winners = []
                key = rank
            if rank == key:
                winners.append({"assays": list(ids), "cost": cost, "wall_s": duration, "survivors": unresolved})
    result = report(
        scope="worst single decision loss over declared synthetic alternatives",
        origin="synthetic",
        decision="no-build",
        selection_only=True,
        design_space=plan,
        missing_prices=missing,
        loss=loss.copy(),
        request_sha256=custody.digest(request),
        matrix_sha256=matrix["commitment"],
        tie_order=["worst_loss", "surviving_pairs", "cost"],
        enumerated=tested,
        over_limit=skipped,
        ranking_sha256=custody.digest(trace),
        empty_loss=trace[0][1][0],
        worst_loss=key[0],
        minimum_separating_cost=key[2] if not key[0] else None,
        optima=winners,
        observations={i: rows[i] for i in sorted({v for w in winners for v in w["assays"]})},
        stop=DomainError("opposite actions remain feasible", UNRESOLVED).detail if key[0] else None,
        physical_use=DomainError("no authorized physical experiment", custody.ACTION).detail,
    )
    return dict(result, commitment=custody.digest(result))


def verify(matrix, request, commitment):
    result = freeze(matrix, request)
    custody.require(custody.matches(commitment, result["commitment"]), custody.CHANGE, "changed design lock")
    return result


def main():
    req = example() if sys.argv[1:] == ["--example"] else io.read()
    return freeze(obs.catalog(), req)


if __name__ == "__main__":
    obs.twins.trial.run(main)
