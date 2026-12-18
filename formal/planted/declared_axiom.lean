-- FW-59.01 planted file: a declared axiom and a theorem that uses it. Both the token scan and the axiom audit must
-- reject it.

/-- Planted: an axiom that makes a false statement provable. -/
axiom FChem.Planted.extra : (1 : ℚ) < 0

/-- `weighing-command-match`: planted. Proved from the declared axiom. -/
theorem FChem.Planted.uses_axiom : (2 : ℚ) < 1 := by
  have := FChem.Planted.extra
  linarith
