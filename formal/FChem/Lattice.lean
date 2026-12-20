import Mathlib.Data.Rat.Defs
import Mathlib.Algebra.Order.Field.Rat

/-!
# Epistemic Lattice, Provenance Semiring, and Macaroon Attenuation (`NL-07`, `INV-SUB-12`, `INV-CLM-03`)

Models the exact live Rust epistemic axes:
- `OriginClass` (`crates/fchem-claim/src/origin.rs`)
- `ReplayScope` (`crates/fchem-elements/src/codec/properties.rs`, the sole linearly ordered §45.5 property)
- `RungLevel` (`crates/fchem-claim/src/claim/rung.rs`)
- `NumericalAxis` (`crates/fchem-claim/src/claim/compose.rs`, with `noClaim` absorber)
- Unordered `UsePermission` subset meet-semilattice (`crates/fchem-claim/src/permission/mod.rs`)
- Kleene K3 tri-state `VerdictClass` (`crates/fchem-claim/src/slot/verdict.rs`)
- Attenuated capability chains (`crates/fchem-claim/src/permission/macaroon.rs`) and Galois soundness.
-/

namespace FChem.Lattice

/-- `NL-07`: claim origin class (`Computed < Calibrated < Measured`). -/
inductive OriginClass where
  | computed
  | calibrated
  | measured

/-- `NL-07`: numeric rank of `OriginClass` (weakest = 0). -/
def OriginClass.rank : OriginClass → Nat
  | .computed => 0
  | .calibrated => 1
  | .measured => 2

/-- `NL-07`: order on `OriginClass` (`Computed ≤ Calibrated ≤ Measured`). -/
def OriginClass.le (a b : OriginClass) : Prop := a.rank ≤ b.rank

/-- `NL-07`: weakest-input meet on `OriginClass`. -/
def composeOrigin (a b : OriginClass) : OriginClass :=
  match a, b with
  | .computed, _ => .computed
  | _, .computed => .computed
  | .calibrated, _ => .calibrated
  | _, .calibrated => .calibrated
  | .measured, .measured => .measured

/-- `INV-SUB-12`: replay scope (`None < OneHost < SameIsa < CrossIsa`), the sole ordered §45.5 property. -/
inductive ReplayScope where
  | none
  | oneHost
  | sameIsa
  | crossIsa

/-- `INV-SUB-12`: numeric rank of `ReplayScope` (weakest = 0). -/
def ReplayScope.rank : ReplayScope → Nat
  | .none => 0
  | .oneHost => 1
  | .sameIsa => 2
  | .crossIsa => 3

/-- `INV-SUB-12`: order on `ReplayScope`. -/
def ReplayScope.le (a b : ReplayScope) : Prop := a.rank ≤ b.rank

/-- `INV-SUB-12`: weakest-owner meet on `ReplayScope`. -/
def weakestOwner (a b : ReplayScope) : ReplayScope :=
  match a, b with
  | .none, _ => .none
  | _, .none => .none
  | .oneHost, _ => .oneHost
  | _, .oneHost => .oneHost
  | .sameIsa, _ => .sameIsa
  | _, .sameIsa => .sameIsa
  | .crossIsa, .crossIsa => .crossIsa

/-- `NL-07`: evidence rung level (`ER-N < ER-E0 < ER-E1 < ER-V`). -/
inductive RungLevel where
  | n
  | e0
  | e1
  | v

/-- `NL-07`: numeric rank of `RungLevel` (weakest = 0). -/
def RungLevel.rank : RungLevel → Nat
  | .n => 0
  | .e0 => 1
  | .e1 => 2
  | .v => 3

/-- `NL-07`: order on `RungLevel`. -/
def RungLevel.le (a b : RungLevel) : Prop := a.rank ≤ b.rank

/-- `NL-07`: weakest-input meet on `RungLevel`. -/
def composeRung (a b : RungLevel) : RungLevel :=
  match a, b with
  | .n, _ => .n
  | _, .n => .n
  | .e0, _ => .e0
  | _, .e0 => .e0
  | .e1, _ => .e1
  | _, .e1 => .e1
  | .v, .v => .v

/-- `NL-07`: numerical kind axis (`NoClaim < Estimate < Enclosure < Exact`), with `NoClaim` absorbing. -/
inductive NumericalAxis where
  | noClaim
  | estimate
  | enclosure
  | exact

/-- `NL-07`: numeric rank of `NumericalAxis` (weakest = 0). -/
def NumericalAxis.rank : NumericalAxis → Nat
  | .noClaim => 0
  | .estimate => 1
  | .enclosure => 2
  | .exact => 3

/-- `NL-07`: order on `NumericalAxis`. -/
def NumericalAxis.le (a b : NumericalAxis) : Prop := a.rank ≤ b.rank

