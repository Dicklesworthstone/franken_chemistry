//! The embedded FW-58.01 transcriptions, parsed at run time into exact rationals.
//!
//! - CIAAW 2024 standard atomic weights: `interval` rows keep the printed ends `[a, b]`; `value` rows `v(u)`
//!   become `[v − u, v + u]`, where `u` is the parenthesised digits placed at the last printed digit of `v`.
//!   The transcription's own `uncertainty` column must agree with that derivation, or the table is refused.
//!   The abridged and conventional columns are never used.
//! - CODATA 2022 `M_u`, stored in kg mol^-1. It is converted exactly to g mol^-1 (1e-3 kg/mol = 1 g/mol) and
//!   widened to `value ± 5 × standard_uncertainty`. The factor 5 is a coverage convention, not a statistic.

use std::sync::OnceLock;

use crate::rational::pow10;
use crate::{Rational, XcheckError};

/// The FW-58.01 clean-room CIAAW transcription, byte for byte.
pub const CIAAW_TSV: &str = include_str!("../data/ciaaw-2024-second.tsv");
/// The FW-58.01 clean-room CODATA 2022 `M_u` transcription, byte for byte.
pub const CODATA_MU_TSV: &str = include_str!("../data/codata-2022-mu.tsv");

/// The coverage factor applied to the CODATA standard uncertainty of `M_u` (a convention, FW-56.01).
pub const MU_COVERAGE_FACTOR: i128 = 5;

/// Real elements with no standard atomic weight (an em dash on the CIAAW page): Tc, Pm, Po, At, Rn, Fr, Ra,
/// Ac and Np–Og. They refuse as [`XcheckError::NoStandardWeight`], not as unknown symbols.
pub const NO_STANDARD_WEIGHT: [&str; 34] = [
    "Tc", "Pm", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Np", "Pu", "Am", "Cm", "Bk", "Cf", "Es", "Fm",
    "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh", "Fl", "Mc", "Lv",
    "Ts", "Og",
];

const CIAAW_HEADER: [&str; 13] = [
    "symbol",
    "Z",
    "kind",
    "low",
    "high",
    "value",
    "unc_paren",
    "uncertainty",
    "conventional",
    "abridged",
    "abridged_pm",
    "notes",
    "source",
];

const MU_HEADER: [&str; 8] = [
    "quantity",
    "symbol",
    "value",
    "standard_uncertainty",
    "unit",
    "concise",
    "relative_standard_uncertainty",
    "source",
];

/// How CIAAW prints an element's standard atomic weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeightKind {
    /// `[a, b]`.
    Interval,
    /// `v(u)`.
    Value,
}

/// One element's standard atomic weight interval `W_e = [low, high]`, dimensionless and exact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardWeight {
    /// Element symbol.
    pub symbol: String,
    /// Atomic number.
    pub z: u32,
    /// Printed form.
    pub kind: WeightKind,
    /// `a` for an interval element, `v − u` for a value element.
    pub low: Rational,
    /// `b` for an interval element, `v + u` for a value element.
    pub high: Rational,
    /// The printed digits: `[a, b]` or `v(u)`.
    pub printed: String,
}

/// The parsed CIAAW table, in file order (ascending Z).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    elements: Vec<StandardWeight>,
}

