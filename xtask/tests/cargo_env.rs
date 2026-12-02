//! BD-030.05: `cargo xtask check-cargo-env` over the committed `.cargo/config.toml` and two planted fixtures.
//!
//! Green proves the three fixture cases: a config without the `[env] RAYON_NUM_THREADS` entry fails, one with a value
//! above 8 fails, and the committed file passes (with the CLI's exit codes). It does not prove that processes started
//! outside Cargo carry the variable, nor that non-Rayon pools honour it. The check lives in xtask (the lead's dispatch)
//! rather than in an `fchem-runtime` test (the bead's [U] default), so these lines carry `crate` `xtask`.

use std::path::PathBuf;
use std::time::Instant;

use xtask::ci::cargo_env::{CONFIG, check_config_file, check_config_text};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn line(stage: &str, text: &str, ok: bool) {
    let rendered = RunLine::check(
        "BD-030.05",
        format!("envelope/cargo-env/{stage}"),
        Instant::now(),
    )
    .input("config", digest(text.as_bytes()))
    .outcome(if ok { "PASS" } else { "FAIL" })
    .render();
    match rendered {
        Ok(l) => println!("{l}"),
        Err(e) if e.contains("git_rev") => println!("{e}"),
        Err(e) => panic!("stage {stage}: log line refused: {e}"),
    }
}

const WITHOUT_ENTRY: &str = "[build]\njobs = 8\n\n[env]\nRUST_TEST_THREADS = \"8\"\n";
const NO_ENV_TABLE: &str = "[build]\njobs = 8\n";
const ABOVE_EIGHT: &str = "[build]\njobs = 8\n\n[env]\nRAYON_NUM_THREADS = \"16\"\n";

#[test]
fn a_config_without_the_env_entry_fails() {
    for (stage, text) in [
        ("missing_entry", WITHOUT_ENTRY),
        ("missing_table", NO_ENV_TABLE),
    ] {
        let r = check_config_text(text);
        line(stage, text, r.is_err());
        assert!(
            r.as_ref().is_err_and(|e| e.contains("RAYON_NUM_THREADS")),
            "stage envelope/cargo-env/{stage}: expected a finding naming RAYON_NUM_THREADS; observed {r:?}; inputs {text:?}"
        );
    }
}

#[test]
fn a_config_with_a_value_above_8_fails() {
    for (stage, text) in [
        ("above_eight", ABOVE_EIGHT),
        ("zero", "[env]\nRAYON_NUM_THREADS = \"0\"\n"),
        ("not_integer", "[env]\nRAYON_NUM_THREADS = \"all\"\n"),
        (
            "table_above",
            "[env]\nRAYON_NUM_THREADS = { value = \"9\", force = true }\n",
        ),
    ] {
        let r = check_config_text(text);
        line(stage, text, r.is_err());
        assert!(
            r.is_err(),
            "stage envelope/cargo-env/{stage}: expected a finding; observed {r:?}; inputs {text:?}"
        );
    }
    let table = check_config_text("[env]\nRAYON_NUM_THREADS = { value = \"4\", force = true }\n");
    assert_eq!(table, Ok(4), "the inline-table form is read");
}

#[test]
fn the_committed_config_passes() {
    let path = root().join(CONFIG);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let r = check_config_file(&path);
    line("committed", &text, r.is_ok());
    assert!(
        matches!(r, Ok(n) if (1..=8).contains(&n)),
        "stage envelope/cargo-env/committed: expected a value in 1..=8; observed {r:?}"
    );
}

#[test]
fn the_cli_exits_by_finding() {
    let dir = std::env::temp_dir().join(format!("fchem-cargo-env-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let planted = dir.join("config.toml");
    std::fs::write(&planted, ABOVE_EIGHT).expect("write fixture");
    let run = |args: &[&str]| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut all = vec!["check-cargo-env".to_owned()];
        all.extend(args.iter().map(|a| (*a).to_owned()));
        let code = xtask::run_cli(all, &mut out, &mut err);
        (
            code,
            String::from_utf8_lossy(&out).into_owned(),
            String::from_utf8_lossy(&err).into_owned(),
        )
    };
    let (pass, out, _) = run(&[]);
    let (fail, _, err) = run(&["--config", &planted.display().to_string()]);
    line("cli", ABOVE_EIGHT, pass == 0 && fail == 1);
    assert!(
        pass == 0 && out.contains("PASS") && fail == 1 && err.contains("FAIL"),
        "stage envelope/cargo-env/cli: expected exit 0 on the committed file and 1 on the planted one; observed {pass} {fail} {out:?} {err:?}"
    );
}
