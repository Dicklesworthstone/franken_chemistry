import Mathlib.Algebra.Order.Field.Basic
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.Ring
import FChem.Weighing

/-!
# The weighing elimination, its conflict certificate and the separate checker (FW-59.03)

`weighing-command-match` in `docs/rigor/STATEMENTS.md`: a bound record with slots `(m, [l, h])` and calibration
box `S = [sLo, sHi]`, `O = [oLo, oHi]` is compatible when some `s ∈ S` and `o ∈ O` satisfy
`m - s h ≤ o ≤ m - s l` for every slot.

This file models, over ℚ, the code that decides it:
- `matchCommand` is `WeighedFeed::match_command` (`crates/fchem-formulation/src/basis/weighed/command.rs`): the
  same lines in the same order, the same nested loop over (lower, upper) pairs, the same slope and gap rules, the
  same strict comparisons on ties, the same early returns and the same witness offset.
- `checkConflict` is `check_conflict` with `bound_value` and `is_record_line`
  (`crates/fchem-formulation/src/basis/weighed/check.rs`).

What the model leaves out:
- Rust's checked arithmetic can refuse on overflow. ℚ cannot, so the theorems cover the runs that return a verdict.
- Slot names. A cited line here is accepted when its values are a record line's. Rust also requires the named
  slot's line, a stricter test, so whatever Rust's checker accepts, `checkConflict` accepts too.

The theorems:
- `matchCommand_sound`: a compatible verdict's scale and offset satisfy every constraint.
- `matchCommand_exact`: its scale interval is exactly the set of feasible scales.
- `matchCommand_complete`: an incompatible verdict means no scale and offset satisfy the constraints.
- `checkConflict_sound`: any conflict the checker accepts proves that the record is infeasible.
- `matchCommand_certificate`: the elimination's conflict is always accepted by the checker.
- `certificate_exists`: every infeasible record has an accepted certificate citing at most two pairs (Helly in
  one dimension).
-/

namespace FChem.WeighingElim

/-- One slot: programmed mass `m` and indicated interval `[l, h]`, in grams. -/
structure Slot where
  m : ℚ
  l : ℚ
  h : ℚ
  deriving DecidableEq

/-- A bound record: its slots in slot order, and the calibration box `S = [sLo, sHi]`, `O = [oLo, oHi]`. -/
structure Record where
  slots : List Slot
  sLo : ℚ
  sHi : ℚ
  oLo : ℚ
  oHi : ℚ

/-- The constraints of `weighing-command-match` at scale `s` and offset `o`. -/
def Feasible (r : Record) (s o : ℚ) : Prop :=
  r.sLo ≤ s ∧ s ≤ r.sHi ∧ r.oLo ≤ o ∧ o ≤ r.oHi ∧
    ∀ x ∈ r.slots, x.m - s * x.h ≤ o ∧ o ≤ x.m - s * x.l

/-- `OffsetLine` without its slot name: `o ≥ mass - s·reading` as a lower line, `o ≤ mass - s·reading` as an upper. -/
structure Line where
  mass : ℚ
  reading : ℚ
  deriving DecidableEq

/-- The line's offset at scale `s`. -/
def Line.at (L : Line) (s : ℚ) : ℚ := L.mass - s * L.reading

/-- `offset_lines`, lower half: the calibration's `oLo` first, then `(m, h)` per slot. -/
def lowerLines (r : Record) : List Line := ⟨r.oLo, 0⟩ :: r.slots.map fun x => ⟨x.m, x.h⟩

/-- `offset_lines`, upper half: the calibration's `oHi` first, then `(m, l)` per slot. -/
def upperLines (r : Record) : List Line := ⟨r.oHi, 0⟩ :: r.slots.map fun x => ⟨x.m, x.l⟩

/-- `ScaleBound`. -/
inductive Bound
  | calibration (scale : ℚ)
  | pair (lower upper : Line) (scale : ℚ)
  deriving DecidableEq

/-- `ScaleBound::scale`. -/
def Bound.scale : Bound → ℚ
  | .calibration s => s
  | .pair _ _ s => s

/-- `CommandConflict`. -/
inductive Conflict
  | parallel (lower upper : Line)
  | crossing (floor ceiling : Bound)
  deriving DecidableEq

/-- The (lower, upper) pairs a conflict cites. -/
def Conflict.cited : Conflict → List (Line × Line)
  | .parallel L U => [(L, U)]
  | .crossing f c =>
    let one : Bound → List (Line × Line)
      | .calibration _ => []
      | .pair L U _ => [(L, U)]
    one f ++ one c

/-- `CommandVerdict`, with `CommandMatch`'s scale interval `[lo, hi]` and offset. -/
inductive Verdict
  | compatible (lo hi offset : ℚ)
  | incompatible (conflict : Conflict)
  deriving DecidableEq

