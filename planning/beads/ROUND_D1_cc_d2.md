# Round D1, agent cc_d2: decomposition (pilot)

Brief: `planning/beads/DECOMPOSE_BRIEF.md`, with the plan-fidelity rules of `planning/beads/BEADS_BRIEF.md`.
Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29 13:00 EST.

## Partition

`planning/beads/partitions/D1_cc_d2.txt` (4 plan beads), worked in table order (BD-002, BD-004, BD-020, BD-130;
the file lists BD-020, BD-130, BD-002, BD-004):

| BD | br id | Kind | Phase |
|---|---|---|---|
| BD-002 | fc-bd-002-ynu | owner-ruling | week1 |
| BD-004 | fc-bd-004-vhh | infra | week1 |
| BD-020 | fc-bd-020-dio | gate | M0 |
| BD-130 | fc-bd-130-zkt7 | journey | M1 |

## Beads, appended as each is finished

BD-002: Atomic (0 children); Decomposition section with the Atomic reason, work order and clause coverage (4 of 4 clauses); coverage complete; verify OK, lint 1 decomposed, 0 problems
BD-004: 8 children (BD-004.01–.08; fc-bd-004-vhh.1–.8); coverage complete (15 of 15 clauses; clauses 7 and 9 recorded as hand-offs to BD-020 and BD-005); proposals D2P-01–D2P-05 below; verify OK, lint 0 problems
BD-020: 18 children (BD-020.01–.18; fc-bd-020-dio.1–.18): 7 rule modules, the verb, the fixture harness, 8 gate arms (one per gate-table row), close-out with the gate record; coverage complete (20 of 20 clauses); proposals D2P-06, questions Q-05–Q-07 below; verify OK, lint 0 problems in this partition
BD-130: 14 children (BD-130.01–.14; fc-bd-130-zkt7.1–.14): the declared inputs, one child per §38.8 stage 5–11 (the recharge refusal as its own `recharge` stage), the GF-11/GF-54 solver arms, the replay, two records (G-WEDGE-01 row 1/2/5 evidence with the deferred solver arms; the KILL-WEDGE-11 status), and the close-out; coverage complete (13 of 13 clauses); proposal D2P-07, questions Q-08–Q-12 below; verify OK, lint 0 problems
BD-004, BD-020 (amended after the lead's container note): 5 child bodies amended with `br update --description-file` so that every ID and backticked name of the parent's lost sections appears in a child (BD-004.02, .03, .05; BD-020.01, .03). A read-only dry run of `contain`'s drop-nothing check, with the Decomposition section excluded from coverage, reports 0 missing for BD-004 (105 tokens), BD-020 (60) and BD-130 (102). `contain` itself was not run.

## Proposals

Each is a plan or bead-graph change I did not make. None changes a Done-when, an acceptance item 1 or an edge between
plan beads.

- **D2P-01 (BD-004, BD-020, BD-605; Medium). The `.deps/` clone hash has no lock field and no definition.**
  - The plan requires it in several places: §41.5's check text ("`.deps/` clones sit at the lock revs with matching
    hashes"), §41.6 rule 3 (a) ("each `.deps/` clone against `franken-stack.lock`"), BD-004's Done-when ("with matching
    hashes"), and BD-605 ("hashes … of each `.deps/` clone, checked against `franken-stack.lock`").
  - The §41.5 format example has no field for it, and no section defines what is hashed.
  - Proposed: add one line to the §41.5 format, for example `deps_clone_blake3 = "<hex>"` on the FD-01 and FD-16 rows,
    with a comment defining it as a BLAKE3 over the tracked files at the commit.
  - Default used: BD-004.02 records the hash with its exact command, and BD-004.05 writes it under a name recorded in
    the evidence.
- **D2P-02 (BD-004, BD-605; Low). `normal_build_inputs_blake3` has no canonical form.**
  - §41.5 and DR-X5-6 give its inputs (`src/`, `build.rs`, `[dependencies]`, `[features]`). They do not give file
    order, how TOML tables are serialized, or how a multi-crate row (FD-01, FD-09, FD-11, FD-12, FD-15) combines its
    crates.
  - Proposed: one sentence in §41.5 that fixes the serialization, or names the BD-605 tool as its definition.
  - Default used: one recorded deterministic command (BD-004.04), reused by BD-020 and BD-605.
- **D2P-03 (BD-004; Low). §41.3's V0+ gate cell disagrees with X-R1-8's scope.**
  - §41.3's V0+ row gives "X-R1-8 `cargo metadata`, week 1" as the admission gate for FD-05–10 and FD-18.
  - X-R1-8 (§54.1 row 7; BD-007) covers only fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern and fs-rand
    (FD-08/09/10/18). FD-05 (fs-vvreg) is compiled in BD-005's `tier-a-smoke` (G-SUB-01), FD-06 sits behind G-GYM-08,
    and FD-07 has no named consumer.
  - Proposed: split the §41.3 row, or name each row's gate.
  - Default used (BD-004.05): copy §41.3's cell and add the stricter gates the plan names elsewhere.
- **D2P-04 (BD-004; Medium; the §56.7 rule 3 pattern). One Done-when clause needs a descendant's check.**
  - BD-004's clause "and a `Cargo.lock` source on a rev-less row fails the check (R3 review)" refers to
    `check-stack-lock`, which only BD-020, a descendant, builds.
  - Proposed Done-when wording: "… stay rev-less until the bump PR that opens their first consumer (§41.6), so that a
    `Cargo.lock` source on a rev-less row fails `check-stack-lock` (BD-020's planted arm; R3 review)". BD-020's
    Done-when already holds the arm ("a planted source on a rev-less row … fail").
  - Default used: BD-004.05 shows the rev-less state with a recorded shape check, which the parent's Evidence section
    allows ("BD-020's, or a recorded equivalent"). BD-004.08 records the hand-off.
- **D2P-05 (BD-004, BD-005; Low). Source-admission refusals have no typed code.**
  - §41.7 says "a wrong blob is refused" and that a changed input "rejects the old receipt". §29.6 has no code for
    either; the only `FCHEM-SUB-*` codes are HOST-UNQUALIFIED, CAMPAIGN-*, PRINCIPAL-DENIED, STORE-*,
    CAPABILITY-STALE and RUNTIME-PROFILE.
  - If these are refusals in the §6.0 sense, they need a code. If they are gate outcomes, the bead text should say
    FAIL rather than "refused".
  - Default used (BD-004.07): gate outcomes `Unavailable` and FAIL, with no code invented.
- **D2P-06 (BD-020; Low). §41.5's "every source matches a row" cannot hold for transitive registry packages.**
  - §41.5's check text says every `Cargo.lock` source matches a revved row. Registry packages in the transitive
    closure (for example a dependency of fs-qty from crates.io) have no FD row, and the plan does not intend one per
    package.
  - Proposed: say in §41.5 that the rule binds git and path sources, and that registry packages are governed by the
    lock-change rule (§41.6) and the forbidden-package list.
  - Default used (BD-020.03): git and path sources must match a revved row; registry sources are checked by BD-020.07's
    lock-change classification.
- **D2P-07 (BD-088, BD-130; Medium). No bead registers the CGR-05 ledger-closure tolerance.**
  - BD-130's Done-when (and §56.4 BD-130, beads R1) requires the four §38.1 ledgers to close "within their CGR-05
    registered tolerance in `fchem-gate-tolerances.toml`". CGR-05 requires a tolerance to be registered before the arm
    runs. No bead's Done-when registers the ledger-closure row, and the plan states no value.
  - BD-088 checks ledger closure first, at crate level (GF-54, the 10 mm arm, PD-222).
  - Proposed: BD-088 registers the ledger-closure row in `fchem-gate-tolerances.toml` before its GF-54 arm runs, and
    BD-130 reads it.
  - Default used (BD-130.05): read the registered row; if it is absent, sustained absorption is not scored (fail-closed),
    and no code constant is substituted.

## Questions for the lead

Each carries the fail-closed default I used. None blocks work.

- **Q-01 (BD-004.01).** Who authorizes the git bundle of plan-cited FrankenSim revisions? Default: the owner, whose
  local clone holds them, in writing, with the name and date recorded. Until then the missing revisions are
  `Unavailable`.
- **Q-02 (BD-004.06).** Does the §41.7 source-admission record cover the five sibling clones, which are inputs to
  FrankenSim's workspace load but not FD pins? Default: yes, marked "workspace-load input, not a pin".
- **Q-03 (all children).** What does the §56.0 `bead` log field hold for a child? Default: the child ref
  (`"BD-020.03"`), so a log line names the task that wrote it. The close-out's lines carry its own ref.
- **Q-04 (BD-004.01, BD-004.06).** Where are the bundle and the source-admission record stored? Default: the bundle
  outside git and never committed, with its path and digest recorded; the record under `docs/delivery/`.
- **Q-05 (BD-020.06).** How does std-only xtask compute BLAKE3? Default: an in-house std-only implementation, checked
  against the published BLAKE3 test vectors.
- **Q-06 (BD-020.07).** How is the lock-diff base given, and how is a §41.6 bump PR recognized? Default: a
  `--base <rev>` argument that CI sets to bare `main`'s head, failing closed if absent. A bump PR is one that edits
  `franken-stack.lock` and reconciles every workspace lock in the same change (§41.6 rule 6).
- **Q-07 (BD-020.02).** Does `adapters/mcp/` join the active workspace set? Default: yes, when present (§41.5 "every
  active workspace").
- **Q-08 (BD-130.07).** Which code does the `recharge` stage return in the unadmitted forms? The plan gives
  `FCHEM-PROT-SUPERCOOL-UNMODELLED` only after G-WK-01. Default: the same code in every form, because the refusal is
  raised at the card boundary before the worker. The test accepts any refusal and never `Evaluated`.
- **Q-09 (BD-130.13).** Which unmeasured disposition does KILL-WEDGE-11's `UNMEASURED-KILLED` carry, and what is its
  status in the admitted form? Defaults:
  - `Unavailable` under no-runner (BD-183's record);
  - `OperationallyBlocked` when G-WK-00 failed or G-WK-01 measured a miss;
  - in the admitted form, `Pending` with owner BD-135, because the F-E2 benchmarks it is scored on are BD-135's, a
    dependent.
- **Q-10 (BD-130.05).** Which §38.1 ledger does TASK-J-A-01-02's `contact_heat_integral` read? Default: ledger (1),
  the total heat in at the contact surface.
- **Q-11 (BD-130.12).** If the branch manifest under `docs/delivery/` and BD-130's deferred solver-arm list disagree,
  who fixes it? Default: BD-130.12 reports the mismatch to the manifest's writer (BD-016, BD-082 or BD-183/BD-606) and
  stays open. BD-130 never edits the manifest.
- **Q-12 (BD-130.08).** NULL-2 is listed in §38.8 stage 9 but not in BD-130's Done-when. Default: out of scope here;
  BD-154 joins it at M2.

## Notes for the lead

What in `DECOMPOSE_BRIEF.md` was unclear, or should change, from this pilot:

1. **The close-out's kind is not stated.** I used `kind:receipt` for every close-out. Suggest the brief says so.
2. **For a gate bead, the record and the close-out coincide.** "One per arm, plus the harness and the record" plus a
   close-out gives two children doing the same thing. I merged them: BD-020.18 is the close-out and the
   G-SUB-03/G-SUB-10 gate record. Suggest the brief allows this.
3. **A journey with forms needs a home for the form logic, and its records.** "One per stage, plus the receipt" did
   not cover BD-130's form selection (admitted, pre-G-WK-01, KILL-WK-03 with branch, no-runner) or its gate-row and
   kill-status records. I put the form logic in the first worker stage (BD-130.02) and added two record children.
   Suggest: "one per stage, plus one record per gate row or kill the journey reports, plus the receipt".
4. **The `bead` log field (Q-03).** §56.0 fixes the field names, not the value for a child. Suggest the brief fixes it
   as the child ref.
5. **Atomic beads' coverage list.** The brief asks for `Atomic: <reason>` but not for clause coverage. For BD-002 I
   still listed every clause, mapped to the bead itself. Suggest requiring that, so `lint` checks atomic beads the same
   way.
6. **`Independent of:` must be on one line, outside a wrapped code span.** `verify` matches
   `Independent of:[^
]*<id>`, so a wrapped line silently loses the later ids. I first wrote BD-130.01's three
   exemptions as one wrapped, backticked line; they are now one line each. Suggest the brief says "one line per
   dependency".
7. **Wrapping breaks code spans, and the contain check then misses names.** `tokens()` reads backticked names with
   ``[^`\n]``, so a name wrapped across two lines does not count. `textwrap` breaks inside code spans by default. I
   reflowed with code spans protected. Suggest the brief warns about this, or `tokens()` joins wrapped spans.
8. **Agents need a read-only form of the drop-nothing check.** The check is in `contain`, which only the lead runs, and
   its token pattern changed during this round (numeric bounds and units were added). I wrote a read-only dry run in my
   scratch directory. Suggest adding `import_beads.py contain --check` (no writes) and naming it in step 5 of the
   process.
9. **The kept Decomposition section counts as coverage.** `contain` adds the kept sections' tokens to `covered`, so a
   name quoted only in the Decomposition table passes although no child carries it. My dry run excludes the
   Decomposition. Suggest `contain` does the same.
10. **Acceptance item 1 versus the child's Done-when.** The brief says item 1 "is the child's Done-when", but `lint`
    does not check that they match. My item 1s carry the same conditions in shorter form. Suggest stating whether
    verbatim is required.
11. **Crate labels.** The brief lists `kind:` and the parent's `phase:`, `wp:` and `group:` labels. It does not mention
    `crate:`. BD-020's children carry the parent's `crate:xtask`. Suggest "plus the parent's `crate:` labels for the
    crates the child edits".
12. **Crate-level planted defects in journey beads.** BD-130's planted defects (PD-154, PD-222, the swapped extraction
    point, the diagnostic rows) are rerun in BD-088 and BD-082, not in the journey. I cited them in the close-out
    rather than giving each an arm. Suggest the brief says a journey cites its crate-level arms and does not duplicate
    them.
13. **Partition order.** `D1_cc_d2.txt` listed BD-020, BD-130, BD-002, BD-004, while the brief says "in table order".
    I worked in plan table order. Suggest the partition files are written in table order.

## Checks (at the end of the round)

```
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
issues by kind: child 66, fw 46, plan 258, wp 41
plan: 258 beads, 689 edges; br: 411 issues, 689 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md

$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 7 of 258 plan beads decomposed; 66 children; 0 with problems

$ br dep cycles --json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

This partition: BD-002 Atomic; BD-004 8, BD-020 18 and BD-130 14 children, all open. No issue was closed or deleted,
no file was deleted, the plan was not edited, and `--force` was never passed.

PASS BEADS D1 cc_d2 DONE
