"""Multi-rate probe tack. Check real Q21 controls plus a different exact vertex calculation."""
from fractions import Fraction as F
from itertools import combinations, product
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent/"actuation"
PROGRAM = HERE/"withdrawal.py"
model = runpy.run_path(str(PROGRAM))
project, predict = model["project"], model["predict"]
RATES = (F(1, 4), F(1), F(4))
A = F(1, 2), F(1, 2), F(1)
B = F(1, 4), F(1), F(1)


def work(law, v):
    w, loss, scale = law
    return w+loss*v/(scale+v)


def measurements(law, speeds=RATES, error=0):
    return [(v, work(law, v)*(1-error), work(law, v)*(1+error)) for v in speeds]


def determinant(cols):
    (a, b, c), (d, e, f), (g, h, i) = cols
    return a*(e*i-h*f)-b*(d*i-g*f)+c*(d*h-e*g)


def vertices(rows):
    # For these controls the intervals are strictly rising and strictly
    # concave even at the corners. In (W, (W+L)/v0, 1/v0) this gives a
    # bounded polytope away from zero reciprocal rate. Intersect planes in
    # triples, independently of the production elimination at each target.
    planes = [(1, v, -v*y, y) for v, lo, hi in rows for y in (lo, hi)]
    planes.append((1, 0, 0, 0))
    for faces in combinations(planes, 3):
        *cols, rhs = zip(*faces, strict=True)
        d = determinant(cols)
        if not d:
            continue
        w, b, c = (F(determinant(cols[:i]+[rhs]+cols[i+1:]), d) for i in range(3))
        if c <= 0 or b < w*c or w < 0:
            continue
        law = w, b/c-w, 1/c
        if all(lo <= work(law, v) <= hi for v, lo, hi in rows):
            yield law


def decode(law):
    return tuple(F(law[k]) for k in ("W_uJ", "L_uJ", "v0_mm_s"))


class Inverse(unittest.TestCase):
    def verified(self, rows, speed):
        result = project(rows, speed)
        self.assertIsNotNone(result)
        lo, hi = map(F, result["range_uJ"])
        for i, law in enumerate(result["laws"]):
            w, loss, scale = decode(law)
            self.assertGreaterEqual(w, 0)
            self.assertGreaterEqual(loss, 0)
            self.assertGreater(scale, 0)
            for v, low, high in rows:
                self.assertTrue(low <= work((w, loss, scale), v) <= high)
            value = work((w, loss, scale), speed)
            self.assertTrue(lo <= value <= hi)
            self.assertEqual(value == (lo, hi)[i], result["attained"][i])
        return lo, hi

    def test_one_and_two_speeds_hide_the_release_decision(self):
        self.assertEqual(work(A, 1), work(B, 1))
        for law in (A, B):
            for speeds in [(F(1),), RATES[::2]]:
                rows = measurements(law, speeds)
                lo, hi = self.verified(rows, 0)
                self.assertLess(lo, F(29, 100))
                self.assertGreater(hi, F(30, 100))
                self.assertEqual(predict(rows, F(1, 2), model["REFERENCE"])["passive_well"], "unresolved")

    def test_exact_third_speed_and_independent_fourth(self):
        for law, verdict in ((A, "present"), (B, "absent")):
            rows = measurements(law)
            for speed in (F(0), F(1, 2), F(1), F(13)):
                expected = work(law, speed)
                self.assertEqual(self.verified(rows, speed), (expected, expected))
                self.assertEqual(decode(project(rows, speed)["laws"][0]), law)
            self.assertEqual(predict(rows, F(1, 2), model["REFERENCE"])["passive_well"], verdict)

    def test_joint_fit_matches_vertices_at_and_between_rates(self):
        for law, delta in product((A, B, (F(0), F(2, 3), F(5, 4))), (F(1, 200), F(1, 100))):
            rows = measurements(law, (*RATES, F(7, 2)), delta)
            controls = set(vertices(rows))
            self.assertGreater(len(controls), 2)
            for speed in map(F, ("0", "1/8", "1/4", "1/2", "1", "2", "4", "6")):
                values = [work(x, speed) for x in controls]
                self.assertEqual(self.verified(rows, speed), (min(values), max(values)))
                self.assertEqual(project(rows, speed)["attained"], [True, True])
                self.assertEqual(project(rows, speed), project(list(reversed(rows)), speed))

    def test_scale_limits_are_not_finite_laws(self):
        # One reading, E(1)=1. W=L=0 is impossible. As scale -> infinity
        # the supremum at 2 is 2, approached but never attained.
        rows = [(1, 1, 1)]
        self.assertEqual(self.verified(rows, 2), (1, 2))
        self.assertEqual(project(rows, 2)["attained"], [True, False])
        self.assertEqual(self.verified(rows, F(1, 2)), (F(1, 2), 1))
        self.assertEqual(project(rows, F(1, 2))["attained"], [False, True])
        self.assertIsNone(project([*rows, (2, 2, 2)], 0))
        self.assertIsNone(project([*rows, (2, 0, F(3, 4))], 0))
        self.assertIsNone(project([*rows, (1, 2, 3)], 1))

    def test_flat_zero_and_overlapping_records(self):
        for rate in (0, 1, 5):
            self.assertEqual(self.verified([(1, 1, 1), (2, 1, 1)], rate), (1, 1))
            self.assertEqual(self.verified([(1, 0, 0)], rate), (0, 0))
            self.assertEqual(self.verified([(1, 0, 1), (1, 1, 2), (2, 0, 1)], rate), (1, 1))
            self.verified([(1, 0, 3), (2, 1, 2), (3, 0, 1)], rate)
        self.assertIsNone(project([(1, 0, 10), (3, 0, 0), (9, 1, 2)], 5))


