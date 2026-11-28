# X1 — cc_1 cross-examines B4 (representation and durability evidence)

| Field | Value |
|---|---|
| Pass | **X1**, attacker cc_1. Target: `analyses/B4_representation_and_durability.md` (cod_1). Session `RS-20261127-how-should-frankenchemistry-be`. |
| Operators | † Theory-Kill, ✂ Exclusion-Test, ⊘ Level-Split |
| Inputs read | B4 end to end; `intake/MO-X-cross-exam.md`; `intake/question_of_record.md`; `MOR_CASE.md`. For integration: B2 §5.2–5.4 (`SlotClaim`, crate table), B3 §3, §5 crate table, §6.5–6.6 (`ObservationRecord`, `ClaimForm`, action space), and my own B1 §5. |
| FrankenSim state | HEAD is now `0b3e064440`. B4 read at `6383b27aa3`. `git diff --stat 6383b27aa3 HEAD` over every path B4 cites (fs-evidence, fs-matdb, fs-material coating/phase/visco/contracts, fs-tribo and fs-porous CONTRACTs, data/matdb, docs) is **empty**, so B4's line numbers remain valid at HEAD. |
| Labels | **VERIFIED**: opened and matches. **WRONG**: opened, does not match. **UNVERIFIABLE**: cannot be checked locally. **[U]**: literature not verified locally. |

---

## 0. Disposition summary

| ID | B4 verdict | X1 disposition | One-line reason |
|---|---|---|---|
| H-B4-A (card sufficiency) | KILL | **UPHOLD** (stronger grounds) | A full-corpus scan finds no flagship-relevant record for any decisive endpoint (§2.1). One of B4's two refuters is weak. |
| H-B4-B (structure → absolute durability) | KILL | **UPHOLD** (re-based) | The decisive refuter is doctrinal (no in-regime observation means never Validated), not the contact counterexample, which is a level-split (§3.2). |
| H-B4-C (one equivalent-age clock) | DOWNGRADE | **UPHOLD** | The order-reversal construction reproduces. The WLF owner is narrower than C claims. |
| H-B4-D (specimen histories + mechanism comparisons) | SURVIVE (amended) | **UPHOLD with AMEND** | Its integration falsifier fires through B2 and B3 interfaces that carry raw `Color` (§4.3). Its value depends on acquisition: 59.5% of corpus claims carry an explicit unknown-context axis (§4.1). |
| Design elements | DESIGN | 6 UPHOLD, 5 AMEND (table in §7) | Main amendments: reuse FrankenSim's existing `*_known` axis convention and coating carrier; bind R4 to fs-govern CR-07; unify the crate map and keys across B1–B3. |

---

## 1. Locator audit (step 2)

I sampled 37 claims, weighted toward load-bearing ones. I re-ran every cheap command B4 reports.

