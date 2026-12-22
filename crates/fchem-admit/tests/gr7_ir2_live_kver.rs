//! BD-075.07, check 2 (R1P-034): GR-7 and IR-2 over live K-VER handles give BD-450's fixture results.
//!
//! `fchem-claim` proves both rules on admissions it writes itself (the GR-7 case of `permission/grant/tests.rs`, the
//! IR-2 cases of `permission/implication/tests.rs` and `permission/g_clm_70.rs`). Here `Admitter` issues the admission,
//! [`live`] re-resolves its handle, and the interval comes from the re-authenticated colour.
//!
//! Green proves: for the same claims, a live handle gives the fixture's threshold decision, withheld grants, policy-row
//! refusal, pair order and refusals; a handle this verifier did not issue, or has revoked, or one offered for another
//! claim, orders nothing; [`agree`] fails on a planted wrong interval and names both results. Green does NOT prove a
//! production route from K-VER to a grant (`KverAdmission` has none; the door used here is dev-only), or the two
//! fixture cases no live admission can state: touching enclosures and a predictive interval (K-PROMO is deny-all).

mod support;

use fchem_admit::enclosure::Definition;
use fchem_admit::{Admission, Admitter, ClaimAdmissionHandle, ClaimDigest, KVerRequest, Query};
use fchem_claim::ChemClaim;
use fchem_claim::permission::{
    EndpointRequirement, GrantContext, GrantRequest, GrantSet, IntervalEvidence, KverAdmission,
    OperationGrant, Side, UsePermission, UseRequest, VerifiedEnclosure, grant, order_pair,
};
use fchem_claim::refs::{ConventionRef, TargetFrameRef};
use fchem_elements::molar_mass::MolarMassUnit;
use fs_evidence::Color;
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-075.07";
const STAGE: &str = "g-wedge-00/interop/2";
/// Policy v1's row for model-free enclosures, and a model family's row, which allows no threshold.
const MODEL_FREE: &str = "sr0.model-free-enclosure";
const NETWORK: &str = "sr1b.network";

const NO_IMPLICATION: &str = "FCHEM-CLM-NO-IMPLICATION";
const PERMISSION_EXCEEDED: &str = "FCHEM-CLM-PERMISSION-EXCEEDED";
const NO_ADMISSION: &str = "FCHEM-CLM-NO-ADMISSION";

fn molar_mass(formula: &str, unit: MolarMassUnit) -> Definition {
    Definition::MolarMass {
        formula: formula.into(),
        unit,
    }
}

/// A claim K-VER admitted, with the definition it states.
struct Admitted {
    definition: Definition,
    claim: ChemClaim<f64>,
    admission: Admission,
}

fn admit(admitter: &mut Admitter, key_text: &str, definition: Definition) -> Admitted {
    let claim = honest(key_text, &definition);
    let admission = admitter
        .admit_kver(&KVerRequest::new(&claim, &definition, admitter.policy()))
        .unwrap_or_else(|r| panic!("{key_text}: honest K-VER admission refused: {r}"));
    Admitted {
        definition,
        claim,
        admission,
    }
}

/// What `handle` admits for `claim` now. The convention is the family, unit and tables the receipt names (a bare
/// interval carries no unit, so 0.118 kg/mol would otherwise order below 90 g/mol); the predicate is the receipt's.
fn live(
    admitter: &Admitter,
    handle: &ClaimAdmissionHandle,
    claim: &ChemClaim<f64>,
    definition: &Definition,
) -> Result<KverAdmission, String> {
    let colour = admitter
        .resolve(handle, claim, &Query::matching(handle.scope()))
        .map_err(|r| r.code.as_str().to_owned())?;
    let &Color::Verified { lo, hi } = colour.admitted_color() else {
        panic!("K-VER admitted a colour that is not Verified: {colour:?}");
    };
    let proposition = admitter
        .record(handle.receipt())
        .expect("a resolved handle has a receipt")
        .proposition();
    assert_eq!(
        proposition.definition,
        definition.id(),
        "the receipt is for the definition the case states"
    );
    let Definition::MolarMass { unit, .. } = definition else {
        panic!("every case here is a molar mass");
    };
    let convention = format!(
        "{:?} in {} under {:?} and {:?}",
        proposition.family,
        unit.symbol(),
        proposition.table,
        proposition.nuclide_table
    );
    let digest = |text: &str| *fs_blake3::hash_bytes(text.as_bytes()).as_bytes();
    Ok(KverAdmission::issue_for_admission_fixtures(
        claim.id(),
        (lo, hi),
        ConventionRef::from_full_bytes(digest(&convention)),
        TargetFrameRef::from_full_bytes(digest(&proposition.predicate)),
    ))
}

