//! BD-047.06, G-CLM-02 (A-2; RISK-02): a caller-minted `Color::Validated` (or `Verified`) is refused with
//! `FCHEM-CLM-RAW-COLOR` at every cross-pass boundary of the crate, and `Estimated` crosses unchanged.
//!
//! RISK-02 (§52.2, epistemic laundering): its signals are this gate, the CGR-03 lint (BD-023), G-DATA-02 hits, and an
//! `Unstated` uncertainty entering scoring without a downgrade (BD-047.05 maps it to `NoClaim`); its response is one
//! verifier crate, an independent acquisition commitment, deny-all `Validated` and KILL-WEDGE-05 (block release,
//! demote the capability to L1; §51.1). G-CLM-02 red is Sev-0 (BET-12): withdraw affected rows, audit every consumer.
//!
//! The boundary list below is matched against the crate's public operations by a source scan. Every boundary is
//! crossed with every `Color` variant, 128 seeded payloads per pair. The two boundaries only the ingest capability
//! reaches (`IngestCapability::measured_claim`, `IngestCapability::decode_claim`) run in-crate
//! (`claim::tests::g_clm_02_capability_boundaries_refuse_raw_colour`), because the capability has no public issuer.
//!
//! Green does NOT prove: the CGR-03 source lint (`xtask check-color`, BD-023) catches a positive literal outside
//! `fchem-admit` (no such xtask exists yet); that `fs_evidence::AdmittedColor` is unforgeable (its own contract says
//! capability-gated, not cryptographic); or anything about boundaries added by later beads (each reruns this list).

mod support;

use fchem_claim::budget::{
    BudgetUnit, SensitivityRef, SourceContribution, UncertaintyKind, UncertaintySourceId,
};
use fchem_claim::claim::compose::{CompositionStep, FormMap, compose};
use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, ClaimSubject, EstimatedDeclaration, MaturityLevel,
    QuantityKind, SubjectRef,
};
use fchem_claim::form::ClaimForm;
use fchem_claim::origin::ModelSource;
use fchem_claim::refs::{CalibrationSplitRef, CandidateDesignRef, RunReceiptRef, RungId};
use fchem_claim::refusal::RefusalCode;
use fchem_claim::{Refusal, Result};
use fchem_elements::Rational;
use fchem_elements::codec::Encoder;
use fs_evidence::{
    Color, Evidence, IntervalOp, NumericalCertificate, ProvenanceHash, ValidityDomain,
};
use std::time::Instant;
use support::{Bits, RawBytes, Rng};

const PAYLOADS: u64 = 128;
const DECLARATION_DOMAIN: &str = "org.franken-chemistry.estimated-declaration.v1";

/// The crate's public operations that accept bytes, a colour, a declaration or a composition step, as
/// (source file, function, carries a colour). A colour-free decode is listed so the scan can match it.
const BOUNDARIES: [(&str, &str, bool); 20] = [
    ("budget/source.rs", "decode", false),
    ("budget/source.rs", "decode", false),
    ("claim/declaration.rs", "new", true),
    ("claim/declaration.rs", "decode", true),
    ("claim/mod.rs", "computed", true),
    ("claim/mod.rs", "computed_with_sources", true),
    ("claim/mod.rs", "calibrated", true),
    ("claim/mod.rs", "calibrated_with_sources", true),
    ("claim/mod.rs", "decode", true),
    ("claim/mod.rs", "measured_claim", true),
    ("claim/mod.rs", "measured_claim_with_sources", true),
    ("claim/mod.rs", "decode_claim", true),
    ("claim/compose.rs", "compose", true),
    ("origin.rs", "decode", false),
    ("origin.rs", "decode_origin", false),
    ("form.rs", "decode", false),
    // Both take bytes only as a random seed; the shift summary holds distances and counts.
    ("evidence_bridge/shift_ot.rs", "certify_covariate_shift", false),
    ("evidence_bridge/shift_ot.rs", "seeded_unit_projections", false),
    // A refusal and its plan hold text, costs and codes; neither type has a colour field.
    ("refusal/plan.rs", "decode_canonical", false),
    ("refusal/value.rs", "decode_canonical", false),
];

