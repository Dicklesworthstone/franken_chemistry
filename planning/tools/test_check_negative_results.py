"""Exercise the negative-result checker without changing any tracked input."""
from copy import deepcopy
from pathlib import Path
import sys
import tomllib
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_negative_results as checker


class Evidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.routes = tomllib.loads(checker.SOURCE.read_text())["route"]
        cls.ids = {r["bead"] for r in cls.routes}

    def test_wrong_hash_missing_file_and_outside_path(self):
        for field, value in (("sha256","0"*64), ("path","absent.md"), ("path","../delivery/LOG_SCHEMA.md")):
            records = deepcopy(self.routes)
            records[0]["evidence"][0][field] = value
            with self.assertRaises(ValueError):
                checker.validate(records, checker.render(records), self.ids)

    def test_missing_issue_and_empty_retry(self):
        records = deepcopy(self.routes)
        with self.assertRaisesRegex(ValueError, "missing Bead"):
            checker.validate(records, checker.render(records), self.ids-{records[0]["bead"]})
        records[0]["retry"] = " "
        with self.assertRaisesRegex(ValueError, "incomplete"):
            checker.validate(records, checker.render(records), self.ids)

    def test_drift_duplicate_and_actual_page(self):
        page = checker.PAGE.read_text()
        self.assertTrue(checker.validate(self.routes, page, self.ids))
        with self.assertRaisesRegex(ValueError, "page differs"):
            checker.validate(self.routes[1:], page, self.ids)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            checker.validate(self.routes+self.routes[:1], page, self.ids)


if __name__ == "__main__":
    unittest.main()
