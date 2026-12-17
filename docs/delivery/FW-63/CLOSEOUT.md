# FW-63 close-out

2026-12-17, bead FW-63.05. Every child was rerun at `6faa81507f79c2be66d29d0ca51f933b940c697e`. The
cargo runs used rch with `-j 1`. Before the CI run I confirmed that the working tree matched the commit for
`xtask`, `crates`, `web/wasm`, `Cargo.toml` and `Cargo.lock`. Other sessions' uncommitted research
files were synced too; neither check reads them. The Bun run used a `git archive` export of the commit.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-63.01 | The table runs in CI and the three paths agree on every row | `bridge-edges`: `edges::composition_and_mass` | closed |
| FW-63.02 | The table runs in CI with library, CLI and WASM agreement | `bridge-edges`: `edges::smiles_identity` | closed |
| FW-63.03 | The three tables run in CI | `bridge-edges`: `edges::declared_sides`, `edges::shared_calibration`, admission rows | closed |
| FW-63.04 | Each parameter has a measured limit and a refusal or stated domain past it | `edges-2026-12-16T01:03:46Z`; rerun below | closed |

Each close note cites a passing run. None was reopened.

## Reruns

| Command | Exit | Result | Log row |
| --- | ---: | --- | --- |
| `cargo test -j 1 --locked --manifest-path web/wasm/Cargo.toml --lib edges::` | 0 | 5 passed, including the planted row | `bridge-edges-native-2026-12-17T02:47:17Z` |
| `cargo clippy -j 1 --locked --manifest-path web/wasm/Cargo.toml --lib --tests` | 0 | no warnings | same row |
| `cargo test -j 1 --locked -p xtask --test ci_registry --test ci_lanes --test ci_gate` | 0 | 8, 10 and 9 passed, including the bridge registration test | — |
| `cargo xtask ci --lane merge --jobs 1 --only alkane-census,bridge-edges --emit-log` | 0 | `bridge-edges` PASS, honest arms 4/4, planted 1/1 | `ci-merge-partial-bridge-edges-2026-12-17T04:38:42Z` |
| `bun test src/edges.test.ts src/alkane-census.test.ts`, export missing `crates/fchem-elements/data` | 1 | ENOENT on `ciaaw-2024.tsv` in FW-63.01; 12 other tests passed | `closeout-bun-fw-63-incomplete-export-2026-12-17T04:40:05Z` |
| the same, from a complete export | 0 | 13/13 on module `70059fcb…`, including FW-63.01 to .04 | `closeout-bun-fw-63-2026-12-17T04:40:05Z` |
| `cargo xtask check-log docs/delivery/FW-63/log.jsonl` | 0 | 14 lines, 0 findings | — |

The partial lane run is `ledger/ci/merge.6faa81507f79.jsonl`. xtask reports an `--only` run as PARTIAL,
not as a lane verdict. Both registered checks and every arm passed.

## Paths

The `bridge-edges` merge-lane check runs `crates/fchem-elements/tests/data/edges.toml` through three
paths: the library, the CLI example and the bridge functions behind `fc_formula`, `fc_smiles` and
`fc_admit`. CI compiles those functions natively. The wasm32 bytes run the same table through
`web/src/edges.test.ts`, which CI does not run. That test passed in the install gate for module
`70059fcb…` and again in the export run above. The module was built from crate and bridge sources that
are unchanged at this commit apart from tests.

## Limits

Passing rows show that the listed edges behave. They say nothing about inputs between rows. The planted
row shows that the runner rejects a wrong code, colour or answer. It does not show that the table lists
every edge.

## Hashes

From the repository root, `b3sum --check docs/delivery/FW-63/CLOSEOUT.b3` verifies the tracked evidence.
The first 14 lines of the log are the rows cited here: `head -n 14 docs/delivery/FW-63/log.jsonl | b3sum`
must print `cb603ed9178916cc55cee62cc9be42ccf3bdd201faf2b8dfc7ba569f3dadf5ce`.
The candidate module, not tracked, has BLAKE3 `df4fff7806cdcc8d1f3144a275e8c0a4bfdda415cf332332ec548981e2256479`.
