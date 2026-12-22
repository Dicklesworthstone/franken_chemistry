//! Melting temperature of a straight chain, estimated from one or two measured neighbours (FW-77.01).
//!
//! This applies the comparator that FW-73.02 froze in `docs/delivery/FW-73/neighbour_rule.toml`. Its constants and limits
//! are read from that file. The study's scores come from `docs/delivery/FW-77/past_errors.toml`, one record per version of
//! the rule, because one reference, two around the target and two on one side have different errors. A file that does not
//! match its recorded digest is refused. The arithmetic is exact rational arithmetic.
//!
//! Every result is Estimated and unadmitted. The caller supplies the reference temperatures and vouches that they
//! belong to comparable solids at ambient pressure. No measured temperature is stored here, because the panels' sources
//! have no recorded permission for this use. Fusion heat, polymorphs, supercooling and specific lots are out of scope.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::recipe::toml::Value;
use fchem_molgraph::{AtomSpec, Molecule, read_smiles};

use crate::domain;
use crate::frozen::{Frozen, Table};

/// The frozen rule. `docs/delivery/FW-77/melting_parity.py` checks the same bytes against FW-73's SHA-256.
pub const RULE: Frozen = Frozen {
    path: "docs/delivery/FW-73/neighbour_rule.toml",
    blake3: "fc5802a3b679c1ca0a7fb42f52cd1853ed91d0cede479eb1bc3a327f188bcff5",
};
const RULE_TEXT: &str = include_str!("../../../docs/delivery/FW-73/neighbour_rule.toml");
/// The structures whose melting temperatures earlier studies have already used.
pub const EXPOSED: Frozen = Frozen {
    path: "docs/delivery/FW-73/exposed_structures.tsv",
    blake3: "0d6badb64250cf33b851c19c491ce7b7a8bbf9596c1179f013db0276af0020a7",
};
const EXPOSED_TEXT: &str = include_str!("../../../docs/delivery/FW-73/exposed_structures.tsv");

/// The recorded errors of each version of the rule, copied from the study's score files.
pub const PAST: Frozen = Frozen {
    path: "docs/delivery/FW-77/past_errors.toml",
    blake3: "c0980a19318e4954a6186049ba9629cc6667b2ffe729e8cae84cf0438e0afd2a",
};
const PAST_TEXT: &str = include_str!("../../../docs/delivery/FW-77/past_errors.toml");

const REFERENCES: &str = "Supply one or two nearby members of the same family and carbon parity, with comparable measured melting temperatures in kelvin.";

/// The straight saturated families the rule was written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    /// A carboxylic acid at the end of the chain. The acid carbon counts.
    Acid,
    /// A primary alcohol.
    Alcohol,
    /// An unbranched alkane.
    Alkane,
}

impl Family {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Acid => "acid",
            Self::Alcohol => "alcohol",
            Self::Alkane => "alkane",
        }
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        [Self::Acid, Self::Alcohol, Self::Alkane]
            .into_iter()
            .find(|family| family.as_str() == name)
    }
}

/// One straight chain, by family and carbon count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Chain {
    pub family: Family,
    pub carbon: u8,
}

impl Chain {
    const fn even(self) -> bool {
        self.carbon.is_multiple_of(2)
    }

    /// The spelling the frozen record uses.
    #[must_use]
    pub fn smiles(self) -> String {
        let suffix = match self.family {
            Family::Acid => "(=O)O",
            Family::Alcohol => "O",
            Family::Alkane => "",
        };
        "C".repeat(usize::from(self.carbon)) + suffix
    }
}

impl fmt::Display for Chain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} C{}", self.family.as_str(), self.carbon)
    }
}

impl Chain {
    /// The chain that a molecule is, if it is one of the rule's families. Isotope labels, charges, branches and rings
    /// give another canonical identity, so they are refused.
    pub fn of(molecule: &Molecule) -> Result<Self> {
        let elements: Vec<u8> = molecule
            .graph()
            .vertices()
            .iter()
            .map(|v| v.atom().map_or(0, AtomSpec::atomic_number))
            .collect();
        let carbons = elements.iter().filter(|z| **z == 6).count();
        let family = match elements.len() - carbons {
            0 => Some(Family::Alkane),
            1 => Some(Family::Alcohol),
            2 => Some(Family::Acid),
            _ => None,
        };
        family
            .zip(u8::try_from(carbons).ok())
            .map(|(family, carbon)| Self { family, carbon })
            .filter(|chain| {
                let same = read_smiles(&chain.smiles()).and_then(|plain| plain.id());
                same.is_ok() && same == molecule.id()
            })
            .ok_or_else(|| {
                domain(
                    "the structure is not a straight saturated acid, primary alcohol or alkane",
                    "Measure its melting temperature. The rule covers no other family.",
                )
            })
    }
}

