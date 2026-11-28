RESULT_STATUS: MATERIAL_INCREMENT

# P04-SB-calibration (Statistical / Bayesian operator). Run 20261127T185330Z

Property family chosen for (1): **Tg of linear amorphous polymers** (not polyurethanes). Reason: segmented PUs are
multiphase, so a repeat-unit identity does not fix "the" Tg (see P04-6, sampling frame). The PU case is handled as a
scope limit, not as the anchor estimand.

## WHAT I CHECKED

Local (read-only, frankensim @ `6383b27a`; `git rev-parse HEAD` matched MOR_CASE):
- `MOR_CASE.md` (E007, E008, E013, E017, E018, E022, E042). I re-ran E008 (`capability-maturity.json`: 27 entries,
  L2=17, L1=10) and E013 (874 pack dirs, 6,397 uncertainty rows, 6,218 `unstated`). Both reproduced exactly.
- `docs/MATURITY_LEVELS.md` (whole file); `crates/fs-eproc/CONTRACT.md` (whole file); targeted sections of
  `crates/fs-evidence/CONTRACT.md` (color, vv schemas: lines 440-512, 924-1180), `crates/fs-vvreg/CONTRACT.md`
  (150-260, 347-435, 860-885), `crates/fs-matdb/CONTRACT.md` (98-140, 676-690, 980-990, 1228-1262),
  `crates/fs-assimilate/CONTRACT.md` (1-140, 659-770), `crates/fs-uq/CONTRACT.md` (1-40, 293-335),
  `crates/fs-matdb-store/CONTRACT.md:36-48`, `crates/fs-material/contracts/part-02.md:6255-6280`,
  `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1447-1465`, `xtask/src/matdb_pack.rs` (37-40, 126-132, 1221-1227,
  1321, 4000-4012).
- matdb Tg rows: `grep -ri 'glass.transition' data/matdb` found 14 files. Every Tg scalar has uncertainty `unstated`.
- Absence checks. No CRPS, Winkler/interval-score, Brier, pinball or "scoring rule" string appears in
  `crates/*/src/*.rs`, `crates/*/src/*/*.rs`, `crates/*/CONTRACT.md` or `crates/*/contracts/*.md` (count 0). No
  "Kennedy", "O'Hagan", "random effect", "between-lab", "interlab" or "reproducibility" string appears in the
  fs-evidence, fs-vvreg, fs-matdb or fs-assimilate contracts.
- Derivations: I wrote two Python scripts (scipy 1.18.1) in my scratchpad. Their numbers are reproduced inline below.
  Formulas and inputs are stated, so they can be re-derived.

External. "Fetched" means the page or PDF text itself was read. "Snippet" means search-result text only, marked [U]:
- FETCHED: Tomblin, Opliger & Ng, *The Development of the Dynamic Mechanical Analyzer Calibration and Testing
  Procedures*, DOT/FAA/TC-15/28, Sept 2016, https://rosap.ntl.bts.gov/view/dot/57633/dot_57633_DS1.pdf (PDF text
  extracted with pdftotext).
- FETCHED: PolyMetriX dataset docs https://lamalab-org.github.io/PolyMetriX/datasets, and Zenodo record
  https://zenodo.org/records/15783761 (Kunchapu & Jablonka, "Curated Glass Transition Temperature for Polymers", v6,
  2025-07-01).
- FETCHED: PoLyInfo home page https://polymer.nims.go.jp/ (Japanese notices).
- FETCHED: Open Polymer Challenge post-competition report, arXiv 2512.08896 (abs and html v1).
- FETCHED: Celina, Gillen & Assink (2005), Polym. Degrad. Stab. 90:395-404, abstract via
  https://www.sandia.gov/research/publications/details/accelerated-aging-and-lifetime-prediction-review-of-non-arrhenius-behaviour-2005-12-01/
- FETCHED: BSI listing for BS EN IEC 60216-1:2026 (= IEC 60216-1:2025)
  https://knowledge.bsigroup.com/products/electrical-insulating-materials-thermal-endurance-properties-ageing-procedures-and-evaluation-of-test-results-2;
  IEC 60216-3 ed3 preview PDF (table of contents) https://assets.vde-verlag.de/iec-normen/preview-pdf/info_iec60216-3%7Bed3.0.RLV%7Den.pdf
- FETCHED: G. Sime, "Glass transition temperature of polymeric materials", Quality Magazine, 2015-08-10,
  https://www.qualitymag.com/articles/92793-glass-transition-temperature-of-polymeric-materials
- FETCHED: Allen, Burnello & Ziegel, arXiv 2508.18034 (abstract).
- NOT RETRIEVED [U]:
  - ASTM E1356 precision table: the iteh preview PDFs returned 404.
  - Mettler-Toledo UC181 (PS DSC vs DMA): the site returned 403/406. Its search snippet said that Tg at 20 K/min is
    about 10 K above Tg at 2 K/min, and that DMA at 1 Hz reads about 15 K above DSC.
  - Rieger 1996 PS round robin: the Springer page needed login. Its snippet said "107 °C ± 2 K", from DTA.
  - Gneiting & Raftery 2007 primary text: DTIC returned 403.
  - Khazana / Polymer Genome Tg licence; Polymer Handbook and Bicerano licences.

## CANDIDATE CLAIMS

