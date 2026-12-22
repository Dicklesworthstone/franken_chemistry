//! BD-560.02: Classify each shared node and each target per the §34.7 table, with per-class and
//! per-graph-case unit tests plus 256-case unrelated-node and node-renaming metamorphics.

use fchem_claim::budget::UncertaintySourceId;
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_vv::gauntlet::target_audit::{
    AuditEdge, AuditEdgeKind, AuditNode, AuditNodeRole, SharedNodeKind, TargetAudit, TargetClass,
    TargetRoot, ValidationScope, classify_target,
};
use fchem_vv::harness::log::{LogLine, b3};
use std::collections::BTreeMap;
use std::time::Instant;

const SEED_UNRELATED: u64 = 0xBD56_0002_2026_1220;
const SEED_RENAME: u64 = 0xBD56_0002_A202_6122;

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

fn make_graph_case(case_idx: usize) -> TargetAudit {
    let grp = DependenceGroupId::from_full_bytes(id32(case_idx as u8 + 1, 9));
    let ev = PhysicalMeasurementEventId::from_full_bytes(id32(case_idx as u8 + 1, 1));
    let root = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(case_idx as u8 + 1, 2)),
    });
    let mut nodes = vec![
        AuditNode {
            id: "target".to_owned(),
            role: AuditNodeRole::TargetObservable {
                label: "modulus-or-nu".to_owned(),
            },
        },
        AuditNode {
            id: "provider".to_owned(),
            role: AuditNodeRole::EvaluatedProvider {
                label: "model-v1".to_owned(),
            },
        },
    ];
    let mut edges = Vec::new();
    let class = match case_idx {
        0 => {
            // Direct Tautology path: shared E' = 3 nu_e R T assumption.
            nodes.push(AuditNode {
                id: "eq-affine".to_owned(),
                role: AuditNodeRole::MeasurementEquation {
                    label: "E_prime = 3 nu_e R T".to_owned(),
                },
            });
            edges.push(AuditEdge {
                from: "eq-affine".to_owned(),
                to: "target".to_owned(),
                kind: AuditEdgeKind::DerivesTarget,
            });
            edges.push(AuditEdge {
                from: "eq-affine".to_owned(),
                to: "provider".to_owned(),
                kind: AuditEdgeKind::ProviderAssumesLaw,
            });
            TargetClass::IndirectUnderModel {
                equation: "E_prime = 3 nu_e R T".to_owned(),
                assumptions: vec!["affine-rubber-elasticity".to_owned()],
            }
        }
        1 => {
            // TrainTestLeakage path through fitting.
            nodes.push(AuditNode {
                id: "fit-step".to_owned(),
                role: AuditNodeRole::FittedOrAssumedInput {
                    label: "param-fit".to_owned(),
                },
            });
            edges.push(AuditEdge {
                from: "target".to_owned(),
                to: "fit-step".to_owned(),
                kind: AuditEdgeKind::ConsumedInProviderFit,
            });
            edges.push(AuditEdge {
                from: "fit-step".to_owned(),
                to: "provider".to_owned(),
                kind: AuditEdgeKind::Feeds,
            });
            TargetClass::IndependentEndpoint
        }
        2 => {
            // CommonMeasurementError (shared calibration).
            nodes.push(AuditNode {
                id: "cal-dsc".to_owned(),
                role: AuditNodeRole::CalibrationOrNuisance {
                    source: UncertaintySourceId::new("cal:indium-std-01").unwrap(),
                },
            });
            edges.push(AuditEdge {
                from: "cal-dsc".to_owned(),
                to: "target".to_owned(),
                kind: AuditEdgeKind::ConditionsTarget,
            });
            edges.push(AuditEdge {
                from: "cal-dsc".to_owned(),
                to: "provider".to_owned(),
                kind: AuditEdgeKind::ConditionsProvider,
            });
            TargetClass::IndependentEndpoint
        }
        3 => {
            // SharedExogenousCondition (shared measured T).
            nodes.push(AuditNode {
                id: "exo-temp".to_owned(),
                role: AuditNodeRole::ExogenousCondition {
                    label: "T=400K".to_owned(),
                    source: Some(UncertaintySourceId::new("thermometer:dma-400k").unwrap()),
                },
            });
            edges.push(AuditEdge {
                from: "exo-temp".to_owned(),
                to: "target".to_owned(),
                kind: AuditEdgeKind::ConditionsTarget,
            });
            edges.push(AuditEdge {
                from: "exo-temp".to_owned(),
                to: "provider".to_owned(),
                kind: AuditEdgeKind::ConditionsProvider,
            });
            TargetClass::IndependentEndpoint
        }
        _ => {
            // Disconnected independent pair.
            TargetClass::IndependentEndpoint
        }
    };
    TargetAudit::new(
        format!("case-{case_idx}"),
        class,
        root,
        Some(grp),
        vec![ev],
        false,
        nodes,
        edges,
        None,
    )
    .expect("fixture builds")
}

