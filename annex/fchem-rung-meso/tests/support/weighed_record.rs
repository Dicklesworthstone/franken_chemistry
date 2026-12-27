//! One synthetic whole-article balance record shared by both recharge command paths.
pub fn record(recipe: &str) -> String {
    use fchem_formulation::{IngredientRef, RecipeDecl};
    let spec = RecipeDecl::from_toml(recipe)
        .unwrap()
        .compile()
        .unwrap()
        .spec;
    let IngredientRef::PcmSubassembly { core, .. } = spec.slots()["mpcm"].ingredient() else {
        panic!("expected a capsule in the foam control");
    };
    format!(
        r#"schema = "fchem.weighing.v1"
origin = "illustrative"
formulation_id = "{}"
programmed_total_g = "80"
source = "synthetic feed record"
calibration_source = "synthetic balance"
scale = ["1", "2"]
offset_g = "0"
[indicated_g]
polyol_a = "10"
polyol_b = "10"
water = "10"
deoa = "10"
surfactant = "10"
catalysts = "10"
mpcm = "10"
pmdi = "10"
[article]
feed_source = "synthetic feed record"
calibration_source = "synthetic balance"
source = "whole pad after conditioning"
indicated_g = "50"
[article.retained]
mpcm = "synthetic complete capsule retention"
[article.latent]
capsule_slot = "mpcm"
branch = "melting"
core_retention_source = "synthetic conserved core loading"
enthalpy_transfer_source = "synthetic complete melting scan"
[article.latent.dsc]
core_ingredient_id = "{}"
document_blake3 = "blake3:{}"
revision = "synthetic r1"
tier = "T-OPEN"
basis = "J/g-core"
source = "synthetic measurement-format control"
enthalpy = ["180", "200"]
branch = "melting"
scan_rate_k_per_min = "5"
cycle_index = "2"
thermal_history = "second heating after full crystallization"
"#,
        spec.id().display(),
        core.id().display(),
        "aa".repeat(32)
    )
}

/// Preserve the recipe's total dose while assigning five parts to another slot.
pub fn split_pcm_recipe(base_recipe: &str, second_slot: &str) -> String {
    const MPCM_ROW: &str = r#"  { name = "mpcm", role = "pcm_capsule", subassembly = "mpcm-core-shell", amount = "15" },"#;
    assert!(base_recipe.contains(MPCM_ROW));
    let replacement = format!(
        "  {{ name = \"mpcm\", role = \"pcm_capsule\", subassembly = \"mpcm-core-shell\", amount = \"10\" }},\n  {second_slot}"
    );
    base_recipe.replacen(MPCM_ROW, &replacement, 1)
}

