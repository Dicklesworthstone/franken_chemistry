//! BD-552.01/.06: immutable class preimages, retained spellings, and fail-closed scientific transport.
mod support;

use fchem_elements::codec::{self, Encoder, Id};
use fchem_registry::{
    EquivalenceClass, EquivalencePurpose, ExactGraphInvariant, GraphInvariantProof,
    MaterialStateKind, Normalization, NormalizationId, NormalizationReceipt, RecordStore,
    RefusalCode, TransportQuery, TransportRequest, check_transport,
};
use std::time::Instant;
use support::{LogLine, Rng, case_seed, master_seed};

fn normalizer(version: u32) -> Normalization {
    Normalization::new(
        NormalizationId::new("test.canonical-graph").unwrap(),
        version,
    )
    .unwrap()
}
fn receipt(text: &str) -> NormalizationReceipt {
    NormalizationReceipt::from_smiles(normalizer(1), text).unwrap()
}
fn query(
    a: &NormalizationReceipt,
    b: &NormalizationReceipt,
    request: TransportRequest,
) -> TransportQuery {
    TransportQuery {
        source: a.source().id(),
        target: b.source().id(),
        request,
    }
}

#[test]
fn equivalent_spellings_share_class_but_keep_distinct_receipts_and_preimages() {
    for spellings in [
        ["CCO", "OCC", "[CH3][CH2][OH]"],
        ["c1ccccc1", "C1=CC=CC=C1", "c1c([H])cccc1"],
    ] {
        let records = spellings.map(receipt);
        let mut store = RecordStore::new();
        for (text, record) in spellings.iter().zip(&records) {
            assert_eq!(record.class(), records[0].class(), "{text}");
            assert_eq!(record.preimage(), text.as_bytes());
            store.insert(record.class()).unwrap();
            store.insert(record).unwrap();
            assert_eq!(
                store.get::<NormalizationReceipt>(&record.id()).unwrap(),
                Some(record.clone())
            );
            let encoded = codec::encode(record);
            assert_eq!(
                codec::encode(&codec::decode::<NormalizationReceipt>(&encoded).unwrap()),
                encoded
            );
        }
        assert_eq!(
            store.len(),
            4,
            "one class and three distinct spelling receipts"
        );
        assert_ne!(records[0].id(), records[1].id());
    }
}

#[test]
fn purpose_and_normalizer_are_part_of_identity() {
    let purposes = [
        EquivalencePurpose::ParentStructureRetrieval,
        EquivalencePurpose::TautomerFamilyRetrieval,
        EquivalencePurpose::IngredientSubstitution,
        EquivalencePurpose::PropertyTransfer {
            property: "tg_dsc_midpoint".into(),
            condition: "dry-1K-min".into(),
            material_state: Id::<MaterialStateKind>::from_full_bytes([9; 32]),
        },
    ];
    let mut ids = std::collections::BTreeSet::new();
    for purpose in purposes {
        let class = EquivalenceClass::declared(normalizer(1), purpose, b"normalized-form".to_vec())
            .unwrap();
        assert!(ids.insert(class.id()));
        let decoded: EquivalenceClass = codec::decode(&codec::encode(&class)).unwrap();
        assert_eq!(class, decoded);
    }
    let old = receipt("CCO");
    let new = NormalizationReceipt::from_smiles(normalizer(2), "CCO").unwrap();
    let other = NormalizationReceipt::from_smiles(
        Normalization::new(NormalizationId::new("other.normalizer").unwrap(), 1).unwrap(),
        "CCO",
    )
    .unwrap();
    assert_ne!(old.class().id(), new.class().id());
    assert_ne!(old.class().id(), other.class().id());
    assert_eq!(old.source(), new.source());
    assert_eq!(old.source(), other.source());
    assert!(old.class().id().display().starts_with("fchem:equiv:"));
}

