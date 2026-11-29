# Marching order: round R7, a fresh-eyes review combined with the R6X entry-by-entry audit

Session `RS-20261127-how-should-frankenchemistry-be`. Coordination: ntm-inbox. Every repository is read-only to you,
including FrankenSim and the sibling franken_* projects. Never delete any file, including temp files you create (put
them under `$TMPDIR/<your-id>/`). Write only your own output file. Usage limits are tight: work directly and run
at most two subagents at once.

**Plan under review:** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. It is
byte-identical to `planning/reviews/snapshots/PLAN_R6X.md` (16,904 lines, v0.8, commit `daa9f03`), so cite line numbers from either. Read it
in parts; `grep -n '^#'` gives the structure. The ID index is Appendix K and the glossary is Appendix A.

**What changed since R6.** Everything is in `planning/reviews/`:

- `snapshots/PLAN_R6.md` (15,288 lines, v0.7) is the input. The owner then supplied a second external deep review,
  `R6X_deep_review_external.md`, with its summary `R6X_summary_external.md`. It was written against PLAN_R5, so its
  line numbers refer to `snapshots/PLAN_R5.md`. It has 71 revision items (R01–R07, S01–S20, ED-01–ED-24, E01–E20),
  8 extensions (X01–X08) and an integration order (ORDER).
- The owner's instruction was to reflect **all** of it, in place. Six integrators did so under
  `R6X_INTEGRATION_BRIEF.md`; their logs are `R6X_K-*_LOG.md`. A consolidator followed
  (`R6X_CONSOLIDATION_LOG.md`).
- `diff -u snapshots/PLAN_R6.md snapshots/PLAN_R6X.md` shows every changed line. The plan cites each item as
  `(R6X review, <ID>)`. `planning/tools/r6x_coverage.py` proves only that every item left some trace.

**This round has three jobs:**

1. **Audit your R6X partition item by item** (below). Was each item fully and optimally reflected?
2. **Review the plan fresh** through your lens (below). Do this especially where R6X added mechanisms: in R5 and R6,
   most High findings sat in text the previous fix pass had added.
3. **Make the steady-state call.** A round with no Critical or High findings, in either job, ends the review.

Report honestly in either direction. A clean result is as useful as a defect, and a checked "fully reflected" is a
valid audit verdict. Do not manufacture findings.

**R7 is the last plan round before the beads.** The owner has asked for the final plan to become `br` beads, polished
over several rounds. After R7's fix pass and a final freeze, `docs/delivery/import_beads.py` imports the §56 tables
(`planning/beads/BEADS_BRIEF.md`), so give the most weight to whatever would make a bead wrong or unimplementable.
Later defects reach the plan through the bead-polishing proposals.

## Job 1: the item-by-item audit

No auditor checks a partition integrated by its own model family. For every item you own, determine:

1. **Normative implementation.** The proposed revision, or the integrator's documented correction of it, is stated
   as a binding rule, type, gate or design in the right section. A mention, a cross-reference or a bare citation
   does not count.
2. **Acceptance test.** The item's decisive test exists as an executable gate arm, planted defect (PD), honest
   control, golden fixture (GF) or bead "Done when", with the right phase. Name the ID.
   - Recompute the integrator's decidability statement: (i) the defect's failing outcome; (ii) the honest arm's
     passing outcome; (iii) the decision rule as the plan states it.
   - A test that cannot fail its defect is High.
3. **No residue.** Grep the whole plan for the old concept, wording, number, inequality, type or rule the item
   replaces. Include:
   - the Part 0 and Part I summaries, especially §0.4;
   - the §50–§54 tables;
   - the §56 "Done when" texts;
   - App. E, the glossary and App. K descriptions.

   Every surviving contradiction is a finding. Past rounds most often failed here.
4. **Correction check.** If the log says `Applied with correction`, re-verify the correction independently: python3
   for numbers, and read-only code at the pinned revision for code claims. Did the correction lose part of the
   review's intent?
5. **Optimality and ambition.** Common shortfalls:
   - an extension reduced to a vague roadmap row;
   - a type-level protection written only as prose;
   - a weaker version than the review proposed, with no stated reason;
   - an over-broad version that loosens epistemics;
   - a rule placed where implementers would not find it.

   Also check that the architecture the review asks to preserve ("Important architecture to preserve", items 1–10)
   is intact.
6. **One owner per concept.** The brief's reconciliation rules 1–17 give each shared concept one owning definition.
   Two definitions of one concept is a finding. So is a citation that points at nothing.

## Job 2: the fresh review (the planning-workflow prompt, verbatim)

> Carefully review this entire plan for me and come up with your best revisions in terms of better architecture,
> new features, changed features, etc. to make it better, more robust/reliable, more performant, more
> compelling/useful, etc. For each proposed change, give me your detailed analysis and rationale/justification for
> why it would make the project better along with the git-diff style change versus the original plan.

You are a fresh reviewer. Do not defer to the plan, the reviewers, the integrators or the consolidator. Do not
re-raise a point a log rejected unless you have new evidence against the rejection.

