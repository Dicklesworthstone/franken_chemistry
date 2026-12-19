//! The §31.8 joint realization (ADR-090; INV-DATA-90, the invariant G-DATA-90 tests). Every batch, calibration and
//! reaction here is synthetic, so nothing below is a measured property. The fraction bounds are compared with two
//! separate analytic derivations in this crate: `FoamComposition::marginals` and `WeighedFeed::fraction_bounds`.
#[path = "support/batches.rs"]
mod batches;
mod support;

use batches::{FOAM, gas, range, section_31_6, spec, two_streams};

use fchem_formulation::basis::joint::{
    Covariance, Expression, ExpressionClassCertificate, Fate, JointLaw, JointSample, JointSupport,
    LawReceipt, LinearConstraint, RangeMethod, RealizationPoint, RealizedComposition,
    RealizedInputs, Relation, Solver, Stream, Values, Var, WeighedMass, corrected_mass,
};
use fchem_formulation::basis::weighed::{BalanceCalibration, WeighedFeed, WeighingRecord};
use fchem_formulation::basis::{FEED, FINAL_AFTER_CO2};
use fchem_formulation::{
    EnclosureStatus, FoamComposition, FormulationSpec, QuantityInput, Rational as R,
    RationalInterval as I, RecipeDecl,
};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use support::{Input, Log, Rng, decimal, input_of, master_seed, q};

const ENCLOSURE: &str = "FCHEM-DATA-COMPOSITION-ENCLOSURE";
const UNCLOSED: &str = "FCHEM-ID-COMPOSITION-UNCLOSED";

/// Two streams of a 1 g batch: `x * c` and the rest, with `x + c = 1` (§31.8's counterexample).
fn product_on_a_line() -> RealizedInputs {
    let (x, c) = (Var::Input("x".into()), Var::Input("c".into()));
    let product = Expression::from(x.clone())
        .checked_mul(&c.clone().into())
        .unwrap();
    let rest = Expression::from(R::ONE).checked_sub(&product).unwrap();
    let stream = |mass_g| Stream {
        mass_g,
        fate: Fate::InArticle,
    };
    let line = LinearConstraint {
        terms: BTreeMap::from([(x.clone(), R::ONE), (c.clone(), R::ONE)]),
        relation: Relation::Equal,
        bound: R::ONE,
    };
    let half = q("0.5");
    RealizedInputs {
        batch_mass_g: R::ONE,
        weighed: BTreeMap::new(),
        streams: BTreeMap::from([
            ("product".into(), stream(product)),
            ("rest".into(), stream(rest)),
        ]),
        support: JointSupport::new(
            BTreeMap::from([(x.clone(), range("0", "1")), (c.clone(), range("0", "1"))]),
            vec![line],
            BTreeMap::from([(x, half), (c, half)]),
        )
        .unwrap(),
        law: None,
        nominal: None,
        bases: BTreeMap::from([(
            "article".into(),
            BTreeSet::from(["product".into(), "rest".into()]),
        )]),
    }
}

#[test]
fn foam_bounds_equal_the_analytic_ones() {
    for (retained, class) in [
        (
            I::point(R::ZERO),
            ExpressionClassCertificate::AffineOverPositiveAffine,
        ),
        (
            range("0", "0.4"),
            ExpressionClassCertificate::GeneralNonlinear,
        ),
    ] {
        let gas = gas(retained);
        let analytic = FoamComposition::from_foam(&gas, "mpcm")
            .unwrap()
            .marginals()
            .unwrap();
        let realized = RealizedComposition::from_foam(&gas).unwrap();
        let basis = &realized.bases()[FINAL_AFTER_CO2];
        assert_eq!(basis.class(), class);
        assert_eq!(
            basis.denom_lower_bound().minimum_g(),
            analytic.final_mass_g.lo()
        );
        for (stream, bounds) in [
            ("capsule core", analytic.core_fraction),
            ("capsule shell", analytic.shell_fraction),
            ("matrix", analytic.matrix_fraction),
        ] {
            let receipt = &basis.enclosures()[stream];
            assert_eq!(receipt.bounds(), bounds, "{stream}");
            assert_eq!(receipt.attained(), bounds, "{stream}");
            let affine = class == ExpressionClassCertificate::AffineOverPositiveAffine;
            assert_eq!(receipt.method() == RangeMethod::BoxCorners, affine);
            assert_eq!(receipt.status(), EnclosureStatus::Exact);
        }
        assert_eq!(realized.extents().count(), 1);
        assert_eq!(realized.retained().count(), 1);
        assert_eq!(realized.uncertain_inputs().count(), 1);
    }
}

