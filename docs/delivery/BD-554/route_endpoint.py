"""Conditional arm equivalence at the pooled endpoint. See ROUTE_ENDPOINT.md."""

import sys
from copy import deepcopy
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_allocation as heat
import route_cocrystal as crystal
import route_history as history
import route_support as support
import route_trace as trace
from thermal_estimates import DomainError, check, report

FIX = "Supply linked phase assays, matched recovered amounts, initial forms and both full histories."
MASS_MARGIN = F("0.01")
SAT_MARGIN = F("0.001")


def region_for(packet, bath, dx):
    for row in packet["regions"]:
        if (row["bath_K"], row["dx"]) == (bath, dx):
            return row
    raise DomainError("unsupported temperature or stress", support.PHASE)


def rules(packet, plan, dx):
    """Freeze the additional equivalence conditions and branch identities before reading the panel."""
    return history.digest(
        [
            packet["certificate_sha256"],
            plan["commitment"],
            dx,
            str(MASS_MARGIN),
            str(SAT_MARGIN),
            Path(__file__).read_text(encoding="utf-8"),
        ]
    )


def initial_check(entry, uid, label, protocol, region, seed_upper):
    check(
        isinstance(entry, dict)
        and set(entry) == {"charge_g", "carrier_liquid", "beds"}
        and isinstance(entry["charge_g"], dict)
        and set(entry["charge_g"]) == set("MTC")
        and entry["carrier_liquid"] is True
        and isinstance(entry["beds"], dict)
        and set(entry["beds"]) == set("MT"),
        "missing starting-state measurements",
        FIX,
    )
    fractions = tuple(map(F, protocol["fractions_C"][label["arm"]]))
    check(support.membership(region, *fractions) == "positive", "unqualified dose", support.REPLACE)
    target = list(map(F, protocol["dose"]["total_g"]))
    charge = {k: history.interval(entry["charge_g"][k], k) for k in "MTC"}
    for k, expected in zip("MTC", target, strict=True):
        check(max(abs(x - expected) for x in charge[k]) <= MASS_MARGIN, "unmatched charge " + k, FIX)
    seed = label["control"]
    debit = crystal.seed_parts(seed, seed_upper) if seed in crystal.SEEDS else (0, 0)
    check(all(charge[k][0] > debit[i] for i, k in enumerate("MT")), "seed could exceed available inventory", FIX)
    wet, forms = {}, {}
    for i, k in enumerate("MT"):
        info = entry["beds"][k]
        basis = region["beds"][k]
        check(
            isinstance(info, dict)
            and set(info) == {"crystal", "polymorph", "pure", "x"}
            and info["crystal"] == basis["phase_ids"]["crystal"]
            and info["pure"] is True
            and history.ledger.identifier(info["polymorph"])
            and info["polymorph"].lower() != "none",
            "wrong crystal or unresolved form " + k,
            support.PHASE,
        )
        forms[k] = info["polymorph"]
        if not fractions[i]:
            check(info["x"] is None, "dry endpoint reported liquid", support.PHASE)
            continue
        low, high = map(F, basis["saturation_x"])
        x = history.interval(info["x"], k)
        check(low <= x[0] <= x[1] <= high, "wet assay outside brackets " + k, support.PHASE)
        check(
            support.residual(charge[k][0] - debit[i], charge["C"][1] * fractions[i], k, high) > 0,
            "insufficient measured excess " + k,
            support.REPLACE,
        )
        wet[k] = x
    return {"unit": uid, "mass": charge, "forms": forms, "wet": wet}


def matched(entries):
    for key, fields, margin in (("mass", "MTC", MASS_MARGIN), ("wet", "MT", SAT_MARGIN)):
        for k in fields:
            values = [(e[key][k], e["unit"]) for e in entries if k in e[key]]
            lo = min(values, key=lambda x: x[0][0])
            hi = max(values, key=lambda x: x[0][1])
            check(hi[0][1] - lo[0][0] <= margin, f"{key} {k} mismatch {lo[1]} {hi[1]}", FIX)
    for e in entries[1:]:
        check(e["forms"] == entries[0]["forms"], "polymorph mismatch " + e["unit"], support.PHASE)


