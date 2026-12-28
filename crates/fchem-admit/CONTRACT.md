# fchem-admit

## Purpose and layer

L1 (Assayer), M0, crate 10 of §44.2: Sole AdmissionVerifier (ADR-004): Verified for model-free enclosures and deny-all
for Validated until independent evidence and receipts qualify.

Journey step served: all journeys, because every positive colour any journey prints passes through this crate's
admission or is refused here; first `J-B-01` (J0-network) / stoichiometry, colour `Verified` (BD-050.08's e2e,
`tests/e2e_stoichiometry.rs`).

Module families: [admit, enclosure, grant, policy, refusal, verifier].

`grant` holds no module at M0 (operation grants are BD-450's).

## Public types and semantics

- `Admitter`: the admitting authority. It owns P-FCHEM-ADMIT-1 and the in-memory receipt store (OPEN-CLM-03 default:
  D-005, K-VER live at M0 with in-memory recomputation receipts; ADR-004 as amended, §7.1, §53).
  - `admit_kver(&KVerRequest)` (K-VER, §7.1) admits `Verified{lo,hi}` for a Computed (`ModelSource::Rung`),
    definitional, `Absolute`, model-free claim. The claim's certificate must equal, bit for bit, the enclosure this
    crate recomputes from the `Definition`'s identity and the pinned input. It returns an `Admission`: the upstream
    `AdmittedColor` plus a `ClaimAdmissionHandle`.
  - `admit_evidence(&EvidenceRequest)` covers K-OBS and K-PROMO. It returns a typed refusal for every request at M0
    (OPEN-CLM-01 default).
  - `resolve(handle, claim, query)` re-resolves an admission at a use (§7.3). `revoke(receipt)` deactivates a receipt.
    `record(receipt)` reads a receipt. `reimport(frame)` never trusts authority read from bytes.
- `AdmissionRecord::independent_checks()` lists each attempted computation, including disagreements and unavailable
  comparisons. `effective_passes()` counts the largest subset of passing checks with disjoint implementation and
  table fingerprints (FW-58.04). A shared crate name, source tree or table digest prevents double counting.
  Each source tree hashes sorted crate-relative Rust paths under `src/` and the admission build script, each path
  followed by a zero byte and the file's raw BLAKE3 digest. The receipt id binds these entries and the compiler and
  target under row schema 2. Rebuilds can change the receipt id without changing the claim digest or policy.
  - For molar mass, `fchem-xcheck` parses the original formula and compares both exact rational endpoints in the
    requested unit. It has separate transcriptions of the same CIAAW and CODATA references. Neither those shared
    publications nor the shared Rust toolchain supplies independent evidence. This comparison does not cover
    outward rounding, isotope masses, physical samples or admission itself. Other families record K-VER alone.
  - An unavailable or disagreeing second check adds no pass. Requiring agreement for admission remains an owner
    decision (`fc-bd-001-froji`). P-FCHEM-ADMIT-1 still applies.
  - See `tests/independent_checks.rs::site_formulas_have_two_passes_in_either_unit` and
    `tests/independent_checks.rs::unsupported_isotopes_and_other_families_do_not_borrow_agreement`.
- `enclosure::cech_conflict` (FW-72.11): O(N) 1D Interval Cech 1-cocycle / Helly conflict witness over closed
  finite intervals on one `SpecimenId` (`fchem_claim::refs::measurement::SpecimenId`), returning either the overlap
  `[max_i lo_i, min_j hi_j]` or a minimal size-2 `ConflictWitness` (`H^1 != 0`) with private fields and read-only
  accessors.
- `enclosure::farkas` (FW-71.07) and `phase_tpd` (FW-72.05) check a supplied certificate and search for nothing:
  an exact rational feasibility or infeasibility witness, and a trial phase whose tangent-plane distance has a
  negative upper bound. A trial phase that fails the check is `NotProved`, which does not show the feed is stable.
  See `tests/farkas_kver.rs::independent_farkas_verifier_accepts_honest_and_rejects_all_planted_forgeries` and
  `tests/phase_tpd_kver.rs::asymmetric_polymer_solvent_and_ternary_witnesses_and_scope_refusal`.
- `enclosure::Definition` names the four K-VER families: `MolarMass` (atomic-weight intervals), `SimplexFraction` and
  `PuStoichiometry` (exact equivalent and stoichiometric ratios, G-VV-CG0-04), `ReactionBalance` (element and charge
  balance, G-VV-CG0-01) and `MassUnitConversion` (IW-05).
  - `recompute()` gives the exact `RationalInterval`, the `f64` interval of the family's runtime path (fs-ivl outward
    rounding for molar mass and mass conversion), the §45.5 semantics, and the conditional `Proposition`: family,
    definition id, table version (`None` when no table is used), predicate and input claims. The definition id frames
    a formula as its composition, so `H2O` and `OH2` share one id (domain tag v2; v1 framed the text as written).
  - `Recomputed::bound` is the §45.5 rule-5 claim a mint makes (`Semantics::bound_claim`): one bound step, `Proof`
    for exact rational arithmetic or `VerifiedInterval` for fs-ivl, over the definition's own input domain. K-VER's
    minting step checks it with `fchem-elements`' `require_sound_bound` before it records a receipt or builds an
    `AdmittedColor`; an unsound or foreign-domain bound refuses `FCHEM-CLM-BOUND-UNPROVEN` (BD-604.02's rule on
    BD-050's mint).
- `KVerRequest::new(claim, definition, policy)` and `EvidenceRequest::new(kind, policy, claim, purpose, chain)` build
  requests. A proposed colour is a private field, set only by `proposing(&Color)` (INV-CLM-01: no `fchem-*` public
  type exposes a raw `Color` field). `EvidenceRequest::new` gives what the requester has not stated its fail-closed
  default: dataset grade `Unknown` (A4 refuses it), empty regime and dataset, no pooled keys, no cited receipt.
- `admit::ClaimDigest` is the canonical claim digest, with nine per-field sub-digests: subject and state checkpoint;
  key (property and method); origin (model source and version, run); value and QoI; uncertainty (numerical and
  statistical certificates, sensitivities, declared `Estimated` colour); model evidence; provenance; form; quantity
  and provider maturity. It never covers the derived rung, nor authority, grants or dur, which `ChemClaim` does not
  carry.
- `ClaimAdmissionHandle` has private fields and only this crate issues one. It binds the receipt id, the claim digest
  and the `AdmittedScope` (decision kind plus the definition and table version a query must state). It carries no
  colour, and its JSON frame is one-way.
- `policy::{PolicyFingerprint, DecisionKind, POLICY_ID, POLICY_TEXT}`: `policy/P-FCHEM-ADMIT-1.md` (clauses A1-A13)
  hashed under its id; K-VER, K-OBS, K-PROMO.
- `verifier::evidence` types state a K-OBS or K-PROMO request: use (reference, anchor, holdout, scoring), provenance
  chain (root and steps), dataset grade, seal, nonce, acquisition commitment, pooled method keys, cited receipt.
- Model outputs stay `Estimated`: a model `Enclosure` (e.g. a Flory–Stockmayer interval root) is never `Verified`
  (`color_of`). A measurement is never `Verified`. Only this crate mints `Verified`, and nothing mints `Validated` at
  M0 (§6.0).
- Isotope-conditional molar mass (BD-551.04): `Definition::MolarMass` over an isotope-labelled formula (`[2]H`,
  §13.2) recomputes through `fchem_elements::isotope::molar_mass_claim` (labelled atoms from the pinned nuclide-mass
  table, unlabelled atoms from the standard intervals); `Definition::MaterialMolarMass { formula, unit, declared }`
  adds the material's `IsotopicDeclaration`, records it as an input claim (`declaration`) and refuses
  `FCHEM-ID-ISOTOPE-CONVENTION` where `fchem-elements`' predicate check does. Every molar-mass `Proposition` carries
  the table version and hash (`table`), the predicate text (`predicate`) and the structured predicate
  (`applicability`: kind, CIAAW wording, locator); an isotope-specific one carries `nuclide_table`, which also enters
  the admitted scope a query must state. An unlabelled `MolarMass` recomputes exactly as before.
- `admit::render` (BD-551.04, BD-551.05): `render(&AdmissionRecord)` is the only rendering of an admitted value and
  always carries `conditional_clause` (table version, predicate, nuclide table when present, input claims with kind,
  source and value) and `SCOPE_NOTE`; no record, admission or proposition type implements `Display` (a
  `compile_fail` doctest in `src/admit/render.rs`). G-ID-92's checks: `check_no_batch_value(Surface, &str)` (a
  `BATCH_LABELS` label anywhere fails; a receipt or journey-output rendering naming `Verified` needs the clause's three
  markers, and a JSON line with colour `Verified` needs string `table` and `predicate` fields and an `input_claims`
  array), `check_distinct_claims` (ordinary vs isotope-labelled recomputation) and `check_isotope_convention` (the
  outcome must be what the predicate decides, re-derived from the declaration and formula). Each returns a
  `G92Finding`.