/-- `NL-07`: weakest-input meet on `NumericalAxis` (`noClaim` absorbs). -/
def composeNumerical (a b : NumericalAxis) : NumericalAxis :=
  match a, b with
  | .noClaim, _ => .noClaim
  | _, .noClaim => .noClaim
  | .estimate, _ => .estimate
  | _, .estimate => .estimate
  | .enclosure, _ => .enclosure
  | _, .enclosure => .enclosure
  | .exact, .exact => .exact

/-- `INV-CLM-03`: unordered `UsePermission` subset mask (no order among kinds; subset inclusion is the meet order). -/
structure PermMask where
  seedPrior : Bool
  rank : Bool
  anchoredDelta : Bool
  absoluteThreshold : Bool

/-- `INV-CLM-03`: subset inclusion on `PermMask`. -/
def PermMask.sub (a b : PermMask) : Prop :=
  (a.seedPrior = true → b.seedPrior = true) ∧
  (a.rank = true → b.rank = true) ∧
  (a.anchoredDelta = true → b.anchoredDelta = true) ∧
  (a.absoluteThreshold = true → b.absoluteThreshold = true)

/-- `INV-CLM-03`: intersection meet on `PermMask`. -/
def composePerm (a b : PermMask) : PermMask where
  seedPrior := a.seedPrior && b.seedPrior
  rank := a.rank && b.rank
  anchoredDelta := a.anchoredDelta && b.anchoredDelta
  absoluteThreshold := a.absoluteThreshold && b.absoluteThreshold

/-- `NL-07`: Kleene K3 tri-state requirement verdict class. -/
inductive VerdictClass where
  | nonCompliant
  | indeterminate
  | compliant

/-- `NL-07`: Kleene K3 conjunction (`nonCompliant` absorbs; `compliant` is identity). -/
def k3And (a b : VerdictClass) : VerdictClass :=
  match a, b with
  | .nonCompliant, _ => .nonCompliant
  | _, .nonCompliant => .nonCompliant
  | .indeterminate, _ => .indeterminate
  | _, .indeterminate => .indeterminate
  | .compliant, .compliant => .compliant

/-- `NL-07`: product provenance-semiring state across all ordered/meet axes. -/
structure ProvenanceState where
  origin : OriginClass
  replay : ReplayScope
  rung : RungLevel
  numerical : NumericalAxis
  perms : PermMask

/-- `NL-07`: componentwise order on `ProvenanceState`. -/
def ProvenanceState.le (a b : ProvenanceState) : Prop :=
  OriginClass.le a.origin b.origin ∧
  ReplayScope.le a.replay b.replay ∧
  RungLevel.le a.rung b.rung ∧
  NumericalAxis.le a.numerical b.numerical ∧
  PermMask.sub a.perms b.perms

/-- `NL-07`: product provenance composition (`NoClaim` absorbs the numerical axis). -/
def composeState (a b : ProvenanceState) : ProvenanceState where
  origin := composeOrigin a.origin b.origin
  replay := weakestOwner a.replay b.replay
  rung := composeRung a.rung b.rung
  numerical := composeNumerical a.numerical b.numerical
  perms := composePerm a.perms b.perms

/-- `NL-07`: `composeOrigin` never amplifies beyond either input. -/
theorem composeOrigin_non_amplifying (a b : OriginClass) :
    OriginClass.le (composeOrigin a b) a ∧ OriginClass.le (composeOrigin a b) b := by
  cases a <;> cases b <;> simp [composeOrigin, OriginClass.le, OriginClass.rank]

/-- `INV-SUB-12`: `weakestOwner` never amplifies replay scope beyond either owner. -/
theorem weakestOwner_non_amplifying (a b : ReplayScope) :
    ReplayScope.le (weakestOwner a b) a ∧ ReplayScope.le (weakestOwner a b) b := by
  cases a <;> cases b <;> simp [weakestOwner, ReplayScope.le, ReplayScope.rank]

/-- `NL-07`: `composeRung` never amplifies evidence rung beyond either input. -/
theorem composeRung_non_amplifying (a b : RungLevel) :
    RungLevel.le (composeRung a b) a ∧ RungLevel.le (composeRung a b) b := by
  cases a <;> cases b <;> simp [composeRung, RungLevel.le, RungLevel.rank]

/-- `NL-07`: `composeNumerical` never amplifies numerical kind beyond either input. -/
theorem composeNumerical_non_amplifying (a b : NumericalAxis) :
    NumericalAxis.le (composeNumerical a b) a ∧ NumericalAxis.le (composeNumerical a b) b := by
  cases a <;> cases b <;> simp [composeNumerical, NumericalAxis.le, NumericalAxis.rank]

