//! BD-560.06: G-DATA-99 Palle 2023 tautology arm and dependence-group arm (both directions live,
//! CGR-06), exhaustive 24-permutation NCO/OH ratio metamorphic, and `CONTRACT.md` conformance readback.
//!
//! Fixture structure reflects Palle et al. 2023 (DOI 10.3390/polym15051154, CC BY): four NCO/OH
//! ratios (0.5, 0.6, 0.7, 0.8), DMA at 10 Hz, E' and sol fraction as `IndependentEndpoint`s, and
//! V_e / nu_e derived from `E' = 3 nu_e R T` as `IndirectUnderModel`. Numeric values are the §34.7
//! closed-form synthetic fixture values (`E' = 10 MPa` at `400 K`), explicitly labelled synthetic.

use fchem_claim::budget::UncertaintySourceId;
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_vv::gauntlet::target_audit::{
    AuditEdge, AuditEdgeKind, AuditNode, AuditNodeRole, CODE_CIRCULAR_TARGET, ScoreScope,
    TargetAudit, TargetClass, TargetRoot, affine_modulus_from_nu_e, affine_nu_e_from_modulus,
    count_evidence_units, score_target, verify_derived_shares_group,
};
use fchem_vv::harness::log::{LogLine, b3};
use std::path::Path;
use std::time::Instant;

const PALLE_RATIOS: [f64; 4] = [0.5, 0.6, 0.7, 0.8];

fn id32(seed: u8, tag: u8) -> [u8; 32] {
    let mut b = [0u8; 32];
    b[0] = seed;
    b[1] = tag;
    b
}

/// Build the synthetic Palle-2023 fixture audits for one NCO/OH ratio index (`0..4`).
fn palle_ratio_audits(ratio_idx: usize, circular_provider: bool) -> (TargetAudit, TargetAudit, TargetAudit) {
    let r = PALLE_RATIOS[ratio_idx];
    let s = (ratio_idx as u8) + 10;
    let grp = DependenceGroupId::from_full_bytes(id32(s, 0xA0));
    let ev_dma = PhysicalMeasurementEventId::from_full_bytes(id32(s, 0x01));
    let ev_sol = PhysicalMeasurementEventId::from_full_bytes(id32(s, 0x02));
    let root_dma = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev_dma,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(s, 0x11)),
    });
    let root_sol = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev_sol,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(s, 0x12)),
    });

    // IndependentEndpoint 1: DMA E' at 10 Hz (synthetic fixture value 10 MPa at 400 K).
    let e_prime = TargetAudit::new(
        format!("palle-2023-synthetic-ratio-{r:.1}-e-prime"),
        TargetClass::IndependentEndpoint,
        root_dma.clone(),
        Some(grp),
        vec![ev_dma],
        false,
        vec![
            AuditNode {
                id: "target-e-prime".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: format!("DMA E' 10Hz synthetic r={r:.1}"),
                },
            },
            AuditNode {
                id: "exo-t".to_owned(),
                role: AuditNodeRole::ExogenousCondition {
                    label: "T=400K".to_owned(),
                    source: Some(UncertaintySourceId::new("thermometer:palle-dma").unwrap()),
                },
            },
            AuditNode {
                id: "provider".to_owned(),
                role: AuditNodeRole::EvaluatedProvider {
                    label: "recipe-to-modulus-v1".to_owned(),
                },
            },
        ],
        vec![
            AuditEdge {
                from: "exo-t".to_owned(),
                to: "target-e-prime".to_owned(),
                kind: AuditEdgeKind::ConditionsTarget,
            },
            AuditEdge {
                from: "exo-t".to_owned(),
                to: "provider".to_owned(),
                kind: AuditEdgeKind::ConditionsProvider,
            },
        ],
        None,
    )
    .unwrap();

    // IndependentEndpoint 2: Sol fraction (same specimen series group).
    let sol = TargetAudit::new(
        format!("palle-2023-synthetic-ratio-{r:.1}-sol"),
        TargetClass::IndependentEndpoint,
        root_sol,
        Some(grp),
        vec![ev_sol],
        false,
        vec![
            AuditNode {
                id: "target-sol".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: format!("sol-fraction synthetic r={r:.1}"),
                },
            },
            AuditNode {
                id: "provider".to_owned(),
                role: AuditNodeRole::EvaluatedProvider {
                    label: "network-sol-v1".to_owned(),
                },
            },
        ],
        vec![],
        None,
    )
    .unwrap();

    // IndirectUnderModel: nu_e derived from E' = 3 nu_e R T, sharing grp with e_prime.
    let mut nu_nodes = vec![
        AuditNode {
            id: "target-nu-e".to_owned(),
            role: AuditNodeRole::TargetObservable {
                label: format!("nu_e synthetic r={r:.1}"),
            },
        },
        AuditNode {
            id: "eq-affine".to_owned(),
            role: AuditNodeRole::MeasurementEquation {
                label: "E' = 3 nu_e R T".to_owned(),
            },
        },
        AuditNode {
            id: "exo-t".to_owned(),
            role: AuditNodeRole::ExogenousCondition {
                label: "T=400K".to_owned(),
                source: Some(UncertaintySourceId::new("thermometer:palle-dma").unwrap()),
            },
        },
        AuditNode {
            id: "provider".to_owned(),
            role: AuditNodeRole::EvaluatedProvider {
                label: if circular_provider {
                    "tautological-elasticity-law".to_owned()
                } else {
                    "recipe-to-topology-sr1b".to_owned()
                },
            },
        },
    ];
    let mut nu_edges = vec![
        AuditEdge {
            from: "eq-affine".to_owned(),
            to: "target-nu-e".to_owned(),
            kind: AuditEdgeKind::DerivesTarget,
        },
        AuditEdge {
            from: "exo-t".to_owned(),
            to: "target-nu-e".to_owned(),
            kind: AuditEdgeKind::ConditionsTarget,
        },
        AuditEdge {
            from: "exo-t".to_owned(),
            to: "provider".to_owned(),
            kind: AuditEdgeKind::ConditionsProvider,
        },
    ];
    if circular_provider {
        nu_edges.push(AuditEdge {
            from: "eq-affine".to_owned(),
            to: "provider".to_owned(),
            kind: AuditEdgeKind::ProviderAssumesLaw,
        });
    } else {
        nu_nodes.push(AuditNode {
            id: "recipe-stoich".to_owned(),
            role: AuditNodeRole::FittedOrAssumedInput {
                label: "recipe-nco-oh-stoich".to_owned(),
            },
        });
        nu_edges.push(AuditEdge {
            from: "recipe-stoich".to_owned(),
            to: "provider".to_owned(),
            kind: AuditEdgeKind::Feeds,
        });
    }

    let nu_e = TargetAudit::new(
        format!("palle-2023-synthetic-ratio-{r:.1}-nu-e"),
        TargetClass::IndirectUnderModel {
            equation: "E' = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber-elasticity-10Hz".to_owned()],
        },
        root_dma,
        Some(grp),
        vec![ev_dma],
        false,
        nu_nodes,
        nu_edges,
        Some(grp),
    )
    .unwrap();

    (e_prime, sol, nu_e)
}

