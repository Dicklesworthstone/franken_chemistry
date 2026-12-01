#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/foam.rs"]
mod cli;
use cli::bound_pu::design;
use fchem_elements::Rational;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

// Plan §31.6. The pMDI command is fixed at the printed nominal dose; it is
// never recomputed to chase a target when a property specification widens.
fn design_args() -> Vec<String> {
    let mut args = words(&["--basis", "pphp", "--reference", "a", "--reference", "b"]);
    for (name, mass, role) in [
        ("a", "70", "polyol"),
        ("b", "30", "polyol"),
        ("water", "1.8", "water"),
        ("deoa", "0.5", "crosslinker"),
        ("surf", "1", "surfactant"),
        ("cat", "0.3", "catalyst"),
        ("iso", "45.7285", "isocyanate"),
    ] {
        args.extend(words(&[
            "--slot",
            name,
            mass,
            role,
            "batch",
            "feed",
            "fixture",
            name,
            "illustrative",
            &"ab".repeat(32),
            "T-QUARANTINE",
        ]));
    }
    args.extend(words(&[
        "--pcm-slot",
        "mpcm",
        "15",
        "pcm-capsule",
        "batch",
        "feed",
        "0.8",
        "0.9",
        "grade",
        "fixture",
        "core",
        "illustrative",
        &"cd".repeat(32),
        "T-QUARANTINE",
        "grade",
        "fixture",
        "shell",
        "illustrative",
        &"de".repeat(32),
        "T-QUARANTINE",
        "--whole-feed",
        "--foam",
        "feed",
        "60",
        "101325",
    ]));
    args
}

fn command(ranged: bool, retained: &str, escaped: &str) -> Vec<String> {
    let recipe = design_args();
    let id = design::parse(&recipe).unwrap().0.id().unwrap().display();
    let (nco, oh_a, oh_b) = if ranged {
        (["30.5", "31.5"], ["54", "58"], ["160", "180"])
    } else {
        (["31", "31"], ["56", "56"], ["170", "170"])
    };
    let mut args = words(&[
        "--water-reaction",
        "exhaust-limiting-reagent",
        "--loss-model",
        "co2-only",
        "--retained-co2-fraction",
        retained,
        retained,
        "illustrative",
        "retention premise",
        "--point",
        escaped,
        "0.85",
        "--bound-pu",
        "--expect-formulation",
        &id,
        "--batch-g",
        "164.3285",
        "--index",
        "90",
        "--acid-convention",
        "exclude",
        "--nco",
        "iso",
        nco[0],
        nco[1],
        "illustrative",
        "31.6 pMDI",
        "--oh",
        "a",
        oh_a[0],
        oh_a[1],
        "illustrative",
        "31.6 triol",
        "--oh",
        "b",
        oh_b[0],
        oh_b[1],
        "illustrative",
        "31.6 visco",
        "--active-h",
        "deoa",
        "5257/150",
        "5257/150",
        "illustrative",
        "105.14 g/mol, three sites",
        "--exclude",
        "cat",
        "no active hydrogen assumed",
        "--exclude",
        "surf",
        "no active hydrogen assumed",
        "--exclude",
        "mpcm",
        "intact inert capsules assumed",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "dry except commanded water",
        "--design",
    ]);
    args.extend(recipe);
    args
}

fn rebind(args: &mut [String]) {
    let start = args.iter().position(|value| value == "--design").unwrap() + 1;
    let id = design::parse(&args[start..])
        .unwrap()
        .0
        .id()
        .unwrap()
        .display();
    let expected = args
        .iter()
        .position(|value| value == "--expect-formulation")
        .unwrap()
        + 1;
    args[expected] = id;
}

fn assert_success(args: &[String]) -> String {
    let value = cli::execute(args);
    assert_eq!(value.exit_code, 0, "{}", value.output);
    assert!(!value.output.contains('\n'));
    value.output
}

