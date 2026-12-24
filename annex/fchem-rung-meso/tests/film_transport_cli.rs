#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../examples/film_history.rs"]
mod cli;

use fchem_elements::Rational;
use fchem_rung_meso::film_migration::FilmEvent;

fn command() -> Vec<String> {
    include_str!("../../../docs/examples/film_transport_history.args")
        .lines()
        .map(str::to_owned)
        .collect()
}
fn at(args: &[String], flag: &str) -> usize {
    args.iter().position(|s| s == flag).unwrap()
}
fn refused(args: &[String], needle: &str) {
    let output = cli::execute(args);
    assert_eq!(output.exit_code, 2, "{}", output.output);
    assert!(output.output.contains(needle), "{}", output.output);
    assert!(output.output.contains("next_actions"));
}

#[test]
fn documented_warm_and_immobile_phases_keep_sources_live_profiles_and_original_supports() {
    let args = command();
    let (history, _) = cli::prepare(&args).unwrap();
    assert_eq!(history.elapsed_s(), "7/2".parse::<Rational>().unwrap());
    let FilmEvent::ConditionsChange(warm) = &history.events()[1] else {
        panic!("missing warm phase")
    };
    let phase = &warm.transport().unwrap()["migrant"];
    assert_eq!(phase.diffusivity_m2_s(), "2/5".parse::<Rational>().unwrap());
    assert_eq!(
        phase.diffusion().d_m2_s().bounds().lo(),
        "3/10".parse::<Rational>().unwrap()
    );
    assert_eq!(
        phase.diffusion().d_m2_s().bounds().hi(),
        "1/2".parse::<Rational>().unwrap()
    );
    assert_eq!(phase.gamma().bounds().hi(), Rational::integer(2));
    assert_eq!(
        history.problem().species()[0].selection().diffusivity_m2_s,
        "1/10".parse::<Rational>().unwrap()
    );
    assert_eq!(
        history.active_problem().species()[0]
            .selection()
            .diffusivity_m2_s,
        Rational::ZERO
    );
    let before_hold = &args[..args.len() - 2];
    let (before, _) = cli::prepare(before_hold).unwrap();
    assert_eq!(before.species(), history.species());
    assert!(history.species()[0].mass_balance_relative_error() < 1e-12);
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert_eq!(output.output.lines().count(), 1);
    for text in [
        "transport-change",
        "previous_transport",
        "SYNTHETIC new warm mutual D support",
        "SYNTHETIC warm stable Gamma support",
        "SYNTHETIC original mutual D",
        "Estimated",
    ] {
        assert!(output.output.contains(text), "missing {text}");
    }
}

#[test]
fn changed_d_and_unchanged_d_temperature_actions_have_distinct_supported_domains() {
    let mut args = command();
    let first = at(&args, "--change-transport");
    args[first] = "--change-conditions".into();
    let phase = at(&args, "--phase-diffusion");
    args.drain(phase..phase + 18);
    let end = at(&args, "--end-transport");
    args[end] = "--end-conditions".into();
    refused(&args, "is outside the constant-D declaration");
}

#[test]
fn unsupported_phase_values_and_missing_sources_refuse_without_a_success_record() {
    for (offset, value, needle) in [
        (4, "0.6", "outside"),
        (13, "0", "Gamma"),
        (11, "different-state", "state"),
        (17, "", "source"),
    ] {
        let mut args = command();
        let index = at(&args, "--phase-diffusion");
        args[index + offset] = value.into();
        refused(&args, needle);
    }
    let mut args = command();
    let index = at(&args, "--change-transport");
    args[index + 1] = "350".into();
    refused(
        &args,
        "350 K is outside the constant-D declaration, which covers 320 to 340 K",
    );
}

#[test]
fn incomplete_duplicate_or_unknown_species_and_face_blocks_refuse() {
    let mut args = command();
    let phase = at(&args, "--phase-diffusion");
    let duplicate = args[phase..phase + 18].to_vec();
    args.splice(phase..phase, duplicate);
    refused(&args, "repeats species");
    let mut args = command();
    let phase = at(&args, "--phase-diffusion");
    args[phase + 1] = "unknown".into();
    refused(&args, "exactly every");
    let mut args = command();
    let phase = at(&args, "--phase-diffusion");
    args.drain(phase..phase + 18);
    refused(&args, "exactly every");
    let mut args = command();
    let face = at(&args, "--keep-sealed");
    args.drain(face..face + 4);
    refused(&args, "omit substrate");
}

#[test]
fn phase_help_and_escaped_sources_remain_complete_json_records() {
    let help = cli::execute(&["--help".into()]);
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("--phase-diffusion"));
    let mut args = command();
    let phase = at(&args, "--phase-diffusion");
    args[phase + 6] = "SYNTHETIC source with \"quotes\" and\nnewline".into();
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert_eq!(output.output.lines().count(), 1);
    assert!(output.output.contains("\\\"quotes\\\""));
    assert!(output.output.contains("\\nnewline"));
}
