# M0 gate inputs (FW-74.01 and BD-063.11)

**No freeze is active.** The comparisons below document committed inputs and historical controls. There is no
reserved candidate, announcement thread or final receipt comparison for the next run. The checker grants no gate
or claim.

## Check before pushing

From the shared repository root on `main`, use Python 3.11 or later. Keep `BIG_SCRATCH` on the build SSD.
The checker writes a new log there and prints its location on stderr.

```sh
check=docs/delivery/FW-74/freeze_check.py
python3 -I "$check" inputs
python3 -I "$check" receipts --head --all
python3 -I "$check" receipts
python3 -I "$check" since "$(git rev-parse HEAD)"
```

- `inputs` lists the sorted union of declared paths. A trailing slash covers the whole directory.
- `receipts` compares the five recorded BLAKE3 digests per receipt with the target tree.
  `since <40-lowercase-hex-commit>` compares the two trees using each tree's own declarations.
- The default target is the working directory, including untracked and ignored inputs. `--head` checks a
  `git archive` export of the commit instead. Use it for a commit that is about to be pushed. Compare both
  views before relying on local test output. Neither view predicts the contents of the Git index.
- Comparisons print changed gates and paths. Exit 0 means no mismatches, 1 means a difference, 2 means the
  check was incomplete or invalid. `--all` also shows unchanged gates and gates without receipts. A missing
  receipt is pending. An empty difference list cannot prove coverage, a successful run or release readiness.

The calculation uses [the index verifier](../records/verify_index.py). It excludes receipt subtrees and
projects `fchem-claims.json` without `gate_evidence`. An ordinary claim-row change or an edit to
`crates/fchem-vv/fchem-gate-tolerances.toml` reaches every gate. Path names help explain a difference.
Only the digest comparison decides it.

## Control recorded 2026-12-22 UTC

At `cfffb2548460da553747f1f91fc864d4073bdafd`, `main` and `origin/main` matched.
There were 34 declarations and 72 distinct paths. These are registry counts. The strict M0 check has its
own 29-gate denominator.

| Comparison | Observed |
| --- | --- |
| `since 6de94b560fc1552efe6a65fca62dc4bc2ed9cb30 --head` | Exit 0, `[]`. The change to `activate_gates.py` was outside the union. |
| `receipts --head` | Exit 1. All 26 receipts differed. Policy and fixture differed for all 26, dependency for 24. |
| `receipts --head --all` coverage | Eight without receipts, G-DATA-15, G-ID-92, G-VV-CG0-05, G-VV-CG2-01, G-VV-CG5-01, G-VV-CGR-03, G-VV-CGR-04 and G-VV-CGR-06. |
| `since cfffb2548460da553747f1f91fc864d4073bdafd`, working directory at the first comparison | Exit 1, 34 gates, 53 paths. The live checkout has changed since then. |

Of those 53 paths, 44 were product edits (11 in `fchem-claim`, 25 in `fchem-packs`, seven in `fchem-vv`
and one in `registries/pack-compat.toml`). Nine were ignored `.ee/hook-state/session_start_orient.last.json`
files under `crates/`. A diagnostic comparison of the same inputs without those nine files changed 24 gates.
The extra files affected 31 gates and were the sole difference for ten. Leave them in place. Ignoring them in
the verifier would change what the receipt covers. Recheck the actual bytes transferred to the worker.

At `14892aeb9a604fd83c39992a442f8ac8415e8d67` (16:04 UTC), `receipts --head --all` still found 26 changed
and eight absent. Comparing that commit with the working directory found 983 changed paths across all 34 gates.
Git tracked 59 of them at that commit and seven were new source or fixture files. The other 917 were ignored
by Git. Of those, 908 were outputs under `crates/fchem-formulation/target/local/` affecting 27 gates, and nine
were the local memory files described above. The two sets overlap. The changed root `Cargo.lock` alone reaches
all 34 gates.

At `336ac650b10cef380d0b89342bd87414fd1a7588` (17:06 UTC), the committed tree still had 26 changed receipts
and eight absent. The working directory differed on 945 paths across 34 gates. The same 917 ignored inputs
remained, with 25 tracked edits and three new tests. The latter exercise live K-VER handles, specimen mutations
and interoperation. The root lockfile still reached all 34 gates. Eight declarations in
`registries/gate_inputs.toml` differed. Both comparisons exited 1. The log reader accepted all 68 lines.

