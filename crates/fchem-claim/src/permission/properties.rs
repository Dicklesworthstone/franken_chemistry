//! G-CLM-03's grant arms (INV-CLM-03, NL-07 intersection) and G-VV-CGX-06's PD-49 arm 2 over ≥ 10⁵ random provenance
//! DAGs, with the NL-07 metamorphic relation moved from BD-047 (BD-450.09); and BD-450.02's row-order property.
//!
//! Generator (§56.0 rule 3; extends BD-047.07's seeded DAG idea to the grant axis): each DAG has 2–5 leaves, each a
//! claim granted by [`grant()`] over a seeded request (computed providers in several policy scopes, with or without a
//! passing or failing rank-agreement record; measured claims with stated or unstated uncertainty; a definitional
//! claim with a fixture K-VER admission; GR-0 refusals), and 1–4 composition steps over earlier nodes with seeded
//! load-bearing flags, declared monotone, folded, constant or missing maps, scale crossings, fixed or free other
//! inputs and consuming-law grants. The seed is in `inputs`; a failing case prints its DAG seed and the offending grant.
//!
//! Checks (the same checker for honest and planted runs):
//! - INV-CLM-03: every leaf grant is reproduced by re-running `grant()` on the leaf's inputs and cites a GR rule;
//! - NL-07: every composite grant is supported by every load-bearing input and accepted by the consuming law, cites
//!   IR-1 or its monotone map, and a `Rank` survives only through a map monotone on its grid; a refused load-bearing
//!   input refuses the composite (INV-CLM-07); the composite equals an independent oracle of the rule;
//! - NL-07 metamorphic: removing one grant from one load-bearing input never adds a grant to the composite.
//!
//! Planted (each must be caught): a grant not built by `grant()`; a composite gaining a grant when an input loses one
//! (an empty load-bearing input skipped as if absent); PD-49 arm 2, a grant no input supports (`Rank` kept when any
//! input holds one).
//!
//! Green does NOT prove: G-CLM-03's NL-70 arm (adding an endpoint receipt never changes a component's grants): listed
//! deferred at M0, owner BD-459 (M2), never PASS (§54.0 rule 2); the ordered-axis and provenance arms (BD-047's,
//! `claim::properties`); anything about live admissions; or a `gate_evidence` record (BD-063).

use super::fixture::{self, ClaimSpec, NETWORK_SCOPE, SR0_SCOPE};
use super::test_log::{GrantLine, b3_of};
use super::types::{GrantBasis, OperationGrant, PriorUse};
use super::{
    DeclaredMonotoneMap, GrantContext, GrantInput, GrantInputLink, GrantRequest, GrantSet,
    GrantStep, UsePermission, compose_grants, grant,
};
use crate::claim::{ChemClaim, ClaimId, MaturityLevel, QuantityKind};
use crate::refs::MonotoneMapRef;
use crate::refusal::{Refusal, Result};
use crate::test_support::{Rng, case_seed, master_seed, run_cases};
use fs_evidence::NumericalKind;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const DAGS: u64 = 100_000;
const THREADS: u64 = 8;
const PLANTED_BUDGET: u64 = 20_000;
const PERMUTATIONS: u64 = 256;
const QOI: &str = "crosslink_density_effective.sr1b-network";

// ---------------------------------------------------------------------------------------------------------------
// Leaves.

#[derive(Clone, Copy, Debug, PartialEq)]
enum Record {
    None,
    Passing,
    Failing,
}

#[derive(Clone, Debug)]
enum LeafSpec {
    Computed {
        seed: u8,
        scope: &'static str,
        record: Record,
        level: MaturityLevel,
        in_domain: bool,
    },
    Measured {
        seed: u8,
        stated: bool,
    },
    Definitional {
        seed: u8,
    },
}

const SCOPES: [&str; 7] = [
    NETWORK_SCOPE,
    NETWORK_SCOPE,
    "sr1a.gc",
    "sr2.cellular",
    "md.w5",
    "srm.mlip",
    "sr9.unknown",
];