def terminal_check(item, entry):
    """Bound dry first-liquid mole fractions, including any undetected solid and second liquid."""
    phase = item["phase"]
    check(phase != "liquid_split", "second liquid needs both composition assays", FIX)
    check(phase in ("below_detection", *crystal.SOLIDS), "unresolved solid composition", history.phases.FIX)
    end = item["endpoint"]
    bounds = [entry["mass"][k] for k in "MTC"]
    water = list(map(F, end["water_g"]))
    mass_limits = [sum(corner) for corner in zip(*bounds, water, strict=True)] + list(map(F, end["recovered_g"]))
    check(max(mass_limits) - min(mass_limits) <= MASS_MARGIN, "recovery versus charged mass", FIX)
    possible = []
    solid_amounts = [F(0)] if phase == "below_detection" else list(map(F, end["crystal_g"]))
    hidden = F(end["second_liquid_g"][1])
    if phase == "below_detection":
        hidden += F(end["crystal_g"][1])
    # Unknown dry secondary material lives in a mass simplex. A positive-denominator
    # linear fraction reaches its extrema at vertices. Debit all of it to each species
    # in turn, as well as testing zero. Never treat a detection limit as an exact zero.
    for m, t, c, s in product(*(set(v) for v in bounds), set(solid_amounts)):
        dm, dt = crystal.seed_parts(phase, s) if s else (0, 0)
        a, b = m - dm, t - dt
        check(min(a, b, c) >= 0 and a + b > 0, "impossible crystal mass", FIX)
        possible.append(crystal.coordinates(a, b, c))
        if hidden:
            check(min(a, b, c) >= hidden and a + b > hidden, "unresolved trace composition", FIX)
            possible.extend((
                crystal.coordinates(a - hidden, b, c),
                crystal.coordinates(a, b - hidden, c),
                crystal.coordinates(a, b, c - hidden),
            ))
    for key, coord in (("x_M", "x_M"), ("x_T", "x_T"), ("x_C", "z")):
        candidates = [r[coord] for r in possible] + list(map(F, end[key]))
        check(max(candidates) - min(candidates) <= history.WIDTH[key], "phase mass balance " + key, FIX)


def assess(packet, plan, dx, data):
    return _assess(packet, plan, dx, data)[0]


def _assess(packet, plan, dx, data, *, histories=None):
    """Return the verdict and its timelines together, local to one assessment."""
    synthetic = (isinstance(data, dict) and isinstance(data.get("history"), dict)
                 and data["history"].get("origin") == "synthetic")
    trusted = support.verify(packet, allow_synthetic=synthetic)
    proto = plan["private"]
    row = region_for(trusted, proto["bath_K"], dx)
    check(
        isinstance(data, dict)
        and set(data) == {"lock", "initial", "history"}
        and data["lock"] == rules(trusted, plan, dx)
        and isinstance(data["initial"], dict)
        and data["initial"].keys() == proto["key"].keys(),
        "incomplete or changed endpoint panel",
        FIX,
    )
    result = history.analyze(plan, data["history"]) if histories is None else histories
    entries, failures = [], {}
    records = {r["unit"]: r for r in data["history"]["records"]}
    for uid, label in proto["key"].items():
        try:
            seed_upper = history.ledger.number(records[uid].get("seed_upper_g"))
            entry = initial_check(data["initial"][uid], uid, label, proto, row, seed_upper)
            entries.append(entry)
            item = result["timelines"][uid]
            if "endpoint" in item:
                terminal_check(item, entry)
        except DomainError as exc:
            failures[uid] = exc.detail
    if len(entries) == len(proto["key"]):
        try:
            matched(entries)
        except DomainError as exc:
            failures["between_units"] = exc.detail
    if result["agreement_refusal"]:
        failures["timelines"] = result["agreement_refusal"]
    verdict = result["single_liquid"]
    if failures and verdict != "rejected":
        verdict = "unresolved"
    verdict = report(
        scope="conditional endpoint compatibility at declared limits only",
        bath_K=row["bath_K"],
        dx=dx,
        origin=result["origin"],
        attempted=result["attempted"],
        lock=data["lock"],
        inputs_sha256=history.digest(data),
        support_sha256=trusted["certificate_sha256"],
        common_state="unresolved" if failures else "compatible_within_limits",
        heat_cancellation="unresolved" if failures else "conditional",
        single_liquid=verdict,
        failure_details=failures,
        persistent_units=result["persistent_units"],
        unresolved_units=result["unresolved_units"],
        histories_sha256=history.digest(result),
        physical_use=DomainError("independent specimen evidence unavailable", FIX).detail,
    )
    return verdict, result


