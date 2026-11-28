# R3X second-pass audit, auditor V2

**Scope.** EP-05, EP-06, EP-07, EP-08, EP-09, EP-10, EP-15, EP-16, EP-17, EP-18, EP-19, EP-20, EP-21, EP-22 and EP-23
of `R3X_deep_review_external.md`. Integrator log: `R3X_I-EP2_INTEGRATION.md`. Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
(14,476 lines, byte-identical to `snapshots/PLAN_R3.md`); all line numbers refer to it. Read-only audit. Helper
scripts live in `$TMPDIR/V2/` (`ep06*.py`, `ep08*.py`, `ep09*.py`, `ep10.py`, `binom.py`, `holm.py`, `sweep.py`,
`counts.py`). New IDs come from the V2 block (130–139). `PD-130` was checked unused (0 hits for `PD-13[0-9]`).

**Verdict counts.** FULLY REFLECTED 5 (EP-06, EP-08, EP-10, EP-16, EP-20). RESIDUE 8 (EP-05, EP-09, EP-15, EP-18,
EP-19, EP-21, EP-22, EP-23). GAP 1 (EP-07). SUBOPTIMAL 1 (EP-17). WRONG 0. Both "applied with correction" entries
(EP-06, EP-09) have correct corrections. There are 22 findings: 1 High, 10 Medium and 11 Low.

## 1. Verdict table

| Entry | Verdict | Where it landed (§ and IDs) | Acceptance test ID(s) | Findings |
|---|---|---|---|---|
| EP-05 | RESIDUE (Low only) | §6.5 (1090), OPEN-CLM-02 (1194, 10485), §10.5 typed `ErrorControlTarget` DESIGN (1979–2007), INV-CLM-80 (2022), E.17 (12395–12398), ADR-080, refusal `ERROR-TARGET-MISMATCH` | G-CLM-80 (2023, 10057), PD-182, BD-500 | V2-18, -19, -20 |
| EP-06 | FULLY REFLECTED (correction verified) | §10.3 (1888–1914), §11.3 lifecycle (2089–2091), INV-CLM-81 (2127), OPEN-CLM-80 (2128, 10491), refusal `MONITOR-UNREGISTERED` | G-CLM-07 (2126, 10058), BD-159 | V2-16 (Low) |
| EP-07 | GAP (placement) | §25.7 `ExperimentalUnitHierarchy`, `AllocationPlan`, `ProtocolDeviation` (4340–4391), INV-GYM-80, OPEN-GYM-80, ADR-081; absent from §35.1 lab flow | G-GYM-80, PD-183, BD-501 | V2-09 |
| EP-08 | FULLY REFLECTED | CG0-06 rewritten (9467), CG2-80 `NumericalConvergence` (9509), §48.16 "Wrong proposition" (9709) | G-VV-CG0-06, G-VV-CG2-80, PD-01, PD-26†, BD-144 | V2-17 (Low) |
| EP-09 | RESIDUE (correction verified) | CG0-10 causality (9471), CG0-80 passivity (9472), §28.3 detector row (4919), App. K PD-19/PD-180 | G-VV-CG0-10, G-VV-CG0-80, PD-19 (retargeted), PD-180, BD-145, BD-101 | V2-08, -13, -14, -15 |
| EP-10 | FULLY REFLECTED | CG3-10 normalized-response rule with lost-tail bound (9527), `FCHEM-PROT-TAIL-UNBOUNDED` (5143, 14386) | G-VV-CG3-10, PD-181, BD-089 | — |
| EP-15 | RESIDUE | GR-2 (1044), §12.5 items 2 and 2b (2354–2373), §25.5 `UtilityComparison`, §51.0 value-kills DESIGN (10198–10201), ADR-082 | G-RUNG-06 arms (a)–(c) (2400), PD-184, BD-117 | V2-01 (High), V2-02 |
| EP-16 | FULLY REFLECTED | §26.5 `CampaignState` and policies (4532–4577), §22 table (3812), KILL-GYM-05, ADR-081 | G-GYM-81 (4824–4829, 10048), BD-503 | — |
| EP-17 | SUBOPTIMAL | §27.4 decision-focused VOI (4802–4822), §26.5 stopping (4558, 4573–4577), §0/§2 TARGET (932–935) | G-GYM-08 (10046), PD-186, BD-162 | V2-10 |
| EP-18 | RESIDUE | §9.1 conditional prognosis (1583–1594), §9.7 `ConditionalPrognosis` (1763–1773), INV-DUR-01/-02/-80, OPEN-DUR-80, §49.3 rule 14, ADR-082 | G-DUR-80, BD-504 | V2-06, V2-07 |
| EP-19 | RESIDUE | §9.6 computed count, horizon rule and table (1701–1742), INV-DUR-05 (1783), §9.0 DUR4 row (1573), §49.1 `dur_rung`, ADR-017 (12901), OPEN-OWN-08 consequence (10541) | G-DUR-04 parameterized arms (1788), BD-147 | V2-03, -04, -05 |
| EP-20 | FULLY REFLECTED | §48.2 `GateKind` (9410–9452), CG3-09 (9526), CG5-05 (9555), CGR-80 (9598), §48.16 rows (9709–9710), §49.3 rule 7, G-GYM-03 (4929–4932, 10041), G-DUR-02 (1786) | G-VV-CGR-80, PD-185, PD-185b, BD-505 | — |
| EP-21 | RESIDUE | §7.6 `EvidenceActionPlan` (1331–1357), INV-CLM-12 (1371), §11.2 head column (2067–2070), §26.5 (4573–4577), §29.4, §49.1 `claim_form`, §49.3 rule 15 | G-CLM-06 (1374, 10056), PD-187, BD-502, BD-100 | V2-11, V2-12 |
| EP-22 | RESIDUE (Low only) | §27.4 observability DESIGN and `ObservabilityReport` (4777–4800), §9.5 (1672–1677), §11.2, §26.5 (4579–4581), `FCHEM-GYM-UNOBSERVABLE` | G-GYM-82 (4831–4836, 10049), PD-188, BD-506, BD-163 | V2-21 |
| EP-23 | RESIDUE (Low only) | §28.1 role DESIGN (4869–4879), §24.1 Foil bullet (4101–4104), INV-GYM-82 (4895), refusal `FOIL-AS-CANDIDATE` (5117) | G-GYM-83 (4896, 10050), PD-189, BD-103 | V2-22 |

### Correction re-verification (EP-06, EP-09)

- **EP-06.** The correction is right and keeps the review's intent. A single monitor's anytime guarantee holds;
  recycled full-α restarts void the global claim; spending α_r = α/[r(r+1)] restores it.
  - Code at frankensim HEAD 1db0c116: `rejects_at` compares log wealth with −ln α (`fs-eproc/src/lib.rs:140-145`), and
    `fcr_flag` is e-BH (`hardening.rs:296-304`).
  - Recomputed (python3):
    - On an all-miss stream the mixture lower bound is 0.136931 at n = 2 and exactly 0.25 at n = 3.
    - On the same stream the betting process crosses 1/α at n = 9.
    - On an all-covered stream log wealth stays 0.
    - The boundary false-alarm rate is 0.026 over 2,000 runs (the plan says 0.022, within Monte Carlo error).
    - At p = 0.35 every run demotes, with a median of 62 resolutions (the plan says 61).
  - The restart numbers are reproduced only roughly:
    - Recycled α over 10,000 runs: 0.452–0.455 for 50 starts and 0.564–0.567 for 200. The plan says 0.415 and 0.545
      from 400 runs, which is within about 1.5 standard errors.
    - Under spending: about 0.0085 for 50 starts and 0.0015 for 200. The plan says "none", an artefact of 400 runs.
  - See V2-16.
- **EP-09.** The correction is right. The review's claim that "high G′/low G″ is noncausal" is false, and the
  integrator separated causality (CG0-10) from passivity (CG0-80) correctly.
  - Recomputed under the e^{+iωt} subtracted relation, with a Cauchy principal value and an oscillatory QAWF tail:
    - PD-19 (G*·e^{iωt₀}, t₀ = τ/2) gives residuals +0.1939, +0.1098 and −0.2428 at ω = 0.3, 0.7 and 1.5. With the
      integral truncated at 5,000 rad/s they are +0.1937, +0.1096 and −0.2430.
    - PD-180 gives a KK residual of about 1e-16, while G″ reaches its minimum of −0.1067 at 13.05 rad/s.
    - The low-loss plateau has a maximum tan δ of 0.004975 and residuals of at most 4e-15.
    - The finite-band Maxwell gives −0.061, −0.063 and −0.064.
  - The log's remark that "truncation drives it to 0" for the honest Maxwell element is inaccurate. Truncating at
    5,000 rad/s leaves −1.27e-4, so the plan's 1e-10 tolerance needs analytic tails (V2-15).
  - The correction separates the two properties in only one direction (V2-14).

### Independently checked mathematics and Part VIII items that must survive (my area): all intact

