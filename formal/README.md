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

- `FChem/`: the theorems. Each docstring names its statement id from `docs/rigor/STATEMENTS.md` (FW-56.01).
  - `Weighing.lean`: the two forms of `weighing-command-match` are equivalent: offset bounds per slot, and
    readings in range.
  - `WeighingElim.lean` (FW-59.03): `match_command` and `check_conflict` modelled over ℚ. A compatible verdict is
    feasible, and its scale interval is exactly the feasible set. An incompatible verdict is infeasible. Any
    conflict the checker accepts is infeasible from its cited constraints alone. Every infeasible record gets an
    accepted certificate citing at most two pairs.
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