## Invariants

- INV-CLM-02: the main workspace has exactly one FrankenChemistry `impl AdmissionVerifier`, in `fchem-admit`
  (`src/verifier/mod.rs`, on the private type `Gate`). Only `fchem-admit` calls `AdmittedColor::from_receipt` or issues
  a `ClaimAdmissionHandle`.
  - Checked by `tests/inv_clm_02.rs`: an alias- and re-export-aware scan of every member's non-test `src/`, with
    planted second impls.
  - Checked also by `cargo xtask check-color`'s `one-verifier` rule (BD-050.04), over every `fchem-*` package's rustdoc
    JSON with private items (non-test builds, re-exports and aliases resolved by rustdoc): exactly one impl, in this
    crate, on a non-public type; no `ClaimAdmissionHandle` type elsewhere, no public handle field, constructor or
    constructing trait impl here; and, by token scan, no `from_receipt` call outside this crate.
- ADR-004 (amended): `Verified` for model-free enclosures from M0. `Validated` is deny-all until a `ReceiptStore` and
  an independent acquisition commitment exist (OPEN-CLM-01).
- K-VER never trusts a caller's interval or colour. A widened, narrowed or shifted interval refuses. Every proposition
  is conditional on its table version, predicate and inputs; inputs keep their own kind and source (§7.1; D12).
