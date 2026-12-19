//! Fraction bounds when linear constraints cut the box (§31.8; BD-554.04, BD-554.05, BD-554.08). The linear program is
//! compared with every vertex of the support, found here separately by Cramer's rule. All batches are synthetic.
#[path = "support/batches.rs"]
mod batches;
mod support;

use batches::{FOAM, product_on_a_line, range, spec};

use fchem_formulation::basis::FEED;
use fchem_formulation::basis::joint::{DEFAULT_CELLS, Expression, ExpressionClassCertificate, Fate, JointSupport, LinearConstraint, RangeMethod, RealizedComposition, RealizedInputs, Relation, Solver, Stream, Values, Var};
use fchem_formulation::{EnclosureStatus, FormulationResult, FormulationSpec, Rational as R, RationalInterval as I};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Input, Log, Rng, input_of, master_seed, q};

const ENCLOSURE: &str = "FCHEM-DATA-COMPOSITION-ENCLOSURE";
const BASIS: &str = "the listed streams";

fn var(name: &str) -> Var {
    Var::Input(name.into())
}

fn x(name: &str) -> Expression {
    var(name).into()
}

fn rule(terms: &[(&str, i128)], relation: Relation, bound: R) -> LinearConstraint {
    LinearConstraint {
        terms: terms
            .iter()
            .map(|(v, k)| (var(v), R::integer(*k)))
            .collect(),
        relation,
        bound,
    }
}

/// A batch whose named streams, when there are several, form one basis. Whatever they leave of the batch goes into a
/// further stream, and the feed basis adds up everything.
fn batch(
    recipe: &FormulationSpec,
    mass_g: R,
    streams: &[(&str, Expression)],
    support: JointSupport,
) -> FormulationResult<RealizedComposition> {
    let mut rest = Expression::from(mass_g);
    let mut all = BTreeMap::new();
    for (name, mass) in streams {
        rest = rest.checked_sub(mass).unwrap();
        let stream = Stream {
            mass_g: mass.clone(),
            fate: Fate::InArticle,
        };
        all.insert((*name).to_owned(), stream);
    }
    let mut bases = BTreeMap::new();
    if all.len() > 1 {
        bases.insert(BASIS.to_owned(), all.keys().cloned().collect());
    }
    let rest = Stream {
        mass_g: rest,
        fate: Fate::InArticle,
    };
    all.insert("everything else".into(), rest);
    bases.insert(FEED.to_owned(), all.keys().cloned().collect());
    let inputs = RealizedInputs {
        batch_mass_g: mass_g,
        weighed: BTreeMap::new(),
        bases,
        streams: all,
        support,
        law: None,
        nominal: None,
    };
    RealizedComposition::bind(recipe, inputs)
}

/// §31.8's counterexample. The corners of the line give 0, yet the largest share is 1/4, in the middle.
#[test]
fn a_subdivision_covers_the_interior_maximum_of_x_times_one_minus_x() {
    let started = Instant::now();
    let line =
        RealizedComposition::bind(&spec(), product_on_a_line(range("0", "1"), "1", ["0", "1"]))
            .unwrap();
    let mut log = Log::new("constrained_ranges_curved.jsonl", "BD-554.05");
    for (cells, top) in [(2, "1/2"), (4, "3/8"), (16, "9/32"), (256, "129/512")] {
        let receipt = line
            .enclose_with(FEED, "product", Solver::Subdivision { cells })
            .unwrap();
        assert_eq!(receipt.bounds(), range("0", top), "{cells} cells");
        assert_eq!(receipt.attained(), range("0", "1/4"), "{cells} cells");
        assert_eq!(receipt.method(), RangeMethod::Subdivision { cells });
        assert_eq!(receipt.status(), EnclosureStatus::Conservative);
        log.record(
            "x(1-x)",
            vec![("recipe".into(), input_of(FOAM))],
            vec![
                ("cells".into(), cells.to_string()),
                ("upper".into(), format!("\"{}\"", receipt.bounds().hi())),
                ("gap".into(), format!("\"{}\"", receipt.residual_gap())),
            ],
            "PASS",
            None,
            started,
        );
    }
    let map = &line.bases()[FEED];
    assert_eq!(map.class(), ExpressionClassCertificate::GeneralNonlinear);
    let receipt = &map.enclosures()["product"];
    let cells = DEFAULT_CELLS;
    assert_eq!(receipt.method(), RangeMethod::Subdivision { cells });
    assert_eq!(receipt.residual_gap(), q("1/512"));

    // Checking vertices alone would claim 0 here, so the linear program is refused.
    let refusal = line
        .enclose_with(FEED, "product", Solver::LinearProgram)
        .unwrap_err();
    assert_eq!(refusal.code.as_str(), ENCLOSURE);
    for cells in [0, u32::MAX] {
        let solver = Solver::Subdivision { cells };
        let refusal = line.enclose_with(FEED, "product", solver).unwrap_err();
        assert_eq!(refusal.code.as_str(), ENCLOSURE);
    }
    let refusal = line
        .enclose_with(FEED, "no such stream", Solver::LinearProgram)
        .unwrap_err();
    assert_eq!(refusal.code.as_str(), ENCLOSURE);
    log.emit();
}

