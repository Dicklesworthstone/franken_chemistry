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

`MolarMassMoments::from_bins` accepts declared point populations. Each distinct
positive mass in g/mol carries its integrated positive number or weight fraction.
Fractions must sum to one exactly. For number fractions nᵢ, Mn = Σ nᵢ Mᵢ and
Mw = Σ nᵢ Mᵢ² / Mn. For weight fractions wᵢ, Mn = 1 / Σ (wᵢ/Mᵢ) and
Mw = Σ wᵢ Mᵢ. The sums use checked rational arithmetic and the record retains
every bin alongside the derived moments. The caller supplies calibrated masses
and integrated fractions. Detector intensity, density per log mass, baseline
correction, finite bin-width effects and uncertainty require separate treatment.

For example, this synthetic recipe declares equal numbers of chains at 100
and 300 g/mol using their corresponding weight fractions. The design response
reports Mn = 200 g/mol, Mw = 250 g/mol and Đ = 5/4.

```bash
cargo run --locked -p fchem-formulation --example design -- \
  --basis mass --polymer-slot resin 20 polyol A wet '*CCO*' \
  bins weight fixture illustrative 2 100 1/4 300 3/4 unknown \
  --whole-feed --mix feed 60 100
```

## Invariants

Mw ≥ Mn > 0. The ratio Mw/Mn is the exact conditional dispersity and checked for
overflow. Unknown linkage orientation and tacticity are explicit. The source
basis never changes the meanings of Mn or Mw. Nothing infers a distribution
shape, a single chain length or sequence, atom counts or network functionality.

## Identity and determinism

The `polymer` identity uses the bounded §30.1 codec and full BLAKE3 digest.
The declared architecture, repeat graph, end group knowledge, moments, their
units, basis, source and calibration all contribute. A discrete table has its own schema: the full sorted support and fractions are hashed. Equal moments alone never identify a table, and input
order is immaterial. A specified but unassigned
pair of termini is sorted by the two full fragment IDs. Swapping that pair
preserves identity. All checks, encodings and ratios are C0.

## Refusals

`FCHEM-IO-MWD-INVALID` identifies an invalid moment ordering or missing source
declaration. `FCHEM-NUM-OVERFLOW` identifies an unrepresentable exact ratio.
An incompatible port count refuses `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`.

## Resources and cancellation

Each graph inherits the bounded molgraph input limit. A specification holds
one repeat unit and at most two terminal fragments. Text limits are 512 bytes
per field. A discrete distribution accepts at most 1024 populated masses. All
operations are synchronous with no I/O or detached work.

## Unsafe boundary and features

First-party code forbids unsafe Rust. There are no feature switches.

## Conformance

Independent exact-ratio fixtures, invalid-domain and overflow tests exercise
moment handling. Identity tests vary the repeat, termini, basis, source, values
and calibration. A compile-fail doctest prevents using the polymer specification
as the input to single-molecule formula accounting.

## Validity domain

Inputs comprise declared point moments and normalized discrete populations. A source or calibration label
does not authenticate an artifact or grant the right to use it. Interval
moments, raw detector traces, orientation-resolved termini, statistical
sequence, branched or network architectures and BigSMILES remain open.

## Authority

A `PolymerSpecId` names the declared record. It conveys no admission,
material-property estimate, measured purity or recipe-equivalent input.