### P04-1. Literature-compiled values cannot reach `Validated` under FrankenSim's own rules, however many there are
- **Claim type:** deductive (from observed contract rules).
- **Statement:** Under FrankenSim's existing V&V boundary, a Tg (or any property) benchmark assembled from literature
  compilations caps at `Estimated` regardless of count. Examples are PoLyInfo-style, Polymer-Handbook-style,
  Bicerano-style and PolyMetriX-style tables. The plan's ladder therefore needs two separately named rungs above
  "computed". This cannot be one count threshold.
  - (a) **"Estimated, benchmark-scored"**: scored once on a preregistered, literature-derived blind set. It is never
    called validated.
  - (b) **"Validated(regime, dataset)"**: requires an fs-vvreg-admitted controlled-experiment corpus with raw
    retention.
- **Scope:** every computed-property claim FrankenChemistry would publish through fs-evidence / fs-vvreg, over the
  24-36 month horizon, under the current contracts.
- **Evidence:**
  - `crates/fs-vvreg/CONTRACT.md:191-197`: "the dataset's separately exposed physical claim cap is `Validated` only
    for C/D data carrying the controlled-experimental-validation coordinate, with original raw retention, stated
    uncertainty, complete instrument, calibration, placement, geometry, environment, acquisition-date, license,
    replayable lineage, and pinned-envelope authority. Every explicit gap demotes the cap to `Estimated`."
  - `fs-vvreg/CONTRACT.md:371-373` (no authority by citation).
  - `crates/fs-matdb/CONTRACT.md:122-124` (citation-only can never be Validated; E017).
  - `crates/fs-evidence/CONTRACT.md:1026-1029` ("A synthetic oracle, high-fidelity code, reduced model, or second
    implementation ... cannot mint physical validation or a `Validated` color without an admitted physical
    experiment").
  - `docs/MATURITY_LEVELS.md:64-74` (L4 needs an fs-vvreg-registered external corpus with quantified model-form
    discrepancy) and `:125-128` (corpus refs are not yet resolvable, "the honest reason no capability here is L4").
- **Inference:** A compiled Tg row carries a number and a citation. It typically lacks the raw thermogram,
  instrument-calibration receipts, acquisition date and complete specimen history. Each missing field is a
  reason-bearing gap, and each gap demotes the cap.
- **Assumptions:**
  - Compiled rows typically lack those fields. HYPOTHESIS: this is consistent with the matdb Tg rows below, where
    `source_thermal_scan_conditions_known = 0`, but I did not audit it per row for external sets.
  - The contracts are applied as written.
- **Alternative/defeater check:** A curated subset of primary papers that deposit raw DSC/DMA data together with
  calibration statements could meet more of the mandatory fields. That route exists, but its size is unknown
  ([U]). The Decision Contract excludes wet-lab procurement, so L4 depends on partner or open raw-data sources the
  plan must name. A second defeater is that FrankenSim could relax the cap. That would be an upstream owner change,
  not a FrankenChemistry decision.
- **Reversal condition:** fs-vvreg admits a literature-table dataset with raw-retention marked unavailable and still
  exposes a `Validated` cap, or the cap rule is changed upstream.
- **Materiality:** High. This decides whether "validated Tg prediction" can appear in any first-year milestone
  (loss item 2).
- **Uncertainty basis:** The contract text is direct. The per-dataset field coverage of external compilations is
  inferred.

### P04-2. The Tg estimand must be method-, rate- and history-qualified; DSC and DMA "Tg" are different QoIs
- **Claim type:** design_option, backed by observation.
- **Statement:** Define the anchor QoI as follows.
  - **QoI:** `Tg_DSC_mid(q_h, q_c, history)`. This is the DSC midpoint glass transition (ASTM E1356 / ISO 11357-2
    style) at declared heating rate `q_h` (default 10 K/min), after a declared cooling at `q_c` that erases thermal
    history.
  - **Material state:** repeat-unit identity, Mn/Mw, tacticity where applicable, dry, no plasticizer or residual
    solvent declared, and thermal history.
  - **Separate QoIs, never substitutes:** DMA `Tg_E'onset(f, q_h)`, `Tg_E''peak(f, q_h)` and `Tg_tanδpeak(f, q_h)`.
    No cross-method pooling is allowed unless a registered transfer model with its own uncertainty is used.
  - Heating rate and frequency are either part of the QoI identity or mandatory validity axes. They are never free
    caveats.
- **Scope:** linear amorphous homopolymers in the bulk state. Not semicrystalline, crosslinked or phase-separated
  systems.
- **Evidence:**
  - FAA DOT/FAA/TC-15/28 (fetched): "The TgE″ and Tgtanδ are much higher than the other Tg values". Also "There was a
    14°F difference between a thin (0.04″) and thick (0.12″) specimen" (= 7.8 K, specimen geometry alone). Also,
    labs in the D7028 study "used different calibration materials ... heating rates (2°C/min, 3°C/min, 5°C/min, and
    10°C/min), and procedures".
  - Quality Magazine (fetched): "The Tg by DSC, TMA or DMA rarely will be the same and can vary by as much as 20°C or
    more!"
  - matdb today puts a DMA value and a method-unstated value under one key, `glass_transition_temperature`:
    - DMA: `data/matdb/seed-v1/henkel-loctite-ea9466-seven-day-film-2025/manifest.tsv:10` and
      `properties.tsv:2,33` (ASTM E1640, 335.15 K).
    - Method unstated: `glass-borosilicate-duran-ntrs-19860021558/manifest.tsv:13`, `properties.tsv:18-19`.
    - EA9466 marks `source_thermal_scan_conditions_known 0` (`properties.tsv:41`).
    - The rosin DSC value states "heating rate not stated"
      (`rosin-glass-transition-woodhouse-euphonics-9-6/properties.tsv:2`).
  - `crates/fs-evidence/CONTRACT.md:948-951`: "evidence for one QoI cannot silently support another QoI".
  - `crates/fs-matdb/CONTRACT.md:112-115`: the property key is (name, dims), so method is not part of the key.
