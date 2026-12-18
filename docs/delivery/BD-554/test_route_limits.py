"""Complete CLI paths and local mutations confined to the negative controls."""

import json
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_limits as r
from test_route_association import release


def invoke(path, *args, data=None, code=0):
    p = subprocess.run(
        [sys.executable, "-IB", "-Werror", path, *args],
        input=json.dumps(data).encode(),
        capture_output=True,
        check=False,
        timeout=20,
    )
    if p.returncode != code or p.stderr:
        raise AssertionError((p.returncode, p.stderr, p.stdout[:360]))
    result = json.loads(p.stdout)
    if result["colour"] != "Estimated" or result["admitted"] or result["grants"]:
        raise AssertionError("grant")
    return result


class Limits(unittest.TestCase):
    def test_complete_paths(self):
        self.assertEqual(invoke(r.__file__, "--example"), r.suite())
        self.assertEqual(len(invoke(r.e.__file__)["corners"]), 4)
        self.assertEqual(invoke(r.v.__file__, "--example")["rank"], 3)
        frozen = invoke(r.a.__file__, "--freeze")
        out = invoke(r.a.__file__, data={"commitment": frozen["commitment"], "release": release()})
        self.assertIsNone(out["surviving_control"])
        self.assertEqual(invoke(r.t.__file__, "--example")["crossover_mm"], [4, 8])
        self.assertIn("qualified", invoke(r.__file__, "--real", code=2)["cause"])

    def test_disabled_guards_cannot_pass(self):
        modules = {
            "mixing": r.e,
            "origin": r.e,
            "singular": r.v,
            "basis": r.v,
            "entropy": r.t,
            "resolution": r.t,
            "budget": r.t,
        }
        for scenario, (expected, op) in r.adverse().items():
            self.assertTrue(r.rejection(expected, op)["fix"])

            def omit(ok, message, fix, *, skip=expected):
                if message != skip:
                    r.check(ok, message, fix)

            with (
                self.subTest(scenario=scenario),
                patch.object(modules[scenario], "check", omit),
                self.assertRaisesRegex(r.DomainError, "negative control accepted|incorrect refusal reason"),
            ):
                r.rejection(expected, op)

    def test_confounded_winner_mutation(self):
        actual = r.a.compare

        def wrongly_resolve(*args):
            return dict(actual(*args), surviving_control="directional", stop=None)

        with patch.object(r.a, "compare", wrongly_resolve), self.assertRaisesRegex(r.DomainError, "confounder"):
            r.swap()


if __name__ == "__main__":
    unittest.main()
