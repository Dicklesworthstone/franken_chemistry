# Integration brief: external deep review (R3X) into the master plan

## Context

**Plan.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (~10,500 lines,
1.2 MB). Read it in parts; `grep -n '^#' <plan>` gives the structure. The plan describes FrankenChemistry, a
bottom-up, pure-Rust virtual chemistry and materials-design system and "gym", built on asupersync, the franken suite
and FrankenSim.

- Its flagships are J-A, a cooling viscoelastic PCM-loaded PU foam, and J-B, a soft-touch 2K-PU electronics coating
  that must not turn sticky.
- Its epistemic core:
  - `Verified` only for model-free enclosures;
  - model outputs `Estimated`;
  - `Validated` only through a deny-all admission verifier with independent anchored measurements;
  - typed refusals, catalogued in §29.6;
  - fail-closed worker admission.

**Review.** `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R3X_deep_review_external.md` (1,580 lines,
212 KB, 99 entries). It is an external deep review commissioned by the owner and written against
`planning/reviews/snapshots/PLAN_R2.md`. The plan has moved slightly since, so re-locate every quoted line in the live
file.

**The owner's instruction is binding:** reflect ALL of the review's entries in the plan, revising it in place.

## Disposition of every entry you own

Every entry assigned to you must leave a visible, specific trace in the plan. Each entry gets one of these:

- **Applied** as proposed.
- **Applied with correction.** Your own check found part of the proposal wrong. Apply the corrected version and record
  the evidence in your log.
- **Adopted as a planned capability or lane.** Ambitious additions get a designed section, owner crate(s), phase,
  gates and beads, or an explicit roadmap row with entry gates. A vague mention does not count.
- **Recorded as an OPEN item.** Use this only when it genuinely needs an owner ruling or unavailable evidence. Give a
  fail-closed default and a deadline.

"Rejected and dropped" is not available. If you believe an entry is wrong, apply the corrected version and record why.

## Verification

Verify before you write.

- Recompute every mathematical or statistical claim with python3. For example, the two-phase Stefan counterexample
  in the review's Part VIII should give coefficients of about 473.263/450.899 at T_m, and 629.255/336.734 at 8 K
  below.
- Check code claims read-only, with `git -C /Users/jemanuel/projects/<repo> show <rev>:<path>`, Cargo.toml and
  source files.
- Mark anything you cannot verify **[U]**.
- Builds are not needed. If one truly is, use plain `cargo` (the rch shim), never by absolute path, with
  `CARGO_TARGET_DIR="${BUILD_SSD:-$TMPDIR}/fchem-<you>-target"` and `timeout -k 10 600`.

## How to edit

- Edit the plan ONLY with the Edit tool, as targeted exact-string replacements. Never rewrite the whole file with a
  script, Write, sed -i or redirection.
- Up to seven integrators edit the same file concurrently, each owning different review entries. If an Edit fails
  because the file changed, re-read that region and retry.
- If another integrator has just rewritten the sentence you need, build on their text; never revert it.
- When your entry overlaps another integrator's entry (the table below says who owns what), add a cross-reference
  rather than duplicating the content.
- Do not delete existing features. Replacing a wrong rule with a corrected rule is fine; silently shrinking scope is
  not.
- Keep the plan's style:
  - FACT/DESIGN/TARGET/OPEN/HYPOTHESIS labels and tables;
  - prose wrapped at about 118 characters;
  - no review-process chatter in the plan text;
  - cite "(R3X review, <entry id>)" where provenance helps.
- Never delete any file. All repositories are read-only. Write only the plan and your own log.

## New IDs: one number block per integrator

Never renumber existing IDs, and never take a number outside your block. Gaps in a sequence are expected and fine.

For every two-digit family (G-<AREA>-NN, KILL-<AREA>-NN, INV-<AREA>-NN, OPEN-<AREA>-NN, PROT-<FAM>-NN, NL-NN, BET-NN,
GOAL-NN, NONGOAL-NN, RISK-NN, UA-NN, GF-NN, PD-NN, ADR-NNN and similar), use your block:

| Integrator | Owns | Number block | Bead block |
|---|---|---|---|
| I-A | S01, S13, A01–A10, review Part VI (revision program) | 40–49 (ADR-040–049) | BD-300…349 |
| I-S1 | S02–S09; review Part VIII (thermal counterexample, corrections); "Minor scientific/document defects" | 50–59 (ADR-050–059) | BD-350…399 |
| I-S2 | S10–S12, S14–S21, S23 | 60–69 (ADR-060–069) | BD-400…449 |
| I-EP1 | "The central contract change" (three normative replacements), EP-01–EP-04, EP-11–EP-14, EP-24–EP-27, S22 | 70–79 (ADR-070–079) | BD-450…499 |
| I-EP2 | EP-05–EP-10, EP-15–EP-23 | 80–89 (ADR-080–089) | BD-500…549 |
| I-D | D01–D14; review Part VII (data leads) | 90–99 (ADR-090–099) | BD-550…599 |
| I-AR | AR01–AR25; "Additional consistency corrections" | 100–119 (ADR-100–119) | BD-600…649 |

Further rules:

- **Refusal codes (FCHEM-*)** are named, not numbered. Before adding one, grep §29.6 to make sure it is new. Add it to
  §29.6 with its area and owning crate.
- **Registers.** Add rows for your new IDs to the owning register: §50 gates, §51 kills, §53 OPEN, the §53.2 owner
  packet if it is an owner ruling, Appendix J ADRs, and Appendix K rows. Do NOT edit any count, group total or summary
  count (Appendix K headers and total; the §50/§51/§53 summary lines). A final consolidation pass recomputes all of
  them.
- **Crates.** A new crate needs a §44.1 map row, §44.2 dependency edges, a §44.3 creation-schedule row (and an ADR in
  your block), §54.11 and a work package in §55.1. Prefer a module in an existing crate unless separation is
  justified. Only I-A and I-AR may add crates, because only their entries plausibly need one.
- **Beads.** New beads use your bead block and sit in the §56 table above their first dependent; ids may be
  non-monotone, the table order must be topological. Every dependency must exist. Every code bead's "Done when"
  names its tests (unit, property or metamorphic where relevant, an e2e journey check with detailed logging) and its
  gates. Beads beyond M2 go in §56.6 as rows of work the next bead rounds mint, unless the entry needs earlier work.
  Do not edit §55.1 "Draws on" or the §56.1 graph-fact counts; the consolidation pass regenerates them.

## Log and final reply

Write your log to `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R3X_<integrator>_INTEGRATION.md`. For
each entry give:

- the disposition: Applied, Applied with correction, Adopted as capability, or OPEN;
- your verification;
- the plan sections changed;
- the new IDs;
- any cross-reference to another integrator's entry.

End the log with a short "consolidation notes" list: anything the final pass must reconcile.

Final reply: at most 10 lines, with counts by disposition, the new IDs, anything applied with correction and why,
and anything you could not finish.
