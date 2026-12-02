//! Stage adapters: each runs one named public operation of an owner crate and declares what it consumed
//! (BD-064.04, ADR-118). The library is keyed by `(owner crate, stage name)`, both data from `journey.toml`; no adapter
//! names a flagship (INV-WEDGE-01). Journey contents (the stages of the maintained journeys) are BD-065–BD-067's and
//! register their adapters here when they land; at M0 the library holds the generic adapters below.
//!
//! - `fchem-claim` / `origin-class`: builds a `Computed` [`ClaimOrigin`] whose rung and run references are BLAKE3
//!   digests of the stage's two input files, and produces `origin_class` from `ClaimOrigin::class`.
//! - `fchem-packs` / `pack-role-check`: reads a pack role from its first input file, builds the same origin from the
//!   other two, and runs `fchem_packs::lint::check_role`. A refusal with a catalogued §29.6 code is the stage's typed
//!   `Refused` outcome; an uncatalogued refusal is `Failed` (a code is never invented); an admitted role produces
//!   `admitted_role`.
//!
//! Green does NOT prove these adapters model a product path: they exist so the runner, reachability and the receipt
//! are exercised end to end on real public operations before the journey contents land.

use fchem_claim::origin::{ClaimOrigin, ModelSource};
use fchem_claim::refs::{RunReceiptRef, RungId};
use fchem_packs::pack::PackRole;

use super::StageOutcome;
use super::reach::{Consumed, Destination};
use super::runner::{Attempt, Execution, Library, StageContext, StageImpl, StageReport, Value};

/// The adapter library the `journeys` target runs with.
#[must_use]
pub fn library() -> Library {
    let mut lib = Library::default();
    lib.register("fchem-claim", "origin-class", Box::new(OriginClass));
    lib.register("fchem-packs", "pack-role-check", Box::new(PackRoleCheck));
    // BD-067: a profile's cards and exact recipe (stage 2), the capsule fraction through K-VER (stage 3) and the
    // composed latent budget (stage 4); keyed by owner and stage name, never by journey (INV-WEDGE-01).
    lib.register(
        "fchem-formulation",
        "identity",
        Box::new(super::identity::Identity),
    );
    lib.register(
        "fchem-formulation",
        "recipe",
        Box::new(super::recipe::Recipe),
    );
    lib.register(
        "fchem-claim",
        "latent_budget",
        Box::new(super::latent::LatentBudget),
    );
    // BD-065: the exact PU equivalents and index through K-VER (§39.11 stage 2); stage 1 is the `identity` adapter.
    lib.register(
        "fchem-formulation",
        "stoichiometry",
        Box::new(super::stoichiometry::StoichiometryStage),
    );
    // BD-066: a durability question answered by refusal (§39.11 stages 1, 2 and 4): the requirement, the MR47 screen
    // with fchem-admit's deny-all denials consumed into it, and the refusal's measurement plan.
    lib.register(
        "fchem-claim",
        "requirement_parse",
        Box::new(super::durability_refusal::RequirementParse),
    );
    lib.register(
        "fchem-claim",
        "mr47_refusal",
        Box::new(super::durability_refusal::Mr47Refusal),
    );
    lib.register(
        "fchem-claim",
        "measurement_plan",
        Box::new(super::durability_refusal::MeasurementPlan),
    );
    lib
}

fn origin_from(
    ctx: &StageContext<'_>,
    rung_key: &str,
    run_key: &str,
) -> Result<ClaimOrigin, String> {
    let digest = |key: &str| {
        ctx.file(key)
            .map(|bytes| fs_blake3::hash_bytes(bytes).0)
            .ok_or_else(|| format!("input file `{key}` is not among the stage's inputs"))
    };
    Ok(ClaimOrigin::Computed {
        by: ModelSource::Rung(RungId::from_full_bytes(digest(rung_key)?)),
        run: RunReceiptRef::from_full_bytes(digest(run_key)?),
    })
}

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

/// `fchem-claim` / `origin-class`: inputs `[rung file, run file]`, produces `origin_class`.
pub struct OriginClass;

impl StageImpl for OriginClass {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        if ctx.checkpoint.checkpoint().is_err() {
            return failed("cancelled before the operation".into());
        }
        let [rung, run] = ctx.inputs else {
            return failed(format!("expected two inputs, got {:?}", ctx.inputs));
        };
        let origin = match origin_from(ctx, rung, run) {
            Ok(o) => o,
            Err(e) => return failed(e),
        };
        let class = origin.class().as_str().to_owned();
        Attempt::Done(StageReport {
            outcome: StageOutcome::Evaluated,
            produced: vec![("origin_class".into(), Value::Text(class))],
            consumed: vec![Consumed {
                krate: "fchem-claim".into(),
                operation: "fchem_claim::origin::ClaimOrigin::class".into(),
                into: Destination::Quantity("origin_class".into()),
            }],
            spans: Vec::new(),
            colour: None,
            policy: None,
        })
    }
}

/// `fchem-packs` / `pack-role-check`: inputs `[role file, rung file, run file]`; refuses or produces `admitted_role`.
pub struct PackRoleCheck;

impl StageImpl for PackRoleCheck {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        if ctx.checkpoint.checkpoint().is_err() {
            return failed("cancelled before the operation".into());
        }
        let [role_key, rung, run] = ctx.inputs else {
            return failed(format!("expected three inputs, got {:?}", ctx.inputs));
        };
        let role_text = ctx
            .file(role_key)
            .and_then(|b| std::str::from_utf8(b).ok())
            .map(str::trim)
            .unwrap_or_default()
            .to_owned();
        let Some(role) = PackRole::parse(&role_text) else {
            return failed(format!("`{role_text}` is not a pack role"));
        };
        let origin = match origin_from(ctx, rung, run) {
            Ok(o) => o,
            Err(e) => return failed(e),
        };
        match fchem_packs::lint::check_role(role, &origin) {
            Ok(()) => Attempt::Done(StageReport {
                outcome: StageOutcome::Evaluated,
                produced: vec![("admitted_role".into(), Value::Text(role.as_str().into()))],
                consumed: vec![Consumed {
                    krate: "fchem-packs".into(),
                    operation: "fchem_packs::lint::check_role".into(),
                    into: Destination::Quantity("admitted_role".into()),
                }],
                spans: Vec::new(),
                colour: None,
                policy: None,
            }),
            Err(refusal) => match refusal.code() {
                Some(code) => Attempt::Done(StageReport {
                    outcome: StageOutcome::Refused {
                        code: code.into(),
                        decides: refusal.reason.clone(),
                    },
                    produced: Vec::new(),
                    consumed: vec![
                        Consumed {
                            krate: "fchem-packs".into(),
                            operation: "fchem_packs::lint::check_role".into(),
                            into: Destination::Refusal(code.into()),
                        },
                        // The origin check_role refused is built from these fchem-claim constructors' outputs.
                        Consumed {
                            krate: "fchem-claim".into(),
                            operation: "fchem_claim::refs::RunReceiptRef::from_full_bytes".into(),
                            into: Destination::Refusal(code.into()),
                        },
                    ],
                    spans: Vec::new(),
                    colour: None,
                    policy: None,
                }),
                None => failed(format!("uncatalogued refusal: {refusal}")),
            },
        }
    }
}
