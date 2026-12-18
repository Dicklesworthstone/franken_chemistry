import FChem.MolarMassSite
import Mathlib.Data.Finset.Max

/-!
# Directed binary64 endpoints for `molar-mass-enclosure`

Define the rounds by their extremal property on the exact values of the finite bit patterns.
This is a specification, with no assumption about the accuracy of a floating-point division.
The set is never enumerated. A pair obtained by rounding after *each* operation can be wider.
We model the final containment check on that pair separately. Rust can also refuse on overflow
when decoding a finite value into its bounded rational type.
-/

namespace FChem.Binary64

open FChem.Interval

/-- Exclude out-of-range bit strings and the reserved exponent (infinities and NaNs). -/
abbrev finite (b : ℕ) : Prop := b < 2 ^ 64 ∧ b / 2 ^ 52 % 2048 ≠ 2047

/-- Exact value on finite bit patterns. Exponent zero has no hidden bit and uses the
same scale as exponent one. Both zero encodings denote the rational zero. -/
def value (b : ℕ) : ℚ :=
  let e := b / 2 ^ 52 % 2048
  let f : ℕ := b % 2 ^ 52
  let m : ℕ := if e = 0 then f else 2 ^ 52 + f
  let s : ℚ := if b / 2 ^ 63 = 1 then -1 else 1
  s * (m : ℚ) * (2 : ℚ) ^ (max 1 e) / (2 : ℚ) ^ 1075

/-- The finite binary64 grid as a set of rationals. -/
def grid : Finset ℚ := ((Finset.range (2 ^ 64)).filter finite).image value

/-- `molar-mass-enclosure`: a grid point is exactly a decoded finite bit pattern. -/
theorem mem_grid (x : ℚ) : x ∈ grid ↔ ∃ b, finite b ∧ value b = x := by
  simp only [grid, Finset.mem_image, Finset.mem_filter, Finset.mem_range, finite, ← and_assoc, and_self]

/-- Covers every Rust `Rational` (signed i128 numerator, positive denominator). -/
def Stored (x : ℚ) : Prop :=
  ∃ (n : ℤ) (d : ℕ), -(2 ^ 127) ≤ n ∧ n < 2 ^ 127 ∧ 0 < d ∧ x = (n : ℚ) / d

/-- `molar-mass-enclosure`: even the extreme i128 numerators fit between two
finite binary64 values. No assumption about typical molecular sizes is needed. -/
theorem stored_bounds {x : ℚ} (hx : Stored x) : -(2 ^ 127) ≤ x ∧ x ≤ 2 ^ 127 := by
  obtain ⟨n, d, hl, hu, hd, rfl⟩ := hx
  have hd' : (0 : ℚ) < d := Nat.cast_pos.mpr hd
  have hd1 : (1 : ℚ) ≤ d := by exact_mod_cast hd
  have hl' : -(2 ^ 127) ≤ (n : ℚ) := by exact_mod_cast hl
  have hu' : (n : ℚ) ≤ 2 ^ 127 := by exact_mod_cast hu.le
  have h := mul_le_mul_of_nonneg_left hd1 (show (0 : ℚ) ≤ 2 ^ 127 by decide +kernel)
  rw [mul_one] at h
  rw [le_div_iff₀ hd', div_le_iff₀ hd', neg_mul]
  exact ⟨(neg_le_neg h).trans hl', hu'.trans h⟩

def below (x : ℚ) := grid.filter (· ≤ x)
def above (x : ℚ) := grid.filter (x ≤ ·)

/-- `molar-mass-enclosure`: explicit witnesses at exponent field 1023 + 127,
fraction zero, with opposite sign bits. -/
theorem candidates {x : ℚ} (hx : Stored x) : (below x).Nonempty ∧ (above x).Nonempty := by
  have lo : -(2 ^ 127 : ℚ) ∈ grid :=
    (mem_grid _).mpr ⟨2 ^ 63 + 1150 * 2 ^ 52, by decide +kernel⟩
  have hi : (2 ^ 127 : ℚ) ∈ grid :=
    (mem_grid _).mpr ⟨1150 * 2 ^ 52, by decide +kernel⟩
  exact ⟨⟨_, Finset.mem_filter.mpr ⟨lo, (stored_bounds hx).1⟩⟩,
         ⟨_, Finset.mem_filter.mpr ⟨hi, (stored_bounds hx).2⟩⟩⟩

/-- Round down at the lower endpoint and up at the upper endpoint. -/
def outward (I : QI) (h : Stored I.lo ∧ Stored I.hi) : QI :=
  ⟨(below I.lo).max' (candidates h.1).1, (above I.hi).min' (candidates h.2).2⟩

