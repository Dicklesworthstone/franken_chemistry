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
            let text = std::fs::read(root.join(t.krate).join(t.file)).unwrap_or_default();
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