#[test]
fn bd_560_02_unit_per_class_and_five_graph_cases() {
    let started = Instant::now();
    // Five graph cases:
    let r_taut = classify_target(&make_graph_case(0));
    assert!(r_taut.shared_nodes.iter().any(|s| s.kind == SharedNodeKind::Tautology));
    assert!(matches!(r_taut.may_validate, ValidationScope::RefusedCircular(_)));

    let r_leak = classify_target(&make_graph_case(1));
    assert!(r_leak.shared_nodes.iter().any(|s| s.kind == SharedNodeKind::TrainTestLeakage));
    assert!(matches!(r_leak.may_validate, ValidationScope::RefusedCircular(_)));

    let r_cal = classify_target(&make_graph_case(2));
    assert!(r_cal.shared_nodes.iter().any(|s| s.kind == SharedNodeKind::CommonMeasurementError));
    assert_eq!(r_cal.may_validate, ValidationScope::EndpointPrediction);

    let r_exo = classify_target(&make_graph_case(3));
    assert!(r_exo.shared_nodes.iter().any(|s| s.kind == SharedNodeKind::SharedExogenousCondition));
    assert_eq!(r_exo.may_validate, ValidationScope::EndpointPrediction);

    let r_indep = classify_target(&make_graph_case(4));
    assert!(r_indep.shared_nodes.is_empty());
    assert_eq!(r_indep.may_validate, ValidationScope::EndpointPrediction);

    // Per-class §34.7 table checks: IndirectUnderModel (no circularity), FittedParameter, SecondaryCompilation.
    let grp = DependenceGroupId::from_full_bytes(id32(99, 9));
    let ev = PhysicalMeasurementEventId::from_full_bytes(id32(99, 1));
    let root = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(99, 2)),
    });
    let base_nodes = vec![
        AuditNode {
            id: "target".to_owned(),
            role: AuditNodeRole::TargetObservable { label: "x".to_owned() },
        },
        AuditNode {
            id: "provider".to_owned(),
            role: AuditNodeRole::EvaluatedProvider { label: "p".to_owned() },
        },
    ];

    let indirect = TargetAudit::new(
        "indirect-nu-e",
        TargetClass::IndirectUnderModel {
            equation: "E_prime = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber".to_owned()],
        },
        root.clone(),
        Some(grp),
        vec![ev],
        false,
        base_nodes.clone(),
        vec![],
        None,
    )
    .unwrap();
    let r_indirect = classify_target(&indirect);
    assert!(matches!(
        r_indirect.may_validate,
        ValidationScope::ConditionalUnderAssumption { .. }
    ));

    let fitted = TargetAudit::new(
        "fitted-prony",
        TargetClass::FittedParameter,
        root,
        Some(grp),
        vec![ev],
        false,
        base_nodes.clone(),
        vec![],
        None,
    )
    .unwrap();
    let r_fitted = classify_target(&fitted);
    assert_eq!(r_fitted.may_validate, ValidationScope::NothingAsObservation);

    let secondary = TargetAudit::new(
        "sec-handbook",
        TargetClass::SecondaryCompilation,
        TargetRoot::SecondarySource {
            label: "Handbook-2005".to_owned(),
        },
        Some(grp),
        vec![],
        false,
        base_nodes,
        vec![],
        None,
    )
    .unwrap();
    let r_sec = classify_target(&secondary);
    assert_eq!(r_sec.may_validate, ValidationScope::NothingUntilTraced);

    let mut line = LogLine::check("BD-560.02", "classify-unit", started);
    line.inputs
        .push(("fixture".into(), b3(indirect.encode().as_bytes())));
    assert!(line.render().is_ok());
}