/-- `molar-mass-enclosure`: both rounds are representable, and the entire exact
interval lies between them. -/
theorem outward_encloses (I : QI) (h : Stored I.lo ∧ Stored I.hi) :
    (outward I h).lo ∈ grid ∧ (outward I h).hi ∈ grid ∧
    (outward I h).lo ≤ I.lo ∧ I.hi ≤ (outward I h).hi := by
  dsimp only [outward]
  have l := Finset.mem_filter.mp ((below I.lo).max'_mem (candidates h.1).1)
  have u := Finset.mem_filter.mp ((above I.hi).min'_mem (candidates h.2).2)
  exact ⟨l.1, u.1, l.2, u.2⟩

/-- The endpoint comparison in K-VER after successful exact decoding.
A sequence of interval operations need not give the tightest final pair. -/
def passes (I : QI) (l u : ℕ) : Prop :=
  finite l ∧ finite u ∧ value l ≤ I.lo ∧ I.hi ≤ value u

/-- `molar-mass-enclosure`: the directed pair is tight. Every finite pair passing
the comparison includes it, even when earlier operations have widened the bounds. -/
theorem outward_tight {I : QI} (h : Stored I.lo ∧ Stored I.hi) {l u : ℕ} (ok : passes I l u) :
    value l ≤ (outward I h).lo ∧ (outward I h).hi ≤ value u := by
  dsimp only [outward]
  obtain ⟨fl, fu, hl, hu⟩ := ok
  exact ⟨(below I.lo).le_max' _ (Finset.mem_filter.mpr ⟨(mem_grid _).mpr ⟨l, fl, rfl⟩, hl⟩),
         (above I.hi).min'_le _ (Finset.mem_filter.mpr ⟨(mem_grid _).mpr ⟨u, fu, rfl⟩, hu⟩)⟩

/-- `molar-mass-enclosure`: for any exact point, in either unit, the two
directed rounds enclose it and so does every passing pair of bit patterns. -/
theorem mem_outward {I : QI} (h : Stored I.lo ∧ Stored I.hi) {x : ℚ} (hx : I.Mem x) :
    (outward I h).Mem x ∧ ∀ l u, passes I l u → (⟨value l, value u⟩ : QI).Mem x := by
  obtain ⟨_, _, hl, hu⟩ := outward_encloses I h
  have m : (outward I h).Mem x := ⟨hl.trans hx.1, hx.2.trans hu⟩
  refine ⟨m, fun l u ok => ?_⟩
  obtain ⟨a, b⟩ := outward_tight h ok
  exact ⟨a.trans m.1, m.2.trans b⟩

/-- `molar-mass-enclosure`: all weights and constants allowed by the exact
model remain enclosed after directed rounding in the selected unit. -/
theorem molarMass_binary64 (terms : List (ℕ × QI)) (mu : QI) (ws : List ℚ) (μ : ℚ)
    (hw : Allowed terms ws) (hμ : mu.Mem μ) (kg : Bool)
    (I : QI) (unit : I = if kg then toKgPerMol (molarMass terms mu) else molarMass terms mu)
    (h : Stored I.lo ∧ Stored I.hi) :
    (outward I h).Mem (if kg then weightedSum terms ws * μ * (1 / 1000) else weightedSum terms ws * μ) := by
  apply (mem_outward h _).1
  rw [unit]
  have hm := mem_molarMass terms mu ws μ hw hμ
  split
  · exact mem_toKgPerMol hm
  · exact hm

/-- `molar-mass-enclosure`: signed zero, the smallest subnormal, the normal
transition and the reserved exponent, evaluated without native floating point. -/
theorem decoder_boundaries :
    value 0 = 0 ∧ value (2 ^ 63) = 0 ∧ value 1 = 1 / 2 ^ 1074 ∧
    value (2 ^ 52 - 1) + value 1 = value (2 ^ 52) ∧ value (2 ^ 52) = 1 / 2 ^ 1022 ∧
    finite 0x7fefffffffffffff ∧ ¬ finite 0x7ff0000000000000 ∧
    ¬ finite 0xfff8000000000001 ∧ ¬ finite (2 ^ 64) := by decide +kernel

/-- `molar-mass-enclosure`: for the water example the reported pair includes the
exact endpoints. Moving the tight lower or upper bound one step inward fails. -/
theorem water_rounding :
    let I := molarMass [(2, Site.H), (1, Site.O)] Site.Mu
    let l := 0x403203c408b23ce4
    let u := 0x40320417ec783eff
    passes I 0x403203c408b23ce2 0x40320417ec783f03 ∧ passes I l u ∧
    ¬ passes I (l + 1) u ∧ ¬ passes I l (u - 1) := by
  rw [Site.water_matches_kver]
  dsimp only
  unfold passes
  decide +kernel

end FChem.Binary64