/// `g * r` with `g + r = 3/2` and both in [1/2, 1]: 1/2 at the ends and 9/16 in the middle.
#[test]
fn a_subdivision_covers_the_interior_maximum_of_g_times_r() {
    let started = Instant::now();
    let line = RealizedComposition::bind(
        &spec(),
        product_on_a_line(range("0.5", "1"), "1.5", ["0.5", "1"]),
    )
    .unwrap();
    let truth = range("1/2", "9/16");
    let mut log = Log::new("constrained_ranges_product.jsonl", "BD-554.05");
    let mut last: Option<I> = None;
    for cells in [2, 4, 16, 256, 4096] {
        let receipt = line
            .enclose_with(FEED, "product", Solver::Subdivision { cells })
            .unwrap();
        let bounds = receipt.bounds();
        assert!(bounds.contains(truth.lo()) && bounds.contains(truth.hi()));
        assert_eq!(receipt.attained(), truth, "{cells} cells");
        let width = R::new(1, i128::from(cells)).unwrap();
        assert!(receipt.residual_gap() <= width, "{cells} cells");
        if let Some(wider) = last {
            assert!(wider.contains(bounds.lo()) && wider.contains(bounds.hi()));
        }
        last = Some(bounds);
        log.record(
            "g*r",
            vec![("recipe".into(), input_of(FOAM))],
            vec![
                ("cells".into(), cells.to_string()),
                ("bounds".into(), format!("\"{bounds}\"")),
                ("gap".into(), format!("\"{}\"", receipt.residual_gap())),
            ],
            "PASS",
            None,
            started,
        );
    }
    log.emit();
}

/// A constraint can prove a total positive, or a stream nonnegative, where the box alone cannot.
#[test]
fn constraints_count_towards_positive_totals_and_masses() {
    let recipe = spec();
    let boxes = BTreeMap::from([(var("a"), range("0", "2")), (var("b"), range("0", "2"))]);
    let support = |floor: &str| {
        let terms = [("a", -1), ("b", -1)];
        JointSupport::new(
            boxes.clone(),
            vec![rule(&terms, Relation::AtMost, q(floor))],
            Values::from([(var("a"), q("2")), (var("b"), q("1"))]),
        )
        .unwrap()
    };
    let streams = [("a", x("a")), ("b", x("b"))];
    let realized = batch(&recipe, R::integer(5), &streams, support("-1")).unwrap();
    let basis = &realized.bases()[BASIS];
    assert_eq!(basis.denom_lower_bound().minimum_g(), R::ONE);
    let receipt = &basis.enclosures()["a"];
    assert_eq!(receipt.method(), RangeMethod::LinearProgram);
    assert_eq!(receipt.bounds(), range("0", "1"));
    assert_eq!(receipt.status(), EnclosureStatus::Exact);
    // Letting the total reach zero leaves no finite fraction.
    let refusal = batch(&recipe, R::integer(5), &streams, support("0")).unwrap_err();
    assert_eq!(refusal.code.as_str(), ENCLOSURE);

    let difference = [
        ("a - b", x("a").checked_sub(&x("b")).unwrap()),
        ("b", x("b")),
    ];
    let ordered = JointSupport::new(
        BTreeMap::from([(var("a"), range("1", "2")), (var("b"), range("0", "2"))]),
        vec![rule(&[("b", 1), ("a", -1)], Relation::AtMost, R::ZERO)],
        Values::from([(var("a"), R::ONE), (var("b"), R::ZERO)]),
    )
    .unwrap();
    let loose = JointSupport::boxed(ordered.boxes().clone()).unwrap();
    assert!(batch(&recipe, R::integer(5), &difference, ordered).is_ok());
    let refusal = batch(&recipe, R::integer(5), &difference, loose).unwrap_err();
    assert_eq!(refusal.code.as_str(), ENCLOSURE);
}

