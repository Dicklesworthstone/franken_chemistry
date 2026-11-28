# X4 · Cross-examination of B3's chemistry gym

| Field | Record |
| --- | --- |
| Assignment | cod_1 · X4 · RS-20261127-how-should-frankenchemistry-be |
| Target | `analyses/B3_gym.md`, 729 lines, SHA-256 `5e870888deeb2ea548ebb442545a8a22ec0d6024adaccad9efbee0c16ed85882` |
| Read | Phase 5 marching order, B3 in full, question of record, MOR_CASE in full. B1/B2/B4/B5 sections consulted for integration only. |
| Source pins | B3's FrankenSim pin `6383b27aa3`, read at live HEAD `0b3e064440`. Scoped diff from B3's pin was empty for matdb, maturity, kitchen plan, instrument holdout fixture and the evidence/IR/VOI/V&V/session/race contracts checked. Robotics precedent at B3 pin `5cc48c94` versus inspected `a19511de`; checked plan unchanged. asupersync `f7ef0be32` and fastmcp_rust `83e91863`. |
| Receipts | B3 line references below use the target file. FrankenSim paths use `/Users/jemanuel/projects/frankensim`. Read-only source and corpus inspection and in-memory arithmetic. No Rust builds, physical measurements or Cargo relock. [U] marks unsupported science/implementations outside this audit. |

Keep protocol runs and typed studies. Ship a deterministic evidence-gap planner and gate VOI on an acquisition model and comparative results. Bind realized exposure and assay identities, keep model traces out of physical confirmation, and replace the modulus-based tack acceptance rule.

## 1. Locator audit

