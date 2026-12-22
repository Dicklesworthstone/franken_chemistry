"""Offline controls for the published neighbour comparator. Temperatures here are synthetic."""
import csv
import os
import sys
import tempfile
import unittest
from copy import deepcopy
from itertools import combinations, permutations
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fw73_offline as offline
import neighbour as study
from thermal_estimates import DomainError


def acid(n):
    return "C" * n + "(=O)O"


class Neighbours(unittest.TestCase):
    def test_each_locked_row_matters_even_if_swapping_preserves_the_mean(self):
        from check_forecast import compare_rows
        rule, ids = study.records()
        design = rule["panels"]["alkane_bradley"]
        keys = study.structures(design, "targets", ids)
        bank = {"C"*n: 200 + 4*n for n in design["references"]}
        base = {k: study.compare(k, bank, exploratory=True) for k in keys}
        expected = {k: v["tm_K"] for k, v in base.items()}
        locked = {k: {"references": list(map(len, v["selected"])), "estimates_K": {"damped": v["tm_K"]}}
                  for k, v in base.items()}
        tolerance = rule["scoring"]["tolerance_K"]
        self.assertEqual(compare_rows(locked, base, expected, tolerance), 0)
        a, b = keys[:2]
        for defect in ("missing", "shifted", "swapped", "order", "independent"):
            rows, other = deepcopy(locked), expected.copy()
            if defect == "missing":
                rows.pop(a)
            elif defect == "shifted":
                rows[a]["estimates_K"]["damped"] += 2*tolerance
            elif defect == "swapped":
                rows[a]["estimates_K"], rows[b]["estimates_K"] = rows[b]["estimates_K"], rows[a]["estimates_K"]
            elif defect == "order":
                rows[a]["references"].reverse()
            else:
                other[a] -= 2*tolerance
            with self.subTest(defect=defect), self.assertRaises(DomainError):
                compare_rows(rows, base, other, tolerance)

    def test_published_calculator_agrees_with_rational_reconstruction(self):
        from test_replay import independent
        accepted = 0
        for family, suffix in study.SUFFIXES.items():
            for n in range(6, 25):
                key = family, n
                for count in (1, 2):
                    for anchors in combinations(range(6, 25), count):
                        refs = {(family, i): 245 + 3 * i for i in anchors}
                        request = {"C" * i + suffix: v for (_, i), v in refs.items()}
                        try:
                            expected = independent(key, refs)
                        except ValueError:
                            with self.assertRaises(DomainError, msg=(key, anchors)):
                                study.predict("C" * n + suffix, request, exploratory=True)
                            continue
                        got = study.predict("C" * n + suffix, request, exploratory=True)
                        for a, b in zip((got["tm_K"], *got["reference_stress_K"]), expected, strict=True):
                            self.assertAlmostEqual(a, float(b), delta=1e-10, msg=(key, anchors))
                        accepted += 1
        self.assertEqual(accepted, 586)

    def test_locked_panels_and_identity_roles(self):
        rule, ids = study.records()
        self.assertEqual((len(ids), len(set(ids.values()))), (59, 59))
        self.assertEqual(rule["domain"]["reference_error_K"], 0.5)
        self.assertEqual(rule["model"]["limit_K"], 414.3)
        self.assertEqual(rule["model"]["offset"], 5)
        with (HERE / "exposed_structures.tsv").open(encoding="utf-8") as source:
            roles = {r["input_smiles"]: r["exposure"] for r in csv.DictReader(source, delimiter="\t")}
        for name, count in (("even_bradley", 20), ("alkane_bradley", 11), ("alkane_webbook", 11)):
            panel = rule["panels"][name]
            design = rule["panels"][panel["design"]] if "design" in panel else panel
            targets = study.structures(design, "targets", ids)
            anchors = study.structures(design, "references", ids)
            self.assertEqual(len(targets), count)
            for target in targets:
                exploratory = name != "even_bradley"
                pair = study.select(target, dict.fromkeys(anchors), exploratory=exploratory)
                self.assertNotIn(ids[target], [ids[k] for k in pair])
                self.assertEqual(roles[target], "TRANSFER:target" if exploratory else "CRYSTAL:even")
                self.assertTrue(all(roles[k] == ("TRANSFER:anchor" if exploratory else "CRYSTAL:even")
                                    for k in pair))

    def test_order_and_unread_targets(self):
        target = acid(14)
        bank = {acid(10): 270, acid(12): 290, acid(16): 310, acid(18): 320}
        baseline = study.compare(target, bank)
        self.assertEqual(baseline["selected"], [acid(12), acid(16)])
        self.assertEqual(baseline["colour"], "Estimated")
        self.assertFalse(baseline["admitted"] or baseline["grants"])
        for keys in permutations(bank):
            trial = {k: bank[k] for k in keys}
            # Even a non-numeric target cannot influence selection or calculation.
            self.assertEqual(study.compare(target, {**trial, target: object()}), baseline)
            self.assertEqual(study.compare(target, {k: v for k, v in trial.items() if k != acid(10)}), baseline)
        with self.assertRaises(DomainError):
            study.predict(target, {acid(14): 260, acid(16): 310})

    def test_pair_search_in_every_subset_including_equal_distances(self):
        pool = range(6, 25, 2)
        for n in pool:
            for length in range(len(pool) + 1):
                for subset in combinations(pool, length):
                    def rank(pair, n=n):
                        a, b = sorted(pair, key=lambda carbon: (abs(carbon - n), carbon))
                        return abs(n - b), abs(n - a), a, b
                    pairs = [rank((i, j)) for i, j in combinations(subset, 2)
                             if n not in (i, j) and j - i <= 4
                             and min(abs(i-n), abs(j-n)) <= 6 and max(abs(i-n), abs(j-n)) <= 8]
                    library = dict.fromkeys(map(acid, reversed(subset)))
                    if pairs:
                        self.assertEqual(study.select(acid(n), library), list(map(acid, min(pairs)[2:])))
                    else:
                        with self.assertRaises(DomainError):
                            study.select(acid(n), library)

    def test_no_silent_fallback_or_parity_mix(self):
        for refs in ({acid(10): 340, acid(12): 300}, {acid(10): 300, acid(12): 301},
                     {acid(6): 290}, {acid(12): 290, "C"*16 + "O": 320}, {acid(12): float("nan")}):
            with self.subTest(refs=refs), self.assertRaises(DomainError):
                study.predict(acid(14), refs)
        with self.assertRaises(DomainError):
            study.select(acid(9), {acid(7): 275, acid(11): 305}, exploratory=True)
        with self.assertRaises(DomainError):
            study.compare("C"*11, {"C"*8: 240, "C"*13: 280}, exploratory=True)
        with self.assertRaises(DomainError):
            study.compare("C"*11, {"C"*9: 240, "C"*13: 280})
        self.assertTrue(study.compare("C"*11, {"C"*9: 240, "C"*13: 280}, exploratory=True)["exploratory"])


