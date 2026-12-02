# SR0 implementation status

This is a partial implementation of the M0 identity and formulation foundations, not a completed M0 gate or an admitted chemistry model. The comprehensive plan remains the specification. Full beads stay open until their complete acceptance evidence exists.

## Available foundation

- `fchem-elements`: 118 element-symbol identities, the pinned and sourced CIAAW standard-atomic-weight pack, interval molar mass, checked exact `Rational` and `RationalInterval` arithmetic, the §30.1 canonical codec and the content identity `Id<K>`, and typed refusals with repair actions. No nuclide-mass table is supplied.
- `fchem-formula`: the §13.2 formula grammar, nested groups, explicit isotope labels, hydrates, charge and deterministic canonical composition. Parsing is bounded to 16 KiB and 64 group levels.
- `fchem-formulation`: exact commanded simplexes with derived feed, package-A and solids bases, explicit mass/pphp basis derivation, and water-aware OH/NH/acid equivalent and NCO-dose arithmetic with exact interval endpoints and source-preserving conversion receipts; plus the BD-041 identities: `IngredientRef` (molecule, polymer spec, PCM subassembly or opaque supplier grade), `LotReceipt`, `FormulationId`, `ProcessRoute`, `ProcessRouteId` and `CandidateDesign`. Simplex closure over 32 slots measured p50 39.3 µs and the index ratio p50 354.5 µs, both over the ≤ 20 µs TARGET (calibrated at M1; `docs/delivery/bench/BD-041_closure.json`).
- `fchem-molgraph`: molecular graphs built through a builder or read from OpenSMILES, a sourced valence table that refuses and never repairs, minimum cycle basis rings, a declared aromaticity model, tri-state stereo and tautomer flags, and the canonical `MoleculeId` (32-byte BLAKE3 over the canonical certificate). Canonical identity at 200 heavy atoms measured p50 9.09 ms, about 9× over the ≤ 1 ms TARGET (calibrated at M1).
- `fchem-polymer`: `PolymerSpec` (repeat units with typed attachment sites, architecture, end groups, a measurement- or supplier-backed MWD that never infers a distribution from moments), `PolymerSpecId`, network-model output records and a BigSMILES subset checked against a 45-string suite.
- `fchem-registry`: the content-addressed record store keyed by full 32-byte ids, `StructureRef` over the §30.2 structure kinds, the closed `chemreg` phase vocabulary and the `MaterialStateId` mapping. Ingredient, formulation and route identities come from `fchem-formulation`, and polymer and network identities from `fchem-polymer`. Resolving a polymer spec or a PCM subassembly to a structure refuses `FCHEM-ID-MISSING-AXIS`, because the plan's five structure kinds name no mapping for either (open for a plan ruling).
- `fchem-specimen`: `SpecimenRef` (lot-bound or virtual and marked synthetic), ordered `ExposureHistory` hashed in order and never as a dose, parent-bound state checkpoints and `ObservationRef` over FrankenSim's `fs-matdb`.
- `fchem-claim`: the claim and colour core: FrankenSim's evidence envelope plus origin and form axes, sealed `EstimatedDeclaration`s and weakest-input composition, plus BD-048's slot types and slot registry (checked by `check-slots`). It mints neither `Verified` nor `Validated`.
- `fchem-admit`: the only admission verifier. K-VER mints `Verified{lo,hi}` only for model-free definitional claims from an enclosure it recomputes; K-OBS and K-PROMO deny every request at M0.
- `fchem-packs`: licence tiers read from `data/chemreg/licence-map.toml` (a row with a single curator stays T-QUARANTINE), quarantine that keeps restricted bytes out of git, the corpus seal over `pack.bin` with a recomputed composite digest, MVC manifests, the NL-01 and NL-03 pack lints, `fs-matdb` pack import (FrankenSim's `seed-v1` packs read as `parity-unverified`), the `material-tsv-v1` emitter and the `fchem-pack` binary, plus BD-053's no-laundering lints and chemdb purity checks. BD-056 sealed the stores: `data/chemdb/SEAL` covers an empty corpus (no pack is curated and licence-cleared yet), `data/chemreg/SEAL` covers the five registry records, and `upstream.lock` pins the four FrankenSim `seed-v1` Tg packs as `parity-unverified` (no pinned xtask binary exists yet; BD-181). `fchem-pack seal --write --receipt` writes a seal only after re-verifying a passing `check-corpus-licenses` receipt.
- `fchem-vv`, behind the non-release `gauntlet` feature: the gate and planted-defect registers, the tolerance reader, the asymptotic-range fitter (G-VV-CG1-02) and the liveness harness (G-VV-CGR-06) with its `fchem-liveness` binary. Its first run over a full workspace test run found all 16 registered gates live (24 honest/planted pairs from nine crates); flipping one planted test to `FAILED` in that capture turns its gate red. It also holds the journey target that `cargo xtask journey run` drives, and the CG5 determinism gates and CGO oracle gates (`gauntlet::det`, `gauntlet::oracle`).
- `fchem-runtime`: the sole asupersync `Cx` constructor, the region tree, budgets mapped to RULE 1.1 envelopes and the versioned `RuntimeProfile`. Its limits are cooperative.
- `fchem_formula::conservation::verify_reaction`: accepts signed rational coefficients, constructs the exact matrices and calls FrankenSim's conservation verifier unchanged. It checks element and charge bookkeeping; it does not solve reaction coefficients or establish chemical feasibility.

Charges use the normative sign-first grammar: `SO4-2` and `[Cu(NH3)4]+2`. A spelling such as `SO42-` is read literally as 42 oxygen atoms and charge −1, without guessing the author's intent. Isotope labels survive parsing, but isotope-bearing reactions refuse until there is a nuclide-conservation adapter.

## Build and source identity

Use the pinned `nightly-2026-08-31` toolchain:

```bash
cargo test --locked --workspace --all-targets
cargo fmt --all -- --check
```

The production manifests pin FrankenSim to `dca8bbb841e4f1303660983800cd6b8f6343fa16` (`fs-qty`, `fs-blake3`, `fs-matdb`, `fs-evidence` and their closure; `fchem-vv` adds `fs-vvreg`, uses `fs-mms`, `fs-casebook` and `fs-detaudit` as dev-only oracles, and keeps `fs-eproc`, `fs-package`, `fs-checker` and `fs-crosswalk` behind an off feature). `fchem-runtime` depends on asupersync (FD-16), named as 0.7.0 and resolved by the root `[patch.crates-io]` to git revision `9c64d5d890577de8d5ae414adf8250c14bc196bd`; it brings crates.io dependencies, all recorded in `Cargo.lock`. The upstream checkouts are read-only; no conservation or hashing implementation is copied into this repository.

Verification ran 66 passing Rust tests on the pinned nightly with an unchanged checkout of that upstream revision, using the owned-clone path fallback in an isolated validation manifest. The submitted first-party Rust source was identical. The cloud environment repeatedly disconnected and its normal Git dependency fetch did not complete; the Git source transport and the full substrate/DSR/rch admission gates are therefore not certified by that run. The lock records the same two upstream packages and the exact Git source identity. Formatting passed and first-party Clippy passed with warnings denied. Six real CLI processes also passed independent Python JSON parsing: nominal coating, nominal foam, missing-water refusal, hydrate parsing, balanced reaction and unbalanced-reaction refusal. Both refusal processes exited 2. The nominal doses matched independent `fractions.Fraction` calculations exactly; the formula checks independently asserted atom counts, charge and full certificate encoding. This is kernel test evidence, not a full G-SUB or §0.2 completion claim.

At 8a6921b (nine M0 crates: elements, formula, molgraph, polymer, registry, specimen, claim, admit and runtime), the exact committed tree was exported and tested through rch: `cargo test --workspace --locked -j 1` ran 115 test binaries, 499 tests passed and 0 failed. Later commits were verified the same way, each on its exact committed tree: `fchem-packs` at 8e44593 (131 binaries, 544 tests), the formulation identities with the registry adopting them at 7bf7902 (140 binaries, 597 tests) and `fchem-vv` at 2615b8d (with `--features fchem-vv/gauntlet`: 151 binaries, 644 tests), the journeys at 2446116 (194 binaries, 987 tests), the second review pass at b8eb84a (194 binaries, 997 tests), the seals at 67c1433 (198 binaries, 1009 tests) and the determinism and oracle gates at 38f178d (209 binaries, 1072 tests), with 0 failed in each. Each crate carries a `CONTRACT.md` and honest and planted arms for its gates; gate evidence records, the ledger and DSR do not exist yet, so no crate bead is closed.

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

At 2ba65f1 all of them passed on the working tree's crates, and `cargo test -p xtask` passed 87 tests through rch.
`xtask` is 10764 non-test LOC against its 6900 ceiling. The owner ruled on 2026-11-30 that LOC budgets never block
work: `loc` is a diagnostic, its bands and ceilings gate nothing, and no `BUDGET-AMEND` is needed.

At 38f178d `check-schedule`, `check-scope`, `check-layers`, `check-contracts`, `check-chem-claims`, `check-slots`,
`check-corpus-licenses`, `check-non-deletion`, `check-oracles`, `check-det-lints`, `check-tolerances` and the journey
lint passed on the exported committed tree. `check-closures` passes against the live tracker; the committed
`.beads/issues.jsonl` is stale.

Builds and tests run under ADR-120's cooperative exception, not a qualified boundary
(`docs/delivery/BUILD_PATH.md`). Its limits are cooperative: 8 jobs, 8 Rayon threads, 8 test threads and a
3600 s wall limit.

## Parse formulas and check reactions

The formula example exposes the parser and the upstream conservation adapter directly:

```bash
cargo run --locked -p fchem-formula --example formula -- 'CuSO4·5H2O'
cargo run --locked -p fchem-formula --example formula -- 'SO4-2'
cargo run --locked -p fchem-formula --example formula -- --reaction -2 H2 -1 O2 2 H2O
```

Formula mode emits `fchem.formula.v1` with canonical composition, exact integer count strings, retained isotope
labels and charge. The hydrate above becomes `H10O9SCu`: 10 H, 9 O, 1 S and 1 Cu. Canonical order is atomic number,
with isotope identity preserved; it is a composition identity, not a molecular-structure identity.

Reaction mode takes signed exact `COEFFICIENT FORMULA` pairs: negative reactants, positive products. It returns
`fchem.conservation.v1` with the full BLAKE3 certificate for element and charge conservation. Reordering terms,
rescaling rational coefficients and adding cancelling spectators preserve that certificate. Coefficients are
supplied by the caller; the command does not balance an equation automatically.

An unbalanced input such as `--reaction -1 H2 -1 O2 1 H2O` emits `fchem.refusal.v1` with
`FCHEM-ID-COMPOSITION-UNCLOSED`, repair actions and exit 2. Isotope-bearing reactions also refuse, because the
current upstream proof is not a nuclide-conservation proof. Success and `--help` exit 0. All paths produce one JSON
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

## Journeys

`cargo xtask journey run <ID> --profile <p>` runs a spec from `data/journeys/` and records each stage's outcome,
colour and verdict. J-A-01 (J0-touch) and J-B-01 (J0-network) are wired; J-B-02 (the coating refusal) has a spec
and no transcript yet. At 2446116 both wired journeys recorded red receipts, as their `expected/` tables predict:

- J-A-01 known-answer: identity and recipe green. The latent-heat budget is evaluated (60 kJ/kg, `Estimated`) but
  withheld, because `fchem-claims.json` has no row for it. Every later stage is `Absent` (not built).
- J-A-01 real-anchor: identity `Failed`, because the FSRI memory-foam pack it names is not in the sealed corpus;
  the stages after it fail with it.
- J-B-01: identity green; stoichiometry is `Verified` through K-VER but withheld for the same missing claims rows;
  later stages `Absent`.

Adding those claims rows (an owner decision) and curating the FSRI pack are open items, recorded on the tracker.

## Boundaries

Exact arithmetic describes the encoded inputs. It cannot make an uncertain measurement exact, establish a material identity, or grant `Verified` / `Validated` authority. `fchem-admit` is the only admission path; it mints `Verified` only for model-free definitional enclosures, and K-OBS and K-PROMO deny everything at M0, so no measured or validated value can be admitted.

All arithmetic is checked. A computation may conservatively refuse if a bounded intermediate exceeds its representation even where a more elaborate symbolic reduction could fit; it never substitutes a tolerance or rounded result. Rational intervals enclose their input box without manufacturing a dependence model.

Bead coverage is partial: all twelve M0 crates' functional items are implemented (BD-028 to BD-038, BD-040 to BD-047, BD-049 to BD-052, BD-057 and BD-058), but their close-out items (gate evidence, ledger, DSR, check-substrate) are not. BD-039, BD-048, BD-053 to BD-056, BD-060 to BD-062, BD-064, BD-065 and BD-067 have landed their functional items too, and BD-059 part of its own, with the same close-out items open. BD-063's gate activation and the journeys' later stages are still open. Jointly realized post-reaction composition and runner qualification remain open. The journey runner and `check-chem-claims` exist; no journey receipt is green yet. New feature code is intended to plug into those owners, rather than create a parallel evidence system.
