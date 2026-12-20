//! Stage `recipe` (BD-067.04; §38.8 stage 3, owner `fchem-formulation`): the capsule's exact mass fraction on the
//! declared mass basis, coloured `Verified` only from a K-VER receipt (BD-050; D-005).
//!
//! The stage recompiles the profile's recipe (the same `fchem_formulation` operation stage 2 ran), checks its
//! `FormulationId` against stage 2's, and reads `w` for the one `pcm_capsule` slot from the exact `feed` simplex. A pphp
//! entry basis is a ratio basis, never a mass basis (§31.1), so it fails. `w` must equal `recipe.toml`'s declared
//! `w_pcm_rational` exactly. It then states `w` as a `Computed`, definitional, `Absolute`, model-free claim whose
//! certificate is K-VER's own recomputation of `Definition::SimplexFraction` over the commanded amounts, and submits
//! it to `fchem_admit::Admitter::admit_kver`. Only an admission whose admitted colour is `Verified` with a stored
//! receipt colours the output `Verified`; the log line carries that admission's policy fingerprint. A recipe refusal
//! (`FCHEM-NUM-OVERFLOW` for `i128` overflow, never rounded) or a K-VER refusal is the stage's typed `Refused`.
//!
//! BD-068.08: when a registered invalidation event revokes the K-VER receipt the admission stored ([`admit_under`]),
//! the adapter revokes that receipt in its admitter and re-resolves the handle (§7.3); the admitter refuses
//! `FCHEM-CLM-NO-ADMISSION` (`revoked`), and the stage refuses with that code, naming the event, instead of colouring
//! its output `Verified`.
//!
//! The component row names the commanded capsule fraction. Closure alone cannot identify a particular fraction.
//! A verified fraction of the commanded feed gives no evidence about the composite's physical state.

use fchem_admit::enclosure::Definition;
use fchem_admit::{Admitter, KVerRequest, Query};
use fchem_claim::claim::{ClaimSubject, MaturityLevel, QuantityKind, SubjectRef};
use fchem_claim::form::ClaimForm;
use fchem_claim::origin::ModelSource;
use fchem_claim::refs::{CandidateDesignRef, RunReceiptRef, RungId};
use fchem_claim::{ChemClaim, ClaimKey, ClaimParts, EstimatedDeclaration};
use fchem_formulation::{BasisDecl, CompiledRecipe, Rational, Role};
use fs_evidence::{
    Color, Evidence, ModelEvidence, NumericalCertificate, ProvenanceHash, SensitivitySummary,
    StatisticalCertificate, ValidityDomain,
};

use super::StageOutcome;
use super::identity::{self, NotIdentified};
use super::invalidation::EventRegister;
use super::reach::{Consumed, Destination};
use super::runner::{Attempt, Execution, StageContext, StageImpl, StageReport, Value};

/// The capsule fraction on the declared mass basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fraction {
    /// The capsule slot.
    pub slot: String,
    /// Its exact fraction of the feed simplex.
    pub w: Rational,
    /// The declared entry basis (`mass_fraction` or `mass_grams`).
    pub basis: &'static str,
}

/// What K-VER admitted. Only [`admit_under`] builds one, from an admission K-VER made and a receipt it stored, so
/// the fields are private and read through getters (FW-56.03: a status is derived, never assigned).
#[derive(Clone, Debug, PartialEq)]
pub struct Admitted {
    colour: &'static str,
    policy: String,
    receipt: String,
    lo: f64,
    hi: f64,
    semantics: &'static str,
    effective_passes: usize,
    xcheck_passed: bool,
}

impl Admitted {
    /// The admitted colour's name (`Verified`).
    #[must_use]
    pub fn colour(&self) -> &'static str {
        self.colour
    }

    /// The admission policy fingerprint, `b3:<hex64>`.
    #[must_use]
    pub fn policy(&self) -> &str {
        &self.policy
    }

    /// The K-VER admission receipt id the admitter stored.
    #[must_use]
    pub fn receipt(&self) -> &str {
        &self.receipt
    }

    /// The admitted interval's lower end.
    #[must_use]
    pub fn lo(&self) -> f64 {
        self.lo
    }

    /// The admitted interval's upper end.
    #[must_use]
    pub fn hi(&self) -> f64 {
        self.hi
    }

    /// K-VER's §45.5 numerical semantics of the recomputation: `ExactValue` (bound provenance `Proof`) for an exact
    /// point, `CertifiedEnclosure` (`VerifiedInterval`) for an interval (rule 3; PD-483).
    #[must_use]
    pub fn semantics(&self) -> &'static str {
        self.semantics
    }

    /// Maximum number of mutually independent passing K-VER checks stored on the receipt (FW-58.04).
    #[must_use]
    pub fn effective_passes(&self) -> usize {
        self.effective_passes
    }

    /// Whether `fchem-xcheck` independently verified the exact endpoints on this admission (BD-068.12).
    #[must_use]
    pub fn xcheck_passed(&self) -> bool {
        self.xcheck_passed
    }
}

