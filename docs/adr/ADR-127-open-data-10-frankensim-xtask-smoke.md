# ADR-127 — `OPEN-DATA-10` Closed: Week-1 FrankenSim `xtask` Smoke Test & External Pack Compilation (`BD-181`)

- **ID:** `ADR-127` (next free slot after `ADR-126` in `plan/spec/adrs.toml`)
- **Status:** **`ACCEPTED`** (`2026-12-09 UTC`; engineering/operator evidence record under §53.0 rules 1 & 3, §32.5, §32.10, §41.5)
- **Prepared for:** `BD-181` (`BD-181.01`..`BD-181.07`, WP-23, week 1)
- **Evidence bundle:**
  - JSON-lines build & control log: `docs/delivery/BD-181/log.jsonl`
  - Sibling clone manifest & §41.5 digests: `docs/delivery/BD-181/siblings.toml`
  - Finalized upstream lock: `upstream.lock`
  - Out-of-git cached binary (never committed): `cache/upstream/dca8bbb841e4f1303660983800cd6b8f6343fa16/xtask-linux-x86_64`

---

## 1. Decision

**`OPEN-DATA-10` is closed (`Yes`):** the pinned FrankenSim `xtask` (`dca8bbb841e4f1303660983800cd6b8f6343fa16`, 12 in-repo crates) builds cleanly inside `.deps/frankensim` via `rch` on `nightly-2026-08-31` (`rustc 1.100.0-nightly (908501772 2026-08-30)`) with the six §32.5 sibling clones beside it, restores `.deps/frankensim/Cargo.lock` byte-for-byte after the expected `--locked` refusal (`exit 101`) and re-resolution, and compiles manifests located completely outside `.deps/frankensim` bit-for-bit deterministically with absolute `--manifest` and `--out` paths (`NL-03`: zero files written under `.deps/frankensim/data/matdb/`).

---

## 2. Empirical Evidence (`docs/delivery/BD-181/log.jsonl`)

