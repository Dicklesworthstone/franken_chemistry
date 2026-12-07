# CI: one command, `cargo xtask ci` (BD-027)

Plan §46.1, §46.5, §47.5, §47.6, §45.4, §54.10, §56.0; RULE 1.1; ADR-113; G-SUB-103. Beads: BD-027 (.01-.06),
BD-068.01, BD-603.

## The command

CI is one command, run on the candidate's working tree through the rch shim (`cargo` on `PATH`):

```
timeout 3600 cargo xtask ci --lane merge
```

No week-1 CI script exists in this tree (BD-003 wrote none), so nothing is replaced and no script is a CI command.
`cargo xtask ci --list` (with `--lane`) prints what a lane runs without running it. `--only a,b` runs a subset and is
reported as PARTIAL, never as a CI verdict.

What a run does, in order (`xtask/src/ci/`):

1. The registry self-check: every check §47.5 lists is registered in its lane, no name twice, every existing check has
   a planted and an honest arm, and every registered arm is a live `#[test]` (not `#[ignore]`d) (BD-027.02, CGR-06).
2. The RULE 1.1 config check: `.cargo/config.toml` holds `[build] jobs = 8`, `RAYON_NUM_THREADS` and
   `RUST_TEST_THREADS` at most 8.
3. On the nightly and weekly lanes, the disk preflight `sbh check --need 20G <workspace>`; when it fails the lane does
   not start and every check of the lane fails.
4. Every registered check of the lane, as a child of the same xtask binary (or a `cargo test` battery, or in process),
   at most `--jobs` (1..=8) at once, each under its own timeout and the lane's shared deadline. Children get
   `RUST_TEST_THREADS=8`, `RAYON_NUM_THREADS=8` and the candidate revision (`FCHEM_GIT_REV`).
5. On the merge lane, every journey whose `data/journeys/INDEX.toml` cadence is `EveryMerge`, once per declared profile,
   through `cargo xtask journey run` (BD-068.01, below).
6. The arm suites: one `cargo test -j 1 --locked -p <package> --test …` per package over the registered arms. A check
   passes only when its own run passed and, in the same CI run, each planted arm caught its plant and each honest arm
   passed its control. An arm that did not run, failed or was ignored fails its check.

It prints one line per check (and per lane step), the last output lines of each failure, and a summary naming every
failed check. Exit codes: 0 green; 1 any failure, each named (a failing check, a check that cannot start, a panic, a
timeout, a MISSING check, a red journey, a failed arm, a failed lane step); 3 nothing failed but the rch build path
refused something (`Unavailable`, §46.1: blocked, never failed and never green); 2 a usage or I/O error.

