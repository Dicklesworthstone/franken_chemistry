# fchem-molgraph

## Purpose and layer

The M0 molecular identity slice of BD-036 (§13.3) identifies bounded, closed-shell,
fixed-bond constitutions for ingredient records, including disconnected components
and aliphatic rings.
Positional and constitutional isomers can have identical elemental compositions.

## Public records and operations

`Molecule::new` checks submitted `Atom` and `Bond` records. Each atom has an
element, optional positive isotope mass number, signed formal charge, and a count
of attached unlabelled hydrogens. Each distinct bond names two vertices and one
fixed integer order. `atoms()` and `bonds()` expose the validated representation.
`id()` derives the full-width typed `MoleculeId` with the shared identity codec.
`formula()` projects the graph to the existing `fchem_formula::Formula` type.
It counts all components, ordinary and labelled H, and the net formal charge;
this C0 projection preserves elemental bookkeeping across structural isomers.

## Invariants

Tree, unicyclic and bounded multicyclic components are accepted. Endpoints must
be in range, self-bonds and repeated edges refuse, and the submitted bond orders
plus H count must equal the supported valence. Neutral H/C/N/O/F/Cl/Br/I,
N±1, O±1, H±1 and the monovalent halide anions have explicit rules. Hydrogen
counts on a hydrogen vertex refuse. A neutral unlabelled H leaf bound to a heavy
atom and a count of one attached H are equivalent after valence validation.
Explicit isotope-labelled H, molecular hydrogen and hydrogen ions retain vertices.
Isotope labels assert an entered mass number only.

## Identity semantics

Leaf stripping locates the unlabelled tree's one or two centres. Recursing from
a centre encodes the labelled atom and sorted (bond order, child tree) pairs.
For two centres the lesser rooted encoding is used. Sorted component encodings
retain duplicates. Each node has fixed-width fields and an explicit child arity,
so encodings distinguish complete trees, including branch attachment. Existing
forest-only molecule and repeat-unit encodings and IDs remain unchanged.

A unicyclic component is encoded as the lexicographically least decorated cycle
over every rotation and both orientations. Decorations are complete rooted tree
encodings, including atom labels, bond orders and ports. A multicyclic component
uses equitable partition refinement followed by exhaustive individualization of
every remaining non-singleton cell. Each leaf encodes the full labelled
adjacency matrix, and the least complete encoding is the identity. Refinement
colours alone are never an identity or an isomorphism proof. Work exhaustion
returns a refusal, never a provisional hash. These are graph canonicalization
algorithms, not a ring-basis or aromaticity-perception implementation.

Cyclic components have disjoint encoding tags and use the
`molecule.fixed-bonds.v2` or `molecule.repeat-unit.fixed-bonds.v2` record schema.
Graph equality compares the complete component bytes. BLAKE3 hashes the versioned
record and explicit hydrogen, aromaticity, stereochemistry and tautomer policies.

All stereochemistry in this representation is unassigned and tautomers are
preserved as drawn. Specified stereo and aromatic bonds require a richer schema.
Cyclic records declare `aromaticity.unperceived.fixed-bonds.v1`: integer bonds
are preserved as drawn, and no equivalence between aromatic and Kekulé
representations is claimed. The direct builder takes connectivity with **no supplied stereo**.
It does not determine which sites are stereogenic. Radicals,
hypervalent states, aromaticity perception and graphs exceeding the canonical
search budget remain outside the implemented subset. This advances BD-036.01,
.05, .07, .08 and their identity/round-trip tests, but is partial coverage of
BD-036; the fnx minimum-cycle-basis and aromaticity gates remain open.

## Refusals

Malformed endpoints and zero isotope labels use `FCHEM-IO-SMILES-SYNTAX`.
Inconsistent accepted-element valence uses `FCHEM-IO-SMILES-VALENCE`.
Unsupported chemistry uses `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`. The
200-submitted-vertex limit uses `FCHEM-IO-GRAPH-SIZE-CAP`. Unclosed, self, duplicate
or inconsistently labelled ring closures use `FCHEM-IO-SMILES-SYNTAX`. The
canonical work limit and 100 independent ring closures per component use the
subset refusal. Every refusal
provides a repair and returns no identity.

