"""Run with python3 -IB -Werror docs/delivery/FW-82/test_dma.py."""
import hashlib
import json
import runpy
import subprocess
import sys
import tomllib
import unittest
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROGRAM = HERE / "dma.py"
d = runpy.run_path(str(PROGRAM))
analyze, Refused = d["analyze"], d["Refused"]
TABLE = HERE / "synthetic-dma.csv"
FULL = TABLE.read_bytes()
HEADER, LEFT, RIGHT, MIDDLE = FULL.splitlines()
TWO = b"\n".join((HEADER, LEFT, RIGHT)) + b"\n"
GRID = ["0.1", "1", "10"]
TARGET = ["5600000", "4400000"]
ORACLE = HERE.parents[2] / "data/mvc0-oracles/fchem-oracle-maxwell-wlf-gf01.toml"


def direct(w, times, weights):
    """Evaluate from the real and imaginary parts of 1 - 1/(1 + i*w*tau)."""
    real, imaginary = weights[0], F(0)
    for tau, weight in zip(times, weights[1:], strict=True):
        u = w * tau
        real += weight - weight / (1 + u ** 2)
        imaginary += weight * u / (1 + u ** 2)
    return real, imaginary


def face_intersection(equations):
    """Gauss-Jordan elimination on one candidate vertex, with no optimizer or tolerances."""
    rows = [[*a, b] for a, b in equations]
    for col in range(len(rows)):
        pivot = next((i for i in range(col, len(rows)) if rows[i][col]), None)
        if pivot is None:
            return None
        rows[col], rows[pivot] = rows[pivot], rows[col]
        rows[col] = [x / rows[col][col] for x in rows[col]]
        for i, row in enumerate(rows):
            if i != col:
                rows[i] = [a - row[col] * b for a, b in zip(row, rows[col], strict=True)]
    return tuple(row[-1] for row in rows)


def vertices(raw, times, query, cap=None):
    n = len(times) + 1
    axes = [tuple(F(i == j) for j in range(n)) for i in range(n)]
    faces = [(axis, F(0)) for axis in axes]
    def coefficients(w):
        return tuple(zip(*(direct(w, times, axis) for axis in axes), strict=True))
    rows = [tuple(map(F, row.split(",")[6:])) for row in raw.decode().splitlines()[1:]]
    for w, a, b, c, e in rows:
        storage, loss = coefficients(w)
        faces.extend(((storage, a), (storage, b), (loss, c), (loss, e)))
    if cap is not None:
        faces.append((coefficients(query)[0], cap))
    for choice in combinations(faces, n):
        p = face_intersection(choice)
        if p is None or min(p) < 0:
            continue
        for w, a, b, c, e in rows:
            s, l = direct(w, times, p)
            if not (a <= s <= b and c <= l <= e):
                break
        else:
            s, l = direct(query, times, p)
            if cap is None or s <= cap:
                yield s, l


def single_mode_oracle(chosen, errors):
    """At tau=1, use x=S(0.5), y=S(2) as coordinates instead of Maxwell weights.

    The outer readings give a box cut by 5.1 <= y-x <= 5.7 MPa, symmetric
    around (2.8, 8.2). The spring (4x-y)/3 is positive throughout, hence the
    differences form twice the centered polygon. Intersect the edges exactly.
    """
    strips = [(1, 0, 400000), (0, 1, 400000), (-1, 1, 600000)]
    for w in chosen:
        a = (5 * w**2 / (1 + w**2) - 1) / 3
        b = 5 * w / (3 * (1 + w**2))
        s, l = errors[w]
        strips.extend(((1-a, a, 2*s), (-b, b, 2*l)))
    edges = [(p, q, sign*k) for p, q, k in strips for sign in (1, -1)]
    vertices = []
    for (a, b, c), (d, e, f) in combinations(edges, 2):
        det = a*e - b*d
        if det:
            dx, dy = F(c*e-b*f) / det, F(a*f-c*d) / det
            if all(abs(p*dx + q*dy) <= k for p, q, k in strips):
                vertices.append((dx, dy))
    return max((x+y)/2 for x, y in vertices), max(5*(y-x)/6 for x, y in vertices)


def cycle_bounds():
    """Machin identity with consecutive alternating sums bracketing each arctangent."""
    def atan(q, n):
        return sum(F((-1)**i, (2*i+1)*q**(2*i+1)) for i in range(n))
    return 32*atan(5, 40) - 8*atan(239, 13), 32*atan(5, 41) - 8*atan(239, 12)


def wide_sweep(t="306.15", mode="tension"):
    # A 1 MPa spring and 9 MPa at 1 s. S=1+9*49/50 and L=9*7/50 at 7 rad/s.
    return HEADER + b"\n" + "".join(
        f"Wide,synthetic,{mode},{t},0.001,0.002,{w},{s},{s},{l},{l}\n"
        for w, s, l in [(1, 5500000, 4500000), (7, 9820000, 1260000)]).encode()


