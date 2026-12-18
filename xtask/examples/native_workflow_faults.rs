#![forbid(unsafe_code)]
//! Explicit RCH replay for the five native purpose-map tests. No faults enter the checkout.
//! Run through a clean overlay with `cargo run --locked -j 1 -p xtask --example native_workflow_faults`.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

const FORMULA: &str = "crates/fchem-formula/examples/formula.rs";
const RECIPE: &str = "crates/fchem-formulation/examples/recipe.rs";
const HISTORY: &str = "crates/fchem-specimen/src/history.rs";
const JOURNEY: &str = "xtask/src/journey/run.rs";

struct Flow(&'static str, &'static str, &'static str, &'static str);

const BALANCE: Flow = Flow(
    "fchem-formula",
    "formula_cli",
    "balance_cli_solves_primitive_coefficients_with_the_manual_verifiers_certificate",
    FORMULA,
);
const ARTICLE: Flow = Flow(
    "fchem-formulation",
    "recipe_cli",
    "weighed_command_reconciles_a_whole_article_and_its_retained_components",
    RECIPE,
);
const EXPOSURE: Flow = Flow(
    "fchem-specimen",
    "exposure_history",
    "exposure_metamorphic_reorder_changes_the_cache_key",
    HISTORY,
);
const TOUCH: Flow = Flow(
    "xtask",
    "journey_e2e",
    "illustrative_quantities_and_withholding_survive_the_json_boundary",
    JOURNEY,
);
const COATING: Flow = Flow(
    "xtask",
    "journey_e2e",
    "coating_partial_and_revoked_receipts_do_not_publish_the_affected_quantities",
    JOURNEY,
);

fn copy(from: &Path, to: &Path) {
    let kind = from.symlink_metadata().unwrap().file_type();
    if kind.is_dir() {
        fs::create_dir(to).unwrap();
        for item in fs::read_dir(from).unwrap() {
            let item = item.unwrap();
            copy(&item.path(), &to.join(item.file_name()));
        }
    } else {
        assert!(kind.is_file(), "unexpected input {from:?}");
        fs::copy(from, to).unwrap();
    }
}

fn tests(dir: &Path) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        // The examples and journey runner build further binaries in this same
        // target. Keep their debug assertions, omit symbols and incremental caches.
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .env("CARGO_PROFILE_TEST_DEBUG", "0")
        .env("CARGO_INCREMENTAL", "0")
        .args(["test", "--locked", "-j", "1"]);
    cmd
}

fn control(dir: &Path, label: &str) {
    println!("CONTROL {label}");
    let status = tests(dir)
        .args([
            "--no-fail-fast",
            "-p",
            "fchem-formula",
            "-p",
            "fchem-formulation",
            "-p",
            "fchem-specimen",
            "-p",
            "xtask",
        ])
        .args([
            "--test",
            "formula_cli",
            "--test",
            "recipe_cli",
            "--test",
            "exposure_history",
            "--test",
            "ci_registry",
            "--test",
            "journey_e2e",
        ])
        .args(["--", "--test-threads=1"])
        .status()
        .unwrap();
    assert!(status.success(), "{label} failed");
}

fn trial(dir: &Path, flow: &Flow, id: &str, needle: &str, replacement: &str) {
    let Flow(package, target, test, file) = *flow;
    let path = dir.join(file);
    let original = fs::read_to_string(&path).unwrap();
    assert_eq!(original.matches(needle).count(), 1, "{id} injection point");
    let changed = original.replace(needle, &replacement.replace("@ID@", id));
    let hash = xtask::journey::b3::digest(changed.as_bytes());
    fs::write(&path, changed).unwrap();
    let output = tests(dir)
        .args([
            "-p",
            package,
            "--test",
            target,
            "--",
            "--exact",
            test,
            "--test-threads=1",
        ])
        .output();
    fs::write(&path, original).unwrap();
    let output = output.unwrap();
    let log = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let site = format!("tests/{target}.rs:");
    let panic = log
        .lines()
        .find(|line| line.contains("panicked at ") && line.contains(&site));
    assert!(
        output.status.code() == Some(101)
            && log.lines().any(|l| l == format!("FAULT {id}"))
            && log.contains(&format!("test {test} ... FAILED"))
            && log.contains("test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured;")
            && log.contains("assertion")
            && panic.is_some(),
        "inconclusive {id}\n{log}"
    );
    let counts = log.lines().find(|l| l.starts_with("test result:")).unwrap();
    println!("NOTICED {id} {hash} {test} {} {counts}", panic.unwrap());
}

