"""Public C22 controls. Add --archive only from the local source workspace."""

import argparse
import json
import subprocess
import sys
import unittest
from fractions import Fraction
from io import BytesIO
from itertools import combinations_with_replacement
from pathlib import Path
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import acid_endpoints as ep
import acid_lineage as src

ARCHIVE = False


def record(key, source, temp, smiles="XY", csid="1", **kwargs):
    row = {
        "source": source,
        "key": str(key),
        "smiles": smiles,
        "csid": csid,
        "mpC": str(temp),
        "link": "http://msds.chem.ox.ac.uk/" if source == "Oxford" else "",
        "donotuse": "",
        "donotusebecause": "",
    }
    return row | kwargs


class SourceControls(unittest.TestCase):
    def test_catalogue_grade_is_a_strict_general_threshold(self):
        from acid_equilibrium import check_catalog_grade
        item = "A12850 Behenic acid, tech. 85% [112-85-6]"
        grade = "Tech. 85% >83.0%"
        notes = "PRODUCT GRADES typical melting point for a particular lot " + grade
        check_catalog_grade(item, notes)
        for bad in ("Tech. 85% >85.0%", "Tech. 85% >=83.0%", "Tech. 85% <83.0%", grade+" "+grade, ""):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                check_catalog_grade(item, notes.replace(grade, bad))
        for wrong_item in ("A12850", "85%", "112-85-6"):
            with self.assertRaises(ValueError):
                check_catalog_grade(item.replace(wrong_item, "other"), notes)

    def test_both_reference_locks_are_required_and_unambiguous(self):
        pair = {"2014": "a" * 64, "2019": "b" * 64}
        raw = json.dumps({"sources": pair}).encode()
        self.assertEqual(
            src.reference_digests(raw),
            {"j.fluid.2014.01.004.json": pair["2014"], "j.fluid.2019.05.020.json": pair["2019"]},
        )
        for changed in (b"null", b'{"sources": null}', b'{"sources": {},' + raw[1:]):
            with self.assertRaises(ValueError):
                src.reference_digests(changed)
        for bad in (None, 0, "x" * 64, "a" * 63):
            with self.assertRaises(src.DomainError):
                src.reference_digests(json.dumps({"sources": pair | {"2014": bad}}).encode())

    def test_unsigned_ordered_ranges_only(self):
        self.assertEqual(src.limits(" 3 - 8 ° "), (3, 8))
        self.assertEqual(src.limits("3-8"), (3, 8))
        self.assertEqual(src.limits("3 - 8 C", oxford=True), (3, 8))
        self.assertEqual(src.midpoint((3, 8)), Fraction(11, 2))
        for raw in ("3-8 C", "3–8", "3.5-8", "-3-8", "3-3", "8-3", "3-8° decomp", "3±8", "3-8-10"):
            self.assertIsNone(src.limits(raw), raw)
        for raw in ("3-8°", "3-8", "3-8 C extra"):
            self.assertIsNone(src.limits(raw, oxford=True), raw)

    def test_exact_decimal_and_positive_identifiers(self):
        self.assertEqual(src.celsius("1.25E1"), src.celsius("12.500"))
        self.assertNotEqual(src.celsius("12.50000000000000001"), src.celsius("12.5"))
        for raw in ("", "NaN", "inf", "1/2", "1_2", "42°C"):
            with self.assertRaises(src.DomainError):
                src.celsius(raw)
        for raw in ("", "0", "-1", "1.0", "2e3", " 4", "７", "5a"):
            self.assertFalse(src.csid(raw))
        self.assertTrue(src.csid("55"))

    def test_sparse_excel_cells_and_cached_values(self):
        def example(cells):
            data = BytesIO()
            with ZipFile(data, "w") as book:
                book.writestr("xl/sharedStrings.xml", "<sst><si><r><t>X</t></r><r><t>Y</t></r></si></sst>")
                book.writestr("xl/worksheets/sheet1.xml", f'<sheet><row r="2">{cells}</row></sheet>')
            return list(src.xlsx(data.getvalue(), 3))

        label = '<c r="A2" t="s"><v>0</v></c>'
        cached = '<c r="C2"><f>1+1</f><v>9</v></c>'
        self.assertEqual(example(cached + label), [["XY", "", "9"]])
        for cells in (
            label + label,
            label.replace("A2", "A1"),
            label.replace(">0<", ">1<"),
            cached.replace("C2", "D2"),
            cached.replace("C2", "AA2"),
        ):
            with self.assertRaises(src.DomainError):
                example(cells)

    def test_flags_target_aliases_and_host_are_excluded_before_matching(self):
        rows = [
            record(1, "Alfa Aesar", 2),
            record(2, "Oxford", "2.0"),
            record(3, "Oxford", 3, donotuse="x"),
            record(4, "Alfa Aesar", 3, donotusebecause="check"),
            record(5, "Oxford", 0, link="http://msds.chem.ox.ac.uk.invalid/"),
            record(6, "PHYSPROP", 1, csid=src.ID),
        ]
        rows.extend(record(i, "Alfa Aesar", 4, x) for i, x in enumerate(sorted(src.ALIASES), 7))
        matched = src.controls(rows)
        for mode in ("literal", "csid"):
            self.assertEqual(matched[mode]["pairs"], 1)
            self.assertEqual(matched[mode]["equal"], 1)
            self.assertEqual(matched[mode]["triples"], 0)
            self.assertEqual(matched[mode]["populations"]["Alfa"]["target"], len(src.ALIASES))
        with self.assertRaises(src.DomainError):
            src.controls(rows + rows[:1])

    def test_singletons_and_ties_use_row_ids(self):
        rows = []
        for i, (a, p) in enumerate(((0, 0), (1, 0), (0, 1), (1, 2)), 1):
            for label, v in (("Alfa Aesar", a), ("Oxford", 0), ("PHYSPROP", p)):
                rows.append(record(len(rows), label, v, str(i), str(i)))
        rows.extend(
            [
                record(20, "Alfa Aesar", 1, "AB", "5"),
                record(21, "Oxford", 1, "BA", "5"),
                record(22, "Alfa Aesar", 1, "U", "6"),
                record(23, "Oxford", 2, "U", "6"),
                record(24, "Alfa Aesar", 2, "V", "6"),
            ]
        )
        matched = src.controls(rows)
        self.assertEqual(src.controls(rows[::-1]), matched)
        self.assertEqual(
            matched["same_rows"]["oxford_ties"], {"both": 1, "neither": 1, "alfa_only": 1, "prop_only": 1}
        )
        self.assertEqual(matched["literal_only"]["pairs"], 1)
        self.assertEqual(matched["literal_only"]["equal"], 0)
        self.assertEqual(matched["csid_only"]["pairs"], 1)
        self.assertEqual(matched["csid_only"]["equal"], 1)
        self.assertEqual(matched["csid"]["populations"]["Alfa"]["duplicate_rows"], 2)

    def test_link_and_cas_required_even_when_the_center_agrees(self):
        raw = {"DSSTK": "X", "Catalog Page": "url", "DCCAS": "cas", "DCMELT": "2-4", "mpC": "3"}
        curated = {"Stock Number": "X", "link": "url", "CAS Number": "cas", "CSID": "1", "mpC": "5"}
        tables = {
            src.ALFA: [raw],
            src.AC: [curated],
            src.OX: [{"CSID": "1", "MP": "1-5 C"}],
            src.OC: [{"CSID": "1", "mpC": "3"}],
        }
        result = src.range_controls(tables)
        self.assertEqual((result["paired"], result["identical"], result["same_center"]), (1, 0, 1))
        self.assertEqual(result["alfa"]["deviations"]["outside_range"], 1)
        for field in ("CAS Number", "link", "Stock Number"):
            self.assertEqual(src.range_controls(tables | {src.AC: [curated | {field: "wrong"}]})["paired"], 0)
        for table in tables:
            self.assertEqual(src.range_controls(tables | {table: tables[table] * 2})["paired"], 0)
        # A second CSID for the same stock number makes the supplier join ambiguous too.
        duplicate = tables | {src.AC: [curated, curated | {"CSID": "7"}]}
        self.assertEqual(src.range_controls(duplicate)["paired"], 0)