Each value below was recomputed with `binom.py` (exact binomial and beta quantiles) and found unchanged in the plan.

- **§10.5 power valley (1958–1966; E.17 12388).**
  - At α = 0.05: n = 30 needs k ≥ 28, with power 0.8121788. For n = 31–36, power runs from 0.799247 down to 0.732078.
    n = 37 needs k ≥ 34, with power 0.888109.
  - At α = 0.025: n = 30 needs 29 (power 0.553542); n = 37 needs 35 (0.718311); n = 41 needs 38 (0.852595); n = 47 dips
    to 0.792644.
- **Failure counts (§9.6 1702–1706; E.23 12447–12450).**
  - One failure in 59: upper bound 0.0778979, and P[X ≤ 1] = 0.1990828.
  - Zero failures: 0.049507610 at n = 59 and 0.050339338 at n = 58.
  - A one-failure design first reaches the bound at n = 93.
  - The whole §9.6 table matches, including the planned-power sentence (0.553; 124 at 0.872; 234 at 0.809; 0.304).
- **G-GYM-07 (4687).** P[X ≥ 124] = 0.00953258 and P[X ≥ 123] = 0.01228165; a true rate of 0.0615 passes with
  probability 0.524.
- **α-spending factor (4662).** 2.569059 at request 10 and 5.1496 at request 500.
- **Small-sample bounds.** The sign test 4/4 gives 0.0625 (3664, 2759). 14/14 gives 0.807364 (12387, 12450).
- **EP-20 envelopes (9428).** P[X > 11 | 500, 0.01] = 0.0052; P[X < 170 | 200, 0.9] = 0.0095; and 0.99^1000 = 4.32e-5
  (PD-185b).
- **EP-05 (2003–2006).** PD-182 promotes 10 under e-BH and 0 under Bonferroni and Holm. The FWER and FDR figures
  0.1189 and 0.0205 also match.

## 2. Findings

### Summary

| ID | Severity | Entry | Plan line(s) | Problem |
|---|---|---|---|---|
| R3XA-V2-01 | **High** | EP-15 | 7410, 7523, 7641, 7660, 2760, 10032, 10216 | Four places still make the SR1b `Rank` permission conditional on passing KILL-RUNG-01, a utility comparison with R∅. These are the §39.4 "max permission" column, the §39.8 output example, §40.2 row 9 and §40.3 month 9. This contradicts GR-2 (Rank by ranking-risk contract) and §51.0 (a value kill never revokes a validity verdict). An implementer of the J-B claim class would follow the column. This extends R4-cc_4-04 (comparator-as-validity) with new locations. |
| R3XA-V2-02 | Medium | EP-15 | 152, 402, 582, 643, 2151, 2175, 3057–3058, 3166, 11973, 12033 | Summaries, BET-14, GOAL-04, the §12 Rule, the §12 decision table, §16 and §17.5 still define admission as "beating a cheaper null". The glossary and App. I say "every slot provider must beat" R∅. |
| R3XA-V2-03 | Medium | EP-19 | 535, 832, 6887, 7630, 7646, 7674, 10635, 10787, 10857 | "No DUR4 under a 24-month cap" survives in nine places. Only the §9.6 patch note (1713–1714) says it means the flagship claim. OPEN-OWN-08 (10541) and ADR-017 (12901) were corrected; these rows were not. |
| R3XA-V2-04 | Medium | EP-19 | 179, 672, 6320, 7178, 7557, 7614, 11897, 12081, 12390, 14039 | "≥ 59 units" is stated as the DUR4 definition in the spine, NONGOAL-01, the §34 table, refusal fixes, §40.0, the glossary, D-015, E.16 and App. K. §9.6 says no universal count exists. |
| R3XA-V2-05 | Medium | EP-19 | 6885, 10151, 10807, 10541, 13460 | The G-WEDGE-06 acceptance rows and the OPEN-OWN-08 consequence hard-code "≥ 59 independently enrolled". q_max is owner-set (OPEN-OWN-11), so at q_max = 0.10 a valid 29-unit design would be refused. |
| R3XA-V2-06 | Medium | EP-18 | 10233, 13564, 6609–6611 | The release-blocking KILL-WEDGE-05 triggers on "a multi-year service-life forecast from one accelerated test or formula" without scoping it to qualified claims or decisions. A sealed `ConditionalPrognosis` (INV-DUR-80, G-DUR-80 (b)) could fire it. §36.7 refuses extrapolation outright. |
| R3XA-V2-07 | Medium | EP-18 | 690, 756, 1568, 1572, 7539–7540, 7558, 14261, 7600, 10545, 13742, 10949, 10745, 12747 | "No claim below the lowest tested temperature" survives unqualified in §9.0's own table, anti-goal 6, NS-02, §39, the refusal-code descriptions and every OPEN-OWN-12 copy. OPEN-OWN-12's fail-closed default "No-claim" and its consequence "'service life' is still never emitted" contradict INV-DUR-01/-02 and G-DUR-80 (a) and (b), which require a 25 °C prognosis from a 110–140 °C window to be expressible. |
| R3XA-V2-08 | Medium | EP-09 | 6623 | The §36 failure table names "NNLS; KK check" as the guard against negative Prony weights. KK cannot catch them: a negative-weight Prony series is causal (PD-180). The guard is the passivity check. |
| R3XA-V2-09 | Medium | EP-07 | 6424–6425 (§35.1), 4386–4387 (G-GYM-80), 11663 (BD-501) | The sealed `AllocationPlan` never reaches the lab. §35.1's sheet carries no run order, blocks or coded assignments, and ingest does not compare actual runs with the plan or record `ProtocolDeviation`s. No test checks this path. |
| R3XA-V2-10 | Medium | EP-17 | 4820–4822, 10046, 10238, 11677 | `eval.voi` stays refused until all three G-GYM-08 arms pass, including arm (a), "resolves all resolvable verdicts". A decision-optimal VOI that stops early is killed for every campaign (KILL-GYM-02), which is the every-cell coupling the review removed. BD-162's Done-when still uses the single ≤ 0.7× cost criterion. |
| R3XA-V2-11 | Medium | EP-21 | 405–406, 426, 6681–6682, 7589–7590 | Summaries still promise one deciding measurement: §1.3 item 3, the §1.4 pitch ("cheapest test that would settle"), J-B in §36 and §39.12. J-B is the plan's canonical multi-assay and nonidentifiable case. The consolidation fixed 3 of the 10 hits; these 4 remain. |
| R3XA-V2-12 | Low | EP-21 | 1013, 2133, 5121, 7163, 7501, 11873 | "Cheapest" and "deciding measurement" are used where the type is an `EvidenceActionPlan` with a cost range. The §38.7 column header is "Measurement that would decide it". |
| R3XA-V2-13 | Low | EP-09 | 12297 | E.8 attributes the passivity condition to the "CG0 Kramers–Kronig/Prony gate". |
| R3XA-V2-14 | Low | EP-09 | 9471; App. K after 14175 | The separation is shown in one direction only. PD-180 is causal and active, and PD-19 is noncausal and active. No passive but noncausal fixture shows CG0-10 failing while CG0-80 passes. |
| R3XA-V2-15 | Low | EP-09 | 9471 | CG0-10's 1e-10 tolerance has no declared quadrature. A numerically truncated integral fails an honest Maxwell element (−1.27e-4 at a 5,000 rad/s cutoff). |
| R3XA-V2-16 | Low | EP-06 | 1909–1913 | The restart figures come from 400 runs, and "against none under the spending sequence" is a sampling artefact (about 0.009 and 0.002 at 10,000 runs). |
| R3XA-V2-17 | Low | EP-08 | 9467 | CG0-06's planted cell reports the unnormalized σ_ss/R (1.72e-2), while criterion (b) tests σ_ss/(R·Σ(r_f + r_r)). |
| R3XA-V2-18 | Low | EP-05 | 1994–1995 | §10.5 allows `Fdr` "only for exploratory discovery lists", but §10.3 (1912–1913) uses FDR via `fcr_flag` for monitor families. |
| R3XA-V2-19 | Low | EP-05 | 11671 | BD-500's property test is garbled: "subsets of e-BH's … only where the target allows it". The subset relation always holds (proof and 200,000 random vectors, no violation); only the target typing is conditional. |
| R3XA-V2-20 | Low | EP-05 | 9870–9871, 9877–9878 (§49.3 rules 11 and 14) | The registry checker never verifies that an ER-V or DUR4 receipt's `ErrorControlTarget` is `Fwer` or `PerClaim`. This is a type-level protection enforced only at admission. |
| R3XA-V2-21 | Low | EP-22 | 10043, 4583–4584 | The G-GYM-05 register row says "VOI picks the discriminating pair", which contradicts both the ladder-default rule and BD-163. Neither the row nor the §26.5 gate sentence says the pair comes from the observability report. |
| R3XA-V2-22 | Low | EP-23 | 815, 7126–7127, 11916 | NS-07 says "offering a foil as a candidate"; §38.5 adds a clause automatically when a foil passes; the glossary defines "Foil material" with no role semantics. |

