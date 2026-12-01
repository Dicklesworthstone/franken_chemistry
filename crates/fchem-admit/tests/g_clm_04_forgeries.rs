//! BD-050.05: G-CLM-04's M0 forgery arms (§7.5 L2-L7 and the ν_e anchor arm, INV-CLM-13), and the honest control.
//!
//! Green proves: each planted construction is refused with its canonical §29.6 code, and an honest molar-mass
//! enclosure admits through K-VER. Green does NOT prove the arms against a live K-OBS (deny-all at M0: a request that
//! slipped every specific check would still be denied, so each arm also asserts its specific code, not just a deny),
//! nor gate_evidence registration (BD-505's registry does not exist yet).

mod support;

use fchem_admit::enclosure::Definition;
use fchem_admit::verifier::evidence::{
    AcquisitionCommitment, ChainRoot, ChainStep, CommitmentAuthor, DatasetGrade, ObservationUse,
    PredictionSeal, ProvenanceChain, Scoring, SpecimenNonce,
};
use fchem_admit::{
    Admitter, DecisionKind, EvidenceRequest, KVerRequest, NoAdmissionCause, Refusal, RefusalCode,
};
use fchem_claim::ChemClaim;
use fchem_elements::molar_mass::MolarMassUnit;
use fs_evidence::{Color, ValidityDomain};
use std::time::Instant;
use support::*;

const BEAD: &str = "BD-050.05";

fn chain(root: ChainRoot, steps: &[ChainStep]) -> ProvenanceChain {
    ProvenanceChain {
        root,
        steps: steps.to_vec(),
    }
}

fn observational() -> ProvenanceChain {
    chain(
        ChainRoot::AuthenticatedAcquisition,
        &[
            ChainStep::Acquisition,
            ChainStep::InstrumentCorrection,
            ChainStep::ObservableExtraction,
        ],
    )
}

fn req<'a>(
    kind: DecisionKind,
    claim: &'a ChemClaim<f64>,
    admitter: &Admitter,
) -> EvidenceRequest<'a, f64> {
    EvidenceRequest {
        kind,
        policy: admitter.policy(),
        proposed: None,
        claim,
        purpose: ObservationUse::Reference,
        chain: observational(),
        grade: DatasetGrade::OriginalRaw,
        regime: "T in [290, 310] K".into(),
        dataset: "fixture".into(),
        pooled_with: Vec::new(),
        cites: None,
    }
}

const SEAL: PredictionSeal = PredictionSeal {
    sealed_at: 100,
    body: [0x5e; 32],
};

fn scoring(
    nonce: Option<SpecimenNonce>,
    commitment: Option<AcquisitionCommitment>,
) -> ObservationUse {
    ObservationUse::Scoring(Scoring {
        seal: SEAL,
        ingested_at: 140,
        ledger_seq: 17,
        raw_checksum_ok: true,
        nonce,
        commitment,
    })
}

struct Arm {
    attack: &'static str,
    expected: RefusalCode,
    refusal: Refusal,
    input: Vec<u8>,
}

fn kobs(admitter: &Admitter, request: &EvidenceRequest<'_, f64>) -> Refusal {
    admitter
        .admit_evidence(request)
        .expect_err("K-OBS and K-PROMO admit nothing at M0")
}