fn grants(claim: &ChemClaim<f64>, scope: &str, kver: Option<&KverAdmission>) -> GrantSet {
    let request = GrantRequest {
        scope,
        kver,
        ..GrantRequest::default()
    };
    grant(claim, &request, &GrantContext::v1()).expect("GR-0 passes")
}

fn enclosure(set: &GrantSet) -> Option<VerifiedEnclosure> {
    set.of_kind(UsePermission::AbsoluteThreshold)
        .find_map(|entry| match entry.grant() {
            OperationGrant::ThresholdGrant(threshold) => threshold.verified_enclosure(),
            _ => None,
        })
}

/// The decision against 90 g/mol, or the refusal's code.
fn threshold(claim: &ChemClaim<f64>, set: &GrantSet, population: TargetFrameRef) -> String {
    let asked = set.authorize(
        claim.id(),
        &UseRequest::Threshold {
            endpoint: claim.key(),
            threshold: 90.0,
            population,
        },
        &EndpointRequirement::accepting(&[UsePermission::AbsoluteThreshold]),
    );
    match asked {
        Ok(authorized) => {
            let side = match authorized.decision().expect("a threshold decision").side() {
                Side::Above => "above",
                Side::Below => "below",
            };
            format!("{side} by {}", authorized.basis().as_str())
        }
        Err(refusal) => refusal.code.as_str().to_owned(),
    }
}

/// The pair's order, or the refusal's code. Each side is the enclosure read off its own GR-7 grant.
fn ordered(
    a: (&ChemClaim<f64>, &Result<KverAdmission, String>),
    b: (&ChemClaim<f64>, &Result<KverAdmission, String>),
) -> String {
    let mut sides = Vec::new();
    for (claim, admission) in [a, b] {
        let kver = match admission {
            Ok(kver) => kver,
            Err(code) => return code.clone(),
        };
        match enclosure(&grants(claim, MODEL_FREE, Some(kver))) {
            Some(side) => sides.push(IntervalEvidence::Enclosure(side)),
            None => return NO_IMPLICATION.to_owned(),
        }
    }
    match order_pair(sides[0], sides[1]) {
        Ok(order) => {
            let (higher, lower) = if order.higher() == a.0.id() {
                (a.0, b.0)
            } else {
                (b.0, a.0)
            };
            assert_eq!(
                (order.higher(), order.lower()),
                (higher.id(), lower.id()),
                "the order names the two claims asked about"
            );
            format!(
                "{} above {} by {}",
                higher.key().as_str(),
                lower.key().as_str(),
                order.basis().as_str()
            )
        }
        Err(refusal) => refusal.code.as_str().to_owned(),
    }
}

/// The comparison check 2 makes: a live result that differs from the fixture's fails, and both are printed.
fn agree(case: &str, fixture: &str, live: &str) -> Result<(), String> {
    if fixture == live {
        Ok(())
    } else {
        Err(format!(
            "{case}: the fixture gives `{fixture}`, the live handle gives `{live}`"
        ))
    }
}

fn line(case: &str, claims: &[&ChemClaim<f64>], result: &str, started: Instant) -> Line {
    let mut line = Line::check(BEAD, format!("{STAGE}/{case}"), started)
        .colour("Verified")
        .policy(fchem_admit::PolicyFingerprint::current())
        .extra("result", json_str(result));
    for (n, claim) in claims.iter().enumerate() {
        line = line.input(
            &format!("claim_{n}"),
            format!("b3:{}", ClaimDigest::of(claim).hex()),
        );
    }
    if result.starts_with("FCHEM-") {
        line.refusal = Some(result.to_owned());
    }
    line
}

