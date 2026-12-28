//! `fchem structure inspect`: what one SMILES says about a molecule (FW-76.10).
//!
//! `fchem-molgraph` reads the structure and counts the groups, and `fchem-elements` gives the molar mass. This module
//! defines the reactive groups that a recipe file has a number for, and writes the record.

use fchem_elements::isotope::{
    AtomKey, IsotopicDeclaration, LabelledCounts, MassBasis, MolarMassClaim, molar_mass_claim,
};
use fchem_elements::molar_mass::MolarMassUnit;
use fchem_elements::nuclide::NuclideMassTable;
use fchem_elements::table::AtomicWeightTable;
use fchem_elements::{Rational, RationalInterval};
use fchem_formula::Formula;
use fchem_formulation::equivalents::pu_constants;
use fchem_molgraph::{
    AromaticForm, AtomExpr, AtomPrimitive, BondExpr, BondOrder, BondPrimitive, ElementAromaticity,
    MolGraph, Molecule, Refusal, SmartsPattern, StereoState, parse_smarts, read_smiles,
    write_canonical_smiles,
};

use crate::compare::decimal;
use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem structure inspect SMILES [--count SMARTS ...]";

const LIMITATIONS: [&str; 7] = [
    "This describes the structure as written. It does not say that a substance exists, is pure or is in a bottle.",
    "The numbers for a recipe are those of the pure compound. For a commercial lot use its certificate.",
    "Only the patterns shown are counted. Silanols, oximes, amidines, amino groups beside a C=N in a ring of five such as in 2-aminothiazole, anhydrides and ionised groups are not, although some of them react with isocyanate or base.",
    "An eq_weight is for isocyanate: each nitrogen that has hydrogen counts once. An epoxy resin uses every hydrogen on nitrogen, so its hydrogen equivalent weight is lower.",
    "Alcohols, phenols, thiols and amines react with isocyanate at very different rates.",
    "count is the number of different sets of atoms that match the pattern, so overlapping groups each count.",
    "stereo_open counts centers with four neighbours and C=C or C=N bonds that the structure leaves open. It does not see sulfoxides, phosphines and allenes, and in a cage it can count centers that have no other form.",
];
/// Added where they apply.
const OF_PATTERNS: &str = "In a pattern, small letters match rings with alternating double bonds that can shift, such as benzene and pyridine. Thiophene, furan, pyrrole and the azoles are read with fixed double bonds: c1ccsc1 finds none of them, and C1=CSC=C1 does.";
const OF_IONS: &str = "The mass is that of the neutral atoms. An electron weighs 0.00055 g/mol, and the missing or extra ones are not counted.";
const OF_WATER: &str = "PU-CONV-1 counts two equivalents per water molecule. Its equivalent_mass uses the mass of the whole structure divided by twice the water count.";
const OF_MUTUAL: &str = "This input includes both isocyanate and a potentially reactive partner. Group counts alone cannot establish the available quantities. No group gets a number for a recipe.";