impl Table {
    /// Parse a CIAAW transcription in the FW-58.01 format. Any deviation is a typed [`XcheckError::Table`].
    pub fn parse(text: &str) -> Result<Self, XcheckError> {
        let mut elements: Vec<StandardWeight> = Vec::new();
        let mut header_seen = false;
        for (idx, line) in text.lines().enumerate() {
            let lineno = idx + 1;
            let err = |reason: String| XcheckError::Table {
                line: lineno,
                reason,
            };
            if line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            if !header_seen {
                if fields != CIAAW_HEADER {
                    return Err(err(format!(
                        "expected the header `{}`",
                        CIAAW_HEADER.join("\\t")
                    )));
                }
                header_seen = true;
                continue;
            }
            if fields.len() != CIAAW_HEADER.len() {
                return Err(err(format!(
                    "expected {} tab-separated fields, found {}",
                    CIAAW_HEADER.len(),
                    fields.len()
                )));
            }
            let row = parse_weight_row(&fields).map_err(err)?;
            if let Some(prev) = elements.last() {
                if row.z <= prev.z {
                    return Err(err(format!(
                        "Z {} does not increase after {}",
                        row.z, prev.z
                    )));
                }
            }
            if elements.iter().any(|e| e.symbol == row.symbol) {
                return Err(err(format!("duplicate symbol `{}`", row.symbol)));
            }
            if NO_STANDARD_WEIGHT.contains(&row.symbol.as_str()) {
                return Err(err(format!(
                    "`{}` is listed as having no standard weight",
                    row.symbol
                )));
            }
            elements.push(row);
        }
        if !header_seen {
            return Err(XcheckError::Table {
                line: 0,
                reason: "no header line".to_owned(),
            });
        }
        if elements.is_empty() {
            return Err(XcheckError::Table {
                line: 0,
                reason: "no element rows".to_owned(),
            });
        }
        Ok(Self { elements })
    }

    /// The weight of `symbol`, if the table has it.
    #[must_use]
    pub fn get(&self, symbol: &str) -> Option<&StandardWeight> {
        self.elements.iter().find(|e| e.symbol == symbol)
    }

    /// All rows, in ascending Z.
    #[must_use]
    pub fn elements(&self) -> &[StandardWeight] {
        &self.elements
    }
}

fn is_symbol(s: &str) -> bool {
    let b = s.as_bytes();
    match b {
        [u] => u.is_ascii_uppercase(),
        [u, l] => u.is_ascii_uppercase() && l.is_ascii_lowercase(),
        _ => false,
    }
}

fn decimal(text: &str, column: &str) -> Result<Rational, String> {
    Rational::parse_decimal(text).map_err(|e| format!("column `{column}`: {e}"))
}

fn fraction_digits(text: &str) -> u32 {
    text.split_once('.')
        .map_or(0, |(_, f)| u32::try_from(f.len()).unwrap_or(u32::MAX))
}

fn arith(e: XcheckError) -> String {
    e.to_string()
}

fn parse_weight_row(f: &[&str]) -> Result<StandardWeight, String> {
    let (symbol, z, kind) = (f[0], f[1], f[2]);
    let (low, high, value, unc_paren, uncertainty) = (f[3], f[4], f[5], f[6], f[7]);
    if !is_symbol(symbol) {
        return Err(format!("`{symbol}` is not an element symbol"));
    }
    if symbol == "D" || symbol == "T" {
        return Err(format!("`{symbol}` is an isotope label, not an element"));
    }
    let z: u32 = z
        .parse()
        .ok()
        .filter(|z| (1..=118).contains(z) && f[1].bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| format!("Z `{}` is not an integer in 1..=118", f[1]))?;
    match kind {
        "interval" => {
            if !(value.is_empty() && unc_paren.is_empty() && uncertainty.is_empty()) {
                return Err(
                    "an interval row must leave value, unc_paren and uncertainty empty".to_owned(),
                );
            }
            let a = decimal(low, "low")?;
            let b = decimal(high, "high")?;
            if !(a.is_positive() && a < b) {
                return Err(format!("interval [{low}, {high}] must satisfy 0 < a < b"));
            }
            Ok(StandardWeight {
                symbol: symbol.to_owned(),
                z,
                kind: WeightKind::Interval,
                low: a,
                high: b,
                printed: format!("[{low}, {high}]"),
            })
        }
        "value" => {
            if !(low.is_empty() && high.is_empty()) {
                return Err("a value row must leave low and high empty".to_owned());
            }
            let v = decimal(value, "value")?;
            if unc_paren.is_empty()
                || !unc_paren.bytes().all(|b| b.is_ascii_digit())
                || unc_paren.starts_with('0')
            {
                return Err(format!("unc_paren `{unc_paren}` is not a positive integer"));
            }
            // u = (digits in the parentheses) × 10^-(digits after the point in v): concise notation.
            let places = fraction_digits(value);
            let digits = decimal(unc_paren, "unc_paren")?;
            let u = digits
                .checked_mul(Rational::new(1, pow10(places).map_err(arith)?).map_err(arith)?)
                .map_err(arith)?;
            let printed_u = decimal(uncertainty, "uncertainty")?;
            if printed_u != u || fraction_digits(uncertainty) != places {
                return Err(format!(
                    "uncertainty `{uncertainty}` disagrees with {value}({unc_paren}) scaled to the last digit"
                ));
            }
            let lo = v.checked_sub(u).map_err(arith)?;
            let hi = v.checked_add(u).map_err(arith)?;
            if !lo.is_positive() {
                return Err(format!("{value}({unc_paren}) has a non-positive lower end"));
            }
            Ok(StandardWeight {
                symbol: symbol.to_owned(),
                z,
                kind: WeightKind::Value,
                low: lo,
                high: hi,
                printed: format!("{value}({unc_paren})"),
            })
        }
        other => Err(format!("kind `{other}` is neither `interval` nor `value`")),
    }
}

