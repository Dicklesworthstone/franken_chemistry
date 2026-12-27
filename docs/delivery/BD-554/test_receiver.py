"""Synthetic ledger and transfer controls. No acquired data or claim of physical validity."""
from copy import deepcopy
from math import inf, nextafter
from pathlib import Path
import runpy
import unittest

HERE = Path(__file__).resolve().parent
fixtures = runpy.run_path(str(HERE / "test_slab.py"))
api = fixtures["api"]
reader = api["receiver"]
duty = runpy.run_path(str(HERE / "reheat_duty.py"))
probe = dict(cells=2, k_W_mK=.5, thickness_m=.002, cp_J_kgK=3000, rho_kg_m3=1000, source="synthetic")


def point(value, unit):
    return dict(lo=str(value), hi=str(value), unit=unit, source="synthetic", input_kind="illustrative")


def contact(report, capacity=100):
    """A cooling ledger for the two-class articles used by the slab tests."""
    report["schema"] = report["schema"].replace("coupled", "finite-bath")
    coupled = report.pop("coupled")
    coupled["kind"] = "coupled_pcm_recharge"
    coupled["thermal_body"]["temperature_domain"]["lo"] = "280"
    coupled["controls"].update(minimum_step_s=1e-4, maximum_step_s=100, fraction_tolerance=1e-6,
                               temperature_tolerance_k=1e-6)
    for item in coupled["classes"]:
        item["growth"] = "instantaneous"
    stage, = coupled["stages"]
    label = stage.pop("label")
    for field in ("duration", "bath_temperature", "conductance"):
        stage.pop(field)
    for item in stage["classes"]:
        x = item["crystallized_fraction"]
        item.update(full_crystallization_energy_j=80, released_crystallization_energy_j=80*x,
                    remaining_crystallization_energy_j=80*(1-x), effective_growth_time_s=None,
                    uncrystallized_fraction=1-x, survival=1-x, nucleated_growing_fraction=0,
                    nucleated_uncrystallized_fraction=0)
    stage.update(remaining_crystallization_energy_j=160-stage["released_crystallization_energy_j"],
                 uncrystallized_energy_fraction=1-stage["crystallized_energy_fraction"])
    stage["numerical_diagnostics"].update(accepted_substeps=2, attempted_steps=1,
                                          maximum_absolute_energy_residual_j=0,
                                          maximum_latent_solve_residual_j=0,
                                          maximum_accepted_local_temperature_error_k=0,
                                          maximum_accepted_local_fraction_error=0)
    energy = -stage["boundary_heat_into_specimen_j"]
    delta = energy/capacity
    coupled["stages"] = [dict(label=label, duration=point(100, "s"), conductance=point(1, "W/K"),
                              specimen=stage, bath_temperature_k=299+delta, bath_temperature_change_k=delta,
                              bath_sensible_energy_change_j=energy, bath_energy_residual_j=0, joint_energy_residual_j=0)]
    bath = dict(heat_capacity=point(capacity, "J/K"), initial_temperature=point(299, "K"),
                temperature_domain=dict(lo="280", hi="310", unit="K"), declaration="isolated")
    report["finite_bath"] = dict(schema="fchem.finite-bath-recharge.v1", coupled=coupled,
                                 ok=True, admitted=False, model_status="Estimated", grants=[],
                                 bath=bath, energy_contract=reader["CONTRACT"])


def sample():
    report, test = fixtures["counted_articles"]()
    report.update(schema="fchem.counted-article-finite-bath-recharge.v1", receiver_scope=reader["SCOPE"])
    for row in report["observations"]:
        contact(row["report"])
    mean = report["stage_means"][0]
    # 1 x 80 J and 3 x 34.5 J among four separate 100 J/K receivers.
    mean.update(receiver_temperature=dict(lo=nextafter(299.45875, -inf), hi=nextafter(299.45875, inf), unit="K"),
                receiver_sensible_energy_change=dict(lo=45.875, hi=45.875, unit="J"))
    test["melt_fraction"] = [[301, 0], [302, 1]]
    return report, test


def twice():
    report, test = fixtures["article"]()
    contact(report)
    stages = report["finite_bath"]["coupled"]["stages"]
    last = deepcopy(stages[0])
    last.update(label="off", conductance=point(0, "W/K"))
    last["specimen"]["elapsed_s"] = "200"
    last["specimen"]["numerical_diagnostics"].update(accepted_substeps=4, attempted_steps=2, work_evaluations=20)
    stages.append(last)
    report["stage_capacities"].append(dict(deepcopy(report["stage_capacities"][0]), label="off", elapsed_s="200"))
    return report, test


