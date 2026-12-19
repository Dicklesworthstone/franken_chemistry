# fchem-formula

## Purpose and layer

L1 (crate 2, Alembic, WP-01; BD-034): parse the plan's §13.2 formula grammar into exact composition and charge,
emit element-by-species matrices, charge vectors and species labels in canonical order, and balance reaction sets
through FrankenSim's checker unchanged, for the SR0 `J0-network` stoichiometry stage.

Journey step served: J0-network stoichiometry stage (J-B-01, `stoichiometry`).

## Public types and semantics

`Formula` contains a sorted map of `Atom` to positive `i128` count and an `i128` net charge.
`Atom` preserves its optional positive `u16` isotope label. Inputs use conventional element symbols, positive
integer counts, nested `()`/`[]` groups, explicit isotope labels `[mass_number]Symbol`, middle-dot adduct parts
and optional sign-first charge. Charges apply to each adduct part; its multiplier scales charge and atoms. A `[`
immediately followed by a digit is an isotope label; otherwise it opens a group.

Canonical strings order elements by atomic number, then isotope label with unlabelled atoms first.
Groups and adduct parts are flattened because this identity represents composition, not bonds.

- `Formula` is `Canonical` (fchem-elements §30.1 codec, kind `formula`, v1); `Formula::id()` is its
  `Id<FormulaKind>` (`fchem:formula:<hex64>`) and `species_id()` the fs-qty `SpeciesId` `fchem.formula.<hex64>`.
  Decoding accepts only values the parser produces.
- `matrix::CompositionMatrix::build(&[Formula])`: elements by atomic number, species by id (equal compositions
  merge), `i128` columns and charges; `elemental_matrix()`, `charge_vector()` and `species_ids()` give the fs-qty
  views, which re-sort their own axes by id text with the values. Isotope-labelled formulas refuse (an element column
  would erase the label). `Canonical` (kind `formula-matrix`, v1).
- `conservation::verify_reaction` and `verify_reaction_set`: per reaction, equal compositions combine, zero terms
  drop, rational coefficients scale by their exact LCM to primitive integers; one shared species basis; FrankenSim's
  `verify_conservation` proves `A·N = 0` and `zᵀ·N = 0`. Polymers balance at functional-group or repeat-unit level;
  counts are integers by type, so Mn or DPn is never rounded into a count.
- `Formula::neutral_element_counts()`: the bridge to fchem-elements interval molar mass. It refuses labelled atoms and
  charged formulas rather than drop the label or the electron-mass term.
- `Formula::from_counts`: builds a validated composition directly from positive `Atom` counts and net charge.
- `stoichiometry::balance_reaction`: exact checked-`Rational` Gaussian elimination solver returning unique primitive
  positive reactant and product coefficients verified through `conservation::verify_reaction_with_label_count`
  (including explicit nuclide label preservation). Each side retains the caller's order. Duplicate compositions,
  ambiguous coefficient ratios, zero coefficients and species on the wrong side refuse; no participant is dropped
  or moved. Ordinary balances use exactly `verify_reaction`'s canonical certificate.
- `conservation::verify_reaction_with_label_count`: the explicit isotope-aware entry point, checking every declared
  label independently before the upstream element-and-charge proof. Labelled atoms do not merge with ordinary
  atoms; nuclide existence and mass are not inferred. If labelled spectators cancel to an ordinary net reaction,
  the ordinary canonical certificate is preserved. The ordinary `verify_reaction` and `verify_reaction_set` APIs
  continue to refuse isotope-bearing input.

- `conservation::crnt::NetworkStructure::analyze`: for up to 128 named species and 256 directed reactions, checks that
  each reaction keeps every element, isotope label and the charge, then returns an exact integer basis of all linear
  conservation laws, the complexes, linkage classes and rank, weak reversibility and Feinberg's deficiency.
  Isomers stay distinct. `mass_action_verdict` states the deficiency-zero theorem, whose premise is mass-action
  kinetics for every reaction: exactly one equilibrium per set of conserved totals, locally stable; no positive
  equilibrium; or not decided. It never says that every start reaches the equilibrium.
  `analyze_open` does the same with chosen species held at fixed amounts, such as water in humid air. Held species
  still count in every balance; the laws and the verdict are about the others. A refused reaction lists every element,
  isotope label and charge it changes, and a network over the limits refuses `FCHEM-NUM-OVERFLOW`.

The runnable `formula` example exposes parsing, manual signed-coefficient `--reaction` verification, and
`--balance REACTANT [REACTANT ...] --to PRODUCT [PRODUCT ...]`. Balance mode emits `fchem.balance.v1` with
positive primitive coefficient strings, canonical formulas on the original sides, the certificate and the count
of preserved isotope labels. All outputs are unadmitted; success/help exit 0 and a typed refusal exits 2.

Identity and algebraic bookkeeping mint no colour, physical observation, empirical validation or operation grant. A
certificate is an exact algebraic fact; it becomes `Verified` only through `fchem-admit` (BD-050).

## Invariants