/// The CODATA 2022 molar mass constant interval, in g mol^-1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MolarMassConstant {
    /// The CODATA value, converted exactly to g/mol.
    pub value: Rational,
    /// The CODATA standard uncertainty, converted exactly to g/mol.
    pub standard_uncertainty: Rational,
    /// `value − 5 × standard_uncertainty`.
    pub lo: Rational,
    /// `value + 5 × standard_uncertainty`.
    pub hi: Rational,
}

impl MolarMassConstant {
    /// Parse the FW-58.01 `M_u` file. Any deviation is a typed [`XcheckError::MolarMassConstant`].
    pub fn parse(text: &str) -> Result<Self, XcheckError> {
        let mut header_seen = false;
        let mut found: Option<Self> = None;
        for (idx, line) in text.lines().enumerate() {
            let lineno = idx + 1;
            let err = |reason: String| XcheckError::MolarMassConstant {
                line: lineno,
                reason,
            };
            if line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            if !header_seen {
                if fields != MU_HEADER {
                    return Err(err(format!(
                        "expected the header `{}`",
                        MU_HEADER.join("\\t")
                    )));
                }
                header_seen = true;
                continue;
            }
            if fields.len() != MU_HEADER.len() {
                return Err(err(format!(
                    "expected {} fields, found {}",
                    MU_HEADER.len(),
                    fields.len()
                )));
            }
            if found.is_some() {
                return Err(err("more than one data row".to_owned()));
            }
            found = Some(parse_mu_row(&fields).map_err(err)?);
        }
        found.ok_or(XcheckError::MolarMassConstant {
            line: 0,
            reason: "no M_u row".to_owned(),
        })
    }
}

/// `mantissa[e±exp]`, exact.
fn scientific(text: &str, column: &str) -> Result<Rational, String> {
    let (mant, exp) = match text.split_once('e') {
        Some((m, e)) => (m, Some(e)),
        None => (text, None),
    };
    let m = decimal(mant, column)?;
    scale_by_exponent(m, exp, column)
}

fn scale_by_exponent(m: Rational, exp: Option<&str>, column: &str) -> Result<Rational, String> {
    let Some(exp) = exp else { return Ok(m) };
    let (neg, digits) = match exp.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, exp.strip_prefix('+').unwrap_or(exp)),
    };
    if digits.is_empty() || digits.len() > 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("column `{column}`: bad exponent `e{exp}`"));
    }
    let k: u32 = digits
        .parse()
        .map_err(|_| format!("column `{column}`: bad exponent `e{exp}`"))?;
    let p = Rational::from_int(pow10(k).map_err(arith)?).map_err(arith)?;
    if neg {
        m.checked_mul(Rational::new(1, p.numer()).map_err(arith)?)
            .map_err(arith)
    } else {
        m.checked_mul(p).map_err(arith)
    }
}

