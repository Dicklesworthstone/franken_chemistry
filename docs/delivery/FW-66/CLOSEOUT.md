# FW-66 close-out

2026-12-16, bead FW-66.04. The checkers ran from a `git archive` export of
`9844eda6baa307f5365a255a5f9f5e0d5c978701`, with `GIT_DIR` pointing at the repository for the log's
revision lookup. That lookup recorded `80cf2c4`, the next commit, which changes only BD-554 research
files. The OpenSMILES sources are pinned by SHA-256 in `check_opensmiles.py` and stay in quarantine
outside git.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-66.01 | Every named standard has an inventory entry | 14 public names covered by 15 entries in `docs/rigor/STANDARDS.md` | closed |
| FW-66.02 | Zero examples fail; every refusal declared | Rebuilt engine `70059fcb…`: raw and browser 205 passed, 68 declared refusals, 0 failed | closed |
| FW-66.03 | Zero Hill-order disagreements on the stated inputs | 118 symbols, 13,924 ordered pairs, 664 alkane skeletons in 11,678 spellings | closed |

## Reruns from the export

| Command | Exit | Result | Log row |
| --- | ---: | --- | --- |
| `python3 -IB planning/tools/check_standards.py` | 0 | 14 public names, 15 inventory entries | `standards-2026-12-16T21:36:34Z` |
| `python3 -IB planning/tools/test_check_standards.py` | 0 | 3/3 tests | not logged |
| `python3 -IB planning/tools/check_standards.py --hill` | 1 | All 13 Bun tests passed, but the checker found no pass lines | `standards-2026-12-16T21:36:37Z` |
| the same, after the fix below | 0 | 118 elements, 13,924 pairs, 664 skeletons, 11,678 spellings | `standards-2026-12-16T21:37:29Z` |
| `python3 -IB planning/tools/test_check_opensmiles.py` | 0 | 6/6 tests, including a planted wrong expectation | not logged |
| `python3 -IB planning/tools/check_opensmiles.py --source … --candidate … --sha256 70059fcb…` | 0 | raw and browser 205 / 68 / 0 | `opensmiles-candidate-2026-12-16T21:36:37Z` |
| `cargo xtask check-log docs/delivery/FW-66/log.jsonl` | 0 | 22 lines, 0 findings | — |

**The failed Hill run was a checker defect.** Bun 1.4.3 omits each `(pass)` line when `CLAUDECODE`
is set in the environment. `check_standards.py --hill` counts those lines, so under Claude Code it
reported a failure even though every test passed. It now removes `CLAUDECODE` before starting Bun.
With that change it passed in the same shell, where `CLAUDECODE=1` was still set. The 21:37:29Z row
records the changed checker's BLAKE3.

The installed module `web/wasm/pkg/engine.wasm` predates the SMILES fixes and still fails three raw
OpenSMILES rows. The last row from that module is `opensmiles-2026-12-16T18:37:31Z`. The engine
built from these crates is `70059fcb…`, now deployed on frankenchemistry.com, and it passes all of
them. Native fchem-molgraph tests passed through rch: 208 tests, 0 failed, recorded as
`native-molgraph-2026-12-16T21:40:12Z`.

## Limits

The specification's examples are necessary for conformance, not sufficient. The Hill comparison covers
the stated inputs only. The OpenSMILES text is not redistributed. Replaying it requires the two pinned
files from upstream `9240a2887158699503605bc838e1de9a9f7883f4`.

## Hashes

From the repository root, `b3sum --check docs/delivery/FW-66/CLOSEOUT.b3` verifies the tracked evidence.
Check the 22 log lines with `head -n 22 docs/delivery/FW-66/log.jsonl | b3sum`, which must print
`93bee84532bb576793596727c66095ead86986c6274a047084e2be999605b7d8`.