Every input byte must be consumed. No partial parse escapes on failure. All count and charge arithmetic is checked.
No floating-point values, implicit atoms, noninteger counts or chemical corrections enter the parser.
Every successful canonical rendering round-trips under the same parser limits.
Input and canonical output are at most 16 KiB; nesting is at most 64 group levels.
Matrix, labels, charges and the balance verdict (including a refusal's text) do not depend on the order of groups
within a formula or of terms within a reaction.

## Error model

| Canonical code | Meaning and repair |
|---|---|
| `FCHEM-ID-FORMULA-SYNTAX` | Invalid grammar, invalid UTF-8, zero atom count, a count or hydrate-part multiplier spelled with a leading zero (`C02` is more often a mistyped CO2 than two carbons, `CuSO4·05H2O` may be a mistyped `·0.5H2O`; fchem-xcheck refuses both; FW-58.03) or resource-bound violation; correct the named byte/construct or provide a bounded formula. |
| `FCHEM-ID-UNKNOWN-ELEMENT` | Unsupported symbol; supply the conventional case-sensitive symbol. Also: a labelled atom asked for a standard-atomic-weight molar mass (isotope masses are BD-551's). |
| `FCHEM-NUM-OVERFLOW` | Integer arithmetic/encoding or isotope label exceeds its representable range; provide a representable exact composition, never rounded counts. |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | Reaction stoichiometry fails exact elemental/charge closure, with the element and reaction named (`element H does not balance in reaction-0000: …`); an isotope-bearing matrix or reaction; a charged formula asked for neutral counts; malformed canonical bytes. Correct the named imbalance or input. |

`SO4-2` has four oxygens and charge minus two. `SO42-` has forty-two oxygens and charge minus one.
`[Cu(NH3)4]+2` is a singly counted complex; `[Cu(NH3)4]2+` doubles its atoms and has charge plus one.
These follow the normative grammar literally; the parser never infers a presumed intended charge.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

Rows follow §45.5 (CG5-01); integer only. Portability is the ISA set the tests were shown on; the typed
`DeterminismClass` is BD-604's, so these rows are text.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `Formula::parse`, `parse_bytes`, `FromStr`, `atoms`, `charge`, equality | ExactValue | none | cross-isa | none | shown: rch worker ISA (see run log) |
| `Formula::canonical`, `Display` (the canonical writer) | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `Formula::id`, `species_id`, `Canonical` encode/decode | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `Formula::neutral_element_counts` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `CompositionMatrix::build`, accessors, `elemental_matrix`, `charge_vector`, `species_ids`, `id`, `Canonical` encode/decode | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `verify_reaction`, `verify_reaction_set`, `verify_reaction_with_label_count` (the balance verdict) | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `stoichiometry::balance_reaction` (the exact rational solver) | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `conservation::crnt::NetworkStructure::{analyze, analyze_open}` and accessors | ExactValue | none | cross-isa | none | x86_64 Linux (rch) |

## Cancellation behavior

Synchronous, bounded-by-construction kernels. No runtime, tasks, I/O or detached work. Parsing is bounded by the
input/output size and group-depth limits; matrices by 512 species; reaction sets by 512 reactions of 512 terms.
Coefficient solving accepts at most 64 total species and 16,384 dense rational cells, and spends at most 1,000,000
checked rational operations during elimination. The CLI additionally bounds total argument text to 1 MiB and
refuses malformed or repeated side separators before attempting a balance.

## Unsafe boundary

First-party source forbids unsafe code. Standard-library allocation and the pinned FrankenSim dependencies are
the underlying trusted boundary; no FFI or subprocess is introduced.

## Feature flags

None. The strict grammar and arithmetic checks cannot be disabled.

## Conformance tests

Each row names its gate, planted defect and the planted and honest tests (`file::function` under `tests/`).
`tests/contract_readback.rs` fails if a row is missing or names a test that does not exist (§48.2).

| Gate | Planted defect | Planted tests | Honest tests |
|---|---|---|---|
| G-VV-CG0-01 | PD-13: the urethane step missing one H, refused with the element named (PD-14's polymer arm is BD-038's entry in `fchem-polymer`) | `cg0_01::cg0_01_planted_pd13_missing_hydrogen_refuses_naming_h` | `cg0_01::cg0_01_honest_balanced_urethane_step_certifies` |
| G-VV-CG3-01 | PD-540: an order-dependent `ElementalMatrix` or `SpeciesId` under formula-term permutation (formula part) | `cg3_01::cg3_01_planted_pd540_order_dependent_builder_is_detected` | `cg3_01::cg3_01_honest_outputs_are_bitwise_identical_over_1000_permutations` |

Also: hand-worked fixtures for every grammar construct and refusal (`grammar`, `formulas`), matrix order and views
(`matrix`), LCM scaling and reaction sets (`balance`), fuzz and round-trip properties (`properties`), and the
`J0-network` stoichiometry e2e (`e2e_j0_network_balance`). `stoichiometry_balance` checks independently derived
combustion and ionic-redox coefficients against the older conservation verifier, side-permutation invariance,
ordinary-certificate identity after labelled spectator cancellation, and multi-label preservation with an
erasure defect. `formula_cli` exercises the actual runnable parser and renderer, including the solved coefficients,
manual-certificate parity, isotope scope, ambiguity and wrong-side refusals, and bounded malformed inputs.
`reaction_network` checks the network structure against published and hand-worked networks, an independent rank
modulo a prime on 500 random networks, a foaming step that drops its CO2, and simulated mass-action kinetics.
`crnt_deficiency` checks ester hydrolysis, irreversible foaming, two deficiency-one networks and planted leaks.

## No-claim boundaries

No molecular graph, physical plausibility, purity, isotope mass, equilibrium, kinetics or admission is inferred.
Isotope labels are preserved syntactically, not validated against a nuclide list (the convention check is BD-551's).
`SpeciesId` labels used in a matrix name compositions, not physical specimens or molecules (isomers share one).
Formula equality states equal composition and charge, not equal molecule or sample. Molar mass is fchem-elements';
this crate only supplies neutral, unlabelled counts. The `gate_evidence` registry record and journey qualification
remain separate from these kernel tests. A later admitted claim requires its own evidence.
