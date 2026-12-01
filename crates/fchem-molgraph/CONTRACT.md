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
It does not determine which sites are stereogenic. Attachment sites, radicals,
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
