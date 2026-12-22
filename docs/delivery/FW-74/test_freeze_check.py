"""FW-74.01. Real Git archives and receipts over two artificial gates. No project checkout is copied."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import freeze_check as checker

vi = checker.vi
CLAIMS = "fchem-claims.json"
TOL = "thresholds.toml"
COMMON = ['scope:plan.txt', 'fixture:case.txt', 'tolerance:' + TOL, 'policy:' + CLAIMS, 'obligation:rules.txt']
NARROW = ["source:engine/one.rs", *COMMON]
WIDE = ["source:engine/", *COMMON]


def registry(rows):
    return 'schema = "fchem-gate-inputs-v1"\n' + "".join(
        f'[[gate]]\nid = "{gate}"\ninputs = {json.dumps(names)}\n' for gate, names in rows)


def claims():
    row = dict(subject_family="sample", numerical_image="synthetic", qoi="fixture", owner_crates=[], rung="A",
               proposition_kind="fixture", claim_class="NoClaim", claim_form="none", exactness=[],
               numerical_kind="none", declared_color="Estimated", er_rung="none", null_arms=[],
               implementation_status="unimplemented", live_default="no", determinism="fixed",
               gate_battery=["G-A"], corpus_refs=[], journeys=[], notes="first",
               gate_evidence={"G-A": dict(planted="a", honest="b", last_run=None)})
    return dict(schema="franken-chemistry-claims-v1", owner="fchem-vv", restrictions={}, rows=[row],
                gate_evidence={"G-A": {"last_run": None}})


def encoded(value):
    return json.dumps(value, separators=(",", ":")).encode("utf-8")


class Controls(unittest.TestCase):
    def test_lexical_guards(self):
        self.assertEqual(checker.revision("be" * 20), "be" * 20)
        for value in (None, 1, "HEAD", "a" * 39, "a" * 41, "A" * 40, "a" * 40 + "\n", "--output=somewhere"):
            with self.subTest(value=value), self.assertRaises(ValueError):
                checker.revision(value)
        for path in ("/file", "a/../file", "../x", ".git/config", "dir//x", "a/./b", "x\rname", "C:/a", "..\\x"):
            with self.subTest(path=path), self.assertRaises(ValueError):
                checker.validate_path(path)

    def test_projection_is_the_verifiers(self):
        data = claims()
        before = vi.project_bytes(CLAIMS, encoded(data))
        data["gate_evidence"]["G-A"]["last_run"] = "receipt:path"
        data["rows"][0]["gate_evidence"]["G-A"]["last_run"] = "receipt:row"
        self.assertEqual(vi.project_bytes(CLAIMS, encoded(data)), before)
        data["rows"][0]["notes"] = "second"
        self.assertNotEqual(vi.project_bytes(CLAIMS, encoded(data)), before)


class Commands(unittest.TestCase):
    def setUp(self):
        parent = os.environ.get("BIG_SCRATCH") or os.environ["TMPDIR"]
        self.work = Path(tempfile.mkdtemp(prefix="fw74-fixture-", dir=parent)).resolve()
        self.root = self.work / "fixture"
        self.root.mkdir()
        # Never inherit an index, work tree, hook, signer or repository from the caller.
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(BIG_SCRATCH=str(self.work), GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
        self.git("init", "--template=", "-q", "--initial-branch=main")
        self.put(vi.GATE_INPUTS_PATH, registry([("G-B", NARROW), ("G-A", WIDE)]))
        self.put(CLAIMS, claims())
        for name in ("plan.txt", "case.txt", TOL, "rules.txt", "engine/one.rs", "engine/two parts.rs"):
            self.put(name, "A")
        self.base = self.snapshot()
        self.expected = vi.dump_exec_inputs(self.root)["gates"]
        for gate, values in self.expected.items():
            self.put(f"{checker.RECEIPTS}/{gate}.json", dict(
                schema=vi.RECEIPT_SCHEMA, digest_version=vi.DIGEST_VERSION, gate=gate, row=gate, revision=self.base,
                digests=values["digests"], outcomes={"honest": "PASS", "planted": "FAIL"},
                observed_reads=["engine/one.rs"]))
        self.head = self.snapshot(self.base)
        self.serial = 0

    def put(self, path, value):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(value.encode() if isinstance(value, str) else encoded(value))

    def git(self, *args):
        return subprocess.check_output(
            ["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", *args],
            cwd=self.root, env=self.env, timeout=15).decode().strip()

    def snapshot(self, parent=None):
        # Only these tiny synthetic inputs are in this repo. No clone, checkout or project refs.
        self.git("add", "--", *sorted(p.name for p in self.root.iterdir() if p.name != ".git"))
        tree = self.git("write-tree")
        rev = self.git("commit-tree", tree, *(["-p", parent] if parent else []), "-m", "Synthetic gate inputs")
        self.git("update-ref", "refs/heads/main", rev, parent or "0"*40)
        return rev

    def invoke(self, *args, status=0):
        self.serial += 1
        log = self.work / f"check-{self.serial}.jsonl"
        proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE / "freeze_check.py"), *args, "--log", log],
                              cwd=self.root, env=self.env, timeout=40, capture_output=True, text=True)
        self.assertEqual(proc.returncode, status, (args, proc.stderr, proc.stdout[:500]))
        if status == 2:
            self.assertFalse(proc.stdout or log.exists())
            self.assertNotIn("Traceback", proc.stderr)
            return proc.stderr
        rows = list(map(json.loads, log.read_text(encoding="utf-8").splitlines()))
        self.assertEqual([row["detail"]["gate"] for row in rows], ["G-A", "G-B"])
        for row in rows:
            detail = row["detail"]
            self.assertEqual((row["bead"], detail["bead"], row["stage"]), ("BD-063.11", "FW-74.01", "freeze-check"))
            self.assertEqual(row["git_rev"], self.head)
            self.assertEqual(row["grants"], [])
            self.assertIsNone(row["colour"])
            self.assertEqual(row["inputs"]["changed_paths"], vi.b3_bytes(encoded(detail["changed_paths"])))
            decl = WIDE if detail["gate"] == "G-A" else NARROW
            names = sorted({key.split(":", 1)[1] for key in decl})
            self.assertEqual(row["inputs"]["paths"], vi.b3_bytes(encoded(names)))
        self.logs = rows
        return json.loads(proc.stdout)

    def check_digests(self):
        for row in self.logs:
            expected = self.expected[row["detail"]["gate"]]["digests"]
            self.assertEqual({k: row["inputs"][k] for k in vi.GROUPS}, expected)

    def test_sorted_union_receipt_only_commit_and_independent_verifier(self):
        self.assertEqual(self.invoke("inputs"), sorted([CLAIMS, TOL, "engine/", "engine/one.rs",
                                                        "case.txt", "rules.txt", "plan.txt"]))
        self.assertEqual(self.invoke("since", self.base), [])
        self.assertEqual(self.invoke("since", self.base, "--head"), [])
        self.assertEqual(self.invoke("receipts"), [])
        self.check_digests()
        self.assertEqual(self.invoke("receipts", "--head"), [])
        self.check_digests()
        self.logs[0]["inputs"]["fixture"] = "b3:" + "0"*64
        with self.assertRaises(AssertionError):
            self.check_digests()

    def test_one_byte_subset_working_only_and_commit(self):
        self.put("engine/two parts.rs", "B")
        for args in (("since", self.head), ("receipts",)):
            one, = self.invoke(*args, status=1)
            self.assertEqual((one["gate"], one["groups"], one["changed_paths"]),
                             ("G-A", ["dependency"], ["engine/two parts.rs"]))
            self.assertEqual(self.invoke(*args, "--head"), [])
        self.head = self.snapshot(self.head)
        one, = self.invoke("since", self.base, "--head", status=1)
        self.assertEqual(one["changed_paths"], ["engine/two parts.rs"])
        self.put("engine/one.rs", "B")
        self.assertEqual([r["gate"] for r in self.invoke("receipts", status=1)], ["G-A", "G-B"])

    def test_row_order_outside_and_untracked(self):
        self.put(vi.GATE_INPUTS_PATH, registry([("G-A", WIDE[::-1]), ("G-B", NARROW)]))
        self.put("outside.txt", "B")
        self.assertEqual(self.invoke("since", self.head), [])
        self.assertEqual(self.invoke("receipts"), [])
        self.put("engine/fresh.rs", "B")
        for args in (("since", self.head), ("receipts",)):
            new, = self.invoke(*args, status=1)
            self.assertEqual(new["changed_paths"], ["engine/fresh.rs"])

    def test_evidence_only_and_real_claim_edit(self):
        doc = claims()
        doc["gate_evidence"]["G-A"]["last_run"] = "receipt:elsewhere"
        doc["rows"][0]["gate_evidence"]["G-A"]["last_run"] = "receipt:one"
        self.put(CLAIMS, doc)
        self.assertEqual(self.invoke("since", self.base), [])
        self.assertEqual(self.invoke("receipts"), [])
        doc["rows"][0]["notes"] = "second"
        self.put(CLAIMS, doc)
        for args in (("since", self.base), ("receipts",)):
            rows = self.invoke(*args, status=1)
            self.assertEqual([r["changed_paths"] for r in rows], [[CLAIMS], [CLAIMS]])
            self.assertEqual([r["groups"] for r in rows], [["policy"], ["policy"]])

    def test_tolerance_changes_every_gate_and_normalized_paths_stay_out(self):
        doc = claims()
        doc["gate_evidence"] = {}
        self.put(CLAIMS, doc)
        self.put(TOL, "B")
        for args in (("since", self.base), ("receipts",)):
            rows = self.invoke(*args, status=1)
            self.assertEqual([r["changed_paths"] for r in rows], [[TOL], [TOL]])
            self.assertEqual([r["groups"] for r in rows], [["fixture"], ["fixture"]])

    def test_revision_and_input_guards(self):
        self.assertIn("lowercase", self.invoke("since", "HEAD", status=2))
        path = f"{checker.RECEIPTS}/G-B.json"
        receipt = json.loads((self.root / path).read_bytes())
        receipt["revision"] = "a" * 39
        self.put(path, receipt)
        self.assertIn("lowercase", self.invoke("receipts", status=2))
        for name in ("a/../secret", "/root"):
            self.put(vi.GATE_INPUTS_PATH, registry([("G-A", ["source:" + name])]))
            self.assertIn("relative", self.invoke("inputs", status=2))
            self.assertIn("relative", self.invoke("since", self.head, status=2))

    def test_log_cannot_invalidate_its_own_check_or_clobber_results(self):
        for log in ("engine/accidental.jsonl", ".git/freeze.jsonl", f"{checker.RECEIPTS}/accidental.json", "case.txt"):
            with self.subTest(log=log):
                proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE / "freeze_check.py"),
                                       "since", self.base, "--log", log],
                                      env=self.env, cwd=self.root, capture_output=True, text=True, timeout=30)
                self.assertEqual(proc.returncode, 2, (log, proc.stderr))
                self.assertFalse(proc.stdout)
                if log == "case.txt":
                    self.assertEqual((self.root / log).read_bytes(), b"A")
                else:
                    self.assertFalse((self.root / log).exists())

    def test_duplicate_or_malformed_receipt_cannot_be_overlooked(self):
        name = f"{checker.RECEIPTS}/G-B.json"
        original = (self.root / name).read_text(encoding="utf8")
        for value in ('{"gate":"G-A",' + original[1:], dict(json.loads(original), digests=[]),
                      dict(json.loads(original), digests={"dependency": "b3:" + "0"*64}), []):
            with self.subTest(kind=type(value)):
                self.put(name, value)
                self.invoke("receipts", status=2)

    def test_ignored_file_still_affects_a_declared_directory(self):
        self.put(".gitignore", "**/.ee/\n")
        self.put("engine/.ee/hook.json", "{}")
        for args in (("since", self.base), ("receipts",)):
            row, = self.invoke(*args, status=1)
            self.assertEqual((row["gate"], row["changed_paths"]), ("G-A", ["engine/.ee/hook.json"]))

    def test_scan_rejects_changes_before_it_reports_success(self):
        view = checker.Snapshot(self.root, "since")
        view.ensure_unchanged()
        self.put("outside.txt", "B")
        view.ensure_unchanged()
        self.put("engine/one.rs", "B")
        with self.assertRaisesRegex(ValueError, "changed during"):
            view.ensure_unchanged()
        view = checker.Snapshot(self.root, "receipts")
        self.put("engine/another.rs", "C")
        with self.assertRaisesRegex(ValueError, "changed during"):
            view.ensure_unchanged()

    def test_linked_input_is_refused_in_both_trees(self):
        (self.root / "engine/linked.rs").symlink_to("../case.txt")
        self.assertIn("linked", self.invoke("since", self.base, status=2))
        self.head = self.snapshot(self.head)
        self.assertIn("regular", self.invoke("since", self.base, "--head", status=2))


if __name__ == "__main__":
    unittest.main(verbosity=2)
