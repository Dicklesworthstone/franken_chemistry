//! Values written in the wrong unit: the calibration, the DSC scan and the rest of a weighing record
//! (fc-bd-001-5i6xu), and the temperatures of a route (fc-bd-001-p3fdx). Each used to give an answer that was wrong
//! by a factor of 100 or more, or a route at 23 K. The limits themselves are accepted.

use fchem_formulation::recipe::weighed::WeighedLatentInput;
use fchem_formulation::route::{
    EnvironmentKnot, EnvironmentProfile, Interpolation, Operation, Segment, Trajectory,
};
use fchem_formulation::{
    FormulationRefusal, OhNumber, QuantityInput, Rational, RationalInterval, RecipeDecl,
};

#[allow(dead_code)]
#[path = "../examples/pu.rs"]
mod pu;

const FOAM: &str = include_str!("data/recipes/illustrative-visco-pcm-b.toml");
const COATING: &str = include_str!("data/recipes/illustrative-2k-pu-a.toml");
/// Two DSC scans of one core with a rest between them. The same text as `web/examples/paired-melt.toml`.
const WEIGHED: &str = include_str!("data/weighings/illustrative-visco-pcm-b-paired.toml");

const MASS: &str = r#"sample_mass_mg = ["1", "1.01"]"#;
const GAIN: &str = r#"correction_gain = ["0.99", "1.01"]"#;
const REST: &str = r#"temperature_k = ["289", "291"]"#;
const FIRST: &str = r#"samples = [["0","1","1"], ["10","16","2"], ["20","7","3"]]"#;
const SECOND: &str = r#"samples = [["0","1","1"], ["10","9","2"], ["20","5","3"]]"#;

fn q(text: &str) -> Rational {
    text.parse().unwrap()
}

/// The record with `old` replaced everywhere, so that both scans keep one mass and one gain.
fn record(changes: &[(&str, &str)]) -> String {
    changes.iter().fold(WEIGHED.to_owned(), |text, (old, new)| {
        assert!(text.contains(old), "the record has no {old}");
        text.replace(old, new)
    })
}

fn read(text: &str) -> Result<WeighedLatentInput, FormulationRefusal> {
    WeighedLatentInput::from_toml(&RecipeDecl::from_toml(FOAM).unwrap(), text)
}

/// The record with a reported heat in place of both traces and without the rest, which needs the traces.
fn reported(enthalpy: &str) -> String {
    let (head, _) = WEIGHED.split_once("[article.latent.dsc.trace]").unwrap();
    format!("{head}enthalpy = {enthalpy}\n")
}

#[track_caller]
fn refused(text: &str, reason: &str, repair: &str) {
    let refusal = read(text).expect_err(reason);
    assert_eq!(refusal.reason, reason);
    assert!(refusal.next_actions[0].contains(repair), "{refusal:?}");
}

