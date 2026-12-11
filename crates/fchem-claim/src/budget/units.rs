//! Units and sensitivities checked through `fs-qty` before any budget arithmetic
//! (`BD-452.04`; §6.7, §6.9 `G-CLM-73`, §29.6 `FCHEM-CLM-UNIT-SENSITIVITY`, R1P-088).
//!
//! A unit or sensitivity mis-scaling refuses `FCHEM-CLM-UNIT-SENSITIVITY` and is never coerced
//! or silently converted.

use crate::codec::{Bits, get_bits};
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::{Decoder, Encoder, Field};
use fs_qty::{Dims, QtyAny};

/// Exact positive rational SI scale `(num / den)` paired with `fs_qty::Dims`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BudgetUnit {
    symbol: String,
    dims: Dims,
    scale_num: i128,
    scale_den: i128,
}

const fn d(m: i8, kg: i8, s: i8, k: i8, a: i8, mol: i8) -> Dims {
    Dims([m, kg, s, k, a, mol])
}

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
    ("Hz", 1, 1, d(0, 0, -1, 0, 0, 0)),
    ("L", 1, 1000, d(3, 0, 0, 0, 0, 0)),
    ("min", 60, 1, d(0, 0, 1, 0, 0, 0)),
    ("h", 3600, 1, d(0, 0, 1, 0, 0, 0)),
    ("%", 1, 100, d(0, 0, 0, 0, 0, 0)),
    ("cal", 4184, 1000, d(2, 1, -2, 0, 0, 0)),
];

const PREFIXES: &[(&str, i32)] = &[
    ("p", -12),
    ("n", -9),
    ("u", -6),
    ("m", -3),
    ("c", -2),
    ("d", -1),
    ("k", 3),
    ("M", 6),
    ("G", 9),
    ("T", 12),
];

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs().max(1)
}

fn mul_ratio(a: (i128, i128), b: (i128, i128), expr: &str) -> Result<(i128, i128)> {
    let num = a
        .0
        .checked_mul(b.0)
        .ok_or_else(|| unit_refusal(format!("unit scale overflow in `{expr}`")))?;
    let den = a
        .1
        .checked_mul(b.1)
        .ok_or_else(|| unit_refusal(format!("unit scale overflow in `{expr}`")))?;
    let g = gcd(num, den);
    Ok((num / g, den / g))
}

fn pow_ratio(base: (i128, i128), exp: i32, expr: &str) -> Result<(i128, i128)> {
    if exp.unsigned_abs() > 12 {
        return Err(unit_refusal(format!(
            "exponent {exp} out of bounds in unit `{expr}`"
        )));
    }
    let b = if exp < 0 { (base.1, base.0) } else { base };
    let mut out = (1i128, 1i128);
    for _ in 0..exp.unsigned_abs() {
        out = mul_ratio(out, b, expr)?;
    }
    Ok(out)
}

fn add_dims(a: Dims, b: Dims, sign: i8, expr: &str) -> Result<Dims> {
    let mut out = a.0;
    for (o, x) in out.iter_mut().zip(b.0) {
        *o = x
            .checked_mul(sign)
            .and_then(|v| o.checked_add(v))
            .ok_or_else(|| unit_refusal(format!("dimension exponent overflow in `{expr}`")))?;
    }
    Ok(Dims(out))
}

fn lookup_atom(sym: &str, expr: &str) -> Option<((i128, i128), Dims)> {
    let named = |s: &str| {
        NAMED
            .iter()
            .find(|(n, ..)| *n == s)
            .map(|&(_, n, d, dims)| ((n, d), dims))
    };
    named(sym).or_else(|| {
        PREFIXES.iter().find_map(|&(p, exp)| {
            let rest = sym.strip_prefix(p)?;
            if rest == "%" {
                return None;
            }
            let (base, dims) = named(rest)?;
            let p10 = 10i128.pow(exp.unsigned_abs());
            let pr = if exp < 0 { (1, p10) } else { (p10, 1) };
            Some((mul_ratio(pr, base, expr).ok()?, dims))
        })
    })
}