| # | B4 claim (abridged) | Locator | Result |
|---|---|---|---|
| 1 | DOWSIL 732 lists six properties; no storage modulus, Tg or probe tack | `data/matdb/seed-v1/dowsil-732-seven-day-cure/manifest.tsv:6` | **VERIFIED**, locator off by one. Line 6 is the `source` row; the six `property` rows are lines 7–12 (specific gravity, tensile strength, elongation, permittivity, loss tangent, resistivity). `grep -c '^property'` = 6. |
| 2 | Hongda PU65 has a density and a five-branch fit; 13 keys | `hongda-pu65-deng2025-prony-reference/manifest.tsv:7` | **VERIFIED**. Line 7 is `property density`; 13 property rows. |
| 3 | PORON compression figure is force-deflection at a stated strain and crosshead speed | `rogers-poron-4701-40-20-2024/properties.tsv:3`, `:14` | **VERIFIED**. Line 3: "Compression force deflection at 25% deflection, crosshead speed 0.51 cm/min". Line 14: `compressive_stress 76 kPa`. No `compression_set` key. |
| 4 | Plastazote LD33 recovery 0.09 at 1,800 s and 0.04 at 86,400 s; 25% strain; 79,200 s dwell; 296.15 K; unstated uncertainty | `zotefoams-plastazote-ld33-2026/properties.tsv:42` | **VERIFIED**. Line 42 has the curve `1800:0.09,86400:0.04`; lines 43–52 have `unstated` uncertainty, strain 0.25, duration 79200, temperature 296.15, and recovery temperature, moisture, orientation and geometry all unknown. |
| 5 | Parker E3609 0.09 and 0.28 after 70 h at two dwell temperatures; recovery history unknown | `parker-e3609-epdm-2023/properties.tsv:35` | **VERIFIED**. Lines 35 and 45 have 0.09 at 398.15 K and 0.28 at 423.15 K. `dwell_duration 252000 s` is 70 h. `source_recovery_history_known 0 0`. |
| 6 | Film owner starts from a measured uniaxial spectrum, an authored Poisson ratio and a strain envelope | `crates/fs-material/src/coating.rs:1` | **VERIFIED**: `:3-8`. |
| 7 | Bonded layer has separate normal/shear spectra on a fixed intact interface | `contracts/part-03.md:2514` | **VERIFIED**. The heading is at 2514; the text "normal/shear adhesive relaxation on an explicitly intact, massless thin layer" is at 2516. |
| 8 | Tribology excludes normal adhesion and adhesion-induced area evolution | `crates/fs-tribo/CONTRACT.md:2016` | **VERIFIED**; the phrase is at 2018. |
| 9 | PCM composite: LTE, original masses, additive enthalpy and volume, no mixing heat or reaction | `crates/fs-material/src/phase/composite.rs:1` | **VERIFIED**: `:1-8`. |
| 10 | Fixed PCM mass fraction | `contracts/part-04.md:1857` | **VERIFIED**: "Its declared PCM mass fraction remains" (1859–1860). |
| 11 | Gas-mixture and reactive-porous owners are possible consumers | `crates/fs-porous/CONTRACT.md:3` | **VERIFIED as a pointer only**. Line 3 is the heading `## Purpose and layer`; on its own it supports nothing. |
| 12 | Multiple-channel gas chemistry keeps one inventory and one temperature reconstruction | `docs/MATERIAL_REACTION_MECHANISMS.md:3`, `:10` | **VERIFIED**. |
| 13 | WLF/Arrhenius owner: `a_T = tau(T)/tau(T_ref)`, scales times, elastic amplitudes fixed | `crates/fs-material/src/visco/temperature.rs:1` | **VERIFIED**: `:3-7`. |
| 14 | Welding adapter uses `r_ref/a_T` | `contracts/part-03.md:2054` | **VERIFIED**: 2056–2058. |
| 15 | Oil pack carries a moisture multiplier | `kitchen-v1/kinetics/frying-oil-degradation-kinetics/constitutive.tsv:14` | **VERIFIED**: `moisture_hydrolysis_boost 4.5`. |
| 16 | MR47 forbids service-life claims from a formula or one accelerated test | `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1447` | **VERIFIED**. The heading is at 1447; the sentence is at 1460. |
| 17 | `ValidityDomain` is a box; an absent constraint has no test | `crates/fs-evidence/src/lib.rs:469` | **VERIFIED**: `:472-473`, "Missing parameters are unconstrained." Addition (not in B4): `contains_coordinates` **fails** a query point that omits a *declared* axis (`point.get(k).is_some_and(..)`). See §4.2. |
| 18 | `check_regime` demotes typed-axis colors through its untyped state input | `crates/fs-evidence/src/color.rs:969` | **VERIFIED**. `check_regime` is at 975; `regime_demotion` (991) returns a `Demotion` for any typed axis, and also for any axis the state does not report. |
| 19 | `Color` is a declaration; `AdmittedColor` depends on a verifier | `crates/fs-evidence/CONTRACT.md:1153` | **VERIFIED**: 1155–1159. |
| 20 | `Evidence<T>` fields; `NumericalKind` Exact…NoClaim | `fs-evidence/src/lib.rs:183`, `:927` | **VERIFIED**. |
| 21 | `Unstated` maps to a numerical no-claim | `crates/fs-matdb/src/query.rs:1478` | **VERIFIED**: `honest_certificates`, 1474–1482. |
| 22 | `material_answer` sets zero discrepancy and in-domain, and uses a receipt-hash prefix as provenance | `query.rs:1971` | **VERIFIED**: `discrepancy_rel: 0.0, in_domain: true`; `provenance_prefix = receipt_identity.0[..8]` (1981–1991). |
| 23 | Closed `ClaimClass` vocabulary and its required regimes | `crates/fs-evidence/src/claim_class.rs:9`, `:86` | **VERIFIED**: `required_evidence` at 87–98. |
| 24 | Envelope queries; interpolation is not an extra measurement | `fs-matdb/CONTRACT.md:242`, `:385` | **VERIFIED**. |
| 25 | Ratchet row | `enumeration-ratchet.json:9` | **VERIFIED**: `"fs-material.with_fns": 424`. |
| 26 | `SpeciesId`; `verify_conservation` | `fs-qty/src/chemistry.rs:90`, `:885` | **VERIFIED**. |
| 27 | `PropertyClaim` | `fs-matdb/src/lib.rs:1024` | **VERIFIED**. |
| 28 | Observations, claims and cards live in fs-matdb; executable laws do not | `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:993`, `:1787` | **VERIFIED**. |
| 29 | Kitchen plan's simulated-to-observed quarantine | `COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md:600` | **VERIFIED**. The type exists: `enum TrustTier { Authoritative, Derived, Simulated }` at `crates/fs-assimilate/src/kitchen.rs:111`, where Derived and Simulated are "HARD-REFUSED". |
| 30 | L4 is "Experimentally validated" | `docs/MATURITY_LEVELS.md:64` | **VERIFIED**. |
| 31 | Seed directories and uncertainty rows | command | **VERIFIED**, reproduced: 874 directories; 6,397 uncertainty rows, of which 6,218 unstated, 172 absolute, 5 relative, 2 bounded. The 874 include `seed-v1/.ee`, so there are 873 packs; B4 correctly says "directories". |
| 32 | Maturity 17 × L2 and 10 × L1 | command | **VERIFIED**, reproduced. |
| 33 | Q-001 search returns 19 files | `rg -il 'smiles\|molecular dynamics\|force field\|formulation' *.md docs` | **VERIFIED**, reproduced: 19. |
| 34 | Binomial upper bounds 0.258866, 0.095034, 0.050339, 0.049508 | `1-0.05**(1/n)` | **VERIFIED**, reproduced. |
| 35 | Contact flux 512.900 → 1,611.970 W/m² | `10/((1/1000+1/e)*sqrt(pi))` | **VERIFIED**, reproduced: 512.9 and 1611.97. |
| 36 | Varnish document; 5W-30 formulation pack | `docs/VIOLIN_VARNISH_PHYSICS.md:3`, `:9`, `:11`; `wo2018-…/manifest.tsv:2` | **VERIFIED**. Line 3 also says the modern films "have executable, frequency-dependent storage and loss moduli". B4 uses this only for the Q-001 search and misses its relevance to the coating carrier (§4.4). |
| 37 | "By final verification HEAD was d54f028161" | — | **UNVERIFIABLE** as a past state; HEAD is now `0b3e064440`. Not load-bearing, since the scoped diff is empty (header). |
| — | All external literature (Ho & Jones, Lakrout et al., Gillen, Taourit, Bardin, Marcilla, Zaghdoudi, Dounis & Wilkes, Bomberg, Ostrogorsky, PCM cycling) | URLs | **UNVERIFIABLE** locally. B4 marks every one [U], correctly. None is load-bearing for a FACT label. |

