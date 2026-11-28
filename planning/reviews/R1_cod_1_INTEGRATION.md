# R1_cod_1 integration log

Target: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, edited in place with targeted exact-string edits. Parts V–VII
(§30–§47) and Part IX were not touched; the consistency edits they need are listed at the end.

## Verdict summary

| Finding | Severity | Verdict |
|---|---|---|
| R1-cod_1-01 Claim-bound admission | critical | Wholeheartedly agree |
| R1-cod_1-02 Acquisition witness, positive arm | critical | Somewhat agree |
| R1-cod_1-03 ER-V threshold from the actual design | critical | Somewhat agree |
| R1-cod_1-04 DUR4 bound on the enrolled cohort | critical | Wholeheartedly agree |
| R1-cod_1-05 NULL-R comparison and magnitude arm | high | Somewhat agree |
| R1-cod_1-06 All-atom K2 entry decision | high | Wholeheartedly agree |
| R1-cod_1-07 Conditional validity of virtual confirmation | critical | Wholeheartedly agree |
| R1-cod_1-08 Parity paths and measured ingest | critical | Wholeheartedly agree |
| R1-cod_1-09 Grids and joint uncertainty | high | Wholeheartedly agree |
| R1-cod_1-10 Candidate-bound registry evidence | high | Wholeheartedly agree |
| R1-cod_1-11 KILL-GYM-01 date and ladder | high | Wholeheartedly agree |
| R1-cod_1-12 DUR3 positive equivalence | high | Wholeheartedly agree |
| R1-cod_1-13 KILL-VV-05 measured catch denominator | high | Somewhat agree |

Counts: 9 wholeheartedly agree, 4 somewhat agree, 0 disagree.

Verdict rule: "wholeheartedly" means I adopted the finding and its remedy in substance. The only differences are
existing correct text that the proposed diff would have dropped without giving a reason, plus consistency edits in
other sections. "Somewhat" means I changed or declined a substantive element of the proposed remedy; each case is
explained below.

## Verification (python3; scripts in the session scratchpad)

**ER-V test (exact binomial, p₀ = 0.8, power at p₁ = 0.95).**

| Case | Result |
|---|---|
| αᵣ = 0.05, n = 30 | Critical count 28, tail 0.04418, power 0.812 |
| αᵣ = 0.05, n = 31–36 | Power falls from 0.799 to 0.732 |
| αᵣ = 0.05, n = 37 | Needs 34 (tail 0.04499), power 0.888 |
| αᵣ = 0.05, n = 40 / 100 | Needs 37 / 87 |
| αᵣ = 0.05, every n from 37 to 200 | Power ≥ 0.80 |
| 34 successes in 100 | Upper tail ≈ 1, so a fixed success count does not transfer between designs |
| αᵣ = 0.025, n = 30 | Needs 29, power 0.554 |
| αᵣ = 0.025, n = 37 | Needs 35, power 0.718 |
| αᵣ = 0.025, first n with 80% power | n = 41 (needs 38, power 0.853) |
| αᵣ = 0.025, power valleys above n = 40 | Only n = 47 (power 0.793), checked to n = 200 |
| αᵣ = 0.025, zero-failure floor | ln 0.025 / ln 0.8 = 16.53, so 17 |
| p₀ = 0.9, n = 30 | Needs 30/30, power 0.740 at p₁ = 0.99 |

The review's claims hold.

**DUR4 bound.**
- The zero-failure bound 1 − 0.05^(1/n) gives 0.258866, 0.095034, 0.050339 and 0.049508 at n = 10, 30, 58 and 59.
- ln 0.05 / ln 0.95 = 58.404.
- With one failure in 59, P[X ≤ 1 | q = 0.05] = 0.1991 and the exact upper bound is 0.0779.
- A one-failure design first reaches ≤ 0.05 at n = 93.
- The review's point holds: 59 units is necessary, not sufficient.

