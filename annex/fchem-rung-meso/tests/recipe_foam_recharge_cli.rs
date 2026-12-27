#![forbid(unsafe_code)]
#[path = "support/weighed_record.rs"]
mod weighed_record;

use fchem_rung_meso::cli::recipe_foam_recharge as cli;

use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::RecipeDecl;

const RECIPE: &str = include_str!(
    "../../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml"
);

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn append(arguments: &mut Vec<String>, values: &[&str]) {
    arguments.extend(words(values));
}

fn at(arguments: &[String], flag: &str) -> usize {
    arguments.iter().position(|value| value == flag).unwrap()
}

fn hazard_at(arguments: &[String], stage: &str, class: &str) -> usize {
    arguments
        .windows(3)
        .position(|row| row[0] == "--hazard" && row[1] == stage && row[2] == class)
        .unwrap()
}

fn remove(arguments: &mut Vec<String>, flag: &str, count: usize) -> Vec<String> {
    let index = at(arguments, flag);
    arguments.drain(index..index + count + 1).collect()
}

fn insert_before(arguments: &mut Vec<String>, flag: &str, values: Vec<String>) {
    let index = at(arguments, flag);
    arguments.splice(index..index, values);
}

fn command() -> Vec<String> {
    let recipe = RecipeDecl::from_toml(RECIPE).unwrap().compile().unwrap();
    let capsule = recipe.spec.slots()["mpcm"].ingredient().id().display();
    let path = format!(
        "{}/../../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut args = words(&[
        "--population-binding",
        "mpcm",
        &capsule,
        "2",
        "SYNTHETIC excised foam after complete initial remelt",
        "SYNTHETIC transfer of the same full-transition melting reference to both classes and recharge cycle 2; no acquired evidence",
        "--thermal-reduction",
        "core",
        "290",
        "300",
        "0",
        "30000",
        "0.01",
        "0.01",
        "SYNTHETIC prescribed core temperature; ratios cover the whole history and all stage transitions",
        "--feedback-ratio",
        "0.001",
        "0.002",
        "illustrative",
        "SYNTHETIC small latent feedback",
        "--relaxation-ratio",
        "0.001",
        "0.002",
        "illustrative",
        "SYNTHETIC fast relaxation at the actual boundary",
    ]);
    for (name, radius) in [("large", "0.000005"), ("small", "0.000001")] {
        append(
            &mut args,
            &[
                "--class",
                name,
                "1/2",
                radius,
                radius,
                "illustrative",
                "SYNTHETIC exact spherical radius",
                "SYNTHETIC same core and shell; no nucleant; initially fully remelted; no later remelt",
                "--growth-linear",
                name,
                "90",
                "90",
                "illustrative",
                "SYNTHETIC fixed growth duration",
                "290",
                "300",
            ],
        );
    }
    for (stage, temperature, rate) in [("warm", "296", "1/120"), ("cool", "294", "1/30")] {
        append(
            &mut args,
            &[
                "--stage",
                stage,
                "60",
                "60",
                "illustrative",
                "SYNTHETIC exact stage timing",
                temperature,
                temperature,
                "illustrative",
                "SYNTHETIC imposed core-temperature support",
            ],
        );
        for class in ["large", "small"] {
            append(
                &mut args,
                &[
                    "--hazard",
                    stage,
                    class,
                    "0.000005",
                    "290",
                    "300",
                    "0.000001",
                    "0.000005",
                    rate,
                    rate,
                    "illustrative",
                    "SYNTHETIC stage volume hazard at reference radius",
                    "0",
                    "0",
                    "illustrative",
                    "SYNTHETIC absent surface contribution",
                    "0",
                    "0",
                    "illustrative",
                    "SYNTHETIC absent nucleant contribution",
                ],
            );
        }
    }
    append(
        &mut args,
        &[
            "--foam",
            "--core-dsc",
            "J/g-core",
            "180",
            "190",
            "SYNTHETIC DSC API control; no physical measurement was acquired",
            "synthetic melting scan 1",
            &"ef".repeat(32),
            "T-QUARANTINE",
            "melting",
            "10",
            "2",
            "SYNTHETIC second heating",
            "molecule",
            "CCCCCCCCCCCCCCCCCC",
            "--water-reaction",
            "exhaust-limiting-reagent",
            "--loss-model",
            "co2-only",
            "--retained-co2-fraction",
            "1/5",
            "2/5",
            "illustrative",
            "SYNTHETIC retained CO2 support",
            "--whole-batch-at-foam",
            "3",
            "SYNTHETIC all feed present at original free-rise step; group topology remains unresolved",
            "--bound-pu",
            "--recipe",
            &path,
            "--batch-g",
            &recipe.spec.basis_total("feed").unwrap().to_string(),
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "SYNTHETIC additional moisture explicitly zero",
            "--exclude",
            "surfactant",
            "SYNTHETIC no active hydrogen; mass retained",
            "--exclude",
            "catalysts",
            "SYNTHETIC no active hydrogen; mass retained",
            "--exclude",
            "mpcm",
            "SYNTHETIC conserved nonreactive capsule stream",
        ],
    );
    args
}