class Decision(unittest.TestCase):
    def test_opposed_laws_fit_the_same_plus_or_minus_two_percent_data(self):
        rows = measurements(B, error=F(1, 50))
        bounds = predict(rows, F(1, 2), model["REFERENCE"])
        self.assertEqual(bounds["passive_well"], "unresolved")
        w = bounds["zero_speed"]
        self.assertEqual(w["range_uJ"], ["441/2440", "1071/3560"])
        # Two achievable extremes, independently substitutable in all pulls.
        for law in (decode(x) for x in w["laws"]):
            for v, low, high in rows:
                self.assertTrue(low <= work(law, v) <= high)

    def test_one_percent_and_the_separate_interpolation(self):
        a, b = [predict(measurements(x, error=F(1, 100)), F(1, 2), model["REFERENCE"]) for x in (A, B)]
        self.assertEqual([a["passive_well"], b["passive_well"]], ["present", "absent"])
        self.assertLess(F(b["prediction"]["range_uJ"][1]), F(a["prediction"]["range_uJ"][0]))

    def test_blind_comparison_leaves_a_failed_prediction_visible(self):
        rows = measurements(A)
        original = predict(rows, F(1, 2))
        snapshot = json.dumps(original)
        check = model["checked"]
        self.assertTrue(check(rows, original, measurements(A, (F(1, 2),))[0])["compatible"])
        rejected = check(rows, original, measurements(B, (F(1, 2),))[0])
        self.assertFalse(rejected["compatible"])
        self.assertIsNone(rejected["joint_zero_speed"])
        self.assertEqual(json.dumps(original), snapshot)
        self.assertIsNone(original["passive_well"])
        with self.assertRaisesRegex(model["Refused"], "wrong withheld speed"):
            check(rows, original, rows[0])
        with self.assertRaisesRegex(model["Refused"], "already used"):
            predict(rows, F(1))
        with self.assertRaisesRegex(model["Refused"], "no common"):
            predict([(1, 4, 5), (2, 0, 2)], F(1, 2))

    def test_extra_speed_can_settle_the_static_question_without_proving_a_release(self):
        error = F(1, 50)
        rows = measurements(B, error=error)
        widths = {}
        for v, result in [(F(1, 2), "unresolved"), (F(1, 8), "absent"), (F(1, 16), "absent"), (F(8), "absent")]:
            first = predict(rows, v, model["REFERENCE"])
            observed = measurements(B, [v], error)[0]
            second = model["checked"](rows, first, observed, model["REFERENCE"])
            self.assertEqual(first["passive_well"], "unresolved")
            self.assertTrue(second["compatible"])
            self.assertEqual(second["joint_passive_well"], result)
            low, high = map(F, second["joint_zero_speed"]["range_uJ"])
            if v == F(1, 2):
                self.assertEqual([str(low), str(high)], first["zero_speed"]["range_uJ"])
            widths[v] = high-low
        self.assertLess(widths[F(1, 16)], widths[F(1, 8)])
        self.assertLess(widths[F(1, 8)], widths[F(8)])

    def test_the_same_area_cannot_widen_total_work_twice(self):
        # Triangular pull from the authored coating control a-dry.tack.
        # Force gain is 1..2 on a 1 mJ pull. A wider denominator changes
        # the density limits, never the integral of the recorded force.
        energy = model["energy"]
        fixed = [F("0.0001")]*2
        wider = [F("0.00008"), F("0.00012")]
        self.assertEqual(energy([10, 20], fixed), (1000, 2000))
        self.assertEqual(energy([F(25, 3), 25], wider), (1000, 2000))
        self.assertEqual(energy([F(25, 6), F(75, 2)], wider), (500, 3000))
        with self.assertRaisesRegex(model["Refused"], "area normalization"):
            energy([10, 10], wider)

    def test_exact_static_degeneracy_has_no_verdict(self):
        # gap=9, range=5 -> squared sum (3+2)^2. K=48000 gives Wcrit=1.
        fixture = tuple(map(F, (9, 5, 48000)))
        for w, expected in [(F(1), "unresolved"), (1-F(1, 10**40), "absent"), (1+F(1, 10**40), "present")]:
            self.assertEqual(predict([(1, w, w), (2, w, w)], 3, fixture)["passive_well"], expected)
        control = runpy.run_path(str(HERE/"contact.py"))
        gap, width, stiffness = model["REFERENCE"]
        self.assertEqual(float(gap/10**6), control["GAP"])
        self.assertEqual(width, 20)
        self.assertEqual(1/stiffness, 1/F(str(control["KP"]))+1/F(str(control["KL"])))

    def test_a_limit_can_touch_the_held_out_reading_without_a_joint_fit(self):
        rows = [(1, 1, 1)]
        frozen = predict(rows, 2)
        self.assertFalse(model["checked"](rows, frozen, (2, 2, 2))["compatible"])
        self.assertTrue(model["checked"](rows, frozen, (2, 2-F(1, 10**30), 2))["compatible"])


