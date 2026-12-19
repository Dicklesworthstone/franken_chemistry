//! G-DATA-90 (§31.7, §31.8; BD-554.03, BD-554.06 to .08): each arm's planted defect must fail and its honest control
//! must pass. (a) Fractions come from one realization and one balance is one source of error. (b) A curved fraction is
//! never bounded at vertices (PD-440). (c) No finite fraction is issued over a total that can vanish.
//!
//! What green does NOT prove: anything about a real batch. The recipe is illustrative and every reading is synthetic.
#[path = "support/batches.rs"]
mod batches;
mod support;

use batches::{
    A, FOAM, calibrated, gas, on_one_balance, product_on_a_line, range, section_31_6, spec, sum,
    two_streams, weighed_feed,
};
use fchem_formulation::basis::joint::{
    ExpressionClassCertificate, RangeMethod, RealizedComposition, RealizedInputs, Solver, Values,
    Var,
};
use fchem_formulation::basis::{FEED, FINAL_AFTER_CO2};
use fchem_formulation::{EnclosureStatus, Rational as R, RationalInterval as I};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Input, Log, Rng, decimal, input_of, master_seed, q};

const ENCLOSURE: &str = "FCHEM-DATA-COMPOSITION-ENCLOSURE";
const MARGINAL: &str = "FCHEM-DATA-MARGINAL-COMPOSITION";

fn pick(rng: &mut Rng, range: I) -> R {
    let width = range.hi().checked_sub(range.lo()).unwrap();
    let step = R::new(rng.below(10_001) as i128, 10_000).unwrap();
    let way = width.checked_mul(step).unwrap();
    range.lo().checked_add(way).unwrap()
}

/// Honest: 10,000 random realizations of the §31.6 foam, each with every mass and fraction read at one point. Planted
/// `independent-marginals`: each stream's share drawn from its own bounds. `FCHEM_TEST_SEED` replays a failing seed.
#[test]
fn arm_a_joint_realizations_close_and_independent_marginals_are_refused() {
    const CASES: usize = 10_000;
    let started = Instant::now();
    let seed = master_seed(55_403);
    let mut rng = Rng::new(seed);
    let inputs = section_31_6();
    let batch_mass_g = inputs.batch_mass_g;
    let foam = RealizedComposition::bind(&spec(), inputs).unwrap();
    for case in 0..CASES {
        let label = format!("seed={seed} case={case}");
        let values: Values = foam
            .support()
            .boxes()
            .iter()
            .map(|(var, range)| (var.clone(), pick(&mut rng, *range)))
            .collect();
        let point = foam.evaluate(&values).unwrap();
        assert_eq!(sum(point.mass_g.values().copied()), batch_mass_g, "{label}");
        for (basis, shares) in &point.fractions {
            assert_eq!(sum(shares.values().copied()), R::ONE, "{label} {basis}");
            for (stream, share) in shares {
                let bounds = foam.bases()[basis].enclosures()[stream].bounds();
                assert!(bounds.contains(*share), "{label} {basis} {stream}");
            }
        }
    }
    let article = &foam.bases()[FINAL_AFTER_CO2];
    let lost = Var::Extent("CO2 lost, in grams".into());
    let totals = [R::ZERO, R::ONE].map(|end| {
        let mut values = foam.support().witness().clone();
        let range = foam.support().boxes()[&lost];
        values.insert(
            lost.clone(),
            if end.is_zero() {
                range.hi()
            } else {
                range.lo()
            },
        );
        let point = foam.evaluate(&values).unwrap();
        let masses = article.enclosures().keys().map(|name| point.mass_g[name]);
        decimal(sum(masses), 4)
    });
    assert_eq!(totals, ["159.9312", "160.7561"]);
    let core = article.enclosures()["core"].bounds();
    let printed = (decimal(core.lo(), 7), decimal(core.hi(), 7));
    assert_eq!(printed, ("0.0746472".into(), "0.0844113".into()));
    let mut log = Log::new("g_data_90_a_joint.jsonl", "BD-554.06");
    log.record(
        "formulation/gate/g-data-90-a/joint/honest",
        vec![
            ("seed".into(), Input::Seed(seed)),
            ("recipe".into(), input_of(FOAM)),
            ("generator".into(), input_of(include_str!("g_data_90.rs"))),
        ],
        vec![("cases".into(), CASES.to_string())],
        "PASS",
        None,
        started,
    );

    let started = Instant::now();
    let marginals: BTreeMap<String, I> = article
        .enclosures()
        .iter()
        .map(|(stream, receipt)| (stream.clone(), receipt.bounds()))
        .collect();
    let open = (0..1000)
        .filter(|_| sum(marginals.values().map(|range| pick(&mut rng, *range))) != R::ONE)
        .count();
    assert!(
        open > 990,
        "only {open} of 1000 independent draws fail to close"
    );
    let refusal = RealizedComposition::from_marginals(FINAL_AFTER_CO2, &marginals).unwrap_err();
    assert_eq!(refusal.code.as_str(), MARGINAL, "{refusal}");
    log.case(
        "formulation/gate/g-data-90-a/joint/planted",
        "independent-marginals",
        true,
        Some(refusal.code.as_str()),
        "independent draws refused",
        started,
    );
    log.emit();
}

