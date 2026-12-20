//! BD-557.02: `ChainRoot` (`LabAcquisition`, `ReportedEvent`, `EvaluatedReference`) beside BD-555's
//! identities, ER-E1 root caps, shared `DependenceGroupId`, rootless handbook refusal, and 256-case
//! seeded serialization round-trip (§36.8; INV-DATA-160).

mod support;

use fchem_claim::refs::SpecimenRef;
use fchem_packs::Rule;
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, MeasurementModelRef,
    PhysicalMeasurementEventId, RawPayloadRef, RootEvidenceCap, admit_chain_root,
};
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit, master_seed};

const SEED_BD_557_02: u64 = 0xBD55_7002_2026_1220;

fn bytes32(rng: &mut Rng) -> [u8; 32] {
    let mut out = [0u8; 32];
    for chunk in out.chunks_exact_mut(8) {
        chunk.copy_from_slice(&rng.next_u64().to_le_bytes());
    }
    out
}

#[test]
fn bd_557_02_unit_three_roots_er_e1_cap_group_match_and_rootless_refusal() {
    let started = Instant::now();
    let mut logs = Vec::new();

    // 1. LabAcquisition admitted with UpToErV cap.
    let lab = ChainRoot::LabAcquisition {
        raw: RawPayloadRef([0x11; 32]),
        specimen: SpecimenRef::from_full_bytes([0x22; 32]),
    };
    assert_eq!(admit_chain_root(Some(&lab), &[]).unwrap(), RootEvidenceCap::UpToErV);
    assert_eq!(ChainRoot::parse(&lab.encode()).unwrap(), lab);
    logs.push(
        Line::check("BD-557.02", "chain-root/lab-acquisition", started)
            .input("root", b3(lab.encode().as_bytes()))
            .render(),
    );

    // 2. ReportedEvent admitted and capped at ER-E1 (§34.6).
    let reported = ChainRoot::ReportedEvent {
        event: PhysicalMeasurementEventId::from_full_bytes([0x33; 32]),
        occurrence: ExtractionOccurrenceId::from_full_bytes([0x44; 32]),
    };
    assert_eq!(
        admit_chain_root(Some(&reported), &[]).unwrap(),
        RootEvidenceCap::CappedAtErE1
    );
    assert_eq!(ChainRoot::parse(&reported.encode()).unwrap(), reported);
    logs.push(
        Line::check("BD-557.02", "chain-root/reported-event", started)
            .input("root", b3(reported.encode().as_bytes()))
            .render(),
    );

    // 3. EvaluatedReference admitted with matching DependenceGroupId and capped at ER-E1.
    let g_match = DependenceGroupId::from_full_bytes([0x55; 32]);
    let g_other = DependenceGroupId::from_full_bytes([0x66; 32]);
    let evaluated = ChainRoot::EvaluatedReference {
        evaluation: MeasurementModelRef([0x77; 32]),
        group: g_match,
    };
    assert_eq!(
        admit_chain_root(Some(&evaluated), &[g_match, g_match]).unwrap(),
        RootEvidenceCap::CappedAtErE1
    );
    assert_eq!(ChainRoot::parse(&evaluated.encode()).unwrap(), evaluated);

    // Mismatched DependenceGroupId is refused FCHEM-DATA-ROLE-DESTINATION.
    let mismatch_err = admit_chain_root(Some(&evaluated), &[g_match, g_other])
        .expect_err("mismatched EvaluatedReference group must refuse");
    assert_eq!(mismatch_err.rule, Rule::RoleDestination);
    assert_eq!(mismatch_err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    logs.push(
        Line::check("BD-557.02", "chain-root/evaluated-reference-group-mismatch", started)
            .input("root", b3(evaluated.encode().as_bytes()))
            .refused(&mismatch_err)
            .render(),
    );

    // 4. Rootless handbook value (SecondaryCompilation) is refused FCHEM-DATA-ROLE-DESTINATION.
    let rootless_err = admit_chain_root(None, &[]).expect_err("rootless value must refuse");
    assert_eq!(rootless_err.rule, Rule::RoleDestination);
    assert_eq!(rootless_err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    logs.push(
        Line::check("BD-557.02", "chain-root/rootless-handbook-refused", started)
            .input("root", b3(b"none"))
            .refused(&rootless_err)
            .render(),
    );

    emit("bd557_02_unit.jsonl", &logs);
}

#[test]
fn bd_557_02_property_256_seeded_chain_roots_roundtrip() {
    let started = Instant::now();
    let master = master_seed(SEED_BD_557_02);
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let root = match rng.below(3) {
            0 => ChainRoot::LabAcquisition {
                raw: RawPayloadRef(bytes32(&mut rng)),
                specimen: SpecimenRef::from_full_bytes(bytes32(&mut rng)),
            },
            1 => ChainRoot::ReportedEvent {
                event: PhysicalMeasurementEventId::from_full_bytes(bytes32(&mut rng)),
                occurrence: ExtractionOccurrenceId::from_full_bytes(bytes32(&mut rng)),
            },
            _ => ChainRoot::EvaluatedReference {
                evaluation: MeasurementModelRef(bytes32(&mut rng)),
                group: DependenceGroupId::from_full_bytes(bytes32(&mut rng)),
            },
        };
        let encoded = root.encode();
        let decoded = ChainRoot::parse(&encoded)
            .unwrap_or_else(|e| panic!("seed={seed} kind={} parse failed: {e}", root.kind_name()));
        assert_eq!(
            decoded, root,
            "seed={seed} kind={} round-trip mismatch: {root:?}",
            root.kind_name()
        );
    }
    let line = Line::check("BD-557.02", "chain-root/property/256", started)
        .input("seed", b3(format!("{master:016x}").as_bytes()))
        .extra("seed", format!("\"0x{master:016x}\""))
        .extra("cases", CASES.to_string())
        .render();
    emit("bd557_02_property.jsonl", &[line]);
}