/// What a recipe file asks for: the key, and how the number follows from the mass per group.
#[derive(Clone, Copy)]
enum Number {
    /// `nco_pct`: grams of NCO in 100 g.
    Nco,
    /// `oh_number` or `acid_number`: milligrams of KOH for one gram.
    Koh(&'static str),
    /// `eq_weight`: grams for one mole of groups.
    Weight,
}

const ISOCYANATE: &str = "[NX2]=[CX2]=[OX1]";
/// On carbon, and not the OH of an acid, amide or thioacid.
const HYDROXYL: &str = "[OX2H][#6;!$([#6]=[#7,#8,#16])]";
/// N-H of an amine or a hydrazide end, and not that of an amide, urethane, urea, amidine, sulfonamide, cyanamide, nitramine
/// or nitrosamine. The last part leaves out the N-H of pyrrole, carbazole and the azoles: in a ring of five, between two
/// atoms with a double or aromatic bond. The N-H of indoline has one such neighbour and counts.
const AMINE: &str = "[NX3;!H0;+0;!$(N[#6]=[#7,#8,#16]);!$(N[#6]#[#7]);!$(N[#8,#15,#16]);!$(N[#7]=[#8]);!$(N1[#6X3,#7X2]~*~*~[#6X3,#7X2]1)]";
const THIOL: &str = "[SX2H][#6;!$([#6]=[#7,#8,#16])]";
const WATER: &str = "[OX2H2]";
const ACID: &str = "[OX2H][CX3]=[OX1]";
/// Sulfonic, sulfinic, phosphonic and phosphoric acids and their acid esters, those with sulfur in place of oxygen, and
/// thiocarboxylic acids. KOH titrates them together with the carboxylic acids.
const OTHER_ACID: &str =
    "[$([OX2H,SX2H][#15,#16]=[OX1,SX1]),$([SX2H][#6]=[OX1,SX1]),$([OX2H][#6]=[SX1])]";

/// The most characters in a pattern, and the most partial matches that its search may visit. A longer search is refused
/// before it starts, with the reason, and not only when the wall limit ends the program.
const LONGEST_PATTERN: usize = 1000;
const MOST_MATCHES: u64 = 200_000;

fn chemical(refusal: &Refusal, given: &str) -> Refused {
    Refused::typed(
        refusal.code.as_str(),
        format!("{given:?}: {}", refusal.reason),
        refusal.next_actions.join(" "),
    )
}

/// A name or an abbreviation, as in `ethanol` or `HDI`, is refused by the SMILES grammar. Say first that fchem reads
/// SMILES and not names (fc-bd-001-x1zf1). A name has a run of three lowercase letters with one that is no aromatic atom.
fn named(mut refused: Refused, given: &str) -> Refused {
    let name = given
        .split(|c: char| !c.is_ascii_lowercase())
        .any(|run| run.len() >= 3 && run.chars().any(|c| !"bcnops".contains(c)));
    let abbreviation =
        (2..=6).contains(&given.len()) && given.chars().all(|c| c.is_ascii_uppercase());
    // `CCO ethanol` is SMILES with a title after it, not a name.
    let titled = given
        .split_whitespace()
        .next()
        .is_some_and(|first| first != given && read_smiles(first).is_ok());
    if refused.code == "FCHEM-IO-SMILES-SYNTAX"
        && !given.contains('[')
        && !titled
        && (name || abbreviation)
    {
        refused.fix = format!(
            "fchem reads a structure written in SMILES, not a name or an abbreviation: ethanol, for example, is CCO. {}",
            refused.fix
        );
    }
    refused
}

/// Whether every, or any, of these holds. `None` is unknown.
fn every(items: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut all = Some(true);
    for item in items {
        match item {
            Some(false) => return Some(false),
            Some(true) => {}
            None => all = None,
        }
    }
    all
}

fn any(items: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    every(items.map(|item| item.map(|holds| !holds))).map(|none| !none)
}

/// Whether the atom at `place` fits the expression, as far as its element and aromaticity tell.
fn atom_fits(expr: &AtomExpr, graph: &MolGraph, place: usize) -> Option<bool> {
    let fits = |item: &AtomExpr| atom_fits(item, graph, place);
    let aromatic = || {
        let bonds = graph.neighbors(place).iter();
        bonds
            .map(|&(_, bond)| graph.bonds()[bond].order)
            .any(|order| order == BondOrder::Aromatic)
    };
    match expr {
        AtomExpr::Prim(AtomPrimitive::Element {
            atomic_number,
            aromaticity,
        }) => graph.vertices()[place].atom().map(|atom| {
            atom.atomic_number() == *atomic_number
                && match aromaticity {
                    ElementAromaticity::Any => true,
                    ElementAromaticity::Aliphatic => !aromatic(),
                    ElementAromaticity::Aromatic => aromatic(),
                }
        }),
        // An attachment point is neither.
        AtomExpr::Prim(AtomPrimitive::AnyAliphatic) => {
            graph.vertices()[place].atom().map(|_| !aromatic())
        }
        AtomExpr::Prim(AtomPrimitive::AnyAromatic) => Some(aromatic()),
        AtomExpr::Prim(_) => None,
        AtomExpr::Not(inner) => fits(inner).map(|holds| !holds),
        AtomExpr::AndHigh(items) | AtomExpr::AndLow(items) => every(items.iter().map(fits)),
        AtomExpr::Or(items) => any(items.iter().map(fits)),
    }
}

/// Whether a bond of this order fits the expression. Rings are not looked at.
fn bond_fits(expr: &BondExpr, order: BondOrder) -> Option<bool> {
    let fits = |item: &BondExpr| bond_fits(item, order);
    let is = |wanted| Some(order == wanted);
    match expr {
        BondExpr::Implicit => Some(matches!(order, BondOrder::Single | BondOrder::Aromatic)),
        BondExpr::Prim(BondPrimitive::Single) => is(BondOrder::Single),
        BondExpr::Prim(BondPrimitive::Double) => is(BondOrder::Double),
        BondExpr::Prim(BondPrimitive::Triple) => is(BondOrder::Triple),
        BondExpr::Prim(BondPrimitive::Quadruple) => is(BondOrder::Quadruple),
        BondExpr::Prim(BondPrimitive::Aromatic) => is(BondOrder::Aromatic),
        BondExpr::Prim(BondPrimitive::Any) => Some(true),
        BondExpr::Prim(BondPrimitive::Ring) => None,
        BondExpr::Not(inner) => fits(inner).map(|holds| !holds),
        BondExpr::AndHigh(items) | BondExpr::AndLow(items) => every(items.iter().map(fits)),
        BondExpr::Or(items) => any(items.iter().map(fits)),
    }
}

/// At least as many partial matches of any one length as the search for `pattern` visits.
///
/// The search places the atoms of each part in breadth-first order, each one next to an atom that it has placed. So a
/// partial match is a walk of that tree over the structure which never turns straight back. This counts those walks,
/// leaving out places where the element or the bond order cannot fit. A branch that finds no place still counts once,
/// because the search has come that far. Patterns inside `$(...)` are added.
fn most_matches(pattern: &SmartsPattern, graph: &MolGraph) -> u64 {
    let atoms = pattern.atom_count();
    if atoms > graph.vertex_count() {
        return 1; // The search ends at once.
    }
    let mut seen = vec![false; atoms];
    let mut total = 1_u64;
    for start in 0..atoms {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut order = vec![start];
        let mut below: Vec<Vec<(usize, &BondExpr)>> = vec![Vec::new(); atoms];
        let mut next = 0;
        while let Some(&atom) = order.get(next) {
            for bond in pattern.bonds() {
                if bond.a == atom || bond.b == atom {
                    let other = bond.other(atom);
                    if !seen[other] {
                        seen[other] = true;
                        order.push(other);
                        below[atom].push((other, &bond.expr));
                    }
                }
            }
            next += 1;
        }
        // `ways[atom][place][k]`: the walks below `atom` at `place`, reached from the k-th neighbour of `place`.
        let mut ways: Vec<Vec<Vec<u64>>> = vec![Vec::new(); atoms];
        let from = |ways: &[Vec<Vec<u64>>], atom: usize, place: usize, back: Option<usize>| {
            if atom_fits(&pattern.atoms()[atom].expr, graph, place) == Some(false) {
                return 0;
            }
            below[atom].iter().fold(1_u64, |product, &(child, bond)| {
                let steps = graph.neighbors(place).iter().filter(|(to, at)| {
                    Some(*to) != back && bond_fits(bond, graph.bonds()[*at].order) != Some(false)
                });
                let sum = steps.fold(0_u64, |sum, &(to, _)| {
                    let k = graph.neighbors(to).iter().position(|&(v, _)| v == place);
                    sum.saturating_add(k.map_or(0, |k| ways[child][to][k]))
                });
                product.saturating_mul(sum.max(1))
            })
        };
        let places = 0..graph.vertex_count();
        for &atom in order[1..].iter().rev() {
            ways[atom] = places
                .clone()
                .map(|place| {
                    let back = graph.neighbors(place).iter();
                    back.map(|&(v, _)| from(&ways, atom, place, Some(v)))
                        .collect()
                })
                .collect();
        }
        let part = places.fold(0_u64, |sum, place| {
            sum.saturating_add(from(&ways, start, place, None))
        });
        total = total.saturating_mul(part.max(1));
    }
    pattern.atoms().iter().fold(total, |sum, atom| {
        sum.saturating_add(inner_matches(&atom.expr, graph))
    })
}

fn inner_matches(expr: &AtomExpr, graph: &MolGraph) -> u64 {
    match expr {
        AtomExpr::Prim(AtomPrimitive::Recursive(pattern)) => most_matches(pattern, graph),
        AtomExpr::Prim(_) => 0,
        AtomExpr::Not(inner) => inner_matches(inner, graph),
        AtomExpr::AndHigh(items) | AtomExpr::Or(items) | AtomExpr::AndLow(items) => {
            items.iter().fold(0, |sum: u64, item| {
                sum.saturating_add(inner_matches(item, graph))
            })
        }
    }
}

/// How many different sets of atoms match the pattern.
fn count(molecule: &Molecule, text: &str) -> Result<usize, Refused> {
    if text.chars().count() > LONGEST_PATTERN {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            format!("a pattern has more than {LONGEST_PATTERN} characters"),
            "Write a shorter pattern.",
        ));
    }
    let pattern = parse_smarts(text).map_err(|e| chemical(&e, text))?;
    if most_matches(&pattern, molecule.graph()) > MOST_MATCHES {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            format!(
                "the search for {text:?} in this structure may visit more than {MOST_MATCHES} partial matches"
            ),
            "Name the elements in the pattern, shorten it, or leave out separate parts.",
        ));
    }
    let found = pattern.matches(molecule).map_err(|e| chemical(&e, text))?;
    Ok(found.unique_match_count())
}

