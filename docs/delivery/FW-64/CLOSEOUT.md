# FW-64 close-out

2026-12-17, bead FW-64.05. Every child was rerun at `364e15c939860c9599bdc9ddccd910a1a8c0a272`. The cargo
runs used rch with `-j 1`. Before them I confirmed that `crates`, `xtask`, `web/wasm`, `Cargo.toml` and
`Cargo.lock` in the working tree matched the commit. The one exception was another session's uncommitted
edit to `crates/fchem-formulation/CONTRACT.md`, a document no test here reads. The Bun run used a
`git archive` export of the commit.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-64.01 | Counts match A000602 for n = 1 to 12 with zero invariance failures, in CI | `alkane-census` merge check; `alkane-census-native-2026-12-16T22:43:04Z`, `ci-merge-partial-alkane-census-2026-12-17T04:38:42Z` | closed |
| FW-64.02 | Each class matches its sequence over a stated range or is recorded as refused | `substituted-census-native-2026-12-17T09:06:16Z` | closed |
| FW-64.03 | Zero disagreements over the stated two-checker domain, with its size | `xcheck-exhaustive-native-2026-12-17T18:17:18Z` | closed |
| FW-64.04 | The whole balancer family passes, with counts reported | `balance-census-2026-12-16T01:03:46Z` | closed |

Each close note cites a passing run. None was reopened.

## Reruns

| Command | Exit | Result | Log row |
| --- | ---: | --- | --- |
| `cargo test -j 1 --locked -p fchem-molgraph --test alkane_census --test substituted_census -- --nocapture` | 0 | 2 + 4 passed. A000602 through C12; A000598 alcohols through C12 and chlorides through C10; A000628 through C12, 900 at C12. No refusals, split identities or failed round trips | `closeout-molgraph-2026-12-17T18:30:53Z` |
| `cargo test -j 1 --locked -p fchem-formula --test xcheck_exhaustive --test xcheck_differential -- --nocapture` | 0 | 2 + 2 passed. 14,284,032 formulas, every one answered by both checkers, 0 disagreements. Planted carbon digit: all 340,032 carbon formulas disagree, no other. FW-58.03 sample: 100,000 generated and 430 literals, 0 disagreements | `closeout-formula-2026-12-17T18:30:53Z` |
| `bun test src/alkane-census.test.ts src/balance-census.test.ts`, engine `70059fcb…` | 0 | 4 passed. 664 skeletons and 11,678 spellings by n as A000602. 4,422 reactions: 172 answered, 4,250 refused (3,396 full rank, 462 unused species, 386 wrong sides, 6 ambiguous) | `closeout-bun-2026-12-17T18:30:53Z` |
| `cargo xtask check-log docs/delivery/FW-64/log.jsonl` | 0 | 20 lines, 0 findings | — |

`alkane_census` and `substituted_census` run on the merge lane as the `alkane-census` check. The
two-checker sweeps and the Bun tables are not on a CI lane. The engine `70059fcb…` is the deployed module.
Since it was built, crate and bridge sources have changed only in tests, `fchem-formulation` examples and
`web/wasm/src/edges.rs` (test-only).

## Limits

- **FW-64.01, .02:** the counts cover acyclic saturated carbon skeletons, one alcohol or chloride per alkyl
  group, and tetrahedral marks on those skeletons over the stated ranges. Rings, other heteroatoms,
  double-bond stereo and larger molecules are not covered.
- **FW-64.03:** agreement covers formulas with one or two elements and counts up to 64. Formulas with three or
  more elements rest on FW-58.03's 100,000-formula sample. A transcription error shared by both tables would
  agree; FW-58.01 compares the transcriptions themselves.
- **FW-64.04:** the result covers only the declared twelve-species pool.

## Hashes

From the repository root, `b3sum --check docs/delivery/FW-64/CLOSEOUT.b3` verifies the tracked evidence.
The first 20 lines of the log are the rows cited here: `head -n 20 docs/delivery/FW-64/log.jsonl | b3sum`
must print `4be76f8e135ff7c5e8f01daeb664fbc2e02fe6519f2d86cb11265e9a9bf995c4`.
The candidate module, not tracked, has BLAKE3 `df4fff7806cdcc8d1f3144a275e8c0a4bfdda415cf332332ec548981e2256479`.