class LabReading(unittest.TestCase):
    def test_enclose_cyclic_rate_at_both_extremes_of_decimal_input(self):
        low, high = cycle_bounds()
        for hz in ("0.000000000001", "1", "9999999999999.999999999999"):
            query = d["lab_query"](["-173.15", hz])
            self.assertEqual(query["temperature_K"], "100")
            a, b = map(F, query["omega_bounds_rad_s"])
            self.assertLess(a, low*F(hz))
            self.assertLess(low, high)
            self.assertLess(high*F(hz), b)
            self.assertLessEqual(b-a, F(hz)/10**48)

    def test_one_hz_is_not_one_radian_per_second(self):
        for name in ("tension", "shear"):
            raw = wide_sweep(mode=name)
            answer = analyze(raw, None, ["1"], at_hz=["33", "1"])
            self.assertEqual(answer["status"], "feasible")
            self.assertEqual(answer["mode"], name)
            self.assertEqual(answer["claim_class"], "Estimated")
            self.assertFalse(answer["admitted"])
            self.assertEqual(answer["grants"], [])
            self.assertEqual(answer["input_sha256"], hashlib.sha256(raw).hexdigest())
            self.assertEqual(F(answer["temperature_K"]), F("306.15"))
            self.assertNotIn("omega_rad_s", answer)
            for rate in cycle_bounds():
                s, l = direct(rate, [F(1)], [F(1000000), F(9000000)])
                for key, value in (("storage_Pa", s), ("loss_Pa", l)):
                    a, b = map(F, answer[key])
                    self.assertLess(a, value)
                    self.assertLess(value, b)
                    self.assertLess(b-a, F(1, 10**40))
            usual = analyze(raw, "1", ["1"])
            self.assertEqual(usual["storage"]["high"]["storage_Pa"], "5500000")
            self.assertEqual(usual["loss"]["high"]["loss_Pa"], "4500000")
            self.assertGreater(F(answer["storage_Pa"][0]), 9770000)
            self.assertLess(F(answer["loss_Pa"][1]), 1410000)

    def test_frequency_boundary_wrong_temperature_and_conflicting_switches(self):
        wide = wide_sweep()
        def narrowed(rate):
            return wide.replace(b"7,9820000,9820000,1260000,1260000", rate + b",0,10000000,0,4500000")
        at = ["33", "1"]
        good = narrowed(b"6.283185307180")
        self.assertEqual(analyze(good, None, ["1"], at_hz=at)["status"], "feasible")
        for data, q, code in [
            (narrowed(b"6.283185307179"), at, "FCHEM-PROT-OUT-OF-BAND"),
            (wide, ["33", "0.1"], "FCHEM-PROT-OUT-OF-BAND"),
            (wide, ["32.999999999999", "1"], d["OUTSIDE"]),
            (wide, ["-173.1501", "1"], d["INVALID"]),
            (wide, ["-0", "0"], d["INVALID"]),
            (wide, ["3e1", "1"], d["INVALID"]),
            (wide, ["33", "1.0000000000001"], d["INVALID"]),
        ]:
            with self.subTest(query=q, code=code), self.assertRaises(Refused) as ctx:
                analyze(data, None, ["1"], at_hz=q)
            self.assertEqual(ctx.exception.code, code)
            self.assertTrue(ctx.exception.action)
        for opts in (dict(omega="1"), dict(temperature="306.15"), dict(target=TARGET),
                     dict(resolution=["10", "10"]), dict(probes=[["1", "0", "0"]])):
            with self.assertRaises(Refused):
                analyze(wide, tau=["1"], at_hz=at, **(dict(omega=None) | opts))
        with self.assertRaises(Refused) as ctx:
            analyze(wide, None, ["1"], at_hz=at, pivots=0)
        self.assertEqual(ctx.exception.code, d["BUDGET"])

    def test_human_and_json_with_negative_celsius_and_empty_grid(self):
        def run(raw, *args, code=0):
            cmd = [sys.executable, "-IB", "-Werror", PROGRAM, "-", "--tau", "1", "--at-hz", "-5", "1", *args]
            r = subprocess.run(cmd, input=raw, capture_output=True, timeout=60)
            self.assertEqual(r.returncode, code, r.stderr)
            self.assertNotIn(b"Traceback", r.stderr)
            return r.stdout.decode()
        raw = wide_sweep("268.15", "shear")
        text = run(raw)
        for term in ("G′ storage", "G″ loss", "-5 °C", "268.15 K", "1 Hz"):
            self.assertIn(term, text)
        self.assertNotIn("No nonnegative", text)
        self.assertEqual(json.loads(run(raw, "--json")), analyze(raw, None, ["1"], at_hz=["-5", "1"]))
        bad = raw.replace(b"9820000", b"9720000")
        self.assertIn("No nonnegative", run(bad))
        self.assertNotIn("storage_Pa", json.loads(run(bad, "--json")))
        for extra in (("--omega", "1"), ("--at-hz", "-5", "2"), ("--temperature", "268.15")):
            self.assertEqual(json.loads(run(raw, *extra, "--json", code=2))["code"], d["INVALID"])


INSTRUMENT = (HERE / "instrument-shear.csv").read_bytes()
EXPORT_HEADER, CHANNEL_1, CHANNEL_2 = INSTRUMENT.splitlines()


def export_rows(*readings, specimen="strip-A", state="synthetic-dry", temperature="33"):
    return EXPORT_HEADER + b"\n" + "".join(
        f"{specimen},{state},shear,{temperature},0.1,0.2,{line},20,5,1\n"
        for line in readings).encode()


