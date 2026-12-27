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

    def test_search_again_only_if_removing_an_invisible_character_can_change_the_result(self):
        with mock.patch.object(review, "priority_words", wraps=review.priority_words) as search:
            text = "A newton.\n\n\n\nNot novelists.\n\nfirst\n\nfirst"
            self.assertEqual(list(review.passages("a.md", text)), ["first", "first"])
            search.assert_not_called()
        for mark in "\u200b\u2060\u00ad\ufeff":
            with self.subTest(mark=repr(mark)):
                hidden = f"claim pri{mark}ority"
                self.assertEqual(list(review.passages("a.md", hidden)), [hidden])

    def test_emit_log_and_fchem_git_rev_work_in_gitless_export_and_reject_bad_revs(self):
        import json
        import subprocess
        import notebook_log

        rev = "05edd31b1c5cbb7cdcac59e58b426d8080ad248d"
        folder = TemporaryDirectory(prefix="fchem-novelty-export-", dir=os.getenv("BIG_SCRATCH"))
        self.addCleanup(folder.cleanup)
        export_root = Path(folder.name)
        # Mirror only the files check_novelty needs (no .git directory).
        (export_root / "planning/tools").mkdir(parents=True)
        for name in ("check_novelty.py", "notebook_log.py"):
            (export_root / "planning/tools" / name).write_bytes((Path(review.__file__).parent / name).read_bytes())
        (export_root / "README.md").write_bytes((review.ROOT / "README.md").read_bytes())
        book = export_root / "docs/lab-notebook"
        for path in review.BOOK.rglob("*"):
            if path.suffix in (".md", ".html") and path.is_file():
                copy = book / path.relative_to(review.BOOK)
                copy.parent.mkdir(parents=True, exist_ok=True)
                copy.write_bytes(path.read_bytes())

        # The merge lane sets GIT_DIR, which would hand this export a history it must not have.
        base_env = {k: v for k, v in os.environ.items() if k != "FCHEM_GIT_REV" and not k.startswith("GIT_")}
        script = str(export_root / "planning/tools/check_novelty.py")

        # 1. Valid 40-hex FCHEM_GIT_REV + --emit-log succeeds in a git-less export without writing a log file.
        ok = subprocess.run([sys.executable, "-IB", script, "--emit-log"],
                            cwd=export_root, env=base_env | {"FCHEM_GIT_REV": rev},
                            capture_output=True, text=True, timeout=30, check=False)
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.assertIn("No finding of priority.", ok.stderr)
        rec = json.loads(ok.stdout)
        self.assertEqual(rec["git_rev"], rev)
        self.assertEqual(rec["outcome"], "PASS")
        self.assertEqual(rec["stage"], "FW-61.06/novelty")
        self.assertFalse((export_root / "docs/delivery/FW-61/log.jsonl").exists())

        # 2. Malformed FCHEM_GIT_REV fails closed (never accepts dirty or non-40-hex values).
        for bad in ("not-a-sha", rev[:12], rev + "-dirty", ""):
            with self.subTest(bad=bad):
                res = subprocess.run([sys.executable, "-IB", script, "--emit-log"],
                                     cwd=export_root, env=base_env | {"FCHEM_GIT_REV": bad},
                                     capture_output=True, text=True, timeout=30, check=False)
                self.assertNotEqual(res.returncode, 0)
                self.assertIn("FCHEM_GIT_REV", res.stderr)

        # 3. Unset FCHEM_GIT_REV with no .git directory still fails closed (never fabricates a revision).
        no_git = subprocess.run([sys.executable, "-IB", script, "--emit-log"],
                                cwd=export_root, env=base_env,
                                capture_output=True, text=True, timeout=30, check=False)
        self.assertNotEqual(no_git.returncode, 0)

        # 4. --emit-log and --no-log are mutually exclusive.
        both = subprocess.run([sys.executable, "-IB", script, "--emit-log", "--no-log"],
                              cwd=export_root, env=base_env | {"FCHEM_GIT_REV": rev},
                              capture_output=True, text=True, timeout=30, check=False)
        self.assertEqual(both.returncode, 2)
        self.assertIn("mutually exclusive", both.stderr)

        # Direct unit check on notebook_log._resolve_git_rev.
        with mock.patch.dict(os.environ, {"FCHEM_GIT_REV": rev}):
            self.assertEqual(notebook_log._resolve_git_rev(), rev)
        with mock.patch.dict(os.environ, {"FCHEM_GIT_REV": "bad"}):
            with self.assertRaises(ValueError):
                notebook_log._resolve_git_rev()


if __name__ == "__main__":
    unittest.main()