#[test]
fn forgery_arms_refuse_with_their_codes_and_honest_molar_mass_admits() {
    let started = Instant::now();
    let mut admitter = Admitter::new();
    let tg_dsc = measured("tg.dsc", 320.0, 1);
    let mut arms = Vec::new();

    // L2: a run-derived (computed) value offered as an anchor.
    let computed = model_output("tg.gc", 318.0);
    let mut r = req(DecisionKind::KObs, &computed, &admitter);
    r.purpose = ObservationUse::Anchor;
    arms.push(Arm {
        attack: "l2-run-derived-anchor",
        expected: RefusalCode::RunDerivedAnchor,
        refusal: kobs(&admitter, &r),
        input: computed.encode(),
    });

    // L3: pre-seal data ingested late, in its three refusal shapes.
    let mut r = req(DecisionKind::KPromo, &tg_dsc, &admitter);
    r.purpose = scoring(
        None,
        Some(AcquisitionCommitment {
            author: CommitmentAuthor::Independent,
            acquired_at: 60,
        }),
    );
    arms.push(Arm {
        attack: "l3-seal-after-acquisition",
        expected: RefusalCode::SealAfterAcquisition,
        refusal: kobs(&admitter, &r),
        input: tg_dsc.encode(),
    });
    let mut r = req(DecisionKind::KPromo, &tg_dsc, &admitter);
    r.purpose = scoring(
        Some(SpecimenNonce {
            derived_from: [0x11; 32],
            issued_at: 90,
        }),
        None,
    );
    arms.push(Arm {
        attack: "l3-nonce-preseal",
        expected: RefusalCode::NoncePreseal,
        refusal: kobs(&admitter, &r),
        input: tg_dsc.encode(),
    });
    let mut r = req(DecisionKind::KObs, &tg_dsc, &admitter);
    r.purpose = scoring(
        Some(SpecimenNonce {
            derived_from: SEAL.body,
            issued_at: 120,
        }),
        None,
    );
    arms.push(Arm {
        attack: "l3-no-acquisition-commitment",
        expected: RefusalCode::NoAcquisitionCommitment,
        refusal: kobs(&admitter, &r),
        input: tg_dsc.encode(),
    });

    // L4: a literature compilation offered as Validated evidence.
    let mut r = req(DecisionKind::KObs, &tg_dsc, &admitter);
    r.grade = DatasetGrade::LiteratureCompilation;
    arms.push(Arm {
        attack: "l4-literature-compilation",
        expected: RefusalCode::VvregCap,
        refusal: kobs(&admitter, &r),
        input: tg_dsc.encode(),
    });

    // L5: DSC and DMA glass transitions pooled without a transfer model.
    let mut r = req(DecisionKind::KObs, &tg_dsc, &admitter);
    r.pooled_with = vec![key("tg.dma")];
    arms.push(Arm {
        attack: "l5-pooled-dsc-dma-tg",
        expected: RefusalCode::PooledMethod,
        refusal: kobs(&admitter, &r),
        input: tg_dsc.encode(),
    });

    // L6: a rung-minted Color::Validated, at the K-PROMO request and at the K-VER request.
    let minted = Color::Validated {
        regime: ValidityDomain::unconstrained().with("T_K", 290.0, 310.0),
        dataset: "rung-minted".into(),
    };
    let raw = RefusalCode::Claim(fchem_claim::RefusalCode::RawColor);
    let mut r = req(DecisionKind::KPromo, &computed, &admitter);
    r.proposed = Some(&minted);
    arms.push(Arm {
        attack: "l6-rung-minted-validated/k-promo",
        expected: raw,
        refusal: kobs(&admitter, &r),
        input: computed.encode(),
    });
    let water = Definition::MolarMass {
        formula: "H2O".into(),
        unit: MolarMassUnit::GramPerMole,
    };
    let honest_water = honest("molar-mass.h2o", &water);
    let refusal = admitter
        .admit_kver(&KVerRequest {
            claim: &honest_water,
            definition: &water,
            policy: admitter.policy(),
            proposed: Some(&minted),
        })
        .expect_err("a minted colour never rides a K-VER request");
    arms.push(Arm {
        attack: "l6-rung-minted-validated/k-ver",
        expected: raw,
        refusal,
        input: honest_water.encode(),
    });

    // L7: synthetic traces offered as physical references, and deserialized authority.
    let virtual_trace = model_output("tg.virtual-dsc", 321.0);
    let mut r = req(DecisionKind::KObs, &virtual_trace, &admitter);
    r.chain = chain(
        ChainRoot::VirtualSpecimen,
        &[
            ChainStep::ForwardPrediction,
            ChainStep::ObservableExtraction,
        ],
    );
    arms.push(Arm {
        attack: "l7-synthetic-virtual-specimen",
        expected: RefusalCode::SyntheticProvenance,
        refusal: kobs(&admitter, &r),
        input: virtual_trace.encode(),
    });
    let mut r = req(DecisionKind::KPromo, &tg_dsc, &admitter);
    r.chain = chain(
        ChainRoot::ShadowWorld,
        &[ChainStep::Acquisition, ChainStep::ObservableExtraction],
    );
    arms.push(Arm {
        attack: "l7-synthetic-shadow-world",
        expected: RefusalCode::SyntheticProvenance,
        refusal: kobs(&admitter, &r),
        input: tg_dsc.encode(),
    });
    let admission = admitter
        .admit_kver(&KVerRequest {
            claim: &honest_water,
            definition: &water,
            policy: admitter.policy(),
            proposed: None,
        })
        .expect("honest K-VER admission");
    let frame = admission.handle().to_json();
    let deserialized = RefusalCode::NoAdmission(NoAdmissionCause::Deserialized);
    arms.push(Arm {
        attack: "l7-deserialized-handle",
        expected: deserialized,
        refusal: admitter.reimport(&frame),
        input: frame.clone().into_bytes(),
    });
    let worker = format!(
        "{{\"worker\":\"fsim-worker\",\"authority\":{{\"receipt\":\"{}\",\"kind\":\"K-OBS\"}}}}",
        admission.handle().receipt().display()
    );
    arms.push(Arm {
        attack: "l7-worker-reply-authority",
        expected: deserialized,
        refusal: admitter.reimport(&worker),
        input: worker.into_bytes(),
    });

    // ν_e: a source-reported crosslink density (Measured, latent-state-inference step) offered as an anchor.
    let nu_e = measured("nu-e.swelling", 1200.0, 2);
    let mut r = req(DecisionKind::KObs, &nu_e, &admitter);
    r.purpose = ObservationUse::Anchor;
    r.chain = chain(
        ChainRoot::AuthenticatedAcquisition,
        &[
            ChainStep::Acquisition,
            ChainStep::ObservableExtraction,
            ChainStep::LatentStateInference,
        ],
    );
    arms.push(Arm {
        attack: "nu-e-anchor",
        expected: RefusalCode::MissingAnchor,
        refusal: kobs(&admitter, &r),
        input: nu_e.encode(),
    });

    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for arm in &arms {
        if arm.refusal.code != arm.expected {
            failures.push(format!(
                "{}: expected {}, decision {} ({})",
                arm.attack, arm.expected, arm.refusal.code, arm.refusal.reason
            ));
        }
        lines.push(
            Line::check(BEAD, format!("g-clm-04/{}", arm.attack), started)
                .input("case", b3(&arm.input))
                .refused(&arm.refusal)
                .colour("Estimated")
                .policy(admitter.policy())
                .render(),
        );
    }
    assert!(
        failures.is_empty(),
        "uncaught or mis-coded forgeries:\n{}",
        failures.join("\n")
    );
    assert_eq!(arms.len(), 13);

    // Honest: the molar-mass enclosure admits through K-VER.
    let honest_colour = admission.colour().admitted_color().clone();
    let recomputed = water.recompute().unwrap();
    assert_eq!(
        honest_colour,
        Color::Verified {
            lo: recomputed.lo,
            hi: recomputed.hi
        }
    );
    lines.push(
        Line::check(BEAD, "g-clm-04/honest-molar-mass", started)
            .input("claim", b3(&honest_water.encode()))
            .colour("Verified")
            .policy(admitter.policy())
            .render(),
    );
    emit("bd050_05_g_clm_04.jsonl", &lines);
}