Every "Old" block below was checked to occur exactly once in the plan (script `$TMPDIR/V2/uniq.py`). Multi-line
blocks keep the plan's line breaks.

### R3XA-V2-01 [High] EP-15: `Rank` must not wait on the K1 utility kill

KILL-RUNG-01 is a value kill (§51.0, 10198–10201). It stops rung investment, and its own fallback keeps "rungs stay
Prior/Rank tooling" (10216). §39.4's "max permission" column, the §39.8 example and §40 still make it the gate for
`Rank`. The acceptance test already exists: G-RUNG-06 arm (c), "a provider that ties the null but meets its contract
keeps its permission". The new text names it for the K1 scope.

Edit 1 (line 7410, §39.4 row 2):
```text
SeedPrior, Rank after KILL-RUNG-01 passes · ER-E0; stays Estimated (D-005)
```
New:
```text
SeedPrior, Rank under GR-2's ranking-risk contract (KILL-RUNG-01 is a utility kill on rung investment, never on this permission; §51.0; R3X review, EP-15) · ER-E0; stays Estimated (D-005)
```
Edit 2 (line 7523, §39.8 output example):
```text
    Rank   w_sol(F) against w_sol(G), same family (rung-network; Prior until KILL-RUNG-01 passes)
```
New:
```text
    Rank   w_sol(F) against w_sol(G), same family (rung-network; Prior until its GR-2 ranking record passes)
```
Edit 3 (line 7641, §40.2 row 9):
```text
| 9 | Network ranking Rank only if KILL-RUNG-01 passes as a frozen paired test against R∅ and NULL-R |
```
New:
```text
| 9 | Network ranking Rank only under GR-2's ranking-risk contract (G-RUNG-06); KILL-RUNG-01, a frozen paired `UtilityComparison` against R∅ and NULL-R, decides further rung investment, not this permission (§51.0; R3X review, EP-15) |
```
Edit 4 (line 7660, §40.3 month 9):
```text
Pass: Rank. Fail (`MEASURED-MISS`): rungs stay tooling.
```
New:
```text
Pass: rung investment continues on the measured edge. Fail (`MEASURED-MISS`): rungs stay Prior/Rank tooling with no further investment, and a Rank earned under GR-2 stands (§51.0; R3X review, EP-15).
```
Edit 5 (line 2760, §15.4 "Reading"):
```text
a completed powered test that misses the admission criterion is `MeasuredMiss` for that slot use;
```
New:
```text
a completed powered test that misses its registered utility criterion is `MeasuredMiss` for K1, which stops rung investment and revokes no permission earned under §12.5 item 2 (§51.0; R3X review, EP-15);
```
Edit 6 (line 10032, G-RUNG-13):
```text
SR1b/SR2 outputs show §12.5's material paired predictive edge over R∅
```
New:
```text
SR1b/SR2 outputs show a material paired predictive edge over R∅ in the §12.5 item 2b `UtilityComparison` (a K1 `MeasuredMiss` leaves any GR-2 `RankGrant` on that scope unchanged: G-RUNG-06 arm (c); §51.0)
```
Edit 7 (line 10216, KILL-RUNG-01):
```text
on the frozen paired test (G-RUNG-13; §12.5), with NULL-R compared under §25.5;
```
New:
```text
on the frozen paired test (G-RUNG-13; the §12.5 item 2b `UtilityComparison`), with NULL-R compared under §25.5;
```

### R3XA-V2-02 [Medium] EP-15: admission is still "beating a cheaper null" in summaries and definitions

Edit 1 (lines 150–152, spine item 2):
```text
   designed and on the roadmap. Molecular rungs are **gated campaign lanes**, not dropped; each earns authority per
   parameter slot against a cheaper null (ADR-015; §1.5, §12).
```
New:
```text
   designed and on the roadmap. Molecular rungs are **gated campaign lanes**, not dropped; each earns authority per
   parameter slot under its use's risk contract, with a mandatory utility comparison against the cheaper nulls printed
   beside it (ADR-015, ADR-082; §1.5, §12.5).
```
Edit 2 (line 402, §1.3):
```text
   and composite, continuum); each molecular rung earns authority per parameter slot, against a cheaper null.
```
New:
```text
   and composite, continuum); each molecular rung earns authority per parameter slot under its use's risk contract,
   with its utility over the cheaper nulls reported beside it (§12.5).
```
Edit 3 (line 582, BET-14):
```text
at least one SR3 or SRM slot passes per-slot admission, beating its cheaper null on a frozen paired test.
```
New:
```text
at least one SR3 or SRM slot passes per-slot admission (§12.5: validity under its use's risk contract) and shows a material gain over its cheaper null in the mandatory `UtilityComparison`, both on frozen designs (R3X review, EP-15).
```
Edit 4 (line 643, GOAL-04):
```text
a cost estimate and per-slot admission against a cheaper null.
```
New:
```text
a cost estimate, per-slot admission under its use's risk contract and a mandatory `UtilityComparison` against the cheaper nulls (§12.5).
```
Edit 5 (lines 2151–2152, §12 Rule):
```text
authority, **per parameter slot**, by beating a cheaper null on a frozen paired test. SR3 and SRM are designed in full
below and built as gated campaign lanes (ADR-015): on the roadmap, not dropped.
```
New:
```text
authority, **per parameter slot**, by meeting the use's registered risk contract on a frozen design, with a mandatory
`UtilityComparison` against the cheaper nulls printed beside it (§12.5; R3X review, EP-15). SR3 and SRM are designed in
full below and built as gated campaign lanes (ADR-015): on the roadmap, not dropped.
```
Edit 6 (line 2175, §12 decision table):
```text
| **DESIGN.** Admission | Per slot, by a frozen paired test against the strongest cheaper null; no universal n | DR-X3-11; D-004 |
```
New:
```text
| **DESIGN.** Admission | Per slot, by the use's risk contract on a frozen design; the mandatory `UtilityComparison` against the strongest cheaper null is printed beside it and drives portfolio allocation, never validity; no universal n | DR-X3-11; D-004; R3X review, EP-15 |
```
Edit 7 (lines 3057–3058, §16 tack permission; rewrap the rest of line 3058 at about 118 characters):
```text
- **Permission.** Outputs are `Estimated` diagnostics. Use beyond that needs per-slot admission (G-RUNG-06) against
  the cheaper nulls, which include
```
New:
```text
- **Permission.** Outputs are `Estimated` diagnostics. Use beyond that needs per-slot admission (G-RUNG-06), with its
  mandatory `UtilityComparison` against the cheaper nulls, which include
```
Edit 8 (line 3166, §17.5 header):
```text
| Slot | MD product | Ceiling | Cheaper null it must beat | Limits |
```
New:
```text
| Slot | MD product | Ceiling | Cheaper null in its `UtilityComparison` (§12.5) | Limits |
```
Edit 9 (line 11973, glossary R∅):
```text
every slot provider must beat it (H-B2-A residue).
```
New:
```text
every slot provider is compared with it in a mandatory `UtilityComparison` (§12.5 item 2b), which drives portfolio allocation, not validity (H-B2-A residue; R3X review, EP-15).
```
Edit 10 (line 12033, App. I H-B2-A):
```text
R∅: every slot provider must beat it (§12.5) |
```
New:
```text
R∅: every slot provider is compared with it in the mandatory `UtilityComparison` (§12.5 item 2b; R3X review, EP-15) |
```

### R3XA-V2-03 [Medium] EP-19: "no DUR4 under a 24-month cap" should mean the 36-month flagship claim

