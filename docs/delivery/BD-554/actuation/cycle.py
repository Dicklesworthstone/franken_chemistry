"""Conservative two-port cycle accounting for a single synchronized specimen record.

The independent-port recovery efficiency applies to returned energy after splitting
each port's sign. A bidirectional shared converter may have a different budget.
"""
import hashlib
import json
import math
from pathlib import Path
import sys

LIMIT = 4*1024*1024
COLUMNS = ["t_s", "shortening_m", "tension_N", "temperature_K", "v1_V", "i1_A", "v2_V", "i2_A", "contact"]
BOUNDS = ["x_m", "force_N", "temperature_K", "voltage_V", "current_A",
          "mechanical_quadrature_J", "electrical_quadrature_J", "unresolved_storage_J"]
CONVENTION = "FCHEM-IO-ANALYTICAL-CONVENTION"
EXTRACT = "FCHEM-PROT-EXTRACT-UNDEFINED"
BUDGET = "FCHEM-RUNG-BUDGET"
BOX = "FCHEM-PROT-OUT-OF-BOX"
UNCERTAIN = "FCHEM-CLM-UNSTATED-UNCERTAINTY"


class Refused(ValueError):
    def __init__(self, code, reason, action):
        super().__init__(reason)
        self.result = dict(status="Refused", code=code, reason=reason, next=action, grants=[], admitted=False)


def check(allowed, reason, action, code=CONVENTION):
    if not allowed:
        raise Refused(code, reason, action)


def unique(items):
    data = dict(items)
    check(len(items) == len(data), "duplicate JSON key", "Supply one value per key.")
    return data


def number(x):
    return type(x) in (int, float) and abs(x) <= 1.e12 and math.isfinite(x)


def split(v0, i0, v1, i1, dt, *, unit=1.):
    """Integrate two linear interpolants across both signs. Pass Fraction(1) for rational arithmetic."""
    zero = 0*unit
    times = [zero, unit]
    for a, b in ((v0, v1), (i0, i1)):
        if a*b < 0:
            times.append(unit*a/(a-b))
    times.sort()

    def power(t):
        return (v0+t*(v1-v0))*(i0+t*(i1-i0))
    positive, returned = zero, zero
    for a, b in zip(times, times[1:]):
        energy = dt*(b-a)*(power(a)+4*power((a+b)/2)+power(b))/6
        positive += max(zero, energy)
        returned += max(zero, -energy)
    return positive, returned


