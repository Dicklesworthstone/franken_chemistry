#![forbid(unsafe_code)]
use fchem_elements::RationalInterval;
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_meso::cli::coupled_recharge as cli;
use fchem_rung_meso::pcm_coupled::coupled_recharge;
use fchem_rung_meso::pcm_population::GrowthLaw;
fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}
fn command() -> Vec<String> {
    words(&[
        "--initial-state",
        "fully-remelted",
        "--growth",
        "instantaneous",
        "--heat-capacity-j-k",
        "1",
        "1",
        "illustrative",
        "SYNTHETIC whole-specimen sensible heat capacity including inert material",
        "--initial-temperature-k",
        "295",
        "295",
        "illustrative",
        "SYNTHETIC initially supercooled liquid",
        "--temperature-domain",
        "280",
        "320",
        "--melting-onset-k",
        "330",
        "330",
        "illustrative",
        "SYNTHETIC melting onset; all stages remain below it",
        "--relaxation-ratio",
        "0.001",
        "0.001",
        "illustrative",
        "SYNTHETIC rapid core/shell/matrix relaxation at all boundaries",
        "--relaxation-limit",
        "0.01",
        "--thermal-assumption",
        "SYNTHETIC constant sensible C; common internal temperature; no latent heat folded into C",
        "--crystallization-energy-j",
        "5",
        "5",
        "illustrative",
        "SYNTHETIC crystallization exotherm for this specimen; not a melting DSC substitution",
        "--energy-allocation",
        "SYNTHETIC one conserved capsule stream with all of the specimen crystallization energy",
        "--controls",
        "10",
        "0.000001",
        "0.000000001",
        "0.000000001",
        "0.00000001",
        "1000000",
        "--class",
        "one",
        "1",
        "0.000005",
        "0.000005",
        "illustrative",
        "SYNTHETIC 5 micrometre spherical core",
        "SYNTHETIC core A shell B after complete initial remelt",
        "--hazard",
        "one",
        "0.000005",
        "295",
        "295",
        "illustrative",
        "SYNTHETIC rate reference temperature",
        "1",
        "1",
        "illustrative",
        "SYNTHETIC exponential sensitivity theta",
        "280",
        "320",
        "0.0000001",
        "0.00001",
        "SYNTHETIC explicitly assumed exponential law; not calibrated",
        "--volume-rate",
        "one",
        "1/60",
        "1/60",
        "illustrative",
        "SYNTHETIC volume contribution at reference radius",
        "--surface-rate",
        "one",
        "0",
        "0",
        "illustrative",
        "SYNTHETIC declared absent surface contribution",
        "--nucleant-rate",
        "one",
        "0",
        "0",
        "illustrative",
        "SYNTHETIC declared absent nucleant contribution",
        "--stage",
        "adiabatic",
        "60",
        "60",
        "illustrative",
        "SYNTHETIC first hold duration",
        "295",
        "295",
        "illustrative",
        "SYNTHETIC first bath",
        "0",
        "0",
        "illustrative",
        "SYNTHETIC adiabatic boundary",
        "--stage",
        "cooled",
        "60",
        "60",
        "illustrative",
        "SYNTHETIC second hold duration",
        "290",
        "290",
        "illustrative",
        "SYNTHETIC cooling bath",
        "0.05",
        "0.05",
        "illustrative",
        "SYNTHETIC finite conductance to bath",
    ])
}
fn at(args: &[String], flag: &str) -> usize {
    args.iter().position(|x| x == flag).unwrap()
}
fn remove(args: &mut Vec<String>, flag: &str, count: usize) {
    let index = at(args, flag);
    args.drain(index..index + count + 1);
}
fn numbers(output: &str, key: &str) -> Vec<f64> {
    let needle = format!("\"{key}\":");
    output
        .match_indices(&needle)
        .filter_map(|(index, _)| {
            let value = output[index + needle.len()..]
                .split([',', '}'])
                .next()
                .unwrap();
            // The report also documents these fields' meanings in strings.
            (!value.starts_with('"')).then(|| value.parse().unwrap())
        })
        .collect()
}
fn refusal(args: Vec<String>, reason: &str) {
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert!(result.output.contains(reason), "{}", result.output);
}
#[test]
fn coupled_cli_runs_a_full_history_and_preserves_sources_in_one_estimated_record() {
    let args = command();
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(result.output.contains("\"kind\":\"coupled_pcm_recharge\""));
    assert!(result.output.contains("\"model_status\":\"Estimated\""));
    assert!(result.output.contains("\"admitted\":false"));
    assert!(result.output.contains("\"grants\":[]"));
    assert!(
        result
            .output
            .contains("\"physical_uncertainty_enclosure\":false")
    );
    assert!(result.output.contains("\"elapsed_s\":\"120\""));
    assert!(result.output.contains("SYNTHETIC crystallization exotherm"));
    assert!(
        result
            .output
            .contains("SYNTHETIC 5 micrometre spherical core")
    );
    let fractions = numbers(&result.output, "crystallized_energy_fraction");
    assert_eq!(fractions.len(), 2);
    assert!((fractions[0] - 0.3199).abs() < 0.0001);
    assert!(fractions[1] > fractions[0]);
    assert!(
        numbers(&result.output, "energy_residual_j")
            .iter()
            .all(|v| v.abs() < 1e-8)
    );
    assert!(!result.output.contains('\n'));
    println!(
        "COUPLED_RECHARGE_ARGS_JSON=[{}]",
        args.iter()
            .map(|v| fchem_rung_meso::cli::bound_pu::design::string(v))
            .collect::<Vec<_>>()
            .join(",")
    );
}
#[test]
fn coupled_cli_help_is_complete_and_inputs_have_no_hidden_defaults() {
    let result = cli::execute(&words(&["--help"]));
    assert_eq!(result.exit_code, 0);
    assert!(result.output.contains("--crystallization-energy-j"));
    assert!(result.output.contains("--stage"));
    assert!(result.output.contains("not melting DSC"));
    for (flag, count) in [
        ("--controls", 6),
        ("--initial-state", 1),
        ("--growth", 1),
        ("--heat-capacity-j-k", 4),
        ("--energy-allocation", 1),
        ("--surface-rate", 5),
    ] {
        let mut args = command();
        remove(&mut args, flag, count);
        refusal(args, flag);
    }
}
#[test]
fn coupled_cli_refuses_duplicate_unknown_and_unused_declarations() {
    let mut duplicate = command();
    duplicate.extend(words(&[
        "--heat-capacity-j-k",
        "1",
        "1",
        "illustrative",
        "duplicate",
    ]));
    refusal(duplicate, "--heat-capacity-j-k");
    let mut duplicate_class = command();
    duplicate_class.extend(words(&[
        "--class",
        "one",
        "1",
        "0.000005",
        "0.000005",
        "illustrative",
        "duplicate",
        "same state",
    ]));
    refusal(duplicate_class, "repeats class");
    let mut unused = command();
    unused.extend(words(&[
        "--volume-rate",
        "absent",
        "1",
        "1",
        "illustrative",
        "unused rate card",
    ]));
    refusal(unused, "undeclared class");
    let mut unknown = command();
    unknown.extend(words(&["--reset-population"]));
    refusal(unknown, "unknown option");
}
#[test]
fn coupled_cli_refuses_uncertainty_partial_melting_undeclared_growth_and_insufficient_work() {
    let mut uncertain = command();
    let index = at(&uncertain, "--heat-capacity-j-k");
    uncertain[index + 2] = "2".into();
    refusal(uncertain, "uncertain support");
    let mut growth = command();
    let index = at(&growth, "--growth");
    growth[index + 1] = "linear".into();
    refusal(growth, "instantaneous");
    let mut initial = command();
    let index = at(&initial, "--initial-state");
    initial[index + 1] = "partially-melted".into();
    refusal(initial, "retained-seed");
    let mut limited = command();
    let index = at(&limited, "--controls");
    limited[index + 6] = "1".into();
    refusal(limited, "work allowance");
}