- **Derivation (rate sensitivity; inputs unverified):**
  - From the fragility definition m = d log10 τ / d(Tg/T) at Tg, one decade of rate shifts Tg by about Tg/m.
  - For Tg = 300-450 K and m = 50-200, that gives **1.5-9 K per decade** (script output: Tg 373 K gives 7.5 / 4.7 /
    3.1 / 1.9 K at m = 50 / 80 / 120 / 200).
  - The m range is [U]. The Mettler snippet (about 10 K per decade for PS, including instrument lag) is [U].
- **Inference:** Rate and method effects are the same order as plausible model tolerances (5-15 K; P04-4). Leaving
  them unqualified puts a systematic error of up to ~20 K into "reference noise".
- **Assumptions:** The fragility-based shift approximates the kinetic part only. Thermal lag adds an
  instrument-dependent part.
- **Alternative/defeater check:**
  - A registered DSC↔DMA transfer model, frequency/rate-shifted through fragility or WLF, could let DMA data serve as
    a DSC reference. That is allowed only as a separate model with its own validation. It is not a free pooling step.
  - The `fs-material` thermovisco precedent already refuses shift extrapolation beyond the calibrated interval
    (`crates/fs-material/contracts/part-02.md:6262`).
- **Reversal condition:** An interlaboratory study shows that DSC midpoint and DMA E′-onset at 1 Hz agree within
  repeatability across a polymer class. That would permit pooling within that class.
- **Materiality:** High for data-model design. The `PropertyKey` and validity axes are first-quarter,
  costly-to-reverse choices.
- **Uncertainty basis:** Direct for the method differences (fetched). The rate magnitude is a derived range with
  unverified inputs.

### P04-3. Reference reproducibility: between-lab variance dominates, and FrankenSim cannot represent it as a type
- **Claim type:** observation, plus design_option.
- **Statement:**
  - **Measured (DMA, composites):** In the ASTM D7028-07 interlaboratory study (7 labs, 4 polymer-matrix
    composites, dry and wet), DMA Tg (E′) had repeatability SD 2.36°F = **1.31 K** and reproducibility SD 15.09°F =
    **8.38 K** (wet: 1.32 K and 8.18 K). The implied between-lab SD is sqrt(8.38² − 1.31²) = **8.28 K**. After
    thermocouple and calibration guidelines, the follow-on study gave reproducibility SD 7.86°F = **4.37 K** (wet
    4.06 K).
  - **DSC on linear amorphous thermoplastics:** reproducibility was not retrieved ([U]). ASTM E1356 has a precision
    section (snippet only). The Rieger 1996 PS round robin snippet says ±2 K, but that was DTA ([U]).
  - **Schema gap:** matdb's `UncertaintyModel` is `Unstated | HalfWidth | RelativeHalfWidth` with a confidence
    level. fs-vvreg uncertainty is "bounded, covariance-diagonal, or explicit `Unstated`". Neither has typed
    repeatability (r) vs reproducibility (R) components or a lab random effect.
- **Design option:** Every reference observation carries `{method_id, lab_id or independence_group, σ_r source,
  σ_R source}`. Validation compares predictions to references using σ_R for that method (not σ_r), or to multi-lab
  means using σ_r²/n + σ_L²/L.
- **Scope:** reference-value uncertainty for Tg QoIs. The DMA numbers are from thermoset composites and transfer to
  linear amorphous thermoplastics only as an order-of-magnitude bracket.
- **Evidence:**
  - FAA DOT/FAA/TC-15/28, abstract and §1.2. Quotes: "Seven laboratories participated in the interlaboratory study";
    "the repeatability and reproducibility standard deviations for the dry specimens were 2.36°F and 15.09°F";
    "A reproducibility standard deviation of 7.86°F and 7.30°F was determined ... a 50% improvement".
  - `crates/fs-matdb/CONTRACT.md:130-133`; `crates/fs-vvreg/CONTRACT.md:174-175`.
  - `crates/fs-assimilate/CONTRACT.md:58-62`: "Known shared calibration or correlated censoring requires a different
    model and must not be erased by this declaration".
  - Absence grep above (no between-lab model in the four contracts).
- **Inference:** Within-lab scatter understates reference error by a factor of about 6 in the only interlab dataset
  verified here. A "HalfWidth" copied from a single paper's replicate SD would make a model look badly miscalibrated
  when it is not. Equally, assuming zero reference error makes a model look worse than it is.
- **Assumptions:** The °F→K conversion applies to differences (×5/9).
- **Alternative/defeater check:** For DSC on amorphous thermoplastics, σ_R may be much smaller (about 1-2 K) than for
  DMA on thick composites. The Rieger snippet points that way, but it is [U]. That would loosen P04-4 but would not
  remove the need for the r/R fields.
- **Reversal condition:** A retrieved E1356 / ISO 11357-2 precision table, or a published amorphous-polymer DSC round
  robin, gives σ_R ≤ 1.5 K. The schema change would then still be needed, but P04-4's "impossible" rows would not
  bind for DSC.
- **Materiality:** Medium-high. It sets the noise floor that every promotion test is computed against.
- **Uncertainty basis:** Direct for DMA (fetched PDF text). DSC is unknown.

