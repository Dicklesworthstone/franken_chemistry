"""Independent controls for the quiet-muscles material and load measurements."""
from copy import deepcopy
from fractions import Fraction
from itertools import combinations_with_replacement, product
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest

D = Path(__file__).resolve().parent/"actuation"
polar = runpy.run_path(str(D/"polar_order.py"))
unit = 1_000_000


def read(doc):
    return polar["analyze"](json.dumps(doc).encode())


def sample(kind="signed", **more):
    return polar["example"](kind) | more


class Polar(unittest.TestCase):
    def test_unsigned_heads_are_invisible_to_a_second_moment(self):
        for f, expected in ((None, [-unit, unit]), ([0, 0], [-unit]*2), ([500000]*2, [0]*2), ([unit]*2, [unit]*2)):
            row = read(sample(forward_ppm=f))
            self.assertEqual(list(row["signed_projection_ppm"]), expected)
            self.assertEqual(row["material_conclusion"], "unresolved")
            self.assertFalse(row["grants"] or row["admitted"])

    def test_optical_ceiling_and_sign_both_matter(self):
        for q, f, decision in ((360000, unit, "below"), (unit, 800000, "below"),
                               (unit, 900000, "above"), (unit, 841600, "unresolved")):
            row = read(sample(forward_ppm=[f, f], cos2_ppm=[q, q]))
            peta = row["conditional_Q56"]["ideal"]["PETA"]
            self.assertLessEqual(peta["match_ppm"][0], 683200)
            self.assertGreaterEqual(peta["match_ppm"][1], 683200)
            self.assertEqual(peta["projection"], decision)
        j2 = read(sample(precursor="J2", precursor_id=polar["graph"]("J2")))["conditional_Q56"]
        self.assertEqual(j2["imperfect"]["state"], "mass_exceeded")
        self.assertGreater(min(j2["imperfect"]["required_fraction"]), 1.)
        self.assertEqual(j2["ideal"]["PETA"]["projection"], "below")

    def test_no_independence_between_which_cores_are_bonded_mobile_and_in_the_phase(self):
        doc = sample(connected_ppm=[800000]*2, phase_ppm=[800000]*2, mobile_ppm=[800000]*2,
                     forward_ppm=[unit]*2, precursor_mol_m3=[850, 850])
        row = read(doc)
        self.assertEqual(row["eligible_ppm"], (400000, 800000))
        self.assertEqual(row["eligible_mol_m3"], [340, 680])
        self.assertEqual(row["conditional_Q56"]["ideal"]["PETA"]["projection"], "unresolved")
        doc["joint_ppm"] = [700000, 780000]
        self.assertEqual(read(doc)["conditional_Q56"]["ideal"]["PETA"]["projection"], "above")
        for change in (dict(joint_ppm=[800001]*2), dict(signed_joint_ppm=[900000]*2),
                       dict(converted_ppm=[600000]*2)):
            with self.assertRaises(polar["Refused"]):
                read(doc | change)

    def test_exhaustive_equal_weight_populations_and_uncertain_marginals(self):
        # Four cores can have either sign, any of three magnitudes, and either eligibility.
        # At zero allow the head to be counted either way. Count each multiset once.
        options = list(product((0, 1, 2), (-1, 1), (0, 1)))
        seen = 0
        for group in combinations_with_replacement(options, 4):
            square = sum(x*x for x, _, _ in group)*62500
            forward = sum(s > 0 for _, s, _ in group)*250000
            active = sum(a for _, _, a in group)*250000
            exact = sum(x*s*a for x, s, a in group)*125000
            for error in (0, 133333):
                data = [(max(0, x-error), min(unit, x+error)) for x in (square, forward, active)]
                lo, hi = polar["projected"](*data)
                self.assertTrue(-unit <= lo <= exact <= hi <= unit, (group, data, exact, lo, hi))
            seen += 1
        self.assertEqual(seen, 1365)

    def test_intermediate_eligible_and_square_can_be_the_extremizers(self):
        bounds = polar["projected"]([0, unit], [800000]*2, [600000, unit])
        self.assertEqual(bounds, (-200000, 800000))
        # With all heads forward, E[cos²]=1/2 allows 1/2 (0 or 1) to 1/sqrt(2) (one tilt).
        self.assertEqual(polar["projected"]([500000]*2, [unit]*2, [unit]*2), (500000, 707107))
        for heads, sign in ((unit, 1), (0, -1)):
            doc = sample(forward_ppm=[heads]*2, cos2_ppm=[500000]*2)
            with self.assertRaises(polar["Refused"]):
                read(doc | dict(signed_joint_ppm=[sign*707107]*2))
            read(doc | dict(signed_joint_ppm=[sign*707106]*2))

    def test_rotation_cannot_create_electrode_current(self):
        doc = sample("rotation")
        result = read(doc)
        self.assertIsNone(result["conditional_Q56"])
        row = result["electrode"]
        self.assertEqual(row["rigid_check"], "compatible")
        self.assertEqual(row["lab_delta_z_uC_m2"], (20000, 20000))
        self.assertEqual(row["predicted_pC"], [0, 0])
        doc["electrode"]["D1_uC_m2"][0] = 1
        self.assertEqual(read(doc)["electrode"]["rigid_check"], "contradiction")
        doc["electrode"]["F_ppm"][2][0] = -unit
        with self.assertRaises(polar["Refused"]):
            read(doc)

    def test_independent_charge_reversal_and_another_axis(self):
        a = sample(support="fixed", role="fit")
        b = sample(support="moving", role="challenge", axis="material y")
        b["electrode"].update(F_ppm=[[unit, 0, 0], [0, unit, 0], [0, -100000, unit]],
                              D0_uC_m2=[0, 20000, 0], D1_uC_m2=[0, 20000, -1500], delta_pC=[1000]*2)
        for doc, sign in ((a, -1), (b, 1)):
            result = read(doc)
            self.assertEqual(result["role"], doc["role"])
            self.assertEqual(result["support"], doc["support"])
            row = result["electrode"]
            self.assertEqual(row["surface_delta_uC_m2"], [sign*500]*2)
            self.assertEqual(row["lab_delta_z_uC_m2"], (-sign*1500,)*2)
            self.assertEqual(row["charge_check"], "compatible")
            doc["electrode"]["delta_pC"] = [-sign*1000]*2
            changed = read(doc)
            self.assertIn("electrode control failed", changed["issues"])
            self.assertEqual(changed["signed_projection_ppm"], result["signed_projection_ppm"])

    def test_non_unit_area_flux_by_independent_inverse(self):
        # det F=3, (F^-1 D)_z=D_z/2-D_x/6+D_y/4. The initial face is 7 mm².
        doc = sample()
        e = doc["electrode"]
        e.update(F_ppm=[[1500000, 0, 0], [0, unit, 0], [500000, -500000, 2000000]],
                 D0_uC_m2=[9, -5, 10], D1_uC_m2=[12, 40, 18], initial_area_mm2=[7, 7],
                 delta_pC=[287, 287])
        correct = 7*(3*(Fraction(18, 2)-Fraction(12, 6)+Fraction(40, 4))-10)
        self.assertEqual(correct, 287)
        self.assertEqual(read(doc)["electrode"]["predicted_pC"], [correct]*2)
        e.update(F_error_ppm=3000, D_error_uC_m2=1, initial_area_mm2=[6, 8])
        lo, hi = read(doc)["electrode"]["predicted_pC"]
        self.assertLess(lo, correct)
        self.assertGreater(hi, correct)

    def test_controls_and_rotor_isomers_do_not_acquire_junction_thresholds(self):
        original = sample("swivel")
        self.assertEqual(original["support"], "free_swivel")
        for name in ("N2-35", "N2-45", "RFM-5", "HDDA", "PETA"):
            row = read(original | dict(precursor=name, precursor_id=polar["graph"](name)))
            self.assertIsNone(row["conditional_Q56"])
        with self.assertRaises(polar["Refused"]):
            read(original | dict(precursor="N2-45"))
        with self.assertRaises(polar["Refused"]):
            read(original | dict(bonded_sha256=original["precursor_id"].split(":")[-1]))
        unknown = read(sample(phase=None, phase_ppm=None, electrode=None))
        self.assertTrue({"bonded_sha256", "phase", "phase_ppm", "electrode"}.issubset(unknown["missing"]))
        self.assertEqual(unknown["material_conclusion"], "unresolved")

    def test_simultaneous_bounds_for_external_channels(self):
        doc = sample(source="external")
        with self.assertRaises(polar["Refused"]):
            read(doc)
        for k in polar["SHARES"]:
            doc[k] = [doc[k][0]-1, doc[k][1]]
        doc["electrode"].update(F_error_ppm=1, D_error_uC_m2=1, initial_area_mm2=[2, 3], delta_pC=[-1001, -999])
        row = read(doc)
        self.assertEqual(row["status"], "Estimated")
        self.assertEqual(row["electrode"]["charge_check"], "compatible")
        self.assertIn("missing observations", row["issues"])
        for field, value in (("positive", "lab+z"), ("delta_pC", [0, 0]), ("F_error_ppm", True)):
            wrong = deepcopy(doc)
            wrong["electrode"][field] = value
            with self.assertRaises(polar["Refused"]):
                read(wrong)

    def test_reader_round_trip_and_duplicate_keys(self):
        cmd = [sys.executable, "-IB", "-Werror", str(D/"polar_order.py")]
        raw = subprocess.check_output([*cmd, "--example", "signed", "--show-input"], timeout=30)
        row = json.loads(subprocess.check_output([*cmd, "-"], input=raw, timeout=30))
        self.assertEqual(row["signed_projection_ppm"], [800000]*2)
        bad = subprocess.run([*cmd, "-"], input=b'{"phase":null,"phase":2}', capture_output=True, timeout=30)
        self.assertEqual(bad.returncode, 2)
        self.assertIn("duplicate", json.loads(bad.stderr)["reason"])


