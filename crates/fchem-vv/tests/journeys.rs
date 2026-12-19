//! The `fchem-vv` journey target (BD-064.03, BD-064.06). `cargo xtask journey run <ID>` runs this target with the
//! journey's canonical bundle in `FCHEM_JOURNEY_BUNDLE` (see `fchem_vv::journey::entry`) and collects the JSON lines and
//! the `fchem-journey-receipt` line it prints. Run without a request (an ordinary `cargo test`), it runs the checked-in
//! fixture journey `xtask/tests/fixtures/journeys/j-z-01-fixture` in process and checks the receipt's shape.
//!
//! In request mode the test passes when the journey ran and printed a receipt, whatever its colour: judging the colour
//! is the runner's (`xtask journey run` exits non-zero on red). Green does NOT prove a maintained journey is green.
//! A requested run also loads the ledger inputs `xtask journey run` sends (registered invalidation events and the
//! baseline receipt) and applies the outcome ratchet before printing (BD-068.01; `fchem_vv::journey::ledger`).

use std::path::Path;

use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::entry::{self, Request};
use fchem_vv::journey::ledger;
use fchem_vv::journey::runner::{HostClass, RunConfig};
use fchem_vv::journey::{Coverage, JourneyVerdict, Phase, StageOutcome, stages};

fn fixture_request() -> Request {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../xtask/tests/fixtures/journeys/j-z-01-fixture");
    Request {
        bundle: Bundle::from_dir(&dir).expect("fixture journey dir"),
        id: Some("J-Z-01".into()),
        config: RunConfig {
            phase: Phase::M0,
            host: entry::local_host(),
            max_attempts: 2,
            claims_rows: Default::default(),
            invalidations: Vec::new(),
            events: fchem_vv::journey::invalidation::EventRegister::new(),
            git_rev: fchem_vv::harness::log::git_rev(),
            toolchain: "unrecorded".into(),
            crates_linked: [
                "fchem-admit",
                "fchem-claim",
                "fchem-formulation",
                "fchem-packs",
                "fchem-runtime",
                "fchem-specimen",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            profile: None,
            corpus: None,
            rights: None,
        },
        bead: None,
    }
}

#[test]
fn journey_target() {
    let (request, requested) = match entry::request_from_env() {
        Ok(Some(r)) => (r, true),
        Ok(None) => (fixture_request(), false),
        Err(e) => panic!("journey request refused: {e}"),
    };
    if requested {
        // BD-068.01: a requested run loads the ledger's registered events and baseline and applies the outcome
        // ratchet before its receipt is printed (`fchem_vv::journey::ledger`).
        let inputs = ledger::inputs_from_env()
            .unwrap_or_else(|e| panic!("journey ledger inputs refused: {e}"));
        let ratcheted = ledger::execute(&request, &stages::library(), &inputs)
            .unwrap_or_else(|e| panic!("journey did not run: {e}"));
        ledger::print(&ratcheted).expect("print the journey lines, receipt and ratchet summary");
        return;
    }
    let executed = entry::execute(&request, &stages::library())
        .unwrap_or_else(|e| panic!("journey did not run: {e}"));
    entry::print(&executed).expect("print the journey lines and receipt");
    let r = &executed.receipt;
    let kinds: Vec<&str> = r.stages.iter().map(|s| s.outcome.label()).collect();
    assert_eq!(kinds, ["Evaluated", "Refused", "Absent"], "{r:?}");
    assert_eq!(
        r.stages[1].outcome.refusal(),
        Some("FCHEM-DATA-ROLE-DESTINATION"),
        "pack-role-check: {:?}",
        r.stages[1].outcome
    );
    assert!(matches!(r.stages[2].outcome, StageOutcome::Absent { .. }));
    assert_eq!(
        r.properties.get("origin_class").map(String::as_str),
        Some("Computed")
    );
    assert_eq!(
        r.crates_exercised
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["fchem-claim", "fchem-packs"]
    );
    assert_eq!(r.coverage, Coverage::Gap(vec!["verdict".into()]));
    assert_eq!(r.verdict(), JourneyVerdict::Green, "{:?}", r.verdict());
    assert!(matches!(
        entry::local_host(),
        HostClass::MacosDev | HostClass::Unqualified(_)
    ));
}
