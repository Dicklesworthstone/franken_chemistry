#![forbid(unsafe_code)]

//! The original strict recipe reaches the existing foam, PCM and thermal paths.

#[allow(dead_code)]
#[path = "../examples/foam_thermal.rs"]
mod foam_thermal;

use fchem_formulation::{Rational, RecipeDecl};
use foam_thermal::foam;

const RECIPE: &str = include_str!(
    "../../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml"
);

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn command() -> Vec<String> {
    let compiled = RecipeDecl::from_toml(RECIPE).unwrap().compile().unwrap();
    let path = format!(
        "{}/../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    words(&[
        "--water-reaction",
        "exhaust-limiting-reagent",
        "--loss-model",
        "co2-only",
        "--retained-co2-fraction",
        "0",
        "0",
        "illustrative",
        "declared complete escape",
        "--whole-batch-at-foam",
        "3",
        "declared all feed at free-rise; group names are not inferred",
        "--point",
        "4",
        "0.85",
        "--bound-pu",
        "--recipe",
        &path,
        "--batch-g",
        &compiled.spec.basis_total("feed").unwrap().to_string(),
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "additional moisture explicitly zero",
        "--exclude",
        "surfactant",
        "declared no active hydrogen",
        "--exclude",
        "catalysts",
        "declared no active hydrogen",
        "--exclude",
        "mpcm",
        "declared intact conserved capsule",
    ])
}

fn remove_flag(arguments: &mut Vec<String>, name: &str, fields: usize) {
    let index = arguments.iter().position(|value| value == name).unwrap();
    arguments.drain(index..index + 1 + fields);
}

fn success(arguments: &[String]) -> String {
    let result = foam::execute(arguments);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    result.output
}

#[test]
fn strict_recipe_drives_foam_without_reentering_chemistry_or_changing_identity() {
    let compiled = RecipeDecl::from_toml(RECIPE).unwrap().compile().unwrap();
    let output = success(&command());
    for id in [
        compiled.spec.id().display(),
        compiled.route.as_ref().unwrap().id().display(),
        compiled.candidate().unwrap().id().display(),
    ] {
        assert!(output.contains(&id), "{id}");
    }
    assert!(output.contains("\"input_mode\":\"recipe-file\""));
    assert!(output.contains("\"supplied_isocyanate_mass_g\":\"1434706003860957/31374455730100\""));
    assert!(output.contains("\"quantity\":{\"lo\":\"54\",\"hi\":\"58\",\"unit\":\"mg KOH/g\"}"));
    assert!(output.contains("\"topology_verified\":false"));
    assert!(output.contains("declared all feed at free-rise; group names are not inferred"));
    assert!(output.contains("\"scope\":\"conditional arithmetic\""));
    assert!(output.contains("\"weighed\":false"));
    let final_mass = compiled
        .spec
        .basis_total("feed")
        .unwrap()
        .checked_sub(Rational::integer(4))
        .unwrap();
    assert!(output.contains(&format!("\"final_mass_g\":\"{final_mass}\"")));
    assert!(output.contains("\"core_mass_g\":\"51/4\""));
    assert!(output.contains("\"source_documents_verified\":false"));
}

#[test]
fn complete_recipe_record_survives_the_existing_thermal_consumer() {
    let compiled = RecipeDecl::from_toml(RECIPE).unwrap().compile().unwrap();
    let mut args = words(&[
        "--thermal-expect-formulation",
        &compiled.spec.id().display(),
        "--article-point",
        "4",
        "0.85",
        "--specimen",
        "synthetic declared foam batch",
        "--bulk-k",
        "0.04",
        "0.04",
        "illustrative",
        "effective bulk conductivity",
        "--bulk-rho",
        "50",
        "50",
        "illustrative",
        "effective bulk density",
        "--bulk-cp",
        "1500",
        "1500",
        "illustrative",
        "sensible heat only",
        "--bulk-temperature-domain",
        "280",
        "330",
        "--foam",
    ]);
    args.extend(command());
    let result = foam_thermal::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(
        result
            .output
            .contains("\"schema\":\"fchem.foam-thermal.v1\"")
    );
    assert!(result.output.contains("\"input_mode\":\"recipe-file\""));
    assert!(
        result
            .output
            .contains(&compiled.candidate().unwrap().id().display())
    );
    assert!(result.output.contains("\"topology_verified\":false"));
    assert!(result.output.contains("effective bulk conductivity"));
}