/// Every `pub fn` (not `pub(crate)`) outside `#[cfg(test)]` code whose parameter list takes bytes, a `Color`, an
/// `EstimatedDeclaration` or a `CompositionStep`, as (file relative to `src/`, name).
fn scanned_boundaries() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![root.clone()];
    let mut out = Vec::new();
    while let Some(path) = files.pop() {
        if path.is_dir() {
            for entry in std::fs::read_dir(&path).expect("read src") {
                files.push(entry.expect("dir entry").path());
            }
            continue;
        }
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read source");
        // Production code only: stop at the first inline test module (`#[cfg(test)] mod <name> {`).
        let production = text
            .match_indices("#[cfg(test)]\nmod ")
            .find(|(at, _)| {
                text[*at..]
                    .lines()
                    .nth(1)
                    .is_some_and(|l| l.trim_end().ends_with('{'))
            })
            .map_or(text.as_str(), |(at, _)| &text[..at]);
        let rel = path
            .strip_prefix(&root)
            .expect("under src")
            .to_string_lossy()
            .replace('\\', "/");
        let mut rest = production;
        while let Some(at) = rest.find("pub fn ") {
            let before = &rest[..at];
            let after = &rest[at + "pub fn ".len()..];
            let signature_end = after.find('{').unwrap_or(after.len());
            let signature = &after[..signature_end];
            let name: String = signature
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let crate_private = before.ends_with("pub(crate) ");
            let params = signature.split_once('(').map_or("", |(_, p)| p);
            let params = params.split("->").next().unwrap_or(params);
            let takes = ["&[u8]", "Color", "EstimatedDeclaration", "CompositionStep"]
                .iter()
                .any(|t| params.contains(t));
            if takes && !crate_private {
                out.push((rel.clone(), name));
            }
            rest = after;
        }
    }
    out.sort();
    out
}

/// Green proves: the recorded boundary list equals the scan of public operations that accept bytes, a colour, a
/// declaration or a composition step. Green does NOT prove the scan finds an operation that takes a colour through a
/// type it does not name (a later bead adding one reruns this list).
#[test]
fn boundary_list_matches_the_public_operations() {
    let mut recorded: Vec<(String, String)> = BOUNDARIES
        .iter()
        .map(|(f, n, _)| ((*f).to_owned(), (*n).to_owned()))
        .collect();
    recorded.sort();
    assert_eq!(scanned_boundaries(), recorded);
}

fn subject(rng: &mut Rng) -> ClaimSubject {
    ClaimSubject {
        subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(rng.bytes32())),
        checkpoint: None,
    }
}

fn evidence(rng: &mut Rng) -> Evidence<f64> {
    let lo = rng.below(500) as f64;
    let mut e = Evidence::exact(lo + 1.0, ProvenanceHash(rng.next_u64()));
    e.numerical = match rng.below(3) {
        0 => NumericalCertificate::enclosure(lo, lo + 2.0),
        1 => NumericalCertificate::estimate(lo, lo + 2.0),
        _ => NumericalCertificate::no_claim(),
    };
    e.model.in_domain = rng.chance(90);
    e
}

fn parts(rng: &mut Rng) -> ClaimParts<f64> {
    ClaimParts {
        key: ClaimKey::new("latent-heat.dsc").expect("valid key"),
        subject: subject(rng),
        evidence: evidence(rng),
        form: if rng.chance(50) {
            ClaimForm::Absolute
        } else {
            ClaimForm::Prior
        },
        quantity: QuantityKind::Empirical,
        provider_level: MaturityLevel::ALL[rng.below(5) as usize],
    }
}

fn rational_parts(rng: &mut Rng) -> ClaimParts<Rational> {
    let p = parts(rng);
    let e = p.evidence;
    ClaimParts {
        key: p.key,
        subject: p.subject,
        evidence: Evidence {
            value: Rational::new(rng.below(1000) as i128, 10).expect("non-zero denominator"),
            qoi: e.qoi,
            numerical: e.numerical,
            statistical: e.statistical,
            model: e.model,
            sensitivity: e.sensitivity,
            provenance: e.provenance,
            adjoint_ref: e.adjoint_ref,
        },
        form: p.form,
        quantity: p.quantity,
        provider_level: p.provider_level,
    }
}

/// One random colour of the named variant, as a caller would mint it.
fn colour(rng: &mut Rng, variant: &str) -> Color {
    match variant {
        "Verified" => {
            let lo = rng.below(100) as f64;
            Color::Verified {
                lo,
                hi: lo + 1.0 + rng.below(50) as f64,
            }
        }
        "Validated" => Color::Validated {
            regime: ValidityDomain::unconstrained().with("T", rng.below(100) as f64, 400.0),
            dataset: format!("fchem:dataset:ds-{}", rng.below(8)),
        },
        _ => Color::Estimated {
            estimator: format!("fchem:est-{}", rng.below(16)),
            dispersion: if rng.chance(15) {
                f64::INFINITY
            } else {
                rng.below(200) as f64 / 100.0
            },
        },
    }
}

