//! Stage `stoichiometry` (BD-065.03; §39.11 stage 2 "Equivalents", §31.5, owner `fchem-formulation`): the exact
//! active-hydrogen equivalent balance and the isocyanate index the commanded dose achieves, each `Verified` only
//! through a K-VER admission.
//!
//! The stage recompiles the recipe (`fchem_formulation`, PU-CONV-1: eq OH = m·OHv/56 105, EW_NCO = 4 201.7/NCO %,
//! index = 100·eq NCO/eq(OH + water) when water is counted), checks its `FormulationId` against stage 1's, and submits
//! four model-free definitional claims to K-VER (`fchem_admit`): the balance and the index at the labelled nominals
//! (exact) and over the datasheet ranges (enclosures). K-VER recomputes each from the compiled recipe's own PU inputs
//! (`CompiledRecipe::pu_nominal`/`pu_range`) and admits it only when the claim states that recomputation, so a stage
//! that reported the target index, or any number not computed from the cards, is refused.
//!
//! Numbers are printed only under a `fchem-claims.json` row named in `recipe.toml` (`index_claims_row`,
//! `equivalents_claims_row`); with none, the runner withholds them and the stage is red (§37.3; BD-065.06's
//! fail-closed default).
//!
//! Every K-VER value the stage renders carries its conditional clause (BD-551.04/.06; G-ID-92): the produced
//! `stoichiometry_admission` text names, for each admitted quantity, the PU-CONV-1 table version and digest, its
//! predicate and its input claims (`fchem_admit::admit::render::conditional_clause`), so no journey output presents a
//! K-VER index as a verified batch value.
//!
//! Green does NOT prove: any real batch's OH number or NCO content (the cards are illustrative), the cure, or anything
//! downstream (stages 3–6 are M1).

use fchem_admit::MolarMassUnit;
use fchem_admit::admit::render::{SCOPE_NOTE, conditional_clause};
use fchem_admit::enclosure::{Definition, PuQuantity};
use fchem_formulation::{CompiledRecipe, PuRecipe, Rational, RationalInterval, Role, pu_constants};

use super::StageOutcome;
use super::identity::{self, NotIdentified};
use super::invalidation::EventRegister;
use super::reach::{Consumed, Destination};
use super::recipe::{Admitted, Rule, admit_under, definitional};
use super::runner::{Attempt, Execution, StageContext, StageImpl, StageReport, Value};

/// One quantity at the nominals (exact) and over the ranges (enclosure), each K-VER-admitted.
#[derive(Clone, Debug)]
pub struct Quantity {
    /// The exact value at the labelled nominals.
    pub nominal: Rational,
    /// The exact interval over the datasheet ranges.
    pub range: (Rational, Rational),
    /// The nominal claim's admission; read through [`Quantity::admitted_nominal`].
    admitted_nominal: Admitted,
    /// The range claim's admission; read through [`Quantity::admitted_range`].
    admitted_range: Admitted,
    /// What the nominal value is conditional on: table version, predicate and input claims (BD-551.04; G-ID-92).
    pub conditional_nominal: String,
    /// What the range value is conditional on.
    pub conditional_range: String,
}

impl Quantity {
    /// The nominal claim's admission (FW-56.03: read-only, so it can hold only what K-VER admitted).
    #[must_use]
    pub fn admitted_nominal(&self) -> &Admitted {
        &self.admitted_nominal
    }

    /// The range claim's admission.
    #[must_use]
    pub fn admitted_range(&self) -> &Admitted {
        &self.admitted_range
    }
}

/// The stage's result.
#[derive(Clone, Debug)]
pub struct Stoichiometry {
    /// The isocyanate slot and its commanded dose in grams.
    pub isocyanate: (String, Rational),
    /// Total active-hydrogen equivalents (the exact equivalent balance).
    pub equivalents: Quantity,
    /// The index `100 r` the commanded dose achieves.
    pub index: Quantity,
}

