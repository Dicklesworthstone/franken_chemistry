# The staged `fchem` command line

One binary over commands that already work (FW-51.08). Each verb runs an existing example file or library function and
puts its record in one `fchem.cli-envelope.v1` result. `compare` (FW-51.10) is the exception: its logic lives here, in
`src/compare.rs` and `src/compare/exact.rs`, on equivalents computed by `fchem-formulation`. FW-51.02 moves this crate to
`crates/fchem-cli` when the root workspace may hold it.

The interface is the [v1 CLI contract](../../docs/delivery/FW-51/FCHEM_CLI_V1_CONTRACT.md). This file covers what the
staged build adds or does differently.

## What a result says

- `provenance` is `annex:fchem`.
- `claim_class` is `NoClaim`, `Estimated` or `Refused`. The type that holds it has no other success values, so no verb can
  print `Verified` or `Validated`. Exact arithmetic prints `NoClaim` here because this binary has no admission path.
- `admitted` is `false`, `grants` is empty and `writes_to_chemdb` is `false`. These are literals in the writer.
- `payload` is the wrapped command's own record, unchanged. A command that prints several lines becomes
  `{"records":[…]}`.
- `conservation_residuals` appears for `formula balance` and `formula reaction`. The wrapper recomputes the atom and
  charge sums from the printed coefficients.
- `git_rev` is the value of `FCHEM_GIT_REV` when the binary was compiled, and `unrecorded` without it. Setting the
  variable later changes nothing. The binary never asks Git.
- `peak_rss_mib` is read from `/proc` and is `null` where that does not exist, including macOS.

## Comparing two recipes

`compare index`, `compare gel` and `compare latent` decide whether recipe A is higher than recipe B for **every** value in
the stated ranges.

- Each quantity is a ratio of two sums of products, and an input enters at most one product in each. So the ratio A/B is
  monotone in each input taken alone, and its extremes lie at corners of the ranges. The verdict is exact rational
  arithmetic. `compare gel` compares squared conversions.
- `compare latent` gives the heat that the capsules take up if every core melts, per gram of everything dosed. That is an
  upper limit. It says nothing about melting temperature, contact time or how a surface feels.
- Ingredients count as separate lots unless `--shared` says otherwise. A shared lot has one value in both recipes. The
  result also says what one lot of each common ingredient would change.
- `not_separated` comes with two input points that put a different recipe ahead, or that tie.
- For each assay the result gives the exact part of its range that would settle the question. `excluded_ends` names the
  ends that do not belong to it, because the recipes can tie there. No single assay can settle an open question at every
  value, because the lead changes continuously. The order of the list is by share of the stated range. That is not a
  probability, and cost is not considered.
- `difference` bounds A minus B. The bounds are attained unless a shared input can pull the ratio either way, as a polyol
  lot can. Then they are safe but can be wide. The verdict does not use them.
- `compare gel` answers only when both recipes gel at every stated value, which it decides exactly. A mixture that branches
  too little, or in which one kind of group can run out first, has no gel point to compare.
- Also refused: index and gel comparisons of files on different entry bases or that differ on counting acids; a shared
  slot that names two ingredients, states different quantities or has two functionalities; a missing functionality or heat
  of melting; and a heat given as one number without a range.
- For `eq_weight = [44, 46]` in g/eq, an index target needs a labelled value such as `eq_weight_nominal = 44.25`.
  The compiler fixes the dose at that value. The comparison retains the whole interval. A quoted exact value such as
  `eq_weight = "177/4"` needs no label. An unlabelled range cannot supply the dose.
- Not covered: weighing error, the error of a real assay, and sol fraction. `fchem-rung-network` bounds the sol fraction
  at one composition, not over a range of compositions, so a verdict on it would not be proved.

At run time each recipe's index range must equal the one `fchem-formulation` reports, and each gel threshold must equal
`fchem-rung-network`'s. A mismatch is an internal error and prints no comparison.

## Melting temperatures and touch decisions

`screen melting` and `decide touch` take the FW-73 research rules out of Python. The rules and their numbers were fixed
there. The files that hold them are compiled in, and each is refused if its BLAKE3 digest changes.

**`screen melting TARGET --reference STRUCTURE=KELVIN…`** estimates the melting temperature of one straight-chain
structure from one or two shorter or longer members of its family.

- With one or two references it uses exactly those. With more, the rule picks two by structure alone and
  `references_not_used` lists the others.
- Every answer lists the study's records for its version of the rule: one reference, two around the target, or two on one
  side. A record is the score of a set that includes chains of the same family and carbon parity. Some sets pool two
  families, and their `setup` says so. `worst_past_error_K` is the largest error in the list. Even chains between two
  references have no record of their own, only a pooled one. Until 2026-12-22 the only scores shown were those for two
  references.
- `placed_like_these` is true if the set has a chain of the same family and parity whose references lay on the same side,
  with the nearer one at the same distance. It does not compare the second reference. If it is false for the whole list, a
  limitation says so.
- `missed_this_structure` tells whether the study, with its own references, missed this structure by more than 3 K. It is
  `null` where the study counted the misses without naming them.
