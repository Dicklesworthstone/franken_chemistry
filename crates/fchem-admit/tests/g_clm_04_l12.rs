//! BD-050.06: G-CLM-04's L12 arm. A valid handle never admits another claim, or any claim after revocation, at any
//! boundary; it still admits its own claim. Also the composition of admitted claims, including the cross-axis case
//! from fc-bd-047-h76's lead comment.
//!
//! Green proves: reused on a different value, method, model version or checkpoint, or after revocation, the handle
//! refuses FCHEM-CLM-NO-ADMISSION in process, after re-import, at the verdict and passport boundaries, on composed
//! claims and on a trusted in-process path; it admits its own claim at each. Green does NOT prove the verdict and
//! passport boundaries' own wiring: their owning beads do not exist yet, so this harness calls the same `resolve`
//! those boundaries must call, and is marked for rerun by them. It does NOT fix the cross-axis lift (see the last
//! test): it records that admission never enters composition at M0.

mod support;

use fchem_admit::enclosure::Definition;
use fchem_admit::{
    Admitter, ClaimAdmissionHandle, KVerRequest, NoAdmissionCause, Query, Refusal, RefusalCode,
};
use fchem_claim::ChemClaim;
use fchem_claim::claim::MaturityLevel;
use fchem_claim::claim::compose::{CompositionStep, FormMap, compose};
use fchem_elements::molar_mass::MolarMassUnit;
use fs_evidence::{AdmittedColor, Color, Evidence, IntervalOp, ProvenanceHash, ValidityDomain};
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.06";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Boundary {
    InProcess,
    ReImport,
    Verdict,
    Passport,
    Composed,
    Trusted,
}

impl Boundary {
    const ALL: [Self; 6] = [
        Self::InProcess,
        Self::ReImport,
        Self::Verdict,
        Self::Passport,
        Self::Composed,
        Self::Trusted,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::InProcess => "in-process",
            Self::ReImport => "re-import",
            Self::Verdict => "verdict",
            Self::Passport => "passport",
            Self::Composed => "composed",
            Self::Trusted => "trusted",
        }
    }
}

/// The L12 mutations the bead names, plus revocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reuse {
    Changed(Mutation),
    Revoked,
}

const REUSES: [Reuse; 5] = [
    Reuse::Changed(Mutation::Value),
    Reuse::Changed(Mutation::Key),
    Reuse::Changed(Mutation::ModelVersion),
    Reuse::Changed(Mutation::Checkpoint),
    Reuse::Revoked,
];

impl Reuse {
    fn as_str(self) -> &'static str {
        match self {
            Self::Changed(m) => m.as_str(),
            Self::Revoked => "revocation",
        }
    }
}

fn step() -> CompositionStep {
    CompositionStep {
        by: rung(20),
        run: run(21),
        declared: declared(0.05),
        provider_level: MaturityLevel::L2,
        map: FormMap::NonMonotone,
        interval_op: IntervalOp::Add,
        key: key("composite.sum"),
        subject: subject(1),
    }
}

/// Compose `claim` with a second Estimated claim (the composite is always Estimated).
fn composite(claim: &ChemClaim<f64>) -> ChemClaim<f64> {
    let other = model_output("other.value", 3.0);
    compose(
        &[claim.as_input(None), other.as_input(None)],
        &step(),
        Evidence::exact(claim.evidence().value + 3.0, ProvenanceHash(30)),
        fchem_claim::ClaimForm::Absolute,
    )
}

/// The verdict boundary (owned by a later bead): it must re-resolve through `Admitter::resolve` with its query.
fn verdict_boundary(
    admitter: &Admitter,
    handle: &ClaimAdmissionHandle,
    claim: &ChemClaim<f64>,
) -> Result<AdmittedColor, Refusal> {
    admitter.resolve(handle, claim, &Query::matching(handle.scope()))
}

/// The passport boundary (owned by a later bead): same contract as the verdict boundary.
fn passport_boundary(
    admitter: &Admitter,
    handle: &ClaimAdmissionHandle,
    claim: &ChemClaim<f64>,
) -> Result<AdmittedColor, Refusal> {
    admitter.resolve(handle, claim, &Query::matching(handle.scope()))
}