At `25b9906c1abff33a438947c9e64e7e24a83a9aba` (17:49 UTC), the committed registry and the one on disk matched.
Six declarations had changed since `336ac650`. The union now has 73 paths across 34 gates. All 26 receipts still
differed and eight were absent. Comparing the working directory with the commit found 920 paths across all 34 gates.
Of those, 917 were the same local output and memory paths. Only three pending edits remained in the union.

| Pending path | Gates reached |
| --- | ---: |
| `crates/fchem-specimen/tests/mutation_kills.rs` | 21 |
| `crates/fchem-vv/tests/cgo_03.rs` | 12 |
| `xtask/tests/fixtures/contracts/layers_honest.json` | 17 |

Those sets overlap. Ten gates differed only because of local output or memory paths. Both checks exited 1, with
34 of 34 log lines accepted for each. A passing log check establishes the record format only.

### Consolidation on 2026-12-22

`1be3ce1b` recorded the refresh at `e9bd4cac`. The keeper in `1a0d9b42729080f01a83f7fcc79c0645180449af` reported
all 32 M0 gates fresh, including two represented only by claim rows. The six green rows granted no scientific
admissions. The next comparison used committed inputs at `1f5c6b4ba669e71a6f44fae621443bb6062b0697`.

| Comparison | Result | Log BLAKE3 |
| --- | --- | --- |
| `since 1a0d9b42729080f01a83f7fcc79c0645180449af --head` | Exit 1. Inputs changed for 24 of 34 declarations. | `e8181d16b293464280d8b0698e2a0b8dbaa2186e263c5af04b37df825003e2d8` |
| `receipts --head --all` | Exit 1. 20 standalone receipts differed, 10 matched and four declarations had no standalone receipt. | `a575420f530b85baa8df8d720c7932061c007ca25ce48bbfe3341e158a6e1d3c` |

The specimen tests reached 21 declarations. Each of the two DSR files and the layer fixture reached 17.
These sets overlap. G-DATA-15 and G-ID-92 use claim rows. G-VV-CG0-05 and G-VV-CG2-01 also lacked standalone
receipts. The log reader accepted all 34 lines of each comparison. Recheck both comparisons at the next
candidate and verify the exported files before refreshing receipts.

Use `--head` for a committed candidate. For a worker run, take a fresh `git archive` of that revision and put
`CARGO_TARGET_DIR` outside every declared directory. A clean Git status cannot certify the working directory.
If `refresh.py run` refuses a previously exported directory, supply a new `--export` path on the build SSD and
retain the refused directory. A matching revision marker does not establish file membership or contents.

## Changes affecting candidate selection

| Work | Paths or effect | Disposition before naming a candidate |
| --- | --- | --- |
| `fc-bd-451-gpa.12` | `crates/fchem-claim/` | Landed in `80b76963`. The later BD-075.07 edits are separate. Clippy remains open. |
| `fc-bd-560-821.11` | `crates/fchem-vv/` | Landed in `c213c400`. Clippy remains open. |
| `fc-bd-127-p62.12`, `fc-bd-556-dha.10`, `fc-bd-124-5pv.8` | `crates/fchem-packs/`, `registries/pack-compat.toml` | Landed in `352fd5b9` with the corresponding gate declarations. |
| BD-603.04 and BD-603.06 | `xtask/`, `registries/trusted-boundary.toml` | Landed in `189ea168`. Check the gate declarations separately. |
| BD-075.07 | `crates/fchem-{runtime,claim,admit,vv}/`, `Cargo.lock` | Landed in `25b9906c`. |
| G-VV-CGO-03 | `crates/fchem-vv/tests/cgo_03.rs` | `59d03419` made the planted iron transcription error unique. |
| BD-027.12 and BD-027.14 | Foam anchor, merge diagnostics | SilverValley reported no pending edits for these in 54905. Recheck before the window. |
| BD-075.13 | Claim rows and maturity | Open, unassigned. Defer row changes until after the refresh unless settled first. Confirm at handoff. |
| FW-60.03 | Mutation tests in the claim crates | `78e7f983` landed. `4b89d44f` preserved the audited specimen tests. `a5064e83` strengthened the channel lookup. Recheck this revision. |
| Gate declarations | `registries/gate_inputs.toml` | Six updated definitions landed in `25b9906c`. Recheck at the candidate. |
| Later formulation edit | `crates/fchem-formulation/tests/cg3_11_paths.rs` | Landed in `6ae17c69`. The package test still needs a terminal result. |
| FW-51.12 | `xtask/tests/fixtures/contracts/layers_honest.json` | Row 25 and 27 examples landed in `a5064e83`. The fixture is a declared input of 17 gates. |
| BD-603 and BD-027.14 | `xtask/src/dsr/integrate.rs` and `xtask/tests/g_sub_103_dsr.rs` | `9cf72ac5` tests the production parsers with recorded listings without creating another checkout. |
| FW-51 and FW-77 | Staged CLI, meso module and oracle | Outside the declared union at this revision. Check any changes in root dependencies separately. |
| BD-063.11 | Run and record | `1be3ce1b` recorded the previous run. Refresh the changed inputs at the next candidate. FW-79.10 extends FW-79.01 comment 2303 to the remote M0 refresh under the same disk and execution conditions. |

