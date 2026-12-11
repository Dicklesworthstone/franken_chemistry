//! BD-505.01, BD-505.02, BD-505.03, BD-505.04:
//! - GateKind on every register gate (INV-VV-80) and §48.2 declarer rule
//! - Exact binomial acceptance counts, §48.2 & D1P-044 figures, deterministic count oracle, 1,000-case property
//! - Stochastic OC registration (`registries/oc/*.toml`), PD-185b refusal (CGR-06 Registration arm), 1,000-case subset property
//! - OC-envelope driver over sealed counter-based seeds, honest-envelope & monotone properties

#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_vv::gauntlet::binomial::{
    CountOracle, ExactProb, exact_all_pass_prob, exact_ge_tail, exact_le_tail, exact_lower_tail,
    exact_pmf, exact_upper_tail, honest_failure_cutoff, power_detection_cutoff,
};
use fchem_vv::gauntlet::oc_envelope::{
    EnvelopeRunContext, OcEnvelopeDriver, OcError, OcSpec, PassRuleClass, ScalingTestMode,
    SealedSeeds, bernoulli_trial, validate_kind_matches_pass_rule,
    validate_single_declaration_site,
};
use fchem_vv::gauntlet::register::parse_gate_register;
use fchem_vv::gauntlet::tolerances::ToleranceFile;
use fchem_vv::gauntlet::{GateId, GateKind, SamplerDiagnostic, SlowObservable};
use fchem_vv::harness::log::{LogLine, b3, json_f64, json_str};
use support::Rng;

const GATES_TXT: &str = include_str!("../registers/gates.txt");
const CONTRACT_MD: &str = include_str!("../CONTRACT.md");
const CGR80_OC_TOML: &str = include_str!("../../../registries/oc/g_vv_cgr_80.toml");

fn emit_bd505(line: &LogLine) {
    let rendered = line.render().expect("valid §56.0 log line");
    if std::env::var_os("FCHEM_BD505_EMIT_LOGS").is_some() {
        println!("FCHEM_BD505_LOG:{rendered}");
    }
}

fn prob(s: &str) -> ExactProb {
    ExactProb::parse(s).expect("valid exact prob")
}

