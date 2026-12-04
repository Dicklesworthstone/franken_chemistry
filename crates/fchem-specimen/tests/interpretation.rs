//! BD-552.04: competing interpretations cite one evidence set, and supersession never rewrites a specimen.
//! M0 counts observation records, not independent events; identity operations grant no scientific authority.

mod support;

use fchem_elements::codec::{self, Encoder, Id};
use fchem_registry::{FormulationId, StructureRef};
use fchem_specimen::{
    Censoring, ChainRoot, EnsembleRef, InterpretationAssertion, InterpretationRevision,
    InterpretationRevisionId, InterpretationStore, ObservationDraft, ObservationRef,
    ObservationRefId, OfferedRoot, SpecimenRef,
};
use fs_blake3::ContentHash;
use fs_matdb::ObservationId;
use std::time::Instant;
use support::make::random_measured;
use support::{LogLine, Rng, b3};

const BEAD: &str = "BD-552.04";

fn specimen(seed: u64) -> SpecimenRef {
    random_measured(&mut Rng::new(seed))
}

fn observation(subject: &SpecimenRef, label: u8) -> ObservationRef {
    ObservationRef::new(
        subject,
        ObservationDraft {
            matdb: ObservationId(ContentHash([label; 32])),
            raw_artefact: ContentHash([label; 32]),
            method: "dsc-heat-cool-heat".into(),
            method_revision: "fixture-v1".into(),
            instrument: "fixture-dsc".into(),
            calibration: ContentHash([7; 32]),
            condition_trace: ContentHash([8; 32]),
            censoring: Censoring::Uncensored,
            rights: Some(Id::from_full_bytes([9; 32])),
            // Shared deliberately: distinct ObservationRefs do not establish independent events at M0.
            event: Some(Id::from_full_bytes([10; 32])),
            root: OfferedRoot::Chain(ChainRoot::LabAcquisition(ContentHash([11; 32]))),
        },
    )
    .unwrap()
}

fn structure(label: u8) -> InterpretationAssertion {
    InterpretationAssertion::Structure(StructureRef::formulation(&FormulationId::from_full_bytes(
        [label; 32],
    )))
}

fn revision(
    subject: &SpecimenRef,
    label: u8,
    evidence: &[ObservationRefId],
    supersedes: Option<InterpretationRevisionId>,
) -> InterpretationRevision {
    InterpretationRevision::new(
        subject.id(),
        structure(label),
        evidence.iter().copied(),
        supersedes,
    )
}

#[test]
fn competing_interpretations_share_evidence_and_preserve_specimen_history() {
    let start = Instant::now();
    let s = specimen(55204);
    let obs = observation(&s, 20);
    let specimen_bytes = codec::encode(&s);
    let observation_bytes = codec::encode(&obs);
    let mut store = InterpretationStore::new();
    store.insert_specimen(&s).unwrap();
    store.insert_observation(&obs).unwrap();
    store.insert_observation(&obs).unwrap();
    let before = store.evidence_count(s.id());
    let first = revision(&s, 1, &[obs.id()], None);
    let competing = revision(&s, 2, &[obs.id()], None);
    let first_id = store.insert_revision(&first).unwrap();
    let competing_id = store.insert_revision(&competing).unwrap();
    assert_ne!(first_id, competing_id);
    assert_eq!(store.live_revisions(s.id()).len(), 2);
    let next = InterpretationRevision::new(
        s.id(),
        InterpretationAssertion::Ensemble(
            EnsembleRef::new("fchem.grade-ensemble.v1", ContentHash([31; 32])).unwrap(),
        ),
        [obs.id()],
        Some(first_id),
    );
    let next_id = store.insert_revision(&next).unwrap();
    let live = store.live_revisions(s.id());
    assert_eq!(live.len(), 2);
    assert!(live.contains(&competing_id));
    assert!(live.contains(&next_id));
    assert!(!live.contains(&first_id));
    assert_eq!(store.revision(&first_id).unwrap(), Some(first.clone()));
    assert_eq!(store.revision(&next_id).unwrap(), Some(next.clone()));
    assert_eq!(store.insert_revision(&first).unwrap(), first_id);
    assert_eq!(
        store.live_revisions(s.id()),
        live,
        "replay resurrected a predecessor"
    );
    assert_eq!(store.revision_count(), 3);
    assert_eq!(
        store.specimen_count(),
        1,
        "interpretation became another specimen"
    );
    assert_eq!(
        store.observation_count(),
        1,
        "interpretation re-ingested an observation"
    );
    assert_eq!(store.evidence_count(s.id()), before);
    assert_eq!(
        codec::encode(&store.specimen(&s.id()).unwrap().unwrap()),
        specimen_bytes
    );
    assert_eq!(
        codec::encode(&store.observation(&obs.id()).unwrap().unwrap()),
        observation_bytes
    );
    assert!(next_id.display().starts_with("fchem:interp:"));
    assert_eq!(
        InterpretationRevisionId::from_display(&next_id.display()).unwrap(),
        next_id
    );
    assert_eq!(
        codec::decode::<InterpretationRevision>(&codec::encode(&next)).unwrap(),
        next
    );
    support::emit(
        "bd-552-04-competing-interpretations.jsonl",
        &[
            LogLine::check(BEAD, "interpretation/competing-revisions", start)
                .input("specimen", b3(&specimen_bytes))
                .input("observation", b3(&observation_bytes))
                .extra("evidence_before", before.to_string())
                .extra("evidence_after", store.evidence_count(s.id()).to_string())
                .render(),
        ],
    );
}

