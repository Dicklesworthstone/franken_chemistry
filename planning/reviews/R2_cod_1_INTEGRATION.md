# R2_cod_1 integration log

Target: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, edited in place with the Edit tool only (targeted exact-string
replacements; no script, Write, sed or redirection touched the plan). Base: byte-identical to
`planning/reviews/snapshots/PLAN_R1.md` (SHA-256 `ab616c5d…24cdc`, 10,083 lines). Result: 10,170 lines, SHA-256
`c5aab091…e146f9`. Diff against the snapshot: 256 lines added or changed, 169 removed.

## Verdict summary

| Finding | Severity | Verdict |
|---|---|---|
| R2-cod_1-01 Fallback branches must be executable | high | Wholeheartedly agree (adapted and extended) |
| R2-cod_1-02 ER-V cannot run on MVC-2's coupons | high | Wholeheartedly agree |
| R2-cod_1-03 K1 independent units and month-6 feasibility | high | Wholeheartedly agree (adapted: new bead BD-193) |
| R2-cod_1-04 BD-191 under the production deny-all policy | high | Wholeheartedly agree |
| R2-cod_1-05 DUR4 ascertainment, not "observed through" | high | Wholeheartedly agree |
| R2-cod_1-06 GF-11 surface vs front flux; GF-01 tan δ | high | Wholeheartedly agree |
| R2-cod_1-07 Receipts that survive publication | high | Wholeheartedly agree |
| R2-cod_1-08 Fresh protected holdout per repair attempt | medium | Wholeheartedly agree |

Counts: 8 wholeheartedly agree, 0 somewhat agree, 0 disagree.

Verdict rule (as in R1): "wholeheartedly" means I adopted the finding and its remedy in substance. The differences
are (a) existing correct text that a proposed hunk would have dropped, which I kept, (b) where the work lives (a bead
instead of a beadless checkpoint or an overloaded bead, because §56 makes every unit of work a bead), and (c)
gaps my own checks found, which I closed in the same direction. Hunks I declined are listed under each finding.

## Verification (python3; scripts in `$TMPDIR/r2cod1/`)

**GF-11, one-phase Neumann (finding 06).** `stefan.py` solves λe^{λ²}erf λ = Ste/√π by bisection and integrates the
similarity profile q(x,t) = kΔT·exp(−x²/(4αt))/(√(παt)·erf λ), with k = 0.035, ρ = 50, c_p = 1500, w = 0.3, L = 2e5.

| ΔT | Ste | λ | q(0,t)·√t | q(s,t)·√t | e^{−λ²} | 50 W/m² until (surface) | Full 1 cm | Fixed-flux cap, 50 W/m² |
|---|---|---|---|---|---|---|---|---|
| 4 K | 0.10 | 0.220016 | 473.263 | 450.899 | 0.95275 | 89.6 s | 1,106.7 s | 176.4 s |
| 6 K | 0.15 | 0.267382 | 588.580 | 547.970 | 0.93100 | 138.6 s | 749.3 s | 270.9 s |

The front flux equals the latent term ρ·w·L·ds/dt exactly (450.899 = 450.899; 547.970 = 547.970). At t = 300 s,
surface energy minus front energy (774.700 and 1,406.785 J/m²) equals the integrated sensible heat in the melted
layer to the printed precision. The plan's 473–589/√t is therefore the driven-surface flux; the front receives
e^{−λ²} of it (451–548/√t). A solver check that compares the front flux with 473/√t fails by ~5 % at Ste = 0.10,
so the reviewer is right that the extraction point must be fixed. Two-phase case (solid initially below T_m): the
Stefan condition becomes ρ·w·L·ds/dt = q_liquid(s) − q_solid(s), so GF-11's one-phase targets do not apply; added
to App. E.12. GF-01: 4.5/5.5 = 9/11 = 0.818181…; |9/11 − 0.81818| = 1.82e-6, so a 1e-12 tolerance against the
displayed 0.81818 fails an exact implementation. Confirmed.

**ER-V on MVC-2 (finding 02).** `erv.py`, exact binomial at p₀ = 0.8: an all-success tail at n = 6…10 is 0.262,
0.210, 0.168, 0.134 and 0.107374, so no critical count exists at α = 0.05 for n ≤ 10 (zero-failure minimum n is 14 at
0.05 and 17 at 0.025). The R1 worked cases still hold: n = 30 needs 28 (power 0.812 at p₁ = 0.95); n = 41 at 0.025
needs 38 (power 0.853); 29/30 at 0.025 has power 0.554. MVC-2's 6–10 coupons cannot pass G-CLM-05. Confirmed.