/// BD-505.01: All four GateKind variants round-trip through the register; all 264 register gates declare
/// exactly one kind; kind-less gates are refused (INV-VV-80); pass-rule contradictions and second
/// declarations outside the register row fail.
#[test]
fn bd_505_01_gate_kind_on_all_264_gates_and_declarer_rule() {
    let started = Instant::now();
    let lines = parse_gate_register(GATES_TXT).expect("committed gates.txt parses");
    assert_eq!(lines.len(), 264, "exact §50.0 gate register count");

    // Every gate in GateId::ALL has exactly one declared GateKind; count per kind.
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for g in GateId::ALL {
        let kind = g
            .declared_kind()
            .unwrap_or_else(|| panic!("INV-VV-80: gate {g} declares no GateKind"));
        *counts.entry(kind.name()).or_insert(0) += 1;
    }
    assert_eq!(counts.values().sum::<usize>(), 264);
    assert!(counts["DeterministicInvariant"] > 0);
    assert!(counts["NumericalConvergence"] > 0);
    assert!(counts["EmpiricalValidation"] > 0);
    assert!(counts["StochasticOperatingCharacteristic"] > 0);

    // Round-trip all four kinds explicitly.
    assert_eq!(
        GateId::G_VV_CG0_01.declared_kind(),
        Some(GateKind::DeterministicInvariant)
    );
    assert_eq!(
        GateId::G_VV_CG1_02.declared_kind(),
        Some(GateKind::NumericalConvergence)
    );
    assert_eq!(
        GateId::G_RUNG_07.declared_kind(),
        Some(GateKind::EmpiricalValidation)
    );
    assert!(matches!(
        GateId::G_VV_CGR_80.declared_kind(),
        Some(GateKind::StochasticOperatingCharacteristic { seeds: 500, .. })
    ));

    // INV-VV-80: register gate without GateKind is refused.
    assert!(
        parse_gate_register("G-VV-CG0-02\n").is_err(),
        "kind-less register gate must fail INV-VV-80"
    );
    assert!(
        parse_gate_register("G-VV-CGR-80 StochasticOperatingCharacteristic\n").is_err(),
        "stochastic gate without OC record path must fail"
    );

    // §48.2 pass-rule table consistency: honest matches pass; planted contradiction fails.
    validate_kind_matches_pass_rule(
        GateId::G_VV_CG0_01,
        GateId::G_VV_CG0_01.declared_kind_tag().expect("kind"),
        PassRuleClass::ExactOrBoundedResidual,
    )
    .expect("exact gate matches DeterministicInvariant");
    validate_kind_matches_pass_rule(
        GateId::G_VV_CG1_02,
        GateId::G_VV_CG1_02.declared_kind_tag().expect("kind"),
        PassRuleClass::AsymptoticRefinementFit,
    )
    .expect("asymptotic gate matches NumericalConvergence");
    validate_kind_matches_pass_rule(
        GateId::G_RUNG_07,
        GateId::G_RUNG_07.declared_kind_tag().expect("kind"),
        PassRuleClass::MeasuredDataValidation,
    )
    .expect("measured validation gate matches EmpiricalValidation");
    validate_kind_matches_pass_rule(
        GateId::G_VV_CGR_80,
        GateId::G_VV_CGR_80.declared_kind_tag().expect("kind"),
        PassRuleClass::StochasticEnvelope,
    )
    .expect("stochastic gate matches StochasticOperatingCharacteristic");

    let planted_contradiction = validate_kind_matches_pass_rule(
        GateId::G_VV_CG0_01,
        "StochasticOperatingCharacteristic",
        PassRuleClass::ExactOrBoundedResidual,
    );
    assert!(
        matches!(
            planted_contradiction,
            Err(OcError::KindContradictsPassRule {
                gate: GateId::G_VV_CG0_01,
                ..
            })
        ),
        "exact gate declared StochasticOperatingCharacteristic must fail: {planted_contradiction:?}"
    );

    // §48.2 single declaration site: a second declaration outside registers/gates.txt fails.
    assert!(validate_single_declaration_site(&lines, &[]).is_ok());
    let dup = validate_single_declaration_site(
        &lines,
        &[(GateId::G_VV_CGR_80, "crates/fchem-vv/tests/redeclared.rs")],
    );
    assert!(
        matches!(
            dup,
            Err(OcError::DuplicateDeclarationSite {
                gate: GateId::G_VV_CGR_80,
                ..
            })
        ),
        "second declaration outside register row must fail: {dup:?}"
    );

    let log = LogLine::check("BD-505.01", "gate-kind/register-264", started)
        .input("gates_txt", b3(GATES_TXT.as_bytes()))
        .extra("total_gates", "264".to_owned())
        .extra(
            "deterministic_invariant",
            counts["DeterministicInvariant"].to_string(),
        )
        .extra(
            "numerical_convergence",
            counts["NumericalConvergence"].to_string(),
        )
        .extra(
            "empirical_validation",
            counts["EmpiricalValidation"].to_string(),
        )
        .extra(
            "stochastic_operating_characteristic",
            counts["StochasticOperatingCharacteristic"].to_string(),
        );
    emit_bd505(&log);
}

