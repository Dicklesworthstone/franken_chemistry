import Mathlib.Algebra.BigOperators.Group.Finset.Basic
import Mathlib.Algebra.BigOperators.Ring.Finset
import Mathlib.Algebra.Order.BigOperators.Group.Finset
import Mathlib.Algebra.Order.Field.Basic
import Mathlib.Data.Rat.Defs
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.Ring

/-!
# Exact rational Farkas duality certificate verifier over ℚ

Models the zero-solver linear-feasibility and Farkas impossibility verifier in
`crates/fchem-admit/src/enclosure.rs` and `crates/fchem-formulation/src/simplex/feasibility.rs`
under `composition-closure` (`docs/rigor/STATEMENTS.md`), `GOAL-43`, and `NS-41`.

What the model establishes:
- `checkSimplexFeasible_sound`: an accepted primal simplex witness satisfies nonnegativity,
  unit-sum closure (`∑ x_j = 1`), and every declared linear inequality `A x ≤ b`.
- `checkFarkas_sound`: an accepted dual Farkas certificate (`y ≥ 0`, `yᵀ A = 0`, `yᵀ b < 0`)
  proves that NO rational vector `x ∈ ℚⁿ` satisfies `A x ≤ b` (regardless of solver internals).
- `farkas_min_relaxation_necessary`: relaxing a single active constraint `k` (with `y_k > 0`)
  by `δ` can only restore feasibility if `(-yᵀ b) / y_k ≤ δ`, certifying the necessary lower
  bound reported by `RestoringChange` without claiming sufficiency when secondary conflicts exist.
-/

namespace FChem.Farkas

open scoped BigOperators

/-- Rational inner product `∑ j, u j * v j`. -/
def dot {n : Nat} (u v : Fin n → ℚ) : ℚ :=
  ∑ j : Fin n, u j * v j

/-- Primal linear inequality satisfaction `A x ≤ b` on `ℚⁿ`. -/
def Satisfies {m n : Nat} (A : Fin m → Fin n → ℚ) (b : Fin m → ℚ) (x : Fin n → ℚ) : Prop :=
  ∀ i : Fin m, dot (A i) x ≤ b i

/-- Exact simplex membership `x ≥ 0 ∧ ∑ x = 1` over `ℚⁿ`. -/
def OnSimplex {n : Nat} (x : Fin n → ℚ) : Prop :=
  (∀ j : Fin n, 0 ≤ x j) ∧ (∑ j : Fin n, x j) = 1

/-- Zero-solver decidable verifier for primal simplex feasibility (`A x ≤ b`, `x ≥ 0`, `∑ x = 1`). -/
def checkSimplexFeasible {m n : Nat} (A : Fin m → Fin n → ℚ) (b : Fin m → ℚ)
    (x : Fin n → ℚ) : Bool :=
  decide ((∀ j : Fin n, 0 ≤ x j) ∧ (∑ j : Fin n, x j) = 1 ∧ ∀ i : Fin m, dot (A i) x ≤ b i)

/-- Zero-solver decidable Farkas certificate verifier (`y ≥ 0`, `yᵀ A = 0`, `yᵀ b < 0`). -/
def checkFarkas {m n : Nat} (A : Fin m → Fin n → ℚ) (b : Fin m → ℚ) (y : Fin m → ℚ) : Bool :=
  decide ((∀ i : Fin m, 0 ≤ y i) ∧
    (∀ j : Fin n, (∑ i : Fin m, y i * A i j) = 0) ∧
    (∑ i : Fin m, y i * b i) < 0)

/-- Under `composition-closure` and `GOAL-43`, an accepted primal simplex witness satisfies
nonnegativity, unit-sum closure, and every declared linear inequality `A x ≤ b`. -/
theorem checkSimplexFeasible_sound {m n : Nat} (A : Fin m → Fin n → ℚ) (b : Fin m → ℚ)
    (x : Fin n → ℚ) (h : checkSimplexFeasible A b x = true) :
    OnSimplex x ∧ Satisfies A b x := by
  unfold checkSimplexFeasible at h
  rw [decide_eq_true_eq] at h
  exact ⟨⟨h.1, h.2.1⟩, h.2.2⟩

