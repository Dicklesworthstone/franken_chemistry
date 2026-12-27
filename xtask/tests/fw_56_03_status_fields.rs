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

/// Exercise the public checker with Rust source, including the original evasions
/// and unrelated literals which previously caused false alarms on the same line.
#[test]
fn status_is_bound_to_its_declaration_pattern_or_argument() {
    use FindingKind::{Field, KeyRead, Setter};
    use xtask::check_color::source::PackageSource;

    let planted = r###"pub struct A<F: Fn(u8)> { pub verified: bool, callback: F }
pub struct B<F> where F: Fn() -> bool { pub(crate) is_sound: Option<bool>, f: F }
pub extern "C" fn set_admitted(_: bool) {}
pub(crate) extern fn force_proven(_: bool) {}
fn parse_key(k: &str, enabled: bool) -> bool {
    match k {
        "consistent" | "ok" => true,
        "validated" if enabled => true,
        "certified"
            => true,
        r#"is_verified"# => true,
        _ => false,
    }
}
fn parse_field(entries: &Map) {
    string_field(
        entries,
        "compatible",
    );
}"###;
    let additional = r###"pub struct C<const N: usize = { 1 + 2 }> {
    pub is_compatible: Result<u8, bool>,
}
pub(super) unsafe extern "C" fn mark_validated() {}
fn read(text: &str, c: bool, table: &Map) -> Result<bool, E> {
    table.get /* field */ (r##"admitted"##);
    table.get::<str>("ver\x69fied");
    let url = "https://example.org"; table.lookup("is_\u{73}ound");
    match text {
        "x" => { Ok(true) }
        | r"exact" | "is_consistent"
            if c => Ok(false),
        "proven" => Err(E).or(Ok(true)),
        "validated" => return Err(E),
        _ => Ok(false),
    }
}"###;
    let honest = r###"pub struct B<F: Fn()>(F);
pub fn verified(_: &B<fn()>) -> bool { true }
fn read(text: &str, c: bool, table: &Map) -> Result<bool, E> {
    let note = "compatible"; table.get("units");
    table.get("value"); /* "verified" */
    let other = "sound"; table.get("https://example.com");
    let _ = table.get(format_field(foo("admitted")));
    match text {
        "validated" | "exact" if c => Err(E),
        "certified" => return Err(E),
        "set" if text == "proven" => Ok(true),
        "tag" => { log("consistent"); Ok(false) }
        "unknown" => Err(E), "other" => Ok(false),
        _ => Ok(false),
    }
}
#[cfg(test)]
pub extern "C" fn set_sound(_: bool) {}"###;
    let pkg = PackageSource::new(
        "fchem-fixture",
        &[
            ("src/lib.rs", "mod planted; mod additional; mod honest;"),
            ("src/planted.rs", planted),
            ("src/additional.rs", additional),
            ("src/honest.rs", honest),
        ],
    );
    let report = check(&[pkg], &[]);
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    assert_eq!(report.files, 4);
    let hits = |file: &str| {
        report
            .unallowed
            .iter()
            .filter(|f| f.file == file)
            .map(|f| (f.line, f.kind, f.name.as_str()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        hits("src/planted.rs"),
        [
            (1, Field, "verified"),
            (2, Field, "is_sound"),
            (3, Setter, "set_admitted"),
            (4, Setter, "force_proven"),
            (7, KeyRead, "consistent"),
            (8, KeyRead, "validated"),
            (9, KeyRead, "certified"),
            (11, KeyRead, "is_verified"),
            (18, KeyRead, "compatible"),
        ]
    );
    assert_eq!(
        hits("src/additional.rs"),
        [
            (2, Field, "is_compatible"),
            (4, Setter, "mark_validated"),
            (6, KeyRead, "admitted"),
            (7, KeyRead, "verified"),
            (8, KeyRead, "is_sound"),
            (11, KeyRead, "exact"),
            (11, KeyRead, "is_consistent"),
            (13, KeyRead, "proven"),
        ]
    );
    assert_eq!(hits("src/honest.rs"), [], "{report:?}");
    assert_eq!(report.unallowed.len(), 17);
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
