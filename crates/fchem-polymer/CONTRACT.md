# fchem-polymer

## Purpose and layer

L1, M0, crate 5 (Alembic group, WP-02; moved M1 -> M0 by ADR-016.1; BD-037, BD-038): PolymerSpec, MWD with basis,
polymer architecture, network records and BigSMILES subset (D-009).

Its fchem edges are `fchem-molgraph` (repeat units and end groups are its graphs; §44.2 row 5) and the L0 crate
`fchem-elements` for the §30.1 codec, `Id<K>` and exact `Rational`/`RationalInterval` (§44.2 row 1; OPEN-SUB-07),
which molgraph already reaches through `fchem-formula`.

Journey step served: `J-B-01 / J0-network identity stage`: `tests/e2e_j0_network_identity.rs` builds the polyol-class
ingredients' `PolymerSpec` records from repeat-unit graphs, validates each MWD and logs each `PolymerSpecId`.

Module families: [ambiguity, architecture, bigsmiles, microstructure, mwd, network, polymer, record, refusal, spec].

## Public types and semantics

- `RepeatUnit::new(molecule, sites)` / `EndGroup::new`: a perceived `fchem_molgraph::Molecule` whose `*` vertices are
  each typed `SiteType::{Dollar, Lt, Gt}` (BigSMILES `$`, `<`, `>`); a repeat unit has at least two sites, an end
  group exactly one, and every site is terminal (one single bond to an atom). `key()` is the canonical `MoleculeId`
  of the graph with 1, 2 or 3 pendant `*` markers on each site by type, so it is invariant under atom order.
- `Architecture::{Linear, Branched, Star(StarArms), NetworkPrecursor(FunctionalityDistribution)}`: star arms ≥ 3; the
  functionality distribution maps each f ≥ 1 to an exact fraction > 0, the fractions summing exactly to 1. Linear
  requires every unit to be bifunctional.
- `Mwd::new(basis, form)`: `MwdBasis::{Number, Weight}`; `MwdForm::Parametric { family, moments }` (Flory–Schulz or
  Schulz–Zimm with `Moments::{MnMw, MnDispersity}` as stated) or `MwdForm::Tabulated { trace, calibration }` (a
  `GpcTrace` of exact (M, amount) points and a `CalibrationBasis::{Conventional, Universal, Absolute}`). A trace's
  Mn and Mw are computed exactly on its basis. `MolarMass` and `Dispersity` are exact rationals or rational
  intervals (`Value`); there is no integer or float constructor. `named_assumption()` prints the parametric family.
- `MwdRecord::into_mwd`: the input-record path with optional fields; it refuses what `Mwd::new` cannot be given.
- `PolymerSpec::new(units, architecture, end_groups, mwd)`; `EndGroups::{Unstated, Stated(..)}`. `id()` is the
  `PolymerSpecId` (`Id<polymer>`, §30.2) over `content()`, the `PolymerSpecContent`: sorted unit keys, the
  architecture, sorted end-group keys or unstated, and the MWD artefact with its basis, under whichever of the stated
  typing and the global `<`/`>` swap encodes smaller. Display `fchem:polymer:<hex64>`.
- `Microstructure` (BD-552.05): `SequenceArchitecture::{Unknown, Block, Alternating, Gradient, Statistical}`;
  `TacticityCorrelations::{Unknown, Dyads(DyadFractions), Triads(TriadFractions)}`; and
  `BranchLengths::{Unknown, NoBranches, NumberFractions(BranchLengthDistribution)}`. Dyad and triad number fractions
  lie in [0, 1] and sum to exactly one. Triads retain separate `mm`, mixed (`mr` or `rm`, counted once) and `rr`
  fractions; a dyad average never supplies a triad correlation. Branch lengths are positive repeat-unit counts with
  positive number fractions summing to one; duplicate bins refuse and insertion order does not affect identity.
- `PolymerSpec::with_microstructure` validates the declaration against explicit topology and returns a spec with all
  three fields hashed. A linear topology refuses a nonempty branch population; a branched or star topology refuses
  `NoBranches`. Other scientific completeness is not inferred or certified. The four-argument constructor means
  three declared unknowns and retains the original `org.franken-chemistry.polymer.v1` bytes and IDs. A declaration
  with any stated field uses `v2`, whose record contains all three tags, including unknowns. `PolymerSpecContent`
  decodes both versions without migration; an all-unknown v2 record, wrong kind/version, missing field or trailing
  bytes refuses. `codec::domain_tag_for(content)` reports its actual version; `domain_tag::<PolymerSpecContent>()`
  names the latest schema. Existing v1 receipts and records remain valid and unchanged.
