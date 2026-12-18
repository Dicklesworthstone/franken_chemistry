"""Equal-mass stack geometry and synthetic transient challenge. See ROUTE_STACK.md."""

import json
import sys
from copy import deepcopy
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import route_allocation as heat
import route_history as history
import route_power as power
import route_trace as trace
from thermal_estimates import DomainError, check, report

STACKS = {"coarse": 8, "half": 4, "quarter": 2}
CONTROLS = power.ARMS[1:-1]
BLANK = "actuation_only"
FIX = (
    "Match lot, charge, bath, history, area, thickness, work and whole mass. Measure a distinct blank per device."
)
GEOM = "Measure packed density, free volume, wall gauge, particle size, channel drainage and front advance."
NOGO = (
    "Freeze the real load, replication budget and unopened devices. Check phases, wetting and blank heat first."
)


def layout(inv, pitch, gauge=F(1, 20), particle=F(1, 10), void=F(1, 5)):
    """Illustrative mm, cm³ and g. Two flanking C lanes and four full-height walls per repeat."""
    check(
        type(pitch) is int
        and pitch in STACKS.values()
        and all(type(v) in (int, F) for v in (gauge, particle, void))
        and 0 < void < 1
        and min(gauge, particle) > 0,
        "invalid cross-section",
        GEOM,
    )
    volume = 160  # 160 mm x 200 mm x 5 mm
    m, t = (F(inv[k + "_g"]) / (1 - void) for k in ("menthol", "thymol"))  # unit solid density
    liquid = F(inv["total_carrier_g"]) / F(4, 5)
    channel = (liquid + F(1, 2)) / 2
    wall = 4 * F(gauge) * volume / pitch
    slack = volume - m - t - 2 * channel - wall
    lanes = [v * pitch / volume for v in (m, channel, t, channel)]
    check(
        min(slack, 16 - wall) >= 0 and min(lanes[::2]) >= 4 * particle, "blocked bed or excessive wall mass", GEOM
    )
    return {
        "pitch_mm": str(pitch),
        "repeats": 160 // pitch,
        "lane_MCTC_mm": trace.strings(lanes),
        "wall_mm": str(gauge),
        "wall_g": str(wall),
        "ballast_g": str(16 - wall),
        "solids_void_fraction": str(void),
        "particle_max_mm": str(particle),
        "headspace_cm3": str(slack),
        "channel_capacity_cm3": str(2 * channel),
        "extra_channel_cm3": "1/2",
        "trapped_C_g": "0",
        "diffusion_time_ratio": str(F(pitch, 8) ** 2),
    }


def schedule(bath, nonce):
    check(
        bath in power.BATHS and isinstance(nonce, str) and 16 <= len(nonce) <= 128, "unknown bath or nonce", FIX
    )
    inv = heat.inventory.inventory()
    m, t, c = (F(inv[k]) for k in ("menthol_g", "thymol_g", "total_carrier_g"))
    policy = {
        "origin": "synthetic",
        "bath_K": bath,
        "pressure_kPa": "101",
        "area_cm2": "320",
        "thickness_mm": "5",
        "frame_g": "14",
        "internal_g": "16",
        "fill_g": "100",
        "whole_g": "130",
        "history": "bath_equilibrated",
        "lot": "synthetic-common",
        "work_in_J": "2",
        "matched_blank_work_J": "2",
        "terminal_s": "120",
        "max_residual_width_J_active_g": str(history.WIDTH["heat_J_g"]),
        "physical_budget": None,
        "minimum_gain_J_device_g": None,
        "reserved": "quarter",
        "issued_reports_sha256": inv["reports_sha256"],
        "code_sha256": {
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (__file__, trace.__file__, heat.__file__, heat.inventory.__file__)
        },
    }
    arms, key = {}, {}
    for name in (*CONTROLS, BLANK, *STACKS):
        dose = [m, t, c, 0]
        identity = inv["formulation_id"]
        if name == "dry_binary":
            dose = [100 * m / (m + t), 100 * t / (m + t), 0, 0]
            identity = "synthetic-dry"
        elif name == BLANK:
            dose = [0, 0, 0, 100]
            identity = "inert-dummy"
        alloc = None
        if name == "issued":
            alloc = inv["issued_split"]
        elif name in STACKS or name in inv["hypothetical"]:
            alloc = inv["hypothetical"]["isolated" if name in STACKS else name]
        spec = {
            "arm": name,
            "formulation": identity,
            "dose_MTC_inert_g": trace.strings(dose),
            "carrier": deepcopy(alloc),
            "layout": layout(inv, STACKS[name]) if name in STACKS else None,
            "archive": inv["issued"][{"issued": "separate", "premixed": "mix"}[name]]
            if name in ("issued", "premixed")
            else None,
        }
        spec["design_sha256"] = history.digest([policy, spec])
        arms[name] = spec
        if name != policy["reserved"]:
            uid, blank = (history.digest([nonce, bath, name, kind])[:24] for kind in ("sample", "blank"))
            key[uid] = {"arm": name, "blank": blank}
    check(len(key) == 9 and len(set(key) | {v["blank"] for v in key.values()}) == 18, "assignment collision", FIX)
    sheet = [
        {"slot": i, "device": uid, "blank": key[uid]["blank"], "bath_K": bath}
        for i, uid in enumerate(sorted(key), 1)
    ]
    return report(
        scope="synthetic register only",
        policy=policy,
        arms=arms,
        private=key,
        masked=sheet,
        commitment=history.digest([policy, arms, key]),
        physical_use=DomainError("no application or physical authority", NOGO).detail,
    )


