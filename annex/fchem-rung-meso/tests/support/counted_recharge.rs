//! Compare the sample to independently run complete, unequal-mass articles.
use super::{at, cli, fixture, weighed_record};

fn row(source: &str, scale: &str, capsule: &str, specific: &str) -> Vec<String> {
    let mut args = [
        "--balance-point",
        scale,
        "0",
        "50",
        "0.85",
        "100",
        specific,
        source,
    ]
    .map(str::to_owned)
    .to_vec();
    for name in [
        "polyol_a",
        "polyol_b",
        "water",
        "deoa",
        "surfactant",
        "catalysts",
        "pmdi",
        "mpcm",
    ] {
        let reading = if name == "mpcm" { capsule } else { "10" };
        args.extend(["--feed-reading", name, reading].map(str::to_owned));
    }
    args
}

fn sample(rows: &[(&str, &[String])]) -> Vec<String> {
    let mut args = vec!["--empirical".into(), "synthetic \"count\"".into()];
    for (n, point) in rows {
        args.extend(["--count".into(), (*n).into()]);
        args.extend_from_slice(point);
    }
    args
}

fn run(selection: &[String], work: Option<u64>, success: bool) -> String {
    run_with_checks(selection, work, success, false)
}

fn run_with_checks(selection: &[String], work: Option<u64>, success: bool, co2: bool) -> String {
    run_history(selection, work, success, co2, "60")
}

