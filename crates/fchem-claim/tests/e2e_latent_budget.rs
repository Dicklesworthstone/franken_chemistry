//! BD-047.09: `J0-touch` (J-A-01) stage 4, latent budget. The GF-02a synthetic PCM card (L = 200 kJ/kg over
//! 26–30 °C) and w_pcm = 3/10 are read from the bead-owned fixture; w·Δh = 60 kJ/kg of composite is computed exactly
//! and emitted as a `Computed`, `Prior` claim with an `EstimatedDeclaration`, through `compose` from the card's claim.
//!
//! BD-018's `data/journeys/j-a-01-touch/` does not exist yet, so the fixture lives in `tests/fixtures/j-a-01-touch/`
//! (laid out for that directory; it moves there when BD-018 lands, and BD-067 reruns this inside `J0-touch`). The 5 %
//! relative half-width is the fixture's synthetic stated uncertainty, not a measured one.
//!
//! Green proves: the fixture parses; the budget is exactly 60 (a rational product); the emitted claim is Computed,
//! Prior, declared Estimated (dispersion 0.05, carried from the card through fs-evidence's composition) at ER-E0;
//! encoding and the log line are reproducible apart from `ts`, `run` and `elapsed_ms`; the claim decodes. Green does
//! NOT prove: any real PCM's latent heat; the real-anchor profile (every uncertainty `unstated`, which makes the kind
//! `NoClaim`; covered by BD-047.05's unit rows); that the log validates against BD-018's schema (not yet written).

mod support;

use fchem_claim::claim::compose::{CompositionStep, FormMap, compose};
use fchem_claim::claim::{
    ChemClaim, ClaimKey, ClaimParts, ClaimSubject, EstimatedDeclaration, EvidenceRung,
    MaturityLevel, QuantityKind, SubjectRef,
};
use fchem_claim::form::ClaimForm;
use fchem_claim::origin::{ModelSource, OriginClass};
use fchem_claim::refs::{CandidateDesignRef, ModelCardRef, RunReceiptRef, RungId};
use fchem_elements::Rational;
use fs_evidence::{
    Color, ColorRank, Evidence, IntervalOp, ModelEvidence, NumericalCertificate, NumericalKind,
    ProvenanceHash, SensitivitySummary, StatisticalCertificate, ValidityDomain,
};
use std::collections::BTreeMap;
use std::time::Instant;

const FIXTURE: &str = "tests/fixtures/j-a-01-touch";

/// `key = "value"` lines; comments and blanks skipped. The fixture uses nothing else.
fn read_fixture(name: &str) -> (String, BTreeMap<String, String>) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(FIXTURE)
        .join(name);
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut map = BTreeMap::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let (key, value) = line
            .split_once('=')
            .unwrap_or_else(|| panic!("{name}: not key = value: {line}"));
        let value = value.trim().trim_matches('"');
        map.insert(key.trim().to_owned(), value.to_owned());
    }
    (text, map)
}

fn rational(map: &BTreeMap<String, String>, key: &str) -> Rational {
    let text = map
        .get(key)
        .unwrap_or_else(|| panic!("fixture lacks {key}"));
    text.parse()
        .unwrap_or_else(|e| panic!("{key} = {text:?} is not a rational: {e:?}"))
}

fn to_f64(r: Rational) -> f64 {
    r.numerator() as f64 / r.denominator() as f64
}

fn evidence(
    value: Rational,
    lo: f64,
    hi: f64,
    window: (f64, f64),
    provenance: u64,
) -> Evidence<Rational> {
    Evidence {
        value,
        qoi: to_f64(value),
        numerical: NumericalCertificate::estimate(lo, hi),
        statistical: StatisticalCertificate::None,
        model: ModelEvidence {
            cards: vec!["GF-02a".to_owned()],
            assumptions: vec![
                "synthetic card; latent heat released over the melt window".to_owned(),
            ],
            validity: ValidityDomain::unconstrained().with("T_c", window.0, window.1),
            discrepancy_rel: 0.0,
            in_domain: true,
        },
        sensitivity: SensitivitySummary::default(),
        provenance: ProvenanceHash(provenance),
        adjoint_ref: None,
    }
}