Edit 1 (line 535, §2 milestone row):
```text
the earliest DUR4 claim at the stated horizon on ≥59 units (DR-X1-8; D-015). Under a 24-month cap, no DUR4 claim (OPEN-OWN-08). |
```
New:
```text
the earliest DUR4 claim at the stated horizon on the frozen design's computed count (59 in the zero-failure q_max = α = 0.05 case; DR-X1-8; D-015). Under a 24-month cap, no 36-month DUR4 claim; a shorter registered horizon whose cohort was enrolled and fully ascertained in time can still qualify (§9.6; OPEN-OWN-08; R3X review, EP-19). |
```
Edit 2 (line 832, NS-03 TARGETs):
```text
scored in M5; the earliest DUR4 claim in M6 on ≥59 units through the full horizon, none under a 24-month cap.
```
New:
```text
scored in M5; the earliest 36-month DUR4 claim in M6 on the design's computed count through the full horizon (59 in
the zero-failure q_max = α = 0.05 case), none at that horizon under a 24-month cap, where a shorter fully ascertained
horizon can still qualify (§9.6; R3X review, EP-19).
```
Edit 3 (line 6887, §37.5):
```text
G-WEDGE-05 and G-WEDGE-06 do not exist and no DUR4 claim is made | — | OPEN-OWN-08 |
```
New:
```text
G-WEDGE-05 and G-WEDGE-06 do not exist and no 36-month DUR4 claim is made; a DUR4 claim at a shorter registered horizon whose cohort was enrolled and fully ascertained in time still qualifies (§9.6; R3X review, EP-19) | — | OPEN-OWN-08 |
```
Edit 4 (line 7630, §40.1 month 36):
```text
| 36 | DUR4 retention claim only with ≥ 59 units through the horizon and an admitted bound ≤ q_max at one frozen analysis (§9.6); otherwise the scope that passed plus `OutOfHorizon` | G-WEDGE-06 | ≥ 59 units | No DUR4 if OPEN-OWN-08 caps at 24 months |
```
New:
```text
| 36 | DUR4 retention claim only with the design's computed count of units (59 in the worked case) through the horizon and an admitted bound ≤ q_max at one frozen analysis (§9.6); otherwise the scope that passed plus `OutOfHorizon` | G-WEDGE-06 | The design's computed count | No 36-month DUR4 if OPEN-OWN-08 caps at 24 months; a shorter fully ascertained H may still qualify (§9.6) |
```
Edit 5 (line 7646, §40.2 month 36):
```text
DUR4 only with ≥ 59 units through the horizon and an admitted bound ≤ q_max at one frozen analysis (§9.6). Never a service life. | G-WEDGE-06 | ≥ 59 units | No DUR4 if OPEN-OWN-08 caps at 24 months |
```
New:
```text
DUR4 only with the design's computed count of units (59 in the worked case) through the horizon and an admitted bound ≤ q_max at one frozen analysis (§9.6). Never a service life. | G-WEDGE-06 | The design's computed count | No 36-month DUR4 if OPEN-OWN-08 caps at 24 months; a shorter fully ascertained H may still qualify (§9.6) |
```
Edit 6 (line 7674, §40.4):
```text
| OPEN-OWN-08 caps at 24 months | G-WEDGE-05/-06 removed; no DUR4 | Same |
```
New:
```text
| OPEN-OWN-08 caps at 24 months | G-WEDGE-05/-06 removed; no 36-month DUR4; a shorter fully ascertained H may qualify (§9.6) | Same |
```
Edit 7 (line 10635, §54.1 M6 row):
```text
DUR4 only on ≥ 59 units ascertained through the full horizon (§9.6); never a service life | no DUR4 if OPEN-OWN-08 caps the plan at 24 months |
```
New:
```text
DUR4 only on the design's computed count of units (59 in the worked case) ascertained through the full horizon (§9.6); never a service life | no 36-month DUR4 if OPEN-OWN-08 caps the plan at 24 months; a shorter fully ascertained H may still qualify (§9.6) |
```
Edit 8 (line 10787, §54.7 owner rulings):
```text
under a 24-month cap the plan ends at this exit, G-WEDGE-05 and -06 do not exist, and no DUR4 claim is made |
```
New:
```text
under a 24-month cap the plan ends at this exit, G-WEDGE-05 and -06 do not exist, and no 36-month DUR4 claim is made; a shorter registered horizon fully ascertained in time stays admissible (§9.6; R3X review, EP-19) |
```
Edit 9 (line 10857, §54.11):
```text
| The plan ends at G-WEDGE-04; no DUR4; M5 and M6 are removed |
```
New:
```text
| The plan ends at G-WEDGE-04; no 36-month DUR4 (a shorter fully ascertained H may qualify, §9.6); M5 and M6 are removed |
```

### R3XA-V2-04 [Medium] EP-19: "≥ 59" stated as the DUR4 definition

Lines 179–180 also carry an EP-18 residue ("nothing is claimed below"), fixed in the same edit. With this finding and
V2-03 applied, §9.6's reading rule at 1719 ("'≥ 59' elsewhere names the worked design") becomes unnecessary, but it
can stay.

Edit 1 (lines 178–180, spine item 10):
```text
10. **Durability is forecasts, comparisons, mechanism discrimination and refusals, never service life** (MR47). DUR4
    needs ≥59 units ascertained through the full horizon under §9.6; nothing is claimed below the lowest tested
    temperature (§9).
```
New:
```text
10. **Durability is forecasts, comparisons, mechanism discrimination and refusals, never service life** (MR47). DUR4
    needs the frozen design's computed count of units (59 in the zero-failure q_max = α = 0.05 case) ascertained
    through the full horizon under §9.6; nothing qualified is claimed below the lowest tested temperature, where a
    sealed, unqualified `ConditionalPrognosis` may still be expressed (§9; R3X review, EP-18, EP-19).
```
Edit 2 (line 672, NONGOAL-01):
```text
DUR4 reliability bounds are a different claim, for a stated domain and horizon, on ≥59 units observed through it (DR-X1-8). |
```
New:
```text
DUR4 reliability bounds are a different claim, for a stated domain and horizon, on the frozen design's computed count of units observed through it (59 in the zero-failure q_max = α = 0.05 case; DR-X1-8; §9.6). |
```
Edit 3 (line 6320, §34 table):
```text
DUR4 needs ≥59 units ascertained through the full horizon under §9.6 and an admitted bound ≤ q_max at one frozen analysis |
```
New:
```text
DUR4 needs the frozen design's computed count of units (59 in the zero-failure q_max = α = 0.05 case) ascertained through the full horizon under §9.6 and an admitted bound ≤ q_max at one frozen analysis |
```
Edit 4 (line 7178, §38.7 SERVICE-LIFE fix):
```text
| Real-time exposure on ≥ 59 units and an admitted bound ≤ q_max at one frozen analysis (DUR4; §9.6) |
```
New:
```text
| Real-time exposure on the design's computed count of units (59 in the worked case) and an admitted bound ≤ q_max at one frozen analysis (DUR4; §9.6) |
```
Edit 5 (line 7557, §39.10 SERVICE-LIFE fix):
```text
| ≥ 59 units through the full horizon and an admitted bound ≤ q_max at one frozen analysis (DUR4; §9.6) |
```
New:
```text
| The design's computed count of units (59 in the worked case) through the full horizon and an admitted bound ≤ q_max at one frozen analysis (DUR4; §9.6) |
```
Edit 6 (line 7614, §40.0):
```text
| Months 24–36 | DUR2/DUR3 checkpoint forecasts. DUR4 only at the horizon on ≥ 59 units. | C144; DR-X1-8 |
```
New:
```text
| Months 24–36 | DUR2/DUR3 checkpoint forecasts. DUR4 only at the horizon on the design's computed count (59 in the worked case; §9.6). | C144; DR-X1-8 |
```
Edit 7 (line 11897, glossary):
```text
(DUR4; ≥ 59 units through the horizon). |
```
New:
```text
(DUR4; the frozen design's computed count of units through the horizon, 59 in the zero-failure q_max = α = 0.05 case). |
```
Edit 8 (line 12081, D-015):
```text
The floor is the claim's stated horizon on ≥ 59 units; 36 months is one instance (§9.6; OPEN-OWN-08) |
```
New:
```text
The floor is the claim's stated horizon on the frozen design's computed count (59 in the zero-failure q_max = α = 0.05 case); 36 months is one instance (§9.6; OPEN-OWN-08; R3X review, EP-19) |
```
Edit 9 (line 12390, E.16):
```text
DUR4: ln 0.05 / ln 0.95 = 58.4 → 59 units through the horizon (DR-X1-8; D-015).
```
New:
```text
DUR4, worked case (zero failures, q_max = α = 0.05): ln 0.05 / ln 0.95 = 58.4 → 59 units through the horizon; other
designs compute their own count (§9.6 table; DR-X1-8; D-015).
```
Edit 10 (line 14039, App. K):
```text
| DUR4 | ≥ 59 independent units through the full stated horizon |
```
New:
```text
| DUR4 | The frozen design's computed count of independent units (59 in the zero-failure q_max = α = 0.05 case) through the full stated horizon |
```

### R3XA-V2-05 [Medium] EP-19: G-WEDGE-06 and OPEN-OWN-08 hard-code 59

Edit 1 (line 6885, §37.5 G-WEDGE-06):
```text
≥ 59 independently enrolled representative units, each ascertained by the frozen analysis date
```
New:
```text
the frozen design's computed count of independently enrolled representative units (59 for zero failures at q_max = α = 0.05; the §9.6 table otherwise), each ascertained by the frozen analysis date
```
Edit 2 (line 10151, §50.4 G-WEDGE-06):
```text
The earliest DUR4 claim: ≥ 59 independently enrolled units ascertained under §9.6
```
New:
```text
The earliest DUR4 claim: the frozen design's computed count of independently enrolled units (59 in the zero-failure q_max = α = 0.05 case) ascertained under §9.6
```
Edit 3 (line 10807, §54.8 acceptance):
```text
G-WEDGE-06 rows 1–2 (§37.5): ≥ 59 independently enrolled representative units ascertained
```
New:
```text
G-WEDGE-06 rows 1–2 (§37.5): the frozen design's computed count of independently enrolled representative units (59 in the zero-failure q_max = α = 0.05 case) ascertained
```
Edit 4 (line 10541, OPEN-OWN-08):
```text
A DUR4 cohort needs ≥ 59 independent representative units ascertained under a §9.6 design (DR-X1-8);
```
New:
```text
A DUR4 cohort needs the §9.6 design's computed count of independent representative units (59 for zero failures at q_max = α = 0.05; DR-X1-8);
```
Edit 5 (line 13460, App. K):
```text
| G-WEDGE-06 | The earliest DUR4 claim: ≥ 59 units ascertained under §9.6 through the full stated … |
```
New:
```text
| G-WEDGE-06 | The earliest DUR4 claim: the design's computed count of units ascertained under §9.6 through the full … |
```

