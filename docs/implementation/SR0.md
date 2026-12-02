# SR0 implementation status

This is a partial implementation of the M0 identity and formulation foundations, not a completed M0 gate or an admitted chemistry model. The comprehensive plan remains the specification. Full beads stay open until their complete acceptance evidence exists.

## Available foundation

- `fchem-elements`: 118 element-symbol identities, checked exact `Rational` and `RationalInterval` arithmetic, bounded canonical encoding/decoding, full-width typed BLAKE3 identities, and typed refusals with repair actions. The formula mass command accepts versioned neutral-atom molar-mass tables supplied by the caller.
- `fchem-formula`: the §13.2 formula grammar, nested groups, explicit isotope labels, hydrates, charge and deterministic canonical composition. Parsing is bounded to 16 KiB and 64 group levels.
- `fchem-molgraph`: bounded fixed-bond molecular constitutions, including aliphatic rings, open repeat-unit graphs and plain SMILES/PSMILES round trips. Graph identity retains bond orders, isotopes, charges and attachment positions; existing acyclic IDs remain unchanged.
- `fchem-polymer`: linear homopolymer specifications with a two-port repeat, explicit end-group knowledge and source-labelled molar-mass moments or discrete number- and weight-fraction distributions.
- `fchem-formulation`: versioned ingredient references and exact commanded recipes with independent route/candidate identities, explicit mass/fraction/pphp basis derivations, and water-aware OH/NH/acid equivalent and NCO-dose arithmetic with exact interval endpoints and source-preserving conversion receipts.
- `fchem_formula::conservation::verify_reaction`: accepts signed rational coefficients, constructs the exact matrices and calls FrankenSim's conservation verifier unchanged. It checks element and charge bookkeeping; it does not solve reaction coefficients or establish chemical feasibility.
- `fchem_formula::balance::balance_reaction`: solves a unique positive stoichiometric balance over up to 64 declared species using checked exact rational elimination, then passes the primitive integer coefficients through the same upstream conservation verifier.

Charges use the normative sign-first grammar: `SO4-2` and `[Cu(NH3)4]+2`. A spelling such as `SO42-` is read literally as 42 oxygen atoms and charge −1, without guessing the author's intent. Reaction bookkeeping retains each explicit isotope label and checks its signed count across the net equation.

## Conditional formula molar mass (BD-551)

Run the formula example with a neutral formula, a declared isotope convention and the relevant table files.

```bash
cargo run --locked -p fchem-formula --example formula -- --mass '[2]H2O' normal-terrestrial --standard normal.tsv --nuclides isotopes.tsv
```

Each UTF-8 table starts with five tab-separated fields. These are `fchem.mass-table.v1`, kind (`normal-terrestrial`
or `nuclides`), `g/mol`, version, and source reference. Each following row contains the element symbol, `-` for
an ordinary element or a positive mass number for a nuclide, and exact lower and upper molar-mass endpoints,
separated by tabs. Each file is limited to 1 MiB. The caller supplies the tables in the stated units.

In this example oxygen uses the normal terrestrial table and deuterium uses its own nuclide row. Use
`explicit-only` for a fully labelled composition. An unlabelled site under that convention, a missing nuclide,
or an ionic formula produces a typed refusal. The JSON result records the canonical formula, convention, exact
enclosure in g/mol and the source, version and full content fingerprint of each table used. The result describes
the encoded formula under the supplied assumptions. Batch measurement and admission require separate evidence.

## Build and source identity

Use the pinned `nightly-2026-08-31` toolchain:

```bash
cargo test --locked --workspace --all-targets
cargo fmt --all -- --check
```

The production manifests pin FrankenSim to `dca8bbb841e4f1303660983800cd6b8f6343fa16`. Only `fs-qty` and its `fs-blake3` dependency are in the current normal dependency closure. There is no async runtime or crates.io dependency in this slice. The upstream checkout is read-only; no conservation or hashing implementation is copied into this repository.

