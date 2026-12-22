//! BD-451.07 / BD-505.04 integration: drives `fchem-claim`'s 400-frame winner's-curse Gaussian
//! evaluator (`10^5` candidates per frame, top 37 selected) and its planted `PD-121`
//! as-if-unselected mutant directly through `BD-505`'s `OcEnvelopeDriver::run_cutoff_envelope`
//! (`StochasticOperatingCharacteristic` gate `G-CLM-71`; §6.9, §48.2, CGR-06, CGR-80, ADR-072).

#![forbid(unsafe_code)]

use std::time::Instant;

use fchem_claim::permission::selection_fixtures::{
    winners_curse_as_if_unselected_mutant_successes, winners_curse_frame_successes,
};
use fchem_vv::gauntlet::binomial::{CountOracle, ExactProb, exact_le_tail};
use fchem_vv::gauntlet::oc_envelope::{
    EnvelopeRunContext, OcEnvelopeDriver, OcError, OcSpec, SealedSeeds,
};
use fchem_vv::harness::log::{LogLine, b3, git_rev, json_f64};

const G_CLM_71_WINNERS_CURSE_OC_TOML: &str = r#"
schema = "franken-chemistry-oc-record-v1"
gate = "G-CLM-71"
arm = "winners-curse-400-frames"
seeds = 400
accept_max_honest_failures = 5
null_rate = 0.0041004
max_false_rejection = 0.01
false_rejection = 0.00665
power = 0.99
alternative = "fchem-claim:pd121-as-if-unselected-mutant"
alternative_rate = 0.99
min_detection = 0.99
detection = 0.999999
diagnostics = ["ess:400-independent-sealed-frames", "autocorrelation:independent-blake3-counter-streams", "equilibration:frozen-selection-policy-before-draw"]
equilibration = "selection policy frozen before frame draws"
start_states = ["frozen-gaussian-law-1e5-candidates"]
unsupported = ["unregistered-adaptive-post-selection-peeking"]
dependence = "400 independent sealed frames of 10^5 candidates; counter-seeded BLAKE3 streams."
multiplicity = "Exact binomial OC envelope: honest passes iff <= 5 of 400 frames reach >= 34/37."
scaling_test_mode = "not_applicable"
"#;

#[test]
fn bd_451_07_g_clm_71_winners_curse_400_frames_judged_by_bd_505_oc_driver() {
    let started = Instant::now();

    // 1. Parse and validate CGR-80 registration (all 7 stochastic parameters, exact binomial bounds).
    let spec = OcSpec::parse(G_CLM_71_WINNERS_CURSE_OC_TOML)
        .expect("parse G-CLM-71 400-frame winner's-curse OC spec");
    spec.validate(None)
        .expect("G-CLM-71 400-frame OC spec must pass BD-505.03 validation");

    // 2. Confirm PD-185b ("every honest run passes") is refused at registration.
    let mut pd185b = spec.clone();
    pd185b.every_honest_run_must_pass = true;
    assert!(
        matches!(
            pd185b.validate(None),
            Err(OcError::Pd185bEveryHonestRunPasses { .. })
        ),
        "PD-185b every-honest-run-passes must be refused at registration"
    );

    // 3. Exact binomial acceptance probability and deterministic count oracle (5 passes, 6 fails).
    let p_null = ExactProb::parse("0.0041004").unwrap();
    let p_accept = exact_le_tail(400, p_null, 5).to_f64();
    assert!(
        (p_accept - 0.99335).abs() < 1e-4,
        "exact P[Bin(400, 0.0041004) <= 5] = {p_accept:.6}, expected 0.99335"
    );
    assert!(CountOracle::accept_honest_failures(5, 5));
    assert!(!CountOracle::accept_honest_failures(6, 5));

    // 4. Derive 400 sealed independent seeds per arm and execute through BD-505's OcEnvelopeDriver.
    let seed_root = b"fchem-bd-451-07-g-clm-71-winners-curse-400x1e5-v1";
    let honest_seeds = SealedSeeds::derive(seed_root, "honest-winners-curse", 400);
    let planted_seeds = SealedSeeds::derive(seed_root, "planted-pd121-as-if-unselected", 400);
    let rev = git_rev();
    let rev_for_receipt = if rev.len() == 40 {
        rev.as_str()
    } else {
        "0000000000000000000000000000000000000000"
    };
    let ctx = EnvelopeRunContext {
        spec: &spec,
        revision: rev_for_receipt,
        oc_record_path: "registries/oc/g_clm_71.toml",
        oc_record_bytes: G_CLM_71_WINNERS_CURSE_OC_TOML.as_bytes(),
    };

    // Frame passes (no false confirmation) iff top-37 success count < 34; exceedance (>= 34/37)
    // is counted as an envelope failure/exceedance. Honest passes iff <= 5 of 400 reach >= 34/37.
    let (mut receipt, h_outcomes, p_outcomes) = OcEnvelopeDriver::run_cutoff_envelope(
        ctx,
        &honest_seeds,
        |s| winners_curse_frame_successes(s, 0) < 34,
        &planted_seeds,
        |s| winners_curse_as_if_unselected_mutant_successes(s, 0) < 34,
    )
    .expect("BD-505 OcEnvelopeDriver executes 400-frame winner's-curse envelope");

    assert_eq!(h_outcomes.len(), 400);
    assert_eq!(p_outcomes.len(), 400);
    assert!(
        receipt.honest_accepted,
        "G-CLM-71 honest 400-frame winner's-curse arm FAILED: exceed_frames={} > cutoff={}",
        receipt.honest_failures, receipt.accept_max_honest_failures
    );
    assert!(
        receipt.planted_detected,
        "planted defect not detected (CGR-06): PD-121 as-if-unselected mutant passed <= 5/400 \
         envelope with exceed_frames={}/400",
        receipt.planted_failures
    );
    assert!(receipt.overall_accepted);
    assert!(
        receipt.planted_failures >= 390,
        "expected as-if-unselected mutant to exceed on nearly all 400 frames, got {}/400",
        receipt.planted_failures
    );

    let mut per_frame_buf = String::new();
    for o in &h_outcomes {
        per_frame_buf.push_str(&format!("h:{}:{}:{}\n", o.index, o.seed, o.passed));
    }
    for o in &p_outcomes {
        per_frame_buf.push_str(&format!("p:{}:{}:{}\n", o.index, o.seed, o.passed));
    }
    let per_frame_b3 = b3(per_frame_buf.as_bytes());
    receipt.per_seed_log_blake3 = Some(per_frame_b3.clone());
    let receipt_json = receipt.render_json();
    let receipt_b3 = b3(receipt_json.as_bytes());

    let line = LogLine::check("BD-451.07", "g-clm-71/winners-curse-400/oc-driver", started)
        .input("seed_root", receipt.seed_root_digest.clone())
        .input("per_frame_log", per_frame_b3)
        .input("envelope_receipt", receipt_b3)
        .outcome("PASS")
        .extra("honest_exceed_frames", receipt.honest_failures.to_string())
        .extra("cutoff", receipt.accept_max_honest_failures.to_string())
        .extra("honest_accepted", receipt.honest_accepted.to_string())
        .extra("planted_exceed_frames", receipt.planted_failures.to_string())
        .extra("planted_detected", receipt.planted_detected.to_string())
        .extra("exact_p_honest_accept", json_f64(p_accept))
        .render()
        .expect("valid §56.0 envelope verdict line");
    assert!(line.contains("\"bead\":\"BD-451.07\""));
}
