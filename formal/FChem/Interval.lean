import Mathlib.Algebra.Order.Field.Basic
import Mathlib.Algebra.Order.BigOperators.Group.List
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.Ring
import Mathlib.Tactic.FieldSimp

/-!
# Rational intervals and the molar-mass enclosure (`molar-mass-enclosure`, FW-59.02)

`docs/rigor/STATEMENTS.md`, `molar-mass-enclosure`: for every weight `wₑ` in its standard interval `Wₑ` and every
allowed `μ`, `μ Σ nₑ wₑ` lies in the exact rational result.

This file models, over ℚ, the exact path that computes that result:
- `QI.add`, `QI.sub` and `QI.mul` are `RationalInterval::checked_add`, `checked_sub` and `checked_mul`
  (`crates/fchem-elements/src/exact.rs`), point shortcuts included. Multiplication's general case folds the four
  corners with `min` and `max` from the first.
- `enclosureSum` is the exact half of `enclosure_sum` (`crates/fchem-elements/src/molar_mass.rs`): from the
  point 0, add `point(n) ⊗ W` for each term with a positive count.
- `molarMass` is `scale_by_molar_mass_constant` in g/mol, `Mr ⊗ M_u`. `toKgPerMol` is `convert` to kg/mol.

What the model leaves out:
- Rust refuses on overflow, on a count above 2⁵³, on an empty formula and when `new` gets `lo > hi`. The theorems
  cover the runs that return a value.
- `Binary64.lean` proves directed endpoint rounding. Rust and fs-ivl still need their own checks (FW-56.02).
-/

namespace FChem.Interval

/-- `RationalInterval`. The `lo ≤ hi` that `RationalInterval::new` enforces is `QI.Valid`, assumed where needed. -/
structure QI where
  lo : ℚ
  hi : ℚ
  deriving DecidableEq, Repr

namespace QI

/-- `contains`. -/
def Mem (I : QI) (x : ℚ) : Prop := I.lo ≤ x ∧ x ≤ I.hi

/-- What `RationalInterval::new` requires. -/
def Valid (I : QI) : Prop := I.lo ≤ I.hi

/-- `point`. -/
def point (v : ℚ) : QI := ⟨v, v⟩

/-- `checked_add`, with its point shortcut. -/
def add (a b : QI) : QI :=
  if a.lo = a.hi ∧ b.lo = b.hi then point (a.lo + b.lo) else ⟨a.lo + b.lo, a.hi + b.hi⟩

/-- `checked_sub`, with its point shortcut. -/
def sub (a b : QI) : QI :=
  if a.lo = a.hi ∧ b.lo = b.hi then point (a.lo - b.lo) else ⟨a.lo - b.hi, a.hi - b.lo⟩

/-- The four corners of `checked_mul`, in its order. -/
def corners (a b : QI) : List ℚ := [a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi]

/-- `checked_mul`'s general case: the corners folded with `min` and `max`, starting from the first. -/
def cornerHull (a b : QI) : QI :=
  ⟨(corners a b).foldl min (a.lo * b.lo), (corners a b).foldl max (a.lo * b.lo)⟩

/-- `checked_mul`, with its point shortcuts. Rust's `!lo.is_negative()` is `0 ≤ lo`. -/
def mul (a b : QI) : QI :=
  if a.lo = a.hi then
    if b.lo = b.hi then point (a.lo * b.lo)
    else if 0 ≤ a.lo then ⟨a.lo * b.lo, a.lo * b.hi⟩ else cornerHull a b
  else if b.lo = b.hi ∧ 0 ≤ b.lo then ⟨a.lo * b.lo, a.hi * b.lo⟩ else cornerHull a b

end QI

open QI

/-- `enclosure_sum`, exact half: from the point 0, add `point(n) ⊗ W` for each term `(n, W)` with `n > 0`, in
order. -/
def enclosureSum (terms : List (ℕ × QI)) : QI :=
  terms.foldl (fun acc t => if t.1 = 0 then acc else acc.add ((point (t.1 : ℚ)).mul t.2)) (point 0)

