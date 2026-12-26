# SR0 implementation status

This is a partial implementation of the M0 identity and formulation foundations, not a completed M0 gate or an admitted chemistry model. The comprehensive plan remains the specification. Full beads stay open until their complete acceptance evidence exists.

## Available foundation

### Counting reported measurements

For a reported-event slice, pass the decoded MVC manifest, source works, transcriptions and any two-key decisions
to `fchem_packs::identity::Census::for_manifest`. Use `events().len()` for the physical count and `group_count()`
for the number of dependence groups. `MvcManifest::counted()` lists complete claim rows. It can include several
copies of the same measurement. Inspect `disagreements()` before using any reading.

Pass a complete event-to-side map to `Census::split`. A split through a dependence group or family refuses
`FCHEM-DATA-SPLIT-CUTS-GROUP`. The [MVC example](../../crates/fchem-packs/tests/measurement_events.rs) uses
synthetic readings over one parsed repeat identifier. BD-125 owns the run on a sealed corpus.

### Running a lineage audit

Use a separate directory for each predeclared draw. Prepare the three tab-separated inputs below, then run

```sh
cargo run -j 1 --locked -p fchem-packs --bin fchem-pack -- audit-lineage --root "$workspace" --date "$audit_day" "$audit_dir"
```

Use the UTC audit date in YYYY-MM-DD form. The workspace needs a sealed `data/chemdb` observation partition
and the sealed `data/chemreg/licence-map.toml`.
The command creates `sample.tsv` exclusively before opening `lineage.tsv`. It leaves the draw in place on failure.
It writes a new `audit.tsv` and prints the same bytes on success. The inputs are

- `manifest.tsv` from `MvcManifest::encode`, with a reported event and occurrence for every claim. Use full
  display IDs. The manifest binds the partition seal. It does not authenticate the underlying measurements.
- `frame.tsv` with one `draw` row (unsigned seed, positive per-family size), one `regime` row per family (name)
  and a `member` row for every claim (pack ID, claim ID, PolymerSpecId, family). Separate all cells by tabs.
  Each distinct polymer gets one rank. Small families contribute all their polymers.
- `lineage.tsv` with `work` rows (role, lowercase hex of the canonical SourceWork). Roles are `B` for Bicerano,
  `VK` for van Krevelen, `both` or `other`. Include both reference lists, even if unused. A `row` contains
  lowercase hex of the canonical physical event, publication ID, locator, extractor, 64-digit lowercase hex
  two-key digest, unit, digitization radius, signed value in ticks, family, repeatability, batch, lot, lab,
  calibration, thesis, copied table, operator and pipeline. Use `-` for absent optional groups after family.
  Put molecular dynamics labels on separate `md` rows (family, event ID). They contribute zero experiments.
  For each work, add a `terms` row with the full work ID, source class (`ordinary`, `TraPPE`, `PI1070` or
  `unknown`), the verbatim licence string and the BLAKE3 digest of the curator's clearance record (`b3:`
  followed by 64 lowercase hex digits, or `-` for unresolved terms). The audit checks every ancestor of
  every contributing publication, even for polymers outside the sample. It reports a tier per dataset pack.
  A missing review, incompatible tier, unknown source, TraPPE or PI1070 holds the dataset in quarantine for
  this Tg use. A digest records an attribution. It does not authenticate a reviewer or issue a rights grant.

The [executable fixture](../../crates/fchem-packs/tests/measurement_events.rs) builds these inputs in
`audit_dataset`. Preserve the BLAKE3 digest of `audit.tsv` independently when freezing the evidence draw.
Pass that digest, the frozen corpus seal, the draw date and both directories to `identity::audit::admit`.
It replays the audit and refuses a changed or late record. The caller supplies the trusted date and digest.
No signature, external timestamp or human blinding is established here.

Below 14 sampled clusters, keep the regime labelled with its count, shelve promotion and acquire MVC-2.
At 14 or above, the count criterion permits continuing the evaluation. Neither result establishes rights,
validation or a real Tg corpus audit. `Unmeasured::record` distinguishes an unavailable or blocked audit at
the M1 date from an observed miss.

### Other foundations

