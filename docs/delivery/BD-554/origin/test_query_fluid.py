"""Independent fluid-state checks. Pass --fchem PATH to exercise the native and research CLIs together."""

import argparse
import math
import subprocess
import sys
import unittest
from pathlib import Path

from scipy.integrate import quad

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import forecast
import query_fluid as query
from study import DomainError, read_json

# Well below, between the two critical estimates, and above the primary critical estimate.
QUERIES = {"N2": ("N#N", 150, 155, 200), "H2": ("[H][H]", 20, 25, 40)}


def replay(name, tag="primary"):
    records = query.surfaces(name)
    return forecast.model(records.get(tag, records["primary"]), method=int(tag != "hf"),
                          order=32 if tag == "quadrature_32" else 16)


def issued(name, tag="primary"):
    return read_json((HERE / "frozen" / name / "forecast.json").read_bytes())["predictions"][tag]


class Checks:
    def agrees(self, got, expected, tolerance=2e-7):
        self.assertTrue(math.isclose(got, expected, rel_tol=tolerance, abs_tol=1e-10), (got, expected))

    def thermodynamics(self, pair, result):
        t = result["T_K"]
        state = pair.state(t)
        g, liquid = result["vapor_packing"], result["liquid_packing"]
        self.assertTrue(0 < g < fluid.ETA_C < liquid < 1)
        self.assertGreater(min(state.stiffness(g), state.stiffness(liquid)), 0)
        self.assertLess(abs(result["mu_residual_kT"]), 1e-8)
        self.assertLess(abs(result["pressure_residual_Pa"]), 1e-5 * result["pressure_Pa"])
        self.agrees(state.pascals(g), result["pressure_Pa"])
        self.agrees(fluid.MOLAR * 1000 * liquid / state.volume, result["liquid_mol_L"])
        self.agrees(fluid.MOLAR * 1000 * g / state.volume, result["vapor_mol_L"])
        # Equal area in the specific-volume coordinate, outside the root solver.
        pressure = state.pressure(g)
        area, error = quad(lambda x: (state.pressure(math.exp(x)) - pressure) / math.exp(x),
                           math.log(g), math.log(liquid))
        self.assertLess(abs(area) + error, 1e-7)

        # Clapeyron using a pressure derivative. The study differentiates free energy at fixed density.
        def p(temp):
            point = pair.state(temp)
            return point.pascals(point.coexist()[0])

        dt = t * 1e-5
        dv = 0.001 * (1 / result["vapor_mol_L"] - 1 / result["liquid_mol_L"])
        self.agrees(result["heat_J_mol"], t * dv * (p(t + dt) - p(t - dt)) / (2 * dt), 3e-5)