/-- `scale_by_molar_mass_constant` in g/mol: the relative molecular mass times `M_u`. -/
def molarMass (terms : List (ℕ × QI)) (mu : QI) : QI := (enclosureSum terms).mul mu

/-- `convert` from g/mol to kg/mol: times the point `1/1000`. -/
def toKgPerMol (I : QI) : QI := I.mul (point (1 / 1000))

/-! ## The operations -/

/-- `molar-mass-enclosure`: `checked_add`'s point shortcut gives the same interval as its general rule. -/
theorem add_eq (a b : QI) : a.add b = ⟨a.lo + b.lo, a.hi + b.hi⟩ := by
  unfold QI.add point
  split_ifs with h
  · obtain ⟨ha, hb⟩ := h
    rw [ha, hb]
  · rfl

/-- `molar-mass-enclosure`: `checked_sub`'s point shortcut gives the same interval as its general rule. -/
theorem sub_eq (a b : QI) : a.sub b = ⟨a.lo - b.hi, a.hi - b.lo⟩ := by
  unfold QI.sub point
  split_ifs with h
  · obtain ⟨ha, hb⟩ := h
    rw [ha, hb]
  · rfl

/-- `molar-mass-enclosure`: addition preserves membership. -/
theorem mem_add {a b : QI} {x y : ℚ} (hx : a.Mem x) (hy : b.Mem y) : (a.add b).Mem (x + y) := by
  rw [add_eq]
  exact ⟨add_le_add hx.1 hy.1, add_le_add hx.2 hy.2⟩

/-- `molar-mass-enclosure`: subtraction preserves membership. -/
theorem mem_sub {a b : QI} {x y : ℚ} (hx : a.Mem x) (hy : b.Mem y) : (a.sub b).Mem (x - y) := by
  rw [sub_eq]
  exact ⟨by linarith [hx.1, hy.2], by linarith [hx.2, hy.1]⟩

/-- `molar-mass-enclosure`: a product with a fixed factor lies between the products with the endpoints. -/
theorem mul_bounds {lo hi x : ℚ} (h1 : lo ≤ x) (h2 : x ≤ hi) (c : ℚ) :
    min (c * lo) (c * hi) ≤ c * x ∧ c * x ≤ max (c * lo) (c * hi) := by
  rcases le_total 0 c with hc | hc
  · exact ⟨min_le_of_left_le (mul_le_mul_of_nonneg_left h1 hc),
      le_max_of_le_right (mul_le_mul_of_nonneg_left h2 hc)⟩
  · exact ⟨min_le_of_right_le (mul_le_mul_of_nonpos_left h2 hc),
      le_max_of_le_left (mul_le_mul_of_nonpos_left h1 hc)⟩

/-- `molar-mass-enclosure`: the four-corner rule preserves membership. -/
theorem mem_cornerHull {a b : QI} {x y : ℚ} (hx : a.Mem x) (hy : b.Mem y) : (cornerHull a b).Mem (x * y) := by
  obtain ⟨hx1, hx2⟩ := hx
  obtain ⟨hy1, hy2⟩ := hy
  have A := mul_bounds hx1 hx2 y
  rw [mul_comm y a.lo, mul_comm y a.hi, mul_comm y x] at A
  have B1 := mul_bounds hy1 hy2 a.lo
  have B2 := mul_bounds hy1 hy2 a.hi
  simp only [cornerHull, corners, List.foldl_cons, List.foldl_nil, Mem]
  constructor
  · calc min (min (min (min (a.lo * b.lo) (a.lo * b.lo)) (a.lo * b.hi)) (a.hi * b.lo)) (a.hi * b.hi)
        ≤ min (min (a.lo * b.lo) (a.lo * b.hi)) (min (a.hi * b.lo) (a.hi * b.hi)) := by
          refine le_min (le_min ?_ ?_) (le_min ?_ ?_) <;> simp [min_le_iff]
      _ ≤ min (a.lo * y) (a.hi * y) := min_le_min B1.1 B2.1
      _ ≤ x * y := A.1
  · calc x * y ≤ max (a.lo * y) (a.hi * y) := A.2
      _ ≤ max (max (a.lo * b.lo) (a.lo * b.hi)) (max (a.hi * b.lo) (a.hi * b.hi)) := max_le_max B1.2 B2.2
      _ ≤ max (max (max (max (a.lo * b.lo) (a.lo * b.lo)) (a.lo * b.hi)) (a.hi * b.lo)) (a.hi * b.hi) := by
          refine max_le (max_le ?_ ?_) (max_le ?_ ?_) <;> simp [le_max_iff]

