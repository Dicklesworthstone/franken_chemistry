//! The `PU-CONV-1` constant set and the §31.2 exact conversions, each with its [`ConversionReceipt`] (INV-DATA-15).
//!
//! The molar masses are derived here from the five conventional atomic weights the plan pins (H 1.008, C 12.011,
//! N 14.007, O 15.999, K 39.098): M(KOH) = 56.105, M(NCO) = 42.017, M(H₂O) = 18.015, M(CO₂) = 44.009 g/mol and
//! EW_water = M(H₂O)/2 = 9.0075 g/eq. The conventional values are the plan's [U] convention, not re-verified against
//! CIAAW; [`conventional_weight_checks`] compares each with the pinned CIAAW pack in `fchem-elements` and reports the
//! result, inside or outside, without changing the convention.
//!
//! A conversion is exact conditional on its inputs and convention: an interval input yields the exact interval
//! enclosing every combination of its endpoints, with no probability law and no independence claim (§31.2). Nothing
//! here mints a colour or an admission; `admitted()` is always false.

use crate::units::{
    AcidNumber, CoreMassFraction, Density, EquivalentWeight, NamedInput, NcoContent, OhNumber,
    QuantityInput, Unit, invalid, named, nonnegative, positive_bounds,
};
use fchem_elements::table::{AtomicWeightTable, PACK_BLAKE3_HEX};
use fchem_elements::{Element, Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_polymer::{Architecture, FunctionalityDistribution, PolymerSpec};

pub(crate) const CONVENTION: &str = "PU-CONV-1\nH=1.008\nC=12.011\nN=14.007\nO=15.999\nK=39.098\nKOH=56.105\nNCO=42.017\nH2O=18.015\nCO2=44.009\nwater_equivalent_weight=9.0075\n";

/// The five conventional atomic weights `PU-CONV-1` is derived from, as exact decimals (§31.2).
pub const CONVENTIONAL_WEIGHTS: [(&str, &str); 5] = [
    ("H", "1.008"),
    ("C", "12.011"),
    ("N", "14.007"),
    ("O", "15.999"),
    ("K", "39.098"),
];

/// The `PU-CONV-1` molar masses and water equivalent weight, derived exactly from [`CONVENTIONAL_WEIGHTS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PuConstants {
    pub m_koh: Rational,
    pub m_nco: Rational,
    pub m_h2o: Rational,
    pub m_co2: Rational,
    pub ew_water: Rational,
}

fn weight(symbol: &str) -> Result<Rational> {
    let text = CONVENTIONAL_WEIGHTS
        .iter()
        .find(|(s, _)| *s == symbol)
        .map(|(_, w)| *w)
        .ok_or_else(|| {
            invalid(
                format!("{symbol} is not a PU-CONV-1 element"),
                "Use H, C, N, O or K.",
            )
        })?;
    text.parse()
}

/// Derive the `PU-CONV-1` constants from the conventional atomic weights (§31.2 DERIVATION).
pub fn pu_constants() -> Result<PuConstants> {
    static CACHE: std::sync::OnceLock<PuConstants> = std::sync::OnceLock::new();
    if let Some(&c) = CACHE.get() {
        return Ok(c);
    }
    let (h, c, n, o, k) = (
        weight("H")?,
        weight("C")?,
        weight("N")?,
        weight("O")?,
        weight("K")?,
    );
    let m_koh = k.checked_add(o)?.checked_add(h)?;
    let m_nco = n.checked_add(c)?.checked_add(o)?;
    let m_h2o = h.checked_mul(Rational::integer(2))?.checked_add(o)?;
    let m_co2 = c.checked_add(o.checked_mul(Rational::integer(2))?)?;
    let ew_water = m_h2o.checked_div(Rational::integer(2))?;
    let derived = PuConstants {
        m_koh,
        m_nco,
        m_h2o,
        m_co2,
        ew_water,
    };
    let _ = CACHE.set(derived);
    Ok(derived)
}

/// One conventional weight compared with the pinned CIAAW pack's standard atomic weight interval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConventionalWeightCheck {
    pub element: Element,
    pub conventional: Rational,
    pub pack_interval: RationalInterval,
    pub inside_pack_interval: bool,
}

