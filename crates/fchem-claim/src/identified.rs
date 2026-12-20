//! First-class partial identification outputs (`IdentifiedResult`, `IdentifiedForm`, `SetEnclosure`; §26.6; BD-128.01).
//!
//! This module is the **sole definition** of §26.6's partial-identification types across FrankenChemistry (R6X review,
//! X05; R7 review; R1P-104). Whenever inverse recovery or fitting cannot uniquely fix point parameters (band-limited
//! Prony spectra ED-09, calorimetric confounding S04, parameter-discrepancy trade-offs ED-17, or mechanism confusion
//! ED-19), the analysis emits an [`IdentifiedResult`] rather than a forced point parameter.
//!
//! # Non-negotiable epistemic invariants
//!
//! 1. **Analysis output, never a [`crate::ClaimForm`] or [`crate::permission::GrantSet`].** Neither `IdentifiedResult`
//!    nor `IdentifiedForm` converts into a claim form or a grant (§6.4, §26.6):
//!
//! ```compile_fail
//! use fchem_claim::ClaimForm;
//! use fchem_claim::identified::IdentifiedResult;
//! fn cannot_convert_to_claim_form(r: IdentifiedResult) -> ClaimForm {
//!     r.into()
//! }
//! ```
//!
//! ```compile_fail
//! use fchem_claim::identified::IdentifiedResult;
//! use fchem_claim::permission::GrantSet;
//! fn cannot_convert_to_grant(r: IdentifiedResult) -> GrantSet {
//!     r.into()
//! }
//! ```
//!
//! 2. **`SetEnclosure::Sampled` by default — refutes invariance, never certifies it (PD-482).** Only
//!    [`SetEnclosure::Sound`] carrying a certified outer-enclosure receipt (`ContentHash`) may certify decision
//!    invariance over the continuous compatible set; a finite list of sampled members can refute invariance and
//!    never certify it.
//!
//! 3. **No point-value recovery for unidentified parameters.** An [`IdentifiedForm::IdentifiedSet`] exposes no point
//!    accessor for a parameter it leaves unidentified:
//!
//! ```compile_fail
//! use fchem_claim::identified::IdentifiedForm;
//! fn no_point_accessor(form: &IdentifiedForm) -> Option<f64> {
//!     form.point_value("E_inf")
//! }
//! ```

use std::collections::BTreeMap;

use fs_blake3::ContentHash;
use fs_evidence::{Evidence, ValidityDomain};

pub use crate::refs::{MechanismId, UncertaintyPropagationRef};

/// Identifier of an identifiable physical or decision functional (e.g. `E_prime_band`, `K_sqrt_D`, `E_relax_10s`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FunctionalId(String);

impl FunctionalId {
    /// Construct a validated non-empty functional identifier.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Option<Self> {
        let s = name.into();
        let trimmed = s.trim();
        if trimmed.is_empty() || trimmed.len() != s.len() {
            return None;
        }
        Some(Self(s))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Kind of inverse claim carried by an [`IdentifiedResult`] (§26.6; R6X review, ED-17).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum InverseClaimKind {
    PhysicalParameterClaim,
    PredictiveEffectiveParameter { endpoint: String },
    IdentifiedCombination,
}

/// Data-compatibility tolerance registered **before** fitting (§26.6).
#[derive(Clone, Debug, PartialEq)]
pub struct CompatibilityTolerance {
    pub registered_before_fit: ContentHash,
    pub description: String,
    pub tolerances: BTreeMap<String, f64>,
}

impl CompatibilityTolerance {
    /// Register a pre-fit compatibility specification. Every tolerance must be finite and non-negative.
    #[must_use]
    pub fn register(
        registered_before_fit: ContentHash,
        description: impl Into<String>,
        tolerances: BTreeMap<String, f64>,
    ) -> Option<Self> {
        let description = description.into();
        if description.trim().is_empty() || tolerances.is_empty() {
            return None;
        }
        if tolerances
            .iter()
            .any(|(k, v)| k.trim().is_empty() || !v.is_finite() || *v < 0.0)
        {
            return None;
        }
        Some(Self {
            registered_before_fit,
            description,
            tolerances,
        })
    }
}

/// Whether a downstream evaluation lies inside or outside the measured support domain (§26.6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExtrapolationStatus {
    InSupport,
    Extrapolated { distance: f64 },
}

