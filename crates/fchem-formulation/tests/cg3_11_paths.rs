//! BD-075.13, G-VV-CG3-11 (plan §48.6) for commanded compositions: every admissible conversion path gives one answer.
//! The arithmetic is exact, so the composed bound is 0 and paths are compared for equality.
//!
//! | Quantity | Paths |
//! |---|---|
//! | every derived basis | `mass_g`; `mass_g` rescaled; `mass_fraction`; `pphp`; `pphp` converted back to `mass_g` |
//! | active-hydrogen equivalents | from the OH number; from the equivalent weight it implies; from the mass in two portions |
//! | isocyanate index | from NCO%; from the NCO equivalent weight; with both masses rescaled |
//!
//! Planted: pphp read as percent of the whole feed, the molar mass of NCO rounded to 42, and pphp converted back
//! against the feed total instead of the polyol total. Each must disagree with the mass path.
//!
//! What green does NOT prove: agreement for ranges (each path then encloses, and the enclosures may differ), that a
//! card's OH number or NCO% is right, or anything outside the generator (2 to 16 slots).

mod support;

use fchem_elements::Result;
use fchem_formulation::basis::FEED;
use fchem_formulation::equivalents::{
    Conversion, achieved_index, eq_from_ew, eq_oh, ew_nco, ew_oh, isocyanate_index, mass_to_parts,
    parts_to_mass,
};
use fchem_formulation::units::{EquivalentWeight, NcoContent, OhNumber, QuantityInput, Unit};
use fchem_formulation::{
    BasisDecl, FormulationSpec, IngredientRef, Rational as R, RationalInterval as I, Role, Slot,
};
use fchem_molgraph::read_smiles;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::time::Instant;
use support::{Log, Rng, master_seed, q};

const CASES: usize = 400;
const PPHP: Unit = Unit::PartsPerHundredPolyol;

type Amounts = BTreeMap<String, R>;

struct Case {
    slots: BTreeMap<String, Slot>,
    masses: Amounts,
    reference: BTreeSet<String>,
    polyol_g: R,
    scale: R,
    oh: R,
    nco_percent: R,
}

fn mul(a: R, b: R) -> R {
    a.checked_mul(b).unwrap()
}

fn div(a: R, b: R) -> R {
    a.checked_div(b).unwrap()
}

fn sum(values: impl IntoIterator<Item = R>) -> R {
    values
        .into_iter()
        .try_fold(R::ZERO, |acc, v| acc.checked_add(v))
        .unwrap()
}

/// A rational in (0, `below` / 100].
fn hundredths(rng: &mut Rng, below: usize) -> R {
    R::new(1 + rng.below(below) as i128, 100).unwrap()
}

fn case(rng: &mut Rng, pool: &[IngredientRef]) -> Case {
    let n = 2 + rng.below(15);
    let roles = [Role::Polyol, Role::Filler, Role::Solvent, Role::Plasticizer];
    let packages = [None, Some("A"), Some("B")];
    let (mut slots, mut masses) = (BTreeMap::new(), BTreeMap::new());
    for index in 0..n {
        // The first slot is a polyol and the last is not, so pphp always has a reference and something outside it.
        let role = match index {
            0 => Role::Polyol,
            i if i == n - 1 => Role::Catalyst,
            _ => roles[rng.below(roles.len())],
        };
        let package = packages[rng.below(3)].map(str::to_owned);
        let ingredient = pool[rng.below(pool.len())].clone();
        let slot = Slot::new(ingredient, role, package, None).unwrap();
        let slot = if index == 0 {
            slot.with_volatile(false)
        } else {
            slot
        };
        let name = format!("s{index:02}");
        slots.insert(name.clone(), slot);
        masses.insert(name, hundredths(rng, 100_000));
    }
    let reference: BTreeSet<String> = slots
        .iter()
        .filter(|(_, s)| s.role() == Role::Polyol)
        .map(|(name, _)| name.clone())
        .collect();
    Case {
        polyol_g: sum(reference.iter().map(|name| masses[name])),
        slots,
        masses,
        reference,
        scale: R::new(1 + rng.below(97) as i128, 1 + rng.below(89) as i128).unwrap(),
        oh: hundredths(rng, 60_000),
        // From 1 % to 50 %: `NcoContent` refuses a lower value as a mass fraction.
        nco_percent: R::new(100 + rng.below(4_901) as i128, 100).unwrap(),
    }
}

