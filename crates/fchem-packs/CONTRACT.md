# fchem-packs

## Purpose and layer

L1, M0, crate 11: Licence tiers, quarantine firewall, NL lints, CorpusSeal, MVC manifests and matdb-compatible
emitters (§32, §33; §44.2 row 11; ADR-016.13). Group Stockroom (WP-08). fchem edges: `fchem-registry`, `fchem-claim`;
FrankenSim edges at the pinned rev `dca8bbb8`: `fs-matdb`, `fs-evidence`, `fs-qty`, `fs-blake3` (no crates.io
dependency). Binary: `fchem-pack`.

Journey step served: all journeys read packs through the seal; first `J-A-01 / J0-touch identity stage` (stage-2 cards
resolve under the seal; BD-052.11, `tests/e2e_touch_identity.rs`).

Module families: [emit, import, licence, lint, manifest, pack, quarantine, refusal, seal].

## Public types and semantics

- `licence`: `LicenseTier` (fchem-registry's interim §33.2 enum, re-exported: one type for one concept), `placement`
  → `Placement` (`data/chemdb`, `data/chemdb/sharealike`, `quarantine`), `parse_tier`, `FactsCap` (≤ 32 claims per
  source document under T-FACTS), `HardReject` (PoLyInfo, MatWeb, CAMPUS, UL Prospector), `check_source`,
  `check_co_pack`. A tier is a placement profile and grants no purpose (§33.2; OPEN-DATA-07; BD-550 re-bases tiers on
  `RightsRecord`s).
- `licence::map`: `LicenceMap` reads `data/chemreg/licence-map.toml` as committed (BD-013.01; never regenerated here).
  `resolve(s)` gives the proposed tier only when ≥ 2 distinct curators attribute the row, each with a non-blank
  rationale; otherwise, and for any string not byte-equal to a key, T-QUARANTINE (`Resolution::{Applied, Unsigned,
  Unmapped}`). An attribution is recorded, not an authenticated signature (§47.3, §47.7 rule 4).
- `quarantine`: `QuarantineStore::admit` writes a T-QUARANTINE pack only under `quarantine/<pack_id>/` with a
  `QuarantineReceipt` (locator, BLAKE3 of the composite and of each file, derived receipt ids); `check_destination`,
  `check_tracked` (over a `git ls-files` listing the caller supplies), `missing_ignores`.
- `pack`: `PackId` (NL-02), `check_lineage` (append-only, `-r<n>` with a `supersedes` link), `PackKind`, `PackRole`,
  `CompositeManifest` (`COMPOSITE`, canonical TSV), `RightsExt`, `sidecar_text` (`fchem.sidecar.v1`).
- `pack::units`: runtime unit parsing with exact rational scales (`kcal` = 4184 J, `Å` = 1e-10 m), `to_si`,
  `from_si`, `si_unit`, `parse_number`.
- `emit`: `EmitRequest` → `emit` → `EmittedPack` (TSV, compiled `NormalizedPack`, sidecar, rights and further
  extensions, optional `NormalizedMaterialCardPack`, `COMPOSITE`); `place` (append-only, refuses NL-03 targets and
  T-QUARANTINE).
- `emit::material_tsv`: the `material-tsv-v1` reader (manifest v1–v3, `observation`/`scalar`/`uncertainty`/`validity`)
  and writer (manifest v1, coherent SI, content-ordered ids).
- `lint`: `check_role` (G-DATA-01: observation/reference packs take `Measured` origins only, calibrated cards
  `Calibrated` only; takes a `ClaimOrigin`, so `Measured` needs fchem-claim's ingest capability), `check_consumer`
  (INV-DATA-07), `check_not_frankensim` (NL-03), `check_not_chemdb` (INV-DATA-05).
- `seal`: `Partition` (`data/chemdb`, `data/chemdb/models`, `data/chemdb/sharealike`), `SealedCorpus::scan`,
  `open_pack`, `seal_digest`, SEAL file text, `check_seal_file`, `write_seal_file`, `resolve`.
- `manifest`: `MvcManifest` of `MvcRow` (§34.5 minimal fields: pack_id, claim_id, tier, typed_root, uncertainty
  status, event_id, target_class, seal_digest); `counted` and `incomplete`.
- `import`: provisional `UpstreamLock` (`fchem.upstream-lock.v1`; BD-181 owns the real one), `verify_binary`,
  `verify_compiled`, `compile_upstream`, `locate_frankensim`, `read_seed_pack` (OPEN-DATA-10 default over
  `SEED_TG_PACKS`), `Parity`, `g_data_05_green`.
- `import::rekey` (BD-055.04–.06; §8.5, §30.6): re-key on read of the five `seed-v1` Tg rows through the
  `data/chemreg/rekey/` `rekey.v1` records. `UpstreamPackRef` (FrankenSim rev, pack id, compiled content hash);
  `SourcePack::{read_seed, from_tsv}` (pinned bytes kept untouched; `rows`, `compiled_key`); `Rekeyer::{new, read,
  lookup, apply_rows, invert, inverse_row}` over `Image` (target key, added axes, source label) and `Preimage` (pack,
  claim id, original key); `RekeyView::{claims, anchors_created, check_offer}`; `RekeyedClaim`; `KeyedRow`;
  `injectivity_collisions`; `evaluate_kill_id_01`, `KillStatus::{measured, encode, parse}` (`fchem.kill-status.v1`),
  `rekey_gated` (`RekeyOutcome::{Applied, Blocked}`), `KILL_ID_01_FALLBACK`; `SealedRekeys::{seal, open, resolve}`.
  `import::read_seed_files` returns a seed read with its pinned files.
- `fchem-pack seal | resolve | licence | tracked | parity | import-upstream`.

Nothing here computes a property value, so nothing here emits an epistemic colour or mints `Verified` or `Validated`
(§6.0); model outputs stay `Estimated` claims elsewhere and never enter a chemdb observation pack.

## Invariants

- NL-01 (§7.4; G-DATA-01): an observation or reference pack carries only `Measured`-origin values; a `Computed` or
  `Calibrated` value refuses `FCHEM-DATA-ROLE-DESTINATION`. The origin is bound into the sidecar and the seal tuple.
- NL-02: pack ids are `fchem-<family>-<slug>[-r<n>]`, ASCII `[A-Za-z0-9._-]`, ≤ 128 bytes.
- NL-03: nothing is written under a `frankensim*` directory or any `data/matdb` directory.
- NL-04: the licence map is read as committed; unmapped or unsigned strings are T-QUARANTINE (INV-DATA-09); hard
  rejects refuse.
- NL-05 / §33.2: T-QUARANTINE bytes live only under `quarantine/` (gitignored); T-SHAREALIKE only in its own partition
  and seal, never co-packed with T-OPEN; T-FACTS ≤ 32 claims per source document across a partition.
- NL-08 / §32.7: every pack carries `fchem.sidecar.v1` (origin, role, wire version, consumer).
- INV-DATA-05: upstream packs compile into `cache/upstream/<rev>/`, never into `data/chemdb`.
- INV-DATA-06: emitted bytes depend only on the request, never on the destination.
- INV-DATA-07: every emitted pack names a consumer.
- §32.8: packs are append-only; a correction is a new id or a `-r<n>` revision with a `supersedes` link.
- §32.8 seal: `CorpusSeal` = BLAKE3 (domain `org.franken-chemistry.packs.corpus-seal.v1`) over tuples `(pack_id,
  content_hash, composite_manifest_digest, kind, origin, role, wire_version)` sorted by pack id; the composite digest
  is recomputed from the part bytes on disk (sidecar, rights and every semantic extension included).
- emit → `NormalizedPack` → emit is byte-identical for the M0 subset; content outside it refuses instead of being
  dropped.
- §8.5 (BD-055.04): the re-key map `(pack, claim id, original key)` → `(target key, added axes, source label)` is
  injective, one record per `(pack, claim id)`; its inverse gives back the row bytes and the claim id; re-applying it
  changes nothing. INV-ID-07: the source bytes are never edited. INV-ID-03: every added axis is carried as its record
  states it, never dropped or zero. A re-key creates no observation, anchor or colour, and an offer of re-keyed rows
  as a pack refuses (NL-03, INV-DATA-05, NL-01, NL-02 via `RekeyView::check_offer`).
- KILL-ID-01 (BD-055.05): a fired kill blocks the re-key and serves Tg rows only through the legacy key; its status
  keeps `test_disposition`, `scientific_conclusion` and `portfolio_action` as three fields (§54.0 rule 7).

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-DATA-ROLE-DESTINATION` | A `Computed`/`Calibrated` value emitted as an observation or reference scalar; a non-`Calibrated` calibrated card; a role in the wrong partition | Keep the value as an `Estimated` claim, or emit a calibrated card to `data/chemdb/models/` |
| `FCHEM-DATA-EXTENSION-MISSING` | A §32.11 extension absent, unnamed, or not matching its recorded digest | Re-emit the pack with its extensions |
| `FCHEM-DATA-EMIT-FAMILY-LIMIT` | A family, manifest version, record or quantity kind outside the M0 subset | Use a family that carries it (BD-127) or drop the record |
| `FCHEM-DATA-EMIT-GRAMMAR` | A field violating `material-tsv-v1` grammar (identifier, unit, number, record shape) | Correct the named field |
| `FCHEM-NUM-NONFINITE` | A number not finite in f64 | Write a finite value |
| `FCHEM-NUM-OVERFLOW` | A unit scale or converted value beyond its representation | Use a unit nearer the magnitude |

Owned and not yet raised: `FCHEM-DATA-AXES-MISSING` (BD-126), `FCHEM-DATA-RIGHTS-PURPOSE` (BD-550),
`FCHEM-DATA-LINEAGE-AUDIT-MISSING` (BD-122). The row's other owners keep theirs: `fchem-cli`
(`FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE`), `fchem-formulation` and `fchem-vv`.

Typed refusals with no §29.6 code (catalogue gap, reported to the lead; `Rule::code()` is `None`, logs carry
`refusal: null` and the rule name): hard reject, T-FACTS cap, co-pack, quarantine placement, NL-02 pack id,
append-only, consumer missing (INV-DATA-07), FrankenSim tree (NL-03), chemdb copy (INV-DATA-05), upstream hash,
upstream binary, licence map, outside the seal, corpus layout, io.
Re-key (BD-055.04–.05) adds one uncatalogued rule, `Rule::Rekey` (§8.5/§30.6 re-key): an invalid `rekey.v1`
record, two records on one row, a record matching no row or two rows, key-spelling drift, a non-injective record set,
an `anchor_eligible` record on the legacy key or a method-unstated row, and a malformed or merged KILL-ID-01 status
record. A row with no sealed record, or a record set that does not open under its pinned seal, refuses
`Rule::OutsideSeal`.

## Determinism class

Rows follow §45.5 as text until BD-604's typed properties land. Portability is the ISA the tests ran on.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `licence::{placement, parse_tier, check_source, check_co_pack}`, `FactsCap::admit`, `HardReject::detect` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `LicenceMap::{parse, load, resolve, digest}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `QuarantineStore::admit`, `QuarantineReceipt::encode`, `check_destination`, `check_tracked`, `missing_ignores` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `PackId::parse`, `check_lineage`, `CompositeManifest::{encode, parse, digest_with}`, `RightsExt::{encode, parse}`, `sidecar_text` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `units::{parse_unit, si_unit}` (exact rational scales and dimensions) | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `units::{parse_number, to_si, from_si}` | BoundedApproximation (≤ 2 IEEE-754 roundings: scale to f64, then one product or quotient; exact when the unit is coherent) | Proof (correctly rounded parse and operations) | cross-isa | none | shown: rch worker ISA |
| `material_tsv::{read, write}`, `emit::emit`, `emit::place` | ExactValue (bytes; values pass through `to_si`) | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `lint::{check_role, check_consumer, check_not_frankensim, check_not_chemdb}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `SealedCorpus::{scan, seal_text, check_seal_file, write_seal_file, resolve}`, `open_pack`, `seal_digest` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `MvcManifest::{push, encode, decode, counted, incomplete}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `import::{read_seed_pack, verify_binary, verify_compiled, compile_upstream, UpstreamLock::{encode, parse}, g_data_05_green}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `import::rekey::{Rekeyer::{new, read, lookup, apply_rows, invert, inverse_row}, SourcePack::{read_seed, from_tsv}, injectivity_collisions, SealedRekeys::{seal, open, resolve}}` (re-key on read and the inverse map; BD-055.04) | ExactValue | Proof | same-isa (cross-isa declared; fails closed to same-isa on the §45.4 / OPEN-SUB-102 single-ISA branch: shown on one ISA) | none | shown: rch worker ISA |
| `import::rekey::{evaluate_kill_id_01, rekey_gated, KillStatus::{measured, encode, parse}, RekeyView::check_offer}` | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |

## Cancellation behavior

No async operation yet: every operation is synchronous and bounded by its input (a partition scan reads each pack
once). `compile_upstream` waits for the pinned xtask child process; it has no cancellation hook at M0.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root and the binary root, with zero `allow(unsafe_code)` in first-party source
(INV-SUB-08; §44.5).

Trusted boundary: Rust `std` and the dependencies declared in `registries/trusted-boundary.toml` (§44.5).

## Feature flags

None. Tests enable fchem-claim's `admission-fixtures` on a dev-dependency only, to obtain `Measured` origins (there is
no production ingest issuer until BD-151); the library never sees that feature.

## Conformance tests

Live rows (BD-052):

| Gate | Planted defect | Planted test | Honest control |
|---|---|---|---|
| Tiers (BD-052.01) | 33rd T-FACTS claim from one source; hard-reject sources; T-SHAREALIKE beside T-OPEN | `tests/tier.rs::thirty_third_claim_from_one_source_is_refused`, `tests/tier.rs::each_hard_reject_source_is_refused`, `tests/tier.rs::sharealike_co_packed_with_open_is_refused` | `tests/tier.rs::each_tier_places_per_33_2`, `tests/tier.rs::facts_cap_accepts_exactly_counts_at_or_under_32` |
| Licence map (BD-052.02) | One curator, a curator named twice, a blank rationale; perturbed keys; malformed maps | `tests/licence_map.rs::rows_without_two_distinct_attributed_curators_are_not_applied`, `tests/licence_map.rs::any_string_not_byte_equal_to_a_signed_key_is_quarantine`, `tests/licence_map.rs::malformed_maps_refuse` | `tests/licence_map.rs::committed_map_resolves_as_the_independent_python_reading`, `tests/licence_map.rs::unmapped_string_is_quarantine` |
| Quarantine (BD-052.03) | A T-QUARANTINE pack in data/chemdb; a staged quarantine/cache/evidence path | `tests/quarantine.rs::planted_quarantined_pack_in_chemdb_is_refused`, `tests/quarantine.rs::staged_quarantine_file_is_caught` | `tests/quarantine.rs::quarantined_bytes_never_leave_quarantine` |
| Seal tamper (BD-052.04) | One-byte tamper, re-tier with unchanged bytes, covariance-only change; non-fchem and over-long ids; supersede without a link; stray file; missing extension | `tests/seal.rs::tamper_retier_and_covariance_change_each_change_the_seal`, `tests/seal.rs::pack_ids_follow_nl_02_and_lineage`, `tests/seal.rs::deleted_extension_and_stray_file_refuse` | `tests/seal.rs::seal_is_independent_of_file_order`, `tests/seal.rs::fchem_pack_seal_writes_checks_and_resolves` |
| MVC manifest (BD-052.06) | A row without a typed root counted; duplicate or non-canonical rows | `tests/mvc.rs::rootless_row_is_incomplete_and_never_counted` | `tests/mvc.rs::manifest_round_trips_all_minimal_fields`, `tests/mvc.rs::encode_decode_encode_is_identity` |
| Upstream import (BD-052.07) | Compiled content-hash mismatch; unpinned binary (refused before execution); cache in data/chemdb; tampered seed source | `tests/import.rs::planted_compiled_hash_mismatch_refuses`, `tests/import.rs::pinned_binary_mismatch_refuses_before_execution_and_chemdb_is_refused`, `tests/import.rs::tampered_seed_source_is_refused` | `tests/import.rs::seed_packs_are_parity_unverified_and_g_data_05_is_red`, `tests/import.rs::stand_in_binary_exercises_exec_and_verify_plumbing` |
| Emit round trip (BD-052.08) | No consumer (INV-DATA-07); a target in FrankenSim's tree (NL-03); records outside the M0 subset | `tests/emit.rs::emit_without_consumer_or_into_frankensim_is_refused`, `tests/emit.rs::records_outside_the_m0_subset_refuse_with_family_limit` | `tests/emit.rs::emit_normalized_pack_emit_is_byte_identical`, `tests/emit.rs::seed_packs_round_trip_and_emit_identically_to_every_destination` |
| G-DATA-01 LAUNDER (BD-052.09) | A rung output (Computed or Calibrated) emitted as a `material-tsv-v1` observation scalar | `tests/launder.rs::rung_output_emitted_as_observation_scalar_blocks_the_pack` | `tests/launder.rs::measured_card_emits_and_round_trips`, `tests/launder.rs::only_measured_origins_emit_as_observation_scalars` |
| G-VV-CG3-04 (BD-052.10) | PD-29, kcal read as kJ, through the pack read path | `tests/cg3_04.rs::planted_pd29_is_caught_through_the_pack_read_path` | `tests/cg3_04.rs::three_unit_systems_agree_within_4_ulp`, `tests/cg3_04.rs::seeded_values_round_trip_within_4_ulp_per_conversion` |
| E2e J0-touch identity (BD-052.11) | A card outside the seal | `tests/e2e_touch_identity.rs::every_stage_2_card_resolves_under_the_seal` | `tests/e2e_touch_identity.rs::every_stage_2_card_resolves_under_the_seal` |
| Re-key on read (BD-055.04) | Compiled- or source-spelling drift, an unread pack, one record on two rows or two on one, a compiled key naming two claims, a stray image; offers of the view as a pack (NL-03, INV-DATA-05, NL-01, NL-02, NL-08) | `tests/rekey.rs::rekey_unit_planted_spelling_drift_unread_pack_and_double_match_refuse`, `tests/rekey.rs::rekey_unit_built_no_laundering_checks_refuse_every_offer_of_the_view_as_a_pack` | `tests/rekey.rs::rekey_unit_inverse_reproduces_each_row_and_claim_id`, `tests/rekey.rs::rekey_unit_each_claim_carries_exactly_its_records_axes_and_label`, `tests/rekey.rs::rekey_property_injectivity_idempotence_and_unchanged_source_over_seeded_record_sets` |
| G-ID-02 (BD-055.05) | A re-key that drops `*_known` axes: the row-3 record without `heating_rate_known [0,0]`; an apply path that omits added axes | `tests/g_id_02.rs::g_id_02_planted_axis_dropping_rekey_fails` | `tests/g_id_02.rs::g_id_02_honest_five_rows_rekey_invert_and_create_no_anchor` |
| KILL-ID-01 (BD-055.05) | A non-invertible re-key (rows 3 and 4 without their source label); `anchor_eligible = true` on method-unstated row 1; a status record merging its three fields | `tests/g_id_02.rs::kill_id_01_planted_non_invertible_rekey_fires_and_blocks`, `tests/g_id_02.rs::kill_id_01_planted_anchor_from_method_unstated_row_fires_and_creates_no_anchor`, `tests/g_id_02.rs::kill_id_01_status_record_keeps_three_separate_fields` | `tests/g_id_02.rs::g_id_02_honest_five_rows_rekey_invert_and_create_no_anchor` |
| E2e J0-touch identity re-key (BD-055.06) | A row with no record (Duran `density`); a tampered record set under the pinned seal | `tests/e2e_touch_identity_rekey.rs::the_five_rekeyed_rows_resolve_under_the_corpus_seal` | `tests/e2e_touch_identity_rekey.rs::the_five_rekeyed_rows_resolve_under_the_corpus_seal` |

Benchmark (BD-052.05, record not gate): `tests/seal_bench.rs::seal_recompute_record` against the ≤ 1 s TARGET (§46.4).
Read-back of this section: `tests/contract_readback.rs`.

Owned gates (BD-051.02 list; owners, planted defects, live beads):

| Gate | Owner(s) | Planted defect | Live (bead) |
|---|---|---|---|
| G-VV-CG0-09 card lint | `fchem-packs` lint, `fchem-thermo-bridge` | PD-18, h-coefficients inconsistent with c_p; PD-412, k_r = k_f/K_a with the standard-concentration factor dropped | M0 lint (BD-053) |
| G-VV-CG3-04 units | `fchem-elements` (BD-032), `fchem-packs` (BD-052), `fchem-rung-md` (§48.6) | PD-29, kcal read as kJ | M0 (BD-052) |
| G-VV-CGO-03 independent check | `fchem-vv` (driver, M0 fixture), `fchem-packs`, `fchem-rung-md` | PD-62, a check signed by the transcriber | M0 (BD-061) |
| G-DATA-01 LAUNDER | `fchem-packs` | A rung output encoded as `ObservationDataset` | M0 (BD-053); every pack build |
| G-DATA-02 chemdb purity (A-9) | `fchem-packs` | A chemdb claim rooted in a `RunReceipt`, virtual specimen or Shadow world | M0 (BD-053); every merge |
| G-DATA-06; G-DATA-93 rights & licences | `fchem-packs`, `xtask` | Planted NC-ND/PoLyInfo/quarantine/unlicensed packs; PD-446 (`RightsBasis::Unknown` grant) | M0 (BD-054; BD-550) |
| G-DATA-13; G-ID-03; G-DATA-91; G-DATA-97 | `fchem-packs` (G-DATA-97 with `fchem-specimen`) | Missing endpoint axes; missing `recovery_time`; merged scans; forward trace as observation | M1 (BD-126; BD-555; BD-557) |
| G-VV-CG5-01; G-VV-CGO-01 | every crate | PD-39; PD-60 | M0 |

## No-claim boundaries

- A pack is data under a licence tier; this crate never claims a value is true, only that it was read, placed and
  sealed as declared. Computed claims carry zero observations and run-record provenance and never enter an
  observation pack.
- A tier is placement only: it grants no purpose, release or redistribution right (OPEN-DATA-07; BD-550). The 32-claim
  cap is a curation cap, not a legal finding.
- A licence-map attribution is a recorded attribution, never an authenticated signature (§47.7 rule 4).
- The seal is an integrity digest, not a signature: it detects change, not who changed it.
- The OPEN-DATA-10 reader is not FrankenSim's compiler: packs it reads are `parity-unverified` and G-DATA-05 stays red
  until BD-181's pinned compile matches the lock.
- Never commit restricted or quarantined bytes (AGENTS.md; quarantine tier); the licence allow-list holds (NL-04).
- A re-key relabels an upstream row; it is not a measurement, an anchor or a FrankenSim edit (§8.5; ADR-019). The five
  rows stay `parity-unverified` under OPEN-DATA-10, and the "corpus seal" they resolve under is the `data/chemreg`
  store seal over their records, pinned in `data/journeys/j-a-01-touch/fixtures/rekey.toml` (committing
  `data/chemreg/SEAL` is BD-056's).
- OPEN (BD-055): the `fchem-packs lint` harness, NL-04, the NL-05 lineage walk and the species-card lint are BD-053's
  and not built, so BD-055.04 step 3 runs only the built checks; the KILL-ID-01 fallback records "push UA-03" but
  filing UA-03 with FrankenSim is the owner's; the G-ID-02 re-key receipt is a draft log line, not a signed receipt.