const RUNG: &str = "fchem-formulation PU-CONV-1 exact equivalents";
const ESTIMATOR: &str = "fchem:pu-conv-1";

fn failed(why: impl Into<String>) -> NotIdentified {
    NotIdentified::Failed(why.into())
}

fn point(i: RationalInterval, what: &str) -> Result<Rational, NotIdentified> {
    if i.lo() == i.hi() {
        Ok(i.lo())
    } else {
        Err(failed(format!(
            "{what} at the nominals is not a point: [{}, {}]",
            i.lo(),
            i.hi()
        )))
    }
}

fn admitted(
    pu: &PuRecipe,
    quantity: PuQuantity,
    value: Rational,
    key: &str,
    subject: [u8; 32],
    run: [u8; 32],
    events: &EventRegister,
) -> Result<Admitted, NotIdentified> {
    let definition = Definition::PuStoichiometry {
        recipe: Box::new(pu.clone()),
        quantity,
    };
    let rule = Rule {
        key,
        estimator: ESTIMATOR,
        rung: RUNG,
    };
    let claim = definitional(&definition, value, &rule, subject, run)?;
    admit_under(&claim, &definition, events)
}

/// The conditional clause of the K-VER recomputation of `quantity` over `pu` (BD-551.04): what an admitted value of it
/// is conditional on.
fn conditions(pu: &PuRecipe, quantity: PuQuantity) -> Result<String, NotIdentified> {
    let definition = Definition::PuStoichiometry {
        recipe: Box::new(pu.clone()),
        quantity,
    };
    definition
        .recompute()
        .map(|r| conditional_clause(&r.proposition))
        .map_err(|e| NotIdentified::Refused {
            by: "fchem-admit",
            code: e.code.as_str().to_owned(),
            decides: e.to_string(),
        })
}

/// The exact balance and index of `compiled`, each admitted through K-VER, for design `subject` and run `run`.
///
/// # Errors
/// No target index or no single isocyanate slot (`Failed`); a K-VER refusal (`Refused` by `fchem-admit`).
pub fn stoichiometry(
    compiled: &CompiledRecipe,
    subject: [u8; 32],
    run: [u8; 32],
) -> Result<Stoichiometry, NotIdentified> {
    stoichiometry_under(compiled, subject, run, &EventRegister::new())
}

