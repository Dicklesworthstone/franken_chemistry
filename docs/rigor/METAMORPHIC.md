# Changing the input while preserving the result

FW-60.05 exercises the Rust operations behind five site calculators. Each row names the input change,
the expected result and a fault the comparison must expose. The tests use synthetic inputs. None
establishes a material property or checks which WebAssembly binary a deployment serves.

| Operation | Expected relation | Counterexample exercised |
|---|---|---|
| Formula | Reorder groups and reaction species without changing the elemental balance. Expand CuSO₄·5H₂O to CuSO₉H₁₀, then permute the element terms without changing the parsed counts. | A builder that preserves input order in the balance key, or a dropped water multiplier. |
| Molar mass | Equivalent hydrates give identical exact endpoints and binary enclosures. Conversion from g/mol through kg/mol and back preserves both rational endpoints. | A gram value marked as kilograms, or a formula with just one water in place of the whole adduct. |
| Weighing | Scaling masses, readings and offsets together preserves the verdict and conflict slots. Renaming slots preserves the verdict. Adding a slot or narrowing a reading cannot restore feasibility. Widening the calibration box cannot break it. | A fixed gram tolerance, dropping the last slot by name, inspecting only four slots, testing midpoints alone or fixing the scale at the lower bound. |
| Exposure history | Streaming either grouping of three chunks gives the same ordered sequence and id as direct construction. Reversal preserves the id exactly for palindromes in the corpus. | A total-duration key loses order. Coalescing consecutive identical segments loses an exposure. |
| Admission | An admitted g/mol claim can be converted by an explicit SI conversion and admitted under its own definition. The original handle stays scoped to its original definition. | Submitting the gram certificate unchanged for either kilogram definition, or resolving the old handle with the new query. |

## Reproduce the checks

Run from the workspace root through the RCH shim. The seeded tests accept `FCHEM_TEST_SEED` for replay.

```sh
cargo test --locked -j 1 -p fchem-formula -p fchem-elements -p fchem-formulation \
  -p fchem-admit -p fchem-specimen --test cg3_01 --test cg3_04 --test weighed_feed \
  --test mass_relations --test exposure_history --test history_relations -- --test-threads=1
```

The existing [CG3-01](../../crates/fchem-formula/tests/cg3_01.rs) and
[CG3-04](../../crates/fchem-elements/tests/cg3_04.rs) cover permutation and SI conversion.
[Mass and admission](../../crates/fchem-admit/tests/mass_relations.rs) exercise 512 hydrates
and 512 unit changes. Exact equality applies to the rational endpoints. Successive outward
rounding can widen the binary interval, so the conversion claim uses its own recomputed certificate.

[Weighing](../../crates/fchem-formulation/tests/weighed_feed/relations.rs) uses 5,000 cases per relation
and checks the number satisfying each premise. A different conflict can be selected after renaming slots.
[History](../../crates/fchem-specimen/tests/history_relations.rs) exercises 512 chunk triples alongside
the [segment and encoding tests](../../crates/fchem-specimen/tests/exposure_history.rs).