/// A declaration's bytes as an outside writer would forge them: the crate's domain, then fs-evidence's own variant
/// byte and payload for a positive colour; for `Estimated`, exactly the crate's encoding (estimator, dispersion bits).
fn forged_declaration(colour: &Color) -> Vec<u8> {
    let mut encoder = Encoder::new();
    encoder.str_field(DECLARATION_DOMAIN);
    match colour {
        Color::Estimated {
            estimator,
            dispersion,
        } => {
            encoder.field(&2u8);
            encoder.str_field(estimator);
            encoder.field(&Bits(*dispersion));
        }
        positive => {
            // Byte 0 of `Color::canonical_bytes` is the algebra version; byte 1 is the variant.
            let bytes = positive.canonical_bytes();
            // The variant byte: Verified 0, Validated 1 (fs-evidence `color.rs`).
            assert_eq!(
                bytes[1],
                u8::from(matches!(positive, Color::Validated { .. }))
            );
            encoder.field(&bytes[1]);
            encoder.field(&RawBytes(bytes[2..].to_vec()));
        }
    }
    encoder.finish()
}

/// The claim's bytes with its declaration frame replaced by one carrying `forged`.
fn with_declaration(claim_bytes: &[u8], forged: Vec<u8>) -> Vec<u8> {
    let mut frame = Encoder::new();
    frame.field(&Some(RawBytes(forged)));
    support::replace_frame(claim_bytes, DECLARATION_DOMAIN.as_bytes(), &frame.finish())
}

fn model(rng: &mut Rng) -> (ModelSource, RunReceiptRef) {
    (
        ModelSource::Rung(RungId::from_full_bytes(rng.bytes32())),
        RunReceiptRef::from_full_bytes(rng.bytes32()),
    )
}

