# Brief: decomposing the plan beads into granular tasks

The owner asked for a comprehensive, granular set of beads: "tasks, subtasks, and dependency structure overlaid", so
detailed that nobody needs the plan again (the beads-workflow skill). The 258 plan beads (§56) are coarse: the median
body is about 12,800 characters, and one bead is often a whole crate or a whole gate. So each plan bead becomes the
parent of granular child tasks. A child must be self-contained, so an agent can work it from the child alone.

Read `AGENTS.md` first, then this brief, then `planning/beads/BEADS_BRIEF.md`. Its rules on plan fidelity and on what
you may change still bind you.

## The hierarchy

| Level | Ref | `br` type | Parent | Made by |
|---|---|---|---|---|
| Work-package epic | `WP-NN` (§55.1) | epic | none | `import_beads.py epics` |
| Plan bead | `BD-NNN` (§56) | feature; epic once decomposed | its WP epic | the import; id, title, edges and Done-when never change |
| Child task | `BD-NNN.NN`, from `.01`, in build order | task | its plan bead | the decomposition rounds |
| Forward epic | `FW-NN` (one per §56.6 row, M3 and later) | epic | none | `import_beads.py forward` |
| Forward child | `FW-NN.NN` | task | its FW epic | the decomposition rounds |

The refs go in the title (`BD-036.01 Parse the formula grammar`) and in `--external-ref`. `br` gives children its own
ids (`fc-bd-036-om8.1`). Resolve plan beads through `docs/delivery/bead_map.tsv`, and epics and children through
`docs/delivery/hierarchy_map.tsv`, which `import_beads.py verify` rewrites.

## What a child is

A child is one coherent unit that one agent can finish, test and close in a focused session, from a few hours to
about two days. Examples:
- one module or type family in one crate;
- one CLI verb or API surface;
- one schema with its validator and fixtures;
- one group of refusal codes with their tests;
- one gate arm with its planted defect and its honest control;
- one journey stage with its log fields;
- one data-pack step: acquisition, rights record, ingest or validation;
- one ADR, owner ruling or upstream-ask record;
- one benchmark or probe.

Typical counts:

| Bead kind | Children |
|---|---|
| Code | 5–15 |
| Gate | one per arm, plus the harness; the gate record may be the close-out (BD-020.18 is both) |
| Journey | one per stage, plus one record per gate row or kill status the journey reports, plus the receipt |
| Data | 3–8 |
| Owner-ruling, ask, receipt or exit | 1–4, or `Atomic` |

A journey cites the crate-level gate arms it relies on (their planted defects run in the crate's bead), and does
not duplicate them as its own arms. The form logic of a journey with forms (admitted, pre-gate, kill branch,
no-runner) goes in its first stage child.

The pilots are the reference examples: BD-036 (code, 17 children), BD-020 (gate, 18), BD-130 (journey, 14), BD-004
(8), BD-039 (6), BD-035 (3) and BD-002 (Atomic). Read the Decomposition section and two children of the one
closest to your bead's kind before you start.

Rules for every decomposition:
- **The last child is the close-out:** `BD-NNN.NN Close-out: run the Done-when and assemble the evidence`.
  - It depends on every other child, directly or through siblings. `lint` checks this, and that a decomposed bead
    has exactly one child titled `Close-out`. A child added later (in polishing) keeps the next number and gets an
    edge from the close-out.
  - It runs the parent's verbatim Done-when end to end, and gathers the evidence that the parent's "Evidence required
    to close" names.
  - The parent closes on that evidence.
- **Drop nothing.** Every clause of the parent's Done-when goes to at least one named child, and so does every test,
  refusal, gate arm, planted defect, log field, budget and evidence item in the parent's body.
  - This is the failure that cost round 1 five Highs: see `R2_PROPOSALS_BRIEF.md`.
- **Invent nothing.** Content the plan does not support is a proposal in your log, not a child. A path or name the
  plan does not give is `[U]`, with the fail-closed default.
- **Every child carries its own tests,** with detailed logging:
  - unit tests;
  - property or metamorphic tests where the plan names an invariant;
  - an end-to-end and logging section with the JSON-lines fields and what a failing run prints.

  When a section cannot apply, write "none, because …" under its heading. A record child, for example, has no unit
  test.
- **Atomic beads.** A bead that is already one unit (most owner rulings and asks, single records) stays atomic. Its
  `## Decomposition` section says `Atomic: <reason>`, and the bead itself is the task. It still carries the
  **Clause coverage** list, with every clause mapped to the bead itself.

## The parent's `## Decomposition` section

Add this section to the plan bead's body, directly above `## Done when (plan text, verbatim)`. It has two parts:
1. A table: `| Child | Title | Delivers | Depends on |`. The Delivers column names, briefly quoted, the Done-when
   clause, test, arm or evidence item the child delivers.
2. **Clause coverage:** every clause of the verbatim Done-when, each with the child or children that deliver it.

Every child appears in the table, and every clause appears in the coverage list. `lint` checks the child list both
ways.

Never change the parent's Done-when section, acceptance item 1, edges, id or title. Keep every other byte of the
body: write the whole body to a file and run `br update --description-file`.

If a section the parent will lose holds an error (a wrong cite, or a stale acceptance item), do not edit it. Add a
short **Corrections** paragraph at the end of `## Decomposition` that names the error and the corrected text, carry
the corrected text in the child, and list it under Proposals in your log when it is a plan defect. `contain`
archives the old section anyway.

**Evidence owned outside the ancestry.** Sometimes the parent's "Evidence required to close" (or a Done-when
clause) names an artifact or check that a bead outside the parent's ancestry produces, for example another crate's
bench. Never drop the item. First find how BD-XXX relates to the parent in the plan graph, then:
- **BD-XXX depends on the parent, directly or transitively (a descendant).** Never wait for it: that deadlocks.
  - Use the recorded equivalent the parent's evidence allows, and record the hand-off in the close-out (BD-XXX's
    own arms re-verify it later).
  - Write a proposal that moves the item to BD-XXX, the §56.7 rule 3 pattern. BD-004.05 and BD-004.08 are the
    example.
