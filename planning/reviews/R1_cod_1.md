# FrankenChemistry plan review · R1 · cod_1

Reviewed `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 8,799 lines. SHA-256
`8cf1bf4d9d9da801a8da91b0a5ed06fcc8ffdebf82af436cc2301fa448ad1f88`. I read Parts II, III, IV and VIII in full and cross-checked Parts 0, I, V–VII and Appendices A, E, J and K at the relevant points. Part IX was outside scope. Upstream source checks used read-only `git show` at the plan’s evidence snapshot `fc82b4ab2ecdd38a47aab309cd0e8321953a50dc`.

## 1. Verdict

The plan has a sound separation of measurement, model output and verification, with useful defaults for uncertain material properties. Its positive authority and statistical qualification are underspecified for implementation. The most important change is to make every positive verdict resolve a current, claim-bound receipt for the exact endpoint, state and permitted use, with an executed promotion test where required. Today a valid authority handle can be attached to a different claim in the sketch, and several gates can claim success without evaluating the population or proposition they authorize. The tests should demonstrate that an honest result passes under the same policy that rejects the planted failure.

## 2. Findings

| ID | Severity | Section | Problem | Fix |
|---|---|---|---|---|
| R1-cod_1-01 | critical | §6.3–§7.7 | A genuine admission is detachable from the claim it authorizes. | Bind a private admission handle to the canonical claim and recheck it at every use. |
| R1-cod_1-02 | critical | §7.1–§7.2, §27.3, §35.1, §51.1 | The observation route bypasses the witness default and the timing gate can pass by refusing everything. | Require a scoped positive witness test and specify the two acquisition orders. |
| R1-cod_1-03 | critical | §6.5, §10.4–§10.5, §50.2 | ER-V can certify on a fixed success count and lacks a definition of a cluster success. | Use the exact test at the allocated α and seal the unit, success event and power design. |
| R1-cod_1-04 | critical | §9.2, §9.6, §49.3, §50.4 | A DUR4 count can pass without a small enough failure bound on the enrolled cohort. | Freeze the enrollment, horizon and one-look decision, then admit the computed bound. |
| R1-cod_1-05 | high | §12.5, §15.4, §25.5–§25.8, §50.2 | NULL-R abstains on every pair used to compare it, and an ordinal test can grant a numeric delta. | Score a fixed decision comparator on that subset and require a separate magnitude test for numeric use. |
| R1-cod_1-06 | high | §17.3–§17.7, §44.3, §50.2 | K2 requires all-atom evidence before the planned code that could produce it exists. | Scope a distinct pre-M3 probe and make the K2 outcomes explicit. |
| R1-cod_1-07 | critical | §27.2, §50.2 | Fresh grid points and an alpha ledger do not prove the adaptive tests are valid. | Declare the world-level estimand, require conditional validity and use simulations as regressions. |
| R1-cod_1-08 | critical | §23.5, §35.2, §50.2 | Parity gates require a fitted coefficient pack or synthetic trace to enter measured ingest. | Test evaluator parity, synthetic extraction parity and physical trace parity on distinct paths. |
| R1-cod_1-09 | high | §25.2–§25.6 | Per-cell uncertainty and an undefined grid can become a simultaneous qualification. | Require nonempty grids and a joint budget or explicit pointwise scope. |
| R1-cod_1-10 | high | §48.12, §49.1–§49.4, §50.0 | A row can go green using stale evidence references or an unrecognized obligation floor. | Require candidate-bound evidence and a total, fail-closed obligation map. |
| R1-cod_1-11 | high | §22.5, §51.0–§51.3 | The gym kill has two dates and uses a research lane that can be disabled. | Use the deterministic ladder and freeze a nonempty, threshold-rulable census. |
| R1-cod_1-12 | high | §9.5, §9.8, §50.4, §51.1 | DUR3 can treat a powered non-rejection or a common temperature refusal as successful validation. | Require positive equivalence at a reserved holdout and separate detector, refusal and policy tests. |
| R1-cod_1-13 | high | §48.10, §51.0–§51.3 | A quiet incident ledger can delete the claim registry that other gates need. | Use a measured catch denominator and freeze scope while keeping the registry available to demote claims. |

## 3. Proposed revisions

### R1-cod_1-01 · Bind admissions to the claim they authorize

The sketch publishes the evidence, subject, rung and authority as fields on the same mutable record. GR-4 also grants from an ER-V tag. The pinned upstream `AdmittedColor` is cloneable and exposes its receipt. Its verifier sees a colour and row receipt, and the call has no argument for FrankenChemistry’s claim or consuming query. An authentic handle for A can therefore be attached to B in the proposed local representation unless every use checks what the handle authorizes. A test with a caller-minted colour or a forged receipt misses this case. K-PROMO also needs an explicit scope because its receipt certifies a model in a regime, while the raw supporting observations and the prediction it authorizes are different records. [Plan §6.3–§6.7 and §7.1–§7.7](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L738), [FrankenSim at fc82b4ab2e, admitted.rs:130–136, 216–282](../../../frankensim/crates/fs-evidence/src/admitted.rs#L216).

Construct the handle after checking one canonical claim digest, excluding its authority fields to avoid a self-reference. For K-PROMO, resolve an active model-regime receipt and bind the exact derived query to it after checking its revision, inputs and scope. A field mutation, mixed checkpoint, superseded dataset or out-of-regime query cannot reuse that decision. Assert the same behavior when authorizing a verdict or exporting a passport, including on composed claims and on trusted in-process paths. Keep experiment traces Computed or Measured according to origin.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -708,8 +708,8 @@
 |---|---|---|---|
 | Upstream types | **DESIGN.** `Evidence<T>`, `Color`, `AdmittedColor`, `NumericalKind`, `ValidityDomain`, `ClaimClass` are used unchanged; no local colour, ladder or validity type | A parallel ladder duplicates owner code (loss 4) and forks tested semantics | R004; C148; R1 §4.3 |
-| Origin | `Computed`, `Calibrated`, `Measured`; only `Measured` can back a positive colour | Where a number came from bounds what it can become | R1 §4.3; NL-06 |
+| Origin | `Computed`, `Calibrated`, `Measured`. Origin is immutable. A model-free Computed claim may carry K-VER, a Measured observation may carry K-OBS, and a model prediction may carry only a claim-bound K-PROMO grant. | Where a number came from bounds what it can become | R1 §4.3; §7.1 |
 | Form | `Prior`, `Ordinal`, `AnchoredContrast`, `Absolute`, `MechanismDiscrimination`, `NoUsefulBound` | Uncalibrated outputs are useful as forms, not as new colours | DR-X4-3; meta §1.1 |
 | Permission | `SeedPrior < Rank < AnchoredDelta < AbsoluteThreshold`, granted by `fchem-claim`, intersected at every endpoint | A provider that declares its own use class launders by assertion | DR-X3-05 |
-| Colour | Computed records carry an `EstimatedDeclaration`; positive authority is `Option<AdmittedColor>` | `Color::Validated` is publicly constructible | DR-X1-3; `fs-evidence/CONTRACT.md:1155-1162` |
+| Colour | Computed records carry an `EstimatedDeclaration`. Positive authority is carried by a private `ClaimAdmissionHandle` resolving to upstream `AdmittedColor` for the canonical claim and query. | `Color::Validated` is publicly constructible | §7.3 |
 | Evidence rung | ER-N, ER-E0, ER-E1, ER-V | Two rungs above "computed" must be named separately | C121 |
 | Maturity | L1–L5 label capabilities, never claims | Rank skill is a permission, not a maturity level | DR-X2-10 |
@@ -761,7 +761,7 @@
     pub origin: ClaimOrigin, pub form: ClaimForm,
     pub declared: Option<EstimatedDeclaration>,       // Some for every Computed, Calibrated or virtual record
-    pub authority: Option<fs_evidence::AdmittedColor>, // None unless fchem-admit minted it
-    pub permission: GrantedPermission,                // derived (§6.4); re-intersected at each endpoint
-    pub rung: Option<EvidenceRung>,                   // None only for definitional quantities (§6.8, #1)
+    authority: Option<ClaimAdmissionHandle>,          // private; receipt bound to canonical claim/query
+    permission: GrantedPermission,                    // private; derived (§6.4); re-intersected at each endpoint
+    rung: Option<EvidenceRung>,                        // private; derived from evidence, None for definitional quantities
     pub claim_class: Option<fs_evidence::ClaimClass>, // None for contrasts and ranks
     pub dur: Option<DurRung>, pub determinism: DeterminismClass,     // §9 only; weakest owner wins (B6 §5.4)
@@ -794,7 +794,7 @@
 | GR-2 | GR-1 plus a passed rank-agreement record for the declared family and QoI, beating R∅ and every cheaper admitted provider | `Rank`, inside that family |
 | GR-3 | GR-2 plus a measured in-family anchor (INV-CLM-13) under the same rung, protocol and edit class, and a passed contrast record (G-CLM-01) | `AnchoredDelta` |
-| GR-4 | ER-V for a regime containing the subject, or a `Measured` claim with `AdmittedColor`, queried inside its regime | `AbsoluteThreshold` |
+| GR-4 | A current claim-bound K-PROMO or K-OBS admission resolves for this exact claim and consuming query under §7.3 | `AbsoluteThreshold` for that admitted endpoint and scope |
 | GR-5 / GR-6 | `Measured`, not admitted: with stated uncertainty / with `Unstated` uncertainty | `AnchoredDelta` (anchor use) / `SeedPrior`, ordinal only within one source and method |
-| GR-7 | `Verified` enclosure of a definitional quantity | `AbsoluteThreshold` for that quantity only |
+| GR-7 | Current claim-bound K-VER admission for a verified enclosure of a definitional quantity | `AbsoluteThreshold` for that quantity only |
 
 ### 6.5 Evidence rungs and what moves a claim between them
@@ -856,5 +856,5 @@
 | ID | Rule or test | Enforcement / default |
 |---|---|---|
-| INV-CLM-01 | No `fchem-*` public type has a field of type `fs_evidence::Color`; positive authority is `Option<AdmittedColor>`; declared status is `EstimatedDeclaration` | Type + G-VV-CGR-03 (IW-02; DR-X1-3) |
+| INV-CLM-01 | No `fchem-*` public type exposes a raw `fs_evidence::Color` field. Positive authority is a private, claim-bound handle and declared status is `EstimatedDeclaration`. | Type + G-VV-CGR-03 (IW-02; DR-X1-3) |
 | INV-CLM-03 | `UsePermission` is granted by `grant()`, never declared | Private fields; G-CLM-03 |
 | INV-CLM-04 | Every axis of §6.7 composes weakest-input-wins | G-CLM-03 |
@@ -921,5 +921,5 @@
 | A6 Stated uncertainty | Bounded uncertainty with σ_r and σ_R/σ_L sources (§8.4) | K-OBS, K-PROMO | `UNSTATED-UNCERTAINTY` |
 | A7 Raw retained | OriginalRaw payload digest retained under its licence tier (T-QUARANTINE if not redistributable) | K-OBS, K-PROMO | `NO-RAW` |
-| A8 Non-synthetic | Provenance resolves to no `RunReceipt`, virtual specimen or Shadow Lab world (IW-08) | K-OBS, K-PROMO | `SYNTHETIC-PROVENANCE` |
+| A8 Non-synthetic references | Physical observations and holdout references have a closed provenance chain to the authenticated acquisition, with no virtual specimen, model output or Shadow Lab world as a physical source | K-OBS and the physical reference inputs to K-PROMO. Computed prediction provenance retains its own `RunReceipt`. | `SYNTHETIC-PROVENANCE` |
 | A9 Clusters | The promotion statistic is met over independent clusters (§10.5; C149) | K-PROMO | `INSUFFICIENT-CLUSTERS` |
 | A10 Policy | The decision names exactly the receipt's policy fingerprint | all | `POLICY-MISMATCH` |
@@ -936,4 +936,13 @@
 from JSON, a pack or a worker reply is re-admitted. **FACT.** A lying verifier at the composition root "can admit
 anything" (`fs-evidence/CONTRACT.md:1170-1175`); the mitigation is one audited impl (INV-CLM-02) and G-CLM-04.
+
+**Claim binding.** `fchem-admit` owns the conversion to upstream `AdmittedColor`. Its receipt store binds the
+decision kind, declared colour payload, policy fingerprint and canonical claim digest. The digest covers subject,
+state checkpoint, property and method, origin, value, uncertainty and provenance, excluding derived authority
+and permission. K-PROMO additionally binds the model and parameter version, evaluated pipeline and endpoint,
+regime, holdout receipt and scope. At each use resolve the active receipt, recompute the digest and verify scope
+against the consuming query, including exact categorical joins, taint and revocation. The K-PROMO regime grant
+is a prerequisite for per-query authorization. Neither raw tags nor an unbound upstream value grant permission.
+Model predictions retain their origin. A virtual run record never carries a physical-observation admission.
 
 ### 7.4 The no-laundering rules and how each is enforced
@@ -945,5 +954,5 @@
 | NL-04 | Licence allow-list | `LicenseTier` on every pack | `xtask check-corpus-licenses` | PD: an NC/ND or NIST SRD source tagged T-OPEN refused (DR-X2-12) |
 | NL-05 | `data/chemdb` holds measured or reference data only; provenance resolving to a `RunReceipt` is refused | `CorpusSeal` binds origin and role | `fchem-packs lint` lineage walk | G-DATA-02 (A-9) |
-| NL-06 | A computed `SlotClaim` never takes a positive colour, never gives an Absolute verdict without a calibration receipt, never enters chemdb | `EstimatedDeclaration`; `authority` set only by `fchem-admit` | G-VV-CGR-03, -04 | G-CLM-02 (A-2) |
+| NL-06 | A computed `SlotClaim` carries an `EstimatedDeclaration`, never a physical observation or chemdb row. A K-PROMO decision can authorize a matching computed query only under §7.3. | Claim-bound admission handle | G-VV-CGR-03, -04 | G-CLM-02; G-CLM-04 |
 | NL-07 | Granted permission ≤ the weakest input's | `grant()` computes the minimum | — | G-CLM-03 property test |
 | NL-08 | Computed transient packs carry a `fchem.sidecar.v1` (origin, role, wire version, input selection); refused as observations, holdout data or positive endpoints, including on worker re-import | Worker replies are `ProtocolTrace` + evidence, never a pack | `fchem-packs lint` sidecar check | PD: a worker trace re-imported as a holdout row refused (DR-X3-10) |
@@ -978,9 +987,9 @@
 | ID | Rule or test | Enforcement / default |
 |---|---|---|
-| INV-CLM-02 | Exactly one `impl AdmissionVerifier` in the main workspace, in `fchem-admit` | xtask grep over non-test code; ADR-004 |
+| INV-CLM-02 | Exactly one FrankenChemistry `AdmissionVerifier` implementation in the main workspace. Only `fchem-admit` may construct upstream `AdmittedColor` or issue local claim-admission handles. | Resolved path/type check on production builds; ADR-004 |
 | INV-CLM-11 | Deserialized authority is re-admitted; wire frames carry receipt handles only | Type; G-CLM-04 |
 | INV-CLM-12 | Every refusal carries a code, a cause and a `fix` naming a deciding measurement | Type; G-CLM-06 |
 | INV-CLM-13 | An anchor is `Measured`, has ≥ 1 observation and stated uncertainty, checked per claim and per method (`PropertyClaim.observations` "may be empty", `fs-matdb/src/lib.rs:1038-1041`) | `grant()` GR-3 |
-| G-CLM-04 | Admission liveness: forgeries L2–L7 each refused with the right code; an honest molar-mass enclosure admits through K-VER | M0 (K-VER, refusals); M2 (K-OBS) |
+| G-CLM-04 | Admission liveness: forgeries L2–L7 each refused with the right code; an honest molar-mass enclosure admits through K-VER. Reuse the valid handle on a different value, method, model version or checkpoint, and after revocation. Each use refuses in-process, after re-import and at the verdict/passport boundary. | M0 (K-VER, refusals); M2 (K-OBS); M4 (K-PROMO) |
 | G-CLM-06 | Every refusal in the journey battery has a resolvable `fix` | **TARGET** 100%; M1 |
 | KILL-CLM-01 | Trigger: any positive colour without a receipt-backed admission (BET-12) | Sev-0: withdraw rows, audit consumers, freeze K-OBS/K-PROMO until fixed and G-CLM-04 extended |
@@ -6528,5 +6537,5 @@
 | G-GYM-10 | Power and clustering (A-7) | `fchem-gym` | M1 planted fixture; full run month 12 (M2) | The virtual-qualification gate fails an always-refuse model on a planted positive and charges shared-batch variants as one cluster (DR-X4-10) | Test | No qualification |
 | G-CLM-03† | Provenance-DAG property test (§6.9) | `fchem-claim` | M0 | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern); TARGET 100 % | Property test | Gate stays red (§6.9) |
-| G-CLM-04† | Admission liveness (§7.7) | `fchem-admit` | M0 (K-VER, refusals); M2 (K-OBS) | Forgeries L2–L7 each refused with the right code; an honest molar-mass enclosure admits through K-VER | Planted forgeries | KILL-CLM-01 on a positive colour without admission |
+| G-CLM-04† | Admission liveness (§7.7) | `fchem-admit` | M0 K-VER, M2 K-OBS, M4 K-PROMO | The §7.7 honest, forged, transferred and revoked authority cases all have their expected outcomes | Planted and honest consumer receipts | KILL-CLM-01 on a positive colour without active claim-bound admission |
 | G-CLM-05† | ER-V promotion per regime (§6.9) | `fchem-admit` | M4 | CP lower bound ≥ p0 over independent clusters (§10.5) plus P-FCHEM-ADMIT-1 | Admission record | No ER-V; KILL-CLM-02 at month 18 |
 | G-CLM-06† | Resolvable fixes (§7.7) | `fchem-claim` | M1 | Every refusal in the journey battery has a resolvable `fix`; TARGET 100 % | Journey battery | Gate stays red (§7.7) |
````

### R1-cod_1-02 · Make the acquisition witness test cover a successful admission

§7.1 and A3 allow K-OBS after a store exists, while ADR-004 as amended and §27.3 say that all Validated authority waits for an independent commitment. A negative late-ingest test can go green under deny-all, so it cannot tell KILL-CLM-02 whether the witness exists. §27.3 also derives nonces from a seal hash while storing the nonces and witness in the seal, with no specified hash preimage. The text allows both acquisition after sealing and a pre-existing blinded holdout. Those are different timing claims. A timestamp on a prediction is insufficient by itself to establish when a specimen was tested or when the predictor could see its outcomes. [Plan §7.1–§7.2](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L894), [Plan §27.3](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L3038), [Plan lines 6645–6646 and 7831–7832](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6645).

Follow the stricter amended ADR. Raw ingest can preserve a measured record before the witness lands. For a prospective trial, the lab or witness must bind planned specimens and independently attest to acquisition and the raw artifact. For an archive, a custodian must commit the cohort and raw manifest before predictor access and attest to no access until after sealing. A historical prediction evaluated on that path can be described as blind-scored. It cannot be called prospective. Require a passing positive witness fixture and a real enrolled authority receipt before the month-18 cut. **[U]** Witness infrastructure and provider feasibility await the owner and maintainers.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -867,5 +867,5 @@
 | G-CLM-03 | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern) | **TARGET** 100%; M0 |
 | G-CLM-05 | ER-V promotion per regime: CP lower bound ≥ p0 over independent clusters (§10.5) plus P-FCHEM-ADMIT-1 | M4 |
-| KILL-CLM-02 | Trigger: at the start of M4 (month 18) no independent acquisition commitment has passed G-GYM-09 | Fallback: ER-V declared unreachable in-plan; all outputs cap at ER-E1; G-WEDGE-04's "first ER-V attempts" become ER-E1 scoring |
+| KILL-CLM-02 | At the start of M4 (month 18), no approved independent witness is enrolled with a current G-GYM-09 positive-path receipt | Fallback: ER-V unreachable in-plan, outputs cap at ER-E1 and G-WEDGE-04 substitutes ER-E1 scoring |
 | OPEN-CLM-02 | Joint multiplicity across regimes: Holm over CP p-values, or e-BH over e-values | **Default:** Bonferroni over CP tests (valid under any dependence) |
 | OPEN-CLM-04 | Validated-colour v2 admission refuses typed axes; FrankenSim `corpus` refs do not resolve | **Default:** ER-V regimes on untyped SI box axes plus exact categorical joins (method key, protocol, state); L4 corpus refs resolve against `fchem-vv`'s fs-vvreg datasets; upstream ask if insufficient |
@@ -900,6 +900,6 @@
 |---|---|---|---|
 | K-VER | `Verified{lo,hi}` for a definitional quantity | The verifier recomputes the enclosure from the identity hash and the pinned atomic-weight or exact-simplex input | Live at M0 (D-005) |
-| K-OBS | `Validated{regime, dataset}` on a measured observation | P-FCHEM-ADMIT-1 A4–A8, A10 against a `ReceiptStore` | Deny-all until `fchem-ledger` provides a `ReceiptStore` (ADR-004) |
-| K-PROMO | ER-V for a computed capability's claims in regime R | A1–A11 | Deny-all until K-OBS is live and G-CLM-05 passes |
+| K-OBS | `Validated{regime, dataset}` on this measured observation only | P-FCHEM-ADMIT-1 A3–A8 and A10 against a `ReceiptStore`. A scored prediction additionally needs A1 and, for a prospective run, A2. | Deny-all until the `ReceiptStore` and an accepted independent observation-acquisition commitment exist (ADR-004 amended) |
+| K-PROMO | ER-V for a computed capability's predictions in regime R | A1–A11, with A1–A3 interpreted by acquisition mode below | Deny-all until K-OBS is live and G-CLM-05 passes |
 
 `Verified` may be minted from molar mass over atomic-weight intervals, exact equivalent and stoichiometric ratios
@@ -914,7 +914,7 @@
 | Clause | Requirement | Applies to | Refusal (FCHEM-CLM-) |
 |---|---|---|---|
-| A1 Seal first | A forecast registration (§10.1) for the scored QoI exists before acquisition begins | K-PROMO; K-OBS when scoring | `SEAL-AFTER-ACQUISITION` |
-| A2 Post-seal specimen IDs | Specimen nonces are minted after the seal and appear in the raw artefact's metadata | K-PROMO | `NONCE-PRESEAL` |
-| A3 Independent acquisition commitment | An external timestamp, a pre-access registration, or a proven blinded holdout; ledger order alone is insufficient (DR-X4-9) | K-PROMO | `NO-ACQUISITION-COMMITMENT` |
+| A1 Seal first | The prediction seal predates acquisition for a prospective trial, or predates the predictor's first access, including release, for a registered blinded archive (§27.3) | K-PROMO; K-OBS when scoring a prediction | `SEAL-AFTER-ACQUISITION` (prospective); no scoring on pre-access failure |
+| A2 Post-seal specimen IDs | For prospective trials nonces derive from the sealed prediction body and bind the raw artefact under the independent witness. For a blinded archive use precommitted specimen IDs and raw digests. | K-PROMO; K-OBS when scoring a prospective prediction | `NONCE-PRESEAL` |
+| A3 Independent acquisition commitment | Verify the external custodian or acquisition witness's binding of cohort, raw manifest and mode-specific order under §27.3 | K-OBS, K-PROMO | `NO-ACQUISITION-COMMITMENT` |
 | A4 fs-vvreg grade | `admit_dataset` passes all fifteen fields; physical cap `Validated` (C/D controlled-experimental, OriginalRaw, stated uncertainty, complete instrument, calibration, placement, geometry, environment, acquisition date, licence, replayable lineage) | K-OBS, K-PROMO | `VVREG-CAP` |
 | A5 In-regime | Typed containment of the query point; every declared axis supplied; categorical joins (method key, protocol, state checkpoint) exact | K-OBS, K-PROMO | `OUT-OF-REGIME` |
@@ -928,5 +928,6 @@
 **FACT.** fs-vvreg preregistration hashes are "caller-supplied bindings, not proof that either artifact exists,
 predates model freeze, was independently witnessed" (`fs-vvreg/CONTRACT.md:869-871`), and no trusted timestamp or
-transparency log exists in the suite (C145). A3 is new design work (OPEN-CLM-01); until it exists K-PROMO is deny-all.
+transparency log exists in the suite (C145). A3 is new design work (OPEN-CLM-01). Until it exists both K-OBS and
+K-PROMO deny positive authority. Raw ingest alone may record the observation with its provenance.
 
 ### 7.3 Authority by admission only (IW-02) and the colour gate
@@ -3039,10 +3040,14 @@
 
 ```rust
