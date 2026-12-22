//! BD-560.01: `TargetAudit` directed dependency graph, four shared-node kinds, four target classes,
//! `EvaluatedReference` root rule, structural validation, and 256-case seeded serialization round-trip.

use fchem_claim::budget::UncertaintySourceId;
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, MeasurementModelRef,
    PhysicalMeasurementEventId,
};
use fchem_vv::gauntlet::target_audit::{
    AuditEdge, AuditEdgeKind, AuditNode, AuditNodeRole, SharedNodeKind, TargetAudit, TargetClass,
    TargetRoot,
};
use fchem_vv::harness::log::{LogLine, b3};
use std::time::Instant;

const SEED_BD_560_01: u64 = 0xBD56_0001_2026_1220;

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
    b[31] = seed ^ tag;
    b
}

fn reported_root(seed: u8) -> TargetRoot {
    TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: PhysicalMeasurementEventId::from_full_bytes(id32(seed, 1)),
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(seed, 2)),
    })
}

fn base_nodes() -> Vec<AuditNode> {
    vec![
        AuditNode {
            id: "target".to_owned(),
            role: AuditNodeRole::TargetObservable {
                label: "dma-e-prime".to_owned(),
            },
        },
        AuditNode {
            id: "provider".to_owned(),
            role: AuditNodeRole::EvaluatedProvider {
                label: "network-sr1b".to_owned(),
            },
        },
    ]
}

#[test]
fn bd_560_01_unit_four_classes_four_shared_kinds_evaluated_ref_and_omissions_fail() {
    let started = Instant::now();
    // Four shared-node kinds round-trip cleanly.
    assert_eq!(SharedNodeKind::ALL.len(), 4);
    for kind in SharedNodeKind::ALL {
        assert_eq!(SharedNodeKind::parse(kind.as_str()).unwrap(), kind);
    }

    let grp = DependenceGroupId::from_full_bytes(id32(10, 9));
    let ev = PhysicalMeasurementEventId::from_full_bytes(id32(10, 1));

    // 1. IndependentEndpoint
    let indep = TargetAudit::new(
        "target-indep",
        TargetClass::IndependentEndpoint,
        reported_root(10),
        Some(grp),
        vec![ev],
        false,
        base_nodes(),
        vec![],
        None,
    )
    .expect("IndependentEndpoint builds");
    assert_eq!(indep.target_class.tag_name(), "IndependentEndpoint");

    // 2. IndirectUnderModel via EvaluatedReference root
    let eval_chain = ChainRoot::EvaluatedReference {
        evaluation: MeasurementModelRef(id32(11, 3)),
        group: grp,
    };
    let eval_ref = TargetAudit::new(
        "target-eval-ref",
        TargetClass::IndirectUnderModel {
            equation: "NIST-TRC-eval-v1".to_owned(),
            assumptions: vec!["NIST-TRC-eval-v1".to_owned()],
        },
        TargetRoot::EvaluatedReference {
            evaluation_model: "NIST-TRC-eval-v1".to_owned(),
            root: eval_chain,
        },
        Some(grp),
        vec![ev],
        false,
        base_nodes(),
        vec![],
        None,
    )
    .expect("EvaluatedReference builds as IndirectUnderModel");
    assert_eq!(eval_ref.target_class.tag_name(), "IndirectUnderModel");

    // EvaluatedReference refused if misclassified as IndependentEndpoint.
    assert!(
        TargetAudit::new(
            "bad-eval-ref",
            TargetClass::IndependentEndpoint,
            TargetRoot::EvaluatedReference {
                evaluation_model: "NIST-TRC-eval-v1".to_owned(),
                root: eval_chain,
            },
            Some(grp),
            vec![ev],
            false,
            base_nodes(),
            vec![],
            None,
        )
        .is_err()
    );

    // 3. FittedParameter
    let fitted = TargetAudit::new(
        "target-prony",
        TargetClass::FittedParameter,
        reported_root(12),
        Some(grp),
        vec![ev],
        false,
        base_nodes(),
        vec![],
        None,
    )
    .expect("FittedParameter builds");
    assert_eq!(fitted.target_class.tag_name(), "FittedParameter");

    // 4. SecondaryCompilation
    let sec = TargetAudit::new(
        "target-handbook",
        TargetClass::SecondaryCompilation,
        TargetRoot::SecondarySource {
            label: "PolymerHandbook-4e".to_owned(),
        },
        Some(grp),
        vec![],
        false,
        base_nodes(),
        vec![],
        None,
    )
    .expect("SecondaryCompilation builds");
    assert_eq!(sec.target_class.tag_name(), "SecondaryCompilation");

    // Missing EvaluatedProvider refuses to build.
    assert!(
        TargetAudit::new(
            "missing-provider",
            TargetClass::IndependentEndpoint,
            reported_root(13),
            Some(grp),
            vec![ev],
            false,
            vec![AuditNode {
                id: "target".to_owned(),
                role: AuditNodeRole::TargetObservable {
                    label: "dma".to_owned(),
                },
            }],
            vec![],
            None,
        )
        .is_err()
    );

    // Missing DependenceGroupId refuses to build.
    assert!(
        TargetAudit::new(
            "missing-group",
            TargetClass::IndependentEndpoint,
            reported_root(14),
            None,
            vec![ev],
            false,
            base_nodes(),
            vec![],
            None,
        )
        .is_err()
    );

    let mut line = LogLine::check("BD-560.01", "target-audit-unit", started);
    line.inputs
        .push(("unit".into(), b3(indep.encode().as_bytes())));
    assert!(line.render().is_ok());
}

