"""Compare one dry interface cycle with charge, transport, finite-heat and matched mechanical controls.

An unknown branch does not conceal a contradiction in another branch. Nothing here
establishes the mechanism, authenticates a measurement or admits material data.
"""
import hashlib
from decimal import Decimal, localcontext
from fractions import Fraction
from functools import cache
from math import exp, expm1, fsum, pi
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
reader = runpy.run_path(str(D/"measurement.py"))
cycle, check, Refused, interval, minus = (reader[k] for k in ("cycle", "check", "Refused", "interval", "minus"))
portfolio = runpy.run_path(str(D/"portfolio.py"))
SCHEMA = "quiet.dry_cycle.v1"
TEXT = ("specimen", "state", "protocol", "rights_basis", "bounds_source")
CLOCK = ("drive_us", "isolate_us", "return_us")
FIELDS = {*TEXT, *CLOCK, "schema", "source", "medium", "area_mm2", "thickness_nm", "pitch_nm", "gap_nm",
          "role", "charge", "thermal", "panel", "residual_uC_m2"}
CHARGES = ("drive_nC", "counter_drive_nC", "return_nC", "counter_return_nC")
ISOLATED = ("isolate_nC", "counter_isolate_nC")
TRANSPORT = ("density_mol_m3", "switched_nm", "path_nm", "drive_D_nm2_s", "return_D_nm2_s")
THERMAL = ("hot_mK", "sink_mK", "drop_mK", "capacity_uJ_K", "supplied_uJ", "rejected_uJ", "work_uJ")
ARMS = ("active", "friction", "field", "heated", "swollen", "combined")
STATES = ("before", "driven", "isolated", "returned")
COLUMNS = ("traction_Pa", "opening_uJ_m2", "normal_Pa", "humidity_ppm", "temperature_mK", "swelling_nm", "bias_mV")
ONE = 10**6


def unknown(reason, action, code=None):
    return dict(state="Unknown", code=code or cycle["EXTRACT"], reason=reason, next=action)


def common(boxes):
    lo, hi = max(x[0] for x in boxes), min(x[1] for x in boxes)
    return (lo, hi) if lo <= hi else None


@cache
def slab():
    return runpy.run_path(str(D/"slab.py"))


def swing(a, b):
    """Two periodic diffusion steps. Each modal deficit decreases with increasing Fourier number."""
    if not 1.e-5 <= min(a, b) <= max(a, b) <= 1.e5:
        raise ValueError("unresolved diffusion regime")
    # For a=b this is the Q26 tanh series. Preserve the fast modes by summing the deficit.
    if a == b:
        return slab()["swing"](a, 1024)
    def deficit(n):
        k = ((n+.5)*pi)**2
        sa, sb = -expm1(-k*a), -expm1(-k*b)
        return 2./k*(1.-sa*sb/(-expm1(-k*(a+b))))
    # All remaining weights sum to at most one, each deficit <= exp(-ka)+exp(-kb).
    if 2*exp(-((1024.5*pi)**2)*min(a, b)) > 1.e-10:
        raise ValueError("insufficient modes for inventory")
    return 1.-fsum(deficit(n) for n in range(1024))


def one_step(fo):
    """Best possible mean swing at this Fo if the opposite half-cycle equilibrates completely."""
    def term(n):
        k = ((n+.5)*pi)**2
        return 2./k*exp(-k*fo)
    return 1.-fsum(term(n) for n in range(1024))


