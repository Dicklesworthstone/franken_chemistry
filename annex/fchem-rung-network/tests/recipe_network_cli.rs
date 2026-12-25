//! Strict recipe files feed the network command without rewriting their cards,
//! physical slot accounts, candidate identity, or process route. All fixtures
//! and model premises remain illustrative and unadmitted.

use fchem_rung_network::cli::network as cli;

use std::path::Path;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::RecipeDecl;
use fchem_rung_network::{gel_point, solve_at};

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
fn nominal_selection_matches_manual_counts_and_rejects_conflicting_sources() {
    let explicit = success(&command());
    let mut args = command();
    for slot in ["polyester_diol", "triol", "hdi_trimer"] {
        remove_slot_option(&mut args, "--select-equivalents", slot);
    }
    let selected = success(&prepend(&["--select-nominals"], args.clone()));
    let marker = r#""equivalent_selection":"labelled-assay-nominals","#;
    assert_eq!(selected.matches(marker).count(), 1);
    assert_eq!(selected.replace(marker, ""), explicit);
    refused(
        &prepend(&["--select-nominals", "--select-nominals"], args),
        "only once",
    );
    let mut conflict = command();
    let file = conflict.iter().position(|s| s == "--recipe").unwrap() + 1;
    conflict[file] = "must-not-open.toml".into();
    refused(&prepend(&["--select-nominals"], conflict), "conflict");
}

/// The grammar of a recipe file asks for K, so `23 K` for 23 °C is one keystroke away. The recipe reader refuses a step
/// below 100 K, and this command one below 150 K.
#[test]
fn a_recipe_file_with_a_step_in_celsius_is_refused() {
    let reader = |kelvin| format!("setpoint of {kelvin} K is below the 100 K limit");
    let at_120 = "the step cure is at 120 K".to_owned();
    for (name, step, celsius, reason, shown) in [
        (
            "flash",
            "296 K\"",
            "23 K\"",
            reader(23),
            "23 °C is 296.15 K",
        ),
        ("cure", "353 K\"", "80 K\"", reader(80), "80 °C is 353.15 K"),
        (
            "condition",
            "296 K 0.5",
            "23 K 0.5",
            reader(23),
            "23 °C is 296.15 K",
        ),
        (
            "warm-cure",
            "353 K\"",
            "120 K\"",
            at_120,
            "120 °C is 393.15 K",
        ),
    ] {
        assert_eq!(COATING.matches(step).count(), 1, "{step}");
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("celsius-{name}.toml"));
        std::fs::write(&path, COATING.replace(step, celsius)).unwrap();
        let mut args = command();
        let file = args.iter().position(|v| v == "--recipe").unwrap() + 1;
        args[file] = path.to_str().unwrap().into();
        let output = refused(&args, &reason);
        assert!(output.contains(shown), "{output}");
    }
}

fn journey_command() -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/journeys/j-b-01-network/recipes/network.toml");
    let tail = words(&[
        "--recipe",
        path.to_str().unwrap(),
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "all participating water is commanded",
    ]);
    let mut args = words(&[
        "--select-nominals",
        "--gel-assay-range",
        "--conversion",
        "0.6",
        "1",
        "illustrative",
        "declared conversion support",
        "--point-conversion",
        "0.95",
        "--functionality",
        "polyester_diol",
        "2",
        "ideal diol",
        "--functionality",
        "triol",
        "3",
        "ideal triol",
        "--functionality",
        "hdi_trimer",
        "3",
        "ideal trimer",
        "--water-network",
        "bifunctional-linker",
        "--bound-pu",
    ]);
    args.extend(tail);
    args
}

