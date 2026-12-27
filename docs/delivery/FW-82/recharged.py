"""Compare signed heat after recharge with retained melting heat at the same visits.

A single instrument zero applies across *both* programs. One unknown proportionality
per program allows each contact coupon and its DSC sister to have different dimensions.
"""
from fractions import Fraction as F
from itertools import chain, product
import re
from typing import NamedTuple


class Visit(NamedTuple):
    cycle: int
    dsc: tuple
    area: tuple  # indicated J/m² including visit-specific errors, before removing the common zero


def constraints(visits):
    """Lower bounds m*z+c on the extra error d, with z the integrated meter zero.

    For DSC [x,X] and indicated heat [y,Y] there must be a scale s>0 with
    s*X >= y-z-e*d and s*x <= Y-z+e*d. The initial visit has e=0, the rest
    have e=1. Eliminate s by comparing every lower bound with every upper
    bound. The strictly positive reference enforces positivity of s.
    """
    for i, (_, (x, X), (y, Y)) in enumerate(visits):
        if x == 0:
            yield F(1), -Y
        if X == 0:
            yield F(-1), y
            continue
        for j, (_, (u, _), (_, V)) in enumerate(visits):
            if u > 0 and (i or j):
                divisor = u * (i != 0) + X * (j != 0)
                yield (X-u)/divisor, (u*y-X*V)/divisor


def witness(visits, zero, extra):
    """One exact scale and all the areas it would require, including the unchanged reference."""
    scale = max((y-zero-(extra if i else 0))/X for i, (_, (_, X), (y, _)) in enumerate(visits) if X)
    points = []
    for i, (cycle, (x, X), (y, Y)) in enumerate(visits):
        allowed = extra if i else F(0)
        melt = max(x, (y-zero-allowed)/scale)
        target = scale*melt + zero
        departure = target - min(Y, max(y, target))
        if not (scale > 0 and x <= melt <= X and abs(departure) <= allowed):
            raise ArithmeticError("could not reconstruct the proportional contact example")
        points.append(dict(cycle_index=cycle, melting_mJ=str(melt), required_indicated_J_m2=str(target),
                           outside_interval_J_m2=str(departure)))
    return dict(indicated_J_m2_per_mJ=str(scale), points=points)


def fit(series, integrated_zero, duration, crossings):
    """A convex piecewise linear cost. Its minimum occurs at a boundary or a bend."""
    lines = [(F(0), F(0))]
    for visits in series.values():
        lines.extend(constraints(visits))
    lo, hi = integrated_zero
    ends = ((max(m*z + c for m, c in lines), z) for z in integrated_zero)
    bends = ((v, z) for z, v in crossings(lines) if lo <= z <= hi)
    extra, zero = min(chain(ends, bends))
    return dict(proportional_changes_possible=extra == 0, minimum_extra_J_m2=str(extra),
                minimum_extra_mean_W_m2=str(extra/duration), example_zero_W_m2=str(zero/duration),
                example={kind: witness(visits, zero, extra) for kind, visits in series.items()})


def hull(values):
    values = list(values)
    return [str(min(values)), str(max(values))]


def observed(visits, integrated_zero, gain):
    reference = visits[0]
    rows = []
    for v in visits:
        corrected = hull(g*(h-z) for g, h, z in product(gain, v.area, integrated_zero))
        # One zero in numerator and denominator. At fixed endpoints the
        # fraction is monotone or constant in z, even if the later heat is negative.
        ratios = [100*(h-z)/(b-z) for h, b, z in product(v.area, reference.area, integrated_zero)]
        latent = [100*x/X for x, X in product(v.dsc, reference.dsc)]
        if v.cycle == 0:
            ratios = latent = [F(100)]
        rows.append(dict(cycle_index=v.cycle, indicated_J_m2=hull(v.area), front_J_m2=corrected,
                         front_percent=hull(ratios), melting_percent=hull(latent),
                         front_minus_melting_pp=hull(p-q for p, q in product(ratios, latent))))
    return rows


KINDS = ("thermal", "mechanical")
CHECK = ("Supply a complete paired signed flux record after the same recharge at every checkpoint. "
         "Check the meter gain, indicated zero and integration errors in CYCLING.md.")
MATCH = "Link each contact coupon to its DSC sister, exact TOML digest, preparation and complete visit list."
SCHEMA = "FCHEM-IO-SCHEMA-INVALID"
POOLED = "FCHEM-ID-POOLED-METHOD"
DOMAIN = "FCHEM-PROT-EXTRACT-UNDEFINED"
SCOPE = ("Net front heat is signed. Equal fractions would not identify the heat stored in the phase change. "
         "The example shows what proportional changes would require, including any extra error. "
         "It does not change a measurement or set a product threshold.")


class Invalid(ValueError):
    def __init__(self, reason, code=SCHEMA, action=CHECK):
        super().__init__(reason)
        self.code, self.action = code, action


def check(condition, *reason):
    if not condition:
        raise Invalid(*reason)


def fields(row, names, what):
    check(isinstance(row, dict) and row.keys() == set(names.split()), "Unexpected or missing fields in " + what)


def number(v):
    check(isinstance(v, str) and re.fullmatch(r"-?[0-9]{1,12}(?:\.[0-9]{1,12})?", v),
          "Use quoted decimal values for fluxes, contact settings, times and calibration")
    return F(v)


def bounds(values):
    check(isinstance(values, list) and len(values) == 2, "Expected two interval endpoints")
    lo, hi = map(number, values)
    check(lo <= hi, "Reversed measurement interval")
    return lo, hi


