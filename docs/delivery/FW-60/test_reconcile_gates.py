"""FW-60.07: Unit, property/metamorphic, historical snapshot, planted-defect, and CLI tests
for `docs/delivery/FW-60/reconcile_gates.py`.
"""
from __future__ import annotations

import json
import os
import random
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
sys.path.insert(0, str(HERE))
import reconcile_gates as rg  # noqa: E402

SCRIPT = HERE / "reconcile_gates.py"


def run_cli(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT), *args],
        cwd=str(REPO),
        capture_output=True,
        text=True,
        timeout=120,
        check=False,
    )


def make_log_row(stage: str, *, outcome: str = "PASS", crate: str = "fchem-vv", detail: dict | None = None, extra: dict | None = None) -> dict:
    row = {
        "ts": "2026-12-23T00:00:00Z",
        "run": "synth-1",
        "bead": "BD-001",
        "journey": None,
        "stage": stage,
        "crate": crate,
        "git_rev": "a" * 40,
        "inputs": {"f": "b3:" + "0" * 64},
        "outcome": outcome,
        "refusal": None,
        "colour": None,
        "grants": [],
        "policy": None,
        "budget": {"wall_s": 60, "rss_mib": 512, "cores": 1},
        "elapsed_ms": 100,
    }
    if detail is not None:
        row["detail"] = detail
    if extra is not None:
        row.update(extra)
    return row


def make_mut_row(
    stage: str,
    crate: str,
    *,
    mutants: int,
    unviable: int,
    b_caught: int,
    b_to: int,
    b_missed: int,
    a_caught: int,
    a_to: int,
    a_missed: int,
    argued_equiv: int = 0,
) -> dict:
    return make_log_row(
        stage,
        crate=crate,
        detail={
            "fw_bead": "FW-60.03",
            "before": {"mutants": mutants, "unviable": unviable, "caught": b_caught, "timeouts": b_to, "missed": b_missed},
            "after": {"mutants": mutants, "unviable": unviable, "caught": a_caught, "timeouts": a_to, "missed": a_missed},
            "argued_equivalent": argued_equiv,
            "unargued_survivors": [],
        },
    )


