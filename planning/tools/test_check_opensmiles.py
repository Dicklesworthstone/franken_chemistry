"""Independent controls for the OpenSMILES grader. No upstream payloads are needed."""
from dataclasses import replace
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_opensmiles as check


def atom(symbol, hydrogens):
    return dict(el=symbol, h=hydrogens, iso=None, q=0)


def bond(i, j, order=1):
    return dict(a=i, b=j, o=order, aromatic=False)


class OpenSmiles(unittest.TestCase):
    ethanol = check.Case("bonds", "a", "CCO", "H6C2O", "ethanol")
    reading = dict(id="ethanol", stable=True, specified=0, formula="H6C2O",
                   atoms=[atom("C", 3), atom("C", 2), atom("O", 1)], bonds=[bond(0, 1), bond(1, 2)])

    def test_candidate_selection_is_explicit_and_byte_bound(self):
        for path, sha in [(check.GUIDE, None), (None, "0" * 64), (check.GUIDE, "0" * 64)]:
            with self.subTest(path=path), self.assertRaises(ValueError):
                check.select_module(path, sha)
        # Exercise selection without requiring an installed module in the Python-only suite.
        data = check.GUIDE.read_bytes()
        expected = check.sha256(data).hexdigest()
        self.assertEqual(check.select_module(check.GUIDE, expected), (check.GUIDE.resolve(), expected, data))

    def test_wrong_edition_missing_rows_and_extras_fail(self):
        for name in check.PIN:
            with self.assertRaisesRegex(ValueError, "edition"):
                check.pinned_text(name, b"another edition")
        for cases, answers in [([], []), ([self.ethanol], []), ([self.ethanol], [self.reading] * 2)]:
            with self.assertRaises(ValueError):
                check.score(cases, answers)

    def test_formula_connectivity_and_replay_are_independent(self):
        good, bad = check.score([self.ethanol], [self.reading])
        self.assertEqual((good["bonds"]["passed"], bad), (1, {}))
        # Dimethyl ether can have exactly the same atom list and formula.
        ether = dict(self.reading, atoms=[atom("C", 3), atom("C", 3), atom("O", 0)],
                     bonds=[bond(0, 2), bond(1, 2)])
        for reading, message in [
            (ether, "connectivity"),
            (dict(self.reading, stable=False), "replay"),
            (dict(self.reading, formula="H5C2O"), "H6C2O"),
            (dict(self.reading, specified=1), "stereo"),
            (dict(self.reading, bonds=[bond(0, 1, 2), bond(1, 2)]), "bond order"),
        ]:
            with self.subTest(message=message):
                self.assertIn(message, check.score([self.ethanol], [reading])[1]["a"])

    def test_folding_does_not_erase_a_label_or_change_a_bracket_count(self):
        self.assertIsNone(check.topology("[H][CH2]CO", self.reading))
        self.assertIn("isotope", check.topology("[2H][CH2]CO", self.reading))
        self.assertIn("count", check.topology("[H][CH]CO", self.reading))

    def test_same_group_split_and_distinct_group_collision_fail(self):
        second = replace(self.ethanol, location="b", text="C-C-O")
        for case, reading, why in [
            (second, dict(self.reading, id="different"), "different identities"),
            (replace(second, group="other"), self.reading, "identity shared"),
        ]:
            counts, bad = check.score([self.ethanol, case], [self.reading, reading])
            self.assertEqual(counts["bonds"]["failed"], 1)
            self.assertIn(why, bad["b"])

    def test_only_the_declared_refusal_counts(self):
        case = check.Case("hydrogen", "c", "[HH]", check.SYNTAX)
        counts, bad = check.score([case], [dict(code=check.SYNTAX)])
        self.assertEqual((counts["hydrogen"]["refused"], bad), (1, {}))
        for answer in [self.reading, dict(code=check.STEREO), dict(code=check.SYNTAX, id="unexpected")]:
            self.assertIn("c", check.score([case], [answer])[1])
        self.assertIn("a", check.score([self.ethanol], [dict(code=check.VALENCE)])[1])


if __name__ == "__main__":
    unittest.main()
