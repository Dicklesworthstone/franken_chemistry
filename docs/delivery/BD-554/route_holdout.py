"""Unsigned synthetic workflow from a matched-reference design through two locked scorers."""

import sys
from copy import deepcopy
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_handoff as h
import route_next as n
import route_transport as tr
from route_handoff import b, c, scoring
from thermal_estimates import check, report


def selection(resources):
    # Independently enumerate the four assays, including infeasible subsets. Intersect allowed
    # differences of the *same* calibration coordinate under the two hypotheses.
    info = n.choose("early", resources)
    result = info["selection"]
    check(not result["missing_prices"], "unpriced assay in exhaustive comparison", n.FIX)
    rows = info["observation_table"]
    scores = {}
    for mask in product((False, True), repeat=len(rows)):
        keys = tuple(sorted(k for k, used in zip(rows, mask, strict=True) if used))
        price = sum(resources["prices"][k][0] for k in keys)
        duration = sum(resources["prices"][k][1] for k in keys)
        if price > resources["budget"] or duration > resources["wall_s"] or len(keys) > resources["batch"]:
            continue
        lo, hi = F(-2), F(2)
        for k in keys:
            row = rows[k]
            gap = F(row["prediction"]["supported"]) - F(row["prediction"]["failure"])
            radius = 2 * F(row["individual"])
            w = F(row["shared"].get("calibration", "0"))
            if w:
                lo = max(lo, (gap - radius) / w)
                hi = min(hi, (gap + radius) / w)
            elif abs(gap) > radius:
                lo, hi = 1, 0
        scores[keys] = (int(lo <= hi), price)
    winners = sorted(k for k, v in scores.items() if v == min(scores.values()))
    check(
        len(scores) == result["enumerated"]
        and winners == sorted(tuple(v["assays"]) for v in result["optima"])
        and min(scores.values())[0] == result["worst_loss"],
        "selector mismatch",
        n.FIX,
    )
    return info


def independent(data, result):
    # Group the original answers by the identity in the frozen assignment, not the scorer ledger.
    frozen = data["forecast"]
    checks = 0
    for stratum, targets in result["public"]["strata"].items():
        for endpoint, methods in targets.items():
            for method, public in methods.items():
                scores = {}
                paired = {}
                attempted = 0
                for row in data["outcomes"]:
                    meta = frozen["events"][row["event"]]
                    if meta["endpoint"] != endpoint or (stratum != "full" and not meta["high_disagreement"]):
                        continue
                    attempted += 1
                    model = meta["predictions"][method]
                    ref = meta["predictions"][b.REFERENCE[endpoint]]
                    answer = row["answer"]
                    if answer in scoring.UNAVAILABLE or model is None:
                        continue
                    family = frozen["protocol"]["roster"][meta["unit"]]["identity"]["family"]
                    residual = F(int(answer != model)) if endpoint == "phase" else abs(F(str(model)) - F(answer))
                    scores.setdefault(family, []).append(residual)
                    if ref is not None:
                        base = F(int(answer != ref)) if endpoint == "phase" else abs(F(str(ref)) - F(answer))
                        paired.setdefault(family, []).append(residual - base)
                for groups, field in ((scores, "family_loss"), (paired, "family_delta")):
                    expected = (
                        str(sum(sum(v) / len(v) for v in groups.values()) / len(groups)) if groups else None
                    )
                    c.require(public[field] == expected, c.CHANGE, "family loss mismatch")
                    checks += 1
                c.require(
                    attempted == public["attempted"] == sum(public["unavailable"].values()) + public["scored"]
                    and sum(map(len, scores.values())) == public["scored"]
                    and sum(map(len, paired.values())) == public["paired_events"],
                    c.CHANGE,
                    "scoring denominator mismatch",
                )
    return checks


