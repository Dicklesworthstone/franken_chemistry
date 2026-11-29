# R7 review: cc_9

Reviewer cc_9 (Claude), planning round R7, under `planning/brenner/intake/MO-07-plan-review-R7.md` (assignment row at
line 91). Date 2026-11-28.

- **Plan under review.** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` v0.8, 16,904 lines, byte-identical to
  `planning/reviews/snapshots/PLAN_R6X.md` (`cmp` exits 0). "Changed in R6X" means a line absent, verbatim, from
  `planning/reviews/snapshots/PLAN_R6.md` (15,288 lines).
- **Citation convention.** `PLAN:n` means `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:n`. Log paths are relative to
  `planning/reviews/`.
- **Scripts.** Every number below was recomputed with my own code (python3, numpy, scipy). The scripts live in the
  session scratchpad
  `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/73a77a91-dc14-4540-a771-7e6e3eb2b77b/scratchpad/cc9/`:
  `stat1.py`, `stat2.py`, `ed09.py`, `gf73.py`, `gates.py`, `beadphase.py`, `closers.py`, `olds.py` and the `sci/`
  subdirectory. One subagent recomputed the K-SCI1/K-SCI2 fixtures in `sci/`. I re-ran or independently recomputed
  every value from it that a finding rests on. The scratchpad can be cleared, so the short code each new number needs
  is quoted inline.
- **Lens.** This is my second check of the numbers in the Claude-integrated partitions (K-SCI1, K-SCI2, K-GOV). The
  independent checks there are agy_1's and agy_2's.

## 1. Verdict and steady-state call

**STEADY (marginal changes only).** There are no Critical or High findings. There are six Medium and five Low
findings; one Low is pre-existing.

What reproduces:
- Every number R6X printed that I recomputed reproduces from the logs' decidability statements, across K-STAT,
  K-DATA, K-GOV, K-ENG, K-SCI1 and K-SCI2 (§6). I found no sign error, arithmetic error or wrong critical value.
- The gate cross-check is clean. Every gate cited by an R6X-changed §54 row (16 rows) or §56 row exists in §50. No
  bead or §56.6 row closes a gate in a phase earlier than the gate's own (§5).

What the findings are:
- **Missing fixture parameters.** These are the off-grid E_∞, the GF-73 bias form, starting point and estimator, and
  the X05 compatibility tolerance. Without them a bead writer must invent a number, which the beads brief forbids,
  or can build a test that fails correct code.
- **One unhandled flag.** ED-12's `absorbing` field changes the mathematics, but no gate exercises it.
- **Two statistical designs that stop short.** ED-11 has no honest positive control, and ED-03's maturity cohorts do
  not spend α across cohorts.
- **Phase-column residue.** Two closing columns and twelve §50 rows carry it (Low).

Every fix is a local text edit or one new fixture arm, and none changes an architecture, a phase or a dependency.

Why none is High:
- Each defect fails closed: a refusal where an exact answer exists, a missing positive control, or an unstated
  parameter.
- Each has a test that can be added in place, and none makes an implementer build the wrong system or emit a
  forbidden claim.

R7-cc_9-01 is the nearest to High, because the plan states a false general rule. Its effect is still a refusal plus a
missing coherence check, not a wrong grant.

## 2. Audit verdict table

cc_9 owns no audit partition (MO-07 line 91: "| cc_9 | None |"). No items were audited item by item, so this table
has no rows.

| Item | Verdict | Note |
|---|---|---|
| (none assigned) | n/a | Fresh review only |

## 3. Findings

| id | severity | job | item or section | problem | fix |
|---|---|---|---|---|---|
| R7-cc_9-01 | Medium | review | ED-12: §9.7, INV-DUR-510, G-DUR-510(†), BD-147, App. K | With `absorbing: true` the checkpoint marginals determine the crossing probability exactly (p_K) and must be nondecreasing. The plan says marginals never yield a point value, and no arm tests the flag, so incoherent absorbing inputs (independent or exclusive worlds, decreasing marginals) are accepted. | State the absorbing exception and its coherence rule; declare arm (a)'s worlds `absorbing: false`; add arm (e) and PD-495 |
| R7-cc_9-02 | Medium | review | ED-11: G-CLM-07 (c), G-CLM-07†, BD-159, App. K | No honest positive control: all four fixtures expect a non-positive state, so an assessor that never grants `CompatibleWithRegisteredTolerances` passes. K-STAT's decision rule names "four negative fixtures plus honest positive fixture" (R6X_K-STAT_LOG.md:157), so this is a partial reflection. | Add a stratified N(0,1) honest family with a registered ±0.05 tolerance, the R02 invalidation step and PD-496 |
| R7-cc_9-03 | Medium | review | ED-03: §10.3, G-CLM-07 (b)(†), INV-CLM-81, OPEN-CLM-80(†), BD-159 | Frozen maturity cohorts each test at full α (k ≥ 28). Successive cohorts of one family recycle α (five cohorts: family-wise false alarm 0.1595), which the plan forbids for restarts but never states for cohorts. | Make successive cohorts spending segments (k ≥ 29/31/32 at r = 1–3); add PD-497 |
| R7-cc_9-04 | Medium | review | X05: G-GYM-511(†), §26.6 | "Both compatible spectra remain in `IdentifiedSet`" has no stated compatibility criterion. K-STAT's rule (ΔE′/E′ < 1e-5, \|ΔE″\| < 1e-3 MPa) never reached the plan. A relative tolerance applied to E″ excludes Model B (relative ΔE″ is 2.52e-3 at ω = 0.1). Functional coverage "at its nominal level" has no OC envelope. | Register the tolerance in G-GYM-511, its † row and §26.6, and add an OC envelope |
| R7-cc_9-05 | Medium | review | ED-09: G-DATA-12, G-DATA-12†, BD-128 | The off-grid fixture omits the generating E_∞ = 1.0, the grid's decade alignment and "unregularized". With E_∞ = 0 the same honest fit misses E′ by 15.8% and fails the ≤ 2% criterion. The † row and BD-128 still say fixed-grid class (i) "recovers E_i, τ_i". | State E_∞, grid τ_k = 10^(−2+0.25k), unregularized NNLS with E_∞ free; fix the residue |
| R7-cc_9-06 | Medium | review | S15: G-RUNG-66 (GF-73) | The bias form, the start x₀, the clock estimator and its basin are absent. 10.5601 and 3.455× cannot be reproduced from the plan. 3.4933 is the [−2.5, 0] equilibrium ratio, while trajectory reweighting gives 3.5121 and 37.088 (1.7%, not 1.1%), and the ratio over [−2.5, −0.5] misses by 7.2%, failing the 5%. | State V_b, x₀ = −1, the estimator and the basin |
| R7-cc_9-07 | Low | review | S11: §56.6 SRP M3 row | The Work column carries "G-RUNG-491's M3 arm", but "Closes on" omits it, although G-RUNG-491†'s phase points that arm at §56.6. | Add the arm to "Closes on" |
| R7-cc_9-08 | Low | review | X07: G-GYM-45†, §56.6 M4–M6 row | The phase column ("M4 synthetic; M5–M6 physical") and §56.6 omit the longitudinal arm's own phase (M5 synthetic, M6 physical), which §54.7 and §54.8 carry. | Add the arm's phase to both |
| R7-cc_9-09 | Low | review | S07: CG0-06 ensemble pair | The printed 5-decimal ξ reproduce ΔA at fixed p only to 0.016 J. The +1e12 J invariance holds only if Φ cancels the constant algebraically: the binary64 spacing at 1e12 J is 1.22e-4 J, against a 1.7e-7 J tolerance. | Give the steps as fractions of ξ_eq; say the relative form cancels the shift |
| R7-cc_9-10 | Low | review | S01: G-RUNG-50 PD-410 | "Misses … by at least 1.5e-2 relative on the random states" depends on an unregistered state distribution: the miss is \|Π\|·v₁/\|μ\| and goes to 0 as Π does. | Register the sampler ranges; state the miss formula |
| R7-cc_9-11 | Low (pre-existing) | review | §50.1 G-DATA-12† and 11 other rows | The Phase column holds a section reference ("§36"), so the lens's phase check is undecidable for 12 gates. One of them, G-DATA-12, was rewritten in R6X. | Fill the phase from the closing bead (G-DATA-12 → M1, BD-128) |

## 4. Findings in detail

### R7-cc_9-01 (Medium): ED-12's `absorbing` flag is declared but never used

**Rationale.** `CrossingForecast` carries `absorbing: bool` (PLAN:1956), and INV-DUR-510 requires it (PLAN:2003). For
absorbing failure the indicator F_k = {failed at t_k} is nondecreasing: F_1 ⊆ F_2 ⊆ … ⊆ F_K. Three things follow.
- **(i)** `P(FirstCrossing by t_K) = P(F_K) = p_K` exactly at a checkpoint horizon, under either between-checkpoint
  rule, and `TerminalFailure` equals `FirstCrossing`.
- **(ii)** The marginals must satisfy p_1 ≤ … ≤ p_K.
- **(iii)** At marginals (0.1, 0.1), only the comonotone world is coherent. P(F_1 ∩ F_2) must equal P(F_1) = 0.1,
  while the independent world has 0.01 and the exclusive world has 0. Both of those require recovery after a
  checkpoint-1 failure.

So three statements are wrong under `absorbing: true`:
- the general statement "Marginal predictive distributions at individual checkpoints do not determine the
  probability of crossing" (PLAN:1960–1961);
- INV-DUR-510's "checkpoint marginals alone never yield a point crossing probability" (PLAN:2003);
- the refusal rule (PLAN:1968–1969).

G-DUR-510 (PLAN:2004) never sets the flag either way. Its arm (a) uses the 0.19 and 0.20 worlds, which are
incoherent if declared absorbing, and no arm refuses a decreasing absorbing marginal sequence. An implementation
that ignores the flag passes every arm. One that honours (i) violates the invariant.

The external review lists "whether failure is absorbing" among the declared fields
(`R6X_deep_review_external.md:1008`), and no log rules on it, so this is not a re-raised rejection. It is Medium,
not High, because the plan's error fails closed (a refusal or a valid but wider set). The new PD-495 is unused:
`grep -c -E 'PD-49[5-9]'` over the plan gives 0.

**Current text (PLAN:1968–1969):**
```
`[max_k p_k, min(1, Σ_k p_k)]` rather than silently imposing temporal independence; requesting a point crossing
probability from marginals alone refuses `FCHEM-DUR-PATH-LAW-UNDECLARED` (INV-DUR-510).
```
**Replacement:**
```
`[max_k p_k, min(1, Σ_k p_k)]` rather than silently imposing temporal independence; requesting a point crossing
probability from marginals alone refuses `FCHEM-DUR-PATH-LAW-UNDECLARED` (INV-DUR-510). The one exception is a
forecast declared `absorbing: true`: its failure indicator is nondecreasing in time, so at a checkpoint horizon t_K
`P(FirstCrossing by t_K) = P(TerminalFailure at t_K) = p_K` exactly, whatever the between-checkpoint rule, and its
marginals must be nondecreasing; a decreasing marginal sequence, or a joint law with recovery after failure, declared
absorbing refuses `FCHEM-DUR-PATH-LAW-UNDECLARED` naming the absorbing-flag conflict (PD-495; R7 review).
```

**Current text (PLAN:1975):**
```
`0.19` under independence and `0.20` under mutual exclusion; the marginal-only Fréchet bound is `[0.10, 0.20]`.
```
**Replacement:**
```
`0.19` under independence and `0.20` under mutual exclusion; the marginal-only Fréchet bound is `[0.10, 0.20]`. The
last two worlds recover after a checkpoint-1 failure, so they are `absorbing: false`; declared absorbing, only the
comonotone world is coherent and the point value is `0.10` (R7 review).
```

**Current text (PLAN:2003, INV-DUR-510):**
```
checkpoint marginals alone never yield a point crossing probability, and nested horizon probabilities stay coherent (§9.7; R6X review, ED-12)
```
**Replacement:**
```
checkpoint marginals alone never yield a point crossing probability except under `absorbing: true`, where the marginals must be nondecreasing and `P(FirstCrossing by t_K) = p_K` (an incoherent absorbing declaration refuses; PD-495), and nested horizon probabilities stay coherent (§9.7; R6X review, ED-12; R7 review)
```

**Current text (PLAN:2004, G-DUR-510 arm (a)):**
```
(a) three two-checkpoint worlds with identical marginals (0.1, 0.1) yield distinct crossing probabilities
```
**Replacement:**
```
(a) three two-checkpoint worlds declared `absorbing: false` with identical marginals (0.1, 0.1) yield distinct crossing probabilities
```

**Current text (PLAN:2004, end of G-DUR-510):**
```
(d) path-functional validation scores observed path functionals directly and never passes solely on per-checkpoint marginal coverage | M2 (BD-147) |
```
**Replacement:**
```
(d) path-functional validation scores observed path functionals directly and never passes solely on per-checkpoint marginal coverage; (e) absorbing arm (R7 review): declared `absorbing: true`, marginals (0.1, 0.1) return the point `0.10` with `FirstCrossing = TerminalFailure`, and no refusal, while marginals (0.2, 0.1) and the independent (`P(F_1 ∩ F_2) = 0.01`) and mutually exclusive (`0`) joint laws refuse `FCHEM-DUR-PATH-LAW-UNDECLARED` naming the absorbing-flag conflict; an absorbing forecast that accepts any of the three fails (PD-495) | M2 (BD-147) |
```

**Current text (PLAN:12032, G-DUR-510†):**
```
path-functional predictions validated directly rather than from checkpoint marginals alone | Planted path-law fixtures (PD-434) |
```
**Replacement:**
```
path-functional predictions validated directly rather than from checkpoint marginals alone; under `absorbing: true` marginals (0.1, 0.1) return the point 0.10 and decreasing marginals or a recovering joint law refuse (R7 review) | Planted path-law fixtures (PD-434, PD-495) |
```

**Current text (PLAN:13821, BD-147):**
```
and path-functional predictions are validated directly rather than from checkpoint marginals alone; CG3-06 fails PD-30;
```
**Replacement:**
```
and path-functional predictions are validated directly rather than from checkpoint marginals alone; G-DUR-510 (e): under `absorbing: true` marginals (0.1, 0.1) return the point `0.10`, and marginals (0.2, 0.1) or the independent or exclusive joint law refuse (PD-495; R7 review); CG3-06 fails PD-30;
```

**Current text (PLAN:15539, App. K index):**
```
| INV-DUR-510 | Crossing-by-time forecasts declare path functional, path law/bounds, cadence and absorbing flag; marginals alone yield no point probability | §9.8 (also §9.7) |
```
**Replacement:**
```
| INV-DUR-510 | Crossing-by-time forecasts declare path functional, path law/bounds, cadence and absorbing flag; marginals alone yield no point probability except the absorbing p_K, whose marginals must be nondecreasing | §9.8 (also §9.7) |
```

**Current text (PLAN:16902, refusal-code register):**
```
| FCHEM-DUR-PATH-LAW-UNDECLARED | Point crossing-by-time probability requested from checkpoint marginals alone without a registered joint path law or qualified direct event model |
```
**Replacement:**
```
| FCHEM-DUR-PATH-LAW-UNDECLARED | Point crossing-by-time probability requested from checkpoint marginals alone without a registered joint path law or qualified direct event model, or a declared path law or marginal sequence incoherent with `absorbing: true` |
```
The §29.6 DUR summary at PLAN:6290 is the same meaning. Add the same clause after "qualified direct event model"
there.

**Current text (PLAN:16610, last PD row; insert after it):**
```
| PD-459 | a longitudinal policy reading later hidden outcomes, carrying a revoked grant, refusing an unknown-feasibility episode, or keeping stale interval widths after a substitution | §50.2 (G-GYM-45 longitudinal arm; §28A.1; BET-550) |
```
**Replacement (the same row, then a new row):**
```
| PD-459 | a longitudinal policy reading later hidden outcomes, carrying a revoked grant, refusing an unknown-feasibility episode, or keeping stale interval widths after a substitution | §50.2 (G-GYM-45 longitudinal arm; §28A.1; BET-550) |
| PD-495 | an absorbing `CrossingForecast` accepting decreasing checkpoint marginals or a joint law with recovery after failure | §9.7 (G-DUR-510 (e); `FCHEM-DUR-PATH-LAW-UNDECLARED`) |
```
PD-496 and PD-497 (R7-cc_9-02 and -03) follow PD-495 in the same place.

### R7-cc_9-02 (Medium): ED-11's `CalibrationAssessment` arm has no honest positive control

**Rationale.** §48.2 makes a gate count "only while (a) its planted defect fails it and (b) its honest control passes
it" (PLAN:11260–11262). G-CLM-07 (c) (PLAN:2434), G-CLM-07† (PLAN:12012) and BD-159 (PLAN:13843) name four fixtures,
and every one expects `Contradicted` or `InsufficientlyInformative`. No fixture reaches
`CompatibleWithRegisteredTolerances`: `grep -c CompatibleWithRegisteredTolerances` gives 4 lines (2158, 2164, 2434,
13843), none of them a positive fixture. Nothing exercises the R02 rule that an invalidation event "returns a
positive state to `Unassessed` … never to `Contradicted`" (PLAN:2166–2168) either.

An assessor that never grants the positive state therefore passes the whole arm. K-STAT's own decision rule requires
"Exact status mapping across all four negative fixtures plus honest positive fixture" (R6X_K-STAT_LOG.md:157), so the
plan reflects ED-11 only partially. §10.3 says the positive state requires "every registered diagnostic to meet its
material tolerance and sample adequacy" (PLAN:2158–2159). The fixture therefore registers a tolerance and an adequacy
rule.

**Computation** (scipy.stats.beta; Clopper–Pearson):
```
n = 1000; PIT_i = (i − 0.5)/1000, i.e. y_i = Φ⁻¹((i − 0.5)/1000) scored by N(0, 1)
central 50/80/95% coverage counts: 500, 800, 950
95% CP intervals: [0.46855, 0.53145], [0.77384, 0.82438], [0.93461, 0.96266], inside ±0.05 bands
subgroups i odd / i even at 80%: 400 of 500 each, CP [0.76221, 0.83420], inside [0.75, 0.85]
negative fixtures, same rule: overdispersed 80% at n = 1000, 1000/1000, CP [0.99632, 1]: outside;
  wrong-tail 95%, 806/1000, CP [0.78011, 0.83008]: outside; n = 2, [0.15811, 1]: not inside, width 0.84189
