"""Bound an in-window DMA reading or step-strain hold over temperature laws.

Used by superpose.py after fitting all discrete histories. The temperature-law
window, master bands, solver and pivot allowance belong to that same run.
"""
from decimal import Context, Decimal, localcontext
from fractions import Fraction as F
from pathlib import Path
import runpy

BAND = "FCHEM-PROT-OUT-OF-BAND"
TTS = "FCHEM-PROT-TTS-INVALID"
NEXT = "Measure a sweep at the requested temperature, including the requested frequency."
HOLD_NEXT = ("Measure relaxation at this duration on the same specimen at the requested temperature "
             "and strain. Extend DMA coverage around the reciprocal duration.")
CYCLIC_HOLD_NEXT = ("Measure relaxation at this temperature, strain and duration on the same specimen. "
                    "Extend DMA coverage around 1/(2πt) Hz for a hold lasting t seconds.")


def exponential(power):
    """Outward bounds on ten raised to a bounded rational exponent."""
    if power.denominator == 1:
        value = F(10)**int(power)
        return value, value
    with localcontext(Context(prec=48)):
        ln = Decimal(10).ln()
        a, b = sorted([power*F(ln.next_minus()), power*F(ln.next_plus())])
        # Round each rational product outward on conversion to Decimal,
        # then bracket the correctly rounded exponential by its neighbours.
        low = (Decimal(a.numerator)/Decimal(a.denominator)).next_minus()
        high = (Decimal(b.numerator)/Decimal(b.denominator)).next_plus()
        return F(low.exp().next_minus()), F(high.exp().next_plus())


def covered(lo, hi, bands):
    """A gap between the measured bands must never count as support."""
    left = lo
    for start, end in sorted(bands):
        if start > left:
            return False
        if end >= hi:
            return True
        left = max(left, end)
    return False


def families(alt, temperatures, ref, t, tolerance, laws):
    reports = alt["laws"]
    arr, wlf = reports["arrhenius"], reports["wlf"]
    if "unresolved" in (arr["status"], wlf["status"], reports["constant"]):
        return None
    bounds = {}
    if reports["constant"] == "compatible":
        bounds["constant"] = F(0), F(0)
    if arr["status"] == "compatible":
        vals = [F(k)*(ref-t)/(t*ref) for k in arr["k_outer_K"]]
        bounds["arrhenius"] = min(vals), max(vals)
    if wlf["status"] == "compatible":
        factors = list(map(F, alt["a_T"]))
        _, _, offsets = laws["coordinates"](temperatures, factors, ref)
        domain = tuple(F(x) if x is not None else None for x in wlf["c2_outer_K"])
        bounds["wlf"] = laws["wlf_envelope"](offsets, domain, tolerance, t-ref)
    return bounds


def frequency_windows(alt, index, temperatures, ref, thermal, rates, tolerance, laws, dma):
    """Reduced frequency intervals for one retained shift vector, in its own units."""
    cold, warm = thermal
    left_w, right_w = rates
    support = [tuple(map(F, row)) for row in alt["reduced_bands_rad_s"]]
    if cold == warm and cold in temperatures:
        shift = F(alt["a_T"][temperatures.index(cold)])
        left, right = shift*left_w, shift*right_w
        if not covered(left, right, support):
            raise dma["Refused"](f"Cannot establish frequency coverage on shift vector {index}.", BAND, NEXT)
        return [(left, right)], {}

    at_cold = families(alt, temperatures, ref, cold, tolerance, laws)
    if at_cold is None:
        raise dma["Refused"](f"Shift vector {index} has an unresolved temperature-law comparison.", TTS, NEXT)
    if not at_cold:
        raise dma["Refused"](f"No supported law fits shift vector {index}.", TTS, NEXT)
    # Each admitted log shift is nonincreasing: constant, positive activation
    # energy, or positive WLF coefficients above the pole. Use the full log
    # discrepancy right up to a recorded isotherm on either side. An exact
    # recorded shift alone would miss these one-sided limits.
    at_warm = at_cold if warm == cold else families(alt, temperatures, ref, warm, tolerance, laws)
    detail, intervals = {}, []
    for name, (_, high) in at_cold.items():
        low, high = at_warm[name][0]-tolerance, high+tolerance
        incompatible = f"Cannot establish frequency coverage for {name} on shift vector {index}."
        # Rates above 1e-14 and below 1e14 cannot fit reduced bands in
        # [1e-24, 1e26] at more extreme shifts. Bound exponentiation too.
        if low < -40 or high > 40:
            raise dma["Refused"](incompatible, BAND, NEXT)
        left, right = left_w*exponential(low)[0], right_w*exponential(high)[1]
        if not covered(left, right, support):
            raise dma["Refused"](incompatible, BAND, NEXT)
        intervals.append((left, right))
        detail[name] = dict(log10_a_T=[str(low), str(high)], reduced_omega_rad_s=[str(left), str(right)])
    return intervals, detail