**G-GYM-07 regression arm.**
- 123/2000 = 0.0615.
- A valid procedure fails the arm with probability P[X ≥ 124 | 0.05] = 0.0095. (P[X ≥ 123] = 0.0123 is the plan's existing figure.)
- Probability of passing (X ≤ 123) by true false-promotion rate:

| True rate | P(pass) |
|---|---|
| 0.050 | 0.990 |
| 0.055 | 0.906 |
| 0.060 | 0.634 |
| 0.0615 | 0.524 |
| 0.065 | 0.281 |
| 0.070 | 0.072 |

- The arm therefore cannot prove the bound. The review is right.

**Other checks.**

| Check | Result |
|---|---|
| Joint coverage of ten independent 95% intervals (F09) | 0.95¹⁰ = 0.5987 |
| K2 band edges (F06) | 10/96 = 0.104 and 20/96 = 0.208; the plan's 0.10 and 0.21 bands are correct |
| Kendall τ null SD (F05) | 0.2887 at n = 8, 0.1622 at n = 20 |
| Exact tail at n = 8 (F05) | P(τ ≥ 0.5714) = 0.0305 |
| Thresholds at n = 8 (F05) | Normal cut 0.4749; 0.30 + 1.645·SD = 0.7749. The plan's numbers are correct, so I kept them (see F05) |
| Gel point (F10) | r = 1/2, f_w = g_w = 3 gives p_c = 1/√2, which is irrational. The review is right |
| fs-evidence source at `fc82b4ab2e` (F01) | `AdmittedColor` derives `Clone`, has private fields, `from_receipt` is its only constructor and `receipt()` is public; `AdmissionVerifier::verify(&Color, &AdmissionReceipt)` sees no claim (`admitted.rs:133-136, 216-282`). The file is unchanged at HEAD. The review is right |

## Per-finding record

### R1-cod_1-01 · Wholeheartedly agree

**What I adopted.**
- A private `ClaimAdmissionHandle` bound to a canonical claim digest that excludes the derived fields.
- A re-check at every use, in process, after re-import and at the verdict and passport boundaries.
- For K-PROMO, binding of the model and parameter version, pipeline, endpoint, regime, holdout receipt and scope.
- A resolved path and type check for INV-CLM-02.
- A G-CLM-04 arm that reuses an admission on another claim (transfer) and after revocation.

**What I added.**
- `dur` is now private too, so DUR4 can come only from a CR-07 receipt.
- A new laundering-catalogue row, L12 (transferred or stale admission), tested by G-CLM-04.
- KILL-CLM-01's trigger in §7.7, §51.1 and App. K now covers authority not bound to that claim and query.
- The CGR-03 wording, §49.1 `er_rung` and §49.3 rule 11 now reference the claim-bound handle.
- The §6.7 Authority row says a handle never transfers between claims.
- BET-12 says the admission is bound to its claim.

**What I kept.** GR-4 still names the two routes (K-PROMO for an ER-V regime containing the subject; K-OBS for a
Measured claim queried in regime). NL-06 keeps "never an Absolute verdict without …" and "never enters chemdb".

**No new refusal code.** A mismatch refuses as the existing `FCHEM-CLM-NO-ADMISSION`, with the cause named.

**Sections:** §6 table (Origin, Colour); §6.3 sketch and prose; §6.4 GR-3, GR-4, GR-7; §6.7; §6.9 INV-CLM-01;
§7.3 (new FACT and DESIGN "claim binding" paragraph); §7.4 NL-06; §7.5 L12; §7.7 INV-CLM-02, G-CLM-04, KILL-CLM-01;
§2 BET-12; §48.10 CGR-03; §49.1; §49.3 rule 11; §50.2 G-CLM-04; §51.1 KILL-CLM-01; App. K.

**IDs:** changed INV-CLM-01, INV-CLM-02, G-CLM-04, KILL-CLM-01 (App. K meanings updated for INV-CLM-01, INV-CLM-02 and
KILL-CLM-01). Local label L12 (not a registered ID).

### R1-cod_1-02 · Somewhat agree

**Agreed.**
- K-OBS bypassed the witness default, which contradicted ADR-004 and §27.3.
- A refusal-only G-GYM-09 passes under deny-all, so it cannot inform KILL-CLM-02.
- Nonces derived from a hash that already covers them are circular.

I adopted:
- K-OBS scoped to "this observation only", with A3–A8 and A10, plus A1 and A2 when it scores a prediction.
- K-OBS and K-PROMO both deny-all until a witness exists; raw ingest may still record the observation.
- Mode-specific A1–A3 and A8 restricted to physical references. The old A8 would have refused every computed prediction that K-PROMO scores.
- A canonical `PredictionBody` hashed first, with nonces = H(domain tag ‖ body_hash ‖ i).
- The prospective and blinded-archive orders.
- G-GYM-09 refusal and positive arms, plus the KILL-CLM-02 trigger.

**What I changed and why.**
1. **I kept the `AcquisitionCommitment` enum and added `AcquisitionMode`.** The review would have replaced the enum
   with `witness: Option<WitnessReceipt>`. §10.1's `ForecastRegistration` uses the enum, and two of its three kinds
   (pre-access registration, blinded holdout) are not witness receipts. I also fixed §10.1's comment (ExternalTimestamp →
   ExternalTimeWitness, matching §27.3).
