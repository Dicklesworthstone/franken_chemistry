import FChem.Interval

/-!
# The IR-2 ordering rule (`IR-2`, FW-59.05)

`disjoint_order` in `crates/fchem-claim/src/permission/implication.rs`, with `A = [alo, ahi]` and `B = [blo, bhi]`:
- ranks B above A when `ahi < blo`;
- ranks A above B when `bhi < alo`;
- grants nothing otherwise. The intervals are closed, so touching ones overlap.

The bounds are finite binary64 values. Each one is a rational, and `<` compares them exactly, so the model is over
ℚ. Non-finite bounds are outside the model.

The theorems show three things. A granted order holds for every pair of members. An order that holds for every pair
is granted. Overlapping intervals contain a pair in each order, so an order granted from an overlap would be unsound.
-/

namespace FChem.Order

open FChem.Interval QI

/-- `IR-2`: which side `disjoint_order` ranks higher. -/
inductive Higher
  | a
  | b

/-- `IR-2`: `disjoint_order`, over ℚ. -/
def disjointOrder (A B : QI) : Option Higher :=
  if A.hi < B.lo then some .b else if B.hi < A.lo then some .a else none

/-- `IR-2`: disjoint intervals order every pair. If `hi_A < lo_B` then `a < b` for all `a ∈ A`, `b ∈ B`. -/
theorem lt_of_disjoint {A B : QI} (h : A.hi < B.lo) {x y : ℚ} (hx : A.Mem x) (hy : B.Mem y) : x < y :=
  lt_of_le_of_lt hx.2 (lt_of_lt_of_le h hy.1)

/-- `IR-2`: for valid intervals, `a < b` holds for every pair exactly when `hi_A < lo_B`. -/
theorem forall_lt_iff {A B : QI} (hA : A.Valid) (hB : B.Valid) :
    (∀ x y, A.Mem x → B.Mem y → x < y) ↔ A.hi < B.lo :=
  ⟨fun h => h A.hi B.lo ⟨hA, le_rfl⟩ ⟨le_rfl, hB⟩, fun h _ _ hx hy => lt_of_disjoint h hx hy⟩

/-- `IR-2`: overlapping valid intervals contain a pair in each order. The pair is equal at a touching endpoint.
No order granted from an overlap holds for every pair. -/
theorem overlap_both_orders {A B : QI} (hA : A.Valid) (hB : B.Valid) (h1 : ¬ A.hi < B.lo)
    (h2 : ¬ B.hi < A.lo) :
    (∃ x y, A.Mem x ∧ B.Mem y ∧ y ≤ x) ∧ (∃ x y, A.Mem x ∧ B.Mem y ∧ x ≤ y) :=
  ⟨⟨A.hi, B.lo, ⟨hA, le_rfl⟩, ⟨le_rfl, hB⟩, not_lt.1 h1⟩,
    ⟨A.lo, B.hi, ⟨le_rfl, hA⟩, ⟨hB, le_rfl⟩, not_lt.1 h2⟩⟩

/-- `IR-2`: every order `disjoint_order` grants holds for every pair of members. -/
theorem disjointOrder_sound {A B : QI} :
    (disjointOrder A B = some .b → ∀ x y, A.Mem x → B.Mem y → x < y) ∧
      (disjointOrder A B = some .a → ∀ x y, A.Mem x → B.Mem y → y < x) := by
  constructor
  · intro h x y hx hy
    unfold disjointOrder at h
    split_ifs at h with h1 h2 <;> first | exact lt_of_disjoint h1 hx hy | cases h
  · intro h x y hx hy
    unfold disjointOrder at h
    split_ifs at h with h1 h2 <;> first | exact lt_of_disjoint h2 hy hx | cases h

/-- `IR-2`: for valid intervals `disjoint_order` grants every order that holds for every pair. It refuses only an
overlap, where by `overlap_both_orders` neither order does. -/
theorem disjointOrder_complete {A B : QI} (hA : A.Valid) (hB : B.Valid) :
    ((∀ x y, A.Mem x → B.Mem y → x < y) → disjointOrder A B = some .b) ∧
      ((∀ x y, A.Mem x → B.Mem y → y < x) → disjointOrder A B = some .a) := by
  constructor
  · intro h
    simp only [disjointOrder, (forall_lt_iff hA hB).1 h, ↓reduceIte]
  · intro h
    have h2 : B.hi < A.lo := (forall_lt_iff hB hA).1 fun y x hy hx => h x y hx hy
    have hA' : A.lo ≤ A.hi := hA
    have hB' : B.lo ≤ B.hi := hB
    have h1 : ¬ A.hi < B.lo := fun h1 => by linarith
    simp only [disjointOrder, h1, h2, ↓reduceIte]

end FChem.Order
