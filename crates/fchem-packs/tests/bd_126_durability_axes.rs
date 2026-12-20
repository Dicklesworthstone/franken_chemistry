//! BD-126.01: Durability-card mandatory-axis lint (§8.3, §8.7, INV-ID-02/03, G-ID-03).

mod support;

use fchem_packs::Rule;
use fchem_packs::lint::durability_axes::{
    DURABILITY_REQUIRED_AXES, STATE_AXES, lint_durability_text,
};
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit, master_seed};

const SEED_BD_126_01: u64 = 0xBD12_6001_2026_1220;

fn base_lines() -> Vec<(&'static str, &'static str)> {
    vec![
        ("card_id", "\"dur-jb-coating-01\""),
        ("property", "\"probe_tack_max_stress\""),
        ("skin_oil_exposure", "\"synthetic_sebum_24h\""),
        ("sebum_condition_known", "[0, 0]"),
        ("recovery_time", "1800"),
        ("counterface_class", "\"stainless_steel_ra04\""),
        ("radiant_dose_known", "\"dark\""),
        ("oxygen_availability", "\"air\""),
        ("cleaner_exposure_known", "\"no-cleaner\""),
    ]
}

fn render(lines: &[(&str, &str)]) -> String {
    lines
        .iter()
        .map(|(k, v)| format!("{k} = {v}\n"))
        .collect()
}

fn assert_no_query_code(code: Option<&str>, ctx: &str) {
    assert_ne!(code, Some("FCHEM-ID-MISSING-AXIS"), "{ctx}");
    assert_ne!(code, Some("FCHEM-ID-REFERENCE-SCOPE"), "{ctx}");
}

#[test]
fn bd_126_01_unit_seven_axes_declared_values_known_zero_and_no_query_codes() {
    let started = Instant::now();
    let mut logs = Vec::new();
    let complete = render(&base_lines());
    lint_durability_text(&complete).expect("complete durability card must pass");
    logs.push(
        Line::check("BD-126.01", "durability/complete", started)
            .input("card", b3(complete.as_bytes()))
            .render(),
    );

    // Removing each of the seven axes refuses FCHEM-DATA-AXES-MISSING naming the axis.
    for &axis in &DURABILITY_REQUIRED_AXES {
        let stripped: Vec<_> = base_lines().into_iter().filter(|(k, _)| *k != axis).collect();
        let text = render(&stripped);
        let refusal = lint_durability_text(&text)
            .expect_err(&format!("missing `{axis}` must refuse:\n{text}"));
        assert_eq!(refusal.rule, Rule::AxesMissing);
        assert_eq!(refusal.code(), Some("FCHEM-DATA-AXES-MISSING"));
        assert_no_query_code(refusal.code(), axis);
        assert!(
            refusal.reason.contains(axis),
            "refusal must name `{axis}`: {}",
            refusal.reason
        );
        logs.push(
            Line::check("BD-126.01", format!("durability/missing/{axis}"), started)
                .input("card", b3(text.as_bytes()))
                .refused(&refusal)
                .render(),
        );
    }

    // `oxygen_availability` absent is refused (never defaulted to "air").
    let no_o2: Vec<_> = base_lines()
        .into_iter()
        .filter(|(k, _)| *k != "oxygen_availability")
        .collect();
    let o2_err = lint_durability_text(&render(&no_o2)).expect_err("absent oxygen_availability must refuse");
    assert_eq!(o2_err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    assert!(o2_err.reason.contains("oxygen_availability"));

    // `radiant_dose_known [0,0]` satisfies the axis; absent does not.
    let mut with_known_zero = base_lines();
    for (k, v) in &mut with_known_zero {
        if *k == "radiant_dose_known" {
            *v = "[0, 0]";
        }
    }
    lint_durability_text(&render(&with_known_zero))
        .expect("radiant_dose_known [0,0] must satisfy the axis");

    // Specimen state in key refuses (INV-ID-02).
    for &state in &STATE_AXES {
        let bad_key = format!("\"compression_set_{state}\"");
        let mut lines = base_lines();
        lines[1] = ("property", bad_key.as_str());
        let err = lint_durability_text(&render(&lines))
            .expect_err(&format!("state `{state}` in key must refuse"));
        assert_eq!(err.code(), Some("FCHEM-DATA-AXES-MISSING"));
        assert_no_query_code(err.code(), state);
    }

    emit("bd126_01_unit.jsonl", &logs);
}

#[test]
fn bd_126_01_property_remove_any_axis_optional_fields_and_field_order() {
    let started = Instant::now();
    let master = master_seed(SEED_BD_126_01);
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let mut lines = base_lines();
        if rng.chance(50) {
            for (k, v) in &mut lines {
                if *k == "radiant_dose_known" {
                    *v = "[0, 0]";
                }
            }
        }
        if rng.chance(50) {
            for (k, v) in &mut lines {
                if *k == "cleaner_exposure_known" {
                    *v = "[0, 0]";
                }
            }
        }
        let opt_val = format!("\"note_{seed:016x}\"");
        let extra_opt = rng.chance(50);
        let mut shuffled = lines.clone();
        if extra_opt {
            shuffled.push(("curator_note", opt_val.as_str()));
        }
        rng.shuffle(&mut shuffled);
        let pass_text = render(&shuffled);
        lint_durability_text(&pass_text).unwrap_or_else(|e| {
            panic!("seed={seed} complete shuffled durability card failed: {e}\ncard:\n{pass_text}")
        });

        let drop_axis = DURABILITY_REQUIRED_AXES[rng.index(DURABILITY_REQUIRED_AXES.len())];
        let dropped: Vec<_> = shuffled.into_iter().filter(|(k, _)| *k != drop_axis).collect();
        let fail_text = render(&dropped);
        let Err(err) = lint_durability_text(&fail_text) else {
            panic!("seed={seed} card missing `{drop_axis}` unexpectedly passed:\n{fail_text}");
        };
        assert_eq!(
            err.code(),
            Some("FCHEM-DATA-AXES-MISSING"),
            "seed={seed} axis={drop_axis} card:\n{fail_text}"
        );
        assert_no_query_code(err.code(), drop_axis);
        assert!(
            err.reason.contains(drop_axis),
            "seed={seed} refusal omitted `{drop_axis}`: {}",
            err.reason
        );
    }
    let line = Line::check("BD-126.01", "durability/property/256", started)
        .input("seed", b3(format!("{master:016x}").as_bytes()))
        .extra("seed", format!("\"0x{master:016x}\""))
        .extra("cases", CASES.to_string())
        .render();
    emit("bd126_01_property.jsonl", &[line]);
}
