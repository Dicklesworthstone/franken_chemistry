"""Build small synthetic commit graphs in fresh bare repositories on the scratch volume."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_freezes import BOOK, ROOT, History, validate


class Order(unittest.TestCase):
    def setUp(self):
        scratch = Path(os.environ["BUILD_SSD"])/"scratch"
        self.repo = Path(tempfile.mkdtemp(prefix="freeze-history.", dir=scratch))
        self.git("init", "--bare", "-q", "--initial-branch=main")

    def git(self, *args, data=b""):
        return subprocess.check_output(["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                                        *args], cwd=self.repo, input=data, timeout=10).strip().decode()

    def commit(self, files, *parents):
        tree = []
        for name, data in sorted(files.items()):
            oid = self.git("hash-object", "-w", "--stdin", data=data)
            tree.append(f"100644 blob {oid}\t{name}\n")
        inner = self.git("mktree", data="".join(tree).encode())
        outer = self.git("mktree", data=f"040000 tree {inner}\tbook\n".encode())
        return self.git("commit-tree", outer, *(a for p in parents for a in ("-p", p)), data=b"fixture\n")

    def check_tip(self, tip):
        self.git("update-ref", "refs/heads/main", tip, "0"*len(tip))
        return History(self.repo, "book").order("p", b"pred", "s", b"data")

    def test_correct(self):
        first = self.commit({"p": b"pred"})
        self.assertEqual(self.check_tip(self.commit({"p": b"pred", "s": b"data"}, first)), "ordered")

    def test_reverse(self):
        first = self.commit({"s": b"data"})
        self.assertNotEqual(self.check_tip(self.commit({"p": b"pred", "s": b"data"}, first)), "ordered")

    def test_same_commit(self):
        self.assertNotEqual(self.check_tip(self.commit({"p": b"pred", "s": b"data"})), "ordered")

    def test_restored_after_edit(self):
        first = self.commit({"p": b"pred"})
        edit = self.commit({"p": b"edit"}, first)
        self.assertEqual(self.check_tip(self.commit({"p": b"pred", "s": b"data"}, edit)), "prediction changed")

    def test_earlier_alias(self):
        first = self.commit({"other": b"data"})
        pred = self.commit({"p": b"pred"}, first)
        self.assertNotEqual(self.check_tip(self.commit({"p": b"pred", "s": b"data"}, pred)), "ordered")

    def test_lost_study_page(self):
        rows = tomllib.loads((BOOK/"FREEZES.toml").read_text())["trial"]
        truncated = [r for r in rows if r["page"] != "thermal-memory/extension/ACTIVITY.md"]
        self.assertLess(len(truncated), len(rows))
        with self.assertRaisesRegex(ValueError, "disclosure in thermal-memory/extension/ACTIVITY"):
            validate(truncated, BOOK, History(ROOT, "docs/lab-notebook"), set())

    def test_unrelated_branches(self):
        pred = self.commit({"p": b"pred"})
        scores = self.commit({"s": b"data"})
        self.assertNotEqual(self.check_tip(self.commit({"p": b"pred", "s": b"data"}, pred, scores)), "ordered")

    def test_summary_never_proves_outcome_order(self):
        row = next(r for r in tomllib.loads((BOOK/"FREEZES.toml").read_text())["trial"]
                   if r["id"] == "thermal-memory/extension/cold")
        actual = History(ROOT, "docs/lab-notebook")
        self.assertEqual(row["score_kind"], "summary")
        with self.assertRaisesRegex(ValueError, "no Git proof"):
            validate([dict(row, freeze="git")], BOOK, actual, set())
        with self.assertRaisesRegex(ValueError, "changed prediction"):
            validate([dict(row, prediction=dict(row["prediction"], sha256="0"*64))], BOOK, actual, set())


if __name__ == "__main__":
    unittest.main()
