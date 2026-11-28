# R6 consolidation log · C-R6

Marching order: `planning/brenner/intake/MO-CONSOL-R6.md`. Consolidator: C-R6 (Claude).

Inputs:
- the plan at `e397f7e`: 15,286 lines, SHA-256 `779f627e6d4d2a0b…`, which is the hash J-DEL recorded in its final
  re-verification;
- `R6_FIX_INTEGRATION_BRIEF.md`;
- the four fix logs (`R6_FIX_J-DEL_LOG.md`, `R6_FIX_J-STAT1_LOG.md`, `R6_FIX_J-STAT2_LOG.md`, `R6_FIX_J-EPI_LOG.md`);
- the three reviews (`R6_agy_1.md`, `R6_cod_1.md`, `R6_cc_6.md`), read where a disposition needed checking.

Output: the plan at 15,288 lines (SHA-256 `044d25920a07628e…`) and this log.

**Method:**
- Every plan change was an exact-string Edit: 11 hunks against `e397f7e`, with 21 lines added and 19 removed.
- No file was deleted. No ID was minted or renumbered, so block 460–469 and PD-400–404 are unused.
- `planning/tools/check_beads_dag.py` (SHA-256 `f57ebf462f2b8c21…`) and `plan_beads_parse.py` (`13be278658510ec2…`)
  are unmodified and match J-DEL's recorded hashes. Every check the plan claims for them runs in the code (§3, rule 3),
  so the MO's one licence to edit them did not apply.

Scratch files are in `$TMPDIR/c-r6/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/c-r6/`). All of them are
read-only with respect to the repo:

| File | Purpose |
|---|---|
| `plan.diff`, `plan.wdiff`, `tools.diff` | The integrator diffs (`git diff 8b8321b e397f7e`) |
| `compact_diff.py` | A word-level hunk view of PLAN_R5 against the plan (105 change blocks; 78 git hunks) |
| `decide.py` | Recomputes every decidability statement: 24 rows, 24 hold (standard library, `fractions`) |
| `dsr_snapshot_fns.sh`, `dsr_join.sh`, `dsr_fixture/` | Runs DSR `e58169f330`'s own `_qg_source_snapshot`, extracted read-only, on a throwaway fixture repo |
| `mutate_checker.py` | Reruns J-DEL's 18 mutated-plan controls in memory through `runpy` and a `StringIO` plan |
| `bead_sweep.py` | Residue sweep over §56: worker use with no fallback form, and qualified-host use without BD-606 ancestry |
| `count.py`, `count_ext.py` | The task 6 recount. `count.py` is C-R5's counter, copied unchanged apart from its title; `count_ext.py` adds §48.14, the maps, §56.1 and the App. K PD rows |
| `presence.py` | The task 5 check for lost concurrent writes, by content |

## 1. Hunk review

I read the whole integrator diff (`git diff 8b8321b e397f7e -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
planning/tools/`) block by block, against each finding and its log entry. It has 105 word-level change blocks in the
plan and J-DEL's edits to the two tool files.

- Every block maps to exactly one finding, or to two that share a row (map below).
- Each block does what its log claims. None loosens an epistemic rule. Each one either narrows a promise to what is
  testable (BD-187, BD-120, BD-189, G-WEDGE-05, §54.0 rule 2) or adds a two-sided control.
- No block was found reversed or partly overwritten (§5).
- The e397f7e plan hash equals J-DEL's re-verification hash.