fn leaf_spec(rng: &mut Rng) -> LeafSpec {
    let seed = rng.below(250) as u8;
    match rng.below(20) {
        0..=13 => LeafSpec::Computed {
            seed,
            scope: if rng.chance(97) {
                SCOPES[rng.index(SCOPES.len() - 1)]
            } else {
                "sr9.unknown"
            },
            record: [
                Record::None,
                Record::Passing,
                Record::Passing,
                Record::Failing,
            ][rng.index(4)],
            level: if rng.chance(90) {
                MaturityLevel::L2
            } else {
                MaturityLevel::L1
            },
            in_domain: rng.chance(95),
        },
        14..=17 => LeafSpec::Measured {
            seed,
            stated: rng.chance(50),
        },
        _ => LeafSpec::Definitional { seed },
    }
}

/// Grant a leaf; `Ok((claim id, set))` or the refusal.
fn grant_leaf(spec: &LeafSpec, context: &GrantContext) -> Result<(ClaimId, GrantSet)> {
    let registration = fixture::registration(QOI);
    let passing = fixture::rank_record(QOI, 24, 1, 0.0);
    let failing = fixture::rank_record(QOI, 24, 6, 0.0);
    match spec {
        LeafSpec::Computed {
            seed,
            scope,
            record,
            level,
            in_domain,
        } => {
            let claim = ClaimSpec {
                seed: *seed,
                level: *level,
                in_domain: *in_domain,
                ..ClaimSpec::network()
            }
            .computed();
            let rank_record = match record {
                Record::None => None,
                Record::Passing => Some(&passing),
                Record::Failing => Some(&failing),
            };
            let request = GrantRequest {
                scope,
                family: Some(&registration),
                rank_record,
                ..GrantRequest::default()
            };
            grant(&claim, &request, context).map(|set| (claim.id(), set))
        }
        LeafSpec::Measured { seed, stated } => {
            let claim = ClaimSpec {
                seed: *seed,
                ..ClaimSpec::network()
            }
            .measured(stated.then_some(0.2));
            grant(&claim, &GrantRequest::default(), context).map(|set| (claim.id(), set))
        }
        LeafSpec::Definitional { seed } => {
            let claim: ChemClaim<f64> = ClaimSpec {
                key: "molar_mass.fixture",
                quantity: QuantityKind::Definitional,
                numerical: NumericalKind::Enclosure,
                value: 90.12,
                seed: *seed,
                ..ClaimSpec::network()
            }
            .computed();
            let kver = fixture::kver(&claim, 90.11, 90.13, 1);
            let request = GrantRequest {
                scope: SR0_SCOPE,
                kver: Some(&kver),
                ..GrantRequest::default()
            };
            grant(&claim, &request, context).map(|set| (claim.id(), set))
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Steps.

#[derive(Clone, Copy, Debug, PartialEq)]
enum MapKind {
    Monotone,
    Folded,
    Flat,
    Missing,
}

fn increasing(x: f64) -> f64 {
    3.0 * x - 1.0
}

fn folded(x: f64) -> f64 {
    (x - 0.4).abs()
}

fn flat(_: f64) -> f64 {
    2.0
}

#[derive(Clone, Debug)]
struct StepSpec {
    inputs: Vec<(usize, bool)>,
    map: MapKind,
    crosses: bool,
    others_fixed: bool,
    law: Vec<UsePermission>,
    composite: ClaimId,
}

fn step_spec(rng: &mut Rng, available: usize) -> StepSpec {
    let n = 1 + rng.below(3) as usize;
    let mut inputs = Vec::new();
    for _ in 0..n {
        let i = rng.index(available);
        if !inputs.iter().any(|(j, _)| *j == i) {
            inputs.push((i, rng.chance(85)));
        }
    }
    let law = if rng.chance(70) {
        UsePermission::KINDS.to_vec()
    } else {
        UsePermission::KINDS
            .into_iter()
            .filter(|_| rng.chance(50))
            .collect()
    };
    StepSpec {
        inputs,
        map: [
            MapKind::Monotone,
            MapKind::Monotone,
            MapKind::Folded,
            MapKind::Flat,
            MapKind::Missing,
        ][rng.index(5)],
        crosses: rng.chance(60),
        others_fixed: rng.chance(60),
        law,
        composite: ClaimId::from_full_bytes(rng.bytes32()),
    }
}

fn declared(kind: MapKind) -> Option<DeclaredMonotoneMap<'static>> {
    let eval: &'static dyn Fn(f64) -> f64 = match kind {
        MapKind::Monotone => &increasing,
        MapKind::Folded => &folded,
        MapKind::Flat => &flat,
        MapKind::Missing => return None,
    };
    Some(DeclaredMonotoneMap {
        id: MonotoneMapRef::from_full_bytes([4; 32]),
        increasing: true,
        domain: (0.0, 1.0),
        grid: 33,
        eval,
    })
}

type Node = std::result::Result<GrantSet, Refusal>;
type Compose = fn(&[GrantInputLink<'_>], &GrantStep<'_>) -> Result<GrantSet>;

fn links<'a>(nodes: &'a [Node], spec: &StepSpec) -> Vec<GrantInputLink<'a>> {
    spec.inputs
        .iter()
        .map(|(i, lb)| GrantInputLink {
            input: match &nodes[*i] {
                Ok(set) => GrantInput::Granted(set),
                Err(refusal) => GrantInput::Refused(refusal),
            },
            load_bearing: *lb,
        })
        .collect()
}

