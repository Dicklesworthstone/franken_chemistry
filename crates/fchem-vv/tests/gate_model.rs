//! BD-058.01: the gate data model (`GateId`, `PlantedDefectId`, `GateKind`, `AuditVerdict`, `ChemAudit`).
//!
//! Green proves: the generated registers are closed and complete; the register parser refuses unknown, malformed,
//! duplicate and kind-less (stochastic without an OC record) declarations; a gate with no declared kind cannot
//! register; the verdict fold passes only an all-`Pass` list and `NotApplicable` never passes; the library source
//! exposes nothing without the `gauntlet` feature. It does NOT prove the register's 264 ids match a future edit of
//! the plan (the register is a checked-in transcription), nor that a release binary is free of gauntlet symbols beyond
//! what the feature gate and the no-feature `compile_fail` doctest show.

mod support;

use fchem_vv::fixtures::pd04_global_fit_claim;
use fchem_vv::gauntlet::asymptotic::AsymptoticRangeRule;
use fchem_vv::gauntlet::register::{parse_gate_register, parse_pd_register};
use fchem_vv::gauntlet::tolerances::ToleranceFile;
use fchem_vv::gauntlet::{
    AuditVerdict, ChemAudit, FixtureRef, GateId, GateKind, PlantedDefectId, Prob,
    SamplerDiagnostic, SlowObservable, StateView, fold_verdicts,
};
use fchem_vv::harness::libtest::TestOutcome;
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::harness::{ArmEvidence, ArmPair, LivenessRule};
use fchem_vv::planted::{Registry, entries};
use support::{CASES, Log, Rng, base_seed, case_seed, seed_input};

const GATES_TXT: &str = include_str!("../registers/gates.txt");
const PDS_TXT: &str = include_str!("../registers/planted_defects.txt");

fn draw_verdict(rng: &mut Rng) -> AuditVerdict {
    match rng.below(3) {
        0 => AuditVerdict::Pass,
        1 => AuditVerdict::Fail {
            gate: GateId::ALL[rng.below(GateId::ALL.len() as u64) as usize],
            residual: rng.unit_range(1.0, 2.0),
            bound: 0.0,
        },
        _ => AuditVerdict::NotApplicable {
            reason: "synthetic not-applicable",
        },
    }
}

#[test]
fn verdict_fold_passes_only_when_every_element_passes() {
    let mut log = Log::new("bd058_01_fold.jsonl");
    let base = base_seed();
    for i in 0..CASES {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let len = rng.inclusive(1, 32) as usize;
        let list: Vec<AuditVerdict> = (0..len).map(|_| draw_verdict(&mut rng)).collect();
        let folded = fold_verdicts(list.iter().copied());
        let all_pass = list.iter().all(AuditVerdict::is_pass);
        let expected = if all_pass {
            AuditVerdict::Pass
        } else if let Some(f) = list.iter().find(|v| matches!(v, AuditVerdict::Fail { .. })) {
            *f
        } else {
            list.iter()
                .copied()
                .find(|v| matches!(v, AuditVerdict::NotApplicable { .. }))
                .unwrap_or(AuditVerdict::Pass)
        };
        assert_eq!(
            folded,
            expected,
            "stage gate-model/fold/{i}: seed {seed} (len {len}) expected {} observed {}",
            expected.label(),
            folded.label()
        );
        assert_eq!(
            folded.is_pass(),
            all_pass,
            "stage gate-model/fold/{i}: seed {seed}"
        );
        log.push(
            LogLine::check("BD-058.01", format!("gate-model/fold/{i}"), log.started)
                .input("seed", seed_input(seed))
                .extra("len", len.to_string())
                .extra("folded", json_str(folded.label()))
                .extra("all_pass", all_pass.to_string()),
        );
    }
    log.finish();
}