/// Compare every `PU-CONV-1` conventional weight with the pinned pack (`fchem-elements`, [`PACK_BLAKE3_HEX`]). The
/// result is reported, never used to change the convention: `PU-CONV-1` is the plan's pinned conventional set.
pub fn conventional_weight_checks() -> Result<Vec<ConventionalWeightCheck>> {
    let table = AtomicWeightTable::pinned()?;
    CONVENTIONAL_WEIGHTS
        .iter()
        .map(|(symbol, text)| {
            let element = Element::parse(symbol)?;
            let conventional: Rational = text.parse()?;
            let pack_interval = table.standard_atomic_weight(element)?.interval;
            Ok(ConventionalWeightCheck {
                element,
                conventional,
                pack_interval,
                inside_pack_interval: pack_interval.contains(conventional),
            })
        })
        .collect()
}

/// Provenance of exact conventional constants, not an admitted mass-data pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConventionReceipt {
    pub id: &'static str,
    pub content_blake3: String,
    pub source: &'static str,
    pub applicability: &'static str,
    pub status: &'static str,
    /// BLAKE3 of the pinned CIAAW atomic-weight pack in `fchem-elements` the conventional weights are checked against.
    pub atomic_weight_pack_blake3: &'static str,
    /// The applicability predicate of the conversion constants (§13.1).
    pub applicability_predicate: &'static str,
}
pub fn pu_convention() -> ConventionReceipt {
    static DIGEST_HEX: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let content_blake3 = DIGEST_HEX
        .get_or_init(|| {
            fs_blake3::hash_domain("fchem.pu-convention.v1", CONVENTION.as_bytes()).to_hex()
        })
        .clone();
    ConventionReceipt {
        id: "PU-CONV-1",
        content_blake3,
        source: "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md §31.2",
        applicability: "normal terrestrial materials under the declared conventional weights",
        status: "illustrative conventional constants; not re-verified against CIAAW; no physical admission",
        atomic_weight_pack_blake3: PACK_BLAKE3_HEX,
        applicability_predicate: "normal terrestrial materials (§13.1)",
    }
}

/// A trace certifies no observation, model validity, or operation permission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionReceipt {
    pub operation: &'static str,
    pub convention: ConventionReceipt,
    pub inputs: Vec<NamedInput>,
    pub output: RationalInterval,
    pub output_unit: Unit,
}
impl ConversionReceipt {
    /// Arithmetic traces never carry admission authority.
    pub fn admitted(&self) -> bool {
        false
    }
}
pub(crate) fn receipt(
    operation: &'static str,
    inputs: Vec<NamedInput>,
    output: RationalInterval,
    unit: Unit,
) -> ConversionReceipt {
    ConversionReceipt {
        operation,
        convention: pu_convention(),
        inputs,
        output,
        output_unit: unit,
    }
}

/// An exact conversion result and the receipt that names its relation, constant set, inputs and output interval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    pub value: RationalInterval,
    pub receipt: ConversionReceipt,
}
impl Conversion {
    pub fn admitted(&self) -> bool {
        false
    }
}

fn point(value: Rational) -> RationalInterval {
    RationalInterval::point(value)
}
fn convert(
    operation: &'static str,
    inputs: Vec<NamedInput>,
    value: RationalInterval,
    unit: Unit,
) -> Conversion {
    Conversion {
        receipt: receipt(operation, inputs, value, unit),
        value,
    }
}
fn koh_mg() -> Result<RationalInterval> {
    static CACHE: std::sync::OnceLock<Rational> = std::sync::OnceLock::new();
    if let Some(&v) = CACHE.get() {
        return Ok(point(v));
    }
    let v = pu_constants()?.m_koh.checked_mul(Rational::integer(1000))?;
    let _ = CACHE.set(v);
    Ok(point(v))
}
fn mass_input(name: &str, mass_g: Rational) -> Result<NamedInput> {
    nonnegative(mass_g, name)?;
    Ok(named(name, Unit::Grams, QuantityInput::command(mass_g)))
}

/// EW_OH = 56 105 / OH# (g/eq). The OH number must exclude zero.
pub fn ew_oh(oh: &OhNumber) -> Result<Conversion> {
    positive_bounds(oh.input().bounds(), "OH number")?;
    let value = koh_mg()?.checked_div(oh.input().bounds())?;
    Ok(convert(
        "ew_oh = 56105 / oh_number",
        vec![named(
            "oh_number",
            Unit::MilligramsKohPerGram,
            oh.input().clone(),
        )],
        value,
        Unit::GramsPerEquivalent,
    ))
}

