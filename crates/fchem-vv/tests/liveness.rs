//! BD-058.04: the liveness harness (CGR-06; INV-VV-01; RISK-18).
//!
//! Green proves: on synthetic gates driven through the real evidence path (source scan, libtest capture, in-process
//! verdicts), the six cases give live, red, red, red, red and not-a-pass; ignoring, deleting or fixing a planted arm
//! ungates its row with no manual step, including on fchem-vv's real CG1-02 arm; a gate is live exactly when every
//! planted arm is caught and every honest arm passes over seeded registries; a desk check is PENDING; the capture
//! reader attributes sections and flags incomplete ones. It does NOT prove any sibling arm is live today: that needs a
//! capture of their run (`fchem-liveness`, BD-058.08), and a capture can only report what libtest printed.

mod support;

use std::collections::{BTreeMap, BTreeSet};

use fchem_vv::gauntlet::tolerances::{TolKey, ToleranceFile};
use fchem_vv::gauntlet::{AuditVerdict, ChemAudit, FixtureRef, GateId, PlantedDefectId, StateView};
use fchem_vv::harness::libtest::{Binary, Capture, TestOutcome};
use fchem_vv::harness::log::{LogLine, b3, json_str, rev_or_sentinel};
use fchem_vv::harness::source::{SourceState, scan_test_fn};
use fchem_vv::harness::{
    ArmPair, Evaluation, LivenessRule, Observer, PairState, RedReason, Row, RowState,
};
use fchem_vv::planted::{LivenessPair, PlantedArm, Registry, entries};
use support::{CASES, Log, Rng, base_seed, case_seed, plant_deletion, plant_ignore, seed_input};

const KRATE: &str = "fchem-synthetic";
const FILE: &str = "tests/arms.rs";

fn tol() -> ToleranceFile {
    ToleranceFile::committed().expect("committed tolerances")
}

