//! INV-SUB-06 gate arms for the enumeration ratchet (BD-025.03), both ways, through `cargo xtask check-ratchet` over
//! fixture crates whose variants are counted from real rustdoc JSON, then the real workspace.
//!
//! | Arm | Planted defect (must fail) | Honest control (must pass) |
//! |---|---|---|
//! | Growth | `Kernel` grows to 5 variants, the ratchet keeps `current` 4 | `current` 5 edited with the variant |
//! | Ceiling | `current` 8 raised past `ceiling` 7 (the enum has 8) | `current` 7 at `ceiling` 7 (the enum has 7) |
//!
//! Removing the fifth variant again returns the growth arm's verdict to pass at `current` 4 (BD-025.02's round trip,
//! here over rustdoc). The real-workspace run passes with the M0 values (every crate absent, counted 0); it uses
//! `--no-base` because an rch worker has no `.git`, so its ceiling-change rule is recorded as not run (the local
//! `cargo xtask check-ratchet` reads the base from git). One line per arm and direction, stage
//! `ratchet/<arm>/<planted|honest>`; an uncaught plant prints "plant not detected" and fails.
//!
//! What green does NOT prove: that the bead which changed `current` added the variant, or that a new variant is right.

mod lint_support;

use std::path::Path;
use std::time::Instant;

use lint_support::{
    cli, enum_lib, finding_lines, fixture, keep, log_file_lines, repo_root, scratch, set_lib,
    write_workspace,
};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

/// Run the CLI over the fixture workspace with a fixture ratchet against `base.json`.
fn ratchet(root: &Path, file: &str, tag: &str) -> (i32, String, Vec<String>) {
    let log = root.join(format!("{tag}.jsonl"));
    let (code, out, err) = cli(&[
        "check-ratchet",
        "--workspace-root",
        root.to_str().expect("utf-8"),
        "--ratchet",
        fixture(&format!("ratchet/enumeration/{file}"))
            .to_str()
            .expect("utf-8"),
        "--base-file",
        fixture("ratchet/enumeration/base.json")
            .to_str()
            .expect("utf-8"),
        "--adr-register",
        fixture("ratchet/enumeration/adr_register.md")
            .to_str()
            .expect("utf-8"),
        "--target-dir",
        root.join("target").to_str().expect("utf-8"),
        "--log",
        log.to_str().expect("utf-8"),
    ]);
    println!("{tag} ({file}): exit {code}\n{out}{err}");
    (code, format!("{out}{err}"), log_file_lines(&log))
}

