import FChem.Order
import Lean.Data.Json

/-!
# f20lj: the Lean model of `disjoint_order` against Rust, record by record

`lake env lean --run match/Order.lean DUMP` reads the `FW59O {json}` lines that the Rust test
`fw59_order_dump_bounds_and_rust_verdicts` prints (`crates/fchem-claim/src/permission/implication/tests.rs`). Each
line holds two intervals as the binary64 bit patterns of their bounds, and the side Rust ranks higher. The script
reads each bit pattern exactly as a rational, runs `FChem.Order.disjointOrder`, the definition the FW-59.05 theorems
are about, and counts the records where the two disagree.

So the comparison also tests the model's premise that Rust's `<` on finite binary64 bounds is the exact order of
their rationals, including at signed zeros, subnormals and adjacent values.
-/

open Lean FChem.Interval FChem.Order

namespace FChem.MatchOrder

/-- The exact value of a finite binary64 bit pattern; `none` for an infinity or a NaN. -/
def ofBits (b : Nat) : Option ℚ :=
  let e := (b / 2 ^ 52) % 2048
  let f := b % 2 ^ 52
  let s : ℚ := if b / 2 ^ 63 % 2 = 1 then -1 else 1
  let m : Nat := if e = 0 then f else 2 ^ 52 + f
  let shift : Nat := if e = 0 then 1 else e
  if b ≥ 2 ^ 64 ∨ e = 2047 then none
  else some (s * (m : ℚ) * (2 : ℚ) ^ shift / (2 : ℚ) ^ 1075)

/-- One interval from its two bit patterns, written in decimal. -/
def interval (j : Json) (key : String) : Except String QI := do
  let bs ← j.getObjValAs? (Array String) key
  if bs.size ≠ 2 then throw s!"{key} needs two bounds"
  let q := fun (s : String) => match s.toNat?.bind ofBits with
    | some v => Except.ok v
    | none => Except.error s!"not a finite binary64 bit pattern: {s}"
  return ⟨← q bs[0]!, ← q bs[1]!⟩

def render : Option Higher → String
  | some .a => "a"
  | some .b => "b"
  | none => "none"

end FChem.MatchOrder

open FChem.MatchOrder in
def main (args : List String) : IO UInt32 := do
  let some path := args.head? | IO.eprintln "usage: lean --run match/Order.lean DUMP"; return 2
  let mut expected : Option Nat := none
  let mut seed : Option Nat := none
  let mut records := 0
  let mut mismatches := 0
  let mut shown := 0
  let mut kinds : Std.HashMap String Nat := {}
  for raw in ← IO.FS.lines path do
    let some body := raw.dropPrefix? "FW59O " | continue
    let j ← IO.ofExcept (Json.parse body.toString)
    if let .ok n := j.getObjValAs? Nat "cases" then
      expected := some n
      seed := (j.getObjValAs? Nat "seed").toOption
      continue
    let lean := render (disjointOrder (← IO.ofExcept (interval j "a")) (← IO.ofExcept (interval j "b")))
    let rust ← IO.ofExcept (j.getObjValAs? String "rust")
    records := records + 1
    kinds := kinds.insert lean (kinds.getD lean 0 + 1)
    if lean ≠ rust then
      mismatches := mismatches + 1
      if shown < 5 then
        shown := shown + 1
        IO.println s!"MISMATCH {body}\n  lean {lean}"
  let pass := mismatches = 0 ∧ expected == some records ∧ records > 0
  IO.println (s!"match-vs-rust: {if pass then "PASS" else "FAIL"} records={records} " ++
    s!"expected={expected.getD 0} seed={seed.getD 0} a={kinds.getD "a" 0} b={kinds.getD "b" 0} " ++
    s!"none={kinds.getD "none" 0} mismatches={mismatches}")
  return if pass then 0 else 1