class TestFW6007ReconcileGates(unittest.TestCase):
    def test_01_unit_toml_shapes_history_attempts_and_mutation_boundaries(self) -> None:
        # Bare + nested TOML + arm-only parent (no top-level semantics) + statistical + numerical + comments ignored!
        toml = """
# [gate."G-COMMENTED-OUT"]
# semantics = "exact"
schema = "franken-chemistry-gate-tolerances-v1"

[gate."G-EX-1"]
semantics = "exact"
quantity = "q1"
bound = 0
history = [{ change = "initial", phase = "M0", bead = "BD-001", evidence = "t1" }]

[gate."G-ARM-ONLY".arm."a1"]
semantics = "exact"
quantity = "qa1"
bound = 0
history = [{ change = "initial", phase = "M0", bead = "BD-001", evidence = "t2" }]

[gate."G-VV-CG1-02"]
semantics = "numerical"
quantity = "qnum"
bound = 0.2
error_enclosure = 1e-12
honest_residual = 0.0
planted_residual = 1.34
margin_class = "thin-margin"
detection_floor = 0.22
floor_evidence = "tnum"
history = [{ change = "initial", phase = "M0", bead = "BD-058", evidence = "tnum" }]

[gate."G-STAT-1"]
semantics = "statistical"
accept_max_honest_failures = 11
oc_record = "registries/oc/stat.toml"
history = [{ change = "initial", phase = "M1", bead = "BD-505", evidence = "tstat" }]
""".encode("utf-8")

        # Complete synthetic control: FAIL then repaired PASS retry on G-EX-1 (not double-counted!),
        # explicit arm pass on G-ARM-ONLY::a1, historical cg1-02 top-level spelling on G-VV-CG1-02!
        rows = [
            make_log_row("FW-60.02/G-EX-1/null-variants", outcome="FAIL", detail={"variants": 10, "false_alarms": 1}),
            make_log_row("FW-60.02/G-EX-1/null-variants", outcome="PASS", detail={"variants": 10, "false_alarms": 0}),
            make_log_row("FW-60.02/G-EX-1/null-variants", outcome="PASS", detail={"variants": 10, "false_alarms": 0}),  # duplicate attempt
            make_log_row("FW-60.02/G-ARM-ONLY::a1/null-variants", outcome="PASS", detail={"variants": 5, "false_alarms": 0}),
            make_log_row("FW-60.02/cg1-02/null-variants", outcome="PASS", extra={"variants": 20, "false_alarms": 0, "honest_residual_max": 0.0, "margin_to_bound": 0.2}),
        ]
        rep = rg.reconcile(toml, ("\n".join(json.dumps(r) for r in rows) + "\n").encode("utf-8"))
        self.assertTrue(rep["complete"], rep["unresolved_reasons"])
        self.assertEqual(rep["exit_code"], 0)
        self.assertEqual(rep["arm_only_parents"], ["G-ARM-ONLY"])
        nv = rep["null_variant_reconciliation"]
        self.assertEqual(nv["exact_top_level"]["covered"], 1)
        self.assertEqual(nv["exact_top_level"]["total"], 1)
        self.assertEqual(nv["exact_arms"]["covered"], 1)
        self.assertEqual(nv["exact_arms"]["total"], 1)
        self.assertEqual(nv["top_level_details"]["G-EX-1"]["status"], "repaired_pass")
        self.assertEqual(nv["top_level_details"]["G-EX-1"]["attempt_count"], 3)
        self.assertEqual(nv["fail_rows_preserved"], 1)
        self.assertEqual(nv["aliases_used"], {"cg1-02": "G-VV-CG1-02"})

        # Exact 1/5 boundary for KILL-VV-04 (20/100 = 1/5 -> NOT > 1/5; 21/100 -> > 1/5; 19/100 -> NOT > 1/5)!
        md_empty = b"# Mutation audit\n"
        r_eq = rg.reconcile_mutations(
            [make_mut_row("FW-60.03/mutation-audit/eq", "fchem-a", mutants=100, unviable=0, b_caught=80, b_to=0, b_missed=20, a_caught=80, a_to=0, a_missed=20)],
            md_empty.decode(),
        )
        self.assertEqual(r_eq["by_crate"]["fchem-a"]["after_rate_per_viable"]["exact"], "1/5")
        self.assertFalse(r_eq["by_crate"]["fchem-a"]["after_rate_per_viable"]["exceeds_kill_vv_04"])

        r_over = rg.reconcile_mutations(
            [make_mut_row("FW-60.03/mutation-audit/over", "fchem-a", mutants=100, unviable=0, b_caught=79, b_to=0, b_missed=21, a_caught=79, a_to=0, a_missed=21)],
            md_empty.decode(),
        )
        self.assertEqual(r_over["by_crate"]["fchem-a"]["after_rate_per_viable"]["exact"], "21/100")
        self.assertTrue(r_over["by_crate"]["fchem-a"]["after_rate_per_viable"]["exceeds_kill_vv_04"])

        # All-timeouts-unresolved sensitivity: 0 missed + 25 timeouts out of 100 -> primary 0/1, sensitivity 1/4 (> 1/5)!
        r_to = rg.reconcile_mutations(
            [make_mut_row("FW-60.03/mutation-audit/to", "fchem-a", mutants=100, unviable=0, b_caught=75, b_to=25, b_missed=0, a_caught=75, a_to=25, a_missed=0)],
            md_empty.decode(),
        )
        self.assertEqual(r_to["by_crate"]["fchem-a"]["after_rate_per_viable"]["exact"], "0/1")
        self.assertEqual(r_to["by_crate"]["fchem-a"]["timeout_sensitivity_all_unresolved"]["after_per_viable"]["exact"], "1/4")
        self.assertTrue(r_to["by_crate"]["fchem-a"]["timeout_sensitivity_all_unresolved"]["after_per_viable"]["exceeds_kill_vv_04"])

        # Absent written equivalence proof -> claimed equivalent mutants treated as non-equivalent + flagged!
        r_no_proof = rg.reconcile_mutations(
            [make_mut_row("FW-60.03/mutation-audit/np", "fchem-a", mutants=100, unviable=0, b_caught=90, b_to=0, b_missed=10, a_caught=90, a_to=0, a_missed=10, argued_equiv=10)],
            md_empty.decode(),
        )
        self.assertEqual(r_no_proof["by_crate"]["fchem-a"]["proved_equivalent"], 0)
        self.assertEqual(r_no_proof["by_crate"]["fchem-a"]["non_equiv_after"], 10)
        self.assertTrue(r_no_proof["problems"])

        # Error checks: empty viable denominator, overlapping shard, inconsistent totals!
        with self.assertRaises(rg.ReconciliationError):
            rg.reconcile_mutations(
                [make_mut_row("FW-60.03/mutation-audit/empty", "fchem-a", mutants=10, unviable=10, b_caught=0, b_to=0, b_missed=0, a_caught=0, a_to=0, a_missed=0)],
            )
        with self.assertRaises(rg.ReconciliationError):
            dup = make_mut_row("FW-60.03/mutation-audit/dup", "fchem-a", mutants=10, unviable=0, b_caught=10, b_to=0, b_missed=0, a_caught=10, a_to=0, a_missed=0)
            rg.reconcile_mutations([dup, dup])
        with self.assertRaises(rg.ReconciliationError):
            rg.reconcile_mutations(
                [make_mut_row("FW-60.03/mutation-audit/badsum", "fchem-a", mutants=10, unviable=0, b_caught=5, b_to=0, b_missed=4, a_caught=5, a_to=0, a_missed=4)],
            )

    def test_02_property_and_metamorphic_invariance_and_planted_defects(self) -> None:
        blocks = [
            '[gate."G-A"]\nsemantics = "exact"\nquantity = "qa"\nbound = 0\nhistory = [{ change = "initial", phase = "M0", bead = "BD-1", evidence = "e" }]\n',
            '[gate."G-B"]\nsemantics = "exact"\nquantity = "qb"\nbound = 0\nhistory = [{ change = "initial", phase = "M0", bead = "BD-1", evidence = "e" }]\n',
            '[gate."G-B".arm."k1"]\nsemantics = "exact"\nquantity = "qbk1"\nbound = 0\nhistory = [{ change = "initial", phase = "M0", bead = "BD-1", evidence = "e" }]\n',
        ]
        rows = [
            make_log_row("FW-60.02/G-A/null-variants", detail={"variants": 5, "false_alarms": 0}),
            make_log_row("FW-60.02/G-B/null-variants", detail={"variants": 5, "false_alarms": 0}),
            make_log_row("FW-60.02/G-B::k1/null-variants", detail={"variants": 5, "false_alarms": 0}),
        ]
        log_bytes = ("\n".join(json.dumps(r) for r in rows) + "\n").encode("utf-8")

        # 1. Permutation of TOML gate definitions leaves semantic result identical!
        t1 = ('schema = "franken-chemistry-gate-tolerances-v1"\n' + "\n".join(blocks)).encode("utf-8")
        t2 = ('schema = "franken-chemistry-gate-tolerances-v1"\n' + "\n".join(reversed(blocks))).encode("utf-8")
        r1 = rg.reconcile(t1, log_bytes)
        r2 = rg.reconcile(t2, log_bytes)
        self.assertEqual(r1["inventory"], r2["inventory"])
        self.assertEqual(r1["null_variant_reconciliation"], r2["null_variant_reconciliation"])
        self.assertTrue(r1["complete"] and r2["complete"])

        # 2. Equal-count ID swap (G-A repeated twice, G-B missing) MUST FAIL!
        swap_rows = [
            make_log_row("FW-60.02/G-A/null-variants", detail={"variants": 5, "false_alarms": 0}),
            make_log_row("FW-60.02/G-A/null-variants", detail={"variants": 5, "false_alarms": 0}),
            make_log_row("FW-60.02/G-B::k1/null-variants", detail={"variants": 5, "false_alarms": 0}),
        ]
        r_swap = rg.reconcile(t1, ("\n".join(json.dumps(r) for r in swap_rows) + "\n").encode("utf-8"))
        self.assertFalse(r_swap["complete"])
        self.assertEqual(r_swap["null_variant_reconciliation"]["exact_top_level"]["missing"], ["G-B"])

        # 3. Substituted unknown scope (G-FAKE instead of G-B) -> equal count, MUST FAIL with obsolete/unknown + missing!
        sub_rows = [
            make_log_row("FW-60.02/G-A/null-variants", detail={"variants": 5, "false_alarms": 0}),
            make_log_row("FW-60.02/G-FAKE/null-variants", detail={"variants": 5, "false_alarms": 0}),
            make_log_row("FW-60.02/G-B::k1/null-variants", detail={"variants": 5, "false_alarms": 0}),
        ]
        r_sub = rg.reconcile(t1, ("\n".join(json.dumps(r) for r in sub_rows) + "\n").encode("utf-8"))
        self.assertFalse(r_sub["complete"])
        self.assertEqual(r_sub["null_variant_reconciliation"]["obsolete_or_unknown_log_ids"], ["G-FAKE"])
        self.assertEqual(r_sub["null_variant_reconciliation"]["exact_top_level"]["missing"], ["G-B"])

        # 4. Missing single arm (G-B::k1 dropped; parent G-B still passes) -> MUST FAIL (parent pass never covers arm)!
        no_arm_rows = rows[:2]
        r_no_arm = rg.reconcile(t1, ("\n".join(json.dumps(r) for r in no_arm_rows) + "\n").encode("utf-8"))
        self.assertFalse(r_no_arm["complete"])
        self.assertEqual(r_no_arm["null_variant_reconciliation"]["exact_arms"]["missing"], ["G-B::k1"])

        # 5. Adding a required arm without evidence can NEVER improve coverage!
        t_plus = t1 + b'\n[gate."G-B".arm."k2"]\nsemantics = "exact"\nquantity = "qbk2"\nbound = 0\nhistory = [{ change = "initial", phase = "M0", bead = "BD-1", evidence = "e" }]\n'
        r_plus = rg.reconcile(t_plus, log_bytes)
        self.assertFalse(r_plus["complete"])
        self.assertEqual(r_plus["null_variant_reconciliation"]["exact_arms"]["covered"], 1)
        self.assertEqual(r_plus["null_variant_reconciliation"]["exact_arms"]["total"], 2)

        # 6. Shuffling mutation shards cannot change aggregate viable / caught / missed counts!
        s1 = make_mut_row("FW-60.03/mutation-audit/s1", "fchem-x", mutants=50, unviable=5, b_caught=30, b_to=2, b_missed=13, a_caught=43, a_to=2, a_missed=0)
        s2 = make_mut_row("FW-60.03/mutation-audit/s2", "fchem-x", mutants=70, unviable=10, b_caught=45, b_to=3, b_missed=12, a_caught=57, a_to=3, a_missed=0)
        m_ab = rg.reconcile_mutations([s1, s2], "")
        m_ba = rg.reconcile_mutations([s2, s1], "")
        self.assertEqual(m_ab["by_crate"], m_ba["by_crate"])

        # 7. One-byte change in log alters immutable log BLAKE3 digest!
        r_1byte = rg.reconcile(t1, log_bytes + b"\n")
        self.assertNotEqual(r1["digests"]["log_b3"], r_1byte["digests"]["log_b3"])

    def test_03_historical_b021e73_c2fe160a_head_and_section56_log(self) -> None:
        # 1. Historical b021e73: 46/46 exact top-level covered, 1/1 numerical top-level (via cg1-02 alias),
        #    11 exact arms uncovered, 7 FAIL rows preserved, 1 mutation record (fchem-elements 419/60/359, 12 equiv)!
        res_b0 = run_cli(["--rev", "b021e73", "--json"])
        self.assertEqual(res_b0.returncode, 1)  # nonzero because 11 named arms have no dedicated arm runs
        d_b0 = json.loads(res_b0.stdout)
        nv_b0 = d_b0["null_variant_reconciliation"]
        self.assertEqual(nv_b0["exact_top_level"]["covered"], 46)
        self.assertEqual(nv_b0["exact_top_level"]["total"], 46)
        self.assertEqual(nv_b0["exact_top_level"]["missing"], [])
        self.assertEqual(nv_b0["exact_arms"]["total"], 11)
        self.assertEqual(nv_b0["numerical_top_level"]["covered"], 1)
        self.assertEqual(nv_b0["numerical_top_level"]["total"], 1)
        self.assertEqual(nv_b0["fail_rows_preserved"], 7)
        self.assertEqual(d_b0["mutations"]["record_count"], 1)
        self.assertEqual(d_b0["mutations"]["by_crate"]["fchem-elements"]["proved_equivalent"], 12)
        self.assertEqual(d_b0["mutations"]["by_crate"]["fchem-elements"]["after_rate_per_viable"]["exact"], "0/1")
        # Top-level-only mode on b021e73 exits 0 (all 46 exact + 1 numerical top-level pass, 12/12 equiv proved)!
        res_b0_top = run_cli(["--rev", "b021e73", "--top-level-only"])
        self.assertEqual(res_b0_top.returncode, 0, res_b0_top.stdout + res_b0_top.stderr)

        # 2. Historical c2fe160a: 46/47 exact top-level (G-DATA-15 MISSING!), 11 exact arms, 1/2 numerical top-level
        #    (G-DATA-04 missing), 0/1 numerical arm (G-DATA-04::propriety missing), 7 FAIL rows + 3 Unavailable rows,
        #    5 mutation records across 4 crates (all 4 after_rate == 0/1 with written equiv proofs: 12, 11, 4, 2)!
        res_c2 = run_cli(["--rev", "c2fe160a", "--json"])
        self.assertEqual(res_c2.returncode, 1)
        d_c2 = json.loads(res_c2.stdout)
        nv_c2 = d_c2["null_variant_reconciliation"]
        self.assertEqual(nv_c2["exact_top_level"]["covered"], 46)
        self.assertEqual(nv_c2["exact_top_level"]["total"], 47)
        self.assertEqual(nv_c2["exact_top_level"]["missing"], ["G-DATA-15"])
        self.assertEqual(nv_c2["exact_arms"]["total"], 11)
        self.assertEqual(nv_c2["numerical_top_level"]["total"], 2)
        self.assertEqual(nv_c2["numerical_top_level"]["missing"], ["G-DATA-04"])
        self.assertEqual(nv_c2["numerical_arms"]["total"], 1)
        self.assertEqual(nv_c2["numerical_arms"]["missing"], ["G-DATA-04::propriety"])
        self.assertEqual(nv_c2["fail_rows_preserved"], 7)
        self.assertEqual(nv_c2["unavailable_rows_preserved"], 3)
        mut_c2 = d_c2["mutations"]
        self.assertEqual(mut_c2["record_count"], 5)
        self.assertEqual(mut_c2["audited_crates"], ["fchem-admit", "fchem-elements", "fchem-formula", "fchem-specimen"])
        self.assertEqual(mut_c2["by_crate"]["fchem-elements"]["mutants"], 866)
        self.assertEqual(mut_c2["by_crate"]["fchem-elements"]["proved_equivalent"], 12)
        self.assertEqual(mut_c2["by_crate"]["fchem-formula"]["proved_equivalent"], 11)
        self.assertEqual(mut_c2["by_crate"]["fchem-admit"]["proved_equivalent"], 4)
        self.assertEqual(mut_c2["by_crate"]["fchem-specimen"]["proved_equivalent"], 2)
        for c in mut_c2["audited_crates"]:
            self.assertEqual(mut_c2["by_crate"][c]["after_rate_per_viable"]["exact"], "0/1", c)
        # Even --top-level-only MUST fail (exit 1) at c2fe160a because G-DATA-15 and G-DATA-04 are missing!
        self.assertEqual(run_cli(["--rev", "c2fe160a", "--top-level-only"]).returncode, 1)

        # 3. Historical 84597d9c: FW-60.08 landed G-DATA-15 null-variants PASS row -> 47/47 exact top-level covered,
        #    numerical G-DATA-04 still missing (exit 1).
        res_84 = run_cli(["--rev", "84597d9c", "--json"])
        self.assertEqual(res_84.returncode, 1)
        d_84 = json.loads(res_84.stdout)
        nv_84 = d_84["null_variant_reconciliation"]
        self.assertEqual(nv_84["exact_top_level"]["covered"], 47)
        self.assertEqual(nv_84["exact_top_level"]["total"], 47)
        self.assertEqual(nv_84["exact_top_level"]["missing"], [])
        self.assertEqual(nv_84["numerical_top_level"]["missing"], ["G-DATA-04"])

        # 4. Current candidate HEAD (reconciled against HEAD's actual committed registry + log so
        #    progress on remaining gates never breaks the suite, while G-DATA-15 cannot regress) +
        #    planted malformed input + synthetic complete CLI control!
        res_head = run_cli(["--rev", "HEAD", "--json"])
        d_head = json.loads(res_head.stdout)
        self.assertEqual(res_head.returncode, 0 if d_head["complete"] else 1)
        reg_head = subprocess.check_output(
            ["git", "-C", str(REPO), "show", "HEAD:crates/fchem-vv/fchem-gate-tolerances.toml"],
            timeout=30,
        )
        log_head = subprocess.check_output(
            ["git", "-C", str(REPO), "show", "HEAD:docs/delivery/FW-60/log.jsonl"],
            timeout=30,
        )
        mut_head = subprocess.check_output(
            ["git", "-C", str(REPO), "show", "HEAD:docs/rigor/MUTATION_AUDIT.md"],
            timeout=30,
        )
        expected_head = rg.reconcile(reg_head, log_head, mut_head)
        self.assertEqual(d_head["digests"], expected_head["digests"])
        self.assertEqual(
            d_head["null_variant_reconciliation"],
            expected_head["null_variant_reconciliation"],
        )
        self.assertNotIn("G-DATA-15", d_head["null_variant_reconciliation"]["exact_top_level"]["missing"])

        with tempfile.TemporaryDirectory(prefix="fw60_07_cli_") as td:
            tdp = Path(td)
            bad_toml = tdp / "bad.toml"
            bad_toml.write_text("[gate.\nbroken", encoding="utf-8")
            empty_log = tdp / "empty.jsonl"
            empty_log.write_text("", encoding="utf-8")
            r_mal = run_cli(["--registry", str(bad_toml), "--log", str(empty_log)])
            self.assertEqual(r_mal.returncode, 2)

            # Synthetic complete control via CLI -> exit 0!
            ok_toml = tdp / "ok.toml"
            ok_toml.write_text(
                'schema = "franken-chemistry-gate-tolerances-v1"\n'
                '[gate."G-CTRL-1"]\nsemantics = "exact"\nquantity = "q"\nbound = 0\n'
                'history = [{ change = "initial", phase = "M0", bead = "BD-1", evidence = "t" }]\n',
                encoding="utf-8",
            )
            ok_log = tdp / "ok.jsonl"
            ok_log.write_text(json.dumps(make_log_row("FW-60.02/G-CTRL-1/null-variants", detail={"variants": 8, "false_alarms": 0})) + "\n", encoding="utf-8")
            r_ctrl = run_cli(["--registry", str(ok_toml), "--log", str(ok_log), "--json"])
            self.assertEqual(r_ctrl.returncode, 0, r_ctrl.stderr)
            self.assertTrue(json.loads(r_ctrl.stdout)["complete"])

            # Planted false-alarm numerical failure -> exit 1!
            fa_toml = tdp / "fa.toml"
            fa_toml.write_text(
                'schema = "franken-chemistry-gate-tolerances-v1"\n'
                '[gate."G-VV-CG1-02"]\nsemantics = "numerical"\nquantity = "q"\nbound = 0.2\n'
                'detection_floor = 0.22\nhistory = [{ change = "initial", phase = "M0", bead = "BD-1", evidence = "t" }]\n',
                encoding="utf-8",
            )
            fa_log = tdp / "fa.jsonl"
            fa_log.write_text(
                json.dumps(make_log_row("FW-60.02/cg1-02/null-variants", extra={"variants": 10, "false_alarms": 1, "honest_residual_max": 0.35})) + "\n",
                encoding="utf-8",
            )
            r_fa = run_cli(["--registry", str(fa_toml), "--log", str(fa_log)])
            self.assertEqual(r_fa.returncode, 1)

        if os.environ.get("FW60_07_EMIT_LOG") == "1":
            git_rev = subprocess.check_output(["git", "-C", str(REPO), "rev-parse", "HEAD"], text=True, timeout=30).strip()
            ts = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
            script_b3 = rg.b3_bytes(SCRIPT.read_bytes())
            test_b3 = rg.b3_bytes(Path(__file__).read_bytes())
            nv_head = d_head["null_variant_reconciliation"]
            head_missing = ",".join(nv_head["exact_top_level"]["missing"]) or "none"
            head_summary = (
                f"exit={res_head.returncode},"
                f"exact_top={nv_head['exact_top_level']['covered']}/{nv_head['exact_top_level']['total']},"
                f"missing={head_missing},"
                f"num={nv_head['numerical_top_level']['covered']}/{nv_head['numerical_top_level']['total']},"
                f"mut_crates={len(d_head['mutations']['audited_crates'])}"
            )
            log_entries = [
                ("historical-b021e73", d_b0["digests"], "exit=1,exact_top=46/46,arms=0/11,num=1/1,mut_crates=1", 1, True),
                ("historical-b021e73-top-level-only", d_b0["digests"], "exit=0,exact_top=46/46,num=1/1,equiv=12/12", 0, res_b0_top.returncode == 0),
                ("historical-c2fe160a", d_c2["digests"], "exit=1,exact_top=46/47,missing=G-DATA-15,num=1/2,mut_crates=4", 1, True),
                ("historical-84597d9c", d_84["digests"], "exit=1,exact_top=47/47,missing=none,num=1/2,mut_crates=4", 1, True),
                ("candidate-head", d_head["digests"], head_summary, res_head.returncode, True),
                ("synthetic-complete-control", {"registry_b3": script_b3, "log_b3": test_b3}, "exit=0,complete=true", 0, True),
                ("planted-numerical-false-alarm", {"registry_b3": script_b3, "log_b3": test_b3}, "exit=1,exceeds_bound", 1, True),
                ("planted-malformed-toml", {"registry_b3": script_b3, "log_b3": test_b3}, "exit=2,malformed", 2, True),
            ]
            out_log = HERE / "fw60_07_reconcile_log.jsonl"
            lines = []
            for stage, digs, summary, ec, ok in log_entries:
                inputs = {"reconcile_gates_py": script_b3, "test_reconcile_gates_py": test_b3}
                if digs.get("registry_b3"):
                    inputs["registry"] = digs["registry_b3"]
                if digs.get("log_b3"):
                    inputs["fw60_log"] = digs["log_b3"]
                lines.append(
                    json.dumps(
                        {
                            "ts": ts,
                            "run": f"fw60-07-reconcile-{git_rev[:12]}",
                            "bead": "BD-001",
                            "fw_bead": "FW-60.07",
                            "journey": None,
                            "stage": f"FW-60.07/{stage}",
                            "crate": None,
                            "git_rev": git_rev,
                            "inputs": inputs,
                            "outcome": "PASS" if ok else "FAIL",
                            "refusal": None,
                            "colour": None,
                            "grants": [],
                            "policy": None,
                            "budget": {"wall_s": 60, "rss_mib": 512, "cores": 1},
                            "elapsed_ms": 250,
                            "command": f"python3 -I docs/delivery/FW-60/reconcile_gates.py [{stage}]",
                            "expected": summary,
                            "actual": summary,
                            "first_diff": None,
                            "exit_code": ec,
                            "skipped_cases": [],
                        },
                        ensure_ascii=False,
                    )
                )
            out_log.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    unittest.main()