fn run_step(compose: Compose, inputs: &[GrantInputLink<'_>], spec: &StepSpec) -> Node {
    let map = declared(spec.map);
    let step = GrantStep {
        composite: spec.composite,
        map,
        crosses_scale: spec.crosses,
        others_fixed_or_bounded: spec.others_fixed,
        law_accepts: &spec.law,
        endpoint_validation: None,
    };
    compose(inputs, &step)
}

// ---------------------------------------------------------------------------------------------------------------
// The checker.

/// The independent oracle of NL-07 for one step: `Err(())` when a load-bearing input is refused or none is
/// load-bearing; otherwise the kinds the composite must hold.
fn oracle(
    inputs: &[GrantInputLink<'_>],
    spec: &StepSpec,
) -> std::result::Result<Vec<UsePermission>, ()> {
    let mut sets = Vec::new();
    for link in inputs.iter().filter(|l| l.load_bearing) {
        match link.input {
            GrantInput::Refused(_) => return Err(()),
            GrantInput::Granted(set) => sets.push(set),
        }
    }
    if sets.is_empty() {
        return Err(());
    }
    let mut kinds = Vec::new();
    if sets.iter().all(|s| !s.is_empty()) && spec.law.contains(&UsePermission::SeedPrior) {
        kinds.push(UsePermission::SeedPrior);
    }
    let ranks: Vec<_> = sets
        .iter()
        .filter_map(|set| {
            set.of_kind(UsePermission::Rank)
                .find_map(|entry| match entry.grant() {
                    OperationGrant::RankGrant(rank) => Some(rank),
                    _ => None,
                })
        })
        .collect();
    let same_scope = ranks.len() == sets.len()
        && ranks.iter().all(|rank| {
            rank.family() == ranks[0].family()
                && rank.qoi() == ranks[0].qoi()
                && rank.loss() == ranks[0].loss()
                && rank.risk() == ranks[0].risk()
                && rank.map_chain() == ranks[0].map_chain()
        });
    if same_scope
        && spec.map == MapKind::Monotone
        && (sets.len() == 1 || spec.others_fixed)
        && spec.law.contains(&UsePermission::Rank)
    {
        kinds.push(UsePermission::Rank);
    }
    Ok(kinds)
}

/// NL-07 and the oracle for one composite. `None` when it holds.
fn composite_violation(
    inputs: &[GrantInputLink<'_>],
    spec: &StepSpec,
    out: &Node,
) -> Option<String> {
    let expected = oracle(inputs, spec);
    match (expected, out) {
        (Err(()), Err(_)) => None,
        (Err(()), Ok(set)) => Some(format!(
            "a refused or unsupported composite holds {:?}",
            set.kinds()
        )),
        (Ok(kinds), Err(e)) => Some(format!(
            "the composite refused ({e}) where the oracle holds {kinds:?}"
        )),
        (Ok(kinds), Ok(set)) => {
            let lbs: Vec<&GrantSet> = inputs
                .iter()
                .filter(|l| l.load_bearing)
                .filter_map(|l| match l.input {
                    GrantInput::Granted(s) => Some(s),
                    GrantInput::Refused(_) => None,
                })
                .collect();
            for entry in set.entries() {
                let kind = entry.grant().kind();
                let supported = match kind {
                    UsePermission::SeedPrior => lbs.iter().all(|s| !s.is_empty()),
                    other => lbs.iter().all(|s| s.holds(other)),
                };
                if !supported {
                    return Some(format!(
                        "PD-49 arm 2: the composite holds {kind} ({}) that a load-bearing input does not support",
                        entry.basis().as_str()
                    ));
                }
                if let OperationGrant::RankGrant(composite_rank) = entry.grant() {
                    for input in &lbs {
                        let supported_scope = input.of_kind(UsePermission::Rank).any(|entry| {
                            let OperationGrant::RankGrant(rank) = entry.grant() else {
                                return false;
                            };
                            rank.family() == composite_rank.family()
                                && rank.qoi() == composite_rank.qoi()
                                && rank.loss() == composite_rank.loss()
                                && rank.risk() == composite_rank.risk()
                                && rank.separation() <= composite_rank.separation()
                        });
                        if !supported_scope {
                            return Some(
                                "a composite rank widens a load-bearing input's scope (NL-07)"
                                    .into(),
                            );
                        }
                    }
                }
                if !spec.law.contains(&kind) {
                    return Some(format!(
                        "the composite holds {kind} outside the consuming law's grant"
                    ));
                }
                let cited = matches!(
                    (kind, entry.basis()),
                    (UsePermission::SeedPrior, GrantBasis::Ir1)
                        | (UsePermission::Rank, GrantBasis::MonotoneMap(_))
                );
                if !cited {
                    return Some(format!(
                        "the composite's {kind} cites {} (INV-CLM-70)",
                        entry.basis().as_str()
                    ));
                }
            }
            if set.claim() != spec.composite {
                return Some("the composite's grants are bound to another claim".into());
            }
            (set.kinds() != kinds).then(|| {
                format!(
                    "the composite holds {:?}; NL-07 gives {kinds:?}",
                    set.kinds()
                )
            })
        }
    }
}

/// One DAG under `compose` (and an optional leaf tamper); the first violation, with its seed.
fn dag(
    seed: u64,
    context: &GrantContext,
    compose: Compose,
    tamper_leaf: bool,
    oracle_check: bool,
    coverage: &Coverage,
) -> Option<String> {
    let mut rng = Rng::new(seed);
    let leaves: Vec<LeafSpec> = (0..2 + rng.below(4)).map(|_| leaf_spec(&mut rng)).collect();
    let mut nodes: Vec<Node> = Vec::new();
    for (i, spec) in leaves.iter().enumerate() {
        let mut node = grant_leaf(spec, context).map(|(_, set)| set);
        if tamper_leaf
            && i == 0
            && let Ok(set) = &mut node
        {
            // Planted: a grant inserted without grant().
            set.plant(OperationGrant::PriorUse(PriorUse::new()), GrantBasis::Gr1);
            set.plant(
                OperationGrant::RankGrant(super::types::RankGrant::new(
                    fixture::family(),
                    fixture::key(QOI),
                    1.0,
                    super::RiskTarget::Statistical(fixture::contract()),
                )),
                GrantBasis::Gr2,
            );
        }
        // INV-CLM-03: the leaf's grants are exactly what grant() builds from its inputs, each citing a GR rule.
        let again = grant_leaf(spec, context).map(|(_, set)| set);
        match (&node, &again) {
            (Ok(a), Ok(b)) if a != b => {
                return Some(format!(
                    "seed {seed}: leaf {i} holds {:?}, grant() builds {:?} (INV-CLM-03)",
                    a.summary_json(),
                    b.summary_json()
                ));
            }
            (Ok(a), _)
                if a.entries()
                    .iter()
                    .any(|e| !e.basis().as_str().starts_with("GR-")) =>
            {
                return Some(format!(
                    "seed {seed}: leaf {i} holds a grant citing no GR rule"
                ));
            }
            (Ok(_), Err(_)) | (Err(_), Ok(_)) => {
                return Some(format!("seed {seed}: leaf {i} grant() is not reproducible"));
            }
            _ => {}
        }
        coverage.leaf(&node);
        nodes.push(node);
    }
    for _ in 0..1 + rng.below(4) {
        let spec = step_spec(&mut rng, nodes.len());
        let inputs = links(&nodes, &spec);
        let out = run_step(compose, &inputs, &spec);
        if oracle_check && let Some(v) = composite_violation(&inputs, &spec, &out) {
            return Some(format!("seed {seed}: {v}; step {spec:?}"));
        }
        // NL-07 metamorphic: remove one grant from one load-bearing input; the composite gains nothing.
        if let Ok(before) = &out
            && let Some(position) = inputs.iter().position(|l| {
                l.load_bearing && matches!(l.input, GrantInput::Granted(s) if !s.is_empty())
            })
        {
            let GrantInput::Granted(original) = inputs[position].input else {
                unreachable!()
            };
            let held = original.kinds();
            let removed = held[rng.index(held.len())];
            let weaker = original.without(removed);
            let changed: Vec<GrantInputLink<'_>> = inputs
                .iter()
                .enumerate()
                .map(|(j, l)| {
                    if j == position {
                        GrantInputLink {
                            input: GrantInput::Granted(&weaker),
                            load_bearing: l.load_bearing,
                        }
                    } else {
                        *l
                    }
                })
                .collect();
            let after = run_step(compose, &changed, &spec);
            coverage.metamorphic.fetch_add(1, Ordering::Relaxed);
            if let Ok(after) = &after
                && let Some(gained) = after.kinds().into_iter().find(|k| !before.holds(*k))
            {
                return Some(format!(
                    "seed {seed}: removing {removed} from input {position} added {gained} to the composite (NL-07 metamorphic)"
                ));
            }
        }
        coverage.composite(&out);
        nodes.push(out);
    }
    None
}

#[derive(Default)]
struct Coverage {
    leaves_refused: AtomicU64,
    leaves_rank: AtomicU64,
    leaves_contrast: AtomicU64,
    leaves_threshold: AtomicU64,
    composites_refused: AtomicU64,
    composites_rank: AtomicU64,
    composites_prior_only: AtomicU64,
    composites_empty: AtomicU64,
    metamorphic: AtomicU64,
}

impl Coverage {
    fn leaf(&self, node: &Node) {
        let bump = |c: &AtomicU64, yes: bool| {
            if yes {
                c.fetch_add(1, Ordering::Relaxed);
            }
        };
        match node {
            Err(_) => bump(&self.leaves_refused, true),
            Ok(set) => {
                bump(&self.leaves_rank, set.holds(UsePermission::Rank));
                bump(
                    &self.leaves_contrast,
                    set.holds(UsePermission::AnchoredDelta),
                );
                bump(
                    &self.leaves_threshold,
                    set.holds(UsePermission::AbsoluteThreshold),
                );
            }
        }
    }

    fn composite(&self, node: &Node) {
        let counter = match node {
            Err(_) => &self.composites_refused,
            Ok(set) if set.holds(UsePermission::Rank) => &self.composites_rank,
            Ok(set) if set.is_empty() => &self.composites_empty,
            Ok(_) => &self.composites_prior_only,
        };
        counter.fetch_add(1, Ordering::Relaxed);
    }

    fn json(&self) -> String {
        let g = |c: &AtomicU64| c.load(Ordering::Relaxed);
        format!(
            "{{\"leaves_refused\":{},\"leaves_rank\":{},\"leaves_contrast\":{},\"leaves_threshold\":{},\
             \"composites_refused\":{},\"composites_rank\":{},\"composites_prior_only\":{},\"composites_empty\":{},\
             \"metamorphic\":{}}}",
            g(&self.leaves_refused),
            g(&self.leaves_rank),
            g(&self.leaves_contrast),
            g(&self.leaves_threshold),
            g(&self.composites_refused),
            g(&self.composites_rank),
            g(&self.composites_prior_only),
            g(&self.composites_empty),
            g(&self.metamorphic)
        )
    }

    fn non_vacuous(&self) -> bool {
        let g = |c: &AtomicU64| c.load(Ordering::Relaxed) > 1_000;
        g(&self.leaves_refused)
            && g(&self.leaves_rank)
            && g(&self.leaves_contrast)
            && g(&self.leaves_threshold)
            && g(&self.composites_refused)
            && g(&self.composites_rank)
            && g(&self.composites_prior_only)
            && g(&self.composites_empty)
            && g(&self.metamorphic)
    }
}

fn arm_line(
    stage: &str,
    master: u64,
    cases: u64,
    ok: bool,
    detail: String,
    started: Instant,
) -> String {
    GrantLine::new("BD-450.09", format!("g-clm-03/grant/{stage}"), started)
        .seed(master)
        .outcome(ok)
        .extra("cases", cases.to_string())
        .extra("detail", detail)
        .render()
}

/// Run a planted variant sequentially until its first violation (or the budget); `Some(message)` when caught.
fn catch_planted(
    master: u64,
    compose: Compose,
    tamper_leaf: bool,
    oracle_check: bool,
) -> (Option<String>, u64) {
    let context = GrantContext::v1();
    let coverage = Coverage::default();
    for i in 0..PLANTED_BUDGET {
        if let Some(v) = dag(
            case_seed(master, i),
            &context,
            compose,
            tamper_leaf,
            oracle_check,
            &coverage,
        ) {
            return (Some(v), i + 1);
        }
    }
    (None, PLANTED_BUDGET)
}

/// Planted: an empty load-bearing input treated as absent, so a composite gains grants when an input loses its last.
fn planted_skip_empty_inputs(
    inputs: &[GrantInputLink<'_>],
    step: &GrantStep<'_>,
) -> Result<GrantSet> {
    let kept: Vec<GrantInputLink<'_>> = inputs
        .iter()
        .copied()
        .filter(|l| !(l.load_bearing && matches!(l.input, GrantInput::Granted(s) if s.is_empty())))
        .collect();
    compose_grants(&kept, step)
}

/// Planted PD-49 arm 2: a composite keeps `Rank` when any load-bearing input holds one (union, not intersection).
fn planted_union_rank(inputs: &[GrantInputLink<'_>], step: &GrantStep<'_>) -> Result<GrantSet> {
    let mut set = compose_grants(inputs, step)?;
    let lbs = || inputs.iter().filter(|l| l.load_bearing);
    let donor = lbs().find_map(|l| match l.input {
        GrantInput::Granted(s) => s.of_kind(UsePermission::Rank).next().cloned(),
        GrantInput::Refused(_) => None,
    });
    let some_lack =
        lbs().any(|l| matches!(l.input, GrantInput::Granted(s) if !s.holds(UsePermission::Rank)));
    if !set.holds(UsePermission::Rank)
        && some_lack
        && let Some(entry) = donor
    {
        set.plant(
            entry.grant().clone(),
            GrantBasis::MonotoneMap(MonotoneMapRef::from_full_bytes([4; 32])),
        );
    }
    Ok(set)
}

#[test]
fn g_clm_03_grant_arms_honest_over_1e5_dags() {
    let master = master_seed(0x0450_0901);
    let started = Instant::now();
    let context = GrantContext::v1();
    let coverage = Coverage::default();
    let failures = run_cases(master, DAGS, THREADS, |_, seed| {
        dag(seed, &context, compose_grants, false, true, &coverage)
    });
    let ok = failures.is_empty() && coverage.non_vacuous();
    let line = arm_line("honest", master, DAGS, ok, coverage.json(), started);
    let deferred = GrantLine::new("BD-450.09", "g-clm-03/grant/nl-70", started)
        .input(
            "deferral",
            b3_of("NL-70 arm deferred to BD-459 (M2), §54.0 rule 2"),
        )
        .pending()
        .extra("status", "\"deferred: owner BD-459, never PASS\"".into())
        .render();
    crate::test_support::emit("bd450_09_g_clm_03_honest.jsonl", &[line, deferred]);
    assert!(
        ok,
        "master seed {master}: {} failures; coverage {}\n{}",
        failures.len(),
        coverage.json(),
        failures
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn g_clm_03_planted_grant_not_built_by_grant_fails() {
    let master = master_seed(0x0450_0902);
    let started = Instant::now();
    let (caught, cases) = catch_planted(master, compose_grants, true, true);
    let line = arm_line(
        "planted/not-built-by-grant",
        master,
        cases,
        caught.is_some(),
        format!("{caught:?}").replace('"', "'").pipe_json(),
        started,
    );
    crate::test_support::emit("bd450_09_planted_not_built.jsonl", &[line]);
    let caught = caught.expect("a grant inserted without grant() was not caught");
    assert!(caught.contains("INV-CLM-03"), "{caught}");
}

#[test]
fn g_clm_03_planted_composite_gains_a_grant_when_an_input_loses_one_fails() {
    let master = master_seed(0x0450_0903);
    let started = Instant::now();
    // The NL-07 oracle check is off here, so only the metamorphic relation can catch the defect (its liveness).
    let (caught, cases) = catch_planted(master, planted_skip_empty_inputs, false, false);
    let line = arm_line(
        "planted/gains-on-loss",
        master,
        cases,
        caught.is_some(),
        format!("{caught:?}").replace('"', "'").pipe_json(),
        started,
    );
    crate::test_support::emit("bd450_09_planted_gains.jsonl", &[line]);
    let caught = caught.expect("a composite gaining a grant when an input lost one was not caught");
    assert!(caught.contains("NL-07 metamorphic"), "{caught}");
}

#[test]
fn cgx_06_pd49_arm_2_planted_grant_no_input_supports_fails() {
    let master = master_seed(0x0450_0904);
    let started = Instant::now();
    let (caught, cases) = catch_planted(master, planted_union_rank, false, true);
    let line = arm_line(
        "planted/pd-49-arm-2",
        master,
        cases,
        caught.is_some(),
        format!("{caught:?}").replace('"', "'").pipe_json(),
        started,
    );
    crate::test_support::emit("bd450_09_planted_pd49_arm2.jsonl", &[line]);
    let caught = caught.expect("PD-49 arm 2 (a grant no input supports) was not caught");
    assert!(caught.contains("PD-49 arm 2"), "{caught}");
}

trait PipeJson {
    fn pipe_json(self) -> String;
}

impl PipeJson for String {
    fn pipe_json(self) -> String {
        crate::test_support::json_str(&self)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// BD-450.02: row order never changes a verdict.

fn verdicts(context: &GrantContext) -> Vec<String> {
    let specs = [
        LeafSpec::Computed {
            seed: 1,
            scope: NETWORK_SCOPE,
            record: Record::Passing,
            level: MaturityLevel::L2,
            in_domain: true,
        },
        LeafSpec::Computed {
            seed: 2,
            scope: "sr1a.gc",
            record: Record::Passing,
            level: MaturityLevel::L2,
            in_domain: true,
        },
        LeafSpec::Computed {
            seed: 3,
            scope: "sr2.cellular",
            record: Record::Passing,
            level: MaturityLevel::L2,
            in_domain: true,
        },
        LeafSpec::Computed {
            seed: 4,
            scope: "md.w5",
            record: Record::None,
            level: MaturityLevel::L2,
            in_domain: true,
        },
        LeafSpec::Computed {
            seed: 5,
            scope: "srm.mlip",
            record: Record::Passing,
            level: MaturityLevel::L2,
            in_domain: true,
        },
        LeafSpec::Computed {
            seed: 6,
            scope: "sr9.unknown",
            record: Record::None,
            level: MaturityLevel::L2,
            in_domain: true,
        },
        LeafSpec::Computed {
            seed: 7,
            scope: "md.w2",
            record: Record::Failing,
            level: MaturityLevel::L2,
            in_domain: true,
        },
        LeafSpec::Measured {
            seed: 8,
            stated: true,
        },
        LeafSpec::Definitional { seed: 9 },
    ];
    specs
        .iter()
        .map(|spec| match grant_leaf(spec, context) {
            Err(e) => format!("refused {}", e.code),
            Ok((_, set)) => {
                let withheld: Vec<String> = set
                    .withheld()
                    .iter()
                    .map(|w| format!("{}:{}", w.kind(), w.refusal().code))
                    .collect();
                format!("{} withheld {}", set.summary_json(), withheld.join(","))
            }
        })
        .collect()
}

fn blocks(text: &str) -> (String, Vec<String>) {
    let mut head = String::new();
    let mut out: Vec<String> = Vec::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("[[") {
            out.push(String::new());
        }
        match out.last_mut() {
            Some(block) => block.push_str(line),
            None => head.push_str(line),
        }
    }
    (head, out)
}

fn permuted(text: &str, rng: &mut Rng) -> String {
    let (head, mut rows) = blocks(text);
    for i in (1..rows.len()).rev() {
        rows.swap(i, rng.index(i + 1));
    }
    // A block's last line may lack its newline (the file's end); every block is newline-terminated here.
    let mut out = head;
    for row in rows {
        out.push_str(&row);
        if !row.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

#[test]
fn permission_policy_row_order_never_changes_a_verdict() {
    let master = master_seed(0x0450_0201);
    let started = Instant::now();
    let mut failures = Vec::new();
    let mut fingerprints = std::collections::BTreeSet::new();
    for (name, text) in [
        ("v1", GrantContext::v1_text()),
        ("test-only", fixture::TEST_POLICY),
    ] {
        let base = GrantContext::unpinned(text);
        let expected = verdicts(&base);
        assert!(
            expected.iter().any(|v| v.contains("GR-2")) || name == "test-only",
            "{expected:?}"
        );
        for i in 0..PERMUTATIONS {
            let seed = case_seed(master, i);
            let mut rng = Rng::new(seed);
            let shuffled = permuted(text, &mut rng);
            let context = GrantContext::unpinned(&shuffled);
            let fingerprint = context.fingerprint().map(str::to_owned);
            match fingerprint {
                None => failures.push(format!(
                    "{name} seed {seed}: the permuted policy did not load: {:?}",
                    context.policy().err()
                )),
                Some(f) => {
                    fingerprints.insert(f);
                    let observed = verdicts(&context);
                    if observed != expected {
                        failures.push(format!(
                            "{name} seed {seed}: verdicts changed:\n{observed:?}\n{expected:?}"
                        ));
                    }
                }
            }
        }
    }
    // v1 has 27 blocks, so its permutations are almost surely distinct; the test-only policy's two blocks have two.
    let ok = failures.is_empty() && fingerprints.len() > PERMUTATIONS as usize - 10;
    let line = GrantLine::new("BD-450.02", "policy/row-order/property", started)
        .seed(master)
        .input("policy", b3_of(GrantContext::v1_text()))
        .outcome(ok)
        .extra("cases", (2 * PERMUTATIONS).to_string())
        .extra("distinct_fingerprints", fingerprints.len().to_string())
        .render();
    crate::test_support::emit("bd450_02_row_order.jsonl", &[line]);
    assert!(
        ok,
        "master seed {master}: {} distinct fingerprints\n{}",
        fingerprints.len(),
        failures.join("\n")
    );
}

/// BD-450.02 / BD-450.03: one JSON line per policy load and per v1 row, each citing its plan section.
#[test]
fn policy_v1_load_and_row_lines() {
    let started = Instant::now();
    let context = GrantContext::v1();
    let policy = context.policy().expect("v1 loads");
    let mut lines = vec![
        GrantLine::new("BD-450.02", "policy/load", started)
            .input("policy_file", b3_of(GrantContext::v1_text()))
            .input("permission_policy", policy.fingerprint().to_owned())
            .outcome(true)
            .extra("rows", policy.ceilings().len().to_string())
            .render(),
    ];
    for row in policy.ceilings() {
        assert!(row.citation().starts_with('§'), "{}", row.id());
        let uses: Vec<&str> = row.uses().iter().map(|u| u.as_str()).collect();
        lines.push(
            GrantLine::new("BD-450.03", format!("policy/row/{}", row.id()), started)
                .input("citation", b3_of(row.citation()))
                .outcome(true)
                .extra("scope", crate::test_support::json_str(row.scope()))
                .extra(
                    "uses",
                    format!(
                        "[{}]",
                        uses.iter()
                            .map(|u| format!("\"{u}\""))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                )
                .extra("citation", crate::test_support::json_str(row.citation()))
                .render(),
        );
    }
    crate::test_support::emit("bd450_03_policy_rows.jsonl", &lines);
}
