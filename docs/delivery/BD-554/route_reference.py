"""Kirchhoff cycle for the isolated fill. Every energy term is extensive until normalization."""

import sys
from collections import defaultdict
from fractions import Fraction as F
from hashlib import sha256
from itertools import combinations, pairwise
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_baseline as io
import route_history as history
import route_inventory as inventory
import route_trace as trace
from route_power import BATHS
from route_uncertainty import identifier, number
from thermal_estimates import DomainError, check, report

PATH = "Resolve the same charge, state IDs, sensible baselines, latent steps, work, lag and equilibrium on both paths."
DIRECT = "Withhold a distinct matched isothermal device and blank at the locked bath, then compare after equilibration."
SIGN = "Narrow the reference, calorimeter and differential work bounds until the net heat excludes zero."
ROLES = ("separate", "pooled")


def read(item):
    check(
        isinstance(item, dict)
        and set(item) == {"value", "effects"}
        and isinstance(item["effects"], dict)
        and len(item["effects"]) <= 32
        and all(map(identifier, item["effects"])),
        "missing uncertainty terms",
        PATH,
    )
    return {"": number(item["value"]), **{k: number(v) for k, v in item["effects"].items()}}


def linear_combination(*terms):
    out = defaultdict(F)
    for factor, line in terms:
        for key, x in line.items():
            out[key] += factor * x
    return dict(out)


def band(line):
    center = line[""]
    radius = sum(abs(x) for k, x in line.items() if k)
    return center - radius, center + radius


def describe(line):
    lo, hi = band(line)
    return {
        "interval": trace.strings((lo, hi)),
        "center": str(line[""]),
        "effects": {k: str(x) for k, x in line.items() if k and x},
        "sign": "positive" if lo > 0 else "negative" if hi < 0 else "zero" if lo == hi == 0 else "unresolved",
    }


def unique(used, *values):
    for v in values:
        check(identifier(v) and v not in used, "missing or repeated event, blank or specimen", PATH)
        used.add(v)


def scan(row, low, high, used):
    check(
        isinstance(row, dict)
        and set(row)
        == {"event", "from", "to", "basis", "baseline", "response", "sensible_J_K", "transitions", "work_in_J"}
        and (row["from"], row["to"]) == (low["id"], high["id"])
        and row["basis"] == "sensible_only"
        and row["baseline"] == "blank_and_tilt_corrected"
        and row["response"] == "lag_corrected",
        "unsupported path, sensor lag or baseline",
        PATH,
    )
    unique(used, row["event"])
    steps = row["transitions"]
    cp = row["sensible_J_K"]
    check(
        isinstance(steps, list) and len(steps) <= 32 and isinstance(cp, list) and len(cp) == len(steps) + 1,
        "separate every latent peak from the sensible heat",
        PATH,
    )
    temperatures = [number(low["K"])]
    phase = low["phase"]
    latent = []
    for step in steps:
        check(
            isinstance(step, dict)
            and set(step) == {"event", "K", "before", "after", "kind", "heat_J"}
            and step["kind"] in ("fusion", "solid_conversion")
            and step["before"] == phase
            and phase != "single_liquid"
            and (step["kind"] == "fusion" or step["after"] != "single_liquid")
            and identifier(step["after"])
            and step["after"] != phase,
            "unresolved transition",
            PATH,
        )
        unique(used, step["event"])
        phase = step["after"]
        temperatures.append(number(step["K"]))
        heat = read(step["heat_J"])
        check(step["kind"] != "fusion" or band(heat)[0] > 0, "unresolved heat of fusion", PATH)
        latent.append(heat)
    check(phase == high["phase"], "missing transition or different terminal branch", PATH)
    temperatures.append(number(high["K"]))
    sensible = []
    for (a, b), pair in zip(pairwise(temperatures), cp, strict=True):
        check(a < b and isinstance(pair, list) and len(pair) == 2, "unsorted step or missing heat capacity", PATH)
        left, right = map(read, pair)
        check(min(band(left)[0], band(right)[0]) > 0, "nonpositive sensible heat capacity", PATH)
        sensible.append(linear_combination(((b - a) / 2, left), ((b - a) / 2, right)))
    work = read(row["work_in_J"])
    total = linear_combination(*[(1, line) for line in sensible + latent + [work]])
    return total, {
        "event": row["event"],
        "from": low["id"],
        "to": high["id"],
        "sensible_J": list(map(describe, sensible)),
        "latent_J": list(map(describe, latent)),
        "work_in_J": describe(work),
        "delta_H_J": describe(total),
    }


