"""Public geometry tests. --archive uses COD files. --gemmi independently expands atomic coordinates."""

import argparse
import itertools
import json
import math
import random
import subprocess
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import acid_crystal as ac

ARCHIVE = GEMMI = False


class Geometry(unittest.TestCase):
    def test_chemical_connectivity(self):
        for n in ac.PINS:
            edges = ac.graph(n)
            self.assertEqual(len(edges), 3 * n + 1)
            self.assertEqual(len(set().union(*edges)), 3 * n + 2)
            self.assertIn(frozenset(("H1", "O1")), edges)
            self.assertNotIn(frozenset(("H1", "O2")), edges)

    def test_projection_bound_against_direct_translations(self):
        rng = random.Random(425)
        for beta in (65, 90, 115, 145):
            cell = ac.Cell(17, 5, 9, beta)
            for _ in range(18):
                delta = [rng.uniform(-2, 2) for _ in range(3)]
                truth = set()
                for indices in itertools.product(range(-4, 5), repeat=3):
                    i, j, k = (a + b for a, b in zip(indices, delta, strict=True))
                    squared = (
                        (17 * i) ** 2
                        + (5 * j) ** 2
                        + (9 * k) ** 2
                        + 2 * 17 * 9 * i * k * math.cos(math.radians(beta))
                    )
                    if squared <= 9:
                        truth.add(indices)
                self.assertEqual({s for s, _ in cell.nearby(delta, 3)}, truth)

    def test_two_images_within_contact_range(self):
        near = list(ac.Cell(18, 5, 8, 105).nearby((0, 0.5, 0), 3))
        self.assertEqual({s for s, _ in near}, {(0, -1, 0), (0, 0, 0)})

    def test_diagonal_sets_and_strict_spacing(self):
        for height in (7, 7.001):
            cell = ac.Cell(14, 5, height, 90)
            result = ac.boxes(cell)
            feasible = []
            total = 0
            for i in range(115):
                for j in range(1, 115):
                    if i * j == 0:
                        continue
                    for k in range(1, 115 // (i * j) + 1):
                        if 416 <= 4 * i * j * k <= 458:
                            total += 1
                            if min(14 * i, 5 * j, height * k) > 28:
                                feasible.append((i, j, k))
            self.assertEqual(total, result["enumerated"])
            self.assertEqual(len(feasible), result["beyond_28_A"])
            self.assertEqual((3, 9, 4) in feasible, height > 7)

    def test_tilted_crystal_pair_reciprocity(self):
        cell = ac.Cell(15, 5, 10, 100)
        pairs = {i: ((i + 2) % 4, (0, 0, 1 if i < 2 else -1), 2.5, 170) for i in range(4)}
        for k in range(3):
            stats = ac.shear(cell, pairs, k)
            self.assertEqual(stats["dimers"], 2 * (108 + k))
        pairs[0] = (2, (0, 0, 0), 2.5, 170)
        with self.assertRaises(ac.DomainError):
            ac.shear(cell, pairs, 1)

    def test_non_finite_or_unassigned(self):
        self.assertEqual(ac.number("-1.204(3)"), -1.204)
        for token in ("1.0(3)xyz", "1.0(11", "nan", "1e400", ".", "?", ""):
            with self.assertRaises(ac.DomainError):
                ac.number(token)
        with self.assertRaises(ac.DomainError):
            ac.pinned(22)


class Deposit(unittest.TestCase):
    def test_no_melting_input(self):
        for n in ac.PINS:
            text = ac.pinned(n)
            hidden = "\n".join(s for s in text.splitlines() if not s.startswith("_chemical_melting_point"))
            self.assertIn("_chemical_melting_point", text)
            self.assertEqual(ac.decode(text, n), ac.decode(hidden, n))

    def test_changed_structure(self):
        text = ac.pinned(6)
        for before, after in (
            ("1 1 d D . .", "0.5 1 d D . ."),
            ("1 1 d D . .", "1 1 d D . 1"),
            ("'-P 2ybc'", "'-P 2yb'"),
            ("'x, y, z'", "'x, z, y'"),
            ("_cell_volume", "_wrong_cell_volume"),
            ("C6 H12 O2", "C6 H10 O2"),
            ("O1 C1 ", "O1 C2 "),
            ("\nO1 C1 1.", "\nO1 C2 1."),
            ("_chemical_formula_sum", "_missing_formula_sum"),
        ):
            with self.subTest(before=before, after=after):
                self.assertIn(before, text)
                with self.assertRaises(ac.DomainError):
                    ac.decode(text.replace(before, after, 1), 6)
        with self.assertRaises(ac.DomainError):
            ac.decode(text, 8)

    def test_reject_broken_or_overlapping_crystal(self):
        cell, sites, bonds, _ = ac.decode(ac.pinned(6), 6)
        for corrupt in (dict(sites, C2=sites["C3"]), dict(sites, H1=sites["O2"])):
            with self.assertRaises(ac.DomainError):
                ac.contacts(cell, corrupt, bonds)
        reflected = {s: tuple(-x for x in xyz) for s, xyz in sites.items()}
        _, original = ac.contacts(cell, sites, bonds)
        _, mirrored = ac.contacts(cell, reflected, bonds)
        for key, value in original.items():
            self.assertAlmostEqual(value, mirrored[key], places=9)

    def test_all_complete_and_rigid_under_integer_shift(self):
        for n in ac.PINS:
            cell, sites, bonds, _ = ac.decode(ac.pinned(n), n)
            alt = {s: (x + 2, y - 1, z + 3) for s, (x, y, z) in sites.items()}
            _, profile = ac.contacts(cell, alt, bonds)
            data = ac.audit(n)
            for key, value in profile.items():
                self.assertAlmostEqual(value, data[key], places=9)
            self.assertEqual(data["atoms"], 4 * (3 * n + 2))
            self.assertEqual(data["dimers"], 2)
            self.assertLess(data["max_OO_A"], 2.80)
            self.assertGreater(data["min_OHO_deg"], 150)
            self.assertGreater(data["shortest_inter_A"], data["longest_bond_A"])

    def test_cli_does_not_create_phase_data(self):
        p = subprocess.run(
            [sys.executable, "-IB", "-Werror", str(HERE / "acid_crystal.py"), "--controls"],
            capture_output=True,
            text=True,
            check=True,
            timeout=30,
        )
        try:
            report = json.loads(p.stdout)
        except json.JSONDecodeError as error:
            self.fail(f"Malformed crystal report at character {error.pos}")
        self.assertFalse(report["admitted"])
        self.assertEqual(report["grants"], [])
        self.assertIsNone(report["phase_data"])
        self.assertEqual(report["colour"], "Estimated")
        data = report["crystals"]["C6"]
        self.assertEqual([item["copies"] for item in data["boxes"]["qualifying"]], [[3, 9, 4]])
        self.assertEqual([item["passes"] for item in data["sheared_controls"]], [True] * 3)


class Independent(unittest.TestCase):
    def test_gemmi_cells_and_atoms(self):
        import gemmi

        for n in ac.PINS:
            structure = gemmi.read_small_structure(f"quarantine/{7050140 + n}.cif")
            cell, sites, _, meta = ac.decode(ac.pinned(n), n)
            self.assertEqual(structure.spacegroup.number, 14)
            self.assertAlmostEqual(structure.cell.volume, meta["volume_A3"], places=9)
            for h, hkl in zip(cell.heights, ((1, 0, 0), (0, 1, 0), (0, 0, 1)), strict=True):
                self.assertAlmostEqual(structure.cell.calculate_d(hkl), h, places=10)
            expanded = structure.get_all_unit_cell_sites()
            self.assertEqual(len(expanded), 4 * len(sites))
            for label, point in sites.items():
                matches = [row.fract for row in expanded if row.label == label and row.occ == 1]
                for v in ac.orbit(*point):
                    self.assertEqual(
                        sum(all(abs(d - round(d)) < 1e-10 for d in ac.difference(p, v)) for p in matches), 1
                    )

    def test_supercell_from_all_sites_no_bond_assignments(self):
        import gemmi
        import numpy as np

        structure = gemmi.read_small_structure("quarantine/7050146.cif")
        data = ac.audit(6)
        unit = structure.get_all_unit_cell_sites()
        xyz = np.array([list(s.fract) for s in unit])
        for k, params in enumerate(data["sheared_controls"]):
            with self.subTest(k=k):
                basis = gemmi.Op(f"3*x+{k}*z,x+9*y,y+4*z")
                box = structure.cell.changed_basis_backward(basis, False)
                count = round(box.volume / structure.cell.volume)
                self.assertEqual(4 * count, params["molecules"])
                for hkl, h in zip(np.eye(3, dtype=int).tolist(), params["heights_A"], strict=True):
                    self.assertAlmostEqual(box.calculate_d(hkl), h, places=9)
                # Enumerate integer origins inside the parallelepiped, independently of quotient labels.
                inv = np.linalg.inv(np.array(params["rows"]))
                starts = np.array(list(itertools.product(range(6), range(11), range(6)))) @ inv
                origins = starts[((starts >= -1e-12) & (starts < 1 - 1e-12)).all(axis=1)]
                self.assertEqual(len(origins), count)
                coords = (origins[:, None, :] + xyz @ inv).reshape(-1, 3)
                self.assertEqual(len(np.unique(np.round(coords % 1, 10), axis=0)), count * 80)
                matrix = np.array(box.orth.mat.tolist()).T
                labels = np.tile([s.label for s in unit], count)
                o, h, a = (coords[labels == label] for label in ("O1", "H1", "O2"))
                # Every accepted contact is far inside half the smallest face spacing.
                delta = a[None, :, :] - o[:, None, :]
                vectors = (delta - np.rint(delta)) @ matrix
                distances = np.linalg.norm(vectors, axis=2)
                bonded = (distances < 2.80) & (distances > 2.4)
                self.assertTrue(np.all(bonded.sum(axis=1) == 1))
                partner = np.argmax(bonded, axis=1)
                self.assertTrue(np.all(partner[partner] == np.arange(4 * count)))
                self.assertTrue(np.all(partner != np.arange(4 * count)))
                self.assertAlmostEqual(float(distances[bonded].max()), data["max_OO_A"], places=8)
                ho = (o - h) @ matrix
                ha = ho + vectors[bonded]
                angle = np.degrees(
                    np.arccos(
                        (ho * ha).sum(axis=1) / (np.linalg.norm(ho, axis=1) * np.linalg.norm(ha, axis=1))
                    )
                )
                self.assertAlmostEqual(float(angle.min()), data["min_OHO_deg"], places=8)


def load_tests(loader, _standard, _pattern):
    tests = loader.loadTestsFromTestCase(Geometry)
    if ARCHIVE:
        tests.addTests(loader.loadTestsFromTestCase(Deposit))
    if GEMMI:
        tests.addTests(loader.loadTestsFromTestCase(Independent))
    return tests


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--archive", action="store_true")
    cli.add_argument("--gemmi", action="store_true")
    args, rest = cli.parse_known_args()
    ARCHIVE, GEMMI = args.archive or args.gemmi, args.gemmi
    unittest.main(argv=[sys.argv[0], *rest])
