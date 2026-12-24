"""The contact reader must work from positions and electrical readings without event labels."""
from fractions import Fraction
import hashlib
from itertools import product
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

D = Path(__file__).resolve().parent/"actuation"
tool = D/"contact_trace.py"
contact = runpy.run_path(str(tool))


def trace():
    # Quiet at first compression, then still inside a 6 nm range, then clear.
    # The second compression starts after the rail went to zero.
    gaps = [12, -4, 0, 3, 11, 12, -2, 9, 13]
    return dict(schema="quiet.contact.v1", columns=contact["COLUMNS"], source="synthetic",
                positive_gap="separated", force_kind="signed_normal", specimen="toy", mounting="one",
                state="fresh", protocol="demonstrate a late hit", speed_source="test bound",
                range_source="toy law", uncertainty_source="exact knots", speed_mm_s=2,
                mount_nm=12, range_nm=[6, 6], receiver_mass_mg=[1000, 1000], spring_mN_m=[800000, 800000],
                end_velocity_um_s=0, energy_limit_pJ=40000, force_floor_uN=10,
                cutoff_us=20, shutdown_us=40, zero_rail_us=50,
                absolute_bounds={k: 0 for k in contact["ERRORS"]},
                samples=[[i*10, 12-g, 0, g, 10 if i == 1 else 0, -2*i, 5 if i < 5 else 0]
                         for i, g in enumerate(gaps)])


def analyze(doc):
    return contact["analyze"](json.dumps(doc).encode())