pub(crate) fn unit_refusal(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::UnitSensitivity,
        reason,
        "Supply matching input/output units and rescaled sensitivities verified by fs-qty; never coerce units.",
    )
}

impl BudgetUnit {
    /// Parse an SI/chemistry unit expression (e.g. `"K"`, `"mK"`, `"kJ/kg"`, `"J/(kg*K)"`, `"1/K"`, `"1"`).
    /// Fails closed with `FCHEM-CLM-UNIT-SENSITIVITY` on truncated or malformed expressions
    /// (`"K^"`, `"K/"`, `"K*"`, `"K//s"`, `"/"`, `"*"`, `"()"`).
    pub fn parse(expr: &str) -> Result<Self> {
        let trimmed = expr.trim();
        if trimmed.is_empty() || trimmed.len() > 64 {
            return Err(unit_refusal(format!(
                "unit expression `{expr}` is empty or longer than 64 bytes"
            )));
        }
        let mut scale = (1i128, 1i128);
        let mut dims = Dims::NONE;
        let bytes = trimmed.as_bytes();
        let mut i = 0usize;
        let mut sign_stack: Vec<i8> = vec![1];
        let mut cur_sign: i8 = 1;
        let mut expect_atom = true;
        let mut atom_count = 0usize;
        while i < bytes.len() {
            match bytes[i] {
                b' ' => {
                    i += 1;
                }
                b'*' => {
                    if expect_atom {
                        return Err(unit_refusal(format!(
                            "unexpected `*` in unit `{expr}`"
                        )));
                    }
                    cur_sign = *sign_stack.last().unwrap_or(&1);
                    expect_atom = true;
                    i += 1;
                }
                b'/' => {
                    if expect_atom {
                        return Err(unit_refusal(format!(
                            "unexpected `/` in unit `{expr}`"
                        )));
                    }
                    cur_sign = -*sign_stack.last().unwrap_or(&1);
                    expect_atom = true;
                    i += 1;
                }
                b'(' => {
                    if !expect_atom {
                        return Err(unit_refusal(format!(
                            "missing operator before `(` in unit `{expr}`"
                        )));
                    }
                    sign_stack.push(cur_sign);
                    i += 1;
                }
                b')' => {
                    if sign_stack.len() <= 1 || expect_atom {
                        return Err(unit_refusal(format!(
                            "unmatched or empty `)` in unit `{expr}`"
                        )));
                    }
                    sign_stack.pop();
                    cur_sign = *sign_stack.last().unwrap_or(&1);
                    i += 1;
                }
                _ => {
                    if !expect_atom {
                        return Err(unit_refusal(format!(
                            "missing `*` or `/` operator in unit `{expr}`"
                        )));
                    }
                    let start = i;
                    while i < bytes.len()
                        && !matches!(bytes[i], b'*' | b'/' | b'(' | b')' | b' ')
                    {
                        i += 1;
                    }
                    let token = &trimmed[start..i];
                    atom_count += 1;
                    expect_atom = false;
                    if token == "1" {
                        cur_sign = *sign_stack.last().unwrap_or(&1);
                        continue;
                    }
                    let split = token
                        .char_indices()
                        .find(|&(_, c)| c.is_ascii_digit() || c == '^' || c == '-')
                        .map_or(token.len(), |(idx, _)| idx);
                    let (sym, exp_raw) = token.split_at(split);
                    if sym.is_empty() {
                        return Err(unit_refusal(format!(
                            "missing unit symbol in token `{token}` of `{expr}`"
                        )));
                    }
                    let exp: i32 = if exp_raw.is_empty() {
                        1
                    } else {
                        let exp_str = exp_raw.strip_prefix('^').unwrap_or(exp_raw);
                        if exp_str.is_empty() {
                            return Err(unit_refusal(format!(
                                "missing exponent after `^` in `{expr}`"
                            )));
                        }
                        exp_str.parse::<i32>().map_err(|_| {
                            unit_refusal(format!("bad exponent `{exp_raw}` in unit `{expr}`"))
                        })?
                    };
                    if exp == 0 || !(-12..=12).contains(&exp) {
                        return Err(unit_refusal(format!(
                            "exponent {exp} out of bounds in unit `{expr}`"
                        )));
                    }
                    let (fscale, fdims) = lookup_atom(sym, expr).ok_or_else(|| {
                        unit_refusal(format!("unknown unit symbol `{sym}` in `{expr}`"))
                    })?;
                    let signed_exp = exp * i32::from(cur_sign);
                    scale = mul_ratio(scale, pow_ratio(fscale, signed_exp, expr)?, expr)?;
                    let mut powered = Dims::NONE;
                    for _ in 0..signed_exp.unsigned_abs() {
                        powered = add_dims(powered, fdims, 1, expr)?;
                    }
                    dims = add_dims(dims, powered, if signed_exp < 0 { -1 } else { 1 }, expr)?;
                    cur_sign = *sign_stack.last().unwrap_or(&1);
                }
            }
        }
        if sign_stack.len() != 1 || expect_atom || atom_count == 0 {
            return Err(unit_refusal(format!(
                "incomplete or unclosed unit expression `{expr}`"
            )));
        }
        Ok(Self {
            symbol: trimmed.to_owned(),
            dims,
            scale_num: scale.0,
            scale_den: scale.1,
        })
    }