def anchor(data, registration, origin, kind, masses):
    check(
        isinstance(data, dict)
        and set(data) == {"states", "equilibrated", "trace", "MTC_g", "recovered_g", "bath_K", "pressure_kPa"}
        and data["bath_K"] == registration["bath_K"]
        and data["pressure_kPa"] == "101"
        and data["MTC_g"] == masses
        and number(data["recovered_g"]) == 100
        and data["states"] == registration["states"]
        and data["equilibrated"] is True,
        "different isothermal branch",
        DIRECT,
    )
    record = data["trace"]
    integrated = trace.integrate(record)
    check(
        record["origin"] == origin
        and all(record[k] == registration[k] for k in ("device", "hardware", "blank"))
        and trace.band(record["active_g"]) == (100, 100)
        and trace.band(record["dead_g"]) == (30, 30)
        and number(record["terminal_s"]) == number(registration["terminal_s"]),
        "unmatched isothermal dose or apparatus",
        DIRECT,
    )
    lo, hi = map(F, integrated["windows"]["terminal"]["delta_H_J"])
    return {"": (lo + hi) / 2, "@" + kind: (hi - lo) / 2}


def freeze(request):
    check(
        isinstance(request, dict)
        and set(request)
        == {
            "origin",
            "pressure_kPa",
            "formulation",
            "MTC_g",
            "ref_K",
            "paths",
            "reference",
            "held",
            "device_work_J",
        }
        and request["origin"] in ("observed", "synthetic")
        and request["pressure_kPa"] == "101"
        and isinstance(request["paths"], dict)
        and set(request["paths"]) == set(ROLES)
        and isinstance(request["device_work_J"], dict)
        and set(request["device_work_J"]) == set(BATHS),
        "unsupported enthalpy cycle",
        PATH,
    )
    inv = inventory.inventory()
    masses = request["MTC_g"]
    check(
        request["formulation"] == inv["formulation_id"]
        and isinstance(masses, list)
        and list(map(number, masses)) == [F(inv[k]) for k in ("menthol_g", "thymol_g", "total_carrier_g")],
        "different inventory",
        PATH,
    )
    ref = request["ref_K"]
    check(number(ref) > 0 and number(ref) not in map(F, BATHS), "invalid reference", PATH)
    knots = sorted((*BATHS, ref), key=F)
    used = set()
    paths = {}
    integral = {}
    states = {k: [] for k in knots}
    for role in ROLES:
        data = request["paths"][role]
        check(
            isinstance(data, dict)
            and set(data) == {"specimen", "MTC_g", "recovered_g", "states", "scans"}
            and data["MTC_g"] == masses
            and number(data["recovered_g"]) == 100
            and isinstance(data["states"], list)
            and len(data["states"]) == 4
            and isinstance(data["scans"], list)
            and len(data["scans"]) == 3,
            "missing path, different dose or mass loss",
            PATH,
        )
        unique(used, data["specimen"])
        nodes = data["states"]
        for k, node in zip(knots, nodes, strict=True):
            check(
                isinstance(node, dict)
                and set(node) == {"K", "id", "phase", "equilibrated", "role"}
                and node["K"] == k
                and node["role"] == role
                and identifier(node["phase"])
                and node["equilibrated"] is True
                and (role != "pooled" or node["phase"] == "single_liquid"),
                "unsupported phase or incomplete equilibration",
                PATH,
            )
            unique(used, node["id"])
            states[k].append(node["id"])
        paths[role] = []
        accum = {knots[0]: {"": F()}}
        for (a, b), row in zip(pairwise(nodes), data["scans"], strict=True):
            delta, detail = scan(row, a, b, used)
            accum[b["K"]] = linear_combination((1, accum[a["K"]]), (1, delta))
            paths[role].append(detail)
        integral[role] = {k: linear_combination((1, accum[ref]), (-1, accum[k])) for k in BATHS}
    declared = request["held"]
    reference = request["reference"]
    check(
        isinstance(declared, dict)
        and set(declared) == {"bath_K", "states", "device", "blank", "hardware", "terminal_s"}
        and number(declared["terminal_s"]) > 60
        and declared["bath_K"] in BATHS
        and declared["states"] == states[declared["bath_K"]]
        and isinstance(reference, dict)
        and isinstance(reference.get("trace"), dict),
        "unassigned or exposed control",
        DIRECT,
    )
    hardware = declared["hardware"]
    register = {
        "states": states[ref],
        "bath_K": ref,
        "terminal_s": declared["terminal_s"],
        "hardware": hardware,
        **{k: reference["trace"].get(k) for k in ("device", "blank")},
    }
    unique(used, register["device"], register["blank"], declared["device"], declared["blank"])
    base = anchor(reference, register, request["origin"], "reference", masses)
    values = {}
    q = {}
    for k in BATHS:
        sep, pool = (integral[r][k] for r in ROLES)
        energy = linear_combination((1, base), (1, sep), (-1, pool))
        q[k] = linear_combination((F(1, 100), energy))
        work = read(request["device_work_J"][k])
        heat = linear_combination((F(1, 130), energy), (F(-1, 130), work))
        values[k] = {
            "states": states[k],
            "separate_to_ref_J": describe(sep),
            "pooled_to_ref_J": describe(pool),
            "delta_H_J_active_g": describe(q[k]),
            "device_work_J": describe(work),
            "corrected_J_device_g": describe(heat),
            "sign_refusal": DomainError("uncertain uptake", SIGN).detail
            if describe(heat)["sign"] == "unresolved"
            else None,
        }
    contrasts = {
        a + "-" + b: describe(linear_combination((1, q[a]), (-1, q[b]))) for a, b in combinations(BATHS, 2)
    }
    forecast = report(
        scope="conditional terminal enthalpy, isolated ingredients only",
        origin=request["origin"],
        pressure_kPa="101",
        formulation=inv["formulation_id"],
        issued_sha256=inv["reports_sha256"],
        inputs_sha256=history.digest(request),
        code_sha256={
            Path(f).name: sha256(Path(f).read_bytes()).hexdigest()
            for f in (__file__, trace.__file__, inventory.__file__)
        },
        ref_K=ref,
        reference_J=describe(base),
        paths=paths,
        forecasts=values,
        differences_J_active_g=contrasts,
        control=dict(declared, states=list(declared["states"])),
        residual_width_limit_J_g=str(history.WIDTH["heat_J_g"]),
        direct=DomainError("pending direct comparison", DIRECT).detail,
    )
    return dict(forecast, commitment=history.digest(forecast))