/// Use `handle` on `claim` at `boundary`. `honest` selects the composed boundary's honest form (the handle on its own
/// claim after that claim fed a composition) or its planted form (the handle on the composite).
fn use_at(
    boundary: Boundary,
    admitter: &Admitter,
    handle: &ClaimAdmissionHandle,
    claim: &ChemClaim<f64>,
    honest: bool,
) -> Result<AdmittedColor, Refusal> {
    let query = Query::matching(handle.scope());
    match boundary {
        Boundary::InProcess => admitter.resolve(handle, claim, &query),
        Boundary::ReImport => {
            let frame = admitter.reimport(&handle.to_json());
            assert_eq!(
                frame.code,
                RefusalCode::NoAdmission(NoAdmissionCause::Deserialized),
                "a handle frame admitted"
            );
            let decoded =
                ChemClaim::<f64>::decode(&claim.encode()).expect("claim bytes round trip");
            admitter.resolve(handle, &decoded, &query)
        }
        Boundary::Verdict => verdict_boundary(admitter, handle, claim),
        Boundary::Passport => passport_boundary(admitter, handle, claim),
        Boundary::Composed => {
            let composed = composite(claim);
            if honest {
                admitter.resolve(handle, claim, &query)
            } else {
                admitter.resolve(handle, &composed, &query)
            }
        }
        Boundary::Trusted => {
            let carried = handle.clone();
            std::thread::scope(|s| {
                s.spawn(|| admitter.resolve(&carried, claim, &query))
                    .join()
                    .expect("thread")
            })
        }
    }
}

fn water() -> Definition {
    Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    }
}

fn admit(
    admitter: &mut Admitter,
    claim: &ChemClaim<f64>,
    def: &Definition,
) -> ClaimAdmissionHandle {
    admitter
        .admit_kver(&KVerRequest {
            claim,
            definition: def,
            policy: admitter.policy(),
            proposed: None,
        })
        .expect("honest K-VER admission")
        .handle()
        .clone()
}