/// §31.6 at the nominal OH number and NCO content, where the plan prints both intervals.
#[test]
fn section_31_6_is_reproduced_on_its_own_support() {
    let compiled = RecipeDecl::from_toml(FOAM).unwrap().compile().unwrap();
    let rows = compiled.final_after_co2_rows("mpcm").unwrap();
    let realized = RealizedComposition::bind(&compiled.spec, section_31_6()).unwrap();
    let basis = &realized.bases()[FINAL_AFTER_CO2];
    let printed = |bounds: I| (decimal(bounds.lo(), 7), decimal(bounds.hi(), 7));
    let core = basis.enclosures()["core"];
    assert_eq!(core.bounds(), rows.core_fraction);
    assert_eq!(
        printed(core.bounds()),
        ("0.0746472".into(), "0.0844113".into())
    );
    // The capsule fraction is what the matrix leaves, in the same realization.
    let capsule = I::point(R::ONE)
        .checked_sub(basis.enclosures()["matrix"].bounds())
        .unwrap();
    assert_eq!(capsule, rows.capsule_fraction);
    assert_eq!(printed(capsule), ("0.0933090".into(), "0.0937903".into()));
    assert_eq!(core.status(), EnclosureStatus::Exact);
    let minimum = basis.denom_lower_bound().minimum_g();
    assert_eq!(decimal(minimum, 4), "159.9312");
    assert_eq!(
        basis.class(),
        ExpressionClassCertificate::AffineOverPositiveAffine
    );
    // The linear program alone gives the same exact bounds.
    for (stream, receipt) in basis.enclosures() {
        let program = realized
            .enclose_with(FINAL_AFTER_CO2, stream, Solver::LinearProgram)
            .unwrap();
        assert_eq!(program.method(), RangeMethod::LinearProgram, "{stream}");
        assert_eq!(program.bounds(), receipt.bounds(), "{stream}");
        assert_eq!(program.status(), EnclosureStatus::Exact, "{stream}");
    }
}

/// One balance and every slot near its programmed mass. `digits` keeps the readings' full fractions.
fn weighed(recipe: &FormulationSpec, digits: bool) -> WeighedFeed {
    let total = R::integer(165);
    let indicated_g = recipe
        .basis(FEED)
        .unwrap()
        .fractions()
        .iter()
        .map(|(slot, share)| {
            let mut grams = share.checked_mul(total).unwrap();
            if !digits {
                let cents = grams.checked_mul(R::integer(100)).unwrap();
                grams = R::new(cents.numerator() / cents.denominator(), 100).unwrap();
            }
            let below = grams.checked_sub(q("0.01")).unwrap();
            let above = grams.checked_add(q("0.02")).unwrap();
            (slot.clone(), I::new(below, above).unwrap())
        })
        .collect();
    let record = WeighingRecord {
        formulation: recipe.id(),
        source: "synthetic dispenses".into(),
        programmed_total_g: total,
        calibration: BalanceCalibration {
            source: "synthetic balance".into(),
            scale: range("0.998", "1.003"),
            offset_g: range("-0.002", "0.005"),
        },
        indicated_g,
    };
    WeighedFeed::bind(recipe, record).unwrap()
}

