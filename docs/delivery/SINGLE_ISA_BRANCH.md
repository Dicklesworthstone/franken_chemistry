# Single-ISA branch record (BD-062.02)

Plan §45.4, §45.5, §54.0 rules 2 and 7, §54.10, §56.0 rule 4; ADR-113; OPEN-SUB-102. Recorded 2026-12-01 for M0.

Until an aarch64 lane is recorded, the single-ISA branch holds. Every operation that would claim `cross-isa` is
declared `same-isa` (`DeterministicPerIsa` at the §45.1 adapter boundary) with single-ISA portability in its crate's
per-operation `## Determinism class` table, and no `cross-isa` claim is minted. CG5-02's cross-ISA arm is the deferred
capability below: it is never `PASS` and never counted live (G-VV-100). Its test disposition is `NotApplicable`, and
neither `Pending` nor `NotApplicable` ever coerces to `CriterionMet`. CG5-02's x86-64 debug and release arms and its
PD-40 arm run live. Their digests are frozen in `registries/fchem-golden-couplings.json` under `x86_64-linux/debug`
and `x86_64-linux/release`, from rch runs of `crates/fchem-vv/tests/cg5_02_goldens.rs`.

The obligation generator and the declaration check are `fchem_vv::gauntlet::det::isa_branch`
(`crates/fchem-vv/tests/isa_branch.rs` reads this file).

## ISA matrix

`docs/delivery/CI.md` (BD-027) now exists alongside this branch record; this table remains the ISA matrix the
obligation generator reads (`crates/fchem-vv/tests/isa_branch.rs`). A recorded lane is an ISA the gate suite runs on
through rch. The inventory column is the rch worker inventory observed on 2026-12-01, given as counts with no worker
names.

| ISA | Recorded lanes | Inventory (observed 2026-12-01) | Status |
|---|---|---|---|
| x86_64 | 16 | 16 `x86_64-unknown-linux-gnu` workers with a Rust runtime | live: every gate runs here |
| aarch64 | 0 | 1 `aarch64-apple-darwin` worker with a Rust runtime | not a recorded lane (OPEN-SUB-102) |

Two further workers in the inventory have no Rust runtime and run no gate.

The aarch64 worker is reachable, but it is not a recorded lane. Recording it means three things: an entry in BD-027's
matrix, CG5-02's goldens run on it in debug and release, and the golden digests committed. That is OPEN-SUB-102's
acquisition, decided at BD-063. Until then, a run that happens to land on it is an observation. The golden runner logs
such a run `PENDING` and never `PASS`.

## Deferred capability: G-VV-CG5-02 cross-ISA arm

| Field | Value |
|---|---|
| gate | G-VV-CG5-02 |
| arm | cross-isa |
| owner | operator (OPEN-SUB-102); the owner if a second-ISA host is bought |
| date | month 2 (M0 exit; ADR-017: M0 = months 0–2), at the BD-063 decision point |
| acquisition | an aarch64 rch lane recorded in BD-027's ISA matrix (docs/delivery/CI.md), with the CG5-02 goldens run debug and release on it |
| disposition | NotApplicable: never CriterionMet, never counted live (G-VV-100; §56.0 rule 4) |

## Declarations on the branch

These crates carry the branch marker paragraph in `## Determinism class`, which covers each `cross-isa` in the table:
fchem-admit, fchem-claim, fchem-elements, fchem-formula, fchem-molgraph, fchem-packs, fchem-polymer, fchem-registry
and fchem-specimen. fchem-vv declares the branch in each cell ("cross-isa (fails closed to same-isa until
OPEN-SUB-102)"). fchem-formulation declares no `cross-isa`.

All previously open declaration items (`fchem-runtime`, `fchem-vv`, and `xtask`) have been resolved in their
respective `CONTRACT.md` tables (`OPEN_DECLARATIONS = &[]` in `crates/fchem-vv/tests/isa_branch.rs`).
