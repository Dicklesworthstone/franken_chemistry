# R6 fix integration: brief for the four integrators

## Context

**Plan.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. At dispatch it is
byte-identical to `planning/reviews/snapshots/PLAN_R5.md` (15,206 lines; SHA-256 prefix `e77a9130a7443aee`). The
reviews' line numbers are therefore correct at the start. They drift as integrators edit, so always locate text by
**content**.

**Sources (all in `planning/reviews/`).** Review round R6, ordered by `../brenner/intake/MO-07-plan-review-R6.md`:

| Review | Verdict | Findings |
|---|---|---|
| `R6_agy_1.md` (Gemini): §56 walked under the default no-runner hosts; DSR; the bead checker | NOT STEADY | 7: 3 High, 3 Medium, 1 Low |
| `R6_cod_1.md` (Codex): every number and statistical design changed in R5 | NOT STEADY | 9: 3 High, 6 Medium |
| `R6_cc_6.md` (Claude): coherence end to end; R5's PARTIAL R3X entries re-traced (all now REFLECTED) and a fresh sample (10 REFLECTED, 5 PARTIAL, 0 MISSING) | STEADY | 8: 3 Medium, 5 Low |

In total there are **24 findings: 6 High, 12 Medium, 6 Low**. The `24d0ea2` commit message says 25; 24 is right.

`planning/tools/fix_manifest.py` located the old text, and abbreviated table rows were mapped by row ID. Findings
that share plan lines go to one integrator:
- R6-agy_1-03 and R6-cc_6-01 share the §56.1 paragraph;
- R6-cod_1-02, -03 and -04 share BD-306.

So does every pair that shares a concept (the reconciliation rules below).

**Why this round's rules differ.** R5 and R6 each found six High defects, and most sat in text that the previous
fix pass had *added*: a new host record that formed a cycle, a new planted control that could not fail its defect, a
new seal with two dates. The fix passes are converging in volume (R3→R4 changed 631 regions, R4→R5 194), but each
new mechanism brings new defects of its own. This pass therefore adds two rules: the **smallest sufficient fix**,
and a **decidability statement** for every test you add or change.

## Your job, per finding you own

1. **Verify before applying.** Confirm that the problem exists in the current plan text. Then judge the fix:
   - Numerical and statistical claims: recompute with python3 under `$TMPDIR/<your-name>/`. Check any counterexample
     the reviewer gives.
   - Code claims: check the pinned code read-only (`git -C /Users/jemanuel/projects/<repo> show <rev>:<path>`). Never
     run builds or mutating commands in sibling repos.
2. **Make the smallest sufficient fix.** Prefer, in this order:
   1. correcting or scoping the existing text;
   2. citing an existing gate, PD, GF or bead;
   3. adding a clause to an existing row;
   4. and only then, a new mechanism (a new arm, fixture, PD, field or bead).

   Where the plan promises more than it can test, narrow the promise rather than build new machinery. Never fix a
   defect by loosening an epistemic rule. Correct a wrong rule; never weaken a right one.
3. **Write a decidability statement for every test you add or change** (gate arm, PD, GF, honest or negative control,
   "Done when" check). Put it in your log, not in the plan:
   - (i) the defect input and its computed failing outcome;
   - (ii) the honest input and its computed passing outcome;
   - (iii) the decision rule that separates them, with any threshold.

   If you cannot compute (i) and (ii), the test is not decidable as written: fix that first. A test that cannot fail
   its defect is the defect class R5 and R6 kept finding.
4. **Sweep the whole plan for residue** of the concept you changed. Check the summaries in Part 0 and Part I, the
   §50–§54 tables, the §56 beads, the glossary and App. K. Fix residue in rows no other integrator owns. Record
   residue in another integrator's rows under "cross-integrator notes".
5. **Log** every finding: `Applied`, `Applied with correction`, `Rejected` or `Merged into <id>`.

