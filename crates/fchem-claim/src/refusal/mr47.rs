//! The MR47 screen (BD-066.03; §39.8, §39.10, §9.7): no qualified claim maps chamber or model time to field time.
//!
//! [`screen`] decides from the requirement's typed clauses, never from its source text:
//!
//! 1. A field-time horizon (every [`Horizon`] but `AfterExposure`) refuses `FCHEM-DUR-SERVICE-LIFE` (MR47, E007;
//!    KILL-WEDGE-05). The only non-refused form of a lifetime question is a conforming `ConditionalPrognosis`
//!    (§9.7), which does not exist before BD-504 (M2), so at M0 every such requirement refuses. This rule is first:
//!    a time-to-event at use conditions from accelerated data is a field-time statement before it is an
//!    extrapolation.
//! 2. Otherwise, a use temperature below the lowest tested temperature refuses `FCHEM-DUR-BELOW-TESTED-T` (C042;
//!    OPEN-OWN-12's fail-closed default: no qualified claim below the lowest tested temperature).
//! 3. Otherwise the screen is clear: the requirement asks nothing MR47 refuses (a checkpoint after a declared
//!    exposure, at or above a tested temperature, or a non-durability requirement).
//!
//! A refusal carries the rule's residual (what no measurement in the plan resolves) and is built by [`decide`] with
//! the assembled plan as its `fix`. [`refused_claim`] is the claim the refusal is about, in refusal form, for a
//! caller that asks an admission authority whether anything positive can attach to it; this crate cannot ask
//! (`fchem-admit` depends on it), so the caller records the denial with [`RefusalValue::consume_denial`].
//!
//! Green does NOT prove that the horizon clause of a requirement file reflects its source text: the reader never
//! reads the source for meaning, so a file written with the wrong horizon is screened as written.

use fchem_elements::Rational;
use fs_evidence::{Color, Evidence, NumericalCertificate, ProvenanceHash};

use super::plan::Unresolved;
use super::plan_assembly::{PlanDeclaration, assemble};
use super::requirement::{Horizon, Requirement};
use super::value::{DurCode, RefusalDefect, RefusalValue};
use crate::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use crate::form::{ClaimForm, ClaimSubject, FchemCode, RefusalCause, SubjectRef};
use crate::origin::ModelSource;
use crate::refs::{CandidateDesignRef, RunReceiptRef, RungId};

/// What the screen decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The requirement is refused with `code`; `what` is the cause and `residual` what stays open under the rule.
    Refuse {
        code: DurCode,
        what: String,
        residual: Vec<Unresolved>,
    },
    /// MR47 refuses nothing the requirement asks.
    Clear,
}

fn field_time_residual() -> Unresolved {
    Unresolved {
        item: "the mapping from chamber or model time to field time: no measurement in the plan supplies it"
            .to_owned(),
        cites: "MR47; DUR4 (§9.6) is the only route to a duty bound".to_owned(),
    }
}

/// What a field-time horizon asks, in words; `None` for the one horizon that is not field time.
fn asked(horizon: &Horizon) -> Option<String> {
    Some(match horizon {
        Horizon::OverTime => "a statement over unbounded field time".to_owned(),
        Horizon::Never => "a statement that the endpoint never fails in the field".to_owned(),
        Horizon::TimeToEvent => "a time to the endpoint event at use conditions".to_owned(),
        Horizon::Years(q) => format!("a statement over {q} years of use"),
        Horizon::Months(q) => format!("a statement over {q} months of use"),
        Horizon::AfterExposure(_) => return None,
    })
}

/// The MR47 screen over a parsed requirement.
pub fn screen(requirement: &Requirement) -> Screen {
    let horizon = requirement.horizon();
    if let Some(asked) = asked(horizon) {
        let what = format!(
            "MR47 (E007): no qualified claim maps chamber or model time to field time; the requirement asks {asked} \
             (horizon {}), and no conforming ConditionalPrognosis exists before BD-504 (§9.7)",
            horizon.render()
        );
        let mut residual = vec![field_time_residual()];
        if let Some(below) = below_tested(requirement) {
            residual.push(below_tested_residual(below));
        }
        return Screen::Refuse {
            code: DurCode::ServiceLife,
            what,
            residual,
        };
    }
    if let Some((use_t, lowest)) = below_tested(requirement) {
        return Screen::Refuse {
            code: DurCode::BelowTestedT,
            what: format!(
                "C042: the use temperature {use_t} K is below the lowest tested temperature {lowest} K; below it \
                 no qualified claim, grant or decision is extrapolated (OPEN-OWN-12)"
            ),
            residual: vec![below_tested_residual((use_t, lowest))],
        };
    }
    Screen::Clear
}

