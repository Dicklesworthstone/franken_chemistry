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

## Inputs

`inputs_blake3` covers the verb, its arguments, and the contents of the files it names. The same file gives the same
digest from another path or through `-`. `pack` verbs read the corpus under `--root` instead, so their digest covers only
the arguments. Their payload carries the seals.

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
| `FCHEM-IO-SCHEMA-INVALID` | the command line or an input file is malformed or cannot be read (exit 1) |
| `FCHEM-SUB-INTERNAL` | a wrapped command crashed or printed a malformed record |

## Determinism class

| Output | Class and basis |
|---|---|
| Envelope other than `budget_used` and `payload` | C0 for the same binary, arguments and files: fixed key order, no clock |
| Payload | the class of the wrapped command, stated in its own crate's contract. The `migrate` records also carry the time they were written (`ts`, `elapsed_ms`). |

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

The first two show that the wrapper passes inputs and records through faithfully. They say nothing about whether a model
describes a real material.
