"""Estimate the signed reciprocal response of one film from synchronized reversal loops."""
from dataclasses import dataclass
from fractions import Fraction as F
import hashlib
import json
from math import cos, fsum, isfinite, isqrt, sin, tau, ulp
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
reader = runpy.run_path(str(D/"measurement.py"))
loss = runpy.run_path(str(D/"film_null.py"))
coupling = runpy.run_path(str(D/"coupling_disc.py"))
cycle, check, Refused = (reader[k] for k in ("cycle", "check", "Refused"))
SCHEMA = "quiet.film-sweep.v1"
COLUMNS = ["shear", "field_V_m", "stress_Pa", "current_A_m2", "tilt_rad", "temperature_K"]
TEXT = ("specimen", "state", "protocol", "clock", "uncertainty_source", "neutral", "capacitor")
DRIVES = ("short", "clamped", "free", "isolated", "shunted", "neutral_short", "neutral_clamped",
          "capacitor_short", "capacitor_clamped")
FIELDS = {"schema", "convention", "columns", "source", "phasor_errors", "frequencies", *TEXT}


def _printed(value):
    return F(str(value))


def _norm_upper(z, x, y):
    # For any positive guess g, one of g and |z|²/g is an upper bound.
    guess = F(abs(z))
    return max(guess, (x*x+y*y)/guess) if guess else F(0)


def _enclose(z, bound):
    check(isfinite(abs(z)), "unresolved phasor scale",
          "Check signal scale, reference amplitude and calibration.", cycle["EXTRACT"])
    # Later readers operate on the printed values. Enclose each operation
    # both there and on the binary inputs, including the rounded center.
    radius = max(bound(read, read(z.real), read(z.imag)) for read in (F, _printed))
    return Disc(z, interval((0, radius))[1])


@dataclass(frozen=True)
class Disc:
    """Outer error disc for a complex phasor. Keep the phase in products and quotients."""
    z: complex
    r: float

    def __post_init__(self):
        check(isfinite(abs(self.z)) and isfinite(self.r) and self.r >= 0, "unresolved phasor scale",
              "Check signal scale, reference amplitude and calibration.", cycle["EXTRACT"])

    def __neg__(self):
        return Disc(-self.z, self.r)

    def parts(self, read):
        return read(self.z.real), read(self.z.imag), read(self.r)

    def __add__(self, other):
        def bound(read, x, y):
            a, b, r = self.parts(read)
            c, d, s = other.parts(read)
            return r+s+abs(a+c-x)+abs(b+d-y)

        return _enclose(self.z+other.z, bound)

    def __sub__(self, other):
        return self+(-other)

    def __mul__(self, other):
        def bound(read, x, y):
            a, b, r = self.parts(read)
            c, d, s = other.parts(read)
            residual = abs(a*c-b*d-x)+abs(a*d+b*c-y)
            return residual+_norm_upper(self.z, a, b)*s+_norm_upper(other.z, c, d)*r+r*s

        return _enclose(self.z*other.z, bound)

    def dominates(self, other):
        """Is every magnitude here strictly above every magnitude there?"""
        for read in (F, _printed):
            a, b, r = self.parts(read)
            c, d, s = other.parts(read)
            # |a+ib| > |c+id| + (r+s). Check the sign before squaring.
            u, v = c*c+d*d, (r+s)**2
            gap = a*a+b*b-u-v
            if gap <= 0 or gap*gap <= 4*u*v:
                return False
        return True

    def __truediv__(self, other):
        check(other.dominates(ZERO), "reference or excitation determinant includes zero",
              "Resolve both independent drives, the electrical load and their phases.", cycle["EXTRACT"])
        value = self.z/other.z

        def bound(read, x, y):
            a, b, r = self.parts(read)
            c, d, s = other.parts(read)
            # Rationalize |denominator| - s. Subtracting s from a rounded
            # norm can overstate the separation from zero by a large factor.
            margin = (c*c+d*d-s*s)/(_norm_upper(other.z, c, d)+s)
            # Bound numerator - value * denominator about the actual output center.
            residual = abs(a-x*c+y*d)+abs(b-x*d-y*c)
            return (residual+r+_norm_upper(value, x, y)*s)/margin

        return _enclose(value, bound)

    def intersects(self, other):
        # Use the same reported decimals as loss_terms and the across-frequency test.
        x = F(str(self.z.real))-F(str(other.z.real))
        y = F(str(self.z.imag))-F(str(other.z.imag))
        return x*x+y*y <= (F(str(self.r))+F(str(other.r)))**2

    def report(self):
        return dict(peak=[self.z.real, self.z.imag], radius=self.r)