/// The capsule's exact fraction on the declared mass basis, checked against the declared value.
///
/// # Errors
/// A pphp basis, not exactly one capsule slot, or a fraction other than the declared one: `Failed`.
pub fn fraction(compiled: &CompiledRecipe, declared: Rational) -> Result<Fraction, NotIdentified> {
    let spec = &compiled.spec;
    let basis = match spec.entry_basis() {
        BasisDecl::MassFraction => "mass_fraction",
        BasisDecl::MassGrams => "mass_grams",
        BasisDecl::Pphp { .. } => {
            return Err(NotIdentified::Failed(
                "the recipe is entered pphp, a ratio basis; w_pcm needs a declared mass basis (§31.1)".into(),
            ));
        }
    };
    let capsules: Vec<&String> = spec
        .slots()
        .iter()
        .filter(|(_, s)| s.role() == Role::PcmCapsule)
        .map(|(name, _)| name)
        .collect();
    let [slot] = capsules.as_slice() else {
        return Err(NotIdentified::Failed(format!(
            "the recipe has {} pcm_capsule slots; w_pcm needs exactly one",
            capsules.len()
        )));
    };
    let w = spec
        .basis("feed")
        .and_then(|feed| feed.fractions().get(*slot).copied())
        .ok_or_else(|| NotIdentified::Failed(format!("the feed simplex has no slot `{slot}`")))?;
    if w != declared {
        return Err(NotIdentified::Failed(format!(
            "the recipe gives w = {w} but recipe.toml declares w_pcm_rational = {declared}"
        )));
    }
    Ok(Fraction {
        slot: (*slot).clone(),
        w,
        basis,
    })
}

/// The model-free definitional claim stating `w` with K-VER's recomputed certificate, for `subject`.
///
/// # Errors
/// The definition does not recompute (a K-VER refusal), or the claim does not construct.
pub fn claim(
    definition: &Definition,
    w: Rational,
    subject: [u8; 32],
    run: [u8; 32],
) -> Result<ChemClaim<Rational>, NotIdentified> {
    definitional(
        definition,
        w,
        &Rule {
            key: "recipe.capsule-mass-fraction",
            estimator: "fchem:exact-simplex",
            rung: "fchem-formulation SR0 exact simplex",
        },
        subject,
        run,
    )
}

/// What a definitional claim is: its key, its declared estimator and the rung it is computed by.
#[derive(Clone, Copy, Debug)]
pub struct Rule<'a> {
    /// The claim key.
    pub key: &'a str,
    /// The declared `Estimated` estimator (dispersion 0: exact arithmetic adds no spread).
    pub estimator: &'a str,
    /// The text whose BLAKE3 is the computing rung's id.
    pub rung: &'a str,
}

/// A model-free definitional claim of `value` under `rule`, carrying K-VER's recomputed certificate (`exact` when
/// the recomputation is one `f64`, else its outward enclosure); K-VER admits it only if the certificate is its own.
///
/// # Errors
/// The definition does not recompute (a K-VER refusal), or the claim does not construct.
pub fn definitional(
    definition: &Definition,
    value: Rational,
    rule: &Rule<'_>,
    subject: [u8; 32],
    run: [u8; 32],
) -> Result<ChemClaim<Rational>, NotIdentified> {
    let refused = |e: fchem_admit::Refusal| NotIdentified::Refused {
        by: "fchem-admit",
        code: e.code.as_str().to_owned(),
        decides: e.to_string(),
    };
    let r = definition.recompute().map_err(refused)?;
    let numerical = if r.lo.to_bits() == r.hi.to_bits() {
        NumericalCertificate::exact(r.lo)
    } else {
        NumericalCertificate::enclosure(r.lo, r.hi)
    };
    let evidence = Evidence {
        value,
        qoi: r.lo,
        numerical,
        statistical: StatisticalCertificate::None,
        model: ModelEvidence {
            cards: Vec::new(),
            assumptions: Vec::new(),
            validity: ValidityDomain::unconstrained(),
            discrepancy_rel: 0.0,
            in_domain: true,
        },
        sensitivity: SensitivitySummary::default(),
        provenance: ProvenanceHash(u64::from_le_bytes([
            run[0], run[1], run[2], run[3], run[4], run[5], run[6], run[7],
        ])),
        adjoint_ref: None,
    };
    let declared = EstimatedDeclaration::new(Color::Estimated {
        estimator: rule.estimator.into(),
        dispersion: 0.0,
    })
    .map_err(|e| NotIdentified::Failed(format!("declaration: {e}")))?;
    let key = ClaimKey::new(rule.key)
        .ok_or_else(|| NotIdentified::Failed(format!("claim key `{}`", rule.key)))?;
    Ok(ChemClaim::computed(
        ClaimParts {
            key,
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(subject)),
                checkpoint: None,
            },
            evidence,
            form: ClaimForm::Absolute,
            quantity: QuantityKind::Definitional,
            provider_level: MaturityLevel::L2,
        },
        ModelSource::Rung(RungId::from_full_bytes(
            fs_blake3::hash_bytes(rule.rung.as_bytes()).0,
        )),
        RunReceiptRef::from_full_bytes(run),
        declared,
    ))
}

