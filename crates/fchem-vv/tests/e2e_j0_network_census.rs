//! BD-560.08: E2e `J0-network` (`J-B-01`) validation-target census over `data/journeys/j-b-01-network/`
//! and its bead-owned target-audit fixture in the journey schema (§34.1, §34.7, §37.2, G-DATA-99).
//!
//! Every validation target receives a `TargetAudit` and class; unaudited targets stay explicitly
//! uncounted (INV-DATA-96, G-DATA-99 fallback); each target emits one §56.0 JSON-lines object with
//! `bead = "BD-560.08"`, `journey = "J-B-01"`, `stage`, `crate = "fchem-vv"`, and two runs produce
//! identical non-volatile lines.

use fchem_claim::budget::UncertaintySourceId;
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_vv::gauntlet::target_audit::{
    AuditEdge, AuditEdgeKind, AuditNode, AuditNodeRole, CODE_CIRCULAR_TARGET, CODE_SCORING_TARGET,
    CensusTarget, TargetAudit, TargetClass, TargetRoot, evaluate_census_entry,
};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use std::path::Path;
use std::time::Instant;

fn id32(seed: u8, tag: u8) -> [u8; 32] {
    let mut b = [0u8; 32];
    b[0] = seed;
    b[1] = tag;
    b
}