Baseline validation before the molecular-identity extension (2026-11-30) ran 128 passing Rust unit/integration tests and two compile-fail doctests on the
pinned nightly. The production lock and normal pinned Git dependency source were used unchanged; no isolated
manifest or path replacement was needed. The tests include 1,000 generated canonical round trips, 1,000 recipe
scale/permutation cases, recipe/route independence, stale PU bindings, water accounting, supplied-index intervals
and bounded command/refusal paths. Workspace formatting and first-party Clippy with warnings denied passed.

Fourteen real design-command processes also passed independent Python standard-library JSON parsing and exact
`fractions.Fraction` checks: whole-feed and package routes, exact basis closure, mass/fraction/pphp equivalence,
uniform scaling, cure/specification identity changes, split/merge and profile commands, Unicode/control escaping,
help and four refusal paths. Success/help exited 0; refusals exited 2. These checks complement the earlier PU and
formula CLI evidence.

Validation ran through the real rch shim's documented local fallback with eight-CPU affinity, a 16 GiB address-space
ceiling and cumulative time tracking. These are local kernel checks, not qualified-host, DSR, scientific-admission
or full journey gate evidence. No full bead was closed.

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

## Compile a design from the command line

The `design` example exposes the complete commanded-recipe/route/candidate path. The following is a synthetic
reference fixture, not a production formulation; its document hash is a placeholder, not an authenticated source:

```bash
fixture_spec_blake3=abababababababababababababababababababababababababababababababab
cargo run --locked -p fchem-formulation --example design -- \
  --basis mass \
  --slot diol 70 polyol A feed fixture-supplier fixture-diol rev-1 "$fixture_spec_blake3" T-QUARANTINE \
  --slot triol 30 polyol A feed fixture-supplier fixture-triol rev-1 "$fixture_spec_blake3" T-QUARANTINE \
  --slot iso 50 isocyanate B feed fixture-supplier fixture-iso rev-1 "$fixture_spec_blake3" T-QUARANTINE \
  --whole-feed --mix feed 60 300 --cure feed 3600 298.15 1/2
```

Each slot takes `NAME AMOUNT ROLE PACKAGE STAGE SUPPLIER GRADE REVISION DOC_BLAKE3 TIER`. Use real specification
references and appropriate source declarations for your own records; a digest or declared tier does not verify
source content or grant rights. All numbers accept exact integer, decimal or rational strings.

`--basis fraction` requires exact closure to one. `--basis pphp` additionally requires repeated
`--reference POLYOL_SLOT` arguments identifying the 100-part polyol basis. To process packages separately, replace
`--whole-feed` with `--package A --package B`, operate on those streams, then merge them explicitly:

```text
--mix A 60 300 --merge mixed 2 A B --apply mixed 100
--cure-profile mixed linear 2 0 298.15 1/2 3600 333.15 2/5
```

The profile arguments are `STREAM INTERPOLATION COUNT` followed by `TIME_S TEMPERATURE_K RH_FRACTION` triples.
`--post-cure-profile` has the same shape. The schema returned by `--help` also describes constant cure/post-cure,
foam, cut, exact split and merge commands, role names and the declared source-tier vocabulary.

Successful `fchem.design.v1` output contains the original argument trace; recipe ID, input basis, exact amounts,
slot references and all derived bases; route ID, typed input binding, ordered operations and final streams; and
candidate ID with `architecture: null`. Numeric values are exact strings. The 150 g fixture's feed fractions are
`diol = 7/15`, `triol = 1/5`, `iso = 1/3`. It reports `authority: unadmitted`, `colour: null` and empty grants.

Every outcome is one JSON line. Success and `fchem.design.help.v1` help exit 0; a `fchem.refusal.v1` response with
repair actions exits 2. Intake is bounded to 4,096 arguments, 2,048 bytes per argument and 256 KiB total, followed by
the recipe/route/codec limits. Invalid fractions, unknown streams, conflicting bindings and malformed histories
refuse without repairing, sorting or truncating the command.

## Use a molecular ingredient in a design

The same recipe may contain supplier grades and structurally identified ingredients. This synthetic example
declares a single solvent slot by constitution and runs the design command through to candidate identity.

```bash
cargo run --locked -p fchem-formulation --example design -- \
  --basis mass --molecule-slot solvent 20 solvent A wet CCO \
  --whole-feed --mix feed 60 100
```

