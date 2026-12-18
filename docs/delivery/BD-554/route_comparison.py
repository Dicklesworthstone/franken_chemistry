"""Blind synthetic device panel. Keep affine closure, kinetics and load decisions separate."""

import re
import sys
from collections import defaultdict
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path
from threading import Lock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_baseline as io
import route_stack as stack
from route_custody import matches
from route_stack import closure, history, power, trace
from thermal_estimates import DomainError, check, report

ARMS = power.ARMS
BATHS = power.BATHS
FIX = "Restore the frozen pitch, device and blank pairs, all blocks, terminal phase checks and load."
LATE = "Recheck the final phases, blank, work and tail at the same endpoint before inferring equilibrium."
GAIN = "Measure paired 60 s uptake and whole mass against the limiting simple device under the frozen load."
WIDTH = history.WIDTH["heat_J_g"]
digest = history.digest


DESIGNS = ({"design", "pitch", "dead_g"}, {"design", "pitch", "dead_g", "allocation_mg"})


def freeze(design, pitch, dead_g, allocation_mg=None):
    robust = allocation_mg is not None
    if robust:
        check(
            isinstance(allocation_mg, list)
            and len(allocation_mg) == 3
            and all(type(x) is int and x >= 0 for x in allocation_mg)
            and sum(allocation_mg) == 12946,
            "invalid robust carrier doses",
            FIX,
        )
    roster = (*ARMS, "robust") if robust else ARMS
    check(
        isinstance(design, dict)
        and design.get("origin") == "synthetic"
        and "nonce" in design
        and "protocol_sha256" not in design
        and pitch in ("coarse", "half")
        and isinstance(dead_g, dict)
        and set(dead_g) == set(roster),
        "missing synthetic design or reserved pitch",
        FIX,
    )
    check(
        all(14 <= trace.number(v) <= 30 for v in dead_g.values())
        and all(trace.number(dead_g[k]) == 30 for k in ("candidate", stack.BLANK)),
        "unmatched frame or stack ballast",
        FIX,
    )
    specs = {}
    for bath in BATHS:
        register = stack.schedule(bath, design["nonce"])
        specs[bath] = {k: register["arms"][pitch if k == "candidate" else k] for k in ARMS}
        if robust:
            carrier = stack.heat.inventory.allocation(
                F(12946, 1000), F(allocation_mg[0], 12946), F(allocation_mg[1], 12946)
            )
            simple = specs[bath]["isolated"]
            specs[bath]["robust"] = dict(
                simple, arm="robust", carrier=carrier, design_sha256=digest([simple["design_sha256"], carrier])
            )
    protocol = {
        "pitch": pitch,
        "dead_g": dead_g.copy(),
        "specs": specs,
        "max_residual_width_J_active_g": str(WIDTH),
        "code_sha256": sha256(Path(__file__).read_bytes()).hexdigest(),
    }
    pin = digest(protocol)
    lock = power.plan(dict(design, protocol_sha256=pin), robust=robust)
    for block in design["pilot"]:
        for arms in block["values"].values():
            for name, (_, mass) in arms.items():
                check(
                    F(mass) == 100 + F(dead_g[name]),
                    "pilot whole mass differs from frozen device",
                    power.PILOT,
                )
    devices = {}
    for block, entry in lock["private"].items():
        for code, (bath, arm) in entry["allocation"].items():
            uid = "perf28-" + digest([pin, block, code])[:24]
            check(uid not in devices, "assignment collision", FIX)
            devices[uid] = {
                "block": block,
                "bath_K": bath,
                "arm": arm,
                "blank": "blank-" + uid,
                "hardware": digest([specs[bath][arm]["design_sha256"], dead_g[arm]]),
                **entry["reserved"],
            }
    return report(
        scope="synthetic device trial only",
        protocol=protocol,
        design=lock["design"],
        devices=devices,
        commitment=digest([lock["commitment"], devices]),
        masked=sorted(devices),
        unresolved=lock["unresolved"],
    )


def diagnostic(values, weights, specs):
    first, late = (
        {arm: tuple(map(F, v["windows"][window]["delta_H_J_per_active_g"])) for arm, v in values.items()}
        for window in ("60", "terminal")
    )
    d60, terminal = (stack.residual(x, weights) for x in (first, late))
    delta = stack.difference(late["candidate"], late["isolated"])
    extra = None
    if "robust" in values:
        carrier = specs["robust"]["carrier"]["carrier_fraction"]
        extra = stack.residual(
            dict(late, issued=late["robust"]), tuple(F(carrier[k]) for k in stack.heat.inventory.ARMS)
        )
    return {
        "robust_terminal_residual_J_active_g": trace.strings(extra) if extra else None,
        "D_60_J_active_g": trace.strings(d60),
        "D_terminal_J_active_g": trace.strings(terminal),
        "stack_minus_isolated_terminal_J_active_g": trace.strings(delta),
        "blank_compatible": all(closure(x[stack.BLANK]) for x in (first, late)),
        "terminal_compatible": closure(terminal) and closure(delta) and (extra is None or closure(extra)),
    }