- The records are in `docs/delivery/FW-77/past_errors.toml`. `past_errors.py` copies them from the study's score files and
  names the sets that it leaves out. It fails if a score of this rule is in neither group. Only the Bradley score of the
  alkanes with two references has been replayed since.
- There is no interval for the error of the rule. It waits for FW-77.04, which needs permission to use the measurements.
- `if_references_are_off` is the range if each reference is wrong by 0.5 K. Neither it nor a past error bounds the error of
  this estimate.
- Alkanes and odd alcohols need `--exploratory`. The rule was not chosen on them.
- It refuses a target among its own references, a pair that is too far apart or whose temperatures do not rise clearly
  with chain length, and an estimate that leaves 150 to 400 K.
- The caller supplies the reference temperatures. The program cannot check their source.

**`decide touch contact`** asks whether one foam takes up more heat than the reference foam during contact.
**`decide touch recharge`** asks whether a foam gives back more than a target share of its heat overnight.

- Heat values are interpolated between points of a table, `docs/delivery/FW-77/touch_grid.json`. The Python program
  `docs/delivery/FW-77/touch_grid.py` computed it with the slab model `docs/delivery/BD-554/slab.py` and the scenario of
  FW-73.01. **No Rust kernel melts a layer during contact**, and the first limitation of each answer says so.
- The table repeats every value of the FW-73.01 grid and adds rows at most 0.1 K apart, with one at each of the four kinks
  that do not move with the fusion heat. The coarser grid is up to 6.1 kJ/m² off between its rows. Until 2026-12-22 this
  command used it, and could settle a question the wrong way. `docs/delivery/FW-73/decision.py` still reads it.
- `difference.allowance` widens the range by the error of the table, for contact once for each foam. That error is the
  largest one found at some 4,000 points per table against the solver at half its cell size and time step. It is a
  measurement and not a bound. The error of the slab model itself is unknown and not included.
- The verdict follows plan §22.3. It is `Satisfied` or `Violated` only if the whole range of the difference is strictly on
  one side of zero, and otherwise `Indeterminate`. The arithmetic between table points is exact.
- `flipping` lists every stated error of an open question. `matters` says whether the error changes the range at all.
  `settles_at` says how small it would have to be if the center values and the other errors stay as given, or `null` if
  even an exact value settles nothing.
  `distance_to_change` says how far each input can move before the answer at the centre changes, or that the grid ends
  first.
- Questions outside the table are refused. The recharge target is the caller's choice, because no owner threshold is set
  (OPEN-OWN-11).
- Heat taken up is not a comfort or coolness rating.

## Running a journey

`journey run ID` runs one maintained journey of `data/journeys/INDEX.toml` (plan §37.3) through `fchem-vv`, the runner that
`cargo xtask journey run` uses. For inputs that `xtask` accepts the request is the same: phase M0, two attempts per stage,
the claims registry, the sealed packs, the rights records, the registered invalidation events and the last clean receipt.

- It writes nothing. `--out-receipt` saves the result. Only `xtask` writes to `ledger/`, checks the journey schema, and
  checks the claims registry and its journey bindings. This verb runs on a registry that `xtask` would refuse.
- `payload.receipt` is the runner's `fchem.journey-receipt.v1` and `payload.log` its log lines, both unchanged. The receipt
  can name admission receipts. They were issued to the test harness for its own checks, and this binary admits nothing.
- The receipt's `git_rev` is the revision of the build. The log lines take theirs from `FCHEM_GIT_REV` when the program
  runs, so they say `unrecorded` if that is not set.
- `payload.rights_as_of` is the UTC date of the run. The rights records are judged at that date.
- `payload.stages` gives each evaluated stage its own passport. Its `declared` is the colour that the stage recorded, so an
  exact recipe calculation can declare `Verified` there. The result around it stays `NoClaim` and is not admitted.
- A stage passport's `provenance` is the runner's evaluation context. It covers the inputs of the stage and the contract of
  the crate that owns the stage. The runner reads that contract from the checkout in which the program was built. If that
  checkout is gone, it records the contract as `unrecorded`, and the ratchet cannot see that a contract changed.
- `green` means that every stage ended in a way the journey allows at this phase. A stage whose crate is not built yet is
  `Absent`, which is neither green nor red.
- A red journey is a refusal (exit 2) with the whole record as its payload. The code is that of the red stage which
  refused. If no red stage refused, it is `FCHEM-GYM-JOURNEY-RED`.
- A journey with profiles needs `--profile`. The `known-answer` profile of `J-A-01` uses synthetic cards, so its numbers
  describe no real foam.
- `fchem-vv` keeps its public API behind the `gauntlet` feature, which no release build may enable. This staged binary
  enables it. FW-51.02 has to settle that before the crate moves to the root workspace.

## The Claim Passport

Every result carries `passport`, a `fchem.passport.v1` record (plan §29.4). It is `null` for a refusal, which returns no
value, and for a verb's help. A table prints a short form.

- `authority.admitted` is always `null`. Its type has no values in this crate, so code that prints anything else does not
  compile. `grants` is empty, `policy` and `guarantee` are `null`, and `selection` says that no guarantee covers the
  choice of question.
