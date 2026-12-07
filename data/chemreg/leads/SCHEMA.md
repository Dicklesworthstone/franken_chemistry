# §34.8 Acquisition-Lead Eligibility Report Schema (`BD-561.01`, `G-DATA-95`)

> **"A lead is a task, not corpus."** — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` §34.8.

An eligibility report evaluates one candidate open-literature acquisition lead against every mandatory §34.8 field before that lead may be counted toward any gate, MVC tier, or cluster count.

**Authority boundary:** An eligibility `PASS` licenses **counting for that named use only**. It confers **no epistemic colour** (`Verified` / `Validated`), **no permission grant** (`fchem-claim`), and **no redistribution authorization** (`BD-550` `RightsRecord`). Without a qualified raw-retained source, claims stop at `Estimated` and literature stops at `ER-E1` (§34 decision table).

## File Layout & Sealing Rule (Fail-Closed Default)

Each report is an immutable, dated TOML file under `data/chemreg/leads/<lead-slug>.v<N>.toml` with schema `fchem.lead-eligibility.v1`:

1. Line 1 MUST be `seal_digest = "b3:<64 lowercase hex>"`.
2. `seal_digest` equals the unkeyed BLAKE3 digest (`b3::hash`) of the exact UTF-8 bytes strictly following the first `\n` (starting at `schema = "fchem.lead-eligibility.v1"`).
3. **Immutability (R7):** Never edit a sealed report in place. Any post-seal update (including a corresponding author's response to a data-availability request) creates a new dated file `.v<N+1>.toml` citing `supersedes = "b3:<prior_seal_digest>"` while keeping prior versions intact.
4. Each sealed report's `seal_digest` and date are recorded in its `[[source]]` entry in `data/chemreg/source-register.toml`, and `data/chemreg/leads/` is covered by `data/chemreg/SEAL` and `registries/non_deletion.toml`.

## Twelve Mandatory §34.8 Fields (All Non-Empty)

Every report MUST supply a non-blank value for all 12 fields:

| # | TOML field | Plan ref | Meaning |
|---|---|---|---|
| 1 | `material_family` | §34.8 | Chemistry, foam/film class, and contrast with flagship duty |
| 2 | `recipe_completeness` | §31 | Every ingredient, basis, and stage (or explicit missing items) |
| 3 | `process_and_history` | §34.8 | Mixing, curing, pressure, foaming/casting, conditioning history |
| 4 | `specimen_and_units` | §34.8 | Specimens, replicates, experimental units, physical dimensions |
| 5 | `measurement_operator` | §34.7 | Actual measurement operator, instrument protocol, and reduction equation |
| 6 | `uncertainty_components` | §8.4 | Reported random/systematic/calibration uncertainty components (or absence) |
| 7 | `raw_data_availability` | §34.8 | Verbatim availability statement and current custody state |
| 8 | `rights_record_id` + `rights_source_id` + `rights_purposes` | §33.7 | Exact `BD-550` two-curator `RightsRecord` BLAKE3 ID, subject ID, and granted purposes |
| 9 | `root_source_work_id` + `dependence_group_id` + `reported_formulations` + `independent_cluster_count` + `shared_lineage` | §30.9 | De-duplication root (`SourceWorkId`, e.g., doctoral thesis when article derives from it) and dependence cluster |
| 10 | `intended_uses` (`[[verdict]].use_id` + `description`) | §34.8 | Named candidate uses under evaluation |
| 11 | `verdicts` (`[[verdict]].verdict` + `rationale`) | §34.8 | Explicit `PASS` or `FAIL` per intended use |
| 12 | `missing_assays_or_metadata` (`[[verdict]].missing_gaps` + top-level summary) | §34.8 | Specific gaps that caused any `FAIL` verdict; every gap ID enters `open_own_06_gaps.toml` citing `seal_digest` |

## Additional Domain Rules

- **Two-curator attribution (§47.3, `OPEN-OWN-100`):** `signed_by = ["<curator-1>", "<curator-2>"]` holds two distinct non-blank recorded attributions (BLAKE3 integrity only, not authenticated signing keys).
- **Observable target classes (§34.7):** Each `[[observable]]` row MUST declare `target_class` as either `IndependentEndpoint` (directly measured quantity) or `IndirectUnderModel` (model-inferred quantity, e.g., Palle 2023's `nu_e` inferred from DMA rubbery plateau, which MUST NOT be used as an independent validation target).
- **Shared lineage & dependence (§30.9):** Formulations reported in one article share a source work, lab, and specimen campaign and count as **one dependence group** (`independent_cluster_count = 1`), never multiple independent sources. When an article derives from a doctoral thesis (Serrano 2021), the thesis is the root `SourceWorkId`.
- **Failed reports are kept (`BD-561.06`):** Every gap of every `FAIL` verdict is written to `data/chemreg/leads/open_own_06_gaps.toml` with the report's exact `seal_digest`.
- **Record check (`cargo xtask check-leads`, `G-DATA-95`):** Fails on any empty mandatory field, invalid `seal_digest`, missing/mismatched `BD-550` `RightsRecord`, missing register citation, forbidden `IndependentEndpoint` on Palle `nu_e`, missing thesis root on Serrano 2021, forbidden cooling-duty `PASS` on Vevere 2025, any lead counted (`counted > 0`) in `census.toml` without a sealed `PASS` verdict for that named use, any cluster count exceeding 1 per distinct `root_source_work_id`, unrouted `FAIL` gaps, or malformed author request log (`requests.toml`).
