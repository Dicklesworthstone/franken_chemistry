#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/bound_pu.rs"]
mod cli;
use cli::design;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

fn fixture(basis: &str) -> Vec<String> {
    let amounts = if basis == "mass" {
        ["10", "10", "1"]
    } else {
        ["10/21", "10/21", "1/21"]
    };
    let mut args = words(&["--basis", basis]);
    for ((name, role), amount) in [
        ("poly", "polyol"),
        ("iso", "isocyanate"),
        ("water", "water"),
    ]
    .into_iter()
    .zip(amounts)
    {
        args.extend(words(&[
            "--slot",
            name,
            amount,
            role,
            "A",
            "feed",
            "fixture",
            name,
            "rev1",
            &"ab".repeat(32),
            "T-QUARANTINE",
        ]));
    }
    args.extend(words(&["--whole-feed", "--mix", "feed", "60", "30"]));
    args
}

fn binding() -> Vec<String> {
    let (recipe, _) = design::parse(&fixture("mass")).unwrap();
    words(&[
        "--expect-formulation",
        &recipe.id().unwrap().display(),
        "--batch-g",
        "21",
        "--index",
        "100",
        "--acid-convention",
        "exclude",
        "--nco",
        "iso",
        "42.017",
        "42.017",
        "specification",
        "revision 3",
        "--oh",
        "poly",
        "56.105",
        "56.105",
        "illustrative",
        "--design",
        "--residual-water-g",
        "0",
        "0",
        "measurement",
        "lot \"a\"\nrecord",
    ])
}

fn run(mut binding: Vec<String>, design: Vec<String>) -> String {
    binding.push("--design".into());
    binding.extend(design);
    let outcome = cli::execute(&binding);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(!outcome.output.contains('\n'));
    outcome.output
}

#[test]
fn bound_dose_and_index_are_exact_and_recipe_survives_basis_and_route_changes() {
    let result = run(binding(), fixture("mass"));
    // 10 g polyol / 1000 g per eq, plus 1 g added water / 9.0075 g per eq.
    // At 42.017 mass % NCO the equivalent weight is exactly 100 g per eq.
    for text in [
        "\"schema\":\"fchem.bound-pu.v1\"",
        "\"scope\":\"conditional arithmetic\",\"authority\":\"unadmitted\"",
        "\"slot_masses_g\":{\"iso\":\"10\",\"poly\":\"10\",\"water\":\"1\"}",
        "\"commanded_water_mass_g\":\"1\"",
        "\"supplied_isocyanate_mass_g\":\"10\"",
        "\"required_isocyanate_mass\":{\"lo\":\"43603/3603\",\"hi\":\"43603/3603\",\"unit\":\"g\"}",
        "\"supplied_index\":{\"lo\":\"3603000/43603\",\"hi\":\"3603000/43603\",\"unit\":\"index\"}",
        "\"origin\":\"measurement\",\"source\":\"lot \\\"a\\\"\\nrecord\"",
        "\"origin\":\"illustrative\",\"source\":\"--design\"",
        "\"water_receipt\":{",
        "\"supplied_index_receipt\":{",
        "\"kernel_receipts\":[{",
    ] {
        assert!(result.contains(text), "missing {text}: {result}");
    }
    let mut different_route = fixture("fraction");
    *different_route.last_mut().unwrap() = "200".into();
    let other = run(binding(), different_route);
    assert!(other.contains("\"supplied_index\":{\"lo\":\"3603000/43603\""));
    assert!(other.contains("\"speed_rpm\":\"200\""));
}

#[test]
fn revision_staleness_cannot_be_repaired_by_matching_slot_names() {
    let mut recipe = fixture("mass");
    *recipe.iter_mut().find(|x| **x == "rev1").unwrap() = "rev2".into();
    let mut args = binding();
    args.push("--design".into());
    args.extend(recipe);
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 2);
    assert!(output.output.contains("different formulation identity"));
    assert!(output.output.contains("next_actions"));
}

