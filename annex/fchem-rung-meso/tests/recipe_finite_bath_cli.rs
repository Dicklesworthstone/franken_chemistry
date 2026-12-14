#![forbid(unsafe_code)]
//! Recipe and weighing inventories reach a retained finite receiver without
//! substituting the cooling exotherm for the independent next-melt capacity.
#[allow(dead_code)]
#[path = "../examples/recipe_coupled_recharge.rs"]
mod cli;
#[path = "recipe_coupled_fixture.rs"]
mod fixture;
#[allow(dead_code)]
#[path = "support/weighed_record.rs"]
mod weighed_record;

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::recipe::weighed::WeighedLatentInput;
use fchem_formulation::{QuantityInput, RecipeDecl};
use fchem_rung_meso::pcm_coupled::{CommonTemperatureBody, CoupledPopulation};
use fchem_rung_meso::pcm_coupled_inventory::weighed::{
    WeighedThermalInventory, WeighedThermalPoint,
};

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn q(value: &str) -> QuantityInput {
    QuantityInput::illustrative(
        bounds(value, value),
        "SYNTHETIC receiver composition control",
    )
    .unwrap()
}
fn at(args: &[String], flag: &str) -> usize {
    args.iter().position(|value| value == flag).unwrap()
}
fn command() -> Vec<String> {
    let mut args = fixture::command();
    while let Some(i) = args.iter().position(|value| value == "--stage") {
        args.drain(i..i + 14);
    }
    let i = at(&args, "--controls");
    args[i + 3] = "0.0001".into();
    args[i + 4] = "0.0001".into();
    args.splice(
        0..0,
        [
            "--bath-capacity-j-k",
            "500",
            "500",
            "illustrative",
            "SYNTHETIC receiver capacity",
            "--bath-initial-temperature-k",
            "290",
            "290",
            "illustrative",
            "SYNTHETIC charged receiver",
            "--bath-temperature-domain",
            "280",
            "320",
            "--bath-assumption",
            "SYNTHETIC well-mixed receiver retained throughout contact",
            "--contact-stage",
            "first",
            "20",
            "20",
            "illustrative",
            "SYNTHETIC first contact",
            "1",
            "1",
            "illustrative",
            "SYNTHETIC contact conductance",
            "--contact-stage",
            "next",
            "30",
            "30",
            "illustrative",
            "SYNTHETIC second contact",
            "1/2",
            "1/2",
            "illustrative",
            "SYNTHETIC changed contact conductance",
        ]
        .map(str::to_owned),
    );
    args
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} differs from {expected} by more than {tolerance}"
    );
}
fn linear_crystal(rate: f64, duration: f64, elapsed: f64) -> f64 {
    if elapsed <= duration {
        (elapsed + (-rate * elapsed).exp_m1() / rate) / duration
    } else {
        1.0 - (-rate * (elapsed - duration)).exp() * -(-rate * duration).exp_m1()
            / (rate * duration)
    }
}