**Independence.** No integrator takes findings from its own model family's review. Codex takes Gemini's and two of
Claude's; Claude takes Codex's; Gemini takes the rest of Claude's.

## Hard rules

- **Targeted exact-string edits only, for the plan.**
  - Claude: the Edit tool.
  - Codex: `apply_patch` hunks with exact context.
  - Gemini: the `replace` tool with exact `old_string`.
  - Never use `write_file`, scripts, `sed -i`, redirects or a whole-file rewrite on the plan.
  - Re-read the region before each edit. Others edit the same file concurrently. If an edit misses, re-read and
    retry. Never revert, reflow or tidy text you do not own.
  - In R5 one applied edit was silently overwritten by another pane's write. Keep each edit small and local.
- **Never delete any file.** That includes files you create. Write only to the plan, to your own log, and (J-DEL
  only) to `planning/tools/check_beads_dag.py` and `planning/tools/plan_beads_parse.py`.
- **New IDs.**
  - Use a finding's proposed ID after a grep confirms it is unused; otherwise use your block below.
  - Every new ID gets its owning register row and an Appendix K row. The owning registers are §50 gates, §51 kills,
    §53 OPEN plus the §53.2 owner packet for OPEN-OWN, §29.6 refusal codes, App. J ADRs and the §56 bead table.
  - New beads are discouraged. One that is truly needed sits above its first dependent, depends only on earlier rows,
    and names its tests and gates.
- **No summary-count edits.** List the counts you affect in your log; the consolidation pass recounts them.
- **Style.**
  - FACT / DESIGN / TARGET / OPEN / HYPOTHESIS labels, and prose wrapped at about 118 characters.
  - Provenance "(R6 review)"; when a fix completes an R3X entry, "(R3X review, <entry>)".
  - No other review-process chatter.
- **Bead edits** keep §56 in topological order. After any bead or edge edit, run
  `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?`.
  - A cycle, an unknown dependency or a work-package draws-on drift (§55.1) that you introduce is yours to fix.
  - Prefer edges that stay inside a work package or follow an existing draws-on relation.

## Partition

| Integrator | Pane | Findings | ID block (G, KILL, OPEN, INV, BET) | Other blocks |
|---|---|---|---|---|
| **J-DEL**: delivery under the default hosts, DSR, build wiring, the bead checker, milestone lists | cod_1 (Codex) | R6-agy_1-01 (H), -02 (H), -03 (H), -04, -05, -06, -07; R6-cc_6-01, -08 | 390–409 | PD-370–379; BD-640–649; ADR-129–131 |
| **J-STAT1**: selection, seals and route→product statistics | cc_2 (Claude) | R6-cod_1-01 (H), -02 (H), -03 (H), -04 | 410–429 | PD-380–389; ADR-132–134; NL-74–75 |
| **J-STAT2**: fixtures, durability and frequency-domain controls | cc_1 (Claude) | R6-cod_1-05, -06, -07, -08, -09 | 430–449 | PD-390–394; GF-62–66; ADR-135–137 |
| **J-EPI**: epistemic residue and label fixes | agy_1 (Gemini) | R6-cc_6-02, -03, -04, -05, -06, -07 | 450–459 | PD-395–399 |

## Reconciliation rules for findings that share a concept

1. **No-runner delivery beyond M1** (J-DEL: R6-agy_1-01, -03, -07; R6-cc_6-01).
   - Every bead live on the no-runner projections whose "Done when" needs the worker gets a no-runner form (BD-187
     and any others you find in M2–M3). Otherwise its worker-backed scoring must be routed through KILL-WK-03's
     `Unavailable` branch.
   - Break the BD-183 ↔ BD-606 cycle. BD-183 records host availability without itself running an arm that needs a
     qualified host; that arm belongs to BD-606 or a later bead.
   - Every bead that runs on a qualified host depends on the bead that qualifies it.
   - Make §56.1, §56.7, §54.16, BD-136 and the checker's projections agree. The checker models whatever §56.1
     claims.
   - BD-451's use of the OC-envelope `GateKind` gets its owner (BD-505) as an ancestor, or registers through an
     earlier owner. Pick one and keep the draws-on relation clean.
