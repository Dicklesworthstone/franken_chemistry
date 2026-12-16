# Mutation audit (FW-60.03, KILL-VV-04)

A mutation tool changes one thing at a time in the source (an operator, a comparison, a return value, a match
arm), rebuilds, and runs the tests. A mutant the tests still pass on is behaviour that no test pins down.
KILL-VV-04 sets the line: more than 20 % non-equivalent survivors in a gated family means that family's planted
sets get redesigned.

## Scope of this run

Audited: three files of `fchem-elements`, the code under the `standard-atomic-weight-interval` and
`molar-mass-enclosure` statements.

- `src/exact.rs`: exact rationals and rational intervals.
- `src/molar_mass.rs`: the molar-mass enclosure and its outward rounding to `f64`.
- `src/table.rs`: the loader for the pinned CIAAW atomic-weight pack.

The tests are `fchem-elements`' own test targets, which is what `cargo mutants -p fchem-elements` runs.

Not audited yet, so FW-60.03 stays open: the rest of `fchem-elements`, and `fchem-formula`, `fchem-admit`,
`fchem-formulation` (`basis/weighed`, `recipe`), `fchem-specimen` and `fchem-claim`.

## Tool and command

cargo-mutants 27.1.0, MIT licence (in `allowed_spdx` of `registries/licences.toml`; it is a tool, not a
dependency of any crate, so it needs no registry entry). crates.io checksum
`07072e7bcdeb425d5e5fdbfd9f15a2c749e23cb2edf5ef40aee5876760ae1cf9`. Each job installs it with
`cargo install cargo-mutants --locked` under `target/` in the job's own tree.

`planning/tools/mutation_audit.sh` runs one shard as one rch job:

```sh
rch exec --job --require-remote -- sh planning/tools/mutation_audit.sh K/4 fchem-elements \
  crates/fchem-elements/src/exact.rs crates/fchem-elements/src/molar_mass.rs crates/fchem-elements/src/table.rs
```

for K = 0 to 3. Inside, that is
`cargo mutants -p fchem-elements -f FILE... --in-place --no-shuffle --shard K/4 --timeout-multiplier 3`.
In-place runs test one mutant at a time. The unmutated baseline built in 1 s to 370 s, depending on what the
worker had cached, and its tests ran in 5 s to 7 s.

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

The 12 still missed are exactly the 12 argued equivalent above, and all 40 targeted survivors are caught. The whole
`fchem-elements` suite passes with the new file (87 tests in 21 test binaries), and
`cargo clippy -p fchem-elements --all-targets -- -D warnings` is clean.

## What this does not show

- A mutation score measures the tests against the tool's operators only. A wrong constant, or a transcription
  error in the pack's values, is not sampled here; the pack's values have their own checks in `tests/table.rs`.
- The equivalence arguments are a reading of the code.
- The same agent session ran the audit and wrote the killing tests. Every commit in this repository carries one
  git identity, so the history cannot show that the auditor is independent of the gates' authors, as KILL-VV-04
  asks.
- Three files of one crate. The other crates FW-60.03 names are not audited.
