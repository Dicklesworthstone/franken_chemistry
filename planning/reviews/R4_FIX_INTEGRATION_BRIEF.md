# R4 fix integration: brief for the ten integrators

## Context

**Plan.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. At dispatch it is
byte-identical to `planning/reviews/snapshots/PLAN_R3.md`, so every line number in the sources below is correct at
the start. Line numbers drift as integrators edit, so always locate text by **content**, never by line number.

**Sources (all in `planning/reviews/`):**

- `R3X_AUDIT_V1.md` … `R3X_AUDIT_V7.md`: the second-pass audit of how the 99-entry R3X deep review was reflected.
  It covers 138 findings across V1–V7 (`R3XA-Vn-NN`).
- `R4_cc_4.md` (`R4-cc_4-NN`, 10 findings) and `R4_agy_1.md` (`R4-agy_1-NN`, 8 findings): the R4 fresh-eyes
  review. Both called the plan **NOT STEADY**.
- The audit method is in `R3X_AUDIT_BRIEF.md`; the R4 marching order is
  `../brenner/intake/MO-07-plan-review-R4.md`.

In total there are 156 findings: 21 High, 77 Medium, 58 Low. Most findings give the exact current text and exact
replacement text. A machine pass located all 511 "old" blocks in the plan, each **exactly once**. The pairs of
findings whose old text touches the same plan lines are assigned to the same integrator below.

The owner's binding instruction: the external deep review must be reflected **completely and optimally**. This pass
closes the gaps the audit found and the defects R4 found. The next round, R5, must find no Critical or High defect.

## Your job, per finding you own

1. **Verify before applying.** Confirm that the problem exists in the current plan text. Then judge the fix:
   - Numerical claims: recompute with python3 (scratch under `$TMPDIR/<your-name>/`).
   - Code claims: check the pinned code read-only (`git -C /Users/jemanuel/projects/<repo> show <rev>:<path>`).
     Never run builds or mutating commands in sibling repos.
2. **Apply** the fix as proposed, or **correct** it when it is wrong or suboptimal, stating why in your log. Reject
   only with evidence. Do not loosen an epistemic rule to make something consistent: correct a wrong rule, never
   weaken a right one.
3. **Sweep for residue** of the same concept in the sections you own. If you find residue in a section another
   integrator owns, do not edit it; record it under "cross-integrator notes" in your log.
4. **Log** every finding: `Applied`, `Applied with correction`, `Rejected` or `Merged into <id>`.

## Hard rules

- **Edit tool only for the plan.** No scripts, `sed -i`, redirects or whole-file rewrites. Before each edit, re-read
  the region (Read with offset/limit). Other integrators edit the same file concurrently in other regions: if an edit
  misses, re-read and retry. Never revert, reflow or "tidy" text you do not own.
- **Never delete any file.** That includes files you create. Write only to the plan and to your own log.
- **New IDs.**
  - Use the IDs a finding proposes; they were verified unused.
  - For any additional ID, use your block below, after a grep confirms the number is unused.
  - Every new ID gets its owning register row (§50 gates, §51 kills, §53 OPEN plus the §53.2 owner packet for
    OPEN-OWN, §29.6 refusal codes, App. J ADRs, the §56 bead table) **and** an Appendix K row placed with its family.
  - No new beads are expected. If one is truly needed, it must sit above its first dependent, depend only on earlier
    rows, and carry a "Done when" that names its tests and gates.
- **No summary-count edits.** Do not edit totals such as "N gates", "K total", register counts, or line or crate
  counts. List every count your edits affect in your log; the consolidation pass recounts them all.
- **Style.**
  - FACT / DESIGN / TARGET / OPEN / HYPOTHESIS labels, and prose wrapped at about 118 characters.
  - Provenance tags: "(R3X review, <entry>)" when a fix completes an R3X entry; "(R4 review)" for R4 findings.
  - No other review-process chatter in the plan.
