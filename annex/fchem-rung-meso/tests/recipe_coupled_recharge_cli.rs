#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../examples/recipe_coupled_recharge.rs"]
mod cli;
#[path = "recipe_coupled_fixture.rs"]
mod fixture;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::InputKind;
fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn at(args: &[String], flag: &str) -> usize {
    args.iter().position(|v| v == flag).unwrap()
}
fn refused(args: &[String]) -> String {
    let out = cli::execute(args);
    assert_eq!(out.exit_code, 2, "{}", out.output);
    assert!(out.output.contains("fchem.refusal.v1"));
    out.output
}

#[test]
fn authored_recipe_finite_growth_and_separate_dsc_branches_reach_next_melt_capacity() {
    let args = fixture::command();
    let prepared = cli::prepare(&args).unwrap();
    let result = &prepared.result;
    let inv = result.bound().inventory();
    assert_eq!(inv.realization().core_mass_g, r("51/4"));
    assert_eq!(
        inv.crystallization_energy_j().bounds(),
        RationalInterval::point(r("1275"))
    );
    assert_eq!(inv.crystallization_energy_j().kind(), InputKind::Derived);
    assert_eq!(inv.sensible_capacity_j_k().kind(), InputKind::Derived);
    assert_eq!(
        inv.selected_melting_budget().total_batch_j,
        RationalInterval::new(r("2295"), r("4845/2")).unwrap()
    );
    assert_eq!(
        inv.composition().capsule_core_share(),
        RationalInterval::new(r("4/5"), r("9/10")).unwrap()
    );
    assert_eq!(result.recharge().traces().len(), 2);
    let early = &result.recharge().traces()[0];
    let later = result.recharge().final_trace();
    assert!(early.temperature_k > 295.0);
    assert!(later.released_crystallization_energy_j > early.released_crystallization_energy_j);
    assert!(
        early
            .classes
            .iter()
            .all(|c| c.nucleated_growing_fraction > 0.0
                && c.crystallized_fraction < 1.0 - c.survival)
    );
    assert!(later.energy_residual_j.abs() < 1e-5);
    // Independent accounting includes the unfinished part of already growing
    // capsules. A mutation substituting never-nucleated survival must fail.
    let weight = |name: &str| if name == "large" { 0.25 } else { 0.75 };
    let unfinished: f64 = early
        .classes
        .iter()
        .map(|class| weight(&class.name) * (1.0 - class.crystallized_fraction))
        .sum();
    let never_nucleated: f64 = early
        .classes
        .iter()
        .map(|class| weight(&class.name) * class.survival)
        .sum();
    let capacity = &result.capacities()[0];
    assert!((capacity.unrecharged_total_j.lo() - 2295.0 * unfinished).abs() < 1e-9);
    assert!((capacity.unrecharged_total_j.hi() - 2422.5 * unfinished).abs() < 1e-9);
    assert!(capacity.unrecharged_total_j.lo() > 2422.5 * never_nucleated);
    // The uncertain melting reference is shared by both sides of the balance.
    // Reusing independent marginal heat intervals would invent a 255 J width.
    assert!(capacity.capacity_balance_residual_j.lo().abs() < 1e-9);
    assert!(capacity.capacity_balance_residual_j.hi().abs() < 1e-9);
    assert!(
        result.capacities()[1].available_total_j.lo()
            > result.capacities()[0].available_total_j.hi()
    );
    let output = cli::report(&prepared).unwrap();
    for key in [
        "fchem.recipe-coupled-recharge.v1",
        "\"model_status\":\"Estimated\"",
        "\"grants\":[]",
        "\"crystallization_dsc\"",
        "\"melting_dsc\"",
        "\"original_supports_retained\":true",
        "\"uncertainty_propagated_through_thermal_history\":false",
        "\"nucleated_growing_fraction\"",
        "\"origin\":\"derived calculation\"",
    ] {
        assert!(output.contains(key), "missing {key}");
    }
}