/-- Every (lower, upper) pair in the order of `match_command`'s nested loops. -/
def pairs (lower upper : List Line) : List (Line × Line) :=
  lower.flatMap fun L => upper.map fun U => (L, U)

/-- The check that ends each loop iteration: a floor above the ceiling is a crossing. -/
def close (fc : Bound × Bound) : Except Conflict (Bound × Bound) :=
  if fc.2.scale < fc.1.scale then .error (.crossing fc.1 fc.2) else .ok fc

/-- The bound update of one iteration of `match_command`'s inner loop, on the pair `p = (lower, upper)`. A negative
slope can raise the floor to `gap / slope`, a positive slope can lower the ceiling to it, and a zero slope changes
nothing. The comparisons are strict, so a tie keeps the earlier pair. -/
def advance (fc : Bound × Bound) (p : Line × Line) : Bound × Bound :=
  let slope := p.2.reading - p.1.reading
  let gap := p.2.mass - p.1.mass
  if slope = 0 then fc
  else if slope < 0 then
    if fc.1.scale < gap / slope then (.pair p.1 p.2 (gap / slope), fc.2) else fc
  else if gap / slope < fc.2.scale then (fc.1, .pair p.1 p.2 (gap / slope)) else fc

/-- One iteration of `match_command`'s inner loop: a zero slope with a negative gap returns the parallel conflict.
Otherwise the bounds advance, and a floor above the ceiling returns the crossing. -/
def step (fc : Bound × Bound) (p : Line × Line) : Except Conflict (Bound × Bound) :=
  if p.2.reading - p.1.reading = 0 ∧ p.2.mass - p.1.mass < 0 then .error (.parallel p.1 p.2)
  else close (advance fc p)

/-- `match_command`'s witness offset at scale `s`: the largest lower line, starting from `oLo`. -/
def witness (r : Record) (s : ℚ) : ℚ :=
  (lowerLines r).foldl (fun acc L => max acc (L.at s)) r.oLo

/-- `match_command`. -/
def matchCommand (r : Record) : Verdict :=
  match (pairs (lowerLines r) (upperLines r)).foldlM step
      (Bound.calibration r.sLo, Bound.calibration r.sHi) with
  | .error c => .incompatible c
  | .ok fc => .compatible fc.1.scale fc.2.scale (witness r fc.1.scale)

/-- `is_record_line` for the lower side, by value. -/
def isLower (r : Record) (L : Line) : Bool :=
  L == ⟨r.oLo, 0⟩ || r.slots.any fun x => L == ⟨x.m, x.h⟩

/-- `is_record_line` for the upper side, by value. -/
def isUpper (r : Record) (U : Line) : Bool :=
  U == ⟨r.oHi, 0⟩ || r.slots.any fun x => U == ⟨x.m, x.l⟩

/-- `bound_value` on the floor side: the scale a cited floor claims, when it is one of the record's. -/
def floorValue (r : Record) : Bound → Option ℚ
  | .calibration s => if s = r.sLo then some s else none
  | .pair L U v =>
    if isLower r L ∧ isUpper r U ∧ U.reading - L.reading < 0 ∧
        (U.mass - L.mass) / (U.reading - L.reading) = v
    then some v else none

/-- `bound_value` on the ceiling side. -/
def ceilingValue (r : Record) : Bound → Option ℚ
  | .calibration s => if s = r.sHi then some s else none
  | .pair L U v =>
    if isLower r L ∧ isUpper r U ∧ 0 < U.reading - L.reading ∧
        (U.mass - L.mass) / (U.reading - L.reading) = v
    then some v else none

/-- `check_conflict`. -/
def checkConflict (r : Record) : Conflict → Bool
  | .parallel L U => isLower r L && isUpper r U && U.reading == L.reading && decide (U.mass < L.mass)
  | .crossing f c =>
    match floorValue r f, ceilingValue r c with
    | some a, some b => decide (b < a)
    | _, _ => false

/-! ## Lines and feasibility -/

/-- `weighing-command-match`: `is_record_line` on the lower side accepts exactly the record's lower lines. -/
theorem isLower_iff {r : Record} {L : Line} : isLower r L = true ↔ L ∈ lowerLines r := by
  simp only [isLower, lowerLines, Bool.or_eq_true, beq_iff_eq, List.any_eq_true, List.mem_cons, List.mem_map]
  constructor
  · rintro (h | ⟨x, hx, h⟩)
    · exact Or.inl h
    · exact Or.inr ⟨x, hx, h.symm⟩
  · rintro (h | ⟨x, hx, h⟩)
    · exact Or.inl h
    · exact Or.inr ⟨x, hx, h.symm⟩

