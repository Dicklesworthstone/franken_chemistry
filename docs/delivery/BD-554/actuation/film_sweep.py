"""Estimate the signed reciprocal response of one film from synchronized reversal loops."""
from dataclasses import dataclass
import hashlib
import json
from math import cos, fsum, isfinite, sin, tau, ulp
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
gap = runpy.run_path(str(D/"release_window.py"))
loss = runpy.run_path(str(D/"film_null.py"))
cycle = gap["cycle"]
check, Refused = gap["check"], gap["Refused"]
SCHEMA = "quiet.film-sweep.v1"
COLUMNS = ["shear", "field_V_m", "stress_Pa", "current_A_m2", "tilt_rad", "temperature_K"]
TEXT = ("specimen", "state", "protocol", "clock", "uncertainty_source", "neutral", "capacitor")
DRIVES = ("short", "clamped", "free", "isolated", "shunted", "neutral_short", "neutral_clamped",
          "capacitor_short", "capacitor_clamped")
FIELDS = {"schema", "convention", "columns", "source", "phasor_errors", "frequencies", *TEXT}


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

    def __add__(self, other):
        z = self.z+other.z
        return Disc(z, self.r+other.r+4*ulp(abs(z)))

    def __sub__(self, other):
        return self+(-other)

    def __mul__(self, other):
        size = abs(self.z)*abs(other.z)
        return Disc(self.z*other.z, abs(self.z)*other.r+abs(other.z)*self.r+self.r*other.r+8*ulp(size))

    def __truediv__(self, other):
        margin = abs(other.z)-other.r
        check(margin > 0, "reference or excitation determinant includes zero",
              "Resolve both independent drives, the electrical load and their phases.", cycle["EXTRACT"])
        value = self.z/other.z
        return Disc(value, (self.r+abs(value)*other.r)/margin+16*ulp(abs(value)))

    def intersects(self, other):
        return abs(self.z-other.z) <= self.r+other.r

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
        err = errors[name]+32*ulp(max(map(abs, (*a, *b))))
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
          and load[0] >= 0 and load[1] <= 0 and abs(complex(*load)) > radius,
          "missing or unresolved passive shunt", "Give calibrated Y h/(iω area) and its error.", cycle["UNCERTAIN"])
    shunt = Disc(complex(*load), radius)
    omega = tau*row["frequency_Hz"]
    iw = Disc(1j*omega, 4*ulp(omega))
    odd, even = {}, {}
    for key in DRIVES:
        odd[key], even[key] = reversal(loops[key], doc["phasor_errors"], row["phases"])

    values = coefficients(odd["short"], odd["clamped"], iw)
    modulus, direct, converse, eps = values
    derived = dict(schema="quiet.film-loss.v1", source=doc["source"], frequency_Hz=row["frequency_Hz"],
                   convention=loss["SIGN"], values={}, absolute_bounds={},
                   **{k: doc[k] for k in loss["TEXT"]})
    for name, x in zip(loss["KEYS"], values, strict=True):
        derived["values"][name] = [x.z.real, x.z.imag]
        derived["absolute_bounds"][name] = [x.r, x.r]
    try:
        residual = loss["solve"](derived)
    except loss["Refused"] as exc:
        raise Refused(exc.result["code"], f'{row["frequency_Hz"]} Hz, {exc}', exc.result["next"]) from exc
    # A fixed parallel conductivity produces leftover dielectric loss sigma/omega.
    # Use an outer product bound because the two factors share the same loss data.
    left, right = residual["passive_residual"]
    sigma = [omega*left*(-eps.z.imag-eps.r), omega*right*(-eps.z.imag+eps.r)]
    tests = {}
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
                loss=residual, required_parallel_S_m=sigma, tests=tests, controls=blanks, reversal=extra,
                controls_consistent=all(x.get("boundary_includes_zero", True) and x["overlaps"] for x in tests.values())
                and all(x["includes_zero"] for x in blanks.values()))