#[test]
fn not_applicable_is_never_a_pass_in_any_fold() {
    let na = AuditVerdict::NotApplicable { reason: "x" };
    assert_eq!(
        fold_verdicts([]),
        AuditVerdict::NotApplicable {
            reason: "no verdict to fold"
        }
    );
    assert!(!fold_verdicts([na]).is_pass());
    assert!(!fold_verdicts([AuditVerdict::Pass, na, AuditVerdict::Pass]).is_pass());
    assert!(!na.is_pass());
    // On either arm of a liveness pair, NotApplicable is not the expected outcome.
    let honest_na = ArmPair {
        planted: ArmEvidence::Test(TestOutcome::Passed),
        honest: ArmEvidence::Verdict(na),
    };
    let planted_na = ArmPair {
        planted: ArmEvidence::Verdict(na),
        honest: ArmEvidence::Test(TestOutcome::Passed),
    };
    assert!(!honest_na.state().is_live());
    assert!(!planted_na.state().is_live());
}

#[test]
fn unknown_or_malformed_gate_ids_fail_generation() {
    let committed = parse_gate_register(GATES_TXT).expect("the committed register parses");
    assert_eq!(committed.len(), GateId::ALL.len());
    assert_eq!(
        parse_pd_register(PDS_TXT).expect("PD register").len(),
        PlantedDefectId::ALL.len()
    );
    let refused = [
        ("G-VV-cg1-02\n", "lower-case id"),
        ("G-VV-CG1-0x\n", "non-digit serial"),
        ("GVV-CG1-02\n", "no G- prefix"),
        ("G-VV-CG1-02\n", "missing GateKind (INV-VV-80)"),
        ("G-VV-CG1-02 DeterministicInvariant\nG-VV-CG1-02 DeterministicInvariant\n", "duplicate"),
        ("G-VV-CG1-02 Convergent\n", "unknown kind"),
        (
            "G-VV-CG1-02 StochasticOperatingCharacteristic\n",
            "stochastic without its OC record",
        ),
        (
            "G-VV-CG1-02 StochasticOperatingCharacteristic not_in_oc.toml\n",
            "stochastic OC record outside registries/oc/",
        ),
        (
            "G-VV-CG1-02 DeterministicInvariant extra\n",
            "trailing token",
        ),
        ("# only a comment\n", "empty register"),
    ];
    for (text, why) in refused {
        assert!(
            parse_gate_register(text).is_err(),
            "{why}: `{text}` was accepted"
        );
    }
    for (text, why) in [
        ("PD-4a\n", "non-digit id"),
        ("PD-04\nPD-04\n", "duplicate"),
        ("", "empty"),
    ] {
        assert!(
            parse_pd_register(text).is_err(),
            "{why}: `{text}` was accepted"
        );
    }
    assert!(GateId::parse("G-VV-CG1-99").is_err());
}

#[test]
fn a_gate_without_a_kind_cannot_register() {
    // INV-VV-80 (BD-505.01): every single one of the 264 committed register gates declares a GateKind,
    // and any register line omitting a GateKind fails parse_gate_register fail-closed.
    assert!(
        parse_gate_register("G-VV-CG0-02\n").is_err(),
        "a register gate without a GateKind must be refused (INV-VV-80)"
    );
    for g in GateId::ALL {
        assert!(
            g.declared_kind().is_some(),
            "{g} in committed registers/gates.txt lacks a GateKind (INV-VV-80)"
        );
    }
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let _ = Registry::new(entries::registered_pairs(), &tol).expect("committed registry valid");
    for p in entries::registered_pairs() {
        assert!(
            p.gate.declared_kind().is_some(),
            "{} registered without a kind",
            p.gate
        );
    }
    assert_eq!(
        GateId::G_VV_CG1_02.declared_kind(),
        Some(GateKind::NumericalConvergence)
    );
    assert_eq!(
        GateId::G_VV_CGR_06.declared_kind(),
        Some(GateKind::DeterministicInvariant)
    );
    assert_eq!(
        GateId::G_RUNG_07.declared_kind(),
        Some(GateKind::EmpiricalValidation)
    );
}

