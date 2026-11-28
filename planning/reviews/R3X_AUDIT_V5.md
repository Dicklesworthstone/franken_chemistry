# R3X audit V5: D01–D14 and Part VII (data leads)

Auditor V5. Scope: entries D01–D14 and Part VII of `R3X_deep_review_external.md`, as integrated by I-D
(`R3X_I-D_INTEGRATION.md`), plus the extension of R4-cc_4-05 to every place that defines what `data/chemdb` may hold.

- **Plan read:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 14,476 lines. It is byte-identical to
  `planning/reviews/snapshots/PLAN_R3.md` (checked with `cmp`). Line numbers below refer to it.
- **FrankenSim:** read-only with `git show 93cb0d8678:<path>`. Full hash 93cb0d8678d2dcfe5db39238bd9127cdaa588a76.
  This is the revision the plan's FACT labels in this area cite (5474, 5846, 5906). The lock row at 7852 is a
  placeholder, not a pin.
- **Scripts:** in `$TMPDIR/V5/`.
  - `d10.py` recomputes §31.5 and §31.6 in exact rationals at EW 9.0075 and 9.008.
  - `uniq.py` checks that every "exact old text" below occurs exactly once in the plan. A final pass parsed all 50
    "Exact old" blocks in this file and found each exactly once in the plan.
- **New IDs:** proposed only from the V5 block. INV-DATA-160 and INV-DATA-161, L17–L22 and the names `data/inferred/`,
  `Inferred`, `LabAcquisition`, `ReportedEvent` and `EvaluatedReference` were each grepped and are unused. BD-160…169
  are already taken, so no bead is minted; existing beads are amended instead.

## 1. Verdict table

| Entry | Verdict | Where it landed | Acceptance test(s) | Findings |
|---|---|---|---|---|
| D01 Commanded vs realized composition | FULLY REFLECTED | §31.1 (`ExactRecipe` alias, `derived` limited to commanded bases, 5527–5530); §31.2; §31.6 DESIGN and DERIVATION; §31.7; §31.8; §30.2; INV-DATA-90; ADR-090; `FCHEM-DATA-MARGINAL-COMPOSITION` | G-DATA-90 (M1, BD-554); G-DATA-15 | — |
| D02 Measurement-event de-duplication | RESIDUE | §30.9; §30.2; §33.5; §34.4; INV-DATA-91; ADR-091 | G-DATA-91 (M1, BD-555); BD-122 | 07 |
| D03 Composite object, droppable sidecars | FULLY REFLECTED | §32.6–§32.8 (seal tuple 5292, 5969); §32.11; INV-DATA-92; OPEN-DATA-91; ADR-092 | G-DATA-92 (M1, BD-556) | 11 (Low) |
| D04 Purpose rights; NC never commercial | FULLY REFLECTED | §33.2, §33.3, §33.6 checks 9–10, §33.7; INV-DATA-93; OPEN-DATA-90 (month 1); KILL-DATA-90; ADR-093 | G-DATA-93 (M0, BD-550) | — |
| D05 Portable evidence bundle | FULLY REFLECTED | §0.6; ADR-098 | G-DATA-94 (M0, BD-553) | 13 (Low) |
| D06 Novelty vs AiiDA / OpenFF Evaluator | RESIDUE | §1.2 body (373–377); §1.4 body (455–456); App. I.4 feature matrix (12848–12878) | G-CLM-90 (M3) | 08 |
| D07 Four identities | SUBOPTIMAL | §30.8; §13.3; INV-ID-90; ADR-095 | G-ID-90 (M0, BD-552) | 09 |
| D08 MWD ambiguity sets | FULLY REFLECTED | §13.4, §13.5; INV-ID-91; ADR-096 | G-ID-91 (M2, BD-562) | — |
| D09 Analytical-record interop | FULLY REFLECTED | §35.5, §35.2; INV-DATA-97; OPEN-DATA-93; ADR-097 | G-DATA-96 (M2, BD-558) | — |
| D10 Small inconsistencies (applied with correction) | FULLY REFLECTED; the correction is right | §31.2 (5547–5549); §31.5; §31.6 and DERIVATION (5696–5699); §15.1 (2661); glossary (11931); E.20 (12411); §34.3 (6276); E.23 | G-DATA-15 | 12 (Low) |
| D11 Transformation roles | RESIDUE (High) | §6.0 rule 5; §30.2; §32.4; §32.7 item 4; §32.8 NL-05; §36.6; §36.8; INV-DATA-94; ADR-094; `FCHEM-DATA-ROLE-DESTINATION` | G-DATA-02 (amended); G-DATA-97 (M1, BD-557) | 01, 02, 03, 04, 06, 10; extends R4-cc_4-05 |
| D12 Isotope-conditional molar mass | FULLY REFLECTED | §13.1, §13.5; §6.8 row 1 (1165); §7.1 K-VER (1230–1240); GR-7; INV-ID-92 | G-ID-92 (M0, BD-551) | — |
| D13 Spread is not uncertainty | FULLY REFLECTED | §34.7; §8.4; §34.3; INV-DATA-95; ADR-099 | G-DATA-98 (M1, BD-559) | 14 (Low) |
| D14 Measurement-model audit of targets | RESIDUE | §34.7; §36.8; INV-DATA-96; ADR-099 | G-DATA-99 (month-2 audit; M1 code, BD-560) | 05, 03 |
| Part VII Acquisition leads | FULLY REFLECTED | §34.8; §34.1 decision row (6244); §34 month 1–2 rows (6252–6253); OPEN-DATA-40 | G-DATA-95 (months 1–2, BD-561) | — |

**Counts.** 10 FULLY REFLECTED (D01, D03, D04, D05, D08, D09, D10, D12, D13, Part VII); 4 RESIDUE (D02, D06, D11,
D14); 1 SUBOPTIMAL (D07); 0 GAP; 0 WRONG. Findings: 2 High, 7 Medium, 5 Low.

### Clean entries, one line each

- **D01:** clean. `ExactSimplex` appears only on commanded bases. `final-after-co2` is a `RealizedComposition` basis
  (5528, 5568). No independent marginal post-CO₂ intervals survive (5691–5692, 5724–5726). GF-43's 8.3–9.4 K stays
  consistent with the joint bounds (8.29–9.38 K recomputed).
- **D04:** clean. "Consumed in-process" never licenses commercial use (6119, 6215, 6072, 6184, ADR-093).
- **D08:** clean. `MwdAmbiguitySet` is typed, and parametric families enter only as named assumptions.
- **D09:** clean. Headings never establish comparability, and conventions are declared.
- **D12:** clean. Every `Verified` molar mass is conditional on the pinned table and its normal-material predicate
  (1165, 1238, 2443–2445, 2524, INV-ID-92).
