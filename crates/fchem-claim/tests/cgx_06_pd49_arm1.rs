//! G-VV-CGX-06 slot handoff contract, PD-49 arm 1 (BD-048.06; §48.9; DR-X1-5; INV-RUNG-02): a state-sensitive slot
//! offered a `SlotClaim` whose subject is `(CandidateDesign, None)` refuses `FCHEM-ID-STATE-REQUIRED`.
//!
//! Green proves: over the checked-in slot registry (`crates/fchem-claim/data/slots.toml`), every state-sensitive slot
//! refuses a `None` subject with `FCHEM-ID-STATE-REQUIRED` (the rung-area spelling `FCHEM-RUNG-STATE-REQUIRED` names
//! the same refusal); the same fill at a realized `StateCheckpointRef` passes and carries its `SlotId`, a unit-checked
//! value, the subject and its validity domain; a state-independent slot takes a `None` subject; and over 1,000 seeded
//! random state-sensitive `SlotSpec`s (random `SlotId`, kind and §8.6 class, loaded through the registry) with random
//! values and designs, `None` always refuses and a checkpoint always passes.
//! Green does NOT prove: PD-49 arm 2 (a grant no input supports; BD-450, with `GrantSet`), CGX-06 over rung crates
//! (BD-136, M1: no rung crate exists), grants, that any provider is admitted, or that a checkpoint belongs to a
//! specimen of the subject's design (no specimen-to-design accessor exists yet).

mod support;

use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration, MaturityLevel, QuantityKind,
};
use fchem_claim::form::ClaimForm;
use fchem_claim::origin::ModelSource;
use fchem_claim::refs::{RunReceiptRef, RungId};
use fchem_claim::refusal::RefusalCode;
use fchem_claim::slot::registry::REGISTRY_TEXT;
use fchem_claim::slot::{
    ProviderRef, SlotClaim, SlotFill, SlotRegistry, SlotSpec, SlotSubject, SlotValue, StateClass,
    claim_subject,
};
use fchem_elements::codec::Id;
use fchem_formulation::{CandidateDesign, FormulationId, ProcessRouteId};
use fchem_specimen::{Reservoirs, SpecimenRef, StateCheckpointRef};
use fs_evidence::{Color, Evidence, ProvenanceHash, ValidityDomain};
use fs_qty::QtyAny;
use fs_qty::semantic::QuantityKind as Kind;
use std::time::Instant;
use support::{CheckLine, Rng, b3, case_seed, emit, master_seed};

const BEAD: &str = "BD-048.06";
const STAGE: &str = "cgx-06/pd-49-arm-1";
const CASES: u64 = 1_000;
const REFUSAL: &str = "FCHEM-ID-STATE-REQUIRED";

fn registry() -> SlotRegistry {
    SlotRegistry::load_default().expect("the checked-in slot registry loads")
}

fn design(rng: &mut Rng) -> CandidateDesign {
    CandidateDesign::new(
        FormulationId::from_full_bytes(rng.bytes32()),
        ProcessRouteId::from_full_bytes(rng.bytes32()),
    )
}

fn checkpoint(rng: &mut Rng) -> StateCheckpointRef {
    let seed = rng.bytes32();
    let specimen = SpecimenRef::measured(
        fchem_specimen::CandidateDesign {
            formulation: Id::from_full_bytes(seed),
            route: Id::from_full_bytes(rng.bytes32()),
        },
        1,
        &format!("lot-{}", rng.below(1 << 32)),
        fs_blake3::ContentHash(seed),
        "plate-2mm",
    )
    .expect("specimen");
    StateCheckpointRef::root(&specimen, "end-of-cure", "cgx-06.v1", Reservoirs::new())
        .expect("root checkpoint")
}

/// A value of `spec`'s kind: kelvin for a temperature, a fraction otherwise.
fn value(spec: &SlotSpec, rng: &mut Rng) -> SlotValue {
    let kind = spec.kind();
    let number = match kind {
        Kind::AbsoluteTemperature => 200.0 + rng.below(200) as f64,
        _ => rng.below(1_000) as f64 / 1_000.0,
    };
    SlotValue::new(QtyAny::new(number, kind.expected_dims()), kind).expect("slot value")
}