/// BD-505.02: Exact binomial cutoffs (11 and 170), exact tails (0.0052 and 0.0095), cutoff direction
/// checks, deterministic count oracle (11/12 and 170/169), all §48.2 and D1P-044 figures, and
/// 1,000-case seeded exact-tail vs brute-force PMF + monotone-cutoff property (§56.0 rule 3).
#[test]
fn bd_505_02_exact_binomial_cutoffs_figures_oracle_and_1000_seeded_property() {
    let started = Instant::now();
    let p01 = prob("0.01");
    let p03 = prob("0.03");
    let p05 = prob("0.05");
    let p10 = prob("0.10");
    let p80 = prob("0.80");
    let p90 = prob("0.90");

    // 1. Cutoffs and cutoff direction checks.
    let c_honest = honest_failure_cutoff(500, p01, p01);
    assert_eq!(c_honest, 11, "honest cutoff for (500, 0.01, 0.01) must be 11");
    let tail_gt_10 = exact_upper_tail(500, p01, 10).to_f64();
    let tail_gt_11 = exact_upper_tail(500, p01, 11).to_f64();
    assert!(
        (tail_gt_10 - 0.0132).abs() < 2e-4 && tail_gt_10 > 0.01,
        "expected P[X>10] ~ 0.0132 > 0.01, got {tail_gt_10:.6}"
    );
    assert!(
        (tail_gt_11 - 0.005208).abs() < 1e-5 && tail_gt_11 <= 0.01,
        "expected P[X>11] = 0.005208, got {tail_gt_11:.6}"
    );

    let c_power = power_detection_cutoff(200, p90, p01);
    assert_eq!(c_power, 170, "power cutoff for (200, 0.90, 0.01) must be 170");
    let tail_lt_171 = exact_lower_tail(200, p90, 171).to_f64();
    let tail_lt_170 = exact_lower_tail(200, p90, 170).to_f64();
    assert!(
        (tail_lt_171 - 0.0163).abs() < 2e-4 && tail_lt_171 > 0.01,
        "expected P[X<171] ~ 0.0163 > 0.01, got {tail_lt_171:.6}"
    );
    assert!(
        (tail_lt_170 - 0.009508).abs() < 1e-5 && tail_lt_170 <= 0.01,
        "expected P[X<170] = 0.009508, got {tail_lt_170:.6}"
    );

    // 2. Deterministic count oracle.
    assert!(CountOracle::accept_honest_failures(11, c_honest));
    assert!(!CountOracle::accept_honest_failures(12, c_honest));
    assert!(CountOracle::accept_planted_detections(170, c_power));
    assert!(!CountOracle::accept_planted_detections(169, c_power));

    // 3. §48.2 figures: 0.366, 4.3e-5, 0.181, 0.043.
    let all_100 = exact_all_pass_prob(100, p01).to_f64();
    let all_1000 = exact_all_pass_prob(1000, p01).to_f64();
    let pass_03 = exact_le_tail(500, p03, 11).to_f64();
    let pass_p80 = exact_ge_tail(200, p80, 170).to_f64();
    assert!(
        (all_100 - 0.366032).abs() < 1e-4,
        "expected 0.366, got {all_100:.6}"
    );
    assert!(
        (all_1000 - 4.317e-5).abs() < 1e-6,
        "expected 4.3e-5, got {all_1000:.6e}"
    );
    assert!(
        (pass_03 - 0.180722).abs() < 1e-3,
        "expected 0.181, got {pass_03:.6}"
    );
    assert!(
        (pass_p80 - 0.043022).abs() < 1e-3,
        "expected 0.043, got {pass_p80:.6}"
    );

    // 4. §48.2 D1P-044 false-positive arm figures: <=18/200 and <=38/500.
    let c_fp200 = honest_failure_cutoff(200, p05, p01);
    assert_eq!(c_fp200, 18, "D1P-044 cutoff for (200, 0.05, 0.01) must be 18");
    let fp200_tail = exact_upper_tail(200, p05, 18).to_f64();
    let fp200_10fpr = exact_le_tail(200, p10, 18).to_f64();
    let fp500_tail = exact_upper_tail(500, p05, 38).to_f64();
    let fp500_10fpr = exact_le_tail(500, p10, 38).to_f64();
    assert!(
        (fp200_tail - 0.005824).abs() < 1e-4,
        "expected 0.0058, got {fp200_tail:.6}"
    );
    assert!(
        (fp200_10fpr - 0.372419).abs() < 1e-3,
        "expected 0.372, got {fp200_10fpr:.6}"
    );
    assert!(
        (fp500_tail - 0.004606).abs() < 1e-4,
        "expected 0.0046, got {fp500_tail:.6}"
    );
    assert!(
        (fp500_10fpr - 0.039340).abs() < 1e-3,
        "expected 0.039, got {fp500_10fpr:.6}"
    );

    emit_bd505(
        &LogLine::check("BD-505.02", "binomial/exact-counts-and-figures", started)
            .input("spec", b3(b"bd-505-02:500/0.01/11;200/0.90/170;d1p044"))
            .extra("cutoff_honest_500_001", c_honest.to_string())
            .extra("tail_gt_11", json_f64(tail_gt_11))
            .extra("cutoff_power_200_090", c_power.to_string())
            .extra("tail_lt_170", json_f64(tail_lt_170))
            .extra("fp200_cutoff", c_fp200.to_string())
            .extra("fp200_tail", json_f64(fp200_tail))
            .extra("fp500_tail", json_f64(fp500_tail)),
    );

    // 5. 1,000-case seeded property (§56.0 rule 3):
    // Generator: draws n in [5, 40], exact rational p1 < p2 in (0, 1) with denominator in [4, 25],
    // threshold c in [0, n], and error bound e in {1/100, 1/20, 1/10}.
    // Verifies exact_upper_tail == brute-force sum of exact_pmf(k) over k > c, exact_le_tail + exact_upper_tail == 1,
    // and both cutoffs are monotone in p.
    const SEED: u64 = 0xBD50_5002_1000_0001;
    const CASES: usize = 1_000;
    let mut rng = Rng::new(SEED);
    for case in 0..CASES {
        let n = rng.inclusive(5, 40) as u32;
        let den = rng.inclusive(4, 25);
        let a = rng.inclusive(1, den - 2);
        let b = rng.inclusive(a + 1, den - 1);
        let p_lo = ExactProb::new(a, den).expect("p_lo");
        let p_hi = ExactProb::new(b, den).expect("p_hi");
        let c = rng.inclusive(0, u64::from(n)) as u32;
        let err = match rng.below(3) {
            0 => prob("0.01"),
            1 => prob("0.05"),
            _ => prob("0.10"),
        };

        let upper = exact_upper_tail(n, p_lo, c);
        let le = exact_le_tail(n, p_lo, c);
        // Brute-force PMF sum for k = c+1..=n.
        let mut brute_num = fchem_vv::gauntlet::binomial::BigUint::zero();
        let mut brute_den = None;
        for k in (c + 1)..=n {
            let pk = exact_pmf(n, p_lo, k);
            brute_num.add_assign(&pk.num);
            brute_den = Some(pk.den);
        }
        let brute_match = if c >= n {
            upper.num.is_zero()
        } else {
            let bd = brute_den.expect("non-empty upper range");
            upper.num.mul(&bd) == brute_num.mul(&upper.den)
        };
        assert!(
            brute_match,
            "seed={SEED:#x} case={case} n={n} p={p_lo} c={c}: exact_upper_tail != brute-force PMF sum"
        );
        let sum_check = upper.num.mul(&le.den).add(&le.num.mul(&upper.den))
            == upper.den.mul(&le.den);
        assert!(
            sum_check,
            "seed={SEED:#x} case={case} n={n} p={p_lo} c={c}: P[X<=c]+P[X>c] != 1"
        );

        let ch_lo = honest_failure_cutoff(n, p_lo, err);
        let ch_hi = honest_failure_cutoff(n, p_hi, err);
        assert!(
            ch_lo <= ch_hi,
            "seed={SEED:#x} case={case} n={n} p_lo={p_lo} p_hi={p_hi} err={err}: honest cutoff not monotone ({ch_lo} > {ch_hi})"
        );
        let cp_lo = power_detection_cutoff(n, p_lo, err);
        let cp_hi = power_detection_cutoff(n, p_hi, err);
        assert!(
            cp_lo <= cp_hi,
            "seed={SEED:#x} case={case} n={n} p_lo={p_lo} p_hi={p_hi} err={err}: power cutoff not monotone ({cp_lo} > {cp_hi})"
        );
    }

    emit_bd505(
        &LogLine::check("BD-505.02", "binomial/property-1000", started)
            .input("seed", format!("seed:{SEED}"))
            .input("cases", b3(b"1000"))
            .extra("case_count", CASES.to_string())
            .extra("seed_hex", json_str(&format!("{SEED:#x}")))
            .extra(
                "generator",
                json_str("SplitMix64 n in [5,40], exact rationals p_lo < p_hi in (0,1) with den in [4,25], c in [0,n], err in {0.01,0.05,0.10}"),
            ),
    );
}

