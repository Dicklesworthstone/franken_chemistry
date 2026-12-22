"""Tests of keeper.py (FW-75.04) on a synthetic git history: the honest control and the planted defects.

Run with `python3 -I docs/delivery/FW-75/test_keeper.py` or `keeper.py --test`. Each test builds a small throwaway git
repository (not a copy of this one) in a temporary directory.
"""
from __future__ import annotations

import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import keeper as K  # noqa: E402

vi = K.vi
DECL = '''schema = "fchem-gate-inputs-v1"

[[gate]]
id = "G-A"
inputs = [
  "fixture:data/a.txt",
  "source:src/",
]

[[gate]]
id = "G-B"
inputs = [
  "fixture:data/b.txt",
]
'''
REC = "docs/delivery/BD-063/receipts/"


# The fixture repositories ignore git's redirect variables. With an absolute GIT_DIR in the environment, as when
# testing in an export, `git init`, `add` and `commit` here would write to that repository instead.
GIT_REDIRECTS = ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY")


class History:
    """A throwaway repository with deterministic commit times."""

    def __init__(self, root: pathlib.Path):
        self.root, self.t = root, 1_800_000_000
        root.mkdir(parents=True)
        self.run("init", "-q", "-b", "main")
        self.repo = K.Repo(root)

    def run(self, *args: str) -> str:
        env = {**{k: v for k, v in os.environ.items() if k not in GIT_REDIRECTS},
               "GIT_AUTHOR_DATE": f"{self.t} +0000", "GIT_COMMITTER_DATE": f"{self.t} +0000",
               "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null"}
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", *args],
                              cwd=self.root, env=env, check=True, capture_output=True, text=True).stdout

    def write(self, rel: str, text: str) -> None:
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def commit(self, msg: str, files: dict[str, str] | None = None) -> str:
        for rel, text in (files or {}).items():
            self.write(rel, text)
        self.t += 3600
        self.run("add", "-A")
        self.run("commit", "-q", "-m", msg)
        return self.run("rev-parse", "HEAD").strip()

    def receipt(self, gate: str, rev: str, outcomes: dict | None = None) -> str:
        d = K.all_digests(self.repo, rev, [gate])[gate]
        return json.dumps({"schema": vi.RECEIPT_SCHEMA, "gate": gate, "row": gate, "revision": rev,
                           "digest_version": vi.DIGEST_VERSION, "digests": d,
                           "outcomes": outcomes or dict(K.GREEN)}, indent=1) + "\n"


def base_history(root: pathlib.Path) -> tuple[History, dict[str, str]]:
    h = History(root)
    r = {}
    r["r1"] = h.commit("base", {"registries/gate_inputs.toml": DECL,
                                "fchem-claims.json": json.dumps({"gate_evidence": {"G-A": {}, "G-B": {}}}),
                                "data/a.txt": "alpha\n", "data/b.txt": "beta\n", "src/lib.rs": "pub fn f() {}\n",
                                "README.md": "readme\n"})
    r["r2"] = h.commit("receipts only", {f"{REC}G-A.json": h.receipt("G-A", r["r1"]),
                                         f"{REC}G-B.json": h.receipt("G-B", r["r1"])})
    r["r3"] = h.commit("unrelated edit", {"README.md": "readme, edited\n"})
    r["r4"] = h.commit("one byte in a declared fixture", {"data/a.txt": "alphA\n"})
    r["r5"] = h.commit("revert", {"data/a.txt": "alpha\n"})
    return h, r


def spans(rows) -> list[tuple]:
    return sorted((r["gate"], r["valid_from"], r["valid_to"] or "") for r in rows)