#[test]
fn graph_proof_is_scoped_to_invariant_subjects_and_version() {
    let a = receipt("CCO");
    let b = receipt("OCC");
    let invariant = ExactGraphInvariant::ElementComposition;
    let proof = GraphInvariantProof::verify(a.class(), &a, &b, invariant).unwrap();
    let report = check_transport(
        a.class(),
        query(&a, &b, TransportRequest::ExactGraphInvariant(invariant)),
        Some(&proof),
    );
    assert!(report.outcome.is_ok());
    assert_eq!(report.purpose, EquivalencePurpose::CanonicalGraphIdentity);
    assert_eq!(report.rule, Some("canonical-graph-exact-invariant.v1"));
    let wrong_version = NormalizationReceipt::from_smiles(normalizer(2), "CCO").unwrap();
    let wrong_subject = receipt("CCN");
    for (class, q) in [
        (
            wrong_version.class(),
            query(&a, &b, TransportRequest::ExactGraphInvariant(invariant)),
        ),
        (
            a.class(),
            query(
                &a,
                &wrong_subject,
                TransportRequest::ExactGraphInvariant(invariant),
            ),
        ),
        (
            a.class(),
            query(
                &a,
                &b,
                TransportRequest::ExactGraphInvariant(ExactGraphInvariant::FormalCharge),
            ),
        ),
        (
            a.class(),
            query(&a, &b, TransportRequest::Property("density".into())),
        ),
        (
            a.class(),
            query(&a, &b, TransportRequest::MergePhysicalEvidence),
        ),
    ] {
        let refused = check_transport(class, q, Some(&proof));
        assert_eq!(
            refused.outcome.unwrap_err().code,
            RefusalCode::EquivalenceTransport
        );
        assert!(refused.rule.is_none());
    }
    assert!(GraphInvariantProof::verify(a.class(), &a, &wrong_subject, invariant).is_err());
    assert!(
        check_transport(
            a.class(),
            query(&a, &b, TransportRequest::ExactGraphInvariant(invariant)),
            None
        )
        .outcome
        .is_err()
    );
}

#[test]
fn retrieval_of_salt_parent_never_drops_counterions_or_transfers_properties() {
    let acid = receipt("CC(=O)O");
    let salt = receipt("CC(=O)[O-].[Na+]");
    let hydrate = receipt("CC(=O)[O-].[Na+].O");
    assert_ne!(acid.source().id(), salt.source().id());
    assert_ne!(salt.source().id(), hydrate.source().id());
    for purpose in [
        EquivalencePurpose::ParentStructureRetrieval,
        EquivalencePurpose::TautomerFamilyRetrieval,
    ] {
        let class =
            EquivalenceClass::declared(normalizer(1), purpose.clone(), b"acetate-parent".to_vec())
                .unwrap();
        for original in [&acid, &salt, &hydrate] {
            let member = NormalizationReceipt::declared(
                class.clone(),
                original.source().clone(),
                original.preimage().to_vec(),
                "externally-declared-parent-relation.v1".into(),
            )
            .unwrap();
            assert_eq!(member.source(), original.source());
            assert_eq!(member.preimage(), original.preimage());
            assert_eq!(
                codec::decode::<NormalizationReceipt>(&codec::encode(&member)).unwrap(),
                member
            );
            for request in [
                TransportRequest::Property("molar_mass".into()),
                TransportRequest::Property("phase_density".into()),
                TransportRequest::MergePhysicalEvidence,
            ] {
                let report = check_transport(&class, query(&acid, &member, request), None);
                assert_eq!(report.purpose, purpose);
                assert!(report.rule.is_none());
                assert_eq!(
                    report.outcome.unwrap_err().code.as_str(),
                    "FCHEM-ID-EQUIVALENCE-TRANSPORT"
                );
            }
        }
        assert!(
            GraphInvariantProof::verify(&class, &acid, &acid, ExactGraphInvariant::FormalCharge)
                .is_err()
        );
    }
}

#[test]
fn declarations_cannot_mint_graph_proofs_or_registered_transfer_models() {
    assert!(
        EquivalenceClass::declared(
            normalizer(1),
            EquivalencePurpose::CanonicalGraphIdentity,
            vec![0; 32]
        )
        .is_err()
    );
    let a = receipt("CCO");
    assert!(
        NormalizationReceipt::declared(
            a.class().clone(),
            a.source().clone(),
            b"CCO".to_vec(),
            "assertion".into()
        )
        .is_err()
    );
    let class = EquivalenceClass::declared(
        normalizer(1),
        EquivalencePurpose::PropertyTransfer {
            property: "density".into(),
            condition: "298K".into(),
            material_state: Id::<MaterialStateKind>::from_full_bytes([1; 32]),
        },
        b"declared-model".to_vec(),
    )
    .unwrap();
    assert_eq!(
        check_transport(
            &class,
            query(&a, &a, TransportRequest::Property("density".into())),
            None
        )
        .outcome
        .unwrap_err()
        .code,
        RefusalCode::EquivalenceTransport
    );
}

