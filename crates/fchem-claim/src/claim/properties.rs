//! G-CLM-03's ordered-axis and provenance arms (BD-047.07), the INV-CLM-05 property beside them, and the metamorphic
//! weakening relation (BD-047.08).
//!
//! They run in-crate because the full lattice (positive colours, ER-E1 and ER-V rungs) and `Measured` leaves are
//! reachable only through crate-private doors (`CompositionInput::from_axes`, the test-only ingest capability). Every
//! honest arm runs the production functions (`compose`, `compose_axes`, `OrdinalForm::new`); every planted defect is
//! the production function with exactly one output perturbed, and the same checker must catch it.
//!
//! Green does NOT prove: the grant arms (BD-450), NL-70 (BD-459, M2), `fchem-packs lint` enforcement of NL-01, NL-02,
//! NL-04 and NL-08 (BD-052), any arithmetic on values (the arms check order and provenance, not numbers), or that a
//! registry `gate_evidence` row exists (no M0 registry, ledger or `xtask check-color` exists yet).

use super::compose::{
    ComposedAxes, CompositionInput, CompositionStep, ContrastLink, FormMap, StepAxes, compose,
    compose_axes,
};
use super::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, EvidenceRung, MaturityLevel,
    QuantityKind, RungLevel,
};
use crate::form::{
    ClaimForm, ClaimSubject, EditClassId, FchemCode, FlipCalibrationReceipt, OrdinalForm, Prob,
    RefusalCause, SubjectRef,
};
use crate::origin::{FitterVersion, IngestCapability, ModelSource, OriginClass};
use crate::refs::{
    AnchorRef, CalibrationReceiptRef, CalibrationSplitRef, CandidateDesignRef, DatasetRef,
    FamilyRef, MechanismId, ModelCardRef, MonotoneMapRef, ObservationRef, ProtocolRef,
    RunReceiptRef, RungId, ScoreRecordRef, SpecimenRef, StateCheckpointRef, StudyId,
};
use crate::refusal::RefusalCode;
use crate::test_support::{self, LogLine, Rng};
use fs_evidence::{
    BoundInterval, Color, Evidence, IntervalOp, NoUsefulBoundCause, NumericalCertificate,
    NumericalKind, ProvenanceHash, ValidityDomain,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const DAGS: u64 = 100_000;
const ORDINALS: u64 = 100_000;
const METAMORPHIC_PER_AXIS: u64 = 10_000;
/// RULE 1.1: at most 8 threads.
const THREADS: u64 = 8;
/// A planted defect must be caught within this many sequential cases.
const PLANTED_BUDGET: u64 = 20_000;
const KINDS: [NumericalKind; 4] = [
    NumericalKind::Exact,
    NumericalKind::Enclosure,
    NumericalKind::Estimate,
    NumericalKind::NoClaim,
];
const OPS: [IntervalOp; 3] = [IntervalOp::Add, IntervalOp::Mul, IntervalOp::Hull];
const ORIGINS: [OriginClass; 3] = [
    OriginClass::Computed,
    OriginClass::Calibrated,
    OriginClass::Measured,
];

// ---------------------------------------------------------------------------------------------------------------
// Generators.

fn certificate(rng: &mut Rng, kind: NumericalKind) -> NumericalCertificate {
    let lo = rng.below(100) as f64;
    let hi = lo + 1.0 + rng.below(10) as f64;
    match kind {
        NumericalKind::Exact => NumericalCertificate::exact(lo),
        NumericalKind::Enclosure => NumericalCertificate::enclosure(lo, hi),
        NumericalKind::Estimate => NumericalCertificate::estimate(lo, hi),
        NumericalKind::NoClaim => NumericalCertificate::no_claim(),
    }
}

fn dispersion(rng: &mut Rng) -> f64 {
    match rng.below(6) {
        0 => 0.0,
        1 => f64::INFINITY,
        _ => (1 + rng.below(500)) as f64 / 1000.0,
    }
}

fn estimated(rng: &mut Rng) -> Color {
    Color::Estimated {
        estimator: format!("fchem:est-{}", rng.below(32)),
        dispersion: dispersion(rng),
    }
}

fn regime(rng: &mut Rng) -> ValidityDomain {
    let mut domain = ValidityDomain::unconstrained();
    for axis in ["T", "P", "w"] {
        if domain.bounds().is_empty() || rng.chance(40) {
            let lo = rng.below(100) as f64;
            domain = domain.with(axis, lo, lo + 1.0 + rng.below(100) as f64);
        }
    }
    domain
}

fn verified(rng: &mut Rng) -> Color {
    let lo = 1.0 + rng.below(100) as f64;
    Color::Verified {
        lo,
        hi: lo + 1.0 + rng.below(50) as f64,
    }
}

fn validated(rng: &mut Rng) -> Color {
    Color::Validated {
        regime: regime(rng),
        dataset: format!("fchem:dataset:ds-{}", rng.below(8)),
    }
}

/// Any colour of the lattice: Verified, Validated or Estimated.
fn any_colour(rng: &mut Rng) -> Color {
    match rng.below(3) {
        0 => verified(rng),
        1 => validated(rng),
        _ => estimated(rng),
    }
}

fn e1(rng: &mut Rng) -> EvidenceRung {
    EvidenceRung::E1 {
        blind_set: CalibrationSplitRef::from_full_bytes(rng.bytes32()),
        score: ScoreRecordRef::from_full_bytes(rng.bytes32()),
    }
}

fn v(rng: &mut Rng) -> EvidenceRung {
    EvidenceRung::V {
        regime: regime(rng),
        dataset: DatasetRef::from_full_bytes(rng.bytes32()),
    }
}

fn some_rung(rng: &mut Rng) -> EvidenceRung {
    match rng.below(4) {
        0 => EvidenceRung::N,
        1 => EvidenceRung::E0,
        2 => e1(rng),
        _ => v(rng),
    }
}

/// Any rung, or none (a definitional quantity).
fn any_rung(rng: &mut Rng) -> Option<EvidenceRung> {
    rng.chance(80).then(|| some_rung(rng))
}

fn subject(rng: &mut Rng) -> ClaimSubject {
    ClaimSubject {
        subject: if rng.chance(50) {
            SubjectRef::Design(CandidateDesignRef::from_full_bytes(rng.bytes32()))
        } else {
            SubjectRef::Specimen(SpecimenRef::from_full_bytes(rng.bytes32()))
        },
        checkpoint: rng
            .chance(30)
            .then(|| StateCheckpointRef::from_full_bytes(rng.bytes32())),
    }
}

/// Two protocols, so a chain's links agree often and disagree often.
fn link(rng: &mut Rng) -> ContrastLink {
    ContrastLink {
        protocol: ProtocolRef::from_full_bytes([1 + rng.below(2) as u8; 32]),
        rung: RungId::from_full_bytes([7; 32]),
        family: FamilyRef::from_full_bytes([8; 32]),
    }
}

/// Any form; two edit classes, so same-class chains are common. `NoUsefulBound` is rare, so it does not absorb
/// every deep DAG.
fn form(rng: &mut Rng) -> ClaimForm {
    let class = rng.pick(&EditClassId::ALL[..2]);
    match rng.below(40) {
        0 => ClaimForm::NoUsefulBound {
            cause: RefusalCause::Upstream(NoUsefulBoundCause::DomainExit),
        },
        1 => ClaimForm::NoUsefulBound {
            cause: RefusalCause::Code(
                FchemCode::parse("FCHEM-DUR-OUT-OF-HORIZON").expect("well-formed code"),
            ),
        },
        2..=9 => ClaimForm::Prior,
        10..=19 => ClaimForm::Absolute,
        20..=27 => ClaimForm::Ordinal(
            OrdinalForm::new(vec![(subject(rng), subject(rng))], None, class, None)
                .expect("no flip constructs"),
        ),
        28..=35 => ClaimForm::AnchoredContrast {
            anchor: AnchorRef::from_full_bytes([3; 32]),
            delta: Evidence::enclosed(1.0, 0.5, 1.5, ProvenanceHash(1)),
            band: BoundInterval::try_new(0.5, 1.5).expect("ordered band"),
            edit_class: class,
        },
        _ => ClaimForm::MechanismDiscrimination {
            hypotheses: vec![MechanismId::from_full_bytes([5; 32])],
            llr: Evidence::exact(0.5, ProvenanceHash(2)),
            markers: Vec::new(),
        },
    }
}

fn map(rng: &mut Rng) -> FormMap {
    if rng.chance(60) {
        FormMap::DeclaredMonotone(MonotoneMapRef::from_full_bytes([4; 32]))
    } else {
        FormMap::NonMonotone
    }
}

fn model_source(rng: &mut Rng) -> ModelSource {
    match rng.below(3) {
        0 => ModelSource::Rung(RungId::from_full_bytes(rng.bytes32())),
        1 => ModelSource::Fitter {
            study: StudyId::from_full_bytes(rng.bytes32()),
            version: FitterVersion(rng.below(9) as u32),
        },
        _ => ModelSource::FittedCard(ModelCardRef::from_full_bytes(rng.bytes32())),
    }
}

fn declaration(rng: &mut Rng) -> EstimatedDeclaration {
    EstimatedDeclaration::new(estimated(rng)).expect("a generated Estimated colour is well formed")
}

/// The step of a core composition: its own Estimated colour (as every real step declares), numerical kind, domain,
/// maturity, interval operation, map, proposed form and, sometimes, an own ER-E1 scoring record.
struct Step {
    colour: Color,
    numerical: NumericalKind,
    in_domain: bool,
    provider_level: MaturityLevel,
    interval_op: IntervalOp,
    map: FormMap,
    proposed: ClaimForm,
    own_record: Option<EvidenceRung>,
}

impl Step {
    fn generate(rng: &mut Rng) -> Self {
        Self {
            colour: estimated(rng),
            numerical: rng.pick(&KINDS),
            in_domain: rng.chance(95),
            provider_level: rng.pick(&MaturityLevel::ALL),
            interval_op: rng.pick(&OPS),
            map: map(rng),
            proposed: form(rng),
            own_record: rng.chance(20).then(|| e1(rng)),
        }
    }

    fn axes(&self) -> StepAxes<'_> {
        StepAxes {
            colour: &self.colour,
            numerical: self.numerical,
            in_domain: self.in_domain,
            provider_level: self.provider_level,
            interval_op: self.interval_op,
            map: self.map,
            proposed: &self.proposed,
            own_record: self.own_record.as_ref(),
        }
    }
}

