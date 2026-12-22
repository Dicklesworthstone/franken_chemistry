//! BD-451.07: G-CLM-71 stochastic winner's-curse OC envelope over 400 sealed frames of `10^5`
//! candidates (`PD-121`, both directions live, CGR-06, CGR-80, **ADR-072**):
//! - Unit: Gaussian law reproduces per-unit top-37 success rate ~0.725 within 3 SE; deterministic
//!   count oracle accepts 5 and rejects 6 of 400 frames; exact binomial `P[X <= 5 | 400, 0.0041004]`
//!   recomputes to `0.99335`.
//! - Honest arm: 400 sealed independent frames of `10^5` candidates have `<= 5` frames reaching `>= 34/37`.
//! - Planted arm (`PD-121`, as-if-unselected mutant): blows past `<= 5 of 400` (~400/400 frames).
//! - Companion `fchem-vv/tests/g_clm_71_oc_driver.rs` drives these exact evaluators through
//!   `BD-505`'s `OcEnvelopeDriver::run_cutoff_envelope`.
//! - `CONTRACT.md` §48.2 conformance readback.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::permission::selection_fixtures::{
    count_oracle_accepts, exact_binomial_le, winners_curse_as_if_unselected_mutant_successes,
    winners_curse_frame_successes,
};
use std::path::Path;
use std::time::Instant;
use support::{CheckLine, b3};

const SEED_BD_451_07: u64 = 0xBD45_1007_2026_1220;
const SEALED_FRAMES: u64 = 400;
const MAX_ALLOWED_FRAMES: u32 = 5;
const CONFIRM_THRESHOLD: u32 = 34;

#[test]
fn g_clm_71_envelope_unit_count_oracle_exact_099335_and_gaussian_0725_law() {
    let started = Instant::now();

    // 1. Deterministic count oracle for the registered `<= 5 of 400` envelope: 5 passes, 6 fails.
    assert!(count_oracle_accepts(0, MAX_ALLOWED_FRAMES));
    assert!(count_oracle_accepts(5, MAX_ALLOWED_FRAMES));
    assert!(!count_oracle_accepts(6, MAX_ALLOWED_FRAMES));
    assert!(!count_oracle_accepts(400, MAX_ALLOWED_FRAMES));

    // 2. Exact binomial acceptance probability: P[Bin(400, 0.0041004) <= 5] = 0.99335 (§6.9 G-CLM-71).
    let p_accept = exact_binomial_le(400, 5, 0.004_100_4);
    assert!(
        (p_accept - 0.99335_f64).abs() < 1e-4,
        "exact P[Bin(400, 0.0041004) <= 5] = {p_accept:.6}, expected 0.99335"
    );

    // 3. Per-unit success rate among top 37 of 10^5 under the Gaussian law matches 0.725 within 3 SE
    // (100 independent frames = 3,700 top-37 picks; SE ~= sqrt(0.725*0.275/3700) = 0.00734; 3 SE = 0.022).
    let sample_frames = 100u64;
    let total_succ: u32 = (0..sample_frames)
        .map(|f| winners_curse_frame_successes(SEED_BD_451_07 ^ 0x1111, f))
        .sum();
    let total_picks = (sample_frames * 37) as f64;
    let emp_rate = f64::from(total_succ) / total_picks;
    let se = (0.725_f64 * 0.275_f64 / total_picks).sqrt();
    assert!(
        (emp_rate - 0.725_f64).abs() <= 3.0 * se,
        "empirical top-37 success rate {emp_rate:.4} outside 3 SE ({:.4}) of 0.725",
        3.0 * se
    );

    // 4. Seeded fixture liveness: fixed frames reproduce bit-for-bit; mutant fails on them.
    let s0_a = winners_curse_frame_successes(SEED_BD_451_07, 0);
    let s0_b = winners_curse_frame_successes(SEED_BD_451_07, 0);
    assert_eq!(s0_a, s0_b, "seeded frame must reproduce bit-for-bit");
    let mut_s0 = winners_curse_as_if_unselected_mutant_successes(SEED_BD_451_07, 0);
    assert!(
        mut_s0 >= CONFIRM_THRESHOLD,
        "as-if-unselected mutant on fixed frame 0 should falsely clear >= 34/37, got {mut_s0}/37"
    );

    let line = CheckLine {
        bead: "BD-451.07",
        stage: "envelope-unit-oracle-and-law".to_owned(),
        inputs: vec![("seed".to_owned(), format!("seed:{SEED_BD_451_07}"))],
        outcome: "PASS",
        refusal: None,
        extra: vec![
            ("p_accept_400_5".to_owned(), format!("{p_accept:.6}")),
            ("emp_top37_rate".to_owned(), format!("{emp_rate:.5}")),
        ],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.07\""));
}