fn digest32(bytes: &[u8]) -> [u8; 32] {
    *fs_blake3::hash_bytes(bytes).as_bytes()
}

/// The stage: read the fixture, build the card's claim, compose the latent budget. Returns the claim, the inputs
/// text for the log, and the exact budget.
fn latent_budget() -> (ChemClaim<Rational>, String, Rational) {
    let (card_text, card) = read_fixture("gf-02a-pcm-card.toml");
    let (recipe_text, recipe) = read_fixture("recipe.toml");
    assert_eq!(
        card.get("synthetic").map(String::as_str),
        Some("true"),
        "GF-02a is a synthetic card"
    );
    let latent = rational(&card, "latent_heat_kj_per_kg");
    let half_width = rational(&card, "latent_heat_rel_half_width");
    let window = (
        to_f64(rational(&card, "melt_window_c_lo")),
        to_f64(rational(&card, "melt_window_c_hi")),
    );
    let w_pcm = rational(&recipe, "w_pcm");
    let budget = w_pcm.checked_mul(latent).expect("no overflow");

    let design = ClaimSubject {
        subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(digest32(
            recipe_text.as_bytes(),
        ))),
        checkpoint: None,
    };
    let card_ref = ModelCardRef::from_full_bytes(digest32(card_text.as_bytes()));
    let spread = to_f64(half_width);
    // Envelope bounds computed exactly as rationals, then converted once: value × (1 ∓ half-width).
    let one = Rational::integer(1);
    let bounds = |value: Rational| {
        let lo = value
            .checked_mul(one.checked_sub(half_width).expect("no overflow"))
            .expect("no overflow");
        let hi = value
            .checked_mul(one.checked_add(half_width).expect("no overflow"))
            .expect("no overflow");
        (to_f64(lo), to_f64(hi))
    };
    let (latent_lo, latent_hi) = bounds(latent);
    let card_claim = ChemClaim::computed(
        ClaimParts {
            key: ClaimKey::new("latent-heat.card").expect("valid key"),
            subject: design,
            evidence: evidence(latent, latent_lo, latent_hi, window, 1),
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        },
        ModelSource::FittedCard(card_ref),
        RunReceiptRef::from_full_bytes(digest32(b"gf-02a card read")),
        EstimatedDeclaration::new(Color::Estimated {
            estimator: card.get("estimator").expect("estimator").clone(),
            dispersion: spread,
        })
        .expect("an Estimated card declaration"),
    );
    // The step multiplies by an exact recipe fraction: it adds no spread of its own (dispersion 0).
    let step = CompositionStep {
        by: ModelSource::Rung(RungId::from_full_bytes(digest32(
            b"fchem-claim latent-budget w*dh",
        ))),
        run: RunReceiptRef::from_full_bytes(digest32(recipe_text.as_bytes())),
        declared: EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:latent-budget.w-dh".to_owned(),
            dispersion: 0.0,
        })
        .expect("an Estimated step declaration"),
        provider_level: MaturityLevel::L2,
        map: FormMap::NonMonotone,
        interval_op: IntervalOp::Mul,
        key: ClaimKey::new("latent-budget.composite").expect("valid key"),
        subject: design,
    };
    let (budget_lo, budget_hi) = bounds(budget);
    let claim = compose(
        &[card_claim.as_input(None)],
        &step,
        evidence(budget, budget_lo, budget_hi, window, 2),
        ClaimForm::Prior,
    );
    let inputs = format!(
        "gf-02a-pcm-card.toml blake3={} recipe.toml blake3={} L={latent} w_pcm={w_pcm}",
        fs_blake3::hash_bytes(card_text.as_bytes()).to_hex(),
        fs_blake3::hash_bytes(recipe_text.as_bytes()).to_hex()
    );
    (claim, inputs, budget)
}

