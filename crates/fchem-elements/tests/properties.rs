//! BD-604.01: the five §45.5 property types in the canonical-encoding module (ADR-107; INV-SUB-12; OPEN-SUB-07).
//!
//! Unit: every value of every property is constructible and round-trips through the canonical encoding; each property
//! composes by its own rule on hand-built pairs (weakest input, weakest step, weakest owner, declared estimand,
//! intersection), and an enclosure survives floating arithmetic only through fs-ivl; the §45.1 mapping (Exact and
//! Deterministic to cross-isa, Uncontrolled to none, Statistical a declared estimand whose runs carry their seeds'
//! scope) refuses a Statistical operation without an estimand. Property: encode then decode is the identity,
//! exhaustively over the 13 semantics, provenance and replay values, and over 256 seeded estimand records and 256
//! seeded ISA/host-class sets (`FCHEM_TEST_SEED` replays; a failing case prints its seed). One §56.0 line per case
//! (`stage` `properties/<property>`).
//!
//! What green does NOT prove: that any crate's declared rows are true of its code (CG5-02 and CG5-03 test replay and
//! libm use; BD-604.04 tests enclosure soundness), or that a named portability ISA was shown (BD-604.05's replay log
//! records that).

mod support;

use fchem_elements::codec::properties::{
    ArithmeticPath, BoundProvenance, DeterminismClass, EstimandDeclaration, NumericalSemantics,
    OperationProperties, Portability, PropertyError, ReplayScope, StochasticEstimand,
};
use fchem_elements::codec::{Decoder, Encoder, Field, Id, decode, encode};
use std::time::Instant;
use support::log56::{Line, b3, seed};

const BEAD: &str = "BD-604.01";

fn round_trip<T: Field + PartialEq + std::fmt::Debug>(value: &T) -> Vec<u8> {
    let mut encoder = Encoder::new();
    encoder.field(value);
    let bytes = encoder.finish();
    let back: T = Decoder::new(&bytes).field().expect("decode");
    assert_eq!(&back, value, "round trip");
    bytes
}

fn none_port() -> Portability {
    Portability::new(&["x86_64"], &["rch"]).unwrap()
}

fn estimand(e: &str) -> StochasticEstimand {
    StochasticEstimand::Declared(
        EstimandDeclaration::new(e, "batch means, 8 batches", "95 % interval").unwrap(),
    )
}

#[test]
fn every_value_is_constructible_and_round_trips_through_the_canonical_encoding() {
    let mut lines = Vec::new();
    let t = Instant::now();
    let mut bytes = Vec::new();
    for v in NumericalSemantics::ALL {
        assert_eq!(NumericalSemantics::parse_token(v.token()), Some(v));
        bytes.extend(round_trip(&v));
    }
    lines.push(
        Line::check(BEAD, "properties/numerical-semantics", t)
            .input("encodings", b3(&bytes))
            .render(),
    );
    let t = Instant::now();
    bytes.clear();
    for v in BoundProvenance::ALL {
        assert_eq!(BoundProvenance::parse_token(v.token()), Some(v));
        bytes.extend(round_trip(&v));
        bytes.extend(round_trip(&Some(v)));
    }
    bytes.extend(round_trip(&None::<BoundProvenance>));
    lines.push(
        Line::check(BEAD, "properties/bound-provenance", t)
            .input("encodings", b3(&bytes))
            .render(),
    );
    let t = Instant::now();
    bytes.clear();
    for v in ReplayScope::ALL {
        assert_eq!(ReplayScope::parse_token(v.token()), Some(v));
        bytes.extend(round_trip(&v));
    }
    lines.push(
        Line::check(BEAD, "properties/replay-scope", t)
            .input("encodings", b3(&bytes))
            .render(),
    );
    let t = Instant::now();
    bytes.clear();
    bytes.extend(round_trip(&StochasticEstimand::None));
    bytes.extend(round_trip(&estimand("mean crosslink density")));
    lines.push(
        Line::check(BEAD, "properties/stochastic-estimand", t)
            .input("encodings", b3(&bytes))
            .render(),
    );
    let t = Instant::now();
    bytes.clear();
    bytes.extend(round_trip(&Portability::default()));
    bytes.extend(round_trip(
        &Portability::new(&["x86_64", "aarch64"], &["rch", "macos-dev"]).unwrap(),
    ));
    lines.push(
        Line::check(BEAD, "properties/portability", t)
            .input("encodings", b3(&bytes))
            .render(),
    );
    // The whole row, through `encode`/`decode` and its content identity.
    let t = Instant::now();
    let row = OperationProperties::new(
        NumericalSemantics::CertifiedEnclosure,
        Some(BoundProvenance::VerifiedInterval),
        ReplayScope::CrossIsa,
        StochasticEstimand::None,
        none_port(),
    )
    .unwrap();
    let encoded = encode(&row);
    assert_eq!(decode::<OperationProperties>(&encoded).unwrap(), row);
    let id: Id<_> = Id::of(&row);
    assert!(id.display().starts_with("fchem:operation-properties:"));
    lines.push(
        Line::check(BEAD, "properties/row", t)
            .input("row", b3(&encoded))
            .render(),
    );
    // Decoding refuses a token outside its set, and a row the declaration check refuses (PD-483 bytes).
    let mut forged = Encoder::new();
    forged.str_field("ExactValues");
    assert!(
        Decoder::new(&forged.finish())
            .field::<NumericalSemantics>()
            .is_err()
    );
    let pd483 = encode(&row)
        .windows(18)
        .position(|w| w == b"CertifiedEnclosure");
    let at = pd483.expect("semantics token in the row bytes");
    let mut planted = encode(&row);
    // Swap the 18-byte token for a 10-byte one, fixing its frame length.
    planted.splice(at - 8..at + 18, {
        let mut f = (10u64).to_le_bytes().to_vec();
        f.extend_from_slice(b"ExactValue");
        f
    });
    let err = decode::<OperationProperties>(&planted).unwrap_err();
    assert!(err.reason.contains("pd-483"), "{err}");
    support::emit("bd-604.01-values.jsonl", &lines);
}