class Equilibrium(Checks, unittest.TestCase):
    def test_phase_choices_and_issued_points(self):
        for name, (_, low, split, high) in QUERIES.items():
            for tag in ("primary", "basis", "angular", "quadrature_32", "hf"):
                pair = replay(name, tag)
                history = issued(name, tag)
                floor = 8 if name == "H2" else 30
                for t in (low, split, high):
                    with self.subTest(name=name, grid=tag, t=t):
                        result = query.evaluate(pair, pair.state(t), floor, normal=tag != "hf")
                        two = tag != "hf" and t != high and (t != split or tag != "basis")
                        if two:
                            self.assertEqual(result["state"], "liquid and vapor")
                            self.thermodynamics(pair, result["saturation"])
                        else:
                            self.assertEqual(result["state"], "single fluid")
                            self.assertIsNone(result["saturation"])
                        if tag == "hf":
                            self.assertIsNone(result["critical"])
                            self.assertIsNone(history["critical"])
                        else:
                            for key in ("critical", "normal"):
                                for field, value in history[key].items():
                                    self.agrees(result[key][field], value)

    def test_vessel_lever_rule_and_both_stable_pressure_roots(self):
        for name, t, p_v, p_l, density, n_v, n_l, x, volume in (
            # The single-phase densities are the global Gibbs minima
            # amongst the stable roots of the pressure polynomial.
            ("N2", 155, 1e6, 6e6, 10, 0.851501398664315, 21.03628823218, 0.177649602503, 0.576759493511),
            ("H2", 25, 2e5, 2e6, 8, 1.04788610349, 33.6516734481, 0.336482277024, 0.827742365392),
        ):
            pair = replay(name)
            s = pair.state(t)
            sat = query.evaluate(pair, s, 30 if name == "N2" else 8)["saturation"]
            for p, n, phase, frac in [(p_v, n_v, "vapor", 1.0), (p_l, n_l, "liquid", 0.0)]:
                state = query.sample(s, sat, query.sample_request(pressure_pa=p))
                self.assertEqual(state["phase"], phase)
                self.agrees(state["mol_L"], n, 2e-8)
                self.assertEqual(state["vapor_mole_fraction"], frac)
                back = query.sample(s, sat, query.sample_request(density_mol_l=n))
                self.assertEqual(back["phase"], phase)
                self.agrees(back["pressure_Pa"], p, 2e-8)

            result = query.sample(s, sat, query.sample_request(density_mol_l=density))
            self.assertEqual(result["phase"], "liquid and vapor")
            self.agrees(result["pressure_Pa"], sat["pressure_Pa"])
            self.agrees(result["vapor_mole_fraction"], x, 1e-9)
            self.agrees(result["vapor_volume_fraction"], volume, 1e-9)
            g, liquid = sat["vapor_mol_L"], sat["liquid_mol_L"]
            self.agrees(x / g + (1 - x) / liquid, 1 / density, 1e-10)
            self.agrees(g * volume + liquid * (1 - volume), density, 1e-10)

            # Homogeneous and split states at identical N and V.
            def helmholtz(n):
                return math.log(n) - 1 + s.free(n * s.volume / (1000 * fluid.MOLAR))

            self.assertLess(x * helmholtz(g) + (1 - x) * helmholtz(liquid), helmholtz(density))
            basis = replay(name, "basis")
            alt = basis.state(t)
            self.assertLess(alt.attraction, fluid.A_C)
            single = query.sample(alt, None, query.sample_request(density_mol_l=density))
            self.assertEqual(single["phase"], "single fluid")
            self.assertIsNone(single["vapor_mole_fraction"])
            self.assertIsNone(single["vapor_volume_fraction"])

    def test_no_arbitrary_split_at_saturation_or_packing_singularity(self):
        for x in (0, -1, "0.6", True, math.nan, math.inf):
            with self.assertRaises(DomainError):
                query.sample_request(pressure_pa=x)
            with self.assertRaises(DomainError):
                query.sample_request(density_mol_l=x)
        with self.assertRaisesRegex(DomainError, "two mechanical"):
            query.sample_request(101325, 10)
        pair = replay("N2")
        s = pair.state(155)
        sat = query.evaluate(pair, s, 30)["saturation"]
        pressure = float(sat["pressure_Pa"])  # Use the same ordinary float as a CLI request.
        for delta in (0, -1e-11, 1e-11):
            with self.assertRaisesRegex(DomainError, "pressure unresolved"):
                query.sample(s, sat, query.sample_request(pressure_pa=pressure * (1 + delta)))
        for n in (sat["vapor_mol_L"], sat["liquid_mol_L"], 1001 * fluid.MOLAR / s.volume):
            with self.assertRaises(DomainError):
                query.sample(s, sat, query.sample_request(density_mol_l=float(n)))

    def test_cli_refuses_duplicate_or_incompatible_conditions_before_reading_binary(self):
        cases = [
            ["--kelvin", "155", "--pressure-pa", "1", "--density-mol-l", "1"],
            ["--kelvin", "155", "--pressure-pa", "1", "--pressure-pa", "2"],
            ["--kelvin", "155", "--kelvin", "155"],
            ["--kelvin", "155", "--density-mol-l", "nan"],
            ["--kelvin", "155", "--pressure-pa", "-2"],
            ["--boil-pa", "1", "--kelvin", "100"],
            ["--boil-pa", "1", "--density-mol-l", "2"],
            ["--boil-pa", "1", "--pressure-pa", "1"],
            ["--boil-pa", "1", "--boil-pa", "2"],
            ["--boil-pa", "0"], ["--boil-pa", "nan"], ["--boil-pa", "inf"], [],
        ]
        for options in cases:
            with self.subTest(options=options), self.assertRaises(DomainError) as exc:
                query.run(["--fchem", str(HERE / "absent"), "N#N", *options])
            self.assertEqual(exc.exception.detail["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(exc.exception.detail["fix"])

    def test_cold_liquid_pressure_round_trip_uses_returned_density(self):
        pair = replay("N2")
        point = pair.state(68.219032077)
        sat = query.evaluate(pair, point, 30)["saturation"]
        # At this temperature a tiny packing change can dominate the pressure.
        scale = float(1000 * fluid.MOLAR / point.volume)
        for index in range(1, 13):
            density = float((sat["liquid_packing"] + index * 1e-9) * scale)
            target = float(point.pascals(density / scale))
            answer = query.sample(point, sat, query.sample_request(pressure_pa=target))
            self.assertEqual(answer["phase"], "liquid")
            self.agrees(answer["mol_L"], density, 1e-12)
            self.assertLessEqual(abs(point.pascals(answer["mol_L"] / scale) / target - 1), 2e-8)

    def test_boiling_by_pressure_and_critical_limit(self):
        pressure = 1e6
        for name, expected_t, heat, basis_t in (
            ("N2", 135.3886791245, 7810.19962135, 121.497844338),
            ("H2", 27.7623928517, 494.46345451, None),
        ):
            for tag in ("primary", "basis", "hf"):
                pair = replay(name, tag)
                floor = 8 if name == "H2" else 30
                critical = query.evaluate(pair, pair.state(300), floor)["critical"]
                status, t = query.pressure_crossing(pair, critical, pressure)
                if tag == "hf":
                    self.assertIsNone(t)
                    self.assertEqual(status, "no critical point in search")
                    continue
                pc = float(critical["pressure_Pa"])
                self.assertIsNone(query.pressure_crossing(pair, critical, pc)[1])
                if tag == "basis" and basis_t is None:
                    self.assertIsNone(t)
                    self.assertLess(pc, pressure)
                    self.assertEqual(status, "at or above critical pressure")
                    continue
                self.agrees(t, expected_t if tag == "primary" else basis_t)
                trial = query.evaluate(pair, pair.state(t), floor)
                sat = query.boiling_result(trial, pressure)
                self.assertLess(abs(sat["target_residual_Pa"]) / pressure, 1e-8)
                self.thermodynamics(pair, sat)
                if tag == "primary":
                    self.agrees(sat["heat_J_mol"], heat)
                dt = 1e-5

                def at(u):
                    return query.pressure_crossing(pair, critical, pressure * math.exp(u))[1]

                self.agrees(sat["dT_dlnP_K"], (at(dt) - at(-dt)) / (2 * dt), 5e-5)
                with self.assertRaisesRegex(DomainError, "misses saturation"):
                    query.boiling_result(trial, pressure * 1.01)

    def test_degenerate_state_is_not_a_sat_point(self):
        pair = replay("N2")
        tc = fluid.critical(pair)
        with self.assertRaisesRegex(DomainError, "critical degeneracy"):
            query.evaluate(pair, tc, 30)
        self.assertIsNone(query.evaluate(pair, pair.state(tc.t * 1.00001), 30)["saturation"])

    def test_split_and_root_are_checked_independently_of_B2(self):
        pair = replay("N2")
        s = pair.state(150)
        # The wire reader delivers ordinary JSON numbers, never NumPy scalars.
        record = dict(repulsion_cm3_mol=float(4 * s.volume / fluid.MOLAR),
                      attraction_magnitude_cm3_mol=float(s.volume * s.attraction / fluid.MOLAR),
                      B2_cm3_mol=float(s.b2 / fluid.MOLAR), Boyle_K=418.7133486400867)

        def checked(row):
            return query.checked_state(pair, 150, row, (20, 5000))

        self.agrees(checked(record).b2, s.b2)
        with self.assertRaisesRegex(DomainError, "integrals"):
            checked(dict(record, repulsion_cm3_mol=record["repulsion_cm3_mol"] + 1,
                         attraction_magnitude_cm3_mol=record["attraction_magnitude_cm3_mol"] + 1))
        for wrong in (None, 100, True, "418"):
            with self.assertRaisesRegex(DomainError, "Boyle"):
                checked(dict(record, Boyle_K=wrong))

    def test_input_bytes_and_wrong_identity_refuse(self):
        blob = (HERE / "frozen/N2/primary.cp.json").read_bytes()
        for name, key, data in (("N2", "basis", blob), ("H2", "primary", blob),
                                ("N2", "primary", blob + b" ")):
            with self.assertRaisesRegex(DomainError, "grid changed"):
                query.inputs(name, key, data)
        for invalid in (None, {}, {"schema": "fchem.cli-verb-help.v1"}, {"target": {"formula": "other"}}):
            with self.assertRaises(DomainError):
                query.query(invalid)

    def test_only_structure_and_temperature_may_be_passed_to_the_cli(self):
        for smiles, t in [("--help", "100"), ("@args", "100"), ("N#N", "nan"), ("[H][H]", "--out-receipt"),
                          ("N#N", "20\n"), ("N#N", "1e2"), ("N#N ", "20")]:
            with self.assertRaisesRegex(DomainError, "SMILES"):
                query.from_cli(HERE / "absent", smiles, t)


def native_cases(binary):
    class Native(Checks, unittest.TestCase):
        def invoke(self, smiles, t, *extra):
            return subprocess.run(
                [sys.executable, "-IB", "-Werror", HERE / "query_fluid.py", "--fchem", binary,
                 smiles, "--kelvin", str(t), *extra],
                capture_output=True, timeout=100, check=False,
            )

        def test_native_phase_query(self):
            for name, (s, low, split, high) in QUERIES.items():
                for t in (low, split, high):
                    with self.subTest(name=name, t=t):
                        output = self.invoke(s, t)
                        self.assertEqual(output.returncode, 0, output.stderr.decode())
                        self.assertEqual(output.stderr, b"")
                        data = read_json(output.stdout)
                        self.assertEqual(data["colour"], "Estimated")
                        self.assertFalse(data["admitted"] or data["writes_to_chemdb"] or data["grants"])
                        self.assertEqual(data["target"]["formula"], name)
                        self.assertEqual(data["T_K"], t)
                        self.assertIs(data["MP2_controls_disagree"], t == split)
                        self.assertEqual(data["controls"]["hf"]["state"], "single fluid")
                        self.assertEqual(data["input_sha256"], query.SHA256[name])
                        primary = data["primary"]
                        self.agrees(primary["critical"]["T_K"], issued(name)["critical"]["T_K"])
                        self.agrees(primary["normal"]["T_K"], issued(name)["normal"]["T_K"])
                        if t == high:
                            self.assertIsNone(primary["saturation"])
                        else:
                            self.thermodynamics(replay(name), primary["saturation"])

        def test_native_sample_binds_density_and_pressure_separately(self):
            rows = []
            for args, phase in [(("--pressure-pa", "1000000"), "vapor"),
                                (("--pressure-pa", "6000000"), "liquid"),
                                (("--density-mol-l", "10"), "liquid and vapor")]:
                proc = self.invoke("N#N", 155, *args)
                self.assertEqual(proc.returncode, 0, proc.stderr)
                data = read_json(proc.stdout)
                self.assertEqual(data["primary"]["sample"]["phase"], phase)
                self.assertEqual(data["controls"]["basis"]["sample"]["phase"], "single fluid")
                self.assertTrue(data["MP2_sample_disagreement"])
                self.assertFalse(data["writes_to_chemdb"] or data["grants"] or data["admitted"])
                self.assertEqual(data["colour"], "Estimated")
                rows.append(data)
            self.assertEqual(len({r["inputs_blake3"] for r in rows}), 1)
            self.assertEqual(len({r["request_sha256"] for r in rows}), 3)
            guess = rows[2]["primary"]["sample"]
            self.agrees(guess["vapor_volume_fraction"], 0.576759493511, 2e-8)
            self.agrees(guess["vapor_mole_fraction"], 0.177649602503, 2e-8)

        def test_real_boiling_roots_and_refusals(self):
            def invoke(s, *options):
                return subprocess.run(
                    [sys.executable, "-IB", "-Werror", HERE / "query_fluid.py", "--fchem", binary, s, *options],
                    capture_output=True, timeout=160, check=False,
                )

            for name, expected in (("N2", 135.3886791245), ("H2", 27.7623928517)):
                output = invoke(QUERIES[name][0], "--boil-pa", "1000000")
                self.assertEqual(output.returncode, 0, output.stderr)
                self.assertEqual(output.stderr, b"")
                answer = read_json(output.stdout)
                self.assertEqual(answer["schema"], "fchem.fluid-boiling.v1")
                self.assertFalse(answer["admitted"] or answer["grants"] or answer["writes_to_chemdb"])
                self.assertEqual(answer["input_sha256"], query.SHA256[name])
                self.assertEqual(answer["target"]["formula"], name)
                self.agrees(answer["primary"]["saturation"]["T_K"], expected)
                self.assertIsNone(answer["controls"]["hf"]["saturation"])
                self.assertEqual(answer["controls"]["basis"]["saturation"] is None, name == "H2")
                for tag, entry in [("primary", answer["primary"]), *answer["controls"].items()]:
                    sat = entry["saturation"]
                    if sat is None:
                        self.assertIsNone(entry["inputs_blake3"])
                        continue
                    self.assertLess(abs(sat["target_residual_Pa"]), 0.01)
                    self.assertGreater(sat["dT_dlnP_K"], 0)
                    self.thermodynamics(replay(name, tag), sat)
                    self.assertRegex(entry["inputs_blake3"], r"^b3:[0-9a-f]{64}$")
                    self.assertNotEqual(entry["inputs_blake3"], answer["reference_300K_inputs_blake3"])
            for options in (["--boil-pa", "1e7"], ["--boil-pa", "1", "--kelvin", "100"]):
                output = invoke("N#N", *options)
                self.assertEqual(output.returncode, 2)
                self.assertEqual(output.stdout, b"")
                self.assertEqual(read_json(output.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")

        def test_bad_request_or_unresolved_phase(self):
            for s, t in [("NN", 150), ("[2H][2H]", 20), ("N#N", 19), ("N#N", issued("N2")["critical"]["T_K"])]:
                output = self.invoke(s, t)
                self.assertEqual(output.returncode, 2, output.stderr)
                self.assertEqual(output.stdout, b"")
                error = read_json(output.stderr)
                self.assertEqual(error["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertTrue(error["fix"])
                self.assertIs(error["admitted"], False)

    return Native


if __name__ == "__main__":
    cli = argparse.ArgumentParser(add_help=False, allow_abbrev=False)
    cli.add_argument("--fchem", type=Path, help="run additional checks through this staged executable")
    options, remaining = cli.parse_known_args()
    if options.fchem is not None:
        Native = native_cases(options.fchem.resolve(strict=True))
    unittest.main(argv=[__file__, *remaining], verbosity=2)