def integrate(record, uid, spec, protocol):
    check(
        isinstance(record, dict)
        and set(record) == {"assignment", "state", "trace"}
        and record["assignment"] == spec
        and record["state"] in ("common_liquid", "solid", "other", "censored", "missing"),
        "wrong bath, arm, preparation or lot",
        FIX,
    )
    data = record["trace"]
    if record["state"] in ("missing", "censored"):
        check(data is None, "censored unit has conflicting trace", FIX)
        return None
    v = trace.integrate(data)
    dead = trace.number(protocol["dead_g"][spec["arm"]])
    check(
        data["device"] == uid
        and data["origin"] == "synthetic"
        and data["blank"] == spec["blank"]
        and data["hardware"] == spec["hardware"]
        and trace.band(data["active_g"]) == (100, 100)
        and trace.band(data["dead_g"]) == (dead, dead)
        and trace.number(data["terminal_s"]) == 120
        and all(trace.band(w["work_in_J"]) == (0, 0) for w in data["budgets"].values()),
        "changed device, blank, mass, time or differential work",
        FIX,
    )
    return v


def analyze(lock, release):
    roster = lock["devices"]
    protocol = lock["protocol"]
    d = lock["design"]
    check(isinstance(release, dict) and release.keys() == roster.keys(), "missing or extra device", FIX)
    grouped = defaultdict(dict)
    missing = {}
    incompatible = []
    for uid, spec in roster.items():
        row = release[uid]
        v = integrate(row, uid, spec, protocol)
        arm = spec["arm"]
        if v is None:
            missing[uid] = row["state"]
        elif arm not in ("dry_binary", stack.BLANK) and row["state"] != "common_liquid":
            incompatible.append(uid)
        grouped[spec["block"], spec["bath_K"]][arm] = v
    a = protocol["specs"][BATHS[0]]["issued"]["carrier"]["carrier_fraction"]
    weights = tuple(F(a[k]) for k in stack.heat.inventory.ARMS)
    labels = ("absolute", *d["controls"], d["negative_control"])
    samples = defaultdict(list)
    groups = {}
    for (block, bath), values in grouped.items():
        active = {k: v["windows"]["60"]["corrected_J_per_active_g"] for k, v in values.items() if v}
        whole = {k: v["windows"]["60"]["corrected_J_per_device_g"] for k, v in values.items() if v}
        q = {k: tuple(map(F, v)) for k, v in whole.items()}
        gaps = {}
        for k in labels:
            key = (bath, k)
            gaps[k] = None
            if "candidate" in q and (k == "absolute" or k in q):
                interval = q["candidate"] if k == "absolute" else stack.difference(q["candidate"], q[k])
                gaps[k] = trace.strings(interval)
                samples[key].append(interval[0])
        diagnostics = diagnostic(values, weights, protocol["specs"][bath]) if len(q) == len(labels) else None
        groups[block + "/" + bath] = {
            "60_J_device_g": whole,
            "60_J_active_g": active,
            "terminal_J_active_g": {
                k: v["windows"]["terminal"]["delta_H_J_per_active_g"] for k, v in values.items() if v
            },
            "contrasts_J_device_g": gaps,
            "diagnostics": diagnostics,
        }
    n = d["scheduled_blocks"]
    counts = {
        bath + "/" + k: {"attempted": n, "observed": len(samples[bath, k])} for bath in BATHS for k in labels
    }
    result = report(
        scope="conditional synthetic contrasts only",
        attempted=len(roster),
        observed=len(roster) - len(missing),
        unavailable=missing,
        phase_failures=sorted(incompatible),
        groups=groups,
        counts=counts,
        commitment=lock["commitment"],
        release_sha256=digest(release),
        comparisons={},
        limiting={},
        stop_stage=None,
        gain_clear=False,
        all_clear=False,
        stop=None,
    )
    if missing:
        return dict(result, stop_stage="incomplete", stop=DomainError("incomplete paired panel", FIX).detail)
    tested = power.compare_samples(d, samples, n)
    result.update(comparisons=tested["comparisons"], gain_clear=tested["all_clear"])
    for bath in BATHS:
        rows = result["comparisons"]
        slack = {k: F(rows[bath + "/" + k]["lower_J_g"]) - F(d["margin_J_g"]) for k in d["controls"]}
        result["limiting"][bath] = {
            "controls": [k for k, x in slack.items() if x == min(slack.values())],
            "conservative_slack_J_g": str(min(slack.values())),
        }
    if incompatible or any(not g["diagnostics"]["terminal_compatible"] for g in groups.values()):
        result["stop_stage"] = "phase" if incompatible else "terminal"
        result["stop"] = DomainError("terminal state or heat nonclosure", LATE).detail
    elif any(not g["diagnostics"]["blank_compatible"] for g in groups.values()):
        result["stop_stage"] = "background"
        result["stop"] = DomainError("unresolved actuation background", LATE).detail
    elif not result["gain_clear"]:
        result["stop_stage"] = "gain"
        result["stop"] = DomainError("insufficient simultaneous gain", GAIN).detail
    else:
        result["all_clear"] = True
    return result


