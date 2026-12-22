//! BD-560.07: G-DATA-99 arm (b) shared-`T` (`PD-441`, set-intersection-only auditor fails) and
//! leakage arm (fitting leakage accepted as independent fails), 256-case renaming / added-exogenous
//! metamorphic, and `CONTRACT.md` conformance readback.

use fchem_claim::budget::UncertaintySourceId;
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_vv::gauntlet::target_audit::{
    AuditEdge, AuditEdgeKind, AuditNode, AuditNodeRole, CODE_CIRCULAR_TARGET, ScoreScope,
    SharedExogenousResidualSpec, TargetAudit, TargetClass, TargetRoot,
    compile_shared_t_residual_budget, naive_double_counted_shared_t_sd, score_target,
};
use fchem_vv::harness::log::{LogLine, b3, json_f64};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

const SEED_BD_560_07: u64 = 0xBD56_0007_2026_1220;

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n
    }
}

fn id32(seed: u8, tag: u8) -> [u8; 32] {
    let mut b = [0u8; 32];
    b[0] = seed;
    b[1] = tag;
    b
}

fn shared_t_fixture(with_leakage: bool) -> TargetAudit {
    let grp = DependenceGroupId::from_full_bytes(id32(71, 9));
    let ev = PhysicalMeasurementEventId::from_full_bytes(id32(71, 1));
    let root = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(71, 2)),
    });
    let mut nodes = vec![
        AuditNode {
            id: "target-dma-e".to_owned(),
            role: AuditNodeRole::TargetObservable {
                label: "DMA E' at 400+-2K".to_owned(),
            },
        },
        AuditNode {
            id: "exo-temp-400k".to_owned(),
            role: AuditNodeRole::ExogenousCondition {
                label: "T = 400 +- 2 K".to_owned(),
                source: Some(UncertaintySourceId::new("thermometer:dma-400k").unwrap()),
            },
        },
        AuditNode {
            id: "exo-geom".to_owned(),
            role: AuditNodeRole::ExogenousCondition {
                label: "specimen-geometry".to_owned(),
                source: Some(UncertaintySourceId::new("micrometer:spec-geom").unwrap()),
            },
        },
        AuditNode {
            id: "provider-recipe-e".to_owned(),
            role: AuditNodeRole::EvaluatedProvider {
                label: "recipe-to-modulus-nu1000".to_owned(),
            },
        },
    ];
    let mut edges = vec![
        AuditEdge {
            from: "exo-temp-400k".to_owned(),
            to: "target-dma-e".to_owned(),
            kind: AuditEdgeKind::ConditionsTarget,
        },
        AuditEdge {
            from: "exo-temp-400k".to_owned(),
            to: "provider-recipe-e".to_owned(),
            kind: AuditEdgeKind::ConditionsProvider,
        },
        AuditEdge {
            from: "exo-geom".to_owned(),
            to: "target-dma-e".to_owned(),
            kind: AuditEdgeKind::ConditionsTarget,
        },
        AuditEdge {
            from: "exo-geom".to_owned(),
            to: "provider-recipe-e".to_owned(),
            kind: AuditEdgeKind::ConditionsProvider,
        },
    ];
    if with_leakage {
        nodes.push(AuditNode {
            id: "fit-calib".to_owned(),
            role: AuditNodeRole::FittedOrAssumedInput {
                label: "in-sample-fit".to_owned(),
            },
        });
        edges.push(AuditEdge {
            from: "target-dma-e".to_owned(),
            to: "fit-calib".to_owned(),
            kind: AuditEdgeKind::ConsumedInProviderFit,
        });
        edges.push(AuditEdge {
            from: "fit-calib".to_owned(),
            to: "provider-recipe-e".to_owned(),
            kind: AuditEdgeKind::Feeds,
        });
    }
    TargetAudit::new(
        if with_leakage {
            "shared-t-with-fitting-leakage"
        } else {
            "shared-t-legitimate"
        },
        TargetClass::IndependentEndpoint,
        root,
        Some(grp),
        vec![ev],
        false,
        nodes,
        edges,
        None,
    )
    .unwrap()
}