#[test]
fn recipe_inventory_reaches_finite_receiver_and_independently_allocated_next_melt() {
    let prepared = cli::prepare_finite_bath(&command()).unwrap();
    let result = &prepared.result;
    let inventory = result.bound().inventory();
    assert_eq!(inventory.realization().core_mass_g, r("51/4"));
    assert_eq!(
        inventory.crystallization_energy_j().bounds(),
        bounds("1275", "1275")
    );
    assert_eq!(
        inventory.selected_melting_budget().total_batch_j,
        bounds("2295", "4845/2")
    );
    assert_eq!(
        inventory.composition().capsule_core_share(),
        bounds("4/5", "9/10")
    );
    assert_eq!(result.recharge().traces().len(), 2);
    assert_eq!(result.capacities().len(), 2);
    let first = &result.recharge().traces()[0];
    let last = result.recharge().final_trace();
    assert!(first.bath_temperature_k > 290.0);
    assert!(last.bath_temperature_k > first.bath_temperature_k);
    assert!(
        first
            .specimen
            .classes
            .iter()
            .all(|class| class.nucleated_growing_fraction > 0.0)
    );
    for (trace, capacity) in result.recharge().traces().iter().zip(result.capacities()) {
        let x = |name: &str| {
            trace
                .specimen
                .classes
                .iter()
                .find(|class| class.name == name)
                .unwrap()
                .crystallized_fraction
        };
        let recovered_melting = 0.25 * x("large") + 0.75 * x("small");
        let recovered_cooling = 0.5 * x("large") + 0.5 * x("small");
        near(
            capacity.available_total_j.lo(),
            2295.0 * recovered_melting,
            1e-9,
        );
        near(
            capacity.available_total_j.hi(),
            2422.5 * recovered_melting,
            1e-9,
        );
        near(
            capacity.unrecharged_total_j.lo(),
            2295.0 * (1.0 - recovered_melting),
            1e-9,
        );
        near(
            trace.specimen.released_crystallization_energy_j,
            1275.0 * recovered_cooling,
            1e-9,
        );
        near(
            trace.specimen.sensible_energy_change_j + trace.bath_sensible_energy_change_j,
            trace.specimen.released_crystallization_energy_j,
            1e-5,
        );
        assert!(trace.bath_energy_residual_j.abs() < 1e-5);
        assert!(trace.joint_energy_residual_j.abs() < 1e-5);
        assert!((recovered_melting - recovered_cooling).abs() > 0.001);
    }
    let output = cli::report_finite_bath(&prepared).unwrap();
    for field in [
        "fchem.recipe-finite-bath-recharge.v1",
        "fchem.finite-bath-recharge.v1",
        r#""model_status":"Estimated""#,
        r#""grants":[]"#,
        r#""original_supports_retained":true"#,
        r#""uncertainty_propagated_through_thermal_history":false"#,
        r#""melting_dsc""#,
        r#""crystallization_dsc""#,
        r#""stage_capacities""#,
        r#""bath_sensible_energy_change_j""#,
    ] {
        assert!(output.contains(field), "missing {field}");
    }
    assert_eq!(result.model_status(), "Estimated");
    assert!(!result.admitted());
}

#[test]
fn recipe_continuation_retains_receiver_cohorts_sources_and_all_capacity_checkpoints() {
    let prepared = cli::prepare_finite_bath(&command()).unwrap();
    let whole = &prepared.result;
    let trajectory = whole.recharge();
    let first = whole
        .bound()
        .finite_bath_recharge(
            trajectory.bath(),
            &trajectory.stages()[..1],
            trajectory.controls(),
        )
        .unwrap();
    let original = first.clone();
    let continued = first.continue_recharge(&trajectory.stages()[1..]).unwrap();
    assert_eq!(&continued, whole);
    assert_eq!(first, original);
    assert_eq!(continued.bound().inventory(), whole.bound().inventory());
    assert_eq!(&continued.capacities()[..1], first.capacities());
    assert_eq!(
        continued.recharge().final_trace().specimen.elapsed_s,
        r("50")
    );
    assert!(
        continued
            .recharge()
            .final_trace()
            .specimen
            .classes
            .iter()
            .all(|class| class.nucleated_uncrystallized_fraction > 0.0)
    );
}