- **Bead edits** (I-SUB, I-DEL, I-PROC) keep §56 in topological order. After your bead edits, run
  `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Results are
  provisional while others edit, but a cycle or an unknown dependency you introduced is yours to fix.

## Partition

| Integrator | Scope | Findings | Extra-ID block |
|---|---|---|---|
| **I-EV** | Evidence contract, operation-specific grants, prediction quality versus incremental utility, refusal wording (Parts 0/I, §6–§10, §36, glossary, App. I/K) | R3XA-V1-01…18; R3XA-V2-01, V2-02, V2-11; R4-cc_4-01, cc_4-04, cc_4-07, cc_4-08; R3XA-V7-01 | 190–199; PD-270–274 |
| **I-TST** | Verification tests, VOI, durability and DUR4 sizing, design of experiments, KILL-WEDGE-05 | R3XA-V2-03…10, V2-12…22 | 200–209; PD-275–279 |
| **I-SCI1** | Science S01–S12: fluid, thermal, Stefan, network, swelling, rheology, Prony | R3XA-V3 except V3-02, V3-03, V3-07 | 210–219; PD-280–284 |
| **I-SCI2** | Science S13–S23: surfaces, adhesion, slots and tensors, sampling, TB, identifiability | R3XA-V4-04…18 | 220–229; PD-285–289 |
| **I-PROC** | Process-to-state rung (§20A), route-to-product tests, `fchem-process` wiring | R3XA-V3-02, V3-03, V3-07; R3XA-V7-02, V7-16; R4-agy_1-04 | 230–239; PD-290–294 |
| **I-DATA** | Data identity, provenance roots, transformation roles, chemdb namespaces, NL-05 | R3XA-V5-01…14; R4-cc_4-05 | 240–249; PD-295–299 |
| **I-RT** | Runtime and execution boundary (AR01), receipts and replay (AR08), determinism classes (AR10), §54.16 | R3XA-V6-01…12, V6-14; R4-cc_4-06, cc_4-09 | 250–259; PD-300–304 |
| **I-SUB** | Substrate, build and week-1/M0 beads: depgraph and worker attestation, stack lock, contracts, LOC ceiling, registries | R3XA-V6-13, V6-15…20, V6-23…26; R4-agy_1-01, -02, -03, -06, -07, -08 | 260–269; PD-305–309 |
| **I-DEL** | Delivery plan: ADR-063 shelving semantics, D-003 freeze scope, milestone table and kill lists, DAG edges | R4-cc_4-02, cc_4-03; R3XA-V6-21, V6-22; R3XA-V7-13, V7-17; R3XA-V4-01, V4-02, V4-03; R4-agy_1-05 | 270–279; PD-310–314 |
| **I-AMB** | Ambition programs A01–A10, scorecards, novelty claims, franken_manim route | R3XA-V7-03…12, V7-14, V7-15, V7-18 | 280–289; PD-315–319 |

ID blocks are numbers within any family that uses numbers (G-, KILL-, OPEN-, INV-, GF, ADR, BET, GOAL, NL, UA).
They are not BD numbers; for a bead, ask first. R4-cc_4-10 (§0.6.1 bookkeeping) is done by the consolidation pass.

## Reconciliation rules for overlapping and conflicting findings

1. **R4-cc_4-01 + R3XA-V1-10** (I-EV). Give "weakest input wins" its per-axis meaning everywhere, including NL-10,
   the §36 table, App. K and the §36.8 "minimum". A fitted card's origin is `Calibrated` (rule 5, §32.7), and its
   uncertainty comes from the joint graph. Stage G-CLM-03 by owner, so that M0's exit can close honestly.
2. **R4-cc_4-04 + R3XA-V7-01 + R3XA-V2-01/02** (I-EV). These implement EP-15's separation of prediction quality
   from incremental utility:
   - the data-only margin gates the decision-value scorecard, never the GR-3 grant;
   - KILL-RUNG-01 is a utility kill on rung investment, never a gate on `Rank`;
   - "beating a cheaper null" never defines admission.

   R4-cc_4-07 ("GR-1 plus") edits the same GR-3 sentence. V7-01 (the scorecard needs M2/M3 value sources) and
   cc_4-04 both edit §54.15 near "Research and product value". Make them one coherent edit.
3. **R3XA-V1-13 + R3XA-V2-11** (I-EV). One wording everywhere: the refusal "names the measurement or experiment
   set that would decide the question, or returns an irreducible-ambiguity result" (EP-21).
4. **R3XA-V2-02 + R3XA-V5-04 at the glossary R∅ row** ("every slot provider must beat it … measured cards"). I-EV
   applies both changes to that row. I-DATA skips V5-04's block for that row and applies V5-04 elsewhere.
5. **R4-cc_4-05 + R3XA-V5-02/03** (I-DATA).
   - Keep cc_4-05's single canonical NL-05 statement; the §7.4 and §32.8 versions must agree.
   - For the destination of latent-state inferences, V5-03 supersedes cc_4-05: `ledger/computed` is run-scoped and
     refused as a validation target, and a paper-reported ν_e has no run. Adopt the sealed `data/inferred/`
     partition, the transformation-role → claim-origin map, and INV-DATA-160/161, unless you find a stronger
     design.
   - V5-02's three root kinds (lab, reported event, evaluated reference; capped at ER-E1) must make MVC-0's
     literature corpus admissible.
6. **R4-cc_4-02 + R3XA-V4-01…03** (I-DEL). These give one shelving semantics for ADR-063 modules on the exit path:
   - shelving is an edge kind that never blocks BD-180 and G-WEDGE-02;
   - early shelving records `UNMEASURED-KILLED`, never `MEASURED-MISS`;
   - a module whose host never opened gets a state;
   - BD-401, BD-402 and BD-308 get shelved forms, and non-SRM modules get §54.9 records, G-WEDGE-04 row 5
     entries and M4 kill-list entries;
   - add KILL-RUNG-150/151 and KILL-GYM-150…152 as proposed.

   V7-17 shares the §1.7 line with V4-02, so I-DEL owns V7-17.
7. **R4-cc_4-03 + R3XA-V6-22** (I-DEL). The scoped D-003 freeze manifest is the default: §54.0 rule 7 and G-VV-101
   are right, and the §56.5 rows split. Apply V6-22's seven further restatements. The audit's synthesis check must
   hold afterwards: PCM crystallization (BD-148, BD-169, BD-400) and coating transport (BD-190, BD-353) are not
   gated on missing PU network data, and G-VV-101 tests coating transport.
8. **R3XA-V6-21 + R3XA-V7-13** (I-DEL) share the §54.0 M2 row. Make one edit with the dated lane and
   coupled-decision kills.
9. **R4-agy_1-01 + R3XA-V6-15/16** (I-SUB). On the depgraph receipt and worker attestation:
   - `depgraph-receipt` needs `--` before `--package` and an absolute `CARGO_WORKSPACE_DIR`;
   - `fs_la_closure` hashes only the `fs-la` subtree, so `xtask worker-attest` must always hash the full resolved
     normal+build closure rooted at `fchem-fsim-worker` (G-WK-101);
   - reconcile V6-15's planted foreign-workspace receipt (PD-251) with agy_1-01's FACT claim, citing the code.
10. **R4-agy_1-06 + R3XA-V6-13** (I-SUB) on the §56.0 rule 2(c) and `CONTRACT.md` heading collision. Check
    FrankenSim's actual heading convention read-only and pick one heading used consistently in §44.5, §45.5, BD-022
    and BD-604; `#![forbid(unsafe_code)]` per §44.5; and no crate-level single determinism class (§45.5, BD-604).