#[test]
fn open_attachment_graphs_do_not_prove_complete_species_invariants() {
    let open = receipt("*CC*");
    for invariant in [
        ExactGraphInvariant::ElementComposition,
        ExactGraphInvariant::FormalCharge,
    ] {
        assert_eq!(
            GraphInvariantProof::verify(open.class(), &open, &open, invariant)
                .unwrap_err()
                .code,
            RefusalCode::EquivalenceTransport
        );
    }
}

#[test]
fn decoder_rechecks_graph_receipt_and_rejects_forged_preimage() {
    let a = receipt("CCO");
    let mut bytes = codec::encode(&a);
    let pos = bytes.windows(3).rposition(|w| w == b"CCO").unwrap();
    bytes[pos + 2] = b'N';
    assert!(codec::decode::<NormalizationReceipt>(&bytes).is_err());
    let mut encoder = Encoder::new();
    encoder.str_field("org.franken-chemistry.equiv.v1");
    encoder.field(&normalizer(1));
    encoder.field(&0_u8);
    assert!(codec::decode::<EquivalenceClass>(&encoder.finish()).is_err());
    assert!(NormalizationId::new("").is_err());
    assert!(Normalization::new(NormalizationId::new("test").unwrap(), 0).is_err());
    assert_eq!(
        NormalizationReceipt::from_smiles(normalizer(1), "C1")
            .unwrap_err()
            .code()
            .unwrap()
            .as_str(),
        "FCHEM-IO-SMILES-SYNTAX"
    );
}

#[test]
fn seeded_serialization_and_version_properties_preserve_historical_bytes() {
    let started = Instant::now();
    let master = master_seed(0x0055_2001);
    for case in 0..1_000 {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let chain = "C".repeat(1 + rng.below(16) as usize);
        let terminal = if rng.below(2) == 0 { "O" } else { "N" };
        let a = receipt(&format!("{chain}{terminal}"));
        let b = receipt(&format!("{terminal}{chain}"));
        assert_eq!(a.class().id(), b.class().id(), "seed {seed}");
        let bytes = codec::encode(&a);
        let mut store = RecordStore::new();
        store.insert(&a).unwrap();
        let changed = NormalizationReceipt::from_smiles(
            normalizer(2 + rng.below(1000) as u32),
            &format!("{chain}{terminal}"),
        )
        .unwrap();
        store.insert(&changed).unwrap();
        assert_ne!(a.class().id(), changed.class().id(), "seed {seed}");
        assert_eq!(store.encoding(&a.id()).unwrap(), bytes, "seed {seed}");
        assert_eq!(
            store.get::<NormalizationReceipt>(&a.id()).unwrap(),
            Some(a),
            "seed {seed}"
        );
    }
    println!(
        "{}",
        LogLine::check(
            "BD-552.01",
            "equivalence/serialization-and-version",
            started
        )
        .input("seed", format!("seed:{master}"))
        .extra("cases", "1000".into())
        .render()
    );
}

#[test]
fn seeded_retrieval_queries_never_authorize_transport() {
    let started = Instant::now();
    let master = master_seed(0x0055_2006);
    for case in 0..1_000 {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let purpose = if rng.below(2) == 0 {
            EquivalencePurpose::ParentStructureRetrieval
        } else {
            EquivalencePurpose::TautomerFamilyRetrieval
        };
        let class = EquivalenceClass::declared(
            normalizer(1 + rng.below(10) as u32),
            purpose,
            rng.bytes32().to_vec(),
        )
        .unwrap();
        let q = TransportQuery {
            source: Id::from_full_bytes(rng.bytes32()),
            target: Id::from_full_bytes(rng.bytes32()),
            request: TransportRequest::Property(rng.ident(20)),
        };
        let report = check_transport(&class, q, None);
        assert_eq!(
            report.outcome.unwrap_err().code,
            RefusalCode::EquivalenceTransport,
            "seed {seed}"
        );
        assert!(report.rule.is_none(), "seed {seed}");
    }
    println!(
        "{}",
        LogLine::check("BD-552.06", "transport/retrieval-denial", started)
            .input("seed", format!("seed:{master}"))
            .extra("cases", "1000".into())
            .render()
    );
}