/// Cross `boundary` with `colour`; the colour that came out the other side, or the refusal.
fn cross(boundary: &str, colour: &Color, rng: &mut Rng) -> Result<Color> {
    let declared = |c: &Color| EstimatedDeclaration::new(c.clone());
    match boundary {
        "EstimatedDeclaration::new" => declared(colour).map(|d| d.colour()),
        "EstimatedDeclaration::decode" => {
            let bytes = forged_declaration(colour);
            if let Ok(d) = declared(colour) {
                assert_eq!(
                    bytes,
                    d.encode(),
                    "the forge must reproduce the honest encoding"
                );
            }
            EstimatedDeclaration::decode(&bytes).map(|d| d.colour())
        }
        "ChemClaim::computed" => {
            let (by, run) = model(rng);
            let p = parts(rng);
            declared(colour).map(|d| {
                ChemClaim::computed(p, by, run, d)
                    .declared()
                    .expect("declared")
                    .colour()
            })
        }
        "ChemClaim::computed_with_sources" => {
            let (by, run) = model(rng);
            let p = parts(rng);
            let k = BudgetUnit::parse("K").expect("K unit");
            let src = vec![SourceContribution::new(
                UncertaintySourceId::new("g-clm-02:src").expect("id"),
                SensitivityRef::unit_scale(1.0, k).expect("sens"),
                UncertaintyKind::StandardUncertainty,
            )];
            declared(colour).and_then(|d| {
                ChemClaim::computed_with_sources(p, by, run, d, src)
                    .map(|c| c.declared().expect("declared").colour())
            })
        }
        "ChemClaim::calibrated" => {
            let (by, run) = model(rng);
            let p = parts(rng);
            let split = CalibrationSplitRef::from_full_bytes(rng.bytes32());
            declared(colour).map(|d| {
                ChemClaim::calibrated(p, by, run, split, d)
                    .declared()
                    .expect("declared")
                    .colour()
            })
        }
        "ChemClaim::calibrated_with_sources" => {
            let (by, run) = model(rng);
            let p = parts(rng);
            let split = CalibrationSplitRef::from_full_bytes(rng.bytes32());
            let k = BudgetUnit::parse("K").expect("K unit");
            let src = vec![SourceContribution::new(
                UncertaintySourceId::new("g-clm-02:src").expect("id"),
                SensitivityRef::unit_scale(1.0, k).expect("sens"),
                UncertaintyKind::StandardUncertainty,
            )];
            declared(colour).and_then(|d| {
                ChemClaim::calibrated_with_sources(p, by, run, split, d, src)
                    .map(|c| c.declared().expect("declared").colour())
            })
        }
        "ChemClaim::decode" => {
            // The base record declares the same colour when it is Estimated (so its stored rung matches), else a
            // finite Estimated one whose frame the forged positive declaration replaces.
            let base_colour = match colour {
                Color::Estimated { .. } => colour.clone(),
                _ => Color::Estimated {
                    estimator: "fchem:est-base".into(),
                    dispersion: 0.1,
                },
            };
            let (by, run) = model(rng);
            let base = declared(&base_colour).expect("Estimated base");
            if rng.chance(50) {
                let claim = ChemClaim::computed(parts(rng), by, run, base);
                let bytes = with_declaration(&claim.encode(), forged_declaration(colour));
                ChemClaim::<f64>::decode(&bytes).map(|c| c.declared().expect("declared").colour())
            } else {
                let claim = ChemClaim::computed(rational_parts(rng), by, run, base);
                let bytes = with_declaration(&claim.encode(), forged_declaration(colour));
                ChemClaim::<Rational>::decode(&bytes)
                    .map(|c| c.declared().expect("declared").colour())
            }
        }
        "compose" => {
            let (by, run) = model(rng);
            let input_colour = Color::Estimated {
                estimator: "fchem:est-input".into(),
                dispersion: 0.05,
            };
            let input = ChemClaim::computed(
                parts(rng),
                by.clone(),
                run,
                declared(&input_colour).expect("Estimated"),
            );
            let op = [IntervalOp::Add, IntervalOp::Mul, IntervalOp::Hull][rng.below(3) as usize];
            declared(colour).map(|d| {
                let step = CompositionStep {
                    by,
                    run,
                    declared: d,
                    provider_level: MaturityLevel::L2,
                    map: FormMap::NonMonotone,
                    interval_op: op,
                    key: ClaimKey::new("composite.g-clm-02").expect("valid key"),
                    subject: *input.subject(),
                };
                let composite = compose(
                    &[input.as_input(None)],
                    &step,
                    evidence(rng),
                    ClaimForm::Prior,
                );
                // Estimated crosses unaltered: the composite is fs-evidence's own composition of the input's colour
                // with exactly the colour that crossed, nothing this crate rewrote.
                let expected = fs_evidence::compose(&input_colour, colour, op);
                assert_eq!(composite.declared().expect("declared").colour(), expected);
                colour.clone()
            })
        }
        other => panic!("no crossing for {other}"),
    }
}

/// Green proves: at each public colour boundary reachable without the ingest capability, for 128 seeded payloads per
/// colour variant, Verified and Validated refuse `FCHEM-CLM-RAW-COLOR` (planted) and Estimated crosses unchanged
/// (honest). Green does NOT prove the source lint or the capability-only boundaries (run in-crate).
#[test]
fn g_clm_02_every_boundary_refuses_raw_colour_and_estimated_crosses_unchanged() {
    let master = support::master_seed(0x0047_0006_0000_0001);
    let boundaries = [
        "EstimatedDeclaration::new",
        "EstimatedDeclaration::decode",
        "ChemClaim::computed",
        "ChemClaim::computed_with_sources",
        "ChemClaim::calibrated",
        "ChemClaim::calibrated_with_sources",
        "ChemClaim::decode",
        "compose",
    ];
    let mut lines = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for boundary in boundaries {
        for variant in ["Verified", "Validated", "Estimated"] {
            let started = Instant::now();
            let mut refused = 0u64;
            for i in 0..PAYLOADS {
                let seed = support::case_seed(master, i);
                let mut rng = Rng::new(seed);
                let minted = colour(&mut rng, variant);
                let outcome: std::result::Result<Color, Refusal> =
                    cross(boundary, &minted, &mut rng);
                match (variant, outcome) {
                    ("Estimated", Ok(crossed)) if crossed == minted => {}
                    ("Estimated", other) => {
                        failures.push(format!("seed {seed}: {boundary}: Estimated {minted:?} did not cross unchanged: {other:?}"))
                    }
                    (_, Err(refusal)) if refusal.code == RefusalCode::RawColor => refused += 1,
                    (_, other) => {
                        failures.push(format!("seed {seed}: {boundary}: a caller-minted {variant} gave {other:?}"))
                    }
                }
            }
            lines.push(
                support::LogLine {
                    bead: "BD-047.06",
                    journey: None,
                    stage: &format!("g-clm-02/{boundary}"),
                    inputs: support::input_of(&format!(
                        "seed={master};payloads={PAYLOADS};colour={variant}"
                    )),
                    outcome: format!("{{\"payloads\":{PAYLOADS},\"refused\":{refused}}}"),
                    refusal: (variant != "Estimated").then_some("FCHEM-CLM-RAW-COLOR"),
                    colour: Some(variant),
                    started,
                }
                .render(),
            );
        }
    }
    support::emit("bd-047-06-g-clm-02.jsonl", &lines);
    assert!(
        failures.is_empty(),
        "{} failures; first: {}",
        failures.len(),
        failures[0]
    );
}

