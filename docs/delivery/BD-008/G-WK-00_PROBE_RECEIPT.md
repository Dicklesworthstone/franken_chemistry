# G-WK-00 (`BD-008`) Tier-B Probe Receipt — `probes/r002-tierb/`

> **Status:** **CLOSED PASS** verified on committed `HEAD = ac4612180a41def1b3e0403b757bae8fefb7c033`
> (following cooperative Rule-0 ratification of `ADR-124` / `BD-003.01` Option A, closure of parent blocker `BD-004`,
> post-Stage-0b `clippy --locked --no-deps --all-targets -- -D warnings` `exit=0` in `j-30145091876159688` on
> `vmi1167313`, and committed-`HEAD` 7/7 §41.7/§46.1 source/build admission re-stamp in `j-30145091876159778` on
> `vmi1264463` with bit-exact closure `b3:a4b8ece9…`). **`BD-008` and children `BD-008.01`–`.05` close cleanly over
> closed `BD-004` (`§56.0 rule 1`, zero `--force`).**
>
> **Expiry (§41.6 rule 6; ADR-016.8):** `probes/r002-tierb/` expires at `G-WK-01` and may only be retired by an explicit
> non-`Unavailable` retirement record (`docs/delivery/probe-retirement/r002-tierb.toml` or `probes/r002-tierb/RETIRED.toml`).
> While active, `probes/r002-tierb/Cargo.lock` stays in the active workspace set checked by `xtask check-stack-lock`.
>
> **Epistemic boundary (§6.0; NL-01; NL-05):** All numeric simulation outputs recorded below are strictly **`Estimated`**
> (`admitted: false`, `grants: []`). Zero bytes were written to `data/chemdb/`. This probe carries no production logic
> (`src/lib.rs` is empty) and is never a dependency of any workspace crate.

---

## 1. Mandatory Working-Directory Rule (`BD-008.01`)

Every Cargo command for this probe **MUST** execute with working directory `probes/r002-tierb/` (`cd probes/r002-tierb`),
**never** via `--manifest-path` from outside, because Cargo reads `probes/r002-tierb/.cargo/config.toml` from `CWD`.

Verified config checks (2026-12-06 UTC):

- Inside `probes/r002-tierb/`:
  - `cargo -Z unstable-options config get env.FRANKENSIM_DEPGRAPH_SALT` → `"franken-chemistry-r002-probe-v1"`
  - `cargo -Z unstable-options config get build.jobs` → `8` (inherited from root `.cargo/config.toml`)
  - `cargo -Z unstable-options config get env.RAYON_NUM_THREADS` → `"8"` (inherited from root `.cargo/config.toml`)
- Outside (repo root `/dp/franken_chemistry`):
  - `cargo -Z unstable-options config get env.FRANKENSIM_DEPGRAPH_SALT` → `error: config value env.FRANKENSIM_DEPGRAPH_SALT is not set`

Note: `FRANKENSIM_DEPGRAPH_SALT = "franken-chemistry-r002-probe-v1"` marks a development equivalence class only, never
verified graph evidence (`C017`, `§41.7 DESIGN 1`). Qualification builds in `workers/fsim-worker/` require a canonical
`FRANKENSIM_DEPGRAPH_RECEIPT` (`BD-078`).

---

## 2. Inputs, Toolchain & Artifact Digests (BLAKE3)

- **Toolchain (`rust-toolchain.toml`):** `nightly-2026-08-31` (`rustc 1.100.0-nightly (908501772 2026-08-30)`)
- **`OPEN-SUB-02` empirical result:** **NO dual-toolchain fallback required.** Both `fs-material` and `fs-bo` (plus
  `fs-thermal` and the full 47-crate `fs-*` Tier-A/B normal closure) resolved, checked, compiled to `.rlib`, linked, and
  executed on `nightly-2026-08-31`.
- **Canonical §43.1 workspace-root patches (`probes/r002-tierb/Cargo.toml`):**
  - `[patch.crates-io]` `asupersync = { path = "../../.deps/asupersync" }`
  - `[patch."https://github.com/Dicklesworthstone/frankensim"]` redirecting `fs-qty`, `fs-blake3`, `fs-obs`, `fs-ivl`,
    `fs-math`, `fs-evidence`, and `fs-matdb` to `../../.deps/frankensim/crates/<name>`.
- **Pinned `.deps/` clones** (materialized via `git clone --shared --no-checkout` + `git checkout --detach <rev>`, clean
  working trees, **no git worktrees**, gitignored by `/.deps/`):
  - `.deps/frankensim` → `dca8bbb841e4f1303660983800cd6b8f6343fa16`
  - `.deps/asupersync` → `9c64d5d890577de8d5ae414adf8250c14bc196bd` (v0.7.0, full non-sparse incl. `assets/dashboard.html`)
  - `.deps/frankenscipy` → `44c93c16bd84d52537acf47c56c698d46f344635`
  - `.deps/frankentorch` → `74df606bd5f1440d109deea115a0ab1bdf4cfd1b`
  - `.deps/frankensqlite` → `d5c68ea3ab4a938e4d6b38fdfbba86872c65e82f`
  - `.deps/franken_networkx` → `ab73033517f47250ac9477148fc055f148e838b0`
  - `.deps/franken_numpy` → `9b6b5828317dbeda36a6a9e53c8fa754527f0d0c`
  - `xtask check-stack-lock --integrity` confirmed **0** `stack-lock/integrity` and **0** `stack-lock/deps-head` findings
    across all 7 clones (after clean-tree + `deps_clone_blake3` + `normal_build_inputs_blake3` verification).

