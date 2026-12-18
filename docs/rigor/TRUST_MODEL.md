# What each calculation depends on

Use this with the [exact statements](STATEMENTS.md). The [tool boundary](../../registries/trusted-boundary.toml) governs which tools may run. Here a check means a declared gate or a named test in source. This list gives no execution, independence or admission credit.

## Which checks share a calculation?

For a molar mass, K-VER repeats the calculator’s formula parsing, table lookup, rational arithmetic, outward rounding and scaling. Count that path once. The second checker, `fchem-xcheck`, reads the submitted formula and separate transcriptions of both tables. `effective_passes` counts agreement on both exact endpoints across disjoint implementations and transcriptions. A disagreement or unsupported formula adds no pass. Both paths share the defining publications and compiler. Only K-VER checks admission. The browser test uses the calculator’s table and adds no independent pass.

Each component below names its shared inputs or implementation. The union covers branches, including labelled atoms when present, PU-CONV-1 for the PU branch and file readers on file input. A gate and the test implementing it count once. Repeated references across rows give no extra evidence.

All rows use [`compiler`](#compiler), [`rational`](#rational). Web figures additionally depend on [`abi`](#abi), [`optimizer`](#optimizer), [`browser`](#browser).

| Statement | Additional dependencies |
| --- | --- |
| `standard-atomic-weight-interval` | [`ciaaw`](#ciaaw), [`fs-blake3`](#fs-blake3) |
| `composition-closure` | [`simplex`](#simplex), [`recipe`](#recipe) |
| `pcm-capsule-feed-mass-fraction` | [`simplex`](#simplex), [`recipe`](#recipe), [`feed`](#feed) |
| `active-hydrogen-equivalents` | [`recipe`](#recipe), [`pu`](#pu), [`ciaaw`](#ciaaw), [`fs-blake3`](#fs-blake3) |
| `commanded-isocyanate-index` | [`recipe`](#recipe), [`pu`](#pu), [`ciaaw`](#ciaaw), [`fs-blake3`](#fs-blake3) |
| `molar-mass-enclosure` | [`ciaaw`](#ciaaw), [`mu`](#mu), [`fs-blake3`](#fs-blake3), [`fs-ivl`](#fs-ivl), [`mass`](#mass) |
| `weighing-command-match` | [`recipe`](#recipe), [`simplex`](#simplex), [`fs-blake3`](#fs-blake3), [`weighing`](#weighing) |
| `kver-molar-mass` | [`formula`](#formula), [`ciaaw`](#ciaaw), [`mu`](#mu), [`nuclides`](#nuclides), [`mass`](#mass), [`fs-ivl`](#fs-ivl), [`fs-blake3`](#fs-blake3), [`fs-qty`](#fs-qty), [`admission`](#admission) |
| `kver-exact-ratio` | [`simplex`](#simplex), [`pu`](#pu), [`ciaaw`](#ciaaw), [`fs-ivl`](#fs-ivl), [`fs-blake3`](#fs-blake3), [`fs-qty`](#fs-qty), [`admission`](#admission) |
| `kver-balance` | [`formula`](#formula), [`ciaaw`](#ciaaw), [`fs-qty`](#fs-qty), [`fs-ivl`](#fs-ivl), [`fs-blake3`](#fs-blake3), [`admission`](#admission) |
| `kver-unit-conversion` | [`conversion`](#conversion), [`fs-ivl`](#fs-ivl), [`fs-blake3`](#fs-blake3), [`fs-qty`](#fs-qty), [`admission`](#admission) |

## Build assumptions

[Rust](../../rust-toolchain.toml) is pinned to `nightly-2026-08-31`. The [root](../../Cargo.lock) and [web](../../web/wasm/Cargo.lock) locks list fs-ivl, fs-qty, fs-blake3 and fs-evidence at `dca8bbb841e4f1303660983800cd6b8f6343fa16`.

The web lock includes the local bridge package. To check resolution without compiling, run `cargo metadata --locked --offline --format-version 1 --manifest-path web/wasm/Cargo.toml --filter-platform wasm32-unknown-unknown` with the dependencies cached.

The [bridge](../../web/wasm/src/lib.rs) exposes raw functions to the [adapter](../../web/src/figures/engine.ts). The bridge uses no wasm-bindgen glue. The [build script](../../web/src/wasm.ts) skips wasm-opt when unavailable or disabled.

## Component checks and remaining assumptions

### compiler

**Rust compiler and target**

**Assumed.** The compiler, target arithmetic and standard library are assumed to implement Rust semantics.

The producer and Rust tests use the same toolchain. Running a test with that compiler cannot exclude a common miscompilation.

### rational

**Rational and RationalInterval**

Checks include [`comparison_is_exact_at_i128_limits`](../../crates/fchem-elements/src/exact.rs), [`interval_bounds_are_exact_for_all_signs`](../../crates/fchem-elements/src/exact.rs), [`small_arithmetic_matches_integer_reference`](../../crates/fchem-elements/src/exact.rs).

The tests exercise the production types, including comparison with a small integer reference. Boundary tests leave the i128 arithmetic’s combinations of signs, cancellation and overflow unexamined. The interval rules above it, corners and point shortcuts included, are proved over ℚ in `formal/FChem/Interval.lean` (FW-59.02) against a hand transcription of `exact.rs`.

### ciaaw

**Atomic weights and the normal-material predicate**

[`ciaaw-2024.tsv`](../../crates/fchem-elements/data/ciaaw-2024.tsv) has BLAKE3 `b5852eded9755af6466f137101421d1526134eada14a194f8402db9f45a39100` (CIAAW Standard Atomic Weights 2024).

Checks include [`planted_value_change_under_the_pinned_digest_refuses`](../../crates/fchem-elements/tests/table.rs), [`published_intervals_stay_intervals_and_uncertainty_values_become_their_interval`](../../crates/fchem-elements/tests/table.rs).

Both paths use the same CIAAW transcription and parser. A digest preserves a transcription error and says nothing about the actual specimen.

### mu

**CODATA 2022 molar mass constant Mᵤ**

The [CIAAW pack](#ciaaw) carries the row `M_u` in g/mol. The assumed interval is (1.00000000105 ± 5 × 0.00000000031) g/mol.

Checks include [`molar_mass_is_relative_mass_times_the_pinned_molar_mass_constant`](../../crates/fchem-elements/tests/molar_mass.rs).

The scaling check reads the same Mᵤ row and uses the same rational operations. The result assumes the stated coverage interval for the constant.

### nuclides

**Nuclide masses for explicitly labelled sites**

[`nuclide-masses-ame2020.tsv`](../../crates/fchem-elements/data/nuclide-masses-ame2020.tsv) has BLAKE3 `b00c950507d3eeeb45923a787e6f4ea03c8d113130368f783628165bef128d28` (AME2020 atomic mass evaluation (mass_1.mas20)).

Checks include [`planted_nuclide_table_defects_refuse_the_whole_table`](../../crates/fchem-elements/tests/isotope.rs), [`G-ID-92`](../../crates/fchem-vv/registers/gates.txt).

The isotope checks share the table, isotope labels and declaration rules. A formally consistent label cannot establish the composition of a real sample.

### fs-blake3

**fs-blake3 and canonical identity bytes**

Checks include [`planted_value_change_under_the_pinned_digest_refuses`](../../crates/fchem-elements/tests/table.rs), [`formulation_content_round_trips_through_the_codec`](../../crates/fchem-formulation/tests/recipe.rs).

The Rust paths share the encoding and hashing code. The guide also recomputes the pack digests with b3sum. Matching digests cannot reveal relevant fields omitted before hashing.

### fs-ivl

**fs-ivl intervals and outward binary64 conversion**

Checks include [`water_bounds_equal_the_outward_rounded_sum_of_the_table_bounds`](../../crates/fchem-elements/tests/molar_mass.rs), [`property_interval_molar_mass_encloses_every_point_value`](../../crates/fchem-elements/tests/molar_mass.rs).

The tests reuse the implementation and table, with a hand sum for water and sampled rational points. Lean proves that directed binary64 rounding encloses every interval with storable rational endpoints. Every finite pair passing the exact comparison contains that tight pair. The Rust decoding and rounding loops, overflow handling and intermediate fs-ivl operations still rely on implementation checks.

### mass

**Molar mass summation and scaling**

Checks include [`fixed_count_vectors_match_hand_sums`](../../crates/fchem-elements/tests/molar_mass.rs), [`only_the_recomputed_interval_admits`](../../crates/fchem-admit/tests/kver.rs).

K-VER calls the same molar mass code as the calculator, with the same weights and scaling constant. A common arithmetic error can survive admission even when every receipt matches. The exact summation and scaling are proved over ℚ in `formal/FChem/Interval.lean`, and the Lean model reproduces K-VER’s exact endpoints for the five site formulas (FW-59.02). An error shared by that transcription and the Rust code would survive both.

### formula

**Formula grammar, labels and integer counts**

Checks include [`adduct_multiplicity_scales_atoms_and_charge`](../../crates/fchem-formula/tests/formulas.rs), [`g_id_92_isotope_convention_honest_enriched_lot_is_refused`](../../crates/fchem-admit/tests/g_id_92.rs).

The checks exercise the production parser on fixed inputs. A shared mistake in parsing a group or label can give the wrong matrix or mass.

### recipe

**Recipe TOML subset and decimal lexemes**

Checks include [`the_toml_subset_reader_is_strict`](../../crates/fchem-formulation/tests/recipe.rs), [`the_strict_reader_refuses_and_never_repairs`](../../crates/fchem-formulation/tests/recipe.rs).

The command and tests use the same reader on the file path. Typed calls bypass parsing. A valid declaration can still misstate the unit, assay or intended basis.

### simplex

**Exact closure and mass fractions**

Checks include [`exact_simplex_rejects_nonclosure_and_negative_amounts`](../../crates/fchem-formulation/tests/formulation.rs), [`mass_basis_is_explicit_and_recovers_pure_and_zero_endpoints`](../../crates/fchem-formulation/tests/formulation.rs).

The checks use production normalization and rational types. Arithmetic closure cannot establish which ingredients entered the batch.

### feed

**Feed denominator and capsule identity**

Checks include [`pcm_loading_on_the_feed_basis_and_core_loading`](../../crates/fchem-formulation/tests/kinds.rs).

The fixture exercises the same feed and core definitions. An incorrect capsule declaration can yield a correct ratio for the wrong material.

### pu

**PU-CONV-1 conventions and equivalents**

Checks include [`foam_nominal_counts_two_water_equivalents_and_deoa_nh`](../../crates/fchem-formulation/tests/formulation.rs), [`index_and_achieved_index_reproduce_the_committed_coating_dose`](../../crates/fchem-formulation/tests/kinds.rs).

The compiler and ratio recomputation share the constants and species accounting rules. Stoichiometric accounting leaves actual water, conversion and side reactions undetermined.

### weighing

**Binding, common calibration and witness checking**

Checks include [`every_verdict_carries_evidence_that_a_separate_checker_confirms`](../../crates/fchem-formulation/tests/weighed_feed/command.rs), [`one_milligram_shift_is_jointly_impossible_despite_six_individually_possible_masses`](../../crates/fchem-formulation/tests/recipe_cli/point.rs).

The separate witness checker still shares the bound record and rational type. A witness depends on the assumption that one common calibration applies throughout.

### fs-qty

**fs-qty quantities and conservation**

Checks include [`charge_balance_is_checked_alongside_element_balance`](../../crates/fchem-formula/tests/balance.rs), [`balanced_steps_certify_and_an_unbalanced_one_names_its_element`](../../crates/fchem-formula/tests/balance.rs).

The tests share the matrix and conservation code. These checks cover the balance branch. They do not independently verify every quantity kind carried by a claim.

### conversion

**Mass unit conversion**

Checks include [`G-VV-CG3-04`](../../crates/fchem-vv/registers/gates.txt), [`cg3_04_planted_gram_kilogram_mislabel_is_detected`](../../crates/fchem-elements/tests/cg3_04.rs).

The gate and its planted test describe the same conversion check. A correctly converted number can start with a misdeclared unit.

### admission

**fs-evidence AdmissionVerifier and the local Gate implementation**

Checks include [`gate_accepts_only_its_own_active_kver_receipt`](../../crates/fchem-admit/src/verifier/tests.rs), [`mint_refuses_an_unsound_bound_and_mints_the_declared_one`](../../crates/fchem-admit/src/verifier/tests.rs), [`matching_binary64_mass_bounds_must_still_cover_both_exact_endpoints`](../../crates/fchem-admit/src/verifier/tests.rs).

The native verifier decodes each binary64 molar-mass bound as an exact rational and requires the pair to enclose both exact endpoints before issuing a receipt. This check shares the rational arithmetic and definition with the calculator. A wrong definition can still produce consistent results. The containment check adds no independent pass and gives no proof of the rounding algorithm.

### abi

**wasm32-unknown-unknown and raw fc_* exports**

**Assumed.** The Rust bridge and TypeScript reader must agree on UTF-8, lengths, status and JSON.

The static page and interactive figures call the same WebAssembly module through the same adapter. A shared decoding error can affect both renderings.

### optimizer

**Optional wasm-opt -Oz**

**Assumed.** When enabled, the optimizer is assumed to preserve the raw module’s behavior.

Both renderings use the shipped bytes. The build can also skip optimization. A working figure alone cannot establish equivalence with the unoptimized module.

### browser

**Browser execution and rendering**

**Assumed.** WebAssembly execution, binary64 values and the DOM are trusted on the reader’s platform.

Browser and build checks use the same module, although their hosts can differ. A successful browser run leaves other browser versions and hardware untested.

Run `python3 -I planning/tools/check_trust_model.py` to check the [source](../../registries/trust_model.toml), dependency pins and both guides.