#[test]
fn a_weighed_feed_has_the_same_exact_bounds_as_its_own_analysis() {
    let recipe = spec();
    let feed = weighed(&recipe, false);
    let realized = RealizedComposition::from_weighed(&recipe, &feed).unwrap();
    let basis = &realized.bases()[FEED];
    let analytic = feed.fraction_bounds().unwrap();
    assert_eq!(basis.enclosures().len(), analytic.len());
    for (slot, bounds) in &analytic {
        let receipt = &basis.enclosures()[slot];
        assert_eq!(receipt.bounds(), *bounds, "{slot}");
        assert_eq!(receipt.status(), EnclosureStatus::Exact, "{slot}");
    }
    // The command is kept beside the reading, unchanged.
    for (slot, mass) in realized.weighed() {
        assert_eq!(mass.programmed_g, feed.programmed_g()[slot]);
        assert!(mass.measured_g.bounds().contains(mass.programmed_g));
    }
}

/// Readings with 20-digit fractions overflow the exact search. Whatever bounds replace it must still contain the true
/// range, and must not be called exact when they are wider.
#[test]
fn running_out_of_digits_gives_wider_bounds_that_say_so() {
    let recipe = spec();
    let feed = weighed(&recipe, true);
    let realized = RealizedComposition::from_weighed(&recipe, &feed).unwrap();
    let basis = &realized.bases()[FEED];
    let mut wider = 0;
    for (slot, bounds) in &feed.fraction_bounds().unwrap() {
        let receipt = &basis.enclosures()[slot];
        assert!(receipt.bounds().lo() <= bounds.lo() && bounds.hi() <= receipt.bounds().hi());
        assert!(bounds.lo() <= receipt.attained().lo() && receipt.attained().hi() <= bounds.hi());
        if receipt.bounds() != *bounds {
            wider += 1;
            assert_eq!(receipt.status(), EnclosureStatus::Conservative, "{slot}");
        }
    }
    assert!(
        wider > 0,
        "these readings no longer overflow the exact search"
    );
}

/// Milligram streams with 21-digit denominators: even the corners of an affine share need too many digits, so only the
/// interval quotient is left.
#[test]
fn an_affine_share_too_fine_for_its_corners_falls_back_to_intervals() {
    const D: i128 = 1_000_000_000_000_000_000_117;
    let fine = |lo, hi| I::new(R::new(lo, D).unwrap(), R::new(hi, D).unwrap()).unwrap();
    let a = fine(1_000_000_000_000_000_003, 1_100_000_000_000_000_007);
    let b = fine(2_000_000_000_000_000_011, 2_100_000_000_000_000_039);
    let realized = RealizedComposition::bind(&spec(), two_streams(a, b)).unwrap();
    let basis = &realized.bases()["a and b"];
    assert_eq!(
        basis.class(),
        ExpressionClassCertificate::AffineOverPositiveAffine
    );
    let receipt = &basis.enclosures()["a"];
    assert_eq!(receipt.method(), RangeMethod::IntervalQuotient);
    assert_eq!(receipt.status(), EnclosureStatus::Conservative);
    for (a, b) in [(a.lo(), b.hi()), (a.hi(), b.lo())] {
        let at = [("a", a), ("b", b)].map(|(name, mass)| (Var::Input(name.into()), mass));
        let share = realized.evaluate(&at.into()).unwrap().fractions["a and b"]["a"];
        assert!(receipt.bounds().contains(share));
    }
}

#[test]
fn a_corner_the_constraints_forbid_is_never_called_attained() {
    let realized = RealizedComposition::bind(&spec(), product_on_a_line()).unwrap();
    let basis = &realized.bases()["article"];
    assert_eq!(basis.class(), ExpressionClassCertificate::GeneralNonlinear);
    let receipt = &basis.enclosures()["product"];
    // On x + c = 1 the product reaches 1/4 at most. The box's corner would give 1, but no batch has it.
    assert_eq!(receipt.bounds(), range("0", "129/512"));
    assert_eq!(receipt.attained().hi(), q("0.25"));
    assert_eq!(receipt.status(), EnclosureStatus::Conservative);
    assert_eq!(receipt.residual_gap(), q("1/512"));
    let at = |x: &str, c: &str| {
        let values = BTreeMap::from([
            (Var::Input("x".into()), q(x)),
            (Var::Input("c".into()), q(c)),
        ]);
        realized.evaluate(&values)
    };
    assert_eq!(at("0.3", "0.7").unwrap().mass_g["product"], q("0.21"));
    assert_eq!(at("0.3", "0.6").unwrap_err().code.as_str(), ENCLOSURE);
}

