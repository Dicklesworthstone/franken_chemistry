#!/usr/bin/env python3
"""Unit, property, metamorphic, and planted-defect tests for FW-75.08 (`simulate.py`).

Run with: python3 -I docs/delivery/FW-75/test_simulate.py
"""
from __future__ import annotations

import json
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import time
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(HERE.parent / "records")]
import simulate as sim  # noqa: E402
import verify_index as vi  # noqa: E402


def _make_hand_trace() -> tuple[dict[str, tuple[str, ...]], list[sim.Commit], dict[str, float]]:
    """Hand-built 3-gate, 6-commit trace with every policy outcome computed analytically.

    Gates (with k = 2 runners):
      G1: duration 1800s (0.5h), inputs ("a.rs",)
      G2: duration 1200s (1/3h), inputs ("b.rs",)
      G3: duration  600s (1/6h), inputs ("c.rs",)

    Longest-first order: [G1 (1800s), G2 (1200s), G3 (600s)].
      On k=2 starting at t=0:
        Runner 1: G1 [0, 1800]
        Runner 2: G2 [0, 1200], then G3 [1200, 1800]
        Round-0 makespan = 1800s (0.5h), total rch = 3600s (1.0h).

    Commits (6 total; timestamps in seconds from epoch 0):
      c0 @    0s: "docs/note.md"  (unrelated)
      c1 @  600s: "b.rs"          (voids G2 in round starting at 0s)
      c2 @  900s: "c.rs"          (voids G3 in round starting at 0s; all round jobs target r0 = round_start)
      c3 @ 1500s: "c.rs"          (voids G3)
      c4 @ 2400s: "b.rs"          (voids G2 during [1800, 3000])
      c5 @ 3600s: "docs/other.md" (unrelated)
    """
    gate_inputs = {
        "G1": ("a.rs",),
        "G2": ("b.rs",),
        "G3": ("c.rs",),
    }
    durations = {"G1": 1800.0, "G2": 1200.0, "G3": 600.0}
    commits = [
        sim.Commit(0, 0.0, "0" * 40, ("docs/note.md",)),
        sim.Commit(1, 600.0, "1" * 40, ("b.rs",)),
        sim.Commit(2, 900.0, "2" * 40, ("c.rs",)),
        sim.Commit(3, 1500.0, "3" * 40, ("c.rs",)),
        sim.Commit(4, 2400.0, "4" * 40, ("b.rs",)),
        sim.Commit(5, 3600.0, "5" * 40, ("docs/other.md",)),
    ]
    return gate_inputs, commits, durations


