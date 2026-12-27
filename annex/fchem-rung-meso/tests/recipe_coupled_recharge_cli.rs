#![forbid(unsafe_code)]
#[path = "support/counted_recharge.rs"]
mod counted_recharge;
#[path = "recipe_coupled_fixture.rs"]
mod fixture;
#[path = "support/foam_selection.rs"]
mod foam_selection;
#[path = "support/weighed_record.rs"]
mod weighed_record;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::InputKind;
use fchem_rung_meso::cli::recipe_coupled_recharge as cli;
use weighed_record::{split_pcm_recipe, weighing_record_for};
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
    assert!(help.output.contains("--thermal-point"));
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
    args.splice(
        i..i,
        [
            "--growth-clock",
            "large",
            "290",
            "290",
            "illustrative",
            "SYNTHETIC growth reference temperature",
            "5",
            "5",
            "illustrative",
            "SYNTHETIC independent growth scale",
            "SYNTHETIC large-class growth slows as the specimen warms",
        ]
        .map(str::to_owned),
    );
    let scaled = cli::prepare(&args).unwrap();
    let original = &baseline.result.recharge().traces()[0];
    let changed = &scaled.result.recharge().traces()[0];
    let baseline_time = original.classes[0].effective_growth_time_s.unwrap();
    let changed_time = changed.classes[0].effective_growth_time_s.unwrap();
    assert_eq!(baseline_time, 60.0);
    assert!(changed_time > 0.0 && changed_time < baseline_time);
    assert!(changed.temperature_k < original.temperature_k);
    assert!(changed.released_crystallization_energy_j < original.released_crystallization_energy_j);
    assert!(
        scaled.result.capacities()[0].available_total_j.lo()
            < baseline.result.capacities()[0].available_total_j.lo()
    );
    assert!(changed.energy_residual_j.abs() < 1e-5);
    let output = cli::report(&scaled).unwrap();
    assert!(output.contains("SYNTHETIC independent growth scale"));
    assert!(output.contains("SYNTHETIC large-class growth slows as the specimen warms"));
    assert!(output.contains("exp(-(T_specimen-T_ref)/theta_growth)"));
}

