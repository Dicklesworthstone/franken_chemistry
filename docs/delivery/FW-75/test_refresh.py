"""Tests of refresh.py (FW-75.05): scheduling, the store, the Merkle proofs and the planted defects.

Run with `python3 -I docs/delivery/FW-75/test_refresh.py` or `refresh.py --test`. No rch job is started: the runner and
`record` are replaced by fakes except for one read-only rejection by the real recorder on incompatible environments.
"""
from __future__ import annotations

import io
import json
import os
import pathlib
import random
import re
import sys
import tarfile
import tempfile
import threading
import time
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import refresh as R  # noqa: E402

REV = "a" * 40
OTHER = "b" * 40
ENV = {"isa": "x86_64", "host_class": "rch-linux"}


def fake_receipt(gate: str, rev: str, row: str | None = None) -> bytes:
    return (json.dumps({"schema": "franken-chemistry-gate-receipt-v1", "gate": gate, "row": row or gate,
                        "revision": rev, "outcomes": {"planted": "FAIL", "honest": "PASS"}}, indent=1) + "\n").encode()


def fake_record(tree: pathlib.Path, activations: list[pathlib.Path]):
    """What `activate_gates.py record --apply` writes: one receipt per live gate, and claims refs to them."""
    claims = json.loads((tree / R.CLAIMS).read_text())
    for a in activations:
        doc = json.loads(a.read_text())
        for gate, g in sorted(doc["gates"].items()):
            if g.get("state") != "live":
                continue
            rel = f"{R.RECEIPTS}/{gate}.json"
            (tree / rel).parent.mkdir(parents=True, exist_ok=True)
            (tree / rel).write_bytes(fake_receipt(gate, doc["revision"]))
            claims["gate_evidence"].setdefault(gate, {})["last_run"] = f"receipt:{rel}"
    (tree / R.CLAIMS).write_text(json.dumps(claims, indent=2, sort_keys=True))

    class P:
        returncode, stdout, stderr = 0, "fake record\n", ""
    return P()


def write_activation(run_dir: pathlib.Path, gate: str, rev: str = REV, wall: float = 60.0, state: str = "live"):
    act = R.activation_of(run_dir, gate)
    act.parent.mkdir(parents=True, exist_ok=True)
    act.write_text(json.dumps({"revision": rev, "gates": {gate: {"state": state, "gate_wall_s": wall,
                                                                  "problems": []}}}, sort_keys=True))


def make_tree(root: pathlib.Path) -> pathlib.Path:
    (root / R.RECEIPTS).mkdir(parents=True)
    (root / R.RECEIPTS / "OLD.json").write_bytes(fake_receipt("OLD", OTHER))  # an older receipt stays out
    (root / R.CLAIMS).write_text(json.dumps({"gate_evidence": {}, "rows": []}))
    return root