// The journey publishes one conditional statement covering all four admissions. A withdrawn
// receipt invalidates that statement even when the other three values still recompute.
fn stoichiometry_under(
    compiled: &CompiledRecipe,
    subject: [u8; 32],
    run: [u8; 32],
    events: &EventRegister,
) -> Result<Stoichiometry, NotIdentified> {
    let spec = &compiled.spec;
    let isos: Vec<&String> = spec
        .slots()
        .iter()
        .filter(|(_, s)| s.role() == Role::Isocyanate)
        .map(|(n, _)| n)
        .collect();
    let [iso] = isos.as_slice() else {
        return Err(failed(format!(
            "the recipe has {} isocyanate slots; the index needs one",
            isos.len()
        )));
    };
    let dose = *spec
        .amounts()
        .get(*iso)
        .ok_or_else(|| failed(format!("isocyanate slot `{iso}` has no amount")))?;
    let need = "the recipe declares no target_index, so no PU balance";
    let (pu_n, pu_r) = match (&compiled.pu_nominal, &compiled.pu_range) {
        (Some(n), Some(r)) => (n, r),
        _ => return Err(failed(need)),
    };
    let (bal_n, bal_r) = match (&compiled.balance_nominal, &compiled.balance_range) {
        (Some(n), Some(r)) => (n, r),
        _ => return Err(failed(need)),
    };
    let (idx_n, idx_r) = match (
        &compiled.achieved_index_nominal,
        &compiled.achieved_index_range,
    ) {
        (Some(n), Some(r)) => (n.value, r.value),
        _ => return Err(failed(need)),
    };
    let eq_n = point(bal_n.total_active_h_equivalents, "the active-H balance")?;
    let eq_r = bal_r.total_active_h_equivalents;
    let index_n = point(idx_n, "the achieved index")?;
    let index_q = || PuQuantity::Index {
        isocyanate_mass_g: dose,
    };
    Ok(Stoichiometry {
        isocyanate: ((*iso).clone(), dose),
        equivalents: Quantity {
            nominal: eq_n,
            range: (eq_r.lo(), eq_r.hi()),
            admitted_nominal: admitted(
                pu_n,
                PuQuantity::ActiveHEquivalents,
                eq_n,
                "stoichiometry.active-h-equivalents",
                subject,
                run,
                events,
            )?,
            admitted_range: admitted(
                pu_r,
                PuQuantity::ActiveHEquivalents,
                eq_r.lo(),
                "stoichiometry.active-h-equivalents.range",
                subject,
                run,
                events,
            )?,
            conditional_nominal: conditions(pu_n, PuQuantity::ActiveHEquivalents)?,
            conditional_range: conditions(pu_r, PuQuantity::ActiveHEquivalents)?,
        },
        index: Quantity {
            nominal: index_n,
            range: (idx_r.lo(), idx_r.hi()),
            admitted_nominal: admitted(
                pu_n,
                index_q(),
                index_n,
                "stoichiometry.isocyanate-index",
                subject,
                run,
                events,
            )?,
            admitted_range: admitted(
                pu_r,
                index_q(),
                idx_r.lo(),
                "stoichiometry.isocyanate-index.range",
                subject,
                run,
                events,
            )?,
            conditional_nominal: conditions(pu_n, index_q())?,
            conditional_range: conditions(pu_r, index_q())?,
        },
    })
}

/// Check a reported index against the cards (BD-065.05's no-stub arm, by value): submit `reported` as the nominal
/// index claim to K-VER, which recomputes it from `compiled`'s PU inputs and the commanded dose. An index echoed from
/// the target (or any number the cards do not give) is refused.
///
/// # Errors
/// K-VER's refusal (`Refused` by `fchem-admit`), or a recipe with no index (`Failed`).
pub fn check_reported(
    compiled: &CompiledRecipe,
    reported: Rational,
) -> Result<Admitted, NotIdentified> {
    let pu = compiled
        .pu_nominal
        .as_ref()
        .ok_or_else(|| failed("the recipe declares no target_index"))?;
    let iso = compiled
        .spec
        .slots()
        .iter()
        .find(|(_, s)| s.role() == Role::Isocyanate)
        .map(|(n, _)| n)
        .ok_or_else(|| failed("the recipe has no isocyanate slot"))?;
    let dose = *compiled
        .spec
        .amounts()
        .get(iso)
        .ok_or_else(|| failed("no isocyanate amount"))?;
    let subject = compiled.spec.id().content_hash().0;
    admitted(
        pu,
        PuQuantity::Index {
            isocyanate_mass_g: dose,
        },
        reported,
        "stoichiometry.isocyanate-index",
        subject,
        [0; 32],
        &EventRegister::new(),
    )
}

/// The `fchem-claims.json` rows `recipe.toml` names for the index and the balance (`None` when it names none).
fn rows(recipe_toml: &[u8]) -> Result<(Option<String>, Option<String>), String> {
    let read_row = |field: &str, expected: &str| -> Result<Option<String>, String> {
        let row = super::cards::root_string(recipe_toml, "recipe.toml", field)?;
        if let Some(actual) = &row
            && actual != expected
        {
            return Err(format!(
                "recipe.toml: {field} must name {expected}, found {actual}"
            ));
        }
        Ok(row)
    };
    Ok((
        read_row(
            "index_claims_row",
            "formulation/sr0-pu-conv-1/commanded-isocyanate-index",
        )?,
        read_row(
            "equivalents_claims_row",
            "formulation/sr0-pu-conv-1/active-hydrogen-equivalents",
        )?,
    ))
}