#[test]
fn each_property_composes_by_its_own_rule_on_hand_built_pairs() {
    use BoundProvenance as P;
    use NumericalSemantics as S;
    use ReplayScope as R;
    let t = Instant::now();
    // Numerical semantics: weakest input wins.
    assert_eq!(
        S::weakest([S::ExactValue, S::CertifiedEnclosure]),
        Some(S::CertifiedEnclosure)
    );
    assert_eq!(
        S::weakest([S::BoundedApproximation, S::CertifiedEnclosure]),
        Some(S::BoundedApproximation)
    );
    assert_eq!(
        S::weakest([S::EmpiricalEstimate, S::ExactValue]),
        Some(S::EmpiricalEstimate)
    );
    // An enclosure survives arithmetic only through fs-ivl (among float paths); exact arithmetic does not round.
    assert_eq!(
        ArithmeticPath::FsIvl.compose(&[S::CertifiedEnclosure]),
        S::CertifiedEnclosure
    );
    assert_eq!(
        ArithmeticPath::FsIvl.compose(&[S::ExactValue]),
        S::CertifiedEnclosure
    );
    assert_eq!(
        ArithmeticPath::RoundedFloat.compose(&[S::CertifiedEnclosure]),
        S::BoundedApproximation
    );
    assert_eq!(
        ArithmeticPath::Sampling.compose(&[S::CertifiedEnclosure]),
        S::EmpiricalEstimate
    );
    assert_eq!(
        ArithmeticPath::Exact.compose(&[S::CertifiedEnclosure]),
        S::CertifiedEnclosure
    );
    assert_eq!(
        ArithmeticPath::Exact.compose(&[S::ExactValue]),
        S::ExactValue
    );
    // Bound provenance: weakest step.
    assert_eq!(
        P::weakest([P::Proof, P::VerifiedInterval]),
        Some(P::VerifiedInterval)
    );
    assert_eq!(
        P::weakest([P::VerifiedInterval, P::EmpiricalBenchmark, P::Proof]),
        Some(P::EmpiricalBenchmark)
    );
    assert_eq!(
        P::weakest([P::DifferentialHighPrecision, P::ExhaustiveDomain]),
        Some(P::DifferentialHighPrecision)
    );
    // Replay scope: weakest owner; the one ordered property.
    assert_eq!(
        R::weakest_owner([R::CrossIsa, R::OneHost, R::SameIsa]),
        Some(R::OneHost)
    );
    assert!(R::None < R::OneHost && R::OneHost < R::SameIsa && R::SameIsa < R::CrossIsa);
    // Portability: intersection.
    let a = Portability::new(&["x86_64", "aarch64"], &["rch"]).unwrap();
    let b = Portability::new(&["x86_64"], &["rch", "macos-dev"]).unwrap();
    let i = a.intersect(&b);
    assert_eq!(i.isas().collect::<Vec<_>>(), ["x86_64"]);
    assert_eq!(i.host_classes().collect::<Vec<_>>(), ["rch"]);
    // A composite: every rule at once; the estimand is the one declared for the composite, never computed.
    let left = OperationProperties::new(
        S::CertifiedEnclosure,
        Some(P::VerifiedInterval),
        R::CrossIsa,
        estimand("left"),
        a.clone(),
    )
    .unwrap();
    let right = OperationProperties::new(
        S::ExactValue,
        Some(P::Proof),
        R::OneHost,
        StochasticEstimand::None,
        b.clone(),
    )
    .unwrap();
    let c = OperationProperties::compose(
        &[&left, &right],
        ArithmeticPath::FsIvl,
        StochasticEstimand::None,
    )
    .unwrap();
    assert_eq!(c.semantics(), S::CertifiedEnclosure);
    assert_eq!(c.provenance(), Some(P::VerifiedInterval));
    assert_eq!(c.replay(), R::OneHost);
    assert_eq!(
        c.estimand(),
        &StochasticEstimand::None,
        "not inherited from `left`"
    );
    assert_eq!(c.portability(), &i);
    // Through rounded floats the enclosure is lost and the composite needs its float step's provenance.
    let det_step = OperationProperties::new(
        S::BoundedApproximation,
        Some(P::EmpiricalBenchmark),
        R::CrossIsa,
        StochasticEstimand::None,
        a,
    )
    .unwrap();
    let f = OperationProperties::compose(
        &[&left, &det_step],
        ArithmeticPath::RoundedFloat,
        StochasticEstimand::None,
    )
    .unwrap();
    assert_eq!(f.semantics(), S::BoundedApproximation);
    assert_eq!(f.provenance(), Some(P::EmpiricalBenchmark));
    // Estimand never inferred: a replay-scope change leaves it, and only an explicit declaration sets it.
    for scope in R::ALL {
        let p = OperationProperties::new(
            S::ExactValue,
            None,
            scope,
            StochasticEstimand::None,
            b.clone(),
        )
        .unwrap();
        assert_eq!(p.estimand(), &StochasticEstimand::None, "{scope:?}");
    }
    support::emit(
        "bd-604.01-composition.jsonl",
        &[Line::check(BEAD, "properties/composition", t)
            .input(
                "rules",
                b3(b"weakest-input;weakest-step;weakest-owner;declared;intersection"),
            )
            .render()],
    );
}