2. **The positive arm runs under a test-only policy fingerprint with a fixture witness.** The review did not say how
   a positive arm can pass while production policy stays deny-all (the OPEN-CLM-01 default). Running it under a test
   policy resolves that conflict. KILL-CLM-02 counts only a live, enrolled-witness receipt.
3. **The KILL-CLM-02 fallback text is kept verbatim.** The review compressed it, and §51.0 says fallbacks are never
   re-scoped.
4. **I kept the INV-GYM-06 amendment, the deny-all statement and the "Estimated, sealed-scored (unwitnessed)" label.**
   I added the mode table instead of rewriting the paragraph.
5. **The glossary entry merges the old and new definitions** instead of replacing the old one.

**Sections:** §6.9 KILL-CLM-02; §7.1 K-OBS, K-PROMO; §7.2 A1, A2, A3, A8 and the FACT paragraph; §7.7 OPEN-CLM-01;
§10.1 sketch comment; §11.2 witness row; §27.3 sketch, mode table, G-GYM-09; §50.2 G-GYM-09; §51.1 KILL-CLM-02;
§53.1 OPEN-CLM-01; App. A glossary; App. K.

**IDs:** G-GYM-09 renamed "Late-ingest attack and acquisition witness (A-1)" (App. K updated). KILL-CLM-02 trigger
changed (App. K updated). OPEN-CLM-01 default widened to K-OBS. New local types `PredictionBody` and `AcquisitionMode`.

### R1-cod_1-03 · Somewhat agree

**Agreed and adopted.**
- No universal success count. Pass iff P[Bin(n,p₀) ≥ k] ≤ αᵣ at the allocated αᵣ, equivalent to the exact lower
  bound ≥ p₀.
- A registered design: frame, estimand, sampling rule, one unit per dependence block, p₁, success predicate, power
  ≥ 0.80, refusals never successes, one bit per unit, αᵣ = α/m.
- Dependence blocks built as transitive components and frozen before outcomes.
- A sequential path is separately sealed.
- 28/30 and 34/37 are worked examples only.
- G-CLM-05 has planted refusals: 34/100, and 28/30 at αᵣ = 0.025.

**What I changed and why.**
1. **I kept the FACT (C130, C132) paragraph and the C130 design-effect numbers.** The diff deleted them, but they are
   correct (re-verified) and §6.5 and G-CLM-05 depend on them. I added the αᵣ = 0.025 figures instead.
2. **Holdouts stay grouped by family and source for ER-E1 scoring and for novel-family claims.** The review limits
   family grouping to "the extrapolation claim that asks for it". INV-DATA-02 requires grouped ER-E1 holdouts, so the
   narrower rule would contradict it. I did adopt the review's point that family and the frozen model define strata,
   not dependence blocks, unless they share data or errors.
3. **I kept and generalized the power-valley failure mode** ("the valley moves with αᵣ"). I also kept "Lineage
   rebuilt by tracing citations (C137)", which the diff dropped.
4. **KILL-DATA-01 stays at 14 clusters.** It is still a valid necessary floor. §10.5 now says that the zero-failure
   floor is 17 at αᵣ = 0.025, so 14 is necessary only.

**Sections:** §6.5 DESIGN; §6.9 G-CLM-05; §10 header table (Independence, Sample sizes); §10.4; §10.5 (FACT
extension, new DESIGN paragraph, G-CLM-05 rows, K1 row); §10.6 OPEN-DATA-03 and failure modes; §50.2 G-CLM-05; §53.1
OPEN-DATA-03.

**IDs:** G-CLM-05 criterion changed (App. K meaning unchanged). OPEN-DATA-03 default changed.

### R1-cod_1-04 · Wholeheartedly agree

**Adopted.**
- A frozen v1 analysis: population and sampling unit, lot draw, roster, failure predicate, H, q_max, α, one analysis
  date.
- Every enrolled unit stays in the denominator. An unresolved withdrawal counts as a failure. Cuts from one lot are not
  independent when risk is shared. One look, no additions.
- DUR4 needs ≥ 59 enrolled units **and** an exact bound ≤ q_max. With q_max unset (the OPEN-OWN-11 default), the bound
  is reported, the result is Indeterminate (OPEN-DUR-03) and no DUR4 is granted.
- G-DUR-04 accept and refuse cases.

**Kept.**
- The n = 10/30/58/59 values and 58.40, which the diff dropped.
- The fs-eproc adversarial-stopping requirement for any sequential path.
- ADR-017 needs no change: it is still a valid floor.

**Added.** The one-failure facts (0.0779; n ≥ 93), and the timing rule that a 36-month horizon needs enrollment at
month 0.

