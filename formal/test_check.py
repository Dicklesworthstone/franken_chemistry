"""FW-59.01: the formal/ gate passes the library and each planted file fails exactly the layers it targets.

Run: python3 -IB formal/test_check.py (needs elan and the mathlib cache: see formal/README.md).
The hidden-sorry case is what shows the axiom audit is load-bearing: the token scan cannot see it.
"""

import subprocess
import sys
import unittest
from pathlib import Path

FORMAL = Path(__file__).resolve().parent
PLANTED = FORMAL / "planted"
MODE = ["--source"] if "--source" in sys.argv else []

# planted file -> the layers that must fail on it (every other layer must pass)
EXPECTED = {
    "sorry_theorem.lean": {"source", "audit"},
    "declared_axiom.lean": {"source", "audit"},
    "hidden_sorry.lean": {"audit"},
    "missing_statement_id.lean": {"statement"},
    "unknown_plan_id.lean": {"statement"},
}


def check(*args: str) -> tuple[int, dict[str, str], str]:
    p = subprocess.run(
        [sys.executable, "-IB", str(FORMAL / "check.py"), *MODE, *args], capture_output=True, text=True, timeout=3600
    )
    layers = {}
    for line in p.stdout.splitlines():
        name, sep, rest = line.partition(": ")
        if sep and name in ("source", "audit", "statement"):
            layers[name] = rest.split()[0]
    return p.returncode, layers, p.stdout + p.stderr


class FormalGate(unittest.TestCase):
    def test_library_passes_every_layer(self):
        code, layers, out = check()
        self.assertEqual(code, 0, out)
        self.assertEqual(layers, {"source": "PASS", "audit": "PASS", "statement": "PASS"}, out)
        self.assertNotIn("theorems=0", out)
        self.assertIn("axioms FChem.Binary64.molarMass_binary64:", out)

    def test_each_planted_file_fails_exactly_its_layers(self):
        self.assertEqual(sorted(p.name for p in PLANTED.glob("*.lean")), sorted(EXPECTED))
        for name, failing in EXPECTED.items():
            with self.subTest(planted=name):
                code, layers, out = check("--planted", str(PLANTED / name))
                self.assertEqual(code, 1, out)
                want = {k: ("FAIL" if k in failing else "PASS") for k in ("source", "audit", "statement")}
                self.assertEqual(layers, want, out)


if __name__ == "__main__":
    unittest.main(argv=[arg for arg in sys.argv if arg != "--source"])
