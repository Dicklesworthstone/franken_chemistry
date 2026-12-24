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
                    self.assertTrue(dec(lo) <= relax(t, F(2, 11), modes) <= dec(hi))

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
