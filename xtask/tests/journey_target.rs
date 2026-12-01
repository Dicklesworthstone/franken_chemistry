#![forbid(unsafe_code)]
//! BD-064.03: the `fchem-vv` journey target's normal `fchem-*` dependencies are exactly the six of §44.2 row 26, and
//! `check-layers` fails a seventh (`check-layers/util-undeclared-dep`) or a missing one
//! (`check-layers/journey-target-missing-dep`). The honest case reads the committed `crates/fchem-vv/Cargo.toml`; the
//! planted cases edit that dependency list. One §56.0 line per case (`stage` `check-layers/journey-target`).
//!
//! What green does NOT prove: that the live `cargo metadata` graph matches the manifest read here (the live
//! `check-layers` run in `g_contracts_layers.rs` covers that), or anything about dev-dependencies, which the rule
//! ignores by design.

use std::path::Path;
use std::time::Instant;

use xtask::check_layers::{
    JOURNEY_TARGET_CRATE, LayerRuleKind, UTIL_ALLOWED_NORMAL_DEPS, evaluate_layers,
};
use xtask::check_schedule::{MetadataDep, MetadataPackage, WorkspaceMetadata};
use xtask::journey::b3;
use xtask::journey::run_log::{RunLine, emit};
use xtask::schedule::Schedule;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
}

/// Normal `fchem-*` dependency names under `[dependencies]` of a manifest (`name.workspace = true` or `name = …`).
fn normal_fchem_deps(manifest: &str) -> Vec<String> {
    let mut in_deps = false;
    let mut out = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_deps = line == "[dependencies]";
            continue;
        }
        if !in_deps || line.starts_with('#') {
            continue;
        }
        let name = line.split(['.', '=', ' ']).next().unwrap_or("");
        if name.starts_with("fchem-") {
            out.push(name.to_owned());
        }
    }
    out
}

/// A dependency edge: name and kind (`None` normal, `Some("dev")` and so on).
type Dep<'a> = (String, Option<&'a str>);
/// A case: name, the target's dependency list, and the rule that must fire (`None` for a pass).
type Case<'a> = (String, Vec<Dep<'a>>, Option<LayerRuleKind>);

fn metadata(target_deps: &[(String, Option<&str>)]) -> WorkspaceMetadata {
    let pkg = |name: &str, deps: Vec<MetadataDep>| MetadataPackage {
        id: format!("{name} 0.1.0 (path+file:///ws/crates/{name})"),
        name: name.to_owned(),
        manifest_path: format!("/ws/crates/{name}/Cargo.toml"),
        dependencies: deps,
    };
    let deps = target_deps
        .iter()
        .map(|(name, kind)| MetadataDep {
            name: name.clone(),
            rename: None,
            kind: kind.map(str::to_owned),
            path: None,
        })
        .collect();
    let packages = vec![pkg(JOURNEY_TARGET_CRATE, deps)];
    WorkspaceMetadata {
        workspace_root: "/ws".to_owned(),
        workspace_members: packages.iter().map(|p| p.id.clone()).collect(),
        packages,
        resolve_nodes: Vec::new(),
    }
}

#[test]
fn journey_target_exactly_six_passes_and_a_seventh_or_missing_dependency_fails() {
    let manifest_path = root().join("crates/fchem-vv/Cargo.toml");
    let schedule_path = root().join("registries/schedule.toml");
    let manifest = std::fs::read_to_string(&manifest_path).expect("fchem-vv manifest");
    let schedule_text = std::fs::read_to_string(&schedule_path).expect("schedule.toml");
    let schedule = Schedule::parse(&schedule_text).expect("schedule parses");
    let (m_hash, s_hash) = (
        b3::digest(manifest.as_bytes()),
        b3::digest(schedule_text.as_bytes()),
    );
    let honest: Vec<(String, Option<&str>)> = normal_fchem_deps(&manifest)
        .into_iter()
        .map(|d| (d, None))
        .collect();

    // (case, dependency list, the rule that must fire or None for a pass)
    let mut cases: Vec<Case<'_>> = vec![("honest/committed-manifest".into(), honest.clone(), None)];
    let mut seventh = honest.clone();
    seventh.push(("fchem-rung-gc".into(), None));
    cases.push((
        "planted/seventh-fchem-rung-gc".into(),
        seventh,
        Some(LayerRuleKind::UtilUndeclaredDep),
    ));
    for gone in UTIL_ALLOWED_NORMAL_DEPS {
        let fewer = honest.iter().filter(|(d, _)| d != gone).cloned().collect();
        cases.push((
            format!("planted/missing-{gone}"),
            fewer,
            Some(LayerRuleKind::JourneyTargetMissingDep),
        ));
    }
    let demoted = honest
        .iter()
        .map(|(d, k)| {
            if d == "fchem-claim" {
                (d.clone(), Some("dev"))
            } else {
                (d.clone(), *k)
            }
        })
        .collect();
    cases.push((
        "planted/claim-as-dev-only".into(),
        demoted,
        Some(LayerRuleKind::JourneyTargetMissingDep),
    ));

    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (case, deps, want) in &cases {
        let t = Instant::now();
        let v = evaluate_layers(&schedule, &metadata(deps), &[]);
        let observed = match want {
            None => v.is_ok(),
            Some(rule) => v.has_rule(*rule),
        };
        let expected = want.map_or("PASS", |r| r.code());
        let seen = if v.is_ok() {
            "PASS".to_owned()
        } else {
            v.findings
                .iter()
                .map(|f| f.rule.code())
                .collect::<Vec<_>>()
                .join(",")
        };
        if !observed {
            failures.push(format!("{case}: expected {expected}, observed {seen}\n{v}"));
        }
        lines.push(
            RunLine::check("BD-064.03", "check-layers/journey-target", t)
                .input("cargo_toml", m_hash.clone())
                .input("schedule_toml", s_hash.clone())
                .input("case", b3::digest(case.as_bytes()))
                .outcome(if observed { "PASS" } else { "FAIL" })
                .extra("case", xtask::json::format_json_string(case))
                .extra("expected", xtask::json::format_json_string(expected))
                .extra("observed", xtask::json::format_json_string(&seen))
                .render()
                .expect("schema-valid line"),
        );
    }
    let honest_v = evaluate_layers(&schedule, &metadata(&honest), &[]);
    let mut six: Vec<String> = UTIL_ALLOWED_NORMAL_DEPS
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    six.sort();
    assert_eq!(
        honest_v.journey_target_deps.as_ref(),
        Some(&six),
        "{honest_v}"
    );
    assert!(
        honest_v
            .to_string()
            .contains("journey target `fchem-vv` normal fchem-* deps (6)"),
        "{honest_v}"
    );
    assert!(
        honest_v
            .to_json_line()
            .contains("\"normal_fchem_deps\":[\"fchem-admit\""),
        "{}",
        honest_v.to_json_line()
    );
    emit(
        Path::new(env!("CARGO_TARGET_TMPDIR")),
        "bd064_03_check_layers.jsonl",
        &lines,
    )
    .expect("write log");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