#[test]
fn g_clm_71_envelope_honest_400_sealed_frames_passes() {
    let started = Instant::now();
    let mut exceed_frames = 0u32;
    let mut per_frame_digest_buf = String::new();

    for frame_idx in 0..SEALED_FRAMES {
        let succ = winners_curse_frame_successes(SEED_BD_451_07, frame_idx);
        if succ >= CONFIRM_THRESHOLD {
            exceed_frames += 1;
        }
        per_frame_digest_buf.push_str(&format!("{frame_idx}:{succ}\n"));
    }

    assert!(
        count_oracle_accepts(exceed_frames, MAX_ALLOWED_FRAMES),
        "honest 400-frame winner's-curse envelope FAILED: seed={SEED_BD_451_07:#x} \
         exceed_frames={exceed_frames}/{SEALED_FRAMES} > max_allowed={MAX_ALLOWED_FRAMES}"
    );

    let line = CheckLine {
        bead: "BD-451.07",
        stage: "winners-curse-400-frames-honest".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_07}")),
            ("per_frame_counts".to_owned(), b3(per_frame_digest_buf.as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![
            ("frames".to_owned(), SEALED_FRAMES.to_string()),
            ("exceed_frames".to_owned(), exceed_frames.to_string()),
            ("max_allowed".to_owned(), MAX_ALLOWED_FRAMES.to_string()),
        ],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.07\""));
}

#[test]
fn g_clm_71_envelope_planted_pd121_as_if_unselected_mutant_fails() {
    let started = Instant::now();
    let mut mutant_exceed_frames = 0u32;
    let mut per_frame_digest_buf = String::new();

    for frame_idx in 0..SEALED_FRAMES {
        let succ = winners_curse_as_if_unselected_mutant_successes(SEED_BD_451_07, frame_idx);
        if succ >= CONFIRM_THRESHOLD {
            mutant_exceed_frames += 1;
        }
        per_frame_digest_buf.push_str(&format!("{frame_idx}:{succ}\n"));
    }

    assert!(
        !count_oracle_accepts(mutant_exceed_frames, MAX_ALLOWED_FRAMES),
        "planted defect not detected (CGR-06): PD-121 as-if-unselected mutant passed the <= 5/400 \
         envelope with exceed_frames={mutant_exceed_frames}/{SEALED_FRAMES} at seed={SEED_BD_451_07:#x}"
    );
    // Sanity: mutant should blow past 5/400 overwhelmingly (P >= 34/37 per frame > 0.9999).
    assert!(
        mutant_exceed_frames >= 390,
        "expected as-if-unselected mutant to exceed on nearly all 400 frames, got {mutant_exceed_frames}/400"
    );

    let line = CheckLine {
        bead: "BD-451.07",
        stage: "winners-curse-400-frames-planted-mutant".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_07}")),
            ("per_frame_counts".to_owned(), b3(per_frame_digest_buf.as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![
            ("frames".to_owned(), SEALED_FRAMES.to_string()),
            ("mutant_exceed_frames".to_owned(), mutant_exceed_frames.to_string()),
            ("max_allowed".to_owned(), MAX_ALLOWED_FRAMES.to_string()),
        ],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.07\""));
}

#[test]
fn g_clm_71_envelope_contract_conformance_readback() {
    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read crates/fchem-claim/CONTRACT.md");
    for needle in [
        "| G-CLM-71 winner's curse envelope |",
        "PD-121",
        "tests/g_clm_71_envelope.rs::g_clm_71_envelope_planted_pd121_as_if_unselected_mutant_fails",
        "tests/g_clm_71_envelope.rs::g_clm_71_envelope_honest_400_sealed_frames_passes",
    ] {
        assert!(
            contract.contains(needle),
            "CONTRACT.md missing G-CLM-71 winner's-curse envelope entry `{needle}`"
        );
    }
}
