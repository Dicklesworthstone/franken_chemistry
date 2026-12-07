# X-R1-8 Metadata Closure Report (`tests/admission-smoke/a-star-check/`)

> Bead: `BD-007` (`BD-007.01`, `BD-007.02`; plan §41.2, §41.4, §41.5, §44.1, G-SUB-03, OPEN-SUB-03).
> Recorded date: `2026-12-04`
> Authority: `NoClaim` (dependency-closure metadata record; mints no physical claim).

## Workspace and Lock Discipline (`BD-007.01`)

- **Workspace:** `tests/admission-smoke/a-star-check/Cargo.toml` (standalone `[workspace]`, excluded from both root `Cargo.toml` and `tests/admission-smoke/Cargo.toml`, not a probe, zero logic).
- **FrankenSim pin (FD-01..10, FD-18):** `git+https://github.com/Dicklesworthstone/frankensim` @ `dca8bbb841e4f1303660983800cd6b8f6343fa16`.
- **Committed lock BLAKE3 (`tests/admission-smoke/a-star-check/Cargo.lock`):**
  - Before `cargo metadata --format-version 1 --locked`: `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577`
  - After `cargo metadata --format-version 1 --locked`: `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577` (unchanged)
- **`cargo xtask check-stack-lock`:** `PASS check-stack-lock: 5 workspace(s), 20 row(s), 0 finding(s)` (includes `smoke:a-star-check`).

## Per-Crate Dependency Closure vs §41.2 Tier A Criteria (`BD-007.02`)

Computed directly from `cargo metadata --format-version 1 --locked` inside `tests/admission-smoke/a-star-check/` (normal + build edges):

| FD Row | Crate | Direct + Transitive Deps | `asupersync` in Closure | External Registry Crates | Tier A Classification (§41.2) |
|---|---|---:|---|---:|---|
| FD-08 | `fs-eproc` | 1 | `false` (0) | 0 | **Qualifies as Tier A** (pure FrankenSim leaf, zero `asupersync`, zero registry) |
| FD-09 | `fs-package` | 5 | `false` (0) | 0 | **Qualifies as Tier A** (pure FrankenSim leaf, zero `asupersync`, zero registry) |
| FD-09 | `fs-checker` | 6 | `false` (0) | 0 | **Qualifies as Tier A** (pure FrankenSim leaf, zero `asupersync`, zero registry) |
| FD-09 | `fs-crosswalk` | 0 | `false` (0) | 0 | **Qualifies as Tier A** (zero deps, zero `asupersync`, zero registry) |
| FD-10 | `fs-govern` | 6 | `false` (0) | 0 | **Qualifies as Tier A** (pure FrankenSim leaf, zero `asupersync`, zero registry) |
| FD-18 | `fs-rand` | 1 | `false` (0) | 0 | **Qualifies as Tier A** (pure FrankenSim leaf, zero `asupersync`, zero registry) |

## Admission Decisions & `OPEN-SUB-03` Closure (`BD-007.03`, `ADR-121`, `ADR-016.11`)

- **Executed command:** `cargo metadata --format-version 1 --locked` from inside `tests/admission-smoke/a-star-check/` on `nightly-2026-08-31` (`Cargo.lock` BLAKE3 `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577` unchanged before and after).
- **ADR closing `OPEN-SUB-03` (§53.0 rules 1 & 3):** **`ADR-121`** (recorded 2026-12-04 in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` App. J, App. K, §53.1 and `plan/spec/{adrs.toml,open_items.toml}`; replaces the default `"Admit each only after cargo metadata shows the in-repo set"`).

| FD Row | Crates | Decision (`ADR-016.11`) | Closure Citation | Harness / `G-SUB-01` Note (`BD-005`) |
|---|---|---|---|---|
| `FD-08` | `fs-eproc` | **admitted** | Table above (`1` dep, `0 asupersync`, `0 registry`, rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`) | Joins `tier-a-smoke` and `G-SUB-01` at its FD admission (`BD-005`); already linked in `main` (`fchem-vv`) |
| `FD-09` | `fs-package`, `fs-checker`, `fs-crosswalk` | **admitted** (all 3 crates qualify) | Table above (`5`/`6`/`0` deps, `0 asupersync`, `0 registry`, rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`) | Joins `tier-a-smoke` and `G-SUB-01` at its FD admission (`BD-005`); already linked in `main` (`fchem-vv`) |
| `FD-10` | `fs-govern` | **admitted** | Table above (`6` deps, `0 asupersync`, `0 registry`, rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`) | Joins `tier-a-smoke` and `G-SUB-01` at its FD admission (`BD-005`); `workspaces = []` until `fchem-durability` opens |
| `FD-18` | `fs-rand` | **admitted** | Table above (`1` dep, `0 asupersync`, `0 registry`, rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`) | Joins `tier-a-smoke` and `G-SUB-01` at its FD admission (`BD-005`); `workspaces = []` until M1 consumers open |

- **Verification log:** `docs/delivery/BD-007.03/log.jsonl` (produced by `planning/tools/verify_bd_007_03.py`, verified by `cargo xtask check-log`).

## Status and Open Boundaries

- All six Tier A\* / `fs-rand` crates satisfy §41.2's Tier A closure criteria (`0 asupersync`, `0 crates.io registry crates`) at FrankenSim rev `dca8bbb841e4f1303660983800cd6b8f6343fa16`.
- `OPEN-SUB-03` is closed by `ADR-121` (2026-12-04).
- `BD-007` remains open in `br` because its ancestor `BD-004` (`BD-003`) is open on the owner's `BD-003.01` ruling; no `--force` close was taken.