class PolarPair(unittest.TestCase):
    @staticmethod
    def record(name, amount, **changes):
        return sample(specimen=name, precursor=name, precursor_id=polar["graph"](name),
                      modulus_Pa=[4000000, 4200000], precursor_mol_m3=amount) | changes

    def pair(self, a, b):
        return polar["compare"](json.dumps(a).encode(), json.dumps(b).encode())

    def test_ranking_by_count_can_reverse_the_per_core_contrast(self):
        a = self.record("PETA", [700]*2, forward_ppm=[800000]*2)
        b = self.record("J3", [400]*2, modulus_Pa=[4100000, 4300000])
        result = self.pair(a, b)
        self.assertEqual(result["common_modulus_Pa"], (4100000, 4200000))
        change = result["comparison_minus_reference"]
        self.assertEqual(change["signed_projection_ppm"], (200000, 200000))
        # 400 x 0.8 - 700 x 0.6 = -100 mol/m³.
        self.assertEqual(change["signed_umol_m3"], (-100*unit, -100*unit))
        reverse = self.pair(b, a)["comparison_minus_reference"]
        for key, (lo, hi) in change.items():
            self.assertEqual(reverse[key], (-hi, -lo))
        self.assertFalse(result["admitted"] or result["grants"])
        self.assertEqual(result["material_conclusion"], "unresolved")

    def test_capacity_uses_connection_not_optical_or_arm_conversion(self):
        a = self.record("HDDA", [100, 200])
        b = self.record("J3", [100, 200], converted_ppm=[510000, 600000], connected_ppm=[300000, 800000],
                        mobile_ppm=[100000]*2, forward_ppm=[0, 0])
        result = self.pair(a, b)
        row = result["comparison"]["inventory"]
        self.assertEqual(row["connected_umol_m3"], (30*unit, 120*unit))
        self.assertEqual(row["Q56"]["max_equivalents_umol_m3"], 240*unit)
        self.assertEqual(row["signed_umol_m3"], (-20*unit, 0))
        self.assertEqual(result["reference"]["inventory"]["Q56"]["max_equivalents_umol_m3"], 200*unit)

    def test_precursor_mass_is_independent_of_alignment(self):
        a = self.record("RFM-5", [100]*2)
        b = self.record("J2", [2000, 2001], forward_ppm=[unit]*2)
        result = self.pair(a, b)
        row = result["comparison"]["inventory"]["Q56"]
        self.assertEqual(row["mass_at_1200_kg_m3"], "exceeded")
        lo, hi = map(Fraction, row["precursor_kg_m3"])
        self.assertEqual(lo, 2*Fraction("641.4788"))
        self.assertEqual(hi, Fraction(2001, 1000)*Fraction("641.5566"))
        self.assertIsNone(result["reference"]["inventory"]["Q56"]["max_equivalents_umol_m3"])
        b["precursor_mol_m3"] = [1500, 2001]
        self.assertEqual(self.pair(a, b)["comparison"]["inventory"]["Q56"]["mass_at_1200_kg_m3"],
                         "unresolved")

    def test_bonded_evidence_cannot_be_either_unreacted_precursor(self):
        a = self.record("J2", [100, 101], source="external", electrode=None)
        b = self.record("J3", [110, 111], source="external", electrode=None)
        for record in (a, b):
            for key in polar["SHARES"]:
                record[key] = [record[key][0]-1, record[key][1]]
        with self.assertRaisesRegex(polar["Refused"], "missing bonded"):
            self.pair(a, b)
        a["bonded_sha256"] = b["precursor_id"].split(":")[-1]
        b["bonded_sha256"] = "b"*64
        with self.assertRaisesRegex(polar["Refused"], "precursor"):
            self.pair(a, b)
        a["bonded_sha256"] = "a"*64
        report = self.pair(a, b)
        self.assertEqual(report["material_conclusion"], "unresolved")
        self.assertIn("electrode", report["reference"]["missing"])
        self.assertFalse(report["admitted"] or report["grants"])

    def test_controls_require_common_protocol_and_distinct_specimens(self):
        a = self.record("N2-35", [120, 122])
        b = self.record("N2-45", [115, 119])
        result = self.pair(a, b | dict(support="free_swivel"))
        self.assertTrue(result["swivel_control"])
        self.assertIsNone(result["comparison"]["inventory"]["Q56"])
        for delta in (dict(axis="material y"), dict(support="fixed"), dict(role="fit"), dict(phase=None),
                      dict(specimen=a["specimen"]), dict(modulus_Pa=[4300000]*2), dict(connected_ppm=None),
                      dict(positive_head="opposite"), dict(precursor_id=a["precursor_id"])):
            with self.subTest(delta=delta), self.assertRaises(polar["Refused"]):
                self.pair(a, b | delta)
        b["electrode"]["delta_pC"] = [0, 0]
        with self.assertRaisesRegex(polar["Refused"], "charge control"):
            self.pair(a, b)