- **Part VII:** clean. No lead counts as corpus. Each lead counts only after its eligibility report passes (6244,
  G-DATA-95), and the four Palle films form one dependence group.

### Correction checks

- **D10, water equivalent weight. The correction is right.**
  - 18.015/2 = 9.0075 exactly. Each of the four §31.6 intermediates is unchanged at its printed six decimals:
    - water eq 1.8/9.0075 = 0.1998335 → 0.199833;
    - Σ active H 0.3748701 → 0.374870;
    - capsule bounds 15/159.9312 and 15/160.7561 → 0.0938 and 0.0933;
    - core bounds 0.0746472–0.0844113.
  - pMDI is 45.7284747 pphp, and the CO₂ interval is 3.5723526–4.3972356 pphp.
  - At 9.008 the values are 0.1998224, 0.3748591, 45.7271216, 3.5721330 and 0.0746478–0.0844120. These match the
    DERIVATION at 5696–5699.
  - §31.5 coating also checks: 0.06/9.0075 = 0.006661, 41.53 g, 40.18 g, true index 101.6 and 2.89:1. So do E.20
    (61.60 pphp) and the constants from the stated atomic weights: M(H₂O) 18.015, M(CO₂) 44.009, M(KOH) 56.105 and
    M(NCO) 42.017.
  - The only remaining 9.008 strings are labelled display rounding (2661, 5548, 5698, 12411).
- **D10, homologue count. Right.** C14–C25 is 12 homologues, and 12 + 8 + 5 = 25 keeps MVC-0 at ≥ 25 substances
  (6276). One stale summary remains (finding 12).
- **D11, Prony relabel. Right.** A Prony spectrum is a `ConstitutiveFit` (calibrated model), not measured-derived
  (6532, 6653), which is the review's intent ("a fitted Prony spectrum is a calibrated constitutive model").
- **FrankenSim type claims at `93cb0d8678`. All four FACTs verified.**
  - `ConstitutiveModelCard` (`cards.rs:71`) has `parameters: BTreeMap<String, LawParameter>`, where `LawParameter` is
    `{value, dims}` only. There is no uncertainty field.
  - `JointStatistics` (`pack.rs:281`) carries packed covariance and optional correlation per observation.
  - `ObservationId(dataset.content_hash())` (`lib.rs:1274`) hashes specimen, method, artifact, caveats, source,
    licence and the optional artifact (`lib.rs:799`). It is therefore record identity.
  - `constitutive-v1` admits only `model`, `parameter` and `validity` records (`constitutive.rs:143` refuses others).
  - The manifest parser refuses `unknown_manifest_record` (`matdb_pack.rs:1275`).
  - `Provenance` has `source`, `license` (empty refuses) and `artifact` only. There is no origin or role field, which
    is relevant to finding 03's upstream column.
- **Review math and Part VIII checks in this area are intact:**
  - butanediol [90.11486, 90.12704];
  - ν_e = 10⁷/(3 R · 400) = 1,002.27 mol/m³;
  - 59 zero failures 0.0495076, 58 zero failures 0.0503393, and one failure first reaching ≤ 0.05 at n = 93;
  - 14/14 lower bound 0.807364; sign-test tail 1/16; 0.8¹⁰ = 0.107374.

## 2. Findings

### R3XA-V5-01 | High | D11 | §22.4 line 3912; BD-053 line 11429

**Problem.** The R2 ancestry ban that D11 replaced survives in the atom section and in the M0 bead that builds the
lint: "A chemdb record whose provenance resolves to a `RunReceipt` is refused". That conflicts with several places:

- Every §36 analysis is a gym study with a receipt (INV-DATA-12).
- `ClaimOrigin::Calibrated` itself carries `run: RunReceiptRef` (966).
- §6.0 rule 5 (928–930), §32.7 item 4 (5948–5949), NL-05 (5984), INV-DATA-94 (6018) and G-DATA-02 (6015, 9964) all
  say a receipt is not by itself a refusal.

BD-053 is the M0 bead, and G-WEDGE-00 row 6 (6849) needs A-9 green at M0. BD-557, which amends G-DATA-02, is M1 and
depends on BD-053. An implementer who follows BD-053's Done-when therefore ships the broad ban at M0, and it refuses
every DSC latent heat and every `data/chemdb/models/` card. I-D's D11 section list does not mention §22.4 or BD-053.
R4-cc_4-05 did not cover these lines.