/// Gates with a declared kind and a committed tolerance entry, usable as synthetic gates.
fn usable_gates(tol: &ToleranceFile) -> Vec<GateId> {
    GateId::ALL
        .iter()
        .copied()
        .filter(|g| g.declared_kind().is_some() && tol.get(&TolKey::gate(*g)).is_some())
        .collect()
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// What a synthetic arm does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Planted {
    Caught,
    Escaped,
    Ignored,
    Missing,
    NotApplicable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Honest {
    Passes,
    Fails,
    Ignored,
    Missing,
    NotApplicable,
}

/// A synthetic world: source text, capture text and in-process verdicts for crate `fchem-synthetic`.
#[derive(Default)]
struct World {
    source: String,
    capture: Vec<String>,
    verdicts: BTreeMap<FixtureRef, AuditVerdict>,
}

impl World {
    fn test_fn(&mut self, name: &str, ignored: bool) {
        self.source.push_str(if ignored {
            "#[test]\n#[ignore]\n"
        } else {
            "#[test]\n"
        });
        self.source.push_str(&format!("fn {name}() {{}}\n\n"));
    }

    fn planted(&mut self, f: FixtureRef, how: Planted) {
        match how {
            Planted::Caught => {
                self.test_fn(f.test, false);
                self.capture.push(format!("test {} ... ok", f.test));
            }
            Planted::Escaped => {
                self.test_fn(f.test, false);
                self.capture.push(format!("test {} ... FAILED", f.test));
            }
            Planted::Ignored => {
                self.test_fn(f.test, true);
                self.capture.push(format!("test {} ... ignored", f.test));
            }
            Planted::Missing => {}
            Planted::NotApplicable => {
                self.test_fn(f.test, false);
                self.verdicts.insert(
                    f,
                    AuditVerdict::NotApplicable {
                        reason: "synthetic",
                    },
                );
            }
        }
    }

    fn honest(&mut self, f: FixtureRef, how: Honest) {
        match how {
            Honest::Passes => {
                self.test_fn(f.test, false);
                self.capture.push(format!("test {} ... ok", f.test));
            }
            Honest::Fails => {
                self.test_fn(f.test, false);
                self.capture.push(format!("test {} ... FAILED", f.test));
            }
            Honest::Ignored => {
                self.test_fn(f.test, true);
                self.capture
                    .push(format!("test {} ... ignored, flaky", f.test));
            }
            Honest::Missing => {}
            Honest::NotApplicable => {
                self.test_fn(f.test, false);
                self.verdicts.insert(
                    f,
                    AuditVerdict::NotApplicable {
                        reason: "synthetic",
                    },
                );
            }
        }
    }

    fn observer(&self) -> Observer {
        let mut text = String::from(
            "     Running unittests src/lib.rs (target/debug/deps/fchem_synthetic-00ff)\n\nrunning 0 tests\n\n\
             test result: ok. 0 passed; 0 failed\n\n     Running tests/arms.rs (target/debug/deps/arms-00aa)\n\n",
        );
        text.push_str(&format!("running {} tests\n", self.capture.len()));
        for l in &self.capture {
            text.push_str(l);
            text.push('\n');
        }
        let mut obs = Observer {
            capture: Some(Capture::parse(&text)),
            verdicts: self.verdicts.clone(),
            ..Observer::default()
        };
        obs.sources
            .insert((KRATE.into(), FILE.into()), self.source.clone());
        obs
    }
}

fn synthetic_pair(
    gate: GateId,
    arm: &'static str,
    planted: FixtureRef,
    honest: FixtureRef,
) -> LivenessPair {
    LivenessPair {
        gate,
        arm,
        planted: PlantedArm::Defect {
            id: PlantedDefectId::PD_57,
            test: planted,
        },
        honest,
        tol: TolKey::gate(gate),
    }
}

#[test]
fn the_six_synthetic_cases_give_live_red_red_red_red_and_not_a_pass() {
    let tol = tol();
    let gates = usable_gates(&tol);
    let rule = LivenessRule::from_tolerances(&tol).expect("CGR-06 rule");
    let cases: [(&str, Planted, Honest, Option<RedReason>); 6] = [
        ("live", Planted::Caught, Honest::Passes, None),
        (
            "planted-passes",
            Planted::Escaped,
            Honest::Passes,
            Some(RedReason::PlantedPassed),
        ),
        (
            "planted-ignored",
            Planted::Ignored,
            Honest::Passes,
            Some(RedReason::PlantedIgnored),
        ),
        (
            "planted-missing",
            Planted::Missing,
            Honest::Passes,
            Some(RedReason::PlantedMissing),
        ),
        (
            "honest-fails",
            Planted::Caught,
            Honest::Fails,
            Some(RedReason::HonestFailed),
        ),
        (
            "honest-not-applicable",
            Planted::Caught,
            Honest::NotApplicable,
            Some(RedReason::HonestNotApplicable),
        ),
    ];
    let mut world = World::default();
    let mut pairs = Vec::new();
    for (i, (name, planted, honest, _)) in cases.iter().enumerate() {
        let p = FixtureRef::new(KRATE, FILE, leak(format!("case_{i}_planted")));
        let h = FixtureRef::new(KRATE, FILE, leak(format!("case_{i}_honest")));
        world.planted(p, *planted);
        world.honest(h, *honest);
        pairs.push(synthetic_pair(gates[i], name, p, h));
    }
    let registry = Registry::new(pairs, &tol).expect("synthetic registry");
    let eval = Evaluation::run(&registry, &world.observer());
    let states = eval.gate_states();
    let mut log = Log::new("bd058_04_six_cases.jsonl");
    for (i, (name, _, _, red)) in cases.iter().enumerate() {
        let gate = gates[i];
        let expected = red.map_or(PairState::Live, |r| PairState::Red(vec![r]));
        assert_eq!(states[&gate], expected, "stage liveness/{gate}/{name}");
        let arm = eval.arms.iter().find(|a| a.pair.gate == gate).expect("arm");
        let verdict = rule.audit(&StateView::Arms(ArmPair {
            planted: arm.planted,
            honest: arm.honest,
        }));
        assert_eq!(
            verdict.is_pass(),
            red.is_none(),
            "stage liveness/{gate}/{name}: CGR-06 verdict {verdict:?}"
        );
        let row = Row {
            id: (*name).into(),
            battery: [gate].into_iter().collect(),
        };
        let row_state = eval.row_state(&row);
        assert_eq!(
            row_state == RowState::Gated,
            red.is_none(),
            "stage liveness/{gate}/{name}: {row_state:?}"
        );
        log.push(
            LogLine::check("BD-058.04", format!("liveness/{gate}/{name}"), log.started)
                .outcome(if red.is_none() { "PASS" } else { "FAIL" })
                .input("pair", b3(arm.pair.canonical().as_bytes()))
                .extra("state", json_str(&format!("{:?}", states[&gate])))
                .extra("expected", json_str(&format!("{expected:?}")))
                .extra("cgr_06", json_str(verdict.label())),
        );
    }
    log.finish();
}

#[test]
fn risk_18_ignoring_deleting_or_fixing_a_planted_arm_ungates_its_row() {
    let tol = tol();
    let gate = usable_gates(&tol)[0];
    let p = FixtureRef::new(KRATE, FILE, "planted_defect_is_caught");
    let h = FixtureRef::new(KRATE, FILE, "honest_code_passes");
    let registry = Registry::new(vec![synthetic_pair(gate, "a", p, h)], &tol).expect("registry");
    let row = Row {
        id: "row".into(),
        battery: [gate].into_iter().collect(),
    };
    let mut live = World::default();
    live.planted(p, Planted::Caught);
    live.honest(h, Honest::Passes);
    let obs = live.observer();
    assert_eq!(
        Evaluation::run(&registry, &obs).row_state(&row),
        RowState::Gated
    );

    // Ignored: only the source changes; the stale capture still says `ok`.
    let mut ignored = obs.clone();
    let src = ignored.sources[&(KRATE.to_owned(), FILE.to_owned())].clone();
    ignored
        .sources
        .insert((KRATE.into(), FILE.into()), plant_ignore(&src, p.test));
    // Deleted: the function is gone from source.
    let mut deleted = obs.clone();
    deleted
        .sources
        .insert((KRATE.into(), FILE.into()), plant_deletion(&src, p.test));
    // Fixed: the defect no longer exists, so the planted test's "gate catches it" assertion fails.
    let mut fixed = obs.clone();
    fixed.capture = Some(Capture::parse(
        "     Running unittests src/lib.rs (target/debug/deps/fchem_synthetic-00ff)\nrunning 0 tests\n\
         \x20    Running tests/arms.rs (target/debug/deps/arms-00aa)\nrunning 2 tests\n\
         test planted_defect_is_caught ... FAILED\ntest honest_code_passes ... ok\n",
    ));
    for (form, obs, reason) in [
        ("ignored", ignored, RedReason::PlantedIgnored),
        ("deleted", deleted, RedReason::PlantedMissing),
        ("fixed", fixed, RedReason::PlantedPassed),
    ] {
        let state = Evaluation::run(&registry, &obs).row_state(&row);
        assert_eq!(
            state,
            RowState::Ungated(vec![(gate, PairState::Red(vec![reason]))]),
            "RISK-18 form {form}"
        );
    }

    // The same on fchem-vv's real G-VV-CG1-02 arm, from its committed source.
    let real = Registry::new(entries::registered_pairs(), &tol).expect("committed registry");
    let cg1_02 = include_str!("cg1_02.rs");
    let planted_name = real
        .pairs()
        .iter()
        .find(|p| p.gate == GateId::G_VV_CG1_02)
        .and_then(|p| p.planted.test())
        .expect("CG1-02 planted arm")
        .test;
    let mut obs = Observer::default();
    obs.sources.insert(
        ("fchem-vv".into(), "tests/cg1_02.rs".into()),
        plant_ignore(cg1_02, planted_name),
    );
    let eval = Evaluation::run(&real, &obs);
    let vv_row = Row {
        id: "fchem-vv".into(),
        battery: [GateId::G_VV_CG1_02].into_iter().collect(),
    };
    assert_eq!(
        eval.row_state(&vv_row),
        RowState::Ungated(vec![(
            GateId::G_VV_CG1_02,
            PairState::Red(vec![RedReason::PlantedIgnored])
        )])
    );
}

#[test]
fn inv_vv_01_a_gate_is_live_exactly_when_planted_fails_and_honest_passes() {
    const PLANTED: [Planted; 5] = [
        Planted::Caught,
        Planted::Escaped,
        Planted::Ignored,
        Planted::Missing,
        Planted::NotApplicable,
    ];
    const HONEST: [Honest; 5] = [
        Honest::Passes,
        Honest::Fails,
        Honest::Ignored,
        Honest::Missing,
        Honest::NotApplicable,
    ];
    let tol = tol();
    let usable = usable_gates(&tol);
    let mut log = Log::new("bd058_04_inv_vv_01.jsonl");
    let base = base_seed();
    for i in 0..CASES {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let mut pool = usable.clone();
        rng.shuffle(&mut pool);
        let gate_count = rng.inclusive(1, 16.min(pool.len() as u64)) as usize;
        let mut world = World::default();
        let mut pairs = Vec::new();
        let mut expected_live: BTreeMap<GateId, bool> = BTreeMap::new();
        for (gi, gate) in pool.iter().take(gate_count).enumerate() {
            for ai in 0..rng.inclusive(1, 3) {
                // Bias toward the live outcome so live gates are common.
                let planted = if rng.below(2) == 0 {
                    Planted::Caught
                } else {
                    PLANTED[rng.below(5) as usize]
                };
                let honest = if rng.below(2) == 0 {
                    Honest::Passes
                } else {
                    HONEST[rng.below(5) as usize]
                };
                let p = FixtureRef::new(KRATE, FILE, leak(format!("g{gi}_a{ai}_planted")));
                let h = FixtureRef::new(KRATE, FILE, leak(format!("g{gi}_a{ai}_honest")));
                world.planted(p, planted);
                world.honest(h, honest);
                pairs.push(synthetic_pair(*gate, leak(format!("a{ai}")), p, h));
                let arm_live = planted == Planted::Caught && honest == Honest::Passes;
                *expected_live.entry(*gate).or_insert(true) &= arm_live;
            }
        }
        let registry = Registry::new(pairs, &tol).expect("synthetic registry");
        let eval = Evaluation::run(&registry, &world.observer());
        let states = eval.gate_states();
        for (gate, live) in &expected_live {
            let observed = &states[gate];
            assert_eq!(
                observed.is_live(),
                *live,
                "stage liveness/property/{i}: seed {seed} gate {gate} expected live={live} observed {observed:?}"
            );
            assert_eq!(
                matches!(observed, PairState::Red(_)),
                !live,
                "stage liveness/property/{i}: seed {seed} gate {gate}: every non-live outcome here is red"
            );
        }
        let battery: BTreeSet<GateId> = expected_live
            .keys()
            .copied()
            .filter(|_| rng.below(2) == 0)
            .collect();
        let all_live = battery.iter().all(|g| expected_live[g]);
        let row = eval.row_state(&Row {
            id: "row".into(),
            battery: battery.clone(),
        });
        assert_eq!(
            row == RowState::Gated,
            all_live,
            "stage liveness/property/{i}: seed {seed} row {row:?}"
        );
        log.push(
            LogLine::check("BD-058.04", format!("liveness/property/{i}"), log.started)
                .input("seed", seed_input(seed))
                .extra("gates", gate_count.to_string())
                .extra(
                    "live",
                    expected_live.values().filter(|l| **l).count().to_string(),
                )
                .extra("row_gated", (row == RowState::Gated).to_string()),
        );
    }
    log.finish();
}

#[test]
fn a_desk_check_is_pending_never_pass() {
    let tol = tol();
    let registry = Registry::new(entries::registered_pairs(), &tol).expect("committed registry");
    let rule = LivenessRule::from_tolerances(&tol).expect("rule");
    // Source scan only, from this workspace: every arm present, nothing run.
    let observer = Observer {
        source_root: Some(concat!(env!("CARGO_MANIFEST_DIR"), "/..").into()),
        ..Observer::default()
    };
    let eval = Evaluation::run(&registry, &observer);
    for a in &eval.arms {
        assert_eq!(
            a.state,
            PairState::Pending,
            "{}/{}",
            a.pair.gate,
            a.pair.arm
        );
        assert_eq!(a.state.outcome(), "PENDING");
        assert!(matches!(
            rule.audit(&StateView::Arms(ArmPair {
                planted: a.planted,
                honest: a.honest
            })),
            AuditVerdict::NotApplicable { .. }
        ));
    }
    assert!(!eval.all_live());
    // A crate the capture never ran is not-run, not missing.
    let mut obs = observer;
    obs.capture = Some(Capture::parse(
        "     Running unittests src/lib.rs (target/debug/deps/fchem_other-0abc)\nrunning 0 tests\n",
    ));
    assert!(
        Evaluation::run(&registry, &obs)
            .arms
            .iter()
            .all(|a| a.state == PairState::Pending)
    );
}

#[test]
fn the_capture_reader_attributes_sections_and_merges_outcomes() {
    let text = "   Compiling fchem-claim v0.1.0\n\
        \x20    Running unittests src/lib.rs (target/debug/deps/fchem_claim-c561)\n\n\
        running 3 tests\n\
        test claim::properties::slow has been running for over 60 seconds\n\
        test claim::tests::a ... ok\n\
        test claim::properties::slow ... ok\n\
        test claim::tests::parked ... ignored, needs a lab\n\n\
        test result: ok. 2 passed; 0 failed; 1 ignored\n\n\
        \x20    Running tests/g_clm_02.rs (target/debug/deps/g_clm_02-77)\n\n\
        running 2 tests\n\
        test boundary_list ... ok\n\
        test should_panic_arm - should panic ... ok\n\n\
        \x20    Running tests/cut.rs (target/debug/deps/cut-88)\n\n\
        running 2 tests\n\
        test only_one ... FAILED\n\n\
        \x20  Doc-tests fchem_claim\n\nrunning 0 tests\n";
    let cap = Capture::parse(text);
    let claim = |file: &'static str, test: &'static str| FixtureRef::new("fchem-claim", file, test);
    assert_eq!(
        cap.outcome(&claim("src/claim/mod.rs", "claim::tests::a")),
        Some(TestOutcome::Passed)
    );
    assert_eq!(
        cap.outcome(&claim("src/claim/properties.rs", "claim::properties::slow")),
        Some(TestOutcome::Passed)
    );
    assert_eq!(
        cap.outcome(&claim("src/claim/mod.rs", "claim::tests::parked")),
        Some(TestOutcome::Ignored)
    );
    assert_eq!(
        cap.outcome(&claim("tests/g_clm_02.rs", "boundary_list")),
        Some(TestOutcome::Passed)
    );
    assert_eq!(
        cap.outcome(&claim("tests/g_clm_02.rs", "should_panic_arm")),
        Some(TestOutcome::Passed)
    );
    assert_eq!(
        cap.outcome(&claim("tests/g_clm_02.rs", "gone")),
        Some(TestOutcome::Missing)
    );
    assert_eq!(
        cap.outcome(&claim("tests/other.rs", "x")),
        Some(TestOutcome::Missing)
    );
    assert_eq!(
        cap.outcome(&FixtureRef::new("fchem-admit", "tests/x.rs", "x")),
        None
    );
    let incomplete: Vec<_> = cap
        .sections()
        .iter()
        .filter(|s| !s.complete())
        .map(|s| &s.binary)
        .collect();
    assert_eq!(
        incomplete,
        vec![&Binary::Integration {
            lib: "fchem_claim".into(),
            name: "cut".into()
        }]
    );
    // FAILED beats ok for a test seen in two merged captures (two invocations).
    let mut twice = Capture::parse(text);
    twice.merge(Capture::parse(
        "     Running unittests src/lib.rs (target/debug/deps/fchem_claim-c561)\nrunning 1 test\ntest claim::tests::a ... FAILED\n",
    ));
    assert_eq!(
        twice.outcome(&claim("src/claim/mod.rs", "claim::tests::a")),
        Some(TestOutcome::Failed)
    );
    // Two invocations concatenated into one text put a test section after the doctests: unpaired, not merged.
    let concatenated = format!(
        "{text}\n     Running unittests src/lib.rs (target/debug/deps/fchem_claim-c561)\nrunning 1 test\ntest claim::tests::a ... FAILED\n"
    );
    assert!(Capture::parse(&concatenated).is_unpaired());
    // A relay that separates the streams (every header first) pairs the same way.
    let (headers, rest): (Vec<&str>, Vec<&str>) = text.lines().partition(|l| {
        let t = l.trim_start();
        t.starts_with("Running ") || t.starts_with("Doc-tests ")
    });
    let separated = format!("{}\n{}\n", headers.join("\n"), rest.join("\n"));
    let sep = Capture::parse(&separated);
    assert!(!sep.is_unpaired());
    assert_eq!(
        sep.outcomes().collect::<Vec<_>>(),
        cap.outcomes().collect::<Vec<_>>()
    );
    // A lost header leaves the capture unpaired: it covers nothing, so every arm is not run (fail closed).
    let lost = text.replacen(
        "     Running tests/cut.rs (target/debug/deps/cut-88)",
        "",
        1,
    );
    let lost = Capture::parse(&lost);
    assert!(lost.is_unpaired());
    assert_eq!(
        lost.outcome(&claim("src/claim/mod.rs", "claim::tests::a")),
        None
    );
    // An integration section before any lib section cannot be attributed: fail closed.
    let orphan = Capture::parse(
        "     Running tests/x.rs (target/debug/deps/x-11)\nrunning 1 test\ntest t ... ok\n",
    );
    assert_eq!(orphan.orphan_sections(), 1);
    // Edition 2024 doctests: one `Doc-tests` header owns a merged and a standalone section, attributed by path.
    let doc2 = format!(
        "{}\nrunning 1 test\ntest crates/fchem-claim/src/claim/mod.rs - claim (line 13) - compile fail ... ok\n\n\
         running 2 tests\ntest crates/fchem-claim/src/origin.rs - origin (line 10) ... ok\n\
         test crates/fchem-claim/src/lib.rs - (line 4) ... ok\n",
        text.trim_end()
            .strip_suffix("running 0 tests")
            .expect("the base capture ends with an empty doctest section")
    );
    let two = Capture::parse(&doc2);
    assert!(!two.is_unpaired());
    assert_eq!(two.orphan_sections(), 0);
    assert_eq!(
        two.outcome(&claim("tests/g_clm_02.rs", "boundary_list")),
        Some(TestOutcome::Passed)
    );
    let doc_sections = two
        .sections()
        .iter()
        .filter(|s| s.binary == Binary::Doc("fchem_claim".into()))
        .count();
    assert_eq!(doc_sections, 2);
    // A third doctest section for one header is unpaired (more than two per `Doc-tests` header).
    let doc3 =
        format!("{doc2}\nrunning 1 test\ntest crates/fchem-claim/src/x.rs - x (line 1) ... ok\n");
    assert!(Capture::parse(&doc3).is_unpaired());
    // A doctest section naming a crate with no `Doc-tests` header is an orphan, not an attribution.
    let stray = doc2.replace(
        "crates/fchem-claim/src/origin.rs",
        "crates/fchem-admit/src/origin.rs",
    );
    let stray = Capture::parse(&stray.replace(
        "crates/fchem-claim/src/lib.rs",
        "crates/fchem-admit/src/lib.rs",
    ));
    assert!(!stray.is_unpaired());
    assert_eq!(stray.orphan_sections(), 1);
    // A lost `Running` header shifts a test section into the doctest slots: the shapes disagree, so unpaired.
    let shifted = doc2.replacen(
        "     Running tests/cut.rs (target/debug/deps/cut-88)",
        "",
        1,
    );
    let shifted = Capture::parse(&shifted.replacen(
        "running 1 test\ntest crates/fchem-claim/src/claim/mod.rs - claim (line 13) - compile fail ... ok\n",
        "",
        1,
    ));
    assert!(shifted.is_unpaired());
    assert_eq!(
        shifted.outcome(&claim("src/claim/mod.rs", "claim::tests::a")),
        None
    );
}

#[test]
fn the_source_scan_and_log_conventions_fail_closed() {
    let src = "#[test]\nfn a() {}\n#[test]\n#[cfg_attr(not(feature = \"x\"), ignore)]\nfn b() {}\n";
    assert_eq!(scan_test_fn(src, "a"), SourceState::Present);
    assert_eq!(scan_test_fn(src, "b"), SourceState::Ignored);
    assert_eq!(scan_test_fn(src, "c"), SourceState::Missing);
    assert_eq!(rev_or_sentinel(None), "unrecorded");
    assert_eq!(rev_or_sentinel(Some("HEAD")), "unrecorded");
    assert_eq!(rev_or_sentinel(Some("A".repeat(40).as_str())), "unrecorded");
    assert_eq!(
        rev_or_sentinel(Some("a".repeat(40).as_str())),
        "a".repeat(40)
    );
    let started = std::time::Instant::now();
    let ok = LogLine::check("BD-058.04", "liveness/x", started).input("x", b3(b"x"));
    assert!(ok.render().is_ok());
    for bad in [
        LogLine::check("BD-58.x", "liveness/x", started).input("x", b3(b"x")),
        LogLine::check("bd-058", "liveness/x", started).input("x", b3(b"x")),
        LogLine::check("BD-058.04", "", started).input("x", b3(b"x")),
        LogLine::check("BD-058.04", "liveness/x", started),
        LogLine::check("BD-058.04", "liveness/x", started).input("x", "b3:XYZ".into()),
        LogLine::check("BD-058.04", "liveness/x", started)
            .input("x", b3(b"x"))
            .outcome("GREEN"),
    ] {
        assert!(bad.render().is_err(), "accepted {:?}", bad.stage);
    }
}
