//! FW-68.04: run the `fchem-liveness` binary, which no test or script ran before.
//!
//! The binary reads the registered liveness pairs, scans this workspace's sources for every registered test, and
//! reads `cargo test` captures. These tests run it against the real registry and sources with captures built from
//! that registry, and check its exit contract: 0 every arm that can be live is live, 1 a gate is red, 3 nothing red
//! but something did not run, 2 usage or input error.
//!
//! No-claim: the captures here are written by the test, so a pass shows the binary classifies a capture correctly,
//! not that any gate is live. Liveness itself comes from running the binary over a real capture.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, Output};

use fchem_vv::gauntlet::{FixtureRef, TestTarget};
use fchem_vv::planted::entries::registered_pairs;

const BIN: &str = env!("CARGO_BIN_EXE_fchem-liveness");

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("liveness_cli");
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir.join(name)
}

fn run(args: &[&str]) -> (i32, String, String) {
    let Output { status, stdout, stderr } = Command::new(BIN).args(args).output().expect("run fchem-liveness");
    (status.code().expect("exit code"), String::from_utf8_lossy(&stdout).into_owned(), String::from_utf8_lossy(&stderr).into_owned())
}

fn run_capture(name: &str, text: &str) -> (i32, String, String) {
    let path = scratch(name);
    std::fs::write(&path, text).expect("write capture");
    run(&[path.to_str().expect("utf-8 path")])
}

/// Every registered test, planted and honest, once.
fn fixtures() -> Vec<(FixtureRef, bool)> {
    let mut out: BTreeMap<String, (FixtureRef, bool)> = BTreeMap::new();
    for pair in registered_pairs() {
        if let Some(planted) = pair.planted.test() {
            out.insert(planted.to_string(), (planted, true));
        }
        out.entry(pair.honest.to_string()).or_insert((pair.honest, false));
    }
    out.into_values().collect()
}

/// A libtest capture in which each listed fixture reports the given result and every other one is absent.
fn capture(result: impl Fn(&FixtureRef, bool) -> Option<&'static str>) -> String {
    // crate -> binary header -> result lines; the lib binary must come first, as cargo prints it.
    let mut by_crate: BTreeMap<String, BTreeMap<(u8, String), Vec<String>>> = BTreeMap::new();
    for (f, planted) in fixtures() {
        let Some(r) = result(&f, planted) else { continue };
        let lib = f.krate.replace('-', "_");
        let key = match f.target().expect("registered fixtures have a target") {
            TestTarget::Lib => (0, format!("unittests src/lib.rs (target/debug/deps/{lib}-0abc)")),
            TestTarget::Integration(stem) => (1, format!("tests/{stem}.rs (target/debug/deps/{stem}-0abc)")),
        };
        by_crate.entry(lib.clone()).or_default().entry(key).or_default().push(format!("test {} ... {r}", f.test));
    }
    let mut text = String::new();
    for (lib, binaries) in by_crate {
        if !binaries.keys().any(|(order, _)| *order == 0) {
            text.push_str(&format!("     Running unittests src/lib.rs (target/debug/deps/{lib}-0abc)\n\nrunning 0 tests\n\n"));
        }
        for ((_, header), lines) in binaries {
            text.push_str(&format!("     Running {header}\n\nrunning {} tests\n", lines.len()));
            for line in lines {
                text.push_str(&line);
                text.push('\n');
            }
            text.push('\n');
        }
    }
    text
}

