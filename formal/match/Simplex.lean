import FChem.Simplex
import Lean.Data.Json

/-!
# f20lj: the Lean model of `derive_simplex` against Rust, record by record

`lake env lean --run match/Simplex.lean DUMP` reads the `FW59S {json}` lines that the Rust test
`fw59_simplex_dump_amounts_and_rust_fractions` prints (`crates/fchem-formulation/tests/formulation.rs`). Each line
holds nonnegative amounts in slot order and Rust's answer: its total and fractions, or `refused`. The script runs
`FChem.Simplex.fractions`, the definition the FW-59.05 theorems are about. A zero total, where the model's
`fractions_sum_one` has no premise, must be refused. Any other total must give the same total and the same fraction,
slot by slot. It counts the records that differ.
-/

open Lean

namespace FChem.MatchSimplex

/-- `n` or `n/d`, as Rust's `Rational` prints it. -/
def parseQ (s : String) : Option ℚ :=
  match s.splitOn "/" with
  | [n] => n.toInt?.map fun z => (z : ℚ)
  | [n, d] => do
    let z ← n.toInt?
    let k ← d.toNat?
    if k = 0 then none else some ((z : ℚ) / (k : ℚ))
  | _ => none

/-- The model's answer, in the text form of the Rust test. -/
def answer (ms : List ℚ) : String :=
  if ms.sum = 0 then "refused"
  else s!"total={ms.sum} fractions={",".intercalate ((FChem.Simplex.fractions ms).map toString)}"

end FChem.MatchSimplex

open FChem.MatchSimplex in
def main (args : List String) : IO UInt32 := do
  let some path := args.head? | IO.eprintln "usage: lean --run match/Simplex.lean DUMP"; return 2
  let mut expected : Option Nat := none
  let mut seed : Option Nat := none
  let mut records := 0
  let mut mismatches := 0
  let mut shown := 0
  let mut refused := 0
  for raw in ← IO.FS.lines path do
    let some body := raw.dropPrefix? "FW59S " | continue
    let j ← IO.ofExcept (Json.parse body.toString)
    if let .ok n := j.getObjValAs? Nat "cases" then
      expected := some n
      seed := (j.getObjValAs? Nat "seed").toOption
      continue
    let strs ← IO.ofExcept (j.getObjValAs? (Array String) "amounts")
    let some ms := strs.toList.mapM parseQ | throw (IO.userError s!"not a rational in {body}")
    let rust ← IO.ofExcept (j.getObjValAs? String "rust")
    let lean := answer ms
    records := records + 1
    if lean = "refused" then refused := refused + 1
    if lean ≠ rust then
      mismatches := mismatches + 1
      if shown < 5 then
        shown := shown + 1
        IO.println s!"MISMATCH {body}\n  lean {lean}"
  let pass := mismatches = 0 ∧ expected == some records ∧ records > 0
  IO.println (s!"match-vs-rust: {if pass then "PASS" else "FAIL"} records={records} " ++
    s!"expected={expected.getD 0} seed={seed.getD 0} closed={records - refused} refused={refused} " ++
    s!"mismatches={mismatches}")
  return if pass then 0 else 1
