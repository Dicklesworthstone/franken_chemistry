# Six independent inputs to G-RUNG-01

A matching round-trip receipt answers one of six questions. The other five are G-VV-CG0-01,
G-VV-CG0-04, G-VV-CG0-12, G-VV-CG3-01 and G-VV-CG3-02. A failed or inapplicable input defeats the
composite even when a different input is missing. All six must pass. Otherwise the answer is pending.
The outer record can veto a pass. It cannot supply a missing component.

## What the comparison exercises

[The Rust integration test](../../../xtask/tests/bd_063_gate_records.rs) enumerates the four dispositions
and separately allows a missing leaf at every position. It checks the production evaluator against a
test-only predicate, repeats permutations and prints the ordered 4,096 results with the source and test
digests. [The Python comparison](test_receipt_table.py) requires a successful transcript of that exact
test. It compares each answer against the independent predicate and the draft reducer.

[The live driver](receipt_table.py) builds synthetic selections in fresh exports of `30adb700`. It opens
the evidence filed at `97847274`. It changes each position in turn and invokes the gate and claim readers
through the same handoff as the draft. It checks the six reasons, selected store, raw receipts, effective
gate counts, separate claim counts, Markdown, JSON and exit status. An intentionally unreadable verifier
must block the decision. The historical control reads the actual evidence at `c2fe160a`.

Each of the 44 cases runs with reuse allowed and with exact commits required. The four receipt tables
combine those observed single-position results under the same policy, then compare both reducers with
an expectation computed directly from receipt kinds. They test 16,384 combinations by composition.
They do not run 16,384 separate CLI processes. Malformed parents, cross-scope substitutions, unrelated
files, and a mixed failure plus stale component are separate live cases.

## Results on 26 December 2026

| Inputs | Met | Pending | Missed |
| --- | ---: | ---: | ---: |
| Four dispositions at each position | 1 | 63 | 4,032 |
| Dispositions plus a missing leaf | 1 | 728 | 14,896 |
| Exact, reusable, stale or absent, reuse allowed | 64 | 4,032 | 0 |
| Same inputs, exact required | 1 | 4,095 | 0 |
| Exact, reusable, stale or failed, reuse allowed | 64 | 665 | 3,367 |
| Same inputs, exact required | 1 | 728 | 3,367 |

The [checked log](receipt_table_log.jsonl) contains 88 live comparisons followed by six summaries.
All 94 passed without a skipped arm. Each summary binds the full 36,105-line case file, kept on build
storage. Both files passed `xtask check-log`. The base was `7fd1f84f7f41698a00ff7e600980fa36b70378bf`
with the delivery edits identified by the log's input digests.

| Example | Exact + carried | Met of 29 | Composite | Gate exit | Green claims of 18 | Claim exit |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| Complete synthetic selection | 30 + 0 | 29 | Met | 0 | 6 | 0 |
| Stale CG0-04 | 29 + 0 | 28 | Pending | 1 | 6 | 0 |
| Missing round trip | 29 + 0 | 29 | Pending | 1 | 6 | 0 |
| Carried round trip, reuse allowed | 29 + 1 | 29 | Met | 0 | 6 | 0 |
| Same selection, exact required | 29 + 0 | 29 | Pending | 1 | 6 | 0 |
| Failed parent with fresh leaves | 30 + 0 | 29 | Missed | 1 | 6 | 0 |
| Stale CG0-04 and failed round trip | 28 + 0 | 28 | Missed | 1 | 6 | 0 |
| Only the claim battery changed | 30 + 0 | 29 | Met | 0 | 5 | 1 |
| Only the standalone gate challenged | 29 + 0 | 28 | Missed | 1 | 6 | 0 |
| Historical case, reuse allowed | 0 + 10 | 9 | Pending | 1 | 0 | 1 |
| Historical case, exact required | 0 + 0 | 0 | Pending | 1 | 0 | 1 |

The draft exited 3 throughout. Other M0 obligations remain open. No synthetic selection can admit a
claim, replace a real receipt or certify a model.

## Reproduce

Run from the repository root with `FCHEM_XTASK_BIN` pointing to the checked binary built from the
reviewed sources. Use plain Cargo through the remote shim. The transcript must include stdout and
stderr from the single Rust test. Use fresh output paths for each review.

```sh
set -eu
work=$(mktemp -d "$BUILD_SSD/scratch/fw75-10.XXXXXXXX")
name=$(basename "$work" | tr . _)
stage="$(dirname "$PWD")/.release-staging"
mkdir -p "$stage"
sh planning/tools/rch_cargo.sh test --locked -p xtask --test bd_063_gate_records \
  fw75_10_exhaustive_rung_and_missing_leaves -- --exact --nocapture --test-threads=1 \
  >>"$work/rust.log" 2>&1
cd docs/delivery/FW-75
python3 -IB -Werror test_receipt_table.py
python3 -IB -Werror receipt_table.py --xtask-bin "$FCHEM_XTASK_BIN" \
  --fixture "$stage/${name}_control" --cases "${name}_changes" --log "$work/live.jsonl"
python3 -IB -Werror test_receipt_table.py --xtask-bin "$FCHEM_XTASK_BIN" \
  --rust-test-log "$work/rust.log" --live-log "$work/live.jsonl" \
  --case-log "$work/cases.jsonl" --summary "$work/summary.jsonl"
```

The exhaustive check needs the live log, its current verifier and the same driver sources. A changed
source hash, repeated case, missing observation or failed Rust test stops the comparison. To locate a
discrepancy, read `first_diff` in the summary, then select the matching stage in the case file.