class Decisions(unittest.TestCase):
    def test_grade_basis_and_last_crystal_limits(self):
        # ACID_LINEAGE.md. Synthetic composition only. No mapping from a stock number to a lot.
        def mass(n):
            return Fraction(12011 * n + 1008 * 2 * n + 15999 * 2, 1000)

        major = 85 / mass(22)
        fixed = major + 2 / mass(24)
        x_min, x_max = (major / (fixed + 13 / mass(n)) for n in (14, 20))
        mole = Fraction("0.85")
        self.assertAlmostEqual(float(x_min), 0.800109, places=6)
        self.assertAlmostEqual(float(x_max), 0.841462, places=6)

        # Enlarge the published stress envelopes by a display unit at either end.
        lo, hi = Fraction("0.790"), Fraction("0.841")
        self.assertTrue(lo < x_min < hi < x_max < mole)
        self.assertTrue(lo < mole * Fraction("0.96") < hi)
        # ln(a) is affine in 1/T on this branch. Bound both endpoints without rounding exp.
        gain = Fraction("1.11")
        for t in (74, 78):
            u = (t - 76) * (81 + src.K0) / (5 * (t + src.K0))
            self.assertGreater(abs(u), Fraction(2, 5))
        self.assertGreater((Fraction("1.094") / hi) ** 2, gain**5)
        self.assertLess(hi / gain, x_min)
        self.assertGreater(lo * gain, mole)

    def test_same_sample_single_acid_equivalent_per_molecule(self):
        # Split the 13 g group into twenty shares among four even chain lengths.
        # Acid equivalents recover total molecules only under the all-monocarboxylic assumption.
        q22 = Fraction("0.85") / Fraction("340.592")  # mol/g
        seen, inside = [], []
        for i, j, k in combinations_with_replacement(range(21), 3):
            parts = (i, j - i, k - j, 20 - k)
            grams = [Fraction(13 * p, 20) for p in parts] + [85, 2]
            masses = (228376, 256430, 284484, 312538, 340592, 368646)
            moles = [Fraction(1000 * w, m) for w, m in zip(grams, masses, strict=True)]
            x = moles[-2] / sum(moles)
            base_mg_g = 56100 * sum(moles) / sum(grams)
            self.assertEqual(x, q22 * 56100 / base_mg_g)
            seen.append(x)
            if 161 <= base_mg_g <= 169:
                inside.append(x)
        self.assertEqual((len(seen), len(inside)), (1771, 356))
        self.assertTrue(min(seen) < Fraction("0.815") < min(inside) < Fraction("0.839") < max(inside))
        self.assertEqual(max(seen), max(inside))
        self.assertEqual(sum(Fraction("0.790") <= x <= Fraction("0.841") for x in inside), 355)

    def test_all_and_only_equal_blocks(self):
        parts = list(src.partitions([1, 2, 3]))
        self.assertEqual(len(parts), len(set(parts)))
        self.assertEqual(len(parts), 5)
        for values, n in (((0, 0, 0), 5), ((0, 2, 0), 2), ((0, 1, 2), 1)):
            result = src.sensitivity(dict(enumerate(map(Fraction, values))), (0, 2), src.K0 + 4)
            self.assertEqual(len(result["compatible"]), n)
            if n == 2:
                self.assertEqual([r["within_3K"] for r in result["compatible"]], [False, True])
                self.assertEqual(result["signed_error_at_lower_and_upper_K"], [4, 2])
                self.assertTrue(result["any_within_3K"])
                self.assertFalse(result["all_within_3K"])

    def test_inclusive_boundary_on_both_sides(self):
        for side in (-1, 1):
            just = src.K0 + 10 + 3 * side
            values = {1: Fraction(10), 2: Fraction(10), 3: Fraction(10)}
            for offset, inside in ((0, True), (Fraction(1, 10**16), False)):
                temp = just + side * offset
                r = src.sensitivity(values, (10, 12) if side < 0 else (8, 10), temp)
                self.assertEqual(r["any_within_3K"], inside)
                self.assertTrue(all(case["within_3K"] == inside for case in r["compatible"]))
        self.assertTrue(src.sensitivity(values, (7, 13), src.K0 + 10)["all_within_3K"])

    def test_distinct_controls_and_sensitivity(self):
        row = ep.Labels(Fraction(10), Fraction("12.10"), Fraction("20.0"))
        r = ep.endpoints(row, src.K0 + 15, src.K0 + 16)
        self.assertTrue(r["decision_differs"])
        self.assertFalse(r["peak"]["decision_sensitive_to_0.1K"])
        edge = ep.endpoints(row, src.K0 + Fraction("15.2"), src.K0 + 16)
        self.assertTrue(edge["peak"]["decision_sensitive_to_0.1K"])
        self.assertFalse(edge["peak"]["within_3K"])
        data = dict.fromkeys(ep.CONTROLS + ep.COOLED, row)
        results = ep.analyze(data, src.K0 + 15, src.K0 + 16)
        self.assertEqual(results["control_multiplicities"], [6])
        self.assertEqual(results["switches_by_distinct_control_labels"], 1)
        self.assertEqual(results["cooled_peak_span_K"], 0)

    def test_figure_roles_cannot_be_dropped_or_interchanged(self):
        header = "page\ttrace\tonset_C\tpeak_C\theat_J_g\n"
        rows = [f"{page}\t{trace}\t11.00\t12.00\t23.0\n" for page, trace in ep.CONTROLS + ep.COOLED]
        raw = header + "".join(rows)
        self.assertEqual(len(ep.annotations(raw.encode())), 10)
        for changed in (
            raw + rows[0],
            header + "".join(rows[1:]),
            raw.replace("quench", "tower"),
            raw.replace("12.00", "10.00"),
            raw.replace("11.00", "NaN"),
            raw.replace("23.0", "0.0"),
        ):
            with self.assertRaises(ValueError):
                ep.annotations(changed.encode())

    def test_mass_dilution_strict_at_cap_and_printed_rounding(self):
        ref = ep.Reference(Fraction(300), Fraction("0.95"), Fraction(95))
        row = ep.Labels(Fraction(7), Fraction(9), Fraction("100.05"))
        labels = dict.fromkeys(ep.CONTROLS + ep.COOLED, row)
        result = ep.dilution(labels, ref)
        self.assertEqual(result["reported_basis"]["cooled_above"], 4)
        self.assertEqual(result["reported_basis"]["cooled_above_after_5pct_reduction"], 0)
        self.assertEqual(result["reported_basis"]["minimum_cooled_reduction_fraction_to_reach_cap"], 0.05)
        self.assertEqual(result["hypothetical_inert_reference_remainder"]["cooled_above"], 0)
        for ratio in (Fraction(0), Fraction(-1), Fraction("1.01")):
            with self.assertRaises(src.DomainError):
                ep.dilution(labels, ep.Reference(ref.onset_K, ratio, ref.upper_J_g))

    def test_missing_sources_and_disabled_assertions_refuse_without_path_leak(self):
        for script in ([src.__file__], [ep.__file__], [ep.__file__, "--heat"]):
            for flags in ("-IB", "-IBO"):
                proc = subprocess.run(
                    [sys.executable, flags, "-Werror", *script],
                    cwd=HERE,
                    capture_output=True,
                    timeout=15,
                    check=False,
                )
                self.assertEqual(proc.returncode, 2)
                self.assertEqual(proc.stderr, b"")
                self.assertNotIn(str(HERE).encode(), proc.stdout)
                try:
                    result = json.loads(proc.stdout)
                except json.JSONDecodeError:
                    self.fail("Expected a structured refusal")
                self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertIs(result["admitted"], False)
                self.assertEqual(result["grants"], [])
                self.assertTrue(result["fix"])


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tables = {name: src.read_table(name)[0] for name in src.HEADERS}
        cls.bounds = src.check_pages()

    def test_v2_row_identity_and_trace_breaks(self):
        values, bounds = src.trace(self.tables, self.bounds)
        self.assertEqual(set(values), {6406, 15763, 20339})
        self.assertEqual(bounds, self.bounds)
        for sheet, key, field, replacement in (
            (src.AC, "CSID", "Stock Number", "other"),
            (src.OC, "CSID", "key", "15763"),
            (src.PROP, "CSID", "MP_Ref", "unsourced"),
            (src.PC, "CSID", "CAS", "other"),
            (src.OX, "CSID", "MP", "1-3 C"),
            (src.BOOK, "csid", "donotuse", "x"),
        ):
            changed = [r | {field: replacement} if r[key] == src.ID else r for r in self.tables[sheet]]
            with self.assertRaises(src.DomainError):
                src.trace(self.tables | {sheet: changed}, self.bounds)

    def test_original_miss_kept_and_activity_branches(self):
        values, bounds = src.trace(self.tables, self.bounds)
        r = src.sensitivity(values, bounds, src.locked_temperature())
        self.assertEqual([x["within_3K"] for x in r["compatible"]], [False, True])
        self.assertAlmostEqual(r["compatible"][0]["signed_error_K"], 4.88359132)
        rows = src.activity(values, bounds)["records"]
        self.assertTrue(all(r["input_stress"][1] < 1 for r in rows[:3]))
        self.assertGreater(rows[-1]["input_stress"][0], 1)
        # Check the public grade diagnostic's padded bounds against the original corners.
        by_record = {r["record"]: r["input_stress"] for r in rows}
        lo, hi = by_record["midpoint"]
        self.assertTrue(0.790 <= lo < 0.792 and 0.839 < hi <= 0.841)
        self.assertGreaterEqual(by_record["PHYSPROP"][0], 1.094)
        self.assertLess(by_record["lower"][1], 0.758)
        self.assertGreater(by_record["upper"][0], 0.876)
        self.assertLess(rows[1]["required_activity"], 0.828)

    def test_independent_totals(self):
        groups = src.controls(self.tables[src.BOOK])
        self.assertEqual([groups[k]["equal"] for k in ("literal", "csid", "same_rows")], [94, 311, 92])
        ons = src.range_controls(self.tables)
        self.assertEqual([ons[k] for k in ("paired", "same_center", "identical")], [252, 78, 55])
        self.assertEqual(ons["processed_alfa"]["exact"], 9407)
        self.assertEqual(ons["oxford"]["exact"], 468)

    def test_whole_thesis_and_paper(self):
        report = ep.run()
        self.assertIs(report["admitted"], False)
        self.assertIs(report["pressure_matched"], False)
        self.assertIs(report["historical_lot_linked"], False)
        r = report["comparison"]
        self.assertEqual(r["control_multiplicities"], [1, 1, 4])
        self.assertEqual((r["switches_by_figure"], r["switches_by_distinct_control_labels"]), (4, 1))
        self.assertEqual((r["cooled_onset_span_K"], r["cooled_peak_span_K"]), (0.81, 0.15))
        self.assertGreater(r["minimum_peak_minus_onset_K"], r["cooled_peak_span_K"])
        self.assertEqual(r["cooled_peaks_within_3K"], 0)
        self.assertEqual(
            {
                k
                for k, v in r["comparison_by_figure"].items()
                if k.startswith("167/") and v["peak"]["decision_sensitive_to_0.1K"]
            },
            {"167/unprocessed", "167/tower"},
        )

    def test_heat_comparison_matches_independent_decimal_arithmetic(self):
        output = ep.run(heat=True)
        self.assertIs(output["admitted"], False)
        self.assertEqual(output["grants"], [])
        r = output["comparison"]
        self.assertEqual((r["distinct_controls"], r["cooled"]), (3, 4))
        for key, limit, above, reduction in (
            ("reported_basis", 211.07366, 1, 0.06954525),
            ("hypothetical_inert_reference_remainder", 212.99058, 0, 0.06109511),
        ):
            self.assertAlmostEqual(r[key]["upper_J_g"], limit, places=5)
            self.assertEqual(r[key]["distinct_controls_above"], above)
            self.assertEqual(r[key]["cooled_above_after_5pct_reduction"], 4)
            self.assertAlmostEqual(r[key]["minimum_cooled_reduction_fraction_to_reach_cap"], reduction)


def load_tests(loader, _standard, _pattern):
    tests = unittest.TestSuite()
    for case in (SourceControls, Decisions, Archive) if ARCHIVE else (SourceControls, Decisions):
        tests.addTests(loader.loadTestsFromTestCase(case))
    return tests


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--archive", action="store_true")
    args, rest = cli.parse_known_args()
    ARCHIVE = args.archive
    unittest.main(argv=[sys.argv[0], *rest])