#[test]
fn journey_file_uses_the_commanded_trimer_dose_and_crosses_the_ideal_gel_point() {
    let args = journey_command();
    let output = success(&args);
    let (compiled, bound) = cli::Options::parse(&args).unwrap().bind().unwrap();
    let pu = compiled.bound;
    assert!(output.contains(&pu.formulation_id().display()));
    assert!(output.contains(r#""supplied_isocyanate_mass_g":"4153/100""#));
    assert!(output.contains(r#""precursor_mass_g":"12159/100""#));
    assert!(output.contains(r#""hdi_trimer":"452677/2100850""#));
    assert!(output.contains(r#""regime":"crosses-gel","r":"5810102356600/6100465829017""#));
    assert!(output.contains(r#""point":{"conversion_a":"19/20""#));
    assert!(output.contains(r#""gel_assay_range":{"status":"estimated""#));
    assert!(output.contains(r#""lower":{"squared_conversion":"2406605785759/6174065375360""#));
    assert!(output.contains(r#""upper":{"squared_conversion":"12368834387273/28932570064000""#));
    assert!(output.contains(r#""plateau":{"status":"absent""#));
    assert!(!output.contains("affine_permanent_shear"));

    // Independently reduced from 41.53 * 21.8 / 4201.7 and the three A feeds.
    // The from-index control uses a slightly different B amount.
    assert_eq!(bound.pu(), &pu);
    let input = bound.input();
    let gel = gel_point(input).unwrap();
    assert_eq!(gel.radicand, Some(r("6100465829017/14950724235200")));
    assert!(gel.root.unwrap().contains(0.6387786377575048));
    let below = solve_at(input, r("0.6387")).unwrap();
    assert!(!below.gelled());
    assert_eq!(below.sol_fraction(), fs_ivl::Interval::point(1.0));
    // At 0.63878 the commanded batch gels but the from-index batch does not.
    let mut control = command();
    let low = control.iter().position(|s| s == "--conversion").unwrap() + 1;
    control[low] = "0.6".into();
    let (_, from_index) = cli::Options::parse(&control).unwrap().bind().unwrap();
    let other = solve_at(from_index.input(), r("0.63878")).unwrap();
    assert!(!other.gelled());
    assert_eq!(other.sol_fraction(), fs_ivl::Interval::point(1.0));

    // Bisection of the finite-path fixed point weighted by precursor mass.
    for (p, expected) in [
        ("0.63878", 0.9999847130338242),
        ("0.6388", 0.9997602992414868),
        ("0.95", 0.003714103166348728),
    ] {
        let point = solve_at(input, r(p)).unwrap();
        assert!(point.gelled());
        assert!(point.sol_fraction().contains(expected));
        assert!(point.sol_fraction().width() < 1e-8);
    }
}

#[test]
fn declared_conversion_sweep_stays_sol_below_gel_and_approaches_one_at_onset() {
    const SEED: u64 = 12902;
    const CASES: usize = 1000;
    let args = journey_command();
    let (_, bound) = cli::Options::parse(&args).unwrap().bind().unwrap();
    let input = bound.input();
    let pc2 = r("6100465829017/14950724235200");
    let mut state = SEED;
    let mut below = 0;
    eprintln!("inputs: seed={SEED} cases={CASES} support=[3/5,1] generator=lcg-high20");
    for case in 0..CASES {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let k = i128::from(state >> 44);
        let p = R::new(3 * (1 << 20) + 2 * k, 5 * (1 << 20)).unwrap();
        let point =
            solve_at(input, p).unwrap_or_else(|err| panic!("seed={SEED} case={case} p={p}: {err}"));
        let gel = p.checked_mul(p).unwrap() > pc2;
        assert_eq!(point.gelled(), gel, "seed={SEED} case={case} p={p}");
        let sol = point.sol_fraction();
        if gel {
            assert!(
                sol.lo() >= 0.0 && sol.hi() < 1.0,
                "seed={SEED} case={case} p={p}"
            );
        } else {
            below += 1;
            assert_eq!(
                sol,
                fs_ivl::Interval::point(1.0),
                "seed={SEED} case={case} p={p}"
            );
        }
    }
    assert!((1..CASES).contains(&below), "seed={SEED}");
    // Approach from above to within 3e-10 in conversion. Require nested
    // progress toward fully soluble material in addition to classification.
    let mut previous = 0.0;
    for value in ["0.64", "0.6388", "0.638779", "0.638778638"] {
        let point = solve_at(input, r(value)).unwrap();
        let sol = point.sol_fraction();
        assert!(point.gelled() && sol.lo() > previous && sol.hi() < 1.0);
        if value == "0.638778638" {
            assert!(sol.lo() > 1.0 - 1e-8);
        }
        previous = sol.hi();
    }
}

#[test]
fn unsupported_assay_corner_refuses_only_the_optional_range() {
    // An equal-number B2/B3 mixture places 60% of groups in the B3 bin.
    // Its 13.2% mass share contains the nominal 13.08% but not the upper 13.26%.
    let mut args = journey_command();
    let start = args
        .windows(2)
        .position(|fields| fields[0] == "--functionality" && fields[1] == "hdi_trimer")
        .unwrap();
    args.splice(
        start..start + 4,
        words(&[
            "--functionality-mixture",
            "hdi_trimer",
            "2",
            "explicit mixture",
            "2",
            "0.5",
            "0.868",
            "3",
            "0.5",
            "0.132",
        ]),
    );
    let output = success(&args);
    assert!(output.contains(r#""gel_assay_range":{"status":"refused""#));
    assert!(output.contains("isocyanate functionality bin 3"));
    assert!(output.contains(r#""sol_fraction":{"lo":"#));
    assert!(output.contains(r#""gel_point":{"squared_conversion":""#));
    refused(&prepend(&["--gel-assay-range"], args), "only once");
}

#[test]
fn missing_thermal_premise_keeps_the_journey_network_and_assay_range() {
    let args = journey_command();
    let original = success(&args);
    let queried = success(&prepend(
        &[
            "--dry-volume-m3",
            "0.0001",
            "0.0001",
            "illustrative",
            "synthetic volume",
            "--plateau-scope",
            "illustrative film",
            "--temperature-k",
            "300",
            "300",
            "illustrative",
            "example use point",
            "--frequency-hz",
            "1",
            "1",
        ],
        args,
    ));
    assert!(queried.contains("FCHEM-RUNG-PLATEAU-PREMISE"));
    assert!(queried.contains("method-keyed measured Tg"));
    assert!(!queried.contains("affine_permanent_shear"));
    let before = original.split_once(r#","densities":"#).unwrap().0;
    let after = queried.split_once(r#","densities":"#).unwrap().0;
    assert_eq!(before, after);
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
    refused(
        &alias,
        r#"equivalents are selected for an ingredient that takes none: the recipe has no ingredient \"polyester_diol.oh_number\""#,
    );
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
