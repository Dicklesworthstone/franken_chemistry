# R5 fix integration: brief for the four integrators

## Context

**Plan.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. At dispatch it is
byte-identical to `planning/reviews/snapshots/PLAN_R4.md` (15,054 lines; SHA-256 prefix `147cb27f8dfdc77c`), so the
line numbers in the reviews are correct at the start. Line numbers drift as integrators edit, so always locate text by
**content**, never by line number.

**Sources (all in `planning/reviews/`).** Review round R5, the convergence-confirmation round, ordered by
`../brenner/intake/MO-07-plan-review-R5.md`. The verdicts and findings:

| Review | Verdict | Findings |
|---|---|---|
| `R5_agy_1.md` (Gemini): build, wiring and confinement against pinned code; the bead checker | NOT STEADY | 7: 2 High, 4 Medium, 1 Low |
| `R5_cod_1.md` (Codex): every number and statistical design changed in R4 | NOT STEADY | 10: 4 High, 6 Medium |
| `R5_cc_5.md` (Claude): first-implementer read, coherence, seeded random R3X sample | STEADY | 15: 2 Medium, 13 Low |

In total there are 32 findings: 6 High, 12 Medium, 14 Low. Most give the exact current text and a git-diff-style
replacement. A machine pass (`planning/tools/fix_manifest.py`) located the old text. Where text could not be matched
exactly (abbreviated table rows), it was mapped by row ID. Two pairs of findings touch the same plan row:
- R5-agy_1-01 and R5-cc_5-04 share the §54.3 M1 acceptance row;
- R5-agy_1-04 and R5-cc_5-08 share BD-603.

Each pair, and every finding that shares a concept with another (the reconciliation rules below), is assigned to one
integrator.

**Goal.** R4 ended with 156 findings integrated; R5 is meant to confirm convergence. A round with no Critical or High
findings ends the review, so this pass must leave nothing that a fresh R6 reviewer would rate High. R5 also showed
again that a fix in one place leaves the replaced rule standing elsewhere ("residue"). Sweep for it.

## Your job, per finding you own

1. **Verify before applying.** Confirm that the problem exists in the current plan text. Then judge the fix:
   - Numerical and statistical claims: recompute with python3 (scratch under `$TMPDIR/<your-name>/`). Check any
     counterexample a reviewer gives.
   - Code claims: check the pinned code read-only (`git -C /Users/jemanuel/projects/<repo> show <rev>:<path>`). Never
     run builds or mutating commands in sibling repos.
2. **Apply** the fix as proposed, or **correct** it when it is wrong or suboptimal, stating why in your log. Reject
   only with evidence. Do not loosen an epistemic rule to make something consistent: correct a wrong rule, never
   weaken a right one. A fix that adds a test must make the test decidable as specified and able to fail the defect it
   targets.
3. **Sweep the whole plan for residue** of the concept you changed (summaries in Part 0 and Part I, the §50–§54
   tables, the §56 beads, the glossary and App. K). Fix residue in rows no other integrator owns. If it sits in a
   finding another integrator owns, do not edit it; record it under "cross-integrator notes" in your log.
4. **Log** every finding: `Applied`, `Applied with correction`, `Rejected` or `Merged into <id>`.

**Independence.** No integrator integrates findings from its own model family's review in this round: Codex takes
Gemini's and Claude's findings, Claude takes Codex's, and Gemini takes Claude's.

## Hard rules

- **Targeted exact-string edits only, for the plan.**
  - Claude: the Edit tool.
  - Codex: `apply_patch` hunks with exact context.
  - Gemini: the `replace` tool with exact `old_string`.
  - Never use `write_file`, scripts, `sed -i`, redirects or a whole-file rewrite on the plan.
  - Before each edit, re-read the region. Other integrators edit the same file concurrently in other regions: if an
    edit misses, re-read and retry. Never revert, reflow or "tidy" text you do not own.
- **Never delete any file.** That includes files you create. Write only to the plan, to your own log, and (J-DEL
  only) to `planning/tools/check_beads_dag.py`.
