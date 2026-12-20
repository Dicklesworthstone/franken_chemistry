"""Run both pre-reveal command lines intact, including their original numerical tests."""

import hashlib
import subprocess
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


class FrozenForecasts(unittest.TestCase):
    def replay(self, species):
        base = HERE / "frozen" / species
        for line in (base / "files.sha256").read_text().splitlines():
            digest, name = line.split()
            self.assertEqual(hashlib.sha256((base / name).read_bytes()).hexdigest(), digest, name)
        files = [base / f"{name}.cp.json" for name in ("primary", "angular", "basis")]

        def invoke(program):
            result = subprocess.run(
                [sys.executable, "-IB", "-Werror", HERE / program, *files],
                capture_output=True,
                timeout=90,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr.decode())
            return result

        controls = invoke("check.py")
        self.assertIn(b"test_replay", controls.stderr)
        self.assertIn(b"Ran 9 tests", controls.stderr)
        self.assertEqual(invoke("forecast.py").stdout, (base / "forecast.json").read_bytes())

    def test_nitrogen(self):
        self.replay("N2")

    def test_hydrogen(self):
        self.replay("H2")


if __name__ == "__main__":
    unittest.main()