#[test]
fn missing_and_cross_specimen_links_refuse_without_changing_the_store() {
    let (a, b) = (specimen(1), specimen(2));
    let (oa, ob) = (observation(&a, 1), observation(&b, 2));
    let mut store = InterpretationStore::new();
    assert!(store.insert_observation(&oa).is_err());
    assert_eq!(store.observation_count(), 0);
    store.insert_specimen(&a).unwrap();
    store.insert_specimen(&b).unwrap();
    store.insert_observation(&oa).unwrap();
    store.insert_observation(&ob).unwrap();
    let base = revision(&a, 1, &[oa.id()], None);
    let base_id = store.insert_revision(&base).unwrap();
    let seal = store.seal();
    let live = store.live_revisions(a.id());
    for (case, bad) in [
        (
            "unregistered specimen",
            revision(&specimen(3), 1, &[], None),
        ),
        (
            "missing evidence",
            revision(&a, 1, &[ObservationRefId::from_full_bytes([100; 32])], None),
        ),
        ("foreign evidence", revision(&a, 1, &[ob.id()], None)),
        (
            "foreign predecessor",
            revision(&b, 1, &[ob.id()], Some(base_id)),
        ),
        (
            "missing predecessor",
            revision(
                &a,
                1,
                &[oa.id()],
                Some(InterpretationRevisionId::from_full_bytes([101; 32])),
            ),
        ),
    ] {
        assert!(store.insert_revision(&bad).is_err(), "accepted {case}");
        assert_eq!(store.seal(), seal, "{case} changed canonical records");
        assert_eq!(
            store.live_revisions(a.id()),
            live,
            "{case} changed live revisions"
        );
        assert_eq!(store.revision_count(), 1, "{case} changed revision index");
        assert_eq!(
            store.observation_count(),
            2,
            "{case} changed evidence count"
        );
    }
}

#[test]
fn interpretation_identity_binds_every_field_and_canonicalizes_evidence_sets() {
    let s = specimen(552);
    let (a, b) = (observation(&s, 1).id(), observation(&s, 2).id());
    let base = revision(&s, 1, &[a, b], None);
    assert_eq!(revision(&s, 1, &[b, a, a], None), base);
    for changed in [
        revision(&specimen(553), 1, &[a, b], None),
        revision(&s, 2, &[a, b], None),
        revision(&s, 1, &[a], None),
        revision(&s, 1, &[a, b], Some(base.id())),
    ] {
        assert_ne!(base.id(), changed.id());
    }
    let ensemble = |schema: &str, byte| {
        InterpretationRevision::new(
            s.id(),
            InterpretationAssertion::Ensemble(
                EnsembleRef::new(schema, ContentHash([byte; 32])).unwrap(),
            ),
            [a],
            None,
        )
    };
    assert_ne!(ensemble("grade.v1", 1).id(), ensemble("grade.v2", 1).id());
    assert_ne!(ensemble("grade.v1", 1).id(), ensemble("grade.v1", 2).id());
    assert_ne!(
        ensemble("grade.v1", 1).id(),
        revision(&s, 1, &[a], None).id()
    );
    for schema in ["", " grade.v1", "grade.v1\n", "1grade", "GRADE"] {
        assert!(EnsembleRef::new(schema, ContentHash([1; 32])).is_err());
    }
}

#[test]
fn imported_observation_cannot_relabel_a_synthetic_specimen_as_physical_evidence() {
    let physical = specimen(55204);
    let synthetic = support::make::random_virtual(&mut Rng::new(55205));
    let original = observation(&physical, 1);
    let mut bytes = codec::encode(&original);
    // Imported references carry only a specimen ID; decoding cannot resolve its physical/virtual origin.
    let start = 8 + codec::domain_tag::<ObservationRef>().len() + 2 * (8 + 32) + 8;
    assert_eq!(&bytes[start..start + 32], physical.id().as_bytes());
    bytes[start..start + 32].copy_from_slice(synthetic.id().as_bytes());
    let imported: ObservationRef = codec::decode(&bytes).unwrap();
    assert_eq!(imported.specimen(), synthetic.id());
    let mut store = InterpretationStore::new();
    store.insert_specimen(&synthetic).unwrap();
    let seal = store.seal();
    assert!(store.insert_observation(&imported).is_err());
    assert_eq!(store.seal(), seal, "rejected import changed records");
    assert_eq!(
        store.observation_count(),
        0,
        "predicted output became measured evidence"
    );
    assert_eq!(store.evidence_count(synthetic.id()), 0);
}

