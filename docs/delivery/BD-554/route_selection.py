"""Synthetic early decision from phase assays, held enthalpy, held pitch and paired traces."""

import sys
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_comparison as panel
import route_decision as split
import route_maximin as opt
import route_pitch as pitch
from route_comparison import BATHS, digest, stack
from thermal_estimates import DomainError, check, report

FIX = "Re-establish the three blinded phase screens, independent issued splits, timing and paired device cohorts."
NEXT = "Obtain a fresh, independently witnessed comparison with measured load, phases, work and manufacturing limits."
KEYS = {"screens", "performance", "timing"}
VERTICES = ("all_M", "all_T", "isolated")


def equilibrium(packet, bath, forecast):
    # These envelopes already carry the calorimeter, inverse-mass and surface allowances.
    region = split.endpoint.region_for(packet, bath, split.STRESS)
    data = split.heat.panel_for(packet, region, [0] * 3)
    for anchor, v in zip(data["anchors"], forecast["vertices_J_g"], strict=True):
        lo, hi = map(F, v)
        anchor.update(q_J_g=str((lo + hi) / 2), error_J_g=str((hi - lo) / 2))
    return split.heat.compile_plane(packet, data)


def assigned_ids(frozen, timing_devices):
    ids = panel.identities(frozen["performance"]["devices"]) | panel.identities(timing_devices)
    for entry in frozen["splits"].values():
        ids.update(panel.identities([entry["forecast"]["held"]]))
    return ids


def freeze(request, *, openings=None):
    return _prepare(request, openings=openings)[0]


def _prepare(request, *, openings=None):
    if openings is not None:
        timing = request.get("timing") if isinstance(request, dict) else None
        if not isinstance(timing, dict):
            openings.claim(panel.enclosed_devices(request))
            raise DomainError("missing timing request", FIX)
        plan = openings.training_plan(
            pitch.protocol, timing.get("nonce"), timing.get("training"), enclosed=panel.enclosed_devices(request)
        )
        with openings.guard:
            check(panel.identities(plan["units"]).isdisjoint(openings.used), "timing cohort already exposed", FIX)
    check(
        isinstance(request, dict)
        and set(request) == KEYS
        and isinstance(request["screens"], dict)
        and set(request["screens"]) == set(BATHS),
        "missing or exposed bath",
        FIX,
    )
    packet = split.endpoint.support.illustration()
    out = report(
        scope="synthetic early research only",
        origin="synthetic",
        rights="generated fixtures only",
        decision="unresolved",
        stop=None,
        phase={},
        splits={},
        tie_policy="First lexicographic milligram command among equilibrium ties. Kinetic ties fail.",
        physical_use=DomainError("independent decision pending", NEXT).detail,
    )
    models, scorers = [], {}
    used = set()
    lots = set()
    for bath in BATHS:
        req = request["screens"][bath]
        f, scorers[bath] = split._prepare(packet, req, bath=bath)
        out["phase"][bath] = f["phase"]
        if f["stop"]:
            rejected = f["phase"] and f["phase"]["single_liquid"] == "rejected"
            return dict(out, decision="no-build" if rejected else "unresolved", stop=f["stop"]), None
        forecast = f["forecast"]
        identities = list(forecast["held"].values()) + [v["blank"] for v in req["traces"].values()]
        for r in req["screen"]["history"]["records"]:
            identities.extend((r["unit"], r["preparation"]))
            lots.add(r["lot"])
        check(len(set(identities)) == len(identities) and used.isdisjoint(identities), "reused specimen", FIX)
        used.update(identities)
        out["splits"][bath] = f
        models.append(equilibrium(packet, bath, forecast))
    robust = opt.optimize(models)
    out["equilibrium"] = robust
    check("first" in robust["grid"], "unavailable dispensing grid", opt.GRID)
    perf = request["performance"]
    check(isinstance(perf, dict) and set(perf) == {"design", "pitch", "dead_g"}, "preselected allocation", FIX)
    trial = panel.freeze(**perf, allocation_mg=robust["grid"]["first"])
    out["performance"] = trial
    if trial["unresolved"]:
        return dict(out, stop=trial["unresolved"]), None
    for member in (*perf["design"]["pilot"], *perf["design"]["reserve"]):
        check(member["lot"] not in lots and member["prep"] not in used, "pilot or reserve used in screen", FIX)
    timing = request["timing"]
    check(isinstance(timing, dict) and set(timing) == {"nonce", "training"}, "exposed timing release", FIX)
    clock = pitch.freeze(**timing)
    devices = pitch.protocol(timing["nonce"])["units"]
    for assignments in (devices, trial["devices"]):
        ids = list(assignments) + [r["blank"] for r in assignments.values()]
        check(len(set(ids)) == len(ids) and used.isdisjoint(ids), "overlapping timing and confirmation", FIX)
        used.update(ids)
    out.update(
        timing=clock,
        inputs_sha256=digest(request),
        code_sha256={
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (__file__, opt.__file__, split.endpoint.support.__file__)
        },
    )
    frozen = dict(out, commitment=digest(out))
    if openings is not None:
        with openings.guard:
            check(assigned_ids(frozen, devices).isdisjoint(openings.used), "cohort already exposed", FIX)
    return frozen, scorers


