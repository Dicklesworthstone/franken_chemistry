import Lean

/-!
# The FW-59 axiom audit

`#fchem_audit` covers every declaration made in a module under `FChem` or in the file being elaborated. It prints
`AXIOMS <name> [...]` and `DOC <name> <docstring>` for each such theorem, then `THEOREMS <n>`, then a `BAD <finding>`
line per finding. It fails when a
covered declaration is itself an axiom, or depends on an axiom other than `propext`, `Classical.choice` and
`Quot.sound`. `sorry` and `admit` elaborate to `sorryAx`, so they fail here even when no source token shows them.
`formal/check.py` runs this command and applies the docstring rule.
-/

open Lean Elab Command

namespace FChemCheck

/-- The axioms a theorem may use. -/
def allowedAxioms : List Name := [``propext, ``Classical.choice, ``Quot.sound]

/-- Declared in the file being elaborated, or in a module under `FChem`. -/
def inScope (env : Environment) (name : Name) : Bool :=
  match env.getModuleIdxFor? name with
  | none => true
  | some idx =>
    match env.header.moduleNames[idx.toNat]? with
    | some mod => (`FChem).isPrefixOf mod
    | none => false

/-- Written by Lean, not by hand: a constructor's `inj`, `injEq` and `sizeOf_spec`, and reserved names such as
`eq_def`. None can carry a docstring, so they are not counted as theorems. Their axioms are still audited. -/
def generated (env : Environment) (name : Name) : Bool :=
  isReservedName env name ||
    match name with
    | .str parent s =>
      (s == "inj" || s == "injEq" || s == "sizeOf_spec") &&
        match env.find? parent with
        | some (.ctorInfo _) => true
        | _ => false
    | _ => false

elab "#fchem_audit" : command => do
  let env ← getEnv
  let mut theorems := 0
  let mut bad : Array String := #[]
  for (name, info) in env.constants.toList do
    unless inScope env name do continue
    if let .axiomInfo _ := info then
      bad := bad.push s!"{name} is a declared axiom"
    let axioms ← collectAxioms name
    let extra := axioms.filter (fun a => !allowedAxioms.contains a)
    unless extra.isEmpty do
      bad := bad.push s!"{name} depends on {extra.toList}"
    if let .thmInfo _ := info then
      unless name.isInternalDetail || generated env name do
        theorems := theorems + 1
        let doc ← findDocString? env name
        let text := (doc.getD "").replace "\n" " "
        IO.println s!"AXIOMS {name} {axioms.toList}"
        IO.println s!"DOC {name} {text}"
  IO.println s!"THEOREMS {theorems}"
  for b in bad do
    IO.println s!"BAD {b}"
  unless bad.isEmpty do
    throwError m!"fchem audit: {bad.size} findings"

end FChemCheck
