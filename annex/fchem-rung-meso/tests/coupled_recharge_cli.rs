#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../examples/coupled_recharge.rs"]
mod cli;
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
        .map(|(index, _)| {
            output[index + needle.len()..]
                .split([',', '}'])
                .next()
                .unwrap()
                .parse()
                .unwrap()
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
            .map(|v| cli::bound_pu::design::string(v))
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
fn coupled_cli_refuses_uncertainty_partial_melting_finite_growth_and_insufficient_work() {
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
