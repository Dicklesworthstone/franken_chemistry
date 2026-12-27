"""Independent arithmetic checks. Use --archive beside the quarantined PDF, XML and JSON."""

import argparse
import sys
import unittest
from fractions import Fraction as F
from itertools import permutations, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_lineage as s

ARCHIVE = False


def excess(x, d, b, h):
    return x * 74123 * (1 / d - 1 / b) + (1 - x) * 84162 * (1 / d - 1 / h)


def direct(xs, d):
    changes = []
    for i, x in enumerate(xs):
        mass = 84162 - 10039 * x
        slopes = [
            F("293.15") * mass * (2 / d[i, 1, k] - 1 / d[i, 0, k] - 1 / d[i, 2, k]) / 400 for k in range(4)
        ]
        changes.append(sum(5 * (slopes[k] + slopes[k + 1]) / 2 for k in range(3)))
    a, x, b = xs
    return changes[1] - changes[0] - (x - a) * (changes[2] - changes[0]) / (b - a)


XS = (F("0.1"), F("0.5"), F("0.6"))


class Synthetic(unittest.TestCase):
    def test_inverse_matches_direct_enumeration_at_and_outside_closed_limits(self):
        d, b, h = map(F, (740, 810, 670))
        for width in (F(0), F(1, 20), F(7, 10)):
            for e in (F("-0.52"), F(0), F("0.12"), F(50), F(-50)):
                lo, hi = s.x_interval(d, e, b, h, width)
                for x in (lo, hi, lo - F(1, 10**9), hi + F(1, 10**9), *XS):
                    values = [
                        excess(x, d + a, b + c, h + r) for a, c, r in product((-width, width), repeat=3)
                    ]
                    self.assertEqual(
                        lo <= x <= hi,
                        0 <= x <= 1 and min(values) <= e + F(1, 2000) and max(values) >= e - F(1, 2000),
                    )

    def test_invalid_inputs_refuse_with_specific_recovery(self):
        for args in (
            (740.0, 0, 810, 670, 0),
            (740, 0, 810, 670, -1),
            (740, 0, 810, 670, 670),
            (740, 0, 670, 810, 0),
            (740, 0, 810, 670, 0, (0, 100)),
        ):
            with self.subTest(args=args), self.assertRaises(s.DomainError) as error:
                s.x_interval(*args)
            self.assertEqual(error.exception.detail["fix"], s.FIX)
            self.assertFalse(error.exception.detail["admitted"])
        for call in (
            lambda: s.xml_check({}, b"<stub/>"),
            lambda: s.pure(b"", 67, 7, (), ""),
            lambda: s.plot_limits(XS, []),
            lambda: s.permutations_test(XS, [], [0, 1, 2]),
        ):
            with self.assertRaises(s.DomainError):
                call()

    def test_signed_integer_limits_match_direct_rational_line_fits(self):
        xs = tuple(map(F, ("0.12", "0.56", "0.28", "0.95", "0.76")))
        d = tuple(F(700) for _ in xs)
        cuts = s.restrictions(xs, d, tuple(range(5)))
        counts = {True: 0, False: 0}
        for values in permutations((-220, -90, -50, 50, 210)):
            result = s.feasible(cuts, values)
            self.assertEqual(
                result,
                s.old.reference_possible(
                    {x: (di, F(e, 1000)) for x, di, e in zip(xs, d, values, strict=True)}
                ),
            )
            counts[result] += 1
        self.assertGreater(min(counts.values()), 0)

    def test_closed_last_digit_is_included(self):
        cuts = s.restrictions((F(1, 4), F(1, 2), F(3, 4)), (700, 700, 700), (0, 1, 2), 0)
        for n in (-1, 1):
            self.assertTrue(s.feasible(cuts, (0, n, 0)))
            self.assertFalse(s.feasible(cuts, (0, 2 * n, 0)))

    def test_repeated_coordinates_and_out_of_range_indices_refuse(self):
        for xs, ind in (
            (XS, (0, 1, 1)),
            (XS, (-1, 1, 2)),
            (XS, (0, 1, 3)),
            (XS, (0, 1)),
            ((F("0.2"), F("0.2"), F("0.1")), (0, 1, 2)),
            ((F(1, 3), *XS[1:]), (0, 1, 2)),
        ):
            with self.assertRaises(s.DomainError):
                s.restrictions(xs, (700, 700, 700), ind)

    def test_pure_endpoints_can_break_a_free_line(self):
        d, e = (F(700),) * 3, (F(0),) * 3
        self.assertTrue(s.feasible(s.restrictions(XS, d, (0, 1, 2)), (0, 0, 0)))
        readings = [(d, e, F(b), F(h)) for b, h in ((700, 700), (750, 700))]
        self.assertEqual(s.shared_pure(XS, readings, (0, 1, 2), F(7, 10)), 1)

    def test_signed_pressure_trapezoids_and_exact_zero(self):
        d = {
            (i, j, k): F(700 + i * 15 - 8 * j + k * 3) for i, j, k in product(range(3), range(3), range(4))
        }
        self.assertEqual(sum(c / v for c, v in s.pressure_terms(XS, d).values()), direct(XS, d))
        flat = {key: F(700 + key[-1]) for key in d}
        self.assertEqual(s.pressure_ceiling(s.pressure_terms(XS, flat), "state", 0, 0), (0, 0))
        with self.assertRaises(s.DomainError):
            s.pressure_terms(XS, {})
        with self.assertRaises(s.DomainError):
            s.compression_witness(XS, {key: F(700) for key in d})
        with self.assertRaises(s.DomainError):
            s.chord(XS[::-1])

    def test_calibration_enclosure_contains_continuum_samples_and_attained_corner(self):
        terms = {(0, 1, 2): (F(5600), F(675)), (1, 1, 2): (F(-7400), F(725)), (2, 1, 2): (F(2700), F(745))}
        r = F(1, 20)
        lo, hi = s.pressure_ceiling(terms, "state", r)
        grid = []
        for u in range(-65, 66, 5):
            for e in product((-r, 0, r), repeat=3):
                val = sum(c / (d + F(u, 100) + v) for (c, d), v in zip(terms.values(), e, strict=True))
                self.assertLessEqual(val, hi)
                grid.append(val)
        self.assertIn(lo, grid)
        free = sum(c / (d - F(7, 10) if c > 0 else d + F(7, 10)) for c, d in terms.values())
        self.assertEqual(s.pressure_ceiling(terms, "reading", r)[0], free)
        self.assertGreater(free, hi)
        for group, err in (("other", r), ("global", -1), ("state", 675)):
            with self.assertRaises(s.DomainError):
                s.pressure_ceiling(terms, group, err)

    def test_monotone_integral_by_exact_seventh_degree_quadrature(self):
        # Seven equally spaced ordinates with closed Newton-Cotes weights.
        weights = (41, 216, 27, 272, 27, 216, 41)
        for side in (-1, 1):
            samples = []
            for i in range(7):
                v = F(i, 6)
                samples.append(10 * v**3 - 15 * v**4 + 6 * v**5 + side * 10 * v**3 * (1 - v) ** 3)
            self.assertEqual(samples, sorted(set(samples)))
            self.assertEqual((samples[0], samples[-1]), (0, 1))
            self.assertEqual(
                sum(w * y for w, y in zip(weights, samples, strict=True)) / 840, F(1, 2) + side * F(1, 14)
            )