def table(frozen, comparison):
    spec = frozen["performance"]["protocol"]
    ranking = frozen["equilibrium"]
    rows = {}
    for arm, entry in spec["specs"][BATHS[0]].items():
        eq = None
        if arm == "robust":
            eq = ranking["grid"]["comparison"]
        elif arm in (*VERTICES, "issued", "candidate"):
            eq = ranking["comparisons"]["isolated" if arm == "candidate" else arm]
        dead = spec["dead_g"][arm]
        rows[arm] = {
            "formulation": entry["formulation"],
            "dose_MTC_inert_g": entry["dose_MTC_inert_g"],
            "geometry": entry["arm"],
            "dead_g": dead,
            "whole_g": str(100 + F(dead)),
            "carrier": entry["carrier"],
            "equilibrium_J_active_g": eq,
            "role": "negative" if arm == stack.BLANK else "candidate" if arm == "candidate" else "competitor",
            "baths": {},
        }
        for bath in BATHS:
            groups = [g for k, g in comparison["groups"].items() if k.endswith("/" + bath)]
            intervals = [g["60_J_device_g"][arm] for g in groups if arm in g["60_J_device_g"]]
            k = "absolute" if arm == "candidate" else arm
            rows[arm]["baths"][bath] = {
                "observed": len(intervals),
                "attempted": len(groups),
                "q60_device_J_g": intervals,
                "simultaneous": comparison["comparisons"].get(bath + "/" + k),
            }
    return rows


def transfer(rows, groups):
    """Require agreement of paired terminal readings and independently frozen control envelopes."""
    failures = []
    for block, g in groups.items():
        index = BATHS.index(block.split("/")[1])
        for arm, row in rows.items():
            eq = row["equilibrium_J_active_g"]
            if eq and arm in g["terminal_J_active_g"]:
                prior = eq["panels"][index]["q_J_g"]
                fresh = g["terminal_J_active_g"][arm]
                if not panel.closure(stack.difference(tuple(map(F, fresh)), tuple(map(F, prior)))):
                    failures.append([block, arm])
    return sorted(failures)


def decide(request, commitment, release, *, openings=None):
    # A split veto can stop scoring, but cannot put any enclosed answers back under seal.
    holder = openings if openings is not None else panel.Openings()
    # Scan the entire delivery even when an unexpected wrapper or early veto stops scoring.
    received = panel.identities([release])
    if isinstance(request, dict):
        received.update(panel.identities([request.get("timing")]))
    pin = holder.disclose(received, [request, commitment, release])
    # Always rebuild from this submission. No prepared state crosses a call or the wire.
    f, scorers = _prepare(request)
    if not f["stop"]:
        holder.claim(assigned_ids(f, pitch.protocol(request["timing"]["nonce"])["units"]), pin)
    check(not f["stop"] and f["commitment"] == commitment, "invalid or changed early lock", FIX)
    check(
        isinstance(release, dict)
        and set(release) == {"splits", "timing", "performance"}
        and isinstance(release["splits"], dict)
        and set(release["splits"]) == set(BATHS),
        "missing held cohort",
        FIX,
    )
    out = report(
        scope=f["scope"],
        origin=f["origin"],
        rights=f["rights"],
        decision="unresolved",
        stop=None,
        phase=f["phase"],
        equilibrium=f["equilibrium"],
        tie_policy=f["tie_policy"],
        commitment=commitment,
        release_sha256=digest(release),
        splits={},
        physical_use=f["physical_use"],
    )
    for bath in BATHS:
        checked = scorers[bath](
            request["screens"][bath], f["splits"][bath]["commitment"], release["splits"][bath]
        )
        out["splits"][bath] = checked
        if checked["stop"]:
            return dict(out, stop=checked["stop"])
    timing = pitch.score(**request["timing"], commitment=f["timing"]["commitment"], release=release["timing"])
    out["timing"] = timing
    trial = dict(request["performance"], allocation_mg=f["equilibrium"]["grid"]["first"])
    result = panel.evaluate(f["performance"], release["performance"])
    rows = table(f, result)
    failures = transfer(rows, result["groups"])
    out.update(candidates=rows, performance=result, terminal_mismatches=failures)
    if failures and result["stop_stage"] in (None, "gain"):
        return dict(out, stop=DomainError("terminal control transfer failed", panel.LATE).detail)
    if result["stop"]:
        reject = result["stop_stage"] in ("phase", "gain")
        return dict(out, decision="no-build" if reject else "unresolved", stop=result["stop"])
    return dict(
        out,
        decision="research-candidate",
        pitch=trial["pitch"],
        design_by_bath={b: f["performance"]["protocol"]["specs"][b]["candidate"]["design_sha256"] for b in BATHS},
        next_observation=NEXT,
    )


def main():
    data = panel.io.read()
    if set(data) == KEYS:
        return freeze(data)
    check(set(data) == {"request", "commitment", "release"}, "unknown early decision fields", FIX)
    return decide(**data)


if __name__ == "__main__":
    split.trial.run(main)
