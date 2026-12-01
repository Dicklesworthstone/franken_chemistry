//! BD-058.02: the planted-fixture registry.
//!
//! Green proves: the committed registry (every sibling arm registered by BD-058.02 plus fchem-vv's own) validates
//! against the gate kinds and the committed tolerance file; unknown gates, duplicates, kind-less gates, mismatched or
//! missing tolerance keys and malformed locators are refused; a no-planted-defect arm is listed and never live; the
//! content digest is independent of registration order. It does NOT prove the registered arms are live: that is the
//! harness's run over a capture (BD-058.04, `fchem-liveness`).

mod support;

use fchem_vv::gauntlet::tolerances::{TolKey, ToleranceFile};
use fchem_vv::gauntlet::{FixtureRef, GateId, PlantedDefectId};
use fchem_vv::harness::libtest::TestOutcome;
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::harness::{ArmEvidence, Evaluation, Observer, PairState, Row, RowState};
use fchem_vv::planted::{
    LivenessPair, PlantedArm, Registry, RegistryError, entries, gate_from_text,
};
use support::{CASES, Log, Rng, base_seed, case_seed, seed_input};

fn tol() -> ToleranceFile {
    ToleranceFile::committed().expect("committed tolerances")
}

#[test]
fn the_committed_registry_validates_and_lists_every_pair_with_its_digest() {
    let tol = tol();
    let registry =
        Registry::new(entries::registered_pairs(), &tol).expect("the committed registry validates");
    let pairs = registry.pairs();
    assert_eq!(pairs.len(), entries::registered_pairs().len());
    let crates: std::collections::BTreeSet<&str> = pairs.iter().map(|p| p.honest.krate).collect();
    for k in [
        "fchem-vv",
        "fchem-molgraph",
        "fchem-formula",
        "fchem-polymer",
        "fchem-elements",
        "fchem-registry",
        "fchem-specimen",
        "fchem-claim",
        "fchem-admit",
    ] {
        assert!(crates.contains(k), "{k} has no registered arm");
    }
    let mut log = Log::new("bd058_02_listing.jsonl");
    for row in registry.listing() {
        let p = row.pair;
        assert!(
            tol.get(&p.tol).is_some(),
            "{} has no tolerance entry",
            p.tol
        );
        log.push(
            LogLine::check("BD-058.02", "registry/list", log.started)
                .outcome(if row.live_candidate {
                    "PASS"
                } else {
                    "PENDING"
                })
                .input("pair", b3(p.canonical().as_bytes()))
                .extra("gate", json_str(p.gate.as_str()))
                .extra("arm", json_str(p.arm))
                .extra("kind", json_str(row.kind.name()))
                .extra("planted", json_str(&p.planted.label()))
                .extra("honest_test", json_str(&p.honest.to_string()))
                .extra("combined", row.combined.to_string()),
        );
    }
    let digest = registry.content_digest();
    log.push(
        LogLine::check("BD-058.02", "registry/digest", log.started)
            .input("registry", format!("b3:{digest}"))
            .extra("pairs", pairs.len().to_string())
            .extra("gates", registry.gates().len().to_string()),
    );
    log.finish();
}

#[test]
fn an_unknown_gate_is_a_registry_error() {
    match gate_from_text("G-VV-CG1-99") {
        Err(RegistryError::UnknownGate(e)) => assert_eq!(e.text, "G-VV-CG1-99"),
        other => panic!("expected UnknownGate, got {other:?}"),
    }
    assert_eq!(gate_from_text("G-VV-CG1-02"), Ok(GateId::G_VV_CG1_02));
}

#[test]
fn a_duplicate_pair_is_refused() {
    let mut pairs = entries::registered_pairs();
    let first = pairs[0];
    pairs.push(first);
    assert_eq!(
        Registry::new(pairs, &tol()),
        Err(RegistryError::Duplicate {
            gate: first.gate,
            arm: first.arm
        })
    );
    // The same (gate, arm) with different tests is still a duplicate.
    let mut pairs = entries::registered_pairs();
    let mut other = pairs[0];
    other.honest = FixtureRef::new(
        "fchem-vv",
        "tests/registry.rs",
        "a_duplicate_pair_is_refused",
    );
    pairs.push(other);
    assert!(matches!(
        Registry::new(pairs, &tol()),
        Err(RegistryError::Duplicate { .. })
    ));
}