### P04-4. Reference noise puts a hard ceiling on which tolerances can be demonstrated at all
- **Claim type:** deductive.
- **Statement:** A claim of the form "P(|ŷ − θ| ≤ τ) ≥ p0 in regime R" is tested against references y = θ + ε_ref.
  The observed error variance is σ_model² + σ_ref². Assuming Gaussian, zero-bias errors, the claim is demonstrable
  only if σ_ref < τ / z_{(1+p0)/2}. Script output:

  | τ | p0 | max σ_total | σ_ref = 1.31 K | σ_ref = 2.0 K | σ_ref = 4.37 K | σ_ref = 8.38 K |
  |---|---|---|---|---|---|---|
  | 5 K | 0.9 | 3.04 K | σ_model ≤ 2.74 | ≤ 2.29 | **impossible** | **impossible** |
  | 10 K | 0.9 | 6.08 K | ≤ 5.94 | ≤ 5.74 | ≤ 4.23 | **impossible** |
  | 15 K | 0.9 | 9.12 K | ≤ 9.02 | ≤ 8.90 | ≤ 8.00 | ≤ 3.60 |

  A *perfect* model scored against single-lab references with σ_R = 8.38 K passes |e| ≤ 10 K only 76.7% of the time.

- **Scope:** any tolerance-style promotion criterion for Tg. It is generic to other QoIs.
- **Evidence:** the σ_ref values come from P04-3 (FAA). The arithmetic is from scipy `norm.ppf`.
- **Inference:** The plan must state for every tolerance whether it is "against θ, with σ_ref known and
  deconvolved" or "against a single new measurement" (a predictive tolerance that includes σ_R). Mixed-method or
  unknown-rate compilations, with σ_ref possibly up to ~20 K per P04-2, cannot support a τ = 10 K claim under either
  reading.
- **Deconvolution cost:** with σ̂_obs = 6 K and σ_ref = 4.37 K, the 95% CI on σ_model is [1.9, 6.8] K at n = 30,
  [2.6, 5.9] K at n = 60, and [3.0, 5.3] K at n = 120.
- **Assumptions:**
  - Gaussian errors with no bias. Bias makes things strictly worse.
  - σ_ref is known from an external interlab study rather than estimated from the same data.
- **Alternative/defeater check:** Replicated multi-lab references (L labs) shrink σ_L²/L and restore feasibility. That
  is the design remedy, not a defeater. A rank or ordering estimand (e.g., "predicts Tg ordering within a family")
  has lower sensitivity to common-mode lab bias. It is a candidate secondary estimand, not a replacement.
- **Reversal condition:** None. This is arithmetic. The input σ_ref values are revisable (P04-3).
- **Materiality:** High. It prevents promotion tests that are impossible by construction, and prevents "validation"
  against noisier references.
- **Uncertainty basis:** Exact given its inputs. The input σ_ref is bracketed, not pinned.

### P04-5. Minimum held-out count: derived from (τ, p0, γ, power), counted in independent clusters
- **Claim type:** deductive (sample-size derivation), plus design_option.
- **Statement:** For a binary per-unit success "|e_i| ≤ τ", where τ is already feasible per P04-4, promotion in
  regime R requires a one-sided (1−γ) lower confidence bound on P(success) ≥ p0, computed over exchangeable,
  independent held-out units drawn from R's declared frame.
  - **Zero-failure minimum:** n ≥ ln γ / ln p0. This gives **14** (p0 = 0.80), **29** (p0 = 0.90) and **59**
    (p0 = 0.95) at γ = 0.05; and 11 / 22 / 45 at γ = 0.10.
  - **With 80% power** (exact Clopper–Pearson, γ = 0.05):

    | p0 | true p1 | n | successes needed |
    |---|---|---|---|
    | 0.80 | 0.95 | 30 | ≥ 28 |
    | 0.80 | 0.90 | 82 | ≥ 72 |
    | 0.90 | 0.99 | 46 | ≥ 45 |
    | 0.90 | 0.97 | 76 | ≥ 73 |
    | 0.90 | 0.95 | 179 | ≥ 168 |

  - **Unit of independence:** distinct (primary source or lab × chemical family) cluster, not row. With m rows per
    cluster and intra-cluster correlation ρ, n_eff = n / (1 + (m−1)ρ). For n_eff = 29, m = 5 and ρ = 0.3 give 64 rows
    in about 13 clusters; m = 10 and ρ = 0.3 give 108 rows in about 11 clusters.
  - **Alternative RMSE-form claim:** "σ_total ≤ σ_claim" at 95% via χ² needs n = 24 if σ_claim/σ̂ = 1.33, n = 51 if
    1.2, and n = 14 if 1.5.
  - **Anytime variant:** fs-eproc's `BettingEProcess` (null mean p0 on [0,1] outcomes, Ville threshold 1/γ) cannot
    beat the zero-failure bound, because the maximal all-in bet gives wealth (1/p0)^n. Its clipped plug-in bet needs
    more units than that bound.
  - **Many regimes or property families:** promotions are controlled jointly with fs-eproc's `e_benjamini_hochberg`
    / `CoverageClaim`/`fcr_flag`.
- **Scope:**
  - The count applies to promotion to "Validated(R)" when the corpus meets P04-1(b).
  - The same count and protocol apply, with the label "Estimated, benchmark-scored", to literature data.
  - Regime R must be fixed (polymer class, Tg range, Mn ≥ declared floor, method QoI) **before** the holdout is
    drawn.
- **Evidence:**
  - Derivation script output (above).
  - `crates/fs-eproc/CONTRACT.md:9-13` (betting e-process, Ville threshold), `:32-34` (e-BH), `:36-50` (Mondrian
    conformal, CoverageClaim, fcr_flag), `:86-88`: `conformal-hardening` is default-off, [F].
  - `crates/fs-evidence/CONTRACT.md:952-956`: `CalibrationSplit` disjoint calibration / validation / blind sets;
    blind data inadmissible before preregistration.
  - Allen, Burnello & Ziegel (fetched): "such coverage checks are typically unconditional and therefore relatively
    weak". This supports per-regime (Mondrian) rather than pooled coverage.