#[test]
fn the_stochastic_kind_carries_its_operating_characteristic_fields() {
    assert!(Prob::new(1.5).is_none() && Prob::new(-0.1).is_none() && Prob::new(f64::NAN).is_none());
    let (Some(ff), Some(power)) = (Prob::new(0.05), Prob::new(0.8)) else {
        panic!("probabilities in [0, 1] are admitted");
    };
    let kind = GateKind::StochasticOperatingCharacteristic {
        false_failure: ff,
        power,
        alternative: FixtureRef::new("fchem-vv", "tests/gate_model.rs", "alternative"),
        seeds: 64,
        diagnostics: vec![
            SamplerDiagnostic::EffectiveSampleSize("batch means".into()),
            SamplerDiagnostic::Autocorrelation("integrated".into()),
            SamplerDiagnostic::Equilibration("half-discard".into()),
            SamplerDiagnostic::StartStates("dispersed".into()),
        ],
        unsupported: vec![SlowObservable("a metastable transition".into())],
    };
    assert_eq!(kind.name(), "StochasticOperatingCharacteristic");
    // Registered stochastic gates resolve to StochasticOperatingCharacteristic via their committed registries/oc/*.toml record (BD-505).
    assert!(matches!(
        GateId::G_VV_CGR_80.declared_kind(),
        Some(GateKind::StochasticOperatingCharacteristic { seeds: 500, .. })
    ));
    let soc_count = GateId::ALL
        .iter()
        .filter(|g| {
            matches!(
                g.declared_kind(),
                Some(GateKind::StochasticOperatingCharacteristic { .. })
            )
        })
        .count();
    assert_eq!(soc_count, 11, "11 committed stochastic gates carry registries/oc/*.toml records");
}

#[test]
fn chem_audit_is_one_trait_and_a_foreign_state_is_not_applicable() {
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let gates: Vec<Box<dyn ChemAudit>> = vec![
        Box::new(AsymptoticRangeRule::from_tolerances(&tol).expect("CG1-02 rule")),
        Box::new(LivenessRule::from_tolerances(&tol).expect("CGR-06 rule")),
    ];
    let order = StateView::OrderClaim(pd04_global_fit_claim());
    let arms = StateView::Arms(ArmPair {
        planted: ArmEvidence::Test(TestOutcome::Passed),
        honest: ArmEvidence::Test(TestOutcome::Passed),
    });
    assert!(matches!(
        gates[0].audit(&arms),
        AuditVerdict::NotApplicable { .. }
    ));
    assert!(matches!(
        gates[1].audit(&order),
        AuditVerdict::NotApplicable { .. }
    ));
    assert!(matches!(
        gates[0].audit(&order),
        AuditVerdict::Fail {
            gate: GateId::G_VV_CG1_02,
            ..
        }
    ));
    assert_eq!(gates[1].audit(&arms), AuditVerdict::Pass);
}

#[test]
fn without_the_gauntlet_feature_the_library_exposes_nothing() {
    let lib = include_str!("../src/lib.rs");
    let manifest = include_str!("../Cargo.toml");
    let mut gated = 0;
    let lines: Vec<&str> = lib.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t.starts_with("pub ") || t.starts_with("mod ") || t.starts_with("use ") {
            assert!(
                i > 0 && lines[i - 1].trim() == "#[cfg(feature = \"gauntlet\")]",
                "src/lib.rs line {} is not behind the gauntlet feature: {line}",
                i + 1
            );
            gated += 1;
        }
    }
    assert!(gated >= 4, "every module is gated");
    assert!(
        manifest.contains("default = []"),
        "the gauntlet feature is off by default"
    );
    assert!(
        manifest.contains("required-features = [\"gauntlet\"]"),
        "the bin and tests need the feature"
    );
    let mut log = Log::new("bd058_01_release.jsonl");
    log.push(
        LogLine::check("BD-058.01", "gate-model/release-gate", log.started)
            .input("lib_rs", b3(lib.as_bytes()))
            .input("cargo_toml", b3(manifest.as_bytes()))
            .extra("gated_items", gated.to_string()),
    );
    log.finish();
}