ZERO = Disc(0j, 0.)


def harmonic(values):
    """Peak exp(+iωt) coefficient, with no duplicated last phase."""
    n = len(values)
    mean = fsum(values)/n
    points = [(v-mean, j*tau/n) for j, v in enumerate(values)]
    return (2/n)*complex(fsum(v*cos(p) for v, p in points), -fsum(v*sin(p) for v, p in points))


def reversal(pair, errors, n):
    check(type(pair) is list and len(pair) == 2 and all(
        type(rows) is list and len(rows) == n and all(
            type(row) is list and len(row) == len(COLUMNS) and all(cycle["number"](x) for x in row)
            and row[-1] > 0 for row in rows) for rows in pair),
        "incomplete reversal or invalid sample",
        "Supply both drive signs at the same uniform phases with every channel in SI and positive kelvin.")
    odd, even = [], []
    for name, a, b in zip(COLUMNS, zip(*pair[0], strict=True), zip(*pair[1], strict=True), strict=True):
        x, y = harmonic(a), harmonic(b)
        # Common simultaneous error bounds apply to each calibrated Fourier coefficient.
        peak = max(map(abs, (*a, *b)))
        err = (errors[name] if not peak else
               interval((0, max(F(errors[name]), _printed(errors[name]))+F(32*ulp(peak))))[1])
        odd.append(Disc((x-y)/2, err))
        even.append(Disc((x+y)/2, err))
    return odd, even


def coefficients(a, b, iw):
    # The supposedly shorted port can have residual field, and the clamp can move.
    # Invert the actual two drives rather than dividing by their requested amplitudes.
    g, u, stress, current = a[:4]
    h, v, other, second = b[:4]
    determinant = g*v-h*u
    q, r = current/iw, second/iw
    return ((stress*v-other*u)/determinant, (q*v-r*u)/determinant,
            (stress*h-other*g)/determinant, (r*g-q*h)/determinant)


def probe(measured, predicted, boundary=None):
    result = dict(observed=measured.report(), predicted=predicted.report(), overlaps=measured.intersects(predicted))
    if boundary is not None:
        result.update(boundary=boundary.report(), boundary_includes_zero=boundary.intersects(ZERO))
    return result


