#![forbid(unsafe_code)]
//! FW-56.03 (`cargo xtask check-status-fields`): planted fixtures fail, the honest fixture and the real workspace
//! pass, the allowlist is load-bearing, and a run appends one §56.0 row.

use std::path::{Path, PathBuf};

use xtask::check_status_fields::{FindingKind, check, load_workspace, parse_allowlist, run_cli};
use xtask::check_color::source::load_package;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn fixture(name: &str) -> xtask::check_color::source::PackageSource {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/status_fields").join(name);
    load_package("fchem-fixture", &dir).expect("fixture loads")
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fw_56_03_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn fw_56_03_planted_assigned_statuses_fail_and_a_computed_one_passes() {
    let pub_field = check(&[fixture("planted_pub_field")], &[]);
    assert!(!pub_field.is_ok());
    let got: Vec<_> = pub_field.unallowed.iter().map(|f| (f.kind, f.name.as_str(), f.line)).collect();
    assert_eq!(got, vec![(FindingKind::Field, "verified", 8)], "{pub_field:?}");

    let key_read = check(&[fixture("planted_key_read")], &[]);
    assert!(!key_read.is_ok());
    let got: Vec<_> = key_read.unallowed.iter().map(|f| (f.kind, f.name.as_str(), f.line)).collect();
    assert_eq!(got, vec![(FindingKind::KeyRead, "compatible", 16)], "{key_read:?}");

    let honest = check(&[fixture("honest_private_getter")], &[]);
    assert!(honest.is_ok(), "{honest:?}");
    assert!(honest.findings.is_empty(), "{:?}", honest.findings);
    assert_eq!(honest.files, 1);
}

#[test]
fn fw_56_03_honest_workspace_passes_and_appends_56_0_row() {
    let root = repo_root();
    let log = scratch("log").join("log.jsonl");
    let args: Vec<String> = ["--workspace-root", root.to_str().expect("utf-8"), "--log", log.to_str().expect("utf-8")]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_cli(&args, &mut out, &mut err);
    let stdout = String::from_utf8_lossy(&out);
    assert_eq!(code, 0, "{stdout}{}", String::from_utf8_lossy(&err));
    assert!(stdout.starts_with("PASS check-status-fields"), "{stdout}");
    assert!(stdout.contains("NOT checked:"), "{stdout}");
    // A second run appends rather than overwriting.
    let (mut out2, mut err2) = (Vec::new(), Vec::new());
    assert_eq!(run_cli(&args, &mut out2, &mut err2), 0);
    let text = std::fs::read_to_string(&log).expect("log written");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    for (n, line) in lines.iter().enumerate() {
        let findings = xtask::journey::log::validate_log_line(n + 1, line);
        assert!(
            findings.iter().all(|f| f.field == "git_rev"),
            "§56.0 findings on row {}: {findings:?}\n{line}",
            n + 1
        );
        assert!(line.contains("\"stage\":\"FW-56.03/check-status-fields\""), "{line}");
        assert!(line.contains("\"fw_bead\":\"FW-56.03\""), "{line}");
        assert!(line.contains("\"exit_code\":0"), "{line}");
    }
}

#[test]
fn fw_56_03_planted_the_workspace_without_its_allowlist_fails() {
    let root = repo_root();
    let empty = scratch("allow").join("status_fields.toml");
    std::fs::write(&empty, "# nothing allowed\n").expect("write");
    let args: Vec<String> = ["--workspace-root", root.to_str().expect("utf-8"), "--allowlist", empty.to_str().expect("utf-8")]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_cli(&args, &mut out, &mut err), 1);
    let stderr = String::from_utf8_lossy(&err);
    assert!(stderr.starts_with("FAIL check-status-fields"), "{stderr}");
    // And an entry for code that has gone is stale, which also fails.
    let packages = load_workspace(&root).expect("workspace");
    let committed =
        parse_allowlist(&std::fs::read_to_string(root.join("registries/status_fields.toml")).expect("allowlist"))
            .expect("parses");
    let mut stale = committed.clone();
    stale.push(xtask::check_status_fields::Allow {
        package: "fchem-vv".to_owned(),
        file: "src/no_such_file.rs".to_owned(),
        name: "verified".to_owned(),
        reason: "planted".to_owned(),
    });
    assert!(check(&packages, &committed).is_ok());
    let r = check(&packages, &stale);
    assert_eq!(r.stale.len(), 1, "{:?}", r.stale);
    assert!(!r.is_ok());
}
