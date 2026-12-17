# FW-57 close-out

2026-12-17, bead FW-57.06. The code for FW-57.01 to .04 landed on 2026-12-15 (ecd1891 and 9a26396), and
FW-57.05 closed that day. What was left was verification: native reruns at a committed revision, the
oracle counts in the log, the blind review of the checker that FW-57.02 requires, and the live checks. All
of it was rerun at `2c85e115bd0e57c274ed543042c1c02fb64ff137`. Every cargo command went through rch with
`-j 1`, on an rch worker. No source file changed.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-57.01 | `cargo test -p fchem-formulation` passes with the new tests; every caller compiles against `CommandVerdict`; compatible outputs are unchanged | 29 test binaries, 228 tests, 0 failed. The compatible-case golden outputs in `recipe_cli/point.rs` pass unchanged | closed |
| FW-57.02 | The oracle agrees with `match_command` on every record; tamper set 100 % rejected; null controls behave; counts in the log; a blind review | Native: 100,000 records, exact vertex oracle, 769,416 certificate mutations all rejected. WASM: 100,000 records, 70,360 conflicts, each with an engine certificate. Blind review: no false accept found | closed |
| FW-57.03 | CLI prints a certificate at 0.061 g and 0.078 g and a witness at 0.060 g; bridge tests pass; `bun run wasm` rebuilds the engine | `recipe_cli` 33/33 pins all three outputs byte for byte; bridge 16/16. The engine was rebuilt on 2026-12-15 (SHA-256 `e1d22e34…`). The release engine `70059fcb…` carries the same certificates | closed |
| FW-57.04 | Local and live smoke pass with the new assertions; the screenshot at 61 mg shows the two bands | The live smoke passes on version 63766667. Live screenshots at 1440 and 390 px: two bands at 61 mg, water alone at 78 mg, no horizontal overflow | closed |
| FW-57.05 | Every refusal code is classified by its evidence | Closed 2026-12-15: `docs/rigor/NEGATIVE_VERDICTS.md` and its scanner | closed |

## Reruns

Each row below is in `log.jsonl` as `FW-57.0x/closeout-*` or `FW-57.02/blind-checker-review`.

| Command | Exit | Result |
| --- | --- | --- |
| `cargo test -j 1 --locked -p fchem-formulation` | 0 | 29 test binaries, 228 passed, 0 failed |
| `cargo test -j 1 --locked -p fchem-formulation --test weighed_feed --test recipe_cli -- --nocapture` | 0 | `weighed_feed` 16/16, `recipe_cli` 33/33 |
| `bun web/src/weigh-oracle.ts 100000` | 0 | Seed 570002: 29,640 compatible, 70,360 incompatible, 70,360 engine certificates |
| `cargo test -j 1 --locked --manifest-path web/wasm/Cargo.toml` | 0 | 16 passed |
| `bun src/smoke.ts https://frankenchemistry.com` | 0 | 13 figures, including the 61 mg and 78 mg weighing assertions |

The native oracle test is `every_verdict_carries_evidence_that_a_separate_checker_confirms`, seed 570002. It
decides each record by exact integer vertex enumeration of the `(scale, offset)` polygon, separately from
`match_command`:

- 100,000 records, 20,000 for each slot count from 2 to 6: 27,868 compatible and 72,132 incompatible;
- 99,998 certificates and witnesses checked against records they were not made for;
- 27,868 wrong witnesses rejected;
- 769,416 certificate mutations rejected, which is all of them.

The native and WASM generators differ, so their splits differ.

## Blind review of the checker

FW-57.02 asks for a reviewer who reads the checker without reading `match_command`. A fresh agent got four
files and nothing else: the statement from `docs/rigor/STATEMENTS.md`, the certificate types, the record
types and `check.rs`. Its verdict was **sound with caveats**. It found no way for a forged witness or
conflict to pass, and no false refusal. Its findings:

- `check_command` does not itself require a positive scale. The spec's two forms of compatibility agree only
  when `s > 0`. `WeighedFeed::bind` refuses a nonpositive scale support (`weighed.rs:103`), and the feed's
  fields are private, so no feed the checker sees can have one. The checker therefore relies on that
  constructor.
- A slot missing from the programmed masses would panic rather than pass (fail-closed). This also rests on
  `bind`.
- Exactness depends on `Rational`'s ordering being exact.
- A verdict carries no record identity, so a caller must check it against the feed that produced it. The CLI
  and the bridge both do this.

The reviewer also transcribed `check.rs` into exact fractions and ran it against its own pairwise oracle on
80,000 random records: 0 false accepts and 0 false refusals. That tests the transcription, not the Rust.

## Limits

- **Parallel conflicts.** The random records produced none, because parallel offset lines need equal
  readings. The targeted parallel case in `weighed_feed/command.rs` covers that path.
- **Engine rebuild.** It was not repeated here. The 2026-12-15 rebuild is recorded in the FW-57.03 bead and
  pinned by `web/src/claim-review.json`. The live site runs the release engine `70059fcb…`, whose weighing
  output the live smoke asserts.
- **Review independence.** The reviewer is another instance of the same model family as the author. It saw no
  producer code, but it shares that family's habits.

## Hashes

`CLOSEOUT.b3` holds the BLAKE3 of the evidence files at 2c85e11. Check it from the repository root with
`b3sum --check docs/delivery/FW-57/CLOSEOUT.b3`.
