#!/usr/bin/env python3
"""Unit, planted-defect, and keeper-agreement tests for `docs/delivery/FW-75/void_check.py` (FW-75.03)."""
from __future__ import annotations

import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import keeper as K  # noqa: E402
import void_check as VC  # noqa: E402

GIT_REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_PREFIX")

GATE_REGISTRY = """# synthetic registry for FW-75.03 unit tests
schema = "fchem-gate-inputs-v1"

[[gate]]
id = "G-TEST-01"
inputs = [
  "source:crates/alpha/",
  "policy:registries/policy.toml",
]

[[gate]]
id = "G-TEST-02"
inputs = [
  "source:crates/beta/lib.rs",
  "policy:registries/policy.toml",
]
"""


class GitFixture:
    def __init__(self, root: pathlib.Path):
        self.root = root
        self.root.mkdir(parents=True, exist_ok=True)
        self._git("init", "-b", "main")
        self._git("config", "user.name", "Test")
        self._git("config", "user.email", "test@example.com")
        self._git("config", "commit.gpgsign", "false")
        self.repo = K.Repo(self.root)

    def _git(self, *args: str) -> str:
        env = {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
        return subprocess.run(
            ["git", *args], cwd=self.root, env=env, check=True, capture_output=True, text=True
        ).stdout

    def write(self, rel: str, content: str) -> None:
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def mv(self, src: str, dst: str) -> None:
        (self.root / dst).parent.mkdir(parents=True, exist_ok=True)
        self._git("mv", src, dst)

    def commit(self, msg: str) -> str:
        self._git("add", "-A")
        self._git("commit", "-m", msg)
        return self._git("rev-parse", "HEAD").strip()


class VoidCheckTests(unittest.TestCase):
    def setUp(self):
        self._saved = {k: os.environ.pop(k) for k in GIT_REDIRECTS if k in os.environ}
        self.addCleanup(os.environ.update, self._saved)
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.d = pathlib.Path(self._tmp.name)
        self.fx = GitFixture(self.d / "repo")
        self.addCleanup(self.fx.repo.close)

        self.fx.write("registries/gate_inputs.toml", GATE_REGISTRY)
        self.fx.write("registries/policy.toml", "v = 1\n")
        self.fx.write("crates/alpha/lib.rs", "pub fn a() -> u32 { 1 }\n")
        self.fx.write("crates/beta/lib.rs", "pub fn b() -> u32 { 2 }\n")
        self.fx.write("docs/notes.md", "initial\n")
        self.fx.write("scratch/helper.rs", "pub fn helper() -> u32 { 42 }\n")
        self.base = self.fx.commit("base")
        self.window = self.d / "WINDOW.toml"

    def _run_cli(self, *extra: str) -> subprocess.CompletedProcess[str]:
        cmd = [
            sys.executable, "-I", str(HERE / "void_check.py"),
            "--repo", str(self.fx.root),
            "--window", str(self.window),
            "--json",
            *extra,
        ]
        env = {k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS}
        return subprocess.run(cmd, env=env, capture_output=True, text=True)

    def test_honest_doc_only_commit_returns_empty_and_exit_0(self):
        self.fx.write("docs/notes.md", "updated docs only\n")
        rev = self.fx.commit("doc-only")
        # Even with an active refresh window, a doc-only commit voids nothing and exits 0.
        self.window.write_text('running = true\nrev = "base"\n', encoding="utf-8")
        proc = self._run_cli("--against", self.base, "--target", rev, "--verify-keeper")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        out = json.loads(proc.stdout)
        self.assertEqual(out["voided"], [])
        self.assertEqual(out["window_blocked"], [])
        self.assertTrue(out["keeper_match"])

    def test_declared_single_file_and_directory_entry(self):
        self.fx.write("crates/beta/lib.rs", "pub fn b() -> u32 { 3 }\n")
        rev_file = self.fx.commit("edit declared single file")
        res = VC.compute_voids(self.fx.repo, self.base, rev_file)
        self.assertEqual([r["gate"] for r in res["voided"]], ["G-TEST-02"])
        self.assertEqual(res["voided"][0]["changed_paths"], ["crates/beta/lib.rs"])
        ok, bad = VC.verify_against_keeper(self.fx.repo, self.base, rev_file, res)
        self.assertTrue(ok, bad)

        self.fx.write("crates/alpha/sub/mod.rs", "pub fn sub() {}\n")
        rev_dir = self.fx.commit("add file inside declared directory")
        res_dir = VC.compute_voids(self.fx.repo, rev_file, rev_dir)
        self.assertEqual([r["gate"] for r in res_dir["voided"]], ["G-TEST-01"])
        self.assertEqual(res_dir["voided"][0]["changed_paths"], ["crates/alpha/sub/mod.rs"])
        ok, bad = VC.verify_against_keeper(self.fx.repo, rev_file, rev_dir, res_dir)
        self.assertTrue(ok, bad)

    def test_planted_rename_into_declared_directory_is_listed(self):
        # Pure git mv of identical bytes from outside any gate into crates/alpha/.
        self.fx.mv("scratch/helper.rs", "crates/alpha/helper.rs")
        rev = self.fx.commit("rename into declared directory")
        proc = self._run_cli("--against", self.base, "--target", rev, "--verify-keeper")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        out = json.loads(proc.stdout)
        self.assertEqual([r["gate"] for r in out["voided"]], ["G-TEST-01"])
        self.assertEqual(out["voided"][0]["changed_paths"], ["crates/alpha/helper.rs"])
        self.assertTrue(out["keeper_match"])

    def test_planted_change_during_announced_window_exits_3(self):
        self.fx.write("crates/beta/lib.rs", "pub fn b() -> u32 { 99 }\n")
        rev = self.fx.commit("void G-TEST-02")
        # Window scoped to G-TEST-01 only -> does NOT block G-TEST-02.
        self.window.write_text('running = true\nrev = "abc"\ngates = ["G-TEST-01"]\n', encoding="utf-8")
        proc_unblocked = self._run_cli("--against", self.base, "--target", rev)
        self.assertEqual(proc_unblocked.returncode, 0, proc_unblocked.stderr)

        # Window covering all gates (or naming G-TEST-02) -> MUST exit 3.
        self.window.write_text('running = true\nrev = "abc"\n', encoding="utf-8")
        proc_blocked = self._run_cli("--against", self.base, "--target", rev)
        self.assertEqual(proc_blocked.returncode, 3, proc_blocked.stderr)
        out = json.loads(proc_blocked.stdout)
        self.assertEqual(out["window_blocked"], ["G-TEST-02"])

        # Inactive window -> exit 0.
        self.window.write_text('running = false\nrev = "abc"\n', encoding="utf-8")
        proc_inactive = self._run_cli("--against", self.base, "--target", rev)
        self.assertEqual(proc_inactive.returncode, 0, proc_inactive.stderr)

    def test_shared_policy_file_voids_both_gates_and_writes_valid_log(self):
        self.fx.write("registries/policy.toml", "v = 2\n")
        rev = self.fx.commit("bump shared policy")
        log_file = self.d / "void.jsonl"
        proc = self._run_cli("--against", self.base, "--target", rev, "--verify-keeper", "--log", str(log_file))
        self.assertEqual(proc.returncode, 0, proc.stderr)
        out = json.loads(proc.stdout)
        self.assertEqual([r["gate"] for r in out["voided"]], ["G-TEST-01", "G-TEST-02"])
        self.assertTrue(out["keeper_match"])

        lines = log_file.read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines), 1)
        rec = json.loads(lines[0])
        for key in ("ts", "run", "bead", "journey", "stage", "crate", "git_rev", "inputs",
                    "outcome", "refusal", "colour", "grants", "policy", "budget", "elapsed_ms"):
            self.assertIn(key, rec)
        self.assertEqual(rec["stage"], "void-check")
        self.assertEqual(rec["detail"]["bead"], "FW-75.03")
        self.assertEqual(rec["git_rev"], rev)
        self.assertEqual(rec["outcome"], "PASS")


if __name__ == "__main__":
    unittest.main()