def reduce_frequency(doc, row):
    check(type(row) is dict and row.keys() == {"frequency_Hz", "role", "phases", "load_F_m", "load_error_F_m",
                                             "loops"} and row["role"] in ("comparison", "challenge") and
          cycle["number"](row["frequency_Hz"]) and 1.e-3 <= row["frequency_Hz"] <= 1.e5
          and type(row["phases"]) is int and 8 <= row["phases"] <= 1024,
          "unknown frequency, grid or role", "Use 8–1024 uniform phases and a rate from 0.001 to 100000 Hz.")
    loops = row["loops"]
    check(type(loops) is dict and loops.keys() == set(DRIVES), "missing drive or control",
          "Include direct, converse, free, isolated, shunted, neutral-film and capacitor observations.",
          cycle["EXTRACT"])
    load = row["load_F_m"]
    radius = row["load_error_F_m"]
    check(type(load) is list and len(load) == 2 and all(cycle["number"](x) for x in load)
          and cycle["number"](radius) and radius >= 0 and (radius > 0 or doc["source"] == "synthetic")
          and load[0] >= 0 and load[1] <= 0 and Disc(complex(*load), radius).dominates(ZERO),
          "missing or unresolved passive shunt", "Give calibrated Y h/(iω area) and its error.", cycle["UNCERTAIN"])
    shunt = Disc(complex(*load), radius)
    omega = tau*row["frequency_Hz"]
    iw = Disc(1j*omega, 4*ulp(omega))
    odd, even = {}, {}
    for key in DRIVES:
        odd[key], even[key] = reversal(loops[key], doc["phasor_errors"], row["phases"])
        # Only the imposed port must reverse. A moving clamp or residual shorted
        # field need not. For leg phasors x and y, |odd|² - |even|² = -Re(x*conj(y)).
        port = 1 if key == "free" or key.endswith("clamped") else 0
        change, offset = odd[key][port], even[key][port]
        check(change.dominates(offset),
              f'{row["frequency_Hz"]} Hz, {key}: unresolved reversal of {COLUMNS[port]}',
              "Resolve opposite drive signs on a common clock with calibrated phasor errors.", cycle["EXTRACT"])

    values = coefficients(odd["short"], odd["clamped"], iw)
    modulus, direct, converse, eps = values
    derived = dict(schema="quiet.film-loss.v1", source=doc["source"], frequency_Hz=row["frequency_Hz"],
                   convention=loss["SIGN"], values={}, absolute_bounds={},
                   **{k: doc[k] for k in loss["TEXT"]})
    for name, x in zip(loss["KEYS"], values, strict=True):
        derived["values"][name] = [x.z.real, x.z.imag]
        derived["absolute_bounds"][name] = [x.r, x.r]
    try:
        residual, total, coupled = loss["loss_terms"](derived)
    except loss["Refused"] as exc:
        raise Refused(exc.result["code"], f'{row["frequency_Hz"]} Hz, {exc}', exc.result["next"]) from exc
    w = F(str(omega))
    band = LossBand(tuple(w*x for x in total), tuple(w*x for x in coupled))
    # Reciprocal coefficients share a complex point. The component bounds
    # used for loss_terms can overlap even when these two discs are disjoint.
    tests = {"reciprocity_C_m2": probe(direct, converse)}
    for name in ("short", "clamped"):
        strain, drive, force, amps = even[name][:4]
        # An unequal drive in the two directions can itself produce an even signal.
        # Check the measured imbalance against the odd response instead of demanding zero.
        tests[name+"_even_Pa"] = probe(force, modulus*strain-converse*drive)
        tests[name+"_even_A_m2"] = probe(amps, iw*(direct*strain+eps*drive))
    shear, field, stress, current = odd["free"][:4]
    tests["free_F_m"] = probe(current/iw/field, eps+direct*converse/modulus, stress)
    tests["free_m_V"] = probe(shear/field, converse/modulus, stress)
    for name, terminal in (("isolated", ZERO), ("shunted", shunt)):
        shear, field, stress, current = odd[name][:4]
        tests[name+"_Pa"] = probe(stress/shear, modulus+direct*converse/(eps+terminal), current/iw+terminal*field)
    blanks = {}
    for material in ("neutral", "capacitor"):
        _, a, b, _ = coefficients(odd[material+"_short"], odd[material+"_clamped"], iw)
        blanks[material] = dict(direct=a.report(), converse=b.report(),
                                includes_zero=a.intersects(ZERO) and b.intersects(ZERO))
    extra = {k: dict(odd_tilt_rad=odd[k][4].report(), odd_temperature_K=odd[k][5].report(),
                     even_current_A_m2=even[k][3].report(), even_stress_Pa=even[k][2].report(),
                     even_temperature_K=even[k][5].report()) for k in ("short", "clamped")}
    return dict(frequency_Hz=row["frequency_Hz"], role=row["role"], coefficients=derived,
                loss=residual, total_loss_S_m=interval(band.total), coupled_loss_S_m=interval(band.coupled),
                required_parallel_S_m=band.parallel_only(), tests=tests, controls=blanks, reversal=extra,
                controls_consistent=all(x.get("boundary_includes_zero", True) and x["overlaps"] for x in tests.values())
                and all(x["includes_zero"] for x in blanks.values())), band


def interval(values):
    """Round the two reporting endpoints outwards only after deciding feasibility."""
    values = tuple(values)
    if not values:
        return None
    try:
        return loss["enclosure"](min(values), max(values))
    except loss["Refused"] as exc:
        raise Refused(exc.result["code"], str(exc), exc.result["next"]) from exc