fn finite_isothermal_command() -> Vec<String> {
    let mut args = command();
    let index = at(&args, "--growth");
    args[index + 1] = "per-class".into();
    args.extend(words(&[
        "--class-growth",
        "one",
        "linear",
        "30",
        "30",
        "illustrative",
        "SYNTHETIC measured-style growth duration; constant over the declared body domain",
        "280",
        "320",
    ]));
    let index = at(&args, "--crystallization-energy-j");
    args[index + 1] = "0".into();
    args[index + 2] = "0".into();
    args[index + 4] = "SYNTHETIC zero-exotherm limit; not zero melting capacity".into();
    let index = at(&args, "--volume-rate");
    args[index + 2] = "1/30".into();
    args[index + 3] = "1/30".into();
    let stages = args
        .iter()
        .enumerate()
        .filter_map(|(index, value)| (value == "--stage").then_some(index))
        .collect::<Vec<_>>();
    for (index, duration) in stages.into_iter().zip(["20", "40"]) {
        args[index + 2] = duration.into();
        args[index + 3] = duration.into();
        args[index + 6] = "295".into();
        args[index + 7] = "295".into();
        args[index + 10] = "0".into();
        args[index + 11] = "0".into();
    }
    let index = at(&args, "--controls");
    args[index + 1] = "3".into();
    args[index + 3] = "0.000001".into();
    args[index + 4] = "0.0000001".into();
    args[index + 6] = "20000000".into();
    args
}