## Assignments

| Reviewer | Audit partition (integrator's family) | Fresh-review lens |
|---|---|---|
| cc_7 | K-STAT (Gemini): ED-02–ED-06, ED-10–ED-12, ED-17–ED-20, ED-22, X02, X05. K-DATA (`R6X_K-DATA_LOG.md` names its family): ED-01, ED-07–ED-09, ED-13–ED-16, ED-23, ED-24, X06, X08 | The whole plan as its first implementer would read it: Part 0 and Part I, then Part IX, then the parts each early bead cites. Is R6X's new vocabulary coherent end to end? It includes the proposition-typed evidence (§48.12), integrity versus coverage, the feasibility states, `CriterionNotMet`, the experiment action set, `IdentifiedResult`, `ScoringTarget` and the calibration assessment. Also re-trace R6's five PARTIAL R3X entries (S01, S11, EP-18, AR10, A09) and give each a new verdict |
| cc_8 | K-ENG (Codex): R07, E01–E20 | Parts VI and IX, §41–§47, §54 and `planning/tools/`, against the real FrankenSim, asupersync, frankenscipy and DSR code at the pinned revisions. Walk §56 in order from commit 1 under the default hosts (no qualified runner; OPEN-SUB-100, OPEN-SUB-170). Would an agent hit a build, wiring or confinement failure, or a "Done when" it cannot satisfy? Write your own mutations of the plan and confirm that `check_beads_dag.py` bites on each predicate |
| agy_1 | K-SCI1 (Claude): S01, S02, S06–S09, S13, S15, S16, X01. K-SCI2 (Claude): S03–S05, S10–S12, S14, S17–S20, X03, X04 | The science. Check every equation, conversion, conservation law, ensemble, rate convention and constitutive gate that R6X added or changed (Parts II–IV, §48, App. E). Is each one correct? Can each test fail a wrong implementation and pass a right one? Use your own code |
| cc_9 | None | Every number and statistical design R6X added. Recompute each with your own code, from the six logs' decidability statements: binomial operating characteristics, IPCW targets, filtration monitors, VOI examples, scoring rules, split-plot strata and power claims, crossing laws, identified sets. Then check that every §54 row and §56 "Done when" changed in R6X cites gates that exist in §50, with the same phase. For numbers in Claude-integrated partitions (K-SCI1, K-SCI2, K-GOV), the independent check is agy_1's and agy_2's audit; yours is a second check |
| agy_2 | K-GOV (Claude): R01–R06, ED-21, X07, ORDER | Governance coherence. Do the R6X status vocabulary (§54.0 rule 7), the proposition-typed evidence (§48.12), the feasibility states (§38.5), threshold requalification (CGR-05) and the safeguard-scope rule (§0.7) compose without contradiction? Apply each to three gates of your choice, from different parts of the plan |

agy_2 runs on the Gemini pane after agy_1 finishes, in a fresh context. Codex is at its usage limit until 2026-12-05,
so no Codex reviewer runs in R7. Gemini is therefore the only family that can audit the Claude-integrated partitions.

## Severity

- **High:** an implementer following the plan would build the wrong thing, hit a contradiction it cannot resolve
  from the text, or produce a claim the epistemic contract forbids. In the audit, High also covers:
  - an item not normatively implemented;
  - a surviving contradiction an implementer would follow;
  - a wrong correction;
  - a definite error with no test that can fail it.
- **Medium:** a real defect with a local fix that the plan's own rules already determine; a partial or suboptimal
  reflection; residue in summaries.
- **Low:** wording, residue in an index row, a citation.

Do not inflate a severity to be useful, or deflate one to converge.

## Output

Write `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R7_<reviewer>.md` with:

1. A verdict that includes a steady-state call: STEADY (marginal changes only) or NOT STEADY (with the structural
   reason).
2. **The audit verdict table**, one row per item you own: item | verdict (FULLY REFLECTED / GAP / RESIDUE / WRONG /
   SUBOPTIMAL) | where it landed (§ and IDs) | acceptance test ID(s) | finding ids.
3. **A findings table:** id `R7-<reviewer>-NN` | severity | job (audit or review) | item or section | problem | fix.
4. Each finding with its rationale, and the exact current text (verbatim, long enough to be unique) with its exact
   replacement in the plan's style. Where a new ID is needed, use your block: cc_7 → 610–619 (PD-480–484), cc_8 →
   620–629 (PD-485–489), agy_1 → 630–639 (PD-490–494), cc_9 → 640–649 (PD-495–499), agy_2 → 650–659
   (PD-500–504). Grep first.
5. A residue-sweep appendix: each grep, its hit count, and its disposition.
6. A "Checked and sound" section. cc_7 also writes the R3X re-trace table here.

Do not edit the plan. Cite file:line or a command for factual claims. Mark anything unverifiable **[U]**. End the
file with a final line of the form `PASS R7 DONE planning/reviews/R7_<reviewer>.md`.