**K1 (finding 03).** Eight specimens give at most four disjoint pairs; 4/4 favourable has exact one-sided sign-test
tail 0.5⁴ = 0.0625 > 0.05 (5/5 gives 0.03125), so ≥ 5 independent untied units are needed before any margin. All 28
pairs on 8 specimens form one connected dependence unit (the line graph of K₈ is connected). Confirmed.

**DUR4 (finding 05).** Exact one-sided 95 % upper bounds: 0/59 → 0.049508; 1/92 → 0.050526; 1/93 → 0.049994. One
early failure among 93 ascertained units passes at q_max = 0.05; an early failure dropped from the denominator would
be survivorship bias. Confirmed.

**Repair holdout (finding 08).** Two independent looks at 0.05, either of which may pass: family error
1 − 0.95² = 0.0975. Confirmed.

**Receipts (finding 07).** Logical, not numeric: a receipt naming commit A and committed into A is self-referential,
so "fresh only at HEAD" can never hold for an in-tree receipt. Confirmed.

**Fallback executability (finding 01).** `branch.py` (before edits) and `branch2.py` (after) project the §56 graph
per branch. Before edits: the BD-081 → BD-079 release was recorded at BD-142, which itself waits on BD-081 (a
recording that cannot precede the bead it unblocks); BD-006 checked `probes/r002-tierb/` without an edge to BD-008,
which creates it; and the D-003 freeze left BD-154, BD-158, BD-162 and BD-191 live but unable to reach BD-180 (the
reviewer did not report these four; found by my projection and fixed with added projected edges).

## Changes by finding

### 01 Fallback executability (adapted and extended)

- **Branch recorded at selection.** BD-016 (renamed "Week-1 gate record and worker-branch selection") records the
  G-WK-00 failure branch before BD-081 runs; BD-082 gains a "G-WK-01 miss form" (`MEASURED-MISS`, built crate kept,
  worker use disabled) that records the G-WK-01 miss branch; BD-143 composes worker and D-003 branches. BD-078,
  BD-081, BD-142, the §54.10 KILL-WK-03 row and the §56.5 paragraph now cite these recorders instead of BD-142.
- **Branch manifest.** New §56.7 item 5 defines it: gated beads, released edges (each an existing edge paired with
  its fallback or freeze form), added projected edges, per-row receipt producers and expected, executed and deferred
  gate IDs. BD-003's import script gets the projection check with a planted failing manifest. New §56.1 FACT reports
  the branch projections. §51.0 DESIGN: a named fallback must resolve to an executable evidence path.
- **KILL-WK-03 forms.** BD-097 (client and golden-frame arm, G-WK-00 failure only), BD-130, BD-186, BD-136
  (CG1-01 and CG1-03 deferred with owner BD-079 after a G-WK-00 failure; receipts kept after a G-WK-01 miss), BD-162
  (KILL-GYM-02 `UNMEASURED-KILLED`), BD-173 (no streak increment; mirrored in §51.1 KILL-WK-02), BD-177, BD-178.
- **D-003 freeze forms.** BD-176 and BD-177 freeze forms with producers; BD-180 cites the projected edges; §37.5
  freeze row names a producer per row (rows 1–3 typed refusals through BD-177, row 4 BD-066 inside BD-177, row 5
  BD-176, row 7 BD-193, row 8 BD-177) and moves KILL-WEDGE-12 with J-B-04.
- **§37.5 fallbacks.** G-WEDGE-01 row 2 (closed forms on C1; GF-02b and GF-11 solver arms deferred, never PASS) and
  row 6 (F-E2 unscored under KILL-WK-03); G-WEDGE-02 row 2 (J-A-02 refuses `FCHEM-WK-UNAVAILABLE`); G-WEDGE-01 row 1
  states which branch fired; preamble: a fallback receipt never sets the replaced physical gate to PASS.
- **§54 and §50.** §54.0 rules 1–2 (applicable rows under the recorded branch; branch-frozen KILL-VV-01
  denominator); §54.1 closing paragraph; §54.3 acceptance branch list and worker counts; §54.4 freeze row; §54.11
  built vs admitted worker counts; §54.12 week-2 row; §50.1 G-WK-03 consequence; §50.4 G-WEDGE-01 and -02 branch
  clauses (appended, see below).
- **Week-2 check.** New bead BD-192 (KILL-WEDGE-01 week-2 drag check) after BD-016, with BD-075 depending on it.
- **BD-006 / BD-008.** BD-006 checks the main workspace only; the probe-scope singleton check and its planted arm
  move to BD-008, which creates the probe. §54.1 row 6 updated.