/// eq_OH = m · OH# / 56 105.
pub fn eq_oh(mass_g: Rational, oh: &OhNumber) -> Result<Conversion> {
    let mass = mass_input("mass", mass_g)?;
    let value = point(mass_g)
        .checked_mul(oh.input().bounds())?
        .checked_div(koh_mg()?)?;
    Ok(convert(
        "eq_oh = mass_g * oh_number / 56105",
        vec![
            mass,
            named("oh_number", Unit::MilligramsKohPerGram, oh.input().clone()),
        ],
        value,
        Unit::Equivalents,
    ))
}

/// eq_COOH = m · AN / 56 105. Whether it enters an index is the caller's declared convention (default off).
pub fn eq_cooh(mass_g: Rational, acid: &AcidNumber) -> Result<Conversion> {
    let mass = mass_input("mass", mass_g)?;
    let value = point(mass_g)
        .checked_mul(acid.input().bounds())?
        .checked_div(koh_mg()?)?;
    Ok(convert(
        "eq_cooh = mass_g * acid_number / 56105",
        vec![
            mass,
            named(
                "acid_number",
                Unit::MilligramsKohPerGram,
                acid.input().clone(),
            ),
        ],
        value,
        Unit::Equivalents,
    ))
}

/// EW_NCO = 4 201.7 / NCO% (g/eq).
pub fn ew_nco(nco: &NcoContent) -> Result<Conversion> {
    let m_nco_percent = pu_constants()?.m_nco.checked_mul(Rational::integer(100))?;
    let value = point(m_nco_percent).checked_div(nco.input().bounds())?;
    Ok(convert(
        "ew_nco = 4201.7 / nco_mass_percent",
        vec![named("nco_content", Unit::MassPercent, nco.input().clone())],
        value,
        Unit::GramsPerEquivalent,
    ))
}

/// eq = m / EW.
pub fn eq_from_ew(mass_g: Rational, ew: &EquivalentWeight) -> Result<Conversion> {
    let mass = mass_input("mass", mass_g)?;
    let value = point(mass_g).checked_div(ew.input().bounds())?;
    Ok(convert(
        "eq = mass_g / equivalent_weight",
        vec![
            mass,
            named(
                "equivalent_weight",
                Unit::GramsPerEquivalent,
                ew.input().clone(),
            ),
        ],
        value,
        Unit::Equivalents,
    ))
}

/// eq_water = m_water / 9.0075: two active-hydrogen equivalents per mole.
pub fn eq_water(water_g: &QuantityInput) -> Result<Conversion> {
    nonnegative(water_g.bounds().lo(), "water mass")?;
    let value = water_g
        .bounds()
        .checked_div(point(pu_constants()?.ew_water))?;
    Ok(convert(
        "eq_water = water_g / 9.0075 (two equivalents per mole)",
        vec![named("water", Unit::Grams, water_g.clone())],
        value,
        Unit::Equivalents,
    ))
}

/// The functionality distribution artefact of a network-precursor `PolymerSpec`. Refuses `FCHEM-ID-MISSING-AXIS` for
/// any other architecture: a distribution is stated, never inferred from an average (§31.2; PD-64).
pub fn functionality_distribution(spec: &PolymerSpec) -> Result<&FunctionalityDistribution> {
    match spec.architecture() {
        Architecture::NetworkPrecursor(distribution) => Ok(distribution),
        other => Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!("a {other:?} polymer spec states no functionality distribution"),
            "State the precursor's functionality distribution (number fractions) in its PolymerSpec.",
        )),
    }
}

/// Number-average functionality f_n = M_n / EW, with M_n from the `PolymerSpec` MWD artefact (§31.2 `Functionality`).
pub fn functionality_number_average(
    spec: &PolymerSpec,
    ew: &EquivalentWeight,
) -> Result<Conversion> {
    let mn = spec.mwd().mn();
    positive_bounds(mn, "number-average molar mass")?;
    positive_bounds(ew.input().bounds(), "equivalent weight")?;
    let value = mn.checked_div(ew.input().bounds())?;
    Ok(convert(
        "f_n = m_n / ew (m_n from the PolymerSpec MWD artefact)",
        vec![
            named(
                "m_n",
                Unit::GramsPerMole,
                QuantityInput::specified(mn, "PolymerSpec MWD number-average molar mass")?,
            ),
            named(
                "equivalent_weight",
                Unit::GramsPerEquivalent,
                ew.input().clone(),
            ),
        ],
        value,
        Unit::Dimensionless,
    ))
}

