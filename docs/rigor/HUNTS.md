# Results of the closed hunts

These programs try to break the engine's claims. A program is listed here once every task in it is closed
and its close-out rerun has passed. Paths are relative to the repository root. Each program's full record,
with commands, exit codes, log rows and BLAKE3 hashes, is in `docs/delivery/FW-NN/CLOSEOUT.md`.

## FW-63 Push every input to its edge

- **What runs.** `crates/fchem-elements/tests/data/edges.toml` holds five tables:
  - formulas, including element counts at 2^53, 2^53 + 1, 2^127 − 1 and 2^127;
  - SMILES stereo counts;
  - reaction sides;
  - a shared weighing calibration;
  - admission protocol lines.

  Each row gives the answer inside the stated domain or the refusal code one step outside it.
- **Paths compared.** The same rows go through the Rust library, the CLI and the WebAssembly bridge.
- **In CI.** The `bridge-edges` merge-lane check runs the rows natively, together with a planted wrong row that
  must be caught.
- **Result.** At the close-out commit 6faa815, the five native tests passed, including the planted row. The
  wasm32 module 70059fcb, which runs on this site, passed the same tables in the browser runner, 13/13
  tests together with the alkane census.
- **Limits.** A passing row says nothing about the inputs between rows. The planted row shows that the runner
  rejects a wrong answer. It does not show that the table lists every edge.

## FW-64 Every case, not a sample

- **Alkanes.** Every alkane skeleton with up to twelve carbons matches OEIS A000602: 1, 1, 1, 2, 3, 5, 9, 18,
  35, 75, 159, 355. The skeletons come from 11,678 SMILES spellings, and no relabelling changed an identity.
  This runs in CI as the `alkane-census` merge-lane check.
- **Substituted alkanes.** Alcohols match A000598 for C1 to C12 and chlorides for C1 to C10. Alkanes counted
  with their stereoisomers, enantiomers apart, match A000628 for C1 to C12.
- **Molar mass.** Every formula with one or two of the 84 elements that have a standard atomic weight, each
  count from 1 to 64, was run through the engine and through `fchem-xcheck`. That is 14,284,032 formulas.
  `fchem-xcheck` is a separate checker with its own reader, its own table and its own rational arithmetic.
  The two agree exactly on every enclosure endpoint. A deliberate one-digit change to carbon's lower weight
  was caught on all 340,032 affected formulas.
- **Rerun.** `cargo test -p fchem-formula --test xcheck_exhaustive -- --nocapture`.
- **Limits.** The sweep covers one- and two-element formulas with counts up to 64. Larger formulas are sampled
  by `xcheck_differential.rs` (100,000 generated formulas and 430 literals from the repository), not
  enumerated.

## FW-65 Hunt for counterexamples

- **Method.** A corpus of 4,096 PubChem molecules was sealed in commit eb35ad1, before the hunt ran. Each
  accepted molecule was re-spelled by two seeded random traversals, which must keep its identity.
  Isotope, charge and stereo edits, which must change it, were also run. The scored run made 27,799
  comparisons. The engine accepted 3,932 originals.
- **Results.**
  - The run failed. Sixty re-spellings of 46 molecules were refused (`FCHEM-IO-SMILES-STEREO-AMBIG`)
    where they should have been read. Each was shrunk to a one-edit minimal witness. The cause, ring bonds
    with a direction read with inconsistent orientation, is fixed (fc-bd-001-9vlxm). Module 70059fcb
    reads all 120 original and minimal forms to matching identities.
  - No identity collision occurred in 3,932 isotope, 3,928 charge and 1,256 stereo edits.
- **Limits.**
  - 164 sealed originals received no comparison because the engine refused them. They include 94 stereo
    and 64 valence refusals.
  - The fixed module was checked on the exposed witnesses only. That is not a new blind test.

## FW-66 Standards on their own terms

- **OpenSMILES.** The specification's own examples run against module 70059fcb, both raw and in the browser:
  205 pass, 68 are refused with a declared reason, and 0 fail. The specification text is not redistributed.
- **Hill order.** Hill-order formulas from the engine agree with a second implementation on all 118 element
  symbols, all 13,924 ordered pairs, and 664 alkane skeletons written in 11,678 spellings.
- **Inventory.** The 14 public standards the project names each have an entry in `docs/rigor/STANDARDS.md`.
- **Limits.** Passing a specification's examples is necessary for conformance, not sufficient. The Hill
  comparison covers the stated inputs only.
