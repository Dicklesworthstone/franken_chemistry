"""Check citation inventory scope and offline resolver behavior (FW-67.01–02)."""
import io
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory, mkdtemp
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
                result = check.fetch("10.9999" + "/planted")
            self.assertTrue(all(error.closed for error in errors))
            return result
        self.assertEqual(answers(404, 404), (None, "crossref HTTP 404; datacite HTTP 404"))
        self.assertEqual(answers(410, 404), (None, "crossref HTTP 410; datacite HTTP 404"))
        for codes in ((503,), (429,), (404, 503)):
            with self.subTest(codes=codes):
                record, why = answers(*codes)
                self.assertIsNone(record)
                self.assertIn("network error", why)  # resolve reports it for a retry and caches nothing

    def test_resolver_cases(self):
        self.assertEqual(check.resolve_self_test(), {})

    def test_fallback_closes_both_response_bodies(self):
        # Keep the exception alive so finalization cannot hide a leaked Crossref response.
        first = io.BytesIO(b"gone")
        missing = urllib.error.HTTPError("https://example.org", 410, "", None, first)
        self.addCleanup(missing.close)
        second = io.BytesIO(b'{"data":{"attributes":{"titles":[{"title":"Supplement"}]}}}')
        self.addCleanup(second.close)
        with mock.patch("urllib.request.urlopen", side_effect=[missing, second]):
            record, why = check.fetch("10.9999" + "/planted")
        self.assertIsNone(why)
        self.assertEqual((record["source"], record["title"]), ("datacite", "Supplement"))
        self.assertTrue(first.closed)
        self.assertTrue(second.closed)

    def test_failed_fetch_does_not_change_cache_or_masquerade_as_offline(self):
        base = "10.9999" + "/sample1"
        supports = [base + ".s001", base + ".s002"]
        transient = "10.9999" + "/sample2"
        prior = [{"doi": doi, "not_found": "HTTP 404"} for doi in supports + ["unrelated"]]
        paths = ("OUT", "CACHE", "RESOLUTION", "REPORT")
        root = Path(mkdtemp(prefix="fchem-citation-"))
        with mock.patch.multiple(check, **{name: root / name for name in paths}):
            check.OUT.write_text(json.dumps({"dois": [{"doi": d, "sites": []} for d in [*supports, transient]]}))
            check.CACHE.write_text(json.dumps(prior))
            with mock.patch.object(check, "fetch", return_value=(None, "crossref network error: HTTP 503")) as get:
                _, errors = check.resolve(False)
                self.assertEqual(get.call_args_list, [mock.call(transient), mock.call(base)])
                self.assertEqual(len(errors), 2)
                self.assertIn(transient, errors[0])
                self.assertIn(base, errors[1])
                result = json.loads(check.RESOLUTION.read_text())
                self.assertIn("network error", result[-1]["reason"])
                self.assertEqual(result[0]["reason"], "HTTP 404")
                self.assertEqual(json.loads(check.CACHE.read_text()), prior)
                get.reset_mock()
                check.resolve(True)
                get.assert_not_called()
                self.assertEqual(json.loads(check.CACHE.read_text()), prior)


if __name__ == "__main__":
    unittest.main()
