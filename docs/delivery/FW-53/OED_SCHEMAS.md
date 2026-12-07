# Optimal Experiment Design & Mechanism Discrimination Schemas (`FW-53.01`)

- **Owner bead:** `FW-53.01` (`fc-fw-53-mechanism-discrim-oed-2mxy7.1`, parent `FW-53`, `track:barbell-4w`)
- **Plan authority:** `§10` (strictly proper scoring), `§25.5` (registered experiment costs), `§28A` (`GOAL-45`), `§29.6` (refusal catalogue), `BD-162`, `BD-163`.
- **Parent CLI envelope:** [`fchem_envelope_v1.schema.json`](../FW-51/fchem_envelope_v1.schema.json) (`fchem.cli-envelope.v1`).

---

## 1. The Five Canonical Schemas (`schemas/*.schema.json`)

| Schema File | Schema Tag | Purpose |
|---|---|---|
| [`hypothesis_set.v1.schema.json`](schemas/hypothesis_set.v1.schema.json) | `fchem.oed.hypothesis-set.v1` | `2..=16` competing `CompetingMechanism` entries with exact prior-weight simplex (`sum == 1`, rational or `|sum - 1| <= 1e-12`), bounded parameter priors (`Uniform`, `LogUniform`, `TruncatedNormal`), and deterministic forward-model adapter IDs |
| [`instrument_noise_model.v1.schema.json`](schemas/instrument_noise_model.v1.schema.json) | `fchem.oed.noise-model.v1` | Heteroscedastic `Gaussian`, `LogNormal`, or below-LOQ `CensoredGaussian` / `CensoredLogNormal` error models with strictly positive `sigma > 0`, explicit SI units, and distinct replicate `block_id`s (blocking pseudoreplication) |
| [`experiment_design_space.v1.schema.json`](schemas/experiment_design_space.v1.schema.json) | `fchem.oed.design-space.v1` | Bounded continuous/discrete protocol factors `(T, P, RH, composition, hold_s, freq_hz, assay_id, irradiance)`, per-run cost & wall-time budget (`<= 3600 s`), and hard maximum batch size (`1..=16`) |
| [`pre_analysis_seal.v1.schema.json`](schemas/pre_analysis_seal.v1.schema.json) | `fchem.oed.pre-analysis-seal.v1` | Content-addressed BLAKE3 hash over canonical sorted-key UTF-8 JSON of `(hypothesis_set, noise_model, design_space, stopping_rule, predicted_marginals, null_baselines, seed, sealed_at)` minted strictly **before** outcome ingestion |
| [`discrimination_receipt.v1.schema.json`](schemas/discrimination_receipt.v1.schema.json) | `fchem.oed.discrimination-receipt.v1` | Posterior weights (`Estimated` only!), pairwise `log10(BF_ij)`, strictly proper scores (`log_score`, `brier_score`), EIG in **both** `nats` and `bits` (`bits == nats / ln 2`), `NULL-0`/`NULL-1` baseline margin, power/FP estimate, verdict (`Separated \| Indeterminate \| Refused`), and recommended next experiment(s) |

---

## 2. Canonical `PreAnalysisSeal` Digest Rule

To guarantee bitwise key-order invariance across Python and Rust:

1. Construct the payload object containing exactly `{design_space, hypothesis_set, noise_model, null_baselines, predicted_marginals, sealed_at, seed, stopping_rule}`.
2. Serialize with UTF-8 encoding, lexicographically sorted object keys at every nesting depth, no trailing whitespace, and compact separators (`,` and `:`).
3. Prefix with domain separator `org.franken-chemistry.oed.pre-analysis-seal.v1\n` and compute BLAKE3 (`b3:<64 lowercase hex>`).
4. Any ingested outcome batch MUST carry `observed_at > sealed_at` (strictly post-seal UTC timestamp) **and** a matching `seal_id`; otherwise fail closed with **`FCHEM-GYM-PRESEAL-INGEST`**.

---

## 3. Refusal-Code Mapping (§29.6)

| Condition | Refusal Code | Notes |
|---|---|---|
| Outcome ingested without a prior `PreAnalysisSeal` or missing `stopping_rule` | `FCHEM-GYM-NO-PREANALYSIS` | Verified in `sec29_6_refusal_catalogue.md` |
| Outcome timestamp/nonce predates `PreAnalysisSeal.sealed_at` | `FCHEM-GYM-PRESEAL-INGEST` | Verified in `sec29_6_refusal_catalogue.md` |
| Missing `NULL-0` (uniform random) or `NULL-1` (fixed/OFAT) baseline on identical seed & cost | `FCHEM-GYM-NULL-MISSING` | Verified in `sec29_6_refusal_catalogue.md` |
| Baseline receives extra inputs/leakage unavailable to policy | `FCHEM-GYM-BASELINE-INPUT-LEAK` | Verified in `sec29_6_refusal_catalogue.md` |
| Duplicate technical replicate counted as independent experimental block (or `sigma <= 0`) | `FCHEM-GYM-PSEUDOREPLICATION` | Verified in `sec29_6_refusal_catalogue.md` |
| `max_d EIG(d) < eig_min_bits` (design space cannot separate hypotheses above noise floor) | `FCHEM-GYM-UNOBSERVABLE` | Verified in `sec29_6_refusal_catalogue.md` |
| Durability/aging detector lacks statistical power for declared horizon/effect size | `FCHEM-DUR-UNPOWERED-DETECTOR` | Verified in `sec29_6_refusal_catalogue.md` |
| UV/aging experiment omits dark-control assay | `FCHEM-DUR-NO-DARK-CONTROL` | Verified in `sec29_6_refusal_catalogue.md` |

---

## 4. Epistemic Invariant

Every `DiscriminationReceipt` MUST carry `claim_class: "Estimated"` (or `"Refused"`), `admitted: false`, `grants: []`, and `writes_to_chemdb: false`. Posterior model probabilities measure relative support *among the declared candidate set* under the declared noise model — never absolute mechanism truth (`§6.0`) and never `Validated` authority.