/// The dispersion written another way that `f64::from_str` reads back to the same bits. It may get a trailing zero,
/// exponent form or a leading `+`. Infinity is written `Infinity`, `+inf` or `INF`.
fn respell_dispersion(value: f64, rng: &mut Rng) -> String {
    if value.is_infinite() {
        return ["Infinity", "+inf", "INF"][rng.below(3) as usize].to_owned();
    }
    let plain = format!("{value}");
    match rng.below(3) {
        0 if plain.contains('.') => format!("{plain}0"),
        0 => format!("{plain}.0"),
        1 => format!("{value:e}"),
        _ => format!("+{plain}"),
    }
}

/// FW-60.02e: G-CLM-02's null run on the fchem-claim side, over 512 seeded `Estimated` colours. Each colour gets
/// three presentations, and each must cross with the colour unchanged:
/// - the dispersion written as other decimal text and parsed back, then declared;
/// - the declaration's bytes decoded;
/// - a computed claim carrying the declaration, encoded and decoded.
///
/// A false alarm is a refusal or a changed colour. The planted check compares the dispersion's text with its plain
/// display, so it must raise alarms on the respelled variants.
#[test]
fn fw60_02e_g_clm_02_null_variants_over_estimated_presentations() {
    const COLOURS: u64 = 512;
    let master = support::master_seed(600_234);
    let (mut variants, mut false_alarms, mut planted, mut first) =
        (0usize, 0usize, 0usize, Vec::new());
    for i in 0..COLOURS {
        let mut rng = Rng::new(support::case_seed(master, i));
        let colour = colour(&mut rng, "Estimated");
        let Color::Estimated {
            estimator,
            dispersion,
        } = &colour
        else {
            unreachable!("an Estimated colour")
        };
        let text = respell_dispersion(*dispersion, &mut rng);
        planted += usize::from(text != format!("{dispersion}"));
        let parsed: f64 = text.parse().expect("a respelled dispersion parses");
        let respelled = Color::Estimated {
            estimator: estimator.clone(),
            dispersion: parsed,
        };
        let declared =
            EstimatedDeclaration::new(colour.clone()).expect("an Estimated colour declares");
        let (by, run) = model(&mut rng);
        let claim = ChemClaim::computed(
            parts(&mut rng),
            by,
            run,
            EstimatedDeclaration::new(colour.clone()).expect("an Estimated colour declares"),
        );
        let outcomes: [(&str, Result<Color>); 3] = [
            (
                "respelled-dispersion",
                EstimatedDeclaration::new(respelled).map(|d| d.colour()),
            ),
            (
                "declaration-decode",
                EstimatedDeclaration::decode(&declared.encode()).map(|d| d.colour()),
            ),
            (
                "claim-decode",
                ChemClaim::<f64>::decode(&claim.encode())
                    .map(|c| c.declared().expect("declared").colour()),
            ),
        ];
        for (path, outcome) in outcomes {
            variants += 1;
            match outcome {
                Ok(crossed) if crossed == colour => {}
                other => {
                    false_alarms += 1;
                    if first.len() < 5 {
                        first.push(format!("colour {i} {path} ({text}): {other:?}"));
                    }
                }
            }
        }
    }
    println!(
        "FW60NULL {{\"seed\":{master},\"gates\":[\"G-CLM-02\"],\"arm\":\"claim-estimated-presentations\",\
         \"colours\":{COLOURS},\"variants\":{variants},\"false_alarms\":{false_alarms},\
         \"planted_text_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "seed {master}: {first:#?}");
    assert_eq!(
        planted as u64, COLOURS,
        "a respelling matched the plain display"
    );
}