**Sections:** §9 header table; §9.2 DUR4 row; §9.6 (FACT extended, new DESIGN paragraph; C144 FACT re-wrapped); §9.8
INV-DUR-05, G-DUR-04; §10.5 G-DUR-04 row; §48.12 `duty-cycle-reliability` row; §49.1 `dur_rung`; §49.3 rule 14;
§50.2 G-DUR-04; §50.4 G-WEDGE-06; App. K.

**IDs:** G-DUR-04 renamed "DUR4 fixed cohort, bound and stopping (§9.8)". INV-DUR-05 changed (App. K updated).
G-WEDGE-06 criterion extended in §50.4 only.

### R1-cod_1-05 · Somewhat agree

**Agreed and adopted.**
- NULL-R outputs an order or `Defer`. It selects the undecidable subset, where its deferrals are reported separately.
- Predictive skill on that subset is tested against R∅ and NULL-0/1/2.
- A decision-loss comparison with NULL-R needs a registered defer and assay cost; with no cost, the deferrals are
  reported descriptively.
- G-GYM-12 now refuses skill earned from NULL-R's abstention.
- The K1 statistic is a paired loss over independent blocks. A permutation test is used only where the assignment is
  exchangeable.
- G-CLM-01 gets separate ordinal and magnitude arms; a sign-only pass caps at `Rank`.
- §12.5 gets the `Pending` outcome, and C149's counts apply only to G-CLM-05.

**What I changed and why.**
1. **I kept the Kendall τ planning numbers.** The review cut the §15.4 "Power arithmetic" row to the n = 8 SD. I
   re-verified 0.47, 0.571 (tail 0.031) and 0.775, and they are correct. I kept them, labelled as single-correlation
   planning checks, and added the review's caveat that the paired comparison is sized from its own frozen design.
2. **I rejected the compressed KILL-RUNG-01 fallback.** The review shortened it to "Rungs stay Prior/Rank tooling
   within earned scope …". That drops "data-led design with physics-guided interpolation" and the B2/ADR-015 SR3
   clause, and §51.0 forbids re-scoping a fallback. I applied only the clarified trigger: no material predictive edge
   over R∅, with NULL-R compared under §25.5. The original date ("Month 9 (month 6 if no data)") is also kept.
3. **G-CLM-01 in §50.2 keeps "Per property family"**, which the diff dropped.

**Sections:** §2 BET-08; §12.5 items 2 and 4; §15.4 Comparators, Statistic and Power-arithmetic rows; §10.5 K1 row; §25
header (Nulls); §25.5 NULL-R row and G-GYM-12; §25.8 G-CLM-01; §49.3 rule 13; §50.2 G-CLM-01, G-RUNG-06, G-RUNG-13,
G-GYM-12; §50.4 G-WEDGE-02; §51.1 KILL-RUNG-01, KILL-WEDGE-12; App. K.

**IDs:** criteria changed for G-CLM-01, G-GYM-12, G-RUNG-06, G-RUNG-13 and G-WEDGE-02. KILL-RUNG-01 and KILL-WEDGE-12
triggers changed (App. K updated).

### R1-cod_1-06 · Wholeheartedly agree

**Adopted.**
- K2 needs a frozen 30k-atom all-atom workload in one capped RULE 1.1 run. W7 and force microbenchmarks are ineligible.
- The four month-12 outcomes: no receipt → `UNMEASURED-KILLED`; < 0.10 → `MEASURED-MISS`; 0.10 to < 0.21 → entry only
  with a recorded owner allocation; ≥ 0.21 with BET-09 → eligible for M3.
- A distinct pre-M3 timing case.

**Kept.** The B2 derivation (10 ns/day ÷ 4 = 0.104; 20/96 = 0.208), DR-X3-08, and the KILL-RUNG-02 fallback including
"(W7, W1-UA)". The diff dropped all of these.

**Placement.** The timing case runs inside the existing `probes/w7-md-pilot/` slot (ADR-016.8; at most two live
probes), so it adds no probe.

**Sections:** §17.6; §17.7 Default and OPEN-OWN-04 rows; §17.7 KILL-RUNG-02 paragraph (new DESIGN); §50.2 G-RUNG-15;
§51.1 KILL-RUNG-02; App. K.

**IDs:** G-RUNG-15 renamed "MD lane decision: all-atom timing (B2 K2 restated)", with phase "probe before month 12;
decision month 12". KILL-RUNG-02 trigger made explicit (App. K updated).

### R1-cod_1-07 · Wholeheartedly agree

