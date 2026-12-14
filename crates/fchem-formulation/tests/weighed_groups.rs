//! ADR-090, INV-DATA-90. Compare each group with entire simultaneous
//! weighings, independently of the affine transformation used in production.

use fchem_formulation::basis::weighed::ExpressionClassCertificate;
use fchem_formulation::recipe::weighed::WeighedBatchInput;
use fchem_formulation::{
    EnclosureMethod, EnclosureStatus, FormulationCode, Rational, RationalInterval, RecipeDecl,
};
use std::collections::BTreeSet;

fn batch() -> WeighedBatchInput {
    let recipe =
        RecipeDecl::from_toml(include_str!("data/recipes/illustrative-2k-pu-a.toml")).unwrap();
    WeighedBatchInput::from_toml(
        &recipe,
        include_str!("data/weighings/illustrative-2k-pu-a.toml"),
    )
    .unwrap()
}

#[test]
fn all_63_groups_have_attained_extrema_over_64_shared_balance_corners() {
    let input = batch();
    let feed = input.feed;
    let map = feed.normalization().unwrap();
    let (ExpressionClassCertificate::AffineOverPositiveAffine { offset_over_scale }, proof) =
        map.certificate();
    assert_eq!(offset_over_scale.lo(), Rational::new(-1, 99).unwrap());
    assert_eq!(offset_over_scale.hi(), Rational::new(1, 99).unwrap());
    let slots = [
        "polyester_diol",
        "triol",
        "solvent",
        "hdi_trimer",
        "catalyst",
        "water",
    ];
    let mut min_denominator = None;
    let mut corners = Vec::new();
    for mask in 0..64 {
        let choose = |bit: usize, lo: i128, hi: i128| if mask & (1 << bit) == 0 { lo } else { hi };
        let readings = [
            choose(0, 6990, 7010),
            choose(1, 990, 1010),
            choose(2, 3990, 4010),
            choose(3, 4140, 4160),
            5,
            6,
        ];
        let scale = choose(4, 99, 101);
        let offset = choose(5, -100, 100);
        // Correct each individual mass in 0.0001 g, then add.
        let masses = readings.map(|r| scale * r + offset);
        let total = masses.iter().sum::<i128>();
        let denominator = Rational::new(total, 100 * scale).unwrap();
        min_denominator = Some(min_denominator.unwrap_or(denominator).min(denominator));
        corners.push((masses, total));
    }
    assert_eq!(min_denominator, Some(proof.minimum()));
    let projections = feed.fraction_bounds().unwrap();
    for mask in 1..64 {
        let member = |i: usize| mask & (1 << i) != 0;
        let names = slots
            .iter()
            .enumerate()
            .filter(|(i, _)| member(*i))
            .map(|(_, s)| s.to_string())
            .collect();
        let receipt = map.project(&names).unwrap();
        let fractions: Vec<_> = corners
            .iter()
            .map(|(masses, total)| {
                let numerator = masses
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| member(*i))
                    .map(|(_, m)| m)
                    .sum();
                Rational::new(numerator, *total).unwrap()
            })
            .collect();
        let expected = RationalInterval::new(
            *fractions.iter().min().unwrap(),
            *fractions.iter().max().unwrap(),
        )
        .unwrap();
        assert_eq!(receipt.bounds, expected, "{names:?}");
        assert_eq!(receipt.attained, expected);
        assert_eq!(receipt.status, EnclosureStatus::Exact);
        assert_eq!(receipt.method, EnclosureMethod::LinearFractionalEndpoints);
        assert_eq!(receipt.denominator_lower_bound, proof.minimum());
        assert_eq!(receipt.residual_gap, Rational::ZERO);
        if names.len() == 1 {
            assert_eq!(projections[names.first().unwrap()], expected);
        }
    }
    assert_eq!(feed.record().formulation, input.compiled.id());
}

#[test]
fn a_group_is_never_the_sum_of_unrelated_upper_bounds() {
    let input = batch();
    let feed = input.feed;
    let map = feed.normalization().unwrap();
    for names in [
        BTreeSet::new(),
        BTreeSet::from(["triol".into(), "extra".into()]),
    ] {
        assert_eq!(
            map.project(&names).unwrap_err().code,
            FormulationCode::CompositionEnclosure
        );
    }
    let slots = feed.fraction_bounds().unwrap();
    let whole = map.project(&slots.keys().cloned().collect()).unwrap();
    assert_eq!(whole.bounds, RationalInterval::point(Rational::ONE));
    let a = input.compiled.basis("package-A").unwrap().fractions();
    let group = map.project(&a.keys().cloned().collect()).unwrap();
    let sum = a.keys().fold(Rational::ZERO, |acc, name| {
        acc.checked_add(slots[name].hi()).unwrap()
    });
    assert!(sum > group.bounds.hi());
}