private theorem weighted_sum_nonneg {m n : Nat} (A : Fin m → Fin n → ℚ) (b : Fin m → ℚ)
    (y : Fin m → ℚ) (x : Fin n → ℚ)
    (hy : ∀ i : Fin m, 0 ≤ y i)
    (hA : ∀ j : Fin n, (∑ i : Fin m, y i * A i j) = 0)
    (hx : Satisfies A b x) :
    0 ≤ ∑ i : Fin m, y i * b i := by
  have hle : (∑ i : Fin m, y i * dot (A i) x) ≤ ∑ i : Fin m, y i * b i := by
    apply Finset.sum_le_sum
    intro i _
    exact mul_le_mul_of_nonneg_left (hx i) (hy i)
  have hzero : (∑ i : Fin m, y i * dot (A i) x) = 0 := by
    unfold dot
    calc
      ∑ i : Fin m, y i * ∑ j : Fin n, A i j * x j
          = ∑ i : Fin m, ∑ j : Fin n, y i * (A i j * x j) := by
            refine Finset.sum_congr rfl fun i _ => ?_
            rw [Finset.mul_sum]
      _ = ∑ j : Fin n, ∑ i : Fin m, y i * (A i j * x j) := Finset.sum_comm
      _ = ∑ j : Fin n, (∑ i : Fin m, y i * A i j) * x j := by
            refine Finset.sum_congr rfl fun j _ => ?_
            rw [Finset.sum_mul]
            refine Finset.sum_congr rfl fun i _ => ?_
            ring
      _ = ∑ j : Fin n, 0 * x j := by
            refine Finset.sum_congr rfl fun j _ => ?_
            rw [hA j]
      _ = 0 := by simp
  linarith

/-- Under `GOAL-43` and `NS-41`, any dual vector `y` accepted by `checkFarkas A b y = true`
certifies that the linear system `A x ≤ b` has NO rational solution `x ∈ ℚⁿ`. -/
theorem checkFarkas_sound {m n : Nat} (A : Fin m → Fin n → ℚ) (b : Fin m → ℚ)
    (y : Fin m → ℚ) (h : checkFarkas A b y = true) :
    ¬ ∃ x : Fin n → ℚ, Satisfies A b x := by
  unfold checkFarkas at h
  rw [decide_eq_true_eq] at h
  rcases h with ⟨hy, hA, hb⟩
  rintro ⟨x, hx⟩
  have hnn := weighted_sum_nonneg A b y x hy hA hx
  linarith

/-- Under `GOAL-43` and `NS-41`, if `checkFarkas A b y = true` and constraint `k` has strictly
positive dual weight `y k > 0`, then relaxing only constraint `k` by `δ` (`b' k = b k + δ`,
all other bounds unchanged) can restore feasibility only if `(- ∑ i, y i * b i) / y k ≤ δ`. -/
theorem farkas_min_relaxation_necessary {m n : Nat} (A : Fin m → Fin n → ℚ) (b : Fin m → ℚ)
    (y : Fin m → ℚ) (k : Fin m) (δ : ℚ)
    (h : checkFarkas A b y = true) (hyk : 0 < y k)
    (hfeas : ∃ x : Fin n → ℚ, Satisfies A (fun i => if i = k then b i + δ else b i) x) :
    (-(∑ i : Fin m, y i * b i)) / y k ≤ δ := by
  unfold checkFarkas at h
  rw [decide_eq_true_eq] at h
  rcases h with ⟨hy, hA, _hb⟩
  rcases hfeas with ⟨x, hx⟩
  let b' : Fin m → ℚ := fun i => if i = k then b i + δ else b i
  have hnn : 0 ≤ ∑ i : Fin m, y i * b' i := weighted_sum_nonneg A b' y x hy hA hx
  have hsplit : (∑ i : Fin m, y i * b' i) = (∑ i : Fin m, y i * b i) + y k * δ := by
    have hdiff : (∑ i : Fin m, y i * b' i) - (∑ i : Fin m, y i * b i) = y k * δ := by
      rw [← Finset.sum_sub_distrib]
      have hterm : ∀ i : Fin m, y i * b' i - y i * b i = if i = k then y k * δ else 0 := by
        intro i
        dsimp only [b']
        split_ifs with hik
        · subst hik; ring
        · ring
      simp_rw [hterm]
      simp
    linarith
  have hmul : -(∑ i : Fin m, y i * b i) ≤ y k * δ := by linarith
  exact (div_le_iff₀ hyk).mpr (by linarith)

end FChem.Farkas
