# fchem-molgraph

## Purpose and layer

L1, M0, crate 3 (Alembic, WP-01; BD-035, BD-036): Molecular graph, canonical BLAKE3 identity, valence, rings, explicit
stereo/tautomer indeterminacy, OpenSMILES/PSMILES and SMARTS subset.

This revision holds molecular graphs, the canonical BLAKE3 identity `MoleculeId`, valence, rings, aromaticity under one
declared model, explicit stereo and tautomer/protonation indeterminacy, an OpenSMILES reader with plain and canonical writers
(§13.3), and the declared SMARTS subset parser, printer and substructure matcher (`fchem.smarts-subset.v1`, BD-182). Its only
`fchem-*` dependency is `fchem-formula`. FD-20 (`fnx-algorithms`) is not linked: rings use the §41.3 in-house fallback. The
`tautomer` family has no module yet.

Journey step served: `J-B-01 / J0-network stoichiometry stage` (first receipt, §44.2 row 3);
`tests/e2e_j0_network_identity.rs` runs its `identity` stage on bead-owned ingredient stand-ins.

Module families: [aromaticity, canon, encoding, graph, id, matching, perceive, refusal, rings, smarts, smiles, stereo, tautomer, valence].

## Public types and semantics

- `GraphBuilder` → `MolGraph`: vertices are atoms (`AtomSpec`: element, optional isotope, charge, counted H) or `*`
  attachment sites; bonds carry `BondOrder` (single, double, triple, quadruple, aromatic). The first construction
  error poisons the builder and `finish` returns it; no partial graph exists. Components are kept, never merged.
  `MolGraph::relabeled` permutes vertex indices; `==` is equality of vertices, bonds, normalized stereo and flags in
  index order (not isomorphism; use `MoleculeId`).
- `TetrahedralSpec` / `DoubleBondSpec`: specified stereo; absence of a spec on a stereogenic element is the explicit
  `UnspecifiedPossible` state, never a default configuration. `Indeterminacy { tautomer, protonation }` are
  `Determination::{Asserted, Undetermined}` flags.
- `Molecule::perceive(graph)`: folds plain H vertices into counts (`H_CONVENTION`,
  `fchem.h-convention.counted-plain-h` version 1), checks valence, kekulizes and perceives aromaticity under
  `AROMATICITY_MODEL`, `fchem.aromaticity.kekule-resonance` version 1: a bond is aromatic iff it is in some but not
  all perfect matchings of the π graph (resonance). Benzenoids and azines are aromatic; pyrrole, furan and
  thiophene keep their Kekulé bonds. The model is this crate's choice; the plan leaves the model open [U].
- `MoleculeId`: 32 bytes, `hash_domain("org.franken-chemistry.molecule.v1", preimage)`; the preimage is a §30.1
  field map (u64 LE lengths, BTreeMap key order) of the canonical certificate and its format
  (`fchem.molgraph.certificate` version 1), the component count, the H convention, the aromaticity model and both
  flags. Forms: `display()` (`fchem:molecule:` + 64 hex) and `pack_safe()` (`fchem.molecule.` + 64 hex); parsing
  refuses any other prefix, length or case. The encoder is
  private and moves to fchem-elements' codec when BD-032's lands; no second `Id<K>` is published.
- `StereoAssignment { element, state }`: `StereoState::{Specified, UnspecifiedPossible, NotStereogenic}` per
  tetrahedral centre (4 ligands counting H, at most one H) and double bond (1–2 ligands per end, not in a ring of
  size ≤ 7). The state is part of the certificate.
- `perceive_rings` → `RingInfo`: a minimum cycle basis (Horton candidates, GF(2) elimination), ring atoms and bonds.
- `check_valence`, `ValenceTable`: the sourced table `src/valence_table.txt` (every row cites a source).
  The neutral He and Ar rows allow only valence zero. Use `[He]` and `[Ar]` for isolated atoms, including
  disconnected components. Neither is an unbracketed organic-subset symbol. The table adds no bonded,
  hydrogen-bearing or charged forms and leaves the v1 identity encoding unchanged.