def clip(points, slack):
    """Keep slack(s, q) >= 0. Keep a segment or point even when its area is zero."""
    kept = []
    for a, b in zip(points[-1:]+points[:-1], points, strict=True):
        u, v = slack(*a), slack(*b)
        if u*v < 0:
            kept.append(tuple((u*y-v*x)/(u-v) for x, y in zip(a, b, strict=True)))
        if v >= 0:
            kept.append(b)
    return list(dict.fromkeys(kept))


@dataclass(frozen=True)
class LossBand:
    """Clamped electrical loss Y and its coupled part X in S/m, before imposing X <= Y."""
    total: tuple
    coupled: tuple

    def constrain(self, points):
        # X = s (Y - sigma), q = s sigma. Intersect the attainable X interval
        # with the observed one, using each dielectric interval just once.
        low, high = self.total
        least, most = self.coupled
        points = clip(points, lambda s, q: s*high-q-least)
        return clip(points, lambda s, q: most-s*low+q)

    def parallel_only(self):
        low, high = self.total
        least, most = self.coupled
        return interval((max(F(0), low-most), high-least))


def fit(bands):
    ceiling = min(b.total[1] for b in bands)
    points = [(F(0), F(0)), (F(1), F(0)), (F(1), ceiling)]
    for band in bands:
        points = band.constrain(points)
    joint = None
    if points:
        # q/s is monotone or constant along every edge with s > 0.
        # At s = 0 the cross loss vanishes for *every* allowed conductivity.
        sigma = (F(0), ceiling) if (0, 0) in points else [q/s for s, q in points]
        joint = dict(intrinsic_residual=interval(1-s for s, q in points),
                     parallel_S_m=interval(sigma))
    return points, dict(constant_residual=interval(1-s for s, q in points if not q),
                        constant_parallel_S_m=interval(q for s, q in points if s == 1),
                        mixed=joint)


def predict(points, total):
    """Condition only on the challenge Y. Its coupled loss is deliberately absent."""
    low, high = total
    possible = clip(points, lambda s, q: s*high-q)
    if not possible:
        return None
    # At fixed s,q the smallest residual is at Y=high. The largest is
    # at Y=low or the active-loss boundary Y=sigma, whichever is larger.
    return interval((min(1-s+q/high for s, q in possible),
                     min(F(1), max(1-s+q/low for s, q in possible))))


def hypotheses(records):
    early = [band for row, band in records if row["role"] == "comparison"]
    later = [band for row, band in records if row["role"] == "challenge"]
    points, comparison = fit(early)
    _, challenge = fit(later)
    _, common = fit(early+later)
    fits = {k: dict(comparison=comparison[k], challenge=challenge[k], common=common[k]) for k in common}
    fits["mixed"]["predictions"] = [
        dict(frequency_Hz=row["frequency_Hz"], conditional_residual=predict(points, band.total),
             consistent_with_comparison=bool(band.constrain(points)))
        for row, band in records if row["role"] == "challenge"
    ]
    return fits


def observables(row, band):
    """Unrounded component boxes. Take the SAME signed e in both directions."""
    c = row["coefficients"]

    def bounds(key, j):
        return loss["interval"](c["values"][key][j], c["absolute_bounds"][key][j])

    def reciprocal(j):
        return loss["common"](bounds("direct_C_m2", j), bounds("converse_Pa_m_V", j))

    a, b = band.coupled
    low, high = band.total
    return dict(e_real_C_m2=reciprocal(0), e_imag_C_m2=reciprocal(1), G_imag_Pa=bounds("G_Pa", 1),
                coupled_loss_S_m=(a, min(b, high)), total_loss_S_m=band.total,
                residual=(max(F(0), 1-b/low), 1-a/high))


def pole_polygon(samples, left, right):
    """All (corner², strength) giving lo <= strength/(corner²+f²) <= hi."""
    ceiling = min(hi*(right+f2) for f2, lo, hi in samples)
    points = [(left, F(0)), (right, F(0)), (right, ceiling), (left, ceiling)]
    for f2, lo, hi in samples:
        points = clip(points, lambda t, c: c-lo*(t+f2))
        points = clip(points, lambda t, c: hi*(t+f2)-c)
    return points