- `fchem-elements`: 118 element-symbol identities, the pinned and sourced CIAAW standard-atomic-weight pack, interval molar mass, checked exact `Rational` and `RationalInterval` arithmetic, the §30.1 canonical codec and the content identity `Id<K>`, and typed refusals with repair actions. BD-551 adds the pack's version, content hash and applicability predicate on every molar-mass claim, a pinned AME2020 nuclide-mass table for the stable nuclides of H, C, N and O (values cross-checked row by row against CIAAW's republication, uncertainties widened by k = 6), isotope-specific molar mass for labelled formulas as a separate claim, and the predicate check (`FCHEM-ID-ISOTOPE-CONVENTION`). BD-604 adds the five §45.5 numerical property types (numerical semantics, bound provenance, replay scope, stochastic estimand, portability) and their composition rules: a `Verified` claim needs `Proof`, `ExhaustiveDomain` or `VerifiedInterval` bound provenance, else `FCHEM-CLM-BOUND-UNPROVEN` (`require_sound_bound`).
- `fchem-formula`: the §13.2 formula grammar, nested groups, explicit isotope labels, hydrates, charge and deterministic canonical composition. Parsing is bounded to 16 KiB and 64 group levels.
- `fchem-formulation`: exact commanded simplexes with derived feed, package-A and solids bases, explicit mass/pphp basis derivation, and water-aware OH/NH/acid equivalent and NCO-dose arithmetic with exact interval endpoints and source-preserving conversion receipts; plus the BD-041 identities: `IngredientRef` (molecule, polymer spec, PCM subassembly or opaque supplier grade), `LotReceipt`, `FormulationId`, `ProcessRoute`, `ProcessRouteId` and `CandidateDesign`. Simplex closure over 32 slots measured p50 10.71 µs and the index ratio p50 5.95 µs at `80bb9a1` (`ovh-a`, `x86_64-linux-16cpu`), both meeting the ≤ 20 µs TARGET (improved from 39.3 µs / 354.5 µs; calibrated at M1; `docs/delivery/bench/BD-041_closure.json`).
- `fchem-molgraph`: molecular graphs built through a builder or read from OpenSMILES, a sourced valence table that refuses and never repairs, minimum cycle basis rings, a declared aromaticity model, tri-state stereo and tautomer flags, and the canonical `MoleculeId` (32-byte BLAKE3 over the canonical certificate). Canonical identity at 200 heavy atoms measured p50 0.839 ms at `2a00ed2` (`hz2`, `x86_64-linux-16cpu`, `reps=1000`), meeting the ≤ 1 ms TARGET (improved from 9.09 ms baseline at `299281e` and 6.17 ms pre-optimization on `hz2`; calibrated at M1; `docs/delivery/bench/BD-036_15_canonical_identity.json`).
- `fchem-polymer`: `PolymerSpec` (repeat units with typed attachment sites, architecture, end groups, a measurement- or supplier-backed MWD that never infers a distribution from moments), `PolymerSpecId`, network-model output records and a BigSMILES subset checked against a 45-string suite.
- `fchem-registry`: the content-addressed record store keyed by full 32-byte ids, `StructureRef` over the §30.2 structure kinds, the closed `chemreg` phase vocabulary and the `MaterialStateId` mapping. Ingredient, formulation and route identities come from `fchem-formulation`, and polymer and network identities from `fchem-polymer`. Resolving a polymer spec or a PCM subassembly to a structure refuses `FCHEM-ID-MISSING-AXIS`, because the plan's five structure kinds name no mapping for either (open for a plan ruling).
- `fchem-specimen`: `SpecimenRef` (lot-bound or virtual and marked synthetic), ordered `ExposureHistory` hashed in order and never as a dose, parent-bound state checkpoints and `ObservationRef` over FrankenSim's `fs-matdb`.
- `fchem-claim`: the claim and colour core: FrankenSim's evidence envelope plus origin and form axes, sealed `EstimatedDeclaration`s and weakest-input composition, plus BD-048's slot types and slot registry (checked by `check-slots`). It also holds the typed refusal value (`{code, what, fix}`, BD-066) that the J-B-02 journey returns, and the proxy-transfer refusal (BD-068.06): a formulation claim whose evidence chain cites only gate results, model outputs or proxies refuses `FCHEM-CLM-PROXY-TRANSFER`, firing KILL-WEDGE-14 on a flagship journey. BD-450 adds operation-scoped permissions: an unordered `UsePermission`, grants built only by `grant()` under GR-0 to GR-8 (GR-2 and GR-3 recompute their exact binomial tests from the record's raw pairs), the implication rules IR-1 to IR-4, NL-07 composition and permission policy v1 (`registries/permission_policy.toml`, 26 ceiling rows quoted from the plan, fingerprint pinned). At M0 the rank and contrast records, family contracts and provider scopes are taken on the caller's word (until BD-063 and BD-117), GR-4 and GR-8 grant nothing (their inputs are uninhabited), and GR-7's K-VER admission exists only as a test stand-in (BD-075, BD-136). It mints neither `Verified` nor `Validated`.
- `fchem-admit`: the only admission verifier (exactly one `AdmissionVerifier` impl, checked by `check-color`). K-VER mints `Verified{lo,hi}` only for model-free definitional claims from an enclosure it recomputes, and only when that enclosure's bound provenance is `Proof`, `ExhaustiveDomain` or `VerifiedInterval` (else `FCHEM-CLM-BOUND-UNPROVEN`); a requester's proposed colour is a private request field, never a public `Color`. K-OBS and K-PROMO deny every request at M0.
- `fchem-packs`: licence tiers read from `data/chemreg/licence-map.toml` (a row with a single curator stays T-QUARANTINE), quarantine that keeps restricted bytes out of git, the corpus seal over `pack.bin` with a recomputed composite digest, MVC manifests, the NL-01 and NL-03 pack lints, `fs-matdb` pack import (FrankenSim's `seed-v1` packs read as `parity-unverified`), the `material-tsv-v1` emitter and the `fchem-pack` binary, plus BD-053's no-laundering lints and chemdb purity checks.
  The [BD-056 seal](../delivery/BD-056/seal_record.toml) covers four CC-BY-4.0 literature packs in
  `data/chemdb`. The `data/chemreg` seal covers five registry records. The upstream lock pins the
  FrankenSim xtask binary digest and four seed Tg packs. A binary pin alone establishes no parity
  result. `fchem-pack seal --write --receipt` re-verifies a passing `check-corpus-licenses` receipt.
- `fchem-vv`, behind the non-release `gauntlet` feature: the gate and planted-defect registers, the tolerance reader, the asymptotic-range fitter (G-VV-CG1-02) and the liveness harness (G-VV-CGR-06) with its `fchem-liveness` binary. Its first run over a full workspace test run found all 16 registered gates live (24 honest/planted pairs from nine crates); flipping one planted test to `FAILED` in that capture turns its gate red. It also holds the journey target that `cargo xtask journey run` drives, and the CG5 determinism gates and CGO oracle gates (`gauntlet::det`, `gauntlet::oracle`). The journey target carries the outcome ratchet (BD-068.07–.09): each stage's evaluation-context digest is recorded in the receipt, and a stage that was green may refuse later only under a registered invalidation event (content-addressed and attributed; none is accepted as cryptographically authenticated, OPEN-OWN-100); a refusal with the context unchanged fails as a regression. `xtask journey run` loads the registered events (`ledger/invalidations/*.event`) and the journey's baseline receipt, and the target applies the ratchet before the receipt is written (`journey::ledger`, BD-068.01).
- `fchem-runtime`: the sole asupersync `Cx` constructor, the region tree, budgets mapped to RULE 1.1 envelopes and the versioned `RuntimeProfile`, plus BD-602 and BD-030's `ResourceContract`: the eleven §46.7 currencies charged separately, one allocator, a `KernelBudget` checked at every checkpoint, every attempt, retry and resume charged to its lineage, and the §46.8 campaign objects (running a campaign refuses `FCHEM-SUB-CAMPAIGN-UNAPPROVED` until OPEN-OWN-02 is ruled). Its limits are cooperative, not OS enforcement.
- `fchem_formula::conservation::verify_reaction`: accepts signed rational coefficients, constructs the exact matrices and calls FrankenSim's conservation verifier unchanged. It checks element and charge bookkeeping; it does not solve reaction coefficients or establish chemical feasibility.

Charges use the normative sign-first grammar: `SO4-2` and `[Cu(NH3)4]+2`. A spelling such as `SO42-` is read literally as 42 oxygen atoms and charge −1, without guessing the author's intent. Isotope labels survive parsing and the explicit isotope-aware balancing path; the older manual `--reaction` adapter remains ordinary-element-only.

## Identity revisions and microstructure (BD-552)

The M0 identity revision slices implement the following public APIs. They do not close the full G-ID-90 gate.

| Slice | Available behavior |
|---|---|
| BD-552.01 | `EquivalenceClass` binds normalization identity, version, purpose and normalized form. Separate `NormalizationReceipt` records preserve raw input and the actual ingredient. The SMILES adapter checks the existing canonical graph identity and recomputes imported receipts. |
| BD-552.02 | `EquivalenceMapping` records OneToOne, Split, Merge or Unresolved transitions with complete class preimages, author, reviewer and rationale. It validates cardinality and context; no claim or evidence authority transfers through a mapping. |
| BD-552.03 | `FormulationConceptId` hashes the founding recipe alone. `FormulationLineage` retains historical recipes and full submitted batch metadata, validates directed replacements, supports competing branches and atomically refuses invalid appends. |
| BD-552.04 | `InterpretationStore` retains competing and superseded `InterpretationRevision` records for one unchanged specimen, sharing existing `ObservationRef` records. Revisions never duplicate or erase observations; imported observations for synthetic specimens refuse. |
| BD-552.05 | `Microstructure` states sequence architecture, exact dyad/triad tacticity correlations and branch-length number fractions. Explicit declarations enter PolymerSpec v2 identity. Unknown-only specifications retain their original v1 bytes and IDs. |
| BD-552.06 | `GraphInvariantProof` and `check_transport` permit only checked, closed-graph element-composition or formal-charge preservation. Every empirical-property transfer and physical-evidence merge refuses at M0, including a declared PropertyTransfer purpose. |

For example, alternative input spellings retain separate receipts while sharing one checked graph class:

```rust
use fchem_registry::{Normalization, NormalizationId, NormalizationReceipt};

fn main() -> Result<(), fchem_registry::Error> {
    let normalization = Normalization::new(NormalizationId::new("fchem-canonical-graph")?, 1)?;
    let first = NormalizationReceipt::from_smiles(normalization.clone(), "CCO")?;
    let second = NormalizationReceipt::from_smiles(normalization, "OCC")?;
    assert_eq!(first.class().id(), second.class().id());
    assert_ne!(first.id(), second.id());
    Ok(())
}
```

Recipe re-encoding currently accepts one registered OneToOne CanonicalGraphIdentity mapping of changed direct
molecule references per append. It preserves amounts, bases, steps, conversion receipts and slot metadata. It
refuses nested-ingredient, polymer and grade replacements, and any already reached successor, including reversion
or convergence. `specification(id)` recovers the full prior specification for another append; `heads()` returns
all live branches. Mapping attribution is recorded text, not an authenticated signature or scientific proof.

Changing a normalizer label does not implement a new perception model. Parent/tautomer retrieval algorithms,
registered empirical transport models and inference of missing polymer microstructure remain unimplemented.
Observation counts refer to distinct stored M0 ObservationRef identities, not independently deduplicated physical
measurement events. A formulation concept is never an implicit property or evidence lookup alias.

New regression suites are `fchem-elements/tests/codec_versions.rs`, `fchem-polymer/tests/microstructure.rs`,
`fchem-registry/tests/{equivalence,equivalence_mapping,formulation_concept}.rs`, and
`fchem-specimen/tests/interpretation.rs`. All 44 focused tests passed on the pinned nightly: codec 3, polymer 9,
equivalence 9, mappings 7, formulation concepts 9 and interpretations 7. The complete elements and polymer suites
also passed 71 and 79 tests respectively, including the focused cases, with zero failures or ignored tests. The
bounded broader run ended with exit 124 during registry compilation after 1067.892 seconds; no registry full-suite
tests or later package suites ran. Its before/after Rust and Cargo source hashes matched, so no source changed
during that run. These are local kernel checks using identical first-party sources and the unchanged pinned
FrankenSim dependency through an isolated manifest; they are not rch/DSR or scientific-admission evidence.

After integrating the concurrent upstream work through `99c0c04`, the checkout's production sources, registries
and manifests matched published commit `44f7f9d`; only README and this status document differed. A final combined
rerun of the 44 focused tests plus the new upstream `model_input_enclosures` tests started on that code, but the
execution service disconnected before returning any test result. That final integration run is unverified; the
successful counts above belong to the preceding runs. The pinned formatter check passed for all 22 touched Rust
files. Full G-ID-90, qualified-host determinism and substrate/scientific admission remain open.

## Build and source identity

Use the pinned `nightly-2026-08-31` toolchain:

```bash
cargo test --locked --workspace --all-targets
cargo fmt --all -- --check
```

The production manifests pin FrankenSim to `dca8bbb841e4f1303660983800cd6b8f6343fa16` (`fs-qty`, `fs-blake3`, `fs-matdb`, `fs-evidence` and their closure; `fchem-vv` adds `fs-vvreg`, uses `fs-mms`, `fs-casebook` and `fs-detaudit` as dev-only oracles, and keeps `fs-eproc`, `fs-package`, `fs-checker` and `fs-crosswalk` behind an off feature). `fchem-runtime` depends on asupersync (FD-16), named as 0.7.0 and resolved by the root `[patch.crates-io]` to git revision `9c64d5d890577de8d5ae414adf8250c14bc196bd`; it brings crates.io dependencies, all recorded in `Cargo.lock`. The upstream checkouts are read-only; no conservation or hashing implementation is copied into this repository.

Verification ran 66 passing Rust tests on the pinned nightly with an unchanged checkout of that upstream revision, using the owned-clone path fallback in an isolated validation manifest. The submitted first-party Rust source was identical. The cloud environment repeatedly disconnected and its normal Git dependency fetch did not complete; the Git source transport and the full substrate/DSR/rch admission gates are therefore not certified by that run. The lock records the same two upstream packages and the exact Git source identity. Formatting passed and first-party Clippy passed with warnings denied. Six real CLI processes also passed independent Python JSON parsing: nominal coating, nominal foam, missing-water refusal, hydrate parsing, balanced reaction and unbalanced-reaction refusal. Both refusal processes exited 2. The nominal doses matched independent `fractions.Fraction` calculations exactly; the formula checks independently asserted atom counts, charge and full certificate encoding. This is kernel test evidence, not a full G-SUB or §0.2 completion claim.

At 8a6921b (nine M0 crates: elements, formula, molgraph, polymer, registry, specimen, claim, admit and runtime), the exact committed tree was exported and tested through rch: `cargo test --workspace --locked -j 1` ran 115 test binaries, 499 tests passed and 0 failed. Later commits were verified the same way, each on its exact committed tree: `fchem-packs` at 8e44593 (131 binaries, 544 tests), the formulation identities with the registry adopting them at 7bf7902 (140 binaries, 597 tests) and `fchem-vv` at 2615b8d (with `--features fchem-vv/gauntlet`: 151 binaries, 644 tests), the journeys at 2446116 (194 binaries, 987 tests), the second review pass at b8eb84a (194 binaries, 997 tests), the seals at 67c1433 (198 binaries, 1009 tests) the determinism and oracle gates at 38f178d (209 binaries, 1072 tests), the J-B-02 refusal journey and the remaining `check-chem-claims` rules at cef7068 (222 binaries, 1165 tests), the resource contract and the numerical property types at f7622d1 (247 binaries, 1285 tests), `check-color` and `check-substrate` at 7c207f6 (256 binaries, 1356 tests), the outcome ratchet, `check-ratchet` and `check-maturity` at da276ce (263 binaries, 1400 tests), and `cargo xtask ci`, the private K-VER request proposals and the bound rule on the mint path at 0674f28 (271 binaries, 1475 tests), with 0 failed in each. From 0674f28 the suite runs as two rch runs (the workspace without `xtask`, then `xtask`), because one run at `-j 1` no longer fits RULE 1.1's 3600 s on a congested fleet. Each crate carries a `CONTRACT.md` and honest and planted arms for its gates; gate evidence records, the ledger and DSR do not exist yet, so no crate bead is closed.

## Workspace checks (`cargo xtask`)

`xtask` is std-only and runs locally (`cargo xtask <check>`; alias in `.cargo/config.toml`). Each check has planted
negatives and honest controls in `xtask/tests/`.

- `check-schedule` (G-SUB-05) checks `registries/schedule.toml` against the §44.2–§44.3 crate map.
- `loc` (G-SUB-07) reports non-test LOC per crate against `registries/loc_budget.toml`.
- `check-scope` (G-SUB-07) requires each crate's module families to lie inside its charter.
- `check-contracts` (INV-SUB-13, CGR-07) requires every `CONTRACT.md` to carry the ten headings of
  `docs/templates/CONTRACT.md`, and no section to shrink below 80 % unless its lines survive elsewhere.
- `check-layers` (INV-WEDGE-01) requires that no core crate depends on `data/journeys/` or a gym crate.
- `journey --check-schema --lint` (BD-018) validates the `data/journeys/` specs against `schedule.toml`, and runs the
  INV-WEDGE-01 identifier and literal lints over the crates.
- `check-log <file.jsonl>` (BD-018) validates §56.0 JSON-lines logs against `docs/delivery/LOG_SCHEMA.md`.
- `journey run <ID> --profile <p>` (BD-064) runs a journey through the `fchem-vv` journey target and writes its
  ledger lines and receipt (see Journeys below).
- `check-chem-claims` (BD-059, partial) checks `fchem-claims.json`, the claims registry: a number a journey or crate
  shows needs a row there, and is withheld without one.
- `check-slots` (G-RUNG-09) checks the slot registry and its laws (BD-048).
- `check-corpus-licenses` (G-DATA-06) is the corpus licence firewall (BD-054); with `--seal` a passing run hands its
  receipt to `fchem-pack seal --write --receipt`.
- `check-tolerances` (G-VV-CGR-05), `check-non-deletion` (G-VV-CGR-07) and `check-closures` (G-VV-CGR-08) are the
  tolerance ratchet, the never-delete rule over gate ids and registries, and the closure-evidence check (BD-060).
- `check-oracles` (G-VV-CGO-01) keeps every oracle a noted dev-dependency, off the runtime path it verifies (BD-061).
- `check-det-lints` (G-VV-CG5-03) refuses platform `powi`, platform libm and misplaced `// det-ok:` escapes in
  crates that claim or would claim cross-ISA determinism (BD-062). With only x86_64 lanes recorded in the rch fleet, every
  `cross-isa` declaration fails closed to `same-isa` (`docs/delivery/SINGLE_ISA_BRANCH.md`).
- `check-cargo-env` (BD-030) requires `.cargo/config.toml` to cap `RAYON_NUM_THREADS` at an integer in 1..=8.
- `check-color` (G-VV-CGR-03, G-VV-CGR-04; BD-023, BD-050.04) is the colour firewall: no positive `Verified` or
  `Validated` construction outside `fchem-admit` (INV-CLM-01), no bare admitted-colour handle or public raw `Color`
  field in a public type, no promotion from a numerical-only layer to an authority type, and exactly one
  `AdmissionVerifier` impl, in `fchem-admit` (INV-CLM-02). It reads source and rustdoc JSON, so it does not see colour
  minted by macros, build scripts or code behind a disabled cfg.
- `check-substrate` and `check-runtime-identity` (BD-006, BD-019; G-SUB-02, G-SUB-04) hold the singleton rules (one
  asupersync, each FrankenSim crate once), the `Cx` rules, the forbidden-package and Franken-only dependency rules, and
  `forbid(unsafe_code)` on every crate root.
- `check-ratchet` (INV-SUB-06, BD-025) caps the closed enums the plan names (protocol kernels, IR opcodes, worker
  request kinds) at their registered ceilings; all three crates are still to build, so each counts 0.
- `ci [--lane merge|nightly|weekly]` (BD-027, BD-068.01) is the one CI command (`docs/delivery/CI.md`). It runs every
  registered check of the lane and judges each check's planted and honest arms from the same run. It runs every
  `EveryMerge` journey and profile through `journey run`, under one RULE 1.1 lane deadline, and exits 1 naming every
  failure. A check that does not exist yet fails as MISSING with its owning bead, and a file under `.github/workflows/`
  fails.
- `check-maturity` (BD-024) checks `registries/capability-maturity.json` against FrankenSim's L1–L5 names and fails an
  M-phase written where a date field needs a month.
- `check-durability-horizon` (BD-139.03, BD-139.04; §9.6, OPEN-OWN-08) evaluates DUR4 roster eligibility against
  `on_test_month <= 36 - H`, refusing late entries (`FCHEM-DUR-OUT-OF-HORIZON`) and excluding them from the denominator.

At 2ba65f1 all of them passed on the working tree's crates, and `cargo test -p xtask` passed 87 tests through rch.
As of 2026-12-05 (after `BD-600`/`BD-601`/`BD-610` plan compiler/scheduler, `BD-069` build-time checks, `BD-074` docs
checks, `BD-605` integrity/upstream-audit, `BD-553` `bundle-check`, `BD-603` `dsr-qualify`/`integrate`, `BD-561`
`check-leads`, and `BD-063` `check-gates`/wedge manifest), `xtask` is ~59.0k non-test LOC against its 6,900 diagnostic
ceiling (total main workspace ~119.8k / 339.8k non-test LOC; 12 M0 product crates ~60.7k LOC).
The owner ruled on 2026-11-30 that LOC budgets never block work: `loc` is a diagnostic, its bands and ceilings gate
nothing, and no `BUDGET-AMEND` is needed.

Historical verification on top of `873b852a` follows. For the review at `d4f35003` and subsequent local
repairs see the [11 December reality check](../delivery/REALITY_CHECK_2026-12-11.md).

- **Locks, registries, and merge-lane checks:** `franken-stack.lock` (`BD-004`) covers all 20 §41.4 rows (`FD-01`..`FD-20`); `registries/licences.toml`, `registries/trusted-boundary.toml`, `registries/capacity.toml`, and `registries/lifts.toml` are populated under `registries/non_deletion.toml` (`91` registries total). All **30** non-journey merge-lane `xtask` workspace checks pass, including `check-durability-horizon` (`docs/delivery/BD-139.04/on_time_roster.toml`), `check-stack-lock --integrity`, `check-licenses`, `check-journey-coverage` (`11/12` M0 crates exercised, `0` frozen), `plan check`, `plan schedule`, and `bundle-check` (`BD-553`/`G-DATA-94` over `planning/evidence-bundle/v1/`: `47` entries = `18` `Resolved` + `29` honestly `Unavailable` awaiting `BD-004.01`'s FrankenSim git bundle or `E039`).
- **DSR qualification & integration (`BD-603`, `G-SUB-103`):** `xtask dsr-qualify` and `xtask integrate` verified across all 13 arms in scratch repos (out-of-tree policy authority, hermetic clean export, canonical BLAKE3 `execution_input_digest` with 1,000-case property, SHA-256 DSR aggregate receipt join, single-transaction bare-repo CAS). Hosted `dsr quality` build-host run and real `main` integration remain open (`BD-603.09`/`.10`).
- **Purpose-specific rights (`BD-550`, `G-DATA-93`):** `crates/fchem-packs/src/rights/` (`RightsRecord`, default-deny `evaluate_use`, `KILL-DATA-90` `FreezeLatch`, conservative `meet_scopes`/`derive_record`, `tier_of`, `EvidenceStore`, `fchem-pack rights audit`); `41` two-curator `RightsRecord` files + `freeze-latch.toml` under `data/chemreg/rights/`; `data/chemreg/SEAL` resealed (`59` files); `check-corpus-licenses` passes with all 13/13 checks live (`docs/adr/OPEN-OWN-13-f-default.md`). `BD-550` beads remain open behind `BD-052`/`BD-054` and `OPEN-OWN-13(f)`.
- **Part VII acquisition leads (`BD-561`, `G-DATA-95`):** `data/chemreg/leads/` (`SCHEMA.md`, BLAKE3-sealed `palle-2023.v1.toml`, `serrano-2021.v1.toml` with doctoral-thesis `root_source_work_id`, `vevere-2025.v1.toml`, all honestly `FAIL` with `counted = 0` in `census.toml`, `12` gaps in `open_own_06_gaps.toml`, `3` `QUEUED` drafts in `requests.toml`) verified live by `xtask check-leads` (symlink rejection across reports, `SCHEMA.md`, `source-register.toml`, `rights/*.toml`, `census.toml`, `open_own_06_gaps.toml`, and `requests.toml`, without reading through symlinks).
- **D-013 staging, M0 liveness & wedge manifest (`BD-063`, `BD-058`):** `74`-row `crates/fchem-vv/registers/g_vv_staging.toml` (`M0=29, M1=18, M2=17, M3=10`) and frozen `docs/delivery/wedge-1-manifest.json` (`5` canonical keys, `keys_blake3=b3:388088ab28d8cd0f97f63c0fb1238070f80ffc2cd261b9cd231b52c8afb76598`, `manifest_blake3=b3:39af566c7542aa1b4c0bbc9b23dbbfc1cfce3045ce5a30c68ff88a328fade24e`), both protected by `registries/non_deletion.toml`. `check-chem-claims` accepts optional top-level `gate_evidence` and enforces Rule-2-backed `--wedge-manifest [--enforce-kill-vv-01]` (preserving both `kill_vv_01` and `claims_check` in `--json` on rejection). Live `xtask check-gates` verifies staging parity, strict JSON, single/dual-ISA `G-VV-CG5-02` rules (rejecting `PASS` on `dual-isa` without a passing `cross_isa_arm`, validating `cross_isa_arm` even on stale commits), `G-RUNG-01` bundle rules (preserving declared `FAIL`), and wedge-manifest integrity — reporting `0/29` met / `29` pending and `0/5` wedge green (`KILL-VV-01` fired). All **29/29** D-013 M0 `G-VV-CG*` gates carry kinds in `gates.txt`, tolerance entries (`58` total), and live planted/honest pairs in `crates/fchem-vv/src/planted/entries.rs` (superseding the earlier 16-gate first run above).
- **Valence coverage & full PolyMetriX parse (`fchem-molgraph`, `fchem-polymer`):** Added IUPAC/Greenwood–Earnshaw `Cd 0 2 MET` and `Cd 2 0 ION` rows to `crates/fchem-molgraph/src/valence_table.txt`, with end-to-end unit/integration tests (`fchem-molgraph --lib valence` 3/3, `--test valence` 6/6, `fchem-polymer --test psmiles` 5/5 including rows `3347`/`3501`, `--test polymetrix_controls` 8/8, `--test polymetrix_harness` 7/7). Live two-pass `polymetrix_full_set_two_runs` over the pinned 7,367-row Zenodo `15210035` CSV (`rch`, `vmi1293453`, `j-30139647887672034`, `351.09s`, `33.4 MiB` RSS) passed **2/2** with **`parsed = 7,239 / 7,367`** (up from `7,237`, `98.26%`), **`FCHEM-IO-SMILES-VALENCE = 0`** (down from `2`), `FCHEM-IO-BIGSMILES-DESC = 128` (intentional `=`/`#` attachment-site rows per M0 subset), `0` panics, `0` untyped, and byte-identical two-run comparison form (`run_digest = 0074f44c01fa51a148d17ce72b69acbe61c092bd9e01f2bc2ead87378913b069`; `docs/delivery/G-WEDGE-00-row4.parse.toml` stays at its `2026-12-01` `7,237` baseline floor until `BD-039.06` re-runs with a committed `FCHEM_GIT_REV`).
- **Staged milestone physics annex (`annex/`):** `fchem-rung-network` (M1) and `fchem-rung-meso` (M2) verified live against the active M0 crates: **238/238** tests passed across 30 suites (`0 failed, 0 ignored`, `vmi1227854`, `j-30139647887672010`), plus `cargo clippy --locked --manifest-path annex/Cargo.toml --all-targets -- -D warnings` exit 0 (`vmi1227854`, `j-30139647887672025`, after resolving `large_enum_variant` in `cellular.rs` / `pcm_population.rs` and `chunks_exact` → `as_chunks` in `annex/support/formulation/route.rs`; 53/53 affected tests re-passed, `j-30139647887672027`). The subsequent `annex/fchem-rung-network/src/plateau.rs::NetworkDensity` correction rejects `InputKind::Command` on achieved `reference_volume_m3`/`reference_mass_g`, including no-network results. Sourced specifications, measurements, illustrative supports and derived reference quantities retain their bounds and provenance. Synthetic reference fixtures now name illustrative sources; two new regressions cover command refusals and all accepted source-kind combinations. These changes have received source review but still require pinned native execution; they do not extend the preceding historical test counts or open M1.
- **Supplemental open-data discovery (`BD-014` / `BD-015` V2):** Append-only supplements `docs/delivery/BD-014_CROSSLINKED_PU_SERIES_SUPPLEMENT_V2.md` and `docs/delivery/BD-015_PCM_COMPOSITE_DOIS_SUPPLEMENT_V2.md` (leaving the BLAKE3-pinned `BD-073.05` baselines unmodified: `a2ef76dd...` and `2ee05fe8...`) record full-text-XML + Crossref-verified CC-BY-4.0 hits across 220+ screened Europe PMC XML records and OpenAlex snowballing: best neat crosslinked-PU series with direct raw DMA `E'` `5 → 6` members (`10.3390/polym13081255`), a pure-organic `10`-film sucrose-crosslinked PU family (`10.3390/ijms23147904`, `PMC9319899`, **8** with DMA `ν_d = E'/(3RT)` `IndirectUnderModel`, all 10 with DSC `Tg` + toluene swelling `ν_e` + gel% + tensile `± SD`), a borderline `8`-member siloxane-hybrid PU xerogel series (`10.3390/polym13234256`), a `4`-member PCU series (`10.3390/polym13244381`), and qualifying paraffin-in-polymer PCM DOIs `1/6 → 3/6` (`10.3390/polym13121987`, `10.3390/ma11101896`; plus non-counting M2 `J-A-03` foam-mechanics asset `10.3390/polym14194058` EPDM + RT70HC), while quarantining `10.1016/j.est.2024.110675` after Crossref revealed Elsevier TDM rather than CC-BY.
- **Admission smoke, upstream asks, and tracker:** `docs/delivery/UPSTREAM_ASKS.toml` holds **26** Appendix F asks (`BD-011`, `BD-012`, and `BD-301.02` closed; `forwarded = ""` pending owner routing) with `KILL-SUB-05` checkpoints recorded in `docs/delivery/BD-140/kill_sub_05_checkpoints.toml` (`BD-140.01` closed; `2027-05-30` deadline) and `OPEN-OWN-02` updated in §53.2 (`BD-070.01` closed); `tests/admission-smoke/` covers `G-SUB-01`, `BD-005.03`, `G-SUB-02` (`BD-006`), `X-R1-8` (`BD-007`, `ADR-121`), and `G-SUB-03` (`BD-010.01–.03`, 3,880-item `v0_rustdoc_baseline.tsv`); `BD-068.03`/`.04`, `BD-003.03/.04/.06/.07/.08`, `BD-072` (`ADR-122`/`123`), `BD-011` (`.01–.04`), `BD-301.02`, `BD-140.01`, and `BD-070.01` are verified and closed (**57** beads closed total; all 39 remaining zero-blocker non-epics are genuinely waiting on owner rulings/actions, `2027-05-30` checkpoints, or open upstream deliverables); `probes/w7-md-pilot/` holds the std-only `X-B2-1` probe (`BD-009`). `cargo clippy --all-targets -- -D warnings` passes cleanly on `fchem-vv --features gauntlet`, `xtask`, `fchem-molgraph`, `fchem-polymer`, and `annex/`. Note: Linux `rch` builds `xtask` cleanly (`RCH-E327` keeps macOS `./target/debug/xtask` unoverwritten), so modified `xtask` subcommands (`check-gates`, `check-leads`, `check-chem-claims`) are executed remotely via `cargo run -p xtask -- ...` until a Darwin rebuild runs.

At that snapshot the merge lane remained red on J-A-01 and J-B-01. The current illustrative calculations and the
remaining J-A-01 matrix failure are described [below](#journeys). Closure checks alone cannot establish merge eligibility.

Builds and tests run under ADR-120's cooperative exception, not a qualified boundary
(`docs/delivery/BUILD_PATH.md`). Its limits are cooperative: 8 jobs, 8 Rayon threads, 8 test threads and a
3600 s wall limit.

## Parse formulas and check reactions

The formula example exposes the parser and the upstream conservation adapter directly:

```bash
cargo run --locked -p fchem-formula --example formula -- 'CuSO4·5H2O'
cargo run --locked -p fchem-formula --example formula -- 'SO4-2'
cargo run --locked -p fchem-formula --example formula -- --reaction -2 H2 -1 O2 2 H2O
cargo run --locked -p fchem-formula --example formula -- --balance C3H8 O2 --to CO2 H2O
cargo run --locked -p fchem-formula --example formula -- --balance '[2]H2' O2 --to '[2]H2O'
```

Formula mode emits `fchem.formula.v1` with canonical composition, exact integer count strings, retained isotope
labels and charge. The hydrate above becomes `H10O9SCu`: 10 H, 9 O, 1 S and 1 Cu. Canonical order is atomic number,
with isotope identity preserved; it is a composition identity, not a molecular-structure identity.

Reaction mode takes signed exact `COEFFICIENT FORMULA` pairs: negative reactants, positive products. It returns
`fchem.conservation.v1` with the full BLAKE3 certificate for element and charge conservation. Reordering terms,
rescaling rational coefficients and adding cancelling spectators preserve that certificate. Coefficients are
supplied by the caller in `--reaction` mode.

`--balance REACTANTS --to PRODUCTS` solves the existing bounded exact nullspace problem and returns
`fchem.balance.v1`: positive primitive integer coefficients as strings, canonical formulas in caller order and the
full conservation certificate. An ordinary solved reaction now has the same certificate as the manual verifier;
cancelled labelled spectators do not fork that identity. Balance mode explicitly conserves isotope labels, while
the older `--reaction` mode retains its ordinary-element-only contract. Duplicate compositions, ambiguous balances,
unused species and wrong-side solutions refuse rather than guessing a reaction. This is bookkeeping, not a
prediction of chemical feasibility. The CLI and coefficient-solver regression suites passed 23 tests on the pinned
nightly using the exact pinned FrankenSim Git sources through the isolated annex workspace; this is local kernel
verification, not a qualified rch/DSR or scientific-admission receipt.

An unbalanced input such as `--reaction -1 H2 -1 O2 1 H2O` emits `fchem.refusal.v1` with
`FCHEM-ID-COMPOSITION-UNCLOSED`, repair actions and exit 2. Isotope-bearing manual `--reaction` requests also refuse,
because that upstream proof is not a nuclide-conservation proof; use the explicit `--balance` path for labelled
species. Success and `--help` exit 0. All paths produce one JSON
line; argument count, individual formula size, nesting and total input bytes are bounded. Successful outputs remain
unadmitted and do not assert kinetics, thermodynamics or physical feasibility.

## Run a formulation calculation

The example is a usable command-line entry point over the public library API. It is not the planned `fchem` daemon/CLI.
All values below are the plan's illustrative inputs, not a production formulation.

```bash
cargo run --locked -p fchem-formulation --example pu -- \
  --polyol diol 70 108 116 \
  --polyol triol 10 320 340 \
  --water 0.06 --nco 21.5 22.1 --index 105
```

Each polyol takes `NAME MASS_G OH_LOW OH_HIGH`. Other active-hydrogen sites use
`--equivalent NAME MASS_G EW_LOW EW_HIGH`, with equivalent weight in g/eq. Exact rational strings such as
`5257/150` are accepted. The foam example on a 100 g polyol reference basis is:

```bash
cargo run --locked -p fchem-formulation --example pu -- \
  --polyol polyol_a 70 56 56 --polyol polyol_b 30 170 170 \
  --equivalent deoa 0.5 5257/150 5257/150 \
  --water 1.8 --nco 31 31 --index 90
```

Output is one JSON line with schema `fchem.pu.balance.v1`, exact rational endpoints, units, the full PU-CONV-1
convention digest and all conversion inputs/receipts. Every result says `authority: unadmitted` and
`scope: conditional arithmetic`. The interface requires explicit water, NCO content and target index;
`--water 0` is a declared dry assumption, never evidence of dryness. Missing inputs, invalid bounds, duplicate
contribution labels, non-closure and overflow return a typed refusal with repair actions and exit 2. Success/help
exits 0; `--help` returns its argument schema as JSON.

The library additionally accepts sourced moisture intervals, an explicit acid-counting convention and exact
simplex derivations. OH, additional-H and acid contribution labels must be unique across channels. Different labels
cannot prove that two inputs describe disjoint physical functional sites; that declaration remains the caller's
responsibility. The command example excludes acids explicitly and labels its supplied property ranges as
user-declared specifications, not verified datasheets.

| Illustrative case | Exact nominal required isocyanate mass | Approximate value |
|---|---|---|
| §31.5 coating, counting 0.06 g water | `87151535349/2098471270` g | 41.530964 g |
| §31.6 foam, counting 1.8 parts water and DEOA | `1434706003860957/31374455730100` g on the 100 g polyol basis | 45.728475 pphp |

The coating's full declared OH/NCO ranges produce a required-dose interval of about [39.615110, 43.500284] g;
the foam ranges produce about [44.061152, 47.450463] pphp. These are enclosures of conditional arithmetic over the
supplied input ranges, not batch-performance bounds or a guaranteed single production dose. The §31.6 explicitly
dry comparison gives about 21.351821 pphp, demonstrating why water accounting is mandatory.

### Compile a complete recipe file (BD-041)

The `recipe` example connects the strict `fchem.recipe.v1` compiler to executable JSON output, including the
recipe's identities, source declarations and ordered process route:

```bash
cargo run --locked -p fchem-formulation --example recipe -- \
  crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml
cargo run --locked -p fchem-formulation --example recipe -- \
  crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml
```

Pass `-` instead of a filename to read standard input. Reading is limited to 256 KiB before parsing; malformed UTF-8,
unknown options, unreadable files and invalid recipes return one `fchem.refusal.v1` JSON line and exit 2. Success
returns one `fchem.recipe.report.v1` line and exit 0. `--help` also returns JSON and exits 0.

| Report fields | Meaning |
|---|---|
| `input.document_blake3` | Hash of the submitted document bytes, distinct from its normalized formulation identity. |
| `formulation_id`, `slots` | Exact recipe identity, ingredient and molecule/polymer references, nested capsule core/shell identities, roles, commanded amounts and input sources. |
| `entry_basis`, `bases`, `basis_steps` | Exact feed, package and solids fractions, totals and their derivations; no repair of a nonclosing mass-fraction declaration. |
| `route`, `candidate_design_id` | Ordered typed process operations and setpoint trajectories, route identity and the combined candidate identity; `null` when no route was declared. |
| `balance_nominal`, `balance_range` | Separate PU calculations at labelled nominal inputs and over their full stated ranges. |
| `achieved_index_nominal`, `achieved_index_range` | The index achieved by the actual commanded isocyanate dose, at nominal values and over the ranges. |
| `compilation_receipts` and per-result `receipts` | Conversion relations, PU-CONV-1 identity, input origin/source and exact rational interval endpoints. |

An amount derived `from_index` is an exact command at the labelled nominals, not a guaranteed dose across the
datasheet ranges. `mass_g` uses the declared gram batch. `pphp` calculations use a 100 g batch of the declared polyol
reference slots; a mass-fraction recipe uses a one-gram reference for any stoichiometry. The latter two conventions
do not establish a physical batch size. A recipe with no target index emits identity and basis information with
`null` balances, rather than inventing a zero or a reaction model.

For a supplier's active-H equivalent weight of 44–46 g/eq with a labelled value of 44.25 g/eq, write
`eq_weight = [44, 46], eq_weight_nominal = 44.25` in the slot. The index calculation uses the labelled value to
set a dose and both endpoints to bound the achieved index. The nominal must be a number inside the closed range.
The reader never infers a midpoint. An exact declaration such as `eq_weight = "105.14/3"` already supplies its
own value and rejects a second nominal. The short form `nominal` remains specific to OH, acid and NCO ranges.

Every supplied card must match its slot's ingredient identity and include its role. Explicit molecular water must
be neutral, unlabelled H2O under PU-CONV-1; an opaque water grade retains an explicit ordinary-water assumption in
the receipts. One ingredient may supply disjoint OH and COOH sites, using separate `oh_number_nominal` and
`acid_number_nominal` fields when both ranges are present. A total active-H equivalent weight alongside component
OH or acid capacity refuses to prevent duplicate site accounting. The water-omission counterfactual first requires
the complete original recipe to pass identity, basis and total validation.

The report preserves declared source-document hashes but does not retrieve or verify those documents. Its
`admitted` flag stays false, its authority is `unadmitted`, and its scope is conditional arithmetic. No reported
nominal or interval is an experimentally verified batch property. The focused regression suites are
`tests/recipe_integrity.rs` and `tests/recipe_cli.rs`; the existing recipe and G-DATA-15 suites retain the plan's
exact coating and foam known answers.

The four focused suites passed 34 tests on the pinned nightly using identical first-party Rust sources and the
unchanged pinned FrankenSim dependency through an isolated validation manifest. The subsequent broader
all-targets run was interrupted by an execution-service disconnection and has no reported result. These focused
checks are local kernel evidence, not rch/DSR qualification or scientific admission.

### Use a recipe file in the network and foam models

`RecipeDecl::bind_pu` connects the strict reader to the existing bound PU, network, gas, PCM and thermal kernels.
Its `recipe::RecipePuContext` supplies `batch_mass_g: Option<Rational>`, an explicit `residual_water_g` input and
per-slot `inactive` rationales. The returned `BoundRecipePu` keeps the original compiled document and separately
scaled physical-batch balance. A `mass_g` file uses its resolved gram total when the optional total is absent; a
supplied total must agree. Pphp and mass-fraction files require a positive physical total. Neither reference basis is
silently treated as a physical batch. Full assay ranges and sources survive, while added moisture changes achieved
stoichiometry without changing a nominal-derived isocyanate command.

The staged `network`, `foam` and `foam_thermal` commands accept `--recipe FILE` as the first option after
`--bound-pu`. `-` reads a bounded UTF-8 document from standard input. File mode accepts `--batch-g`,
`--residual-water-g`, `--exclude SLOT RATIONALE` and optional `--expect-formulation`. The recipe supplies its own
ingredients, assays, target index, acid convention and route. Manual property overrides and a second `--design`
refuse. The nested `design.recipe_document` is the same complete report produced by the standalone recipe command,
including the document digest and source-document verification status.

Run the illustrative foam recipe as an explicitly commanded 1,000 g batch:

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example foam -- \
  --water-reaction exhaust-limiting-reagent --loss-model co2-only \
  --retained-co2-fraction 0 0 illustrative "complete escape premise" \
  --whole-batch-at-foam 3 "all declared feed present at the free-rise step" \
  --bound-pu --recipe crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml \
  --batch-g 1000 --residual-water-g 0 0 illustrative "zero additional moisture premise" \
  --exclude surfactant "no participating sites premise" \
  --exclude catalysts "no participating sites premise" \
  --exclude mpcm "intact conserved capsule premise"
```

This emits the full original recipe and its physical batch masses, gas support and exactly closing composition.
Supplying the existing `--core-dsc` inputs adds the core-identity-matched latent budget; the existing
`--joint-latent-segment` option then propagates a declared correlated support. A DSC card is never invented from the
recipe file. The same foam arguments can follow `foam_thermal`'s `--foam` delimiter together with separately supplied
effective bulk properties and a selected article point.

The strict route identifies operations but does not resolve names such as `polyols` or `additives` into a material-flow
graph. File-mode foam therefore requires `--whole-batch-at-foam ZERO_BASED_INDEX SOURCE` selecting the original
route's single `Foam` operation. The result retains the source and route ID and states `topology_verified: false`.
This is an explicit whole-feed modeling premise, not a reconstructed mixing history. Manual stream routes continue
to require their original complete topology check and cannot use this flag to bypass it.

The coating file feeds the existing network model without re-entering its PU chemistry:

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example network -- \
  --conversion 0.95 1 illustrative "declared conversion support" \
  --functionality polyester_diol 2 "illustrative diol functionality" \
  --functionality triol 3 "illustrative triol functionality" \
  --functionality hdi_trimer 3 "illustrative trimer functionality" \
  --select-equivalents polyester_diol 32/229 \
  --select-equivalents triol 660/11221 \
  --select-equivalents hdi_trimer 2074197/9626015 \
  --water-network bifunctional-linker \
  --bound-pu --recipe crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml \
  --residual-water-g 0 0 illustrative "zero additional moisture premise" \
  --exclude solvent "no participating sites premise" \
  --exclude catalyst "no participating sites premise"
```

The selected equivalent counts are the exact labelled-nominal points inside the retained assay ranges. Functionality,
conversion, water connectivity and any later mechanics inputs remain explicit model premises; OH number alone does
not supply them. Disjoint OH and COOH sites now aggregate under one physical slot in downstream models, while total
equivalent-weight overlap and hiding declared reactivity behind an exclusion refuse.

The new controls are `tests/recipe_bound_pu.rs`, `tests/bound_pu_sites.rs`, and the annex
`recipe_network_cli`/`recipe_foam_cli` suites. They exercise the existing file fixtures through the actual downstream
kernels, including matched DSC, correlated latent capacity and thermal binding. All outputs remain conditional and
unadmitted, and the annex remains outside the M0 workspace schedule.

## Journeys

`cargo xtask journey run <ID>` runs a bundle from `data/journeys/` and records the outcome, colour and verdict
of each stage. Add `--profile <p>` for J-A-01. An absent later stage is neutral at M0. With `--json`,
`result` contains the checked receipt, including the stage outputs and their registry keys. The `receipt`
and `log` fields retain the file paths. Their BLAKE3 digests are `receipt_digest` and `log_digest`.
Replays in the same ledger keep the first receipt and log intact. Later filenames include the log digest.
Use the returned paths to retrieve a run. Only clean results can replace the comparison baseline.

```sh
cargo xtask journey run J-A-01 --profile known-answer --out-root target/foam --json
cargo xtask journey run J-B-01 --out-root target/coating --json
```

- **J-A-01 known-answer** verifies the mass fraction of the entire capsule slot in the commanded feed.
  The full-transition upper budget is 3/10 × 200,000 J/kg of capsules, or 60,000 J/kg of composite.
  It remains an unscored `Estimated` prior. Neither composition closure nor a DSC integral licenses these
  two distinct quantities. The calculation cannot establish useful heat transfer or a cooler surface.
- **J-A-01 real-anchor** refuses `FCHEM-DATA-RIGHTS-PURPOSE` at identity. The specified FSRI memory-foam matrix is
  absent from the sealed corpus. Its [rights record](../../data/chemreg/rights/fsri-materials.toml) grants no permission
  to obtain it, compute with it or use it for validation. No other foam stands in for it.
  At `038db0a1`, recipe and latent budget reported `Failed` because identity withheld their inputs. Since
  `998bfd0b` they carry the same refusal with zero attempts. BD-027.12 accepts this outcome only for real-anchor
  at M0. It grants no permission to use the pack and does not apply to known-answer or to M1.
- **J-B-01** verifies identity and the exact stoichiometric calculation. The old recipe at `d4f35003` lacked
  both bindings. The updated [recipe](../../data/journeys/j-b-01-network/recipe.toml) selects the following
  two existing rows.

```toml
index_claims_row = "formulation/sr0-pu-conv-1/commanded-isocyanate-index"
equivalents_claims_row = "formulation/sr0-pu-conv-1/active-hydrogen-equivalents"
```

Each key enables one nominal quantity. The commanded index is `6100465829017/58101023566` and the balance
is `2765596/13476421` equivalents under PU-CONV-1 and the declared card values. K-VER covers the conditional
calculation. No network response, achieved conversion or tack follows. Missing keys withhold the corresponding
values. Swapped keys fail. The stage records four receipt IDs for the two nominal values and their two
ranges. Revocation of any one withdraws the joint statement with `FCHEM-CLM-NO-ADMISSION`.

**J-B-02** answers the service-life question with the typed refusal `FCHEM-DUR-SERVICE-LIFE` and a measurement
plan citing registered protocols. K-OBS and K-PROMO both deny. The transcript at `873b852a` demonstrates
a resolvable refusal. It gives no evidence about how long a coating will last.

J0-touch also has a revocation fixture (BD-068.09). A registered revocation of its `w_pcm` K-VER receipt makes the
recipe and latent-budget stages refuse `FCHEM-CLM-NO-ADMISSION` naming the event; integrity still passes and coverage
falls by exactly those two stages.

The two new rows are `formulation/sr0-exact-simplex/pcm-capsule-feed-mass-fraction` and
`pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite`. They grant no operations. BD-027.12–13
track permitted matrix evidence and the response to missing uncertainty.

## Staged network and thermal calculations

`annex/Cargo.toml` makes the existing M1/M2 kernels independently runnable against the current core APIs and the
exact root FrankenSim pin. This preserves the root workspace exclusion and the schedule gates. Shared adapters
retain the full recipe, source labels and process commands. Detailed mixing, foam, cut, package-input and
split/merge routes now use the core version-2 stream codec and yield genuine route/candidate identities.
It records commanded material flow and setpoint profiles, including previous-value interpolation, without
predicting achieved state. Existing fully representable version-1 routes retain their original identity bytes.

The network path now includes a conditional trapped-entanglement permanent member and a separately reported
relaxing amplitude. It requires explicit linear-precursor contour fractions, a sourced precursor plateau and
junction constraint factor, and matching dry-volume, phase, temperature and frequency references. An unsupported
optional entanglement declaration leaves valid chemical-network outputs available with a scoped refusal.

`pcm_inventory::BoundPcmRecharge` connects a complete formulation/capsule/DSC binding to isothermal or chronological
recharge. It keeps the full melting inventory and reports available and unrecharged capacity in total J and J/g
of final article. The `j0_foam_recharge` example is explicitly synthetic. Its output is conditional next-melt
capacity under the reference protocol, not crystallization heat, contact cooling or an integrity measurement.
Exact zero-hold and zero-hazard population endpoints remain zero rather than acquiring a positive subnormal
capacity through outward accumulation.

`recipe_foam_recharge` now exposes that complete path for user-supplied strict recipe files through the existing
foam adapter. It binds explicit population classes to the full capsule identity and DSC scan, requires sourced
hazard cards for every class/stage, and preserves chronological growth and the original latent inventory. Selected
composition points and correlated latent conditioning refuse until the consumer can retain that conditioning.
See [recipe-driven chronological recharge](RECIPE_RECHARGE.md) for the input contract and a complete synthetic run.

See [the annex usage guide](../../annex/README.md) for commands and model scope. The full annex workspace
`--all-targets` run passed 292 test executions across 38 binaries, including shared adapter tests compiled into
multiple entrypoints. Separate focused checks passed 23 formula tests and three exact-input enclosure tests.
Six actual formula CLI processes and three actual recharge CLI processes additionally passed
independent Python JSON checks. These checks used the pinned nightly and exact FrankenSim Git revision; they are
local kernel verification, not qualified rch/DSR, a complete journey receipt or scientific admission.

### Mobile-species migration

The staged `fchem-rung-meso::migration` module implements a conditional, nonreacting
mass-bin screen from plan §16.4 / BD-353. Its source is a named mobile inventory:
the chemical-network sol total constrains the chemical bins, while additives and
previously entered external migrants are declared separately. Every bin retains
its fragment/chemistry assumption and nonreacting premise. This does not identify
soluble molecules from precursor names or turn chemical sol into measured
extractables.

For a homogeneous film of area A and thickness L with one perfect sink, the
early-time model transfers `m_i * 2 sqrt(D_i t / pi) / L` from bulk to the sink.
The result reports per-bin and total mass, surface accumulation in kg/m² and the
remaining bulk amount. Coefficients must be explicitly Fick mutual diffusivities
in the polymer-fixed frame on a mass-per-current-volume basis, with sourced
support covering the entire depletion range, temperature and material state.

This runnable GF-52 control uses equal masses of fast and slow bins:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example migration -- \
  --film-mass-kg 1 --chemical-sol-mass-kg 0.05 0.05 --inventory-source 'illustrative GF-52 split' \
  --area-m2 1 --thickness-m 0.01 --temperature-k 298 --time-s 1000 --state dry --face top \
  --max-fourier-number 0.01 --fixed-domain 1 1 1 0 'nonswelling premise' \
  --experiment-source 'one perfect sink premise' \
  --diffusion-semantics fick-mutual polymer mass-per-current-volume \
  --bin fast chemical-sol 0.025 0.025 0.0000000000001 0.0000000000001 illustrative 'fast D fixture' \
  --bin-support fast 290 310 0 1000 dry 'constant D over depletion' \
  --bin-assumption fast 'declared fast chemistry bin' 'no reaction touches fast bin' \
  --bin slow chemical-sol 0.025 0.025 0.000000000000001 0.000000000000001 illustrative 'slow D fixture' \
  --bin-support slow 290 310 0 1000 dry 'constant D over depletion' \
  --bin-assumption slow 'declared slow chemistry bin' 'no reaction touches slow bin'
```

Its accumulated mass is 0.55 times that of the same total sol entirely in the
fast bin, despite identical chemical sol fraction. To ask about an unknown split,
change both bin mass pairs to `0 0.05`, keeping the shared chemical total at 0.05.
The kernel optimizes over that continuous box-plus-total set and returns lower
and upper accumulation, preserving the constraint. It recommends extract GPC or
LC-MS to reduce the source ambiguity. Adding `--point` refuses this unresolved
inventory; it never silently selects equal masses or an average diffusivity.

Success, help and refusals are single JSON records; refusals exit 2. `--help`
lists the complete schema. Output retains original and feasible mass supports,
all sources and diffusion semantics, geometry, intake and sink faces, the shared
total, and the explicit fixed-domain declaration. The numerical enclosures apply
to the declared model. The reported kinematic error is separate and the selected
Fourier cutoff is an early-time assumption, not a certified finite-film error.
Unsupported times, depletion, swelling, state or diffusion semantics refuse.

The exact `MassLedger` API also books sourced transfers across bulk, surface,
wipe, counterface, external medium and vapour for a selected nonreacting bin.
It conserves that bin's mass and cannot overdraw a reservoir. The sink model
reports correlated bulk/sink intervals rather than pretending their endpoints
are independent observations.

Focused checks cover GF-52 at multiple times, identical-bin splitting, seeded
admissible allocations, exact-zero release, conditional uncertainty, domain and
kinematic boundaries, six-reservoir conservation and the CLI. Results remain
Estimated/unadmitted. General PDE evolution, partitioning, incoming external
flux, evaporation, reactions, moving domains and self-to-mutual conversions are
outside this slice; no tack or service-life verdict is produced.

#### Follow a finite film through depletion

Use `--model finite-slab` in `migration` and omit `--max-fourier-number` to
evaluate the complete constant-D solution for a uniform film, one perfect sink
and the opposite face sealed. This explicitly selected model works beyond the
early-time cutoff. It approaches the available inventory through a finite-slab
series with an enclosed remainder; it does not cap the short-time formula.
Both models enforce the same temperature, concentration, state and swelling
declarations. The default remains `early-time`.

The complete coating control can use that model directly:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --example j0_network_migration -- --model finite-slab --time 10000000000
```

The long elapsed time in this numerical control demonstrates finite-inventory
depletion; it does not predict coating lifetime. Remaining bulk mass is computed
directly so small positive tails survive when the released fraction is close to
one. Diffusivity support containing zero retains its possible immobile component.
Underidentified chemical bins still share their declared sol total and produce
a constrained range with an assay recommendation. Every result remains Estimated
and unadmitted, with the recipe, process route and transport assumptions retained.

#### Connect the recipe-bound network to migration

`NetworkMobileInventory::from_network` accepts a retained `BoundNetwork`, its
matching `NetworkSolution`, explicit `NetworkMobileAssignment` values for every
generated precursor population, a film mass and optional separately declared
additive/external bins. It preserves the original PU/network binding, all sources
and the complete conversion support. Assignments are sourced transport
approximations: precursor shares do not determine which molecular fragments
diffuse together or identify their diffusivities.

The adapter multiplies network shares by the **participating precursor mass**.
It separately reports chemical sol on the **whole-film mass** basis. Conserved
network mass, including gel, plus the declared supplemental mass must fit that
film. Its resulting box-plus-total set is an explicitly labelled outer relaxation
of network conversion correlations. Exact zero sol stays zero; positive small
supports are never discarded or replaced with a midpoint.

The complete illustrative coating control runs with:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --example j0_network_migration -- --time 1000
```

It reads the embedded strict `illustrative-2k-pu-a.toml` fixture, recompiles the
from-index isocyanate dose and full card support, applies an explicitly
illustrative conversion interval [0.95, 1], and assigns sourced synthetic mutual
diffusivities to the precursor-attribution bins. The original route is retained
but is not simulated to obtain conversion. The full charged batch is assumed
retained; solvent and catalyst remain in the film mass but their mobility is
outside this control. The report makes that exclusion explicit.

`--batch-scale 2` doubles the original exact gram commands, recomputes the dose
and doubles the exposed area at fixed thickness. The normalized formulation
identity and composition remain unchanged; physical masses and commands are
reported separately. Total transferred mass scales with the batch while
accumulation per area remains invariant. `--time 4000` exposes the square-root
time dependence inside the declared early-time support; `--time 0` returns exact
zero transfer. The output retains the complete original recipe report, physical
binding, every precursor-to-bin assignment, diffusion domains, network and film
mass bases, and per-bin transport results. This is a conditional control rather
than a qualified migration prediction for the recipe's real processed coating.

`recipe_network_migration` accepts arbitrary supported strict recipe files or stdin through the same physical
PU/network binding. The film is the original batch, or with an explicit premise that batch without the ingredients that
have evaporated completely. It uses participating precursor mass for network sol. Stable slot/functionality selectors map every precursor;
participating water needs its own sourced mapping. Each positive network-excluded slot must be assigned a mobile
mass support or an explicitly immobile remainder, with their coupled sum equal to that slot's retained mass.
Chemically inactive solvent or catalyst therefore cannot disappear from the transport accounting.

The command supports both sink models, preserves original property support and explicit equivalent selections,
and refuses a point query when inventory is underidentified. The route is retained without inferring conversion.
See [user-recipe network and migration](RECIPE_MIGRATION.md) for a complete runnable synthetic input, output fields
and physical scope. Focused controls cover recipe/route/source retention, mixed-functionality selectors, water,
ratio-recipe scaling, excluded-slot closure, transport domains and typed refusals. File and stdin process runs
produce the same scientific payload, and every process emits a single strict JSON record.

#### Reacted molecular profiles through exposure histories

`CheckpointTransport::history` and `CheckpointTransportEvolution::history`
continue the same numerical molecular profile through repeated advances,
finite-receiver carrier replacement, explicit partial receiver replenishment,
and wet/dry boundary changes. The exact
reaction checkpoint, shared water identity, retained entries and persistent
damage remain unchanged. Current, wiped, retired and newly introduced material
are accounted separately, with numerical species/element/isotope reconciliation.
New charges are exact supplied inputs; evolved values never become exact ledger
entries. Controls and accepted numerical work remain shared across the history.

The existing `migrant_film` file/stdin command accepts an ordered `history` tail
and emits a final `fchem.migrant-film-history.v1` record with every action and its
audit. The [complete guide](MOLAR_FILM_HISTORY.md) and
`hydrolysis-film-history.transport` provide an explicitly synthetic extraction,
carrier-replacement and drying example. Carrier replacement supplies none of the
tracked molecules. A partial tracked-water or solvent refill uses
`exchange_receiver` / `exchange-receiver` with a complete exact incoming-mole
map, preserving the unremoved numerical bath. Incoming totals are not scaled
by the exchange fraction again; the combined bath must fit the declared
transport domain. `hydrolysis-film-refill.transport` supplies a complete
synthetic refill-and-dry example. The subsequent exchange source and regression
tests have been independently reviewed but still require native execution.
This remains fixed-geometry, fixed-temperature, passive neutral transport with
sourced constant D. Simultaneous reactions, inferred kinetics, tack acceptance,
service life and scientific admission remain outside the slice. New Rust tests
are supplied for the library and command. A direct pinned-native-rustc diagnostic
of history snapshot `d90ecb0` (the history source published in `ef1ec56`) compiled
all 18 real library dependencies and passed 54 focused Rust integration tests:
meso history 10 and molar film 7; durability history 8, film transport 9,
history CLI 11 and existing CLI 9. The actual example binary also compiled.
This was an 8 GiB, two-core diagnostic using the real pinned upstream sources,
not a Cargo/rch/DSR or full-workspace admission gate.

The native process suite exposed nondeterministic ledger-envelope telemetry:
`ts` and `elapsed_ms` can differ between file and stdin runs. Its scientific
equivalence checks now exclude only those two top-level integer fields for the
declared ledger schema, preserving exact comparison of all scientific and
provenance data. The process suite still requires a successful rerun; the
executor went offline after the initial native diagnostics.

#### Finite-film profiles and receiving reservoirs

The staged `film_migration` library and example extend transport beyond the
early-time sink approximation. A selected mass and mutual D are explicit for
each bin; all original supports and the shared chemical-sol constraint remain
attached. The fixed-volume film uses cell-average amounts, explicit boundaries
on both faces, and a conservative adaptive finite-volume evolution. A finite
partition receiver can saturate and return material to the film. External-only
bins start at exactly zero bulk mass and enter from a separately charged face
reservoir.

The [finite-film contract](../../annex/fchem-rung-meso/CONTRACT.md#selected-finite-film-transport)
contains a runnable source-only ingress control and the full K/h convention.
`film_migration --help` documents the bounded CLI grammar. Results report each
cell, both face reservoirs, signed interface transfer and numerical rejection
and closure diagnostics. Positive sourced thermodynamic support, constant-D
applicability and fixed-domain kinematics are checked before evolution. Numerical
trials cannot cross the declared concentration domain or repair negative amounts
by clipping. The original uncertainty is retained but only the selected scenario
is evolved; step-doubling estimates do not certify total discretization error.
This supplies functional parts of BD-190 without closing its full verification,
evaporation, moving-domain, material-data or scientific admission requirements.

`FilmHistory` and the `film_history` example preserve the evolving profile across
successive time segments and clean-carrier replacement of finite receivers.
Wiped amounts remain booked by face, and all subsequent segments must conserve
the original per-species total. Replacing an external source does not recreate
its charge or instantly remove material from the film. An ordered `--history`
tail supplies `--replace-receiver FACE FRACTION SOURCE` and `--advance TIME`
events; the complete initial report and every event's audit remain in the JSON.
See [receiver replacement and histories](../../annex/fchem-rung-meso/CONTRACT.md#receiver-replacement-and-continuing-film-histories)
for the scoped physical premise and executable continuation.

The explicit `--evaporating` face law adds a sourced film-side transfer
coefficient and requires ambient concentration exactly zero. Escaped mass is
retained in a non-returning vapour ledger through later history segments.
The law includes the half-cell film resistance, approaches the perfect-sink
limit as the transfer coefficient increases, and does not infer gas/polymer
partitioning, vapour pressure or latent heat. An independent Robin eigenmode
checks four-level spatial convergence of both the film and vapour amount.

## Off-graph Tier-B probe (`probes/r002-tierb/`, BD-008 / G-WK-00)

The standalone off-graph probe workspace `probes/r002-tierb/` links pinned `.deps/frankensim` (`dca8bbb841e4`,
`fs-material`, `fs-thermal`, `fs-bo` plus Tier-A patches) and `.deps/asupersync` (`9c64d5d890`, `v0.7.0`) with
`FRANKENSIM_DEPGRAPH_SALT = "franken-chemistry-r002-probe-v1"` and an empty `src/lib.rs` (zero production logic).
Both `BD-008.03` target checks (`cargo check --locked -p fs-material` on `vmi1167313` and `-p fs-bo` on `vmi1293453`)
exited `0` on `nightly-2026-08-31` (answering `OPEN-SUB-02` without dual-toolchain fallback), leaving `Cargo.lock`
unchanged (`b3:14d0ea63...`), with `G-SUB-02` honest (`1` `asupersync`, `47` unique `fs-*`) and planted `^0.6` (`2`
`asupersync`) arms plus the `fs-la` no-salt panic control verified. An off-graph virtual chemistry example
(`examples/pcm_touch_experiment.rs`), `examples/ja_cyclic_hysteresis_experiment.rs`, `examples/jb_coating_dma_experiment.rs`,
and `tests/tierb_smoke.rs` (`4/4` in `0.05 s`, `j-30141097439133808`; post-Stage-0b `clippy --no-deps --all-targets -- -D warnings`
exit `0` on `vmi1167313`, `j-30145091876159688`, 192 crates) ran live on `vmi1293453`/`vmi1167313`, plus all **7/7**
`BD-008.02` §41.7/§46.1 probe source- and build-admission arms (`planning/tools/verify_bd_008_02_source_admission.py`,
`docs/delivery/BD-008/bd_008_02_log.jsonl` `b3:89afa2f1…` stamped at committed `ac461218` via `j-30145091876159778`,
`live_probe_closure = b3:a4b8ece9…`, `check-log` `7/7` PASS; `log.jsonl` `16/16` PASS). The three live experiments cover:
(1) `pcm_touch_experiment`: `fchem-elements::Rational`, `PcmComposite` (`dT/dH = 0`), `ImplicitConductionChain`
(`|res| ≤ 4.55e-13 J`, Carslaw–Jaeger `-0.26%` at `30 s`), and `fs-bo::minimize` (24 PDE solves, EI `#19` lifting `Q120s`
`16.20 → 28.69 kJ/m²`) over CC-BY-4.0 `10.3390/ma11101896` & `10.3390/polym13121987`;
(2) `ja_cyclic_hysteresis_experiment` (`j-30141097439133847`, `|res| ≤ 2.02e-13 J`, Stage-0b `|T_cell - T_base| ≤ 0.01 K`):
`CrystallizationCaloricPair` + Nakamura `K(T) == 0` dead-band on `[Tc, Tm]` + `.with_equilibrium_remelting(...)` (irreversible
remelting refused), matching `ImplicitConductionChain` `Q1` to `≤ 0.8%` (`PW1` `67.43` vs `67.95`, `PUF-PCM10.0` `19.8886`
identically across all 8 sweep rows), dead-band retention `74.5%` (`PW1`) / `66.3%` (`PW05`), and cyclic BO EI `#15` shifting
`Tm` upward `25.57 → 28.14 °C` (`Q2` `16.62 → 38.24 kJ/m²`, `Xrec = 95.4%`);
(3) `jb_coating_dma_experiment` (`j-30141097439133819`): verbatim CC-BY-4.0 `10.3390/polym13081255` (`PMC8069015`) Tables 2–4
(5 affine rows within `-0.28%..+0.18%`, `D1` flagged `ANOMALY`), `FractionalZener` AD + `lower_to_prony` NNLS (`supErr ≤ 0.00035`,
`15–16` terms) + WLF + `ThermoMaxwell` `ExactStrainRamp` (`NumDiss = 0.0`, `|res| ≤ 4.55e-13 J/m³`, `D2` `71.2%` relaxation),
all 3 negative controls refused, hypothetical scission Dahlquist screen, `fs-bo` (`#3`, `loss 6.776 → 0.876`, aged-50% `2.52×`),
and explicit `FCHEM-DUR-SERVICE-LIFE` refusal (`J-B-02`). All outputs are strictly `Estimated` (`admitted: false`, zero
writes to `data/chemdb/`). See `docs/delivery/BD-008/G-WK-00_PROBE_RECEIPT.md` (including the 3 virtual-workspace root
files omitted by `rch` sync and the `comminution/kinetics/target/tests.rs` exclude note); `BD-008` (`BD-008.01`–`.05`,
`G-WK-00`) is **CLOSED PASS** over closed `BD-004` on committed `ac461218`.

## Off-graph Barbell probes (`probes/r003-thermochem/`, `fchem-oed-probe`, `probes/r004-abinitio/`, `probes/r005-mlip-scout/`, ADR-125)

Under `docs/adr/ADR-125-rule0-offgraph-abinitio-probes.md` (`registries/schedule.toml` `max_live = 5`, live `5/5`), standalone
off-graph probe workspaces remain excluded from root `Cargo.toml` (all computed outputs are strictly `Estimated`,
`admitted: false`, `grants: []`, zero writes to `data/chemdb/`):

- **`probes/r003-thermochem/` (`FW-52.01`–`.07`, `.10`; `FW-52.08`/`.09` remaining):** Single `asupersync` `0.7.0`, CWD
  salt `franken-chemistry-r003-thermochem-v1`. Runnable lab examples plus the [R003 workbench](R003_LAB.md) (`r003-lab`,
  covering caller-authored equilibrium, Peng–Robinson flash & retrograde pressure paths, NRTL/UNIQUAC liquid
  coexistence/azeotropes, dilute aqueous titration, BZ/cure condensed trajectories, conservative reaction/element-flow
  analysis, and local prefactor sensitivities) and companion `fchem.cli-envelope.v1` CLI (`r003-lab-fw52`) cover Gibbs
  equilibration, 120-point `H2/O2` explosion peninsula Z-curve (`BE` vs `Sdirk2` parity `0.147%`), 53-species GRI-Mech 3.0
  kinetics (`309` channels, `|ΔT| = 2.40 K` vs Gibbs), ROP/sensitivity & SVG flux diagrams, multiphase equilibria, and
  condensed-phase ODE curing/oxidation (`docs/delivery/FW-52/log.jsonl`).
- **OED & mechanism discrimination (`FW-53.01`–`.05`, `FW-53.06`/`.07` remaining):** `docs/delivery/FW-53/log.jsonl`
  (`6/6` PASS), `validate_oed_schemas.py` PASS, exact `d = 3` Gauss–Legendre Bayesian evidence (`err = 2.842e-14`), EIG
  selector, and J-B coating / `H2/O2` mechanism discrimination audits.
- **`probes/r004-abinitio/` (`FW-54` COMPLETE — `FW-54.01`–`.12`, `docs/delivery/FW-54/CLOSEOUT_RECEIPT.md`, `log.jsonl` 12/12 PASS):**
  `#![forbid(unsafe_code)]`, zero chemistry C/Fortran/Python FFI (`Cargo.lock`, `263` packages, single `asupersync 0.7.0`),
  CWD salt `franken-chemistry-r004-abinitio-v1`. Pure-Rust Boys `F_m(T)` (`max_rel_err = 3.153e-15`), 5 embedded `BSD-3-Clause`
  MolSSI BSE v1 basis sets (`H..Ar`, `545` shells), 3-D distance-geometry embedding (`20/20`), Obara–Saika 1e/2e integrals
  (`max_err_eri <= 3.62e-14 Ha`), RHF/UHF SCF (`9.09e-13 Ha` over 23 PySCF fixtures), RKS/UKS KS-DFT (`SVWN5`, `PBE`, `PBE0`
  + `D3(BJ)`, `4.78e-8 Ha` Fine / `1.23e-6 Ha` Medium over 63 PySCF fixtures, `<S²> <= 1.73e-7`), analytic nuclear gradients
  with Becke weight derivatives (`ablation 0.7662 → 1.24e-9 Ha/Bohr`, PySCF `<= 2.85e-6`), BFGS/Hessian/NVE AIMD, CI-NEB +
  P-RFO + `±IRC` transition states (`ΔE <= 2.2e-7 Ha` vs PySCF on `HCN`, `H2+F`, `F-+CH3Cl`), RRHO/Grimme-2012 → 2-region
  `C¹` `NASA-9` (`seam <= 1.42e-14`) + Eyring TST compiler executing 5 live reactions in `fs-gas` (honest `GRI-3.0` MAE
  `S° = 0.22 J/(mol·K)`, `ΔH_f° = 63.06 kJ/mol`), and standalone `r004-abinitio` JSON-lines CLI (`21/21` `fchem.cli-envelope.v1`
  envelopes, `0` schema errors, `2 ms` `C40` `FCHEM-RUNG-BUDGET` preflight). Offline dev-only PySCF/mpmath oracle packs total
  `1,007,644 B` (`0.961 MiB <= 5 MiB`, zero ORCA fixtures, zero runtime `src/` imports).
- **`probes/r005-mlip-scout/` (`FW-55` COMPLETE — `FW-55.01`–`.06`, `docs/delivery/FW-55/CLOSEOUT_RECEIPT.md`, `log.jsonl` 8/8 PASS):**
  `#![forbid(unsafe_code)]`, zero FFI, zero Python pickle (`258` packages, single `asupersync 0.7.0`), native `.safetensors`
  MIT `isayevlab/aimnet2-rxn` (`ensemble_0.safetensors`, `b3:a3d4db4e…`, strictly out of git under `cache/upstream/mlip/`,
  single-curator draft `RightsRecord` in `T-QUARANTINE` pending second curator). Delivers conservative `F = -∇E` forward+force
  inference (`max|ΔE/atom| = 4.44e-15 eV`, `max|ΔF| = 3.34e-13 eV/Å`, `18.4–289.4 ms/step` 1t for `10–150` atoms, peak RSS
  `80.6 MiB`), high-T spherical-piston nanoreactor + generic CN metadynamics, MLIP-to-DFT epistemic sandwich (`12.41×` DFT
  search speedup on `HCN`, `|ΔE_ts| = 3.18e-8 Ha`, `NL-07` `FCHEM-RUNG-MLIP-OOD` gate), and 3-soup unscripted *de novo*
  discovery benchmark with 80-step endpoint relaxation (`14` raw events, `9` emergent species incl. `CH3NO`, 2× `CH4O2` isomers,
  and J-B urethane cleavage fragments; `7/7` even-electron reactions pass `|ΔΔE| <= 25 kJ/mol`, while all `9/9` remain
  honestly refused `FCHEM-RUNG-MLIP-OOD` on midpoint force RMSE `0.816–4.001 eV/Å > 0.50 eV/Å`, `0` OOD leaks,
  `status = CAMPAIGN_REQUIRED` under `OPEN-OWN-02`).

Under cooperative Rule-0 owner delegation (`ADR-124`, `ADR-125`, `ADR-126`; `custody: cooperative`, revocable), **Epic `FW-50`** (`7/7` children, `docs/delivery/FW-50/CLOSEOUT_RECEIPT.md`), `BD-003`–`BD-010` (including **`BD-008` / `G-WK-00`** on committed `ac461218`), `BD-070`, `BD-139`, `BD-071.01`–`.06`, and `BD-550.11` are closed — including the first **4** real two-curator `CC-BY-4.0` literature packs sealed in `data/chemdb/` (`344` verified claims, `121` observations, `0` quarantined bytes) — advancing the tracker to **170** closed beads of 3,107 (`BD-181` is the sole remaining Week-1 bead ahead of `BD-016`).

## Boundaries

Exact arithmetic describes the encoded inputs. It cannot make an uncertain measurement exact, establish a material identity, or grant `Verified` / `Validated` authority. `fchem-admit` is the only admission path; it mints `Verified` only for model-free definitional enclosures, and K-OBS and K-PROMO deny everything at M0, so no measured or validated value can be admitted.

All arithmetic is checked. A computation may conservatively refuse if a bounded intermediate exceeds its representation even where a more elaborate symbolic reduction could fit; it never substitutes a tolerance or rounded result. Rational intervals enclose their input box without manufacturing a dependence model.

Historical implementation inventory at the earlier refusal-only milestone follows. week-1 foundation beads `BD-003`–`BD-010`, `BD-070`, `BD-139`, `BD-071.01`–`.06`, and `BD-550.11` (plus Barbell epics `FW-50`, `FW-54`, `FW-55`) are closed; all twelve M0 crates' functional items are implemented (BD-028 to BD-038, BD-040 to BD-047, BD-049 to BD-052, BD-057 and BD-058), including harmonized M0 additions (`fchem_formula::stoichiometry::balance_reaction`, `Molecule::formula`, and `fchem-formulation` `pu::bound`/`basis::foam`/`basis::pcm_budget`/`basis::realized` modules plus the separately runnable staged `annex/` workspace), while their close-out items (gate evidence, ledger, DSR, full rustdoc `check-substrate`) remain open. BD-019, BD-020, BD-023 to BD-026, BD-027 (.01 to .03, .05, .06 and .04's `CI.md`), BD-030, BD-039, BD-048, BD-053 to BD-056, BD-059 to BD-062, BD-064 to BD-067, BD-602 and BD-604 have landed their functional items too, and BD-068 part of its own (.01, .02 and .06 to .09), with the same close-out items open. BD-063's gate activation and the journeys' later stages are still open. Jointly realized post-reaction composition and runner qualification remain open. The journey runner and `check-chem-claims` exist; J-B-02's refusal receipt was then the only green journey receipt. New feature code is intended to plug into those owners, rather than create a parallel evidence system.
