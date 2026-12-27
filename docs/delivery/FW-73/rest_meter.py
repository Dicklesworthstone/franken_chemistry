"""Plan signed rest-heat readings for the paired histories from repeat.py."""
from fractions import Fraction as F
from itertools import combinations, product
from pathlib import Path
import runpy

# Same convex operations as the two-cut balance, including closed segments and points.
geometry = runpy.run_path(str(Path(__file__).resolve().parents[1] / "FW-82" / "contact_gains.py"))
hull, clip = geometry["hull"], geometry["clip"]
ROLES = ("rival", "reference")
STAGES = ("first_1800s", "after_rest")


def stress(case, stage, role, tolerance):
    """Pad the two computed front totals by one observed change or the balance floor."""
    a, b = sorted(F(str(g[role][stage]["front_J_m2"])) for g in case["grids"])
    pad = max(b-a, tolerance)
    return a-pad, b+pad


def restrict(settings, heat, seconds, indicated, error):
    # I = a*Q + t*z + e, where a = 1/g > 0. For fixed a,z the two
    # intervals [a*Q_lo+t*z, a*Q_hi+t*z] and [I-E, I+E] must meet.
    if indicated is None:
        return settings
    lo, hi = heat
    settings = clip(settings, lo, seconds, -indicated-error)
    return clip(settings, -hi, -seconds, indicated-error)


def possible_pairs(settings, heats, seconds, readings, error):
    """Project one shared meter onto future indications. Keep supplied ones fixed."""
    def endpoints(a, z, heat, known):
        if known is not None:
            return (known,)
        return a*heat[0]+seconds*z-error, a*heat[1]+seconds*z+error

    # At each meter setting the independent heat and error bounds give
    # a rectangle. Each corner is affine in that setting, so only vertices
    # of the remaining calibration region are needed.
    return hull(point for a, z in settings for point in product(*(
        endpoints(a, z, h, m) for h, m in zip(heats, readings, strict=True))))


def witness(setting, heats, seconds, readings, error):
    a, z = setting
    result = dict(gain=1/a, zero_W_m2=z, channels={})
    for stage, duration, pair in zip(heats, seconds, readings, strict=True):
        channels = {}
        for role, indication, (lo, hi) in zip(ROLES, pair, heats[stage], strict=True):
            if indication is None:
                continue
            q = max(lo, (indication-error-duration*z)/a)
            residual = indication - a*q - duration*z
            if q > hi or abs(residual) > error:
                raise ArithmeticError("could not reproduce a shared meter setting")
            channels[role] = dict(heat_J_m2=q, indication_error_J_m2=residual)
        result["channels"][stage] = channels
    return result


def calibration(heats, meter, seconds, readings):
    low, high, z0, z1, error = meter
    settings = hull(product((F(1)/high, F(1)/low), (z0, z1)))
    for stage, duration, pair in zip(heats, seconds, readings, strict=True):
        for heat, value in zip(heats[stage], pair, strict=True):
            settings = restrict(settings, heat, duration, value, error)
        if not settings:
            return [], stage
    return settings, None


def match(case, tolerance, meter, seconds, readings):
    heats = {stage: [stress(case, stage, role, tolerance) for role in ROLES] for stage in STAGES}
    answer = dict(rival_shift_K=case["rival_shift_K"], reference_shift_K=case["reference_shift_K"],
                  repeat_leader=case["leader"]["repeat_1800s"],
                  front_stress_J_m2={k: dict(zip(ROLES, v, strict=True)) for k, v in heats.items()})
    settings, conflict = calibration(heats, meter, seconds, readings)
    if conflict:
        return dict(answer, compatible=False, conflict_by_stage=conflict)
    polygon = possible_pairs(settings, heats["after_rest"], seconds[1], readings[1], meter[4])
    bounds = {role: (min(axis), max(axis)) for role, axis in zip(ROLES, zip(*polygon, strict=True), strict=True)}
    return dict(answer, compatible=True, rest_indicated_J_m2=bounds, rest_pairs_J_m2=polygon,
                witness=witness(settings[0], heats, seconds, readings, meter[4]))


def gaps(left, right):
    """Minimum separation of two possible rest records in each channel and as a pair."""
    def gap(role):
        a, b = left["rest_indicated_J_m2"][role]
        c, d = right["rest_indicated_J_m2"][role]
        return max(F(0), a-d, c-b)

    # The minimum worst absolute discrepancy is zero exactly when the two
    # closed polygons overlap, even if they touch only at one pair of readings.
    joint = geometry["least_error"](left["rest_pairs_J_m2"], right["rest_pairs_J_m2"], [(F(0), F(0))])
    return dict(rival=gap("rival"), reference=gap("reference"), paired=joint)