class Offline(unittest.TestCase):
    def invoke(self, *args, refused=False):
        process = subprocess.run([sys.executable, "-IB", "-Werror", PROGRAM, *args], capture_output=True,
                                 timeout=55)
        self.assertEqual(process.returncode, 2 if refused else 0, process.stderr)
        self.assertFalse(process.stdout if refused else process.stderr)
        obj = json.loads(process.stderr if refused else process.stdout)
        self.assertFalse(obj["admitted"])
        self.assertEqual(obj["grants"], [])
        if refused:
            self.assertTrue(obj["code"].startswith("FCHEM-"))
            self.assertTrue(obj["next"])
        return obj

    def test_q21_archived_integrals_and_prediction_stay_separate(self):
        report = self.invoke("--example", "B", "--error-ppm", "20000", "--predict-mm-s", "1/8", "--check-example")
        self.assertEqual(report["source"]["origin"], "synthetic-control")
        self.assertEqual(report["status"], "Estimated")
        self.assertEqual(report["product_verdict"], "Indeterminate")
        self.assertEqual(report["passive_well"], "unresolved")
        self.assertEqual(report["withheld"]["joint_passive_well"], "absent")
        self.assertEqual(report["withheld"]["joint_zero_speed"]["range_uJ"], ["6517/29800", "3689/13400"])
        self.assertEqual([x["corrected_uJ"] for x in report["fit"]], ["9/20", "3/4", "21/20"])
        base = self.invoke("--example", "A")
        self.assertEqual(base["zero_speed"]["range_uJ"], ["1/2", "1/2"])
        self.assertEqual(base["prediction"]["range_uJ"], ["2/3", "2/3"])
        self.assertIsNone(base["withheld"])

    def test_native_program_and_fit_options_are_unambiguous(self):
        for args in (["--example", "A", "--fchem", "unused"],
                     ["--example", "A", "--example", "B"],
                     ["--example", "A", "--predict-mm-s", "1/2", "--predict-mm-s", "2"],
                     ["--withheld", "a", "--withheld", "b"],
                     ["--fchem", "x", "--fchem", "y"]):
            refusal = self.invoke(*args, refused=True)
            self.assertTrue("mixed" in refusal["reason"] or "repeated" in refusal["reason"])
        out = self.invoke("--predict-mm-s", "2", "--extra-pJ", "0", "--fchem", HERE, "missing", refused=True)
        self.assertIn("--fchem", out["next"])

    def test_cli_rejects_bad_controls_before_opening_any_files(self):
        for args in (["--predict-mm-s", "1/2", "-"], ["--example", "B", "--error-ppm", "1000000"],
                     ["--example", "A", "--predict-mm-s", "1e400"], ["--example", "A", "--predict-mm-s", "0"],
                     ["--extra-pJ", "1", "--predict-mm-s", "1", "--fixture", "20", "20", "3", "-"],
                     ["--extra-pJ", "1", "--predict-mm-s", "1", "--withheld", "-", "-"]):
            self.invoke(*args, refused=True)


