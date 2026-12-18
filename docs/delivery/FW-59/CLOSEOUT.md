# FW-59 close-out

2026-12-18, bead FW-59.06. The proofs landed between 2026-12-15 and 2026-12-17:
- 60a2d32: the workspace and gate (FW-59.01);
- d51bd92: the weighing elimination (FW-59.03);
- 221823f: the interval rules (FW-59.02);
- ea28f30: the ordering rule and simplex closure (FW-59.05);
- 9979690 and 1624f52: the Rust comparison and the statement audit (FW-59.04);
- 92c7001: the rigor page.

Every check below was rerun at `1624f52aadbed79bf114891e1e34fcc0a4acad7c`:
- Lean, Python and Bun ran in a full clone of that commit on the build SSD.
- Rust ran through rch with `--base 1624f52a… --clean-overlay --no-overlay`, the committed tree with no working-tree
  overlay.
- Rows are in `log.jsonl`. No source file changed between the reruns and this record. Only `REVIEW.md` gained a
  note in 92c7001 recording the rebuilt packet's hash.

## Children

| Child | Done when | Evidence | Status |
| --- | --- | --- | --- |
| FW-59.01 | `lake build` and `formal/check.sh` pass on a clean clone; the planted files fail | The gate passes: 83 theorems, axioms `propext`, `Classical.choice` and `Quot.sound` only. Each of the five planted files fails on its own layer, and the hidden `sorryAx` is caught by the audit alone. `test_check.py` 2/2 | closed |
| FW-59.02 | The theorems are proved with no `sorry`; the five-formula comparison matches exactly | `Interval.lean` and `MolarMassSite.lean` are in the passing gate. `site_endpoints.ts` matches 5 of 5 formulas, with 0 mismatches, on both the frozen local engine `e1d22e34…` and the release engine `70059fcb…` | closed |
| FW-59.03 | All four theorems proved with no `sorry` and only the standard axioms | `matchCommand_sound`, `matchCommand_exact`, `matchCommand_complete`, `checkConflict_sound` and `certificate_exists` are in the passing gate | closed |
| FW-59.04 | Zero mismatches on the full run; the planted mutation caught; the statement review recorded with no open discrepancy | 40,000 records, 0 mismatches. Four planted mutants are each caught. `docs/rigor/formal/REVIEW.md`: three blind rounds, no open discrepancy | closed |
| FW-59.05 | The three theorems are proved and linked from the IR-2 and G-DATA-90 statement entries | `Order.lean` and `Simplex.lean` are in the passing gate. The IR-2 and G-DATA-90 plan rows and `composition-closure` link them, and `check_statements.py` resolves every link | closed |

## Reruns at 1624f52

| Command | Exit | Result |
| --- | --- | --- |
| `lake build FChem FChemCheck` | 0 | 1,807 jobs |
| `formal/check.sh --log …` | 0 | PASS, 83 theorems |
| `formal/check.sh --planted planted/<f>.lean` for each of 5 files | 1 each | FAIL, as each file is meant to |
| `python3 -IB formal/test_check.py` | 0 | 2 tests |
| `bun formal/site_endpoints.ts --wasm <engine>`, on 2 engines | 0 | admitted 5, theorems 5, mismatches 0; the denial control `Xx2O` refused |
| `cargo test -j 1 --locked -p fchem-formulation --test weighed_feed` (rch, clean base) | 0 | 16 passed, 1 ignored |
| the same with `fw59_04_dump_records_and_rust_verdicts -- --ignored --nocapture` | 0 | 40,000 records; dump `b3:54da0308…`, byte-identical to the FW-59.04 dump |
| `python3 -IB formal/match_vs_rust.py <dump>` | 0 | 6,254 compatible, 222 parallel, 33,524 crossing, 0 mismatches |
| `check_statements.py`, `test_check_statements.py` | 0 | OK; 15 tests |
| `check_trust_model.py`, `test_check_trust_model.py` | 0 | OK; 8 tests |
| the three plan checkers | 0 | ALL OK, 0 cycles, 0 missing |

**Header line.** The first `match_vs_rust` attempt logged a FAIL: `expected=0`, `seed=0`.
- Under the hook, libtest printed `test … ... ` on the same line as the dump's header line, so a dump extracted
  with `^FW59 ` lacked its header.
- The harness refuses a dump without a complete header. Extracting with `grep -o 'FW59 {.*$'` recovered the
  header, and the result matched.
- The FAIL row stays in the log.

**The mutants were not rebuilt.** The four planted rows at 9979690 hash:
- the dump test, the Lean model, `Match.lean` and the harness, all identical to 1624f52;
- each mutated `command.rs`, which regenerates exactly from the committed source and the one-line change in
  `formal/match_remote.sh`.

They are as follows; each mutant was run on 8,000 records.

| Mutant | Change | Records that differ |
| --- | --- | --- |
| crossing | `>` to `>=` in the crossing test | 2,044 |
| floortie | the floor's tie-break made non-strict | 16 |
| ceilingtie | the ceiling's tie-break made non-strict | 124 |
| parallel | `gap < 0` to `gap <= 0` | 1,896 |

The floor tie-break went undetected (0 of 4,000) on FW-57.02's draws alone. Grid records were added for this case,
because they force tied scales and parallel lines.

## What this does not cover

- **What the Lean runs on.** The model runs in Lean's interpreter (`lake env lean --run`), not as a native
  binary. It is the same definitions the theorems are about.
- **What is proved.** The proofs are over ℚ, for a transcription of the Rust.
  - The binary64 outward rounding and the Rust source itself are not proved. `docs/rigor/TRUST_MODEL.md` lists
    them as residuals.
  - The Rust is compared with the model, by record for the weighing and by the five site formulas for the
    molar mass.
- **Not compared with the Rust.** `Order.lean` and `Simplex.lean` are proved but not run against the Rust on the
  same inputs. Their Done-when did not ask for it, but the epic's purpose names that comparison for every theorem.
  Follow-up f20lj (69f5158) runs both: 30,000 interval pairs and 20,000 amount lists with 0 mismatches. Four planted
  mutants are each caught. The rows are in `log.jsonl`.
- **The audit.** It covers the headline statements of five files against five entries, not all 83 theorems. The
  packet rebuilt from 1624f52 (`de5ba627…`) differs from round 3 only in the IR-2 assumption clause, which was
  added at the reviewer's note.
- **Review independence.** The reviewer is another instance of the same model family as the author. It saw no
  proofs, but it shares that family's habits.
- **The Lean build.** It reused the clean clone's own `.lake`: mathlib's prebuilt oleans from
  `lake exe cache get`, and modules unchanged since FW-59.01's clean-clone run. Lake rebuilt every changed module.

## Hashes

`CLOSEOUT.b3` holds the BLAKE3 of the evidence files at 104928a. Later commits change some of them:
`formal/match_vs_rust.py` gained `--model` in 69f5158. So check the hashes against an export of that commit:
`git archive 104928a | tar -x -C DIR`, then `b3sum --check docs/delivery/FW-59/CLOSEOUT.b3` from `DIR`.