class Contact(unittest.TestCase):
    def test_late_hit_after_actual_removal_and_separate_escape(self):
        res = analyze(trace())
        self.assertEqual((res["status"], res["admitted"], res["grants"]), ("Estimated", False, []))
        self.assertEqual(res["compression"]["witnesses_us"], [10, 60])
        self.assertEqual(res["opening_witnesses_us"], [30, 70])
        self.assertEqual(res["escape_witnesses_us"], [40, 70])
        self.assertEqual(res["quiet_without_departure_us"], 10)
        self.assertEqual(res["quiet_inside_range_us"], 30)
        self.assertEqual(res["idle"]["new_compression_after_open_us"], 60)
        self.assertEqual(res["idle"]["clearance"], "nonpositive")
        self.assertEqual(res["idle_sampled_terminal_nC"], [-16, -10])
        self.assertEqual(res["end_terminal_nC"], [-16, -16])

    def test_zero_or_negative_force_does_not_override_the_gap(self):
        doc = trace()
        before = analyze(doc)
        for row in doc["samples"]:
            row[4] = -110
        after = analyze(doc)
        self.assertIsNone(after["quiet_inside_range_us"])
        self.assertIsNone(after["quiet_without_departure_us"])
        for key in ("compression", "opening_witnesses_us", "escape_witnesses_us", "idle"):
            self.assertEqual(after[key], before[key])
        doc["force_kind"] = "compressive_only"
        self.refusal(doc, "EXTRACT")

    def test_visible_pressure_and_kept_contact_do_not_prove_a_new_hit(self):
        doc = trace()
        for row in doc["samples"][1:]:
            row[1], row[3], row[4] = 14, -2, 100
        result = analyze(doc)
        self.assertEqual(result["compression"]["distinct_with_opening_at_least"], 1)
        self.assertIsNone(result["idle"]["new_compression_after_open_us"])
        self.assertEqual(result["escape_witnesses_us"], [])

    def test_interval_support_is_exact_against_all_cones(self):
        # Compare the claimed open interiors with all original cones, not
        # with the implementation's tightened node values. Half-step probes
        # avoid endpoints at which strict contact must be handled separately.
        times = [0, 2, 5, 6]
        for vals in product((-2, 0, 2), repeat=4):
            low, high = [x-1 for x in vals], [x+1 for x in vals]
            a, b = low[:], high[:]
            contact["gap"]["tighten"](times, a, b, 2)
            for inner, values in ((True, b), (False, a)):
                runs = contact["excursions"](times, values, 2, forced=inner)
                spans = [(Fraction(x), Fraction(y)) for x, y in runs]
                for j in range(1, 24, 2):
                    t = Fraction(j, 4)
                    top = min(v+2*abs(t-u) for v, u in zip(high, times, strict=True))
                    bottom = max(v-2*abs(t-u) for v, u in zip(low, times, strict=True))
                    self.assertEqual(any(x < t < y for x, y in spans), (top if inner else bottom) < 0,
                                     (t, vals, inner, spans))

    def test_tangency_and_subsample_contacts(self):
        runs = contact["excursions"]
        self.assertEqual(runs([0, 2], [-1, -1], 1, forced=True), [["0", "1"], ["1", "2"]])
        self.assertEqual(runs([0, 2], [1, 1], 1, forced=False), [])
        self.assertEqual(runs([0, 2], [1, 1], 3, forced=False), [["1/3", "5/3"]])
        self.assertEqual(runs([0, 1, 2], [-1, 0, -1], 1, forced=False), [["0", "1"], ["1", "2"]])
        self.assertEqual(runs([0, 1, 2], [-1, -1, -1], 1, forced=True), [["0", "2"]])

    def test_restart_is_not_needed_to_read_the_shutoff_wave(self):
        saved = json.loads((D/"restcurves.json").read_bytes())["waves"]["reference"]
        for kind in ("biased", "neutral"):
            doc = contact["example"](kind)
            report = analyze(doc)
            wave = saved[kind]
            self.assertEqual(len(doc["samples"]), 601)
            for j, name, scale in ((2, "load_mm", 10**6), (3, "gap_um", 1000), (4, "force_N", 10**6),
                                   (6, "rail_V", 1000)):
                for row, expected in zip(doc["samples"], wave[name], strict=True):
                    self.assertAlmostEqual(row[j], expected*scale, delta=1.01)
            self.assertIsNotNone(report["quiet_inside_range_us"])
            self.assertIsNone(report["idle"]["new_compression_after_open_us"])
            if kind == "biased":
                witness = report["after_request"]["new_compression_after_open_us"]
                true_hit = 100000+wave["hits_ms"][0]*1000
                self.assertTrue(true_hit <= witness < true_hit+500)
                self.assertLess(witness, doc["zero_rail_us"])
                self.assertEqual(report["receiver"]["result"], "exceeds")
                self.assertEqual(report["idle"]["clearance"], "nonpositive")
            else:
                self.assertEqual(wave["hits_ms"], [])
                self.assertIsNone(report["after_request"]["new_compression_after_open_us"])
                self.assertEqual(report["receiver"]["result"], "within")
                self.assertEqual(report["idle"]["interaction_clearance"], "outside")
                actual = json.loads((D/"zero.json").read_bytes())["Q52"]["groups"]["reference"][2]
                low, high = report["idle"]["minimum_gap_nm"]
                self.assertLessEqual(low, 1000*actual["min_idle_gap_um"])
                self.assertGreaterEqual(high, 1000*actual["min_idle_gap_um"])

    def test_external_errors_and_range_uncertainty_survive(self):
        doc = trace()
        doc.update(source="external", range_nm=[4, 40], absolute_bounds={k: 1 for k in contact["ERRORS"]})
        doc["samples"][6][1], doc["samples"][6][3] = 16, -4
        result = analyze(doc)
        self.assertEqual(result["source"], "external")
        self.assertFalse(result["admitted"])
        self.assertEqual(result["escape_witnesses_us"], [])
        self.assertEqual(result["receiver"]["result"], "within")

    def test_single_mount_cannot_change_between_samples(self):
        doc = trace()
        doc["absolute_bounds"]["mount_nm"] = 3
        for row in doc["samples"]:
            row[1] += 1
        self.assertEqual(analyze(doc)["mount_nm"], [13, 13])
        doc["absolute_bounds"]["time_us"] = 2
        doc["samples"][0][1] -= 2
        self.refusal(doc, "EXTRACT")

    def test_kinetic_energy_can_fail_with_zero_end_position(self):
        doc = trace()
        doc["end_velocity_um_s"] = -10000
        motion = analyze(doc)["receiver"]
        self.assertEqual(motion["energy_pJ"], [50000, 50000])
        self.assertAlmostEqual(motion["equivalent_amplitude_nm"][0], 1.e7/(800000**.5))
        self.assertEqual(motion["result"], "exceeds")
        doc["energy_limit_pJ"] = 50000
        self.assertEqual(analyze(doc)["receiver"]["result"], "within")
        doc["absolute_bounds"]["end_velocity_um_s"] = 1
        self.assertEqual(analyze(doc)["receiver"]["result"], "unresolved")

    def test_spring_energy_and_common_translation_of_two_positions(self):
        doc = trace()
        original = analyze(doc)
        for row in doc["samples"]:
            row[1] -= 10000
            row[2] -= 10000
        result = analyze(doc)
        self.assertEqual(result["compression"], original["compression"])
        self.assertEqual(result["receiver"]["energy_pJ"], [40000, 40000])
        self.assertEqual(result["receiver"]["equivalent_amplitude_nm"], [10000, 10000])

    def refusal(self, doc, key):
        with self.assertRaises(contact["Refused"]) as caught:
            analyze(doc)
        res = caught.exception.result
        self.assertEqual(res["code"], contact["cycle"][key])
        self.assertTrue(res["next"])
        self.assertEqual((res["admitted"], res["grants"]), (False, []))

    def test_scope_clock_uncertainty_and_identity(self):
        doc = trace()
        for change in (dict(source="external"), dict(range_source=""), dict(uncertainty_source="")):
            self.refusal(doc | change, "UNCERTAIN")
        for change in (dict(columns=doc["columns"][::-1]), dict(positive_gap="closed"), dict(claim="verified"),
                       dict(source="generated"), dict(samples=doc["samples"][::-1])):
            self.refusal(doc | change, "CONVENTION")
        for change in (dict(cutoff_us=11), dict(shutdown_us=70), dict(zero_rail_us=80), dict(speed_mm_s=1)):
            self.refusal(doc | change, "EXTRACT")
        for change in (dict(receiver_mass_mg=[0, 0]), dict(end_velocity_um_s=False), dict(range_nm=[5, 4])):
            self.refusal(doc | change, "BOX")
        doc["samples"][5][-1] = 1
        self.refusal(doc, "EXTRACT")

    def test_cli_stdin_duplicate_and_malformed(self):
        def call(raw):
            return subprocess.run([sys.executable, "-IB", "-Werror", str(tool), "-"], input=raw,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30, check=False)
        raw = json.dumps(trace()).encode()
        passed = call(raw)
        self.assertEqual((passed.returncode, passed.stderr), (0, b""))
        self.assertEqual(json.loads(passed.stdout)["input_sha256"], hashlib.sha256(raw).hexdigest())
        for invalid in (b'{"source":"external",'+raw[1:], b"[", b"\xff", b" "*4194305):
            failed = call(invalid)
            self.assertEqual((failed.returncode, failed.stdout), (2, b""))
            self.assertEqual(json.loads(failed.stderr)["status"], "Refused")