| File | BLAKE3 |
|---|---|
| `probes/r002-tierb/Cargo.lock` (before **and** after all `--locked` runs) | `b3:14d0ea63e7a9a6c0848ee3a1400e33e67314ef938225b80f640e961ccaad2d89` |
| `probes/r002-tierb/Cargo.toml` | `b3:eedb92f2ff938d077e8a232d0409da9709ec8f7cbc3e0205576586315b0cbb7e` |
| `probes/r002-tierb/.cargo/config.toml` | `b3:df8cea7d18e12dde93f69ac6b45cf888067245ae35d16d3d0b5a3ff826860d5f` |
| `probes/r002-tierb/src/lib.rs` | `b3:23fff31be6f4d681951d931c497e9003b127a3544158b36fb737fae973b6e5fa` |
| `probes/r002-tierb/tests/tierb_smoke.rs` (4-test suite; prior 2-test `b3:5c49ddeb…`) | `b3:c281fb36224295eb9d84fa5851255de2a13d988d766d688ef1f791a94f42ffc9` |
| `probes/r002-tierb/examples/pcm_touch_experiment.rs` | `b3:7dbca5ce0713e2dc9d63b43cc54f3883ad77ba7082916b8d135d8818c895dd7b` |
| `docs/delivery/BD-008/pcm_touch_experiment.json` | `b3:55157892e17e18c8a093f2802bc4ebe0ec0a253bf38b8ed048fe9005f09b6251` |
| `probes/r002-tierb/examples/ja_cyclic_hysteresis_experiment.rs` | `b3:bff25fd41b73a673f79a3453d21cbc785ff1b1b7385dbdccedacf6e9cf13d097` |
| `docs/delivery/BD-008/ja_cyclic_hysteresis.json` | `b3:93d575e9d3f760fe5aea0f334613814de6cdd18f923d6cdf4393d3fc5c3ab311` |
| `probes/r002-tierb/examples/jb_coating_dma_experiment.rs` | `b3:3687dc6f34ff015d65441b5ff0e51c9463b105da240c8002d68810d156aa9f06` |
| `docs/delivery/BD-008/jb_coating_dma.json` | `b3:0192e6558ad56f59a011df13e7c1883acb5b6fd988b4cadd343dd7445c2ca385` |
| `planning/tools/verify_bd_008_02_source_admission.py` | `b3:ed67d135d7791bb9ecf1088cdb6b63f3178ecc3d83218a7c9cca2ddd97181372` |
| `docs/delivery/BD-008/bd_008_02_log.jsonl` (post-commit `ac461218` stamp; prior `873b852a` `b3:30f802c2…`) | `b3:89afa2f1ac0b2351e551d25a9b7fb4b652564bfb2d18f565c516a8b9920a9005` |
| `franken-stack.lock` | `b3:30a95a3250504502afd1308aba5663971530d89fe22f273a1a6caaaec1367c66` |
| `upstream.lock` | `b3:0524d39c8eef528627280b3c0bf1837781d26f7d02dd2db4bda317b9d4d85d54` |
| `docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md` (immutable baseline check) | `b3:a2ef76dd2889f3bdd7e99c189c01d374e8b46ac9c79c8d246d4a32de0acd43f0` |
| `docs/delivery/BD-015_PCM_COMPOSITE_DOIS.md` (immutable baseline check) | `b3:2ee05fe8f6a5ddcb00363fefb74dd28f889013e7dcdc9e6a12786ca0a39e2e7e` |

---

## 3. Critical Operational Finding (`rch` Virtual-Workspace Sync — Relevant to `BD-078`)

