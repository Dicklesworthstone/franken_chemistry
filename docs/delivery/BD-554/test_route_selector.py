"""Independent exhaustive oracle using one-dimensional interval intersections."""

import sys
import unittest
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_selector as s


def exhaustive(table, request):
    rows = table["rows"]
    names = sorted(k for k, v in request["prices"].items() if v)
    scores = {}
    for flags in product((False, True), repeat=len(names)):
        subset = tuple(k for k, f in zip(names, flags, strict=True) if f)
        cost = sum(request["prices"][k][0] for k in subset)
        elapsed = sum(request["prices"][k][1] for k in subset)
        if cost > request["budget"] or elapsed > request["wall_s"] or len(subset) > request["batch"]:
            continue
        losses = []
        for pair in table["opposite"]:
            low, high = F(-2), F(2)
            for name in subset:
                r = rows[name]
                difference = F(r["prediction"][pair["left"]]) - F(r["prediction"][pair["right"]])
                err = 2 * F(r["individual"])
                gain = F(r["shared"].get("heat_zero", "0"))
                if gain:
                    low = max(low, (difference - err) / gain)
                    high = min(high, (difference + err) / gain)
                elif abs(difference) > err:
                    high = low - 1
                    break
            if low <= high:
                losses.append(request["loss"][pair["decision"]])
        scores[subset] = (max(losses, default=0), len(losses), cost)
    score = min(scores.values())
    return score, {k for k, v in scores.items() if v == score}, len(scores)


class TestSelector(unittest.TestCase):
    def setUp(self):
        self.table = s.obs.catalog()
        self.req = s.example()

    def test_all_affordable_subsets(self):
        for limit in (0, 1, 4, 7, 8):
            req = dict(self.req, budget=limit)
            score, optima, n = exhaustive(self.table, req)
            actual = s.freeze(self.table, req)
            self.assertEqual({tuple(v["assays"]) for v in actual["optima"]}, optima)
            self.assertEqual((actual["worst_loss"], actual["enumerated"]), (score[0], n))
            self.assertEqual(actual["minimum_separating_cost"], 8 if limit == 8 else None)
            self.assertEqual(actual["decision"], "no-build")
            self.assertFalse(actual["admitted"])
        self.assertEqual(len(optima), 2)
        self.assertTrue(all({"zero", "heat"} <= set(o) for o in optima))
        self.assertEqual(actual["design_space"]["schema"], "fchem.oed.design-space.v1")

    def test_empty_unknown_and_time_limited(self):
        for args in ({"prices": {}}, {"prices": {"heat": None}}, {"prices": {"early": [10, 1]}}, {"wall_s": 20}):
            f = s.freeze(self.table, dict(self.req, **args))
            self.assertEqual(f["optima"][0]["assays"], [])
            self.assertEqual(len(f["optima"][0]["survivors"]), 12)
            self.assertEqual(f["worst_loss"], 4)
            self.assertTrue(f["stop"]["fix"])

    def test_repetition_does_not_remove_hidden_direction(self):
        rows = self.table["rows"]
        for count in (1, 2, 8):
            for alt in ("transverse", "heat"):
                self.assertIsNotNone(s.obs.joint([rows["line"]] * count, "base", alt))
        result = s.freeze(self.table, dict(self.req, prices={"line": [1, 1], "heat": [1, 1]}))
        self.assertTrue(any(v["decision"] == "heat" for v in result["optima"][0]["survivors"]))

    def test_commitment_and_resources(self):
        self.req.update(prices={"zero": [1, 10], "heat": [2, 20]}, batch=1)
        pin = s.freeze(self.table, self.req)["commitment"]
        self.assertEqual(s.verify(self.table, self.req, pin)["commitment"], pin)
        with self.assertRaises(s.DomainError):
            s.verify(self.table, dict(self.req, batch=2), pin)
        for key, val in (("loss", {}), ("wall_s", 3601), ("prices", {"heat": [True, 20]}), ("budget", False)):
            with self.assertRaises(s.DomainError):
                s.freeze(self.table, dict(self.req, **{key: val}))
        self.table["rows"]["heat"]["individual"] = "0"
        with self.assertRaises(s.DomainError):
            s.freeze(self.table, self.req)


if __name__ == "__main__":
    unittest.main()
