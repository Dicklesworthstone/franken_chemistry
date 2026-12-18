# formal/: Lean 4 proofs for the arithmetic the claims rest on (FW-59)

Lean `v4.36.0` (`lean-toolchain`) and mathlib at its `v4.36.0` tag, pinned by commit in `lakefile.lean` and
`lake-manifest.json`.

```sh
cd formal
lake exe cache get          # mathlib's prebuilt oleans; about 7 GB under .lake
lake build FChem FChemCheck
./check.sh                  # the gate; exit 0 only when every layer passes
python3 -IB test_check.py   # the gate passes the library and fails every planted file
./check.sh --source         # kernel check from source with cached mathlib, no Lake build
python3 -IB test_check.py --source   # same positive and planted cases through the source check
```

- `FChem/`: the theorems. Each docstring names its statement id from `docs/rigor/STATEMENTS.md` (FW-56.01),
  or a rule the plan defines in a table row, such as `IR-2`. `registries/claim_statements.toml` links
  statements back to their theorems (`lean = [...]`), and `planning/tools/check_statements.py` checks the
  links resolve.
  - `Weighing.lean`: the two forms of `weighing-command-match` are equivalent: offset bounds per slot, and
    readings in range.
  - `WeighingElim.lean` (FW-59.03): `match_command` and `check_conflict` modelled over ℚ. A compatible verdict is
    feasible, and its scale interval is exactly the feasible set. An incompatible verdict is infeasible. Any
    conflict the checker accepts is infeasible from its cited constraints alone. Every infeasible record gets an
    accepted certificate citing at most two pairs.
  - `WeighingSite.lean` (FW-59.04): the coating example. At 0.060 g of water the batch is compatible; at
    0.061 g each slot alone has a calibration but the batch has none, so the failed inference fails.
  - `Interval.lean` (FW-59.02): `RationalInterval`'s add, sub and mul, with their point shortcuts, and the exact
    half of `enclosure_sum` and `scale_by_molar_mass_constant`. Each operation preserves membership. Addition
    and scaling by a natural count are tight. For weights in their intervals and μ in the `M_u` interval,
    `(Σ nₑwₑ)·μ` lies in the exact result, which is `[Σ nₑloₑ·mlo, Σ nₑhiₑ·mhi]` for nonnegative inputs.
    Weights are one per term, by position, and only present elements need one. Both endpoints are
    attained, so no single point stands for the enclosure.
  - `MolarMassSite.lean` (FW-59.02): the model computes exactly K-VER's endpoints for the admission figure's five
    formulas. The kernel checks this by evaluation (`decide +kernel`, which adds no axiom). One endpoint off by
    one in its last digit is shown to differ.
  - `Binary64.lean` models the finite bit patterns as exact rationals, including subnormals and signed zeros.
    Every endpoint with an i128 numerator and positive denominator has a finite value on either side.
    Rounding down and up gives the tightest enclosing pair. The proof covers the entire exact interval in
    either unit. Every pair passing the final exact comparison includes that tight pair. For water, moving
    either tight bound one step inward fails. The Rust conversion loops and fs-ivl operations remain separate
    implementation checks.
  - `Order.lean` (FW-59.05, `IR-2`): `disjoint_order` over ℚ. A granted order holds for every pair of members.
    Every order that holds for every pair is granted. Overlapping intervals hold a pair in each order.
  - `Simplex.lean` (FW-59.05, `composition-closure`, G-DATA-90): `derive_simplex`'s fractions sum to exactly
    one and lie in `[0, 1]`, and scaling every amount by a common nonzero factor leaves them unchanged.
- `FChemCheck/Audit.lean`: `#fchem_audit`, which prints every theorem's axioms and fails on a declared axiom or
  any axiom beyond `propext`, `Classical.choice` and `Quot.sound` (`sorry` and `admit` become `sorryAx`).
- `check.py` (`check.sh`): a token scan of the sources, the audit, and the statement-id rule. `--planted FILE`
  adds a declaration-only file; `--log FILE` appends a §56.0 row.
  `--source` reads both libraries in import order, including the audit command, and runs Lean on their
  combined source. It checks the same proof and axiom obligations without using project oleans.
  Only the default mode also tests the build and each module's import boundaries.
- `planted/`: one file per failure the gate must catch. `hidden_sorry.lean` calls `sorryAx` without the `sorry`
  token, so only the audit sees it.
- `OPEN_GAPS.md`: any temporary `sorry`, with its bead.

The files are plain Lean files, not `module`s, so lake warns on each mathlib import. The audit collects axioms by
reading the proofs of imported theorems, and it has been shown to work (by the planted files) only on plain files.
Check the planted files again before converting anything to a module.

A green gate shows the proofs are complete and use only the standard axioms. It does not show that a theorem says
what its statement means, or that the Rust computes what the model computes. Two checks cover those:

- **Statements (FW-59.04).** `python3 -IB review_packet.py OUT.md` writes the blind-review packet. It holds the
  statements with every proof and comment removed, plus the entries they should match. A second agent audits the
  packet. Its findings and their dispositions are in `docs/rigor/formal/REVIEW.md`.
- **Rust against the model (FW-59.04).**
  1. `rch exec --job --require-remote -- sh formal/match_remote.sh` runs the weighed_feed suite on an rch worker.
     It then prints the Rust verdicts for 40,000 records: FW-57.02's draws, and a grid that forces tied scales and
     parallel lines. It also prints 8,000 records for each of four planted mutations of `match_command`.
  2. Locally, `python3 -IB formal/match_vs_rust.py DUMP` runs `match/Match.lean`, the Lean `matchCommand`
     through `lake env lean --run`, on every record. It compares the verdicts as text, so a difference in any
     exact rational or in the cited lines counts.
  3. An honest dump must match exactly. Each mutant's dump must differ (`--planted NAME`).
- **Ordering rule and simplex closure (f20lj).** These use the same harness.
  - `rch exec --job --require-remote -- sh formal/closure_remote.sh` prints Rust's verdicts, plus two planted
    mutations of each function:
    - `disjoint_order` on 30,000 generated pairs of finite binary64 intervals, given as bit patterns: tied halves
      with both signed zeros, bounds within two ulps of each other, and arbitrary finite bit patterns;
    - `ExactSimplex::from_masses` on 20,000 generated amount lists, including zero totals and up to 64 slots.
  - Locally, `match_vs_rust.py --model order` runs `match/Order.lean` on the intervals. It reads each bit pattern
    exactly as a rational, so the comparison also tests the model's premise that Rust's `<` is the exact order.
  - `--model simplex` runs `match/Simplex.lean`. A zero total must be refused; any other total must give the same
    total and fractions.
- **Molar mass (FW-59.02).** `bun formal/site_endpoints.ts` compares K-VER's endpoints for the admission figure's
  formulas with `MolarMassSite`. Add `--binary64` to check both g/mol and kg/mol with the Lean toolchain and cached
  mathlib. Lean receives the actual bit patterns of both admitted endpoints. It checks the exact unit conversion,
  containment, and loss of coverage when either endpoint is replaced with the opposite one. The five formulas give
  ten pairs and twenty inward controls. The unknown element must be refused in each unit. This replay tests the
  reported pairs and leaves intermediate Rust operations outside the proof. Use `--wasm FILE` to select an engine.
  Log entries identify external files by basename under `outside-repo/` and by BLAKE3 digest.