def span(values):
    values = tuple(values)
    return min(values), max(values)


def factors(sign, f):
    # Each signal divided by its factor has the form strength/(corner²+f²).
    return dict(e_real_C_m2=sign, e_imag_C_m2=-sign*f, G_imag_Pa=f, coupled_loss_S_m=f*f)


def corner_roots(left, right):
    """Rational outer limits in Hz from positive squared corner frequencies."""
    # Resolve even a sub-nanohertz corner on the same grid for phase and storage.
    scale = 10**12*(1+isqrt(int(1/left)))
    a = isqrt(int(left*scale**2))
    b = isqrt(int(right*scale**2))
    return F(a, scale), F(b+(b*b < right*scale**2), scale)


def one_pole(early, targets):
    """Forecast before receiving ANY challenge signals, including the clamped current."""
    def stop(state, why):
        return dict(result=state, reason=why, predictions=[])

    sign = None
    limits = []
    samples = {key: [] for key in factors(1, 1)}
    for row, band in early:
        f = F(str(row["frequency_Hz"]))
        box = observables(row, band)
        real, imag = box["e_real_C_m2"], box["e_imag_C_m2"]
        if any(a <= 0 <= b for a, b in (real, imag)):
            return stop("unresolved", "Resolve both components of the reciprocal coefficient away from zero.")
        direction = 1 if real[0] > 0 else -1
        if (sign is not None and direction != sign) or direction*imag[0] > 0:
            return stop("excluded", "Check the common polarity, phase reference and lossless background.")
        sign = direction
        # e = K/(r+i f) gives r = -f Re(e)/Im(e), even when K is negative.
        limits.append(span((f*x/y)**2 for x in real for y in imag))
        for key, scale in factors(sign, f).items():
            samples[key].append((f*f, *span(v/scale for v in box[key])))

    left, right = max(a for a, _ in limits), min(b for _, b in limits)
    if left > right:
        return stop("excluded", "Cross phases require different corner frequencies.")
    polygons = {}
    for key, rows in samples.items():
        points = pole_polygon(rows, left, right)
        if not points:
            return stop("excluded", key+" cannot share the comparison corner frequency.")
        polygons[key] = points
        left, right = span(t for t, _ in points)
    # Keep only rates allowed by ALL channels, including the last one.
    for key, points in polygons.items():
        polygons[key] = clip(clip(points, lambda t, c: t-left), lambda t, c: right-t)

    mixture, _ = fit([band for _, band in early])
    if not mixture:
        return stop("excluded", "No common coupling fraction and parallel path on the comparison records.")
    predictions = []
    for hz in targets:
        f = F(str(hz))
        projected = {}
        for key, scale in factors(sign, f).items():
            projected[key] = span(scale*c/(t+f*f) for t, c in polygons[key])
        # X > 0 forces s > 0. Keep each (s, q=s*sigma) together at both X limits.
        # Both Y=(X+q)/s and 1-sX/(X+q) are monotone in X and linear-fractional
        # on each mixture edge. The two polygons may still share measurement errors.
        x = projected["coupled_loss_S_m"]
        projected["total_loss_S_m"] = span((v+q)/s for s, q in mixture for v in x)
        projected["residual"] = span(1-s*v/(v+q) for s, q in mixture for v in x)
        predictions.append((hz, projected))
    return dict(result="forecast" if targets else "not_excluded", corner_squared=(left, right),
                predictions=predictions)


def storage_lines(row):
    """For r in Hz, each intercept + r*slope must be constant across the sweep."""
    f = F(str(row["frequency_Hz"]))
    c = row["coefficients"]

    def axis(name, j):
        return loss["interval"](c["values"][name][j], c["absolute_bounds"][name][j])

    # Re G + r Im G/f and -f Im eps + r Re eps. A parallel conductor
    # contributes the same sigma/(2*pi) to the latter at every frequency.
    return dict(G_real_Pa=(axis("G_Pa", 0), tuple(x/f for x in axis("G_Pa", 1))),
                clamped_real_F_m=(span(-f*x for x in axis("clamped_F_m", 1)), axis("clamped_F_m", 0)))