class Merkle(unittest.TestCase):
    # RFC 6962 test data as used by certificate-transparency's merkle tree tests.
    LEAVES = [bytes.fromhex(h) for h in ("", "00", "10", "2021", "3031", "40414243", "5051525354555657",
                                         "606162636465666768696a6b6c6d6e6f")]
    ROOTS = {1: "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d",
             2: "fac54203e7cc696cf0dfcb42c92a1d9dbaf70ad9e621f4bd8d98662f00e3c125",
             8: "5dc9da79a70659a9ad559cb701ded9a2ab9d823aad2f4960cfe370eff4604328"}

    def test_known_roots(self):
        for n, want in self.ROOTS.items():
            self.assertEqual(R.mth([R.leaf_hash(x) for x in self.LEAVES[:n]]).hex(), want, n)

    def test_empty_root_is_hash_of_nothing(self):
        self.assertEqual(R.mth([]).hex(), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")

    def test_every_inclusion_proof_verifies_and_a_wrong_leaf_fails(self):
        for n in range(1, 18):
            leaves = [R.leaf_hash(bytes([i])) for i in range(n)]
            root = R.mth(leaves)
            for i in range(n):
                path = R.audit_path(i, leaves)
                self.assertTrue(R.verify_inclusion(i, n, leaves[i], path, root), (n, i))
                self.assertFalse(R.verify_inclusion(i, n, R.leaf_hash(b"x"), path, root), (n, i))
                if n > 1:
                    self.assertFalse(R.verify_inclusion((i + 1) % n, n, leaves[i], path, root), (n, i))


class Scheduling(unittest.TestCase):
    def test_longest_first_ties_by_id(self):
        self.assertEqual(R.launch_order({"c": 30, "a": 10, "b": 30}), ["b", "c", "a"])

    def test_expected_seconds_sums_timing_lines_and_falls_back(self):
        with tempfile.TemporaryDirectory() as d:
            t = pathlib.Path(d) / "timing.jsonl"
            t.write_text("\n".join(json.dumps({"stage": f"FW-75.01/timing/{g}", "elapsed_ms": ms})
                                   for g, ms in (("G1", 1000), ("G1", 2500), ("G2", 500))) + "\n")
            toml = pathlib.Path(d) / "TIMES.toml"
            toml.write_text('default_seconds = 900.0\n')
            self.assertEqual(R.expected_seconds(["G1", "G2", "G3"], [toml, t]), {"G1": 3.5, "G2": 0.5, "G3": 900.0})
            self.assertEqual(R.expected_seconds(["G3"], []), {"G3": R.DEFAULT_SECONDS})

    def test_k_is_never_exceeded_and_is_reached(self):
        live, peak, lock = [0], [0], threading.Lock()

        def attempt(gate, n):
            with lock:
                live[0] += 1
                peak[0] = max(peak[0], live[0])
            time.sleep(0.02)
            with lock:
                live[0] -= 1
            return {"ran": True, "reason": None}

        for k in (1, 3, 4):
            peak[0] = 0
            R.schedule([f"G{i}" for i in range(10)], k, attempt)
            self.assertEqual(peak[0], k)

    def test_jobs_start_in_launch_order(self):
        started = []
        R.schedule(["G3", "G1", "G2"], 1, lambda g, n: started.append(g) or {"ran": True, "reason": None})
        self.assertEqual(started, ["G3", "G1", "G2"])

    def test_a_refused_job_is_retried_once(self):
        calls = []

        def flaky(gate, n):
            calls.append((gate, n))
            return {"ran": n == 2, "reason": None if n == 2 else "RCH-E330"}

        r = R.schedule(["G"], 2, flaky)["G"]
        self.assertEqual((r["outcome"], len(r["attempts"]), calls), ("ran", 2, [("G", 1), ("G", 2)]))
        r = R.schedule(["H"], 2, lambda g, n: {"ran": False, "reason": f"refused {n}"})["H"]
        self.assertEqual((r["outcome"], r["reason"], len(r["attempts"])), ("not-run", "refused 2", 2))

    def test_a_job_that_ran_is_not_retried(self):
        calls = []
        R.schedule(["G"], 1, lambda g, n: calls.append(n) or {"ran": True, "reason": None})
        self.assertEqual(calls, [1])

    def test_no_job_starts_while_the_disk_is_low(self):
        calls = []
        r = R.schedule(["G"], 1, lambda g, n: calls.append(n) or {"ran": True, "reason": None},
                       lambda: "the Data volume has 90 GiB free")["G"]
        self.assertEqual((calls, r["outcome"]), ([], "not-run"))

    def test_k_below_one_is_refused(self):
        with self.assertRaises(R.Refused):
            R.schedule(["G"], 0, lambda g, n: {"ran": True, "reason": None})


REFUSAL = "[RCH] remote required; refusing local fallback (all workers at capacity) - retryable only if ..."


class Admission(unittest.TestCase):
    def setUp(self):
        self._d = tempfile.TemporaryDirectory()
        self.run_dir = pathlib.Path(self._d.name) / "runs" / REV
        self.logged, self.slept, self.calls = [], [], []

    def tearDown(self):
        self._d.cleanup()

    def attempt(self, script, tries=5):
        """`script` is a list of (exit, output, writes_activation) per submission."""
        steps = iter(script)

        def run(argv, cwd, env):
            self.calls.append(argv[:3])
            code, out, writes = next(steps)
            if writes:
                write_activation(self.run_dir, "G")
            return code, out

        log = lambda gate, n, ts, wall, outcome, reason: self.logged.append((outcome, reason))
        return R.rch_attempt(REV, pathlib.Path(self._d.name), self.run_dir, log, "G", 1, run=run,
                             sleep=self.slept.append, admit_tries=tries, admit_wait=7.0)

    def test_refusals_before_start_are_waited_out(self):
        r = self.attempt([(103, REFUSAL, False), (103, REFUSAL, False), (0, "ok", True)])
        self.assertEqual((r["ran"], r["submissions"], self.slept), (True, 3, [7.0, 7.0]))
        self.assertEqual([o for o, _ in self.logged], ["FAIL", "FAIL", "PASS"])

    def test_refused_every_time_is_a_failure_after_the_budget(self):
        r = self.attempt([(103, REFUSAL, False)] * 3, tries=3)
        self.assertFalse(r["ran"])
        self.assertIn("admission refused 3 times", r["reason"])
        self.assertEqual(len(self.slept), 2)

    def test_a_started_job_that_failed_is_recovered_not_resubmitted(self):
        r = self.attempt([(120, "job rchw-0123abcd-0000 lost its worker - retryable", False), (0, "recovered", True)])
        self.assertEqual((r["ran"], r["submissions"], self.slept), (True, 1, []))
        self.assertEqual(self.calls[1], ["rch", "jobs", "recover"])

    def test_a_non_retryable_failure_is_not_resubmitted(self):
        r = self.attempt([(101, "error[E0425]: cannot find value", False)])
        self.assertEqual((r["ran"], r["submissions"], self.slept), (False, 1, []))

    def test_admission_refused_needs_retryable_and_no_wrapper(self):
        self.assertTrue(R.admission_refused(103, REFUSAL))
        self.assertFalse(R.admission_refused(0, REFUSAL))
        self.assertFalse(R.admission_refused(103, "refusing: rchw-0123abcd-9 started - retryable"))
        self.assertFalse(R.admission_refused(103, "refusing local fallback (all workers at capacity)"))


class Store(unittest.TestCase):
    def setUp(self):
        self._d = tempfile.TemporaryDirectory()
        self.d = pathlib.Path(self._d.name)
        self.store = self.d / "store"
        self.run_dir = self.store / "runs" / REV

    def tearDown(self):
        self._d.cleanup()

    def refresh(self, gates, order=None, tree_name="t", **walls):
        for g in order or gates:
            write_activation(self.run_dir, g, wall=walls.get(g, 60.0))
        return R.publish(REV, self.store, make_tree(self.d / tree_name), record=fake_record)

    def test_receipts_are_stored_by_address_and_verify(self):
        doc = self.refresh(["G-B", "G-A"])
        self.assertEqual([r["gate"] for r in doc["receipts"]], ["G-A", "G-B"])  # OLD names another revision
        for r in doc["receipts"]:
            self.assertEqual(R.b3((self.store / r["b3"]).read_bytes()), r["b3"])
        self.assertEqual(R.verify(self.store, REV), [])
        claims = (self.run_dir / "claims_after.json").read_text()
        self.assertIn(f"ledger:b3:{doc['receipts'][0]['b3']}", claims)
        self.assertNotIn(f"receipt:{R.RECEIPTS}/G-A.json", claims)
        proofs = R.prove(self.store, REV, "G-B")
        leaf = R.leaf_hash((self.store / proofs[0]["b3"]).read_bytes())
        self.assertTrue(R.verify_inclusion(proofs[0]["index"], proofs[0]["size"], leaf,
                                           [bytes.fromhex(h) for h in proofs[0]["path"]],
                                           bytes.fromhex(proofs[0]["root"])))

    def test_permuting_the_gates_changes_nothing(self):
        gates = [f"G{i}" for i in range(9)]
        a = self.refresh(gates, tree_name="t1")
        shuffled = gates[:]
        random.Random(7).shuffle(shuffled)
        self.assertNotEqual(shuffled, gates)
        other = self.d / "store2"
        R.schedule(shuffled, 3, lambda g, n: write_activation(other / "runs" / REV, g) or {"ran": True, "reason": None})
        b = R.publish(REV, other, make_tree(self.d / "t2"), record=fake_record)
        self.assertEqual((a["merkle"], a["receipts"]), (b["merkle"], b["receipts"]))
        self.assertEqual({p.name for p in self.store.iterdir() if p.is_file()},
                         {p.name for p in other.iterdir() if p.is_file()})

    def test_k1_and_k4_give_byte_identical_receipts(self):
        stores = []
        for k in (1, 4):
            store = self.d / f"store-k{k}"
            run_dir = store / "runs" / REV
            R.schedule(["G1", "G2", "G3", "G4"], k,
                       lambda g, n: write_activation(run_dir, g) or {"ran": True, "reason": None})
            R.publish(REV, store, make_tree(self.d / f"tree-k{k}"), record=fake_record)
            stores.append({p.name: p.read_bytes() for p in store.iterdir() if p.is_file()})
        self.assertEqual(stores[0], stores[1])

    def test_a_grouped_activation_from_another_job_publishes_every_gate_it_holds(self):
        src = self.d / "chem-1.json"
        src.write_text(json.dumps({"schema": "fchem-gate-activation-v2", "revision": REV, "env": ENV, "gates": {
            "G-A": {"state": "live", "gate_wall_s": 900.0, "problems": []},
            "G-B": {"state": "live", "gate_wall_s": 3700.0, "problems": []}}}, sort_keys=True))
        timing = self.d / "timing.jsonl"
        timing.write_text('{"stage": "FW-75.01/timing/G-A"}\n')
        dest = R.import_activation(self.store, REV, "chem-1", src, timing)
        self.assertEqual(R.import_activation(self.store, REV, "chem-1", src, timing), dest)  # same bytes: no change
        write_activation(self.run_dir, "G-C")
        doc = R.publish(REV, self.store, make_tree(self.d / "t"), record=fake_record)
        self.assertEqual([r["gate"] for r in doc["receipts"]], ["G-A", "G-B", "G-C"])
        self.assertEqual(doc["overruns"], ["G-B"])
        self.assertEqual((dest.parent / "timing.jsonl").read_bytes(), timing.read_bytes())
        self.assertEqual(R.verify(self.store, REV), [])

    def test_an_activation_import_is_refused_when_it_does_not_fit(self):
        def act(name, rev=REV, gates=("G-A",), schema="fchem-gate-activation-v2", env=ENV):
            f = self.d / name
            f.write_text(json.dumps({"schema": schema, "revision": rev, "env": env,
                                     "gates": {g: {"state": "live"} for g in gates}}))
            return f
        R.import_activation(self.store, REV, "one", act("a.json"))
        cases = [("two", act("b.json", gates=("G-B", "G-A")), "already filed for aaaaaaaaaaaa under another label: G-A (one)"),
                 ("one", act("c.json", gates=("G-Z",)), "already holds other bytes"),
                 ("three", act("d.json", rev=OTHER), f"ran at {OTHER}, not {REV}"),
                 ("four", act("e.json", schema="x"), "not an activation"),
                 ("five", act("g.json", gates=("G-B",), env=dict(ENV, isa="aarch64")), "environment"),
                 ("six", act("h.json", gates=("G-C",), env=dict(ENV, host_class="other")), "environment"),
                 ("seven", act("i.json", gates=("G-D",), schema="fchem-gate-activation-v1"), "schema"),
                 ("eight", act("j.json", gates=()), "no gates"),
                 ("nine", act("k.json", env={}), "environment"),
                 ("../x", act("f.json", gates=("G-Q",)), "must be letters")]
        for label, f, why in cases:
            with self.assertRaisesRegex(R.Refused, re.escape(why)):
                R.import_activation(self.store, REV, label, f)
        self.assertEqual(sorted(p.parent.name for p in self.run_dir.glob("*/gate-out/*/activation.json")), ["one"])

    def test_conflicting_timing_cannot_leave_a_new_group_for_publish(self):
        dest = R.activation_of(self.run_dir, "one")
        dest.parent.mkdir(parents=True)
        previous = dest.with_name("timing.jsonl")
        previous.write_bytes(b"first\n")
        src, timing = self.d / "act.json", self.d / "later.jsonl"
        src.write_text(json.dumps({"schema": "fchem-gate-activation-v2", "revision": REV, "env": ENV,
                                   "gates": {"G-A": {"state": "live"}}}))
        timing.write_bytes(b"second\n")
        with self.assertRaisesRegex(R.Refused, "other bytes"):
            R.import_activation(self.store, REV, "one", src, timing)
        self.assertFalse(dest.exists())
        self.assertEqual(previous.read_bytes(), b"first\n")

    def test_record_failure_or_empty_run_preserves_the_preceding_refresh(self):
        self.refresh(["G1"])
        kept = {p: p.read_bytes() for p in (self.run_dir / "claims_after.json", self.run_dir / "refresh.json")}

        class Failure:
            returncode, stdout, stderr = 1, "", "the activations differ in schema, revision or environment\n"

        for code in (1, 0):
            Failure.returncode = code
            with self.assertRaisesRegex(R.Refused, "no usable refresh"):
                R.publish(REV, self.store, make_tree(self.d / f"empty-{code}"), record=lambda *_: Failure())
            for path, data in kept.items():
                self.assertEqual(path.read_bytes(), data)
        self.assertEqual(R.verify(self.store, REV), [])

    def test_held_gate_keeps_only_the_other_receipt_and_marks_the_refresh_incomplete(self):
        write_activation(self.run_dir, "G-LIVE")
        write_activation(self.run_dir, "G-HELD", state="not-live")

        def some_held(tree, acts):
            result = fake_record(tree, acts)
            result.returncode = 1
            result.stdout = f"no receipt: G-HELD: not live\n1 receipts, 1 held back, at {REV}\n"
            return result

        doc = R.publish(REV, self.store, make_tree(self.d / "partial"), record=some_held)
        self.assertEqual([r["gate"] for r in doc["receipts"]], ["G-LIVE"])
        self.assertEqual(doc["record_exit"], 1)
        self.assertEqual(R.verify(self.store, REV), ["incomplete refresh: record exit 1"])

    def test_empty_historical_refresh_and_unrelated_claims_cannot_verify(self):
        doc = self.refresh(["G1"])
        (self.run_dir / "claims_after.json").write_text("{}")
        self.assertIn("claims_after.json", R.verify(self.store, REV)[0])
        doc["receipts"] = []
        doc["merkle"].update(size=0, root=R.mth([]).hex())
        (self.run_dir / "refresh.json").write_text(json.dumps(doc))
        self.assertIn("refresh contains no receipts", R.verify(self.store, REV))

    def test_reuse_requires_all_and_only_the_requested_archived_bytes(self):
        def archive(*files):
            data = io.BytesIO()
            with tarfile.open(fileobj=data, mode="w") as tar:
                for name in files:
                    entry = tarfile.TarInfo(name)
                    entry.size = len(original)
                    tar.addfile(entry, io.BytesIO(original))
            return data.getvalue()

        original = b"[workspace]\n"
        manifest = archive("Cargo.toml")
        tree = R.checked_export(REV, self.d / "inputs", manifest)
        self.assertEqual(R.checked_export(REV, tree, manifest), tree)
        with self.assertRaisesRegex(R.Refused, "Cargo.lock"):
            R.checked_export(REV, tree, archive("Cargo.toml", "Cargo.lock"))
        (tree / "target").mkdir()
        (tree / "target" / "local").write_bytes(b"compile output")
        with self.assertRaisesRegex(R.Refused, "unexpected file"):
            R.checked_export(REV, tree, manifest)
        edited = R.checked_export(REV, self.d / "edits", manifest)
        (edited / "Cargo.toml").write_bytes(original.replace(b"workspace", b"WORKSPACE", 1))
        with self.assertRaisesRegex(R.Refused, "Cargo.toml"):
            R.checked_export(REV, edited, manifest)
        mode = R.checked_export(REV, self.d / "modes", manifest)
        (mode / "Cargo.toml").chmod(0o700)
        with self.assertRaisesRegex(R.Refused, "Cargo.toml"):
            R.checked_export(REV, mode, manifest)
        self.assertEqual((tree / "Cargo.toml").read_bytes(), original)

    def test_relative_store_reaches_the_recorder_from_the_export_directory(self):
        tree = self.d / "recorder"
        records = tree / "docs/delivery/records"
        records.mkdir(parents=True)
        for module in ("activate_gates.py", "verify_index.py"):
            (records / module).write_bytes((R.RECORDS / module).read_bytes())
        acts = []
        for isa in ("x86_64", "aarch64"):
            path = self.d / f"{isa}.json"
            path.write_text(json.dumps({"schema": "fchem-gate-activation-v2", "revision": REV,
                                        "env": dict(ENV, isa=isa), "gates": {isa: {"state": "not-live"}}}))
            acts.append(pathlib.Path(os.path.relpath(path)))
        result = R.record_in(tree, acts)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("differ in schema, revision or environment", result.stderr)
        self.assertFalse((tree / R.CLAIMS).exists())
        command = R.job_argv("G", pathlib.Path("relative-store"))
        self.assertEqual(command[command.index("--result-dest") + 1], str(pathlib.Path("relative-store").resolve()))

    # ---- planted defects (FW-75.05 table) ----

    def test_planted_store_inside_a_declared_input_is_refused(self):
        repo = self.d / "repo"
        (repo / "registries").mkdir(parents=True)
        (repo / R.GATE_INPUTS).write_text('schema = "fchem-gate-inputs-v1"\n[[gate]]\nid = "G"\ninputs = [\n'
                                         '  "fixture:docs/delivery/FW-75/",\n  "policy:data/x/file.toml",\n]\n')
        for bad in ("docs/delivery/FW-75/store", "docs/delivery", "data/x", "data/x/file.toml"):
            with self.assertRaises(R.Refused, msg=bad):
                R.refuse_declared_store(repo / bad, repo, repo)
        for ok in ("docs/delivery/FW-76/store", "data/y"):
            R.refuse_declared_store(repo / ok, repo, repo)
        R.refuse_declared_store(self.d / "elsewhere", repo, repo)

    def test_planted_overrun_is_reported(self):
        doc = self.refresh(["G-SLOW", "G-OK"], **{"G-SLOW": 3700.0, "G-OK": 3600.0})
        self.assertEqual(doc["overruns"], ["G-SLOW"])
        self.assertTrue(doc["gates"]["G-SLOW"]["overrun"])
        self.assertFalse(doc["gates"]["G-OK"]["overrun"])

    def test_planted_receipt_for_another_revision_is_flagged(self):
        doc = self.refresh(["G1"])
        raw = fake_receipt("G1", OTHER)
        h = R.put(self.store, raw)
        doc["receipts"][0]["b3"] = h
        doc["merkle"]["root"] = R.mth([R.leaf_hash(raw)]).hex()
        (self.run_dir / "refresh.json").write_text(json.dumps(doc))
        self.assertEqual(R.verify(self.store, REV), [f"{h}: names another revision"])

    def test_planted_receipt_changed_after_the_record_fails_its_proof(self):
        doc = self.refresh(["G1", "G2", "G3"])
        victim = self.store / doc["receipts"][1]["b3"]
        victim.write_bytes(victim.read_bytes().replace(b"PASS", b"PAS5"))
        bad = R.verify(self.store, REV)
        self.assertIn(f"{victim.name}: its bytes do not hash to its name", bad)
        self.assertIn("G2/G2: inclusion proof fails against the recorded root", bad)

    def test_a_store_entry_with_other_bytes_is_refused(self):
        raw = fake_receipt("G", REV)
        self.store.mkdir(parents=True)
        h = R.put(self.store, raw)
        (self.store / h).write_bytes(b"other")
        with self.assertRaises(R.Refused):
            R.put(self.store, raw)

    def test_no_activation_records_is_refused(self):
        with self.assertRaises(R.Refused):
            R.publish(REV, self.store, make_tree(self.d / "t"), record=fake_record)

    def test_log_lines_are_one_json_object_each(self):
        line = R.log_line(REV, "run-1", "G", 2, "2026-12-22T15:00:00.000Z", 12.5, "FAIL", "refused")
        d = json.loads(line)
        self.assertEqual((d["stage"], d["elapsed_ms"], d["detail"]["attempt"], d["detail"]["fw_bead"]),
                         ("FW-75.05/refresh/G", 12500, 2, "FW-75.05"))
        self.assertTrue(line.endswith("\n") and line.count("\n") == 1)


if __name__ == "__main__":
    unittest.main(verbosity=1)
