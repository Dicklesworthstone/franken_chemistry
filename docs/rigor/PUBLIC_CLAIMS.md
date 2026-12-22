# Checking public claims

Follow **How we know** beside a home-page example. Its evidence section describes the calculation, its
limits, the related test or plan section, and the SHA-256 digests of the inputs. The theorem links open
the audited revision. Other repository links follow the main branch. A digest lets you distinguish a
newer file from the one the build used.

## Inspecting a proof

**Read the theorems** under the molar mass or batch verdict opens the statements behind that example.
The [scope review](formal/REVIEW.md) identifies what the rational model leaves to implementation checks.
The [binary64 proof](../../formal/FChem/Binary64.lean) covers directed rounding of rational endpoints and
the final containment comparison. The Rust implementation, including intermediate operations, still needs
its own tests. No proof grants admission. The batch comparison
count comes from the recorded Lean and Rust run. The original input dump was outside the repository.

The [proof reader](../../web/src/formal.ts) uses two individual records in the
[FW-59 log](../delivery/FW-59/log.jsonl). Each `#L` suffix identifies a one-based line. Its SHA-256 covers
the UTF-8 bytes excluding the line ending. Appending a run leaves the existing citations intact. To change
a citation, review the new record and source revision together. The build checks the output, the recorded
BLAKE3 hashes of the Lean and comparison sources, and the theorem names. It does not execute Lean.

For example, the [robot study](../lab-notebook/contact/precontact.md) applies the 0.5 K threshold to each
condition. Each pine test also requires a 25% reduction against both controls. Open the contact chart to
see the tighter limit. The pooled result is descriptive. To reproduce the fitted model from the original
trials, use the [contact replay](../delivery/BD-554/README.md) with a private input directory.

## Reviewing a change

The local `web/wasm/pkg/engine.wasm` is ignored by Git. After changing revisions it can be missing or
left over from a different review. To restore a copy from an earlier build or its fingerprinted preview
asset, run these commands from `web/`. The file name is immaterial.

```sh
bun run wasm:restore
bun run test
```

The command looks for an exact local copy in `wasm/pkg/`, `out/assets/` (or `$OUT_DIR/assets/`) and
previous recovery directories. To use a specific file, run `bun run wasm:restore /absolute/path/to/engine.wasm`.
Recovery requires the exact SHA-256 in **both** review files, checks the embedded source digest, crate
order and file count, then runs the [candidate checks](STANDARDS.md#testing-a-replacement-before-installation).
It reports where it preserved any displaced module under `wasm/pkg/`. A new installation keeps a separate
copy of the qualified bytes. An identical installation stays in place. Missing, duplicate or inconsistent
review fields stop recovery. Neither record is rewritten.

This restores what the site used at review time. Local Rust edits may have changed the inputs since then.
Use `bun run wasm` with `b3sum` available to build a new module and run the native bridge tests. The installer
compares the embedded digest, crate list and file count against the source files before and after qualification.
The older 215-file manifest omitted the transitive registry crate and some embedded inputs. Restoring that
reviewed build cannot establish a match to current sources. Review any changed digest against the affected
examples before updating the claim review.

From `web/`, use `bun src/claims.ts nulls` to inspect the contact sentences and the checks behind them.
Omit the section ID to see changed claims. Each entry in [claims.ts](../../web/src/claims.ts) covers the
ordered sentences in a section, including captions and controls. [The review file](../../web/src/claim-review.json)
records the SHA-256 of each review entry and of each cited input. A missing test or changed input fails before
rendering. `bun src/check.ts` checks the rendered site again.

Adding a Rust test changes the number shown twice on the home page. A
[second scan](../../web/src/source-claims.ts) checks both occurrences and the rounded Rust line count
against the checkout when it reads the page. It counts lines in `*.rs` files under `crates/*` with a Cargo
manifest, including tests and examples. An empty file contributes zero lines. A final line counts even
without a newline. A line containing only `#[test]`, optional whitespace and an optional trailing `//`
comment counts once. This measures source text. It says nothing about which tests ran.

The review command shows the actual sentences. For these three numbers only, after checking the exact
value and formatting, the review digest binds the counter name, its position and the rest of its sentence.
Both counting implementations and the [counter tests](../../web/src/source-claims.test.ts) are pinned.
A stale page fails. A correct new total alone needs no change to the review file. Crate counts, refusal
codes, unsafe-code claims, calculator results and every other number still require literal review.

Read the affected sentences against the changed inputs and rerun the relevant examples. Correct any
disagreement before changing the corresponding review hashes. Use `shasum -a 256` on the input files.
The section hashes are printed by the inspection command. Neither command writes approval.

For a preview, set `OUT_DIR` to a fresh directory on the build volume and run `bun run build`. Inspect
`bun src/claim-language.ts` with the same `OUT_DIR` for strong wording, including page titles, labels,
study reports and plan chapters. The address and order of each passage matter. Review changed passages
against the named study, plan entry or implementation before updating [the wording hashes](../../web/src/claim-language.json).
The build also checks the [priority wording log](../lab-notebook/NOVELTY_LOG.md) against the README,
notebook sources and every rendered HTML page. To inspect a mismatch from `web/`, keep the same
`OUT_DIR` and run `python3 -IB ../planning/tools/check_novelty.py --site "$OUT_DIR" --review --no-log`.
Run `bun run test:claims` to record a separate notebook check.

Run `bun run test:gates` against that preview. The release build runs it before upload. It checks the
unchanged site and then four scratch copies with an altered home-page sentence, a guarantee, a claim
of priority or a changed WebAssembly download. Each copy must fail for its own reason. A crash, a
missing change or a change to the original site fails the run. Results go to the FW-68 log.

The foam planner in `bun run build` and the thermal replay in `bun run test` use the same Python
environment. Both call `python3 -IB -Werror` and need NumPy and SciPy. From `web/`,
run `python3 -IB -Werror ../docs/delivery/BD-554/cycles.py --help` to check the imports. If an import
fails, activate a virtual environment containing both packages before running Bun.

Run `bun run test`, `bun run test:browser` and `bun run smoke <preview-url>` on the preview. The smoke
test needs a running server. It checks each dose and receipt against the calculator, omits water,
checks that the refusal clears the previous readings, then restores water at a different index.

A successful replay confirms agreement with the archive. The published measurements were already
available. This evidence cannot establish independent custody, a new material property or a validation grant.