/// BD-505.03: CGR-06 Registration arm (`PD-185b` planted refused; honest OC-envelope registration
/// accepted), all 11 committed `registries/oc/*.toml` records valid, missing dependence/multiplicity
/// and fixed-ratio scaling refused, 1,000-case seeded subset-removal property (§56.0 rule 3), and
/// `CONTRACT.md` Registration conformance-list entry verified.
#[test]
fn bd_505_03_registration_arm_pd185b_planted_refused_and_honest_accepted() {
    let started = Instant::now();
    let tol = ToleranceFile::committed().expect("committed tolerances");

    // 1. Honest registration: G-VV-CGR-80 OC record validates against ToleranceFile.
    let honest = OcSpec::parse(CGR80_OC_TOML).expect("parse g_vv_cgr_80.toml");
    honest
        .validate(Some(&tol))
        .expect("honest G-VV-CGR-80 OC registration must pass");

    // Every committed stochastic register gate's OC record validates cleanly.
    let mut validated_oc = 0usize;
    for g in GateId::ALL {
        if let Some(raw) = g.committed_oc_record_toml() {
            let spec = OcSpec::parse(raw)
                .unwrap_or_else(|e| panic!("committed OC record for {g} failed parse: {e}"));
            spec.validate(None)
                .unwrap_or_else(|e| panic!("committed OC record for {g} failed validation: {e}"));
            validated_oc += 1;
        }
    }
    assert_eq!(validated_oc, 11);

    // 2. Planted PD-185b ("every honest run passes"): MUST be refused at registration.
    let mut pd185b_flag = honest.clone();
    pd185b_flag.seeds = 1_000;
    pd185b_flag.every_honest_run_must_pass = true;
    assert!(
        matches!(
            pd185b_flag.validate(None),
            Err(OcError::Pd185bEveryHonestRunPasses { .. })
        ),
        "PD-185b explicit every_honest_run_must_pass=true must be refused"
    );

    let mut pd185b_zero = honest.clone();
    pd185b_zero.seeds = 1_000;
    pd185b_zero.accept_max_honest_failures = 0;
    assert!(
        matches!(
            pd185b_zero.validate(None),
            Err(OcError::Pd185bEveryHonestRunPasses { .. })
        ),
        "PD-185b accept_max_honest_failures=0 over 1,000 seeds at 0.01 must be refused"
    );

    // 3. Dependence, multiplicity, and fixed-observed-ratio scaling refusals.
    let mut no_dep = honest.clone();
    no_dep.dependence = None;
    assert!(matches!(
        no_dep.validate(None),
        Err(OcError::MissingParameter {
            parameter: "dependence",
            ..
        })
    ));
    let mut no_mult = honest.clone();
    no_mult.multiplicity = None;
    assert!(matches!(
        no_mult.validate(None),
        Err(OcError::MissingParameter {
            parameter: "multiplicity",
            ..
        })
    ));
    let mut fixed_ratio = honest.clone();
    fixed_ratio.scaling_test_mode = ScalingTestMode::FixedObservedRatio;
    assert!(matches!(
        fixed_ratio.validate(None),
        Err(OcError::FixedRatioScalingRefused { .. })
    ));

    // 4. 1,000-case seeded subset-removal property (§56.0 rule 3):
    // Generator: draws random subsets of the 7 required OC parameters (rate, power, alternative,
    // seeds, diagnostics, start_states, unsupported) using SplitMix64 bitmask in 0..128.
    // Registration succeeds iff bitmask == 0 (no required parameter removed).
    const SEED: u64 = 0xBD50_5003_1000_0001;
    const CASES: usize = 1_000;
    let mut rng = Rng::new(SEED);
    for case in 0..CASES {
        let mask = rng.below(128) as u8;
        let mut s = honest.clone();
        if mask & 1 != 0 {
            s.null_rate = ExactProb::new(0, 1).expect("0");
        }
        if mask & 2 != 0 {
            s.power = None;
        }
        if mask & 4 != 0 {
            s.alternative = None;
        }
        if mask & 8 != 0 {
            s.seeds = 1;
        }
        if mask & 16 != 0 {
            s.diagnostics.retain(|d| !matches!(d, SamplerDiagnostic::EffectiveSampleSize(_)));
        }
        if mask & 32 != 0 {
            s.start_states.clear();
        }
        if mask & 64 != 0 {
            s.unsupported.clear();
        }
        let res = s.validate(None);
        if mask == 0 {
            assert!(
                res.is_ok(),
                "seed={SEED:#x} case={case} mask=0: honest registration unexpectedly failed: {res:?}"
            );
        } else {
            assert!(
                res.is_err(),
                "seed={SEED:#x} case={case} mask={mask:#09b}: registration missing parameter(s) unexpectedly passed"
            );
        }
    }

    // 5. Conformance list check (§48.2): G-VV-CGR-80 Registration entry exists naming PD-185b and this test.
    assert!(
        CONTRACT_MD.contains("G-VV-CGR-80 Registration")
            && CONTRACT_MD.contains("PD-185b")
            && CONTRACT_MD.contains("bd_505_03_registration_arm_pd185b_planted_refused_and_honest_accepted"),
        "crates/fchem-vv/CONTRACT.md missing G-VV-CGR-80 Registration conformance entry"
    );

    emit_bd505(
        &LogLine::check("BD-505.03", "oc-registration/pd185b-planted", started)
            .input("oc_record", b3(CGR80_OC_TOML.as_bytes()))
            .outcome("FAIL")
            .extra("variant", json_str("PD-185b-every-honest-run-passes"))
            .extra("validated_oc_records", validated_oc.to_string()),
    );
    emit_bd505(
        &LogLine::check("BD-505.03", "oc-registration/honest-and-property-1000", started)
            .input("oc_record", b3(CGR80_OC_TOML.as_bytes()))
            .input("seed", format!("seed:{SEED}"))
            .input("cases", b3(b"1000"))
            .extra("case_count", CASES.to_string())
            .extra("seed_hex", json_str(&format!("{SEED:#x}")))
            .extra(
                "generator",
                json_str("SplitMix64 7-bit parameter-removal subsets over (rate, power, alternative, seeds, diagnostics, start_states, unsupported)"),
            ),
    );
    // Keep SlowObservable referenced cleanly for type check.
    assert!(!honest.unsupported.is_empty() && matches!(honest.unsupported[0], SlowObservable(_)));

    // Vacuous cutoff accept_max_honest_failures >= seeds must be refused even without alternative_rate.
    let mut vacuous = honest.clone();
    vacuous.accept_max_honest_failures = vacuous.seeds;
    vacuous.alternative_rate = None;
    vacuous.min_detection = None;
    vacuous.detection = None;
    assert!(
        matches!(vacuous.validate(None), Err(OcError::BinomialBoundViolated { .. })),
        "vacuous accept_max_honest_failures == seeds must fail validation"
    );
}