def finite_reach(doc, c, swing_max, requested, accessible):
    """Can a finite round trip attain this much of the accessible inventory?"""
    if requested <= 0:
        return True
    if requested >= accessible:
        # Every finite Fourier mode leaves a positive deficit, even if it
        # disappears on conversion to a floating point fraction.
        return False
    ratio = requested/accessible
    if abs(float(ratio)-swing_max) > 1.e-11:
        return swing_max >= ratio
    # Close call. Compare the missing fraction directly. In particular, do
    # not form 1 - swing_max when the requested charge is one nC short.
    with localcontext() as ctx:
        ctx.prec = 60
        path = c["path_nm"][0]
        a, b = (Decimal(c[leg+"_D_nm2_s"][1]*doc[leg+"_us"])/(ONE*path*path)
                for leg in ("drive", "return"))
        allowed = Decimal(ratio.denominator-ratio.numerator)/ratio.denominator
        pi_sq = Decimal("3.14159265358979323846264338327950288419716939937510")**2
        deficit = Decimal(0)
        for n in range(1024):
            k = (2*n+1)**2*pi_sq/4
            if k*min(a, b) > 104:
                break
            x, y = (-k*a).exp(), (-k*b).exp()
            deficit += 2*(x*(1-y)+y*(1-x))/(k*(1-x*y))
        # Missing weights sum to at most one. For both Fourier numbers
        # >= 1e-5 even mode 1024 has k*min(a,b) > 103. A 1e-41 band
        # covers both the omitted tail and roundoff in this comparison.
        if abs(allowed-deficit) <= Decimal("1e-41"):
            return None
        return deficit < allowed


def transport(doc, external):
    c = doc["charge"]
    if c is None:
        return unknown("no charge ledger", "Measure both electrodes in both directions.")
    check(type(c) is dict and c.keys() == {*TRANSPORT, *CHARGES, *ISOLATED, "access_ppm", "electrons", "counterelectrode",
                                           "counter_capacity_nC", "target_ppm"}
          and type(c["electrons"]) is int and c["electrons"] in (1, 2)
          and type(c["target_ppm"]) is int and 0 < c["target_ppm"] <= ONE,
          "mixed charge convention", "Count events, state electrons per event and use the --show-input layout.")
    electrode = c["counterelectrode"]
    check(electrode is None or type(electrode) is str and 0 < len(electrode.strip()) <= 300,
          "invalid counterelectrode", "Give its identifier or use null when it is missing.")
    # A null channel prevents inference. It cannot excuse malformed observations.
    def bounded(k, lo, hi):
        return c[k] is None or interval(c[k], lo, hi, external=external)
    check(all(bounded(k, 1, 10**15) for k in (*TRANSPORT, "counter_capacity_nC"))
          and all(bounded(k, -10**18, 10**18) for k in (*CHARGES, *ISOLATED))
          and bounded("access_ppm", 0, ONE)
          and (c["switched_nm"] is None or c["switched_nm"][1] <= doc["thickness_nm"][0]),
          "impossible layer or unbounded inventory", "Bound a switched layer inside the film and use nC and nm.",
          cycle["UNCERTAIN"])
    if any(v is None for v in c.values()):
        return unknown("incomplete bidirectional inventory", "Identify the counterelectrode and close every channel.")
    full, bulk, fractions, times = [], [], [], []
    faraday = Fraction(str(portfolio["F"]))
    inventory = []
    for i in (0, 1):
        # Area in mm² times nm is 1e-15 m³. Faraday's constant is C/mol.
        charge = faraday*c["density_mol_m3"][i]*c["electrons"]*doc["area_mm2"][i]/ONE
        inventory.append(charge*c["switched_nm"][i])
        full.append(float(inventory[i]))
        bulk.append(float(charge*doc["thickness_nm"][i]))
        path = c["path_nm"][1-i]
        fo = [c[f"{leg}_D_nm2_s"][i]*doc[f"{leg}_us"]/(ONE*path*path) for leg in ("drive", "return")]
        times.append(fo)
        try:
            fractions.append(swing(*fo))
        except ValueError:
            return unknown("outside the resolved periodic slab range", "Resolve D, path and both dwell times.",
                           cycle["BOX"])
    capacity = [fraction*q*f/ONE for fraction, q, f in zip(fractions, full, c["access_ppm"], strict=True)]
    # Both working and counter channels are positive into their own electrode.
    flows = [c[k] if sign > 0 else [-c[k][1], -c[k][0]] for k, sign in zip(CHARGES, (1, -1, -1, 1), strict=True)]
    observed = common(flows)
    hold = {k: c[k] for k in ISOLATED}
    frozen_possible = all(lo <= 0 <= hi for lo, hi in hold.values())
    room = common([*flows, (0, c["counter_capacity_nC"][1])])
    # Preserve the declared Faraday constant and exact integer scales until
    # the charge and fractional comparisons are done. Reuse one admissible
    # density for both, without treating the rounded upper swing as exact.
    need = inventory[0]*c["target_ppm"]/ONE
    accessible = inventory[1]*c["access_ppm"][1]/ONE
    compatible = None
    fits = False
    if room is not None and frozen_possible:
        transfers = finite_reach(doc, c, fractions[1], room[0], accessible)
        if transfers is None:
            return unknown("unresolved charge at the diffusion limit", "Tighten the current and diffusion bounds.",
                           cycle["UNCERTAIN"])
        if transfers:
            compatible = room[0], max(room[0], min(room[1], capacity[1]))
            if room[1] >= need:
                fits = finite_reach(doc, c, fractions[1], c["target_ppm"], Fraction(c["access_ppm"][1]))
                if fits is None:
                    return unknown("unresolved fractional target", "Resolve the switched and accessible fractions.",
                                   cycle["UNCERTAIN"])
    reason = ("charge_does_not_close" if observed is None or observed[1] < 0 else
              "charge_during_isolation" if not frozen_possible else
              "counter_capacity_exceeded" if observed[0] > c["counter_capacity_nC"][1] else
              "transport_exceeded" if compatible is None else "compatible")
    legs = ("drive", "return")
    current = {leg: [x*.001/doc[leg+"_us"] for x in full] for leg in legs}
    fourier = {leg: [x[i] for x in times] for i, leg in enumerate(legs)}
    available = {leg: [one_step(x) for x in fourier[leg]] for leg in legs}
    return dict(state=reason, switched_full_nC=full, bulk_full_nC=bulk, periodic_fraction=fractions,
                fourier=fourier, fraction_if_other_leg_equilibrates=available,
                accessible_charge_nC=capacity, signed_common_nC=observed, isolated_nC=hold,
                possible_transfer_nC=compatible if frozen_possible else None,
                full_step_mean_A=current, target_possible=fits,
                counterelectrode=c["counterelectrode"], electrons_per_event=c["electrons"])