fn parse_mu_row(f: &[&str]) -> Result<MolarMassConstant, String> {
    let (symbol, value, std_unc, unit, concise) = (f[1], f[2], f[3], f[4], f[5]);
    if symbol != "M_u" {
        return Err(format!("symbol `{symbol}` is not `M_u`"));
    }
    if unit != "kg mol^-1" {
        return Err(format!("unit `{unit}` is not `kg mol^-1`"));
    }
    // 1e-3 kg/mol = 1 g/mol exactly, so g/mol = 1000 × (kg/mol).
    let kg_to_g = Rational::from_int(1000).map_err(arith)?;
    let v = scientific(value, "value")?
        .checked_mul(kg_to_g)
        .map_err(arith)?;
    let u = scientific(std_unc, "standard_uncertainty")?
        .checked_mul(kg_to_g)
        .map_err(arith)?;

    // The concise form `v(digits)e-3` must say the same thing.
    let (head, exp) = match concise.split_once(')') {
        Some((h, rest)) => (h, rest.strip_prefix('e')),
        None => return Err(format!("concise `{concise}` has no `)`")),
    };
    let Some((mant, paren)) = head.split_once('(') else {
        return Err(format!("concise `{concise}` has no `(`"));
    };
    let cv = scale_by_exponent(decimal(mant, "concise")?, exp, "concise")?
        .checked_mul(kg_to_g)
        .map_err(arith)?;
    let cu_digits = decimal(paren, "concise")?;
    let cu = scale_by_exponent(
        cu_digits
            .checked_mul(
                Rational::new(1, pow10(fraction_digits(mant)).map_err(arith)?).map_err(arith)?,
            )
            .map_err(arith)?,
        exp,
        "concise",
    )?
    .checked_mul(kg_to_g)
    .map_err(arith)?;
    if cv != v || cu != u {
        return Err(format!(
            "concise `{concise}` disagrees with value `{value}` and uncertainty `{std_unc}`"
        ));
    }

    let k = Rational::from_int(MU_COVERAGE_FACTOR).map_err(arith)?;
    let half = u.checked_mul(k).map_err(arith)?;
    let lo = v.checked_sub(half).map_err(arith)?;
    let hi = v.checked_add(half).map_err(arith)?;
    if !(lo.is_positive() && u.is_positive()) {
        return Err("M_u interval must be positive with a positive uncertainty".to_owned());
    }
    Ok(MolarMassConstant {
        value: v,
        standard_uncertainty: u,
        lo,
        hi,
    })
}

/// The embedded CIAAW table, parsed once.
pub fn table() -> Result<&'static Table, XcheckError> {
    static TABLE: OnceLock<Result<Table, XcheckError>> = OnceLock::new();
    TABLE
        .get_or_init(|| Table::parse(CIAAW_TSV))
        .as_ref()
        .map_err(Clone::clone)
}

