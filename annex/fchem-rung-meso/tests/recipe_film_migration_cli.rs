//! A real authored PU recipe reaches finite receivers without replacing its
//! conserved inventory. Independent stoichiometric/partition oracles exercise
//! the entire path; failures must not emit a partially completed result.

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::RecipeDecl;
use fchem_rung_meso::cli::recipe_film_migration as cli;
use std::path::Path;

const RATIO: &str = include_str!("data/recipe-network-migration/illustrative-ratio.toml");
const STATE: &str = "declared nonreacting damaged state";

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn n(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}
fn add(args: &mut Vec<String>, values: &[&str]) {
    args.extend(values.iter().map(|value| (*value).to_owned()));
}
fn set(args: &mut [String], flag: &str, offset: usize, value: &str) {
    let at = args.iter().position(|item| item == flag).unwrap();
    args[at + offset] = value.to_owned();
}
fn named_set(args: &mut [String], flag: &str, id: &str, offset: usize, value: &str) {
    let at = args
        .windows(2)
        .position(|pair| pair[0] == flag && pair[1] == id)
        .unwrap();
    args[at + offset] = value.to_owned();
}

/// Independent PU-CONV-1 dose: 100 parts triol at OH#330, index100, NCO21.8%.
fn precursor_masses_kg(batch_g: &str) -> [Rational; 2] {
    let iso_parts = r("6600/11221").checked_mul(r("42017/218")).unwrap();
    let scale = r(batch_g)
        .checked_div(r("100").checked_add(iso_parts).unwrap())
        .unwrap();
    [
        r("100")
            .checked_mul(scale)
            .unwrap()
            .checked_div(r("1000"))
            .unwrap(),
        iso_parts
            .checked_mul(scale)
            .unwrap()
            .checked_div(r("1000"))
            .unwrap(),
    ]
}

fn recipe_arguments(batch_g: &str, scission: Option<&str>) -> Vec<String> {
    let mut args = Vec::new();
    add(
        &mut args,
        &[
            "--film-basis",
            "retained-batch",
            "original complete physical batch at the initial film checkpoint",
            "--inventory-source",
            "recipe-derived precursor attribution, not independent transport masses",
            "--select-nominals",
            "--conversion",
            "1",
            "1",
            "illustrative",
            "independently declared initial chemical conversion",
            "--functionality",
            "polyol",
            "3",
            "synthetic A3 functionality",
            "--functionality",
            "isocyanate",
            "3",
            "synthetic B3 functionality",
            "--diffusion-semantics",
            "fick-mutual",
            "polymer",
            "mass-per-current-volume",
        ],
    );
    if let Some(fraction) = scission {
        add(
            &mut args,
            &[
                "--scission",
                fraction,
                fraction,
                "illustrative",
                "uniform independent formed-bond deletion",
                "--scission-model",
                "uniform-independent-ab",
            ],
        );
    }
    for (slot, bin) in [("polyol", "polyol-sol"), ("isocyanate", "isocyanate-sol")] {
        add(
            &mut args,
            &[
                "--network-bin",
                slot,
                "3",
                bin,
                "0.1",
                "0.1",
                "illustrative",
                "sourced mutual diffusion in the damaged state",
                "--bin-support",
                bin,
                "290",
                "310",
                "0",
                "1",
                STATE,
                "declared diffusion domain",
                "--bin-assumption",
                bin,
                "nonreacting precursor-attribution transport pseudobin",
                "independent passive transport after the selected damage",
            ],
        );
    }
    add(&mut args, &["--bound-pu", "--recipe"]);
    args.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/recipe-network-migration/illustrative-ratio.toml")
            .to_string_lossy()
            .into_owned(),
    );
    add(
        &mut args,
        &[
            "--batch-g",
            batch_g,
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "explicitly dry initial batch",
        ],
    );
    args
}

