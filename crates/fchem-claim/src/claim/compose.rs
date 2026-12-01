//! Composition on the ordered axes (§6.7; INV-CLM-04; NL-07): numerical kind, colour and ER rung compose to the
//! weakest load-bearing input, form survives only through declared maps, and authority is never inherited.
//!
//! Every input is load-bearing: there is no declaration that would let a caller drop a weak input from the minimum.
//! Grants and their intersection (BD-450), the §45.5 numerical and replay properties (BD-604), validity-domain
//! intersection and the joint uncertainty graph (M1) are not composed here.

use super::rung::{self, RungInputs};
use super::{
    ChemClaim, ClaimId, ClaimKey, ClaimParts, ClaimSubject, EstimatedDeclaration, EvidenceRung,
    MaturityLevel, QuantityKind,
};
use crate::evidence_bridge::ClaimValue;
use crate::form::ClaimForm;
use crate::origin::{ClaimOrigin, ModelSource, OriginClass};
use crate::refs::{FamilyRef, MonotoneMapRef, ProtocolRef, RunReceiptRef, RungId};
use fs_evidence::{Color, Evidence, IntervalOp, NumericalCertificate, NumericalKind};

/// One link of a contrast chain: an `AnchoredContrast` survives only with the same protocol, rung and family at every
/// link (§6.7 Form row).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContrastLink {
    pub protocol: ProtocolRef,
    pub rung: RungId,
    pub family: FamilyRef,
}

/// The map a composition step declares from its inputs to its output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormMap {
    /// A registered monotone map (INV-CLM-06).
    DeclaredMonotone(MonotoneMapRef),
    /// Any map not declared monotone.
    NonMonotone,
}

/// One input to a composition, read from a claim. Its fields are private: only [`ChemClaim::as_input`] builds one,
/// so a caller cannot present a stronger axis value than the claim it names.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositionInput {
    claim: Option<ClaimId>,
    origin: OriginClass,
    form: ClaimForm,
    numerical: NumericalKind,
    colour: Color,
    rung: Option<EvidenceRung>,
    in_domain: bool,
    link: Option<ContrastLink>,
}

impl<T: ClaimValue> ChemClaim<T> {
    /// This claim as a composition input; `link` is its contrast-chain link, if it is one.
    pub fn as_input(&self, link: Option<ContrastLink>) -> CompositionInput {
        CompositionInput {
            claim: Some(self.id),
            origin: self.origin.class(),
            form: self.form.clone(),
            numerical: self.evidence.numerical.kind,
            colour: self.colour_axis(),
            rung: self.rung.clone(),
            in_domain: self.evidence.model.in_domain,
            link,
        }
    }
}

impl CompositionInput {
    pub fn claim(&self) -> Option<ClaimId> {
        self.claim
    }

    pub fn origin(&self) -> OriginClass {
        self.origin
    }

    pub fn form(&self) -> &ClaimForm {
        &self.form
    }

    pub fn numerical(&self) -> NumericalKind {
        self.numerical
    }

    pub fn rung(&self) -> Option<&EvidenceRung> {
        self.rung.as_ref()
    }

    pub fn in_domain(&self) -> bool {
        self.in_domain
    }

    pub fn link(&self) -> Option<ContrastLink> {
        self.link
    }

    /// The input's colour on the ordered colour axis (its declaration, or Estimated with no spread claim).
    pub fn colour(&self) -> &Color {
        &self.colour
    }

    /// Any axis values, including positive colours and ER-E1/ER-V rungs that no M0 claim can hold: this crate's
    /// tests exercise the composition lattice beyond what M0 reaches.
    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_axes(
        origin: OriginClass,
        form: ClaimForm,
        numerical: NumericalKind,
        colour: Color,
        rung: Option<EvidenceRung>,
        in_domain: bool,
        link: Option<ContrastLink>,
    ) -> Self {
        Self {
            claim: None,
            origin,
            form,
            numerical,
            colour,
            rung,
            in_domain,
            link,
        }
    }
}