#[test]
fn the_records_as_written_are_accepted() {
    let paired = read(WEIGHED).unwrap();
    assert!(paired.repeat.is_some());
    // The first trace gives 160 mJ in the window and 20 mJ after it, on 1 to 1.01 mg at a gain of 0.99 to 1.01.
    let heat = paired.card.enthalpy_j_per_g_core().bounds();
    assert_eq!((heat.lo(), heat.hi()), (q("17820/101"), q("909/5")));
    let direct = read(&reported(r#"["180", "200"]"#)).unwrap();
    assert_eq!(direct.card.enthalpy_j_per_g_core().bounds().hi(), q("200"));
}

#[test]
fn a_percentage_is_not_a_balance_scale() {
    let repair = "100% is 1, and 99% to 101% is 0.99 to 1.01";
    for (scale, shown) in [
        (r#""100""#, "100"),
        (r#"["99", "101"]"#, "99 to 101"),
        (r#"["1", "2.0001"]"#, "1 to 2.0001"),
        (r#"["0.4999", "1"]"#, "0.4999 to 1"),
    ] {
        let text = record(&[("scale = \"1\"", &format!("scale = {scale}"))]);
        let reason = format!("scale {shown} is outside 0.5 to 2");
        refused(&text, &reason, repair);
    }
    // Only the units are checked here. The article of 162 g fits its feed at each of these scales.
    for scale in [r#""0.99""#, r#""1.01""#, r#"["0.99", "1.01"]"#] {
        read(&record(&[("scale = \"1\"", &format!("scale = {scale}"))])).unwrap();
    }
}

#[test]
fn a_percentage_is_not_a_calorimeter_gain() {
    let gain = |text: &str| record(&[(GAIN, &format!("correction_gain = {text}"))]);
    let repair = "100% is 1, and 99% to 101% is 0.99 to 1.01";
    refused(
        &gain(r#"["99", "101"]"#),
        "correction_gain 99 to 101 is outside 0.5 to 2",
        repair,
    );
    refused(
        &gain(r#"["1", "2.01"]"#),
        "correction_gain 1 to 2.01 is outside 0.5 to 2",
        repair,
    );
    refused(
        &gain(r#""0.49""#),
        "correction_gain 0.49 is outside 0.5 to 2",
        repair,
    );
    read(&gain(r#"["0.5", "2"]"#)).unwrap();
}

#[test]
fn grams_are_not_milligrams_of_sample() {
    let repair = "0.001 g is 1 mg";
    for (mass, shown) in [
        (r#"["0.001", "0.00101"]"#, "0.001 to 0.00101"),
        (r#"["0.0099", "1"]"#, "0.0099 to 1"),
    ] {
        let text = record(&[(MASS, &format!("sample_mass_mg = {mass}"))]);
        let reason = format!("sample_mass_mg {shown} is below 0.01 mg");
        refused(&text, &reason, repair);
    }
    // A sample of 0.01 mg with a hundredth of the heat flow has the same heat per gram.
    let small = record(&[
        (MASS, r#"sample_mass_mg = "0.01""#),
        (
            FIRST,
            r#"samples = [["0","0.01","0.01"], ["10","0.16","0.02"], ["20","0.07","0.03"]]"#,
        ),
        (
            SECOND,
            r#"samples = [["0","0.01","0.01"], ["10","0.09","0.02"], ["20","0.05","0.03"]]"#,
        ),
    ]);
    read(&small).unwrap();
}

#[test]
fn celsius_is_not_the_kelvin_of_a_rest() {
    let rest = |text: &str| record(&[(REST, &format!("temperature_k = {text}"))]);
    refused(
        &rest(r#"["16", "18"]"#),
        "repeat.temperature_k 16 to 18 is below 100 K",
        "20 °C is 293.15 K",
    );
    refused(
        &rest(r#"["99.99", "291"]"#),
        "repeat.temperature_k 99.99 to 291 is below 100 K",
        "20 °C is 293.15 K",
    );
    read(&rest(r#"["100", "291"]"#)).unwrap();
}

#[test]
fn no_core_stores_more_than_three_kilojoules_per_gram() {
    let repair = "200000 J/kg is 200 J/g-core";
    refused(
        &reported(r#"["180000", "200000"]"#),
        "the core enthalpy 180000 to 200000 J/g-core is above 3000 J/g-core",
        repair,
    );
    refused(
        &reported(r#"["180", "3000.000001"]"#),
        "the core enthalpy 180 to 3000.000001 J/g-core is above 3000 J/g-core",
        repair,
    );
    read(&reported(r#"["180", "3000"]"#)).unwrap();
    // 20 mg written in grams passes the least sample mass. The heat per gram shows it.
    let grams = record(&[(MASS, r#"sample_mass_mg = "0.02""#)]);
    let reason =
        |scan: &str| format!("the core enthalpy from the {scan} DSC trace is above 3000 J/g-core");
    refused(&grams, &reason("first"), repair);
    // Heat flow in microwatts is a thousand times too high. The first scan is as written, so the second one is found.
    let microwatts =
        r#"samples = [["0","1000","1000"], ["10","9000","2000"], ["20","5000","3000"]]"#;
    refused(&record(&[(SECOND, microwatts)]), &reason("repeat"), repair);
}

#[test]
fn celsius_is_not_the_kelvin_of_a_route_step() {
    let repair = "23 °C is 296.15 K and 80 °C is 353.15 K";
    for (step, shown) in [
        ("flash 10 min 23 K", "23"),
        ("cure 30 min 80 K", "80"),
        ("condition 7 d 23 K 0.5 RH", "23"),
        ("post-cure 30 min 80 K", "80"),
    ] {
        let refusal = Operation::parse(step).expect_err(step);
        let reason =
            format!("a temperature setpoint of {shown} K is below the 100 K limit for a route");
        assert_eq!(refusal.reason, reason, "{step}");
        assert!(refusal.next_actions[0].contains(repair), "{refusal:?}");
    }
    assert!(Operation::parse("cure 30 min 99.99 K").is_err());
    Operation::parse("cure 30 min 100 K").unwrap();
    // Zero keeps the refusal that it had.
    let zero = Operation::parse("cure 30 min 0 K").unwrap_err();
    assert!(zero.reason.contains("positive kelvin value"), "{zero:?}");
}

#[test]
fn both_ends_of_a_ramp_and_every_knot_are_in_kelvin() {
    let ramp = |start: &str, end: &str| {
        Operation::Cure {
            label: "warm-up".into(),
            temperature: Trajectory::new(vec![Segment {
                duration_s: q("60"),
                start: q(start),
                end: q(end),
            }])
            .unwrap(),
            humidity: None,
        }
        .validated()
    };
    ramp("296", "353").unwrap();
    for (start, end, cold) in [("23", "353", "23"), ("296", "80", "80")] {
        let refusal = ramp(start, end).unwrap_err();
        assert_eq!(
            refusal.reason,
            format!(
                "the ramp of \"warm-up\": a temperature setpoint of {cold} K is below the 100 K limit for a route"
            )
        );
    }

    let profile = |first: &str, last: &str| {
        let knot = |time_s: &str, temperature_k: &str| EnvironmentKnot {
            time_s: q(time_s),
            temperature_k: q(temperature_k),
            relative_humidity: q("0.5"),
        };
        EnvironmentProfile::new(
            Interpolation::Linear,
            vec![knot("0", first), knot("60", last)],
        )
    };
    profile("100", "353").unwrap();
    for (first, last, cold) in [
        (
            "23",
            "353",
            "the profile at 0 s: a temperature setpoint of 23 K",
        ),
        (
            "296",
            "80",
            "the profile at 60 s: a temperature setpoint of 80 K",
        ),
    ] {
        let refusal = profile(first, last).unwrap_err();
        assert_eq!(
            refusal.reason,
            format!("{cold} is below the 100 K limit for a route")
        );
    }
}

#[test]
fn a_recipe_file_with_celsius_in_its_route_has_no_route_id() {
    let celsius = COATING.replace("296 K", "23 K").replace("353 K", "80 K");
    assert_ne!(celsius, COATING);
    let refusal = RecipeDecl::from_toml(&celsius).expect_err("a flash-off at 23 K");
    assert!(refusal.to_string().contains("23 K"), "{refusal}");
    RecipeDecl::from_toml(COATING).unwrap();
}

#[test]
fn a_unit_slip_names_its_slot_or_step_and_the_number_as_typed() {
    let trimer = "nco_pct = [21.5, 22.1], nominal = 21.8";
    let polyol = "oh_number = [108, 116], nominal = 112";
    let with_density =
        |rest: &str| COATING.replace(polyol, &format!("{polyol}, density = [1.08, {rest}"));
    for (text, place, value) in [
        (
            COATING.replace(trimer, "nco_pct = [0.215, 0.221], nominal = 0.218"),
            r#"slot "hdi_trimer" nco_pct: an NCO content from "#,
            "0.215 mass percent",
        ),
        (
            COATING.replace("cure 30 min 353 K", "cure 30 min 80.5 K"),
            r#"route step 4, "cure 30 min 80.5 K": a temperature setpoint of "#,
            "80.5 K",
        ),
        (
            with_density("1120.5], density_temperature_k = 298.15"),
            r#"slot "polyester_diol": a density up to "#,
            "1120.5 g/cm³",
        ),
        (
            with_density("1.12], density_temperature_k = 25.5"),
            r#"slot "polyester_diol": a density temperature of "#,
            "25.5 K",
        ),
    ] {
        assert_ne!(text, COATING, "{place} was not planted");
        let reason = RecipeDecl::from_toml(&text).expect_err(place).reason;
        assert!(reason.starts_with(&format!("{place}{value}")), "{reason}");
    }
    // A ratio that has no finite decimal stays exact.
    let third = Rational::new(1, 3).unwrap();
    let index = fchem_formulation::IsocyanateIndex::new(third).unwrap_err();
    assert!(index.reason.contains("index of 1/3 is below"), "{index:?}");
    let ratio = fchem_formulation::IsocyanateIndex::new(q("1.05")).unwrap_err();
    assert!(ratio.reason.contains("index of 1.05 is below"), "{ratio:?}");
}

/// fc-bd-001-zlqlf: 3000 g/mol typed for an OH number of 56 dosed about twenty times the isocyanate.
#[test]
fn a_molar_mass_is_not_an_oh_number() {
    let oh = |lo: &str, hi: &str| {
        let range = RationalInterval::new(q(lo), q(hi)).unwrap();
        OhNumber::new(QuantityInput::specified(range, "datasheet").unwrap())
    };
    let above = |hi: &str| format!("an OH number up to {hi} mg KOH/g is above 1870");
    for (lo, hi) in [("3000", "3000"), ("5400", "5800"), ("54", "1870.5")] {
        let refusal = oh(lo, hi).expect_err(hi);
        assert!(refusal.reason.starts_with(&above(hi)), "{refusal:?}");
        assert!(
            refusal.next_actions[0].contains("a triol of 3000 g/mol has 56.1"),
            "{refusal:?}"
        );
    }
    // A hydroxyl-terminated polyurethane, a triol of 3000 g/mol, glycerol, sorbitol and the limit itself.
    for value in ["2", "56.105", "1828", "1848", "1870"] {
        oh(value, value).unwrap();
    }

    // The same from the command line and from a recipe file.
    let run = |hi: &str| {
        let words = format!("--polyol triol 100 54 {hi} --water 3.5 --nco 48 48.6 --index 105");
        pu::execute(&words.split(' ').map(str::to_owned).collect::<Vec<_>>())
    };
    let typed = run("5800");
    assert_eq!(typed.exit_code, 2, "{}", typed.output);
    assert!(typed.output.contains(&above("5800")), "{}", typed.output);
    assert_eq!(run("1828").exit_code, 0);

    let recipe = |range: &str| {
        let polyol = "oh_number = [108, 116], nominal = 112";
        assert!(COATING.contains(polyol));
        RecipeDecl::from_toml(&COATING.replace(polyol, &format!("oh_number = {range}")))
    };
    let refusal = recipe("[1900, 2100], nominal = 2000").expect_err("a molar mass of 2000");
    let place = r#"slot "polyester_diol" oh_number: "#;
    assert!(
        refusal
            .reason
            .starts_with(&format!("{place}{}", above("2100"))),
        "{refusal:?}"
    );
    recipe("[1820, 1836], nominal = 1828").unwrap();
}