/// Submit `claim` for `definition` to K-VER; `Verified` only from an admission with a stored receipt.
///
/// # Errors
/// A K-VER refusal is `Refused` with its code; an admission that is not `Verified`, or has no stored receipt, `Failed`.
pub fn admit(
    claim: &ChemClaim<Rational>,
    definition: &Definition,
) -> Result<Admitted, NotIdentified> {
    admit_under(claim, definition, &EventRegister::new())
}

/// [`admit`] under the registered invalidation events (BD-068.08; §7.3): when a registered revocation targets the
/// K-VER receipt the admission stored, the receipt is revoked and the handle re-resolved, which refuses
/// `FCHEM-CLM-NO-ADMISSION`; the refusal names the event, its kind, what it superseded and its recorded attribution
/// (never an authenticated signature, OPEN-OWN-100).
///
/// # Errors
/// [`admit`]'s, and the revocation's `FCHEM-CLM-NO-ADMISSION` refusal.
pub fn admit_under(
    claim: &ChemClaim<Rational>,
    definition: &Definition,
    events: &EventRegister,
) -> Result<Admitted, NotIdentified> {
    let semantics = definition
        .recompute()
        .map_err(|e| NotIdentified::Refused {
            by: "fchem-admit",
            code: e.code.as_str().to_owned(),
            decides: e.to_string(),
        })?
        .semantics
        .as_str();
    let mut admitter = Admitter::new();
    let request = KVerRequest::new(claim, definition, admitter.policy());
    let admission = admitter
        .admit_kver(&request)
        .map_err(|e| NotIdentified::Refused {
            by: "fchem-admit",
            code: e.code.as_str().to_owned(),
            decides: e.to_string(),
        })?;
    let (lo, hi) = match admission.colour().admitted_color() {
        Color::Verified { lo, hi } => (*lo, *hi),
        other => {
            return Err(NotIdentified::Failed(format!(
                "K-VER admitted {other:?}, not Verified"
            )));
        }
    };
    let receipt = admission.handle().receipt();
    let Some(record) = admitter.record(receipt) else {
        return Err(NotIdentified::Failed(
            "K-VER returned an admission with no stored receipt".into(),
        ));
    };
    let effective_passes = record.effective_passes();
    let xcheck_passed = record.independent_checks().iter().any(|c| {
        c.checker == "fchem-xcheck"
            && c.outcome == fchem_admit::admit::checks::CheckOutcome::Passed
    });
    let receipt_id = receipt.display();
    if let Some((event_id, event)) = events.revoking(&receipt_id).next() {
        if !admitter.revoke(receipt) {
            return Err(NotIdentified::Failed(format!(
                "K-VER receipt {receipt_id} was not active when event {event_id} revoked it"
            )));
        }
        let query = Query::matching(admission.handle().scope());
        return match admitter.resolve(admission.handle(), claim, &query) {
            Err(refusal) => {
                let who = event.attribution();
                Err(NotIdentified::Refused {
                    by: "fchem-admit",
                    code: refusal.code.as_str().to_owned(),
                    decides: format!(
                        "registered invalidation event {event_id} ({}, version {}) revokes K-VER receipt                          {receipt_id}; superseded {}; {}: author {}, reviewer {}, rationale {:?}; {refusal}",
                        event.kind.as_str(),
                        event.version,
                        event.superseded.as_deref().unwrap_or("nothing named"),
                        who.reading(),
                        who.author,
                        who.reviewer,
                        who.rationale
                    ),
                })
            }
            Ok(_) => Err(NotIdentified::Failed(format!(
                "receipt {receipt_id} still resolves after event {event_id} revoked it"
            ))),
        };
    }
    Ok(Admitted {
        colour: "Verified",
        policy: admitter.policy().b3(),
        receipt: receipt.display(),
        lo,
        hi,
        semantics,
        effective_passes,
        xcheck_passed,
    })
}