RESERVED = re.compile(r"(blank-)?(?:pitch36|perf28)-[0-9a-f]{24}")


def identities(devices):
    """Read device and cohort names even from a rejected or misaddressed delivery."""
    kinds = {
        "device": "device",
        "unit": "device",
        "blank": "blank",
        "lot": "lot",
        "prep": "prep",
        "preparation": "prep",
    }
    seen = set()
    if isinstance(devices, dict):
        seen.update(("device", uid) for uid in devices if isinstance(uid, str))
    # A failed envelope can still contain identifiable traces, including in lists.
    pending, visited = [devices], set()
    while pending:
        row = pending.pop()
        if isinstance(row, str):
            # A positional record, unknown key or swapped field can still
            # disclose a known specimen. Classify by its issued name as well.
            match = RESERVED.fullmatch(row)
            if match:
                seen.add(("blank" if match[1] else "device", row))
            continue
        if not isinstance(row, (dict, list, tuple)) or id(row) in visited:
            continue
        visited.add(id(row))
        if isinstance(row, (list, tuple)):
            pending.extend(row)
            continue
        for key, value in row.items():
            if key in kinds and isinstance(value, str):
                seen.add((kinds[key], value))
            if isinstance(key, str) and key.startswith(("pitch36-", "perf28-")):
                seen.add(("device", key))
            if isinstance(key, str) and key.startswith(("blank-pitch36-", "blank-perf28-")):
                seen.add(("blank", key))
            if isinstance(key, tuple):
                pending.append(key)
            if isinstance(value, (str, dict, list, tuple)):
                pending.append(value)
    return seen


def enclosed_devices(packet):
    # Screens and pilot records are intentionally open. Reserved timing and
    # performance labels identify a disclosure in any part of a delivery.
    return {
        (kind, name)
        for kind, name in identities([packet])
        if name.startswith(("pitch36-", "perf28-", "blank-pitch36-", "blank-perf28-"))
    }


class Openings:
    """Share this holder across timing, transport, performance and integrated decisions."""

    def __init__(self):
        self.used = {}
        self.guard = Lock()

    def claim(self, ids, replay_pin=None):
        with self.guard:
            conflict = any(i in self.used and not matches(replay_pin, self.used[i]) for i in ids)
            # A mixed submission also discloses the fresh part, even on conflict.
            for i in ids:
                self.used.setdefault(i, replay_pin)
            check(not conflict, "reused open cohort", power.FRESH)

    def training_plan(self, protocol, nonce, training, *, enclosed=()):
        """Only the assigned training devices and their blanks may be open before fitting."""
        supplied = identities(training).union(enclosed, enclosed_devices(nonce))
        try:
            plan = protocol(nonce)
        except DomainError:
            self.claim(supplied)
            raise
        assigned = {k: value for k, value in plan["units"].items() if value["stage"] == "train"}
        misplaced = supplied - identities(assigned)
        if misplaced:
            self.claim(misplaced)
            raise DomainError("unassigned or exposed training device", power.FRESH)
        return plan

    def disclose(self, ids, packet):
        ids = ids | enclosed_devices(packet)
        try:
            pin = digest(packet)
        except (ValueError, TypeError, RecursionError) as exc:
            self.claim(ids)
            raise DomainError("unreadable disclosure", power.FRESH) from exc
        self.claim(ids, pin)
        return pin

    def compare(self, request, commitment, release):
        pin = self.disclose(identities(release), [request, commitment, release])
        check(isinstance(request, dict) and set(request) in DESIGNS, "unknown design fields", FIX)
        lock = freeze(**request)
        self.claim(identities(lock["devices"]), pin)
        check(
            lock["unresolved"] is None and matches(lock["commitment"], commitment),
            "unavailable or altered design",
            FIX,
        )
        return evaluate(lock, release)


def evaluate(lock, release):
    """Score after the caller has recorded the entire delivery, including any other panels."""
    receipt = report(
        scope="synthetic replay only",
        independent_reuse=False,
        pitch=lock["protocol"]["pitch"],
        commitment=lock["commitment"],
        device_ids_sha256=digest(lock["masked"]),
        release_sha256=digest(release),
    )
    return dict(analyze(lock, release), receipt=receipt)


def main():
    data = io.read()
    if set(data) == {"masked_request"}:
        req = data["masked_request"]
        check(isinstance(req, dict) and set(req) in DESIGNS, "missing design", FIX)
        lock = freeze(**req)
        return report(
            scope="synthetic instrument order only",
            commitment=lock["commitment"],
            masked=lock["masked"],
            unresolved=lock["unresolved"],
        )
    if set(data) in DESIGNS:
        return freeze(**data)
    check(set(data) == {"request", "commitment", "release"}, "unknown trial fields", FIX)
    return Openings().compare(**data)


if __name__ == "__main__":
    power.trial.run(main)