def burn():
    from test_route_pitch import panel

    session = tr.Rehearsal()
    nonce = "early-scored-held-36"
    # A timing-only reveal has already spent both devices, even if no transport score was requested.
    training = panel("train", "both", session=nonce)
    before = tr.pitch.freeze(nonce, training)
    timing = session.timing_only(nonce, training, before["commitment"], panel("held", "both", session=nonce))
    session = tr.Rehearsal(session.openings)
    try:
        session.lock(nonce, training)
    except c.DomainError as e:
        c.require(str(e) == "already locked or exposed", c.CHANGE, "wrong exposure refusal")
        stop = e.detail
    else:
        raise c.DomainError("late fit accepted", tr.FRESH)
    fresh = nonce + "-disjoint"
    return {
        "early": timing["commitment"],
        "stop": stop,
        "fresh": session.lock(fresh, panel("train", session=fresh))["locks"],
    }


def challenge(design, lock, readings):
    """Release only the selected matched pair. Test simultaneous calibration feasibility."""
    expected = selection(n.example())
    c.require(c.matches(lock, c.digest(design)) and design == expected, c.CHANGE, "changed assay assignment")
    rows = design["selection"]["observations"]
    c.require(type(readings) is dict and set(readings) == set(rows), c.CHANGE, "incomplete selected assays")
    compatible = []
    for hypothesis in design["opposing"]:
        lo, hi = F(-1), F(1)
        for name, row in rows.items():
            residual = b.ledger.number(readings[name]) - F(row["prediction"][hypothesis])
            w = F(row["shared"]["calibration"])
            radius = F(row["individual"])
            lo = max(lo, (residual - radius) / w)
            hi = min(hi, (residual + radius) / w)
        if lo <= hi:
            compatible.append(hypothesis)
    return {"design_sha256": lock, "readings": readings, "compatible": compatible}


def rehearsal():
    design = selection(n.example())
    design_pin = c.digest(design)
    holder, packet = h.open_panel(h.fixture(), c.synthetic_grid(), set())
    pin = c.digest(packet)
    first = c.encode(packet["forecast"])
    # Reprojection from a copy with no labels, branch annotations or outcomes.
    request = deepcopy(packet["request"])
    request["intake"]["pairs"].reverse()
    request["grid"].reverse()
    c.require(c.encode(b.freeze(**request)) == first, c.CHANGE, "order-sensitive predictor")
    data = h.release(holder, packet, pin, c.synthetic_outcomes())
    cases = {}
    for case in ("as_released", "cheap", "challenger"):
        panel = deepcopy(data)
        if case != "as_released":
            # Scorer controls only. These two mutated panels never go back to the holder.
            for row in panel["outcomes"]:
                event = panel["forecast"]["events"][row["event"]]
                if event["endpoint"] == "liquidus_K":
                    row["answer"] = str(event["predictions"]["ideal" if case == "challenger" else "linear"])
            panel["receipt"] = scoring.manifest(panel["forecast"], panel["outcomes"])
        scored = scoring.score(**panel)
        checks = independent(panel, scored)
        c.require(c.encode(b.freeze(**request)) == first, c.CHANGE, "response-sensitive forecast")
        cases[case] = {"audit": checks, "result": scored, "inputs": panel}
    public = report(
        scope="one synthetic release and two dependent scoring controls",
        real_scoring="pending",
        authority="none",
        assigned=len(packet["index"]),
        physical_observations=0,
        best_design=[x["assays"] for x in design["selection"]["optima"]],
        cases={k: v["result"]["public"] for k, v in cases.items()},
    )
    return report(
        public=public,
        private={
            "cases": cases,
            "design": design,
            "selected_releases": [
                challenge(design, design_pin, {"reading": value, "reference": "0.2"})
                for value in ("0.1", "0.5", "0.9")
            ],
            "exposure": burn(),
            "receipt": packet["receipt"],
            "packet_sha256": pin,
            "clock_authority": None,
            "spend": 0,
            "seed": None,
            "processes": 1,
            "stack": "synthetic independent of physical assay",
        },
    )


def main():
    c.require(sys.argv[1:] in (["--example"], ["--private"]), c.NO_HOLDER, "independent holder missing")
    result = rehearsal()
    return result if sys.argv[1] == "--private" else result["public"]


if __name__ == "__main__":
    c.first.trial.run(main)