### R3XA-V2-06 [Medium] EP-18: KILL-WEDGE-05 and §36.7 must target decision authority, not expression

Edit 1 (line 10233, §51.1 KILL-WEDGE-05):
```text
| KILL-WEDGE-05 | KILL-B5-05 | Any surface emits Validated without an admitted receipt, or a multi-year service-life forecast from one accelerated test or formula |
```
New:
```text
| KILL-WEDGE-05 | KILL-B5-05 | Any surface emits Validated without an admitted receipt, or emits a multi-year service-life forecast from one accelerated test or formula as a qualified claim, grant, DUR rung or service-duty decision, or renders one without its `ConditionalPrognosis` conditions (INV-DUR-80); a sealed, conditioned, unqualified `ConditionalPrognosis` does not trigger it (ADR-082; R3X review, EP-18) |
```
Edit 2 (line 13564, App. K):
```text
| KILL-WEDGE-05 | Any surface emits Validated without an admitted receipt, or a multi-year service-life … |
```
New:
```text
| KILL-WEDGE-05 | Any surface emits Validated without an admitted receipt, or a qualified multi-year service-life … |
```
Edit 3 (lines 6610–6611, §36.7):
```text
ordinal class. Fewer than 3 temperatures, extrapolation outside the measured range, or a service-life forecast from a
single accelerated test (KILL-WEDGE-05, from B5 KILL-B5-05; MR47) is refused.
```
New:
```text
ordinal class. Fewer than 3 temperatures, extrapolation outside the measured range, or a service-life forecast from a
single accelerated test (KILL-WEDGE-05, from B5 KILL-B5-05; MR47) is refused as a `MechanismDiscrimination` result or a
qualified claim; the extrapolation may still be expressed as a sealed, unqualified `ConditionalPrognosis` (§9.7;
INV-DUR-02; R3X review, EP-18).
```
Acceptance: add arm (e) to G-DUR-80 (line 1790). Old:
```text
(d) an honest one-channel world inside the window produces a narrow, identified prognosis that is still not a qualification |
```
New:
```text
(d) an honest one-channel world inside the window produces a narrow, identified prognosis that is still not a qualification; (e) emitting the arm (a) prognosis with its conditions fires neither KILL-WEDGE-05 nor `FCHEM-DUR-BELOW-TESTED-T`, while the same range printed as a bare "lasts N years" fires both (R3X review, EP-18) |
```

### R3XA-V2-07 [Medium] EP-18: "no claim below the lowest tested temperature" should mean no qualified claim

G-DUR-80 (a) projects to 25 °C from a 110–140 °C window, so it needs a below-tested-T prognosis to be expressible.
OPEN-OWN-12's fail-closed default "No-claim" would block it.

Edit 1 (line 690, anti-goal 6):
```text
6. **Lifetimes from one Arrhenius line,** or extrapolation below the lowest tested temperature (C042 default).
```
New:
```text
6. **Lifetimes from one Arrhenius line,** or extrapolation below the lowest tested temperature, offered as a qualified
   claim or a service-duty decision (C042 default); a sealed, unqualified `ConditionalPrognosis` is not this (§9.7).
```
Edit 2 (line 756, NS-02):
```text
Statements below the lowest tested temperature are refused with `FCHEM-DUR-BELOW-TESTED-T` (C042; OPEN-OWN-12).
```
New:
```text
Qualified statements below the lowest tested temperature are refused with `FCHEM-DUR-BELOW-TESTED-T` (C042;
OPEN-OWN-12); the engineer may still request a sealed `ConditionalPrognosis`, printed as conditional and not
qualified (§9.7; R3X review, EP-18).
```
Edit 3 (line 1568, §9.0):
```text
| Outputs | Forecast objects, exposure-bounded comparisons, mechanism discrimination, refusals; never "service life" | MR47; C143; R008 |
```
New:
```text
| Outputs | Forecast objects, exposure-bounded comparisons, mechanism discrimination, sealed unqualified `ConditionalPrognosis` scenarios (§9.7), refusals; never a qualified "service life" | MR47; C143; R008; R3X review, EP-18 |
```
Edit 4 (line 1572, §9.0):
```text
| Temperature | No claim below the lowest tested temperature | C042 default; OPEN-OWN-12 |
```
New:
```text
| Temperature | No qualified claim, grant or decision below the lowest tested temperature; a `ConditionalPrognosis` may express it (INV-DUR-02) | C042 default; OPEN-OWN-12; R3X review, EP-18 |
```
Edit 5 (lines 7539–7540, §39.8 FACT):
```text
Below the lowest tested
temperature the default is no claim (C042; OPEN-OWN-12).
```
New:
```text
Below the lowest tested
temperature the default is no qualified claim; a sealed `ConditionalPrognosis` stays expressible (C042; OPEN-OWN-12;
§9.7).
```
Edit 6 (line 7558, §39.10):
```text
| `FCHEM-DUR-BELOW-TESTED-T` | Extrapolation below the lowest tested temperature (C042) | Measurements at that temperature |
```
New:
```text
| `FCHEM-DUR-BELOW-TESTED-T` | A qualified claim, grant or decision from extrapolation below the lowest tested temperature (C042; a `ConditionalPrognosis` is not refused, §9.7) | Measurements at that temperature |
```
Edit 7 (line 14261, App. K):
```text
| FCHEM-DUR-BELOW-TESTED-T | Extrapolation below the lowest tested temperature (C042) |
```
New:
```text
| FCHEM-DUR-BELOW-TESTED-T | A qualified claim or decision extrapolated below the lowest tested temperature (C042) |
```
Edit 8 (line 7600, §39.13):
```text
| OPEN-OWN-12 | Extrapolation below the lowest tested temperature | No claim |
```
New:
```text
| OPEN-OWN-12 | Extrapolated forecasts below the lowest tested temperature | No qualified claim; `ConditionalPrognosis` only (§9.7) |
```
Edit 9 (line 10545, §53.2 OPEN-OWN-12 question):
```text
| OPEN-OWN-12 | Extrapolation below the lowest tested temperature: an explicit no-claim, or allowed as Estimated? (C042) |
```
New:
```text
| OPEN-OWN-12 | Extrapolated `DurabilityForecast` objects below the lowest tested temperature: an explicit no-claim, or allowed as Estimated? (C042; a sealed, unqualified `ConditionalPrognosis` is expressible under either answer, §9.7; R3X review, EP-18) |
```
Edit 10 (line 10545, default and consequence):
```text
| No-claim; regime-bounded comparisons only | Allowed → forecast objects carry `Estimated` with C142's detector-power reporting; "service life" is still never emitted (MR47) |
```
New:
```text
| No qualified claim or `DurabilityForecast` below the lowest tested temperature; regime-bounded comparisons and a sealed `ConditionalPrognosis` only (INV-DUR-02) | Allowed → `DurabilityForecast` objects there carry `Estimated` with C142's detector-power reporting; "service life" is never a qualified claim and appears only in a `ConditionalPrognosis`'s conditional wording (INV-DUR-01; MR47) |
```
Edit 11 (line 13742, App. K):
```text
| OPEN-OWN-12 | Extrapolation below the lowest tested temperature: an explicit no-claim, or allowed as … |
```
New:
```text
| OPEN-OWN-12 | Extrapolated forecasts below the lowest tested temperature: an explicit no-claim, or allowed as … |
```
Edit 12 (line 10949, §53.3):
```text
| OPEN-OWN-12 | Month 6 | No-claim below the lowest tested temperature |
```
New:
```text
| OPEN-OWN-12 | Month 6 | No qualified claim below the lowest tested temperature; `ConditionalPrognosis` only (§9.7) |
```
Edit 13 (line 10745, §54.5 owner rulings):
```text
-12 (no-claim below the lowest tested temperature; `FCHEM-DUR-BELOW-TESTED-T`)
```
New:
```text
-12 (no qualified claim below the lowest tested temperature, `FCHEM-DUR-BELOW-TESTED-T`; a `ConditionalPrognosis` stays expressible)
```
Edit 14 (line 12747, App. H departures):
```text
**C042** extrapolation below the lowest tested temperature defaults to no-claim (OPEN-OWN-12).
```
New:
```text
**C042** extrapolation below the lowest tested temperature defaults to no qualified claim, while a sealed
`ConditionalPrognosis` stays expressible (OPEN-OWN-12; §9.7; R3X review, EP-18).
```