lap = runpy.run_path(str(D/"overlap.py"))


def support(kind="long"):
    return lap["example"](kind)


def assess(doc):
    return lap["analyze"](json.dumps(doc).encode())


class Overlap(unittest.TestCase):
    def test_both_radii_and_slip_error(self):
        doc = support()
        b = assess(doc)["budget"]
        self.assertEqual(b["required_mN"], (176580, 176580))
        self.assertEqual(b["strap_alone"], "within")
        self.assertTrue(700 < b["held"]["margin_nm"][0] < 750)
        for key in ("left_nm", "right_nm"):
            x = doc["held"][key][0]
            doc["held"][key] = [x-1000, x+1000]
        self.assertEqual(assess(doc)["budget"]["held"]["hold"], "unresolved")
        b = assess(support("short"))["budget"]
        self.assertEqual(b["required_mN"], (235440, 235440))
        self.assertEqual(b["strap_alone"], "exceeds")
        self.assertEqual(b["held"]["hold"], "exceeds")

    def test_tare_opposite_edges_steering_and_independent_span(self):
        doc = support()
        original = assess(doc)["budget"]
        self.assertEqual(assess(support("reverse"))["budget"]["held"]["travel_nm"], original["held"]["travel_nm"])
        for k in ("unladen", "start", "held"):
            doc[k]["left_nm"] = [x+3100 for x in doc[k]["left_nm"]]
            doc[k]["right_nm"] = [x-1700 for x in doc[k]["right_nm"]]
        self.assertEqual(assess(doc)["budget"], original)
        for k, offset in (("left_nm", 5000), ("right_nm", -5000)):
            doc["held"][k] = [x+offset for x in doc["held"][k]]
        b = assess(doc)["budget"]
        self.assertEqual(b["held"]["edge_difference_nm"], (10000, 10000))
        self.assertEqual(b["held"]["travel_nm"], original["held"]["travel_nm"])
        # Adding strap displacement to the span a second time must be detected.
        doc["held"]["span_nm"] = [x+882900 for x in doc["held"]["span_nm"]]
        with self.assertRaises(lap["Refused"]):
            assess(doc)

    def test_calibrated_mismatch_and_swelling_not_fitted_to_the_cell(self):
        doc = support()
        w = assess(doc)["witness"]
        self.assertEqual(w["blind_check"], "compatible")
        self.assertLess(max(map(abs, w["estimated_minus_cell_N"])), .02)
        self.assertGreater(w["one_track_N"][0]-158.922, 15.)
        self.assertGreater(158.922-w["ignoring_mismatch_N"][1], 4.)
        doc["tracks"]["cell_mN"] = [121000]*2
        changed = assess(doc)["witness"]
        self.assertEqual(changed["estimated_N"], w["estimated_N"])
        self.assertEqual(changed["blind_check"], "contradiction")
        doc["tracks"]["cell_mN"] = None
        self.assertEqual(assess(doc)["witness"]["blind_check"], "missing")
        doc["tracks"]["swelling_pm"] = [0]*2
        self.assertLess(assess(doc)["witness"]["estimated_N"][1], 154.)

    def test_balance_and_quadrature_ambiguity(self):
        self.assertEqual(assess(support("balanced"))["witness"]["phase"], "unobservable")
        doc = support("paired")
        doc["tracks"]["quadrature_error_pm"] = 100000
        row = assess(doc)
        self.assertEqual(row["witness"]["phase"], "nonzero_modulo_sign")
        self.assertGreater(row["witness"]["estimated_minus_cell_N"][1], 2.)
        self.assertLess(row["transfer"]["out"]["spare_after_track_error_mN"], 0.)
        self.assertLess(row["transfer"]["back"]["spare_after_track_error_mN"], 0.)
        doc["tracks"]["plus_pm"][1] += 1000000
        with self.assertRaises(lap["Refused"]):
            assess(doc)
        doc["tracks"]["mismatch_ppm"] = [0, 500000]
        with self.assertRaises(lap["Refused"]):
            assess(doc)

    def test_balance_requires_a_common_real_height(self):
        doc = support("balanced")
        t = doc["tracks"]
        t.update(quadrature_error_pm=10, mismatch_ppm=[0]*2, swelling_pm=[0]*2,
                 unladen_pm=[4000000]*2, slope_pm_N=[40000]*2, cell_mN=[99975]*2)
        # With Im Z+ = 12 and Im Z- = 4 the bands overlap, but not at zero.
        # Z+ = 1000 + 4i and Z- = 1000 - 4i fit, whereas balance cannot.
        for a, b, expected in (
            ([1000, 12], [1000, 4], "nonzero_modulo_sign"),
            ([1000, -4], [1000, -12], "nonzero_modulo_sign"),
            ([1000, 10], [1020, 4], "unobservable"),
            ([1000, 10], [1021, 4], "nonzero_modulo_sign"),
        ):
            with self.subTest(plus=a, minus=b):
                t.update(plus_pm=a, minus_pm=b)
                self.assertEqual(assess(doc)["witness"]["phase"], expected)

    def test_spare_stops_at_zero_tension_in_both_directions(self):
        doc = support("paired")
        doc["torque_mN_mm"] = [1000]*2
        for k, slip in (("start", 0), ("held", 100000)):
            doc[k] = dict(left_nm=[slip]*2, right_nm=[slip]*2, span_nm=None)
        doc["tracks"].update(plus_pm=[3000000, 0], minus_pm=[3000000, 0],
                             mismatch_ppm=[0]*2, swelling_pm=[0]*2, quadrature_error_pm=0,
                             unladen_pm=[4000000]*2, slope_pm_N=[40000]*2, cell_mN=[19000]*2)
        for when, floor in (("at_transfer", 0), ("before_hold", 10000)):
            with self.subTest(when=when):
                doc["preload"].update(when=when, force_mN=[floor]*2,
                                      takeup_nm=[0]*2 if floor else None,
                                      spring_N_m=[100000]*2 if floor else None)
                t = assess(doc)["transfer"]
                self.assertEqual(t["angular_preload_window_mN"][0], floor)
                self.assertIsNone(t["angular_window_with_track_error_mN"])
                self.assertEqual(t["limiting_spare_mN"], 0)
                for leg in ("out", "back"):
                    self.assertEqual(t[leg]["spare_mN"], 0)
                    self.assertEqual(t[leg]["spare_after_track_error_mN"], -6000)
                doc["preload"]["force_mN"] = [floor+3, floor+5]
                self.assertEqual(assess(doc)["transfer"]["limiting_spare_mN"], 3)

    def test_registered_quarter_pitch_has_exact_real_height(self):
        for sign in (-1, 1):
            with self.subTest(sign=sign):
                # S = 1 ± i, H = -1 and tan(±π/4) = ±1, so h1 = 1 pm.
                t = dict(plus_pm=[0, sign], minus_pm=[2, sign], quadrature_error_pm=0,
                         mismatch_ppm=[250000*sign]*2, swelling_pm=[0]*2, unladen_pm=[1000]*2,
                         slope_pm_N=[1000]*2, cell_mN=[999]*2)
                w = lap["tracks"](t, False)
                self.assertEqual(w["height_with_swelling_pm"], (1, 1))
                self.assertEqual(w["estimated_minus_cell_N"], (0, 0))
                self.assertEqual(w["blind_check"], "compatible")

    def test_one_ppm_from_half_a_pitch_keeps_a_feasible_blind_reading(self):
        for sign in (-1, 1):
            with self.subTest(sign=sign):
                t = dict(plus_pm=[0, -3140*sign], minus_pm=[0, 3140*sign], quadrature_error_pm=1,
                         mismatch_ppm=sorted([499998*sign, 499999*sign]), swelling_pm=[0, 1],
                         unladen_pm=[999811353, 999811354], slope_pm_N=[1, 2], cell_mN=[-501, -499])
                w = lap["tracks"](t, True)
                # A feasible pair has real parts 1 and imaginary parts ∓3141.
                # 1 + 3141 cot(π/10⁶) lies strictly between 999811353.499997
                # and 999811353.499998 pm (expand cot x = 1/x - x/3 - x³/45 - ...).
                self.assertGreater(w["height_with_swelling_pm"][1], 999811353.499997)
                self.assertLess(w["height_with_swelling_pm"][1], 999811353.499998)
                self.assertLess(w["estimated_N"][0], -.499997)
                self.assertGreater(w["estimated_N"][0], -.499998)
                self.assertEqual(w["blind_check"], "compatible")
                t["cell_mN"] = [-502, -501]
                self.assertEqual(lap["tracks"](t, True)["blind_check"], "contradiction")

    def test_true_normal_approach_is_independent_of_the_load_split(self):
        doc = support("balanced")
        self.assertEqual(assess(doc)["clearance"]["state"], "clear")
        doc["approach_nm"] = [870, 890]
        self.assertEqual(assess(doc)["clearance"]["state"], "mixed_or_unresolved")
        doc["approach_nm"] = [905, 910]
        self.assertEqual(assess(doc)["clearance"]["state"], "nominally_closed")
        doc["before_approach_nm"] = None
        with self.assertRaises(lap["Refused"]):
            assess(doc)

    def test_preload_at_transfer_is_not_debited_a_second_time(self):
        doc = support("creep")
        row = assess(doc)
        t = row["transfer"]
        self.assertTrue(9650 < t["creep_debit_mN"][0] < 9750)
        self.assertEqual(t["out"]["takeover"], "exceeds")
        self.assertEqual(t["back"]["takeover"], "exceeds")
        doc["preload"]["takeup_nm"] = [96985]*2
        now = assess(doc)["transfer"]
        self.assertEqual(now["shortfall_mN"], (10000, 10000))
        self.assertEqual(now["out"], assess(support())["transfer"]["out"])
        doc["preload"]["when"] = "at_transfer"
        with self.assertRaises(lap["Refused"]):
            assess(doc)

    def test_deadline_and_angular_limit_are_distinct(self):
        t = assess(support())["transfer"]
        forward, reverse = t["out"], t["back"]
        self.assertAlmostEqual(forward["signed_peak_deg"][0], .19708, delta=.00002)
        self.assertGreater(abs(reverse["signed_peak_deg"][0])-forward["signed_peak_deg"][0], .0001)
        self.assertEqual(reverse["takeover"], "within")
        self.assertAlmostEqual(reverse["remaining_at_50ms"], .952)
        self.assertFalse(t["both_deadlines"])
        fast = assess(support("fast"))["transfer"]
        self.assertTrue(fast["both_deadlines"])
        for key in ("out", "back"):
            self.assertEqual(fast[key]["takeover"], "exceeds")

    def test_independent_pickup_charge_schedule(self):
        t = assess(support("paired"))["transfer"]
        f, r = t["out"], t["back"]
        self.assertTrue(t["both_deadlines"])
        for leg in (f, r):
            self.assertAlmostEqual(leg["remaining_at_50ms"], .048)
            self.assertAlmostEqual(leg["remaining_at_100ms"], 0.)
        self.assertLessEqual(r["max_charge_rate_s_inv"], f["max_charge_rate_s_inv"])
        self.assertTrue(.19708008 < -r["signed_peak_deg"][0] < .2)
        self.assertTrue(0. < t["limiting_spare_mN"] < 148.)
        self.assertAlmostEqual(t["limiting_spare_mN"], 98.75, delta=.02)

    def test_preload_window_uses_the_worse_direction_and_all_load_bounds(self):
        doc = support("paired")
        doc["torque_mN_mm"] = [7063200-8000, 7063200+8000]
        t = assess(doc)["transfer"]
        lo, hi = t["angular_preload_window_mN"]
        self.assertAlmostEqual(lo, 176780-10098.75, delta=.02)
        self.assertAlmostEqual(hi, 176380+10098.75, delta=.02)
        self.assertEqual(t["back"]["takeover"], "unresolved")
        smaller = t["angular_window_with_track_error_mN"]
        self.assertLess(lo, smaller[0])
        self.assertGreater(hi, smaller[1])
        doc["torque_mN_mm"] = [5_000_000, 9_000_000]
        self.assertIsNone(assess(doc)["transfer"]["angular_preload_window_mN"])

    def test_required_force_and_moment_share_one_radius(self):
        doc = support("paired")
        doc["radius_um"] = [39977, 40023]
        t = assess(doc)["transfer"]
        self.assertEqual(t["back"]["takeover"], "within")
        self.assertAlmostEqual(t["back"]["signed_peak_deg"][0], -.19994127, delta=1.e-8)
        self.assertAlmostEqual(t["limiting_spare_mN"], 2.967, delta=.001)
        lo, hi = t["angular_preload_window_mN"]
        self.assertLess(lo, 166580)
        self.assertGreater(hi, 166580)
        doc["preload"]["force_mN"] = [166577]*2
        self.assertEqual(assess(doc)["transfer"]["back"]["takeover"], "unresolved")

    def test_angular_window_and_signed_peaks_against_fixed_radius_sweep(self):
        doc = support("creep")
        doc.update(radius_um=[39977, 40023], torque_mN_mm=[7063100, 7063300])
        p = doc["preload"]
        p.update(takeup_nm=[96500, 98000], spring_N_m=[90300, 100000])
        for schedule, load in product(("paired", "staged", "complete"), (166600, 176580, 186600)):
            p.update(schedule=schedule, force_mN=[load-10, load+10])
            t = assess(doc)["transfer"]
            debits = [(96985-x)*k/1.e6 for x, k in product(p["takeup_nm"], p["spring_N_m"])]
            lower, upper = [], []
            for side, sense in (("out", 1), ("back", -1)):
                gain = t[side]["deg_per_Nm"]
                peaks, margins = [], []
                for r, torque, debit in product(range(39977, 40024), doc["torque_mN_mm"], debits):
                    need = torque*1000/r+debit
                    cap = .2/(r*1.e-9*gain)
                    lower.append(need-cap)
                    upper.append(need+cap)
                    for preload in p["force_mN"]:
                        peaks.append((need-preload)*r*1.e-9*sense*gain)
                        margins.append(cap-abs(need-preload))
                a, b = t[side]["signed_peak_deg"]
                self.assertAlmostEqual(a, min(peaks), delta=1.e-10)
                self.assertAlmostEqual(b, max(peaks), delta=1.e-10)
                self.assertAlmostEqual(t[side]["spare_mN"], min(margins), delta=1.e-6)
            lo, hi = t["angular_preload_window_mN"]
            self.assertAlmostEqual(lo, max(lower), delta=1.e-6)
            self.assertAlmostEqual(hi, min(upper), delta=1.e-6)

    def test_external_data_can_bound_a_hold_without_making_a_claim(self):
        doc = support("paired")
        doc.update(source="external", tracks=None, before_approach_nm=None, approach_nm=None)
        for k in lap["GEOMETRY"]:
            doc[k][1] += 1
        for time in lap["TIMES"]:
            for x in doc[time].values():
                x[1] += 1
        doc["preload"]["force_mN"][1] += 1
        row = assess(doc)
        self.assertFalse(row["admitted"] or row["grants"])
        self.assertEqual(row["transfer"]["out"]["takeover"], "within")
        self.assertEqual(row["transfer"]["back"]["takeover"], "within")
        self.assertIsNone(row["witness"])

    def test_response_against_independent_time_integration(self):
        # Integrate angular acceleration directly. Build the load ordinate from the
        # schedule endpoints, with no response kernel or quadrature from the solver.
        from math import degrees, sqrt
        from scipy.integrate import solve_ivp
        for schedule, returning in product(("staged", "complete", "paired"), (False, True)):
            row = lap["response"](schedule, returning)
            s = row["segments_s"]
            events = [*sorted({x for seg in s for x in seg[:2]}), .5]
            def rhs(t, state):
                theta, v = state
                q = s[0][2]
                for start, stop, q0, q1 in s:
                    if t >= stop:
                        q = q1
                    elif t >= start:
                        q = q0 + (q1-q0)*(t-start)/(stop-start)
                load = q*q if returning else 1.-q*q
                return v, (.4*load-160*theta-.4*sqrt(.204*160)*v)/.204
            values = [0., 0.]
            peak = 0.
            for a, b in zip(events, events[1:]):
                sol = solve_ivp(rhs, (a, b), values, max_step=.0005, rtol=1.e-10, atol=1.e-13,
                                events=lambda t, y: y[1])
                self.assertTrue(sol.success)
                peak = max([peak, *(degrees(v[0]) for v in sol.y_events[0])])
                values = sol.y[:, -1]
            self.assertAlmostEqual(peak, .4*row["deg_per_Nm"], delta=.00003)

    def test_omitted_controls_remain_unknown_and_bad_units_refuse(self):
        doc = support()
        doc.update(preload=None, tracks=None, before_approach_nm=None, approach_nm=None)
        row = assess(doc)
        self.assertTrue(all(row[k] is None for k in ("transfer", "witness", "clearance")))
        for wrong in (dict(radius_um=[30, 29]), dict(source="external"), dict(steering=True),
                      dict(strap_N_m=[0, 1]), dict(hold_ms=0), dict(total_lap_nm=10)):
            with self.assertRaises(lap["Refused"]):
                assess(doc | wrong)

    def test_cli_round_trip(self):
        cmd = [sys.executable, "-IB", "-Werror", str(D/"overlap.py")]
        raw = subprocess.check_output([*cmd, "--example", "paired", "--show-input"], timeout=30)
        result = json.loads(subprocess.check_output([*cmd, "-"], input=raw, timeout=30))
        self.assertFalse(result["grants"] or result["admitted"])
        self.assertTrue(result["transfer"]["both_deadlines"])


