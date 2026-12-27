"""Conditional step compression and free recovery of one isothermal standard linear solid.

The measured curve remains independent of these parameters. This is a small-strain
analytic control. No mechanical provider is admitted by running it.
"""
from decimal import Context, Decimal, localcontext
from fractions import Fraction as F
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
decay = runpy.run_path(str(HERE / "hold.py"))["decay"]
lines = runpy.run_path(str(HERE / "recovery_pair.py"))
CEILING = F(1, 1000)
SCOPE = ("Estimated, mechanism-incomplete. Isothermal strain step, fixed stop during the hold, "
         "instantaneous unloading to zero stress. No damage, permanent set, chemical aging, "
         "temperature shift or prediction at product compression. This test admits no provider.")


def crossing(initial_loss, retardation, strain, fraction, elastic):
    """First continuous height/original >= fraction, allowing every original and stop.

    The crossing is max(0, tau_r * ln(epsilon * initial_loss / (1 - fraction))).
    Compute outward bounds from exact rational arguments; only take logs above one.
    """
    def edge(loss, epsilon, low):
        ratio = loss*epsilon/(1-fraction)
        if ratio <= 1:
            return F(0)
        with localcontext(Context(prec=56)):
            n, d = Decimal(ratio.numerator).ln(), Decimal(ratio.denominator).ln()
            value = (F(n.next_minus()) - F(d.next_plus()) if low else
                     F(n.next_plus()) - F(d.next_minus()))
        return max(F(0), value*retardation)

    if elastic:
        bounds = (0, 0)
    elif fraction == 1:
        return dict(height_fraction=str(fraction), status="asymptotic", time_s=None)
    else:
        bounds = (edge(initial_loss[0], strain[0], True), edge(initial_loss[1], strain[1], False))
    return dict(height_fraction=str(fraction), status="finite", time_s=list(map(str, bounds)))


def half_sum(first, second):
    """Supporting lines of half the sum of two upper envelopes, without forming all pairs."""
    a, b = (lines["envelope"](family) for family in (first, second))
    active = [a[0][:2], b[0][:2]]
    yield tuple((x+y)/2 for x, y in zip(*active, strict=True))
    switches = [(start, i, m, c) for i, family in enumerate((a, b)) for m, c, start in family[1:]]
    for _, i, m, c in sorted(switches):
        active[i] = m, c
        yield tuple((x+y)/2 for x, y in zip(*active, strict=True))


def reconcile(initial, stop, samples, *, sufficient):
    """Bracket the smallest uniform height error needed at one initial height h and stop h-d.

    The predicted reading is h - q*d with positive deflection d. Choose the
    favourable endpoints of the q enclosure for a necessary test and the
    adverse ones for a sufficient test. At fixed d, L-error <= h <= U+error.
    Keep the two reference heights inside their original intervals.
    """
    lows, negative_highs = [], []
    for (lo, hi), (a, b) in samples:
        if sufficient:
            a, b = b, a
        lows.append((a, lo))
        negative_highs.append((-b, -hi))
    # The worst of L - h_max, h_min - U, (L-U)/2 and zero. Every term
    # below is affine in d. The deficit is their upper envelope.
    costs = [(F(0), F(0))]
    for m, c in lows:
        costs.extend(((m, c-initial[1]), (m-1, c-stop[1])))
    for m, c in negative_highs:
        costs.extend(((m, c+initial[0]), (m+1, c+stop[0])))
    costs.extend(half_sum(lows, negative_highs))
    left, right = initial[0]-stop[1], initial[1]-stop[0]
    ends = [(max(m*d+c for m, c in costs), d) for d in (left, right)]
    bends = ((value, x) for x, value in lines["crossings"](costs) if left < x < right)
    error, d = min(min(ends), min(bends, default=ends[0]))
    h = max(initial[0], d+stop[0], max(m*d+c for m, c in lows)-error)
    if h > min(initial[1], d+stop[1], error-max(m*d+c for m, c in negative_highs)):
        raise ArithmeticError("could not reconstruct the two reference heights")
    return error, h, h-d


def loss_curve(dwell, times, ratio, tau):
    # Zero stress after release makes the recovery clock slower than the
    # imposed-strain relaxation clock. The equilibrium spring remains positive.
    retardation = tau/(1-ratio)
    first = tuple(ratio*(1-x) for x in reversed(decay(dwell/tau)))
    coefficients = [tuple(p*q for p, q in zip(first, decay(t/retardation), strict=True)) for t in times]
    return first, retardation, coefficients


def calculated(initial, stop, readings, dwell, strain, params, fraction):
    equilibrium, transient, tau = params
    ratio = transient/(equilibrium+transient)
    first, clock, losses = loss_curve(dwell, (t for t, _ in readings), ratio, tau)
    samples = [(heights, loss) for (_, heights), loss in zip(readings, losses, strict=True)]
    lower, _, _ = reconcile(initial, stop, samples, sufficient=False)
    upper, h, s = reconcile(initial, stop, samples, sufficient=True)
    if not 0 <= lower <= upper or not (initial[0] <= h <= initial[1] and stop[0] <= s <= stop[1]):
        raise ArithmeticError("inconsistent common-reference error bounds")
    status = "compatible" if upper == 0 else "incompatible" if lower > 0 else "unresolved"
    rows = []
    for (time, (lo, hi)), (a, b) in zip(readings, losses, strict=True):
        corners = (initial[0]-b*(initial[0]-stop[0]), initial[1]-a*(initial[1]-stop[1]))
        example = (h-b*(h-s), h-a*(h-s))
        if example[0] < lo-upper or example[1] > hi+upper:
            raise ArithmeticError("reconstructed trajectory violates its reported error")
        rows.append(dict(recovery_s=str(time), deflection_fraction=[str(a), str(b)],
                         original_thickness_fraction=[str(a*strain[0]), str(b*strain[1])],
                         height_mm=list(map(str, corners)), example_height_mm=list(map(str, example)),
                         separated=corners[1] < lo or corners[0] > hi))
    report = dict(claim_class="Estimated", admitted=False, grants=[], mechanism_incomplete=True,
                  product_verdict="Indeterminate", scope=SCOPE, deformation_mode="compression",
                  verification_max_strain=str(CEILING), equilibrium_Pa=str(equilibrium),
                  transient_Pa=str(transient), relaxation_s=str(tau), recovery_clock_s=str(clock),
                  initial_deflection_fraction=list(map(str, first)), visits=rows, joint=status,
                  minimum_extra_mm=[str(lower), str(upper)], example_initial_mm=str(h), example_stop_mm=str(s),
                  next_actions=["Check the step and release histories. Re-measure both reference heights and "
                                "the recovery curve at the same temperature."])
    if fraction is not None:
        report["continuous_recovery"] = crossing(first, clock, strain, fraction, transient == 0)
    return report