/-- `weighing-command-match`: `is_record_line` on the upper side accepts exactly the record's upper lines. -/
theorem isUpper_iff {r : Record} {U : Line} : isUpper r U = true ↔ U ∈ upperLines r := by
  simp only [isUpper, upperLines, Bool.or_eq_true, beq_iff_eq, List.any_eq_true, List.mem_cons, List.mem_map]
  constructor
  · rintro (h | ⟨x, hx, h⟩)
    · exact Or.inl h
    · exact Or.inr ⟨x, hx, h.symm⟩
  · rintro (h | ⟨x, hx, h⟩)
    · exact Or.inl h
    · exact Or.inr ⟨x, hx, h.symm⟩

/-- `weighing-command-match`: the statement's constraints, written as lower and upper offset lines. -/
theorem feasible_iff (r : Record) (s o : ℚ) :
    Feasible r s o ↔ r.sLo ≤ s ∧ s ≤ r.sHi ∧ (∀ L ∈ lowerLines r, L.at s ≤ o) ∧
      ∀ U ∈ upperLines r, o ≤ U.at s := by
  simp only [Feasible, lowerLines, upperLines, List.forall_mem_cons, List.forall_mem_map, Line.at,
    mul_zero, sub_zero]
  constructor
  · rintro ⟨h1, h2, h3, h4, h5⟩
    exact ⟨h1, h2, ⟨h3, fun x hx => (h5 x hx).1⟩, ⟨h4, fun x hx => (h5 x hx).2⟩⟩
  · rintro ⟨h1, h2, ⟨h3, h5⟩, ⟨h4, h6⟩⟩
    exact ⟨h1, h2, h3, h4, fun x hx => ⟨h5 x hx, h6 x hx⟩⟩

/-- A lower line stays below an upper line at `s`, in the slope and gap form of `match_command`. -/
def PairOK (p : Line × Line) (s : ℚ) : Prop :=
  (p.2.reading - p.1.reading) * s ≤ p.2.mass - p.1.mass

/-- `weighing-command-match`: a pair's slope and gap form says that the lower line stays below the upper line. -/
theorem pairOK_iff (L U : Line) (s : ℚ) : PairOK (L, U) s ↔ L.at s ≤ U.at s := by
  have e : (U.reading - L.reading) * s = s * U.reading - s * L.reading := by ring
  simp only [PairOK, Line.at, e]
  constructor <;> intro h <;> linarith

/-- `weighing-command-match`: the loop visits every (lower, upper) pair and nothing else. -/
theorem mem_pairs {lower upper : List Line} {p : Line × Line} :
    p ∈ pairs lower upper ↔ p.1 ∈ lower ∧ p.2 ∈ upper := by
  rcases p with ⟨L, U⟩
  simp [pairs, List.mem_flatMap, List.mem_map]

/-- The pairs of a record. -/
abbrev recordPairs (r : Record) : List (Line × Line) := pairs (lowerLines r) (upperLines r)

/-- `weighing-command-match`: the loop runs at least once, on the two calibration lines. -/
theorem recordPairs_ne_nil (r : Record) : recordPairs r ≠ [] := by
  simp [recordPairs, pairs, lowerLines, upperLines]

/-- `weighing-command-match`: the witness offset is at least its start and every lower line. -/
theorem foldl_max_ge (f : Line → ℚ) :
    ∀ (l : List Line) (a : ℚ),
      a ≤ l.foldl (fun acc L => max acc (f L)) a ∧ ∀ L ∈ l, f L ≤ l.foldl (fun acc L => max acc (f L)) a
  | [], a => by simp
  | L :: l, a => by
    obtain ⟨h1, h2⟩ := foldl_max_ge f l (max a (f L))
    refine ⟨le_trans (le_max_left _ _) h1, ?_⟩
    intro L' hL'
    rcases List.mem_cons.1 hL' with rfl | hL'
    · exact le_trans (le_max_right _ _) h1
    · exact h2 L' hL'

/-- `weighing-command-match`: the witness offset is at most any bound that is above its start and above every lower
line. -/
theorem foldl_max_le (f : Line → ℚ) (b : ℚ) :
    ∀ (l : List Line) (a : ℚ), a ≤ b → (∀ L ∈ l, f L ≤ b) →
      l.foldl (fun acc L => max acc (f L)) a ≤ b
  | [], a, ha, _ => by simpa using ha
  | L :: l, a, ha, hl => by
    simp only [List.foldl_cons]
    exact foldl_max_le f b l _ (max_le ha (hl L List.mem_cons_self))
      (fun L' hL' => hl L' (List.mem_cons_of_mem _ hL'))

