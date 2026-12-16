"""Check the actual README and plant drift in each part of its standards inventory."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_standards as standards


class Standards(unittest.TestCase):
    readme = standards.README.read_text()
    guide = standards.GUIDE.read_text()

    def test_public_names_and_live_codes_are_accounted_for(self):
        rows, named = standards.check(self.readme, self.guide)
        self.assertGreaterEqual(rows, named)
        self.assertGreaterEqual(named, 14)
        for name in standards.LIVE | standards.PLANNED:
            without = "\n".join(line for line in self.guide.splitlines() if not line.startswith(f"| {name} |"))
            with self.subTest(missing=name), self.assertRaisesRegex(ValueError, name):
                standards.check(self.readme, without)

    def test_unlisted_standards_and_incorrect_editions_fail(self):
        for declaration in ["PDB", "XYZQ format", "ISO 12345", "ASTM D123", "CODATA 2018", "CIAAW 2021"]:
            with self.subTest(declaration=declaration), self.assertRaises(ValueError):
                standards.check(self.readme + "\n" + declaration, self.guide)
        with self.assertRaisesRegex(ValueError, "CTfile"):
            standards.check(self.readme.replace("CTfile import is planned", "CTfile import is supported"), self.guide)

    def test_planned_code_cannot_be_promoted_to_running_reader(self):
        bad = self.guide.replace("FCHEM-IO-SMILES-SYNTAX", "FCHEM-IO-CIF-DISORDER")
        with self.assertRaisesRegex(ValueError, "OpenSMILES"):
            standards.check(self.readme, bad)


if __name__ == "__main__":
    unittest.main()
