//! Strict recipe files feed the network command without rewriting their cards,
//! physical slot accounts, candidate identity, or process route. All fixtures
//! and model premises remain illustrative and unadmitted.

#[allow(dead_code)]
#[path = "../examples/network.rs"]
mod cli;

use std::path::Path;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::RecipeDecl;

const COATING: &str =
    include_str!("../../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");
const FOAM: &str = include_str!(
    "../../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml"
);

// Independent reductions of the plan's PU-CONV-1 arithmetic, including water.
const DIOL_EQ: &str = "32/229"; // 70 * 112 / 56105
const TRIOL_EQ: &str = "660/11221"; // 10 * 330 / 56105
const NCO_EQ: &str = "2074197/9626015"; // 1.05 * (DIOL_EQ + TRIOL_EQ + .06/9.0075)
const ISO_MASS: &str = "87151535349/2098471270"; // NCO_EQ * 4201.7 / 21.8
const BATCH_MASS: &str = "3391989195887/20984712700"; // 120.11 + ISO_MASS

fn r(value: &str) -> R {
    value.parse().unwrap()
}

fn interval(lo: &str, hi: &str) -> I {
    I::new(r(lo), r(hi)).unwrap()
}

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn coating_path() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml")
        .to_str()
        .unwrap()
        .to_owned()
}

fn binding_tail() -> Vec<String> {
    let mut args = words(&["--recipe"]);
    args.push(coating_path());
    args.extend(words(&[
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "explicit zero additional moisture beyond the commanded water",
        "--exclude",
        "solvent",
        "illustrative solvent has no participating PU sites",
        "--exclude",
        "catalyst",
        "illustrative catalyst has no participating PU sites",
    ]));
    args
}

fn command() -> Vec<String> {
    let mut args = words(&[
        "--conversion",
        "0.95",
        "1",
        "illustrative",
        "declared coating conversion support",
        "--functionality",
        "polyester_diol",
        "2",
        "illustrative diol functionality",
        "--functionality",
        "triol",
        "3",
        "illustrative triol functionality",
        "--functionality",
        "hdi_trimer",
        "3",
        "illustrative HDI-trimer functionality",
        "--select-equivalents",
        "polyester_diol",
        DIOL_EQ,
        "--select-equivalents",
        "triol",
        TRIOL_EQ,
        "--select-equivalents",
        "hdi_trimer",
        NCO_EQ,
        "--water-network",
        "bifunctional-linker",
        "--bound-pu",
    ]);
    args.extend(binding_tail());
    args
}

fn prepend(options: &[&str], mut args: Vec<String>) -> Vec<String> {
    let mut prefixed = words(options);
    prefixed.append(&mut args);
    prefixed
}

