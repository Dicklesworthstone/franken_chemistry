# Brief: integrating the decomposition-round (D1) proposals

The D1 proposals are integrated exactly as rounds 1 and 2 were. Read `planning/beads/R1_PROPOSALS_BRIEF.md`: its
Phases A–C, its order of fix preference and its rules for every phase all apply. Read
`planning/beads/R2_PROPOSALS_BRIEF.md` too: its lesson for integrators and its rule that earlier decisions bind both
apply. Only these points change:

- **Sources.** Use the **Proposals** and **Questions for the lead** sections of the D1 logs:
  - `ROUND_D1_cc_d1.md` and `ROUND_D1_cc_d2.md` (the pilots);
  - `ROUND_D1b_cc_e1.md`, `ROUND_D1b_cc_e2.md` and `ROUND_D1b_cc_e3.md` (the plan-bead lanes);
  - `ROUND_D1f_cc_f1.md`, `ROUND_D1f_cc_f2.md` and `ROUND_D1f_cc_f3.md` (the forward epics).

  Also use the items that `D1_LEAD_RULINGS.md` sends to this cycle: the coverage-closure plan defects and the RISK-17
  mis-citation in §33.1.
- **Questions are reviewed too.** The lead did not rule on the lanes' and forward agents' questions one by one; each
  default stands in the beads for now. Give every question a register row:
  - `Default confirmed`;
  - `Overturned`, with the fix and the beads it touches;
  - `Plan defect`, which then becomes a proposal row.

  The pilots' questions were ruled on in `D1_LEAD_RULINGS.md`. Those rulings bind, unless there is new plan evidence.
- **The register** is `planning/beads/D1_PROPOSALS.md`, with IDs `D1P-NNN`. Each row gives:
  - its source (log and item);
  - its family marking (which model family raised it, as in R2);
  - its disposition (Accept, Accept with correction, Merge into D1P-xxx, Reject, or OPEN with its fail-closed
    default);
  - the exact plan text and the fix.

  Merge duplicates: several agents may have raised the same defect. The register ends with `PASS D1P REGISTER DONE`.
- **New IDs** come from block 950–999 in every family and from PD-620…659. Confirm each number with a grep before you
  mint it. Provenance is "(beads D1)".
- **The beads are now granular.** A fix that changes bead text usually lands in a child (`BD-NNN.NN`, `FW-NN.NN`),
  not in the container. A container's Done-when changes only together with the plan's §56 row, under the lesson for
  integrators. The archived full bodies are in `planning/beads/archive/`.
- **Logs.** Integration logs are `planning/beads/D1_PROPOSALS_INTEGRATION_<id>.md`, each ending with
  `PASS D1P INTEGRATION <id> DONE`. The cross-family check writes `planning/beads/D1_PROPOSALS_VERIFY_<id>.md`, ending
  with `PASS D1P VERIFY <id> DONE`.