fn build_j0_network_census_fixture() -> (String, Vec<CensusTarget>) {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let journey_toml = std::fs::read_to_string(
        repo_root.join("data/journeys/j-b-01-network/journey.toml"),
    )
    .expect("read data/journeys/j-b-01-network/journey.toml");
    let anchors_toml = std::fs::read_to_string(
        repo_root.join("data/journeys/j-b-01-network/anchors_ccby.toml"),
    )
    .expect("read data/journeys/j-b-01-network/anchors_ccby.toml");
    assert!(journey_toml.contains("id = \"J-B-01\""));
    assert!(journey_toml.contains("name = \"network\""));
    assert!(journey_toml.contains("name = \"plateau_eligibility\""));
    assert!(anchors_toml.contains("fchem-pu-polym13081255"));

    let journey_b3 = b3(format!("{journey_toml}\n---\n{anchors_toml}").as_bytes());

    let grp_polym = DependenceGroupId::from_full_bytes(id32(81, 9));
    let grp_ijms = DependenceGroupId::from_full_bytes(id32(82, 9));
    let ev_e = PhysicalMeasurementEventId::from_full_bytes(id32(81, 1));
    let ev_sol = PhysicalMeasurementEventId::from_full_bytes(id32(81, 2));
    let ev_prony = PhysicalMeasurementEventId::from_full_bytes(id32(82, 1));

    let root_e = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev_e,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(81, 11)),
    });
    let root_sol = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev_sol,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(81, 12)),
    });
    let root_prony = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev_prony,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(82, 11)),
    });

    // 1. IndependentEndpoint: DMA plateau modulus E' at 10 Hz (counted).
    let dma_e = TargetAudit::new(
        "j-b-01/polym13081255/dma-e-prime",
        TargetClass::IndependentEndpoint,
        root_e.clone(),
        Some(grp_polym),
        vec![ev_e],
        false,
        vec![
            AuditNode {
                id: "target".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: "DMA E' plateau".to_owned(),
                },
            },
            AuditNode {
                id: "exo-t".to_owned(),
                role: AuditNodeRole::ExogenousCondition {
                    label: "T=400K".to_owned(),
                    source: Some(UncertaintySourceId::new("thermometer:jb01-dma").unwrap()),
                },
            },
            AuditNode {
                id: "provider".to_owned(),
                role: AuditNodeRole::EvaluatedProvider {
                    label: "fchem-rung-network".to_owned(),
                },
            },
        ],
        vec![
            AuditEdge {
                from: "exo-t".to_owned(),
                to: "target".to_owned(),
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

    // 2. IndependentEndpoint: sol fraction (counted).
    let sol = TargetAudit::new(
        "j-b-01/polym13081255/sol-fraction",
        TargetClass::IndependentEndpoint,
        root_sol,
        Some(grp_polym),
        vec![ev_sol],
        false,
        vec![
            AuditNode {
                id: "target".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: "sol-fraction".to_owned(),
                },
            },
            AuditNode {
                id: "provider".to_owned(),
                role: AuditNodeRole::EvaluatedProvider {
                    label: "fchem-rung-network".to_owned(),
                },
            },
        ],
        vec![],
        None,
    )
    .unwrap();

    // 3. IndirectUnderModel (conditional recipe-to-topology check, non-circular, counted conditionally).
    let nu_cond = TargetAudit::new(
        "j-b-01/polym13081255/nu-e-conditional",
        TargetClass::IndirectUnderModel {
            equation: "E' = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber-elasticity".to_owned()],
        },
        root_e.clone(),
        Some(grp_polym),
        vec![ev_e],
        false,
        vec![
            AuditNode {
                id: "target".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: "nu_e conditional".to_owned(),
                },
            },
            AuditNode {
                id: "provider".to_owned(),
                role: AuditNodeRole::EvaluatedProvider {
                    label: "recipe-stoich-topology".to_owned(),
                },
            },
        ],
        vec![],
        Some(grp_polym),
    )
    .unwrap();

    // 4. Tautological circular nu_e target -> refused FCHEM-DATA-CIRCULAR-TARGET, not counted.
    let nu_taut = TargetAudit::new(
        "j-b-01/polym13081255/nu-e-tautology",
        TargetClass::IndirectUnderModel {
            equation: "E' = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber-elasticity".to_owned()],
        },
        root_e,
        Some(grp_polym),
        vec![ev_e],
        false,
        vec![
            AuditNode {
                id: "target".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: "nu_e tautology".to_owned(),
                },
            },
            AuditNode {
                id: "eq".to_owned(),
                role: AuditNodeRole::MeasurementEquation {
                    label: "E' = 3 nu_e R T".to_owned(),
                },
            },
            AuditNode {
                id: "provider".to_owned(),
                role: AuditNodeRole::EvaluatedProvider {
                    label: "affine-elasticity-predictor".to_owned(),
                },
            },
        ],
        vec![
            AuditEdge {
                from: "eq".to_owned(),
                to: "target".to_owned(),
                kind: AuditEdgeKind::DerivesTarget,
            },
            AuditEdge {
                from: "eq".to_owned(),
                to: "provider".to_owned(),
                kind: AuditEdgeKind::ProviderAssumesLaw,
            },
        ],
        Some(grp_polym),
    )
    .unwrap();

    // 5. FittedParameter (Prony spectrum) -> refused FCHEM-GYM-SCORING-TARGET at M1, not counted.
    let prony = TargetAudit::new(
        "j-b-01/ijms23147904/prony-fitted-spectrum",
        TargetClass::FittedParameter,
        root_prony,
        Some(grp_ijms),
        vec![ev_prony],
        false,
        vec![
            AuditNode {
                id: "target".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: "prony-modes".to_owned(),
                },
            },
            AuditNode {
                id: "provider".to_owned(),
                role: AuditNodeRole::EvaluatedProvider {
                    label: "fchem-rung-network".to_owned(),
                },
            },
        ],
        vec![],
        None,
    )
    .unwrap();

    // 6. Explicitly Unaudited target -> uncounted (G-DATA-99 fallback; INV-DATA-96).
    let targets = vec![
        CensusTarget::Audited {
            stage: "plateau_eligibility".to_owned(),
            audit: Box::new(dma_e),
        },
        CensusTarget::Audited {
            stage: "network".to_owned(),
            audit: Box::new(sol),
        },
        CensusTarget::Audited {
            stage: "network".to_owned(),
            audit: Box::new(nu_cond),
        },
        CensusTarget::Audited {
            stage: "plateau_eligibility".to_owned(),
            audit: Box::new(nu_taut),
        },
        CensusTarget::Audited {
            stage: "plateau_eligibility".to_owned(),
            audit: Box::new(prony),
        },
        CensusTarget::Unaudited {
            target_id: "j-b-01/unlisted/unaudited-candidate".to_owned(),
            stage: None,
        },
    ];
    (journey_b3, targets)
}