- `NetworkModelRecord::new(model, support, estimator, receipt)` and `id()` (`NetworkModelId`, `Id<network>`): an
  output record (model, the `SupportRef` set of input identities, estimator, `EnsembleReceipt`). No design input in
  this crate accepts one (DR-X1-6).
- `parse_bigsmiles(text) -> BigSmiles` and `BigSmiles::into_spec(architecture, mwd)`: the subset is one stochastic
  object `{[t] unit, …; end, … [t]}` with positional terminals `[]`, `[$]`, `[<]`, `[>]`, explicit SMILES end
  fragments outside the braces, and descriptors `[$]`, `[<]`, `[>]` single-bonded to atoms; units are read by
  `fchem_molgraph::parse_smiles`. The string supplies graph content only; MWD and architecture are arguments.
- `RepeatUnit::from_psmiles(molecule)`: the PSMILES path of G-WEDGE-00 row 4 (BD-039). `molecule` is a PSMILES as
  `fchem_molgraph::read_smiles` reads it; its two `*` sites are typed head to tail, the first in text order `[<]` and
  the second `[>]`, because a PSMILES joins the second site of one unit to the first site of the next. Every failure
  is a typed `Refusal`: a site count other than two, or a site not single-bonded to one atom (a double-, triple- or
  quadruple-bond descriptor, outside the M0 subset as on the BigSMILES path), refuses `FCHEM-IO-BIGSMILES-DESC`;
  `FCHEM-IO-GRAPH-SIZE-CAP` passes through. It mints no `PolymerSpecId`: that hashes an MWD artefact, which a
  PSMILES does not carry.
- Model outputs elsewhere are `Estimated`; this crate holds identities and validated inputs, carries no colour and
  mints nothing (`Verified` and `Validated` are minted only in `fchem-admit`, §6.0).

## Invariants

- INV-ID-91 / CG0-12: no public API returns a distribution from moments alone (`src/mwd.rs` `compile_fail,E0599`
  doctest); a moments-only record refuses. Mw ≥ Mn ≥ 10 g/mol and Đ ≥ 1 hold for every `Mwd`, in exact or
  interval arithmetic; a smaller molar mass refuses as a likely kDa entry (fc-bd-001-ni7ah).
- CG0-01 (PD-14): Mn is never an integer (`src/mwd.rs` `compile_fail,E0308` doctest) and never rounded.
- INV-ID-09: `PolymerSpecId` and `NetworkModelId` are full 32-byte ids over schema-tagged §30.1 encodings; decoding is
  strict (unsorted sets, point intervals encoded as intervals, unknown tags, a wrong unit and invalid content refuse).
- `PolymerSpecId` changes with every hashed field and is invariant under atom order, unit and end-group order and the
  global `<`/`>` swap; equal Mn/Mw from different artefacts never collapse.
- INV-ID-90 / G-ID-90(a), polymer arm: equal repeat units and Mn/Mw never collapse block versus alternating
  sequences. Unknown, dyad and triad declarations, and different branch populations stay distinct. No graph parser
  silently fills any of these fields; updating a declaration creates a different versioned content identity.
