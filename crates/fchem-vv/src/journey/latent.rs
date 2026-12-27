//! Stage `latent_budget` (BD-067.05; §38.8 stage 4, §38.4, owner `fchem-claim`): `w·Δh` per kilogram of composite,
//! composed through `fchem_claim::claim::compose` so the weakest input wins on numerical kind, colour and ER rung.
//!
//! Inputs to the composition: `w` (stage 3's exact fraction, an outward `f64` enclosure of the exact rational), the
//! capsule card's `latent_heat` row, and every row of the matrix card. A stated row is an `Estimate` with its relative
//! half-width as the declared dispersion; an `unstated` row is the explicit no-claim certificate (fs-matdb's mapping
//! of `Unstated`, which absorbs). The step is a declared non-monotone map, so the composite's form is `Prior`, and its
//! colour is always `Estimated` (NL-06): a model output never reaches `Verified`. The budget is an upper budget (full
//! transition, no leakage or incomplete phase access) and unscored. When the composite is `NoClaim` no number is
//! produced, and the passport fragment names each card with `unstated` rows as a flipping unknown.
//!
//! The per-area value `w·Δh·ρ·thickness` needs the layer's density and thickness as declared inputs (BD-067.05 [U]
//! default); no journey declares them at M0, so none is produced.
//!
//! Green does NOT prove: the latent heat of any real PCM (the known-answer card is synthetic), that the composite
//! reaches its budget in use (§38.4: usable capacity may be lower), or the worker's enthalpy timeline (stage 6, M1).

use fchem_claim::claim::compose::{CompositionStep, FormMap, compose};
use fchem_claim::claim::{ClaimSubject, MaturityLevel, QuantityKind, SubjectRef};
use fchem_claim::form::ClaimForm;
use fchem_claim::origin::ModelSource;
use fchem_claim::refs::{CandidateDesignRef, ModelCardRef, RunReceiptRef, RungId};
use fchem_claim::{ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration};
use fchem_formulation::Rational;
use fs_evidence::{
    Color, Evidence, IntervalOp, ModelEvidence, NumericalCertificate, NumericalKind,
    ProvenanceHash, SensitivitySummary, StatisticalCertificate, ValidityDomain,
};

use super::StageOutcome;
use super::cards::{self, Card, Resolved, Row, Source, Uncertainty};
use super::reach::{Consumed, Destination};
use super::runner::{Attempt, Execution, StageContext, StageImpl, StageReport, Value};

/// The capsule card's row the budget reads.
const LATENT_ROW: &str = "latent_heat";

/// The composed budget.
#[derive(Clone, Debug, PartialEq)]
pub struct Budget {
    /// The composite claim (`Computed`, `Prior`, declared `Estimated`).
    pub claim: ChemClaim<Rational>,
    /// `w·Δh` in J/kg of composite, exact.
    pub j_per_kg: Rational,
    /// Cards with `unstated` rows, as `card <id> (<source>): k of n uncertainty rows unstated`.
    pub flipping: Vec<String>,
}

impl Budget {
    /// Whether the composite makes no numerical claim.
    #[must_use]
    pub fn is_no_claim(&self) -> bool {
        self.claim.evidence().numerical.kind == NumericalKind::NoClaim
    }

    /// The declared colour's name.
    #[must_use]
    pub fn colour(&self) -> &'static str {
        match self.claim.declared().map(EstimatedDeclaration::colour) {
            Some(Color::Estimated { .. }) => "Estimated",
            Some(Color::Verified { .. }) => "Verified",
            Some(Color::Validated { .. }) => "Validated",
            _ => "none",
        }
    }
}

fn f64_of(r: Rational) -> f64 {
    // Nearest-rounded conversion of an exact rational, for the `Estimate` bands, validity windows and point values of
    // this stage's `Estimated` claims and as `enclose`'s starting point (never a `Verified` bound); every exact
    // result stays a `Rational`.
    #[allow(clippy::cast_precision_loss)]
    let (n, d) = (r.numerator() as f64, r.denominator() as f64);
    n / d
}

fn digest32(parts: &[&[u8]]) -> [u8; 32] {
    fs_blake3::hash_bytes(&parts.concat()).0
}

fn provenance(bytes: [u8; 32]) -> ProvenanceHash {
    ProvenanceHash(u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ]))
}

fn key(text: &str) -> Result<ClaimKey, String> {
    ClaimKey::new(text).ok_or_else(|| format!("`{text}` is not a claim key"))
}

fn window(card: &Card) -> ValidityDomain {
    match card.window_c {
        Some((lo, hi)) => ValidityDomain::unconstrained().with("T_c", f64_of(lo), f64_of(hi)),
        None => ValidityDomain::unconstrained(),
    }
}