/// Whether the shares move when each balance reads high by its own factor.
fn shares_move(batch: &RealizedComposition, start: &Values, factor: impl Fn(&str) -> R) -> bool {
    let mut scaled = start.clone();
    for (var, value) in &mut scaled {
        if let Var::Scale(balance) = var {
            *value = value.checked_mul(factor(balance)).unwrap();
        }
    }
    let shares = |values| batch.evaluate(values).unwrap().fractions;
    shares(start) != shares(&scaled)
}

/// Honest: eight slots on one balance. Planted `per-ingredient-noise`: the same balance error entered once per slot, as
/// if each had its own.
#[test]
fn arm_a_a_shared_scale_cancels_and_per_ingredient_noise_does_not() {
    const EACH: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];
    let started = Instant::now();
    let recipe = spec();
    let honest = on_one_balance(&recipe);
    let mut planted = honest.clone();
    assert_eq!(planted.len(), EACH.len());
    for ((_, balance), own) in planted.values_mut().zip(EACH) {
        *balance = own;
    }
    let mut log = Log::new("g_data_90_a_balance.jsonl", "BD-554.06");
    let one = RealizedComposition::bind(&recipe, weighed_feed(&recipe, &honest)).unwrap();
    let start = calibrated(&honest, &[(A, R::ONE, R::ZERO)]);
    assert!(!shares_move(&one, &start, |_| q("1.003")));
    log.case(
        "formulation/gate/g-data-90-a/balance/honest",
        "one balance, scale +0.3 %",
        true,
        None,
        "every share unchanged",
        started,
    );
    let many = RealizedComposition::bind(&recipe, weighed_feed(&recipe, &planted)).unwrap();
    let start = calibrated(&planted, &EACH.map(|own| (own, R::ONE, R::ZERO)));
    let noise = |own: &str| {
        let odd = own.parse::<u8>().unwrap() % 2 == 1;
        q(if odd { "1.003" } else { "0.997" })
    };
    assert!(shares_move(&many, &start, noise), "the scale check missed");
    log.case(
        "formulation/gate/g-data-90-a/balance/planted",
        "per-ingredient-noise",
        true,
        None,
        "shares move under a scale error, so the check fails it",
        started,
    );
    log.emit();
}

/// Honest: the command and the reading side by side. Planted `overwrite-programmed`: the reading written over the
/// command.
#[test]
fn arm_a_a_reading_written_over_the_command_is_refused() {
    let started = Instant::now();
    let recipe = spec();
    let mut readings = on_one_balance(&recipe);
    readings.insert("water".into(), (q("1.9"), A));
    let honest = weighed_feed(&recipe, &readings);
    let batch = RealizedComposition::bind(&recipe, honest.clone()).unwrap();
    assert_ne!(batch.weighed()["water"].programmed_g, q("1.9"));
    let mut planted = honest;
    planted.weighed.get_mut("water").unwrap().programmed_g = q("1.9");
    let refusal = RealizedComposition::bind(&recipe, planted).unwrap_err();
    assert_eq!(refusal.code.as_str(), ENCLOSURE, "{refusal}");
    let mut log = Log::new("g_data_90_a_command.jsonl", "BD-554.06");
    log.case(
        "formulation/gate/g-data-90-a/command/planted",
        "overwrite-programmed",
        true,
        Some(refusal.code.as_str()),
        "the altered command is refused; the honest pair passes",
        started,
    );
    log.emit();
}

/// PD-440: evaluate a share at the two ends of the line and call the larger one its maximum.
fn pd_440_vertex_only(batch: &RealizedComposition) -> R {
    [("0", "1"), ("1", "0")]
        .map(|(a, b)| {
            let at = Values::from([
                (Var::Input("a".into()), q(a)),
                (Var::Input("b".into()), q(b)),
            ]);
            batch.evaluate(&at).unwrap().fractions[FEED]["product"]
        })
        .into_iter()
        .max()
        .unwrap()
}

