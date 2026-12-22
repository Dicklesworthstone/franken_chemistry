//! BD-560.04: Shared `DependenceGroupId` for source-derived `nu_e` and observed `E'` of the same
//! specimens, evidence-unit counting per `DependenceGroupId`, and 256-case class-monotonicity property.

use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_vv::gauntlet::target_audit::{
    AuditNode, AuditNodeRole, TargetAudit, TargetClass, TargetRoot, count_evidence_units,
    enforce_class_monotonicity, verify_derived_shares_group,
};
use fchem_vv::harness::log::{LogLine, b3};
use std::time::Instant;

const SEED_BD_560_04: u64 = 0xBD56_0004_2026_1220;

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

fn minimal_nodes() -> Vec<AuditNode> {
    vec![
        AuditNode {
            id: "target".to_owned(),
            role: AuditNodeRole::TargetObservable {
                label: "obs".to_owned(),
            },
        },
        AuditNode {
            id: "provider".to_owned(),
            role: AuditNodeRole::EvaluatedProvider {
                label: "prov".to_owned(),
            },
        },
    ]
}

fn make_audit(
    id: &str,
    class: TargetClass,
    grp: DependenceGroupId,
    events: Vec<PhysicalMeasurementEventId>,
    derived_from: Option<DependenceGroupId>,
) -> Result<TargetAudit, fchem_vv::gauntlet::target_audit::TargetAuditRefusal> {
    let root = match &class {
        TargetClass::SecondaryCompilation => TargetRoot::SecondarySource {
            label: "handbook".to_owned(),
        },
        _ => TargetRoot::Authenticated(ChainRoot::ReportedEvent {
            event: events[0],
            occurrence: ExtractionOccurrenceId::from_full_bytes(id32(7, 2)),
        }),
    };
    TargetAudit::new(
        id,
        class,
        root,
        Some(grp),
        events,
        false,
        minimal_nodes(),
        vec![],
        derived_from,
    )
}

#[test]
fn bd_560_04_unit_shared_dependence_group_counts_once_and_refuses_split_group() {
    let started = Instant::now();
    let grp_same = DependenceGroupId::from_full_bytes(id32(42, 1));
    let grp_other = DependenceGroupId::from_full_bytes(id32(43, 1));
    let ev = PhysicalMeasurementEventId::from_full_bytes(id32(42, 2));

    let e_prime = make_audit(
        "dma-e-prime",
        TargetClass::IndependentEndpoint,
        grp_same,
        vec![ev],
        None,
    )
    .unwrap();
    let nu_e = make_audit(
        "nu-e-derived",
        TargetClass::IndirectUnderModel {
            equation: "E_prime = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber".to_owned()],
        },
        grp_same,
        vec![ev],
        Some(grp_same),
    )
    .unwrap();

    verify_derived_shares_group(&nu_e, &e_prime).expect("same group passes");
    assert_eq!(count_evidence_units(&[&e_prime, &nu_e]), 1);

    // A fitted parameter cannot be scored as an observation, so its own group adds no evidence unit.
    let fitted = make_audit("prony-spectrum", TargetClass::FittedParameter, grp_other, vec![ev], None).unwrap();
    assert_eq!(count_evidence_units(&[&fitted]), 0);
    assert_eq!(count_evidence_units(&[&e_prime, &nu_e, &fitted]), 1);

    // Recording nu_e in a different DependenceGroupId from its observed E' refuses both at construction
    // (when derived_from_group is declared) and at verify_derived_shares_group.
    assert!(
        make_audit(
            "nu-e-bad-group",
            TargetClass::IndirectUnderModel {
                equation: "E_prime = 3 nu_e R T".to_owned(),
                assumptions: vec!["affine-rubber".to_owned()],
            },
            grp_other,
            vec![ev],
            Some(grp_same),
        )
        .is_err()
    );
    let nu_e_wrong = make_audit(
        "nu-e-unlinked-wrong-group",
        TargetClass::IndirectUnderModel {
            equation: "E_prime = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber".to_owned()],
        },
        grp_other,
        vec![ev],
        None,
    )
    .unwrap();
    assert!(verify_derived_shares_group(&nu_e_wrong, &e_prime).is_err());

    let mut line = LogLine::check("BD-560.04", "shared-group-unit", started);
    line.inputs
        .push(("fixture".into(), b3(nu_e.encode().as_bytes())));
    assert!(line.render().is_ok());
}