def master_rows(alt):
    return [(F(row["omega_rad_s"]), *map(F, row["storage_Pa"]), *map(F, row["loss_Pa"]))
            for row in alt["master"]]


def project(alt, intervals, times, scale, dma, budget):
    result = dma["bound_reading"](master_rows(alt), intervals, times, scale, budget)
    if result is None:
        raise ValueError("a previously compatible master no longer fits")
    return result


def hold_projection(alt, intervals, times, scale, dma, hold, budget, *, pair_bounds, cyclic=False):
    """A temperature shift multiplies each time constant. Follow t/a, never a*t."""
    rows = master_rows(alt)
    # Intervals enclose a_T / t (angular) or a_T / (2*pi*t) (cyclic).
    # Relaxation decreases, so only the two extreme durations matter.
    early = 1 / max(hi for _, hi in intervals)
    late = 1 / min(lo for lo, _ in intervals)
    lo, hi, w_lo, w_hi, details = hold["hold_bounds"](rows, early, late, pair_bounds=pair_bounds, scale=scale)
    late_cost = hold["coefficients"](late, times)
    early_cost = late_cost if early == late else hold["coefficients"](early, times)
    lower, upper = late_cost[0], early_cost[1]
    a, b = dma["constraints"](rows, times)
    pairs = dma["project"](a, b, [lower, upper], budget)
    if pairs is None:
        raise ValueError("a previously compatible master no longer fits")
    smallest, largest = pairs[0][0], pairs[1][1]
    # Both enclosures apply on the grid. Intersect after rounding the
    # exponentials outwards. No joint attainment of law endpoints is assumed.
    dot = dma["LP"]["dot"]
    left = max(lo, dot(lower, smallest))
    right = min(hi, dot(upper, largest))
    # The outer envelope must contain both feasible grid examples at
    # the extreme reduced times, allowing for outward decay rounding.
    if left > right or lo > dot(late_cost[1], smallest) or hi < dot(early_cost[0], largest):
        raise ValueError("inconsistent hold bounds")
    # In cyclic coordinates early uses the lower 2*pi bound and late
    # the upper. Cancel those same factors to report t / a_T in seconds.
    if cyclic:
        early, late = early/dma["RAD_LO"], late/dma["RAD_HI"]
    return dict(reduced_seconds=[str(early), str(late)], supporting_omega_rad_s=[w_lo, w_hi],
                arbitrary_times_Pa=[str(scale*lo), str(scale*hi)],
                grid_Pa=[str(scale*left), str(scale*right)], **details)


def hold_answer(query, pending, record, times, scale, floor, dma, budget):
    hold = runpy.run_path(str(Path(__file__).with_name("hold.py")))
    cyclic = "instrument" in record
    predictions = [dict(a_T=alt["a_T"], families=detail,
                        **hold_projection(alt, intervals, times, scale, dma, hold, budget,
                                          pair_bounds=query.get("pair_bounds", False), cyclic=cyclic))
                   for alt, intervals, detail in pending]
    strain = F(record["strain_fraction"])

    def combine(key):
        lo = min(F(p[key][0]) for p in predictions)
        hi = max(F(p[key][1]) for p in predictions)
        decision = "all_meet" if lo >= floor else "all_below" if hi < floor else "unresolved"
        return dict(relaxation_Pa=[str(lo), str(hi)], step_stress_Pa=[str(strain*lo), str(strain*hi)],
                    decision=decision)

    if query.get("pair_bounds"):
        query["single_reading"] = combine("single_reading_Pa")
    grid = ("The grid bound uses the listed reference peaks in Hz." if cyclic else
            "The grid bound restricts the reference times to tau_s.")
    return dict(query, claim_class="Estimated", strain_fraction=str(strain),
                arbitrary_times=combine("arbitrary_times_Pa"), grid=combine("grid_Pa"),
                alternatives=predictions, product_verdict="Indeterminate",
                scope="Constant temperature, small step at the sweep strain, same shift discrepancy. "
                      "Both bounds use only the shift vectors retained on the declared grid. "
                      "At those shifts arbitrary_times allows unlisted nonnegative Maxwell modes. "
                      f"{grid} No tack or lifetime inference.",
                next_action=CYCLIC_HOLD_NEXT if cyclic else HOLD_NEXT)


