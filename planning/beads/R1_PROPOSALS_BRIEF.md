# Brief: integrating the round-1 bead proposals into the plan and into `br`

Round 1 (elaboration) turned every skeleton into a full body. Its agents found plan defects while doing so, and the
brief (`planning/beads/BEADS_BRIEF.md`) made them write each one as a proposal rather than work around it. This pass
decides each proposal and applies the accepted ones to the plan and to `br` together (§56.7 rule 2). It runs before
polishing round 2, because round 2 polishes the beads against the corrected plan.

Read `AGENTS.md` first, then this brief, then `BEADS_BRIEF.md`. The plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`.
It is frozen as `planning/reviews/snapshots/PLAN_R7.md` (v0.9). This pass edits the live plan, and the edits carry the
provenance "(beads R1)".

## Sources

The round-1 logs, `planning/beads/ROUND_1_<agent>.md`: cc_b1, cc_b2, cc_b3, agy_b1, cc_b2t and cc_b3t. Each log has a
**Proposals** section and a **Questions for the lead** section. A question that names a plan defect is treated as a
proposal.

## Phase A: the register (one consolidator, a fresh context)

Write `planning/beads/R1_PROPOSALS.md`, one entry per distinct defect:
- **ID** `R1P-NNN`, with its sources (agent, bead, the log's own label). Merge duplicates across agents into one entry
  that lists every source.
- **Category**:
  1. an `e2e:` stage or input provider that is not an ancestor of the bead;
  2. another missing dependency;
  3. a refusal the plan names with no §29.6 code;
  4. a gate with no planted defect, so §56.0 rule 4 ("both directions live") cannot be met;
  5. a code bead with no `e2e:` stage (§56.0 rule 3);
  6. an owner or register mismatch;
  7. wording.
- **Verification.** Quote the plan text with line numbers, and recompute any number with python3. A proposal the plan
  text does not bear out is rejected, with the quote that refutes it.
- **Disposition**:
  - `Accept`;
  - `Accept with correction` (say what changed and why);
  - `Merge into R1P-xxx`;
  - `Reject` (with evidence);
  - `OPEN` (a decision only the owner can make). An `OPEN` entry gets a new OPEN item with its fail-closed default,
    and the beads follow that default.
- **The exact edit.** Give each plan change as exact current text and replacement, with any new IDs, and list the `br`
  changes it implies: which beads' Done-when text, body sections and acceptance items change, and any edge.

Choose the smallest sufficient fix, in this order of preference:
1. **Reword a Done-when** so that each clause is checkable from the bead's own ancestors. Move a clause to the bead
   that has the ancestor, or state the test as a fixture the bead owns. Do not drop the test.
2. **Use what exists.** Use an existing refusal code, planted defect, journey stage or OPEN item when one fits. Mint a
   new ID only when none fits.
3. **Add an edge** only when the bead truly cannot do its work without the other bead's output. An edge must:
   - point from a bead above to a bead below in table order, because the table is topological (§56.0);
   - create no cycle;
   - keep `check_beads_dag.py` green, including the §55.1 draws-on check and the §56.1 chain-length and SCC
     sentences. Update those sentences, and the §56.1 edge count, if they change.

   An edge across work packages usually trips the draws-on check. Prefer to route through an existing upstream bead.
   Never reorder table rows and never renumber an ID.

Never loosen an epistemic rule, reduce scope or drop a gate arm to make a proposal fit. End the register with a summary
by category and disposition, and with the line `PASS R1P REGISTER DONE`.

## Phase B: integration (one or more integrators)

Apply every accepted entry:
- **Plan.** Targeted exact-string edits only. Claude uses Edit; Gemini uses `replace`. Every new ID gets its owning
  register row and an Appendix K row, and every summary count it changes is updated. Use ID block 750–799 and PD-540…579.
  Provenance is "(beads R1)".
- **`br`, in step with the plan.** For each bead whose Done-when changed:
  - replace the body's `## Done when (plan text, verbatim)` section with the new text;
  - update any body section the change affects;
  - set acceptance item 1 to the new Done-when, keeping every other item unchanged and in order. Write the whole list
    to a file and run `br update <id> --acceptance-criteria "$(cat <file>)"`; `br` has no file form of this flag.
    Never pass `--force`. If `br` refuses the list as much shorter than the current one, an item was lost: restore it.

  Add each accepted edge with `br dep add <dependent> <dependency>`. Append a notes line to every touched bead:
  `beads R1 proposals: R1P-NNN`.
- **After every batch**, run `check_plan_ids.py`, `check_beads_dag.py`, `import_beads.py verify` and
  `import_beads.py lint`. `verify` must report `VERIFY OK`, so the plan's edges equal `br`'s, and `lint` must report
  0 with problems.

Log `planning/beads/R1_PROPOSALS_INTEGRATION_<id>.md` with one row per entry (what changed in the plan and in `br`) and
the checker outputs. End the log with `PASS R1P INTEGRATION <id> DONE`.

## Phase C: cross-family check

A verifier from the other model family checks every plan hunk and every changed bead against its register entry. For
each it asks:
- Is it right, and the smallest sufficient fix?
- Is the Done-when in `br` still verbatim?
- Does `verify` still pass?

Write `planning/beads/R1_PROPOSALS_VERIFY.md` with a verdict, then the findings with exact text, and end it with
`PASS R1P VERIFY DONE`.

## Rules for every phase

- Never delete a file. Never edit outside the plan, `br` and your own log.
- Use at most two subagents at once.
- Use `RUST_LOG=error` and `--lock-timeout 60000` for every `br` write. Never pipe a `br` write into a reader that can
  exit early.
