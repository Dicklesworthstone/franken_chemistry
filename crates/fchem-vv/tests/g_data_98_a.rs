//! BD-559.04: G-DATA-98 arm (a) — ten copies of one biased table counted as ten independent
//! sources refuse `FCHEM-DATA-SPREAD-AS-UNCERTAINTY`; the honest result is one physical event
//! with no reference uncertainty, never a tiny one (CGR-06; §34.7, §48.2, §50.1).

use fchem_packs::identity::{DependenceGroupId, PhysicalMeasurementEventId};
use fchem_specimen::{LabId, TransferCondition};
use fchem_vv::gauntlet::pooling::{
    HierarchicalPoolingModel, PooledUncertainty, PoolingTransferRule, SourceObservation,
    pool_observations, reject_copies_counted_as_sources,
};
use fchem_vv::gauntlet::spread::CODE_SPREAD_AS_UNCERTAINTY;
use fchem_vv::harness::log::{LogLine, b3};
use std::collections::BTreeSet;
use std::time::Instant;

fn ten_copies_fixture() -> (HierarchicalPoolingModel, Vec<SourceObservation>) {
    let ev = PhysicalMeasurementEventId::from_full_bytes([0x98; 32]);
    let dg = DependenceGroupId::from_full_bytes([0x9a; 32]);
    let lab = LabId::new("lab:handbook-biased").expect("lab");
    let rows: Vec<SourceObservation> = (0..10)
        .map(|i| SourceObservation {
            row_id: format!("biased-table-copy-{i:02}"),
            event_id: ev,
            dependence_group: dg,
            lab_id: lab.clone(),
            method_key: "tg_dsc_midpoint".to_owned(),
            protocol_condition: "10_K_per_min".to_owned(),
            value: 254.2,
            sigma_r: 0.75,
        })
        .collect();
    let model = HierarchicalPoolingModel {
        model_id: "g-data-98-arm-a-model".to_owned(),
        registered_groups: BTreeSet::from([dg]),
        transfer_condition: TransferCondition::SameScopeOnly {
            source_text: "handbook-origin".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: None,
    };
    (model, rows)
}

#[test]
fn g_data_98_a_planted_copies_as_sources_refuses_spread_as_uncertainty() {
    let started = Instant::now();
    let (_, rows) = ten_copies_fixture();
    let res = reject_copies_counted_as_sources(&rows, 10);
    let Err(err) = res else {
        panic!("planted defect not detected (CGR-06): 10 copies counted as 10 sources was accepted");
    };
    assert_eq!(
        err.code,
        Some(CODE_SPREAD_AS_UNCERTAINTY),
        "expected {CODE_SPREAD_AS_UNCERTAINTY}, got {err:?}"
    );
    let mut line = LogLine::check("BD-559.04", "copies-as-sources", started);
    line.outcome = "PASS";
    line.refusal = err.code.map(str::to_owned);
    line.inputs
        .push(("fixture".into(), b3(b"g-data-98-arm-a-planted-10-copies")));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_98_a_honest_ten_copies_yield_one_event_and_no_reference_uncertainty() {
    let started = Instant::now();
    let (model, rows) = ten_copies_fixture();
    let res = pool_observations(Some(&model), &rows, false).expect("honest pooling of 10 copies");
    assert_eq!(
        res.uncertainty,
        PooledUncertainty::UndefinedSingleEvent {
            distinct_events: 1,
            raw_row_count: 10,
        },
        "honest arm must collapse 10 copies to 1 physical event with no reference uncertainty"
    );
    let mut line = LogLine::check("BD-559.04", "copies-honest-one-event", started);
    line.inputs
        .push(("fixture".into(), b3(b"g-data-98-arm-a-honest-10-copies")));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_98_a_contract_conformance_entry_readback() {
    let contract = include_str!("../CONTRACT.md");
    assert!(contract.contains("G-DATA-98"));
    assert!(contract.contains("copies-as-sources"));
    assert!(contract.contains("g_data_98_a::g_data_98_a_planted_copies_as_sources_refuses_spread_as_uncertainty"));
    assert!(contract.contains("g_data_98_a::g_data_98_a_honest_ten_copies_yield_one_event_and_no_reference_uncertainty"));
}