def invariant_polygon(lines, left, right):
    """Intersect affine strips in (corner, constant), including points and segments."""
    base, slope = lines[0]
    points = [(r, base[j]+r*slope[j]) for r, j in ((left, 0), (right, 0), (right, 1), (left, 1))]
    for base, slope in lines[1:]:
        points = clip(points, lambda r, c: c-base[0]-r*slope[0])
        points = clip(points, lambda r, c: base[1]+r*slope[1]-c)
    return points


def storage_forecast(records, squared, predicted):
    """Both real responses with one positive rate and two unknown, fixed backgrounds."""
    low, high = squared
    left, right = corner_roots(low, high)
    samples = [storage_lines(row) for row, _ in records]
    polygons = {}
    for name in ("G_real_Pa", "clamped_real_F_m"):
        points = invariant_polygon([s[name] for s in samples], left, right)
        if not points:
            return dict(result="excluded", predictions=[], reason=name+" requires a different background or rate.")
        polygons[name] = points
        left, right = span(r for r, _ in points)
        if left*left > high or right*right < low:
            return dict(result="excluded", predictions=[], reason=name+" cannot share the loss corner frequency.")

    # Keep the same corner support for both invariants. Extrema of each
    # affine or linear-fractional prediction occur at polygon vertices.
    mechanical = clip(clip(polygons["G_real_Pa"], lambda r, c: r-left), lambda r, c: right-r)
    electric = polygons["clamped_real_F_m"]
    projections = []
    for hz, box in predicted:
        f = F(str(hz))
        omega = F(str(tau*hz))  # same conversion as reduce_frequency
        g = span(a-r*x/f for r, a in mechanical for x in box["G_imag_Pa"])
        eps = span((h-f*y/omega)/r for r, h in electric for y in box["total_loss_S_m"])
        projections.append((hz, dict(G_real_Pa=g, clamped_real_F_m=eps)))
    return dict(result="forecast" if predicted else "not_excluded", corner_Hz=interval((left, right)),
                predictions=projections)


def pole_tests(records, targets):
    response = one_pole(records, targets)
    if "corner_squared" not in response:
        return response, dict(response)
    limits = response.pop("corner_squared")
    corner = corner_roots(*limits)
    sign = 1 if observables(*records[0])["e_real_C_m2"][0] > 0 else -1
    joint = coupling["solve"](coupling["measured"](records), sign, limits, corner, clip)
    response["coupling"] = joint
    if joint["result"] == "excluded":
        response.update(result="excluded", reason=joint["reason"], predictions=[])
        return response, dict(response)
    response["corner_Hz"] = interval(corner)
    return response, storage_forecast(records, limits, response["predictions"])


def score_predictions(forecast, challenges, combined):
    checks, predictions = [], []
    for hz, projected in forecast["predictions"]:
        predictions.append(dict(frequency_Hz=hz, **{k: interval(v) for k, v in projected.items()}))
        if hz in challenges:
            seen = challenges[hz]
            misses = [k for k, (a, b) in projected.items() if a > seen[k][1] or b < seen[k][0]]
            checks.append(dict(frequency_Hz=hz, disjoint=misses))
    forecast["predictions"] = predictions
    forecast["checks"] = checks
    if combined is not None:
        # Every marginal forecast can overlap yet require incompatible rates.
        if forecast["result"] == "excluded":
            combined = dict(result="excluded", reason=forecast["reason"])
        elif any(test["disjoint"] for test in checks) and combined["result"] != "excluded":
            combined = dict(result="excluded", reason="A challenge misses a forecast interval.")
        forecast["combined"] = {k: v for k, v in combined.items() if k != "predictions"}


