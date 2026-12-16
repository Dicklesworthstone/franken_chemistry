# FW-65 · first molecular identity hunt

**The run failed.** It reached all 4,096 [sealed records](SEAL.md). The packaged engine accepted
3,932 originals, then refused 60 equivalent walks across 46 of those molecules. No accepted pair
split one identity or collapsed two distinct identities in the comparisons below.

## First run, retained as scored

Beads comments 1270 and 1271 on FW-65.02 and FW-65.03 fixed the comparison policy, seed, order,
budgets and stopping rule before execution. The corpus and seal were committed at
`eb35ad1e50fc78111f4df084d29309bf289f89e9`. The hunt itself ran from a modified checkout.
[The log](log.jsonl) records the exact BLAKE3 inputs, counts, refused CIDs and reductions in
`fw65-sealed-2026-12-16T02:12:14Z`. That line including its LF has BLAKE3
`0243bdca154665718d58a027705b5b5a671a2b5f98032adbd96e76b0efea6393`.

1. `python3 -IB docs/delivery/FW-65/check_seal.py` verified the frozen bytes and rejected a changed byte.
2. `bun web/src/identity-hunt.ts --discovery` passed on 20 separate records. Discovery tests also
   caught a spelling hash and isotope erasure. The reducer found both a two-atom label join and a
   three-membered cycle when an actual cycle was required.
3. `bun web/src/identity-hunt.ts --sealed` exited 1 after 27,799 comparisons. The cap was 32,768
   comparisons or 900 seconds. Each applicable arm ran once per accepted record. The two traversal
   seeds use SHA-256 of `fchem-fw65-walk-v1/<CID>/walk1` and its `walk2` counterpart.

| Required relationship | Tried | Matched | Refused | Same input spelling |
| --- | ---: | ---: | ---: | ---: |
| Same, shuffled traversal 1 | 3,932 | 3,897 | 35 | 2 |
| Same, shuffled traversal 2 | 3,932 | 3,907 | 25 | 2 |
| Same, isolated alternating six-carbon ring | 2,962 | 2,962 | 0 | 0 |
| Same, bracket hydrogen count | 3,925 | 3,925 | 0 | 0 |
| Same, canonical reread | 3,932 | 3,932 | 0 | 3 |
| Different, isotope | 3,932 | 3,932 | 0 | 0 |
| Different, charge with adjusted hydrogen count | 3,928 | 3,928 | 0 | 0 |
| Different, distinguishable stereo inversion | 1,256 | 1,256 | 0 | 0 |

Equivalent pairs required the same ID, formula and canonical spelling. Seven comparisons repeated
the input text. Charge edits can change composition. A missing transformation does not count as agreement.
Each accepted original had a distinct ID and distinct source InChIKey. Selection excluded duplicate
source keys, so this comparison can only reveal disagreement in the direction of merged identities.
Neither the source key nor this finite test establishes general correctness.

The remaining **164 originals received no comparison**. The refusal counts were 94 stereo, 64 valence,
two size limits and four null codes. The public wrapper now types otherwise unclassified canonical writer
errors as `FCHEM-IO-BRIDGE`. Historical reproduction needs the wrapper at the seal revision and the
packaged module with BLAKE3 `7891a68d358bcab2f00fb9c3821f631ee378dd454974748476563b7186d23a54`.
The module is a local build output. A later replay on changed code cannot be a new blind experiment.

## After opening the results

All 60 failed walks reported `FCHEM-IO-SMILES-STEREO-AMBIG` and contained a directed ring label.
So did 89 of the 94 stereo-refused originals. That lexical overlap does not establish recovery.
The 8,192-probe reduction budget yielded 25 fixed points under the implemented edits, one partial
reduction and 34 untouched cases. The predicate preserves the arm and refusal code. A reduction
need not retain the original chemical structure or underlying reason for refusal.

- A **separate post-reveal diagnosis** (comment 1277, `bun web/src/identity-reduce.ts --post-reveal`)
  used only the 60 failed walks, the pinned historical module, generator and edit set, and the current
  wrapper. Each probe required a successful source ID and the specific directional ring closure refusal.
  All 60 reached a single-edit fixed point in 18,281 probes out of 491,520 allowed. The 60 reduced
  sources range from 6 to 124 characters. They are parser regressions, not new experimental subjects.
  The original hunt, budget and failed score above are unchanged.
- `bun web/src/identity-witnesses.ts --inventory` authenticates both records and rebuilds the 60
  original and 60 reduced pairs. The keys are CID, walk and original or minimal in
  `fw65-reduction-2026-12-16T02:35:17Z`. The `--historical` control reproduced the expected refusal
  on 120/120 pairs. Sending the older unoptimized build to `--candidate` failed all 120 as expected.
  A digest mismatch and reuse of the packaged module both stopped before evaluation.
- The installer supplies `FCHEM_CENSUS_WASM` and `FCHEM_CENSUS_SHA256` to the `--candidate` test.
  All original and reduced walks must produce real matching IDs, formulas and canonical spellings
  that survive another read. Both the historical and replacement checks require 46 distinct original
  identities. Two walks from one CID must agree. Reduced inputs may coincide across CIDs.
  These are exposed regressions only. The offline check uses `b3sum`.
- Development used fresh examples. `F/1.C1=C/F` and `F1.C\1=C/F` should agree with `F/C=C/F`.
  A ring mark describes a traversal, so reversing its endpoint reverses its slash. The writer also
  needs a place for this mark on cyclooctene. See [Daylight SMILES §§3.2.4 and 3.3](https://www.daylight.com/dayhtml/doc/theory/theory.smiles.html).
- A separate asymmetric conjugated triene with F and Cl termini had only four of eight configurations
  accepted by the historical module. The writer must propagate relative directions through shared
  single bonds. [OpenSMILES discusses coupled directions](https://github.com/opensmiles/OpenSMILES/blob/master/opensmiles.asciidoc#L1320-L1334).
- The candidate installer exercises the independent controls before replacing the module. The current
  bytes fail the first directional ring test as expected.
  See `fc-bd-001-9vlxm`, `fc-bd-001-5anyz` and FW-65.02, .04 and .05.

## After the fix

The rebuilt module `70059fcb…` passed every installer check, including 120/120 witnesses, and the
native Rust tests passed. A rerun from a clean export reproduced the scored run above.
[CLOSEOUT.md](CLOSEOUT.md) lists the commands, counts and hashes. The score above stays as recorded.
