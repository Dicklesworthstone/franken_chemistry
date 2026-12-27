"""Exercise paired front heat measurements independently of the segment projection."""
import json
import random
import subprocess
import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from itertools import combinations, product
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import probe_heat as p


def det(a, b, c):
    return sum(a[j] * (b[(j + 1) % 3] * c[(j + 2) % 3] - b[(j + 2) % 3] * c[(j + 1) % 3]) for j in range(3))


def vertices(seg, obs, cal):
    """Solve all triples of bounding planes for t, gain and common correction."""
    planes = [((1, 0, 0), seg.interval), ((0, 1, 0), cal.gain), ((0, 0, 1), cal.zero)]
    for a, b, u, (lo, hi) in zip(seg.start, seg.end, obs, cal.errors, strict=True):
        planes.append(((b - a, -u, -1), (lo - a, hi - a)))
    for triple in combinations(planes, 3):
        A, B, C = zip(*(x for x, _ in triple), strict=True)
        den = det(A, B, C)
        if den:
            for y in product(*(r for _, r in triple)):
                t, g, z = (F(s, den) for s in (det(y, B, C), det(A, y, C), det(A, B, y)))
                if all(lo <= u*t + v*g + w*z <= hi for (u, v, w), (lo, hi) in planes):
                    yield t


def line(a, b, interval=(0, 1)):
    return p.Segment(0, 0, 0, 1, tuple(map(F, interval)), tuple(map(F, a)), tuple(map(F, b)))


ONE = F(1), F(1)
ZERO = F(0), F(0)
PERFECT = p.Calibration(ONE, ZERO, (ZERO, ZERO))


