# formal/: Lean 4 proofs for the arithmetic the claims rest on (FW-59)

Lean `v4.36.0` (`lean-toolchain`) and mathlib at its `v4.36.0` tag, pinned by commit in `lakefile.lean` and
`lake-manifest.json`.

```sh
cd formal
lake exe cache get          # mathlib's prebuilt oleans; about 7 GB under .lake
lake build FChem FChemCheck
./check.sh                  # the gate; exit 0 only when every layer passes
python3 -IB test_check.py   # the gate passes the library and fails every planted file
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
  - `Interval.lean` (FW-59.02): `RationalInterval`'s add, sub and mul, with their point shortcuts, and the exact
    half of `enclosure_sum` and `scale_by_molar_mass_constant`. Each operation preserves membership. Addition
    and scaling by a natural count are tight. For weights in their intervals and μ in the `M_u` interval,
    `(Σ nₑwₑ)·μ` lies in the exact result, which is `[Σ nₑloₑ·mlo, Σ nₑhiₑ·mhi]` for nonnegative inputs.
  - `MolarMassSite.lean` (FW-59.02): the model computes exactly K-VER's endpoints for the admission figure's five
    formulas. The kernel checks this by evaluation (`decide +kernel`, which adds no axiom). One endpoint off by
    one in its last digit is shown to differ.
  - `Order.lean` (FW-59.05, `IR-2`): `disjoint_order` over ℚ. A granted order holds for every pair of members.
    Every order that holds for every pair is granted. Overlapping intervals hold a pair in each order.
  - `Simplex.lean` (FW-59.05, `composition-closure`, G-DATA-90): `derive_simplex`'s fractions sum to exactly
    one and lie in `[0, 1]`, and scaling every amount by a common nonzero factor leaves them unchanged.
- `FChemCheck/Audit.lean`: `#fchem_audit`, which prints every theorem's axioms and fails on a declared axiom or
  any axiom beyond `propext`, `Classical.choice` and `Quot.sound` (`sorry` and `admit` become `sorryAx`).
- `check.py` (`check.sh`): a token scan of the sources, the audit, and the statement-id rule. `--planted FILE`
  adds a declaration-only file; `--log FILE` appends a §56.0 row.
- `planted/`: one file per failure the gate must catch. `hidden_sorry.lean` calls `sorryAx` without the `sorry`
  token, so only the audit sees it.
- `OPEN_GAPS.md`: any temporary `sorry`, with its bead.

The files are plain Lean files, not `module`s, so lake warns on each mathlib import. The audit collects axioms by
reading the proofs of imported theorems, and it has been shown to work (by the planted files) only on plain files.
Check the planted files again before converting anything to a module.

A green gate shows the proofs are complete and use only the standard axioms. It does not show that a theorem says
what its statement means. That needs review, and the comparison with the Rust code on the same inputs.
