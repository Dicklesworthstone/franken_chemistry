"""Check direct full-face force and bulk-density calculations on one coupon."""
from fractions import Fraction as F
from hashlib import sha256
from itertools import combinations, product
import json
from math import lcm
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
SAMPLE = HERE / "foam-firmness.toml"
PROGRAM = HERE / "firmness.py"
RAW = SAMPLE.read_bytes()
MODULE = runpy.run_path(str(PROGRAM))
analyze, Refused = MODULE["analyze"], MODULE["Refused"]
BANDS = ("2.02", "2.12", "3.03", "3.18")


def record(**updates):
    data = tomllib.loads(RAW.decode())
    assert updates.keys() <= data.keys()
    data.update(updates)
    return "".join(f"{k} = {json.dumps(v)}\n" for k, v in data.items()).encode()


def determinant(a, b, c):
    return (a[0] * (b[1]*c[2] - b[2]*c[1]) - a[1] * (b[0]*c[2] - b[2]*c[0])
            + a[2] * (b[0]*c[1] - b[1]*c[0]))


def vertex_areas(values, bands, stress):
    """Independent coordinates (gain, force offset in true N, area) instead of zero and inverse scale."""
    area, _, _, gain, zero, *loads = values
    planes = [(1, 0, 0, gain[1]), (-1, 0, 0, -gain[0]),
              (-zero[1], 1, 0, 0), (zero[0], -1, 0, 0),
              (0, 0, 1, area[1]), (0, 0, -1, -area[0])]
    for (a, b), (low, high) in zip(loads, bands, strict=True):
        if stress:
            planes.extend([(1000*a, -1000, -high, 0), (-1000*b, 1000, low, 0)])
        else:
            planes.extend([(a, -1, 0, high), (-b, 1, 0, -low)])
    rows = []
    for plane in planes:
        scale = lcm(*(n.denominator for n in plane))
        rows.append(tuple(int(n * scale) for n in plane))
    feasible = []
    for triple in combinations(rows, 3):
        x, y, z, rhs = zip(*triple)
        d = determinant(x, y, z)
        if not d:
            continue
        g = determinant(rhs, y, z)
        offset = determinant(x, rhs, z)
        face = determinant(x, y, rhs)
        if all((a*g + b*offset + c*face - limit*d)*d <= 0 for a, b, c, limit in rows):
            feasible.append(F(face, d))
    return (min(feasible), max(feasible)) if feasible else None