- **Inference:**
  - The number that matters is independent clusters. A 300-row literature holdout drawn from 4 compilations sharing
    Bicerano ancestry (P04-6) may carry fewer than 29 independent units.
  - At p0 = 0.9, "true accuracy 0.95" needs about 180 independent units. A planned first-year corpus of about 30
    references can show p0 = 0.9 only if the model is nearly perfect (p1 ≈ 0.99). Otherwise it should target
    p0 = 0.8.
- **Assumptions:**
  - Exchangeability within R.
  - No adaptive model changes after the holdout is released. Per fs-vvreg, repartition stales the claim.
  - The ICC values are illustrative inputs, not estimates.
- **Alternative/defeater check:**
  - A hierarchical Bayesian claim (posterior on regime-level error with a family random effect) could use clustered
    data more efficiently. It still needs an honest between-cluster variance prior. With fewer than about 10
    clusters that prior dominates, and no justified precise prior exists here.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an approach that removes the cluster-count requirement.
- **Reversal condition:** If FrankenSim adopts a different promotion statistic, recompute the counts under it. If a
  cluster ICC is measured, replace the illustrative ρ.
- **Materiality:** High. These are the numbers the plan's "validation corpus" section must size, and they make
  "how many" a function of declared (τ, p0, γ) rather than a guess.
- **Uncertainty basis:** Exact binomial and χ² arithmetic. The ICC and the true p1 are scenario inputs.

### P04-6. Open polymer Tg datasets carry measurable common-source duplication, sampling-frame skew and curation selection
- **Claim type:** observation, plus inference.
- **Statement:**
  - **Common ancestry / duplicate entry:** PolyMetriX states that several of its sources "originated from the
    Bicerano handbook" and that "We first corrected these sources and then merged the data from all sources". The
    same polymer gets different Tg values from different sources, resolved by taking "the median value".
    - Compilation-to-compilation copying means rows from "different datasets" are often not independent
      measurements.
    - fs-vvreg's taint check "proves only that the exact registered dataset identities are disjoint. It cannot
      detect unregistered copies, transformed leaks, common upstream source material".
    - fs-evidence's locator identity "does not normalize equivalent raw records expressed under different locator
      domains" and does not yet prove raw-locator disjointness across experiments.
  - **Sampling frame:** The PolyMetriX class counts sum to 7,367. Of these:

    | Class | Count | Share |
    |---|---|---|
    | Polyimides | 1,765 | 24.0% |
    | Polyoxides | 1,748 | 23.7% |
    | Polysiloxanes | 238 | 3.2% |
    | Polyurethanes | 123 | 1.7% |
    | Polyolefins | 55 | 0.75% |
    | Polydienes | 41 | 0.56% |

    The soft classes relevant to the owner's flagships (PU coatings, elastomers, foams) are thin.
  - **Curation selection:** "Gold" reliability means "more than two different Tg values" with Z-score ≤ 2, and "Red"
    means Z > 2. Validating only on Gold selects well-studied polymers and removes discordant ones. That reduces
    reference noise but biases accuracy upward relative to novel candidates.
  - **Simulated labels presented as data:** In the Open Polymer Challenge, "All properties are obtained through MD
    simulations". Its Tg training labels number 511. Leakage occurred: "the data had been removed from GitHub before
    the competition, but it had already been re-circulated by third parties". There was also "a shift in the mean Tg
    between the training data and the private test set". Scoring a FrankenChemistry MD Tg against OPC labels is
    cross-code agreement, not experiment (`crates/fs-evidence/CONTRACT.md:1026-1029`; fs-vvreg portfolio axis B).
  - **Publication / survivorship (HYPOTHESIS, not quantified here):** only synthesized, isolable, thermally stable
    and measured polymers appear. No-detectable-Tg and degraded-before-Tg cases are absent, and that absence is not
    random with respect to chemistry.
- **Scope:** open Tg compilations as calibration and benchmark sources. Counts are as of the fetched PolyMetriX docs
  and Zenodo v6.
- **Evidence:**
  - https://lamalab-org.github.io/PolyMetriX/datasets (fetched; class list and reliability definitions quoted
    there).
  - arXiv 2512.08896v1 §1-3 (fetched).
  - `crates/fs-vvreg/CONTRACT.md:873-876`; `crates/fs-evidence/CONTRACT.md:1103-1106, 1112-1117`.
- **Inference:** Random k-fold cross-validation on such pooled data does not estimate prediction error for new
  chemistry. The required controls are:
  - (i) a canonical polymer identity: canonicalized repeat unit plus end-group, Mn and tacticity fields;
  - (ii) a primary-reference lineage key, so the same measurement re-entering via a compilation is one unit;
  - (iii) grouped splits by family and source;
  - (iv) an `fs-evidence` `CalibrationSplit` blind holdout, frozen before model work.
- **Assumptions:** The flagship design space really sits in the soft classes (E002 examples).
- **Alternative/defeater check:**
  - PolyMetriX's correction of Bicerano-derived rows may already have removed exact duplicates. That reduces exact
    duplication but not common-ancestry non-independence: one measurement cited by several compilations is still one
    measurement.
  - I did not verify whether the median aggregation keeps per-source provenance sufficient for lineage keys. The docs
    say the source list and values are in separate columns.
