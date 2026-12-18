import FChem.WeighingElim

/-!
# The coating example of `weighing-command-match` (FW-59.04)

This is the batch record `crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml`, bound to its
recipe. Each slot is listed in name order, with its exact programmed mass as the compiled recipe gives it (the
engine's `weighed` answer, `slots[].programmed_g`) and its indicated interval in grams. The calibration box is
scale `[0.99, 1.01]` and offset `[-0.01, 0.01]` g. Only the water indication varies.

At 0.060 g the batch is compatible. At 0.061 g each slot alone has a calibration in the box, but no calibration
serves them all. So "every mass is individually possible" does not imply "the batch is jointly possible". The kernel
checks the verdicts by evaluation (`decide +kernel`, which adds no axiom), and the theorems of
`FChem.WeighingElim` turn them into statements about `Feasible`.
-/

namespace FChem.WeighingSite

open FChem.WeighingElim

/-- `weighing-command-match`: the coating record with water indicated at `water` grams. -/
def coating (water : ℚ) : Record where
  slots := [⟨1 / 20, 1 / 20, 1 / 20⟩, ⟨87151535349 / 2098471270, 207 / 5, 208 / 5⟩, ⟨70, 699 / 10, 701 / 10⟩,
    ⟨40, 399 / 10, 401 / 10⟩, ⟨10, 99 / 10, 101 / 10⟩, ⟨3 / 50, water, water⟩]
  sLo := 99 / 100
  sHi := 101 / 100
  oLo := -1 / 100
  oHi := 1 / 100

/-- `weighing-command-match`: whether a verdict is compatible. -/
def _root_.FChem.WeighingElim.Verdict.isCompatible : Verdict → Bool
  | .compatible .. => true
  | .incompatible _ => false

/-- `weighing-command-match`: at 0.060 g the match is the scale interval `[1, 1]` with offset 0. -/
theorem coating_060_verdict : matchCommand (coating (60 / 1000)) = .compatible 1 1 0 := by decide +kernel

/-- `weighing-command-match`: at 0.061 g the floor 0.99 from the calibration crosses the ceiling 10/11 from the
catalyst's lower line and the water's upper line. -/
theorem coating_061_verdict :
    matchCommand (coating (61 / 1000)) =
      .incompatible (.crossing (.calibration (99 / 100)) (.pair ⟨1 / 20, 1 / 20⟩ ⟨3 / 50, 61 / 1000⟩ (10 / 11))) := by
  decide +kernel

/-- `weighing-command-match`: at 0.061 g each slot alone has a calibration in the box. -/
theorem coating_061_each_slot_possible :
    ∀ x ∈ (coating (61 / 1000)).slots, ∃ s o, Feasible { coating (61 / 1000) with slots := [x] } s o := by
  have h : ∀ x ∈ (coating (61 / 1000)).slots,
      (matchCommand { coating (61 / 1000) with slots := [x] }).isCompatible = true := by
    decide +kernel
  intro x hx
  have hc := h x hx
  cases hv : matchCommand { coating (61 / 1000) with slots := [x] } with
  | compatible lo hi o => exact ⟨lo, o, matchCommand_sound hv⟩
  | incompatible c => rw [hv] at hc; cases hc

/-- `weighing-command-match`, the headline: changing the water indication from 0.060 g to 0.061 g leaves six
individually possible masses but no common calibration. -/
theorem coating_water_headline :
    (∃ s o, Feasible (coating (60 / 1000)) s o) ∧ (coating (61 / 1000)).slots.length = 6 ∧
      (∀ x ∈ (coating (61 / 1000)).slots, ∃ s o, Feasible { coating (61 / 1000) with slots := [x] } s o) ∧
      ¬ ∃ s o, Feasible (coating (61 / 1000)) s o :=
  ⟨⟨1, 0, matchCommand_sound coating_060_verdict⟩, rfl, coating_061_each_slot_possible,
    matchCommand_complete coating_061_verdict⟩

/-- `weighing-command-match`, the failed inference: "if every mass separately lies in its corrected interval, the
command must be jointly possible" is false. -/
theorem each_possible_does_not_imply_jointly_possible :
    ¬ ∀ r : Record, (∀ x ∈ r.slots, ∃ s o, Feasible { r with slots := [x] } s o) → ∃ s o, Feasible r s o :=
  fun h => matchCommand_complete coating_061_verdict (h _ coating_061_each_slot_possible)

end FChem.WeighingSite
