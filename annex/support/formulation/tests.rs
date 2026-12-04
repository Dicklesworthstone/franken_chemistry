use super::*;
use fchem_formulation::route::ProcessRoute;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn command(route: &[&str]) -> Vec<String> {
    let mut arguments = words(&[
        "--basis",
        "mass",
        "--molecule-slot",
        "water",
        "1",
        "water",
        "batch",
        "feed",
        "O",
    ]);
    arguments.extend(words(route));
    arguments
}

#[test]
fn unsupported_mix_fields_change_transcript_without_fabricating_core_ids() {
    let a = command(&["--whole-feed", "--mix", "feed", "60", "300"]);
    let b = command(&["--whole-feed", "--mix", "feed", "60", "301"]);
    let (recipe_a, route_a) = parse(&a).unwrap();
    let (recipe_b, route_b) = parse(&b).unwrap();
    assert_eq!(recipe_a.id(), recipe_b.id());
    assert_ne!(route_a.transcript_hash(), route_b.transcript_hash());
    assert!(route_a.current_route().is_none());
    let output = execute(&a);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(
        output
            .output
            .contains(r#""route":{"id":null,"unavailable_reason":"#)
    );
    assert!(
        output
            .output
            .contains(r#""candidate":{"id":null,"formulation":"fchem:formulation:"#)
    );
    assert!(output.output.contains(r#""speed_rpm":"300""#));
    assert!(
        output
            .output
            .contains(r#""flag":"--mix","arguments":["feed","60","300"]"#)
    );
    assert!(output.output.contains("fchem.annex-route-transcript.v1"));
}

#[test]
fn representable_cure_uses_the_actual_core_codec_and_candidate() {
    let arguments = command(&["--whole-feed", "--cure", "feed", "60", "300", "0.5"]);
    let (recipe, route) = parse(&arguments).unwrap();
    let core = ProcessRoute::parse(&["cure 60 s 300 K 0.5 RH"]).unwrap();
    assert_eq!(route.current_route().unwrap().id(), core.id());
    let expected = CandidateDesign::new(recipe.id(), core.id());
    let output = execute(&arguments);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(output.output.contains(&expected.id().display()));
    let changed = command(&["--whole-feed", "--cure", "feed", "60", "301", "0.5"]);
    assert_ne!(
        parse(&changed).unwrap().1.current_route().unwrap().id(),
        core.id()
    );
}

#[test]
fn interpolation_and_package_binding_stay_explicit() {
    let linear = command(&[
        "--whole-feed",
        "--cure-profile",
        "feed",
        "linear",
        "2",
        "0",
        "300",
        "0.5",
        "60",
        "320",
        "0.6",
    ]);
    let previous = command(&[
        "--whole-feed",
        "--cure-profile",
        "feed",
        "previous",
        "2",
        "0",
        "300",
        "0.5",
        "60",
        "320",
        "0.6",
    ]);
    let linear = parse(&linear).unwrap().1;
    let previous = parse(&previous).unwrap().1;
    assert!(linear.current_route().is_some());
    assert!(previous.current_route().is_none());
    assert_ne!(linear.transcript_hash(), previous.transcript_hash());
    let packages = parse(&command(&[
        "--package",
        "batch",
        "--cure",
        "batch",
        "60",
        "300",
        "0.5",
    ]))
    .unwrap()
    .1;
    assert!(packages.current_route().is_none());
    assert!(packages.json().contains(r#""input_binding":"packages""#));
    assert!(
        parse(&command(&[
            "--package",
            "invented",
            "--cure",
            "invented",
            "60",
            "300",
            "0.5"
        ]))
        .is_err()
    );
}

#[test]
fn foam_requires_the_complete_positive_mass_stream() {
    let merged = command(&[
        "--whole-feed",
        "--split",
        "feed",
        "2",
        "a",
        "0.4",
        "b",
        "0.6",
        "--merge",
        "batch",
        "2",
        "a",
        "b",
        "--foam",
        "batch",
        "60",
        "101325",
    ]);
    let (recipe, route) = parse(&merged).unwrap();
    assert_eq!(route.whole_batch_foam_step(&recipe).unwrap(), (2, "batch"));
    let branch = command(&[
        "--whole-feed",
        "--split",
        "feed",
        "2",
        "a",
        "0.4",
        "b",
        "0.6",
        "--foam",
        "a",
        "60",
        "101325",
    ]);
    let (recipe, route) = parse(&branch).unwrap();
    assert!(route.whole_batch_foam_step(&recipe).is_err());
    let reused = command(&[
        "--whole-feed",
        "--split",
        "feed",
        "2",
        "a",
        "0.4",
        "b",
        "0.6",
        "--merge",
        "feed",
        "2",
        "a",
        "b",
        "--foam",
        "feed",
        "60",
        "101325",
    ]);
    assert!(parse(&reused).is_err());
    let bad_sum = command(&[
        "--whole-feed",
        "--split",
        "feed",
        "2",
        "a",
        "0.4",
        "b",
        "0.5",
    ]);
    assert!(parse(&bad_sum).is_err());
}

#[test]
fn unsupported_composition_is_refused_instead_of_discarded() {
    let mut partial = command(&["--whole-feed", "--foam", "feed", "60", "101325"]);
    partial.extend(words(&["--nonvolatile", "water", "0.5"]));
    let refused = execute(&partial);
    assert_eq!(refused.exit_code, 2);
    assert!(refused.output.contains("partial nonvolatile fractions"));
    let legacy_polymer = words(&[
        "--basis",
        "mass",
        "--polymer-slot",
        "poly",
        "1",
        "polyol",
        "batch",
        "feed",
        "[*]CCO[*]",
        "1000",
        "1200",
        "number",
        "example",
        "none",
        "unknown",
    ]);
    let refused = execute(&legacy_polymer);
    assert_eq!(refused.exit_code, 2);
    assert!(refused.output.contains("FCHEM-ID-MISSING-AXIS"));
    assert!(
        refused
            .output
            .contains("No distribution is inferred from moments")
    );
}

#[test]
fn an_opaque_water_grade_keeps_its_declared_identity() {
    let digest = "ab".repeat(32);
    let arguments = words(&[
        "--basis",
        "mass",
        "--slot",
        "water",
        "1",
        "water",
        "batch",
        "feed",
        "supplier",
        "water-grade",
        "rev1",
        &digest,
        "T-QUARANTINE",
        "--whole-feed",
        "--foam",
        "feed",
        "60",
        "101325",
    ]);
    let (recipe, _) = parse(&arguments).unwrap();
    assert!(matches!(
        recipe.slots()["water"].ingredient(),
        IngredientRef::OpaqueGrade(_)
    ));
}