fn run_census_pass(journey_b3: &str, targets: &[CensusTarget]) -> Vec<String> {
    let started = Instant::now();
    let mut lines = Vec::with_capacity(targets.len());
    let mut counted = 0usize;
    let mut refused_circular = 0usize;
    let mut refused_scoring = 0usize;
    let mut unaudited = 0usize;

    for entry in targets {
        let row = evaluate_census_entry(entry);
        let mut line = LogLine::check("BD-560.08", &row.stage, started).journey("J-B-01", "fchem-vv");
        line.inputs
            .push(("journey_spec".into(), journey_b3.to_owned()));
        let target_b3 = match entry {
            CensusTarget::Audited { audit, .. } => b3(audit.encode().as_bytes()),
            CensusTarget::Unaudited { target_id, .. } => b3(target_id.as_bytes()),
        };
        line.inputs.push(("target".into(), target_b3));

        if row.class_label == "Unaudited" {
            assert!(!row.counted_toward_gate, "unaudited target must stay uncounted (INV-DATA-96)");
            unaudited += 1;
            line.outcome = "Absent";
        } else if row.counted_toward_gate {
            counted += 1;
            line.outcome = "Evaluated";
        } else {
            line.outcome = "Refused";
            line.refusal = row.refusal.map(str::to_owned);
            if row.refusal == Some(CODE_CIRCULAR_TARGET) {
                refused_circular += 1;
            } else if row.refusal == Some(CODE_SCORING_TARGET) {
                refused_scoring += 1;
            }
        }
        line.extra
            .push(("target_id".into(), json_str(&row.target_id)));
        line.extra
            .push(("target_class".into(), json_str(row.class_label)));
        line.extra.push((
            "counted_toward_gate".into(),
            if row.counted_toward_gate {
                "true".to_owned()
            } else {
                "false".to_owned()
            },
        ));

        let rendered = line.render().expect("valid §56.0 journey census line");
        assert!(rendered.contains("\"bead\":\"BD-560.08\""));
        assert!(rendered.contains("\"journey\":\"J-B-01\""));
        assert!(rendered.contains("\"crate\":\"fchem-vv\""));
        lines.push(rendered);
    }

    assert_eq!(counted, 3);
    assert_eq!(refused_circular, 1);
    assert_eq!(refused_scoring, 1);
    assert_eq!(unaudited, 1);
    lines
}

fn strip_volatile(line: &str) -> String {
    let mut out = line.to_owned();
    for key in ["\"ts\":\"", "\"run\":\"", "\"elapsed_ms\":", "\"budget\":{"] {
        if let Some(pos) = out.find(key) {
            let after = &out[pos + key.len()..];
            let end_rel = if key.ends_with('"') {
                after.find('"').map(|i| i + 1)
            } else if key.ends_with('{') {
                after.find('}').map(|i| i + 1)
            } else {
                after.find([',', '}'])
            };
            if let Some(er) = end_rel {
                let end = pos + key.len() + er;
                out.replace_range(pos..end, &format!("{key}*"));
            }
        }
    }
    out
}

#[test]
fn bd_560_08_e2e_j0_network_validation_target_census_is_deterministic_and_excludes_unaudited() {
    let (journey_b3, targets) = build_j0_network_census_fixture();
    let run1 = run_census_pass(&journey_b3, &targets);
    let run2 = run_census_pass(&journey_b3, &targets);
    assert_eq!(run1.len(), run2.len());
    for (i, (a, b)) in run1.iter().zip(run2.iter()).enumerate() {
        assert_eq!(
            strip_volatile(a),
            strip_volatile(b),
            "J0-network census row {i} differed between deterministic runs"
        );
    }
}