- **BD-XXX is unrelated (neither ancestor nor descendant).** Mark the item "cited when BD-XXX closes" in the
  close-out, so the parent cannot close until it is. Write a proposal for the missing plan edge. The proposals cycle
  turns each such wait into a real edge, and the §56.1 check rejects any that would make a cycle. Never pass `--force`; if `br` calls the
update much shorter, something was lost. Append a notes line: `decomposed (round D1): N children`.

## The parent becomes a container

The owner's direction is that the granular beads replace the old coarse ones. Once a bead's decomposition is
reviewed, the lead runs `python3 -I docs/delivery/import_beads.py contain COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
BD-NNN`. The mode:
1. **Archives** the parent's full body and acceptance list at `planning/beads/archive/BD-NNN.md`, a tracked file.
2. **Refuses** unless every ID and every backticked name in the sections the parent loses appears in a child. This
   is the drop-nothing check, so put every item of the parent's body into a child.
3. **Rewrites the parent as a thin container.** The body keeps its title, a `**Container.**` note, `## Purpose and
   background`, `## Decomposition`, `## Evidence required to close`, the verbatim `## Done when (plan text,
   verbatim)` and `## Plan references`. The acceptance list keeps item 1, the Done-when, and adds "every child closed
   with its evidence" and "the close-out child's evidence cited".

The plan bead keeps its id, title, edges and Done-when, because the plan's graph check (§56.1) and its closing rule
depend on them. It is never worked directly. `import_beads.py nest` makes every decomposed bead an epic, and `br
ready` never offers an epic while a child is open. The child tasks are the work.

Only the lead runs `contain`, and it is the only step that passes `--force` to `br`, after archiving. Agents never
pass `--force`.

## Child body template

`lint` checks the starred headings:
```
# BD-NNN.NN <imperative title>
## Parent and clause delivered *    parent ref and title; the clauses, tests and items this child delivers, quoted
## Purpose and background
## Inputs *                         each input: the bead or child that produces it, and the file, type or record
## Design and steps *
## Files                            paths the child creates or edits, as the plan names them; otherwise [U]
## Tests *
### Unit
### Property and metamorphic
### End-to-end and logging *
## Failure modes and refusals       canonical FCHEM-<AREA>-<CODE> names; omit only if there are none
## Done when *                      child level and checkable, drawn from the parent clauses it delivers
## Evidence required to close *
## Plan references *
```
- **Acceptance criteria:** a checklist whose item 1 states every condition of the child's Done-when (shorter wording
  is fine, a dropped condition is not), then one item per test or evidence item, with at least two items.
- **Labels:** exactly one `kind:` (code, test, schema, cli, data, gate, journey, doc, record, research, infra, probe,
  receipt, row, owner-ruling, ask, exit), plus the parent's `phase:`, `wp:` and `group:` labels, plus the parent's
  `crate:` labels for the crates the child edits. The close-out child is `kind:receipt`.
