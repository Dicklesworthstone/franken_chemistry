"""Unittest entry for activate_gates.py's self-tests (FW-75.01, BD-063.11).

The self-tests cover the per-command timing lines, the queue wait, the refresh-time bounds, the read-trace parser and
how a test id splits into a cargo target. They start no rch job. Run with
`python3 -I docs/delivery/records/test_activate_gates.py` or `activate_gates.py --test`.
"""
from __future__ import annotations

import contextlib
import io
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import activate_gates  # noqa: E402


class SelfTest(unittest.TestCase):
    def test_timing_and_receipt_self_tests_pass(self) -> None:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = activate_gates.self_test()
        self.assertEqual(code, 0, out.getvalue())
        self.assertIn("activate_gates: all self-tests pass", out.getvalue())


if __name__ == "__main__":
    unittest.main()