class Rights(unittest.TestCase):
    def test_no_measurement_on_the_default_path(self):
        rows = list(study.events(None))
        self.assertEqual(len(rows), 3)
        for row in rows:
            self.assertEqual(row["refusal"], "FCHEM-DATA-RIGHTS-PURPOSE")
            self.assertEqual(row["count"], 0)
            self.assertNotIn("mae_K", row)
            self.assertNotIn("workbook", row["inputs"])
            self.assertFalse(row["admitted"] or row["grants"])

    def test_unknown_sources_refuse_before_checking_the_supplied_path(self):
        for panel in ("even_bradley", "alkane_webbook", "other"):
            with self.subTest(panel=panel), self.assertRaises(offline.Denied):
                offline.workbook(object(), panel, {})

    def test_revocation_or_modified_record_denies_use(self):
        rule, _ = study.records()
        panel = rule["panels"]["alkane_bradley"]
        self.assertIn("score_rights", offline.permissions(rule, panel))
        volume = os.getenv("BUILD_SSD")
        scratch = Path(volume) / "scratch" if volume else None
        if scratch is not None:
            scratch.mkdir(parents=True, exist_ok=True)
        for change in ("local freeze", "production freeze", "scope", "omitted"):
            root = Path(tempfile.mkdtemp(prefix="fw73-rights.", dir=scratch))
            directory = root / "data/chemreg/rights"
            directory.mkdir(parents=True)
            for src in (HERE / "data/chemreg").rglob("*.toml"):
                dest = root / src.relative_to(HERE)
                raw = src.read_bytes()
                if src.name == "freeze-latch.toml" and change.endswith("freeze"):
                    raw += b'\n[[freeze]]\nsource_id = "bradley-v2"\n'
                if src.name == "bradley-file-1503990.toml":
                    if change == "scope":
                        raw = raw.replace(b"Named:FW-73.02-offline", b"AnyUse")
                    if change == "omitted":
                        continue
                with dest.open("xb") as handle:
                    handle.write(raw)
            kwargs = {"production": root} if change == "production freeze" else {"root": root}
            with self.subTest(change=change), self.assertRaises(offline.Denied):
                offline.permissions(rule, panel, **kwargs)


if __name__ == "__main__":
    unittest.main()