#[test]
fn the_45_1_mapping_holds_and_a_statistical_operation_without_an_estimand_is_refused() {
    use DeterminismClass as C;
    let t = Instant::now();
    assert_eq!(C::Exact.replay_scope(), Some(ReplayScope::CrossIsa));
    assert_eq!(C::Deterministic.replay_scope(), Some(ReplayScope::CrossIsa));
    assert_eq!(
        C::DeterministicPerIsa.replay_scope(),
        Some(ReplayScope::SameIsa)
    );
    assert_eq!(C::OneHost.replay_scope(), Some(ReplayScope::OneHost));
    assert_eq!(C::Uncontrolled.replay_scope(), Some(ReplayScope::None));
    assert_eq!(
        C::Statistical.replay_scope(),
        None,
        "a declaration, not a scope"
    );
    // Kinetic MC: a Statistical operation with its estimand; its runs carry same-isa per seed.
    let mc = C::Statistical
        .declare(
            NumericalSemantics::EmpiricalEstimate,
            None,
            estimand("mean gel time"),
            Some(ReplayScope::SameIsa),
            none_port(),
        )
        .unwrap();
    assert_eq!(mc.replay(), ReplayScope::SameIsa);
    assert!(mc.estimand().is_declared());
    // Fail-closed: no estimand, no seed scope, or a seed scope on a class with its own scope.
    let refused = C::Statistical
        .declare(
            NumericalSemantics::EmpiricalEstimate,
            None,
            StochasticEstimand::None,
            Some(ReplayScope::SameIsa),
            none_port(),
        )
        .unwrap_err();
    assert_eq!(refused, PropertyError::StatisticalWithoutEstimand);
    assert_eq!(
        C::Statistical
            .declare(
                NumericalSemantics::EmpiricalEstimate,
                None,
                estimand("x"),
                None,
                none_port()
            )
            .unwrap_err(),
        PropertyError::StatisticalWithoutSeedScope
    );
    assert_eq!(
        C::Exact
            .declare(
                NumericalSemantics::ExactValue,
                None,
                StochasticEstimand::None,
                Some(ReplayScope::SameIsa),
                none_port()
            )
            .unwrap_err(),
        PropertyError::SeedScopeOutsideStatistical
    );
    // The class gives replay scope only: `Exact` over an fs-ivl operation is still a CertifiedEnclosure (PD-483).
    let ivl = C::Exact
        .declare(
            NumericalSemantics::CertifiedEnclosure,
            Some(BoundProvenance::VerifiedInterval),
            StochasticEstimand::None,
            None,
            none_port(),
        )
        .unwrap();
    assert_eq!(ivl.replay(), ReplayScope::CrossIsa);
    assert_eq!(
        C::Exact
            .declare(
                NumericalSemantics::ExactValue,
                Some(BoundProvenance::VerifiedInterval),
                StochasticEstimand::None,
                None,
                none_port()
            )
            .unwrap_err(),
        PropertyError::IntervalDeclaredExactValue
    );
    // Single-ISA branch (OPEN-SUB-102): a cross-isa declaration fails closed to same-isa.
    assert_eq!(
        ReplayScope::CrossIsa.on_single_isa_branch(),
        ReplayScope::SameIsa
    );
    for s in [
        ReplayScope::None,
        ReplayScope::OneHost,
        ReplayScope::SameIsa,
    ] {
        assert_eq!(s.on_single_isa_branch(), s);
    }
    support::emit(
        "bd-604.01-class-mapping.jsonl",
        &[
            Line::check(BEAD, "properties/replay-scope/class-mapping", t)
                .input(
                    "classes",
                    b3(b"Exact,Deterministic,DeterministicPerIsa,OneHost,Statistical,Uncontrolled"),
                )
                .render(),
        ],
    );
}

