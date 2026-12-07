#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/migration.rs"]
mod migration;

fn append(arguments: &mut Vec<String>, values: &[&str]) {
    arguments.extend(values.iter().map(|value| (*value).to_owned()));
}

fn base() -> Vec<String> {
    let mut arguments = Vec::new();
    append(
        &mut arguments,
        &[
            "--film-mass-kg",
            "1",
            "--chemical-sol-mass-kg",
            "0.05",
            "0.05",
            "--inventory-source",
            "illustrative GF-52 inventory",
            "--area-m2",
            "1",
            "--thickness-m",
            "0.01",
            "--temperature-k",
            "298",
            "--time-s",
            "1000",
            "--state",
            "dry",
            "--face",
            "top",
            "--max-fourier-number",
            "0.01",
            "--fixed-domain",
            "1",
            "1",
            "1",
            "0",
            "fixed nonswelling fixture",
            "--experiment-source",
            "illustrative one-face perfect sink",
            "--diffusion-semantics",
            "fick-mutual",
            "polymer",
            "mass-per-current-volume",
        ],
    );
    arguments
}

fn bin(arguments: &mut Vec<String>, id: &str, low: &str, high: &str, diffusion: &str) {
    append(
        arguments,
        &[
            "--bin",
            id,
            "chemical-sol",
            low,
            high,
            diffusion,
            diffusion,
            "illustrative",
            "constant-D fixture",
            "--bin-support",
            id,
            "290",
            "310",
            "0",
            "1000",
            "dry",
            "declared fixed-state support",
            "--bin-assumption",
            id,
            "named nonreacting test bin, no inferred fragment distribution",
            "no reaction touches this bin",
        ],
    );
}

fn one_bin() -> Vec<String> {
    let mut arguments = base();
    bin(&mut arguments, "fast", "0.05", "0.05", "0.0000000000001");
    arguments
}

fn replace(arguments: &mut [String], flag: &str, offset: usize, value: &str) {
    let index = arguments.iter().position(|v| v == flag).expect("flag");
    arguments[index + offset] = value.to_owned();
}