`CCO` and `OCC` identify the same ethanol constitution and give the same candidate. Substituting dimethyl
ether (`COC`) preserves the elemental formula `H6C2O` but changes both the ingredient and candidate IDs.
A molecular slot preserves isotope labels, formal charges and disconnected components. The graph has
unassigned stereochemistry. Aliphatic ring closures, including fused, bridged and spiro constitutions, are supported.
Explicit stereo and aromatic notation still return typed refusals; entered integer bond orders are retained without
aromaticity perception. Rings may use single-digit or `%nn` closure labels. The cyclic identity search has a
deterministic work bound and refuses if it cannot complete, rather than issuing an approximate identity.
The molecular formula is accessible as a typed `fchem_formula::Formula` for exact downstream bookkeeping.
Functional-site participation, lot purity and physical properties still require their own declarations or evidence.

To request a solids basis for a wet coating recipe, pass `--nonvolatile SLOT FRACTION` once for every slot.
For 20 g of binder at 3/4 nonvolatile, 5 g of fully nonvolatile filler, and 15 g of fully volatile solvent,
the receipt gives 20 g of commanded solids in 40 g of feed. The solids fractions are respectively
3/4, 1/4 and zero. This calculation uses the declared ingredient fractions. Actual dry film mass remains
a separate observation.

## Identify a polymer ingredient

```bash
cargo run --locked -p fchem-formulation --example design -- \
  --basis mass --polymer-slot resin 20 polyol A wet '*CCO*' 1000 1500 number fixture illustrative unknown \
  --whole-feed --mix feed 60 100
```

This synthetic declaration uses one two-port repeat, unknown termini, number-average molar mass
1,000 g/mol and weight-average molar mass 1,500 g/mol. It records an exact dispersity of 3/2, the source
distribution basis, and the source and calibration labels. To specify an unordered pair of end groups,
replace `unknown` with `pair` and two single-port PSMILES. Both the repeat and the polymer specification
have full identities. The output retains unknown linkage orientation and tacticity and leaves the
single-chain formula null. Assigning the slot a polyol role does not establish its active-hydrogen content.

The `bound_pu` example accepts an independently saved formulation ID, batch mass, and separately supplied
OH, active-H, acid, NCO and water declarations followed by `--design` and the same design arguments.
Use `cargo run --locked -p fchem-formulation --example bound_pu -- --help` for the complete schema.
Its JSON receipt includes the identified design, supplied isocyanate mass and index, required dose
interval and sources. Changing the declared polymer moments invalidates the old formulation binding.

## Parse formulas and check reactions

The formula example exposes the parser and the upstream conservation adapter directly:

```bash
cargo run --locked -p fchem-formula --example formula -- 'CuSO4·5H2O'
cargo run --locked -p fchem-formula --example formula -- 'SO4-2'
cargo run --locked -p fchem-formula --example formula -- --reaction -2 H2 -1 O2 2 H2O
cargo run --locked -p fchem-formula --example formula -- --balance H2 '[2]H2' --to 'H[2]H'
```

Formula mode emits `fchem.formula.v1` with canonical composition, exact integer count strings, retained isotope
labels and charge. The hydrate above becomes `H10O9SCu`: 10 H, 9 O, 1 S and 1 Cu. Canonical order is atomic number,
with isotope identity preserved; it is a composition identity, not a molecular-structure identity.

The `--reaction` mode takes signed exact `COEFFICIENT FORMULA` pairs: negative reactants, positive products. It returns
`fchem.conservation.v1` with the full BLAKE3 certificate for element and charge conservation. Reordering terms,
rescaling rational coefficients and adding cancelling spectators preserve that certificate.

The `--balance C2H6 O2 --to CO2 H2O` mode derives coefficients automatically and returns `fchem.balance.v1` with
the primitive positive integers `2, 7` and `4, 6`, in the entered side orders, plus the upstream certificate. Charge
participates in the same exact equations. The solver requires a one-dimensional conservation nullspace and a
positive coefficient for every declared species; it refuses ambiguous equations, wrong-side or unused species,
duplicate compositions and isotope imbalances. Canonical column ordering makes both successful coefficient
maps and checked-arithmetic refusals independent of input permutations. Overflow and bounded-work exhaustion refuse
without approximate coefficients or partial output. This determines stoichiometry, not chemical feasibility.