**Adopted.**
- A world-level estimand and block-level loss.
- A missing-outcome policy.
- Independent conditional world-generator blocks.
- A fixed solver, model and variant suite are conditioned on and named in the scope, not counted as clusters.
- A shared random fit, batch or draw counts as one block.
- Each request is level α_i conditional on the past, and the union bound is Σα_i < α.
- A deterministic grid gets a sensitivity receipt and no promotion.
- G-GYM-07 becomes the validity argument plus executable checks plus a regression arm. The ≤ 0.0095 and ≈ 0.52 figures
  are now stated.
- G-GYM-10 counts a single-world grid as one cluster.

**Kept** every original step, which the diff partly dropped: idempotency key; atomic α spend across users, retries and
cancellations; sealed key; receipt-only release including `explain`, traces and errors; reveal and retire; planted
positive control; Unstated never randomised; the > 99% reuse control.

**Sections:** §27.2 (DESIGN extended, new conditional-validity paragraph, G-GYM-07, G-GYM-10); §2 BET-22 falsifier;
§50.2 G-GYM-07, G-GYM-10.

**IDs:** criteria changed for G-GYM-07 and G-GYM-10 (App. K meanings unchanged).

### R1-cod_1-08 · Wholeheartedly agree

**Adopted.** G-GYM-02 now names three distinct paths:
1. Source-bound evaluator parity on the Hongda coefficients, never ingested as a measured trace.
2. Synthetic extraction parity in fixture mode with origin preserved, with production measured ingest refusing the
   same payload.
3. A separate physical-trace receipt.

The stale §50.2 G-GYM-02 row said the Hongda pack was "ingested as a measured record". I replaced it and aligned its
phase with §23.5 (month 4, M1). I narrowed G-DATA-11 in §50.1 to match.

**Sections:** §23.5 G-GYM-02; §50.1 G-DATA-11; §50.2 G-GYM-02.

**IDs:** criteria changed for G-GYM-02 and G-DATA-11.

**Noticed, not fixed** (outside the finding): G-GYM-01 is month 3 in §50.2 but month 4 (M1) in §23.5.

### R1-cod_1-09 · Wholeheartedly agree

**Adopted.**
- Grids are finite, non-empty (`Nat ≥ 1`) and statically expanded before outcomes; an empty grid refuses at task
  admission.
- A joint budget, via an audited simultaneous construction or a union bound, also covers witnesses selected after
  evaluation (`exists-cond`, and the violating point of a `forall`).
- Without a budget, verdicts are pointwise only and qualification is Indeterminate.
- The negative control: ten independent pointwise 95% intervals under a joint label.
- The scorecard is split into verdict cells and run outcomes, so a failed run is not double-counted.
- G-GYM-04 accounting is rewritten.

**Kept**, all of which the diff dropped: GF-09 in full; the conservative-composition sentence for deterministic
enclosures; the column table form; "no single scalar"; the violated-by-binding-atom breakdown; the flipping-unknown
details (gap, minimum flip effect, action class); `no-prediction` for null arms; two denominators; the between-arm
comparison of invalid and out-of-domain rates (X4 §4).

**Added** a refusal code for a requested joint label without a budget. §29.6 requires every refusal to carry a code
and ranked repairs, and the review named none. The `FCHEM-GYM-GRID-INFINITE` description now says "finite, non-empty".

**Sections:** §22.5 G-GYM-04; §25.2 grammar; §25.3 (new DESIGN paragraph, robust-satisfied wording); §25.6
(restructured into two tables); §29.6; §50.2 G-GYM-04; App. K FCHEM.

**IDs:**
- **New: FCHEM-GYM-JOINT-UNBUDGETED** (§25.3, §29.6). App. K FCHEM count went from 37 to 38 and Total from 821 to 822.
  Another editor later added an ADR, so the file now reads 823, and the section counts sum to 823.
- G-GYM-04 criterion changed.

### R1-cod_1-10 · Wholeheartedly agree

**Adopted.**
- CG0-11 uses exact rational arithmetic through the radicand and a certified enclosure of the root, with rational and
  irrational fixtures. 1/√2 is the worked case.
- G-RUNG-03 is changed to match in §15.4 and §50.2.
- §48.12 is a total, fail-closed map: rows for `short-horizon-reachability` and `broadband-spectrum` (unsupported in
  v1, refuse) and a declared root or event predicate for `root-or-event-time`.
- The J0 contact transient moves to an explicit `none` allow-list (Estimated, `Rank`), keeping its key. A real event
  time would get its own row.
