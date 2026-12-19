#![forbid(unsafe_code)]
//! FW-60.04 (`cargo xtask check-test-liveness`): planted dead tests and placeholders fail, the honest fixture and
//! the real workspace pass, the allowlist is load-bearing, and a run appends one §56.0 row.

use std::path::{Path, PathBuf};

use xtask::check_color::source::PackageSource;
use xtask::check_test_liveness::{Allow, FindingKind, check, load_with_tests, load_workspace, parse_allowlist, run_cli};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn fixture(name: &str) -> PackageSource {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/test_liveness").join(name);
    load_with_tests("fchem-fixture", &dir).expect("fixture loads")
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fw_60_04_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn fw_60_04_planted_dead_tests_and_placeholders_fail_and_honest_ones_pass() {
    let planted = check(&[fixture("planted")], &[]);
    assert!(!planted.is_ok());
    let got: Vec<_> = planted.unallowed.iter().map(|f| (f.kind, f.file.as_str(), f.name.as_str(), f.line)).collect();
    assert_eq!(
        got,
        vec![
            (FindingKind::Placeholder, "src/lib.rs", "later", 6),
            (FindingKind::Placeholder, "src/lib.rs", "never", 11),
            (FindingKind::NoCheck, "tests/dead.rs", "computes_and_discards", 4),
            (FindingKind::Tautology, "tests/dead.rs", "asserts_a_constant", 11),
            (FindingKind::Tautology, "tests/dead.rs", "compares_a_value_with_itself", 17),
            (FindingKind::Ignored, "tests/dead.rs", "ignored_with_no_bead", 21),
            (FindingKind::NoCheck, "tests/dead.rs", "returns_ok_with_nothing_to_fail", 27),
        ],
        "{planted:?}"
    );
    // `asserts_a_constant` and `compares_a_value_with_itself` assert something, so they are not also no-check.
    assert_eq!(planted.tests, 5);

    let honest = check(&[fixture("honest")], &[]);
    assert!(honest.is_ok(), "{honest:?}");
    assert!(honest.findings.is_empty(), "{:?}", honest.findings);
    assert_eq!(honest.tests, 6);
    assert_eq!(honest.via.get("helper"), Some(&2), "{:?}", honest.via);
    assert_eq!(honest.via.get("should_panic"), Some(&1), "{:?}", honest.via);
    assert_eq!(honest.via.get("result"), Some(&1), "{:?}", honest.via);
}

/// BD-027.27: the two Lean dump tests were once ignored for a reason that named no bead, and the merge lane failed. The
/// same attribute fails here, and names the test; the bead now in both of them clears it.
#[test]
fn bd_027_27_an_ignore_reason_must_name_its_bead() {
    let scan = |reason: &str| {
        let src = format!("#[test]\n#[ignore = \"{reason}\"]\nfn dump() {{ assert!(f()); }}\n");
        check(&[PackageSource::new("fchem-fixture", &[("tests/dump.rs", src.as_str())])], &[])
    };
    let planted = scan("a dump for the Lean comparison, not a check");
    let got: Vec<_> = planted.unallowed.iter().map(|f| (f.kind, f.name.as_str())).collect();
    assert_eq!(got, [(FindingKind::Ignored, "dump")], "{planted:?}");
    assert!(!planted.is_ok());

    for file in ["crates/fchem-claim/src/permission/implication/tests.rs", "crates/fchem-formulation/tests/formulation.rs"] {
        let text = std::fs::read_to_string(repo_root().join(file)).expect("dump source");
        let reason = text
            .lines()
            .find_map(|l| l.trim().strip_prefix("#[ignore = \"")?.strip_suffix("\"]"))
            .unwrap_or_else(|| panic!("{file} has no ignored dump"));
        let honest = scan(reason);
        assert!(honest.is_ok(), "{file}: {honest:?}");
    }
}

#[test]
fn fw_60_04_honest_workspace_passes_and_appends_56_0_row() {
    let root = repo_root();
    let log = scratch("log").join("log.jsonl");
    let argv = args(&["--workspace-root", root.to_str().expect("utf-8"), "--log", log.to_str().expect("utf-8")]);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_cli(&argv, &mut out, &mut err);
    let stdout = String::from_utf8_lossy(&out);
    assert_eq!(code, 0, "{stdout}{}", String::from_utf8_lossy(&err));
    assert!(stdout.starts_with("PASS check-test-liveness"), "{stdout}");
    assert!(stdout.contains("NOT checked:"), "{stdout}");
    // Fixture directories are not scanned: the planted placeholders would fail the workspace.
    assert!(!stdout.contains("fixtures/"), "{stdout}");
    let (mut out2, mut err2) = (Vec::new(), Vec::new());
    assert_eq!(run_cli(&argv, &mut out2, &mut err2), 0);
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
        assert!(line.contains("\"stage\":\"FW-60.04/check-test-liveness\""), "{line}");
        assert!(line.contains("\"fw_bead\":\"FW-60.04\""), "{line}");
        assert!(line.contains("\"exit_code\":0"), "{line}");
    }
}

#[test]
fn fw_60_04_planted_the_workspace_without_its_allowlist_fails() {
    let root = repo_root();
    let empty = scratch("allow").join("test_liveness.toml");
    std::fs::write(&empty, "# nothing allowed\n").expect("write");
    let argv = args(&["--workspace-root", root.to_str().expect("utf-8"), "--allowlist", empty.to_str().expect("utf-8")]);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_cli(&argv, &mut out, &mut err), 1);
    let stderr = String::from_utf8_lossy(&err);
    assert!(stderr.starts_with("FAIL check-test-liveness"), "{stderr}");
    assert!(stderr.contains("arbitrary_bytes_never_panic_the_decoder"), "{stderr}");
    let packages = load_workspace(&root).expect("workspace");
    let committed =
        parse_allowlist(&std::fs::read_to_string(root.join("registries/test_liveness.toml")).expect("allowlist"))
            .expect("parses");
    assert!(check(&packages, &committed).is_ok());
    let mut stale = committed.clone();
    stale.push(Allow {
        package: "fchem-elements".to_owned(),
        file: "tests/no_such_file.rs".to_owned(),
        name: "gone".to_owned(),
        reason: "planted".to_owned(),
    });
    let r = check(&packages, &stale);
    assert_eq!(r.stale.len(), 1, "{:?}", r.stale);
    assert!(!r.is_ok());
}