The log is §56.0 JSON lines (`--log`, default `<out-root>/ledger/ci/<lane>.<rev12>.jsonl`), each validated with
`cargo xtask check-log`'s reader before it is written: one registry line per check (lane, kind, owner, ids,
invocation), one line per check run (outcome, cause, arm counts), one line per arm and direction
(`ci/<check>/<suite>::<test>/planted|honest`, with libtest's verdict), one line per arm suite run, one line per
journey run (with the receipt's digest) and one lane line (checks, failed, unavailable, partial).

## Lanes (BD-027.03)

| Lane | Runs | Schedule |
|---|---|---|
| merge | every per-merge check of §47.5 and the `EveryMerge` journeys | every candidate, before the DSR compare-and-swap (§47.6, BD-603) |
| nightly | the batteries: the G-SUB-08 envelope battery, the lab (CG4-01, replay) battery, the G-SUB-101/102 accounting battery; MISSING: G-SUB-09 and the worker batteries (BD-183), G-SUB-100 (BD-606), G-SUB-104 and G-GYM-100 (BD-084) | the local scheduler entry below |
| weekly | LIVE: `check-stack-lock --integrity` and read-only `upstream-audit` (BD-605, G-SUB-105) | the local scheduler entry below |

Each lane runs under RULE 1.1: `timeout 3600` (a lane that does not fit is split, never given a longer limit;
`--lane-timeout` above 3600 is refused), at most 8 threads, `jobs = 8`, and `sbh` first on the heavy lanes.

Registered checks of the merge lane: check-schedule, check-scope, loc, check-contracts, check-layers,
`journey --check-schema --lint`, check-chem-claims, check-slots, check-corpus-licenses, check-non-deletion,
`check-tolerances --base HEAD`, check-closures, check-oracles, check-det-lints, check-cargo-env, check-color,
check-substrate, check-runtime-identity, check-stack-lock, check-licenses, check-journey-coverage, check-ratchet,
check-maturity, plan-check, plan-schedule, bundle-check, check-leads, check-gates, check-durability-horizon,
no-github-actions and the journeys. A §47.5 check that does not exist yet is registered MISSING
with its owning bead and fails every run until it exists. A check created later joins the registry in its own bead.

- `check-corpus-licenses` runs on every change under `data/` and on every merge (both through the merge lane), and before every `fchem-pack seal` (a seal proceeds only on the green receipt the check writes; §33.6, G-DATA-06).

## Journeys on every merge (BD-068.01)

Each `EveryMerge` journey runs on each candidate through `cargo xtask journey run <id> [--profile <p>]`, writing a fresh
receipt (with `crates_linked` and `crates_exercised`) under `<out-root>/ledger/journeys/<id>/`. The run loads the
registered invalidation events of `<out-root>/ledger/invalidations/*.event` through `EventRegister::load_dir` (a
rejected record is reported and derives nothing), hands the register and the invalidations it derives against the
journey's baseline receipt to the runner, and applies the outcome ratchet before the receipt is written. The baseline is
the journey's last clean receipt for that profile (not red, integrity `pass`, no invalidation), kept as
`ledger/journeys/<id>/baseline[.<profile>].json`. A journey is red on an integrity failure, a cancelled run, a `Failed`
stage, a stage outcome outside its allowed set that no registered event derives, or a regression; a red journey fails
the merge lane (exit 1) naming the journey and the stage. `Absent` is neither green nor red, and a withdrawal an event
requires is never red (INV-WEDGE-03).

## Nightly and weekly scheduling (no GitHub Actions)

The plan does not fix how the nightly and weekly lanes are scheduled without GitHub Actions [U]. Default: a local
scheduler entry on the operator's machine, in the checkout, that runs the lane through rch (crontab form, local time):

```
0 2 * * * cd <checkout> && FCHEM_GIT_REV=$(git rev-parse HEAD) RCH_ENV_ALLOWLIST=FCHEM_GIT_REV timeout 3600 cargo xtask ci --lane nightly
0 3 * * 0 cd <checkout> && FCHEM_GIT_REV=$(git rev-parse HEAD) RCH_ENV_ALLOWLIST=FCHEM_GIT_REV timeout 3600 cargo xtask ci --lane weekly
```

## No GitHub Actions

No GitHub Actions workflow exists or is relied on, and no file is present under `.github/workflows/` (§47.6 rule 1).
Integration goes through the local DSR qualification and compare-and-swap (BD-603; G-SUB-103). The merge lane's
`no-github-actions` check fails on any entry under `.github/workflows/`, tracked or not.

## ISA matrix (BD-027.04; the input to OPEN-SUB-102)

A recorded lane is an ISA the gate suite runs on through rch. The inventory is the rch worker inventory observed on
2026-12-01 (the single-ISA branch record's observation), given as counts with no worker names.

| ISA | Recorded lanes | Inventory (observed 2026-12-01) | Status |
|---|---|---|---|
| x86_64 | 16 | 16 `x86_64-unknown-linux-gnu` workers with a Rust runtime | live: every gate runs here |
| aarch64 | 0 | 1 `aarch64-apple-darwin` worker with a Rust runtime | not a recorded lane (OPEN-SUB-102) |

Two further workers in the inventory have no Rust runtime and run no gate.

With one recorded ISA the single-ISA branch holds (§45.4; §54.10; ADR-113): no operation claims `cross-isa`, and
CG5-02's cross-ISA arm is deferred, never `PASS` (owner: the operator, OPEN-SUB-102; date: month 2, at the BD-063
decision point; acquisition: an aarch64 rch lane recorded in this table with the CG5-02 goldens run debug and release on
it). The deferred entry is `docs/delivery/SINGLE_ISA_BRANCH.md`. **OPEN-SUB-09**: no GPU in the fleet; no lane, check or
gate assumes one.

## What a green run does NOT prove

A check that ran proves only that it ran on this candidate and passed; it says nothing about what the check cannot
see (each check's own NOT-checked list). The registered arms are the arms CI shows, not every arm a check needs. A run
on a local machine is not the rch ISA matrix. A green journey is not a passed exit or a scientific verdict
(INV-WEDGE-04, INV-WEDGE-06).