/-- `molar-mass-enclosure`: a point's only member is its value. -/
theorem eq_of_mem_point {I : QI} {x : ℚ} (hp : I.lo = I.hi) (hx : I.Mem x) : x = I.lo :=
  le_antisymm (hp ▸ hx.2) hx.1

/-- `molar-mass-enclosure`: `checked_mul` preserves membership, through every shortcut. -/
theorem mem_mul {a b : QI} {x y : ℚ} (hx : a.Mem x) (hy : b.Mem y) : (a.mul b).Mem (x * y) := by
  unfold QI.mul
  split_ifs with ha hb hn hb2
  · rw [eq_of_mem_point ha hx, eq_of_mem_point hb hy]
    exact ⟨le_rfl, le_rfl⟩
  · rw [eq_of_mem_point ha hx]
    exact ⟨mul_le_mul_of_nonneg_left hy.1 hn, mul_le_mul_of_nonneg_left hy.2 hn⟩
  · exact mem_cornerHull hx hy
  · rw [eq_of_mem_point hb2.1 hy]
    exact ⟨mul_le_mul_of_nonneg_right hx.1 hb2.2, mul_le_mul_of_nonneg_right hx.2 hb2.2⟩
  · exact mem_cornerHull hx hy

/-- `molar-mass-enclosure`: scaling by a nonnegative point is `[n·lo, n·hi]`, through either shortcut. -/
theorem point_mul {n : ℚ} (hn : 0 ≤ n) (W : QI) : (point n).mul W = ⟨n * W.lo, n * W.hi⟩ := by
  by_cases hw : W.lo = W.hi
  · simp [QI.mul, point, hw]
  · simp [QI.mul, point, hw, hn]

/-- `molar-mass-enclosure`: for nonnegative valid intervals the product is `[lo·lo, hi·hi]`, through every branch. -/
theorem mul_eq_of_nonneg {a b : QI} (ha0 : 0 ≤ a.lo) (ha : a.Valid) (hb0 : 0 ≤ b.lo) (hb : b.Valid) :
    a.mul b = ⟨a.lo * b.lo, a.hi * b.hi⟩ := by
  have h01 : a.lo * b.lo ≤ a.lo * b.hi := mul_le_mul_of_nonneg_left hb ha0
  have h02 : a.lo * b.lo ≤ a.hi * b.lo := mul_le_mul_of_nonneg_right ha hb0
  have h13 : a.lo * b.hi ≤ a.hi * b.hi := mul_le_mul_of_nonneg_right ha (le_trans hb0 hb)
  have h23 : a.hi * b.lo ≤ a.hi * b.hi := mul_le_mul_of_nonneg_left hb (le_trans ha0 ha)
  unfold QI.mul
  -- `0 ≤ a.lo` discharges the corner fallback under a point `a`, so four branches remain.
  split_ifs with hp hq hr
  · simp only [point]
    rw [← hp, ← hq]
  · rw [← hp]
  · rw [← hr.1]
  · simp only [cornerHull, corners, List.foldl_cons, List.foldl_nil]
    congr 1
    · apply le_antisymm
      · exact min_le_of_left_le (min_le_of_left_le (min_le_of_left_le (min_le_left _ _)))
      · exact le_min (le_min (le_min (le_min le_rfl le_rfl) h01) h02) (le_trans h01 h13)
    · apply le_antisymm
      · exact max_le (max_le (max_le (max_le (le_trans h01 h13) (le_trans h01 h13)) h13) h23) le_rfl
      · exact le_max_right _ _