/-- `INV-CLM-03`: `composePerm` never grants a permission absent from either input. -/
theorem composePerm_non_amplifying (a b : PermMask) :
    PermMask.sub (composePerm a b) a ∧ PermMask.sub (composePerm a b) b := by
  rcases a with ⟨a1, a2, a3, a4⟩
  rcases b with ⟨b1, b2, b3, b4⟩
  cases a1 <;> cases a2 <;> cases a3 <;> cases a4 <;>
    cases b1 <;> cases b2 <;> cases b3 <;> cases b4 <;>
    simp [composePerm, PermMask.sub]

/-- `NL-07`: Kleene K3 conjunction absorbs `nonCompliant` on both sides. -/
theorem k3And_nonCompliant_absorbs (a b : VerdictClass) :
    (a = .nonCompliant ∨ b = .nonCompliant) → k3And a b = .nonCompliant := by
  intro h
  rcases h with rfl | rfl
  · rfl
  · cases a <;> rfl

/-- `NL-07`: product composition is non-amplifying on every axis simultaneously. -/
theorem compose_non_amplifying (a b : ProvenanceState) :
    ProvenanceState.le (composeState a b) a ∧ ProvenanceState.le (composeState a b) b := by
  have ho := composeOrigin_non_amplifying a.origin b.origin
  have hr := weakestOwner_non_amplifying a.replay b.replay
  have hg := composeRung_non_amplifying a.rung b.rung
  have hn := composeNumerical_non_amplifying a.numerical b.numerical
  have hp := composePerm_non_amplifying a.perms b.perms
  exact ⟨⟨ho.1, hr.1, hg.1, hn.1, hp.1⟩, ⟨ho.2, hr.2, hg.2, hn.2, hp.2⟩⟩

/-- `NL-07`: `noClaim` on either input forces `noClaim` on the composite. -/
theorem compose_noClaim_absorbs (a b : ProvenanceState) :
    (a.numerical = .noClaim ∨ b.numerical = .noClaim) → (composeState a b).numerical = .noClaim := by
  intro h
  rcases a with ⟨ao, ar, ag, an, ap⟩
  rcases b with ⟨bo, br, bg, bn, bp⟩
  simp only [composeState] at *
  rcases h with rfl | rfl
  · rfl
  · cases an <;> rfl

/-- `INV-CLM-03`: abstract grant-regime state attenuated by Macaroon caveats (permission mask + rational T window). -/
structure RegimeCap where
  perms : PermMask
  tLo : ℚ
  tHi : ℚ

/-- `INV-CLM-03`: permission selector over the 4 unordered `UsePermission` labels. -/
inductive PermKind where
  | seedPrior
  | rank
  | anchoredDelta
  | absoluteThreshold

/-- `INV-CLM-03`: concrete membership test for a single permission label in `PermMask`. -/
def PermMask.has (m : PermMask) : PermKind → Bool
  | .seedPrior => m.seedPrior
  | .rank => m.rank
  | .anchoredDelta => m.anchoredDelta
  | .absoluteThreshold => m.absoluteThreshold

/-- `INV-CLM-03`: concretization map `γ` of the Galois connection (which `(perm, T)` pairs a capability authorizes). -/
def gamma (c : RegimeCap) (p : PermKind) (t : ℚ) : Prop :=
  c.perms.has p = true ∧ c.tLo ≤ t ∧ t ≤ c.tHi

/-- `INV-CLM-03`: monotone Macaroon caveat attenuation (intersects permissions and narrows `[tLo, tHi]`). -/
def attenuate (parent caveat : RegimeCap) : RegimeCap where
  perms := composePerm parent.perms caveat.perms
  tLo := max parent.tLo caveat.tLo
  tHi := min parent.tHi caveat.tHi

/-- `INV-CLM-03`: Galois connection soundness — attenuating a Macaroon capability strictly contracts `γ`
and can never widen temperature bounds or escalate permissions. -/
theorem galois_sound (parent caveat : RegimeCap) (p : PermKind) (t : ℚ) :
    gamma (attenuate parent caveat) p t → gamma parent p t ∧ gamma caveat p t := by
  rintro ⟨hp, hlo, hhi⟩
  have hperm : parent.perms.has p = true ∧ caveat.perms.has p = true := by
    cases p <;> simp [attenuate, composePerm, PermMask.has, Bool.and_eq_true] at hp ⊢ <;> exact hp
  have hlo' : parent.tLo ≤ t ∧ caveat.tLo ≤ t := max_le_iff.mp hlo
  have hhi' : t ≤ parent.tHi ∧ t ≤ caveat.tHi := le_min_iff.mp hhi
  exact ⟨⟨hperm.1, hlo'.1, hhi'.1⟩, ⟨hperm.2, hlo'.2, hhi'.2⟩⟩

end FChem.Lattice
