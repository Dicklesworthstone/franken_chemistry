# SR0 implementation status

This is a partial implementation of the M0 identity and formulation foundations, not a completed M0 gate or an admitted chemistry model. The comprehensive plan remains the specification. Full beads stay open until their complete acceptance evidence exists.

## Available foundation

- `fchem-elements`: 118 element-symbol identities, checked exact `Rational` and `RationalInterval` arithmetic, and typed refusals with repair actions. No sourced atomic-weight or nuclide-mass table is supplied.
- `fchem-formula`: the §13.2 formula grammar, nested groups, explicit isotope labels, hydrates, charge and deterministic canonical composition. Parsing is bounded to 16 KiB and 64 group levels.
- `fchem_formula::conservation::verify_reaction`: accepts signed rational coefficients, constructs the exact matrices and calls FrankenSim's conservation verifier unchanged. It checks element and charge bookkeeping; it does not solve reaction coefficients or establish chemical feasibility.

Charges use the normative sign-first grammar: `SO4-2` and `[Cu(NH3)4]+2`. A spelling such as `SO42-` is read literally as 42 oxygen atoms and charge −1, without guessing the author's intent. Isotope labels survive parsing, but isotope-bearing reactions refuse until there is a nuclide-conservation adapter.

## Build and source identity

Use the pinned `nightly-2026-08-31` toolchain:

```bash
cargo test --locked --workspace
cargo fmt --all -- --check
```

The production manifests pin FrankenSim to `dca8bbb841e4f1303660983800cd6b8f6343fa16`. Only `fs-qty` and its `fs-blake3` dependency are in the current normal dependency closure. There is no async runtime or crates.io dependency in this slice. The upstream checkout is read-only; no conservation or hashing implementation is copied into this repository.

Initial verification ran 25 passing Rust tests on the pinned nightly with an unchanged checkout of that upstream revision, using the owned-clone path fallback in an isolated validation manifest. The submitted first-party Rust source was identical. The cloud environment repeatedly disconnected and its normal Git dependency fetch did not complete; the Git source transport and the full substrate/DSR/rch admission gates are therefore not certified by that run. The lock records the same two upstream packages and the exact Git source identity. This is kernel test evidence, not a full G-SUB or §0.2 completion claim.

## Boundaries

Exact arithmetic describes the encoded inputs. It cannot make an uncertain measurement exact, establish a material identity, or grant `Verified` / `Validated` authority. No admission types or measured-data emitters exist in this slice.

All arithmetic is checked. A computation may conservatively refuse if a bounded intermediate exceeds its representation even where a more elaborate symbolic reduction could fit; it never substitutes a tolerance or rounded result. Rational intervals enclose their input box without manufacturing a dependence model.

Bead coverage is partial: BD-032's element identities and numeric foundation, BD-034's parser and conservation adapter. Atomic-weight source admission, molecular graphs, the full claim and admission stack, runtime/runner qualification and journey receipts remain open. New feature code is intended to plug into those owners, rather than create a parallel evidence system.