/-! ## Tightness -/

/-- `molar-mass-enclosure`: addition is tight. Every point of the sum is a sum of members. -/
theorem add_tight {a b : QI} (ha : a.Valid) (hb : b.Valid) {z : ℚ} (hz : (a.add b).Mem z) :
    ∃ x y, a.Mem x ∧ b.Mem y ∧ x + y = z := by
  rw [add_eq] at hz
  obtain ⟨h1, h2⟩ := hz
  refine ⟨min a.hi (z - b.lo), z - min a.hi (z - b.lo), ⟨?_, min_le_left _ _⟩, ⟨?_, ?_⟩, by ring⟩
  · exact le_min ha (by linarith)
  · have := min_le_right a.hi (z - b.lo)
    linarith
  · have hb' : b.lo ≤ b.hi := hb
    rcases min_cases a.hi (z - b.lo) with ⟨e, -⟩ | ⟨e, -⟩ <;> rw [e] <;> linarith

/-- `molar-mass-enclosure`: scaling by a natural count is tight. Every point of `point(n) ⊗ W` is `n·w` for one
member `w`. -/
theorem nsmul_tight (n : ℕ) {W : QI} (hW : W.Valid) {z : ℚ} (hz : ((point (n : ℚ)).mul W).Mem z) :
    ∃ w, W.Mem w ∧ (n : ℚ) * w = z := by
  rw [point_mul (Nat.cast_nonneg n)] at hz
  obtain ⟨h1, h2⟩ := hz
  rcases Nat.eq_zero_or_pos n with rfl | hn
  · refine ⟨W.lo, ⟨le_rfl, hW⟩, ?_⟩
    simp only [Nat.cast_zero, zero_mul] at h1 h2 ⊢
    linarith
  · have hq : (0 : ℚ) < n := Nat.cast_pos.2 hn
    refine ⟨z / n, ⟨?_, ?_⟩, by field_simp⟩
    · rw [le_div_iff₀ hq, mul_comm]
      exact h1
    · rw [div_le_iff₀ hq, mul_comm]
      exact h2

/-! ## The molar mass -/

/-- `molar-mass-enclosure`: the exact sum is `[Σ n·lo, Σ n·hi]`, whatever the signs of the weights. -/
theorem enclosureSum_foldl (terms : List (ℕ × QI)) (acc : QI) :
    terms.foldl (fun acc t => if t.1 = 0 then acc else acc.add ((point (t.1 : ℚ)).mul t.2)) acc =
      ⟨acc.lo + (terms.map fun t => (t.1 : ℚ) * t.2.lo).sum,
        acc.hi + (terms.map fun t => (t.1 : ℚ) * t.2.hi).sum⟩ := by
  induction terms generalizing acc with
  | nil => simp
  | cons t ts ih =>
    simp only [List.foldl_cons, List.map_cons, List.sum_cons]
    split_ifs with h0
    · rw [ih]
      simp [h0]
    · rw [ih, add_eq, point_mul (Nat.cast_nonneg _)]
      simp only [QI.mk.injEq]
      constructor <;> ring

/-- `molar-mass-enclosure`: `enclosure_sum` is `[Σ n·lo, Σ n·hi]`. -/
theorem enclosureSum_eq (terms : List (ℕ × QI)) :
    enclosureSum terms =
      ⟨(terms.map fun t => (t.1 : ℚ) * t.2.lo).sum, (terms.map fun t => (t.1 : ℚ) * t.2.hi).sum⟩ := by
  rw [enclosureSum, enclosureSum_foldl]
  simp [point]

