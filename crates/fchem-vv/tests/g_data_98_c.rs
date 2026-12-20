//! BD-559.06: G-DATA-98 arm (c) — a between-lab component claimed without an identifying design
//! fails; two independent labs on one material and method yield a between-lab component when the
//! design identifies it (OPEN-ID-04, CGR-06; §8.4, §34.7, §48.2, §50.1).

use fchem_packs::identity::{DependenceGroupId, PhysicalMeasurementEventId};
use fchem_specimen::{LabId, TransferCondition};
use fchem_vv::gauntlet::pooling::{
    BetweenLabDesign, HierarchicalPoolingModel, PooledUncertainty, PoolingTransferRule,
    SourceObservation, pool_observations,
};
use fchem_vv::harness::log::{LogLine, b3, json_f64};
use std::collections::BTreeSet;
use std::time::Instant;

fn two_labs_rows() -> (DependenceGroupId, DependenceGroupId, Vec<SourceObservation>) {
    let dg1 = DependenceGroupId::from_full_bytes([0xc1; 32]);
    let dg2 = DependenceGroupId::from_full_bytes([0xc2; 32]);
    let rows = vec![
        SourceObservation {
            row_id: "lab-alpha-c18".to_owned(),
            event_id: PhysicalMeasurementEventId::from_full_bytes([0xa1; 32]),
            dependence_group: dg1,
            lab_id: LabId::new("lab:alpha").expect("lab"),
            method_key: "tm_dsc_onset".to_owned(),
            protocol_condition: "scan_rate=10_K_per_min".to_owned(),
            value: 301.1,
            sigma_r: 0.35,
        },
        SourceObservation {
            row_id: "lab-beta-c18".to_owned(),
            event_id: PhysicalMeasurementEventId::from_full_bytes([0xb1; 32]),
            dependence_group: dg2,
            lab_id: LabId::new("lab:beta").expect("lab"),
            method_key: "tm_dsc_onset".to_owned(),
            protocol_condition: "scan_rate=10_K_per_min".to_owned(),
            value: 302.5,
            sigma_r: 0.40,
        },
    ];
    (dg1, dg2, rows)
}

#[test]
fn g_data_98_c_planted_unidentified_between_lab_claim_fails() {
    let started = Instant::now();
    let (dg1, dg2, rows) = two_labs_rows();
    // Planted defect: claims a between-lab component without an identifying design (OPEN-ID-04).
    let unidentified_model = HierarchicalPoolingModel {
        model_id: "g-data-98-arm-c-unidentified".to_owned(),
        registered_groups: BTreeSet::from([dg1, dg2]),
        transfer_condition: TransferCondition::SameScopeOnly {
            source_text: "no-transfer-design".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: Some(BetweenLabDesign {
            design_id: "unidentified-pair".to_owned(),
            material_id: "n-octadecane".to_owned(),
            method_key: "tm_dsc_onset".to_owned(),
            independent_labs: BTreeSet::from([
                LabId::new("lab:alpha").unwrap(),
                LabId::new("lab:beta").unwrap(),
            ]),
            identified_by_transfer_design: false,
        }),
    };
    let res = pool_observations(Some(&unidentified_model), &rows, true);
    if res.is_ok() {
        panic!("planted defect not detected (CGR-06): unidentified between-lab claim was accepted");
    }

    let mut line = LogLine::check("BD-559.06", "unidentified-between-lab", started);
    line.outcome = "PASS";
    line.inputs
        .push(("fixture".into(), b3(b"g-data-98-arm-c-planted")));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_98_c_honest_identifying_two_lab_design_yields_between_lab_component() {
    let started = Instant::now();
    let (dg1, dg2, rows) = two_labs_rows();
    let identified_model = HierarchicalPoolingModel {
        model_id: "g-data-98-arm-c-identified".to_owned(),
        registered_groups: BTreeSet::from([dg1, dg2]),
        transfer_condition: TransferCondition::RegisteredTransfer {
            applicability: "interlab-dsc-round-robin".to_owned(),
            source_text: "iso-11357-round-robin-2026".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: Some(BetweenLabDesign {
            design_id: "rr-c18-2026".to_owned(),
            material_id: "n-octadecane".to_owned(),
            method_key: "tm_dsc_onset".to_owned(),
            independent_labs: BTreeSet::from([
                LabId::new("lab:alpha").unwrap(),
                LabId::new("lab:beta").unwrap(),
            ]),
            identified_by_transfer_design: true,
        }),
    };
    let res = pool_observations(Some(&identified_model), &rows, true)
        .expect("honest identifying two-lab design must yield a between-lab component");
    let PooledUncertainty::Pooled {
        sigma_between_lab: Some(s_l),
        sigma_pooled,
        ..
    } = res.uncertainty
    else {
        panic!("expected Pooled with Some(sigma_between_lab), got {:?}", res.uncertainty);
    };
    assert!(s_l > 0.0 && sigma_pooled > 0.0);

    let mut line = LogLine::check("BD-559.06", "two-labs-honest-identified", started);
    line.inputs
        .push(("fixture".into(), b3(b"g-data-98-arm-c-honest")));
    line.extra.push(("sigma_between_lab".into(), json_f64(s_l)));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_98_c_contract_conformance_entry_readback() {
    let contract = include_str!("../CONTRACT.md");
    assert!(contract.contains("G-DATA-98"));
    assert!(contract.contains("unidentified-between-lab"));
    assert!(contract.contains("g_data_98_c::g_data_98_c_planted_unidentified_between_lab_claim_fails"));
    assert!(contract.contains("g_data_98_c::g_data_98_c_honest_identifying_two_lab_design_yields_between_lab_component"));
}
