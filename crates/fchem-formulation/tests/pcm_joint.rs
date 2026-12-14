//! Correlated latent capacities retain the recipe and enclose interior extrema.

mod support;

use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::{
    AcidConvention, BasisDecl, CoreDscCard, CoupledMassFraction, DscBranch, DscMassBasis, DscScan,
    EnclosureMethod, EnclosureStatus, FoamGasSupport, FormulationSpec, IngredientRef,
    IsocyanateIndex, LicenseTier, MassState, NcoContent, OhNumber, OpaqueGrade, PcmJointState,
    PcmLatentBudget, PuBinding, QuantityInput, Role, Slot, SpecRevisionRef, Supplier,
    WaterReaction, compile_bound_pu,
};
use fs_blake3::hash_bytes;
use std::collections::BTreeMap;

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn range(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn grade(name: &str) -> IngredientRef {
    IngredientRef::OpaqueGrade(
        OpaqueGrade::new(
            Supplier::NOT_NAMED_BY_SPEC,
            name,
            SpecRevisionRef::new(
                hash_bytes(name.as_bytes()),
                "synthetic-1",
                LicenseTier::OpenRedistributable,
            )
            .unwrap(),
        )
        .unwrap(),
    )
}
fn fixture(scale: Rational, heat: RationalInterval) -> (FoamGasSupport, CoreDscCard) {
    let core = grade("synthetic core");
    let capsule =
        IngredientRef::pcm_subassembly(core.clone(), grade("synthetic shell"), range("0.5", "1"))
            .unwrap();
    let water = fchem_molgraph::read_smiles("O").unwrap().id().unwrap();
    let slots = [
        ("polyol", grade("synthetic polyol"), Role::Polyol),
        ("pcm", capsule, Role::PcmCapsule),
        ("water", IngredientRef::Molecule(water), Role::Water),
        ("iso", grade("synthetic isocyanate"), Role::Isocyanate),
    ]
    .into_iter()
    .map(|(name, ingredient, role)| {
        (
            name.to_owned(),
            Slot::new(ingredient, role, None, None).unwrap(),
        )
    })
    .collect();
    let amounts = [
        ("polyol", "60"),
        ("pcm", "30"),
        ("water", "1"),
        ("iso", "9"),
    ]
    .into_iter()
    .map(|(name, mass)| (name.to_owned(), r(mass)))
    .collect();
    let recipe = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap();
    let binding = PuBinding {
        expected_formulation: recipe.id(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(
            QuantityInput::illustrative(range("31", "31"), "synthetic NCO").unwrap(),
        )
        .unwrap(),
        target_index: IsocyanateIndex::new(r("105")).unwrap(),
        hydroxyl: BTreeMap::from([(
            "polyol".into(),
            OhNumber::new(
                QuantityInput::illustrative(range("112", "112"), "synthetic OH").unwrap(),
            )
            .unwrap(),
        )]),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::CountActiveHydrogen,
        inactive: BTreeMap::from([("pcm".into(), "synthetic conserved inert capsule".into())]),
        residual_water_g: Some(QuantityInput::command(Rational::ZERO)),
    };
    let pu = compile_bound_pu(&recipe, r("100").checked_mul(scale).unwrap(), &binding).unwrap();
    let gas = FoamGasSupport::from_bound(
        &pu,
        WaterReaction::ExhaustLimitingReagent,
        QuantityInput::illustrative(range("0", "1"), "synthetic retention support").unwrap(),
    )
    .unwrap();
    let card = CoreDscCard::new(
        core,
        SpecRevisionRef::new(
            hash_bytes(b"synthetic DSC control"),
            "synthetic-scan-1",
            LicenseTier::OpenRedistributable,
        )
        .unwrap(),
        QuantityInput::measured(heat, "synthetic declared DSC control, not an acquisition")
            .unwrap(),
        DscMassBasis::Core,
        DscScan {
            branch: DscBranch::Melting,
            scan_rate_k_per_min: r("10"),
            cycle_index: 1,
            thermal_history: "synthetic complete melting reference".into(),
        },
    )
    .unwrap();
    (gas, card)
}
fn state(loss: &str, core: &str, heat: &str) -> PcmJointState {
    PcmJointState {
        escaped_co2_mass_g: r(loss),
        capsule_core_share: r(core),
        enthalpy_j_per_g_core: r(heat),
    }
}

#[test]
fn anticorrelated_core_and_heat_have_an_exact_interior_maximum() {
    let (gas, card) = fixture(Rational::ONE, range("100", "200"));
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", card).unwrap();
    let original = budget.enclosure().unwrap();
    let segment = budget
        .joint_segment(
            state("0", "0.5", "200"),
            state("0", "1", "100"),
            "declared joint support A",
        )
        .unwrap();
    let result = segment.enclosure(1).unwrap();
    assert_eq!(result.total_batch_j.bounds, range("3000", "3375"));
    assert_eq!(result.total_batch_j.attained, result.total_batch_j.bounds);
    assert_eq!(result.total_batch_j.residual_gap, Rational::ZERO);
    assert_eq!(
        result.total_batch_j.method,
        EnclosureMethod::QuadraticStationaryPoint
    );
    assert_eq!(result.total_batch_j.status, EnclosureStatus::Exact);
    assert_eq!(result.per_final_g_j.bounds, range("30", "33.75"));
    assert_eq!(result.denominator_lower_bound_g, r("100"));
    for (t, expected) in [("0", "3000"), ("0.5", "3375"), ("1", "3000")] {
        assert_eq!(
            segment.evaluate(r(t)).unwrap().latent.total_batch_j,
            r(expected)
        );
    }
    assert_eq!(original.total_batch_j, range("1500", "6000"));
    assert_eq!(segment.budget().enclosure().unwrap(), original);
    assert_eq!(
        segment.budget().composition().formulation_id(),
        gas.bound().formulation_id()
    );
    assert_eq!(segment.source(), "declared joint support A");
    assert_eq!(segment.budget().card(), budget.card());
    assert_eq!(segment.budget().gas(), budget.gas());
    assert!(!segment.admitted());
}

#[test]
fn nonlinear_mass_normalization_is_enclosed_and_every_joint_article_closes() {
    let (gas, card) = fixture(Rational::ONE, range("100", "200"));
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", card).unwrap();
    let segment = budget
        .joint_segment(
            state("0", "0.5", "200"),
            state("1", "1", "100"),
            "synthetic gas/core/heat correlation",
        )
        .unwrap();
    let coarse = segment.enclosure(1).unwrap();
    let fine = segment.enclosure(32).unwrap();
    let parent = budget.enclosure().unwrap();
    for (joint, full) in [
        (fine.total_batch_j.bounds, parent.total_batch_j),
        (fine.per_final_g_j.bounds, parent.per_final_g_j),
    ] {
        assert!(full.contains(joint.lo()));
        assert!(full.contains(joint.hi()));
    }
    assert_eq!(
        fine.per_final_g_j.method,
        EnclosureMethod::RationalIntervalSubdivision
    );
    assert_eq!(fine.per_final_g_j.status, EnclosureStatus::Conservative);
    // On the bin starting at 1/2 the two endpoint masses sum to 6367/32 g.
    // The mixed control bounds the peak, but is not an observed capacity.
    assert_eq!(fine.per_final_g_j.bounds.lo(), r("30"));
    assert_eq!(fine.per_final_g_j.bounds.hi(), r("216000/6367"));
    assert_eq!(fine.per_final_g_j.attained.hi(), r("6750/199"));
    assert_eq!(fine.per_final_g_j.residual_gap, r("6750/1267033"));
    assert!(fine.per_final_g_j.residual_gap < coarse.per_final_g_j.residual_gap);
    assert_eq!(fine.denominator_lower_bound_g, r("99"));
    assert!(
        fine.per_final_g_j
            .bounds
            .contains(fine.per_final_g_j.attained.lo())
    );
    assert!(
        fine.per_final_g_j
            .bounds
            .contains(fine.per_final_g_j.attained.hi())
    );
    assert_eq!(
        fine.per_final_g_j.residual_gap,
        fine.per_final_g_j
            .attained
            .lo()
            .checked_sub(fine.per_final_g_j.bounds.lo())
            .unwrap()
            .max(
                fine.per_final_g_j
                    .bounds
                    .hi()
                    .checked_sub(fine.per_final_g_j.attained.hi())
                    .unwrap()
            ),
    );
    for index in 0..=256 {
        let t = Rational::new(index, 256).unwrap();
        let point = segment.evaluate(t).unwrap();
        // Independent polynomial oracle: 30(.5+.5t)(200-100t).
        let quadratic = r("1500")
            .checked_mul(t)
            .unwrap()
            .checked_mul(Rational::ONE.checked_sub(t).unwrap())
            .unwrap();
        let expected_j = r("3000").checked_add(quadratic).unwrap();
        let expected_specific = expected_j
            .checked_div(r("100").checked_sub(t).unwrap())
            .unwrap();
        assert_eq!(point.latent.total_batch_j, expected_j);
        assert_eq!(point.latent.per_final_g_j, expected_specific);
        assert!(fine.total_batch_j.bounds.contains(expected_j));
        assert!(fine.per_final_g_j.bounds.contains(expected_specific));
        let article = point.article;
        assert_eq!(
            article
                .core_mass_g
                .checked_add(article.shell_mass_g)
                .unwrap()
                .checked_add(article.matrix_mass_g)
                .unwrap(),
            article.final_mass_g,
        );
        assert_eq!(
            article
                .core_fraction
                .checked_add(article.shell_fraction)
                .unwrap()
                .checked_add(article.matrix_fraction)
                .unwrap(),
            Rational::ONE,
        );
        assert_eq!(
            article
                .final_mass_g
                .checked_add(point.inputs.escaped_co2_mass_g)
                .unwrap(),
            r("100")
        );
    }
}

#[test]
fn varying_basis_can_certify_both_extrema_without_grid_work() {
    let state = |carrier, payload, basis| MassState {
        carrier_mass: Rational::integer(carrier),
        payload_share: r(payload),
        basis_mass: Rational::integer(basis),
    };
    let large = i128::MAX / 4;
    for (start, end, expected) in [
        // Both factors increase. Adding these basis masses would overflow.
        (
            state(large, "1/2", 3 * large),
            state(2 * large, "1", 4 * large),
            range("1/6", "1/2"),
        ),
        // The factors move in opposite directions, but the middle control
        // 19/36 still lies between the attained endpoints.
        (state(1, "1", 4), state(4, "3/4", 5), range("1/4", "3/5")),
    ] {
        let segment = CoupledMassFraction::new(start, end).unwrap();
        let proof = segment.enclose(65_536).unwrap();
        assert_eq!(proof.bounds, expected);
        assert_eq!(proof.attained, expected);
        assert_eq!(proof.status, EnclosureStatus::Exact);
        assert_eq!(proof.residual_gap, Rational::ZERO);
        assert_eq!(proof.subdivisions, 1);
        assert_eq!(segment.enclose(1).unwrap(), proof);
        assert!(segment.enclose(0).is_err());
    }
}

#[test]
fn varying_basis_bounds_hold_on_the_entire_segment() {
    // Check the sign of a*t^2 + b*t + c on [0,1] independently of the
    // subdivision. Only an interior convex minimum needs a discriminant test.
    fn nonnegative(a: i128, b: i128, c: i128) -> bool {
        c >= 0 && a + b + c >= 0 && (b >= 0 || b <= -2 * a || 4 * a * c >= b * b)
    }
    fn state(m: i128, p: i128, d: i128) -> MassState {
        MassState {
            carrier_mass: Rational::integer(m),
            payload_share: Rational::new(p, 16).unwrap(),
            basis_mass: Rational::integer(d),
        }
    }

    let started = std::time::Instant::now();
    let seed = support::master_seed(55402);
    let mut rng = support::Rng::new(seed);
    const CASES: usize = 1000;
    for case in 0..CASES {
        let d = 1 + rng.below(32) as i128;
        let dd = 1 + rng.below(32) as i128;
        let m = rng.below(d as usize + 1) as i128;
        let dm = rng.below((d + dd) as usize + 1) as i128 - m;
        let p = rng.below(17) as i128;
        let dp = rng.below(17) as i128 - p;
        let start = state(m, p, d);
        let end = state(m + dm, p + dp, d + dd);
        let forward = CoupledMassFraction::new(start, end).unwrap();
        let reverse = CoupledMassFraction::new(end, start).unwrap();
        let mut previous = range("0", "1");
        for n in [1, 2, 4, 8] {
            let report = forward.enclose(n).unwrap();
            assert_eq!(
                report,
                reverse.enclose(n).unwrap(),
                "seed={seed} case={case}"
            );
            let bounds = report.bounds;
            for (limit, sign) in [(bounds.lo(), 1), (bounds.hi(), -1)] {
                // Clear the positive denominator in m(t)p(t)/[16 d(t)] - limit.
                let q = sign * limit.denominator();
                let k = sign * 16 * limit.numerator();
                assert!(
                    previous.contains(limit)
                        && nonnegative(
                            q * dm * dp,
                            q * (m * dp + p * dm) - k * dd,
                            q * m * p - k * d,
                        ),
                    "seed={seed} case={case} n={n} {start:?} {end:?} {report:?}"
                );
            }
            previous = bounds;
        }
    }
    let mut log = support::Log::new("pcm_joint_bounds.jsonl", "BD-554.01");
    log.property("varying-basis-full-segment", seed, CASES, true, started);
    log.emit();
}

#[test]
fn common_mass_scale_cancels_in_specific_capacity() {
    let (gas, card) = fixture(Rational::ONE, range("100", "200"));
    let (scaled_gas, scaled_card) = fixture(r("2.5"), range("100", "200"));
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", card).unwrap();
    let scaled_budget = PcmLatentBudget::from_foam(&scaled_gas, "pcm", scaled_card).unwrap();
    let segment = budget
        .joint_segment(
            state("0", "0.5", "200"),
            state("1", "1", "100"),
            "shared scale",
        )
        .unwrap();
    let scaled = scaled_budget
        .joint_segment(
            state("0", "0.5", "200"),
            state("2.5", "1", "100"),
            "shared scale",
        )
        .unwrap();
    let a = segment.enclosure(16).unwrap();
    let b = scaled.enclosure(16).unwrap();
    assert_eq!(a.per_final_g_j, b.per_final_g_j);
    assert_eq!(
        a.total_batch_j
            .bounds
            .checked_mul(RationalInterval::point(r("2.5")))
            .unwrap(),
        b.total_batch_j.bounds
    );
    assert_eq!(
        a.denominator_lower_bound_g.checked_mul(r("2.5")).unwrap(),
        b.denominator_lower_bound_g
    );
    assert_eq!(
        budget.composition().formulation_id(),
        scaled_budget.composition().formulation_id()
    );
}

#[test]
fn reversing_and_splitting_preserve_the_declared_support() {
    let (gas, card) = fixture(Rational::ONE, range("100", "200"));
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", card).unwrap();
    let start = state("0", "0.5", "200");
    let end = state("1", "1", "100");
    let segment = budget.joint_segment(start, end, "whole").unwrap();
    let reverse = budget.joint_segment(end, start, "reversed").unwrap();
    assert_eq!(
        segment.enclosure(16).unwrap(),
        reverse.enclosure(16).unwrap()
    );
    let midpoint = segment.evaluate(r("0.5")).unwrap().inputs;
    let whole = segment.enclosure(16).unwrap();
    for (a, b) in [(start, midpoint), (midpoint, end)] {
        let part = budget.joint_segment(a, b, "split").unwrap();
        let enclosed = part.enclosure(16).unwrap();
        assert!(
            whole
                .per_final_g_j
                .bounds
                .contains(enclosed.per_final_g_j.bounds.lo())
        );
        assert!(
            whole
                .per_final_g_j
                .bounds
                .contains(enclosed.per_final_g_j.bounds.hi())
        );
        for t in [Rational::ZERO, r("0.5"), Rational::ONE] {
            assert!(
                enclosed
                    .per_final_g_j
                    .bounds
                    .contains(part.evaluate(t).unwrap().latent.per_final_g_j)
            );
        }
    }
}

#[test]
fn invalid_support_and_unbounded_work_refuse_without_changing_the_parent() {
    let (gas, card) = fixture(Rational::ONE, range("100", "200"));
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", card).unwrap();
    let good = state("0", "0.5", "200");
    for bad in [
        state("-1", "0.5", "200"),
        state("100", "0.5", "200"),
        state("0", "0.4", "200"),
        state("0", "0.5", "201"),
    ] {
        assert!(
            budget
                .joint_segment(good, bad, "unsupported endpoint")
                .is_err()
        );
    }
    assert!(budget.joint_segment(good, good, " ").is_err());
    assert!(budget.joint_segment(good, good, "x".repeat(513)).is_err());
    let segment = budget.joint_segment(good, good, "point support").unwrap();
    assert!(segment.evaluate(r("-0.1")).is_err());
    assert!(segment.evaluate(r("1.1")).is_err());
    for n in [0, 65_537] {
        assert_eq!(
            segment.enclosure(n).unwrap_err().code,
            RefusalCode::CompositionEnclosure
        );
    }
    assert_eq!(
        budget.enclosure().unwrap().total_batch_j,
        range("1500", "6000")
    );
}

#[test]
fn zero_heat_has_zero_capacity_without_a_normalization_singularity() {
    let (gas, card) = fixture(Rational::ONE, range("0", "0"));
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", card).unwrap();
    let segment = budget
        .joint_segment(
            state("0", "0.5", "0"),
            state("1", "1", "0"),
            "zero heat control",
        )
        .unwrap();
    let result = segment.enclosure(8).unwrap();
    assert_eq!(result.total_batch_j.bounds, range("0", "0"));
    assert_eq!(result.per_final_g_j.bounds, range("0", "0"));
    assert_eq!(result.total_batch_j.status, EnclosureStatus::Exact);
    assert_eq!(result.per_final_g_j.status, EnclosureStatus::Exact);
}

#[test]
fn quadratic_certificate_covers_plan_interior_maxima_and_monotone_limits() {
    let point = |carrier: &str, share: &str| MassState {
        carrier_mass: r(carrier),
        payload_share: r(share),
        basis_mass: Rational::ONE,
    };
    for (a, b, expected) in [
        (point("0", "1"), point("1", "0"), range("0", "0.25")),
        (point("0.5", "1"), point("1", "0.5"), range("0.5", "0.5625")),
        (
            point("0.2", "0.3"),
            point("0.8", "0.9"),
            range("0.06", "0.72"),
        ),
        (point("0", "0"), point("1", "1"), range("0", "1")),
    ] {
        let enclosed = CoupledMassFraction::new(a, b).unwrap().enclose(1).unwrap();
        assert_eq!(enclosed.bounds, expected);
        assert_eq!(enclosed.attained, expected);
        assert_eq!(enclosed.status, EnclosureStatus::Exact);
        assert_eq!(enclosed.residual_gap, Rational::ZERO);
    }
    let mut vanishing = point("0", "0");
    vanishing.basis_mass = Rational::ZERO;
    let refused = CoupledMassFraction::new(point("0", "0"), vanishing).unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-DATA-COMPOSITION-ENCLOSURE");
}