/// The embedded CODATA `M_u` interval in g/mol, parsed once.
pub fn molar_mass_constant() -> Result<&'static MolarMassConstant, XcheckError> {
    static MU: OnceLock<Result<MolarMassConstant, XcheckError>> = OnceLock::new();
    MU.get_or_init(|| MolarMassConstant::parse(CODATA_MU_TSV))
        .as_ref()
        .map_err(Clone::clone)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tsv_with(row: &str) -> String {
        format!("# c\n{}\n{row}\n", CIAAW_HEADER.join("\t"))
    }

    #[test]
    fn embedded_files_parse() {
        let t = table().unwrap();
        assert_eq!(t.elements().len(), 84);
        let mu = molar_mass_constant().unwrap();
        assert!(mu.lo < mu.value && mu.value < mu.hi);
    }

    #[test]
    fn mutated_tables_are_typed_refusals() {
        let good = "H\t1\tinterval\t1.00784\t1.00811\t\t\t\t1.0080\t1.0080\t0.0002\tm\tS1;S2";
        assert!(Table::parse(&tsv_with(good)).is_ok());
        let cases = [
            // uncertainty column disagrees with the concise expansion
            "Fe\t26\tvalue\t\t\t55.845\t2\t0.02\t\t55.845\t0.002\t\tS1;S2",
            // same value, wrong number of places in the uncertainty column
            "Fe\t26\tvalue\t\t\t55.845\t2\t0.0020\t\t55.845\t0.002\t\tS1;S2",
            // reversed interval
            "H\t1\tinterval\t1.00811\t1.00784\t\t\t\t1.0080\t1.0080\t0.0002\tm\tS1;S2",
            // not a decimal
            "H\t1\tinterval\t1,00784\t1.00811\t\t\t\t1.0080\t1.0080\t0.0002\tm\tS1;S2",
            // unknown kind
            "H\t1\trange\t1.00784\t1.00811\t\t\t\t1.0080\t1.0080\t0.0002\tm\tS1;S2",
            // missing field
            "H\t1\tinterval\t1.00784\t1.00811\t\t\t1.0080\t1.0080\t0.0002\tm\tS1;S2",
            // bad symbol
            "HX\t1\tinterval\t1.00784\t1.00811\t\t\t\t1.0080\t1.0080\t0.0002\tm\tS1;S2",
            // element without a standard weight
            "Tc\t43\tvalue\t\t\t98\t1\t1\t\t\t\t\tS1;S2",
            // zero parenthesised digits
            "Fe\t26\tvalue\t\t\t55.845\t0\t0.000\t\t55.845\t0.002\t\tS1;S2",
        ];
        for row in cases {
            let got = Table::parse(&tsv_with(row));
            assert!(
                matches!(got, Err(XcheckError::Table { line: 3, .. })),
                "{row:?} gave {got:?}"
            );
        }
        let dup = format!("{}\n{good}\n{good}\n", CIAAW_HEADER.join("\t"));
        assert!(matches!(
            Table::parse(&dup),
            Err(XcheckError::Table { line: 3, .. })
        ));
        assert!(matches!(
            Table::parse("# only comments\n"),
            Err(XcheckError::Table { line: 0, .. })
        ));
        assert!(matches!(
            Table::parse("symbol\tZ\n"),
            Err(XcheckError::Table { line: 1, .. })
        ));
    }

    #[test]
    fn mutated_mu_files_are_typed_refusals() {
        let header = MU_HEADER.join("\t");
        let row = |v: &str, u: &str, unit: &str, concise: &str| {
            format!("{header}\nmolar mass constant\tM_u\t{v}\t{u}\t{unit}\t{concise}\t3.1e-10\tx\n")
        };
        assert!(
            MolarMassConstant::parse(&row(
                "1.00000000105e-3",
                "0.00000000031e-3",
                "kg mol^-1",
                "1.00000000105(31)e-3"
            ))
            .is_ok()
        );
        for text in [
            row(
                "1.00000000106e-3",
                "0.00000000031e-3",
                "kg mol^-1",
                "1.00000000105(31)e-3",
            ),
            row(
                "1.00000000105e-3",
                "0.00000000032e-3",
                "kg mol^-1",
                "1.00000000105(31)e-3",
            ),
            row(
                "1.00000000105e-3",
                "0.00000000031e-3",
                "g mol^-1",
                "1.00000000105(31)e-3",
            ),
            row(
                "1.00000000105e-3",
                "0.00000000031e-3",
                "kg mol^-1",
                "1.00000000105(31",
            ),
            row(
                "1.00000000105x-3",
                "0.00000000031e-3",
                "kg mol^-1",
                "1.00000000105(31)e-3",
            ),
            format!("{header}\n"),
        ] {
            assert!(
                matches!(
                    MolarMassConstant::parse(&text),
                    Err(XcheckError::MolarMassConstant { .. })
                ),
                "{text:?}"
            );
        }
    }
}