/-- `weighing-command-match`: the witness offset is feasible at any scale in `S` that meets every pair. -/
theorem witness_feasible (r : Record) (s : ℚ) (h1 : r.sLo ≤ s) (h2 : s ≤ r.sHi)
    (hp : ∀ p ∈ recordPairs r, PairOK p s) : Feasible r s (witness r s) := by
  rw [feasible_iff]
  obtain ⟨_, hge⟩ := foldl_max_ge (fun L => L.at s) (lowerLines r) r.oLo
  refine ⟨h1, h2, hge, fun U hU => ?_⟩
  have below : ∀ L ∈ lowerLines r, L.at s ≤ U.at s := fun L hL =>
    (pairOK_iff L U s).1 (hp (L, U) (mem_pairs.2 ⟨hL, hU⟩))
  have base : r.oLo ≤ U.at s := by
    have := below ⟨r.oLo, 0⟩ List.mem_cons_self
    simpa [Line.at] using this
  exact foldl_max_le (fun L => L.at s) (U.at s) (lowerLines r) r.oLo base below

/-- `weighing-command-match`: some offset fits at scale `s` exactly when `s` is in `S` and every pair holds there. -/
theorem exists_offset_iff (r : Record) (s : ℚ) :
    (∃ o, Feasible r s o) ↔ r.sLo ≤ s ∧ s ≤ r.sHi ∧ ∀ p ∈ recordPairs r, PairOK p s := by
  constructor
  · rintro ⟨o, ho⟩
    obtain ⟨h1, h2, hL, hU⟩ := (feasible_iff r s o).1 ho
    refine ⟨h1, h2, fun p hp => ?_⟩
    obtain ⟨hp1, hp2⟩ := mem_pairs.1 hp
    rcases p with ⟨L, U⟩
    exact (pairOK_iff L U s).2 (le_trans (hL L hp1) (hU U hp2))
  · rintro ⟨h1, h2, hp⟩
    exact ⟨witness r s, witness_feasible r s h1 h2 hp⟩

/-! ## The sign cases of the division -/

/-- `weighing-command-match`: A negative slope bounds the scale from below by `gap / slope`. -/
theorem pairOK_iff_of_neg {p : Line × Line} (hs : p.2.reading - p.1.reading < 0) (s : ℚ) :
    PairOK p s ↔ (p.2.mass - p.1.mass) / (p.2.reading - p.1.reading) ≤ s := by
  rw [PairOK, div_le_iff_of_neg hs, mul_comm]

/-- `weighing-command-match`: A positive slope bounds the scale from above by `gap / slope`. -/
theorem pairOK_iff_of_pos {p : Line × Line} (hs : 0 < p.2.reading - p.1.reading) (s : ℚ) :
    PairOK p s ↔ s ≤ (p.2.mass - p.1.mass) / (p.2.reading - p.1.reading) := by
  rw [PairOK, le_div_iff₀ hs, mul_comm]

/-- `weighing-command-match`: A zero slope holds everywhere or nowhere, by the sign of the gap. -/
theorem pairOK_iff_of_zero {p : Line × Line} (hs : p.2.reading - p.1.reading = 0) (s : ℚ) :
    PairOK p s ↔ 0 ≤ p.2.mass - p.1.mass := by
  rw [PairOK, hs, zero_mul]

/-! ## Certificate soundness -/

/-! ## Certificate soundness: the cited constraints alone have no solution -/

/-- The scale constraint a cited floor stands for: `s ≥ sLo`, or its pair's `lower ≤ upper`. -/
def Bound.FloorHolds (r : Record) : Bound → ℚ → Prop
  | .calibration _, s => r.sLo ≤ s
  | .pair L U _, s => PairOK (L, U) s

/-- The scale constraint a cited ceiling stands for: `s ≤ sHi`, or its pair's `lower ≤ upper`. -/
def Bound.CeilHolds (r : Record) : Bound → ℚ → Prop
  | .calibration _, s => s ≤ r.sHi
  | .pair L U _, s => PairOK (L, U) s

/-- The constraints a conflict cites, at scale `s`. -/
def Conflict.Holds (r : Record) : Conflict → ℚ → Prop
  | .parallel L U, s => PairOK (L, U) s
  | .crossing f c, s => f.FloorHolds r s ∧ c.CeilHolds r s

/-- `weighing-command-match`: a floor the checker accepts is at most any scale that meets the constraint it cites. -/
theorem floorValue_le {r : Record} {b : Bound} {a s : ℚ} (hb : floorValue r b = some a)
    (hs : b.FloorHolds r s) : a ≤ s := by
  cases b with
  | calibration v =>
    simp only [floorValue] at hb
    split_ifs at hb with hv
    have := Option.some.inj hb
    subst this hv
    exact hs
  | pair L U v =>
    simp only [floorValue] at hb
    split_ifs at hb with hv
    have := Option.some.inj hb
    subst this
    obtain ⟨-, -, hneg, hval⟩ := hv
    rw [← hval]
    exact (pairOK_iff_of_neg (p := (L, U)) hneg s).1 hs