- **Reversal condition:** A lineage audit of a sample (e.g., 50 Gold polymers) finds that their multiple values trace
  to independent primary measurements. That would cancel the non-independence concern for that subset.
- **Materiality:** High for the validation-corpus design. Medium for flagship scope, because it says literature data
  is thin exactly where the flagships live.
- **Uncertainty basis:** Counts and quotes are direct. The survivorship effect is hypothesized.

### P04-7. Licences: PoLyInfo cannot feed matdb packs; the rest are mostly unverified
- **Claim type:** observation.
- **Statement:**

  | Source | Licence status | Consequence for matdb |
  |---|---|---|
  | PoLyInfo (NIMS) | Copyright is NIMS's: "このデータベースシステムの著作権は…NIMSにあります". "このデータベースシステムをNIMSに無断で転載、複製、第三者へ配布することを禁止します" (no reproduction or distribution to third parties without permission). "まとまったデータ量の取得はMatNaviサービス利用約款により禁止" (bulk acquisition prohibited by the MatNavi terms). Scraping is prohibited. Datasets with unpublished data are sold. | The pack compiler requires `redistribution` to be exactly `permitted` (`xtask/src/matdb_pack.rs:1221-1227`) and requires the record (`:1321`). All 873 seed-v1 manifests that carry the row say `permitted`. Without NIMS written permission, PoLyInfo values cannot become matdb packs. |
  | PolyMetriX curated Tg (Zenodo 15783761 v6) | "Creative Commons Attribution 4.0 International". The upstream licence chain (Bicerano-derived and other sources) is [U]. | — |
  | Open Polymer Challenge paper | CC BY 4.0. | — |
  | Open Polymer Challenge dataset | Licence not stated in the report [U]. | — |
  | Polymer Handbook; Bicerano *Prediction of Polymer Properties* | [U] (not verified). | Treat as no-redistribution until verified. |
  | Polymer Genome / Khazana Tg | [U]. A search found no explicit licence. | — |

- **Scope:** licence admissibility into `data/matdb` and fs-vvreg `license/redistribution terms`
  (`crates/fs-vvreg/CONTRACT.md:161-169`, mandatory field).
- **Evidence:** https://polymer.nims.go.jp/ (fetched); Zenodo record (fetched); arXiv 2512.08896 (fetched);
  `xtask/src/matdb_pack.rs:1221-1227,1321`; `crates/fs-matdb-store/CONTRACT.md:39-42` (licence gate).
- **Inference:**
  - Open-licence Tg data is effectively PolyMetriX plus re-extraction from primary papers. A cited fact taken from a
    primary paper is a separate legal question I do not adjudicate.
  - MOR_CASE assumption A3 ("open datasets ... under licences matdb admits") is only partly supported.
- **Assumptions:** none beyond what was read.
- **Alternative/defeater check:** NIMS could grant written permission or sell a licensed dataset. The page offers
  paid datasets, but redistribution terms for those are [U].
- **Reversal condition:** A written NIMS permission covering redistribution is obtained, or a verified open licence is
  found for Handbook-derived or Polymer Genome sets.
- **Materiality:** High for U6 (data acquisition). The largest polymer database is not a drop-in matdb source.
- **Uncertainty basis:** PoLyInfo and PolyMetriX are direct. The others are [U].

### P04-8. Arrhenius extrapolation from accelerated aging fails non-conservatively under mechanism change, and in-window linearity tests are often powerless to see it
- **Claim type:** deductive (model calculation anchored on a verified source), plus observation.
- **Statement:**
  - **Verified source facts:** Celina, Gillen & Assink (2005) review "evidence of non-Arrhenius behaviour
    (curvature)". They model it as "two competing reactions". For polypropylene they report "a crossover temperature
    (temperature at which the two processes equally contribute) of ∼83 °C", with "the high temperature process having
    a considerably higher activation energy (107-156 kJ/mol)". They state that "longer extrapolations result in
    larger uncertainties", and they recommend "experiments focused on estimating Ea values at the lowest possible
    temperature".
  - **Calculation setup:** two first-order channels, equal at 83 °C, with E1 = 130 kJ/mol (inside the quoted range)
    and E2 = 35-60 kJ/mol (HYPOTHESIS range for the low-T channel; not quoted). A single-Arrhenius line is fitted to
    3 test temperatures and extrapolated to 25 °C. The lack-of-fit F-test uses 5 replicates per temperature and
    replicate scatter s in ln(time) of 0.1-0.2 ([U] input). Power is the noncentral F at α = 0.05.

    | Test window | Predicted / true life at 25 °C | Curvature-test power |
    |---|---|---|
    | 110 / 125 / 140 °C (entirely above crossover) | **50-330×** too long | **0.05-0.07** (chance) |
    | 80 / 95 / 110 °C (straddling) | 11-40× too long | 0.12-0.73 |
    | 60 / 75 / 90 °C | 2.6-3.7× too long | 0.17-0.93 |

  - The failure direction is **non-conservative** (lifetime overstated). The bias arises because the low-Ea channel
    dominates at service temperature but is invisible in a hot window.
- **Scope:** thermo-oxidative or hydrolytic aging extrapolations of the "won't turn sticky" type (E041 hydrolysis is
  one mechanism class). It is generic to any two-channel kinetics.
- **Evidence:**
  - Sandia abstract page (fetched).
  - BS EN IEC 60216-1:2026 / IEC 60216-1:2025 (BSI, fetched): "For the valid application of this document, no
    transition, in particular no first-order transition, ... is expected to occur in the temperature range under
    study", and the method assumes "a practically linear relationship ... (Arrhenius relationship)".
  - `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1461` (no service-life claim from one accelerated test; E007).
  - MOR_CASE E042.