#[test]
fn unaccounted_matter_negative_masses_and_empty_totals_are_refused() {
    let recipe = spec();
    let refused = |change: &dyn Fn(&mut RealizedInputs), code: &str, word: &str| {
        let mut inputs = product_on_a_line();
        change(&mut inputs);
        let refusal = RealizedComposition::bind(&recipe, inputs).unwrap_err();
        assert_eq!(refusal.code.as_str(), code, "{refusal}");
        assert!(refusal.reason.contains(word), "{refusal}");
    };
    refused(
        &|inputs| {
            inputs.streams.remove("rest");
            inputs.bases.clear();
        },
        UNCLOSED,
        "do not add up",
    );
    refused(
        &|inputs| inputs.batch_mass_g = R::integer(2),
        UNCLOSED,
        "do not add up",
    );
    refused(
        &|inputs| {
            // 1.5 x c leaves less than nothing for the rest at the corner (1, 1).
            let product = inputs.streams["product"].mass_g.checked_scale(q("1.5"));
            let product = product.unwrap();
            let rest = Expression::from(R::ONE).checked_sub(&product).unwrap();
            inputs.streams.get_mut("product").unwrap().mass_g = product;
            inputs.streams.get_mut("rest").unwrap().mass_g = rest;
        },
        ENCLOSURE,
        "can reach",
    );
    refused(
        &|inputs| {
            inputs
                .bases
                .insert("product only".into(), BTreeSet::from(["product".into()]));
        },
        ENCLOSURE,
        "not proved positive",
    );
    refused(
        &|inputs| {
            inputs
                .bases
                .insert("ghost".into(), BTreeSet::from(["ghost".into()]));
        },
        ENCLOSURE,
        "unknown stream",
    );
    // A support nobody can show to be nonempty would make every bound true of nothing.
    let x = Var::Input("x".into());
    let never = LinearConstraint {
        terms: BTreeMap::from([(x.clone(), R::ONE)]),
        relation: Relation::AtMost,
        bound: R::integer(-1),
    };
    let empty = JointSupport::new(
        BTreeMap::from([(x.clone(), range("0", "1"))]),
        vec![never],
        BTreeMap::from([(x, R::ZERO)]),
    );
    assert!(empty.unwrap_err().reason.contains("may be empty"));
}

#[test]
fn the_command_is_never_accepted_as_its_own_weighing() {
    let recipe = spec();
    let slot = "mpcm".to_owned();
    let programmed_g = recipe.basis(FEED).unwrap().fractions()[&slot];
    let bind = |measured_g: QuantityInput, programmed_g: R| {
        let balance = "synthetic balance";
        let boxes = BTreeMap::from([
            (Var::Weighed(slot.clone()), measured_g.bounds()),
            (Var::Scale(balance.into()), I::point(R::ONE)),
            (Var::Offset(balance.into()), I::point(R::ZERO)),
        ]);
        let rest = R::ONE.checked_sub(programmed_g).unwrap();
        let weighed = WeighedMass {
            programmed_g,
            measured_g,
            balance: balance.into(),
        };
        let streams = [
            ("capsules", corrected_mass(&slot, balance).unwrap()),
            ("others", rest.into()),
        ]
        .map(|(name, mass_g)| {
            let fate = Fate::InArticle;
            (name.to_owned(), Stream { mass_g, fate })
        });
        RealizedComposition::bind(
            &recipe,
            RealizedInputs {
                batch_mass_g: R::ONE,
                weighed: BTreeMap::from([(slot.clone(), weighed)]),
                streams: streams.into(),
                support: JointSupport::boxed(boxes).unwrap(),
                law: None,
                nominal: None,
                bases: BTreeMap::new(),
            },
        )
    };
    let reading = || QuantityInput::measured(range("0.08", "0.1"), "synthetic dispense").unwrap();
    assert!(bind(reading(), programmed_g).is_ok());
    let copied = bind(QuantityInput::command(programmed_g), programmed_g).unwrap_err();
    assert!(copied.reason.contains("not a reading"), "{copied}");
    let overwritten = bind(reading(), q("0.09")).unwrap_err();
    assert!(overwritten.reason.contains("differs"), "{overwritten}");
}