def native_checks(program):
    """Exercise both sides of the reader with a real staged fchem and the authored triangle."""
    class Native(unittest.TestCase):
        triangle = HERE.parents[3]/"annex/fchem-durability/examples/inputs/tack-panel/a-dry.tack"

        def invoke(self, input_bytes=None, *, challenge=False, refused=False):
            paths = [str(self.triangle), "--withheld", "-"] if challenge else [
                "-" if input_bytes is not None else str(self.triangle)]
            args = ["--fchem", program, "--predict-mm-s", "1/2", "--extra-pJ", "0", *paths]
            proc = subprocess.run([sys.executable, "-IB", "-Werror", PROGRAM, *args],
                                  input=input_bytes, capture_output=True, timeout=110)
            self.assertEqual(proc.returncode, 2 if refused else 0, proc.stderr)
            self.assertFalse(proc.stdout if refused else proc.stderr)
            report = json.loads(proc.stderr if refused else proc.stdout)
            self.assertFalse(report["admitted"] or report["grants"])
            if refused:
                self.assertTrue(report["code"].startswith("FCHEM-") and report["next"])
            else:
                self.assertEqual(report["product_verdict"], "Indeterminate")
            return report

        def test_native_area_cancellation_and_strict_lower_limit(self):
            wide = self.triangle.read_bytes().replace(b"0.0001,0.0001", b"0.00008,0.00012")
            plain, altered = self.invoke(), self.invoke(wide)
            for out in (plain, altered):
                self.assertEqual(out["fit"][0]["work_uJ"], ["1000", "2000"])
                self.assertEqual(out["prediction"]["range_uJ"], ["500", "2000"])
                self.assertEqual(out["prediction"]["attained"], [False, True])
                self.assertRegex(out["source"]["extractor_sha256"], "^[0-9a-f]{64}$")
            self.assertNotEqual(plain["fit"][0]["area_m2"], altered["fit"][0]["area_m2"])
            self.assertNotEqual(plain["fit"][0]["sampled_J_m2"], altered["fit"][0]["sampled_J_m2"])

        def test_blind_native_pull_uses_another_site(self):
            slow = self.triangle.read_bytes().replace(b"rate_m_s=1/1000", b"rate_m_s=1/2000")
            fresh = slow.replace(b"probe_site=right", b"probe_site=left")
            good = self.invoke(fresh, challenge=True)
            high = self.invoke(fresh.replace(b"sample=0.001,1", b"sample=0.001,3"), challenge=True)
            self.assertEqual(good["prediction"], high["prediction"])
            self.assertTrue(good["withheld"]["compatible"])
            self.assertFalse(high["withheld"]["compatible"])
            self.assertIsNone(high["withheld"]["joint_zero_speed"])
            for data, reason in (
                (slow, "site reused"),
                (fresh.replace(b"contact_time_s=2", b"contact_time_s=3"), "method"),
                (fresh.replace(b"rate_m_s=1/2000", b"rate_m_s=1/4000"), "wrong withheld speed"),
            ):
                with self.subTest(reason=reason):
                    out = self.invoke(data, challenge=True, refused=True)
                    self.assertIn(reason, out["reason"])

    return Native


if __name__ == "__main__":
    if "--fchem" in sys.argv:
        position = sys.argv.index("--fchem")
        if position + 1 == len(sys.argv):
            raise SystemExit("--fchem requires an executable path")
        sys.argv.pop(position)
        Native = native_checks(sys.argv.pop(position))
    unittest.main()