impl ExtrapolationStatus {
    /// Construct an [`ExtrapolationStatus::Extrapolated`] with a strictly positive finite distance.
    #[must_use]
    pub fn extrapolated(distance: f64) -> Option<Self> {
        (distance.is_finite() && distance > 0.0).then_some(Self::Extrapolated { distance })
    }

    #[must_use]
    pub const fn is_in_support(self) -> bool {
        matches!(self, Self::InSupport)
    }
}

/// One compatible witness member of an [`IdentifiedForm::IdentifiedSet`], recording observable / decision-functional
/// evaluations (never a point estimate for an unidentified parameter).
#[derive(Clone, Debug, PartialEq)]
pub struct CompatibleMember {
    pub label: String,
    pub decision_values: BTreeMap<String, f64>,
}

/// Representation of the compatible set carried by [`IdentifiedForm::IdentifiedSet`] (§26.6).
///
/// Unidentified parameter names are recorded explicitly so consumers know which coordinates are non-identifiable;
/// no accessor returns a point value for any parameter in `unidentified_parameters`.
#[derive(Clone, Debug, PartialEq)]
pub struct SetRepresentation {
    description: String,
    unidentified_parameters: Vec<String>,
    sampled_members: Vec<CompatibleMember>,
}

impl SetRepresentation {
    #[must_use]
    pub fn new(
        description: impl Into<String>,
        unidentified_parameters: Vec<String>,
        sampled_members: Vec<CompatibleMember>,
    ) -> Self {
        Self {
            description: description.into(),
            unidentified_parameters,
            sampled_members,
        }
    }

    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    #[must_use]
    pub fn unidentified_parameters(&self) -> &[String] {
        &self.unidentified_parameters
    }

    #[must_use]
    pub fn is_parameter_unidentified(&self, parameter: &str) -> bool {
        self.unidentified_parameters
            .iter()
            .any(|p| p == parameter)
    }

    #[must_use]
    pub fn sampled_members(&self) -> &[CompatibleMember] {
        &self.sampled_members
    }

    #[must_use]
    pub fn sampled_count(&self) -> u32 {
        u32::try_from(self.sampled_members.len()).unwrap_or(u32::MAX)
    }
}

/// How a decision functional is bounded over an [`IdentifiedForm::IdentifiedSet`] (§26.6; R7 review; PD-482).
///
/// Defaults to [`SetEnclosure::Sampled`] unless a certified outer enclosure (`Sound { receipt }`) is constructed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SetEnclosure {
    /// Outer enclosure of every compatible member (`CertifiedEnclosure`, §45.5): may certify decision invariance.
    Sound { receipt: ContentHash },
    /// Finitely many compatible members: refutes invariance, never certifies it (PD-482).
    Sampled { members: u32 },
}

impl Default for SetEnclosure {
    fn default() -> Self {
        Self::Sampled { members: 0 }
    }
}

/// Result of checking decision invariance over an [`IdentifiedForm::IdentifiedSet`] (§26.6; PD-482).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InvarianceVerdict {
    /// Certified invariant across the whole compatible set by a [`SetEnclosure::Sound`] outer enclosure.
    Certified { receipt: ContentHash },
    /// Refuted by a compatible member at `counterexample_index` outside the claimed invariance.
    Refuted { counterexample_index: usize },
    /// Every inspected sampled member passed, but a [`SetEnclosure::Sampled`] set never certifies invariance.
    UncertifiedSampled { checked_members: u32 },
    /// A [`SetEnclosure::Sound`] receipt was attached, but the outer bound did not resolve invariance
    /// (§26.6: an unresolved check counts as not invariant).
    UnresolvedSound { receipt: ContentHash },
}

impl InvarianceVerdict {
    #[must_use]
    pub const fn is_certified(self) -> bool {
        matches!(self, Self::Certified { .. })
    }

    #[must_use]
    pub const fn is_refuted(self) -> bool {
        matches!(self, Self::Refuted { .. })
    }
}

impl SetEnclosure {
    #[must_use]
    pub const fn is_sound(self) -> bool {
        matches!(self, Self::Sound { .. })
    }

    /// Only [`SetEnclosure::Sound`] may certify decision invariance; [`SetEnclosure::Sampled`] always returns `false`.
    #[must_use]
    pub const fn can_certify_invariance(self) -> bool {
        matches!(self, Self::Sound { .. })
    }