- INV-RUNG-07: no property is inferred; DR-X1-6: a network record is an output, never an action.

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-IO-MWD-INVALID` | Mn ≤ 0; Mw < Mn; Đ < 1 (PD-21); a missing basis (record without basis, trace without calibration, blank calibration text); a moments-only record (INV-ID-91); a trace that is empty, has non-increasing or non-positive masses, negative or all-zero amounts; stated moments that do not enclose a trace's exact moments; a trace given a family | supply the measured trace with its calibration basis, or the supplier's Mn with Mw or Đ and a named parametric family; correct the moments |
| `FCHEM-IO-BIGSMILES-DESC` | a descriptor outside `[$]`, `[<]`, `[>]` (indexed, ladder, placeholder, `*`), a mismatched descriptor (no partner in the units), wrong descriptor counts, a non-single descriptor bond, missing terminals, zero or several stochastic objects, non-ASCII text | write one stochastic object in the subset, or build the `PolymerSpec` from repeat-unit graphs |
| `FCHEM-IO-BIGSMILES-DESC` (PSMILES path) | `RepeatUnit::from_psmiles`: a PSMILES with other than two `*` sites, or a site joined by `=`, `#` or `$` (a multiple-bond descriptor) or to more than one atom | verify both attachment sites and preserve their bond orders. Only for more than two terminal, single-bonded sites, use `RepeatUnit::new` with an explicit type for each site. Neither constructor accepts a multiple bond to a site. |
| passed through | `FCHEM-IO-SMILES-*` and `FCHEM-IO-GRAPH-SIZE-CAP` from `fchem-molgraph` (a unit's SMILES, or a typed key over 200 heavy atoms); `FCHEM-NUM-OVERFLOW` from exact arithmetic on a trace | as the passed-through refusal's `next_actions` |

`SpecError` reports API-construction errors (site typing, counts, duplicates, architecture and record fields) without
a minted code; §29.6 has none for them. Every `Refusal` carries its code, reason and ranked `next_actions`.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

Rows follow §45.5 (CG5-01). SR0 identity is C0 and `cross-isa` (§48.8). Portability is the ISA set the tests were
shown on; the typed property definitions are BD-604's, so these rows are text.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `RepeatUnit::new`, `EndGroup::new`, `key` (typed-site identity) | ExactValue | none | cross-isa | none | shown: x86_64-linux rch workers |
| `PolymerSpec::new`, `StarArms::new`, `FunctionalityDistribution::new` (spec construction) | ExactValue | none | cross-isa | none | shown: x86_64-linux rch workers |
| `Mwd::new`, `GpcTrace::new`, `MwdRecord::into_mwd` with exact moments or a trace (MWD validation) | ExactValue | none | cross-isa | none | shown: x86_64-linux rch workers |
| `Mwd::new`, `MwdRecord::into_mwd` with interval moments (MWD validation) | CertifiedEnclosure | VerifiedInterval | cross-isa | none | shown: x86_64-linux rch workers |
| `PolymerSpec::id`, `content`, `PolymerSpecContent` encode/decode (`PolymerSpecId`) | ExactValue | none | cross-isa | none | shown: x86_64-linux rch workers |
| `NetworkModelRecord::new`, `id`, encode/decode (`NetworkModelId`) | ExactValue | none | cross-isa | none | shown: x86_64-linux rch workers |
| `parse_bigsmiles`, `BigSmiles::into_spec` (BigSMILES parse) | ExactValue | none | cross-isa | none | shown: x86_64-linux rch workers |
| `RepeatUnit::from_psmiles` (PSMILES repeat unit) | ExactValue | none | cross-isa | none | shown: x86_64-linux rch workers |
| `PolymerSpec::with_microstructure`, `microstructure`, `SequenceArchitecture::name`, `DyadFractions::new`, `TriadFractions::new`, `BranchLengthDistribution::new`, microstructure accessors and v1/v2 encode/decode (BD-552.05) | ExactValue | none | same-isa | none | single-ISA; runner qualification unchanged |

## Cancellation behavior

Synchronous kernels; no runtime, I/O or detached work. Work per call is bounded by the input size and molgraph's
200-heavy-atom cap on each typed key.

## Unsafe boundary

`#![forbid(unsafe_code)]` at the crate root; first-party source has no `allow(unsafe_code)`. Trusted boundary: the
standard library, `fchem-molgraph` (and its `fchem-formula`), `fchem-elements`, and, for tests only, the pinned
FrankenSim crate `fs-blake3`; no FFI.

## Feature flags

None. MWD validation, descriptor checks and identity rules cannot be disabled.

## Conformance tests

Each row names its gate, planted defect and the planted and honest tests (`file::function` under `tests/`).
`tests/contract_readback.rs` fails if a row is missing or names a test that does not exist (§48.2).

| Gate | Planted defect | Planted test | Honest control |
|---|---|---|---|
| G-VV-CG0-12 | PD-21: Đ < 1 (also an enclosure below 1 and Mw < Mn) refused `FCHEM-IO-MWD-INVALID` | `cg0_12::cg0_12_planted_pd21_dispersity_below_one_refuses` | `cg0_12::cg0_12_honest_valid_mwd_artefact_passes` |
| G-VV-CG0-01 | PD-14: Mn as an integer, refused by type (the `compile_fail,E0308` doctest in `src/mwd.rs`; PD-13's arm is BD-034's in `fchem-formula`) | `cg0_01_polymer::cg0_01_planted_pd14_integer_mn_is_a_live_compile_fail_doctest` | `cg0_01_polymer::cg0_01_honest_rational_and_interval_mn_accepted` |
| G-ID-90(a) polymer arm | dropping sequence architecture from identity collapses block and alternating specs | `microstructure::block_and_alternating_do_not_collapse_at_equal_units_and_moments` | `microstructure::seeded_declarations_are_sensitive_to_each_field_and_round_trip`, `microstructure::rich_identity_survives_atom_order_list_order_and_global_conjugation` |
| G-WEDGE-00 row 4 Pin | a file presented as the pinned PolyMetriX file with the pinned size (5,296,460 B) and a different md5, built in the test (no PD id; BD-039.01) | `polymetrix_pin::pin_planted_wrong_md5_same_size_refuses` | `polymetrix_pin::polymetrix_pin` |
| G-WEDGE-00 row 4 Determinism | a nondeterministic parse order affecting ids: record-scoped values assigned in two forced traversal orders (no PD id; BD-039.03) | `polymetrix_controls::planted_nondeterministic_order_fails_the_run_comparison` | `polymetrix_controls::honest_two_runs_pass_the_run_comparison` |
| G-WEDGE-00 row 4 Typed refusal | an untyped skip (a record that fails to parse dropped without a line) and a repaired record (a valence refusal re-read with a lowered bracket H count) (no PD ids; BD-039.03) | `polymetrix_controls::planted_untyped_skip_fails_the_typed_count`, `polymetrix_controls::planted_repaired_record_fails_the_typed_count` | `polymetrix_controls::honest_harness_passes_the_typed_count` |

CG0-12 is part of G-RUNG-01's SR0 identity bundle (BD-063). Owned gates with no row yet: G-VV-CG3-11 (PD-33, dropped
end groups; no BD-038 child assigns this arm; `identity::each_hashed_field_changes_the_id` and
`bigsmiles::equivalent_strings_name_the_same_spec` show a dropped end group changes the id; molgraph's PD-541 arm is
BD-036's), G-ID-91 (a Schulz–Zimm fit silently replacing the set; M2, BD-562), G-ID-07 (BigSMILES parity; M3; the M0
grammar suite `tests/oracles/bigsmiles_suite/` has no M0 gate id), G-VV-CG5-01 (PD-39; the table above is its input,
the checker is BD-604's) and G-VV-CGO-01 (PD-60). Unit and property tests: `spec`, `mwd`, `identity` (1,000 seeded
atom permutations per fixture spec), `network`, `bigsmiles` (12,000-input no-panic property), `bigsmiles_suite`;
e2e: `e2e_j0_network_identity`.