#[test]
fn gr7_and_ir2_over_live_handles_give_the_fixture_results() {
    let mut admitter = Admitter::new();
    let gram = MolarMassUnit::GramPerMole;
    let butanediol = admit(
        &mut admitter,
        "molar_mass.butanediol",
        molar_mass("C4H10O2", gram),
    );
    let isomer = admit(
        &mut admitter,
        "molar_mass.butane-2-3-diol",
        molar_mass("C4H10O2", gram),
    );
    let hexanediol = admit(
        &mut admitter,
        "molar_mass.hexanediol",
        molar_mass("C6H14O2", gram),
    );
    let in_kilograms = admit(
        &mut admitter,
        "molar_mass.hexanediol-kg",
        molar_mass("C6H14O2", MolarMassUnit::KilogramPerMole),
    );
    let labelled = admit(
        &mut admitter,
        "molar_mass.butanediol-d2",
        molar_mass("C4H8[2]H2O2", gram),
    );
    let now = |a: &Admitted| live(&admitter, a.admission.handle(), &a.claim, &a.definition);
    let kver = now(&butanediol).expect("a current admission resolves");
    let population = |a: &Admitted| {
        let id = a.admission.handle().receipt();
        let predicate = &admitter.record(id).unwrap().proposition().predicate;
        TargetFrameRef::from_full_bytes(*fs_blake3::hash_bytes(predicate.as_bytes()).as_bytes())
    };
    let frame = population(&butanediol);

    // GR-7. The fixture writes this enclosure by hand; the live one is the same interval to its five decimals.
    let set = grants(&butanediol.claim, MODEL_FREE, Some(&kver));
    assert_eq!(
        set.kinds(),
        [UsePermission::SeedPrior, UsePermission::AbsoluteThreshold]
    );
    let read = set
        .of_kind(UsePermission::AbsoluteThreshold)
        .find_map(|entry| match entry.grant() {
            OperationGrant::ThresholdGrant(threshold) => Some(threshold.interval()),
            _ => None,
        })
        .expect("a ThresholdGrant");
    assert_eq!(
        (format!("{:.5}", read.0), format!("{:.5}", read.1)),
        ("90.11486".to_owned(), "90.12704".to_owned())
    );

    let mut lines = Vec::new();
    let mut disagreements = Vec::new();
    let mut check = |case: &str, fixture: &str, result: String, line: Line| {
        if let Err(both) = agree(case, fixture, &result) {
            disagreements.push(both);
        }
        lines.push(line.render());
    };

    let started = Instant::now();
    let result = threshold(&butanediol.claim, &set, frame);
    let gr7 =
        line("gr-7/honest", &[&butanediol.claim], &result, started).grants(set.summary_json());
    check("gr-7/honest", "above by GR-7", result, gr7);

    for (case, scope, admission, fixture) in [
        (
            "gr-7/other-claim",
            MODEL_FREE,
            now(&hexanediol).expect("a current admission resolves"),
            NO_IMPLICATION,
        ),
        (
            "gr-7/outside-policy-row",
            NETWORK,
            kver.clone(),
            PERMISSION_EXCEEDED,
        ),
    ] {
        let started = Instant::now();
        let set = grants(&butanediol.claim, scope, Some(&admission));
        assert!(!set.holds(UsePermission::AbsoluteThreshold), "{case}");
        let result = threshold(&butanediol.claim, &set, frame);
        let logged = line(case, &[&butanediol.claim], &result, started).grants(set.summary_json());
        check(case, fixture, result, logged);
    }

    // IR-2. The fixture's empirical and mixed cases have no live handle: K-VER refuses an empirical claim (`kver.rs`)
    // and no admission states a predictive interval.
    for (case, a, b, fixture) in [
        (
            "ir-2/disjoint",
            &butanediol,
            &hexanediol,
            "molar_mass.hexanediol above molar_mass.butanediol by IR-2",
        ),
        ("ir-2/overlap", &butanediol, &isomer, NO_IMPLICATION),
        (
            "ir-2/two-conventions",
            &butanediol,
            &in_kilograms,
            NO_IMPLICATION,
        ),
        (
            "ir-2/two-predicates",
            &butanediol,
            &labelled,
            NO_IMPLICATION,
        ),
    ] {
        for (a, b) in [(a, b), (b, a)] {
            let started = Instant::now();
            let result = ordered((&a.claim, &now(a)), (&b.claim, &now(b)));
            let logged = line(case, &[&a.claim, &b.claim], &result, started);
            check(case, fixture, result, logged);
        }
    }
    assert!(disagreements.is_empty(), "{}", disagreements.join("\n"));
    emit("bd075_07_interop_2.jsonl", &lines);
}

