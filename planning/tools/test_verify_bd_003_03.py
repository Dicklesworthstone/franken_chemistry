"""Exercise BD-003.03, its BD-070 ratification and the staged command in FW-51.08."""
import runpy
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
VERIFIER = runpy.run_path(str(HERE / "verify_bd_003_03.py"))
CHECK = VERIFIER["resource_rule"]
STATUS = VERIFIER["fchem_status"]
README = (HERE.parents[1] / "README.md").read_text(encoding="utf-8")
HISTORICAL = """## Installation

No release binary or installer exists yet: the three user-facing binaries — `fchem` and `fchemd` (from `fchem-cli`, M1)
and `fchem-mcp` (separate workspace `adapters/mcp/`, M2) — are not yet built (§44.2), and the plan does not yet specify
an installer or release channel.
"""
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


class CommandStatus(unittest.TestCase):
    def test_both_eras_and_reflow(self):
        for text in (HISTORICAL, README, README.replace("The\nplanned M1", "The planned M1"),
                     HISTORICAL.replace(", and the plan does not yet specify\nan installer or release channel", ""),
                     README.replace(", and the plan does not specify a release\nchannel", ""),
                     README.replace("\n", "\r\n")):
            self.assertTrue(STATUS(text))

    def test_release_and_staging_are_distinct(self):
        for old, new in (
            ("no installer or release yet", "a release available"),
            ("staged `fchem` command", "released `fchem` command"),
            ("planned M1 `fchem`", "planned M2 `fchem`"),
            ("`fchem` and `fchemd`", "`fchemd`"),
            ("M2 `fchem-mcp`", "M1 `fchem-mcp`"),
            ("do not exist yet", "exist now"),
            ("--manifest-path annex/Cargo.toml", "--manifest-path Cargo.toml"),
            ("```bash", "```text"),
            ("cargo build --release", "cargo build -p fchemd\ncargo build --release"),
            ("## Installation", "## Old instructions"),
        ):
            with self.subTest(old=old):
                self.assertIn(old, README)
                self.assertFalse(STATUS(README.replace(old, new)))

    def test_unrelated_or_conflicting_claims_do_not_count(self):
        elsewhere = "\n## Appendix\nThe `fchem` installer is not yet built.\n"
        for text in (
            elsewhere,
            HISTORICAL.replace("are not yet built", "are now built") + elsewhere,
            README.replace("do not exist yet", "ship today") + elsewhere,
            README + HISTORICAL,
            README.replace("## Installation", "## Installation\n\nAlready released."),
        ):
            self.assertFalse(STATUS(text))


if __name__ == "__main__":
    unittest.main()
