# Brief: integrating the round-2 bead proposals

Round 2 integrates its proposals exactly as round 1 did. Read `planning/beads/R1_PROPOSALS_BRIEF.md`: its Phases A–C,
its order of fix preference and its rules for every phase all apply, with only these changes.

## What changes for round 2

- **Sources** are the round-2 logs, `planning/beads/ROUND_2_<agent>.md`: cc_p1, cc_p2, cc_p3 and agy_p1. Use each
  log's **Proposals** and **Questions for the lead** sections.
- **The register** is `planning/beads/R2_PROPOSALS.md`, with IDs `R2P-NNN`. It ends with `PASS R2P REGISTER DONE`.
- **New IDs** come from block 900–949 in every family, which a grep shows unused, and from PD-580…619. Confirm each
  number with a grep before you mint it. Provenance is "(beads R2)".
- **Integration logs** are `planning/beads/R2_PROPOSALS_INTEGRATION_<id>.md`, each ending with
  `PASS R2P INTEGRATION <id> DONE`. The cross-family check writes `planning/beads/R2_PROPOSALS_VERIFY_<id>.md`,
  ending with `PASS R2P VERIFY <id> DONE`.
- **Earlier decisions bind.** Before accepting a proposal, check `R1_PROPOSALS.md`, the R1 fix log
  (`R1_PROPOSALS_FIX_agy_f1.md`) and the re-check sections of `R1_PROPOSALS_VERIFY_cc_v{1,2,3}.md`. A proposal that
  reopens a settled point needs new plan evidence. One example is the signing language, where R1P-023 defers to
  OPEN-OWN-100.

## A lesson from round 1 that binds integrators

Round 1's integration lost content in five of its Highs: a reworded Done-when silently dropped a test, an output or a
guard. So every integrator must do the following for each Done-when it changes:
- Split the old and the new text into clauses: every test, output, refusal, guard, timing rule and named arm.
- Show in the log that each old clause survives, either in the new text or moved to the named bead's Done-when, quoted
  there.
- Show that any bead the new text names is a descendant (for "reruns"/"checks") or an ancestor (for "uses"), checked
  with `beads_graph.json` or `check_beads_dag.py`, not assumed.

A clause may leave a Done-when only when the register entry says where it goes. Narrowing any rule's scope counts as
loosening it, and is a High.

## For leads and verifiers

A verifier's file is final only when its PASS line is written and its pane is idle. Agents have gone on editing after
writing PASS.
