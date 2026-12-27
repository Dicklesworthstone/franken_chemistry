//! Runtime unit conversion for pack data (plan §48.6 CG3-04: compile-time `Qty` cannot cover data files).
//!
//! A unit expression is `factor (('*' | '·' | '/') factor)*`, strict left to right, where a factor is a named unit
//! with an optional SI prefix and an optional exponent (`m3`, `m^3`, `K^-1`). Scales are exact rationals, so a
//! composite such as `kcal/mol/Å^2` has an exact scale (4184e20) and a value converts to SI with one rounding of the
//! scale (if it is not an f64) and one of the product. `kcal` is the thermochemical kilocalorie, 4184 J exactly.
//! Affine units (degC) are not admitted: a temperature in the data path is in K.

use crate::refusal::{Refusal, Result, Rule};
use fs_qty::Dims;

const MAX_POWER: i8 = 12;
const MAX_UNIT_BYTES: usize = 64;

/// An exact positive rational scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scale {
    num: i128,
    den: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

fn overflow(expr: &str) -> Refusal {
    Refusal::new(
        Rule::Overflow,
        format!("unit scale of {expr:?} exceeds the exact representation"),
        "use a unit expression with a smaller scale",
    )
}

impl Scale {
    const ONE: Self = Self { num: 1, den: 1 };

    fn mul(self, other: Self, expr: &str) -> Result<Self> {
        let num = self
            .num
            .checked_mul(other.num)
            .ok_or_else(|| overflow(expr))?;
        let den = self
            .den
            .checked_mul(other.den)
            .ok_or_else(|| overflow(expr))?;
        let g = gcd(num, den);
        Ok(Self {
            num: num / g,
            den: den / g,
        })
    }

    fn inv(self) -> Self {
        Self {
            num: self.den,
            den: self.num,
        }
    }

    fn pow(self, exp: i32, expr: &str) -> Result<Self> {
        let base = if exp < 0 { self.inv() } else { self };
        let mut out = Self::ONE;
        for _ in 0..exp.unsigned_abs() {
            out = out.mul(base, expr)?;
        }
        Ok(out)
    }

    fn pow10(exp: i32) -> Self {
        let p = 10i128.pow(exp.unsigned_abs());
        if exp < 0 {
            Self { num: 1, den: p }
        } else {
            Self { num: p, den: 1 }
        }
    }

    fn to_f64(self) -> f64 {
        // Each conversion rounds to nearest; for |num|, |den| < 2^53 both are exact and the quotient is correctly
        // rounded.
        self.num as f64 / self.den as f64
    }
}

/// `[m, kg, s, K, A, mol]` exponents.
const fn d(m: i8, kg: i8, s: i8, k: i8, a: i8, mol: i8) -> Dims {
    Dims([m, kg, s, k, a, mol])
}

/// Named units: symbol, scale numerator, scale denominator, dimensions.
const NAMED: &[(&str, i128, i128, Dims)] = &[
    ("m", 1, 1, d(1, 0, 0, 0, 0, 0)),
    ("g", 1, 1000, d(0, 1, 0, 0, 0, 0)),
    ("s", 1, 1, d(0, 0, 1, 0, 0, 0)),
    ("K", 1, 1, d(0, 0, 0, 1, 0, 0)),
    ("A", 1, 1, d(0, 0, 0, 0, 1, 0)),
    ("mol", 1, 1, d(0, 0, 0, 0, 0, 1)),
    ("N", 1, 1, d(1, 1, -2, 0, 0, 0)),
    ("Pa", 1, 1, d(-1, 1, -2, 0, 0, 0)),
    ("J", 1, 1, d(2, 1, -2, 0, 0, 0)),
    ("W", 1, 1, d(2, 1, -3, 0, 0, 0)),
    ("V", 1, 1, d(2, 1, -3, 0, -1, 0)),
    ("C", 1, 1, d(0, 0, 1, 0, 1, 0)),
    ("Hz", 1, 1, d(0, 0, -1, 0, 0, 0)),
    ("L", 1, 1000, d(3, 0, 0, 0, 0, 0)),
    ("min", 60, 1, d(0, 0, 1, 0, 0, 0)),
    ("h", 3600, 1, d(0, 0, 1, 0, 0, 0)),
    ("%", 1, 100, d(0, 0, 0, 0, 0, 0)),
    ("cal", 4184, 1000, d(2, 1, -2, 0, 0, 0)),
    ("Å", 1, 10_000_000_000, d(1, 0, 0, 0, 0, 0)),
    ("Ang", 1, 10_000_000_000, d(1, 0, 0, 0, 0, 0)),
];

