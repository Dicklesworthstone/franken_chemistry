# fchem-packs

## Purpose and layer

L1, M0, crate 11: Licence tiers, quarantine firewall, NL lints, CorpusSeal, MVC manifests and matdb-compatible
emitters (§32, §33; §44.2 row 11; ADR-016.13). Group Stockroom (WP-08). fchem edges: `fchem-registry`, `fchem-claim`;
FrankenSim edges at the pinned rev `dca8bbb8`: `fs-matdb`, `fs-evidence`, `fs-qty`, `fs-blake3` (no crates.io
dependency). Binary: `fchem-pack`.

Journey step served: all journeys read packs through the seal; first `J-A-01 / J0-touch identity stage` (stage-2 cards
resolve under the seal; BD-052.11, `tests/e2e_touch_identity.rs`).

Module families: [emit, identity, import, licence, lint, manifest, pack, quarantine, refusal, rights, seal].

## Public types and semantics

- `identity` (§30.9, §33.5, ADR-091, INV-DATA-91) keeps the source work, physical event, extraction and
  dependence group distinct. Use `Census::for_manifest` on reported-event slices. It resolves the MVC roots
  against the supplied transcriptions, preserves disagreements and counts each physical event once.
  `Census::split` refuses `FCHEM-DATA-SPLIT-CUTS-GROUP` across a dependence group or family. Until UA-17,
  fchem-packs computes the split for consumers in fchem-vv. The census confers no validation or rights.
  BD-125 must repeat `tests/measurement_events.rs::mvc_tg_census` on the sealed MVC-0 inputs. The present
  fixture uses a parsed repeat identifier and synthetic readings. It establishes no measured Tg value.
  For blind transcription (§34.4), use `identity::curation::TwoKeyExtraction` and `Pair::new`. The pair
  hashes both canonical records in curator order. Check `same_model_family()` when reporting independence.
  `Pair::transcriptions(source_bytes)` verifies the pin and requires the locator, event, unit and axes to
  agree before handing the two readings to the census. Supply known dependence groups before counting.
  `Pair::diff()` compares declarations. It flags unknown or differing units without conversion and flags
  even two missing uncertainties. Only digitization radii affect overlap. A disagreement at a common
  point references both occurrence IDs. `Diff::encode()` returns the ordered flags for comparison across
  exact unit rescalings. Retain the original extractions and disagreement for review.
  `SourceReview::assess` verifies one pinned publication and tier, credits each of nine fields per curator
  for agreement or an independent choice of that reading, and rejects duplicate pairs. Under OPEN-DATA-750
  any unresolved flag, conflict without a comparable stated bound, or distance above that bound marks
  a drop candidate. A reader's declaration of a third review remains unauthenticated. This is a screening
  result. Curation owns the final disposition.
  Run `FCHEM_GIT_REV=$(git rev-parse HEAD) fchem-pack diff FIRST SECOND` on two canonical extraction files
  of at most 1 MiB each. Stdout contains the stable flags, stderr one §56.0 event naming the pair by
  digest. Exit 0 means no flags, 1 means review and 2 means an input error. Missing or malformed
  revisions produce `unrecorded`, which fails strict log validation. This command compares declarations
  only. Verify the original source bytes separately before counting.
  Raw `Transcription` inputs still require external verification of the digest. Blindness, equation,
  target class and tier are curator declarations. No reviewer authentication or evidence admission follows.
  Under §33.5, `Census::lineage_split` traces the first report to every primary source. It marks a whole group
  if any contributing publication reaches a declared handbook. A group can overlap both handbooks. Callers
  must exclude it from both corresponding holdouts. An absent reference list or unknown work refuses the audit.
  For G-DATA-03, pass the claim-to-polymer assignments and declared families to `AuditFrame::new` with a
  sealed root partition and MVC slice. `register` writes `sample.tsv` once in the audit directory. Open source
  records in `RegisteredSample::audit`, which checks the registration and seal on entry and return. The sample
  covers distinct polymers per family. This enforces ordering within the call and gives no external proof of blinding.
  `Census::regime_counts` checks the entire occurrence inventory. It counts rows, distinct extractions, physical
  events and frozen dependence groups separately. The same group can occur in two regimes. Use its global ID
  to keep it intact across splits and to avoid counting it twice when pooling the regimes.
  `identity::audit::run` registers the sample and emits the dated G-DATA-03 record. `identity::audit::admit`
  checks a previously pinned record before an ER-E1 draw. See the [input format and
  limitations](../../docs/implementation/SR0.md#running-a-lineage-audit). A passing integrity check can return
  a shelved regime. Its label still carries the measured count and the MVC-2 fallback.
  `identity::chain_root` (BD-557.02; §36.8, INV-DATA-160) defines `ChainRoot::{LabAcquisition, ReportedEvent,
  EvaluatedReference}`, `RawPayloadRef`, `MeasurementModelRef`, `RootEvidenceCap`, and `admit_chain_root`
  (capping `ReportedEvent` and `EvaluatedReference` at ER-E1, requiring matching `DependenceGroupId` on
  `EvaluatedReference`, and refusing rootless handbook values with `FCHEM-DATA-ROLE-DESTINATION`).

- `licence`: `LicenseTier` (fchem-registry's interim §33.2 enum, re-exported: one type for one concept), `placement`
  → `Placement` (`data/chemdb`, `data/chemdb/sharealike`, `quarantine`), `parse_tier`, `FactsCap` (≤ 32 claims per
  source document under T-FACTS), `HardReject` (PoLyInfo, MatWeb, CAMPUS, UL Prospector), `check_source`,
  `check_co_pack`. A tier is a placement profile and grants no purpose (§33.2; OPEN-DATA-07; BD-550 re-bases tiers on
  `RightsRecord`s).
- `licence::map`: `LicenceMap` reads `data/chemreg/licence-map.toml` as committed (BD-013.01; never regenerated here).
  `resolve(s)` gives the proposed tier only when ≥ 2 distinct curators attribute the row, each with a non-blank
  rationale (curator names compared trimmed, case as written; a blank name is no curator); otherwise, and for any string not byte-equal to a key, T-QUARANTINE (`Resolution::{Applied, Unsigned,
  Unmapped}`). An attribution is recorded, not an authenticated signature (§47.3, §47.7 rule 4).
- `quarantine`: `QuarantineStore::admit` writes a T-QUARANTINE pack only under `quarantine/<pack_id>/` with a
  `QuarantineReceipt` (locator, BLAKE3 of the composite and of each file, derived receipt ids); `check_destination`,
  `check_tracked` (over a `git ls-files` listing the caller supplies), `missing_ignores`.
- `pack`: `PackId` (NL-02), `check_lineage` (append-only, `-r<n>` with a `supersedes` link), `PackKind`, `PackRole`,
  `CompositeManifest` (`COMPOSITE`, canonical TSV), `RightsExt`, `sidecar_text` (`fchem.sidecar.v1`),
  `pack::composite` (`ExtensionKind`, `PackUse`, `FullCompositeView`, `DroppedExtension`, `LossReport`,
  `DowngradedView`, `verify_composite_for_use`, `downgrade_pack_dir`; BD-556.01–.03, INV-DATA-92, INV-CLM-03),
  `pack::compat` (`CompatMatrix`, `MigrationMode`, `MigrationEntry`, `MigrationOutcome`, `PACK_COMPAT_FILE` reading
  `registries/pack-compat.toml`; BD-556.04), and `fchem-pack downgrade [--strip <ext,…>] [--to-schema <schema>] [--out <dir>] <pack-dir>`.
  A use refuses unless every extension it needs is present and verified, whether the manifest lists the extension or
  not. `--to-schema` takes only a target the registry lists for the pack's manifest or parts, and drops and reports all
  that the migration loses. A lossy registry entry names the rows it keeps and drops, a payload with any other row
  refuses, and an entry that loses an extension must withdraw each permission it supports. `--out` refuses a directory
  inside any pack or sealed partition.
- `pack::units`: runtime unit parsing with exact rational scales (`kcal` = 4184 J, `Å` = 1e-10 m), `to_si`,
  `from_si`, `si_unit`, `parse_number`.
- `emit`: `EmitRequest` → `emit` → `EmittedPack` (TSV, compiled `NormalizedPack`, sidecar, rights and further
  extensions, optional `NormalizedMaterialCardPack`, `COMPOSITE`); `place` (append-only, refuses NL-03 targets and
  T-QUARANTINE); `emit::place` (BD-557.03; §32.7 item 4, §36.8, NL-05/NL-07/NL-08/NL-10, INV-CLM-13, INV-DATA-161):
  role-, root-, and rights-based eligibility across `Chemdb`, `ChemdbModels`, `Inferred`, and `LedgerComputed` as the
  intersection over root and steps, `check_measured_use` (refusing `LatentStateInference`, `FCHEM-CLM-MISSING-ANCHOR`
  for anchors), `fitted_card_tier`, and `propagate_chain_uncertainty` via `fchem-claim::budget::compile_derived`.
- `emit::material_tsv`: the `material-tsv-v1` reader (manifest v1–v3, `observation`/`scalar`/`uncertainty`/`validity`)
  and writer (manifest v1, coherent SI, content-ordered ids).
- `emit::interface_tsv` (BD-127.02): a material pack with `interface.tsv` (two surfaces, one context), compiled to
  `FSINTPK`. A context without a third body is written `-`, so a third body of that name is refused.
- `emit::constitutive` (BD-127.03): `write`, `read_and_compile`, `write_and_compile` for `constitutive-v1` in
  FrankenSim's own source grammar at the pinned rev (`frankensim.constitutive-source.v1`: `model`, `parameter` and
  `validity` rows), compiled to `FSMODPK`. Models are written by id, rows by name, values in coherent SI.
- `emit::agnostic` (BD-127.01, .04–.07): `AgnosticEmitRequest` → `emit_agnostic` → `AgnosticEmittedPack` for all three
  families, with no destination in the request; `AgnosticEmittedPack::bound` (what the files bind);
  `check_destination_placement` and `place_to_destination` over the five `StorageDestination`s;
  `evaluate_family_parity` and `compare_compiled_parity`.
- `lint`: `check_role` (G-DATA-01: observation/reference packs take `Measured` origins only, calibrated cards
  `Calibrated` only; takes a `ClaimOrigin`, so `Measured` needs fchem-claim's ingest capability), `check_consumer`
  (INV-DATA-07), `check_not_frankensim` (NL-03), `check_not_chemdb` (INV-DATA-05), `check_family_role` (a
  `constitutive-v1` pack is a `calibrated-model` pack).
- `lint` harness (BD-053.01): `RuleId` (`NL-01`, `NL-02`, `NL-03`, `NL-04`, `NL-05`, `NL-08`; any other id refuses),
  `Check` (one per rule), `standard_checks`, `Registry::{standard, with_licence_map, from_checks, register, select,
  run}` (one check per rule; findings sorted, so check order never changes the set), `Subject` (a pack as built,
  placed, sealed or offered: `from_files`, `from_dir`, `worker_trace`, `with_target`, `with_use`, `with_run_record`;
  `claims_unread` and `claims_unread_refusal` when a corrupt or absent `pack.bin` or a non-UTF-8 `claims.tsv` leaves
  the claims unread),
  `Finding` (rule, pack, `Defect`, typed refusal), `LintReport::{blocked, into_result, for_rule}`, `check_role_class`.
  `emit`, `emit_agnostic` (every family), `place`/`check_place`, `check_destination_placement` (the four local
  destinations), `place_computed`/`check_place_computed`, `SealedCorpus::{lint, write_seal_file}` and
  `fchem-pack seal` run the standard registry; any finding blocks the pack. `pack.bin` is decoded by the family the
  `COMPOSITE` names, for the lint and the seal alike.
- `lint::{nl01, nl02, nl03, nl04, nl05, nl08}`: the six checks. `nl04::{restricted, Restricted}` (NC, ND, NIST SRD
  terms in a licence string), `nl04::{names_srd_or_srm, downgrade, JURISDICTION_DOWNGRADE, SRD_SRM_DOWNGRADE,
  NIST_PUBLIC_INFORMATION}` (§33.3's per-pack T-FACTS downgrades and their reasons); `nl05::{RootKind, StepKind, ChainRoot, ProvenanceStep, ClaimSelector, ProvenanceChain,
  ProvenanceExt, walk, walk_inferred}` (M0 chain types, `provenance_ext` schema `fchem.provenance-ext.v1`; BD-557
  replaces them);
  `nl08::WorkerTrace`.
- `lint::card` (G-VV-CG0-09 lint arm, BD-053.05): `SpeciesCard` (`fchem.species-thermo-card.v1`, NASA-9 ranges with
  c_p, h, s, g as separate sets; `ThermoRange::from_nasa9`), `lint_species`; `KineticsCard`
  (`fchem.kinetics-card.v1`; `RateConvention::{Concentration, Activity}`, `Standard`, `ConcUnit`, `in_unit`),
  `ln_kc`, `lint_kinetics`; `CardReport` (worst residual per `CardCheck`, findings).
- `lint::{durability_axes, endpoint_axes, reference_budget}` (BD-126.01–.07; G-ID-03, G-DATA-13, G-ID-04 pack-level
  lint arm): `DurabilityCard` / `lint_durability_card` / `lint_durability_text` (seven §8.3 axes, declared values
  never defaulted, `*_known [0,0]` accepted, state never in key); `KeyAxisRegistry::load` reading
  `registries/property_keys.toml` at lint time (never hardcoded constants) for every §30.5 key family, OPEN-ID-01
  `heating_rate` and OPEN-ID-02 `basis`; `DeclaredReferenceCard` / `lint_reference_card` / `check_er_v_admissibility`
  reading declared §8.4 component fields only (never `MeasurementModel`, R1P-096), refusing `FCHEM-DATA-AXES-MISSING`
  at lint and `FCHEM-CLM-UNSTATED-UNCERTAINTY` (A6) on ER-V use, enforcing OPEN-ID-04 same-lab DSC scope, and never
  emitting query-time codes `FCHEM-ID-MISSING-AXIS` or `FCHEM-ID-REFERENCE-SCOPE`.
- `pack` (BD-053.02): `Sidecar::{encode, parse, run}` and `SidecarRole` (`fchem.sidecar.v1` with its input selection);
  `pack::computed::{ComputedPack, ComputedClaim, place_computed, check_place_computed, LEDGER_COMPUTED}` (computed
  transient packs under `ledger/computed/` only, claims in `fchem.computed-claims.v1` with no observation column).
- `fchem-pack lint [--root <ws>] [--rules NL-01,…] [<pack-dir>…]` (BD-053.01): one `finding` line per finding, exit 1
  on any finding or an unknown rule id; a `<pack-dir>` is made absolute so its parent names its partition; `seal`
  lints every pack before it writes or accepts SEAL. Every command exits 2 on an option it does not take
  (`--root=<ws>` included) or a positional argument it does not take. A partition entry `lint --root` cannot read or
  stat (a dangling symlink included) refuses with exit 1, never skipped. A partition (in `lint --root`, `seal` and
  `resolve`) or `data/chemreg/licence-map.toml` is absent only when nothing is there: one that is a dangling symlink
  or cannot be stat'ed refuses with exit 1, never read as absent (an empty corpus, or NL-04 without the map); a
  `--root` that is not a directory (nothing there, a typo) refuses with exit 1 before any output. Pack ids
  and reasons print with control characters escaped, so a finding is one line of six tab-separated fields.
- `seal`: `Partition` (`data/chemdb`, `data/chemdb/models`, `data/chemdb/sharealike`, `data/inferred`),
  `SealedCorpus::scan` (a partition absent only on `NotFound`), `open_pack`, `check_pack_in` (the rules one pack must
  meet to sit in a partition, shared by the scan and by placement), `seal_digest`, SEAL file text, `check_seal_file`,
  `write_seal_file`, `resolve`. Each part has its own file. For a material pack the listed manifest and
  source must reproduce the pack ID and exact compiled bytes. The month-4 scan checks both files again
  before reading specimen and method labels. It uses the manifest's property names, including v2 and
  v3 renames, so it classifies the same properties as the compiler.
- `manifest`: `MvcManifest` of `MvcRow` (§34.5 minimal fields: pack_id, claim_id, tier, typed_root, uncertainty
  status, event_id, target_class, seal_digest); `counted` and `incomplete`.
- `manifest::tripwire`: `TripwireManifest`, `count_tripwire`, `evaluate_tripwire` (G-DATA-18).
  `TripwireManifest::scan_workspace_chemdb` reads the sealed `data/chemdb/` and the records in `RECORDS_DIR`
  (`data/mvc0-manifest/`): `*.manifest.tsv` rows and `*.extractions.tsv`, each two `fchem.extraction.v1` rows a pair.
  A claim is admitted and audited only when its MVC row, written against the same seal, cites an occurrence of a pair
  whose curators agree on every field (`Pair::agreed_occurrences`). A pack supplies at most one benchmark.
  Its admitted DSC and contact or effusivity claims must share a specimen. For one coupon the records
  cannot name different specimen IDs, or two specimen labels within the same first report. Labels in
  different works are local to those works. Only the thermal events of complete specimens link benchmark
  reprints. All scalar claims remain visible in the formulation list.
  DSC is recognized by property key or method, contact or effusivity by `CONTACT_KEYS`. Formulation labels
  that share an event are one formulation. An admitting row whose claim id the pack does not have refuses.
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
- BD-056: `import::lock` (`Lockfile`, `fchem.upstream-lock.v2`, provisional until BD-181: FrankenSim rev, xtask
  binary `unbuilt BD-181` or its BLAKE3, `(pack_id, compiled content hash, parity)` and each source file's BLAKE3;
  `default_lock`, `import_default`, `import_pinned`, `guarded` with `tree_digest` of FrankenSim's `data/matdb/`,
  `check_no_upstream_copy`, `check_record_refs`, `diff`); `import::census` (`census`, `Census::to_toml`,
  `fchem.census.v1`); `seal::receipt` (`verify`, `corpus_digest`, the xtask's corpus digest mirrored); `seal::record`
  (`build`, `check`, `digests`, `fchem.seal-record.v1`); `UpstreamPackRef::new`.
- `fchem-pack seal --write --receipt <file>`, `upstream-lock`, `census`, `seal-record` (BD-056); `seal` also checks
  or writes `data/chemreg/SEAL` (`fchem_registry::ChemregSeal`) when the root has a `data/chemreg`.
- `rights` (BD-550; §33.7, ADR-093): purpose-specific `RightsRecord` (`types`), default-deny `evaluate_use` and
  KILL-DATA-90 `FreezeLatch` (`eval`), per-purpose `meet_grants`/`meet_scopes`/`derive_record` (`join`), computed §33.2
  display/placement `tier_of` (`tier`; never an authorization), out-of-git `evidence/` store and `ValidationVerdict`
  publisher (`evidence`), passport `RightsProfile` (zero colour field) and `fchem-pack rights audit <artefact>`
  (`audit`).

Nothing here computes a property value, so nothing here emits an epistemic colour or mints `Verified` or `Validated`
(§6.0); model outputs stay `Estimated` claims elsewhere and never enter a chemdb observation pack.

## Invariants

- NL-01 (§7.4; G-DATA-01): an observation or reference pack carries only `Measured`-origin values; a `Computed` or
  `Calibrated` value refuses `FCHEM-DATA-ROLE-DESTINATION`. The origin is bound into the sidecar and the seal tuple.
- NL-02: pack ids are `fchem-<family>-<slug>[-r<n>]`, ASCII `[A-Za-z0-9._-]`, ≤ 128 bytes.
- NL-03: nothing is written under a `frankensim*` directory or any `data/matdb` directory.
- NL-04: the licence map is read as committed; unmapped or unsigned strings are T-QUARANTINE (INV-DATA-09); hard
  rejects refuse.
- NL-04 / §33.2: T-QUARANTINE bytes live only under `quarantine/` (gitignored); T-SHAREALIKE only in its own partition
  and seal, never co-packed with T-OPEN; T-FACTS ≤ 32 claims per source document across a partition.
- NL-08 / §32.7: every pack carries `fchem.sidecar.v1` (origin, role, wire version, consumer).
- INV-DATA-05: upstream packs compile into `cache/upstream/<rev>/`, never into `data/chemdb`.
- INV-DATA-06: emitted bytes depend only on the request, never on the destination.
- §32.7 (BD-127.05): `check_destination_placement` decides on what a pack's files bind, never on the fields beside them; a
  pack whose files or fields disagree refuses. A pack is placed under the rights record it was emitted with, at a tier
  no wider than that record and its inputs allow (NL-10), and only where the partition's own seal will read it back.
- §32.1 (BD-127.03): every number of a `constitutive-v1` pack has a unit that parses to the dimensions its card
  declares, and is converted to coherent SI or refused. The pack has one citation and one licence.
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
- G-DATA-01 (BD-053.01, .06): every pack build path runs one check per NL rule (NL-01…NL-05, NL-08) and any finding
  blocks the pack; the finding set does not depend on check order.
- NL-01 (BD-053.02): a `Computed` claim has zero observations and names its run receipt; a computed transient pack
  lives only under `ledger/computed/`.
- NL-04 (BD-053.03): every corpus pack carries a tier; NC or ND terms are T-QUARANTINE only and NIST SRD is never
  T-OPEN (§33.2; DR-X2-12); a pack whose citation names SRD or SRM terms is never T-OPEN or T-SHAREALIKE, whatever
  its licence string and with or without a map (§33.3 "NIST SRD, incl. TRC ThermoML | Never T-OPEN (DR-X2-12)";
  lead ruling R1, the same rule as `xtask check-corpus-licenses`' `nist-srd-never-open`); with a licence map, the
  pack's tier is the map's, except §33.3's per-pack downgrades of an applied T-OPEN or share-alike row to T-FACTS
  (a row whose conditions require a recorded jurisdiction, which `rights_ext` cannot record; a citation naming SRD
  or SRM terms under any licence string, of which `NIST-Public-Information-Attribution-Requested` is one instance),
  where the pack's tier is T-FACTS and a declared T-OPEN or T-SHAREALIKE is refused.
- NL-05 (BD-053.04; INV-DATA-160, INV-DATA-94): every chemdb-bound claim has a `provenance_ext` chain to a
  lab-acquisition root (M0); run-, virtual-specimen- and Shadow-rooted chains, forward-prediction and latent-state
  steps, and rootless claims refuse `FCHEM-DATA-ROLE-DESTINATION`; a run or fit receipt on a lab-rooted chain never
  refuses by itself; the walk reads typed kinds, never labels. A latent-state pack bound for `data/inferred/` may
  carry latent-state steps; its root and any forward prediction are judged as in any other pack. `emit_agnostic`
  requires the request's `provenance` to name the same steps as the extension. Claims that cannot be read (a corrupt or absent
  `pack.bin`) are a `claims-unreadable` finding (`Rule::CorpusLayout`) under NL-05, and under NL-01 for a `Computed`
  pack, never an empty claim list.
- NL-08 (BD-053.02): a computed transient pack carries a sidecar with origin `Computed`, role `computed-transient` and
  its run receipt, and is refused at any target that is not a `ledger/computed` directory or lies inside
  `data/chemdb` (`computed-outside-ledger`, §32.7 item 4); computed material (a pack or a worker trace) offered as an
  observation, holdout data or a positive endpoint is refused, one finding per use; a corpus pack's sidecar agrees
  with its `COMPOSITE`.
- G-VV-CG0-09 lint (BD-053.05, .08): dh/dT = c_p, ds/dT = c_p/T and g = h − Ts to 1e-10 (relative to the sum of term
  magnitudes) at both endpoints and 16 interior points per range; boundary jumps ≤ the declared bound;
  |ln(k_f/k_r) − ln K_c| ≤ 1e-12 under the declared rate convention, standards converted into the card's unit by the
  declared factor (1 mol/L = 1000 mol/m³, one binary64 multiplication, so mol/m³ → mol/L rounds); a kinetics card
  with no rate convention fails. Fail closed: a residual whose term magnitudes overflow binary64 is
  NaN (a failure), a range states either one `nasa9` line or the four explicit sets, and a reaction order whose
  conversion exponent does not fit an i32 refuses the conversion.
- BD-056: every consumed upstream pack's compiled content hash and source digests equal `upstream.lock`; an import
  leaves FrankenSim's `data/matdb/` tree digest unchanged (NL-03); no `data/chemdb` partition holds a directory named
  for a locked pack or a file whose bytes are a locked source file or an imported compiled pack (INV-DATA-05); a seal
  write given `--receipt` writes nothing unless the receipt is PASS and bound to the inputs about to be sealed
  (§33.6); the seal record's digests equal the committed seals and the files they bind.

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-DATA-ROLE-DESTINATION` | A `Computed`/`Calibrated` value emitted as an observation or reference scalar; a non-`Calibrated` calibrated card; a role in the wrong partition | Keep the value as an `Estimated` claim, or emit a calibrated card to `data/chemdb/models/` |
| `FCHEM-DATA-EXTENSION-MISSING` | A §32.11 extension absent, unnamed, or not matching its recorded digest; a use that needs an extension the pack does not have; a schema target or pair `registries/pack-compat.toml` does not list | Re-emit the pack with its extensions, or name a listed target |
| `FCHEM-DATA-EMIT-FAMILY-LIMIT` | A family, manifest version, record or quantity kind outside the M0 subset | Use a family that carries it (BD-127) or drop the record |
| `FCHEM-DATA-EMIT-GRAMMAR` | A field violating its family's TSV grammar (identifier, unit, number, record shape), a unit whose dimensions are not the declared ones, a model card under another licence than its pack, or a request whose `provenance` is not its extension's | Correct the named field |
| `FCHEM-NUM-NONFINITE` | A number not finite in f64 | Write a finite value |
| `FCHEM-NUM-OVERFLOW` | A unit scale or converted value beyond its representation | Use a unit nearer the magnitude |
| `FCHEM-DATA-RIGHTS-PURPOSE` | A use whose purpose no active grant or unexpired `ProvisionalGrant` covers, a frozen source (`KILL-DATA-90`), a PD-446 `Unknown` grant, a malformed/unsigned `RightsRecord` (`BD-550`), or a placement under another record than the pack was emitted with (`BD-127`) | Obtain a verified basis, counsel re-sign, or unexpired `ProvisionalGrant` covering the purpose |
| `FCHEM-DATA-LINEAGE-AUDIT-MISSING` | An ER-E1 draw lacks a timely, pinned audit that replays against the nominated seal (BD-122) | Run the registered G-DATA-03 audit and cite its record |
| `FCHEM-DATA-AXES-MISSING` | A durability card missing one of the seven §8.3 axes (G-ID-03), an endpoint card missing a §30.5 mandatory axis from `registries/property_keys.toml` (G-DATA-13), or an ER-V reference card missing declared §8.4 uncertainty-component fields or carrying only undecomposed `sigma_R` (G-ID-04 lint arm; BD-126) | Declare every mandatory axis or §8.4 component explicitly on the card (or `*_known [0,0]` where allowed) |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | ER-V admissibility use of a reference card refused by the G-ID-04 pack-level lint (A6; BD-126.03/.06) | Supply the missing §8.4 component fields or downgrade to ER-E1 with a declared bracket |
| `FCHEM-CLM-MISSING-ANCHOR` | Anchor use offered a chain carrying `LatentStateInference` or lacking an authenticated physical observation chain (INV-CLM-13; BD-557.03) | Supply a Measured physical observation chain without `LatentStateInference` |

The row's other owners keep theirs: `fchem-cli` (`FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE`), `fchem-formulation` and `fchem-vv`.

Typed refusals with no §29.6 code (catalogue gap, reported to the lead; `Rule::code()` is `None`, logs carry
`refusal: null` and the rule name): hard reject, T-FACTS cap, co-pack, quarantine placement, NL-02 pack id,
append-only, consumer missing (INV-DATA-07), FrankenSim tree (NL-03), chemdb copy (INV-DATA-05), upstream hash,
upstream binary, licence map, outside the seal, corpus layout, io.
Re-key (BD-055.04–.05) adds one uncatalogued rule, `Rule::Rekey` (§8.5/§30.6 re-key): an invalid `rekey.v1`
record, two records on one row, a record matching no row or two rows, key-spelling drift, a non-injective record set,
an `anchor_eligible` record on the legacy key or a method-unstated row, and a malformed or merged KILL-ID-01 status
record. A row with no sealed record, or a record set that does not open under its pinned seal, refuses
`Rule::OutsideSeal`.
The lint (BD-053) raises `FCHEM-DATA-ROLE-DESTINATION` for NL-01's role, origin and observation arms and every NL-05
finding, and adds uncatalogued rules for the rest: `Rule::LintRule` (unknown or duplicate rule id),
`Rule::RunProvenance` (NL-01, no run receipt), `Rule::LicenceAllowList` (NL-04 tier), `Rule::Sidecar` and
`Rule::ComputedUse` (NL-08), `Rule::CardLint` (G-VV-CG0-09). NL-02, NL-03 and hard rejects keep `Rule::PackId`,
`Rule::FrankensimTree` and `Rule::HardReject`.
BD-056 adds two uncatalogued rules: `Rule::LicenceReceipt` (a FAIL, malformed or stale `check-corpus-licenses`
receipt on a seal write) and `Rule::SealRecord` (a seal-record digest that disagrees with the tree). A lock or census
mismatch keeps `Rule::UpstreamHash`, an unpinned compile `Rule::UpstreamBinary`, an import that changes FrankenSim's
tree `Rule::FrankensimTree`, and an upstream copy in `data/chemdb` `Rule::ChemdbCopy`.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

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
| `lint::{Registry::{standard, with_licence_map, from_checks, select, run}, Subject::{from_files, from_dir}, RuleId::parse, check_role_class}`, `lint::nl04::{restricted, names_srd_or_srm, downgrade}`, `lint::nl05::{walk, ProvenanceExt::{encode, parse}}`, `Sidecar::{encode, parse}`, `pack::computed::{ComputedPack::new, place_computed, check_place_computed}`, `emit::check_place` (BD-053.01–.04) | ExactValue | n/a (exact) | cross-isa | none | shown: rch worker ISA |
| `lint::card::{lint_species, ThermoRange::from_nasa9, SpeciesCard::{parse, encode}}` (BD-053.05) | BoundedApproximation (binary64; relative residual ≤ 1e-10) | Proof for the polynomial terms (fixed-length sums, IEEE-754 rounding); EmpiricalBenchmark for the ln T terms (`tests/card_lint.rs` property) | same-isa (platform `ln`) | none | shown: rch worker ISA |
| `lint::card::{lint_kinetics, ln_kc, KineticsCard::{parse, encode, in_unit}}` (BD-053.05, .08) | BoundedApproximation (binary64 `ln`; absolute residual ≤ 1e-12) | EmpiricalBenchmark (`tests/cg0_09_lint.rs`, honest pair in both units) | same-isa (platform `ln`) | none | shown: rch worker ISA |
| `rights::types::{RightsRecord::{build, encode, parse}, ProvisionalGrant::new, Date::parse}` (BD-550.01) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `rights::eval::{evaluate_use, FreezeLatch::{encode, parse, latch_kill_data_90, clear_by_counsel}}` (BD-550.02, .08) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `rights::join::{meet_scopes, meet_grants, derive_record}` (BD-550.03) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `rights::tier::{tier_of, narrower_tier}` (BD-550.04) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `rights::evidence::{EvidenceStore::{open, admit_payload, read_for_purpose, validate_internal_only}, ValidationVerdict::to_json}` (BD-550.06) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `rights::audit::{audit_artefact, RightsProfile::format_table}` (BD-550.07) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `lint::{durability_axes, endpoint_axes, reference_budget}` (BD-126.01–.03) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `identity::chain_root::{ChainRoot::{encode, parse}, admit_chain_root}` (BD-557.02) | ExactValue | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |
| `emit::place::{check_place_eligibility, check_measured_use, fitted_card_tier, eligible_destinations_with_rights, propagate_chain_uncertainty}` (BD-557.03) | ExactValue (eligibility) / BoundedApproximation (`compile_derived` budget propagation) | Proof | cross-isa (fails closed to same-isa on OPEN-SUB-102 single-ISA branch) | none | shown: rch worker ISA |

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
| Licence map (BD-052.02) | One curator, a curator named twice (also once padded with a space), a blank rationale, a blank curator name; perturbed keys; malformed maps | `tests/licence_map.rs::rows_without_two_distinct_attributed_curators_are_not_applied`, `tests/licence_map.rs::any_string_not_byte_equal_to_a_signed_key_is_quarantine`, `tests/licence_map.rs::malformed_maps_refuse` | `tests/licence_map.rs::committed_map_resolves_as_the_independent_python_reading`, `tests/licence_map.rs::unmapped_string_is_quarantine` |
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
| Lint harness (BD-053.01) | An unknown rule id; a second check for one rule; a run-rooted pack refused by emit, place, the seal write and `fchem-pack lint`; an unknown option (`--root=<ws>`) or stray argument to the CLI; a dangling symlink in a partition; a dangling symlink as the partition or the licence map; a `--root` with nothing there | `tests/lint_harness.rs::lint_unit_registry_holds_exactly_the_six_nl_checks_and_refuses_unknown_ids`, `tests/lint_harness.rs::lint_unit_a_finding_blocks_emit_place_seal_and_the_cli_and_a_clean_run_exits_zero`, `tests/lint_harness.rs::lint_unit_cli_unknown_options_and_stray_arguments_are_usage_errors`, `tests/lint_harness.rs::lint_unit_cli_refuses_an_unreadable_partition_entry`, `tests/lint_harness.rs::lint_unit_cli_refuses_a_missing_root_or_a_dangling_partition_or_licence_map` | `tests/lint_harness.rs::lint_unit_a_finding_blocks_emit_place_seal_and_the_cli_and_a_clean_run_exits_zero`, `tests/lint_harness.rs::lint_unit_cli_refuses_a_missing_root_or_a_dangling_partition_or_licence_map`, `tests/lint_harness.rs::lint_property_check_order_does_not_change_the_finding_set` |
| NL-01, NL-08 (BD-053.02) | A rung output as a `material-tsv-v1` scalar and as observation rows; a computed claim with no run receipt; a computed transient without its sidecar; a worker trace as a holdout row; computed material as an observation or positive endpoint; a computed transient in `data/chemdb` with a lab-rooted chain; a corrupt or absent `pack.bin`; a pack id holding a newline and tabs | `tests/nl01_nl08.rs::nl08_unit_computed_transient_outside_ledger_computed_is_refused`, `tests/nl01_nl08.rs::nl01_nl05_unit_unreadable_compiled_pack_is_a_finding_not_zero_claims`, `tests/nl01_nl08.rs::nl08_cli_escapes_control_characters_in_pack_ids_and_reasons`, `tests/nl01_nl08.rs::nl01_unit_rung_output_emitted_as_material_tsv_scalar_is_refused`, `tests/nl01_nl08.rs::nl01_unit_rung_output_encoded_as_observation_dataset_is_refused`, `tests/nl01_nl08.rs::nl01_unit_computed_claim_without_run_record_and_undeclared_origin_are_refused`, `tests/nl01_nl08.rs::nl08_unit_computed_transient_without_sidecar_is_refused`, `tests/nl01_nl08.rs::nl08_unit_worker_trace_reimported_as_holdout_row_is_refused`, `tests/nl01_nl08.rs::nl08_unit_three_uses_refused_for_a_computed_pack_and_a_worker_trace` | `tests/nl01_nl08.rs::nl01_unit_measured_pack_with_ingest_capability_origin_passes`, `tests/nl01_nl08.rs::nl08_unit_computed_transient_with_sidecar_under_ledger_computed_passes`, `tests/nl01_nl08.rs::nl01_property_a_computed_claim_never_acquires_observations` |
| NL-02, NL-03, NL-04 (BD-053.03) | A `seed-…`, 129-byte or non-ASCII id; a FrankenSim-tree target; NC/ND or NIST SRD (as "SRD", "Standard Reference Data" or "Standard Reference Database") tagged T-OPEN; no tier; a tier the licence map disagrees with; T-OPEN where §33.3 downgrades the map's T-OPEN to T-FACTS; T-OPEN or T-SHAREALIKE on a pack citing SRD/SRM terms under any licence string, with or without a map (ruling R1) | `tests/nl02_nl03_nl04.rs::nl02_unit_pack_id_cases`, `tests/nl02_nl03_nl04.rs::nl03_unit_frankensim_tree_target_is_refused`, `tests/nl02_nl03_nl04.rs::nl04_unit_restricted_licences_tagged_t_open_are_refused`, `tests/nl02_nl03_nl04.rs::nl04_unit_missing_tier_and_tier_against_the_licence_map_are_refused`, `tests/nl02_nl03_nl04.rs::nl04_unit_section_33_3_downgrades_accept_t_facts_and_refuse_t_open`, `tests/nl02_nl03_nl04.rs::nl04_unit_srd_srm_citations_are_t_facts_under_any_open_or_share_alike_row` | `tests/nl02_nl03_nl04.rs::nl02_property_accepts_exactly_the_grammar`, `tests/nl02_nl03_nl04.rs::nl04_unit_restricted_licences_tagged_t_open_are_refused`, `tests/nl02_nl03_nl04.rs::nl04_unit_srd_srm_citations_are_t_facts_under_any_open_or_share_alike_row` |
| NL-05 lineage walk (BD-053.04) | Run-, virtual- and Shadow-rooted chains; forward-prediction and latent-state steps; rootless claims; a `provenance_ext` label with a control character | `tests/nl05.rs::nl05_unit_run_virtual_and_shadow_roots_are_refused`, `tests/nl05.rs::nl05_unit_forward_prediction_and_latent_state_steps_are_refused`, `tests/nl05.rs::nl05_unit_rootless_values_are_refused`, `tests/nl05.rs::nl05_unit_provenance_ext_refuses_a_label_with_a_control_character` | `tests/nl05.rs::nl05_unit_lab_root_with_fit_receipt_is_admitted`, `tests/nl05.rs::nl05_property_relabelling_never_changes_the_verdict`, `tests/nl05.rs::nl05_property_a_run_or_fit_receipt_never_refuses_a_lab_rooted_chain` |
| Card lint (BD-053.05) | A kinetics card with no rate convention; ds/dT ≠ c_p/T; g ≠ h − Ts; a boundary jump above the declared bound; k_f/k_r ≠ K_c; non-contiguous ranges; overflowing term magnitudes; a reaction order past i32; a `nasa9` line after an explicit set | `tests/card_lint.rs::card_unit_kinetics_card_without_rate_convention_fails`, `tests/card_lint.rs::card_unit_each_remaining_check_fails_on_its_fixture_and_names_it`, `tests/card_lint.rs::card_unit_overflowing_terms_huge_orders_and_mixed_range_forms_fail_closed` | `tests/card_lint.rs::card_unit_consistent_nasa9_card_passes`, `tests/card_lint.rs::card_property_random_consistent_nasa9_sets_pass_every_species_check` |
| G-DATA-01 (BD-053.06) | Every NL-01…NL-05 and NL-08 planted fixture (all six NL checks), a rung output as a `material-tsv-v1` scalar included, each caught by its own defect class | `tests/g_data_01.rs::g_data_01_every_planted_fixture_is_blocked_by_its_rule` | `tests/g_data_01.rs::g_data_01_every_honest_pack_passes`, `tests/g_data_01.rs::g_data_01_property_computed_claims_never_acquire_observations` |
| G-DATA-02 (BD-053.07) | M0 arms: run-, virtual-specimen- and Shadow-rooted chemdb chains, each also under a renamed provenance string; forward-prediction and latent-state steps (M1 arms: BD-557) | `tests/g_data_02.rs::g_data_02_planted_chains_are_refused_on_every_path_into_chemdb` | `tests/g_data_02.rs::g_data_02_honest_lab_root_with_run_or_fit_receipt_passes`, `tests/g_data_02.rs::g_data_02_properties_rerun_inside_the_gate` |
| G-VV-CG0-09 lint (BD-053.08) | PD-18 (h-coefficients inconsistent with c_p); PD-412 in mol/m³ (residual ln 1000) and mol/L (coincides with the honest pair) | `tests/cg0_09_lint.rs::cg0_09_pd18_h_coefficients_inconsistent_with_cp_fails`, `tests/cg0_09_lint.rs::cg0_09_pd412_fails_in_mol_m3_and_coincides_with_the_honest_pair_in_mol_l` | `tests/cg0_09_lint.rs::cg0_09_honest_nasa9_card_passes`, `tests/cg0_09_lint.rs::cg0_09_honest_a2b_pair_passes_in_both_unit_systems_and_conversion_keeps_the_verdict` |
| Upstream lock (BD-056.01) | A content hash or source digest that differs from the import (256 seeded flips); another rev; an unpinned compile; a non-canonical lock; an upstream pack copied into `data/chemdb` by name, source bytes or compiled bytes; a record naming an unlocked pack | `tests/upstream_lock.rs::planted_lock_mismatches_refuse`, `tests/upstream_lock.rs::inv_data_05_an_upstream_pack_copied_into_chemdb_refuses` | `tests/upstream_lock.rs::upstream_lock_matches_the_import_and_a_rerun_gives_identical_hashes` |
| NL-03 at the seal (BD-056.02) | An import that writes into a FrankenSim `data/matdb/` tree; an emitter target inside FrankenSim's tree | `tests/upstream_lock.rs::nl03_import_leaves_matdb_unchanged_and_a_frankensim_target_refuses` | `tests/upstream_lock.rs::nl03_import_leaves_matdb_unchanged_and_a_frankensim_target_refuses` |
| Census and refusal baseline (BD-056.03) | A lock at another rev; a record naming a pack the lock does not lock | `tests/census.rs::census_refuses_another_rev_and_an_unlocked_record` | `tests/census.rs::census_recount_at_the_pinned_rev_matches_the_committed_tables` |
| Seal (BD-056.04) | A FAIL, stale or malformed licence receipt on a seal write; a one-byte tamper, re-tier, extension change or registry-file tamper left with the old SEAL | `tests/sealed_corpus.rs::planted_licence_check_failure_writes_no_seal`, `tests/sealed_corpus.rs::sealed_corpus_seal_properties_hold` | `tests/sealed_corpus.rs::committed_seals_recompute_from_the_tree` |
| Seal record (BD-056.05) | A record with one digest altered | `tests/sealed_corpus.rs::seal_record_digests_match_the_tree_and_a_planted_digest_is_rejected` | `tests/sealed_corpus.rs::seal_record_digests_match_the_tree_and_a_planted_digest_is_rejected` |
| Rights types & default-deny eval (BD-550.01–.02) | One/duplicate curator, blank rationale, incomplete provisional grant; uncovered purpose, `RightsBasis::Unknown` + noncommercial (PD-446), expired/superseded provisional grant | `tests/g_data_93.rs::bd_550_01_types_construction_and_roundtrip_property`, `tests/g_data_93.rs::bd_550_02_default_deny_unknown_and_provisional_expiry_property` | `tests/g_data_93.rs::bd_550_01_types_construction_and_roundtrip_property`, `tests/g_data_93.rs::bd_550_02_default_deny_unknown_and_provisional_expiry_property` |
| Rights joins, tiers, records & audit (BD-550.03–.07) | Restriction drop in derived record, `InternalOnly` ∧ `NonCommercialOnly` commercial request, unrepresentable scope meet; stale `ShareAlike` and ND/NC tiers; ungranted `evidence/` read and payload byte leak; missing-record audit | `tests/g_data_93.rs::bd_550_03_grant_joins_scope_meet_and_dag_properties`, `tests/g_data_93.rs::bd_550_04_computed_tiers_and_narrowing_property`, `tests/g_data_93.rs::bd_550_06_evidence_store_purpose_gate_and_non_leakage_property`, `tests/g_data_93.rs::bd_550_07_rights_audit_cli_profile_and_parity_property` | `tests/g_data_93.rs::bd_550_05_all_bd013_register_sources_have_valid_two_curator_records`, `tests/g_data_93.rs::bd_550_08_freeze_latch_kill_data_90_blocks_prior_and_provisional_until_counsel_resigns` |
| G-DATA-93 arms (a)–(h) & KILL-DATA-90 (BD-550.09) | Arm (a) payload byte in CI log, (b) NC record served to commercial in-process request (L20), (c) none (honest-only), (d) derived record dropping input restriction, (e) PD-446 manufacturing NC grant from `RightsBasis::Unknown`, (f) documented §105/CC-BY confined to noncommercial, (g) expired `ProvisionalGrant` admitting use, (h) fetch-at-test of `Unknown` ThermoML refusing `Obtain` | `tests/g_data_93.rs::g_data_93_all_eight_arms_planted_and_honest` | `tests/g_data_93.rs::g_data_93_all_eight_arms_planted_and_honest` |
| E2e internal-only evidence CI validation (BD-550.10) | Any `>= 8`-byte payload window in published verdict or §56.0 JSONL log | `tests/e2e_evidence_validate.rs::e2e_ci_validate_over_internal_evidence_publishes_only_verdict_and_reproduces` | `tests/e2e_evidence_validate.rs::e2e_ci_validate_over_internal_evidence_publishes_only_verdict_and_reproduces` |
| G-DATA-91 Event key | old-key | `tests/measurement_events.rs::old_key` | `tests/measurement_events.rs::honest_scans` |
| G-DATA-91 Reprint | reprint-counted | `tests/measurement_events.rs::reprint_counted` | `tests/measurement_events.rs::honest_reprint` |
| G-DATA-91 Groupings | merged-groupings | `tests/measurement_events.rs::merged_groupings` | `tests/measurement_events.rs::honest_groupings` |
| G-DATA-91 Split | split-shared-calibration, split-two-scans | `tests/measurement_events.rs::split_shared_calibration`, `tests/measurement_events.rs::split_two_scans` | `tests/measurement_events.rs::honest_splits` |
| G-DATA-03 lineage | PD-547 | `tests/measurement_events.rs::pd_547` | `tests/measurement_events.rs::honest_shared_lineage` |
| KILL-DATA-01 trigger | kill-ignored | `tests/measurement_events.rs::kill_ignored` | `tests/measurement_events.rs::honest_kill` |
| G-DATA-03 independent clusters | row-inflation | `tests/measurement_events.rs::row_inflation` | `tests/measurement_events.rs::honest_row_count` |
| G-DATA-14 Unit | unit-swap | `tests/measurement_events.rs::unit_swap` | `tests/measurement_events.rs::unit_swap` |
| G-DATA-14 Decimal shift | decimal-shift | `tests/measurement_events.rs::decimal_shift` | `tests/measurement_events.rs::decimal_shift` |
| G-DATA-14 Swapped axes | swapped-axes | `tests/measurement_events.rs::swapped_axes` | `tests/measurement_events.rs::swapped_axes` |
| G-DATA-14 Missing uncertainty | missing-uncertainty | `tests/measurement_events.rs::missing_uncertainty` | `tests/measurement_events.rs::missing_uncertainty` |
| G-DATA-14 Honest agreeing pair | honest-agreeing-pair | `tests/measurement_events.rs::honest_agreeing_pair` | `tests/measurement_events.rs::honest_agreeing_pair` |
| G-ID-03 (BD-126.04) | Durability card missing `recovery_time` | `tests/g_id_03.rs::g_id_03_planted_missing_recovery_time_refuses` | `tests/g_id_03.rs::g_id_03_honest_complete_durability_card_passes` |
| G-DATA-13 (BD-126.05) | PD-549: endpoint card missing a §30.5 mandatory axis (one per M1 key family incl. DSC/DMA Tg and probe tack) | `tests/g_data_13.rs::g_data_13_pd_549_planted_missing_endpoint_axes_refuse` | `tests/g_data_13.rs::g_data_13_honest_complete_endpoint_cards_pass` |
| G-ID-04 lint arm (BD-126.06) | Reference card for ER-V missing `calibration`; reference card carrying only undecomposed `sigma_R` | `tests/g_id_04_lint.rs::g_id_04_lint_planted_missing_calibration_refuses_lint_and_er_v`, `tests/g_id_04_lint.rs::g_id_04_lint_planted_undecomposed_sigma_r_only_refuses_lint_and_er_v` | `tests/g_id_04_lint.rs::g_id_04_lint_honest_complete_same_lab_budget_passes` |
| G-DATA-02 amended: run-rooted (BD-557.06) | Run-rooted chain (with and without renamed provenance string) offered to `Chemdb` | `tests/g_data_02_amended.rs::g_data_02_amended_planted_run_rooted_chain_refuses` | `tests/g_data_02_amended.rs::g_data_02_amended_honest_dsc_latent_heat_and_reported_event_tm_admitted` |
| G-DATA-02 amended: relabelled prediction (BD-557.06) | Forward prediction relabelled `ObservableExtraction` offered to `Chemdb` | `tests/g_data_02_amended.rs::g_data_02_amended_planted_relabelled_forward_prediction_refuses` | `tests/g_data_02_amended.rs::g_data_02_amended_honest_dsc_latent_heat_and_reported_event_tm_admitted` |
| G-DATA-02 amended: rootless handbook (BD-557.06) | Rootless handbook `SecondaryCompilation` value offered to `Chemdb` | `tests/g_data_02_amended.rs::g_data_02_amended_planted_rootless_handbook_value_refuses` | `tests/g_data_02_amended.rs::g_data_02_amended_honest_dsc_latent_heat_and_reported_event_tm_admitted` |
| G-DATA-97: forward trace as observation (BD-557.08) | Fabricated forward trace offered to the observation collection (`Chemdb`) | `tests/g_data_97.rs::g_data_97_planted_forward_trace_as_observation_refuses` | `tests/g_data_97.rs::g_data_97_honest_raw_dma_trace_destinations_roles_origins_and_joint_budget` |
| G-DATA-97: relabelled prediction (BD-557.08) | Prediction step relabelled `ObservableExtraction` on the raw-DMA trace | `tests/g_data_97.rs::g_data_97_planted_relabelled_prediction_step_refuses` | `tests/g_data_97.rs::g_data_97_honest_raw_dma_trace_destinations_roles_origins_and_joint_budget` |
| G-DATA-97: nu_e as independent measurement (BD-557.08) | `nu_e` inference counted as an independent `Measured` observation or anchor | `tests/g_data_97.rs::g_data_97_planted_nu_e_counted_as_independent_measurement_fails` | `tests/g_data_97.rs::g_data_97_honest_raw_dma_trace_destinations_roles_origins_and_joint_budget` |
| G-DATA-97: nu_e to Chemdb (BD-557.08) | Role-bound `nu_e` `LatentStateInference` record offered to `Chemdb` | `tests/g_data_97.rs::g_data_97_planted_nu_e_offered_to_chemdb_refuses` | `tests/g_data_97.rs::g_data_97_honest_raw_dma_trace_destinations_roles_origins_and_joint_budget` |
| G-DATA-18 Month-4 tripwire (BD-124.03) | `PD-548`: a duplicate reprint or quarantined/unadmitted benchmark or pair member counted toward the `>= 5` or matched-pair totals | `tests/g_data_18.rs::g_data_18_pd548_planted_reprint_counted_twice_fails`, `tests/g_data_18.rs::g_data_18_pd548_planted_quarantined_or_unadmitted_counted_fails` | `tests/g_data_18.rs::g_data_18_honest_manifest_count_passes` |
| Month-4 admission and pairs (BD-124.01, .04) | A sealed pack with no committed two-key pair, a disputed pair, rows without their pairs, a row for a claim the pack does not have, a marker file in the pack directory; two labels on one event in any row order; an instrument name read as contact data | `tests/bd_124_tripwire.rs::bd_124_04_only_committed_two_key_records_admit_a_sealed_pack`, `tests/bd_124_tripwire.rs::bd_124_01_matched_pairs_do_not_depend_on_row_order`, `tests/bd_124_tripwire.rs::bd_124_04_contact_keys_are_the_registrys_contact_family` | `tests/bd_124_tripwire.rs::bd_124_04_only_committed_two_key_records_admit_a_sealed_pack` |
| Every family is linted (BD-127.01; NL-04, NL-05) | An interface or constitutive pack with no provenance, or rooted in a run receipt; a non-commercial licence sealed T-OPEN; a request whose provenance is not its extension's; an observation with a latent-state step | `tests/bd_127_families.rs::bd_127_01_the_no_laundering_lint_runs_for_every_family`, `tests/bd_127_families.rs::bd_127_01_the_request_and_the_extension_name_the_same_provenance_steps`, `tests/bd_127_families.rs::bd_127_01_a_latent_state_pack_may_state_its_inference_and_an_observation_may_not` | `tests/bd_127_families.rs::bd_127_01_a_latent_state_pack_may_state_its_inference_and_an_observation_may_not` |
| `constitutive-v1` units and grammar (BD-127.03; §32.1) | `degC` and `bar` read as SI; kPa declared as a temperature; one card under another licence; model cards as an observation pack; the rows the pinned compiler's own tests refuse | `tests/bd_127_families.rs::bd_127_03_a_unit_is_converted_or_refused_never_read_as_si`, `tests/bd_127_families.rs::bd_127_03_model_cards_are_calibrated_and_share_the_pack_licence`, `tests/bd_127_families.rs::bd_127_03_the_source_grammar_is_the_pinned_compilers` | `tests/bd_127_families.rs::bd_127_03_the_source_grammar_is_the_pinned_compilers`, `tests/bd_127_families.rs::bd_127_03_the_emitted_source_is_exact_and_reads_back` |
| `interface-tsv-v1` third body (BD-127.02) | A third body named `-`, which reads back as none | `tests/bd_127_families.rs::bd_127_02_a_third_body_that_would_read_back_as_absent_is_refused` | `tests/bd_127_families.rs::bd_127_02_a_third_body_that_would_read_back_as_absent_is_refused` |
| Placement decides on the files (BD-127.05; NL-10) | Origin, role, tier, sidecar, compiled bytes, a part or an extra file changed after emission; a model, latent-state or share-alike pack offered to `data/chemdb`; another rights record; a T-OPEN pack under a record that permits facts only; an open card fitted on a facts-only input | `tests/bd_127_destinations.rs::bd_127_05_placement_reads_the_files_not_the_fields`, `tests/bd_127_destinations.rs::bd_127_06_unit_upstream_staging_rules_nl03_and_open_data_91` | `tests/bd_127_destinations.rs::bd_127_05_placed_packs_read_back_through_the_seal`, `tests/bd_127_destinations.rs::bd_127_05_placement_reads_the_files_not_the_fields` |
| G-DATA-16 (BD-127.08) | Destination-dependent header field written per destination (`Chemdb` vs `LedgerComputed`) | `tests/g_data_16_05.rs::g_data_16_planted_destination_header_field_fails` | `tests/g_data_16_05.rs::g_data_16_honest_identical_blake3_across_destinations_passes` |
| G-DATA-05 re-ordered claims (BD-127.08) | Re-ordered claims in compiled output violating canonical order (OPEN-DATA-10 default red disposition recorded alongside) | `tests/g_data_16_05.rs::g_data_05_planted_reordered_claims_fails` | `tests/g_data_16_05.rs::g_data_05_honest_parity_and_open_data_10_red_disposition` |
| G-DATA-05 dropped normalization receipt (BD-127.08) | Dropped normalization receipt in compiled `FSMODPK` model pack (OPEN-DATA-10 default red disposition recorded alongside) | `tests/g_data_16_05.rs::g_data_05_planted_dropped_normalization_receipt_fails` | `tests/g_data_16_05.rs::g_data_05_honest_parity_and_open_data_10_red_disposition` |
| G-DATA-92 strip extension (BD-556.06) | A permission-keeping consumer that drops `uncertainty_ext`, `protocol_ext`, or `rights_ext` (L22) and retains the claim's permission | `tests/g_data_92.rs::g_data_92_arm1_strip_extension_planted_permission_keeping_fails` | `tests/g_data_92.rs::g_data_92_arm1_strip_extension_honest_refuses_and_downgrades` |
| G-DATA-92 covariance-only change (BD-556.06) | A seal computed over compiled bytes (`pack.bin`) only, ignoring covariance edits | `tests/g_data_92.rs::g_data_92_arm2_covariance_only_change_planted_compiled_only_seal_fails` | `tests/g_data_92.rs::g_data_92_arm2_covariance_only_change_honest_moves_composite_and_seal` |
| Uses without their extension (BD-556.02) | A joint-uncertainty use of a pack whose manifest lists no `uncertainty_ext`; a protocol-bound use of one whose optional `protocol_ext` is absent | `tests/bd_556_composite.rs::bd_556_02_a_use_needs_its_extension_even_when_the_manifest_does_not_list_it` | `tests/bd_556_composite.rs::bd_556_02_mandatory_extension_detection_per_ext_and_1000_seeded_property` |
| Downgrade target and report (BD-556.03) | An unlisted `--to-schema`; the legacy manifest without `--strip` reporting "no extensions dropped"; `--out` in the pack, in its partition, or through a link to them | `tests/bd_556_composite.rs::bd_556_03_to_schema_is_checked_against_the_matrix_and_reports_every_loss`, `tests/bd_556_composite.rs::bd_556_03_the_loss_report_is_never_written_into_a_pack_or_partition` | `tests/bd_556_composite.rs::bd_556_03_downgrade_loss_report_and_1000_seeded_grants_never_wider_property` |
| Lossy migrations (BD-556.04) | A row the entry neither keeps nor drops; a registry entry that names no dropped row, or loses `rights_ext` and keeps `ChemdbPlacement` | `tests/bd_556_composite.rs::bd_556_04_a_lossy_migration_drops_only_the_rows_it_names_and_refuses_others` | `tests/bd_556_composite.rs::bd_556_04_pack_compat_matrix_and_1000_seeded_lossless_roundtrip_property` |
| G-DATA-92 old-schema round trip (BD-556.06) | None (honest-only arm per §32.10 / BD-556.06: oldest supported legacy schema emits full `LossReport`) | `tests/g_data_92.rs::g_data_92_arm3_old_schema_round_trip_honest_full_loss_report` | `tests/g_data_92.rs::g_data_92_arm3_old_schema_round_trip_honest_full_loss_report` |

Each of the first four G-DATA-14 tests runs three matched controls and three planted pairs through the
binary twice. The fifth checks three additional clean pairs only. The data lead owns this gate.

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
  until BD-181's pinned compile matches the lock. The `constitutive-v1` reader follows the pinned grammar but writes
  its own compiler id and hash domains, so its content hashes are not xtask's.
- `emit_agnostic` checks `required_axes` against the `present_axes` the caller states, not against the bytes. The
  rights record id of a pack is a field beside its files: `fchem.rights-ext.v1` has no place for it, so a pack read
  back from disk names no record.
- The month-4 count reads records, not sources: it does not re-read a publication, compare a pair's value with the
  pack's claim, or check that the pair and the claim name the same property. A pair that a third reader resolved has no
  committed form and stays out. `fs_qty::Dims` holds whole powers, so no pack can state an effusivity (its time power
  is a half) until upstream can; contact temperature and heat flux can be stated.
- A downgraded view is a report beside the original pack. No reduced pack is written.
- Never commit restricted or quarantined bytes (AGENTS.md; quarantine tier); the licence allow-list holds (NL-04).
- A re-key relabels an upstream row; it is not a measurement, an anchor or a FrankenSim edit (§8.5; ADR-019). The five
  rows stay `parity-unverified` under OPEN-DATA-10, and the "corpus seal" they resolve under is the `data/chemreg`
  store seal over their records, pinned in `data/journeys/j-a-01-touch/fixtures/rekey.toml` (committing
  `data/chemreg/SEAL` is BD-056's).
- OPEN (BD-055): the KILL-ID-01 fallback records "push UA-03" but filing UA-03 with FrankenSim is the owner's; the
  G-ID-02 re-key receipt is a draft log line, not a signed receipt.
- A re-key view is not a pack: `RekeyView::check_offer` runs NL-03, INV-DATA-05, NL-01 and NL-02. The BD-053 harness
  (which reads pack files) is not run over the view; `tests/rekey.rs` shows the upstream files fail NL-08 under it
  (no `fchem.sidecar.v1`), after the corpus scan has refused them for having no COMPOSITE.
- A lint pass means a pack's declarations are consistent with the NL rules, not that a root is a real acquisition, a
  licence string is what its source grants, or a consistent card is true.
- OPEN (BD-053): the NL-05 chain types (`RootKind`, `StepKind`, `ProvenanceChain`, `fchem.provenance-ext.v1`) are M0
  stand-ins in this crate; BD-557 (M1) replaces them with `ChainRoot` and `TransformRole` and adds the M1 G-DATA-02
  arms. The §29.6 catalogue has no code for NL-02, NL-03, NL-04, NL-08 or CG0-09 (reported to the lead). §48.3 does
  not say whether CG0-09's 1e-10 and 1e-12 are absolute or relative: the species checks read 1e-10 relative to the
  sum of term magnitudes, the kinetics check 1e-12 absolute in ln K, both literals in `lint::card` rather than rows
  of `fchem-gate-tolerances.toml` (INV-VV-02; reported to the lead). The NL-08
  worker-side re-import guard is `fchem-wire`'s (§43); BD-081.16 runs a real worker trace through this check.
- BD-056: the M0 `data/chemdb` is the empty sealed partition (no pack is two-key curated, licence-cleared and
  consumer-bearing at M0, and no FrankenSim pack may be copied in). OPEN (BD-181): no owned clone or pinned xtask
  binary, so `upstream.lock` records `xtask_binary unbuilt BD-181` and the NL-03 guard hashes the pinned cargo
  checkout's `data/matdb/`, not the clone's tracked files. `xtask check-substrate` (BD-019) now runs live on `main`.
  `fchem-pack seal --write` without `--receipt` still writes (the xtask `--seal` wrapper does not pass one yet;
  reported to the lead). The census is a text count of FrankenSim's files, not its compiler's reading.