class Base(unittest.TestCase):
    def setUp(self):
        saved = {name: os.environ.pop(name) for name in GIT_REDIRECTS if name in os.environ}
        self.addCleanup(os.environ.update, saved)
        self._d = tempfile.TemporaryDirectory()
        self.d = pathlib.Path(self._d.name)
        self.h, self.r = base_history(self.d / "repo")
        self.store = self.d / "store"
        self.window = self.d / "WINDOW.toml"

    def tearDown(self):
        self.h.repo.close()
        self._d.cleanup()

    def tick(self, name: str, ref: str = "main", last: int = 50) -> tuple[dict, pathlib.Path]:
        ledger, out, state = self.d / f"{name}.jsonl", self.d / f"{name}.json", self.d / f"{name}-state"
        doc = K.tick(self.h.repo, ref, last, self.store, ledger, out, state_dir=state, window=self.window)
        return doc, ledger

    def rows(self, ledger: pathlib.Path) -> list[dict]:
        return [json.loads(line) for line in ledger.read_text().splitlines()]

    def put(self, raw: bytes) -> str:
        self.store.mkdir(exist_ok=True)
        name = vi.b3_bytes(raw).removeprefix("b3:")
        (self.store / name).write_bytes(raw)
        return name

    def chain(self) -> list[list]:
        return self.h.repo.first_parent("main", last=100)


class Digests(Base):
    def test_batch_reader_closes_both_pipes_and_can_reopen(self):
        repo = self.h.repo
        expected = repo.show(self.r["r5"], vi.GATE_INPUTS_PATH)
        batch = repo._batch
        repo.close()
        self.assertTrue(batch.stdin.closed and batch.stdout.closed)
        self.assertEqual(batch.returncode, 0)
        repo.close()
        self.assertEqual(repo.show(self.r["r5"], vi.GATE_INPUTS_PATH), expected)

    def test_parity_with_verify_index_on_the_checkout(self):
        decls = vi.parse_gate_inputs(self.h.root / vi.GATE_INPUTS_PATH)
        mine = K.all_digests(self.h.repo, self.r["r5"])
        for g, decl in decls.items():
            self.assertEqual(mine[g], vi.compute_exec_digests(self.h.root, decl, {}), g)

    def test_parity_command_on_an_export_and_a_planted_difference(self):
        n, bad = K.parity(self.h.repo, self.r["r5"], self.d / "exports")
        self.assertEqual((n, bad), (2, []))
        real = K.all_digests
        K.all_digests = lambda repo, rev, gates=None: {**real(repo, rev, gates), "G-B": "planted"}
        try:
            n, bad = K.parity(self.h.repo, self.r["r5"], self.d / "exports2")
        finally:
            K.all_digests = real
        self.assertEqual(len(bad), 1)
        self.assertIn("G-B: git objects planted", bad[0])

    def test_rust_parity_accepts_an_equal_dump_and_names_each_planted_difference(self):
        # The dump has the shape `xtask check-gates --dump-exec-inputs` prints; its digests come from verify_index over
        # the checkout (r5), not from the keeper, so the honest case is not the keeper compared with itself.
        decls = vi.parse_gate_inputs(self.h.root / vi.GATE_INPUTS_PATH)
        honest = {"digest_version": vi.DIGEST_VERSION, "registry": vi.GATE_INPUTS_PATH,
                  "gates": {g: {"digests": vi.compute_exec_digests(self.h.root, d, {}), "env": {}}
                            for g, d in decls.items()}}
        self.assertEqual(K.rust_parity(self.h.repo, self.r["r5"], json.loads(json.dumps(honest))), (2, []))

        def planted(change) -> list[str]:
            dump = json.loads(json.dumps(honest))
            change(dump)
            return K.rust_parity(self.h.repo, self.r["r5"], dump)[1]

        group = vi.GROUPS[0]
        bad = planted(lambda d: d["gates"]["G-B"]["digests"].__setitem__(group, "b3:" + "0" * 64))
        self.assertEqual(len(bad), 1)
        self.assertIn(f"G-B {group}: git objects", bad[0])
        bad = planted(lambda d: d["gates"].pop("G-A"))
        self.assertEqual(len(bad), 1)
        self.assertIn("G-A: declared at", bad[0])
        bad = planted(lambda d: d["gates"].__setitem__("G-Z", honest["gates"]["G-A"]))
        self.assertEqual(len(bad), 1)
        self.assertIn("G-Z: in the dump but not declared", bad[0])
        bad = planted(lambda d: d.__setitem__("digest_version", "fchem-exec-input-v0"))
        self.assertEqual(len(bad), 1)
        self.assertIn("digest_version", bad[0])
        # Against r4, whose G-A input differs by one byte (r5 reverts it), the same dump differs in G-A only.
        bad = K.rust_parity(self.h.repo, self.r["r4"], json.loads(json.dumps(honest)))[1]
        self.assertTrue(bad and all(" G-A " in b for b in bad), bad)

    def test_receipt_only_and_unrelated_commits_keep_every_digest(self):
        d1, d2, d3 = (K.all_digests(self.h.repo, self.r[k]) for k in ("r1", "r2", "r3"))
        self.assertEqual(d1, d2)
        self.assertEqual(d1, d3)

    def test_a_declared_change_voids_exactly_the_gates_declaring_it(self):
        d3, d4 = K.all_digests(self.h.repo, self.r["r3"]), K.all_digests(self.h.repo, self.r["r4"])
        self.assertNotEqual(d3["G-A"], d4["G-A"])
        self.assertEqual(d3["G-B"], d4["G-B"])
        decls = K.declarations(self.h.repo, self.r["r4"])
        self.assertEqual(K.affected(decls, K.touched(self.h.repo, self.r["r4"]), ["G-A", "G-B"]), ["G-A"])
        self.assertEqual(K.affected(decls, K.touched(self.h.repo, self.r["r3"]), ["G-A", "G-B"]), [])

    def test_a_missing_declared_input_is_reported_not_hashed(self):
        self.h.run("rm", "-q", "data/b.txt")
        rev = self.h.commit("drop b")
        self.assertIn("does not resolve", K.all_digests(self.h.repo, rev)["G-B"])


