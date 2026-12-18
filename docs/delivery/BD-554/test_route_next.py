"""Real synthetic decision stops and independent subset checks."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_next as n
import test_route_selection as fixture


class TestNext(unittest.TestCase):
    def test_all_questions(self):
        for key in n.QUESTIONS:
            for budget in (0, 1, 2, 3, 20):
                data = n.choose(key, dict(n.example(), budget=budget))
                choice = data["selection"]
                ids = choice["optima"][0]["assays"]
                self.assertFalse(data["simulation_recommended"])
                if budget < 2:
                    self.assertEqual(ids, [])
                    self.assertEqual(len(choice["optima"][0]["survivors"]), 1)
                else:
                    self.assertEqual(ids, ["reading", "reference"])
                    self.assertEqual(choice["minimum_separating_cost"], 2)
                    self.assertFalse(choice["stop"])
                self.assertEqual(data["discrimination"]["observations"]["simulation"]["class"], "null")
            self.assertTrue(n.choose(key, dict(n.example(), batch=1))["selection"]["stop"])
            self.assertTrue(
                n.choose(key, dict(n.example(), prices={"reading": [1, 30], "reference": None}))["selection"][
                    "stop"
                ]
            )
            selected = n.choose(key, dict(n.example(), batch=1, budget=3))
            self.assertEqual(selected["selection"]["optima"][0]["assays"], ["direct"])

    def test_replay_stops(self):
        req = fixture.request()
        lock = n.selection.freeze(req)
        for mode, status, question in (
            ("background", "conditional design", "early"),
            ("late", "conditional design", "heat"),
            ("solid", "negative", None),
            ("clear", "no opposing pair in catalog", None),
        ):
            result = n.replay(
                {
                    "request": req,
                    "resources": n.example(),
                    "commitment": lock["commitment"],
                    "release": fixture.release(req, lock, mode),
                }
            )
            self.assertEqual(result["status"], status)
            self.assertEqual(result["design"] and result["design"]["question"], question)
            self.assertFalse(result["physical_spend_authorized"])
        with self.assertRaises(n.DomainError):
            n.replay({"request": req, "resources": n.example()})

    def test_missing_load_and_phase_assay(self):
        req = fixture.request("no_load")
        result = n.replay({"request": req, "resources": n.example()})
        self.assertEqual(result["status"], "missing prerequisite")
        self.assertIsNone(result["design"])
        screen = req["screens"][n.selection.BATHS[0]]["screen"]
        screen["history"]["records"][0]["samples"] = []
        result = n.replay({"request": req, "resources": n.example()})
        self.assertEqual(result["design"]["question"], "liquid")
        req["screens"][n.selection.BATHS[0]]["screen"] = None
        result = n.replay({"request": req, "resources": n.example()})
        self.assertEqual(result["design"]["question"], "excess")
        self.assertEqual(result["deferred"], ["liquid"])


if __name__ == "__main__":
    unittest.main()
