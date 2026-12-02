//! BD-604.02: §45.5 rules 1-5 over the property product (R3X review, AR25; PD-483).
//!
//! Unit: rule 5, `Verified` with `EmpiricalBenchmark` or `DifferentialHighPrecision` provenance refuses
//! `FCHEM-CLM-BOUND-UNPROVEN` and with `VerifiedInterval` (or `Proof`, `ExhaustiveDomain`) over its declared domain
//! passes; a sound step over another domain refuses; `fs_math::det`'s row (`BoundedApproximation`,
//! `EmpiricalBenchmark`) never passes. Rule 1, a deterministic biased operation gets the same refusal at every replay
//! scope. Rule 2, a `Statistical` declaration with replay `none` is valid and stays `Estimated`. Rule 3 (PD-483), a
//! `VerifiedInterval` operation declared `ExactValue` is refused and the same declared `CertifiedEnclosure` passes.
//! Rule 4, `cross-isa` against `one-host` is refused until §45.6 lands. Property: over 256 seeded provenance chains of
//! length 1..=8 under a `Verified` claim over a declared domain, the rule-5 verdict equals the weakest step's
//! soundness, and neither reordering the chain nor reducing it to its weakest step changes it. One §56.0 line per case
//! (`stage` `bound-rule/<case>`).
//!
//! What green does NOT prove: that a declared provenance is true of its code (BD-604.04 checks fs-ivl soundness
//! differentially), or that BD-050's mint calls this check (its bead wires it).

mod support;

use fchem_elements::RefusalCode;
use fchem_elements::codec::bound::{
    BoundClaim, BoundStep, DomainId, compare_replay_scopes, require_sound_bound,
};
use fchem_elements::codec::properties::{
    BoundProvenance, DeterminismClass, EstimandDeclaration, NumericalSemantics,
    OperationProperties, Portability, PropertyError, ReplayScope, StochasticEstimand,
};
use std::time::Instant;
use support::log56::{Line, b3, seed};

const BEAD: &str = "BD-604.02";
const BOUND_UNPROVEN: &str = "FCHEM-CLM-BOUND-UNPROVEN";

fn claim(
    semantics: NumericalSemantics,
    steps: &[(BoundProvenance, &str)],
    domain: &str,
) -> BoundClaim {
    BoundClaim {
        operation: "op".to_owned(),
        semantics,
        chain: steps
            .iter()
            .map(|(p, d)| BoundStep {
                provenance: *p,
                domain: DomainId::new(d),
            })
            .collect(),
        domain: DomainId::new(domain),
    }
}

fn verdict(c: &BoundClaim) -> Option<&'static str> {
    require_sound_bound(c).err().map(|r| {
        assert_eq!(r.code, RefusalCode::BoundUnproven);
        assert!(!r.next_actions.is_empty(), "a refusal names its repair");
        r.code.as_str()
    })
}

fn line(
    case: &str,
    t: Instant,
    c: &BoundClaim,
    refusal: Option<&str>,
    expected: Option<&str>,
) -> String {
    let ok = refusal == expected;
    Line::check(BEAD, format!("bound-rule/{case}"), t)
        .input("claim", b3(format!("{c:?}").as_bytes()))
        .outcome(if ok { "PASS" } else { "FAIL" })
        .refusal(refusal)
        .render()
}

fn port() -> Portability {
    Portability::new(&["x86_64"], &["rch"]).unwrap()
}