fn times(range: RationalInterval, factor: Rational) -> Result<RationalInterval, Refused> {
    Ok(range.checked_mul(RationalInterval::point(factor))?)
}

/// `factor / range`, for a positive range.
fn over(factor: Rational, range: RationalInterval) -> Result<RationalInterval, Refused> {
    Ok(RationalInterval::new(
        factor.checked_div(range.hi())?,
        factor.checked_div(range.lo())?,
    )?)
}

fn quantity(range: RationalInterval, unit: &str) -> String {
    let (lo, hi) = (decimal(range.lo(), false), decimal(range.hi(), true));
    format!(
        "{{\"lo\":{},\"hi\":{},\"unit\":{}}}",
        json::string(&lo),
        json::string(&hi),
        json::string(unit)
    )
}

/// One line of `groups`. `equivalent_mass` is null if there is no such group. `recipe_value` is null if a recipe file has
/// no key for it. `equivalents` is how many equivalents one match is: two for water, as in PU-CONV-1, and one otherwise.
fn group(
    name: &str,
    pattern: &str,
    number: Option<Number>,
    count: usize,
    equivalents: i128,
    mass: RationalInterval,
) -> Result<String, Refused> {
    let (mut equivalent, mut field, mut value) = (None, None, None);
    if count > 0 {
        let matches = i128::try_from(count).unwrap_or(i128::MAX);
        let whole = Rational::integer(matches.saturating_mul(equivalents));
        let share = times(mass, Rational::ONE.checked_div(whole)?)?;
        equivalent = Some(quantity(share, "g/eq"));
        let constants = pu_constants()?;
        let hundredfold = |mass: Rational, by| mass.checked_mul(Rational::integer(by));
        (field, value) = match number {
            None => (None, None),
            Some(Number::Nco) => {
                let range = over(hundredfold(constants.m_nco, 100)?, share)?;
                (Some("nco_pct"), Some(quantity(range, "mass percent")))
            }
            Some(Number::Koh(key)) => {
                let range = over(hundredfold(constants.m_koh, 1000)?, share)?;
                (Some(key), Some(quantity(range, "mg KOH/g")))
            }
            Some(Number::Weight) => (Some("eq_weight"), Some(quantity(share, "g/eq"))),
        };
    }
    let or_null = |text: Option<String>| text.unwrap_or_else(|| "null".to_owned());
    Ok(format!(
        "{{\"group\":{},\"pattern\":{},\"count\":{count},\"equivalent_mass\":{},\"recipe_field\":{},\"recipe_value\":{}}}",
        json::string(name),
        json::string(pattern),
        or_null(equivalent),
        json::optional(field),
        or_null(value),
    ))
}