def example(packet, plan, dx, phase="below_detection"):
    """Synthetic, using bracket midpoints for pure wet-bed assays."""
    protocol = plan["private"]
    row = region_for(packet, protocol["bath_K"], dx)
    initial = {}
    for uid, label in protocol["key"].items():
        beds = {}
        for k, dose in zip("MT", protocol["fractions_C"][label["arm"]], strict=True):
            bed = row["beds"][k]
            x = str(sum(map(F, bed["saturation_x"])) / 2)
            beds[k] = {
                "crystal": bed["phase_ids"]["crystal"],
                "pure": True,
                "polymorph": "form-" + k,
                "x": [x, x] if F(dose) else None,
            }
        initial[uid] = {
            "carrier_liquid": True,
            "beds": beds,
            "charge_g": {k: [m, m] for k, m in zip("MTC", protocol["dose"]["total_g"], strict=True)},
        }
    return {"initial": initial, "history": history.example(plan, phase), "lock": rules(packet, plan, dx)}


def compare_heat(packet, plan, dx, observations, panel):
    """A declaration of a common endpoint never overrides a failed assay."""
    return _compare_heat(packet, dx, observations, panel, assess(packet, plan, dx, observations))


def _compare_heat(packet, dx, observations, panel, verdict):
    check(verdict["heat_cancellation"] == "conditional", "unresolved final state", FIX)
    model = heat.compile_plane(packet, panel)
    check(
        (model.bath, model.dx) == (verdict["bath_K"], dx)
        and set(model.points) == set(heat.VERTICES)
        and model.basis == ("synthetic" if observations["history"]["origin"] == "synthetic" else "conditional"),
        "wrong assay population or control positions",
        FIX,
    )
    forms = {k: v["polymorph"] for k, v in next(iter(observations["initial"].values()))["beds"].items()}
    check(all(a["dry_form"] == forms for a in panel["anchors"]), "control forms differ from assays", FIX)
    return report(
        endpoint=verdict,
        issued=model.describe([heat.issued(packet)]),
        controls_sha256=history.digest(panel),
        scope="supplied terminal controls only",
    )


def check_terminal_join(uid, integrated, initial, endpoint):
    """Compare intervals for the same activated charge at the last fixed assay."""
    terminal = integrated["windows"]["terminal"]
    check(F(terminal["cutoff_s"]) >= history.TIMES[-1], "trace ends before the fixed holds " + uid, FIX)
    masses = [history.interval(v, "charge_g") for v in initial["charge_g"].values()]
    charged = [sum(side) for side in zip(*masses, strict=True)]
    tests = (
        ("mass", integrated["active_g"], charged),
        ("heat", terminal["corrected_J_per_active_g"], endpoint["heat_J_g"]),
        ("work", terminal["budget"]["work_in_J"], endpoint["work_residual_J"]),
    )
    for name, actual, expected in tests:
        lo, hi = map(F, actual)
        a, b = map(F, expected)
        check(lo <= b and hi >= a, "incompatible terminal " + name + " " + uid, FIX)


def matched_apparatus(traces):
    """One thermal assembly, observation horizon and bounded inactive mass across the whole panel."""
    rows = list(traces)
    masses = [trace.band(row["dead_g"]) for row in rows]
    check(
        len({row["hardware"] for row in rows}) == len({F(row["terminal_s"]) for row in rows}) == 1
        and max(b for _, b in masses) - min(a for a, _ in masses) <= MASS_MARGIN,
        "mismatched hardware, inactive mass or cutoff across traces",
        FIX,
    )


def from_traces(packet, plan, dx, observations, controls, traces):
    """Post-reveal comparison on unseeded controls. Keep the issued route out of the fit."""
    return _from_traces(packet, plan, dx, observations, controls, traces, None)