#[test]
fn fw_68_04_usage_and_unreadable_input_exit_2_and_an_unpaired_capture_covers_nothing() {
    // No capture at all is not a usage error: nothing ran, so every gate is pending (exit 3), never live.
    let (code, _, err) = run(&[]);
    assert_eq!(code, 3, "no capture: {err}");
    assert!(err.contains("live 0, red 0"), "{err}");
    let (code, _, err) = run(&["--no-such-flag"]);
    assert_eq!(code, 2, "{err}");
    let (code, _, err) = run(&[scratch("missing.txt").to_str().unwrap()]);
    assert_eq!(code, 2, "{err}");
    // A header with no `running` section is readable but unpaired: the binary says so, and it covers nothing, so
    // every gate is pending (exit 3), as the capture reader documents (`Capture::covers_crate`), never live.
    let (code, _, err) = run_capture("unpaired.txt", "     Running unittests src/lib.rs (target/debug/deps/fchem_vv-0abc)\n");
    assert_eq!(code, 3, "{err}");
    assert!(err.contains("do not pair; it covers nothing"), "{err}");
    assert!(err.contains("live 0, red 0"), "{err}");
}

#[test]
fn fw_68_04_every_registered_arm_passing_is_live_and_one_failure_is_red() {
    let pairs = registered_pairs();
    assert!(pairs.len() > 20, "the registry is populated");
    let (code, out, err) = run_capture("all-ok.txt", &capture(|_, _| Some("ok")));
    assert_eq!(code, 0, "every registered test passing should be live\n{err}");
    assert!(!err.contains("RED "), "{err}");
    let rows = out.lines().filter(|l| l.starts_with('{')).count();
    assert!(rows >= pairs.len(), "one JSON line per pair at least: {rows} < {}", pairs.len());

    // A planted arm that fails means the gate missed its defect: that gate is red, exit 1.
    let victim = pairs.iter().find_map(|p| p.planted.test().filter(|t| *t != p.honest).map(|t| (p.gate, t))).expect("a separate planted arm");
    let (code, _, err) = run_capture("one-red.txt", &capture(|f, _| Some(if *f == victim.1 { "FAILED" } else { "ok" })));
    assert_eq!(code, 1, "{err}");
    assert!(err.contains(&format!("RED {}", victim.0)), "{err}");

    // An honest control that fails is red too.
    let honest = pairs[0].honest;
    let (code, _, err) = run_capture("honest-red.txt", &capture(|f, _| Some(if *f == honest { "FAILED" } else { "ok" })));
    assert_eq!(code, 1, "{err}");
}

#[test]
fn fw_68_04_a_missing_arm_or_binary_is_red_and_an_unrun_crate_is_pending() {
    // An integration-test arm, so its binary can be left out without leaving out the crate's lib header.
    let skipped = fixtures()
        .into_iter()
        .find(|(f, planted)| *planted && matches!(f.target(), Some(TestTarget::Integration(_))))
        .expect("a planted integration-test fixture")
        .0;
    // Missing from a binary that ran means deleted or renamed: red, exit 1.
    let (code, _, err) = run_capture("one-missing.txt", &capture(|f, _| (*f != skipped).then_some("ok")));
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("missing"), "{err}");
    // Its whole binary absent while its crate ran: `cargo test` on a crate runs every test binary, so the reader
    // counts those arms missing, and their gate red (`Capture::outcome`; tests/liveness.rs pins it), never pending.
    let same_binary = |f: &FixtureRef| f.krate == skipped.krate && f.target() == skipped.target();
    let (code, _, err) = run_capture("binary-absent.txt", &capture(|f, _| (!same_binary(f)).then_some("ok")));
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("planted-missing"), "{err}");
    // Its whole crate absent: nothing there ran, so its arms are pending (exit 3), never live or red.
    let same_crate = |f: &FixtureRef| f.krate == skipped.krate;
    let (code, _, err) = run_capture("crate-absent.txt", &capture(|f, _| (!same_crate(f)).then_some("ok")));
    assert_eq!(code, 3, "{err}");
    assert!(!err.contains("RED "), "{err}");
    // An ignored arm did not run either.
    let (code, _, err) = run_capture("one-ignored.txt", &capture(|f, _| Some(if *f == skipped { "ignored" } else { "ok" })));
    assert!(code == 3 || code == 1, "an ignored arm is pending or red, never live: {code}\n{err}");
    assert_ne!(code, 0);
}