#[test]
fn a_law_needs_a_receipt_that_fits_its_support() {
    let inputs = product_on_a_line();
    let (x, c) = (Var::Input("x".into()), Var::Input("c".into()));
    let point = |label: &str, a: &str, b: &str| RealizationPoint {
        label: label.into(),
        values: BTreeMap::from([(x.clone(), q(a)), (c.clone(), q(b))]),
    };
    let sample = |draws| {
        let source = "synthetic draws".into();
        JointLaw::new(
            &inputs.support,
            LawReceipt::Sample(JointSample { source, draws }),
        )
    };
    let law = sample(vec![
        (point("a", "0.2", "0.8"), 3),
        (point("b", "0.6", "0.4"), 1),
    ]);
    assert_eq!(law.unwrap().source(), "synthetic draws");
    for draws in [
        vec![],
        vec![(point("a", "0.2", "0.8"), 0)],
        vec![(point("off the line", "0.2", "0.7"), 1)],
        vec![(point("a", "0.2", "0.8"), 1), (point("a", "0.6", "0.4"), 1)],
    ] {
        assert_eq!(sample(draws).unwrap_err().code.as_str(), ENCLOSURE);
    }

    let covariance = |mean: &RealizationPoint, vx: &str, vc: &str, cross: &str| {
        let receipt = LawReceipt::Covariance(Covariance {
            source: "synthetic repeatability study".into(),
            mean: mean.values.clone(),
            entries: BTreeMap::from([
                ((x.clone(), x.clone()), q(vx)),
                ((c.clone(), c.clone()), q(vc)),
                ((c.clone(), x.clone()), q(cross)),
            ]),
        });
        JointLaw::new(&inputs.support, receipt)
    };
    let middle = point("mean", "0.5", "0.5");
    // On x + c = 1 the two must move in exact opposition.
    assert!(covariance(&middle, "0.01", "0.01", "-0.01").is_ok());
    for (mean, vx, vc, cross, word) in [
        (&middle, "0.01", "0.01", "0", "equality constraint"),
        (&middle, "0.26", "0.26", "-0.26", "exceeds"),
        (&middle, "0.01", "0.01", "-0.02", "equality constraint"),
        (
            &point("off", "0.5", "0.4"),
            "0",
            "0",
            "0",
            "mean lies outside",
        ),
    ] {
        let refusal = covariance(mean, vx, vc, cross).unwrap_err();
        assert!(refusal.reason.contains(word), "{refusal}");
    }

    // Without the constraint, a correlation larger than one still has no law.
    let free = JointSupport::boxed(inputs.support.boxes().clone()).unwrap();
    let impossible = LawReceipt::Covariance(Covariance {
        source: "synthetic typing error".into(),
        mean: middle.values.clone(),
        entries: BTreeMap::from([
            ((x.clone(), x.clone()), q("0.01")),
            ((c.clone(), c.clone()), q("0.01")),
            ((c.clone(), x.clone()), q("0.02")),
        ]),
    });
    let refusal = JointLaw::new(&free, impossible).unwrap_err();
    assert!(refusal.reason.contains("semidefinite"), "{refusal}");
}