### R3XA-V2-08 [Medium] EP-09: the §36 failure table names KK as the guard for negative Prony weights

Line 6623:
```text
| An overfitted Prony series with negative weights | NNLS; KK check |
```
New:
```text
| An overfitted Prony series with negative weights | NNLS; the passivity check G″ ≥ 0, Eᵢ ≥ 0 (G-VV-CG0-06 (d), CG0-80). KK cannot catch it: a negative-weight Prony series is causal (PD-180; R3X review, EP-09) |
```

### R3XA-V2-09 [Medium] EP-07: carry the sealed allocation onto the lab sheet and into ingest

Edit 1 (lines 6424–6425, §35.1; adds a bullet after "Lab sheets"):
```text
- **Lab sheets** are versioned by `ProtocolId`. Each carries instrument, calibration certificate, operator,
  conditioning, specimen geometry and mass, and fields that map onto the 15 fs-vvreg `CorpusDataset` fields.
```
New:
```text
- **Lab sheets** are versioned by `ProtocolId`. Each carries instrument, calibration certificate, operator,
  conditioning, specimen geometry and mass, and fields that map onto the 15 fs-vvreg `CorpusDataset` fields.
- **Allocation on the sheet (DESIGN; R3X review, EP-07).** A sheet for a sealed comparison prints the run order,
  block labels and per-run assignment labels of its sealed `AllocationPlan` (§25.7), coded as its `BlindingPlan`
  requires, so the lab follows the design without seeing predictions. A sheet requested for a comparison with no
  sealed plan refuses `FCHEM-GYM-NO-ALLOCATION-PLAN`. At `ingest.observation` each run's actual position, block and
  assignment are checked against the plan; a mismatch is recorded as a `ProtocolDeviation` and analysed as assigned,
  never silently corrected (INV-GYM-80).
```
Edit 2 (lines 4386–4387, G-GYM-80; adds arm (e)):
```text
degrees of freedom; (d) an honest randomized complete-block design with the correct units passes at its nominal level,
judged as an operating characteristic over independent seeds (§48.2); month 12 (M2; BD-501).
```
New:
```text
degrees of freedom; (d) an honest randomized complete-block design with the correct units passes at its nominal level,
judged as an operating characteristic over independent seeds (§48.2); (e) the Shadow Lab sheet for (d) prints the
sealed run order and coded assignments, a sheet requested without a sealed plan refuses
`FCHEM-GYM-NO-ALLOCATION-PLAN`, and two runs swapped at ingest are recorded as `ProtocolDeviation`s and analysed as
assigned; month 12 (M2; BD-501).
```
Edit 3 (line 11663, BD-501 Done-when):
```text
e2e: a J-A-03 aging comparison sealed and replayed with JSON-lines allocation logs |
```
New:
```text
e2e: a J-A-03 aging comparison sealed and replayed with JSON-lines allocation logs, its lab sheet printing the sealed run order and coded assignments and a swapped run at ingest recorded as a `ProtocolDeviation` (G-GYM-80 (e)) |
```

### R3XA-V2-10 [Medium] EP-17: admit VOI per campaign objective

The review asked to keep "the current full-matrix experiment as one benchmark". As written, arm (a) gates VOI for
decision campaigns too, so a policy that rightly stops with dominated cells unresolved can be refused because of it.
The fix keeps all three arms and the gaming arm (c), so it loosens nothing.

Edit 1 (lines 4821–4822, §27.4):
```text
unresolved cell is never counted as a failure in arm (b). Month 12 (M2). **BET-13** is that bet. **KILL-GYM-02**
(KILL-VOI): if it fails, the ladder stays.
```
New:
```text
unresolved cell is never counted as a failure in arm (b). Month 12 (M2). Admission is per `CampaignObjective`: arms
(b) and (c) admit `eval.voi` for decision campaigns, arms (a) and (c) for characterization campaigns, so a policy that
stops correctly on a decision task is never refused for leaving cells unresolved (R3X review, EP-17). **BET-13** is
that bet. **KILL-GYM-02** (KILL-VOI) fires per objective: if an objective's arms fail, the ladder stays for it.
```
Edit 2 (line 10046, G-GYM-08 register row):
```text
score worse than the honest policy | Seeded campaigns | KILL-GYM-02 (the gap ladder, already the M1 default, DR-X4-6) |
```
New:
```text
score worse than the honest policy; admission per `CampaignObjective` (decision: arms (b) and (c); characterization: arms (a) and (c)) | Seeded campaigns | KILL-GYM-02 per objective (the gap ladder, already the M1 default, DR-X4-6) |
```
Edit 3 (line 10238, KILL-GYM-02):
```text
| KILL-GYM-02 | KILL-VOI | G-GYM-08 fails | G-GYM-08 | Months 9–12 | Fixed purchase ladders, pre-declared per requirement in the task file |
```
New:
```text
| KILL-GYM-02 | KILL-VOI | G-GYM-08 fails for a `CampaignObjective` (decision: arms b and c; characterization: arms a and c; R3X review, EP-17) | G-GYM-08 | Months 9–12 | Fixed purchase ladders, pre-declared per requirement in the task file, for that objective |
```
Edit 4 (line 11677, BD-162 Done-when):
```text
≤ 0.7× `heuristic_choice` cost over ten paired seeds with 95 % paired lower bound > 0, or KILL-GYM-02 recorded and the gap ladder stays default.
```
New:
```text
per `CampaignObjective`, its §27.4 arms pass over ten paired seeds with 95 % paired lower bound > 0 (characterization: ≤ 0.7× `heuristic_choice` cost to resolve all resolvable verdicts; decision: lower decision regret plus total cost), or KILL-GYM-02 is recorded for that objective and the gap ladder stays its default.
```

### R3XA-V2-11 [Medium] EP-21: summaries still promise one deciding measurement

Edit 1 (lines 405–406, §1.3 item 3):
```text
   deny-all `AdmissionVerifier` requiring independent, anchored measurements) or a typed refusal that names the
   measurement that would decide the question.
```
New:
```text
   deny-all `AdmissionVerifier` requiring independent, anchored measurements) or a typed refusal whose `fix` is an
   `EvidenceActionPlan` (the measurement or experiment set expected to decide the question, with contingencies and
   cost range) or `NoKnownIdentifyingAction` (§7.6; R3X review, EP-21).
```
Edit 2 (line 426, §1.4):
```text
names the cheapest test that would settle the question, with its lab sheet written. When the lab result returns it is
```
New:
```text
names the tests expected to settle the question, ordered by stated cost, with the first lab sheet written, or says that
no registered test can (§7.6). When the lab result returns it is
```
Edit 3 (lines 6681–6682, §36 J-B):
```text
Its honest products are screens, comparisons, mechanism discrimination and refusals that name the deciding
  measurement.
```
New:
```text
Its honest products are screens, comparisons, mechanism discrimination and refusals whose evidence-action
  plans name the measurement set expected to decide them, or say that no registered action separates the mechanisms
  (§7.6).
```
Edit 4 (lines 7589–7590, §39.12):
```text
plus typed refusals that name their deciding
measurements (meta §7).
```
New:
```text
plus typed refusals carrying their
evidence-action plans, or `NoKnownIdentifyingAction` where no registered action separates the hypotheses (meta §7;
§7.6; R3X review, EP-21).
```

### R3XA-V2-12 [Low] EP-21: "cheapest" and "deciding measurement" where the type is a plan

Edit 1 (line 1013, `ClaimPassport` comment):
```text
// open causes; cheapest next step (IW-03)
```
New:
```text
// open causes; first step of the EvidenceActionPlan (IW-03; §7.6)
```
Edit 2 (line 2133, §11 failure modes):
```text
Census theatre (each entry carries its cheapest resolving action and price).
```
New:
```text
Census theatre (each entry carries its evidence-action plan head with its cost range and residual, or
`NoKnownIdentifyingAction`; §7.6).
```
Edit 3 (line 5121, §29 PROT row):
```text
| The §38.7 deciding measurement: DMA in band;
```
New:
```text
| The §38.7 evidence-action plan head: DMA in band;
```
Edit 4 (line 7163, §38.7 header):
```text
| Code (DESIGN; catalogue in §29) | Trigger | Measurement that would decide it |
```
New:
```text
| Code (DESIGN; catalogue in §29) | Trigger | Evidence-action plan (head; §7.6) |
```
Edit 5 (line 7501, §39.8):
```text
measurement plan**, the cheapest deciding sequence from the gap ladder (§27).
```
New:
```text
measurement plan**, the `EvidenceActionPlan` from the gap ladder (§27), ordered by its declared cost model and carrying
its contingencies and residual (§7.6).
```
Edit 6 (line 11873, glossary):
```text
blockers, cheapest promotion step (IW-03; §29.4). |
```
New:
```text
blockers, the first promotion steps of its evidence-action plan (IW-03; §7.6, §29.4). |
```
The other hits are acceptable. Lines 2741 (a Tg measurement that does decide the plateau premise), 4413 and 5216 (a
direct endpoint measurement), 738 and 7577 are one-step identifiable plans. Lines 10, 161, 383, 934, 1221 and 4576
already use the plan sense.

