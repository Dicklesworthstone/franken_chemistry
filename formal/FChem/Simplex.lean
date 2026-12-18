import Mathlib.Algebra.Order.Field.Basic
import Mathlib.Algebra.Order.BigOperators.Group.List
import Mathlib.Algebra.Order.Field.Rat

/-!
# Exact simplex closure (`composition-closure`, G-DATA-90, FW-59.05)

`derive_simplex` (`crates/fchem-formulation/src/simplex.rs`) sums the commanded amounts. It refuses a zero total,
divides each amount by the total, and hands the fractions to `ExactSimplex::from_validated_amounts`, which requires
a sum of exactly one. Here the amounts are a list over ℚ, in the slot order of Rust's `BTreeMap`.

The theorems show three things:
- the closure check cannot refuse;
- each fraction of nonnegative amounts lies in `[0, 1]`;
- G-DATA-90's balance-scale relation holds: scaling every amount by a common nonzero factor leaves every fraction
  unchanged. That relation was tested and is now proved.

Overflow refusals of the `i128` arithmetic are outside the model.
-/

namespace FChem.Simplex

/-- `composition-closure`: `derive_simplex`'s fractions, each amount over the total. -/
def fractions (ms : List ℚ) : List ℚ := ms.map (· / ms.sum)

/-- `composition-closure`: dividing every term by `S` divides the sum by `S`. -/
theorem sum_map_div (ms : List ℚ) (S : ℚ) : (ms.map (· / S)).sum = ms.sum / S := by
  induction ms with
  | nil => rw [List.map_nil, List.sum_nil, zero_div]
  | cons m ms ih => rw [List.map_cons, List.sum_cons, ih, List.sum_cons, add_div]

/-- `composition-closure`: multiplying every term by `c` multiplies the sum by `c`. -/
theorem sum_map_mul (ms : List ℚ) (c : ℚ) : (ms.map (c * ·)).sum = c * ms.sum := by
  induction ms with
  | nil => rw [List.map_nil, List.sum_nil, mul_zero]
  | cons m ms ih => rw [List.map_cons, List.sum_cons, ih, List.sum_cons, mul_add]

/-- `composition-closure` (G-DATA-90): with a nonzero total, the fractions sum to exactly one, so
`from_validated_amounts` accepts every simplex `derive_simplex` builds. -/
theorem fractions_sum_one {ms : List ℚ} (h : ms.sum ≠ 0) : (fractions ms).sum = 1 := by
  rw [fractions, sum_map_div, div_self h]

/-- `composition-closure` (G-DATA-90): each fraction of nonnegative amounts with a positive total lies in `[0, 1]`.
That includes zero slots, whose fraction is 0. -/
theorem fraction_mem_unit {ms : List ℚ} (h0 : ∀ m ∈ ms, 0 ≤ m) (hS : 0 < ms.sum) {x : ℚ}
    (hx : x ∈ fractions ms) : 0 ≤ x ∧ x ≤ 1 := by
  obtain ⟨m, hm, rfl⟩ := List.mem_map.1 hx
  exact ⟨div_nonneg (h0 m hm) hS.le, (div_le_one hS).2 (List.single_le_sum h0 m hm)⟩

/-- `composition-closure` (G-DATA-90, the balance-scale relation): scaling every amount by a common factor `c ≠ 0`,
in particular any `c > 0`, leaves every fraction unchanged. -/
theorem fractions_scale {ms : List ℚ} {c : ℚ} (hc : c ≠ 0) : fractions (ms.map (c * ·)) = fractions ms := by
  unfold fractions
  rw [sum_map_mul, List.map_map]
  apply List.map_congr_left
  intro m _
  simp only [Function.comp_apply]
  exact mul_div_mul_left m ms.sum hc

end FChem.Simplex