| Finding | Sev. | Blocks (plan sections) | Verdict |
|---|---|---|---|
| R6-agy_1-01 | H | §37.4 J-A-04; §43.4; §46.1; §54.4 (×3); §54.11; §56.1; BD-016; BD-177/178; BD-187; §56.5 manifest; §56.6 DESIGN and M3 rows; §56.7 | Correct. BD-187 has both forms, and its order is card and pre-evaluation checks, then the `FCHEM-WK-NOT-ADMITTED` refusal of the worker stage. The §56.1 sentence denying any non-freeze form is gone. BD-016 and BD-082 list BD-187. M2 has no other worker bead live on NR without a form (§7) |
| R6-agy_1-02 | H | §44.1 alias; BD-017; §47.6 run, receipt, hosting and verification; G-SUB-103; OPEN-SUB-103; BD-603 | Correct. The alias is the same exact string at §44.1 and BD-017. `.deps/` is materialized from both locks. The outer checkout is refused when dirty. The join compares both DSR snapshots with a triple recomputed from the commit's tree, which I reproduced with DSR's own function (§2, row J-DEL 7). J-DEL's removal of "never from --manifest-path" in §44.1 only shortens the line: BD-008 still states that fact |
| R6-agy_1-03 | H | §46.1; §46.3; G-SUB-08†; §54.2; §54.3; §54.16 (×2); §56.1; BD-081, BD-120, BD-183, BD-189, BD-606; §56.6; §56.7 | Correct, with one gap closed here (correction C1). The cycle is broken: BD-183 runs no qualified-host arm (`bead_sweep.py`: "qualified runner" 0, "20 GiB allocator" 0, "full-size" 1, a deferral). The edges BD-081/120/189 → BD-606 are in, and all 17 runner consumers have BD-606 upstream. The move left BD-183, a code bead, with no e2e named (§56.0 rule 3) |
| R6-agy_1-04 | M | §44.5; BD-026 | Correct. `br`, shimmed `cargo`, the BD-181 binary and `frankenlab` are listed; `systemd-run` and `prlimit` move to BD-606's launchers, which agrees with BD-026 and BD-606 |
| R6-agy_1-05 | M | both tool files; §56.1 (×2); BD-016; BD-082; BD-132 | Correct, but J-DEL handed one stale count to consolidation: §56.1's "12 forms / 7 forms" (correction C4). The finding named this drift |
| R6-agy_1-06 | M | §41.5; §41.6; §44.1; §44.3; G-WK-00; §54.2; §54.11; BD-008/009; BD-020; BD-026/605 | Correct. "Retires on its recorded expiry at G-WK-01" (§44.3, §54.2, §54.11) agrees with §41.6's "an `Unavailable` G-WK-01 alone does not retire it" |
| R6-agy_1-07 | L | §54.3; §54.16; BD-136 | Correct |
| R6-cc_6-01 | M | §54.16; §56.1 (×2); BD-451; checker | Correct. BD-505 sits above BD-451 in the table, and WP-05 → WP-28 is an existing draws-on relation (0 draws-on mismatches) |
| R6-cc_6-08 | L | §54.0 rule 2 | Correct. One sentence, the smaller of rule 4's two options. G-GYM-50 (§50.2 phase "month 6 (M1; BD-103)") is absent from §54.3, which shows the rule matters |
| R6-cod_1-01 | H | §27.4 (×2); G-GYM-08; BD-162 | Correct. The panel fixes y, ŷ, losses and cost. The losses are 2 and 0.1, with false-cell counts 1 and 0 (recomputed) |
| R6-cod_1-02 | H | §20A.6 joint seal (×2); G-GYM-40; §54.15; BD-306, BD-307, BD-309; §56.6 | Correct, with one residue fixed here (correction C2). BD-309's opening clause still read as a month-12 family choice on the shared branch |
| R6-cod_1-03 | H | §20A.6 G-RUNG-140; G-RUNG-140 cells; BD-306; BD-459 | Correct. The swap is sealed to reverse GR-2 (0/40 against 40/40). The receipt pair is two-sided on BD-459's test-only path, with no new edge (a BD-306 → BD-459 edge would put WP-06 into WP-40's draws-on) |
| R6-cod_1-04 | M | §20A.6 (×2); G-RUNG-40; BD-306 | Correct. Cutoffs 18 / 8 / 5 recomputed; the α-wiring vector and the sealed symmetric, continuous null are in |
| R6-cod_1-05 | M | §37.5 G-WEDGE-05 row 2; §54.7 | Correct. Both rows cite §9.7 and G-DUR-80 (e) and restate no code (rule 6) |
| R6-cod_1-06 | M | GF-41; BD-302 | Correct. The pointwise derivation, the counterexample and the 302 K known answer with tol < 0.5 K are in |
| R6-cod_1-07 | M | §38.5 GF-55 | Correct. A's `refreezes` is now computable, and PD-155 "passes A and fails B" holds |
| R6-cod_1-08 | M | §16.9; G-RUNG-62†; §56.6 | Correct. The threshold B + max(tol_c, E) is J-STAT2's correction of the reviewer's B + E, and it is right (§2) |
| R6-cod_1-09 | M | §48.3 CG0-80; BD-145 | Correct |
| R6-cc_6-02 | M | §9.7; INV-DUR-80; G-DUR-80 (§9.8, §50.2); §29.6 DUR; §38.7; §39.10; BD-504; App. K | Correct. One routing everywhere: a non-conforming prognosis or a bare print gets `-SERVICE-LIFE` first, and a qualification request on a conforming prognosis gets `-PROGNOSIS-NOT-QUALIFIED` with no kill. Nothing is loosened: emission still fires KILL-WEDGE-05 |
| R6-cc_6-03 | M | §28A.1 A09; §29.6; §39.10; G-GYM-44†; App. K (×2) | Correct. The rate is defined, PD-395 is planted, and the OPEN-OWN-10 default is untouched (§39.3 and §53.2 have no hunk) |
| R6-cc_6-04 | L | §20.1; §20.4; §48.17 | Correct |
| R6-cc_6-05 | L | §20.3; §38.7 | Correct |
| R6-cc_6-06 | L | §21.4; §29.6 [503]; §45.1; §45.4; §45.6; Part VII index; G-GYM-101†; BD-609 | Correct. The canonical [503] code is used (FCHEM-GYM-PAIRING-DETERMINISM; App. K 15114). §45.1 refuses any pairing under an uncontrolled class, so the both-conditions case resolves to [503], as J-EPI's rule says |
| R6-cc_6-07 | L | §54.15 scorecard | Correct; J-STAT1's seal-date sentence in the same subsection is a separate block (rule 8) |