def prepare_query(record, request, laws, dma, *, hold_floor=None, pair_bounds=False, lab=None):
    """Determine all supported reduced bands before projecting any material responses."""
    t, w, density = request
    ref = F(record["reference_K"])
    temperatures = [F(row["temperature_K"]) for row in record["isotherms"]]
    recorded = lab is not None and t in temperatures
    if recorded:
        row = record["isotherms"][temperatures.index(t)]
        scale = F(row["b_T"])
        density = row["density_kg_m3"]
    else:
        scale = F(1) if record["vertical_shift"] == "none" else t/ref
        if density is not None:
            scale *= density/F(record["isotherms"][temperatures.index(ref)]["density_kg_m3"])
    query = dict(b_T=str(scale), density_kg_m3=None if density is None else str(density), admitted=False, grants=[])
    if lab is None:
        left_w = right_w = w
        query.update(temperature_K=str(t), omega_rad_s=str(w))
    else:
        if "instrument" in record:
            # All fitted frequencies are already cycles/s. The angular interval
            # in the request is for reporting only, never a second conversion.
            left_w = right_w = F(lab["frequency_Hz"])
        else:
            left_w, right_w = map(F, lab["omega_bounds_rad_s"])
        query.update(lab, recorded_temperature=recorded)

    if hold_floor is not None:
        query.update(seconds=str(1/w), floor_Pa=str(hold_floor))
        reciprocal = query.pop("omega_rad_s")
        if "instrument" in record:
            left_w, right_w = w/dma["RAD_HI"], w/dma["RAD_LO"]
            query["reciprocal_frequency_bounds_Hz"] = [str(left_w), str(right_w)]
        else:
            query["reciprocal_duration_rad_s"] = reciprocal
        if pair_bounds:
            query["pair_bounds"] = True

    def refuse(code, reason):
        action = NEXT
        if hold_floor is not None:
            action = CYCLIC_HOLD_NEXT if "instrument" in record else HOLD_NEXT
        return dict(query, claim_class="Refused", code=code, reason=reason, next_actions=[action]), []

    tolerance = None
    if not recorded:
        if not temperatures[0] < t < temperatures[-1] or t in temperatures:
            action = ("For a recorded sweep use --temperature and --omega." if hold_floor is None else
                      "For a recorded temperature use hold.py on its sweep.")
            return refuse(dma["OUTSIDE"], "Choose an unmeasured temperature strictly between the recorded limits. "
                          + action)
        tolerance = F(record["law_check"]["max_error_log10"])
    pending = []
    for index, alt in enumerate(record["alternatives"], 1):
        try:
            intervals, detail = frequency_windows(alt, index, temperatures, ref, (t, t),
                                                  (left_w, right_w), tolerance, laws, dma)
        except dma["Refused"] as exc:
            return refuse(exc.code, str(exc))
        pending.append((alt, intervals, detail))
    return query, pending


def predict(record, request, laws, dma, budget, *, hold_floor=None, pair_bounds=False, lab=None,
            unlisted_times=False, target=None):
    query, pending = prepare_query(record, request, laws, dma, hold_floor=hold_floor,
                                   pair_bounds=pair_bounds, lab=lab)
    if not pending:
        return query
    times = list(map(F, record["tau_s"]))
    scale = F(query["b_T"])
    recorded = query.get("recorded_temperature", False)
    if hold_floor is not None:
        return hold_answer(query, pending, record, times, scale, hold_floor, dma, budget)

    predictions = []
    for alt, intervals, detail in pending:
        if target is None:
            bounds = project(alt, intervals, times, scale, dma, budget)
        else:
            # A shared witness is meaningful only for one exact reduced frequency.
            left, right = intervals[0]
            if not recorded or left != right:
                raise ValueError("joint target requires an exact frequency at a recorded temperature")
            bounds = dma["solve"](master_rows(alt), times, left, budget, target, vertical=scale)
            if bounds is None:
                raise ValueError("a previously compatible master no longer fits")
            for name in ("storage", "loss"):
                bounds[name+"_Pa"] = [bounds[name][end][name+"_Pa"] for end in ("low", "high")]
        if unlisted_times:
            bounds["arbitrary_times"] = dma["unlisted_bounds"](master_rows(alt), intervals, scale, bounds.get("target"))
        if recorded:
            bounds["reduced_omega_rad_s"] = list(map(str, intervals[0]))
        else:
            bounds["families"] = detail
        predictions.append(dict(a_T=alt["a_T"], **bounds))
    for prop in ("storage_Pa", "loss_Pa"):
        query[prop] = [str(min(F(p[prop][0]) for p in predictions)), str(max(F(p[prop][1]) for p in predictions))]
    if target is not None:
        query["target"] = dma["target_union"](predictions, target)
    if unlisted_times:
        query["arbitrary_times"] = dma["unlisted_union"](predictions, query.get("target"))
    if recorded:
        return dict(query, claim_class="Estimated", alternatives=predictions,
                    scope="Recorded temperature. Outer bounds over every surviving shift and spectrum "
                          "on the declared grid. No temperature law required.", next_action=NEXT)
    return dict(query, claim_class="Estimated", alternatives=predictions,
                scope="Conditional outer ranges over all surviving shifts, laws and nonnegative spectra. "
                      "The same log10 discrepancy is assumed at the new temperature. Loss bounds can be loose. "
                      "No joint target decision or validation.", next_action=NEXT)
