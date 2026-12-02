//! Stages for a durability question answered by refusal (BD-066.03, .04, .07; §39.11 stages 1, 2 and 4; owner
//! `fchem-claim`): parse the requirement file, run the MR47 screen and assemble the refusal's measurement plan. Keyed by
//! owner crate and stage name; no flagship names here (INV-WEDGE-01): the question, the plan and the register are data.
//!
//! - `requirement_parse`, inputs `[requirement file]`: `fchem_claim::refusal::requirement::Requirement::parse`;
//!   produces the canonical requirement text and its horizon.
//! - `mr47_refusal`, inputs `[requirement value, plan file]`: `fchem_claim::refusal::mr47::decide` gives the typed
//!   `{code, what, fix}` value, its fix assembled from the plan file. The stage then asks `fchem-admit`'s public
//!   evidence decisions (K-OBS, then K-PROMO; both deny-all at M0) to admit the claim the refusal is about
//!   (`mr47::refused_claim`), and records each typed denial in the value's provenance (ADR-118). An admission would be a
//!   positive authority reaching a refused question: the stage fails. The outcome is `Refused{code, decides: what}`,
//!   with no colour and a null `policy` (§56.0 carries a policy only beside a colour an admission minted); the
//!   fingerprint the denials were decided under is produced as `denial_policy`. A clear screen is `Evaluated` with
//!   nothing produced, which a journey that allows only the refusal judges red.
//! - `measurement_plan`, inputs `[requirement value, fix digest, plan file, register file]`: re-assembles the plan
//!   (`plan_assembly::assemble`), checks it against the register (`resolvable::check`) and against the refusal's fix
//!   digest, and produces the plan digest, the cited ids and the residual's citations. An unresolvable plan or one
//!   that differs from the refusal's fix fails the stage.
//!
//! The plan file is TOML (schema `fchem.journey-protocols.v2`): `[[protocol]]` entries (id, instrument, phase,
//! optional control), `[[step]]` entries (label, protocols, `cost_expected` and optional `cost_lo`/`cost_hi` as exact
//! rationals in strings) and `[[contingency]]` entries (after, if_observed, then). A step cites only declared
//! protocols, and each citation carries its entry's control. A missing range loads (the check rejects the plan).
//!
//! Green does NOT prove: anything about service life (a green refusal says only that the question was refused with a
//! well-formed plan), that the requirement file's horizon reflects its source text (it is screened as written), that
//! the cited cards would decide the question, or that the illustrative costs are right.

use fchem_admit::verifier::evidence::{
    ChainRoot, ChainStep, DatasetGrade, ObservationUse, ProvenanceChain,
};
use fchem_admit::{Admitter, DecisionKind, EvidenceRequest};
use fchem_claim::form::FchemCode;
use fchem_claim::refusal::mr47;
use fchem_claim::refusal::plan::{
    Contingency, CostBasis, CostEstimate, MeasureAction, ProtocolCitation, ProtocolId,
};
use fchem_claim::refusal::plan_assembly::{self, PlanDeclaration};
use fchem_claim::refusal::requirement::Requirement;
use fchem_claim::refusal::resolvable::{self, ProtocolRegister};
use fchem_claim::refusal::value::ConsumedDenial;
use fchem_formulation::Rational;

use super::StageOutcome;
use super::reach::{Consumed, Destination};
use super::runner::{Attempt, Execution, StageContext, StageImpl, StageReport, Value};
use crate::gauntlet::toml::{self, TableBlock, Value as Toml};
use crate::harness::log::b3;

/// The plan file's schema.
pub const PLAN_SCHEMA: &str = "fchem.journey-protocols.v2";

fn failed(error: String) -> Attempt {
    Attempt::Done(StageReport {
        outcome: StageOutcome::Failed { error },
        produced: Vec::new(),
        consumed: Vec::new(),
        spans: Vec::new(),
        colour: None,
        policy: None,
    })
}

fn consumed(op: &str, into: Destination) -> Consumed {
    Consumed {
        krate: if op.starts_with("fchem_admit") {
            "fchem-admit".into()
        } else {
            "fchem-claim".into()
        },
        operation: op.into(),
        into,
    }
}

fn str_entry<'a>(block: &'a TableBlock, key: &str) -> Option<&'a str> {
    block
        .entries
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| match v {
            Toml::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

fn need<'a>(block: &'a TableBlock, key: &str) -> Result<&'a str, String> {
    str_entry(block, key).ok_or_else(|| {
        format!(
            "line {}: `[[{}]]` needs a string `{key}`",
            block.line,
            block.path.join(".")
        )
    })
}