def available(heat_nJ, work_nJ, hot_mK, sink_mK, capacity):
    """Return work ceiling and signed margin in µJ. Round only for display."""
    if heat_nJ == 0:
        return Decimal(0), Decimal(0)
    with localcontext() as ctx:
        ctx.prec = 70
        # With mK and µJ/K the energy products are integer nJ. Evaluate the
        # logarithm of the remaining fraction, then subtract the required work
        # inside the same high-precision calculation, even at a fractional µJ.
        initial = capacity*hot_mK
        ratio = Decimal(initial-heat_nJ)/initial
        scale = Decimal(capacity*sink_mK)
        rejected = Decimal(heat_nJ-work_nJ)
        # Decimal.ln rounds to nearest. Bracket both the division and the log.
        # fma preserves the sign of the difference without an intermediate product.
        low = scale.fma(ratio.next_minus().ln().next_minus(), rejected)
        high = scale.fma(ratio.next_plus().ln().next_plus(), rejected)
        if low <= 0 <= high:
            return None
        cooling = ratio.ln()
        ceiling = scale.fma(cooling, Decimal(heat_nJ))
        margin = scale.fma(cooling, rejected)
        return ceiling/1000, margin/1000


def thermal(doc, external):
    t = doc["thermal"]
    if t is None:
        return unknown("no thermal observations", "Bound the supplied and rejected heat, work and temperatures.")
    check(type(t) is dict and t.keys() == set(THERMAL), "incomplete thermal record", "Use --show-input thermal keys.")
    check(all(t[k] is None or interval(t[k], 1 if k in ("hot_mK", "sink_mK", "capacity_uJ_K") else 0,
                                       10**12, external=external) for k in THERMAL),
          "invalid heat budget", "Supply positive absolute temperatures and capacity, and nonnegative µJ and drop.",
          cycle["UNCERTAIN"])
    if any(x is None for x in t.values()):
        return unknown("thermal channel missing", "Measure both heat directions and net work over the same cycle.")
    hot = t["hot_mK"][1]-t["drop_mK"][0]
    cold = t["sink_mK"][0]
    c = t["capacity_uJ_K"][1]
    supplied, rejected, work = (t[k] for k in ("supplied_uJ", "rejected_uJ", "work_uJ"))
    # Heat balance and the finite source limit share the same integer nJ scale.
    common_nJ = common([[1000*q for q in supplied], [1000*(r+w) for r, w in zip(rejected, work, strict=True)],
                        (0, max(0, c*(hot-cold)))])
    rates = dict(supplied_W=[q/doc["drive_us"] for q in supplied],
                 rejected_W=[q/doc["return_us"] for q in rejected])
    if common_nJ is None or hot <= cold:
        return dict(state="no_closed_heat_budget", **rates)
    # For fixed supplied heat H, minimum compatible work is max(Wlo,H-Rhi).
    # The reversible limit is increasing with slope between zero and one.
    # Its spare over this minimum is greatest at the kink or the nearest allowed H.
    h = min(common_nJ[1], max(common_nJ[0], 1000*(work[0]+rejected[1])))
    required = max(1000*work[0], h-1000*rejected[1])
    limit = available(h, required, hot, cold, c)
    if limit is None:
        return unknown("unresolved reversible work margin", "Resolve the heat and work difference at higher precision.",
                       cycle["UNCERTAIN"])
    ceiling, margin = limit
    def microjoules(value):
        return value//1000 if value % 1000 == 0 else value/1000
    return dict(state="compatible" if margin >= 0 else "exceeds_reversible_work",
                common_heat_uJ=tuple(map(microjoules, common_nJ)), best_margin_at_uJ=microjoules(h),
                minimum_work_there_uJ=microjoules(required),
                reversible_work_there_uJ=float(ceiling), best_margin_uJ=float(margin), **rates)