pub fn weighing_record_for(
    recipe_text: &str,
    mpcm_indicated: &str,
    more_indicated: Option<&str>,
    retain_more: bool,
) -> String {
    let mut record = record(recipe_text).replacen(
        r#"programmed_total_g = "80""#,
        r#"programmed_total_g = "85""#,
        1,
    );
    let mpcm_line = match more_indicated {
        Some(more) => format!("mpcm = {mpcm_indicated}\nmore = {more}"),
        None => format!("mpcm = {mpcm_indicated}"),
    };
    assert!(record.contains(r#"mpcm = "10""#));
    record = record.replacen(r#"mpcm = "10""#, &mpcm_line, 1);
    if retain_more {
        let retained_mpcm = r#"mpcm = "synthetic complete capsule retention""#;
        let retain_both = concat!(
            "mpcm = \"synthetic complete capsule retention\"\n",
            "more = \"synthetic complete second capsule retention\"",
        );
        assert!(record.contains(retained_mpcm));
        record = record.replacen(retained_mpcm, retain_both, 1);
    }
    record
}

/// Leave stdin available for the experimentally varied weighing record.
pub fn recipe_file(text: &str) -> std::path::PathBuf {
    use std::io::Write;
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = base.join(format!("split-pcm-{}-{stamp}.toml", std::process::id()));
    let mut file = std::fs::File::create_new(&path).unwrap();
    file.write_all(text.as_bytes()).unwrap();
    path
}

/// Two heating scans share the same uncertain correction gain. The ratio must
/// cancel that gain, while the DSC used by the forward model stays unchanged.
pub fn paired(record: &str) -> String {
    let first = record.replace(r#"enthalpy = ["180", "200"]"#, "")
        + r#"
[article.latent.dsc.trace]
sign_convention = "endotherm-positive"
sample_mass_mg = "2"
correction_gain = ["1", "10/9"]
window_correction_mj = "0"
reduction_source = "synthetic baseline and gain"
samples = [["0","0","0"], ["1","360","0"], ["2","0","0"]]
[article.latent.dsc.trace.tail]
method = "bounded"
indicated_mj = "0"
source = "complete synthetic event"
"#;
    let (_, scan) = first.split_once("[article.latent.dsc]").unwrap();
    let second = scan
        .replace("article.latent.dsc.", "article.latent.repeat.dsc.")
        .replace("synthetic r1", "synthetic r2")
        .replace(&"aa".repeat(32), &"bb".repeat(32))
        .replace("cycle_index = \"2\"", "cycle_index = \"3\"")
        .replace(
            "second heating after full crystallization",
            "repeat heating after rest",
        )
        .replace("\"360\"", "\"180\"");
    format!(
        r#"{first}
[pu]
residual_water_g = "1"
residual_water_source = "synthetic moisture in physical grams"
[pu.inactive]
surfactant = "synthetic inactive"
catalysts = "synthetic inactive"
mpcm = "synthetic intact capsules"
[article.latent.repeat]
duration_s = "1800"
temperature_k = ["289","291"]
matching_source = "same specimen mass and gain"
conditioning_source = "full reference melt and declared rest"
[article.latent.repeat.dsc]{second}"#
    )
}

/// Exercise the exact same option and output contract in both recharge commands.
pub fn check_command(args: &[String], recipe: &str, record: &str, original: &str) {
    use fchem_formulation::{Rational, RecipeDecl};
    let run = |args: &[String], doc: &str| {
        let out = super::cli::execute_with_input(args, &mut doc.as_bytes());
        assert_eq!(out.exit_code, 0, "{}", out.output);
        out.output
    };
    let check = |args: &[String], doc: &str, baseline: &str| {
        assert!(!baseline.contains("command_match"));
        let mut checked = args.to_vec();
        checked.push("--check-command".into());
        let output = run(&checked, doc);
        let (prefix, tail) = output.split_once(r#","command_match":"#).unwrap();
        let (diagnostic, rest) = tail.split_once(r#"},"weighing":"#).unwrap();
        // Removing exactly the optional field must recover the complete original
        // inventory, history, selected point (if present) and capacity bytes.
        assert_eq!(format!(r#"{prefix}}},"weighing":{rest}"#), baseline);
        assert_eq!(diagnostic.matches(r#""contains_programmed":"#).count(), 8);
        diagnostic.to_owned()
    };
    let mismatch = check(args, record, original);
    assert!(mismatch.contains(r#""status":"incompatible","feasible_scale":null,"witness":null"#));
    assert!(mismatch.contains(r#""all_slots_individually_compatible":false"#));

    let mut gas = args.to_vec();
    gas.push("--check-co2".into());
    let missing = super::cli::execute_with_input(&gas, &mut record.as_bytes());
    assert_eq!(missing.exit_code, 2);
    assert!(missing.output.contains("water-derived CO2"));
    assert!(!missing.output.contains("next_melt_capacity"));
    let with_pu = paired(record);
    let baseline = run(args, &with_pu);
    let checked = run(&gas, &with_pu);
    let (prefix, tail) = checked.split_once(r#","co2_check":"#).unwrap();
    let (diagnostics, rest) = tail.split_once(r#","rest_repeat":"#).unwrap();
    assert_eq!(format!(r#"{prefix},"rest_repeat":{rest}"#), baseline);
    // Water is in excess. At most 31.5% of the 10 g as-supplied stream
    // is NCO, and the coupled selection scales the whole feed by 1.5.
    assert!(diagnostics.contains(r#""net_loss_g":"30","co2_ceiling_g":"2772567/1680680""#));
    if args.iter().any(|arg| arg == "--balance-point") {
        assert!(diagnostics.contains(r#""selected_co2_check":"#));
        assert!(diagnostics.contains(r#""net_loss_g":"45","co2_ceiling_g":"8317701/3361360""#));
        assert!(diagnostics.contains(r#""retained_fraction_if_only_co2":null"#));
    } else {
        assert!(!diagnostics.contains("selected_co2_check"));
        assert!(!diagnostics.contains("if_limiting_reagent_exhausted"));
    }
    gas.push("--check-co2".into());
    let duplicate = super::cli::execute_with_input(&gas, &mut with_pu.as_bytes());
    assert_eq!(duplicate.exit_code, 2);

    // Use the exact feed fractions for an 80 g command. All slots now agree
    // only at scale 1. The coupled history still selects scale 1.5.
    let compiled = RecipeDecl::from_toml(recipe).unwrap().compile().unwrap();
    let fractions = compiled.spec.basis("feed").unwrap().fractions();
    let mut consistent = record.to_owned();
    let mut selected = args.to_vec();
    for (name, fraction) in fractions {
        let mass = fraction.checked_mul(Rational::integer(80)).unwrap();
        consistent = consistent.replace(
            &format!(r#"{name} = "10""#),
            &format!(r#"{name} = "{mass}""#),
        );
        if let Some(i) = selected
            .windows(2)
            .position(|w| w[0] == "--feed-reading" && w[1] == *name)
        {
            selected[i + 2] = mass.to_string();
        }
    }
    let baseline = run(&selected, &consistent);
    let compatible = check(&selected, &consistent, &baseline);
    assert!(compatible.contains(r#""all_slots_individually_compatible":true"#));
    assert!(
        compatible
            .contains(r#""status":"compatible","feasible_scale":{"lo":"1","hi":"1","unit":"1"}"#)
    );
    assert!(compatible.contains(r#""witness":{"scale":"1","offset_g":"0","indicated_g":{"#));
    if selected.iter().any(|arg| arg == "--balance-point") {
        assert!(baseline.contains(r#""scale":"3/2","offset_g":"0""#));
    }

    for invalid in ["--check-command", "--unknown"] {
        let mut bad = args.to_vec();
        bad.extend(["--check-command".to_owned(), invalid.to_owned()]);
        let mut source = record.as_bytes();
        let out = super::cli::execute_with_input(&bad, &mut source);
        assert_eq!(out.exit_code, 2);
        assert!(out.output.contains("fchem.refusal.v1"));
        assert_eq!(source, record.as_bytes());
    }
}

pub fn check_pair(report: &str, coupled: bool) {
    assert_eq!(report.lines().count(), 1);
    for field in [
        r#""programmed_g":{"#,
        r#""corrected_feed_mass":{"lo":"80","hi":"160","unit":"g"}"#,
        r#""net_loss":{"lo":"30","hi":"60","unit":"g"}"#,
        r#""remainder_fraction":{"lo":"4/5","hi":"4/5","unit":"1"}"#,
        r#""pu":{"convention":"PU-CONV-1","programmed_mass_index":{"#,
        // With all indicated readings at 10 g, m = 10 * scale. Independent
        // PU-CONV-1 arithmetic gives index = (m * NCO% / 42.017) divided by
        // (m * (OH_a + OH_b) / 56105 + 3m / 105.14 + (m + 1) / 9.0075).
        r#""achieved_index":{"lo":"165366514936875/35286830932121","hi":"398506191733125/79157921519722","unit":"index"}"#,
        "synthetic moisture in physical grams",
        r#""rest_repeat":{"observable":"paired core melting heat ratio""#,
        r#""used_in_prediction":false"#,
        r#""duration":{"lo":"1800","hi":"1800","unit":"s"}"#,
        "repeat heating after rest",
        "same specimen mass and gain",
        "synthetic r2",
        r#""repeat_over_reference":{"lo":"1/2","hi":"1/2","unit":"1"}"#,
    ] {
        assert!(report.contains(field), "missing {field}: {report}");
    }
    assert_eq!(report.contains("\"index_at_selected_weighing\":"), coupled);
    assert_eq!(report.contains("\"selected_net_loss_g\":\"45\""), coupled);
    if coupled {
        // Scale 1.5 fixes m=15, while the two OH assays and NCO% still vary.
        assert!(report.contains(
            r#""index_at_selected_weighing":{"lo":"496099544810625/103331378221313","hi":"3586555725598125/721273194690173","unit":"index"}"#
        ));
    }
    println!("weighed-pair-json {report}");
}