/-- `weighing-command-match`: a ceiling the checker accepts is at least any scale that meets the constraint it
cites. -/
theorem le_ceilingValue {r : Record} {b : Bound} {a s : ℚ} (hb : ceilingValue r b = some a)
    (hs : b.CeilHolds r s) : s ≤ a := by
  cases b with
  | calibration v =>
    simp only [ceilingValue] at hb
    split_ifs at hb with hv
    have := Option.some.inj hb
    subst this hv
    exact hs
  | pair L U v =>
    simp only [ceilingValue] at hb
    split_ifs at hb with hv
    have := Option.some.inj hb
    subst this
    obtain ⟨-, -, hpos, hval⟩ := hv
    rw [← hval]
    exact (pairOK_iff_of_pos (p := (L, U)) hpos s).1 hs

/-- `weighing-command-match`: the constraints cited by any conflict that `check_conflict` accepts have no common
solution on their own. -/
theorem checkConflict_cited_alone (r : Record) (c : Conflict) (hc : checkConflict r c = true) :
    ¬ ∃ s, c.Holds r s := by
  rintro ⟨s, hs⟩
  cases c with
  | parallel L U =>
    simp only [checkConflict, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq] at hc
    obtain ⟨⟨-, hr⟩, hm⟩ := hc
    have h0 : U.reading - L.reading = 0 := sub_eq_zero.2 hr
    have := (pairOK_iff_of_zero (p := (L, U)) h0 s).1 hs
    simp only at this
    linarith
  | crossing f c =>
    unfold checkConflict at hc
    cases ha : floorValue r f with
    | none => simp [ha] at hc
    | some a =>
      cases hb : ceilingValue r c with
      | none => simp [ha, hb] at hc
      | some b =>
        simp only [ha, hb, decide_eq_true_eq] at hc
        have h1 := floorValue_le ha hs.1
        have h2 := le_ceilingValue hb hs.2
        linarith

/-- `weighing-command-match`: A record line pair holds at every feasible scale. -/
theorem pairOK_of_feasible {r : Record} {L U : Line} {s o : ℚ} (hl : isLower r L = true)
    (hu : isUpper r U = true) (hf : Feasible r s o) : PairOK (L, U) s := by
  obtain ⟨-, -, hL, hU⟩ := (feasible_iff r s o).1 hf
  exact (pairOK_iff L U s).2 (le_trans (hL L (isLower_iff.1 hl)) (hU U (isUpper_iff.1 hu)))

/-- `weighing-command-match`: at a feasible scale, every constraint an accepted conflict cites holds. -/
theorem holds_of_feasible {r : Record} {c : Conflict} {s o : ℚ} (hc : checkConflict r c = true)
    (hf : Feasible r s o) : c.Holds r s := by
  cases c with
  | parallel L U =>
    simp only [checkConflict, Bool.and_eq_true] at hc
    exact pairOK_of_feasible hc.1.1.1 hc.1.1.2 hf
  | crossing f c =>
    unfold checkConflict at hc
    cases ha : floorValue r f with
    | none => simp [ha] at hc
    | some a =>
      cases hb : ceilingValue r c with
      | none => simp [ha, hb] at hc
      | some b =>
        refine ⟨?_, ?_⟩
        · cases f with
          | calibration v => exact hf.1
          | pair L U v =>
            simp only [floorValue] at ha
            split_ifs at ha with hv
            exact pairOK_of_feasible hv.1 hv.2.1 hf
        · cases c with
          | calibration v => exact hf.2.1
          | pair L U v =>
            simp only [ceilingValue] at hb
            split_ifs at hb with hv
            exact pairOK_of_feasible hv.1 hv.2.1 hf

/-- `weighing-command-match`: every conflict that `check_conflict` accepts proves that no scale and offset satisfy
the record. -/
theorem checkConflict_sound (r : Record) (c : Conflict) (hc : checkConflict r c = true) :
    ¬ ∃ s o, Feasible r s o := by
  rintro ⟨s, o, hf⟩
  exact checkConflict_cited_alone r c hc ⟨s, holds_of_feasible hc hf⟩

/-- `weighing-command-match`: A conflict cites at most two (lower, upper) pairs. -/
theorem cited_length_le (c : Conflict) : c.cited.length ≤ 2 := by
  cases c with
  | parallel => simp [Conflict.cited]
  | crossing f g => cases f <;> cases g <;> simp [Conflict.cited]

/-! ## The loop -/

/-- The checker would accept `b` as a floor. -/
def FloorOK (r : Record) (b : Bound) : Prop := floorValue r b = some b.scale

