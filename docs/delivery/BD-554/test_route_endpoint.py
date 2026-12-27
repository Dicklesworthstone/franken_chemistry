"""Cross-arm structural and recovery challenges on simulated histories."""

import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_endpoint as e
from test_route_support import groups
from test_route_trace import pulse


def matched_controls(plan, data, watts=None):
    draws = plan["private"]["key"]
    watts = watts or {"all_M": 2, "all_T": 3, "isolated": 4}
    traces = {}
    for row in data["history"]["records"]:
        uid = row["unit"]
        label = draws[uid]
        if label["control"] != "unseeded" or label["arm"] == "issued":
            continue
        net = watts[label["arm"]] - 1
        # A triangle of height 2 * net W and width 120 s. Aligned last hold and zero tail.
        samples = [[str(t), str(2 * net if t == 60 else 0), "0"] for t in [-10, -5, *range(0, 3601, 60)]]
        traces[uid] = dict(pulse(), device=uid, blank="blank-" + uid, terminal_s="3600", samples_s_W_W=samples)
        for sample in row["samples"]:
            sample["heat_J_g"] = [str(e.F(120 * net, 100)) if sample["seconds"] else "0"] * 2
    return traces


class TestEndpoint(unittest.TestCase):
    def setUp(self):
        study = patch.object(e.support.score, "study", return_value=groups())
        study.start()
        self.addCleanup(study.stop)
        self.packet = e.support.replay()
        self.plan = e.history.schedule("281.15", "example-test-nonce")
        self.args = self.packet, self.plan, "0.01"

    def test_clear_and_common_solid_give_different_product_decisions(self):
        for phase in ("below_detection", "3:2", "1:3", "liquid_split"):
            out = e.assess(*self.args, e.example(*self.args, phase))
            self.assertEqual(out["heat_cancellation"], "unresolved" if phase == "liquid_split" else "conditional")
            self.assertEqual(
                out["single_liquid"], "no_detection_within_limits" if phase == "below_detection" else "rejected"
            )
            self.assertEqual(out["attempted"], 96)
            self.assertFalse(out["admitted"])
            self.assertTrue(out["physical_use"]["fix"])

    def test_undetected_material_changes_decision_near_margin(self):
        data = e.example(*self.args)
        r = data["history"]["records"][0]
        uid = r["unit"]
        entry = {"mass": {k: tuple(map(e.F, x)) for k, x in data["initial"][uid]["charge_g"].items()}}
        point = e.crystal.coordinates(*(v[0] for v in entry["mass"].values()))
        end = dict(r["samples"][-1], crystal_g=["0"] * 2, second_liquid_g=["0"] * 2)
        end["x_M"] = [str(point["x_M"] + e.F(".00098"))] * 2
        end["x_T"] = [str(point["x_T"] - e.F(".00098"))] * 2
        item = {"phase":"below_detection","endpoint":end}
        e.terminal_check(item, entry)
        for field in ("crystal_g", "second_liquid_g"):
            end[field] = ["0", "0.005"]
            with self.assertRaisesRegex(e.DomainError, "mass balance"):
                e.terminal_check(item, entry)
            end[field] = ["0"] * 2
        data["initial"][uid]["beds"]["M"]["polymorph"] = "none"
        self.assertEqual(e.assess(*self.args, data)["heat_cancellation"], "unresolved")

    def test_same_images_with_wrong_assay_or_inconsistent_histories(self):
        for all_units in (False, True):
            data = e.example(*self.args)
            records = data["history"]["records"]
            for r in records if all_units else records[:1]:
                for s in r["samples"]:
                    s.update(x_M=["0.5"] * 2, x_T=["0.4"] * 2, x_C=["0.1"] * 2)
            out = e.assess(*self.args, data)
            self.assertEqual(out["common_state"], "unresolved")
            self.assertIn("phase mass balance", out["failure_details"][records[0]["unit"]]["cause"])

    def test_unbounded_and_censored_inputs(self):
        for key, value in (
            ("detection_g", None),
            ("detection_g", "0.1"),
            ("crystal_g", ["0", "0.1"]),
            ("water_g", ["0", "1"]),
            ("censored", True),
            ("work_residual_J", ["0.1"] * 2),
            ("recovered_g", ["99.9"] * 2),
            ("T_K", ["282"] * 2),
            ("P_kPa", ["90"] * 2),
        ):
            data = e.example(*self.args)
            r = data["history"]["records"][0]
            target = r if key == "detection_g" else r["samples"][-1]
            target[key] = value
            with self.subTest(key=key):
                result = e.assess(*self.args, data)
                self.assertIn(r["unit"], result["unresolved_units"])
                self.assertEqual(result["heat_cancellation"], "unresolved")
                self.assertEqual(result["single_liquid"], "unresolved")

    def test_overlapping_bands_do_not_imply_equivalence(self):
        data = e.example(*self.args)
        for r, interval in zip(
            data["history"]["records"][:2], [["0", "0.0015"], ["0.001", "0.0025"]], strict=True
        ):
            for s in r["samples"]:
                s["water_g"] = interval
        out = e.assess(*self.args, data)
        self.assertEqual(out["common_state"], "unresolved")
        self.assertIn("water_g", out["failure_details"]["timelines"]["cause"])

    def test_initial_assay_polymorph_and_composition(self):
        for field, value in (
            ("x", ["0.9"] * 2),
            ("pure", False),
            ("polymorph", "other"),
            ("mass", None),
            ("seed", None),
        ):
            data = e.example(*self.args)
            uid = next(iter(data["initial"]))
            initial = data["initial"][uid]
            if field == "mass":
                initial["charge_g"]["C"] = ["13"] * 2
            elif field == "seed":
                unit = next(r for r in data["history"]["records"] if r["seed_upper_g"] != "0")
                unit["seed_upper_g"] = "99"
            else:
                initial["beds"]["M"][field] = value
            with self.subTest(field=field):
                out = e.assess(*self.args, data)
                self.assertTrue(out["failure_details"])
                self.assertEqual(out["common_state"], "unresolved")

    def test_heat_requires_eligible_bath_and_matching_forms(self):
        data = e.example(*self.args, "3:2")
        panel = e.heat.panel_for(self.packet, self.packet["regions"][1], [1, 2, 3])
        with self.assertRaisesRegex(e.DomainError, "forms"):
            e.compare_heat(*self.args, data, panel)
        for r in panel["anchors"]:
            r["wet_form"] = r["dry_form"] = {"M": "form-M", "T": "form-T"}
        result = e.compare_heat(*self.args, data, panel)
        self.assertEqual(result["endpoint"]["single_liquid"], "rejected")
        self.assertEqual(result["issued"]["q_infinity_J_g"], ["12152/6473"] * 2)
        with self.assertRaisesRegex(e.DomainError, "population"):
            e.compare_heat(*self.args, data, dict(panel, bath_K="293.15"))
        data["history"]["records"][1]["samples"][1]["censored"] = True
        with self.assertRaisesRegex(e.DomainError, "unresolved final"):
            e.compare_heat(*self.args, data, panel)

    def test_same_water_contamination_cannot_hide_in_equivalence(self):
        data = e.example(*self.args)
        for r in data["history"]["records"]:
            for s in r["samples"]:
                s["water_g"] = ["1", "1"]
        verdict = e.assess(*self.args, data)
        self.assertEqual(verdict["common_state"], "unresolved")
        self.assertIn("recovery", next(iter(verdict["failure_details"].values()))["cause"])

    def test_trace_join(self):
        data = e.example(*self.args)
        template = e.heat.panel_for(self.packet, self.packet["regions"][1], [0, 0, 0])
        for anchor in template["anchors"]:
            anchor.pop("q_J_g")
            anchor.pop("error_J_g")
            anchor["wet_form"] = anchor["dry_form"] = {"M": "form-M", "T": "form-T"}
        traces = matched_controls(self.plan, data)
        with patch.object(e.history, "analyze", wraps=e.history.analyze) as analyze:
            result = e.from_traces(*self.args, data, template, traces)
            analyze.assert_called_once_with(self.plan, data["history"])
        self.assertEqual(result["endpoint"], e.assess(*self.args, data))
        self.assertEqual(result["control_envelopes_J_g"], [["6/5"] * 2, ["12/5"] * 2, ["18/5"] * 2])
        self.assertEqual(result["issued"]["q_infinity_J_g"], [str(e.F(6 * 794 + 12 * 5679, 5 * 6473))] * 2)
        ids = list(traces)
        wrong = dict(traces[ids[0]], blank=traces[ids[1]]["blank"])
        with self.assertRaisesRegex(e.DomainError, "blank"):
            e.from_traces(*self.args, data, template, dict(traces, **{ids[0]: wrong}))
        with self.assertRaisesRegex(e.DomainError, "only unseeded"):
            e.from_traces(*self.args, data, template, dict(traces, issued=pulse()))

    def test_trace_and_assay_must_describe_the_same_physical_unit(self):
        template = e.heat.panel_for(self.packet, self.packet["regions"][1], [0, 0, 0])
        for anchor in template["anchors"]:
            anchor.pop("q_J_g")
            anchor.pop("error_J_g")
            anchor["wet_form"] = anchor["dry_form"] = {"M": "form-M", "T": "form-T"}
        for case in ("mass", "heat", "work", "before"):
            data = e.example(*self.args)
            traces = matched_controls(self.plan, data)
            uid = next(iter(traces))
            if case == "mass":
                traces[uid]["active_g"] = ["100.009"] * 2
            elif case == "heat":
                row = next(r for r in data["history"]["records"] if r["unit"] == uid)
                for sample in row["samples"]:
                    sample["heat_J_g"] = ["1000"] * 2
            elif case == "work":
                traces[uid]["budgets"]["terminal"]["work_in_J"] = ["1"] * 2
            else:
                traces[uid]["terminal_s"] = "120"
            with self.subTest(case=case), self.assertRaisesRegex(e.DomainError, case):
                e.from_traces(*self.args, data, template, traces)

    def test_mass_match_and_exact_transfer_of_long_integrals(self):
        data = e.example(*self.args)
        template = e.heat.panel_for(self.packet, self.packet["regions"][1], [0, 0, 0])
        for anchor in template["anchors"]:
            anchor.pop("q_J_g")
            anchor.pop("error_J_g")
            anchor["wet_form"] = anchor["dry_form"] = {"M": "form-M", "T": "form-T"}
        traces = matched_controls(self.plan, data)
        row = next(iter(traces.values()))
        row["dead_g"] = ["1000"] * 2
        with self.assertRaisesRegex(e.DomainError, "inactive mass"):
            e.from_traces(*self.args, data, template, traces)
        row["dead_g"] = ["10"] * 2
        row["active_g"] = ["99.999999", "100.000001"]
        row["calibration"]["device_drift_W_s"] = "0.00000000000123456789"
        joined = e.from_traces(*self.args, data, template, traces)
        limits = e.trace.integrate(row)["windows"]["terminal"]["delta_H_J_per_active_g"]
        self.assertGreater(len(limits[0]), 32)
        self.assertIn(limits, joined["issued"]["anchor_q_J_g"])
        for bad in ("1"*45+"/0", "0"*40+"1/2", "1"*40+"/2e8"):
            with self.assertRaises(e.DomainError):
                e.heat.heat_number(bad)

    def test_substituted_lock_and_unmatched_unit(self):
        data = e.example(*self.args)
        with self.assertRaises(e.DomainError):
            e.assess(self.packet, self.plan, "0.001", data)
        data["initial"]["other"] = {}
        with self.assertRaises(e.DomainError):
            e.assess(*self.args, data)


if __name__ == "__main__":
    unittest.main()