power = runpy.run_path(str(D/"power_trace.py"))


class Power(unittest.TestCase):
    def setUp(self):
        self.doc = power["example"]("matched")

    def result(self):
        return power["analyze"](json.dumps(self.doc).encode())

    def refusal(self, code):
        with self.assertRaises(power["Refused"]) as exc:
            self.result()
        error = exc.exception.result
        self.assertEqual(error["code"], power["cycle"][code])
        self.assertTrue(error["next"])
        self.assertEqual((error["admitted"], error["grants"]), (False, []))

    def test_analytic_metered_and_repriced_energy_are_distinct(self):
        r = self.result()
        self.assertEqual((r["status"], r["source"], r["grants"], r["admitted"]), ("Estimated", "synthetic", [], False))
        for name, cost, returned in [("polar", 30, 10), ("ordinary", 50, 50)]:
            for key, value in [("source_net_pJ", cost), ("driver_heat_pJ", returned), ("film_gross_pJ", cost),
                               ("film_returned_pJ", returned), ("pad_heat_pJ", cost-returned),
                               ("common_film_net_pJ", cost-returned), ("receiver_work_pJ", 0)]:
                self.assertEqual(r[name][key], [str(value*10**6)]*2)
            self.assertEqual(r[name]["unassigned_transfer_nC"], ["0", "0"])
            self.assertEqual(r[name]["compression_us"], ["20000"]*2)
        self.assertEqual(r["comparison"]["modeled"]["possible_equal_cost_fraction"], ["1/2"]*2)
        before = r["comparison"]["metered_ordinary_minus_polar_pJ"]
        self.assertEqual(before, ["20000000"]*2)
        self.doc["polar"]["overhead_pJ"] = [10000000]*2
        changed = self.result()["comparison"]
        self.assertEqual(changed["modeled"]["possible_equal_cost_fraction"], ["1/4"]*2)
        self.assertEqual(changed["metered_ordinary_minus_polar_pJ"], before)

    def test_two_interior_sign_changes_with_exact_arithmetic(self):
        # (t-1/4)(t-3/4)*16 over 3 µs. A crossing inside a single
        # integration segment matters even when both end powers are positive.
        result = power["port"]([(0, -1, -3), (3, 3, 1)], 0, 0, 0)
        self.assertEqual(result["gross"], [Fraction(2, 1000)]*2)
        self.assertEqual(result["returned"], [Fraction(1, 1000)]*2)
        self.assertEqual(result["net"], [Fraction(1, 1000)]*2)
        self.assertEqual(result["charge_nC"], Fraction(-3, 1000))

    def test_all_port_error_corners_inside_enclosures(self):
        measured = power["port"]([(0, 27, -3), (9, -12, 8)], 2, 1, 0)
        for a, b, c, d in product([-1, 1], repeat=4):
            trial = power["port"]([(0, 27+2*a, -3+b), (9, -12+2*c, 8+d)], 0, 0, 0)
            for name in ("gross", "returned", "net"):
                lo, hi = measured[name]
                self.assertLessEqual(lo, trial[name][0])
                self.assertGreaterEqual(hi, trial[name][1])

    def test_shared_film_input_prevents_two_individually_plausible_answers(self):
        run = self.doc["polar"]
        run["absolute_bounds"]["film_pJ"] = 2
        run["pad_storage_pJ"] = [1, 1]
        # One ledger now needs 20000001 pJ and the other 19999999 pJ.
        run["driver_storage_pJ"] = [1, 1]
        self.refusal("EXTRACT")
        run["driver_storage_pJ"] = [-1, -1]
        result = self.result()
        self.assertEqual(result["polar"]["common_film_net_pJ"], ["20000001"]*2)
        self.assertFalse(result["comparison"]["matched"])
        self.doc["storage_tolerance_pJ"] = 1
        self.assertTrue(self.result()["comparison"]["matched"])

    def test_extra_heat_or_inverted_meter_cannot_create_energy(self):
        run = self.doc["polar"]
        run["samples"][4][5] += 1
        self.refusal("EXTRACT")
        run["samples"][4][5] -= 1
        for row in run["samples"]:
            row[3] *= -1
        self.refusal("EXTRACT")

    def test_force_during_motion_has_the_receiver_sign(self):
        a = [[0, 0, 0, 0, 30], [1, 0, 1000, 0, -10], [2, 0, 0, 0, -30]]
        self.assertEqual(power["mechanical"](a, 0, 0, 0), [30, 30])
        self.assertEqual(power["mechanical"](list(reversed(a)), 0, 0, 0), [-30, -30])
        self.assertEqual(power["mechanical"](a, 2, 1, 3), [Fraction(24872, 1000), Fraction(35128, 1000)])

    def test_common_efficiency_interval_and_exposed_q59(self):
        cross = power["crossing"]
        source = json.loads((D/"match.json").read_text(), parse_float=Fraction)["Q59"]["rows"][2]
        a, b = (source["ordinary"][key]-source["polar"][key] for key in ("gross_W", "returned_W"))
        low, high = cross([a]*2, [b]*2)
        self.assertLess(Fraction(584, 1000), low)
        self.assertLess(high, Fraction(585, 1000))
        self.assertEqual(low, high)
        self.assertAlmostEqual(low, source["crossover"], delta=Fraction(1, 10**10))
        self.assertIsNone(cross([1, 1], [0, 0]))
        self.assertEqual(cross([0, 0], [0, 0]), [0, 1])
        self.assertEqual(cross([-2, -1], [-5, -4]), [Fraction(1, 5), Fraction(1, 2)])
        self.assertEqual(cross([1, 2], [-1, 1]), [1, 1])
        self.assertEqual(cross([-1, 0], [1, 1]), [0, 0])

    def test_forward_conversion_and_idle_overhead_can_reverse_the_choice(self):
        self.doc["polar"]["forward_ppm"] = [500000, 750000]
        c = self.result()["comparison"]["modeled"]
        self.assertEqual(c["possible_equal_cost_fraction"], ["0", "1/4"])
        self.doc["polar"]["overhead_pJ"] = [20000000]*2
        self.assertIsNone(self.result()["comparison"]["modeled"]["possible_equal_cost_fraction"])

    def test_stroke_duration_and_return_eligibility(self):
        for name, change, reason in [
                ("ordinary", lambda r: r.update(start_velocity_um_s=10000), "initial state"),
                ("polar", lambda r: r["contact"].update(end_velocity_um_s=-10000), "receiver return"),
                ("ordinary", lambda r: r["contact"].update(speed_mm_s=11), "compression_us unresolved"),
                ("polar", lambda r: r["absolute_bounds"].update(peak_underread_nm=501), "peak_travel_nm unresolved")]:
            self.doc = power["example"]("matched")
            change(self.doc[name])
            comparison = self.result()["comparison"]
            self.assertFalse(comparison["matched"])
            self.assertIsNone(comparison["modeled"])
            self.assertIn(reason, " ".join(comparison["reasons"]))
        self.doc = power["example"]("mismatch")
        self.assertEqual(self.result()["comparison"]["reasons"], ["peak_travel_nm mismatch"])

    def test_identity_missing_error_and_force_type(self):
        other = self.doc["ordinary"]
        for k, value in (("mounting", "a different arm"), ("protocol", "faster"), ("specimen", "polar control")):
            old = other["contact"][k]
            other["contact"][k] = value
            self.refusal("CONVENTION")
            other["contact"][k] = old
        other["samples"][2][0] += 1
        self.refusal("CONVENTION")
        other["samples"][2][0] -= 1
        other["contact"]["force_kind"] = "compressive_only"
        self.refusal("EXTRACT")
        other["contact"]["force_kind"] = "signed_normal"
        other["forward_ppm"] = [0, 900000]
        self.refusal("BOX")
        del other["absolute_bounds"]["pad_heat_pJ"]
        self.refusal("UNCERTAIN")

    def test_raw_cli_and_invalid_claim(self):
        def call(payload):
            return subprocess.run([sys.executable, "-IB", "-Werror", str(D/"power_trace.py"), "-"],
                                  input=payload, capture_output=True, timeout=30, check=False)
        payload = json.dumps(self.doc).encode()
        tested = call(payload)
        self.assertEqual(tested.returncode, 0, tested.stderr)
        self.assertEqual(self.result(), json.loads(tested.stdout))
        wrong = call(b'{"grants":["product"],'+payload[1:])
        self.assertEqual(wrong.returncode, 2)
        self.assertEqual(json.loads(wrong.stderr)["status"], "Refused")