An unbalanced input such as `--reaction -1 H2 -1 O2 1 H2O` emits `fchem.refusal.v1` with
`FCHEM-ID-COMPOSITION-UNCLOSED`, repair actions and exit 2. An equation that loses a declared isotope also refuses. Success and `--help` exit 0. All paths produce one JSON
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

## Bind PU calculations to an identified recipe

`bound_pu::compile_bound_pu(&FormulationSpec, batch_mass_g, &PuBinding)` connects the existing PU calculator to a
complete recipe. Slot masses are exact `feed_fraction × batch_mass_g` for every entry basis. The explicit positive
batch mass is separate from composition identity: scaling a recipe retains its ID but changes the calculation's
recorded mass scale.

`PuBinding.expected_formulation` must match the recipe's full `FormulationId`. Reusing properties after an ingredient
specification, composition, role or package change refuses until the caller explicitly checks and rebinds them.
One named isocyanate slot carries its NCO-content interval. Every other positive nonwater slot needs one OH,
active-H equivalent-weight or acid declaration, or an explicit exclusion rationale. Unknown names, overlapping
channels, multiple isocyanate grades and double counting of water/NCO refuse. An exclusion records an assumption;
it does not prove chemical inertness.

Participating residual moisture is mandatory, including an explicit zero assumption when appropriate. It means
water already inside the other ingredient masses, excluding separately commanded Water slots. The wrapper adds
the two sources exactly once for equivalent accounting and never adds residual moisture to batch mass. Original
source kinds and bounds remain in a dedicated water receipt; the combined input is `Derived`, not relabelled
`Measurement` or `Command`. Residual moisture is an absolute gram input for this evaluation, not a quantity
silently rescaled from an earlier measured batch.

`BoundPuBalance` retains the original recipe and binding, full formulation identity, exact batch and slot masses,
water decomposition, kernel inputs, dose calculation and conversion receipts. It separately exposes:

- the caller's supplied isocyanate mass;
- the kernel's complete required-dose interval for the target index;
- the supplied stoichiometric-index interval under the declared property ranges.

A target of zero or a commanded isocyanate dose of zero is handled explicitly; neither calculation substitutes a
required dose for the commanded one. No endpoint or midpoint is silently selected. For the illustrative coating
with a supplied 42 g isocyanate dose and the declared OH/NCO ranges, the required-dose interval remains
`[16855035516/425469863, 90027893118/2069593225]` g and the supplied index interval is
`[1521151020375/15004648853, 104240116435/936390862]`. These are exact conditional arithmetic over illustrative
inputs, not empirical performance bounds.

The 16 tests in `crates/fchem-formulation/tests/bound_pu.rs` include complete coating/foam examples, equivalent
pphp/fraction entries, explicit scaling, independent rational oracles, zero-target/zero-dose cases, multiple water
slots, source retention, stale bindings and missing/overlapping accounting. Source applicability and disjoint
physical functional sites remain declarations; recipe identity does not authenticate those scientific assumptions.

## Boundaries

Exact arithmetic describes the encoded inputs. It cannot make an uncertain measurement exact, establish a material identity, or grant `Verified` / `Validated` authority. No admission types or measured-data emitters exist in this slice.

All arithmetic is checked. A computation may conservatively refuse if a bounded intermediate exceeds its representation even where a more elaborate symbolic reduction could fit; it never substitutes a tolerance or rounded result. Rational intervals enclose their input box without manufacturing a dependence model.

Bead coverage is partial: BD-032's element/numeric/canonical identity foundation, BD-034's parser and conservation adapter, BD-036's bounded graph/SMILES identity path, and BD-041's ingredient references, recipe/route/candidate identities and equivalent-conversion kernel. General polymer architectures and jointly realized post-reaction composition remain open. Atomic-weight source admission, aromaticity and stereospecified molecular graphs, the full claim and admission stack, runtime/runner qualification and journey receipts remain open. New feature code is intended to plug into those owners, rather than create a parallel evidence system.