fn add_identical_second_class(args: &mut Vec<String>) {
    let index = at(args, "--class");
    args[index + 2] = "1/2".into();
    for (flag, count) in [
        ("--class", 7),
        ("--hazard", 15),
        ("--volume-rate", 5),
        ("--surface-rate", 5),
        ("--nucleant-rate", 5),
    ] {
        let index = at(args, flag);
        let mut second = args[index..index + count + 1].to_vec();
        second[1] = "two".into();
        args.extend(second);
    }
}

#[test]
fn finite_growth_cli_separates_induction_growth_and_crystals_across_stage_boundaries() {
    let args = finite_isothermal_command();
    let prepared = cli::prepare(&args).unwrap();
    let GrowthLaw::Linear {
        duration_s,
        valid_temperature_k,
    } = prepared.population.classes()[0].class().growth()
    else {
        panic!("the declared finite growth law was discarded");
    };
    assert_eq!(duration_s.bounds().lo().to_string(), "30");
    assert_eq!(duration_s.kind(), InputKind::Illustrative);
    assert_eq!(valid_temperature_k.lo().to_string(), "280");
    assert_eq!(valid_temperature_k.hi().to_string(), "320");
    assert_eq!(prepared.growth_declarations["one"], duration_s.source());
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(result.output.contains("\"growth\":\"linear\""));
    assert!(result.output.contains(
        "\"growth_duration\":{\"quantity\":{\"lo\":\"30\",\"hi\":\"30\",\"unit\":\"s\"}"
    ));
    assert!(
        result
            .output
            .contains("SYNTHETIC measured-style growth duration")
    );
    assert!(result.output.contains("\"model_status\":\"Estimated\""));
    assert!(result.output.contains("\"admitted\":false"));
    let survival = numbers(&result.output, "survival");
    let growing = numbers(&result.output, "nucleated_growing_fraction");
    let pending = numbers(&result.output, "nucleated_uncrystallized_fraction");
    let crystal = numbers(&result.output, "crystallized_fraction");
    let uncrystallized = numbers(&result.output, "uncrystallized_fraction");
    assert_eq!(crystal.len(), 2);
    let expected_survival = (-2.0_f64).exp();
    let expected_growing = (-1.0_f64).exp() - expected_survival;
    // Exact exponential-birth / linear-growth convolution at t=60, tau=30,
    // lambda=1/30. Restarting at the 20 s boundary cannot reproduce this value.
    assert!((crystal[1] - (1.0 - expected_growing)).abs() < 2e-6);
    assert!((survival[1] - expected_survival).abs() < 2e-6);
    assert!((growing[1] - expected_growing).abs() < 2e-6);
    assert!((crystal[0] - ((-2.0_f64 / 3.0).exp() - 1.0 / 3.0)).abs() < 2e-6);
    assert!(crystal[1] < 1.0 - survival[1] - 0.09);
    for index in 0..2 {
        assert!(growing[index] > pending[index]);
        assert!((survival[index] + pending[index] - uncrystallized[index]).abs() < 2e-9);
        assert!((crystal[index] + uncrystallized[index] - 1.0).abs() < 2e-9);
    }
    assert!(
        numbers(&result.output, "temperature_k")
            .iter()
            .all(|temperature| (*temperature - 295.0).abs() < 1e-10)
    );
    println!(
        "COUPLED_FINITE_ARGS_JSON=[{}]",
        args.iter()
            .map(|v| fchem_rung_meso::cli::bound_pu::design::string(v))
            .collect::<Vec<_>>()
            .join(",")
    );
}