#[test]
fn arm_b_pd_440_a_vertex_only_solver_is_refused_on_a_curved_share() {
    let started = Instant::now();
    let recipe = spec();
    let curved = product_on_a_line(range("0", "1"), "1", ["0", "1"]);
    let curved = RealizedComposition::bind(&recipe, curved).unwrap();
    // The planted solver claims 0, and the batch with a = b = 1/2 has 1/4.
    let claimed = pd_440_vertex_only(&curved);
    assert_eq!(claimed, R::ZERO);
    let half = [("a", "1/2"), ("b", "1/2")].map(|(name, v)| (Var::Input(name.into()), q(v)));
    let middle = curved.evaluate(&half.into()).unwrap();
    assert!(middle.fractions[FEED]["product"] > claimed);
    let refusal = curved
        .enclose_with(FEED, "product", Solver::LinearProgram)
        .unwrap_err();
    assert_eq!(refusal.code.as_str(), ENCLOSURE, "{refusal}");
    let mut log = Log::new("g_data_90_b.jsonl", "BD-554.07");
    log.case(
        "formulation/gate/g-data-90-b/planted",
        "PD-440 vertex-only on x(1-x)",
        true,
        Some(refusal.code.as_str()),
        "PD-440 refused",
        started,
    );
    // Curved shares of the foam are exact too, but never by the vertex methods, which need the affine certificate.
    let foam = RealizedComposition::from_foam(&gas(range("0", "0.25"))).unwrap();
    let article = &foam.bases()[FINAL_AFTER_CO2];
    assert_eq!(
        article.class(),
        ExpressionClassCertificate::GeneralNonlinear
    );
    for (stream, receipt) in article.enclosures() {
        let method = receipt.method();
        assert!(
            matches!(method, RangeMethod::Subdivision { .. }),
            "{stream}"
        );
        assert_eq!(receipt.status(), EnclosureStatus::Exact, "{stream}");
    }
    let other = product_on_a_line(range("0.5", "1"), "1.5", ["0.5", "1"]);
    let other = RealizedComposition::bind(&recipe, other).unwrap();
    for (case, batch, truth) in [
        ("x(1-x)", &curved, range("0", "1/4")),
        ("g*r", &other, range("1/2", "9/16")),
    ] {
        let receipt = &batch.bases()[FEED].enclosures()["product"];
        let bounds = receipt.bounds();
        assert!(bounds.contains(truth.lo()) && bounds.contains(truth.hi()));
        assert!(matches!(receipt.method(), RangeMethod::Subdivision { .. }));
        assert_eq!(receipt.status(), EnclosureStatus::Conservative, "{case}");
        assert!(!receipt.residual_gap().is_zero(), "{case}");
        let note = format!("{bounds} with gap {}", receipt.residual_gap());
        log.case(
            "formulation/gate/g-data-90-b/honest",
            case,
            true,
            None,
            &note,
            started,
        );
    }
    log.emit();
}

/// Planted `vanishing-denominator`: bound `a / (a + b)` by dividing at every corner whose total is not zero.
fn planted_vanishing_denominator(inputs: &RealizedInputs) -> I {
    let ends = inputs.support.boxes().values().copied().collect::<Vec<_>>();
    let mut shares = Vec::new();
    for a in [ends[0].lo(), ends[0].hi()] {
        for b in [ends[1].lo(), ends[1].hi()] {
            let total = a.checked_add(b).unwrap();
            if !total.is_zero() {
                shares.push(a.checked_div(total).unwrap());
            }
        }
    }
    I::new(*shares.iter().min().unwrap(), *shares.iter().max().unwrap()).unwrap()
}

/// The arm's check: a finite fraction is a defect when some supported batch has no mass in the basis.
fn issued_over_nothing(inputs: &RealizedInputs, issued: Option<I>) -> bool {
    let empty: Values = inputs
        .support
        .boxes()
        .keys()
        .map(|var| (var.clone(), R::ZERO))
        .collect();
    issued.is_some() && inputs.support.contains(&empty).unwrap()
}

#[test]
fn arm_c_a_finite_fraction_over_a_vanishing_total_is_caught() {
    let started = Instant::now();
    // Two streams of 0 to 2 g each, whose total can be zero.
    let inputs = two_streams(range("0", "2"), range("0", "2"));
    let planted = planted_vanishing_denominator(&inputs);
    assert_eq!(planted, range("0", "1"));
    assert!(issued_over_nothing(&inputs, Some(planted)));
    let honest = RealizedComposition::bind(&spec(), inputs.clone());
    let refusal = honest.as_ref().unwrap_err();
    assert_eq!(refusal.code.as_str(), ENCLOSURE, "{refusal}");
    let issued = honest
        .as_ref()
        .ok()
        .map(|batch| batch.bases()["a and b"].enclosures()["a"].bounds());
    assert!(!issued_over_nothing(&inputs, issued));
    let mut log = Log::new("g_data_90_c.jsonl", "BD-554.08");
    log.case(
        "formulation/gate/g-data-90-c/planted",
        "vanishing-denominator",
        true,
        Some(refusal.code.as_str()),
        "the planted fraction is caught; the honest path refuses",
        started,
    );
    log.emit();
}