/// The groups that a recipe file has a number for, and water, with the limitations that they add.
///
/// An OH number leaves amines and thiols out. So a compound with two kinds that react with isocyanate gets one
/// `eq_weight` for all of them and no OH number. A recipe file refuses an acid number beside an `eq_weight`. Water also
/// reacts with isocyanate, so a hydrate or a wet isocyanate gets a count and no number for its other groups, and one
/// water is two equivalents. An acid group on sulfur or phosphorus takes up KOH too, so beside one there is no acid
/// number. Isocyanate beside a hydroxyl, amine, thiol or carboxylic acid reacts with it, so none of them gets a number.
fn reactive_groups(
    molecule: &Molecule,
    mass: RationalInterval,
) -> Result<(Vec<String>, Vec<&'static str>), Refused> {
    let found = |text: &str| count(molecule, text);
    let [hydroxyls, amines, thiols] = [found(HYDROXYL)?, found(AMINE)?, found(THIOL)?];
    let several = [hydroxyls, amines, thiols]
        .iter()
        .filter(|n| **n > 0)
        .count()
        > 1;
    let (water, weighed) = (found(WATER)?, amines + thiols > 0);
    let other_acids = found(OTHER_ACID)?;
    let [isocyanates, acids] = [found(ISOCYANATE)?, found(ACID)?];
    let mutual = isocyanates > 0 && hydroxyls + amines + thiols + acids > 0;
    let dry = |number| (water == 0 && !mutual).then_some(number);
    let alone = |number| if several { None } else { dry(number) };
    let every = format!("[$({HYDROXYL}),$({AMINE}),$({THIOL})]");
    [
        ("isocyanate", ISOCYANATE, dry(Number::Nco), isocyanates),
        (
            "hydroxyl",
            HYDROXYL,
            alone(Number::Koh("oh_number")),
            hydroxyls,
        ),
        ("amine", AMINE, alone(Number::Weight), amines),
        ("thiol", THIOL, alone(Number::Weight), thiols),
        (
            "all that react with isocyanate",
            every.as_str(),
            dry(Number::Weight),
            if several { found(&every)? } else { 0 },
        ),
        ("water", WATER, None, water),
        (
            "carboxylic acid",
            ACID,
            (!weighed && other_acids == 0 && !mutual).then_some(Number::Koh("acid_number")),
            acids,
        ),
        (
            "acid on sulfur or phosphorus",
            OTHER_ACID,
            None,
            other_acids,
        ),
    ]
    .into_iter()
    .filter(|(.., count)| *count > 0)
    .map(|(name, pattern, number, count)| {
        let equivalents = if pattern == WATER { 2 } else { 1 };
        group(name, pattern, number, count, equivalents, mass)
    })
    .collect::<Result<Vec<_>, _>>()
    .map(|groups| {
        let notes = [(water > 0).then_some(OF_WATER), mutual.then_some(OF_MUTUAL)];
        (groups, notes.into_iter().flatten().collect())
    })
}

