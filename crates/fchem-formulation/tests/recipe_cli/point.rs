use super::{COATING, args, cli};
use std::io;

#[path = "replay.rs"]
mod replay;

const RECIPE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/recipes/illustrative-2k-pu-a.toml"
);
const RECORD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/weighings/illustrative-2k-pu-a.toml"
);
const BATCH: &str = include_str!("../data/weighings/illustrative-2k-pu-a.toml");
const SELECTION: &str = "--balance-point 1.01 -0.01 illustrative-selection \
    --feed-reading polyester_diol 70 --feed-reading triol 10 --feed-reading solvent 40 \
    --feed-reading catalyst 0.05 --feed-reading water 0.06 --feed-reading hdi_trimer 41.5 \
    --article-reading 125";

fn command(recipe: &str, record: &str, options: &str) -> Vec<String> {
    let mut a = args(&["weighed", recipe, record]);
    a.extend(options.split_ascii_whitespace().map(str::to_owned));
    a
}

fn run(batch: &str, options: &str) -> cli::CliOutcome {
    cli::execute(&command(RECIPE, "-", options), &mut batch.as_bytes())
}

#[test]
fn water_co2_check_keeps_the_joint_minimum_and_each_selection_separate() {
    let base = run(BATCH, SELECTION);
    assert!(!base.output.contains("co2_check"));
    let checked = run(BATCH, &format!("--check-co2 --check-command {SELECTION}"));
    assert_eq!(checked.exit_code, 0, "{}", checked.output);
    assert_eq!(
        checked.output,
        run(BATCH, &format!("--check-command --check-co2 {SELECTION}")).output
    );
    // At the minimum s=0.99, o=-0.01, loss=34.8079 g and water=0.0494 g.
    // The independently selected weighing has 0.0506 g of water. Both
    // ceilings here are water-limited, 44.009 * water / 18.015.
    for field in [
        r#""excess_loss_lower_g":"6248902739/180150000","net_loss_g":"348079/10000","co2_ceiling_g":"10870223/90075000""#,
        r#""excess_loss_lower_g":"6629968361/180150000","net_loss_g":"369261/10000","co2_ceiling_g":"11134277/90075000""#,
    ] {
        assert!(checked.output.contains(field), "{}", checked.output);
    }
    assert_eq!(
        checked
            .output
            .matches("water-co2-alone-insufficient")
            .count(),
        2
    );
    let sample = format!(
        "--check-co2 --empirical sample --count 3 {SELECTION} --count 1 {}",
        SELECTION
            .replace("illustrative-selection", "second")
            .replace("125", "126")
    );
    let out = run(BATCH, &sample);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    assert_eq!(out.output.matches(r#""co2_check":"#).count(), 4);
    assert_eq!(out.output.matches("6248902739/180150000").count(), 2);
    assert_eq!(out.output.matches("6629968361/180150000").count(), 1);
    let malformed = run(BATCH, &sample.replace("126", "127"));
    assert_eq!(malformed.exit_code, 2);
    assert!(!malformed.output.contains("co2_check"));
}

#[test]
fn selected_foam_balance_explains_a_retention_requirement_without_claiming_conversion() {
    let recipe = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/recipes/illustrative-visco-pcm-b.toml"
    );
    let batch = include_str!("../../../../docs/examples/recipe_foam_balance.toml");
    let options = "--check-co2 --balance-point 1 0 foam \
        --feed-reading polyol_a 70 --feed-reading polyol_b 30 --feed-reading water 1.8 \
        --feed-reading deoa 0.5 --feed-reading surfactant 1 --feed-reading catalysts 0.3 \
        --feed-reading mpcm 15 --feed-reading pmdi 46.4 --article-reading 163";
    let run = |options: &str| cli::execute(&command(recipe, "-", options), &mut batch.as_bytes());
    let out = run(options);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    // 165 - 163 = 2 g. At exhaustion the lower extent is
    // (46.4*0.305/42.017 - (70*58 + 30*180)/56105 - 0.5*3/105.14)/2,
    // the upper extent is 1.8/18.015. Invert r = 1 - 2/(44.009*extent).
    assert_eq!(
        out.output.matches("if_limiting_reagent_exhausted").count(),
        1
    );
    for field in [
        r#""model_status":"Estimated","admitted":false,"used_in_prediction":false"#,
        r#""water_extent":{"lo":"54505380603/708152081014","hi":"120/1201","unit":"mol"}"#,
        r#""minimum_retained_co2_g":"140346161847061/101164583002000""#,
        r#""retained_fraction_if_only_co2":{"lo":"140346161847061/342675327851061","hi":"71977/132027","unit":"1"}"#,
    ] {
        assert!(
            out.output.contains(field),
            "missing {field} in {}",
            out.output
        );
    }
    let high_loss = run(&options.replace("163", "160"));
    assert_eq!(high_loss.exit_code, 0);
    assert!(
        high_loss
            .output
            .contains(r#""retained_fraction_if_only_co2":null"#)
    );
    assert!(
        !run("--check-co2")
            .output
            .contains("if_limiting_reagent_exhausted")
    );
}

#[test]
fn zero_excess_is_inconclusive_and_partial_records_cannot_answer() {
    let close = BATCH.replace(r#"["124", "126"]"#, r#""161.1""#);
    let result = run(&close, "--check-co2");
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(
        result
            .output
            .contains(r#""status":"inconclusive","excess_loss_lower_g":"0""#)
    );
    let (feed, rest) = BATCH.split_once("[pu]").unwrap();
    let (pu, finished) = rest.split_once("[article]").unwrap();
    for partial in [
        format!("{feed}[pu]{pu}"),
        format!("{feed}[article]{finished}"),
    ] {
        let out = run(&partial, "--check-co2");
        assert_eq!(out.exit_code, 2);
        assert!(out.output.contains("FCHEM-DATA-COMPOSITION-ENCLOSURE"));
        assert!(!out.output.contains("co2_ceiling_g"));
    }
    assert_eq!(run(BATCH, "--check-co2 --check-co2").exit_code, 2);
    let label = run(
        BATCH,
        &SELECTION.replace("illustrative-selection", "--check-co2"),
    );
    assert_eq!(label.exit_code, 0);
    assert!(!label.output.contains("co2_check"));
}

#[test]
fn counted_sample_preserves_each_full_report_and_fails_atomically() {
    let second = SELECTION
        .replace("illustrative-selection", "other")
        .replace("--article-reading 125", "--article-reading 126")
        .replace("1.01", "1.00");
    let sample = format!("--empirical observations --count 1 {SELECTION} --count 3 {second}");
    let out = run(BATCH, &sample);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    let a = run(BATCH, SELECTION);
    let b = run(BATCH, &second);
    assert_eq!((a.exit_code, b.exit_code), (0, 0));
    assert!(
        out.output
            .contains(r#""counts":{"illustrative-selection":1,"other":3}"#)
    );
    assert!(
        out.output
            .contains(&format!(r#""reports":[{},{}]"#, a.output, b.output))
    );
    assert_eq!(out.output.matches(r#""balance_point":"#).count(), 2);
    for bad in [
        sample.replace("other", "illustrative-selection"),
        sample.replace("--count 3", "--count 0"),
        sample.replace("--count 3", "--count 4294967296"),
        sample.replace("1.00", "2.00"),
        sample.replace("--article-reading 126", "--article-reading 127"),
        sample.replace("--article-reading 126", ""),
        format!("{sample} --count 1"),
        format!("{sample} --count 1 --balance-point 1 0 missing --feed-reading water 0.06"),
    ] {
        let out = run(BATCH, &bad);
        assert_ne!(out.exit_code, 0, "{bad}");
        assert!(!out.output.contains(r#""reports":"#));
        assert!(out.output.contains("FCHEM-DATA-COMPOSITION-ENCLOSURE"));
    }
}

#[test]
fn the_shared_command_witness_does_not_replace_the_selected_balance_point() {
    for options in ["", SELECTION] {
        let base = run(BATCH, options);
        let checked = run(BATCH, &format!("--check-command {options}"));
        assert_eq!(checked.exit_code, 0, "{}", checked.output);
        let (prefix, result) = checked.output.split_once(r#","command_match":"#).unwrap();
        assert_eq!(format!("{prefix}}}"), base.output);
        assert!(prefix.contains(r#""admitted":false"#));
        assert!(result.contains(r#""all_slots_individually_compatible":true"#));
        assert_eq!(result.matches(r#""contains_programmed":true"#).count(), 6);
        assert!(
            result.ends_with(concat!(
                r#""status":"compatible","feasible_scale":{"lo":"1","hi":"1","unit":"1"},"#,
                r#""witness":{"scale":"1","offset_g":"0","indicated_g":{"catalyst":"1/20","#,
                r#""hdi_trimer":"87151535349/2098471270","polyester_diol":"70","solvent":"40","#,
                r#""triol":"10","water":"3/50"}}}}"#
            )),
            "{result}"
        );
    }
    // The name of a selection is data even when it happens to look like a flag.
    let named = run(
        BATCH,
        &SELECTION.replace("illustrative-selection", "--check-command"),
    );
    assert_eq!(named.exit_code, 0);
    assert!(!named.output.contains("command_match"));
}

#[test]
fn one_milligram_shift_is_jointly_impossible_despite_six_individually_possible_masses() {
    let shifted = BATCH.replace(r#"water = "0.06""#, r#"water = "0.061""#);
    let checked = run(&shifted, "--check-command");
    assert_eq!(checked.exit_code, 0, "{}", checked.output);
    let (prefix, result) = checked.output.split_once(r#","command_match":"#).unwrap();
    assert_eq!(format!("{prefix}}}"), run(&shifted, "").output);
    assert!(result.contains(r#""all_slots_individually_compatible":true"#));
    assert_eq!(result.matches(r#""contains_programmed":true"#).count(), 6);
    // Catalyst's lower line and water's upper line need 11/1000·s <= 1/100, so s <= 10/11; the balance
    // says s >= 99/100. The certificate names exactly those three constraints.
    assert!(
        result.ends_with(concat!(
            r#""status":"incompatible","feasible_scale":null,"witness":null,"#,
            r#""conflict":{"kind":"crossing","slots":["catalyst","water"],"#,
            r#""floor":{"source":"calibration","scale":"99/100"},"#,
            r#""ceiling":{"source":"pair","scale":"10/11","#,
            r#""lower":{"slot":"catalyst","mass_g":"1/20","reading_g":"1/20"},"#,
            r#""upper":{"slot":"water","mass_g":"3/50","reading_g":"61/1000"}}}}}"#
        )),
        "{result}"
    );

    let outside = BATCH.replace(r#"water = "0.06""#, r#"water = "0.078""#);
    let beyond = run(&outside, "--check-command");
    assert_eq!(beyond.exit_code, 0, "{}", beyond.output);
    assert!(
        beyond.output.contains(concat!(
            r#""conflict":{"kind":"crossing","slots":["water"],"#,
            r#""floor":{"source":"calibration","scale":"99/100"},"#,
            r#""ceiling":{"source":"pair","scale":"35/39","#,
            r#""lower":{"slot":null,"mass_g":"-1/100","reading_g":"0"},"#,
            r#""upper":{"slot":"water","mass_g":"3/50","reading_g":"39/500"}}}"#
        )),
        "{}",
        beyond.output
    );

    let outside = BATCH.replace(r#"water = "0.06""#, r#"water = "0.08""#);
    let checked = run(&outside, "--check-command");
    assert_eq!(checked.exit_code, 0, "{}", checked.output);
    assert!(
        checked
            .output
            .contains(r#""all_slots_individually_compatible":false"#)
    );
    assert_eq!(
        checked
            .output
            .matches(r#""contains_programmed":false"#)
            .count(),
        1
    );
    // At 80 mg water alone contradicts the balance: o >= -1/100 and o <= 3/50 - 2/25·s need s <= 7/8.
    assert!(checked.output.contains(concat!(
        r#""conflict":{"kind":"crossing","slots":["water"],"#,
        r#""floor":{"source":"calibration","scale":"99/100"},"#,
        r#""ceiling":{"source":"pair","scale":"7/8","#,
        r#""lower":{"slot":null,"mass_g":"-1/100","reading_g":"0"},"#,
        r#""upper":{"slot":"water","mass_g":"3/50","reading_g":"2/25"}}}"#
    )));
}

#[test]
fn invalid_command_flags_are_rejected_before_input_is_read() {
    for options in [
        "--check-command --check-command".to_owned(),
        format!("{SELECTION} --check-command"),
        "--check-command --bogus".to_owned(),
    ] {
        let mut input = BATCH.as_bytes();
        let out = cli::execute(&command(RECIPE, "-", &options), &mut input);
        assert_eq!(out.exit_code, 2);
        assert!(out.output.contains("FCHEM-DATA-COMPOSITION-ENCLOSURE"));
        assert!(!out.output.contains("command_match"));
        assert_eq!(input, BATCH.as_bytes());
    }
}

#[test]
fn selected_balance_reconciles_all_six_weighings_and_the_whole_article() {
    let original = run(BATCH, "");
    assert_eq!(original.exit_code, 0, "{}", original.output);
    let selected = run(BATCH, SELECTION);
    assert_eq!(selected.exit_code, 0, "{}", selected.output);
    assert!(!selected.output.contains('\n'));
    let (prefix, point) = selected.output.split_once(r#","balance_point":"#).unwrap();
    assert!(prefix.contains(concat!(
        r#""normalization":{"class":"AffineOverPositiveAffine","offset_over_scale":{"lo":"-1/99","hi":"1/99","unit":"g"},"#,
        r#""total_over_scale_min_g":"531793/3300","groups":["#,
        r#"{"group":"package-A","members":["catalyst","polyester_diol","solvent","triol","water"],"#,
        r#""feed_fraction":{"lo":"1185619/1597359","hi":"1192559/1602519","unit":"1"},"residual_gap":"0"},"#,
        r#"{"group":"package-B","members":["hdi_trimer"],"feed_fraction":{"lo":"409960/1602519","hi":"411740/1597359","unit":"1"},"residual_gap":"0"},"#,
        r#"{"group":"solids","members":["catalyst","hdi_trimer","polyester_diol","triol","water"],"#,
        r#""feed_fraction":{"lo":"1200469/1597359","hi":"1207409/1602519","unit":"1"},"residual_gap":"0"}]}"#
    )), "{prefix}");
    // Byte-identical command, hashes, calibration, full projections, PU and retention inputs.
    assert_eq!(format!("{prefix}}}"), original.output);
    // In 0.0001 g units, the six corrected masses are 405, 419050, 706900,
    // 403900, 100900, 506. The article has one offset, the feed has six.
    assert_eq!(
        point,
        concat!(
            r#"{"source":"illustrative-selection","conditional":true,"admitted":false,"scale":"101/100","offset_g":"-1/100","#,
            r#""corrected_total_g":"1631661/10000","groups":["#,
            r#"{"group":"package-A","corrected_g":"1212611/10000","feed_fraction":"1212611/1631661"},"#,
            r#"{"group":"package-B","corrected_g":"8381/200","feed_fraction":"419050/1631661"},"#,
            r#"{"group":"solids","corrected_g":"1227761/10000","feed_fraction":"1227761/1631661"}],"slots":["#,
            r#"{"slot":"catalyst","indicated_g":"1/20","corrected_g":"81/2000","fraction":"135/543887"},"#,
            r#"{"slot":"hdi_trimer","indicated_g":"83/2","corrected_g":"8381/200","fraction":"419050/1631661"},"#,
            r#"{"slot":"polyester_diol","indicated_g":"70","corrected_g":"7069/100","fraction":"706900/1631661"},"#,
            r#"{"slot":"solvent","indicated_g":"40","corrected_g":"4039/100","fraction":"403900/1631661"},"#,
            r#"{"slot":"triol","indicated_g":"10","corrected_g":"1009/100","fraction":"100900/1631661"},"#,
            r#"{"slot":"water","indicated_g":"3/50","corrected_g":"253/5000","fraction":"506/1631661"}],"#,
            r#""pu_index":{"lo":"185842080200625/1845350673448","hi":"9360390169732875/84614059727086","unit":"index"},"#,
            r#""article":{"indicated_g":"125","corrected_g":"3156/25","unassigned_net_loss_g":"369261/10000","#,
            r#""retained":[{"slot":"catalyst","fraction":"27/84160"},{"slot":"triol","fraction":"1009/12624"}],"#,
            r#""remainder_fraction":"232219/252480"}}}"#
        )
    );
    let reordered = SELECTION.replace(
        "--feed-reading polyester_diol 70 --feed-reading triol 10",
        "--feed-reading triol 10 --feed-reading polyester_diol 70",
    );
    for (recipe, record, input) in [(RECIPE, RECORD, ""), ("-", RECORD, COATING)] {
        let out = cli::execute(&command(recipe, record, &reordered), &mut input.as_bytes());
        assert_eq!(out.output, selected.output);
    }
}

#[test]
fn feed_only_keeps_one_selection_separate_from_the_full_projections() {
    let feed = BATCH.split_once("[article]").unwrap().0;
    let options = SELECTION.split_once(" --article-reading").unwrap().0;
    let mut command = command(RECIPE, "-", options);
    command[6] = "trial \"A\"".to_owned();
    let result = cli::execute(&command, &mut feed.as_bytes());
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert!(result.output.contains(r#""source":"trial \"A\"""#));
    assert!(!result.output.contains(r#""article":"#));
    assert!(
        result
            .output
            .contains(r#""pu_index":{"lo":"185842080200625/1845350673448""#)
    );
    let without_pu = run(feed.split_once("[pu]").unwrap().0, options);
    assert_eq!(without_pu.exit_code, 0, "{}", without_pu.output);
    assert!(!without_pu.output.contains("pu_index"));
    assert!(
        result
            .output
            .contains(r#""corrected_total_g":"1631661/10000""#)
    );
    assert_eq!(run(feed, SELECTION).exit_code, 2);
    assert_eq!(run(BATCH, options).exit_code, 2);
}

#[test]
fn incomplete_duplicate_or_unsupported_selections_refuse_without_partial_results() {
    for invalid in [
        SELECTION.replace("1.01", "1.02"),
        SELECTION.replace("-0.01", "0.011"),
        SELECTION.replace(" 125", " 127"),
        SELECTION.replace("triol 10", "triol 11"),
        SELECTION.replace("triol 10", "unknown 10"),
        SELECTION.replace("--feed-reading triol 10", ""),
        SELECTION.replace("water 0.06", "water 1/0"),
        format!("{SELECTION} --feed-reading triol 10"),
        format!("{SELECTION} --article-reading 125"),
        format!("{SELECTION} --balance-point 1 0 again"),
        format!("{SELECTION} --unknown"),
        format!("{SELECTION} --feed-reading"),
        "--feed-reading triol 10".to_owned(),
        "--balance-point 1 0 sample".to_owned(),
    ] {
        let failure = run(BATCH, &invalid);
        assert_eq!(failure.exit_code, 2, "{invalid}");
        assert!(
            failure.output.contains(r#""ok":false"#),
            "{}",
            failure.output
        );
        assert!(!failure.output.contains("corrected_total"));
        assert!(!failure.output.contains("balance_point"));
    }
    for source in ["", "  ", "trial\nB"] {
        let mut command = command(RECIPE, RECORD, SELECTION);
        command[6] = source.into();
        let bad = cli::execute(&command, &mut io::empty());
        assert_eq!(bad.exit_code, 2);
        assert!(bad.output.contains("FCHEM-DATA-COMPOSITION-ENCLOSURE"));
    }
}

/// BD-554.01, weighing slice only. Vary the dispenses, calibration and retained
/// shares of one coating. A weighing record does not identify reaction extents.
#[test]
fn joint_weighings_change_the_balance_but_preserve_the_command() {
    use super::support::{Input, Log, Rng, input_of, master_seed};
    use fchem_formulation::Rational;
    use std::time::Instant;

    const CASES: usize = 1_000;
    let start = Instant::now();
    let seed = master_seed(55401);
    let mut rng = Rng::new(seed);
    let baseline = run(BATCH, "");
    assert_eq!(baseline.exit_code, 0, "{}", baseline.output);
    let original = baseline.output.strip_suffix('}').unwrap();
    let id = |text: &str| {
        text.split(r#""formulation_id":""#)
            .nth(1)
            .and_then(|v| v.split('"').next())
            .unwrap_or("absent")
            .to_owned()
    };
    let before = id(original);
    assert_ne!(before, "absent");
    let mut log = Log::new("coating_balance_point.jsonl", "BD-554.01");
    let record = |log: &mut Log, count: usize, outcome| {
        log.record(
            "illustrative-2k-pu-a",
            vec![
                ("recipe".into(), input_of(COATING)),
                ("weighing".into(), input_of(BATCH)),
                ("generator".into(), input_of(include_str!("point.rs"))),
                ("seed".into(), Input::Seed(seed)),
                ("cases".into(), input_of(&CASES.to_string())),
            ],
            vec![("cases".into(), count.to_string())],
            outcome,
            None,
            start,
        );
    };
    for case in 0..CASES {
        // Independent integer oracle in units of 10^-5 g. Indications are
        // centigrams, the scale is in thousandths and the offset in mg.
        let scale = 990 + rng.below(21) as i128;
        let offset = rng.below(21) as i128 - 10;
        let reading = |n: i128| scale * n + offset * 100;
        let diol = 6990 + rng.below(21) as i128;
        let triol = 990 + rng.below(21) as i128;
        let solvent = 3990 + rng.below(21) as i128;
        let iso = 4140 + rng.below(21) as i128;
        let article = 12400 + rng.below(201) as i128;
        let slots = [
            ("polyester_diol", diol),
            ("triol", triol),
            ("solvent", solvent),
            ("hdi_trimer", iso),
            ("catalyst", 5),
            ("water", 6),
        ];
        let mut options = format!(
            "--balance-point {scale}/1000 {offset}/1000 generated --article-reading {article}/100"
        );
        for (slot, value) in slots {
            options.push_str(&format!(" --feed-reading {slot} {value}/100"));
        }
        let out = run(BATCH, &options);
        let total = slots.iter().map(|&(_, v)| reading(v)).sum::<i128>();
        let mass = reading(article);
        let grams = |n| Rational::new(n, 100_000).unwrap();
        let package_b = reading(iso);
        let package_a = total - package_b;
        let remainder = Rational::new(mass - reading(triol) - reading(5), mass).unwrap();
        let ok = out.exit_code == 0
            && out
                .output
                .strip_prefix(original)
                .and_then(|s| s.strip_prefix(r#","balance_point":"#))
                .is_some_and(|point| {
                    point.contains(&format!(r#""corrected_total_g":"{}""#, grams(total)))
                        && [("package-A", package_a), ("package-B", package_b), ("solids", total - reading(solvent))].iter().all(|&(key, sum)| {
                            point.contains(&format!(
                                r#""group":"{key}","corrected_g":"{}","feed_fraction":"{}""#,
                                grams(sum), Rational::new(sum, total).unwrap()
                            ))
                        })
                        && point.contains(&format!(
                            r#""unassigned_net_loss_g":"{}""#,
                            grams(total - mass)
                        ))
                        && point.contains(&format!(r#""remainder_fraction":"{remainder}""#))
                        && slots.iter().all(|&(slot, v)| {
                            let indicated = Rational::new(v, 100).unwrap();
                            let fraction = Rational::new(reading(v), total).unwrap();
                            point.contains(&format!(
                                r#""slot":"{slot}","indicated_g":"{indicated}","corrected_g":"{}","fraction":"{fraction}""#,
                                grams(reading(v))
                            ))
                        })
                });
        if !ok {
            record(&mut log, case + 1, "FAIL");
            log.emit();
            panic!(
                "seed={seed} case={case} before={before} after={} options={options} output={}",
                id(&out.output),
                out.output
            );
        }
    }
    record(&mut log, CASES, "PASS");
    log.emit();
}