-pub struct PredictionSeal { pub seq: LedgerSeq, pub hash: Blake3, pub task: TaskId, pub protocol: ProtocolId,
-    pub specimen_plan: SpecimenPlanId, pub nonces: Vec<SpecimenNonce>,   // nonce_i = H(hash ‖ i), printed on the sheet
-    pub rung_chain: RungChainId, pub prediction: ClaimForm, pub band: Interval, pub acquisition: AcquisitionCommitment }
-pub enum AcquisitionCommitment { ExternalTimeWitness(WitnessReceipt),   // none exists in the suite (C145); UA-16
-    PreAccessRegistration{ registrar: PartyId, binding: Blake3 },
-    BlindedHoldout{ holder: PartyId, release: ReleaseRecord }, None }
+pub struct PredictionBody {
+    pub task: TaskId, pub protocol: ProtocolId, pub specimen_plan: SpecimenPlanId,
+    pub rung_chain: RungChainId, pub prediction: ClaimForm, pub band: Interval,
+    pub acquisition_mode: AcquisitionMode,
+}
+pub struct PredictionSeal {
+    pub seq: LedgerSeq, pub body: PredictionBody, pub body_hash: Blake3,
+    pub derived_nonces: Vec<SpecimenNonce>, pub witness: Option<WitnessReceipt>,
+}
+pub enum AcquisitionMode { Prospective, BlindedArchive }
 ```
 
@@ -3053,14 +3058,20 @@
 unforgeable (`fs-evidence/CONTRACT.md:1173-1175`).
 
-**DESIGN.** INV-GYM-06 is amended: a seal precedes in ledger order the ingest that scores it, **and** the seal carries an
-independent acquisition commitment that `fchem-admit` accepts. Policy P-FCHEM-ADMIT-1 accepts none of the three
-commitment kinds until a witness mechanism is designed and audited (UA-16; meta §7). Until then `predict.score` runs and
-reports "Estimated, sealed-scored (unwitnessed)"; it never mints `AdmittedColor`, and no L4 or `Validated` claim exists.
-`predict.score` against a measurement ingested before its seal is refused (FCHEM-GYM-PRESEAL-INGEST).
+**DESIGN.** The canonical prediction body binds the task, protocol, specimen plan, rung chain, prediction, band
+and acquisition mode. Compute its hash before adding nonces, ledger sequence or witness. Derive each prospective
+nonce as H(domain tag, body hash, specimen index). The independently authenticated receipt binds that body hash,
+the locked cohort, the mode and the acquired or archived raw manifest. Prospective order is seal → witness enrollment
+of cohort and nonces → acquisition attested by the independent lab → ingest and score. Blinded-archive order is
+custodian records cohort and raw digests and restricts access → prediction seal → documented first authorised
+access → score. Raw archives may be in custodian storage before sealing. Earlier predictor exposure, changed cohort
+or unmatched raw digests deny positive admission. For unscored K-OBS the independent acquisition provenance still
+binds the specific observation. Until a witness is accepted, the only eligible prediction diagnostic is labelled
+"Estimated, sealed-scored (unwitnessed)". No L4 or `Validated` claim exists. A previously ingested observation
+available to the predictor is refused for scoring (FCHEM-GYM-PRESEAL-INGEST).
 
 | Gate | Threshold (TARGET) | When |
 |---|---|---|
 | G-GYM-06 | FCHEM-GYM-PRESEAL-INGEST fires on a pre-seal ingest; the seal chain replays; a reordered seal is rejected | month 9 (M2) |
-| G-GYM-09 | A-1: a measurement acquired before the seal but ingested after it is refused despite valid checksum and ledger order | M1 planted refusal fixture; full run month 9 (M2) |
+| G-GYM-09 | A-1: supported mode accepts an honest independently witnessed positive control and refuses otherwise identical early acquisition or early access, changed cohort and mismatched raw digest. An all-deny implementation fails the positive arm. | M1 negative fixture; M2 witness wiring and fixture; live witness evidence for the month-18 cut |
 | G-CLM-02 | A-2: a caller-minted `Color::Validated` is rejected at every cross-pass boundary (§7) | month 2 (M0) |
 
@@ -4069,6 +4080,6 @@
   lab, or a third-party hash deposit (DR-X4-9). The mechanism is OPEN-DATA-09; by default no score counts as ER-V
   without one.
-- **Specimen ids.** `nonce_i = H(seal_hash ‖ i)`, printed on the sheet. The lab sees nonces, never predictions.
-  `SpecimenRef` binds the nonce, `LotReceipt`, recipe revision and realized route.
+- **Specimen ids.** Prospective nonces derive from the canonical prediction body hash as defined in §27.3. The
+  lab sees nonces and the locked specimen plan. `SpecimenRef` binds the nonce, lot, recipe and realized route.
 - **Lab sheets** are versioned by `ProtocolId`. Each carries instrument, calibration certificate, operator,
   conditioning, specimen geometry and mass, and fields that map onto the 15 fs-vvreg `CorpusDataset` fields.
@@ -4375,5 +4386,5 @@
 | | 4 | Structure parsing over the PolyMetriX set pinned to DOI `10.5281/zenodo.15210035` is deterministic over two runs with zero panics. **TARGET:** 100% parsed; each non-parse is a typed `FCHEM-IO-*` refusal and counts against the target. | target miss recorded | DR-X2-13 |
 | | 5 | Incremental test build ≤ 60 s (**TARGET**) | KILL-WEDGE-01 fires above 90 s | B5 |
-| | 6 | `fchem-admit` mints `Verified` only from enclosure certificates. Tests A-1, A-2 and A-9 pass. The colour gate G-VV-CGR-03 is live. | none | G-GYM-09; G-CLM-02; G-DATA-02; D-005 |
+| | 6 | `fchem-admit` mints `Verified` for model-free enclosures. The A-1 negative fixture and A-2/A-9 tests pass. The independent acquisition witness has its separate positive-path gate in §27.3. The colour gate G-VV-CGR-03 is live. | none | G-GYM-09 negative arm; G-CLM-02; G-DATA-02; D-005 |
 | | 7 | J-B-01's stoichiometry stage and J-B-02 run on every merge with fresh receipts | none | D-002 |
 | | 8 | The M0 crate list is dependency-closed and KILL-PORT-02 has not fired | none | ADR-016 |
@@ -6525,5 +6536,5 @@
 | G-GYM-07 | Blind qualification (GATE-QUAL-CHEM-01) | `fchem-gym` | Months 9–12 | 2,000 simulated no-signal campaigns at α = 0.05, each with 500 adaptive retries by a scripted adversary that sees all discovery data: ≤ 123 false promotions; reused points at a constant level give > 99% false promotion | Simulation receipt | No virtual qualification |
 | G-GYM-08 | VOI vs heuristic (GATE-VOI-01) | `fchem-gym` (fs-voi, FD-06) | Months 9–12 | Planted campaigns (20 candidates, 4 requirements): VOI resolves all resolvable verdicts at ≤ 0.7× the cost of `heuristic_choice`, ten paired seeds, 95% paired lower bound > 0 | Seeded campaigns | KILL-GYM-02 (the gap ladder, already the M1 default, DR-X4-6) |
-| G-GYM-09 | Late-ingest attack (A-1) | `fchem-gym`, `fchem-ledger` | M1 planted refusal fixture; full run month 9 (M2) | A measurement acquired before the prediction seal but ingested after it is refused despite a valid checksum and ledger order (independent acquisition commitment, DR-X4-9) | Test | No qualification |
+| G-GYM-09 | Acquisition witness (A-1) | `fchem-gym`, `fchem-ledger`, `fchem-admit` | M1 negative fixture; M2 end-to-end fixture; live enrollment cut month 18 | Both §27.3 witness arms pass for every enabled mode. No admission on missing or mismatched witness. | Positive and refusal receipts | No physical qualification |
 | G-GYM-10 | Power and clustering (A-7) | `fchem-gym` | M1 planted fixture; full run month 12 (M2) | The virtual-qualification gate fails an always-refuse model on a planted positive and charges shared-batch variants as one cluster (DR-X4-10) | Test | No qualification |
 | G-CLM-03† | Provenance-DAG property test (§6.9) | `fchem-claim` | M0 | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern); TARGET 100 % | Property test | Gate stays red (§6.9) |
@@ -6644,5 +6655,5 @@
 | KILL-WK-03† | — (§43.4) | G-WK-00 or G-WK-01 fails | G-WK-00, G-WK-01 | Week 1; M1 | Continuum protocols refuse with `FCHEM-WK-UNAVAILABLE`; the thermal half of `J0-touch` rests on synthetic oracles and says so (BET-06); `fchem-rung-meso` bounds give Rank-only answers from M2 |
 | KILL-CLM-01† | — (§7.7) | Any positive colour without a receipt-backed admission (BET-12) | G-CLM-04; G-VV-CGR-* | Continuous | Sev-0: withdraw rows, audit consumers, freeze K-OBS/K-PROMO until fixed and G-CLM-04 extended |
-| KILL-CLM-02† | — (§6.9) | At the start of M4 no independent acquisition commitment has passed G-GYM-09 | G-GYM-09 | Month 18 | ER-V declared unreachable in-plan; all outputs cap at ER-E1; G-WEDGE-04's "first ER-V attempts" become ER-E1 scoring |
+| KILL-CLM-02† | — (§6.9) | No approved independent witness is enrolled with a current G-GYM-09 positive-path receipt | Witness enrollment and G-GYM-09 receipt | Month 18 (start M4) | ER-V unreachable in-plan; outputs cap at ER-E1; G-WEDGE-04 substitutes ER-E1 scoring |
 | KILL-ID-01† | — (§8.7) | A re-key is not invertible, or creates an anchor from a method-unstated row | G-ID-02 | M0 | Block the re-key; legacy rows only through `glass_transition_temperature`; push UA-03 |
 | KILL-DUR-01† | — (§9.8) | No partner, owner lab or public dataset with multi-temperature replicated aging of a relevant coating chemistry (C143 reversal; E036) | §9.8 | Month 12 | Coating durability is a declared no-claim above DUR1; outputs are a measurement plan and refusals |
@@ -7029,5 +7040,5 @@
 | **Hydrolysis**⁺ | Chain scission by reaction with water. Ester linkages hydrolyse under heat and humidity, possibly acid-autocatalysed (E041 [U]); condensed-phase rate laws are UA-07. |
 | **Hydroxyl number (OH#)**⁺ | mg KOH equivalent to the hydroxyl content of 1 g of sample; EW = 56 105 / OH# (IW-05). |
-| **Independent acquisition commitment**⁺ | A record, not authored by the predictor, that fixes which specimens will be measured before a seal is scored (DR-X4-9; §27.3). |
+| **Independent acquisition commitment**⁺ | Authenticated independent binding of cohort, raw data and prospective acquisition or blinded first-access order (§27.3). |
 | **Isocyanate index**⁺ | 100 × eq NCO / Σ eq active H (OH, NH, water at 9.008 g/eq, since one water consumes two NCO) (IW-05; convention [U]). |
 | **J0-touch / J0-network**⁺ | The first public journeys: a PCM coupon through `PcmComposite` and fs-thermal; PU stoichiometry → gel point, w_sol and plateau bracket, Rank-capped beside R∅ (§37). |
````

### R1-cod_1-03 · Compute the ER-V threshold from the actual design

§10.5 can be implemented literally as 34 successes for any n ≥ 37. At p₀ = 0.8, 34/37 gives an upper binomial tail of 0.044986. At 34/100 the tail is effectively one. At n = 40 and α = 0.05 the minimum is 37. With two Bonferroni regimes under the existing default, even 28/30 fails and 29/30 has only 0.553542 power at p₁ = 0.95. The sample table also says results must be clustered by family, which puts every record in a single-family regime in the same component if taken literally. Finally, §6.5 does not say how repeat readings, failures to predict or uncertain classifications produce one success bit. Those definitions can change the promotion result before the test is even computed. [Plan §6.5 and §10.4–§10.5](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L1309), [NIST exact binomial limits](https://www.itl.nist.gov/div898/software/dataplot/refman2/auxillar/exacbici.htm).

Use the count table as worked examples. Register the target unit and weighting, dependence blocks, one unit from each block sampled by a fixed rule (or a cluster-level event with its own stated estimand), eligible frame, success event, reference variance, α and planned n. A family or a common frozen prediction model defines the scope. It can be a holdout grouping variable for novel-family evaluation or an actual dependence source when it shares data or errors. The name alone cannot collapse independent acquisitions or manufacture independent observations. A multi-regime claim uses the already selected Bonferroni default over all predeclared attempts. Require validity of the i.i.d. Bernoulli sampling law before invoking exact binomial inference, with a separately specified sequential path only for an admitted conditional null. [Safe anytime-valid inference, Ramdas et al.](https://arxiv.org/abs/2210.01948).

Reproduction command for the stated cutoffs and power, from the review working directory. 
```sh
python3 -c 'from math import comb; t=lambda n,p,k:sum(comb(n,i)*p**i*(1-p)**(n-i) for i in range(k,n+1)); print([(n,a,[(k,round(t(n,.8,k),8),round(t(n,.95,k),6)) for k in range(n+1) if t(n,.8,k)<=a][:1]) for n,a in [(30,.05),(30,.025),(37,.05),(40,.05),(100,.05)]])'
```

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -817,5 +817,5 @@
 `fs-vvreg/CONTRACT.md:409-412`), so compiled benchmarks stop at ER-E1. `CoverageClaim` and `fcr_flag` test "miss rate
 ≤ α" and can only demote (C131 audit); demotions "are always allowed and are never blocked" (`MATURITY_LEVELS.md`).
-**DESIGN.** Counts (§10.5): p0 = 0.8 on 30 clusters with ≥ 28 successes, or on ≥ 37.
+**DESIGN.** ER-V promotion uses the registered success event, sampling law and allocated error level in §10.5.
 
 ### 6.6 Capability maturity applies to capabilities, not claims
@@ -1311,8 +1311,9 @@
 are 1.7% of its classes (C133); random k-fold on pooled compilations is optimistic for new chemistry (C136); a taint
 check "cannot detect unregistered copies, transformed leaks, common upstream source material" (`fs-vvreg:873-876`).
-**DESIGN.** The cluster key is (primary-reference lineage, lab or independence group, lot, family, shared solver or
-batch); rows sharing any element count once (A-7); holdouts are grouped by family and source. Lineage is rebuilt by
-tracing citations, of unknown effort (C137). **FACT (C130, heuristic).** n_eff = 29 needs 64 rows in 13 clusters at
-m = 5, ρ = 0.3, or 108 rows in 11 clusters at m = 10; ρ is illustrative (OPEN-DATA-03).
+**DESIGN.** Freeze dependence blocks from primary-reference lineage, repeated specimens, shared lab/lot/batch effects
+and shared draws or fitted data where those induce dependence. Missing dependence provenance blocks promotion. A family,
+method or frozen model version may define a stratum. Whole-family and source holdouts apply to the extrapolation claim
+that asks for them. Names in common do not alone establish or erase dependence. Build transitive components for the
+declared dependence relations and record their membership before outcomes. C130's design effect is for planning only.
 
 ### 10.5 Sample-size derivations and their use in gates
@@ -1327,13 +1328,16 @@
 | `BernoulliMixtureCs` consecutive successes | 24 | 53 | 116 | As above |
 
-**FACT (C130, C132).** Exact-binomial power is non-monotone in n. At p0 = 0.8, p1 = 0.95, γ = 0.05: n = 30 needs ≥ 28
-successes with power 0.81; n = 31–36 give 0.73–0.80; 80% holds for all n ≥ 37. At p0 = 0.9 with about 30 references,
-30/30 is required and power is 0.74 even at p1 = 0.99. **Computed here (exact binomial):** n = 14 at p0 = 0.8 needs
-14/14 with power 0.488 at p1 = 0.95; n = 37 needs ≥ 34 successes.
+**DESIGN.** Before access, register the target sampling frame and estimand, a fixed sampling rule and planned n,
+one eligible exchangeable Bernoulli unit per independent block, p₀, a material p₁, the success predicate and scope
+(e.g. |prediction − new method-matched observation| ≤ τ, with the registered reference-error policy) and the planned
+power (default ≥ 0.80 at p₁). Every allocated unit stays in the denominator. A refusal, unusable readout or unresolved
+outcome cannot count as success. Where the frame or dependence model cannot justify the test, record Insufficient
+Evidence. Freeze the whole promotion family and allocate αᵣ = α_family/m across its m declared attempts. A held-out
+unit contributes at most one bit, chosen by a registered rule. Any differently weighted estimand needs its own test.
 
 | Gate | Statistic | Count |
 |---|---|---|
-| G-CLM-05 ER-V promotion | CP lower bound ≥ 0.8 per regime | 30 clusters with ≥ 28 successes, or ≥ 37 with ≥ 34; never 31–36 |
-| G-CLM-05, sequential variant | e-process rejecting H0: P(success) ≤ 0.8 | ≈ 2× the fixed-n count (C131) |
+| G-CLM-05 ER-V promotion | At the one fixed look require P[Binomial(n,p₀) ≥ k] ≤ αᵣ, equivalently the one-sided exact lower bound ≥ p₀. Compute planned power by evaluating the resulting critical tail at p₁. | Examples at p₀=.8 and αᵣ=.05: 28/30, 34/37, 37/40, 87/100. At αᵣ=.025 the n=30 cutoff is 29 and power at p₁=.95 is .554. No universal n or success count. |
+| G-CLM-05, sequential variant | A separately sealed e-process for an explicit conditional null rejects at its allocated threshold. Its rule and power are preregistered before any eligible outcome. | No switching from the fixed-n test or carrying a fixed-n cutoff into the sequential arm. |
 | G-DUR-04 DUR4 | Zero-failure bound ≤ 5% at 95% | 59 units through H |
 | K1 (D-004) | Frozen paired test against R∅ and NULL-R | No universal n; Kendall null SD at n = 8 is 0.2887, so "≥ 8" is a search target only |
@@ -1350,9 +1354,10 @@
 | G-DATA-04 | CRPS, interval and Brier implementations pass propriety tests (the true distribution minimises expected score on synthetic draws) and closed-form cases; a planted improper score fails | M2 |
 | KILL-DATA-01 | Trigger: the lineage audit leaves fewer than 14 independent clusters in the declared regime | Fallback: the corpus backs no promotion target; ER-E1 labels print the cluster count; acquisition moves to MVC-2 |
-| OPEN-DATA-03 | Cluster ICC unmeasured | **Default:** one lineage = one cluster; design effect for planning only |
+| OPEN-DATA-03 | Cluster ICC unmeasured | **Default:** registered dependence blocks per §10.4. Design effect for planning only. |
 | OPEN-DATA-04 | Censoring weights for Brier | **Default:** Brier only on units followed to t_h; withdrawals counted and reported |
 
-*Failure modes.* Row inflation reports 300 compiled rows as 300 tests (INV-DATA-01). A power valley at n = 33 rarely
-passes a good model (§10.5 forbids 31–36). An improper score passes a median absolute error off as CRPS (G-DATA-04).
+*Failure modes.* Row inflation reports compiled or repeated rows as independent successes (INV-DATA-01).
+A fixed success count used at a different n or α is rejected by recomputation (§10.5). An improper score passes
+a median absolute error off as CRPS (G-DATA-04).
 Post-hoc registration writes a forecast after the data were seen (INV-CLM-14; A1–A3).
 
@@ -4407,5 +4412,5 @@
 | | 2 | Zero stale receipts. Zero open default-path claim-integrity defects. | none | INV-WEDGE-04 |
 | | 3 | The third-party verification bundle (fs-package / fs-checker) is green | none | B5 G-FC-4 |
-| | 4 | First ER-V attempts, only through `fchem-admit`. Each needs an independent acquisition commitment, an anchored-source receipt, and ≥ 14 independent clusters with zero failures at p0 = 0.8 (about 30–37 for 80% power). | no ER-V | DR-X4-9; C149; D-004 |
+| | 4 | First ER-V attempts only through `fchem-admit`. Each needs an independent acquisition commitment, anchored-source receipt, and §10.5's registered §50.2 G-CLM-05 analysis at the allocated α. | no ER-V | DR-X4-9; C149; D-004 |
 | | 5 | Every [M] lane has graduated through its own gate or been shelved with its state recorded | none | — |
 | **G-WEDGE-05** (month 30; end of M5) | 1 | DUR2/DUR3 checkpoint forecasts exist for every running exposure series, each sealed before its checkpoint measurement and scored at it (§10) | none | C144 |
@@ -6529,5 +6534,5 @@
 | G-CLM-03† | Provenance-DAG property test (§6.9) | `fchem-claim` | M0 | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern); TARGET 100 % | Property test | Gate stays red (§6.9) |
 | G-CLM-04† | Admission liveness (§7.7) | `fchem-admit` | M0 (K-VER, refusals); M2 (K-OBS) | Forgeries L2–L7 each refused with the right code; an honest molar-mass enclosure admits through K-VER | Planted forgeries | KILL-CLM-01 on a positive colour without admission |
-| G-CLM-05† | ER-V promotion per regime (§6.9) | `fchem-admit` | M4 | CP lower bound ≥ p0 over independent clusters (§10.5) plus P-FCHEM-ADMIT-1 | Admission record | No ER-V; KILL-CLM-02 at month 18 |
+| G-CLM-05† | ER-V promotion per regime (§6.9) | `fchem-admit` | M4 | §10.5 registered design and derived one-sided threshold at the allocated α, plus P-FCHEM-ADMIT-1. A refusal or reuse of the same dependence block cannot improve the result. Plant 34/100 and 28/30 at α=.025 as refusals. | Admission and statistical receipts | No ER-V; KILL-CLM-02 at month 18 |
 | G-CLM-06† | Resolvable fixes (§7.7) | `fchem-claim` | M1 | Every refusal in the journey battery has a resolvable `fix`; TARGET 100 % | Journey battery | Gate stays red (§7.7) |
 | G-CLM-07† | Monitor false-alarm control (§11.4) | §11 | M2 | Under a calibrated-null fixture the monitors' false-alarm rate is ≤ α (Ville); a planted mechanism switch raises an AN record | Fixture run | Gate stays red (§11.4) |
@@ -6835,5 +6840,5 @@
 | OPEN-SUB-09† | GPU use (C097; §46) | owner (OPEN-OWN-02) | No GPU until the owner says whether "8 cores" covers it | Owner ruling | §46 |
 | OPEN-SUB-10† | Suite licence rider (§47.3) | counsel (OPEN-OWN-13) | As OPEN-OWN-13 | Counsel answer | Before distribution |
-| OPEN-DATA-03† | Cluster ICC unmeasured (§10.6) | evidence | One lineage = one cluster; design effect for planning only | §10.6 | §10.6 |
+| OPEN-DATA-03† | Cluster ICC unmeasured (§10.6) | evidence | Register §10.4 dependence blocks. Design effect for planning only. | §10.6 | §10.6 |
 | OPEN-DATA-04† | Censoring weights for Brier (§10.6) | evidence | Brier only on units followed to t_h; withdrawals counted and reported | §10.6 | §10.6 |
 | OPEN-DATA-05† | Which PolyMetriX record: 15210035 (R1) or 15783761 v6 and later (C138)? (§33.6) | corpus lead | Pin 15210035 by md5; a newer record enters only as a new pin after a row diff | Re-verify the record before the MVC-0 freeze | MVC-0 freeze |
````

### R1-cod_1-04 · Require a DUR4 bound on the enrolled population

§9.6 correctly derives the zero-failure special case. The DUR4 upgrade, registry and wedge wording mostly check ≥59 units, yet at q₀ = 0.05 a result of 1 failure among 59 has lower-binomial-tail p = 0.1990828. Selecting completed survivors can also drop failures from the original enrollment. Fifty-nine coupons from one lot can behave as one unit under a shared-lot failure process. A zero-failure confidence bound at one frozen analysis cannot be reused after each additional batch until a result happens to pass. [Plan §9.2 and §9.6](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L1211), [Plan lines 6394–6395 and 6570](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6394), [NIST exact binomial limits](https://www.itl.nist.gov/div898/software/dataplot/refman2/auxillar/exacbici.htm).

Freeze the population, exposure, endpoint, sampling law, cohort and horizon in the CR-07 packet. Follow each unit to an observed failure or H. An early observed failure is a resolved outcome. An early non-failure withdrawal remains unresolved and can be counted conservatively as a failure in the first release. Keep the current 59-unit minimum and 95%/5% worked example, but make the bound, with the owner threshold unset by default, the acceptance criterion. A different censoring or sequential method needs a separate valid receipt. Verify this with `python3 -c 'n=59;q=.05;print(1-q**(1/n),(1-q)**n,(1-q)**n+n*q*(1-q)**(n-1))'`. **[U]** Availability of representative lots and field-duty coverage has not been established.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -1153,5 +1153,5 @@
 | DUR2 Exposure-bounded comparison | Replicated histories under controlled exposure recipes; endpoint, polarity, comparators and rule frozen before confirmation; held-out specimens for model comparisons; sequential lots on fs-eproc Bernoulli confidence sequences (DR-X1-7) | `ExposureBoundedComparison`; checkpoint `DurabilityForecast` (C144) | One passing exposure combination leaves the others unresolved | M2–M5 |
 | DUR3 Mechanism-specific acceleration in a calibrated, anchored domain | Sourced law with identified parameters and discrepancy; independent markers and endpoints at ≥ 3 stress levels (a planning floor, not an equivalence test), thicknesses or sequences where relevant, a use-near holdout; with- and without-shift models compared; detector power reported (C142) | `AccelerationMapping` with an interval, for the stated endpoint, family, passed domains and horizons | One recipe or one fitted slope fails; a changed signature, unpowered equivalence or failed holdout returns to DUR2 with the reason | M4+, data permitting |
-| DUR4 Bounded service-duty reliability | Real-time or field anchors on reserved lots; defined use population, failure event, owner thresholds, protocol-to-duty coverage, censoring; ≥ 59 units through the full horizon; CR-07 admission | `DutyReliabilityBound`: a lower survival or upper tail bound for the stated domain, population and horizon | Otherwise `OutOfHorizon` with the scope that passed | M6, only if units start at month 0 (§9.6) |
+| DUR4 Bounded service-duty reliability | Real-time or field anchors on reserved lots. Frozen use population, failure event, horizon, sampling and censoring plan. ≥ 59 independently enrolled units and an admitted failure bound at the owner threshold (§9.6; CR-07). | `DutyReliabilityBound` for the stated domain, population and horizon | Missing enrollment, ascertainment or inference support refuses. A measured bound above the threshold does not qualify. | M6 under OPEN-OWN-08, if the exposure started in time |
 
 **FACT.** CR-07 maps `DutyCycleReliability` to `SequentialRareEventStatistics`, scoped to "one declared duty-cycle
@@ -1210,10 +1210,18 @@
 
 ### 9.6 Temperature, horizon and unit floors
-**FACT.** Zero failures in n independent units gives a one-sided 95% upper failure bound of 1 − 0.05^(1/n): n = 10 →
-0.258866; 30 → 0.095034; 58 → 0.050339; 59 → 0.049508 (B4; reproduced here). A ≤ 5% claim needs ≥ 59 units through the
-full horizon (ln 0.05 / ln 0.95 = 58.40; DR-X1-8). **DESIGN (D-015; ADR-017).** Every DUR4 claim states its horizon
-H and needs units on test for H, so a 3-year claim needs units from month 0; under a 24-month cap no DUR4 claim is
-made (OPEN-OWN-08). **FACT (C144).** At Ea = 100 kJ/mol, 1,000 h at 90 °C ≈ 2.25 years at 60 °C (×19.7) and 22.6 years
-at 40 °C (×198); at 50 kJ/mol, 0.51 and 1.61 years. Early-checkpoint forecasts are therefore the main scorable output.
+**DESIGN.** For DUR4 v1, freeze the duty population and sampling unit, representative lot draw, enrollment
+roster, failure predicate, horizon H, owner limit q_max, α and one analysis date before acquisition. Every enrolled
+unit resolves by observed failure or documented survival through H. An earlier failure stays in the denominator.
+Count unresolved withdrawals as failures for the default conservative bound. Repeats and cuts from one lot
+cannot count independently when the sampling law implies shared failure risk. No additions or repeated looks under
+the fixed design. Any sequential or censoring-model path needs its own approved CR-07 test and receipt.
+**FACT.** Under the declared i.i.d. Bernoulli model, a one-sided exact upper bound for zero failures is
+1 − α^(1/n). At α=.05 it is .050339 for 58 and .049508 for 59. With failures, invert the lower binomial tail at the
+actual count. **DESIGN.** Require ≥ 59 enrolled units and an upper bound ≤ q_max. An unset q_max yields no
+qualification. For a 36-month endpoint at a 36-month exit, enrollment begins at month 0. OPEN-OWN-08's default
+retains no DUR4 within a 24-month program.
+**FACT (C144).** At Ea = 100 kJ/mol, 1,000 h at 90 °C ≈ 2.25 years at 60 °C (×19.7) and 22.6 years
+at 40 °C (×198). At 50 kJ/mol the values are 0.51 and 1.61 years. The sensitivity illustrates why early-checkpoint
+forecasts are the main scorable output before a duty-bound study resolves.
 
 ### 9.7 The durability forecast object
@@ -1241,10 +1249,10 @@
 | INV-DUR-03 | A claim citing an in-window linearity test carries detector power against a registered alternative | `detector_power` is required |
 | INV-DUR-04 | Coating state carries §9.3's three variables as distinct slots | Schema; G-DUR-02 fixture |
-| INV-DUR-05 | DUR4 needs ≥ 59 independent units through the full horizon and CR-07 admission | G-DUR-04 |
+| INV-DUR-05 | DUR4 requires the cohort, bound and CR-07 admission in §9.6 | G-DUR-04 |
 | INV-DUR-06 | Chamber time, cycle count and field time are never equated by default; "years" is never an observable (INV-GYM-09) | Type |
 | INV-DUR-07 | Every DUR claim names its endpoint contract, population and horizon | Type |
 | G-DUR-02 | C141's two-channel world (110/125/140 °C): single-Arrhenius extrapolation is refused or flagged and reported power is ≤ 0.07; a one-channel control passes | M2 |
 | G-DUR-03 | A forecast set whose lowest-T holdout was not registered first is refused; a window crossing the dry or wet Tg is refused | M2 |
-| G-DUR-04 | DUR4 refuses 58 units or any unit censored before H; machinery: fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | M2 machinery; no physical row before MVC-2 |
+| G-DUR-04 | At α=.05 and q_max=.05, accept independently enrolled 59/59 known survivors after H. Refuse 58 survivors, 59 enrolled with one failure or unresolved withdrawal, and 59 correlated cuts from one lot. Reject a second fixed-design look. | M2 machinery; no physical row before MVC-2 |
 | KILL-DUR-01 | Trigger: by month 12 no partner, owner lab or public dataset with multi-temperature replicated aging of a relevant coating chemistry (C143 reversal; E036) | Fallback: coating durability is a declared no-claim above DUR1; outputs are a measurement plan and refusals |
 | KILL-DUR-02 | Trigger: no feasible design reaches detector power ≥ **TARGET** 0.8 against the registered alternative inside the window | Fallback: no DUR3 `AccelerationMapping`; DUR2 only |
@@ -4411,5 +4419,5 @@
 | **G-WEDGE-05** (month 30; end of M5) | 1 | DUR2/DUR3 checkpoint forecasts exist for every running exposure series, each sealed before its checkpoint measurement and scored at it (§10) | none | C144 |
 | | 2 | Assimilated posteriors stay `Estimated` (fs-assimilate has no promotion API). No output converts chamber or model time to field time. | none | E141; MR47 |
-| **G-WEDGE-06** (month 36; end of M6) | 1 | The earliest DUR4 claim stands on ≥ 59 representative units observed through the full stated horizon. Zero failures in 59 gives a one-sided 95% upper bound of 0.0495 on the failure fraction. | no DUR4 claim | DR-X1-8; B4 |
+| **G-WEDGE-06** (month 36; end of M6) | 1 | A CR-07-admitted DUR4 bound satisfies §9.6 for the named population and horizon. The worked 59/59 case yields an upper bound of .049508 at α=.05. | no DUR4 claim | DR-X1-8; B4 |
 | | 2 | Final journey receipts are archived with replay handles | none | — |
 | | — | If the owner caps the plan at 24 months, G-WEDGE-05 and G-WEDGE-06 do not exist and no DUR4 claim is made | — | OPEN-OWN-08 |
@@ -6311,5 +6319,5 @@
 | `numerical_kind` | `Exact`, `Enclosure`, `Estimate`, `NoClaim` | R1 §4.3 | Weakest wins; `Unstated` → `NoClaim` |
 | `declared_color` | `verified-enclosure`, `estimated` | R1 §4.3; D-005 | `verified-enclosure` only for model-free enclosures |
-| `er_rung`; `dur_rung` | `ER-N`, `ER-E0`, `ER-E1`, `ER-V`; `DUR0`…`DUR4` or `null` | R1 §4.3 (MOR R005) | `ER-V` needs an admitted receipt handle; DUR4 needs ≥ 59 units through the stated horizon |
+| `er_rung`; `dur_rung` | `ER-N`, `ER-E0`, `ER-E1`, `ER-V`; `DUR0`…`DUR4` or `null` | R1 §4.3 (MOR R005) | `ER-V` needs admitted authority. DUR4 needs the applicable CR-07 bound receipt (§9.6). |
 | `permission_ceiling` | `SeedPrior`, `Rank`, `AnchoredDelta`, `AbsoluteThreshold` | R1 §4.3 (B2 UseClass) | Granted by `fchem-claim`, never declared by a provider |
 | `null_arms` | `R-NULL` (ASCII for R∅), `NULL-0`, `NULL-1`, `NULL-2`, `NULL-R` | DR-X2-08; B2 | Non-empty except for model-free enclosures |
@@ -6392,6 +6400,6 @@
 13. `null_arms` is non-empty for every row that is not a model-free enclosure; coating-screen rows carry `NULL-R` and
     are scored only on rule-undecidable pairs (DR-X2-08).
-14. Durability rows carry `dur_rung`; `DUR4` needs a receipt for ≥ 59 units through the stated horizon (DR-X1-8);
-    a `qoi` naming service life or lifetime is refused (MR47; R008).
+14. Durability rows carry `dur_rung`. DUR4 must resolve a CR-07 receipt with the §9.6 design, enrollment,
+    ascertainment, computed bound and qualified scope. A `qoi` naming service life or lifetime is refused (MR47; R008).
 15. `journeys` resolve into `data/journeys/`; a `NoUsefulBound` row names the measurement that would decide it.
 16. Every gate id resolves to the closed `GateId` enum; an unknown id fails the check.
@@ -6543,5 +6551,5 @@
 | G-DUR-02† | Two-channel Arrhenius world (§9.8) | `fchem-durability` | M2 | C141's two-channel world (110/125/140 °C): single-Arrhenius extrapolation is refused or flagged and reported power is ≤ 0.07; a one-channel control passes | Planted world | Gate stays red (§9.8) |
 | G-DUR-03† | Registered holdout and Tg window (§9.8) | `fchem-durability` | M2 | A forecast set whose lowest-T holdout was not registered first is refused; a window crossing the dry or wet Tg is refused | Planted sets | Gate stays red (§9.8) |
-| G-DUR-04† | DUR4 unit count and stopping (§9.8) | `fchem-durability` | M2 machinery; no physical row before MVC-2 | DUR4 refuses 58 units or any unit censored before H; fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | Planted designs | No DUR4 (§9.8) |
+| G-DUR-04† | DUR4 fixed cohort and bound (§9.8) | `fchem-durability` | M2 machinery; no physical row before MVC-2 | Both arms of §9.8 pass. Any enabled sequential path also needs its separately audited error control. | Design, raw outcomes and recomputable bound receipt | No DUR4 (§9.8) |
 | G-PROT-02† | Kernel ratchet (§23.2) | `xtask` | Month 4 (M1) | xtask fails if the `Kernel` enum, the kernel registry or the dispatch table differ in size, or if any `fchem-protocol` source file names a protocol code or a flagship (INV-SUB-05, INV-SUB-06) | Lint | Block merge |
 | G-PROT-03† | protocol.check (§23.3) | `fchem-protocol` | Month 4 (M1) | `protocol.check` passes on every card before its first run: extraction rules reproduce every labelled trace, units and boxes admit, the acceptance box is finite, the standard relation is `InspiredBy` unless a pinned, licensed edition exists (INV-PROT-02) | Card check | The card does not run (FCHEM-PROT-CONFORMANCE-UNPINNED) |
@@ -6568,5 +6576,5 @@
 | G-WEDGE-04 | M4, month 24 | Blind held-out formulation rankings reproduced for both flagships; zero stale receipts; zero open default-path claim-integrity defects; a reproducible third-party verification bundle; every [M] lane graduated or shelved with state; first ER-V attempts | Re-scope before M5 spend |
 | G-WEDGE-05 | M5, month 30 | DUR2/DUR3 checkpoint forecasts (C144); the exit criterion is not defined in any source (OPEN-WEDGE-09) | Default: no DUR claim above DUR1 |
-| G-WEDGE-06 | M6, month 36 | The earliest DUR4 claim: ≥ 59 units observed through the full stated horizon (DR-X1-8, D-015); only if OPEN-OWN-08 sets 36 months | No DUR4 claim |
+| G-WEDGE-06 | M6, month 36 | G-DUR-04 and the applicable CR-07 receipt meet §9.6's enrollment, horizon and failure-bound criteria. Only if OPEN-OWN-08 sets 36 months. | No DUR4 claim |
 
 "L3-RANK" and "L4-COUPON" from B5 are not used: FrankenSim's maturity levels L1–L5 are used verbatim and rank skill
````

### R1-cod_1-05 · Define the null comparison and the contrast permission it can earn

NULL-R drops every pair it can order. On the retained subset its output is a deferral, which has no sign accuracy. Giving it zero accuracy awards a win to a classifier with no information. K1 also lists an exact permutation tail without defining the exchangeable unit for a difference between two predictions made on the same specimens. Pairwise comparisons sharing specimens are dependent. And §50.2's G-CLM-01 sets sign and τ floors but omits the numeric arm promised in §25.8, allowing a method with perfectly right signs and arbitrarily wrong magnitudes to qualify as an anchored delta. [Plan §12.5, §15.4 and §25.5–§25.8](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L2817), [Plan §50.2](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6505).

Freeze NULL-R as a cohort selector and as a decision-policy comparator with an explicit deferral cost, when such a cost is available. Rank skill still has to beat a predictive data-only comparator on the identical cohort and common information set. Test a predeclared material paired improvement on independent blocks and retain all refusals in the denominator. Give a measured in-family anchor a separate paired magnitude criterion in endpoint units with a prediction/discrepancy budget. Move the test itself into the pre-analysis receipt. A positive ordinal result supports ordering while absolute threshold use still needs §6.4's applicable authorization.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -1594,10 +1594,13 @@
 Provider P is admitted for slot S at permission U only if all hold (B2 §5.3 as amended by DR-X3-11, D-004):
 1. **Verification.** P is at L2 for its method card: independent oracle, closed form or exact check (§48).
-2. **Paired comparison** on identical eligible specimens against the strongest cheaper baseline (R∅, NULL-0/1/2,
-   Null-R, every cheaper admitted provider). Cohort, loss, effect, ties, censoring, clusters and power are sealed
-   before scoring; coverage counts refusals and abstentions.
+2. **Paired comparison.** Seal the model and eligible cohort, cheaper predictive comparators, endpoint loss,
+   material effect, ties, censoring, dependence blocks and power before outcome access. Use the same specimens,
+   information set and scoring rule for all arms. Score the refusal/abstention outcome under the registered rule.
+   Test the declared gain against every applicable cheaper predictor, or against a strongest comparator selected
+   on discovery data. Apply §25.5's decision rule when NULL-R defers. An ordinal pass can grant Rank. An
+   AnchoredDelta also requires the magnitude arm of G-CLM-01.
 3. **Family and regime** are named; outside them the grant does not exist.
-4. **Outcome** `Admitted`, `SeedPriorOnly`, `MeasuredMiss` or `UnmeasuredKilled`; misses are tombstoned. Promotion
-   follows C149: ≥ 14 independent clusters with zero failures at p0 = 0.8, about 30–37 for 80% power (D-004).
+4. **Outcome** `Admitted`, `SeedPriorOnly`, `MeasuredMiss`, `UnmeasuredKilled` or `Pending` (underpowered).
+   Use the registered paired design to determine power. G-CLM-05's binomial counts apply only to its own success endpoint.
 
 Being computable is not admission: no SR3 or SRM slot gains authority by appearing on the roadmap (DR-X3-08).
@@ -1857,6 +1860,6 @@
 | Comparators | R∅ (family nearest neighbour), NULL-0/1/2 and Null-R, given the same permitted observations | DR-X3-01; DR-X2-08 |
 | Freeze | Cohort, paired loss, material effect, ties, censoring, lot/source clusters and power analysis sealed before scoring | DR-X3-11 |
-| Statistic | Paired concordance on identical pairs; Kendall τ per arm; exact permutation tail | ADJ_cod1 check 5 |
-| Power arithmetic | Null SD of τ is √(2(2n+5)/(9n(n−1))) = 0.2887 at n = 8 (0.1622 at n = 20). One-sided 5% against zero needs τ̂ ≳ 0.47 (normal) or ≥ 0.571 (exact, tail 0.031). Beating a fixed comparator at 0.30 needs τ̂ > 0.775 | D-004; ADJ_cod1 |
+| Statistic | Paired loss difference against the frozen predictive comparator on identical pairs. Aggregate comparisons that reuse specimens or share a dependence block before inference. Use an exact permutation test only when the registered assignment is exchangeable under the paired null. Otherwise use a valid predeclared bound on the independent block differences. Declare the material edge and power before draws. | §12.5; D-004 |
+| Power arithmetic | The null SD for Kendall τ at n = 8 independent untied items is 0.2887. This is a descriptive planning check for one correlation. Size the actual paired comparison from the frozen design. | App. E.18; D-004 |
 | Reading | n = 8 is a pilot scope. A powered miss is `MeasuredMiss` for that slot use. No eligible series by month 6 is `UnmeasuredKilled` (E036), recorded separately | D-004 |
 | If killed | SR1b stays SeedPrior/Rank tooling; no predictive claim; no further rung investment. The architecture is unchanged | BET-01 (meta BET-1) |
@@ -2827,5 +2830,5 @@
 | **NULL-1** additive | Linear rule of mixtures for k, ρ and c_p with no latent plateau; Fox-only Tg with no WLF, frequency dispersion or cellular scaling | Closed-form, on the same `CandidateDesign` | Every scored claim | B5 §5.3 |
 | **NULL-2** frozen scalar | Room-temperature c_p and k, static modulus; FrankenSim's frozen-c_p causal negative | Closed-form | Every scored claim on a T-, f- or phase-dependent observable | B5 §5.3 (`MATERIAL_DATA_EXPANSION_PLAN.md:89-92`) |
-| **NULL-R** rule of thumb | A sourced pack of formulator rules, e.g. "never use ester polyols in humid environments" | The rule is applied to each pair; pairs it decides are removed from the scored set | **Only** pairs the rule cannot decide: same linkage class differing in M_c, index, catalyst residue or plasticizer M_w | DR-X2-08; IW-11 |
+| **NULL-R** rule of thumb | Cited formulator rules; outputs an order or Defer before scoring | Lock the undecidable within-class subset. On it report NULL-R deferral separately from predictive accuracy. A decision comparison includes the registered cost of defer/assay and wrong choices. | Prespecified within-class subset; publish exclusions and denominators for all pairs | DR-X2-08; IW-11 |
 
 **DESIGN.** Where a rung contradicts a NULL-R rule, the output flags it and names the slot that drove it (IW-11).
@@ -2833,6 +2836,8 @@
 against the best null (IW-16); a family with none over a declared window opens the K1 / KILL-WEDGE-02 review. Rule
 packs are data with a citation per rule; an unsourced rule is not admitted (**OPEN-GYM-11**, new).
-**G-GYM-12** (new): on a planted battery, every cross-class pair and every within-class pair the rule decides is
-excluded from NULL-R scoring and the rest are scored; an always-defer screen does not pass; month 12 (M2).
+**G-GYM-12** (new): on a planted battery, known cross-class and rule-decided within-class pairs are excluded
+from the undecidable subset; the remainder are scored against an applicable predictive baseline. Always-defer and
+guessed signs do not earn skill from NULL-R's abstention. A powered decision-loss comparison with NULL-R uses
+the registered cost. With no cost, report its deferrals descriptively. Month 12 (M2).
 
 ### 25.6 Verdicts and scorecards
@@ -2871,8 +2876,13 @@
   1 Hz is shown as a covariate in the "Rank screen, unvalidated" view (§23.4).
 
-**Gates.** G-GYM-04 (§22.5); G-GYM-12 (§25.5); G-DUR-01 (A-5, §23.4); **G-CLM-01** (B3 GATE-CONTRAST-01): per property
-family, a powered grouped rank test on held-out measured pairs inside one edit class, with a separate magnitude gate
-for numeric threshold use (DR-X3-11, X4 §2 E); month 18 (M3). **KILL-GYM-03** (KILL-CONTRAST): if G-CLM-01 fails after
-one repair cycle, contrasts are advisory ordinal only and cannot discard candidates.
+**Gates.** G-GYM-04 (§22.5), G-GYM-12 (§25.5), G-DUR-01 (A-5, §23.4). **G-CLM-01** (B3 GATE-CONTRAST-01)
+has two arms on held-out, independently grouped measured contrasts within a frozen edit class. The ordinal arm uses
+§50.2's sign and discard criteria and a paired lower bound on improvement. For the magnitude arm predeclare
+tolerance δ in endpoint units, minimum coverage p₀, a reference-error model, dependence blocks and allocated α.
+For the fixed-n default, mark each independent unit successful when its absolute delta error is ≤ δ under the
+registered reference-error policy. Require the exact one-sided lower bound on success probability to reach p₀.
+A sign-only pass confers at most Rank. Magnitude acceptance requires the passed numeric arm, the matched measured
+anchor and joint uncertainty. Binary decisions still require GR-4 or GR-7 where applicable.
+**KILL-GYM-03** keeps only advisory ordinal use after one failed repair cycle.
 
 **Failure modes.** A threshold invented by an agent (unset slots are typed); a verdict computed from a point estimate
@@ -4392,5 +4402,5 @@
 | **G-WEDGE-02** (month 12; end of M2) | 1 | J-A-03: cellular scaling returns an endpoint or refuses (G-VV-CG3-08). Composite k bounds bracket the Maxwell–Eucken value (B2 G-R2). With ≥ 8 MVC-1 foams, held-out foams are ranked on touch and stiffness beside NULL-0/1/2. | ranking recorded as unscored | B2; B5 |
 | | 2 | J-A-02: the finite-rate crystal-fraction composite in `fchem-laws` reproduces a planted supercooling fixture, and PROT-DSC-02 runs end to end | none | C082 |
-| | 3 | J-B-04: the coating screen is scored only on rule-undecidable within-class pairs, against NULL-R. B5's ≥ 80% pairwise ordinal accuracy (**TARGET**) applies to those pairs only. | KILL-WEDGE-12 | DR-X2-08; BET-08 |
+| | 3 | J-B-04: score the screen on the frozen rule-undecidable within-class subset. Require the ≥ 80% held-out ordinal target and a powered edge over the predictive baseline. Compare decision loss to NULL-R deferral only under §25.5's registered costs. | KILL-WEDGE-12 | DR-X2-08; BET-08 |
 | | 4 | 100% of planted "N-year service life" queries return the typed MR47 refusal | none (Sev-0) | KILL-WEDGE-05 |
 | | 5 | The anti-exploitation suite catches 100% of planted gaming candidates | none | KILL-WEDGE-08; BET-15 |
@@ -6507,8 +6517,8 @@
 | ID | Gate (local) | Owner | Phase | Pass criterion | Evidence | On fail |
 |---|---|---|---|---|---|---|
-| G-CLM-01 | Contrast skill (GATE-CONTRAST-01) | `fchem-arena` | Month 18 | Per property family, ≥ 20 held-out measured pairs in a declared edit class: sign accuracy ≥ 0.75 and ≥ 0.10 above the data-only arm, 95% paired lower bound > 0; Kendall τ ≥ 0.5 for any rung used to discard | Sealed scored pairs | KILL-GYM-03 |
+| G-CLM-01 | Contrast skill (GATE-CONTRAST-01) | `fchem-arena` | Month 18 | Ordinal: ≥ 20 held-out measured pairs with a powered independent-block design, sign accuracy ≥ .75 and ≥ .10 above the frozen data-only arm, one-sided 95% paired lower bound on gain > 0. Any discard additionally requires Kendall τ ≥ .5 and §26.4. Numeric AnchoredDelta also requires the §25.8 magnitude arm under a predeclared bound. | Sealed scored pairs and separate arm receipts | KILL-GYM-03 |
 | G-CLM-02 | Raw-colour promotion (A-2) | `fchem-claim`; lint G-VV-CGR-03 | Commit 1 | A caller-minted `Color::Validated` is rejected at every cross-pass boundary; the grep gate fails on any positive literal outside `fchem-admit` | Test + lint | Sev-0 (BET-12): withdraw affected rows, audit every consumer |
 | G-RUNG-06† | Per-slot admission (DR-X3-08, -11) | `fchem-claim` + the rung crate | Each slot, from M1 | A slot earns a permission above `SeedPrior` only by beating its cheaper null (R∅, NULL-R) on a frozen paired test that declares cohorts, paired losses, effect, ties, censoring, lot/source clusters and power for the intended use (D-004) | Sealed test record | The slot stays `Prior` |
-| G-RUNG-13† | K1 frozen paired test | `fchem-rung-network`, `fchem-rung-meso`, `fchem-arena` | Month 9; E036 deadline month 6 | SR1b/SR2 outputs beat R∅ and NULL-R on a decision-relevant ordering of crosslinked-PU formulations, powered per D-004 | Sealed test | KILL-RUNG-01 |
+| G-RUNG-13† | K1 frozen paired test | `fchem-rung-network`, `fchem-rung-meso`, `fchem-arena` | Month 9 (E036 data cutoff month 6) | SR1b/SR2 pass §12.5's paired predictive edge on the declared ordering. Compare with NULL-R under §25.5. | Sealed test | KILL-RUNG-01 |
 | G-RUNG-07† | W7 pilot (BET-09) | SR3 campaign lane (§17; code home OPEN-RUNG-17) | Months 2–6 | A density/timing pilot fits one RULE 1.1 run and reproduces a reference liquid density within its band; parameters are dev-only fixtures (D-012) | Run receipt | KILL-RUNG-04: SR3 stays a gated campaign lane with no slot admitted (ADR-015) |
 | G-RUNG-14† | Homopolymer Tg QSPR vs GC vs R∅ (BET-07) | `fchem-rung-gc` | Months 2–6 | Scaffold-grouped blind split (DR-X3-03/04) | Sealed split | Drop QSPR, or cap GC at `Rank` |
@@ -6564,5 +6574,5 @@
 | G-WEDGE-00 | M0, month 2 | Owner packet sent with workspace approval; Tier A pins and G-SUB-01…03 green; G-WK-00 receipt; method-keyed Tg model (C124); licence firewall (G-DATA-06: planted packs rejected 100%); claim/admit core (`Verified` for model-free enclosures, `Validated` deny-all; §7.1); `fchem-molgraph` parses 100% of PolyMetriX's 7,367 PSMILES plus a PubChem test subset deterministically; an fs-matdb round trip replays bit-identically; incremental test build ≤ 60 s; 29 gates live (§48.14); the worker-free journey runs on every merge (D-002) | No M1 crate is created until it passes (KILL-PORT-02) |
 | G-WEDGE-01 | M1, month 6 | Claim relabelled "tooling and PCM thermal handoff proven" (DR-X2-03): worker receipt and replay (G-WK-01); an unsupported assay refused (G-WK-03); a same-recipe history collision (G-ID-01); `J0-touch` and the coating refusal journey on one contract; Tg and PCM metrics as **correctness** gates (Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global / ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85; TARGET); CG0 residuals < 1e-10; same-ISA bit replay; E2E receipt fresh at HEAD | KILL-WEDGE-06, KILL-VV-01; month-4 tripwire per G-DATA-18 |
-| G-WEDGE-02 | M2, month 12 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and stiffness, beating NULL-0/1/2; (2) the coating screen reaches ≥ 80% pairwise ordinal accuracy **on pairs NULL-R cannot decide** (DR-X2-08) and refuses every planted "5-year service-life" query with a typed MR47 refusal; (3) the anti-exploitation suite catches 100% of planted gaming candidates; (4) both flagship journeys run on one CLI/MCP surface with fresh receipts | KILL-WEDGE-06 (month-12 arm); BET-08 fallback |
+| G-WEDGE-02 | M2, month 12 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and stiffness, beating NULL-0/1/2; (2) the coating screen reaches ≥ 80% pairwise ordinal accuracy on the frozen rule-undecidable subset and passes §25.5's predictive comparison, and refuses every planted "5-year service-life" query with an MR47 refusal; (3) the anti-exploitation suite catches 100% of planted candidates; (4) both journeys have fresh receipts on one CLI/MCP surface | KILL-WEDGE-06 (month-12 arm); BET-08 fallback |
 | G-WEDGE-03 | M3, month 18 | MD per-slot admission (G-RUNG-06 on SR3); multi-fidelity escalation beats single-rung budgets by ≥ 3× compute at matched top-k recall; the mechanism-change detector catches a planted two-mechanism non-Arrhenius shift with ≥ 90% power and ≤ 5% false positives; L4 assimilation passes planted truth plus a real MVC-2 holdout if OPEN-OWN-06 funds one, else the row stays NoClaim at L4 | Lanes frozen per KILL-RUNG-02 |
 | G-WEDGE-04 | M4, month 24 | Blind held-out formulation rankings reproduced for both flagships; zero stale receipts; zero open default-path claim-integrity defects; a reproducible third-party verification bundle; every [M] lane graduated or shelved with state; first ER-V attempts | Re-scope before M5 spend |
@@ -6614,5 +6624,5 @@
 | KILL-WK-02† | K-B1-3 | Four consecutive quarterly RECONV failures | G-WK-02 | Earliest month 15 | The worker is permanent, stated as such. This is an acceptable steady state (meta §7) |
 | KILL-DATA-05† | KILL-B7-1 | Any GPL translation, `gaff2.dat`, SGTE, PoLyInfo, COMPASS, ORCA or MACE-OFF23 (ASL) weight in the repo or CI | G-DATA-06 | Continuous | Stop-ship; purge and regenerate cleanly |
-| KILL-RUNG-01 | B2 K1 | SR1b/SR2 do not beat R∅ and NULL-R on the frozen paired test (G-RUNG-13); or no eligible PU series exists by month 6 (`UNMEASURED-KILLED`) | G-RUNG-13; G-DATA-17 | Month 9 (month 6 if no data) | Middle-out is abandoned as a **predictive** ladder: rungs stay Prior/Rank tooling, no predictive claim, no further rung investment, data-led design with physics-guided interpolation. B2 freezes R3 planning; under ADR-015 that means no new SR3 budget until its own G-RUNG-06 passes, and the lane stays on the roadmap |
+| KILL-RUNG-01 | B2 K1 | No material predictive edge in the frozen paired G-RUNG-13 test by month 9, or no eligible PU series by month 6 (UNMEASURED-KILLED). | G-RUNG-13; G-DATA-17 | Months 6 and 9 | Rungs stay Prior/Rank tooling within earned scope. No predictive-value claim or further value spend. SR3 retains its own gate under ADR-015. |
 | KILL-RUNG-02 | B2 K2 | β3 fails as restated per one-hour 8-core run (D-001) | G-RUNG-15 | Month 12 | MD frozen to united-atom PCM and alkyl tasks (W7, W1-UA); no all-atom polymer MD |
 | KILL-RUNG-07† | KILL-B7-2 | QM-free charges fail W3 diffusivity rank parity (τ ≤ SR1a/SR2) against offline OpenMM + AM1-BCC fixtures on ≥ 8 plasticizer/oligomer pairs | OPEN-RUNG-02 test | When W3 is attempted (≥ M3) | Freeze polar all-atom MD until a clean-licence charge pack passes; restrict SR3 to nonpolar united-atom systems (subject to OPEN-OWN-13) |
@@ -6662,5 +6672,5 @@
 | KILL-WEDGE-10† | 14-day receipt freeze (§40.5) | A product crate absent from every journey receipt for 14 consecutive days | G-SUB-06 | Continuous | No new public items until it re-enters a receipt; the operator may merge or delete the plan row (BET-03) |
 | KILL-WEDGE-11† | Contact-chain misfit (§40.5) | The worker's `PcmComposite` + fs-thermal miss the scored benchmarks beyond the declared band (F-E2 ±25 %; BET-06) | J-A-01 scoring | Months 4–6 | No formulation claim from J-A thermal stages; diagnose model form before any repair; re-score only on fresh benchmarks |
-| KILL-WEDGE-12† | Coating screen without teeth (§40.5) | Zero rule-undecidable within-class pairs, or no powered edge over NULL-R (BET-08) | G-GYM-12; MVC-1 | Month 12 | Drop J-B-04's screen; J-B reports measurement plans and refusals |
+| KILL-WEDGE-12† | Coating screen without teeth (§40.5) | No eligible rule-undecidable within-class pairs, or no powered, material predictive edge on that subset under §25.5 | G-GYM-12; MVC-1 | Month 12 | Drop J-B-04's screen; J-B reports measurement plans and refusals |
 | KILL-WEDGE-13† | G′–tack transfer (§40.5) | A powered paired DMA + probe-tack test shows no ordering (BET-10) | Paired DMA + PROT-TACK-01 | When data exist | G′ stays a covariate only; the Rank screen view is withdrawn |
 | KILL-WEDGE-14† | Proxy citation (§40.5) | A J-A or J-B formulation-level claim whose evidence chain cites only proxy gates (homopolymer Tg, pure PCM, synthetic oracles) | Passport audit (G-GYM-15) | Continuous | Claim-integrity defect: withdraw the row, re-run the passport audit over its consumers |
````

### R1-cod_1-06 · Separate the united-atom pilot from the all-atom entry decision

The only named pre-M3 MD probe is united-atom with no Coulomb. K2 needs measured 30,000-atom all-atom throughput before M3 may create the production crate. A united-atom density pass cannot supply that receipt and a microkernel rate omits the end-to-end workload. With E036 the missing receipt closes the all-atom lane regardless of W7. The opening rule also refers to a kill that “passes” and leaves the intermediate performance band at a discretionary decision with no recorded default. The nominal conversion is 10/96 = 0.104167 and 20/96 = 0.208333 ns/hour under the plan's linear assumption. The rounded thresholds can serve as written policy values. [Plan §17.3–§17.7](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L2030), [Plan §44.3](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L5581), [Plan lines 6513–6515 and 6599–6603](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6513).

If all-atom entry remains a real option, reuse the gated off-graph probe slot after W7 for a distinct, capped all-atom timing scope with the same no-production-dependency rule. If that pilot is too costly to commission within the default scope, report the lane closed for lack of evidence. G-RUNG-05 and G-RUNG-06 are still required after an entry decision. **[U]** A scoped probe's build effort and measured throughput are unknown.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -2069,19 +2069,22 @@
 An SR3 slot opens only after: G-RUNG-05 (B2 G-R3; G-VV-CG1-05, CG2-03, CG2-04, CG2-05, CG3-03, CG3-09, CG4-02,
 CG5-05; and B7's TARGET of single-point energy and force parity with an OpenMM MIT CPU fixture below 1e-6
-relative); KILL-RUNG-02 passed; and G-RUNG-06 on that slot against the null in §17.5. Polar slots additionally need
-OPEN-RUNG-02 resolved, or they stay SeedPrior (KILL-RUNG-07).
+relative); the applicable K2 entry decision below; and G-RUNG-06 on that slot against the null in §17.5.
+Polar slots additionally need OPEN-RUNG-02 resolved, or stay SeedPrior (KILL-RUNG-07).
 
 ### 17.7 What changes under the owner's rulings (OPEN-OWN-02, OPEN-OWN-04)
 | Ruling | Effect on SR3 |
 |---|---|
-| **Default** (RULE 1.1 per run; chains not approved; middle-out) | Only the W7 pilot runs. SR3 is a gated campaign lane with zero default-path consumers. M3 scope is built only if BET-09 and KILL-RUNG-02 pass |
+| **Default** (RULE 1.1 per run; chains not approved; middle-out) | W7 is the only scheduled MD run. An explicitly scoped, distinct G-RUNG-15 all-atom timing probe may be added before the month-12 cut without production dependencies or campaign chains. With no qualifying receipt, only W7 scope remains. |
 | **OPEN-OWN-02 = chains approved** within a written campaign envelope | W3, then W1, become schedulable. Each run stays ≤ 1 h, 8 cores, 16 GiB; a chain is one trajectory only if every resume is bitwise (CG4-02); `fchem-runtime` enforces the campaign total and charges retries. Scale: stepwise Tg needs 8–74 runs per replica at GROMACS-class, a Bujok-type diffusion study ≥ 234 (C113); W1 + W2 + W3 at the 8-core target is about 3,100 runs per candidate (DERIVATION; about 11 candidates per fully used 32-core box-year at 20 ns/day, DR-X3-08). Authority is unchanged: G-RUNG-06 still decides each slot |
 | **OPEN-OWN-04 = reading (i), atoms first** | SR3 moves onto the critical path. Prerequisites: OPEN-OWN-02 approved, the mixed-precision kernel, BET-09 and KILL-RUNG-02 passed. J-B's migration slot then takes W3 D as a scheduled input, and the critical path grows by the SR3 build. W4–W6 stay refused under any ruling: the gap is physical, not a policy |
 | **(i) with chains refused** | The plan reports that atoms-first cannot deliver a flagship quantity within RULE 1.1 (C115) and returns the question to the owner |
 
-**KILL-RUNG-02 (B2 K2, restated per 8-core run; D-001).** At month 12, if measured 30k-atom all-atom throughput is
-below 0.10 ns per one-hour 8-core run (B2's < 10 ns/day kill on 32 cores, divided by four), MD is frozen to
-united-atom PCM and alkyl tasks, with no all-atom polymer MD. Between 0.10 and 0.21 ns per run (the 20 ns/day gate
-target), the owner decides which workloads fit a resource allocation (DR-X3-08).
+**KILL-RUNG-02 (K2; D-001).** Freeze the 30k-atom all-atom system, timestep, bonded and long-range workload,
+setup and timing window, compiled configuration and sanctioned host before the probe. In one capped run measure
+production ns per wall hour and retain the scope and resource receipts. W7 liquid density and timing, and a force
+microbenchmark, cannot satisfy this gate. At month 12 classify: no eligible receipt → UNMEASURED-KILLED; < 0.10 ns/h
+→ MEASURED-MISS; 0.10 to < 0.21 → no all-atom entry unless the owner records an eligible bounded allocation for a
+named workload; ≥ 0.21 plus the W7 pass → eligible for M3 all-atom engineering. The first two outcomes and an
+unruled intermediate band keep scope at united-atom PCM or alkyl pilots. Slot permission still requires G-RUNG-05/06.
 
 **BET-14 (the bottom-up bet), as it applies here.** Under the default envelope, every SR3 slot except W7 (and the
@@ -5605,5 +5608,5 @@
 | .6 | `fchem-ir` M3 → M1 | `gym` depends on it; `StudyId` lives here; G-WK-03 traces IR → worker at G-WEDGE-01 | AST + schema for single runs, paired contrasts, replicate sets; lowering only to v1 kinds |
 | .7 | M0 journeys in a `fchem-vv` test target | No `fchem-gym` at M0 (its closure is 17 crates) | Moves into gym at M1; the vv target becomes the replay check. No crate created |
-| .8 | Off-graph probes | G-WK-00 needs a week-1 probe; BET-09's W7 MD pilot (months 2–6) has no host crate before M3 | `probes/r002-tierb/` (expires at G-WK-01), `probes/w7-md-pilot/` (expires at the month-12 K2 decision: folded into rung-md or frozen). At most 2 live; each names its bet or gate; nothing depends on a probe |
+| .8 | Off-graph probes | G-WK-00 and BET-09 need pre-crate probes. G-RUNG-15 may need a distinct all-atom timing case before M3. | `probes/r002-tierb/` expires at G-WK-01. `probes/w7-md-pilot/` may house the separately scoped §17.7 timing case and expires at K2. At most two live probes, with no production dependencies. |
 | .9 | KILL-PORT-02 restated | R1's "more than 10 at G-WEDGE-00" cannot be met: the closed minimum is 12 | Fires on a crate ahead of its row, or more crates at a gate than its row's closed count. R1's wording is kept, marked superseded |
 | .10 | Rows keyed to gates | `J0-touch` needs protocol, wire and fsim-client, none in the M0 row | `J0-touch` starts at the later of G-WEDGE-00 and G-WK-00 (narrows D-002's "as soon as R002 passes") |
@@ -6513,5 +6516,5 @@
 | G-RUNG-07† | W7 pilot (BET-09) | SR3 campaign lane (§17; code home OPEN-RUNG-17) | Months 2–6 | A density/timing pilot fits one RULE 1.1 run and reproduces a reference liquid density within its band; parameters are dev-only fixtures (D-012) | Run receipt | KILL-RUNG-04: SR3 stays a gated campaign lane with no slot admitted (ADR-015) |
 | G-RUNG-14† | Homopolymer Tg QSPR vs GC vs R∅ (BET-07) | `fchem-rung-gc` | Months 2–6 | Scaffold-grouped blind split (DR-X3-03/04) | Sealed split | Drop QSPR, or cap GC at `Rank` |
-| G-RUNG-15† | MD lane decision (B2 K2 restated) | operator + owner | Month 12 | The B2 β3 throughput test (§2 crosswalk; related BET-09) restated per one-hour 8-core run (D-001), with the C113/C116 rulings, decides whether any SR3 slot opens | Timing receipts | KILL-RUNG-02 |
+| G-RUNG-15† | All-atom timing (K2) | operator + owner | Month 12 | Evaluate the scoped all-atom receipt and entry bands in §17.7. W7 remains evidence for G-RUNG-07 alone. | Timing and optional allocation receipts | KILL-RUNG-02 |
 | G-RUNG-11† | SRM lane admission | portfolio owner | ≥ month 12 | A lane starts only with a named blocked decision, a measured kill criterion, a budget envelope inside RULE 1.1 and a free portfolio slot; tight-binding first passes an offline within-family relative-error test against a pinned homologous reference (D-014) | Portfolio record | Lane not created (KILL-PORT-01) |
 | G-DUR-01 | Tack acceptance (A-5) | `fchem-durability` | M2 | An equal-G′ pair with a different counterface or contamination returns Indeterminate or a typed refusal unless probe-tack results exist | Test | Block; G′ never accepts (D-006) |
@@ -6615,5 +6618,5 @@
 | KILL-DATA-05† | KILL-B7-1 | Any GPL translation, `gaff2.dat`, SGTE, PoLyInfo, COMPASS, ORCA or MACE-OFF23 (ASL) weight in the repo or CI | G-DATA-06 | Continuous | Stop-ship; purge and regenerate cleanly |
 | KILL-RUNG-01 | B2 K1 | SR1b/SR2 do not beat R∅ and NULL-R on the frozen paired test (G-RUNG-13); or no eligible PU series exists by month 6 (`UNMEASURED-KILLED`) | G-RUNG-13; G-DATA-17 | Month 9 (month 6 if no data) | Middle-out is abandoned as a **predictive** ladder: rungs stay Prior/Rank tooling, no predictive claim, no further rung investment, data-led design with physics-guided interpolation. B2 freezes R3 planning; under ADR-015 that means no new SR3 budget until its own G-RUNG-06 passes, and the lane stays on the roadmap |
-| KILL-RUNG-02 | B2 K2 | β3 fails as restated per one-hour 8-core run (D-001) | G-RUNG-15 | Month 12 | MD frozen to united-atom PCM and alkyl tasks (W7, W1-UA); no all-atom polymer MD |
+| KILL-RUNG-02 | B2 K2 | G-RUNG-15 lacks an eligible receipt, measures < 0.10 ns/h or lands in the intermediate band without a recorded allocation (§17.7) | G-RUNG-15 | Month 12 | No all-atom polymer MD. United-atom PCM or alkyl scopes only if separately eligible. |
 | KILL-RUNG-07† | KILL-B7-2 | QM-free charges fail W3 diffusivity rank parity (τ ≤ SR1a/SR2) against offline OpenMM + AM1-BCC fixtures on ≥ 8 plasticizer/oligomer pairs | OPEN-RUNG-02 test | When W3 is attempted (≥ M3) | Freeze polar all-atom MD until a clean-licence charge pack passes; restrict SR3 to nonpolar united-atom systems (subject to OPEN-OWN-13) |
 | KILL-PORT-01 | B2 K4 | Any [M] lane started before month 12, or without its own measured kill criterion | Portfolio record; G-RUNG-11 | Continuous | Lane stopped. Each lane has a measured kill; under E036 an unmeasured one counts as killed. The program owns its portfolio; an upstream FrankenSim slot is never counted as local capacity (DR-X3-16) |
````

### R1-cod_1-07 · Make virtual confirmation's error bound conditional on its actual draws

The αᵢ schedule is summable and spending is atomic. But the plan can draw many interior points of one sealed grid under one fitted world. It then calls points sharing a solver one cluster, leaving the design with either pseudoreplication or only one unit. Sealing one deterministic grid provides a useful check at its points without giving repeated independent worlds. The 2,000-campaign control only probes one scripted null. In particular the proposed acceptance permits 123/2,000 = 0.0615, and the rejection tail under a true campaign probability of 0.05 is P(X ≥ 124) = 0.00953258. That is reasonable as a regression threshold, but cannot establish the desired ≤0.05 probability. [Plan §27.2](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L3014), [Plan §50.2](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6505), [Safe anytime-valid inference, Ramdas et al.](https://arxiv.org/abs/2210.01948).

After each commit, draw independent sealed world blocks conditional on the information already released. Pair candidate/null within a block and resample only genuinely independent inputs of a declared world generator. A fixed solver and a fixed variant set condition the result. Shared random fits, batches and parameter draws make dependent records one block. Freeze the material margin, block-level loss, invalid-run outcome and fixed-n test or conditional e-process. If that null or plausible power cannot be specified, only a scoped deterministic sensitivity receipt is available. Publish the attained simulation error count beside an uncertainty bound as a diagnostic.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -3019,16 +3019,18 @@
 10 and 5.15× at request 500 relative to one test at α = 0.05 (robotics §24.13).
 
-**DESIGN (request i).** Commit (candidate, baseline, task, claim, study type, rule, clusters, budget) with an
-idempotency key before any world exists → spend α_i atomically, once per committed request across users, retries and
-cancellations → draw fresh clusters from a sealed key → run paired → answer with a receipt only (decision, index,
-level, units, hash) → on close, reveal and retire the family. Amendments (X4 §4; DR-X4-10): points sharing a fitted
-model, lot or solver are **one cluster** (A-7); only receipt fields leave confirmation on every surface, including
-`explain`, traces and errors; a **planted positive (power) control** runs with every battery, because an always-refuse
-arm passes any test that bounds only false acceptance; Unstated parameters are never randomised (INV-GYM-05).
+**DESIGN (request i).** Commit candidate, baseline, task, estimand, material effect, block-level loss, missing-outcome
+policy, test, draw count and power before world draws and atomically debit α_i. Each block pairs candidate/baseline
+under one fresh draw from a registered conditional world generator. Condition on the declared fixed model and
+variant suite, and aggregate any shared random fit, batch or parameter draw before inference. The request test
+must be level α_i conditional on all previous receipts, stopping choices and discovery information. A fixed-n
+test gets one look; a sequential test uses a registered conditional null. Under this rule, the chance of at least
+one false promotion is bounded by Σ_i α_i even with adaptive requests. A deterministic sealed grid or a battery
+with no justified sampling law gets a sensitivity receipt without statistical promotion. Retain the receipt-only
+release, the planted positive control and the rule against randomising Unstated parameters.
 
 | Gate | Threshold (TARGET) | When |
 |---|---|---|
-| G-GYM-07 | 2,000 simulated no-signal campaigns at α = 0.05, each with 500 adaptive retries by a scripted adversary that sees all discovery data: false promotions in ≤ 123 campaigns (Binomial(2000, 0.05) upper tail 0.0123 at 123; X4 §1.1); reused points at a constant level give > 99 % false promotion under the planted reuse driver | month 12 (M2) |
-| G-GYM-10 | A-7: the gate fails an always-refuse model on the planted positive and charges shared-batch variants as one cluster | M1 planted fixture; full run month 12 (M2) |
+| G-GYM-07 | Conditional validity argument + executable checks of draw commitments, alpha debits and retirement. Regression: ≤ 123 false promotions in 2,000 independent no-signal campaigns at α=.05 with 500 adaptive retries each. Report count and uncertainty as a diagnostic. A known-bad constant-level reuse control must exceed 99%. | month 12 (M2) |
+| G-GYM-10 | A-7: an always-refuse model fails the planted positive. Shared-batch variants and a grid from one random world are each counted as a single block. A deterministic sensitivity receipt cannot promote statistically. | M1 planted fixture; full run month 12 (M2) |
 
 **OPEN-GYM-06.** Sealed grid size and reserved variants. *Default:* sealed interior points at 25 % of each box's grid
@@ -6523,5 +6525,5 @@
 | G-GYM-05 | Mechanism discrimination (GATE-GYM-05) | `fchem-gym` | Month 12 (M2) | GF-04: VOI picks the discriminating pair in ≥ 90% of 100 seeded planted cases | Seeded run | Gap ladder only |
 | G-GYM-06 | Prediction seals (GATE-PRED-01) | `fchem-gym` | Month 9 (M2) | FCHEM-GYM-PRESEAL-INGEST (alias FCHEM-REF-850) fires on a pre-seal ingest; the seal chain replays; a reordered seal is rejected | Tests | No sealed prediction is scored |
-| G-GYM-07 | Blind qualification (GATE-QUAL-CHEM-01) | `fchem-gym` | Months 9–12 | 2,000 simulated no-signal campaigns at α = 0.05, each with 500 adaptive retries by a scripted adversary that sees all discovery data: ≤ 123 false promotions; reused points at a constant level give > 99% false promotion | Simulation receipt | No virtual qualification |
+| G-GYM-07 | Blind qualification (GATE-QUAL-CHEM-01) | `fchem-gym` | Months 9–12 | §27.2 conditional test and budget verification plus the 2,000-campaign smoke test and planted reuse control | Design, accounting and simulation receipts | No virtual qualification |
 | G-GYM-08 | VOI vs heuristic (GATE-VOI-01) | `fchem-gym` (fs-voi, FD-06) | Months 9–12 | Planted campaigns (20 candidates, 4 requirements): VOI resolves all resolvable verdicts at ≤ 0.7× the cost of `heuristic_choice`, ten paired seeds, 95% paired lower bound > 0 | Seeded campaigns | KILL-GYM-02 (the gap ladder, already the M1 default, DR-X4-6) |
 | G-GYM-09 | Late-ingest attack (A-1) | `fchem-gym`, `fchem-ledger` | M1 planted refusal fixture; full run month 9 (M2) | A measurement acquired before the prediction seal but ingested after it is refused despite a valid checksum and ledger order (independent acquisition commitment, DR-X4-9) | Test | No qualification |
````

### R1-cod_1-08 · Protect measured ingest while testing extraction parity

§23.5 labels the Hongda fixture evaluator parity only, but §50.2 requires the pack to be ingested as a measured record. §35.2 likewise asks to push a virtual trace through both entry points and match the observations byte-for-byte. The pinned record contains an `observation` metadata row describing fitted axial coefficients, no supplied raw loading/unloading history, conditions unknown and unstated parameter uncertainty. That row is useful provenance for a source fit. Treating it as a physically measured output trace would violate §22.2 and allow the registry to make the parity test stronger than its inputs. [Plan §23.5](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L2652), [Plan lines 4089–4091 and 6520](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L4089), [Hongda properties at fc82b4ab2e, lines 2–10](../../../frankensim/data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv#L2). Verified by `git -C ../frankensim show fc82b4ab2e:data/matdb/seed-v1/hongda-pu65-deng2025-prony-reference/properties.tsv`.

Use the current fit to test the axial evaluator and scope refusal, and run both normalizers against synthetic input with synthetic origin preserved. Compare the normalized extraction values and flags only. Physical end-to-end ingest parity requires a separate licensed raw instrument fixture and its expected extraction. **[U]** Qualifying physical fixture availability remains open.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -2655,5 +2655,5 @@
 |---|---|---|---|
 | G-GYM-01 | Known answers | GF-01 (Prony DMA: E′ = 5.5 MPa, E″ = 4.5 MPa, tan δ = 0.81818), GF-02a (PCM DSC integral 240 kJ/kg), GF-02b (contact 26.5 °C over a declared early-time window), GF-03 (CS = 0.3894) within tolerance on C1 | month 4 (M1) |
-| G-GYM-02 | Parity, as amended by DR-X4-8 | `hongda-pu65-deng2025-prony-reference` gives **source-bound evaluator parity only** (it is an axial Prony fit, not a raw trace); both extraction backends agree bit for bit on independent *synthetic raw* traces (PO-GYM-05); real parity waits for a licensed raw trace with a matching method | month 4 (M1) |
+| G-GYM-02 | Evaluator and extraction parity, DR-X4-8 | Hongda source coefficients pass source-bound axial evaluator parity only. G-DATA-11 runs both normalizers and the shared extraction on identical synthetic raw data in fixture mode, preserves synthetic origin, and checks bit equality of extracted values and extraction flags. Production ingest refuses the synthetic artifact as a physical observation. Report real raw-trace parity separately when a matching licensed trace exists. | month 4 (M1) |
 | G-PROT-01 | A-3 and A-8 | Prony evaluation reproduces the Hongda fit; a 32–34 °C shear query on it refuses; GF-01's out-of-band negative control refuses through `LoweredModel::modulus_checked` | month 4 (M1) |
 
@@ -4087,7 +4087,7 @@
   receipt and kept for the life of any claim that cites them. The lab contract's data rights set the tier. Without
   redistribution rights, the data is T-QUARANTINE and only derived receipts are shared.
-- **Same extraction.** `ingest.observation` calls the same `fchem-protocol` extraction functions (tan δ peak, DSC
-  baseline and integration, compression-set formula) as a virtual run. Gate G-DATA-11: a virtual trace pushed through
-  both entry points yields byte-identical observations.
+- **Same extraction.** Measured and virtual paths call the same `fchem-protocol` extraction functions (tan δ peak,
+  DSC baseline and integration, compression-set formula). G-DATA-11 compares normalized extraction results on
+  synthetic fixtures. The production measured-ingest boundary must refuse the identical synthetic payload as physical.
 - **Fitters** (detail in §36): DMA → Prony; multi-temperature DMA → WLF or Arrhenius after TTS tests; DSC → Tg, ΔH,
   onsets; PCM cycling → Q_N/Q_0 on the fixed original mass basis. Each emits a card and a `FitReceipt`.
@@ -4110,5 +4110,5 @@
 | NL-09 | Shadow Lab and any `Backend::Synthetic` output never enter chemdb, a holdout, a score or an ER rung. |
 | G-DATA-10 | Full Shadow round trip: the kit runs, every artefact is tagged `SHADOW`, and the verifier refuses ER-V. |
-| G-DATA-11 | Ingest and virtual extraction are byte-identical on shared traces. |
+| G-DATA-11 | Virtual and fixture-ingest normalizers produce byte-identical extraction results while preserving synthetic origin; production physical ingest refuses the synthetic artifact. |
 | OPEN-DATA-09 | The independent commitment mechanism (lab timestamp, third-party deposit). Default: no ER-V score without one. |
 
@@ -6491,5 +6491,5 @@
 | G-DATA-09† | MVC-0 complete (§34.5) | data lead | §34 | Every MVC-0 row has stated uncertainty or a multi-source spread; splits frozen and lineage-audited; seal recorded before any model sees the holdout | MVC-0 manifest and seal | Gate stays red (§34.5) |
 | G-DATA-10† | Shadow round trip (§35.2) | §35 | §35 | Full Shadow round trip: the kit runs, every artefact is tagged `SHADOW`, and the verifier refuses ER-V | Shadow Lab run | Gate stays red (§35.2) |
-| G-DATA-11† | Shared extraction (§35.2) | §35 | §35 | Ingest and virtual extraction are byte-identical on shared traces | Trace fixtures | Gate stays red (§35.2) |
+| G-DATA-11† | Shared extraction (§35.2) | §35 | §35 | Extracted values and flags on shared synthetic fixtures match bitwise. The same payload cannot become a physical observation. | Synthetic extraction and refusal fixtures | Gate stays red (§35.2) |
 | G-DATA-12† | Analysis planted-truth suite (§36) | §36 | §36 | Synthetic Generalized Maxwell spectra recover E_i, τ_i within tolerance; two-Tg and non-superposable data refused; synthetic DSC with known ΔH recovered; negative-weight Prony refused | Planted-truth fixtures | Gate stays red (§36) |
 | G-DATA-13† | Mandatory endpoint axes (§36) | `fchem-packs` | §36 | A card missing its endpoint's mandatory axes is refused by `fchem-packs lint` (DR-X1-4) | Lint | Gate stays red (§36) |
@@ -6518,5 +6518,5 @@
 | G-PROT-01 | Scope and out-of-band (A-3, A-8) | `fchem-protocol` | M1 | Prony evaluation reproduces the Hongda source fit (evaluator parity); a 32–34 °C **shear** query refuses (axial fit, unknown test T and RH); the GF-01 negative control refuses through `LoweredModel::modulus_checked` | Tests | Block |
 | G-GYM-01 | Known answer (GATE-GYM-01) | `fchem-protocol` | Month 3 | GF-01, GF-02a, GF-02b, GF-03 within tolerance on C1; extraction rules reproduce every labelled trace | Tests | Block G-WEDGE-01 |
-| G-GYM-02 | Parity (GATE-GYM-02) | `fchem-protocol` | Month 3 | The `hongda-pu65-deng2025-prony-reference` pack ingested as a measured record and re-evaluated as a virtual record through `oscillatory_sweep` gives identical observables (consistency, not validation); PO-GYM-05 bit for bit | Test | Block |
+| G-GYM-02 | Parity (GATE-GYM-02) | `fchem-protocol` | M1 | §23.5 source-bound axial fit replay and G-DATA-11 synthetic extraction parity pass. Physical parity is a separate raw-trace receipt. | Fit replay and extraction receipts with origin | Block |
 | G-GYM-03 | Refusals and detectors (GATE-GYM-03) | `fchem-arena` | Month 6 | Every refusal code fires on its planted input; every detector flags its planted exploit and passes an honest control | Tests (G-VV-CGX-01) | Block campaigns; BET-15 |
 | G-GYM-04 | Accounting (GATE-GYM-04) | `fchem-arena` | Month 6 | Scorecard columns sum to the battery size on 100 random batteries; a planted out-of-domain run appears in its column; the null arm is present on every scored claim | Tests | Block scoring |
````

### R1-cod_1-09 · Give grid verdicts a joint uncertainty and accounting rule

The declared grid prevents continuous-domain overclaim, but §25.3 calls full per-atom uncertainty conservative for a conjunction. That is true for deterministic simultaneous enclosures. If ten independent 95% intervals are used, their joint coverage is 0.95^10 = 0.5987369. A selected witness for an existential clause also needs accounting across the search over points. The grammar never bounds Nat away from an empty grid, so a literal implementation can accept a universal clause with no evaluation. §22.5 and §25.6 also disagree on whether invalid/out-of-domain/refused is a verdict or a run outcome. Keeping both axes allows a failed run to be both counted and Indeterminate. [Plan §22.3–§22.5](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L2473), [Plan §25.2–§25.6](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L2763).

Require a finite nonempty statically expanded grid and freeze the simultaneous inferential family before outcomes. Default to a union-bound allocation per uncertain comparison at the report's advertised level, or an audited simultaneous bound. Without either, emit pointwise statuses with no inferential aggregate. For a quantified tolerance result use the exact grid scope even when it passes. Check with `python3 -c 'print(.95**10)'`.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -2793,12 +2793,17 @@
 | `exists-cond` | any point Satisfied (witness attached) | every point Violated | Indeterminate | max over grid |
 
-**DESIGN.** Quantifiers range over the declared grid only. A claim about the continuous box needs an fs-ivl enclosure
-result (OPEN-GYM-08). **GF-09** (new, known answer; X4 §4): for m(x) = (x − ½)² − 1/100, the grid {−1, 0, 1} gives
-margins {56/25, 6/25, 6/25}, all positive, while m(½) = −1/100. The verdict over the grid is Satisfied and is printed as
-"Satisfied on grid G"; a request to report it as satisfied on [−1, 1] is refused (FCHEM-GYM-GRID-SCOPE). Uncertainty
-shared between atoms is not used to tighten a conjunction; each atom carries its full budget (conservative).
+**DESIGN.** Every quantified grid is finite, nonempty and expanded before any outcome. Reject empty or invalid
+grids at task admission. A continuous-box claim needs an fs-ivl enclosure (OPEN-GYM-08). **GF-09:** m(x) =
+(x − ½)² − 1/100 gives {56/25, 6/25, 6/25} on {−1, 0, 1}, while m(½) = −1/100. Print "Satisfied on grid G";
+a claim on [−1, 1] is refused (FCHEM-GYM-GRID-SCOPE). Deterministic enclosures can compose directly.
+For a confidence-qualified formula, predeclare the joint family of evaluated atoms and grid points and use an
+audited simultaneous uncertainty construction or allocate the family error budget across all stochastic comparisons
+by a union bound. This also covers an existential witness chosen after evaluation. Without a joint budget, report
+pointwise results only and an Indeterminate qualification. Test ten independent pointwise 95% intervals as a
+negative control for a 95% joint label.
 
 **DESIGN.** `forall-tol` ranges over declared manufacturing tolerances of the *controlled* inputs (weighing error per
-component, index ± points, cure temperature ± K, film thickness ± %); a candidate that passes is "robust-satisfied"
+component, index ± points, cure temperature ± K, film thickness ± %). A candidate that passes is reported as
+"robust-satisfied on grid G" with the applicable joint scope (IW-30).
 (IW-30). It differs from the `parameter-sensitive` detector, which perturbs card uncertainty (§28.3). Tolerance values
 are owner- or process-defined [U]; without them `forall-tol` is not evaluated and "robust-satisfied" is never printed
@@ -2838,15 +2843,11 @@
 ### 25.6 Verdicts and scorecards
 
-**DESIGN.** A scorecard is a table of verdict cells (candidate × requirement) and run outcomes, with intervals, and no
-single scalar unless the task defines one (robotics §24.8).
-
-| Column (exactly one per cell, INV-GYM-04) | Meaning |
-|---|---|
-| `satisfied`, `violated` | Binary verdicts, with margin and binding point; `violated` broken down by binding atom |
-| `indeterminate` | With flipping unknowns, each with gap, minimum flip effect and action class |
-| `invalid`, `out-of-domain`, `refused` | Numerical fault or CG0 audit failure (a study error, weight zero in fits); a rung could not speak (axis named); not admitted (code listed) |
-
-Each null arm gets a parallel set of the same columns plus `no-prediction`. Rates are printed with two denominators
-(all cells; cells not out-of-domain), and invalid and out-of-domain rates are compared between arms (X4 §4).
+**DESIGN.** A scorecard has two linked totals. Each planned candidate × requirement cell has one of Satisfied,
+Violated or Indeterminate (with its binding point, margin and unresolved causes). Every attempted run, including
+retries, has exactly one `RunOutcome` (§22.3). A cell with no usable input is Indeterminate and carries a reason
+such as invalid, out-of-domain, refusal, cancellation or missing data. An unused invalid run does not erase other
+usable evidence for the cell. Weight zero in a fit does not remove an outcome from controlled comparison.
+Each null arm gets the same two totals and marks its missing prediction explicitly. Report rates over the full
+frozen cohort and, for diagnosis, over in-domain cells. Only the frozen cohort enters comparative qualification.
 
 ### 25.7 Pre-analysis plans
@@ -6520,5 +6521,5 @@
 | G-GYM-02 | Parity (GATE-GYM-02) | `fchem-protocol` | Month 3 | The `hongda-pu65-deng2025-prony-reference` pack ingested as a measured record and re-evaluated as a virtual record through `oscillatory_sweep` gives identical observables (consistency, not validation); PO-GYM-05 bit for bit | Test | Block |
 | G-GYM-03 | Refusals and detectors (GATE-GYM-03) | `fchem-arena` | Month 6 | Every refusal code fires on its planted input; every detector flags its planted exploit and passes an honest control | Tests (G-VV-CGX-01) | Block campaigns; BET-15 |
-| G-GYM-04 | Accounting (GATE-GYM-04) | `fchem-arena` | Month 6 | Scorecard columns sum to the battery size on 100 random batteries; a planted out-of-domain run appears in its column; the null arm is present on every scored claim | Tests | Block scoring |
+| G-GYM-04 | Accounting (GATE-GYM-04) | `fchem-arena` | Month 6 | On 100 random batteries, cell verdict totals equal planned cells and run outcomes equal executed attempts. A planted out-of-domain run yields an Indeterminate cell when it is the only input. Nulls and missing predictions remain counted. Empty grids and unbudgeted joint labels refuse per §25.3. | Tests | Block scoring |
 | G-GYM-05 | Mechanism discrimination (GATE-GYM-05) | `fchem-gym` | Month 12 (M2) | GF-04: VOI picks the discriminating pair in ≥ 90% of 100 seeded planted cases | Seeded run | Gap ladder only |
 | G-GYM-06 | Prediction seals (GATE-PRED-01) | `fchem-gym` | Month 9 (M2) | FCHEM-GYM-PRESEAL-INGEST (alias FCHEM-REF-850) fires on a pre-seal ingest; the seal chain replays; a reordered seal is rejected | Tests | No sealed prediction is scored |
````

### R1-cod_1-10 · Bind green status to executed and applicable evidence

Registry rule 2 checks resolvable references and rule 7 checks liveness. The schema specifies a `last_run` field without an exact binding to the candidate, battery, tolerance, fixture and declared scope. §50.0 records a commit, but does not instruct the checker how to handle reuse after a relevant input changes. There are two further local gaps. The accepted class enum includes eight variants, yet the floor has no row for ShortHorizonReachability or BroadbandSpectrum. The seeded J0 contact-temperature value is labelled root-or-event-time without declaring a root or event. It can therefore inherit a mechanically complete battery that is irrelevant to the stated quantity. [Plan §48.12 and §49.1–§49.4](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6181), [Plan §50.0](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6433), [FrankenSim at fc82b4ab2e, claim_class.rs:9–38, 86–98](../../../frankensim/crates/fs-evidence/src/claim_class.rs#L9).

Require the checker to derive `green` against candidate inputs or an explicitly verified equivalent dependency digest. A code dependency, tolerance, fixture, scope, or obligation edit stales the old result. Declare unsupported classes explicitly, and require every classification to resolve its evidence regime. Keep the seeded contact row key for continuity. Specify an Estimated continuous transient path with a scoped local no-class exception instead of assigning an event that was never observed. Any actual event-time quantity gets its own row and enclosure floor. Numeric labels also require a separate check. A rational radicand can have an irrational root, so “Exact” for a general gel-point enclosure conflicts with §15.2. As a direct example from that formula, r = 1/2 and f_w = g_w = 3 produce 1/√2.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -6040,5 +6040,5 @@
 | CG0-09 | Species-thermo consistency | `fchem-packs` (card lint); `fchem-thermo-bridge` | dh/dT = c_p and ds/dT = c_p/T to 1e-10; g = h − Ts; range-boundary jumps ≤ the declared bound; K(ΔG°) = k_f/k_r to 1e-12 | PD-18 h-coefficients inconsistent with c_p | A consistent NASA-9 card | M0 (lint); M2 (bridge) |
 | CG0-10 | Viscoelastic causality | `fchem-rung-meso`; worker; arena detector `kk-violation` | Prony passes Kramers–Kronig by construction (test kept); non-Prony sources need a declared tail and model support, else `kk-unsupported` | PD-19 high G′ with low G″ (PO-GYM-04) | Positive-weight Prony spectrum | M2 |
-| CG0-11 | Network and gel identities | `fchem-rung-network` | Exact rational gel point; w_sol ∈ [0, 1], = 1 below p_c, continuous at p_c; ν_e ≥ 0; Macosko–Miller inside the kinetic-MC CI | PD-20 number-average functionality in place of weight-average | Flory–Stockmayer closed form | M2 |
+| CG0-11 | Network and gel identities | `fchem-rung-network` | Exact rational operations through the radicand where available, with a certified enclosing interval for the root. w_sol ∈ [0, 1], = 1 below p_c and continuous at p_c. ν_e ≥ 0. Macosko–Miller falls inside the predeclared ideal kMC comparison interval. | PD-20 number-average functionality in place of weight-average | Rational and irrational gel-point fixtures, tested against exact radicands | M2 |
 | CG0-12 | Statistical inputs | `fchem-polymer` | Mw ≥ Mn > 0, Đ ≥ 1, exact or interval normalisation | PD-21 Đ < 1 refused | A valid MWD artefact | M0 |
 
@@ -6187,10 +6187,12 @@
 |---|---|---|
 | `conserved-quantity` (`DiscreteBalanceCertificate`) | Element balance, mass closure, PCM composite enthalpy closure | CG0-01…04, CG0-09, CG5-01 |
-| `root-or-event-time` (`IntervalRootOrTaylorEnclosure`) | Gel point or gel time; PCM onset; contact-temperature event | CG2-01; an fs-ivl interval enclosure of the root; CG0-11 only when the root is a gel point (DESIGN; B6 lists it for the whole class) |
+| `root-or-event-time` (`IntervalRootOrTaylorEnclosure`) | Gel point, gel time, or registered PCM onset/event-time predicate | CG2-01; a declared root equation or event predicate with an interval enclosure; CG0-11 for gel point |
+| `short-horizon-reachability` (`ValidatedReachabilityTube`) | Unsupported in v1 | Refuse until an explicit applicable battery and evidence regime are adopted |
+| `broadband-spectrum` (`DistributionalSpectralValidation`) | Unsupported in v1 | Refuse until an explicit applicable battery and evidence regime are adopted |
 | `local-stability` (`SpectralOrLyapunovCertificate`) | Miscibility, spinodal direction | CG0-07; a Hessian sign certificate; "not a global stability certificate" kept (`fs-thermochem/CONTRACT.md:663-664`) |
 | `long-horizon-mean-load` (`StatisticalObservableWithModelEvidence`) | MD density, D, δ, ΔTg | CG1-05, CG2-03…05, CG3-03, CG3-09, CG4-02, CG5-05, CGX-03 |
 | `duty-cycle-reliability` (`SequentialRareEventStatistics`) | DUR4 durability via fs-govern CR-07 | Before measurement only the machinery: fs-eproc type-I error at adversarial stopping times ≤ α under simulated nulls. No physical row goes green before MVC-2 |
 | `exact-long-chaotic-trajectory` (`NoUsefulBound`) | Any request for a specific MD trajectory as a claim | A refusal gate (FCHEM-REF-304) |
-| `none` (DESIGN; ordinal or contrast forms, DR-X4-3, UA-14) | Rank-capped rankings, anchored contrasts | Exactness floor only; `permission_ceiling` ≤ `Rank` until G-CLM-01 passes (OPEN-VV-10) |
+| `none` (local claim form, DR-X4-3; UA-14) | Ordinal, anchored contrasts and the explicitly registered J0 contact-temperature value transient (X-Consist) | Exactness floor plus the applicable scoped battery. The J0 transient is Estimated and capped at Rank. Numeric contrast use requires G-CLM-01. |
 
 | Exactness (registry vocabulary, `kitchen_claims.rs:35`) | Additional obligation |
@@ -6306,5 +6308,5 @@
 | `owner_crates` | crate names from §44 | kitchen | Each exists or the row stays `unimplemented` |
 | `rung` | `SR0`, `SR1a`, `SR1b`, `SR2`, `SR3`, `SRM-*`, `WK` (worker), `GYM` | R1 §3.1 | — |
-| `claim_class` | the eight fs-evidence classes (kebab) or `none` | `claim_class.rs` | `none` only with an ordinal or contrast form (OPEN-VV-10) |
+| `claim_class` | the eight fs-evidence classes (kebab) or `none` | `claim_class.rs` | The active obligation map must explicitly support it. `none` is limited to the scoped local categories in §48.12. |
 | `claim_form` | `Prior`, `Ordinal`, `AnchoredContrast`, `Absolute`, `MechanismDiscrimination`, `NoUsefulBound` | R1 §4.3 | `NoUsefulBound` rows name the deciding measurement |
 | `exactness` | `X-Exact`, `X-Consist`, `X-Struct`, `X-Est` | kitchen | Selects the battery floor with `claim_class` |
@@ -6316,5 +6318,5 @@
 | `implementation_status`; `gate` | `unimplemented`, `implemented`; `ungated`, `green`, `refused` | kitchen D21 | — |
 | `gate_battery` | `G-VV-*` and other `G-*` ids | B6 §5.6 | ⊇ the §48.12 floor |
-| `gate_evidence` | `{ gate_id: { planted, honest, last_run } }` | B6 CGR-06 | Every battery id, for `green` |
+| `gate_evidence` | Per-gate execution receipt binding candidate revision or verified input digest, gate and fixture revisions, tolerance/policy hashes, scope, outcomes and run environment | B6 CGR-06 | Current executed evidence for every battery id, for `green` |
 | `live_default` | `"yes"`, `"no"` | D25 | `"yes"` needs green + `budget_row` |
 | `determinism` | `cross-isa`, `same-isa`, `one-host`, `statistical`, `fast-mode` | kitchen; B6 | Weakest owner's ceiling |
@@ -6333,5 +6335,5 @@
 { "subject_family": "touch", "numerical_image": "wk-pcm-composite-contact-transient", "qoi": "contact-temperature",
   "owner_crates": ["fchem-protocol", "fchem-fsim-client", "fchem-wire", "fchem-formulation", "fchem-fsim-worker"],
-  "rung": "WK", "claim_class": "root-or-event-time", "claim_form": "Absolute", "exactness": ["X-Consist"],
+  "rung": "WK", "claim_class": "none", "claim_form": "Absolute", "exactness": ["X-Consist"],
   "numerical_kind": "Estimate", "declared_color": "estimated", "er_rung": "ER-E0", "dur_rung": null,
   "permission_ceiling": "Rank", "null_arms": ["R-NULL", "NULL-0", "NULL-1"],
@@ -6365,8 +6367,8 @@
 |---|---|---|---|---|
 | J0-touch | pcm-composite / wk-phase-composite-dsc / dsc-integrated-enthalpy | conserved-quantity / Absolute / X-Consist | Estimate / estimated | CG0-01…04, CG0-09, CG2-01, CG2-02, CG1-03, CG3-10, CG5-01 |
-| J0-network | pu-network / sr1b-flory-stockmayer / gel-point | root-or-event-time / Absolute / X-Exact | Exact / **estimated** | CG0-01, CG0-11, CG0-12, CG2-01, CG3-07, CG3-11, CG5-02 |
-
-The gel point is numerically exact but still a **model** output, so its colour is `estimated` (`Verified` is only for
-model-free enclosures, D-005, rule 12). No row is green before its owners exist and its battery is live (rules 2, 7).
+| J0-network | pu-network / sr1b-flory-stockmayer / gel-point | root-or-event-time / Absolute / X-Exact (exact fixture) | Enclosure / **estimated** | CG0-01, CG0-11, CG0-12, CG2-01, CG3-07, CG3-11, CG5-02 |
+
+The gel point is the enclosure of a root of the stated model, so its colour is `estimated`. Exact arithmetic for
+an input or a radicand does not label a general root Exact. No row is green before its owners and battery are live.
 
 ### 49.3 `xtask check-chem-claims` rules
@@ -6375,11 +6377,15 @@
 
 1. **D21.** Rows and gate ids are never deleted relative to HEAD; a superseded row carries `superseded_by`.
-2. **Verification-Tooling Honesty.** `green` requires `implemented` plus resolvable in-tree evidence for every id in
-   `gate_battery`, and a `gate_evidence` entry with planted and honest refs for each.
+2. **Verification-Tooling Honesty.** Derive `green` only from `implemented` and a successful candidate-bound
+   execution receipt for every applicable gate. Verify the honest and planted outcomes and input identities.
+   Reuse is allowed only when the dependency, policy, obligation, fixture and scope digests match. Missing,
+   stale, failed or inapplicable evidence leaves the row `ungated`. A changed implementation with unchanged
+   test names is the stale-evidence negative control.
 3. **D25 + RULE 1.1.** `live_default: "yes"` requires `green` and a `budget_row` within ≤ 16 GiB, ≤ 8 cores and
    ≤ 3600 s, backed by a measured receipt. SR3 and SRM rows are campaign jobs and are never `live_default`.
 4. **Determinism composes by the weakest owner** (CG5-01 ceilings; `one-host` < `same-isa` < `cross-isa`).
 5. **Flags are string enums**, because FrankenSim's in-house JSON parser collapses booleans.
-6. `gate_battery` ⊇ the §48.12 floor for the row's `claim_class` and `exactness`.
+6. Require a supported and applicable class and exactness floor under §48.12. A class with no map or an
+   unmatched evidence regime is refused. Verify `gate_battery` ⊇ the floor and the declared scope gates.
 7. **CGR-06 liveness** for every battery id.
 8. `permission_ceiling: "AbsoluteThreshold"` is refused for X-Est rows and for any SR3 Tg row ("absolute Tg always
@@ -6408,6 +6414,6 @@
 - `conserved-quantity`, X-Consist: pcm-composite / wk-phase-composite-dsc / dsc-integrated-enthalpy; film-migration /
   sr2-fick-partition / mass-loss-curve.
-- `root-or-event-time`: touch / wk-pcm-composite-contact-transient / contact-temperature (X-Consist); pu-network /
-  sr1b-flory-stockmayer / gel-point (X-Exact).
+- `none`: touch / wk-pcm-composite-contact-transient / contact-temperature (X-Consist local transient per §48.12).
+- `root-or-event-time`: pu-network / sr1b-flory-stockmayer / gel-point (X-Exact model equation with root enclosure).
 - `long-horizon-mean-load`, X-Est: foam / sr2-gibson-ashby / relative-modulus; md-alkane / sr3-trappe-ua-nvt /
   liquid-density.
````

### R1-cod_1-11 · Make the test-planner fallback independent of VOI

§22.5 says month 18 and the gap ladder. §51.1 says month 12 and a VOI recommendation. Under KILL-GYM-02 VOI can be disabled permanently, so the latter trigger becomes unmeasurable. Unset owner thresholds make every atom Indeterminate by construction. Counting those cells as evidence for virtual incapacity misattributes a governance choice. The trigger also lacks a stable denominator and can over-apply the fallback to passing atoms. Use month 18 as an explicit policy selection matching §22.5 and M3's calendar, and preserve useful capabilities outside the tested cohort. [Plan §22.5](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L2515), [Plan §25.4 and §27.4](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L3076), [Plan lines 6636–6637 and 7845](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6636).

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -2523,5 +2523,5 @@
 | **INV-GYM-12** (new) | `VirtualObservation` and `MeasuredObservation` are distinct types sharing `ObservationShape`; no conversion from virtual to `ObservationRef` exists in any public API | M1 |
 | G-GYM-04 | Scorecard columns sum to the battery size on 100 random batteries; a planted out-of-domain run lands in its column; the null arm is present on every scored claim | month 6 (M1) |
-| KILL-GYM-01 | Malformed-case fallback. By month 18, ≥ 90 % of flagship atoms are Indeterminate at every reachable rung **and** the gap ladder's cheapest action is always `lab.sheet`. Fallback: the gym becomes a test planner (cards, null arms, verdicts, `lab.sheet`, the prediction registry) and offers no virtual ranking for those atoms | M3 |
+| KILL-GYM-01 | Test-planner fallback. Use §51.1's month-18 frozen census and deterministic gap ladder. | M3 exit |
 | **KILL-GYM-06** (new) | Protocol collapse (B3 §4). In the month-12 flagship battery: no verdict differs between a protocol run with the ideal instrument and a direct intrinsic query at the same named conditions, **and** no FCHEM-PROT refusal fires on real agent traffic, **and** the first three cards took > 3 engineer-weeks. Fallback: protocols collapse into matdb's "observable at named conditions" plus a typed method axis; verdicts, lanes, claim forms and the registry stay | M2 |
 
@@ -6597,7 +6597,8 @@
 | **Total** | | **56** | |
 
-- **FACT (E036).** FrankenSim's research governance (`moonshot-portfolio.json`, `status_quo_cap: 5`, with the
-  extension plan's D12) holds that **unmeasured kill criteria count as killed**. This plan applies it to every
-  `KILL-*` row: a kill whose measurement has not run by its date fires.
+- **DESIGN (E036).** A required decision without eligible measurement at its registered deadline fires the
+  specified unmeasured fallback. Continuous integrity kills are event-triggered. Their audit cadence and any
+  separate missing-monitor cutoff are declared explicitly. A completed audit with zero eligible opportunities
+  is distinguished from missing evidence and from a measured miss.
 - **DESIGN (D-004).** The record keeps `UNMEASURED-KILLED` (governance: the test never ran) separate from
   `MEASURED-MISS` (evidence: the test ran and failed), because they have different consequences for the science.
@@ -6634,5 +6635,5 @@
 | KILL-WEDGE-07 | KILL-B5-07 | frankentorch or frankenjax fails gradient check, determinism or API stability on a 1,000-polymer regression benchmark | Benchmark | Months 12–14 | ML surrogates and MLIPs stay off the critical path; native baselines only |
 | KILL-WEDGE-08 | KILL-B5-08 | An adversarial agent reaches the top 5% of gym score by exploiting simulator artefacts that no typed refusal detects | Red-team campaign | Months 6, 12 | Freeze optimisation and inverse-design release; add the axis to the `ValidityDomain` refusal battery; re-run the red team |
-| KILL-GYM-01 | KILL-GYM | ≥ 90% of flagship requirement atoms are Indeterminate at every reachable rung **and** VOI recommends only `Test` | Verdict census | Month 12 (B3's local M3) | The gym becomes a test planner: protocol cards, null arm, verdicts, `lab.sheet`, prediction registry; no virtual ranking for those atoms |
+| KILL-GYM-01 | KILL-GYM | In the predeclared nonempty flagship candidate × atom census, ≥ 90% of threshold-ruled cells have no binary result at any admitted reachable rung, and every such cell's first applicable gap-ladder action is `lab.sheet` or permanent Indeterminate. Report unset thresholds and missing census evidence separately. | Frozen task, candidate, arm and ladder manifests plus full verdict census | Month 18 (M3 exit) | For affected atom/regime scopes offer cards, null comparisons, verdicts, `lab.sheet` and the prediction registry. With no usable census by the deadline apply this cap as UNMEASURED-KILLED to the unresolved scopes. |
 | KILL-GYM-02 | KILL-VOI | G-GYM-08 fails | G-GYM-08 | Months 9–12 | Fixed purchase ladders, pre-declared per requirement in the task file |
 | KILL-GYM-03 | KILL-CONTRAST | G-CLM-01 fails after one repair cycle | G-CLM-01 | Month 18 | Contrasts are advisory ordinal and cannot discard candidates |
@@ -8258,5 +8259,5 @@
 | KILL-DUR-01 | No partner, owner lab or public dataset with multi-temperature replicated aging of … | §9.8 (also §51.1) |
 | KILL-DUR-02 | No feasible design reaches detector power ≥ TARGET 0.8 against the registered … | §9.8 (also §51.1) |
-| KILL-GYM-01 | ≥ 90% of flagship requirement atoms are Indeterminate at every reachable rung … | §22.5 (also §51.1) |
+| KILL-GYM-01 | Month-18 test-planner fallback for unresolved flagship scopes | §22.5 (normative trigger §51.1) |
 | KILL-GYM-02 | G-GYM-08 fails | §27.4 (also §51.1) |
 | KILL-GYM-03 | G-CLM-01 fails after one repair cycle | §25.8 (also §51.1) |
````

### R1-cod_1-12 · Make DUR3 earn acceleration through bounded holdout error

§9.5 correctly states that no flag does not establish a single mechanism. §9.2 still leaves the conversion from a powered detector and a passing “use-near holdout” to a valid mapping underdefined. G-DUR-02 accepts refusal or flagging of the planted 25 °C extrapolation. The lowest fitted temperature in the fixture is 110 °C, so a generic temperature refusal alone can pass that gate while the detector ignores a mechanism change. G-WEDGE-03 adds ≥90% power and ≤5% false positives without naming a distinct alternate fixture, detection event, sample size, cutoff or joint rule. The C141 hot window has near-null power on the plan’s own numbers. [Plan §9.4–§9.8](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L1176), [Plan lines 6543–6545, 6567 and 6649](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6543).

Require positive evidence that held-out endpoint and marker discrepancies sit inside predeclared material bounds. Register a joint uncertainty rule and named material alternatives with power. The fixed synthetic suite can demonstrate low power, good performance on a distinct identifiable switch, and ordinary out-of-regime refusal as different outcomes. Failure to commission a powered design before the DUR3 exit is a governance outcome. The observed-window DUR2 comparison still provides a useful output. **[U]** An adequately powered within-window design for the actual coating and its marker tolerances remains unproved.

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -1203,9 +1203,13 @@
 | Shift consistency; TTS shape | G′, G″, marker and endpoint under one shift; G′, G″ over reserved frequencies | Inconsistent shifts, or a shape or tan δ peak change, refuse TTS transfer | Not analysed; shift consistency is a **HYPOTHESIS** |
 | Transition screen | Window must not cross the dry or wet Tg | FCHEM-DUR-TRANSITION-IN-WINDOW | Deterministic |
-| Lowest-T holdout | Endpoint at the coolest registered level | Early arrival flags a channel change | The decisive detector |
+| Lowest-T holdout | Endpoint and independent marker at the preregistered coolest use-near level | A changed signature or failed equivalence check denies the acceleration map | Record power at registered material differences |
 | Order and reversibility | Wet/dry, clean/dosed, both orders at equal dose | A sequence effect refuses pooled time conversion (FCHEM-DUR-POOLED-SEQUENCE) | Deterministic given data |
 
-**DESIGN, printed on every DUR2/DUR3 claim:** "Detectors only flag; no flag does not establish one mechanism. Above a
-crossover the curvature test has near-chance power (0.05–0.07) while extrapolation errs 1–3 orders of magnitude."
+**DESIGN.** A non-rejection leaves registered alternatives unresolved unless the required holdout equivalence evidence also passes.
+DUR3 requires a positive equivalence check on a reserved, method-matched use-near holdout. Before acquisition seal
+the endpoint and marker contrasts, material error bounds, simultaneous interval construction/level, censoring,
+dependence blocks, and a powered set of alternative mechanisms. The required discrepancy intervals must fit entirely
+inside the material bounds. A missing marker, empty holdout or an interval crossing a bound leaves DUR2. Print the
+scope and detector-power report. The C141 hot window remains a low-power fixture.
 
 ### 9.6 Temperature, horizon and unit floors
@@ -1244,9 +1248,9 @@
 | INV-DUR-06 | Chamber time, cycle count and field time are never equated by default; "years" is never an observable (INV-GYM-09) | Type |
 | INV-DUR-07 | Every DUR claim names its endpoint contract, population and horizon | Type |
-| G-DUR-02 | C141's two-channel world (110/125/140 °C): single-Arrhenius extrapolation is refused or flagged and reported power is ≤ 0.07; a one-channel control passes | M2 |
+| G-DUR-02 | Separate arms: in C141's hot window the registered curvature test reports power ≤ .07 and DUR3 refuses for lack of identification. A powered, detectable in-window switch raises a mechanism flag at its frozen cutoff. An honest matched one-channel positive control passes when §9.5 equivalence is established. Separately test ordinary below-temperature refusal. | M2 fixture suite; powered switch regression by M3 |
 | G-DUR-03 | A forecast set whose lowest-T holdout was not registered first is refused; a window crossing the dry or wet Tg is refused | M2 |
 | G-DUR-04 | DUR4 refuses 58 units or any unit censored before H; machinery: fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | M2 machinery; no physical row before MVC-2 |
 | KILL-DUR-01 | Trigger: by month 12 no partner, owner lab or public dataset with multi-temperature replicated aging of a relevant coating chemistry (C143 reversal; E036) | Fallback: coating durability is a declared no-claim above DUR1; outputs are a measurement plan and refusals |
-| KILL-DUR-02 | Trigger: no feasible design reaches detector power ≥ **TARGET** 0.8 against the registered alternative inside the window | Fallback: no DUR3 `AccelerationMapping`; DUR2 only |
+| KILL-DUR-02 | At first DUR3 qualification, at latest the month-30 review, no registered design meets ≥ .80 power against the declared material alternatives inside the domain, or the executed holdout fails §9.5 | No DUR3 `AccelerationMapping` for that scope. DUR2 only where admitted. |
 | OPEN-DUR-01 | First coating mechanism (D-008) | **Default:** all three states; moisture first as engineering order; no ranking before markers |
 | OPEN-DUR-02 | Interim owner of condensed-phase kinetics (D-007; X-R1-1) | **Default:** no local rate-law algebra |
@@ -6541,5 +6545,5 @@
 | G-RUNG-10† | Ladder cost honesty (§12.7) | rung crates + worker | From M1 | No per-candidate cost for a worker-evaluated slot is published before a measured, batched worker round trip (cold, warm, cancel, replay) exists (DR-X3-07; BET-02) | Timing receipt | Cost withheld (§12.7) |
 | G-RUNG-12† | SRM-MLIP force matching (§18.4) | SRM-MLIP lane | After lane entry (G-RUNG-11) | SRM-MLIP autograd force-matching test | §18 | Lane stays closed (OPEN-RUNG-16) |
-| G-DUR-02† | Two-channel Arrhenius world (§9.8) | `fchem-durability` | M2 | C141's two-channel world (110/125/140 °C): single-Arrhenius extrapolation is refused or flagged and reported power is ≤ 0.07; a one-channel control passes | Planted world | Gate stays red (§9.8) |
+| G-DUR-02† | Arrhenius power and mechanism liveness (§9.8) | `fchem-durability` | M2 fixture suite; detectable-switch regression by M3 | All §9.8 arms pass. Freeze separate switch and one-channel populations, sample counts, seeds and the evaluation rule before running. Report counts and uncertainty. | Planted worlds and detector receipts | Gate stays red (§9.8) |
 | G-DUR-03† | Registered holdout and Tg window (§9.8) | `fchem-durability` | M2 | A forecast set whose lowest-T holdout was not registered first is refused; a window crossing the dry or wet Tg is refused | Planted sets | Gate stays red (§9.8) |
 | G-DUR-04† | DUR4 unit count and stopping (§9.8) | `fchem-durability` | M2 machinery; no physical row before MVC-2 | DUR4 refuses 58 units or any unit censored before H; fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | Planted designs | No DUR4 (§9.8) |
@@ -6565,5 +6569,5 @@
 | G-WEDGE-01 | M1, month 6 | Claim relabelled "tooling and PCM thermal handoff proven" (DR-X2-03): worker receipt and replay (G-WK-01); an unsupported assay refused (G-WK-03); a same-recipe history collision (G-ID-01); `J0-touch` and the coating refusal journey on one contract; Tg and PCM metrics as **correctness** gates (Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global / ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85; TARGET); CG0 residuals < 1e-10; same-ISA bit replay; E2E receipt fresh at HEAD | KILL-WEDGE-06, KILL-VV-01; month-4 tripwire per G-DATA-18 |
 | G-WEDGE-02 | M2, month 12 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and stiffness, beating NULL-0/1/2; (2) the coating screen reaches ≥ 80% pairwise ordinal accuracy **on pairs NULL-R cannot decide** (DR-X2-08) and refuses every planted "5-year service-life" query with a typed MR47 refusal; (3) the anti-exploitation suite catches 100% of planted gaming candidates; (4) both flagship journeys run on one CLI/MCP surface with fresh receipts | KILL-WEDGE-06 (month-12 arm); BET-08 fallback |
-| G-WEDGE-03 | M3, month 18 | MD per-slot admission (G-RUNG-06 on SR3); multi-fidelity escalation beats single-rung budgets by ≥ 3× compute at matched top-k recall; the mechanism-change detector catches a planted two-mechanism non-Arrhenius shift with ≥ 90% power and ≤ 5% false positives; L4 assimilation passes planted truth plus a real MVC-2 holdout if OPEN-OWN-06 funds one, else the row stays NoClaim at L4 | Lanes frozen per KILL-RUNG-02 |
+| G-WEDGE-03 | M3, month 18 | MD per-slot admission (G-RUNG-06 on SR3); ≥ 3× compute gain at matched top-k recall; the preregistered G-DUR-02 detectable-switch regression meets its ≥ 90% detection and ≤ 5% false-alarm targets on its declared synthetic populations; L4 assimilation passes planted truth plus a real MVC-2 holdout if funded, else the row stays NoClaim at L4 | Lanes frozen per applicable kills |
 | G-WEDGE-04 | M4, month 24 | Blind held-out formulation rankings reproduced for both flagships; zero stale receipts; zero open default-path claim-integrity defects; a reproducible third-party verification bundle; every [M] lane graduated or shelved with state; first ER-V attempts | Re-scope before M5 spend |
 | G-WEDGE-05 | M5, month 30 | DUR2/DUR3 checkpoint forecasts (C144); the exit criterion is not defined in any source (OPEN-WEDGE-09) | Default: no DUR claim above DUR1 |
@@ -6647,5 +6651,5 @@
 | KILL-ID-01† | — (§8.7) | A re-key is not invertible, or creates an anchor from a method-unstated row | G-ID-02 | M0 | Block the re-key; legacy rows only through `glass_transition_temperature`; push UA-03 |
 | KILL-DUR-01† | — (§9.8) | No partner, owner lab or public dataset with multi-temperature replicated aging of a relevant coating chemistry (C143 reversal; E036) | §9.8 | Month 12 | Coating durability is a declared no-claim above DUR1; outputs are a measurement plan and refusals |
-| KILL-DUR-02† | — (§9.8) | No feasible design reaches detector power ≥ TARGET 0.8 against the registered alternative inside the window | §9.8 power analysis | §9.8 | No DUR3 `AccelerationMapping`; DUR2 only |
+| KILL-DUR-02† | — (§9.8) | Missing powered design at the cut or failed positive holdout equivalence in §9.5 | Registered power and holdout receipts | First DUR3 qualification, no later than month 30 | No DUR3 `AccelerationMapping` for the affected scope. DUR2 only where admitted. |
 | KILL-DATA-01† | — (§10.6) | The lineage audit leaves fewer than 14 independent clusters in the declared regime | G-DATA-03 | M1 | The corpus backs no promotion target; ER-E1 labels print the cluster count; acquisition moves to MVC-2 |
 | KILL-DATA-02† | — (§34.5) | A source's resolved two-key disagreement exceeds the OPEN-OWN-11 threshold | G-DATA-14 | Continuous | The source is dropped from evidence |
````

### R1-cod_1-13 · Make the verification kill depend on measured misses

KILL-VV-05 treats zero closed bugs crediting a gate as evidence against the registry. It fires for an empty eligible bug population, poor attribution, a gate catching a defect before a bead closes, or a genuinely ineffective gate. The fallback then drops the registry on which authority evidence, gate floors, demotion and the KILL-VV-01 denominator depend. That creates a verification failure during remediation. Freeze the concrete wedge row keys before implementation, measure the independent defect/catch denominator, and use KILL-VV-04's existing independent mutation audit as a separate gate-design signal. Zero eligible defect incidents is insufficient evidence of field catch rate. The near-term fallback is to freeze added scope and repair the relevant battery while preserving liveness and revocation data. [Plan §48.10](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6147), [Plan §49.3–§49.4](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6372), [Plan lines 6622–6627 and 6677–6682](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L6622).

````diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -6159,5 +6159,5 @@
 | CGR-06 | Gate liveness | `xtask`, `fchem-vv` | For every gate in a green row's battery: the planted test exists, is not `#[ignore]`d and **fails the gate**; the honest control passes. A planted defect that stops failing turns the row `ungated` | PD-57† an ignored planted test; a planted test that passes | M0 |
 | CGR-07 | Non-deletion and contract shrink | `xtask` | D21: rows and gate ids never deleted relative to HEAD; no `CONTRACT.md` cut below 80% unless the text moved (FrankenSim `check-contracts`, `main.rs:8-12`) | PD-58† a deleted gate id | M0 |