/// The step that composes: its model, run, own declaration and provider maturity, the declared map and the
/// fs-evidence interval operation, and the composite's key and subject.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositionStep {
    pub by: ModelSource,
    pub run: RunReceiptRef,
    /// The step model's own declared colour; folded into the composite, so the composite is always Estimated.
    pub declared: EstimatedDeclaration,
    pub provider_level: MaturityLevel,
    pub map: FormMap,
    pub interval_op: IntervalOp,
    pub key: ClaimKey,
    pub subject: ClaimSubject,
}

/// The step's own axis values.
pub(crate) struct StepAxes<'a> {
    pub(crate) colour: &'a Color,
    pub(crate) numerical: NumericalKind,
    pub(crate) in_domain: bool,
    pub(crate) provider_level: MaturityLevel,
    pub(crate) interval_op: IntervalOp,
    pub(crate) map: FormMap,
    pub(crate) proposed: &'a ClaimForm,
    /// The composite's own scoring record; `None` at M0 (ER-E1 records are M2), which caps the rung at ER-E0.
    pub(crate) own_record: Option<&'a EvidenceRung>,
}

/// What composition gives on each axis.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ComposedAxes {
    pub(crate) numerical: NumericalKind,
    /// The inputs' colours folded by fs-evidence `compose`, before the step's own declaration.
    pub(crate) inputs_colour: Option<Color>,
    pub(crate) colour: Color,
    pub(crate) form: ClaimForm,
    pub(crate) in_domain: bool,
    pub(crate) rung: EvidenceRung,
    pub(crate) origin: OriginClass,
}

/// Numerical kind: the weakest of Exact > Enclosure > Estimate > NoClaim (fs-evidence orders `NumericalKind` by
/// severity, so the weakest is the maximum); NoClaim absorbs.
pub(crate) fn weakest_numerical(
    kinds: impl IntoIterator<Item = NumericalKind>,
    step: NumericalKind,
) -> NumericalKind {
    kinds.into_iter().fold(step, Ord::max)
}

/// Colour: fs-evidence's `compose`, folded left; never reimplemented here.
pub(crate) fn fold_colours<'a>(
    colours: impl IntoIterator<Item = &'a Color>,
    op: IntervalOp,
) -> Option<Color> {
    colours.into_iter().fold(None, |acc, c| match acc {
        None => Some(c.clone()),
        Some(a) => Some(fs_evidence::compose(&a, c, op)),
    })
}

/// Form, only through declared maps (§6.7 Form row; OPEN-GYM-05 default for edit classes).
pub(crate) fn compose_form(
    inputs: &[CompositionInput],
    map: FormMap,
    proposed: &ClaimForm,
) -> ClaimForm {
    if let Some(refusal) = inputs.iter().find(|i| i.form.is_no_useful_bound()) {
        return refusal.form.clone();
    }
    let monotone = matches!(map, FormMap::DeclaredMonotone(_));
    let survives = match proposed {
        ClaimForm::Prior | ClaimForm::NoUsefulBound { .. } => true,
        ClaimForm::Absolute => inputs.iter().all(|i| matches!(i.form, ClaimForm::Absolute)),
        ClaimForm::Ordinal(o) => {
            monotone
                && inputs.len() == 1
                && matches!(&inputs[0].form, ClaimForm::Ordinal(i) if i.edit_class() == o.edit_class())
        }
        ClaimForm::AnchoredContrast { edit_class, .. } => {
            let link = inputs.first().and_then(|i| i.link);
            monotone
                && link.is_some()
                && inputs.iter().all(|i| {
                    matches!(&i.form, ClaimForm::AnchoredContrast { edit_class: e, .. } if e == edit_class)
                        && i.link == link
                })
        }
        // §6.7 declares no map that carries a mechanism preference; fail closed.
        ClaimForm::MechanismDiscrimination { .. } => false,
    };
    if survives {
        proposed.clone()
    } else {
        ClaimForm::Prior
    }
}