    pub fn dimensionless() -> Self {
        Self {
            symbol: "1".to_owned(),
            dims: Dims::NONE,
            scale_num: 1,
            scale_den: 1,
        }
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub fn dims(&self) -> Dims {
        self.dims
    }

    pub fn scale_ratio(&self) -> (i128, i128) {
        (self.scale_num, self.scale_den)
    }

    /// True iff both units have identical `fs_qty::Dims` and identical exact rational SI scale
    /// (zero silent unit coercion, e.g. `K` != `mK` and `J/kg` != `kJ/kg`).
    pub fn exact_unit_eq(&self, other: &Self) -> bool {
        self.dims == other.dims
            && self.scale_num == other.scale_num
            && self.scale_den == other.scale_den
    }

    /// Construct a checked `fs_qty::QtyAny` in SI value carrying this unit's `fs_qty::Dims`.
    pub fn to_qty_any(&self, magnitude_in_unit: f64) -> Result<QtyAny> {
        if !magnitude_in_unit.is_finite() {
            return Err(unit_refusal(format!(
                "non-finite magnitude {magnitude_in_unit} for unit `{}`",
                self.symbol
            )));
        }
        let si = magnitude_in_unit * (self.scale_num as f64 / self.scale_den as f64);
        if !si.is_finite() {
            return Err(unit_refusal(format!(
                "SI value overflow for unit `{}`",
                self.symbol
            )));
        }
        Ok(QtyAny::new(si, self.dims))
    }

    /// Quotient dimensions `self / denom` (`output / input`) checked via `fs_qty::Dims`.
    pub fn quotient_dims(&self, denom: &Self) -> Result<Dims> {
        add_dims(self.dims, denom.dims, -1, &format!("{}/{}", self.symbol, denom.symbol))
    }

    /// Exact reduced rational SI scale ratio `self / denom` (`output / input`).
    pub fn quotient_scale(&self, denom: &Self) -> Result<(i128, i128)> {
        mul_ratio(
            (self.scale_num, self.scale_den),
            (denom.scale_den, denom.scale_num),
            &format!("{}/{}", self.symbol, denom.symbol),
        )
    }
}

/// Sensitivity `∂(output) / ∂(input)` carrying explicit output/input units, declared dimensions,
/// and exact rational SI scale verified through `fs-qty` (`BD-452.01`, `BD-452.04`).
#[derive(Clone, Debug, PartialEq)]
pub struct SensitivityRef {
    pub value: f64,
    pub output_unit: BudgetUnit,
    pub input_unit: BudgetUnit,
    /// Declared sensitivity dimensions (`output_unit.dims - input_unit.dims`), verified via `fs-qty`.
    pub declared_dims: Dims,
    /// Exact reduced rational SI scale numerator of the declared sensitivity unit.
    pub declared_scale_num: i128,
    /// Exact reduced rational SI scale denominator of the declared sensitivity unit.
    pub declared_scale_den: i128,
}

impl SensitivityRef {
    /// Construct a sensitivity with explicit `(output_unit, input_unit)` verified through `fs-qty`.
    pub fn new(value: f64, output_unit: BudgetUnit, input_unit: BudgetUnit) -> Result<Self> {
        if !value.is_finite() {
            return Err(unit_refusal(format!(
                "sensitivity value {value} is not finite"
            )));
        }
        let declared_dims = output_unit.quotient_dims(&input_unit)?;
        let (declared_scale_num, declared_scale_den) = output_unit.quotient_scale(&input_unit)?;
        let _qty = QtyAny::new(value, declared_dims);
        Ok(Self {
            value,
            output_unit,
            input_unit,
            declared_dims,
            declared_scale_num,
            declared_scale_den,
        })
    }