/-- The checker would accept `b` as a ceiling. -/
def CeilOK (r : Record) (b : Bound) : Prop := ceilingValue r b = some b.scale

/-- `weighing-command-match`: the crossing check passes only bounds that do not cross, and passes them unchanged. -/
theorem close_ok {fc fc' : Bound × Bound} (h : close fc = .ok fc') :
    fc' = fc ∧ fc.1.scale ≤ fc.2.scale := by
  unfold close at h
  split_ifs at h with hlt
  cases h
  exact ⟨rfl, not_lt.1 hlt⟩

/-- `weighing-command-match`: the crossing check fails only on crossed bounds, and cites them. -/
theorem close_error {fc : Bound × Bound} {c : Conflict} (h : close fc = .error c) :
    c = .crossing fc.1 fc.2 ∧ fc.2.scale < fc.1.scale := by
  unfold close at h
  split_ifs at h with hlt
  cases h
  exact ⟨rfl, hlt⟩

/-- `weighing-command-match`: unless the pair is a parallel conflict, the scales between the advanced bounds are exactly the scales between
the old bounds that also meet the pair. -/
theorem advance_iff {fc : Bound × Bound} {p : Line × Line}
    (hp : ¬ (p.2.reading - p.1.reading = 0 ∧ p.2.mass - p.1.mass < 0)) (s : ℚ) :
    (fc.1.scale ≤ s ∧ s ≤ fc.2.scale ∧ PairOK p s) ↔
      ((advance fc p).1.scale ≤ s ∧ s ≤ (advance fc p).2.scale) := by
  unfold advance
  dsimp only
  split_ifs with h0 hneg hup hdown
  · rw [pairOK_iff_of_zero h0]
    have : 0 ≤ p.2.mass - p.1.mass := not_lt.1 fun hg => hp ⟨h0, hg⟩
    simp [this]
  · rw [pairOK_iff_of_neg hneg]
    simp only [Bound.scale]
    constructor
    · rintro ⟨-, h2, h3⟩
      exact ⟨h3, h2⟩
    · rintro ⟨h1, h2⟩
      exact ⟨le_trans hup.le h1, h2, h1⟩
  · rw [pairOK_iff_of_neg hneg]
    constructor
    · rintro ⟨h1, h2, -⟩
      exact ⟨h1, h2⟩
    · rintro ⟨h1, h2⟩
      exact ⟨h1, h2, le_trans (not_lt.1 hup) h1⟩
  · have hpos : 0 < p.2.reading - p.1.reading := lt_of_le_of_ne (not_lt.1 hneg) (Ne.symm h0)
    rw [pairOK_iff_of_pos hpos]
    simp only [Bound.scale]
    constructor
    · rintro ⟨h1, -, h3⟩
      exact ⟨h1, h3⟩
    · rintro ⟨h1, h2⟩
      exact ⟨h1, le_trans h2 hdown.le, h2⟩
  · have hpos : 0 < p.2.reading - p.1.reading := lt_of_le_of_ne (not_lt.1 hneg) (Ne.symm h0)
    rw [pairOK_iff_of_pos hpos]
    constructor
    · rintro ⟨h1, h2, -⟩
      exact ⟨h1, h2⟩
    · rintro ⟨h1, h2⟩
      exact ⟨h1, h2, le_trans h2 (not_lt.1 hdown)⟩

/-- `weighing-command-match`: advancing on a record pair keeps both bounds acceptable to the checker. -/
theorem advance_ok {r : Record} {fc : Bound × Bound} {p : Line × Line} (hf : FloorOK r fc.1)
    (hc : CeilOK r fc.2) (hl : p.1 ∈ lowerLines r) (hu : p.2 ∈ upperLines r) :
    FloorOK r (advance fc p).1 ∧ CeilOK r (advance fc p).2 := by
  unfold advance
  dsimp only
  split_ifs with h0 hneg hup hdown
  · exact ⟨hf, hc⟩
  · refine ⟨?_, hc⟩
    simp [FloorOK, floorValue, Bound.scale, isLower_iff.2 hl, isUpper_iff.2 hu, hneg]
  · exact ⟨hf, hc⟩
  · have hpos : 0 < p.2.reading - p.1.reading := lt_of_le_of_ne (not_lt.1 hneg) (Ne.symm h0)
    refine ⟨hf, ?_⟩
    simp [CeilOK, ceilingValue, Bound.scale, isLower_iff.2 hl, isUpper_iff.2 hu, hpos]
  · exact ⟨hf, hc⟩