const NAMES: [&str; 3] = ["a", "b", "c"];

/// Three boxed variables, a supported point and one to three constraints through or near it.
struct Case {
    boxes: [(i128, i128); 3],
    rules: Vec<([i128; 3], Relation, R)>,
    witness: [R; 3],
}

impl Case {
    fn random(rng: &mut Rng, equalities: bool) -> Self {
        let boxes = [0; 3].map(|_| {
            let lo = rng.below(6) as i128;
            (lo, lo + 1 + rng.below(12) as i128)
        });
        let witness = boxes.map(|(lo, hi)| {
            let step = R::new((hi - lo) * rng.below(5) as i128, 4).unwrap();
            R::integer(lo).checked_add(step).unwrap()
        });
        let rules = (0..1 + rng.below(3))
            .map(|_| {
                let mut terms = [0; 3].map(|_| rng.below(7) as i128 - 3);
                terms[rng.below(3)] = 1 + rng.below(3) as i128;
                let value = dot(terms, witness);
                if equalities && rng.below(4) == 0 {
                    (terms, Relation::Equal, value)
                } else {
                    let slack = R::integer(1 + rng.below(6) as i128);
                    (terms, Relation::AtMost, value.checked_add(slack).unwrap())
                }
            })
            .collect();
        Self {
            boxes,
            rules,
            witness,
        }
    }

    fn support(&self) -> JointSupport {
        let boxes = NAMES
            .iter()
            .zip(self.boxes)
            .map(|(name, (lo, hi))| {
                let range = I::new(R::integer(lo), R::integer(hi)).unwrap();
                (var(name), range)
            })
            .collect();
        let rules = self
            .rules
            .iter()
            .map(|(terms, relation, bound)| {
                let terms: Vec<_> = NAMES
                    .into_iter()
                    .zip(*terms)
                    .filter(|(_, k)| *k != 0)
                    .collect();
                rule(&terms, *relation, *bound)
            })
            .collect();
        JointSupport::new(boxes, rules, point(self.witness)).unwrap()
    }

    fn holds(&self, at: [R; 3]) -> bool {
        let boxed = self
            .boxes
            .iter()
            .zip(at)
            .all(|((lo, hi), v)| R::integer(*lo) <= v && v <= R::integer(*hi));
        boxed
            && self.rules.iter().all(|(terms, relation, bound)| {
                let value = dot(*terms, at);
                match relation {
                    Relation::AtMost => value <= *bound,
                    Relation::Equal => value == *bound,
                }
            })
    }

    /// Every vertex: three boundary planes meeting in one supported point.
    fn vertices(&self) -> Vec<[R; 3]> {
        let mut planes: Vec<([i128; 3], R)> = self
            .rules
            .iter()
            .map(|(t, _, bound)| (*t, *bound))
            .collect();
        for (axis, (lo, hi)) in self.boxes.iter().enumerate() {
            let mut normal = [0; 3];
            normal[axis] = 1;
            planes.push((normal, R::integer(*lo)));
            planes.push((normal, R::integer(*hi)));
        }
        let mut out = Vec::new();
        for i in 0..planes.len() {
            for j in 0..i {
                for k in 0..j {
                    if let Some(at) = meet([planes[i], planes[j], planes[k]])
                        && self.holds(at)
                    {
                        out.push(at);
                    }
                }
            }
        }
        out
    }
}

fn point(at: [R; 3]) -> Values {
    NAMES.into_iter().map(var).zip(at).collect()
}

fn dot(terms: [i128; 3], at: [R; 3]) -> R {
    terms.iter().zip(at).fold(R::ZERO, |sum, (k, v)| {
        let term = v.checked_mul(R::integer(*k)).unwrap();
        sum.checked_add(term).unwrap()
    })
}