- `read_smiles` / `parse_smiles`: OpenSMILES with `*` sites. Two bonded hydrogen atoms require two explicit
  bracket atoms. Hydrogen counts on hydrogen (including isotope-labelled hydrogen) are syntax errors.
  Directional marks across a double bond on a ring of at
  most seven atoms set no configuration (the ring fixes it, and v1 hashes none there); conflicting marks there still
  refuse. Either ring label can carry the direction of a single bond. With marks at both labels, the second
  must reverse the first because it describes the opposite traversal. The writer prefers a tree bond and can
  mark the opening label when needed. Shared marks constrain the relative orientations of neighbouring
  configurations. The writer chooses one orientation per connected group and refuses inconsistent cycles.
  `write_smiles(molecule, AromaticForm)` → plain,
  non-canonical text plus the atom order; it re-reads its own output and fails rather than emit a different graph.
  Writer output is never an identity.
- `write_canonical_smiles(molecule, AromaticForm)` starts each component at its least canonical atom rank,
  visits neighbours in ascending rank by depth-first traversal and assigns the least available positive ring
  number. The ranks come from the stereo-aware certificate used for `MoleculeId`. The output atom order maps
  written positions to input vertices. A Kekulé request chooses its matching after canonical labelling.
  The perceived form returns an error if an aromatic element lacks a lowercase symbol.
  Run `cargo run --locked -p fchem-molgraph --example canonical_smiles -- 'CCO' 'OCC'` for one SMILES per line.