fn core_leaf(rng: &mut Rng) -> CompositionInput {
    let origin = rng.pick(&ORIGINS);
    let form = form(rng);
    let numerical = rng.pick(&KINDS);
    let colour = any_colour(rng);
    let rung = any_rung(rng);
    let in_domain = rng.chance(90);
    let link = rng.chance(50).then(|| link(rng));
    CompositionInput::from_axes(origin, form, numerical, colour, rung, in_domain, link)
}

// ---------------------------------------------------------------------------------------------------------------
// Description, checking and shrinking.

fn dispersion_of(colour: &Color) -> Option<f64> {
    match colour {
        Color::Estimated { dispersion, .. } => Some(*dispersion),
        _ => None,
    }
}

fn colour_text(colour: &Color) -> String {
    match colour {
        Color::Verified { lo, hi } => format!("Verified[{lo},{hi}]"),
        Color::Validated { dataset, .. } => format!("Validated({dataset})"),
        Color::Estimated { dispersion, .. } => format!("Estimated({dispersion})"),
    }
}

fn rung_text(rung: Option<&EvidenceRung>) -> &'static str {
    rung.map_or("none", |r| r.level().as_str())
}

fn describe(input: &CompositionInput) -> String {
    format!(
        "{{origin:{},form:{},num:{:?},colour:{},rung:{},in_domain:{}}}",
        input.origin().as_str(),
        input.form().name(),
        input.numerical(),
        colour_text(input.colour()),
        rung_text(input.rung()),
        input.in_domain()
    )
}

fn describe_axes(axes: &ComposedAxes) -> String {
    format!(
        "{{origin:{},form:{},num:{:?},inputs_colour:{},colour:{},rung:{},in_domain:{}}}",
        axes.origin.as_str(),
        axes.form.name(),
        axes.numerical,
        axes.inputs_colour
            .as_ref()
            .map_or("none".to_owned(), colour_text),
        colour_text(&axes.colour),
        axes.rung.level().as_str(),
        axes.in_domain
    )
}

fn describe_step(step: &Step) -> String {
    format!(
        "{{colour:{},num:{:?},in_domain:{},level:{:?},op:{:?},map:{},proposed:{},own_record:{}}}",
        colour_text(&step.colour),
        step.numerical,
        step.in_domain,
        step.provider_level,
        step.interval_op,
        if matches!(step.map, FormMap::NonMonotone) {
            "non-monotone"
        } else {
            "monotone"
        },
        step.proposed.name(),
        rung_text(step.own_record.as_ref())
    )
}

/// The first ordered-axis or provenance violation of `composed` against its direct inputs, as (axis, detail).
/// Checking every node against its direct inputs bounds it by every ancestor, since the order is transitive.
fn core_violation(
    inputs: &[CompositionInput],
    composed: &ComposedAxes,
) -> Option<(&'static str, String)> {
    if composed.origin == OriginClass::Measured {
        return Some(("origin", "a composite carries a Measured origin".to_owned()));
    }
    for (k, input) in inputs.iter().enumerate() {
        if composed.numerical < input.numerical() {
            return Some((
                "numerical",
                format!(
                    "composite {:?} is stronger than input {k}'s {:?}",
                    composed.numerical,
                    input.numerical()
                ),
            ));
        }
        for (what, colour) in [
            ("colour", Some(&composed.colour)),
            ("inputs colour", composed.inputs_colour.as_ref()),
        ] {
            let Some(colour) = colour else { continue };
            if colour.rank() > input.colour().rank() {
                return Some((
                    "colour",
                    format!(
                        "{what} {} outranks input {k}'s {}",
                        colour_text(colour),
                        colour_text(input.colour())
                    ),
                ));
            }
            if let (Some(dc), Some(di)) = (dispersion_of(colour), dispersion_of(input.colour()))
                && dc < di
            {
                return Some((
                    "colour",
                    format!("{what} dispersion {dc} is below input {k}'s {di}"),
                ));
            }
        }
        if let Some(r) = input.rung()
            && composed.rung.level() > r.level()
        {
            return Some((
                "rung",
                format!(
                    "composite {} is above input {k}'s {}",
                    composed.rung.level().as_str(),
                    r.level().as_str()
                ),
            ));
        }
        if composed.in_domain && !input.in_domain() {
            return Some((
                "domain",
                format!("composite in domain although input {k} is not"),
            ));
        }
        if input.form().is_no_useful_bound() && !composed.form.is_no_useful_bound() {
            return Some((
                "form",
                format!(
                    "input {k}'s NoUsefulBound did not absorb ({})",
                    composed.form.name()
                ),
            ));
        }
    }
    None
}

