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

fn save_point(path: &str, batch: &str, point: &str) -> cli::CliOutcome {
    let mut args = command(RECIPE, "-", "--save-point");
    args.push(path.to_owned());
    args.extend(point.split_ascii_whitespace().map(str::to_owned));
    cli::execute(&args, &mut batch.as_bytes())
}

#[test]
fn single_replay_preserves_feed_article_and_partial_retention_without_counts() {
    let partial = format!(
        "{BATCH}\n[article.partial_retention.solvent]\nfraction = \"1/4\"\nsource = \"synthetic test\"\n"
    );
    for (batch, point) in [
        (BATCH, SELECTION),
        (partial.as_str(), SELECTION),
        (
            BATCH.split_once("[article]").unwrap().0,
            SELECTION.split_once(" --article").unwrap().0,
        ),
    ] {
        let path = destination();
        let first = save_point(&path, batch, point);
        assert_eq!(first.exit_code, 0, "{}", first.output);
        assert_eq!(first.output, run(batch, point).output);
        assert!(first.output.contains(r#""balance_point":{"#));
        assert!(!first.output.contains(r#""counts":"#));
        assert!(!first.output.contains(r#""sample":"#));
        let raw = fs::read(&path).unwrap();
        assert!(raw.starts_with(b"fchem.balance-point.v1\0"));
        assert_eq!(save_point(&path, batch, point).exit_code, 2);
        assert_eq!(fs::read(&path).unwrap(), raw);

        let mut replay = command(RECIPE, "-", "--check-command --replay-point");
        replay.push(path.clone());
        let restored = cli::execute(&replay, &mut batch.as_bytes());
        assert_eq!(restored.exit_code, 0, "{}", restored.output);
        assert_eq!(
            restored.output,
            run(batch, &format!("--check-command {point}")).output
        );
        let changed = format!("{batch}\n# different record\n");
        assert_eq!(cli::execute(&replay, &mut changed.as_bytes()).exit_code, 2);
        if batch == BATCH {
            let mut wrong = command("-", RECORD, "--replay-point");
            wrong.push(path);
            let text = format!("{COATING}\n# different recipe\n");
            assert_eq!(cli::execute(&wrong, &mut text.as_bytes()).exit_code, 2);
            let pipe = command(RECIPE, RECORD, "--check-co2 --replay-point -");
            let out = cli::execute(&pipe, &mut raw.as_slice());
            assert_eq!(out.exit_code, 0, "{}", out.output);
            assert_eq!(
                out.output,
                run(batch, &format!("--check-co2 {point}")).output
            );
        }
    }
}

#[test]
fn point_and_counted_replays_have_distinct_contracts() {
    let nominal = destination();
    let sample = destination();
    assert_eq!(save_point(&nominal, BATCH, SELECTION).exit_code, 0);
    let observed = format!("--empirical records --count 1 {SELECTION}");
    assert_eq!(save(&sample, BATCH, &observed).exit_code, 0);
    let point = fs::read(nominal).unwrap();
    let counted = fs::read(sample).unwrap();
    let replay = command(RECIPE, RECORD, "--replay-point -");
    let as_sample = command(RECIPE, RECORD, "--replay-sample -");
    assert_eq!(cli::execute(&as_sample, &mut point.as_slice()).exit_code, 2);
    assert_eq!(cli::execute(&replay, &mut counted.as_slice()).exit_code, 2);

    // Even an internally checksummed file must be revalidated. A new
    // envelope around a counted feed cannot turn it into a nominal.
    let seal = |mut body: Vec<u8>| {
        body.extend_from_slice(fs_blake3::hash_bytes(&body).as_bytes());
        body
    };
    let prefix = b"fchem.counted-weighing.v1\0";
    let mut relabelled = b"fchem.balance-point.v1\0".to_vec();
    relabelled.extend_from_slice(counted[..counted.len() - 32].strip_prefix(prefix).unwrap());
    let body = &point[..point.len() - 32];
    let mut extra = body.to_vec();
    extra.push(0);
    let mut corrupt = point.clone();
    corrupt[body.len() - 1] ^= 1;
    for bad in [
        seal(relabelled),
        seal(extra),
        seal(body[..body.len() - 1].to_vec()),
        corrupt,
        point[..point.len() - 1].to_vec(),
        Vec::new(),
    ] {
        let rejected = cli::execute(&replay, &mut bad.as_slice());
        assert_eq!(rejected.exit_code, 2, "{}", rejected.output);
        assert!(!rejected.output.contains(r#""balance_point":"#));
    }
}

#[test]
fn invalid_point_neither_creates_a_file_nor_reads_ambiguous_stdin() {
    let path = destination();
    let invalid = SELECTION.replace("125", "127");
    let no_article = SELECTION.split_once(" --article").unwrap().0;
    for options in [
        "",
        invalid.as_str(),
        no_article,
        "--replay-point -",
        "--empirical given --count 1",
    ] {
        assert_eq!(save_point(&path, BATCH, options).exit_code, 2);
        assert!(!Path::new(&path).exists());
    }
    let mut input = BATCH.as_bytes();
    let double = command(RECIPE, "-", "--check-command --replay-point -");
    assert_eq!(cli::execute(&double, &mut input).exit_code, 2);
    assert_eq!(input, BATCH.as_bytes());
    let mut oversized = std::io::Read::take(std::io::repeat(0), 3 * 1024 * 1024);
    let out = cli::execute(&command(RECIPE, RECORD, "--replay-point -"), &mut oversized);
    assert_eq!(out.exit_code, 2);
    assert_eq!(oversized.limit(), 1024 * 1024 - 1);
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