### Corrections made by C-R6

| # | Where | Defect | Fix (exact-string Edit) | Evidence |
|---|---|---|---|---|
| C1 | §56.4 BD-183 | R6-agy_1-03 moved BD-183's live `J0-touch` e2e to BD-606. BD-183's Done when then named no e2e, although §56.0 rule 3 requires one for every code bead, and BD-183 cannot run BD-606's, because BD-606 depends on BD-183 | Added one sentence: the e2e (a `J0-touch` child stage under this watchdog, RSS samples in the JSON-lines log) is listed deferred with owner BD-606, which runs it after host qualification, and is never `PASS` here. This is the deferral convention of §56.0 rule 4 and BD-136, and the R5 no-runner form already used it for this bead | `bead_sweep.py`: before the fix BD-183 had no e2e clause; `decide.py` row "BD-183 e2e" |
| C2 | §56.5 BD-309 | The opening clause "One family … chosen and recorded" read as a month-12 choice even where arm (r) shares G-RUNG-40's clusters, which R6-cod_1-02 moved to month 9 (BD-306). J-STAT1 noted it under "noted, not fixed" | Scoped the clause: "…, or, where arm (r) shares G-RUNG-40's held-out clusters, adopted with the rest of the design from BD-306 (below);" | BD-309 text; §20A.6 and §54.15 already say month 9 |
| C3 | §56.1 | "667 dependency edges" after four R6 edges. "The ten added edges are classified in §54.16" omitted the four R6 edges, which §54.16 now classifies | 667 → 671; "The ten added edges and the four R6 edges are classified in §54.16"; the next two lines rewrapped | Recount: 671 edges (§6). The chains stay at 7 / 27 / 41 / 51 (checker) |
| C4 | §56.1 FACT, projections after R3X | "G-WK-00 failure (… 12 forms); G-WK-01 miss (… 7 forms)", while the checker now parses 15 and 9 from BD-016 and BD-082 | "15 forms as recounted at R6" and "9 forms" | `check_beads_dag.py`: `WK0 … forms=15`, `WK1 … forms=9` |
| C5 | App. K; Part VIII map | PD-395 added a K row without a recount | PD header 133 → 134; "Total: 1,412 IDs" → 1,413; Part VIII map "133 planted defects" → 134 | `count.py` and `count_ext.py` (§6) |
| C6 | Version row; §0.6.1 | MO task 7 | Version 0.7 (R1–R6; four consolidated integrations). Snapshots PLAN_R0 … PLAN_R6, which the lead freezes, PLAN_R6 after this consolidation. The logs list gains `R6_FIX_J-<area>_LOG.md`. The R6 row is filled and an R7 "Pending" row added | Dispositions recounted from the four logs: J-DEL 3 / 6, J-STAT1 0 / 4, J-STAT2 3 / 2, J-EPI 2 / 4 = 8 / 16 |

## 2. Decidability check (one row per added or changed test; `decide.py`, `dsr_join.sh`, `mutate_checker.py`)

(i) is the defect's failing outcome and (ii) the honest arm's passing outcome, both recomputed here. (iii) records
whether the plan states the log's decision rule. Every row holds: `decide.py` prints `SUMMARY 24 of 24 rows hold`,
and the checker and DSR runs below are all as stated.