fn distribution_inputs(distribution: &FunctionalityDistribution) -> Result<Vec<NamedInput>> {
    distribution
        .fractions()
        .iter()
        .map(|(f, n)| {
            Ok(named(
                format!("n_f{f}"),
                Unit::Dimensionless,
                QuantityInput::specified(
                    point(*n),
                    "PolymerSpec functionality distribution (number fraction)",
                )?,
            ))
        })
        .collect()
}

/// Number-average functionality from the distribution: f_n = Σ f · n_f.
pub fn functionality_number_from_distribution(
    distribution: &FunctionalityDistribution,
) -> Result<Conversion> {
    let mut value = Rational::ZERO;
    for (f, n) in distribution.fractions() {
        value = value.checked_add(Rational::integer(i128::from(*f)).checked_mul(*n)?)?;
    }
    Ok(convert(
        "f_n = sum(f * n_f)",
        distribution_inputs(distribution)?,
        point(value),
        Unit::Dimensionless,
    ))
}

/// Group-weighted functionality f_w = Σ f · a_f with a_f = f · n_f / Σ f · n_f, from the number-fraction distribution
/// artefact only, never from mass fractions (§31.2; PD-64).
pub fn functionality_group_weighted(
    distribution: &FunctionalityDistribution,
) -> Result<Conversion> {
    let (mut first, mut second) = (Rational::ZERO, Rational::ZERO);
    for (f, n) in distribution.fractions() {
        let f = Rational::integer(i128::from(*f));
        first = first.checked_add(f.checked_mul(*n)?)?;
        second = second.checked_add(f.checked_mul(f)?.checked_mul(*n)?)?;
    }
    Ok(convert(
        "f_w = sum(f^2 * n_f) / sum(f * n_f)",
        distribution_inputs(distribution)?,
        point(second.checked_div(first)?),
        Unit::Dimensionless,
    ))
}

/// index = 100 · Σ eq_NCO / Σ eq_active-H.
pub fn isocyanate_index(
    nco_equivalents: RationalInterval,
    active_h_equivalents: RationalInterval,
) -> Result<Conversion> {
    positive_bounds(active_h_equivalents, "active-hydrogen equivalents")?;
    nonnegative(nco_equivalents.lo(), "NCO equivalents")?;
    let value = nco_equivalents
        .checked_mul(point(Rational::integer(100)))?
        .checked_div(active_h_equivalents)?;
    Ok(convert(
        "index = 100 * eq_nco / eq_active_h",
        vec![
            named(
                "eq_nco",
                Unit::Equivalents,
                QuantityInput::specified(nco_equivalents, "computed NCO equivalents")?,
            ),
            named(
                "eq_active_h",
                Unit::Equivalents,
                QuantityInput::specified(active_h_equivalents, "computed active-H equivalents")?,
            ),
        ],
        value,
        Unit::Index,
    ))
}

/// The index a commanded isocyanate mass achieves: 100 · (m / EW_NCO) / Σ eq_active-H.
pub fn achieved_index(
    isocyanate_mass_g: Rational,
    nco: &NcoContent,
    active_h_equivalents: RationalInterval,
) -> Result<Conversion> {
    positive_bounds(active_h_equivalents, "active-hydrogen equivalents")?;
    let mass = mass_input("isocyanate_mass", isocyanate_mass_g)?;
    let ew = ew_nco(nco)?;
    let value = point(isocyanate_mass_g)
        .checked_div(ew.value)?
        .checked_mul(point(Rational::integer(100)))?
        .checked_div(active_h_equivalents)?;
    Ok(convert(
        "index = 100 * (mass_g / ew_nco) / eq_active_h",
        vec![
            mass,
            named("nco_content", Unit::MassPercent, nco.input().clone()),
            named(
                "eq_active_h",
                Unit::Equivalents,
                QuantityInput::specified(active_h_equivalents, "computed active-H equivalents")?,
            ),
        ],
        value,
        Unit::Index,
    ))
}

