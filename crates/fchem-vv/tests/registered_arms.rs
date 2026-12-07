//! BD-058.02 / BD-058.04: every registered arm exists in this workspace's source as a `#[test]` that is not ignored.
//!
//! This is the static half of RISK-18 on the real registry: a sibling crate that deletes, renames or `#[ignore]`s a
//! registered planted or honest test turns this test red at its next `cargo test -p fchem-vv --features gauntlet`.
//! Green is a desk check: every arm is PENDING here, never PASS. Whether the arms catch their defects is read from a
//! run capture by `fchem-liveness` (BD-058.08).

mod support;

use fchem_vv::gauntlet::tolerances::ToleranceFile;
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::harness::source::SourceState;
use fchem_vv::harness::{Evaluation, Observer, PairState};
use fchem_vv::planted::{Registry, entries};
use support::Log;

#[test]
fn every_registered_arm_is_a_live_test_in_source() {
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let registry = Registry::new(entries::registered_pairs(), &tol).expect("committed registry");
    let root = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    let observer = Observer {
        source_root: Some(root.clone()),
        ..Observer::default()
    };
    let mut log = Log::new("bd058_registered_arms.jsonl");
    let mut problems = Vec::new();
    for p in registry.pairs() {
        for (side, t) in p
            .planted
            .test()
            .map(|t| ("planted", t))
            .into_iter()
            .chain([("honest", p.honest)])
        {
            let state = observer.source_state(&t);
            let text = std::fs::read(t.crate_dir(&root).join(t.file)).unwrap_or_default();
            if state != Some(SourceState::Present) {
                problems.push(format!("{}/{} {side} {t}: {state:?}", p.gate, p.arm));
            }
            log.push(
                LogLine::check(
                    "BD-058.04",
                    format!("registered-arms/{}/{}/{side}", p.gate, p.arm),
                    log.started,
                )
                .outcome("PENDING")
                .input("source", b3(&text))
                .extra("test", json_str(&t.to_string()))
                .extra("source_state", json_str(&format!("{state:?}"))),
            );
        }
    }
    log.finish();
    assert!(
        problems.is_empty(),
        "registered arms not runnable:\n{}",
        problems.join("\n")
    );
    let eval = Evaluation::run(&registry, &observer);
    assert!(
        eval.arms.iter().all(|a| a.state == PairState::Pending),
        "a desk check is PENDING, never PASS"
    );
}

#[test]
fn all_29_d013_m0_gates_are_registered_in_liveness_harness() {
    use std::collections::BTreeSet;
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let registry = Registry::new(entries::registered_pairs(), &tol).expect("committed registry");
    let registered: BTreeSet<String> = registry
        .pairs()
        .iter()
        .map(|p| p.gate.as_str().to_owned())
        .collect();
    let staging = include_str!("../registers/g_vv_staging.toml");
    let mut m0_gates = BTreeSet::new();
    let mut current_id: Option<&str> = None;
    let mut current_is_m0 = false;
    let mut flush = |id: &mut Option<&str>, is_m0: &mut bool| {
        if *is_m0
            && let Some(gid) = *id
        {
            m0_gates.insert(gid.to_owned());
        }
        *id = None;
        *is_m0 = false;
    };
    for raw in staging.lines() {
        let line = raw.trim();
        if line == "[[gate]]" {
            flush(&mut current_id, &mut current_is_m0);
        } else if let Some(rest) = line.strip_prefix("id = \"") {
            current_id = rest.strip_suffix('"');
        } else if line == "live_phase = \"M0\"" {
            current_is_m0 = true;
        }
    }
    flush(&mut current_id, &mut current_is_m0);
    assert_eq!(m0_gates.len(), 29, "D-013 defines exactly 29 M0 gates");
    let missing: Vec<&String> = m0_gates.difference(&registered).collect();
    assert!(
        missing.is_empty(),
        "M0 G-VV-CG* gates missing from fchem-vv planted::entries: {missing:?}"
    );
}
