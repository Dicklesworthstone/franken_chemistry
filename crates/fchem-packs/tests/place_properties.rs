//! BD-557.05: Property & metamorphic tests for `place` eligibility:
//! 1. Non-widening property (256 seeded chains): appending ANY step to any chain NEVER widens its
//!    admissible destination set (§32.7 item 4, §36.8, R4 review).
//! 2. Replay metamorphic (256 seeded DSC/DMA extraction fixtures): replaying an observable
//!    extraction on the same raw payload yields a byte-identical measured-derived record that
//!    stays admissible to `Chemdb` (never becomes synthetic).

use fchem_claim::origin::OriginClass;
use fchem_claim::refs::SpecimenRef;
use fchem_packs::emit::place::{
    ChainStep, Destination, LatentInferenceSpec, OfferedChainRoot, PlacementCandidate,
    ProvenanceChain, StepReceiptKind, TransformRole, ValidationCap, check_place_eligibility,
    eligible_destinations_with_rights,
};
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, MeasurementModelRef,
    PhysicalMeasurementEventId, RawPayloadRef, RootEvidenceCap,
};
use fchem_packs::pack::PackRole;
use fchem_packs::rights::types::{
    CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordDraft,
    RightsSubject,
};
use std::collections::BTreeMap;

const SEED_NON_WIDENING: u64 = 0xBD55_7005_2026_1220;
const SEED_REPLAY: u64 = 0xBD55_7005_A202_6122;
const CASES: usize = 256;

struct XorShift64(u64);
impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

fn b3_hex(bytes: &[u8]) -> String {
    let h = fs_blake3::hash_domain("fchem.bd55705.v1", bytes);
    let mut s = String::from("b3:");
    for b in h.0 {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn full_rights(id: &str) -> RightsRecord {
    let mut grants = BTreeMap::new();
    for p in [Purpose::Obtain, Purpose::Retain, Purpose::Compute, Purpose::Validate] {
        grants.insert(p, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap());
    }
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source(id.to_owned()),
        grants,
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_hex(b"cc-by-4.0"),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_hex(id.as_bytes())],
        rationale: format!("bd-557.05 fixture {id}"),
        signed_by: [
            CuratorId::new("curator-1").unwrap(),
            CuratorId::new("curator-2").unwrap(),
        ],
    })
    .unwrap()
}

/// Deterministic extraction of a measured-derived observable (DSC latent heat or DMA storage modulus)
/// from a raw channel payload under declared baseline/window parameters (§36.8 replay metamorphic).
fn extract_measured_derived_record(
    raw_payload: &[u8],
    baseline_slope_milli: i64,
    window_lo_milli: i64,
    window_hi_milli: i64,
    specimen_bytes: [u8; 32],
) -> (Vec<u8>, ProvenanceChain) {
    let raw_hash = *fs_blake3::hash_domain("fchem.raw-payload.v1", raw_payload).as_bytes();
    let mut acc: i64 = 0;
    for (i, &b) in raw_payload.iter().enumerate() {
        acc = acc.wrapping_add((b as i64) * ((i as i64) + 1));
    }
    let extracted_milli = acc
        .wrapping_sub(baseline_slope_milli * (window_hi_milli - window_lo_milli))
        .abs();
    let record_text = format!(
        "fchem.extracted-observable.v1\nraw\t{}\nbaseline_slope_milli\t{baseline_slope_milli}\nwindow_lo_milli\t{window_lo_milli}\nwindow_hi_milli\t{window_hi_milli}\nvalue_milli\t{extracted_milli}\n",
        b3_hex(&raw_hash),
    );
    let model_ref = MeasurementModelRef(
        *fs_blake3::hash_domain("fchem.extraction-model.v1", record_text.as_bytes()).as_bytes(),
    );
    let chain = ProvenanceChain {
        root: OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
            raw: RawPayloadRef(raw_hash),
            specimen: SpecimenRef::from_full_bytes(specimen_bytes),
        }),
        primary_event_groups: vec![DependenceGroupId::from_full_bytes(specimen_bytes)],
        steps: vec![
            ChainStep {
                role: TransformRole::Acquisition,
                receipt: StepReceiptKind::IngestReceipt,
                measurement_model: Some(model_ref),
                uncertainty_stated: true,
                latent: None,
            },
            ChainStep {
                role: TransformRole::ObservableExtraction,
                receipt: StepReceiptKind::ExtractionReceipt,
                measurement_model: Some(model_ref),
                uncertainty_stated: true,
                latent: None,
            },
        ],
    };
    (record_text.into_bytes(), chain)
}