/// The stage adapter.
pub struct StoichiometryStage;

impl StoichiometryStage {
    fn evaluate(
        ctx: &StageContext<'_>,
    ) -> Result<(Stoichiometry, Option<String>, Option<String>, bool), NotIdentified> {
        let profile = identity::profile(ctx)?;
        let (index, compiled) = identity::compile(&|p| ctx.file(p), profile)?;
        let id = compiled.spec.id();
        match ctx.values.get("formulation_id") {
            Some(v) if v.text() == id.display() => {}
            other => {
                return Err(failed(format!(
                    "the recipe compiles to {} but stage `identity` gave {:?}",
                    id.display(),
                    other.map(Value::text)
                )));
            }
        }
        let run = fs_blake3::hash_bytes(ctx.file(&index.recipe).unwrap_or_default()).0;
        // When water participates in the PU balance, admit PU-CONV-1's water molar mass (18.015 g/mol)
        // against CIAAW 2024's exact H2O molar-mass enclosure through K-VER (fchem-formula +
        // fchem-elements + independent clean-room second checker fchem-xcheck; BD-068.12).
        let water_checked = if compiled
            .pu_nominal
            .as_ref()
            .is_some_and(|p| p.water_g.is_some())
        {
            let water_def = Definition::MolarMass {
                formula: "H2O".into(),
                unit: MolarMassUnit::GramPerMole,
            };
            let recomputed = water_def.recompute().map_err(|e| NotIdentified::Refused {
                by: "fchem-admit",
                code: e.code.as_str().to_owned(),
                decides: e.to_string(),
            })?;
            let m_h2o = pu_constants()
                .map_err(|e| failed(format!("PU-CONV-1 constants: {e}")))?
                .m_h2o;
            if m_h2o < recomputed.exact.lo() || m_h2o > recomputed.exact.hi() {
                return Err(failed(format!(
                    "PU-CONV-1 M(H2O) = {m_h2o} g/mol falls outside CIAAW enclosure [{}, {}]",
                    recomputed.exact.lo(),
                    recomputed.exact.hi()
                )));
            }
            let water_claim = definitional(
                &water_def,
                m_h2o,
                &Rule {
                    key: "stoichiometry.water-molar-mass",
                    estimator: "fchem:ciaaw-2024",
                    rung: RUNG,
                },
                id.content_hash().0,
                run,
            )?;
            let water_admitted = admit_under(&water_claim, &water_def, ctx.events)?;
            if water_admitted.effective_passes() < 2 || !water_admitted.xcheck_passed() {
                return Err(failed(format!(
                    "H2O molar-mass K-VER admission lacked independent fchem-xcheck verification (effective_passes={}, xcheck_passed={})",
                    water_admitted.effective_passes(),
                    water_admitted.xcheck_passed()
                )));
            }
            true
        } else {
            false
        };
        let s = stoichiometry_under(&compiled, id.content_hash().0, run, ctx.events)?;
        let (index_row, eq_row) =
            rows(ctx.file("recipe.toml").unwrap_or_default()).map_err(NotIdentified::Failed)?;
        Ok((s, index_row, eq_row, water_checked))
    }
}