/// Cramer's rule, with exact numbers.
fn meet(planes: [([i128; 3], R); 3]) -> Option<[R; 3]> {
    let [(a, p), (b, r), (c, s)] = planes;
    let cross = |u: [i128; 3], v: [i128; 3]| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    let (bc, ca, ab) = (cross(b, c), cross(c, a), cross(a, b));
    let determinant: i128 = (0..3).map(|i| a[i] * bc[i]).sum();
    if determinant == 0 {
        return None;
    }
    Some([0, 1, 2].map(|i| {
        let parts = [(p, bc[i]), (r, ca[i]), (s, ab[i])];
        parts
            .into_iter()
            .fold(R::ZERO, |sum, (value, k)| {
                let term = value.checked_mul(R::integer(k)).unwrap();
                sum.checked_add(term).unwrap()
            })
            .checked_div(R::integer(determinant))
            .unwrap()
    }))
}

fn record(file: &str, bead: &'static str, stage: &str, seed: u64, cases: usize, started: Instant) {
    let mut log = Log::new(file, bead);
    log.record(
        stage,
        vec![
            ("seed".into(), Input::Seed(seed)),
            ("recipe".into(), input_of(FOAM)),
            (
                "generator".into(),
                input_of(include_str!("constrained_ranges.rs")),
            ),
        ],
        vec![("cases".into(), cases.to_string())],
        "PASS",
        None,
        started,
    );
    log.emit();
}

/// Generator: [`Case::random`] with equalities, and three streams `k * v + m` with small integers. The largest and
/// smallest share over a polytope occur at vertices, so the enumerated ones are the exact answer.
#[test]
fn the_linear_program_matches_every_vertex_of_random_supports() {
    const CASES: usize = 1000;
    let started = Instant::now();
    let seed = master_seed(55_404);
    let mut rng = Rng::new(seed);
    let recipe = spec();
    let mut constrained = 0;
    for case in 0..CASES {
        let label = format!("seed={seed} case={case}");
        let shape = Case::random(&mut rng, true);
        let affine = NAMES.map(|name| {
            let slope = R::integer(1 + rng.below(4) as i128);
            let base = R::integer(1 + rng.below(4) as i128);
            let mass = x(name).checked_scale(slope).unwrap();
            (name, mass.checked_add(&base.into()).unwrap())
        });
        let realized = batch(&recipe, R::integer(500), &affine, shape.support())
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let map = &realized.bases()[BASIS];
        assert_eq!(
            map.class(),
            ExpressionClassCertificate::AffineOverPositiveAffine,
            "{label}"
        );
        let vertices = shape.vertices();
        assert!(!vertices.is_empty(), "{label}");
        let masses: Vec<BTreeMap<&str, R>> = vertices
            .iter()
            .map(|at| {
                let at = point(*at);
                affine
                    .iter()
                    .map(|(name, mass)| (*name, mass.evaluate(&at).unwrap()))
                    .collect()
            })
            .collect();
        let totals: Vec<R> = masses
            .iter()
            .map(|m| m.values().fold(R::ZERO, |a, b| a.checked_add(*b).unwrap()))
            .collect();
        let least = *totals.iter().min().unwrap();
        assert_eq!(map.denom_lower_bound().minimum_g(), least, "{label}");
        for name in NAMES {
            let shares = masses
                .iter()
                .zip(&totals)
                .map(|(m, total)| m[name].checked_div(*total).unwrap());
            let truth = I::new(shares.clone().min().unwrap(), shares.max().unwrap()).unwrap();
            let program = realized
                .enclose_with(BASIS, name, Solver::LinearProgram)
                .unwrap_or_else(|e| panic!("{label} {name}: {e}"));
            assert_eq!(program.bounds(), truth, "{label} {name}");
            assert_eq!(program.status(), EnclosureStatus::Exact, "{label} {name}");
            let bound = &map.enclosures()[name];
            assert_eq!(bound.bounds(), truth, "{label} {name}");
            constrained += usize::from(bound.method() == RangeMethod::LinearProgram);
            let cells = 8;
            let split = realized
                .enclose_with(BASIS, name, Solver::Subdivision { cells })
                .unwrap_or_else(|e| panic!("{label} {name}: {e}"));
            assert!(split.bounds().contains(truth.lo()), "{label} {name}");
            assert!(split.bounds().contains(truth.hi()), "{label} {name}");
        }
    }
    assert!(
        constrained > CASES / 2,
        "{constrained} used the constraints"
    );
    println!(
        "{constrained} of {} ranges needed the linear program",
        3 * CASES
    );
    record(
        "constrained_ranges_program.jsonl",
        "BD-554.04",
        "linear-program-against-vertices",
        seed,
        CASES,
        started,
    );
}