// Alter a value only if it was actually published. Journey changes precede both the
// ledger write and JSON projection so a digest mismatch alone cannot catch them.
fn publish(dir: &Path, flow: &Flow, id: &str, before: &str, after: &str) {
    let (name, anchor) = if flow.3 == JOURNEY {
        (
            "receipt_text",
            "let (receipt_path, log_path) = write_run(&canonical, &receipt_text, &log)?;",
        )
    } else {
        ("outcome.output", r#"println!("{}", outcome.output);"#)
    };
    let change = format!(
        r#"
        let changed = {name}.replace({before:?}, {after:?});
        if changed != {name} {{ eprintln!("FAULT @ID@"); }}
    "#
    );
    let change = if id == "touch-withholding" {
        format!(
            r#"let changed = if prep.profile.as_deref() == Some("real-anchor") {{ {change} changed }} else {{ receipt_text }};"#
        )
    } else {
        change
    };
    let emit = if flow.3 == JOURNEY {
        format!("let receipt_text = changed;\n{anchor}")
    } else {
        r#"println!("{}", changed);"#.to_owned()
    };
    trial(dir, flow, id, anchor, &(change + &emit));
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let nonce = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("native-{nonce}"));
    fs::create_dir(&dir).unwrap();
    for entry in [
        ".cargo",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "LICENSE",
        "crates",
        "xtask",
        "data",
        "docs",
        "registries",
        "fchem-claims.json",
    ] {
        copy(&root.join(entry), &dir.join(entry));
    }
    // The merge registry follows the bridge arms into the separate Wasm workspace.
    fs::create_dir_all(dir.join("web/wasm")).unwrap();
    copy(&root.join("web/wasm/src"), &dir.join("web/wasm/src"));
    control(&dir, "before");
    publish(
        &dir,
        &BALANCE,
        "balance-coefficient",
        r#""coefficient":"2""#,
        r#""coefficient":"1""#,
    );
    publish(
        &dir,
        &BALANCE,
        "balance-authority",
        r#""authority":"unadmitted""#,
        r#""authority":"admitted""#,
    );
    publish(
        &dir,
        &ARTICLE,
        "article-loss",
        r#""lo":"99/100""#,
        r#""lo":"98/100""#,
    );
    publish(
        &dir,
        &ARTICLE,
        "article-basis",
        "whole-finished-article",
        "dispensed-feed",
    );
    trial(
        &dir,
        &EXPOSURE,
        "history-key",
        "Id::of(self)",
        r#"eprintln!("FAULT @ID@"); Id::of(&Self::default())"#,
    );
    trial(
        &dir,
        &EXPOSURE,
        "history-dose",
        "self.segments\n            .iter()",
        r#"eprintln!("FAULT @ID@"); self.segments.iter().take(1)"#,
    );
    publish(
        &dir,
        &TOUCH,
        "touch-budget",
        r#""latent_heat_budget_j_kg":"60000""#,
        r#""latent_heat_budget_j_kg":"6000""#,
    );
    publish(
        &dir,
        &TOUCH,
        "touch-withholding",
        r#""properties":{}"#,
        r#""properties":{"latent_heat_budget_j_kg":"60000"}"#,
    );
    publish(
        &dir,
        &COATING,
        "network-index",
        "6100465829017/58101023566",
        "105",
    );
    publish(
        &dir,
        &COATING,
        "network-refusal",
        "FCHEM-DUR-SERVICE-LIFE",
        "FCHEM-CLM-NO-ADMISSION",
    );
    for file in [FORMULA, RECIPE, HISTORY, JOURNEY] {
        assert_eq!(
            fs::read(root.join(file)).unwrap(),
            fs::read(dir.join(file)).unwrap(),
            "drift in {file}"
        );
    }
    control(&dir, "after");
}
