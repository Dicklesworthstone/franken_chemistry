# FW-62 · Public claims and their checks

The [claim review](../../../web/src/claim-review.json) now covers the combined independent mass receipt
and rational proofs. On the tested export, 33 home and README groups and eight uses groups covered 2,373
sentence fragments. Their 61 evidence digests include two individual records from the append-only FW-59
log. A separate digest covers the publication weighing record with its certificate requirement enabled.
The [reader's guide](../../rigor/PUBLIC_CLAIMS.md) describes how to check the evidence.

## Clean rerun, 2026-12-18 UTC

The three child close notes name their checks and successful runs. This rerun repeated those checks on
fresh Git archive exports based on `92c70010cf1d2c545c92c8d4d189bc52dc713ad1`, with the reviewed integration
files included. The first passing publication tree was `8c5cb44d244afe81f908d6ce5df689323034c3f7`.
Chrome then found an old assertion expecting two pending proof steps. The final tree
`cbf233db5cb79c943bcdfd803fafd90bf8c3aa0b` changes only that smoke test. It checks both proof links and
the ordered evidence classes of all eight steps. Both builds produced site BLAKE3
`377e95a8ff6e4f5f3b7b8f3407738fbb10c3b0ab7748ff8ac1bec91bdb93ea8b`.

Use the locked web dependencies, prepared share images via `MEDIA_DIR` and the [FW-58 module](../FW-58/CLOSEOUT.md)
with SHA-256 `a5fe94dda851276344e2190c862bdda51ef8e08b61e4df88e16470bbc04def7d`.
Run from `web/` in a fresh export. Use a new preview path and a loopback server for the browser checks.
RCH classifies Bun package scripts as local. Cargo ran remotely with one job under the cooperative build exception.

| Check | Exit | Observation |
| --- | ---: | --- |
| `OUT_DIR=<preview> rch exec -- bun run build` | 0 | 101 indexed entries, 13,607 internal references, 47 intervals and seven verdicts |
| `rch exec -- bun run test` | 0 | TypeScript and 118/118 tests, 681,632 assertions on each publication tree |
| `OUT_DIR=<preview> rch exec -- bun run test:browser` | 0 | 1/1, including the 41 notebook blends |
| `rch exec -- bun run build:release` with `OUT_DIR` unset | 0 | 122 HTML pages, 1,333 priority passages, all four changes to the built site caught |
| `bun src/claim-language.ts` | 0 | 65 public, 1,334 plan, 138 notebook and 49 README passages |
| `bun src/smoke.ts <local-url>` | 0 | 13 figures, evidence links, desktop, phone, scripts disabled, search, notebook and share cards |
| Chrome at 375 and 1,280 pixels in both modes | 0 | 8/8 proof destinations, 12 theorem citations on each evidence page, no overflow or page errors |

Each planted change below ran in its own clean source copy with `OUT_DIR=<fresh> rch exec -- bun run build`.
All five exited 1 for the expected reason. The first four stopped before the preview directory existed.

| Child | Change | Diagnostic |
| --- | --- | --- |
| FW-62.01 | Omit the first hero sentence | Review required for `/#fig-hero` |
| FW-62.01 | Rename the contact forecast test | Missing test for `gym` and `nulls` |
| FW-62.03 | Increase the batch water reading from 0.060 to 0.061 g | Seven affected groups named, including `weigh` and `readme` |
| FW-62.03 | Insert a comment before `mem_molarMass` | Stale input `formal/FChem/Interval.lean` |
| FW-62.02 | Add “Proven accuracy” to the footer | Unreviewed wording in public, plan and notebook pages |

The [log](log.jsonl) retains earlier failures alongside their corrected reruns. Its validation checks the row
format, including the three failed rows. The theorem references point into the audited source revision.
The build checks recorded inputs and the comparison counts. This work did not rerun Lean, qualify the
whole merge lane, publish the site or validate a physical prediction.

RCH job `30155592936989021` ran from `xtask/` on base `92c7001` with the selected sources and this log.
The overlay fingerprint was `a97920b0e7a4ac9b8fac831b9b651eba520e2ccbc44d00c699ed8f66b1c145f3`.
The command below exited 0 with 18/18 rows accepted, zero findings and 51/51 listed inputs unchanged.

```sh
cargo run --locked -j 1 --target x86_64-unknown-linux-gnu -p xtask -- check-log ../docs/delivery/FW-62/log.jsonl
```

## Evidence files

Run from the repository root. The generated module stays outside Git.

```sh
awk '/^[0-9a-f]+  / && length($1) == 64' docs/delivery/FW-62/CLOSEOUT.md | b3sum --check
```

```text
80aad348eaf837c7fb9e92ae78a61050640587879e201eddc28853654f5d08e5  README.md
939a9e00c48c9d9a49f838042eb6030452615cb21747ee356ea1250516ba4a83  docs/delivery/FW-62/log.jsonl
2ad449ca6634aa9a45c292c811f8c10e26882b3af4a54ba22145963790756df9  docs/rigor/PUBLIC_CLAIMS.md
3febbc68076d219a6eeef226f0c294b864498080cb709a3c958dc0b0c87fc3f5  docs/rigor/classes.json
7bdee929de6787feaf5b621fb58813a7a86e31f6e1516699b77d6a2905ecb80a  docs/rigor/formal/REVIEW.md
45a1254266088b221260e7b3a2f3007f4e686f23dea3a4ce9accd85bc3ab7e04  registries/claim_statements.toml
8251cfe593c3fc3b01a8c5da1f8d7ea974ac85be64f0dd77975c4450ac693325  web/package.json
eefdd689bd224e705e9ad770d8895a47171bdd021c494da0ccdfd5ef6b89afe3  web/src/claim-review.json
aa6e9cb821e94a3065cc0b49921934ae745b8bc9246ea6cc79f645139d0830f8  web/src/claim-language.json
536a0af6df82e1017825aea53684439bb73cdc9e1fb6858e44a6d85603deb3a0  web/src/claim-language.ts
d1a2ffd0d6c9f7087f9bf5bed77aa9ce106a8d53f000ae4d5a0e08a730938d81  web/src/claims.ts
5d6d5768d9eb188d9f7523e2b40fc2dfafae0e2f631bd1400a5c6b856d6f8f45  web/src/claims.test.ts
3a4eaf74a88dd85a69cfffcbea893e176adc7f6c8aa77e6e6c244a59599da947  web/src/claim-checks.ts
1ceee3ee224b7e09fb610700c193060817fb2ef8d1f8bc6dd476b9916e312dd4  web/src/build.ts
de44f2c8ad8dde21df3116cb32634d211abda1b18dd188ea8336dd94d15f1bc1  web/src/check.ts
6b202250e7ac99e6acc27b347016132a10f0a110ced6198042c82b46de2dc980  web/src/rigor.ts
e7692569c8ce6a4411be8b6a9612c03cae3562a74a57273600eaced2e7667284  web/src/rigor.test.ts
72f09d84c7489ce5cc51857ec85f5b11290d071ced3aef9e6e15529c87fed72a  web/src/formal.ts
2129e7f31fd195aecb9721c5596726b258d999ddb526cfc0878e8ab886ec063e  web/src/smoke.ts
39e213fba9ec35d1732340b89dd61008c267f9f69820b7e395d2ada3f48d2fe8  web/src/figures/receipt.ts
8d6c781812dffa79f5accc98fb5d2c74456858fdc0be28a11f765bf18540ce09  web/src/figures/receipt.test.ts
e04b1ac6984bd9d337777ad5bf9ba834fe0728339ef0200c8347da2917afd17a  web/browser/notebook.test.ts
b501082d45bfe5e8087f222e8541e0415529832ec33f7f8b3fbebd709cae8167  planning/tools/check_web_gates.py
```

## Historical working-copy checks, 2026-12-15

At that time the working tree contained changes on top of `ae0040c6084cd08f89d5ad1d8da185f3b1bf9832`.
The browser used a prebuilt module. The 20 GiB internal disk preflight exited 1 with about 12.6 GiB available.
The clean rerun and Cargo check above supersede that limitation. Release qualification remains open.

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
The original two rows had BLAKE3 `2269aadc225b458b113aa743c04a6343bf59bc4a55884d4eb37013ba14d18089`.
These checks share the shipped engine and the archive. They do not count as independent validation.

## Failure controls

Each change ran separately in a disposable preview copy with `bun run build`. Each command exited 1.

- FW-62.01 removed the first sentence of the hero introduction. The diagnostic named `/#fig-hero`.
- FW-62.01 renamed the contact study test. The diagnostic named the missing test and `nulls`.
- FW-62.02 added “proven accuracy” to the footer. The wording check flagged public, plan and notebook pages.
- FW-62.03 changed water from 0.060 g to 0.061 g in the scale record. The build reported the weighing
  file and the five affected groups before creating the preview.
