"""Check the C6 search, including an optional independent search and all-site reconstruction."""

import itertools
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import acid_crystal as ac
import acid_supercell as boxes

GEMMI = False


class Cells(unittest.TestCase):
    def test_strict_spacing_inclusive_aspect(self):
        # A 14 Å cube repeated twice reaches exactly 28 Å. Its volume excludes all smaller cells.
        cube = boxes.Metric.from_cell(ac.Cell(14, 14, 14, 90))
        self.assertIsNone(boxes.compact(cube, 100, 8))
        self.assertIsNone(boxes.diagonal_size(cube, 100, 8))
        expanded = boxes.Metric.from_cell(ac.Cell(14.00001, 14.00001, 14.00001, 90))
        self.assertEqual(boxes.compact(expanded, 100, 8)[0], 8)
        self.assertIsNone(boxes.compact(expanded, 95, 8))
        for z, ok in ((36.25, True), (36.25001, False)):
            # At this size any off-axis primitive face drops below 28 Å.
            cell = boxes.Metric.from_cell(ac.Cell(29, 29, z, 90))
            self.assertEqual(boxes.diagonal_size(cell, 100, 1), 1 if ok else None)
            self.assertEqual(boxes.compact(cell, 100, 1) is not None, ok)

    def test_a_different_basis_can_rescue_the_same_lattice(self):
        for z, diagonal in ((70, 1), (70.00001, None)):
            primitive = ac.Cell(56, 56, z, 90)
            metric = boxes.Metric.from_cell(primitive)
            self.assertEqual(boxes.diagonal_size(metric, 100, 1), diagonal)
            d, rows = boxes.compact(metric, 100, 1)
            self.assertEqual(d, 1)
            a, b, c = map(primitive.cart, rows)
            volume = boxes.dot(a, ac.cross(b, c))
            self.assertAlmostEqual(volume, 56**2 * z, places=8)
            heights = [volume / math.hypot(*n) for n in boxes.dual((a, b, c))]
            self.assertGreater(min(heights), 28)
            self.assertLessEqual(max(heights) / min(heights), 1.25)

    def test_normals_match_direct_cartesian_distances(self):
        for angle in (63, 90, 112, 140):
            cell = ac.Cell(13, 5, 9, angle)
            metric = boxes.Metric.from_cell(cell)
            for u, v in itertools.combinations(((1, 0, 0), (0, 1, -2), (2, 4, 1), (-3, 4, 0)), 2):
                cart = ac.cross(cell.cart(u), cell.cart(v))
                self.assertAlmostEqual(
                    math.sqrt(metric.length2(u) / boxes.Q), math.hypot(*cell.cart(u)), places=9
                )
                self.assertAlmostEqual(
                    math.sqrt(metric.area2(ac.cross(u, v))) / boxes.Q, math.hypot(*cart), places=8
                )

    def test_noncyclic_quotient_and_negative_tilts(self):
        for rows, d in (
            (((2, 0, 0), (0, 2, 0), (0, 0, 2)), 8),
            (((0, 1, -1), (0, 2, 1), (2, -1, 0)), 6),
            (((3, 1, 0), (0, 9, 1), (1, 0, 4)), 109),
        ):
            origins = list(boxes.origins(rows))
            self.assertEqual(len(set(origins)), d)
            a, b, c = rows
            for origin in origins:
                for u, v in ((b, c), (c, a), (a, b)):
                    p = sum(x * y for x, y in zip(ac.cross(u, v), origin, strict=True))
                    self.assertTrue(0 <= p < d)
            for delta in ((1, 0, 0), (2, -4, 7), (-4, 3, -5)):
                keys = [
                    tuple(
                        sum((x + s) * y for x, s, y in zip(o, delta, ac.cross(u, v), strict=True)) % d
                        for u, v in ((b, c), (c, a), (a, b))
                    )
                    for o in origins
                ]
                self.assertEqual(len(set(keys)), d)

    def test_bad_inputs_stop(self):
        for cell in (
            ac.Cell(1, 1, 0, 90),
            ac.Cell(1, 1, 1, 180),
            ac.Cell(2, 2, 2, 0),
            ac.Cell(1, 1, 1, math.inf),
            ac.Cell(math.nan, 1, 1, 90),
        ):
            with self.assertRaises(ac.DomainError):
                boxes.Metric.from_cell(cell)
        metric = boxes.Metric.from_cell(ac.Cell(15, 12, 11, 90))
        for args in [(100, True), (1, 2), (90, 61), (100, 0), (True, 3)]:
            for search in (boxes.compact, boxes.diagonal_size):
                with self.assertRaises(ac.DomainError):
                    search(metric, *args)
        for rows in [
            (),
            ((1, 2), (1, 2), (2, 1)),
            ((0, 0, 0),) * 3,
            ((1, 0, 0), (0, 1, 0), (0, 0, -1)),
            ((1.0, 0, 0), (0, 1, 0), (0, 0, 1)),
        ]:
            with self.assertRaises(ac.DomainError):
                list(boxes.origins(rows))
        mates = {i: ((i + 2) % 4, (1, 0, 0), 2.6, 170) for i in range(4)}
        with self.assertRaises(ac.DomainError):
            list(boxes.dimers(ac.Cell(15, 12, 11, 90), {"O1": (0, 0, 0)}, mates, boxes.AXES))