dry = runpy.run_path(str(D/"dry_cycle.py"))


def trial(kind="interface"):
    return dry["example"](kind)


def examine(doc):
    return dry["analyze"](json.dumps(doc).encode())


class DryCycle(unittest.TestCase):
    @staticmethod
    def finite(a, b, count=512):
        # Cell-centred slab. Iterate a full pair of boundary changes to the
        # periodic state in the discrete eigenbasis, without using the modal sum.
        import numpy as np
        from scipy.linalg import eigh_tridiagonal
        main = np.full(count, 2.)
        main[0], main[-1] = 3., 1.
        rates, basis = eigh_tridiagonal(main, -np.ones(count-1))
        loading, reset = (np.exp(-x*rates*count**2) for x in (a, b))
        equilibrium = basis.sum(axis=0)
        before = np.zeros(count)
        for _ in range(500):
            after = equilibrium+(before-equilibrium)*loading
            next_state = after*reset
            if np.max(abs(before-next_state)) < 1.e-12:
                return float(equilibrium@(after-before)/count)
            before = next_state
        raise AssertionError("periodic slab did not settle")

    def test_periodic_limit_and_unequal_steps(self):
        self.assertAlmostEqual(dry["swing"](.05, .05), .191813313247, delta=1.e-9)
        for a, b in ((.05, .05), (.05, .0005), (1., .01), (.2, .02), (10., .1)):
            swing = dry["swing"](a, b)
            self.assertAlmostEqual(swing, self.finite(a, b), delta=1.e-4)
            self.assertAlmostEqual(swing, dry["swing"](b, a), delta=1.e-14)
            self.assertLessEqual(swing, dry["one_step"](min(a, b))+1.e-14)
        # The forecast that a 100:1 ratio alone forces <5% is false. The absolute times matter.
        self.assertLess(dry["swing"](.05, .0005), .05)
        self.assertGreater(dry["swing"](1., .01), .11)
        self.assertGreater(dry["swing"](10., .1), .35)
        with self.assertRaises(ValueError):
            dry["swing"](1.e-6, 1.)

    def test_switching_depth_event_count_and_path_are_different(self):
        doc = trial()
        a = examine(doc)["transport"]
        self.assertAlmostEqual(a["switched_full_nC"][0]/a["bulk_full_nC"][0], .01)
        self.assertTrue(a["target_possible"])
        doc["charge"]["electrons"] = 2
        b = examine(doc)["transport"]
        self.assertEqual(b["switched_full_nC"][0], 2*a["switched_full_nC"][0])
        self.assertFalse(b["target_possible"])
        self.assertEqual(a["periodic_fraction"], b["periodic_fraction"])
        doc["charge"]["switched_nm"] = [100000]*2
        self.assertEqual(examine(doc)["transport"]["switched_full_nC"], b["bulk_full_nC"])

    def test_counterelectrode_closure_and_missing_channels(self):
        doc = trial()
        c = doc["charge"]
        for k in ("counter_drive_nC", "counter_return_nC", "return_nC"):
            bad = deepcopy(doc)
            bad["charge"][k] = [-c[k][0]]*2
            self.assertEqual(examine(bad)["transport"]["state"], "charge_does_not_close")
        c["counter_capacity_nC"] = [900000]*2
        self.assertEqual(examine(doc)["transport"]["state"], "counter_capacity_exceeded")
        c["counterelectrode"] = None
        self.assertEqual(examine(doc)["transport"]["state"], "Unknown")
        self.assertEqual(examine(doc)["thermal"]["state"], "exceeds_reversible_work")

    def test_common_charge_and_concentration_are_required(self):
        doc = trial()
        c = doc["charge"]
        c.update(drive_nC=[800000, 900000], counter_drive_nC=[-1200000, -800000],
                 return_nC=[-1150000, -950000], counter_return_nC=[850000, 1100000])
        self.assertEqual(examine(doc)["transport"]["state"], "charge_does_not_close")
        doc = trial()
        doc["charge"].update(density_mol_m3=[5, 25], access_ppm=[0, 400000])
        # A larger density supplies the nC, but 40% × 19.18% cannot reach a 10% target at any density.
        t = examine(doc)["transport"]
        self.assertEqual(t["state"], "compatible")
        self.assertFalse(t["target_possible"])

    def test_finite_diffusion_never_consumes_all_accessible_charge(self):
        doc = trial("bulk")
        c = doc["charge"]
        for access in (1000000, 500000):
            maximum = 9648533212*access//1000000
            c.update(access_ppm=[access]*2, target_ppm=access)
            # A full transfer falls outside the periodic model, even at Fo = 50.
            for request in (maximum, maximum-1):
                c.update(drive_nC=[request]*2, return_nC=[-request]*2, counter_drive_nC=[-request]*2,
                         counter_return_nC=[request]*2)
                t = examine(doc)["transport"]
                self.assertFalse(t["target_possible"])
                if request == maximum:
                    self.assertEqual(t["state"], "transport_exceeded")
                    self.assertIsNone(t["possible_transfer_nC"])
                else:
                    self.assertEqual(t["state"], "compatible")
                    self.assertEqual(t["possible_transfer_nC"], (request, request))
            c["target_ppm"] -= 1
            self.assertTrue(examine(doc)["transport"]["target_possible"])
            # Widen the channels to include the nominal maximum. The charge
            # range now fits both targets on paper but the full one is unreachable.
            c.update(drive_nC=[request, maximum], return_nC=[-maximum, -request],
                     counter_drive_nC=[-maximum, -request], counter_return_nC=[request, maximum])
            self.assertTrue(examine(doc)["transport"]["target_possible"])
            c["target_ppm"] = access
            self.assertFalse(examine(doc)["transport"]["target_possible"])

    def test_near_saturation_against_first_mode_shortfalls(self):
        from decimal import Decimal, localcontext
        doc = trial("bulk")
        c = doc["charge"]
        c.update(density_mol_m3=[10**8]*2, counter_capacity_nC=[10**15]*2, target_ppm=999999)
        full = 9648533212*10**5
        for drive, back in ((13, 14), (14, 14), (15, 50), (50, 100)):
            c.update(drive_D_nm2_s=[200000*drive]*2, return_D_nm2_s=[200000*back]*2)
            # With Fo >= 13, the terms after the first cost below 1e-100 nC.
            with localcontext() as ctx:
                ctx.prec = 90
                k = Decimal("2.467401100272339654708622749969")
                forward, reverse = (1-(-k*x).exp() for x in (drive, back))
                full_period = 1-(-k*(drive+back)).exp()
                missing = 2*full*(1-forward*reverse/full_period)/k
                self.assertGreater(missing, 0)
            for short in (int(missing), int(missing)+1):
                n = full-short
                c.update(drive_nC=[n]*2, return_nC=[-n]*2, counter_drive_nC=[-n]*2, counter_return_nC=[n]*2)
                result = examine(doc)["transport"]
                self.assertEqual(result["target_possible"], short > missing)
                self.assertEqual(result["state"], "compatible" if short > missing else "transport_exceeded")

    def test_bulk_rounding_and_slow_return_remain_visible(self):
        t = examine(trial("bulk"))["transport"]
        self.assertAlmostEqual(t["full_step_mean_A"]["drive"][0], 193., delta=.1)
        self.assertEqual(t["signed_common_nC"][0]-t["bulk_full_nC"][1], 788)
        self.assertEqual(t["state"], "transport_exceeded")
        slow = examine(trial("slow"))
        self.assertEqual(slow["transport"]["state"], "transport_exceeded")
        self.assertEqual(slow["panel"]["combined_check"]["returned"], ["residual", "residual"])
        doc = trial()
        doc["charge"]["path_nm"] = [10**7]*2
        self.assertEqual(examine(doc)["transport"]["state"], "Unknown")

    def test_finite_source_and_common_heat(self):
        doc = trial()
        t = examine(doc)["thermal"]
        self.assertAlmostEqual(t["reversible_work_there_uJ"], 8260, delta=20.)
        self.assertEqual(t["state"], "exceeds_reversible_work")
        doc["thermal"]["drop_mK"] = [0]*2
        t = examine(doc)["thermal"]
        self.assertAlmostEqual(t["reversible_work_there_uJ"], 9800, delta=20.)
        self.assertEqual(t["state"], "compatible")
        # Using all 480 mJ gives enough ideal work. At that heat input at least 180 mJ
        # of work would be needed to stay below the 300 mJ rejection limit.
        doc["thermal"].update(supplied_uJ=[200000, 480000], rejected_uJ=[100000, 300000], work_uJ=[9000, 300000])
        t = examine(doc)["thermal"]
        self.assertEqual(t["best_margin_at_uJ"], 309000)
        self.assertEqual(t["state"], "exceeds_reversible_work")
        doc["thermal"]["rejected_uJ"] = [550000, 555000]
        self.assertEqual(examine(doc)["thermal"]["state"], "no_closed_heat_budget")
        doc["thermal"]["rejected_uJ"] = None
        self.assertEqual(examine(doc)["thermal"]["state"], "Unknown")

    def test_thermal_kink_against_independent_heat_scan_and_quadrature(self):
        from scipy.integrate import quad
        doc = trial()
        for loss in (0, 500, 1000, 2000):
            for upper in (170000, 300000, 480000):
                doc["thermal"].update(supplied_uJ=[200000, 480000], rejected_uJ=[100000, upper],
                                      work_uJ=[9000, 480000], drop_mK=[loss]*2)
                t = examine(doc)["thermal"]
                def spare(q):
                    v, _ = quad(lambda x: 1.-300/(308.-loss/1000-x/137500), 0, q)
                    return v-max(9000, q-upper)
                brute = max(spare(q) for q in range(200000, 480001, 1000))
                self.assertAlmostEqual(t["best_margin_uJ"], brute, delta=1.e-6)

    def test_missing_channel_does_not_hide_malformed_observations(self):
        def refused(doc, code):
            with self.subTest(code=code):
                with self.assertRaises(dry["Refused"]) as exc:
                    examine(doc)
                self.assertEqual(exc.exception.result["code"], dry["cycle"][code])

        doc = trial()
        doc["charge"]["counterelectrode"] = False
        refused(doc, "CONVENTION")
        doc = trial()
        doc["charge"]["isolate_nC"] = None
        self.assertEqual(examine(doc)["transport"]["state"], "Unknown")
        doc["charge"]["drive_nC"] = [[1, 2]]
        refused(doc, "UNCERTAIN")

        doc = trial()
        doc["thermal"]["work_uJ"] = None
        self.assertEqual(examine(doc)["thermal"]["state"], "Unknown")
        doc["thermal"]["hot_mK"] = [-1, 0]
        refused(doc, "UNCERTAIN")

        doc = trial()
        arms = doc["panel"]["arms"]
        arms["swollen"] = None
        self.assertEqual(examine(doc)["panel"]["state"], "Unknown")
        arms["friction"]["sample"] = arms["active"]["sample"]
        refused(doc, "CONVENTION")
        arms["friction"] = [[1, 2]]
        refused(doc, "CONVENTION")

        doc = trial()
        arms = doc["panel"]["arms"]
        arms["active"]["before"] = None
        self.assertEqual(examine(doc)["panel"]["state"], "Unknown")
        arms["combined"]["returned"][0] = [False, 1]
        refused(doc, "UNCERTAIN")

    def test_matched_contrasts_keep_signed_changes(self):
        active = examine(trial())["panel"]
        self.assertEqual(active["combined_check"]["isolated"], ["above"]*2)
        self.assertEqual(active["difference_of_changes"]["combined"]["isolated"], [(500, 500), (1500, 1500)])
        null = examine(trial("null"))["panel"]
        self.assertEqual(null["difference_of_changes"]["combined"]["isolated"], [(0, 0)]*2)
        self.assertNotEqual(null["difference_of_changes"]["friction"]["isolated"][0], (0, 0))
        doc = trial()
        doc["panel"]["arms"]["active"]["isolated"][0] = [-1000]*2
        p = examine(doc)["panel"]
        self.assertEqual(p["combined_check"]["isolated"], ["below", "above"])
        self.assertLess(p["difference_of_changes"]["combined"]["isolated"][0][1], 0)

    def test_unmatched_external_state_and_missing_controls_remain_typed(self):
        for channel in (2, 3, 4, 5, 6):
            doc = trial()
            # [100,101] used to touch the planted 100 nm swelling at the closed endpoint.
            doc["panel"]["arms"]["combined"]["isolated"][channel] = [101, 102]
            result = examine(doc)
            self.assertEqual(result["panel"]["state"], "Unknown")
            self.assertEqual(result["panel"]["code"], dry["cycle"]["EXTRACT"])
            self.assertEqual(result["transport"]["state"], "compatible")
        doc = trial()
        doc["panel"]["arms"]["combined"] = None
        self.assertEqual(examine(doc)["panel"]["state"], "Unknown")
        for k in ("charge", "thermal", "panel", "residual_uC_m2"):
            doc[k] = None
        result = examine(doc)
        self.assertTrue(all(result[k]["state"] == "Unknown" for k in ("transport", "thermal", "panel", "shorted_reference")))

    def test_joint_reset_can_conceal_sticking_and_touching_is_compatible(self):
        doc = trial()
        arms = doc["panel"]["arms"]
        arms["combined"]["isolated"][5] = [100, 101]
        for key in ("active", "combined"):
            arms[key]["returned"][:2] = [[2000]*2, [6000]*2]
        p = examine(doc)["panel"]
        self.assertEqual(p["combined_check"]["returned"], ["reset"]*2)
        for key in ("active", "combined"):
            self.assertEqual(p["own_reset"][key], ["residual"]*2)
        self.assertEqual(p["own_reset"]["friction"], ["reset"]*2)

    def test_leakage_and_unresolved_zero_bias_are_independent(self):
        for key in ("isolate_nC", "counter_isolate_nC"):
            doc = trial()
            doc["charge"][key] = [1, 5]
            t = examine(doc)["transport"]
            self.assertEqual(t["state"], "charge_during_isolation")
            self.assertFalse(t["target_possible"])
            self.assertIsNone(t["possible_transfer_nC"])
            doc["charge"][key] = [-1, 1]
            doc["panel"]["arms"]["active"]["isolated"][6] = [-5, 5]
            result = examine(doc)
            self.assertEqual(result["panel"]["state"], "Unknown")
            self.assertEqual(result["transport"]["state"], "compatible")

    def test_thermal_boundary_survives_rounding_the_displayed_work(self):
        # At the most favorable corner, T falls from 400 K to 300 K.
        # The sink receives at least 10^10 * 283.757 * log(4/3) µJ.
        from decimal import Decimal, localcontext
        doc = trial()
        doc.update(source="external", charge=None, panel=None, residual_uC_m2=None)
        for k in ("area_mm2", "thickness_nm", "gap_nm"):
            doc[k][1] += 1
        heat, work = 10**12, 183681981673
        doc["thermal"].update(hot_mK=[399999, 400000], sink_mK=[283757, 283758], drop_mK=[0, 1],
                              capacity_uJ_K=[10**10-1, 10**10], supplied_uJ=[heat-1, heat])
        with localcontext() as ctx:
            ctx.prec = 96
            minimum_rejection = Decimal(283757*10**7)*(Decimal(4).ln()-Decimal(3).ln())
            gap = float(heat-work-minimum_rejection)
        self.assertLess(gap, 0)
        for offset, state in ((0, "exceeds_reversible_work"), (-1, "compatible")):
            w = work+offset
            doc["thermal"].update(work_uJ=[w, w+1], rejected_uJ=[heat-w, heat-w+1])
            row = examine(doc)
            self.assertFalse(row["admitted"] or row["grants"])
            t = row["thermal"]
            self.assertEqual(t["state"], state)
            self.assertEqual(t["common_heat_uJ"], (heat, heat))
            self.assertEqual(t["reversible_work_there_uJ"], float(work))
            self.assertAlmostEqual(t["best_margin_uJ"], gap-offset, delta=1.e-15)

    def test_finite_heat_boundary_in_nanojoules(self):
        doc = trial()
        t = doc["thermal"]
        t.update(hot_mK=[301000]*2, sink_mK=[300999]*2, drop_mK=[0]*2, capacity_uJ_K=[1234]*2,
                 supplied_uJ=[1, 2], rejected_uJ=[0, 2], work_uJ=[0]*2)
        r = examine(doc)["thermal"]
        self.assertEqual(r["common_heat_uJ"], (1, 1.234))
        self.assertEqual(r["best_margin_at_uJ"], 1.234)
        self.assertGreater(r["best_margin_uJ"], 0.)
        t.update(supplied_uJ=[0]*2, rejected_uJ=[0]*2)
        r = examine(doc)["thermal"]
        self.assertEqual(r["state"], "compatible")
        self.assertEqual(r["best_margin_uJ"], 0.)

    def test_small_temperature_gradient_keeps_the_finite_source_correction(self):
        doc = trial()
        doc["thermal"].update(hot_mK=[10**12]*2, sink_mK=[10**12-1]*2, capacity_uJ_K=[10**9]*2,
                              drop_mK=[0]*2, supplied_uJ=[1000000]*2, rejected_uJ=[1000000]*2, work_uJ=[0]*2)
        t = examine(doc)["thermal"]
        self.assertEqual(t["state"], "compatible")
        self.assertAlmostEqual(t["reversible_work_there_uJ"], .5e-6, delta=1.e-17)
        self.assertLess(t["reversible_work_there_uJ"], 1.e-6)

    def test_nonzero_widths_exercise_real_bounds_but_confer_no_authority(self):
        doc = trial()
        doc["source"] = "external"  # Exercise the external route with synthetic bounds.
        for block in (doc, doc["charge"], doc["thermal"]):
            for key, box in block.items():
                if type(box) is list:
                    block[key] = [box[0]-1, box[1]] if key == "access_ppm" else [box[0], box[1]+1]
        for arm in doc["panel"]["arms"].values():
            for s in dry["STATES"]:
                for pair in arm[s]:
                    pair[0] -= 1
                    pair[1] += 1
        row = examine(doc)
        self.assertEqual(row["panel"]["combined_check"]["isolated"], ["above"]*2)
        self.assertEqual(row["panel"]["own_reset"]["active"], ["reset"]*2)
        self.assertEqual(row["transport"]["state"], "compatible")
        self.assertFalse(row["grants"] or row["admitted"])
        doc["panel"]["arms"]["active"]["driven"][6] = [0, 900]
        self.assertEqual(examine(doc)["panel"]["state"], "Unknown")

    def test_field_baseline_sensitivity_and_no_authority(self):
        doc = trial()
        row = examine(doc)
        wide = row["shorted_reference"]["shear_kPa"][0]
        self.assertAlmostEqual(wide, 4.13, delta=.01)
        doc["gap_nm"] = [125]*2
        tight = examine(doc)["shorted_reference"]["shear_kPa"][0]
        self.assertGreater(tight, wide)
        self.assertEqual(row["role"], "challenge")
        self.assertFalse(row["grants"] or row["admitted"])
        self.assertEqual(row["status"], "Estimated")
        for change in (dict(medium="wet"), dict(source="external"), dict(rights_basis=""),
                       dict(drive_us=True), dict(counter_drive_nC=1), dict(area_mm2=[0]*2)):
            with self.assertRaises(dry["Refused"]):
                examine(doc | change)

    def test_cli_examples_and_malformed_json(self):
        cmd = [sys.executable, "-IB", "-Werror", str(D/"dry_cycle.py")]
        data = subprocess.check_output([*cmd, "--example", "slow", "--show-input"], timeout=30)
        row = json.loads(subprocess.check_output([*cmd, "-"], input=data, timeout=30))
        self.assertEqual(row["transport"]["state"], "transport_exceeded")
        fail = subprocess.run([*cmd, "-"], input=b"\xff", capture_output=True, timeout=30)
        self.assertEqual((fail.returncode, fail.stdout), (2, b""))
        self.assertEqual(json.loads(fail.stderr)["code"], dry["cycle"]["CONVENTION"])


if __name__ == "__main__":
    unittest.main()