fn below_tested(requirement: &Requirement) -> Option<(Rational, Rational)> {
    let use_t = requirement.use_temperature_k()?;
    let lowest = requirement.lowest_tested_k()?;
    (use_t < lowest).then_some((use_t, lowest))
}

fn below_tested_residual((use_t, lowest): (Rational, Rational)) -> Unresolved {
    Unresolved {
        item: format!(
            "behaviour at {use_t} K, below the lowest tested {lowest} K: measurements at that temperature"
        ),
        cites: "C042; OPEN-OWN-12".to_owned(),
    }
}

/// The refusal value for `requirement`, its fix assembled from `declaration`; `None` when the screen is clear.
///
/// # Errors
/// A refusal that does not construct (INV-CLM-12): a declaration with no step gives an empty fix.
pub fn decide(
    requirement: &Requirement,
    declaration: &PlanDeclaration,
) -> Result<Option<RefusalValue>, RefusalDefect> {
    match screen(requirement) {
        Screen::Clear => Ok(None),
        Screen::Refuse { code, what, .. } => RefusalValue::builder(code)
            .what(what)
            .fix(assemble(declaration, requirement))
            .build()
            .map(Some),
    }
}

/// Why [`refused_claim`] could not build the claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusedClaimError {
    /// The requirement observes nothing a claim key can name (`[a-z0-9._:-]`, starting with a letter).
    NoKey(String),
    /// The estimated declaration did not construct (it never fails for the fixed estimator).
    Declaration(String),
}