def analyze(raw):
    check(0 < len(raw) <= LIMIT, "record size", "Supply one complete cycle up to 4 MiB.", BUDGET)
    try:
        doc = json.loads(raw.decode("utf8"), object_pairs_hook=unique)
    except Refused:
        raise
    except (ValueError, RecursionError) as exc:
        raise Refused(CONVENTION, "invalid record", "Supply one UTF-8 JSON object.") from exc
    check(isinstance(doc, dict) and doc.get("schema") == "quiet.cycle.v1" and
          doc.get("columns") == COLUMNS and doc.get("positive_current") == "into_device",
          "missing units, time base or polarity", "Use the declared columns and inward current on both ports.")
    check(all(type(doc.get(s)) is str and 0 < len(doc[s].strip()) <= 200
              for s in ("specimen", "state", "protocol", "uncertainty_source")) and
          doc.get("source") in ("synthetic", "external"),
          "missing specimen, state, protocol or uncertainty source",
          "Identify one specimen, state, procedure and simultaneous error budget.", UNCERTAIN)
    errors = doc.get("absolute_bounds")
    check(isinstance(errors, dict) and sorted(errors) == sorted(BOUNDS) and
          all(number(v) and v >= 0 for v in errors.values()), "incomplete or invalid uncertainty",
          "Supply all sample, quadrature and internal energy bounds in SI.", UNCERTAIN)
    check(set(doc) == set("schema columns source specimen state protocol positive_current uncertainty_source "
                          "absolute_bounds recovery samples".split()), "unexpected fields",
          "Use the v1 schema. Separate channels or instruments require an explicit conversion.")
    if doc["source"] == "external":
        check(all(errors[k] > 0 for k in BOUNDS), "zero uncertainty on an external trace",
              "Bound instrumentation, phase, interpolation and residual energy independently.", UNCERTAIN)
    eta = doc["recovery"]
    check(number(eta) and 0 <= eta <= 1., "invalid recovery", "Specify recovered fraction in [0,1].", BOX)
    data = doc["samples"]
    check(isinstance(data, list) and 5 <= len(data) <= 32768, "record length",
          "Use 5 to 32768 synchronized samples including both endpoints.", BUDGET)
    for row in data:
        check(isinstance(row, list) and len(row) == len(COLUMNS) and all(number(x) for x in row[:-1])
              and type(row[-1]) is int and row[-1] in (0, 1), "ambiguous sample",
              "Check signal units, finite samples and binary contact observations.")
        check(row[2] >= 0 and row[3] > 0, "negative tension or nonpositive temperature",
              "Supply the tensile load and absolute temperature of this cycle.", BOX)
    start, end = data[0], data[-1]
    tol = [errors[k] for k in ("x_m", "force_N", "temperature_K", "voltage_V", "current_A",
                               "voltage_V", "current_A")]
    check(start[-1] == end[-1] and all(abs(start[j]-end[j]) <= 2*e for j, e in enumerate(tol, 1)),
          "cycle endpoints disagree", "Measure through reset and check both ports, temperature and contact.", EXTRACT)
    work, increments, forces = [], [], []
    ports = [dict(delivered_J=0., returned_J=0., charge_C=0.) for _ in range(2)]
    ev, ei = errors["voltage_V"], errors["current_A"]
    electric_error = errors["electrical_quadrature_J"]
    for left, right in zip(data, data[1:]):
        dt = right[0]-left[0]
        check(dt > 0., "unordered time", "Use strictly increasing times from the common acquisition clock.")
        dx, force = right[1]-left[1], .5*(left[2]+right[2])
        work.append(dx*force)
        increments.append(dx)
        forces.append(force)
        for port, j in zip(ports, (4, 6), strict=True):
            v, i, w, k = left[j], left[j+1], right[j], right[j+1]
            pos, neg = split(v, i, w, k, dt)
            port["delivered_J"] += pos
            port["returned_J"] += neg
            port["charge_C"] += .5*(i+k)*dt
            electric_error += dt*(ev*max(abs(i), abs(k)) + ei*max(abs(v), abs(w)) + ev*ei)
    # Shared sample displacement errors telescope; force errors need total variation.
    dx, df = errors["x_m"], errors["force_N"]
    adjustment = math.fsum(abs(a-b) for a, b in zip(forces, forces[1:]))+abs(forces[0])+abs(forces[-1])
    mechanical_error = (errors["mechanical_quadrature_J"] + dx*adjustment +
                        df*math.fsum(abs(u) + 2*dx for u in increments))
    mechanical = math.fsum(work)
    positive, returned = (math.fsum(p[k] for p in ports) for k in ("delivered_J", "returned_J"))
    electrical = positive-returned
    # Endpoint compatibility is necessary but cannot establish latent energy closure.
    stored = errors["unresolved_storage_J"]
    check(mechanical-mechanical_error <= electrical+electric_error+stored, "unexplained energy gain",
          "Account for preload, heat, storage and omitted ports. Check polarity and synchronization.", EXTRACT)
    return dict(schema="quiet.cycle.result.v1", status="Estimated", admitted=False, grants=[],
                sha256=hashlib.sha256(raw).hexdigest(), source=doc["source"], specimen=doc["specimen"],
                state=doc["state"], period_s=end[0]-start[0], ports=ports, recovery=eta,
                net_mechanical_J=mechanical, positive_mechanical_J=math.fsum(max(0., x) for x in work),
                return_mechanical_J=math.fsum(max(0., -x) for x in work),
                mechanical_error_J=mechanical_error, net_electrical_J=electrical,
                electrical_error_J=electric_error, gross_J=positive, returned_J=returned,
                source_J=positive-eta*returned, residual_J=electrical-mechanical,
                positive_beyond_storage=mechanical > mechanical_error+stored,
                peak_temperature_change_K=max(abs(row[3]-start[3]) for row in data),
                release_transitions=sum(a[-1] > b[-1] for a, b in zip(data, data[1:])),
                scope="Endpoint-compatible trace only. Internal state closure and mechanism require independent evidence.")


def main():
    try:
        check(len(sys.argv) == 2, "one file required", "Supply the path to one cycle JSON file.")
        with Path(sys.argv[1]).open("rb") as file:
            result = analyze(file.read(LIMIT+1))
    except Refused as error:
        result = error.result
    except OSError:
        result = Refused(CONVENTION, "record unavailable", "Provide a readable local file.").result
    print(json.dumps(result, allow_nan=False, indent=2))
    return 2 if result["status"] == "Refused" else 0


if __name__ == "__main__":
    sys.exit(main())