impl FromStr for Chain {
    type Err = Refusal;

    /// Read a family and carbon count, such as `acid:14`.
    fn from_str(text: &str) -> Result<Self> {
        text.split_once(':')
            .and_then(|(family, count)| {
                let family = Family::named(family)?;
                let carbon = count.parse().ok()?;
                Some(Self { family, carbon })
            })
            .ok_or_else(|| {
                domain(
                    format!("{text:?} is not a family and carbon count"),
                    "Write acid, alcohol or alkane and a count, such as acid:14. The acid carbon counts.",
                )
            })
    }
}

/// How an estimate was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// One reference, scaled with the fixed offset.
    FixedOffset,
    /// Two references with the target between them.
    LocalGap,
    /// Two references on one side of the target. The pair's correction counts with this weight.
    DampedGap { weight: Rational },
}

impl Method {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FixedOffset => "one neighbour, fixed offset",
            Self::LocalGap => "two neighbours, target between them",
            Self::DampedGap { .. } => "two neighbours on one side, damped",
        }
    }
}

/// One estimated melting temperature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub target: Chain,
    pub tm_k: Rational,
    /// The estimate when each reference is off by the rule's `reference_error_K`. The error of the rule is not in it.
    pub reference_stress_k: RationalInterval,
    /// The references that were used, shortest first.
    pub references: Vec<(Chain, Rational)>,
    pub method: Method,
}

impl Estimate {
    /// Where the references lay: `shorter 2` when they have fewer carbons and the nearer one is 2 away. The words are
    /// those of the `placed` lists in the file of past errors.
    #[must_use]
    pub fn placement(&self) -> String {
        let n = self.target.carbon;
        let carbons = || self.references.iter().map(|(chain, _)| chain.carbon);
        let side = if carbons().all(|i| i < n) {
            "shorter"
        } else if carbons().all(|i| i > n) {
            "longer"
        } else {
            "both"
        };
        let near = carbons().map(|i| i.abs_diff(n)).min().unwrap_or(0);
        format!("{side} {near}")
    }
}

/// Which references a recorded comparison used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setup {
    /// One reference.
    One,
    /// Two, wherever they lay.
    Two,
    /// Two, with the target between them.
    Between,
    /// Two on one side of the target.
    Beyond,
}

/// A recorded comparison of one version of the rule with measurements. The structures were already known when the rule
/// was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub name: String,
    /// The structures that were scored. Each comes with the place of its references, in the words of
    /// `Estimate::placement`.
    targets: Vec<(Chain, String)>,
    references: Setup,
    /// What was done, in words.
    pub setup: String,
    pub compared_with: String,
    pub mean_abs_error_k: Rational,
    pub worst_k: Rational,
    /// How many of `count` targets were within the rule's `within_K`.
    pub within: u8,
    pub count: u8,
    /// The targets that were not. `None` if the study did not record which they were.
    pub misses: Option<Vec<Chain>>,
}

impl Record {
    /// Whether this record scored the way the estimate was made, on chains of the same family and carbon parity.
    #[must_use]
    pub fn covers(&self, estimate: &Estimate) -> bool {
        let target = estimate.target;
        let made = match estimate.method {
            Method::FixedOffset => self.references == Setup::One,
            Method::LocalGap => matches!(self.references, Setup::Two | Setup::Between),
            Method::DampedGap { .. } => matches!(self.references, Setup::Two | Setup::Beyond),
        };
        made && self.alike(target).next().is_some()
    }

    /// Whether the study scored a chain of this family and parity from references on the same side, the nearer one as
    /// far away as that of the estimate.
    #[must_use]
    pub fn placed_like(&self, estimate: &Estimate) -> bool {
        let place = estimate.placement();
        self.alike(estimate.target).any(|placed| *placed == place)
    }