#[test]
fn bd_560_01_decode_refuses_a_missing_or_repeated_row() {
    let started = Instant::now();
    let latent = TargetAudit::new(
        "nu-e-deconvolved",
        TargetClass::IndirectUnderModel {
            equation: "E_prime = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber".to_owned()],
        },
        reported_root(20),
        Some(DependenceGroupId::from_full_bytes(id32(20, 9))),
        vec![PhysicalMeasurementEventId::from_full_bytes(id32(20, 1))],
        true,
        base_nodes(),
        vec![],
        None,
    )
    .unwrap();
    let text = latent.encode();
    assert_eq!(TargetAudit::decode(&text).unwrap(), latent);

    // Without its latent_step row the target would read as an ordinary observation.
    let without: String = text.split_inclusive('\n').filter(|l| !l.starts_with("latent_step\t")).collect();
    assert_eq!(without.lines().count() + 1, text.lines().count());
    let err = TargetAudit::decode(&without).expect_err("a missing latent_step row must refuse");
    assert!(err.reason.contains("latent_step"), "{err}");

    // A second latent_step row must not override the first one, wherever it stands.
    for changed in [
        format!("{text}latent_step\t0\n"),
        text.replace("latent_step\t1\n", "latent_step\t1\nlatent_step\t0\n"),
        text.replace("latent_step\t1\n", "latent_step\t0\nlatent_step\t1\n"),
    ] {
        assert!(TargetAudit::decode(&changed).is_err(), "accepted:\n{changed}");
    }
    // The same holds for every other row, and for blank lines.
    for row in text.split_inclusive('\n').skip(1) {
        let repeated = format!("{text}{row}");
        assert!(TargetAudit::decode(&repeated).is_err(), "accepted a repeated row `{row}`");
    }
    assert!(TargetAudit::decode(&format!("{text}\n")).is_err());

    let mut line = LogLine::check("BD-560.01", "decode-refuses-changed-rows", started);
    line.inputs.push(("fixture".into(), b3(text.as_bytes())));
    assert!(line.render().is_ok());
}