/// One card row as a `Computed` claim from its fitted card: an `Estimate` with the stated spread, or the no-claim
/// certificate for an `unstated` row (whose value, when the card does not state one, is not read: the certificate
/// makes no claim about it).
fn row_claim(
    card: &Card,
    digest: &str,
    row: &Row,
    subject: ClaimSubject,
) -> Result<ChemClaim<Rational>, String> {
    let value = row.value.unwrap_or(Rational::ZERO);
    let (numerical, dispersion) = match &row.uncertainty {
        Uncertainty::Stated(rel) => {
            let one = Rational::integer(1);
            let lo = value
                .checked_mul(one.checked_sub(*rel).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            let hi = value
                .checked_mul(one.checked_add(*rel).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            let (lo, hi) = if lo <= hi {
                (f64_of(lo), f64_of(hi))
            } else {
                (f64_of(hi), f64_of(lo))
            };
            (NumericalCertificate::estimate(lo, hi), f64_of(*rel))
        }
        Uncertainty::Unstated => (NumericalCertificate::no_claim(), f64::INFINITY),
    };
    let assumption = if card.synthetic {
        "synthetic card: a kernel-test value, not a measurement (§38.8)"
    } else {
        "corpus card row as sealed"
    };
    let card_hash = digest32(&[digest.as_bytes()]);
    let declared = EstimatedDeclaration::new(Color::Estimated {
        estimator: card
            .estimator
            .clone()
            .unwrap_or_else(|| "fchem:card-row-unstated".into()),
        dispersion,
    })
    .map_err(|e| format!("card `{}` row `{}`: {e}", card.id, row.property))?;
    Ok(ChemClaim::computed(
        ClaimParts {
            key: key(&format!("card.{}", row.property.replace('_', "-")))?,
            subject,
            evidence: Evidence {
                value,
                qoi: f64_of(value),
                numerical,
                statistical: StatisticalCertificate::None,
                model: ModelEvidence {
                    cards: vec![card.id.clone()],
                    assumptions: vec![assumption.into()],
                    validity: window(card),
                    discrepancy_rel: 0.0,
                    in_domain: true,
                },
                sensitivity: SensitivitySummary::default(),
                provenance: provenance(card_hash),
                adjoint_ref: None,
            },
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Empirical,
            provider_level: MaturityLevel::L2,
        },
        ModelSource::FittedCard(ModelCardRef::from_full_bytes(card_hash)),
        RunReceiptRef::from_full_bytes(digest32(&[
            b"card row read ",
            digest.as_bytes(),
            row.property.as_bytes(),
        ])),
        declared,
    ))
}

/// An `f64` pair that contains the exact rational `r`: the neighbours of `f64_of(r)`, moved further out when needed.
/// `f64_of` rounds up to three times (numerator, denominator, quotient) once they exceed 2^53, so its neighbours alone
/// can miss `r`; each bound is checked against `r` exactly.
fn enclose(r: Rational) -> Result<(f64, f64), String> {
    let exact = |v: f64| {
        Rational::from_f64_exact(v).map_err(|e| format!("{v:e} has no exact rational: {e}"))
    };
    let x = f64_of(r);
    let (mut lo, mut hi) = (x.next_down(), x.next_up());
    let at = exact(x)?;
    if at < r {
        while exact(hi)? < r {
            hi = hi.next_up();
        }
    } else if at > r {
        while exact(lo)? > r {
            lo = lo.next_down();
        }
    }
    Ok((lo, hi))
}

/// `w` as a model-free definitional input: an outward `f64` enclosure of the exact rational ([`enclose`]).
fn w_claim(w: Rational, subject: ClaimSubject) -> Result<ChemClaim<Rational>, String> {
    let x = f64_of(w);
    let (lo, hi) = enclose(w)?;
    let declared = EstimatedDeclaration::new(Color::Estimated {
        estimator: "fchem:exact-simplex".into(),
        dispersion: 0.0,
    })
    .map_err(|e| e.to_string())?;
    Ok(ChemClaim::computed(
        ClaimParts {
            key: key("recipe.capsule-mass-fraction")?,
            subject,
            evidence: Evidence {
                value: w,
                qoi: x,
                numerical: NumericalCertificate::enclosure(lo, hi),
                statistical: StatisticalCertificate::None,
                model: ModelEvidence {
                    cards: Vec::new(),
                    assumptions: Vec::new(),
                    validity: ValidityDomain::unconstrained(),
                    discrepancy_rel: 0.0,
                    in_domain: true,
                },
                sensitivity: SensitivitySummary::default(),
                provenance: provenance(digest32(&[w.to_string().as_bytes()])),
                adjoint_ref: None,
            },
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Definitional,
            provider_level: MaturityLevel::L2,
        },
        ModelSource::Rung(RungId::from_full_bytes(
            fs_blake3::hash_bytes(b"fchem-formulation SR0 exact simplex").0,
        )),
        RunReceiptRef::from_full_bytes(digest32(&[b"w ", w.to_string().as_bytes()])),
        declared,
    ))
}

/// The rows of `r` the budget composes: the capsule card's `latent_heat` row (`only`), or every matrix row.
fn composed<'a>(r: &'a Resolved, only: Option<&str>) -> Vec<&'a Row> {
    r.card
        .rows
        .iter()
        .filter(|row| only.is_none_or(|p| row.property == p))
        .collect()
}