- **Declined hunks.** Replacing the §50.4 G-WEDGE-01 and -02 summaries with pointers to §37.5 (I appended the branch
  clauses instead, keeping the summaries); a beadless WP-37 week-2 checkpoint (replaced by BD-192).

### 02 ER-V cohort

§34.3 MVC-2 "Unlocks" and cluster-sizing DESIGN (kept 14/29, 30 to ≥37 and the anytime-valid doubling; added the
0.107374 computation and the per-regime report); §37.5 G-WEDGE-04 row 4 (qualification before acquisition; MVC-2
cannot qualify; fallback names the shortfall); §40.1 and §40.2 month-24 rows; §40.4 and §54.10 OPEN-OWN-06 rows;
§50.4 G-WEDGE-04; §53.2 OPEN-OWN-06; §54.0 M4 row; §54.5 Data note; §54.6 Goal, Acceptance, May claim, Artifacts,
Data; §54.12 month 24; §56.6 new "M3, before acquisition or archive access" row (with a planted 10-coupon cohort
refused) and revised M3–M4 and M4 rows; App K MVC-2. Declined: dropping "ER-E1 and Rank elsewhere" from §54.6 and
the §34.3 sizing numbers.

### 03 K1

§15.4 Statistic (independent panel or disjoint matched-pair units; connected overlap is one unit; permutation tail
only under a justified assignment law), Power arithmetic (the 0.0625 computation), Reading (month-6 feasibility;
month-9 terminal disposition), KILL-RUNG-01 row; §12.5 item 2; §2 BET-01; §10.5 K1 row; §34.1 month-6 row and
search sentence; §34.2 lab row; §37.5 G-WEDGE-02 row 7; §40.3 month-6 and month-9 tripwires; §50.2 G-RUNG-13; §51.1 KILL-RUNG-01; §54.3 kill line; §54.4 kill line;
§54.10 KILL-RUNG-01 and D-003 rows; §54.12 months 6 and 9; BD-142; BD-155 (depends on BD-193; freeze form cites
BD-193). **Adapted:** the reviewer loaded the month-6 feasibility receipt into BD-123, a month-3 branch record. I
minted BD-193 "Month-6 K1 feasibility checkpoint" (WP-12; deps BD-123, BD-125, BD-117; directly above BD-142), with
unit, property, planted and e2e tests. KILL-DATA-04 is cited only where its own trigger holds.

### 04 BD-191

BD-191 now depends on BD-157 and closes on the witnessed fixture under BD-157's test-only policy; production yields no
positive admission without A3; the fixture receipt cannot satisfy KILL-CLM-02. **Adapted:** the reviewer replaced the
BD-151 edge; I kept it (redundant through BD-157 but explicit and harmless) and added BD-157. §55.1 WP-18 gains
WP-22.

### 05 DUR4

"Observed through" became "ascertained under §9.6" in §0.4 item 10, §34.6, §37.5 G-WEDGE-06 row 1 (early failures
kept, unresolved withdrawals counted as failures, the 1-in-93 case), §50.4 G-WEDGE-06, §54.0 M6, §54.8 Acceptance and
Data (launch-time enrollment for H = 36; the MVC-2 calendar allows H ≤ 24), §53.2 OPEN-OWN-08 (question, default,
answer and deadline per the reviewer), §54.13 OPEN-OWN-08 deadline, §56.6 M6 row, BD-139 (planted late roster
refused), App K G-WEDGE-06.

### 06 GF-11 and GF-01

§16.3 (driven-surface vs front flux); §23.3 contact row; §23.5 G-GYM-01 (9/11; 473.263 and 450.899); §37.5
G-WEDGE-01 row 2; §38.1 table row; §48.5 CG2-01 and CG2-02; BD-088 (G-GYM-01 owner: swapped extraction point
fails); BD-130; App E.12 (full q(x,t), both fluxes, the energy balance, the two-phase jump); App K GF-01 and GF-11.
Declined: replacing "DR-X3-15's 300–600 s at 50–100 W·m⁻²" with "capacity-only estimate" (kept the R1 numbers).

### 07 Receipts

§37.2 INV-WEDGE-04 (exact revision or complete execution-input digest; publishing does not stale); §49.1 `evidence`
(receipts resolve in-tree or by digest from the ledger or CI artefact store); §49.3 rule 2 (publication without
self-reference; digest over cargo dep-info sources and the other declared inputs; undeclared reads run at the exact
revision); §50.0 DESIGN (kept the R1 sentence, switched to a verified execution-input digest); BD-059 publish-and-
recheck fixture (a changed read fixture falls under the existing PD-52; no new PD id); App K INV-WEDGE-04.