- J0-network gel point becomes "Enclosure / estimated".
- `gate_evidence` binds the candidate revision or a verified dependency digest.
- §49.3 rule 2 derives `green` only from candidate-bound receipts, with a stale-evidence negative control (PD-52).
- Rule 6 refuses unsupported classes.
- New §50.0 bullet: evidence bound to the candidate revision.
- New §48.16 "Stale green" failure mode.

**Kept.** "`permission_ceiling` ≤ `Rank` until G-CLM-01 passes (OPEN-VV-10)" in the `none` row, and rule 2's original
sentence, which I extended rather than replaced.

**Sections:** §6.3 comment; §6.9 INV-CLM-08; §15.4 G-RUNG-03; §48.3 CG0-11; §48.10 CGR-01 (PD-52); §48.12; §48.16;
§49.1; §49.2 (contact-row JSON, J0-network row and sentence); §49.3 rules 2 and 6; §49.4 seed lists; §50.0; §50.2
G-RUNG-03; §53.1 OPEN-VV-10; App. K PD-52.

**IDs:** criteria changed for G-VV-CG0-11 and G-RUNG-03. INV-CLM-08 extended. PD-52 extended (App. K updated). OPEN-VV-10
default changed. Seed-row count stays at 13; only the contact row's class changed.

### R1-cod_1-11 · Wholeheartedly agree

**Adopted.**
- One date: month 18 (M3 exit).
- The deterministic gap ladder replaces the VOI recommendation, which KILL-GYM-02 can disable.
- A frozen, non-empty census of threshold-ruled cells; cells unset only by OPEN-OWN-11 are reported apart and not
  counted.
- No usable census means `UNMEASURED-KILLED` for the unresolved scopes.
- The E036 refinement: deadline kills versus event-triggered kills, and zero eligible opportunities kept distinct from
  missing evidence and from a measured miss.

**Kept.**
- The E036 FACT, which the review would have replaced with a DESIGN. I added the DESIGN as a second bullet.
- The original fallback ("the gym becomes a test planner … no virtual ranking for those atoms"), scoped to the
  affected atom and regime scopes.
- A full trigger restatement in §22.5, marked "trigger normative in §51.1". The review reduced the row to a pointer.

**Sections:** §22.5 KILL-GYM-01; §51.0 (dates table, E036 DESIGN bullet); §51.1 KILL-GYM-01; §51.3 (new
"silent ledger" bullet); App. K.

**IDs:** KILL-GYM-01 trigger and date changed (App. K updated).

### R1-cod_1-12 · Wholeheartedly agree

**Adopted.**
- DUR3 needs positive equivalence on a reserved, method-matched use-near holdout: discrepancy intervals inside sealed
  material bounds, plus a registered set of alternative mechanisms with the power against each.
- G-DUR-02 has separate frozen arms: (a) the C141 low-power world, where DUR3 refuses; (b) a powered identifiable
  switch that is flagged; (c) an honest control that passes; (d) the below-tested-T refusal tested apart.
- KILL-DUR-02 is dated at the first DUR3 attempt and no later than the G-WEDGE-05 review, with a scoped fallback.
- G-WEDGE-03 now points to arm (b).

**Kept.** The printed DUR2/DUR3 warning, which the diff replaced, and "Early arrival flags a channel change" and
"decisive detector" in the lowest-T holdout row.

**Added.** "Month 24 under a 24-month cap" for KILL-DUR-02, because G-WEDGE-05 does not exist under that cap.

**Sections:** §9.2 DUR3 row; §9.5 lowest-T row and new DESIGN paragraph; §9.8 G-DUR-02, KILL-DUR-02; §50.2
G-DUR-02; §50.4 G-WEDGE-03; §51.0 dates table; §51.1 KILL-DUR-02; App. K.

**IDs:** G-DUR-02 renamed "Two-channel Arrhenius world and detector liveness (§9.8)". KILL-DUR-02 trigger and date
changed (App. K updated). G-WEDGE-03 criterion clarified.

### R1-cod_1-13 · Somewhat agree

**Agreed and adopted.**
- A zero count of bug beads citing a CG gate is not evidence of gate failure.
- The trigger is now zero pre-fix CG catches among ≥ 1 eligible adjudicated defect: one in an already-required gate
  family that replays against its pre-fix revision.
- A missing audit → `UNMEASURED-KILLED`. A completed audit with no eligible defect defers the measured arm.
- KILL-VV-04 results are reported separately.
- CGR-08 records CI-caught defects as dispositions and publishes eligible-incident and catch counts.
- KILL-VV-01 uses frozen wedge keys, and an empty denominator cannot qualify.