/// Generator: [`Case::random`] without equalities, streams `a * b`, `b * c` and `a + 1`, and 20 supported points per
/// case, each on the segment from the supported point to a random point of the box.
#[test]
fn splitting_never_excludes_a_supported_realization() {
    const CASES: usize = 1000;
    let started = Instant::now();
    let seed = master_seed(55_405);
    let mut rng = Rng::new(seed);
    let recipe = spec();
    let curved = [
        ("a * b", x("a").checked_mul(&x("b")).unwrap()),
        ("b * c", x("b").checked_mul(&x("c")).unwrap()),
        ("a + 1", x("a").checked_add(&R::ONE.into()).unwrap()),
    ];
    for case in 0..CASES {
        let label = format!("seed={seed} case={case}");
        let shape = Case::random(&mut rng, false);
        let realized = batch(&recipe, R::integer(1000), &curved, shape.support())
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let points: Vec<Values> = (0..20)
            .map(|_| {
                let mut step = R::ONE;
                let aim = shape.boxes.map(|(lo, hi)| {
                    let part = R::new((hi - lo) * rng.below(9) as i128, 8).unwrap();
                    R::integer(lo).checked_add(part).unwrap()
                });
                loop {
                    let at = [0, 1, 2].map(|i| {
                        let way = aim[i].checked_sub(shape.witness[i]).unwrap();
                        let moved = way.checked_mul(step).unwrap();
                        shape.witness[i].checked_add(moved).unwrap()
                    });
                    if shape.holds(at) {
                        break point(at);
                    }
                    step = step.checked_div(R::integer(2)).unwrap();
                }
            })
            .collect();
        let shares: Vec<_> = points
            .iter()
            .map(|at| realized.evaluate(at).unwrap().fractions[BASIS].clone())
            .collect();
        for (name, _) in &curved {
            let mut wider: Option<I> = None;
            for cells in [1, 4, 32] {
                let receipt = realized
                    .enclose_with(BASIS, name, Solver::Subdivision { cells })
                    .unwrap_or_else(|e| panic!("{label} {name}: {e}"));
                let bounds = receipt.bounds();
                for (at, share) in points.iter().zip(&shares) {
                    assert!(
                        bounds.contains(share[*name]),
                        "{label} {name}: {cells} cells give {bounds} but {at:?} has {}",
                        share[*name]
                    );
                }
                assert!(bounds.contains(receipt.attained().lo()), "{label} {name}");
                assert!(bounds.contains(receipt.attained().hi()), "{label} {name}");
                if let Some(wider) = wider {
                    assert!(wider.contains(bounds.lo()), "{label} {name} {cells}");
                    assert!(wider.contains(bounds.hi()), "{label} {name} {cells}");
                }
                wider = Some(bounds);
            }
        }
    }
    record(
        "constrained_ranges_splitting.jsonl",
        "BD-554.05",
        "splitting-keeps-every-realization",
        seed,
        CASES,
        started,
    );
}

/// Generator: up to three constraints that the empty basis meets, over boxes that start at zero, so every basis total
/// can reach zero.
#[test]
fn a_total_that_can_vanish_is_always_refused() {
    const CASES: usize = 1000;
    let started = Instant::now();
    let seed = master_seed(55_408);
    let mut rng = Rng::new(seed);
    let recipe = spec();
    for case in 0..CASES {
        let label = format!("seed={seed} case={case}");
        let shape = Case {
            boxes: [0; 3].map(|_| (0, 1 + rng.below(12) as i128)),
            rules: (0..rng.below(4))
                .map(|_| {
                    let mut terms = [0; 3].map(|_| rng.below(7) as i128 - 3);
                    terms[rng.below(3)] = 1;
                    (terms, Relation::AtMost, R::integer(rng.below(5) as i128))
                })
                .collect(),
            witness: [R::ZERO; 3],
        };
        let streams = NAMES.map(|name| {
            let slope = R::integer(1 + rng.below(4) as i128);
            (name, x(name).checked_scale(slope).unwrap())
        });
        let refusal = batch(&recipe, R::integer(500), &streams, shape.support()).expect_err(
            &format!("{label}: a finite fraction over a vanishing total"),
        );
        assert_eq!(refusal.code.as_str(), ENCLOSURE, "{label}");
        assert!(
            refusal.reason.contains("not proved positive"),
            "{label}: {refusal}"
        );
    }
    record(
        "constrained_ranges_vanishing.jsonl",
        "BD-554.08",
        "vanishing-totals-refuse",
        seed,
        CASES,
        started,
    );
}
