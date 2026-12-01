# fchem-molgraph

## Purpose and layer

The M0 molecular identity slice of BD-036 (§13.3) identifies bounded, closed-shell,
acyclic constitutions for ingredient records, including disconnected components.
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

A component must be a tree, including the single-atom case. Endpoints must be
in range, self-bonds and repeated edges refuse, and the submitted bond orders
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
so encodings distinguish complete trees, including branch attachment. Graph
equality compares those complete bytes. BLAKE3 hashes a versioned record that
also identifies the hydrogen, aromaticity, stereochemistry and tautomer policies.

All stereochemistry in this representation is unassigned and tautomers are
preserved as drawn. Both specified stereo and aromatic or cyclic bonds require a
richer schema. The direct builder takes connectivity with **no supplied stereo**.
It does not determine which sites are stereogenic. Radicals,
hypervalent states and general ring-containing molecular graphs are outside the
implemented subset. This is partial coverage of BD-036.

## Refusals

Malformed endpoints and zero isotope labels use `FCHEM-IO-SMILES-SYNTAX`.
Inconsistent accepted-element valence uses `FCHEM-IO-SMILES-VALENCE`.
Unsupported chemistry uses `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`. The
200-submitted-vertex limit uses `FCHEM-IO-GRAPH-SIZE-CAP`. Every refusal
provides a repair and returns no identity.

## Determinism class

Construction, hydrogen folding, graph equality and identity are C0. Vertex and
edge ordering and disconnected component order are immaterial. The schema fixes
bond order, integer widths, byte order and the component sort.

## Resource and cancellation boundaries

At most 200 submitted vertices and 199 bonds. Tree depth bounds recursion.
Validation and centre finding are bounded graph traversals. Building nested
subtree byte strings takes O(n²) copied bytes in a path-shaped component,
with at most two traversals from centres. No runtime, I/O or detached work.

## Unsafe boundary and feature flags

First-party code forbids unsafe Rust. There are no feature flags or external
graph, perception or hashing implementations in this crate. Hashing is delegated
to the shared codec backed by the workspace's pinned FrankenSim dependency.

## Conformance tests

An independent adjacency oracle enumerates the 125 labelled five-carbon trees
and all 120 possible vertex orderings per tree. The molecular IDs distinguish
the three constitutional isomers. Additional fixtures cover branches, bond order,
component permutations and multiplicity, unlabelled and isotope-labelled H,
ions, valence, cycles, malformed edges and maximum-length chains.

## Authority

An identity identifies a labelled constitution in the stated subset. It grants
no permission and establishes no synthesis feasibility, purity, sample identity,
measured property, packing state or polymer architecture.

## SMILES input and output

`smiles::parse` and `parse_bytes` read up to 16 KiB of acyclic, aliphatic SMILES
under the graph's 200-vertex cap. Bare organic atoms acquire hydrogens after bond
orders are known. Bracket atoms use their declared hydrogen count. Branches,
dot-separated components, single/double/triple bonds, isotopes and supported
formal charges survive a round trip through `smiles::write`. The writer emits
a plain SMILES traversal whose atom ordering may differ for equivalent inputs;
the full typed graph ID is the comparison key.

`cargo run --locked -p fchem-molgraph --example smiles -- 'OCCNCCO'`
returns one JSON line with the full identity, graph, plain SMILES and unadmitted
authority. Unsupported aromatic, ring and stereo notation returns a typed refusal
with exit status 2. These synchronous parsing and rendering operations are C0.

## Open repeat-unit graphs

`RepeatUnit::new` takes a connected acyclic graph and separate `AttachmentSite`
records. Each anonymous terminal site consumes one single bond of a real
non-hydrogen atom. The atom counts record actual atoms and attached hydrogens.
The degree check includes every site and the 200-vertex input cap counts sites.
The typed repeat unit has no closed-molecule formula or formulation-ingredient
conversion. Its identity uses the graph namespace, a distinct versioned record,
and the number of sites attached to each canonical node. Site order has no
meaning. The ordinary molecule encoding remains byte-compatible.

`smiles::parse_repeat_unit` and `write_repeat_unit` read and write this PSMILES
subset. Bare `*` and undecorated `[*]` denote the same port. Decorated sites,
multiple bonds to ports, sites attached to other sites, disconnected repeat units,
and units without sites refuse. The ordinary molecule reader continues to refuse
wildcards. The repeat-unit graph alone supplies no end groups, polymer sequence,
molar mass distribution or material property.

```sh
cargo run --locked -p fchem-molgraph --example smiles -- --repeat-unit '*CC*'
```