/// Apply the pinned mass convention to the atoms of an already parsed structure.
pub(crate) fn formula_mass(formula: &Formula) -> Result<MolarMassClaim, Refused> {
    let counts: LabelledCounts = formula
        .atoms()
        .iter()
        .map(|(atom, count)| {
            let key = AtomKey {
                element: atom.element,
                mass_number: atom.isotope,
            };
            (key, *count)
        })
        .collect();
    Ok(molar_mass_claim(
        AtomicWeightTable::pinned()?,
        NuclideMassTable::pinned()?,
        &counts,
        &IsotopicDeclaration::Undeclared,
        MolarMassUnit::GramPerMole,
    )?)
}

/// `structure inspect`.
pub(crate) fn inspect(args: &[String], _sources: &Sources) -> Outcome {
    let wrong = |what: String| Refused::usage(what, format!("Usage: {USAGE}"));
    let (mut given, mut patterns) = (None, Vec::new());
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--count" => patterns.push(
                rest.next()
                    .ok_or_else(|| wrong("--count needs a SMARTS pattern".to_owned()))?,
            ),
            // No SMILES starts with two dashes.
            flag if flag.starts_with("--") => {
                return Err(wrong(format!("unknown option {flag}")));
            }
            text if given.is_none() => given = Some(text),
            text => {
                return Err(wrong(format!(
                    "one structure at a time, and {text:?} is a second"
                )));
            }
        }
    }
    let given = given.ok_or_else(|| wrong("no structure".to_owned()))?;
    let molecule = read_smiles(given).map_err(|e| named(chemical(&e, given), given))?;
    // The identity comes first: it refuses a structure with more heavy atoms than the rest can take.
    let id = molecule.id().map_err(|e| chemical(&e, given))?;
    let stereo = molecule
        .stereo_elements()
        .map_err(|e| chemical(&e, given))?;
    let written = write_canonical_smiles(&molecule, AromaticForm::Perceived)
        .map_err(|e| Refused::internal(format!("{given:?} could not be written again: {e}")))?;

    let formula = molecule.formula()?;
    let claim = formula_mass(&formula)?;
    let mass = claim.enclosure.exact();
    let basis = match claim.basis {
        MassBasis::StandardAtomicWeights => "standard atomic weights",
        MassBasis::IsotopeSpecific { .. } => {
            "nuclide masses for the labelled atoms, standard atomic weights for the others"
        }
    };

    let (mut groups, notes) = reactive_groups(&molecule, mass)?;
    let limitations: Vec<&str> = LIMITATIONS
        .into_iter()
        .chain((!patterns.is_empty()).then_some(OF_PATTERNS))
        .chain((formula.charge() != 0).then_some(OF_IONS))
        .chain(notes)
        .collect();
    for pattern in patterns {
        let found = count(&molecule, pattern)?;
        groups.push(group("--count", pattern, None, found, 1, mass)?);
    }
    let in_state = |state| stereo.iter().filter(|s| s.state == state).count();
    let sizes: Vec<String> = molecule
        .rings()
        .ring_sizes()
        .iter()
        .map(ToString::to_string)
        .collect();
    let graph = molecule.graph();
    Ok(format!(
        "{{\"schema\":\"fchem.structure.v1\",\"canonical_smiles\":{},\"molecule\":{},\"formula\":{},\"charge\":{},\"molar_mass\":{},\"mass_basis\":{},\"groups\":[{}],\"heavy_atoms\":{},\"separate_parts\":{},\"ring_sizes\":[{}],\"stereo_stated\":{},\"stereo_open\":{},\"limitations\":{}}}",
        json::string(&written.text),
        json::string(&id.display()),
        json::string(&hill(&formula)),
        formula.charge(),
        quantity(mass, "g/mol"),
        json::string(basis),
        groups.join(","),
        graph.heavy_atom_count(),
        graph.component_count(),
        sizes.join(","),
        in_state(StereoState::Specified),
        in_state(StereoState::UnspecifiedPossible),
        json::strings(&limitations),
    ))
}