- **Log fields:** where §56.0's JSON-lines fields include `bead`, a child's value is its own ref (`BD-036.07`).
- **Priority:** the parent's.
- **Wrapping:** lines at most 118 characters (the plan's width). Reflow whole paragraphs with code spans protected
  (never break inside backticks), and check that the word sequence is unchanged.
- **Benchmarks** are `kind:test`; a probe the plan names as a probe is `kind:probe`.
- **Quote rules verbatim.** Budget lines, LOC rules, hard limits, thresholds and refusal conditions go into the
  owning child as the parent's exact text, never a paraphrase.
- **Child acceptance lists.** The agent that creates a child may rewrite its acceptance list during its own round.
  Later rounds append a superseding item that names the stale one, as for plan beads.

## Edges

`verify` enforces these rules:
- **Creating a child.** Create it with `--parent <plan bead br id>`. Never add a `blocks` edge from a parent to its
  own child.
  - `br` blocks a child whose parent is blocked, so a parent that depends on its children makes its whole subtree
    unready forever. Tested on 2026-11-29: `br ready` offered nothing under such a parent.
  - Instead, the lead's `import_beads.py nest` makes every decomposed bead an epic. `br ready` never offers an epic
    while a child is open, and it does offer a feature or task with open children, which is why the type matters.
- **The parent's dependencies bind every child automatically.** A child never becomes ready before its parent's
  dependencies close, because it inherits them through containment. No edge is needed for that, and no child can be
  independent of them: an `Independent of:` line has no effect, and a child that truly needs no such dependency is a
  proposal to change the plan graph.
- **What a child may depend on:**
  - its siblings, in build order;
  - plan beads in its parent's ancestry, including the parent's direct dependencies;
  - children of those beads. Naming the child that produces your input documents the input exactly. It cannot make
    the work start sooner than the plan graph allows.
- **What a child may never depend on:**
  - its own parent;
  - a bead outside the parent's ancestry: that is a missing plan edge, so write it as a proposal;
  - forward work.

  Never add or remove an edge between two plan beads.
- `br` treats parent-child as containment, so depending on a plan bead means depending on its whole subtree.
- **Forward children** (`FW-NN.NN`) are feature-sized tasks drawn from §56.6 and §54.5–§54.9.
  - They are linked to their FW epic by `--parent` only.
  - They inherit its dependencies (BD-180 and the Opens-on beads).
  - They may depend on any plan bead, child or earlier forward work.

  Plan BD ids for that work are still minted at the exit record that opens it.

## Forward epics (FW-NN)

Each FW epic is one §56.6 row: M3-and-later work that the plan names but does not yet split into beads. Its body
has the row's Work, Work packages, Opens on and Closes on cells. Decompose it the same way, with these differences:
- **Sources.** Take the children from the row's Work cell. Expand each named item (a crate, a gate battery, a gate,
  a journey, a data pack, a record) from the sections that define it: §54.5–§54.9 for the phase, the §-sections and
  App. K rows of every ID the cell names, and the §55.1 rows of its work packages. Typically 3–12 children.
- **Resolution.** The plan specifies this work less finely than M0–M2. Carry everything it does say: IDs, gates,
  planted defects, thresholds, refusal codes, owners, opening and closing conditions. Mark what it leaves open as
  `[U]` with the fail-closed default. Never invent a design to fill a child.
- **Close-out.** The last child is `FW-NN.NN Close-out: run the Closes-on gates and assemble the exit evidence`. It
  runs the Closes-on cell's gates and records the exit row they feed.
- **Opening condition.** Every child inherits the epic's dependencies (BD-180 and the Opens-on beads) through
  containment, so none starts before the row opens. If the Opens-on cell names a condition with no bead (a gate
  passing, a kill not firing), state it in each child's Inputs as a precondition the implementer checks first.
- **Edges.** Children may depend on any plan bead, any child, and earlier forward work, plus siblings in build order.
  Name only dependencies the plan states or the inputs require.
- **Labels.** `kind:` as for plan children, the epic's `phase:` label, and one `wp:` label per work package in its
  Work packages cell.
- **The epic's Decomposition section.** It has the same table, plus **Clause coverage** over the Work cell's items
  and the Closes-on cell's gates.
- **BD ids.** Forward children never take a BD id. The exit record that opens the row mints plan BD ids (§56.0,
  §56.6), and that minting maps each FW child to its new bead.