-| CGR-08 | Closure evidence | `xtask` | A closed bug bead in a gated crate cites a regression test or a disposition (FrankenSim `check-closures`); the hit rate per gate family is counted for KILL-VV-05 | PD-59† a bug bead closed with a generic reason | M0 |
+| CGR-08 | Closure evidence | `xtask` | For each in-scope defect disposition, record the eligible gate family, pre-fix revision, detection stage and replay receipt or named exception. Publish eligible incident and attributed catch counts. | PD-59† an eligible closure with a generic reason | M0 |
 
 ### 48.11 CGO — oracle policy
@@ -6620,9 +6620,9 @@
 | KILL-PORT-02 | PM-1, R1 §1.5 | A crate created ahead of its row in the §44 schedule (ADR-016), or a product crate absent from a journey receipt for 14 days | `xtask` crate census; receipts | Every merge | Freeze the crate; merge it or delete the plan row (BET-03) |
 | KILL-PORT-03† | KILL-B7-3 | `fchem-io` exceeds 25% of L1 LOC because of non-flagship CIF 2.0 or CTfile V3000 corner cases | LOC census | Each phase review | Freeze non-flagship extensions behind `FCHEM-IO-*-UNSUPPORTED` refusals |
-| KILL-VV-01 | K-B6-1 Ceremony | Fewer than 50% of the rows G-WEDGE-01 needs are green with live batteries | `check-chem-claims` report | Month 6 | Freeze new rows and new crates; work only wedge rows until the ratio holds |
+| KILL-VV-01 | K-B6-1 Ceremony | Fewer than 50% of G-WEDGE-01's frozen mandatory claim rows are green with current live batteries. A missing or empty denominator cannot qualify. | Claim keys sealed with the wedge acceptance manifest; `check-chem-claims` keyed tallies | Month 6 | Freeze new rows and crates; work only on resolving wedge scope |
 | KILL-VV-02 | K-B6-2 Fooled gate | Any gate is shown to pass a defect it is declared to catch | Any escape bead | Continuous | Sev-0. Every row whose battery holds the gate turns `ungated` until a planted defect reproducing the escape fails it |
 | KILL-VV-03 | K-B6-3 Cost | Nightly CG0–CG5 > 64 core-hours (BET-19), or any CI job exceeds a RULE 1.1 envelope | CI accounting | Month 6 | Tier the battery (§48.15); CG0 and CGR never leave every-run |
 | KILL-VV-04† | B6 §3(1); BET-17 | An independent offline mutation audit, run by an agent other than the gate authors with a `cargo-mutants`-class tool [U], leaves > 20% of non-equivalent mutants alive in CG0-gated code | Mutation audit | Month 6, then quarterly | Redesign the planted sets of the affected gate family; its rows turn `ungated` until a re-audit passes |
