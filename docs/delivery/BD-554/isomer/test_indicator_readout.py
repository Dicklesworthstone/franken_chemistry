"""Synthetic checks of the scoring rules. None represent a measurement."""

import argparse
import json
import sys
import unittest
from copy import deepcopy
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import indicator_readout as readout


def sha(b):
    return sha256(b).hexdigest()


def panel():
    plan = {"protocol_sha256": sha(b"synthetic protocol"), "cycles": 2, "preparations": {}}
    runs = []
    for batch in range(2):
        batch_codes = {}
        for arm, temp in zip(readout.FILLS, [50, 41, 31, 36, 45, 31, 36, 45], strict=True):
            name = f"sim{batch}{len(batch_codes)}"
            batch_codes[arm] = name
            for k in (1, 2):
                evidence = {
                    kind: {"sha256": sha(b"test only"), "locator": f"{name}-{k}-{kind}"}
                    for kind in readout.SOURCES
                }
                runs.append(
                    {
                        "code": name,
                        "cycle": k,
                        "evidence": evidence,
                        "phase": "separate_crystals",
                        "at_35_C": "clear" if temp < 35 else "crystal",
                        "dsc_onset_C": [20, 22],
                        "dsc_end_C": [temp - 0.5, temp + 0.5],
                        "last_crystal_C": [temp - 0.5, temp + 0.5],
                    }
                )
        plan["preparations"][f"test{batch}"] = batch_codes
    return plan, runs


def wire(plan, runs):
    p = json.dumps(plan).encode()
    obs = json.dumps({"plan_sha256": sha(p), "rows": runs}).encode()
    return p, obs, sha(p), sha(obs)


def score(plan, runs):
    return readout.score(*wire(plan, runs))


def replace(row, temp):
    for m in readout.METHODS:
        row[m] = [temp, temp]
    row["at_35_C"] = "clear" if temp < 35 else "crystal"