/// The planted disagreements: a wrong live interval, and handles that admit nothing now.
#[test]
fn a_wrong_interval_and_handles_not_in_force_fail_the_comparison() {
    let mut admitter = Admitter::new();
    let gram = MolarMassUnit::GramPerMole;
    let butanediol = admit(
        &mut admitter,
        "molar_mass.butanediol",
        molar_mass("C4H10O2", gram),
    );
    let hexanediol = admit(
        &mut admitter,
        "molar_mass.hexanediol",
        molar_mass("C6H14O2", gram),
    );
    let order = "molar_mass.hexanediol above molar_mass.butanediol by IR-2";
    let now = |admitter: &Admitter, a: &Admitted| {
        live(admitter, a.admission.handle(), &a.claim, &a.definition)
    };
    let pair = |a: &Result<KverAdmission, String>, b: &Result<KverAdmission, String>| {
        ordered((&butanediol.claim, a), (&hexanediol.claim, b))
    };
    let (a, b) = (now(&admitter, &butanediol), now(&admitter, &hexanediol));
    assert_eq!(agree("ir-2/disjoint", order, &pair(&a, &b)), Ok(()));

    // An interval K-VER never admitted, wide enough to hold 90 g/mol and hexanediol: both results move.
    let frame = TargetFrameRef::from_full_bytes([0x13; 32]);
    let convention = ConventionRef::from_full_bytes([1; 32]);
    let door = |claim: &ChemClaim<f64>, interval: (f64, f64)| {
        KverAdmission::issue_for_admission_fixtures(claim.id(), interval, convention, frame)
    };
    let wide = door(&butanediol.claim, (89.9, 118.2));
    let decision = threshold(
        &butanediol.claim,
        &grants(&butanediol.claim, MODEL_FREE, Some(&wide)),
        frame,
    );
    let error = agree("gr-7/honest", "above by GR-7", &decision).unwrap_err();
    assert!(
        error.contains("above by GR-7") && error.contains(&decision),
        "the failure names both results: {error}"
    );
    let moved = pair(&Ok(wide), &Ok(door(&hexanediol.claim, (118.17, 118.19))));
    assert_eq!(moved, NO_IMPLICATION);
    assert!(agree("ir-2/disjoint", order, &moved).is_err());

    // A verifier that issued no such receipt, the handle offered for another claim, and a revoked receipt.
    let stranger = Admitter::new();
    let foreign = pair(&now(&stranger, &butanediol), &b);
    let transferred = live(
        &admitter,
        butanediol.admission.handle(),
        &hexanediol.claim,
        &butanediol.definition,
    );
    assert_eq!(transferred, Err(NO_ADMISSION.to_owned()));
    assert!(admitter.revoke(butanediol.admission.handle().receipt()));
    let revoked = pair(&now(&admitter, &butanediol), &b);
    for (case, result) in [("not issued here", foreign), ("revoked", revoked)] {
        assert_eq!(result, NO_ADMISSION, "{case}");
        assert!(agree(case, order, &result).is_err(), "{case}");
    }
}