film = runpy.run_path(str(D/"film_sweep.py"))


class Film(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.records = {k: json.dumps(film["example"](k)).encode() for k in ("aligned", "reversed", "shunt")}
        cls.answers = {k: film["analyze"](raw) for k, raw in cls.records.items()}

    def setUp(self):
        self.doc = json.loads(self.records["reversed"])
        self.loops = self.doc["frequencies"][1]["loops"]

    def result(self):
        return film["analyze"](json.dumps(self.doc).encode())

    def refusal(self, key):
        with self.assertRaises(film["Refused"]) as caught:
            self.result()
        result = caught.exception.result
        self.assertEqual(result["code"], film["cycle"][key])
        self.assertTrue(result["next"])
        self.assertEqual((result["admitted"], result["grants"]), (False, []))

    def test_peak_phase_and_sign_convention(self):
        # exp(+iwt) gives a negative sine from a positive imaginary coefficient.
        self.assertAlmostEqual(film["harmonic"]([6., -1., 0., 7.]), 3+4j, places=13)
        self.assertEqual(film["harmonic"]([200.]*16), 0j)
        self.assertAlmostEqual(film["harmonic"]([0., 1., 0., -1.]), -1j, places=13)

    def test_independent_loss_reader_and_published_coefficients(self):
        old = json.loads((D/"synthetic_film.json").read_bytes())
        row = self.answers["reversed"]["results"][1]
        coef = row["coefficients"]
        self.assertEqual(row["loss"], film["loss"]["solve"](coef))
        for name, ref in old["values"].items():
            for x, y, err in zip(coef["values"][name], ref, coef["absolute_bounds"][name], strict=True):
                self.assertAlmostEqual(x, y, delta=err)
        self.assertTrue(row["controls_consistent"])
        for name in ("free_m_V", "free_F_m", "isolated_Pa", "shunted_Pa"):
            self.assertTrue(row["tests"][name]["overlaps"])
            self.assertTrue(row["tests"][name]["boundary_includes_zero"])

    def test_frequency_discrimination_does_not_identify_the_structure(self):
        for ans in self.answers.values():
            self.assertEqual((ans["status"], ans["admitted"], ans["grants"]), ("Estimated", False, []))
            self.assertTrue(ans["controls_consistent"])
        aligned = self.answers["aligned"]["results"][1]["loss"]
        self.assertEqual(aligned["passive_residual"][0], 0.)
        for name in ("shunt", "reversed"):
            lo, hi = self.answers[name]["results"][1]["loss"]["passive_residual"]
            self.assertTrue(lo <= .36 <= hi and hi-lo < .02)
        mixed = self.answers["reversed"]["hypotheses"]
        lo, hi = mixed["constant_residual"]["common"]
        self.assertTrue(lo <= .36 <= hi)
        self.assertIsNone(mixed["constant_parallel_S_m"]["common"])
        shunt = self.answers["shunt"]["hypotheses"]
        self.assertIsNone(shunt["constant_residual"]["common"])
        self.assertTrue(shunt["constant_parallel_S_m"]["common"][0] > 0)

    def test_compare_10_hz_before_adding_a_different_challenge(self):
        # Keep the 10 Hz calibration unchanged when the challenge changes.
        for name in ("reversed", "shunt"):
            doc = json.loads(self.records[name])
            early = doc["frequencies"][1]
            base = self.answers[name]["results"][1]
            for j in (0, 2):
                other = dict(doc["frequencies"][j], role="challenge")
                ans = film["analyze"](json.dumps(dict(doc, frequencies=[early, other])).encode())
                self.assertEqual(ans["results"][0], base)
                self.assertEqual(ans["hypotheses"]["constant_residual"]["common"] is None, name == "shunt")

    def test_wrong_current_sign_fails_reciprocity(self):
        for leg in self.loops["short"]:
            for row in leg:
                row[3] *= -1
        self.refusal("EXTRACT")

    def test_singular_or_unresolved_excitation(self):
        self.loops["clamped"] = self.loops["short"]
        self.refusal("EXTRACT")
        self.doc = json.loads(self.records["reversed"])
        self.doc["phasor_errors"]["shear"] = .001
        self.refusal("EXTRACT")

    def test_mixed_drive_with_residual_field_and_moving_clamp(self):
        a, b = self.loops["short"], self.loops["clamped"]
        for first, second in zip(a, b, strict=True):
            for x, y in zip(first, second, strict=True):
                for j in range(4):
                    x[j], y[j] = x[j]+.07*y[j], y[j]-.05*x[j]
        observed = self.result()["results"][1]
        ref = self.answers["reversed"]["results"][1]
        self.assertTrue(observed["controls_consistent"])
        for k, expected in ref["coefficients"]["values"].items():
            for a, b in zip(observed["coefficients"]["values"][k], expected, strict=True):
                self.assertAlmostEqual(a, b, delta=abs(b)*1.e-9+1.e-19)

    def test_control_leak_and_open_node_current_stop_hypothesis_checks(self):
        self.loops["neutral_short"] = self.loops["short"]
        r = self.result()
        self.assertFalse(r["results"][1]["controls"]["neutral"]["includes_zero"])
        self.assertIsNone(r["hypotheses"])
        self.setUp()
        for sign, leg in zip((1, -1), self.loops["isolated"], strict=True):
            leg[0][3] += sign*.1
        r = self.result()
        self.assertFalse(r["results"][1]["tests"]["isolated_Pa"]["boundary_includes_zero"])
        self.assertIsNone(r["hypotheses"])

    def test_common_mode_lead_motion_is_visible_even_when_the_odd_loss_passes(self):
        for leg in self.loops["short"]:
            leg[0][3] += .1
            leg[0][5] += .8
        r = self.result()
        row = r["results"][1]
        self.assertFalse(row["tests"]["short_even_A_m2"]["overlaps"])
        self.assertAlmostEqual(row["reversal"]["short"]["even_temperature_K"]["peak"][0], .1)
        self.assertIsNone(r["hypotheses"])
        self.assertEqual(row["loss"]["status"], "Estimated")

    def test_wrong_frequency_blank_and_phase_metadata(self):
        self.doc["frequencies"][2]["frequency_Hz"] = 1
        self.refusal("EXTRACT")  # changing the rate without changing current invalidates reciprocity
        self.setUp()
        self.doc["frequencies"][2]["role"] = "comparison"
        self.refusal("CONVENTION")
        self.setUp()
        self.doc["neutral"] = self.doc["specimen"]
        self.refusal("UNCERTAIN")
        self.setUp()
        self.doc["clock"] = " "
        self.refusal("UNCERTAIN")
        self.setUp()
        self.loops["clamped"][0].pop()
        self.refusal("CONVENTION")
        self.setUp()
        del self.loops["capacitor_clamped"]
        self.refusal("EXTRACT")

    def test_external_input_requires_positive_bounds_and_never_earns_authority(self):
        self.doc["source"] = "external"
        r = self.result()
        self.assertEqual((r["source"], r["admitted"], r["grants"]), ("external", False, []))
        self.doc["phasor_errors"]["current_A_m2"] = 0
        self.refusal("UNCERTAIN")

    def test_cli_roundtrip_and_duplicate_key(self):
        def call(payload):
            return subprocess.run([sys.executable, "-IB", "-Werror", str(D/"film_sweep.py"), "-"],
                                  input=payload, capture_output=True, timeout=30, check=False)
        raw = self.records["reversed"]
        good = call(raw)
        self.assertEqual(good.returncode, 0, good.stderr)
        self.assertEqual(json.loads(good.stdout), self.answers["reversed"])
        bad = call(b'{"clock":"bad",'+raw[1:])
        self.assertEqual((bad.returncode, bad.stdout), (2, b""))
        self.assertEqual(json.loads(bad.stderr)["status"], "Refused")


if __name__ == "__main__":
    unittest.main()