-| KILL-VV-05† | B6 §3(3); BET-16 | No closed bug bead cites a CG gate as its catching evidence | CGR-08 count | Month 6 | B6: drop the registry layer and keep per-crate gates. The meta synthesis (BET-04) adds the KILL-VV-01 freeze. Both apply |
+| KILL-VV-05† | B6 §3(3); BET-16 | Zero pre-fix CG catches among ≥ 1 eligible adjudicated defect in the frozen month-6 review scope. An eligible defect is one assigned to an already-required gate family and replayable against its pre-fix revision. Missing audit at the deadline fires as UNMEASURED-KILLED. Zero eligible defects with a completed audit is insufficient field evidence and defers this measured arm. | CGR-08 reviewed list of eligible defects and pre-fix detection receipts; report KILL-VV-04 mutation results separately | Month 6, reassess next phase if no eligible defects | Keep registry, admission checks and revocation active. Freeze added claim scope and repair the affected battery before requalification. |
 | KILL-VV-06† | B6 §3(5) | For two consecutive phases, a real defect found by coupons or the gym traces to code that passed every obligated gate | Defect root-cause beads | Each phase exit | Re-derive that class's battery floor (§48.12); its rows turn `ungated` |
 | KILL-WEDGE-01 | KILL-B5-01 | Consuming FrankenSim causes > 20% engineering-hour drag, incremental builds > 90 s, or asupersync/nightly conflicts unresolved for > 10 working days | Hours and build logs | Week 2, then monthly | Amended (DR-X2-01, ADR-012): KILL-SUB-01's lift of fs-qty; L3 stays in the worker; never in-process consumption of Cx-bearing crates |
