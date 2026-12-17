"""Grouped penalties, mutation challenges and process-boundary synthetic replays."""

import json
import subprocess
import sys
import unittest
from copy import deepcopy
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_scoring as s
from test_route_baseline import request


def example():
    req = request()
    for r in req["intake"]["pairs"]:
        r["cards"] = [[300, 15000]] * 2
    req["pre"] = s.b.pregrid(req["intake"])["commitment"]
    req["grid"] = [{"unit": "synthetic-unit-A", "x_A_mol_pct": i} for i in range(60, 88)]
    req["grid"].append({"unit": "synthetic-unit-B", "x_A_mol_pct": 50})
    frozen = s.b.freeze(**req)
    answers = []
    for code, t in frozen["events"].items():
        who = frozen["protocol"]["roster"][t["unit"]]["identity"]
        value = {
            "phase": "A",
            "minimum_K": "unresolved",
            "qeq_J_g": "failed",
            "q60_J_g": "censored",
            "liquidus_K": str(t["predictions"].get("ideal")) if t["unit"].endswith("-A") else "300",
        }[t["endpoint"]]
        answers.append({"event": code, "identity": deepcopy(who), "answer": value})
    return {"request": req, "forecast": frozen, "receipt": s.manifest(frozen, answers), "outcomes": answers}


def run(data, view="public"):
    r = subprocess.run(
        [sys.executable, "-IB", "-Werror", s.__file__],
        input=json.dumps(dict(data, view=view)).encode(),
        timeout=15,
        capture_output=True,
        check=False,
    )
    if r.returncode or r.stderr:
        raise AssertionError((r.returncode, r.stdout[:200], r.stderr[:200]))
    return json.loads(r.stdout)


class TestScore(unittest.TestCase):
    def test_grouping_can_reverse_a_point_win(self):
        result = s.score(**example())
        full = result["public"]["strata"]["full"]
        i, l = full["liquidus_K"]["ideal"], full["liquidus_K"]["linear"]
        self.assertLess(s.F(i["pooled_loss"]), s.F(l["pooled_loss"]))
        self.assertGreater(s.F(i["family_delta"]), 0)
        self.assertEqual(i["paired_families"], 2)
        low, high = map(s.F, i["leave_one_family_out"])
        self.assertLess(low, 0)
        self.assertGreater(high, 0)
        self.assertEqual((low + high) / 2, s.F(i["family_delta"]))
        self.assertEqual(len(result["private"]), 64)
        self.assertEqual(full["phase"]["majority"]["unavailable"], {"abstained": 1})
        self.assertEqual(full["phase"]["ideal"]["scored"], 28)

    def test_empty_groups_and_unavailable_denominators(self):
        data = example()
        for j, r in enumerate(data["outcomes"]):
            r["answer"] = s.UNAVAILABLE[j % len(s.UNAVAILABLE)]
        data["receipt"] = s.manifest(data["forecast"], data["outcomes"])
        result = run(data)
        for stratum in result["strata"].values():
            for methods in stratum.values():
                for r in methods.values():
                    self.assertEqual(r["attempted"], sum(r["unavailable"].values()))
                    self.assertEqual(r["paired_families"], 0)
                    self.assertIsNone(r["family_delta"])
                    self.assertIsNone(r["leave_one_family_out"])
        self.assertIsNone(result["strata"]["full"]["minimum_K"]["ideal"]["family_loss"])

    def test_idempotence_and_private_join(self):
        data = example()
        first = run(data, "private")
        data["outcomes"].reverse()
        self.assertEqual(run(data, "private"), first)
        public = run(data)
        self.assertEqual(first["public"], public)
        for r in data["outcomes"]:
            self.assertNotIn(r["event"], str(public))
            self.assertNotIn(r["identity"]["family"], str(public))
        self.assertFalse(public["admitted"])

    def test_unwitnessed_replay_and_mutations(self):
        data = example()
        self.assertEqual(run(dict(data, receipt=None, outcomes=None))["refusal"], s.c.NO_HOLDER)
        for bad in (
            "replay",
            "omission",
            "duplicate",
            "commit",
            "mask",
            "baseline",
            "authority",
            "lot",
            "preparation",
            "family",
            "answer",
        ):
            args = deepcopy(data)
            rows = args["outcomes"]
            first = next(iter(args["forecast"]["events"].values()))
            if bad == "replay":
                args["receipt"]["kind"] = "new"
            elif bad == "authority":
                args["receipt"]["authority"] = "confirmed"
            elif bad == "omission":
                rows.pop()
            elif bad == "duplicate":
                rows[-1] = rows[0]
            elif bad == "commit":
                args["forecast"]["commitment"] = "x"
            elif bad == "mask":
                first["high_disagreement"] = not first["high_disagreement"]
            elif bad == "baseline":
                first["predictions"].popitem()
            elif bad == "answer":
                rows[0]["answer"] = "missing"
            else:
                rows[-1]["identity"][bad] = rows[0]["identity"][bad]
            with self.subTest(bad=bad), self.assertRaises(s.b.DomainError):
                s.score(**args)


if __name__ == "__main__":
    unittest.main()
