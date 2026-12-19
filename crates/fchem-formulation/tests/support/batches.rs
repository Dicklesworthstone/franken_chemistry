//! Synthetic batches shared by the §31.8 tests. Include it beside `support` with `#[path = "support/batches.rs"]`.
#![allow(dead_code)]

use crate::support::q;
use fchem_formulation::basis::joint::{
    Expression, Fate, JointSupport, LinearConstraint, RealizedInputs, Relation, Stream, Values,
    Var, WeighedMass, corrected_mass,
};
use fchem_formulation::basis::{FEED, FINAL_AFTER_CO2};
use fchem_formulation::recipe::RecipePuContext;
use fchem_formulation::{
    FoamGasSupport, FormulationSpec, QuantityInput, Rational as R, RationalInterval as I,
    RecipeDecl, WaterReaction,
};
use std::collections::BTreeMap;

pub const FOAM: &str = include_str!("../data/recipes/illustrative-visco-pcm-b.toml");
pub const A: &str = "balance A";
pub const B: &str = "balance B";

pub fn range(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}

pub fn spec() -> FormulationSpec {
    RecipeDecl::from_toml(FOAM).unwrap().compile().unwrap().spec
}

pub fn sum(masses: impl IntoIterator<Item = R>) -> R {
    masses
        .into_iter()
        .fold(R::ZERO, |a, b| a.checked_add(b).unwrap())
}

/// The recipe's CO2 over its datasheet OH and NCO ranges.
pub fn gas(retained: I) -> FoamGasSupport {
    let recipe = RecipeDecl::from_toml(FOAM).unwrap();
    let bound = recipe
        .bind_pu(&RecipePuContext {
            batch_mass_g: spec().basis_total(FEED),
            residual_water_g: QuantityInput::command(R::ZERO),
            inactive: ["surfactant", "catalysts", "mpcm"]
                .map(|slot| (slot.to_owned(), "illustrative inactive slot".to_owned()))
                .into(),
        })
        .unwrap();
    let retained = QuantityInput::illustrative(retained, "synthetic retention").unwrap();
    FoamGasSupport::from_bound(
        bound.bound(),
        WaterReaction::ExhaustLimitingReagent,
        retained,
    )
    .unwrap()
}

/// The §31.6 foam at its nominal OH number and NCO content. Only the CO2 lost and the capsule's core share vary.
pub fn section_31_6() -> RealizedInputs {
    let compiled = RecipeDecl::from_toml(FOAM).unwrap().compile().unwrap();
    let rows = compiled.final_after_co2_rows("mpcm").unwrap();
    let batch_mass_g = rows
        .final_mass
        .hi()
        .checked_add(rows.co2_loss.lo())
        .unwrap();
    let lost = Var::Extent("CO2 lost, in grams".into());
    let core = Var::Input("core".into());
    let capsule = Expression::from(q("15"));
    let inner = capsule.checked_mul(&core.clone().into()).unwrap();
    let matrix = Expression::from(batch_mass_g)
        .checked_sub(&capsule)
        .unwrap()
        .checked_sub(&lost.clone().into())
        .unwrap();
    let shell = capsule.checked_sub(&inner).unwrap();
    let streams = [
        ("core", inner, Fate::InArticle),
        ("shell", shell, Fate::InArticle),
        ("matrix", matrix, Fate::InArticle),
        ("gas", lost.clone().into(), Fate::Escaped),
    ]
    .map(|(name, mass_g, fate)| (name.to_owned(), Stream { mass_g, fate }));
    let article = ["core", "shell", "matrix"].map(str::to_owned);
    let everything = ["core", "shell", "matrix", "gas"].map(str::to_owned);
    RealizedInputs {
        batch_mass_g,
        weighed: BTreeMap::new(),
        streams: streams.into(),
        support: JointSupport::boxed(BTreeMap::from([
            (lost, rows.co2_loss),
            (core, range("0.8", "0.9")),
        ]))
        .unwrap(),
        law: None,
        nominal: None,
        bases: BTreeMap::from([
            (FINAL_AFTER_CO2.into(), article.into()),
            (FEED.into(), everything.into()),
        ]),
    }
}