/// The disconnected fixture plus extra nodes and `from -> to` edges.
fn wired(extra: &[(&str, AuditNodeRole)], links: &[(&str, &str, AuditEdgeKind)]) -> TargetAudit {
    let base = make_graph_case(4);
    let mut nodes = base.nodes.clone();
    nodes.extend(extra.iter().map(|(id, role)| AuditNode {
        id: (*id).to_owned(),
        role: role.clone(),
    }));
    let edges = links
        .iter()
        .map(|&(from, to, kind)| AuditEdge {
            from: from.to_owned(),
            to: to.to_owned(),
            kind,
        })
        .collect();
    TargetAudit::new(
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
    .expect("fixture builds")
}

fn raw() -> AuditNodeRole {
    AuditNodeRole::RawChannel {
        label: "dma-force-channel".to_owned(),
    }
}

fn fit() -> AuditNodeRole {
    AuditNodeRole::FittedOrAssumedInput {
        label: "fitted-coefficient".to_owned(),
    }
}

fn temperature() -> AuditNodeRole {
    AuditNodeRole::ExogenousCondition {
        label: "T=400K".to_owned(),
        source: Some(UncertaintySourceId::new("thermometer:dma-400k").unwrap()),
    }
}

#[test]
fn bd_560_02_every_path_from_target_data_into_the_provider_refuses() {
    use AuditEdgeKind::{ConditionsProvider, ConditionsTarget, ConsumedInProviderFit, DerivesTarget, Feeds};
    let started = Instant::now();
    let circular = [
        (
            "target reaches the provider through a fit over Feeds edges",
            wired(&[("fit", fit())], &[("target", "fit", Feeds), ("fit", "provider", Feeds)]),
            SharedNodeKind::TrainTestLeakage,
        ),
        (
            "target feeds the provider directly",
            wired(&[], &[("target", "provider", Feeds)]),
            SharedNodeKind::TrainTestLeakage,
        ),
        (
            "the target's raw channel is consumed in the provider's fit",
            wired(
                &[("raw", raw()), ("fit", fit())],
                &[
                    ("raw", "target", Feeds),
                    ("raw", "fit", ConsumedInProviderFit),
                    ("fit", "provider", Feeds),
                ],
            ),
            SharedNodeKind::TrainTestLeakage,
        ),
        (
            "the target's raw channel reaches a fitted input over Feeds edges",
            wired(
                &[("raw", raw()), ("fit", fit())],
                &[("raw", "target", Feeds), ("raw", "fit", Feeds), ("fit", "provider", Feeds)],
            ),
            SharedNodeKind::TrainTestLeakage,
        ),
        (
            "the target was derived with the provider itself",
            wired(&[], &[("provider", "target", DerivesTarget)]),
            SharedNodeKind::Tautology,
        ),
    ];
    for (what, audit, kind) in &circular {
        let report = classify_target(audit);
        assert_eq!(
            report.may_validate,
            ValidationScope::RefusedCircular(vec![*kind]),
            "{what}: {report:?}"
        );
    }

    // Permitted: shared measurement without a fit, a shared condition the fit also used, and a channel that is not
    // the target's (PD-441: an intersection of inputs alone never refuses).
    let permitted = [
        (
            "both read one raw channel, no fit",
            wired(
                &[("raw", raw())],
                &[("raw", "target", Feeds), ("raw", "provider", ConditionsProvider)],
            ),
            vec![SharedNodeKind::CommonMeasurementError],
        ),
        (
            "the shared thermometer's channel also conditions the provider's fit",
            wired(
                &[("raw-t", raw()), ("exo-t", temperature()), ("fit", fit())],
                &[
                    ("raw-t", "exo-t", Feeds),
                    ("exo-t", "target", ConditionsTarget),
                    ("exo-t", "fit", ConsumedInProviderFit),
                    ("fit", "provider", Feeds),
                ],
            ),
            vec![SharedNodeKind::SharedExogenousCondition, SharedNodeKind::CommonMeasurementError],
        ),
        (
            "the provider was fitted to another channel",
            wired(
                &[("raw", raw()), ("raw-other", raw()), ("fit", fit())],
                &[
                    ("raw", "target", Feeds),
                    ("raw-other", "fit", ConsumedInProviderFit),
                    ("fit", "provider", Feeds),
                ],
            ),
            vec![],
        ),
    ];
    for (what, audit, kinds) in &permitted {
        let report = classify_target(audit);
        assert_eq!(report.may_validate, ValidationScope::EndpointPrediction, "{what}: {report:?}");
        let got: Vec<SharedNodeKind> = report.shared_nodes.iter().map(|s| s.kind).collect();
        assert_eq!(&got, kinds, "{what}");
    }

    let mut line = LogLine::check("BD-560.02", "classify-target-data-paths", started);
    for (i, (_, audit, _)) in circular.iter().enumerate() {
        line.inputs.push((format!("circular_{i}"), b3(audit.encode().as_bytes())));
    }
    assert!(line.render().is_ok());
}

#[test]
fn bd_560_02_metamorphics_unrelated_node_and_node_renaming_256_cases_each() {
    const CASES: usize = 256;
    let started = Instant::now();

    // 1. Adding an unrelated node never changes class, shared-node kinds, or validation scope.
    let mut rng_u = Rng(SEED_UNRELATED);
    for case in 0..CASES {
        let base = make_graph_case(rng_u.below(5));
        let before = classify_target(&base);
        let extra = AuditNode {
            id: format!("unrelated-{case}-{}", rng_u.next_u64() & 0xffff),
            role: match rng_u.below(3) {
                0 => AuditNodeRole::RawChannel {
                    label: "ambient-pressure-log".to_owned(),
                },
                1 => AuditNodeRole::ExogenousCondition {
                    label: "room-humidity".to_owned(),
                    source: None,
                },
                _ => AuditNodeRole::FittedOrAssumedInput {
                    label: "unused-coeff".to_owned(),
                },
            },
        };
        let after_audit = base.with_unrelated_node(extra).unwrap();
        let after = classify_target(&after_audit);
        assert_eq!(
            (before.target_class.clone(), before.may_validate.clone(), before.shared_nodes.clone()),
            (after.target_class.clone(), after.may_validate.clone(), after.shared_nodes.clone()),
            "seed={SEED_UNRELATED:#x} case={case} unrelated node changed audit: graph={after_audit:?} before={before:?} after={after:?}"
        );
    }

    // 2. Bijectively renaming nodes leaves class, shared-node kind multiset, and validation scope unchanged.
    let mut rng_r = Rng(SEED_RENAME);
    for case in 0..CASES {
        let base = make_graph_case(rng_r.below(5));
        let before = classify_target(&base);
        let mut map = BTreeMap::new();
        for (idx, n) in base.nodes.iter().enumerate() {
            let suffix = rng_r.next_u64() & 0xffff_ffff;
            map.insert(n.id.clone(), format!("ren-{case}-{idx}-{suffix:08x}"));
        }
        let renamed = base.with_renamed_nodes(&map).unwrap();
        let after = classify_target(&renamed);
        let before_kinds: Vec<SharedNodeKind> = before.shared_nodes.iter().map(|s| s.kind).collect();
        let after_kinds: Vec<SharedNodeKind> = after.shared_nodes.iter().map(|s| s.kind).collect();
        assert_eq!(
            (&before.target_class, &before.may_validate, &before_kinds),
            (&after.target_class, &after.may_validate, &after_kinds),
            "seed={SEED_RENAME:#x} case={case} renaming changed audit: graph={renamed:?} before={before:?} after={after:?}"
        );
    }

    let mut line = LogLine::check("BD-560.02", "classify-metamorphics-256", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_UNRELATED}")));
    line.inputs.push((
        "rename_seed".into(),
        b3(format!("seed:{SEED_RENAME:#x}").as_bytes()),
    ));
    assert!(line.render().is_ok());
}