fn success(arguments: &[String]) -> String {
    let outcome = migration::execute(arguments);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(outcome.output.starts_with('{') && outcome.output.ends_with('}'));
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.contains(r#""schema":"fchem.migration.v1""#));
    assert!(outcome.output.contains(r#""model_status":"Estimated""#));
    assert!(outcome.output.contains(r#""admitted":false"#));
    assert!(outcome.output.contains(r#""grants":[]"#));
    outcome.output
}

fn refused(arguments: &[String], code: &str) -> String {
    let outcome = migration::execute(arguments);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.contains(code), "{}", outcome.output);
    assert!(outcome.output.contains(r#""next_actions":["#));
    outcome.output
}

fn total_accumulation(output: &str) -> (f64, f64) {
    let key = r#""accumulation_kg_m2":{"#;
    let tail = &output[output.rfind(key).expect("total accumulation") + key.len()..];
    let field = |name: &str| {
        tail.split(name)
            .nth(1)
            .expect("field")
            .split(',')
            .next()
            .expect("number")
            .parse::<f64>()
            .expect("finite numeric interval endpoint")
    };
    (field(r#""lo":"#), field(r#""hi":"#))
}

#[test]
fn gf52_ratio_survives_cli_at_each_declared_early_time() {
    for time in ["1", "10", "100", "1000"] {
        let mut a = one_bin();
        replace(&mut a, "--time-s", 1, time);
        let mut b = base();
        replace(&mut b, "--time-s", 1, time);
        bin(&mut b, "fast", "0.025", "0.025", "0.0000000000001");
        bin(&mut b, "slow", "0.025", "0.025", "0.000000000000001");
        let a = total_accumulation(&success(&a));
        let b = total_accumulation(&success(&b));
        let ratio = (b.0 / a.1, b.1 / a.0);
        assert!(ratio.0 <= 0.55 && ratio.1 >= 0.55, "{time}: {ratio:?}");
        assert!(ratio.1 - ratio.0 < 1e-10, "{time}: {ratio:?}");
    }
}

#[test]
fn support_sources_and_bin_mapping_survive_json_escaping() {
    let mut arguments = one_bin();
    replace(
        &mut arguments,
        "--bin-assumption",
        2,
        "named \"fragment\"\nconditional only",
    );
    replace(&mut arguments, "--inventory-source", 1, "--point");
    let output = success(&arguments);
    assert!(output.contains(r#"named \"fragment\"\nconditional only"#));
    assert!(output.contains(r#""inventory_source":"--point""#));
    assert!(output.contains("fick-mutual"));
    assert!(output.contains("mass-per-current-volume"));
    assert!(output.contains("fixed nonswelling fixture"));
    assert!(output.contains("declared fixed-state support"));
    assert!(output.contains(r#""source_documents_verified":false"#));
    assert!(output.contains("no certified finite-slab truncation error"));
    assert!(output.contains(r#""tack_verdict":false"#));
}

#[test]
fn shared_total_has_extremal_range_and_never_silently_becomes_point_flux() {
    let mut arguments = base();
    bin(&mut arguments, "fast", "0", "0.05", "0.0000000000001");
    bin(&mut arguments, "slow", "0", "0.05", "0.000000000000001");
    let output = success(&arguments);
    assert!(output.contains(r#""underidentified":true"#));
    assert!(output.contains("GPC") || output.contains("LC-MS"));
    assert!(output.contains(r#""declared_chemical_sol_mass":{"lo":"1/20","hi":"1/20""#));
    let extrema = total_accumulation(&output);
    let fast = total_accumulation(&success(&one_bin()));
    assert!(extrema.0 <= fast.1 * 0.1);
    assert!(extrema.1 >= fast.0);
    assert!(extrema.1 < fast.1 * 1.0000001);
    append(&mut arguments, &["--point"]);
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn scalar_positive_sol_without_bins_is_not_a_point_source() {
    refused(&base(), "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn self_diffusion_and_unconverted_frames_and_bases_refuse() {
    for (offset, value) in [
        (1, "self-tracer"),
        (1, "maxwell-stefan"),
        (1, "onsager"),
        (2, "volume"),
        (2, "mass"),
        (2, "molar"),
        (3, "mass-fraction"),
        (3, "volume-fraction"),
    ] {
        let mut arguments = one_bin();
        replace(&mut arguments, "--diffusion-semantics", offset, value);
        refused(&arguments, "FCHEM-RUNG-DIFFUSION-KIND");
    }
}

#[test]
fn provider_temperature_concentration_and_state_support_are_enforced() {
    for (flag, offset, value) in [
        ("--temperature-k", 1, "320"),
        ("--state", 1, "wet"),
        ("--bin-support", 4, "6"),
    ] {
        let mut arguments = one_bin();
        replace(&mut arguments, flag, offset, value);
        let outcome = migration::execute(&arguments);
        assert_eq!(outcome.exit_code, 2, "{flag}: {}", outcome.output);
        assert!(outcome.output.contains(r#""next_actions":["#));
    }
}

#[test]
fn late_times_and_excess_swelling_refuse() {
    let mut late = one_bin();
    replace(&mut late, "--max-fourier-number", 1, "0.00000001");
    let outcome = migration::execute(&late);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    let mut swelling = one_bin();
    replace(&mut swelling, "--fixed-domain", 3, "1.5");
    refused(&swelling, "FCHEM-RUNG-TRANSPORT-KINEMATICS");
}

#[test]
fn external_intake_face_is_required_and_retained() {
    let mut arguments = one_bin();
    replace(&mut arguments, "--chemical-sol-mass-kg", 1, "0");
    replace(&mut arguments, "--chemical-sol-mass-kg", 2, "0");
    replace(&mut arguments, "--bin", 2, "external");
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    replace(&mut arguments, "--bin", 2, "external-substrate");
    let output = success(&arguments);
    assert!(output.contains(r#""declared_intake_face":"substrate""#));
    assert!(output.contains(r#""initial_reservoir":"bulk""#));
}

#[test]
fn omitted_semantics_support_or_nonreacting_assumption_refuse() {
    for (flag, values) in [
        ("--diffusion-semantics", 3),
        ("--bin-support", 7),
        ("--bin-assumption", 3),
    ] {
        let mut arguments = one_bin();
        let index = arguments.iter().position(|v| v == flag).expect("flag");
        arguments.drain(index..=index + values);
        refused(&arguments, "FCHEM-ID-MISSING-AXIS");
    }
}

#[test]
fn duplicate_and_orphan_bin_declarations_refuse() {
    let mut duplicate = one_bin();
    bin(&mut duplicate, "fast", "0.05", "0.05", "0.0000000000001");
    refused(&duplicate, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    let mut orphan = one_bin();
    append(
        &mut orphan,
        &["--bin-assumption", "missing", "bin premise", "inert"],
    );
    refused(&orphan, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn exact_inventory_point_request_stays_a_conditional_model_enclosure() {
    let mut arguments = one_bin();
    append(&mut arguments, &["--point"]);
    let output = success(&arguments);
    assert!(output.contains(r#""operation":"point-accumulation""#));
    assert!(output.contains(r#""underidentified":false"#));
    assert!(output.contains(r#""assay_recommendation":null"#));
}

#[test]
fn input_envelope_unknown_options_and_help_are_bounded() {
    let help = migration::execute(&["--help".to_owned()]);
    assert_eq!(help.exit_code, 0);
    assert_eq!(help.output.lines().count(), 1);
    assert!(help.output.contains("--bin-support"));
    assert!(help.output.contains("no inferred") || help.output.contains("No bin is inferred"));
    let mut too_long = one_bin();
    replace(&mut too_long, "--inventory-source", 1, &"x".repeat(2049));
    assert_eq!(migration::execute(&too_long).exit_code, 2);
    let mut unknown = one_bin();
    append(&mut unknown, &["--automatic-fragments"]);
    refused(&unknown, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}
