-- FW-59.01 planted file: `sorryAx` applied directly, with no `sorry` or `admit` token. The token scan cannot see it,
-- so only the axiom audit can reject it.

/-- `weighing-command-match`: planted. A false statement proved by applying `sorryAx` directly. -/
theorem FChem.Planted.hidden_sorry : (1 : ℚ) < 0 :=
  sorryAx _ false