def matched(doc, external):
    p = doc["panel"]
    if p is None:
        return unknown("no control panel", "Read the same signed cycle on the active and control interfaces.")
    check(type(p) is dict and p.keys() == {"columns", "arms", "useful", "reset", "bias_tolerance_mV"}
          and p["columns"] == list(COLUMNS)
          and type(p["bias_tolerance_mV"]) is int and 0 <= p["bias_tolerance_mV"] <= 10**9
          and type(p["arms"]) is dict and p["arms"].keys() <= set(ARMS)
          and all(type(p[k]) is list and len(p[k]) == 2 and all(type(x) is int and 0 < x <= 10**12 for x in p[k])
                  for k in ("useful", "reset")), "wrong panel conventions",
          "Give traction in Pa and opening work per area in µJ/m², including both predeclared limits.")
    records = p["arms"]
    missing = [k for k in ARMS if records.get(k) is None]
    rows = {}
    samples = set()
    for key in ARMS:
        arm = records.get(key)
        if arm is None:
            continue
        check(type(arm) is dict and arm.keys() == {*STATES, "sample"}
              and type(arm["sample"]) is str and 0 < len(arm["sample"].strip()) <= 300,
              "unknown control or clock", "Name each sample and all four synchronized states.")
        sample = arm["sample"].strip()
        check(sample not in samples, "a sample is its own control", "Give independent sample identifiers.")
        samples.add(sample)
        for state in STATES:
            data = arm[state]
            if data is None:
                missing.append(f"{key} {state}")
                continue
            check(type(data) is list and len(data) == len(COLUMNS) and all(
                interval(box, lo, hi, external=external) for box, (lo, hi) in zip(data, (
                    (-10**12, 10**12), (-10**12, 10**12), (0, 10**12), (0, ONE), (1, 10**7),
                    (-10**9, 10**9), (-10**9, 10**9)), strict=True)),
                "invalid interface observation", "Bound every channel on the same registered area and time base.",
                cycle["UNCERTAIN"])
            rows[key, state] = data
    if missing:
        return unknown("missing controls "+", ".join(missing), "Measure all four states on the full matched panel.")
    tolerance = p["bias_tolerance_mV"]
    for state in STATES:
        for index, keys in ((2, ARMS), (3, ARMS), (4, ("active", "combined", "heated")),
                            (5, ("active", "combined", "swollen")), (6, ("active", "combined", "field"))):
            match = common([rows[k, state][index] for k in keys])
            if match is None:
                return unknown(f"unmatched {COLUMNS[index]} at {state}", "Repeat controls at matched conditions.")
        for k in ARMS:
            voltage = rows[k, state][6]
            if state == "driven" and k in ("active", "combined", "field"):
                if voltage[0] <= tolerance and voltage[1] >= -tolerance:
                    return unknown(f"{k} drive unresolved", "Resolve the signed bias at the chosen drive state.")
                continue
            if not -tolerance <= voltage[0] <= 0 <= voltage[1] <= tolerance:
                return unknown(f"{k} bias unresolved at {state}", "Check zero bias, isolation and measurement offsets.")
    def change(k, state, i):
        return minus(rows[k, state][i], rows[k, "before"][i])
    contrasts = {}
    for k in ARMS[1:]:
        contrasts[k] = {s: [minus(change("active", s, i), change(k, s, i)) for i in (0, 1)] for s in STATES[1:]}
    # The combined control includes joint effects. Subtracting individual controls as if additive can invent a residual.
    joint = contrasts["combined"]
    def reset(values):
        return ["reset" if -limit <= a <= b <= limit else "residual" if a > limit or b < -limit else "unresolved"
                for (a, b), limit in zip(values, p["reset"], strict=True)]
    # A common residual in the active and control can vanish in their difference.
    own = {k: [change(k, "returned", i) for i in (0, 1)] for k in ARMS}
    decisions = {}
    for state, values in joint.items():
        if state == "returned":
            decisions[state] = reset(values)
        else:
            decisions[state] = [
                "above" if a >= target else "below" if b < target else "unresolved"
                for (a, b), target in zip(values, p["useful"], strict=True)]
    return dict(state="contrasts_only", difference_of_changes=contrasts, combined_check=decisions,
                return_change=own, own_reset={k: reset(v) for k, v in own.items()},
                columns=COLUMNS[:2], useful=p["useful"], reset=p["reset"], bias_tolerance_mV=tolerance)