/// A provider's fill of `spec` for `subject`, with an `Estimated` declaration and a validity domain over `T`.
fn fill(spec: &SlotSpec, subject: SlotSubject, value: SlotValue, seed: u64) -> SlotFill {
    let f = Evidence::exact(value.value(), ProvenanceHash(seed));
    let mut model = f.model;
    model.validity = ValidityDomain::unconstrained().with("T", 250.0, 400.0);
    let evidence = Evidence {
        value,
        qoi: f.qoi,
        numerical: f.numerical,
        statistical: f.statistical,
        model,
        sensitivity: f.sensitivity,
        provenance: f.provenance,
        adjoint_ref: f.adjoint_ref,
    };
    let parts = ClaimParts {
        key: ClaimKey::new("slot.cgx-06").expect("key"),
        subject: claim_subject(&subject),
        evidence,
        form: ClaimForm::Absolute,
        quantity: QuantityKind::Empirical,
        provider_level: MaturityLevel::L2,
    };
    let declared = EstimatedDeclaration::new(Color::Estimated {
        estimator: "cgx-06-fixture.v1".into(),
        dispersion: 1.0,
    })
    .expect("declaration");
    let claim = ChemClaim::computed(
        parts,
        ModelSource::Rung(RungId::from_full_bytes([5; 32])),
        RunReceiptRef::from_full_bytes([6; 32]),
        declared,
    );
    SlotFill {
        subject,
        claim,
        anchor: None,
        provider: ProviderRef::new("fchem-rung-fixture", "FixtureOutput", "mc-cgx-06", "0.1.0")
            .expect("provider"),
        offered: spec.semantics().clone(),
        rank_validity: None,
        calibration: None,
    }
}

fn describe(subject: &SlotSubject) -> String {
    format!(
        "({}, {})",
        subject.0.id().display(),
        subject
            .1
            .as_ref()
            .map_or_else(|| "None".to_owned(), StateCheckpointRef::display)
    )
}

/// One §56.0 line for an arm, written to `<CARGO_TARGET_TMPDIR>/cgx_06_pd49_arm1_<arm>.jsonl` and printed.
fn log(
    arm: &str,
    started: Instant,
    refusal: Option<&'static str>,
    inputs: Vec<(String, String)>,
    extra: Vec<(&str, String)>,
) {
    let mut inputs = inputs;
    inputs.insert(0, ("registry".to_owned(), b3(REGISTRY_TEXT.as_bytes())));
    let mut fields = vec![("arm".to_owned(), format!("\"{arm}\""))];
    fields.extend(extra.into_iter().map(|(k, v)| (k.to_owned(), v)));
    let line = CheckLine {
        bead: BEAD,
        stage: STAGE.to_owned(),
        inputs,
        outcome: "PASS",
        refusal,
        extra: fields,
        started,
    }
    .render();
    emit(&format!("cgx_06_pd49_arm1_{arm}.jsonl"), &[line]);
}

/// Planted: every state-sensitive slot of the checked-in registry, offered a `(CandidateDesign, None)` subject,
/// refuses `FCHEM-ID-STATE-REQUIRED`.
#[test]
fn pd_49_arm_1_state_sensitive_slot_with_none_subject_refuses() {
    let started = Instant::now();
    let registry = registry();
    let mut rng = Rng::new(49);
    let mut refused = 0u64;
    for spec in registry.slots().filter(|s| s.state_sensitive()) {
        let v = value(spec, &mut rng);
        let subject = (design(&mut rng), None);
        let shown = describe(&subject);
        let err = SlotClaim::new(spec, fill(spec, subject, v, 1)).expect_err(&format!(
            "PD-49 arm 1 uncaught: slot {} with subject {shown}",
            spec.slot()
        ));
        assert_eq!(err.code, RefusalCode::StateRequired, "{}", err.reason);
        assert_eq!(err.code.as_str(), REFUSAL);
        assert_eq!(
            RefusalCode::parse("FCHEM-RUNG-STATE-REQUIRED"),
            Some(RefusalCode::StateRequired),
            "the rung-area spelling names the same refusal"
        );
        assert!(err.reason.contains(spec.slot().as_str()), "{}", err.reason);
        refused += 1;
    }
    assert!(
        refused >= 1,
        "the registry holds no state-sensitive slot: the arm would be vacuous"
    );
    log(
        "planted-none-subject",
        started,
        Some(REFUSAL),
        Vec::new(),
        vec![("state_sensitive_slots_refused", refused.to_string())],
    );
}