/// Parts per hundred of a declared reference mass (pphp for a polyol reference, phr for a resin reference) to grams:
/// m = parts · m_reference / 100.
pub fn parts_to_mass(
    parts: Rational,
    reference_mass_g: Rational,
    unit: Unit,
) -> Result<Conversion> {
    if !matches!(
        unit,
        Unit::PartsPerHundredPolyol | Unit::PartsPerHundredResin
    ) {
        return Err(invalid(
            "parts conversion needs a pphp or phr unit",
            "Name the reference basis: parts per hundred polyol or per hundred resin.",
        ));
    }
    nonnegative(parts, "parts")?;
    positive_bounds(point(reference_mass_g), "reference mass")?;
    let value = point(
        parts
            .checked_mul(reference_mass_g)?
            .checked_div(Rational::integer(100))?,
    );
    Ok(convert(
        "mass_g = parts * reference_mass_g / 100",
        vec![
            named("parts", unit, QuantityInput::command(parts)),
            named(
                "reference_mass",
                Unit::Grams,
                QuantityInput::command(reference_mass_g),
            ),
        ],
        value,
        Unit::Grams,
    ))
}

/// Grams to parts per hundred of a declared reference mass: parts = 100 · m / m_reference.
pub fn mass_to_parts(
    mass_g: Rational,
    reference_mass_g: Rational,
    unit: Unit,
) -> Result<Conversion> {
    if !matches!(
        unit,
        Unit::PartsPerHundredPolyol | Unit::PartsPerHundredResin
    ) {
        return Err(invalid(
            "parts conversion needs a pphp or phr unit",
            "Name the reference basis: parts per hundred polyol or per hundred resin.",
        ));
    }
    let mass = mass_input("mass", mass_g)?;
    positive_bounds(point(reference_mass_g), "reference mass")?;
    let value = point(
        mass_g
            .checked_mul(Rational::integer(100))?
            .checked_div(reference_mass_g)?,
    );
    Ok(convert(
        "parts = 100 * mass_g / reference_mass_g",
        vec![
            mass,
            named(
                "reference_mass",
                Unit::Grams,
                QuantityInput::command(reference_mass_g),
            ),
        ],
        value,
        unit,
    ))
}

/// Parts per million by mass on a named basis (catalyst ppm): ppm = 10⁶ · m / m_basis.
pub fn mass_ppm(mass_g: Rational, basis_mass_g: Rational) -> Result<Conversion> {
    let mass = mass_input("mass", mass_g)?;
    positive_bounds(point(basis_mass_g), "basis mass")?;
    let value = point(
        mass_g
            .checked_mul(Rational::integer(1_000_000))?
            .checked_div(basis_mass_g)?,
    );
    Ok(convert(
        "ppm = 1e6 * mass_g / basis_mass_g",
        vec![
            mass,
            named(
                "basis_mass",
                Unit::Grams,
                QuantityInput::command(basis_mass_g),
            ),
        ],
        value,
        Unit::PartsPerMillion,
    ))
}

/// Solids fraction: non-volatile mass / total mass on a named basis.
pub fn solids_fraction(nonvolatile_g: Rational, total_g: Rational) -> Result<Conversion> {
    let nv = mass_input("nonvolatile_mass", nonvolatile_g)?;
    positive_bounds(point(total_g), "total mass")?;
    if nonvolatile_g > total_g {
        return Err(invalid(
            "non-volatile mass exceeds the total mass",
            "Declare the non-volatile slots of the same basis whose total is given.",
        ));
    }
    let value = point(nonvolatile_g.checked_div(total_g)?);
    Ok(convert(
        "solids = nonvolatile_mass / total_mass",
        vec![
            nv,
            named("total_mass", Unit::Grams, QuantityInput::command(total_g)),
        ],
        value,
        Unit::Dimensionless,
    ))
}

/// Mix ratio A:B by mass, m_A / m_B: exact for commanded masses.
pub fn mix_ratio_by_mass(mass_a_g: Rational, mass_b_g: Rational) -> Result<Conversion> {
    let a = mass_input("package_a_mass", mass_a_g)?;
    positive_bounds(point(mass_b_g), "package B mass")?;
    let value = point(mass_a_g.checked_div(mass_b_g)?);
    Ok(convert(
        "mix_ratio_mass = mass_a / mass_b",
        vec![
            a,
            named(
                "package_b_mass",
                Unit::Grams,
                QuantityInput::command(mass_b_g),
            ),
        ],
        value,
        Unit::Dimensionless,
    ))
}