@@ -6680,5 +6680,5 @@
 - **Liveness rot:** a kill that cannot fire on a correct implementation (the 0.2 ns/day arm) is retired with
   `superseded_by`, and each kill states what a failing implementation looks like.
-- **Two kills, two fallbacks, one event** (KILL-VV-05 vs BET-04): both apply, and the stricter governs.
+- KILL-VV-01 freezes new crates and rows on insufficient wedge coverage. KILL-VV-05 freezes added claim scope on its own trigger and keeps the claims registry available for demotion and audit.
 
 ## 52. Risks and the pre-mortem
@@ -8286,5 +8286,5 @@
 | KILL-VV-03 | Nightly CG0–CG5 > 64 core-hours (BET-19), or any CI job exceeds a … | §51.1 |
 | KILL-VV-04 | An independent offline mutation audit, run by an agent other than the … | §51.1 |
-| KILL-VV-05 | No closed bug bead cites a CG gate as its catching evidence | §51.1 |
+| KILL-VV-05 | No pre-fix CG catches in the eligible adjudicated defect set | §51.1 |
 | KILL-VV-06 | For two consecutive phases, a real defect found by coupons or the … | §51.1 |
 | KILL-WEDGE-01 | Consuming FrankenSim causes > 20% engineering-hour drag, incremental builds > 90 s … | §51.1 |
