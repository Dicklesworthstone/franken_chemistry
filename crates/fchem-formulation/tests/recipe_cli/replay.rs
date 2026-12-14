use super::{BATCH, COATING, RECIPE, RECORD, SELECTION, cli, command, run};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn destination() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("batch-{}-{stamp}.bin", std::process::id()))
        .to_str()
        .unwrap()
        .to_owned()
}

fn save(path: &str, batch: &str, sample: &str) -> cli::CliOutcome {
    let mut args = command(RECIPE, "-", "--save-sample");
    args.push(path.to_owned());
    args.extend(sample.split_ascii_whitespace().map(str::to_owned));
    cli::execute(&args, &mut batch.as_bytes())
}

#[test]
fn saved_counts_recompute_both_checkpoints_and_allow_fresh_checks() {
    for (batch, point) in [
        (BATCH, SELECTION),
        (
            BATCH.split_once("[article]").unwrap().0,
            SELECTION.split_once(" --article").unwrap().0,
        ),
    ] {
        let path = destination();
        let other = point
            .replace("illustrative-selection", "second")
            .replace("125", "126");
        let sample = format!("--empirical trials --count 1 {point} --count 4294967295 {other}");
        let first = save(&path, batch, &sample);
        assert_eq!(first.exit_code, 0, "{}", first.output);
        assert_eq!(first.output, run(batch, &sample).output);
        let bytes = fs::read(&path).unwrap();
        assert_eq!(
            save(&path, batch, &sample.replace("trials", "different")).exit_code,
            2
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
        let mut replay = command(RECIPE, "-", "--check-command --replay-sample");
        replay.push(path.clone());
        let restored = cli::execute(&replay, &mut batch.as_bytes());
        assert_eq!(restored.exit_code, 0, "{}", restored.output);
        assert_eq!(
            restored.output,
            run(batch, &format!("--check-command {sample}")).output
        );
        let changed = format!("{batch}\n# another record\n");
        assert_eq!(cli::execute(&replay, &mut changed.as_bytes()).exit_code, 2);
        if batch == BATCH {
            let mut different_recipe = command("-", RECORD, "--replay-sample");
            different_recipe.push(path);
            let text = format!("{COATING}\n# a different document\n");
            assert_eq!(
                cli::execute(&different_recipe, &mut text.as_bytes()).exit_code,
                2
            );
            let pipe = command(RECIPE, RECORD, "--check-co2 --replay-sample -");
            assert_eq!(
                cli::execute(&pipe, &mut bytes.as_slice()).output,
                run(batch, &format!("--check-co2 {sample}")).output
            );
            let mut corrupt = bytes.clone();
            let last = corrupt.len() - 33;
            corrupt[last] ^= 1;
            let mut trailing = bytes.clone();
            trailing.push(0);
            for mut input in [&bytes[..bytes.len() - 1], &corrupt[..], &trailing[..], &[]] {
                let rejected = cli::execute(&pipe, &mut input);
                assert_eq!(rejected.exit_code, 2);
                assert!(!rejected.output.contains("reports"));
            }
        }
    }
}

#[test]
fn rejection_does_not_publish_a_partial_sample_or_consume_ambiguous_input() {
    let path = destination();
    let bad = SELECTION
        .replace("illustrative-selection", "second")
        .replace("125", "127");
    let late = format!("--empirical trials --count 1 {SELECTION} --count 1 {bad}");
    for options in [late.as_str(), SELECTION, "--replay-sample -"] {
        assert_eq!(save(&path, BATCH, options).exit_code, 2);
        assert!(!Path::new(&path).exists());
    }
    let mut input = BATCH.as_bytes();
    let double = command(RECIPE, "-", "--replay-sample -");
    assert_eq!(cli::execute(&double, &mut input).exit_code, 2);
    assert_eq!(input, BATCH.as_bytes());
    let mut oversized = std::io::Read::take(std::io::repeat(0), 3 * 1024 * 1024);
    let out = cli::execute(
        &command(RECIPE, RECORD, "--replay-sample -"),
        &mut oversized,
    );
    assert_eq!(out.exit_code, 2);
    assert!(out.output.contains("exceeds 2 MiB"));
    assert_eq!(oversized.limit(), 1024 * 1024 - 1);
}