#[test]
fn measured_joint_point_drives_exotherm_sensible_mass_and_next_melt() {
    let mut args = fixture::command();
    let recipe = args[at(&args, "--recipe") + 1].clone();
    let recipe_text = std::fs::read_to_string(&recipe).unwrap();
    let record = weighed_record::record(&recipe_text);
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
            "synthetic joint weighing selection",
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
    args.extend(["--weighed-article".into(), recipe, "-".into()]);
    let run = |args: &[String]| cli::execute_with_input(args, &mut record.as_bytes());
    let out = run(&args);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    weighed_record::check_command(&args, &recipe_text, &record, &out.output);
    assert!(!out.output.contains("\"rest_repeat\":"));
    assert!(!out.output.contains("\"pu\":"));
    let pair = weighed_record::paired(&record);
    let measured = cli::execute_with_input(&args, &mut pair.as_bytes());
    assert_eq!(measured.exit_code, 0, "{}", measured.output);
    weighed_record::check_pair(&measured.output, true);
    assert_eq!(
        measured.output.split_once("\"coupled\":").unwrap().1,
        out.output.split_once("\"coupled\":").unwrap().1
    );
    let wrong_gain = pair.replacen("10/9", "2", 1);
    let refused = cli::execute_with_input(&args, &mut wrong_gain.as_bytes());
    assert_eq!(refused.exit_code, 2, "{}", refused.output);
    assert!(!refused.output.contains("next_melt_capacity"));
    for value in [
        "fchem.weighed-article-coupled-recharge.v1",
        r#""article_mass_g":"75","core_mass_g":"51/4""#,
        r#""full_melting":{"lo":"2295","hi":"2550","unit":"J"}"#,
        r#""full_melting":{"lo":"1440","hi":"3600","unit":"J"}"#,
        r#""full_melting_per_finished_mass":{"lo":"144/5","hi":"36","unit":"J/g-final-article"}"#,
        r#""full_melting_per_finished_mass":{"lo":"153/5","hi":"34","unit":"J/g-final-article"}"#,
        r#""lo":"1275","hi":"1275","unit":"J""#,
        r#""lo":"750","hi":"750","unit":"J/K""#,
        "released_crystallization_energy",
        "stage_capacities",
        "final_next_melt_capacity",
        r#""uncertainty_propagated_through_thermal_history":false"#,
    ] {
        assert!(
            out.output.contains(value),
            "missing {value}: {}",
            out.output
        );
    }
    // Both class shares remain fixed. Changing the selected sensible heat changes
    // the observed self-heating in the first insulated hold, even on the same weighing.
    let mut lower_capacity = args.clone();
    let i = at(&lower_capacity, "--balance-point");
    lower_capacity[i + 6] = "8".into();
    let hotter = run(&lower_capacity);
    assert_eq!(hotter.exit_code, 0, "{}", hotter.output);
    let stage_numbers = |report: &str, field: &str| -> Vec<f64> {
        let marker = format!(r#""{field}":"#);
        let coupled = report
            .split_once(r#""coupled":"#)
            .unwrap()
            .1
            .split_once(r#","stage_capacities":"#)
            .unwrap()
            .0;
        coupled
            .split(r#""elapsed_s":"#)
            .skip(1)
            .map(|stage| {
                let value = stage.split_once(marker.as_str()).unwrap().1;
                value.split(',').next().unwrap().parse().unwrap()
            })
            .collect()
    };
    // Constant growth permits a separate delay-equation reference:
    // dS/dt = -lambda(T) S, dF/dt = [S(max(0,t-tau))-S(t)]/tau.
    // Integrate these equations with C dT/dt = Q d(F_large+F_small)/(2 dt)
    // - H(T-T_bath). RK4 with 0.025 s steps resolves both stages, including
    // the first cohorts reaching maturity partway through the cooled hold.
    for (report, kelvin, released_j) in [
        (
            &out.output,
            [295.20513430, 295.14935223],
            [153.85072, 423.16627],
        ),
        (
            &hotter.output,
            [295.25490996, 295.17520575],
            [152.94597, 418.66740],
        ),
    ] {
        let temperatures = stage_numbers(report, "temperature_k");
        let heat = stage_numbers(report, "released_crystallization_energy_j");
        assert_eq!((temperatures.len(), heat.len()), (2, 2));
        for stage in 0..2 {
            assert!((temperatures[stage] - kelvin[stage]).abs() < 1e-4);
            assert!((heat[stage] - released_j[stage]).abs() < 0.05);
        }
    }
    for (flag, offset, value) in [
        ("--balance-point", 1, "0.9"),
        ("--balance-point", 2, "1"),
        ("--balance-point", 3, "51"),
        ("--balance-point", 4, "0.99"),
        ("--balance-point", 5, "120"),
        ("--balance-point", 6, "20"),
        ("--feed-reading", 2, "11"),
        ("--crystallization-dsc", 8, "melting"),
    ] {
        let mut bad = args.clone();
        let at = at(&bad, flag) + offset;
        bad[at] = value.into();
        assert_eq!(
            run(&bad).exit_code,
            2,
            "accepted invalid selection {flag} {offset} {value}"
        );
    }
    let i = at(&args, "--feed-reading");
    args.drain(i..i + 3);
    assert_eq!(run(&args).exit_code, 2);
}

fn push_feed_readings(args: &mut Vec<String>, mpcm: &str, more: Option<&str>) {
    for name in [
        "polyol_a",
        "polyol_b",
        "water",
        "deoa",
        "surfactant",
        "catalysts",
        "pmdi",
    ] {
        args.extend(["--feed-reading", name, "10"].map(str::to_owned));
    }
    args.extend(["--feed-reading", "mpcm", mpcm].map(str::to_owned));
    if let Some(reading) = more {
        args.extend(["--feed-reading", "more", reading].map(str::to_owned));
    }
}

#[test]
fn measured_and_declared_recharge_refuse_second_pcm_slot_while_preserving_per_slot_records() {
    use fchem_elements::RefusalCode;
    use fchem_formulation::basis::weighed::ArticleDscTransfer;
    use fchem_formulation::recipe::weighed::WeighedLatentInput;
    use fchem_formulation::{FormulationCode, RecipeDecl};
    use fchem_rung_meso::pcm_coupled_inventory::weighed::{
        WeighedThermalInventory, WeighedThermalPoint,
    };
    use std::collections::BTreeMap;

    let base_args = fixture::command();
    let base_recipe_path = base_args[at(&base_args, "--recipe") + 1].clone();
    let base_recipe = std::fs::read_to_string(&base_recipe_path).unwrap();
    let prepared = cli::prepare(&base_args).unwrap();
    let source = prepared.result.bound().inventory();

    let base_decl = RecipeDecl::from_toml(&base_recipe).unwrap();
    let base_compiled = base_decl.compile().unwrap();
    let base_single_record = weighing_record_for(&base_recipe, r#""15""#, None, false);
    let base_counted_record = weighing_record_for(&base_recipe, r#"["15", "16"]"#, None, false);
    let base_input = WeighedLatentInput::from_toml(&base_decl, &base_single_record).unwrap();
    let base_cap = base_input
        .finish_article()
        .unwrap()
        .intact_core_capacity(&base_input.compiled, &base_input.transfer, &base_input.card)
        .unwrap();
    assert_eq!(
        base_cap.total_j,
        RationalInterval::new(r("2160"), r("5400")).unwrap()
    );

    let select_for = |input: &WeighedLatentInput, mpcm: &str, more: Option<&str>| {
        let mut binding = source.binding().clone();
        binding.melting.expected_formulation = input.compiled.id();
        binding.melting.reference_dsc = input.card.record().clone();
        binding.melting.reference_scan = input.card.scan().clone();
        let mut indicated_feed_g: BTreeMap<String, Rational> = input
            .feed
            .record()
            .indicated_g
            .keys()
            .map(|name| (name.clone(), r("10")))
            .collect();
        indicated_feed_g.insert("mpcm".into(), r(mpcm));
        if let Some(reading) = more {
            indicated_feed_g.insert("more".into(), r(reading));
        }
        let point = WeighedThermalPoint {
            indicated_feed_g,
            indicated_article_g: r("50"),
            scale: r("3/2"),
            offset_g: Rational::ZERO,
            capsule_core_share: r("17/20"),
            crystallization_j_per_g_core: r("100"),
            sensible_j_per_g_k: r("10"),
            source: "synthetic joint weighing selection".into(),
        };
        WeighedThermalInventory::select(
            input,
            source.crystallization_card(),
            source.specific_sensible_capacity_j_per_g_k(),
            point,
            binding,
        )
    };

    let single_args = |recipe_path: &str, mpcm: &str, more: Option<&str>| -> Vec<String> {
        let mut args = fixture::command();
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
                "synthetic joint weighing selection",
            ]
            .map(str::to_owned),
        );
        push_feed_readings(&mut args, mpcm, more);
        args.extend([
            "--weighed-article".into(),
            recipe_path.to_owned(),
            "-".into(),
        ]);
        args
    };

    let counted_args =
        |recipe_path: &str, mpcm_a: &str, mpcm_b: &str, more: Option<&str>| -> Vec<String> {
            let mut args = fixture::command();
            args.truncate(at(&args, "--foam"));
            let i = at(&args, "--physical-point");
            args.drain(i..i + 6);
            let work = at(&args, "--controls") + 6;
            args[work] = "20000000".into();
            args.extend(["--empirical", "synthetic split-pcm count"].map(str::to_owned));
            for (count, label, scale, mpcm, specific) in [
                ("1", "a", "1", mpcm_a, "10"),
                ("3", "b", "1.5", mpcm_b, "8"),
            ] {
                args.extend(
                    [
                        "--count",
                        count,
                        "--balance-point",
                        scale,
                        "0",
                        "50",
                        "0.85",
                        "100",
                        specific,
                        label,
                    ]
                    .map(str::to_owned),
                );
                push_feed_readings(&mut args, mpcm, more);
            }
            args.extend([
                "--weighed-article".into(),
                recipe_path.to_owned(),
                "-".into(),
            ]);
            args
        };

    let assert_cli_refused =
        |exit_code: u8, output: &str, code: &str, extra: Option<&str>, tag: &str| {
            assert_eq!(exit_code, 2, "{tag}: {output}");
            for expected in [
                "fchem.refusal.v1",
                code,
                "several slots have a PCM capsule role or structure",
                "single conserved capsule population",
            ] {
                assert!(
                    output.contains(expected),
                    "{tag} missing {expected}: {output}"
                );
            }
            if let Some(needle) = extra {
                assert!(output.contains(needle), "{tag} missing {needle}: {output}");
            }
            for forbidden in [
                "next_melt_capacity",
                "stage_capacities",
                r#""stage_means":"#,
                r#""observations":"#,
                r#""coupled":"#,
            ] {
                assert!(
                    !output.contains(forbidden),
                    "{tag} leaked {forbidden}: {output}"
                );
            }
        };

    // Positive controls on the unsplit 15 pphp / 15 g PCM recipe (library, single CLI, counted CLI).
    let positive = select_for(&base_input, "15", None).unwrap();
    assert_eq!(positive.core_mass_g(), r("153/8"));
    assert_eq!(positive.full_melting().total_j, base_cap.total_j);

    let ok_single = cli::execute_with_input(
        &single_args(&base_recipe_path, "15", None),
        &mut base_single_record.as_bytes(),
    );
    assert_eq!(ok_single.exit_code, 0, "{}", ok_single.output);
    for field in [
        "fchem.weighed-article-coupled-recharge.v1",
        r#""article_mass_g":"75","core_mass_g":"153/8""#,
        r#""full_melting":{"lo":"2160","hi":"5400","unit":"J"}"#,
        r#""full_melting":{"lo":"6885/2","hi":"3825","unit":"J"}"#,
        r#""lo":"3825/2","hi":"3825/2","unit":"J""#,
        "final_next_melt_capacity",
    ] {
        assert!(
            ok_single.output.contains(field),
            "missing {field}: {}",
            ok_single.output
        );
    }

    let ok_counted = cli::execute_with_input(
        &counted_args(&base_recipe_path, "15", "16", None),
        &mut base_counted_record.as_bytes(),
    );
    assert_eq!(ok_counted.exit_code, 0, "{}", ok_counted.output);
    for field in [
        "fchem.counted-article-coupled-recharge.v1",
        r#""count":4,"distinct":2"#,
        r#""mean_capsule_fraction":{"feed":"537/2924","finished":"63/200"}"#,
    ] {
        assert!(
            ok_counted.output.contains(field),
            "missing {field}: {}",
            ok_counted.output
        );
    }

    // Split mpcm 15 -> 10 + 5 across all three multi-PCM forms: two full capsule slots,
    // a filler-role PCM subassembly, and a pcm_capsule-role non-subassembly.
    for (label, second_slot, retain_more, check_hazard) in [
        (
            "two-capsules",
            r#"{ name = "more", role = "pcm_capsule", subassembly = "mpcm-core-shell", amount = "5" },"#,
            true,
            true,
        ),
        (
            "filler-subassembly",
            r#"{ name = "more", role = "filler", subassembly = "mpcm-core-shell", amount = "5" },"#,
            false,
            false,
        ),
        (
            "pcm-role-only",
            r#"{ name = "more", role = "pcm_capsule", smiles = "CCCCCCCCCCCCCCCCCC", amount = "5" },"#,
            false,
            false,
        ),
    ] {
        let recipe = split_pcm_recipe(&base_recipe, second_slot);
        let decl = RecipeDecl::from_toml(&recipe).unwrap();
        let compiled = decl.compile().unwrap();
        assert_ne!(compiled.spec.id(), base_compiled.spec.id());
        assert_eq!(
            compiled.spec.basis_total("feed"),
            base_compiled.spec.basis_total("feed")
        );

        let single_record = weighing_record_for(&recipe, r#""10""#, Some(r#""5""#), retain_more);
        let input = WeighedLatentInput::from_toml(&decl, &single_record).unwrap();

        if check_hazard {
            assert_eq!(
                compiled.spec.ingredient_fractions("feed").unwrap(),
                base_compiled.spec.ingredient_fractions("feed").unwrap()
            );
            let article = input.finish_article().unwrap();
            let mpcm_only = article
                .intact_core_capacity(&input.compiled, &input.transfer, &input.card)
                .unwrap();
            let more_transfer = ArticleDscTransfer {
                capsule_slot: "more".into(),
                ..input.transfer.clone()
            };
            let more_only = article
                .intact_core_capacity(&input.compiled, &more_transfer, &input.card)
                .unwrap();
            assert_eq!(
                mpcm_only.total_j,
                RationalInterval::new(r("1440"), r("3600")).unwrap()
            );
            assert_eq!(
                more_only.total_j,
                RationalInterval::new(r("720"), r("1800")).unwrap()
            );
            assert_eq!(
                mpcm_only.total_j.checked_add(more_only.total_j).unwrap(),
                base_cap.total_j
            );
            let missing_more = single_record.replacen("more = \"5\"\n", "", 1);
            assert_ne!(missing_more, single_record);
            let err = WeighedLatentInput::from_toml(&decl, &missing_more).unwrap_err();
            assert_eq!(err.code, FormulationCode::CompositionEnclosure);
        }

        // Library boundary refuses with exact typed domain code, reason, and repair.
        let Err(refusal) = select_for(&input, "10", Some("5")) else {
            panic!("accepted multi-PCM variant {label}");
        };
        assert_eq!(
            refusal.code,
            FormulationCode::Core(RefusalCode::NetworkDomain),
            "{label}: {refusal:?}"
        );
        assert_eq!(refusal.code.as_str(), "FCHEM-RUNG-OUT-OF-DOMAIN");
        assert!(
            refusal
                .reason
                .contains("several slots have a PCM capsule role or structure"),
            "{label}: {}",
            refusal.reason
        );
        assert!(
            refusal
                .next_actions
                .iter()
                .any(|action| action.contains("single conserved capsule population")),
            "{label}: {:?}",
            refusal.next_actions
        );

        let recipe_path = weighed_record::recipe_file(&recipe);
        let recipe_path_str = recipe_path.to_str().unwrap();

        // Declared (--foam) command variant refuses at FoamComposition::from_batch.
        let mut declared = fixture::command();
        let recipe_idx = at(&declared, "--recipe") + 1;
        declared[recipe_idx] = recipe_path_str.to_owned();
        declared
            .extend(["--exclude", "more", "SYNTHETIC second conserved slot"].map(str::to_owned));
        let refused_declared = cli::execute(&declared);
        assert_cli_refused(
            refused_declared.exit_code,
            &refused_declared.output,
            r#""code":"FCHEM-ID-COMPOSITION-UNCLOSED""#,
            None,
            &format!("{label} declared"),
        );

        // Measured single (--balance-point) command variant refuses at WeighedThermalInventory::select.
        let refused_single = cli::execute_with_input(
            &single_args(recipe_path_str, "10", Some("5")),
            &mut single_record.as_bytes(),
        );
        assert_cli_refused(
            refused_single.exit_code,
            &refused_single.output,
            r#""code":"FCHEM-RUNG-OUT-OF-DOMAIN""#,
            None,
            &format!("{label} single"),
        );

        // Measured counted (--empirical) command variant refuses atomically on observation "a".
        let counted_record =
            weighing_record_for(&recipe, r#"["10", "11"]"#, Some(r#""5""#), retain_more);
        let refused_counted = cli::execute_with_input(
            &counted_args(recipe_path_str, "10", "11", Some("5")),
            &mut counted_record.as_bytes(),
        );
        assert_cli_refused(
            refused_counted.exit_code,
            &refused_counted.output,
            r#""code":"FCHEM-RUNG-OUT-OF-DOMAIN""#,
            Some(r#"observation \"a\""#),
            &format!("{label} counted"),
        );
    }
}