The G-WEDGE-00 row 4 rows are read back by `polymetrix_pin::pin_conformance_entry_reads_back` and
`polymetrix_controls::controls_conformance_entries_read_back`. Row 4's full-set runs over the pinned file are
`polymetrix_full::polymetrix_full_set_two_runs` (BD-039.05; it needs `FCHEM_POLYMETRIX_15210035`, else it logs
`Unavailable` and is not evidence); the harness is `tests/support/polymetrix.rs` and its synthetic-fixture tests are
`polymetrix_harness` (BD-039.02). The full-set test also fails when either run parses fewer records than the
`[value] parsed` count of `docs/delivery/G-WEDGE-00-row4.parse.toml`, read at test time: §37.5 records a TARGET
miss, it does not let a parser regression hide, so a lower count is written into that record deliberately first.
`polymetrix_full::parse_floor_compares_against_the_recorded_count` tests that comparison and the record's reader
without the data file. The Pin row's honest test `polymetrix_pin::polymetrix_pin` needs the same variable:
without it, it also logs `Unavailable` and passes, and that pass is not evidence for the Pin arm. The accepting path
on a file runs everywhere in `polymetrix_pin::pin_accepts_a_matching_synthetic_file_and_reads_it_once` (synthetic
bytes against their own md5 and size, not the pinned file).

## No-claim boundaries

- A `PolymerSpecId` is identity, not a property claim; it carries no colour or grant (§13.5). Nothing here mints
  `Verified` or `Validated`.
- Mn and Mw come from the MWD artefact and inherit the supplier's or the measurement's claim; they are never derived
  from a name (§13.5). A distribution is never inferred from moments (§30.2; INV-ID-91); a parametric family is a
  named assumption, never fitted or checked against data (family-specific ranges such as Flory–Schulz Đ ≤ 2 are not
  checked).
- No network maths: gel point, sol fraction, ν_e and modulus are `fchem-rung-network`'s (M1, ADR-016.3). A
  `NetworkModelRecord` records an output and is never editable achieved state (INV-DATA-14).
