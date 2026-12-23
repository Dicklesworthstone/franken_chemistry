#!/usr/bin/env python3
"""Regression tests for fc-bd-001-u7vke: throwaway git fixtures ignore an outer GIT_DIR.

With an absolute GIT_DIR in the environment, as when a git-archive export names its history that way, the fixture
repositories of five scripts once wrote to the repository GIT_DIR named. test_check_freezes.py turned it bare,
test_keeper.py moved its main and replaced its index, check_pubchem_raw_ignored.py staged a planted file, and the
two source-admission verifiers moved main and rewrote user.email (15ad9565 fixed all five).

Each test points GIT_DIR at a victim repository, drives one script's fixture code, and requires every file under
the victim's .git to be byte-identical afterwards. The two verifiers need an xtask binary and upstream checkouts to
run whole, and verify_bd_005_03 runs on import, so their git helpers are taken from the source and called directly.
"""

from __future__ import annotations

import ast
import hashlib
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
GIT_REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


def quiet_env() -> dict[str, str]:
    env = {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
    env.update(GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_SYSTEM="/dev/null")
    return env


def make_victim(base: pathlib.Path) -> pathlib.Path:
    """A repository with one commit on main and its own user.email; returns its .git directory."""
    work = base / "victim"
    work.mkdir()
    for args in (["init", "-q", "-b", "main"], ["config", "user.email", "victim@example.invalid"],
                 ["config", "user.name", "victim"], ["commit", "-q", "--allow-empty", "-m", "victim"]):
        subprocess.run(["git", *args], cwd=work, env=quiet_env(), check=True, capture_output=True)
    return work / ".git"


def snapshot(git_dir: pathlib.Path) -> dict[str, str]:
    return {str(p.relative_to(git_dir)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(git_dir.rglob("*")) if p.is_file()}


def literal_constant(node: ast.stmt) -> bool:
    """`NAME = <literal>` at top level, such as GIT_REDIRECTS."""
    if not (isinstance(node, ast.Assign) and all(isinstance(t, ast.Name) and t.id.isupper() for t in node.targets)):
        return False
    try:
        ast.literal_eval(node.value)
    except (ValueError, TypeError, SyntaxError, MemoryError, RecursionError):
        return False
    return True


def helper(script: str, name: str):
    """The top-level function `name` of `script` and the constants it may read, without running the rest."""
    tree = ast.parse((ROOT / script).read_text(encoding="utf-8"), filename=script)
    picked = [node for node in tree.body
              if (isinstance(node, ast.FunctionDef) and node.name == name) or literal_constant(node)]
    if not any(isinstance(node, ast.FunctionDef) for node in picked):
        raise AssertionError(f"{script} has no top-level {name}()")
    ns = {"os": os, "subprocess": subprocess, "pathlib": pathlib, "__name__": "helper"}
    exec(compile(ast.Module(body=picked, type_ignores=[]), script, "exec"), ns)
    ns["WORKSPACE"] = ROOT
    return ns[name]


class FixtureGitIgnoresOuterGitDir(unittest.TestCase):
    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        base = pathlib.Path(tmp.name)
        self.victim = make_victim(base)
        self.before = snapshot(self.victim)
        self.scratch = base / "scratch"
        self.scratch.mkdir()
        saved = {k: os.environ.pop(k) for k in GIT_REDIRECTS if k in os.environ}
        self.addCleanup(os.environ.update, saved)
        os.environ["GIT_DIR"] = str(self.victim)
        self.addCleanup(os.environ.pop, "GIT_DIR", None)

    def assert_victim_intact(self) -> None:
        self.assertEqual(snapshot(self.victim), self.before, "a fixture wrote to the repository that GIT_DIR names")

    def assert_one_test_passes(self, script: str, test: str) -> None:
        # One test that builds the suite's fixture repository; the whole suites take minutes.
        p = subprocess.run([sys.executable, "-IB", str(ROOT / script), test], cwd=ROOT, env=dict(os.environ),
                           capture_output=True, text=True, timeout=300)
        self.assert_victim_intact()
        self.assertEqual(p.returncode, 0, f"{script} {test}:\n{p.stderr[-2000:]}")
        self.assertRegex(p.stderr, r"(?m)^Ran 1 test\b")

    def test_check_freezes_order_fixture(self) -> None:
        self.assert_one_test_passes("planning/tools/test_check_freezes.py", "Order.test_correct")

    def test_keeper_history_fixture(self) -> None:
        self.assert_one_test_passes("docs/delivery/FW-75/test_keeper.py",
                                    "Digests.test_receipt_only_and_unrelated_commits_keep_every_digest")

    def test_check_pubchem_raw_ignored_git(self) -> None:
        git = helper("planning/tools/check_pubchem_raw_ignored.py", "git")
        init = git(self.scratch, "init", "-q")
        blob = git(self.scratch, "hash-object", "-w", "--stdin", data="planted\n")
        index = git(self.scratch, "update-index", "--add", "--cacheinfo",
                    f"100644,{blob.stdout.strip()},cache/raw/pubchem/planted.csv")
        self.assert_victim_intact()
        for p in (init, blob, index):
            self.assertEqual(p.returncode, 0, p.stderr)
        self.assertTrue((self.scratch / ".git" / "index").is_file())

    def origin(self, script: str) -> None:
        run = helper(script, "run")
        calls = [(args, run(args, cwd=str(self.scratch)))
                 for args in (["git", "init", "-q", "-b", "main"], ["git", "config", "user.email", "test@example.com"],
                              ["git", "config", "user.name", "Fchem Test"],
                              ["git", "commit", "-q", "--allow-empty", "-m", "o"])]
        self.assert_victim_intact()
        for args, (rc, _out, err) in calls:
            self.assertEqual(rc, 0, f"{args}: {err.decode(errors='replace')}")
        self.assertTrue((self.scratch / ".git" / "refs" / "heads" / "main").is_file())

    def test_verify_bd_005_03_source_admission_run(self) -> None:
        self.origin("planning/tools/verify_bd_005_03_source_admission.py")

    def test_verify_bd_008_02_source_admission_run(self) -> None:
        self.origin("planning/tools/verify_bd_008_02_source_admission.py")


if __name__ == "__main__":
    unittest.main(verbosity=2)