fn geometry(args: &mut Vec<String>, time: &str) {
    add(
        args,
        &[
            "--film",
            "--area-m2",
            "1",
            "--thickness-m",
            "1",
            "--cells",
            "8",
            "--temperature-k",
            "300",
            "--state",
            STATE,
            "--geometry-source",
            "synthetic unit-volume finite film",
            "--fixed-domain",
            "1",
            "1",
            "1",
            "0",
            "explicit fixed nonswelling state",
            "--time-s",
            time,
            "--time-control",
            "0.01",
            "0.1",
            "1e-10",
            "1e-5",
            "1e-12",
            "1e-12",
            "100000",
        ],
    );
}

fn select(args: &mut Vec<String>, bin: &str, mass: Rational) {
    add(
        args,
        &[
            "--select",
            bin,
            &mass.to_string(),
            "0.1",
            "explicit exact A3+B3 realization",
            "--stable-gamma",
            bin,
            "1",
            "1",
            "illustrative",
            "positive stable-domain premise",
            "--sealed",
            bin,
            "substrate",
            "impermeable original substrate",
            "--reservoir",
            bin,
            "top",
            "external-medium",
            "1",
            "0",
            "2",
            "0.3",
            "finite same-volume cleaner receiver",
        ],
    );
}

/// In a perfect A3+B3 network after s=1/4 bond deletion, u=(1-p)/p=1/3
/// and each precursor's chemical-sol fraction is u^3=1/27.
fn damaged_command() -> Vec<String> {
    let mut args = recipe_arguments("300", Some("1/4"));
    geometry(&mut args, "100");
    for (bin, mass) in ["polyol-sol", "isocyanate-sol"]
        .into_iter()
        .zip(precursor_masses_kg("300"))
    {
        select(&mut args, bin, mass.checked_div(r("27")).unwrap());
    }
    args
}