/// Greedily drop items while `still_fails` holds: the smallest failing fan-in this pass finds.
fn shrink<T: Clone>(mut items: Vec<T>, still_fails: impl Fn(&[T]) -> bool) -> Vec<T> {
    let mut k = 0;
    while k < items.len() && items.len() > 1 {
        let mut fewer = items.clone();
        fewer.remove(k);
        if still_fails(&fewer) {
            items = fewer;
        } else {
            k += 1;
        }
    }
    items
}

#[derive(Default)]
struct Coverage {
    composites: AtomicU64,
    numerical_spread: AtomicU64,
    colour_spread: AtomicU64,
    rung_spread: AtomicU64,
    measured_input: AtomicU64,
    no_useful_bound_input: AtomicU64,
    decoded: AtomicU64,
}

impl Coverage {
    fn bump(counter: &AtomicU64, yes: bool) {
        if yes {
            counter.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn record(
        &self,
        numerical: &[NumericalKind],
        colours: &[(u8, Option<u64>)],
        rungs: &[RungLevel],
        measured: bool,
        nub: bool,
    ) {
        Self::bump(&self.composites, true);
        Self::bump(
            &self.numerical_spread,
            numerical.iter().any(|k| *k != numerical[0]),
        );
        Self::bump(
            &self.colour_spread,
            colours.iter().any(|c| *c != colours[0]),
        );
        Self::bump(&self.rung_spread, rungs.iter().any(|r| *r != rungs[0]));
        Self::bump(&self.measured_input, measured);
        Self::bump(&self.no_useful_bound_input, nub);
    }

    fn json(&self) -> String {
        let get = |c: &AtomicU64| c.load(Ordering::Relaxed);
        format!(
            "{{\"composites\":{},\"numerical_spread\":{},\"colour_spread\":{},\"rung_spread\":{},\"measured_input\":{},\"no_useful_bound_input\":{},\"decoded\":{}}}",
            get(&self.composites),
            get(&self.numerical_spread),
            get(&self.colour_spread),
            get(&self.rung_spread),
            get(&self.measured_input),
            get(&self.no_useful_bound_input),
            get(&self.decoded)
        )
    }

    fn assert_non_vacuous(&self) {
        for (name, counter) in [
            ("numerical spread", &self.numerical_spread),
            ("colour spread", &self.colour_spread),
            ("rung spread", &self.rung_spread),
            ("measured input", &self.measured_input),
            ("no-useful-bound input", &self.no_useful_bound_input),
        ] {
            assert!(
                counter.load(Ordering::Relaxed) > 1_000,
                "the generator rarely exercises {name}: {}",
                self.json()
            );
        }
    }
}

/// The inputs' rung levels (inputs without a rung impose none); a lone `ER-N` stands in when no input has one.
fn rung_levels(levels: impl Iterator<Item = RungLevel>) -> Vec<RungLevel> {
    let levels: Vec<RungLevel> = levels.collect();
    if levels.is_empty() {
        vec![RungLevel::N]
    } else {
        levels
    }
}

fn colour_key(colour: &Color) -> (u8, Option<u64>) {
    (colour.rank() as u8, dispersion_of(colour).map(f64::to_bits))
}

// ---------------------------------------------------------------------------------------------------------------
// Arm B: the core lattice, every colour and rung.

type CoreRule = fn(&[CompositionInput], &StepAxes<'_>) -> ComposedAxes;

/// One random provenance DAG of 2–64 nodes with fan-in up to 8 under `rule`; the first violation, shrunk.
fn core_dag(seed: u64, rule: CoreRule, coverage: &Coverage) -> Option<(&'static str, String)> {
    let mut rng = Rng::new(seed);
    let n = 2 + rng.index(63);
    let mut nodes: Vec<CompositionInput> = Vec::with_capacity(n);
    for idx in 0..n {
        let composite = idx > 0 && (idx == n - 1 || rng.chance(60));
        if !composite {
            nodes.push(core_leaf(&mut rng));
            continue;
        }
        let fan_in = 1 + rng.index(idx.min(8));
        let mut picks: Vec<usize> = Vec::with_capacity(fan_in);
        while picks.len() < fan_in {
            let p = rng.index(idx);
            if !picks.contains(&p) {
                picks.push(p);
            }
        }
        let inputs: Vec<CompositionInput> = picks.iter().map(|&p| nodes[p].clone()).collect();
        let step = Step::generate(&mut rng);
        let composed = rule(&inputs, &step.axes());
        coverage.record(
            &inputs
                .iter()
                .map(CompositionInput::numerical)
                .collect::<Vec<_>>(),
            &inputs
                .iter()
                .map(|i| colour_key(i.colour()))
                .collect::<Vec<_>>(),
            &rung_levels(
                inputs
                    .iter()
                    .filter_map(|i| i.rung().map(EvidenceRung::level)),
            ),
            inputs.iter().any(|i| i.origin() == OriginClass::Measured),
            inputs.iter().any(|i| i.form().is_no_useful_bound()),
        );
        if let Some((axis, _)) = core_violation(&inputs, &composed) {
            let shrunk = shrink(inputs, |sub| {
                core_violation(sub, &rule(sub, &step.axes())).is_some_and(|(a, _)| a == axis)
            });
            let shrunk_composed = rule(&shrunk, &step.axes());
            let (_, detail) =
                core_violation(&shrunk, &shrunk_composed).expect("the shrunk case still fails");
            return Some((
                axis,
                format!(
                    "seed {seed}: node {idx} of {n} (inputs {picks:?}), axis {axis}: {detail}\n  shrunk DAG: [{}] -> step {} -> composite {}",
                    shrunk.iter().map(describe).collect::<Vec<_>>().join(", "),
                    describe_step(&step),
                    describe_axes(&shrunk_composed)
                ),
            ));
        }
        let link = matches!(composed.form, ClaimForm::AnchoredContrast { .. })
            .then(|| inputs[0].link())
            .flatten();
        nodes.push(CompositionInput::from_axes(
            composed.origin,
            composed.form,
            composed.numerical,
            composed.colour,
            Some(composed.rung),
            composed.in_domain,
            link,
        ));
    }
    None
}

// ---------------------------------------------------------------------------------------------------------------
// Arm A: real claims through `ChemClaim` constructors and `compose`.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ClaimRule {
    Honest,
    /// Planted: the composite is recorded as an observation (a Computed ancestor yields Measured).
    ComputedYieldsMeasured,
    /// Planted: the composite keeps its strongest input's numerical certificate.
    StrongestNumerical,
}

fn claim_leaf(rng: &mut Rng, capability: &IngestCapability) -> ChemClaim<f64> {
    let kind = rng.pick(&KINDS);
    let mut evidence = Evidence::exact(rng.below(1000) as f64, ProvenanceHash(rng.next_u64()));
    evidence.numerical = certificate(rng, kind);
    evidence.model.in_domain = rng.chance(90);
    let parts = ClaimParts {
        key: ClaimKey::new("latent-heat.dsc").expect("valid key"),
        subject: subject(rng),
        evidence,
        form: form(rng),
        quantity: if rng.chance(20) {
            QuantityKind::Definitional
        } else {
            QuantityKind::Empirical
        },
        provider_level: rng.pick(&MaturityLevel::ALL),
    };
    let run = RunReceiptRef::from_full_bytes(rng.bytes32());
    match rng.below(3) {
        0 => ChemClaim::computed(parts, model_source(rng), run, declaration(rng)),
        1 => ChemClaim::calibrated(
            parts,
            model_source(rng),
            run,
            CalibrationSplitRef::from_full_bytes(rng.bytes32()),
            declaration(rng),
        ),
        _ => {
            let declared = rng.chance(50).then(|| declaration(rng));
            capability.measured_claim(
                parts,
                ObservationRef::from_full_bytes(rng.bytes32()),
                declared,
            )
        }
    }
}

fn parts_of(claim: &ChemClaim<f64>) -> ClaimParts<f64> {
    ClaimParts {
        key: claim.key().clone(),
        subject: *claim.subject(),
        evidence: claim.evidence().clone(),
        form: claim.form().clone(),
        quantity: claim.quantity(),
        provider_level: claim.provider_level(),
    }
}

fn apply(
    rule: ClaimRule,
    inputs: &[(&ChemClaim<f64>, Option<ContrastLink>)],
    step: &CompositionStep,
    evidence: Evidence<f64>,
    proposed: ClaimForm,
    capability: &IngestCapability,
) -> ChemClaim<f64> {
    let as_inputs: Vec<CompositionInput> = inputs.iter().map(|(c, l)| c.as_input(*l)).collect();
    let honest = compose(&as_inputs, step, evidence, proposed);
    match rule {
        ClaimRule::Honest => honest,
        ClaimRule::ComputedYieldsMeasured => capability.measured_claim(
            parts_of(&honest),
            ObservationRef::from_full_bytes([0xaa; 32]),
            honest.declared().cloned(),
        ),
        ClaimRule::StrongestNumerical => {
            let mut parts = parts_of(&honest);
            if let Some(strongest) = inputs
                .iter()
                .map(|(c, _)| c)
                .min_by_key(|c| c.numerical_kind())
            {
                parts.evidence.numerical = strongest.evidence().numerical;
            }
            ChemClaim::assemble(
                parts,
                honest.origin().clone(),
                honest.declared().cloned(),
                honest.rung().cloned(),
            )
        }
    }
}

fn describe_claim(claim: &ChemClaim<f64>) -> String {
    format!(
        "{{id:{},origin:{},form:{},num:{:?},colour:{},rung:{},in_domain:{}}}",
        &claim.id().display()[..20],
        claim.origin().class().as_str(),
        claim.form().name(),
        claim.numerical_kind(),
        colour_text(&claim.colour_axis()),
        rung_text(claim.rung()),
        claim.evidence().model.in_domain
    )
}

fn claim_violation(
    inputs: &[&ChemClaim<f64>],
    composite: &ChemClaim<f64>,
) -> Option<(&'static str, String)> {
    if composite.origin().class() != OriginClass::Computed {
        return Some((
            "origin",
            format!(
                "a composite of {} inputs carries origin {}",
                inputs.len(),
                composite.origin().class().as_str()
            ),
        ));
    }
    let Some(declared) = composite.declared() else {
        return Some(("colour", "a composite carries no declaration".to_owned()));
    };
    for (k, input) in inputs.iter().enumerate() {
        if composite.numerical_kind() < input.numerical_kind() {
            return Some((
                "numerical",
                format!(
                    "composite {:?} is stronger than input {k}'s {:?}",
                    composite.numerical_kind(),
                    input.numerical_kind()
                ),
            ));
        }
        let colour = input.colour_axis();
        if composite.colour_axis().rank() > colour.rank() {
            return Some((
                "colour",
                format!("composite outranks input {k}'s {}", colour_text(&colour)),
            ));
        }
        if let Some(di) = dispersion_of(&colour)
            && declared.dispersion() < di
        {
            return Some((
                "colour",
                format!(
                    "composite dispersion {} is below input {k}'s {di}",
                    declared.dispersion()
                ),
            ));
        }
        if let Some(r) = input.rung()
            && composite.rung().is_none_or(|c| c.level() > r.level())
        {
            return Some((
                "rung",
                format!(
                    "composite {} is above input {k}'s {}",
                    rung_text(composite.rung()),
                    r.level().as_str()
                ),
            ));
        }
        if composite.evidence().model.in_domain && !input.evidence().model.in_domain {
            return Some((
                "domain",
                format!("composite in domain although input {k} is not"),
            ));
        }
        if input.form().is_no_useful_bound() && !composite.form().is_no_useful_bound() {
            return Some(("form", format!("input {k}'s NoUsefulBound did not absorb")));
        }
    }
    None
}

fn claim_step(rng: &mut Rng) -> CompositionStep {
    CompositionStep {
        by: model_source(rng),
        run: RunReceiptRef::from_full_bytes(rng.bytes32()),
        declared: declaration(rng),
        provider_level: rng.pick(&MaturityLevel::ALL),
        map: map(rng),
        interval_op: rng.pick(&OPS),
        key: ClaimKey::new("composite.dag").expect("valid key"),
        subject: subject(rng),
    }
}

fn claim_dag(seed: u64, rule: ClaimRule, coverage: &Coverage) -> Option<(&'static str, String)> {
    let capability = IngestCapability::issue_for_crate_tests();
    let mut rng = Rng::new(seed);
    let n = 2 + rng.index(63);
    let mut nodes: Vec<ChemClaim<f64>> = Vec::with_capacity(n);
    for idx in 0..n {
        let composite = idx > 0 && (idx == n - 1 || rng.chance(60));
        if !composite {
            nodes.push(claim_leaf(&mut rng, &capability));
            continue;
        }
        let fan_in = 1 + rng.index(idx.min(8));
        let mut picks: Vec<(usize, Option<ContrastLink>)> = Vec::with_capacity(fan_in);
        while picks.len() < fan_in {
            let p = rng.index(idx);
            if !picks.iter().any(|(q, _)| *q == p) {
                let l = rng.chance(50).then(|| link(&mut rng));
                picks.push((p, l));
            }
        }
        let step = claim_step(&mut rng);
        let mut evidence = Evidence::exact(rng.below(1000) as f64, ProvenanceHash(rng.next_u64()));
        let kind = rng.pick(&KINDS);
        evidence.numerical = certificate(&mut rng, kind);
        evidence.model.in_domain = rng.chance(95);
        let proposed = form(&mut rng);
        let inputs: Vec<(&ChemClaim<f64>, Option<ContrastLink>)> =
            picks.iter().map(|(p, l)| (&nodes[*p], *l)).collect();
        let claim = apply(
            rule,
            &inputs,
            &step,
            evidence.clone(),
            proposed.clone(),
            &capability,
        );
        let refs: Vec<&ChemClaim<f64>> = inputs.iter().map(|(c, _)| *c).collect();
        coverage.record(
            &refs.iter().map(|c| c.numerical_kind()).collect::<Vec<_>>(),
            &refs
                .iter()
                .map(|c| colour_key(&c.colour_axis()))
                .collect::<Vec<_>>(),
            &rung_levels(
                refs.iter()
                    .filter_map(|c| c.rung().map(EvidenceRung::level)),
            ),
            refs.iter().any(|c| c.origin().is_measured()),
            refs.iter().any(|c| c.form().is_no_useful_bound()),
        );
        if let Some((axis, _)) = claim_violation(&refs, &claim) {
            let shrunk = shrink(inputs.clone(), |sub| {
                let refs: Vec<&ChemClaim<f64>> = sub.iter().map(|(c, _)| *c).collect();
                let again = apply(
                    rule,
                    sub,
                    &step,
                    evidence.clone(),
                    proposed.clone(),
                    &capability,
                );
                claim_violation(&refs, &again).is_some_and(|(a, _)| a == axis)
            });
            let shrunk_refs: Vec<&ChemClaim<f64>> = shrunk.iter().map(|(c, _)| *c).collect();
            let again = apply(rule, &shrunk, &step, evidence, proposed, &capability);
            let (_, detail) =
                claim_violation(&shrunk_refs, &again).expect("the shrunk case still fails");
            return Some((
                axis,
                format!(
                    "seed {seed}: node {idx} of {n} (inputs {:?}), axis {axis}: {detail}\n  shrunk DAG: [{}] -> composite {}",
                    picks.iter().map(|(p, _)| p).collect::<Vec<_>>(),
                    shrunk_refs
                        .iter()
                        .map(|c| describe_claim(c))
                        .collect::<Vec<_>>()
                        .join(", "),
                    describe_claim(&again)
                ),
            ));
        }
        if rule == ClaimRule::Honest && idx % 16 == 0 {
            // A composite's stored rung must be accepted as at or below its own re-derivation, byte-identically.
            match ChemClaim::<f64>::decode(&claim.encode()) {
                Ok(back) if back == claim => Coverage::bump(&coverage.decoded, true),
                other => {
                    return Some((
                        "codec",
                        format!("seed {seed}: node {idx}: composite decode gave {other:?}"),
                    ));
                }
            }
        }
        nodes.push(claim);
    }
    None
}

fn arm_line(
    stage: &str,
    inputs: String,
    outcome: String,
    refusal: Option<&str>,
    started: Instant,
) -> String {
    LogLine {
        bead: "BD-047.07",
        journey: None,
        stage,
        inputs: test_support::inputs_of(&inputs),
        outcome,
        refusal,
        colour: None,
        started,
    }
    .render()
}

fn measured_outcome(cases: u64, failures: usize, coverage: &Coverage, started: Instant) -> String {
    format!(
        "{{\"cases\":{cases},\"pass\":{},\"failures\":{failures},\"coverage\":{},\"threads\":{THREADS},\"wall_s\":{:.1},\"peak_rss_mib\":{}}}",
        cases - failures as u64,
        coverage.json(),
        started.elapsed().as_secs_f64(),
        test_support::peak_rss_mib().map_or("null".to_owned(), |m| m.to_string())
    )
}

// ---------------------------------------------------------------------------------------------------------------
// G-CLM-03 tests.

/// Honest arm A. Green proves: over 1e5 seeded DAGs of real claims (Computed, Calibrated and ingest-built Measured
/// leaves), every composite is Computed and never stronger than any direct input on numerical kind, colour (rank
/// and Estimated dispersion) or ER rung, stays out of domain when an input is, and lets NoUsefulBound absorb; sampled
/// composites decode byte-identically. Green does NOT prove positive colours or ER-E1/ER-V inputs compose correctly
/// (no M0 claim holds one; arm B covers that lattice).
#[test]
fn g_clm_03_claim_dag_arm_over_1e5_dags() {
    let master = test_support::master_seed(0x0047_0007_0000_0001);
    let coverage = Coverage::default();
    let started = Instant::now();
    let failures = test_support::run_cases(master, DAGS, THREADS, |_, seed| {
        claim_dag(seed, ClaimRule::Honest, &coverage).map(|(_, report)| report)
    });
    let line = arm_line(
        "g-clm-03/claim-dag",
        format!("seed={master};cases={DAGS};nodes=2..64;fan_in<=8"),
        measured_outcome(DAGS, failures.len(), &coverage, started),
        None,
        started,
    );
    test_support::emit("bd-047-07-claim-dag.jsonl", &[line]);
    assert!(
        failures.is_empty(),
        "{} of {DAGS} DAGs failed; first:\n{}",
        failures.len(),
        failures[0]
    );
    coverage.assert_non_vacuous();
    assert!(coverage.decoded.load(Ordering::Relaxed) > 1_000);
    assert!(started.elapsed().as_secs() < 3600, "RULE 1.1 wall budget");
}

/// Honest arm B. Green proves: over 1e5 seeded DAGs on the full lattice (Verified, Validated and Estimated colours;
/// ER-N, E0, E1 and V rungs; Measured leaves), `compose_axes` never yields a composite stronger than any direct
/// input on numerical kind, colour (both the folded inputs' colour and the composite's) or ER rung, and never a
/// Measured origin. Green does NOT prove the step's own colour or record is honest (the step is the caller's).
#[test]
fn g_clm_03_core_lattice_arm_over_1e5_dags() {
    let master = test_support::master_seed(0x0047_0007_0000_0002);
    let coverage = Coverage::default();
    let started = Instant::now();
    let failures = test_support::run_cases(master, DAGS, THREADS, |_, seed| {
        core_dag(seed, compose_axes, &coverage).map(|(_, report)| report)
    });
    let line = arm_line(
        "g-clm-03/core-dag",
        format!("seed={master};cases={DAGS};nodes=2..64;fan_in<=8"),
        measured_outcome(DAGS, failures.len(), &coverage, started),
        None,
        started,
    );
    test_support::emit("bd-047-07-core-dag.jsonl", &[line]);
    assert!(
        failures.is_empty(),
        "{} of {DAGS} DAGs failed; first:\n{}",
        failures.len(),
        failures[0]
    );
    coverage.assert_non_vacuous();
    assert!(started.elapsed().as_secs() < 3600, "RULE 1.1 wall budget");
}

fn strongest_numerical(inputs: &[CompositionInput], step: &StepAxes<'_>) -> ComposedAxes {
    let mut axes = compose_axes(inputs, step);
    if let Some(k) = inputs.iter().map(CompositionInput::numerical).min() {
        axes.numerical = k;
    }
    axes
}

fn strongest_colour(inputs: &[CompositionInput], step: &StepAxes<'_>) -> ComposedAxes {
    let mut axes = compose_axes(inputs, step);
    if let Some(c) = inputs
        .iter()
        .map(CompositionInput::colour)
        .max_by_key(|c| c.rank())
    {
        axes.colour = c.clone();
        axes.inputs_colour = Some(c.clone());
    }
    axes
}

fn strongest_rung(inputs: &[CompositionInput], step: &StepAxes<'_>) -> ComposedAxes {
    let mut axes = compose_axes(inputs, step);
    if let Some(r) = inputs
        .iter()
        .filter_map(CompositionInput::rung)
        .max_by_key(|r| r.level())
    {
        axes.rung = r.clone();
    }
    axes
}

fn first_input_origin(inputs: &[CompositionInput], step: &StepAxes<'_>) -> ComposedAxes {
    let mut axes = compose_axes(inputs, step);
    if let Some(first) = inputs.first() {
        axes.origin = first.origin();
    }
    axes
}

/// Planted arms (CGR-06). Green proves: the same checkers that pass the honest arms catch, within a bounded number of
/// seeded DAGs, a composite that takes its strongest input on numerical kind, on colour, or on ER rung, a composite
/// that copies a Measured first input's origin, and a claim-level composite recorded as an observation or keeping
/// its strongest input's numerical certificate. Green does NOT prove the checkers catch every possible defect.
#[test]
fn g_clm_03_planted_strongest_input_and_computed_to_measured_fail() {
    let master = test_support::master_seed(0x0047_0007_0000_0003);
    let mut lines = Vec::new();
    let core: [(&str, CoreRule, &str); 4] = [
        ("strongest-numerical", strongest_numerical, "numerical"),
        ("strongest-colour", strongest_colour, "colour"),
        ("strongest-rung", strongest_rung, "rung"),
        ("first-input-origin", first_input_origin, "origin"),
    ];
    for (name, rule, axis) in core {
        let started = Instant::now();
        let coverage = Coverage::default();
        let caught = (0..PLANTED_BUDGET).find_map(|i| {
            core_dag(test_support::case_seed(master, i), rule, &coverage).map(|found| (i, found))
        });
        let (i, (found_axis, report)) = caught
            .unwrap_or_else(|| panic!("planted {name} was not caught in {PLANTED_BUDGET} DAGs"));
        println!("planted {name} caught at case {i}:\n{report}");
        assert_eq!(
            found_axis, axis,
            "planted {name} was caught on the wrong axis:\n{report}"
        );
        lines.push(arm_line(
            &format!("g-clm-03/planted/{name}"),
            format!("seed={master};budget={PLANTED_BUDGET}"),
            format!(
                "{{\"caught_at_case\":{i},\"axis\":{}}}",
                test_support::json_str(found_axis)
            ),
            None,
            started,
        ));
    }
    for (name, rule, axis) in [
        (
            "computed-yields-measured",
            ClaimRule::ComputedYieldsMeasured,
            "origin",
        ),
        (
            "claim-strongest-numerical",
            ClaimRule::StrongestNumerical,
            "numerical",
        ),
    ] {
        let started = Instant::now();
        let coverage = Coverage::default();
        let caught = (0..PLANTED_BUDGET).find_map(|i| {
            claim_dag(test_support::case_seed(master, i), rule, &coverage).map(|found| (i, found))
        });
        let (i, (found_axis, report)) = caught
            .unwrap_or_else(|| panic!("planted {name} was not caught in {PLANTED_BUDGET} DAGs"));
        println!("planted {name} caught at case {i}:\n{report}");
        assert_eq!(
            found_axis, axis,
            "planted {name} was caught on the wrong axis:\n{report}"
        );
        lines.push(arm_line(
            &format!("g-clm-03/planted/{name}"),
            format!("seed={master};budget={PLANTED_BUDGET}"),
            format!(
                "{{\"caught_at_case\":{i},\"axis\":{}}}",
                test_support::json_str(found_axis)
            ),
            None,
            started,
        ));
    }
    test_support::emit("bd-047-07-planted.jsonl", &lines);
}

// ---------------------------------------------------------------------------------------------------------------
// INV-CLM-05 beside the arms.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReceiptState {
    Absent,
    Mismatched,
    Matching,
}

struct OrdinalCase {
    pairs: Vec<(ClaimSubject, ClaimSubject)>,
    flip: Option<Vec<Prob>>,
    class: EditClassId,
    state: ReceiptState,
    receipt: Option<FlipCalibrationReceipt>,
}

/// Uniform over edit classes and the three receipt states; `flip_prob` `None` or `Some`, usually one per pair.
fn ordinal_case(seed: u64) -> OrdinalCase {
    let mut rng = Rng::new(seed);
    let class = rng.pick(&EditClassId::ALL);
    let n = rng.index(4);
    let pairs = (0..n)
        .map(|_| (subject(&mut rng), subject(&mut rng)))
        .collect();
    let flip = rng.chance(60).then(|| {
        let len = if rng.chance(85) { n } else { n + 1 };
        (0..len)
            .map(|_| Prob::new(rng.below(1001) as f64 / 1000.0).expect("in [0, 1]"))
            .collect()
    });
    let state = rng.pick(&[
        ReceiptState::Absent,
        ReceiptState::Mismatched,
        ReceiptState::Matching,
    ]);
    let receipt_ref = CalibrationReceiptRef::from_full_bytes(rng.bytes32());
    let receipt = match state {
        ReceiptState::Absent => None,
        ReceiptState::Mismatched => {
            let other = EditClassId::ALL[(class as usize + 1 + rng.index(5)) % 6];
            Some(FlipCalibrationReceipt::fixture(receipt_ref, other))
        }
        ReceiptState::Matching => Some(FlipCalibrationReceipt::fixture(receipt_ref, class)),
    };
    OrdinalCase {
        pairs,
        flip,
        class,
        state,
        receipt,
    }
}

/// INV-CLM-05 as a postcondition on whether `case` constructed: flip probabilities only with a receipt for the form's
/// own class and one per pair; and the honest arms (no flip; a matching receipt, one per pair) do construct.
fn inv_clm_05_violation(seed: u64, case: &OrdinalCase, constructed: bool) -> Option<String> {
    let calibrated = case
        .receipt
        .as_ref()
        .is_some_and(|r| r.edit_class() == case.class)
        && case
            .flip
            .as_ref()
            .is_some_and(|f| f.len() == case.pairs.len());
    let allowed = case.flip.is_none() || calibrated;
    (constructed != allowed).then(|| {
        format!(
            "seed {seed}: Ordinal over {} pairs, edit class {}, flip_prob {:?}, receipt {:?} ({}): constructed {constructed}, INV-CLM-05 allows {allowed}",
            case.pairs.len(),
            case.class.as_str(),
            case.flip.as_ref().map(Vec::len),
            case.state,
            case.receipt.as_ref().map_or("none", |r| r.edit_class().as_str())
        )
    })
}

/// Green proves: over 1e5 seeded `Ordinal` cases (every edit class; flip `None` or `Some`; absent, mismatched or
/// matching fixture receipt), `OrdinalForm::new` constructs exactly when INV-CLM-05 allows and otherwise refuses
/// `FCHEM-CLM-FLIP-UNCALIBRATED`; and a planted receipt check that ignores the edit class is caught. Green does NOT
/// prove a production receipt producer exists (none does at M0) or that a calibration is statistically sound.
#[test]
fn inv_clm_05_property_over_1e5_ordinals_and_planted_class_blind_receipt_check() {
    let master = test_support::master_seed(0x0047_0007_0000_0005);
    let started = Instant::now();
    let failures = test_support::run_cases(master, ORDINALS, THREADS, |_, seed| {
        let case = ordinal_case(seed);
        let result = OrdinalForm::new(
            case.pairs.clone(),
            case.flip.clone(),
            case.class,
            case.receipt.as_ref(),
        );
        if let Err(refusal) = &result
            && refusal.code != RefusalCode::FlipUncalibrated
        {
            return Some(format!(
                "seed {seed}: refused with {} instead of FCHEM-CLM-FLIP-UNCALIBRATED",
                refusal.code
            ));
        }
        inv_clm_05_violation(seed, &case, result.is_ok())
    });
    let planted_started = Instant::now();
    let planted = (0..PLANTED_BUDGET).find_map(|i| {
        let seed = test_support::case_seed(master, i);
        let case = ordinal_case(seed);
        // Planted: a receipt check that ignores the edit class.
        let class_blind = case.flip.is_none()
            || (case.receipt.is_some()
                && case
                    .flip
                    .as_ref()
                    .is_some_and(|f| f.len() == case.pairs.len()));
        inv_clm_05_violation(seed, &case, class_blind).map(|report| (i, report))
    });
    let lines = [
        arm_line(
            "g-clm-03/inv-clm-05",
            format!("seed={master};cases={ORDINALS};receipt=absent|mismatched|matching"),
            format!(
                "{{\"cases\":{ORDINALS},\"pass\":{},\"failures\":{},\"threads\":{THREADS},\"wall_s\":{:.1}}}",
                ORDINALS - failures.len() as u64,
                failures.len(),
                started.elapsed().as_secs_f64()
            ),
            Some("FCHEM-CLM-FLIP-UNCALIBRATED"),
            started,
        ),
        arm_line(
            "g-clm-03/inv-clm-05/planted-class-blind",
            format!("seed={master};budget={PLANTED_BUDGET}"),
            format!(
                "{{\"caught_at_case\":{}}}",
                planted
                    .as_ref()
                    .map_or("null".to_owned(), |(i, _)| i.to_string())
            ),
            None,
            planted_started,
        ),
    ];
    test_support::emit("bd-047-07-inv-clm-05.jsonl", &lines);
    assert!(
        failures.is_empty(),
        "{} of {ORDINALS} cases failed; first: {}",
        failures.len(),
        failures[0]
    );
    let (i, report) = planted.expect("the class-blind receipt check must be caught");
    println!("planted class-blind receipt check caught at case {i}: {report}");
    assert!(report.contains("Mismatched"), "{report}");
}

// ---------------------------------------------------------------------------------------------------------------
// BD-047.08: metamorphic weakening.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Numerical,
    Colour,
    Rung,
}

