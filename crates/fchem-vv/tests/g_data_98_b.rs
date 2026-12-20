//! BD-559.05: G-DATA-98 arm (b) — a scan-rate spread added to a single measurand's uncertainty
//! fails (`FCHEM-DATA-SPREAD-AS-UNCERTAINTY`); two DSC scan rates for one Tg are NOT pooled
//! without a registered transfer model (CGR-06; §34.7, §48.2, §50.1).

use fchem_packs::identity::{DependenceGroupId, PhysicalMeasurementEventId};
use fchem_specimen::{LabId, TransferCondition};
use fchem_vv::gauntlet::pooling::{
    CODE_POOLING_UNREGISTERED, HierarchicalPoolingModel, PoolingTransferRule, SourceObservation,
    pool_observations, reject_scan_rate_spread_as_uncertainty,
};
use fchem_vv::gauntlet::spread::CODE_SPREAD_AS_UNCERTAINTY;
use fchem_vv::harness::log::{LogLine, b3};
use std::collections::BTreeSet;
use std::time::Instant;

fn two_scan_rates_fixture() -> (HierarchicalPoolingModel, Vec<SourceObservation>) {
    let dg1 = DependenceGroupId::from_full_bytes([0xb1; 32]);
    let dg2 = DependenceGroupId::from_full_bytes([0xb2; 32]);
    let lab = LabId::new("lab:dsc-alpha").expect("lab");
    let rows = vec![
        SourceObservation {
            row_id: "dsc-5kmin-row".to_owned(),
            event_id: PhysicalMeasurementEventId::from_full_bytes([0x05; 32]),
            dependence_group: dg1,
            lab_id: lab.clone(),
            method_key: "tg_dsc_midpoint".to_owned(),
            protocol_condition: "scan_rate=5_K_per_min".to_owned(),
            value: 249.5,
            sigma_r: 0.6,
        },
        SourceObservation {
            row_id: "dsc-20kmin-row".to_owned(),
            event_id: PhysicalMeasurementEventId::from_full_bytes([0x20; 32]),
            dependence_group: dg2,
            lab_id: lab,
            method_key: "tg_dsc_midpoint".to_owned(),
            protocol_condition: "scan_rate=20_K_per_min".to_owned(),
            value: 256.8,
            sigma_r: 0.6,
        },
    ];
    let model = HierarchicalPoolingModel {
        model_id: "g-data-98-arm-b-untransferred".to_owned(),
        registered_groups: BTreeSet::from([dg1, dg2]),
        transfer_condition: TransferCondition::SameScopeOnly {
            source_text: "same-lab-no-scan-transfer".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: None,
    };
    (model, rows)
}

#[test]
fn g_data_98_b_planted_scan_rate_spread_as_measurand_uncertainty_fails() {
    let started = Instant::now();
    let (model, rows) = two_scan_rates_fixture();
    let res = reject_scan_rate_spread_as_uncertainty(&rows, &model.protocol_rule);
    let Err(err) = res else {
        panic!("planted defect not detected (CGR-06): scan-rate spread added to single measurand uncertainty passed");
    };
    assert_eq!(err.code, Some(CODE_SPREAD_AS_UNCERTAINTY));

    let mut line = LogLine::check("BD-559.05", "scan-rate-spread", started);
    line.outcome = "PASS";
    line.refusal = err.code.map(str::to_owned);
    line.inputs
        .push(("fixture".into(), b3(b"g-data-98-arm-b-planted-scan-rate")));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_98_b_honest_two_scan_rates_not_pooled_without_transfer_model() {
    let started = Instant::now();
    let (model, rows) = two_scan_rates_fixture();
    let err = pool_observations(Some(&model), &rows, false)
        .expect_err("honest path must leave two DSC scan rates unpooled without a registered transfer model");
    assert_eq!(err.code, Some(CODE_POOLING_UNREGISTERED));

    let mut line = LogLine::check("BD-559.05", "scan-rate-honest-unpooled", started);
    line.outcome = "PASS";
    line.refusal = err.code.map(str::to_owned);
    line.inputs
        .push(("fixture".into(), b3(b"g-data-98-arm-b-honest-unpooled")));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_98_b_contract_conformance_entry_readback() {
    let contract = include_str!("../CONTRACT.md");
    assert!(contract.contains("G-DATA-98"));
    assert!(contract.contains("scan-rate-spread"));
    assert!(contract.contains("g_data_98_b::g_data_98_b_planted_scan_rate_spread_as_measurand_uncertainty_fails"));
    assert!(contract.contains("g_data_98_b::g_data_98_b_honest_two_scan_rates_not_pooled_without_transfer_model"));
}
