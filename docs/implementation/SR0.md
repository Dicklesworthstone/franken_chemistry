# SR0 implementation status

This is a partial implementation of the M0 identity and formulation foundations, not a completed M0 gate or an admitted chemistry model. The comprehensive plan remains the specification. Full beads stay open until their complete acceptance evidence exists.

## Available foundation

- `fchem-elements`: 118 element-symbol identities, checked exact `Rational` and `RationalInterval` arithmetic, bounded canonical encoding/decoding, full-width typed BLAKE3 identities, and typed refusals with repair actions. No sourced atomic-weight or nuclide-mass table is supplied.
- `fchem-formula`: the §13.2 formula grammar, nested groups, explicit isotope labels, hydrates, charge and deterministic canonical composition. Parsing is bounded to 16 KiB and 64 group levels.
- `fchem-formulation`: versioned ingredient references and exact commanded recipes with independent route/candidate identities, explicit mass/fraction/pphp basis derivations, and water-aware OH/NH/acid equivalent and NCO-dose arithmetic with exact interval endpoints and source-preserving conversion receipts.
- `fchem_formula::conservation::verify_reaction`: accepts signed rational coefficients, constructs the exact matrices and calls FrankenSim's conservation verifier unchanged. It checks element and charge bookkeeping; it does not solve reaction coefficients or establish chemical feasibility.

Charges use the normative sign-first grammar: `SO4-2` and `[Cu(NH3)4]+2`. A spelling such as `SO42-` is read literally as 42 oxygen atoms and charge −1, without guessing the author's intent. Isotope labels survive parsing, but isotope-bearing reactions refuse until there is a nuclide-conservation adapter.

## Build and source identity

Use the pinned `nightly-2026-08-31` toolchain:

```bash
cargo test --locked --workspace --all-targets
cargo fmt --all -- --check
```

The production manifests pin FrankenSim to `dca8bbb841e4f1303660983800cd6b8f6343fa16`. Only `fs-qty` and its `fs-blake3` dependency are in the current normal dependency closure. There is no async runtime or crates.io dependency in this slice. The upstream checkout is read-only; no conservation or hashing implementation is copied into this repository.

Verification ran 66 passing Rust tests on the pinned nightly with an unchanged checkout of that upstream revision, using the owned-clone path fallback in an isolated validation manifest. The submitted first-party Rust source was identical. The cloud environment repeatedly disconnected and its normal Git dependency fetch did not complete; the Git source transport and the full substrate/DSR/rch admission gates are therefore not certified by that run. The lock records the same two upstream packages and the exact Git source identity. Formatting passed and first-party Clippy passed with warnings denied. Six real CLI processes also passed independent Python JSON parsing: nominal coating, nominal foam, missing-water refusal, hydrate parsing, balanced reaction and unbalanced-reaction refusal. Both refusal processes exited 2. The nominal doses matched independent `fractions.Fraction` calculations exactly; the formula checks independently asserted atom counts, charge and full certificate encoding. This is kernel test evidence, not a full G-SUB or §0.2 completion claim.

The 2026-11-30 identity/recipe extension fetched the pinned Git dependency normally and tested against the production
lock without a path replacement. Validation uses the exact pinned nightly through the real rch shim's documented local
fallback, with eight-CPU affinity, a 16 GiB address-space ceiling and cumulative time tracking. Canonical identity passed
19 tests (including two compile-fail doctests); recipes/routes passed 24 tests, including 1,000 generated recipe
scale/permutation cases. These are local kernel checks; the qualified-host, DSR, scientific-admission and full journey
gates remain open.

## Reusable recipes, process routes and candidates

`recipe::FormulationSpec` binds named slots to versioned opaque grades or PCM core/shell references, roles, packages
and stages. Its constructor accepts commanded masses, already-closed mass fractions or pphp with an explicit polyol
reference. It derives exact feed, package and stage simplexes and preserves every entered amount and normalization
denominator. A new lot is a separate `LotReceipt`; it does not silently change the recipe.

`FormulationId` identifies normalized commanded composition and metadata, so uniform batch scaling and reordered
inputs retain the ID. Changing a specification revision, role, package, stage or fraction changes it. Source hashes
and declared tiers retain provenance assertions without authenticating documents or granting rights. Unknown
composition remains explicit and refuses composition-dependent use with `FCHEM-ID-UNKNOWN-COMPOSITION`.

`route::ProcessRoute` describes ordered mix, apply, cure, foam, post-cure and cut commands, plus exact split/merge
stream topology. Cure profiles retain all knots and their explicit interpolation. `on_feed` means the complete
combined feed; `new` declares package inputs. `CandidateDesign::new` checks those inputs against the recipe, keeping
a package literally called `feed` distinct from the whole-feed binding. Route order and settings enter
`ProcessRouteId` independently of `FormulationId`.

The candidate combines these two IDs with the M0 uniform-layer interpretation (`architecture: None`). Changing
cure temperature therefore changes the route and candidate while preserving the recipe ID. These records are
commands; they do not predict achieved conversion, crosslink density, cell geometry, loss streams or performance.
Stream validation checks the declared graph, not a chemistry solver or a proof that a manufacturing route succeeds.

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

## Boundaries

Exact arithmetic describes the encoded inputs. It cannot make an uncertain measurement exact, establish a material identity, or grant `Verified` / `Validated` authority. No admission types or measured-data emitters exist in this slice.

All arithmetic is checked. A computation may conservatively refuse if a bounded intermediate exceeds its representation even where a more elaborate symbolic reduction could fit; it never substitutes a tolerance or rounded result. Rational intervals enclose their input box without manufacturing a dependence model.

Bead coverage is partial: BD-032's element/numeric/canonical identity foundation, BD-034's parser and conservation adapter, and BD-041's ingredient references, recipe/route/candidate identities and equivalent-conversion kernel. Resolved molecular/polymer ingredients and jointly realized post-reaction composition remain unimplemented. Atomic-weight source admission, molecular graphs, the full claim and admission stack, runtime/runner qualification and journey receipts remain open. New feature code is intended to plug into those owners, rather than create a parallel evidence system.