- `authority.declared` is `Estimated` for a model output and `null` for exact bookkeeping, which claims nothing about a
  material.
- `value` points to the answer if the verb has one. If the record holds several values it is `null`, and the passport
  covers them all.
- `domain` is `inside` if the program refuses outside a range recorded in this repository, `inside-declared` if the caller
  declared the range, `not-checked` if the method assumes conditions that the program cannot test, `exploratory` if the
  caller asked for an answer outside the rule, and `not-applicable` for bookkeeping. `meso thermal conductivity` takes no
  range and `migrate ledger` books transfers that the caller declared, so both say `not-checked`.
- `provenance` identifies the inputs. It equals `inputs_blake3` except that options which the verb treats as a set count in
  sorted order. So two orders of the same `--reference` options share a provenance and differ in `inputs_blake3`.
  For the `pack` verbs and `journey run` it also covers every file they read under `--root`. For `journey run` it also
  covers the date, the host class and the crate contracts, because they can change the result.
- `blockers` starts with `NoAdmissionPath{annex:fchem}`. `promote` has at most three steps, each a lab protocol or an
  owner question that the plan defines. The plan gives no number of tests for the protocols, so `cost` is `null` there.
  A model output with no known step says `NoKnownIdentifyingAction`.

Each verb's entries are constants in `src/passport.rs`. They describe the method, not the quality of one answer.

## Inputs

`inputs_blake3` covers the verb, its arguments, and the contents of the files it names. The same file gives the same
digest from another path or through `-`. `explain` counts a saved result by its contents too. `pack` verbs read the
corpus under `--root` instead, so their digest covers only the arguments. Their payload carries the seals.

A file must be a regular file of at most 16 MiB. The wrapper reads it for the digest and the command reads it again.
A file that changes between the two reads gives a digest for contents the command did not use.

## Limits

Each run enters `fchem-runtime` with the RULE 1.1 envelope. The wrapped commands do not poll for cancellation. A run past
`--budget-wall-s` finishes and is then refused with `FCHEM-WK-BUDGET`. Nothing interrupts it. The memory limit is
recorded and is not enforced.

`--seed` is recorded. No staged verb draws random numbers.

## Codes that are not in the catalogue yet

These print with `"proposed": true`:

| Code | When |
|---|---|
| `FCHEM-DATA-PACK-RULE` | a pack check failed on a rule that has no catalogued code |
| `FCHEM-GYM-JOURNEY-RED` | a journey is red and no red stage gives a refusal of its own |
| `FCHEM-IO-SCHEMA-INVALID` | the command line or an input file is malformed or cannot be read (exit 1) |
| `FCHEM-SUB-INTERNAL` | a wrapped command crashed or printed a malformed record |

## Determinism class

| Output | Class and basis |
|---|---|
| Envelope other than `budget_used` and `payload` | C0 for the same binary, arguments and files: fixed key order, no clock |
| Payload | the class of the wrapped command, stated in its own crate's contract. The `migrate` records also carry the time they were written (`ts`, `elapsed_ms`). A journey records times, its process (`ts`, `elapsed_ms`, `wall_ms`, `charged_ms`, `run`) and two digests over them: `stage_record`, and `inputs.receipt` in the last log line. |

## Verification

- `tests/staged_cli.rs` starts the built binary. It runs every documented example twice and as a table, validates every
  envelope with the published validator, replays the first session in `tests/first_session.jsonl`, and plants the
  defects listed in FW-51.09.
- `tests/parity.rs` compares payloads with the original example files, including 1,000 seeded formulas.
- `tests/compare.rs` checks `compare` against hand arithmetic and against `docs/delivery/FW-51/compare_oracle.py`, a
  brute-force search that shares no code with fchem. 2,000 seeded recipe pairs go through both. The same pairs must give
  the reverse answer when swapped, a narrower answer when a lot is shared or a range shrinks, and `equal` for a recipe
  against itself. A further 120 pairs cover index and gel with acids and exact or ranged equivalent weights, plus
  two kinds of capsule. Another 200 mixtures test when no gel point can be reported. The search rejects separate
  lots counted as one, duplicate readings and witnesses outside the declared ranges, even if their ratio is correct.
- `tests/screen.rs` and `tests/decide.rs` compare both verbs with the original Python programs, on 59 structures and
  215 questions, and plant the defects listed in FW-77.
- `tests/passport.rs` checks the passport of every documented example, and that `provenance` follows the inputs and
  not the output. The published validator must reject a passport that shows admission, calls a model output
  `Verified` or names a step that the plan does not define.
- `tests/journey.rs` repeats all four M0 runs and compares them with the transcripts that `xtask` recorded. It checks
  that a run changes no file, that each stage passport follows the stage's own record, that a journey edited to go red is
  refused with the right code, and that a baseline of another run is refused. The published validator checks the stage
  passports, and must reject one that shows admission or belongs to a stage that did not run.

The first two show that the wrapper passes inputs and records through faithfully. They say nothing about whether a model
describes a real material.
