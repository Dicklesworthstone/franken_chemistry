#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/j0_network_migration.rs"]
mod cli;

use fchem_elements::Rational;
use fchem_formulation::RecipeDecl;

const RECIPE: &str =
    include_str!("../../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn original_recipe_identity_and_each_precursor_are_retained_through_transport() {
    let expected = RecipeDecl::from_toml(RECIPE).unwrap().compile().unwrap();
    let prepared = cli::prepare(&[]).unwrap();
    assert_eq!(prepared.original_formulation_id, expected.spec.id());
    assert_eq!(prepared.recipe.compiled().spec.id(), expected.spec.id());
    assert_eq!(
        prepared.bridge.bound().pu().formulation().id(),
        expected.spec.id()
    );
    assert_eq!(prepared.bridge.inventory(), prepared.result.inventory());
    assert_eq!(prepared.recipe.compiled().route, expected.route);
    assert_eq!(
        prepared.bridge.assignments().len(),
        prepared.bridge.solution().species_sol().len()
    );
    assert!(
        prepared
            .bridge
            .assignments()
            .contains_key("participating-water")
    );
    for (name, assignment) in prepared.bridge.assignments() {
        assert!(assignment.fragment_assumption().contains(name));
        assert!(
            prepared
                .result
                .species()
                .iter()
                .any(|row| row.id() == assignment.bin_id())
        );
    }
    assert_eq!(
        prepared.bridge.inventory().film_mass_kg(),
        prepared
            .recipe
            .batch_mass_g()
            .checked_div(Rational::integer(1000))
            .unwrap()
    );
    let output = cli::execute(&[]);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert_eq!(output.output.lines().count(), 1);
    for retained in [
        r#""schema":"fchem.j0-network-migration.v1""#,
        r#""model_status":"Estimated""#,
        r#""admitted":false"#,
        r#""route_executed":false"#,
        "illustrative-2k-pu-a.toml",
        "ILLUSTRATIVE-ESTER-DIOL",
        "assumed-mobile-participating-water",
        "outer relaxation",
        "source_documents_verified",
    ] {
        assert!(
            output.output.contains(retained),
            "{retained}: {}",
            output.output
        );
    }
}

#[test]
fn explicit_command_scaling_preserves_composition_and_intensive_accumulation() {
    let one = cli::prepare(&[]).unwrap();
    let two = cli::prepare(&words(&["--batch-scale", "2"])).unwrap();
    assert_eq!(one.original_formulation_id, two.original_formulation_id);
    // FormulationId hashes slots and normalized commanded simplices; absolute
    // amounts and batch size are deliberately excluded by its canonical codec.
    assert_eq!(
        one.recipe.compiled().spec.id(),
        two.recipe.compiled().spec.id()
    );
    assert_eq!(
        two.recipe.batch_mass_g(),
        one.recipe
            .batch_mass_g()
            .checked_mul(Rational::integer(2))
            .unwrap()
    );
    assert_eq!(
        two.recipe.bound().supplied_isocyanate_mass_g(),
        one.recipe
            .bound()
            .supplied_isocyanate_mass_g()
            .checked_mul(Rational::integer(2))
            .unwrap()
    );
    assert_eq!(
        two.recipe.compiled().spec.derived()["feed"].fractions(),
        one.recipe.compiled().spec.derived()["feed"].fractions()
    );
    assert_eq!(
        two.bridge.solution().total_mass_g(),
        one.bridge
            .solution()
            .total_mass_g()
            .checked_mul(Rational::integer(2))
            .unwrap()
    );
    assert_eq!(two.result.experiment().area_m2(), Rational::integer(2));
    assert_eq!(
        one.result.experiment().thickness_m(),
        two.result.experiment().thickness_m()
    );
    for (name, amount) in one.bridge.bound().selected_equivalents() {
        assert_eq!(
            two.bridge.bound().selected_equivalents()[name],
            amount.checked_mul(Rational::integer(2)).unwrap()
        );
    }
    let a = one.result.accumulation_kg_m2();
    let b = two.result.accumulation_kg_m2();
    assert!(a.lo() <= b.hi() && b.lo() <= a.hi(), "{a:?}, {b:?}");
    let first = one.result.transferred_mass_kg();
    let second = two.result.transferred_mass_kg();
    assert!(second.lo() <= 2.0 * first.hi() && second.hi() >= 2.0 * first.lo());
    let output = cli::execute(&words(&["--batch-scale", "2"]));
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(
        output
            .output
            .contains(&two.recipe.compiled().spec.id().display())
    );
    assert!(
        output
            .output
            .contains(&one.original_formulation_id.display())
    );
}

#[test]
fn time_is_consumed_by_the_model_and_zero_time_stays_zero() {
    let baseline = cli::prepare(&[]).unwrap();
    let longer = cli::prepare(&words(&["--time", "4000"])).unwrap();
    let a = baseline.result.accumulation_kg_m2();
    let b = longer.result.accumulation_kg_m2();
    let ratio = (b.lo() / a.hi(), b.hi() / a.lo());
    assert!(ratio.0 <= 2.0 && ratio.1 >= 2.0, "{ratio:?}");
    // The uncertain sol remains a range. The corresponding extrema, rather
    // than an arbitrary ratio of independently sampled endpoints, scale by 2.
    assert!((b.lo() - 2.0 * a.lo()).abs() <= 2.0 * a.hi() * 1e-10);
    assert!((b.hi() - 2.0 * a.hi()).abs() <= 2.0 * a.hi() * 1e-10);
    let zero = cli::prepare(&words(&["--time", "0"])).unwrap();
    assert_eq!(zero.result.accumulation_kg_m2().lo(), 0.0);
    assert_eq!(zero.result.accumulation_kg_m2().hi(), 0.0);
    assert_eq!(
        baseline.recipe.compiled().spec.id(),
        longer.recipe.compiled().spec.id()
    );
}

#[test]
fn malformed_inputs_and_unsupported_model_times_refuse_with_bounded_help() {
    for arguments in [
        words(&["--time"]),
        words(&["--time", "-1"]),
        words(&["--time", "10000000000"]),
        words(&["--time", "1", "--time", "2"]),
        words(&["--batch-scale", "0"]),
        words(&["--batch-scale", "-1"]),
        words(&["--recipe", "invented.toml"]),
    ] {
        let output = cli::execute(&arguments);
        assert_eq!(output.exit_code, 2, "{arguments:?}: {}", output.output);
        assert_eq!(output.output.lines().count(), 1);
        assert!(output.output.contains(r#""schema":"fchem.refusal.v1""#));
        assert!(output.output.contains(r#""next_actions":["#));
    }
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert_eq!(help.output.lines().count(), 1);
    assert!(help.output.contains("--time"));
    assert!(help.output.contains("--batch-scale"));
    assert!(help.output.contains("fixed illustrative coating recipe"));
}
