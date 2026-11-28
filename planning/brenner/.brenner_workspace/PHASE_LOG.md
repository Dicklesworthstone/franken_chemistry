# Phase proof log: RS-20261127-how-should-frankenchemistry-be

Operator: the lead Claude Code session. Coordination: ntm-inbox (Agent Mail health timed out twice; see
`phase0_scope_decision.md`). Dispatch was manual (`ntm send`) throughout. No native `ntm pipeline run` was used, so
no pipeline run id or causality export exists; that is the recorded degraded path ("pipeline amnesia"). The marching
orders in `intake/` are the replayable record.

## Phase 0 proof
- Artifacts: `.brenner_workspace/phase0_scope_decision.md`, `phase0_skill_inventory.json`.
- Decision: advance. Mode: design-space investigation, tier T4, roster Squad (cc:3, cod:1, agy:1).
- Residual risk: degraded coordination (no Agent Mail reservations); mitigated by one output file per pane.

## Phase 1 proof
- Artifacts: `intake/question_of_record.md`. Beads: Q-001 `bb-uqo`.
- Falsifier status: present in Q-001.
- Decision: advance.

## Phase 2 proof
- Artifacts: panes onboarded by `intake/MO-PASS-B1-B5.md`. All five panes acknowledged with a `PASS` line.
- Decision: advance.

## Phase 3 proof
- Artifacts: `analyses/B1`–`B5`, then gap passes `B6` and `B7` (`intake/MO-ADJ-B6-B7.md`).
- Beads: H-000 `bb-cdm` plus 30 pass hypotheses H-B1-A … H-B6-E.
- Third alternatives: 6 (`origin:third_alternative`: H-B1-E, H-B2-E, H-B3-E, H-B4-D, H-B5-E, H-B6-E).
- Decision: advance.

## Phase 4–5 proof
- Artifacts:
  - cross-exams: `analyses/X1`–`X5` (`intake/MO-X-cross-exam.md`);
  - adjudications: `analyses/ADJ_cc2_X1_X4_X5.md`, `ADJ_cc3_X2.md`, `ADJ_cod1_X3.md`. Each adjudicator neither
    wrote the pass nor the attack.
- Hypothesis states after adjudication (from bead bodies):
  - 10 killed: H-B1-C, H-B2-A, H-B2-B, H-B3-A, H-B3-B, H-B4-A, H-B4-B, H-B5-A, H-B5-C, H-B6-A;
  - 12 downgraded;
  - 9 survived: H-B1-D, H-B1-E, H-B2-E, H-B3-C, H-B3-D, H-B4-D, H-B5-E, H-B6-E and H-000;
  - 0 active.
- H-000 was set to `survived` on 2026-11-27 by the operator from meta-synthesis §1. Its falsifier did not fire, and
  its residual test is carried as plan BET-14 and BET-07.
- Falsifier status: fired on the killed set (each adjudication cites the decisive premise).
- Decision: advance.

## Phase 6 proof
- Artifacts:
  - per-family distillations: `distillations/by_cc.md`, `by_cod.md`, `by_agy.md`;
  - `distillations/disagreement_register.md` (D-001–D-015) and `distillations/meta_synthesis.md`;
  - reconciliation: `analyses/R1_unified_crate_map_and_schema.md`.
- Quality gate: `disagreement-register-lint.sh` reports 15 entries against 3 required, lint clean (re-run
  2026-11-27).
- Independent cross-check: MOR run `20261127T185330Z` (152 audited claims; `validate_mor_run.py --phase final`: 0
  errors, 2 warnings).
- Decision: advance to the plan (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`), then Phase 7 fresh-eyes review
  of the plan (`intake/MO-07-plan-review-R1.md`).
- Residual risk: the owner's exact words on "bottom-up" were not inspectable (MOR C041). Middle-out is the default
  until OPEN-OWN-04 is ruled.