fn render(claim: &ChemClaim<Rational>, inputs: &str, started: Instant) -> String {
    let numerical = &claim.evidence().numerical;
    support::LogLine {
        bead: "BD-047.09",
        journey: Some("J-A-01"),
        stage: "latent-budget",
        inputs: support::input_of(inputs),
        outcome: format!(
            "{{\"value\":{},\"unit\":\"kJ/kg composite\",\"numerical\":\"{:?}[{},{}]\",\"origin\":{},\"form\":{},\"rung\":{},\"dispersion\":{},\"claim\":{}}}",
            support::json_str(&claim.evidence().value.to_string()),
            numerical.kind,
            numerical.lo,
            numerical.hi,
            support::json_str(claim.origin().class().as_str()),
            support::json_str(claim.form().name()),
            support::json_str(claim.rung().map_or("none", |r| r.level().as_str())),
            claim.declared().map_or(f64::NAN, EstimatedDeclaration::dispersion),
            support::json_str(&claim.id().display())
        ),
        refusal: None,
        colour: Some("Estimated"),
        started,
    }
    .render()
}

/// Drop the fields a rerun may change: `ts`, `run`, `elapsed_ms`.
fn stable(line: &str) -> String {
    line.split(',')
        .filter(|f| {
            !f.starts_with("{\"ts\":")
                && !f.starts_with("\"run\":")
                && !f.starts_with("\"elapsed_ms\":")
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn j0_touch_latent_budget_is_a_computed_prior_estimated_claim_of_60() {
    let started = Instant::now();
    let (claim, inputs, budget) = latent_budget();
    let line = render(&claim, &inputs, started);
    let report = || {
        format!(
            "inputs {inputs}; value {}; origin {}; form {}; colour {:?}",
            claim.evidence().value,
            claim.origin().class().as_str(),
            claim.form().name(),
            claim.declared().map(EstimatedDeclaration::colour)
        )
    };
    assert_eq!(budget, Rational::integer(60), "{}", report());
    assert_eq!(
        claim.evidence().value,
        Rational::integer(60),
        "{}",
        report()
    );
    assert_eq!(
        claim.origin().class(),
        OriginClass::Computed,
        "{}",
        report()
    );
    assert_eq!(claim.form(), &ClaimForm::Prior, "{}", report());
    let colour = claim.declared().expect("a composite is declared").colour();
    assert_eq!(colour.rank(), ColorRank::Estimated, "NL-06: {}", report());
    assert!(
        (claim.declared().expect("declared").dispersion() - 0.05).abs() < 1e-15,
        "{}",
        report()
    );
    assert_eq!(
        claim.numerical_kind(),
        NumericalKind::Estimate,
        "{}",
        report()
    );
    assert_eq!(
        (claim.evidence().numerical.lo, claim.evidence().numerical.hi),
        (57.0, 63.0),
        "{}",
        report()
    );
    assert_eq!(claim.rung(), Some(&EvidenceRung::E0), "{}", report());
    assert_eq!(
        ChemClaim::<Rational>::decode(&claim.encode()).expect("decodes"),
        claim
    );

    // Reproducible: a rerun gives the same claim bytes and the same log line apart from ts, run and elapsed_ms.
    let (again, again_inputs, _) = latent_budget();
    assert_eq!(again.encode(), claim.encode());
    assert_eq!(
        stable(&render(&again, &again_inputs, Instant::now())),
        stable(&line)
    );
    for field in [
        "\"ts\":",
        "\"run\":",
        "\"bead\":\"BD-047.09\"",
        "\"journey\":\"J-A-01\"",
        "\"stage\":\"latent-budget\"",
        "\"crate\":\"fchem-claim\"",
        "\"git_rev\":",
        "\"inputs\":",
        "\"outcome\":",
        "\"refusal\":null",
        "\"colour\":\"Estimated\"",
        "\"grants\":[]",
        "\"policy\":",
        "\"budget\":",
        "\"elapsed_ms\":",
    ] {
        assert!(line.contains(field), "the log line lacks {field}: {line}");
    }
    support::emit("bd-047-09-latent-budget.jsonl", &[line]);
}