fn only(block: &TableBlock, allowed: &[&str]) -> Result<(), String> {
    match block
        .entries
        .iter()
        .find(|(k, _)| !allowed.contains(&k.as_str()))
    {
        Some((k, _)) => Err(format!(
            "line {}: `[[{}]]` has an unknown key `{k}`",
            block.line,
            block.path.join(".")
        )),
        None => Ok(()),
    }
}

fn rational(block: &TableBlock, key: &str) -> Result<Option<Rational>, String> {
    match block.entries.iter().find(|(k, _)| k == key) {
        None => Ok(None),
        Some((_, Toml::Str(s))) => s.parse().map(Some).map_err(|e| {
            format!(
                "line {}: `{key}` = `{s}` is not an exact rational: {e}",
                block.line
            )
        }),
        Some(_) => Err(format!(
            "line {}: `{key}` must be a rational written as a string",
            block.line
        )),
    }
}

/// Read a plan file into its declaration.
///
/// # Errors
/// A schema other than [`PLAN_SCHEMA`], an unknown table or key, a malformed id or rational, a repeated protocol, or
/// a step citing an undeclared protocol.
pub fn plan_declaration(text: &str) -> Result<PlanDeclaration, String> {
    let doc = toml::parse(text).map_err(|e| e.to_string())?;
    let root = |key: &str| {
        doc.root
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, v)| match v {
                Toml::Str(s) => Some(s.clone()),
                _ => None,
            })
    };
    if root("schema_version").as_deref() != Some(PLAN_SCHEMA) {
        return Err(format!(
            "the plan file's schema_version is not `{PLAN_SCHEMA}`"
        ));
    }
    if let Some((k, _)) = doc.root.iter().find(|(k, _)| {
        ![
            "schema_version",
            "journey_id",
            "register",
            "cost_unit",
            "cost_basis",
        ]
        .contains(&k.as_str())
    }) {
        return Err(format!("unknown root key `{k}`"));
    }
    let unit = root("cost_unit").ok_or("the plan file names no `cost_unit`")?;
    let basis = match root("cost_basis").as_deref() {
        Some("illustrative") => CostBasis::Illustrative,
        Some("declared") => CostBasis::Declared,
        other => {
            return Err(format!(
                "cost_basis {other:?} is neither illustrative nor declared"
            ));
        }
    };
    let mut protocols: Vec<(ProtocolId, Option<String>)> = Vec::new();
    let mut steps = Vec::new();
    let mut contingencies = Vec::new();
    for block in &doc.tables {
        let name = block.path.join(".");
        if !block.array {
            return Err(format!("line {}: unknown table `[{name}]`", block.line));
        }
        match name.as_str() {
            "protocol" => {
                only(block, &["id", "instrument", "phase", "control"])?;
                let id_text = need(block, "id")?;
                need(block, "instrument")?;
                need(block, "phase")?;
                let id = ProtocolId::parse(id_text).ok_or_else(|| {
                    format!("line {}: `{id_text}` is not a protocol id", block.line)
                })?;
                if protocols.iter().any(|(p, _)| *p == id) {
                    return Err(format!(
                        "line {}: `{id_text}` is declared twice",
                        block.line
                    ));
                }
                protocols.push((id, str_entry(block, "control").map(str::to_owned)));
            }
            "step" => {
                only(
                    block,
                    &["label", "protocols", "cost_expected", "cost_lo", "cost_hi"],
                )?;
                let label = need(block, "label")?.to_owned();
                let Some((_, Toml::Array(ids))) =
                    block.entries.iter().find(|(k, _)| k == "protocols")
                else {
                    return Err(format!(
                        "line {}: a step needs a `protocols` array",
                        block.line
                    ));
                };
                let mut cites = Vec::new();
                for v in ids {
                    let Toml::Str(text) = v else {
                        return Err(format!("line {}: protocol ids are strings", block.line));
                    };
                    let (id, control) = protocols
                        .iter()
                        .find(|(p, _)| p.as_str() == text)
                        .ok_or_else(|| {
                            format!(
                                "line {}: step `{label}` cites `{text}`, which no [[protocol]] entry declares",
                                block.line
                            )
                        })?;
                    cites.push(ProtocolCitation {
                        id: id.clone(),
                        control: control.clone(),
                    });
                }
                let expected = rational(block, "cost_expected")?
                    .ok_or_else(|| format!("line {}: a step needs `cost_expected`", block.line))?;
                let range = rational(block, "cost_lo")?.zip(rational(block, "cost_hi")?);
                steps.push(MeasureAction {
                    label,
                    protocols: cites,
                    cost: CostEstimate {
                        unit: unit.clone(),
                        expected,
                        range,
                        basis,
                    },
                });
            }
            "contingency" => {
                only(block, &["after", "if_observed", "then"])?;
                contingencies.push(Contingency {
                    after: need(block, "after")?.to_owned(),
                    if_observed: need(block, "if_observed")?.to_owned(),
                    then: need(block, "then")?.to_owned(),
                });
            }
            other => return Err(format!("line {}: unknown table `[[{other}]]`", block.line)),
        }
    }
    Ok(PlanDeclaration {
        steps,
        contingencies,
    })
}

