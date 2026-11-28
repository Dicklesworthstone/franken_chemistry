# Marching order: Phase 5 cross-examination (X1–X5)

Session `RS-20261127-how-should-frankenchemistry-be`. Workspace
`/Users/jemanuel/projects/franken_chemistry/planning/brenner`. Coordination: ntm-inbox (no Agent Mail).
Operators: † Theory-Kill, ✂ Exclusion-Test, ⊘ Level-Split. You are the **attacker** of another pane's pass. The
adjudicator is the lead operator, who will re-check decisive premises.

| Pane | Attacks | Output |
|---|---|---|
| cc_1 | `analyses/B4_representation_and_durability.md` (Codex) | `analyses/X1_cc1_on_B4.md` |
| cc_2 | `analyses/B5_wedge_data_premortem.md` (Gemini) | `analyses/X2_cc2_on_B5.md` |
| cc_3 | `analyses/B2_scale_ladder.md` (Claude) | `analyses/X3_cc3_on_B2.md` |
| cod_1 | `analyses/B3_gym.md` (Claude) | `analyses/X4_cod1_on_B3.md` |
| agy_1 | `analyses/B1_substrate_and_consumption.md` (Claude) | `analyses/X5_agy1_on_B1.md` |

## Procedure

1. Read the target pass end to end, plus `intake/question_of_record.md` and
   `/Users/jemanuel/projects/franken_chemistry/MOR_CASE.md`. You may read the other B passes to check consistency,
   but attack only your target.
2. **Locator audit.** Sample at least 12 of the target's FACT claims, favouring the load-bearing ones. Open each
   cited `path:line`, command or URL and record one of:
   - VERIFIED;
   - WRONG, with what the source actually says;
   - UNVERIFIABLE.
   Re-run any cheap command the target reports. Never accept a number you have not reproduced or traced.
3. **Attack every SURVIVE verdict.** For each surviving hypothesis or recommended design element, either:
   - fire its falsifier with evidence;
   - find a counter-example in FrankenSim code, data or a sibling plan;
   - show a hidden assumption that, if false, reverses it.
   If the attack fails, say so plainly. A failed attack is a valid result and strengthens the verdict.
4. **Check the KILL verdicts.** Was anything killed on weak grounds that deserves resurrection?
5. **Check integration.** Do the target's interfaces, crate names and data structures fit the other passes and
   FrankenSim's real code? Examples: B1's crate map against B2's rungs; B3's gym against B4's representation. List
   every incompatibility.
6. **One lead to re-verify, not to assume.** An unaudited MOR pass reports that MOR_CASE E011's "two asupersync
   versions linked" exists only in FrankenSim's stale, uncommitted `Cargo.lock`, and that a fresh resolution gives a
   single asupersync 0.7.0. The same pass reports that fs-qty, fs-evidence, fs-matdb and fs-thermochem need no
   asupersync, only a nightly toolchain for `generic_const_exprs`. Check this yourself (`git -C
   /Users/jemanuel/projects/frankensim status --short Cargo.lock`, the crates' Cargo.toml files) if your target's
   verdict depends on it.
7. **Disposition table**, one row per target hypothesis or design element:
   - columns: ID | target verdict | your disposition (UPHOLD / DOWNGRADE / KILL / AMEND / RESURRECT) | decisive
     evidence | what the plan should do;
   - then list **decisive premises the adjudicator must check**, at most 8, each phrased as one cheap check.
8. Update the beads you dispositioned. Append to the description, from this workspace directory:
   `br update <id> --description="<old description>\ncross_exam: X<n> <disposition> <one line>"`. If `br` is awkward,
   record the dispositions only in your file.

## Rules

- All sibling repos and FrankenSim are read-only. Write only your X file and bead updates. Never delete any file.
  Builds go through plain `cargo` (rch shim) with `CARGO_TARGET_DIR="${BUILD_SSD:-$TMPDIR}/fchem-brenner-target"` and
  `timeout -k 10 900`.
- No filler or praise. Target 15–35 KB. Invented citations are a hard failure; mark anything unverified **[U]**.
- When done, print exactly: `PASS X<n> DONE analyses/<file>`.