/// The claim a refusal is about, in refusal form: a `Computed` claim keyed `<observable>.field-time`, about the
/// requirement (its subject and references are BLAKE3 digests of the requirement's and the refusal's canonical text,
/// identities only), with form `NoUsefulBound { cause: Code(<the refusal code>) }`, numerics `NoClaim` and the
/// `Estimated` declaration `fchem:mr47` with unbounded dispersion. It states no value and carries no positive colour.
///
/// # Errors
/// [`RefusedClaimError`].
pub fn refused_claim(
    requirement: &Requirement,
    refusal: &RefusalValue,
) -> Result<ChemClaim<f64>, RefusedClaimError> {
    let observable = requirement
        .observables()
        .first()
        .map(|o| o.key.clone())
        .unwrap_or_default();
    let key = ClaimKey::new(&format!("{observable}.field-time"))
        .ok_or_else(|| RefusedClaimError::NoKey(observable.clone()))?;
    let requirement_text = requirement.render();
    let refusal_text = refusal.render();
    let digest = |text: &str| fs_blake3::hash_bytes(text.as_bytes()).0;
    let code = FchemCode::parse(refusal.code().as_str())
        .ok_or_else(|| RefusedClaimError::Declaration("the code is not canonical".into()))?;
    let mut evidence = Evidence::exact(0.0, ProvenanceHash(0));
    evidence.numerical = NumericalCertificate::no_claim();
    let declared = EstimatedDeclaration::new(Color::Estimated {
        estimator: "fchem:mr47".into(),
        dispersion: f64::INFINITY,
    })
    .map_err(|r| RefusedClaimError::Declaration(r.to_string()))?;
    Ok(ChemClaim::computed(
        ClaimParts {
            key,
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(digest(
                    &requirement_text,
                ))),
                checkpoint: None,
            },
            evidence,
            form: ClaimForm::NoUsefulBound {
                cause: RefusalCause::Code(code),
            },
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L1,
        },
        ModelSource::Rung(RungId::from_full_bytes(digest(&refusal_text))),
        RunReceiptRef::from_full_bytes(digest(&format!("{requirement_text}{refusal_text}"))),
        declared,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::plan::{
        CostBasis, CostEstimate, MeasureAction, ProtocolCitation, ProtocolId,
    };
    use super::super::plan_assembly::PlanDeclaration;
    use super::*;
    use fs_evidence::NumericalKind;

    fn req(horizon: &str, extra: &str) -> Requirement {
        Requirement::parse(&format!(
            "(task TASK-T-01 (mode bounds-only) (source \"q\") (horizon {horizon}) {extra} \
             (requirement (atom a (<= (obs probe_tack_work :after E) W_max))))"
        ))
        .unwrap()
    }

    fn declaration() -> PlanDeclaration {
        PlanDeclaration {
            steps: vec![MeasureAction {
                label: "probe tack".into(),
                protocols: vec![ProtocolCitation {
                    id: ProtocolId::parse("PROT-TACK-01").unwrap(),
                    control: None,
                }],
                cost: CostEstimate {
                    unit: "u".into(),
                    expected: Rational::ONE,
                    range: Some((Rational::ONE, Rational::integer(2))),
                    basis: CostBasis::Illustrative,
                },
            }],
            contingencies: Vec::new(),
        }
    }

    #[test]
    fn every_field_time_horizon_refuses_service_life_first() {
        for h in [
            "over-time",
            "never",
            "time-to-event",
            "(years 3)",
            "(months 18)",
        ] {
            for extra in [
                "",
                "(use-temperature-k 298.15) (tested-temperatures-k 358.15)",
            ] {
                let Screen::Refuse {
                    code,
                    what,
                    residual,
                } = screen(&req(h, extra))
                else {
                    panic!("{h} {extra} cleared");
                };
                assert_eq!(code, DurCode::ServiceLife, "{h} {extra}");
                assert!(what.starts_with("MR47 (E007)"), "{what}");
                assert_eq!(residual[0], field_time_residual());
                assert_eq!(residual.len(), if extra.is_empty() { 1 } else { 2 });
            }
        }
    }

    #[test]
    fn a_checkpoint_below_the_lowest_tested_temperature_refuses_below_tested_t() {
        let r = req(
            "(after-exposure E)",
            "(use-temperature-k 298.15) (tested-temperatures-k 383.15 358.15)",
        );
        let Screen::Refuse {
            code,
            what,
            residual,
        } = screen(&r)
        else {
            panic!("cleared");
        };
        assert_eq!(code, DurCode::BelowTestedT);
        assert!(
            what.contains("5963/20 K") && what.contains("7163/20 K"),
            "{what}"
        );
        assert_eq!(residual[0].cites, "C042; OPEN-OWN-12");
        // At or above the lowest tested temperature, or with either temperature unstated, MR47 clears.
        for extra in [
            "(use-temperature-k 358.15) (tested-temperatures-k 358.15)",
            "(use-temperature-k 400) (tested-temperatures-k 358.15)",
            "(use-temperature-k 298.15)",
            "(tested-temperatures-k 358.15)",
            "",
        ] {
            assert_eq!(
                screen(&req("(after-exposure E)", extra)),
                Screen::Clear,
                "{extra}"
            );
        }
    }

    #[test]
    fn decide_builds_the_value_with_the_assembled_fix_or_none() {
        let v = decide(&req("over-time", ""), &declaration())
            .unwrap()
            .unwrap();
        assert_eq!(v.code(), DurCode::ServiceLife);
        assert_eq!(v.fix().steps().len(), 1);
        assert_eq!(
            decide(&req("(after-exposure E)", ""), &declaration()),
            Ok(None)
        );
        let empty = PlanDeclaration {
            steps: Vec::new(),
            contingencies: Vec::new(),
        };
        assert_eq!(
            decide(&req("never", ""), &empty),
            Err(RefusalDefect::EmptyFix)
        );
    }

    #[test]
    fn the_refused_claim_states_no_value_and_carries_no_positive_colour() {
        let r = req("over-time", "");
        let v = decide(&r, &declaration()).unwrap().unwrap();
        let claim = refused_claim(&r, &v).unwrap();
        assert_eq!(claim.key().as_str(), "probe_tack_work.field-time");
        assert_eq!(claim.evidence().numerical.kind, NumericalKind::NoClaim);
        assert!(matches!(
            claim.form(),
            ClaimForm::NoUsefulBound { cause: RefusalCause::Code(c) } if c.as_str() == "FCHEM-DUR-SERVICE-LIFE"
        ));
        assert!(matches!(
            claim.declared().map(EstimatedDeclaration::colour),
            Some(Color::Estimated { .. })
        ));
        assert!(!claim.origin().is_measured());
        // The same requirement and refusal give the same claim identity.
        assert_eq!(refused_claim(&r, &v).unwrap().id(), claim.id());
    }
}