def sheet(doc, external):
    sigma = doc["residual_uC_m2"]
    if sigma is None:
        return unknown("no surface source bound", "Measure residual surface charge independently of terminal charge.")
    check(interval(sigma, 1, 10000, external=external), "unresolved residual surface source",
          "Give a positive RMS source in µC/m² for the Q25 reference.", cycle["BOX"])
    clutch = runpy.run_path(str(D/"clutch.py"))
    pitch = doc["pitch_nm"]
    out = [clutch["sheet"](None if pitch is None else pitch/1000, gap=doc["gap_nm"][1-i]/1000,
                           source_mC_m2=s/1000, terms=1024) for i, s in enumerate(sigma)]
    return dict(state="reference_only", shear_kPa=[out[0]["shear_kPa"],
                out[1]["shear_kPa"]+out[1]["missing_shear_Pa"]/1000],
                assumption="Q25 shorted plate with 5 µm dielectric, relative permittivity 10, surface charge, friction 0.3")


def analyze(raw):
    doc = reader["decode"](raw)
    check(type(doc) is dict and doc.keys() == FIELDS and doc["schema"] == SCHEMA and doc["medium"] == "dry_solid"
          and doc["source"] in ("external", "synthetic") and doc["role"] in ("fit", "challenge")
          and all(type(doc[k]) is str and 0 < len(doc[k].strip()) <= 300 for k in TEXT),
          "undeclared dry solid, record basis or protocol", "Name the dry interface, permissions, state and controls.")
    external = doc["source"] == "external"
    check(all(type(doc[k]) is int and 1 <= doc[k] <= 10**9 for k in CLOCK)
          and all(interval(doc[k], 1, 10**9, external=external) for k in ("area_mm2", "thickness_nm", "gap_nm"))
          and (doc["pitch_nm"] is None or type(doc["pitch_nm"]) is int and 100 <= doc["pitch_nm"] <= 10**6),
          "unbounded area, clock or geometry", "Give a common drive, isolation and return in µs and the registered area.",
          cycle["UNCERTAIN"])
    return dict(schema="quiet.dry_cycle.result.v1", status="Estimated", grants=[], admitted=False,
                input_sha256=hashlib.sha256(raw).hexdigest(), **{k: doc[k] for k in (*TEXT, *CLOCK, "role", "source",
                "area_mm2", "thickness_nm", "pitch_nm", "gap_nm")}, transport=transport(doc, external),
                thermal=thermal(doc, external), panel=matched(doc, external), shorted_reference=sheet(doc, external),
                limits="Conditional dry cycle screens. Ideal isolated hold, prescribed face concentration, no kinetics. "
                       "The heat-only alternative has no regeneration or other energy source. "
                       "A contrast does not establish chemical identity, a mechanism, force capacity or blind status.",
                next="Repeat independently at a held-out pitch, gap or thickness with matched load, humidity and controls.")