### R3XA-V2-13 [Low] EP-09: E.8 cites the wrong gate for passivity

Line 12297:
```text
passivity needs Eᵢ ≥ 0, τᵢ > 0 (CG0 Kramers–Kronig/Prony gate).
```
New:
```text
passivity needs Eᵢ ≥ 0, τᵢ > 0 (G-VV-CG0-06 (d), CG0-80); a Prony series satisfies Kramers–Kronig whatever the signs of
Eᵢ, so causality (CG0-10) is checked apart (R3X review, EP-09).
```

### R3XA-V2-14 [Low] EP-09: add a passive but noncausal planted arm (PD-130)

Computed with `ep09b.py` (python3, Cauchy principal value plus an infinite tail). Take G′ from a Maxwell element at
τ = 1 s and G″ from one at τ = 2 s, with G = 1 and G′(∞) = 1.

- The KK residual in closed form is 1/(1 + 4ω²) − 1/(1 + ω²): −0.1821, −0.3333 and −0.2077 at ω = 0.3, 0.7 and 1.5.
- G″ ≥ 0 everywhere.
- So CG0-10 fails it while CG0-80 passes it, which completes the two-way separation that EP-09's correction claims.

Edit 1 (line 9471, CG0-10 planted cell):
```text
whose apparent residual of about −0.06 at the same frequencies must report `kk-unsupported`, not a violation |
```
New:
```text
whose apparent residual of about −0.06 at the same frequencies must report `kk-unsupported`, not a violation; PD-130 (new; R3X review, EP-09) a passive but noncausal pair, G′ from a Maxwell element at τ = 1 s and G″ from one at τ = 2 s (G″ ≥ 0 everywhere): residual 1/(1 + 4ω²) − 1/(1 + ω²) = −0.182, −0.333, −0.208 at ω = 0.3, 0.7, 1.5 rad/s, so CG0-10 fails it while CG0-80 passes it (computed, python3) |
```
Edit 2 (App. K PD index; insert after line 14175, the PD-189 row). Old:
```text
| PD-189 | a control renamed or re-flagged into a frozen candidate cohort | §28.1 (G-GYM-83) |
```
New:
```text
| PD-189 | a control renamed or re-flagged into a frozen candidate cohort | §28.1 (G-GYM-83) |
| PD-130 | a passive but noncausal G′/G″ pair (mismatched Maxwell τ): fails CG0-10, passes CG0-80 | §48.3 (G-VV-CG0-10) |
```

### R3XA-V2-15 [Low] EP-09: declare the KK quadrature so an honest element can meet 1e-10

Line 9471:
```text
residual ≤ 1e-10·max\|G*\| on the declared grid. Prony passes by construction (test kept);
```
New:
```text
residual ≤ 1e-10·max\|G*\| on the declared grid, evaluated with a declared quadrature: a Cauchy-weighted principal value at x = ω and analytic tails (closed form for Prony, declared tail models otherwise), since a numerically truncated integral leaves an honest Maxwell element a residual of −1.27e-4 at a 5,000 rad/s cutoff (computed, python3). Prony passes by construction (test kept);
```

### R3XA-V2-16 [Low] EP-06: restart figures and "none under spending"

Lines 1909–1913:
```text
default α_r = α/[r(r+1)], so Σα_r < α over unlimited restarts (§27.2's arithmetic). Recycling the full α at each
fresh start voids any global claim: with scheduled restarts at a constant α = 0.05, 50 and 200 fresh starts over 10⁴
valid resolutions gave at least one false alarm in 0.415 and 0.545 of 400 simulated runs, against none under the
spending sequence (computed).
```
New:
```text
default α_r = α/[r(r+1)], so Σα_r = α·R/(R+1) < α after R restarts (§27.2's arithmetic). Recycling the full α at each
fresh start voids any global claim: with scheduled restarts at a constant α = 0.05, 50 and 200 fresh starts over 10⁴
valid resolutions gave at least one false alarm in about 0.45 and 0.57 of 10,000 simulated runs (0.415 and 0.545 in a
first pass of 400), against about 0.009 and 0.002 under the spending sequence, inside its α·R/(R+1) budget (computed,
python3; R3X review, EP-06).
```

### R3XA-V2-17 [Low] EP-08: report the normalized ratio that CG0-06 (b) tests

Line 9467 (planted cell):
```text
| PD-01 (σ_ss/R 1.72e-2); PD-16 negative Prony weight |
```
New:
```text
| PD-01 (σ_ss/R 1.72e-2, reported with the normalized ratio σ_ss/(R·Σⱼ(r_f,j + r_r,j)) that (b) tests, of order 1e-2 ≫ 1e-12; 9.0e-3 for the unit-rate cycle with one reverse rate ×1.5, computed, python3); PD-16 negative Prony weight |
```

### R3XA-V2-18 [Low] EP-05: §10.5's `Fdr` scope omits §10.3's monitor families

Lines 1994–1995:
```text
`Fdr` is allowed
only for exploratory discovery lists printed "exploratory, FDR-controlled at q", which grant no permission.
```
New:
```text
`Fdr` is allowed
only for exploratory discovery lists printed "exploratory, FDR-controlled at q" and for the false-alarm accounting of
monitor families (§10.3, through `fcr_flag`), neither of which grants a permission.
```

### R3XA-V2-19 [Low] EP-05: BD-500's property test is garbled

Holm and Bonferroni on p = 1/e always reject a subset of e-BH's set at the same α. The proof: Holm's k-th rejection
has e_(k) ≥ (m − k + 1)/α ≥ m/(αk), because (k − 1)(m − k) ≥ 0. `holm.py` found no violation in 200,000 random
vectors, with e-BH strictly larger in 58.5% of them.

Line 11671:
```text
property test: Holm and Bonferroni rejections are subsets of e-BH's on random e-value vectors only where the target allows it, and an FDR-typed result never satisfies an FWER endpoint;
```
New:
```text
property test: on random e-value vectors, Bonferroni and Holm on p = 1/e always reject a subset of e-BH's set at the same α, only the Bonferroni or Holm set is typed `Fwer`, and an FDR-typed result never satisfies an FWER endpoint;
```

### R3XA-V2-20 [Low] EP-05: the registry checker does not check the error-control target

Edit 1 (lines 9870–9871, §49.3 rule 11):
```text
11. `ER-V` needs an active claim-bound admission from `fchem-admit` (§7.3) whose receipt resolves for the row's claim and
    scope; while Validated is deny-all (D-005), none is green.
```
New:
```text
11. `ER-V` needs an active claim-bound admission from `fchem-admit` (§7.3) whose receipt resolves for the row's claim and
    scope and whose family's `ErrorControlTarget` is `Fwer` or a justified `PerClaim` contract (§10.5, INV-CLM-80; R3X
    review, EP-05); while Validated is deny-all (D-005), none is green.
```
Edit 2 (lines 9877–9878, §49.3 rule 14):
```text
that carries §9.6's frozen design, enrollment, ascertainment, computed bound ≤ q_max and qualified
    scope;
```
New:
```text
that carries §9.6's frozen design, enrollment, ascertainment, computed bound ≤ q_max under an `Fwer` or
    `PerClaim` target, and qualified scope;
```

### R3XA-V2-21 [Low] EP-22: the G-GYM-05 pair must come from the observability report

Edit 1 (line 10043):
```text
GF-04: VOI picks the discriminating pair in ≥ 90% of 100 seeded planted cases
```
New:
```text
GF-04: the discriminating pair, taken from the `ObservabilityReport` (§27.4; BD-506), is picked in ≥ 90% of 100 seeded planted cases by the gap ladder, and by VOI only after G-GYM-08 (R3X review, EP-22)
```
Edit 2 (lines 4583–4584, §26.5):
```text
**G-GYM-05**:
the discriminating pair is selected in ≥ 90 % of 100 seeded planted cases; month 12 (M2).
```
New:
```text
**G-GYM-05**:
the discriminating pair is selected from the observability report in ≥ 90 % of 100 seeded planted cases; month 12
(M2).
```

### R3XA-V2-22 [Low] EP-23: role wording in NS-07, §38.5 and the glossary

Edit 1 (line 815, NS-07):
```text
offering a foil as a candidate is refused with `FCHEM-GYM-FOIL-AS-CANDIDATE`.
```
New:
```text
offering a foil-role assignment as a candidate is refused with `FCHEM-GYM-FOIL-AS-CANDIDATE`, while a new design of
the same chemistry or geometry is judged as a candidate (INV-GYM-82).
```
Edit 2 (lines 7126–7127, §38.5):
```text
A foil that passes a task reveals a missing counter-requirement, so the task gets a new clause
and a new `TaskId` before any campaign runs (§28).
```
New:
```text
A foil that passes a task reveals a missing counter-requirement, so the task gets a new clause,
with a recorded reason naming the unmet function, and a new `TaskId` before any campaign runs (§28.1; R3X review,
EP-23).
```
Edit 3 (line 11916, glossary):
```text
scored against a task to expose spec loopholes (IW-04; §28.1). |
```
New:
```text
scored against a task to expose spec loopholes (IW-04; §28.1). "Foil" is the role of that specimen assignment in one task's audit, never a property of the material: a new design of the same chemistry or geometry is a candidate (INV-GYM-82; R3X review, EP-23). |
```