class HeatPairs(unittest.TestCase):
    def test_exact_projection_including_degenerate_faces(self):
        rng = random.Random(990572)
        feasible = 0
        for _ in range(420):
            def pair():
                return tuple(F(rng.randint(-5, 8)) for _ in range(2))

            def uncertainty():
                return F(-rng.randrange(4)), F(rng.randrange(4))

            seg = line(pair(), pair(), sorted(F(rng.randrange(4), 3) for _ in range(2)))
            obs = pair()
            cal = p.Calibration((F(rng.randint(1, 4), 4), F(rng.randint(4, 8), 4)),
                                uncertainty(), (uncertainty(), uncertainty()))
            ref = list(vertices(seg, obs, cal))
            got = seg.match(obs, cal)
            if not ref:
                self.assertIsNone(got)
                continue
            feasible += 1
            lo, hi, g, z = got
            self.assertEqual((lo, hi), (min(ref), max(ref)))
            self.assertTrue(cal.gain[0] <= g <= cal.gain[1] and cal.zero[0] <= z <= cal.zero[1])
            for q, indicated, (a, b) in zip(seg.at(lo), obs, cal.errors, strict=True):
                self.assertTrue(a <= q - g * indicated - z <= b)
        self.assertTrue(10 < feasible < 410)

    def test_point_support_and_singular_calibration(self):
        a = line((1, 3), (3, 1))
        self.assertEqual(a.match((F(2), F(2)), PERFECT), (F(1, 2), F(1, 2), F(1), F(0)))
        self.assertIsNone(a.match((F(2), F(2) + F(1, 10**21)), PERFECT))
        c = p.Calibration((F(1), F(2)), (F(-2), F(2)), (ZERO, ZERO))
        self.assertEqual(c.ranges((F(0), F(-1)))[2], (1, 2))
        self.assertIsNone(line((2, 2), (2, 2)).match((F(0), F(-1)), c))

    def test_overlapping_margins_can_hide_an_impossible_pair(self):
        # Either of the two heats and even their difference have witnesses.
        # There is no single history with both observed heats.
        lines = [line(pair, pair) for pair in ((4, 1), (5, 2), (3, 1))]
        got = p.compare(None, lines, "positive", (F(4), F(2)), PERFECT)
        self.assertEqual(got["sign_check"], "agrees")
        self.assertTrue(all(got["compatible_separately"].values()))
        self.assertIsNone(got["witness"])
        self.assertEqual(got["joint_check"], "incompatible")
        # 5/2 lies strictly inside the contrast hull but in neither branch.
        gap = p.compare(None, lines, "positive", (F(4), F(3, 2)), PERFECT)
        self.assertFalse(gap["compatible_separately"]["difference"])


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.early = p.read(HERE / "probe-early.json")
        cls.heat = p.read(HERE / "probe-flux.json")
        cls.lock = p.freeze(cls.early)

    def test_public_example_and_witness_recomputed_from_source(self):
        self.assertEqual(self.lock["commitment"], self.heat["forecast_sha256"])
        scored = p.score(self.lock, self.heat)
        self.assertEqual(scored["measured_sign"], "positive")
        self.assertEqual(list(map(F, scored["measured_J_m2"]["difference"])),
                         [F("1.822378697"), F("2.026227303")])
        archive = p.replay.ARCHIVE.read_bytes().splitlines()[3:5]
        for method in ("declared", "free"):
            outcome = scored["comparison"][method]
            self.assertEqual((outcome["sign_check"], outcome["joint_check"]), ("agrees", "compatible"))
            w = outcome["witness"]
            self.assertIn([w["temperature_grid_cells"], w["heat_grid_cells"]],
                          outcome["matching_temperature_and_heat_cells"])
            run = json.loads(archive[0 if w["heat_grid_cells"] == 24 else 1], parse_float=F)
            a, b = (run["cases"][i] for i in w["cases"])
            t, gain, zero = map(F, (w["fraction"], w["gain"], w["common_correction_J_m2"]))
            self.assertTrue(F(".999") <= gain <= F("1.001") and -3 <= zero <= 3)
            self.assertTrue(0 <= t <= F(w["last_fraction_on_segment"]) <= 1)
            face = (1-t) * a["face_resistance_m2K_W"] + t * b["face_resistance_m2K_W"]
            self.assertTrue(F(".0329") <= face == F(w["layered_face_m2K_W"]) <= F(".0331"))
            for role, indicated in (("candidate", F("8288.384732")), ("uniform", F("8286.460429"))):
                self.assertEqual(F(scored["indicated_J_m2"][role]), indicated)
                def heat(c):
                    article = c if role == "candidate" else run["uniform"][c["uniform_index"]]
                    return article["contacts"][2]["front_J_m2"]
                q = (1-t) * heat(a) + t * heat(b)
                error = F(w["errors_J_m2"][role])
                self.assertTrue(abs(error) <= F(".05"))
                self.assertEqual(F(w["front_J_m2"][role]), q)
                self.assertEqual(q, gain * indicated + zero + error)
        self.assertEqual((scored["colour"], scored["admitted"], scored["grants"]), ("Estimated", False, []))
        self.assertFalse(scored["source_documents_verified"])

    def test_same_sign_is_insufficient_and_negative_flux_counts(self):
        changed = deepcopy(self.heat)
        rows = changed["interval_means_W_m2"]
        rows[0][2:] = ["1210.937621", "1464.282401"]
        failed = p.score(self.lock, changed)
        self.assertEqual(failed["measured_sign"], "positive")
        for row in failed["comparison"].values():
            self.assertEqual(row["sign_check"], "agrees")
            self.assertEqual(row["joint_check"], "incompatible")
            self.assertTrue(row["compatible_separately"]["difference"])
        rows[:] = [["0", "100", "-2", "-1"], ["100", "300", "4", "4"]]
        wrong = p.score(self.lock, changed)
        self.assertEqual(wrong["indicated_J_m2"], {"candidate": "600", "uniform": "700"})
        self.assertEqual(wrong["comparison"]["declared"]["sign_check"], "wrong")
        rows[0][2] = "-1"
        unresolved = p.score(self.lock, changed)
        self.assertEqual(unresolved["comparison"]["declared"]["sign_check"], "unresolved_measurement")

    def test_opposite_face_and_ambiguous_sign_do_not_use_the_measurement_as_a_tiebreak(self):
        for bounds in (None, ["0.0335", "0.0335"]):
            early = deepcopy(self.early)
            if bounds:
                early["readings"][p.replay.FACE] = bounds
            else:
                early["readings"].pop(p.replay.FACE)
            saved = p.freeze(early)
            self.assertEqual(saved["forecasts"]["declared"]["status"], "ambiguous")
            scored = p.score(saved, dict(self.heat, forecast_sha256=saved["commitment"]))
            self.assertEqual(scored["comparison"]["declared"]["sign_check"], "ambiguous_forecast")

    def test_no_fit_is_never_replaced_by_the_other_calibration(self):
        early = deepcopy(self.early)
        rows = early["readings"]["samples"]
        for i, row in enumerate(rows):
            row["candidate_K"] -= 0.007
            row["uniform_K"] += 0.007 if i == 2 else -0.007
        missing = p.freeze(early)
        self.assertIn("refusal", missing)
        self.assertEqual(missing["forecasts"]["declared"]["status"], "no_fit")
        self.assertNotEqual(missing["forecasts"]["free"]["status"], "no_fit")
        rows[0]["candidate_K"] = 340
        saved = p.freeze(early)
        out = p.score(saved, dict(self.heat, forecast_sha256=saved["commitment"]))
        self.assertIn("refusal", out)
        self.assertTrue(all(r["joint_check"] == "no_fit" for r in out["comparison"].values()))

    def test_early_input_and_commitment_must_be_unaltered(self):
        for replacement in (dict(early=self.heat), dict(commitment="a"*64), dict(forecasts={}),
                            dict(source_sha256={}), dict(admitted=True), dict(unknown=None)):
            with self.subTest(replacement=list(replacement)), self.assertRaises(ValueError):
                p.score(dict(self.lock, **replacement), self.heat)
        for bad in (dict(articles=dict.fromkeys(p.ROLES, "one")), dict(origin="computed"),
                    dict(calibration=dict(self.early["calibration"], gain=["0", "1"])),
                    dict(fixed_offset_K=True), dict(fixed_offset_K=0.011), dict(third=self.heat),
                    dict(readings=dict(self.early["readings"], contact_s=1))):
            with self.subTest(bad=list(bad)), self.assertRaises(ValueError):
                p.freeze(dict(self.early, **bad))
        late = deepcopy(self.early)
        late["readings"]["samples"][0]["use"] = 3
        with self.assertRaises(ValueError):
            p.freeze(late)

    def test_foreign_or_damaged_heat_records(self):
        row = ["0", "300", "9", "8"]
        for bad in (dict(forecast_sha256=""), dict(articles=dict(zip(p.ROLES, ["uniform-1", "loaded-39"]))),
                    dict(origin="instrument"), dict(pressure_Pa=1), dict(use=1), dict(rest_s=2),
                    dict(direction="out"), dict(extra=True), dict(source=""),
                    *(dict(interval_means_W_m2=r) for r in (
                        [], [row]*4097, [row, row], [["0", "299", "9", "8"]],
                        [["0", "1", "1", "3"], ["2", "300", "0", "2"]],
                        [["1", "300", "9", "8"]], [row[:-1]], [["0", "300", None, "8"]],
                        [["0", "300", True, "8"]], [["0", "300", "1e999", "8"]]))):
            with self.subTest(key=list(bad)), self.assertRaises(ValueError):
                p.integrate(self.early, dict(self.heat, **bad), self.lock["commitment"])

    def test_cli_forecast_score_and_deny(self):
        def run(args, data, status=0):
            cmd = [sys.executable, "-IB", "-Werror", p.__file__, *args]
            r = subprocess.run(cmd, input=data, capture_output=True, timeout=30)
            self.assertEqual(r.returncode, status, (r.stderr, r.stdout[:300]))
            self.assertEqual(r.stderr, b"")
            result = json.loads(r.stdout)
            if status:
                self.assertTrue(result["fix"])
                self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            return result

        saved = run(["forecast", "-"], p.canonical(self.early))
        self.assertEqual(saved, self.lock)
        args = ["score", "-", str(HERE / "probe-flux.json")]
        self.assertEqual(run(args, p.canonical(saved)), p.score(saved, self.heat))
        stale = run(["score", "-", "absent-release.json"], p.canonical(dict(saved, commitment=None)), 2)
        self.assertIn("forecast, inputs, code or archive changed", stale["cause"])
        for raw in (b'{"a": 2,"a": 1}', b'{"a":NaN}', b"["*1024, b" "*524289):
            run(["forecast", "-"], raw, 2)


if __name__ == "__main__":
    unittest.main()
