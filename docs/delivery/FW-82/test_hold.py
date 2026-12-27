"""Run with python3 -IB -Werror docs/delivery/FW-82/test_hold.py."""
import csv
import hashlib
import io
import json
import runpy
import subprocess
import sys
import unittest
from decimal import Decimal as D, localcontext
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROGRAM = HERE / "hold.py"
h = runpy.run_path(str(PROGRAM))
analyze, Refused = h["analyze"], h["Refused"]
TABLE = HERE / "x05-dma.csv"
X05 = TABLE.read_bytes()
GF = (HERE / "synthetic-dma.csv").read_bytes()
HOLD = ["10", "4000", "20000"]
GRID = ["1", "10000"]
FLOOR = "1250000"


def dec(r):
    r = F(r)
    return D(r.numerator) / D(r.denominator)


def dynamic(w, spring, modes):
    # Use 1/(omega*tau) as the independent variable.
    storage, loss = F(spring), F(0)
    for tau, weight in modes:
        r = 1 / (w * tau)
        a = weight / (1 + r*r)
        storage += a
        loss += a * r
    return storage, loss


def relax(t, spring, modes):
    return dec(spring) + sum(dec(v) * (-dec(t)/dec(tau)).exp() for tau, v in modes)


def readings(raw):
    rows = list(csv.reader(io.StringIO(raw.decode())))
    return [tuple(map(F, r[6:])) for r in rows[1:]]


def flat(modulus):
    return (X05.splitlines()[0] + b"\n" +
            "".join(f"F,dry,shear,300,0.01,0.01,{w},{modulus},{modulus},0,0\n" for w in [1, 2]).encode())


CYCLE = D("6.28318530717958647692528676655900576839433879875021164194988918461563281")
STRIP = (HERE / "instrument-shear.csv").read_bytes()