    /// Where the references of the scored chains of this family and parity lay.
    fn alike(&self, target: Chain) -> impl Iterator<Item = &String> {
        self.targets
            .iter()
            .filter(move |(chain, _)| {
                chain.family == target.family && chain.even() == target.even()
            })
            .map(|(_, placed)| placed)
    }

    /// Whether the study scored this very structure in this way, from its own references.
    #[must_use]
    pub fn scored(&self, chain: Chain) -> bool {
        self.targets.iter().any(|(scored, _)| *scored == chain)
    }

    /// Whether it missed this very structure by more than `within_K`. `None` if the study did not record that.
    #[must_use]
    pub fn missed(&self, chain: Chain) -> Option<bool> {
        match &self.misses {
            Some(misses) => Some(misses.contains(&chain)),
            None if self.scored(chain) => None,
            None => Some(false),
        }
    }
}

/// How an earlier study used a structure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exposure {
    pub molecule_id: String,
    pub role: String,
}

/// The frozen rule.
#[derive(Clone, Debug)]
pub struct Rule {
    limit: Rational,
    offset: Rational,
    carbon: (u8, u8),
    temperature: (Rational, Rational),
    pub reference_error_k: Rational,
    near: u8,
    far: u8,
    span: u8,
    pub within_k: Rational,
    past: Vec<Record>,
    exposed: BTreeMap<Chain, Exposure>,
}

fn record(name: &str, records: &Table) -> Result<Record> {
    let own = PAST.table(records, name)?;
    let chains = |key: &str| {
        PAST.list(own, key)?
            .iter()
            .map(|v| match v {
                Value::Str(name) => name.parse().map_err(|_| PAST.missing(key)),
                _ => Err(PAST.missing(key)),
            })
            .collect::<Result<Vec<Chain>>>()
    };
    let targets = chains("targets")?;
    let placed = PAST
        .list(own, "placed")?
        .iter()
        .map(|v| match v {
            Value::Str(place) => Ok(place.clone()),
            _ => Err(PAST.missing("placed")),
        })
        .collect::<Result<Vec<_>>>()?;
    if placed.len() != targets.len() {
        return Err(PAST.missing("placed"));
    }
    Ok(Record {
        name: name.to_owned(),
        targets: targets.into_iter().zip(placed).collect(),
        references: match PAST.text(own, "references")? {
            "one" => Setup::One,
            "two" => Setup::Two,
            "between" => Setup::Between,
            "beyond" => Setup::Beyond,
            _ => return Err(PAST.missing("references")),
        },
        setup: PAST.text(own, "setup")?.to_owned(),
        compared_with: PAST.text(own, "compared_with")?.to_owned(),
        mean_abs_error_k: PAST.number(own.get("mae_K"), "mae_K")?,
        worst_k: PAST.number(own.get("worst_K"), "worst_K")?,
        within: PAST.count(own.get("within"), "within")?,
        count: PAST.count(own.get("count"), "count")?,
        misses: match own.get("misses") {
            None => None,
            Some(_) => Some(chains("misses")?),
        },
    })
}

fn exposures(tsv: &str) -> Result<BTreeMap<Chain, Exposure>> {
    let mut lines = tsv.lines();
    if lines.next() != Some("MoleculeId\tfamily\tcarbon\tformula_Hill\tinput_smiles\texposure") {
        return Err(EXPOSED.refuse("another header"));
    }
    let mut found = BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let &[id, family, carbon, _, smiles, role] = fields.as_slice() else {
            return Err(EXPOSED.refuse(format!("{line:?}")));
        };
        // Mixture partners of other families are in the list too. No question about a chain can reach them.
        let Some(family) = Family::named(family) else {
            continue;
        };
        let carbon = carbon
            .parse()
            .map_err(|_| EXPOSED.refuse(format!("{line:?}")))?;
        let chain = Chain { family, carbon };
        let exposure = Exposure {
            molecule_id: id.to_owned(),
            role: role.to_owned(),
        };
        if chain.smiles() != smiles || found.insert(chain, exposure).is_some() {
            return Err(EXPOSED.refuse(format!("{line:?}")));
        }
    }
    Ok(found)
}

