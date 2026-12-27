"""Exercise forecast history on isolated Git graphs and the real public notebook."""
import contextlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_freezes import BOOK, ROOT, History, validate, verify_lock

# The fixture repositories ignore git's redirect variables. With an absolute GIT_DIR in the environment, as when
# testing in an export, `git init --bare` would turn that repository bare and the fixture commits would land in it.
GIT_REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


@contextlib.contextmanager
def without_git_redirects():
    saved = {name: os.environ.pop(name) for name in GIT_REDIRECTS if name in os.environ}
    try:
        yield
    finally:
        os.environ.update(saved)


class ForecastRecords(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = {row["id"]: row for row in tomllib.loads((BOOK / "FREEZES.toml").read_text())["trial"]}

    def test_shared_scorer_cannot_substitute_a_sibling_forecast(self):
        for left, right in (("webbook", "bradley"), ("series", "mixture")):
            a, b = (self.rows["thermal-memory/extension/" + key]["prediction"] for key in (left, right))
            self.assertEqual(a["lock"], b["lock"])
            data = (BOOK / a["lock"]).read_bytes()
            for item, sibling in ((a, b), (b, a)):
                with self.subTest(symbol=item["symbol"]):
                    verify_lock(item, data)
                    with self.assertRaisesRegex(ValueError, "forecast digest"):
                        verify_lock(dict(item, sha256=sibling["sha256"]), data)

    def test_lock_list_requires_the_output_path_and_a_single_digest(self):
        item = self.rows["pressure/primary"]["prediction"]
        data = (BOOK / item["lock"]).read_bytes()
        verify_lock(item, data)
        for bad in (data + b"\n" + data, data.replace(b"isolated/forecasts.json", b"isolated/other.json")):
            with self.assertRaisesRegex(ValueError, "forecast digest"):
                verify_lock(item, bad)

    def test_forecast_cli_distinguishes_summary_order_from_outcomes_and_logs_the_run(self):
        folder = Path(tempfile.mkdtemp(prefix="forecast-cli.", dir=Path(os.environ["BUILD_SSD"]) / "scratch"))

        def run(*args):
            return subprocess.run([sys.executable, "-IB", "-Werror", ROOT / "planning/tools/check_freezes.py",
                                   *args], cwd=folder, capture_output=True, text=True, timeout=60)

        ok = run("--json", "--log", "all.jsonl")
        self.assertEqual(ok.returncode, 0, ok.stderr)
        output = json.loads(ok.stdout)
        receipt = json.loads((folder / "all.jsonl").read_text())
        self.assertEqual((receipt["outcome"], receipt["detail"]["exit_code"]), ("PASS", 0))
        self.assertEqual(receipt["git_rev"], output["revision"])
        self.assertEqual(receipt["stage"], "FW-61.01/forecast-history")
        self.assertEqual(receipt["grants"], [])
        self.assertIn("docs/lab-notebook/FREEZES.toml", receipt["inputs"])
        self.assertEqual(receipt["detail"]["history"], output["notebook"]["history"])
        self.assertEqual(receipt["detail"]["trials"], len(self.rows))
        self.assertCountEqual([r["id"] for r in output["records"]], self.rows.keys())
        for record in output["records"]:
            source = self.rows[record["id"]]
            for key in ("score_kind", "freeze", "prediction", "score", "scope"):
                self.assertEqual(record[key], source[key], (record["id"], key))
            self.assertEqual(record["scope_origin"], "reconstructed after scoring")
            if source["score_kind"] != "outcomes":
                self.assertIs(record["outcomes_ordered"], False, record["id"])
            self.assertEqual(record["history"] == "digest only", "lock" in source["prediction"])

        self.assertEqual(output["notebook"]["reconstructed_scopes"], len(self.rows))
        key = "thermal-memory/extension/cold"
        single = run("--trial", key, "--log", "one.jsonl")
        self.assertEqual(single.returncode, 0, single.stderr)
        self.assertEqual(json.loads(single.stdout)["records"], [r for r in output["records"] if r["id"] == key])
        self.assertIn(key, json.loads((folder / "one.jsonl").read_text())["detail"]["command"])

        bad = run("--trial", key + "-missing", "--log", "missing.jsonl")
        self.assertEqual((bad.returncode, bad.stdout), (1, ""))
        self.assertIn("unknown trial", bad.stderr)
        failure = json.loads((folder / "missing.jsonl").read_text())
        self.assertEqual((failure["outcome"], failure["detail"]["exit_code"]), ("FAIL", 1))


    def test_scope_requires_both_axes_and_a_published_source_in_its_study(self):
        row = self.rows["surface/tension"]
        for field, bad in (("conditions", " "), ("population", ""), ("source", "ice/protocol.md"),
                           ("source", "surface/absent.md")):
            with self.subTest(field=field, bad=bad):
                changed = dict(row, scope={**row["scope"], field: bad})
                with self.assertRaisesRegex(ValueError, "scope|public checksum"):
                    validate([changed], BOOK, None, set())


class Order(unittest.TestCase):
    def setUp(self):
        scratch = Path(os.environ["BUILD_SSD"])/"scratch"
        self.repo = Path(tempfile.mkdtemp(prefix="freeze-history.", dir=scratch))
        self.git("init", "--bare", "-q", "--initial-branch=main")

    def git(self, *args, data=b""):
        env = {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
        return subprocess.check_output(["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                                        *args], cwd=self.repo, input=data, timeout=10, env=env).strip().decode()

    def order(self, *args, **kw):
        with without_git_redirects():
            return History(self.repo, "book").order(*args, **kw)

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
        return self.order("p", b"pred", "s", b"data")

    def test_correct(self):
        first = self.commit({"p": b"pred"})
        self.assertEqual(self.check_tip(self.commit({"p": b"pred", "s": b"data"}, first)), "ordered")

    def test_late_scope_cannot_turn_an_earlier_forecast_into_a_scoped_trial(self):
        early = self.commit({"p": b"pred"})
        later = self.commit({"p": b"pred", "scope": b"A and B"}, early)
        history = self.check_tip(self.commit({"p": b"pred", "scope": b"A and B", "s": b"data"}, later))
        self.assertEqual(history, "ordered")
        self.assertEqual(self.order("p", b"pred", "s", b"data", scope=("scope", b"A and B")),
                         "scope absent at prediction")

    def test_scope_narrowed_and_restored_is_still_a_change(self):
        full = {"p": b"pred", "scope": b"A and B"}
        early = self.commit(full)
        narrow = self.commit(dict(full, scope=b"A"), early)
        self.check_tip(self.commit(dict(full, s=b"data"), narrow))
        self.assertEqual(self.order("p", b"pred", "s", b"data", scope=("scope", b"A and B")),
                         "scope changed")

    def test_protocol_present_with_first_forecast_and_unchanged(self):
        full = {"p": b"pred", "scope": b"A and B"}
        self.check_tip(self.commit(dict(full, s=b"data"), self.commit(full)))
        self.assertEqual(self.order("p", b"pred", "s", b"data", scope=("scope", b"A and B")),
                         "ordered")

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

    def test_dag_reachability_and_blob_oid_match_git_oracle_without_order_subprocesses(self):
        root = self.commit({"p": b"pred"})
        left = self.commit({"p": b"pred", "l": b"1"}, root)
        right = self.commit({"p": b"pred", "r": b"2"}, root)
        orphan = self.commit({"o": b"3"})
        merge = self.commit({"p": b"pred", "l": b"1", "r": b"2"}, left, right)
        tip = self.commit({"p": b"pred", "l": b"1", "r": b"2", "o": b"3", "s": b"data"}, merge, orphan)
        self.git("update-ref", "refs/heads/main", tip, "0" * len(tip))
        with without_git_redirects():
            history = History(self.repo, "book")
            commits = [root, left, right, orphan, merge, tip]
            for a in commits:
                for b in commits:
                    env = {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
                    probe = subprocess.run(
                        ["git", "--no-replace-objects", "merge-base", "--is-ancestor", a, b],
                        cwd=self.repo,
                        env=env,
                        check=False,
                        timeout=10,
                    )
                    expected = a != b and probe.returncode == 0
                    self.assertEqual(history.precedes(a, b), expected, (a, b))
            for payload in (b"", b"hello\n", b"\x00\xffbinary\x00"):
                expected_oid = self.git("hash-object", "--stdin", data=payload).encode()
                self.assertEqual(history._blob_oid(payload), expected_oid)
            with patch.object(history, "git", side_effect=AssertionError("order() must not spawn git subprocesses")):
                self.assertEqual(history.order("p", b"pred", "s", b"data"), "ordered")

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