**Exact old (3912–3914):**
```text
**DESIGN.** `RunReceipt` is never a data source. A chemdb record whose provenance resolves to a `RunReceipt` is refused
(NL-05; A-9 → G-DATA-02). Computed transient packs carry a sidecar and are refused as observations, holdout data or
positive endpoints (NL-08).
```
**Exact new:**
```text
**DESIGN.** A `RunReceipt` is never a physical root. A chemdb record whose provenance chain is rooted in a
`RunReceipt`, a virtual specimen or a Shadow world, or carries a latent-state or forward-prediction step, is refused
(NL-05; A-9 → G-DATA-02). A fit or extraction receipt on a chain that reaches an authenticated root is not by
itself a refusal (§6.0 rule 5; §32.7 item 4; INV-DATA-94; R3X review, D11). Computed transient packs carry a sidecar
and are refused as observations, holdout data or positive endpoints (NL-08).
```
**Exact old (11429, inside BD-053's Done-when):**
```text
G-DATA-02 (A-9: a chemdb claim resolving to a `RunReceipt` fails) both ways
```
**Exact new:**
```text
G-DATA-02 (A-9: a chemdb claim whose chain is rooted in a `RunReceipt`, virtual specimen or Shadow world fails, and a run or fit receipt on an acquisition-rooted chain is not by itself a refusal; BD-557 adds the role arms at M1) both ways
```

### R3XA-V5-02 | High | D11 (with D02, D14) | §36.8 line 6662; INV-DATA-11 line 6465; §32.7 line 5944; §32.4 line 5831; §34.7 line 6358; G-DATA-02 lines 6015, 9964; App. K 13109

**Problem.** This extends R4-cc_4-05's scope ("every place that defines what `data/chemdb` may hold"). §32.4 (5831)
and NL-05 (1300, 5984) say chemdb holds measured *or reference* data, and MVC-0 needs a literature corpus:

- ≥ 25 pure substances, including n-octadecane (6276);
- T-FACTS NIST/ThermoML values;
- two-key-curated extractions (§34.4).

But the only root the plan defines for chemdb is a lab root:

- §36.8's root check (6662) requires "raw-payload hash, seal-bound `SpecimenRef`".
- INV-DATA-11 (6465, App. K 13109) requires the same of every observation.
- §32.7 item 4 (5944–5945) requires an "authenticated physical acquisition root".

A literature or evaluated-reference value has none of these. Read literally, `place(Chemdb)` refuses the whole MVC-0
corpus and the J0-touch real-anchor card (7189). An implementer will either block the M0/month-6 data path or write
an ad hoc bypass. A bypass is the laundering route D14 closes: a handbook table with no traced event, counted as
measured.

D02 already supplies the identities for a typed root: `SourceWorkId`, `PhysicalMeasurementEventId` and the two-key
`ExtractionOccurrenceId`. §34.6 already caps literature at ER-E1. The fix below names the three root kinds and leaves
untraced compilations rootless (`SecondaryCompilation`). Apply it together with R4-cc_4-05's NL-05 rewrite, reading
its "authenticated acquisition root" as the typed root defined here.

**Exact old (6662–6664):**
```text
- **Root check.** The chain must reach an authenticated `Acquisition` root (raw-payload hash, seal-bound `SpecimenRef`,
  §35); a chain rooted in a `RunReceipt`, a virtual specimen or a `SHADOW` world can never reach `data/chemdb`,
  whatever roles its later steps claim (NL-05, NL-09).
```
**Exact new:**
```text
- **Root check.** The chain must reach an authenticated root of one of three kinds (R3X review, D11, D02):
  `LabAcquisition` (raw-payload hash and seal-bound `SpecimenRef`, §35); `ReportedEvent` (a
  `PhysicalMeasurementEventId` in a pinned `SourceWorkId`, entered through a two-key `ExtractionOccurrenceId` with its
  locator and digitization bound, §30.9, §34.4); or `EvaluatedReference` (a pinned, critically evaluated value whose
  evaluation model and stated uncertainty are recorded, its primary events forming one `DependenceGroupId`). A
  handbook or review value with neither a traced event nor an evaluation model has no root: it stays
  `SecondaryCompilation` (§34.7) and refuses `FCHEM-DATA-ROLE-DESTINATION` at `place(Chemdb)`. A `ReportedEvent` or
  `EvaluatedReference` root caps its claims at ER-E1 (§34.6). A chain rooted in a `RunReceipt`, a virtual specimen or
  a `SHADOW` world can never reach `data/chemdb`, whatever roles its later steps claim (NL-05, NL-09).
```
**Exact old (6465):**
```text
| INV-DATA-11 | An observation enters chemdb only with a raw-payload hash, a seal-bound `SpecimenRef`, a `ProtocolId` and a calibration reference. |
```
**Exact new:**
```text
| INV-DATA-11 | A lab-ingested observation enters chemdb only with a raw-payload hash, a seal-bound `SpecimenRef`, a `ProtocolId` and a calibration reference; a literature or reference value enters only with a `ReportedEvent` or `EvaluatedReference` root (§36.8; R3X review, D11). |
```
**Exact old (13109, App. K; regenerate per ADR-117):**
```text
| INV-DATA-11 | An observation enters chemdb only with a raw-payload hash, a seal-bound SpecimenRef … | §35.2 |
```
**Exact new:**
```text
| INV-DATA-11 | A lab-ingested observation enters chemdb only with a raw-payload hash, a seal-bound SpecimenRef … | §35.2 |
```
**Exact old (5944–5945):**
```text
`Chemdb` admits a record only when every load-bearing `ProvenanceStep` chain reaches an
   authenticated physical acquisition root, every step on it
```
**Exact new:**
```text
`Chemdb` admits a record only when every load-bearing `ProvenanceStep` chain reaches an
   authenticated root (`LabAcquisition`, `ReportedEvent` or `EvaluatedReference`, §36.8), every step on it
```
**Exact old (5831, inside the `data/chemdb/` row):**
```text
acquisitions, instrument-corrected and measured-derived observations whose `ProvenanceStep` chain reaches a physical acquisition root and keeps its measurement model (§36.8) |
```
**Exact new:**
```text
acquisitions, instrument-corrected and measured-derived observations whose `ProvenanceStep` chain reaches an authenticated root (lab acquisition, reported event or evaluated reference) and keeps its measurement model (§36.8) |
```
**Exact old (6358):**
```text
| `SecondaryCompilation` | A handbook or review table | Nothing until traced to its primary events (§30.9) |
```
**Exact new:**
```text
| `SecondaryCompilation` | A handbook or review table with no traced primary event and no recorded evaluation model | Nothing until traced to its primary events (§30.9); a critically evaluated reference with its evaluation model and uncertainty is an `EvaluatedReference` root, classed `IndirectUnderModel{evaluation model}` (§36.8) |
```
**Exact old (6015, end of G-DATA-02 row):**
```text
the honest arm admits a measured-derived DSC latent heat whose chain holds a `FitReceipt`-backed extraction step | Same, with a renamed provenance string; a forward prediction relabelled `ObservableExtraction` |
```
**Exact new:**
```text
the honest arm admits a measured-derived DSC latent heat whose chain holds a `FitReceipt`-backed extraction step, and a second honest arm admits a two-key-curated literature n-octadecane T_m with a `ReportedEvent` root | Same, with a renamed provenance string; a forward prediction relabelled `ObservableExtraction`; a handbook value with no traced event or evaluation model offered to `Chemdb` |
```
**Exact old (9964, §50.1 G-DATA-02):**
```text
extraction step (§32.10; amended R3X review, D11) |
```
**Exact new:**
```text
extraction step and a two-key-curated literature T_m with a `ReportedEvent` root, and refuses a handbook value with no traced event or evaluation model (§32.10; amended R3X review, D11) |
```
**Insert after the INV-DATA-94 row (6018). Exact old:**
```text
| INV-DATA-94 | Destination eligibility derives from transformation role, physical root and rights (§32.7 item 4); the existence of a run or fit receipt in an ancestry is never by itself a refusal, and a forward prediction never enters an observation collection (§36.8) | — |
```
**Exact new** (this row and the new INV-DATA-161 row of finding 03; add both to App. K):
```text
| INV-DATA-94 | Destination eligibility derives from transformation role, physical root and rights (§32.7 item 4); the existence of a run or fit receipt in an ancestry is never by itself a refusal, and a forward prediction never enters an observation collection (§36.8) | — |
| INV-DATA-160 | Every `data/chemdb` record's chain reaches a typed root: `LabAcquisition`, `ReportedEvent` or `EvaluatedReference` (§36.8); a value with no root is `SecondaryCompilation` and never enters as an observation; literature and reference roots cap at ER-E1 (§34.6; R3X review, D11, D02) | — |
| INV-DATA-161 | A `LatentStateInference` record lives only in `data/inferred/` with its equation, inputs and shared `DependenceGroupId`; it is never an observation, never K-OBS input and never an independent validation target (§36.8, §34.7; R3X review, D11, D14) | — |
```

### R3XA-V5-03 | Medium | D11, D14 (extends R4-cc_4-05) | §36.8 line 6654; §32.4 line 5835; §32.7 lines 5928, 5950, 5965; G-DATA-97 6668; G-DATA-16 6016, 10004; BD-557 11569; ADR-094 12931

**Problem.** R4-cc_4-05 rightly removes `data/chemdb` as a destination for latent-state inferences. Its replacement,
`ledger/computed` with role bound, is not a durable, usable home, which D11 requires ("all authorized consumers need
a durable, usable destination"):

1. §32.4 defines `ledger/computed/` as "Computed transient packs … bound to a `RunReceipt`", "Run-scoped" (5835).
2. NL-08 refuses its contents "as observations, holdout data or positive endpoints" (1305, 5985). Yet G-DATA-99
   (6382, 10014) accepts the Palle ν_e "as a conditional check of a recipe-to-topology model", which is a target use,
   and BD-561 classes it `IndirectUnderModel`.
3. A source-reported ν_e was inferred by the paper's authors, so there is no `RunReceipt` to bind it to.
4. §36.8's origin column (Measured, Measured-derived, Calibrated model, Inferred, Computed) has no map onto the
   three-variant `ClaimOrigin` (963–966), so the K-OBS guard for inferences is prose only.

A sealed, role-bound `data/inferred/` partition solves all four without touching chemdb purity. The partition has
the same structure as `data/chemdb/models/`.

**Exact old (6654, last cell of the `LatentStateInference` row):**
```text
| `data/chemdb` with role bound, or `ledger/computed` |
```
**Exact new:**
```text
| `data/inferred/` with role bound (§32.4); never `data/chemdb` (NL-05) |
```
**Insert a §32.4 row before `ledger/computed/` (5835). Exact old:**
```text
| `ledger/computed/` | Computed transient packs (FSMODPK or constitutive-v1 bytes) bound to a `RunReceipt`, each with an `fchem.sidecar.v1` |
```
**Exact new:**
```text
| `data/inferred/` (new) | Role-bound `LatentStateInference` records: this plan's inferences from chemdb observations and source-reported indirect quantities (for example a ν_e a paper derived from E′), each with its equation, inputs, `TargetAudit` class `IndirectUnderModel` and the `DependenceGroupId` it shares with its inputs; never an observation, never an independent target (§34.7, §36.8; INV-DATA-161; R3X review, D11, D14) | `fchem-pack emit` after two-key curation, or from a §36 study | Yes, its own `CorpusSeal` partition | Not until an upstream role field exists (fs-matdb `Provenance` has none; OPEN-DATA-91) |
| `ledger/computed/` | Computed transient packs (FSMODPK or constitutive-v1 bytes) bound to a `RunReceipt`, each with an `fchem.sidecar.v1` |
```
**Exact old (5928):**
```text
pub enum Destination { Chemdb, ChemdbModels, LedgerComputed { run: Id<Run> },
```
**Exact new:**
```text
pub enum Destination { Chemdb, ChemdbModels, Inferred, LedgerComputed { run: Id<Run> },
```
**Exact old (5950–5951):**
```text
observations, with `origin = Calibrated` and `role = calibrated-model` bound in the seal; it never admits an
   observation. `LedgerComputed` needs a sidecar
```
**Exact new:**
```text
observations, with `origin = Calibrated` and `role = calibrated-model` bound in the seal; it never admits an
   observation. `Inferred` admits role-bound `LatentStateInference` records with their equation, inputs and shared
   `DependenceGroupId`; it never admits an observation, and its records validate only as `IndirectUnderModel`
   (§34.7). `LedgerComputed` needs a sidecar
```
**Exact old (5965–5966; rewrap the paragraph after applying):**
```text
`data/chemdb/models/` when its role is a calibrated constitutive card, and computed packs stay in `ledger/computed`
(D11);
```
**Exact new:**
```text
`data/chemdb/models/` when its role is a calibrated constitutive card, or to `data/inferred/` when it is a role-bound
latent-state inference, and computed packs stay in `ledger/computed` (D11);
```
**Insert after the §36.8 Uncertainty bullet (6660–6661). Exact old:**
```text
- **Uncertainty.** Each step propagates the uncertainty of its inputs through its model (§6.7), so a shared calibration
  is counted once along the whole chain.
```
**Exact new:**
```text
- **Uncertainty.** Each step propagates the uncertainty of its inputs through its model (§6.7), so a shared calibration
  is counted once along the whole chain.
- **Origin map.** The §6.3 `ClaimOrigin` stays three-valued: `Measured` for `Acquisition`, `InstrumentCorrection` and
  `ObservableExtraction` outputs (the last with its measurement model bound); `Calibrated` for a `ConstitutiveFit`
  card, its `run` the fit study's `RunReceipt`, its `rung` the fitter's method card and its `calibration_set` the
  input observations; `Computed` for a `ForwardPrediction` and for this plan's own `LatentStateInference`. A
  source-reported inference has no run: it keeps `Measured` origin on its reported event, with `role = latent-state`
  bound in the seal. K-OBS refuses any record whose chain carries a `LatentStateInference` step, whatever its origin
  (§7.1; INV-DATA-161; R3X review, D11, D14).
```
**Exact old (6668, inside G-DATA-97's pass condition):**
```text
the prediction only to `ledger/computed`; replaying the extraction yields the same measured-derived record |
```
**Exact new** (this adds the honest arm; R4-cc_4-05 already supplies the matching planted arm):
```text
the prediction only to `ledger/computed`, and a ν_e inferred from that E′ only to `data/inferred/` with its equation and shared `DependenceGroupId`; replaying the extraction yields the same measured-derived record |
```
**Exact old (6016):**
```text
| G-DATA-16 | Emit to every destination (`Chemdb`, `ChemdbModels`, `LedgerComputed`, `UpstreamStaging`); per-file BLAKE3 identical |
```
**Exact new:**
```text
| G-DATA-16 | Emit to every destination (`Chemdb`, `ChemdbModels`, `Inferred`, `LedgerComputed`, `UpstreamStaging`); per-file BLAKE3 identical |
```
**Exact old (10004):**
```text
| §32.10 | Emit to every destination (`Chemdb`, `ChemdbModels`, `LedgerComputed`, `UpstreamStaging`); per-file BLAKE3 identical |
```
**Exact new:**
```text
| §32.10 | Emit to every destination (`Chemdb`, `ChemdbModels`, `Inferred`, `LedgerComputed`, `UpstreamStaging`); per-file BLAKE3 identical |
```
**Exact old (11569, inside BD-557):**
```text
`data/chemdb/models/` partition with its own seal;
```
**Exact new:**
```text
`data/chemdb/models/` and `data/inferred/` partitions, each with its own seal;
```
**Exact old (12931, inside ADR-094):**
```text
calibrated cards live in `data/chemdb/models/` with their own seal partition (§32.7, §36.8; normative rule §6.0 rule 5)
```
**Exact new:**
```text
calibrated cards live in `data/chemdb/models/` and role-bound latent-state inferences in `data/inferred/`, each with its own seal partition (§32.7, §36.8; normative rule §6.0 rule 5)
```

### R3XA-V5-04 | Medium | D11 | lines 216, 718, 766, 3481, 8575; glossary 11942 (new entry), 163, 11973

**Problem.** Summaries still describe a fitted constitutive card as a "measured card" in `data/chemdb`.

- **766 (§4 NS-03 path).** It describes WLF shifts and a generalized Maxwell series "fitted" (764–765), then outputs
  a "measured `constitutive-v1` card in `data/chemdb`". §32.4, §36.6 (6603) and §36.8 send that card to
  `data/chemdb/models/`.
- **3481 (worker data path) and 216 (§0.5).** Both repeat "measured cards" from `data/chemdb`.
- **718 (NS-03).** The output is "Measured card".
- **8575 (repository tree).** It lists no `chemdb/models/` (and, with finding 03, no `data/inferred/`).
- **163 and 11973 (R∅).** R∅ needs the fitted Prony/WLF cards, yet these lines say "measured cards".

R4-cc_4-05 fixes only the "`data/chemdb` is measured or reference only" clause of 216. The phrase "measured card" has
21 uses, mostly meaning a card of observations, so a glossary definition is cheaper than editing them all. Only the
lines that name a fitted card or its location need text changes.

**Exact old (216–217):**
```text
Measured cards
  arrive through the lab kit and leave through a destination-agnostic emitter as candidate upstream PRs (OPEN-OWN-03).
```
**Exact new:**
```text
Measured
  observations, and the calibrated cards fitted from them (`data/chemdb/models/`), arrive through the lab kit and
  leave through a destination-agnostic emitter as candidate upstream PRs (OPEN-OWN-03).
```
**Exact old (766–767; rewrap 767 after applying):**
```text
measured `constitutive-v1` card in `data/chemdb` with observation rows, a band-limited validity domain and its
licence tier;
```
**Exact new:**
```text
calibrated `constitutive-v1` card (`ConstitutiveFit` role, §36.8) in `data/chemdb/models/` with its input observations
and `FitReceipt`, a band-limited validity domain and its licence tier;
```
**Exact old (3481):**
```text
sidecars; measured cards come from sealed `data/chemdb`.
```
**Exact new:**
```text
sidecars; measured observations come from sealed `data/chemdb`, and calibrated cards fitted from them from
  `data/chemdb/models/` (ADR-094).
```
**Exact old (718, NS-03 row):**
```text
| M1 fitters; M2 WLF/TTS | Measured card; Estimated (ER-E0) |
```
**Exact new:**
```text
| M1 fitters; M2 WLF/TTS | Calibrated card in `data/chemdb/models/`; Estimated (ER-E0) |
```
**Exact old (8575):**
```text
├── data/{chemdb,chemreg,journeys}/   sealed measured/reference packs (NL-05); structures; flagships as data
```
**Exact new:**
```text
├── data/{chemdb,inferred,chemreg,journeys}/   sealed measured/reference packs and chemdb/models/ calibrated cards
│                               (NL-05); role-bound inferences (§32.4); structures; flagships as data
```
**Exact old (163):**
```text
R∅ (measured cards through existing laws)
```
**Exact new:**
```text
R∅ (measured cards, and calibrated cards fitted only from them, through existing laws)
```
**Exact old (11973):**
```text
The data-only comparator: measured cards with existing continuum laws and no computed rung
```
**Exact new:**
```text
The data-only comparator: measured cards, and calibrated cards fitted only from them, with existing continuum laws and no computed rung
```
**Glossary: insert before the `MeasurementModel` row (11942). Exact old:**
```text
| **MeasurementModel** |
```
**Exact new:**
```text
| **Measured card** | A card whose rows are observations (measured, instrument-corrected or measured-derived; §36.8), stored in `data/chemdb`. A Prony, WLF, GAB or other card fitted from such observations is a calibrated card (`ConstitutiveFit`) in `data/chemdb/models/`, never a measured card; "measured master curve" names the shifted observations, while its WLF pair and Prony series are calibrated cards (R3X review, D11). |
| **MeasurementModel** |
```

### R3XA-V5-05 | Medium | D14 | lines 1457, 5362, 11888

**Problem.** This is residue of "DMA-inferred crosslink density as independent truth". The key table, the
method-keyed property table and the glossary all call `crosslink_density_effective` "observed or predicted". ν_e is
never observed directly. It is inferred under a model (E′ = 3 ν_e R T, or Flory–Rehner swelling), and §34.7 classes
it `IndirectUnderModel` (6356), §36.8 makes it a `LatentStateInference` (6654), and G-DATA-99 refuses it as a circular
target. "Observed" invites the very independent-observation reading D14 removes.

**Exact old (1457):**
```text
| Observed or predicted state, never an action (DR-X1-6) |
```
**Exact new:**
```text
| Observed, inferred under a declared model, or predicted; never an action (DR-X1-6). A ν_e derived from E′ or from swelling is `IndirectUnderModel`, never an independent observation of network density (§34.7; R3X review, D14) |
```
**Exact old (5362):**
```text
Observed or predicted, never an action. `sol_fraction` is the chemical quantity;
```
**Exact new:**
```text
Observed, inferred under a declared model or predicted, never an action; a `crosslink_density_effective` that a source derives from E′ (E′ = 3 ν_e R T) or from swelling is `IndirectUnderModel` with its equation as the `method` axis, never an independent observation (§34.7; R3X review, D14). `sol_fraction` is the chemical quantity;
```
**Exact old (11888):**
```text
`crosslink_density_effective` is observed or predicted, never an action (DR-X1-6). |
```
**Exact new:**
```text
`crosslink_density_effective` is observed, inferred under a declared model (`IndirectUnderModel`, §34.7) or predicted, never an action (DR-X1-6; R3X review, D14). |
```

### R3XA-V5-06 | Medium | D11 | BD-127 line 11570

**Problem.** BD-127's Done-when tests "all three destinations". §32.7 defines four (5928–5929), and G-DATA-16 already
lists four at 6016 and 10004. An emitter built to the bead skips `ChemdbModels`, which is the destination D11 added.
BD-127 also does not depend on BD-557, the bead that creates the `data/chemdb/models/` partition. Adding that edge
creates no cycle: BD-557 sits at 11569, before BD-127; its own dependencies are BD-053 and BD-045; and its closure does
not contain BD-127. Phrasing the test as "every `Destination` variant" keeps the bead correct if finding 03 adds
`Inferred`.

**Exact old (11570):**
```text
| BD-127 | Destination-agnostic emitter | WP-09 | BD-075, BD-052 | Emission to all three destinations gives identical per-file BLAKE3 (G-DATA-16);
```
**Exact new:**
```text
| BD-127 | Destination-agnostic emitter | WP-09 | BD-075, BD-052, BD-557 | Emission to every `Destination` variant of §32.7 (`Chemdb`, `ChemdbModels`, `LedgerComputed`, `UpstreamStaging`) gives identical per-file BLAKE3 (G-DATA-16);
```

### R3XA-V5-07 | Medium | D02 | §33 decision row 6071; companions 6153, 1313, 1089, 12484, 13904

**Problem.** The §33 decision row still sets the evidence rule as "de-duplication by upstream source". D02 and
ADR-091 replaced that with de-duplication on the physical measurement event. Under the old rule, two DSC scans from
one paper (one upstream source) merge, which is exactly what G-DATA-91's honest arm forbids. Several lines still use
lineage as the key:

- §33.5's fallback (6153–6154) names the local `LineageKey` as UA-17's fallback.
- L4 (1313) cites "lineage dedup".
- ER-E0 → ER-E1 (1089) asks for a source-grouped split but does not state the no-cut rule.
- UA-17 and its App. K row (12484, 13904) describe "lineage de-dup".

The decision row is Medium because it is a binding summary. The companions are Low.

**Exact old (6071):**
```text
| No corpus counts as evidence before a lineage audit and de-duplication by upstream source |
```
**Exact new:**
```text
| No corpus counts as evidence before a lineage audit and de-duplication on the physical measurement event (§30.9; R3X review, D02) |
```
**Exact old (6153–6154):**
```text
Lab random effects and lineage-aware scoring are upstream ask UA-17. Until it lands, the
local `LineageKey` is the fallback.
```
**Exact new:**
```text
Lab random effects and dependence-aware scoring are upstream ask UA-17. Until it lands, the
local fallback groups on `DependenceGroupId` and counts on `PhysicalMeasurementEventId` (§30.9); `LineageKey` survives
only as an event's root `SourceWorkId` (§30.2; R3X review, D02).
```
**Exact old (1313):**
```text
INV-CLM-09; lineage dedup (§10.4) |
```
**Exact new:**
```text
INV-CLM-09; event de-duplication (§30.9; INV-DATA-91) |
```
**Exact old (1089):**
```text
primary-reference lineage key; family- and source-grouped split (C137's four controls);
```
**Exact new:**
```text
primary-reference lineage key (an event's root `SourceWorkId`, §30.9); family- and source-grouped split that never cuts a `DependenceGroupId` (C137's four controls; INV-DATA-91);
```
**Exact old (12484):**
```text
| Lab random effects, population discrepancy, CRPS/interval/Brier, lineage de-dup |
```
**Exact new:**
```text
| Lab random effects, population discrepancy, CRPS/interval/Brier, measurement-event de-dup (§30.9) |
```
**Exact old (13904, App. K; regenerate per ADR-117):**
```text
Lab random-effect uncertainty, population discrepancy, CRPS/interval/Brier scoring, de-dup by lineage |
```
**Exact new:**
```text
Lab random-effect uncertainty, population discrepancy, CRPS/interval/Brier scoring, de-dup by measurement event |
```

### R3XA-V5-08 | Medium | D06 | headings 365, 436

**Problem.** I-A and I-D sharpened the bodies of §1.2 and §1.4 correctly:

- 373–377 name AiiDA and OpenFF Evaluator and say "What this plan has found no system doing".
- 455–456 say none of these claims means the records exist nowhere else.
- App. I.4 turns the comparison into a falsifiable matrix checked by G-CLM-90.

The two headings still make the categorical claims D06 retired. They are the first thing a reader of Part I sees.
The fix sharpens the headings without erasing the composition claim, which G-CLM-90 tests. A related scope note
needs no text change: G-CLM-90 exercises one offline oracle, so App. I.4 cells for the other system stay "?" until a
second comparison runs.

**Exact old (365):**
```text
### 1.2 What is already solved, and what nobody has composed
```
**Exact new:**
```text
### 1.2 What is already solved, and what this plan has found no system composing
```
**Exact old (436):**
```text
### 1.4 Why this is possible only in this suite
```
**Exact new:**
```text
### 1.4 Why this suite makes the composition tractable
```

### R3XA-V5-09 | Medium | D07 | §30.8 line 5462; G-ID-90 line 5430

**Problem.** D07 says "do not conflate a different canonicalizer with a different material". §30.8 states this for
equivalence classes, and INV-ID-90 protects specimens. But §13.3 puts the aromaticity perception model's id and
version into `MoleculeId`'s identity domain (2475–2476). A perception-model upgrade therefore changes every
affected `MoleculeId`, and through `IngredientRef` it also changes the `FormulationId` and the material-state
identities. No rule says that lookups and evidence counts resolve through the logged mapping, and G-ID-90 has no
upgrade arm. The guarantee is prose with no test behind it.

**Exact old (5462–5463):**
```text
Changing a canonicalizer re-derives the
  equivalence classes and logs the mapping between old and new classes. It is never treated as a different material.
```
**Exact new:**
```text
Changing a canonicalizer re-derives the
  equivalence classes and logs the mapping between old and new classes. It is never treated as a different material.
  Because a perception model's id and version also enter `MoleculeId` (§13.3), an upgrade re-derives record ids too:
  the mapping record links each old `MoleculeId` to its new one under one `EquivalenceClassId`, and queries,
  ingredient resolution and evidence counts resolve through the class, so an upgrade never splits a `FormulationId`, a
  material state or an evidence unit (R3X review, D07).
```
**Exact old (5430, G-ID-90 planted-defect cell):**
```text
| Interpretation stored as a second specimen; equivalence by input string; sequence architecture dropped from the polymer hash |
```
**Exact new:**
```text
| Interpretation stored as a second specimen; equivalence by input string; sequence architecture dropped from the polymer hash; an aromaticity-model version bump that mints a second material or splits one event's evidence count |
```

### R3XA-V5-10 | Low | D11, D13, D14, D04, D01, D03 | §7.5 laundering catalogue, after line 1325

**Problem.** The R3X data entries closed six laundering routes. Each has a gate, but none appears in §7.5, which is
the catalogue auditors and implementers use as the attack checklist. L16 is the last row. L17–L22 are unused.

**Exact old (1325):**
```text
| L16 | Exposed benchmark as blind evidence | Score a public benchmark a pretrained model or agent may have seen, and label it blind because its first ledger access follows the seal | A13 exposure class | G-GYM-70 |
```
**Exact new:**
```text
| L16 | Exposed benchmark as blind evidence | Score a public benchmark a pretrained model or agent may have seen, and label it blind because its first ledger access follows the seal | A13 exposure class | G-GYM-70 |
| L17 | Inferred state as measurement | Count a ν_e inferred from E′ (E′ = 3 ν_e R T) as an independent observation, or place it beside observations | §36.8 roles; NL-05; INV-DATA-161 | G-DATA-97; G-DATA-99 |
| L18 | Circular target | Validate a law against a quantity the source derived through that law or its inputs | `TargetAudit` (§34.7); INV-DATA-96; `FCHEM-DATA-CIRCULAR-TARGET` | G-DATA-99 |
| L19 | Copies as reference uncertainty | Read the spread of reprints of one table as measurement uncertainty, or count each copy as a source | Event de-duplication (§30.9); `BetweenSourceSpread` (§34.7); INV-DATA-91, INV-DATA-95 | G-DATA-91; G-DATA-98 |
| L20 | In-process NC use | Run a commercial journey on an NC-only record because nothing is redistributed | Purpose-specific `RightsRecord` (§33.7); INV-DATA-93 | G-DATA-93 |
| L21 | Marginal composition box | Sample capsule, core and CO₂ fractions as independent intervals, so realizations break mass balance or count uncertainty twice | `RealizedComposition` (§31.8); INV-DATA-90 | G-DATA-90 |
| L22 | Dropped extension, kept authority | Strip the covariance or rights extension from a pack and keep the claim's permission | `CompositeManifest` (§32.11); INV-DATA-92 | G-DATA-92 |
```

### R3XA-V5-11 | Low | D03 | glossary line 11886

**Problem.** The glossary's `CorpusSeal` omits `composite_manifest_digest`. §30.2 (5292) and §32.8 (5969) bind it, and
it is the field that makes an extension-only change move the seal (D03's acceptance test). Note that BD-052 (M0) sealing
the original tuple, with BD-556 (M1) adding the digest, is a valid phasing, not residue.

**Exact old (11886):**
```text
| **CorpusSeal** | A hash over the admitted packs binding pack id, content hash, kind, origin, role and wire version (DR-X3-10). |
```
**Exact new:**
```text
| **CorpusSeal** | A hash over the admitted packs binding pack id, content hash, composite-manifest digest, kind, origin, role and wire version (DR-X3-10; §32.8; R3X review, D03). |
```

### R3XA-V5-12 | Low | D10 | line 7098

**Problem.** The J-A PCM coverage row still summarizes MVC-0 as "≥ 25 n-alkanes and fatty acids". After D10, §34.3
(6276) counts 12 n-alkanes (C14–C25) plus 8+ fatty acids and esters within ≥ 25 pure substances, and that total also
includes 5+ solvents and monomers.

**Exact old (7098):**
```text
MVC-0 plan: ≥ 25 n-alkanes and fatty acids (B5 §5.3);
```
**Exact new:**
```text
MVC-0 plan: 12 n-alkanes C14–C25 and 8+ fatty acids and esters, within §34.3's ≥ 25 pure substances (B5 §5.3; R3X review, D10);
```

### R3XA-V5-13 | Low | D05 | §0.6 lines 279, 290

**Problem.** §0.6 says the bundle "therefore holds" its entries and that §1's claims "link to bundle entries", but
`planning/evidence-bundle/` does not exist in this revision. BD-553 (M0) builds it. The present tense overstates what
a reader can check today.

**Exact old (279):**
```text
`planning/evidence-bundle/v1/` therefore holds, for each cited item:
```
**Exact new:**
```text
`planning/evidence-bundle/v1/` (built by BD-553 at M0; absent in this revision) will hold, for each cited item:
```
**Exact old (290):**
```text
The novelty and factual claims of §1 and Appendix I link to bundle entries.
```
**Exact new:**
```text
Once the bundle exists, the novelty and factual claims of §1 and Appendix I link to its entries; until G-DATA-94
passes, a FACT label citing an `E###` or `C###` item is reproducible only with this machine's files.
```

### R3XA-V5-14 | Low | D13, D06 | lines 1494–1495, 377

**Problem.** The D13 sentence in §8.4 runs to 152 characters on line 1495, and the D06 sentence on line 377 runs to
134. Both break the ~118-character wrap. Line 377 only needs a rewrap at the integrator's next pass. For 1494–1495:

**Exact old (1494–1495):**
```text
Estimated variances carry their degrees of freedom. Inter-source spread is not one of these components (R3X review,
D13; §34.3); it is the separate `BetweenSourceSpread` field of §34.7, with its limited uses. The generic part is UA-17, with a local fallback in `fchem-vv`.
```
**Exact new:**
```text
Estimated variances carry their degrees of freedom. Inter-source spread is not one of these components (R3X review,
D13; §34.3); it is the separate `BetweenSourceSpread` field of §34.7, with its limited uses. The generic part is
UA-17, with a local fallback in `fchem-vv`.
```

## 3. Residue-sweep appendix

All greps ran over the plan with `grep -n -i -E`. The counts are matching lines.

| Grep (pattern) | Hits | Disposition |
|---|---|---|
| `chemdb` | 68 | Read every hit. Residue: 216 and 13246 (R4-cc_4-05), 718, 766, 3481, 8575 (finding 04); 3912 and 11429 (01); 5831, 5944, 6465, 6662 and 13109 (02); 5965 and 6654 (03). Clean: 199, 790, 1300 (cc_4-05), 5221, 5230, 5777, 5832, 5949, 5972–5975, 5984 (cc_4-05), 6011, 6015, 6023, 6034, 6092–6094, 6157, 6466, 6603–6604, 6650–6653, 6668, 6961, 8986, 9196, 9964, 10536, 10726, 10940, 11100, 11135, 11326, 11434, 11569, 12753, 12931, 13103, 13250, 13275, 13645 |
| `acquisition root\|physical root\|raw-payload hash` | 13 | No root is defined for literature or reference data: 5831, 5944, 5984, 6465, 6662, 13109 (finding 02); the rest are lab-kit text |
| `RunReceipt` | 28 | 3912 and 11429 keep the bare ancestry ban (finding 01); 966 (`Calibrated` carries `run: RunReceiptRef`) is evidence for 01 and 03; 5835 is run-scoped (03); the rest are consistent |
| `Computed\|Calibrated` (literal) and `Computed or Calibrated` | 2 | 1043 GR-1 only, clean. PLAN_R2 4152's `origin = Computed\|Calibrated` refusal is gone |
| `ExactSimplex\|exact simplex` | 21 | Clean. Commanded bases only (5527–5530, 5540, CG0-04 9465, BD-041, 7191, 7574); none applied to achieved composition |
| `final-after-co2\|final basis\|marginal` | 31 | Clean. A `RealizedComposition` basis (5528, 5568, 5684, 5710, 5716, 5720, 10005, 11559); no independent post-CO₂ marginals; GF-43 is consistent with the joint bounds |
| `LineageKey\|lineage de-?dup\|de-dup\|dedup\|de-duplicat` | 33 | Residue: 6071 (finding 07, Medium); 6153, 1313, 1089, 12484, 13904 (07, Low). Clean: 5431, 5503, 10006, ADR-091 (the old key appears only as a planted defect or as a statement that it is retired) |
| `sidecar` | 25 | Clean. Every sidecar is a mandatory extension (6601, §32.11); no consumer keeps authority after dropping one (G-DATA-92) |
| `CompositeManifest\|composite_manifest_digest\|composite digest` | 8 | Clean; the glossary row 11886 omits the digest (finding 11) |
| `CorpusSeal\|corpus seal` | 22 | 11886 (finding 11); 9173 lists a subset of the bound fields, clean |
| `in-process\|consumed in` | 25 | Clean. The rights hits (6119, 6215) say in-process use never authorizes commercial use; the rest are runtime |
| `non-commercial\|NC-ND\|BY-NC\|\bNC\b` | 31 | Clean (6072, 6184, 6215, 6219, 6230, 6231, 10425, ADR-093) |
| `spread\|multi-source\|inter-source\|between-source` | 29 | Clean. Spread is a `BetweenSourceSpread` row (6276, 1494–1495, 6379, 6381); PLAN_R2's "spread as uncertainty" text (R2 4373, 4397, 7046) is replaced. 1495 is overlong (finding 14) |
| `crosslink density\|crosslink_density\|ν_e` | 87 | Residue: 1457, 5362, 11888 (finding 05). Clean: 6356, 6371–6382, 6392, 6654, 6668, BD-561 (each `IndirectUnderModel` or latent-state); the rung prediction rows are predictions |
| `molar mass\|atomic weight\|atomic-weight` | 37 | Clean. Every `Verified` molar mass is conditional on the table and predicate (1165, 1234–1240, 2443–2445, 2524, BD-551, INV-ID-92) |
| `isotop` | 23 | Clean |
| `AiiDA\|Evaluator` | 31 | Clean, sharpened, not erased (377, 455–456, App. I.4, G-CLM-90) |
| `nobody\|no system\|only in this suite\|only this suite\|possible only` | 6 | 365 and 436 are categorical headings (finding 08); 377 and 456 are sharpened; 4075 and 10295 are unrelated |
| `Part VII\|acquisition lead\|Palle\|Serrano\|Vevere` | 25 | Clean. No lead is counted as corpus (6244, 6252–6253, 6405, 10010, 10916, BD-561, OPEN-DATA-40 "candidates") |
| `measured card` | 21 | 216, 718, 766, 3481, 163, 11973 (finding 04); the rest mean a card of observations, which the proposed glossary entry covers |
| `9\.008\|9\.0075\|18\.016` | 9 | Clean. 9.0075 is used throughout; 9.008 appears only as labelled display rounding or history (2661, 5548, 5698, 12411) |
| `C14\|C24\|C25\|n-alkane` | 108 | Clean except 7098 (finding 12); 6276 says C14–C25 = 12; E.23 12457 describes the correction |
| `≥ ?25` | 9 | 6276 is correct; 7098 (finding 12) |
| `evidence-bundle` | 3 | The directory is absent (`ls`); 279 and 290 use the present tense (finding 13) |
| `MwdAmbiguitySet\|ambiguity set` | 29 | Clean; it reaches §15.1 and §16.1 through §13.4's pointer |
| `BigSMILES` | 18 | Clean. A stochastic notation, never a complete microstructure record (5468–5469) |
| `EquivalenceClassId\|canonicaliz` | 7 | 5462 and G-ID-90 have no `MoleculeId` upgrade linkage (finding 09) |
| `AnalyticalRecord\|analytical-record` | 16 | Clean |
| `TargetAudit\|IndirectUnderModel\|SecondaryCompilation\|CIRCULAR-TARGET` | 13 | 6358 has no evaluated-reference class (finding 02); the rest are clean |
| `LatentStateInference\|latent-state` | 8 | The 6654 destination (R4-cc_4-05 plus finding 03); G-DATA-02 and G-DATA-97 are consistent |
| `ledger/computed` | 9 | 5835 is run-scoped, so it cannot hold a source-reported inference (finding 03) |
| `Measured-derived\|measured-derived` | 18 | Clean; it is the `ObservableExtraction` role (6525, 6652); the Prony fit is relabelled correctly |
| `A-9` (other plan hits are ignored) | 7 relevant | 135, 3913, 6849, 8486, 9964, 13275 are consistent; 11429 (finding 01) |
| `L17`…`L22`, `INV-DATA-16[0-9]`, `G-DATA-16[0-9]`, `PD-24[0-9]`, `ADR-16[0-9]`, `OPEN-DATA-16[0-9]` | 0 each | Unused; the V5 block is free (`G-DATA-16` and `PD-24` themselves exist but are not in the block) |
