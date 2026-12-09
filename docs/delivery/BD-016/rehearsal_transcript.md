# Week-1 Empty-Directory Rehearsal Transcript (`BD-016.03`, plan §41.5, §46.1, §50.0, §54.1; R3X AR05)

- **Bead:** `BD-016.03` (parent `BD-016`, WP-37, week 1)
- **Date:** `2026-12-09 UTC`
- **Worker / Job:** `hz4` (`j-30145446194184538`, `rch exec --job --worker hz4 --result-dir target/bd016_03_result`)
- **Build containment:** `build-containment: cooperative-exception` (`ADR-120` / `OPEN-OWN-01`)
- **Toolchain:** `nightly-2026-08-31` (`rustc 1.100.0-nightly (908501772 2026-08-30)`)
- **RULE 1.1 budget observed:** `334.6 s` remote execution (`428.7 s` total incl. sync), `2` cores (`-j 2`), `<= 16 GiB` (well within `<= 3600 s`, `<= 8 cores`, `<= 16 GiB`).
- **Authority:** `NoClaim` (reproducibility & lock-idempotence rehearsal; mints no physical claim).

---

## 1. Empty-Directory Isolation Setup

Created a fresh empty directory `E="/tmp/bd016_03_empty_1739679"` with **zero pre-existing `Cargo.lock` files** (`rsync -a --exclude=Cargo.lock` for `tests/admission-smoke/` and `probes/r002-tierb/`; root `Cargo.toml`, `rust-toolchain.toml`, `.cargo/` copied; `.deps/`, `crates/`, `xtask/` symlinked read-only; fresh `CARGO_TARGET_DIR=/tmp/bd016_03_target`). All three committed repository locks remained untouched.

---

## 2. Rehearsal Command Transcript & Lock Idempotence

| Step | Workspace | Command | Exit | Lock SHA-256 Before / After | Lock BLAKE3 (Generated) | Idempotent |
|---|---|---|---:|---|---|---|
| `BD-005/generate-lockfile` | `$E/tests/admission-smoke` | `cargo generate-lockfile` | `0` | `-> b248daee4782fe576037461fde6f0d3b8925198ee98dacea0113fb932b6c247b` | `b3:ab6858f22aca58a2dd64e2087ce3c17a0fc78ca9e72052160e5a01fc0aa384ad` | Generated once |
| `BD-005/metadata-locked` | `$E/tests/admission-smoke` | `cargo metadata --format-version 1 --locked` | `0` | `b248daee… == b248daee…` | `b3:ab6858f2…` (unchanged) | **PASS** |
| `BD-005/check-locked` | `$E/tests/admission-smoke` | `cargo check -j 2 --locked` (`38.63 s`) | `0` | `b248daee… == b248daee…` | `b3:ab6858f2…` (unchanged) | **PASS** |
| `BD-007/generate-lockfile` | `$E/tests/admission-smoke/a-star-check` | `cargo generate-lockfile` | `0` | `-> 7cd65753bd49becfc6ee2fa5910a855547a7c328cb99f4e34fc059d6f3152bb1` | `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577` | Generated once |
| `BD-007/metadata-locked` | `$E/tests/admission-smoke/a-star-check` | `cargo metadata --format-version 1 --locked` | `0` | `7cd65753… == 7cd65753…` | `b3:13dc8f87…` (unchanged) | **PASS** |
| `BD-008/generate-lockfile` | `$E/probes/r002-tierb` (from inside dir per `BD-008.01`) | `cargo generate-lockfile` | `0` | `-> 8f2bf23ac918b4be5dcd2bf95c0f751e4227917c1fc0b0f9850c3acd00ca0327` | `b3:91bdf14992834ece69e91b0bbd6ac78606bac857cc0e49360ad9b20365e4872f` | Generated once |
| `BD-008/metadata-locked` | `$E/probes/r002-tierb` | `cargo metadata --format-version 1 --locked` | `0` | `8f2bf23a… == 8f2bf23a…` | `b3:91bdf149…` (unchanged) | **PASS** |
| `BD-008/check-locked` | `$E/probes/r002-tierb` | `cargo check -j 2 --locked` (`4m 03s`) | `0` | `8f2bf23a… == 8f2bf23a…` | `b3:91bdf149…` (unchanged) | **PASS** |

---

## 3. Comparison with Committed Repository Locks (Unmodified by Rehearsal)

| Committed Lock Path | Committed BLAKE3 | Rehearsal Lock BLAKE3 | Note |
|---|---|---|---|
| `tests/admission-smoke/a-star-check/Cargo.lock` | `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577` | `b3:13dc8f870949b55c8d6900dc07c35008161c6ba74f6f4d305d1f4c9e5caa2577` | **Bit-for-bit identical** (0 external crates.io packages) |
| `tests/admission-smoke/Cargo.lock` | `b3:21b67a56db1233d53b691b01e01f00587fa367563e8ded90415bf6dc9661b81d` | `b3:ab6858f22aca58a2dd64e2087ce3c17a0fc78ca9e72052160e5a01fc0aa384ad` | Rehearsal resolved fresh crates.io patch versions (e.g. `serde 1.0.230`), then held byte-identical across all `--locked` commands; committed lock untouched |
| `probes/r002-tierb/Cargo.lock` | `b3:14d0ea63e7a9a6c0848ee3a1400e33e67314ef938225b80f640e961ccaad2d89` | `b3:91bdf14992834ece69e91b0bbd6ac78606bac857cc0e49360ad9b20365e4872f` | Rehearsal resolved fresh crates.io patch versions, then held byte-identical across all `--locked` commands; committed lock untouched |

---

## 4. Verdict

**PASS (`BD016_03_REHEARSAL_PASS`):** All three Week-1 locks were generated intentionally once from an empty directory on `nightly-2026-08-31` through `rch` within `RULE 1.1`, and every subsequent `--locked` command (`cargo metadata --locked`, `cargo check --locked`) succeeded with exit `0` and left each lock's hash unchanged.
