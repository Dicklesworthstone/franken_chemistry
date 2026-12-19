"""Exercise the priority-wording review against public sources and planted claims."""
import io
import os
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_novelty as review


class Wording(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.log = review.LOG.read_text()
        cls.approved = review.approvals(cls.log)
        cls.current = review.inventory(None, set(), [])

    def test_notebook_and_project_readme_have_current_reviews(self):
        for key, matches in self.current.items():
            self.assertTrue(matches)
            review.check(key, matches, self.approved)
        for study in ("thermal-memory", "surface", "acoustic"):
            section = self.log.split("### " + study + "\n", 1)[1].split("\n##", 1)[0]
            self.assertIn("https://", section)
            self.assertIn("Search via web index", section)
            self.assertIn("`", section)

    def test_adding_first_to_anotherwise_unchanged_results_page_fails(self):
        page = "surface/RESULTS.md"
        text = (review.BOOK / page).read_text()
        hits = self.current["notebook"]
        altered = [(p, value) for p, value in hits if p != page]
        altered.extend((page, v) for v in review.passages(page, text + "\n\nWe are the first to report this route."))
        altered.sort(key=lambda item: item[0])
        self.assertEqual(len(altered), len(hits) + 1)
        with self.assertRaisesRegex(ValueError, "unreviewed"):
            review.check("notebook", altered, self.approved)

    def test_the_command_exits_1_for_a_claim_added_to_a_copy_of_a_notebook_page(self):
        folder = TemporaryDirectory(prefix="fchem-novelty-", dir=os.getenv("BIG_SCRATCH"))
        self.addCleanup(folder.cleanup)
        book = Path(folder.name)
        for path in review.BOOK.rglob("*"):
            if path.suffix in (".md", ".html") and path.is_file():
                copy = book / path.relative_to(review.BOOK)
                copy.parent.mkdir(parents=True, exist_ok=True)
                copy.write_bytes(path.read_bytes())

        def run():
            out, err = io.StringIO(), io.StringIO()
            with (mock.patch.object(review, "BOOK", book), mock.patch.object(review, "LOG", book / review.LOG.name),
                  mock.patch.object(sys, "argv", ["check_novelty.py", "--no-log"]),
                  redirect_stdout(out), redirect_stderr(err)):
                return review.main(), err.getvalue()

        self.assertEqual(run(), (0, ""))
        page = book / "surface/RESULTS.md"
        page.write_text(page.read_text() + "\n\nThis is an unprecedented coating.\n")
        status, message = run()
        self.assertEqual(status, 1)
        self.assertIn("notebook: unreviewed priority wording", message)

    def test_changing_a_disclaimer_with_the_same_hit_count_is_rejected(self):
        before = [("study.html", "No new substance was isolated.")]
        approved = {"studies": (1, review.fingerprint(before))}
        review.check("studies", before, approved)
        for changed in ([("study.html", "A new substance was isolated.")],
                        [("elsewhere.html", before[0][1])], before * 2):
            with self.subTest(changed=changed), self.assertRaisesRegex(ValueError, "unreviewed"):
                review.check("studies", changed, approved)

    def test_html_headings_captions_and_page_descriptions_cannot_bypass_review(self):
        for text in ('<h1>Our <em>First</em> result</h1>', '<p>a no<b>vel</b> method</p>',
                     '<meta name="description" content="A breakthrough">', '<img alt="New substance">',
                     '<figcaption>FIRST-EVER</figcaption>', '<title>A previously unknown compound</title>'):
            with self.subTest(html=text):
                passages = list(review.passages("index.html", text))
                self.assertEqual(len(passages), 1)
                with self.assertRaisesRegex(ValueError, "unreviewed"):
                    review.check("website", [("index.html", passages[0])], {})
        self.assertEqual(list(review.passages("index.html", "<script>new Set()</script><style>.first{}</style>")), [])

    def test_missing_or_duplicate_scope_is_rejected(self):
        row = next(line for line in self.log.splitlines() if line.startswith("| plan |"))
        for text in (self.log.replace(row, ""), self.log + "\n" + row):
            with self.assertRaises(ValueError):
                review.approvals(text)

    def test_inline_metadata_and_formatting_cannot_hide_priority_claims(self):
        cases = [
            ('We claim pri&#x200b;ority.', ['We claim pri\u200bority.']),
            ('We claim\n\npriority.', ['We claim priority.']),
            ('New&#x200b;material', ['New\u200bmaterial']),
            ('A break&shy;through', ['A break\u00adthrough']),
            ('<p>We pion<span title="A new route">eer</span> this.</p>',
             ['A new route', 'We pioneer this.']),
            ('<i aria-description="Previously un&#x2060;known">film</i>', ['Previously un\u2060known']),
            ('<p>pion</p><p>eer</p><p>newton</p>', []),
        ]
        for html, expected in cases:
            with self.subTest(html=html):
                self.assertEqual(list(review.passages("study.html", html)), expected)


if __name__ == "__main__":
    unittest.main()