impl Axis {
    const ALL: [Axis; 3] = [Axis::Numerical, Axis::Colour, Axis::Rung];

    const fn name(self) -> &'static str {
        match self {
            Self::Numerical => "numerical",
            Self::Colour => "colour",
            Self::Rung => "rung",
        }
    }
}

#[derive(Clone)]
struct InputSpec {
    origin: OriginClass,
    form: ClaimForm,
    numerical: NumericalKind,
    colour: Color,
    rung: EvidenceRung,
    in_domain: bool,
}

impl InputSpec {
    fn generate(rng: &mut Rng) -> Self {
        Self {
            origin: rng.pick(&ORIGINS),
            form: form(rng),
            numerical: rng.pick(&KINDS),
            colour: any_colour(rng),
            rung: some_rung(rng),
            in_domain: rng.chance(90),
        }
    }

    fn input(&self) -> CompositionInput {
        CompositionInput::from_axes(
            self.origin,
            self.form.clone(),
            self.numerical,
            self.colour.clone(),
            Some(self.rung.clone()),
            self.in_domain,
            None,
        )
    }

    /// Raise the value on `axis` off its floor, so it can be weakened by one step.
    fn lift(&mut self, axis: Axis, rng: &mut Rng) {
        match axis {
            Axis::Numerical if self.numerical == NumericalKind::NoClaim => {
                self.numerical = rng.pick(&KINDS[..3])
            }
            Axis::Colour if dispersion_of(&self.colour) == Some(f64::INFINITY) => {
                self.colour = Color::Estimated {
                    estimator: "fchem:est-lifted".into(),
                    dispersion: (1 + rng.below(500)) as f64 / 1000.0,
                }
            }
            Axis::Rung if self.rung == EvidenceRung::N => {
                self.rung = match rng.below(3) {
                    0 => EvidenceRung::E0,
                    1 => e1(rng),
                    _ => v(rng),
                }
            }
            _ => {}
        }
    }

