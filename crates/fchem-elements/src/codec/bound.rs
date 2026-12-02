//! §45.5 rules 1-5 over the property product (BD-604.02; R3X review, AR25; PD-483).
//!
//! 1. A deterministic, biased model gains no authority from its replay scope: [`require_sound_bound`] never reads a
//!    replay scope ([`BoundClaim`] has none), so `cross-isa` cannot lift a verdict.
//! 2. A statistically qualified but non-bitwise estimator supports the claim its evidence permits: a `Statistical`
//!    declaration with replay scope `none` is valid ([`super::properties::DeterminismClass::declare`]); its output is an
//!    `EmpiricalEstimate`, which rule 5 never lets mint `Verified`.
//! 3. Interval arithmetic is a certified enclosure, not exact-value arithmetic: [`check_declaration`] refuses a
//!    `VerifiedInterval` operation declared `ExactValue` (PD-483); declared `CertifiedEnclosure` it passes.
//! 4. Mixed replay scopes compare only under §45.6's coupling design. That design has not landed, so
//!    [`compare_replay_scopes`] refuses every mixed pair (fail-closed default).
//! 5. `Verified` needs a sound bound: `Proof`, `ExhaustiveDomain` or `VerifiedInterval` over the declared domain, else
//!    `FCHEM-CLM-BOUND-UNPROVEN` ([`require_sound_bound`]). A measured maximum error never mints an enclosure
//!    certificate, so `fs_math::det` results (`BoundedApproximation` with `EmpiricalBenchmark` provenance, FrankenSim
//!    `819d36bd96`) are never `Verified`; fs-ivl operations are `VerifiedInterval` and are reused, not duplicated.
//!
//! The `Verified` mint itself is BD-050's (`fchem-admit`); this module supplies the check it and the CG5-01 map call.
//! §45.6 common random numbers and coupling are later beads'.

use super::properties::{
    BoundProvenance, NumericalSemantics, OperationProperties, PropertyError, ReplayScope,
};
use crate::{Refusal, RefusalCode};

/// A named input domain. A bound covers a claim only over the same domain: the check never assumes that a bound shown
/// on one domain holds on another (fail-closed).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DomainId(String);

impl DomainId {
    /// A domain name; empty names are refused by [`require_sound_bound`] as no declared domain.
    pub fn new(name: &str) -> Self {
        Self(name.trim().to_owned())
    }