#[test]
fn zero_cooling_heat_keeps_positive_melting_inventory_and_matches_independent_growth_integral() {
    let mut args = command();
    let i = at(&args, "--crystallization-dsc");
    args[i + 2] = "0".into();
    args[i + 3] = "0".into();
    let i = at(&args, "--physical-point");
    args[i + 3] = "0".into();
    let i = at(&args, "--bath-initial-temperature-k");
    args[i + 1] = "295".into();
    args[i + 2] = "295".into();
    let prepared = cli::prepare_finite_bath(&args).unwrap();
    for ((trace, capacity), elapsed) in prepared
        .result
        .recharge()
        .traces()
        .iter()
        .zip(prepared.result.capacities())
        .zip([20.0, 50.0])
    {
        let fraction = 0.25 * linear_crystal(1.0 / 60.0, 90.0, elapsed)
            + 0.75 * linear_crystal(1.0 / 7500.0, 120.0, elapsed);
        near(capacity.available_total_j.lo(), 2295.0 * fraction, 1e-8);
        near(capacity.available_total_j.hi(), 2422.5 * fraction, 1e-8);
        assert!(capacity.available_total_j.lo() > 0.0);
        assert_eq!(trace.specimen.released_crystallization_energy_j, 0.0);
        assert_eq!(trace.specimen.temperature_k, 295.0);
        assert_eq!(trace.bath_temperature_k, 295.0);
    }
}

fn weighing() -> (Vec<String>, String, String) {
    let mut args = command();
    let recipe_path = args[at(&args, "--recipe") + 1].clone();
    let recipe = std::fs::read_to_string(&recipe_path).unwrap();
    let record = weighed_record::record(&recipe)
        + concat!(
            "\n[article.partial_retention.water]\n",
            "fraction = \"1/2\"\n",
            "source = \"SYNTHETIC independent conditional water retention\"\n",
        );
    args.truncate(at(&args, "--foam"));
    let i = at(&args, "--physical-point");
    args.splice(
        i..i + 6,
        [
            "--balance-point",
            "1.5",
            "0",
            "50",
            "0.85",
            "100",
            "10",
            "SYNTHETIC full joint weighing selection",
        ]
        .map(str::to_owned),
    );
    for name in [
        "polyol_a",
        "polyol_b",
        "water",
        "deoa",
        "surfactant",
        "catalysts",
        "mpcm",
        "pmdi",
    ] {
        args.extend(["--feed-reading", name, "10"].map(str::to_owned));
    }
    args.extend(["--weighed-article".into(), recipe_path, "-".into()]);
    (args, recipe, record)
}

#[test]
fn weighed_stdin_retains_joint_mass_and_partial_retention_in_finite_report() {
    let (args, _, record) = weighing();
    let output = cli::execute_with_input(&args, &mut record.as_bytes());
    assert_eq!(output.exit_code, 0, "{}", output.output);
    for field in [
        "fchem.weighed-article-finite-bath-recharge.v1",
        r#""article_mass_g":"75","core_mass_g":"51/4""#,
        r#""lo":"1275","hi":"1275","unit":"J""#,
        r#""lo":"750","hi":"750","unit":"J/K""#,
        r#""full_melting":{"lo":"2295","hi":"2550","unit":"J"}"#,
        r#""full_melting":{"lo":"1440","hi":"3600","unit":"J"}"#,
        "SYNTHETIC independent conditional water retention",
        r#""selected_unassigned_loss_g":"75/2""#,
        r#""finite_bath":{"schema":"fchem.finite-bath-recharge.v1""#,
        r#""uncertainty_propagated_through_thermal_history":false"#,
        r#""final_next_melt_capacity""#,
    ] {
        assert!(
            output.output.contains(field),
            "missing {field}: {}",
            output.output
        );
    }
    let mut unsupported = record.clone();
    unsupported = unsupported
        .replace("mpcm = \"synthetic complete capsule retention\"\n", "")
        .replace(
            "article.partial_retention.water",
            "article.partial_retention.mpcm",
        );
    let refused = cli::execute_with_input(&args, &mut unsupported.as_bytes());
    assert_eq!(refused.exit_code, 2, "{}", refused.output);
    assert!(!refused.output.contains("final_next_melt_capacity"));
}

