# FW-58 · When two molar-mass calculations agree

K-VER decides admission under P-FCHEM-ADMIT-1. The second calculation compares both exact rational
endpoints for the submitted formula. A disagreement, an unsupported input, or a repeated implementation
or transcription adds **zero** passes. Both calculations rely on the same publications and compiler.
Agreement says nothing about the composition of a physical sample. Requiring two passes remains open
in `fc-bd-001-froji`. See [the trust model](../../rigor/TRUST_MODEL.md) and
[the admission contract](../../../crates/fchem-admit/CONTRACT.md).

## What ran

The four child close notes cite successful tests. The first three include SilverValley’s separate review.
The FW-58.05 runs below repeat the checks. A repeat by the implementer supplies regression evidence only.

| Child | Reproduction and controls | Outcome |
| --- | --- | --- |
| FW-58.01 | Compare both CIAAW transcriptions and CODATA Mᵤ. Check seven planted differences and an unreadable file. | Exit 0. All 84 elements agree, including 14 interval and 70 single-value rows. Mᵤ agrees. 8/8 tests passed. |
| FW-58.02 | Run the independent reader, hand-calculated enclosures, refusal and property tests. | Exit 0. 8 library, 18 enclosure and 3 property tests passed. No dependencies of the checker. |
| FW-58.03 | Compare exact endpoints, outward containment and refusal parity at seed 96769908146177. | Exit 0. Two 48-test runs included both differential tests. 10 demos, 436 literals and 100,000 generated formulas yielded 91,388 common answers, 9,058 common refusals and zero disagreements per run. |
| FW-58.04 | Check five formulas in g/mol and kg/mol, repeated code, copied tables, altered endpoints, labelled atoms and unrelated families. | Exit 0. 10/10 native receipts had two passes. Labelled water had one. The 73-test relation run and 17-test native web bridge run passed. |

The control used 50,000 generated formulas at seed 96769908146176. The untouched transcription had no
disagreements. Changing one last digit of carbon’s lower bound caught exactly the carbon-containing
answers, more than 1,000. The test asserts equality of the counts. The [transcriber’s notes](../../../crates/fchem-xcheck/data/SOURCES.md)
identify the four source snapshots. The comparisons here used the checked-in transcriptions.

The checker remains a dependency-free leaf. Its original test-only use expanded in FW-58.04 so
`fchem-admit` can record the second calculation. Layer checks covered 14 crates and 29 edges.
License checks covered 204 reachable packages and 856 sources. Both returned zero findings.
The test counts above overlap. In particular, both native suites include admission tests.

## Site

The admission figure and formula console display the checkers, outcomes, source and table fingerprints,
compiler and receipt ID. An edit clears the prior result. During module loading the static example is
readable and the admission controls are disabled. The formula field has no form submission name.

The release module was built remotely, optimized with the feature list in `web/src/wasm.ts` and tested
as the exact bytes downloaded from the preview. The original module used for the historical identity
hunt was left in place in the shared checkout. No publication or change to a grant was made.

- SHA-256 `a5fe94dda851276344e2190c862bdda51ef8e08b61e4df88e16470bbc04def7d` (1,315,746 bytes).
- BLAKE3 `dc74eb0a417d4421ed509b6125151e8f3ff0192062848e0c1cdc0eb92668d277`.
- All five presets returned distinct receipts with two passes. The isotope returned one, all four
  altered claims were denied, and the unknown element was refused. Five exact interval pairs matched
  the formal site statements. This comparison did not rebuild Lean.
- Preflight ran 23 tests and matched 120/120 original and reduced identity witnesses. The optional
  external OpenSMILES corpus was not supplied. The local witness and census checks ran.
- TypeScript passed. Bun passed 112/112 tests across 21 files. Chrome exercised 13 figures, the console,
  a delayed module, search, the notebook, links and phone layouts. The 375 and 1280 pixel sweeps opened
  all five receipts and found no overflow or page errors. Each receipt showed seven source and table hashes.
- The combined site checked 47 intervals, 7 verdicts, 13,605 references and the Markdown download.
  Its clean check exited 0. Each modified copy exited 1 for the intended reason, covering changed copy,
  unreviewed strong language, an unsupported priority claim and a modified downloadable module.

## Replay

The [run log](log.jsonl) gives per-run base revisions, inputs, counts, exit codes and remote overlay
fingerprints. RCH ran locked Cargo commands serially with one build job. The resource envelope was
cooperative. No OS enforcement claim follows. A worker’s disk refusal before execution is recorded
as unavailable. The old bridge attempts are superseded by the successful native bridge run.

