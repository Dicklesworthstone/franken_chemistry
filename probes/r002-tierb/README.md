# `probes/r002-tierb/` — G-WK-00 (R002) Tier-B FrankenSim Probe

Off-graph expiring probe workspace (`ADR-016.8`, `BD-008`, plan §43.1 & §43.4). Registered in
`registries/schedule.toml` (`status = "live"`, `expires_at = "G-WK-01"`). Never a dependency of any main
workspace crate.

## Mandatory Working-Directory Rule (`BD-008.01`)

> **Every Cargo command for this probe MUST be run from inside `probes/r002-tierb/`.**
> Never run via `--manifest-path probes/r002-tierb/Cargo.toml` from outside, because Cargo reads
> `.cargo/config.toml` (`FRANKENSIM_DEPGRAPH_SALT = "franken-chemistry-r002-probe-v1"`) relative to the
> current working directory. Without the salt (or a canonical `FRANKENSIM_DEPGRAPH_RECEIPT`),
> `fs-la/build.rs` panics fail-closed.

Root `.cargo/config.toml` settings (`[build] jobs = 8` and `RAYON_NUM_THREADS`) are inherited unchanged.

## Prerequisites (`.deps/`, gitignored)

- `.deps/frankensim` detached at `dca8bbb841e4f1303660983800cd6b8f6343fa16` (`FD-01`..`FD-15`)
- `.deps/asupersync` detached at `9c64d5d890577de8d5ae414adf8250c14bc196bd` (`FD-16`, full non-sparse checkout)

## Canonical §43.1 Patches

- `[patch.crates-io] asupersync = { path = "../../.deps/asupersync" }`
- `[patch."https://github.com/Dicklesworthstone/frankensim"]` mapping `fs-qty`, `fs-blake3`, `fs-obs`,
  `fs-ivl`, `fs-math`, `fs-evidence`, and `fs-matdb` to `../../.deps/frankensim/crates/<name>`.

## Commands (run from `probes/r002-tierb/`)

```bash
cd probes/r002-tierb
cargo config get env.FRANKENSIM_DEPGRAPH_SALT
cargo tree -i asupersync
cargo check --locked
cargo run --locked --example pcm_touch_experiment
```

## Epistemic Boundary

Every numeric output produced by `examples/` is **`Estimated`** (`admitted: false`, zero admission grants,
zero writes to `data/chemdb/` per NL-01/NL-05). `src/lib.rs` holds no production logic (`BD-008.01`).