#[test]
fn typed_refusals_cover_moisture_accounting_duplicate_slots_sources_and_argument_bounds() {
    let args = binding();
    let mut cases = vec![];
    let mut missing = args.clone();
    missing.truncate(
        missing
            .iter()
            .position(|x| x == "--residual-water-g")
            .unwrap(),
    );
    cases.push((missing, "residual moisture"));
    let mut duplicate = args.clone();
    duplicate.extend(words(&["--exclude", "poly", "second accounting"]));
    cases.push((duplicate, "duplicate PU declaration"));
    let mut source = args.clone();
    *source.last_mut().unwrap() = String::new();
    cases.push((source, "source"));
    let mut kind = args.clone();
    *kind
        .iter_mut()
        .find(|v| v.as_str() == "measurement")
        .unwrap() = "verified".into();
    cases.push((kind, "source kind"));
    let mut wrong = args.clone();
    wrong.extend(words(&["--batch-g", "100"]));
    cases.push((wrong, "only once"));
    let mut huge = args;
    *huge.last_mut().unwrap() = "x".repeat(2049);
    cases.push((huge, "input envelope"));
    for (mut args, reason) in cases {
        args.push("--design".into());
        args.extend(fixture("mass"));
        let out = cli::execute(&args);
        assert_eq!(out.exit_code, 2);
        assert!(out.output.contains(reason), "{}", out.output);
        assert!(out.output.contains("next_actions"));
        assert!(!out.output.contains('\n'));
    }
}

#[test]
fn acid_accounting_is_explicit_and_exclusions_retain_their_rationale() {
    let mut args = binding();
    let source = args.iter_mut().find(|v| v.as_str() == "--oh").unwrap();
    *source = "--acid".into();
    let excluded = run(args.clone(), fixture("mass"));
    *args.iter_mut().find(|v| v.as_str() == "exclude").unwrap() = "count".into();
    let counted = run(args, fixture("mass"));
    assert!(excluded.contains("\"required_isocyanate_mass\":{\"lo\":\"40000/3603\""));
    assert!(counted.contains("\"required_isocyanate_mass\":{\"lo\":\"43603/3603\""));
    let mut args = binding();
    let start = args.iter().position(|v| v == "--oh").unwrap();
    args.splice(
        start..start + 6,
        words(&["--exclude", "poly", "fixture rationale"]),
    );
    let out = run(args, fixture("mass"));
    assert!(out.contains("\"exclusions\":{\"poly\":\"fixture rationale\"}"));
}

#[test]
fn help_exposes_binding_and_design_flags() {
    let out = cli::execute(&words(&["--help"]));
    assert_eq!(out.exit_code, 0);
    assert!(out.output.contains("fchem.bound-pu.help.v1"));
    assert!(out.output.contains("--expect-formulation"));
    assert!(out.output.contains("--whole-feed"));
}

#[test]
fn a_polymer_property_binding_stays_with_its_declared_population() {
    let recipe = |mw| {
        words(&[
            "--basis",
            "mass",
            "--polymer-slot",
            "poly",
            "10",
            "polyol",
            "A",
            "feed",
            "*CCO*",
            "1000",
            mw,
            "number",
            "fixture",
            "illustrative",
            "unknown",
            "--slot",
            "iso",
            "10",
            "isocyanate",
            "B",
            "feed",
            "fixture",
            "iso",
            "r1",
            &"ab".repeat(32),
            "T-QUARANTINE",
            "--molecule-slot",
            "water",
            "1",
            "water",
            "A",
            "feed",
            "O",
            "--nonvolatile",
            "poly",
            "1",
            "--nonvolatile",
            "iso",
            "1",
            "--nonvolatile",
            "water",
            "0",
            "--whole-feed",
            "--mix",
            "feed",
            "60",
            "30",
        ])
    };
    let design_args = recipe("1500");
    let (spec, _) = design::parse(&design_args).unwrap();
    let mut properties = binding();
    properties[1] = spec.id().unwrap().display();
    let output = run(properties.clone(), design_args);
    assert!(output.contains(r#""dispersity":"3/2""#));
    assert!(output.contains(r#""fraction_of_feed":"20/21""#));
    assert!(output.contains(r#""required_isocyanate_mass":{"lo":"43603/3603""#));
    properties.push("--design".into());
    properties.extend(recipe("1600"));
    let refused = cli::execute(&properties);
    assert_eq!(refused.exit_code, 2);
    assert!(refused.output.contains("different formulation identity"));
}

#[test]
fn contradictory_water_identity_refuses_even_when_the_binding_matches() {
    let mut recipe = fixture("mass");
    let start = recipe.iter().position(|v| v == "water").unwrap() - 1;
    recipe.splice(
        start..start + 11,
        words(&["--molecule-slot", "water", "1", "water", "A", "feed", "C"]),
    );
    let mut args = binding();
    let id = args
        .iter()
        .position(|v| v == "--expect-formulation")
        .unwrap()
        + 1;
    args[id] = design::parse(&recipe).unwrap().0.id().unwrap().display();
    args.push("--design".into());
    args.extend(recipe);
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 2);
    assert!(
        result
            .output
            .contains("ordinary H2O molecule required by PU-CONV-1")
    );
}