#[test]
fn rule_5_refuses_every_unsound_provenance_and_passes_verified_interval_over_its_domain() {
    use BoundProvenance as P;
    use NumericalSemantics as S;
    let d = "molar-mass:ciaaw-2024:counts<=2^53";
    let cases: Vec<(&str, BoundClaim, Option<&str>)> = vec![
        (
            "empirical-benchmark",
            claim(S::CertifiedEnclosure, &[(P::EmpiricalBenchmark, d)], d),
            Some(BOUND_UNPROVEN),
        ),
        (
            "differential-high-precision",
            claim(
                S::CertifiedEnclosure,
                &[(P::DifferentialHighPrecision, d)],
                d,
            ),
            Some(BOUND_UNPROVEN),
        ),
        (
            "verified-interval",
            claim(S::CertifiedEnclosure, &[(P::VerifiedInterval, d)], d),
            None,
        ),
        (
            "proof",
            claim(S::CertifiedEnclosure, &[(P::Proof, d)], d),
            None,
        ),
        (
            "exhaustive-domain",
            claim(S::CertifiedEnclosure, &[(P::ExhaustiveDomain, d)], d),
            None,
        ),
        (
            "chain-weakest-empirical",
            claim(
                S::CertifiedEnclosure,
                &[
                    (P::Proof, d),
                    (P::VerifiedInterval, d),
                    (P::EmpiricalBenchmark, d),
                ],
                d,
            ),
            Some(BOUND_UNPROVEN),
        ),
        (
            "verified-interval-other-domain",
            claim(
                S::CertifiedEnclosure,
                &[(P::VerifiedInterval, "counts<=100")],
                d,
            ),
            Some(BOUND_UNPROVEN),
        ),
        (
            "no-declared-domain",
            claim(S::CertifiedEnclosure, &[(P::VerifiedInterval, "")], ""),
            Some(BOUND_UNPROVEN),
        ),
        (
            "enclosure-without-bound",
            claim(S::CertifiedEnclosure, &[], d),
            Some(BOUND_UNPROVEN),
        ),
        ("exact-value", claim(S::ExactValue, &[], d), None),
        (
            "empirical-estimate",
            claim(S::EmpiricalEstimate, &[(P::Proof, d)], d),
            Some(BOUND_UNPROVEN),
        ),
        // FACT (FrankenSim 819d36bd96): fs_math::det ULP budgets are measured maxima, so its results never mint Verified.
        (
            "fs-math-det",
            claim(S::BoundedApproximation, &[(P::EmpiricalBenchmark, d)], d),
            Some(BOUND_UNPROVEN),
        ),
    ];
    let mut lines = Vec::new();
    for (name, c, expected) in &cases {
        let t = Instant::now();
        let got = verdict(c);
        lines.push(line(name, t, c, got, *expected));
        assert_eq!(got, *expected, "case {name}: {c:?}");
    }
    support::emit("bd-604.02-rule-5.jsonl", &lines);
}

#[test]
fn rule_1_a_deterministic_biased_operation_gains_no_authority_from_cross_isa_replay() {
    let mut lines = Vec::new();
    for scope in ReplayScope::ALL {
        let t = Instant::now();
        let biased = OperationProperties::new(
            NumericalSemantics::BoundedApproximation,
            Some(BoundProvenance::EmpiricalBenchmark),
            scope,
            StochasticEstimand::None,
            port(),
        )
        .unwrap();
        let c = BoundClaim::from_declaration("deterministic-biased-model", &biased);
        let got = verdict(&c);
        lines.push(line(
            &format!("rule-1/{}", scope.token()),
            t,
            &c,
            got,
            Some(BOUND_UNPROVEN),
        ));
        assert_eq!(
            got,
            Some(BOUND_UNPROVEN),
            "replay {scope:?} lifted the verdict"
        );
    }
    support::emit("bd-604.02-rule-1.jsonl", &lines);
}

#[test]
fn rule_2_a_statistical_non_bitwise_estimator_is_declared_and_stays_estimated() {
    let t = Instant::now();
    let mc = DeterminismClass::Statistical
        .declare(
            NumericalSemantics::EmpiricalEstimate,
            None,
            StochasticEstimand::Declared(
                EstimandDeclaration::new("mean gel time", "8 batch means agree", "95 % interval")
                    .unwrap(),
            ),
            Some(ReplayScope::None),
            port(),
        )
        .expect("a non-bitwise estimator is a valid declaration");
    let c = BoundClaim::from_declaration("kinetic-mc-ensemble", &mc);
    let got = verdict(&c);
    support::emit(
        "bd-604.02-rule-2.jsonl",
        &[line(
            "rule-2/statistical-none",
            t,
            &c,
            got,
            Some(BOUND_UNPROVEN),
        )],
    );
    assert_eq!(
        got,
        Some(BOUND_UNPROVEN),
        "its evidence permits Estimated, never Verified"
    );
}

