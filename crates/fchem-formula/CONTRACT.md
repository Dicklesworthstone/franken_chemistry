# fchem-formula

## Purpose and layer

L1: parse the plan's §13.2 formula grammar into exact composition and charge for the SR0 `J0-network`
stoichiometry stage. Construction belongs here; conservation proofs use FrankenSim's checker unchanged (BD-034).

## Public types and semantics

`Formula` contains a sorted map of `Atom` to positive `i128` count and an `i128` net charge.
`Atom` preserves its optional positive `u16` isotope label. Inputs use conventional element symbols, positive
integer counts, nested `()`/`[]` groups, explicit isotope labels `[mass_number]Symbol`, middle-dot adduct parts
and optional sign-first charge. Charges apply to each adduct part; its multiplier scales charge and atoms.

Canonical strings order elements by atomic number, then isotope label with unlabelled atoms first.
Groups and adduct parts are flattened because this identity represents composition, not bonds.
Identity and algebraic bookkeeping mint no colour, physical observation, empirical validation or operation grant.

`mass::molar_mass` computes the exact sum of input table intervals times positive atom counts for neutral formulas. Its receipt binds the canonical formula, isotope convention, version and raw-byte fingerprint of each used table. Labelled and unlabelled sites have distinct lookup rules. Checked arithmetic refuses on overflow.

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
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Reaction stoichiometry fails exact elemental/charge closure; correct the named imbalance. |

`SO4-2` has four oxygens and charge minus two. `SO42-` has forty-two oxygens and charge minus one.
`[Cu(NH3)4]+2` is a singly counted complex; `[Cu(NH3)4]2+` doubles its atoms and has charge plus one.
These follow the normative grammar literally; the parser never infers a presumed intended charge.

## Determinism class

| Operation | Class | Scope |
|---|---|---|
| Formula parsing, construction from positive atom counts, lookup, equality and canonical rendering | C0 | Exact checked integers; cross-ISA |
| Conditional neutral-formula molar mass | C0 | Exact rational interval over the supplied tables and isotope convention |
| Reaction construction and FrankenSim conservation check | C0 | Exact checked integers; cross-ISA |

## Cancellation behavior

Synchronous, bounded-by-construction kernels. No runtime, tasks, I/O or detached work. Parsing is bounded by the
input/output size and group-depth limits; an over-limit request refuses before returning a formula.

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

## No-claim boundaries

No molecular graph, physical plausibility, purity, equilibrium, kinetics or admission
is inferred. Isotope labels are preserved syntactically, not validated against a nuclide-mass database.
`SpeciesId` labels used in a matrix are not physical specimen identifiers. Formula equality states equal
composition and charge, not equal molecule or sample. Full upstream source admission, claim/gate registry and
journey qualification remain separate from these kernel tests. A later admitted claim requires its own evidence.