- **Inference:**
  - "Linearity test passed" is not evidence of a single mechanism unless its power against a stated alternative is
    computed and reported.
  - Accelerated windows entirely above a crossover give near-zero power.
- **Assumptions:** first-order additive channels, and lifetime ∝ 1/rate at a fixed conversion endpoint. Real
  systems with autocatalysis or diffusion-limited oxidation (DLO) can be worse. DLO is not modelled here.
- **Alternative/defeater check:**
  - The low-T channel might have *higher* Ea for some chemistries. The bias would then be conservative, and curvature
    would bend the other way.
  - The test design below detects either direction. The Celina review reports the lowering direction for the cases
    it reviews.
- **Reversal condition:** For the target chemistry, registered low-T holdouts (P04-9) agree with the
  single-Arrhenius forecast within its interval at two or more temperatures below the fitting window.
- **Materiality:** High for U5. It turns E042 from a caution into a quantified non-conservative bias, and shows why
  the plan must not use an in-window test as the mechanism-change detector.
- **Uncertainty basis:** Exact arithmetic on a hypothesized E2 range and an assumed replicate scatter. The anchors
  (crossover, E1 range) are verified.

### P04-9. Durability claims can be scored only as preregistered forecasts with short-resolving checkpoints; the mechanism-change detector is a battery with reported power
- **Claim type:** design_option.
- **Statement:** A protocol for "durability forecast" claims (never "service life").
  1. **Registered forecast object.** Fix formulation F, aging protocol P (T_i, RH_j, dose schedule) and observable Y
     (a named standard surface-tack, modulus or chemical-marker measurement; choice [U]). Register, before the
     outcome:
     - predictive quantiles of Y at fixed checkpoints t_1…t_k;
     - P(threshold crossing by t_h) for each horizon;
     - the model version and the calibration split.
  2. **Scores (proper, per regime).**
     - Interval (Winkler) score for central (1−α) intervals: S = (u−l) + (2/α)(l−y)·1{y<l} + (2/α)(y−u)·1{y>u}.
     - CRPS when full quantile sets are given.
     - Brier score for horizon-binary crossings. This handles right-censoring without a survival model.
     - Coverage reported per regime (Mondrian, fs-eproc `MondrianConformal`), not pooled.
     - No proper-scoring-rule code exists in FrankenSim (grep count 0), so this is new code or an upstream ask.
  3. **Temperature holdout.**
     - Fit on the upper temperatures, then register a forecast at the lowest temperature before running it.
     - Resolution time is the binding constraint. At Ea = 100 kJ/mol, a 1,000 h endpoint at 90 °C becomes about
       2.3 years at 60 °C and about 23 years at 40 °C. At Ea = 50 kJ/mol the figures are about 0.5 and 1.6 years.
     - So in a 24-36 month build, endpoint forecasts resolve only at modest ΔT. Early-checkpoint forecasts (property
       change at 1, 3, 6, 12 months) are the main scorable output.
     - An endpoint reached far earlier than registered at low T is itself a mechanism-change flag.
  4. **Mechanism-change detection battery,** each with power stated against the two-channel alternative of P04-8:
     - (a) IEC 60216-3 §6.3.2 "Linearity test (F-test)" (verified in the ToC; the procedure text is [U]). This needs
       ≥ 3 temperatures and replicates.
     - (b) Adjacent-pair Ea trend: a monotone fall in Ea toward low T flags a competing process (per Celina 2005).
     - (c) Multi-observable shift-factor consistency (HYPOTHESIS as a specific test). The a_T values estimated
       separately from tack, modulus and a chemical marker must coincide under one mechanism.
     - (d) TTS shape test: curves superpose by horizontal shift only.
     - (e) Transition screen (IEC 60216-1 condition): the aging window must not cross the coating's dry or wet Tg or
       another transition. This ties the durability lane to the P04-2 Tg estimand, measured for the actual formulation
       and humidity.
  5. **Claim ceiling.**
     - A passing battery permits "forecast consistent with single-mechanism extrapolation down to T_min,tested".
     - Extrapolation from T_min,tested to service temperature stays an explicit no-claim, flagged as extrapolation.
     - matdb already forbids implicit extrapolation (`crates/fs-matdb/CONTRACT.md:134`), and kinetics-v1 carries
       temperature-validity endpoints (`xtask/src/matdb_pack.rs:3889`).