#[test]
fn g_data_99_palle_planted_circular_target_scored_as_independent_fails() {
    let started = Instant::now();
    let (_e_prime, _sol, nu_circular) = palle_ratio_audits(0, true);
    // Confirm the closed-form tautology identity: 10 MPa at 400 K -> 1002.27 mol/m^3 -> 10 MPa.
    let nu_val = affine_nu_e_from_modulus(10.0, 400.0);
    assert!((affine_modulus_from_nu_e(nu_val, 400.0) - 10.0).abs() <= 1e-12);

    // Planted defect: circular target scored as independent MUST fail with FCHEM-DATA-CIRCULAR-TARGET.
    let res = score_target(&nu_circular, None);
    let err = res.expect_err("planted defect not detected (CGR-06): circular Palle target passed");
    assert_eq!(
        err.code,
        Some(CODE_CIRCULAR_TARGET),
        "expected {CODE_CIRCULAR_TARGET}, got {err:?}"
    );

    let mut line = LogLine::check("BD-560.06", "palle-2023", started);
    line.inputs
        .push(("fixture".into(), b3(nu_circular.encode().as_bytes())));
    line.refusal = err.code.map(str::to_owned);
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_palle_honest_refuses_tautology_and_accepts_conditional_nu_e() {
    let started = Instant::now();
    for idx in 0..PALLE_RATIOS.len() {
        let (e_prime, sol, nu_circular) = palle_ratio_audits(idx, true);
        let (_, _, nu_conditional) = palle_ratio_audits(idx, false);

        // Circular provider refused.
        let err = score_target(&nu_circular, None).expect_err("circular provider must refuse");
        assert_eq!(err.code, Some(CODE_CIRCULAR_TARGET));

        // Independent endpoints accepted.
        assert!(score_target(&e_prime, None).is_ok());
        assert!(score_target(&sol, None).is_ok());

        // Honest nu_e against recipe-to-topology provider accepted as conditional check even with shared T.
        let verdict = score_target(&nu_conditional, None)
            .expect("conditional recipe-to-topology check with shared T must pass");
        assert!(matches!(verdict.scope, ScoreScope::Conditional { .. }));
    }

    let mut line = LogLine::check("BD-560.06", "palle-2023", started);
    line.inputs.push(("fixture".into(), b3(b"palle-2023-honest")));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_palle_planted_two_unit_count_fails() {
    let started = Instant::now();
    let (e_prime, _sol, nu_e) = palle_ratio_audits(1, false);
    // Planted defect: nu_e recorded in a group of its own, so it and E' of the same specimens count as two
    // independent evidence units.
    let own_group = DependenceGroupId::from_full_bytes(id32(11, 0xB0));
    let planted = |derived_from| {
        TargetAudit::new(
            nu_e.target_id.clone(),
            nu_e.target_class.clone(),
            nu_e.root.clone(),
            Some(own_group),
            nu_e.events.clone(),
            false,
            nu_e.nodes.clone(),
            nu_e.edges.clone(),
            derived_from,
        )
    };
    let split = planted(None).unwrap();
    assert_eq!(count_evidence_units(&[&e_prime, &split]), 2, "the plant must really give two units");
    // Both guards catch it: the check against the observed endpoint, and construction once the origin is declared.
    assert!(
        verify_derived_shares_group(&split, &e_prime).is_err(),
        "planted defect not detected (CGR-06): nu_e and E' counted as two evidence units"
    );
    assert!(
        planted(Some(e_prime.dependence_group)).is_err(),
        "planted defect not detected (CGR-06): a derived target was recorded outside its endpoint's group"
    );
    // The honest record counts once.
    verify_derived_shares_group(&nu_e, &e_prime).expect("nu_e and E' share one group");
    assert_eq!(count_evidence_units(&[&e_prime, &nu_e]), 1);

    let mut line = LogLine::check("BD-560.06", "palle-2023", started);
    line.inputs
        .push(("fixture".into(), b3(e_prime.encode().as_bytes())));
    assert!(line.render().is_ok());
}

#[test]
fn g_data_99_palle_honest_nu_e_and_e_prime_share_one_dependence_group() {
    let started = Instant::now();
    for idx in 0..PALLE_RATIOS.len() {
        let (e_prime, _sol, nu_e) = palle_ratio_audits(idx, false);
        verify_derived_shares_group(&nu_e, &e_prime).expect("nu_e and E' share one group");
        assert_eq!(count_evidence_units(&[&e_prime, &nu_e]), 1);
    }

    let mut line = LogLine::check("BD-560.06", "palle-2023", started);
    line.inputs
        .push(("fixture".into(), b3(b"palle-2023-dependence-group")));
    assert!(line.render().is_ok());
}

fn all_24_permutations() -> Vec<[usize; 4]> {
    let mut out = Vec::with_capacity(24);
    let mut a = [0, 1, 2, 3];
    fn heap(k: usize, a: &mut [usize; 4], out: &mut Vec<[usize; 4]>) {
        if k == 1 {
            out.push(*a);
            return;
        }
        heap(k - 1, a, out);
        for i in 0..(k - 1) {
            if k.is_multiple_of(2) {
                a.swap(i, k - 1);
            } else {
                a.swap(0, k - 1);
            }
            heap(k - 1, a, out);
        }
    }
    heap(4, &mut a, &mut out);
    assert_eq!(out.len(), 24);
    out
}

#[test]
fn g_data_99_palle_metamorphic_all_24_ratio_permutations_preserve_verdicts() {
    let started = Instant::now();
    let eval_order = |order: [usize; 4]| -> (usize, usize, usize) {
        let mut taut_refusals = 0usize;
        let mut cond_accepts = 0usize;
        let mut all_audits = Vec::new();
        for idx in order {
            let (e_prime, _sol, nu_circ) = palle_ratio_audits(idx, true);
            let (_, _, nu_cond) = palle_ratio_audits(idx, false);
            if score_target(&nu_circ, None)
                .err()
                .and_then(|e| e.code)
                == Some(CODE_CIRCULAR_TARGET)
            {
                taut_refusals += 1;
            }
            if score_target(&nu_cond, None).is_ok() {
                cond_accepts += 1;
            }
            all_audits.push(e_prime);
            all_audits.push(nu_cond);
        }
        let refs: Vec<&TargetAudit> = all_audits.iter().collect();
        let units = count_evidence_units(&refs);
        (taut_refusals, cond_accepts, units)
    };

    let baseline = eval_order([0, 1, 2, 3]);
    assert_eq!(baseline, (4, 4, 4));

    for (perm_idx, order) in all_24_permutations().into_iter().enumerate() {
        let got = eval_order(order);
        assert_eq!(
            got, baseline,
            "permutation index={perm_idx} order={order:?} changed verdict from {baseline:?} to {got:?}"
        );
        let mut line = LogLine::check("BD-560.06", "palle-2023", started);
        line.inputs.push((
            format!("perm_{perm_idx:02}"),
            b3(format!("{perm_idx}:{order:?}").as_bytes()),
        ));
        assert!(line.render().is_ok());
    }
}

#[test]
fn g_data_99_palle_contract_conformance_entries_readback() {
    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read crates/fchem-vv/CONTRACT.md");
    for needle in [
        "G-DATA-99 arm (a) Palle 2023 tautology",
        "palle-2023-tautology",
        "g_data_99_palle::g_data_99_palle_planted_circular_target_scored_as_independent_fails",
        "g_data_99_palle::g_data_99_palle_honest_refuses_tautology_and_accepts_conditional_nu_e",
        "G-DATA-99 dependence group",
        "two-unit-count",
        "g_data_99_palle::g_data_99_palle_planted_two_unit_count_fails",
        "g_data_99_palle::g_data_99_palle_honest_nu_e_and_e_prime_share_one_dependence_group",
    ] {
        assert!(
            contract.contains(needle),
            "crates/fchem-vv/CONTRACT.md missing G-DATA-99 Palle conformance entry `{needle}`"
        );
    }
}