/// Every ordered axis at once. `compose` and this crate's property tests both run exactly this function.
pub(crate) fn compose_axes(inputs: &[CompositionInput], step: &StepAxes<'_>) -> ComposedAxes {
    let numerical = weakest_numerical(inputs.iter().map(|i| i.numerical), step.numerical);
    let inputs_colour = fold_colours(inputs.iter().map(|i| &i.colour), step.interval_op);
    let colour = match &inputs_colour {
        Some(c) => fs_evidence::compose(c, step.colour, step.interval_op),
        None => step.colour.clone(),
    };
    let form = compose_form(inputs, step.map, step.proposed);
    let in_domain = step.in_domain && inputs.iter().all(|i| i.in_domain);
    let declared_dispersion = match &colour {
        Color::Estimated { dispersion, .. } => Some(*dispersion),
        _ => None,
    };
    let derived = rung::derive(&RungInputs {
        numerical,
        no_useful_bound: form.is_no_useful_bound(),
        in_domain,
        declared_dispersion,
        quantity: QuantityKind::Empirical,
        provider_level: step.provider_level,
    })
    .unwrap_or(EvidenceRung::N);
    let cap = step.own_record.cloned().unwrap_or(EvidenceRung::E0);
    let ceiling = rung::weakest([&derived], cap);
    let rung = rung::weakest(inputs.iter().filter_map(|i| i.rung.as_ref()), ceiling);
    ComposedAxes {
        numerical,
        inputs_colour,
        colour,
        form,
        in_domain,
        rung,
        origin: OriginClass::Computed,
    }
}