fn arm_line(
    arm: &str,
    dir: &str,
    file: &str,
    lib: &str,
    code: i32,
    findings: &[String],
    started: Instant,
) -> String {
    let want_fail = dir == "planted";
    let caught = (code != 0) == want_fail;
    RunLine::check("BD-025.03", format!("ratchet/{arm}/{dir}"), started)
        .input(
            file,
            digest(
                std::fs::read(fixture(&format!("ratchet/enumeration/{file}")))
                    .expect("fixture")
                    .as_slice(),
            ),
        )
        .input("src/lib.rs", digest(lib.as_bytes()))
        .outcome(if caught { "PASS" } else { "FAIL" })
        .extra("exit", code.to_string())
        .extra(
            "findings",
            format!(
                "[{}]",
                findings
                    .iter()
                    .map(|f| xtask::json::format_json_string(f))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        )
        .extra(
            "expected",
            xtask::json::format_json_string(if want_fail {
                "fail (planted)"
            } else {
                "pass (honest)"
            }),
        )
        .render()
        .expect("arm line")
}

#[test]
fn growth_arm_planted_fails_honest_passes_and_removal_restores() {
    let root = scratch("ratchet-growth");
    let five = enum_lib("Kernel", 5);
    write_workspace(&root, &[("fchem-protocol", &five)], &[]);
    let mut lines = Vec::new();

    let started = Instant::now();
    let (code, text, cli_lines) = ratchet(&root, "growth_planted.json", "growth-planted");
    let f = finding_lines(&text);
    lines.extend(cli_lines);
    lines.push(arm_line(
        "growth",
        "planted",
        "growth_planted.json",
        &five,
        code,
        &f,
        started,
    ));
    assert!(
        code == 1,
        "plant not detected: an enum growth without a ratchet edit passed\n{text}"
    );
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(
        f[0].starts_with("[inv-sub-06/count] protocol_kernels: `fchem-protocol::Kernel` has 5 variant(s), but `current` is 4"),
        "{f:?}"
    );

    let started = Instant::now();
    let (code, text, cli_lines) = ratchet(&root, "growth_honest.json", "growth-honest");
    let f = finding_lines(&text);
    lines.extend(cli_lines);
    lines.push(arm_line(
        "growth",
        "honest",
        "growth_honest.json",
        &five,
        code,
        &f,
        started,
    ));
    assert_eq!(code, 0, "growth with its `current` edit must pass\n{text}");

    // Round trip: remove the fifth variant; the original ratchet (current 4) passes again.
    let started = Instant::now();
    let four = enum_lib("Kernel", 4);
    set_lib(&root, "fchem-protocol", &four);
    let (code, text, cli_lines) = ratchet(&root, "base.json", "growth-removed");
    let f = finding_lines(&text);
    lines.extend(cli_lines);
    lines.push(arm_line(
        "growth",
        "honest",
        "base.json",
        &four,
        code,
        &f,
        started,
    ));
    assert_eq!(
        code, 0,
        "removing the variant restores the verdict at current 4\n{text}"
    );
    assert!(text.contains(
        "fchem-protocol::Kernel has 4 variant(s); current 4 ceiling 7; ceiling unchanged"
    ));
    keep("bd025_03_growth_arm.jsonl", &lines);
}

#[test]
fn ceiling_arm_planted_fails_honest_passes() {
    let root = scratch("ratchet-ceiling");
    let eight = enum_lib("Kernel", 8);
    write_workspace(&root, &[("fchem-protocol", &eight)], &[]);
    let mut lines = Vec::new();

    let started = Instant::now();
    let (code, text, cli_lines) = ratchet(&root, "ceiling_planted.json", "ceiling-planted");
    let f = finding_lines(&text);
    lines.extend(cli_lines);
    lines.push(arm_line(
        "ceiling",
        "planted",
        "ceiling_planted.json",
        &eight,
        code,
        &f,
        started,
    ));
    assert!(
        code == 1,
        "plant not detected: a current raised past ceiling passed\n{text}"
    );
    assert_eq!(
        f.len(),
        1,
        "only the ceiling rule fires (the count matches): {f:?}"
    );
    assert!(
        f[0].starts_with("[inv-sub-06/ceiling] protocol_kernels: `current` 8 exceeds `ceiling` 7"),
        "{f:?}"
    );

    let started = Instant::now();
    let seven = enum_lib("Kernel", 7);
    set_lib(&root, "fchem-protocol", &seven);
    let (code, text, cli_lines) = ratchet(&root, "ceiling_honest.json", "ceiling-honest");
    let f = finding_lines(&text);
    lines.extend(cli_lines);
    lines.push(arm_line(
        "ceiling",
        "honest",
        "ceiling_honest.json",
        &seven,
        code,
        &f,
        started,
    ));
    assert_eq!(code, 0, "current at ceiling must pass\n{text}");
    keep("bd025_03_ceiling_arm.jsonl", &lines);
}

#[test]
fn real_workspace_passes_with_the_m0_values() {
    let started = Instant::now();
    let repo = repo_root();
    let log = lint_support::tmp().join(format!("ratchet-real-{}.jsonl", std::process::id()));
    let (code, out, err) = cli(&[
        "check-ratchet",
        "--workspace-root",
        repo.to_str().expect("utf-8"),
        "--no-base",
        "--target-dir",
        lint_support::tmp()
            .join("ratchet-real-target")
            .to_str()
            .expect("utf-8"),
        "--log",
        log.to_str().expect("utf-8"),
    ]);
    println!("{out}{err}");
    assert_eq!(
        code, 0,
        "the ratchet passes on the real workspace at M0\n{out}{err}"
    );
    for row in [
        "protocol_kernels",
        "fchem_ir_opcodes",
        "worker_request_kinds",
    ] {
        assert!(
            out.contains(&format!("PASS {row}: crate ")) && out.contains("absent, counts 0"),
            "{row}"
        );
    }
    let mut lines = log_file_lines(&log);
    assert_eq!(lines.len(), 3, "one line per enum");
    lines.push(
        RunLine::check("BD-025.03", "ratchet/real-workspace/honest", started)
            .input("stdout", digest(out.as_bytes()))
            .input("stderr", digest(err.as_bytes()))
            .outcome("PASS")
            .extra(
                "ceiling_rule",
                xtask::json::format_json_string(
                    "not run: --no-base (no .git on an rch worker; the local CLI reads HEAD)",
                ),
            )
            .render()
            .expect("line"),
    );
    keep("bd025_03_real_workspace.jsonl", &lines);
}