def difference(a, b):
    return a[0] - b[1], a[1] - b[0]


def closure(interval):
    lo, hi = interval
    return lo <= 0 <= hi and hi - lo <= history.WIDTH["heat_J_g"]


def residual(values, weights):
    # A transient residual is a diagnostic. Only a common terminal state supports the affine identity.
    predicted = tuple(
        sum(w * values[k][side] for w, k in zip(weights, ("all_M", "all_T", "isolated"), strict=True))
        for side in (0, 1)
    )
    return difference(values["issued"], predicted)


def replay(bath, nonce, commitment, records):
    lock = schedule(bath, nonce)
    key = lock["private"]
    check(
        commitment == lock["commitment"] and isinstance(records, dict) and records.keys() == key.keys(),
        "changed lock, missing control or sealed pitch",
        FIX,
    )
    results = {}
    states = {}
    for uid, row in key.items():
        name = row["arm"]
        spec = lock["arms"][name]
        item = records[uid]
        check(
            isinstance(item, dict)
            and set(item) == {"design_sha256", "history", "terminal_state", "trace", "front", "lot"}
            and item["lot"] == lock["policy"]["lot"]
            and item["design_sha256"] == spec["design_sha256"]
            and item["history"] == lock["policy"]["history"]
            and item["front"] == "wetted_unblocked_no_advection"
            and item["terminal_state"] in ("common_liquid", "solid", "other"),
            "changed geometry, history or unsupported flow",
            GEOM,
        )
        if name not in ("dry_binary", BLANK):
            states[name] = item["terminal_state"]
        data = item["trace"]
        integrated = trace.integrate(data)
        check(
            data["origin"] == "synthetic"
            and data["device"] == uid
            and data["blank"] == row["blank"]
            and data["hardware"] == spec["design_sha256"]
            and data["active_g"] == ["100"] * 2
            and data["dead_g"] == ["30"] * 2
            and data["terminal_s"] == lock["policy"]["terminal_s"]
            and all(trace.band(w["work_in_J"]) == (0, 0) for w in data["budgets"].values()),
            "unmatched blank, apparatus, mass, work or time basis",
            FIX,
        )
        results[name] = integrated

    def values(window, basis):
        return {
            name: tuple(map(F, r["windows"][window]["corrected_J_per_" + basis + "_g"]))
            for name, r in results.items()
        }

    a = lock["arms"]["issued"]["carrier"]["carrier_fraction"]
    weights = tuple(F(a[k]) for k in heat.inventory.ARMS)
    active = values("60", "active")
    whole = values("60", "device")
    late = values("terminal", "active")
    early_d, late_d = (residual(v, weights) for v in (active, late))
    blank_ok = all(closure(v[BLANK]) for v in (active, late))
    best = max(CONTROLS, key=lambda k: whole[k][1])
    ties = [k for k in CONTROLS if whole[k][1] == whole[best][1]]

    def best_limits(v):
        return tuple(max(v[k][side] for k in CONTROLS) for side in (0, 1))

    comparisons = {}
    for arm in ("coarse", "half"):
        gap = difference(whole[arm], best_limits(whole))
        final = difference(late[arm], late["isolated"])
        common = all(state == "common_liquid" for k, state in states.items() if k == arm or k in CONTROLS)
        compatible = common and closure(late_d) and closure(final)
        comparisons[arm] = {
            "uptake_J_device_g": trace.strings(whole[arm]),
            "limiting_controls": list(ties),
            "gain_J_device_g": trace.strings(gap),
            "gain_J_active_g": trace.strings(difference(active[arm], best_limits(active))),
            "terminal_minus_isolated_J_active_g": trace.strings(final),
            "terminal_compatible": compatible,
            "positive_early_contrast": blank_ok
            and compatible
            and whole[arm][0] > 0
            and gap[0] > 0
            and whole[arm][0] > whole[BLANK][1],
        }
    return report(
        scope="synthetic contrasts only",
        commitment=commitment,
        records_sha256=history.digest(records),
        blank_compatible=blank_ok,
        results=results,
        D_60_J_active_g=trace.strings(early_d),
        D_terminal_J_active_g=trace.strings(late_d),
        comparisons=comparisons,
        physical_use=lock["physical_use"],
    )


def main():
    raw = sys.stdin.buffer.read(2097153)
    check(len(raw) <= 2097152 and sys.argv[1:] in ([], ["--masked"]), "expected private stack request", FIX)
    try:
        args = json.loads(raw, object_pairs_hook=history.ledger.unique)
    except (ValueError, RecursionError) as exc:
        raise DomainError("invalid schedule input", FIX) from exc
    check(isinstance(args, dict), "missing request", FIX)
    if set(args) == {"bath", "nonce"}:
        lock = schedule(**args)
        if sys.argv[1:]:
            return report(
                scope="synthetic instrument order only", masked=lock["masked"], commitment=lock["commitment"]
            )
        return lock
    check(len(sys.argv) == 1 and set(args) == {"bath", "nonce", "commitment", "records"}, "invalid release", FIX)
    return replay(**args)


if __name__ == "__main__":
    trial.run(main)
