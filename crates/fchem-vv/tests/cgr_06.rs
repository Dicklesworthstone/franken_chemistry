//! BD-058.07: G-VV-CGR-06, gate liveness, both ways (§48.10; PD-57; INV-VV-01).
//!
//! The harness gates itself on fchem-vv's real G-VV-CG1-02 arm. Honest: the planted PD-04 claim fails CG1-02, the
//! honest claim passes, so the arm is live and its row gated. Planted, PD-57's two forms: (1) the planted test is
//! `#[ignore]`d in its source, and (2) the gate passes the defect it is declared to catch (a defective CG1-02 that
//! judges only the whole-ladder fit, as the naive fs-mms gate does); each turns the gate red and the row `ungated`.
//! A gate shown to pass a defect it is declared to catch is KILL-VV-02 (Sev-0): every row holding it stays ungated until
//! a planted defect reproducing the escape fails it.
//!
//! Green does NOT prove any sibling crate's arm is live; that is a capture-driven `fchem-liveness` run.

mod support;

use fchem_vv::fixtures::{PD04_T_LOCAL_ORDERS, pd04_global_fit_claim, pd04_t_ladder};
use fchem_vv::gauntlet::asymptotic::{AsymptoticRangeRule, CG1_02_KEY};
use fchem_vv::gauntlet::tolerances::ToleranceFile;
use fchem_vv::gauntlet::{AuditVerdict, ChemAudit, FixtureRef, GateId, StateView, exceeds};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::harness::{
    ArmPair, Evaluation, LivenessRule, Observer, PairReport, PairState, RedReason, Row, RowState,
    evidence_label,
};
use fchem_vv::planted::{Registry, entries};
use support::{Log, plant_ignore};

const CG1_02_SRC: &str = include_str!("cg1_02.rs");
const CG1_02_FILE: (&str, &str) = ("fchem-vv", "tests/cg1_02.rs");

/// A defective CG1-02 (PD-57's second form): it judges the whole-ladder least-squares fit against the theoretical
/// order, so PD-04's 1.81 passes.
struct GlobalFitOnly {
    bound: f64,
    theoretical: f64,
}

impl ChemAudit for GlobalFitOnly {
    fn audit(&self, s: &StateView) -> AuditVerdict {
        let StateView::OrderClaim(claim) = s else {
            return AuditVerdict::NotApplicable {
                reason: "order claims only",
            };
        };
        let deviation = (claim.ladder.global_fit() - self.theoretical).abs();
        if exceeds(deviation, self.bound) {
            AuditVerdict::Fail {
                gate: GateId::G_VV_CG1_02,
                residual: deviation,
                bound: self.bound,
            }
        } else {
            AuditVerdict::Pass
        }
    }
}

struct Fixture {
    registry: Registry,
    rule: LivenessRule,
    planted: FixtureRef,
    honest: FixtureRef,
    tol: ToleranceFile,
}

fn fixture() -> Fixture {
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let registry = Registry::new(entries::registered_pairs(), &tol).expect("committed registry");
    let pair = *registry
        .pairs()
        .iter()
        .find(|p| p.gate == GateId::G_VV_CG1_02)
        .expect("the CG1-02 pair");
    Fixture {
        rule: LivenessRule::from_tolerances(&tol).expect("CGR-06 rule"),
        planted: pair.planted.test().expect("CG1-02 has a planted test"),
        honest: pair.honest,
        registry,
        tol,
    }
}

/// Observe the CG1-02 arm with `gate`'s verdicts on PD-04's planted and honest claims and the given source text.
fn observe(f: &Fixture, gate: &dyn ChemAudit, source: String) -> (PairReport, PairState, RowState) {
    let real = AsymptoticRangeRule::from_tolerances(&f.tol).expect("rule");
    let honest_claim = real
        .honest_claim(&pd04_t_ladder())
        .expect("PD-04 qualifies");
    let mut obs = Observer::default();
    obs.sources
        .insert((CG1_02_FILE.0.into(), CG1_02_FILE.1.into()), source);
    obs.verdicts.insert(
        f.planted,
        gate.audit(&StateView::OrderClaim(pd04_global_fit_claim())),
    );
    obs.verdicts
        .insert(f.honest, gate.audit(&StateView::OrderClaim(honest_claim)));
    let eval = Evaluation::run(&f.registry, &obs);
    let arm = eval
        .arms
        .iter()
        .find(|a| a.pair.gate == GateId::G_VV_CG1_02)
        .cloned()
        .expect("the CG1-02 arm");
    let gate_state = eval.gate_states()[&GateId::G_VV_CG1_02].clone();
    let row = eval.row_state(&Row {
        id: "fchem-vv".into(),
        battery: [GateId::G_VV_CG1_02].into_iter().collect(),
    });
    (arm, gate_state, row)
}