```
The proposed rule therefore leaves every existing negative fixture's verdict unchanged.

**Current text (PLAN:2434, end of G-CLM-07):**
```
and never acquire `CompatibleWithRegisteredTolerances` by default no-alarm logic | M2 |
```
**Replacement:**
```
and never acquire `CompatibleWithRegisteredTolerances` by default no-alarm logic. Honest positive fixture (R7 review): a N(0, 1) forecast for N(0, 1) truth on 1,000 quantile-stratified outcomes `y_i = Φ⁻¹((i − 0.5)/1000)`, with declared subgroups odd and even i, under a registered material tolerance of ±0.05 on each central coverage level, met when that level's exact 95% Clopper–Pearson interval lies inside the band, and the sharpness band of the truth's own 80% width: coverages 500, 800 and 950 of 1,000 ([0.46855, 0.53145], [0.77384, 0.82438], [0.93461, 0.96266]), 400 of 500 at 80% in each subgroup ([0.76221, 0.83420]) and 80% width 2.563 receive `CompatibleWithRegisteredTolerances` (`CriterionMet`); a registered invalidation event on its holdout record then returns it to `Unassessed`, never `Contradicted` (R6X review, R02); an assessor that never grants the positive state, or keeps it after the invalidation, fails (PD-496) | M2 |
```

**Current text (PLAN:12012, G-CLM-07†):**
```
and n=2 no-alarm ([0.15811,1.0]; PD-433) get distinct scoped assessments | Fixture run and OC envelope (PD-431, PD-433) |
```
**Replacement:**
```
and n=2 no-alarm ([0.15811,1.0]; PD-433) get distinct scoped assessments; an honest stratified N(0,1) family (n = 1,000, ±0.05 tolerance met by each 95% CP interval) receives `CompatibleWithRegisteredTolerances` and returns to `Unassessed` on invalidation (PD-496; R7 review) | Fixture run and OC envelope (PD-431, PD-433, PD-496) |
```

**Current text (PLAN:13843, BD-159):**
```
never `CompatibleWithRegisteredTolerances` by default no-alarm logic); a monitor cannot raise ER;
```
**Replacement:**
```
never `CompatibleWithRegisteredTolerances` by default no-alarm logic; honest positive fixture: stratified N(0, 1) family, n = 1,000, coverages 500/800/950 and subgroup 400/500 inside the registered ±0.05 tolerance, receives `CompatibleWithRegisteredTolerances` and returns to `Unassessed` after an invalidation event, PD-496 fails; R7 review); a monitor cannot raise ER;
```

**New App. K row (after PD-495):**
```
| PD-496 | a `CalibrationAssessment` that never grants `CompatibleWithRegisteredTolerances` to an adequately sampled family meeting its registered tolerances, or keeps it after an invalidation event | §10.3 (G-CLM-07 (c)) |
```

### R7-cc_9-03 (Medium): successive frozen maturity cohorts recycle α

**Rationale.** ED-03 sets enrolled-population monitoring on "(a) frozen maturity cohorts scored once every enrolled
unit reaches horizon H" (PLAN:2196–2197, plural). It fixes each cohort's test at α = 0.05, n = 100, k ≥ 28, with Type
I 0.034152 (PLAN:2205–2206; G-CLM-07 (b), PLAN:2434). §10.3 then forbids recycling α "at each fresh start" and puts
restarts on α_r = α/[r(r+1)] (PLAN:2207–2214). INV-CLM-81 (PLAN:2435) and OPEN-CLM-80(†) (PLAN:2436, 12483) apply
that only to restarts, rearms, recalibrations and pin bumps; none mentions successive cohorts.

A family scored cohort after cohort at k ≥ 28 therefore has no global guarantee. With five cohorts the family-wise
false-alarm probability is 1 − (1 − 0.034152)⁵ = 0.1595; with ten it is 0.2935. This is the α-recycling pathology the
plan already planted for restarts (0.454 and 0.568), arriving by another door.

Under the default sequence the cohort critical counts and powers are as follows (exact binomial, n = 100, null 0.20,
alternative 0.40):

| r | α_r | k | Type I | Power at 0.40 |
|---|---|---|---|---|
| 1 | 0.025 | k ≥ 29 | 0.02002 | 0.9916 |
| 2 | 0.00833 | k ≥ 31 | 0.00606 | 0.9752 |
| 3 | 0.00417 | k ≥ 32 | 0.00313 | 0.9602 |
| 4 | 0.0025 | k ≥ 33 | 0.00155 | 0.9385 |

G-CLM-07 (b)'s "drift power ≥ 0.95 at miss rate 0.40" therefore holds through r = 3 at n = 100.

Code: `binom(100, .2).sf(k−1)` for the smallest k with tail ≤ α_r, and `binom(100, .4).sf(k−1)`. A family that
registers a single cohort may still spend its whole α share at k ≥ 28. ED-03 is K-STAT's (Gemini) item, and its log
has no ruling on cohort spending. `grep -n -i cohort R6X_K-STAT_LOG.md` gives lines 15, 50, 78, 131 and 312. Lines 50
and 131 state the single n = 100 cohort, line 78 is the n = 2 calibration case, and lines 15 and 312 are index rows;
none spends α across cohorts.

**Current text (PLAN:2206):**
```
`0.034152 ≤ 0.05` while retaining power `0.995400` under miss-rate drift to `0.40`. A single monitor's anytime guarantee
```
**Replacement:**
```
`0.034152 ≤ 0.05` while retaining power `0.995400` under miss-rate drift to `0.40`; that is a family registering one
cohort. Successive frozen cohorts of one family are successive segments of the spending sequence below: at the default
cohorts r = 1, 2, 3 use k ≥ 29, 31, 32 (Type I `0.02002`, `0.00606`, `0.00313`; power at `0.40` `0.9916`, `0.9752`,
`0.9602`), whereas re-using k ≥ 28 at full α on each of five cohorts gives family-wise false alarm `0.1595` (computed,
python3; R7 review). A single monitor's anytime guarantee
```

**Current text (PLAN:2434, G-CLM-07 (b)):**
```
retains drift power ≥ 0.95 at miss rate 0.40 (0.995400 for the frozen cohort) and keeps fast-failure operational alerts distinct from enrolled-population miscalibration.
```
**Replacement:**
```
retains drift power ≥ 0.95 at miss rate 0.40 (0.995400 for the frozen cohort) and keeps fast-failure operational alerts distinct from enrolled-population miscalibration; successive cohorts of one family spend α_r (n = 100: k ≥ 29, 31, 32 at r = 1, 2, 3, each with power ≥ 0.95 at 0.40), and a planted policy that re-uses k ≥ 28 at full α on every cohort fails (family-wise false alarm 0.1595 over five cohorts; PD-497; R7 review).
```

**Current text (PLAN:2435, INV-CLM-81):**
```
each restart spends α_r from a registered sequence (default α/[r(r+1)]); false-alarm records persist across rearming
```
**Replacement:**
```
each restart, and each successive frozen maturity cohort of one family, spends α_r from a registered sequence (default α/[r(r+1)]); false-alarm records persist across rearming
```

**Current text (PLAN:12012, G-CLM-07†):**
```
keeps drift power (0.995400 at 0.40) and separates operational fast-failure alerts.
```
**Replacement:**
```
keeps drift power (0.995400 at 0.40) and separates operational fast-failure alerts; successive cohorts spend α_r (k ≥ 29, 31, 32 at r = 1–3) and full-α reuse per cohort fails (PD-497; R7 review).
```

**Current text (PLAN:2436, OPEN-CLM-80):**
```
**Default:** ε = nominal miss rate; α_r = α/[r(r+1)]; the betting variant;
```
**Replacement:**
```
**Default:** ε = nominal miss rate; α_r = α/[r(r+1)] per fresh start or successive maturity cohort; the betting variant;
```

**Current text (PLAN:12483, OPEN-CLM-80†):**
```
α_r = α/[r(r+1)] per fresh start;
```
**Replacement:**
```
α_r = α/[r(r+1)] per fresh start or successive maturity cohort;
```

**Current text (PLAN:13843, BD-159):**
```
maturity-cohort/enrollment-order monitor respects α≤0.05 [exact Type I 0.034152 at k≥28], retains drift power 0.995400 at 0.40
```
**Replacement:**
```
maturity-cohort/enrollment-order monitor respects α≤0.05 [exact Type I 0.034152 at k≥28; successive cohorts at α_r, k≥29/31/32 for r=1–3, full-α reuse fails PD-497], retains drift power 0.995400 at 0.40
```

**New App. K row (after PD-496):**
```
| PD-497 | successive frozen maturity cohorts of one family each tested at the full α, recycling α across cohorts | §10.3 (G-CLM-07 (b); INV-CLM-81) |
```

### R7-cc_9-04 (Medium): X05's `IdentifiedSet` membership criterion is unstated

**Rationale.** G-GYM-511 (PLAN:5576), its † row (PLAN:12080) and §26.6 (PLAN:5562–5564) assert that both Prony models
"remain in `IdentifiedSet`" without saying what compatibility means for the noiseless fixture. K-STAT's decision rule
did: "Every compatible member in `IdentifiedSet` must fit the DMA data within tolerance ($\Delta E'/E' < 10^{-5}$,
$|\Delta E''| < 10^{-3}$ MPa)" (R6X_K-STAT_LOG.md:197). That text is not in the plan: `grep -c -E '1e-5|10⁻⁵'` near
§26.6 finds no X05 tolerance.

The choice decides the honest arm. I recomputed Model A against Model B on ω ∈ [0.1, 100]:
- the maximum relative ΔE′ is 3.29e-7 and the maximum |ΔE″| is 5.00e-4 MPa;
- the maximum relative ΔE″ is 2.52e-3 at ω = 0.1, where E″_A = 0.19802 and the slow mode adds 0.0005.

An implementer who applied one relative tolerance to both E′ and E″ would therefore drop Model B, and the honest arm
would fail correct partial-identification code. "Physical functional coverage holds at its nominal level across
seeded replicates" is a stochastic claim with no OC envelope, which §48.2's gate-kind rule requires (PLAN:11263–11275).

**Current text (PLAN:5576, G-GYM-511):**
```
both compatible spectra remain in `IdentifiedSet`; against the fixture's registered requirement
```
**Replacement:**
```
both compatible spectra remain in `IdentifiedSet` under the fixture's registered compatibility tolerance, which stands in for a measurement-noise model (max relative `ΔE′ < 1e-5` and max `|ΔE″| < 1e-3` MPa over the band, met at `3.29e-7` and `5.00e-4`; a relative tolerance on E″ would wrongly drop Model B, whose relative ΔE″ reaches `2.52e-3` at ω = 0.1; R7 review); against the fixture's registered requirement
```

**Current text (PLAN:5576):**
```
physical functional coverage holds at its nominal level across seeded replicates,
```
**Replacement:**
```
physical functional coverage holds at its nominal level under a registered OC envelope over independent seeded replicates (§48.2),
```

**Current text (PLAN:12080, G-GYM-511†):**
```
both spectra stay in `IdentifiedSet`;
```
**Replacement:**
```
both spectra stay in `IdentifiedSet` (registered tolerance: relative `ΔE′ < 1e-5`, `|ΔE″| < 1e-3` MPa);
```

**Current text (PLAN:12080):**
```
functional coverage holds, extrapolation status is explicit, and beats forced point-parameter mutant
```
**Replacement:**
```
functional coverage holds under a registered OC envelope, extrapolation status is explicit, and beats forced point-parameter mutant
```

**Current text (PLAN:5563–5564, §26.6):**
```
window `ω ∈ [0.1, 100]` rad/s (max relative `E′` difference `3.29e-7`, max `|ΔE″| = 5.00e-4` MPa), so both stay in
  `IdentifiedSet`.