Check both volumes before each submission. When `sbh check` fails, the remote exception requires
`RCH_REQUIRE_REMOTE=1` and at least 100 GiB free on Data. It covers remote `cargo test`, `cargo check` and
`activate_gates.py run` under strace, with only receipts and traces returned from the refresh. Consult the
separate FW-79.15 ruling, including its load correction, before any local Cargo run.

The 34-gate run does not refresh G-CLM-73, G-RUNG-53 or G-RUNG-09. Once the claim inputs settle, run the
BD-452 and BD-350 producers and consumers separately (`fc-bd-001-sd657`, previous renewal `25bd4c86`).

## Open and close the window

1. Recheck the table and the union. Confirm the exact SHA on `main` and `origin/main`, the refresh owner,
   thread, time window and exclusive reservations for all declared paths. Record them here. Renew before expiry.
2. Give BD-063.11 the SHA and the window. Allow only receipt files and `gate_evidence` changes inside the
   protected scope. Keep worker inputs byte-identical to the named revision for every run.
   [The recorder](../records/activate_gates.py) compares raw file hashes before it can issue a receipt.
   Even an evidence-only edit in the worker input can invalidate that comparison.
3. After the receipts are committed, run `python3 -I "$check" since "$candidate" --head` and
   `python3 -I "$check" receipts --head --all`. Record the actual SHA, outputs and log digests here.
   Resolve any mismatches. Run the strict M0 check separately and release the reservations.
4. Make the checkout clean, as below, before `cargo xtask dsr-qualify` and `cargo xtask integrate`.

## Make the checkout clean

Both commands refuse while `git status --short` prints anything, untracked files included. FW-79.03 settled
the 212 share images and two empty root files in `576e2435`. The tracked `.gitignore` excludes them. Leave them
in place. The tracked `web/media/share/.text.json` remains a source file.

**The tracker file.** Worker names are replaced by "an rch worker" in the committed `.beads/issues.jsonl` but
can remain in the working file. Do not copy the masked file over the working one. The next `br` command,
even `br list`, can import it and add a second copy of every masked comment.

Rebuild the tracker database from the masked file instead, once, while nobody else runs `br`:

```sh
br sync --flush-only          # then mask the export and commit it; stop here if that commit is not on main
aside=.beads/.br_recovery/before-freeze
mkdir "$aside" && mv .beads/beads.db* .beads/issues.jsonl "$aside"/
git show HEAD:.beads/issues.jsonl > .beads/issues.jsonl
br sync --import-only
git status --short -- .beads  # prints nothing
```

Git ignores the folder that keeps the old files. Those files are the only copy of the unmasked text, so do not
delete them. SilverValley has the masking script. It stays out of the repository because it lists the names.

On 2026-12-22 this was tried on a scratch tracker with 3,813 beads and 2,333 comments. The export stayed
byte-identical to the committed file through the import, a read and a flush. One new comment then changed one
line and duplicated nothing. Keep worker names out of new comments and close reasons, or the files differ again.

## Reproduce the checker tests

```sh
python3 -IB -Werror docs/delivery/FW-74/test_freeze_check.py
```

The two-gate fixtures use synthetic Git objects. They exercise the clean case, a single byte in a declared
source, evidence-only and real claim edits, a tolerance edit, malformed revisions, path traversal and a
deliberately corrupted digest compared with the verifier. At the control, 13 tests passed on each of Python
3.11, 3.13 and 3.15. The installed `xtask check-log` accepted 204/204 records from six invocations.
[The log schema](../LOG_SCHEMA.md) requires a plan bead. The top-level `bead` is `BD-063.11`,
`detail.bead` is `FW-74.01` and `stage` is `freeze-check`. A literal top-level `FW-74.01` fails validation.