/-- `weighing-command-match`: an iteration that continues was not a parallel conflict, and leaves advanced bounds
that do not cross. -/
theorem step_ok {fc fc' : Bound × Bound} {p : Line × Line} (h : step fc p = .ok fc') :
    ¬ (p.2.reading - p.1.reading = 0 ∧ p.2.mass - p.1.mass < 0) ∧ fc' = advance fc p ∧
      fc'.1.scale ≤ fc'.2.scale := by
  unfold step at h
  split_ifs at h with hp
  obtain ⟨rfl, hle⟩ := close_ok h
  exact ⟨hp, rfl, hle⟩

/-- `weighing-command-match`: A conflict returned by one iteration on a record pair, from bounds the checker accepts, is accepted. -/
theorem step_error {r : Record} {fc : Bound × Bound} {p : Line × Line} {c : Conflict}
    (h : step fc p = .error c) (hf : FloorOK r fc.1) (hc : CeilOK r fc.2) (hl : p.1 ∈ lowerLines r)
    (hu : p.2 ∈ upperLines r) : checkConflict r c = true := by
  unfold step at h
  split_ifs at h with hp
  · cases h
    simp [checkConflict, isLower_iff.2 hl, isUpper_iff.2 hu, sub_eq_zero.1 hp.1, sub_neg.1 hp.2]
  · obtain ⟨rfl, hlt⟩ := close_error h
    obtain ⟨hf', hc'⟩ := advance_ok hf hc hl hu
    unfold FloorOK at hf'
    unfold CeilOK at hc'
    simp only [checkConflict, hf', hc', decide_eq_true_eq]
    exact hlt