/// Each slot's reading and the balance it was weighed on.
pub type Readings = BTreeMap<String, (R, &'static str)>;

/// Every slot on balance A, near its programmed mass.
pub fn on_one_balance(recipe: &FormulationSpec) -> Readings {
    recipe
        .basis(FEED)
        .unwrap()
        .fractions()
        .iter()
        .map(|(slot, share)| {
            let centigrams = share.checked_mul(R::integer(16_500)).unwrap();
            let reading = centigrams.numerator() / centigrams.denominator() + 1;
            (slot.clone(), (R::new(reading, 100).unwrap(), A))
        })
        .collect()
}

/// A 165 g feed with one exact reading per slot and an uncertain scale and offset per balance.
pub fn weighed_feed(recipe: &FormulationSpec, readings: &Readings) -> RealizedInputs {
    let total = R::integer(165);
    let mut boxes = BTreeMap::new();
    let (mut weighed, mut streams) = (BTreeMap::new(), BTreeMap::new());
    for (slot, share) in recipe.basis(FEED).unwrap().fractions() {
        let (reading, balance) = readings[slot];
        let reading = I::point(reading);
        boxes.insert(Var::Weighed(slot.clone()), reading);
        boxes.insert(Var::Scale(balance.into()), range("0.9", "1.1"));
        boxes.insert(Var::Offset(balance.into()), range("-0.005", "0.005"));
        let mass = WeighedMass {
            programmed_g: share.checked_mul(total).unwrap(),
            measured_g: QuantityInput::measured(reading, "synthetic dispense").unwrap(),
            balance: balance.into(),
        };
        weighed.insert(slot.clone(), mass);
        let stream = Stream {
            mass_g: corrected_mass(slot, balance).unwrap(),
            fate: Fate::InArticle,
        };
        streams.insert(slot.clone(), stream);
    }
    RealizedInputs {
        batch_mass_g: total,
        weighed,
        bases: BTreeMap::from([(FEED.into(), streams.keys().cloned().collect())]),
        streams,
        support: JointSupport::boxed(boxes).unwrap(),
        law: None,
        nominal: None,
    }
}

/// The readings with a scale and an offset for each balance named in `calibration`.
pub fn calibrated(readings: &Readings, calibration: &[(&str, R, R)]) -> Values {
    let mut values: Values = readings
        .iter()
        .map(|(slot, (reading, _))| (Var::Weighed(slot.clone()), *reading))
        .collect();
    for (balance, scale, offset) in calibration {
        values.insert(Var::Scale((*balance).into()), *scale);
        values.insert(Var::Offset((*balance).into()), *offset);
    }
    values
}

/// `a * b` grams of a 1 g batch, with `a + b` fixed, so the feasible set is a line through the box.
pub fn product_on_a_line(each: I, total: &str, start: [&str; 2]) -> RealizedInputs {
    let (a, b) = (Var::Input("a".into()), Var::Input("b".into()));
    let line = LinearConstraint {
        terms: BTreeMap::from([(a.clone(), R::ONE), (b.clone(), R::ONE)]),
        relation: Relation::Equal,
        bound: q(total),
    };
    let support = JointSupport::new(
        BTreeMap::from([(a.clone(), each), (b.clone(), each)]),
        vec![line],
        Values::from([(a.clone(), q(start[0])), (b.clone(), q(start[1]))]),
    )
    .unwrap();
    let product = Expression::from(a).checked_mul(&b.into()).unwrap();
    let rest = Expression::from(R::ONE).checked_sub(&product).unwrap();
    let streams = [("product", product), ("everything else", rest)].map(|(name, mass_g)| {
        let fate = Fate::InArticle;
        (name.to_owned(), Stream { mass_g, fate })
    });
    let names = streams.iter().map(|(name, _)| name.clone()).collect();
    RealizedInputs {
        batch_mass_g: R::ONE,
        weighed: BTreeMap::new(),
        streams: streams.into(),
        support,
        law: None,
        nominal: None,
        bases: BTreeMap::from([(FEED.into(), names)]),
    }
}

/// Streams `a` and `b` of a 5 g batch, with a basis of just those two.
pub fn two_streams(each_a: I, each_b: I) -> RealizedInputs {
    let (a, b) = (Var::Input("a".into()), Var::Input("b".into()));
    let rest = Expression::from(R::integer(5))
        .checked_sub(&a.clone().into())
        .unwrap()
        .checked_sub(&b.clone().into())
        .unwrap();
    let boxes = BTreeMap::from([(a.clone(), each_a), (b.clone(), each_b)]);
    let streams = [("a", a.into()), ("b", b.into()), ("rest", rest)].map(|(name, mass_g)| {
        let fate = Fate::InArticle;
        (name.to_owned(), Stream { mass_g, fate })
    });
    RealizedInputs {
        batch_mass_g: R::integer(5),
        weighed: BTreeMap::new(),
        streams: streams.into(),
        support: JointSupport::boxed(boxes).unwrap(),
        law: None,
        nominal: None,
        bases: BTreeMap::from([("a and b".into(), ["a", "b"].map(str::to_owned).into())]),
    }
}