impl Rule {
    /// The rule compiled into this library.
    pub fn frozen() -> Result<&'static Self> {
        static READ: OnceLock<Result<Rule>> = OnceLock::new();
        READ.get_or_init(|| Self::read(RULE_TEXT, EXPOSED_TEXT, PAST_TEXT))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Read the rule, the exposure list and the past errors. All must match the recorded digests, byte for byte.
    pub fn read(rule: &str, exposed: &str, past: &str) -> Result<Self> {
        RULE.check(rule)?;
        EXPOSED.check(exposed)?;
        PAST.check(past)?;
        let root = RULE.toml(rule)?;
        let (limits, model) = (RULE.table(&root, "domain")?, RULE.table(&root, "model")?);
        if RULE.text(model, "domain_code")? != RefusalCode::NetworkDomain.as_str() {
            return Err(RULE.missing("domain_code"));
        }
        let pair = |key: &str| match RULE.list(limits, key)? {
            [lo, hi] => Ok((lo, hi)),
            _ => Err(RULE.missing(key)),
        };
        let carbon = pair("carbon")?;
        let temperature = pair("reference_K")?;
        let past = PAST.toml(past)?;
        let records = PAST.table(&past, "records")?;
        Ok(Self {
            limit: RULE.number(model.get("limit_K"), "limit_K")?,
            offset: RULE.number(model.get("offset"), "offset")?,
            carbon: (
                RULE.count(Some(carbon.0), "carbon")?,
                RULE.count(Some(carbon.1), "carbon")?,
            ),
            temperature: (
                RULE.number(Some(temperature.0), "reference_K")?,
                RULE.number(Some(temperature.1), "reference_K")?,
            ),
            reference_error_k: RULE.number(limits.get("reference_error_K"), "reference_error_K")?,
            near: RULE.count(limits.get("near_distance_max"), "near_distance_max")?,
            far: RULE.count(limits.get("far_distance_max"), "far_distance_max")?,
            span: RULE.count(limits.get("pair_span_max"), "pair_span_max")?,
            within_k: RULE.number(RULE.table(&root, "scoring")?.get("within_K"), "within_K")?,
            past: records
                .keys()
                .map(|name| record(name, records))
                .collect::<Result<_>>()?,
            exposed: exposures(exposed)?,
        })
    }

    /// The recorded errors of the version of the rule that made this estimate, on chains of the same family and parity.
    pub fn history(&self, estimate: &Estimate) -> impl Iterator<Item = &Record> {
        self.past.iter().filter(move |past| past.covers(estimate))
    }

    /// How earlier studies used this structure. `None` does not show that nobody has seen its melting temperature.
    #[must_use]
    pub fn exposure(&self, chain: Chain) -> Option<&Exposure> {
        self.exposed.get(&chain)
    }

    /// Whether the rule allows this chain only when the caller asks for an exploratory estimate.
    #[must_use]
    pub fn exploratory(chain: Chain) -> bool {
        chain.family == Family::Alkane || !chain.even()
    }

    fn in_range(&self, chain: Chain) -> bool {
        (self.carbon.0..=self.carbon.1).contains(&chain.carbon)
    }

    fn admit(&self, target: Chain, exploratory: bool) -> Result<()> {
        if !self.in_range(target) {
            return Err(domain(
                format!(
                    "{target} is outside the rule's chain lengths, C{} to C{}",
                    self.carbon.0, self.carbon.1
                ),
                "Measure the melting temperature of this structure.",
            ));
        }
        if target.family == Family::Acid && !target.even() {
            return Err(domain(
                format!("{target}: the rule failed its held-out comparison on odd acids"),
                "Measure this acid in the solid form you intend to use.",
            ));
        }
        if Self::exploratory(target) && !exploratory {
            return Err(domain(
                format!(
                    "{target}: alkanes and odd alcohols are exploratory in the rule, and no exploratory estimate was asked for"
                ),
                "Ask for an exploratory estimate, or measure the melting temperature.",
            ));
        }
        Ok(())
    }

    /// Distance limits, for one reference or a pair. `carbons` is not empty.
    fn nearby(&self, target: Chain, carbons: &[u8]) -> bool {
        let far = |n: &u8| n.abs_diff(target.carbon);
        let near = carbons.iter().map(far).min().unwrap_or(u8::MAX);
        let farthest = carbons.iter().map(far).max().unwrap_or(u8::MAX);
        let span = carbons
            .iter()
            .max()
            .zip(carbons.iter().min())
            .map_or(0, |(hi, lo)| hi - lo);
        near <= self.near && farthest <= self.far && span <= self.span
    }