**What I changed and why.** The review replaced B6's fallback with "keep registry … freeze added claim scope and
repair the affected battery". I kept B6's attribution and a sharper version of its consequence:
- The registry stops counting as gate-effectiveness evidence for the affected families.
- Those rows turn `ungated` until the battery is repaired and requalified, by a replayed pre-fix catch or a passing
  KILL-VV-04 re-audit.
- Added claim scope is frozen.
- Per-crate gates and the registry's admission, refusal, demotion and revocation checks stay active.
- "BET-04 adds the KILL-VV-01 freeze; both apply" stays.

Dropping the registry outright, as B6 wrote it, would delete the evidence that admission, demotion and KILL-VV-01
read; that is the review's valid point. Removing the consequence entirely would leave a firing kill with no bite.
KILL-VV-01 keeps "until the ratio holds", which the diff dropped. The §51.3 "two kills" bullet is kept and extended.

**Governance note.** §51.3 says changing a fallback takes an ADR. I treated this as a pre-adoption plan revision
(provenance "(R1 review)") and created no ADR. If the integrator considers the kill register adopted, the KILL-VV-05
fallback narrowing, and the fallback scoping in KILL-DUR-02 and KILL-GYM-01, should be recorded in an ADR.

**Sections:** §2 BET-04, BET-16; §48.10 CGR-08 (PD-59); §48.16 "Gates that never fire"; §51.1 KILL-VV-01,
KILL-VV-05; §51.3; App. K KILL-VV-01, KILL-VV-05, PD-59.

**IDs:** KILL-VV-01 and KILL-VV-05 triggers changed (KILL-VV-05 fallback narrowed). PD-59 extended.

## ID bookkeeping

**New registered ID:** FCHEM-GYM-JOINT-UNBUDGETED (§25.3, §29.6; App. K FCHEM 37 → 38).

**New local labels and types, not registered:**
- L12 in the §7.5 laundering catalogue.
- The types `ClaimAdmissionHandle`, `PredictionBody` and `AcquisitionMode`.

**Renamed gate titles (App. K updated):**
- G-GYM-09: "Late-ingest attack and acquisition witness (A-1)".
- G-RUNG-15: "MD lane decision: all-atom timing (B2 K2 restated)".
- G-DUR-02: "Two-channel Arrhenius world and detector liveness (§9.8)".
- G-DUR-04: "DUR4 fixed cohort, bound and stopping (§9.8)".

**Unchanged counts.** No G-, KILL-, OPEN- or INV- IDs were added or renumbered. The §50.0 gate total (162), the §51.0
kill total (56) and the App. K section counts for G (164), KILL (56), OPEN (109) and INV (120) are all unchanged.

**Pre-existing discrepancy, not mine.** §50.0 totals 162 G-IDs while App. K lists 164.

## Follow-ups for the Parts V–VII owners (not edited here)

1. **§35.1 row "specimen ids derive from the seal" and §35.2 "Specimen ids" bullet (`nonce_i = H(seal_hash ‖ i)`)**:
   derive nonces from the canonical prediction-body hash, H(domain tag ‖ body_hash ‖ i), as in §27.3 (F02).
2. **§35.2 "Same extraction" bullet and the §35.2 G-DATA-11 row** ("byte-identical on shared traces"): narrow them to
   fixture mode with synthetic origin preserved, and add that production measured ingest refuses the same payload,
   matching §50.1 and G-GYM-02 (F08).
3. **§37.5 G-WEDGE-00 row 6** ("Tests A-1, A-2 and A-9 pass"): this is the A-1 refusal fixture (the G-GYM-09 refusal
   arm). The witness positive arm is separate (§27.3) (F02).
4. **§37.5 G-WEDGE-02 row 3 and the J-B-04 row** ("against NULL-R"): use the frozen rule-undecidable subset, the ≥ 80%
   target plus a powered edge over the predictive baseline, and NULL-R compared only under §25.5's registered costs
   (F05).
5. **§37.5 G-WEDGE-04 row 4** ("≥ 14 independent clusters with zero failures … about 30–37"): replace with §10.5's
   registered G-CLM-05 design at the allocated αᵣ (F03).
6. **§37.5 G-WEDGE-06 row 1**: a CR-07-admitted bound meeting §9.6's enrollment, horizon and bound criteria; the worked
   59/59 case is 0.049508 (F04).
7. **§39.9 BET-08 row and §40.5 KILL-WEDGE-12 row**: align with §2 and §51.1 (predictive baseline; NULL-R under §25.5)
   (F05).
8. **§40.1/§40.2 month-36 rows, §34 "DUR4 needs ≥59 units" row, and the FCHEM-DUR-SERVICE-LIFE repair text in
   §38.7/§39.10**: add "and an admitted bound ≤ q_max at one frozen analysis (§9.6)" (F04).
