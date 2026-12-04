//! Shared, synthetic plan §31.6 recipe. Identity comes from the typed recipe;
//! the unchanged commanded dose and batch total use checked exact arithmetic.

use std::collections::BTreeSet;

use super::foam;
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::recipe::FormulationSpec;
use foam::bound_pu::design::DeclaredRoute;
use foam::bound_pu::design::{self, invalid, take};

pub const DOSE_G: &str = "1434706003860957/31374455730100";
const CAPSULE_G: &str = "15";
const ROWS: [(&str, &str, &str); 7] = [
    ("polyol_a", "70", "polyol"),
    ("polyol_b", "30", "polyol"),
    ("water", "1.8", "water"),
    ("deoa", "0.5", "crosslinker"),
    ("surfactant", "1", "surfactant"),
    ("catalysts", "0.3", "catalyst"),
    ("pmdi", DOSE_G, "isocyanate"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Specifications {
    #[default]
    Nominal,
    Ranged,
}

impl Specifications {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "nominal" => Ok(Self::Nominal),
            "ranged" => Ok(Self::Ranged),
            _ => Err(invalid("--specs requires nominal or ranged")),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Nominal => "nominal",
            Self::Ranged => "ranged",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FoamSettings {
    pub specs: Specifications,
    pub retained_co2: RationalInterval,
    pub point: Option<(Rational, Rational)>,
}

impl Default for FoamSettings {
    fn default() -> Self {
        Self {
            specs: Specifications::Nominal,
            retained_co2: RationalInterval::point(Rational::ZERO),
            point: None,
        }
    }
}

pub struct Fixture {
    pub recipe: FormulationSpec,
    pub route: DeclaredRoute,
    pub batch_mass_g: Rational,
    design_arguments: Vec<String>,
}

pub fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn grade(name: &str, digest: &str) -> Vec<String> {
    // References to synthetic specification revisions, never measured cards.
    words(&["illustrative", name, "fixture-v1", digest, "T-QUARANTINE"])
}

pub fn build() -> Result<Fixture> {
    let mut arguments = words(&[
        "--basis",
        "pphp",
        "--reference",
        "polyol_a",
        "--reference",
        "polyol_b",
    ]);
    let mut batch_mass_g = CAPSULE_G.parse::<Rational>()?;
    for (index, (name, grams, role)) in ROWS.iter().enumerate() {
        if *role == "water" {
            arguments.extend(words(&[
                "--molecule-slot",
                name,
                grams,
                role,
                "batch",
                "feed",
                "O",
            ]));
        } else {
            arguments.extend(words(&["--slot", name, grams, role, "batch", "feed"]));
            arguments.extend(grade(name, &format!("{:02x}", index + 1).repeat(32)));
        }
        batch_mass_g = batch_mass_g.checked_add(grams.parse()?)?;
    }
    arguments.extend(words(&[
        "--pcm-slot",
        "mpcm",
        CAPSULE_G,
        "pcm-capsule",
        "batch",
        "feed",
        "0.80",
        "0.90",
        "grade",
    ]));
    arguments.extend(grade("core", &"cc".repeat(32)));
    arguments.push("grade".to_owned());
    arguments.extend(grade("shell", &"ee".repeat(32)));
    arguments.extend(words(&["--whole-feed", "--foam", "feed", "60", "101325"]));
    let (recipe, route) = design::parse(&arguments)?;
    Ok(Fixture {
        recipe,
        route,
        batch_mass_g,
        design_arguments: arguments,
    })
}

impl Fixture {
    pub fn foam_arguments(&self, settings: &FoamSettings) -> Result<Vec<String>> {
        let mut arguments = words(&[
            "--water-reaction",
            "exhaust-limiting-reagent",
            "--loss-model",
            "co2-only",
            "--retained-co2-fraction",
            &settings.retained_co2.lo().to_string(),
            &settings.retained_co2.hi().to_string(),
            "illustrative",
            "declared fraction of generated CO2 retained in this example",
        ]);
        if let Some((escaped, core)) = settings.point {
            arguments.extend(words(&["--point", &escaped.to_string(), &core.to_string()]));
        }
        arguments.extend(words(&[
            "--bound-pu",
            "--expect-formulation",
            &self.recipe.id().display(),
            "--batch-g",
            &self.batch_mass_g.to_string(),
            "--index",
            "90",
            "--acid-convention",
            "exclude",
        ]));
        for (flag, slot, nominal, ranged_lo, ranged_hi) in [
            ("--oh", "polyol_a", "56", "54", "58"),
            ("--oh", "polyol_b", "170", "160", "180"),
            ("--nco", "pmdi", "31", "30.5", "31.5"),
        ] {
            let (lo, hi) = match settings.specs {
                Specifications::Nominal => (nominal, nominal),
                Specifications::Ranged => (ranged_lo, ranged_hi),
            };
            arguments.extend(words(&[
                flag,
                slot,
                lo,
                hi,
                "illustrative",
                &format!("plan §31.6 {slot} {}", settings.specs.as_str()),
            ]));
        }
        arguments.extend(words(&[
            "--active-h",
            "deoa",
            "5257/150",
            "5257/150",
            "illustrative",
            "105.14 g/mol with three sites",
            "--exclude",
            "surfactant",
            "no active hydrogen assumed",
            "--exclude",
            "catalysts",
            "no active hydrogen assumed",
            "--exclude",
            "mpcm",
            "capsule mass and core-shell partition conserved",
            "--residual-water-g",
            "0",
            "0",
            "illustrative",
            "dry except for commanded water",
            "--design",
        ]));
        arguments.extend(self.design_arguments.iter().cloned());
        Ok(arguments)
    }

    pub fn compile(&self, settings: &FoamSettings) -> Result<foam::CompiledFoam> {
        foam::compile_with_composition(&self.foam_arguments(settings)?)
    }
}

/// Wrapper flags are unique so an earlier declaration cannot silently disappear.
pub fn unique<'a>(seen: &mut BTreeSet<&'a str>, flag: &'a str) -> Result<()> {
    if !seen.insert(flag) {
        return Err(invalid(format!("duplicate option {flag}")));
    }
    Ok(())
}

/// Consume one exact value or two ordered endpoints, without float conversion.
pub fn interval(arguments: &[String], cursor: &mut usize, flag: &str) -> Result<RationalInterval> {
    let start = *cursor;
    while *cursor < arguments.len() && !arguments[*cursor].starts_with("--") {
        *cursor += 1;
    }
    match &arguments[start..*cursor] {
        [value] => Ok(RationalInterval::point(value.parse()?)),
        [lo, hi] => RationalInterval::new(lo.parse()?, hi.parse()?),
        _ => Err(invalid(format!(
            "{flag} takes one exact value or two interval endpoints"
        ))),
    }
}

pub fn pair(arguments: &[String], cursor: &mut usize, flag: &str) -> Result<(Rational, Rational)> {
    let values = take(arguments, cursor, 2, flag)?;
    Ok((values[0].parse()?, values[1].parse()?))
}

pub fn domain(arguments: &[String], cursor: &mut usize, flag: &str) -> Result<RationalInterval> {
    let (lo, hi) = pair(arguments, cursor, flag)?;
    RationalInterval::new(lo, hi)
}
