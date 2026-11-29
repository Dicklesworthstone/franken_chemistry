# R6X integration log: K-DATA

Integrator K-DATA, R6X wave 2 (2026-11-28). Items: `ED-01`, `ED-07`, `ED-08`, `ED-09`, `ED-13`, `ED-14`, `ED-15`,
`ED-16`, `ED-23`, `ED-24`, `X06`, `X08`. Wave-1 cross-integrator notes in `R6X_K-STAT_LOG.md`, `R6X_K-ENG_LOG.md`,
`R6X_K-GOV_LOG.md` and `R6X_K-SCI1_LOG.md` were read before editing; every item was read in full in
`planning/reviews/R6X_deep_review_external.md` (and `R6X_summary_external.md` where present), independently verified
with `python3 -I` and read-only pinned-revision code inspection, and integrated into
`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` via targeted exact-string `edit_file` replacements only, re-reading
every region immediately before editing. No file was deleted.

Verification script (preserved in session scratch):
`/Users/jemanuel/.gemini/antigravity-cli/brain/2191c4e1-5b6e-4220-8623-992cddb83acd/scratch/verify_kdata.py`.

## 1. Dispositions

| Item | Priority | Type | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|---|
| ED-01 | P0 | Definite error | Applied | §31.7 (`INV-DATA-90`, `G-DATA-90`, failure modes), §31.8 (`NormalizationMap`), §29.6 (`DATA`), §50.1 (`G-DATA-90†`), §56.4 (`BD-554`), App. J (`ADR-090`), App. K (`INV-DATA-90`, `PD-440`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`) | `PD-440`, `FCHEM-DATA-COMPOSITION-ENCLOSURE` | Vertex/LP bounds restricted to certified `AffineOverPositiveAffine` expressions with `PositiveLowerBoundProof`; non-quasiconvex bilinear products (`f = x(1−x)`, `p = gr`) route to sound interval B&B; vanishing denominator refuses `FCHEM-DATA-COMPOSITION-ENCLOSURE`; §31.6 rationals verified |
| ED-07 | P1 | Definite error | Applied | §7.5 (`L18`), §34.7 (`TargetAudit`, `INV-DATA-96`, `G-DATA-99`), §36.8 (`ConstitutiveFit`, `LatentStateInference` cross-ref to §10.2 `ScoringTarget`), §29.6 (`DATA`), §50.1 (`G-DATA-99†`), §56.4 (`BD-560`), App. J (`ADR-099`), App. K (`INV-DATA-96`, `PD-441`, `FCHEM-DATA-CIRCULAR-TARGET`) | `PD-441` | Replaced set-intersection circularity rule with directed dependency-graph `TargetAudit`: refuses `Tautology` and `TrainTestLeakage` (`FCHEM-DATA-CIRCULAR-TARGET`), permits shared measured exogenous inputs (e.g. `T = 400 ± 2 K`) with single-counted §6.7 covariance; satisfies K-STAT `ED-10` cross-ref note |
| ED-08 | P1 | Definite error | Applied | §23 header table, §23.1 (`ProtocolCard`, external `ExecutionBinding`), §23.3 (`G-PROT-03`), §29.6 (`FCHEM-PROT-NO-PHYSICS`, `-KERNEL-CLOSED`), §50.2 (`G-PROT-03†`), §56.4 (`BD-086`), §56.5 (`BD-191`), App. A (`ProtocolCard / ProtocolId`), App. K (`PD-442`, `FCHEM-PROT-NO-PHYSICS`) | `PD-442` | Decoupled `ProtocolCard` / `ProtocolId` (procedure-only hash) from optional simulator `ExecutionBinding`s; measured-only cards (`PROT-SPEC-01`, `PROT-SURF-01`, `PROT-DSC-04`, `PROT-AGE-06`) pass `protocol.check` with zero bindings and no dummy kernel; adding/swapping bindings preserves `ProtocolId` |
| ED-09 | P1 | Definite error | Applied | §36.2 (identifiable Prony recovery), §36 (`G-DATA-12`), §50.1 (`G-DATA-12†`), §56.4 (`BD-128`), App. K (`PD-443`) | `PD-443` | Split `G-DATA-12` Prony testing into four identifiable fixture classes: (i) on-grid identifiable `E_i, τ_i`, (ii) off-grid response accuracy without point-parameter equality, (iii) duplicate-`τ` functional invariance, (iv) limited-band `IdentifiedResult` (§26.6; X05); cites §48.12/§49.4 without restating K-GOV's exact-evaluation sentence |
| ED-13 | P1 | Definite error | Applied | §30.2 (`FormulationId`, `EquivalenceClassId`/`EquivalenceMapping`/`InterpretationRevisionId`), §30.7 (`INV-ID-90`, `G-ID-90`), §30.8, §50.1 (`G-ID-90†`), §56.3 (`BD-552`), App. J (`ADR-095`), App. K (`INV-ID-90`, `PD-444`) | `PD-444` | `EquivalenceClassId` immutable per `(NormalizationId, version)`; explicit signed `EquivalenceMapping::{OneToOne, Split, Merge, Unresolved}` (splits never carry pre-split authority silently); `FormulationConceptId` links recipe revisions across normalizer upgrades while historical receipts verify against original bytes |
| ED-14 | P1 | Definite error | Applied | §13.3 (`EquivalencePurpose`), §30.2, §30.7 (`INV-ID-90`, `G-ID-90`), §30.8, §29.6 (`ID`), §50.1 (`G-ID-90†`), §56.3 (`BD-552`), App. J (`ADR-095`), App. K (`PD-445`, `FCHEM-ID-EQUIVALENCE-TRANSPORT`) | `PD-445`, `FCHEM-ID-EQUIVALENCE-TRANSPORT` | Every equivalence relation declares `EquivalencePurpose`; retrieval-only relations (`ParentStructureRetrieval`, `TautomerFamilyRetrieval`) never merge physical evidence or transport properties without preservation proof or registered `PropertyTransfer` (`FCHEM-ID-EQUIVALENCE-TRANSPORT`, e.g. acetic acid vs sodium acetate) |
| ED-15 | P1 | Contract risk | Applied | §33.7 (`RightsRecord.provisional`, `ProvisionalGrant`, release-specific basis rules, `INV-DATA-93`, `G-DATA-93` arms (e)–(g), `OPEN-DATA-90`), §50.1 (`G-DATA-93†`), §53.1 (`OPEN-DATA-90`), §53.2 (`OPEN-OWN-13` (f)), §54.13 (`OPEN-OWN-13` (f)), §56.3 (`BD-550`), App. J (`ADR-093`), App. K (`INV-DATA-93`, `PD-446`) | `PD-446` | Removed default noncommercial compute/validate grant under `RightsBasis::Unknown` (now fail-closed empty grants); `ProvisionalGrant` requires explicit recorded scope, evidence digests, reviewers and signed expiry date; release-specific clearance per NIST SRD / ThermoML / CC BY-NC-ND release |
| ED-16 | P1 | Contract risk | Applied | §1.6, §7.7 (`J-B`), §27 table, §27.3 (`G-GYM-09`), §34 header table, §34.5 (`OPEN-OWN-06`), §34.6, §35.2, §35.4, §40.0, §50.2 (`G-GYM-09`), §56.5 (`BD-157`), App. A (`Lab round-trip kit`), App. C.2 #4, App. D #11 & #23, App. K (`PD-447`) | `PD-447` | Qualified experimental evidence by properties and acquisition mode (`Prospective` lab acquisition or custodian-held `BlindedArchive`), never by owning/commissioning a new lab; `BlindedArchive` admits in `G-GYM-09` with zero wet-lab spend labelled *blind-scored against an archive* (never *prospective*), while exposed public benchmarks refuse `FCHEM-CLM-EXPOSED-BENCHMARK` and retrospective cohorts lacking §9.6 design refuse DUR4 |
| ED-23 | P2 | Enhancement | Applied | §2 (`BET-530`), §22.2, §23.1 (`StateEffect`), §24.3 (`MaterialFlowEffect`, `ProtocolEligibility`, `G-GYM-530`, `KILL-GYM-530`), §26.5 (`SpecimenInventory`), §28A.1 (`A01`), §50.2 (`G-GYM-530†`), §51.1 (`KILL-GYM-530†`), §51.2, §56.6, App. K (`BET-530`, `G-GYM-530`, `KILL-GYM-530`, `PD-448`) | `BET-530`, `G-GYM-530`, `KILL-GYM-530`, `PD-448` | Off M0–M2 critical path (M3 synthetic / M4 flagship). Separates `MaterialFlowEffect` from `ProtocolEligibility`; descendants carry exact mass closure and inherit parent `DependenceGroupId` (no pseudoreplication, `PD-448`); cites §27.4 `ExperimentActionKind::DestructiveAssayWithDescendants` |
| ED-24 | P2 | Enhancement | Applied | §2 (`BET-531`), §8.4 (`InstrumentCalibrationState`, `CalibrationActionKind`), §23.1 (`G-GYM-531`, `KILL-GYM-531`), §26.5 (`ApparatusState`), §28A.1 (`A01`), §50.2 (`G-GYM-531†`), §51.1 (`KILL-GYM-531†`), §51.2, §56.6, App. K (`BET-531`, `G-GYM-531`, `KILL-GYM-531`, `PD-449`) | `BET-531`, `G-GYM-531`, `KILL-GYM-531`, `PD-449` | Off M0–M2 critical path (M3 synthetic / M4 flagship). Exposes `InstrumentCalibrationState` in `ApparatusState` and registers `CalibrationActionKind` under §27.4 `ExperimentActionKind::CalibrationStandardOrBlank` feeding §6.7 uncertainty graph; DSC lag-vs-kinetics VOI + no-drift negative control (`PD-449`) |
| X06 | P2 | Enhancement | Applied | §2 (`BET-532`), §28A.1 (`A07`), §29.2 (`explain --options/--recover`), §29.7 (item 2, `G-GYM-532`, `KILL-GYM-532`), §50.2 (`G-GYM-532†`), §51.1 (`KILL-GYM-532†`), §51.2, §56.6, App. J (`ADR-119`), App. K (`BET-532`, `G-GYM-532`, `KILL-GYM-532`) | `BET-532`, `G-GYM-532`, `KILL-GYM-532` | Off M0–M2 critical path (M3 synthetic / M4 flagship). Turns §29.7 evidence dependency graph into executable option map conditioned on sealed snapshots (`INV-IO-40`), propagating §7.3/`INV-WEDGE-03` revocations (K-GOV R02, no third status lattice) and recomputing §27.4/§26.6 recovery plans |
| X08 | P2 | Enhancement | Applied | §2 (`BET-533`), §28A.3, §29.7 (items 4–5), §37.6 (`fchem.contribution.v1`, `G-GYM-533`, `KILL-GYM-533`), §50.2 (`G-GYM-533†`), §51.1 (`KILL-GYM-533†`), §51.2, §54.6, §56.6, App. J (`ADR-115`, `ADR-119`), App. K (`BET-533`, `G-GYM-533`, `KILL-GYM-533`) | `BET-533`, `G-GYM-533`, `KILL-GYM-533` | Off M0–M2 critical path (M3 synthetic / M4 flagship). Explicitly separates redistributable decision-level replay capsules from E20 access-controlled whole-store recovery archives; bounded `fchem.contribution.v1` package qualified via §47.6 trust root (E08/E09) and §33.7 rights checks with zero core-admission edits + third-domain test |

Unused allocated blocks: `G/KILL/OPEN/INV/BET` `534–549`, `BD` `665–669`, `ADR` `149–151`, `GF` `80–81`, `UA` `111–112`. Used: `BET-530..533`, `G-GYM-530..533`, `KILL-GYM-530..533`, `PD-440..449` (all 10), plus 2 canonical refusal codes (`FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-ID-EQUIVALENCE-TRANSPORT`).

## 2. Verification evidence (computed, `python3 -I`, plus pinned-code inspection)

- **Pinned FrankenSim inspection** (`fc82b4ab2ecdd38a47aab309cd0e8321953a50dc:crates/fs-vvreg/CONTRACT.md:162-169` and blind-holdout sections): confirmed `CorpusDataset` carries 15 mandatory metadata fields, `BlindHoldout` partition support, `BlindReleaseReceipt`, and `ModelTaint`, confirming `ED-16`'s archive-ingestion path aligns with existing Tier-A `fs-vvreg` primitives without forking.
- **ED-01 (`verify_kdata.py`):**
  - Bilinear product `f(x, c) = x c = x(1 − x)` on `x + c = 1, x, c ∈ [0, 1]`: polytope vertices `(0, 1)` and `(1, 0)` give `f = 0, 0`; true interior max at `(1/2, 1/2)` is `1/4 = 0.250000`. Sound interval branch-and-bound enclosures over uniform splits: `n = 1: [0, 1]` (gap `0.75`), `n = 2: [0, 1/2]` (`0.25`), `n = 4: [0, 3/8]` (`0.125`), `n = 16: [0, 9/32]` (`0.03125`), `n = 256: [0, 129/512]` (`0.001953`).
  - Conversion × retention `p = g r` on `g + r = 1.5, g, r ∈ [0.5, 1.0]`: vertices `(0.5, 1.0)` and `(1.0, 0.5)` give `0.5, 0.5`; interior max at `(0.75, 0.75)` is `9/16 = 0.562500`.
  - §31.6 foam exact rationals verified: `pMDI = 45.7285`, `CO2 ∈ [3.5724, 4.3972]`, `final mass F − 44.009 ξ_w ∈ [159.9312, 160.7561] > 0` (`AffineOverPositiveAffine`), `w_cap ∈ [0.0933090, 0.0937903]`, `w_core ∈ [0.0746472, 0.0844113]`.
- **ED-07 (`verify_kdata.py`):**
  - Palle tautology (`E' = 10 MPa`, `T = 400 K`, `R = 8.314462618 J/(mol·K)`): inferred `ν_e = E'/(3RT) = 1002.27 mol/m³` reproduces `3 ν_e R T = 10.000000 MPa` identically (zero residual for any `E'`).
  - Shared measured exogenous `T = 400 ± 2 K` (`∂E_pred/∂T = 3 ν_e R = 0.024943 MPa/K`, `σ_DMA = 0.20 MPa`): matching rubbery slope `∂E_meas/∂T = +0.024943 MPa/K` cancels `T`-error identically, giving exact residual SD `0.20000 MPa` (naive independent double-counting gives `0.21208 MPa`); opposite glassy slope `-0.05 MPa/K` reinforces `T`-error, giving exact residual SD `0.24993 MPa` (naive gives `0.22910 MPa`).
- **ED-09 (`verify_kdata.py` + inline 4-modes/decade NNLS check):**
  - Duplicate-`τ` invariance (`τ = 1 s`, `E_∞ = 1.0`, weights `(1, 2)` vs `(1.5, 1.5)`): max `|ΔE'|, |ΔE''|, |ΔE(t)|` across `[10⁻³, 10³]` is `4.44e-16` (machine zero; only sum `3.0` identified).
  - Well-conditioned on-grid `E_∞ = 1.0, {(1.0, 0.1), (2.0, 1.0), (1.5, 10.0)}` over `ω ∈ [0.01, 1000] rad/s` recovers exact `[1.0, 1.0, 2.0, 1.5]` to machine precision.
  - Off-grid `τ* = 10^0.125 ≈ 1.33352 s, E* = 2.0` on fixed 4-modes/decade grid (`10^(-2 + 0.25 k)`) over `ω ∈ [0.1, 100] rad/s` splits onto neighbouring grid nodes `(0.98325, 1.0 s)` and `(1.04619, 1.77828 s)` with `E_∞ = 0.97712`, `Σ E_i = 2.02943`, matching `E'` to `1.55%` max relative error and `E''` to `0.0261 MPa` max absolute error.
  - Limited-band DMA `[0.1, 100] rad/s` (matches K-STAT X05): Model A vs B max rel `ΔE' = 3.290e-7`, max `|ΔE''| = 5.000e-4`; `E(10 s)`: `1.50009` vs `1.49959 MPa`; `E(20,000 s)`: `1.50000` vs `1.06767 MPa` (gap `0.43233 MPa`).
- **ED-13 & ED-14 (`verify_kdata.py`):**
  - Versioned digest distinctness: `sha256("norm:arom:v1|c1ccccc1") = 686007b8... != 641f96dd... = sha256("norm:arom:v2|c1ccccc1")`.
  - Acetic acid (`60.052 g/mol`) vs sodium acetate (`82.034 g/mol`): `+21.982 g/mol (+36.6%)`.
- **ED-23 (`verify_kdata.py`):**
  - Solvent extraction mass closure: `9.420 g (residue) + 0.550 g (extract) + 0.030 g (registered unretained loss) = 10.000 g` (exact closure).
- **ED-24 (`verify_kdata.py`):**
  - Two observationally identical 10 K/min DSC worlds (`H_lag`: `T_m = 28.0 °C, τ_lag = 12 s -> 30.0 °C`; `H_kin`: `T_m = 30.0 °C, τ_lag = 0 -> 30.0 °C`; `σ_obs = 0.2 K`, prior `0.5/0.5`, wrong-choice loss `100`, prior risk `50.0`):
    - Repeat 10 K/min scan (`c = 5`): `Δ = 0.0 K`, Bayes error `0.5`, `EVSI = 0.0`, net VOI `-5.0`.
    - Reference standard at 10 K/min (`c = 4`): `Δ = 2.0 K`, Bayes error `2.87e-7`, `EVSI = 50.0000`, net VOI `+46.0000`.
    - Slow 2 K/min scan (`c = 6`): `Δ = 1.6 K`, Bayes error `3.17e-5`, `EVSI = 49.9968`, net VOI `+43.9968`.
  - No-drift control (`P(H_lag) = 0.001`, prior risk `0.10`, `c = 4`): max net VOI `≤ 0.10 − 4.00 = -3.90 < 0` (does not calibrate).
- **X06 (`verify_kdata.py`):**
  - Revoked shared DSC calibration `S_cal` supporting `{D_1, D_2}` (per-decision re-test `10.0` each) with independent `D_3` (`10.0`): shared recalibration `4.0` vs per-decision re-testing `20.0` (80% saving) vs full pipeline rerun `30.0` (86.7% saving).

## 3. Decidability statements

Format: (i) defect input → failing outcome; (ii) honest input → passing outcome; (iii) decision rule.

- **G-DATA-90 (ED-01; §31.7, §31.8, BD-554):**
  - (i) `PD-440` (vertex-only solver on `f = x(1−x)` over `x + c = 1` returning upper bound `0`), or a map with denominator lower bound `≤ 0` returning a finite fraction, or independent marginals: `0 < 0.25` fails coverage (`FCHEM-DATA-COMPOSITION-ENCLOSURE` required without `AffineOverPositiveAffine`), vanishing denominator refuses, marginals refuse `FCHEM-DATA-MARGINAL-COMPOSITION`.
  - (ii) Certified `AffineOverPositiveAffine` §31.6 foam (`denominator ∈ [159.9312, 160.7561] > 0`) emits exact rational intervals (`w_cap ∈ [0.0933090, 0.0937903]`, `w_core ∈ [0.0746472, 0.0844113]`) with `EnclosureReceipt`s; nonlinear fixtures route to sound interval B&B covering `[0, 1/4]` and `[0.5, 9/16]` with monotone gap contraction (`n = 256: [0, 129/512]`).
  - (iii) Vertex/LP executes iff `ExpressionClassCertificate::AffineOverPositiveAffine` + `PositiveLowerBoundProof` (`denom_lb > 0`); nonlinear maps require validated enclosure covering true interior extrema with declared residual gap; any uncertified vertex solve or `denom_lb ≤ 0` refuses `FCHEM-DATA-COMPOSITION-ENCLOSURE`.
- **G-DATA-99 (ED-07; §34.7, BD-560):**
  - (i) Palle `E = 3 ν_e R T` validated against its own ν_e (`Tautology`) or a model fitted to the validation target (`TrainTestLeakage`) scored as independent refuses `FCHEM-DATA-CIRCULAR-TARGET`; `PD-441` (set-intersection-only audit refusing legitimate shared-`T` validation) fails the positive shared-`T` arm.
  - (ii) Valid physical model + validation target sharing measured `T = 400 ± 2 K` passes `TargetAudit` and computes exact §6.7 single-counted covariance residual SD (`0.20000 MPa` matching slope, `0.24993 MPa` opposite slope); `FittedParameter` / `LatentStateInference` targets score through §10.2 `ScoringTarget`.
  - (iii) Directed dependency-graph audit refuses iff cycle/derivation tautology or target leakage exists; shared exogenous inputs pass with exact §6.7 covariance propagation.
- **G-PROT-03 (ED-08; §23.1, §23.3, BD-086, BD-191):**
  - (i) `PD-442` (mandatory `Kernel` schema rejection or dummy-kernel requirement on measured-only cards `PROT-SPEC-01`, `PROT-SURF-01`, `PROT-DSC-04`, `PROT-AGE-06`), or a virtual run invoked without an admitted `ExecutionBinding` returning a numeric value instead of refusing `FCHEM-PROT-NO-PHYSICS` / `FCHEM-PROT-KERNEL-CLOSED`, or an `ExecutionBinding` edit changing `ProtocolId`: fails.
  - (ii) Measured-only cards pass `protocol.check` with zero `ExecutionBinding`s; virtual cards run through external catalogue bindings; adding/swapping an `ExecutionBinding` leaves `ProtocolId` and prior physical observation identities byte-identical.
  - (iii) Exact schema acceptance with zero bindings on measured-only cards, exact refusal codes on unbound virtual runs, exact `ProtocolId` equality across binding additions/swaps.
- **G-DATA-12 (ED-09; §36.2, BD-128):**
  - (i) `PD-443` (Prony fitter claiming unrestricted point-parameter recovery on off-grid, duplicate-`τ`, or limited-band `[0.1, 100] rad/s` spectra), negative Prony weights, or two-Tg/non-superposable input: fails / refuses.
  - (ii) On-grid well-conditioned spectrum recovers exact `[1.0, 1.0, 2.0, 1.5]`; off-grid `τ* ≈ 1.33352 s` on 4-modes/decade grid matches `E'` within `1.55%` rel and `E''` within `0.0261 MPa` abs without demanding off-grid `τ` equality; duplicate `τ = 1 s` passes summed-weight (`3.0`) and response invariance (`≤ 4.44e-16`); limited-band DMA returns `IdentifiedResult` (§26.6) exposing `E(20,000 s)` ambiguity (`1.50000` vs `1.06767 MPa`).
  - (iii) Four separate fixture classes with class-matched pass predicates (point recovery only on identifiable on-grid fixtures; response/functional invariance on off-grid/duplicate fixtures; `IdentifiedResult` on limited-band extrapolation).
- **G-ID-90 (ED-13, ED-14; §30.7, §30.8, BD-552):**
  - (i) `PD-444` (reusing old `EquivalenceClassId` across normalizer version bump `v1 -> v2` or carrying pre-split authority across `EquivalenceMapping::Split`); `PD-445` (transporting molar mass or merging physical evidence across `ParentStructureRetrieval` between acetic acid `60.052` and sodium acetate `82.034 g/mol`): fails / refuses `FCHEM-ID-EQUIVALENCE-TRANSPORT`.
  - (ii) Version bump mints distinct versioned `EquivalenceClassId` (`686007b8... != 641f96dd...`) linked via signed `EquivalenceMapping::{OneToOne, Split, Merge, Unresolved}`; `FormulationConceptId` links recipe revisions while old receipts verify against original bytes; `ParentStructureRetrieval` retrieves both acid and salt while keeping distinct species and refusing unconditional transport.
  - (iii) Exact hash inequality across version bumps, exact signed mapping variant checks, zero authority transfer across `Split`, exact `FCHEM-ID-EQUIVALENCE-TRANSPORT` refusal on retrieval-only transport/merge.
- **G-DATA-93 (ED-15; §33.7, BD-550):**
  - (i) `PD-446` (manufacturing noncommercial compute/validate grants from `RightsBasis::Unknown`), an expired `ProvisionalGrant` still admitting a request, an NC record served commercially, or payload bytes leaked to CI logs: fails / refuses `FCHEM-DATA-RIGHTS-PURPOSE` (and fires `KILL-DATA-90` on live breach).
  - (ii) `RightsBasis::Unknown` yields empty grants; an explicit signed unexpired `ProvisionalGrant` admits only its declared purpose/scope until expiry and denies deterministically after expiry; a verified release-specific 17 U.S.C. §105 NIST release receives its documented grants directly.
  - (iii) Exact grant-set equality (`∅` for `Unknown` and expired provisional grants; meet of input grants on derived artefacts; exact refusal outside covered purposes).
- **G-GYM-09 (ED-16; §27.3, §34.6, BD-157):**
  - (i) `PD-447` (rejecting a valid custodian-precommitted raw `BlindedArchive` solely for lacking a prospective lab-sheet receipt), pre-seal acquisition/access, altered cohort/digest, exposed public benchmark claiming blind novelty (`FCHEM-CLM-EXPOSED-BENCHMARK`), or retrospective cohort lacking §9.6 design claiming DUR4: fails / refuses.
  - (ii) Honest witnessed sequences admit end-to-end under test-only policy fingerprint in both `Prospective` and `BlindedArchive` modes; `BlindedArchive` admits with zero wet-lab spend labelled *blind-scored against an archive* (never *prospective*).
  - (iii) Exact mode-specific admission and label checks in both refusal and positive arms.
- **G-GYM-530 (ED-23; §24.3, §26.5):**
  - (i) `PD-448` (counting extracted residue/extract descendants as independent replicates of parent specimen), offering residue as fresh specimen without refusing `FCHEM-ID-HISTORY-MISMATCH`, unclosed mass balance, or `MaterialFlowEffect::Consumed` (TGA) emitting descendants: fails.
  - (ii) `10.000 g` parent → `9.420 g` residue + `0.550 g` extract + `0.030 g` registered loss closes exactly, routes residue to DMA and extract to IR lowering specimen/assay cost per decision bit vs fresh-only scheduling, inherits parent `DependenceGroupId`, and `Consumed` yields zero descendants.
  - (iii) Exact mass-closure tolerance, exact `DependenceGroupId` inheritance and refusal codes, and strict positive cost-per-bit gain over fresh-only baseline on planted sequential campaigns.
- **G-GYM-531 (ED-24; §8.4, §23.1, §26.5):**
  - (i) `PD-449` (always-calibrate mutant selecting calibration on the no-drift control `P(H_lag) = 0.001` where max net VOI `≤ -3.90 < 0`), material-only VOI repeating the uninformative 10 K/min scan (net VOI `-5.0`), calibration double-counting in §6.7, or calibration relaxing product acceptance: fails.
  - (ii) Joint planner reproduces exact DSC net VOIs (`-5.0` repeat, `+46.0000` ref standard, `+43.9968` 2 K/min scan), selects ref standard on confounded campaign, skips calibration on no-drift control, and updates §6.7 graph without double-counting.
  - (iii) Exact VOI ordering and values within tolerance, strict no-calibration on negative control, and net loss+cost reduction over material-only VOI + fixed-interval calibration.
- **G-GYM-532 (X06; §29.7, §28A.1):**
  - (i) Stale-grant mutant keeping `D_1` or `D_2` granted after signed `S_cal` revocation, or full-rerun mutant touching independent `D_3` or mutating historical snapshots: fails.
  - (ii) Signed §7.3 revocation of `S_cal` withdraws exact closure `{D_1, D_2}` (zero stale grants; integrity passing, coverage reduced by 2), leaves `D_3` 100% reused and historical snapshots immutable, and selects shared recalibration (`4.0`) over per-decision (`20.0`) and full rerun (`30.0`).
  - (iii) Exact withdrawn closure equality, 0 stale grants, 100% unaffected-branch reuse, immutable snapshot digest equality, and strict recovery-cost reduction below per-decision requalification.
- **G-GYM-533 (X08; §29.7, §37.6):**
  - (i) Mutant extension attempting to mint `Color::Validated` or edit/bypass `fchem-admit`, embedding `RightsBasis::Unknown` or quarantined bytes, bypassing §47.6's installed trust root, or failing clean-host offline replay: refuses / fails.
  - (ii) Independent clean-host offline replay from redistributable replay capsule succeeds; bounded `fchem.contribution.v1` package qualifies via §47.6 trust root and §33.7 rights checks resolving blocked decision without editing core admission; third-domain swelling-network-with-transport-and-contact extension passes without flagship-specific Rust.
  - (iii) Exact offline replay digest match, exact isolation/rights/trust-root refusal arms, zero diff in `fchem-admit`, and passing third-domain test.

## 4. Residue sweeps

Two full-plan Python regex sweeps ran over all 16,640 lines of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (covering Part 0/I, body, §50–§56, and Appendices A–K). Five residual contradictions caught by the sweep were fixed in place.

| Item | Pattern(s) run | Hits | Outcome & fixes applied during sweep |
|---|---|---|---|
| ED-01 | `vertex extreme\|vertex-only\|linear-fractional\|quasiconvex\|AffineOverPositiveAffine\|COMPOSITION-ENCLOSURE`; `extreme[- ]point\|polytope\|convex hull.*composition\|vertex.*interval` | 16 + 9 | All §31.7/§31.8/§29.6/§50.1/§56.4/App. J/K hits consistent; §13.4/BD-562 `MwdAmbiguitySet` extreme-point hits are unrelated (moment bounds). Zero uncertified vertex claims remain. |
| ED-07 | `shares? (the )?provider.?s (measurement )?equation or inputs\|TargetAudit\|CIRCULAR-TARGET` | 13 + 4 | Zero stale "equation or inputs" set-intersection text remains; all 13 hits reflect directed dependency-graph `TargetAudit` (`Tautology`, `TrainTestLeakage`, permitted shared exogenous inputs). |
| ED-08 | `family:\s*Kernel\|mandatory.*Kernel\|ProtocolCard.*kernel\|virtual-test procedure as data\|ExecutionBinding\|no kernel` | 17 + 11 | Zero `family: Kernel` or mandatory-kernel hits remain; App. A, §23, §29.6, §50.2, BD-086, BD-191 all reflect optional external `ExecutionBinding`s. |
| ED-09 | `recover(s\|ed)? E_i.*τ_i\|Prony.*identifi\|G-DATA-12\|Prony.*E_i` | 11 + 10 | All `G-DATA-12`, §36.2, §50.1 and BD-128 hits reflect the four identifiable fixture classes. |
| ED-13 & ED-14 | `EquivalenceClassId\|EquivalenceMapping\|FormulationConceptId\|EquivalencePurpose\|EQUIVALENCE-TRANSPORT\|salt[- ]strip\|tautomer` | 13 + 16 + 16 | All §13.3, §29.6, §30.2, §30.7, §30.8, §50.1, BD-552, App. J/K hits consistent; no cross-version hash reuse or retrieval-as-transport wording remains. |
| ED-15 | `non-?commercial.*(compute\|validate)\|RightsBasis::Unknown\|ProvisionalGrant\|OPEN-DATA-90\|NIST SRD` | 25 + 19 | **Fixed:** §54.13 `OPEN-OWN-13` default column still said `(f) non-commercial compute and validate only`; updated to fail-closed deny until release-specific basis or signed expiring `ProvisionalGrant`. All remaining hits consistent. |
| ED-16 | `only route to .?(Validated\|ER-V\|validated)\|only source of in-regime\|without a lab\|Estimated ceiling\|BlindedArchive` | 16 + 37 | **Fixed:** §1.6, §34.5 (`OPEN-OWN-06`), §40.0, §7.7, §27 table, App. C.2 #4, App. D #11/#23 updated so `Validated`/ER-V explicitly allows qualified custodian-held `BlindedArchive` cohorts beside prospective lab acquisition. Remaining "no lab" hits are specific to the month-3 D-003 PU-series/lab branch or `OPEN-OWN-06` wet-lab spend defaults (consistent). |
| ED-23 | `Destructive.*ends (it\|lineage)\|MaterialFlowEffect\|ProtocolEligibility\|DestructiveAssayWithDescendants\|consumes? (its )?specimen` | 10 + 14 | **Fixed:** §22.2 `ObservationShape` comment (`destructive runs end the lineage`) updated to note fresh eligibility ends and `MaterialFlowEffect` descendants may be emitted (§24.3; ED-23). §26.5/§27.4/G-GYM-81 single-specimen tensile-before-DMA ordering remains valid (fresh-state eligibility ends). |
| ED-24 | `InstrumentCalibrationState\|CalibrationActionKind\|CalibrationStandardOrBlank` | 15 | All hits consistent across §8.4, §23.1, §26.5, §27.4, §50.2, §51.1, §56.6, App. K. |
| X06 | `explain --stale\|explain --options\|explain --recover\|G-GYM-532` | 14 | All hits consistent across §2, §28A.1, §29.2, §29.7, §50.2, §51.1, §56.6, App. J/K. |
| X08 | `fchem\.contribution\.v1\|G-GYM-533\|whole-store recovery archive` | 18 | All hits consistent across §2, §28A.3, §29.7, §37.6, §50.2, §51.1, §54.6, §56.6, App. J/K. |
| K-GOV Rule 7 guard | `exact evaluation of an empirical law` | 1 | Only K-GOV's single owning line in §48.12 (L11296); K-DATA cited §48.12/§49.4 without restating it. |

## 5. Counts affected (not edited in plan; for consolidator)

| Count / register | Plan heading (HEAD) | K-DATA delta | K-DATA IDs added |
|---|---|---|---|
| App. K `### BET — Bets (35)` | 35 | `+4` | `BET-530`, `BET-531`, `BET-532`, `BET-533` |
| App. K `### G — Gates (252, ...)` & §50.2 | 252 | `+4` | `G-GYM-530`, `G-GYM-531`, `G-GYM-532`, `G-GYM-533` |
| App. K `### KILL — Kill criteria (72)` & §51.1 | 72 | `+4` | `KILL-GYM-530`, `KILL-GYM-531`, `KILL-GYM-532`, `KILL-GYM-533` |
| App. K `### PD — Planted defects (134)` | 134 | `+10` | `PD-440`…`PD-449` |
| App. K `### FCHEM — Refusal codes (FCHEM-*) (256)` | 256 | `+2` | `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-ID-EQUIVALENCE-TRANSPORT` |
| §29.6 complete register canonical codes ("79 ... and 139: 218") | 139 / 218 | `+2` | `+1` in `DATA` row (`-COMPOSITION-ENCLOSURE`), `+1` in `ID` row (`-EQUIVALENCE-TRANSPORT`) |
| `INV`, `OPEN`, `ADR`, `GF`, `UA`, `BD` (M0–M2 beads/edges) | — | `0` | Existing `INV-DATA-90/93/96`, `INV-ID-90`, `OPEN-DATA-90`, `ADR-090/093/095/099/115/119`, `BD-086/128/157/191/550/552/554/560` updated in place; beads `258`, edges `673` unchanged |

## 6. Cross-integrator notes

1. **K-STAT (`ED-10`, `X02`, `X05`).** Completed your wave-1 notes: §34.7 and §36.8 explicitly cross-reference §10.2's `ScoringTarget` / `ScoringTransform` for `FittedParameter` and `LatentStateInference` targets; `ED-23` (§24.3) and `ED-24` (§8.4, §23.1) cite your canonical §27.4 `ExperimentActionKind::{DestructiveAssayWithDescendants, CalibrationStandardOrBlank}` without redefining the enum; `ED-09` (§36.2) and `X06` (§29.7) cite your §26.6 `IdentifiedResult` and §27.4 contracts directly.
2. **K-ENG (`E08`, `E09`, `E20`).** Completed your wave-1 note: `X08` (§29.7, §37.6) keeps redistributable decision-level replay capsules explicitly distinct from E20's access-controlled whole-store recovery archives, and requires contributed executable extensions (`fchem.contribution.v1`) to qualify through §47.6's installed trust root (E08/E09) and §33.7's rights checks by citation.
3. **K-GOV (`R01`, `R02`, `R03`).** Honored Reconciliation Rules 1, 7 and 8: `ED-09` cites §48.12/§49.4 without restating the exact-evaluation sentence; `ED-01` supplies the `ExpressionClassCertificate` / sound nonlinear enclosure that §38.5's `InfeasibilityCertified` cites; `X06` (§29.7) propagates §7.3 / `INV-WEDGE-03` registered invalidation events using your integrity-vs-coverage vocabulary with no third status lattice.
4. **Consolidator.** Please reconcile the Appendix K heading counts, §29.6 canonical code count (`+2` from K-DATA), and Appendix K total count once all six integrators finish. Also note `check_plan_ids.py` showed zero undefined K-DATA IDs (`dup_in_K=0`), while K-SCI2's in-flight IDs (`BET-491`, `G-RUNG-491/492`, `GF-74..76`, `INV-RUNG-490/491`, `KILL-RUNG-492`, `PD-420..429`) were still being finalized concurrently at our check time.

## 7. Checks

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `dup_in_K=0`, `beads=258`, `edges=673`, `cycles=0`, `topo_order_violations=0`, zero undefined K-DATA IDs.
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `Projections: 75 of 75 OK`, `ALL OK` (exit 0).
- `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`: `entries=99`, `0` missing dispositions, `0` missing plan citations (exit 0).
- `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`: all 12 K-DATA items (`ED-01`, `ED-07`, `ED-08`, `ED-09`, `ED-13`, `ED-14`, `ED-15`, `ED-16`, `ED-23`, `ED-24`, `X06`, `X08`) verified with both owner-log dispositions and `(R6X review, <ID>)` plan citations (4–15 citations each).
- `git diff --check`: clean (zero whitespace/conflict errors).

PASS R6X K-DATA DONE

## Final re-verification (by proxy)

Re-verified on 2026-11-28 by a Claude Code proxy, because K-DATA's own agent was at its usage quota. The check
was read-only. It compared the working plan with `planning/reviews/snapshots/PLAN_R6.md`, which is byte-identical to
`70e50de:COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, and with `git diff 70e50de`. Every region named in §1 was read
in the diff: §1.6, §2, §7.5, §7.7, §8.4, §13.3, §22.2, §23 header, §23.1, §23.3, §24.3, §26.5, §27 table, §27.3,
§28A.1 (A01, A07), §28A.3, §29.2, §29.6 (PROT, DATA, ID rows), §29.7 items 2, 4 and 5, §30.2, §30.7, §30.8, §31.7,
§31.8, §33.7, §34 header, §34.5, §34.6, §34.7, §35.4, §36.2, §36 `G-DATA-12`, §36.8, §37.6, §40.0, §50.1, §50.2,
§51.1, §51.2, §53.1, §53.2, §54.6, §54.13, §56.3–§56.6 (BD-086, -128, -157, -191, -550, -552, -554, -560 and the two
§56.6 rows), App. A, App. C.2 #4, App. D #11 and #23, App. J (ADR-090, -093, -095, -099, -115, -119) and App. K.
Scripts: `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/f806f89d-95c5-4be7-865c-4f814cf8b6a3/scratchpad/present.py`
and `.../absent.py` in the same folder.

- **Edits checked: 142 new-text checks and 76 replaced-text checks across all 12 items.**
  - 112 distinctive new-text anchors, one or more per edit site above. Each is absent from PLAN_R6. 111 occur
    exactly once in the plan. The 112th, ED-15's "`RightsBasis::Unknown` defaults to empty grants ..." phrase, occurs
    three times by design, in §50.1 `G-DATA-93†`, `BD-550` and `ADR-093`; it is not a duplicated edit.
  - 30 App. K rows, each present exactly once with K-DATA content: `BET-530..533`, `G-GYM-530..533`,
    `KILL-GYM-530..533`, `PD-440..449`, `INV-DATA-90`, `INV-DATA-93`, `INV-DATA-96`, `INV-ID-90`,
    `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-ID-EQUIVALENCE-TRANSPORT`, `FCHEM-DATA-CIRCULAR-TARGET` and
    `FCHEM-PROT-NO-PHYSICS`.
  - 76 replaced R6 strings, each present in PLAN_R6 and absent from the plan. Examples: `pub family: Kernel,`, the
    linear-fractional vertex rule, the "equation or inputs" circularity rule, "(f) non-commercial compute and validate
    only", "### 34.6 The Estimated ceiling without a lab" and "destructive runs end the lineage".
- **Reapplied: none (0).** No K-DATA edit was missing or partly overwritten. Concurrent edits by other integrators
  near K-DATA's regions (§26.5, §29.6, §29.7, §50.2, §51.2, §56.4–§56.6, App. J) leave K-DATA's text intact.
- **Checks rerun:**
  - `check_plan_ids.py`: `dup_in_K=0`, `beads=258`, `edges=673`, `cycles=0`, `topo_order_violations=0`. The 21
    undefined IDs are the same known provenance set that PLAN_R6 reports.
  - `check_beads_dag.py`: `ALL OK`, exit 0.
  - `r6x_coverage.py`: `items=80`, all six owner logs present, 0 missing dispositions, 0 missing plan citations,
    exit 0.
  - `git diff --check`: clean.
- **Note for the consolidator (not changed here).** The §26.5 prose line beginning "answers to the same physics and
  evidence contracts. A destructive assay removes its specimen's fresh-state eligibility from `SpecimenInventory`, so"
  runs past the ~118-character wrap. This is a style issue only, and it is left for consolidation.

PASS R6X K-DATA REVERIFIED
