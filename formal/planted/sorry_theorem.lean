-- FW-59.01 planted file: a theorem closed with `sorry`. Both the token scan and the axiom audit must reject it.

/-- `weighing-command-match`: planted. A false statement closed with `sorry`. -/
theorem FChem.Planted.sorry_theorem : (1 : ℚ) < 0 := by
  sorry
