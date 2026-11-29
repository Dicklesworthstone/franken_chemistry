# Beads brief: elaboration and polishing rounds

This brief binds every agent that writes FrankenChemistry `br` beads. Read `AGENTS.md` first, then this brief in full,
then plan §56.0 and §56.7 (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`).

## Where the beads came from

The owner asked for the final plan to become a comprehensive, granular set of `br` beads, polished over several
rounds. `docs/delivery/import_beads.py` created one issue per row of the plan's §56.2–§56.5 tables:
- **Ids.** The title starts with the BD id, `external_ref` is the BD id, and the br id reads `fc-bd-NNN-xyz`
  (`docs/delivery/bead_map.tsv`).
- **Edges.** The table's dependencies are the same `blocks` edges (`docs/delivery/beads_graph.json`).
- **Labels.** `phase:` (week1, M0, M1, M2), `wp:` and `group:`.
- **Bodies.** Skeletons: the plan location, the dependencies, the Done-when text verbatim, and the cited sections and
  IDs.

Your job is to turn each skeleton into a bead an implementer can work from without opening the plan. That is the
beads-workflow standard: "so detailed that we never need to consult back to the original markdown plan document".
It is also plan §56.7 rule 2: expand each body from its cited sections (scope, files, tests, the e2e stage, log
fields, planted defect), "so a bead is never worked from its one-line title".

## The plan stays the source of truth

Until BD-600 closes, the plan's tables are the specification (§56.7 rule 6). A bead elaborates the plan; it never
contradicts or extends it.
- **Traceable.** Every normative statement in a bead must be traceable to plan text. Cite the § and the IDs (gates,
  kills, OPEN items, invariants, planted defects, ADRs, refusal codes). Restate what an implementer needs; do not
  just point.
- **No invention.** Invent no numbers, names, file paths, APIs or thresholds. If the plan leaves something open, say
  so and give its OPEN item and the default in force. Mark anything you cannot verify **[U]**.
- **No loosening.** Never loosen an epistemic rule. In particular: `Verified` only for model-free enclosures; every
  model output is `Estimated`; `Validated(regime)` only through the admission verifier; every refusal is a typed
  `FCHEM-<AREA>-<CODE>`; computed values never enter the measured corpus.
- **No drops.** Drop nothing: no Done-when clause, test, gate arm, planted defect, honest control, log field, budget,
  OPEN default, branch or shelved form. "DO NOT OVERSIMPLIFY THINGS! DO NOT LOSE ANY FEATURES OR FUNCTIONALITY!"
- **Done-when text.** It stays verbatim in the body under its heading, so the verifier can match it.
- **Plan defects.** If you find one (a contradiction, an impossible "Done when", a missing dependency, a criterion
  that needs a later phase's gate), do not work around it in the bead. Record it as a proposal (below).

## What you may change, and only with `br`

Allowed (use only these commands to modify beads):
- `br update <id> --description-file <file>`: the body, in the template below. If `br` refuses a body as much
  shorter than the current one, you have probably dropped content: restore it. Never pass `--force`.
- `br update <id> --add-acceptance <text>`: one more checklist item per call. The import's first item is the
  Done-when text verbatim; it stays first and unchanged. Do not replace the whole list with `--acceptance-criteria`:
  `br` refuses a much shorter replacement without `--force`, and `--force` is not allowed.
- `br update <id> --add-label <label>`: `kind:<…>` (below) and `crate:<name>` where the bead owns or changes a crate.
- `br update <id> --priority <0-4>`: only with a reason in the notes.
- `br update <id> --append-notes <text>`: one line per round, `R<n> <agent>: <what changed>`.

Not allowed:
- `br create`, `br close`, `br delete`, `br reopen`, or any status change;
- `br dep add` or `br dep remove`;
- changing a title's BD prefix or the `external_ref`;
- editing the plan.

A split, a new edge, a removed edge or a plan defect is a **proposal**. Write it in your round log with its reason and
the exact plan text it would change. The lead applies accepted proposals to the plan and to `br` together, under the
§56.0 id rule, then reruns the graph checks (§56.7 rule 2).

Read freely: `br show <id> --json`, `br list --json`, `br dep tree <id>`, `bv --robot-insights`,
`bv --robot-plan`, `bv --robot-suggest`. Never run bare `bv`; it opens a TUI.

## Mechanics

- **Environment.** `export RUST_LOG=error`, and pass `--lock-timeout 60000` to every `br` write. Other agents write
  other beads at the same time.
- **Never pipe a `br` write into `head`, `less` or any reader that can exit early.** The SIGPIPE kills `br` before it
  commits.
- **Body files.** Write each body to a file under `$TMPDIR/<your-id>/` and pass that file to `br`. Overwriting your
  own scratch file is fine. Never delete any file.
- **Reading the plan.** Read it in parts (`grep -n` for a section or ID, then `sed -n`). Read every section a bead
  cites before you write the bead, and the beads of its dependencies.

## The body template

Use these headings, in this order. Leave a heading out only where it cannot apply (an owner-ruling bead has no unit
tests), and then say why in one line under it. Length follows content:
- an M0 code or gate bead is typically 80–200 lines;
- an ask, owner-ruling or row bead is shorter.

```markdown
# BD-NNN <title>

## Purpose and background
Why this bead exists, what it unblocks, which journey stage or flagship (J-A foam, J-B coating) it serves, and the
plan reasoning behind it.

## Scope
### In scope
### Out of scope

## Inputs from dependencies
For each blocking bead: what it provides that this bead needs.

## Design
Crates, files and paths, types, interfaces, configuration, data; each decision with its § and ADR.

## Epistemic and safety rules that apply
Colours, grants and refusal codes; RULE 1.1 envelope; confinement; no-laundering rules.

## OPEN items and defaults in force

## Tests
### Unit
### Property and metamorphic
### End-to-end journey check
The `e2e:` stage, the `data/journeys/<id>/` inputs, the JSON-lines log fields of §56.0, `crates_exercised`.
### Gate arms, planted defects and honest controls
Both directions live: the planted defect fails, the honest control passes.

## Failure modes and refusals

## Budget and envelope

## Evidence required to close
Gate records, test names, receipt hashes (§56.0 rule 1; CGR-08).

## Done when (plan text, verbatim)
<the plan's Done-when cell, unchanged>

## Plan references
```

**Acceptance criteria.** A checklist (`- [ ] …`), one verifiable item per line. The first item is the imported
Done-when text; append the others with `--add-acceptance`. Together the items must cover every clause of the Done-when
text and every test and gate the body names.

**Kind label.** Exactly one of:
- `kind:row` (a crate row with `CONTRACT.md`, §56.0 rule 2);
- `kind:code`;
- `kind:gate`;
- `kind:journey`;
- `kind:data` (corpus, cards, measurements);
- `kind:owner-ruling` (§56.0 rule 6);
- `kind:ask` (upstream asks);
- `kind:exit` (phase exit records);
- `kind:probe`;
- `kind:receipt`;
- `kind:infra` (repository, CI, DSR, hosts);
- `kind:research` (an ADR-063 module).

The rules of §56.0 for that kind go into the bead's tests and evidence sections.

## Rounds

- **Round 1, elaboration.** Every skeleton in your partition becomes a full body. `planning/beads/EXAMPLE_BODIES.md`
  holds two reference bodies, BD-036 (code) and BD-117 (gate); copy their format, sourcing and test specificity.
  Depth scales with the bead: those two are among the richer M0 and M1 beads, and an owner-ruling, ask or exit bead
  can be much shorter. Short is never a reason to drop a clause, a test or a refusal. The agent whose partition holds
  BD-036 or BD-117 starts from that reference body. It was written before the R7 consolidation, so re-check every
  clause against the frozen plan, then apply it with `br update`. Work in table order and append
  each bead's line to your round log as soon as its `br update` succeeds. A usage limit can stop you mid-partition,
  and a successor resumes from your log and from `lint`, which lists the beads that are still skeletons.
- **Rounds 2 onward, polishing.** Apply the beads-workflow polish prompt to a partition you did not write:

  > Reread AGENTS dot md so it's still fresh in your mind. Check over each bead super carefully-- are you sure it
  > makes sense? Is it optimal? Could we change anything to make the system work better for users? If so, revise the
  > beads. It's a lot easier and faster to operate in "plan space" before we start implementing these things! DO NOT
  > OVERSIMPLIFY THINGS! DO NOT LOSE ANY FEATURES OR FUNCTIONALITY! Also, make sure that as part of these beads, we
  > include comprehensive unit tests and e2e test scripts with great, detailed logging so we can be sure that
  > everything is working perfectly after implementation.

  In this repository, "revise the beads" means: within the rules above, with plan fidelity first. A change the plan
  does not support is a proposal.
- **Cross-model and fresh-context rounds.** Some rounds are run by another model family or by a fresh session.
- **Steady state.** A round that changes only wording is a steady-state round. Two in a row end the polishing.

## Checks every round

Run before you finish, and record the output in your log:
```bash
python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md   # ids, titles, edges
python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md     # bodies (template)
br dep cycles --json                                                                         # must be empty
```

## Your round log

Write `planning/beads/ROUND_<n>_<your-id>.md` with:
- the partition;
- one line per bead (`BD-NNN: what changed`, or `unchanged: <why>`);
- **Proposals** (split, edge or plan defect; each with its reason and the exact plan text);
- **Questions for the lead**, each with the fail-closed default you used;
- the check outputs.

End it with the line `PASS BEADS R<n> <your-id> DONE`.
