"""Exact extensive controls, synthetic branch fixtures and failure cases."""

import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_allocation as a
from test_route_support import groups, weighing


class TestAllocation(unittest.TestCase):
    def setUp(self):
        study = patch.object(a.score, "study", return_value=groups())
        study.start()
        self.addCleanup(study.stop)
        self.packet = a.support.replay()
        self.panel = a.panel_for(self.packet, self.packet["regions"][0], [7, 13, 21])

    def test_control_edge_and_extrema(self):
        for row in self.packet["regions"]:
            p = a.compile_plane(self.packet, a.panel_for(self.packet, row, [7, 13, 21]))
            x = a.issued(self.packet)
            self.assertEqual(x, (F(794, 6473), F(5679, 6473)))
            self.assertEqual(p.interval(x), (F(1588 * 7 + 11358 * 13, 12946),) * 2)
            for point, q in zip(a.VERTICES, (7, 13, 21), strict=True):
                self.assertEqual(p.interval(point), (q, q))
            out = p.describe([(F(1, 3), F(1, 6))])
            self.assertEqual(out["anchor_weights"], [["1/3", "1/6", "1/2"]])
            self.assertEqual(out["q_infinity_J_g"], ["15", "15"])
            self.assertEqual(out["hull_extrema_J_g"], ["7", "21"])
            self.assertEqual(out["slope_signs"], ["negative"] * 3)
            self.assertEqual(out["anchor_reserves_g"][2], [["12853/250"] * 2, ["17821/500"] * 2])
            self.assertFalse(out["admitted"])
            self.assertTrue(out["physical_use"]["fix"])

    def test_extensive_balance_unequal_mass_and_nonideal_liquid(self):
        mass = (F("51.412"), F("35.642"), F("12.946"))
        weights = tuple(map(F, ("156.269", "150.221", "158.285")))
        n, k, c = (m / w for m, w in zip(mass, weights, strict=True))

        def extensive(p):
            u, v = p
            liquid_m = c * u / (1 - F(1, 3))
            liquid_t = c * v / (1 - F(2, 5))
            dry_m = n - liquid_m / 3
            dry_t = k - liquid_t * F(2, 5)
            start = 500 * dry_m + 900 * dry_t + 4000 * liquid_m + 2000 * liquid_t + 800 * c * (1 - u - v)
            return (2500 - start) / sum(mass)

        # Round only the simulated anchor readings, then propagate that error.
        panel = a.panel_for(
            self.packet, self.packet["regions"][0], [round(float(extensive(v)), 9) for v in a.VERTICES]
        )
        for arm in panel["anchors"]:
            arm["error_J_g"] = "0.0000000005"
        model = a.compile_plane(self.packet, panel)
        for i in range(21):
            for j in range(21 - i):
                p = F(i, 20), F(j, 20)
                lo, hi = model.interval(p)
                self.assertTrue(lo <= extensive(p) <= hi)

    def test_partial_support_and_extreme_replacement(self):
        w = weighing()
        w["rows"]["M"].update(value="3", effects={})
        packet = a.support.replay(w)
        row = packet["regions"][0]
        cap = F(row["strict_caps"][0])
        for x in (1, cap):
            panel = a.panel_for(packet, row, [2, 4, 6], points=((x, 0), (0, 1), (0, 0)))
            with self.assertRaisesRegex(a.DomainError, "unsupported anchor"):
                a.compile_plane(packet, panel, w)
        panel = a.panel_for(packet, row, [2, 4, 6], points=((F(1, 4), 0), (0, 1), (0, 0)))
        plane = a.compile_plane(packet, panel, w)
        self.assertEqual(plane.interval((F(1, 8), F(1, 4))), (F(7, 2),) * 2)
        self.assertGreater(cap, F(1, 4))
        with self.assertRaisesRegex(a.DomainError, "hull"):
            plane.interval(((cap + F(1, 4)) / 2, 0))

    def test_wall_work_gain_and_carrier_only_transfers(self):
        self.panel.update(
            work_wall_J_g="0.1", area_difference_cm2="200", surface_enthalpy_J_m2="500", gain_bound="0.1"
        )
        plane = a.compile_plane(self.packet, self.panel)
        self.assertEqual(plane.interval((1, 0)), (F("6.1"), F("7.9")))
        readings = [
            {"g": value, "effects_g": {"drift": delta}}
            for value, delta in [("1.588", "0.1"), ("11.358", "-0.1"), ("0", "0")]
        ]
        positions = a.weighed_targets(readings, F("12.946"))
        self.assertEqual(positions[0], (F(1488, 12946), F(11458, 12946)))
        self.assertEqual(positions[1], (F(1688, 12946), F(11258, 12946)))
        self.assertEqual(
            plane.describe(positions)["q_infinity_J_g"],
            [str(plane.interval(positions[1])[0]), str(plane.interval(positions[0])[1])],
        )
        readings[0]["effects_g"]["drift"] = "0.2"
        with self.assertRaises(a.DomainError):
            a.weighed_targets(readings, F("12.946"))

    def test_controls_never_mutate_the_trusted_branches(self):
        self.panel["anchors"][0]["phases"]["M"]["liquid"][0] = "other"
        self.assertEqual(a.support.verify(self.packet), self.packet)
        with self.assertRaisesRegex(a.DomainError, "anchor state"):
            a.compile_plane(self.packet, self.panel)

    def test_no_inference_across_regimes(self):
        for field, wrong in (
            ("pure_saturated", False),
            ("carrier_liquid", False),
            ("wet_form", {"M": "different", "T": "assumed_T"}),
            ("work_corrected", False),
            ("pooled_state", "different"),
            ("loss_g", "0.01"),
            ("phases", {}),
            ("fraction_C", ["0", "1"]),
            ("fraction_C", ["51.412", "35.642"]),
        ):
            bad = deepcopy(self.panel)
            bad["anchors"][0][field] = wrong
            with self.subTest(field=field), self.assertRaises(a.DomainError) as error:
                a.compile_plane(self.packet, bad)
            self.assertTrue(error.exception.detail["fix"])
        for field, wrong in (
            ("time", "60"),
            ("surface_enthalpy_J_m2", None),
            ("pressure_kPa", 100),
            ("area_difference_cm2", "-1"),
            ("support_sha256", "stale"),
            ("bath_K", "280"),
        ):
            with self.subTest(field=field), self.assertRaises(a.DomainError):
                a.compile_plane(self.packet, dict(self.panel, **{field: wrong}))
        self.packet["regions"][0]["strict_caps"][0] = "100"
        with self.assertRaisesRegex(a.DomainError, "certificate differs"):
            a.compile_plane(self.packet, self.panel)

    def test_nonpositive_heat_and_gain_across_sign_change(self):
        panel = a.panel_for(self.packet, self.packet["regions"][0], [-2, 2, 0])
        panel["gain_bound"] = "1/4"
        model = a.compile_plane(self.packet, panel)
        self.assertEqual(model.interval((F(1, 2), F(1, 2))), (0, 0))
        self.assertEqual(model.describe([(1, 0)])["sign"], "negative")
        self.assertEqual(model.describe([(0, 0)])["sign"], "unresolved")


if __name__ == "__main__":
    unittest.main()