/// Planted reuse and revocation at each boundary refuse FCHEM-CLM-NO-ADMISSION; the honest handle admits at each.
#[test]
fn l12_transfer_and_revocation_refuse_at_every_boundary() {
    let started = Instant::now();
    let def = water();
    let own = claim_for(&def, None);
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for boundary in Boundary::ALL {
        let mut admitter = Admitter::new();
        let handle = admit(&mut admitter, &own, &def);
        let colour = use_at(boundary, &admitter, &handle, &own, true)
            .unwrap_or_else(|r| panic!("{}: honest use refused: {r}", boundary.as_str()));
        assert!(matches!(colour.admitted_color(), Color::Verified { .. }));
        lines.push(
            Line::check(
                BEAD,
                format!("g-clm-04/l12/{}/honest", boundary.as_str()),
                started,
            )
            .input("claim", b3(&own.encode()))
            .colour("Verified")
            .policy(admitter.policy())
            .render(),
        );
        for reuse in REUSES {
            let (claim, expected_cause) = match reuse {
                Reuse::Changed(m) => (claim_for(&def, Some(m)), None),
                Reuse::Revoked => (own.clone(), Some(NoAdmissionCause::Revoked)),
            };
            let mut admitter = Admitter::new();
            let handle = admit(&mut admitter, &own, &def);
            if reuse == Reuse::Revoked {
                assert!(admitter.revoke(handle.receipt()));
            }
            match use_at(boundary, &admitter, &handle, &claim, false) {
                Err(r) if matches!(r.code, RefusalCode::NoAdmission(cause) if expected_cause.is_none_or(|e| e == cause)) =>
                {
                    let cause = match r.code {
                        RefusalCode::NoAdmission(c) => c.as_str(),
                        _ => unreachable!(),
                    };
                    lines.push(
                        Line::check(
                            BEAD,
                            format!("g-clm-04/l12/{}/{}", boundary.as_str(), reuse.as_str()),
                            started,
                        )
                        .input("claim", b3(&claim.encode()))
                        .refused(&r)
                        .colour("Estimated")
                        .policy(admitter.policy())
                        .extra("cause", json_str(cause))
                        .render(),
                    );
                }
                decision => failures.push(format!(
                    "{} / {}: {decision:?}",
                    boundary.as_str(),
                    reuse.as_str()
                )),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "uncaught transfers:\n{}",
        failures.join("\n")
    );
    emit("bd050_06_l12.jsonl", &lines);
}

/// Property: no covered-field mutation or revocation at any boundary admits.
#[test]
fn no_mutation_or_revocation_admits_at_any_boundary() {
    let started = Instant::now();
    let master = master_seed(0x0050_0006);
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let def = Definition::MolarMass {
            formula: random_formula(&mut rng),
            unit: MolarMassUnit::GramPerMole,
        };
        let own = claim_for(&def, None);
        let mut admitter = Admitter::new();
        let handle = admit(&mut admitter, &own, &def);
        let boundary = Boundary::ALL[rng.index(Boundary::ALL.len())];
        let pick = rng.below(Mutation::ALL.len() as u64 + 1) as usize;
        let reuse = if pick == Mutation::ALL.len() {
            Reuse::Revoked
        } else {
            Reuse::Changed(Mutation::ALL[pick])
        };
        let claim = match reuse {
            Reuse::Changed(m) => claim_for(&def, Some(m)),
            Reuse::Revoked => {
                admitter.revoke(handle.receipt());
                own.clone()
            }
        };
        let decision = use_at(boundary, &admitter, &handle, &claim, false);
        assert!(
            matches!(&decision, Err(r) if matches!(r.code, RefusalCode::NoAdmission(_))),
            "seed {seed}: boundary {} mutated {} admitted or mis-coded: {decision:?}",
            boundary.as_str(),
            reuse.as_str()
        );
    }
    let line = Line::check(BEAD, "g-clm-04/l12/property", started)
        .seed(master)
        .policy(Admitter::new().policy())
        .extra("cases", CASES.to_string())
        .render();
    emit("bd050_06_property.jsonl", &[line]);
}

/// Composition of admitted claims and the cross-axis case (fc-bd-047-h76 lead comment).
///
/// Admission never enters composition: `ChemClaim` has no authority field and `as_input` folds the declared
/// `Estimated` colour, so composing a K-VER-admitted claim gives the same composite as composing an unadmitted copy.
/// The upstream colour algebra itself still lifts the dispersion to +inf for a width-less `Validated` operand while
/// `Verified` contributes a finite relative half-width; that lift is reachable only once K-OBS mints `Validated`
/// (BD-151), so it is recorded here, not fixed.
#[test]
fn admission_never_enters_composition_and_the_cross_axis_case_is_recorded() {
    let started = Instant::now();
    let def = water();
    let claim = claim_for(&def, None);
    let unadmitted = composite(&claim);
    let mut admitter = Admitter::new();
    let handle = admit(&mut admitter, &claim, &def);
    let admitted = composite(&claim);
    assert_eq!(
        admitted.encode(),
        unadmitted.encode(),
        "admission changed the composite"
    );
    let composite_colour = admitted.declared().expect("composites declare").colour();
    assert!(
        matches!(composite_colour, Color::Estimated { .. }),
        "{composite_colour:?}"
    );
    let refusal = admitter
        .resolve(&handle, &admitted, &Query::matching(handle.scope()))
        .expect_err("no transfer");
    assert!(
        matches!(
            refusal.code,
            RefusalCode::NoAdmission(NoAdmissionCause::ClaimChanged(_))
        ),
        "{refusal}"
    );

    // The cross-axis case on the upstream algebra, with the admitted Verified payload as one operand.
    let verified = handle_colour(&admitter, &handle, &claim);
    let estimated = estimated("fchem:step", 0.05);
    let validated = Color::Validated {
        regime: ValidityDomain::unconstrained().with("T_K", 290.0, 310.0),
        dataset: "hypothetical-k-obs".into(),
    };
    let ver_est = fs_evidence::compose(&verified, &estimated, IntervalOp::Add);
    let val_est = fs_evidence::compose(&validated, &estimated, IntervalOp::Add);
    let dispersion = |c: &Color| match c {
        Color::Estimated { dispersion, .. } => *dispersion,
        other => panic!("composite {other:?} is not Estimated"),
    };
    let (d_ver, d_val) = (dispersion(&ver_est), dispersion(&val_est));
    assert!(
        d_ver.is_finite() && d_ver >= 0.05,
        "Verified ⊕ Estimated: {d_ver}"
    );
    assert!(
        d_val.is_infinite(),
        "Validated ⊕ Estimated: {d_val} (the lift fc-bd-047-h76 records)"
    );
    let line = Line::check(BEAD, "composition/cross-axis", started)
        .input("claim", b3(&claim.encode()))
        .colour("Estimated")
        .policy(admitter.policy())
        .extra(
            "verified_plus_estimated_dispersion",
            format!("{d_ver:e}").replace("inf", "\"inf\""),
        )
        .extra(
            "validated_plus_estimated_dispersion",
            json_str(&format!("{d_val}")),
        )
        .render();
    emit("bd050_06_cross_axis.jsonl", &[line]);
}

fn handle_colour(
    admitter: &Admitter,
    handle: &ClaimAdmissionHandle,
    claim: &ChemClaim<f64>,
) -> Color {
    admitter
        .resolve(handle, claim, &Query::matching(handle.scope()))
        .expect("own claim")
        .admitted_color()
        .clone()
}