fn flipping(r: &Resolved, only: Option<&str>) -> Option<String> {
    let rows = composed(r, only);
    let unstated = rows
        .iter()
        .filter(|row| matches!(row.uncertainty, Uncertainty::Unstated))
        .count();
    (unstated > 0).then(|| {
        let source = match &r.card.source {
            Source::Fixture(path) => format!("fixture {path}"),
            Source::Corpus(pack) => format!("pack {pack}"),
        };
        format!(
            "card {} ({source}): {unstated} of {} composed uncertainty rows unstated",
            r.card.id,
            rows.len()
        )
    })
}

/// Compose the latent budget of `w` of the capsule card `pcm` in the matrix card `matrix`, for design `subject`.
///
/// # Errors
/// The capsule card has no `latent_heat` row with a value in `kJ/kg` or `J/kg`, a row does not form a claim, or the
/// exact product overflows.
pub fn budget(
    w: Rational,
    pcm: &Resolved,
    matrix: &Resolved,
    subject: [u8; 32],
) -> Result<Budget, String> {
    if !(Rational::ZERO..=Rational::ONE).contains(&w) {
        return Err(format!("w_pcm {w} is outside [0, 1]"));
    }
    pcm.card.check_rows()?;
    matrix.card.check_rows()?;
    let subject = ClaimSubject {
        subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(subject)),
        checkpoint: None,
    };
    let latent = pcm
        .card
        .row(LATENT_ROW)
        .ok_or_else(|| format!("card `{}` has no latent_heat row", pcm.card.id))?;
    let scale = match latent.unit.as_str() {
        "kJ/kg" => Rational::integer(1000),
        "J/kg" => Rational::integer(1),
        other => {
            return Err(format!(
                "card `{}`: latent_heat unit `{other}` is not kJ/kg or J/kg",
                pcm.card.id
            ));
        }
    };
    let dh = latent
        .value
        .ok_or_else(|| format!("card `{}`: latent_heat states no value", pcm.card.id))?
        .checked_mul(scale)
        .map_err(|e| e.to_string())?;
    if dh < Rational::ZERO {
        return Err(format!("card `{}`: negative latent_heat", pcm.card.id));
    }
    let j_per_kg = w.checked_mul(dh).map_err(|e| e.to_string())?;
    let mut inputs = vec![w_claim(w, subject)?.as_input(None)];
    inputs.push(row_claim(&pcm.card, &pcm.digest, latent, subject)?.as_input(None));
    for row in composed(matrix, None) {
        inputs.push(row_claim(&matrix.card, &matrix.digest, row, subject)?.as_input(None));
    }
    let numerical = match &latent.uncertainty {
        Uncertainty::Stated(rel) => {
            let x = f64_of(j_per_kg);
            let r = f64_of(*rel);
            NumericalCertificate::estimate(x * (1.0 - r), x * (1.0 + r))
        }
        Uncertainty::Unstated => NumericalCertificate::no_claim(),
    };
    let step = CompositionStep {
        by: ModelSource::Rung(RungId::from_full_bytes(
            fs_blake3::hash_bytes(b"fchem-claim latent budget w*dh").0,
        )),
        run: RunReceiptRef::from_full_bytes(digest32(&[
            w.to_string().as_bytes(),
            pcm.digest.as_bytes(),
            matrix.digest.as_bytes(),
        ])),
        // The step multiplies by an exact fraction: it adds no spread of its own.
        declared: EstimatedDeclaration::new(Color::Estimated {
            estimator: "fchem:latent-budget-w-dh".into(),
            dispersion: 0.0,
        })
        .map_err(|e| e.to_string())?,
        provider_level: MaturityLevel::L2,
        map: FormMap::NonMonotone,
        interval_op: IntervalOp::Mul,
        key: key("latent-budget")?,
        subject,
    };
    let evidence = Evidence {
        value: j_per_kg,
        qoi: f64_of(j_per_kg),
        numerical,
        statistical: StatisticalCertificate::None,
        model: ModelEvidence {
            cards: vec![pcm.card.id.clone(), matrix.card.id.clone()],
            assumptions: vec![
                "an upper budget: full-transition latent heat times the capsule mass fraction; usable capacity may \
                 be lower (incomplete phase access, leakage; §38.4); unscored"
                    .into(),
            ],
            validity: window(&pcm.card),
            discrepancy_rel: 0.0,
            in_domain: true,
        },
        sensitivity: SensitivitySummary::default(),
        provenance: provenance(digest32(&[pcm.digest.as_bytes(), matrix.digest.as_bytes()])),
        adjoint_ref: None,
    };
    let claim = compose(&inputs, &step, evidence, ClaimForm::Prior);
    Ok(Budget {
        claim,
        j_per_kg,
        flipping: flipping_of(pcm, matrix),
    })
}

