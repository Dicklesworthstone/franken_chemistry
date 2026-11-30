# Brief: the polishing-round proposals (PRP)

Polishing rounds R3 onward have their own proposals cycle, run like the D1 cycle. Read
`planning/beads/D1_PROPOSALS_BRIEF.md` and everything it points to. Its phases, its lesson for integrators and its rule
that earlier decisions bind all apply. Only these points change.

- **Sources, cycle 1.** Use the **Proposals** and **Questions** sections of these finished logs:
  - `ROUND_3_cc_p1.md`, `ROUND_3_cc_p2.md`, `ROUND_3_cc_p3.md` and `ROUND_3_cc_p4.md`;
  - `ROUND_4_cc_p5.md`, `ROUND_4_cc_p6.md`, `ROUND_4_cc_p7.md` and `ROUND_4_cod_p1.md`;
  - `ROUND_5_agy_p1.md`, `ROUND_5_agy_p2.md`, `ROUND_5_cc_p8.md` and `ROUND_5_cc_p9.md`;
  - `ROUND_6_cod_p3.md` and `ROUND_7_cod_p4.md`.

  Logs that are not finished go to a later cycle.
- **Sources, cycle 2.** The same sections, plus proposals and questions written inline under a family's line
  (`  - Proposal:`, `  - Question:`), from:
  - forward epics: `ROUND_6_cod_p5.md`, `ROUND_7_cod_p6.md`, `ROUND_8_cod_p7.md`, `ROUND_9_cod_p8.md`,
    `ROUND_10_agy_p5.md`, `ROUND_11_cod_p13.md` and `ROUND_12_cc_p15.md`;
  - lane 1: `ROUND_6_agy_p3.md`, `ROUND_6_cc_p10.md`, `ROUND_7_cod_p14.md` (partial) and `ROUND_7_cc_p14.md`;
  - lane 2: `ROUND_8_cc_p11.md`;
  - lane 3: `ROUND_6_agy_p4.md`, `ROUND_7_cod_p9.md`, `ROUND_8_cod_p10.md`, `ROUND_9_cod_p11.md`,
    `ROUND_10_cod_p12.md` and `ROUND_11_cc_p12.md`;
  - the cycle 1 recheck logs `PRP_RECHECK_cod_r1.md`, `PRP_RECHECK2_cc_v8.md` and `PRP_RECHECK3_agy_v1.md`, for any
    item they leave outside cycle 1.

  Cycle 1's register, integration and fix logs bind cycle 2. The cycle 2 register is
  `planning/beads/PRP2_PROPOSALS.md`, with IDs continuing from `PRP-054`; it ends `PASS PRP2 REGISTER DONE`. New IDs
  take the next free numbers in the ranges below. Cycle 2 logs are `PRP2_INTEGRATION_<id>.md` and
  `PRP2_VERIFY_<id>.md`, ending `PASS PRP2 INTEGRATION <id> DONE` and `PASS PRP2 VERIFY <id> DONE`.
- **Integration carries each amendment into the beads.** After changing a rule in the plan, the integrator updates
  every child, in every lane, that quotes or implements the rule. Cycle 1's integration did not do this for three
  cross-cutting rules, and later rounds kept finding the residue (`PRP1_AMENDMENT_CHECKLIST.md`). The verifier checks
  this propagation for each amended rule.
- **Check the live state first.** A proposal or question may already be resolved, by the D1 cycle (its register, its
  integration, and the fix logs `D1_PROPOSALS_FIX_*.md` and `*_FIX2_*`/`*_FIX3_*`) or by a later round. Before giving
  an entry a disposition, check the current plan and the live `br` text. If it is resolved, record `Resolved`, with the
  commit or log that resolved it.
- **Questions.** Every question gets a row:
  - `Default confirmed`;
  - `Overturned`, with the fix and the beads it touches;
  - `Plan defect`, which then becomes a proposal row;
  - `Resolved`.

  Check each default against the plan: Codex's full check of the D1 defaults found 13% wrong.
- **The register** is `planning/beads/PRP_PROPOSALS.md`, with IDs `PRP-NNN`. Each row gives:
  - its source (log and item);
  - its family marking (who raised it);
  - its disposition (Accept, Accept with correction, Merge into PRP-xxx, Reject, Resolved, or OPEN with its
    fail-closed default);
  - the exact plan text and the fix.

  Merge duplicates. The register ends with `PASS PRP REGISTER DONE`.
- **New IDs** come from 959–999 in every family and from PD-634…659. Confirm each number with a grep before you mint
  it. Provenance is "(beads PRP)".
- **Logs.** Integration logs are `planning/beads/PRP_INTEGRATION_<id>.md`, ending `PASS PRP INTEGRATION <id> DONE`.
  The cross-family check writes `planning/beads/PRP_VERIFY_<id>.md`, ending `PASS PRP VERIFY <id> DONE`.