#[test]
fn contract_cells_read_by_leading_token_and_unknown_values_are_refused() {
    let t = Instant::now();
    let ok = |cells: [&str; 5]| {
        OperationProperties::from_cells(cells[0], cells[1], cells[2], cells[3], cells[4])
            .unwrap_or_else(|e| panic!("{cells:?}: {e}"))
    };
    let p = ok([
        "`ExactValue` (interval endpoints exact)",
        "n/a (exact)",
        "`same-isa`",
        "`none`",
        "x86-64 Linux (rch workers)",
    ]);
    assert_eq!(p.semantics(), NumericalSemantics::ExactValue);
    assert_eq!(p.provenance(), None);
    assert_eq!(p.replay(), ReplayScope::SameIsa);
    assert_eq!(p.portability().isas().collect::<Vec<_>>(), ["x86_64"]);
    assert_eq!(p.portability().host_classes().collect::<Vec<_>>(), ["rch"]);
    let p = ok([
        "BoundedApproximation (binary64; relative residual ≤ 1e-10)",
        "Proof for the polynomial terms; EmpiricalBenchmark for the ln T terms",
        "cross-isa (fails closed to same-isa until OPEN-SUB-102)",
        "None",
        "shown: rch worker ISA",
    ]);
    assert_eq!(
        p.provenance(),
        Some(BoundProvenance::EmpiricalBenchmark),
        "weakest step"
    );
    assert_eq!(p.portability().isas().count(), 0, "no ISA named");
    let p = ok([
        "EmpiricalEstimate",
        "none",
        "one-host",
        "mean gel time; convergence: 8 batch means agree; uncertainty: 95 % interval",
        "shown: x86_64",
    ]);
    assert!(p.estimand().is_declared());
    for (cells, slug) in [
        (
            ["Exactly", "none", "cross-isa", "none", "x86_64"],
            "properties/unknown-value",
        ),
        (
            ["ExactValue", "Proven", "cross-isa", "none", "x86_64"],
            "properties/unknown-value",
        ),
        (
            [
                "ExactValue",
                "none",
                "as fs-evidence declares",
                "none",
                "x86_64",
            ],
            "properties/unknown-value",
        ),
        (
            ["ExactValue", "none", "cross-isa", "mean only", "x86_64"],
            "properties/incomplete-estimand",
        ),
        (
            ["ExactValue", "none", "cross-isa", "none", "  "],
            "properties/unknown-value",
        ),
        (
            ["CertifiedEnclosure", "none", "cross-isa", "none", "x86_64"],
            "properties/bound-without-provenance",
        ),
        (
            [
                "ExactValue",
                "VerifiedInterval",
                "cross-isa",
                "none",
                "x86_64",
            ],
            "properties/pd-483-interval-declared-exact-value",
        ),
        (
            [
                "ExactValue",
                "Proof (via `VerifiedInterval` arithmetic)",
                "cross-isa",
                "none",
                "x86_64",
            ],
            "properties/pd-483-interval-declared-exact-value",
        ),
    ] {
        let e = OperationProperties::from_cells(cells[0], cells[1], cells[2], cells[3], cells[4])
            .unwrap_err();
        assert_eq!(e.slug(), slug, "{cells:?}: {e}");
    }
    support::emit(
        "bd-604.01-cells.jsonl",
        &[Line::check(BEAD, "properties/contract-cells", t)
            .input(
                "cases",
                b3(b"leading-token;weakest-step;estimand-keys;planted-unknowns"),
            )
            .render()],
    );
}