#[test]
fn missing_separate_branch_selection_and_class_allocations_refuse() {
    for (flag, count) in [
        ("--physical-point", 5),
        ("--specific-sensible-capacity", 4),
        ("--crystallization-transfer", 1),
        ("--melting-share", 2),
    ] {
        let mut args = fixture::command();
        let i = at(&args, flag);
        args.drain(i..i + count + 1);
        refused(&args);
    }
    let mut args = fixture::command();
    let i = at(&args, "--crystallization-dsc");
    args[i + 8] = "melting".into();
    refused(&args);
    let mut args = fixture::command();
    let i = at(&args, "--physical-point");
    args[i + 3] = "111".into();
    refused(&args);
    let mut args = fixture::command();
    let i = at(&args, "--physical-point");
    args[i + 2] = "1".into();
    refused(&args);
    let mut args = fixture::command();
    let i = at(&args, "--population-binding");
    args[i + 2] = format!("fchem:ingredient:{}", "99".repeat(32));
    refused(&args);
}

#[test]
fn stale_typed_totals_and_ignored_foam_conditioning_are_refused() {
    for flag in ["--heat-capacity-j-k", "--crystallization-energy-j"] {
        let mut args = fixture::command();
        args.splice(
            0..0,
            [flag, "1", "1", "illustrative", "stale external total"].map(str::to_owned),
        );
        assert!(refused(&args).contains("shadow"));
    }
    let mut args = fixture::command();
    let i = at(&args, "--foam");
    args.splice(i + 1..i + 1, ["--point", "0", "0.85"].map(str::to_owned));
    assert!(refused(&args).contains("--physical-point"));
}

#[test]
fn quoted_flag_like_and_escaped_sources_remain_data() {
    let mut args = fixture::command();
    let i = at(&args, "--physical-point");
    args[i + 5] = "--foam".into();
    let i = at(&args, "--crystallization-transfer");
    args[i + 1] = "SYNTHETIC \"separate\" branch\nwith retained source".into();
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(output.output.contains("\\\"separate\\\""));
    assert!(output.output.contains("\\nwith retained source"));
    assert!(output.output.contains("\"source\":\"--foam\""));
}

#[test]
fn only_user_authored_inputs_run_and_help_explains_conditional_scope() {
    refused(&[]);
    let help = cli::execute(&["--help".into()]);
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("--physical-point"));
    assert!(help.output.contains("--class-growth"));
    assert!(help.output.contains("--melting-share"));
}

#[test]
fn recipe_growth_clock_changes_released_heat_and_available_melting_capacity() {
    let mut args = fixture::command();
    let control = at(&args, "--controls");
    args[control + 3] = "0.0001".into();
    args[control + 4] = "0.0001".into();
    let baseline = cli::prepare(&args).unwrap();
    let i = at(&args, "--foam");
    args.splice(i..i, [
        "--growth-clock", "large",
        "290", "290", "illustrative", "SYNTHETIC growth reference temperature",
        "5", "5", "illustrative", "SYNTHETIC independent growth scale",
        "SYNTHETIC large-class growth slows as the specimen warms",
    ].map(str::to_owned));
    let scaled = cli::prepare(&args).unwrap();
    let original = &baseline.result.recharge().traces()[0];
    let changed = &scaled.result.recharge().traces()[0];
    let baseline_time = original.classes[0].effective_growth_time_s.unwrap();
    let changed_time = changed.classes[0].effective_growth_time_s.unwrap();
    assert_eq!(baseline_time, 60.0);
    assert!(changed_time > 0.0 && changed_time < baseline_time);
    assert!(changed.temperature_k < original.temperature_k);
    assert!(changed.released_crystallization_energy_j < original.released_crystallization_energy_j);
    assert!(scaled.result.capacities()[0].available_total_j.lo()
        < baseline.result.capacities()[0].available_total_j.lo());
    assert!(changed.energy_residual_j.abs() < 1e-5);
    let output = cli::report(&scaled).unwrap();
    assert!(output.contains("SYNTHETIC independent growth scale"));
    assert!(output.contains("SYNTHETIC large-class growth slows as the specimen warms"));
    assert!(output.contains("exp(-(T_specimen-T_ref)/theta_growth)"));
}