    /// Choose two references by structure alone. The target itself is passed over, and temperatures play no part.
    pub fn select(
        &self,
        target: Chain,
        library: &[Chain],
        exploratory: bool,
    ) -> Result<[Chain; 2]> {
        self.admit(target, exploratory)?;
        if let Some(chain) = library.iter().find(|chain| !self.in_range(**chain)) {
            return Err(domain(
                format!("the library holds {chain}, outside the rule's chain lengths"),
                REFERENCES,
            ));
        }
        let distance = |n: u8| (n.abs_diff(target.carbon), n);
        let near: BTreeSet<_> = library
            .iter()
            .filter(|c| c.family == target.family && c.even() == target.even() && **c != target)
            .map(|c| distance(c.carbon))
            .collect();
        near.iter()
            .enumerate()
            .flat_map(|(at, a)| near.iter().skip(at + 1).map(move |b| (*a, *b)))
            .filter(|(a, b)| self.nearby(target, &[a.1, b.1]))
            // The smaller farthest distance first, then the smaller nearest distance, then the shorter chains.
            .min_by_key(|(a, b)| (b.0, a.0, a.1, b.1))
            .map(|(a, b)| {
                [a.1, b.1].map(|carbon| Chain {
                    family: target.family,
                    carbon,
                })
            })
            .ok_or_else(|| {
                domain(
                    format!("no two references are close enough to {target} once the target is set aside"),
                    "Measure two closer chains of the same family and carbon parity, or give one explicit reference.",
                )
            })
    }

    /// Estimate from a library: set the target aside, choose the pair by structure, then use its temperatures.
    pub fn compare(
        &self,
        target: Chain,
        library: &[(Chain, Rational)],
        exploratory: bool,
    ) -> Result<Estimate> {
        let known: BTreeMap<Chain, Rational> = library.iter().copied().collect();
        if known.len() != library.len() {
            return Err(domain(
                "the library lists one structure twice",
                "Give each structure one temperature.",
            ));
        }
        let chains: Vec<Chain> = known.keys().copied().collect();
        let pair = self.select(target, &chains, exploratory)?;
        self.predict(
            target,
            &pair.map(|chain| (chain, known[&chain])),
            exploratory,
        )
    }