/-- `molar-mass-enclosure`: `Σ nₑ·wₑ`, with one weight per term, matched by position. -/
def weightedSum (terms : List (ℕ × QI)) (ws : List ℚ) : ℚ :=
  ((terms.zip ws).map fun p => (p.1.1 : ℚ) * p.2).sum

/-- `molar-mass-enclosure`: a weight per present term, each in its own interval; a term with count 0 is not
read, as in `enclosure_sum`. -/
def Allowed (terms : List (ℕ × QI)) (ws : List ℚ) : Prop :=
  ws.length = terms.length ∧ ∀ p ∈ terms.zip ws, p.1.1 ≠ 0 → p.1.2.Mem p.2

/-- `molar-mass-enclosure`: `Σ n·lo ≤ Σ n·w ≤ Σ n·hi` for every allowed choice of weights. -/
theorem weightedSum_bounds (terms : List (ℕ × QI)) (ws : List ℚ) (h : Allowed terms ws) :
    (terms.map fun t => (t.1 : ℚ) * t.2.lo).sum ≤ weightedSum terms ws ∧
      weightedSum terms ws ≤ (terms.map fun t => (t.1 : ℚ) * t.2.hi).sum := by
  obtain ⟨hlen, hw⟩ := h
  induction terms generalizing ws with
  | nil => simp [weightedSum]
  | cons t ts ih =>
    cases ws with
    | nil => simp at hlen
    | cons w ws =>
      simp only [List.zip_cons_cons, List.mem_cons, forall_eq_or_imp] at hw
      have hrest := ih ws (by simpa using hlen) hw.2
      have hhead : (t.1 : ℚ) * t.2.lo ≤ t.1 * w ∧ (t.1 : ℚ) * w ≤ t.1 * t.2.hi := by
        by_cases h0 : t.1 = 0
        · simp [h0]
        · exact ⟨mul_le_mul_of_nonneg_left (hw.1 h0).1 (Nat.cast_nonneg _),
            mul_le_mul_of_nonneg_left (hw.1 h0).2 (Nat.cast_nonneg _)⟩
      simp only [weightedSum, List.zip_cons_cons, List.map_cons, List.sum_cons] at hrest ⊢
      exact ⟨add_le_add hhead.1 hrest.1, add_le_add hhead.2 hrest.2⟩

/-- `molar-mass-enclosure`: weights taken from the terms themselves give the matching sum. -/
theorem weightedSum_map (terms : List (ℕ × QI)) (f : QI → ℚ) :
    weightedSum terms (terms.map fun t => f t.2) = (terms.map fun t => (t.1 : ℚ) * f t.2).sum := by
  induction terms with
  | nil => simp [weightedSum]
  | cons t ts ih =>
    simp only [weightedSum, List.map_cons, List.zip_cons_cons, List.sum_cons] at ih ⊢
    rw [ih]

/-- `molar-mass-enclosure`: for every allowed choice of weights, `Σ nₑ·wₑ` lies in `enclosure_sum`. -/
theorem mem_enclosureSum (terms : List (ℕ × QI)) (ws : List ℚ) (hw : Allowed terms ws) :
    (enclosureSum terms).Mem (weightedSum terms ws) := by
  rw [enclosureSum_eq]
  exact weightedSum_bounds terms ws hw

/-- `molar-mass-enclosure`: for every choice of a weight `wₑ ∈ Wₑ` per present element and every `μ` in the
`M_u` interval, `(Σ nₑ wₑ)·μ` lies in the exact molar mass. Membership needs no sign or validity assumption. -/
theorem mem_molarMass (terms : List (ℕ × QI)) (mu : QI) (ws : List ℚ) (μ : ℚ) (hw : Allowed terms ws)
    (hμ : mu.Mem μ) : (molarMass terms mu).Mem (weightedSum terms ws * μ) :=
  mem_mul (mem_enclosureSum terms ws hw) hμ