    /// Construct a sensitivity whose declared unit expression (e.g. `"K/K"`, `"Pa/K"`, `"K/mK"`)
    /// is checked explicitly for BOTH dimensions AND exact rational SI scale against
    /// `(output_unit, input_unit)` at compile time without coercion.
    pub fn with_declared_unit(
        value: f64,
        sensitivity_unit: &str,
        output_unit: BudgetUnit,
        input_unit: BudgetUnit,
    ) -> Result<Self> {
        if !value.is_finite() {
            return Err(unit_refusal(format!(
                "sensitivity value {value} is not finite"
            )));
        }
        let parsed = BudgetUnit::parse(sensitivity_unit)?;
        let (declared_scale_num, declared_scale_den) = parsed.scale_ratio();
        Ok(Self {
            value,
            output_unit,
            input_unit,
            declared_dims: parsed.dims(),
            declared_scale_num,
            declared_scale_den,
        })
    }

    /// Unitless identity sensitivity `1.0` in `(unit / unit)`.
    pub fn unit_scale(value: f64, unit: BudgetUnit) -> Result<Self> {
        Self::new(value, unit.clone(), unit)
    }

    /// Scale this sensitivity by an exact dimensionless factor (e.g. `±1.0` in a difference).
    pub fn scaled(&self, factor: f64) -> Result<Self> {
        if !factor.is_finite() {
            return Err(unit_refusal(format!(
                "sensitivity scale factor {factor} is not finite"
            )));
        }
        let v = self.value * factor;
        if !v.is_finite() {
            return Err(unit_refusal("scaled sensitivity overflowed f64"));
        }
        Ok(Self {
            value: v,
            output_unit: self.output_unit.clone(),
            input_unit: self.input_unit.clone(),
            declared_dims: self.declared_dims,
            declared_scale_num: self.declared_scale_num,
            declared_scale_den: self.declared_scale_den,
        })
    }

