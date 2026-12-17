"""Synthetic and issued-command checks only. No specimen observations."""

import json
import subprocess
import sys
import unittest
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_cocrystal as rc
from thermal_estimates import DomainError


def dry_seed(name):
    return {"formula": name, "menthol": "L-menthol", "dry_pxrd_confirmed": True}


def sample(grams, control="sham"):
    return {"menthol": "L-menthol", "control": control, "feed_g": [[g, "0", "1", "1"] for g in grams]}


def panel(**arms):
    return {"origin": "synthetic", "support": "simultaneous_box", "arms": arms}


def run(*args, raw=b""):
    return subprocess.run([sys.executable, "-IB", "-Werror", rc.__file__, *args], input=raw,
                          capture_output=True, check=False, timeout=15)


class Challenge(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = rc.challenge()
        cls.doses = cls.result["doses"]

    def test_issued_and_designed_arms(self):
        original = self.doses["original"]
        self.assertEqual([1000 * Fraction(g) for g in original["total_g"]], [51412, 35642, 12946])
        self.assertEqual(self.result["issued_split"]["carrier_g"],
                         {"menthol_bed": "397/250", "thymol_bed": "5679/500", "isolated": "0"})
        self.assertAlmostEqual(float(Fraction(original["coordinates"]["r"])), 0.580999, places=7)
        self.assertNotEqual(Fraction(original["coordinates"]["z"]), Fraction("0.12620818"))
        center = list(map(Fraction, self.doses["0.60"]["total_g"]))
        self.assertEqual(sum(center), 100)
        self.assertEqual([round(float(g), 4) for g in center], [53.0589, 34.0036, 12.9376])
        for arm in ("0.25", "0.58", "0.60", "0.62"):
            row = self.doses[arm]
            m, t, c = [Fraction(g) / w for g, w in zip(row["total_g"], [156269, 150221, 158285], strict=True)]
            self.assertEqual(m / (m + t), Fraction(arm))
            self.assertEqual(c / (m + t + c), Fraction("0.12620818"))
        for name, arm in [("3:2", "0.60"), ("1:3", "0.25")]:
            self.assertEqual(max(self.doses, key=lambda k: Fraction(self.doses[k]["ideal_activity_products"][name])), arm)

    def test_both_seed_types_preserve_all_totals(self):
        for row in self.doses.values():
            for name, grams in row["seeded_feed_g"].items():
                self.assertEqual(sum(map(Fraction, grams)) + Fraction("0.01"), 100)
                result = rc.weighed(sample([*grams, "0.01"], dry_seed(name)), tuple(map(Fraction, row["total_g"])))
                self.assertNotIn("mismatch", result)
                for k, value in row["coordinates"].items():
                    self.assertEqual(result["bounds"][k], [value, value])

    def test_weighed_is_distinct_from_target(self):
        weighed = rc.weighed(sample(["53.0589", "34.0036", "12.9376"]))
        self.assertEqual(weighed["gross_g"], ["1000001/10000"] * 2)
        self.assertTrue(weighed["mismatch"]["fix"])
        self.assertNotEqual(weighed["bounds"]["r"], ["3/5"] * 2)
        self.assertNotEqual(weighed["bounds"]["z"], [str(rc.Z)] * 2)

    def test_assay_and_shared_seed_error(self):
        row = sample(["51", "35", "13", "1"], dry_seed("3:2"))
        row["feed_g"][-1] = ["1", "0.1", "0.9", "1"]
        out = rc.weighed(row)
        self.assertEqual(out["corners"], 16)
        self.assertEqual(out["bounds"]["active_g"], ["9981/100", "1001/10"])
        # One extent contributes to both M and T. Increasing it moves r toward 3/5.
        m, t = Fraction(51000, 156269), Fraction(35000, 150221)
        extents = (Fraction(810, 769249), Fraction(1100, 769249))
        self.assertEqual(out["bounds"]["r"], [str((m + 3*x) / (m + t + 5*x)) for x in extents])
        row["feed_g"][0][0] = "52"
        self.assertIn("mismatch", rc.weighed(row))

    def test_low_arm_and_sentinel(self):
        self.assertEqual(self.result["extra_058"], "coalesce_with_original")
        inputs = panel(**{k: sample(self.doses[k]["total_g"]) for k in ("0.58", "original")})
        self.assertEqual(rc.challenge(inputs)["extra_058"], "separate_r_only")
        inputs["arms"]["original"]["feed_g"][0][2] = "0.99"
        result = rc.challenge(inputs)
        self.assertEqual(result["extra_058"], "coalesce_with_original")
        self.assertEqual(result["low_arm"], "original")
        self.assertEqual(result["sentinel"], "0.25")

    def test_first_overlap(self):
        inputs = panel(**{k: sample(self.doses[k]["total_g"], "unseeded") for k in ("0.58", "original")})
        mh, th, _ = map(Fraction, self.doses["original"]["total_g"])
        ml, tl, _ = map(Fraction, self.doses["0.58"]["total_g"])
        first = (mh * tl - ml * th) / (mh + th + ml + tl)
        self.assertAlmostEqual(float(first), 0.04318969, places=8)
        for radius in ("0.043", str(first), "0.044"):
            for arm in inputs["arms"].values():
                for row in arm["feed_g"][:2]:
                    row[1] = radius
            out = rc.challenge(inputs)
            self.assertEqual(out["extra_058"], "separate_r_only" if radius == "0.043" else "coalesce_with_original")
            if radius == str(first):
                a, b = (out["weighings"][k]["bounds"]["r"] for k in ("0.58", "original"))
                self.assertEqual(a[1], b[0])

    def test_mislabeled_or_wrong_carrier_arm(self):
        m, t, c = map(Fraction, self.doses["0.58"]["total_g"])
        for wrong, key in [(self.doses["0.25"]["total_g"], "r"),
                           (rc.strings([m / 2, t / 2, 50 + c / 2]), "z")]:
            inputs = panel(**{"original": sample(self.doses["original"]["total_g"]), "0.58": sample(wrong)})
            result = rc.challenge(inputs)
            self.assertEqual(result["extra_058"], "off_target")
            row = result["weighings"]["0.58"]
            self.assertEqual(row["mismatch"]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertNotEqual(row["bounds"][key][0], self.doses["0.58"]["coordinates"][key])

    def test_joint_target_requires_one_realization(self):
        original = self.doses["original"]["total_g"]
        exact = sample(original)
        # 100 g gross and 100 g active are individually attainable, never together.
        exact["feed_g"][0] = [original[0], "0.01", "0.9999", "0.9999"]
        # Even with purity possible, assay loss can hide a mandatory overweight dose.
        excess = sample(original)
        excess["feed_g"][0] = ["51.413", "0", "0.9999", "1"]
        excess["feed_g"][1][1] = "0.005"
        for row in (exact, excess):
            result = rc.challenge(panel(original=row))["weighings"]["original"]
            for field in (result["gross_g"], result["bounds"]["active_g"]):
                lo, hi = map(Fraction, field)
                self.assertTrue(lo <= 100 <= hi)
            self.assertIn("joint gross and active", result["mismatch"]["cause"])

    def test_one_seed_must_satisfy_both_deficits(self):
        target = tuple(map(Fraction, self.doses["original"]["total_g"]))
        control = {"formula": "3:2", "menthol": "L-menthol", "dry_pxrd_confirmed": True}
        dm, dt = rc.seed_parts("3:2", Fraction("0.01"))
        m, t, c = target
        support = [(m - dm, m - dm), (t - 2 * dt, t - 2 * dt), (c, c),
                   (Fraction("0.01"), Fraction("0.02"))]
        self.assertFalse(rc.supports_target(target, support, control))
        support[1] = (t - 2 * dt, t - dt)
        self.assertTrue(rc.supports_target(target, support, control))

    def test_documented_weighing_panel(self):
        doc = Path(__file__).with_name("ROUTE_COCRYSTAL.md").read_text(encoding="utf-8")
        example = doc.split("```json\n", 1)[1].split("\n```", 1)[0]
        result = run("--weighed", raw=example.encode())
        self.assertEqual(result.returncode, 0, result.stderr)
        record = json.loads(result.stdout)["weighings"]["original"]
        self.assertNotIn("mismatch", record)
        self.assertEqual(record["corners"], 16)

    def test_reports_do_not_rewrite_chemistry_or_weighings(self):
        inputs = panel(original=sample(self.doses["original"]["total_g"]))
        out = rc.challenge(inputs)
        inputs["arms"]["original"]["feed_g"][0][0] = "5000"
        self.assertEqual(out["weighings"]["original"]["input"]["feed_g"][0][0],
                         self.doses["original"]["total_g"][0])
        out["synthetic_witness"]["solids"]["3:2"]["MT"][0] = 99
        self.assertEqual(out["candidates_MT"]["3:2"], [3, 2])
        out["candidates_MT"]["1:3"][1] = 99
        self.assertEqual(rc.challenge(), self.result)

    def test_mixed_crystal_and_units(self):
        witness = rc.witness()
        tests = witness["tests"]
        for name in ("M", "T"):
            self.assertEqual(tests[name]["margin_J_mol_formula"], ["8", "12"])
            self.assertEqual(tests[name]["sign"], "opposes_precipitation")
        self.assertEqual(tests["3:2"]["margin_J_mol_formula"], ["-16", "-4"])
        self.assertEqual(tests["3:2"]["sign"], "favors_precipitation")
        self.assertEqual(tests["1:3"]["sign"], "unresolved")
        self.assertIn("refusal", tests["1:3"])
        solid = dict(witness["solids"]["3:2"], unit="J/mol_constituent", g=["-82.2", "-81.8"])
        converted = rc.margin("3:2", witness["liquid"], solid)
        self.assertEqual(converted["multiplier"], 5)
        self.assertEqual(converted["margin_J_mol_formula"], ["-16", "-4"])

    def test_missing_or_incompatible_cards(self):
        witness = rc.witness()
        solid = witness["solids"]["3:2"]
        for patch in ({"unit": "J/mol"}, {"MT": [2, 3]}, {"menthol": "D-menthol"}, {"reference": "solid"},
                      {"pressure_kPa": 100}, {"temperature_K": 285.15}, {"g": None}, {"g": ["1", "0"]}, None):
            with self.subTest(patch=patch), self.assertRaises(DomainError):
                rc.margin("3:2", witness["liquid"], dict(solid, **patch) if patch else None)

    def test_invalid_weighings(self):
        control = dry_seed("3:2")
        row = sample(["51", "35", "13", "1"], control)
        for bad in (dict(row, menthol="racemate"), dict(row, control="sham"),
                    dict(row, control=dict(control, dry_pxrd_confirmed=False)),
                    dict(row, control=dict(control, menthol="D-menthol"))):
            with self.assertRaises(DomainError):
                rc.weighed(bad)
        for invalid in (["1", "-1", "1", "1"], ["1", "0", "0", "1"], [True, "0", "1", "1"]):
            with self.assertRaises(DomainError):
                rc.weighed(dict(row, feed_g=[*row["feed_g"][:3], invalid]))

    def test_cli(self):
        output = run()
        self.assertEqual(output.returncode, 0, output.stderr)
        result = json.loads(output.stdout)
        self.assertEqual(result, self.result)
        self.assertEqual(result["phase"]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertEqual(result["request"]["histories"], ["warm_to_cold", "cold_to_warm"])
        self.assertEqual(result["request"]["masked_controls"], ["unseeded", "sham", "3:2", "1:3"])
        inputs = panel(original=sample(["51.412", "35.642", "12.946"]))
        measured = run("--weighed", raw=json.dumps(inputs).encode())
        self.assertEqual(measured.returncode, 0, measured.stderr)
        self.assertEqual(json.loads(measured.stdout), rc.challenge(inputs))
        for raw in (b"null", b'{"arms":{},"arms":{}}', b"x"*32769, b"[]"):
            bad = run("--weighed", raw=raw)
            self.assertEqual(bad.returncode, 2, bad.stderr)
            error = json.loads(bad.stdout)
            self.assertEqual(error["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(error["fix"])
            for record in [error, result]:
                self.assertEqual((record["colour"], record["admitted"], record["grants"]), ("Estimated", False, []))


if __name__ == "__main__":
    unittest.main()