def spectrum(doc, records, targets):
    early = [(row, band) for row, band in records if row["role"] == "comparison"]
    forecast, storage = pole_tests(early, targets)
    # Bind all comparison inputs and the requested frequencies, never challenge signals.
    rows = [row if row["role"] == "comparison" else dict(role="forecast", frequency_Hz=row["frequency_Hz"])
            for row in doc["frequencies"]]
    request = json.dumps(dict(doc, frequencies=rows), sort_keys=True, separators=(",", ":"), allow_nan=False)
    forecast["forecast_input_sha256"] = hashlib.sha256(request.encode()).hexdigest()
    challenges = {}
    for row, band in records:
        if row["role"] == "challenge":
            lines = storage_lines(row)
            challenges[row["frequency_Hz"]] = dict(observables(row, band), G_real_Pa=lines["G_real_Pa"][0],
                                                    clamped_real_F_m=lines["clamped_real_F_m"][1])
    combined, complete = pole_tests(records, []) if challenges else (None, None)
    score_predictions(forecast, challenges, combined)
    score_predictions(storage, challenges, complete)
    if challenges and forecast["combined"]["result"] == "excluded" and storage["combined"]["result"] != "excluded":
        storage["combined"] = forecast["combined"]
    storage["scope"] = ("Adds both real responses to the signed and loss checks. Fixed lossless backgrounds. "
                        "An overlap is necessary only. Check the storage calibration and repeat the sweep.")
    forecast["storage"] = storage
    forecast["scope"] = ("Fixed signed coupling, one relaxation and constant parallel loss. A coupling witness "
                         "fits only the two complex directions at the stated frequencies. It cannot establish "
                         "a joint fit of all channels or identify a mechanism.")
    return forecast


def analyze(raw):
    doc = reader["decode"](raw)
    check(type(doc) is dict and doc.keys() == FIELDS and doc["schema"] == SCHEMA and doc["columns"] == COLUMNS
          and doc["source"] in ("external", "synthetic") and doc["convention"] == loss["SIGN"],
          "wrong sweep layout or sign", "Use the exact --show-input schema and exp(+iωt) convention.")
    check(all(type(doc[k]) is str and 0 < len(doc[k].strip()) <= 300 for k in TEXT)
          and len({doc[k].strip() for k in ("specimen", "capacitor", "neutral")}) == 3,
          "missing identity, state, clock or calibration", "Name distinct controls and use a common clock and state.",
          cycle["UNCERTAIN"])
    e = doc["phasor_errors"]
    check(type(e) is dict and e.keys() == set(COLUMNS) and all(cycle["number"](v) and v > 0 for v in e.values()),
          "missing peak error bounds", "Bound clock, reversal, gain, demodulation and fixture errors together.",
          cycle["UNCERTAIN"])
    rows = doc["frequencies"]
    check(type(rows) is list and 2 <= len(rows) <= 32, "sweep length", "Supply 2–32 frequencies.", cycle["BUDGET"])
    records, planned = [], []
    for row in rows:
        if type(row) is dict and row.get("role") == "forecast":
            hz = row.get("frequency_Hz")
            check(row.keys() == {"role", "frequency_Hz"} and cycle["number"](hz) and 1.e-3 <= hz <= 1.e5,
                  "a forecast accepts only a target frequency", "Omit all response data until scoring.")
            planned.append(hz)
        else:
            records.append(reduce_frequency(doc, row))
    result = [row for row, _ in records]
    observed = [r["frequency_Hz"] for r in result if r["role"] == "challenge"]
    targets = planned or observed
    check(len({r["frequency_Hz"] for r in rows}) == len(rows) and bool(planned) != bool(observed)
          and len(result) > len(observed), "missing distinct frequency",
          "Use comparisons with separate forecast frequencies or separate challenge records, never both.")
    passed = all(r["controls_consistent"] for r in result)
    pole = spectrum(doc, records, targets) if passed else None
    followup = "Test held-out frequencies and distinguish optical, thermal and charge histories."
    if not passed:
        followup = "Resolve the blank, electrical boundary and independent response disagreements."
    elif any(item.get("coupling", {}).get("result") == "excluded" for item in (pole, pole.get("combined", {}))):
        followup = "Repeat the conflicting frequencies on a shared phase reference. Check gain and timing errors."
    return dict(schema="quiet.film-sweep.result.v1", status="Estimated", admitted=False, grants=[],
                input_sha256=hashlib.sha256(raw).hexdigest(), source=doc["source"], **{k: doc[k] for k in TEXT},
                results=result, controls_consistent=passed,
                hypotheses=hypotheses(records) if passed and observed else None,
                single_pole=pole,
                scope="Linear first harmonic with simultaneous phasor bounds. A challenge label supplies no custody. "
                      "Mixed predictions condition on challenge electrical loss. Projected ranges are dependent. "
                      "Equal loss residuals do not identify molecular order.",
                next=followup)