fn refused(args: &[String], reason: &str) {
    let output = cli::execute(args);
    assert_eq!(output.exit_code, 2, "{}", output.output);
    assert_eq!(output.output.lines().count(), 1);
    assert!(
        output
            .output
            .contains(r#""schema":"fchem.refusal.v1","ok":false"#),
        "{}",
        output.output
    );
    assert!(
        output.output.contains(reason),
        "{reason}: {}",
        output.output
    );
    assert!(
        !output
            .output
            .contains(r#""schema":"fchem.recipe-film-migration.v1""#)
    );
    assert!(!output.output.contains(r#""final_cell_masses_kg""#));
    assert!(output.output.contains(r#""next_actions":["#));
}

#[test]
fn independently_dosed_scission_inventory_reaches_the_finite_receiver_equilibrium() {
    let args = damaged_command();
    let prepared = cli::prepare(&args).unwrap();
    let inventory = &prepared.inventory;
    let bound = inventory.bridge.bound();
    let original = RecipeDecl::from_toml(RATIO).unwrap().compile().unwrap();
    assert_eq!(bound.pu().formulation().id(), original.spec.id());
    assert_eq!(bound.pu().batch_mass_g(), r("300"));
    assert_eq!(inventory.bridge.inventory().film_mass_kg(), r("3/10"));
    assert_eq!(
        prepared.evolution.problem().inventory(),
        inventory.bridge.inventory()
    );
    assert_eq!(
        bound.input().conversion_a().bounds(),
        RationalInterval::point(Rational::ONE)
    );
    let scission = inventory.bridge.scission().unwrap();
    assert_eq!(
        scission.occupied_bond_probability_a(),
        RationalInterval::point(r("3/4"))
    );
    assert!(
        inventory
            .bridge
            .inventory()
            .chemical_sol_mass_kg()
            .contains(r("1/90"))
    );

    for (bin, precursor) in ["polyol-sol", "isocyanate-sol"]
        .into_iter()
        .zip(precursor_masses_kg("300"))
    {
        let expected = precursor.checked_div(r("27")).unwrap();
        let input = prepared
            .evolution
            .problem()
            .species()
            .iter()
            .find(|row| row.id() == bin)
            .unwrap();
        let exact_total = input
            .profile_masses_kg()
            .iter()
            .try_fold(Rational::ZERO, |sum, &mass| sum.checked_add(mass))
            .unwrap();
        assert_eq!(exact_total, expected);
        let row = prepared
            .evolution
            .species()
            .iter()
            .find(|row| row.id() == bin)
            .unwrap();
        let film = row.final_cell_masses_kg().iter().sum::<f64>();
        // At equilibrium, equal compartment volumes and K=2 give Mfilm=Mtotal/3.
        assert!((film - n(expected) / 3.0).abs() < 2e-8);
        assert!((row.top_mass_kg() - 2.0 * film).abs() < 6e-8);
        assert!((film + row.top_mass_kg() - n(expected)).abs() < 1e-13);
        assert_eq!(row.substrate_mass_kg(), 0.0);
        assert!(row.final_cell_masses_kg().iter().all(|mass| *mass >= 0.0));
        assert!(row.audit().max_mass_balance_relative_error() <= 1e-12);
    }
    let output = cli::report(&args, &prepared).unwrap();
    for id in [
        original.spec.id().display(),
        original.route.as_ref().unwrap().id().display(),
        original.candidate().unwrap().id().display(),
    ] {
        assert!(output.contains(&id));
    }
    assert!(output.contains(r#""schema":"fchem.recipe-network-inventory.v1""#));
    assert!(output.contains(r#""kind":"finite-partition-reservoir""#));
    assert!(output.contains(r#""equivalent_selection":"labelled-assay-nominals""#));
    assert!(output.contains("original complete physical batch at the initial film checkpoint"));
    assert!(output.contains(
        r#""model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[]"#
    ));
}

#[test]
fn an_exactly_insoluble_recipe_accepts_new_external_ingress_without_fabricated_bulk_mass() {
    let mut args = recipe_arguments("300", None);
    geometry(&mut args, "100");
    add(
        &mut args,
        &[
            "--diffusion-semantics",
            "fick-mutual",
            "polymer",
            "mass-per-current-volume",
            "--external-bin",
            "cleaner",
            "top",
            "0.1",
            "0.1",
            "illustrative",
            "external cleaner mutual D",
            "--bin-support",
            "cleaner",
            "290",
            "310",
            "0",
            "1",
            STATE,
            "external cleaner support",
            "--bin-assumption",
            "cleaner",
            "independent cleaner bin",
            "no chemical reaction or stoichiometric binding",
            "--select",
            "cleaner",
            "0",
            "0.1",
            "external source has no initial film mass",
            "--stable-gamma",
            "cleaner",
            "1",
            "1",
            "illustrative",
            "positive cleaner stability premise",
            "--sealed",
            "cleaner",
            "substrate",
            "impermeable substrate",
            "--reservoir",
            "cleaner",
            "top",
            "external-medium",
            "1",
            "0.05",
            "1",
            "0.3",
            "independently charged external bath",
        ],
    );
    let prepared = cli::prepare(&args).unwrap();
    assert_eq!(prepared.inventory.bridge.assignments().len(), 2);
    assert!(prepared.inventory.bridge.inventory().species().is_empty());
    assert_eq!(
        prepared.inventory.bridge.inventory().film_mass_kg(),
        r("0.3")
    );
    let row = &prepared.evolution.species()[0];
    assert!(row.initial_cell_masses_kg().iter().all(|mass| *mass == 0.0));
    let film = row.final_cell_masses_kg().iter().sum::<f64>();
    assert!((film - 0.025).abs() < 1e-7);
    assert!((film + row.top_mass_kg() - 0.05).abs() < 1e-13);
    assert!(row.face_net_transfers_kg()[1] < 0.0);
    let output = cli::report(&args, &prepared).unwrap();
    assert!(output.contains(r#""source_only":true"#));
    assert!(output.contains("independently charged external bath"));

    // Exact absence never releases a recipe-owned ID for an unrelated source.
    for value in &mut args {
        if value == "cleaner" {
            *value = "polyol-sol".to_owned();
        }
    }
    refused(&args, "reserved by the original recipe");
}

#[test]
fn recipe_supports_and_sources_cannot_be_overridden_in_the_finite_section() {
    for extra in [
        vec!["--film-mass-kg", "0.3"],
        vec!["--chemical-sol-mass-kg", "0", "0"],
        vec!["--inventory-source", "replace the recipe source"],
        vec![
            "--bin",
            "invented",
            "additive",
            "0",
            "0.01",
            "0.1",
            "0.1",
            "illustrative",
            "invented property",
        ],
    ] {
        let mut args = damaged_command();
        add(&mut args, &extra);
        refused(&args, "cannot be overridden");
    }
    let mut args = damaged_command();
    add(
        &mut args,
        &[
            "--bin-support",
            "polyol-sol",
            "1",
            "1000",
            "0",
            "100000",
            STATE,
            "silently broaden recipe support",
        ],
    );
    refused(&args, "cannot be replaced");

    let mut args = damaged_command();
    named_set(&mut args, "--select", "polyol-sol", 2, "1");
    refused(
        &args,
        "cannot start with 1 kg in the film: the inventory leaves it",
    );
    let mut args = damaged_command();
    named_set(&mut args, "--select", "polyol-sol", 3, "0.2");
    refused(&args, "diffusivity");
    let mut args = damaged_command();
    named_set(&mut args, "--stable-gamma", "polyol-sol", 2, "0");
    refused(&args, "FCHEM-RUNG-SPINODAL-UNREGULARIZED");
}

#[test]
fn incomplete_or_unknown_selected_bins_refuse_without_partial_results() {
    let mut missing = damaged_command();
    let at = missing
        .windows(2)
        .position(|pair| pair[0] == "--select" && pair[1] == "polyol-sol")
        .unwrap();
    missing.drain(at..at + 5);
    refused(&missing, "--select");
    let mut invented = damaged_command();
    add(
        &mut invented,
        &["--select", "invented", "0", "0.1", "invented selected bin"],
    );
    refused(&invented, "unknown bin");
    let mut state = damaged_command();
    set(&mut state, "--state", 1, "a different damaged material");
    refused(&state, "state");
    let mut truncated = recipe_arguments("300", Some("1/4"));
    add(&mut truncated, &["--film"]);
    refused(&truncated, "finite-film declarations");
    let without_transport = recipe_arguments("300", Some("1/4"));
    refused(&without_transport, "--film");
}

#[test]
fn delimiter_like_source_text_is_consumed_as_a_value() {
    let base = damaged_command();
    let mut args = base.clone();
    set(&mut args, "--inventory-source", 1, "--film");
    set(&mut args, "--conversion", 4, "--film");
    set(&mut args, "--residual-water-g", 4, "--film");
    set(&mut args, "--geometry-source", 1, "--film");
    let expected = cli::prepare(&base).unwrap();
    let actual = cli::prepare(&args).unwrap();
    assert_eq!(actual.inventory.bridge.inventory().source(), "--film");
    for (left, right) in actual
        .evolution
        .species()
        .iter()
        .zip(expected.evolution.species())
    {
        assert_eq!(left.final_cell_masses_kg(), right.final_cell_masses_kg());
        assert_eq!(left.top_mass_kg(), right.top_mass_kg());
    }
    let output = cli::report(&args, &actual).unwrap();
    assert!(output.contains(r#""source":"--film""#));
}

#[test]
fn numerical_work_limits_are_not_reset_by_recipe_preparation() {
    let mut args = damaged_command();
    set(&mut args, "--time-control", 7, "1");
    refused(&args, "budget");
}

#[test]
fn help_has_both_workflow_sections_and_typed_refusal_uses_exit_two() {
    let output = cli::execute(&["--help".to_owned()]);
    assert_eq!(output.exit_code, 0);
    assert!(
        output
            .output
            .contains(r#""schema":"fchem.recipe-film-migration.help.v1""#)
    );
    assert!(output.output.contains("--film"));
    assert!(output.output.contains("cannot be reauthored"));
    let output = cli::execute(&[]);
    assert_eq!(output.exit_code, 2);
}