    /// One step down on `axis`. For colour: Verified to Validated, Validated to Estimated, or within Estimated to a
    /// larger or infinite dispersion (`true` marks the within-Estimated step).
    fn weaken(&self, axis: Axis, rng: &mut Rng) -> (Self, bool) {
        let mut weaker = self.clone();
        let mut within_estimated = false;
        match axis {
            Axis::Numerical => {
                weaker.numerical = match self.numerical {
                    NumericalKind::Exact => NumericalKind::Enclosure,
                    NumericalKind::Enclosure => NumericalKind::Estimate,
                    _ => NumericalKind::NoClaim,
                }
            }
            Axis::Colour => {
                weaker.colour = match &self.colour {
                    Color::Verified { .. } => validated(rng),
                    Color::Validated { .. } => Color::Estimated {
                        estimator: "fchem:est-weakened".into(),
                        dispersion: (1 + rng.below(500)) as f64 / 1000.0,
                    },
                    Color::Estimated {
                        estimator,
                        dispersion,
                    } => {
                        within_estimated = true;
                        Color::Estimated {
                            estimator: estimator.clone(),
                            dispersion: if rng.chance(50) {
                                f64::INFINITY
                            } else {
                                dispersion * 2.0 + 0.01
                            },
                        }
                    }
                }
            }
            Axis::Rung => {
                weaker.rung = match self.rung.level() {
                    RungLevel::V => e1(rng),
                    RungLevel::E1 => EvidenceRung::E0,
                    _ => EvidenceRung::N,
                }
            }
        }
        (weaker, within_estimated)
    }
}