#[test]
fn section_31_6_fixed_and_interval_properties_reach_the_joint_foam_result() {
    let fixed = assert_success(&command(false, "0", "4"));
    let ranged = assert_success(&command(true, "0", "4"));
    // Independently computed exact endpoints. At fixed grade declarations the
    // escape range is 3.57236..4.39724 g. The full grade envelope gives 3.28005..4.39724 g.
    for (output, gas_min, core_min) in [
        (
            &fixed,
            "72279195812431859/20232916600400000",
            "242794999204800000/3252565639756399541",
        ),
        (
            &ranged,
            "132729820561144529/40465833200800000",
            "161863332803200000/2172319950192172757",
        ),
    ] {
        assert!(output.contains(&format!(
            r#""escaped_co2":{{"lo":"{gas_min}","hi":"132027/30025","unit":"g"}}"#
        )));
        assert!(output.contains(&format!(
            r#""core_fraction":{{"lo":"{core_min}","hi":"32427000/384154897","unit":"1"}}"#
        )));
        assert!(output.contains(
            r#""status":"Exact","denominator_lower_g":"384154897/2402000","residual_gap":"0""#
        ));
        assert!(output.contains(r#""core_mass_g":"51/4","shell_mass_g":"9/4""#));
        assert!(output.contains(r#""law":null"#));
    }
    // Two property specifications, one commanded recipe and the same realization.
    assert_eq!(
        fixed.split_once(r#""point":"#).unwrap().1,
        ranged.split_once(r#""point":"#).unwrap().1
    );
}

#[test]
fn full_retention_preserves_feed_mass_and_rejects_escape_at_the_same_point() {
    let all = assert_success(&command(false, "1", "0"));
    let expected: Rational = "164.3285".parse().unwrap();
    assert!(all.contains(&format!(r#""final_mass_g":"{expected}""#)));
    assert!(all.contains(r#""escaped_co2":{"lo":"0","hi":"0","unit":"g"}"#));
    let invalid = cli::execute(&command(false, "1", "4"));
    assert_eq!(invalid.exit_code, 2, "{}", invalid.output);
    assert!(invalid.output.contains("next_actions"));
}

#[test]
fn foam_cli_requires_explicit_premises_and_preserves_the_pinned_identity() {
    let args = command(false, "0", "4");
    let mut missing = args.clone();
    missing.drain(..2);
    let mut duplicate = words(&["--loss-model", "co2-only"]);
    duplicate.extend(args.clone());
    let mut stale = args.clone();
    let revision = stale
        .iter_mut()
        .find(|value| value.as_str() == "shell")
        .unwrap();
    *revision = "revised shell".into();
    let mut wrong_role = args.clone();
    *wrong_role
        .iter_mut()
        .find(|value| value.as_str() == "pcm-capsule")
        .unwrap() = "filler".into();
    // Rebind explicitly so this exercises the role check independently of the identity check.
    rebind(&mut wrong_role);
    for invalid in [
        missing,
        duplicate,
        stale,
        wrong_role,
        command(false, "1.01", "0"),
    ] {
        let result = cli::execute(&invalid);
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains("next_actions"));
    }
}

#[test]
fn ordinary_foam_without_capsules_closes_the_non_capsule_mass() {
    let mut args = command(false, "1", "0");
    let start = args.iter().position(|value| value == "--pcm-slot").unwrap();
    let end = args
        .iter()
        .position(|value| value == "--whole-feed")
        .unwrap();
    args.drain(start..end);
    let mpcm = args.iter().position(|value| value == "mpcm").unwrap();
    args.drain(mpcm - 1..mpcm + 2);
    let batch = args.iter().position(|value| value == "--batch-g").unwrap() + 1;
    args[batch] = "149.3285".into();
    let share = args.iter().position(|value| value == "--point").unwrap() + 2;
    args[share] = "0".into();
    rebind(&mut args);
    let output = assert_success(&args);
    assert!(output.contains(r#""capsule_slot":null"#));
    assert!(
        output.contains(r#""core_mass_g":"0","shell_mass_g":"0","matrix_mass_g":"298657/2000""#)
    );
    assert!(output.contains(r#""matrix_fraction":"1""#));
}

#[test]
fn reaction_point_shares_one_allocation_and_retention_across_gas_and_article() {
    let mut args = command(true, "1/4", "4");
    let i = args.iter().position(|value| value == "--point").unwrap();
    args.splice(
        i..i + 3,
        words(&[
            "--reaction-point",
            "240/1201",
            "1475029/8426971",
            "2835167/8403400",
            "0.09",
            "1/4",
            "0.85",
        ]),
    );
    let result = assert_success(&args);
    assert!(result.contains(r#""escaped_co2_g":"1188243/400000","capsule_core_share":"17/20","final_mass_g":"64543157/400000""#));
    assert!(result.contains(r#""generated_co2_g":"396081/100000","retained_co2_g":"396081/400000","escaped_co2_g":"1188243/400000""#));

    let mut with_dsc = words(&["--dsc-point-j-g-core", "190"]);
    with_dsc.extend(calorimetry(args.clone(), "J/g-core", "core"));
    let thermal = assert_success(&with_dsc);
    let specific = "4845/2"
        .parse::<Rational>()
        .unwrap()
        .checked_div("64543157/400000".parse().unwrap())
        .unwrap();
    assert!(thermal.contains(&format!(
        r#""total_batch_j":"4845/2","j_per_g_final_article":"{specific}""#
    )));

    // A point within the marginal extent projection can still be impossible
    // for this specific selection of water, nonwater demand and supplied NCO.
    args[i + 4] = "0.08".into();
    let bad = cli::execute(&args);
    assert_eq!(bad.exit_code, 2);
    assert!(bad.output.contains("extent is infeasible"));
    args.splice(i..i, words(&["--point", "3", "0.85"]));
    assert!(cli::execute(&args).output.contains("may occur only once"));
}

fn calorimetry(mut args: Vec<String>, basis: &str, grade: &str) -> Vec<String> {
    let mut card = words(&[
        "--core-dsc",
        basis,
        "180",
        "200",
        "synthetic DSC control",
        "test scan 7",
        &"ef".repeat(32),
        "T-QUARANTINE",
        "melting",
        "10",
        "2",
        "synthetic second heating",
        "grade",
        "fixture",
        grade,
        "illustrative",
        &"cd".repeat(32),
        "T-QUARANTINE",
    ]);
    card.append(&mut args);
    card
}

#[test]
fn matching_core_card_supplies_thermal_budget_and_keeps_gas_loss_out_of_batch_joules() {
    let mut args = words(&["--dsc-point-j-g-core", "190"]);
    args.extend(calorimetry(command(false, "0", "4"), "J/g-core", "core"));
    let escaped = assert_success(&args);
    assert!(escaped.contains(r#""observable":"full-transition latent energy magnitude""#));
    assert!(escaped.contains(r#""source":"synthetic DSC control""#));
    assert!(escaped.contains(r#""total_batch":{"lo":"2160","hi":"2700","unit":"J"}"#));
    assert!(escaped.contains(r#""total_batch_j":"4845/2""#));
    let expected_density = "4845/2"
        .parse::<Rational>()
        .unwrap()
        .checked_div("160.3285".parse().unwrap())
        .unwrap();
    assert!(escaped.contains(&format!(r#""j_per_g_final_article":"{expected_density}""#)));
    let retained = assert_success(&calorimetry(command(false, "1", "0"), "J/g-core", "core"));
    assert!(retained.contains(r#""total_batch":{"lo":"2160","hi":"2700","unit":"J"}"#));
    assert!(retained.contains(r#""point":null"#));
    assert!(assert_success(&command(false, "1", "0")).contains(r#""latent_budget":null"#));
}

#[test]
fn thermal_budget_refuses_wrong_sample_basis_and_out_of_support_witnesses() {
    for (basis, grade) in [("J/g-capsule", "core"), ("J/g-core", "shell")] {
        let failure = cli::execute(&calorimetry(command(false, "0", "4"), basis, grade));
        assert_eq!(failure.exit_code, 2, "{}", failure.output);
        assert!(failure.output.contains("next_actions"));
    }
    let mut invalid = words(&["--dsc-point-j-g-core", "201"]);
    invalid.extend(calorimetry(command(false, "0", "4"), "J/g-core", "core"));
    assert_eq!(cli::execute(&invalid).exit_code, 2);
    let mut no_card = words(&["--dsc-point-j-g-core", "190"]);
    no_card.extend(command(false, "0", "4"));
    assert_eq!(cli::execute(&no_card).exit_code, 2);
}

#[test]
fn foam_result_belongs_to_one_operation_receiving_the_entire_batch() {
    let mut args = command(false, "0", "4");
    let pos = args.iter().position(|x| x == "--foam").unwrap();
    args.truncate(pos);
    for invalid_route in [
        words(&["--mix", "feed", "60", "10"]),
        words(&[
            "--split", "feed", "2", "left", "1/2", "right", "1/2", "--foam", "left", "60", "101325",
        ]),
        words(&[
            "--foam", "feed", "60", "101325", "--foam", "feed", "60", "101325",
        ]),
    ] {
        let mut invalid = args.clone();
        invalid.extend(invalid_route);
        let outcome = cli::execute(&invalid);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        assert!(outcome.output.contains("foaming operation"));
    }
    args.extend(words(&[
        "--split", "feed", "2", "left", "1/2", "right", "1/2", "--merge", "merged", "2", "left",
        "right", "--foam", "merged", "60", "101325", "--split", "merged", "2", "coupon", "1/2",
        "reserve", "1/2",
    ]));
    let output = assert_success(&args);
    assert!(output.contains(r#""modeled_step":{"operation_index_zero_based":2,"stream":"merged","mass_basis":"whole batch at foaming"}"#));
}

#[test]
fn whole_batch_route_checks_positive_mass_across_declared_package_streams() {
    let mut args = command(false, "0", "4");
    let stop = args.iter().position(|s| s == "--whole-feed").unwrap();
    args.truncate(stop);
    args.extend(words(&[
        "--slot",
        "reserve",
        "0",
        "filler",
        "spare",
        "feed",
        "fixture",
        "unused",
        "revision",
        &"ab".repeat(32),
        "T-QUARANTINE",
        "--package",
        "batch",
        "--package",
        "spare",
        "--foam",
        "batch",
        "60",
        "101325",
    ]));
    rebind(&mut args);
    let result = assert_success(&args);
    assert!(result.contains(r#""stream":"batch","mass_basis":"whole batch at foaming""#));
    let amount = args.iter().position(|s| s == "reserve").unwrap() + 1;
    args[amount] = "1".into();
    rebind(&mut args);
    let invalid = cli::execute(&args);
    assert_eq!(invalid.exit_code, 2);
    assert!(
        invalid
            .output
            .contains("does not receive the whole positive-mass batch")
    );
}
