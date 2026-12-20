//! BD-559.03: Registered hierarchical pooling over dependence groups and transfer conditions;
//! unregistered pooling refuses `FCHEM-DATA-POOLING-UNREGISTERED`; ten copies of one table give
//! one event with undefined spread; differing scan rates are unpooled without a transfer model;
//! 256-case seeded duplication non-shrinkage property and independent-event splitting metamorphic.

use fchem_packs::identity::{DependenceGroupId, PhysicalMeasurementEventId};
use fchem_specimen::{LabId, TransferCondition};
use fchem_vv::gauntlet::pooling::{
    BetweenLabDesign, CODE_POOLING_UNREGISTERED, HierarchicalPoolingModel, PooledUncertainty,
    PoolingTransferRule, SourceObservation, pool_observations,
};
use fchem_vv::harness::log::{LogLine, b3, json_f64};
use std::collections::BTreeSet;
use std::time::Instant;

const SEED_DUP: u64 = 0xBD55_9003_2026_1220;
const SEED_SPLIT: u64 = 0xBD55_9003_A202_6122;
const CASES: usize = 256;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / ((1u64 << 53) as f64)
    }
}

fn ev(n: u64) -> PhysicalMeasurementEventId {
    let mut b = [0u8; 32];
    b[..8].copy_from_slice(&n.to_le_bytes());
    b[8] = 0xe1;
    PhysicalMeasurementEventId::from_full_bytes(b)
}

fn dg(n: u64) -> DependenceGroupId {
    let mut b = [0u8; 32];
    b[..8].copy_from_slice(&n.to_le_bytes());
    b[8] = 0xd1;
    DependenceGroupId::from_full_bytes(b)
}

fn lab(name: &str) -> LabId {
    LabId::new(name).expect("valid lab id")
}

fn obs(
    row: &str,
    event_n: u64,
    group_n: u64,
    lab_name: &str,
    cond: &str,
    val: f64,
    sig_r: f64,
) -> SourceObservation {
    SourceObservation {
        row_id: row.to_owned(),
        event_id: ev(event_n),
        dependence_group: dg(group_n),
        lab_id: lab(lab_name),
        method_key: "tg_dsc_midpoint".to_owned(),
        protocol_condition: cond.to_owned(),
        value: val,
        sigma_r: sig_r,
    }
}