#[test]
fn bd_557_05_property_appending_step_never_widens_destination_256_cases() {
    let mut rng = XorShift64(SEED_NON_WIDENING);
    let rights = full_rights("non-widening");
    let d = Date::new(2026, 12, 20).unwrap();
    let g1 = DependenceGroupId::from_full_bytes([0x11; 32]);
    let g2 = DependenceGroupId::from_full_bytes([0x22; 32]);

    for case in 0..CASES {
        let root = match rng.below(7) {
            0 => OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
                raw: RawPayloadRef([0x01; 32]),
                specimen: SpecimenRef::from_full_bytes([0x02; 32]),
            }),
            1 => OfferedChainRoot::Authenticated(ChainRoot::ReportedEvent {
                event: PhysicalMeasurementEventId::from_full_bytes([0x03; 32]),
                occurrence: ExtractionOccurrenceId::from_full_bytes([0x04; 32]),
            }),
            2 => OfferedChainRoot::Authenticated(ChainRoot::EvaluatedReference {
                evaluation: MeasurementModelRef([0x05; 32]),
                group: g1,
            }),
            3 => OfferedChainRoot::RunReceipt([0x06; 32]),
            4 => OfferedChainRoot::VirtualSpecimen([0x07; 32]),
            5 => OfferedChainRoot::ShadowWorld(format!("shadow-{case}")),
            _ => OfferedChainRoot::RootlessSecondaryCompilation,
        };
        let n_steps = 1 + rng.below(8);
        let mut steps = Vec::with_capacity(n_steps + 1);
        for _ in 0..n_steps {
            let role = TransformRole::ALL[rng.below(TransformRole::ALL.len())];
            let latent = if role == TransformRole::LatentStateInference && rng.below(3) != 0 {
                Some(LatentInferenceSpec {
                    equation: "E_prime = 3 * nu_e * R * T".to_owned(),
                    input_digests: vec![[0xaa; 32]],
                    group: if rng.below(4) == 0 { g2 } else { g1 },
                })
            } else {
                None
            };
            steps.push(ChainStep {
                role,
                receipt: StepReceiptKind::RunReceipt,
                measurement_model: (rng.below(4) != 0).then_some(MeasurementModelRef([0xbb; 32])),
                uncertainty_stated: rng.below(4) != 0,
                latent,
            });
        }
        let chain = ProvenanceChain {
            root,
            primary_event_groups: vec![g1],
            steps,
        };
        let before = eligible_destinations_with_rights(&chain, &rights, d, true, true, None);

        // Append every possible role kind and confirm NONE ever widens the admissible destination set.
        for append_role in TransformRole::ALL {
            let mut after_chain = chain.clone();
            after_chain.steps.push(ChainStep {
                role: append_role,
                receipt: StepReceiptKind::ExtractionReceipt,
                measurement_model: Some(MeasurementModelRef([0xcc; 32])),
                uncertainty_stated: true,
                latent: (append_role == TransformRole::LatentStateInference).then(|| {
                    LatentInferenceSpec {
                        equation: "nu_e = E_prime / (3 * R * T)".to_owned(),
                        input_digests: vec![[0xdd; 32]],
                        group: g1,
                    }
                }),
            });
            let after = eligible_destinations_with_rights(&after_chain, &rights, d, true, true, None);
            assert!(
                after.is_subset(&before),
                "seed={SEED_NON_WIDENING:#x} case={case} append={append_role:?} widened destination set: before={before:?} after={after:?} chain={chain:?}"
            );
        }
    }
}

#[test]
fn bd_557_05_metamorphic_replayed_extraction_is_byte_identical_and_stays_chemdb_256_cases() {
    let mut rng = XorShift64(SEED_REPLAY);
    let rights = full_rights("replay");
    let d = Date::new(2026, 12, 20).unwrap();

    for case in 0..CASES {
        let len = 16 + rng.below(64);
        let raw_payload: Vec<u8> = (0..len).map(|_| (rng.next() & 0xff) as u8).collect();
        let baseline = (rng.below(200) as i64) - 100;
        let win_lo = 200 + (rng.below(100) as i64);
        let win_hi = win_lo + 10 + (rng.below(120) as i64);
        let mut spec = [0u8; 32];
        spec[0] = (case & 0xff) as u8;
        spec[1] = 0x57;

        let (bytes_1, chain_1) =
            extract_measured_derived_record(&raw_payload, baseline, win_lo, win_hi, spec);
        let (bytes_2, chain_2) =
            extract_measured_derived_record(&raw_payload, baseline, win_lo, win_hi, spec);
        assert_eq!(
            bytes_1, bytes_2,
            "seed={SEED_REPLAY:#x} case={case} replayed extraction bytes differed: h1={} h2={}",
            b3_hex(&bytes_1),
            b3_hex(&bytes_2)
        );
        assert_eq!(chain_1, chain_2);

        // Both runs stay physical measured-derived records admitted to Chemdb (never become synthetic!).
        let dec1 = check_place_eligibility(
            &PlacementCandidate {
                chain: &chain_1,
                origin: OriginClass::Measured,
                pack_role: PackRole::Observation,
                sidecar: None,
                rights: &rights,
                input_rights: &[],
                as_of: d,
                commercial: true,
                internal: true,
                freeze: None,
            },
            Destination::Chemdb,
        )
        .expect("first extraction must be admitted to Chemdb");
        let dec2 = check_place_eligibility(
            &PlacementCandidate {
                chain: &chain_2,
                origin: OriginClass::Measured,
                pack_role: PackRole::Observation,
                sidecar: None,
                rights: &rights,
                input_rights: &[],
                as_of: d,
                commercial: true,
                internal: true,
                freeze: None,
            },
            Destination::Chemdb,
        )
        .expect("replayed extraction must stay admitted to Chemdb");
        assert_eq!(dec1.validation_cap, ValidationCap::DirectPhysical(RootEvidenceCap::UpToErV));
        assert_eq!(dec1, dec2);
    }
}
