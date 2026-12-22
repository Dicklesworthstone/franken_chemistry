"""Check the original BD-003.03 policy and the BD-070 successor without changing either document."""
import runpy
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
CHECK = runpy.run_path(str(HERE / "verify_bd_003_03.py"))["resource_rule"]
CURRENT = (HERE.parents[1] / "AGENTS.md").read_text(encoding="utf-8")
START, SEPARATOR, REST = CURRENT.partition("Governing ruling (")
LEGACY = START + "Default: binding, no chains.\n\n---\n"


class ResourceRule(unittest.TestCase):
    def test_initial_and_ratified_binding_rule(self):
        self.assertTrue(SEPARATOR)
        for text in (CURRENT, LEGACY, CURRENT.replace("binding,\nno chains", "binding, no chains")):
            self.assertEqual(CHECK(text), (True, True))

    def test_limits_and_retries_are_not_substring_matches(self):
        for old, new in (
            ("16 GiB", "116 GiB"), ("8 cores", "18 cores"), ("3600 s", "13600 s"),
            ("≤ 8", "≥ 8"), ("builds and tests included", "builds and tests excluded"),
            ("cumulatively", "separately"), ("cumulatively", "cumulatively unless retried"),
        ):
            with self.subTest(old=old, new=new):
                self.assertFalse(CHECK(CURRENT.replace(old, new))[0])

    def test_delegation_no_chains_and_typed_refusal(self):
        for old, new in (
            ("ADR-124", "ADR-125"), ("OPEN-OWN-02", "OPEN-OWN-04"), ("no chains", "chains allowed"),
            ("ratified", "revoked"), ("binding,", "advisory,"), ("refuse", "accept"),
            ("need the owner's written approval", "need no approval"),
            ("FCHEM-SUB-CAMPAIGN-UNAPPROVED", "FCHEM-SUB-CAMPAIGN-BUDGET"),
        ):
            with self.subTest(old=old):
                self.assertFalse(CHECK(CURRENT.replace(old, new))[1])
        self.assertFalse(CHECK(LEGACY.replace("no chains.", "chains allowed."))[1])

    def test_unrelated_headings_and_duplicates_cannot_restore_a_rule(self):
        self.assertEqual(CHECK(LEGACY.replace("## RULE 1.1 ", "## RULE 1.10 ")), (False, False))
        self.assertEqual(CHECK(CURRENT + "\n## RULE 1.1\nWaived.\n"), (False, False))
        self.assertEqual(CHECK(CURRENT + "\n## RULE 1.1"), (False, False))
        self.assertFalse(CHECK(START + "Waived.\n## Example\nDefault: binding, no chains.\n")[1])
        self.assertFalse(CHECK(LEGACY + "Default: not binding.\n")[1])


if __name__ == "__main__":
    unittest.main()
