# R4 consolidation: notes collected from the fix integrators

The lead collects these while the ten integrators run. The consolidation pass works through all of them, together
with the "counts affected" and "cross-integrator notes" sections of every `R4_FIX_*_LOG.md`.

## Leftover edits whose owning integrator had already finished

1. **§54.5 M3 row: add G-RUNG-140** (from I-PROC). I-AMB, the owner, had finished. G-RUNG-140 is scored at the M3
   exit, together with G-GYM-40's retrospective arm.
2. **§47.2 and BD-026: map frankenscipy's licence to the rider text** (from I-PROC). frankenscipy's `Cargo.toml`
   says `license = "MIT"`, but its `LICENSE` file is the MIT + OpenAI/Anthropic rider text, byte-identical to
   FrankenSim's. The FD-19 row and BD-302 already say so; `check-licenses` (§47.2, BD-026) must also say so. I-SUB had
   finished.
3. **§54.6 M4 row: align the arm names with I-AMB's edits, and give G-GYM-40 the same fixed-selection-policy
   ablation baseline as BET-180** (from I-AMB). I-PROC had finished.

3a. **BD-081: no-runner form** (from I-RT). I-SUB's log claims BD-081 has one, but I-RT found none. Add it in the
    same pattern as BD-183 and BD-082: the gates are `Unavailable` when no qualified runner exists.
3b. **BD-606 must never run a fork bomb on macOS** (from I-RT). Under the defaults macOS has no hard process cap, so
    a planted fork-bomb arm there would itself break RULE 1.1 and endanger the host. Schedule it only on a host class
    whose OS boundary enforces a process limit, and give macOS a scaled, self-limiting fixture, as PD-250 does for
    memory. This is safety-relevant: treat it as High.

3c. **KILL-RUNG-03 / BET-07 (§14, §51.1)** (from I-EV). "GC does not beat R∅ → GC Rank-only" is a utility kill that
    removes grants. That is the defect V2-01 fixed for KILL-RUNG-01. Under EP-15 a utility kill stops investment and
    reports the miss, while GC's `Rank` comes from GR-2's ranking-risk record. Rewrite it the way V2-01 rewrote
    KILL-RUNG-01. Severity: High residue, because an implementer would follow it.
3d. **`ClaimOrigin::Computed { rung, … }` (§6.3)** (from I-EV). I-EV changed `Calibrated { rung }` to
    `by: ModelSource`, which is either a scale rung or a §36 fitter. A forward prediction from a fitted card has no
    scale rung either, so `Computed` probably needs the same change. Check §6.3, the claim examples and App. A.

## Checker

4. **The `check_beads_dag.py` negative control "WK0/WK1 without BD-180 → BD-400 orphaned"** is stale. BD-400 now has
   real dependents (BD-303 and BD-169). This was sent to I-DEL. If I-DEL does not replace it, the consolidation pass
   replaces it with a control that still bites. It must not simply be deleted.
5. `check_beads_dag.py` shows as modified in git, and the R3 snapshot still passes `ALL OK` with the modified tool.
   Its author is to be confirmed (I-DEL was allowed to add projection cases).

## Counts (to be recounted, never trusted from the logs)

6. These come from the logs and are hints only:
   - App. K totals and family headers: PD, G, BET, FCHEM, INV;
   - the glossary term count;
   - the §56 dependency-edge count and the longest chain to BD-180 (now 51, through BD-302 → BD-306 → BD-158);
   - the §48 "108 planted defects" row.

## Bookkeeping

7. **R4-cc_4-10** (§0.6.1: snapshot list, line counts, the R4 row). This includes the README agent's notes: §0.6.1
   lists only R0–R2 snapshots, shows R4 as "Pending", gives R3X as "about 14,480" lines where R3 has 14,476, and
   counts 193 beads at R3 where §56 has 257.
8. **Alias case.** The journey alias is `j0-touch` in NS-01 but `J0-touch` in §37.4 and §38.8. Pick one form.
9. **L prefix.** The glossary's "L1–L5" (FrankenSim maturity levels) and §7.5's L1–L22 (the laundering catalogue)
   share the "L" prefix. This predates R4. Disambiguate it, or note it in the glossary.

## Style sweep

11. **Review-process chatter.** I-SCI1 replaced "R3X audit V3" and "I-A correction 1" tags with "(R3X review,
    Sxx)" in its own text. The text proposed for V3-02 and V3-03, which I-PROC applied, may still carry
    "R3X audit V3" tags. Grep the whole plan for "R3X audit", "audit V[1-7]", "I-[A-Z0-9]+ correction", "R4_FIX" and
    the integrator names (I-EV, I-TST and so on). Convert any hit to "(R3X review, <entry>)" or "(R4 review)".
    Do not touch domain uses of "integrator", such as a time integrator.
12. **BD-302 phrase** (from I-SCI1): I-SCI1 inserted one phrase into BD-302. Confirm that it survived I-PROC's later
    edits of the same row.

## Consistency checks across integrators

13. **VOI admission** (from I-TST). §27.4's per-objective VOI admission, the §50.2 G-GYM-08 row, KILL-GYM-02 and
    BD-162 depend on I-EV's arm (d) of G-GYM-08 (the selection policy, V1-02). Check that the final text of all four
    agrees with I-EV's arm.
14. **§9.6 reading rule** (from I-TST). The rule that explains "no DUR4 under a 24-month cap" no longer has old
    text to explain; trim it. The OPEN-OWN-08 fail-closed default "No DUR4 within the plan" stays.

## Possible structural follow-up (not a defect yet)

10. **BD-302 waits on the month-9 synthetic arm** through BD-306 → BD-158, which lengthens the chain to BD-180
    (I-PROC). Removing that wait needs a new bead. Leave the graph as it is unless R5 flags it.