/-- `molar-mass-enclosure`: if every present element's weight interval is valid with `0 ≤ lo`, and the `M_u`
interval is valid with `0 ≤ mlo`, the exact molar mass is `[Σ nₑ·loₑ·mlo, Σ nₑ·hiₑ·mhi]`. -/
theorem molarMass_eq (terms : List (ℕ × QI)) (mu : QI) (hW : ∀ t ∈ terms, t.1 ≠ 0 → 0 ≤ t.2.lo ∧ t.2.Valid)
    (hmu0 : 0 ≤ mu.lo) (hmu : mu.Valid) :
    molarMass terms mu =
      ⟨(terms.map fun t => (t.1 : ℚ) * t.2.lo).sum * mu.lo,
        (terms.map fun t => (t.1 : ℚ) * t.2.hi).sum * mu.hi⟩ := by
  have h0 : 0 ≤ (terms.map fun t => (t.1 : ℚ) * t.2.lo).sum :=
    List.sum_nonneg fun x hx => by
      obtain ⟨t, ht, rfl⟩ := List.mem_map.1 hx
      by_cases hn : t.1 = 0
      · simp [hn]
      · exact mul_nonneg (Nat.cast_nonneg _) (hW t ht hn).1
  have hv : (terms.map fun t => (t.1 : ℚ) * t.2.lo).sum ≤ (terms.map fun t => (t.1 : ℚ) * t.2.hi).sum :=
    List.sum_le_sum fun t ht => by
      by_cases hn : t.1 = 0
      · simp [hn]
      · exact mul_le_mul_of_nonneg_left (hW t ht hn).2 (Nat.cast_nonneg _)
  unfold molarMass
  rw [enclosureSum_eq]
  exact mul_eq_of_nonneg (a := ⟨_, _⟩) h0 hv hmu0 hmu

/-- `molar-mass-enclosure`: the statement's enclosure. For counts `nₑ`, a weight `wₑ ∈ [loₑ, hiₑ]` with `0 ≤ loₑ`
per present element, and `μ ∈ [mlo, mhi]` with `0 ≤ mlo`, `Σ nₑ·loₑ·mlo ≤ (Σ nₑ·wₑ)·μ ≤ Σ nₑ·hiₑ·mhi`. -/
theorem molar_mass_enclosure (terms : List (ℕ × QI)) (mu : QI) (ws : List ℚ) (μ : ℚ)
    (hW : ∀ t ∈ terms, t.1 ≠ 0 → 0 ≤ t.2.lo ∧ t.2.Valid) (hmu0 : 0 ≤ mu.lo) (hmu : mu.Valid)
    (hw : Allowed terms ws) (hμ : mu.Mem μ) :
    (terms.map fun t => (t.1 : ℚ) * t.2.lo).sum * mu.lo ≤ weightedSum terms ws * μ ∧
      weightedSum terms ws * μ ≤ (terms.map fun t => (t.1 : ℚ) * t.2.hi).sum * mu.hi := by
  have h := mem_molarMass terms mu ws μ hw hμ
  rw [molarMass_eq terms mu hW hmu0 hmu] at h
  exact h

