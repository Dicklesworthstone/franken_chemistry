# FW-65 close-out

2026-12-16, bead FW-65.05. Every child's checker was rerun from a `git archive` export of
`9844eda6baa307f5365a255a5f9f5e0d5c978701`. The next commit, `80cf2c4`, changes only BD-554 research
files, so these inputs are the same at both revisions.

The export lacks two files that git does not hold. Both were copied in by value:

- `docs/delivery/FW-65/log.jsonl`, whose pinned rows `identity-reduce.ts` and `identity-witnesses.ts` read;
- `web/wasm/pkg/engine.wasm`, the frozen hunt module, a local build output with BLAKE3
  `7891a68d358bcab2f00fb9c3821f631ee378dd454974748476563b7186d23a54`.

`identity-hunt.ts --sealed` reads the committed seal through `git show`, so it ran with `GIT_DIR` set to
the repository.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-65.01 | Corpus and seal committed before FW-65.02 runs | `eb35ad1` holds SEAL.md, pubchem.tsv and check_seal.py; the rerun verified the 4,096 rows and refused a changed byte | closed |
| FW-65.02 | Budget spent; failures zero or each a bug with a minimal witness | 60 refused walks on 46 molecules, each with a minimal witness under `fc-bd-001-9vlxm` | closed |
| FW-65.03 | Every collision documented or a bug | No collisions in 3,932 isotope, 3,928 charge and 1,256 stereo changes | closed |
| FW-65.04 | The shrinker runs in the hunts; every witness has a test | 60/60 single-edit fixed points; `identity-witnesses.ts` tests all 120 forms | closed |

Each close note cites a passing run or an expected failure that is tracked by a bug. None was reopened.

## Reruns from the export

| Command | Exit | Result | Log row |
| --- | ---: | --- | --- |
| `python3 -IB docs/delivery/FW-65/check_seal.py` | 0 | 4,096 rows, BLAKE3 `86a25827…`, tamper refused | `fw65-closeout-seal-2026-12-16T21:34:05Z` |
| `bun web/src/identity-hunt.ts --discovery` | 0 | 20 records, 20 distinct IDs, no failures | `fw65-closeout-discovery-…21:34:05Z` |
| `bun web/src/identity-hunt.ts --sealed` | 1 (expected) | Same arms, failures, probes and refusal sets as the scored run | `fw65-closeout-sealed-…21:34:06Z` |
| `bun web/src/identity-reduce.ts --post-reveal` | 0 | 60 reductions, 18,281 probes, equal to the recorded reduction | `fw65-closeout-reduce-…21:34:06Z` |
| `bun web/src/identity-witnesses.ts --inventory` | 0 | 60 failures, 120 original and minimal pairs | `fw65-closeout-inventory-…21:34:06Z` |
| `bun web/src/identity-witnesses.ts --historical` | 0 | 120/120 expected refusals on the frozen module, 46 distinct originals | `fw65-closeout-historical-…21:34:06Z` |
| `bun web/src/identity-witnesses.ts --candidate` | 0 | 120/120 matched on module `70059fcb…`, 46 distinct originals | `fw65-closeout-candidate-…21:34:06Z` |
| `cargo xtask check-log docs/delivery/FW-65/log.jsonl` | 0 | 23 lines before these rows, 0 findings | `fw65-closeout-checklog-…21:34:06Z` |

The sealed rerun differs from the scored row `fw65-sealed-2026-12-16T02:12:14Z` in one place. Four
originals that the scored run refused with a null code now refuse as `FCHEM-IO-BRIDGE`. RESULTS.md
already records that wrapper change. The 94 stereo, 64 valence and 2 size refusals match exactly.

## Fix qualification

`70059fcb…` (SHA-256) was compiled from these crates and is the engine deployed on frankenchemistry.com.

- `bun web/src/check-wasm.ts` on that module passed all five checks: weighing certificates, ring and
  conjugated stereo, 23/23 census and boundary tests, 120/120 witnesses and the OpenSMILES examples.
  See `check-wasm-70059fcb-2026-12-16T21:40:37Z`.
- `cargo test -j 1 --locked -p fchem-molgraph -p fchem-elements` ran through rch. It passed 208 tests in
  50 binaries with 0 failures, including the ring-label, cyclooctene and triene regressions. See
  `native-molgraph-2026-12-16T21:40:12Z`.

`fc-bd-001-9vlxm` and `fc-bd-001-5anyz` are closed on this evidence.

## Limits

- 164 sealed originals received no comparison. These include 94 stereo refusals and 64 valence refusals.
- The rerun on the frozen module repeats a recorded experiment. It is not a new blind test.
  The rebuilt module was checked only on exposed regressions.
- `web/wasm/pkg/engine.wasm` in this worktree is still the frozen module. The rebuilt module is a
  release artifact and is not tracked in git.

## Hashes

From the repository root, `b3sum --check docs/delivery/FW-65/CLOSEOUT.b3` verifies the tracked evidence.
The first 33 lines of `log.jsonl` are the rows cited here and above. Check them with
`head -n 33 docs/delivery/FW-65/log.jsonl | b3sum`, which must print
`edb6e48ca1c596ba32a038b99042e5ca94ec299e82eeb447daa44d4acadf85ef`.
Untracked inputs, by value: frozen module BLAKE3 `7891a68d…3a54`; rebuilt module BLAKE3
`df4fff7806cdcc8d1f3144a275e8c0a4bfdda415cf332332ec548981e2256479`.
