#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/j0_network_migration.rs"]
mod cli;

use fchem_elements::Rational;
use fchem_elements::enclosure::interval_enclosure;
use fchem_formulation::RecipeDecl;
use fchem_rung_meso::migration::SinkModel;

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

#[test]
fn finite_slab_runs_through_depletion_without_changing_the_recipe_or_input_authority() {
    let baseline = cli::prepare(&[]).unwrap();
    let arguments = words(&["--model", "finite-slab", "--time", "10000000000"]);
    let late = cli::prepare(&arguments).unwrap();
    assert_eq!(late.result.experiment().model(), SinkModel::FiniteSlab);
    assert!(late.result.experiment().max_fourier_number().is_none());
    assert_eq!(late.result.time_s(), Rational::integer(10_000_000_000));
    assert_eq!(
        late.original_formulation_id,
        baseline.original_formulation_id
    );
    assert_eq!(
        late.recipe.compiled().spec.id(),
        baseline.recipe.compiled().spec.id()
    );
    assert_eq!(late.original_recipe_report, baseline.original_recipe_report);
    assert_eq!(
        late.recipe.compiled().route,
        baseline.recipe.compiled().route
    );
    assert_eq!(late.recipe.batch_mass_g(), baseline.recipe.batch_mass_g());
    assert_eq!(late.bridge.inventory(), baseline.bridge.inventory());
    assert_eq!(late.bridge.inventory(), late.result.inventory());
    assert_eq!(
        late.bridge.bound().selected_equivalents(),
        baseline.bridge.bound().selected_equivalents()
    );
    assert!(
        late.bridge
            .assignments()
            .contains_key("participating-water")
    );
    assert!(late.result.is_underidentified());
    assert!(!late.result.admitted());
    assert!(
        late.result.bulk_mass_kg().hi() > 0.0,
        "the retained tail must not be clipped away"
    );

    for row in late.result.species() {
        let initial = interval_enclosure(row.initial_mass_kg());
        let total = row.transferred_mass_kg() + row.bulk_mass_kg();
        assert!(
            total.lo() <= initial.lo() && total.hi() >= initial.hi(),
            "{}: {total:?}, {initial:?}",
            row.id()
        );
        assert!(row.fraction_transferred().lo() >= 0.0 && row.fraction_transferred().hi() <= 1.0);
        assert!(row.transferred_mass_kg().hi() <= initial.hi() * (1.0 + 8.0 * f64::EPSILON));
        let bin = late
            .result
            .inventory()
            .species()
            .iter()
            .find(|bin| bin.id() == row.id())
            .unwrap();
        let before = baseline
            .result
            .inventory()
            .species()
            .iter()
            .find(|bin| bin.id() == row.id())
            .unwrap();
        assert_eq!(bin.diffusion().d_m2_s(), before.diffusion().d_m2_s());
        assert_eq!(bin.bin_assumption(), before.bin_assumption());
        assert_eq!(bin.nonreacting_source(), before.nonreacting_source());
    }
    let total = late.result.transferred_mass_kg() + late.result.bulk_mass_kg();
    let source = interval_enclosure(late.bridge.inventory().chemical_sol_mass_kg());
    assert!(
        total.lo() <= source.lo() && total.hi() >= source.hi(),
        "{total:?}, {source:?}"
    );

    let output = cli::execute(&arguments);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert_eq!(output.output.lines().count(), 1);
    for retained in [
        r#""model":"finite-slab""#,
        r#""early_time_premise":null"#,
        r#""finite_slab_tail_enclosed":true"#,
        r#""model_status":"Estimated""#,
        r#""admitted":false"#,
        r#""grants":[]"#,
        r#""route_executed":false"#,
        r#""product_prediction":false"#,
        r#""tack_verdict":false"#,
        "ILLUSTRATIVE-ESTER-DIOL",
        "participating-water",
        "outer relaxation",
        "no evaporation, gas loss or drying",
        "empirical model discrepancy remains unassessed",
    ] {
        assert!(
            output.output.contains(retained),
            "{retained}: {}",
            output.output
        );
    }
}

#[test]
fn finite_slab_is_explicit_and_the_old_early_time_default_keeps_its_limit() {
    let default = cli::prepare(&[]).unwrap();
    let explicit = cli::prepare(&words(&["--model", "early-time"])).unwrap();
    assert_eq!(default.result, explicit.result);
    assert!(matches!(
        default.result.experiment().model(),
        SinkModel::EarlyTime { .. }
    ));
    for arguments in [
        words(&["--time", "10000000000"]),
        words(&["--model", "early-time", "--time", "10000000000"]),
    ] {
        let output = cli::execute(&arguments);
        assert_eq!(output.exit_code, 2, "{}", output.output);
        assert!(output.output.contains("Fourier cutoff"));
    }
    let zero = cli::prepare(&words(&["--model", "finite-slab", "--time", "0"])).unwrap();
    assert_eq!(zero.result.transferred_mass_kg().lo(), 0.0);
    assert_eq!(zero.result.transferred_mass_kg().hi(), 0.0);
    let source = interval_enclosure(zero.bridge.inventory().chemical_sol_mass_kg());
    assert!(zero.result.bulk_mass_kg().lo() <= source.lo());
    assert!(zero.result.bulk_mass_kg().hi() >= source.hi());
}

#[test]
fn model_flags_never_silently_fall_back_or_override_one_another() {
    for arguments in [
        words(&["--model"]),
        words(&["--model", "invented"]),
        words(&["--model", "finite-slab", "--model", "finite-slab"]),
        words(&["--model", "early-time", "--model", "finite-slab"]),
        words(&["--model", "finite-slab", "--max-fourier-number", "0.01"]),
    ] {
        let output = cli::execute(&arguments);
        assert_eq!(output.exit_code, 2, "{arguments:?}: {}", output.output);
        assert_eq!(output.output.lines().count(), 1);
        assert!(output.output.contains(r#""schema":"fchem.refusal.v1""#));
        assert!(output.output.contains(r#""next_actions":["#));
    }
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("early-time|finite-slab"));
}