1. **Sibling Clones (`BD-181.01`, `docs/delivery/BD-181/siblings.toml`):** All seven clean owned clones under `.deps/` were pinned and hashed with §41.5 `deps_clone_blake3` (`fchem-deps-clone-v1` over sorted `git ls-files`). The five non-`asupersync` siblings serve **only** to satisfy FrankenSim's workspace load for building `xtask` and are **not** the `FD-17`/`19`/`20`/`21`/`22` pins in `franken-stack.lock`; whether FrankenSim's sibling-using members compile against these revisions is intentionally untested (`sibling_member_compile_tested = false`). Both planted controls (`planted-git-tree-hash` and `planted-same-head-edit`) were caught.
   - `frankensim` `dca8bbb841e4f1303660983800cd6b8f6343fa16`: `b3:a9ae9579a1ce203dbcfa531fce992fe6d8d852f77385115941e09c65354d7dc8` (`27,652` files)
   - `asupersync` `9c64d5d890577de8d5ae414adf8250c14bc196bd`: `b3:f8d9bdff090e01eeb9a50bdac6cccac2d58c614b023eac911967353ba1312940` (`21,046` files; FD-16 0.7.0)
   - `frankensqlite` `2fd94f0f7a7525f4676f46830df2226406b5f74c`: `b3:fb808b8daa2519a5fa9554d257823f985e04a2b50e425d3f8376bff3b1ed153b` (`3,533` files; `asupersync` requirement admits `0.7.0`, moves at `2fd94f0f7`, `0.5.1`)
   - `frankenscipy` `44c93c16bd84d52537acf47c56c698d46f344635`: `b3:10fc6b89491cc14c9b48ff66373008f5831f4df3a1e642c29b538456a17084f3` (`8,629` files; `0.4.0` for FrankenSim's nine `=0.4.0` dev edges)
   - `franken_networkx` `ab73033517f47250ac9477148fc055f148e838b0`: `b3:361758e3728bed96fd35420120f8f4bee37298fd394ceeff7b78bf5a30d959c1` (`71,728` files; `constellation.lock` head)
   - `franken_numpy` `9b6b5828317dbeda36a6a9e53c8fa754527f0d0c`: `b3:9d0122cd648e7cd62486cca79a50826eb7e28f3101ec6c57fc8b9c1415a16594` (`4,885` files; `constellation.lock` head)
   - `frankentorch` `74df606bd5f1440d109deea115a0ab1bdf4cfd1b`: `b3:4509a647f21a7a47a5a975283620a5c6ae84550ab4c5f307ffae31c01825f053` (`4,964` files; `constellation.lock` head)
2. **Build, Re-resolve, Restore, Re-hash (`BD-181.02`):** On worker `vmi1293453` (`j-30145446194184453`, `CARGO_PROFILE_DEV_DEBUG=0`, `-j 1`, 1m40s, `build-containment: cooperative-exception` under `ADR-120`), `cargo build -j 1 --locked -p xtask` refused as expected (`LOCKED_RC=101`) due to upstream `asupersync` drift relative to `.deps/frankensim/Cargo.lock`; re-resolution compiled `xtask` cleanly (`FSIM_LOCK_RERESOLVED=8342e734...`), `.deps/frankensim/Cargo.lock` restored identically (`FSIM_LOCK_PRE == FSIM_LOCK_RESTORED == 308bc609...`), and local `.deps/frankensim` re-hashed to `b3:a9ae9579...` (`dirty=false`). Built binary cached out of git at `cache/upstream/dca8bbb841e4f1303660983800cd6b8f6343fa16/xtask-linux-x86_64` (`55,088,000` bytes; BLAKE3 `b3:80c6da22552de2759e7cb72100334cd8c51171b6127db28760a344d2d67cb1dc`).
3. **Planted & Honest Controls (`BD-181.03`):**
   - `xtask-smoke/sibling-rev/planted`: `frankensqlite` at `d5c68ea3ab` re-hashed to `b3:c3d5893c... != b3:fb808b8d...` (**CAUGHT**); honest `2fd94f0f7a` matched (**PASS**).
   - `xtask-smoke/asupersync-skew/planted`: `frankensqlite` at `d5c68ea3ab` (`asupersync >=0.4.3,<0.5`) against `.deps/asupersync` (`0.7.0`) refused `--locked` (`rc=101`) and broke singleton on unlock (`path#0.7.0` + `crates.io@0.4.11`) (**CAUGHT**); honest `2fd94f0f7a` resolved singleton `asupersync#0.7.0` (`rc=0`, **PASS**).
4. **External Manifest Compile (`BD-181.04`):** On worker `vmi1293453` (`j-30145446194184462`), pinned `xtask matdb-pack` compiled synthetic external fixture `tests/fixtures/bd181_external_manifest/manifest.tsv` twice into independent non-existent output paths, producing bit-for-bit identical `1,037`-byte packs (BLAKE3 `b3:05b694290d0d222cee958d4b5d49e3c9ac674f578a899257c98eb7d61a7c7d80`; FrankenSim `pack_hash = 7e707bf299ca6546c9fa2359b32027c430db139dc3f117fdd4f805f7be230c0c`, `verdict = admit`, `reason_code = runtime_pack_self_verified`). Zero bytes were written inside `.deps/frankensim/data/matdb/` (`NL-03`).
5. **`upstream.lock` Pinning (`BD-181.05`):** Updated `upstream.lock` with `xtask_binary b3:80c6da22...` and all six sorted `clone` rows (name, §41.5 digest, 40-hex rev, selection reason).

---

## 3. Factual Corpus Boundary & Hand-offs (`G-DATA-05`, `NL-03`)

- **Upstream corpus inventory:** FrankenSim at `dca8bbb841e4f1303660983800cd6b8f6343fa16` holds no pre-compiled pack binaries (`2,053` tracked files under `data/matdb/` matching `docs/delivery/BD-056/census.toml`: `1,997` `.tsv` files [`1,761` in `seed-v1/`, `236` in `kitchen-v1/`], `50` `.md`, `3` `.pdf`, `2` `.json`, `1` `.jpg`, and zero binaries; note earlier plan prose cited `1,989` `.tsv` at a prior revision) and no TSV parser outside `xtask/src/matdb_pack.rs`.
- **`G-DATA-05` pack-compile parity stays `red` until M1 (`BD-127`):** The four seed-v1 Tg packs in `upstream.lock` (`glass-borosilicate-duran-ntrs-19860021558`, `henkel-loctite-ea9466-seven-day-film-2025`, `rosin-glass-transition-woodhouse-euphonics-9-6`, `rosin-violin-glass-transition-woodhouse-galluzzo-2025`) remain flagged `parity-unverified` (M0 `fchem-pack` hashes the `properties.tsv` Tg subset into `NormalizedPack::new` for `G-ID-02`, whereas FrankenSim's `xtask matdb-pack` compiles full multi-claim packs with `pack_hash` values `c50eecca…`, `b458f2cc…`, `571a948d…`, `dae72bfe…`). No pack is promoted to `parity-pinned` until `BD-127` (M1) proves one compiled hash across `fchem-pack` and pinned `xtask`.
- **No upstream staging:** Zero packs are staged upstream (`OPEN-OWN-03` / `ADR-124`, `OPEN-DATA-06`, `NL-03`).
- **Downstream reuse:** The cached `xtask` binary is also the pinned FrankenSim `xtask` input for `worker-attest`'s `fs-la` graph evidence (§41.7 DESIGN 2(b), `BD-078`).