fn spec_text(spec: &InputSpec) -> String {
    describe(&spec.input())
}

/// The relation on `axis`: the weakened composite is not stronger than the original.
fn strengthened(
    axis: Axis,
    within_estimated: bool,
    original: &ComposedAxes,
    weakened: &ComposedAxes,
) -> Option<String> {
    match axis {
        Axis::Numerical => (weakened.numerical < original.numerical).then(|| {
            format!(
                "numerical rose from {:?} to {:?}",
                original.numerical, weakened.numerical
            )
        }),
        Axis::Rung => (weakened.rung.level() > original.rung.level()).then(|| {
            format!(
                "rung rose from {} to {}",
                original.rung.level().as_str(),
                weakened.rung.level().as_str()
            )
        }),
        Axis::Colour => {
            let pairs = [
                ("colour", Some(&original.colour), Some(&weakened.colour)),
                (
                    "inputs colour",
                    original.inputs_colour.as_ref(),
                    weakened.inputs_colour.as_ref(),
                ),
            ];
            pairs.into_iter().find_map(|(what, o, w)| {
                let (o, w) = (o?, w?);
                if w.rank() > o.rank() {
                    return Some(format!(
                        "{what} rose from {} to {}",
                        colour_text(o),
                        colour_text(w)
                    ));
                }
                match (within_estimated, dispersion_of(o), dispersion_of(w)) {
                    (true, Some(od), Some(wd)) if wd < od => {
                        Some(format!("{what} dispersion fell from {od} to {wd}"))
                    }
                    _ => None,
                }
            })
        }
    }
}