class Ledger(Base):
    def test_honest_history_gives_the_expected_intervals_and_frontier(self):
        doc, ledger = self.tick("one")
        r = self.r
        self.assertEqual(spans(self.rows(ledger)), sorted([("G-A", r["r1"], r["r4"]), ("G-A", r["r5"], ""),
                                                           ("G-B", r["r1"], "")]))
        self.assertEqual((doc["green_frontier"], doc["green_at_head"], doc["gates_total"]), (r["r5"], 2, 2))
        self.assertEqual(K.check(self.h.repo, ledger, self.chain(), ["G-A", "G-B"], self.store, r["r5"]), [])

    def test_a_receipt_counts_from_the_revision_it_ran_at_not_where_it_landed(self):
        _, ledger = self.tick("t")
        r6 = self.h.commit("b changes", {"data/b.txt": "beta 2\n"})
        doc, _ = self.tick("t")
        self.assertEqual((doc["gates"]["G-B"]["fresh"], doc["gates"]["G-B"]["changed_groups"]), (False, ["fixture"]))
        self.assertEqual(doc["gates"]["G-B"]["changed_paths"], ["data/b.txt"])
        r7 = self.h.commit("land the G-B receipt", {f"{REC}G-B.json": self.h.receipt("G-B", r6)})
        doc, _ = self.tick("t")
        self.assertIn(("G-B", r6, ""), spans(self.rows(ledger)))
        self.assertEqual(doc["green_frontier"], r7)
        self.assertEqual(K.check(self.h.repo, ledger, self.chain(), ["G-A", "G-B"], self.store, r7), [])

    def test_a_receipt_does_not_count_before_the_revision_it_ran_at(self):
        h = self.h
        r6 = h.commit("b to beta 2", {"data/b.txt": "beta 2\n"})
        r7 = h.commit("b back to beta", {"data/b.txt": "beta\n"})
        r8 = h.commit("b to beta 2 again", {"data/b.txt": "beta 2\n"})
        self.put(h.receipt("G-B", r8).encode())
        receipts, _ = K.known_receipts(h.repo, r8, self.store)
        self.assertEqual(K.scratch(h.repo, r6, ["G-B"], receipts), {"G-B": (False, False)})
        self.assertEqual(K.scratch(h.repo, r8, ["G-B"], receipts), {"G-B": (True, True)})
        _, ledger = self.tick("late")
        got = sorted((row["receipt_revision"], row["valid_from"], row["valid_to"] or "")
                     for row in self.rows(ledger) if row["gate"] == "G-B")
        self.assertEqual(got, sorted([(self.r["r1"], self.r["r1"], r6), (self.r["r1"], r7, r8), (r8, r8, "")]))
        self.assertEqual(K.check(h.repo, ledger, self.chain(), ["G-A", "G-B"], self.store, r8), [])

    def test_a_row_battery_gate_counts_and_its_row_receipt_certifies_it(self):
        h = self.h
        decl = DECL + '\n[[gate]]\nid = "G-R"\ninputs = [\n  "fixture:data/r.txt",\n]\n'
        claims = {"gate_evidence": {"G-A": {}, "G-B": {}},
                  "rows": [{"implementation_status": "implemented", "gate_battery": ["G-A", "G-R"]},
                           {"implementation_status": "planned", "gate_battery": ["G-X"]}]}
        r6 = h.commit("row gate", {"registries/gate_inputs.toml": decl, "fchem-claims.json": json.dumps(claims),
                                   "data/r.txt": "r\n"})
        self.assertEqual(K.m0_gates(h.repo, r6), ["G-A", "G-B", "G-R"])
        doc, _ = self.tick("row")
        self.assertEqual((doc["gates_total"], doc["gates"]["G-R"]["why"]), (3, "no receipt"))
        row = json.loads(h.receipt("G-R", r6, dict(K.ROW_GREEN)))
        row["row"] = "Q-1"
        h.commit("row receipt", {f"{REC}Q-1/G-R.json": json.dumps(row) + "\n"})
        doc, ledger = self.tick("row")
        self.assertEqual((doc["green_at_head"], doc["gates"]["G-R"]["fresh"]), (3, True))
        self.assertEqual(K.check(h.repo, ledger, self.chain(), ["G-A", "G-B", "G-R"], self.store, h.run("rev-parse", "HEAD").strip()), [])

    def test_each_receipt_kind_is_green_only_in_its_own_validators_vocabulary(self):
        gate = {"gate": "G-A", "row": "G-A"}
        row = {"gate": "G-A", "row": "formulation/sr0-pu-conv-1/commanded-isocyanate-index"}
        cases = [(gate, {"honest": "PASS", "planted": "FAIL"}, True),
                 (gate, {"honest": "PASS", "planted": "CAUGHT"}, True),
                 (gate, {"honest": "passed", "planted": "failed"}, False),
                 (gate, {"honest": "PASS", "planted": "PASS"}, False),
                 (gate, {"honest": "PASS", "planted": "FAIL", "extra": "x"}, False),
                 (row, {"honest": "passed", "planted": "failed"}, True),
                 (row, {"honest": "PASS", "planted": "FAIL"}, False),
                 (row, {"honest": "passed", "planted": "passed"}, False),
                 (row, {"honest": "failed", "planted": "failed"}, False),
                 (row, None, False)]
        for kind, outcomes, want in cases:
            with self.subTest(row=kind["row"], outcomes=outcomes):
                self.assertIs(K.is_green({**kind, "outcomes": outcomes}), want)
        for kind in ({}, {"gate": "G-A"}, {"row": "G-A"}, {"gate": "G-A", "row": " "},
                     {"gate": None, "row": None}, {"gate": "G-A", "row": 3}):
            for outcomes in (K.GREEN, K.ROW_GREEN):
                self.assertFalse(K.is_green({**kind, "outcomes": outcomes}))

    def test_a_row_receipt_in_the_gate_vocabulary_is_fresh_but_not_green(self):
        h = self.h
        h.run("checkout", "-q", "-b", "row-vocab", self.r["r1"])
        row = json.loads(h.receipt("G-B", self.r["r1"]))
        row["row"] = "Q-1"
        rev = h.commit("row receipt, gate words", {f"{REC}Q-1/G-B.json": json.dumps(row) + "\n"})
        receipts, _ = K.known_receipts(h.repo, rev, self.store)
        self.assertEqual(K.scratch(h.repo, rev, ["G-B"], receipts), {"G-B": (True, False)})

    def test_a_fresh_receipt_with_a_failing_arm_is_fresh_but_not_green(self):
        h = self.h
        h.run("checkout", "-q", "-b", "only-red", self.r["r1"])
        rev = h.commit("red only", {f"{REC}G-B.json": h.receipt("G-B", self.r["r1"], {"honest": "PASS", "planted": "PASS"})})
        receipts, _ = K.known_receipts(h.repo, rev, self.store)
        self.assertEqual(K.scratch(h.repo, rev, ["G-B"], receipts), {"G-B": (True, False)})

    def test_replay_gives_the_same_ledger(self):
        _, a = self.tick("a")
        _, b = self.tick("b")
        self.assertEqual(a.read_bytes(), b.read_bytes())

    def test_incremental_ticks_equal_one_tick_and_the_from_scratch_check(self):
        ledger, out, state = self.d / "inc.jsonl", self.d / "inc.json", self.d / "inc-state"
        K.tick(self.h.repo, self.r["r3"], 50, self.store, ledger, out, state_dir=state, window=self.window)
        K.tick(self.h.repo, "main", 50, self.store, ledger, out, state_dir=state, window=self.window)
        _, whole = self.tick("whole")

        def strip(p):
            return {k: {f: v for f, v in row.items() if f != "recorded_at"} for k, row in K.latest_rows(p).items()}

        self.assertEqual(strip(ledger), strip(whole))
        self.assertEqual(K.check(self.h.repo, ledger, self.chain(), ["G-A", "G-B"], self.store, self.r["r5"]), [])

    def test_no_valid_to_ever_moves(self):
        ledger, out, state = self.d / "m.jsonl", self.d / "m.json", self.d / "m-state"
        K.tick(self.h.repo, self.r["r4"], 50, self.store, ledger, out, state_dir=state, window=self.window)
        closed = {k: v["valid_to"] for k, v in K.latest_rows(ledger).items() if v["valid_to"]}
        K.tick(self.h.repo, "main", 50, self.store, ledger, out, state_dir=state, window=self.window)
        after = K.latest_rows(ledger)
        self.assertEqual({k: after[k]["valid_to"] for k in closed}, closed)
        self.assertEqual(len(closed), 1)
        rows = self.rows(ledger)
        for row in rows:
            if row["valid_to"]:
                row["valid_to"] = self.r["r5"]
        ledger.write_text("".join(json.dumps(x, sort_keys=True) + "\n" for x in rows))
        with self.assertRaisesRegex(K.Refused, "valid_to would move"):
            K.tick(self.h.repo, "main", 50, self.store, ledger, out, state_dir=self.d / "m2-state", window=self.window)

    # ---- planted defects (FW-75.04 table) ----

    def test_planted_one_byte_change_marks_that_gate_void(self):
        receipts, _ = K.known_receipts(self.h.repo, self.r["r5"], self.store)
        self.assertEqual(K.scratch(self.h.repo, self.r["r4"], ["G-A", "G-B"], receipts),
                         {"G-A": (False, False), "G-B": (True, True)})

    def test_planted_receipt_of_another_gate_under_this_key_is_refused(self):
        h = self.h
        rev = h.commit("misfiled receipt", {f"{REC}G-B.json": h.receipt("G-A", self.r["r1"])})
        sha = h.run("rev-parse", f"{rev}:{REC}G-B.json").strip()
        receipts, refused = K.known_receipts(h.repo, rev, self.store)
        self.assertEqual(refused, [f"{REC}G-B.json (blob {sha[:12]}): filed under G-B but is a receipt of G-A"])
        self.assertEqual(sorted((r["gate"], r["revision"]) for r in receipts),
                         [("G-A", self.r["r1"]), ("G-B", self.r["r1"])])

    def test_planted_store_receipt_from_a_non_ancestor_is_refused(self):
        h = self.h
        h.run("checkout", "-q", "-b", "side", self.r["r3"])
        side = h.commit("side work", {"data/b.txt": "beta on a side branch\n"})
        name = self.put(h.receipt("G-B", side).encode())
        h.run("checkout", "-q", "main")
        _, refused = K.known_receipts(h.repo, self.r["r5"], self.store)
        self.assertEqual(refused, [f"store:{name}: revision {side[:12]} is not an ancestor of {self.r['r5'][:12]}"])

    def test_a_store_receipt_from_an_ancestor_counts(self):
        h = self.h
        rev = h.commit("b changes", {"data/b.txt": "beta 2\n"})
        receipts, _ = K.known_receipts(h.repo, rev, self.store)
        self.assertEqual(K.scratch(h.repo, rev, ["G-B"], receipts), {"G-B": (False, False)})
        name = self.put(h.receipt("G-B", rev).encode())
        receipts, refused = K.known_receipts(h.repo, rev, self.store)
        self.assertEqual((K.scratch(h.repo, rev, ["G-B"], receipts), refused), ({"G-B": (True, True)}, []))
        doc, _ = self.tick("s")
        self.assertEqual(doc["gates"]["G-B"]["receipt"], f"store:{name}")

    def test_planted_store_entry_whose_bytes_do_not_match_its_name_is_refused(self):
        self.store.mkdir()
        (self.store / ("0" * 64)).write_text("{}")
        _, refused = K.known_receipts(self.h.repo, self.r["r5"], self.store)
        self.assertEqual(refused, [f"store/{'0' * 64}: its bytes do not hash to its name"])

    def test_planted_launch_while_a_refresh_is_running_is_refused(self):
        self.window.write_text('running = true\nrev = "abc"\n')
        doc, _ = self.tick("w")
        self.assertEqual(doc["launch"], {"allowed": False,
                                         "why": "WINDOW.toml marks a refresh running (abc); its loop owns launches"})
        self.window.write_text("running = false\n")
        self.assertIsNone(K.may_launch(self.window, bd_063_11_passed=True, free_gib=500))
        self.assertIn("shadow mode", K.may_launch(self.window, bd_063_11_passed=False, free_gib=500))
        self.assertIn("under 100", K.may_launch(self.window, bd_063_11_passed=True, free_gib=90))

    def test_planted_interval_left_open_fails_the_from_scratch_check(self):
        _, ledger = self.tick("p")
        rows = self.rows(ledger)
        for row in rows:
            if row["valid_to"]:
                row["valid_to"] = None
        ledger.write_text("".join(json.dumps(x, sort_keys=True) + "\n" for x in rows))
        bad = K.check(self.h.repo, ledger, self.chain(), ["G-A", "G-B"], self.store, self.r["r5"])
        self.assertEqual(bad, [f"{self.r['r4'][:12]} G-A: ledger says fresh green, from scratch void"])


class Share(unittest.TestCase):
    def test_share_is_time_weighted_over_the_week_before_the_last_commit(self):
        day = 86400
        chain = [["a", 0], ["b", 2 * day], ["c", 5 * day], ["d", 9 * day]]
        self.assertEqual(K.week_share(chain, [True, False, True, False]), (round(4 / 7, 4), 1.0))
        self.assertEqual(K.week_share([["c", 6 * day], ["d", 9 * day]], [True, False]), (1.0, round(3 / 7, 4)))
        self.assertEqual(K.week_share([], []), (None, 0.0))


if __name__ == "__main__":
    unittest.main(verbosity=1)