- BigSMILES is the M0 subset only: no indexed, ladder, nested or sequenced objects, no placeholders and no
  abbreviated form; the string never carries MWD, architecture, 3-D, index or history (B7 §0.2). Full parity is
  G-ID-07 (M3). Sequence architecture, tacticity dyads/triads and branch-length histograms can be declared through
  the API (BD-552.05), but are not inferred from BigSMILES. A sequence label supplies no block-length or gradient
  profile, and no joint distribution of branch length, chain mass and functionality is constructed. These are
  stated partial constraints, not proof of a physical polymer's microstructure or a property prediction.
- Specs in tests and the J-B-01 e2e are illustrative stand-ins; the journey cards carry no structures (BD-065).
- Gate records: `fchem-claims.json` now holds the 14 seed rows (all `ungated` pending BD-063/BD-075 `gate_evidence`),
  and `xtask check-contracts`, `xtask check-substrate` and `tests/contract_readback.rs` run live; the ledger and DSR
  remain open.

## Finite-support moment ambiguity (BD-562 subset, ADR-096)

`MwdAmbiguitySet` retains all number-fraction distributions consistent with a
caller-declared **finite joint support** of molar mass in g/mol and integer
functionality, together with sourced moment intervals and population exclusions.
`FiniteMwdSupport` requires a nonblank source, an explicit finite-support premise
and a common declared architecture. Its 1–8 distinct joint populations have
positive mass and functionality in 0..=64. Separate mass/functionality marginals
are not expanded into a Cartesian product, and continuous support is not
silently discretised. A star arm count is retained architecture metadata; it is
not inferred reactive functionality.

`MomentConstraint` supports Mn = E[M], Mw = E[M²]/E[M], Mz = E[M³]/E[M²],
f_n = E[f], and f_w = E[f²]/E[f], all under the **same** number-fraction vector.
Exact interval constraints become linear half-spaces; point constraints become
equalities. A checked rational RREF removes dependent equality rows before
complete active-set enumeration. Every candidate is checked against every
inequality in exact arithmetic. The solver admits at most 12 sourced constraint
and exclusion records and at most 50,000 active sets. Exceeding either budget,
infeasibility or arithmetic overflow returns no partial ambiguity set or bound.

`moment_bounds` returns `ExactMomentBounds` with the set identity, exact rational
extrema, a strictly positive lower bound for the denominator, and enumeration
counts. Its method is `complete-exact-finite-support-vertices`. Linear and
positive-denominator linear-fractional extrema occur at vertices of this compact
polytope; no such shortcut is supplied for nonlinear observables. A feasible
all-inert member makes f_w undefined. A group-moment query or constraint refuses
that domain instead of deleting the zero-denominator member. A sourced positive
f_n lower bound can establish the required domain. ExactValue numerical status
is conditional on the declared model and exact input bounds; physical claims
remain unadmitted and nothing here grants `Verified` or `Validated`.

`from_declarations` constructs a complete model with its exclusions atomically;
it does not require an intermediate model with an undefined group moment.
`with_constraint` and `without_population` return immutable intersections.
Refinement cannot widen an accepted moment interval. Population exclusion adds
a sourced zero-fraction constraint and retains the original support and all
measurement metadata. `contains` checks an exact vector in canonical support
order without normalising it. No member is selected as the physical polymer.

The independent canonical schema is `org.franken-chemistry.mwd-ambiguity.v1`.
Its identity includes basis, units, architecture, joint support, finite-support
premise and every source. Support and constraint insertion order are normalised;
distinct source records remain distinct. Decoding rejects noncanonical ordering
and recomputes feasibility and all vertices. The existing `Mwd` and `PolymerSpec`
encodings are unchanged. Domain, missing-source, infeasible and budget cases use
`FCHEM-IO-MWD-INVALID`; checked arithmetic preserves `FCHEM-NUM-OVERFLOW`.

`tests/ambiguity.rs` authors exact §13.4 controls, including the four feasible
extreme distributions on the combined five-mass support at Mn=2000, Mw=2500
(Mz range [2650,2900]); the triol versus equal-number diol/tetrol ambiguity at
identical Mn/Mw and f_n; joint mass/functionality pairing; sourced monotone
refinement; zero-group, contradictory and budget refusals; canonical round trips;
and seeded exact membership controls. These tests are not a completed G-ID-91
qualification or an rch receipt.

Continuous-support moment problems, arbitrary support/architecture families,
parametric fitting, nonlinear sol/strand extrema, dependent-claim invalidation
and integration into a versioned `PolymerSpec` remain outside this bounded
implementation. Full BD-562 stays open.
