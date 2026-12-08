use std::collections::BTreeMap;

use fchem_formulation::basis::weighed::{BalanceCalibration, WeighedFeed, WeighingRecord};
use fchem_formulation::{BasisDecl, FormulationCode, FormulationId, FormulationSpec, Rational,
    RationalInterval, RecipeDecl};

fn q(text: &str) -> Rational {
    text.parse().unwrap()
}

fn interval(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn recipe(basis: BasisDecl, a: &str, b: &str) -> FormulationSpec {
    let fixture = include_str!("data/recipes/illustrative-2k-pu-a.toml");
    let compiled = RecipeDecl::from_toml(fixture).unwrap().compile().unwrap();
    let slots = ["solvent", "catalyst"].into_iter()
        .map(|key| (key.to_owned(), compiled.spec.slots()[key].clone())).collect();
    let amounts = BTreeMap::from([("solvent".into(), q(a)), ("catalyst".into(), q(b))]);
    FormulationSpec::from_amounts(slots, amounts, basis).unwrap()
}

fn record(recipe: &FormulationSpec) -> WeighingRecord {
    WeighingRecord {
        formulation: recipe.id(),
        source: "illustrative weighing event A".into(),
        calibration: BalanceCalibration {
            source: "illustrative balance calibration B".into(),
            scale: interval("1", "2"),
            offset_g: interval("0", "1"),
        },
        programmed_total_g: q("10"),
        indicated_g: BTreeMap::from([
            ("solvent".into(), interval("2", "3")),
            ("catalyst".into(), interval("6", "8")),
        ]),
    }
}

#[test]
fn shared_calibration_returns_sharp_bounds_and_feasible_joint_points() {
    let recipe = recipe(BasisDecl::MassGrams, "3", "7");
    let feed = WeighedFeed::bind(&recipe, record(&recipe)).unwrap();
    let bounds = feed.fraction_bounds().unwrap();
    assert_eq!(feed.total_g(), interval("8", "24"));
    assert_eq!(bounds["solvent"], interval("1/5", "4/11"));
    assert_eq!(bounds["catalyst"], interval("7/11", "4/5"));
    assert_eq!(feed.programmed_g(), recipe.amounts());

    // Direct normalization at 11^4 interior and boundary realizations.
    for i in 0..=10 {
        for j in 0..=10 {
            let a = Rational::new(20 + i, 10).unwrap();
            let b = Rational::new(60 + 2*j, 10).unwrap();
            let readings = BTreeMap::from([("solvent".into(), a), ("catalyst".into(), b)]);
            for k in 0..=10 {
                for l in 0..=10 {
                    let scale = Rational::new(10+k, 10).unwrap();
                    let offset = Rational::new(l, 10).unwrap();
                    let point = feed.evaluate(&readings, scale, offset).unwrap();
                    let total = a.checked_add(b).unwrap().checked_mul(scale).unwrap()
                        .checked_add(offset.checked_mul(q("2")).unwrap()).unwrap();
                    let expected_a = a.checked_mul(scale).unwrap().checked_add(offset).unwrap();
                    assert_eq!(point.mass_g["solvent"], expected_a);
                    assert_eq!(point.fractions["solvent"], expected_a.checked_div(total).unwrap());
                    assert_eq!(total, point.total_g);
                    assert_eq!(point.fractions["solvent"].checked_add(point.fractions["catalyst"]).unwrap(), Rational::ONE);
                    for (slot, fraction) in &point.fractions {
                        assert!(bounds[slot].contains(*fraction));
                    }
                }
            }
        }
    }
}

#[test]
fn relative_commands_are_scaled_separately_and_a_common_scale_cancels() {
    let recipe = recipe(BasisDecl::MassFraction, "1/4", "3/4");
    let mut input = record(&recipe);
    input.programmed_total_g = q("12");
    input.calibration.offset_g = interval("0", "0");
    input.indicated_g.insert("solvent".into(), interval("2", "2"));
    input.indicated_g.insert("catalyst".into(), interval("8", "8"));
    let feed = WeighedFeed::bind(&recipe, input).unwrap();
    assert_eq!(feed.programmed_g()["solvent"], q("3"));
    assert_eq!(feed.total_g(), interval("10", "20"));
    assert_eq!(feed.fraction_bounds().unwrap()["solvent"], interval("1/5", "1/5"));
    assert_eq!(recipe.amounts()["solvent"], q("1/4"));
}

#[test]
fn mismatched_records_and_nonphysical_supports_refuse() {
    let recipe = recipe(BasisDecl::MassGrams, "3", "7");
    let refuses = |input| assert_eq!(
        WeighedFeed::bind(&recipe, input).unwrap_err().code, FormulationCode::CompositionEnclosure
    );
    let mut input = record(&recipe);
    input.formulation = FormulationId::from_full_bytes([0; 32]);
    refuses(input);
    let mut input = record(&recipe);
    input.indicated_g.remove("catalyst");
    refuses(input);
    let mut input = record(&recipe);
    input.calibration.offset_g = interval("-3", "1");
    refuses(input);
    let mut input = record(&recipe);
    input.indicated_g.values_mut().for_each(|r| *r = interval("0", "1"));
    refuses(input);
    let mut input = record(&recipe);
    input.calibration.scale = interval("0", "1");
    refuses(input);
    let mut input = record(&recipe);
    input.programmed_total_g = q("9");
    refuses(input);
}

#[test]
fn proportional_gram_commands_cannot_share_a_weighing_record() {
    let small = recipe(BasisDecl::MassGrams, "3", "7");
    let large = recipe(BasisDecl::MassGrams, "30", "70");
    assert_eq!(small.id(), large.id());
    assert!(WeighedFeed::bind(&small, record(&small)).is_ok());
    assert!(WeighedFeed::bind(&large, record(&small)).is_err());
}
