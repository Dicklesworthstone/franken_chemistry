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

fn finite_slab(mut arguments: Vec<String>) -> Vec<String> {
    let cutoff = arguments
        .iter()
        .position(|v| v == "--max-fourier-number")
        .unwrap();
    arguments.drain(cutoff..cutoff + 2);
    append(&mut arguments, &["--model", "finite-slab"]);
    arguments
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
    total_interval(output, "accumulation_kg_m2")
}

fn total_interval(output: &str, name: &str) -> (f64, f64) {
    let key = format!("\"{name}\":{{");
    let tail = &output[output.rfind(&key).expect("total interval") + key.len()..];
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

#[test]
fn finite_slab_reaches_depletion_with_a_positive_retained_tail_and_mass_closure() {
    let mut arguments = finite_slab(one_bin());
    replace(&mut arguments, "--time-s", 1, "10000000000");
    let output = success(&arguments);
    let surface = total_interval(&output, "transferred_mass");
    let bulk = total_interval(&output, "bulk_mass");
    assert!(
        surface.0 > 0.049 && surface.1 <= 0.050000000000001,
        "{surface:?}"
    );
    assert!(
        bulk.0 > 0.0 && bulk.1 < 1e-10,
        "finite positive tail: {bulk:?}"
    );
    assert!(surface.0 + bulk.0 <= 0.05 && surface.1 + bulk.1 >= 0.05);
    assert!((surface.1 - surface.0) + (bulk.1 - bulk.0) < 1e-12);
    for retained in [
        r#""kind":"finite-slab""#,
        r#""early_time_validity":null"#,
        r#""max_fourier_number":null"#,
        "omitted tails enclosed",
        "constant-D fixture",
        "declared fixed-state support",
        "no reaction touches this bin",
        "illustrative GF-52 inventory",
        r#""source_documents_verified":false"#,
        r#""product_prediction":false"#,
        r#""tack_verdict":false"#,
    ] {
        assert!(output.contains(retained), "missing {retained}: {output}");
    }
    assert!(!output.contains("\"Verified\"") && !output.contains("\"Validated\""));
}

#[test]
fn finite_slab_keeps_diffusivity_uncertainty_and_the_immobile_endpoint() {
    let mut arguments = finite_slab(one_bin());
    replace(&mut arguments, "--time-s", 1, "10000000000");
    // Keep an exact mass and widen only D to include an immobile material.
    replace(&mut arguments, "--bin", 5, "0");
    let output = success(&arguments);
    let surface = total_interval(&output, "transferred_mass");
    let bulk = total_interval(&output, "bulk_mass");
    assert_eq!(surface.0, 0.0, "zero D must remain immobile");
    assert!(surface.1 > 0.049 && surface.1 <= 0.050000000000001);
    assert!(bulk.0 >= 0.0 && bulk.1 >= 0.05);
    assert!(output.contains(r#""quantity":{"lo":"0","hi":"1/10000000000000""#));
    assert!(output.contains("marginal result intervals share inputs"));
}

#[test]
fn finite_slab_preserves_the_shared_total_and_underidentified_point_refusal() {
    let mut arguments = finite_slab(base());
    replace(&mut arguments, "--time-s", 1, "1000000000");
    bin(&mut arguments, "fast", "0", "0.05", "0.0000000000001");
    bin(&mut arguments, "slow", "0", "0.05", "0.000000000000001");
    let output = success(&arguments);
    let range = total_accumulation(&output);
    assert!(range.0 > 0.0 && range.1 > 2.0 * range.0 && range.1 < 0.05);
    assert!(output.contains(r#""underidentified":true"#));
    assert!(output.contains("GPC") || output.contains("LC-MS"));
    append(&mut arguments, &["--point"]);
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn model_selection_rejects_duplicates_unknown_models_and_contradictory_cutoffs() {
    for options in [
        vec!["--model", "invented"],
        vec!["--model"],
        vec!["--model", "finite-slab"],
        vec!["--model", "early-time", "--model", "early-time"],
        vec!["--model", "early-time", "--model", "finite-slab"],
    ] {
        let mut arguments = one_bin();
        append(&mut arguments, &options);
        let outcome = migration::execute(&arguments);
        assert_eq!(outcome.exit_code, 2, "{arguments:?}: {}", outcome.output);
        assert!(outcome.output.contains(r#""schema":"fchem.refusal.v1""#));
        assert!(outcome.output.contains(r#""next_actions":["#));
    }
    let mut contradictory = finite_slab(one_bin());
    append(&mut contradictory, &["--max-fourier-number", "0.01"]);
    refused(&contradictory, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    let mut without_cutoff = one_bin();
    let cutoff = without_cutoff
        .iter()
        .position(|value| value == "--max-fourier-number")
        .unwrap();
    without_cutoff.drain(cutoff..cutoff + 2);
    refused(&without_cutoff, "FCHEM-ID-MISSING-AXIS");
    append(&mut without_cutoff, &["--model", "early-time"]);
    refused(&without_cutoff, "FCHEM-ID-MISSING-AXIS");
    let implicit = success(&one_bin());
    let mut explicit = one_bin();
    append(&mut explicit, &["--model", "early-time"]);
    let explicit = success(&explicit);
    assert_eq!(total_accumulation(&implicit), total_accumulation(&explicit));
    assert!(implicit.contains(r#""kind":"early-time""#));
    let help = migration::execute(&["--help".to_owned()]);
    assert!(help.output.contains("early-time|finite-slab"));
}
