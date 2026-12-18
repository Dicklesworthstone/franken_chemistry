import Lake
open Lake DSL

-- FW-59: Lean 4 proofs for the arithmetic the claims rest on. Toolchain in `lean-toolchain`; mathlib pinned to its
-- v4.36.0 tag by commit here and in `lake-manifest.json`. `formal/check.sh` is the gate: no `sorry`, `admit` or
-- declared axiom, and every theorem's axioms limited to propext, Classical.choice and Quot.sound.

require mathlib from git
  "https://github.com/leanprover-community/mathlib4.git" @ "fc4f59e577feb1a4956671bc04ac18aaaf8cd842"

package fchem_formal where
  leanOptions := #[
    ⟨`autoImplicit, false⟩,
    ⟨`relaxedAutoImplicit, false⟩
  ]

/-- The theorems. Every declaration here is audited by `formal/check.sh`. -/
@[default_target]
lean_lib FChem

/-- The audit command the gate runs over `FChem` (and over planted files). Not itself audited. -/
lean_lib FChemCheck