## Determinism class

Construction, hydrogen folding, graph equality and identity are C0. Vertex and
edge ordering and disconnected component order are immaterial. The schema fixes
bond order, integer widths, byte order and the component sort.

## Resource and cancellation boundaries

At most 200 submitted vertices, 400 bonds, and 100 independent closures per
component. The closure cap guarantees a distinct OpenSMILES label in 0..99 for
every non-tree edge emitted by the infallible writer. Graph size bounds recursion.
Tree encoding and decorated-cycle minimization use O(n²) copied bytes.
Multicyclic canonicalization charges at most `MAX_CANONICAL_WORK = 2,000,000`
units per construction: each refinement visits vertices and incident edges,
and each complete adjacency encoding charges n². No search pruning depends on
input numbering or a best-so-far result. The traversal may exhaust the budget,
but cannot issue an approximate identity. No runtime, I/O or detached work.

## Unsafe boundary and feature flags

First-party code forbids unsafe Rust. There are no feature flags or external
graph, perception or hashing implementations in this crate. Hashing is delegated
to the shared codec backed by the workspace's pinned FrankenSim dependency.

## Conformance tests

An independent adjacency oracle covers all 1,024 labelled five-vertex graphs,
minimizing each across all 120 vertex permutations and finding exactly 34
nonisomorphic graphs. The earlier tree-only oracle remains in place. All 720
permutations of both the triangular prism and K3,3 retain distinct identities
despite identical vertex labels and local degree/refinement colours. Additional
fixtures cover fused, bridged and spiro graphs, cubane, lactone/isocyanate
ingredients, cyclic repeat ports, 200-vertex simple rings, two-digit ring labels,
work-limit refusal, isotope/charge preservation and malformed closure syntax.
These kernel checks do not close the full BD-036 scientific/delivery gates.

## Authority

An identity identifies a labelled constitution in the stated subset. It grants
no permission and establishes no synthesis feasibility, purity, sample identity,
measured property, packing state or polymer architecture.

## SMILES input and output

`smiles::parse` and `parse_bytes` read up to 16 KiB of aliphatic fixed-bond SMILES
under the graph's 200-vertex cap. Bare organic atoms acquire hydrogens after bond
orders are known. Bracket atoms use their declared hydrogen count. Branches,
dot-separated components, `0`…`9`/`%00`…`%99` ring labels, single/double/triple
bonds, isotopes and supported
formal charges survive a round trip through `smiles::write`. The writer emits
a plain SMILES traversal whose atom ordering may differ for equivalent inputs;
the full typed graph ID is the comparison key.

`cargo run --locked -p fchem-molgraph --example smiles -- 'OCCNCCO'`
returns one JSON line with the full identity, graph, plain SMILES and unadmitted
authority. Unsupported aromatic and stereo notation returns a typed refusal
with exit status 2. These synchronous parsing and rendering operations are C0.

## Open repeat-unit graphs

`RepeatUnit::new` takes a connected fixed-bond graph and separate `AttachmentSite`
records. Each anonymous terminal site consumes one single bond of a real
non-hydrogen atom. The atom counts record actual atoms and attached hydrogens.
The degree check includes every site and the 200-vertex input cap counts sites.
The typed repeat unit has no closed-molecule formula or formulation-ingredient
conversion. Its identity uses the graph namespace, a distinct versioned record,
and the number of sites attached to each canonical node. Site order has no
meaning. Existing acyclic molecule and repeat-unit encodings remain byte-compatible.

`smiles::parse_repeat_unit` and `write_repeat_unit` read and write this PSMILES
subset. Bare `*` and undecorated `[*]` denote the same port. Decorated sites,
multiple bonds to ports, sites attached to other sites, disconnected repeat units,
and units without sites refuse. The ordinary molecule reader continues to refuse
wildcards. The repeat-unit graph alone supplies no end groups, polymer sequence,
molar mass distribution or material property.

```sh
cargo run --locked -p fchem-molgraph --example smiles -- --repeat-unit '*CC*'
```