11. **R4-agy_1-07 + R3XA-V6-24** (I-SUB) on BD-021. Add ADR-118's `DEBT-nnn` escape hatch; the LOC ceiling never
    blocks a correctness fix; G-SUB-07 gets its exemption test (PD-252); and coverage is counted from exercised
    capabilities.
12. **R4-agy_1-02 + R3XA-V6-17** (I-SUB) on BD-010. Use the ADR-109 weekly tripwire (§41.6 rule 3, BD-605), and
    give week-1 a buildable host workspace.
13. **The process cluster** (I-PROC): R3XA-V3-02, V3-03, V3-07, V7-02, V7-16 and R4-agy_1-04 touch §20A, BD-302,
    G-RUNG-40 and the new G-RUNG-140 together. The joined route→decision test needs:
    - a retrospective M3 arm on sealed held-out data (V7-02);
    - a synthetic planted-defect arm so it runs at month 9 (V3-03);
    - transfer that keeps "mixing" (V7-16);
    - the full route-to-product chain (V3-02).

    Also fix `fchem-process`'s stack-lock, FD-02, FD-19 dev-only and BD-306 wiring (agy_1-04).
14. **R3XA-V6-01/02 and R4-cc_4-09** (I-RT) share §54.16. Record the consequence of AR01 honestly: under the
    defaults no host runs the worker or a child kernel, so the gates that need one are `Unavailable`, not a worker
    miss. Add OPEN-SUB-170 as a fallback runner class, and put BD-183's runner-absent form plus the scaled 2 GiB
    planted arm on macOS (PD-250). Make §54.16's numbering and default scenario agree with this.

## Output

Write `planning/reviews/R4_FIX_<integrator>_LOG.md`, for example `R4_FIX_I-EV_LOG.md`, containing:

1. A table: finding | severity | disposition | plan sections changed | new IDs minted | note.
2. Corrections made to proposed fixes, with the evidence.
3. Counts affected, for the consolidation pass.
4. Cross-integrator notes: residue you saw outside your scope, and any conflict with another integrator's finding.

Final reply: at most 8 lines, giving disposition counts, new IDs and anything the consolidation pass must know.