#[test]
fn weighed_checkpoint_preserves_one_selection_and_refuses_equal_but_unbound_totals() {
    let prepared = cli::prepare_finite_bath(&command()).unwrap();
    let (_, recipe, record) = weighing();
    let declaration = RecipeDecl::from_toml(&recipe).unwrap();
    let input = WeighedLatentInput::from_toml(&declaration, &record).unwrap();
    let source = prepared.result.bound().inventory();
    let mut binding = source.binding().clone();
    binding.melting.reference_dsc = input.card.record().clone();
    binding.melting.reference_scan = input.card.scan().clone();
    let point = WeighedThermalPoint {
        indicated_feed_g: input
            .feed
            .record()
            .indicated_g
            .keys()
            .map(|name| (name.clone(), r("10")))
            .collect(),
        indicated_article_g: r("50"),
        scale: r("3/2"),
        offset_g: Rational::ZERO,
        capsule_core_share: r("17/20"),
        crystallization_j_per_g_core: r("100"),
        sensible_j_per_g_k: r("10"),
        source: "SYNTHETIC one retained joint selection".into(),
    };
    let inventory = WeighedThermalInventory::select(
        &input,
        source.crystallization_card(),
        source.specific_sensible_capacity_j_per_g_k(),
        point,
        binding,
    )
    .unwrap();
    let body = CommonTemperatureBody::new(
        inventory.sensible_capacity_j_k().clone(),
        q("295"),
        bounds("280", "320"),
        q("330"),
        q("0.001"),
        r("0.01"),
        "SYNTHETIC whole measured article common temperature",
    )
    .unwrap();
    let population = CoupledPopulation::new(
        prepared.result.bound().population().classes().to_vec(),
        inventory.crystallization_energy_j().clone(),
        "SYNTHETIC half-half cooling energy allocation",
        body.clone(),
    )
    .unwrap();
    let trajectory = prepared.result.recharge();
    let whole = inventory
        .finite_bath_recharge(
            &population,
            trajectory.bath(),
            trajectory.stages(),
            trajectory.controls(),
        )
        .unwrap();
    let first = inventory
        .finite_bath_recharge(
            &population,
            trajectory.bath(),
            &trajectory.stages()[..1],
            trajectory.controls(),
        )
        .unwrap();
    let continued = first.continue_recharge(&trajectory.stages()[1..]).unwrap();
    assert_eq!(continued.recharge(), whole.recharge());
    assert_eq!(continued.capacities(), whole.capacities());
    assert_eq!(
        continued.inventory().input().partial_retention,
        input.partial_retention
    );
    assert_eq!(
        continued.inventory().point().source,
        "SYNTHETIC one retained joint selection"
    );
    assert_eq!(
        continued.inventory().article_point().article_mass_g,
        r("75")
    );
    assert_eq!(
        continued.inventory().article_point().retained_mass_g["water"],
        r("15/2")
    );
    assert_eq!(
        continued.inventory().selected_melting().total_batch_j,
        bounds("2295", "2550")
    );
    assert_eq!(
        continued.inventory().full_melting().total_j,
        bounds("1440", "3600")
    );
    let forged = CoupledPopulation::new(
        population.classes().to_vec(),
        QuantityInput::derived(
            inventory.crystallization_energy_j().bounds(),
            "same number from an independently typed and unbound total",
        )
        .unwrap(),
        "SYNTHETIC half-half cooling allocation",
        body,
    )
    .unwrap();
    assert!(
        inventory
            .finite_bath_recharge(
                &forged,
                trajectory.bath(),
                trajectory.stages(),
                trajectory.controls(),
            )
            .is_err()
    );
    assert_eq!(continued.model_status(), "Estimated");
    assert!(!continued.admitted());
}