/// With `x + c <= 1` and both at least 0, the sum lies in [0, 1], so its mean limits its variance too.
#[test]
fn an_inequality_limits_the_variance_of_its_sum() {
    let (x, c) = (Var::Input("x".into()), Var::Input("c".into()));
    let row = |sign: i128| LinearConstraint {
        terms: BTreeMap::from([(x.clone(), R::integer(sign)), (c.clone(), R::integer(sign))]),
        relation: Relation::AtMost,
        bound: R::integer(sign),
    };
    let boxes = BTreeMap::from([(x.clone(), range("0", "1")), (c.clone(), range("0", "1"))]);
    let law = |rows: Vec<LinearConstraint>, mean: &str, variance: &str| {
        let mean = Values::from([(x.clone(), q(mean)), (c.clone(), q(mean))]);
        let support = JointSupport::new(boxes.clone(), rows, mean.clone()).unwrap();
        let entries = [&x, &c].map(|var| ((var.clone(), var.clone()), q(variance)));
        let source = "synthetic repeatability study".into();
        let receipt = Covariance {
            source,
            mean,
            entries: entries.into(),
        };
        JointLaw::new(&support, LawReceipt::Covariance(receipt))
    };
    // A mean sum of 0.8 allows a variance of 0.2 * 0.8, shared here by two independent variables.
    assert!(law(vec![row(1)], "0.4", "0.08").is_ok());
    for (rows, mean, variance) in [
        (vec![row(1)], "0.4", "0.081"),
        // The mean sum is already the largest possible, so the sum cannot vary.
        (vec![row(1)], "0.5", "0.01"),
        // The same line written as two inequalities.
        (vec![row(1), row(-1)], "0.5", "0.01"),
    ] {
        let refusal = law(rows, mean, variance).unwrap_err();
        assert!(refusal.reason.contains("constrained sum"), "{refusal}");
    }
}

/// A batch is refused when it is bound, not later, if its record could not be read back.
#[test]
fn a_record_too_large_to_read_back_is_refused_when_bound() {
    let mut inputs = two_streams(range("0.5", "2"), range("0.5", "2"));
    let mut boxes = inputs.support.boxes().clone();
    boxes.extend((0..30).map(|i| (Var::Input(format!("reading {i}")), range("0", "1"))));
    inputs.support = JointSupport::boxed(boxes).unwrap();
    let values = inputs.support.witness().clone();
    let bind = |count: usize| {
        let draws = (0..count)
            .map(|i| {
                (
                    RealizationPoint {
                        label: format!("draw {i}"),
                        values: values.clone(),
                    },
                    1,
                )
            })
            .collect();
        let source = "synthetic draws".into();
        let mut inputs = inputs.clone();
        inputs.law = Some(LawReceipt::Sample(JointSample { source, draws }));
        RealizedComposition::bind(&spec(), inputs)
    };
    let small = bind(10).unwrap();
    assert_eq!(
        RealizedComposition::from_bytes(&spec(), &small.to_bytes()).unwrap(),
        small
    );
    let refusal = bind(4096).unwrap_err();
    assert!(refusal.reason.contains("read back"), "{refusal}");
}

#[test]
fn a_record_reads_back_whole_and_edited_bounds_are_refused() {
    let recipe = spec();
    let mut inputs = product_on_a_line();
    let values = inputs.support.witness().clone();
    let (x, c) = (Var::Input("x".into()), Var::Input("c".into()));
    inputs.nominal = Some(RealizationPoint {
        label: "middle".into(),
        values: values.clone(),
    });
    for law in [
        None,
        Some(LawReceipt::Sample(JointSample {
            source: "synthetic draws".into(),
            draws: vec![(
                RealizationPoint {
                    label: "a".into(),
                    values: values.clone(),
                },
                2,
            )],
        })),
        Some(LawReceipt::Covariance(Covariance {
            source: "synthetic study".into(),
            mean: values.clone(),
            entries: BTreeMap::from([
                ((c.clone(), c.clone()), q("0.01")),
                ((c.clone(), x.clone()), q("-0.01")),
                ((x.clone(), x.clone()), q("0.01")),
            ]),
        })),
    ] {
        inputs.law = law;
        let realized = RealizedComposition::bind(&recipe, inputs.clone()).unwrap();
        let bytes = realized.to_bytes();
        let back = RealizedComposition::from_bytes(&recipe, &bytes).unwrap();
        assert_eq!(back, realized);
        assert_eq!(back.reference(), realized.reference());
        // The last field is the residual gap of the last receipt, a derived value.
        let mut edited = bytes.clone();
        *edited.last_mut().unwrap() ^= 1;
        assert!(RealizedComposition::from_bytes(&recipe, &edited).is_err());
        for at in 0..bytes.len() {
            let mut edited = bytes.clone();
            edited[at] ^= 1;
            // An edit either refuses or is a different, fully rechecked batch. It never passes as this one.
            if let Ok(other) = RealizedComposition::from_bytes(&recipe, &edited) {
                assert_ne!(other, realized, "byte {at}");
                assert_ne!(other.reference(), realized.reference(), "byte {at}");
            }
        }
        assert!(RealizedComposition::from_bytes(&recipe, &bytes[..bytes.len() - 1]).is_err());
        assert!(
            RealizedComposition::from_bytes(&recipe, &[bytes.as_slice(), &[0]].concat()).is_err()
        );
    }
    // The same record offered for a recipe with one more part of capsules.
    let another = FOAM.replacen("amount = \"15\"", "amount = \"16\"", 1);
    let other = RecipeDecl::from_toml(&another).unwrap().compile().unwrap();
    assert_ne!(other.spec.id(), recipe.id());
    let realized = RealizedComposition::bind(&recipe, inputs).unwrap();
    let refusal = RealizedComposition::from_bytes(&other.spec, &realized.to_bytes()).unwrap_err();
    assert!(refusal.reason.contains("another recipe"), "{refusal}");
}