The initial Rust overlay used `ea28f304848ab0898c1e36afc98753807c1889ac`. Its admission sources
subsequently landed in `0684dc8e3f789259ee063c2f9056796575a81cf2`, the base for the native replays.
The site was exported to fresh directories by checking out an isolated index with selected source inputs.
This kept unrelated edits and prior output out of the build. Tree IDs identify the selected source files.
The site job used installed web dependencies, local media and the checked module.
The combined preview includes peers’ updated interval assumptions, theorem references and test census.
These source checks give no qualification to a separate Lean run.

RCH refused the additional combined Rust replay before launch (E330, worker disk reservations).
The successful `children-replay` ran on source tree `266dca78b9e303e324e337e31a07c0d25437802b`.
Git comparison with the final preview found no changes to the four Rust packages under comparison,
their workspace manifest or lock, or the web bridge. Reapplying the literal selection in
`xcheck_differential.rs` to both trees gave the same 436 strings. Their sorted, LF-terminated UTF-8
list has BLAKE3 `fd2fec7ac7bfbea8a5e51828646c7ef10b696927730dc97dca2ebe00e5bcb2ad`.
The two completed runs have identical lists of passing test names. The native receipt IDs in the
48-test replay and the 73-test suite match for all ten formula and unit pairs.

Run the Cargo steps through RCH from the repository root with `CARGO_TARGET_DIR` on the build SSD.
Use a fresh source export for the browser steps. Point `preview` at a new output directory,
`media` at the media directory and `loopback_url` at a server for that preview.

```sh
export CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1
python3 -IB planning/tools/check_ciaaw_second.py
python3 -IB planning/tools/test_check_ciaaw_second.py
cargo test --locked -j 1 --no-fail-fast -p fchem-xcheck -p fchem-admit -p fchem-formula \
  --lib --test enclosure --test property --test independent_checks --test mass_relations \
  --test xcheck_differential -- --test-threads=1 --show-output
cargo test --locked -j 1 --no-fail-fast -p fchem-admit -p fchem-specimen -p fchem-formulation \
  -p fchem-formula -p fchem-elements --lib --test independent_checks --test mass_relations \
  --test history_relations --test weighed_feed --test cg3_01 --test cg3_04 --test exposure_history \
  --test kver --test kver_receipt --test handle --test inv_clm_02 --test contract_readback \
  -- --test-threads=1 --show-output
cargo test --locked -j 1 --manifest-path web/wasm/Cargo.toml --lib -- --test-threads=1 --show-output
cargo build --locked --release -j 1 --manifest-path web/wasm/Cargo.toml -p fchem-web --lib --target wasm32-unknown-unknown
cargo xtask check-layers
cargo xtask check-licenses
cargo xtask check-log docs/delivery/FW-58/log.jsonl
# In the clean export only. Preserve any installed module.
test ! -e web/wasm/pkg/engine.wasm && mkdir -p web/wasm/pkg &&
  BINARYEN_CORES=1 wasm-opt -Oz --enable-bulk-memory --enable-bulk-memory-opt \
    --enable-multivalue --enable-mutable-globals --enable-nontrapping-float-to-int \
    --enable-reference-types --enable-sign-ext --strip-debug --strip-producers \
    "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/fchem_web.wasm" -o web/wasm/pkg/engine.wasm
bun web/src/check-wasm.ts web/wasm/pkg/engine.wasm a5fe94dda851276344e2190c862bdda51ef8e08b61e4df88e16470bbc04def7d
bun formal/site_endpoints.ts --wasm web/wasm/pkg/engine.wasm
(cd web && ./node_modules/.bin/tsc --noEmit && bun test src)
(cd web && OUT_DIR="$preview" MEDIA_DIR="$media" bun run build)
(cd web && OUT_DIR="$preview" bun test browser)
(cd web && bun src/smoke.ts "$loopback_url")
```

For the dependency checks, the replay used the existing xtask executable with `--metadata` from
`cargo metadata --locked --offline --format-version 1` and an isolated license log. For the remote
log check the xtask alias was expanded with `-j 1` and an explicit Linux target. The four negative
site controls used `exercise` and `site_digest` from `planning/tools/check_web_gates.py` on copies
of the preview. The digest was unchanged afterward.

## Evidence files

The locked xtask log validator on RCH job `30155592936988746` returned 0. It read all 44 rows with
zero findings. The log retains 35 passes and nine unavailable attempts. All 76 distinct file digests
from the final combined checks and replay request matched the clean source export.