/// `FCHEM-CLM-NO-ADMISSION`: the code a re-resolved, revoked K-VER receipt refuses with (§7.3).
pub const NO_ADMISSION: &str = "FCHEM-CLM-NO-ADMISSION";

/// The stage adapter.
pub struct Recipe;

impl Recipe {
    fn evaluate(ctx: &StageContext<'_>) -> Result<(Fraction, Admitted, String), NotIdentified> {
        let profile = identity::profile(ctx)?;
        let (index, compiled) = identity::compile(&|p| ctx.file(p), profile)?;
        let id = compiled.spec.id();
        match ctx.values.get("formulation_id") {
            Some(v) if v.text() == id.display() => {}
            other => {
                return Err(NotIdentified::Failed(format!(
                    "the recipe compiles to {} but stage `identity` gave {:?}",
                    id.display(),
                    other.map(Value::text)
                )));
            }
        }
        let declared = index.w_pcm.ok_or_else(|| {
            NotIdentified::Failed("recipe.toml declares no w_pcm_rational".into())
        })?;
        let row = index.claims_row.ok_or_else(|| {
            NotIdentified::Failed("recipe.toml declares no w_pcm_claims_row".into())
        })?;
        const ROW: &str = "formulation/sr0-exact-simplex/pcm-capsule-feed-mass-fraction";
        if row != ROW {
            return Err(NotIdentified::Failed(format!(
                "recipe.toml: w_pcm_claims_row must name {ROW}, found {row}"
            )));
        }
        let f = fraction(&compiled, declared)?;
        let definition = Definition::SimplexFraction {
            masses: compiled.spec.amounts().clone(),
            slot: f.slot.clone(),
        };
        let run = fs_blake3::hash_bytes(ctx.file(&index.recipe).unwrap_or_default()).0;
        let claim = claim(&definition, f.w, id.content_hash().0, run)?;
        let admitted = admit_under(&claim, &definition, ctx.events)?;
        Ok((f, admitted, row))
    }
}

impl StageImpl for Recipe {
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
            Ok((f, admitted, row)) => StageReport {
                outcome: StageOutcome::Evaluated,
                produced: vec![
                    (
                        "w_pcm".into(),
                        Value::Number {
                            text: f.w.to_string(),
                            claims_row: Some(row),
                        },
                    ),
                    (
                        "mass_basis".into(),
                        Value::Text(format!(
                            "{} (declared entry basis); w is slot `{}`'s fraction of the exact feed simplex",
                            f.basis, f.slot
                        )),
                    ),
                    ("kver_receipt".into(), Value::Id(admitted.receipt.clone())),
                ],
                consumed: vec![
                    Consumed {
                        krate: "fchem-runtime".into(),
                        operation: "fchem_runtime::Checkpoint::checkpoint".into(),
                        into: Destination::Quantity("w_pcm".into()),
                    },
                    Consumed {
                        krate: "fchem-formulation".into(),
                        operation: "fchem_formulation::FormulationSpec::basis (exact feed simplex)"
                            .into(),
                        into: Destination::Quantity("w_pcm".into()),
                    },
                    Consumed {
                        krate: "fchem-admit".into(),
                        operation: "fchem_admit::Admitter::admit_kver".into(),
                        into: Destination::Quantity("w_pcm".into()),
                    },
                    Consumed {
                        krate: "fchem-admit".into(),
                        operation: "fchem_admit::Admitter::record".into(),
                        into: Destination::Quantity("kver_receipt".into()),
                    },
                ],
                spans: Vec::new(),
                colour: Some(admitted.colour.into()),
                policy: Some(admitted.policy),
            },
            Err(NotIdentified::Refused { by, code, decides }) => StageReport {
                outcome: StageOutcome::Refused {
                    code: code.clone(),
                    decides,
                },
                produced: Vec::new(),
                consumed: vec![Consumed {
                    krate: by.into(),
                    operation: if by == "fchem-admit" && code == NO_ADMISSION {
                        "fchem_admit::Admitter::resolve (revoked receipt, BD-068.08)".into()
                    } else if by == "fchem-admit" {
                        "fchem_admit::Admitter::admit_kver".into()
                    } else {
                        "fchem_formulation::RecipeDecl::compile".into()
                    },
                    into: Destination::Refusal(code),
                }],
                spans: Vec::new(),
                colour: None,
                policy: None,
            },
            Err(NotIdentified::Failed(error)) => super::runner::failed(&error),
        };
        Attempt::Done(report)
    }
}