### 08 Repair holdout

New §25.7 DESIGN (repair attempts), including the 0.0975 family error and separate correctness and value
dispositions; §25.8 KILL-GYM-03; §2 BET-21; §51.1 KILL-WEDGE-02 and KILL-GYM-03; §54.3 kill line; BD-125 (attempt
policy and reserve holdout sealed with MVC-0); BD-133 (terminal eligible look; planted replay on the retired holdout
refused); App K KILL-GYM-03.

## Bead graph

New beads: **BD-192** KILL-WEDGE-01 week-2 drag check (WP-37; deps BD-016; directly above BD-075) and **BD-193**
Month-6 K1 feasibility checkpoint (WP-12; deps BD-123, BD-125, BD-117; directly above BD-142). New edges:
BD-075 → BD-192, BD-142 → BD-193, BD-155 → BD-193, BD-191 → BD-157 (plus the four edges of the new beads). §55.1
"Draws on": WP-12 gains WP-37 (BD-193 → BD-123); WP-18 gains WP-22 (BD-191 → BD-157). "191" references updated in
§54 (Part IX map), §56.0, §56.1, §56.6, §56.7 and the App K preamble.

`dagcheck.py` on the edited plan:

```
beads 193 edges 443
duplicates []
bad deps []
kahn visited 193 of 193
sources ['BD-001', 'BD-013'] sinks ['BD-180']
not reaching BD-180 []
per section: week 1 17, M0 60, M1 72, M2 outline 44
BD-016 7 | BD-075 26 | BD-142 38 | BD-180 46 (… 142 -> 143 -> 150 -> 156 -> 157 -> 191 -> 172 -> 177 -> 180)
WPs 39 draws-on mismatches []
WPs without beads [] bead WPs unknown []
cited but missing []
largest WP SCC 33 outside ['WP-04', 'WP-07', 'WP-15', 'WP-16', 'WP-21', 'WP-39']
```

Baseline (before edits): 191 beads, 435 edges, same sources and sink, chains 7/26/38/45, no mismatches. BD-180's
chain grows by one through the new BD-191 → BD-157 edge; §56.1 updated.

`branch2.py` (projected branches; checks no live bead on a gated dependency, every released edge is an edge, Kahn on
the live projection, every live bead reaches BD-180, no exit record gated, and the recorder is an ancestor of every
bead whose edges or form the branch changes):

```
normal  live=193 gated=0  released=0  added=0 kahn=193/193 ... -> OK
WK0     live=188 gated=5  released=5  added=0 kahn=188/188 ... -> OK   (recorder BD-016)
WK1     live=190 gated=3  released=4  added=0 kahn=190/190 ... -> OK   (recorder BD-082)
D3      live=177 gated=16 released=15 added=4 kahn=177/177 ... -> OK   (recorder BD-143)
D3+WK0  live=174 gated=19 released=18 added=4 kahn=174/174 ... -> OK
D3+WK1  live=176 gated=17 released=17 added=4 kahn=176/176 ... -> OK
negative control (D3 without added edges) live-orphans: ['BD-154', 'BD-158', 'BD-162', 'BD-191']
ALL OK
```

## Registers

No new G, KILL, OPEN, PD, INV, GF or other indexed ID: a token diff against the snapshot finds only BD-192 and BD-193
new and nothing dropped. App K's total (838) and section counts are unchanged; BD ids are outside App K. No ID was
renumbered. §50, §51 and §53 rows changed only in text, and their App K summaries were updated where the summary
had changed (INV-WEDGE-04, G-WEDGE-06, KILL-GYM-03, GF-01, GF-11, MVC-2). Changed table rows keep their header's
column count; changed prose lines are ≤ 118 characters.

## Flagged, not changed

- **G-WK-01's fail-closed consequence vs KILL-WK-03.** §50.1 G-WK-01 says "L3 protocols as offline batch jobs" on
  failure, while KILL-WK-03 (§51.1) says continuum protocols refuse `FCHEM-WK-UNAVAILABLE`. With no admitted worker
  there is no batch path, so the two disagree. This plan text predates R2 and is outside this review; it needs an
  owner-visible decision on which is the fallback. I kept KILL-WK-03's refusal everywhere I edited.
- §56.7 item 2 has an R1 wrapping glitch ("rule, listed above their first dependent). They may not merge"); not
  touched.