| Test (owner) | (i) defect → recomputed | (ii) honest → recomputed | (iii) plan rule = log rule |
|---|---|---|---|
| D1 G-GYM-08 arm (d), PD-120 (J-STAT1) | The mutant deploys the island: loss 2.0, 1 false resolved cell | The assay control: loss 0.1, 0 false cells; gap 1.9. 0.99²⁰ = 0.8179069 | Yes. §27.4 states the panel, the loss definition and "matches the assay control, or labels … and leaves the island's cell and the decision unresolved" |
| D2 §20A.6 joint-seal access, BD-307 (J-STAT1) | New rule rejects 4/4 planted openings (state, product, derived score, changed digest); the R5 wording accepts 3/4 | Seal at seq 0 with a later access and an equal digest: eligible | Yes. §20A.6 and BD-307: "earliest recorded outcome or score access" and the changed-digest case |
| D3 G-RUNG-140 GR-2 swap (J-STAT1) | Mutant 0/40 correct, tail 1 > α. The arbitrary (0,1)↔(2,3) swap keeps 2/2 orders, so it could not fail | 40/40, 0.8⁴⁰ = 1.329228e-4 < 0.05/6. Smallest passing count 38 (0.007942; 37 gives 0.028462) | Yes. §20A.6 states the fixture, risk 0.2, α = 0.05/6 and both outcomes; the rule is GR-2's registered contract |
| D4 BD-459 receipt pair (J-STAT1) | Deny-all [F, F] and utility-gated [F, T], each ≠ expected [T, F] | GR-8 [T, F] | Yes. §20A.6, G-RUNG-140 and BD-459 state both directions on the test-only path (BD-157) |
| D5 G-RUNG-40 route-null envelope (J-STAT1) | A 0.05-wired function under α = 0.05/6 passes cutoff 5 w.p. 0.062342, so it is caught w.p. 0.937658; cutoff 18 caught only 0.005824. Raw loss win: 1.284e-35 and 1.619e-51 | P(X ≤ 5) = 0.992978 at 0.05/6. Cutoffs 18 / 8 / 5; P≤17 0.987910556, P≤18 0.994176442. Power floor 146 (0.006567 / 0.010285) | Yes. "the smallest 99% bound for X ~ Bin(200, α) at the assigned α", the same in §20A.6, G-RUNG-40 and BD-306 |
| D6 fixed α-wiring vector (J-STAT1) | A sign rule at 0.05 rejects five all-positive clusters (0.03125 ≤ 0.05) | At 0.05/6 it does not reject (0.03125 > 0.008333) | Yes. "between the assigned α and 0.05 must not reject", applied only where α < 0.05 |
| D7 BD-306 decision function in both branches (J-STAT1) | No-set branch without a registered function: unscorable | Digest sealed in both branches | Yes. §20A.6: "sealed whether or not a measured set exists"; BD-306: "in either case" |
| G-WEDGE-05 row 2, §54.7 (J-STAT2) | A bare print, or a non-conforming single-Arrhenius prognosis → `-SERVICE-LIFE` (routing table below) | A conforming, unqualified prognosis → accepted, no kill | Yes. Both rows cite §9.7's conformance predicate and G-DUR-80 (e), and restate no code |
| GF-41 derivation (J-STAT2) | Signed ∫C dT = −6 J for a +3 K net rise | Pointwise dT/dt ≤ P₊/C_min. Hot-wall peak 240.1776 s, 323.825675676 K = T_b + 25/37 K < 333.15 K | Yes |
| GF-41 capacity-and-work, BD-302 (J-STAT2) | Four mutants (bound or integrator, initial C or no work) all give 301 K: \|Δ\| = 1 > tol | Trace 302 K, bound 302 K | Yes. "asserts both values to the integrator's declared tolerance, which must be below 0.5 K" |
| GF-55 table, PD-155 (J-STAT2) | PD-155's positive-control set {A} ≠ the sealed {B} | A (T, F, T), B (T, T, T), C (T, T, F); B rest 0.999999999999906; C 0.6066860695 (the text form differs by 4.7e-14) | Yes. The basis (fully melted charge, original latent mass) is sealed in §38.5; G-GYM-50 cites "stated verdicts" |
| G-RUNG-62 (J-STAT2) | \|Δ\| = 0.20 → `Indeterminate`; a modulus-only null on Δ = 0.60 → fail. With tol_c = 0.10 and Δ = 0.36 → `Indeterminate`, where the reviewer's B + E rule would pass the null | A surface-aware 0.58 on Δ = 0.60 → pass | Yes. §16.9, G-RUNG-62† and §56.6 give "bound plus the larger of the contrast tolerance and the combined-error threshold" |
| CG0-80 (i), PD-180, BD-145 (J-STAT2) | G″(13) = −9763/91460 = −0.1067461185 < 0; minimum −0.1067472176 at 13.048 | On the CG0-10 grid G″ = 0.12862, 0.214, 0.18676 (so a grid there would pass); sign change at 4.3359 = √18.8 | Yes. "(i) at 13 rad/s, (ii) on the −0.3 weight", each failing on its own |
| G-DUR-80, BD-504 routing (J-EPI) | Non-conforming + qualification → `-SERVICE-LIFE`; bare → `-SERVICE-LIFE` | Conforming research → accept; conforming + qualification → `-PROGNOSIS-NOT-QUALIFIED`, no kill | Yes. §9.7: "a non-conforming prognosis refuses `FCHEM-DUR-SERVICE-LIFE` first, whatever the request" |
| G-DUR-80 C141 span (J-EPI) | — | 49.83× (1.70 decades, Ea_app 124.028 kJ/mol) at E₂ = 60; 332.13× (2.52 decades, 126.147) at E₂ = 35 | Yes. "50× to 332×" |
| PD-395 / G-GYM-44 Part A (J-EPI) | A pooled-only admission → `FCHEM-CLM-PROXY-TRANSFER`; 33/37 has tail 0.111964 > 0.05 | `Estimated`/`SeedPrior` use expressible; local 34/37 has tail 0.044986 ≤ 0.05 | Yes. G-GYM-44† states the planted model and both honest controls |
| G-GYM-44 Part B rate (J-EPI) | k = 2, M = 4, τ = 0.25 → fail; M = 0 → `Indeterminate` | k = 0, M = 4 → pass | Yes. Scored families only, zero scored is `Indeterminate`, and the bound is sealed before outcomes open |
| G-RUNG-60 label split (J-EPI) | Negative-weight coupling: G″(20) = −0.04015 < 0 and E_i < 0, while KK holds | Passive composition G″(20) = 0.22993 | Yes. "causality (CG0-10) and passivity (CG0-80) hold at every state" |
| G-GYM-101, BD-609 (J-EPI) | (cross-isa, none) with a coupling → [503]; controlled arms without a coupling → `-COUPLING-UNDECLARED`; the legacy equal-scope rule refuses the honest pair | (same-isa, cross-isa) with a coupling → accepted, scope same-isa; coupled variance ratio 0.1 | Yes. §45.6, G-GYM-101† and BD-609 give the same three clauses; §45.1 makes [503] unconditional for an uncontrolled class |
| J-DEL 1: BD-187 worker-free close | 0.06 > cap 0.05 → `FCHEM-PROT-STRAIN-DOMAIN`; no admission → `FCHEM-WK-NOT-ADMITTED` | 0.04 passes the strain predicate; no-runner live score `Unavailable` | Yes. BD-187's form gives the check order and the refusal |
| J-DEL 2: BD-136/178, §56.6 host-dependent arms | \|green ∩ unavailable\| = 1 → fail | Intersection empty | Yes. "Never `PASS`", deferred with owners, in BD-136, BD-178 and the §56.6 DESIGN paragraph |
| J-DEL 3: BD-183 scaled / BD-606 full-size G-SUB-08 | 2 GiB > 1 GiB contract; 20 GiB > 16 GiB | 0.5 < 1; 8 < 16 | Yes. Scaled arms in BD-183; full-size after G-SUB-100 in BD-606 |
| J-DEL 4: PD-250 and child e2e | A launch on `macos-dev` with 0 hard-boundary receipts fails | Refusal `FCHEM-SUB-HOST-UNQUALIFIED` before spawning | Yes (BD-606: "without starting the arm") |
| J-DEL 5: BD-120/189 timed close, OPEN-SUB-100 | A timed claim with 0 qualifying receipts | `Unavailable` with the dated `UNMEASURED-KILLED` record (KILL-RUNG-04, or BD-174's KILL-RUNG-02) | Yes. Both No-runner forms |
| J-DEL 6: BD-017 alias, BD-603 exported inputs | No alias → no `cargo xtask`; a missing or mismatched pin → refuse | The alias string `run --package xtask --locked --` is identical at §44.1 and BD-017; pins equal | Yes. §47.6: "verify the locked source hashes and refuse missing or mismatched pins" |
| J-DEL 7: BD-603 dirty refusal and clean join | Recomputed with DSR's own `_qg_source_snapshot` on `dsr_fixture/`. Dirty source with before == after: dirt `52019ae8…` ≠ clean `7c7973d8…` → refuse. Dirty lock: lock `4ae5df9d…` ≠ `f882157a…` → refuse. An unignored untracked file → refuse. Clean → dirty mid-run → refuse. Porcelain `M xtask/src/main.rs` | The triple recomputed from the commit tree equals the clean checkout's (`eeffda32…\|7c7973d8…\|f882157a…`); porcelain empty | Yes. §47.6: "Both DSR snapshots must equal the recomputed triple", with the porcelain refusal before dispatch. J-DEL's hash prefixes came from a fixture it did not keep (`$TMPDIR/J-DEL/` is empty); the separation is reproduced on mine |
| J-DEL 8: BD-603 aggregate | Each of the 8 mutations (status, dry run, skipped, missing execution, per-check exit, config, log, split directory) negates one conjunct | All conjuncts true | Yes. §47.6 lists the eight predicates (executed with exit 0, aggregate passed, non-dry-run, non-skipped, config hashes agree, log hashes, one run directory) |
| J-DEL 9: BD-026 tool boundary | A call outside the registry → one unmatched identity → refused | Zero unknowns, including `frankenlab` (dev) and BD-181's hash | Yes. §44.5 and BD-026 hold the same list |
| J-DEL 10: BD-008/009 workspace and lock | No `[workspace]`, or a changed lock hash under `--locked` → fail | Both manifests declare it; the lock hash is unchanged | Yes (BD-008, BD-009, G-WK-00) |
| J-DEL 11: BD-020/605 active probe bump | Pin B with the probe at A: 1 mismatch | 0 | Yes. "every active workspace's committed `Cargo.lock` … through retirement" |
| J-DEL 12: BD-451 PD-121 OC envelope | As-if-unselected mutant at 0.9999967 per frame: log10 P(pass) ≤ −2153.49; 6/400 > 5 rejects | Correct implementation at 0.0041004: P(X ≤ 5) = 0.9933522791 | Yes. §6.9 "at most 5 of the 400 frames … 0.99335"; BD-451 is judged by BD-505's driver |
| J-DEL 13: §54.0 phase evaluation | An exit selecting only the §54.3 names misses G-GYM-50 (§50.2 phase M1, BD-103; 0 mentions in §54.3) | Including §50's M1 gates leaves 0 omitted | Yes. §54.0 rule 2 text |
| J-DEL checker controls (18) | `mutate_checker.py`: each mutated plan exits 1 with its diagnostic (empty WP; 2 malformed rows; 2 malformed dependency cells; unparsed token; reversed range; 2 WK form mismatches; 2 BD-187 marker removals; 3 WP-row defects; 4 qualification-edge cuts) | The unmodified plan exits 0, `ALL OK` | Yes. §56.1's DESIGN bullet lists exactly these checks |
| C1: BD-183 e2e deferral (C-R6) | A silent record (no e2e) → fail; e2e `PASS` with 0 host receipts → fail | Listed deferred, owner BD-606 → pass | Stated in BD-183 as edited |

## 3. Reconciliation rules (brief rules 1–9)

| Rule | Check | Result |
|---|---|---|
| 1 No-runner delivery beyond M1 | BD-187 has both forms. M2 worker beads (`bead_sweep.py`): BD-173, BD-177, BD-178, BD-187 and BD-189 carry forms, BD-148/161/169 are gated on NR, and BD-143/162/180 do not run the worker. The BD-183 ↔ BD-606 cycle is gone, and every runner consumer has BD-606 upstream. §56.1, §56.7 item 5 (15 beads), §54.3 (its M1 subset), §54.16, BD-136 and the checker's projections agree. BD-451 → BD-505 stays inside the existing WP-05 → WP-28 draw | Holds |
| 2 DSR clean worktree | `.deps/` is materialized from both locks; the alias is defined at BD-017 (§44.1); the dirty outer checkout is refused; the join was reproduced against DSR `e58169f330`'s byte format | Holds |
| 3 Checker gaps | An empty WP, malformed rows and cells, unparsed tokens and reversed ranges fail; every control bites (18/18) and the real plan exits 0. Each §56.1 claim about the checker is run by the code | Holds |
| 4 Milestone lists | Option one: §54.0 rule 2 names §50's phase column as the register of record, with no 44-ID paste | Holds |
| 5 Selection and seals | PD-120 fixed panel; one month-9 family choice in §20A.6, §54.15, BD-306 and BD-309 (C2); a statistic-reversing swap; the receipt pair on BD-459; the cutoff at the allocated α; decidability rows D1–D7 | Holds after C2 |
| 6 Conforming prognosis | J-EPI's sites all route per §9.7. J-STAT2's M5 rows cite §9.7 and G-DUR-80 (e) and restate no code | Holds |
| 7 Frequency-domain controls | G-RUNG-60's home row: causality CG0-10, passivity CG0-80. PD-180 is sealed at 13 rad/s | Holds |
| 8 §54.15 | J-EPI changed only the Sources cell; J-STAT1 changed only the family-date sentence | Holds |
| 9 R6-cc_6-03 | Rate defined; PD-395 in J-EPI's block, with a decidability statement; OPEN-OWN-10's default unchanged (no hunk in §39.3 or §53.2) | Holds |

No two integrators' edits disagree.

## 4. Cross-integrator items

| Log | Item | Disposition |
|---|---|---|
| J-DEL | G-RUNG-140's worker-backed arms fall under §56.6's delivery rule | Verified: the §56.6 DESIGN paragraph covers minted rows. No edit needed |
| J-DEL | The §56.6 M3 provider row names its host and worker prerequisites | Verified (the multiphase-provider row: "an admitted worker on a BD-606-qualified host"). No edit needed |
| J-DEL | No J-DEL ID needs a K row. The G-SUB-08, G-SUB-103, OPEN-SUB-103 and PD-250 K rows still point to their owners. Totals and history are left to consolidation | K rows verified. Totals and history are done (C3–C6) |
| J-STAT1 | §54.15's label is J-EPI's | Verified: separate blocks |
| J-STAT1 | No BD-306 → BD-459 edge | Verified: BD-306 depends on BD-166, BD-154 and BD-158 |
| J-STAT1 | §54.12's Month 9 row needs no change | Verified: it already reads "sealed G-RUNG-40 and G-RUNG-140 design, with G-GYM-40 arm (r)'s" |
| J-STAT1 | Line split in the synthetic-arm paragraph | Verified |
| J-STAT1 | BD-309's opening clause reads like a month-12 choice | Applied (C2) |
| J-STAT1 | G-RUNG-140's live threshold authority needs M4 K-PROMO (OPEN-CLM-01) | Existing plan text. No edit needed |
| J-STAT2 | The M5 rows name no code | Verified |
| J-STAT2 | G-RUNG-60 is J-EPI's; CG0-80 and BD-145 are consistent | Verified |
| J-STAT2 | Only GF-41 and BD-302's clause were edited in §20A.6 | Verified (BD-302 already depends on BD-306) |
| J-STAT2 | The §16.9 "Gates." bullet, the K rows for PD-180, GF-41 and GF-55, and G-GYM-50 | Verified accurate |
| J-EPI | Rule 6, 7, 8 and 9 boundaries, and "no conflicts" | Verified (§3) |

## 5. Presence check (`presence.py`)

`presence.py` checks 24 findings through 90 distinctive phrases taken from the logs and the final blocks: plan text,
plus J-DEL's checker and parser code. Each phrase must occur at least once. The script does not test uniqueness;
the integrators' own checks did. Result on the final text: **24 present, 0 missing.**

Each integrator's "Final re-verification" ran on `e397f7e` (15,286 lines), after all four had finished:
- J-DEL: 95 edits (77 plan, 15 checker, 3 parser);
- J-STAT1: 23 regions;
- J-STAT2: 11 regions;
- J-EPI: 29 sites.

Each found its new text exactly once and its old text absent, and none reapplied anything. My later edits touch
integrator text only where §1 says: BD-183 (an appended sentence), BD-309 (an appended clause), and §56.1's counts
and one rewrap. No edit was lost, so none was reapplied.

## 6. Counts (recounted from the text: `count.py`, `count_ext.py`)

| Count | Stated at `e397f7e` | Recounted | Edit |
|---|---|---|---|
| App. K family headers (25) | GOAL 27, NONGOAL 9, NS 11, BET 35, INV 162, NL 13, G 252 (+2 aliases), KILL 72, ADR 85, OPEN 133, FD 35, RISK 26, UA 36, J 13, TASK 14, PROT 37, SR 10, W 7, DUR 5, ER 4, GF 28, **PD 133**, MVC 3, NULL 4, FCHEM 256 | Every header equals its rows except PD: 134 rows | PD (133) → (134) |
| App. K total | 1,412 | 1,413 rows, 1,413 unique | → 1,413 |
| §50.0 | 252 (174 outside G-VV), 13 areas | 252, and each area equals K | none |
| §51.0 | 72, 7 groups; §51.1 has 72 rows | 72 | none |
| §53.0 | 133 (114 technical, 19 owner), 8 registers | 133 / 114 / 19 | none |
| §53.2 owner packet | 19 | 19 OPEN-OWN rows | none |
| §29.6 | first table 79, register 139, canonical 218, named aliases 6, numeric 32; K FCHEM 256 | the same; 218 + 6 + 32 = 256 | none |
| Glossary | 147 terms, 5 †, 68 ⁺ | 147 / 5 / 68 | none |
| §48.0 | 74 gates (nine tiers), 29 live at month 2 | 74 / 29 | none |
| §48.14 | 29 / 47 / 64 / 74 | 29 / 47 / 64 / 74, from the staged ID lists | none |
| Part VIII map | 74 gates; **133 planted defects**; 14 rows at M0; 174 / 252; 72; 26 risks, 10 stories; 114 + 19; 16 checker rules; 13 seeds | PD 134; the rest equal | 133 → 134 |
| Part IX map | 257 beads; 41 WPs | 257; 41 | none |
| §56.1 | 257 beads (17 / 72 / 94 / 74), **667 edges**; WK0/WK1 forms **12 / 7**; D-003 29 gated, 17 released, 5 added; with WK0 32 / 19, with WK1 30 / 18; chains 7 / 27 / 41 / 51 | 257 (17 / 72 / 94 / 74), 671 edges; forms 15 / 9; the projection counts and chains equal | 667 → 671; 12 / 7 → 15 / 9 (C3, C4) |
| BD-136 / BD-178 titles | 47 / 64 live | §48.14 47 / 64 | none |
| Part 0 and Part I | Version row; §0.6.1 (R5 churn 15,206, 257 beads, 667 edges); no other register totals (sweep of lines 1–932 for counted nouns) | — | C6 |
| Plan lines | 15,286 | 15,288 at the end, the figure in the R6 row | — |

Final counter output, abridged: `count.py` printed 88 `OK` lines and `BAD: none`; `count_ext.py` printed 11 `OK`
lines and `BAD: none`. The 3 PD references with no K row (PD-183a, PD-183b, PD-185b) are sub-arm labels, identical in
PLAN_R5.

## 7. Residue sweep (whole plan, final text)

| Rule R6 replaced | Search | Hits | Disposition |
|---|---|---|---|
| M2–M3 beads that need the worker on no-runner with no no-runner form | `bead_sweep.py` over §56.5 rows naming the worker, `visco`, `fchem-laws` or `FCHEM-WK-NOT-ADMITTED`, plus direct dependencies on BD-079/081/148/161/169; §56.6 rows | 10 M2 rows; 5 M3 rows | Every M2 row is accounted for: forms on BD-173, BD-177, BD-178, BD-187 and BD-189; BD-148/161/169 gated; BD-143/162/180 do not run it. The M3 rows name an admitted worker on a BD-606-qualified host, under the §56.6 DESIGN paragraph. No residue |
| BD-183 running a qualified-host arm | "qualified runner", "20 GiB allocator", "full-size", "e2e", "J0-touch" in BD-183's row (final text) | 0, 0, 1, 2, 1 | Every hit is a deferral to BD-606: the R3X review's "BD-606 owns the deferred full-size arms and live child e2e" and C1's e2e sentence. No residue |
| A qualified-host bead without its qualifying ancestor | §56 rows naming a qualified host or runner, a timed run or `linux-cgroup2` | 11 rows | Every runner consumer has BD-606 upstream. BD-026 and BD-183 only mention BD-606. No residue |
| DSR qualification without `.deps/` or the dirty refusal | `dsr-qualify`, `dsr quality`, "clean candidate" | §47.6, G-SUB-103, OPEN-SUB-103, BD-603, ADR-103, OPEN-SUB-12 | The four operative sites carry both; ADR-103 and OPEN-SUB-12 are general. No residue |
| "Slot admissions (G-RUNG-06, -40)" | literal | 0 | — |
| "passivity and causality (CG0-10)" | literal | 0 | — |
| A conforming-prognosis site whose code or exemption differs from §9.7 | `PROGNOSIS-NOT-QUALIFIED` (11 lines); `FCHEM-DUR-SERVICE-LIFE` rows; KILL-WEDGE-05; INV-DUR-02 | 11 + 6 | All agree with §9.7. INV-DUR-02's "-PROGNOSIS-NOT-QUALIFIED" is the deciding-use refusal, and §39.4 row 10 and §39.8 are scoped. No residue |
| An M5 no-field-time sentence without the exemption | `field[- ]time` | 12 | §37.5 row 2 and §54.7 carry it. DUR1, INV-DUR-06 ("by default"), §39.8 ("no qualified claim") and the K rows are scoped. No residue |
| "Through-Tg … only from a measured master curve" | `only from a measured master curve`; `through-Tg`, `across Tg` | 1; 4 | §20.3's sentence now continues with the M3 provider route, so it is a correct use. §29.6's "one side of Tg" repair, BD-089, BD-132 and J-B-03 (skin temperature, below Tg) are correct uses. No residue |
| [503]'s "C1 pairing" | literal; `weakest-owner class`; `FCHEM-REF-503` used as an emitted code | 0; 0; 0 | The alias is named only as the alias (§45.1, §45.4, App. K) |
| An undefined "false-transfer rate" | `false-transfer` | 5 | BET-48, GOAL-48 (§4.1) and its K row point to A09, and A09 cites §50.2, where G-GYM-44† defines the rate. No residue |
| R6 seal and statistics residue (J-STAT1's list) | "at most 18 of 200 route-null", "charge regret 1", "chosen at month 12 (BD-309), rather", "swapped product endpoints fail", "after a failed risk predicate refuse" | 0 each | BD-309's opening clause was the one remaining reading (C2) |

## 8. Checker outputs (final text, 15,288 lines)

```
$ python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1709 referenced=1634 undefined=21 dup_in_K=0
  (the 21 UNDEF lines are the known provenance set: AN-001, BET-1, BET-2, BET-7, G-FC-4, GF-1, NL-1, NL-4, NL-8,
   OPEN-GYM-1, OPEN-OWN-LAB, OPEN-OWN-RIDER, UA-1…UA-9)
beads=257 edges=671 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
exit=0

$ python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?
(verbatim lines; chain paths cut at the colon, "…" marks omitted lines)
beads 257 edges 671 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
kahn visited 257 of 257 (cycle-free)
sources ['BD-001', 'BD-013'] | sinks ['BD-180']
per section {'56.2': 17, '56.3': 72, '56.4': 94, '56.5': 74}
…
chain BD-016 7:
chain BD-075 27:
chain BD-142 41:
chain BD-180 51:
…
WK0 closure beyond the listed gated set: []
WK1 closure beyond the listed gated set: []
…
normal   live=257 gated=0 released=0 added=0 forms=0 kahn=257/257 -> OK
WK0      live=252 gated=5 released=4 added=0 forms=15 kahn=252/252 -> OK
WK1      live=254 gated=3 released=3 added=0 forms=9 kahn=254/254 -> OK
NR       live=254 gated=3 released=3 added=0 forms=19 kahn=254/254 -> OK
NRh+WK0  live=252 gated=5 released=4 added=0 forms=19 kahn=252/252 -> OK
D3       live=228 gated=29 released=17 added=5 forms=5 kahn=228/228 -> OK
…  (69 further projection rows, each "-> OK")
Projections: 75 of 75 OK
…  (R2 and R3, R4 and R5 negative controls: every line ends "-> refused")
§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
WPs without beads [] | bead WPs unknown []
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']

ALL OK
exit=0

$ python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md \
    COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
exit=0
```

Other checks:
- Code fences: 108 fence lines, balanced.
- `git diff --check e397f7e -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: clean.
- Mutated-plan controls (`mutate_checker.py`): 18 of 18 bite, and the honest plan exits 0.

## 9. Handoff

- The lead freezes PLAN_R6 from this text (15,288 lines, SHA-256 `044d25920a07628e…`) and commits.
- Two things outside the plan are left untouched because the MO's write scope excludes them:
  - `AGENTS.md`'s "Where Things Are" row still says "Review rounds R1–R5";
  - `CHANGELOG.md` has no R6 entry.
- R7 is "Pending" in §0.6.1.

PASS C-R6 DONE planning/reviews/R6_CONSOLIDATION_LOG.md