/// The formula as handbooks print it (Hill order): carbon, hydrogen, then the others by symbol. Without carbon, all by
/// symbol. `fchem formula parse` reads it.
fn hill(formula: &Formula) -> String {
    let mut atoms: Vec<(&str, Option<_>, i128)> = formula
        .atoms()
        .iter()
        .map(|(atom, count)| (atom.element.symbol(), atom.isotope, *count))
        .collect();
    let organic = atoms.iter().any(|(symbol, ..)| *symbol == "C");
    atoms.sort_by_key(|&(symbol, isotope, _)| {
        let place = match symbol {
            "C" => 0,
            "H" if organic => 1,
            _ => 2,
        };
        (place, symbol, isotope)
    });
    let mut out = String::new();
    for (symbol, isotope, count) in atoms {
        if let Some(mass) = isotope {
            out += &format!("[{mass}]");
        }
        out += symbol;
        if count != 1 {
            out += &count.to_string();
        }
    }
    let whole = formula.canonical();
    out + whole.find(['+', '-']).map_or("", |at| &whole[at..])
}

#[cfg(test)]
mod tests {
    use super::{AMINE, HYDROXYL, MOST_MATCHES, most_matches};
    use fchem_molgraph::{parse_smarts, read_smiles};

    /// Bound and matches.
    fn both(smiles: &str, text: &str) -> (u64, u64) {
        let molecule = read_smiles(smiles).unwrap();
        let pattern = parse_smarts(text).unwrap();
        let found = pattern.matches(&molecule).unwrap().embedding_count();
        (most_matches(&pattern, molecule.graph()), found as u64)
    }