/// Compose `inputs` through `step` into a `Computed` claim carrying `evidence`, the step's output envelope.
///
/// The envelope is weakened, never strengthened: its numerical kind becomes the composed kind (a NoClaim composite
/// carries the explicit no-claim certificate) and it is in domain only if every input is. The declaration is the
/// inputs' colours folded with the step's own, so it is always Estimated (NL-06). `proposed` survives only where
/// §6.7's form row allows, else the form is `Prior`; a `NoUsefulBound` input's refusal absorbs. The rung is the
/// minimum over the inputs, the composite's own derivation and ER-E0 (no own scoring record at M0). The origin is
/// `Computed { by, run }`: composition never manufactures an observation, and no authority is inherited.
pub fn compose<U: ClaimValue>(
    inputs: &[CompositionInput],
    step: &CompositionStep,
    mut evidence: Evidence<U>,
    proposed: ClaimForm,
) -> ChemClaim<U> {
    let step_colour = step.declared.colour();
    let axes = compose_axes(
        inputs,
        &StepAxes {
            colour: &step_colour,
            numerical: evidence.numerical.kind,
            in_domain: evidence.model.in_domain,
            provider_level: step.provider_level,
            interval_op: step.interval_op,
            map: step.map,
            proposed: &proposed,
            own_record: None,
        },
    );
    if axes.numerical == NumericalKind::NoClaim {
        evidence.numerical = NumericalCertificate::no_claim();
    } else {
        evidence.numerical.kind = axes.numerical;
    }
    evidence.model.in_domain = axes.in_domain;
    ChemClaim::assemble(
        ClaimParts {
            key: step.key.clone(),
            subject: step.subject,
            evidence,
            form: axes.form,
            quantity: QuantityKind::Empirical,
            provider_level: step.provider_level,
        },
        ClaimOrigin::Computed {
            by: step.by.clone(),
            run: step.run,
        },
        Some(EstimatedDeclaration::from_composition(axes.colour)),
        Some(axes.rung),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::{EditClassId, OrdinalForm, RefusalCause, SubjectRef};
    use crate::origin::IngestCapability;
    use crate::refs::{
        AnchorRef, CalibrationSplitRef, CandidateDesignRef, DatasetRef, ObservationRef,
        ScoreRecordRef,
    };
    use crate::test_support::{self, LogLine};
    use fs_evidence::{BoundInterval, NoUsefulBoundCause, ProvenanceHash, ValidityDomain};
    use std::time::Instant;

    fn subject() -> ClaimSubject {
        ClaimSubject {
            subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([1; 32])),
            checkpoint: None,
        }
    }

    fn est(d: f64) -> Color {
        Color::Estimated {
            estimator: format!("fchem:est-{}", d.to_bits()),
            dispersion: d,
        }
    }

    fn input(
        numerical: NumericalKind,
        colour: Color,
        rung: Option<EvidenceRung>,
    ) -> CompositionInput {
        CompositionInput::from_axes(
            OriginClass::Computed,
            ClaimForm::Absolute,
            numerical,
            colour,
            rung,
            true,
            None,
        )
    }

    fn step<'a>(colour: &'a Color, map: FormMap, proposed: &'a ClaimForm) -> StepAxes<'a> {
        StepAxes {
            colour,
            numerical: NumericalKind::Exact,
            in_domain: true,
            provider_level: MaturityLevel::L2,
            interval_op: IntervalOp::Add,
            map,
            proposed,
            own_record: None,
        }
    }

    fn ordinal(class: EditClassId) -> ClaimForm {
        ClaimForm::Ordinal(
            OrdinalForm::new(vec![(subject(), subject())], None, class, None).unwrap(),
        )
    }

    fn contrast(class: EditClassId) -> ClaimForm {
        ClaimForm::AnchoredContrast {
            anchor: AnchorRef::from_full_bytes([2; 32]),
            delta: Evidence::enclosed(1.0, 0.5, 1.5, ProvenanceHash(1)),
            band: BoundInterval::try_new(0.5, 1.5).unwrap(),
            edit_class: class,
        }
    }

    fn link(b: u8) -> ContrastLink {
        ContrastLink {
            protocol: ProtocolRef::from_full_bytes([b; 32]),
            rung: RungId::from_full_bytes([7; 32]),
            family: FamilyRef::from_full_bytes([8; 32]),
        }
    }

    fn with_form(form: ClaimForm, link: Option<ContrastLink>) -> CompositionInput {
        CompositionInput::from_axes(
            OriginClass::Computed,
            form,
            NumericalKind::Estimate,
            est(0.1),
            Some(EvidenceRung::E0),
            true,
            link,
        )
    }

    fn monotone() -> FormMap {
        FormMap::DeclaredMonotone(MonotoneMapRef::from_full_bytes([4; 32]))
    }

    fn log(stage: &str, outcome: String, started: Instant) -> String {
        LogLine {
            bead: "BD-047.05",
            journey: None,
            stage,
            inputs: test_support::inputs_of(stage),
            outcome,
            refusal: None,
            colour: Some("Estimated"),
            started,
        }
        .render()
    }

    #[test]
    fn ordered_axis_rows_on_hand_built_pairs() {
        let mut lines = Vec::new();
        let step_colour = est(0.01);
        let prior = ClaimForm::Prior;
        // Numerical kind: every ordered pair composes to the weaker; NoClaim absorbs.
        let kinds = [
            NumericalKind::Exact,
            NumericalKind::Enclosure,
            NumericalKind::Estimate,
            NumericalKind::NoClaim,
        ];
        for a in kinds {
            for b in kinds {
                let started = Instant::now();
                let axes = compose_axes(
                    &[input(a, est(0.1), None), input(b, est(0.1), None)],
                    &step(&step_colour, FormMap::NonMonotone, &prior),
                );
                assert_eq!(axes.numerical, a.max(b), "{a:?} + {b:?}");
                lines.push(log(
                    "compose/numerical/pair",
                    format!("\"{a:?}+{b:?}={:?}\"", axes.numerical),
                    started,
                ));
            }
        }
        // An Unstated load-bearing uncertainty: fs-matdb maps it to the no-claim certificate (query.rs:1474-1484), so
        // the input's kind is NoClaim and it absorbs even next to Exact inputs; the rung is ER-N (GR-0).
        let unstated = input(
            NumericalCertificate::no_claim().kind,
            est(0.1),
            Some(EvidenceRung::E0),
        );
        let axes = compose_axes(
            &[
                input(NumericalKind::Exact, est(0.1), Some(EvidenceRung::E0)),
                unstated,
            ],
            &step(&step_colour, FormMap::NonMonotone, &prior),
        );
        assert_eq!(
            (axes.numerical, axes.rung.clone()),
            (NumericalKind::NoClaim, EvidenceRung::N)
        );
        // Colour: fs-evidence compose never exceeds the weaker; Validated regimes intersect, disjoint ones demote with
        // infinite dispersion; Estimated absorbs with additive dispersion; the step's own Estimated is folded in.
        let validated = |lo: f64, hi: f64, d: &str| Color::Validated {
            regime: ValidityDomain::unconstrained().with("T", lo, hi),
            dataset: d.into(),
        };
        let both = fold_colours(
            [
                &validated(250.0, 350.0, "ds:a"),
                &validated(300.0, 400.0, "ds:b"),
            ],
            IntervalOp::Add,
        )
        .unwrap();
        assert!(
            matches!(&both, Color::Validated { regime, .. } if regime.bound("T") == Some((300.0, 350.0)))
        );
        let disjoint = fold_colours(
            [
                &validated(250.0, 260.0, "ds:a"),
                &validated(300.0, 400.0, "ds:b"),
            ],
            IntervalOp::Add,
        )
        .unwrap();
        assert!(
            matches!(disjoint, Color::Estimated { dispersion, .. } if dispersion.is_infinite())
        );
        let summed = compose_axes(
            &[
                input(NumericalKind::Estimate, est(0.1), None),
                input(NumericalKind::Estimate, est(0.25), None),
            ],
            &step(&step_colour, FormMap::NonMonotone, &prior),
        );
        assert!(
            matches!(summed.colour, Color::Estimated { dispersion, .. } if (dispersion - 0.36).abs() < 1e-12)
        );
        let positive_only = compose_axes(
            &[
                input(
                    NumericalKind::Exact,
                    Color::Verified { lo: 1.0, hi: 2.0 },
                    None,
                ),
                input(NumericalKind::Exact, validated(0.0, 1.0, "ds:c"), None),
            ],
            &step(&step_colour, FormMap::NonMonotone, &prior),
        );
        assert!(matches!(
            positive_only.inputs_colour,
            Some(Color::Validated { .. })
        ));
        assert!(
            matches!(positive_only.colour, Color::Estimated { .. }),
            "authority is never inherited"
        );
        lines.push(log(
            "compose/colour/rows",
            "\"validated-intersect,disjoint-demote,estimated-additive\"".into(),
            Instant::now(),
        ));
        // ER rung: minimum over inputs, capped at ER-E0 with no own scoring record, and at an own record when present.
        let e1 = EvidenceRung::E1 {
            blind_set: CalibrationSplitRef::from_full_bytes([3; 32]),
            score: ScoreRecordRef::from_full_bytes([4; 32]),
        };
        let v = EvidenceRung::V {
            regime: ValidityDomain::unconstrained().with("T", 0.0, 1.0),
            dataset: DatasetRef::from_full_bytes([5; 32]),
        };
        let high = [
            input(NumericalKind::Estimate, est(0.1), Some(v.clone())),
            input(NumericalKind::Estimate, est(0.1), Some(e1.clone())),
        ];
        assert_eq!(
            compose_axes(&high, &step(&step_colour, FormMap::NonMonotone, &prior)).rung,
            EvidenceRung::E0
        );
        let own = StepAxes {
            own_record: Some(&e1),
            ..step(&step_colour, FormMap::NonMonotone, &prior)
        };
        assert_eq!(
            compose_axes(&high, &own).rung.level(),
            super::super::RungLevel::E0,
            "derived ER-E0 still bounds it"
        );
        let low = [
            input(NumericalKind::Estimate, est(0.1), Some(v)),
            input(NumericalKind::Estimate, est(0.1), Some(EvidenceRung::N)),
        ];
        assert_eq!(
            compose_axes(&low, &step(&step_colour, FormMap::NonMonotone, &prior)).rung,
            EvidenceRung::N
        );
        lines.push(log(
            "compose/rung/rows",
            "\"min-over-inputs,cap-E0\"".into(),
            Instant::now(),
        ));
        test_support::emit("bd-047-05-axes.jsonl", &lines);
    }

    #[test]
    fn form_rows_monotone_nonmonotone_multi_input_link_edit_class_and_no_useful_bound() {
        let step_colour = est(0.01);
        let rs = EditClassId::RecipeStage;
        let run = |inputs: &[CompositionInput], map: FormMap, proposed: &ClaimForm| {
            compose_axes(inputs, &step(&step_colour, map, proposed)).form
        };
        // Ordinal: survives a declared monotone map from one Ordinal input of the same class; else Prior.
        let o = ordinal(rs);
        assert_eq!(run(&[with_form(o.clone(), None)], monotone(), &o), o);
        assert_eq!(
            run(&[with_form(o.clone(), None)], FormMap::NonMonotone, &o),
            ClaimForm::Prior
        );
        assert_eq!(
            run(
                &[with_form(o.clone(), None), with_form(o.clone(), None)],
                monotone(),
                &o
            ),
            ClaimForm::Prior
        );
        let other = ordinal(EditClassId::RouteSetpoint);
        assert_eq!(
            run(&[with_form(other, None)], monotone(), &o),
            ClaimForm::Prior,
            "across edit classes"
        );
        // AnchoredContrast: same protocol, rung and family at every link, one edit class, a declared map.
        let c = contrast(rs);
        let same = [
            with_form(c.clone(), Some(link(1))),
            with_form(c.clone(), Some(link(1))),
        ];
        assert_eq!(run(&same, monotone(), &c), c);
        let broken = [
            with_form(c.clone(), Some(link(1))),
            with_form(c.clone(), Some(link(2))),
        ];
        assert_eq!(
            run(&broken, monotone(), &c),
            ClaimForm::Prior,
            "protocol differs at one link"
        );
        assert_eq!(
            run(&[with_form(c.clone(), None)], monotone(), &c),
            ClaimForm::Prior,
            "no link declared"
        );
        let cross = [
            with_form(c.clone(), Some(link(1))),
            with_form(contrast(EditClassId::ComponentFraction), Some(link(1))),
        ];
        assert_eq!(
            run(&cross, monotone(), &c),
            ClaimForm::Prior,
            "across edit classes"
        );
        // NoUsefulBound absorbs whatever is proposed.
        let nub = ClaimForm::NoUsefulBound {
            cause: RefusalCause::Upstream(NoUsefulBoundCause::DomainExit),
        };
        let absorbed = compose_axes(
            &[with_form(o.clone(), None), with_form(nub.clone(), None)],
            &step(&step_colour, monotone(), &ClaimForm::Absolute),
        );
        assert_eq!((absorbed.form, absorbed.rung), (nub, EvidenceRung::N));
        // Absolute needs Absolute inputs; a mechanism preference is not carried by any declared map.
        assert_eq!(
            run(
                &[with_form(ClaimForm::Prior, None)],
                monotone(),
                &ClaimForm::Absolute
            ),
            ClaimForm::Prior
        );
        let mech = ClaimForm::MechanismDiscrimination {
            hypotheses: vec![],
            llr: Evidence::exact(0.0, ProvenanceHash(0)),
            markers: vec![],
        };
        assert_eq!(
            run(&[with_form(mech.clone(), None)], monotone(), &mech),
            ClaimForm::Prior
        );
    }

    #[test]
    fn compose_builds_a_computed_estimated_composite_that_never_outranks_its_inputs() {
        let capability = IngestCapability::issue_for_crate_tests();
        let parts = |numerical: NumericalCertificate| ClaimParts {
            key: ClaimKey::new("latent-heat.dsc").unwrap(),
            subject: subject(),
            evidence: Evidence {
                numerical,
                ..Evidence::exact(200.0, ProvenanceHash(9))
            },
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        };
        let declared = |d: f64| EstimatedDeclaration::new(est(d)).unwrap();
        let computed = ChemClaim::computed(
            parts(NumericalCertificate::estimate(190.0, 210.0)),
            ModelSource::Rung(RungId::from_full_bytes([1; 32])),
            RunReceiptRef::from_full_bytes([2; 32]),
            declared(0.05),
        );
        let measured = capability.measured_claim(
            parts(NumericalCertificate::estimate(195.0, 205.0)),
            ObservationRef::from_full_bytes([3; 32]),
            Some(declared(0.02)),
        );
        assert_eq!(computed.rung(), Some(&EvidenceRung::E0));
        let step = CompositionStep {
            by: ModelSource::Rung(RungId::from_full_bytes([5; 32])),
            run: RunReceiptRef::from_full_bytes([6; 32]),
            declared: declared(0.01),
            provider_level: MaturityLevel::L2,
            map: FormMap::NonMonotone,
            interval_op: IntervalOp::Add,
            key: ClaimKey::new("latent-budget.composite").unwrap(),
            subject: subject(),
        };
        // The step claims Exact numerics; the composite is weakened to its weakest input's Estimate.
        let composite = compose(
            &[computed.as_input(None), measured.as_input(None)],
            &step,
            Evidence::exact(60.0, ProvenanceHash(1)),
            ClaimForm::Absolute,
        );
        assert_eq!(composite.numerical_kind(), NumericalKind::Estimate);
        assert_eq!(
            composite.origin().class(),
            OriginClass::Computed,
            "a Measured input never makes a Measured composite"
        );
        assert!((composite.declared().unwrap().dispersion() - 0.08).abs() < 1e-12);
        assert_eq!(composite.rung(), Some(&EvidenceRung::E0));
        assert_eq!(composite.form(), &ClaimForm::Absolute);
        // An undeclared Measured input (no stated spread) composes as Estimated with no spread claim: ER-N.
        let undeclared = capability.measured_claim(
            parts(NumericalCertificate::estimate(195.0, 205.0)),
            ObservationRef::from_full_bytes([4; 32]),
            None,
        );
        let weak = compose(
            &[computed.as_input(None), undeclared.as_input(None)],
            &step,
            Evidence::exact(60.0, ProvenanceHash(1)),
            ClaimForm::Absolute,
        );
        assert!(weak.declared().unwrap().dispersion().is_infinite());
        assert_eq!(weak.rung(), Some(&EvidenceRung::N));
        // An Unstated (NoClaim) input makes the composite's envelope the explicit no-claim certificate.
        let unstated = ChemClaim::computed(
            parts(NumericalCertificate::no_claim()),
            ModelSource::Rung(RungId::from_full_bytes([1; 32])),
            RunReceiptRef::from_full_bytes([2; 32]),
            declared(0.05),
        );
        let none = compose(
            &[computed.as_input(None), unstated.as_input(None)],
            &step,
            Evidence::exact(60.0, ProvenanceHash(1)),
            ClaimForm::Absolute,
        );
        assert_eq!(none.evidence().numerical, NumericalCertificate::no_claim());
        assert_eq!(none.rung(), Some(&EvidenceRung::N));
        // A composite round-trips, and its stored rung is accepted as at or below its own derivation.
        assert_eq!(
            ChemClaim::<f64>::decode(&composite.encode()).unwrap(),
            composite
        );
    }
}