impl StageImpl for StoichiometryStage {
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
        let into = |key: &str, op: &str, krate: &str| Consumed {
            krate: krate.into(),
            operation: op.into(),
            into: Destination::Quantity(key.into()),
        };
        let report = match Self::evaluate(ctx) {
            Ok((s, index_row, eq_row, water_checked)) => {
                let mut consumed = vec![
                    into(
                        "stoichiometry_admission",
                        "fchem_runtime::Checkpoint::checkpoint",
                        "fchem-runtime",
                    ),
                    into(
                        "nco_oh_index",
                        "fchem_formulation::achieved_index (CompiledRecipe)",
                        "fchem-formulation",
                    ),
                    into(
                        "nco_oh_index",
                        "fchem_admit::Admitter::admit_kver",
                        "fchem-admit",
                    ),
                    into(
                        "exact_equivalents_balance",
                        "fchem_formulation::compile_pu (CompiledRecipe)",
                        "fchem-formulation",
                    ),
                    into(
                        "exact_equivalents_balance",
                        "fchem_admit::Admitter::admit_kver",
                        "fchem-admit",
                    ),
                ];
                // The ratchet matches exact produced values, never substrings in display text.
                let receipts = [
                    ("kver_receipt", &s.index.admitted_nominal),
                    ("index_range_receipt", &s.index.admitted_range),
                    ("balance_receipt", &s.equivalents.admitted_nominal),
                    ("balance_range_receipt", &s.equivalents.admitted_range),
                ];
                for (key, _) in receipts {
                    consumed.push(into(key, "fchem_admit::Admitter::record", "fchem-admit"));
                }
                if water_checked {
                    consumed.push(into(
                        "stoichiometry_admission",
                        "fchem_formula::Formula::parse (H2O via K-VER)",
                        "fchem-formula",
                    ));
                    consumed.push(into(
                        "stoichiometry_admission",
                        "fchem_elements::molar_mass::molar_mass (H2O via K-VER)",
                        "fchem-elements",
                    ));
                    consumed.push(into(
                        "stoichiometry_admission",
                        "fchem_xcheck::enclosure (H2O independent check via K-VER)",
                        "fchem-xcheck",
                    ));
                }
                let mut produced = vec![
                    (
                        "nco_oh_index".into(),
                        Value::Number {
                            text: s.index.nominal.to_string(),
                            claims_row: index_row,
                        },
                    ),
                    (
                        "exact_equivalents_balance".into(),
                        Value::Number {
                            text: s.equivalents.nominal.to_string(),
                            claims_row: eq_row,
                        },
                    ),
                    (
                        "stoichiometry_admission".into(),
                        Value::Text(format!(
                            "index and active-H balance of the commanded `{}` dose, at the nominals ({}) and over \
                                 the datasheet ranges ({}), each Verified through K-VER under PU-CONV-1; receipts \
                                 {}, {}, {}, {}; index at the nominals: {}; index over the ranges: {}; balance at the \
                                 nominals: {}; balance over the ranges: {}; {SCOPE_NOTE}",
                            s.isocyanate.0,
                            s.index.admitted_nominal.semantics(),
                            s.index.admitted_range.semantics(),
                            s.index.admitted_nominal.receipt(),
                            s.index.admitted_range.receipt(),
                            s.equivalents.admitted_nominal.receipt(),
                            s.equivalents.admitted_range.receipt(),
                            s.index.conditional_nominal,
                            s.index.conditional_range,
                            s.equivalents.conditional_nominal,
                            s.equivalents.conditional_range
                        )),
                    ),
                ];
                produced.extend(receipts.map(|(key, admission)| {
                    (key.to_owned(), Value::Id(admission.receipt().to_owned()))
                }));
                StageReport {
                    outcome: StageOutcome::Evaluated,
                    produced,
                    consumed,
                    spans: Vec::new(),
                    colour: Some(s.index.admitted_nominal.colour().into()),
                    policy: Some(s.index.admitted_nominal.policy().to_owned()),
                }
            }
            Err(NotIdentified::Refused { by, code, decides }) => StageReport {
                outcome: StageOutcome::Refused {
                    code: code.clone(),
                    decides,
                },
                produced: Vec::new(),
                consumed: vec![Consumed {
                    krate: by.into(),
                    operation: if by == "fchem-admit" {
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
            Err(NotIdentified::Failed(error)) => StageReport {
                outcome: StageOutcome::Failed { error },
                produced: Vec::new(),
                consumed: Vec::new(),
                spans: Vec::new(),
                colour: None,
                policy: None,
            },
        };
        Attempt::Done(report)
    }
}