/// The value of a conversion whose inputs are all points.
fn point(conversion: Result<Conversion>) -> R {
    let value = conversion.unwrap().value;
    assert_eq!(value.lo(), value.hi(), "point inputs give a point");
    value.lo()
}

fn stated(value: R) -> QuantityInput {
    QuantityInput::specified(I::point(value), "generated path-test value").unwrap()
}

fn each(amounts: &Amounts, f: impl Fn(R) -> R) -> Amounts {
    amounts
        .iter()
        .map(|(name, v)| (name.clone(), f(*v)))
        .collect()
}

/// Every basis derived from `amounts` entered on `basis`.
fn bases(case: &Case, amounts: Amounts, basis: BasisDecl) -> BTreeMap<String, Amounts> {
    FormulationSpec::from_amounts(case.slots.clone(), amounts, basis)
        .unwrap()
        .derived()
        .iter()
        .map(|(name, simplex)| (name.clone(), simplex.fractions().clone()))
        .collect()
}

fn parts(case: &Case) -> Amounts {
    each(&case.masses, |m| {
        point(mass_to_parts(m, case.polyol_g, PPHP))
    })
}

/// The first path that disagrees with the first one, if any.
fn disagreement<T: PartialEq + Debug>(paths: &[(&str, T)]) -> Option<String> {
    let (first, want) = &paths[0];
    paths[1..]
        .iter()
        .find(|(_, got)| got != want)
        .map(|(name, got)| format!("{name} gives {got:?}; {first} gives {want:?}"))
}

fn pool() -> Vec<IngredientRef> {
    [
        "O", "CCO", "OCCO", "CCCCO", "CC(=O)O", "OCC(O)CO", "CC(C)=O",
    ]
    .iter()
    .map(|s| IngredientRef::Molecule(read_smiles(s).unwrap().id().unwrap()))
    .collect()
}

