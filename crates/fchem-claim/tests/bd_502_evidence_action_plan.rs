//! BD-502.01: `EvidenceActionPlan` (`Actions` with all four `PlannedAction` kinds) and
//! `NoKnownIdentifyingAction` in `fchem-claim`, serialized canonically inside `RefusalValue`
//! (§7.6; INV-CLM-12; INV-WEDGE-01).

use fchem_claim::form::FchemCode;
use fchem_claim::refusal::plan::{
    Contingency, CostBasis, CostEstimate, DesignAction, DesignStrategy, DiscriminationEstimate,
    ElicitPreferenceAction, EvidenceActionPlan, InterventionSketch, MeasureAction, PlannedAction,
    ProtocolCitation, ProtocolId, SoftwareRepairAction, StructuralEquivalenceOrConfusionRef,
    Unresolved,
};
use fchem_claim::refusal::value::{ConsumedDenial, DurCode, RefusalValue};
use fchem_elements::Rational;

const SEED_BD_502_01: u64 = 0xBD50_2001_2026_1220;
const CASES: u64 = 1_000;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn range(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn r(s: &str) -> Rational {
    s.parse().expect("rational")
}

fn cost_with_range(lo: &str, exp: &str, hi: &str) -> CostEstimate {
    CostEstimate {
        unit: "lab-days".into(),
        expected: r(exp),
        range: Some((r(lo), r(hi))),
        basis: CostBasis::Declared,
    }
}

#[test]
fn bd_502_01_unit_four_plan_variants_all_action_kinds_cost_ranges_and_no_colour_or_grant() {
    // Variant 1: Actions with one step.
    let single_step = EvidenceActionPlan::Actions {
        steps: vec![PlannedAction::Measure(MeasureAction {
            label: "step-1-dsc".into(),
            protocols: vec![ProtocolCitation {
                id: ProtocolId::parse("PROT-DSC-01").unwrap(),
                control: Some("indium-cal".into()),
            }],
            cost: cost_with_range("1", "2", "3"),
        })],
        contingencies: Vec::new(),
        discrimination: DiscriminationEstimate::NotEstimated {
            pending: "observability-report".into(),
        },
        cost: cost_with_range("1", "2", "3"),
        residual: Vec::new(),
    };
    single_step.validate_cost_ranges().expect("cost range valid");
    let rv1 = RefusalValue::builder(DurCode::ServiceLife)
        .what("single-step refusal")
        .fix(single_step.clone())
        .build()
        .expect("builds");
    assert_eq!(
        RefusalValue::decode_canonical(&rv1.encode_canonical()).unwrap(),
        rv1
    );

    // Variant 2: Actions with all four PlannedAction kinds, contingencies, and residual.
    let multi_step = EvidenceActionPlan::Actions {
        steps: vec![
            PlannedAction::Measure(MeasureAction {
                label: "measure-step".into(),
                protocols: vec![ProtocolCitation {
                    id: ProtocolId::parse("PROT-DMA-01").unwrap(),
                    control: None,
                }],
                cost: cost_with_range("1", "2", "3"),
            }),
            PlannedAction::Design(DesignAction {
                label: "design-step".into(),
                strategy: DesignStrategy::Sequential,
                spec: "two-factor-temperature-humidity".into(),
                cost: cost_with_range("2", "3", "5"),
            }),
            PlannedAction::SoftwareRepair(SoftwareRepairAction {
                label: "repair-step".into(),
                issue: "add-explicit-transfer-model".into(),
                cost: cost_with_range("1", "2", "4"),
            }),
            PlannedAction::ElicitPreference(ElicitPreferenceAction {
                label: "elicit-step".into(),
                decision_criterion: "max-acceptable-risk-rate".into(),
                cost: cost_with_range("1", "1", "2"),
            }),
        ],
        contingencies: vec![Contingency {
            after: "measure-step".into(),
            if_observed: "modulus-shift-gt-20pct".into(),
            then: "run-design-step".into(),
        }],
        discrimination: DiscriminationEstimate::NotEstimated {
            pending: "BD-506".into(),
        },
        cost: cost_with_range("5", "8", "14"),
        residual: vec![Unresolved {
            item: "untested-low-temperature-regime".into(),
            cites: "OPEN-OWN-12".into(),
        }],
    };
    multi_step.validate_cost_ranges().expect("all ranges valid");
    let rv2 = RefusalValue::builder(DurCode::BelowTestedT)
        .what("multi-step refusal across all four PlannedAction kinds")
        .fix(multi_step)
        .build()
        .expect("builds");
    let bytes2 = rv2.encode_canonical();
    assert_eq!(bytes2, rv2.encode_canonical(), "canonical bytes deterministic");
    assert_eq!(RefusalValue::decode_canonical(&bytes2).unwrap(), rv2);

    // Variant 3: NoKnownIdentifyingAction with equivalence reference and missing intervention.
    let no_action_some = EvidenceActionPlan::NoKnownIdentifyingAction {
        equivalence: StructuralEquivalenceOrConfusionRef::StructuralEquivalenceClass {
            id: "eq-class-07".into(),
            law_family: "isothermal-relaxation-pair".into(),
        },
        missing: Some(InterventionSketch {
            kind: "orthogonal-temperature-jump".into(),
            description: "independent activation-energy probe separating coupled modes".into(),
        }),
    };
    let rv3 = RefusalValue::builder(DurCode::ServiceLife)
        .what("structurally equivalent hypothesis set")
        .fix(no_action_some)
        .build()
        .expect("NoKnownIdentifyingAction is a valid fix");
    assert_eq!(
        RefusalValue::decode_canonical(&rv3.encode_canonical()).unwrap(),
        rv3
    );

    // Variant 4: NoKnownIdentifyingAction with missing = None.
    let no_action_none = EvidenceActionPlan::NoKnownIdentifyingAction {
        equivalence: StructuralEquivalenceOrConfusionRef::ConfusionGraph {
            id: "cg-precision-1e-3".into(),
            precision: "1e-3".into(),
        },
        missing: None,
    };
    let rv4 = RefusalValue::builder(DurCode::ServiceLife)
        .what("irreducible confusion at stated precision")
        .fix(no_action_none)
        .build()
        .expect("builds");
    assert_eq!(
        RefusalValue::decode_canonical(&rv4.encode_canonical()).unwrap(),
        rv4
    );

    // Point cost without a range fails validation.
    let point_cost = EvidenceActionPlan::Actions {
        steps: vec![PlannedAction::SoftwareRepair(SoftwareRepairAction {
            label: "bad-point-cost".into(),
            issue: "point-cost-issue".into(),
            cost: CostEstimate {
                unit: "lab-days".into(),
                expected: r("3"),
                range: None,
                basis: CostBasis::Declared,
            },
        })],
        contingencies: Vec::new(),
        discrimination: DiscriminationEstimate::NotEstimated {
            pending: "BD-506".into(),
        },
        cost: CostEstimate {
            unit: "lab-days".into(),
            expected: r("3"),
            range: None,
            basis: CostBasis::Declared,
        },
        residual: Vec::new(),
    };
    assert!(point_cost.validate_cost_ranges().is_err());

    // Source audit: plan.rs carries no colour or grant field and no flagship identifiers (INV-WEDGE-01).
    let src = include_str!("../src/refusal/plan.rs");
    let code_only: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    for forbidden in ["GrantSet", "OperationGrant", "AdmittedColor", "J-A", "J-B"] {
        assert!(
            !code_only.contains(forbidden),
            "plan.rs must not contain `{forbidden}`"
        );
    }
}

#[test]
fn bd_502_01_property_1000_seeded_plans_roundtrip_and_canonical_bytes_stable() {
    let mut rng = Rng(SEED_BD_502_01);
    for case in 0..CASES {
        let plan = if rng.range(4) == 0 {
            let eq = match rng.range(3) {
                0 => StructuralEquivalenceOrConfusionRef::StructuralEquivalenceClass {
                    id: format!("eq-{case}"),
                    law_family: format!("fam-{}", rng.range(10)),
                },
                1 => StructuralEquivalenceOrConfusionRef::ConfusionGraph {
                    id: format!("cg-{case}"),
                    precision: "1e-2".into(),
                },
                _ => StructuralEquivalenceOrConfusionRef::CompatibleHypothesisSet {
                    id: format!("chs-{case}"),
                    precision: "5e-2".into(),
                },
            };
            let missing = if rng.range(2) == 0 {
                Some(InterventionSketch {
                    kind: format!("int-{}", rng.range(5)),
                    description: format!("break equivalence {case}"),
                })
            } else {
                None
            };
            EvidenceActionPlan::NoKnownIdentifyingAction {
                equivalence: eq,
                missing,
            }
        } else {
            let n_steps = 1 + rng.range(4) as usize;
            let mut steps = Vec::with_capacity(n_steps);
            let mut sum_lo: i128 = 0;
            let mut sum_exp: i128 = 0;
            let mut sum_hi: i128 = 0;
            for s in 0..n_steps {
                let lo = 1 + rng.range(5) as i128;
                let exp = lo + rng.range(4) as i128;
                let hi = exp + rng.range(5) as i128;
                sum_lo += lo;
                sum_exp += exp;
                sum_hi += hi;
                let cost = CostEstimate {
                    unit: "lab-days".into(),
                    expected: Rational::integer(exp),
                    range: Some((Rational::integer(lo), Rational::integer(hi))),
                    basis: if rng.range(2) == 0 {
                        CostBasis::Declared
                    } else {
                        CostBasis::Illustrative
                    },
                };
                let label = format!("step-{case}-{s}");
                let action = match rng.range(4) {
                    0 => PlannedAction::Measure(MeasureAction {
                        label,
                        protocols: vec![ProtocolCitation {
                            id: ProtocolId::parse("PROT-DSC-01").unwrap(),
                            control: (rng.range(2) == 0).then(|| "dark".into()),
                        }],
                        cost,
                    }),
                    1 => PlannedAction::Design(DesignAction {
                        label,
                        strategy: if rng.range(2) == 0 {
                            DesignStrategy::Sequential
                        } else {
                            DesignStrategy::Batched
                        },
                        spec: format!("doe-{case}-{s}"),
                        cost,
                    }),
                    2 => PlannedAction::SoftwareRepair(SoftwareRepairAction {
                        label,
                        issue: format!("bug-{case}-{s}"),
                        cost,
                    }),
                    _ => PlannedAction::ElicitPreference(ElicitPreferenceAction {
                        label,
                        decision_criterion: format!("tol-{case}-{s}"),
                        cost,
                    }),
                };
                steps.push(action);
            }
            EvidenceActionPlan::Actions {
                steps,
                contingencies: vec![Contingency {
                    after: format!("step-{case}-0"),
                    if_observed: "diverges".into(),
                    then: "escalate".into(),
                }],
                discrimination: DiscriminationEstimate::NotEstimated {
                    pending: "BD-506".into(),
                },
                cost: CostEstimate {
                    unit: "lab-days".into(),
                    expected: Rational::integer(sum_exp),
                    range: Some((Rational::integer(sum_lo), Rational::integer(sum_hi))),
                    basis: CostBasis::Declared,
                },
                residual: vec![Unresolved {
                    item: format!("res-{case}"),
                    cites: "EP-21".into(),
                }],
            }
        };

        plan.validate_cost_ranges()
            .unwrap_or_else(|e| panic!("seed={SEED_BD_502_01:#x} case={case} cost invalid: {e}"));
        let rv = RefusalValue::builder(DurCode::ServiceLife)
            .what(format!("case-{case}"))
            .fix(plan.clone())
            .build()
            .expect("builds");
        let bytes1 = rv.encode_canonical();
        let bytes2 = rv.encode_canonical();
        assert_eq!(
            bytes1, bytes2,
            "seed={SEED_BD_502_01:#x} case={case} unstable canonical bytes"
        );
        let decoded = RefusalValue::decode_canonical(&bytes1)
            .unwrap_or_else(|e| panic!("seed={SEED_BD_502_01:#x} case={case} decode error: {e}"));
        assert_eq!(
            decoded, rv,
            "seed={SEED_BD_502_01:#x} case={case} round-trip mismatch:\nleft={decoded:?}\nright={rv:?}"
        );
    }
}

/// Green proves: every eight-byte field of a refusal's bytes, its five list lengths included, can claim `u64::MAX`
/// and the decoder answers with an error that names the list, without reserving memory for the claim.
#[test]
fn a_forged_length_is_refused_at_every_list_without_reserving_for_it() {
    let cost = || cost_with_range("1", "2", "3");
    let plan = EvidenceActionPlan::Actions {
        steps: vec![PlannedAction::Measure(MeasureAction {
            label: "dsc".into(),
            protocols: vec![ProtocolCitation {
                id: ProtocolId::parse("PROT-DSC-01").expect("protocol id"),
                control: None,
            }],
            cost: cost(),
        })],
        contingencies: vec![Contingency {
            after: "dsc".into(),
            if_observed: "two peaks".into(),
            then: "repeat at a slower rate".into(),
        }],
        discrimination: DiscriminationEstimate::NotEstimated {
            pending: "BD-506".into(),
        },
        cost: cost(),
        residual: vec![Unresolved {
            item: "crystal form".into(),
            cites: "EP-21".into(),
        }],
    };
    let mut value = RefusalValue::builder(DurCode::ServiceLife)
        .what("lifetime")
        .fix(plan)
        .build()
        .expect("builds");
    value.consume_denial(ConsumedDenial {
        by: "policy".into(),
        decision: "deny".into(),
        code: FchemCode::parse("FCHEM-DUR-SERVICE-LIFE").expect("code"),
        reason: "untested temperature".into(),
    });
    let bytes = value.encode_canonical();
    assert_eq!(RefusalValue::decode_canonical(&bytes).as_ref(), Ok(&value));

    // A framed `u64` is its frame length, 8, then the number.
    let errors: Vec<String> = (0..bytes.len() - 15)
        .filter(|at| bytes[*at..at + 8] == 8_u64.to_le_bytes())
        .map(|at| {
            let mut forged = bytes.clone();
            forged[at + 8..at + 16].copy_from_slice(&u64::MAX.to_le_bytes());
            RefusalValue::decode_canonical(&forged).expect_err("a forged field decoded")
        })
        .collect();
    for list in [
        "denials[1]",
        "steps[1]",
        "protocols[1]",
        "contingencies[",
        "residual[1]",
    ] {
        assert!(
            errors.iter().any(|e| e.contains(list)),
            "no forged length reached {list}: {errors:?}"
        );
    }
}
