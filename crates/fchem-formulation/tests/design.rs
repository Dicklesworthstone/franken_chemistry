//! BD-041.05: `ProcessRoute`/`ProcessRouteId` and `CandidateDesign` (architecture `None` at M0).
//!
//! What green does NOT prove: that a route is physically realizable, that a setpoint is achieved (no action edits
//! achieved state, INV-DATA-14), or anything about `MaterialArchitecture` (BD-308, M2). `FormulationId`'s own field
//! sensitivity is tested in `recipe.rs`.

mod support;

use fchem_elements::codec::{self, Canonical, Decoder, Encoder};
use fchem_formulation::design::{CandidateKind, MaterialArchitectureId};
use fchem_formulation::route::FilmState;
use fchem_formulation::*;
use std::collections::BTreeSet;
use std::time::Instant;
use support::{Log, q};

const COATING: [&str; 5] = [
    "mix A:B",
    "apply 60 µm wet",
    "flash 10 min 296 K",
    "cure 30 min 353 K",
    "condition 7 d 296 K 0.5 RH",
];
const FOAM: [&str; 6] = [
    "premix polyols+water+additives",
    "disperse mpcm",
    "add pmdi",
    "free-rise",
    "cure 24 h 296 K",
    "crush",
];

#[test]
fn the_plan_routes_parse_into_typed_operations() {
    let coating = ProcessRoute::parse(&COATING).unwrap();
    assert_eq!(coating.ops().len(), 5);
    assert!(matches!(&coating.ops()[0], Operation::Mix { inputs, .. } if inputs == &["A", "B"]));
    assert!(
        matches!(&coating.ops()[1], Operation::Apply { thickness_um, film: FilmState::Wet, .. } if *thickness_um == q("60"))
    );
    assert!(matches!(
        &coating.ops()[4],
        Operation::Cure {
            humidity: Some(_),
            ..
        }
    ));
    let foam = ProcessRoute::parse(&FOAM).unwrap();
    assert!(matches!(foam.ops()[3], Operation::Foam { .. }));
    assert!(
        matches!(foam.ops()[5], Operation::Cut { .. }),
        "[U] crush is recorded as Cut"
    );
    let codec_round = codec::decode::<ProcessRoute>(&codec::encode(&coating)).unwrap();
    assert_eq!(codec_round, coating);
    assert_eq!(codec_round.id(), coating.id());
}

#[test]
fn process_route_id_changes_on_every_hashed_field() {
    let started = Instant::now();
    let mut log = Log::new("design_route_id.jsonl", "BD-041.05");
    let base = ProcessRoute::parse(&COATING).unwrap().id();
    assert_eq!(
        ProcessRoute::parse(&COATING).unwrap().id(),
        base,
        "same ops, same id"
    );
    let edits: [(usize, &str); 8] = [
        (0, "mix A:C"),
        (1, "apply 61 µm wet"),
        (1, "apply 60 µm dry"),
        (2, "flash 11 min 296 K"),
        (2, "flash 10 min 297 K"),
        (3, "post-cure 30 min 353 K"),
        (4, "condition 7 d 296 K 0.6 RH"),
        (4, "condition 7 d 296 K"),
    ];
    let mut seen = BTreeSet::from([base]);
    for (index, replacement) in edits {
        let mut ops = COATING.to_vec();
        ops[index] = replacement;
        let id = ProcessRoute::parse(&ops).unwrap().id();
        assert!(
            seen.insert(id),
            "edit {replacement:?} did not change the route id"
        );
    }
    let mut reordered = COATING.to_vec();
    reordered.swap(2, 3);
    assert!(
        seen.insert(ProcessRoute::parse(&reordered).unwrap().id()),
        "order is hashed"
    );
    assert!(base.display().starts_with("fchem:route:"));
    log.case(
        "formulation/design/route-id",
        &COATING.join(";"),
        true,
        None,
        "10 distinct ids",
        started,
    );
    log.emit();
}

#[test]
fn malformed_route_steps_refuse() {
    for step in [
        "anneal 10 min 300 K",
        "apply 60 µm",
        "apply 60 mm wet",
        "cure 30 min",
        "",
    ] {
        let refused = ProcessRoute::parse(&[step]).unwrap_err();
        assert_eq!(
            refused.code.as_str(),
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "step {step:?}: {refused}"
        );
    }
}

#[test]
fn candidate_design_has_no_architecture_at_m0_and_ids_are_independent() {
    let route = ProcessRoute::parse(&COATING).unwrap().id();
    let other_route = ProcessRoute::parse(&FOAM).unwrap().id();
    let f1 = FormulationId::from_full_bytes([1; 32]);
    let f2 = FormulationId::from_full_bytes([2; 32]);
    let a = CandidateDesign::new(f1, route);
    assert_eq!(a.architecture(), None);
    assert_eq!((a.formulation(), a.route()), (f1, route));
    let ids = BTreeSet::from([
        a.id(),
        CandidateDesign::new(f2, route).id(),
        CandidateDesign::new(f1, other_route).id(),
    ]);
    assert_eq!(ids.len(), 3, "each half of the pair is hashed");
    assert_eq!(
        codec::decode::<CandidateDesign>(&codec::encode(&a)).unwrap(),
        a
    );
    assert!(a.id().display().starts_with("fchem:candidate:"));
}

/// A forged candidate record carrying an architecture, under the same kind and version.
struct Forged(CandidateDesign, Option<MaterialArchitectureId>);

impl Canonical for Forged {
    type Kind = CandidateKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.0.formulation());
        encoder.field(&self.0.route());
        encoder.field(&self.1);
    }
    fn decode_fields(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        unreachable!("only encoded")
    }
}

#[test]
fn a_candidate_carrying_an_architecture_is_refused_at_m0() {
    let started = Instant::now();
    let mut log = Log::new("design_candidate_architecture.jsonl", "BD-041.05");
    let base = CandidateDesign::new(
        FormulationId::from_full_bytes([3; 32]),
        ProcessRoute::parse(&FOAM).unwrap().id(),
    );
    // Honest control: the same forged layout with `None` decodes to the real candidate.
    assert_eq!(
        codec::decode::<CandidateDesign>(&codec::encode(&Forged(base, None))).unwrap(),
        base
    );
    let planted = Forged(base, Some(MaterialArchitectureId::from_full_bytes([9; 32])));
    let refused = codec::decode::<CandidateDesign>(&codec::encode(&planted)).unwrap_err();
    assert_eq!(
        refused.code.as_str(),
        "FCHEM-ID-COMPOSITION-UNCLOSED",
        "{refused}"
    );
    assert!(refused.reason.contains("BD-308"), "{refused}");
    log.case(
        "formulation/design/architecture-none",
        "forged architecture",
        true,
        Some(refused.code.as_str()),
        "planted architecture refused; None decodes",
        started,
    );
    log.emit();
}