- `parse_smarts` / `SmartsPattern::parse` / `SmartsPattern::to_smarts` and `match_smarts` / `SmartsPattern::matches`
  (BD-182, `SMARTS_SUBSET_ID = "fchem.smarts-subset.v1"`, `MAX_RECURSION_DEPTH = 8`, `MAX_QUERY_ATOMS = 200`):
  - **Enumerated atom primitives:** wildcard `*` (any element atom), aliphatic `A`, aromatic `a`, aliphatic organic/periodic
    symbols (`B, C, N, O, P, S, F, Cl, Br, I` bare or any element symbol inside `[...]`), aromatic organic symbols (`b, c, n, o, p, s`),
    atomic number `#0` (attachment site `*`) through `#118`, total hydrogen count `H<n>` (`H` after another primitive = `H1`;
    standalone leading `[H]`/`[H+]`/`[2H]` = element H `#1`), implicit/counted hydrogen count `h` (`>=1`) / `h<n>`,
    graph degree `D<n>`, total connectivity `X<n>` (`degree + hydrogens`), Kekulé total valence `v<n>`, formal charge `+`/`-`/`+<n>`/`-<n>`/`++`/`--`/`+0`,
    isotope mass `1..=999`, canonical ring membership `R` / `R0` / `R<n>` (Vismara relevant-cycle count, permutation-invariant),
    smallest ring size `r` / `r<n>` (`n >= 3`), ring-bond count `x` / `x<n>`, tetrahedral chirality `@` / `@@` (matches ONLY
    `StereoState::Specified` with matching ligand parity; never matches `UnspecifiedPossible` or `NotStereogenic`, INV-RUNG-08),
    and depth-bounded recursive environments `$(...)` up to `MAX_RECURSION_DEPTH = 8`.
  - **Enumerated bond primitives:** implicit (single or aromatic), `-` (single), `=` (double), `#` (triple), `$` (quadruple),
    `:` (aromatic), `~` (any), `@` (ring bond).
  - **Boolean precedence (atom and bond expressions):** `!` (NOT) > `&` / juxtaposition (high-precedence AND) > `,` (OR) > `;` (low-precedence AND);
    disconnected top-level `.` and single-digit ring closures `1..9`.
  - **Refused out-of-subset constructs (`FCHEM-IO-SMARTS-UNSUPPORTED`):** component-level grouping `(A).(B)`, reaction maps `>`/`>>`,
    atom-map classes `:n`, permissive or non-tetrahedral chirality (`@?`, `@@?`, `@TH`, `@AL`, `@SP`, `@TB`, `@OH`), directional bonds `/` / `\`,
    multi-digit ring closures `%nn`, ring `0`, unenumerated tokens (`Q`, `z`, `Z`, `^`, whitespace, non-ASCII), and recursion depth `> 8`.
  - `MatchSummary` returns both `embeddings: Vec<SmartsMatch>` (`embedding_count()`) and `unique_atom_sets: Vec<Vec<usize>>`
    (`unique_match_count()`) under `AROMATICITY_MODEL` and `H_CONVENTION`, carrying no colour, grant or physical property (INV-RUNG-07).

## Invariants

- INV-ID-09: every `MoleculeId` is 32 bytes over a schema-tagged encoding; no public API takes a shorter key
  (`src/id.rs` compile_fail doctest; `cgx_04_full_width`).
- INV-ID-10 and INV-RUNG-08: undetermined stereo, tautomer and protonation stay explicit and are hashed; only the
  declared H convention and aromaticity model normalize.
- INV-RUNG-07: a graph is structure only; no property is inferred, nothing mints `Verified` or `Validated`.
- Valence is checked and refused, never repaired: no H, charge or bond order is ever altered.
- A molecule above 200 heavy atoms is refused before canonicalization starts (`canonicalization_entries`).
- `MoleculeId` is invariant under vertex permutation and equal exactly for isomorphic graphs (stereo meaning and flags
  included), on every construction path.
- Vertex order (relied on by fchem-polymer's BigSMILES site typing): `parse_smiles` numbers vertices in text order,
  atoms and `*` attachment sites in one sequence through branches and ring closures; perception folds only plain
  hydrogens (`H_CONVENTION`) and keeps the relative order of every other vertex (`tests/vertex_order.rs`).

## Error model

| Canonical code | Raised when | Repair |
|---|---|---|
| `FCHEM-IO-SMILES-SYNTAX` | text outside the OpenSMILES subset: grammar errors, unclosed rings or branches, atom classes, `@AL/@SP/@TB/@OH`, isotope 0, `%(nnn)`, text after whitespace, SMARTS-only tokens, unknown elements | correct the text at the reported byte; write plain OpenSMILES |
| `FCHEM-IO-SMILES-VALENCE` | an atom outside its valence-table row, an element or charge with no row, an aromatic system the model cannot kekulize | state H, charge or bond orders explicitly; supply a Kekulé form or `[nH]` |
| `FCHEM-IO-SMILES-STEREO-AMBIG` | conflicting marks at a double-bond end or ring closure, chirality without four ligands, or directional stereo across consecutive double bonds | correct conflicting marks. Preserve marked cumulenes in a representation that can encode their stereo. |
| `FCHEM-IO-GRAPH-SIZE-CAP` | more than 200 heavy atoms at `MoleculeId::of` or `write_canonical_smiles` | split into fragments or repeat units; the cap is a §46.4 budget |
| `FCHEM-IO-SMARTS-UNSUPPORTED` | SMARTS token, syntax error, out-of-subset construct (component grouping, reaction `>`, atom map `:n`, `@?`/`@AL`/`@SP`/`@TB`/`@OH`, directional `/`/`\`, `%nn`), or `$(...)` recursion depth > `MAX_RECURSION_DEPTH` (8) | rewrite the pattern at the reported byte offset using the declared `fchem.smarts-subset.v1` grammar |

Each `Refusal` carries its code, reason, ranked `next_actions`, and the byte offset or atom. `GraphError` is a
construction error of the builder API, and `WriteError` reports what plain SMILES cannot carry (a non-default
indeterminacy flag, some stereo placements; see No-claim boundaries); the §29.6 catalogue has no code for either.

## Determinism class

Single-ISA branch (BD-062.02; §45.4; ADR-113; OPEN-SUB-102): every `cross-isa` in this table is a would-be
`cross-isa` claim that fails closed to `same-isa` (`DeterministicPerIsa`), with single-ISA portability (the x86-64
rch workers); no `cross-isa` claim is minted until CG5-02's cross-ISA arm runs (`docs/delivery/SINGLE_ISA_BRANCH.md`).

Rows follow §45.5 (CG5-01). Portability is the ISA set the tests were shown on; the typed `DeterminismClass` is
BD-604's, so these rows are text.

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `GraphBuilder`, `MolGraph` accessors, `relabeled`, `components` | ExactValue | none | cross-isa | none | shown: rch worker ISA (see run log) |
| `check_valence`, `ValenceTable::parse`, `valence_table` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `Molecule::perceive`, `kekule_graph`, `stereo_elements`, `perceive_rings`, `formula` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `MoleculeId::of`, `Molecule::id`, `display`, `pack_safe`, `FromStr` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `read_smiles`, `parse_smiles` | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `write_smiles` (BD-036.08) | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `write_canonical_smiles` (BD-182.05) | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `parse_smarts`, `SmartsPattern::parse`, `SmartsPattern::to_smarts` (BD-182.01) | ExactValue | none | cross-isa | none | shown: rch worker ISA |
| `match_smarts`, `SmartsPattern::matches` (BD-182.02) | ExactValue | none | cross-isa | none | shown: rch worker ISA |

## Cancellation behavior

Synchronous kernels; no runtime, I/O or detached work. The valence table is parsed once per process (`OnceLock`).
Work per molecule is bounded by the 200-heavy-atom cap.

## Unsafe boundary

First-party source forbids unsafe code. Trusted boundary: the standard library, `fchem-formula` (and its
`fchem-elements`), and the pinned FrankenSim crate `fs-blake3`; no FFI.

## Feature flags

None. Valence, size-cap and stereo checks cannot be disabled.

## Conformance tests

Each row names its gate, planted defect and the planted and honest tests (`file::function` under `tests/`,
`src/<file>.rs::function` for an in-crate test, or a source file holding a `compile_fail` doctest).
`tests/contract.rs` fails if a row is missing or names a test that does not exist (§48.2).

| Gate | Planted defect | Planted tests | Honest tests |
|---|---|---|---|
| G-RUNG-01 | isotope-dropping writer; kekulizing writer (round-trip clause) | `g_rung_01_round_trip::g_rung_01_planted_isotope_dropping_writer_is_caught`, `g_rung_01_round_trip::g_rung_01_planted_kekulizing_writer_is_caught` | `g_rung_01_round_trip::g_rung_01_honest_round_trip_preserves_id_with_full_coverage` |
| G-VV-CG3-01 | PD-27 ties broken by input order (colour refinement only) | `cg3_01_permutation::cg3_01_planted_pd27_input_order_tie_break_fails`, `canonical_smiles::input_order_writer_fails_the_permutation_control`, `cg3_01_canonical_smiles::cg3_01_canonical_smiles_planted_pd27_input_order_tie_break_fails` | `cg3_01_permutation::cg3_01_honest_one_thousand_permutations_give_one_id`, `canonical_smiles::one_thousand_permutations_preserve_text_and_input_atom_mapping`, `cg3_01_canonical_smiles::cg3_01_canonical_smiles_honest_1000_permutations_byte_identical` |
| G-VV-CG3-02 | PD-27 ties broken by input order | `cg3_02_completeness::cg3_02_planted_pd27_breaks_the_equivalence` | `cg3_02_completeness::cg3_02_honest_id_equality_matches_the_oracle`, `cg3_02_completeness::oracle_on_known_pairs` |
| G-VV-CG3-11 | PD-541 aromatic vs Kekulé path giving distinct ids (PD-33, dropped end groups, is fchem-polymer's) | `src/perceive.rs::cg3_11_planted_pd541_unperceived_aromaticity_fails` | `cg3_11_paths::cg3_11_honest_every_path_gives_one_id` |
| G-VV-CGX-04 | PD-47 an 8-byte prefix key | `src/id.rs` (compile_fail doctest: no From<[u8; 8]>), `cgx_04_full_width::cgx_04_planted_pd47_short_prefix_alias_is_reported` | `cgx_04_full_width::cgx_04_honest_last_byte_difference_stays_distinct`, `cgx_04_full_width::cgx_04_honest_shared_prefix_pairs_stay_distinct_on_every_key_path`, `cgx_04_full_width::cgx_04_public_api_has_no_sub_32_byte_key` |

Owned gates with no row yet: G-ID-07 (chemistry parity, M3), CG5-01 (planted PD-39, a cross-isa row over an
fs-thermochem owner; the Determinism class table is its input and the checker is BD-604's) and CGO-01 (planted PD-60,
a runtime library used as its own path's oracle; franken_networkx would be a dev-only oracle, FD-20 is not linked,
and CG3-02 uses an in-test exhaustive oracle for n ≤ 9). CG3-02's honest arm covers regular, strongly regular, cage, symmetric repeat-unit and
stereo-pair fixtures; insert-time collision checks are fchem-registry's.

## No-claim boundaries

- Identity carries no colour or grant and no property (§13.5, INV-RUNG-07); nothing here mints `Verified` or
  `Validated`.
- No FFI or process link to an external chemistry or ML tool (G-SUB-11 allows those only under `tests/oracles/`; this
  crate has none, and its CG3-02 oracle is plain Rust in `tests/support/oracle.rs`). RDKit is never linked (CGO-02).
- The SMARTS subset (`fchem.smarts-subset.v1`, BD-182) is structure-only matching carrying no colour, grant or property claim (INV-RUNG-07); mol/SDF, CIF, XYZ and OPTIMADE are fchem-io's. `match_smarts` and `SmartsPattern::matches` return `Result<MatchSummary, Refusal>`. Above `SIZE_CAP_HEAVY_ATOMS` (200 heavy atoms), queries requiring stereo classification return `FCHEM-IO-GRAPH-SIZE-CAP` before matching. This includes negated and recursive stereo predicates. Achiral queries remain available. `R<n>` saturates at `u8::MAX` (255) for vertices lying in ≥ 255 Vismara relevant cycles.
- Rings: FD-20 `fnx-algorithms` is not linked (§41.3 fallback); the fnx-agreement items of BD-036.03 are not met.
- Stereo: only tetrahedral centres and double bonds outside rings of size ≤ 7. Allene, atropisomer, square-planar
  and ring cis/trans (ring size < 8) specifications are not encoded and are reported `NotStereogenic`. An element
  whose stereogenicity depends on three or more other unresolved elements at once is reported `NotStereogenic`.
- Writer: `StereoNotExpressible` for a double-bond end whose only ligand is the implicit H, for an unspecified
  double bond outside a ring of at most seven atoms between marked neighbours, and for an API-given configuration on
  a double bond in such a ring (never hashed; the reader sets none there). A non-default
  indeterminacy flag is refused (`IndeterminacyNotRepresentable`), never dropped.
- Polymers, `PolymerSpec` and end-group bookkeeping are fchem-polymer's (BD-037); identity insert and collision
  registry are fchem-registry's. Gate records in `docs/delivery/`, the ledger, `xtask check-substrate` and
  `xtask bench` do not exist at this revision; `xtask check-contracts` checks the headings, not the conformance rows
  (`tests/contract.rs` reads those back).
- Performance: the ≤ 1 ms p50 at 200 heavy atoms is a TARGET calibrated at M1 (§46.4); `benches/canonical_identity.rs`
  records the measured value and does not enforce it. Initial baseline 2026-11-30 (1000 reps per graph, release, rch
  worker, x86_64-linux 64 CPUs, host class unrecorded; rev 299281e plus the uncommitted crate): p50 0.199, 1.91, 2.76
  and 9.09 ms at 50, 100, 150 and 200 (191-194 heavy atoms; missed by ~9x). After caching the stereo-free equitable
  partition across stereo classification and final canonicalization, O(1) witness checks, CSR adjacency, and pooled
  search buffers (2026-12-03, rev `2a00ed2`, 1000 reps per graph, release, rch worker `hz2`, `x86_64-linux-16cpu`, host
  class unrecorded; `docs/delivery/bench/BD-036_15_canonical_identity.json`): p50 0.0534, 0.306, 0.398 and 0.839 ms at
  50, 100, 150 and 200 (191-194 heavy atoms), meeting the ≤ 1 ms TARGET (7.4x faster than 6.17 ms pre-optimization on
  the same worker). During a stereo flip comparison only one connected component changes. Fixing all other
  components pointwise preserves that comparison, including when some components are identical. The final
  certificate and canonical atom order always use the unrestricted graph. When there are no bonds or stereo
  settings, every permutation within each initial cell gives the same certificate and the initial order wins.
  Canonicalization starts from vertex attributes plus BFS distance profiles and prunes by
  automorphisms that fix the current prefix. A symmetry is redundant when stored symmetries moving only vertices
  it moves already join the same orbits. Sorting the minimum stereo bytes in each cell also lets the search skip
  a subtree whose vertex header must exceed the best certificate found so far. The algorithm has no search
  budget, so its time stays exponential in the worst case on graphs whose ties neither colour refinement nor the
  profiles separate (strongly regular graphs, for example). No refusal code exists for a search budget; none is raised.