const PREFIXES: &[(&str, i32)] = &[
    ("p", -12),
    ("n", -9),
    ("u", -6),
    ("µ", -6),
    ("m", -3),
    ("c", -2),
    ("d", -1),
    ("k", 3),
    ("M", 6),
    ("G", 9),
    ("T", 12),
];

/// A parsed unit: exact scale to SI and dimensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    scale: Scale,
    pub dims: Dims,
}

impl Unit {
    /// True when the unit is coherent SI (scale exactly 1).
    pub fn is_coherent(&self) -> bool {
        self.scale == Scale::ONE
    }

    /// The scale to SI as the nearest f64.
    pub fn scale_f64(&self) -> f64 {
        self.scale.to_f64()
    }
}

fn grammar(expr: &str, why: &str) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        format!("unit {expr:?}: {why}"),
        "write the unit as SI symbols with optional prefixes and exponents, e.g. kg/m3, J/kg/K, K^-1",
    )
}

fn lookup(symbol: &str) -> Option<(Scale, Dims)> {
    let named = |s: &str| {
        NAMED
            .iter()
            .find(|(n, ..)| *n == s)
            .map(|&(_, num, den, dims)| (Scale { num, den }, dims))
    };
    named(symbol).or_else(|| {
        PREFIXES.iter().find_map(|&(p, exp)| {
            let rest = symbol.strip_prefix(p)?;
            if rest == "%" {
                return None;
            }
            let (scale, dims) = named(rest)?;
            Some((Scale::pow10(exp).mul(scale, symbol).ok()?, dims))
        })
    })
}

fn add_dims(a: Dims, b: Dims, sign: i8, expr: &str) -> Result<Dims> {
    let mut out = a.0;
    for (o, x) in out.iter_mut().zip(b.0) {
        *o = x
            .checked_mul(sign)
            .and_then(|x| o.checked_add(x))
            .ok_or_else(|| overflow(expr))?;
    }
    Ok(Dims(out))
}

/// Parse a unit expression. `1` (alone) is dimensionless.
pub fn parse_unit(expr: &str) -> Result<Unit> {
    if expr == "1" {
        return Ok(Unit {
            scale: Scale::ONE,
            dims: Dims::NONE,
        });
    }
    if expr.is_empty() || expr.len() > MAX_UNIT_BYTES {
        return Err(grammar(expr, "empty or longer than 64 bytes"));
    }
    let mut scale = Scale::ONE;
    let mut dims = Dims::NONE;
    let mut sign = 1i8;
    let mut rest = expr;
    loop {
        let end = rest
            .char_indices()
            .find(|&(_, c)| matches!(c, '*' | '/' | '·'))
            .map_or(rest.len(), |(i, _)| i);
        let factor = &rest[..end];
        let split = factor
            .char_indices()
            .find(|&(_, c)| c.is_ascii_digit() || c == '^' || c == '-')
            .map_or(factor.len(), |(i, _)| i);
        let (symbol, exponent) = factor.split_at(split);
        if exponent == "^" {
            return Err(grammar(expr, "missing exponent after ^"));
        }
        let exponent = exponent.strip_prefix('^').unwrap_or(exponent);
        let exp: i32 = if exponent.is_empty() {
            1
        } else if exponent.len() <= 3
            && exponent
                .strip_prefix('-')
                .unwrap_or(exponent)
                .bytes()
                .all(|b| b.is_ascii_digit())
        {
            exponent
                .parse()
                .map_err(|_| grammar(expr, "bad exponent"))?
        } else {
            return Err(grammar(expr, "bad exponent"));
        };
        if exp == 0 || exp.abs() > i32::from(MAX_POWER) {
            return Err(grammar(
                expr,
                "exponent must be a nonzero integer within ±12",
            ));
        }
        let (fscale, fdims) = lookup(symbol)
            .ok_or_else(|| grammar(expr, &format!("unknown unit symbol {symbol:?}")))?;
        let exp = exp * i32::from(sign);
        scale = scale.mul(fscale.pow(exp, expr)?, expr)?;
        let mut powered = Dims::NONE;
        for _ in 0..exp.unsigned_abs() {
            powered = add_dims(powered, fdims, 1, expr)?;
        }
        dims = add_dims(dims, powered, if exp < 0 { -1 } else { 1 }, expr)?;
        if end == rest.len() {
            break;
        }
        let op = rest[end..].chars().next().unwrap_or('*');
        sign = if op == '/' { -1 } else { 1 };
        rest = &rest[end + op.len_utf8()..];
    }
    Ok(Unit { scale, dims })
}