fn flipping_of(pcm: &Resolved, matrix: &Resolved) -> Vec<String> {
    [flipping(pcm, Some(LATENT_ROW)), flipping(matrix, None)]
        .into_iter()
        .flatten()
        .collect()
}

/// Weakest wins, checked independently of `compose` (BD-067.07): the budget is `NoClaim` exactly when a composed
/// card has an `unstated` row, and every such card is named as a flipping unknown.
///
/// # Errors
/// A budget that stands as a claim despite an `unstated` row, a `NoClaim` with every row stated, or a card with
/// `unstated` rows the budget does not name.
pub fn weakest_wins(pcm: &Resolved, matrix: &Resolved, b: &Budget) -> Result<(), String> {
    let flipping = flipping_of(pcm, matrix);
    match (flipping.is_empty(), b.is_no_claim()) {
        (false, false) => Err(format!(
            "the budget stands as a {} claim despite unstated rows ({}); weakest wins makes it NoClaim",
            b.claim.form().name(),
            flipping.join("; ")
        )),
        (true, true) => {
            Err("the budget is NoClaim but every composed row states its uncertainty".into())
        }
        _ if b.flipping != flipping => Err(format!(
            "the budget names flipping unknowns {:?}, the cards give {flipping:?}",
            b.flipping
        )),
        _ => Ok(()),
    }
}

/// The passport fragment: what the budget is (`Prior`, or `NoClaim` by weakest wins), origin, colour, numerical
/// kind, rung, the upper-budget label and the flipping unknowns. It carries no number.
#[must_use]
pub fn passport(b: &Budget) -> String {
    let c = &b.claim;
    let what = if b.is_no_claim() {
        "NoClaim (weakest wins)".to_owned()
    } else {
        c.form().name().to_owned()
    };
    let mut text = format!(
        "budget {what}; origin {}; colour {}; numerical {:?}; rung {}; an upper budget, unscored; \
         full transition, J/kg composite from capsule feed fraction and J/kg capsule; per-area value \
         not reported: the layer's density and thickness are not declared inputs",
        c.origin().class().as_str(),
        b.colour(),
        c.evidence().numerical.kind,
        c.rung().map_or("none", |r| r.level().as_str()),
    );
    if !b.flipping.is_empty() {
        text.push_str("; flipping unknowns: ");
        text.push_str(&b.flipping.join("; "));
    }
    text
}

/// The stage adapter.
pub struct LatentBudget;

impl LatentBudget {
    fn evaluate(ctx: &StageContext<'_>) -> Result<(Budget, Option<String>), String> {
        let profile = ctx.profile;
        let w_text = ctx
            .values
            .get("w_pcm")
            .map(Value::text)
            .ok_or("stage input `w_pcm` is missing")?;
        let w: Rational = w_text
            .parse()
            .map_err(|e| format!("w_pcm `{w_text}` is not an exact rational: {e}"))?;
        let id = ctx
            .values
            .get("formulation_id")
            .map(Value::text)
            .ok_or("stage input `formulation_id` is missing")?;
        let ingredients = ctx
            .file("ingredients.toml")
            .ok_or("`ingredients.toml` is not among the inputs")?;
        let listed = cards::profile_cards(ingredients, profile, &|p| ctx.file(p))?;
        let mut resolved = Vec::new();
        for (card, bytes) in &listed {
            resolved.push(cards::resolve(card, *bytes, ctx.corpus)?);
        }
        let one = |role: &str| -> Result<&Resolved, String> {
            let found: Vec<&Resolved> = resolved.iter().filter(|r| r.card.role == role).collect();
            match found.as_slice() {
                [r] => Ok(*r),
                _ => Err(format!(
                    "profile `{}` has {} `{role}` cards; the budget needs one",
                    profile.unwrap_or("(none)"),
                    found.len()
                )),
            }
        };
        let (pcm, matrix) = (one("pcm_capsule")?, one("matrix")?);
        let b = budget(w, pcm, matrix, digest32(&[id.as_bytes()]))?;
        weakest_wins(pcm, matrix, &b)?;
        let row = cards::budget_claims_row(ingredients)?;
        Ok((b, row))
    }
}