- **Scope:** U5 durability claims (soft-touch tack, foam function loss) over the build horizon.
- **Evidence:**
  - `crates/fs-evidence/CONTRACT.md:952-956` (preregistered blind split) and `:1068-1076` (preregistered metrics
    "ENFORCED ... Outcomes are derived, never caller-asserted").
  - `crates/fs-vvreg/CONTRACT.md:869-871`: preregistration hashes "are caller-supplied bindings, not proof that either
    artifact exists, predates model freeze". So "registered before outcome" needs an external time witness, e.g. a
    pushed commit or ledger entry with a third-party timestamp. This is design work FrankenSim does not supply.
  - `xtask/src/matdb_pack.rs:37-40`: kinetics-v1 is "exactly one explicitly first-order reaction ... `k(T) = A
    exp(-T_a / T)` ... No evaluator, stoichiometry, or mechanism is inferred". So competing-channel laws need
    constitutive-v1 (multi-channel precedent: E016 oil degradation) or a new family.
  - Allen et al. (fetched) on the interval score.
  - The interval-score formula and its propriety are standard (Gneiting & Raftery 2007; primary not fetched, [U]).
- **Inference:** This makes durability claims auditable without pretending to forecast years of service. Each claim
  has a registered distribution, a proper score, a resolution date inside the horizon, and a named reversal event.
- **Assumptions:**
  - Aging data come from partner or public sources (wet lab excluded).
  - The observable can be measured repeatedly.
- **Alternative/defeater check:** Field-return or retained-sample monitoring (fs-vvreg axis E) is the only route to
  service-condition outcomes. fs-vvreg caps field monitoring alone at `Estimated` (`:196-197`). It complements but
  cannot replace the protocol. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a method that validates multi-year service
  life inside 36 months.
- **Reversal condition:** If no partner or public dataset with multi-temperature replicated aging of a relevant
  coating chemistry exists, the protocol is unexecutable. The durability lane is then a declared no-claim, not a
  weaker claim.
- **Materiality:** High for U5, U7 and the "won't turn sticky" flagship. It defines what the plan may honestly
  promise.
- **Uncertainty basis:** Design reasoning from verified rules. The detection-battery items (c) and (d) are not
  power-analysed here.

### P04-10. Inventory: FrankenSim already has split, preregistration, taint and anytime-valid machinery; it lacks between-lab error models, population-level model discrepancy, proper scores and a time witness
- **Claim type:** observation.
- **Statement:**
  - **Present** (reusable without duplication, per loss item 4):
    - fs-evidence: the `vv` schemas `CalibrationSplit`, `PredictionAssessment` (seven categorical axes; "Colors are
      never converted to percentages or averaged", `CONTRACT.md:1044-1045`) and preregistered metrics enforcement.
    - fs-evidence: `Color::Validated{regime, dataset}`, with auto-demotion outside the regime (`:448-466`).
    - fs-vvreg: partition ledger, blind release, model taint (exact-identity), and portfolio axes including blind
      prediction and independent reproduction, which requires a distinct source and independence group
      (`:243-250`).
    - fs-eproc: betting e-process, CS, e-BH, and (feature-gated, default-off, [F]) Mondrian conformal, drift monitor
      and FCR.
    - fs-assimilate: linear-Gaussian / Gauss-Newton posterior candidates. "`Color::Estimated` is deliberate"; no
      promotion API (`:707-712`).
    - fs-uq: forward propagation only. It "refuses ... unstated inputs" and states "A confidence half-width is not a
      probability measure" (`:319-323`).
  - **Absent** (bounded grep):
    - typed r/R or lab random-effect uncertainty (P04-3);
    - a population-level model-discrepancy calibration across many materials. `DiscrepancyModel` is a
      fidelity-pair sample statistic that refuses outside its box (`fs-evidence CONTRACT.md:232-236`);
    - proper scoring rules;
    - an authenticated "registered-before" timestamp;
    - lineage-level dedup across compilations.
- **Consequence for matdb's 97.2% Unstated rows:** fs-uq refuses them as inputs, and fs-matdb keeps them marked. A
  computed property that inherits an `Unstated` input therefore cannot carry a probabilistic band at all. It is
  numerically a no-claim on that component (`crates/fs-matdb/CONTRACT.md:818-819`).
- **Scope:** the frankensim commit read here. Note E038 ("code wins over documents"): I read contracts, not code
  paths, except the xtask lines cited.
- **Evidence:** as cited inline; absence greps in WHAT I CHECKED.
- **Inference:** FrankenChemistry's epistemic core should consume these types and add only the five absent pieces.
  Where generic, add them upstream as asks per E030 posture. It should not build a parallel claim ladder.
- **Assumptions:** The contracts describe the code at this commit.
- **Alternative/defeater check:** Some absent pieces may exist under other names in crates I did not grep, such as
  fs-surrogate, fs-govern or fs-package. The check was bounded to the crates listed and to `src` depth ≤ 2.
- **Reversal condition:** A grep or read finds a CRPS / interval-score or between-lab model in another crate.
- **Materiality:** Medium. It decides build-vs-consume for the epistemic core.
- **Uncertainty basis:** Direct for presence. Absence is bounded.

### P04-11. Question for the owner: which external measurement source is the L4 anchor?
- **Claim type:** question.
- **Statement:** Given P04-1, P04-5 and P04-7, and the wet-lab exclusion, which partner, open raw-data repository or
  owner-run lab will supply ≥ 29 independent-cluster, method-matched, raw-retained Tg (or E′ at 1 Hz) measurements in
  one declared regime? Without one, the plan should state that no FrankenChemistry property claim reaches L4 in the
  horizon. The top rung would be "Estimated, benchmark-scored on a preregistered literature blind set".
- **Resolution condition:** The owner names a source, or explicitly accepts the Estimated ceiling.
- **Materiality:** High. It sets the plan's highest honest claim and the order of the validation-corpus milestones.

## NULL OR BLOCKED RESULT

Partial blocks. None of them changes the claim structure above.
- **DSC interlaboratory reproducibility for linear amorphous thermoplastics:** not retrieved. ASTM E1356 / ISO
  11357-2 precision tables were inaccessible, and the Rieger 1996 round robin was snippet-only. P04-3 and P04-4 are
  bracketed with DMA-composite data (1.31 K repeatability, 4.37-8.38 K reproducibility).
- **Licences unverified:** Polymer Handbook, Bicerano, Polymer Genome / Khazana Tg and the OPC dataset.
- **IEC 60216-3 §6.3.2:** F-test procedure text and significance level not visible in the preview (ToC only).
- **Storage modulus at 1 Hz of elastomers:** not analysed. P04-2 to P04-5 transfer structurally, with strain
  amplitude, temperature and filler or Payne state as added axes ([U]).