fn text_value<'a>(ctx: &'a StageContext<'_>, key: &str) -> Result<&'a str, String> {
    match ctx.values.get(key) {
        Some(Value::Text(t) | Value::Id(t)) => Ok(t),
        Some(Value::Number { .. }) => Err(format!("`{key}` is a number, not text")),
        None => Err(format!("no value `{key}` from an earlier stage")),
    }
}

fn file_text<'a>(ctx: &'a StageContext<'_>, key: &str) -> Result<&'a str, String> {
    let bytes = ctx
        .file(key)
        .ok_or_else(|| format!("input file `{key}` is not among the stage's inputs"))?;
    std::str::from_utf8(bytes).map_err(|_| format!("`{key}` is not UTF-8"))
}

/// `fchem-claim` / `requirement_parse`.
pub struct RequirementParse;

impl StageImpl for RequirementParse {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        if ctx.checkpoint.checkpoint().is_err() {
            return failed("cancelled before the operation".into());
        }
        let [file] = ctx.inputs else {
            return failed(format!("expected one input, got {:?}", ctx.inputs));
        };
        let requirement = match file_text(ctx, file)
            .and_then(|t| Requirement::parse(t).map_err(|e| e.to_string()))
        {
            Ok(r) => r,
            Err(e) => return failed(e),
        };
        let parse = "fchem_claim::refusal::requirement::Requirement::parse";
        Attempt::Done(StageReport {
            outcome: StageOutcome::Evaluated,
            produced: vec![
                (
                    "parsed_requirement".into(),
                    Value::Text(requirement.render()),
                ),
                (
                    "requirement_horizon".into(),
                    Value::Text(requirement.horizon().render()),
                ),
            ],
            consumed: vec![
                consumed(parse, Destination::Quantity("parsed_requirement".into())),
                consumed(
                    "fchem_claim::refusal::requirement::Requirement::horizon",
                    Destination::Quantity("requirement_horizon".into()),
                ),
            ],
            spans: Vec::new(),
            colour: None,
            policy: None,
        })
    }
}

/// `fchem-claim` / `mr47_refusal`.
pub struct Mr47Refusal;

impl StageImpl for Mr47Refusal {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        if ctx.checkpoint.checkpoint().is_err() {
            return failed("cancelled before the operation".into());
        }
        let [requirement_key, plan_file] = ctx.inputs else {
            return failed(format!("expected two inputs, got {:?}", ctx.inputs));
        };
        let requirement = match text_value(ctx, requirement_key)
            .and_then(|t| Requirement::parse(t).map_err(|e| e.to_string()))
        {
            Ok(r) => r,
            Err(e) => return failed(e),
        };
        let declaration = match file_text(ctx, plan_file).and_then(plan_declaration) {
            Ok(d) => d,
            Err(e) => return failed(format!("{plan_file}: {e}")),
        };
        let mut value = match mr47::decide(&requirement, &declaration) {
            Ok(Some(v)) => v,
            Ok(None) => {
                return Attempt::Done(StageReport {
                    outcome: StageOutcome::Evaluated,
                    produced: Vec::new(),
                    consumed: Vec::new(),
                    spans: Vec::new(),
                    colour: None,
                    policy: None,
                });
            }
            Err(defect) => return failed(defect.to_string()),
        };
        let claim = match mr47::refused_claim(&requirement, &value) {
            Ok(c) => c,
            Err(e) => return failed(format!("the refused claim did not build: {e:?}")),
        };
        let admitter = Admitter::new();
        let mut denials = Vec::new();
        for kind in [DecisionKind::KObs, DecisionKind::KPromo] {
            let request = EvidenceRequest {
                kind,
                policy: admitter.policy(),
                proposed: None,
                claim: &claim,
                purpose: ObservationUse::Reference,
                chain: ProvenanceChain {
                    root: ChainRoot::RunReceipt,
                    steps: vec![ChainStep::ForwardPrediction],
                },
                grade: DatasetGrade::Unknown,
                regime: "use conditions of the requirement".into(),
                dataset: "none".into(),
                pooled_with: Vec::new(),
                cites: None,
            };
            match admitter.admit_evidence(&request) {
                Ok(_) => {
                    return failed(format!(
                        "fchem-admit {} admitted the claim of a refused question; a positive authority reached it",
                        kind.as_str()
                    ));
                }
                Err(refusal) => {
                    let Some(code) = FchemCode::parse(refusal.code.as_str()) else {
                        return failed(format!("uncatalogued denial: {refusal}"));
                    };
                    denials.push(format!("{} {}", kind.as_str(), code.as_str()));
                    value.consume_denial(ConsumedDenial {
                        by: "fchem-admit".into(),
                        decision: kind.as_str().into(),
                        code,
                        reason: refusal.reason.clone(),
                    });
                }
            }
        }
        let code = value.code().as_str().to_owned();
        let refusal = || Destination::Refusal(code.clone());
        Attempt::Done(StageReport {
            outcome: StageOutcome::Refused {
                code: code.clone(),
                decides: value.what().to_owned(),
            },
            produced: vec![
                (
                    "refusal_value_digest".into(),
                    Value::Id(b3(value.render().as_bytes())),
                ),
                (
                    "refusal_fix_digest".into(),
                    Value::Id(b3(value.fix().render().as_bytes())),
                ),
                ("admission_denial".into(), Value::Text(denials.join("; "))),
                ("denial_policy".into(), Value::Id(admitter.policy().b3())),
            ],
            consumed: vec![
                consumed("fchem_claim::refusal::mr47::decide", refusal()),
                consumed(
                    "fchem_claim::refusal::value::RefusalValue::render",
                    Destination::Quantity("refusal_value_digest".into()),
                ),
                consumed(
                    "fchem_claim::refusal::plan::EvidenceActionPlan::render",
                    Destination::Quantity("refusal_fix_digest".into()),
                ),
                consumed("fchem_admit::Admitter::admit_evidence", refusal()),
                consumed(
                    "fchem_admit::Admitter::admit_evidence",
                    Destination::Quantity("admission_denial".into()),
                ),
                consumed(
                    "fchem_admit::Admitter::policy",
                    Destination::Quantity("denial_policy".into()),
                ),
            ],
            spans: Vec::new(),
            colour: None,
            policy: None,
        })
    }
}

