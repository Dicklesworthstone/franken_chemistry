# BigSMILES grammar suite: source record

BD-038.06 (D-009). The plan names no suite [U], so this suite was assembled for `fchem-polymer`'s M0 subset.

- **Published examples** (`origin` = `spec` in `suite.tsv`): copied verbatim from the BigSMILES line-notation
  specification v1.1, Olsen Lab, MIT, <https://olsenlabmit.github.io/BigSMILES/docs/line_notation.html> (page dated
  2019-11-11, read 2026-11-30). Strings the page gives as valid BigSMILES but that the M0 subset does not support are
  marked `outside` (the abbreviated form, a sequenced block copolymer and an indexed descriptor).
- **Local strings** (`origin` = `local`): written for this suite to cover the J-B-01 polyol shapes, the descriptor to
  `*`-site mapping around explicit `[H]` and bracket atoms, and the refusals of the subset (mismatched descriptors in
  units, terminals and end groups; descriptor counts; nesting; placeholders; malformed braces and brackets).

Verdicts: `valid` strings must parse; `outside` strings must refuse `FCHEM-IO-BIGSMILES-DESC`; `invalid` strings must
refuse with `FCHEM-IO-BIGSMILES-DESC` or a typed SMILES refusal from `fchem-molgraph` (`FCHEM-IO-SMILES-*`).

The suite tests the subset parser's grammar only. It is not the full BigSMILES parity suite (G-ID-07, M3), and a
string parsing here says nothing about whether the polymer it names exists or can be made.
