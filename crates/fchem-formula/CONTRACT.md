# fchem-formula

## Purpose and layer

L1: parse the plan's §13.2 formula grammar into exact composition and charge for the SR0 `J0-network`
stoichiometry stage. Construction belongs here; element and charge proofs use FrankenSim's checker unchanged (BD-034).

## Public types and semantics

`Formula` contains a sorted map of `Atom` to positive `i128` count and an `i128` net charge.
`Atom` preserves its optional positive `u16` isotope label. Inputs use conventional element symbols, positive
integer counts, nested `()`/`[]` groups, explicit isotope labels `[mass_number]Symbol`, middle-dot adduct parts
and optional sign-first charge. Charges apply to each adduct part; its multiplier scales charge and atoms.

Canonical strings order elements by atomic number, then isotope label with unlabelled atoms first.
Groups and adduct parts are flattened because this identity represents composition, not bonds.
Identity and algebraic bookkeeping mint no colour, physical observation, empirical validation or operation grant.

`mass::molar_mass` computes the exact sum of input table intervals times positive atom counts for neutral formulas. Its receipt binds the canonical formula, isotope convention, version and raw-byte fingerprint of each used table. Labelled and unlabelled sites have distinct lookup rules. Checked arithmetic refuses on overflow.

For a net reaction, `conservation::verify_reaction` checks each explicit (element, mass number)
residual in checked `i128` arithmetic using the primitive signed coefficients. It also sums all isotope
classes of each real element into FrankenSim's elemental matrix and checks net charge. Together these
checks conserve the remaining unlabelled population of every element. No isotope abundance, nuclide existence
or atom mapping is inferred. `verify_reaction_with_label_count` additionally reports how many distinct
labels occurred after duplicate and spectator cancellation.

The certificate binds the isotope-sensitive species IDs, coefficients, total elemental matrix and charge.
Labelled reactions carry the reaction identifier `reaction-declared-isotopes-v1` to identify the adapter's
extra check. The underlying FrankenSim verifier checks the element and charge projections. A net reaction
with no explicit labels retains the original `reaction` identifier and certificate bytes. At most 512 terms,
118 × 512 dense element cells and 1,024 distinct sparse label residuals are admitted.

`balance::balance_reaction(reactants, products)` constructs the unique strictly positive primitive integer
coefficient vector for the caller's declared formulas and sides. It requires a one-dimensional conservation
nullspace, including charge, and uses checked exact `Rational` elimination. Formula columns are sorted by their
canonical composition strings before elimination; atom rows follow atomic number and the charge row comes last.
Every candidate passes through `conservation::verify_reaction`, which invokes FrankenSim's unchanged exact checker.
The immutable `BalancedReaction` retains each side in caller order, positive coefficients whose joint greatest common
divisor is one, and that checker's certificate. Input permutations preserve the coefficient mapping, certificate and
arithmetic refusals. No formula is dropped or moved between sides to make a balance succeed.

Composition identity includes charge. Duplicate compositions, alternate spellings of the same composition,
cross-side spectators and identity equations refuse in automatic mode. The supplied-coefficient verifier retains
its existing duplicate-combination semantics. The solver assigns a separate row to each declared element and mass-number pair. It checks the 1,024-label cap and a 16,384-cell matrix budget, including the charge row, before allocation. Molar masses are unnecessary for this count-based calculation.

## Runnable interface

The native Rust example supports formula parsing, conditional molar mass, verification of supplied signed
coefficients and automatic balancing in process. It writes one JSON line and returns status 0 for success/help or
2 for a typed refusal. Automatic output uses `fchem.balance.v1`, exact decimal integer strings, canonical formulas
on each side in input order, the full certificate hash, `colour: null`, `authority: unadmitted` and no grants.

```bash
cargo run --locked -p fchem-formula --example formula -- --balance C2H6 O2 --to CO2 H2O
cargo run --locked -p fchem-formula --example formula -- --balance 'MnO4-' 'Fe+2' 'H+' --to 'Mn+2' 'Fe+3' H2O
cargo run --locked -p fchem-formula --example formula -- --balance 'CuSO4·5H2O' --to CuSO4 H2O
cargo run --locked -p fchem-formula --example formula -- --reaction -2 H2 -1 O2 2 H2O
```

These produce, respectively, coefficients `2, 7 → 4, 6`; `1, 5, 8 → 1, 5, 4`; `1 → 1, 5`; and the existing
supplied-coefficient conservation certificate. No equation's physical feasibility or reaction rate is asserted.

## Invariants