## Commands

```bash
export RUST_LOG=error
br create "BD-036.01 <title>" -t task --parent <parent-br-id> --external-ref BD-036.01 -p <priority> \
  -l kind:code,phase:M0,wp:WP-NN,group:<group> --description-file <body.md> \
  --acceptance-criteria "$(cat <acceptance.md>)" --deps blocks:<br-id>,blocks:<br-id> --silent --lock-timeout 60000
python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
```

## Process, per bead, in table order

1. **Read.** Read the bead (`br show <id> --json`), its cited plan sections, and the bodies of its dependencies, for
   your Inputs. Also read the rows of `planning/beads/COVERAGE_CLOSURE.md` whose owner is this bead. Each names a
   plan item no bead carried yet, and what the owner must carry. Put each one into the child that delivers it, or
   into a new child, and cite the row's plan evidence.
2. **Plan the children.** Draft the child list and the coverage map. Check that every Done-when clause and every body
   item is covered.
3. **Create the children** in build order, with their sibling and input edges (never a parent-to-child edge).
4. **Update the parent:** add `## Decomposition` to its body.
5. **Check and log.** Run `verify` and `lint`, and fix what they report. Then run the read-only drop-nothing check,
   `python3 -I docs/delivery/import_beads.py contain COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md BD-NNN --check`,
   and fix the children until it passes. It lists every ID, backticked name, and number with a unit or comparator in
   the parent's lost sections, and in its acceptance items after item 1, that appears in no child. Quoting an item in
   the Decomposition table does not count, because that does not deliver it. Then append
   `BD-NNN: N children (BD-NNN.01–.NN); coverage complete; contain --check passes` to your log.

## Your round log

The log is `planning/beads/ROUND_D<n>_<your-id>.md`. It holds:
- your partition;
- one line per bead, appended as each bead is finished, so a successor can resume;
- **Proposals** and **Questions for the lead** (with the fail-closed default you used), as in `BEADS_BRIEF.md`;
- the outputs of `verify`, `lint` and `br dep cycles --json`.

End it with `PASS BEADS D<n> <your-id> DONE` and write nothing after that line.

## After decomposition

1. **The final gate.** `lint --decomposed` requires every plan bead to be decomposed or `Atomic`.
   `planning/tools/bead_coverage.py` checks that every plan subsection and every registered ID is referenced by some
   bead, or exempted with a reason.
2. **Polishing.** Polishing rounds run on the granular set, on rotated partitions, with the standard polish prompt.
   They stop after two consecutive rounds that change wording only.

## Polishing the granular set (round 3 onward)

Polishing follows `BEADS_BRIEF.md` "Rounds 2 onward" (the polish prompt, plan fidelity first). On the granular set:
- **Unit of work.** One family: a container and all its children. Polish only families another agent wrote.
- **Check each family against its archive.** Compare the children with `planning/beads/archive/BD-NNN.md` (the old
  full body), and with the plan sections it cites. Confirm that every clause, test, arm, threshold and log field is
  carried by a child, self-contained, with unit, property and e2e tests and the detailed logging they need.
- **Check edges.** Sibling order must match build order. A child should depend on the child that produces its
  input, and the close-out must reach every sibling (`lint` checks this).
- **Coverage.** `python3 -I planning/tools/bead_coverage.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --list`
  lists the plan items no issue names yet. Where `COVERAGE_CLOSURE.md` makes one of your families its owner, carry
  the item.
- **What you may change.**
  - A child's body and labels.
  - A child's acceptance list: append a superseding item; never rewrite one you did not create.
  - New edges among siblings, or to inputs in the ancestry.
  - New children: the next number, plus an edge from the close-out.
- **What you may never change.** A container's Done-when, acceptance item 1, id, title or plan edges. Never close or
  delete an issue, so a merge or a removal is a proposal.
- **Fixes the rulings left to polishing** (`D1_LEAD_RULINGS.md`):
  - the `bead` log field must be the child's own ref (BD-035's, BD-036's and BD-039's children);
  - close-outs are `kind:receipt` (BD-035.03, BD-036.17, BD-039.06);
  - FW-32.01's edge to the FW-05 epic should point at the FW-05 child carrying G-DUR-02 arm (b);
  - FW-14.01's edge should point at FW-12.08.
- **Log.** `planning/beads/ROUND_3_<id>.md`, laid out as in `BEADS_BRIEF.md`, with one line per family. End it with
  `PASS BEADS R3 <id> DONE`.