/// Property (§56.0 rule 3): encode then decode is the identity, exhaustively over the 13 semantics, provenance and
/// replay values, and over 256 seeded estimand records and 256 seeded ISA/host-class sets.
#[test]
fn encode_decode_is_the_identity_exhaustively_and_over_seeded_records() {
    const CASES: u64 = 256;
    let base = support::master_seed(0x0604_0001_c0de_c0de);
    let mut lines = Vec::new();
    let t = Instant::now();
    let mut count = 0;
    for v in NumericalSemantics::ALL {
        round_trip(&v);
        count += 1;
    }
    for v in BoundProvenance::ALL {
        round_trip(&v);
        count += 1;
    }
    for v in ReplayScope::ALL {
        round_trip(&v);
        count += 1;
    }
    assert_eq!(count, 13);
    lines.push(
        Line::check(BEAD, "properties/round-trip/exhaustive-13", t)
            .input("values", b3(b"4 semantics, 5 provenance, 4 replay scopes"))
            .render(),
    );
    const ALPHABET: &[u8] = b"abcdefghij klmnop;:%0123456789-";
    let word = |rng: &mut support::Rng| -> String {
        let n = 1 + rng.below(24) as usize;
        let s: String = (0..n)
            .map(|_| ALPHABET[rng.below(ALPHABET.len() as u64) as usize] as char)
            .collect();
        let s = s.trim().to_owned();
        if s.is_empty() { "e".to_owned() } else { s }
    };
    const NAMES: [&str; 8] = [
        "x86_64",
        "aarch64",
        "riscv64",
        "rch",
        "macos-dev",
        "linux-a",
        "b_2",
        "z9",
    ];
    for i in 0..CASES {
        let s = base ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut rng = support::Rng::new(s);
        let t = Instant::now();
        let e = if rng.below(5) == 0 {
            StochasticEstimand::None
        } else {
            StochasticEstimand::Declared(
                EstimandDeclaration::new(&word(&mut rng), &word(&mut rng), &word(&mut rng))
                    .unwrap(),
            )
        };
        let pick = |rng: &mut support::Rng| -> Vec<&str> {
            NAMES
                .iter()
                .copied()
                .filter(|_| rng.below(2) == 0)
                .collect()
        };
        let (isas, hosts) = (pick(&mut rng), pick(&mut rng));
        let port = Portability::new(&isas, &hosts).unwrap();
        let ok = std::panic::catch_unwind(|| {
            round_trip(&e);
            round_trip(&port);
            let row = OperationProperties::new(
                NumericalSemantics::EmpiricalEstimate,
                None,
                ReplayScope::OneHost,
                e.clone(),
                port.clone(),
            )
            .unwrap();
            assert_eq!(decode::<OperationProperties>(&encode(&row)).unwrap(), row);
        })
        .is_ok();
        lines.push(
            Line::check(BEAD, format!("properties/round-trip/seeded/{i}"), t)
                .input("seed", seed(s))
                .outcome(if ok { "PASS" } else { "FAIL" })
                .render(),
        );
        assert!(
            ok,
            "seed {s} (case {i}): estimand {e:?}, portability {port:?}"
        );
    }
    support::emit("bd-604.01-round-trip.jsonl", &lines);
}