````

## 4. Checked and sound

- **Method and state identity, §§8.1–8.3, 8.5–8.6, 24.2–24.3.** Distinct DSC and DMA keys, explicit missing-context axes and byte-invertible legacy re-keying protect comparisons. Ordered exposure and checkpoint identity prevent equal-dose histories or recharge states from colliding. In the toy example wet then hot produces (1, ½), and hot then wet produces (1, 0). [Plan lines 1010–1043, 1080–1101 and 2689–2726](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L1010)
- **Reference uncertainty, §8.4.** The balanced random-effects formulas distinguish replicate noise from between-lab noise. With one lab, adding scans can reduce σᵣ²/n while the between-lab term remains. The two target definitions, error against a new measurement and error against a latent quantity, are distinct. [Plan lines 1050–1078](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L1050)
- **Durability scope, §§9.1–9.4.** Keep the MR47 horizon and temperature refusal, separate exposure-order state and the warning about the low-power hot window. The zero-failure arithmetic for n = 58 and 59 checks out under independent-binomial, single-look conditions. [Plan lines 1141–1191 and 1211–1217](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L1141)
- **Slot boundaries, §§12.2–12.4, 16.1–16.5 and 20.2–20.3.** Named consuming laws, state-qualified queries, joint uncertainty for the anchor and both runs, monotonicity restrictions and registered alternate providers are sound constraints. The model bracket is limited to its assumptions. Capsule recharge and unmodelled tack have explicit refusal boundaries. [Plan lines 1492–1591, 1894–1953 and 2293–2315](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L1492)
- **Gym execution and endpoints, §§22.2–22.4, 23.4, 26.3, 28.3–28.4.** Separate observation types sharing an extraction shape, execution status distinct from decision status, a measured probe-tack endpoint, controlled design inputs, finalist perturbations and cumulative retry charging are useful design choices. G-DUR-01 states an equal-G′ negative control with different surface conditions. [Plan lines 2443–2512, 2639–2650, 2940–2950, 3152–3192 and 6517](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L2443)
- **Verification doctrine, §§48.2, 48.6, 48.11, 48.13, 50.0.** Keep honest and planted controls, explicit law domains, convention-matched fixtures, independent verification paths, the tolerance ratchet and measurement-backed gate status. [Plan lines 5995–6025, 6077–6094, 6163–6179, 6206–6228 and 6450–6453](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#L5995)

**[U]** Production behavior, funded cohort availability, independence of future lots, eventual witness enrollment, runtime timings and physical flagship validation remain unverified. The checks here are design review, pinned source inspection and arithmetic reproduction.