#[test]
fn receiver_sources_that_look_like_flags_do_not_change_option_boundaries() {
    let mut args = command();
    let i = at(&args, "--bath-assumption");
    args[i + 1] = "--foam".into();
    let i = at(&args, "--bath-capacity-j-k");
    args[i + 4] = "--stage".into();
    let i = at(&args, "--physical-point");
    args[i + 5] = "--contact-stage".into();
    let i = at(&args, "--contact-stage");
    args[i + 1] = "--stage".into();
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(outcome.output.contains(r#""source":"--stage""#));
    assert!(outcome.output.contains(r#""source":"--contact-stage""#));
    assert!(outcome.output.contains(r#""declaration":"--foam""#));
}

#[test]
fn incomplete_receivers_mixed_boundaries_and_external_inventory_totals_refuse() {
    for (flag, count) in [
        ("--bath-capacity-j-k", 4),
        ("--bath-initial-temperature-k", 4),
        ("--bath-temperature-domain", 2),
        ("--bath-assumption", 1),
    ] {
        let mut args = command();
        let i = at(&args, flag);
        args.drain(i..i + count + 1);
        let output = cli::execute(&args);
        assert_eq!(output.exit_code, 2, "accepted missing {flag}");
        assert!(!output.output.contains("final_next_melt_capacity"));
    }
    for extra in [
        vec![
            "--stage",
            "fixed",
            "1",
            "1",
            "illustrative",
            "duration",
            "295",
            "295",
            "illustrative",
            "temperature",
            "1",
            "1",
            "illustrative",
            "conductance",
        ],
        vec![
            "--heat-capacity-j-k",
            "750",
            "750",
            "illustrative",
            "unbound equal total",
        ],
        vec![
            "--crystallization-energy-j",
            "1275",
            "1275",
            "illustrative",
            "unbound equal total",
        ],
    ] {
        let mut args = command();
        args.splice(0..0, extra.into_iter().map(str::to_owned));
        let output = cli::execute(&args);
        assert_eq!(output.exit_code, 2, "{}", output.output);
        assert!(!output.output.contains("final_next_melt_capacity"));
    }
}

fn number(text: &str, key: &str) -> u64 {
    text.split_once(&format!("\"{key}\":"))
        .unwrap()
        .1
        .split([',', '}'])
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn counted_articles_keep_independent_receivers_and_share_one_total_work_allowance() {
    let (mut args, _, record) = weighing();
    let i = at(&args, "--balance-point");
    let mut row = args[i..i + 8].to_vec();
    args.drain(i..i + 8);
    while let Some(i) = args.iter().position(|value| value == "--feed-reading") {
        row.extend_from_slice(&args[i..i + 3]);
        args.drain(i..i + 3);
    }
    let mut sample = vec![
        "--empirical".into(),
        "SYNTHETIC repeated independent receiver experiment".into(),
    ];
    for (count, source) in [("1", "a"), ("3", "b")] {
        sample.extend(["--count".into(), count.into()]);
        let mut point = row.clone();
        point[7] = source.into();
        sample.extend(point);
    }
    let i = at(&args, "--weighed-article");
    args.splice(i..i, sample);
    let run = |args: &[String]| cli::execute_with_input(args, &mut record.as_bytes());
    let initial = run(&args);
    assert_eq!(initial.exit_code, 0, "{}", initial.output);
    assert!(
        initial
            .output
            .contains("fchem.counted-article-finite-bath-recharge.v1")
    );
    assert!(initial.output.contains(r#""count":4,"distinct":2"#));
    assert!(initial.output.contains(r#""receiver_scope""#));
    assert_eq!(
        initial
            .output
            .matches("fchem.weighed-article-finite-bath-recharge.v1")
            .count(),
        2
    );
    assert!(initial.output.contains(r#""receiver_temperature""#));
    let used = number(&initial.output, "work_evaluations");
    assert!(used > 0);
    let i = at(&args, "--controls") + 6;
    args[i] = used.to_string();
    let exact = run(&args);
    assert_eq!(exact.exit_code, 0, "{}", exact.output);
    assert_eq!(number(&exact.output, "work_evaluations"), used);
    args[i] = (used - 1).to_string();
    let refused = run(&args);
    assert_eq!(refused.exit_code, 2, "{}", refused.output);
    assert!(refused.output.contains("work allowance"));
    assert!(!refused.output.contains("stage_means"));
    assert!(!refused.output.contains("observations"));
}
