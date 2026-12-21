"""Check what the citation inventory reads (FW-67.01)."""
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest import mock
import urllib.error

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_citations as check


class Citations(unittest.TestCase):
    def test_planted_dois(self):
        self.assertEqual(check.self_test(), {})

    def test_delivery_records_are_read_and_the_tools_own_output_is_not(self):
        read = ("README.md", "docs/delivery/BD-014_SERIES.md", "docs/delivery/BD-554/README.md", "docs/lab-notebook/a.md",
                "docs/rigor/citations/errata.toml", "web/src/page.ts")
        unread = ("docs/delivery/FW-67/doi-resolution.md", "docs/rigor/citations/inventory.json", "crates/a/target/x.md",
                  "web/out/page.html")
        with TemporaryDirectory() as folder:
            root = Path(folder)
            for name in read + unread:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text("text\n")
            self.assertEqual(sorted(name for name, _ in check.files(root)), sorted(read))

    def test_only_not_found_counts_as_unresolved(self):
        def answers(*codes):
            errors = [urllib.error.HTTPError("https://example.org", code, "", None, None) for code in codes]
            with mock.patch("urllib.request.urlopen", side_effect=errors):
                return check.fetch("10.9999" + "/planted")
        self.assertEqual(answers(404, 404), (None, "crossref HTTP 404; datacite HTTP 404"))
        for codes in ((503,), (429,), (404, 503)):
            with self.subTest(codes=codes):
                record, why = answers(*codes)
                self.assertIsNone(record)
                self.assertIn("network error", why)  # resolve reports it for a retry and caches nothing

    def test_resolver_cases(self):
        self.assertEqual(check.resolve_self_test(), {})


if __name__ == "__main__":
    unittest.main()