/// Parse a finite decimal number token (`[+-]digits[.digits][(e|E)[+-]digits]`), correctly rounded.
/// Explicit negative zero and nonzero decimals that round to zero are not source measurements.
pub fn parse_number(token: &str) -> Result<f64> {
    let body = token.strip_prefix(['+', '-']).unwrap_or(token);
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let (whole, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits_ok = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let exp_ok = exponent.is_none_or(|e| {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        !e.is_empty() && e.len() <= 4 && digits_ok(e)
    });
    let shape_ok = !whole.is_empty()
        && digits_ok(whole)
        && digits_ok(frac)
        && (!mantissa.contains('.') || !frac.is_empty());
    if !(shape_ok && exp_ok) || token.len() > 64 {
        return Err(Refusal::new(
            Rule::EmitGrammar,
            format!("number {token:?} is not a finite decimal"),
            "write the value as a decimal, optionally with an exponent",
        ));
    }
    let value: f64 = token.parse().map_err(|_| {
        Refusal::new(
            Rule::EmitGrammar,
            format!("number {token:?}"),
            "write a finite decimal",
        )
    })?;
    if !value.is_finite() {
        return Err(Refusal::new(
            Rule::NonFinite,
            format!("number {token:?} is not finite in f64"),
            "write a value inside the f64 range",
        ));
    }
    if value == 0.0
        && (token.starts_with('-') || mantissa.bytes().any(|b| matches!(b, b'1'..=b'9')))
    {
        return Err(Refusal::new(
            Rule::EmitGrammar,
            format!("number {token:?} is a signed zero or underflows to zero"),
            "write zero without a minus sign or use a representable nonzero decimal",
        ));
    }
    Ok(value)
}

/// Convert `number unit` to coherent SI: exact when the unit is coherent, else one multiplication by the scale.
pub fn to_si(number: &str, unit: &str) -> Result<(f64, Dims)> {
    let value = parse_number(number)?;
    let unit = parse_unit(unit)?;
    let si = if unit.is_coherent() {
        value
    } else {
        value * unit.scale_f64()
    };
    if !si.is_finite() || (si == 0.0 && value != 0.0) {
        return Err(Refusal::new(
            Rule::Overflow,
            format!("{number} {unit:?} is outside f64 in SI"),
            "write the value in a unit nearer its magnitude",
        ));
    }
    Ok((si, unit.dims))
}

/// Convert a coherent-SI value to `unit`: exact when the unit is coherent, else one division by the scale.
pub fn from_si(value: f64, unit: &str) -> Result<f64> {
    let unit = parse_unit(unit)?;
    if !value.is_finite() {
        return Err(Refusal::new(
            Rule::NonFinite,
            "a non-finite SI value",
            "convert finite values only",
        ));
    }
    let out = if unit.is_coherent() {
        value
    } else {
        value / unit.scale_f64()
    };
    if !out.is_finite() || (out == 0.0 && value != 0.0) {
        return Err(Refusal::new(
            Rule::Overflow,
            "the converted value is outside f64",
            "use a unit nearer its magnitude",
        ));
    }
    Ok(out)
}

/// Canonical coherent-SI factors in base order. A product can have a larger
/// net power than any of its factors (e.g. W^5 contributes s^-15).
pub fn si_unit(dims: Dims) -> String {
    const BASE: [&str; 6] = ["m", "kg", "s", "K", "A", "mol"];
    let mut parts = Vec::new();
    for (base, mut power) in BASE.into_iter().zip(dims.0) {
        // Work towards zero, including when power is i8::MIN.
        while power != 0 {
            let part = power.clamp(-MAX_POWER, MAX_POWER);
            parts.push(if part == 1 {
                base.to_owned()
            } else {
                format!("{base}^{part}")
            });
            power -= part;
        }
    }
    if parts.is_empty() {
        "1".to_owned()
    } else {
        parts.join("*")
    }
}

/// Never emit a field that the pack's own reader cannot consume. A compact
/// derived unit can expand past the wire limit when written in SI bases.
pub(crate) fn tsv_unit(dims: Dims) -> Result<String> {
    let field = si_unit(dims);
    if field.len() > MAX_UNIT_BYTES {
        return Err(grammar(&field, "coherent SI expansion exceeds 64 bytes"));
    }
    Ok(field)
}