/// Mix ratio A:B by volume at one temperature: (m_A/ρ_A) / (m_B/ρ_B). Both package densities must be stated, at the
/// same temperature; otherwise the ratio refuses `FCHEM-ID-MISSING-AXIS`. The result is an interval.
pub fn mix_ratio_by_volume(
    mass_a_g: Rational,
    mass_b_g: Rational,
    density_a: Option<&Density>,
    density_b: Option<&Density>,
) -> Result<Conversion> {
    let (Some(rho_a), Some(rho_b)) = (density_a, density_b) else {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "a mix ratio by volume needs both package densities at the mixing temperature",
            "State the density of package A and of package B, each with its temperature, or use the mass ratio.",
        ));
    };
    if rho_a.temperature_k() != rho_b.temperature_k() {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!(
                "package densities are stated at {} K and {} K, not at one mixing temperature",
                rho_a.temperature_k(),
                rho_b.temperature_k()
            ),
            "State both package densities at the same temperature T.",
        ));
    }
    let a = mass_input("package_a_mass", mass_a_g)?;
    positive_bounds(point(mass_b_g), "package B mass")?;
    let volume_a = point(mass_a_g).checked_div(rho_a.input().bounds())?;
    let volume_b = point(mass_b_g).checked_div(rho_b.input().bounds())?;
    let value = volume_a.checked_div(volume_b)?;
    Ok(convert(
        "mix_ratio_volume = (mass_a / density_a) / (mass_b / density_b) at one temperature",
        vec![
            a,
            named(
                "package_b_mass",
                Unit::Grams,
                QuantityInput::command(mass_b_g),
            ),
            named(
                "density_a",
                Unit::GramsPerCubicCentimetre,
                rho_a.input().clone(),
            ),
            named(
                "density_b",
                Unit::GramsPerCubicCentimetre,
                rho_b.input().clone(),
            ),
            named(
                "temperature",
                Unit::Kelvin,
                QuantityInput::command(rho_a.temperature_k()),
            ),
        ],
        value,
        Unit::Dimensionless,
    ))
}

/// PCM loading on the commanded `feed` basis: capsule mass / total feed mass (§31.2 `PcmLoading`). The
/// `final-after-co2` basis is a `RealizedComposition` basis (BD-554) and is not produced here.
pub fn pcm_capsule_loading_feed(capsule_g: Rational, feed_total_g: Rational) -> Result<Conversion> {
    let capsule = mass_input("capsule_mass", capsule_g)?;
    positive_bounds(point(feed_total_g), "feed total mass")?;
    if capsule_g > feed_total_g {
        return Err(invalid(
            "capsule mass exceeds the feed total",
            "The feed total includes the capsule slot; correct the amounts.",
        ));
    }
    let value = point(capsule_g.checked_div(feed_total_g)?);
    Ok(convert(
        "pcm_loading_feed = capsule_mass / feed_total_mass",
        vec![
            capsule,
            named(
                "feed_total_mass",
                Unit::Grams,
                QuantityInput::command(feed_total_g),
            ),
        ],
        value,
        Unit::Dimensionless,
    ))
}

/// PCM core loading on a basis: capsule fraction × core mass fraction (an interval from the capsule's declared range).
pub fn pcm_core_loading(
    capsule_fraction: RationalInterval,
    core: &CoreMassFraction,
) -> Result<Conversion> {
    nonnegative(capsule_fraction.lo(), "capsule fraction")?;
    let value = capsule_fraction.checked_mul(core.input().bounds())?;
    Ok(convert(
        "pcm_core_loading = capsule_fraction * core_mass_fraction",
        vec![
            named(
                "capsule_fraction",
                Unit::Dimensionless,
                QuantityInput::specified(capsule_fraction, "computed capsule fraction")?,
            ),
            named(
                "core_mass_fraction",
                Unit::Dimensionless,
                core.input().clone(),
            ),
        ],
        value,
        Unit::Dimensionless,
    ))
}
