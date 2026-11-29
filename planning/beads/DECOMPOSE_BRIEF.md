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
| Plan bead | `BD-NNN` (§56) | feature | its WP epic | the import; id, title, edges and Done-when never change |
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
| Gate | one per arm, plus the harness and the record |
| Journey | one per stage, plus the receipt |
| Data | 3–8 |
| Owner-ruling, ask, receipt or exit | 1–4, or `Atomic` |

Rules for every decomposition:
- **The last child is the close-out:** `BD-NNN.NN Close-out: run the Done-when and assemble the evidence`.
  - It depends on every other child.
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
  `## Decomposition` section says `Atomic: <reason>`, and the bead itself is the task.

## The parent's `## Decomposition` section

Add this section to the plan bead's body, directly above `## Done when (plan text, verbatim)`. It has two parts:
1. A table: `| Child | Title | Delivers | Depends on |`. The Delivers column names, briefly quoted, the Done-when
   clause, test, arm or evidence item the child delivers.
2. **Clause coverage:** every clause of the verbatim Done-when, each with the child or children that deliver it.

Every child appears in the table, and every clause appears in the coverage list. `lint` checks the child list both
ways.

Never change the parent's Done-when section, acceptance item 1, edges, id or title. Keep every other byte of the
body: write the whole body to a file and run `br update --description-file`. Never pass `--force`; if `br` calls the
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
depend on them. It is never worked directly: it depends on every child, so `br ready` and `bv --robot-next` never
offer it while a child is open. The child tasks are the work.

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
- **Acceptance criteria:** a checklist whose item 1 is the child's Done-when, then one item per test or evidence
  item, with at least two items.
- **Labels:** exactly one `kind:` (code, test, schema, cli, data, gate, journey, doc, record, research, infra, probe,
  receipt, row, owner-ruling, ask, exit), plus the parent's `phase:`, `wp:` and `group:` labels.
- **Priority:** the parent's.

## Edges

`verify` enforces these rules:
- **Creating a child.** Create it with `--parent <plan bead br id>`, then run `br dep add <parent> <child>`, so the
  parent depends on every child.
- **What a child may depend on:**
  - its siblings, in build order;
  - plan beads in its parent's ancestry, including the parent's direct dependencies;
  - children of those beads. Prefer the child that produces your input, because finer edges allow more parallel work.
- **No child may become ready before its parent's dependencies close.** Each of the parent's direct dependencies
  must be reachable from every child (through a sibling is fine). The exception is a child whose body says
  `Independent of: BD-XXX (reason)`.
- **What a child may never depend on:**
  - its own parent;
  - a bead outside the parent's ancestry: that is a missing plan edge, so write it as a proposal;
  - forward work.

  Never add or remove an edge between two plan beads.
- `br` treats parent-child as containment, so depending on a plan bead means depending on its whole subtree.
- **Forward children** (`FW-NN.NN`) are feature-sized tasks drawn from §56.6 and §54.5–§54.9. Their FW epic depends on
  them, and they may depend on any plan bead, child or earlier forward work. Plan BD ids for that work are still
  minted at the exit record that opens it.

## Commands

```bash
export RUST_LOG=error
br create "BD-036.01 <title>" -t task --parent <parent-br-id> --external-ref BD-036.01 -p <priority> \
  -l kind:code,phase:M0,wp:WP-NN,group:<group> --description-file <body.md> \
  --acceptance-criteria "$(cat <acceptance.md>)" --deps blocks:<br-id>,blocks:<br-id> --silent --lock-timeout 60000
br dep add <parent-br-id> <child-br-id> --lock-timeout 60000
python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
```

## Process, per bead, in table order

1. **Read.** Read the bead (`br show <id> --json`), its cited plan sections, and the bodies of its dependencies, for
   your Inputs.
2. **Plan the children.** Draft the child list and the coverage map. Check that every Done-when clause and every body
   item is covered.
3. **Create the children** in build order, with their edges and the parent-to-child edges.
4. **Update the parent:** add `## Decomposition` to its body.
5. **Check and log.** Run `verify` and `lint`, and fix what they report. Make sure every ID, test name, refusal
   code, path and log field of the parent's body appears in some child, or the lead's `contain` check sends the bead
   back. Then append `BD-NNN: N children (BD-NNN.01–.NN); coverage complete` to your log.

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
