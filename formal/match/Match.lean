import FChem.WeighingElim
import Lean.Data.Json

/-!
# FW-59.04: the Lean model of `match_command` against Rust, record by record

`lake env lean --run match/Match.lean DUMP` reads the `FW59 {json}` lines that the Rust test
`fw59_04_dump_records_and_rust_verdicts` prints (`crates/fchem-formulation/tests/weighed_feed/command.rs`). Each
line is one record, from FW-57.02's draws or from the grid of tied scales and parallel lines, with its slots in
the feed's name order, and Rust's verdict as text. The script runs
`FChem.WeighingElim.matchCommand`, the definition the FW-59.03 theorems are about, on the same record and prints its
verdict in the same form. That covers the scale interval, the witness offset and readings, and every cited line
with its slot. It counts the lines that differ.

A cited line is named by its position in `lowerLines` or `upperLines`: the first is the calibration's, the rest
follow the slots. Two lines with equal values would make the name ambiguous, and an ambiguous name counts as a
mismatch.
-/

open Lean FChem.WeighingElim

namespace FChem.Match

/-- `n` or `n/d`, as Rust's `Rational` prints it. -/
def parseQ (s : String) : Option ℚ :=
  match s.splitOn "/" with
  | [n] => n.toInt?.map fun z => (z : ℚ)
  | [n, d] => do
    let z ← n.toInt?
    let k ← d.toNat?
    if k = 0 then none else some ((z : ℚ) / (k : ℚ))
  | _ => none

/-- The slot a cited line belongs to: index 0 is the calibration's line, index `k` is slot `k - 1`. -/
def lineName (lines : List Line) (names : List String) (L : Line) : String :=
  match (lines.filter (· == L)).length, lines.findIdx? (· == L) with
  | 1, some 0 => "calibration"
  | 1, some k => names.getD (k - 1) "?"
  | _, _ => "ambiguous"

/-- One rendered verdict, in the text form of the Rust test's `verdict_text`. -/
def verdictText (r : Record) (names : List String) : Verdict → String
  | .compatible lo hi o =>
    let readings := (names.zip r.slots).map fun (n, x) => s!"{n}:{(x.m - o) / lo}"
    s!"compatible scale=[{lo},{hi}] offset={o} readings={",".intercalate readings}"
  | .incompatible c =>
    let low := fun (L : Line) => s!"{lineName (lowerLines r) names L}:{L.mass}:{L.reading}"
    let up := fun (U : Line) => s!"{lineName (upperLines r) names U}:{U.mass}:{U.reading}"
    let bound : Bound → String
      | .calibration s => s!"calibration:{s}"
      | .pair L U s => s!"pair({low L},{up U}):{s}"
    match c with
    | .parallel L U => s!"parallel lower={low L} upper={up U}"
    | .crossing f g => s!"crossing floor={bound f} ceiling={bound g}"

/-- The record and slot names of one dump line, and Rust's verdict text. -/
def parseLine (j : Json) : Except String (Record × List String × String) := do
  let q := fun (s : String) => match parseQ s with
    | some v => Except.ok v
    | none => Except.error s!"not a rational: {s}"
  let scale ← j.getObjValAs? (Array String) "scale"
  let offset ← j.getObjValAs? (Array String) "offset"
  let slots ← j.getObjValAs? (Array (Array String)) "slots"
  let rust ← j.getObjValAs? String "rust"
  if scale.size ≠ 2 ∨ offset.size ≠ 2 then throw "scale and offset need two endpoints"
  let mut parsed : List Slot := []
  let mut names : List String := []
  for s in slots do
    if s.size ≠ 4 then throw "a slot needs name, mass, lo and hi"
    parsed := parsed ++ [⟨← q s[1]!, ← q s[2]!, ← q s[3]!⟩]
    names := names ++ [s[0]!]
  return (⟨parsed, ← q scale[0]!, ← q scale[1]!, ← q offset[0]!, ← q offset[1]!⟩, names, rust)

end FChem.Match

open FChem.Match in
def main (args : List String) : IO UInt32 := do
  let some path := args.head? | IO.eprintln "usage: lean --run match/Match.lean DUMP"; return 2
  let mut expected : Option Nat := none
  let mut seed : Option Nat := none
  let mut records := 0
  let mut mismatches := 0
  let mut shown := 0
  let mut kinds : Std.HashMap String Nat := {}
  for raw in ← IO.FS.lines path do
    let some body := raw.dropPrefix? "FW59 " | continue
    let j ← IO.ofExcept (Json.parse body.toString)
    if let .ok n := j.getObjValAs? Nat "cases" then
      expected := some n
      seed := (j.getObjValAs? Nat "seed").toOption
      continue
    let (r, names, rust) ← IO.ofExcept (parseLine j)
    let verdict := matchCommand r
    let lean := verdictText r names verdict
    records := records + 1
    let kind := (lean.splitOn " ").headD "?"
    kinds := kinds.insert kind (kinds.getD kind 0 + 1)
    if lean ≠ rust then
      mismatches := mismatches + 1
      if shown < 5 then
        shown := shown + 1
        IO.println s!"MISMATCH {body}\n  lean {lean}"
  let complete := expected == some records
  let pass := mismatches = 0 ∧ complete ∧ records > 0
  IO.println (s!"match-vs-rust: {if pass then "PASS" else "FAIL"} records={records} " ++
    s!"expected={expected.getD 0} seed={seed.getD 0} compatible={kinds.getD "compatible" 0} " ++
    s!"parallel={kinds.getD "parallel" 0} crossing={kinds.getD "crossing" 0} mismatches={mismatches}")
  return if pass then 0 else 1