class TestFW7508Simulator(unittest.TestCase):
    def test_hand_built_three_gate_six_commit_trace_all_policies(self) -> None:
        gate_inputs, commits, durations = _make_hand_trace()
        all_gates = tuple(sorted(gate_inputs))
        c_gates, c_decls = sim.precompute_commit_voids(commits, gate_inputs)
        edit_rates = sim.compute_input_edit_rates(commits, c_decls)
        # Explicit start_rule: e*(0.5h) = 0.5h (1800s) with n=30 >= 20 so `quiet` waits 1800s of quiet.
        rule = sim.StartRuleTable(
            theta=0.6,
            min_n=20,
            fallback_e_hours=2.0,
            rows=(
                sim.StartRuleRow(
                    p_hours=0.5,
                    e_star_hours=0.5,
                    n=30,
                    k_survive=21,
                    survival_ratio=0.70,
                    wilson_90_lower=0.55,
                    status="ok",
                    fallback_used=False,
                ),
            ),
        )
        t0 = time.monotonic()

        # 1. `now`:
        #   Round 1 [0, 1800]: G1 fresh (eval 0), G2 voided at 600, G3 voided at 1500.
        #   Round 2 [1800, 3600]: G1 [1800,3600] fresh, G2 [1800,3000] voided at 2400, G3 [3000,3600] fresh.
        #   Round 3 [3600, 5400]: all 3 fresh (no voiding commits after 2400).
        #   Total: all_green_ts=5400 (1.5h), rch=3*3600=10800s (3.0h), blocked=0, rounds=3.
        r_now = sim.simulate_attempt(
            policy="now", attempt=0, start_ts=0.0, all_gates=all_gates, gate_inputs=gate_inputs,
            durations=durations, k=2, commits=commits, commit_gates=c_gates, commit_decls=c_decls,
            edit_rates=edit_rates, start_rule=rule, started_monotonic=t0,
        )
        self.assertAlmostEqual(r_now.all_green_ts, 5400.0)
        self.assertAlmostEqual(r_now.rch_hours, 3.0)
        self.assertAlmostEqual(r_now.blocked_hours, 0.0)
        self.assertEqual(r_now.rounds, 3)

        # 2. `quiet`:
        #   At t=0, no prior voiding commit -> starts immediately at t=0!
        #   Round 1 [0, 1800] voided (last voiding commit at 1500).
        #   Next quiet of 1800s: at 1800 last_void=1500 -> target 3300, interrupted by c4 at 2400 ->
        #   new target 2400 + 1800 = 4200 (no voiding commit in (2400, 4200]).
        #   Round 2 [4200, 6000]: all fresh!
        #   Total: all_green_ts=6000 (5/3h), rch=2.0h, blocked=0, rounds=2.
        r_quiet = sim.simulate_attempt(
            policy="quiet", attempt=0, start_ts=0.0, all_gates=all_gates, gate_inputs=gate_inputs,
            durations=durations, k=2, commits=commits, commit_gates=c_gates, commit_decls=c_decls,
            edit_rates=edit_rates, start_rule=rule, started_monotonic=t0,
        )
        self.assertAlmostEqual(r_quiet.all_green_ts, 6000.0)
        self.assertAlmostEqual(r_quiet.rch_hours, 2.0)
        self.assertAlmostEqual(r_quiet.blocked_hours, 0.0)
        self.assertEqual(r_quiet.rounds, 2)

        # 3. `certify`:
        #   Round 1 [0, 1800]: G1 fresh, missing = [G2, G3] (2 > 3/2 = 1.5 -> triggers freeze fallback!).
        #   Round 2 (freeze at snapshot 1800 for {G2, G3}):
        #     Both G2 (1200s) and G3 (600s) start at 1800 on k=2!
        #     G3 ends at 2400 (releases c.rs), G2 ends at 3000 (releases b.rs).
        #     c4 @ 2400 touches b.rs (still reserved until G2 ends at 3000) -> blocked 600s (1/6h)!
        #   Total: all_green_ts=3000, rch=(3600+1800)/3600=1.5h, blocked=600/3600=1/6h, rounds=2.
        r_cert = sim.simulate_attempt(
            policy="certify", attempt=0, start_ts=0.0, all_gates=all_gates, gate_inputs=gate_inputs,
            durations=durations, k=2, commits=commits, commit_gates=c_gates, commit_decls=c_decls,
            edit_rates=edit_rates, start_rule=rule, started_monotonic=t0,
        )
        self.assertAlmostEqual(r_cert.all_green_ts, 3000.0)
        self.assertAlmostEqual(r_cert.rch_hours, 1.5)
        self.assertAlmostEqual(r_cert.blocked_hours, 600.0 / 3600.0)
        self.assertEqual(r_cert.rounds, 2)

        # 4. `quiet+certify`:
        #   Starts at t=0 (no prior voiding commit), identical to `certify` here.
        r_qc = sim.simulate_attempt(
            policy="quiet+certify", attempt=0, start_ts=0.0, all_gates=all_gates, gate_inputs=gate_inputs,
            durations=durations, k=2, commits=commits, commit_gates=c_gates, commit_decls=c_decls,
            edit_rates=edit_rates, start_rule=rule, started_monotonic=t0,
        )
        self.assertAlmostEqual(r_qc.all_green_ts, 3000.0)
        self.assertAlmostEqual(r_qc.rch_hours, 1.5)
        self.assertAlmostEqual(r_qc.blocked_hours, 600.0 / 3600.0)
        self.assertEqual(r_qc.rounds, 2)

        # 5. `freeze`:
        #   Edit counts: c.rs=2 (dur 600s -> ratio 2/(1/6)=12), b.rs=2 (dur 1200s -> ratio 2/(1/3)=6), a.rs=0.
        #   freeze_order = [G3 (600s), G2 (1200s), G1 (1800s)].
        #   On k=2 at t=0:
        #     Runner 1: G3 [0, 600] (releases c.rs at 600!), then G1 [600, 2400] (releases a.rs at 2400).
        #     Runner 2: G2 [0, 1200] (releases b.rs at 1200!).
        #     Commits during freeze:
        #       c1 @ 600 touches b.rs -> held until 1200 => blocked 600s!
        #       c2 @ 900 touches c.rs -> already released at 600 => blocked 0s!
        #       c3 @ 1500 touches c.rs -> already released at 600 => blocked 0s!
        #       c4 @ 2400 touches b.rs -> already released at 1200 => blocked 0s!
        #   Total: all_green_ts=2400, rch=1.0h, blocked=600/3600=1/6h, rounds=1.
        r_frz = sim.simulate_attempt(
            policy="freeze", attempt=0, start_ts=0.0, all_gates=all_gates, gate_inputs=gate_inputs,
            durations=durations, k=2, commits=commits, commit_gates=c_gates, commit_decls=c_decls,
            edit_rates=edit_rates, start_rule=rule, started_monotonic=t0,
        )
        self.assertAlmostEqual(r_frz.all_green_ts, 2400.0)
        self.assertAlmostEqual(r_frz.rch_hours, 1.0)
        self.assertAlmostEqual(r_frz.blocked_hours, 600.0 / 3600.0)
        self.assertEqual(r_frz.rounds, 1)

    def test_invariants_i1_i2_i3_i4_abort_on_broken_policy_stubs(self) -> None:
        gate_inputs, commits, durations = _make_hand_trace()
        all_gates = tuple(sorted(gate_inputs))
        c_gates, c_decls = sim.precompute_commit_voids(commits, gate_inputs)
        edit_rates = sim.compute_input_edit_rates(commits, c_decls)
        rule = sim.build_start_rule_table([c.ts for c in commits if c_gates[c.index]])
        t0 = time.monotonic()

        for fault, policy in [("I1", "now"), ("I2", "now"), ("I3", "freeze"), ("I4", "now")]:
            with self.subTest(fault=fault, policy=policy):
                with self.assertRaises(sim.InvariantError) as ctx:
                    sim.simulate_attempt(
                        policy=policy, attempt=0, start_ts=0.0, all_gates=all_gates,
                        gate_inputs=gate_inputs, durations=durations, k=2, commits=commits,
                        commit_gates=c_gates, commit_decls=c_decls, edit_rates=edit_rates,
                        start_rule=rule, started_monotonic=t0, fault=fault,
                    )
                self.assertEqual(ctx.exception.invariant, fault)
                self.assertGreater(ctx.exception.step, 0)

    def test_start_rule_lookup_and_n_lt_20_fallback_and_toml_roundtrip(self) -> None:
        # 5 gaps -> n < 20 everywhere -> must fall back to 2.0h for all p.
        small = sim.build_start_rule_table([0.0, 3600.0, 7200.0, 14400.0, 21600.0])
        for row in small.rows:
            self.assertEqual(row.status, "insufficient")
            self.assertTrue(row.fallback_used)
            self.assertEqual(sim.lookup_quiet_age_seconds(small, row.p_hours * 3600.0), 7200.0)

        # 25 gaps all of length 5.0h -> for p=1.0h, e=0.0h has n=25 >= 20 and survival=1.0 >= 0.6!
        # For p=6.0h, survival=0.0 < 0.6 -> falls back to 2.0h.
        ts = [float(i * 5 * 3600) for i in range(26)]
        rich = sim.build_start_rule_table(ts)
        self.assertEqual(sim.lookup_quiet_age_seconds(rich, 3600.0), 0.0)
        self.assertEqual(sim.lookup_quiet_age_seconds(rich, 6.0 * 3600.0), 7200.0)

        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "start_rule.toml"
            sim.write_start_rule_toml(p, rich, trace_digest="b3:" + "a" * 64, registry_digest="b3:" + "b" * 64)
            reloaded = sim.load_start_rule_toml(p)
            self.assertEqual(reloaded, rich)

    def test_longest_first_and_sidney_freeze_order(self) -> None:
        durs = {"G_short": 300.0, "G_mid": 900.0, "G_long": 1800.0, "G_tie_a": 900.0}
        self.assertEqual(
            sim.longest_first_order(list(durs), durs),
            ["G_long", "G_mid", "G_tie_a", "G_short"],
        )
        gate_inputs = {
            "G_hot_fast": ("hot.rs",),
            "G_cold_slow": ("cold.rs",),
            "G_shared": ("hot.rs", "cold.rs"),
        }
        # Releasing hot.rs needs {G_hot_fast, G_shared} (rate 100 / (0.1 + 0.1) = 500/h);
        # releasing cold.rs needs {G_cold_slow, G_shared} (rate 1 / 1.1 = 0.9/h).
        order = sim.freeze_order(
            ["G_hot_fast", "G_cold_slow", "G_shared"],
            gate_inputs,
            {"G_hot_fast": 360.0, "G_shared": 360.0, "G_cold_slow": 3600.0},
            {"hot.rs": 100.0, "cold.rs": 1.0},
        )
        self.assertEqual(order[-1], "G_cold_slow")
        self.assertEqual(set(order[:2]), {"G_hot_fast", "G_shared"})

    def test_metamorphic_properties_and_determinism(self) -> None:
        gate_inputs, commits, durations = _make_hand_trace()
        times_base = sim.TimesConfig(
            source="synthetic", note="", default_seconds=1200.0, per_gate=durations,
            jitter_rel=0.0, registry_digest=None, digest="b3:" + "1" * 64,
        )
        # 1. Byte-identical determinism.
        r1 = sim.run_simulation(
            commits=commits, gate_inputs=gate_inputs, times_cfg=times_base, k=2, seed=42,
            stride_hours=6.0, trace_digest="b3:" + "2" * 64, registry_digest="b3:" + "3" * 64,
        )
        r2 = sim.run_simulation(
            commits=commits, gate_inputs=gate_inputs, times_cfg=times_base, k=2, seed=42,
            stride_hours=6.0, trace_digest="b3:" + "2" * 64, registry_digest="b3:" + "3" * 64,
        )
        self.assertEqual(r1["output_digest"], r2["output_digest"])
        self.assertEqual(json.dumps(r1["payload"], sort_keys=True), json.dumps(r2["payload"], sort_keys=True))

        # 2. Removing every commit makes every policy reach all-green on attempt 0 in max(d_g) with k >= len(gates).
        r_empty = sim.run_simulation(
            commits=[], gate_inputs=gate_inputs, times_cfg=times_base, k=len(gate_inputs), seed=42,
        )
        for s in r_empty["summaries"]:
            self.assertAlmostEqual(s.median_time_h, 1800.0 / 3600.0)
            self.assertAlmostEqual(s.max_blocked_h, 0.0)
            self.assertEqual(s.max_rounds, 1)

        # 3. Adding a commit touching no declared path (or a `receipts/` path under a declared dir) changes nothing.
        gate_inputs_dir = {
            "G1": ("crates/a/",),
            "G2": ("b.rs",),
            "G3": ("c.rs",),
        }
        base_commits = [
            sim.Commit(0, 0.0, "0" * 40, ("crates/a/src/lib.rs",)),
            sim.Commit(1, 600.0, "1" * 40, ("b.rs",)),
            sim.Commit(2, 1500.0, "2" * 40, ("c.rs",)),
            sim.Commit(3, 2400.0, "3" * 40, ("b.rs",)),
        ]
        extra_commits = sorted(
            base_commits
            + [
                sim.Commit(4, 300.0, "4" * 40, ("docs/unrelated.md",)),
                sim.Commit(5, 1000.0, "5" * 40, ("crates/a/receipts/G1.json",)),
            ],
            key=lambda c: (c.ts, c.sha),
        )
        extra_commits = [sim.Commit(i, c.ts, c.sha, c.paths) for i, c in enumerate(extra_commits)]
        rb = sim.run_simulation(commits=base_commits, gate_inputs=gate_inputs_dir, times_cfg=times_base, k=2, seed=42)
        re_ = sim.run_simulation(commits=extra_commits, gate_inputs=gate_inputs_dir, times_cfg=times_base, k=2, seed=42)
        self.assertEqual(rb["payload"]["summaries"], re_["payload"]["summaries"])

        # 4. Doubling every gate time never shortens any policy's time to all-green on a fixed trace.
        times_2x = sim.TimesConfig(
            source="synthetic", note="", default_seconds=2400.0,
            per_gate={g: d * 2.0 for g, d in durations.items()},
            jitter_rel=0.0, registry_digest=None, digest="b3:" + "9" * 64,
        )
        rng = random.Random(7508)
        for trial in range(15):
            t_cur = 0.0
            rnd_commits: list[sim.Commit] = []
            for idx in range(12):
                t_cur += rng.choice([300.0, 600.0, 1200.0, 2400.0, 5400.0])
                p = rng.choice(["a.rs", "b.rs", "c.rs", "docs/x.md"])
                rnd_commits.append(sim.Commit(idx, t_cur, f"{idx:040x}", (p,)))
            # Keep start_rule fixed across 1x and 2x so rule table doesn't vary independently of gate times.
            fixed_rule = sim.build_start_rule_table([c.ts for c in rnd_commits if c.paths[0].endswith(".rs")])
            r_1x = sim.run_simulation(
                commits=rnd_commits, gate_inputs=gate_inputs, times_cfg=times_base,
                k=2, seed=trial, start_rule=fixed_rule, stride_hours=2.0,
            )
            r_2x = sim.run_simulation(
                commits=rnd_commits, gate_inputs=gate_inputs, times_cfg=times_2x,
                k=2, seed=trial, start_rule=fixed_rule, stride_hours=2.0,
            )
            for a1, a2 in zip(r_1x["attempts"], r_2x["attempts"]):
                self.assertEqual((a1.policy, a1.attempt), (a2.policy, a2.attempt))
                self.assertGreaterEqual(
                    a2.elapsed_hours + 1e-9,
                    a1.elapsed_hours,
                    f"trial {trial} policy {a1.policy} attempt {a1.attempt}: 2x={a2.elapsed_hours} < 1x={a1.elapsed_hours}",
                )

        # 5. Policies that never freeze (`now`, `quiet`) always report 0 blocked peer hours.
        for s in r1["summaries"]:
            if s.policy in ("now", "quiet"):
                self.assertEqual(s.max_blocked_h, 0.0)

    def test_planted_defects_registry_row_drop_and_seed_replay_mismatch(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = Path(tmp)
            reg_src = ROOT / "registries/gate_inputs.toml"
            good_digest = vi.b3_file(reg_src)

            # Planted defect 2: drop the last [[gate]] row from a copy of the registry.
            text = reg_src.read_text(encoding="utf-8")
            cut = text.rfind("[[gate]]")
            self.assertGreater(cut, 0)
            corrupted_reg = tmp_dir / "gate_inputs_dropped.toml"
            corrupted_reg.write_text(text[:cut], encoding="utf-8")

            trace = tmp_dir / "TRACE.tsv"
            trace.write_text("ts\tsha\tpaths\n1000\t" + "a" * 40 + "\tdocs/x.md\n", encoding="utf-8")
            times = tmp_dir / "TIMES.toml"
            times.write_text('schema = "fchem-gate-times-v1"\nsource = "synthetic"\ndefault_seconds = 60.0\n', encoding="utf-8")

            p_drop = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "simulate.py"),
                    "--trace", str(trace),
                    "--registry", str(corrupted_reg),
                    "--registry-digest", good_digest,
                    "--times", str(times),
                    "--k", "4", "--seed", "101",
                ],
                capture_output=True, text=True,
            )
            self.assertNotEqual(p_drop.returncode, 0, "dropped registry row must be refused")
            self.assertIn("registry digest mismatch", p_drop.stderr)

            # Planted defect 4: different seed claimed as replay must produce a different digest and fail --verify-replay.
            p_s1 = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "simulate.py"),
                    "--trace", str(trace),
                    "--registry", str(reg_src),
                    "--registry-digest", good_digest,
                    "--times", str(times),
                    "--k", "4", "--seed", "101", "--json",
                ],
                capture_output=True, text=True,
            )
            self.assertEqual(p_s1.returncode, 0, p_s1.stderr)
            d1 = json.loads(p_s1.stdout)["output_digest"]

            p_s2_replay = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "simulate.py"),
                    "--trace", str(trace),
                    "--registry", str(reg_src),
                    "--registry-digest", good_digest,
                    "--times", str(times),
                    "--k", "4", "--seed", "102",
                    "--verify-replay", d1,
                ],
                capture_output=True, text=True,
            )
            self.assertNotEqual(p_s2_replay.returncode, 0, "different seed replay claim must fail")
            self.assertIn("replay verification failed", p_s2_replay.stderr)

            # Honest replay with same seed passes --verify-replay!
            p_s1_replay = subprocess.run(
                [
                    sys.executable, "-I", str(HERE / "simulate.py"),
                    "--trace", str(trace),
                    "--registry", str(reg_src),
                    "--registry-digest", good_digest,
                    "--times", str(times),
                    "--k", "4", "--seed", "101",
                    "--verify-replay", d1,
                ],
                capture_output=True, text=True,
            )
            self.assertEqual(p_s1_replay.returncode, 0, p_s1_replay.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