def _from_traces(packet, plan, dx, observations, controls, traces, assessment):
    protocol = plan["private"]
    expected = {
        uid: tuple(map(F, protocol["fractions_C"][v["arm"]]))
        for uid, v in protocol["key"].items()
        if v["control"] == "unseeded" and v["arm"] != "issued"
    }
    check(
        isinstance(traces, dict) and traces.keys() == expected.keys(),
        "require all and only unseeded control traces",
        FIX,
    )
    check(
        isinstance(controls, dict)
        and isinstance(controls.get("anchors"), list)
        and len(controls["anchors"]) == 3
        and controls.get("gain_bound") == "0",
        "provide three controls with gain handled only in the traces",
        FIX,
    )
    panel = deepcopy(controls)
    # A split forecast has just assessed the same observations. Direct trace
    # callers still check the history here, before examining the first trace.
    histories = history.analyze(plan, observations["history"]) if assessment is None else assessment[1]
    check(not histories["agreement_refusal"], "unresolved history before trace join", FIX)
    pool = {p: [] for p in heat.VERTICES}
    used = set(protocol["key"])
    for uid, p in expected.items():
        record = traces[uid]
        output = trace.integrate(record)
        check(
            output["origin"] == observations["history"]["origin"]
            and record["device"] == uid
            and record["blank"] not in used,
            "unmatched trace or reused blank " + uid,
            FIX,
        )
        used.add(record["blank"])
        limits = [F(x) for x in output["active_g"]]
        check(all(abs(v - 100) <= MASS_MARGIN for v in limits), "unmatched trace mass " + uid, FIX)
        check_terminal_join(uid, output, observations["initial"][uid], histories["timelines"][uid]["endpoint"])
        terminal = output["windows"]["terminal"]
        pool[p].extend(map(F, terminal["delta_H_J_per_active_g"]))
    matched_apparatus(traces.values())
    for anchor in panel["anchors"]:
        check(
            isinstance(anchor, dict) and "q_J_g" not in anchor and "error_J_g" not in anchor,
            "manual and integrated control values cannot be combined",
            FIX,
        )
        p = heat.point(anchor.get("fraction_C"))
        check(p in pool, "unsupported control location", FIX)
        lo, hi = min(pool[p]), max(pool[p])
        anchor.update(q_J_g=str((lo + hi) / 2), error_J_g=str((hi - lo) / 2))
    if assessment is None:
        assessment = _assess(packet, plan, dx, observations, histories=histories)
    verdict = _compare_heat(packet, dx, observations, panel, assessment[0])
    return dict(
        verdict,
        scope="terminal trace envelope, post-selection only",
        traces_sha256=history.digest(traces),
        control_envelopes_J_g=[heat.strings([min(pool[p]), max(pool[p])]) for p in heat.VERTICES],
    )


def main():
    check(len(sys.argv) == 4, "expected mode, bath and dx", FIX)
    mode, bath, dx = sys.argv[1:]
    packet = support.replay()
    if mode == "--example":
        plan = history.schedule(bath, "demo-only-not-secret")
        return report(
            examples={
                phase: assess(packet, plan, dx, example(packet, plan, dx, phase))
                for phase in ("below_detection", "3:2", "liquid_split")
            }
        )
    raw = history.read_json()
    check("nonce" in raw, "missing private nonce", FIX)
    plan = history.schedule(bath, raw["nonce"])
    if mode == "--lock" and set(raw) == {"nonce"}:
        region_for(packet, bath, dx)
        return report(lock=rules(packet, plan, dx), schedule=plan["commitment"])
    if mode == "--traces" and set(raw) == {"nonce", "panel", "controls", "traces"}:
        return from_traces(packet, plan, dx, raw["panel"], raw["controls"], raw["traces"])
    if mode == "--heat" and set(raw) == {"nonce", "panel", "controls"}:
        return compare_heat(packet, plan, dx, raw["panel"], raw["controls"])
    check(mode == "--assess" and set(raw) == {"nonce", "panel"}, "invalid private request", FIX)
    return assess(packet, plan, dx, raw["panel"])


if __name__ == "__main__":
    trial.run(main)