| # | B3 assertion and locator | Result | What the check supports |
| --- | --- | --- | --- |
| 1 | B3:36, E008, maturity ceiling | **VERIFIED** | Registry tally is 10 L1 and 17 L2. `docs/MATURITY_LEVELS.md:44-75` requires an oracle at L2, interface-crossing exercise at L3, and external registered data, stated coverage and model discrepancy at L4. |
| 2 | B3:36, physical cap is always Estimated | **VERIFIED**, narrow scope | `crates/fs-vvreg/CONTRACT.md:117-124,805-807` and `crates/fs-vvreg/src/lib.rs:907-927` give that cap to an admitted **citation receipt** in the current slice. A locally authored prediction registry cannot raise that cap by declaration. The result does not establish that every future physical-validation workflow must be owned by the gym. |
| 3 | B3:34, robotics' 41% exploit | **VERIFIED** as precedent and arithmetic | Robotics plan lines 12887–12895 uses the diagonal of a box friction cone as a planted test. The excess is √2−1 ≈ 41.4%. This is a geometry example, without evidence of a measured exploit rate for chemistry. |
| 4 | B3:38 and :449, MR47 prohibition | **VERIFIED** | `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1447-1464` asks for one bounded sourced mechanism and explicitly excludes service-life inference from one test or a constitutive formula. |
| 5 | B3:62–80, corpus counts and listed families | **VERIFIED** for the literal queries | Reproduced all 15 pairs of row/directory counts and the membership lists in §1.1. These are line hits. A hit can be a note, key, parameter or observation. No physical applicability inference follows. |
| 6 | B3:82, :86 and :693, from grep to absent coating modulus | **WRONG** as a corpus-wide absence inference | Six executable varnish packs encode fitted film moduli as `varnish_e0/einf/alpha/beta/tau`, invisible to the literal key scan. `docs/VIOLIN_VARNISH_PHYSICS.md:3-19`, `data/matdb/seed-v1/varnish-oil-copal-lammlein2021-s1/manifest.tsv:10-19`. Their 20 Hz–20 kHz, 20 °C reference domain is irrelevant to a ~1 Hz aged soft-touch coating query. The matched-target conclusion survives. |
| 7 | B3:90 and :475, kitchen baseline and 25% rule | **VERIFIED**, design precedent | Kitchen plan lines 453 and 461 require mandatory nulls and at least a quarter of **loads/setpoints** untouched during card assembly. It supplies no generic per-specimen split or measured utility for B3. |
| 8 | B3:110, racing and cost alternatives | **VERIFIED** as existing parts | `crates/fs-race/CONTRACT.md` heading and purpose describe anytime-valid sequential comparisons driving cancellation. `crates/fs-voi/CONTRACT.md:21-45` gives deterministic scoring of admitted models. Presence of primitives does not certify chemistry sample efficiency. |
| 9 | B3:121–133, known condition axes and standards mentions | **VERIFIED** on the stated filters | 259/991 manifests and 380 matching TSV lines; all named counts reproduced. The abbreviated leading counts skip the 20 density-temperature flags. The BISCO manifest lines 26–30 list strain, dwell and separate known/unknown recovery axes. A known-axis flag is not a protocol identity. |
| 10 | B3:135, :139, matdb observation shape | **VERIFIED**, structural precedent only | Hongda's `properties.tsv:2` names a fitted axial Prony model and explicitly identifies its measurement context. `crates/fs-matdb/CONTRACT.md:119-124` and `src/lib.rs:766-793` bind an artifact and free-text method and specimen. The actual ID is `ObservationId`. Neither source makes an arbitrary virtual property vector a physical observation. |
| 11 | B3:150–154, closed registry | **VERIFIED** | `crates/fs-ir/CONTRACT.md:962-994` confirms closed stable signature tokens, lowering dispatch aligned with the registry, and the current limited catalog. A B3-owned extension must stay local until accepted upstream. |
| 12 | B3:162–170, anchor tally and citation-only inference | **VERIFIED** tally; **WRONG** authority inference | 99 directories, 579 uncertainty rows, 18 rows not marked `unstated`, 99 directories with an observation row. `crates/fs-matdb/src/lib.rs:1024-1043` attaches observations **per claim**. Directory-level presence neither proves the queried claim has an observation nor matches method, state or artifact. The scan found no stated-uncertainty anchor for the selected flagship pairs. It did not exhaust all re-encodings or archives. |
| 13 | B3:172, :186, budget/requirement API | **VERIFIED** | `crates/fs-evidence/CONTRACT.md:158-195` has eight absolute-unit terms, sourced named unknowns, conservative bands, and touch-is-Indeterminate. A finite plausibility bound leaves the term Unknown. It is not a measured uncertainty or a qualification receipt. |
| 14 | B3:187–190, :456, ranking and Test | **VERIFIED** arbitration; **WRONG** as a turnkey purchase/STOP policy | `crates/fs-voi/CONTRACT.md:27-45,118-130` and `src/lib.rs:445-547` require caller-provided action values and costs and return per-unknown rankings or Unpriced. Global `recommend` consumes a separate design-estimate problem. `Test` is an evidence-action class for model uncertainty, not automatically a lab service, price or action that resolves it. |
| 15 | B3:249, :256, robotics invalid physics and rank agreement | **VERIFIED** as documented policy | Robotics §§23.3 and 23.19, lines 12445–12450 and 12964. Invalid work stays in counts and has zero weight in policy updates. Selection/discard without qualifying rank evidence is explicitly refused. |
| 16 | B3:377, :515, `estimate()` | **VERIFIED**, scope narrower than budget | `crates/fs-session/CONTRACT.md:239-250` returns quantile wall time/memory/energy, unmodeled operators and weakest cost authority. A p90 estimate is neither a deadline nor a computed price for a new chemistry job or lab event. |
| 17 | B3:276–279, runtime split | **VERIFIED** pins, **WRONG** to equate lock rows with linkage | `fastmcp_rust/Cargo.toml:42-44` pins 0.6.2 and its toolchain file pins the August nightly. FrankenSim's July pin and path patch are real. See §6 for the committed lock, current dirty lock and scoped independent closure reads. |
| 18 | B3:350, claim taxonomy | **VERIFIED** count, **WRONG** fallback as authority | `crates/fs-evidence/src/claim_class.rs:9-26,86-98` has eight variants. `StatisticalObservableWithModelEvidence` is an evidence regime of `LongHorizonMeanLoad`, not the type of experimental rank agreement or anchored comparison. Use local outcome tags. |
| 19 | B3:358, :614, out-of-band refusal | **WRONG** as an intrinsic Prony guarantee | `crates/fs-material/src/visco.rs:21-27,805-834` documents scoped `LoweredModel::modulus_checked`. Bare `GeneralizedMaxwell::modulus` at lines 484–492 returns a tuple and owns no band. Keep the analytic fixture and exercise band refusal through the correct wrapper or source guard. |
| 20 | B3:359, :361, only two-parameter kinetics | **WRONG** as a solver limitation | `MOR_CASE.md:87,89` separates the `kinetics-v1` importer from runtime and constitutive cards. `crates/fs-thermochem/CONTRACT.md:3043-3082` describes gas-kinetics falloff over Arrhenius branches, and kitchen oil `constitutive.tsv:14,30` includes distinct moisture modifiers. Still no specified coating/TGA degradation closure or admission here. |
| 21 | B3:210, :475, :478, :645, virtual lanes | **VERIFIED** antecedents and arithmetic, **UNVERIFIABLE** chemistry performance | Robotics lines 13873–13900 and 14041 give the independent null arithmetic, shared claim-family spending, disjoint clusters and a rejection cutoff plus a **power** control. Instrument fixture `data/instruments/held-out-notes.json:4` states 0.25. No chemistry simulator qualification has run. |
| 22 | B3:360, :640, :682 and :685, expected M1 behavior | **WRONG** if read as admitted current endpoint support | Hongda `properties.tsv:2,6-16` is an axial fit at precompression, with unknown test T/RH/pressure and no independent admitted recovery data. PCM fixed-mass calorics exist (`crates/fs-material/src/phase/composite.rs:1-17`), but correspondence to the target coupon and thermal contact is open. |
| 23 | B3:506, Five Explicits | **VERIFIED** | FrankenSim plan lines 551, 563 and 582 give the operation identity, idempotency, budgetable dry run and the five fields. That does not implement a chemistry compiler or transport. |
| 24 | B3:433 and :693, Dahlquist as a no-tack requirement | **WRONG** as a decision rule | E040 is [U] and a PSA screen. Primary probe-tack results report different determinants for maximum stress and debonding energy under actual probe and rate conditions. The bulk-modulus rule supplies no surface measurement or decision transfer for aged PU. [Lakrout, Sergot and Creton, original study](https://doi.org/10.1080/00218469908017233) [U locally, publisher/author descriptions checked]. |
| 25 | B3:354, :358–364, named test standard relations | **UNVERIFIABLE** | B3 supplies `InspiredBy` and marks the editions [U]. No exact clauses, permitted deviations, operating points or interlaboratory equivalence are qualified here. Keep the explicit default. |



### 1.1 Executed reproduction

**Corpus.** Repeated B3's case-insensitive recursive `*.tsv` line scan via `Path.rglob` plus one regex test per line. Counted parent directories of matching files. For selected anchor directories counted all `uncertainty<TAB>` rows by the tag in field three and any `observation<TAB>` row. Exact output in B3 query order:

```text
storage_modulus 13/5      loss_modulus 9/3         glass_transition|\btg\b 12/5
latent|fusion 209/81     compression_set 18/7     effusivity 0/0
thermal_conductivity 604/290                      specific_heat|heat_capacity 602/261
\btack 0/0                prony 327/2              wlf|shift_factor 0/0
diffusiv 259/28          permeab 160/75            hydrolysis 39/24   oxidation 95/44
anchor directories 99    uncertainty rows 579    stated rows 18    directories with observation rows 99
```

The 18 were 13 in the Arundo moisture dataset, 2 in feline fold rheometry, 1 in human fold cover shear and 1 in each of the Hastelloy X/carbon-paper and SS304/carbon-paper contact packs. Top condition flags by row count: moisture 122, pressure 118, test T 103, T 72, test rate 62, density T 20, orientation 17, test method 13, measurement method 12. Cure history was 11 as reported. The query has neither a semantic material predicate nor a denominator of all required atoms.

**Numbers.** Python math/Decimal/Fraction replays gave GF-1 5.5/4.5/0.81818, GF-2 240 kJ/kg and 26.5 °C, GF-3 0.3894003914, GF-4 272.727 and 285.714 K, GF-5 400.908 and 115.222 mol/m³ using G = ν_mol R T. B3 writes k_B, which requires number density. The calculations verify fixture arithmetic. GF-2 contact parity needs a declared early-time/ideal-contact interval. Scan integration needs a specified baseline and window. 7,500 Prony branch evaluations is correct, with no measured protocol cost.

**Power.** Independent null attempts give 1−.95^14 = 0.512325. The 500-request alpha sum is 500/501 of α. For Binomial(2000, .05), upper tails at 123 and 124 are .01228165 and .00953258. The cutoff is a non-rejection screen. Repeating a fixed test on identical data gives perfectly correlated outcomes; >99% on reused points needs the explicit planted driver.

**Cost.** B3's rate/step/throughput [U] gives 41.7–4,166.7 core-hours, as rounded. At 40 core-h, 100,000 trials take 4 million core-h or 4.76 years on 96 continuously used cores, and 100 take 41.7 h. 400,000 × 410 = 164 million combines an illustrative speed (robotics line 12490) with a separate published runtime (line 443). It is no measured PPO denominator.

## 2. Attack the surviving designs

### C · The protocol atom survives as an execution and comparison record

**⊘ Protocol identity does not prove comparability.** B3:415's `:after ProtocolId` can select an aborted run, another lot or a different recharge state. B4's wet→hot reversal has equal dose and different outcome. Bind readout to the actual run receipt, ordered checkpoint and sample lineage, with method, probe, preparation, frame/basis and realized route. Same nominal ambient RH need not imply the same specimen moisture. B4:90–105 and `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1431-1443`.

**✂ Two distinct counterexamples fire C's current implementation test.**

1. **Hongda parity replays a fit.** B3:640 uses an axial branch fit with no raw storage/loss trace or independent recovery artifact in the pack. Use it for source-bound evaluator parity, and use independent synthetic raw traces to test both extraction backends. Real parity requires a licensed raw trace, matching specimen/method and uncertainty. Refuse skin-temperature shear use until its mode, bias and environment are supported. `data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv:2-16`.
2. **G′ is the wrong acceptance endpoint.** Holding the bulk spectrum constant while changing the oil film or counterface can change required tack judgment. Use a scoped probe endpoint (pull-off, work per original area, residue or failure mode). Retain modulus as a softness/mechanism covariate. No present adhesion owner supports the proposed virtual transfer. `crates/fs-tribo/CONTRACT.md:2016-2028` and B4:170–175.

**The protocol atom survives.** It records the scope and ordering a bare point query loses, even with an ideal instrument. Start with wedge-specific drivers and measured-only endpoint records where needed. BET-G1 should compare ideal/realistic instrumentation on independent traces at stated tolerances and cost; merely changing a verdict can reward a worse model.

### D · Typed studies survive as a carrier after narrowing the compiler contract

**† Kill generic lowering as a default.** The closed registry has no chemistry nouns. No cited fs-session path accepts staged chemistry, hazard/refusal branches or scoring a held-out experiment. Native fs-session links fs-exec and fs-ledger (manifest lines 16/20). Reuse its identity/error pattern and lower specifically supported operations to B1's worker with checkable modes, budget, cancellation and receipt. Unknown operations refuse.

**The carrier survives.** Start with canonical JSON AST plus schema/registry, defer second syntax until it round-trips with identical semantics. Hash the body excluding its supplied ID, version normalization and bind extraction fixtures. Separate ProtocolId (procedure), TaskId (decision and authority), StudyId (candidate assignment/model/attempt) and RunReceipt (what executed).

### F · Evidence-gap tracking survives. Purchase optimality and automatic STOP are unearned

**✂ Fire the interface assumption.** The per-requirement API filters supplied action scores by uncertainty kind. That is neither calibrated utility nor specimen/assay targeting. Its global EVPI STOP is a separate design-estimate API. Take equal-priced tests A/B. In state H only A saves 10 loss units; in L only B does. Identical reported gap and costs yield values 9/1 if Pr(H)=.9 and 1/9 if .1. Margins alone cannot choose. Complementary or shared observations also defeat one-score-per-kind scheduling. `crates/fs-voi/src/lib.rs:517-547`.

**DESIGN correction.** Start with a deterministic gap ladder. Bind actions to named unknown witnesses, specimen and assay. Lab-sheet rendering is a request artifact; only later admitted evidence can change a verdict. Preserve explicit STOP, exhausted, unpriced and no-action terminals. Unlock value-based buying after calibrating outcomes, loss and comparable cost/effect, with scope and uncertainty on all inputs.

**Pilot repair.** Compare fixed ladders and `heuristic_choice` on the same sealed cases. Freeze loss, effects, costs and stopping rules. Count unresolved, refused and false decisions and charged failures, and compare cost at equal coverage/error. A synthetic win earns an acquisition-policy study. Real purchase benefit remains untested.

### E · A contrast is a conditional result, never a back door to authority

**✂ Sign and magnitude differ.** If the anchor measures 1,000 and solver outputs 100→101, the anchored point is 1,001. A real 1,100 still gives correct rank with a threshold-scale error. Bind same rung/protocol, independent empirical residuals and joint uncertainty including the anchor, with tie/censoring policy. Missing covariance needs conservative bounds or an abstention. No flip probability for an ordinal result without calibrated errors. Twenty pairs is a pilot floor. Require a controlled, powered grouped rank test for discard and a separate magnitude gate for numeric threshold use.

**⊘ Scope.** B2 Prior and Rank grant different permissions. Intersect applicable permissions at the endpoint. Keep comparative outcomes local until the upstream doctrine has a genuine mapping; finite plausibility cannot turn Unstated into a measured uncertainty.

## 3. Check what was killed

- **A — uphold.** The varnish counterexample invalidates the broad absence claim. Card-only still omits candidate interventions and matched acceptance data. Keep it as an observation lane and matched baseline with equal access to source data, continuum, costs and refusal policy. Count missing predictions.
- **B — uphold.** Independent candidates support whole-study comparison. Physical control and evidence acquisition have state, so the argument does not exclude a control benchmark or acquisition policy. Keep actual observable state, reset/actuation semantics and equal-compute baseline as annex prerequisites. Capsule integrity and foam rise remain model gaps.

## 4. Requirements, qualification and exploitation tests

**Grid and scorer.** For m(x)=(x−1/2)²−1/100 the grid {-1,0,1} gives {56/25,6/25,6/25}; at 1/2 m=−1/100. OPEN-GYM-8 bars continuous inference, so attack fails if scope is enforced. Serialize the declared discrete grid or require verified range coverage. Admit categorical/path-level joins separately. Define interval and tri-state negation, conjunction and existential witnesses, polarity, equality/inconclusive policy and shared uncertainty.

**Authorization and physical qualification.** One can test first, use the results, seal a fitted prediction, then ingest the old raw file. That passes B3:595's ledger-order test. Require independent acquisition/pre-access commitment or proved blinded holdout, specimen/protocol lineage, authority, preregistered coverage and discrepancy. `Color` is a declaration and `AdmittedColor` needs an authenticated verifier (fs-evidence CONTRACT:1153–1178). Reject forged Color, late-ingested known assay, leaked calibration and wrong endpoint before attempting L4. Ten seals measure throughput. Ten independent zero failures give a one-sided 95% exact failure upper bound ≈.259, without claiming reliability for repeated cycles on one specimen.

**Virtual confirmation.** Alpha sums control across conditionally level-valid requests. `fs-eproc` requires bounded, predeclared support and a conditional null (CONTRACT:9–23,52–63). Distinct points can share fitted model, lot or solver and need cluster-aware inference. Freeze family, pair unit, hypotheses and loss before draws. Only receipt fields leave confirmation, including across explain/trace/error surfaces. Atomically spend once per committed request across users, retries and cancellations. Always-refuse passes B3's null-only gate. Restore robotics' power control and add planted leakage/reuse cases.

**Detectors and coverage.** Finite-band KK needs specified tail/model support. Keep changed extraction as a predeclared sensitivity or new endpoint. Derive minimum fractions from documented support/sensitivity, not a global floor. Distinguish inapplicable conservation audit from zero residual. Preserve full assigned denominators and compare asymmetric invalid/out-of-domain rates on the null and tested arms. Cheap admission runs for all before selection; expensive perturbations for declared finalists. Diagnostic measurement spend can resolve a flagged ranking without promotion.

**Budget and outcomes.** p90 preflight cannot enforce runtime caps. Independent repetitions each at p90 have 1−.9^100≈.99997 probability of ≥1 overrun. Require hard resource envelopes and charge failures/retries. Separate run completion/cancellation from per-endpoint Indeterminate or decision; one trace can feed multiple endpoints. Scope replay to proved backend/ISA/toolchain/settings, verify common-random-number alignment and distinguish exact arithmetic from rigorous interval enclosure.

## 5. Interface reconciliation · B3 only

| Seam | Incompatibility and disposition |
| --- | --- |
| B1 ownership vs B3:261–272, :458 | B1:316–332 and :397 split protocol descriptions, worker drivers, runtime Cx, ledger and provenance. Keep one owner per concern. Avoid native fs-session/fs-ledger in the main gym graph pending closure admission. |
| B1 wire/corpus vs B3:285–343, :543, :671 | B1:430–447's specimen/model/protocol hashes and pack/sidecar cannot return raw traces, executed stage/history and per-item failures. Add a bounded typed receipt/trace extension. B1:369 permits computed zero-observation artifacts and B2:284 excludes assimilation; keep those outside the measured catalog. |
| B2 slots ↔ B3:366 and UA-5 | B2:246–289 slots authorize inputs under use/mode/frame/domain constraints. Consumption does not qualify the assay. Share a permission and applicability registry. Keep missing WLF/Tg behavior fail-closed or admit a sourced external law under B1's ratchet posture. |
| B4 identity ↔ B3:320, :374–375 | B4:90–107 separates realized lot/route and state. Join checkpoints, not only `SpecimenId`. Canonical mass basis and source conversions apply. Achieved cure/crosslink morphology is an observation or prediction; edit the controlled inputs. Define edit-class policy over the actual representation. |
| B4 authority/durability ↔ B3:432, :684 and :693 | Preserve provenance, separate numerical/color/endpoint claims, use direct tack evidence and distinguish finite recovery from permanent set. Service equivalence needs B4 R3/R4, subject to achieved mechanism validity and use scope. |
| B5 first wedge ↔ B3:215, :359–362, :640 | Align three ideal forward protocols on matched coupon inputs. B5:366's Tg descriptor is a screen, distinct from measured DSC or in-regime DMA. Mark fit replay, unsupported conditions and later physical compression-set qualification distinctly. |
| B5 splits/nulls ↔ B3:475, :647 | B5:289–300, :366 gives cohort-specific rules (including 15% blind PolyMetriX and several nulls); B3 uses 25% specimens and a 20-pair pilot. Freeze claims and grouped partition units per study, distinguish descriptive holdout from independent experimental evidence, and share nulls and eligible denominators. |

## 6. E011 lead · Narrow verification

Read directly using `git status --short -- Cargo.lock`, `git diff --numstat -- Cargo.lock`, `git show 6383b27aa3:Cargo.lock`, `git show HEAD:Cargo.lock` and direct lock inspection. Results: ` M Cargo.lock`, +285/−89. Both committed locks have **one** 0.6.2 row with no registry source entry; current working lock has 0.6.2 registry and 0.7.0 path. `Cargo.toml:200-201` patches the path and the constellation lock still states 0.5.0. No “two linked” conclusion follows from those rows.

Static recursion of the four manifests gives eight normal dependencies including the roots: fs-blake3, fs-evidence, fs-ivl, fs-matdb, fs-math, fs-obs, fs-qty, fs-thermochem. No build scripts or asupersync. Nightly feature at `fs-qty/src/lib.rs:20`. Parsed existing B1:34 scratch locks: L1 zero asupersync, L3 unpatched 0.7.0 path plus registry, patched L3 one 0.7.0 path. The latter proves that resolution only. No fresh-root Cargo run. fs-session and fs-material pull runtime via fs-exec and fs-fft, respectively. The MCP split still isolates FastMCP's independent 0.6.2 pin.

## 7. Disposition and adjudication

| ID | Target verdict/design | Disposition | Decisive evidence | Plan action |
| --- | --- | --- | --- | --- |
| H-B3-A · bb-v47 | Kill as gym; null survives | **UPHOLD** | Literal corpus gaps and no matched design interventions persist after correcting varnish false negatives. | Keep strongest matched null, permit observation-only uses. |
| H-B3-B · bb-5h8 | Kill as unit; annex | **UPHOLD** | Independent candidates support whole-study comparison; MD/PPO multiplied estimates are [U]. | Optional stateful benchmark and optimizer adapter after measured benefit. |
| H-B3-C · bb-9qn | Survive amended | **AMEND** | Same protocol hash can attach different realized states. Hongda is a fit and G′ fails tack. | Bind executed predecessor, assay, observation origin and conditions. Narrow wedge. |
| H-B3-D · bb-olb | Survive as IR carrier | **AMEND** | Closed fs-ir registry and native session executor/ledger closure. | Canonical AST and bounded Worker OpCodes first. Defer second syntax and general lowering. |
| H-B3-E · bb-7zf | Downgrade, claim form remains | **AMEND** | Right sign can coexist with wrong magnitude; 18/579 gives no matched anchor on the inspected pairs. | Separate ordinal skill from absolute calibration and retain uncertainty/refusal. |
| H-B3-F · bb-e4z | Survive | **DOWNGRADE** | Inputs to `recommend_unknown_resolutions` already require value/cost; B3 supplies no calibrated loss, action-effect model or chemistry STOP rule. | Ship deterministic gap planner. Require independent pilot before value-based scheduling. |
| Endpoint acceptance | Full budget, G′ no-tack example | **AMEND** | Q-001 and MR47 need actual scoped endpoint; evidence cannot cure a wrong QoI. | Direct assay or refusal; G′ diagnostic only. |
| Conditions and scorer | Finite grids; never train on verdict | **UPHOLD** with OPEN-GYM-8 enforced | Exact between-grid counterexample. | Serialize discrete scope, all outcomes and calibrated/enclosed decision support. |
| Physical qualification | Positive admission via prediction seal | **AMEND** | Ordered ingestion can conceal pre-seal measurement access. Raw Color is publicly constructible. | Verify independent acquisition/blinding and trusted promotion. Deny-all until admitted. |
| Virtual qualification | Sealed variants and alpha | **AMEND** | Conditional-null and clustered support needed; always-refuse passes current null-only gate. | Add power, anti-leak, per-family budget and replay tests. |
| Anti-exploitation | Finalist perturbations and fixed controls | **AMEND** | Blanket audits and selection-only data miss invalid/out-of-domain denominators and (G′/G″) need supported tails/model. | All-run guards plus targeted sensitivity, both-arm accounting. |
| Budgets, outcome and determinism | p90 preflight, one outcome, C0–C4 | **AMEND** | Quantile isn't cap; one run can contain different endpoint verdicts. | Charge true attempts, scope Cap/Cancel and determinism to backend and record. |
| CLI/MCP/process seams | One verb registry, isolated MCP | **UPHOLD** with narrowed dependency premise | FastMCP pin real; worker still separately gated. | Same authorized dispatch and refusal schema; hold preview threshold claims behind run receipts. |

### Decisive premises for the adjudicator

1. Read Hongda's observation row and run the measured-raw versus fitted-branch fixture. Confirm only the latter is available and a 32–34 °C shear query refuses.
2. Put two actual exposure receipts behind the same protocol hash, one wet→hot and one hot→wet, and require distinct readout binding and cache identity.
3. Run an equal-G′, different-counterface/contamination pair through the no-tack rule. Confirm the design either requires probe results or returns a typed refusal.
4. Read `fs-voi/src/lib.rs:517-547` and pass one flipping unknown with no caller action values. Confirm Unpriced and no EVPI status.
5. Attempt pre-acquired-but-late-ingested measurement and raw caller Color promotion. Require the trusted verifier to reject both despite accepted checksum and order.
6. Try the three-point margin witness and a recycled shared batch/variant through qualification. Require bounded grid scope, correct cluster accounting and a planted positive-power control.
7. Trace one real B1 worker operation from the local IR and B2 SlotClaim through B4 specimen state to a reply and B5 partition. Verify that an unsupported assay or unequal source state refuses without misclassifying a model trace.
8. Recheck committed versus working `Cargo.lock`, the eight normal manifest edges and FastMCP pin. Evaluate both main and worker package IDs before accepting any in-process move.

**Bead receipt.** Six X4 annotations verified in br and its JSONL export. Each preserves the original B3 description and verdict state.