impl StageImpl for LatentBudget {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        if ctx.checkpoint.checkpoint().is_err() {
            return Attempt::Done(StageReport {
                outcome: StageOutcome::Failed {
                    error: "cancelled before the operation".into(),
                },
                produced: Vec::new(),
                consumed: Vec::new(),
                spans: Vec::new(),
                colour: None,
                policy: None,
            });
        }
        let report = match Self::evaluate(ctx) {
            Ok((b, row)) if b.colour() == "Estimated" => {
                let mut produced = Vec::new();
                let mut consumed = vec![Consumed {
                    krate: "fchem-runtime".into(),
                    operation: "fchem_runtime::Checkpoint::checkpoint".into(),
                    into: Destination::Quantity("claim_passport_fragment".into()),
                }];
                if !b.is_no_claim() {
                    produced.push((
                        "latent_heat_budget_j_kg".to_owned(),
                        Value::Number {
                            text: b.j_per_kg.to_string(),
                            claims_row: row,
                        },
                    ));
                    consumed.push(Consumed {
                        krate: "fchem-claim".into(),
                        operation: "fchem_claim::claim::compose::compose".into(),
                        into: Destination::Quantity("latent_heat_budget_j_kg".into()),
                    });
                }
                produced.push((
                    "claim_passport_fragment".to_owned(),
                    Value::Text(passport(&b)),
                ));
                consumed.push(Consumed {
                    krate: "fchem-claim".into(),
                    operation: "fchem_claim::claim::compose::compose".into(),
                    into: Destination::Quantity("claim_passport_fragment".into()),
                });
                StageReport {
                    outcome: StageOutcome::Evaluated,
                    produced,
                    consumed,
                    spans: Vec::new(),
                    colour: Some("Estimated".into()),
                    policy: None,
                }
            }
            Ok((b, _)) => StageReport {
                outcome: StageOutcome::Failed {
                    error: format!(
                        "the composed budget is declared {}, never Estimated (NL-06)",
                        b.colour()
                    ),
                },
                produced: Vec::new(),
                consumed: Vec::new(),
                spans: Vec::new(),
                colour: None,
                policy: None,
            },
            Err(error) => super::runner::failed(&error),
        };
        Attempt::Done(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(v: f64) -> Rational {
        Rational::from_f64_exact(v).expect("a finite f64")
    }

    fn contains(lo: f64, hi: f64, r: Rational) -> bool {
        exact(lo) <= r && r <= exact(hi)
    }

    /// The `w` input's `Enclosure` certificate contains the exact fraction even where numerator and denominator
    /// exceed 2^53: there `f64_of` rounds three times and the two neighbours of its result miss the rational (this
    /// case is one such; the assertion on the naive pair keeps it honest). Exact `f64`s and 3/10 keep their
    /// neighbour pairs.
    #[test]
    fn the_w_enclosure_contains_the_exact_fraction_when_the_rounded_quotient_misses_it() {
        let subject = ClaimSubject {
            subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([9; 32])),
            checkpoint: None,
        };
        let w = Rational::new(
            99_436_813_185_968_347_955_962_756_037,
            1_017_878_569_290_672_403_066_883_781_109,
        )
        .expect("w");
        let x = f64_of(w);
        assert!(
            !contains(x.next_down(), x.next_up(), w),
            "the case must defeat the neighbours of the rounded quotient"
        );
        let claim = w_claim(w, subject).expect("w claim");
        let n = &claim.evidence().numerical;
        assert_eq!(n.kind, NumericalKind::Enclosure);
        assert!(
            contains(n.lo, n.hi, w),
            "[{:e}, {:e}] misses {w}",
            n.lo,
            n.hi
        );
        for (text, lo, hi) in [
            ("3/10", 0.3_f64.next_down(), 0.3_f64.next_up()),
            ("1/2", 0.5_f64.next_down(), 0.5_f64.next_up()),
        ] {
            let w: Rational = text.parse().expect("w");
            assert_eq!(enclose(w), Ok((lo, hi)), "{text}");
            assert!(contains(lo, hi, w), "{text}");
        }
    }
}