class Deposit(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import gemmi

        cls.deposit = gemmi.read_small_structure("quarantine/7050146.cif")
        cls.data = boxes.study()

    def test_independent_smaller_boxes_and_shape(self):
        import numpy as np

        base = np.array(self.deposit.cell.orth.mat.tolist()).T
        volume = np.linalg.det(base)
        self.assertEqual([s["scale_percent"] for s in self.data["cells"]], [100, 95, 90])
        self.assertEqual([s["diagonal_molecules"] for s in self.data["cells"]], [144, None, None])
        self.assertIsNone(self.data["phase_data"])
        self.assertFalse(self.data["admitted"])
        self.assertEqual(self.data["grants"], [])
        for trial in self.data["cells"]:
            winner = trial["box"]
            count = winner["molecules"] // 4
            scale = trial["scale_percent"] / 100
            # Direct arrays including both signs. Test every triple in the bounding shell
            # through the winning determinant, without the product code's face pruning.
            radius = count * volume / (28 / scale) ** 2 + 1e-8
            lim = np.ceil(radius * np.linalg.norm(np.linalg.inv(base), axis=0)).astype(int)
            indices = np.array(list(itertools.product(*(range(-n, n + 1) for n in lim))))
            vectors = indices @ base
            lengths = np.linalg.norm(vectors, axis=1)
            edges = vectors[(scale * lengths >= 28 - 1e-8) & (lengths <= radius)]
            feasible = []
            groups = itertools.combinations(range(len(edges)), 3)
            while triples := list(itertools.islice(groups, 4096)):
                matrix = edges[np.asarray(triples)]
                units = np.rint(np.abs(np.linalg.det(matrix)) / volume).astype(int)
                use = (units > 0) & (units <= count)
                if not use.any():
                    continue
                height = 1 / np.linalg.norm(np.linalg.inv(matrix[use]), axis=1)
                shortest = height.min(axis=1)
                aspect = height.max(axis=1) / shortest
                valid = (shortest * scale >= 28 - 1e-8) & (aspect <= 1.25 + 1e-8)
                feasible.extend(zip(units[use][valid], -shortest[valid], aspect[valid], strict=True))
            self.assertTrue(feasible)
            self.assertEqual(min(t[0] for t in feasible), count)
            best = max(-short for n, short, _ in feasible if n == count)
            ratio = min(r for n, h, r in feasible if n == count and abs(-h - best) < 1e-8)
            self.assertAlmostEqual(best * scale, winner["minimum_scaled_height_A"], delta=1e-8)
            self.assertAlmostEqual(ratio, winner["aspect"], delta=1e-8)
            self.assertGreater(best * scale, 28 + 1e-8)
            self.assertLess(ratio, 1.25 - 1e-8)
            xyz = np.array(winner["rows"]) @ base
            self.assertAlmostEqual(np.linalg.det(xyz) / volume, count, delta=1e-8)
            np.testing.assert_allclose(
                1 / np.linalg.norm(np.linalg.inv(xyz), axis=0),
                winner["nominal_heights_A"],
                rtol=0,
                atol=1e-8,
            )

    def test_all_sites_and_reciprocal_contacts(self):
        import numpy as np

        cell, sites, bonds, _ = ac.decode(ac.pinned(6), 6)
        pairs, _ = ac.contacts(cell, sites, bonds)
        unit = self.deposit.get_all_unit_cell_sites()
        base = np.array(self.deposit.cell.orth.mat.tolist()).T
        reference = {label: np.array([list(u.fract) for u in unit if u.label == label]) for label in sites}
        for trial, multiplier in itertools.product(self.data["cells"], (1, 2)):
            box = trial["box"]
            rows = tuple(tuple(x * multiplier for x in row) for row in box["rows"])
            d = round(np.linalg.det(rows))
            molecules = [m for pair in boxes.dimers(cell, sites, pairs, rows) for m in pair]
            self.assertEqual(len(molecules), 4 * d)
            self.assertEqual(
                len(molecules) // 2, box["dimers" if multiplier == 1 else "dimers_at_doubled_lengths"]
            )
            coords = {s: np.array([m[s] for m in molecules]) for s in sites}
            for s, points in coords.items():
                # Each issued position must reduce to exactly one independent Gemmi site.
                delta = points @ np.linalg.inv(base)
                offset = delta[:, None, :] - reference[s][None, :, :]
                image = np.rint(offset)
                hits = (np.abs(offset - image) < 1e-9).all(axis=2)
                self.assertTrue((hits.sum(axis=1) == 1).all() and (hits.sum(axis=0) == d).all())
                # For each of those four sites require all d distinct translations modulo the box.
                rep = np.rint(image[hits] @ np.linalg.inv(rows) * d).astype(int) % d
                self.assertEqual(len(np.unique(np.column_stack((hits.argmax(axis=1), rep)), axis=0)), 4 * d)
            for bond, target in bonds.items():
                a, b = bond
                errors = np.linalg.norm(coords[a] - coords[b], axis=1) - target
                self.assertLess(np.abs(errors).max(), 0.01)
            matrix = np.array(rows) @ base
            inv = np.linalg.inv(matrix)
            o, h, a = (coords[s] for s in ("O1", "H1", "O2"))
            # The shortest face exceeds twice the contact radius. Each possible contact is
            # therefore the unique image obtained by rounding its fractional displacement.
            for i in range(0, len(o), 64):
                delta = (a[None, :, :] - o[i : i + 64, None, :]) @ inv
                distances = np.linalg.norm((delta - np.rint(delta)) @ matrix, axis=2)
                # Both oxygens of the same COOH group are also within 2.80 Å.
                # Demand exactly those two hits, including the intermolecular partner.
                donor = np.arange(i, i + len(distances))[:, None]
                other = np.arange(len(a))[None, :]
                expected = (other == donor) | (other == (donor ^ 1))
                np.testing.assert_array_equal(distances < 2.80, expected)
            ho = o - h
            ha = a[np.arange(len(a)) ^ 1] - h
            cosines = np.sum(ho * ha, axis=1) / (np.linalg.norm(ho, axis=1) * np.linalg.norm(ha, axis=1))
            self.assertTrue((cosines < math.cos(math.radians(150))).all())
            self.assertLess(np.linalg.norm(ho - ha, axis=1).max(), 2.80)

    def test_melting_field_is_irrelevant(self):
        raw = ac.pinned(6)
        stripped = "\n".join(
            line for line in raw.splitlines() if not line.startswith("_chemical_melting_point")
        )
        self.assertNotEqual(raw.splitlines(), stripped.splitlines())
        a = ac.decode(raw, 6)
        b = ac.decode(stripped, 6)
        self.assertEqual(a, b)
        for scale in boxes.SCALES:
            self.assertEqual(
                boxes.compact(boxes.Metric.from_cell(b[0]), scale)[1],
                next(s["box"]["rows"] for s in self.data["cells"] if s["scale_percent"] == scale),
            )


def load_tests(loader, _standard, _pattern):
    result = loader.loadTestsFromTestCase(Cells)
    if GEMMI:
        result.addTests(loader.loadTestsFromTestCase(Deposit))
    return result


if __name__ == "__main__":
    if "--gemmi" in sys.argv:
        sys.argv.remove("--gemmi")
        GEMMI = True
    unittest.main()