#[test]
fn bd_560_04_property_class_monotonicity_256_seeded_cases() {
    const CASES: usize = 256;
    let started = Instant::now();
    let mut rng = Rng(SEED_BD_560_04);

    let all_classes = || {
        vec![
            TargetClass::SecondaryCompilation,
            TargetClass::FittedParameter,
            TargetClass::IndirectUnderModel {
                equation: "E = 3 nu_e R T".to_owned(),
                assumptions: vec!["affine".to_owned()],
            },
            TargetClass::IndependentEndpoint,
        ]
    };

    for case in 0..CASES {
        let classes = all_classes();
        let base_idx = rng.below(classes.len());
        let next_idx = rng.below(classes.len());
        let grp = DependenceGroupId::from_full_bytes(id32((case as u8).wrapping_add(1), 0x55));
        let ev_orig = PhysicalMeasurementEventId::from_full_bytes(id32((case as u8).wrapping_add(1), 1));
        let ev_new = PhysicalMeasurementEventId::from_full_bytes(id32((case as u8).wrapping_add(1), 2));

        let base_events = if base_idx == 0 { vec![] } else { vec![ev_orig] };
        let base = make_audit("mono", classes[base_idx].clone(), grp, base_events.clone(), None).unwrap();

        // Pick an edit kind: 0 = re-add existing/copy event; 1 = add unrelated node; 2 = add genuinely new independent event.
        let edit_kind = rng.below(3);
        let (edited_events, edit_desc) = match edit_kind {
            0 => {
                // Re-adding existing event (or duplicate copy): still no new independent event.
                let mut evs = if next_idx == 0 {
                    vec![]
                } else if base_events.is_empty() {
                    // SecondaryCompilation starts with 0 events; adding a copy without independent origin stays blocked unless new event.
                    vec![ev_orig]
                } else {
                    vec![ev_orig, ev_orig]
                };
                if base_idx == 0 && next_idx > 0 {
                    // For SecondaryCompilation -> higher, treat edit_kind=0 as no-new-event by keeping base_events empty if possible,
                    // or skip to ev_orig already present in base.
                    evs = vec![ev_orig];
                }
                (evs, "re-add-existing-copy")
            }
            1 => (
                if next_idx == 0 {
                    vec![]
                } else {
                    vec![ev_orig]
                },
                "add-unrelated-node",
            ),
            _ => (
                if next_idx == 0 {
                    vec![]
                } else {
                    vec![ev_orig, ev_new]
                },
                "add-new-independent-event",
            ),
        };

        let mut edited = make_audit("mono", classes[next_idx].clone(), grp, edited_events.clone(), None).unwrap();
        if edit_kind == 1 {
            edited = edited
                .with_unrelated_node(AuditNode {
                    id: format!("extra-{case}"),
                    role: AuditNodeRole::RawChannel {
                        label: "aux".to_owned(),
                    },
                })
                .unwrap();
        }

        let base_set: std::collections::BTreeSet<_> = base.events.iter().copied().collect();
        let actually_added_new = edited.events.iter().any(|e| !base_set.contains(e));
        let is_upgrade = classes[next_idx].monotone_rank() > classes[base_idx].monotone_rank();

        let res = enforce_class_monotonicity(&base, &edited);
        if is_upgrade && !actually_added_new {
            assert!(
                res.is_err(),
                "seed={SEED_BD_560_04:#x} case={case} edit={edit_desc} upgraded {:?} -> {:?} without new independent event",
                base.target_class,
                edited.target_class
            );
        } else {
            assert!(
                res.is_ok(),
                "seed={SEED_BD_560_04:#x} case={case} edit={edit_desc} unexpectedly refused {:?} -> {:?}: {res:?}",
                base.target_class,
                edited.target_class
            );
        }
    }

    let mut line = LogLine::check("BD-560.04", "class-monotonicity-256", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_BD_560_04}")));
    assert!(line.render().is_ok());
}