#[test]
fn mixed_class_growth_keeps_each_declared_law_and_the_complete_original_inventory() {
    let mut args = finite_isothermal_command();
    add_identical_second_class(&mut args);
    args.extend(words(&[
        "--class-growth",
        "two",
        "instantaneous",
        "SYNTHETIC explicitly rapid growth for second class only",
    ]));
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(result.output.contains("\"growth\":\"linear\""));
    assert!(result.output.contains("\"growth\":\"instantaneous\""));
    assert!(
        result
            .output
            .contains("SYNTHETIC explicitly rapid growth for second class only")
    );
    let growing = numbers(&result.output, "nucleated_growing_fraction");
    let crystal = numbers(&result.output, "crystallized_fraction");
    let survival = numbers(&result.output, "survival");
    assert_eq!(growing.len(), 4);
    assert!(growing[0] > 0.0 && growing[2] > 0.0);
    assert_eq!(growing[1], 0.0);
    assert_eq!(growing[3], 0.0);
    assert!((survival[2] - survival[3]).abs() < 1e-10);
    assert!((crystal[3] - (1.0 - (-2.0_f64).exp())).abs() < 2e-6);
    let weighted = numbers(&result.output, "crystallized_energy_fraction");
    assert!((weighted[1] - 0.5 * (crystal[2] + crystal[3])).abs() < 1e-10);
    // Neither a missing second-class law nor a global fallback may silently
    // assign instantaneous growth to an omitted class.
    args.truncate(args.len() - 4);
    refusal(args, "missing --class-growth");
}

#[test]
fn finite_growth_cli_refuses_missing_sources_ambiguous_modes_unused_cards_and_unsupported_support()
{
    let finite = finite_isothermal_command();
    let mut implicit = finite.clone();
    remove(&mut implicit, "--class-growth", 8);
    refusal(implicit, "missing --class-growth");
    let mut mixed_mode = finite.clone();
    let index = at(&mixed_mode, "--growth");
    mixed_mode[index + 1] = "instantaneous".into();
    refusal(mixed_mode, "cannot be mixed");
    let mut duplicate = finite.clone();
    duplicate.extend(words(&[
        "--class-growth",
        "one",
        "instantaneous",
        "explicit duplicate",
    ]));
    refusal(duplicate, "repeats class");
    let mut unused = finite.clone();
    unused.extend(words(&[
        "--class-growth",
        "absent",
        "instantaneous",
        "unbound assumption",
    ]));
    refusal(unused, "undeclared class");
    let mut missing_source = finite.clone();
    let index = at(&missing_source, "--class-growth");
    missing_source[index + 6] = " ".into();
    refusal(missing_source, "source");
    let mut uncertain = finite.clone();
    let index = at(&uncertain, "--class-growth");
    uncertain[index + 4] = "31".into();
    refusal(uncertain, "uncertain support");
    let mut zero = finite.clone();
    let index = at(&zero, "--class-growth");
    zero[index + 3] = "0".into();
    zero[index + 4] = "0".into();
    refusal(zero, "positive");
    let mut narrow = finite;
    let index = at(&narrow, "--class-growth");
    narrow[index + 7] = "294".into();
    narrow[index + 8] = "296".into();
    refusal(narrow, "FCHEM-RUNG-OUT-OF-DOMAIN");
}

