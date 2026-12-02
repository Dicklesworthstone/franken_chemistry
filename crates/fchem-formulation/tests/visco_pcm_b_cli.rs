#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/visco_pcm_b.rs"]
mod cli;

use cli::fixture::{FoamSettings, Specifications, words};
use fchem_elements::{Rational, RationalInterval};

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}

#[test]
fn preserves_exact_commanded_recipe_and_closes_selected_article_mass() {
    let fixture = cli::fixture::build().unwrap();
    assert_eq!(
        fixture.recipe.amounts()["pmdi"],
        r("1434706003860957/31374455730100")
    );
    assert_eq!(fixture.batch_mass_g, r("5155716453450817/31374455730100"));
    assert_eq!(
        fixture.recipe.amounts()["polyol_a"]
            .checked_add(fixture.recipe.amounts()["polyol_b"])
            .unwrap(),
        r("100")
    );
    assert_eq!(
        fixture
            .route
            .whole_batch_foam_step(&fixture.recipe)
            .unwrap()
            .1,
        "feed"
    );
    let settings = cli::parse(&words(&["--point", "4", "0.85"])).unwrap();
    let compiled = fixture.compile(&settings).unwrap();
    assert_eq!(
        compiled.composition.formulation_id(),
        fixture.recipe.id().unwrap()
    );
    assert_eq!(compiled.composition.feed_mass_g(), fixture.batch_mass_g);
    let article = compiled.composition.evaluate(r("4"), r("0.85")).unwrap();
    assert_eq!(article.core_mass_g, r("51/4"));
    assert_eq!(article.shell_mass_g, r("9/4"));
    assert_eq!(
        article.final_mass_g.checked_add(r("4")).unwrap(),
        fixture.batch_mass_g
    );
    assert_eq!(
        article
            .core_fraction
            .checked_add(article.shell_fraction)
            .unwrap()
            .checked_add(article.matrix_fraction)
            .unwrap(),
        Rational::ONE
    );
    let output = cli::execute(&words(&["--point", "4", "0.85"]));
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert_eq!(output.output, compiled.output);
}

#[test]
fn ranged_specs_keep_the_nominal_command_and_full_retention_closes_feed_mass() {
    let fixture = cli::fixture::build().unwrap();
    let nominal = fixture.compile(&FoamSettings::default()).unwrap();
    let ranged = fixture
        .compile(&FoamSettings {
            specs: Specifications::Ranged,
            ..FoamSettings::default()
        })
        .unwrap();
    assert_eq!(
        nominal.composition.formulation_id(),
        ranged.composition.formulation_id()
    );
    assert_eq!(
        nominal.composition.feed_mass_g(),
        ranged.composition.feed_mass_g()
    );
    assert_ne!(
        nominal.output, ranged.output,
        "source declarations must retain the wider specifications"
    );
    let retained = fixture
        .compile(&FoamSettings {
            specs: Specifications::Ranged,
            retained_co2: RationalInterval::point(Rational::ONE),
            point: Some((Rational::ZERO, r("0.85"))),
        })
        .unwrap();
    assert_eq!(
        retained.composition.escaped_co2_mass_g(),
        RationalInterval::point(Rational::ZERO)
    );
    assert_eq!(
        retained
            .composition
            .evaluate(Rational::ZERO, r("0.85"))
            .unwrap()
            .final_mass_g,
        fixture.batch_mass_g
    );
}

#[test]
fn exact_fraction_intervals_are_preserved_and_unsupported_points_refuse() {
    let args = words(&["--retained-co2", "1/4", "3/4"]);
    let settings = cli::parse(&args).unwrap();
    assert_eq!(
        settings.retained_co2,
        RationalInterval::new(r("1/4"), r("3/4")).unwrap()
    );
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    for values in [
        vec!["--retained-co2", "1", "--point", "4", "0.85"],
        vec!["--point", "4", "0.95"],
        vec!["--retained-co2", "-1/10"],
        vec!["--retained-co2", "11/10"],
    ] {
        let result = cli::execute(&words(&values));
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains(r#""ok":false"#));
        assert!(!result.output.contains(r#""ok":true"#));
    }
}

#[test]
fn invalid_wrapper_options_return_one_typed_refusal_and_help_is_json() {
    for values in [
        vec!["--specs", "unknown"],
        vec!["--specs", "nominal", "--specs", "ranged"],
        vec!["--retained-co2"],
        vec!["--retained-co2", "0", "1/2", "1"],
        vec!["--retained-co2", "3/4", "1/4"],
        vec!["--point", "4"],
        vec!["--unknown"],
    ] {
        let result = cli::execute(&words(&values));
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains("FCHEM-"));
        assert!(!result.output.contains('\n'));
    }
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.visco-pcm-b.help.v1"));
    assert!(!help.output.contains('\n'));
}
