"""Invariance and analytical end points for the two forecast stages."""

import json
import subprocess
import sys
import unittest
from copy import deepcopy
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_baseline as b


def request():
    intake = {
        "origin": "synthetic",
        "parameter_family": "fixed-regular-500",
        "pairs": [{"label": g, "cards": v} for g, v in zip("AB", b.c.design()["cards"], strict=True)],
    }
    return {"intake": intake, "pre": b.pregrid(intake)["commitment"], "grid": b.c.synthetic_grid()}


def cli(data, rc=0):
    r = subprocess.run(
        [sys.executable, "-IB", "-Werror", b.__file__],
        input=json.dumps(data).encode(),
        capture_output=True,
        check=False,
        timeout=15,
    )
    if r.returncode != rc or r.stderr:
        raise AssertionError((r.returncode, r.stderr, r.stdout[:200]))
    return json.loads(r.stdout)


class TestBaseline(unittest.TestCase):
    def test_two_locks_match_and_permutations(self):
        req = request()
        frozen = cli(req)
        self.assertEqual(frozen["pre"], cli({"intake": req["intake"]})["commitment"])
        self.assertEqual(
            frozen["denominators"]["full"],
            {"minimum_K": 2, "liquidus_K": 6, "phase": 6, "q60_J_g": 2, "qeq_J_g": 2},
        )
        self.assertEqual(frozen["denominators"]["high_disagreement"]["phase"], 3)
        req["intake"]["pairs"].reverse()
        req["grid"].reverse()
        with patch.object(b.c, "synthetic_outcomes", side_effect=AssertionError):
            self.assertEqual(b.c.encode(b.freeze(**req)), b.c.encode(frozen))
        self.assertFalse(frozen["admitted"])
        bad = deepcopy(frozen)
        entry = next(iter(bad["events"].values()))
        entry["high_disagreement"] = not entry["high_disagreement"]
        with self.assertRaises(b.DomainError):
            b.verify(req, bad)

    def test_scoring_method_is_pinned_before_coordinates(self):
        req = request()
        read = Path.read_bytes

        def changed(path):
            data = read(path)
            return data + b"changed" if path.name == "route_scoring.py" else data

        with patch.object(Path, "read_bytes", changed), self.assertRaises(b.DomainError):
            b.freeze(**req)

    def test_majority_only_empty_subset_and_tie(self):
        req = request()
        req["intake"]["pairs"] = [{"label": "A", "cards": [[300, 15000]] * 2}]
        req["pre"] = b.pregrid(req["intake"])["commitment"]
        req["grid"] = [{"unit": "synthetic-unit-A", "x_A_mol_pct": x} for x in (*range(1, 15), *range(86, 100))]
        result = b.freeze(**req)
        phases = [e for e in result["events"].values() if e["endpoint"] == "phase"]
        self.assertEqual(len(phases), 28)
        self.assertTrue(all(len(set(e["predictions"].values())) == 1 for e in phases))
        self.assertEqual(sum(result["denominators"]["high_disagreement"].values()), 0)
        req["grid"].append({"unit": "synthetic-unit-A", "x_A_mol_pct": 50})
        e = next(
            r for r in b.freeze(**req)["events"].values() if r["endpoint"] == "phase" and r["x_A_mol_pct"] == 50
        )
        self.assertEqual(set(e["predictions"].values()), {None})

    def test_minority_phase_and_independent_parameter(self):
        req = request()
        event = next(
            e for e in b.freeze(**req)["events"].values() if e["endpoint"] == "phase" and e["x_A_mol_pct"] == 40
        )
        self.assertEqual(event["predictions"]["majority"], "B")
        self.assertEqual(event["predictions"]["ideal"], "A")
        for change in ("B", "unknown"):
            with self.assertRaises(b.DomainError):
                b.pregrid(dict(req["intake"], parameter_family=change))
        req["intake"]["pairs"][0]["cards"][0][0] += 1
        with self.assertRaises(b.DomainError):
            b.freeze(**req)

    def test_no_reveal_fields_or_duplicates(self):
        req = request()
        for field in ("phase", "liquidus_K", "order", "answer_range", "censored", "minimum_K", "source"):
            bad = deepcopy(req)
            bad["grid"][0][field] = "leaked"
            with self.assertRaises(b.DomainError):
                b.freeze(**bad)
        with self.assertRaises(b.DomainError):
            b.freeze(**dict(req, grid=req["grid"] * 2))
        self.assertEqual(cli(dict(req, outcomes=None), 2)["refusal"], b.c.LEAK)
        with self.assertRaises(b.DomainError):
            b.freeze(**dict(req, pre=None))
        req["intake"]["pairs"][1]["label"] = "A"
        with self.assertRaises(b.DomainError):
            b.pregrid(req["intake"])


if __name__ == "__main__":
    unittest.main()