/-- `molar-mass-enclosure`: both endpoints of the exact molar mass are allowed values. Every weight at its lower
end with `μ = mlo` gives the lower endpoint, and every weight at its upper end with `μ = mhi` gives the upper. -/
theorem molarMass_endpoints_attained (terms : List (ℕ × QI)) (mu : QI)
    (hW : ∀ t ∈ terms, t.1 ≠ 0 → 0 ≤ t.2.lo ∧ t.2.Valid) (hmu0 : 0 ≤ mu.lo) (hmu : mu.Valid) :
    (∃ ws μ, Allowed terms ws ∧ mu.Mem μ ∧ weightedSum terms ws * μ = (molarMass terms mu).lo) ∧
      ∃ ws μ, Allowed terms ws ∧ mu.Mem μ ∧ weightedSum terms ws * μ = (molarMass terms mu).hi := by
  have hlen : ∀ f : QI → ℚ, (terms.map fun t => f t.2).length = terms.length := fun _ => List.length_map _
  have hmem' : ∀ (f : QI → ℚ) (ts : List (ℕ × QI)), (∀ t ∈ ts, t.1 ≠ 0 → t.2.Mem (f t.2)) →
      ∀ p ∈ ts.zip (ts.map fun t => f t.2), p.1.1 ≠ 0 → p.1.2.Mem p.2 := by
    intro f ts
    induction ts with
    | nil => simp
    | cons t ts ih =>
      intro hf p hp hn
      simp only [List.map_cons, List.zip_cons_cons, List.mem_cons] at hp
      rcases hp with rfl | hp
      · exact hf t (by simp) hn
      · exact ih (fun u hu => hf u (by simp [hu])) p hp hn
  have hmem := fun f => hmem' f terms
  rw [molarMass_eq terms mu hW hmu0 hmu]
  refine ⟨⟨terms.map fun t => t.2.lo, mu.lo, ⟨hlen _, hmem _ fun t ht hn => ⟨le_rfl, (hW t ht hn).2⟩⟩,
      ⟨le_rfl, hmu⟩, by rw [weightedSum_map]⟩,
    ⟨terms.map fun t => t.2.hi, mu.hi, ⟨hlen _, hmem _ fun t ht hn => ⟨(hW t ht hn).2, le_rfl⟩⟩,
      ⟨hmu, le_rfl⟩, by rw [weightedSum_map]⟩⟩

/-- `molar-mass-enclosure`, the failed inference: when the exact molar mass is not a single point, no single value
(a midpoint, or `M_u` taken as exactly 1 g/mol) equals every allowed value. -/
theorem no_single_point_suffices (terms : List (ℕ × QI)) (mu : QI)
    (hW : ∀ t ∈ terms, t.1 ≠ 0 → 0 ≤ t.2.lo ∧ t.2.Valid) (hmu0 : 0 ≤ mu.lo) (hmu : mu.Valid)
    (hlt : (molarMass terms mu).lo < (molarMass terms mu).hi) (v : ℚ) :
    ∃ ws μ, Allowed terms ws ∧ mu.Mem μ ∧ weightedSum terms ws * μ ≠ v := by
  obtain ⟨⟨ws, μ, hws, hμ, hlo⟩, ⟨ws', μ', hws', hμ', hhi⟩⟩ :=
    molarMass_endpoints_attained terms mu hW hmu0 hmu
  by_cases hv : v = (molarMass terms mu).lo
  · exact ⟨ws', μ', hws', hμ', by rw [hhi, hv]; exact ne_of_gt hlt⟩
  · exact ⟨ws, μ, hws, hμ, by rw [hlo]; exact fun h => hv h.symm⟩

/-- `molar-mass-enclosure`: converting to kg/mol preserves membership: `x/1000` lies in the converted interval. -/
theorem mem_toKgPerMol {I : QI} {x : ℚ} (hx : I.Mem x) : (toKgPerMol I).Mem (x * (1 / 1000)) :=
  mem_mul hx ⟨le_rfl, le_rfl⟩

/-- `molar-mass-enclosure`: in kg/mol both endpoints scale by 1/1000. -/
theorem toKgPerMol_eq (I : QI) : toKgPerMol I = ⟨I.lo * (1 / 1000), I.hi * (1 / 1000)⟩ := by
  by_cases h : I.lo = I.hi
  · simp [toKgPerMol, QI.mul, point, h]
  · simp [toKgPerMol, QI.mul, point, h]

end FChem.Interval