**Audit result:** 0 WRONG, 2 weak locators (#1 off by one; #11 points at a heading), 2 UNVERIFIABLE. No invented citation found.

---

## 2. Attack on the KILL verdicts (step 4)

### 2.1 H-B4-A (material-card sufficiency): UPHOLD, on stronger grounds than B4 gives

B4's refutation samples four packs. I scanned every `property` row in all 873 seed and 118 kitchen manifests for decisive endpoint keys (`grep -lP "^property\t<key>\t"` over `seed-v1/*/manifest.tsv` and `kitchen-v1/*/*/manifest.tsv`):

| Decisive endpoint | Packs carrying the key | Flagship-relevant? |
|---|---|---|
| `compression_set` | 7: parker-e3609-epdm, parker-n0674-nbr, rogers-bisco-ht800 (silicone foam), zotefoams-plastazote-ld33 and ld45 (PE), zotefoams-evazote-ev30 and ev50 (EVA) | No PU viscoelastic or PCM foam |
| `glass_transition_temperature` | 2: borosilicate glass; henkel-loctite-ea9466 film adhesive | No PU coating |
| `latent_heat_fusion` | 2: SAC305 and Sn63Pb37 solders | No PCM |
| dynamic modulus keys | concretes, Inconel, nickel | No polymer near 1 Hz |
| `prony_modulus_*` | 2: hongda PU65 foam; TPU creep reference | No coating |
| storage or loss modulus at 1 Hz near skin temperature | 0 | — |
| probe tack | 0 | — |

The kill stands, and no record touches any flagship candidate.

I would not use B4's second refuter ("two feasible interventions yield the same lookup identity"). `MaterialStateId { chemistry, phase, process, revision }` (`fs-matdb/src/cards.rs:428-436`) *does* distinguish recorded process states. That argument only holds for unrecorded interventions, which is true by definition. The decisive refuter is the first: a new formulation has no card (E002).

**Amendment.** The corpus already contains the *types* of every decisive endpoint for other materials: compression set with recovery time, Tg, latent heat, and executable coating spectra (§4.4). The A baseline lacks *candidates*, not data types. B4's evidence bridge should therefore reuse those carriers rather than define new ones.

### 2.2 H-B4-B (structure → absolute durability): UPHOLD, re-based

The contact counterexample (effusivity 100 → 400 changes flux 512.9 → 1,612 W/m²) and the counterface-swap argument are a **⊘ level-split**. They change the *system response* or the *question* (boundary condition, protocol), not the structure → material-property map the hypothesis is about. If the question fixes the protocol, as B4's own endpoint contract requires (step 1 of its admission), the counterexample no longer applies.

The decisive refuters are these:
- **Doctrinal.** An absolute durability claim "without specimen-specific measurements" can never be Validated: a citation-only claim "can never be Validated-class downstream" (`fs-matdb/CONTRACT.md:122-124`), and L4 requires comparison against reality (`MATURITY_LEVELS.md:64-66`).
- **Missing chain links.** No upstream path converts bulk modulus into a probe-tack trace (fs-tribo exclusion, row #8), and the PCM composite cannot represent capsule wear or leakage (rows #9–10).

No resurrection is warranted. The bounded form (structure ranks candidates within a calibrated family) is already carried by H-B4-D's mechanism lane, B2's `UseClass::Rank` and H-000.

### 2.3 H-B4-C (equivalent-age clock): UPHOLD the DOWNGRADE

The order-reversal construction reproduces by hand. With `wet(m,s)=(1,s)` and `hot(m,s)=(m,s+m/2)`, starting from (0,0): wet then hot gives (1,½); hot then wet gives (1,0). The additive dose is equal; the states differ.

The construction builds in state-dependent kinetics, so it disproves *general* additive sufficiency, not WLF reduced time inside a thermorheologically simple window. B4 states that limit correctly (row #13 and its "null inside an admitted window" role). The attack fails.

---

## 3. Attacks on what survives (step 3)

### 3.1 H-B4-D, hidden assumption that imported records carry history

**Test.** A read-only Python scan over every `seed-v1/*/*.tsv` (excluding manifests). For each claim id (`scalar`, `curve`, `sample` or `surface2d` rows), I checked for a `validity` row whose axis ends in `_known` with bounds `0 0`, the corpus's explicit "context unknown" convention.

| Quantity | Value |
|---|---|
| Packs with claims | 849 |
| Packs with at least one unknown-context axis | 459 (54%) |
| Claims | 6,397 (equal to the uncertainty-row count, so one uncertainty row per claim) |
| Claims with at least one `*_known = 0` axis | **3,805 (59.5%)** |
| Of those, axes naming moisture, cure, history, recovery, aging or process (keyword match) | 1,809 (28.3%) |

Top axes:

| Axis | Claims |
|---|---|
| `temperature_known` | 1,259 |
| `source_moisture_condition_known` | 951 |
| `source_pressure_known` | 821 |
| `source_test_temperature_known` | 652 |
| `pressure_known` | 613 |
| `source_temperature_known` | 572 |
| `moisture_known` | 541 |
| `grade_known` | 386 |
| `formulation_known` | 357 |

**Consequence.** Under D's strict joins (`MissingRequiredContext`, `HistoryMismatch`), most imported records cannot answer a history-sensitive endpoint. This does not reverse D: refusing is D's purpose, and B4's self-attack anticipates it. It does reverse any expectation that the existing corpus supplies durability evidence, so D's decision value depends almost entirely on new acquisition (B5).

**Amendment.** Report the refusal rate per endpoint as a tracked metric from M0. Make B4.2 ("first matched endpoint") depend explicitly on B5's acquisition plan.

### 3.2 D admission chain: amend to reuse the upstream required-context mechanism

B4 says consumer endpoints must "separately require history/protocol joins", because an absent box constraint has no test. That is right for axes a card does not declare. For axes a card *does* declare, FrankenSim already fails closed: `contains_coordinates` requires the query point to supply every declared axis (`fs-evidence/src/lib.rs`, the `point.get(k).is_some_and(…)` clause), and the corpus already encodes knowledge flags as `*_known [0,0]` axes (3,805 claims, §3.1).

B4's toy shows a temperature-only box accepting a query that omits oil. It reproduces only because the toy card declares no oil axis.

**Amendment:**
- Required-context axes go on the **card first**, for example `skin_oil_exposure`, `sebum_condition_known`, `recovery_time` and `counterface_class`. Upstream containment then refuses an omitted context without new code.
- Consumer-side required-context checks remain only for axes a card cannot declare, such as imported legacy cards.
- `fchem-packs lint` (B1) should refuse a durability-endpoint card lacking the endpoint contract's required axes.

### 3.3 The AdmittedColor-only authority rule fires at integration

B4 requires that only an opaque verifier binding authorizes positive authority, and that raw `Color` is a declaration (row #19). H-B4-D's falsifier includes "an unmatched/citation-only result attains positive authority". Two sibling interfaces carry raw `Color` across pass boundaries:
- **B2** `SlotClaim { …, pub color: fs_evidence::Color, … }` (B2 §5.2);
- **B3** `enum ClaimForm { Absolute { color: Color }, … }` inside `ObservationRecord` (B3 §6, struct block near line 330).

`Color::Validated { regime, dataset }` is publicly constructible (CONTRACT:1155), so any rung or protocol adapter can mint it. In the integrated design the falsifier therefore fires: a computed slot or virtual record can carry `Validated` with no observation. This is not B4's defect, but B4's rule is the one that must win.

**Plan action.** Every cross-pass struct carries `AdmittedColor`, or a receipt handle that resolves to one, never `Color`. Raw `Color` appears only at fs-evidence call sites inside the admission adapter.

### 3.4 Durability ladder R0–R4: UPHOLD, with an amendment on owner and calendar floor

- **An upstream owner exists that B4 does not cite.** `fs-govern/src/certificate_regimes.rs:224-230` row CR-07 maps `ClaimClass::DutyCycleReliability` to `EvidenceRegime::SequentialRareEventStatistics`. Its scope is "one declared duty-cycle population, failure event, censoring/dependence model, stopping policy, and model/field evidence". Its no-claim is "anytime validity under the stated sampling law does not validate the failure model or transfer to an undeclared population". That is R4's admission row almost word for word.
- **Repeated looks are already handled upstream.** B4 flags them as needing their own analysis. `fs-eproc/src/bernoulli.rs:1-10` implements time-uniform Bernoulli confidence sequences (Howard et al. 2021 [U]), which handle sequential monitoring of failure fractions.
- **Dependency posture.** fs-eproc depends on fs-surrogate, whose asupersync dependency is **optional** (`fs-surrogate/Cargo.toml:14`). Whether fs-eproc's default closure is asupersync-free is OPEN; this matters for B1's tiering.
- **Calendar floor**, a consequence of B4's own arithmetic. A zero-failure, one-sided 95% demonstration of at most 5% failure needs at least 59 independent representative units observed through the *full* horizon. Earlier-horizon data cannot substitute, as B4 says. An R4 claim for "years" (say 3) is therefore unreachable before about 36 months of real-time or field exposure on representative lots. That lies at or beyond the 24–36-month horizon (MOR decision contract).
- **Amendment.** R4 is bound to CR-07; R2 sequential lots use fs-eproc confidence sequences; and the calendar floor is stated as a FACT-derived constraint for B5's 6/12/24-month count.

### 3.5 Mechanism-change detection: attack fails, UPHOLD

I looked for a FrankenSim counterexample in which a single-slope Arrhenius transfer is admitted upstream without multiple stresses. MR47 forbids it (row #16). The WLF owner scales viscoelastic times only and makes no degradation claim (row #13). I found nothing contrary. The three-level floor is described honestly: "three levels by themselves do not establish equivalence". UPHOLD.

### 3.6 Coating journey: amend to name the existing carrier

The film owner B4 cites consumes a **specific** upstream parameter set: `COATING_PROPERTIES = [density, varnish_e0, varnish_einf, varnish_alpha, varnish_beta, varnish_tau]`, "the five published modified-fractional-Zener fit coefficients" (`crates/fs-material/src/coating.rs:18-26`). Six measured film packs supply it, `varnish-{oil-copal,spirit-shellac,mineral-ground}-lammlein2021-s{1,2}`, each a "published five-parameter fractional fit of tensile DMA/TTS" at 293.15 K (`varnish-oil-copal-lammlein2021-s1/properties.tsv:2`, `:21`).

B4's "minimum imported coating registry rows: a compatible measured dynamic spectrum" therefore has a working carrier and consumer today. Two hazards follow:
1. A soft-touch PU spectrum entered under `varnish_*` keys would be a naming misuse.
2. The carrier is uniaxial at one reference temperature, and its validity axes carry no skin-temperature or frequency window beyond the source's.

**Amendment:** route PU spectra through either (a) an upstream ask to generalize the key names (no new fs-material declaration: keys are data, not `*_with_*` fns or types, so the ratchet is unaffected), or (b) `GeneralizedMaxwell` (`visco.rs:394`) with a WLF shift. Record which in the endpoint contract.

### 3.7 Foam journey (compression set): UPHOLD, and the corpus supports B4's "bind method" rule

The corpus already pools methods under one key:
- `compression_set` for Parker E3609 is ISO 815-1 method A (`parker-e3609-epdm-2023/properties.tsv:3`, axis `source_method_iso815_1_b_a`, `:38`);
- `compression_set` for Plastazote is a different ISO method per its observation row (`zotefoams-plastazote-ld33-2026/properties.tsv:2`).

The two methods are distinguished only by grade and method axes. That is direct evidence that B4's step 1 ("Resolve the endpoint contract. Bind method …") is necessary.

Nit [U]: constant-deflection compression set for flexible PU foam is commonly reported against original thickness (an ASTM D3574 / ISO 1856 family convention), not B4's `(h0−hr)/(h0−hs)` rubber convention. B4 hedges this ("Method-specific variants need an explicit basis"). Make the two separate `PropertyKey`s so they can never pool.

### 3.8 PCM cycling, receipts and cache key: attacks fail, UPHOLD

- Fixed-mass PCM is VERIFIED (rows #9–10), so "no capsule integrity inference" is correct.
- The 8-byte provenance prefix (row #22) gives about 2³² birthday-collision work. That is feasible for an adversarial agent, which justifies B4's insistence on full content hashes for lineage. The attack strengthens B4.

---

## 4. Integration (step 5): every incompatibility found

| # | Incompatibility | Where | Fix (DESIGN) |
|---|---|---|---|
| I-1 | Raw `Color` in cross-pass structs breaks B4's AdmittedColor-only rule | B2 `SlotClaim.color`; B3 `ClaimForm::Absolute { color }` | Carry `AdmittedColor` or a receipt handle (§3.3) |
| I-2 | B2 keys slot values by `subject: CandidateId` ("content hash of B4's candidate representation") only. WLF `T_ref`, Mc and sol fraction depend on the *achieved* state (cure, aging), which B4 keys separately (`SpecimenRef`, `StateCheckpoint`). Two aged states of one candidate collide. That is exactly H-B4-D's falsifier "distinct load-bearing histories collide". | B2 §5.2 | `SlotClaim.subject` becomes `(CandidateDesign, Option<StateCheckpointRef>)`. A slot whose consuming law is state-sensitive refuses without the state ref. |
| I-3 | B3's action space admits "crosslink-density target" and "molecular-weight target" as structure edits. B4 forbids direct edits of achieved state: "A purported operator that edits degree of cure, gel fraction or open-cell fraction directly must be exposed as conditioning on a state or as an intervention on a realizable process". | B3 §6.5 row "Structure (B4 vocabulary)" | Keep NCO:OH index, polyol choice, functionality, catalyst and cure schedule as edits. Turn crosslink density and MW into *predicted state* outputs or *constraints*, never actions. |
| I-4 | B3 `SpecimenId` = "formulation + route + conditioning history" collapses into one key what B4 separates (`CandidateDesign`, `SpecimenRef`, `ExposureHistory`, `ObservationRef`) | B3 §6 struct comment | Make B3 `ObservationRecord` carry B4's four keys; `SpecimenId` = B4 `SpecimenRef` only. |
| I-5 | B4: "A simulated trace is a computed artifact even when it uses the same protocol. The links are typed and distinct." B3 puts virtual and measured results in one `ObservationRecord` with a `Backend` enum. | B3 §6 | Acceptable only if the `Measured` variant is constructible solely through the ingest capability (`ingest:admin`, which B3 already reserves). Otherwise split into `MeasuredObservation` / `ComputedTrace`. B1's pack linter I-M1 enforces this at export. |
| I-6 | Crate names disagree. Representation: B1 `fchem-molgraph`/`fchem-polymer`/`fchem-formulation`/`fchem-registry`, B2 `fchem-graph`/`fchem-network`, B3 `fchem-structure`. B4's logical modules `specimen` and `durability` have **no crate in B1's map**. | B1 §5.2, B2 crate table, B3 crate table, B4 "Keys, versions and ownership" | One map for the plan: `fchem-graph` (B2's name; B1 renames), `fchem-polymer` (incl. network topology; B2's `fchem-network` keeps only statistics *rungs*), `fchem-formulation`, `fchem-registry`, **new `fchem-specimen`** (SpecimenRef, ExposureHistory, StateCheckpoint, ObservationRef), **new `fchem-durability`** (endpoint contracts, R-ladder adapters), and B4's `evidence_bridge` = B1 `fchem-claim` + `fchem-packs`. B3 `fchem-structure` is dropped as an alias. |
| I-7 | Mixture closure: B1 says "closure tolerance"; B4 requires an exact checked sum on exact decimals or rationals, as does B3 ("rational arithmetic") | B1 §5.2 `fchem-formulation` | B1 is wrong here; adopt B4's exact rule. |
| I-8 | B2 `fchem-md` takes asupersync `Cx`; B2 `fchem-ladder` depends on "fs-ledger types". Both conflict with B1 (kernels Cx-free, I-2; fs-ledger is L3-class). Not a B4 defect, but B4's evidence bridge sits on B2's types. | B2 crate table | Resolved in B1 and B2 adjudication: kernels take a checkpoint closure; ladder types depend on fs-evidence/fs-qty only. |
| I-9 | R4 owner (fs-govern CR-07) and sequential statistics (fs-eproc) are not in B1's tier table | B1 §5.1 | Add them as a V0/L3 question (OPEN: their default closure) |

No incompatibility was found between B4 and FrankenSim's real code beyond the coating carrier naming (§3.6). B4's use of `ValidityDomain`, `PropertyUsageReceipt`, `ClaimClass` and `ObservationDataset` matches the source.

---

## 5. Lead re-verification (step 6)

B4's verdicts do not depend on this lead. It bears on B1 and on MOR_CASE E011, so I checked it.

| Claim in the lead | Check | Result |
|---|---|---|
| "two asupersync versions linked" exists only in FrankenSim's uncommitted `Cargo.lock` | `git show HEAD:Cargo.lock` and `git show 6383b27aa3:Cargo.lock`, `grep -A2 '^name = "asupersync"$'`; working tree likewise; `git status --short Cargo.lock` | **VERIFIED.** Committed lock (HEAD `0b3e064440` and `6383b27aa3`): **one** entry, `version = "0.6.2"`, with no `source` line, i.e. the path package. Working tree: **two**, `0.6.2` from the registry and `0.7.0` by path. Status `M Cargo.lock`. |
| a fresh resolution gives a single asupersync 0.7.0 | not re-run in-tree (it would write FrankenSim's lock) | **Consistent, not reproduced in-tree.** B1's out-of-tree probe with FrankenSim's patch resolved one 0.7.0; the same probe without the patch resolved **two** 0.7.0 package ids, one path and one registry (B1 X-B1-3). FrankenSim's own workspace carries the patch (`Cargo.toml:200-201`), so one 0.7.0 is the expected result. |
| fs-qty, fs-evidence, fs-matdb and fs-thermochem need no asupersync, only nightly for `generic_const_exprs` | crate manifests; B1 X-B1-2 | **VERIFIED**. The closure is 8 path packages with no asupersync; `#![feature(generic_const_exprs)]` appears only in `fs-qty/src/lib.rs:20`. |

Correction for the record: MOR_CASE E011 ("two versions are linked today") describes the **uncommitted working tree**. My own B1 X-B1-1 cites `Cargo.lock:117-120` and `:169-170` from that working tree, under the heading "working lock state". The committed lock is self-consistent at 0.6.2, but it is stale against the sibling checkout (0.7.0) and against `constellation.lock` (0.5.0).

---

## 6. Decisive premises the adjudicator must check (at most 8)

1. **A's kill, whole corpus.**
   - `grep -c '^property' data/matdb/seed-v1/dowsil-732-seven-day-cure/manifest.tsv` returns 6, with no storage, Tg or tack key.
   - `grep -lP "^property\tcompression_set\t" data/matdb/seed-v1/*/manifest.tsv` returns 7 packs, none a PU or PCM foam.
2. **Declared-axis containment.** `sed -n '/fn contains_coordinates/,/^    }/p' crates/fs-evidence/src/lib.rs` shows a query omitting a *declared* axis fails, while undeclared axes are unconstrained (`:472-473`).
3. **material_answer authority defaults.** `sed -n 1971,1995p crates/fs-matdb/src/query.rs` shows `discrepancy_rel: 0.0`, `in_domain: true` and an 8-byte provenance prefix.
4. **Color is a declaration.** `sed -n 1155,1160p crates/fs-evidence/CONTRACT.md`.
5. **Raw Color in sibling interfaces.** `grep -n 'pub color: fs_evidence::Color' analyses/B2_scale_ladder.md` and `grep -n 'Absolute .*color: Color' analyses/B3_gym.md`.
6. **R4 owner exists upstream.** `sed -n 224,230p crates/fs-govern/src/certificate_regimes.rs` (CR-07).
7. **Coating carrier.** `sed -n 18,26p crates/fs-material/src/coating.rs` (`varnish_*` keys), plus `ls -d data/matdb/seed-v1/varnish-*lammlein2021*` (6 packs).
8. **Lockfile lead.** `git -C …/frankensim show HEAD:Cargo.lock | grep -A2 '^name = "asupersync"$'` gives one entry (0.6.2, path); the working tree gives two.

---

## 7. Disposition table (step 7)

| ID | Target verdict | X1 disposition | Decisive evidence | What the plan should do |
|---|---|---|---|---|
| H-B4-A `bb-5uk` | KILL | **UPHOLD** | Whole-corpus key scan (§2.1): 0 flagship-relevant records for any decisive endpoint | Keep A as the matched-observation baseline. Drop the "same lookup identity" refuter; `MaterialStateId.process` distinguishes recorded states. |
| H-B4-B `bb-4dm` | KILL | **UPHOLD** (re-based) | `fs-matdb/CONTRACT.md:122-124`; `MATURITY_LEVELS.md:64`; fs-tribo adhesion exclusion. The contact counterexample is a level-split. | Cite the doctrinal refuter as decisive. Keep the bounded rank use under D, B2 `UseClass::Rank` and H-000. |
| H-B4-C `bb-l2c` | DOWNGRADE | **UPHOLD** | Order-reversal construction reproduces; WLF scope at `visco/temperature.rs:3-7` | As B4 says: a scalar clock is a null inside an admitted window |
| H-B4-D `bb-xaq` | SURVIVE (amended) | **UPHOLD + AMEND** | 59.5% of claims carry unknown-context axes (§3.1); raw `Color` in B2 and B3 (§3.3) | AdmittedColor across all passes; track refusal rate; B4.2 depends on B5 acquisition |
| Representation keys (`CandidateDesign` … `ObservationRef`) | DESIGN | **UPHOLD + AMEND** | I-2, I-3, I-4 | B2 `SlotClaim` and B3 `ObservationRecord` adopt B4's separate keys; achieved state is never an action |
| Admission chain (5 steps) | DESIGN | **AMEND** | `contains_coordinates` semantics; 3,805 `*_known` claims | Required-context axes go on cards first; consumer checks only for undeclared axes; pack linter enforces |
| Authority (AdmittedColor-only) | DESIGN | **UPHOLD** (becomes a plan-wide rule) | `fs-evidence/CONTRACT.md:1155-1159` | Enforce in B1 `fchem-claim`; xtask grep gate for `Color` outside the admission adapter |
| Durability ladder R0–R4 | DESIGN | **UPHOLD + AMEND** | fs-govern CR-07; fs-eproc Bernoulli CS; binomial floor of 59 units through the horizon | Bind R4 to CR-07 and R2 to fs-eproc; state the calendar floor (no "years" R4 before about 36 months) to B5 |
| Mechanism-change detection | DESIGN | **UPHOLD** | MR47 `:1460`; WLF scope | none |
| Coating journey | DESIGN | **AMEND** | `coating.rs:18-26`; 6 Lämmlein varnish packs | Name the carrier; generalize key names upstream or use `GeneralizedMaxwell`; never store PU spectra under `varnish_*` |
| Foam journey / compression set | DESIGN | **UPHOLD** (nit) | Methods pooled under one key (Parker ISO 815-1 vs Plastazote) | Separate `PropertyKey` per convention [U] |
| PCM cycling | DESIGN | **UPHOLD** | `phase/composite.rs:1-8`; `part-04.md:1859` | none |
| Receipts / cache key | DESIGN | **UPHOLD** | 8-byte prefix (`query.rs:1987-1991`) | Full hashes in lineage, as B4 says |
| Module split (`material`, `specimen`, `durability`, `evidence_bridge`) | DESIGN | **AMEND** | I-6 | Add `fchem-specimen` and `fchem-durability` to B1's map; one naming scheme across passes |
| Flagship malformed check | FACT/[U] | **UPHOLD** | Agrees with B1 §6 and B2 | Note: B1 called the Dahlquist criterion a "tack threshold"; B4 is right that it is a PSA wetting screen (E040 [U]). B1 should adopt B4's wording. |

**Net:** no B4 verdict is reversed. The attacks that landed are integration defects in B2, B3 and B1 that B4's rules expose. B4's representation is the strictest of the five passes, so the other passes' interfaces should be changed to fit it, not the reverse.