    /// Estimate from exactly the one or two references given.
    pub fn predict(
        &self,
        target: Chain,
        references: &[(Chain, Rational)],
        exploratory: bool,
    ) -> Result<Estimate> {
        self.admit(target, exploratory)?;
        let mut used = references.to_vec();
        used.sort_unstable_by_key(|(chain, _)| *chain);
        if used.iter().any(|(chain, _)| *chain == target) {
            return Err(domain(
                format!("{target} is its own reference"),
                "Remove it. If its melting temperature is measured, use the measurement.",
            ));
        }
        if !(1..=2).contains(&used.len()) {
            return Err(domain(
                format!("the rule takes one or two references, not {}", used.len()),
                REFERENCES,
            ));
        }
        if let Some((chain, _)) = used.iter().find(|(c, _)| {
            c.family != target.family || c.even() != target.even() || !self.in_range(*c)
        }) {
            return Err(domain(
                format!(
                    "the reference {chain} does not share the family and carbon parity of {target}, or is out of range"
                ),
                REFERENCES,
            ));
        }
        let (floor, ceiling) = self.temperature;
        if let Some((chain, _)) = used.iter().find(|(_, t)| *t < floor || *t > ceiling) {
            return Err(domain(
                format!("the reference {chain} is not between {floor} and {ceiling} K"),
                "Supply melting temperatures in kelvin.",
            ));
        }
        let carbons: Vec<u8> = used.iter().map(|(chain, _)| chain.carbon).collect();
        if !self.nearby(target, &carbons) {
            return Err(domain(
                format!("the references are too far from {target}, or from each other"),
                REFERENCES,
            ));
        }
        let n = target.carbon;
        let (tm_k, reference_stress_k, method) = match *used.as_slice() {
            [one] => {
                let (tm, stress) = self.stressed(|by| self.one(n, one, by))?;
                (tm, stress, Method::FixedOffset)
            }
            [i, j] if i.0 != j.0 => {
                let resolved = self
                    .reference_error_k
                    .checked_mul(Rational::integer(2))?
                    .max(Rational::ONE);
                if j.1.checked_sub(i.1)? <= resolved {
                    return Err(domain(
                        format!(
                            "{} and {} are not more than {resolved} K apart in the expected order",
                            i.0, j.0
                        ),
                        "Check the two temperatures, or measure a pair with a clearer difference.",
                    ));
                }
                let (local, stress) = self.stressed(|by| self.two(n, i, j, by))?;
                if (i.0.carbon..j.0.carbon).contains(&n) {
                    (local, stress, Method::LocalGap)
                } else {
                    let (di, dj) = (i.0.carbon.abs_diff(n), j.0.carbon.abs_diff(n));
                    let nearest = if di < dj { i } else { j };
                    let (fixed, fixed_stress) = self.stressed(|by| self.one(n, nearest, by))?;
                    let weight = Rational::new(
                        i128::from(j.0.carbon - i.0.carbon),
                        i128::from(di) + i128::from(dj),
                    )?;
                    let blend = |a: Rational, b: Rational| -> Result<Rational> {
                        a.checked_add(b.checked_sub(a)?.checked_mul(weight)?)
                    };
                    (
                        blend(fixed, local)?,
                        RationalInterval::new(
                            blend(fixed_stress.lo(), stress.lo())?,
                            blend(fixed_stress.hi(), stress.hi())?,
                        )?,
                        Method::DampedGap { weight },
                    )
                }
            }
            _ => {
                return Err(domain(
                    "both references are the same structure",
                    "Give each structure one temperature.",
                ));
            }
        };
        Ok(Estimate {
            target,
            tm_k,
            reference_stress_k,
            references: used,
            method,
        })
    }

    /// The estimate at the given temperatures, and with the references moved by the declared error.
    fn stressed(
        &self,
        at: impl Fn(Rational) -> Result<Rational>,
    ) -> Result<(Rational, RationalInterval)> {
        let error = self.reference_error_k;
        let (low, tm, high) = (at(error.checked_neg()?)?, at(Rational::ZERO)?, at(error)?);
        let (floor, ceiling) = self.temperature;
        if !(floor <= low && low <= tm && tm <= high && high <= ceiling) {
            return Err(domain(
                format!(
                    "the estimate leaves {floor} to {ceiling} K when the references move by their declared error"
                ),
                REFERENCES,
            ));
        }
        Ok((tm, RationalInterval::new(low, high)?))
    }

    /// `L - (L - Ti) * (i + offset) / (n + offset)`, with the reference moved `by` kelvin.
    fn one(&self, n: u8, (chain, t): (Chain, Rational), by: Rational) -> Result<Rational> {
        let shifted = |carbon: u8| Rational::integer(i128::from(carbon)).checked_add(self.offset);
        let gap = self.limit.checked_sub(t.checked_add(by)?)?;
        let scale = shifted(chain.carbon)?.checked_div(shifted(n)?)?;
        self.limit.checked_sub(gap.checked_mul(scale)?)
    }

    /// `L - 1/g`, where the reciprocal gap `g` is linear in the carbon count through both references. Outside the pair
    /// one weight is negative, so its reference moves the other way to reach the extreme.
    fn two(
        &self,
        n: u8,
        (i, ti): (Chain, Rational),
        (j, tj): (Chain, Rational),
        by: Rational,
    ) -> Result<Rational> {
        let [i, j, n] = [i.carbon, j.carbon, n].map(i128::from);
        let mut gap = Rational::ZERO;
        for (weight, t) in [
            (Rational::new(j - n, j - i)?, ti),
            (Rational::new(n - i, j - i)?, tj),
        ] {
            let moved = if weight.is_negative() {
                t.checked_sub(by)?
            } else {
                t.checked_add(by)?
            };
            gap = gap.checked_add(weight.checked_div(self.limit.checked_sub(moved)?)?)?;
        }
        if gap <= Rational::ZERO {
            return Err(domain(
                "the curve through the two references does not reach this chain length",
                REFERENCES,
            ));
        }
        self.limit.checked_sub(Rational::ONE.checked_div(gap)?)
    }
}
