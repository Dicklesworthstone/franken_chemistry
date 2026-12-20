"""Offline regression and corruption tests. No changes to the sealed files."""

import json
import subprocess
import sys
import unittest
from fractions import Fraction as F
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import foam_effusivity as foam
import inspect_anchors as anchors


class Literature(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = anchors.inventory()
        cls.packs = {s["pmcid"]: s for s in cls.report["sources"]}

    def test_census_by_publication(self):
        expected = {
            "PMC6212961": ("J-A-01", 87, 30, 22, 5),
            "PMC8235355": ("J-A-01", 75, 17, 47, 0),
            "PMC8069015": ("J-B-01", 77, 36, 65, 5),
            "PMC9319899": ("J-B-01", 105, 38, 75, 18),
        }
        actual = {}
        for pmcid, source in self.packs.items():
            rows = source["rows"]
            self.assertIn(source["doi"], source["attribution"])
            self.assertIn("creativecommons.org/licenses/by/4.0", source["attribution"])
            actual[pmcid] = (source["journey"], len({r["claim"] for r in rows}),
                             len({r["observation"] for r in rows}),
                             sum(r["uncertainty"] is None for r in rows),
                             sum(r["model"] is not None for r in rows))
        self.assertEqual(actual, expected)

    def test_real_matrix_is_missing(self):
        self.assertEqual(self.report["grants"], [])
        gap = self.report["real_anchor"]
        self.assertEqual(gap["missing_matrix"], "fchem-matrix-fsri-memory-foam-pad-2022")
        self.assertEqual(gap["required_specimen"], "fsri-memory-foam-pad-unconditioned-2022")
        self.assertEqual((gap["basis"], gap["grants"], gap["expected_unstated_rows"]), ("unknown", [], 8))
        self.assertEqual(gap["synthetic_pcm"], "synthetic-gf-02a-pcm")
        self.assertEqual(gap["licence_pending"], "fchem-mvc0-n-octadecane")

    def test_real_matrix_binds_the_ungranted_source(self):
        matrix = {"rights_source": "fsri-materials"}
        record = {"subject_kind": "source", "subject_id": "fsri-materials", "basis_kind": "unknown"}
        anchors.check_matrix_source(matrix, record)
        for card in ({}, {"rights_source": "another-source"}):
            with self.assertRaises(ValueError):
                anchors.check_matrix_source(card, record)
        for change in ({"subject_kind": "pack"}, {"subject_id": "other"},
                       {"basis_kind": "licence"}, {"grant": [{"allowed": True}]}):
            with self.assertRaises(ValueError):
                anchors.check_matrix_source(matrix, record | change)

    def test_foam_latent_heat_is_not_apparent_heat_capacity(self):
        rows = self.packs["PMC6212961"]["rows"]
        foam = {r["property"]: r for r in rows if r["specimen"] == "PUF-PCM5.0"}
        latent = foam["latent_heat_melting_dsc"]
        self.assertEqual((latent["value"], latent["unit"]), ("5242.0", "m^2*s^-2"))
        self.assertEqual(latent["uncertainty"], {"half_width": "126.6", "unit": "m^2*s^-2",
                                                 "confidence": "0.682689492137086", "confidence_unit": "1"})
        sensible = foam["specific_heat_capacity_sensible"]
        self.assertEqual((sensible["value"], sensible["unit"], sensible["uncertainty"]),
                         ("1620.0", "m^2*s^-2*K^-1", None))
        self.assertNotIn("specific_heat_capacity_apparent_melting", foam)
        ratios = [r for r in rows if r["property"] == "pcm_mass_fraction_dsc_eq4"]
        self.assertEqual([r["specimen"] for r in ratios if not r["model"]], ["PCM"])
        self.assertEqual(latent["observation"], foam["pcm_mass_fraction_dsc_eq4"]["observation"])

    def test_method_and_missingness_survive(self):
        network = self.packs["PMC9319899"]["rows"]
        affine = {r["specimen"]: r for r in network if r["property"] == "crosslink_density_dma_10Hz_affine"}
        swelling = {r["specimen"]: r for r in network if r["property"] == "crosslink_density_flory_rehner_toluene"}
        self.assertEqual(swelling.keys() - affine.keys(), {"SUPUR-5", "SUPUR-10"})
        self.assertEqual(len(affine.keys() & swelling.keys()), 8)
        self.assertEqual((affine["SUPUR-1"]["value"], swelling["SUPUR-1"]["value"]), ("3900.0", "2200.0"))
        for row in [*affine.values(), *swelling.values()]:
            self.assertEqual(row["unit"], "m^-3*mol")
            self.assertIsNone(row["uncertainty"])
            self.assertTrue(row["model"])
        other = self.packs["PMC8069015"]["rows"]
        self.assertFalse(any(r["model"] for r in other if r["specimen"] == "D1"))
        self.assertTrue(all("1Hz" in r["method"] for r in other if r["model"]))
        self.assertTrue(all("10Hz" in r["method"] for r in affine.values()))

    def test_join_by_id_and_reject_ambiguity(self):
        data = anchors.read_bytes("chemdb/fchem-pcm-ma11101896/properties.tsv").splitlines()
        expected = self.packs["PMC6212961"]["rows"]
        self.assertCountEqual(anchors.claims(b"\n".join([data[0], *reversed(data[1:])]), "PMC6212961"), expected)
        for changed in [data[:-1], data + [data[1]], data + [data[-1]], data[:1] + data[2:]]:
            with self.assertRaises(ValueError):
                anchors.claims(b"\n".join(changed), "PMC6212961")

    def test_refuse_altered_inputs_before_reporting(self):
        base = "chemdb/fchem-pcm-ma11101896/"
        profile = "journeys/j-a-01-touch/ingredients.toml"
        changes = [
            ("chemdb/SEAL", b"packs\t4", b"packs\t3"),
            ("chemreg/SEAL", b"records\t5", b"records\t6"),
            ("chemreg/rights/fsri-materials.toml", b"unknown", b"licence"),
            ("chemreg/rights/fchem-pcm-ma11101896.toml", b"allowed = true", b"allowed = false"),
            ("journeys/j-a-01-touch/anchors_ccby.toml", b"fchem-pcm-ma11101896", b"fchem-pu-ijms23147904"),
            (profile, b"unconditioned", b"conditioned"),
            (profile, b'rights_source = "fsri-materials"', b'rights_source = "other"'),
            (profile, b"fchem-matrix-fsri-memory-foam-pad-2022", b"fchem-pcm-ma11101896"),
            (profile, b'synthetic = true', b'synthetic = false'),
            (base + "COMPOSITE", b"properties.tsv", b"sidecar.tsv"),
            (base + "COMPOSITE", b"wire_version\t1", b"wire_version\t2"),
            (base + "pack.bin", b"", b"x"),
            (base + "manifest.tsv", b"CC-BY-4.0", b"unknown"),
            (base + "properties.tsv", b"PUF-PCM5.0", b"PCM"),
            (base + "provenance_ext.bin", b"lab-acquisition", b"reported-event"),
            (base + "rights_ext.tsv", b"T-OPEN", b"T-FACTS"),
            (base + "sidecar.tsv", b"Measured", b"Synthetic"),
        ]
        for path, old, new in changes:
            with self.subTest(path=path, change=new):
                data = anchors.read_bytes(path)
                self.assertIn(old, data)
                altered = data.replace(old, new, 1)
                with self.assertRaises(ValueError):
                    anchors.inventory(lambda p, target=path, blob=altered: blob if p == target else anchors.read_bytes(p))

    def test_thermal_inputs_cannot_cross_history_source_or_unit(self):
        source = self.packs["PMC8235355"]
        rows = source["rows"]
        density = next(r for r in rows if r["claim"] == "claim-4")
        rest = [r for r in rows if r is not density]
        for replacements in [[], [density, density], [dict(density, unit="1")],
                             [dict(density, specimen="PW1afterL")], [dict(density, observation="obs-17")],
                             [dict(density, context="PMC8235355 Table 6; after leakage")],
                             [dict(density, method="simulated")], [dict(density, value="0")]]:
            with self.assertRaises(ValueError):
                foam.inputs(dict(source, rows=rest + replacements), "PW1")
        with self.assertRaises(ValueError):
            foam.inputs(self.packs["PMC6212961"], "PW1")

    def test_rounding_extrema_against_all_edge_intersections(self):
        # Independent polygon oracle in (k, volumetric heat capacity). Each
        # feasible segment has its product extrema at the segment endpoints.
        for label in ("P1", "PW1", "P05", "PW05"):
            values, _ = foam.inputs(self.packs["PMC8235355"], label)
            k, rho, cp, alpha = (F(values[t]) for t in ("k", "rho", "cp", "alpha"))
            ks = k - F(1, 2000), k + F(1, 2000)
            capacities = (rho - F(1, 2)) * (cp - 5), (rho + F(1, 2)) * (cp + 5)
            slopes = alpha - F(1, 2_000_000_000), alpha + F(1, 2_000_000_000)
            points = list(product(ks, capacities))
            points.extend((x, x / a) for x, a in product(ks, slopes))
            points.extend((v * a, v) for v, a in product(capacities, slopes))
            squares = [x * v for x, v in points if ks[0] <= x <= ks[1] and capacities[0] <= v <= capacities[1]
                       and slopes[0] <= x / v <= slopes[1]]
            self.assertEqual(foam.squared_bounds(values), (min(squares), max(squares)))
            with self.assertRaises(ValueError):
                foam.squared_bounds(dict(values, alpha="0.000002"))

    def test_foam_witnesses_reproduce_the_native_controls(self):
        report = foam.calculate()
        self.assertEqual(report["grants"], [])
        self.assertLess(F(report["samples"]["PW05"]["joint_squared"][1]),
                        F(report["samples"]["P05"]["joint_squared"][0]))
        expected = {"P1": ("805519/50", "43/93665000"), "PW1": ("404712/25", "11/40880000"),
                    "PW1-reversal": ("10023849/625", "9/33440000")}
        self.assertEqual(report["controls"].keys(), expected.keys())
        for label, case in report["controls"].items():
            sample = report["samples"][label.split("-")[0]]
            args = case["args"]
            self.assertEqual((args[0], len(args)), ("properties", 19))
            self.assertEqual(args[-3:], ["--temperature-domain", "298.15", "298.15"])
            digits = {}
            for i, key in enumerate(("k", "rho", "cp")):
                flag, lo, hi, kind, source = args[1 + i * 5:6 + i * 5]
                self.assertEqual((flag, lo, kind), (f"--{key}", hi, "illustrative"))
                self.assertEqual(source, f"PMC8235355/{label}/{sample['claims'][key]}")
                digits[key] = F(lo)
            k, rho, cp = digits.values()
            digits["alpha"] = k / (rho * cp)
            self.assertEqual((str(k * rho * cp), str(digits["alpha"])), expected[label])
            self.assertEqual((case["effusivity_squared"], case["alpha"]), expected[label])
            for key, scale in [("rho", 1), ("k", 1000), ("cp", F(1, 10)), ("alpha", 10**9)]:
                self.assertEqual(round(digits[key] * scale), F(sample["values"][key]) * scale)

    def test_cli_and_no_match(self):
        script = str(HERE / "inspect_anchors.py")
        result = subprocess.run([sys.executable, "-I", script, "--json", "--model-only",
                                 "--specimen", "SUPUR-1"], check=True, capture_output=True, timeout=30)
        try:
            sources = json.loads(result.stdout)["sources"]
        except json.JSONDecodeError as exc:
            self.fail(f"Invalid SUPUR-1 output at byte {exc.pos}")
        self.assertEqual(len(sources), 1)
        self.assertEqual({r["claim"] for r in sources[0]["rows"]}, {"claim-35", "claim-42"})
        missing = subprocess.run([sys.executable, "-I", script, "--json", "--property",
                                  "latent_heat_melting_dsc", "--property", "specific_heat_capacity_apparent_melting"],
                                 check=False, capture_output=True, timeout=30)
        self.assertEqual((missing.returncode, missing.stdout), (1, b""))
        self.assertIn(b"No matching", missing.stderr)


if __name__ == "__main__":
    unittest.main()