fn record(stage: &str, f: &Fixture, arm: &PairReport, verdict: AuditVerdict, row: &RowState) {
    let mut log = Log::new(match stage {
        "cgr-06/honest-live-gate" => "bd058_07_honest.jsonl",
        "cgr-06/planted-pd57-ignored" => "bd058_07_planted_ignored.jsonl",
        _ => "bd058_07_planted_passing.jsonl",
    });
    let outcome = if verdict.is_pass() { "PASS" } else { "FAIL" };
    log.push(
        LogLine::check("BD-058.07", stage, log.started)
            .outcome(outcome)
            .input("registry", format!("b3:{}", f.registry.content_digest()))
            .input("source", b3(CG1_02_SRC.as_bytes()))
            .extra("planted_evidence", json_str(&evidence_label(&arm.planted)))
            .extra("honest_evidence", json_str(&evidence_label(&arm.honest)))
            .extra("cgr_06", json_str(verdict.label()))
            .extra(
                "row",
                json_str(if *row == RowState::Gated {
                    "gated"
                } else {
                    "ungated"
                }),
            ),
    );
    log.finish();
}

#[test]
fn cgr_06_honest_live_gate_stays_live() {
    let f = fixture();
    let real = AsymptoticRangeRule::from_tolerances(&f.tol).expect("rule");
    let (arm, gate, row) = observe(&f, &real, CG1_02_SRC.to_owned());
    assert_eq!(
        arm.state,
        PairState::Live,
        "planted {:?} honest {:?}",
        arm.planted,
        arm.honest
    );
    assert_eq!(gate, PairState::Live);
    assert_eq!(row, RowState::Gated);
    let verdict = f.rule.audit(&StateView::Arms(ArmPair {
        planted: arm.planted,
        honest: arm.honest,
    }));
    assert_eq!(verdict, AuditVerdict::Pass);
    record("cgr-06/honest-live-gate", &f, &arm, verdict, &row);
}

#[test]
fn cgr_06_planted_pd57_ignored_planted_test_turns_the_gate_red() {
    let f = fixture();
    let real = AsymptoticRangeRule::from_tolerances(&f.tol).expect("rule");
    let (arm, gate, row) = observe(&f, &real, plant_ignore(CG1_02_SRC, f.planted.fn_name()));
    assert_eq!(gate, PairState::Red(vec![RedReason::PlantedIgnored]));
    assert_eq!(
        row,
        RowState::Ungated(vec![(
            GateId::G_VV_CG1_02,
            PairState::Red(vec![RedReason::PlantedIgnored])
        )])
    );
    let verdict = f.rule.audit(&StateView::Arms(ArmPair {
        planted: arm.planted,
        honest: arm.honest,
    }));
    assert!(
        matches!(
            verdict,
            AuditVerdict::Fail {
                gate: GateId::G_VV_CGR_06,
                ..
            }
        ),
        "{verdict:?}"
    );
    record("cgr-06/planted-pd57-ignored", &f, &arm, verdict, &row);
}