/// Every slot weighed on one of two balances, a capsule with an uncertain core share, and CO2 that partly escapes.
fn random_batch(recipe: &FormulationSpec, rng: &mut Rng) -> RealizedInputs {
    let total = R::integer(120 + rng.below(80) as i128);
    let mut boxes = BTreeMap::new();
    for balance in ["balance A", "balance B"] {
        let scale = 990 + rng.below(15) as i128;
        let offset = rng.below(5) as i128 - 2;
        boxes.insert(
            Var::Scale(balance.into()),
            I::new(
                R::new(scale, 1000).unwrap(),
                R::new(scale + 3, 1000).unwrap(),
            )
            .unwrap(),
        );
        boxes.insert(
            Var::Offset(balance.into()),
            I::new(
                R::new(offset, 1000).unwrap(),
                R::new(offset + 2, 1000).unwrap(),
            )
            .unwrap(),
        );
    }
    let mut weighed = BTreeMap::new();
    let mut others = Expression::default();
    let mut capsule = Expression::default();
    for (slot, share) in recipe.basis(FEED).unwrap().fractions() {
        let programmed_g = share.checked_mul(total).unwrap();
        let centigrams = programmed_g.checked_mul(R::integer(100)).unwrap();
        let near = centigrams.numerator() / centigrams.denominator() + rng.below(9) as i128 + 1;
        let reading = I::new(R::new(near, 100).unwrap(), R::new(near + 2, 100).unwrap()).unwrap();
        let balance = ["balance A", "balance B"][rng.below(2)];
        boxes.insert(Var::Weighed(slot.clone()), reading);
        let mass = corrected_mass(slot, balance).unwrap();
        if slot == "mpcm" {
            capsule = mass;
        } else {
            others = others.checked_add(&mass).unwrap();
        }
        let measured_g = QuantityInput::measured(reading, "synthetic dispense").unwrap();
        let mass = WeighedMass {
            programmed_g,
            measured_g,
            balance: balance.into(),
        };
        weighed.insert(slot.clone(), mass);
    }
    let (extent, retained, core) = (
        Var::Extent("synthetic water reaction".into()),
        Var::Retained("CO2".into()),
        Var::Input("core share".into()),
    );
    let percent = |low: usize, width: usize| {
        I::new(
            R::new(low as i128, 100).unwrap(),
            R::new((low + width) as i128, 100).unwrap(),
        )
        .unwrap()
    };
    boxes.insert(extent.clone(), percent(2 + rng.below(4), rng.below(5)));
    boxes.insert(retained.clone(), percent(rng.below(50), rng.below(50)));
    boxes.insert(core.clone(), percent(70 + rng.below(15), rng.below(15)));
    let formed = Expression::from(extent).checked_scale(q("44.009")).unwrap();
    let kept = formed.checked_mul(&retained.into()).unwrap();
    let escaped = formed.checked_sub(&kept).unwrap();
    let inner = capsule.checked_mul(&core.into()).unwrap();
    let streams = [
        ("core", inner.clone(), Fate::InArticle),
        (
            "shell",
            capsule.checked_sub(&inner).unwrap(),
            Fate::InArticle,
        ),
        (
            "matrix",
            others.checked_sub(&escaped).unwrap(),
            Fate::InArticle,
        ),
        ("gas", escaped, Fate::Escaped),
    ]
    .map(|(name, mass_g, fate)| (name.to_owned(), Stream { mass_g, fate }));
    RealizedInputs {
        batch_mass_g: total,
        weighed,
        streams: streams.into(),
        support: JointSupport::boxed(boxes).unwrap(),
        law: None,
        nominal: None,
        bases: BTreeMap::from([(
            FINAL_AFTER_CO2.into(),
            ["core", "shell", "matrix"].map(str::to_owned).into(),
        )]),
    }
}

