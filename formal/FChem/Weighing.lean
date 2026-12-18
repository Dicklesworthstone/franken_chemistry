import Mathlib.Algebra.Order.Field.Basic
import Mathlib.Tactic.Linarith

/-!
# One calibration for the whole batch (`weighing-command-match`)

`docs/rigor/STATEMENTS.md` defines a weighed batch as compatible when one positive scale `s` in `S` and one offset
`o` in `O` satisfy `mᵢ - s hᵢ ≤ o ≤ mᵢ - s lᵢ` for every slot `i`. It says this is equivalent to every corrected
reading `rᵢ = (mᵢ - o) / s` lying in its own indicated range `[lᵢ, hᵢ]` at once. These theorems prove that
equivalence over ℚ. The elimination that decides compatibility, and its certificate, are FW-59.03.
-/

namespace FChem.Weighing

/-- `weighing-command-match`: for one slot with programmed mass `m`, indicated range `[l, h]`, scale `s > 0` and
offset `o`, the slot's bounds on the offset hold exactly when its corrected reading `(m - o) / s` lies in `[l, h]`. -/
theorem slot_bounds_iff_reading_in_range {m l h s o : ℚ} (hs : 0 < s) :
    (m - s * h ≤ o ∧ o ≤ m - s * l) ↔ (l ≤ (m - o) / s ∧ (m - o) / s ≤ h) := by
  rw [le_div_iff₀ hs, div_le_iff₀ hs]
  constructor <;> rintro ⟨h₁, h₂⟩ <;> constructor <;> linarith

/-- `weighing-command-match`: under one scale `s > 0` and one offset `o`, every slot's offset bounds hold exactly
when every corrected reading lies in its own range. -/
theorem batch_bounds_iff_readings_in_range {ι : Type*} (m l h : ι → ℚ) {s o : ℚ} (hs : 0 < s) :
    (∀ i, m i - s * h i ≤ o ∧ o ≤ m i - s * l i) ↔
      ∀ i, l i ≤ (m i - o) / s ∧ (m i - o) / s ≤ h i :=
  forall_congr' fun _ => slot_bounds_iff_reading_in_range hs

/-- `weighing-command-match`: for scale ranges `S` of positive scales, the statement's definition of compatibility
(some `s ∈ S` and `o ∈ O` satisfy every slot's bounds) is equivalent to its restatement (some `s ∈ S` and `o ∈ O`
place every corrected reading in its range). -/
theorem compatible_iff_joint_readings {ι : Type*} (m l h : ι → ℚ) (S O : Set ℚ) (hS : ∀ s ∈ S, 0 < s) :
    (∃ s ∈ S, ∃ o ∈ O, ∀ i, m i - s * h i ≤ o ∧ o ≤ m i - s * l i) ↔
      ∃ s ∈ S, ∃ o ∈ O, ∀ i, l i ≤ (m i - o) / s ∧ (m i - o) / s ≤ h i := by
  constructor
  · rintro ⟨s, hs, o, ho, H⟩
    exact ⟨s, hs, o, ho, (batch_bounds_iff_readings_in_range m l h (hS s hs)).1 H⟩
  · rintro ⟨s, hs, o, ho, H⟩
    exact ⟨s, hs, o, ho, (batch_bounds_iff_readings_in_range m l h (hS s hs)).2 H⟩

end FChem.Weighing
