# P-FCHEM-ADMIT-1

Admission policy of `fchem-admit`, the only FrankenChemistry `AdmissionVerifier` (plan §7.1, §7.2; ADR-004 as
amended; D-005; DR-X4-9). This text is hashed into the policy fingerprint every decision names (A10). A revision gets
a new id (P-FCHEM-ADMIT-2): tightening re-checks and may demote; loosening never re-admits silently.

## Decision kinds

- K-VER admits `Verified{lo,hi}` for a definitional quantity. The verifier recomputes the enclosure from the identity
  hash and the pinned atomic-weight or exact-simplex input and never trusts a caller's interval. Families: molar mass
  over atomic-weight intervals; exact equivalent and stoichiometric ratios (exact simplex, G-VV-CG0-04); element and
  charge balance (G-VV-CG0-01); unit conversions with exact or interval receipts (IW-05). Never from a model output,
  never from a measurement. Each proposition is conditional: the receipt records the table version, the predicate and
  the input claims. Live at M0 with in-memory recomputation receipts (OPEN-CLM-03 default).
- K-OBS admits `Validated{regime, dataset}` on one measured observation for the uses its receipt names, under A3-A8
  and A10 against a `ReceiptStore` (plus A1, A2 and A13 where they apply). Deny-all until `fchem-ledger` provides a
  `ReceiptStore` and an approved independent acquisition commitment exists (A3; OPEN-CLM-01).
- K-PROMO admits ER-V for a computed capability's or frozen pipeline's predictions of one endpoint in regime R under
  A1-A13. Deny-all until K-OBS is live and G-CLM-05 passes.

## Clauses

| Clause | Requirement | Applies to | Refusal |
|---|---|---|---|
| A1 Seal first | A forecast registration and prediction seal for the scored QoI predate acquisition (prospective mode) or the predictor's first access to a custodian-held blinded archive | K-PROMO; K-OBS when scoring a prediction | FCHEM-CLM-SEAL-AFTER-ACQUISITION |
| A2 Post-seal specimen IDs | Specimen nonces derive from the canonical prediction-body hash after sealing and appear in the raw artefact's metadata under the independent witness; or the custodian precommits specimen IDs and raw digests before the seal | K-PROMO; K-OBS when scoring a prediction | FCHEM-CLM-NONCE-PRESEAL |
| A3 Independent acquisition commitment | An authenticated record not authored by the predictor binds the cohort, raw manifest and the mode's order; ledger order alone is insufficient | K-OBS, K-PROMO | FCHEM-CLM-NO-ACQUISITION-COMMITMENT |
| A4 fs-vvreg grade | `admit_dataset` passes all fifteen fields; the physical cap is reached only from OriginalRaw data | K-OBS, K-PROMO | FCHEM-CLM-VVREG-CAP |
| A5 In-regime | Typed containment of the query point; every declared axis supplied; categorical joins exact | K-OBS, K-PROMO | FCHEM-CLM-OUT-OF-REGIME |
| A6 Stated uncertainty | A target-scoped measurement-model budget complete for the claim's inferential scope | K-OBS, K-PROMO | FCHEM-CLM-UNSTATED-UNCERTAINTY |
| A7 Raw retained | The OriginalRaw payload digest is retained under its licence tier | K-OBS, K-PROMO | FCHEM-CLM-NO-RAW |
| A8 Non-synthetic references | A closed provenance chain to an authenticated root on which every step is an acquisition, instrument correction or observable extraction; a chain rooted in a run receipt, a virtual specimen or a Shadow Lab world, or carrying a constitutive-fit, latent-state-inference or forward-prediction step, refuses | K-OBS; the physical reference inputs of K-PROMO | FCHEM-CLM-SYNTHETIC-PROVENANCE |
| A9 Clusters | The promotion statistic is met over independent clusters or a registered dependence hierarchy | K-PROMO | FCHEM-CLM-INSUFFICIENT-CLUSTERS |
| A10 Policy | The decision names exactly the receipt's policy fingerprint | all | FCHEM-CLM-POLICY-MISMATCH |
| A11 Maturity | The producing capability is L4, with quantified model-form discrepancy | K-PROMO | FCHEM-CLM-MATURITY |
| A12 Predictive guarantee | The receipt binds a predictive guarantee and each consuming query's selection policy is among its permitted ones | K-PROMO | FCHEM-CLM-SELECTION-NOT-COVERED |
| A13 Evaluation independence and exposure | Holdout references are independent of the evaluated pipeline, and a public or exposure-unknown set never scores as blind evidence | K-PROMO; K-OBS holdout use | FCHEM-CLM-OBSERVATION-USE; FCHEM-CLM-EXPOSED-BENCHMARK |

## Anchors and claim binding

An anchor is `Measured`, has at least one observation and stated uncertainty, and its chain passes A8; a chain
carrying a latent-state-inference step refuses whatever its origin (INV-CLM-13: FCHEM-CLM-RUN-DERIVED-ANCHOR for a
computed or calibrated anchor, FCHEM-CLM-MISSING-ANCHOR otherwise). No pooling across method keys without a
registered transfer model (FCHEM-ID-POOLED-METHOD). Every admission binds the decision kind, the declared colour
payload, this fingerprint and a canonical claim digest (subject and state checkpoint, property key and method,
origin, value, uncertainty and provenance; never authority, grants, rung or dur). Every use re-resolves the receipt,
recomputes the digest and checks scope; a changed field, a revoked receipt or an out-of-regime query refuses
FCHEM-CLM-NO-ADMISSION naming the cause. Authority read from JSON, a pack or a worker reply is re-admitted.