9. **§44.3 row .8 (off-graph probes)**: note that the G-RUNG-15 all-atom timing case may run inside
   `probes/w7-md-pilot/` and names G-RUNG-15 (F06).

## Follow-ups touching Part IX (milestones and beads; another drafter owns it)

1. **M1 acceptance**: "G-GYM-01 and -02 (month 3)". G-GYM-02 is month 4 (M1) in §23.5 and §50.2, and G-GYM-01 has the
   same mismatch (F08).
2. **M1 kill/freeze row**:
   - KILL-VV-01: count against the frozen wedge keys.
   - KILL-VV-05: replace "no bug bead cites a CG gate" with the eligible-defect, pre-fix-catch trigger (F13).
   - BD-137: produce the CGR-08 reviewed list of eligible defects with pre-fix replay receipts. KILL-VV-04 is reported
     separately.
3. **KILL-GYM-01 moved from month 12 (M2) to month 18 (M3 exit)** (F11). Update the M2 kill rows, the month-12
   milestone row and BD-177 ("KILL-GYM-01 … measured" at month 12). Add a month-18 census bead with frozen task,
   candidate, arm and ladder manifests.
4. **G-RUNG-15 / KILL-RUNG-02** (F06):
   - Add a pre-month-12 bead for the frozen 30k-atom all-atom timing probe in `probes/w7-md-pilot/`.
   - BD-174 depends on that probe and records one of the four outcomes, including `UNMEASURED-KILLED` with no receipt.
   - The §54 decision table row "SR3 K2 decision" needs the no-receipt outcome.
5. **G-GYM-09** (F02):
   - BD-157 (month 9) adds the positive arm on fixtures under a test-only policy fingerprint.
   - Add a bead to enroll a live independent witness before month 18, with KILL-CLM-02 recorded against it.
   - Update the M3 kill text for KILL-CLM-02 ("no approved witness enrolled with a positive-arm receipt").
6. **Claim binding** (F01):
   - BD-050 (K-VER) adds the private `ClaimAdmissionHandle`, the canonical claim digest and the L12 transfer and
     revocation tests (G-CLM-04 M0 arm).
   - BD-151 (K-OBS) keeps K-OBS positive authority deny-all until A3 exists and adds the M2 L12 arm.
   - A K-PROMO bead at M4 adds the per-query binding.
7. **G-CLM-05 at M4 acceptance** (F03): replace "≥ 14 clusters … about 30–37" with the registered §10.5 design at the
   allocated αᵣ, for example 28/30 at 0.05, 38/41 at 0.025, and 29/30 at 0.025 being underpowered. Add a bead to
   register the ER-V design (frame, blocks, success predicate, p₁, power) before outcome access.
8. **KILL-DUR-02** is now dated at the first DUR3 attempt, no later than month 30 (month 24 under a cap) (F12). Update
   the M3 and M5 kill rows. BD-147 adds the four G-DUR-02 arms and the G-DUR-04 accept and refuse cases. Add a powered
   detectable-switch fixture by M3 for G-WEDGE-03.
9. **DUR4 at M6** (F04): add the bound ≤ q_max and the single frozen analysis. Add a month-0 enrollment bead if
   OPEN-OWN-08 sets 36 months, since a 36-month horizon needs units from month 0.
10. **BD-160 (G-GYM-07)**: the conditional-validity argument and executable checks of draw commitments, α debits and
    retirement, with the 2,000-campaign run as a regression arm (F07). BD-104 and the G-GYM-10 fixture add the
    single-random-world grid case.
11. **BD-091 (G-GYM-04)**: the two-table accounting criterion. Add grid tests for empty-grid refusal
    (FCHEM-GYM-GRID-INFINITE) and for FCHEM-GYM-JOINT-UNBUDGETED with the ten-interval negative control (F09).
12. **BD-154, BD-155 and BD-171** (NULL-R, K1, J-B-04): NULL-R as a cohort selector, compared only under §25.5's
    registered cost. K1 runs against R∅, with NULL-R under §25.5. The Part IX narrative line "its screen must beat
    NULL-R at M2" needs the same change (F05).
13. **BD-167 (G-DATA-11)**: fixture mode with origin preserved, plus a production-ingest refusal test (F08).
14. **Registry beads (WP-28)** (F10):
    - Candidate-bound `gate_evidence` receipts.
    - Rule 2's stale-evidence negative control (PD-52: changed implementation, unchanged test names).
    - Rule 6's refusal of unsupported classes.
    - CG0-11's rational and irrational gel-point fixtures with root enclosures.