#[test]
fn cg3_11_honest_every_conversion_path_gives_one_composition_and_index() {
    let started = Instant::now();
    let mut log = Log::new("cg3_11_formulation_honest.jsonl", "BD-075.13");
    let seed = master_seed(0x0007_5311);
    let (mut rng, pool) = (Rng::new(seed), pool());
    for index in 0..CASES {
        let c = case(&mut rng, &pool);
        let at = format!("seed {seed} case {index}");
        let total = sum(c.masses.values().copied());
        let pphp = parts(&c);
        let back = each(&pphp, |p| point(parts_to_mass(p, c.polyol_g, PPHP)));
        assert_eq!(back, c.masses, "{at}: pphp and back is not the identity");
        let reference = c.reference.clone();
        let composition = [
            ("mass_g", bases(&c, c.masses.clone(), BasisDecl::MassGrams)),
            (
                "mass_g rescaled",
                bases(
                    &c,
                    each(&c.masses, |m| mul(m, c.scale)),
                    BasisDecl::MassGrams,
                ),
            ),
            (
                "mass_fraction",
                bases(
                    &c,
                    each(&c.masses, |m| div(m, total)),
                    BasisDecl::MassFraction,
                ),
            ),
            ("pphp", bases(&c, pphp, BasisDecl::Pphp { reference })),
            ("pphp to mass_g", bases(&c, back, BasisDecl::MassGrams)),
        ];
        assert!(composition[0].1.contains_key(FEED));
        assert_eq!(disagreement(&composition), None, "{at}");

        let polyol = c.masses["s00"];
        let oh = OhNumber::new(stated(c.oh)).unwrap();
        let ew = EquivalentWeight::new(stated(point(ew_oh(&oh)))).unwrap();
        let portion = div(polyol, R::integer(3));
        let rest = polyol.checked_sub(portion).unwrap();
        let equivalents = [
            ("OH number", point(eq_oh(polyol, &oh))),
            ("equivalent weight", point(eq_from_ew(polyol, &ew))),
            (
                "two portions",
                sum([point(eq_oh(portion, &oh)), point(eq_from_ew(rest, &ew))]),
            ),
        ];
        assert_eq!(disagreement(&equivalents), None, "{at}");

        let isocyanate = c.masses[&format!("s{:02}", c.masses.len() - 1)];
        let nco = NcoContent::new(stated(c.nco_percent)).unwrap();
        let ew = EquivalentWeight::new(stated(point(ew_nco(&nco)))).unwrap();
        let active_h = I::point(equivalents[0].1);
        let scaled_h = point(eq_oh(mul(polyol, c.scale), &oh));
        let index = [
            ("NCO%", point(achieved_index(isocyanate, &nco, active_h))),
            (
                "NCO equivalent weight",
                point(isocyanate_index(
                    eq_from_ew(isocyanate, &ew).unwrap().value,
                    active_h,
                )),
            ),
            (
                "both masses rescaled",
                point(achieved_index(
                    mul(isocyanate, c.scale),
                    &nco,
                    I::point(scaled_h),
                )),
            ),
        ];
        assert_eq!(disagreement(&index), None, "{at}");
    }
    log.property("cg3-11/formulation/honest", seed, CASES, true, started);
    log.emit();
}

#[test]
fn cg3_11_planted_wrong_conversions_disagree_with_the_mass_path() {
    let started = Instant::now();
    let mut log = Log::new("cg3_11_formulation_planted.jsonl", "BD-075.13");
    let seed = master_seed(0x0007_5333);
    let (mut rng, pool) = (Rng::new(seed), pool());
    for index in 0..CASES {
        let c = case(&mut rng, &pool);
        let at = format!("seed {seed} case {index}");
        let total = sum(c.masses.values().copied());
        let feed = bases(&c, c.masses.clone(), BasisDecl::MassGrams)[FEED].clone();
        let percent = each(&parts(&c), |p| div(p, R::integer(100)));
        assert!(
            disagreement(&[("mass_g", feed), ("pphp as percent of the feed", percent)]).is_some(),
            "{at}: pphp read as percent passed"
        );

        let polyol = c.masses["s00"];
        let oh = OhNumber::new(stated(c.oh)).unwrap();
        let active_h = point(eq_oh(polyol, &oh));
        let against_feed = point(parts_to_mass(parts(&c)["s00"], total, PPHP));
        assert!(
            disagreement(&[
                ("mass_g", active_h),
                (
                    "pphp against the feed total",
                    point(eq_oh(against_feed, &oh))
                ),
            ])
            .is_some(),
            "{at}: pphp converted against the feed total passed"
        );

        let isocyanate = c.masses[&format!("s{:02}", c.masses.len() - 1)];
        let nco = NcoContent::new(stated(c.nco_percent)).unwrap();
        let rounded = EquivalentWeight::new(stated(div(q("4200"), c.nco_percent))).unwrap();
        let active_h = I::point(active_h);
        assert!(
            disagreement(&[
                ("NCO%", point(achieved_index(isocyanate, &nco, active_h))),
                (
                    "NCO rounded to 42 g/mol",
                    point(isocyanate_index(
                        eq_from_ew(isocyanate, &rounded).unwrap().value,
                        active_h,
                    )),
                ),
            ])
            .is_some(),
            "{at}: a rounded NCO molar mass passed"
        );
    }
    log.property("cg3-11/formulation/planted", seed, CASES, true, started);
    log.emit();
}