The final combined preview used tree `5a5a580a938ce42c7235441bf9e024ee87752457` based on
`254810cc64ef2bc38c742f9cd1c3c062093c49c7`. Its site digest was
`b3:f54d4cb81a970760b75549f6d8e35a18f13238766bd49ed27455260469c4e1a0`.
The log records the exact reviewed inputs. The later [FW-68.02 publication check](../CI.md#website-release-fw-6802)
added one reviewed digest for the weighing figure with its certificate required. The preview's
`claim-review.json` had BLAKE3 `1ddcf7000d7c7a507c6dfa1625a3e81774efe46c0a41dcb9669da4368fd82105`.
The publication review then had BLAKE3 `71b98de1f098eaae7ea53a0f71eb55bbf6867d35c5b76664b166436d2ea47efc`.
The original smoke test had BLAKE3 `4f1530c01fc609f1ff23075e32820d5f2982ad577a65d06549fc46f0ad82b87b`.
The manifest below includes the later [combined proof and receipt review](../FW-62/CLOSEOUT.md).
It updates the rigor section, its proof inputs, the browser smoke checks and the cited regression tests.
The recorded FW-58 runs still refer to their original inputs. Recheck from the repository root.

```sh
awk '/^[0-9a-f]+  / && length($1) == 64' docs/delivery/FW-58/CLOSEOUT.md | b3sum --check
```

```text
7dc50c8b54a67db8a8cea0e5851cd862f2317fa4914791741499dc483ccd3bf6  crates/fchem-xcheck/data/SOURCES.md
152920c3dea42afd8ace86bb17092a08fee7821b73aacee6499dd790ab8a91b9  crates/fchem-xcheck/data/ciaaw-2024-second.tsv
7c811d5bc7ccd4904ee4cf01ade333be51fe7470830ddea77435300eaecc5769  crates/fchem-xcheck/data/codata-2022-mu.tsv
b5852eded9755af6466f137101421d1526134eada14a194f8402db9f45a39100  crates/fchem-elements/data/ciaaw-2024.tsv
95ec7c05630eab00cddf1cc3944b239b51d92651eca60809b9e624ec3ca33848  planning/tools/check_ciaaw_second.py
778f87cad27404e8e39b7feb17be1cd04de29292e04c89234230d92c7b724088  planning/tools/test_check_ciaaw_second.py
2e137e6241263e151537295dfd934fec4b8a078cfade90a62a92f264c77507c7  crates/fchem-xcheck/tests/enclosure.rs
91dee130faf43fb51c9bf88f95a265e94af726a57db1e0c9b474be1c1835f544  crates/fchem-xcheck/tests/property.rs
d2f985aa7abf49cda502704b61014fb94be21ccde0ebe77134b262b3eb9138d4  crates/fchem-formula/tests/xcheck_differential.rs
c90110b8f506d3922280081c3ab3f315bc5d4a760b534b26ae45fa9de3ff8b82  crates/fchem-admit/src/admit/checks.rs
d2f6dfdb00d9c32108837e95f050ef88170694cac6e5b8b68d7de8a7448c21e2  crates/fchem-admit/tests/independent_checks.rs
6ad814058f04bfd69b782e1bcc62d24eec3bc8bbc20c3b2934dfbcf54499dbd4  crates/fchem-admit/tests/mass_relations.rs
7f0632ffc4323ae2da77f11bedbebe0f133cc10f553204ddebab6892961b9334  web/wasm/src/more.rs
39e213fba9ec35d1732340b89dd61008c267f9f69820b7e395d2ada3f48d2fe8  web/src/figures/receipt.ts
8d6c781812dffa79f5accc98fb5d2c74456858fdc0be28a11f765bf18540ce09  web/src/figures/receipt.test.ts
9d5ec6bbb6b02eee72099804392497007a73f35e5950087c51499520173a4214  web/src/figures/admit.ts
f3f9ec96fed8228e97b03aa13a066d62e2f2f2c4287a1422f0537cbdb2ca0099  web/src/check-wasm.ts
2129e7f31fd195aecb9721c5596726b258d999ddb526cfc0878e8ab886ec063e  web/src/smoke.ts
eefdd689bd224e705e9ad770d8895a47171bdd021c494da0ccdfd5ef6b89afe3  web/src/claim-review.json
aa6e9cb821e94a3065cc0b49921934ae745b8bc9246ea6cc79f645139d0830f8  web/src/claim-language.json
b52795ac1a46fec48faa2a59b8e4a9c130a21a8954301793ccfbff2e15829528  docs/rigor/TRUST_MODEL.md
3350a9572ddaae1a63710059e01a41edd6fc06e96995bb39072945f4cf1de571  docs/delivery/FW-58/log.jsonl
```