def example(kind):
    def box(x):
        return [x, x]
    high = kind == "bulk"
    # The bulk control deliberately asks for 788 nC beyond the best inventory.
    charge = 9_648_534_000 if high else 1_000_000
    c = dict(density_mol_m3=box(1000 if high else 10), electrons=1, switched_nm=box(100000 if high else 1000),
             path_nm=box(100 if high else 1000), drive_D_nm2_s=box(10**7 if high else 10**6),
             return_D_nm2_s=box(10**7 if high else 10000 if kind == "slow" else 10**6),
             access_ppm=box(ONE), target_ppm=900000 if high else 100000, counterelectrode="separately read counter",
             counter_capacity_nC=box(10**10), drive_nC=box(charge), counter_drive_nC=box(-charge),
             return_nC=box(-charge), counter_return_nC=box(charge), isolate_nC=box(0), counter_isolate_nC=box(0))
    heat = dict(hot_mK=box(308000), sink_mK=box(300000), drop_mK=box(1000), capacity_uJ_K=box(137500),
                supplied_uJ=box(480000), rejected_uJ=box(471000), work_uJ=box(9000))
    arms = {}
    for k in ARMS:
        sample = dict(sample=k+" toy coupon")
        for s in STATES:
            on = s in ("driven", "isolated")
            field = k in ("active", "field", "combined") and s == "driven"
            warm = k in ("active", "heated", "combined") and on
            swell = k in ("active", "swollen", "combined") and on
            additional = k == "active" and kind != "null" and (on or kind == "slow" and s == "returned")
            signal = 100*field+20*warm+40*swell+500*additional
            sample[s] = [box(x) for x in (1000+signal, 3000+3*signal, 10000, 300000, 300000+1000*warm,
                                           100*swell, 800*field)]
        arms[k] = sample
    panel = dict(columns=list(COLUMNS), arms=arms, useful=[400, 1200], reset=[10, 30], bias_tolerance_mV=2)
    return dict(schema=SCHEMA, source="synthetic", medium="dry_solid", role="challenge",
                specimen="dry interface example", rights_basis="generated numbers", bounds_source="exact controls",
                state="one assumed area and environment", protocol="charge then isolate then reset",
                drive_us=50000, isolate_us=60000000, return_us=50000, thickness_nm=box(100000),
                area_mm2=box(1000 if high else 10000), gap_nm=box(250), pitch_nm=20000, residual_uC_m2=box(1000),
                charge=c, thermal=heat, panel=panel)


def main(argv=None):
    return reader["run_cli"](argv, __doc__, ("interface", "null", "slow", "bulk"),
                             "synthetic dry cycle", example, analyze)


if __name__ == "__main__":
    sys.exit(main())
