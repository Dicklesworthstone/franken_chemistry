# Mutation audit (FW-60.03, KILL-VV-04)

A mutation tool changes one thing at a time in the source (an operator, a comparison, a return value, a match
arm), rebuilds, and runs the tests. A mutant the tests still pass on is behaviour that no test pins down.
KILL-VV-04 sets the line: more than 20 % non-equivalent survivors in a gated family means that family's planted
sets get redesigned.

## Scope and crate-level summary

Crates audited under FW-60.03 (cargo-mutants 27.1.0, `-j 1`, RCH remote jobs <= 1 h under RULE 1.1):

| Crate | Scope | Mutants | Unviable | Before non-equiv missed (of viable) | KILL-VV-04 (>20 %) | After caught + timeout | After equiv missed | After unargued |
|---|---|---:|---:|---|---|---:|---:|---:|
| `fchem-elements` | All 13 source files (3 prior + 10 remaining) | 866 | 156 | 116 of 710 (16.3 %); 5 files > 20 % | Hardened to 0.0 % | 661 + 37 | 12 | 0 |
| `fchem-formula` | All 5 source files | 414 | 54 | 65 of 360 (18.1 %); 2 files > 20 % | Hardened to 0.0 % | 339 + 10 | 11 | 0 |
| `fchem-admit` | All 12 source files | 385 | 70 | 77 of 315 (24.4 %); crate > 20 % | Hardened to 0.0 % | 311 + 0 | 4 | 0 |
| `fchem-specimen` | All 12 source files | 523 | 152 | 79 of 371 (21.3 %); crate > 20 % | Hardened to 0.0 % | 369 + 0 | 2 | 0 |
| `fchem-formulation` | `basis/weighed` and `recipe` (17 files, 928 mutants) | — | — | In progress | — | — | — | — |
| `fchem-claim` | All 51 source files (4,713 mutants) | — | — | Pending | — | — | — | — |

FW-60.03 stays open until `fchem-formulation` (`basis/weighed`, `recipe`) and `fchem-claim` are audited, hardened
and logged.

## Tool and command

cargo-mutants 27.1.0, MIT licence (in `allowed_spdx` of `registries/licences.toml`; it is a tool, not a
dependency of any crate, so it needs no registry entry). crates.io checksum
`07072e7bcdeb425d5e5fdbfd9f15a2c749e23cb2edf5ef40aee5876760ae1cf9`. Each job installs it with
`cargo install cargo-mutants --locked --version 27.1.0` under `target/` in the job's own tree.

`planning/tools/mutation_audit.sh` runs one shard (or `all`) as one RCH job (`RCH_BUILD_SLOTS=1 CARGO_BUILD_JOBS=1`):

```sh
RCH_BUILD_SLOTS=1 CARGO_BUILD_JOBS=1 rch exec --job --require-remote -- \
  sh planning/tools/mutation_audit.sh all <crate> [FILE...]
```

