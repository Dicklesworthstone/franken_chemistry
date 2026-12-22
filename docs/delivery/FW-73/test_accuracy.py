"""Checks for accuracy.py. Run `python3 -IB docs/delivery/FW-73/test_accuracy.py`."""
import copy
import pathlib
import runpy
import tomllib
import unittest

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
m = runpy.run_path(str(HERE / "accuracy.py"))
RAW = tomllib.loads((HERE / "scenario.toml").read_text(encoding="utf-8"))
S = m["flatten"](RAW)
REF = (S["reference_candidate.melting_point_C"], S["reference_candidate.fusion_heat_J_g"])
RESOLUTION = RAW["grid"]["stated_resolution"]


def heat(tms, fusions, cells=50, refine=1, s=S):
    return np.array([[m["contact"](s, t, f, cells, [1800], refine)[0]["heat_kJ_m2"] for f in fusions] for t in tms])


class Limits(unittest.TestCase):
    def test_a_pcm_that_melts_far_above_the_skin_absorbs_no_latent_heat(self):
        got = m["contact"](S, 60.0, 200.0, 50)
        plain = m["contact"](S, 60.0, 0.0, 50)
        for a, b in zip(got, plain):
            self.assertLess(abs(a["melting_kJ_m2"]), 1e-9)
            self.assertAlmostEqual(a["heat_kJ_m2"], b["heat_kJ_m2"], places=6)

    def test_a_pcm_that_melts_far_below_room_temperature_never_recharges(self):
        self.assertLess(m["recharge"](S, 5.0, 200.0, 0.0, 50), 1e-9)

    def test_a_pcm_that_melts_well_above_room_temperature_recharges_fully(self):
        self.assertGreater(m["recharge"](S, 30.0, 100.0, 0.0, 50), 1 - 1e-9)

    def test_after_a_long_contact_the_heat_is_the_sensible_and_latent_capacity(self):
        s = {**S, "contact.dwells_s": [400000]}
        got = m["contact"](s, *REF, 25)[0]["heat_kJ_m2"]
        mass = S["foam.density_kg_m3"] * S["foam.thickness_m"]
        rise = S["contact.temperature_C"] - S["recharge.room_C"]
        want = mass * (S["foam.specific_heat_J_kgK"] * rise + 1e3 * S["foam.pcm_mass_fraction"] * REF[1]) / 1e3
        self.assertAlmostEqual(got, want, delta=1e-3 * want)


class Decisions(unittest.TestCase):
    def test_peak_where_the_room_reaches_the_lower_end_of_melting(self):
        # The old spacing sampled 23 and 24 °C, missing both sides of this bend.
        peak = S["recharge.room_C"] + S["foam.melting_width_K"] / 2
        for factor in (1, 2):
            values = heat([peak-.015, peak, peak+.015, 24.0], [83.0, REF[1]], 100 * factor, factor)
            self.assertTrue(np.all(values[1] > values[[0, 2, 3]]))
            self.assertGreater(values[1, 0] - values[3, 0], .6)

    def test_identical_candidates_never_give_a_preference(self):
        fusions = [50.0, 100.0, 150.0]
        tms = [REF[0] - 1, REF[0], REF[0] + 1, REF[0] + 2, REF[0] + 3, REF[0] + 5]
        needed = m["ranking"](tms, fusions, heat(tms, fusions), REF)["needed_J_g"]
        self.assertAlmostEqual(needed[0.0], REF[1], places=6)

    def test_supercooling_costs_exactly_as_much_as_a_lower_melting_point(self):
        for sc in (2.0, 5.0):
            for t in (22.6, 23.1, 24.0):
                self.assertAlmostEqual(m["recharge"](S, t + sc, REF[1], sc, 50), m["recharge"](S, t, REF[1], 0.0, 50), places=4)

    def test_halving_the_grid_moves_each_boundary_by_less_than_the_stated_resolution(self):
        def needed(step_t, step_f):
            tms, fusions = np.arange(24.0, 31.01, step_t), np.arange(50.0, 200.1, step_f)
            return m["ranking"](tms, fusions, heat(tms, fusions), REF)["needed_J_g"]
        coarse, fine = needed(1.0, 50.0), needed(0.5, 25.0)
        for d in (-1.0, 1.0, 2.0, 3.0):
            self.assertLess(abs(coarse[d] - fine[d]), RESOLUTION["fusion_heat_J_g"], d)

        def limit(step):
            x = np.arange(22.0, 25.01, step)
            return m["crossing"](x, [m["recharge"](S, t, REF[1], 0.0, 50) for t in x], 0.90, rising=True)
        self.assertLess(abs(limit(0.25) - limit(0.125)), RESOLUTION["melting_point_K"])

    def test_finer_cells_and_steps_move_the_ranking_by_less_than_the_stated_resolution(self):
        tms, fusions = [REF[0], REF[0] + 3], [100.0, 150.0, 200.0]
        need = lambda **k: m["ranking"](tms, fusions, heat(tms, fusions, **k), (REF[0], 100.0))["needed_J_g"][3.0]
        self.assertLess(abs(need(cells=100) - need(cells=200, refine=2)), RESOLUTION["fusion_heat_J_g"])


class Record(unittest.TestCase):
    def test_a_value_without_a_source_or_an_assumption_is_refused(self):
        bad = copy.deepcopy(RAW)
        del bad["contact"]["temperature_C"]["assumption"]
        with self.assertRaisesRegex(ValueError, "contact.temperature_C"):
            m["flatten"](bad)

    def test_a_refused_point_is_reported_and_not_dropped(self):
        got = m["attempt"](("contact", (S, 26.0, -5.0, 50)))
        self.assertIn("refused", got)

    def test_a_target_outside_the_grid_has_no_boundary(self):
        self.assertIsNone(m["crossing"]([1.0, 2.0], [0.1, 0.5], 0.9, rising=True))

    def test_a_changed_number_is_found_by_the_replay_check(self):
        self.assertEqual(m["differences"]({"a": [1.0, 2.0]}, {"a": [1.0, 2.001]}), [])
        self.assertEqual(len(m["differences"]({"a": [1.0, 2.0]}, {"a": [1.0, 2.01]})), 1)
        self.assertEqual(len(m["differences"]({"a": [1.0, 2.0]}, {"a": [1.0]})), 1)


if __name__ == "__main__":
    unittest.main()