- **New IDs.**
  - Use the IDs a finding proposes, after a grep confirms they are unused.
  - For any additional ID, use your block below, after a grep confirms the number is unused.
  - Every new ID gets its owning register row (§50 gates, §51 kills, §53 OPEN plus the §53.2 owner packet for
    OPEN-OWN, §29.6 refusal codes, App. J ADRs, the §56 bead table) **and** an Appendix K row placed with its family.
  - New beads are discouraged. If one is truly needed, it must sit above its first dependent, depend only on earlier
    rows, and carry a "Done when" that names its tests and gates.
- **No summary-count edits.** Do not edit totals such as "N gates", "K total", register counts, or line or crate
  counts. List every count your edits affect in your log; the consolidation pass recounts them all.
- **Style.**
  - FACT / DESIGN / TARGET / OPEN / HYPOTHESIS labels, and prose wrapped at about 118 characters.
  - Provenance tags: "(R5 review)" for R5 findings. When a fix completes an R3X entry, use "(R3X review, <entry>)"
    instead.
  - No other review-process chatter in the plan.
- **Bead edits** keep §56 in topological order. After your bead edits, run
  `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Results are
  provisional while others edit, but a cycle or an unknown dependency you introduced is yours to fix.

## Partition

| Integrator | Pane | Findings | ID block (G, KILL, OPEN, INV, BET) | Other blocks |
|---|---|---|---|---|
| **J-DEL**: delivery, wiring, confinement, the bead checker | cod_1 (Codex) | R5-agy_1-01 (H), -02 (H), -03, -04, -05, -06, -07; R5-cc_5-03, -04, -08, -09, -10 | 310–329 | PD-330–339; BD-620–629; ADR-120–122 |
| **J-STAT1**: claim authority, selection and decision statistics | cc_1 (Claude) | R5-cod_1-01 (H), -02 (H), -03 (H), -05, -06; R5-cc_5-01, -07 | 330–349 | PD-340–349; BD-630–634; ADR-123–125; NL-72–73 |
| **J-STAT2**: science fixtures, durability and phase staging | cc_2 (Claude) | R5-cod_1-04 (H), -07, -08, -09, -10; R5-cc_5-02, -15 | 350–369 | PD-350–359; BD-635–639; ADR-126–128; GF-62–66 |
| **J-EPI**: epistemic residue | agy_1 (Gemini) | R5-cc_5-05, -06, -11, -12, -13, -14 | 370–379 | PD-360–364 |

## Reconciliation rules for findings that share a concept

1. **Utility kills versus authority** (J-STAT1: R5-cod_1-01, R5-cc_5-01). Under the R4 rule (§51.0; KILL-RUNG-03 and
   BET-07 as the pattern), a utility kill stops investment or a use, and never revokes a grant or a validation.
   - Apply that rule to KILL-RUNG-01, KILL-WEDGE-12 and KILL-RUNG-40.
   - For G-RUNG-140, endpoint authority must come from a frozen endpoint-risk predicate admitted through GR-8,
     recorded separately from the comparative score. A comparative win is a `UtilityComparison`. It neither creates
     an `EndpointValidation` nor, when it misses, suppresses one that the risk record supports. Check R5-cod_1-01's
     two counterexamples numerically.
2. **Route→product analysis locks** (J-STAT1: R5-cod_1-02, -05). Both the state analysis and the selection policy
   are sealed before any shared-cluster outcome is opened, or the clusters are disjoint. Choose one design, state it
   once in §20A.6, and make BD-306/307/309, §54.15 and the synthetic arms agree. One sealed decision function scores
   both route arms.
3. **Qualified prognosis** (J-STAT1: R5-cod_1-06, R5-cc_5-07). The KILL-WEDGE-05 exemption holds only when the
   prognosis resolves to a sealed model bank in a registry independent of the prognosis payload, checked in the
   passport, claim-row and renderer paths, with a mutation test for omission. FCHEM-DUR-SERVICE-LIFE's trigger covers
   every field-time or service-life statement that is **not** such a qualified `ConditionalPrognosis` (§9.1,
   INV-DUR-01, G-DUR-80 (e)). Make all its sites agree (§38.7, §39.8, §39.10, §29.6, App. K).
4. **Passivity and causality controls** (J-STAT2: R5-cod_1-08, R5-cc_5-15). G-RUNG-04 lists CG0-80 beside CG0-10.
   PD-130 (noncausal) gets a stated loss-sign result and a representation status separate from its Prony
   admissibility; it does not pass CG0-80 by default. The structural-aging arms are staged by owner bead: BD-404's arm
   (a) in M2, and the rest in M3. G-RUNG-61 sits at the phase of its measured predicate.
5. **No-runner semantics** (J-DEL: R5-agy_1-01, R5-cc_5-03, -04). Under the defaults, no host runs the worker
   (OPEN-SUB-100, OPEN-SUB-170).
   - Every M1 bead whose "Done when" executes the worker (BD-088, BD-097, BD-110, BD-136, BD-079, BD-607 and any
     others you find) gets a no-runner form satisfiable without spawning it; gates that need it are `Unavailable`
     (§46.1).
   - Choose one recorder for the no-runner branch that satisfies §56.7 item 5's recorder-ancestry rule, and make
     BD-081, BD-082, BD-183, §54.3, §37.5 and §56.7 agree.
   - KILL-WK-03's own definition must name the no-runner branch, or the routing must change; choose one and make
     §43.4, §46.1, §51.1, §54.3, §54.10 and BD-082 agree.
   - G-WK-07 keeps its own measured status, independent of G-WK-01 (ADR-112).
6. **The bead checker** (J-DEL: R5-agy_1-02, R5-cc_5-10). `check_beads_dag.py` must:
   - exit non-zero on any failure;
   - test each shelved-input form at clause level, not by whole-cell substring;
   - cover the missing projection combinations (`Sall+D3`, `Sall+D3+WK1`), the no-runner projection, and BD-187 if
     §56.7 claims it;
   - carry a negative control for every §56.7 predicate (`released-not-edge`, `live->gated`,
     `recorder-not-ancestor`, and the rest).

   Show each control biting: a mutated manifest fails and the real plan passes. Record the runs in your log. BD-003's
   "Done when" names the R4 and R5 planted manifests, and §56.1 states exactly what the checker tests. Do not claim a
   check the tool does not run.
7. **DSR hosting** (J-DEL: R5-agy_1-04, R5-cc_5-08). Verify against `doodlestein_self_releaser` at the plan's pinned
   revision, read-only:
   - how `repos.yaml` `required_checks` receives the candidate;
   - the moving-tree guard;
   - where the receipt and worktree live.

   Plant AR04's "no GitHub Actions" arm (G-SUB-103) in a bead that can test it when it closes, and fix BD-027's
   reference to its dependent BD-603.
8. **Milestone rows** (J-DEL: R5-cc_5-09). In §54.4, cite KILL-RUNG-40 and G-CLM-72 by ID and phase only. Do not
   restate their effect: J-STAT1 is changing KILL-RUNG-40's wording.
9. **Residue rows owned by J-EPI** (§1.2, §53.3, §12.6, §39.4, §6.8 example 3, PROT-AGE-07, ADR-107, the
   INV-SUB-12 index row, §37.6, GOAL-16). Other integrators do not edit them. J-EPI keeps each edit local, and does
   not change a normative rule except where the finding shows the summary contradicts it.

## Output

Write `planning/reviews/R5_FIX_<integrator>_LOG.md`, for example `R5_FIX_J-DEL_LOG.md`, containing:

1. A table: finding | severity | disposition | plan sections changed | new IDs minted | note.
2. Corrections made to proposed fixes, with the evidence (recomputations, code citations).
3. Counts affected, for the consolidation pass.
4. Cross-integrator notes: residue you saw outside your scope, and any conflict with another integrator's finding.

End the log with the line `PASS R5-FIX <integrator> DONE`. Final reply: at most 8 lines, giving disposition counts,
new IDs and anything the consolidation pass must know.