/// Planted PD-441 defect: a naive set-intersection-only auditor that refuses whenever target and
/// provider share ANY upstream node (regardless of kind).
fn planted_pd441_set_intersection_refuses(audit: &TargetAudit) -> bool {
    let target_inputs: BTreeSet<&str> = audit
        .edges
        .iter()
        .filter(|e| e.to == "target-dma-e")
        .map(|e| e.from.as_str())
        .collect();
    let provider_inputs: BTreeSet<&str> = audit
        .edges
        .iter()
        .filter(|e| e.to == "provider-recipe-e")
        .map(|e| e.from.as_str())
        .collect();
    !target_inputs.is_disjoint(&provider_inputs)
}

#[test]
fn g_data_99_shared_t_planted_pd441_set_intersection_only_auditor_fails() {
    let started = Instant::now();
    let audit = shared_t_fixture(false);
    // The planted PD-441 auditor wrongly refuses because T and geometry appear in both dependency sets.
    let pd441_refused = planted_pd441_set_intersection_refuses(&audit);
    assert!(
        pd441_refused,
        "planted defect not detected (CGR-06): PD-441 set-intersection auditor did not trigger"
    );
    // Honest auditor MUST accept it (exposing PD-441 as a defect).
    let honest = score_target(&audit, None).expect("honest auditor accepts legitimate shared-T");
    assert!(matches!(honest.scope, ScoreScope::Conditional { .. }));

    let mut line = LogLine::check("BD-560.07", "shared-t", started);
    line.inputs
        .push(("fixture".into(), b3(audit.encode().as_bytes())));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_shared_t_honest_accepts_conditional_scope_with_single_counted_t() {
    let started = Instant::now();
    let audit = shared_t_fixture(false);
    let slope_pred = 3.0 * 1000.0 * 8.314_462_618 * 1.0e-6; // 0.024943388 MPa/K

    let spec = SharedExogenousResidualSpec {
        sigma_dma_mpa: 0.20,
        sigma_t_k: 2.0,
        slope_obs_mpa_per_k: slope_pred,
        slope_pred_mpa_per_k: slope_pred,
        temp_source_id: "thermometer:dma-400k".to_owned(),
        dma_source_id: "dma:noise".to_owned(),
    };
    let verdict = score_target(&audit, Some(&spec)).expect("honest shared-T accepted");
    assert!(matches!(verdict.scope, ScoreScope::Conditional { .. }));
    let sd_match = verdict.residual_sd_mpa.unwrap();
    let sd_opp = compile_shared_t_residual_budget(
        0.20,
        2.0,
        -0.05,
        slope_pred,
        "thermometer:dma-400k",
        "dma:noise",
    )
    .unwrap()
    .standard_sd()
    .unwrap();

    assert!((sd_match - 0.20000).abs() < 1e-5, "got {sd_match}");
    assert!((sd_opp - 0.24993).abs() < 1e-5, "got {sd_opp}");
    assert!(
        (naive_double_counted_shared_t_sd(0.20, 2.0, slope_pred, slope_pred) - 0.21208).abs()
            < 1e-5
    );
    assert!(
        (naive_double_counted_shared_t_sd(0.20, 2.0, -0.05, slope_pred) - 0.22910).abs() < 1e-5
    );

    let mut line = LogLine::check("BD-560.07", "shared-t", started);
    line.inputs
        .push(("fixture".into(), b3(audit.encode().as_bytes())));
    line.extra.push(("sd_matching".into(), json_f64(sd_match)));
    line.extra.push(("sd_opposite".into(), json_f64(sd_opp)));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_shared_t_planted_leakage_accepted_as_independent_fails() {
    let started = Instant::now();
    let leaked = shared_t_fixture(true);
    let err = score_target(&leaked, None)
        .expect_err("planted defect not detected (CGR-06): fitting leakage was accepted");
    assert_eq!(err.code, Some(CODE_CIRCULAR_TARGET));

    let mut line = LogLine::check("BD-560.07", "shared-t", started);
    line.inputs
        .push(("fixture".into(), b3(leaked.encode().as_bytes())));
    line.refusal = err.code.map(str::to_owned);
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_shared_t_honest_leakage_refuses_circular_target() {
    let started = Instant::now();
    let leaked = shared_t_fixture(true);
    let err = score_target(&leaked, None).expect_err("fitting leakage must refuse");
    assert_eq!(err.code, Some(CODE_CIRCULAR_TARGET));

    let mut line = LogLine::check("BD-560.07", "shared-t", started);
    line.inputs
        .push(("fixture".into(), b3(leaked.encode().as_bytes())));
    line.refusal = err.code.map(str::to_owned);
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_shared_t_property_renaming_and_added_exogenous_never_flips_verdicts_256_cases() {
    const CASES: usize = 256;
    let started = Instant::now();
    let mut rng = Rng(SEED_BD_560_07);

    let exo_labels = ["specimen-mass", "boundary-humidity", "plate-thickness", "clamp-torque"];
    for case in 0..CASES {
        let with_leak = rng.below(2) == 1;
        let base = shared_t_fixture(with_leak);
        let base_ok = score_target(&base, None).is_ok();

        // Add 1..=2 extra shared exogenous nodes.
        let mut nodes = base.nodes.clone();
        let mut edges = base.edges.clone();
        let extra_n = 1 + rng.below(2);
        for k in 0..extra_n {
            let nid = format!("added-exo-{case}-{k}");
            let lbl = exo_labels[rng.below(exo_labels.len())];
            nodes.push(AuditNode {
                id: nid.clone(),
                role: AuditNodeRole::ExogenousCondition {
                    label: lbl.to_owned(),
                    source: Some(UncertaintySourceId::new(&format!("exo:{lbl}:{case}:{k}")).unwrap()),
                },
            });
            edges.push(AuditEdge {
                from: nid.clone(),
                to: "target-dma-e".to_owned(),
                kind: AuditEdgeKind::ConditionsTarget,
            });
            edges.push(AuditEdge {
                from: nid,
                to: "provider-recipe-e".to_owned(),
                kind: AuditEdgeKind::ConditionsProvider,
            });
        }
        let expanded = TargetAudit::new(
            base.target_id.clone(),
            base.target_class.clone(),
            base.root.clone(),
            Some(base.dependence_group),
            base.events.clone(),
            false,
            nodes,
            edges,
            None,
        )
        .unwrap();

        // Rename every node including the T node.
        let mut rename = BTreeMap::new();
        for (i, n) in expanded.nodes.iter().enumerate() {
            rename.insert(n.id.clone(), format!("t-ren-{case}-{i}-{:x}", rng.next_u64() & 0xffff));
        }
        let edited = expanded.with_renamed_nodes(&rename).unwrap();
        let edited_res = score_target(&edited, None);
        assert_eq!(
            edited_res.is_ok(),
            base_ok,
            "seed={SEED_BD_560_07:#x} case={case} flipped verdict from ok={base_ok} to {edited_res:?}\nedited={edited:?}"
        );
    }

    let mut line = LogLine::check("BD-560.07", "shared-t", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_BD_560_07}")));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_shared_t_contract_conformance_entries_readback() {
    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read crates/fchem-vv/CONTRACT.md");
    for needle in [
        "G-DATA-99 arm (b) shared T",
        "PD-441",
        "g_data_99_shared_t::g_data_99_shared_t_planted_pd441_set_intersection_only_auditor_fails",
        "g_data_99_shared_t::g_data_99_shared_t_honest_accepts_conditional_scope_with_single_counted_t",
        "G-DATA-99 leakage",
        "fitting-leakage",
        "g_data_99_shared_t::g_data_99_shared_t_planted_leakage_accepted_as_independent_fails",
        "g_data_99_shared_t::g_data_99_shared_t_honest_leakage_refuses_circular_target",
    ] {
        assert!(
            contract.contains(needle),
            "crates/fchem-vv/CONTRACT.md missing G-DATA-99 shared-T/leakage conformance entry `{needle}`"
        );
    }
}