```
**Replacement:**
```
window `ω ∈ [0.1, 100]` rad/s (max relative `E′` difference `3.29e-7`, max `|ΔE″| = 5.00e-4` MPa, inside the
  registered compatibility tolerance of `1e-5` relative on E′ and `1e-3` MPa absolute on E″), so both stay in
  `IdentifiedSet`.
```

### R7-cc_9-05 (Medium): ED-09's off-grid fixture can fail correct code

**Rationale.** The off-grid class of G-DATA-12 (PLAN:7966) gives τ* and E* but not the generator's E_∞, the grid's
alignment, or whether the NNLS is regularized. §36.2 says regularization is "chosen and frozen before fitting"
(PLAN:7895). I reproduced the K-DATA numbers (R6X_K-DATA_LOG.md:46) only with E_∞ = 1.0, on the decade-aligned grid
`τ_k = 10^(−2 + 0.25k)` s, using unweighted, unregularized NNLS with E_∞ a free nonnegative column:
- fitted E_∞ 0.97712, with modes 0.98325 at 1.0 s and 1.04619 at 1.77828 s;
- relative E′ 1.5477% and |ΔE″| 0.0261008; the best single node gives 10.59% and 0.1703;
- the results are identical for k = 0…16, 0…20 and 0…24.

The same honest fit is very sensitive to E_∞:
- E_∞ = 0 gives a maximum relative E′ error of 15.763%, which fails the ≤ 2% criterion;
- E_∞ = 2.0 gives 0.868%.

A grid offset by 0.125 decade contains τ* itself and turns the case into an on-grid one. The fixture is therefore
underdetermined in exactly the parameters that decide its verdict. A bead writer told to "invent no numbers" cannot
complete it, and one who picks E_∞ = 0 builds a gate that fails correct code (§48.2, PLAN:11260–11262).

Separately, G-DATA-12† (PLAN:11954) and BD-128 (PLAN:13722) still say fixed-grid class (i) "recovers E_i, τ_i".
G-DATA-12 itself says "recovering the generating weights … (τ_i recovery tested only on free-τ fitters)", and §36.2
says "τ_i recovery is tested only for a fitter that actually estimates τ_i" (PLAN:7906–7907). That is residue in
summaries.

Code (from `ed09.py`):
```
w = logspace(-1, 2, 61); grid = 10**(-2 + 0.25*arange(17))
A = [[1, (wτ)²/(1+(wτ)²) …]; [0, wτ/(1+(wτ)²) …]]
x = nnls(A, [E′; E″])
```

**Current text (PLAN:7966):**
```
off-grid generating mode (`τ* = 10^0.125 ≈ 1.3335 s`, `E* = 2.0` on a 4-modes/decade fixed grid, fitted unweighted on 61 log-spaced `ω ∈ [0.1, 100] rad/s`,
```
**Replacement:**
```
off-grid generating mode (`E_∞ = 1.0`, `τ* = 10^0.125 ≈ 1.3335 s`, `E* = 2.0` on the decade-aligned 4-modes/decade fixed grid `τ_k = 10^(−2 + 0.25k)` s, k = 0…16, fitted by unweighted, unregularized NNLS with `E_∞` free on 61 log-spaced `ω ∈ [0.1, 100] rad/s`,
```

**Current text (PLAN:7966):**
```
(computed 1.55% and 0.0261; every single-node fit exceeds 10.5% and 0.17)
```
**Replacement:**
```
(computed 1.55% and 0.0261, with fitted `E_∞ = 0.97712` and weights 0.98325 at 1.0 s and 1.04619 at 1.77828 s; every single-node fit exceeds 10.5% and 0.17; with a generating `E_∞ = 0` the same fit misses E′ by 15.8%, so the generator's `E_∞` is part of the fixture; R7 review)
```

**Current text (PLAN:11954, G-DATA-12†):**
```
(i) well-conditioned on-grid spectrum recovers E_i, τ_i;
```
**Replacement:**
```
(i) well-conditioned on-grid spectrum recovers the generating weights E_i at the grid's τ_i (τ_i recovery only on free-τ fitters);
```

**Current text (PLAN:13722, BD-128):**
```
(i) well-conditioned on-grid recovery of E_i, τ_i,
```
**Replacement:**
```
(i) well-conditioned on-grid recovery of the generating weights E_i at the grid's τ_i (τ_i recovery only on free-τ fitters),
```

### R7-cc_9-06 (Medium): GF-73's biased-clock fixture is not reproducible from the plan

**Rationale.** G-RUNG-66 (PLAN:3893) is the only place in the plan that prints 36.4835, 10.5601 or 3.4933 (`grep -n -E
'3\.4933|10\.5601|36\.4835'` returns line 3893 only). Three parameters that decide those values are absent.

- **The bias form.** The plan says "a 3 kT well-filling bias of compact support away from the barrier". The form is
  only in the log: 3kT·(1 − ((x + 1)/0.3)²)² on |x + 1| < 0.3 (R6X_K-SCI1_LOG.md:90).
- **The start x₀.** The MFPT is 36.48353 from x₀ = −1, 36.31536 from −0.7 and 36.52837 from −2.5. The biased values
  are 10.56006, 10.43138 and 10.66625.
- **The estimator.** 3.4933 is the left-basin equilibrium ratio Z_U/Z_{U+V_b} over [−2.5, 0] (3.493285; ×10.56006 =
  36.8893, +1.112%). Accumulating e^{βV_b} along the biased trajectory, the natural reading of "a biased trajectory's
  clock", gives a mean factor of 3.51213 and a time of 37.0883, +1.658%. That is not "within 1.1%".
- **The basin.** The equilibrium estimator also depends on the declared basin. Over [−2.5, −0.5] the factor is
  3.70239, giving 39.0975, +7.165%, which fails the 5% tolerance. Over [−2.5, 1.0] it is 1.83164, −46.98%. G-RUNG-66
  itself requires that "alternate declared basin definitions run too" (PLAN:3893), so a bead that runs the ratio over
  another declared basin can fail correct code.

Both estimators pass the declared 5%, so no verdict flips. But a bead that restates "⟨e^{βV_b}⟩ = 3.4933 … within
1.1%" as an assertion fails a correct trajectory-reweighting implementation, and a bead without V_b must invent it.
The D-ratio 10.000000 and the Kramers 10.7% reproduce.

Code (`gf73.py`; backward-Kolmogorov quadrature, reflecting at −2.5, absorbing at +1):
```
T(x₀) = ∫_{x₀}^{1} e^{βU(y)} ∫_{−2.5}^{y} e^{−βU(z)} dz dy / D
trajectory clock = ∫_{x₀}^{1} e^{βU_b(y)} ∫_{−2.5}^{y} e^{−βU_b(z)} e^{βV_b(z)} dz dy
```
I re-ran the subagent's independent script `sci/s15c.py`. It agrees: 3.51213 and 37.08827 from x₀ = −1; the basin
factors over [−2.5, 0], [−2.5, 1.0] and [−2.5, −0.5] are 3.493285, 1.831639 and 3.702393.

**Current text (PLAN:3893):**
```
has MFPT 36.4835/D (Kramers is 11% off at this barrier)
```
**Replacement:**
```
has MFPT 36.4835/D from x₀ = −1 (36.3154/D from −0.7, 36.5284/D from −2.5; Kramers is 11% off at this barrier)
```

**Current text (PLAN:3893):**
```
with a 3 kT well-filling bias of compact support away from the barrier, the biased MFPT is 10.5601,
```
**Replacement:**
```
with the 3 kT well-filling bias V_b = 3kT·(1 − ((x + 1)/0.3)²)² on |x + 1| < 0.3 and zero elsewhere (compact support away from the barrier), the biased MFPT from x₀ = −1 is 10.5601,
```

**Current text (PLAN:3893):**
```
while time recovered by ⟨e^{βV_b}⟩ = 3.4933 gives 36.889, within 1.1% and inside the fixture's declared 5% (computed, python3).
```
**Replacement:**
```
while time recovered under the fixture's declared reweighting estimator and basin lands inside its declared 5%: the left-basin equilibrium factor Z_U/Z_{U+V_b} on the declared basin [−2.5, 0], 3.4933, gives 36.889 (1.1%), and e^{βV_b} accumulated along the biased trajectory gives a mean factor 3.5121 and 37.088 (1.7%); the equilibrium factor on [−2.5, −0.5] (3.7024, 7.2%) fails, so the basin is part of the declaration (computed, python3, by quadrature of the backward-Kolmogorov solutions; R7 review).
```

### R7-cc_9-07 (Low): the §56.6 SRP M3 row omits G-RUNG-491's M3 arm from "Closes on"

**Rationale.** G-RUNG-491† phases its `UniformTSpatialSpecies` arm at "M3 (§56.6)" (PLAN:12085), and G-RUNG-491
defines that arm (PLAN:4429). The SRP M3 row's Work column names "G-RUNG-491's M3 arm (R6X review, S11)", but its
"Closes on" column lists only G-RUNG-40 and G-RUNG-41 (PLAN:13926). No other §56.6 row closes the arm:
`closers.py` lists G-RUNG-491's closers as BD-302 only, plus the M4–M5 row at PLAN:13941, which opens on "G-RUNG-491
green". The arm is fully specified and phased, so this is Low. It is still the one R6X-changed §56 row where the
lens's "cites gates … with the same phase" fails.

**Current text (PLAN:13926):**
```
| G-RUNG-40 rescored on the spatial routes; G-RUNG-41; runner-dependent measurements are `Unavailable` until the host qualifies |
```
**Replacement:**
```
| G-RUNG-40 rescored on the spatial routes; G-RUNG-41; G-RUNG-491's `UniformTSpatialSpecies` arm (R6X review, S11); runner-dependent measurements are `Unavailable` until the host qualifies |
```

### R7-cc_9-08 (Low): G-GYM-45's longitudinal arm has no phase in §50 or §56.6

**Rationale.** G-GYM-45†'s Phase column reads "M4 synthetic; M5–M6 physical" (PLAN:12062). Its own criterion phases
the X07 longitudinal arm "M5 synthetic after this gate's synthetic arm and G-GYM-44, M6 physical", and §54.7 and §54.8
carry that (PLAN:12821, 12831). §56.6 has no row naming BET-550 or the longitudinal arm: the `BET-550` grep gives 9
lines, none between 13900 and 13960. The M4–M6 row closes "G-GYM-45 (M5–M6 physical)" (PLAN:13932). The arm's M5
synthetic sequence therefore has no closing row.

**Current text (PLAN:12062):**
```
| `fchem-vv` + `fchem-gym`; custodian | M4 synthetic; M5–M6 physical |
```
**Replacement:**
```
| `fchem-vv` + `fchem-gym`; custodian | M4 synthetic; M5–M6 physical; longitudinal arm M5 synthetic, M6 physical (BET-550) |
```

**Current text (PLAN:13932):**
```
A10 physical challenges (M5–M6);
```
**Replacement:**
```
A10 physical challenges (M5–M6) and its longitudinal arm (M5 synthetic, M6 physical; BET-550; R6X review, X07);
```

**Current text (PLAN:13932):**
```
G-GYM-44 (M5), G-GYM-45 (M5–M6 physical); KILL-PORT-40 |
```
**Replacement:**
```
G-GYM-44 (M5), G-GYM-45 (M5–M6 physical; longitudinal arm M5 synthetic, M6 physical, BET-550); KILL-PORT-40 |
```

### R7-cc_9-09 (Low): CG0-06's ensemble pair is printed too coarsely and its shift claim needs the cancelling form

**Rationale.** I recomputed the ideal-gas pair A ⇌ 2B (50 mol, 298.15 K, K_p = 1) at the exact steps 0.99→0.995·ξ_eq
(fixed V) and 1.01→1.005·ξ_eq (fixed p):
- **Exact steps.** ΔA −4.28993 and ΔG 218.47075; ΔG −5.18667 and ΔA 271.96915. These match the plan (PLAN:11320) to
  rounding.
- **Printed 5-decimal ξ.** These give ΔA −4.28985, ΔG 218.46922, ΔG −5.18698 and ΔA 271.98520. The fixed-p ΔA is off
  by 0.016 J.

No tolerance is attached, so no verdict changes, but a bead asserting the printed ΔA from the printed ξ fails.

The "+1e12 J constant" claim holds only where Φ is formed in a form that cancels the constant algebraically. In the
fixed-V case the tolerance is τ_abs + τ_rel·RT·Σn = 1.69e-7 J, while the binary64 spacing at 1e12 is 1.22e-4 J
(`numpy.spacing(1e12)`). Subtracting shifted totals can therefore turn an honest near-zero step into an "increase".
(c) already prescribes the relative form (PLAN:11320, "with Φ evaluated relative to a reference state …"), so this
is a clarification. The subagent raised it; I confirmed the arithmetic.

**Current text (PLAN:11320):**
```
at fixed V = 1 m³ a step ξ = 17.79241 → 17.88227 mol (ξ_eq = 17.97213)
```
**Replacement:**
```
at fixed V = 1 m³ a step ξ = 0.99·ξ_eq → 0.995·ξ_eq (17.79241 → 17.88227 mol; ξ_eq = 17.97213, the root of 4ξ²·RT/(V·p°) = 50 − ξ)
```

**Current text (PLAN:11320):**
```
at fixed p = 1 bar a step ξ = 22.58429 → 22.47248 mol (ξ_eq = 22.36068)
```
**Replacement:**
```
at fixed p = 1 bar a step ξ = 1.01·ξ_eq → 1.005·ξ_eq (22.58429 → 22.47248 mol; ξ_eq = √500 = 22.36068)
```

**Current text (PLAN:11320):**
```
and every verdict is unchanged after a +1e12 J constant and a conserved-element shift | M2 |
```
**Replacement:**
```
and every verdict is unchanged after a +1e12 J constant and a conserved-element shift, Φ being formed in the relative form so the constant cancels before rounding (subtracting shifted binary64 totals carries a 1.2e-4 J spacing at 1e12 J, above the 1.7e-7 J tolerance; R7 review) | M2 |
```

### R7-cc_9-10 (Low): S01's PD-410 bound depends on an unregistered sampler

**Rationale.** G-RUNG-50 (PLAN:3361) says PD-410's μ "misses the finite-difference derivative by at least 1.5e-2
relative on the random states". PD-410 omits Π·v₁ from μ, so its relative miss at a state is exactly |Π|·v₁/|μ|,
which tends to 0 as Π does. The minimum over 200 states is therefore a property of the state distribution, and the
plan does not register one. Neither does the log (R6X_K-SCI1_LOG.md:36–37: "200 random independent (F, C, Π, χ,
ν_e)", minimum 1.54e-2).

The subagent's sampler (`sci/s01fd.py`: F = I + 0.3·N, C = 10^U(1,5), Π ~ U(±2 MPa), χ ~ U(0, 1.2), ν_e ~ U(10, 1000);
I re-ran it) gives honest maxima of 1.40e-11 (μ) and 4.87e-11 (s), with a PD-410 minimum of 5.37e-5. That still fails
1e-8, so PD-410's verdict holds. The "≥ 1.5e-2" figure is [U] without K-SCI1's sampler.

**Current text (PLAN:3361):**
```
its μ misses the finite-difference derivative by at least 1.5e-2 relative on the random states,
```
**Replacement:**
```
its μ misses the finite-difference derivative by |Π|·v₁/|μ| relative at each state, ≥ 1.54e-2 on the R6X sampler, whose ranges for F, C, Π, χ and ν_e the fixture registers (a sampler admitting Π near 0 lowers the minimum, e.g. to 5.4e-5 with Π uniform on ±2 MPa, which still fails 1e-8; R7 review),
```

### R7-cc_9-11 (Low, pre-existing): twelve §50 rows carry a section reference as their phase

**Rationale.** The lens asks whether cited gates have "the same phase". For twelve gates the §50 Phase column holds a
section reference, so that is undecidable:

| Gate | Phase column | Bead(s) and phase |
|---|---|---|
| G-DATA-05 | §32.10 | BD-181 (Week 1), BD-127 (M1) |
| G-DATA-07 | §32.10 | BD-079 (M1), BD-148 (M2) |
| G-DATA-09 | §34 | BD-125 (M1) |
| G-DATA-10 | §35 | BD-167 (M2) |
| G-DATA-11 | §35 | BD-167 (M2) |
| G-DATA-12 | §36 | BD-128 (M1) |
| G-DATA-13 | §36 | BD-126 (M1), BD-165 and BD-191 (M2) |
| G-DATA-14 | §34 | BD-121 (M1) |
| G-DATA-15 | §31 | BD-041 (M0) |
| G-DATA-16 | §32.10 | BD-127 (M1) |
| G-ID-05 | §30 | BD-043 (M0) |
| G-ID-06 | §30 | BD-045 (M0) |

The bead phases come from a §56.2–§56.5 scan (`closers.py`-style). The rows are unchanged since R6 (PLAN_R6.md:10567
and 10572 show the same placeholders). G-DATA-12's row was rewritten in R6X (ED-09), but its Owner and Phase cells
stayed "§36 | §36" (PLAN:11954). I give the exact edit for that row only. The others take the earliest closing bead's
phase in the same way; I name no owners, because the plan does not give them.

**Current text (PLAN:11954):**
```
| G-DATA-12† | Analysis planted-truth suite (§36; R6X review, ED-09) | §36 | §36 |
```
**Replacement:**
```
| G-DATA-12† | Analysis planted-truth suite (§36; R6X review, ED-09) | §36 | M1 (BD-128) |
```

## 5. Gate and phase cross-check (the lens's second half)

Method:
- **Register.** `gates.py` parses every `| G-…` row of §50.1–§50.4 into id → phase (column 4; column 2 for G-WEDGE).
  It adds the §48 CG gates as `G-VV-CGn-nn` and the gates defined inline (`**G-…**` or a first table cell).
- **R6X-changed rows.** It takes every §54 and §56 table row absent verbatim from PLAN_R6.md.
- **Comparison.** For each such row it extracts every gate id and compares the gate's phase set with the row's: the
  section phase for §56.2–§56.5 and §54.2–§54.8, and the row's own Phase cell for §56.6.
- **Reverse direction.** `closers.py` lists, for each of the 12 gates new in R6X and the 60 changed §50 rows, the
  beads and §56.6 rows that close or open on it.

Results:
- **Existence.** Every gate id cited in an R6X-changed §54 row (16 rows: PLAN:12727–13153) or §56 row exists in §50
  or §48. There are zero `MISSING`.
- **Earlier-gate citations.** Every phase flag where a later row cites an earlier gate is an entry condition or an
  earlier arm, and these are sound. Examples:
  - the §56.6 M3–M4 rows opening on G-ID-01 (Commit 1), G-DATA-93 (M0) and G-SUB-103 (from M0) (PLAN:13953–13954);
  - BD-110 citing G-WK-00 (Week 1).
- **Later-gate citations by earlier beads.** All three are explicitly future-scoped:
  - BD-004 (PLAN:13493) "FD-06 sits behind G-GYM-08": a pin note;
  - BD-068 (PLAN:13606) "from M1 the G-GYM-15 passport audit (BD-100)";
  - BD-600 (PLAN:13527) G-WEDGE-03 and G-WEDGE-05: planted drift fixtures, not exit gates.
- **§54.7 acceptance.** It cites G-DUR-80 (e) with its own "M2, BD-504" (PLAN:12817), which is sound.
- **New gates.**
  - G-DUR-510 is closed by BD-147 (M2), and G-GYM-82 by BD-506 (M2, by title).
  - G-CLM-07 is closed by BD-159 (M2, by title).
  - G-GYM-510, -511 and -530…533 are closed by §56.6 M3 and M3–M4 rows in their stated phases.
  - G-RUNG-492 and -495 and G-GYM-494 are closed by M4–M5 rows, and G-DUR-493 by the M3–M5 row.
  - Their inline phase text matches §50: G-GYM-530/531/532/533 at PLAN:4992, 4780, 6362 and 8353; G-RUNG-492 at
    PLAN:3572; G-RUNG-495 at PLAN:4430; G-GYM-511 at PLAN:5576.
- **Exceptions.** There are two closing-column omissions, R7-cc_9-07 and -08, and the twelve undecidable placeholder
  phases of R7-cc_9-11.

## Appendix A. Residue sweep

All greps are `grep -c -E '<pattern>' COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Line lists come from
`grep -n`.

| # | Pattern | Hits | Lines | Disposition |
|---|---|---|---|---|
| 1 | `marginals alone` | 8 | 1969, 2003, 6290, 12032, 13821, 15539, 16585, 16902 | Every site of the ED-12 rule. -01 edits 1969, 2003, 12032, 13821, 15539, 16902 and 6290. 16585 (PD-434) stays true as worded. |
| 2 | `absorbing: true\|absorbing flag\|whether failure is absorbing` | 3 | 1965, 2003, 15539 | The flag is declared but never tested. -01 adds the rule and arm (e). |
| 3 | `CompatibleWithRegisteredTolerances` | 4 | 2158, 2164, 2434, 13843 | None is a positive fixture. -02 adds one in 2434, 12012 and 13843. |
| 4 | `maturity[- ]cohort` | 5 | 2196, 2205, 2434, 12012, 13843 | All single-cohort. -03 adds cohort spending at 2206, 2434, 12012 and 13843. |
| 5 | `k ≥ 28\|k≥28` | 4 | 2205, 2434, 12012, 13843 | Correct for one cohort. -03 qualifies it. |
| 6 | `α_r\|α/\[r\(r\+1\)\]` | 6 | 2208, 2209, 2399, 2435, 2436, 12483 | Restart-only wording. -03 extends 2435, 2436 and 12483. 2208/2209 (§10.3) and 2399 (AN rearm) stay. |
| 7 | `IdentifiedSet` | 16 | 663 … 13856 | Only 5563, 5576 and 12080 carry the X05 membership claim. -04 edits those; the others are generic uses. |
| 8 | `3\.29e-7` | 3 | 5563, 5576, 12080 | -04 adds the tolerance beside each. |
| 9 | `10\^0\.125\|1\.3335` | 1 | 7966 | The only off-grid site. -05 edits it. |
| 10 | `E_i, τ_i` | 3 | 7906, 11954, 13722 | 7906 (§36.2) is correct ("tested only on fixtures with an explicit identifiable parameterization"). -05 edits 11954 and 13722. |
| 11 | `3\.4933\|10\.5601\|36\.4835` | 1 | 3893 | The only GF-73 site. -06 edits it. |
| 12 | `G-RUNG-491` | 13 | 4161 … 15779 | 13926's Closes column lacks the M3 arm (-07). 4292, 4430 and 13941 ("G-RUNG-491 green") read as all arms and stay. |
| 13 | `BET-550` | 9 | 660 … 16610 | None in §56.6 (13900–13960). -08 adds it to 13932 and the 12062 phase. |
| 14 | `17\.79241\|22\.58429` | 1 | 11320 | -09 adds the exact fractions. |
| 15 | `1\.5e-2` | 1 | 3361 | -10 edits it. |
| 16 | `FCHEM-DUR-PATH-LAW-UNDECLARED` | 7 | 1969, 2003, 2004, 12032, 13821, 16585, 16902 | The code is reused for the absorbing conflict, with its meaning extended at 16902 and 6290. No new code is needed. |
| 17 | `PD-49[5-9]` | 0 | — | The new IDs PD-495, PD-496 and PD-497 are free. PD-498 and PD-499 are unused. |
| 18 | `[A-Z]-64[0-9]\b` | 0 | — | The numeric block 640–649 is unused, and this review needs none of it. |
| 19 | §50 rows whose Phase cell is a `§` reference (`gates.py` register) | 12 | see -11 | Pre-existing. -11 gives G-DATA-12's edit and lists the rest. |
| 20 | `grep -c '\| §3[0-9] \| §3[0-9] \|'` in PLAN_R6.md and PLAN | 4, 4 | — | The placeholder is unchanged since R6, so it is pre-existing. |

## 6. Checked and sound

Each item below reproduces from my own code unless marked. "Plan" gives the line where the value appears.

**K-STAT (Gemini; ED-02 to ED-22, X02, X05).**
- **ED-10** (PLAN:2116–2118). Direct log scoring on Y gives 2.57023 vs 5.91894; the pushforward gives 2.57023 vs
  2.65432.
- **ED-02** (PLAN:2139–2143).
  - Population scores 0.25 and 0.361111; normalized capped 0.25 and 0.138889 (tilted 1/6); unnormalized 0.15 and
    0.083333.
  - Mass 0.6; bounds [0.15, 0.55] and [0.083333, 0.483333].
  - EP-13 world: complete-case 0.0911/0.1305, population 0.25/0.21, bounds [0.0700, 0.2780].
- **ED-11** (PLAN:2162, 2434).
  - The n = 2 CP lower bound is 0.158114; 80% width 7.6893 vs 2.5631; coverage 0.999879; wrong-tail 95% coverage
    0.806399.
  - The §10.3 mixture bound is 0.25 at n = 3.
- **ED-03** (PLAN:2203–2206).
  - P(K ≥ 9) = 0.9991446; Type I at k ≥ 28 = 0.0341516, where k = 28 is the smallest k with tail ≤ 0.05 (k = 27 gives
    0.0558); power 0.9953996.
  - 1.4⁹ = 20.66 > 20 and 1.4⁸ = 14.76, so there is no alarm before the ninth miss.
- **ED-12** (PLAN:1975). Crossing probabilities 0.10, 0.19 and 0.20, Fréchet [0.10, 0.20].
- **ED-05** (PLAN:5253–5255).
  - SE 2.01094, and 2.00110 at m = 60; naive 0.48819; F 0.20950; T×F 0.41899.
  - df 18 = 24 coupon means − 4 chamber blocks − 1 (F) − 1 (T×F), so the consolidator's 16 → 18 is right.
- **ED-22** (PLAN:5260–5261, 5278). z-power 0.3230 and 0.9184; t-power 0.2951 and 0.8464. The consolidator's
  known-variance note is right.
- **ED-17** (PLAN:5546). θ̂ = 3.63636.
- **ED-18/ED-19** (PLAN:5769, 5777–5778, 5897).
  - LLR/KL 1.5/4.5, 2.0/6.0 and 3.0/9.0.
  - The confusion edges are (0, 1) and (1, 2) only.
  - EP-22 Bayes errors 0.450, 0.401, 174 and 0.00135 (PLAN:5786).
- **ED-20** (PLAN:1308). n_eff 20, 1.905, 1.105 and 1.0; E[max] 1.86748 (M = 20) and 3.85162 (M = 10,000).
- **ED-04** (PLAN:5864). The 50/49/39/−1 net-VOI fixture.
- **X05** (PLAN:5563–5564). Max relative E′ 3.29e-7 and max |ΔE″| 5.0e-4; E(10) 1.50009/1.49959; E(2e4) 1.5/1.06767.
  The membership criterion is R7-cc_9-04.

**K-DATA (ED-01, 07, 08, 09, 13–16, 23, 24, X06, X08).**
- **ED-01** (PLAN:7007). Interval B&B bounds 1/2, 3/8, 9/32 and 129/512 at n = 2/4/16/256, plus the foam rational
  bounds.
- **ED-07** (PLAN:7674). 1002.27; SDs 0.20000/0.24993; naive 0.21208/0.22910.
- **ED-09.**
  - On-grid maximum error 1.55e-15 (plan "1.6e-15"); duplicate-τ difference 4.44e-16.
  - Off-grid values as in R7-cc_9-05, conditional on E_∞ = 1.0 (PLAN:7966).
- **ED-23** (PLAN:4986–4987). The 10.000 g closure.
- **ED-24** (PLAN:4775–4776).
  - Φ(−5) = 2.87e-7 and Φ(−4) = 3.17e-5; net VOI 46.0000/43.9968.
  - Lag shift (10/60)·12 = 2.0 K and (2/60)·12 = 0.4 K, Δ 1.6 K.
- **X06.** 4/20/30.
- **GF-82** (PLAN:8623). 60 and 97.5 kJ/m².

**K-GOV (Claude; R01–R06, ED-21).** These are a second check; agy_1 and agy_2 are the independent check.
- **R04** (PLAN:11593–11597).
  - P(K > 11) = 0.0052080443 and P(K > 5) = 0.3840378682; detection 0.8193 (K > 11) and 0.7362 (K > 12).
  - 1,000 seeds at K ≤ 18 give 0.006905 and 0.98807. K ≤ 18 is the smallest threshold meeting ≤ 0.01; K ≤ 17 gives
    0.0138.
- **BD-505** (PLAN:13666). 0.994792, 0.001144 and 0.1807; ≥ 170 of 200 at 0.9 gives 0.9905.
- **§54.0 rule 7 / ED-21** (PLAN:12698).
  - se 0.178174; power 0.801301; z 1.1225; CIs [−0.149, 0.549] and [−0.449, 0.249].
  - Fire probabilities 0.001026, 0.025 and 0.391. The 0.391 at δ = 0 is the intended equivalence-margin behaviour, not
    a defect.

**K-ENG (Codex; R07, E01–E20).**
- **E03** (PLAN:9754–9756). (2 running + 8 queued + 8 waiting) × 64 KiB = 1,152 KiB.
- **E15** (PLAN:10859–10860).
  - The interval union of `[0,4), [2,6), [3,4), [6,9), [15,17), [8,8)` is 11 s.
  - Sum-of-walls 14; dropped-last 9; with the `[9,12)` reservation, 14 with 3 estimated.
- **E16** (PLAN:13190–13192). Exhaustive enumeration over start times 0–11:
  - A = 1 gives optimum 10 with 8 schedules (d ∈ {0, 4, 5, 6, 7}).
  - A = 2 gives optimum 9 with 21 schedules (d ∈ {4, 5, 6}), and the prior 10-unit plans stay feasible.
  - "A nine-unit optimum may delay d" is exact, since a prior incumbent with d = 0 exists.
- **E18** (R6X_K-ENG_LOG.md:93). 504 − 1 = 503 owner-hours.
- **E19** (PLAN:8382). JVP 2·1 + 3·2 = 8; ⟨4·(2,3), (1,2)⟩ = 32 = 4·8. Centered differences on a linear map are exact
  at h = 2⁻³, 2⁻⁶ and 2⁻⁹.
- **E20** (R6X_K-ENG_LOG.md:95). 40 + 20 = 60 spent, leaving 60 of 120.

**K-SCI1/K-SCI2 (Claude; S01–S20, X01, X03, X04).** These are a second check, computed by the cc_9 subagent in `sci/`.
I re-ran `s01s02.py` and `s01fd.py` and independently recomputed GF-73 (`gf73.py`) and the CG0-06 ensemble pair.
- **S01 GF-50** (PLAN:3323–3361, 14691–14698).
  - Free J 6.442265/3.746813 and constrained J 3.027930/2.194021; s₁ −2.01030/−3.75436 MPa.
  - Π 0.09406/0.37108/0.66392/1.71118 MPa; PD-410 bath misses 0.00382/0.01508/0.02698/0.06953.
  - Honest Richardson FD 1.4e-11 (μ) and 4.9e-11 (s), against 1e-8.
- **S02 GF-70** (PLAN:2655, 2733). G₀ 0.246108; G₁₂ = G₃₁ = 0.081279; G₁₃ 0.745198; σ₃₃ − σ₁₁ 0.663919; rotated
  G₁₃ 0.579218.
- **S03 GF-74** (PLAN:3555–3564). W, F and D triples; the monotone miss 8.16% fails 2%.
- **S05/S17/S20** (PLAN:3458–3492). 0.864665/0.393469, the medians, S_c(60), X; 0.6321/0.5713/0.3199; 0.153518 and
  0.632121.
- **S06/S07** (PLAN:11319–11320). p°/RT 40.33955; ±0.405465; ξ_eq 17.972129 and 22.360680. I recomputed these myself.
- **S11 GF-76** (PLAN:4163–4170, 4429). Means, substrate/mean ratios and the 1% threshold at Bi_m = 0.01301. The
  thermal-Bi provider misses by 0.4476.
- **S12 GF-77** (PLAN:4189–4200). 227.357485 K and 60.000 K; PD-424 −4.02 K and PD-425 172.3 K.
- **S15 GF-73.** MFPT 36.48353, D ratio 10.000000, Kramers 0.030331 vs 0.027410. These are mine; the defects are in
  R7-cc_9-06.
- **S16 CGX-03** (PLAN:11431). −1.320474/−1.375016/−1.394105, then −1.418649.
- **S18** (PLAN:8930–8936). Thiele φ/η pairs, 1/cosh φ, E_app 64.02 kJ/mol, and η = 0.9 at φ = 0.58381.
- **X03** (PLAN:6122–6123). 0.285064 and 0.104869.
- **X04** (PLAN:4430). Mean 0.38787; misses 0.2323/0.5451.

Points the subagent raised that I set aside:
- **Below Low.** S16's thermostat statistics are stochastic [U].
- **Pre-existing, not R6X.** App. E.21's "ln a = −5 gives J = 1.001012" holds at χ = 0.9 (1.001669 at χ = 0.4). The
  sentence predates R6X (`grep -c` in PLAN_R6.md gives 1) and follows the χ = 0.9 clause.

**Gate/phase cross-check.** Sound apart from -07, -08 and -11 (§5).

**Counts.** §50.0's 264 gates (186 outside G-VV) are untouched by every proposed fix: no gate is added. Only App. K
gains PD-495 to PD-497.

PASS R7 DONE planning/reviews/R7_cc_9.md