#[test]
fn rule_3_pd_483_an_interval_operation_declared_exact_value_is_refused() {
    let t = Instant::now();
    let refused = OperationProperties::new(
        NumericalSemantics::ExactValue,
        Some(BoundProvenance::VerifiedInterval),
        ReplayScope::CrossIsa,
        StochasticEstimand::None,
        port(),
    )
    .unwrap_err();
    assert_eq!(refused, PropertyError::IntervalDeclaredExactValue);
    let honest = OperationProperties::new(
        NumericalSemantics::CertifiedEnclosure,
        Some(BoundProvenance::VerifiedInterval),
        ReplayScope::CrossIsa,
        StochasticEstimand::None,
        port(),
    )
    .expect("the same operation declared CertifiedEnclosure");
    assert_eq!(
        require_sound_bound(&BoundClaim::from_declaration("molar_mass", &honest)),
        Ok(())
    );
    support::emit(
        "bd-604.02-rule-3.jsonl",
        &[
            Line::check(BEAD, "bound-rule/rule-3/pd-483-planted", t)
                .input("declaration", b3(b"ExactValue|VerifiedInterval|cross-isa"))
                .extra("error", support::json_str(refused.slug()))
                .render(),
            Line::check(BEAD, "bound-rule/rule-3/pd-483-honest", t)
                .input(
                    "declaration",
                    b3(b"CertifiedEnclosure|VerifiedInterval|cross-isa"),
                )
                .render(),
        ],
    );
}

#[test]
fn rule_4_mixed_replay_scopes_are_refused_until_the_coupling_design_lands() {
    let t = Instant::now();
    assert_eq!(
        compare_replay_scopes(ReplayScope::CrossIsa, ReplayScope::OneHost),
        Err(PropertyError::MixedReplayScopes {
            left: ReplayScope::CrossIsa,
            right: ReplayScope::OneHost
        })
    );
    for a in ReplayScope::ALL {
        for b in ReplayScope::ALL {
            let r = compare_replay_scopes(a, b);
            assert_eq!(r.is_ok(), a == b, "{a:?} vs {b:?}");
        }
    }
    assert_eq!(
        compare_replay_scopes(ReplayScope::SameIsa, ReplayScope::SameIsa),
        Ok(ReplayScope::SameIsa)
    );
    support::emit(
        "bd-604.02-rule-4.jsonl",
        &[Line::check(BEAD, "bound-rule/rule-4/mixed-scopes", t)
            .input("pairs", b3(b"4x4 replay scopes"))
            .render()],
    );
}

/// Property (§56.0 rule 3): the rule-5 verdict depends only on the weakest step.
#[test]
fn the_rule_5_verdict_depends_only_on_the_weakest_step() {
    const CASES: u64 = 256;
    let base = support::master_seed(0x0604_0002_b0de_b0de);
    let d = "declared-domain";
    let mut lines = Vec::new();
    for i in 0..CASES {
        let s = base ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut rng = support::Rng::new(s);
        let t = Instant::now();
        let len = 1 + rng.below(8) as usize;
        let mut chain: Vec<(BoundProvenance, &str)> = (0..len)
            .map(|_| (BoundProvenance::ALL[rng.below(5) as usize], d))
            .collect();
        let weakest = BoundProvenance::weakest(chain.iter().map(|(p, _)| *p)).unwrap();
        let c = claim(NumericalSemantics::CertifiedEnclosure, &chain, d);
        let got = require_sound_bound(&c).is_ok();
        rng.shuffle(&mut chain);
        let shuffled =
            require_sound_bound(&claim(NumericalSemantics::CertifiedEnclosure, &chain, d)).is_ok();
        let alone = require_sound_bound(&claim(
            NumericalSemantics::CertifiedEnclosure,
            &[(weakest, d)],
            d,
        ))
        .is_ok();
        let ok = got == weakest.is_sound() && shuffled == got && alone == got;
        lines.push(
            Line::check(BEAD, format!("bound-rule/weakest-step/{i}"), t)
                .input("seed", seed(s))
                .outcome(if ok { "PASS" } else { "FAIL" })
                .refusal((!got).then_some(BOUND_UNPROVEN))
                .render(),
        );
        assert!(
            ok,
            "seed {s} (case {i}): chain {chain:?}, weakest {weakest:?}, verdict {got}, shuffled {shuffled}, alone {alone}"
        );
    }
    support::emit("bd-604.02-weakest-step.jsonl", &lines);
}