def plan(viable, error):
    if not viable:
        return dict(status="inconsistent", repeat_leader=None, minimal_rest_readings=[],
                    next_step="Check units, signs, common gain and zero, boundary temperatures and freezing model. "
                              "No listed history fits the readings.")
    leaders = {case["repeat_leader"] for case in viable}
    if "unresolved" in leaders:
        return dict(status="unresolved_on_grids", repeat_leader="unresolved", minimal_rest_readings=[],
                    next_step="At least one compatible history has no resolved repeat leader. "
                              "Measure both second contacts directly and check numerical resolution.")
    if len(leaders) == 1:
        return dict(status="same_leader", repeat_leader=leaders.pop(), minimal_rest_readings=[],
                    next_step="Verify the predicted ranking on the same specimens at the second contact.")
    pairs = [gaps(a, b) for a, b in combinations(viable, 2) if a["repeat_leader"] != b["repeat_leader"]]
    limits = {k: min(p[k] for p in pairs) for k in (*ROLES, "paired")}
    minimal = [[r] for r in ROLES if limits[r] > 0]
    if not minimal and limits["paired"] > 0:
        minimal = [list(ROLES)]
    if minimal:
        choices = " or ".join(" and ".join(option) for option in minimal)
        step = f"Record the signed heat over the entire rest for {choices} on this meter."
    else:
        step = ("Opposite rankings can give the same rest readings. Check the calibration, "
                "measure the freezing branch or compare the second contacts directly.")
    # Widen only future readings. Each of the two sets gains a square
    # of radius delta, so the first shared record occurs at gap/2.
    ceiling = {k: error+gap/2 for k, gap in limits.items() if gap > 0}
    return dict(status="separable" if minimal else "overlap", repeat_leader="unresolved",
                minimum_gap_J_m2=limits, new_reading_error_exclusive_J_m2=ceiling,
                minimal_rest_readings=minimal, next_step=step)


def assess(report, meter, first=None, rest=None):
    readings = (first or (None, None), rest or (None, None))
    seconds = tuple(report["protocol"][k] for k in ("contact_s", "rest_s"))
    tolerance = F(str(report["balance_tolerance_J_m2"]))
    cases = [match(c, tolerance, meter, seconds, readings) for c in report["cases"]]
    viable = [c for c in cases if c["compatible"]]
    return dict(gain=meter[:2], zero_W_m2=meter[2:4], error_J_m2=meter[4], cases=cases,
                indicated_J_m2={k: dict(zip(ROLES, pair, strict=True))
                                for k, pair in zip(STAGES, readings, strict=True)},
                scope="Signed indicated heat into each foam over a complete stage, one fixed gain and zero. "
                      "Each computed heat range includes one observed grid change or the balance tolerance "
                      "on either side. A numerical sensitivity check on the listed shifts only. "
                      "No bound on model error and no source verification.",
                **plan(viable, meter[4]))


def endpoint(value, upper=False):
    """Round ranges outwards and useful error limits down to 0.001 J/m²."""
    x = F(value)
    sign = -1 if upper else 1
    units = sign*(sign*x*1000 // 1)
    if not units and x:
        return str(x)
    digits = f"{abs(units)//1000}.{abs(units)%1000:03d}".rstrip("0").rstrip(".")
    return ("-" if units < 0 else "") + digits


def display(report):
    lines = ["", "One meter across both foams and stages · signed rest indications in J/m², positive into foam"]
    for case in report["cases"]:
        label = f"Shifts {case['rival_shift_K']:.12g}, {case['reference_shift_K']:.12g} K"
        if not case["compatible"]:
            stage = "first contact" if case["conflict_by_stage"] == STAGES[0] else "rest"
            lines.append(f"{label} · incompatible by the end of the {stage}")
            continue
        bounds = case["rest_indicated_J_m2"]
        ranges = " · ".join(f"{r} [{endpoint(bounds[r][0])}, {endpoint(bounds[r][1], True)}]" for r in ROLES)
        lines.append(f"{label} · {ranges} · repeat {case['repeat_leader']}")
    if "minimum_gap_J_m2" in report:
        gap = report["minimum_gap_J_m2"]
        lines.append("Smallest gaps for opposite outcomes · " +
                     " · ".join(f"{k} {endpoint(v)}" for k, v in gap.items()))
        for roles in report["minimal_rest_readings"]:
            key = "paired" if len(roles) == 2 else roles[0]
            limit = endpoint(report["new_reading_error_exclusive_J_m2"][key])
            lines.append(f"Keep the error on each new {key} reading below {limit} J/m². Earlier bounds stay fixed.")
    leader = report["repeat_leader"] or "no fit"
    lines.extend((f"Conditional 30 min repeat · {leader}", report["next_step"], report["scope"]))
    return lines