/-- `weighing-command-match`: after the loop, the scales between the bounds are exactly the scales between the
starting bounds that meet every visited pair. -/
theorem fold_ok : ∀ (Q : List (Line × Line)) (fc fc' : Bound × Bound), Q.foldlM step fc = .ok fc' →
    (∀ s, (fc.1.scale ≤ s ∧ s ≤ fc.2.scale ∧ ∀ p ∈ Q, PairOK p s) ↔
      (fc'.1.scale ≤ s ∧ s ≤ fc'.2.scale)) ∧ (Q ≠ [] → fc'.1.scale ≤ fc'.2.scale)
  | [], fc, fc', h => by
    simp only [List.foldlM_nil] at h
    cases h
    simp
  | p :: Q, fc, fc', h => by
    simp only [List.foldlM_cons] at h
    cases hs : step fc p with
    | error c => simp [hs, bind, Except.bind] at h
    | ok fc1 =>
      simp only [hs, bind, Except.bind] at h
      obtain ⟨hp, rfl, hle⟩ := step_ok hs
      obtain ⟨ih, ih2⟩ := fold_ok Q (advance fc p) fc' h
      refine ⟨fun s => ?_, fun _ => ?_⟩
      · rw [← ih s, List.forall_mem_cons]
        have hadv := advance_iff (fc := fc) hp s
        constructor
        · rintro ⟨h1, h2, h3, h4⟩
          obtain ⟨a1, a2⟩ := hadv.1 ⟨h1, h2, h3⟩
          exact ⟨a1, a2, h4⟩
        · rintro ⟨a1, a2, h4⟩
          obtain ⟨h1, h2, h3⟩ := hadv.2 ⟨a1, a2⟩
          exact ⟨h1, h2, h3, h4⟩
      · by_cases hQ : Q = []
        · subst hQ
          simp only [List.foldlM_nil] at h
          cases h
          exact hle
        · exact ih2 hQ

/-- `weighing-command-match`: a conflict the loop returns, from accepted starting bounds over record pairs, is
accepted by the checker. -/
theorem fold_error {r : Record} : ∀ (Q : List (Line × Line)) (fc : Bound × Bound) (c : Conflict),
    Q.foldlM step fc = .error c → FloorOK r fc.1 → CeilOK r fc.2 →
    (∀ p ∈ Q, p.1 ∈ lowerLines r ∧ p.2 ∈ upperLines r) → checkConflict r c = true
  | [], fc, c, h, _, _, _ => by
    simp only [List.foldlM_nil] at h
    cases h
  | p :: Q, fc, c, h, hf, hc, hQ => by
    simp only [List.foldlM_cons] at h
    have hp := hQ p List.mem_cons_self
    cases hs : step fc p with
    | error c' =>
      simp only [hs, bind, Except.bind] at h
      cases h
      exact step_error hs hf hc hp.1 hp.2
    | ok fc1 =>
      simp only [hs, bind, Except.bind] at h
      obtain ⟨-, rfl, -⟩ := step_ok hs
      obtain ⟨hf', hc'⟩ := advance_ok hf hc hp.1 hp.2
      exact fold_error Q _ c h hf' hc' fun q hq => hQ q (List.mem_cons_of_mem _ hq)

/-! ## The four theorems -/

/-- `weighing-command-match`: the calibration's own scale ends are bounds the checker accepts. -/
theorem init_ok (r : Record) : FloorOK r (Bound.calibration r.sLo) ∧ CeilOK r (Bound.calibration r.sHi) := by
  simp [FloorOK, CeilOK, floorValue, ceilingValue, Bound.scale]

/-- `weighing-command-match`: the elimination's conflict is always one the separate checker accepts. -/
theorem matchCommand_certificate {r : Record} {c : Conflict} (h : matchCommand r = .incompatible c) :
    checkConflict r c = true := by
  unfold matchCommand at h
  cases hf : (pairs (lowerLines r) (upperLines r)).foldlM step
      (Bound.calibration r.sLo, Bound.calibration r.sHi) with
  | ok fc => simp [hf] at h
  | error c' =>
    simp only [hf, Verdict.incompatible.injEq] at h
    subst h
    exact fold_error _ _ _ hf (init_ok r).1 (init_ok r).2 fun p hp => mem_pairs.1 hp

/-- `weighing-command-match`: completeness. When the elimination answers incompatible, no scale in `S` and offset in
`O` satisfy every slot. -/
theorem matchCommand_complete {r : Record} {c : Conflict} (h : matchCommand r = .incompatible c) :
    ¬ ∃ s o, Feasible r s o :=
  checkConflict_sound r c (matchCommand_certificate h)

/-- `weighing-command-match`: exactness. A compatible verdict's interval `[lo, hi]` is nonempty and is exactly the
set of scales for which some offset satisfies the record. -/
theorem matchCommand_exact {r : Record} {lo hi o : ℚ} (h : matchCommand r = .compatible lo hi o) :
    lo ≤ hi ∧ ∀ s, (∃ o', Feasible r s o') ↔ lo ≤ s ∧ s ≤ hi := by
  unfold matchCommand at h
  cases hf : (pairs (lowerLines r) (upperLines r)).foldlM step
      (Bound.calibration r.sLo, Bound.calibration r.sHi) with
  | error c => simp [hf] at h
  | ok fc =>
    simp only [hf, Verdict.compatible.injEq] at h
    obtain ⟨rfl, rfl, -⟩ := h
    obtain ⟨hiff, hle⟩ := fold_ok _ _ _ hf
    refine ⟨hle (recordPairs_ne_nil r), fun s => ?_⟩
    rw [exists_offset_iff, ← hiff s]
    simp [Bound.scale]

/-- `weighing-command-match`: soundness. A compatible verdict's scale `lo` and offset satisfy every constraint. -/
theorem matchCommand_sound {r : Record} {lo hi o : ℚ} (h : matchCommand r = .compatible lo hi o) :
    Feasible r lo o := by
  obtain ⟨hle, hiff⟩ := matchCommand_exact h
  obtain ⟨h1, h2, hp⟩ := (exists_offset_iff r lo).1 ((hiff lo).2 ⟨le_rfl, hle⟩)
  have ho : o = witness r lo := by
    unfold matchCommand at h
    cases hf : (pairs (lowerLines r) (upperLines r)).foldlM step
        (Bound.calibration r.sLo, Bound.calibration r.sHi) with
    | error c => simp [hf] at h
    | ok fc =>
      simp only [hf, Verdict.compatible.injEq] at h
      obtain ⟨rfl, -, rfl⟩ := h
      rfl
  exact ho ▸ witness_feasible r lo h1 h2 hp

/-- `weighing-command-match`: with a positive scale support, each reading `(m - o) / lo` that `match_command`
reports lies in its slot's indicated interval. -/
theorem matchCommand_readings {r : Record} {lo hi o : ℚ} (h : matchCommand r = .compatible lo hi o)
    (hS : 0 < r.sLo) : ∀ x ∈ r.slots, x.l ≤ (x.m - o) / lo ∧ (x.m - o) / lo ≤ x.h := by
  obtain ⟨h1, -, -, -, hx⟩ := matchCommand_sound h
  intro x hmem
  exact (FChem.Weighing.slot_bounds_iff_reading_in_range (lt_of_lt_of_le hS h1)).1 (hx x hmem)

/-- `weighing-command-match`: certificate existence (Helly in one dimension). Every infeasible record has a
conflict that the separate checker accepts and that cites at most two (lower, upper) pairs. The elimination
returns one. -/
theorem certificate_exists (r : Record) (h : ¬ ∃ s o, Feasible r s o) :
    ∃ c, matchCommand r = .incompatible c ∧ checkConflict r c = true ∧ c.cited.length ≤ 2 := by
  cases hm : matchCommand r with
  | compatible lo hi o => exact absurd ⟨lo, o, matchCommand_sound hm⟩ h
  | incompatible c => exact ⟨c, rfl, matchCommand_certificate hm, cited_length_le c⟩

end FChem.WeighingElim
