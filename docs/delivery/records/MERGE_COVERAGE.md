# What did the merge lane actually check?

A log can say that all its tests passed even after one test disappears from it. Read the list of expected
tests from the same `xtask` that checks the gates. Match its embedded registry digest to the candidate's
`xtask/src/ci/registry.rs`. Read the journey and profile list from the candidate. Only then compare the log.

For each registered check, match the owner, identifiers, invocation and primary result. For each planted
or honest test, match the package, target, test name, direction, identity digest and libtest outcome.
Count them again. Tests that share a run must agree on its output digest. Stage names may arrive in
different orders. Each must occur once, with the lane summary last. The reader also checks the site
test, the lane budget and the four journey executions against their filed receipts.

## Results for the 26 December review

The [compact log](merge_coverage_log.jsonl) records the inputs to each comparison. The tested reader was
built from `7fd1f84f` with the local changes for `fc-bd-001-mei71`. The Linux and Apple silicon executables
printed the same merge inventory, byte for byte. It contained 42 checks, 99 planted directions and 95
honest directions. Some tests have both directions. A passing planted direction means the check caught
the deliberate mistake.

| Input | Unique stages | Planted passed | Honest passed | Result |
|---|---:|---:|---:|---|
| `30adb700`, filed at `97847274` | 287 | 99 | 95 | PASS |
| Same rows reversed before the summary | 287 | 99 | 95 | PASS |
| Wrong evidence tier at `cdd8f5de` | 287 | 7 | 12 | FAIL |
| Partial run from `merge.6faa81507f79.jsonl` | 14 | 2 | 5 | Unavailable |
| `merge.unrecorded.jsonl` | 147 | 34 | 26 | FAIL |
| Complete log without journey filings | 287 | 99 | 95 | Unavailable |

The wrong-tier run has 216 failed stages, including timeouts. The J-A-01 known-answer case records the
tier error. The failure count alone cannot identify it. A missing control or a missing verifier leaves the
corresponding decision pending. A recorded failure of that check still matters when other evidence is missing.
A command that exceeded its time limit can report a timeout. It cannot earn a pass.

The [exit reader](../BD-075/README.md) reports the candidate, log and verifier digests, direction counts
and any discrepancies in the JSON draft. The Markdown draft gives the counts and the reason for withholding
credit. The complete run preserved `FCHEM-DATA-RIGHTS-PURPOSE` for identity, recipe and latent budget on
the real J-A-01 profile, and `FCHEM-DUR-SERVICE-LIFE` for J-B-02. Those refusals are expected outcomes.
The lane establishes neither cooling nor coating life. M0 still has [open criteria](../G-WEDGE-00.md).

## Repeat the comparison

Use a checked binary containing the current inventory command. From the root, with `FCHEM_XTASK_BIN` set
to its absolute path, run the following. Allow one core and up to ten minutes for the comparison.

```sh
set -eu
work=$(mktemp -d "$BUILD_SSD/scratch/merge-coverage.XXXXXXXX")
"$FCHEM_XTASK_BIN" ci --lane merge --list --json
cd docs/delivery/records
python3 -IB -Werror test_merge_coverage.py
python3 -IB -Werror test_merge_coverage.py --xtask-bin "$FCHEM_XTASK_BIN" \
  --case-log "$work/cases.jsonl" --summary "$work/summary.jsonl"
```

The driver exercises the six cases above, then alters individual records and bindings. It checks the
positive example through the exit reader and passes both output files to `xtask check-log`. All 3,439
comparisons agreed with their expected results. On a mismatch, inspect `first_diff` in the new case log.

These checks cover consistency of the filed evidence. They cannot authenticate an execution from log
text or recover a missing transcript from a digest. The primary output digest separates stdout and
stderr with a zero byte. The control transcript digest covers their concatenation. Compare like digests
only. This review issues no gate or journey receipts.
