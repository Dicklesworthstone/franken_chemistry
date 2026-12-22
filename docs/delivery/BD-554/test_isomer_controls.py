"""Expose nested public isomer controls to the research runner's non-recursive discovery."""

import unittest
from pathlib import Path

ISOMER = Path(__file__).resolve().parent / "isomer"
MECHANISM = ISOMER / "transfer" / "mechanism"
PUBLIC = {
    ISOMER: ("test_indicator.py", "test_indicator_readout.py"),
    MECHANISM: ("test_endpoint.py", "test_identity.py", "test_coexistence.py"),
}


def load_tests(_loader, _standard, _pattern):
    tests = unittest.TestSuite()
    for directory, names in PUBLIC.items():
        for name in names:
            suite = unittest.TestLoader().discover(str(directory), pattern=name)
            if not suite.countTestCases():
                raise ValueError(f"No public tests discovered in {name}")
            tests.addTests(suite)
    return tests


if __name__ == "__main__":
    unittest.main()
