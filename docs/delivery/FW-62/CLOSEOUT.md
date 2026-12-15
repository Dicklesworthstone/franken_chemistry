# FW-62 local evidence, 2026-12-15

**Open.** The working tree contained changes on top of `ae0040c6084cd08f89d5ad1d8da185f3b1bf9832`.
The browser used a prebuilt module. The 20 GiB internal disk preflight exited 1 with about 12.6 GiB available.
The clean-checkout rerun, Cargo through rch with one job, and release qualification remain outstanding.

[Inspecting the claims and inputs](../../rigor/PUBLIC_CLAIMS.md) explains how to reproduce the checks.
From `web/`, use a fresh preview directory on the build volume and the prepared media directory. These
are results for the working copy, including the changes to the notebook and the phone layout.

| Check | Exit | Observation |
| --- | ---: | --- |
| `bun run build` | 0 | 101 indexed entries and studies, 13,199 internal references |
| `bun run test` | 0 | TypeScript and 34 source tests |
| `bun test src browser` with the preview | 0 | 35 tests including the browser test, no skips |
| `bun run smoke <preview-url>` | 0 | 13 figures, desktop, 390 px phone, scripts disabled, evidence links |
| `bun run test:claims` | 0 | Separate priority wording review, 1,319 passages |
| `bun src/check.ts` | 0 | 32 claim groups, 42 source and test digests, 121 HTML files and README scanned |
| `target/debug/xtask check-log docs/delivery/FW-62/log.jsonl` from the root | 0 | Existing binary accepted both rows |

The source tests are included in the combined count. The [log](log.jsonl) records the last two
working-copy checks of the built pages and tests, including BLAKE3 for 29 inputs and three generated pages.
Its BLAKE3 is `2269aadc225b458b113aa743c04a6343bf59bc4a55884d4eb37013ba14d18089`.
These checks share the shipped engine and the archive. They do not count as independent validation.

## Failure controls

Each change ran separately in a disposable preview copy with `bun run build`. Each command exited 1.

- FW-62.01 removed the first sentence of the hero introduction. The diagnostic named `/#fig-hero`.
- FW-62.01 renamed the contact study test. The diagnostic named the missing test and `nulls`.
- FW-62.02 added “proven accuracy” to the footer. The wording check flagged public, plan and notebook pages.
- FW-62.03 changed water from 0.060 g to 0.061 g in the scale record. The build reported the weighing
  file and the five affected groups before creating the preview.