class InstrumentSweep(unittest.TestCase):
    def check_units(self, doc):
        # omega_bounds_rad_s is the actual converted query. All kernel coordinates,
        # including nested witnesses and polynomial sources, must be reported in Hz.
        body = json.dumps(doc).replace("omega_bounds_rad_s", "")
        for name in ("rad_s", "tau_s", "rate_per_s", "rate_polynomial", "rad/s"):
            self.assertNotIn(name, body)
        self.assertEqual(doc["instrument"]["frequency_unit"], "Hz")

    def test_export_and_exact_cyclic_rates_down_to_the_last_digit(self):
        low, high = cycle_bounds()
        for raw in (INSTRUMENT, INSTRUMENT.replace(b"\n", b"\r\n")):
            for freq, storage, loss in (("0.5", "1800000", "1600000"), ("1", "3000000", "2000000"),
                                        ("2", "4200000", "1600000")):
                doc = analyze(raw, None, peaks_hz=GRID, at_hz=["33", freq],
                              unlisted_times=True, target=[storage, loss])
                self.check_units(doc)
                self.assertEqual(doc["input_sha256"], hashlib.sha256(raw).hexdigest())
                self.assertEqual(doc["instrument"]["dimensions_mm"], dict(length="20", width="5", thickness="1"))
                self.assertEqual(doc["peak_Hz"], ["10", "1", "1/10"])
                self.assertEqual(doc["band_Hz"], ["1/2", "2"])
                self.assertEqual((doc["temperature_K"], doc["strain_fraction"], doc["linear_limit"]),
                                 ("6123/20", "1/1000", "1/500"))
                for peak, bounds in zip(map(F, doc["peak_Hz"]), doc["tau_bounds_s"], strict=True):
                    self.assertLess(F(bounds[0]), 1/(high*peak))
                    self.assertLess(1/(low*peak), F(bounds[1]))
                self.assertEqual(doc["target"]["satisfying_spectra"], "all")
                self.assertEqual(doc["arbitrary_times"]["decision"], "all")
                self.assertEqual(doc["storage"]["low"]["weights_Pa"], ["0", "4000000", "0"])
                self.assertEqual(doc["storage"]["low"]["equilibrium_Pa"], "1000000")
                for name, value in (("storage", storage), ("loss", loss)):
                    self.assertEqual(doc["arbitrary_times"][name+"_Pa"], [value, value])
                    for extreme in doc[name].values():
                        self.assertEqual(extreme[name+"_Pa"], value)
        for target in (["2999999.999999999999", "0"], ["3000000", "2000000.000000000001"]):
            for peaks in (["1"], ["10"], None):
                doc = analyze(INSTRUMENT, None, peaks_hz=peaks, at_hz=["33", "1"],
                              target=target, unlisted_times=True)
                self.check_units(doc)
                self.assertEqual(doc["arbitrary_times"]["decision"], "none")
                if peaks == ["1"]:
                    self.assertEqual(doc["target"]["satisfying_spectra"], "none")
                else:
                    self.assertEqual(doc["unlisted_fit"]["spring"]["peak_polynomial"], ["1", "-1"])

    def test_counterexample_and_follow_up_keep_frequency_units(self):
        raw = export_rows("0.5,2.6,3,3.4,3.8", "2,8,8.4,3.4,3.8")
        result = analyze(raw, None, peaks_hz=["1"], at_hz=["33", "1"], target=["5700000", "4250000"],
                         unlisted_times=True)
        self.check_units(result)
        self.assertEqual(result["target"]["satisfying_spectra"], "all")
        self.assertEqual(result["arbitrary_times"]["decision"], "opposite_witnesses")
        other = result["arbitrary_times"]["counterexample"]
        p = F(other["peak_Hz"])
        self.assertNotEqual(p, 1)
        weights = [F(other["equilibrium_Pa"]), *map(F, other["weights_Pa"])]
        for f, lo, hi in ((F(1, 2), 2600000, 3000000), (F(2), 8000000, 8400000)):
            s, l = direct(f, [1/p], weights)
            self.assertTrue(lo <= s <= hi and 3400000 <= l <= 3800000)
        self.assertGreater(direct(F(1), [1/p], weights)[0], 5700000)
        result = analyze(raw, None, peaks_hz=GRID, at_hz=["33", "1"], resolution=["40000", "40000"],
                         probes_hz=[["1", "20000", "20000"]])
        self.check_units(result)
        self.assertEqual(result["resolution"]["choices_Hz"], [["1"]])
        self.assertEqual(result["resolution"]["trials"][-1]["storage"]["common_readings"][0]["frequency_Hz"], "1")

    def test_128_generated_spectra_in_mpa_and_cycles(self):
        from random import Random
        rng = Random(88274)

        def interval(x):
            # Independent MPa export rounded outwards to a micro-pascal.
            def decimal(k):
                return f"{k//10**12}.{k%10**12:012d}"
            return decimal((x*10**6)//1) + "," + decimal(-((-x*10**6)//1))

        for trial in range(128):
            peaks = list(map(F, rng.sample(range(1, 30), 1 + trial%4)))
            weights = [F(rng.randrange(0, 4000000)) for _ in range(len(peaks)+1)]

            def at(f):
                # Complex modulus f/(f-i*p). Keep its real and imaginary parts as exact ratios.
                s, l = weights[0], F(0)
                for p, k in zip(peaks, weights[1:], strict=True):
                    s += k*f*f/(p*p+f*f)
                    l += k*p*f/(p*p+f*f)
                return s, l

            raw = export_rows(*(f"{f}," + ",".join(map(interval, at(f))) for f in (1, 3, 11, 32)))
            query = rng.randrange(1, 33)
            report = analyze(raw, None, at_hz=["33", str(query)], peaks_hz=list(map(str, peaks)),
                             unlisted_times=True)
            self.assertEqual(report["status"], "feasible")
            self.check_units(report)
            for name, expected in zip(("storage", "loss"), at(query), strict=True):
                k = name+"_Pa"
                lo, hi = map(F, report["arbitrary_times"][k])
                self.assertTrue(lo <= expected <= hi)
                self.assertTrue(F(report[name]["low"][k]) <= expected <= F(report[name]["high"][k]))
                for point in report[name].values():
                    values = [F(point["equilibrium_Pa"]), *map(F, point["weights_Pa"])]
                    times = [1/F(v) for v in report["peak_Hz"]]
                    self.assertEqual(direct(F(query), times, values),
                                     (F(point["storage_Pa"]), F(point["loss_Pa"])))
                    for line in raw.splitlines()[1:]:
                        f, a, b, c, e = map(F, line.decode().split(",")[6:11])
                        s, l = direct(f, times, values)
                        self.assertTrue(a <= s/10**6 <= b and c <= l/10**6 <= e)

    def test_instrument_public_cli(self):
        def invoke(*flags, error=False):
            proc = subprocess.run([sys.executable, "-IB", "-Werror", PROGRAM, "-", "--at-hz", "33", "1", *flags],
                                  input=INSTRUMENT, timeout=60, capture_output=True)
            self.assertEqual(proc.returncode, 2 if error else 0, (proc.stderr, proc.stdout[:230]))
            self.assertFalse(proc.stderr)
            return proc.stdout
        opts = ("--peaks-hz", "0.1", "1", "10", "--target", "3000000", "2000000", "--unlisted-times")
        doc = json.loads(invoke(*opts, "--json"))
        self.assertEqual(doc, analyze(INSTRUMENT, None, peaks_hz=GRID, at_hz=["33", "1"],
                                     unlisted_times=True, target=["3000000", "2000000"]))
        self.assertIn(b"3,000,000.00", invoke(*opts))
        self.assertIn(b"Hz", invoke("--peaks-hz", "1", "--resolution", "0", "0", "--probe-hz", "1", "0", "0"))
        for bad in (("--tau", "1"), ("--peaks-hz", "1", "--peaks-hz", "10"), ("--probe", "1", "0", "0")):
            result = json.loads(invoke(*opts, *bad, "--json", error=True))
            self.assertEqual(result["claim_class"], "Refused")

    def test_no_guessing_units_history_or_geometry(self):
        for a, b, expected in ((b"frequency_Hz", b"omega_rad_s", d["INVALID"]),
                               (b"20,5,1", b"20,5,0", d["INVALID"]),
                               (b"20,5,1", b"20,5,2", "FCHEM-ID-POOLED-METHOD"),
                               (b"strip-A", b"strip-B", "FCHEM-ID-POOLED-METHOD"),
                               (b"33,0.1", b"33,1", "FCHEM-PROT-STRAIN-DOMAIN"),
                               (b"1.8,1.8", b",1.8", "FCHEM-CLM-UNSTATED-UNCERTAINTY"),
                               (b"33,0.1", b"34,0.1", "FCHEM-PROT-TTS-INVALID"),
                               (b"33,0.1", b"-173.16,0.1", d["INVALID"])):
            with self.assertRaises(Refused, msg=a) as raised:
                analyze(INSTRUMENT.replace(a, b, 1), None, at_hz=["33", "1"], peaks_hz=["1"])
            self.assertEqual(raised.exception.code, expected)
        for raw, w, kw in ((INSTRUMENT, "1", {}), (INSTRUMENT, None, dict(tau=["1"])),
                           (INSTRUMENT, None, dict(peaks_hz=["1", "1.0"])),
                           (INSTRUMENT, None, dict(peaks_hz=["0"])),
                           (INSTRUMENT, None, dict(probes=[["1", "0", "0"]])),
                           (INSTRUMENT, None, dict(at_hz=["33", "0.499999999999"])),
                           (INSTRUMENT, None, dict(at_hz=["32", "1"])),
                           (TWO, None, dict(peaks_hz=["1"])), (TWO, "1", dict(probes_hz=[["1", "0", "0"]]))):
            with self.assertRaises(Refused, msg=(w, kw)):
                analyze(raw, w, **(dict(at_hz=["33", "1"], unlisted_times=True) | kw))
        # Consumers that require an SI time grid must refuse this header.
        with self.assertRaises(Refused):
            d["sweep"](INSTRUMENT)
        conflict = INSTRUMENT + CHANNEL_1.replace(b"1.8,1.8", b"1.9,2.0") + b"\n"
        doc = analyze(conflict, None, at_hz=["33", "1"], peaks_hz=["1"], unlisted_times=True)
        self.assertEqual(doc["unlisted_fit"]["status"], "inconsistent")
        self.assertNotIn("arbitrary_times", doc)


class Isotherm(unittest.TestCase):
    def check_witness(self, point, answer, raw):
        times = list(map(F, answer["tau_s"]))
        weights = [F(point["equilibrium_Pa"]), *map(F, point["weights_Pa"])]
        self.assertGreaterEqual(min(weights), 0)
        for row in raw.decode().splitlines()[1:]:
            w, a, b, c, e = map(F, row.split(",")[6:])
            s, l = direct(w, times, weights)
            self.assertTrue(a <= s <= b and c <= l <= e)
        values = direct(F(answer["omega_rad_s"]), times, weights)
        self.assertEqual(values, (F(point["storage_Pa"]), F(point["loss_Pa"])))
        return values

    def test_one_mode_extremes_match_independent_vertices_and_original_simplex(self):
        # Loss-only, zero and parallel objectives have nonunique answers.
        # Check the values and every original bound on the chosen points.
        for raw in (TWO, FULL, FULL.replace(b"4480000,4520000", b"0,0"),
                    FULL.replace(b"5480000,5520000", b"0,0")):
            _, rows = d["sweep"](raw)
            times = [F(1)]
            for w in (F(1, 2), F("0.999999999999"), F(1), F(2)):
                s, l = d["response"](w, times)
                for cap in (None, F(5500000), F(0)):
                    a, b = d["constraints"](rows, times)
                    if cap is not None:
                        a.append(s)
                        b.append(cap)
                    points = set(vertices(raw, times, w, cap))
                    costs = (s, l, (F(0), F(0)), s)
                    full = d["LP"]["region_projections"](a, b, costs, iter(range(1500)))
                    for matrix, limits in ((a, b), (a[::-1], b[::-1])):
                        fast = d["project"](matrix, limits, costs, iter(range(1500)))
                        self.assertEqual(fast is None, not points)
                        self.assertEqual(fast is None, full is None)
                        if not points:
                            continue
                        for cost, pair, expected in zip(costs, fast, full, strict=True):
                            for pt, other in zip(pair, expected, strict=True):
                                self.assertGreaterEqual(min(pt), 0)
                                self.assertTrue(all(d["LP"]["dot"](row, pt) <= rhs
                                                    for row, rhs in zip(a, b, strict=True)))
                                self.assertEqual(d["LP"]["dot"](cost, pt), d["LP"]["dot"](cost, other))
                        for i in range(2):
                            values = [v[i] for v in points]
                            self.assertEqual([direct(w, times, x)[i] for x in fast[i]], [min(values), max(values)])

    def test_full_rows_reject_a_spurious_loss_end_and_charge_both_solves(self):
        # The relaxed LP alone allows an excessive modal weight. Its
        # storage error cannot be corrected with a nonnegative spring.
        rows = [(F(1, 3), F(0), F(1), F(0), F(6)),
                (F(5, 3), F(6, 17), F(142, 17), F(24, 17), F(109, 17))]
        a, b = d["constraints"](rows, [F(1)])
        costs = d["response"](F(10, 3), [F(1)])
        lp = d["LP"]
        keep = d["one_mode_rows"](a, b, costs)
        budget = iter(range(1500))
        small = lp["region_projections"]([a[i] for i in keep], [b[i] for i in keep],
                                         [costs[0], d["negative"](costs[1])], budget)
        full = lp["region_projections"](a, b, costs, budget)
        self.assertGreater(small[1][0][1], full[1][1][1])
        self.assertGreater(lp["dot"](a[0], small[1][0]), b[0])
        used = next(budget)
        self.assertEqual(d["project"](a, b, costs, iter(range(used))), full)
        with self.assertRaises(Refused) as err:
            d["project"](a, b, costs, iter(range(used-1)))
        self.assertEqual(err.exception.code, d["BUDGET"])

    def test_reference_moduli_recovered_at_the_reference_temperature(self):
        fixture = tomllib.loads(ORACLE.read_text())
        self.assertTrue(fixture["meta"]["synthetic"])
        self.assertFalse(fixture["meta"]["measured_corpus_eligible"])
        x, ref = fixture["inputs"], fixture["closed_form_reference"]
        exact = TWO.replace(b"2600000,3000000,3400000,3800000", b"2800000,2800000,3600000,3600000")
        exact = exact.replace(b"8000000,8400000,3400000,3800000", b"8200000,8200000,3600000,3600000")
        r = analyze(exact, x["omega_rad_s"], [x["tau_1_s"]], temperature=x["wlf_t_ref_k"],
                    target=["5500000", "4500000"])
        self.assertEqual(r["target"]["satisfying_spectra"], "all")
        for channel in ("storage", "loss"):
            for p in r[channel].values():
                self.assertEqual(self.check_witness(p, r, exact),
                                 (F(ref["e_storage_ref_pa"]), F(ref["e_loss_ref_pa"])))
                self.assertEqual(F(p["equilibrium_Pa"]), F(x["e_inf_pa"]))
                self.assertEqual(list(map(F, p["weights_Pa"])), [F(x["e_1_pa"])])
        self.assertFalse(r["admitted"])
        self.assertEqual(r["grants"], [])
        self.assertEqual(r["claim_class"], "Estimated")
        with self.assertRaises(Refused) as error:
            analyze(exact, "1", GRID, temperature=x["wlf_t_eval_k"])
        self.assertEqual(error.exception.code, "FCHEM-PROT-OUT-OF-BOX")

    def test_bounds_and_joint_ceiling_match_every_vertex(self):
        for grid, omega, limit in ((GRID, "1", 5300000), (["0.5", "2"], "0.75", 4300000),
                                   (["1"], "0.5", 2800000), (["1", "5"], "2", 8300000)):
            with self.subTest(times=grid, omega=omega):
                times = list(map(F, grid))
                points = list(vertices(TWO, times, F(omega)))
                answer = analyze(TWO, omega, grid, target=[str(limit), "4400000"])
                if not points:
                    self.assertEqual(answer["status"], "incompatible_on_grid")
                    continue
                for index, name in enumerate(("storage", "loss")):
                    expected = [xy[index] for xy in points]
                    for edge, value in (("low", min(expected)), ("high", max(expected))):
                        self.assertEqual(self.check_witness(answer[name][edge], answer, TWO)[index], value)
                cap = list(vertices(TWO, times, F(omega), F(limit)))
                best = answer["target"]["best_loss_under_ceiling"]
                self.assertEqual(self.check_witness(best, answer, TWO)[1] if best else None,
                                 max((l for _, l in cap), default=None))

    def test_more_readings_shrink_the_set_and_decide_both_thresholds(self):
        pair = analyze(TWO, "1", GRID, target=TARGET)
        full = analyze(FULL, "1", GRID, target=TARGET)
        self.assertEqual(pair["target"]["satisfying_spectra"], "some")
        for key, expected in (("passing", True), ("failing", False)):
            s, l = self.check_witness(pair["target"][key], pair, TWO)
            self.assertEqual(s <= 5600000 and l >= 4400000, expected)
        self.assertEqual(full["target"]["satisfying_spectra"], "all")
        self.assertIsNone(full["target"]["failing"])
        self.check_witness(full["target"]["passing"], full, FULL)
        for name, expected in (("storage", (5480000, 5520000)), ("loss", (4480000, 4520000))):
            low, high = (F(full[name][side][name + "_Pa"]) for side in ("low", "high"))
            self.assertEqual((low, high), expected)
            self.assertLess(F(pair[name]["low"][name + "_Pa"]), low)
            self.assertGreater(F(pair[name]["high"][name + "_Pa"]), high)

    def test_two_individually_possible_targets_are_incompatible_together(self):
        r = analyze(TWO, "1", GRID, target=["5300000", "4700000"])
        self.assertLess(F(r["storage"]["low"]["storage_Pa"]), 5300000)
        self.assertGreater(F(r["loss"]["high"]["loss_Pa"]), 4700000)
        self.assertEqual(r["target"]["satisfying_spectra"], "none")
        self.assertIsNone(r["target"]["passing"])
        best = r["target"]["best_loss_under_ceiling"]
        s, l = self.check_witness(best, r, TWO)
        self.assertEqual(s, 5300000)
        self.assertTrue(4634014 < l < 4634015)
        too_low = analyze(TWO, "1", GRID, target=["1000000", "0"])
        self.assertIsNone(too_low["target"]["best_loss_under_ceiling"])
        self.assertEqual(too_low["target"]["satisfying_spectra"], "none")

    def test_empty_is_conditional_and_a_budget_miss_never_becomes_empty(self):
        for raw, grid in ((TWO, ["0.1"]), (FULL + MIDDLE.replace(b"4480000,4520000", b"0,1") + b"\n", GRID)):
            r = analyze(raw, "1", grid, target=TARGET)
            self.assertEqual(r["status"], "incompatible_on_grid")
            self.assertNotIn("target", r)
            self.assertNotIn("storage", r)
            self.assertIn("Other relaxation grids", r["next_action"])
        for n in (0, 1):
            with self.assertRaises(Refused) as error:
                analyze(TWO, "1", GRID, target=TARGET, pivots=n)
            self.assertEqual(error.exception.code, "FCHEM-RUNG-BUDGET")

    def test_units_mode_history_temperature_and_linear_range_cannot_drift(self):
        def reject(raw, suffix):
            with self.assertRaises(Refused) as error:
                analyze(raw, "1", GRID)
            self.assertTrue(error.exception.code.endswith(suffix), error.exception.code)
            self.assertTrue(error.exception.action)
        for old, changed, suffix in (
                (b"tension", b"shear", "POOLED-METHOD"), (b"GF-01", b"GF-02", "POOLED-METHOD"),
                (b"synthetic", b"aged", "POOLED-METHOD"), (b"0.001", b"0.002", "POOLED-METHOD"),
                (b"298.15", b"308.15", "TTS-INVALID"), (b"0.001", b"0.02", "STRAIN-DOMAIN"),
                (b"3400000", b"", "UNSTATED-UNCERTAINTY")):
            reject(TWO.replace(old, changed, 1), suffix)
        for raw in (b"", b" ", b"\xff", b"1" * 65537, TWO.replace(b"rad_s", b"Hz"),
                    TWO.replace(b"Pa", b"MPa"), TWO.replace(b"2,8000000", b"2,-8000000"),
                    TWO.replace(b"3400000", b"NaN"), TWO.replace(b"3800000", b"0"),
                    TWO.replace(b"0.5,", b"2,"), TWO + (LEFT + b"\n")*31):
            reject(raw, "ANALYTICAL-CONVENTION")
        shear = analyze(TWO.replace(b"tension", b"shear"), "1", GRID)
        self.assertEqual(shear["mode"], "shear")
        # Celsius-sized temperatures (< 100 K) are refused in CSV rows and --temperature; 100 K is allowed.
        self.assertEqual(analyze(TWO.replace(b"298.15", b"100"), "1", GRID, temperature="100")["temperature_K"], "100")
        for bad_t in (b"25", b"99.999999999999"):
            with self.assertRaises(Refused) as error:
                analyze(TWO.replace(b"298.15", bad_t), "1", GRID)
            self.assertEqual(error.exception.code, "FCHEM-IO-ANALYTICAL-CONVENTION")
            self.assertIn("100 K", str(error.exception))
            self.assertIn("298.15 K", error.exception.action)
        for bad_arg in ("25", "99.999999999999"):
            with self.assertRaises(Refused) as error:
                analyze(TWO, "1", GRID, temperature=bad_arg)
            self.assertEqual(error.exception.code, "FCHEM-IO-ANALYTICAL-CONVENTION")
            self.assertIn("100 K", str(error.exception))

    def test_out_of_band_unusable_times_and_permutations(self):
        for w in ("0.499999999999", "2.000000000001"):
            with self.assertRaises(Refused) as error:
                analyze(FULL, w, GRID)
            self.assertEqual(error.exception.code, "FCHEM-PROT-OUT-OF-BAND")
        for times in ([], ["0"], ["-1"], ["NaN"], ["1", "1.0"], ["1e6"], ["2"] * 9):
            with self.assertRaises(Refused):
                analyze(FULL, "1", times)
        original = analyze(TWO, "1", GRID, target=TARGET)
        reordered = analyze(b"\n".join((HEADER, RIGHT, LEFT)), "1", GRID[::-1], target=TARGET)
        self.assertNotEqual(original.pop("input_sha256"), reordered.pop("input_sha256"))
        self.assertEqual(original, reordered)

    def check_trials(self, result, raw=TWO):
        grid = list(map(F, result["tau_s"]))
        plan = result["resolution"]
        limits = F(plan["max_storage_width_Pa"]), F(plan["max_loss_width_Pa"])
        errors = {F(r["omega_rad_s"]): (F(r["storage_half_error_Pa"]), F(r["loss_half_error_Pa"]))
                  for r in plan["offered"]}
        trials, enough = {}, []
        for trial in plan["trials"]:
            chosen = tuple(map(F, trial["frequencies_rad_s"]))
            self.assertNotIn(chosen, trials)
            widths = []
            for index, key in enumerate(("storage", "loss")):
                gap = trial[key]
                pair = (gap["lower"], gap["upper"])
                x, y = [self.check_witness(p, result, raw)[index] for p in pair]
                self.assertEqual(F(gap["width_Pa"]), y-x)
                widths.append(y-x)
                self.assertEqual(tuple(F(r["omega_rad_s"]) for r in gap["common_readings"]), chosen)
                for r in gap["common_readings"]:
                    w = F(r["omega_rad_s"])
                    for p in pair:
                        weights = [F(p["equilibrium_Pa"]), *map(F, p["weights_Pa"])]
                        s, l = direct(w, grid, weights)
                        self.assertLessEqual(abs(F(r["storage_Pa"])-s), errors[w][0])
                        self.assertLessEqual(abs(F(r["loss_Pa"])-l), errors[w][1])
            self.assertEqual(trial["sufficient"], widths[0] <= limits[0] and widths[1] <= limits[1])
            if trial["sufficient"]:
                enough.append(trial["frequencies_rad_s"])
            trials[chosen] = tuple(widths)
            if grid == [1]:
                self.assertEqual(single_mode_oracle(chosen, errors), trials[chosen])
        self.assertEqual(plan["choices_rad_s"], enough)
        self.assertEqual(plan["minimum_count"], len(enough[0]) if enough else None)
        size = len(enough[0]) if enough else len(errors)
        self.assertEqual(list(trials), [c for n in range(size+1) for c in combinations(sorted(errors), n)])
        return trials

    def test_all_sixteen_subsets_match_an_independent_polygon_and_have_common_readings(self):
        offered = [["0.5", "2400", "10000"], ["1.2", "23000", "9000"],
                   ["1.4", "1750", "540"], ["2", "1", "12"]]
        result = analyze(TWO, "1", ["1"], probes=offered, resolution=["0", "0"])
        widths = self.check_trials(result)
        self.assertEqual(len(widths), 16)
        self.assertEqual(widths[()], (400000, 500000))
        self.assertIsNone(result["resolution"]["minimum_count"])
        for small, x in widths.items():
            for large, y in widths.items():
                if set(small) <= set(large):
                    self.assertTrue(x[0] >= y[0] and x[1] >= y[1])

    def test_precise_enough_at_equality_but_not_one_pascal_tighter(self):
        probes = [["1", "20000", "20000"]]
        for requested, count in (("40000", 1), ("39999", None)):
            result = analyze(TWO, "1", GRID, probes=probes, resolution=[requested, "40000"], target=TARGET)
            self.assertEqual(self.check_trials(result)[(1,)], (40000, 40000))
            self.assertEqual(result["resolution"]["minimum_count"], count)
            self.assertEqual(result["target"]["satisfying_spectra"], "some")
            self.assertIn("target sides", result["next_action"])
            self.assertIn("next_action", result["resolution"])
        loose = analyze(TWO, "1", GRID, probes=[["1", "10000000", "10000000"]], resolution=["0", "0"])
        widths = self.check_trials(loose)
        self.assertEqual(widths[()], widths[(1,)])

    def test_two_followups_all_shortest_choices_and_no_measurements_needed(self):
        offers = [["1.25", "20000", "20000"], ["0.8", "20000", "20000"]]
        for limit, count, ties in (("40000", None, []), ("50000", 2, [["4/5", "5/4"]]),
                                   ("140000", 1, [["4/5"], ["5/4"]]), ("600000", 0, [[]])):
            res = analyze(TWO, "1", GRID, probes=offers, resolution=[limit, limit])
            self.check_trials(res)
            self.assertEqual(res["resolution"]["minimum_count"], count)
            self.assertEqual(res["resolution"]["choices_rad_s"], ties)
            self.assertEqual(res["grants"], [])
            self.assertFalse(res["admitted"])
        exact = analyze(TWO, "1", GRID, probes=[[w, "0", "0"] for w, *_ in offers], resolution=["0", "0"])
        widths = self.check_trials(exact)
        self.assertEqual(widths[(F(4, 5), F(5, 4))], (0, 0))
        self.assertEqual(exact["resolution"]["minimum_count"], 2)

    def test_no_truncated_or_out_of_band_design(self):
        offer = ["1", "5", "3"]
        for probes, limits in (([offer], None), (None, ["1", "2"]), ([], ["1", "2"]), ([offer], ["1"]),
                               ([offer, ["1.0", "2", "0"]], ["1", "1"]), ([offer], ["-1", "0"]),
                               ([offer[:2]], ["1", "1"]), ([["1", "-2", "0"]], ["1", "1"]),
                               ([["2.01", "2", "0"]], ["1", "1"]), ([offer]*5, ["1", "1"])):
            with self.subTest(probes=probes, limits=limits), self.assertRaises(Refused):
                analyze(TWO, "1", GRID, probes=probes, resolution=limits)
        # Give the two-spectrum calculation exactly enough pivots for the original sweep only.
        def can_finish(n):
            try:
                analyze(TWO, "1", GRID, pivots=n)
                return True
            except Refused:
                return False
        before = next(n for n in range(1, 100) if can_finish(n))
        with self.assertRaises(Refused) as error:
            analyze(TWO, "1", GRID, probes=[offer], resolution=["0", "0"], pivots=before)
        self.assertEqual(error.exception.code, "FCHEM-RUNG-BUDGET")

    def cli(self, args, status, raw=TWO):
        child = subprocess.run([sys.executable, "-IB", "-Werror", str(PROGRAM), *args],
                               input=raw, cwd=HERE.parents[3], check=False, capture_output=True, timeout=45)
        self.assertEqual(child.returncode, status, child.stderr)
        self.assertEqual(child.stderr, b"")
        return child.stdout

    def test_followup_widths_in_both_cli_formats(self):
        def run(*extra, storage="50000", loss="50000", status=0):
            return self.cli(["-", "--omega", "1", "--tau", *GRID, "--resolution", storage, loss,
                             "--probe", "0.8", "20000", "20000", "--probe", "1.25", "20000", "20000",
                             *extra], status).decode()

        text = run()
        self.assertIn("0.8, 1.25 rad/s", text)
        self.assertIn("41,782.18", text)
        self.assertIn("49,152.38", text)
        self.assertIn("Fewest new readings · 2", text)
        self.check_trials(json.loads(run("--json")))
        limited = run(storage="40000")
        self.assertIn("differ too much in storage", limited)
        self.assertNotIn("differ too much in loss", limited)
        self.assertIn("No new measurement is needed", run(storage="600000", loss="600000"))
        refused = json.loads(run("--json", "--probe", "5", "0", "0", status=2))
        self.assertEqual(refused["code"], "FCHEM-PROT-OUT-OF-BAND")
        self.assertNotIn("resolution", refused)

    def test_terminal_json_and_refusals_from_outside_checkout(self):
        run = self.cli
        args = ["-", "--omega", "1", "--tau", *GRID, "--target", *TARGET]
        msg = run(args, 0).decode()
        self.assertIn("5,287,433.35 to 5,712,566.65 Pa", msg)
        self.assertIn("both · some", msg)
        rec = json.loads(run([*args, "--json"], 0))
        self.assertEqual(rec, analyze(TWO, "1", GRID, target=TARGET))
        self.assertEqual(rec["input_sha256"], hashlib.sha256(TWO).hexdigest())
        self.assertEqual(json.loads(run([str(TABLE), *args[1:], "--json"], 0))["target"]["satisfying_spectra"], "all")
        for argv in ([*args, "--omega", "0.6"], [*args, "--target", "0", "0"],
                     [*args, "--temperature", "300"], [*args, "--temperature", "25"],
                     ["-", "--omega", "5", "--tau", "1"],
                     [str(HERE / "missing.csv"), *args[1:]], ["--om", "1"]):
            problem = json.loads(run([*argv, "--json"], 2))
            self.assertEqual(problem["claim_class"], "Refused")
            self.assertTrue(problem["code"].startswith("FCHEM-"))
            self.assertNotIn("target", problem)
        c_problem = json.loads(run([*args, "--temperature", "25", "--json"], 2))
        self.assertEqual(c_problem["code"], "FCHEM-IO-ANALYTICAL-CONVENTION")
        self.assertIn("100 K", c_problem["reason"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