def intersection(boxes):
    left, right = max(x[0] for x in boxes), min(x[1] for x in boxes)
    return [left, right] if left <= right else None


def analyze(raw):
    check(0 < len(raw) <= cycle["LIMIT"], "record size", "Supply one sweep up to 4 MiB.", cycle["BUDGET"])
    try:
        doc = json.loads(raw.decode("utf8"), object_pairs_hook=cycle["unique"])
    except Refused:
        raise
    except (ValueError, RecursionError) as exc:
        raise Refused(cycle["CONVENTION"], "invalid sweep", "Supply one UTF-8 JSON object.") from exc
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
    result = [reduce_frequency(doc, row) for row in rows]
    check(len({r["frequency_Hz"] for r in result}) == len(result)
          and {r["role"] for r in result} == {"comparison", "challenge"}, "missing distinct frequency",
          "Declare at least one separate challenge frequency. Record prior exposure outside the sweep.")
    fits = {}
    for name, get in (("constant_residual", lambda r: r["loss"]["passive_residual"]),
                      ("constant_parallel_S_m", lambda r: r["required_parallel_S_m"])):
        earlier = intersection([get(r) for r in result if r["role"] == "comparison"])
        later = intersection([get(r) for r in result if r["role"] == "challenge"])
        fits[name] = dict(comparison=earlier, challenge=later,
                          common=intersection([earlier, later]) if earlier and later else None)
    passed = all(r["controls_consistent"] for r in result)
    return dict(schema="quiet.film-sweep.result.v1", status="Estimated", admitted=False, grants=[],
                input_sha256=hashlib.sha256(raw).hexdigest(), source=doc["source"], **{k: doc[k] for k in TEXT},
                results=result, controls_consistent=passed, hypotheses=fits if passed else None,
                scope="Linear first harmonic with simultaneous phasor bounds. A challenge label supplies no custody. "
                      "Equal loss residuals do not identify molecular order.",
                next=("Test held-out frequencies and distinguish optical, thermal and charge histories."
                      if passed else "Resolve the blank, electrical boundary and independent response disagreements."))


def example(kind):
    """Rehearse the published Q53–54 alternatives with full, idealized signed loops."""
    sim = runpy.run_path(str(D/"cancellation.py"))
    m = 0.1 if kind == "reversed" else 0.
    area, h = sim["reciprocal"]["AREA"], sim["reciprocal"]["H"]
    a, b, eps = sim["source"](10.)
    shunt = (b.imag**2/(.64*a.imag)+eps.imag)*tau*10*area/h if kind == "shunt" else 0.
    frequencies = []
    n = 16
    for hz in (1, 10, 100):
        iw = 1j*tau*hz
        modulus, e, dielectric = sim["source"](hz, reversed_fraction=m, parallel_S=shunt)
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
        frequencies.append(dict(frequency_Hz=hz, phases=n, role="challenge" if hz == 100 else "comparison",
                                load_F_m=[load.real, load.imag], load_error_F_m=1.e-17, loops=loops))
    return dict(schema=SCHEMA, columns=COLUMNS, convention=loss["SIGN"], source="synthetic",
                specimen="Q54 "+kind, state="ideal reference, optical and temperature channels held constant",
                protocol="Exposed 32 percent trace model. No blind data.", clock="16 uniform phases per period",
                neutral="uncoupled synthetic film", capacitor="ideal electrical control",
                uncertainty_source="Illustrative simultaneous peak phasor sensitivities",
                phasor_errors=dict(zip(COLUMNS, (1.e-11, .0001, .0001, 1.e-10, .0001, .01), strict=True)),
                frequencies=frequencies)


def main(argv=None):
    return gap["run_cli"](argv, __doc__, ("aligned", "reversed", "shunt"),
                          "synthetic signed Q54 loops", example, analyze)


if __name__ == "__main__":
    sys.exit(main())