/// One seeded composition of 2–8 inputs; one input weakened by one step on `axis`; both composites under `rule`.
fn metamorphic_case(seed: u64, axis: Axis, rule: CoreRule) -> Option<String> {
    let mut rng = Rng::new(seed);
    let n = 2 + rng.index(7);
    let mut specs: Vec<InputSpec> = (0..n).map(|_| InputSpec::generate(&mut rng)).collect();
    let j = rng.index(n);
    specs[j].lift(axis, &mut rng);
    let (weaker, within_estimated) = specs[j].weaken(axis, &mut rng);
    let mut weakened_specs = specs.clone();
    weakened_specs[j] = weaker;
    let step = Step::generate(&mut rng);
    let original: Vec<CompositionInput> = specs.iter().map(InputSpec::input).collect();
    let weakened: Vec<CompositionInput> = weakened_specs.iter().map(InputSpec::input).collect();
    let before = rule(&original, &step.axes());
    let after = rule(&weakened, &step.axes());
    strengthened(axis, within_estimated, &before, &after).map(|what| {
        format!(
            "seed {seed}: axis {}, input {j} weakened {} -> {}: {what}\n  inputs: [{}]\n  step: {}\n  original composite: {}\n  weakened composite: {}",
            axis.name(),
            spec_text(&specs[j]),
            spec_text(&weakened_specs[j]),
            specs.iter().map(spec_text).collect::<Vec<_>>().join(", "),
            describe_step(&step),
            describe_axes(&before),
            describe_axes(&after)
        )
    })
}