fn success(args: &[String]) -> String {
    let result = cli::execute(args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(!result.output.contains('\n'));
    assert!(
        result
            .output
            .contains(r#""schema":"fchem.network.v1","ok":true"#)
    );
    assert!(
        result
            .output
            .contains(r#""model_status":"Estimated","grants":[]"#)
    );
    result.output
}

fn refused(args: &[String], reason: &str) -> String {
    let result = cli::execute(args);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert!(!result.output.contains('\n'));
    assert!(
        result
            .output
            .contains(r#""schema":"fchem.refusal.v1","ok":false"#)
    );
    assert!(result.output.contains(r#""code":"FCHEM-"#));
    assert!(
        result.output.contains(reason),
        "{reason:?}: {}",
        result.output
    );
    assert!(result.output.contains(r#""next_actions":["#));
    assert!(!result.output.contains(r#""next_actions":[]"#));
    assert!(!result.output.contains(r#""network":{"regime"#));
    result.output
}

fn remove_slot_option(args: &mut Vec<String>, flag: &str, slot: &str) {
    let index = args
        .windows(2)
        .position(|row| row[0] == flag && row[1] == slot)
        .unwrap();
    args.drain(index..index + 3);
}

#[test]
fn coating_file_keeps_original_candidate_route_and_exact_assay_supports() {
    let original = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    let input = cli::bound_pu::compile_input(&binding_tail()).unwrap();
    assert_eq!(input.bound.formulation(), &original.spec);
    assert_eq!(input.bound.batch_mass_g(), r(BATCH_MASS));
    assert_eq!(input.bound.slot_masses_g(), original.spec.amounts());
    assert_eq!(input.bound.supplied_isocyanate_mass_g(), r(ISO_MASS));
    match &input.route {
        cli::bound_pu::InputRoute::Recipe(route) => assert_eq!(route, &original.route),
        _ => panic!("a file's typed process route must not become a manual transcript"),
    }

    let binding = input.bound.binding();
    assert_eq!(binding.target_index.value(), r("105"));
    assert_eq!(
        binding.hydroxyl["polyester_diol"].input().bounds(),
        interval("108", "116")
    );
    assert_eq!(
        binding.hydroxyl["polyester_diol"].input().nominal(),
        Some(r("112"))
    );
    assert_eq!(
        binding.hydroxyl["triol"].input().bounds(),
        interval("320", "340")
    );
    assert_eq!(
        binding.nco_content.input().bounds(),
        interval("21.5", "22.1")
    );
    assert_eq!(binding.nco_content.input().nominal(), Some(r("21.8")));
    assert_eq!(
        input.bound.balance().required_isocyanate_mass_g,
        interval("16855035516/425469863", "90027893118/2069593225")
    );

    let output = success(&command());
    for id in [
        original.spec.id().display(),
        original.route.as_ref().unwrap().id().display(),
        original.candidate().unwrap().id().display(),
    ] {
        assert!(output.contains(&id), "original identity missing: {id}");
    }
    assert!(output.contains(r#""input_mode":"recipe-file""#));
    assert!(output.contains(r#""grams_per_entry_unit":"1","weighed":false"#));
    assert!(output.contains(&format!(r#""supplied_isocyanate_mass_g":"{ISO_MASS}""#)));
    assert!(output.contains(r#""required_isocyanate_mass":{"lo":"16855035516/425469863","hi":"90027893118/2069593225","unit":"g"}"#));
    assert!(output.contains(r#""source_documents_verified":false"#));
}

#[test]
fn network_uses_physical_slot_accounts_and_counts_commanded_water_once() {
    let input = cli::bound_pu::compile_input(&binding_tail()).unwrap();
    let accounts = input.bound.active_h_by_slot();
    assert_eq!(
        accounts.keys().map(String::as_str).collect::<Vec<_>>(),
        ["polyester_diol", "triol"]
    );
    assert_eq!(accounts["polyester_diol"], interval("216/1603", "232/1603"));
    assert_eq!(accounts["triol"], interval("640/11221", "680/11221"));
    assert_eq!(input.bound.commanded_water_mass_g(), r("3/50"));

    let output = success(&command());
    assert!(output.contains(r#""regime":"gel-throughout","r":"20/21""#));
    assert!(output.contains(r#""selected_equivalents":{"hdi_trimer":"2074197/9626015","polyester_diol":"32/229","triol":"660/11221"}"#));
    assert!(output.contains(r#""excluded_feed_mass_g":{"catalyst":"1/20","solvent":"40"}"#));
    assert!(output.contains(r#""participating_water_mass_g":"3/50""#));
    for population in [
        r#""slot":"polyester_diol","side":"A","functionality":2,"amount_mol":"16/229","mass_g":"70""#,
        r#""slot":"triol","side":"A","functionality":3,"amount_mol":"220/11221","mass_g":"10""#,
        r#""slot":"hdi_trimer","side":"B","functionality":3,"amount_mol":"691399/9626015""#,
        r#""name":"participating-water","slot":null,"side":"A","functionality":2,"amount_mol":"4/1201","mass_g":"3/50""#,
    ] {
        assert!(output.contains(population), "{population}: {output}");
    }
    assert!(!output.contains(r#""slot":"solvent","side"#));
    assert!(!output.contains(r#""slot":"catalyst","side"#));
}

#[test]
fn file_bound_network_reaches_conditional_mechanics_without_inventing_dry_mass() {
    let output = success(&prepend(
        &[
            "--dry-volume-m3",
            "0.0001",
            "0.0001",
            "illustrative",
            "synthetic dry network reference volume",
            "--plateau-scope",
            "illustrative coating network",
            "--temperature-k",
            "300",
            "300",
            "illustrative",
            "declared use temperature",
            "--frequency-hz",
            "1",
            "100",
            "--tg-k",
            "230",
            "240",
            "synthetic Tg fixture",
            "DSC midpoint",
            "illustrative coating network",
            "--plateau-margin-k",
            "40",
        ],
        command(),
    ));
    assert!(output.contains(r#""densities":{"status":"estimated""#));
    assert!(output.contains(r#""crosslink_density_effective":{"lo"#));
    assert!(output.contains(r#""unit":"mol/m^3""#));
    assert!(output.contains(r#""mass_density":{"status":"absent""#));
    assert!(output.contains(r#""strand_molar_mass":{"status":"absent""#));
    assert!(output.contains(r#""affine_permanent_shear":{"lo"#));
    assert!(output.contains(r#""phantom_permanent_shear":{"lo"#));
    assert!(output.contains(r#""unit":"Pa""#));
    assert!(output.contains("synthetic Tg fixture"));
    assert!(output.contains(r#""authority":"unadmitted""#));
}

#[test]
fn file_ranges_require_explicit_supported_equivalent_selections_for_physical_slots() {
    let mut absent = command();
    for slot in ["polyester_diol", "triol", "hdi_trimer"] {
        remove_slot_option(&mut absent, "--select-equivalents", slot);
    }
    refused(&absent, "explicit equivalent-count selection");

    let mut outside = command();
    let index = outside
        .windows(2)
        .position(|row| row[0] == "--select-equivalents" && row[1] == "polyester_diol")
        .unwrap();
    outside[index + 2] = "1".into();
    refused(&outside, "outside the bound property support");

    let mut alias = command();
    alias[index + 1] = "polyester_diol.oh_number".into();
    refused(&alias, "no matching PU property");
}

#[test]
fn expected_identity_and_explicit_gram_total_must_match_the_original_file() {
    let original = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    let mut matching = command();
    matching.extend(words(&[
        "--expect-formulation",
        &original.spec.id().display(),
        "--batch-g",
        BATCH_MASS,
    ]));
    let output = success(&matching);
    assert!(output.contains(&format!(r#""batch_mass_g":"{BATCH_MASS}""#)));

    let other = RecipeDecl::from_toml(FOAM).unwrap().compile().unwrap();
    let mut mismatched = command();
    mismatched.extend(words(&["--expect-formulation", &other.spec.id().display()]));
    refused(&mismatched, "expected formulation identity");

    let mut rescaled = command();
    rescaled.extend(words(&["--batch-g", "100"]));
    refused(&rescaled, "mass_g recipe commands");
}

#[test]
fn every_positive_unassayed_slot_and_additional_moisture_need_explicit_accounting() {
    let mut missing_water = command();
    let index = missing_water
        .iter()
        .position(|flag| flag == "--residual-water-g")
        .unwrap();
    missing_water.drain(index..index + 5);
    refused(&missing_water, "--residual-water-g");
    for slot in ["catalyst", "solvent"] {
        let mut missing = command();
        remove_slot_option(&mut missing, "--exclude", slot);
        let output = refused(&missing, "has no PU accounting declaration");
        assert!(output.contains(slot));
    }
    let mut hidden_reactivity = command();
    hidden_reactivity.extend(words(&[
        "--exclude",
        "polyester_diol",
        "do not count its OH assay",
    ]));
    refused(&hidden_reactivity, "both inactive and reactive");
}

#[test]
fn uncertain_recipe_moisture_cannot_silently_select_the_dry_endpoint() {
    let mut ranged = command();
    let index = ranged
        .iter()
        .position(|flag| flag == "--residual-water-g")
        .unwrap();
    ranged[index + 2] = "0.1".into();
    ranged[index + 4] = "declared uncertain additional moisture".into();
    refused(&ranged, "explicit per-slot residual-water selection");

    let dry = success(&prepend(
        &["--residual-water", "solvent", "0"],
        ranged.clone(),
    ));
    assert!(dry.contains(r#""attributed_residual_water_g":{"solvent":"0"}"#));
    assert!(dry.contains(r#""participating_water_mass_g":"3/50""#));
    assert!(dry.contains("declared uncertain additional moisture"));

    let wet = success(&prepend(
        &["--residual-water", "solvent", "0.05"],
        ranged.clone(),
    ));
    assert!(wet.contains(r#""attributed_residual_water_g":{"solvent":"1/20"}"#));
    assert!(wet.contains(r#""participating_water_mass_g":"11/100""#));
    assert!(wet.contains(r#""excluded_feed_mass_g":{"catalyst":"1/20","solvent":"799/20"}"#));
    assert!(wet.contains(&format!(r#""batch_mass_g":"{BATCH_MASS}""#)));

    refused(
        &prepend(&["--residual-water", "solvent", "0.2"], ranged),
        "outside the bound PU water support",
    );
}

#[test]
fn recipe_mode_refuses_manual_chemistry_and_a_second_design_source() {
    let overrides: &[&[&str]] = &[
        &[
            "--oh",
            "polyester_diol",
            "112",
            "112",
            "illustrative",
            "replacement OH",
        ],
        &[
            "--nco",
            "hdi_trimer",
            "21.8",
            "21.8",
            "illustrative",
            "replacement NCO",
        ],
        &[
            "--active-h",
            "polyester_diol",
            "500",
            "500",
            "illustrative",
            "replacement active H",
        ],
        &[
            "--acid",
            "polyester_diol",
            "1",
            "1",
            "illustrative",
            "additional acid",
        ],
        &["--index", "100"],
        &["--acid-convention", "count"],
        &["--design", "--basis", "mass"],
    ];
    for fields in overrides {
        let mut args = command();
        args.extend(words(fields));
        let output = refused(&args, "cannot be overridden");
        assert!(output.contains(fields[0]), "{fields:?}: {output}");
    }

    let mut misplaced = command();
    let tail = misplaced
        .iter()
        .position(|flag| flag == "--bound-pu")
        .unwrap()
        + 1;
    misplaced.splice(tail..tail, words(&["--batch-g", BATCH_MASS]));
    refused(&misplaced, "--recipe");
}