class Source(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = s.audit(True)

    def test_typed_sources_and_overlap(self):
        result = self.result
        self.assertFalse(result["admitted"] or result["grants"])
        self.assertEqual(result["colour"], "Estimated")
        self.assertEqual(
            result["sources"],
            {
                "matched_mixture_readings": 200,
                "xml_rows": 467,
                "pure_hexene_matches": 17,
                "pure_hexene_archive_endpoint_repeats": 48,
                "pure_hexene_archive_endpoints": 48,
                "pure_hexene_max_gap_kg_m3": 0.2,
                "density_x2_in_both_x1_grids": 5,
                "density_x1_in_both_x1_grids": 0,
                "archive_density_widths": {"0.7": 103, "0.8": 70, "0.9": 25, "1": 2},
            },
        )
        self.assertEqual(result["plot_limits"]["outside_frame"], [0, 16, 0, 16, 16, 0])
        self.assertFalse(result["plot_limits"]["central_x_identifiable"])

    def test_each_permutation_preserved_with_mirrors_and_exceptions(self):
        panels = self.result["unrestricted_pure"]
        for group, cases in panels.items():
            self.assertEqual(len(cases), 6)
            for label, data in cases.items():
                self.assertEqual(data["printed"], 0)
                self.assertEqual(sum(data["mapping_scores"].values()), 720 if group == "all" else 120)
                self.assertEqual(
                    max(data["mapping_scores"]),
                    {"reverse_archive": 37, "reverse_thesis": 29}.get(label, 0)
                    if group == "matched"
                    else 0,
                )
                self.assertFalse(any(d["compatible"] for d in data["omissions"] if len(d["skip"]) == 1))
        good = [r["skip"] for r in panels["matched"]["thesis"]["omissions"] if r["compatible"] == 40]
        self.assertEqual(good, [[0.1, 0.9], [0.3999, 0.6]])

    def test_both_label_stories_and_common_controls(self):
        for label, by_width in self.result["with_shared_pure"].items():
            self.assertFalse(any(by_width["1/20"].values()))
            self.assertEqual(
                by_width["7/10"],
                {
                    "matched": 0,
                    "three_middle": 0,
                    "outer_and_center": 0 if label.startswith("reverse") else 40,
                },
            )
        pure = self.result["printed_pure"]
        common = pure["reported"][2]
        self.assertTrue(common["thesis_band"]["common"] and common["alternative_band"]["common"])
        for name in ("rounding", "thesis_masses"):
            center = pure[name][2]
            self.assertIsNone(center["common_x"])
            self.assertEqual(center["thesis_band"]["compatible"], 0)
            self.assertEqual(
                center["alternative_band"], {"compatible": 31, "up_to_20_MPa": 20, "common": False}
            )

    def test_monotonic_only_opposite_integrals_and_design(self):
        design = self.result["pressure_design"]
        for item in design["monotone_only"].values():
            self.assertLess(item["two_integrals"][0], 0)
            self.assertGreater(item["two_integrals"][1], 0)
        self.assertAlmostEqual(design["monotone_only"]["archive"]["trapezoid"], -0.3575339956040193)
        for r, by_group in design["scenarios"].items():
            for group, item in by_group.items():
                lo, hi = item["max_trapezoid"]
                self.assertLessEqual(lo, hi)
                if r == "1/200" and group in ("global", "state", "feed"):
                    self.assertEqual(item["budget_test"], "separated")
                    self.assertLess(hi, -design["budget_J_mol_K"])
                else:
                    self.assertEqual(item["budget_test"], "insufficient")
                    self.assertGreater(lo, 0)

    @staticmethod
    def pressure_panel():
        densities, _ = s.old.tables(Path("quarantine/Tesis1601-191120.pdf").read_bytes())
        feeds = sorted({x for x, _, _ in densities})
        return {
            (i, j, k): F(densities[feeds[n], s.old.TEMPS[j], 5000000 * (k + 1)])
            for i, n in enumerate((0, 2, 3))
            for j, k in product(range(3), range(4))
        }

    def test_archive_design_through_calorimetry_envelope(self):
        from thermal import estimate

        panel = self.pressure_panel()
        design = self.result["pressure_design"]
        for width, cases in design["scenarios"].items():
            r = F(width)
            profiles = []
            for i, x in enumerate(design["x_hulls"]):
                rows = []
                for k in range(4):
                    values = [panel[i, j, k] for j in range(3)]
                    bands = [[float(d - r), float(d + r)] for d in values]
                    rows.append(dict(pressure_Pa=5000000 * (k + 1), density_kg_m3=bands))
                profiles.append(dict(x_first=x, isobars=rows))
            inputs = dict(pair=["butanol", "hexene"], molar_mass_g_mol={"butanol": 74.123, "hexene": 84.162},
                          T_K=[273.15, 293.15, 313.15], profiles=profiles, shared_offset_kg_m3=0.65)
            for scope, case in cases.items():
                with self.subTest(scope=scope, width=width):
                    result = estimate(dict(operation="calorimetry_envelope", inputs=dict(inputs, offset_scope=scope)))
                    row, = result["windows"]
                    self.assertFalse(row["excludes_zero"])
                    a, b = row["monotone_J_mol_K"]
                    for prior in design["monotone_only"].values():
                        left, right = prior["two_integrals"]
                        self.assertLessEqual(a, left)
                        self.assertGreaterEqual(b, right)
                    # Compare each schedule against an independent first-order
                    # enclosure and a concrete shift on this same design.
                    low, high = case["max_trapezoid"]
                    ceiling = row["trapezoid_J_mol_K"][1]
                    self.assertLessEqual(low, ceiling)
                    self.assertLess(ceiling, high)
                    self.assertEqual(ceiling < -design["budget_J_mol_K"], case["budget_test"] == "separated")

    def test_integrate_all_36_cells_independently(self):
        panel = self.pressure_panel()
        for key, coords in (("archive", ("0.1", "0.4982", "0.6001")), ("thesis", ("0.1", "0.5018", "0.6"))):
            xs = tuple(map(F, coords))
            given = self.result["pressure_design"]["monotone_only"][key]
            self.assertEqual(float(direct(xs, panel)), given["trapezoid"])
            volume = {(i, j, k): (84162 - xs[i] * 10039) / v for (i, j, k), v in panel.items()}
            step = min(y - volume[i, j, k + 1] for (i, j, k), y in volume.items() if k < 3) / 2
            self.assertEqual(float(step), given["linear_drop_cm3_mol"])
            for idx, direction in enumerate((-1, 1)):
                areas = [F(0)] * 3
                for i, j, k in product(range(3), repeat=3):
                    a, b = volume[i, j, k], volume[i, j, k + 1]
                    # Positive pressure coefficients use a delayed volume drop to maximize the integral.
                    sign = direction if (i == 1) == (j == 1) else -direction
                    ordinates = []
                    for n in range(7):
                        u = F(n, 6)
                        f = 10 * u**3 - 15 * u**4 + 6 * u**5 - sign * 10 * u**3 * (1 - u) ** 3
                        ordinates.append(a - u * step - (a - b - step) * f)
                    self.assertEqual(ordinates, sorted(set(ordinates), reverse=True))
                    self.assertEqual((ordinates[0], ordinates[6]), (a, b))
                    areas[i] += (
                        (-1, 2, -1)[j]
                        * 5
                        * sum(
                            w * y for w, y in zip((41, 216, 27, 272, 27, 216, 41), ordinates, strict=True)
                        )
                        / 840
                    )
                x, y, z = xs
                integral = (
                    F("293.15") / 400 * (areas[1] - areas[0] - (y - x) * (areas[2] - areas[0]) / (z - x))
                )
                self.assertAlmostEqual(float(integral), given["two_integrals"][idx])

    def test_full_grid_xml_mismatch_fails_closed(self):
        raw = Path("quarantine/je301301j.xml").read_bytes()
        for number in (0, 4, 6):
            doc = s.old.study.nap.paper(*s.old.curvature.SOURCES["1-hexene"])
            doc["PureOrMixtureData"][number]["NumValues"][-1]["PropertyValue"][0]["nPropValue"] += 1
            with self.assertRaises(s.DomainError):
                s.xml_check(doc, raw)


def load_tests(loader, _standard, _pattern):
    tests = loader.loadTestsFromTestCase(Synthetic)
    if ARCHIVE:
        tests.addTests(loader.loadTestsFromTestCase(Source))
    return tests


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--archive", action="store_true")
    args, rest = cli.parse_known_args()
    ARCHIVE = args.archive
    unittest.main(argv=[sys.argv[0], *rest])