    /// The domain a `CONTRACT.md` row declares its operation over: the row is the declaration, so its bound and its
    /// claim share it.
    pub fn declared_by_row(operation: &str) -> Self {
        Self(format!("contract-row:{}", operation.trim()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// True when a bound over `self` covers a claim over `claim`.
    pub fn covers(&self, claim: &DomainId) -> bool {
        !self.0.is_empty() && self == claim
    }
}

/// One step of a bound's derivation: how it was established, and over which domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundStep {
    pub provenance: BoundProvenance,
    pub domain: DomainId,
}

/// A request to treat an operation's value as `Verified`: its declared semantics, the steps of its bound, and the
/// domain the claim is over. It carries no replay scope (rule 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundClaim {
    pub operation: String,
    pub semantics: NumericalSemantics,
    pub chain: Vec<BoundStep>,
    pub domain: DomainId,
}

impl BoundClaim {
    /// The claim a declared row makes for its operation over the domain it declares: one step, the row's provenance.
    pub fn from_declaration(operation: &str, properties: &OperationProperties) -> Self {
        let domain = DomainId::declared_by_row(operation);
        Self {
            operation: operation.to_owned(),
            semantics: properties.semantics(),
            chain: properties
                .provenance()
                .map(|provenance| BoundStep {
                    provenance,
                    domain: domain.clone(),
                })
                .into_iter()
                .collect(),
            domain,
        }
    }
}

/// §45.5 rule 5. `Ok` only when the claimed value can be `Verified`: an `ExactValue` with no bound steps, or a value
/// whose every bound step is `Proof`, `ExhaustiveDomain` or `VerifiedInterval` over the claim's domain. Everything else
/// refuses `FCHEM-CLM-BOUND-UNPROVEN`: no declared domain, no bound at all, an `EmpiricalEstimate` (every model or
/// sampling output stays `Estimated`), a weakest step that is `DifferentialHighPrecision` or `EmpiricalBenchmark`, or a
/// step shown over a domain that does not cover the claim's. The verdict depends on the weakest step and the domains,
/// never on the replay scope or the step order.
pub fn require_sound_bound(claim: &BoundClaim) -> Result<(), Refusal> {
    let refuse = |reason: String, repair: &str| {
        Err(Refusal::new(
            RefusalCode::BoundUnproven,
            format!("{}: {reason}", claim.operation),
            repair,
        ))
    };
    if claim.domain.as_str().is_empty() {
        return refuse(
            "the claim declares no input domain".to_owned(),
            "Declare the input domain the bound must hold over (§45.5 rule 5).",
        );
    }
    if claim.semantics == NumericalSemantics::EmpiricalEstimate {
        return refuse(
            "an EmpiricalEstimate is sampling or model output; it is never a Verified enclosure"
                .to_owned(),
            "Report it Estimated with its stated uncertainty; only a model-free enclosure can be Verified.",
        );
    }
    let Some(weakest) = BoundProvenance::weakest(claim.chain.iter().map(|s| s.provenance)) else {
        return if claim.semantics == NumericalSemantics::ExactValue {
            Ok(())
        } else {
            refuse(
                format!("{} with no bound step", claim.semantics.token()),
                "State the bound's derivation: Proof, ExhaustiveDomain or VerifiedInterval over the declared domain.",
            )
        };
    };
    if !weakest.is_sound() {
        return refuse(
            format!(
                "its weakest bound step is {}, which is not a sound bound (a measured or differential error \
                 never mints an enclosure certificate)",
                weakest.token()
            ),
            "Re-derive the bound with fs-ivl (VerifiedInterval), an analytical Proof or an ExhaustiveDomain check, \
             or report the value Estimated.",
        );
    }
    if let Some(step) = claim.chain.iter().find(|s| !s.domain.covers(&claim.domain)) {
        return refuse(
            format!(
                "a {} step holds over {:?}, not over the claimed domain {:?}",
                step.provenance.token(),
                step.domain.as_str(),
                claim.domain.as_str()
            ),
            "Qualify the bound over the claimed domain (overflow, underflow, cancellation, discontinuities, \
             singularities, domain boundaries) or narrow the claim.",
        );
    }
    Ok(())
}

/// Declaration checks (called by [`OperationProperties::new`]): a bound needs a provenance, and §45.5 rule 3 / PD-483
/// refuses a `VerifiedInterval` operation declared `ExactValue` (an outward-rounded interval is a certified enclosure
/// of nonzero width, whatever its replay class).
pub fn check_declaration(properties: &OperationProperties) -> Result<(), PropertyError> {
    let semantics = properties.semantics();
    if semantics.needs_bound() && properties.provenance().is_none() {
        return Err(PropertyError::MissingBound { semantics });
    }
    if semantics == NumericalSemantics::ExactValue
        && properties.provenance() == Some(BoundProvenance::VerifiedInterval)
    {
        return Err(PropertyError::IntervalDeclaredExactValue);
    }
    Ok(())
}

/// §45.5 rule 4 with its fail-closed default: two operations at one replay scope compare at that scope; two at
/// different scopes are refused until §45.6's coupling design lands (its beads then accept a declared coupling).
pub fn compare_replay_scopes(
    left: ReplayScope,
    right: ReplayScope,
) -> Result<ReplayScope, PropertyError> {
    if left == right {
        Ok(left)
    } else {
        Err(PropertyError::MixedReplayScopes { left, right })
    }
}