/// BD-505.04: OC-envelope driver unit checks (fixed failure list, seed sealing before arm execution)
/// plus the honest-envelope and monotone properties (§56.0 rule 3).
#[test]
fn bd_505_04_oc_envelope_driver_sealing_honest_envelope_and_monotone_properties() {
    let started = Instant::now();
    let spec = OcSpec::parse(CGR80_OC_TOML).expect("parse g_vv_cgr_80.toml");
    let rev = "0123456789abcdef0123456789abcdef01234567";
    let ctx = EnvelopeRunContext {
        spec: &spec,
        revision: rev,
        oc_record_path: "registries/oc/g_vv_cgr_80.toml",
        oc_record_bytes: CGR80_OC_TOML.as_bytes(),
    };

    // 1. Fixed failure list unit test + seed-sealing immutability (changing arm outcome never changes seeds).
    let h_seeds_a = SealedSeeds::derive(b"bd505-04-unit-root", "honest", 500);
    let p_seeds_a = SealedSeeds::derive(b"bd505-04-unit-root", "planted", 500);
    let mut h_idx = 0_u32;
    let mut p_idx = 0_u32;
    let (rec_pass, h_out_a, _) = OcEnvelopeDriver::run_cutoff_envelope(
        ctx,
        &h_seeds_a,
        |_| {
            let cur = h_idx;
            h_idx += 1;
            cur >= 11 // exactly 11 honest failures -> PASS
        },
        &p_seeds_a,
        |_| {
            let cur = p_idx;
            p_idx += 1;
            cur >= 25 // 25 planted failures > 11 -> detected
        },
    )
    .expect("fixed list 11/25 runs");
    assert!(rec_pass.honest_accepted && rec_pass.planted_detected && rec_pass.overall_accepted);
    assert_eq!(rec_pass.honest_failures, 11);
    assert_eq!(rec_pass.planted_failures, 25);

    // Flip arm outcome (12 failures -> FAIL): sealed seed list must remain bit-identical.
    let h_seeds_b = SealedSeeds::derive(b"bd505-04-unit-root", "honest", 500);
    let mut h_idx2 = 0_u32;
    let (rec_fail, h_out_b, _) = OcEnvelopeDriver::run_cutoff_envelope(
        ctx,
        &h_seeds_b,
        |_| {
            let cur = h_idx2;
            h_idx2 += 1;
            cur >= 12 // 12 honest failures -> FAIL
        },
        &p_seeds_a,
        |_| false,
    )
    .expect("fixed list 12 runs");
    assert!(!rec_fail.honest_accepted && !rec_fail.overall_accepted);
    assert_eq!(h_seeds_a.list_digest, h_seeds_b.list_digest);
    for (a, b) in h_out_a.iter().zip(h_out_b.iter()) {
        assert_eq!(a.seed, b.seed, "seed list mutated when arm outcome changed");
    }

    // 2. Honest-envelope property (§56.0 rule 3):
    // Over R = 2,000 independent sealed seed roots, an honest Bernoulli gate at exactly p = 0.01 over
    // 500 seeds fails the <= 11 cutoff with empirical frequency bounded by the exact binomial gate
    // error envelope around P[X>11] = 0.005208 (<= 0.01).
    // For R = 2,000 and true envelope-fail prob 0.005208, expected failures = 10.42; exact P[K > 20] = 0.0029 <= 0.005,
    // and 20 / 2000 = 0.010 <= 0.01.
    const ENV_SEED: u64 = 0xBD50_5004_2000_0001;
    const REPS: usize = 2_000;
    let p01 = prob("0.01");
    let mut env_rng = Rng::new(ENV_SEED);
    let mut env_failures = 0_u32;
    for rep in 0..REPS {
        let root_val = env_rng.next_u64();
        let mut fails = 0_u32;
        for idx in 0..500_u64 {
            let seed = root_val.wrapping_add(idx.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            if bernoulli_trial(seed, p01) {
                fails += 1;
            }
        }
        if !CountOracle::accept_honest_failures(fails, 11) {
            env_failures += 1;
        }
        let _ = rep;
    }
    let observed_freq = f64::from(env_failures) / (REPS as f64);
    assert!(
        env_failures <= 20,
        "seed={ENV_SEED:#x} reps={REPS}: honest-envelope failure count {env_failures} (freq={observed_freq:.6}) exceeded exact bound 20 (0.01)"
    );

    // 3. Monotone property (§56.0 rule 3):
    // Generator: draws 500 random (n, p_lo < p_hi, cutoff) triples and verifies exact acceptance
    // probability of honest arm (P[X <= c]) is non-increasing in p, and exact acceptance probability
    // of planted detection arm (P[X >= c]) is non-decreasing in p.
    const MONO_SEED: u64 = 0xBD50_5004_0500_0002;
    const MONO_CASES: usize = 500;
    let mut m_rng = Rng::new(MONO_SEED);
    for case in 0..MONO_CASES {
        let n = m_rng.inclusive(10, 60) as u32;
        let den = m_rng.inclusive(5, 30);
        let a = m_rng.inclusive(1, den - 2);
        let b = m_rng.inclusive(a + 1, den - 1);
        let p_lo = ExactProb::new(a, den).expect("p_lo");
        let p_hi = ExactProb::new(b, den).expect("p_hi");
        let c = m_rng.inclusive(0, u64::from(n)) as u32;

        let honest_lo = exact_le_tail(n, p_lo, c);
        let honest_hi = exact_le_tail(n, p_hi, c);
        assert!(
            honest_hi.le_ratio(&honest_lo),
            "seed={MONO_SEED:#x} case={case} n={n} p_lo={p_lo} p_hi={p_hi} c={c}: raising honest failure rate raised acceptance prob"
        );
        let det_lo = exact_ge_tail(n, p_lo, c);
        let det_hi = exact_ge_tail(n, p_hi, c);
        assert!(
            det_lo.le_ratio(&det_hi),
            "seed={MONO_SEED:#x} case={case} n={n} p_lo={p_lo} p_hi={p_hi} c={c}: raising planted detection rate lowered acceptance prob"
        );
    }

    emit_bd505(
        &LogLine::check("BD-505.04", "oc-envelope/honest-and-monotone-properties", started)
            .input("seed_root", h_seeds_a.seed_root_digest.clone())
            .input("seed", format!("seed:{ENV_SEED}"))
            .input("monotone_seed", b3(format!("seed:{MONO_SEED}").as_bytes()))
            .extra("seed_honest_env_hex", json_str(&format!("{ENV_SEED:#x}")))
            .extra("seed_monotone_hex", json_str(&format!("{MONO_SEED:#x}")))
            .extra("honest_env_reps", REPS.to_string())
            .extra("honest_env_failures", env_failures.to_string())
            .extra("observed_freq", json_f64(observed_freq))
            .extra("registered_bound", json_f64(0.01))
            .extra("monotone_cases", MONO_CASES.to_string())
            .extra(
                "generator",
                json_str("SplitMix64 2,000 independent 500-seed roots at p=0.01 + 500 monotone rate pairs n in [10,60]"),
            ),
    );
}
