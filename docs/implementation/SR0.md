# SR0 implementation status

This is a partial implementation of the M0 identity and formulation foundations, not a completed M0 gate or an admitted chemistry model. The comprehensive plan remains the specification. Full beads stay open until their complete acceptance evidence exists.

## Available foundation

- `fchem-elements`: 118 element-symbol identities, the pinned and sourced CIAAW standard-atomic-weight pack, interval molar mass, checked exact `Rational` and `RationalInterval` arithmetic, the §30.1 canonical codec and the content identity `Id<K>`, and typed refusals with repair actions. BD-551 adds the pack's version, content hash and applicability predicate on every molar-mass claim, a pinned AME2020 nuclide-mass table for the stable nuclides of H, C, N and O (values cross-checked row by row against CIAAW's republication, uncertainties widened by k = 6), isotope-specific molar mass for labelled formulas as a separate claim, and the predicate check (`FCHEM-ID-ISOTOPE-CONVENTION`). BD-604 adds the five §45.5 numerical property types (numerical semantics, bound provenance, replay scope, stochastic estimand, portability) and their composition rules: a `Verified` claim needs `Proof`, `ExhaustiveDomain` or `VerifiedInterval` bound provenance, else `FCHEM-CLM-BOUND-UNPROVEN` (`require_sound_bound`).
- `fchem-formula`: the §13.2 formula grammar, nested groups, explicit isotope labels, hydrates, charge and deterministic canonical composition. Parsing is bounded to 16 KiB and 64 group levels.
- `fchem-formulation`: exact commanded simplexes with derived feed, package-A and solids bases, explicit mass/pphp basis derivation, and water-aware OH/NH/acid equivalent and NCO-dose arithmetic with exact interval endpoints and source-preserving conversion receipts; plus the BD-041 identities: `IngredientRef` (molecule, polymer spec, PCM subassembly or opaque supplier grade), `LotReceipt`, `FormulationId`, `ProcessRoute`, `ProcessRouteId` and `CandidateDesign`. Simplex closure over 32 slots measured p50 10.71 µs and the index ratio p50 5.95 µs at `80bb9a1` (`ovh-a`, `x86_64-linux-16cpu`), both meeting the ≤ 20 µs TARGET (improved from 39.3 µs / 354.5 µs; calibrated at M1; `docs/delivery/bench/BD-041_closure.json`).
- `fchem-molgraph`: molecular graphs built through a builder or read from OpenSMILES, a sourced valence table that refuses and never repairs, minimum cycle basis rings, a declared aromaticity model, tri-state stereo and tautomer flags, and the canonical `MoleculeId` (32-byte BLAKE3 over the canonical certificate). Canonical identity at 200 heavy atoms measured p50 0.839 ms at `2a00ed2` (`hz2`, `x86_64-linux-16cpu`, `reps=1000`), meeting the ≤ 1 ms TARGET (improved from 9.09 ms baseline at `299281e` and 6.17 ms pre-optimization on `hz2`; calibrated at M1; `docs/delivery/bench/BD-036_15_canonical_identity.json`).
- `fchem-polymer`: `PolymerSpec` (repeat units with typed attachment sites, architecture, end groups, a measurement- or supplier-backed MWD that never infers a distribution from moments), `PolymerSpecId`, network-model output records and a BigSMILES subset checked against a 45-string suite.
- `fchem-registry`: the content-addressed record store keyed by full 32-byte ids, `StructureRef` over the §30.2 structure kinds, the closed `chemreg` phase vocabulary and the `MaterialStateId` mapping. Ingredient, formulation and route identities come from `fchem-formulation`, and polymer and network identities from `fchem-polymer`. Resolving a polymer spec or a PCM subassembly to a structure refuses `FCHEM-ID-MISSING-AXIS`, because the plan's five structure kinds name no mapping for either (open for a plan ruling).
- `fchem-specimen`: `SpecimenRef` (lot-bound or virtual and marked synthetic), ordered `ExposureHistory` hashed in order and never as a dose, parent-bound state checkpoints and `ObservationRef` over FrankenSim's `fs-matdb`.
- `fchem-claim`: the claim and colour core: FrankenSim's evidence envelope plus origin and form axes, sealed `EstimatedDeclaration`s and weakest-input composition, plus BD-048's slot types and slot registry (checked by `check-slots`). It also holds the typed refusal value (`{code, what, fix}`, BD-066) that the J-B-02 journey returns, and the proxy-transfer refusal (BD-068.06): a formulation claim whose evidence chain cites only gate results, model outputs or proxies refuses `FCHEM-CLM-PROXY-TRANSFER`, firing KILL-WEDGE-14 on a flagship journey. BD-450 adds operation-scoped permissions: an unordered `UsePermission`, grants built only by `grant()` under GR-0 to GR-8 (GR-2 and GR-3 recompute their exact binomial tests from the record's raw pairs), the implication rules IR-1 to IR-4, NL-07 composition and permission policy v1 (`registries/permission_policy.toml`, 26 ceiling rows quoted from the plan, fingerprint pinned). At M0 the rank and contrast records, family contracts and provider scopes are taken on the caller's word (until BD-063 and BD-117), GR-4 and GR-8 grant nothing (their inputs are uninhabited), and GR-7's K-VER admission exists only as a test stand-in (BD-075, BD-136). It mints neither `Verified` nor `Validated`.
- `fchem-admit`: the only admission verifier (exactly one `AdmissionVerifier` impl, checked by `check-color`). K-VER mints `Verified{lo,hi}` only for model-free definitional claims from an enclosure it recomputes, and only when that enclosure's bound provenance is `Proof`, `ExhaustiveDomain` or `VerifiedInterval` (else `FCHEM-CLM-BOUND-UNPROVEN`); a requester's proposed colour is a private request field, never a public `Color`. K-OBS and K-PROMO deny every request at M0.
- `fchem-packs`: licence tiers read from `data/chemreg/licence-map.toml` (a row with a single curator stays T-QUARANTINE), quarantine that keeps restricted bytes out of git, the corpus seal over `pack.bin` with a recomputed composite digest, MVC manifests, the NL-01 and NL-03 pack lints, `fs-matdb` pack import (FrankenSim's `seed-v1` packs read as `parity-unverified`), the `material-tsv-v1` emitter and the `fchem-pack` binary, plus BD-053's no-laundering lints and chemdb purity checks. BD-056 sealed the stores: `data/chemdb/SEAL` covers an empty corpus (no pack is curated and licence-cleared yet), `data/chemreg/SEAL` covers the five registry records, and `upstream.lock` pins the four FrankenSim `seed-v1` Tg packs as `parity-unverified` (no pinned xtask binary exists yet; BD-181). `fchem-pack seal --write --receipt` writes a seal only after re-verifying a passing `check-corpus-licenses` receipt.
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
`xtask` is 10764 non-test LOC against its 6900 ceiling. The owner ruled on 2026-11-30 that LOC budgets never block
work: `loc` is a diagnostic, its bands and ceilings gate nothing, and no `BUDGET-AMEND` is needed.

On `main`, `franken-stack.lock` (BD-004) now exists covering all 20 §41.4 rows (`FD-01`..`FD-20`), `registries/licences.toml`
and `registries/trusted-boundary.toml` are populated and covered by `registries/non_deletion.toml`, all three
previously missing merge-lane checks are implemented and wired into `xtask` (`check-stack-lock` BD-020,
`check-licenses` BD-026, `check-journey-coverage` BD-068.02), both weekly-lane `BD-605` checks are now live in
`xtask` (`check-stack-lock --integrity` with §41.5 length-delimited BLAKE3 / canonical TOML and per-row
workspace-scoped shared-rev rules across main/worker/admission/active probes, plus read-only `upstream-audit` with
scratch-clone fetch, V0 rustdoc-JSON diff, fail-closed diff classifier, `br create`, and G-SUB-105 arms), and full
`check-substrate` (including `cargo tree` and rustdoc JSON across all 13 workspace crates and 203 packages) passes
with 0 findings. `check-durability-horizon` (BD-139.03) is also wired in `xtask` under `[U]` with no durability claim.
`cargo xtask ci --lane merge` still does not pass end-to-end because the red M0 journeys (`J-A-01`, `J-B-01`) fail
intentionally on withheld claims rows and missing sealed packs. `check-closures` passes against the live tracker.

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

`cargo xtask journey run <ID> --profile <p>` runs a spec from `data/journeys/` and records each stage's outcome,
colour and verdict. J-A-01 (J0-touch), J-B-01 (J0-network) and J-B-02 (the coating refusal) are wired. At 2446116
the first two recorded red receipts, as their `expected/` tables predict:

- J-A-01 known-answer: identity and recipe green. The latent-heat budget is evaluated (60 kJ/kg, `Estimated`) but
  withheld, because `fchem-claims.json` has no row for it. Every later stage is `Absent` (not built).
- J-A-01 real-anchor: identity `Failed`, because the FSRI memory-foam pack it names is not in the sealed corpus;
  the stages after it fail with it.
- J-B-01: identity green; stoichiometry is `Verified` through K-VER but withheld for the same missing claims rows;
  later stages `Absent`.

J-B-02's transcript, recorded at eb8c665, is the first green receipt. The owner's question "won't turn sticky over
time" is a structured requirement file, and its honest M0 answer is a typed refusal, `FCHEM-DUR-SERVICE-LIFE`, whose
fix is a measurement plan citing registered protocol ids; K-OBS and K-PROMO are asked and both deny. A green J-B-02
says nothing about service life: it shows only that the question is refused with a well-formed, resolvable plan.

J0-touch also has a revocation fixture (BD-068.09). A registered revocation of its `w_pcm` K-VER receipt makes the
recipe and latent-budget stages refuse `FCHEM-CLM-NO-ADMISSION` naming the event; integrity still passes and coverage
falls by exactly those two stages.

Adding the claims rows J-A-01 and J-B-01 lack (an owner decision) and curating the FSRI pack are open items, recorded
on the tracker.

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

## Boundaries

Exact arithmetic describes the encoded inputs. It cannot make an uncertain measurement exact, establish a material identity, or grant `Verified` / `Validated` authority. `fchem-admit` is the only admission path; it mints `Verified` only for model-free definitional enclosures, and K-OBS and K-PROMO deny everything at M0, so no measured or validated value can be admitted.

All arithmetic is checked. A computation may conservatively refuse if a bounded intermediate exceeds its representation even where a more elaborate symbolic reduction could fit; it never substitutes a tolerance or rounded result. Rational intervals enclose their input box without manufacturing a dependence model.

Bead coverage is partial: all twelve M0 crates' functional items are implemented (BD-028 to BD-038, BD-040 to BD-047, BD-049 to BD-052, BD-057 and BD-058), including harmonized M0 additions (`fchem_formula::stoichiometry::balance_reaction`, `Molecule::formula`, and `fchem-formulation` `pu::bound`/`basis::foam`/`basis::pcm_budget`/`basis::realized` modules plus the separately runnable staged `annex/` workspace), while their close-out items (gate evidence, ledger, DSR, full rustdoc `check-substrate`) remain open. BD-004, BD-006, BD-019, BD-020, BD-023 to BD-026, BD-027 (.01 to .03, .05, .06 and .04's `CI.md`), BD-030, BD-039, BD-048, BD-053 to BD-056, BD-059 to BD-062, BD-064 to BD-067, BD-602 and BD-604 have landed their functional items too, and BD-068 part of its own (.01, .02 and .06 to .09), with the same close-out items open. BD-063's gate activation and the journeys' later stages are still open. Jointly realized post-reaction composition and runner qualification remain open. The journey runner and `check-chem-claims` exist; J-B-02's refusal receipt is the only green journey receipt. New feature code is intended to plug into those owners, rather than create a parallel evidence system.