class Panel(unittest.TestCase):
    def setUp(self):
        self.plan, self.rows = panel()

    def test_two_preparations_two_cycles_methods_and_routes(self):
        result = score(self.plan, self.rows)
        self.assertEqual((result["specimen_cycles"], result["method_readouts"]), (32, 64))
        self.assertEqual(len(result["blocks"]), 4)
        self.assertFalse(result["stop"] or result["admitted"] or result["grants"])
        self.assertEqual(result["primary"], "meets")
        self.assertEqual(result["mirror"], "meets")
        second = score(self.plan, self.rows[::-1])
        self.assertEqual(second["blocks"], result["blocks"])

    def test_mirror_cannot_rescue_equal(self):
        replace(self.rows[6], 34)
        result = score(self.plan, self.rows)
        self.assertTrue(result["stop"])
        self.assertEqual((result["primary"], result["mirror"]), ("misses", "meets"))
        self.assertEqual(result["blocks"][0]["routes"]["pooled"]["dsc_end_C"]["primary"], "meets")

    def test_separate_secondary_failure(self):
        replace(self.rows[8], 34)
        result = score(self.plan, self.rows)
        self.assertEqual((result["primary"], result["mirror"]), ("meets", "misses"))
        self.assertTrue(result["stop"])

    def test_phase_limit_and_thermometry_each_stop(self):
        for phase in ("two_liquids", "mixed_crystal", "unresolved"):
            self.rows[-1]["phase"] = phase
            result = score(self.plan, self.rows)
            self.assertTrue(result["stop"])
            self.assertIn("phase_" + phase, result["blocks"][-1]["issues"]["pooled_65"])

    def test_onset_cannot_substitute_for_completion(self):
        self.rows[4]["dsc_end_C"] = [36, 37]
        result = score(self.plan, self.rows)
        self.assertTrue(result["stop"])
        block = result["blocks"][0]
        self.assertEqual(block["routes"]["direct"]["dsc_end_C"]["primary"], "misses")
        self.assertEqual(block["routes"]["direct"]["last_crystal_C"]["primary"], "meets")
        self.assertEqual(
            block["issues"]["direct_35"], ["disjoint_completion_intervals", "inconsistent_state"]
        )

    def test_method_bias_with_same_state_is_visible(self):
        self.rows[0]["dsc_end_C"] = [51, 51.5]
        result = score(self.plan, self.rows)
        self.assertEqual(result["primary"], "meets")
        self.assertTrue(result["stop"])
        self.assertIn("disjoint_completion_intervals", result["blocks"][0]["issues"]["A"])

    def test_threshold_contact_and_uncertain_gaps(self):
        for key in readout.METHODS:
            self.rows[4][key] = [31, 35]
        result = score(self.plan, self.rows)
        self.assertEqual(result["primary"], "unresolved")
        self.assertTrue(result["stop"])
        for gap, status in (([35, 36], "unresolved"), ([37, 37], "meets"), ([35, 35], "misses")):
            self.assertEqual(readout.gap(gap, [33, 33], 3)["test"], status)

    def test_strict_decimal_limits_at_spacing(self):
        for offset, verdict in ((36.0, "meets"), (35.99999999, "misses")):
            replace(self.rows[4], 33)
            replace(self.rows[6], offset)
            result = score(self.plan, self.rows)
            self.assertEqual(result["primary"], verdict)

    def test_changes_of_order_across_preparations(self):
        replace(self.rows[-1], 39)
        result = score(self.plan, self.rows)
        self.assertEqual((result["primary"], result["mirror"]), ("meets", "meets"))
        self.assertTrue(result["stop"])
        self.assertEqual(set(result["order_reversals"]["B/65"]), {"B", "65"})

    def test_binding_and_duplicate_fields(self):
        p, o, dp, do = wire(self.plan, self.rows)
        for altered in ((p + b"\n", o, dp, do), (p, o + b"\n", dp, do)):
            with self.assertRaises(readout.DomainError):
                readout.score(*altered)
        for bad in (
            o.replace(dp.encode(), sha(b"other").encode()),
            o.replace(b'"cycle": 1', b'"cycle": 1, "cycle": 1', 1),
            o.replace(b"50.5", b"NaN"),
            o.replace(b"50.5", b"1e700000"),
        ):
            with self.assertRaises(readout.DomainError):
                readout.score(p, bad, dp, sha(bad))

    def test_missing_additional_duplicate_aliased(self):
        for changed in (self.rows[:-1], self.rows + [self.rows[-1]], self.rows[:-1] + [self.rows[0]]):
            with self.assertRaises(readout.DomainError):
                score(self.plan, changed)
        for field, value in (
            ("cycle", True),
            ("cycle", 1.0),
            ("code", "absent"),
            ("at_35_C", "melted"),
            ("dsc_end_C", [True, 45]),
            ("dsc_onset_C", [41, 40]),
            ("last_crystal_C", []),
            ("dsc_onset_C", [51, 52]),
            ("phase", "unlisted"),
        ):
            rows = deepcopy(self.rows)
            rows[0][field] = value
            with self.subTest(field=field, value=value), self.assertRaises(readout.DomainError):
                score(self.plan, rows)

    def test_incomplete_or_reused_sources(self):
        for field in readout.SOURCES:
            rows = deepcopy(self.rows)
            rows[1]["evidence"].pop(field)
            with self.assertRaises(readout.DomainError):
                score(self.plan, rows)
        self.rows[-1]["evidence"]["microscopy"] = self.rows[2]["evidence"]["microscopy"]
        with self.assertRaises(readout.DomainError):
            score(self.plan, self.rows)

    def test_empty_missing_or_colliding_plan(self):
        for k, v in (("cycles", 0), ("cycles", True), ("preparations", {})):
            with self.assertRaises(readout.DomainError):
                score({**self.plan, k: v}, self.rows)
        ids = self.plan["preparations"]["test0"]
        ids["A"] = ids["B"]
        with self.assertRaises(readout.DomainError):
            score(self.plan, self.rows)
        ids.pop("A")
        with self.assertRaises(readout.DomainError):
            score(self.plan, self.rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--example", type=Path, help="Write two synthetic example files into an existing directory."
    )
    args, other = parser.parse_known_args()
    if args.example:
        plan, obs, pin1, pin2 = wire(*panel())
        for name, value in (("synthetic-plan.json", plan), ("synthetic-readings.json", obs)):
            with (args.example / name).open("xb") as out:
                out.write(value)
        print(pin1, pin2)
    else:
        unittest.main(argv=[sys.argv[0], *other])