#[test]
fn bd_560_01_property_roundtrip_256_seeded_graphs() {
    const CASES: usize = 256;
    let started = Instant::now();
    let mut rng = Rng(SEED_BD_560_01);

    for case in 0..CASES {
        let s = (case as u8).wrapping_add(1);
        let grp = DependenceGroupId::from_full_bytes(id32(s, 0xAA));
        let ev1 = PhysicalMeasurementEventId::from_full_bytes(id32(s, 0x11));
        let ev2 = PhysicalMeasurementEventId::from_full_bytes(id32(s, 0x22));

        let (class, root, events) = match rng.below(4) {
            0 => (TargetClass::IndependentEndpoint, reported_root(s), vec![ev1]),
            1 => {
                let em = format!("eval-model-{case}");
                (
                    TargetClass::IndirectUnderModel {
                        equation: format!("eq-{case}"),
                        assumptions: vec![em.clone(), "affine-rubber".to_owned()],
                    },
                    TargetRoot::EvaluatedReference {
                        evaluation_model: em,
                        root: ChainRoot::EvaluatedReference {
                            evaluation: MeasurementModelRef(id32(s, 0x33)),
                            group: grp,
                        },
                    },
                    vec![ev1, ev2],
                )
            }
            2 => (TargetClass::FittedParameter, reported_root(s), vec![ev1]),
            _ => (
                TargetClass::SecondaryCompilation,
                TargetRoot::SecondarySource {
                    label: format!("handbook-{case}"),
                },
                vec![],
            ),
        };

        let mut nodes = base_nodes();
        let mut edges = Vec::new();
        let extra = 1 + rng.below(4);
        for k in 0..extra {
            let nid = format!("n-{case}-{k}");
            let (role, kind) = match rng.below(5) {
                0 => (
                    AuditNodeRole::MeasurementEquation {
                        label: format!("law-{k}"),
                    },
                    AuditEdgeKind::DerivesTarget,
                ),
                1 => (
                    AuditNodeRole::FittedOrAssumedInput {
                        label: format!("inp-{k}"),
                    },
                    AuditEdgeKind::ProviderAssumesLaw,
                ),
                2 => (
                    AuditNodeRole::RawChannel {
                        label: format!("raw-{k}"),
                    },
                    AuditEdgeKind::Feeds,
                ),
                3 => (
                    AuditNodeRole::CalibrationOrNuisance {
                        source: UncertaintySourceId::new(&format!("cal:{case}:{k}")).unwrap(),
                    },
                    AuditEdgeKind::ConditionsTarget,
                ),
                _ => (
                    AuditNodeRole::ExogenousCondition {
                        label: format!("T-{k}"),
                        source: Some(UncertaintySourceId::new(&format!("exo:{case}:{k}")).unwrap()),
                    },
                    AuditEdgeKind::ConditionsProvider,
                ),
            };
            nodes.push(AuditNode {
                id: nid.clone(),
                role,
            });
            let to = match kind {
                AuditEdgeKind::ProviderAssumesLaw | AuditEdgeKind::ConditionsProvider => "provider",
                _ => "target",
            };
            edges.push(AuditEdge {
                from: nid,
                to: to.to_owned(),
                kind,
            });
        }

        let latent = rng.below(2) == 1;
        let audit = TargetAudit::new(
            format!("audit-{case}"),
            class,
            root,
            Some(grp),
            events,
            latent,
            nodes,
            edges,
            if rng.below(2) == 1 { Some(grp) } else { None },
        )
        .unwrap_or_else(|e| panic!("seed={SEED_BD_560_01:#x} case={case} build failed: {e}"));

        let encoded = audit.encode();
        let decoded = TargetAudit::decode(&encoded).unwrap_or_else(|e| {
            panic!("seed={SEED_BD_560_01:#x} case={case} decode failed: {e}\n{encoded}")
        });
        assert_eq!(
            decoded, audit,
            "seed={SEED_BD_560_01:#x} case={case} round-trip mismatch\ngraph={audit:?}"
        );
    }

    let mut line = LogLine::check("BD-560.01", "target-audit-roundtrip-256", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_BD_560_01}")));
    assert!(line.render().is_ok());
}