class CyclicHold(unittest.TestCase):
    def test_actual_seconds_control_the_verdict_guarantee_stress_and_support(self):
        result = analyze(STRIP, ["0.01", "0.1", "0.2", "1"], None, "3000000", peaks_hz=["1"], pair_bounds=True)
        self.assertEqual(result["band_Hz"], ["1/2", "2"])
        self.assertEqual(result["witness_peak_Hz"], ["1"])
        self.assertEqual(result["input_sha256"], hashlib.sha256(STRIP).hexdigest())
        self.assertEqual(result["guarantee"]["frequency_Hz"], "2")
        self.assertFalse(result["admitted"])
        self.assertEqual(result["product_verdict"], "Indeterminate")
        for key in ("tau_s", "rad_s", "rad/s"):
            self.assertNotIn(key, json.dumps(result))
        holds = result["holds"]
        self.assertEqual([r["decision"] for r in holds], ["all_meet"]*2 + ["all_below"]*2)
        self.assertEqual([r["reciprocal_outside_band"] for r in holds], [True, False, False, True])
        with localcontext() as ctx:
            ctx.prec = 70
            end = dec(result["guarantee"]["through_s"])
            self.assertTrue(end < D("0.375")/CYCLE < end + D("1e-48"))
            lo, hi = map(dec, result["witness_tau_bounds_s"][0])
            self.assertTrue(lo < 1/CYCLE < hi)
            for r in holds:
                self.assertEqual(r["bound_frequencies_Hz"], [["1/2", "2"]]*2)
                t = dec(r["seconds"])
                a, b = map(dec, r["reciprocal_frequency_bounds_Hz"])
                self.assertTrue(a <= 1/(CYCLE*t) <= b)
                expected = 1000000 + 4000000*(-CYCLE*t).exp()
                for key, scale in (("all_spectra_Pa", 1), ("step_stress_Pa", 1000)):
                    lo, hi = map(dec, r[key])
                    self.assertTrue(lo <= expected/scale <= hi)
                    self.assertLess(hi-lo, D("1e-24"))
        plain = analyze(STRIP, ["0.1"], None, "3000000", peaks_hz=["1"])
        self.assertEqual(plain["holds"][0]["decision"], "unresolved")
        self.assertEqual(holds[1]["single_reading_Pa"], plain["holds"][0]["all_spectra_Pa"])

    def test_sixty_four_modes_and_three_time_decades(self):
        with localcontext() as ctx:
            ctx.prec = 70
            for k in range(64):
                p, c, g = 2*(1+k%8), k//8, 5*(1+k%3)
                rows = [STRIP.splitlines()[0]]
                for f, value in [(p//2, c+g//5), (2*p, c+4*g//5)]:
                    loss = 2*g//5
                    rows.append(f"A,A,shear,25,0.1,0.2,{f},{value},{value},{loss},{loss},20,5,1".encode())
                raw = b"\n".join(rows+[rows[1]]) + b"\n"
                report = analyze(raw, ["0.001", "0.01", "0.1", "1"], None, "2000000",
                                 peaks_hz=[str(p)], pair_bounds=True)
                for r in report["holds"]:
                    expected = 10**6*(c + g*(-CYCLE*p*dec(r["seconds"])).exp())
                    for bounds in (r["all_spectra_Pa"], r["single_reading_Pa"], r["min_upper_fit"]["relaxation_Pa"],
                                   r["max_lower_fit"]["relaxation_Pa"]):
                        low, high = map(dec, bounds)
                        self.assertTrue(low <= expected <= high)
                    self.assertEqual(r["decision"], "all_meet" if expected >= 2000000 else "all_below")

    def test_incompatible_grid_pure_spring_and_wrong_units(self):
        for raw, times, peaks in ((STRIP, ["1"], None), (STRIP, None, None), (STRIP, None, ["1", "1.0"]),
                                  (GF, None, ["1"]), (STRIP, ["1"], ["1"])):
            with self.assertRaises(Refused):
                analyze(raw, ["0.1"], times, "1", peaks_hz=peaks)
        wrong = analyze(STRIP, ["0.1"], None, "1", peaks_hz=["0.15915"])
        self.assertEqual(wrong["status"], "incompatible_on_grid")
        self.assertEqual(wrong["holds"], [])
        self.assertEqual(wrong["witness_peak_Hz"], ["3183/20000"])
        flat = STRIP.replace(b"1.8,1.8,1.6,1.6", b"3,3,0,0").replace(b"4.2,4.2,1.6,1.6", b"3,3,0,0")
        extremes = analyze(flat, ["0.000000000001", "9999999999999.999999999999"], None, "3000000",
                           peaks_hz=["0.000000000001", "9999999999999.999999999999"], pair_bounds=True)
        self.assertTrue(extremes["guarantee"]["all_positive_times"])
        self.assertTrue(all(r["decision"] == "all_meet" for r in extremes["holds"]))

    def test_terminal_and_stdin(self):
        def run(*options, code=0):
            cmd = [sys.executable, "-IB", "-Werror", PROGRAM, "-", "--seconds", "0.01", "0.1", "0.2",
                   "--floor", "3000000", "--pair-bounds", *options]
            proc = subprocess.run(cmd, input=STRIP, capture_output=True, timeout=60)
            self.assertEqual(proc.returncode, code, proc.stderr)
            return proc.stdout.decode()

        text = run("--peaks-hz", "1")
        for label in ("0.5 and 2 Hz", "1/(2πt)", "0.1 s · All meet", "0.2 s · All fall below"):
            self.assertIn(label, text)
        result = json.loads(run("--peaks-hz", "1", "--json"))
        self.assertEqual(result, analyze(STRIP, ["0.01", "0.1", "0.2"], None, "3000000",
                                         pair_bounds=True, peaks_hz=["1"]))
        self.assertEqual(json.loads(run("--tau", "1", "--json", code=2))["claim_class"], "Refused")


class StepHold(unittest.TestCase):
    def check_fit(self, raw, report):
        self.assertEqual(report["input_sha256"], hashlib.sha256(raw).hexdigest())
        self.assertEqual(report["status"], "feasible")
        self.assertFalse(report["admitted"])
        self.assertEqual(report["grants"], [])
        self.assertEqual(report["claim_class"], "Estimated")
        self.assertEqual(report["product_verdict"], "Indeterminate")
        self.assertIn("ThresholdUnset", report["product_threshold"])
        for item in report["holds"]:
            t, threshold = F(item["seconds"]), F(report["floor_Pa"])
            low, high = map(F, item["all_spectra_Pa"])
            self.assertEqual([F(s) for s in item["step_stress_Pa"]],
                             [x * F(report["strain_fraction"]) for x in (low, high)])
            for relation in ("min_upper_fit", "max_lower_fit"):
                fit = item[relation]
                spring = F(fit["equilibrium_Pa"])
                modes = list(zip(map(F, report["witness_tau_s"]), map(F, fit["weights_Pa"]), strict=True))
                self.assertGreaterEqual(spring, 0)
                self.assertTrue(all(tau > 0 and v >= 0 for tau, v in modes))
                for w, s0, s1, l0, l1 in readings(raw):
                    a, b = dynamic(w, spring, modes)
                    self.assertTrue(s0 <= a <= s1 and l0 <= b <= l1)
                with localcontext() as ctx:
                    ctx.prec = 85
                    actual = relax(t, spring, modes)
                    lo, hi = map(dec, fit["relaxation_Pa"])
                    self.assertTrue(lo <= actual <= hi)
                    self.assertTrue(dec(low) <= actual <= dec(high))
            gap = item["separating_half_error_below_Pa"]
            if item["decision"] == "opposite_fits":
                a = F(item["min_upper_fit"]["relaxation_Pa"][1])
                b = F(item["max_lower_fit"]["relaxation_Pa"][0])
                self.assertTrue(a < threshold <= b)
                self.assertEqual(a + F(gap), b - F(gap))
            else:
                self.assertIsNone(gap)

    def test_outer_short_hold_and_constructive_opposites_later(self):
        result = analyze(X05, HOLD, GRID, FLOOR, temperature="298.15")
        self.check_fit(X05, result)
        self.assertEqual(result["band_rad_s"], ["1/10", "100"])
        a, b, c = result["holds"]
        self.assertFalse(a["reciprocal_outside_band"])
        self.assertEqual(a["decision"], "all_meet")
        self.assertEqual(a["all_spectra_Pa"], ["1320766", "1519818"])
        self.assertEqual(a["lower_omega_rad_s"], "1/10")
        self.assertEqual(a["upper_omega_rad_s"], "1/10")
        self.assertIn("No extra", a["next_action"])
        for r in b, c:
            self.assertTrue(r["reciprocal_outside_band"])
            self.assertEqual(r["decision"], "opposite_fits")
            self.assertIn("two fits only", r["next_action"])
        end = F(result["guarantee"]["through_s"])
        self.assertEqual(end, F((1519786-1250000)*10, 199020))
        rows = readings(X05)
        self.assertEqual(h["envelope"](rows, end)[0], 1250000)
        self.assertLess(h["envelope"](rows, end + F(1, 10**15))[0], 1250000)

    def test_x05_outward_boxes_and_continuous_band_controls(self):
        # Analytical A is a 1.5 MPa spring plus 2 MPa at tau=1. B and C move part of
        # the spring to tau=10000. For x=w*10000>=1000 both absolute errors,
        # moved/(1+x²) and moved*x/(1+x²), decrease. A storage is increasing.
        rows = readings(X05)
        self.assertEqual([w for w, *_ in rows], [F(1, 10), 1, 100])
        for w, *limits in rows:
            s, l = dynamic(w, 1500000, [(1, 2000000)])
            exact = [s-s/100000, s+s/100000, l-1000, l+1000]
            self.assertEqual(limits, [(x//1 if i % 2 == 0 else -(-x//1)) for i, x in enumerate(exact)])
        report = analyze(X05, HOLD, GRID, FLOOR)
        expected = [(True, True, True), (True, True, False), (True, False, False)]
        for moved, decisions in zip((0, 500000, 900000), expected, strict=True):
            x = rows[0][0] * 10000
            self.assertEqual(x, 1000)
            self.assertLess(F(moved, 1+x*x), F(1500000, 100000))
            self.assertLess(moved*x/(1+x*x), 1000)
            modes = [(1, 2000000), (10000, moved)]
            for w, s0, s1, l0, l1 in rows:
                a, b = dynamic(w, 1500000-moved, modes)
                self.assertTrue(s0 <= a <= s1 and l0 <= b <= l1)
            for check, meets in zip(report["holds"], decisions, strict=True):
                with localcontext() as ctx:
                    ctx.prec = 85
                    value = relax(check["seconds"], 1500000-moved, modes)
                    start, end = map(dec, check["all_spectra_Pa"])
                    self.assertTrue(start <= value <= end)
                    self.assertEqual(value >= 1250000, meets)

    def test_restricting_the_grid_cannot_turn_agreement_into_invariance(self):
        one = analyze(X05, HOLD, ["1"], FLOOR)
        self.check_fit(X05, one)
        self.assertEqual([r["decision"] for r in one["holds"]], ["all_meet", "unresolved", "unresolved"])
        for r in one["holds"][1:]:
            for key in ("min_upper_fit", "max_lower_fit"):
                self.assertGreater(F(r[key]["relaxation_Pa"][0]), 1250000)
            self.assertIn("Agreement", r["next_action"])
        wrong = analyze(X05, HOLD, ["0.25"], FLOOR)
        self.assertEqual(wrong["status"], "incompatible_on_grid")
        self.assertEqual(wrong["holds"], [])
        self.assertIsNone(wrong["guarantee"])
        self.assertIn("No off-grid", wrong["next_action"])

    def test_springs_shear_equality_and_strict_limits(self):
        def check(raw, floor):
            x = analyze(raw, ["10"], ["1"], floor)
            self.check_fit(raw, x)
            return x["holds"][0]["decision"]
        self.assertEqual(check(X05, "1320766"), "all_meet")
        self.assertEqual(check(X05, "1320766.000000000001"), "unresolved")
        self.assertEqual(check(X05, "1519818"), "unresolved")
        self.assertEqual(check(X05, "1519818.000000000001"), "all_below")
        for value in ("0", "3", "21.25"):
            raw = flat(value)
            match = analyze(raw, ["0.1", "1234567890000"], GRID, value)
            self.check_fit(raw, match)
            self.assertEqual(match["mode"], "shear")
            self.assertTrue(match["guarantee"]["all_positive_times"])
            self.assertTrue(all(c["decision"] == "all_meet" for c in match["holds"]))
            self.assertEqual(check(raw, "22"), "all_below")
        self.assertIsNone(analyze(flat("0"), ["1"], ["1"], "1")["guarantee"])

    def test_decay_rounds_outward_across_scales_and_both_branches(self):
        cases = [F(0), F(1, 10**25), F(1, 3), F(127999, 1000), F(128), F(129), F(4000)]
        with localcontext() as ctx:
            ctx.prec = 92
            for z in cases + [F(i, 7) for i in range(900)]:
                a, b = h["decay"](z)
                self.assertTrue(0 <= a <= b <= 1)
                self.assertLess(b - a, F(1, 10**34))
                self.assertTrue(dec(a) <= (-dec(z)).exp() <= dec(b), z)

    def test_repeat_readings_constrain_one_frequency_without_counting_as_a_pair(self):
        header, a, b, c = X05.splitlines()
        repeated = b"\n".join((header, c, a.replace(b",0.1,", b",0.10,"), b, a)) + b"\n"
        def paired(data):
            return analyze(data, HOLD, GRID, FLOOR, pair_bounds=True)
        result = paired(repeated)
        self.check_fit(repeated, result)
        self.assertEqual(result["rows"], 4)
        self.assertEqual(result["holds"], paired(X05)["holds"])
        # Split storage and loss information across different repeats.
        above = a.replace(b"1519818", b"1519999").replace(b"197019", b"190000")
        below = a.replace(b"1519786", b"1510000").replace(b"199020", b"210000")
        split = b"\n".join((header, above, b, below, c)) + b"\n"
        tight = paired(split)
        self.check_fit(split, tight)
        previous = analyze(split, HOLD, GRID, FLOOR)
        for row, same, old in zip(tight["holds"], result["holds"], previous["holds"], strict=True):
            self.assertEqual(row["all_spectra_Pa"], same["all_spectra_Pa"])
            self.assertEqual(row["single_reading_Pa"], old["all_spectra_Pa"])
            for sources in row["bound_frequencies_rad_s"]:
                self.assertEqual(len(sources), len(set(sources)))
        conflict = paired(repeated.replace(b"1519786,1519818", b"1519819,1519900", 1))
        self.assertEqual(conflict["status"], "incompatible_on_grid")
        self.assertEqual(conflict["holds"], [])
        with self.assertRaises(Refused) as caught:
            paired(b"\n".join((header, a, a)) + b"\n")
        self.assertEqual(caught.exception.code, h["dma"]["INVALID"])

    def test_repeats_also_tighten_a_one_frequency_bound(self):
        # A spring of 4 Pa and a 2 Pa mode at 1 s fit all three rows.
        # At w=1, S >= 5 from one row and L <= 1 from another force
        # S - w*t*L >= 4 at t=1. Neither row does this on its own.
        rows = [tuple(map(F, r)) for r in ((1, 5, 6, 0, 4), (1, 0, 6, 0, 1), (2, 0, 20, 0, 20))]
        self.assertEqual(h["coupled"](rows, F(1)), (4, 6, ["1"], ["1"], (1, 6)))
        disjoint = [*rows, tuple(map(F, (1, 7, 9, 0, 1)))]
        with self.assertRaises(Refused) as caught:
            h["coupled"](disjoint, F(1))
        self.assertEqual(caught.exception.code, "FCHEM-PROT-EXTRACT-UNDEFINED")

    def test_two_readings_settle_the_floor_even_with_unlisted_times(self):
        def boxes(error):
            rows = [(0.5, 2800000, 3600000), (2, 8200000, 3600000)]
            return (X05.splitlines()[0]+b"\n" +
                    "".join(f"F,dry,tension,300,0.001,0.002,{w},{s-error},{s+error},{l-error},{l+error}\n"
                            for w, s, l in rows).encode())

        for uncertainty in (0, 50, 50000):
            raw = boxes(uncertainty)
            plain = analyze(raw, ["1"], ["1"], "4400000")["holds"][0]
            self.assertEqual(plain["decision"], "unresolved")
            result = analyze(raw, ["1"], ["1"], "4400000", pair_bounds=True)
            self.check_fit(raw, result)
            step = result["holds"][0]
            self.assertEqual(step["single_reading_Pa"], plain["all_spectra_Pa"])
            self.assertEqual(step["decision"], "all_below" if uncertainty < 50000 else "unresolved")
            self.assertEqual(step["bound_frequencies_rad_s"], [["1/2", "2"]]*2)
            lo, hi = map(F, step["all_spectra_Pa"])
            with localcontext() as ctx:
                ctx.prec = 85
                self.assertTrue(lo <= 1000000 + 9000000 * F(D(-1).exp()) <= hi)
            if uncertainty == 0:
                self.assertLess(hi-lo, F(1, 10**25))
            if uncertainty == 50:
                self.assertLess(hi-lo, 800)
            header, a, b = raw.splitlines(keepends=True)
            reverse = analyze(header+b+a, ["1"], ["1"], "4400000", pair_bounds=True)
            self.assertEqual(reverse["holds"], result["holds"])
        empty = analyze(boxes(0), ["1"], ["10"], "4400000", pair_bounds=True)
        self.assertEqual(empty["status"], "incompatible_on_grid")
        self.assertEqual(empty["holds"], [])

    def test_coupled_bounds_cover_a_continuous_rate_distribution(self):
        # Unit mass uniform in rate on [0, 1]. Integrate storage, loss
        # and relaxation separately. atan(1/w) uses a convergent series.
        with localcontext() as ctx:
            ctx.prec = 85
            rows = []
            for w in (2, 3, 5, 7):
                u = D(1)/w
                storage = w*sum((-1)**k * u**(2*k+1)/(2*k+1) for k in range(150))
                loss = w*(1+u*u).ln()/2
                eps = F(1, 10**70)
                rows.append((F(w), F(storage)-eps, F(storage)+eps, F(loss)-eps, F(loss)+eps))
            for t in map(F, ["0.000001", "0.2", "1", "2", "128", "1000000"]):
                actual = F((1-(-dec(t)).exp())/dec(t))
                lo, hi, _, _, (original_lo, original_hi) = h["coupled"](rows, t)
                self.assertTrue(original_lo <= lo <= actual <= hi <= original_hi)
                for i, row in enumerate(rows):
                    for other in rows[:i]:
                        left, right = h["paired_limits"](other, row, t, {})
                        self.assertTrue(left <= actual <= right)

    def test_exact_ties_and_opposite_fits_survive_coupling(self):
        for floor, decision in [("2", "all_meet"), ("2.000000000001", "all_below")]:
            step = analyze(flat("2"), ["1"], ["1"], floor, pair_bounds=True)["holds"][0]
            self.assertEqual(step["decision"], decision)
            self.assertEqual(step["all_spectra_Pa"], ["2", "2"])
            self.assertEqual(step["bound_frequencies_rad_s"], [["1"], ["1"]])
        explicit = analyze(X05, HOLD, GRID, FLOOR, pair_bounds=True)
        self.check_fit(X05, explicit)
        self.assertEqual([q["decision"] for q in explicit["holds"]], ["all_meet", "opposite_fits", "opposite_fits"])
        hidden = analyze(X05, HOLD, ["1"], FLOOR, pair_bounds=True)
        self.assertEqual([q["decision"] for q in hidden["holds"]], ["all_meet", "unresolved", "unresolved"])
        with self.assertRaises(Refused) as caught:
            analyze(X05, HOLD, GRID, FLOOR, pair_bounds=True, pivots=0)
        self.assertEqual(caught.exception.code, "FCHEM-RUNG-BUDGET")

    def test_arbitrary_modes_off_the_search_grid_and_frequency_band(self):
        with localcontext() as ctx:
            ctx.prec = 85
            values = [F(1, 10**12), F(1, 7), F(1, 2), F(1), F(7, 4), F(3), F(10**12)]
            for tau in values:
                modes = [(tau, F(45, 7)), (3*tau, F(2, 3))]
                rows = []
                for w in values:
                    a, b = dynamic(w, F(2, 11), modes)
                    rows.append((w, a, a, b, b))
                for t in values:
                    lo, hi, *_ = h["envelope"](rows, t)
                    actual = relax(t, F(2, 11), modes)
                    self.assertTrue(dec(lo) <= actual <= dec(hi))
                    low, high, *_ = h["coupled"](rows, t)
                    self.assertTrue(lo <= low <= high <= hi)
                    self.assertTrue(dec(low) <= actual <= dec(high))

    def test_nearby_frequencies_uncertain_modes_and_changing_time_units(self):
        modes = [(F(1, 100), F(7)), (F(2), F(900)), (F(10**8), F(301, 2))]
        spring = F(5, 11)
        freqs = [F(1, 10**12), F(1), F("1.000000000001"), F(17), F(10**12)]
        rows = []
        for w in freqs:
            s, loss = dynamic(w, spring, modes)
            rows.append((w, s-F(1, 7), s, F(0), loss+F(1, 3)))
        # A large asymmetric box can make the midpoint moment negative.
        # Either way there is a compatible spectrum. Its response must fit.
        for t in [F(1, 10**9), F(1), F(10**10)]:
            with localcontext() as ctx:
                ctx.prec = 85
                actual = F(relax(t, spring, modes))
            for i, second in enumerate(rows):
                for first in rows[:i]:
                    lo, hi = h["paired_limits"](first, second, t, {})
                    self.assertTrue(lo <= actual <= hi)
                    early = (first[0]*1000, *first[1:])
                    late = (second[0]*1000, *second[1:])
                    self.assertEqual(h["paired_limits"](early, late, t/1000, {}), (lo, hi))

    def test_context_bounds_and_pivot_exhaustion_do_not_leak_a_partial_answer(self):
        for raw, code in [(X05.replace(b"tension", b"shear", 1), "FCHEM-ID-POOLED-METHOD"),
                          (X05.replace(b"298.15", b"310", 1), "FCHEM-PROT-TTS-INVALID"),
                          (X05.replace(b"0.001", b"0.01", 1), "FCHEM-PROT-STRAIN-DOMAIN"),
                          (X05.replace(b"1519786", b"", 1), "FCHEM-CLM-UNSTATED-UNCERTAINTY")]:
            with self.assertRaises(Refused) as caught:
                analyze(raw, HOLD, GRID, FLOOR)
            self.assertEqual(caught.exception.code, code)
        for opts, code in [({"temperature": "298"}, "FCHEM-PROT-OUT-OF-BOX"),
                           ({"pivots": 0}, "FCHEM-RUNG-BUDGET")]:
            with self.assertRaises(Refused) as caught:
                analyze(X05, HOLD, GRID, FLOOR, **opts)
            self.assertEqual(caught.exception.code, code)
        for bad in ([], ["-1"], ["1", "1.0"], ["NaN"], ["0"], ["1e2"], list(map(str, range(1, 10)))):
            with self.assertRaises(Refused):
                analyze(X05, HOLD, bad, FLOOR)
            with self.assertRaises(Refused):
                analyze(X05, bad, GRID, FLOOR)
        with self.assertRaises(Refused):
            analyze(X05, HOLD, GRID, "-1")

    def test_file_stdin_and_json_preserve_the_actual_input_including_line_endings(self):
        def run(*args, data=b"", status=0):
            r = subprocess.run([sys.executable, "-IB", "-Werror", str(PROGRAM), *args],
                               input=data, cwd=HERE.parent, capture_output=True, timeout=30, check=False)
            self.assertEqual(r.returncode, status, str(r.stderr))
            self.assertEqual(r.stderr, b"")
            return r.stdout

        args = ["--seconds", *HOLD, "--tau", *GRID, "--floor", FLOOR]
        baseline = run(str(TABLE), *args, "--json")
        self.assertEqual(baseline, run("-", *args, "--json", data=X05))
        self.check_fit(X05, json.loads(baseline))
        paired = run("-", *args, "--pair-bounds", "--json", data=X05)
        self.assertEqual(json.loads(paired), analyze(X05, HOLD, GRID, FLOOR, pair_bounds=True))
        repeat = X05 + X05.splitlines(keepends=True)[1]
        repeated = json.loads(run("-", *args, "--pair-bounds", "--json", data=repeat))
        self.assertEqual(repeated["holds"], json.loads(paired)["holds"])
        self.assertEqual(repeated["input_sha256"], hashlib.sha256(repeat).hexdigest())
        detail = run(str(TABLE), *args, "--pair-bounds")
        self.assertIn(b"Lower bound from 0.1 and 1 rad/s", detail)
        self.assertIn(b"Before combining frequencies", detail)
        self.assertIn(b"--pair-bounds", run("--help"))
        crlf = X05.replace(b"\n", b"\r\n")
        changed = json.loads(run("-", *args, "--json", data=crlf))
        self.check_fit(crlf, changed)
        self.assertNotEqual(changed["input_sha256"], json.loads(baseline)["input_sha256"])
        self.assertEqual(changed["holds"], json.loads(baseline)["holds"])
        view = run(str(TABLE), *args).decode()
        for label in ["298.15 K", "Estimated", "1,320,766.00", "13.55 s", "strain 0.001",
                      "Opposite answers", "Extrapolation", "Half-error", "no tack"]:
            self.assertIn(label, view)
        for extra, data in [([], X05 + b"\xff"), ([], b"1"*65537), (["--seconds", "2"], X05),
                            (["--temperature", "300"], X05), (["--floor", "1"], X05)]:
            refusal = json.loads(run("-", *args, *extra, "--json", data=data, status=2))
            self.assertEqual(refusal["claim_class"], "Refused")
            self.assertRegex(refusal["code"], "^FCHEM-")
            self.assertTrue(refusal["next_actions"])
            self.assertNotIn("holds", refusal)
        # Celsius-sized temperatures (< 100 K) are refused in CSV rows and --temperature; 100 K is allowed.
        self.assertEqual(analyze(X05.replace(b"298.15", b"100"), HOLD, GRID, FLOOR, temperature="100")["temperature_K"], "100")
        for extra, data in (([], X05.replace(b"298.15", b"25")), ([], X05.replace(b"298.15", b"99.999999999999")),
                            (["--temperature", "25"], X05), (["--temperature", "99.999999999999"], X05)):
            refusal = json.loads(run("-", *args, *extra, "--json", data=data, status=2))
            self.assertEqual(refusal["claim_class"], "Refused")
            self.assertEqual(refusal["code"], "FCHEM-IO-ANALYTICAL-CONVENTION")
            self.assertIn("100 K", refusal["reason"])
            self.assertNotIn("holds", refusal)

    def test_same_gf01_sweep_and_ordered_query(self):
        order = ["2", "0.5", "0.2", "1", "10"]
        result = analyze(GF, order, ["10", "0.1", "1"], "2500000")
        self.check_fit(GF, result)
        self.assertEqual(result["witness_tau_s"], ["1/10", "1", "10"])
        self.assertEqual([r["seconds"] for r in result["holds"]], ["2", "1/2", "1/5", "1", "10"])
        self.assertEqual([r["reciprocal_outside_band"] for r in result["holds"]], [False, False, True, False, True])


if __name__ == "__main__":
    unittest.main()