    /// A partial match of a pattern is a match of its first atoms. So the bound for the whole pattern must cover the
    /// matches of every shorter one, also where the whole pattern matches nothing.
    #[test]
    fn the_bound_covers_every_partial_match() {
        let growing: [&[&str]; 8] = [
            &["*", "*~*", "*~*~*", "*~*~*~*", "*~*~*~*~*", "*~*~*~*~*~*"],
            &["*", "*~*", "*(~*)~*", "*(~*)(~*)~*", "*(~*)(~*)(~*)~*"],
            &["C", "CC", "CCC", "CCCO", "CCCO[Na]"],
            &[
                "[!C]",
                "[!C]~[!H0]",
                "[!C]~[!H0]~[C,c,N]",
                "[!C]~[!H0]~[C,c,N]~F",
            ],
            &["c", "cc", "c(c)c", "c(cc)c", "c(cc)cc", "c1ccccc1"],
            &["*", "*.*", "*~*.*", "*~*.*~*"],
            &["[!A]", "[!A]~*", "[!A]~*~*"],
            &["[R]", "[R]@[R]", "[R]@[R]!@[!R]", "[R]@[R]!@[!R]=,#*"],
        ];
        for smiles in [
            "C",
            "CCO",
            "[Na+].[Cl-]",
            "*CC*",
            "CC(C)(C)C",
            "OCC(O)CO",
            "FS(F)(F)(F)(F)F",
            "O=C=Nc1ccc(Cc2ccc(cc2)N=C=O)cc1",
            "C1CCC2CC3CC4CCCCC4CC3CC2C1",
        ] {
            let places = read_smiles(smiles).unwrap().graph().vertex_count();
            for texts in growing {
                let last = texts[texts.len() - 1];
                if parse_smarts(last).unwrap().atom_count() > places {
                    continue; // No search takes place.
                }
                let (bound, _) = both(smiles, last);
                assert!(bound <= MOST_MATCHES, "{texts:?} in {smiles}: {bound}");
                for text in texts {
                    let (_, found) = both(smiles, text);
                    assert!(
                        found <= bound,
                        "{text} of {texts:?} in {smiles}: {found}, bound {bound}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_bound_counts_walks_that_do_not_turn_back() {
        let bound = |smiles: &str, text: &str| both(smiles, text).0;
        assert_eq!(bound("CCO", "*"), 3);
        assert_eq!(bound("CCO", "*~*"), 4);
        // From either end to the other. From the middle a walk ends after one step, and counts once for each side.
        assert_eq!(bound("CCO", "*~*~*"), 4);
        assert_eq!(bound("CCO", "C~O"), 2);
        assert_eq!(bound("CCO", "*.*"), 9);
        assert_eq!(bound("CCO", "[$(*~*)]"), 3 + 4);
        assert_eq!(bound("CCO", "[!$(*~*);C,$(*~*~*)]"), 3 + 4 + 4);
    }

    #[test]
    fn ordinary_questions_stay_below_the_limit() {
        let chain = "C".repeat(17);
        let fat = format!("C(OC(=O){chain})C(OC(=O){chain})COC(=O){chain}");
        let badge = "CC(C)(c1ccc(OCC2CO2)cc1)c1ccc(OCC2CO2)cc1";
        for (smiles, text) in [
            (badge, "CC(C)(c1ccccc1)c1ccccc1"),
            (
                "OCC1OC(OC2(CO)OC(CO)C(O)C2O)C(O)C(O)C1O",
                "OCC1OC(O)C(O)C(O)C1O",
            ),
            (fat.as_str(), "CCCCCCCCCCCCCCCCC"),
            ("c1ccc2cc3cc4ccccc4cc3cc2c1", "c1ccc2ccccc2c1"),
            (fat.as_str(), HYDROXYL),
            (fat.as_str(), AMINE),
        ] {
            let (bound, found) = both(smiles, text);
            assert!(found <= bound && bound <= MOST_MATCHES, "{text}: {bound}");
        }
    }
}