def example(kind):
    """Rehearse the published Q53–54 alternatives with full, idealized signed loops."""
    sim = runpy.run_path(str(D/"cancellation.py"))
    forecast = kind == "forecast"
    if forecast:
        kind = "mixed"
    m = 0.1 if kind in ("reversed", "mixed", "stiffer", "shifted") else 0.
    area, h = sim["reciprocal"]["AREA"], sim["reciprocal"]["H"]
    a, b, eps = sim["source"](10.)
    shunt = (b.imag**2/(.64*a.imag)+eps.imag)*tau*10*area/h if kind in ("shunt", "mixed", "shifted") else 0.
    frequencies = []
    n = 16
    target = 10.01 if kind == "shifted" else 100
    for hz in (1, 10, target):
        if forecast and hz == 100:
            frequencies.append(dict(frequency_Hz=hz, role="forecast"))
            continue
        iw = 1j*tau*hz
        modulus, e, dielectric = sim["source"](hz, reversed_fraction=m, parallel_S=shunt)
        if kind == "shifted" and hz >= 10:
            # Original law just inside each component interval but outside the circular error.
            e += (1 if hz == 10 else -1)*1.6e-9*(1+1j)
        if kind == "stiffer" and hz == 100:
            modulus += 100000.  # One changed storage channel, all five drives recomputed.
        load = (1.e-10+1/(iw*1.e7))*h/area
        gamma, field = .001, 20000.

        def drives(shear, u, coupling=e, permittivity=dielectric):
            stress = modulus*shear-coupling*u
            current = iw*(coupling*shear+permittivity*u)
            pair = []
            for sign in (1, -1):
                rows = []
                for j in range(n):
                    z = sign*complex(cos(tau*j/n), sin(tau*j/n))
                    rows.append([float((z*x).real) for x in (shear, u, stress, current)]+[0., 298.15])
                pair.append(rows)
            return pair

        loops = dict(short=drives(gamma, 0.), clamped=drives(0., field),
                     free=drives(e*field/modulus, field), isolated=drives(gamma, -e*gamma/dielectric),
                     shunted=drives(gamma, -e*gamma/(dielectric+load)),
                     neutral_short=drives(gamma, 0., 0.), neutral_clamped=drives(0., field, 0.),
                     capacitor_short=drives(gamma, 0., 0., 3*sim["reciprocal"]["EPS"]),
                     capacitor_clamped=drives(0., field, 0., 3*sim["reciprocal"]["EPS"]))
        frequencies.append(dict(frequency_Hz=hz, phases=n, role="challenge" if hz == target else "comparison",
                                load_F_m=[load.real, load.imag], load_error_F_m=1.e-17, loops=loops))
    return dict(schema=SCHEMA, columns=COLUMNS, convention=loss["SIGN"], source="synthetic",
                specimen="Q54 "+kind, state="ideal reference, optical and temperature channels held constant",
                protocol="Exposed 32 percent trace model. No blind data.", clock="16 uniform phases per period",
                neutral="uncoupled synthetic film", capacitor="ideal electrical control",
                uncertainty_source="Illustrative simultaneous peak phasor sensitivities",
                phasor_errors=dict(zip(COLUMNS, (1.e-11, .0001, .0001, 1.e-10, .0001, .01), strict=True)),
                frequencies=frequencies)


def main(argv=None):
    return reader["run_cli"](argv, __doc__,
                             ("aligned", "reversed", "shunt", "mixed", "forecast", "stiffer", "shifted"),
                             "Q54 loops, a forecast or a challenge to the shared relaxation", example, analyze)


if __name__ == "__main__":
    sys.exit(main())
