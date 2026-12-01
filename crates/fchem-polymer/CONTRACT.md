# fchem-polymer

## Purpose

The M0 portion of BD-038.01–.03 identifies a declared linear homopolymer. It
links the molecular repeat, knowledge of its termini and its source-qualified
molar-mass moments in one immutable record for the ingredient identity stage.

## Public records

`PolymerSpec::linear_homopolymer` requires one validated two-port `RepeatUnit`.
End groups are explicitly unknown or an unassigned pair of one-port fragments.
The source distribution has a number or weight basis. Its declared Mn and Mw
are exact rational numbers interpreted in g/mol. A source reference and calibration declaration
are mandatory; the caller can explicitly report an unstated calibration.

## Invariants

Mw ≥ Mn > 0. The ratio Mw/Mn is the exact conditional dispersity and checked for
overflow. Unknown linkage orientation and tacticity are explicit. The source
basis never changes the meanings of Mn or Mw. Nothing infers a distribution
shape, a single chain length or sequence, atom counts or network functionality.

## Identity and determinism

The `polymer` identity uses the bounded §30.1 codec and full BLAKE3 digest.
The declared architecture, repeat graph, end group knowledge, moments, their
units, basis, source and calibration all contribute. A specified but unassigned
pair of termini is sorted by the two full fragment IDs. Swapping that pair
preserves identity. All checks, encodings and ratios are C0.

## Refusals

`FCHEM-IO-MWD-INVALID` identifies an invalid moment ordering or missing source
declaration. `FCHEM-NUM-OVERFLOW` identifies an unrepresentable exact ratio.
An incompatible port count refuses `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`.

## Resources and cancellation

Each graph inherits the bounded molgraph input limit. A specification holds
one repeat unit and at most two terminal fragments. Text limits are 512 bytes
per field. All operations are synchronous with no I/O or detached work.

## Unsafe boundary and features

First-party code forbids unsafe Rust. There are no feature switches.

## Conformance

Independent exact-ratio fixtures, invalid-domain and overflow tests exercise
moment handling. Identity tests vary the repeat, termini, basis, source, values
and calibration. A compile-fail doctest prevents using the polymer specification
as the input to single-molecule formula accounting.

## Validity domain

These are declared point-moment records only. A source or calibration label
does not authenticate an artifact or grant the right to use it. Interval
moments, measured distributions, orientation-resolved termini, statistical
sequence, branched or network architectures and BigSMILES remain open.

## Authority

A `PolymerSpecId` names the declared record. It conveys no admission,
material-property estimate, measured purity or recipe-equivalent input.