#[test]
fn tolerance_keys_and_locators_are_checked() {
    let tol = tol();
    let base = entries::registered_pairs()
        .into_iter()
        .find(|p| p.gate == GateId::G_VV_CG1_02)
        .expect("the CG1-02 pair");
    let mut wrong_key = base;
    wrong_key.tol = TolKey::gate(GateId::G_VV_CGR_06);
    assert!(matches!(
        Registry::new(vec![wrong_key], &tol),
        Err(RegistryError::TolGateMismatch { .. })
    ));
    let mut arm_key = base;
    arm_key.tol = TolKey::arm(GateId::G_VV_CG1_02, "no-such-arm");
    assert_eq!(
        Registry::new(vec![arm_key], &tol),
        Err(RegistryError::ToleranceMissing(arm_key.tol))
    );
    let thin = ToleranceFile::parse(
        "schema = \"franken-chemistry-gate-tolerances-v1\"\n[gate.\"G-VV-CGR-06\"]\nsemantics = \"exact\"\n\
         quantity = \"q\"\nbound = 0\nhistory = [{ change = \"initial\", phase = \"M0\", bead = \"BD-058.07\", \
         evidence = \"e\" }]\n",
    )
    .expect("a one-entry file");
    assert_eq!(
        Registry::new(vec![base], &thin),
        Err(RegistryError::ToleranceMissing(base.tol))
    );
    let bad_locators = [
        FixtureRef::new("other-crate", "tests/x.rs", "t"),
        FixtureRef::new("fchem-vv", "benches/x.rs", "t"),
        FixtureRef::new("fchem-vv", "tests/a/b.rs", "t"),
        FixtureRef::new("fchem-vv", "tests/x.rs", "not an ident"),
        FixtureRef::new("fchem-vv", "tests/x.rs", ""),
    ];
    for bad in bad_locators {
        let mut p = base;
        p.honest = bad;
        assert!(
            matches!(
                Registry::new(vec![p], &tol),
                Err(RegistryError::Malformed(_))
            ),
            "{bad} was accepted"
        );
    }
    let mut bad_arm = base;
    bad_arm.arm = "T-Ladder";
    assert!(matches!(
        Registry::new(vec![bad_arm], &tol),
        Err(RegistryError::Malformed(_))
    ));
}

#[test]
fn an_arm_with_no_planted_defect_in_the_plan_is_listed_and_never_live() {
    let honest = FixtureRef::new("fchem-synthetic", "tests/arms.rs", "honest_passes");
    let none = LivenessPair {
        gate: GateId::G_VV_CGR_06,
        arm: "no-pd",
        planted: PlantedArm::NoneInPlan {
            note: "synthetic: the plan names no planted defect for this arm",
        },
        honest,
        tol: TolKey::gate(GateId::G_VV_CGR_06),
    };
    let registry = Registry::new(vec![none], &tol()).expect("a none-in-plan arm registers");
    let listing = registry.listing();
    assert_eq!(listing.len(), 1);
    assert!(!listing[0].live_candidate);
    assert!(
        listing[0]
            .pair
            .planted
            .label()
            .starts_with("none-in-plan: ")
    );
    let mut observer = Observer::default();
    observer.sources.insert(
        ("fchem-synthetic".into(), "tests/arms.rs".into()),
        "#[test]\nfn honest_passes() {}\n".into(),
    );
    observer.capture = Some(fchem_vv::harness::libtest::Capture::parse(
        "     Running unittests src/lib.rs (target/debug/deps/fchem_synthetic-0123abcd)\n\nrunning 0 tests\n\n\
         \x20    Running tests/arms.rs (target/debug/deps/arms-89ab)\n\nrunning 1 test\ntest honest_passes ... ok\n",
    ));
    let eval = Evaluation::run(&registry, &observer);
    assert_eq!(eval.arms[0].honest, ArmEvidence::Test(TestOutcome::Passed));
    assert_eq!(eval.arms[0].state, PairState::NotLive);
    assert_eq!(eval.gate_states()[&GateId::G_VV_CGR_06], PairState::NotLive);
    let row = Row {
        id: "synthetic".into(),
        battery: [GateId::G_VV_CGR_06].into_iter().collect(),
    };
    assert!(
        matches!(eval.row_state(&row), RowState::Ungated(_)),
        "a not-live gate never gates a row"
    );
}

#[test]
fn registration_order_never_changes_the_content_digest() {
    let tol = tol();
    let pairs = entries::registered_pairs();
    let reference = Registry::new(pairs.clone(), &tol).expect("committed registry");
    let digest = reference.content_digest();
    let mut log = Log::new("bd058_02_order.jsonl");
    let base = base_seed();
    for i in 0..CASES {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let mut shuffled = pairs.clone();
        rng.shuffle(&mut shuffled);
        let r = Registry::new(shuffled, &tol).expect("a permutation validates");
        let observed = r.content_digest();
        assert_eq!(
            observed, digest,
            "stage registry/order/{i}: seed {seed} expected digest {digest} observed {observed}"
        );
        assert_eq!(
            r.pairs(),
            reference.pairs(),
            "stage registry/order/{i}: seed {seed}"
        );
        log.push(
            LogLine::check("BD-058.02", format!("registry/order/{i}"), log.started)
                .input("seed", seed_input(seed))
                .input("registry", format!("b3:{observed}")),
        );
    }
    log.finish();
    // A changed pair changes the digest (the digest covers content, not just count).
    let mut changed = pairs;
    changed[0].planted = PlantedArm::Defect {
        id: PlantedDefectId::PD_57,
        test: changed[0].honest,
    };
    assert_ne!(
        Registry::new(changed, &tol)
            .expect("valid")
            .content_digest(),
        digest
    );
}