#[test]
fn recipe_foam_requires_explicit_mass_moisture_exclusions_and_whole_batch_scope() {
    for (flag, count) in [
        ("--batch-g", 1),
        ("--residual-water-g", 4),
        ("--exclude", 2),
        ("--whole-batch-at-foam", 2),
    ] {
        let mut args = command();
        remove_flag(&mut args, flag, count);
        let result = foam::execute(&args);
        assert_eq!(result.exit_code, 2, "missing {flag}: {}", result.output);
        assert!(result.output.contains("fchem.refusal.v1"));
        assert!(!result.output.contains("\"gas\":"));
    }
    let mut args = command();
    let index = args
        .iter()
        .position(|value| value == "--whole-batch-at-foam")
        .unwrap();
    args[index + 1] = "2".into();
    assert_eq!(foam::execute(&args).exit_code, 2);
    args[index + 1] = "3".into();
    args[index + 2] = " ".into();
    assert_eq!(foam::execute(&args).exit_code, 2);
}

#[test]
fn recipe_mode_refuses_manual_assay_overrides_and_stale_identities() {
    for extra in [
        words(&["--index", "100"]),
        words(&["--oh", "polyol_a", "1", "1", "illustrative", "override"]),
        words(&["--exclude", "polyol_a", "cannot erase declared OH"]),
    ] {
        let mut args = command();
        args.extend(extra);
        assert_eq!(foam::execute(&args).exit_code, 2);
    }
    let mut args = command();
    args.extend(words(&[
        "--expect-formulation",
        &format!("fchem:formulation:{}", "00".repeat(32)),
    ]));
    assert_eq!(foam::execute(&args).exit_code, 2);
}

fn dsc_options() -> Vec<String> {
    words(&[
        "--core-dsc",
        "J/g-core",
        "1600/9",
        "200",
        "synthetic DSC control",
        "fixture scan 1",
        &"ef".repeat(32),
        "T-QUARANTINE",
        "melting",
        "10",
        "2",
        "synthetic second heating",
        "molecule",
        "CCCCCCCCCCCCCCCCCC",
        "--joint-latent-segment",
        "4",
        "0.8",
        "200",
        "4",
        "0.9",
        "1600/9",
        "32",
        "synthetic joint support",
    ])
}

#[test]
fn original_capsule_identity_drives_dsc_and_the_correlated_latent_budget() {
    let mut args = dsc_options();
    args.extend(command());
    let output = success(&args);
    assert!(output.contains("\"joint_segment\":"));
    assert!(output.contains("\"lo\":\"2400\",\"hi\":\"7225/3\",\"unit\":\"J\""));
    assert!(output.contains("synthetic joint support"));
    assert!(output.contains("synthetic DSC control"));
    assert!(output.contains("\"source_documents_verified\":false"));
    let core = args
        .iter()
        .position(|value| value == "CCCCCCCCCCCCCCCCCC")
        .unwrap();
    args[core] = "CCCC".into();
    assert_eq!(foam::execute(&args).exit_code, 2);
}

#[test]
fn document_read_errors_and_duplicate_or_ambiguous_arguments_are_typed_refusals() {
    let mut args = command();
    let recipe = args.iter().position(|value| value == "--recipe").unwrap();
    args[recipe + 1] = "/nonexistent/fchem-recipe-\"\\\n.toml".into();
    let result = foam::execute(&args);
    assert_eq!(result.exit_code, 2);
    assert!(!result.output.contains('\n'));
    let mut args = command();
    args.extend(words(&["--exclude", "mpcm", "duplicate"]));
    assert_eq!(foam::execute(&args).exit_code, 2);
    // A flag-shaped source is a consumed value, never a second input-mode switch.
    let mut args = command();
    let exclusion = args.iter().position(|value| value == "--exclude").unwrap();
    args[exclusion + 2] = "--recipe".into();
    assert!(success(&args).contains("\"surfactant\":\"--recipe\""));
}