/// Honest: the same fills at a realized checkpoint pass and carry the slot id, the unit-checked value, the subject
/// and the validity domain; a state-independent slot passes with a `None` subject.
#[test]
fn pd_49_arm_1_honest_subject_with_checkpoint_passes() {
    let started = Instant::now();
    let registry = registry();
    let mut rng = Rng::new(50);
    let mut sensitive = 0u64;
    for spec in registry.slots() {
        let v = value(spec, &mut rng);
        let subject = if spec.state_sensitive() {
            sensitive += 1;
            (design(&mut rng), Some(checkpoint(&mut rng)))
        } else {
            (design(&mut rng), None)
        };
        let claim = SlotClaim::new(spec, fill(spec, subject.clone(), v, 2)).expect("honest fill");
        assert_eq!(claim.slot(), spec.slot());
        assert_eq!(claim.subject(), &subject);
        assert_eq!(claim.value(), &v);
        assert_eq!(claim.value().kind(), spec.kind());
        assert_eq!(
            claim.claim().evidence().model.validity.bounds().get("T"),
            Some(&(250.0, 400.0))
        );
        assert_eq!(claim.claim().subject(), &claim_subject(&subject));
    }
    assert!(sensitive >= 1);
    log(
        "honest-checkpoint-subject",
        started,
        None,
        Vec::new(),
        vec![("slots_filled", registry.slots().count().to_string())],
    );
}

const LAWS: [(&str, &str); 2] = [
    (
        "fs-material::visco::TemperatureShift",
        "reference temperature of the WLF/Arrhenius shift: absolute temperature, K",
    ),
    (
        "fs-material::phase::PcmComposite",
        "PCM mass fraction of the composite: dimensionless, 0 < w < 1",
    ),
];
const PIN: &str = "frankensim@dca8bbb841e4f1303660983800cd6b8f6343fa16";

/// One random state-sensitive `SlotSpec`, loaded through the registry: a random parameter of a catalogue law, a
/// random kind, and either a random §8.6 class or the default (no `state_sensitive` key).
fn random_state_sensitive_spec(rng: &mut Rng) -> SlotSpec {
    let (law, units) = LAWS[rng.below(2) as usize];
    let parameter = format!("p_{}", rng.below(1_000_000));
    let kind = if rng.chance(50) {
        "absolute-temperature"
    } else {
        "composition-mass-fraction"
    };
    let state = if rng.chance(50) {
        let class = StateClass::ALL[rng.below(StateClass::ALL.len() as u64) as usize];
        format!("state_class = \"{}\"\n", class.as_str())
    } else {
        String::new()
    };
    let text = format!(
        "schema = \"fchem.slots.v1\"\n\n[[law]]\nid = \"{law}\"\nversion = \"{PIN}\"\nunit_semantics = \"{units}\"\n\
         source = \"generated\"\n\n[[slot]]\nslot = \"{law}::{parameter}\"\nconsumer = \"{law}\"\n\
         consumer_version = \"{PIN}\"\nconsumer_unit_semantics = \"{units}\"\nkind = \"{kind}\"\nsemantics = \"scalar\"\n\
         {state}mandatory_axes = []\ncheaper_nulls = []\nmonotone_maps = []\n"
    );
    let registry = SlotRegistry::load_str(&text).expect("generated registry");
    let spec = registry.slots().next().expect("one slot").clone();
    assert!(
        spec.state_sensitive(),
        "generated slots default to state-sensitive"
    );
    spec
}

/// Property: over 1,000 seeded random state-sensitive `SlotSpec`s, values and designs, a `None` subject always
/// refuses `FCHEM-ID-STATE-REQUIRED` and a checkpoint always passes the subject check.
#[test]
fn pd_49_arm_1_refuses_exactly_when_the_checkpoint_is_missing() {
    let started = Instant::now();
    let master = master_seed(0x0c9e_0649);
    let (mut refused, mut passed) = (0u64, 0u64);
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let spec = random_state_sensitive_spec(&mut rng);
        let missing = rng.chance(50);
        let subject = (design(&mut rng), (!missing).then(|| checkpoint(&mut rng)));
        let shown = describe(&subject);
        let v = value(&spec, &mut rng);
        match (
            SlotClaim::new(&spec, fill(&spec, subject, v, seed)),
            missing,
        ) {
            (Err(e), true) if e.code == RefusalCode::StateRequired => refused += 1,
            (Ok(_), false) => passed += 1,
            (other, _) => panic!(
                "case {i} seed {seed} (master {master}): slot {} subject {shown} gave {:?}",
                spec.slot(),
                other.map(|c| c.slot().clone())
            ),
        }
    }
    assert!(refused > 0 && passed > 0);
    log(
        "property-random-specs",
        started,
        Some(REFUSAL),
        vec![("seed".to_owned(), format!("seed:{master}"))],
        vec![
            ("cases", CASES.to_string()),
            ("refused", refused.to_string()),
            ("passed", passed.to_string()),
        ],
    );
}