fn derived(value: &str, source: &str) -> QuantityInput {
    QuantityInput::derived(RationalInterval::point(value.parse().unwrap()), source).unwrap()
}

#[test]
fn prepared_input_composes_derived_specimen_values_without_relabelling_or_shadow_inputs() {
    let mut args = command();
    remove(&mut args, "--heat-capacity-j-k", 4);
    remove(&mut args, "--crystallization-energy-j", 4);
    let energy = derived(
        "5",
        "SYNTHETIC separate crystallization assay times retained core mass",
    );
    let capacity = derived(
        "1",
        "SYNTHETIC sensible specific heat times whole specimen mass",
    );
    let prepared =
        cli::prepare_with_energy_and_capacity(&args, energy.clone(), capacity.clone()).unwrap();
    assert_eq!(prepared.population.crystallization_energy_j(), &energy);
    assert_eq!(
        prepared.population.body().sensible_heat_capacity_j_k(),
        &capacity
    );
    let run = coupled_recharge(&prepared.population, &prepared.stages, prepared.controls).unwrap();
    let output = cli::report(&run, &prepared.growth_declarations);
    assert_eq!(output.matches("\"input_kind\":\"derived\"").count(), 2);
    assert!(output.contains(energy.source()));
    assert!(output.contains(capacity.source()));
    assert!(output.contains("explicit global --growth instantaneous assumption"));
    assert!((numbers(&output, "crystallized_energy_fraction")[0] - 0.3199).abs() < 0.0001);
    for flag in ["--crystallization-energy-j", "--heat-capacity-j-k"] {
        let mut shadow = args.clone();
        shadow.extend(words(&[
            flag,
            "1",
            "1",
            "illustrative",
            "stale authored total",
        ]));
        let error =
            cli::prepare_with_energy_and_capacity(&shadow, energy.clone(), capacity.clone())
                .unwrap_err();
        assert!(error.reason.contains(flag), "{error:?}");
        assert!(error.reason.contains("cannot override"), "{error:?}");
    }
}
#[test]
fn coupled_cli_keeps_quoted_backslash_and_newline_sources_json_escaped() {
    let mut args = command();
    let index = at(&args, "--crystallization-energy-j");
    args[index + 4] = "SYNTHETIC \"source\" \\ retained\nsecond line".into();
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(
        result
            .output
            .contains("SYNTHETIC \\\"source\\\" \\\\ retained\\nsecond line")
    );
    assert!(!result.output.contains('\n'));
}

#[test]
fn optional_growth_clock_rejects_unused_duplicate_and_incompatible_class_cards() {
    let card = words(&[
        "--growth-clock",
        "one",
        "295",
        "295",
        "illustrative",
        "reference",
        "2",
        "2",
        "illustrative",
        "growth scale",
        "SYNTHETIC thermal clock",
    ]);
    let mut unknown = finite_isothermal_command();
    let mut other = card.clone();
    other[1] = "unknown".to_owned();
    unknown.extend(other);
    refusal(unknown, "undeclared class");
    let mut duplicate = finite_isothermal_command();
    duplicate.extend(card.clone());
    duplicate.extend(card.clone());
    refusal(duplicate, "repeats class");
    let mut instantaneous = command();
    instantaneous.extend(card);
    refusal(instantaneous, "finite linear growth duration");
}