/// Generator: [`random_batch`] over one commanded recipe, then one random supported point. A failing case prints its
/// seed; `FCHEM_TEST_SEED` replays it.
#[test]
fn random_batches_never_change_the_command_and_every_realization_closes() {
    const CASES: usize = 1000;
    let started = Instant::now();
    let seed = master_seed(55_401);
    let mut rng = Rng::new(seed);
    let recipe = spec();
    let command = recipe.id();
    let mut references = BTreeSet::new();
    let mut exact = 0;
    for case in 0..CASES {
        let inputs = random_batch(&recipe, &mut rng);
        let values: Values = inputs
            .support
            .boxes()
            .iter()
            .map(|(var, range)| {
                let step = R::new(rng.below(5) as i128, 4).unwrap();
                let width = range.hi().checked_sub(range.lo()).unwrap();
                let value = range.lo().checked_add(width.checked_mul(step).unwrap());
                (var.clone(), value.unwrap())
            })
            .collect();
        let label = format!("seed={seed} case={case} recipe={command:?}");
        let realized =
            RealizedComposition::bind(&recipe, inputs).unwrap_or_else(|e| panic!("{label}: {e}"));
        let point = realized
            .evaluate(&values)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let sum = |masses: &mut dyn Iterator<Item = R>| {
            masses.fold(R::ZERO, |a, b| a.checked_add(b).unwrap())
        };
        let dispensed = realized.weighed().iter().map(|(slot, mass)| {
            let scale = values[&Var::Scale(mass.balance.clone())];
            let offset = values[&Var::Offset(mass.balance.clone())];
            let reading = values[&Var::Weighed(slot.clone())];
            reading
                .checked_mul(scale)
                .unwrap()
                .checked_add(offset)
                .unwrap()
        });
        assert_eq!(
            sum(&mut point.mass_g.values().copied()),
            sum(&mut dispensed.into_iter()),
            "{label}"
        );
        let shares = &point.fractions[FINAL_AFTER_CO2];
        assert_eq!(sum(&mut shares.values().copied()), R::ONE, "{label}");
        let basis = &realized.bases()[FINAL_AFTER_CO2];
        for (stream, share) in shares {
            let receipt = &basis.enclosures()[stream];
            assert!(receipt.bounds().contains(*share), "{label} {stream}");
            exact += usize::from(receipt.status() == EnclosureStatus::Exact);
        }
        assert_eq!(realized.commanded(), command, "{label}");
        assert_eq!(spec().id(), command, "{label}");
        let back = RealizedComposition::from_bytes(&recipe, &realized.to_bytes());
        assert_eq!(back.unwrap(), realized, "{label}");
        references.insert(realized.reference());
    }
    assert_eq!(
        references.len(),
        CASES,
        "seed={seed}: every batch has its own reference"
    );
    println!("{exact} of {} fraction bounds are exact", 3 * CASES);
    let mut log = Log::new("joint_realization.jsonl", "BD-554.01");
    log.record(
        "formulation-id-invariance",
        vec![
            ("seed".into(), Input::Seed(seed)),
            ("recipe".into(), input_of(FOAM)),
            (
                "generator".into(),
                input_of(include_str!("joint_realization.rs")),
            ),
        ],
        vec![
            ("cases".into(), CASES.to_string()),
            ("exact_bounds".into(), exact.to_string()),
        ],
        "PASS",
        None,
        started,
    );
    log.emit();
}