#[test]
fn bd_559_03_unit_unregistered_refusal_copies_scan_rates_and_between_lab() {
    let started = Instant::now();

    // 1. No registered hierarchical model -> refuses FCHEM-DATA-POOLING-UNREGISTERED, no pooled value.
    let rows = vec![
        obs("r1", 1, 1, "lab:a", "10_K_per_min", 250.0, 1.0),
        obs("r2", 2, 2, "lab:b", "10_K_per_min", 253.0, 1.2),
    ];
    let err = pool_observations(None, &rows, false)
        .expect_err("pooling without registered model must refuse");
    assert_eq!(err.code, Some(CODE_POOLING_UNREGISTERED));
    let mut line = LogLine::check("BD-559.03", "unregistered-pooling", started);
    line.outcome = "PASS";
    line.refusal = err.code.map(str::to_owned);
    line.inputs
        .push(("rows".into(), b3(b"bd55903-unregistered")));
    let rendered = line.render().expect("valid §56.0 line");
    assert!(rendered.contains(CODE_POOLING_UNREGISTERED));

    // Unregistered DependenceGroupId also refuses FCHEM-DATA-POOLING-UNREGISTERED.
    let partial_model = HierarchicalPoolingModel {
        model_id: "hier-partial".to_owned(),
        registered_groups: BTreeSet::from([dg(1)]),
        transfer_condition: TransferCondition::SameScopeOnly {
            source_text: "same-lab".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: None,
    };
    let err2 = pool_observations(Some(&partial_model), &rows, false)
        .expect_err("unregistered group must refuse");
    assert_eq!(err2.code, Some(CODE_POOLING_UNREGISTERED));

    // 2. Ten copies of one table -> one event with undefined spread, never small.
    let copies: Vec<SourceObservation> = (0..10)
        .map(|i| obs(&format!("copy-{i}"), 99, 1, "lab:a", "10_K_per_min", 251.4, 0.8))
        .collect();
    let res_copies = pool_observations(Some(&partial_model), &copies, false)
        .expect("single-event deduplication returns UndefinedSingleEvent");
    assert_eq!(
        res_copies.uncertainty,
        PooledUncertainty::UndefinedSingleEvent {
            distinct_events: 1,
            raw_row_count: 10,
        }
    );

    // 3. Two DSC scan rates for one Tg without a registered transfer model are NOT pooled.
    let scan_model = HierarchicalPoolingModel {
        model_id: "hier-scan-same".to_owned(),
        registered_groups: BTreeSet::from([dg(1), dg(2)]),
        transfer_condition: TransferCondition::SameScopeOnly {
            source_text: "same-lab".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: None,
    };
    let two_rates = vec![
        obs("rate-5", 10, 1, "lab:a", "5_K_per_min", 248.0, 0.9),
        obs("rate-20", 11, 2, "lab:a", "20_K_per_min", 256.0, 0.9),
    ];
    let err_rates = pool_observations(Some(&scan_model), &two_rates, false)
        .expect_err("two scan rates without transfer model must not pool");
    assert_eq!(err_rates.code, Some(CODE_POOLING_UNREGISTERED));

    // With a registered transfer model, the two scan rates pool with transfer uncertainty included.
    let transfer_model = HierarchicalPoolingModel {
        model_id: "hier-scan-transfer".to_owned(),
        registered_groups: BTreeSet::from([dg(1), dg(2)]),
        transfer_condition: TransferCondition::RegisteredTransfer {
            applicability: "dsc-scan-rate-5-to-20".to_owned(),
            source_text: "moynihan-shift-cal".to_owned(),
        },
        protocol_rule: PoolingTransferRule::RegisteredMethodTransfer {
            transfer_model_id: "dsc-moynihan-v1".to_owned(),
            from_condition: "5_K_per_min".to_owned(),
            to_condition: "20_K_per_min".to_owned(),
            shift: 7.5,
            sigma_transfer: 1.5,
        },
        between_lab_design: None,
    };
    let pooled_rates = pool_observations(Some(&transfer_model), &two_rates, false)
        .expect("registered transfer model allows pooling across scan rates");
    match pooled_rates.uncertainty {
        PooledUncertainty::Pooled { sigma_pooled, .. } => assert!(sigma_pooled >= 0.75),
        other => panic!("expected Pooled, got {other:?}"),
    }

    // 4. Two independent labs yield a between-lab component ONLY under an identifying design.
    let no_design_model = HierarchicalPoolingModel {
        model_id: "hier-no-design".to_owned(),
        registered_groups: BTreeSet::from([dg(1), dg(2)]),
        transfer_condition: TransferCondition::SameScopeOnly {
            source_text: "same-lab-only".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: None,
    };
    assert!(pool_observations(Some(&no_design_model), &rows, true).is_err());

    let id_design_model = HierarchicalPoolingModel {
        model_id: "hier-interlab".to_owned(),
        registered_groups: BTreeSet::from([dg(1), dg(2)]),
        transfer_condition: TransferCondition::RegisteredTransfer {
            applicability: "interlab-iso11357".to_owned(),
            source_text: "round-robin-2026".to_owned(),
        },
        protocol_rule: PoolingTransferRule::SameProtocolOnly,
        between_lab_design: Some(BetweenLabDesign {
            design_id: "rr-2026".to_owned(),
            material_id: "pu-foam-a".to_owned(),
            method_key: "tg_dsc_midpoint".to_owned(),
            independent_labs: BTreeSet::from([lab("lab:a"), lab("lab:b")]),
            identified_by_transfer_design: true,
        }),
    };
    let interlab = pool_observations(Some(&id_design_model), &rows, true)
        .expect("identifying two-lab design yields between-lab component");
    match interlab.uncertainty {
        PooledUncertainty::Pooled {
            sigma_between_lab: Some(s_l),
            ..
        } => assert!(s_l > 0.0),
        other => panic!("expected Some(sigma_between_lab), got {other:?}"),
    }
}

#[test]
fn bd_559_03_property_duplication_never_shrinks_and_splitting_keeps_events_256_cases() {
    let started = Instant::now();
    let mut rng = Rng(SEED_DUP);

    // 1. Duplication property (256 cases): duplicating any source (reprint OR copied table in same group) NEVER shrinks sigma_pooled.
    for case in 0..CASES {
        let n_groups = 1 + rng.below(5);
        let mut reg_groups = BTreeSet::new();
        let mut rows = Vec::new();
        let mut next_ev = 1u64;
        for g in 1..=(n_groups as u64) {
            reg_groups.insert(dg(g));
            let k = 1 + rng.below(4);
            for j in 0..k {
                let val = 240.0 + 30.0 * rng.unit();
                let sig = 0.2 + 2.0 * rng.unit();
                rows.push(obs(
                    &format!("c{case}-g{g}-e{j}"),
                    next_ev,
                    g,
                    &format!("lab:l{g}"),
                    "10_K_per_min",
                    val,
                    sig,
                ));
                next_ev += 1;
            }
        }
        let model = HierarchicalPoolingModel {
            model_id: format!("hier-prop-{case}"),
            registered_groups: reg_groups,
            transfer_condition: TransferCondition::SameScopeOnly {
                source_text: "fixture".to_owned(),
            },
            protocol_rule: PoolingTransferRule::SameProtocolOnly,
            between_lab_design: None,
        };
        let base = pool_observations(Some(&model), &rows, false).expect("base pool");

        // Duplicate a randomly chosen source both as an exact reprint (same event_id) and as a copied table row in the same dependence group.
        let pick = rows[rng.below(rows.len())].clone();
        let mut dup_reprint = rows.clone();
        let mut rep = pick.clone();
        rep.row_id = format!("{}-reprint", pick.row_id);
        dup_reprint.push(rep);

        let mut dup_copied_table = rows.clone();
        let mut copied = pick.clone();
        copied.row_id = format!("{}-copied-table", pick.row_id);
        copied.event_id = ev(next_ev + 1000);
        dup_copied_table.push(copied);

        let res_rep = pool_observations(Some(&model), &dup_reprint, false).expect("reprint pool");
        let res_cop = pool_observations(Some(&model), &dup_copied_table, false).expect("copied pool");

        match (&base.uncertainty, &res_rep.uncertainty) {
            (
                PooledUncertainty::UndefinedSingleEvent { .. },
                PooledUncertainty::UndefinedSingleEvent { distinct_events, .. },
            ) => assert_eq!(*distinct_events, 1, "seed={SEED_DUP:#x} case={case}"),
            (
                PooledUncertainty::Pooled { sigma_pooled: s0, .. },
                PooledUncertainty::Pooled { sigma_pooled: s1, .. },
            ) => assert!(
                *s1 + 1e-15 >= *s0,
                "seed={SEED_DUP:#x} case={case} reprint shrank pooled uncertainty: base={s0} after={s1} rows={rows:?}"
            ),
            (a, b) => panic!("seed={SEED_DUP:#x} case={case} unexpected transition {a:?} -> {b:?}"),
        }
        if let (
            PooledUncertainty::Pooled { sigma_pooled: s0, .. },
            PooledUncertainty::Pooled { sigma_pooled: s2, .. },
        ) = (&base.uncertainty, &res_cop.uncertainty)
        {
            assert!(
                *s2 + 1e-15 >= *s0,
                "seed={SEED_DUP:#x} case={case} copied table row in same group shrank pooled uncertainty: base={s0} after={s2} rows={rows:?}"
            );
        }
    }

    // 2. Metamorphic splitting (256 cases): splitting one paper's independent events keeps them distinct.
    let mut rng_split = Rng(SEED_SPLIT);
    for case in 0..CASES {
        let n_indep = 2 + rng_split.below(6);
        let mut rows = Vec::new();
        for i in 0..n_indep {
            let val = 245.0 + 20.0 * rng_split.unit();
            let sig = 0.5 + rng_split.unit();
            rows.push(obs(
                &format!("paper-ev-{i}"),
                (i + 1) as u64,
                1,
                "lab:paper",
                "10_K_per_min",
                val,
                sig,
            ));
        }
        let model = HierarchicalPoolingModel {
            model_id: format!("hier-split-{case}"),
            registered_groups: BTreeSet::from([dg(1)]),
            transfer_condition: TransferCondition::SameScopeOnly {
                source_text: "paper".to_owned(),
            },
            protocol_rule: PoolingTransferRule::SameProtocolOnly,
            between_lab_design: None,
        };
        let res = pool_observations(Some(&model), &rows, false).expect("split pool");
        match res.uncertainty {
            PooledUncertainty::Pooled {
                distinct_events,
                distinct_groups,
                ..
            } => {
                assert_eq!(
                    distinct_events, n_indep,
                    "seed={SEED_SPLIT:#x} case={case} lost independent events"
                );
                assert_eq!(distinct_groups, 1);
            }
            other => panic!("seed={SEED_SPLIT:#x} case={case} expected Pooled, got {other:?}"),
        }
    }

    let mut line = LogLine::check("BD-559.03", "property-duplication-and-split", started);
    line.inputs.push((
        "seeds".into(),
        b3(format!("dup:{SEED_DUP:#x}:split:{SEED_SPLIT:#x}:cases:{CASES}").as_bytes()),
    ));
    line.extra.push(("cases".into(), json_f64(CASES as f64)));
    assert!(line.render().is_ok());
}