def alter(report, path, value):
    changed = deepcopy(report)
    obj = changed
    *parents, field = path.split(".")
    for key in parents:
        obj = obj[int(key) if key.isdecimal() else key]
    obj[field] = value
    return changed


class Receiver(unittest.TestCase):
    def test_detach_at_the_same_specimen_state_for_both_probes_and_resolutions(self):
        for maker in (fixtures["article"], fixtures["Recharged"]().recipe_article):
            original, test = maker()[:2]
            report = deepcopy(original)
            contact(report)
            before = deepcopy(report)
            for sensor in (None, probe):
                fixed = api["recharge"](original, test, sensor, 2)
                result = api["recharge"](report, test, sensor, 2)
                self.assertEqual(result["scenarios"], fixed["scenarios"])
                self.assertEqual(result["refinement"]["differences"], fixed["refinement"]["differences"])
                self.assertEqual(result["recovered_fraction"], .25)
                info = result["receiver"]
                self.assertTrue(info["detached_before_heating"])
                self.assertEqual((info["boundary_heat_into_specimen_j"], info["bath_sensible_energy_change_j"]),
                                 (-80, 80))
                self.assertEqual(result["refinement"]["report"]["receiver"], info)
                self.assertEqual(report, before)

    def test_counted_duty_uses_each_mass_and_melting_share_once_in_label_order(self):
        report, test = sample()
        original = deepcopy(report)
        result = api["recharge"](report, test, probe)
        _, _, view = api["prepare_histories"](report, test)
        rows = duty["prepare"](view, test, "20", "1")["stages"][0]["articles"]
        self.assertEqual([(r["source"], r["count"], r["mass_g"], r["initial_K"], r["recovered_fraction"],
                           r["available_J"], r["receiver"]["bath_sensible_energy_change_j"]) for r in rows],
                         [("heavy", 3, "11", "601/2", "1/8", ["25", "25"], 34.5),
                          ("light", 1, "10", "300", "1/4", ["50", "50"], 80)])
        self.assertEqual(report, original)
        report["observations"].reverse()
        self.assertEqual(result, api["recharge"](report, test, probe))

    def test_select_rest_checks_both_stages_and_reports_the_selected_receiver(self):
        report, test = twice()
        other = api["recharge"](report, test, after_stage="last")
        self.assertEqual(other["receiver"]["elapsed_s"], "100")
        result = api["recharge"](report, test, margin_K=0, targets=(0, 0), select_above=0, refine_by=2)
        for group, label in zip(result["stages"], ("last", "off"), strict=True):
            for grid in group["grids"]:
                for case in grid["cases"]:
                    self.assertEqual(case["receiver"]["label"], label)
                    self.assertEqual(case["receiver"]["bath_temperature_change_k"], .8)
        last = "finite_bath.coupled.stages.1."
        for field, value in (("bath_temperature_change_k", 0), ("bath_temperature_k", 299),
                             ("specimen.numerical_diagnostics.work_evaluations", 10),
                             ("specimen.numerical_diagnostics.accepted_substeps", 2)):
            with self.subTest(field=field), self.assertRaises(ValueError):
                api["recharge"](alter(report, last+field, value), test, after_stage="last")

    def test_nonzero_change_smaller_than_one_kelvin_ulp_still_moves_heat(self):
        report, test = fixtures["article"]()
        contact(report, 10**20)
        receiver = api["recharge"](report, test)["receiver"]
        self.assertEqual(receiver["bath_temperature_k"], 299)
        self.assertEqual(receiver["bath_temperature_change_k"], 8e-19)
        self.assertEqual(receiver["bath_sensible_energy_change_j"], 80)
        report["finite_bath"]["bath"]["temperature_domain"]["hi"] = "299"
        with self.assertRaisesRegex(ValueError, "receiver temperature"):
            api["prepare_histories"](report, test)

    def test_signed_energy_and_detachment_during_a_warm_contact(self):
        report, test = fixtures["article"]()
        contact(report)
        bath = report["finite_bath"]
        # Raise the initial receiver temperature and make only class A 1/16 solid.
        # 5 J released plus 2.5 J received leaves a 10 J/K specimen at 300.75 K.
        bath["bath"]["initial_temperature"] = point(301, "K")
        row = bath["coupled"]["stages"][0]
        row.update(bath_temperature_k=300.975, bath_temperature_change_k=-.025, bath_sensible_energy_change_j=-2.5,
                   conductance=point("1/20", "W/K"))
        trace = row["specimen"]
        trace.update(temperature_k=300.75, sensible_energy_change_j=7.5, boundary_heat_into_specimen_j=2.5,
                     crystallized_energy_fraction=1/32, uncrystallized_energy_fraction=31/32,
                     released_crystallization_energy_j=5, remaining_crystallization_energy_j=155)
        trace["classes"][1].update(crystallized_fraction=1/16, survival=15/16, uncrystallized_fraction=15/16,
                                   released_crystallization_energy_j=5, remaining_crystallization_energy_j=75)
        cap = fixtures["stage_budget"](50/16, 10)
        report["stage_capacities"][0]["next_melt_capacity"] = report["final_next_melt_capacity"] = cap
        self.assertEqual(api["recharge"](report, test)["receiver"]["bath_sensible_energy_change_j"], -2.5)
        row["conductance"] = point(0, "W/K")
        with self.assertRaisesRegex(ValueError, "disconnected"):
            api["prepare_histories"](report, test)

    def test_ledger_mutations_and_balanced_but_unreachable_exchange_refuse(self):
        report, test = twice()
        s = "coupled.stages.0."
        diag = s+"specimen.numerical_diagnostics."
        cls = s+"specimen.classes.1."
        for field, value in (
            ("ok", False), ("grants", ["use"]), ("admitted", True), ("model_status", "Verified"),
            ("schema", "fchem.coupled-recharge.v1"), ("energy_contract", "infinite bath"),
            ("bath.heat_capacity.source", " "), ("bath.initial_temperature.input_kind", "command"),
            ("bath.heat_capacity.hi", "110"), ("bath.heat_capacity.unit", "J"),
            ("bath.temperature_domain.hi", "299"), ("bath.declaration", ""),
            ("coupled.controls.fraction_tolerance", 2), ("coupled.controls.minimum_step_s", 101),
            (s+"duration.unit", "min"), (s+"duration.source", ""), (s+"conductance", point(0, "W/K")),
            (s+"conductance", point("1/100000", "W/K")), (s+"conductance.hi", "2"),
            (s+"bath_energy_residual_j", 1e-11), (s+"joint_energy_residual_j", False),
            (s+"specimen.energy_residual_j", 1e-9), (s+"bath_sensible_energy_change_j", -80),
            (s+"specimen.boundary_heat_into_specimen_j", 80), (s+"specimen.bath_temperature", {}),
            (s+"specimen.uncrystallized_energy_fraction", .75), (s+"specimen.remaining_crystallization_energy_j", 0),
            (cls+"uncrystallized_fraction", .1), (cls+"remaining_crystallization_energy_j", True),
            (cls+"nucleated_growing_fraction", 1), (cls+"effective_growth_time_s", 1),
            (diag+"maximum_accepted_local_fraction_error", 1), (diag+"maximum_absolute_energy_residual_j", .01),
            (diag+"work_evaluations", 0), (diag+"accepted_substeps", 3), (diag+"attempted_steps", True)
        ):
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                api["prepare_histories"](alter(report, "finite_bath."+field, value), test, "off")

    def test_counted_receivers_share_inputs_and_never_pool_or_restart(self):
        sample_doc, heating = sample()
        mean = "stage_means.0.receiver_"
        r = "observations.0.report."
        for path, value in (
            ("receiver_scope", "one shared bath"), ("count", 2), ("work_evaluations", 30),
            (mean+"temperature.unit", "C"), (mean+"temperature.hi", 299.458),
            (mean+"sensible_energy_change.lo", nextafter(45.875, inf)),
            (mean+"sensible_energy_change.hi", 46), (mean+"sensible_energy_change.unit", "K"),
            (r+"finite_bath.bath.declaration", "different"), (r+"finite_bath.bath.initial_temperature.source", "other"),
            (r+"finite_bath.coupled.controls.maximum_work", 1000),
            (r+"finite_bath.coupled.stages.0.conductance.source", "unrelated"),
            (r+"schema", "fchem.weighed-article-coupled-recharge.v1"), (r+"coupled", {}),
            ("schema", "fchem.counted-article-coupled-recharge.v1"),
        ):
            with self.subTest(path=path), self.assertRaises(ValueError):
                api["prepare_histories"](alter(sample_doc, path, value), heating)
        original, _ = fixtures["article"]()
        original["coupled"]["stages"][0]["bath_sensible_energy_change_j"] = 80
        with self.assertRaisesRegex(ValueError, "unexpected finite"):
            api["prepare_histories"](original, heating)


if __name__ == "__main__":
    unittest.main()