2. **DSR clean worktree** (J-DEL: R6-agy_1-02).
   - The qualification worktree must be able to run `cargo xtask ci`. Say how `.deps/` is materialized there
     deterministically from `franken-stack.lock`, and where the `xtask` alias is defined.
   - The candidate binding must refuse a dirty worktree.
   - Verify against `doodlestein_self_releaser@e58169f330`, read-only.
3. **Checker gaps** (J-DEL: R6-agy_1-05).
   - The checker must fail on a WP without beads, and on table rows it cannot parse, rather than drop them.
   - Every gap gets a negative control that bites: a mutated plan exits 1 with the intended diagnostic, and the real
     plan exits 0. Record the runs.
4. **Milestone acceptance lists** (J-DEL: R6-cc_6-08). Choose the smallest coherent rule:
   - either §54.0 rule 2 states that §50's phase column is the register of record and each milestone list names
     its exit-critical gates;
   - or the lists are complete.

   Then make the 44 gates consistent with the rule you chose. Do not paste 44 IDs unless the rule requires it.
5. **Selection and seals** (J-STAT1: R6-cod_1-01…04).
   - PD-120's control uses a fixed requirement whose verdict flips on the same island pick, with an honest resolving
     assay of known losses.
   - The shared-cluster branch chooses its retrospective family at month 9, in one place, and §54.15 agrees.
   - The endpoint swap reverses the declared statistic.
   - The risk and utility receipt controls sit on the existing test-only grant path, with the needed dependency.
   - BD-306's cutoff uses the allocated α.
   - Each item needs a decidability statement.
6. **The conforming prognosis** (J-STAT2: R6-cod_1-05; J-EPI: R6-cc_6-02). §9.7 is the one definition.
   - J-EPI makes G-DUR-80 (a), BD-504, §38.7, §39.10, INV-DUR-80 and App. K use §9.7's refusal semantics and
     codes.
   - J-STAT2 carries the exemption into the M5 rows (§37.5 G-WEDGE-05 row 2, §54.7) by citing §9.7 and its M2
     test.
   - Neither restates the other's text.
7. **Frequency-domain controls** (J-STAT2: R6-cod_1-09; J-EPI: R6-cc_6-04). CG0-10 is causality (Kramers–Kronig)
   and CG0-80 is passivity.
   - J-EPI fixes the G-RUNG-60 home-row label.
   - J-STAT2 gives PD-180 an explicit sealed frequency with negative loss.
8. **§54.15** (J-STAT1: R6-cod_1-02; J-EPI: R6-cc_6-07). J-EPI changes only the "Slot admissions" label (G-RUNG-40
   is a `UtilityComparison`). J-STAT1 owns the seal-date text in the same subsection.
9. **R6-cc_6-03 (J-EPI)** needs a definition of the "false-transfer rate" and a planted defect for G-GYM-44.
   - Use J-EPI's PD block, with a decidability statement.
   - Keep the OPEN-OWN-10 default unchanged unless the finding shows it contradicts the gate.

## Output

Write `planning/reviews/R6_FIX_<integrator>_LOG.md`, for example `R6_FIX_J-DEL_LOG.md`, containing:

1. A table: finding | severity | disposition | plan sections changed | new IDs minted | note.
2. Corrections made to proposed fixes, with the evidence (recomputations, code citations).
3. **Decidability statements** for every test you added or changed: (i) defect → failing outcome, (ii) honest →
   passing outcome, (iii) the decision rule.
4. Counts affected, for the consolidation pass.
5. Cross-integrator notes.

End the log with the line `PASS R6-FIX <integrator> DONE`. Final reply: at most 8 lines.

After all four integrators finish, the lead asks each to re-verify its own edits by content. Each then appends
"Final re-verification" and the line `PASS R6-FIX <integrator> REVERIFIED`.