def compare(request, commitment, release):
    frozen = freeze(request)
    check(commitment == frozen["commitment"], "changed control or enthalpy lock", DIRECT)
    held = frozen["control"]
    k = held["bath_K"]
    observed = anchor(release, held, frozen["origin"], "direct", request["MTC_g"])
    work = trace.band(release["trace"]["budgets"]["terminal"]["work_in_J"])
    allowed = band(read(request["device_work_J"][k]))
    check(allowed[0] <= work[0] <= work[1] <= allowed[1], "work outside frozen range", DIRECT)
    forecast = frozen["forecasts"][k]["delta_H_J_active_g"]
    lo, hi = map(F, forecast["interval"])
    direct = describe(linear_combination((F(1, 100), observed)))
    x, y = map(F, direct["interval"])
    residual = x - hi, y - lo
    agreement = residual[0] <= 0 <= residual[1]
    resolved = residual[1] - residual[0] <= F(frozen["residual_width_limit_J_g"])
    return report(
        scope="single held isothermal comparison only",
        origin=frozen["origin"],
        commitment=commitment,
        release_sha256=history.digest(release),
        bath_K=k,
        predicted_J_active_g=forecast,
        direct_J_active_g=direct,
        residual_J_active_g=trace.strings(residual),
        compatible=agreement,
        resolved=resolved,
        stop=None
        if agreement and resolved
        else DomainError(
            "disjoint cycle" if not agreement else "insufficient resolution", PATH + " " + DIRECT
        ).detail,
        independent_validation="pending",
    )


def main():
    data = io.read()
    if set(data) == {"request", "commitment", "release"}:
        return compare(**data)
    return freeze(data)


if __name__ == "__main__":
    trace.trial.run(main)