    /// Check decision invariance over sampled witnesses and an optional outer-enclosure proof flag.
    ///
    /// - Any witness violating `member_satisfies` immediately returns [`InvarianceVerdict::Refuted`].
    /// - [`SetEnclosure::Sampled`] **never** returns [`InvarianceVerdict::Certified`], even when every witness
    ///   satisfies the predicate and `sound_outer_bound_holds` is `true` (PD-482).
    /// - [`SetEnclosure::Sound`] certifies only when every witness passes **and** `sound_outer_bound_holds` is `true`;
    ///   otherwise it returns [`InvarianceVerdict::UnresolvedSound`] (§26.6).
    #[must_use]
    pub fn evaluate_invariance<T, F>(
        self,
        sampled_members: &[T],
        sound_outer_bound_holds: bool,
        mut member_satisfies: F,
    ) -> InvarianceVerdict
    where
        F: FnMut(&T) -> bool,
    {
        for (idx, member) in sampled_members.iter().enumerate() {
            if !member_satisfies(member) {
                return InvarianceVerdict::Refuted {
                    counterexample_index: idx,
                };
            }
        }
        match self {
            Self::Sampled { members } => InvarianceVerdict::UncertifiedSampled {
                checked_members: members
                    .max(u32::try_from(sampled_members.len()).unwrap_or(u32::MAX)),
            },
            Self::Sound { receipt } => {
                if sound_outer_bound_holds {
                    InvarianceVerdict::Certified { receipt }
                } else {
                    InvarianceVerdict::UnresolvedSound { receipt }
                }
            }
        }
    }
}

/// The three §26.6 partial-identification forms.
#[derive(Clone, Debug, PartialEq)]
pub enum IdentifiedForm {
    IdentifiedFunctional {
        functional: FunctionalId,
        value: Evidence<f64>,
    },
    IdentifiedSet {
        members: SetRepresentation,
        enclosure: SetEnclosure,
    },
    CompatibleExplanationDistribution {
        hypotheses: Vec<(MechanismId, f64)>,
    },
}

impl IdentifiedForm {
    /// Construct an [`IdentifiedForm::IdentifiedSet`] with the mandatory default [`SetEnclosure::Sampled`].
    #[must_use]
    pub fn identified_set(members: SetRepresentation) -> Self {
        let enclosure = SetEnclosure::Sampled {
            members: members.sampled_count(),
        };
        Self::IdentifiedSet { members, enclosure }
    }

    /// Construct an [`IdentifiedForm::IdentifiedSet`] backed by a certified [`SetEnclosure::Sound`] receipt.
    #[must_use]
    pub fn identified_set_sound(members: SetRepresentation, receipt: ContentHash) -> Self {
        Self::IdentifiedSet {
            members,
            enclosure: SetEnclosure::Sound { receipt },
        }
    }

    /// Returns the functional value ONLY for [`IdentifiedForm::IdentifiedFunctional`]; always `None` for
    /// [`IdentifiedForm::IdentifiedSet`] and [`IdentifiedForm::CompatibleExplanationDistribution`].
    #[must_use]
    pub fn functional_value(&self) -> Option<&Evidence<f64>> {
        match self {
            Self::IdentifiedFunctional { value, .. } => Some(value),
            Self::IdentifiedSet { .. } | Self::CompatibleExplanationDistribution { .. } => None,
        }
    }

    /// Evaluate decision invariance on an [`IdentifiedForm::IdentifiedSet`]; `None` for other forms.
    #[must_use]
    pub fn evaluate_set_invariance<F>(
        &self,
        sound_outer_bound_holds: bool,
        member_satisfies: F,
    ) -> Option<InvarianceVerdict>
    where
        F: FnMut(&CompatibleMember) -> bool,
    {
        match self {
            Self::IdentifiedSet { members, enclosure } => Some(enclosure.evaluate_invariance(
                members.sampled_members(),
                sound_outer_bound_holds,
                member_satisfies,
            )),
            Self::IdentifiedFunctional { .. } | Self::CompatibleExplanationDistribution { .. } => {
                None
            }
        }
    }
}

/// First-class partial-identification analysis output (§26.6; R6X review, X05; R7 review; BD-128.01).
///
/// An `IdentifiedResult` is an analysis output, never a [`crate::ClaimForm`] or [`crate::permission::GrantSet`].
/// Any downstream slot claim built from it takes the form and grants its own admission earns (§6.4).
#[derive(Clone, Debug, PartialEq)]
pub struct IdentifiedResult {
    pub form: IdentifiedForm,
    pub claim_kind: InverseClaimKind,
    pub compatibility: CompatibilityTolerance,
    pub support: ValidityDomain,
    pub status: ExtrapolationStatus,
    pub propagation: UncertaintyPropagationRef,
}