- Every admission binds decision kind, declared colour payload, policy fingerprint and claim digest (§7.3).
  - Every use re-resolves the receipt, recomputes the digest and checks scope. Admission never changes the claim's
    digest.
  - A handle never transfers to another claim, including a composite: composition folds declared `Estimated` colours
    only (fchem-claim).
- P-FCHEM-ADMIT-1 is fixed per id. A revision gets a new id; tightening re-checks, loosening never re-admits silently.
- INV-ID-92 on the receipt (BD-551.04): every K-VER molar-mass receipt records the pinned atomic-weight table's
  version, hash and predicate, and an isotope-specific one the nuclide table; a K-VER index or ratio receipt lists its
  OH/NCO input claims with their own kind and source; an Unstated input refuses (no receipt is stored: no claim).

## Error model

The §29.6 CLM authority and use rows (owners `fchem-admit`, `fchem-claim`), plus `FCHEM-ID-POOLED-METHOD`. Every
refusal carries a reason and a ranked repair.

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-CLM-NO-ADMISSION` | a handle's receipt is unknown or does not match it (`unknown-receipt`); revoked (`revoked`); the claim's digest differs (`subject`, `key`, `origin`, `value`, `uncertainty`, `model`, `provenance`, `form`, `quantity`); the query misses the scope (`out-of-scope`); authority read from bytes (`deserialized`) | re-admit this exact claim; a handle authorizes only its claim, scope and receipt |
| `FCHEM-CLM-VERIFIER-DENY` | K-VER: a Measured, Calibrated, fitter or fitted-card claim, an Empirical quantity, a non-Absolute form, a model output or estimate (`color_of` not `Verified`), an interval not equal to the recomputed one, a value outside it; every K-OBS and K-PROMO request that reaches the final deny-all (OPEN-CLM-01) | state the recomputed enclosure; keep model outputs and measurements `Estimated` |
| `FCHEM-CLM-POLICY-MISMATCH` | the request names another policy fingerprint (A10) | re-issue under the current P-FCHEM-ADMIT-1 fingerprint |
| `FCHEM-CLM-RAW-COLOR` | a caller-supplied `Verified` or `Validated` colour in a K-VER, K-OBS or K-PROMO request, or in a re-imported frame (A-2; code owned by `fchem-claim`) | submit the claim, never a colour |
| `FCHEM-CLM-RUN-DERIVED-ANCHOR` | a Computed or Calibrated claim offered as an anchor (L2; INV-CLM-13) | anchor on a measured observation |
| `FCHEM-CLM-MISSING-ANCHOR` | a Measured anchor whose chain carries a latent-state-inference step, e.g. a source-reported ν_e (INV-CLM-13) | anchor on the observable the source measured |
| `FCHEM-CLM-SYNTHETIC-PROVENANCE` | a reference whose origin is not Measured, whose chain is rooted in a run receipt, virtual specimen or Shadow Lab world, or carries a fit, inference or prediction step (A8; L7) | reference an authenticated acquisition with an observational chain |
| `FCHEM-CLM-VVREG-CAP` | a dataset graded other than OriginalRaw (A4; L4) | retain and grade the original raw data through fs-vvreg |
| `FCHEM-ID-POOLED-METHOD` | observations pooled across method keys without a registered transfer model (L5) | keep method keys apart, or register a transfer model |
| `FCHEM-CLM-BOUND-UNPROVEN` | K-VER's minting step: the recomputation's bound claim has a weakest step other than `Proof`, `ExhaustiveDomain` or `VerifiedInterval`, a step over another domain, or `EmpiricalEstimate` semantics (§45.5 rule 5; rule and spelling from `fchem-elements`' `require_sound_bound`) | recompute with exact rationals or fs-ivl over the definition's own inputs; otherwise keep the value `Estimated` |
| `FCHEM-CLM-SEAL-AFTER-ACQUISITION` | a scoring request whose acquisition record predates the prediction seal (A1; L3) | seal before acquisition |
| `FCHEM-CLM-NONCE-PRESEAL` | a specimen nonce not derived from the sealed prediction body after the seal (A2; L3) | derive nonces from the sealed body after sealing |
| `FCHEM-CLM-NO-ACQUISITION-COMMITMENT` | any scoring request that passes A1 and A2: ledger order and checksums never bind acquisition time, and no commitment mechanism is approved at M0 (A3; A-1; L3) | wait for OPEN-CLM-01's approved commitment |
| recomputing crate's `FCHEM-ID-*` / `FCHEM-NUM-*` | a K-VER definition that cannot be recomputed (charged formula, isotope-bearing reaction, isotope label without a nuclide-table row, unbalanced reaction, malformed recipe) | correct the definition |
| `FCHEM-ID-ISOTOPE-CONVENTION` | `MaterialMolarMass` for a material declared outside the predicate without isotope data (an unlabelled atom of a modified element, or no element named), or declared normal over a labelled formula (BD-551.03/.04; raised through `fchem-elements`' predicate check, §29.6 owners `fchem-elements` with `fchem-admit`) | label every atom of each modified element, or declare the material normal if it is |
| `FCHEM-ID-UNKNOWN-ELEMENT` | a molar-mass definition over an element without a standard atomic weight, or an isotope label without a row in the pinned nuclide-mass table (BD-551.02; OPEN-DATA-13) | use a weighted element or a rowed nuclide |
| `FCHEM-GYM-WITNESS-SCOPE` | zero-solver Farkas / primal simplex verifier (`enclosure::farkas`) invoked with a blank declared scope label, empty/ragged matrix, or mismatched witness/dual vector dimensions (`FW-71.07`); or the tangent-plane verifier (`phase_tpd`) given compositions that do not fit its Flory-Huggins model (`FW-72.05`) | declare the exact linear recipe family scope and matching matrix/vector dimensions, or supply compositions that match the model |

Not raised at M0, because deny-all subsumes them: `FCHEM-CLM-OUT-OF-REGIME`, `-NO-RAW`, `-INSUFFICIENT-CLUSTERS`,
`-MATURITY`, `-SELECTION-NOT-COVERED`, `-OBSERVATION-USE` and `-EXPOSED-BENCHMARK`. `FCHEM-CLM-BOUND-UNPROVEN` is
raised (above) since K-VER's mint calls the bound rule. `FCHEM-CLM-UNSTATED-UNCERTAINTY` is raised by `fchem-claim`.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

Per operation (§45.5). "cross-isa" fails closed to `same-isa` / `DeterministicPerIsa` on the §45.4 `OPEN-SUB-102`
single-ISA branch.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `PolicyFingerprint::{of, current, id, display, b3}`, `DecisionKind::{as_str, parse}` | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `Definition::{id, family}`, `ClaimDigest::{of, field, first_difference, hex}` | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `AdmissionRecord::{independent_checks, effective_passes}` and receipt identity with the recorded build inputs | ExactValue | none | same-isa | none | fixed source, tables, compiler and target |
| `Definition::recompute`, `Admitter::admit_kver` for `SimplexFraction`, point-input `PuStoichiometry`, `ReactionBalance`, point `MassUnitConversion` (exact rational; outward `f64` rendering) | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `Definition::recompute`, `Admitter::admit_kver` for `MolarMass` and interval `MassUnitConversion` (fs-ivl outward rounding), and `PuStoichiometry` over input ranges (an exact rational interval; §45.5 rule 3, PD-483) | CertifiedEnclosure | VerifiedInterval | cross-isa | none | shown: rch worker ISA |
| `Admitter::{resolve, revoke, record, reimport}`, `AdmittedScope::admits`, `Query`, `ClaimAdmissionHandle::{receipt, claim, scope, to_json}` | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `Admitter::admit_evidence` (K-OBS, K-PROMO: always a typed refusal at M0) | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `KVerRequest::{new, proposing}`, `EvidenceRequest::{new, proposing}`, `Semantics::{numerical, provenance, bound_claim}` (structural; no arithmetic) | ExactValue | Proof | cross-isa | none | shown: rch worker ISA |
| `Definition::recompute`, `Admitter::admit_kver` for `MaterialMolarMass` and isotope-labelled `MolarMass` (fs-ivl outward rounding over standard and nuclide-mass intervals; BD-551.04) | CertifiedEnclosure | VerifiedInterval | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |
| `admit::render::{render, conditional_clause, check_no_batch_value, check_distinct_claims, check_isotope_convention}`, `Surface::as_str` (BD-551.04/.05; text and structure, no arithmetic) | ExactValue | Proof | cross-isa (fails closed to same-isa until OPEN-SUB-102) | none | shown: rch worker ISA |

## Cancellation behavior

Synchronous and bounded: no async operation, no I/O, no polling. Each recomputation is one bounded call into
`fchem-elements`, `fchem-formula` or `fchem-formulation` under their own size caps. For molar mass the verifier
also passes the accepted input to `fchem-xcheck` once, before issuing the receipt.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root with zero `allow(unsafe_code)` in first-party source (INV-SUB-08; §44.5).

Trusted boundary: Rust `std` and the dependencies declared in `registries/trusted-boundary.toml` (§44.5). Direct
dependencies include `fchem-claim`, `fchem-elements`, `fchem-formula`, `fchem-formulation`,
[`fchem-xcheck`](../fchem-xcheck/CONTRACT.md) and FrankenSim `fs-evidence` at the pinned rev (FD-02).
The build script uses the pinned `fs-blake3` to identify the sources and embedded tables.

## Feature flags

None. Dev-only: tests enable `fchem-claim`'s `admission-fixtures` feature to build `Measured` fixtures. No production
build enables it, and it disables no check.

## Conformance tests

| Gate | Planted defect | Planted tests | Honest tests |
|---|---|---|---|
| G-CLM-04 (L2-L7, ν_e anchor) | L2 run-derived anchor `FCHEM-CLM-RUN-DERIVED-ANCHOR`; L3 `FCHEM-CLM-SEAL-AFTER-ACQUISITION` / `FCHEM-CLM-NONCE-PRESEAL` / `FCHEM-CLM-NO-ACQUISITION-COMMITMENT`; L4 `FCHEM-CLM-VVREG-CAP`; L5 `FCHEM-ID-POOLED-METHOD`; L6 `FCHEM-CLM-RAW-COLOR`; L7 `FCHEM-CLM-SYNTHETIC-PROVENANCE` / `FCHEM-CLM-NO-ADMISSION`; ν_e anchor `FCHEM-CLM-MISSING-ANCHOR` | `tests/g_clm_04_forgeries.rs::forgery_arms_refuse_with_their_codes_and_honest_molar_mass_admits` | same test, honest molar-mass arm |
| G-CLM-04 (L12) | handle reused on a changed value, method, model version or checkpoint, or after revocation, at every boundary: `FCHEM-CLM-NO-ADMISSION` | `tests/g_clm_04_l12.rs::l12_transfer_and_revocation_refuse_at_every_boundary`, `tests/g_clm_04_l12.rs::no_mutation_or_revocation_admits_at_any_boundary` | `tests/g_clm_04_l12.rs::l12_transfer_and_revocation_refuse_at_every_boundary` (honest arm per boundary) |
| G-GYM-09 (A-1, M0 arm) | measurement acquired before the seal, ingested after, valid checksum and ledger order: `FCHEM-CLM-NO-ACQUISITION-COMMITMENT` | `tests/a1_late_ingest.rs::a1_late_ingested_pre_seal_measurement_is_refused` | same test, honest controls |
| G-CLM-02 (A-2, fchem-admit arm) | caller-minted `Color::Validated` at K-VER, K-OBS, K-PROMO, re-import and the verifier gate: `FCHEM-CLM-RAW-COLOR` | `tests/a2_raw_color.rs::a2_caller_minted_validated_is_rejected_at_every_boundary`, `src/verifier/tests.rs::gate_accepts_only_its_own_active_kver_receipt` | same tests, honest controls |
| INV-CLM-02 | a second impl, directly, through a re-export, through an alias, in a test-named crate; an outside `from_receipt`; an outside handle literal | `tests/inv_clm_02.rs::exactly_one_verifier_in_the_workspace_and_planted_ones_fail` | same test, workspace and controls |
| K-VER (D-005) | widened, narrowed or shifted interval; model Enclosure; measured, calibrated, fitter, empirical, non-Absolute claims: `FCHEM-CLM-VERIFIER-DENY` | `tests/kver.rs::caller_intervals_models_and_measurements_are_refused`, `tests/kver.rs::only_the_recomputed_interval_admits` | `tests/kver.rs::honest_claims_in_all_four_families_admit` |
| GR-7 and IR-2 over live handles (BD-075.07) | an interval K-VER never admitted; a handle this verifier did not issue, or has revoked, or one offered for another claim | `tests/gr7_ir2_live_kver.rs::a_wrong_interval_and_handles_not_in_force_fail_the_comparison` | `tests/gr7_ir2_live_kver.rs::gr7_and_ir2_over_live_handles_give_the_fixture_results` |
| §45.5 rule 5 on the K-VER mint (BD-050.03; BD-604.02's rule) | the CH4 recomputation re-declared with only an `EmpiricalBenchmark` bound step, a `DifferentialHighPrecision` step, an empirical step after its `VerifiedInterval` one, a step over another domain, or `EmpiricalEstimate` semantics: `FCHEM-CLM-BOUND-UNPROVEN`, nothing stored or issued | `src/verifier/tests.rs::mint_refuses_an_unsound_bound_and_mints_the_declared_one` | same test (the declared `VerifiedInterval` bound mints); `tests/kver.rs::honest_claims_in_all_four_families_admit`; `tests/e2e_stoichiometry.rs::j0_network_stoichiometry_is_admitted_verified_through_kver` |
| A10; K-OBS and K-PROMO deny-all | another fingerprint: `FCHEM-CLM-POLICY-MISMATCH`; any K-OBS or K-PROMO request | `tests/verifier.rs::fingerprint_mismatch_refuses_and_honest_fingerprint_passes`, `tests/verifier.rs::every_kobs_and_kpromo_request_is_denied`, `tests/verifier.rs::kobs_and_kpromo_deny_every_request` | `tests/verifier.rs::fingerprint_hashes_the_checked_in_policy_text` |
| §7.3 claim binding | any covered-field mutation, revocation, out-of-scope query, serialized handle | `tests/handle.rs::handle_admits_only_its_bound_claim`, `tests/handle.rs::revocation_and_scope_refuse_with_their_cause`, `tests/handle.rs::readmission_after_round_trip_matches_and_frames_never_admit` | `tests/handle.rs::digest_covers_the_named_fields_only` |
| J-B-01 stoichiometry (e2e) | a colour other than `Verified`, or a receipt missing table version, predicate or inputs | `tests/e2e_stoichiometry.rs::j0_network_stoichiometry_is_admitted_verified_through_kver` | same test |
| G-ID-92 isotope convention (BD-551.05) | an enriched lot (declared modified in H) without isotope data given a standard molar mass by a path that drops the declaration; a refusal under another code | `tests/g_id_92.rs::g_id_92_isotope_convention_planted_standard_mass_for_an_enriched_lot_fails` | `tests/g_id_92.rs::g_id_92_isotope_convention_honest_enriched_lot_is_refused` (asserts `FCHEM-ID-ISOTOPE-CONVENTION`) |
| G-ID-92 distinct claims (BD-551.05) | ordinary and `[2]H` 1,4-butanediol sharing one claim (labels dropped before pricing); a labelled claim without its nuclide table or predicate | `tests/g_id_92.rs::g_id_92_distinct_claims_planted_shared_claim_fails` | `tests/g_id_92.rs::g_id_92_distinct_claims_honest_labelled_butanediol_is_distinct` |
| G-ID-92 no batch value (BD-551.05; the `fchem.passport.v1` arm is re-checked in BD-100, M1) | a K-VER index over measured OH numbers rendered as a verified batch value, or without its conditional clause, as a receipt, a JSON-lines event or journey output (the J-B-01 stage's pre-BD-551 wording among them) | `tests/g_id_92.rs::g_id_92_no_batch_value_planted_renderings_fail` | `tests/g_id_92.rs::g_id_92_no_batch_value_honest_conditional_renderings_pass` |
| BD-551.04 receipts | a receipt without table version, hash or predicate; an index without its OH/NCO input claims; an Unstated input admitted | `tests/kver_receipt.rs::a_kver_index_receipt_keeps_its_oh_nco_input_claims_and_an_unstated_input_gives_no_claim` | `tests/kver_receipt.rs::a_kver_molar_mass_receipt_names_table_version_hash_and_predicate`, `tests/kver_receipt.rs::the_rendering_helper_conditions_every_kver_value`, `tests/kver_receipt.rs::every_kver_receipt_names_the_loaded_pack_for_random_formulas` |
| J-B-01 stoichiometry, isotope-conditional (e2e, BD-551.06) | a printed K-VER value without table version or predicate (a line stripped of its table) | `tests/e2e_stoichiometry_isotope.rs::j0_network_stoichiometry_prints_table_version_and_predicate_for_every_kver_value` | same test |

Read back by `tests/contract_readback.rs::contract_names_existing_tests_codes_and_gates`: every test named above exists
and is not ignored, every code above is one the crate spells, and the owned-gate rows below match BD-049's table.

| Owned gate | Owner(s) | Planted defect | Live (bead) |
|---|---|---|---|
| G-CLM-04 admission liveness | `fchem-admit` | Forgeries L2–L7; L12 handle reuse; a source-reported ν_e as an anchor (`FCHEM-CLM-MISSING-ANCHOR`) | M0 K-VER and refusals (BD-050); M2 K-OBS (BD-151); M4 K-PROMO |
| G-ID-92 isotope-conditional mass | `fchem-elements`, `fchem-admit` | A K-VER index printed as a verified batch value | M0 (BD-551) |
| G-GYM-09 late-ingest attack, acquisition witness (A-1) | `fchem-gym`, `fchem-ledger`, `fchem-admit` | A measurement acquired before the seal but ingested after | M0 `fchem-admit` refusal fixture (BD-050, A-1); M1 ledger-order refusal fixture (BD-104); M2 both arms (BD-157) |
| G-CLM-05 ER-V promotion per regime | `fchem-admit` | — | M4 |
| G-CLM-72 endpoint scope | `fchem-claim`, `fchem-admit` | PD-172 | M2 fixture (BD-459); M4 |
| G-CLM-100 authority boundary | `fchem-cli` (`fchemd`), `fchem-admit` | Unauthorised ingest (`FCHEM-SUB-PRINCIPAL-DENIED`); stale capability (`FCHEM-SUB-CAPABILITY-STALE`) | M1 (BD-608); the OS arm only after OPEN-OWN-100 chooses strong separation |
| G-VV-CG5-01; G-VV-CGO-01 | every crate | PD-39; PD-60 | M0 |

## No-claim boundaries

- No admitted value is an experimentally verified batch property. A K-VER value is exact only given its table
  version, predicate and stated inputs, which keep their own uncertainty and origin (G-ID-92 is BD-551's).
- Nothing here mints `Validated` at M0. Upstream `AdmittedColor` is capability-gated, not cryptographically
  unforgeable (§6.2 FACT). Receipts live in memory only (OPEN-CLM-03), so a handle does not survive the process and
  authority read from bytes is never honoured.
- A positive colour without a claim-bound admission is KILL-CLM-01 (G-CLM-04).
- Admission does not fix fs-evidence's cross-axis lift (fc-bd-047-h76): `Validated ⊕ Estimated` composes to infinite
  dispersion, while `Verified ⊕ Estimated` adds a finite relative half-width. It is unreachable at M0, because nothing
  mints `Validated` and composition reads declared colours only. It is recorded by
  `tests/g_clm_04_l12.rs::admission_never_enters_composition_and_the_cross_axis_case_is_recorded` for BD-151.
- No physical validity, regime coverage or predictive guarantee is claimed: K-OBS and K-PROMO are deny-all.
- The bound rule on the K-VER mint judges the declared bound provenance of the recomputation's arithmetic, not whether
  a proof is correct; every family today recomputes with exact rationals (`Proof`) or fs-ivl (`VerifiedInterval`).
- BD-551: a molar-mass K-VER value holds under the pinned atomic-weight table (version, hash), its normal-material
  predicate and, for labelled atoms, the pinned nuclide table; an index holds given its stated inputs. G-ID-92's checks
  police labels on the renderings handed to them; they do not scan surfaces nobody passes them, and the `gate_evidence`
  record needs the ledger (BD-063). No grant is issued from these receipts (BD-450).