class Firmness(unittest.TestCase):
    def test_original_area_joins_the_windows_to_the_density(self):
        result = analyze(RAW, stress_kpa=BANDS, max_density_kg_m3="20")
        self.assertEqual(result["input_sha256"], sha256(RAW).hexdigest())
        self.assertEqual(result["inputs"], tomllib.loads(RAW.decode()))
        self.assertEqual(result["density_kg_m3"], (F(400, 21), F(400, 19)))
        a, b = result["samples"]
        self.assertEqual((a["force_N"], b["force_N"]), ((20, 20), (30, 30)))
        self.assertEqual(a["engineering_stress_kPa"], (F(40, 21), F(40, 19)))
        self.assertEqual(b["engineering_stress_kPa"], (F(20, 7), F(60, 19)))
        joint = result["comparison"]
        for flag in (a["against_window"], b["against_window"], joint["density_alone"]):
            self.assertEqual(flag, "unresolved")
        self.assertEqual(joint["decision"], "outside")
        self.assertEqual(joint["before_density_limit"]["density_kg_m3"], (F("20.2"), F(400, 19)))
        self.assertEqual(joint["before_density_limit"]["area_mm2"], (9500, F(1000000, 101)))
        self.assertEqual(joint["minimum_area_for_density_mm2"], 10000)
        for ceiling in ("20.2", "21", None):
            report = analyze(RAW, stress_kpa=BANDS, max_density_kg_m3=ceiling)
            self.assertEqual(report["comparison"]["decision"], "unresolved")

    def test_each_counter_can_bind_on_its_own(self):
        raw = record(area_mm2=["10000", "10000"])
        answer = analyze(raw)
        self.assertEqual(answer["density_kg_m3"], (20, 20))
        self.assertEqual([s["engineering_stress_kPa"] for s in answer["samples"]], [(2, 2), (3, 3)])
        self.assertNotIn("comparison", answer)
        for flags, cap, expected in [
            (("19", "21", "29", "31"), "21", "inside"),
            (("21", "22", "29", "31"), "21", "outside"),
            (("19", "21", "31", "32"), "21", "outside"),
            (("19", "21", "29", "31"), "19.999999999999", "outside"),
            (("20", "21", "29", "31"), "21", "unresolved"),
            (("19", "20", "30", "30"), "21", "unresolved"),
            (None, "20", "unresolved"), (None, "21", "inside"), (None, "19", "outside")]:
            result = analyze(raw, force_n=flags, max_density_kg_m3=cap)
            self.assertEqual(result["comparison"]["decision"], expected)
            self.assertEqual((result["claim_class"], result["product_verdict"]), ("Estimated", "Indeterminate"))
            self.assertFalse(result["source_documents_verified"] or result["admitted"] or result["grants"])

    def test_calibration_cannot_change_between_readings(self):
        for raw in (record(gain=["0.9", "1.1"]), record(unloaded_N=["-1.8", "2.2"])):
            result = analyze(raw, force_n=("21", "23", "26", "29"))
            self.assertTrue(all(s["against_window"] == "unresolved" for s in result["samples"]))
            self.assertIsNone(result["comparison"]["before_density_limit"])
            self.assertEqual(result["comparison"]["decision"], "outside")
        raw = record(unloaded_N=["-2", "-2"], at_25_N=["-2", "-2"], at_40_N=["-1.3", "-1.3"])
        loads = analyze(raw, force_n=("0", "0", "0.7", "0.7"))
        self.assertEqual(loads["comparison"]["decision"], "unresolved")
        self.assertEqual(loads["samples"][1]["force_N"], (F("0.7"), F("0.7")))

    def test_both_units_against_vertices_and_all_raw_corners(self):
        rng = Random(380302)
        populations = {True: 0, False: 0}
        names = ("area_mm2", "height_mm", "mass_g", "gain", "unloaded_N", "at_25_N", "at_40_N")

        def pair(lo, hi, divisor=1):
            return tuple(sorted(F(rng.randint(lo, hi), divisor) for _ in range(2)))

        for i in range(384):
            stress = i % 2 == 0
            values = (pair(8000, 12000), pair(15, 25), pair(3, 6), pair(8, 12, 10),
                      pair(-3, 3, 2), pair(16, 24), pair(24, 36))
            divisor = 10 if stress else 1
            bands = (pair(13, 29, divisor), pair(21, 39, divisor))
            inputs = dict(zip(names, values, strict=True))
            density, samples = MODULE["readings"](inputs)
            cap = F(rng.randint(9, 35))
            got = MODULE["compare"](inputs, density, samples, bands, stress, cap)
            support = got["before_density_limit"]
            areas = vertex_areas(values, bands, stress)
            self.assertEqual(support and support["area_mm2"], areas, (i, inputs, bands))
            # Independent extrema for the three unconditioned readings.
            corners = []
            for a, h, m, g, z, first, second in product(*values):
                scale = 1000*g/a if stress else g
                corners.append((10**6*m/(a*h), (first-z)*scale, (second-z)*scale))
            limits = [(min(s), max(s)) for s in zip(*corners)]
            key = "engineering_stress_kPa" if stress else "force_N"
            self.assertEqual(limits, [density, samples[0][key], samples[1][key]])
            if areas is None:
                self.assertEqual(got["decision"], "outside")
                continue
            populations[stress] += 1
            _, heights, masses, *_ = values
            rhos = [10**6*m/(a*h) for m, a, h in product(masses, areas, heights)]
            self.assertEqual(support["density_kg_m3"], (min(rhos), max(rhos)))
            inside = max(r[0] for r in corners) < cap and all(
                low < caps[0] and caps[1] < high for caps, (low, high) in zip(limits[1:], bands, strict=True))
            expected = "inside" if inside else "outside" if min(rhos) > cap else "unresolved"
            self.assertEqual(got["decision"], expected)
            example = support["minimum_density_example"]
            for name, (low, high) in inputs.items():
                self.assertTrue(low <= example[name] <= high)
            a, h, m, g, z, first, second = (example[k] for k in names)
            self.assertEqual(10**6*m/(a*h), example["density_kg_m3"])
            self.assertEqual(example["density_kg_m3"], min(rhos))
            for load, (low, high) in zip((first, second), bands, strict=True):
                corrected = (load - z) * g
                self.assertTrue(low <= (1000*corrected/a if stress else corrected) <= high)
        for n in populations.values():
            self.assertTrue(20 < n < 180)

    def test_bad_units_sources_and_conventions_are_not_guessed(self):
        strings = (b"", b"\xff", RAW + b'x = 17', RAW + b'gain = ["1", "2"]', RAW + b" " * 16384,
                   RAW.replace(b"at_40_N", b"at_40_kPa"), RAW.replace(b"height_mm", b"height_m"),
                   RAW.replace(b"at_25_N", b"at_26_N"), b"x = " + b"[" * 3000 + b"]" * 3000)
        fields = (dict(specimen="  "), dict(conditioning=""), dict(method="\n"), dict(state=[]),
                  dict(origin="validated"), dict(protocol="indentation"), dict(force_source=""), dict(gain=[1, 1]),
                  dict(geometry_source=""), dict(area_mm2=["0", "2"]), dict(height_mm=["2", "1"]),
                  dict(mass_g=["-3", "2"]), dict(gain=["0", "0"]), dict(loading_mm_s="0"),
                  dict(unloaded_N=["19", "21"]), dict(at_25_N=["1"]), dict(at_40_N=["0.1", "0.5"]),
                  dict(gain=["NaN", "3"]), dict(dwell_s="-1"), dict(RH_percent="100.1"),
                  dict(temperature_K="0"), dict(at_40_N=["1e10", "2e10"]), dict(mass_g="45"),
                  dict(at_25_N=["1", "3.0000000000001"]), dict(at_40_N=["0", "0"]))
        for raw in (*strings, *(record(**changes) for changes in fields)):
            with self.assertRaises(Refused) as error:
                analyze(raw)
            self.assertIn(error.exception.code, ("FCHEM-ID-MISSING-AXIS", "FCHEM-IO-ANALYTICAL-CONVENTION"))
            self.assertTrue(error.exception.fix)
        for flags in (dict(stress_kpa=BANDS, force_n=BANDS), dict(force_n=["0", "1"]),
                      dict(force_n=("21", "19", "25", "35")), dict(max_density_kg_m3="0"),
                      dict(stress_kpa=("-2", "3", "4", "7"))):
            with self.assertRaises(Refused):
                analyze(RAW, **flags)

    def command(self, *args, data=RAW):
        return subprocess.run([sys.executable, "-IB", str(PROGRAM), *args], input=data, capture_output=True, timeout=20)

    def test_invalid_limits_leave_the_coupon_unread(self):
        for options, reason in (
            (("--max-density-kg-m3", "0"), "positive maximum density"),
            (("--force-n", "21", "20", "35", "40"), "Reversed bounds"),
            (("--stress-kpa", "2", "2.1", "NaN", "3.2"), "40% window"),
        ):
            with self.subTest(options=options):
                run = self.command("-", *options, "--json", data=b"pending measurement")
                self.assertEqual((run.returncode, run.stderr), (2, b""))
                failure = json.loads(run.stdout)
                self.assertIn(reason, failure["reason"])
                self.assertIsNone(failure["input_sha256"])
                self.assertEqual(failure["claim_class"], "Refused")

    def test_pipe_matches_file_and_keeps_the_digest_and_exact_values(self):
        args = ("--stress-kpa", *BANDS, "--max-density-kg-m3", "20")
        pipe = self.command("-", *args, "--json")
        regular = self.command(str(SAMPLE), *args, "--json")
        for run in (pipe, regular):
            self.assertEqual((run.returncode, run.stderr), (0, b""))
        self.assertEqual(pipe.stdout, regular.stdout)
        result = json.loads(pipe.stdout)
        self.assertEqual(result["input_sha256"], sha256(RAW).hexdigest())
        self.assertEqual(result["comparison"]["before_density_limit"]["density_kg_m3"], ["101/5", "400/19"])
        shown = self.command("-", *args)
        self.assertEqual(shown.returncode, 0)
        self.assertIn(b"20.2000 to 21.0527", shown.stdout)
        self.assertIn(b"at least 10000", shown.stdout)
        self.assertIn(b"1000000/101", shown.stdout)
        self.assertIn(b"outside", shown.stdout)
        self.assertIn(b"Indeterminate", shown.stdout)
        self.assertIn(b"40%", self.command("--help").stdout)

    def test_bad_invocations_refuse_with_a_remedy_and_no_calculation(self):
        for args in (("--force-n", *BANDS, "--force-n", *BANDS),
                     ("--force-n", *BANDS, "--stress-kpa", *BANDS),
                     ("--stress-k", *BANDS), ("--stress-kpa", "20"),
                     ("--max-density-kg-m3", "20", "--max-density-kg-m3", "20")):
            run = self.command("-", *args, "--json")
            self.assertEqual(run.returncode, 2)
            failure = json.loads(run.stdout)
            self.assertEqual(failure["claim_class"], "Refused")
            self.assertFalse(failure["admitted"] or failure["grants"])
            self.assertTrue(failure["next_actions"])
            self.assertNotIn("samples", failure)
        bad = self.command("-", "--json", data=b"not-toml")
        self.assertEqual(json.loads(bad.stdout)["input_sha256"], sha256(b"not-toml").hexdigest())
        self.assertIsNone(json.loads(self.command("-", "--json", data=b"x"*16385).stdout)["input_sha256"])
        directory = self.command(str(HERE))
        self.assertEqual((directory.returncode, directory.stdout), (2, b""))
        self.assertIn(b"FCHEM-", directory.stderr)


if __name__ == "__main__":
    unittest.main()