fn range(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(lo.parse().unwrap(), hi.parse().unwrap()).unwrap()
}

fn close(a: Interval, b: Interval) {
    assert!((a.lo() - b.lo()).abs() < 1e-12, "{a:?}, {b:?}");
    assert!((a.hi() - b.hi()).abs() < 1e-12, "{a:?}, {b:?}");
}

fn refusal(arguments: &[String]) -> String {
    let result = cli::execute(arguments);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert_eq!(result.output.lines().count(), 1);
    assert!(result.output.contains(r#""schema":"fchem.refusal.v1""#));
    assert!(result.output.contains(r#""next_actions":["#));
    result.output
}

#[test]
fn complete_recipe_capsule_identity_sources_and_physical_inventory_reach_every_stage() {
    let recipe = RecipeDecl::from_toml(RECIPE).unwrap().compile().unwrap();
    let args = command();
    let prepared = cli::prepare(&args).unwrap();
    let inventory = prepared.result.inventory();
    assert_eq!(inventory.binding().expected_formulation, recipe.spec.id());
    assert_eq!(
        inventory.binding().expected_capsule,
        recipe.spec.slots()["mpcm"].ingredient().id()
    );
    assert_eq!(inventory.gas(), &prepared.foam.gas);
    assert_eq!(inventory.composition(), &prepared.foam.composition);
    assert_eq!(
        inventory.gas().bound().batch_mass_g(),
        recipe.spec.basis_total("feed").unwrap()
    );
    assert_eq!(
        inventory.composition().capsule_mass_g(),
        Rational::integer(15)
    );
    assert_eq!(
        inventory.composition().capsule_core_share(),
        range("4/5", "9/10")
    );
    // Independent accounting: 15 g capsules × [0.8, 0.9] core × [180, 190] J/g-core.
    // Counting shell or inert matrix as latent material would fail this control.
    assert_eq!(
        inventory.full_melting_budget().total_batch_j,
        range("2160", "2565")
    );
    assert!(inventory.full_melting_budget().per_final_g_j.hi() < Rational::integer(20));
    assert_eq!(prepared.result.recharge().traces().len(), 2);
    assert_eq!(prepared.result.capacities().len(), 2);
    for (index, trace) in prepared.result.recharge().traces().iter().enumerate() {
        assert_eq!(trace.elapsed_s, Rational::integer((index as i128 + 1) * 60));
        assert_eq!(trace.classes.len(), 2);
        assert!(trace.uncrystallized_fraction.lo() > 0.0);
        let capacity = &prepared.result.capacities()[index];
        assert!(capacity.available_total_j.lo() > 0.0);
        assert!(capacity.capacity_balance_residual_j.lo() <= 0.0);
        assert!(capacity.capacity_balance_residual_j.hi() >= 0.0);
    }
    assert!(!prepared.result.admitted());
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert_eq!(result.output, cli::execute(&args).output);
    assert_eq!(result.output.lines().count(), 1);
    for retained in [
        recipe.spec.id().display(),
        recipe.route.as_ref().unwrap().id().display(),
        recipe.candidate().unwrap().id().display(),
        r#""schema":"fchem.recipe-foam-recharge.v1""#.to_owned(),
        r#""input_mode":"recipe-file""#.to_owned(),
        r#""topology_verified":false"#.to_owned(),
        r#""weighed":false"#.to_owned(),
        r#""model_status":"Estimated""#.to_owned(),
        r#""admitted":false"#.to_owned(),
        r#""grants":[]"#.to_owned(),
        r#""source_documents_verified":false"#.to_owned(),
        r#""integrity_status":"unidentified""#.to_owned(),
        r#""physical_recharge_claim":"Indeterminate""#.to_owned(),
        "ILLUSTRATIVE-ETHER-TRIOL-56".to_owned(),
        "SYNTHETIC DSC API control; no physical measurement was acquired".to_owned(),
        "SYNTHETIC retained CO2 support".to_owned(),
        "SYNTHETIC fixed growth duration".to_owned(),
        "SYNTHETIC stage volume hazard at reference radius".to_owned(),
        "SYNTHETIC absent surface contribution".to_owned(),
        "SYNTHETIC absent nucleant contribution".to_owned(),
        "J/g-final-article".to_owned(),
    ] {
        assert!(result.output.contains(&retained), "missing {retained}");
    }
}

#[test]
fn physical_batch_scaling_changes_extensive_capacity_without_changing_the_recipe_or_fractions() {
    let args = command();
    let baseline = cli::prepare(&args).unwrap();
    let mut doubled = args.clone();
    let batch = at(&doubled, "--batch-g");
    doubled[batch + 1] = doubled[batch + 1]
        .parse::<Rational>()
        .unwrap()
        .checked_mul(Rational::integer(2))
        .unwrap()
        .to_string();
    let doubled = cli::prepare(&doubled).unwrap();
    let a = baseline.result.inventory();
    let b = doubled.result.inventory();
    assert_eq!(a.binding(), b.binding());
    assert_eq!(a.population(), b.population());
    assert_eq!(
        a.composition().formulation_id(),
        b.composition().formulation_id()
    );
    assert_eq!(
        b.composition().capsule_mass_g(),
        a.composition()
            .capsule_mass_g()
            .checked_mul(Rational::integer(2))
            .unwrap()
    );
    assert_eq!(
        b.full_melting_budget().total_batch_j,
        a.full_melting_budget()
            .total_batch_j
            .checked_mul(RationalInterval::point(Rational::integer(2)))
            .unwrap()
    );
    assert_eq!(
        a.full_melting_budget().per_final_g_j,
        b.full_melting_budget().per_final_g_j
    );
    assert_eq!(baseline.result.recharge(), doubled.result.recharge());
    for (a, b) in baseline
        .result
        .capacities()
        .iter()
        .zip(doubled.result.capacities())
    {
        close(a.available_j_per_final_g, b.available_j_per_final_g);
        close(
            a.available_total_j * Interval::point(2.0),
            b.available_total_j,
        );
    }
}

#[test]
fn co2_loss_changes_the_final_article_denominator_without_making_or_losing_pcm_capacity() {
    let mut retained = command();
    let flag = at(&retained, "--retained-co2-fraction");
    retained[flag + 1] = "1".into();
    retained[flag + 2] = "1".into();
    let mut escaped = retained.clone();
    escaped[flag + 1] = "0".into();
    escaped[flag + 2] = "0".into();
    let retained = cli::prepare(&retained).unwrap();
    let escaped = cli::prepare(&escaped).unwrap();
    let a = retained.result.inventory();
    let b = escaped.result.inventory();
    assert_eq!(
        a.full_melting_budget().total_batch_j,
        b.full_melting_budget().total_batch_j
    );
    assert_eq!(
        a.composition().capsule_mass_g(),
        b.composition().capsule_mass_g()
    );
    assert_eq!(
        a.composition().marginals().unwrap().final_mass_g,
        RationalInterval::point(a.composition().feed_mass_g())
    );
    assert!(b.composition().marginals().unwrap().final_mass_g.hi() < a.composition().feed_mass_g());
    assert!(
        b.full_melting_budget().per_final_g_j.lo() > a.full_melting_budget().per_final_g_j.lo()
    );
    assert!(
        b.full_melting_budget().per_final_g_j.hi() > a.full_melting_budget().per_final_g_j.hi()
    );
    close(
        retained.result.final_capacity().available_total_j,
        escaped.result.final_capacity().available_total_j,
    );
}

#[test]
fn stage_order_changes_growth_history_without_resetting_survival_or_inventory() {
    let normal = command();
    let mut reversed = normal.clone();
    let warm = remove(&mut reversed, "--stage", 9);
    let cool = remove(&mut reversed, "--stage", 9);
    insert_before(&mut reversed, "--foam", cool);
    insert_before(&mut reversed, "--foam", warm);
    let normal = cli::prepare(&normal).unwrap();
    let reversed = cli::prepare(&reversed).unwrap();
    assert_eq!(
        normal.result.inventory().composition(),
        reversed.result.inventory().composition()
    );
    assert_eq!(
        normal.result.inventory().full_melting_budget(),
        reversed.result.inventory().full_melting_budget()
    );
    let a = normal.result.recharge().final_trace();
    let b = reversed.result.recharge().final_trace();
    assert!(
        b.recovered_fraction.lo() > a.recovered_fraction.hi(),
        "earlier fast nucleation leaves more time for growth: {a:?}, {b:?}"
    );
    for (a, b) in a.classes.iter().zip(&b.classes) {
        assert_eq!(a.cumulative_hazard, b.cumulative_hazard);
        close(a.survival, b.survival);
    }
    assert_eq!(reversed.result.recharge().segments()[0].label(), "cool");
    assert_eq!(reversed.result.recharge().segments()[1].label(), "warm");
}

#[test]
fn uncertain_kinetics_and_noncrystallizing_classes_keep_their_support_and_tail() {
    let mut args = command();
    let nominal = cli::prepare(&args).unwrap();
    let large_radius = at(&args, "--class");
    args[large_radius + 3] = "0.000004".into();
    let large_growth = at(&args, "--growth-linear");
    args[large_growth + 3] = "120".into();
    let warm = hazard_at(&args, "warm", "large");
    args[warm + 8] = "1/240".into();
    args[warm + 10] = "specification".into();
    args[warm + 11] = "SYNTHETIC user-declared rate support, not authenticated".into();
    let uncertain = cli::prepare(&args).unwrap();
    let a = nominal.result.recharge().final_trace().recovered_fraction;
    let b = uncertain.result.recharge().final_trace().recovered_fraction;
    assert!(b.lo() < a.lo() && b.hi() >= a.hi() - 1e-14);
    assert_eq!(
        uncertain.result.inventory().population().classes()[0]
            .radius_m()
            .bounds(),
        range("0.000004", "0.000005")
    );
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(
        output
            .output
            .contains("SYNTHETIC user-declared rate support, not authenticated")
    );
    assert!(
        output
            .output
            .contains(r#""origin":"user-declared specification""#)
    );

    let mut inert_tail = command();
    for stage in ["warm", "cool"] {
        let card = hazard_at(&inert_tail, stage, "small");
        inert_tail[card + 8] = "0".into();
        inert_tail[card + 9] = "0".into();
    }
    let tail = cli::prepare(&inert_tail).unwrap();
    let final_trace = tail.result.recharge().final_trace();
    let small = final_trace
        .classes
        .iter()
        .find(|class| class.name == "small")
        .unwrap();
    assert_eq!(small.crystallized_fraction, Interval::point(0.0));
    assert_eq!(small.survival, Interval::point(1.0));
    assert!(final_trace.recovered_fraction.hi() < 0.5);
    assert!(final_trace.uncrystallized_fraction.lo() > 0.5);
    assert_eq!(
        tail.result.inventory().full_melting_budget(),
        nominal.result.inventory().full_melting_budget()
    );
}

#[test]
fn missing_sources_and_cards_never_fall_back_to_fixture_parameters() {
    for (flag, count) in [
        ("--population-binding", 5),
        ("--thermal-reduction", 8),
        ("--feedback-ratio", 4),
        ("--relaxation-ratio", 4),
        ("--class", 7),
        ("--growth-linear", 7),
        ("--stage", 9),
        ("--hazard", 19),
        ("--core-dsc", 13),
        ("--retained-co2-fraction", 4),
        ("--whole-batch-at-foam", 2),
        ("--residual-water-g", 4),
        ("--batch-g", 1),
    ] {
        let mut args = command();
        remove(&mut args, flag, count);
        refusal(&args);
    }
    refusal(&[]);
}

#[test]
fn stale_materials_unsupported_domains_and_ambiguous_cards_refuse() {
    for (flag, offset, value) in [
        (
            "--population-binding",
            2,
            format!("fchem:ingredient:{}", "00".repeat(32)),
        ),
        ("--population-binding", 1, "surfactant".into()),
        ("--population-binding", 4, " ".into()),
        ("--core-dsc", 8, "crystallization".into()),
        ("--core-dsc", 13, "CCCC".into()),
        ("--stage", 3, "61".into()),
        ("--stage", 6, "280".into()),
        ("--class", 2, "3/5".into()),
        ("--class", 3, "0.0000005".into()),
        ("--feedback-ratio", 2, "0.1".into()),
        ("--growth-linear", 2, "0".into()),
        ("--hazard", 1, "unknown-stage".into()),
        ("--hazard", 10, "command".into()),
    ] {
        let mut args = command();
        let index = at(&args, flag);
        args[index + offset] = value;
        refusal(&args);
    }
    for (flag, count) in [
        ("--class", 7),
        ("--stage", 9),
        ("--hazard", 19),
        ("--thermal-reduction", 8),
    ] {
        let mut args = command();
        let index = at(&args, flag);
        let duplicate = args[index..index + count + 1].to_vec();
        insert_before(&mut args, "--foam", duplicate);
        refusal(&args);
    }
    let mut args = command();
    insert_before(
        &mut args,
        "--foam",
        words(&[
            "--growth-instantaneous",
            "large",
            "SYNTHETIC conflicting law",
        ]),
    );
    refusal(&args);
}

#[test]
fn explicit_point_and_correlated_latent_conditioning_are_never_silently_discarded() {
    let args = command();
    let prepared = cli::prepare(&args).unwrap();
    let composition = prepared.result.inventory().composition();
    let escaped = composition.escaped_co2_mass_g();
    let core = composition.capsule_core_share();
    let mut point = args.clone();
    insert_before(
        &mut point,
        "--bound-pu",
        words(&["--point", &escaped.lo().to_string(), &core.lo().to_string()]),
    );
    assert!(refusal(&point).contains("cannot be silently discarded"));
    let mut joint = args;
    insert_before(
        &mut joint,
        "--bound-pu",
        words(&[
            "--joint-latent-segment",
            &escaped.lo().to_string(),
            &core.lo().to_string(),
            "180",
            &escaped.hi().to_string(),
            &core.hi().to_string(),
            "190",
            "32",
            "SYNTHETIC correlated composition and DSC support",
        ]),
    );
    assert!(refusal(&joint).contains("cannot be silently discarded"));
}

#[test]
fn option_boundaries_and_single_record_help_preserve_arbitrary_source_text() {
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert_eq!(help.output.lines().count(), 1);
    assert!(help.output.contains("fchem.recipe-foam-recharge.help.v1"));
    assert!(help.output.contains("no fixture defaults"));
    let mut args = command();
    let source = at(&args, "--growth-linear");
    args[source + 5] = "--foam".into();
    let hazard = hazard_at(&args, "warm", "large");
    args[hazard + 11] = "SYNTHETIC quote \" and newline\nsource".into();
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert_eq!(result.output.lines().count(), 1);
    assert!(result.output.contains(r#""source":"--foam""#));
    assert!(
        result
            .output
            .contains(r#"SYNTHETIC quote \" and newline\nsource"#)
    );
    refusal(&vec!["--class".to_owned(); 4097]);
    refusal(&["x".repeat(2049)]);
}

/// Prints the exact fixture argv for the real-process JSON smoke check and for
/// a reproducible documented example. Every input remains explicitly synthetic.
#[test]
fn synthetic_invocation_is_complete_and_replayable() {
    let args = command();
    let result = cli::execute(&args);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    println!(
        "SYNTHETIC_RECHARGE_ARGUMENTS={}",
        fchem_rung_meso::cli::bound_pu::design::strings(args.iter().map(String::as_str))
    );
}

#[test]
fn class_specific_stage_growth_changes_only_the_selected_class_and_its_latent_inventory() {
    let mut args = command();
    let baseline = cli::prepare(&args).unwrap();
    let override_card = words(&[
        "--stage-growth-linear",
        "cool",
        "large",
        "10",
        "10",
        "illustrative",
        "SYNTHETIC cold-stage large-class growth",
        "293",
        "295",
    ]);
    insert_before(&mut args, "--foam", override_card.clone());
    let with_growth = cli::prepare(&args).unwrap();
    let before = baseline.result.recharge().final_trace();
    let after = with_growth.result.recharge().final_trace();
    assert_eq!(before.classes[1].name, "small");
    assert_eq!(before.classes[1], after.classes[1]);
    assert!(
        after.classes[0].crystallized_fraction.lo() > before.classes[0].crystallized_fraction.hi()
    );
    assert_eq!(
        before.never_nucleated_fraction,
        after.never_nucleated_fraction
    );
    assert!(
        with_growth.result.final_capacity().available_total_j.lo()
            > baseline.result.final_capacity().available_total_j.lo()
    );
    let report = cli::execute(&args);
    assert_eq!(report.exit_code, 0, "{}", report.output);
    assert!(
        report
            .output
            .contains(r#""declaration":"SYNTHETIC cold-stage large-class growth""#)
    );
    insert_before(&mut args, "--foam", override_card);
    assert!(refusal(&args).contains("duplicate stage/class growth duration"));
}

/// Each option that takes a temperature, with the place of its lower bound.
#[test]
fn temperatures_in_celsius_are_refused_for_every_option() {
    let mut whole = command();
    let stage = [
        "--stage-growth-linear",
        "warm",
        "large",
        "90",
        "90",
        "illustrative",
        "growth",
        "290",
        "300",
    ];
    insert_before(&mut whole, "--foam", words(&stage));
    let answered = cli::execute(&whole);
    assert_eq!(answered.exit_code, 0, "{}", answered.output);
    for (flag, place) in [
        ("--thermal-reduction", 2),
        ("--stage", 6),
        ("--hazard", 4),
        ("--growth-linear", 6),
        ("--stage-growth-linear", 7),
    ] {
        let mut args = whole.clone();
        let place = at(&args, flag) + place;
        let kelvin = args[place].parse::<f64>().unwrap();
        assert!((290.0..=300.0).contains(&kelvin), "{flag}: {kelvin}");
        args[place] = "17".into();
        args[place + 1] = "27".into();
        let output = refusal(&args);
        for text in [
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            &format!("{flag}: 17 to 27 K"),
            "17 to 27 °C is 290.15 to 300.15 K",
        ] {
            assert!(output.contains(text), "{text}: {output}");
        }
    }
}

#[test]
fn radii_in_micrometres_are_refused_for_every_option() {
    // The class, and the reference and the range of a hazard card.
    for (flag, place) in [("--class", 4), ("--hazard", 3), ("--hazard", 7)] {
        let mut args = command();
        let place = at(&args, flag) + place;
        let metres = args[place].parse::<f64>().unwrap();
        assert!((1e-6..=5e-6).contains(&metres), "{flag}: {metres}");
        args[place] = "5".into();
        let output = refusal(&args);
        for text in [
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            &format!("{flag}: a radius of 5 m is too large"),
            "5 µm is 0.000005 m",
        ] {
            assert!(output.contains(text), "{text}: {output}");
        }
    }
}

#[test]
fn stage_growth_override_rejects_unknown_keys_and_an_uncovered_stage_temperature() {
    for (stage, class, t_hi) in [
        ("other", "large", "295"),
        ("cool", "other", "295"),
        ("cool", "large", "293"),
    ] {
        let mut args = command();
        insert_before(
            &mut args,
            "--foam",
            words(&[
                "--stage-growth-linear",
                stage,
                class,
                "1",
                "3",
                "illustrative",
                "SYNTHETIC declared local rate",
                "290",
                t_hi,
            ]),
        );
        refusal(&args);
    }
}

#[test]
fn prescribed_recharge_counts_every_capsule_slot_before_reporting_a_whole_article() {
    let mut args = command();
    args.truncate(at(&args, "--foam"));
    let run = |second: &str, retain: bool| {
        let recipe = weighed_record::split_pcm_recipe(RECIPE, second);
        let path = weighed_record::recipe_file(&recipe);
        let mut record =
            weighed_record::weighing_record_for(&recipe, r#""10""#, Some(r#""5""#), retain);
        if !retain {
            record.push_str(
                "\n[article.partial_retention.more]\nfraction = \"1/2\"\nsource = \"synthetic retained half\"\n",
            );
        }
        let mut command = args.clone();
        append(
            &mut command,
            &["--weighed-article", path.to_str().unwrap(), "-"],
        );
        cli::execute_with_input(&command, &mut record.as_bytes())
    };

    // A second, partly retained ordinary filler does not add a capsule stream.
    let filler =
        r#"{ name = "more", role = "filler", smiles = "CCCCCCCCCCCCCCCCCC", amount = "5" },"#;
    let control = run(filler, false);
    assert_eq!(control.exit_code, 0, "{}", control.output);
    assert!(control.output.contains("next_melt_capacity"));

    let capsule = r#"{ name = "more", role = "pcm_capsule", subassembly = "mpcm-core-shell", amount = "5" },"#;
    let structure = capsule.replace("pcm_capsule", "filler");
    let role = filler.replace("filler", "pcm_capsule");
    for (slot, retained) in [
        (capsule, true),
        (structure.as_str(), false),
        (role.as_str(), false),
    ] {
        let refused = run(slot, retained);
        assert_eq!(refused.exit_code, 2, "{}", refused.output);
        for expected in [
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "several slots have a PCM capsule role or structure",
            "single conserved capsule population",
        ] {
            assert!(refused.output.contains(expected), "{}", refused.output);
        }
        assert!(!refused.output.contains("next_melt_capacity"));
        assert!(!refused.output.contains("full_melting_capacity"));
    }
}

#[test]
fn weighed_article_inputs_reach_the_chronological_recharge_command() {
    let mut args = command();
    let recipe_path = args[at(&args, "--recipe") + 1].clone();
    args.truncate(at(&args, "--foam"));
    args.extend(["--weighed-article".into(), recipe_path, "-".into()]);
    let record = weighed_record::record(RECIPE);
    let out = cli::execute_with_input(&args, &mut record.as_bytes());
    assert_eq!(out.exit_code, 0, "{}", out.output);
    weighed_record::check_command(&args, RECIPE, &record, &out.output);
    assert!(!out.output.contains("\"rest_repeat\":"));
    assert!(!out.output.contains("\"pu\":"));
    let pair = weighed_record::paired(&record);
    for table in [
        "pu",
        "article",
        "article.latent",
        "article.latent.dsc",
        "article.latent.dsc.trace",
        "article.latent.dsc.trace.tail",
        "article.latent.repeat",
        "article.latent.repeat.dsc",
    ] {
        let bad = pair.replace(&format!("[{table}]"), &format!("[{table}]\nextra = \"x\""));
        let refused = cli::execute_with_input(&args, &mut bad.as_bytes());
        assert_eq!(refused.exit_code, 2, "{table}: {}", refused.output);
        assert!(refused.output.contains("unknown"), "{}", refused.output);
        assert!(!refused.output.contains("next_melt_capacity"));
    }
    let measured = cli::execute_with_input(&args, &mut pair.as_bytes());
    assert_eq!(measured.exit_code, 0, "{}", measured.output);
    weighed_record::check_pair(&measured.output, false);
    assert_eq!(
        measured.output.split_once("\"stages\":").unwrap().1,
        out.output.split_once("\"stages\":").unwrap().1
    );
    for bad in [
        pair.replace("cycle_index = \"3\"", "cycle_index = \"2\""),
        pair.replace("residual_water_g = \"1\"", "residual_water_g = \"67\""),
        pair.replace("matching_source =", "unexpected_source ="),
    ] {
        let refused = cli::execute_with_input(&args, &mut bad.as_bytes());
        assert_eq!(refused.exit_code, 2, "{}", refused.output);
        assert!(!refused.output.contains("next_melt_capacity"));
    }
    assert_eq!(out.output.lines().count(), 1);
    for field in [
        "fchem.weighed-article-recharge.v1",
        "whole pad after conditioning",
        r#""full_melting_capacity":{"lo":"1440","hi":"3600","unit":"J"}"#,
        r#""full_melting_capacity_per_final_mass":{"lo":"144/5","hi":"36","unit":"J/g-final-article"}"#,
        r#""elapsed_s":"120""#,
        r#""capsule_integrity":"unidentified""#,
    ] {
        assert!(
            out.output.contains(field),
            "missing {field}: {}",
            out.output
        );
    }
    let acquisition = record.replace("enthalpy = [\"180\", \"200\"]", "")
        + r#"
[article.latent.dsc.trace]
sign_convention = "endotherm-positive"
sample_mass_mg = "1"
correction_gain = "1"
window_correction_mj = "0"
reduction_source = "synthetic linear signal in the measured window"
samples = [["0","0","0"], ["10","14","0"], ["20","4","0"]]
"#;
    let missing_tail = cli::execute_with_input(&args, &mut acquisition.as_bytes());
    assert_eq!(missing_tail.exit_code, 2, "{}", missing_tail.output);
    assert!(
        missing_tail
            .output
            .contains(r#""code":"FCHEM-PROT-TAIL-UNBOUNDED""#)
    );
    let complete = acquisition
        + r#"
[article.latent.dsc.trace.tail]
method = "first-order-return"
tau_s = ["5","10"]
source = "isolated, equilibrated synthetic response"
"#;
    let derived = cli::execute_with_input(&args, &mut complete.as_bytes());
    assert_eq!(derived.exit_code, 0, "{}", derived.output);
    assert!(
        derived
            .output
            .contains(r#""full_melting_capacity":{"lo":"1440","hi":"3600","unit":"J"}"#)
    );
    assert!(derived.output.contains(r#""elapsed_s":"120""#));
    for bad in [
        record.replace("branch = \"melting\"", "branch = \"crystallization\""),
        record.replace("J/g-core", "J/g-capsule"),
    ] {
        let refusal = cli::execute_with_input(&args, &mut bad.as_bytes());
        assert_eq!(refusal.exit_code, 2, "{}", refusal.output);
        assert!(!refusal.output.contains("next_melt_capacity"));
    }
}

#[test]
fn core_dsc_enthalpy_above_physical_ceiling_refuses_with_unit_conversion() {
    let mut high = command();
    let idx = at(&high, "--core-dsc");
    high[idx + 2] = "180000".into();
    high[idx + 3] = "190000".into();
    let out = refusal(&high);
    assert!(out.contains("FCHEM-RUNG-OUT-OF-DOMAIN"), "{out}");
    assert!(out.contains("--core-dsc"), "{out}");
    assert!(out.contains("J/kg divided by 1000 is J/g"), "{out}");
    assert!(out.contains("190000 J/kg is 190 J/g"), "{out}");

    let mut at_ceiling = command();
    let idx = at(&at_ceiling, "--core-dsc");
    at_ceiling[idx + 2] = "3000".into();
    at_ceiling[idx + 3] = "3000".into();
    let ok = cli::execute(&at_ceiling);
    assert_eq!(ok.exit_code, 0, "{}", ok.output);
}