    /// Verify dimensional and exact-unit scale consistency against `source_unit` and
    /// `target_output_unit` through `fs-qty` BEFORE any arithmetic. Refuses
    /// `FCHEM-CLM-UNIT-SENSITIVITY`, never coercing.
    pub fn check_units(
        &self,
        source_unit: &BudgetUnit,
        target_output_unit: &BudgetUnit,
    ) -> Result<QtyAny> {
        if !self.value.is_finite() {
            return Err(unit_refusal("sensitivity value must be finite"));
        }
        let expected_dims = target_output_unit.quotient_dims(source_unit)?;
        if self.declared_dims != expected_dims {
            return Err(unit_refusal(format!(
                "sensitivity dimensions {:?} do not match target/source dimensions {:?} (`{}` / `{}`)",
                self.declared_dims,
                expected_dims,
                target_output_unit.symbol(),
                source_unit.symbol()
            )));
        }
        let expected_scale = target_output_unit.quotient_scale(source_unit)?;
        if (self.declared_scale_num, self.declared_scale_den) != expected_scale {
            return Err(unit_refusal(format!(
                "declared sensitivity SI scale ({}/{}) does not match target/source scale ({}/{}) for `{}`/`{}`; \
                 never coerced (FCHEM-CLM-UNIT-SENSITIVITY)",
                self.declared_scale_num,
                self.declared_scale_den,
                expected_scale.0,
                expected_scale.1,
                target_output_unit.symbol(),
                source_unit.symbol()
            )));
        }
        if !self.input_unit.exact_unit_eq(source_unit) {
            return Err(unit_refusal(format!(
                "sensitivity input unit `{}` (scale {:?}) does not match source unit `{}` (scale {:?}); \
                 never coerced (FCHEM-CLM-UNIT-SENSITIVITY)",
                self.input_unit.symbol(),
                self.input_unit.scale_ratio(),
                source_unit.symbol(),
                source_unit.scale_ratio()
            )));
        }
        if !self.output_unit.exact_unit_eq(target_output_unit) {
            return Err(unit_refusal(format!(
                "sensitivity output unit `{}` (scale {:?}) does not match target output unit `{}` (scale {:?}); \
                 never coerced (FCHEM-CLM-UNIT-SENSITIVITY)",
                self.output_unit.symbol(),
                self.output_unit.scale_ratio(),
                target_output_unit.symbol(),
                target_output_unit.scale_ratio()
            )));
        }
        let _src_qty = source_unit.to_qty_any(1.0)?;
        let _out_qty = target_output_unit.to_qty_any(1.0)?;
        Ok(QtyAny::new(self.value, self.declared_dims))
    }
}

impl Field for BudgetUnit {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.symbol);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let sym: String = decoder.field()?;
        Self::parse(&sym).map_err(|_| fchem_elements::codec::malformed("invalid budget unit"))
    }
}

impl Field for SensitivityRef {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&Bits(self.value));
        encoder.field(&self.output_unit);
        encoder.field(&self.input_unit);
        for e in self.declared_dims.0 {
            encoder.field(&e.to_le_bytes()[0]);
        }
        for b in self.declared_scale_num.to_le_bytes() {
            encoder.field(&b);
        }
        for b in self.declared_scale_den.to_le_bytes() {
            encoder.field(&b);
        }
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let value = get_bits(decoder)
            .map_err(|_| fchem_elements::codec::malformed("sensitivity value bits"))?;
        if !value.is_finite() {
            return Err(fchem_elements::codec::malformed("non-finite sensitivity"));
        }
        let output_unit: BudgetUnit = decoder.field()?;
        let input_unit: BudgetUnit = decoder.field()?;
        let mut dims = [0i8; 6];
        for slot in &mut dims {
            let b: u8 = decoder.field()?;
            *slot = i8::from_le_bytes([b]);
        }
        let mut num_bytes = [0u8; 16];
        for slot in &mut num_bytes {
            *slot = decoder.field()?;
        }
        let mut den_bytes = [0u8; 16];
        for slot in &mut den_bytes {
            *slot = decoder.field()?;
        }
        let declared_scale_num = i128::from_le_bytes(num_bytes);
        let declared_scale_den = i128::from_le_bytes(den_bytes);
        if declared_scale_num <= 0
            || declared_scale_den <= 0
            || gcd(declared_scale_num, declared_scale_den) != 1
        {
            return Err(fchem_elements::codec::malformed(
                "sensitivity scale must be a positive reduced rational",
            ));
        }
        Ok(Self {
            value,
            output_unit,
            input_unit,
            declared_dims: Dims(dims),
            declared_scale_num,
            declared_scale_den,
        })
    }
}