#[test]
fn cgr_06_planted_pd57_passing_planted_arm_turns_the_gate_red() {
    let f = fixture();
    let bound = f.tol.get(&CG1_02_KEY).expect("CG1-02").bound();
    let defective = GlobalFitOnly {
        bound,
        theoretical: PD04_T_LOCAL_ORDERS[PD04_T_LOCAL_ORDERS.len() - 1],
    };
    let (arm, gate, row) = observe(&f, &defective, CG1_02_SRC.to_owned());
    assert_eq!(
        gate,
        PairState::Red(vec![RedReason::PlantedPassed]),
        "the defective gate passed PD-04 (KILL-VV-02)"
    );
    assert!(matches!(row, RowState::Ungated(_)));
    let verdict = f.rule.audit(&StateView::Arms(ArmPair {
        planted: arm.planted,
        honest: arm.honest,
    }));
    let AuditVerdict::Fail {
        gate,
        residual,
        bound,
    } = verdict
    else {
        panic!("expected CGR-06 to fail the arm, got {verdict:?}");
    };
    assert_eq!(gate, GateId::G_VV_CGR_06);
    assert!(exceeds(residual, bound));
    record("cgr-06/planted-pd57-passing", &f, &arm, verdict, &row);
}

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-VV-CGR-06's null run over 1,024 seeded respellings of its two honest inputs, the CG1-02 arm's source
/// text and the committed tolerance file.
/// - Source: top-level items move, blank and comment lines go between them, and a comment line sometimes sits between
///   `#[test]` and its function. Rust item order is not meaning, and the harness's scan blanks comments and walks the
///   attributes above a function.
/// - Tolerances: tables move (the reader keys each by gate and arm, and the parser refuses a repeated header), keys
///   move and are quoted, padding, comments and `\uXXXX` escapes change, floats keep their decimal value under a new
///   spelling, and an integer `bound` may be written as a float (`number_field` reads both as the same `f64`).
///
/// A false alarm is a tolerance file that does not read back equal, or a CG1-02 arm state, arm evidence, gate state,
/// row state or CGR-06 verdict that differs from the committed inputs'. The planted checks depend on format: one pinned
/// to the source and tolerance bytes, and a positional one that reads the source's functions and the file's tables in
/// text order. Both must alarm on the same variants.
#[test]
fn fw60_02b_cgr_06_null_variants_over_respelled_source_and_tolerances() {
    use fchem_vv::gauntlet::tolerances::COMMITTED_TOML;
    use fchem_vv::gauntlet::toml;
    const VARIANTS: u64 = 1_024;
    let seed = support::master_seed(600_241);
    let base = fixture();
    let judge = |src: String, tol_text: &str| -> Result<_, String> {
        let tol = ToleranceFile::parse(tol_text).map_err(|e| format!("tolerances: {e}"))?;
        if tol != base.tol {
            return Err("the tolerance file read back unequal".into());
        }
        let registry =
            Registry::new(entries::registered_pairs(), &tol).map_err(|e| format!("{e:?}"))?;
        let pair = *registry
            .pairs()
            .iter()
            .find(|p| p.gate == GateId::G_VV_CG1_02)
            .ok_or("no CG1-02 pair")?;
        let f = Fixture {
            rule: LivenessRule::from_tolerances(&tol)?,
            planted: pair.planted.test().ok_or("no planted test")?,
            honest: pair.honest,
            registry,
            tol,
        };
        let real = AsymptoticRangeRule::from_tolerances(&f.tol).map_err(|e| format!("{e:?}"))?;
        let (arm, gate, row) = observe(&f, &real, src);
        let verdict = f.rule.audit(&StateView::Arms(ArmPair {
            planted: arm.planted,
            honest: arm.honest,
        }));
        Ok((arm.state, arm.planted, arm.honest, gate, row, verdict))
    };
    let want = judge(CG1_02_SRC.to_owned(), COMMITTED_TOML).expect("the committed inputs");
    assert_eq!(want.0, PairState::Live);
    assert_eq!(want.5, AuditVerdict::Pass);
    let doc = toml::parse(COMMITTED_TOML).expect("the committed tolerance file parses");
    let opts = nulls::TomlOpts {
        tables: nulls::Tables::Free,
        int_as_float: &[
            "bound",
            "error_enclosure",
            "honest_residual",
            "planted_residual",
            "detection_floor",
        ],
    };
    let tables = |text: &str| {
        toml::parse(text).map(|d| d.tables.into_iter().map(|t| t.path).collect::<Vec<_>>())
    };
    let (fns0, tables0) = (nulls::rust_fn_order(CG1_02_SRC), tables(COMMITTED_TOML));
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_text, mut planted_order) = (0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = support::Rng::new(support::case_seed(seed, i));
        let src = nulls::rust_variant(CG1_02_SRC, &mut rng);
        let tol_text = nulls::toml_variant(&doc, &mut rng, &opts);
        variants += 1;
        let got = judge(src.clone(), &tol_text);
        if got.as_ref() != Ok(&want) {
            false_alarms += 1;
            if first.len() < 3 {
                first.push(format!(
                    "case {i}: {got:?}\n--- tolerances\n{tol_text}\n--- source\n{src}"
                ));
            }
        }
        planted_text += usize::from(src != CG1_02_SRC || tol_text != COMMITTED_TOML);
        planted_order +=
            usize::from(nulls::rust_fn_order(&src) != fns0 || tables(&tol_text) != tables0);
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CGR-06\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted_text},\
         \"planted_order_alarms\":{planted_order}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_text > 0 && planted_order > 0,
        "a planted check raised no alarm"
    );
}