`.deps/frankensim` is a **virtual** Cargo workspace root (`[workspace]` without `[package]`). During closure sync,
`rch` (`2.1.37`) transfers `.cargo/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and `crates/*`, **omitting**
non-crate-directory files at the virtual workspace root. Auditing every `build.rs` and multi-line `include_str!`/
`include_bytes!` across all 47 `fs-*` packages in `probes/r002-tierb` found **exactly 3** such files (`7.0 KB` total):

| Path under `.deps/frankensim/` | Bytes | SHA-256 | Reader |
|---|---:|---|---|
| `constellation.lock` | 1,947 | `6f1241fcbd72c8f6da6d877cf1bb5d6ba9c2d9c092ee201580c8f686f9b8d788` | `crates/fs-la/build.rs:494` |
| `data/matdb/seed-v1/breath-woodwind-exhaled-coltman1966-nederveen1969/manifest.tsv` | 696 | `7479fb5b24db29dd3be4d819537d7f76d63f09750241f78fa89bc00ecb3b83d4` | `crates/fs-material/src/gas_species/input.rs:387` |
| `data/matdb/seed-v1/breath-woodwind-exhaled-coltman1966-nederveen1969/properties.tsv` | 4,348 | `d8dce35d354c0a6c443eb351fb2324273eb6b0f83a0b7816105e400434b3256e` | `crates/fs-material/src/gas_species/input.rs:390` |

Once those exact pinned bytes were mirrored onto the worker checkout (SHA-256 verified, surviving subsequent incremental
`rch` rsyncs; note `.deps/asupersync` is a package workspace root so `assets/dashboard.html` synced automatically), all
builds succeeded cleanly.

**`xtask check-stack-lock` companion fix:** Added fail-closed `.deps/` path verification for `worker` and `probe:*`
workspaces in `xtask/src/check_stack_lock/eval.rs` (requiring **both** `.deps/<repo>` `HEAD == row.rev` **and**
resolved `manifest_path` contained inside `<repo_root>/.deps/<repo>/` with no `..` traversal, while registering into
`shared_revs` and keeping `main` strictly git-pinned). Verified by `g_sub_03_stack_lock` (`3/3`) + `g_sub_105_integrity`
(`4/4`, `j-30139647887672203`, `vmi1149989`) and zero-warning clippy (`j-30139647887672210`, `vmi1149989`).

---

## 4. `G-WK-00` (`BD-008.03`) & `G-SUB-02` (`BD-008.04`) Gate Commands and Cost

All Cargo commands executed inside `probes/r002-tierb/` (except the `^0.6` planted arm in an isolated scratch copy).

| Stage | Command | Worker / Job | Exit | Cost (wall / compile / RSS) | Result |
|---|---|---|---:|---|---|
| `g-wk-00/fs-material/tree` | `cargo tree --locked -p fs-material --edges normal` | local (Darwin) | `0` | `<1s`, `179` unique normal pkgs | **PASS** (`1` `asupersync v0.7.0`, `0` dup `fs-*`) |
| `g-wk-00/fs-bo/tree` | `cargo tree --locked -p fs-bo --edges normal` | local (Darwin) | `0` | `<1s`, `174` unique normal pkgs | **PASS** (`1` `asupersync v0.7.0`, `0` dup `fs-*`) |
| `g-wk-00/fs-thermal/tree` | `cargo tree --locked -p fs-thermal --edges normal` | local (Darwin) | `0` | `<1s`, `175` unique normal pkgs | **PASS** (`1` `asupersync v0.7.0`, `0` dup `fs-*`) |
| `g-wk-00/fs-material/check` | `cargo check -j 1 --locked -p fs-material` | `vmi1167313` / `j-30139647887672300` | `0` | `177.9s` pipeline (`123.3s` incr. compile; `257.3s` total) | **PASS** on `nightly-2026-08-31` |
| `g-wk-00/fs-bo/check` | `cargo check -j 2 --locked -p fs-bo` | `vmi1293453` / `j-30139647887672317` | `0` | `861.0s` pipeline (`691.0s` cold 175-crate compile; `938.9s` total) | **PASS** on `nightly-2026-08-31` |
| `g-wk-00/fs-la/no-salt-planted` | `env -u FRANKENSIM_DEPGRAPH_SALT -u FRANKENSIM_DEPGRAPH_RECEIPT <fs-la build_script_build>` | `vmi1293453` | `101` | `<1s` | **CAUGHT** — panicked at `fs-la/build.rs:343:5` (`GEMM build identity requires dependency-graph evidence (bead fz2.6)`) |
| `g-sub-02/probe/honest` | `cargo metadata --format-version 1 --locked` | local (Darwin) | `0` | `<1s`, `235` total pkgs, `47` unique `fs-*` | **PASS** (`asupersync_count = 1`: `path+.../.deps/asupersync#0.7.0`) |
| `g-sub-02/probe/planted-0.6` | `cargo metadata --format-version 1` (scratch copy adding `asupersync = "^0.6"`) | local (Darwin) | `0` (`2 != 1`) | `<2s`, `236` total pkgs | **CAUGHT** (`asupersync_count = 2`: `crates.io 0.6.2` + `path 0.7.0`) |
| `experiment/tierb_smoke` | `cargo test -j 2 --locked --test tierb_smoke` | `vmi1293453` / `j-30139647887672340` | `0` | `3,443.7s` cold debug `.rlib` compile (`0.22s` test exec; `3,563.3s` pipeline; `3,648.8s` wrapper incl. preflight; sampled peak `fs-material` `2.6 GiB`, concurrent `asupersync` `9.0 GiB`) | **PASS** (`2/2` tests; **Rule 1.1 note:** wrapper incl. preflight overran `3600s` by `48.8s` due to concurrent sibling `asupersync` build on shared worker; remote cargo itself finished in `3,443.7s < 3,600s`) |
| `experiment/pcm_touch_experiment` | `cargo run -j 1 --locked --example pcm_touch_experiment` | `vmi1293453` / `j-30139647887672376` | remote `0` (local `102` `RCH-E327`) | `415.3s` pipeline (`243.0s` build+run; `32s` standalone exec; `35s` `--json` exec) | **PASS** (`Estimated`, `admitted: false`; local exit `102` is expected Linux ELF → macOS download refusal) |
| `r002/bd-008-02/7-arms` | `python3 -I planning/tools/verify_bd_008_02_source_admission.py` | local (Darwin) | `0` | `19s` (`0` compiles on planted/unbuilt arms; `probe_unchanged=true`, `deps_clean=true`) | **PASS** (`7/7` §41.7/§46.1 arms; `bd_008_02_log.jsonl` `7/7` `check-log`) |
| `g-wk-00/r002-tierb/clippy` | `cargo clippy -j 1 --locked --no-deps --all-targets -- -D warnings` | `vmi1167313` / `j-30141097439133802` | `0` | `51.5s` pipeline (`5.1s` incr. compile; `148.7s` wrapper; SSH mux `60s`) | **PASS** (`0` warnings/errors on `r002-tierb`; note `ja_cyclic_hysteresis_experiment.rs` had a subsequent 12-line Stage-0b fix rebuilt warning-free in `j-30141097439133847`) |
| `g-wk-00/tierb-smoke-4/test` | `cargo test -j 1 --locked --test tierb_smoke` | `vmi1293453` / `j-30141097439133808` | `0` | `130.0s` pipeline (`9.83s` incr. compile, `13.4s` remote cmd, `0.05s` test exec; `210.1s` wrapper) | **PASS** (`4/4` tests across all 3 Tier-B engines + `fs-bo`) |
| `g-wk-00/jb-coating-dma/run` | `cargo build -j 1 --locked --example jb_coating_dma_experiment` + standalone ELF exec | `vmi1293453` / `j-30141097439133819` | remote `0` (local `102` `RCH-E327`) | `121.0s` pipeline (`19.4s` dual-example build; `3.85s` human / `4.49s` `--json` exec) | **PASS** (`Estimated`, `admitted: false`, `FCHEM-DUR-SERVICE-LIFE` refusal preserved) |
| `g-wk-00/ja-cyclic-hysteresis/run` | `cargo build -j 1 --locked --example ja_cyclic_hysteresis_experiment` + standalone ELF exec | `vmi1293453` / `j-30141097439133847` | remote `0` (local `102` `RCH-E327`) | `161.1s` pipeline (`13.8s` incr. build, `0` `r002-tierb` warnings; `15.85s` human / `16.73s` `--json` exec) | **PASS** (`Estimated`, `admitted: false`, Stage-0b `|T_cell - T_base| <= 0.01 K`) |
| `g-wk-00/r002-tierb/clippy-post-stage0b` | `cargo clippy -j 1 --locked --no-deps --all-targets -- -D warnings` (on `bff25fd4…`) | `vmi1167313` / `j-30145091876159688` | `0` | `1,041.5s` pipeline (`897.5s` 192-crate build; `1,260.1s` wrapper <= `3,600s`; SSH mux `60s`) | **PASS** (`0` warnings/errors in `r002-tierb`; `Cargo.lock` unchanged `b3:14d0ea63…`) |
| `fw50/bd008-closeout/verify` | `verify_bd_008_02_source_admission.py` against real compiled `xtask` stamped with committed `ac461218` | `vmi1264463` / `j-30145091876159778` | `0` | `44.0s` pipeline (`15.7s` remote cmd; `0` compiles on planted/unbuilt arms) | **PASS** (`7/7` arms; bit-exact `live_probe_closure = b3:a4b8ece9…`; `check-log 7/7 PASS`) |

**SSH multiplexing tip (`rch 2.1.37`):** For the 168-root dependency closure sync, passing `RCH_SSH_CONTROL_PERSIST_SECS=60 RCH_SSH_SERVER_ALIVE_INTERVAL_SECS=15` multiplexes all rsync sub-roots over one persistent SSH session and eliminates transient `kex_exchange_identification` `MaxStartups` resets (`sync 46–147s`).

### 4.1 `BD-008.02` §41.7 Source & §46.1 Build Admission Harness (7/7 Post-Commit Verified Arms)

Executed via `planning/tools/verify_bd_008_02_source_admission.py` first in an isolated local Darwin scratch tree (`bd_008_02_run_1796567602` on `873b852a`, retained per Rule 1) and re-stamped on committed `ac461218` against real compiled `xtask` (`j-30145091876159778` on `vmi1264463`, `bd_008_02_log.jsonl` `b3:89afa2f1…`); validated by `xtask check-log docs/delivery/BD-008/bd_008_02_log.jsonl` (`7/7` lines, `0` findings):

- `r002/source-admission/missing-revision/planted` → `Unavailable` (`0` compiles; `deadbeef…` absent, never falls back to branch `HEAD`).
- `r002/source-admission/missing-revision/honest` → `PASS`.
- `r002/source-admission/wrong-blob/planted` → `FAIL` (`0` compiles; 1-byte mutation in `fs-bo/src/lib.rs` caught pre-compile: expected `b3:1db39e0d…` != actual `b3:0d99a7db…`).
- `r002/source-admission/wrong-blob/honest` → `PASS`.
- `r002/source-admission/changed-input/planted` → `FAIL` (API-preserving comment edit + probe salt config edit both reject stale receipt).
- `r002/source-admission/changed-input/honest` → `PASS`.
- `r002/build-admission/unbuilt-form` → `Unavailable` (`0` compiles, `g_wk_00_failed: false`).

Exact §41.5 `normal_build_inputs_blake3` closure digests (invariant to example/test edits):
- `fs-material,fs-bo,fs-thermal`: `b3:6717e3611bc659e8f4a506b7c5bbbdeaa7abc8239f2af2f12e48890d95495d7e`
- `asupersync`: `b3:a38df0b25bdfaca917086fa87355c8ba88b330f7c38955c2ed86d5bd49386ba9`
- `fs-bo`: `b3:1db39e0d0307e6cb541cfc60576064d1e55a365517178d9f440527c7ffd9857e`
- `live_probe_closure`: `b3:a4b8ece9627eb99f5896c6efd0db335d7c0991699616be8a279f9b87767b0ec0`

**Lock idempotence:** `probes/r002-tierb/Cargo.lock` BLAKE3 remained `14d0ea63e7a9a6c0848ee3a1400e33e67314ef938225b80f640e961ccaad2d89`
before and after every `--locked` command (`0` bytes changed).

---

## 5. Live Virtual Chemistry Experiment Summary (`Estimated`, Unadmitted)

Full machine-readable output: `docs/delivery/BD-008/pcm_touch_experiment.json`.
Physics stack: `fchem-elements::Rational` + `fs-material::phase::composite::PcmComposite` (exact `dT/dH = 0` latent
plateau, zero smoothing) + `fs-material::thermal::solid::PureSolidThermalLaw` +
`fs-thermal::enthalpy::conduction::implicit::ImplicitConductionChain` (`EnergyAudit` + `EntropyAudit`) +
`fs-bo::minimize` (Matérn-5/2 GP + Sobol QMC + Expected Improvement, `seed = 20261206`).

Verified CC-BY-4.0 literature parameters (Crossref-verified, **not** ingested into `data/chemdb/`):
- `10.3390/ma11101896` (`PMC6212961`, Crossref BLAKE3 `f82452c3df8b583d...`): crude-glycerol PU foam + BASF Micronal DS 5008 X (`ΔH_m = 103.3891 J/g`).
- `10.3390/polym13121987` (`PMC8235355`, Crossref BLAKE3 `8facdaaad63dfb9c...`): recycled LLDPE + 30 wt% paraffin wax foams (`P1, P05, PW1, PW05`, fresh & post-leakage).

Key verified highlights (all **`Estimated`**):
1. **Rational latent-budget conservation (`10.3390/ma11101896` Table 2):** All 5 PCM-loaded foams match exact `w_pcm × 103.3891 J/g` within `|z| ≤ 0.24` (`-0.24` to `+0.12`).
2. **Carslaw–Jaeger analytical check (neat `PUF`, `L=50 mm`, `N=60`, `dt=0.25 s`, `R_c=0.002 m²·K/W`):** `-9.05%` at `1 s` (early boundary-layer stencil), `-1.60%` at `5 s`, `-0.79%` at `10 s`, **`-0.26%` at `30 s`** (`2.61307` vs `2.61985 kJ/m²`); max `|residual| = 4.441 × 10⁻¹⁴ J`, `ΔS_cond = +0.002381 J/K`.
3. **Regime A — skin touch (`22 °C → 34 °C`, `L=15 mm`, `N=24`, `dt=1 s`, all `|res| ≤ 2.13 × 10⁻¹³ J`):**
   - `PUF-PCM10.0` vs neat `PUF` @ `180 s`: **`20.00` vs `5.74 kJ/m²`** (`3.48×` including density, `c_p`, and latent heat; `40.7%` PCM melted, melt front `5.94 mm`).
   - `PUF-EG1.00-PCM5.0` (1% EG + 5% PCM) vs `PUF-PCM5.0`: `k` `+18.9%` lifts `Q180s` from **`15.51` → `18.76 kJ/m²` (`+21.0%`)** at half the PCM loading of `PUF-PCM10.0`.
   - **Wrong-`Tm` foil (`PW1`, `Tm = 42.7 °C > 34 °C`):** `0.0%` melted (`PASS`, zero spurious melt).
   - **Failed-recharge foil (`PUF-PCM10.0` pre-melted at `28 °C`):** `Q180s = 7.75 kJ/m²` (`-61.3%` vs recharged `22 °C`).
4. **Regime B — warm electronics case (`22 °C → 55 °C`, `10.3390/polym13121987`):**
   - Tabulated `e(c_p)` vs `e(α)` agrees within `≤ 0.1 J/(m²·K·s^0.5)` on all 6 rows.
   - `PW1` Table-4 fresh (`22.4 J/g`) vs Table-6 post-leakage (`14.8 J/g`): `67.95 → 66.81 kJ/m²` (`-1.7%`; deeper melt front `4.06 → 5.31 mm` from lower `Tm` `42.7 → 39.7 °C`, and sensible capacity dominates over a `33 K` swing). `PW05` (`25.1 → 14.0 J/g`): `49.19 → 46.97 kJ/m²` (`-4.5%`).
5. **Grid & timestep refinement (`PUF-PCM10.0` @ `34 °C`):** `Q180s` converges monotonically (`19.8925` → `19.9979` → `20.0305 kJ/m²` for `N/dt = 12/2s`, `24/1s`, `48/0.5s`; observed order `p ≈ 1.69`; `0.16%` difference between `24/1s` and `48/0.5s`).
6. **Closed-loop Bayesian optimization (`fs-bo`, 10 Sobol init + 14 EI = 24 live implicit PDE solves):**
   - Reference `PUF-PCM10.0` (on BO `N=16, dt=2s` mesh): `loss = -4.736`, `Q120s = 16.20 kJ/m²`, `q1s = 642.2 W/m²`.
   - Initial Sobol best: `loss = -9.393`.
   - Sequential EI optimum (`#19`): **`loss = -13.105`**, **`Q120s = 28.69 kJ/m²` (`+77.1%`)**, `q1s = 662.9 W/m²`, `w_pcm = 0.350`, `Tm = 25.57 °C` (right at the `25.5 °C` recharge margin knee), `k = 0.0350 W/(m·K)` (minimizing cold-shock flux), `t_surf(10s) = 25.57 °C` (pinned on exact `dT/dH = 0` plateau), `|res| = 1.14 × 10⁻¹³ J`, `ΔS_cond = +0.026859 J/K`.

**Caveats:** Equilibrium sharp melting only (no supercooling hysteresis `ΔT_sc`, capsule-shell mechanics, or cyclic
leakage kinetics). `PUF-PCM2.5` `c_p` is linearly interpolated and `PUF-PCM7.5/10.0` held at the `1620 J/(kg·K)` floor
pending `10.3390/ma11101896` Table S1.

### 5.1 Flagship J-A Experiment #2 — Cyclic Nakamura Crystallization & Supercooling Hysteresis (`Estimated`)

Full machine-readable output: `docs/delivery/BD-008/ja_cyclic_hysteresis.json` (`7,201 B`, `b3:93d575e9…`).
Physics stack: `fs-material::phase::crystallization::CrystallizationCaloricPair` + `fs-thermal::crystallization::TabulatedCrystallizationRate` (`K(T) == 0` strictly on `[Tc, Tm]`, Avrami `n = 2.0`) + `fs-thermal::enthalpy::crystallization::CrystallizationSimulation` (`.with_equilibrium_remelting(...)`, `CrystallizationAudit`) + `fs-bo::minimize` (`seed = 20261207`).

1. **Irreversible-remelting negative control:** `CrystallizationSimulation` without `.with_equilibrium_remelting(...)` refused heating past `Tm` (`PASS`).
2. **Stage-0b equilibration verification:** `surface_area_m2 = 3 * area_m2` during conditioning (giving every cell `>= area_m2` bath side area after subtracting both `area_m2` contact link faces; insulated via `htc = 0` for strictly 1-D Cycles 1/Rest/2) verified `|T_cell - T_base| <= 0.01 K` on every cell prior to Cycle 1.
3. **LLDPE/wax dead-band sweep (`10.3390/polym13121987`, equal-ΔT `T_base = T_rec`, `T_hot = 55 °C`, `t_touch = 180 s`, `t_rest = 600 s`, max `|res| = 2.02 × 10⁻¹³ J`):**
   - `PW1` (`Tm = 42.7, Tc = 38.4 °C, ΔT_sc = 4.3 K`): deep-subcool `22 °C` `Xrec = 100.0%` (`67.43 → 65.86 kJ/m²`, `97.7%`; **0.8%** agreement vs `ImplicitConductionChain`'s `67.95 kJ/m²`), near-`Tc` `36.4 °C` `78.6%` (`93.3%`), dead-band `40.55 °C` **`X1 = 23.5% → Xrec = 10.9%`** (post-touch inward conduction melts extra crystal that cannot recrystallize inside `[Tc, Tm]`, `36.15 → 26.93 kJ/m²`, **`74.5%`** retained).
   - `PW1_afterL`: deep-subcool `97.6%` (`66.20 → 64.59`), near-`Tc` `93.9%`, dead-band `38.0 °C` `Xrec = 0.0%` (`38.60 → 31.21 kJ/m²`, **`80.8%`**).
   - `PW05` (`ΔT_sc = 5.8 K`): deep-subcool `99.1%` (`48.23 → 47.82`), near-`Tc` `93.0%`, dead-band `40.0 °C` `Xrec = 20.2%` (`29.32 → 19.43 kJ/m²`, **`66.3%`**).
   - `PW05_afterL`: deep-subcool `99.0%` (`46.02 → 45.56`), near-`Tc` `93.0%`, dead-band `38.5 °C` `Xrec = 0.0%` (`27.92 → 20.29 kJ/m²`, **`72.7%`**).
4. **J-A `PUF-PCM10.0` skin-touch retention (`10.3390/ma11101896`, `Tm = 25.78 °C`, `T_rec = 22 °C → 34 °C`, max `|res| = 1.79 × 10⁻¹³ J`):**
   - All 8 sweep rows share identical `Q1 = 19.8886 kJ/m²` and `X1 = 49.6%` (matching `ImplicitConductionChain`'s `19.8925` @ `N=12` / `19.9979 kJ/m²` @ `N=24` to `0.5%`).
   - `ΔT_sc = 0.5 K`: `Q2/Q1 = 88.2%` (`300 s`, `Xrec = 89.6%`) / `98.6%` (`900 s`, `100.0%`).
   - `ΔT_sc = 2.0 K`: `82.6%` (`300 s`, `65.0%`) / `96.9%` (`900 s`, `99.4%`).
   - `ΔT_sc = 4.0 K` (`Tc = 21.78 °C`) & `6.0 K` (`Tc = 19.78 °C`): identically trapped in dead-band (`Xrec = 46.2%`, `Q2 = 14.4987 kJ/m²` = `72.9%` @ `300 s`, `15.3957 kJ/m²` = `77.4%` @ `900 s`).
5. **Closed-loop cyclic BO (`fs-bo`, `8` Sobol + `10` EI = `18` live 2-cycle PDE solves, `ΔT_sc = 4.0 K`, `T_rec = 22 °C`, `300 s` rest):**
   - Naive single-touch equilibrium optimum (`Tm = 25.57 °C, Tc = 21.57 °C < 22 °C`): `loss = -16.618`, `Q1 = 23.83 → Q2 = 16.62 kJ/m²` (`Xrec = 75.2%`).
   - Sequential EI optimum (`#15`): **`loss = -36.993`**, **`Q1 = 40.67 → Q2 = 38.24 kJ/m²` (`+130.1%` on `Q2`, `94.0%` retention)**, `Xrec = 95.4%`, `w_pcm = 0.300`, **`Tm = 28.14 °C` (`Tc = 24.14 °C`, `+2.57 K` shift above single-touch optimum)**, `k = 0.1100 W/(m·K)` (note: cyclic objective omits the single-touch cold-shock flux penalty, so higher `k` improves both melt depth and 300 s heat rejection).

**Caveat:** Nakamura `K_max` (`0.015–0.025 s⁻¹`) and `n = 2.0` are explicit parametric assumptions (`Estimated`), not fitted to isothermal DSC curves.

### 5.2 Flagship J-B Experiment — Soft-Touch PU Coating DMA, Prony-WLF & Dahlquist Screen (`Estimated`)

Full machine-readable output: `docs/delivery/BD-008/jb_coating_dma.json` (`8,413 B`, `b3:0192e655…`).
Source: verbatim CC-BY-4.0 Tables 2–4 of `10.3390/polym13081255` (`PMC8069015`, Crossref `b3:3c254df805d392ac…`; **not** written to `data/chemdb/`).
Physics stack: `fs-material::visco::{FractionalZener, lower_to_prony}` (forward-mode AD gradients + NNLS passive Prony lowering, `[0.05, 50.0] Hz`) + `TemperatureShift` (WLF, `C1 = 12.0, C2 = 55.0 K` parametric) + `ThermoMaxwell` (`HistoryIntegration::ExactStrainRamp`) + `fs-bo::minimize` (`seed = 20261208`).

1. **Affine rubber-elasticity check (`ν = E'(Tα + 50 °C) / (3 R T)` vs Table 3):** `L1` `220.5 vs 221` (`-0.25%`), `L2` `242.9 vs 243` (`-0.06%`), `T1` `191.5 vs 192` (`-0.28%`), `T2` `160.3 vs 160` (`+0.18%`), `D2` `709.2 vs 710` (`-0.12%`); **`D1` flagged as `ANOMALY`** (`2750.0 mol/m³` vs `n.d.`, `E' = 21 MPa` with `GC = 75%`, `SI = 275%`).
2. **Certified Prony lowering + WLF + `ExactStrainRamp` (`32 °C`, `0 → 2%` in `1 s`, hold `10 s`, unload `1 s`):**
   - `N_p = 15–16` passive branches, **`sup_rel_err = 0.0003–0.00035`** (vs `0.08` cap).
   - All 3 negative controls refused (`OutOfBand`, WLF pole inside support, WLF out-of-support).
   - **`numerical_dissipation = 0.0`** on all 6 coatings, max per-step `|res| = 4.55 × 10⁻¹³ J/m³`.
   - `D2` (`Tα = +33 °C`, right at `32 °C` skin touch): `E'32 = 83.57 MPa`, `tan δ = 0.702`, `σpk = 1112.5 → σ10 = 320.4 kPa` (`71.2%` relaxation drop; note `work_in_j_m3 = 13,798 J/m³` records the loading ramp only — forced 1 s unload drives compressive stress and supplies the remaining work for `17,517 J/m³` total cycle dissipation). `L2` (`Tα = +7 °C`): `E'32 = 3.03 MPa`, `tan δ = 0.291`, `2.6%` drop. `L1/T1/T2` (`Tα <= -14 °C`): rubbery `0.0%` drop.
3. **Hypothetical scission Dahlquist tack screen (`1 Hz, 32 °C, E'_D = 0.90 MPa`):** `T2` crosses `TACK-RISK` at `f_net = 0.70` (`0.884 MPa = 0.98×`), `L1` reaches boundary at `f_net = 0.50` (`0.904 MPa = 1.00×`) and `TACK-RISK` at `0.30` (`0.61×`), `L2` stays `CLEAR` at `0.70` (`2.26×`) and crosses at `0.30` (`0.98×`), `D2` stays `CLEAR` to `0.15` (`7.16×`, hard/leathery Shore A `85.2`).
4. **Closed-loop soft-touch BO (`fs-bo`, `8` Sobol + `12` EI = `20` evals, series-median `E_glass = 1.3 GPa`):** Ref `L2` (`E'32 = 2.80 MPa` under median `E_glass` vs `3.03 MPa` with verbatim `2.2 GPa`) gives `loss = 6.776` (aged-50% `E'/E_D = 1.26× < 2×`); best candidate (`#3`, Sobol init) achieves **`loss = 0.876`**, `E'32 = 5.32 MPa`, `tan δ = 0.189`, aged-50% **`2.52×`** (`ν = 480.2 mol/m³, Tα = +3.73 °C, α = 0.396`).
5. **Mandatory durability refusal (`J-B-02`, `§39`, `§29.6`):** Any multi-year "won't turn sticky over service life" query emits typed refusal **`FCHEM-DUR-SERVICE-LIFE`**. Parametric WLF and `α = 0.45` are not multi-frequency mastercurve fits.

---

## 6. Post-Commit Close-Out Resolution (`BD-008.01`–`.05`, `FW-50.06`)

1. **[RESOLVED]** `ADR-124` ratified `BD-003.01` Option A + `AGENTS.md` Rule-6 Option A under cooperative Rule-0 owner delegation (`2026-12-09T04:17:14Z`); tree committed cleanly at `ac4612180a41def1b3e0403b757bae8fefb7c033` and mirrored to `master` / `origin/main` / `origin/master`.
2. **[RESOLVED]** Parent blocker `BD-004` (`franken-stack.lock`, gitignored bundle `b3:2917e7fa…`, `.deps/` clean-tree verification, `G-SUB-01` controls) closed cleanly (`0` `--force`).
3. **[RESOLVED]** `planning/tools/verify_bd_008_02_source_admission.py` re-executed against real compiled `xtask` (`j-30145091876159778`, `vmi1264463`) stamped with committed `FCHEM_GIT_REV = ac4612180a41def1b3e0403b757bae8fefb7c033` (`7/7` arms PASS, `0` compiles on planted/unbuilt arms, `bd_008_02_log.jsonl` `b3:89afa2f1…`, `check-log 7/7 PASS`). Operational note for `BD-078`: `fs-material` contains one source file in a directory literally named `target/` (`.deps/frankensim/crates/fs-material/src/comminution/kinetics/target/tests.rs`, `12,982 B`), which `rch`'s default `--exclude=target` omits on remote workers; restoring that exact local file inside a scratch copy reproduced `live_fsim_tierb_normal_inputs_blake3 = b3:6717e361…` and `live_probe_closure = b3:a4b8ece9…` bit-for-bit, while local `.deps/frankensim` (`dca8bbb8…`) and `.deps/asupersync` (`9c64d5d8…`) were verified clean on disk.
4. **[RESOLVED]** Post-Stage-0b `cargo clippy -j 1 --locked --no-deps --all-targets -- -D warnings` on `ja_cyclic_hysteresis_experiment.rs` (`b3:bff25fd4…`) exited `0` (`j-30145091876159688`, `vmi1167313`, `192` crates, `0` warnings in `r002-tierb`), leaving `probes/r002-tierb/Cargo.lock` unchanged (`b3:14d0ea63…`).
5. **[NOTED]** Live `fs-la` no-salt panic control remains verified (`g-wk-00/fs-la/no-salt-planted`, `exit 101` at `crates/fs-la/build.rs:343:5`).
6. **[RESOLVED]** Final `BD-008.05` & `FW-50.06` log rows appended and validated via `xtask check-log`; `BD-008.01`–`.05`, `BD-008`, and `FW-50.06` closed with cited evidence.
