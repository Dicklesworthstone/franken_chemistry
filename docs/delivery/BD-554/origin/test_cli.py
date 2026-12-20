"""Exercise real phase-study entry points with valid and conflicting records."""

import json
import subprocess
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
N2 = HERE / "frozen/N2"


class Commands(unittest.TestCase):
    def invoke(self, command, *args, data=b""):
        return subprocess.run(
            [sys.executable, "-IB", "-Werror", HERE / command, *args],
            input=data,
            capture_output=True,
            timeout=60,
            check=False,
        )

    def rejected(self, result):
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertEqual(result.stdout, b"")
        reason = json.loads(result.stderr)
        self.assertEqual(reason["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertEqual(reason["colour"], "Estimated")
        self.assertIs(reason["admitted"], False)
        self.assertEqual(reason["grants"], [])
        self.assertTrue(reason["fix"])
        return reason["cause"]

    def test_incompatible_surfaces_produce_no_forecast(self):
        primary = N2 / "primary.cp.json"
        angular = json.loads((N2 / "angular.cp.json").read_bytes())
        for fault in ("source", "bond", "core"):
            row = json.loads(json.dumps(angular))
            if fault == "source":
                row["molecule"]["wasm_sha256"] = "a" * 64
            elif fault == "bond":
                row["bond_A"] += 0.001
            else:
                row["frozen_core_per_N"] = True
            with self.subTest(fault=fault):
                self.rejected(
                    self.invoke("forecast.py", primary, "/dev/stdin", data=json.dumps(row).encode())
                )

    def test_duplicate_reference_is_a_refusal(self):
        data = b'{"species":"N2","phase":{"Tc_K":{},"Pc_bar":{},"Tb_K":{},"Tb_K":{}}}'
        result = self.invoke("score.py", N2 / "forecast.json", "/dev/stdin", data=data)
        self.assertEqual(self.rejected(result), "duplicate JSON key")

    def test_valid_surface_replays(self):
        result = self.invoke("forecast.py", *(N2 / f"{s}.cp.json" for s in ("primary", "angular", "basis")))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stderr, b"")
        self.assertEqual(
            json.loads(result.stdout)["input_sha256"],
            json.loads((N2 / "forecast.json").read_bytes())["input_sha256"],
        )

    def test_directory_is_not_an_output_file(self):
        self.assertEqual(self.rejected(self.invoke("explore.py", HERE)), "cannot create diagram")


if __name__ == "__main__":
    unittest.main(verbosity=2)