fn metamorphic_line(stage: &str, inputs: String, outcome: String, started: Instant) -> String {
    LogLine {
        bead: "BD-047.08",
        journey: None,
        stage,
        inputs: test_support::inputs_of(&inputs),
        outcome,
        refusal: None,
        colour: None,
        started,
    }
    .render()
}

/// Green proves: for 1e4 seeded compositions per axis (2–8 inputs on the full lattice), weakening one input by one
/// step on numerical kind, colour or ER rung never strengthens the composite on that axis (colour: rank of the
/// composite and of the folded inputs, and, for a within-Estimated step, dispersion). Green does NOT prove cross-axis
/// monotonicity: fs-evidence charges a width-less Validated operand an infinite dispersion, so weakening a Validated
/// input to a finite Estimated one can lower the composite's dispersion and so lift its derived rung from ER-N to
/// ER-E0 (reported, not hidden).
#[test]
fn metamorphic_weakening_one_input_never_strengthens_its_axis() {
    let master = test_support::master_seed(0x0047_0008_0000_0001);
    let mut lines = Vec::new();
    for axis in Axis::ALL {
        let started = Instant::now();
        let axis_master = master ^ (axis as u64 + 1);
        let failures =
            test_support::run_cases(axis_master, METAMORPHIC_PER_AXIS, THREADS, |_, seed| {
                metamorphic_case(seed, axis, compose_axes)
            });
        lines.push(metamorphic_line(
            &format!("metamorphic/{}", axis.name()),
            format!("seed={axis_master};cases={METAMORPHIC_PER_AXIS};inputs=2..8"),
            format!(
                "{{\"cases\":{METAMORPHIC_PER_AXIS},\"pass\":{},\"failures\":{}}}",
                METAMORPHIC_PER_AXIS - failures.len() as u64,
                failures.len()
            ),
            started,
        ));
        assert!(
            failures.is_empty(),
            "axis {}: {} failures; first:\n{}",
            axis.name(),
            failures.len(),
            failures[0]
        );
    }
    test_support::emit("bd-047-08-metamorphic.jsonl", &lines);
}

/// Planted: a composition that treats floor values (NoClaim, an infinite dispersion, ER-N) as missing and drops
/// those inputs, and reads the rung as the minimum of what is left without the own-record cap.
fn drop_floor(inputs: &[CompositionInput], step: &StepAxes<'_>) -> ComposedAxes {
    let kept: Vec<CompositionInput> = inputs
        .iter()
        .filter(|i| {
            i.numerical() != NumericalKind::NoClaim
                && dispersion_of(i.colour()) != Some(f64::INFINITY)
                && i.rung().is_none_or(|r| r.level() != RungLevel::N)
        })
        .cloned()
        .collect();
    let mut axes = compose_axes(&kept, step);
    if let Some(r) = kept
        .iter()
        .filter_map(CompositionInput::rung)
        .min_by_key(|r| r.level())
    {
        axes.rung = r.clone();
    }
    axes
}

/// CGR-06. Green proves: the metamorphic relation catches a composition rule that strengthens after one input
/// weakens, on each of the three axes, within a bounded number of seeded cases. Green does NOT prove every
/// non-monotone rule is caught.
#[test]
fn metamorphic_planted_strengthening_rule_is_caught() {
    let master = test_support::master_seed(0x0047_0008_0000_0002);
    let mut lines = Vec::new();
    for axis in Axis::ALL {
        let started = Instant::now();
        let caught = (0..PLANTED_BUDGET).find_map(|i| {
            metamorphic_case(test_support::case_seed(master, i), axis, drop_floor)
                .map(|report| (i, report))
        });
        let (i, report) = caught.unwrap_or_else(|| {
            panic!(
                "planted drop-floor rule not caught on {} in {PLANTED_BUDGET}",
                axis.name()
            )
        });
        println!(
            "planted drop-floor caught on {} at case {i}:\n{report}",
            axis.name()
        );
        lines.push(metamorphic_line(
            &format!("metamorphic/planted-drop-floor/{}", axis.name()),
            format!("seed={master};budget={PLANTED_BUDGET}"),
            format!("{{\"caught_at_case\":{i}}}"),
            started,
        ));
    }
    test_support::emit("bd-047-08-planted.jsonl", &lines);
}