Inside, that runs
`cargo mutants -p <crate> [-f FILE...] --in-place --no-shuffle [--shard K/N] --timeout-multiplier 3` with
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`. In-place runs test one mutant at a time. When a crate
includes long seeded property tests (for example `fchem-formula`'s `cg3_01_` permutation test), `MUTATION_TEST_ARGS`
skips those slow tests on the broad sweep; skipping tests can only add survivors, never hide a survivor, so 0
unargued survivors with `--skip` bounds the full suite at 0 unargued survivors as well.

## Crate 1a: `fchem-elements` (initial three files: `exact.rs`, `molar_mass.rs`, `table.rs`)

Audited first: three files of `fchem-elements`, the code under the `standard-atomic-weight-interval` and
`molar-mass-enclosure` statements (`src/exact.rs`, `src/molar_mass.rs`, `src/table.rs`), using shards `0/4` to `3/4`.
The unmutated baseline built in 1 s to 370 s, depending on what the worker had cached, and its tests ran in 5 s to 7 s.

rch syncs source into one tree per project per worker, so another cargo job on the same worker during an
in-place run could change the tree a mutant is being tested in. The test runs made while the audit ran were
checked to have landed on other workers.

## Before: the existing tests

| File | Mutants | Unviable | Caught | Timeout | Missed | Of which equivalent | Non-equivalent survivors |
|---|---:|---:|---:|---:|---:|---:|---|
| `exact.rs` | 260 | 24 | 175 | 29 | 32 | 12 | 20 of 236 viable (8.5 %) |
| `molar_mass.rs` | 66 | 13 | 37 | 8 | 8 | 0 | 8 of 53 viable (15.1 %) |
| `table.rs` | 93 | 23 | 58 | 0 | 12 | 0 | 12 of 70 viable (17.1 %) |
| All three | 419 | 60 | 270 | 37 | 52 | 12 | 40 of 359 viable (11.1 %) |

No file is over 20 %, so KILL-VV-04's redesign rule does not fire for this family.

The rate counts a timeout as detected: the mutated code hangs or walks `f64` steps far past three times the
baseline test time, and a suite that does not finish fails. All 37 timeouts are in code with loops:
`from_f64_exact` (13), `gcd` and `gcd_u64` (8), `compare_unsigned` (4), the `f64` rounding loops and
`approximate` (8), and the `numerator` and `denominator` accessors (4), whose mutants feed those loops.
Counted as survivors instead, `exact.rs` would be at 49 of 236 (20.8 %) and `molar_mass.rs` at 16 of 53
(30.2 %).

## Every survivor, and what was done about it

### Killed by new tests (40)

The tests are in `crates/fchem-elements/tests/mutation_kills.rs`.

| Mutant (file:line) | What changed | Killing test |
|---|---|---|
| `exact.rs:127` | `1u128 << 127` to `>>` | `the_most_negative_numerator_is_representable` |
| `exact.rs:270` | `exponent < 0` to `==`, to `>` | `exact_f64_conversion_at_its_shift_and_overflow_boundaries` |
| `exact.rs:270` | `mantissa & 1` to `\|`, to `^` | same |
| `exact.rs:274` | `64 - leading_zeros` to `/` | same |
| `exact.rs:277` | `> 127` to `>=`, to `==` | same |
| `exact.rs:283` | `shift > 126` to `>=` | same |
| `exact.rs:318` | `len() > 256` to `>=`, to `==`; second `\|\|` to `&&` | `rational_text_boundaries_and_refusal_reasons` |
| `exact.rs:322` | both `\|\|` to `&&` in the ratio check | same |
| `exact.rs:329` | delete the `b'+'` arm | same |
| `exact.rs:368` | `\|\|` to `&&` in `parse_integer` | same |
| `exact.rs:391` | each of the three `\|` to `^` in the u64 fast-path test | `comparisons_of_large_fractions_whose_high_bits_cancel_under_xor` |
| `exact.rs:550` | `RationalInterval` `Display` writes nothing | `unit_symbols_and_interval_display_are_pinned` |
| `molar_mass.rs:38` | `symbol` returns `""`, returns `"xyzzy"` | same |
| `molar_mass.rs:56` | `MassEnclosure::eq` returns `true` | `enclosure_equality_reads_the_exact_interval_and_both_f64_bounds` |
| `molar_mass.rs:57`, `:58` | each `&&` to `\|\|` | same |
| `molar_mass.rs:84` | `MassEnclosure::contains` returns `true` | `enclosure_containment_is_closed_at_the_exact_ends_and_false_outside` |
| `molar_mass.rs:241` | `>` to `>=` in `f64_at_or_below` | `outward_rounding_returns_a_representable_value_whose_neighbours_overflow` |
| `molar_mass.rs:253` | `<` to `<=` in `f64_at_or_above` | same |
| `table.rs:483` | `meta` returns `None`, `Some("")`, `Some("xyzzy")` | `pack_metadata_is_read_back_by_key` |
| `table.rs:204` | `index + 1` to `*` (the line number in refusals) | `planted_pack_value_defects_refuse_and_name_their_line` |
| `table.rs:302` | `\|\|` to `&&` (a constant other than `M_u`, or a second `M_u`) | same |
| `table.rs:591` | `> 0` to `>= 0` (mass number zero) | same |
| `table.rs:617` | both `\|\|` to `&&` in the uncertainty-digit check | same |
| `table.rs:641`, `:642` | `&&` to `\|\|`, `\|\|` to `&&` in `decimal`'s digit check | same |
| `table.rs:647` | `&&` to `\|\|` (a zero decimal) | same |
| `table.rs:663` | `\|\|` to `&&` (coverage factor zero) | same |

Two of these were first read as equivalent and are not: `molar_mass.rs:241` and `:253`. At a value that is an
exact `f64` and whose neighbour has no exact `i128` rational (zero, or 2^-126), the mutated loop steps past the
value and the conversion refuses, where the original returns the value.

### Equivalent (12)

These change no observable behaviour. Each argument is a reading of the code, not a machine check.

| Mutant | Why no test can tell |
|---|---|
| `exact.rs:45` and `:70`, `u > v` to `>=` in `gcd_u64` and `gcd` | When `u == v` the swap exchanges equal values. |
| `exact.rs:227`, `sum < 0` to `<= 0` in `add_signed` | `sum == 0` has already returned `ZERO` a few lines above. |
| `exact.rs:231`, `\|\|` to `&&` in `checked_mul`'s zero test | With one zero factor the general path computes numerator 0 and denominator 1, and returns `ZERO`. |
| `exact.rs:238`, `:239` (`checked_mul`) and `:302`, `:303` (`checked_div`), `\|\|` to `&&` in the gcd shortcut | The shortcut skips `gcd(x, y)` when either is 1; that gcd is 1. |
| `exact.rs:262`, subnormal exponent `-1074` to `1074` | Every subnormal needs a denominator of at least 2^1023 and refuses with `overflow()`; with the sign flipped the exponent check refuses with the same `overflow()`. |
| `exact.rs:264`, `fraction \| (1 << 52)` to `^` | `fraction` is masked to bits 0 to 51, so bit 52 is clear and OR equals XOR. |
| `exact.rs:270`, `exponent < 0` to `<= 0` | At exponent 0 an even mantissa is halved once and the exponent raised to 1: the numerator and the overflow test's bit count are unchanged. |
| `exact.rs:402`, delete the `(true, true)` arm in `compare_unsigned` | Both remainders zero at the same step means the two fractions are equal. The only caller passes reduced rationals, and two equal reduced fractions have equal denominators, which returned at the top. |

## After: the same run with the new tests

Shards 0/4 to 3/4 again, with `tests/mutation_kills.rs` in place. Shards 1 to 3 ran the committed file. Shard 0
ran an earlier revision of it that lacked the outward-rounding test, which targets `molar_mass.rs`, outside shard 0.

| File | Mutants | Unviable | Caught | Timeout | Missed |
|---|---:|---:|---:|---:|---:|
| `exact.rs` | 260 | 24 | 195 | 29 | 12 |
| `molar_mass.rs` | 66 | 13 | 45 | 8 | 0 |
| `table.rs` | 93 | 23 | 70 | 0 | 0 |
| All three | 419 | 60 | 310 | 37 | 12 |

The 12 still missed are exactly the 12 argued equivalent above, and all 40 targeted survivors are caught.

## Crate 1b: `fchem-elements` (remaining ten source files)

Jobs: before Batch A (`j-30162926291649971`, 7 m, 6 files), before Batch B (`j-30162926291650055`, 17 m, 4 files),
after all 10 files (`j-30162926291650232`, 16 m, `MUTANTS_EXIT 0`).

| File | Mutants | Unviable | Before caught | Before missed (non-equiv % viable) | After caught | After missed |
|---|---:|---:|---:|---|---:|---:|
| `enclosure.rs` | 5 | 4 | 1 | 0 (0.0 %) | 1 | 0 |
| `enclosure/phase_tpd.rs` | 43 | 6 | 22 | 15 (40.5 %) | 37 | 0 |
| `refusal.rs` | 4 | 0 | 2 | 2 (50.0 %) | 4 | 0 |
| `lib.rs` | 13 | 3 | 10 | 0 (0.0 %) | 10 | 0 |
| `codec/bound.rs` | 21 | 3 | 17 | 1 (5.6 %) | 18 | 0 |
| `codec/id.rs` | 48 | 22 | 20 | 6 (23.1 %) | 26 | 0 |
| `codec/mod.rs` | 100 | 11 | 72 | 17 (19.1 %) | 89 | 0 |
| `codec/properties.rs` | 126 | 27 | 81 | 18 (18.2 %) | 99 | 0 |
| `isotope.rs` | 34 | 7 | 20 | 7 (25.9 %) | 27 | 0 |
| `nuclide.rs` | 53 | 13 | 30 | 10 (25.0 %) | 40 | 0 |
| All 10 remaining | 447 | 96 | 275 | 76 (21.7 %) | 351 | 0 |
| Crate total (13 files) | 866 | 156 | 545 (+37 to) | 128 (116 non-equiv, 16.3 %) | 661 (+37 to) | 12 (all equiv) |

KILL-VV-04 disposition: five files (`enclosure/phase_tpd.rs`, `refusal.rs`, `codec/id.rs`, `isotope.rs`, `nuclide.rs`)
and the 10-file batch as a whole (21.7 %) exceeded 20 % before hardening. All 76 survivors were non-equivalent and
are now killed in `crates/fchem-elements/tests/mutation_kills.rs`, including 11 arithmetic mutations in 4-component
`FloryHuggins::chi` upper-triangular indexing, `Decoder::count` bounds and unreduced `0/2` rational rejection,
`json_string` control/space escaping and `mentions` boundary checks, zero-count isotope label guards, and nuclide
table validation edges. After hardening: 0 missed, 0 timeouts across all 10 files (`j-30162926291650232`).

## Crate 2: `fchem-formula` (all five source files)

Jobs: before (`j-30162926291650377`, 21 m), after all 5 files (`j-30162926291650746`, 21.5 m), after tightening two
`stoichiometry.rs` refusal-reason assertions (`j-30162926291650939`, 4 m). All runs passed
`MUTATION_TEST_ARGS="-- --skip fw_64_03_ --skip fw_58_03_ --skip cg3_01_"`; skipping slow property tests can only
add survivors, never hide one.

| File | Mutants | Unviable | Before caught + to | Before missed (non-equiv % viable) | After caught + to | After equiv missed | After unargued |
|---|---:|---:|---:|---|---:|---:|---:|
| `lib.rs` | 156 | 14 | 120 + 7 | 15 (11 non-equiv, 7.7 %) | 131 + 7 | 4 | 0 |
| `matrix.rs` | 53 | 16 | 30 + 0 | 7 (7 non-equiv, 18.9 %) | 37 + 0 | 0 | 0 |
| `conservation.rs` | 72 | 11 | 33 + 1 | 27 (23 non-equiv, 37.7 %) | 56 + 1 | 4 | 0 |
| `conservation/crnt.rs` | 61 | 5 | 51 + 1 | 4 (3 non-equiv, 5.4 %) | 54 + 1 | 1 | 0 |
| `stoichiometry.rs` | 72 | 8 | 40 + 1 | 23 (21 non-equiv, 32.8 %) | 61 + 1 | 2 | 0 |
| All 5 files | 414 | 54 | 274 + 10 | 76 (65 non-equiv, 18.1 %) | 339 + 10 | 11 | 0 |

KILL-VV-04 disposition: `conservation.rs` (37.7 %) and `stoichiometry.rs` (32.8 %) exceeded 20 % before hardening.
All 65 non-equivalent survivors are now killed in `crates/fchem-formula/tests/mutation_kills.rs`, including the
`matrix.rs:72` negative-count decode aliasing bug (where `{H: -2}, charge=0` serializes as `"H-2"` and reparses as
`{H: 1}, charge=-2`), the 118 x 512 element-cell budget, the 1,024-label conservation and stoichiometry budgets, the
exact RREF arithmetic-work budget boundary (`R = 248` vs `R = 250` on a dense `1 + I` 64-species matrix), and
large-denominator LCM overflow scaling. All 10 timeouts are in loop counters or `gcd` (`lib.rs:216,334,375,423,424,426,427`;
`conservation.rs:373`; `stoichiometry.rs:343`; `conservation/crnt.rs:294`).

### Equivalent mutants in `fchem-formula` (11)

| Mutant | Why no test can tell |
|---|---|
| `lib.rs:148`, `self.charge > 0` to `>= 0` in `Formula::canonical` | Inside `if self.charge != 0`, so `self.charge == 0` is unreachable here. |
| `lib.rs:283`, match guard `self.is_isotope_prefix()` to `true` in `Parser::groups` | The immediately preceding arm at line 263 already matched `!self.is_isotope_prefix()`. |
| `lib.rs:410` (`> 0` to `>= 0`) and `:415` (`< 0` to `<= 0`) in `sum_charges` | Adding or subtracting a zero-charge entry does not change the running total, and `-0 == 0`. |
| `conservation.rs:140`, `:143`, `:234`, `:237`, strict `< 0`/`> 0` to `<= 0`/`>= 0` | Both `primitive_column` and `verify_reaction_with_label_count` filter out zero coefficients before constructing `effective`, so no entry has numerator `0`. |
| `conservation/crnt.rs:152`, `< 0` to `<= 0` in `NetworkStructure::analyze_open` | The value comes from `.find(|x| **x != 0)`, so `0` is impossible. |
| `stoichiometry.rs:77`, `reactants.len() > 64` to `>= 64` in `balance_reaction` | Earlier guard requires `products` non-empty (`products.len() >= 1`), so when `reactants.len() == 64` the next clause `products.len() > 64 - 64` (`> 0`) already rejects with the same refusal. |
| `stoichiometry.rs:336`, `value /= common` to `*=` in `primitive_integers` | `pub(crate) primitive_integers` is only called on nullspace `ratios` where the free column has `ratios[free] == Rational::ONE`, so after scaling by the common denominator `lcm`, the free column equals `lcm` and every numerator dividing `lcm` yields `gcd(values) == 1`; dividing or multiplying by `1` is a no-op. |

## Crate 3: `fchem-admit` (all twelve source files)

Jobs: before (`j-30162926291650589`, 27 m), after (`j-30162926291651053`, 24 m). Both runs executed the full
`fchem-admit` test suite with no skipped tests and 0 timeouts.

| File | Mutants | Unviable | Before caught | Before missed (non-equiv % viable) | After caught | After equiv missed | After unargued |
|---|---:|---:|---:|---|---:|---:|---:|
| `admit/checks.rs` | 26 | 2 | 19 | 5 (5 non-equiv, 20.8 %) | 24 | 0 | 0 |
| `admit/digest.rs` | 26 | 10 | 7 | 9 (9 non-equiv, 56.2 %) | 16 | 0 | 0 |
| `admit/mod.rs` | 37 | 13 | 14 | 10 (10 non-equiv, 41.7 %) | 24 | 0 | 0 |
| `admit/render.rs` | 33 | 0 | 28 | 5 (5 non-equiv, 15.2 %) | 33 | 0 | 0 |
| `enclosure.rs` | 50 | 8 | 29 | 13 (13 non-equiv, 31.0 %) | 42 | 0 | 0 |
| `enclosure/cech_conflict.rs` | 36 | 3 | 29 | 4 (4 non-equiv, 12.1 %) | 33 | 0 | 0 |
| `enclosure/farkas.rs` | 43 | 5 | 28 | 10 (8 non-equiv, 21.1 %) | 36 | 2 | 0 |
| `policy.rs` | 15 | 7 | 4 | 4 (4 non-equiv, 50.0 %) | 8 | 0 | 0 |
| `refusal.rs` | 11 | 5 | 2 | 4 (4 non-equiv, 66.7 %) | 6 | 0 | 0 |
| `verifier/evidence.rs` | 24 | 4 | 15 | 5 (5 non-equiv, 25.0 %) | 20 | 0 | 0 |
| `verifier/mod.rs` | 80 | 12 | 57 | 11 (10 non-equiv, 14.7 %) | 67 | 1 | 0 |
| `verifier/phase_tpd.rs` | 4 | 1 | 2 | 1 (0 non-equiv, 0.0 %) | 2 | 1 | 0 |
| All 12 files | 385 | 70 | 234 | 81 (77 non-equiv, 24.4 %) | 311 | 4 | 0 |

KILL-VV-04 disposition: `fchem-admit` as a whole (24.4 % non-equivalent) and 8 of its 12 files exceeded 20 % before
hardening. All 77 non-equivalent survivors are now killed (74 public-surface tests in
`crates/fchem-admit/tests/mutation_kills.rs` and 3 unit tests in `crates/fchem-admit/src/admit/checks.rs`), covering
K-VER value/QoI bounds, canonical recipe and quantity digest framing, `names_verified` word boundaries, independent
check half-match disjointness and empty-dependency termination, Cech conflict tie-breaking indices, Farkas matrix
dimension/vertex checks, and observational provenance step and timestamp-tie gates.

### Equivalent mutants in `fchem-admit` (4)

| Mutant | Why no test can tell |
|---|---|
| `verifier/mod.rs:409`, `r.claim == *handle.claim() && r.scope == *handle.scope()` to `\|\|` in `Admitter::resolve` | `ClaimAdmissionHandle` fields (`receipt`, `claim`, `scope`) are private and issued exclusively by `Admitter::issue`, which binds one immutable `AdmissionRecord` under `receipt` with the same `claim` and `scope`. Any handle whose `receipt` exists in `self.store` therefore matches both `claim` and `scope` simultaneously; no caller can forge a handle matching one without the other. |
| `enclosure/farkas.rs:127`, `!y[i].is_zero() && !row[j].is_zero()` to `\|\|` and `:138`, `!yi.is_zero() && !d[i].is_zero()` to `\|\|` in `verify_farkas_certificate` | Pure zero-multiplication skip optimization. When either factor is `Rational::ZERO`, `checked_mul` returns `Ok(Rational::ZERO)` without overflow and `checked_add` with `Rational::ZERO` is an identity without overflow. |
| `verifier/phase_tpd.rs:42`, `tpd.hi() < 0.0` to `<= 0.0` in `verify_tpd_instability` | The last operation of `FloryHuggins::tangent_plane_distance` is `Interval::add` (loop runs at least once because `m >= 2`), whose upper bound applies `enclose_rounded_binary` -> `up_k(value, 1)` = `value.next_up()`. The unique finite `f64` whose `next_up()` equals `0.0` is `-f64::from_bits(1) = -2^-1074`. Every nonzero `Rational` input (`i128 / i128`) has magnitude `> 2^-127`, so every nonzero interaction product has magnitude `> 2^-382`, and any nonzero sum of IEEE-754 floats at that scale has magnitude `>= 2^-435 >> 2^-1074` (exact cancellation `0.0` nudges up to `+2^-1074 > 0.0`). Thus `tpd.hi() == 0.0` is unreachable over the entire input domain. |

## Crate 4: `fchem-specimen` (all twelve source files)

Jobs: before shard `0/2` (`j-30162926291651329`, 15.9 m), before `history/signature.rs` +
`observation/{provenance,scope}.rs` (`j-30162926291652486`, 14.3 m), before `observation/measurement.rs` shards
`0/2` and `1/2` (`j-30162926291653035`, 7.3 m; `j-30162926291653114`, 9.7 m; deduplicating the 14 overlapping
`history/signature.rs` mutants in shard `0/2`: 10 unviable + 4 caught); after shards `0/3`, `1/3`, and `2/3` over
the whole crate (`j-30162926291653275`, 10.0 m; `j-30162926291653349`, 13.4 m; `j-30162926291653806`, 16.5 m).
Every run executed the full `fchem-specimen` test suite with no skipped tests and 0 timeouts.

| File | Mutants | Unviable | Before caught | Before missed (non-equiv % viable) | After caught | After equiv missed | After unargued |
|---|---:|---:|---:|---|---:|---:|---:|
| `checkpoint.rs` | 60 | 14 | 36 | 10 (10 non-equiv, 21.7 %) | 46 | 0 | 0 |
| `exposure.rs` | 21 | 10 | 10 | 1 (1 non-equiv, 9.1 %) | 11 | 0 | 0 |
| `history.rs` | 18 | 3 | 15 | 0 (0 non-equiv, 0.0 %) | 15 | 0 | 0 |
| `history/signature.rs` | 70 | 23 | 31 | 16 (14 non-equiv, 29.8 %) | 45 | 2 | 0 |
| `interpretation.rs` | 45 | 18 | 22 | 5 (5 non-equiv, 18.5 %) | 27 | 0 | 0 |
| `lib.rs` | 5 | 2 | 3 | 0 (0 non-equiv, 0.0 %) | 3 | 0 | 0 |
| `observation.rs` | 32 | 19 | 9 | 4 (4 non-equiv, 30.8 %) | 13 | 0 | 0 |
| `observation/measurement.rs` | 164 | 27 | 101 | 36 (36 non-equiv, 26.3 %) | 137 | 0 | 0 |
| `observation/provenance.rs` | 25 | 12 | 9 | 4 (4 non-equiv, 30.8 %) | 13 | 0 | 0 |
| `observation/scope.rs` | 16 | 4 | 10 | 2 (2 non-equiv, 16.7 %) | 12 | 0 | 0 |
| `refusal.rs` | 13 | 5 | 6 | 2 (2 non-equiv, 25.0 %) | 8 | 0 | 0 |
| `specimen.rs` | 54 | 15 | 38 | 1 (1 non-equiv, 2.6 %) | 39 | 0 | 0 |
| All 12 files | 523 | 152 | 290 | 81 (79 non-equiv, 21.3 %) | 369 | 2 | 0 |

KILL-VV-04 disposition: `fchem-specimen` as a whole (21.3 % non-equivalent) and 6 of its 12 files exceeded 20 %
before hardening (`checkpoint.rs` 21.7 %, `history/signature.rs` 29.8 %, `observation.rs` 30.8 %,
`observation/measurement.rs` 26.3 %, `observation/provenance.rs` 30.8 %, `refusal.rs` 25.0 %). All 79
non-equivalent survivors are now killed in `crates/fchem-specimen/tests/mutation_kills.rs` (`6` tests, `0` failed,
`0` ignored, `clippy -- -D warnings` clean), covering `StateCheckpointRef` blank-reservoir and
age-reference/schema mismatch guards (`verify_chain`, `decode_fields`), `ExposureSignature::level2_at` bounds and
`max_levy_discrepancy` ordering/tie-breaking, `segment_increment` medium matching, `has_identified_between_lab_transfer`
with `Unstated` sigma, `evaluate_reference_scope` rejecting `DeclaredBracket` at `EvidenceRungTarget::ErV` for
`ClaimScope::NewLab`, `MeasurementModel` validator and `structural_identity_hash` sensitivity, `AnchorRole::Reference`
canonical round-trip, `welch_satterthwaite` effective-DoF arithmetic and zero/non-finite guards, and
`c128_l_lab_mean` / `compile_c128_l_lab_mean` variance denominators across all six `ComponentKind`s.

### Equivalent mutants in `fchem-specimen` (2)

| Mutant | Why no test can tell |
|---|---|
| `history/signature.rs:247`, `(i + 1)..d` to `(i * 1)..d` in `ExposureSignature::levy_l1_distance` | Starting `j` at `i * 1 = i` instead of `i + 1` adds only the diagonal entry `j == i`. By definition `levy_area(i, i) = (1/2) * (S^(2)_{ii} - S^(2)_{ii}) == 0` identically for every signature, so `|0 - 0| == 0` adds zero to the L1 sum. |
| `history/signature.rs:268`, `(i + 1)..d` to `(i * 1)..d` in `ExposureSignature::max_levy_discrepancy` | Same diagonal entry `j == i` where `mag == |0 - 0| == 0`, which is skipped by `if mag > zero` and can never replace `best`. |

## What this does not show

- A mutation score measures the tests against the tool's operators only. A wrong constant, or a transcription
  error in a pack's values, is not sampled here; the pack's values have their own checks.
- The equivalence arguments are a reading of the code, not a machine check.
- Every commit in this repository carries one git identity, so the history cannot show that the auditor is
  independent of the gates' authors, as KILL-VV-04 asks.
- Two crates (`fchem-formulation` `basis/weighed` + `recipe`, and `fchem-claim`) are not yet completed in this
  table and remain in progress under FW-60.03.