fn run_history(
    selection: &[String],
    work: Option<u64>,
    success: bool,
    co2: bool,
    cooled_s: &str,
) -> String {
    let mut args = fixture::command();
    let stage = at(&args, "cooled");
    args[stage + 1] = cooled_s.to_owned();
    args[stage + 2] = cooled_s.to_owned();
    let recipe = args[at(&args, "--recipe") + 1].clone();
    let record = weighed_record::record(&std::fs::read_to_string(&recipe).unwrap())
        .replace(r#"mpcm = "10""#, r#"mpcm = ["10", "11"]"#);
    args.truncate(at(&args, "--foam"));
    let i = at(&args, "--physical-point");
    args.drain(i..i + 6);
    if let Some(limit) = work {
        let k = at(&args, "--controls") + 6;
        args[k] = limit.to_string();
    }
    args.extend_from_slice(selection);
    args.extend([
        "--weighed-article".into(),
        recipe,
        "-".into(),
        "--check-command".into(),
    ]);
    let record = if co2 {
        args.push("--check-co2".into());
        let example = include_str!("../../../../docs/examples/recipe_coupled_weighing.toml");
        assert_eq!(example.split_once("[pu]").unwrap().0, record);
        example.to_owned()
    } else {
        record
    };
    let out = cli::execute_with_input(&args, &mut record.as_bytes());
    if success {
        assert_eq!(
            out.exit_code, 0,
            "{selection:?} work={work:?} {}",
            out.output
        );
    } else {
        assert_eq!(out.exit_code, 2, "accepted {selection:?}");
        assert!(out.output.contains("fchem.refusal.v1"));
        for key in [r#""stage_means":"#, r#""observations":"#, r#""coupled":"#] {
            assert!(!out.output.contains(key), "{}", out.output);
        }
    }
    out.output
}

#[test]
fn counted_article_checks_use_each_observations_own_loss_and_calibration() {
    let a = row("a", "1", "10", "10");
    let b = row("b", "1.5", "11", "8");
    let selection = sample(&[("1", &a), ("3", &b)]);
    let work = Some(20_000_000);
    let checked = run_with_checks(&selection, work, true, true);
    assert_eq!(checked.matches(r#""selected_co2_check":"#).count(), 2);
    // Both readings imply more loss than the NCO inventory can support.
    // No retention fraction can make these into CO2-only histories.
    assert_eq!(
        checked
            .matches(r#""retained_fraction_if_only_co2":null"#)
            .count(),
        2
    );
    assert_eq!(checked.matches(r#""co2_check":"#).count(), 2);
    assert_eq!(checked.matches(r#""command_match":"#).count(), 2);
    assert!(checked.contains(r#""net_loss_g":"93/2","co2_ceiling_g":"8317701/3361360""#));
    let baseline = run(&selection, work, true);
    let means = |out: &str| {
        out.split_once(r#""stage_means":"#)
            .unwrap()
            .1
            .split_once(r#","observations":"#)
            .unwrap()
            .0
            .to_owned()
    };
    assert_eq!(means(&checked), means(&baseline));
}

fn number(text: &str, key: &str) -> f64 {
    text.split_once(&format!("\"{key}\":"))
        .unwrap()
        .1
        .split([',', '}'])
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
fn bounds(text: &str, key: &str) -> [f64; 2] {
    let field = text.split_once(&format!("\"{key}\":")).unwrap().1;
    [number(field, "lo"), number(field, "hi")]
}

#[test]
fn stage_means_weight_each_trajectory_after_its_own_mass_normalization() {
    let a = row("a", "1", "10", "10");
    let b = row("b", "1.5", "11", "8");
    let selection = sample(&[("1", &a), ("3", &b)]);
    // The single-body allowance now covers both full histories. Charging
    // one unit less than the actual joint cost must still refuse atomically.
    let budget = Some(5_000_000);
    let left = run(&a, budget, true);
    let right = run(&b, budget, true);
    let combined = run(&selection, budget, true);
    let used = number(&combined, "work_evaluations") as u64;
    assert!(used > 0 && used * 3 < 7_895_463);
    assert!(run(&selection, Some(used - 1), false).contains("work allowance"));
    println!("{combined}");
    assert_eq!(
        combined,
        run(&sample(&[("3", &b), ("1", &a)]), budget, true)
    );
    assert!(combined.contains(
        r#""model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[]"#
    ));
    assert!(combined.contains(r#""source":"synthetic \"count\"","count":4,"distinct":2"#));
    assert!(combined.contains(r#""mean_capsule_fraction":{"feed":"115/864","finished":"43/200"}"#));
    assert_eq!(combined.matches(r#""command_match":"#).count(), 2);
    assert!(combined.contains(&left));
    let (summary, reports) = combined.split_once(r#","observations":"#).unwrap();
    assert!(reports.contains(right.split_once(r#""stage_capacities":"#).unwrap().1));
    let means: Vec<_> = summary.split(r#""elapsed_s":"#).skip(1).collect();
    assert_eq!(means.len(), 2);
    let stages = |s: &str| -> Vec<String> {
        s.split_once(r#""coupled":"#)
            .unwrap()
            .1
            .split(r#""elapsed_s":"#)
            .skip(1)
            .map(str::to_owned)
            .collect()
    };
    let (u, v) = (stages(&left), stages(&right));
    assert_eq!((u.len(), v.len()), (4, 4));
    // Direct, ungrouped exponential integrations of the same fixture.
    for (stage, kelvin, joules, fraction) in [
        (
            &u[0],
            295.2051342803769,
            102.5671401885125,
            0.12066722375119118,
        ),
        (
            &u[1],
            294.9573357937724,
            283.88980161758326,
            0.33398800190303907,
        ),
        (
            &v[0],
            295.27958154358356,
            167.7489261502712,
            0.11960707746899904,
        ),
        (
            &v[1],
            295.2353257908596,
            457.3865209973893,
            0.3261222966113293,
        ),
    ] {
        assert!((number(stage, "temperature_k") - kelvin).abs() < 1e-9);
        assert!((number(stage, "released_crystallization_energy_j") - joules).abs() < 1e-7);
        assert!((number(stage, "crystallized_energy_fraction") - fraction).abs() < 1e-10);
    }
    for (i, mean) in means.iter().enumerate() {
        for (key, raw) in [
            ("temperature", "temperature_k"),
            (
                "released_crystallization_energy",
                "released_crystallization_energy_j",
            ),
        ] {
            let expected = (number(&u[i], raw) + 3.0 * number(&v[i], raw)) / 4.0;
            let [lo, hi] = bounds(mean, key);
            assert!(lo <= expected && expected <= hi && hi - lo < 1e-9);
        }
        for key in ["available_total", "available_per_final_mass"] {
            let x = bounds(&u[2 + i], key);
            let y = bounds(&v[2 + i], key);
            let actual = bounds(mean, key);
            for j in 0..2 {
                let expected = (x[j] + 3.0 * y[j]) / 4.0;
                assert!(
                    (actual[j] - expected).abs() < 1e-9,
                    "{i} {key} {actual:?} {expected}"
                );
            }
        }
        // Dividing pooled energy by pooled mass gives a different estimand.
        let pooled = bounds(mean, "available_total")[0] / ((50.0 + 3.0 * 75.0) / 4.0);
        assert!((bounds(mean, "available_per_final_mass")[0] - pooled).abs() > 1e-4);
    }
}

#[test]
fn a_longer_bath_crosses_the_growth_front_for_both_articles() {
    let a = row("a", "1", "10", "10");
    let b = row("b", "1.5", "11", "8");
    let selection = sample(&[("1", &a), ("3", &b)]);
    // Direct reintegration of every birth exhausted the whole allowance
    // before finishing b. The accepted step and precision controls stand.
    let full = run_history(&selection, Some(20_000_000), true, true, "240");
    let (means, observations) = full.split_once(r#","observations":"#).unwrap();
    assert_eq!(means.matches(r#""elapsed_s":"300""#).count(), 1);
    let mut articles = 0;
    for row in observations.split(r#""coupled":"#).skip(1) {
        let (_, last) = row.split_once(r#""elapsed_s":"300""#).unwrap();
        assert!(
            number(last, "crystallized_energy_fraction")
                > number(row, "crystallized_energy_fraction")
        );
        assert!(number(last, "energy_residual_j").abs() < 1e-5);
        articles += 1;
    }
    assert_eq!(articles, 2);
}

#[test]
fn occurrence_counts_are_weights_and_all_histories_share_one_work_limit() {
    let a = row("--count", "1", "10", "10");
    let b = row("b", "1", "10", "10");
    let single = run(&sample(&[("4294967295", &a)]), Some(20_000_000), true);
    let used = number(&single, "work_evaluations") as u64;
    assert!(used > 0);
    let both = sample(&[("4294967295", &a), ("4294967295", &b)]);
    let output = run(&both, Some(2 * used), true);
    assert!(output.contains(r#""count":8589934590,"distinct":2"#));
    assert_eq!(number(&output, "work_evaluations") as u64, 2 * used);
    assert!(run(&both, Some(2 * used - 1), false).contains("work allowance"));
}

#[test]
fn a_bad_observation_cannot_leave_a_partial_thermal_answer() {
    let a = row("a", "1", "10", "10");
    let b = row("b", "1", "10", "10");
    let mut extra = b.clone();
    extra.extend(["--feed-reading", "mpcm", "10"].map(str::to_owned));
    let mut bad_article = b.clone();
    bad_article[3] = "51".into();
    let refused = run(&sample(&[("1", &a), ("1", &bad_article)]), None, false);
    assert!(
        refused.contains(r#""code":"FCHEM-DATA-COMPOSITION-ENCLOSURE""#),
        "{refused}"
    );
    for bad in [
        sample(&[]),
        sample(&[("1", &a), ("0", &b)]),
        sample(&[("1", &a), ("4294967296", &b)]),
        sample(&[("1", &a), ("1", &a)]),
        sample(&[("1", &a), ("1", &extra)]),
        sample(&[("1", &a), ("1", &b[..b.len() - 3])]),
        sample(&[("1", &a), ("1", &row("b", "1", "12", "10"))]),
        sample(&[("1", &a), ("1", &row("b", "1", "10", "15"))]),
        [a.clone(), sample(&[("1", &b)])].concat(),
    ] {
        run(&bad, None, false);
    }
}