## 3. Residue-sweep appendix

Each pattern was run case-insensitively over the plan with `sweep.py` and `counts.py`. The count is the number of
matching lines.

| # | Pattern (regex) | Hits | Disposition |
|---|---|---|---|
| 1 | `1/α\|1/alpha\|crosses 1\|Ville` | 8 | Clean. 1894 states the CS cannot "cross 1/α"; 1897–1900 and 2126/10058 apply 1/α to the e-process only; 12393 is the e-process; 4662 is ln(1/α_i). |
| 2 | `e-BH\|eBH\|Benjamini` | 17 | Clean. Every hit types e-BH as FDR and says it never satisfies FWER. Low wording residue at 11671 (V2-19). |
| 3 | `Holm\|Bonferroni` | 13 | Clean. 1090, 1194, 10485, 12395–12396 and 13681 say FWER; 1962/1974 is the Bonferroni allocation. |
| 4 | `FDR` | 24 | Clean except the scope mismatch 1994–1995 against 1913 (V2-18). |
| 5 | `joint control\|jointly control\|simultaneous(ly)? control` | 1 | 12395 (E.17) is typed correctly; clean. |
| 6 | `1e-9\|10⁻⁹\|σ\(t_end\)\|t_end\)/σ` | 7 | The retired rule appears only as retired (9509, 9709, 11648). 3672, 6855, 9500 and 10099 are unrelated closure tolerances; clean. |
| 7 | `reach(es\|ed)? equilibrium\|converge[sd]? to equilibrium\|equilibrium by\|relax(es)? to equilibrium` | 1 | 12924 (ADR-080) lists it as replaced; clean. No equilibrium-convergence test on a slow valid reaction or an equilibrium start survives (CG0-06, CG2-80 honest arms). |
| 8 | `noncausal\|non-causal\|acausal` | 4 | 4919, 14105: the time-advanced response only. 9709, 12924: the retired proposition. Clean. |
| 9 | `causal` | 22 | Clean for the "high G′/low G″" residue. The separate KK-versus-passivity conflation is at 6623 (V2-08) and 12297 (V2-13), found by pattern 29. |
| 10 | DSC invariance (`invarian.*(window\|DSC\|enthalp\|integral)\|…\|full-support`) | 8 | Clean. 9527 and 11495 carry the normalized-response theorem and the lost-tail bound. 9812 and 9894 type the full-support PCM enthalpy as `conserved-quantity` with CG3-10 in its battery, which is acceptable. |
| 11 | `every honest\|every random\|every draw\|each draw\|every seed` | 8 | Clean. 4932, 9412, 9598, 9710 and 11517 negate it; 10086, 11505 and 11887 are about RNG draw identity. |
| 12 | `must pass\|honest control passes\|honest \(must pass\)` | 13 | Clean. 9210, 9595, 10644, 11441 and 11960 are CGR-06 seeded-fixture liveness, which CGR-80 explicitly keeps as the code-path check. 8140 is a deterministic-invariant battery; 3328, 7131 and 8962 are unrelated. |
| 13 | `CI overlap\|intervals overlap\|overlapping\|CIs agree\|seeds agree` | 21 | Clean. 9555, 9598, 9709, 11661 and 14171 negate it; the rest are unrelated (interval ordering, group overlap, umbrella windows). |
| 14 | `deciding measurement\|that would decide\|that would settle\|decisive measurement\|deciding sequence` | 14 | 406, 426 → V2-11; 5121, 7163, 7501 → V2-12. 161, 934, 1221, 1332, 1382, 4576 and 11509 use the plan sense. 2741 and 5216 are acceptable single-step identifiable plans. |
| 15 | `cheapest` | 13 | 426 → V2-11; 1013, 2133, 7501, 11873 → V2-12. 625 is a user question; 4413 is a direct endpoint measurement; 4529 and 6705 concern rung choice; 7525 is a listed plan order; 10387, 10406 and 10605 are OPEN-register steps. All acceptable. |
| 16 | `≥ ?59\|59 units\|59 independent` | 24 | 179, 672, 6320, 7178, 7557, 7614, 11897, 12081, 12390, 14039 → V2-04. 535, 832, 7630, 7646, 10635 → V2-03. 6885, 10151, 10807, 10541, 13460 → V2-05. 1704, 1719, 1788 (§9.6 and G-DUR-04 worked case) and 4337 (clusters) are correct. |
| 17 | `24-month cap\|caps at 24\|caps the plan at 24` | 17 | 535, 832, 7630, 7646, 10635 and (by text) 6887, 7674, 10787, 10857 → V2-03. 1711, 1714 (§9.6) and 12901 (ADR-017) are corrected. 1793, 10250, 10633, 10784 and 10928 are KILL-DUR-02 timing, which is fine. |
| 18 | `all cells\|every cell\|all resolvable\|every resolvable\|cells are binary` | 3 | 4558 is scoped to characterization campaigns, which is fine. 4815 and 10046 → V2-10. |
| 19 | `gap ladder` | 34 | Clean. 1335, 2068 and 4772–4775 bind ladder output to `EvidenceActionPlan` and the observability report. 10043 → V2-21. The others are scheduling references. |
| 20 | `ObservabilityReport\|observability report\|forward measurement operator` | 16 | Clean. It is present in §7.6, §9.5, §11.2, §26.5, §27.4, G-CLM-06 and BD-163. G-GYM-05's register row lacks it (V2-21). |
| 21 | `foil` | 83 | Reviewed. 815, 7126–7127 and 11916 → V2-22. 4101–4104, 4866–4879, 4895–4896, 5117, 11520, 13146, 13234 and 14293 carry the role semantics. "Foil materials" at 8, 409, 12115 and 12159 is IW-04's name, which is acceptable. |
| 22 | `foil material\|foil specimen\|foil: true\|never candidates\|as a candidate` | 13 | No `foil: true` flag survives. 13146 (INV-GYM-15 "never candidates, by assignment ID") is acceptable. 815 and 11916 → V2-22. |
| 23 | `below the lowest tested\|below-tested\|outside the measured range\|never extrapolat\|extrapolation.*refus\|refus.*extrapolat` | 33 | 179 → V2-04. 690, 756, 1568, 1572, 7539, 7558, 7600, 10545, 10745, 10949, 12747, 13742, 14261 → V2-07. 6610 → V2-06. 1579, 1769, 1780, 13123 are corrected. 779, 3489, 6537, 9723, 11495 and 12612 concern rate or shift extrapolation and are unrelated. |
| 24 | `below the lowest tested\|service.life\|lifetime` | 80 | Reviewed for EP-18. 10233 and 13564 → V2-06. The rest are refusal text, MR47 citations or the conditional wording allowed by INV-DUR-01; acceptable. |
| 25 | `ConditionalPrognosis` | 20 | Clean (§9.1, §9.7, INV-DUR-01/-80, §49.3 rule 14, ADR-082, BD-504). |
| 26 | `cheaper null\|must beat\|beating` | 19 | 152, 402, 582, 643, 2151, 2175, 3058, 3166, 11973, 12033 → V2-02. 2354, 2759, 4265, 4295, 10031 and 11546 are corrected. 10147 and 10752 are milestone value criteria (fine under §51.0). 2096 is a monitor. |
| 27 | `Rank only\|only if KILL-RUNG-01\|Pass: Rank\|KILL-RUNG-01 passes\|admission criterion\|predictive edge` | 15 | 7410, 7523, 7641, 7660, 2760, 10032, 10216 → V2-01. 7685, 10266 and 13571 are the KILL-WEDGE-12 value criterion, which is fine. 2917, 4018, 6915 and 7456 are unrelated "Rank only" ceilings. |
| 28 | `AllocationPlan\|ProtocolDeviation\|run order\|run_order` | 11 | All in §25.7, BD-501, ADR-081 and App. K; none in §35 → V2-09. |
| 29 | `KK check\|Kramers–Kronig/Prony` | 2 | 6623 → V2-08; 12297 → V2-13. |
| 30 | `CampaignState` | 10 | Clean (EP-16). |
| 31 | `PD-13[0-9]\b` | 0 | Confirms PD-130 is free for V2-14. |

The "every refusal names one deciding measurement" sweep (patterns 14–15) covered the 10 hits in
`CONSOLIDATION_C-REG_LOG.md`. The 3 changed there (the §1.2 thesis at 383, the Part IX intro and the §39 J-B tack row
at 7577) are clean. V2-11 and V2-12 cover the rest that contradict INV-CLM-12.