Every input byte must be consumed. No partial parse escapes on failure. All count and charge arithmetic is checked.
No floating-point values, implicit atoms, noninteger counts or chemical corrections enter the parser.
Every successful canonical rendering round-trips under the same parser limits.
Input and canonical output are at most 16 KiB; nesting is at most 64 group levels.

## Error model

| Canonical code | Meaning and repair |
|---|---|
| `FCHEM-ID-FORMULA-SYNTAX` | Invalid grammar, invalid UTF-8, zero atom count or resource-bound violation; correct the named byte/construct or provide a bounded formula. |
| `FCHEM-ID-UNKNOWN-ELEMENT` | Unknown element symbol or missing mass-table row for the specified element or nuclide. |
| `FCHEM-ID-ISOTOPE-CONVENTION` | Supply an applicable table and isotope declaration for a neutral formula. |
| `FCHEM-NUM-OVERFLOW` | Integer arithmetic/encoding or isotope label exceeds its representable range; provide a representable exact composition, never rounded counts. |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Element, declared isotope or charge imbalance, a resource limit, duplicate composition, or absence of a unique positive solution. Inspect the named imbalance or supply independently justified coefficients. |

`SO4-2` has four oxygens and charge minus two. `SO42-` has forty-two oxygens and charge minus one.
`[Cu(NH3)4]+2` is a singly counted complex; `[Cu(NH3)4]2+` doubles its atoms and has charge plus one.
These follow the normative grammar literally; the parser never infers a presumed intended charge.

## Determinism class

| Operation | Class | Scope |
|---|---|---|
| Formula parsing, construction from positive atom counts, lookup, equality and canonical rendering | C0 | Exact checked integers; cross-ISA |
| Conditional neutral-formula molar mass | C0 | Exact rational interval over the supplied tables and isotope convention |
| Reaction construction and FrankenSim conservation check | C0 | Exact checked integers; cross-ISA |
| Automatic reaction balancing | C0 | Canonically ordered checked rational elimination and primitive integer scaling, followed by the same upstream check; cross-ISA |

## Cancellation behavior

Synchronous, bounded-by-construction kernels. No runtime, tasks, I/O or detached work. Parsing is bounded by the
input/output size and group-depth limits; an over-limit request refuses before returning a formula.
Automatic balancing accepts at most 64 total species, each already subject to the formula bounds, and at most
1,000,000 checked rational operations during elimination. With unlabelled atoms there are at most 118 element rows
plus charge. Scaling and the final certificate check also use checked `i128`; a representable null vector never
bypasses an overflow in the upstream proof. The CLI retains its 1 MiB total argument envelope.

## Unsafe boundary

First-party source forbids unsafe code. Standard-library allocation and the pinned FrankenSim dependencies are
the underlying trusted boundary; no FFI or subprocess is introduced.

## Feature flags

None. The strict grammar and arithmetic checks cannot be disabled.

## Conformance tests

Hand-worked integer fixtures cover water, calcium hydroxide, a coordination complex, hydrates and isotopes.
Tests cover every integer arithmetic path, malformed input, canonical round-trips, group/adduct permutations,
extreme signed charge and deterministic bounded arbitrary-byte input. Reaction tests use the upstream checker
and include the balanced urethane step versus the missing-hydrogen planted defect (PD-13).

`tests/balance.rs` independently fixes the expected primitive coefficients for combustion, permanganate/iron
redox, hydrates, a multielement redox reaction and urethane formation. It checks all 36 side permutations of the
six-species ionic reaction, alternate formula spellings, caller-order reconstruction, ambiguous/no-solution/
wrong-side/unused-species refusals, duplicate and isotope boundaries, the species cap, exact `i128` boundary
coefficients, denominator overflow, and a candidate that must be rejected by the upstream proof's overflow.
`tests/formula_cli.rs` exercises the actual automatic-mode parser, one-line rendering, coefficients and certificate,
help and refusal paths in process; the existing parsing, mass and supplied-coefficient tests remain in place.
These kernel regressions support BD-034.03/.04/.06 and do not close the full journey or admission gates.

## No-claim boundaries

No molecular graph, physical plausibility, purity, equilibrium, kinetics or admission
is inferred. Isotope labels are preserved syntactically, not validated against a nuclide-mass database.
`SpeciesId` labels used in a matrix are not physical specimen identifiers. Formula equality states equal
composition and charge, not equal molecule or sample. Full upstream source admission, claim/gate registry and
journey qualification remain separate from these kernel tests. A later admitted claim requires its own evidence.