/// `fchem-claim` / `measurement_plan`.
pub struct MeasurementPlan;

impl StageImpl for MeasurementPlan {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        if ctx.checkpoint.checkpoint().is_err() {
            return failed("cancelled before the operation".into());
        }
        let [requirement_key, fix_key, plan_file, register_file] = ctx.inputs else {
            return failed(format!("expected four inputs, got {:?}", ctx.inputs));
        };
        let requirement = match text_value(ctx, requirement_key)
            .and_then(|t| Requirement::parse(t).map_err(|e| e.to_string()))
        {
            Ok(r) => r,
            Err(e) => return failed(e),
        };
        let fix_digest = match text_value(ctx, fix_key) {
            Ok(d) => d.to_owned(),
            Err(e) => return failed(e),
        };
        let declaration = match file_text(ctx, plan_file).and_then(plan_declaration) {
            Ok(d) => d,
            Err(e) => return failed(format!("{plan_file}: {e}")),
        };
        let register = match file_text(ctx, register_file)
            .and_then(|t| ProtocolRegister::parse(t).map_err(|e| e.to_string()))
        {
            Ok(r) => r,
            Err(e) => return failed(format!("{register_file}: {e}")),
        };
        let plan = plan_assembly::assemble(&declaration, &requirement);
        if let Err(defects) = resolvable::check(&plan, &register) {
            let list: Vec<String> = defects.iter().map(ToString::to_string).collect();
            return failed(format!("the fix is not resolvable: {}", list.join("; ")));
        }
        let digest = b3(plan.render().as_bytes());
        if digest != fix_digest {
            return failed(format!(
                "the assembled plan ({digest}) is not the refusal's fix ({fix_digest})"
            ));
        }
        let cited_ids = plan.cited();
        let cited: Vec<&str> = cited_ids.iter().map(ProtocolId::as_str).collect();
        let cited = cited.join(", ");
        let residual: Vec<&str> = plan.residual().iter().map(|u| u.cites.as_str()).collect();
        Attempt::Done(StageReport {
            outcome: StageOutcome::Evaluated,
            produced: vec![
                ("evidence_action_plan_digest".into(), Value::Id(digest)),
                ("cited_protocols".into(), Value::Text(cited)),
                ("plan_residual".into(), Value::Text(residual.join("; "))),
            ],
            consumed: vec![
                consumed(
                    "fchem_claim::refusal::plan_assembly::assemble",
                    Destination::Quantity("evidence_action_plan_digest".into()),
                ),
                consumed(
                    "fchem_claim::refusal::resolvable::check",
                    Destination::Quantity("cited_protocols".into()),
                ),
                consumed(
                    "fchem_claim::refusal::plan_assembly::residual",
                    Destination::Quantity("plan_residual".into()),
                ),
            ],
            spans: Vec::new(),
            colour: None,
            policy: None,
        })
    }
}