#[test]
fn supersession_without_citations_preserves_the_original_evidence() {
    let s = specimen(55206);
    let obs = observation(&s, 1);
    let mut store = InterpretationStore::new();
    store.insert_specimen(&s).unwrap();
    store.insert_observation(&obs).unwrap();
    let first = revision(&s, 1, &[obs.id()], None);
    let first_id = store.insert_revision(&first).unwrap();
    let next = revision(&s, 2, &[], Some(first_id));
    let next_id = store.insert_revision(&next).unwrap();
    assert_eq!(store.live_revisions(s.id()), vec![next_id]);
    assert!(
        store
            .revision(&next_id)
            .unwrap()
            .unwrap()
            .evidence()
            .is_empty()
    );
    assert_eq!(store.evidence_count(s.id()), 1);
    assert_eq!(store.observation(&obs.id()).unwrap(), Some(obs));
    assert_eq!(store.revision(&first_id).unwrap(), Some(first));
}

#[test]
fn decoder_rejects_reordered_duplicate_and_truncated_evidence() {
    let s = specimen(552);
    let a = ObservationRefId::from_full_bytes([1; 32]);
    let b = ObservationRefId::from_full_bytes([2; 32]);
    let valid = revision(&s, 1, &[a, b], None);
    for evidence in [vec![b, a], vec![a, a]] {
        let mut wire = Encoder::new();
        wire.str_field("org.franken-chemistry.interp.v1");
        wire.field(&s.id());
        wire.field(valid.assertion());
        wire.field(&evidence);
        wire.field(&Option::<InterpretationRevisionId>::None);
        assert!(codec::decode::<InterpretationRevision>(&wire.finish()).is_err());
    }
    let bytes = codec::encode(&valid);
    for end in 0..bytes.len() {
        assert!(
            codec::decode::<InterpretationRevision>(&bytes[..end]).is_err(),
            "truncation {end}"
        );
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(codec::decode::<InterpretationRevision>(&trailing).is_err());
    assert_eq!(
        codec::encode(&codec::decode::<InterpretationRevision>(&bytes).unwrap()),
        bytes
    );
}

#[test]
fn adding_many_revision_branches_never_changes_evidence_units() {
    let start = Instant::now();
    let seed = support::master_seed(0x5520_4000);
    let mut rng = Rng::new(seed);
    let s = specimen(seed);
    let first = observation(&s, 1);
    let second = observation(&s, 2);
    assert_eq!(first.event(), second.event());
    let mut store = InterpretationStore::new();
    store.insert_specimen(&s).unwrap();
    store.insert_observation(&first).unwrap();
    store.insert_observation(&second).unwrap();
    let before = store.evidence_count(s.id());
    assert_eq!(
        before, 2,
        "M0 counts ObservationRefs, not adjudicated physical events"
    );
    let mut ids = Vec::new();
    for case in 0..1_000 {
        let predecessor = (!ids.is_empty() && rng.below(3) != 0)
            .then(|| ids[rng.below(ids.len() as u64) as usize]);
        let assertion = InterpretationAssertion::Ensemble(
            EnsembleRef::new("fchem.ensemble-fixture.v1", ContentHash(rng.bytes32())).unwrap(),
        );
        let order = if rng.below(2) == 0 {
            [first.id(), second.id()]
        } else {
            [second.id(), first.id()]
        };
        let item = InterpretationRevision::new(s.id(), assertion, order, predecessor);
        let bytes = codec::encode(&item);
        let decoded = codec::decode::<InterpretationRevision>(&bytes).unwrap();
        assert_eq!(codec::encode(&decoded), bytes, "seed {seed} case {case}");
        ids.push(store.insert_revision(&decoded).unwrap());
        assert_eq!(
            store.evidence_count(s.id()),
            before,
            "seed {seed} case {case}: evidence inflated"
        );
        assert_eq!(
            store.specimen_count(),
            1,
            "seed {seed} case {case}: specimen duplicated"
        );
    }
    assert_eq!(store.specimen(&s.id()).unwrap(), Some(s.clone()));
    assert_eq!(store.observation(&first.id()).unwrap(), Some(first));
    assert_eq!(store.observation(&second.id()).unwrap(), Some(second));
    assert_eq!(store.revision_count(), 1_000);
    support::emit(
        "bd-552-04-interpretation-property.jsonl",
        &[
            LogLine::check(BEAD, "interpretation/evidence-count-invariant", start)
                .input("seed", format!("seed:{seed}"))
                .extra("cases", "1000".to_owned())
                .extra("evidence_before", before.to_string())
                .extra("evidence_after", store.evidence_count(s.id()).to_string())
                .render(),
        ],
    );
}