def duty(settings, named):
    fields(settings, "rest_s rest_K contact_s initial_foam_K initial_probe_K pressure_Pa compressive_strain "
           "resistance_m2_K_W area_m2 initial_temperature_field contact_condition rear_boundary", "contact duty")
    for key in ("rest_s", "rest_K", "contact_s", "initial_foam_K", "initial_probe_K", "pressure_Pa", "area_m2"):
        check(number(settings[key]) > 0, f"{key} must be positive", DOMAIN)
    check(0 <= number(settings["compressive_strain"]) < 1 and number(settings["resistance_m2_K_W"]) >= 0,
          "Require fractional compression in [0, 1) and nonnegative contact resistance", DOMAIN)
    for key in ("initial_temperature_field", "contact_condition", "rear_boundary"):
        check(named(settings[key]), "Describe the " + key)
    return number(settings["contact_s"])


def calibration(meter, named, duration):
    fields(meter, "source direction gain zero_W_m2", "shared calibration")
    check(named(meter["source"]) and meter["direction"] == "into-foam",
          "Supply the common calibration and signed flux positive into the foam", DOMAIN)
    gain = bounds(meter["gain"])
    check(gain[0] > 0, "The common contact gain must be positive", DOMAIN)
    zero = tuple(duration*x for x in bounds(meter["zero_W_m2"]))
    return gain, zero


def integrate(rows, duration, cycle=None):
    """Integrate signed interval means, not samples of an interpolated flux curve."""
    check(isinstance(rows, list) and 1 <= len(rows) <= 4096, "Supply 1 to 4096 bins per visit")
    where = "at the paired contact" if cycle is None else f"at cycle {cycle}"
    previous = a = b = F(0)
    for row in rows:
        check(isinstance(row, list) and len(row) == 4,
              "Each bin needs start s, end s and both fluxes in the declared order")
        start, end, left, right = map(number, row)
        check(previous == start < end, f"Gap, overlap or nonpositive duration {where}", DOMAIN)
        a += (end-start)*left
        b += (end-start)*right
        previous = end
    check(previous == duration, f"Flux does not cover the contact {where}", DOMAIN)
    return a, b


def read(doc, programs, series, named, crossings):
    fields(doc, "schema origin source programs duty meter visits", "recharged contact record")
    check(doc["schema"] == "fchem.recharged-contact.v1" and named(doc["source"]),
          "Supply a source and the fchem.recharged-contact.v1 schema")
    fields(doc["programs"], "thermal mechanical", "contact coupons")
    specimens = {p["specimen"] for p in programs.values()}
    for kind in KINDS:
        card, arm = doc["programs"][kind], programs[kind]
        fields(card, "contact_coupon dsc_specimen dsc_input_blake3 relationship", kind)
        check(doc["origin"] == arm["origin"] and card["dsc_specimen"] == arm["specimen"]
              and card["dsc_input_blake3"] == arm["input_blake3"] and named(card["relationship"])
              and named(card["contact_coupon"]) and card["contact_coupon"] not in specimens,
              "Wrong coupon, missing relationship, origin or scan digest for " + kind, POOLED, MATCH)
        specimens.add(card["contact_coupon"])
    duration = duty(doc["duty"], named)
    meter = doc["meter"]
    gain, zero = calibration(meter, named, duration)
    checkpoints = programs["thermal"]["cycles"]
    check(isinstance(doc["visits"], list) and len(doc["visits"]) == len(checkpoints),
          "A contact visit is required at every scan", POOLED, MATCH)
    data = {kind: [] for kind in KINDS}
    for i, row in enumerate(doc["visits"]):
        fields(row, "cycle_index interval_means_W_m2 residual_J_m2", "contact visit")
        index = row["cycle_index"]
        check(type(index) is int and index == checkpoints[i]["cycle_index"],
              f"Contact checkpoint {i+1} does not match the two scans", POOLED, MATCH)
        fields(row["residual_J_m2"], "thermal mechanical", "integration error")
        totals = integrate(row["interval_means_W_m2"], duration, index)
        for kind, total in zip(KINDS, totals, strict=True):
            area = tuple(total+x for x in bounds(row["residual_J_m2"][kind]))
            check(i or area[0] > zero[1], "Initial net front heat could be zero or negative for " + kind,
                  DOMAIN, "Establish positive initial absorption over the entire zero and error intervals.")
            data[kind].append(Visit(index, series[kind][i], area))
    results = {}
    for kind, visits in data.items():
        results[kind] = dict(doc["programs"][kind], observations=observed(visits, zero, gain),
                             alone=fit({kind: visits}, zero, duration, crossings))
    return dict(source=doc["source"], duty=doc["duty"], meter=meter, programs=results,
                joint=fit(data, zero, duration, crossings), scope=SCOPE)


def summary(contact, span):
    lines = ["", "Contact after recharge | signed heat into foam | " + contact["input_blake3"]]
    for name, arm in contact["programs"].items():
        lines.extend([f"{name} {arm['contact_coupon']} | {arm['relationship']}",
                      "cycles | net front J/m² | front % | melting % | front minus melting (percentage points)"])
        for row in arm["observations"]:
            lines.append(f"{row['cycle_index']} | {span(row['front_J_m2'])} | {span(row['front_percent'])} | "
                         f"{span(row['melting_percent'])} | {span(row['front_minus_melting_pp'])}")
        lines.append(f"Extra error needed for this program alone: {arm['alone']['minimum_extra_J_m2']} J/m²")
    joint = contact["joint"]
    lines.extend([f"Least extra error for both: {joint['minimum_extra_J_m2']} J/m² per later contact "
                  f"at a shared meter zero of {joint['example_zero_W_m2']} W/m².",
                  "Proportional changes are " + ("possible." if joint["proportional_changes_possible"]
                                                 else "impossible within the given limits."),
                  contact["scope"]])
    return lines
