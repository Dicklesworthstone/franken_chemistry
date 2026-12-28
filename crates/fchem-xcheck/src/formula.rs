//! A minimal formula reader, written for this crate alone.
//!
//! Grammar (informal):
//!
//! ```text
//! formula := part (dot multiplier? part)*        dot := '·' (U+00B7) | '.'
//! part    := item+
//! item    := symbol count? | '(' item+ ')' count? | '[' item+ ']' count?
//! symbol  := [A-Z][a-z]?                          count, multiplier := [1-9][0-9]*  (at most 2^53)
//! ```
//!
//! Only the parts after a dot take a leading multiplier (`CuSO4·5H2O`). A number in front of the first part, or
//! right after `(` or `[`, is a mass number and refuses as an isotope label (`13C`, `(13C)`, `[2]H`), as do the
//! symbols `D` and `T`. Charges, unknown symbols, elements without a standard weight, zero counts, leading-zero
//! counts, counts above 2^53, malformed groups, empty parts and any other character all refuse, each as
//! its own [`XcheckError`] variant. Groups may nest; a dot may not appear inside them.

use std::collections::BTreeMap;

use crate::XcheckError;
use crate::data::{NO_STANDARD_WEIGHT, Table, table};

/// The largest count the statement admits: 2^53.
pub const MAX_COUNT: u64 = 1 << 53;

/// An unlabelled element-count vector: every symbol is in the CIAAW table, every count is in `1..=2^53`, and
/// at least one element is present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counts {
    map: BTreeMap<String, u64>,
}

impl Counts {
    /// Build a count vector from `(symbol, count)` pairs; repeated symbols add up. The statement admits
    /// `0 ≤ nₑ ≤ 2^53`, so a zero entry is dropped (its symbol is still checked). Refuses the zero vector, an
    /// isotope symbol, an unknown or weightless element, and any count or total above 2^53.
    pub fn new<'a, I>(pairs: I) -> Result<Self, XcheckError>
    where
        I: IntoIterator<Item = (&'a str, u64)>,
    {
        let t = table()?;
        let mut acc: BTreeMap<usize, u64> = BTreeMap::new();
        for (symbol, n) in pairs {
            let idx = lookup(t, symbol, 0)?;
            if n == 0 {
                continue;
            }
            if n > MAX_COUNT {
                return Err(XcheckError::CountTooLarge { pos: 0 });
            }
            add(t, &mut acc, idx, n)?;
        }
        if acc.is_empty() {
            return Err(XcheckError::Empty);
        }
        Ok(Self::from_indexed(t, acc))
    }

    fn from_indexed(t: &Table, acc: BTreeMap<usize, u64>) -> Self {
        let map = acc
            .into_iter()
            .map(|(i, n)| (t.elements()[i].symbol.clone(), n))
            .collect();
        Self { map }
    }

    /// The count of `symbol` (zero when absent).
    #[must_use]
    pub fn get(&self, symbol: &str) -> u64 {
        self.map.get(symbol).copied().unwrap_or(0)
    }

    /// `(symbol, count)` in symbol order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, u64)> {
        self.map.iter().map(|(s, n)| (s.as_str(), *n))
    }

    /// Number of distinct elements (never zero).
    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Always false: a `Counts` holds at least one element.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// A flat formula in symbol order, counts of one omitted (`{"H": 2, "O": 1}` gives `H2O`). It reads back
    /// to the same vector.
    #[must_use]
    pub fn to_formula(&self) -> String {
        let mut out = String::new();
        for (s, n) in &self.map {
            out.push_str(s);
            if *n != 1 {
                out.push_str(&n.to_string());
            }
        }
        out
    }
}

fn lookup(t: &Table, symbol: &str, pos: usize) -> Result<usize, XcheckError> {
    if symbol == "D" || symbol == "T" {
        return Err(XcheckError::IsotopeLabel {
            pos,
            label: symbol.to_owned(),
        });
    }
    if let Some(i) = t.elements().iter().position(|e| e.symbol == symbol) {
        return Ok(i);
    }
    if NO_STANDARD_WEIGHT.contains(&symbol) {
        return Err(XcheckError::NoStandardWeight {
            pos,
            symbol: symbol.to_owned(),
        });
    }
    Err(XcheckError::UnknownElement {
        pos,
        symbol: symbol.to_owned(),
    })
}

fn too_large(t: &Table, idx: usize) -> XcheckError {
    XcheckError::TotalCountTooLarge {
        symbol: t.elements()[idx].symbol.clone(),
    }
}

/// `acc[idx] += n`, refused above 2^53. Both operands are at most 2^53, so the `u64` sum cannot overflow.
fn add(t: &Table, acc: &mut BTreeMap<usize, u64>, idx: usize, n: u64) -> Result<(), XcheckError> {
    let slot = acc.entry(idx).or_insert(0);
    let sum = slot.checked_add(n).ok_or_else(|| too_large(t, idx))?;
    if sum > MAX_COUNT {
        return Err(too_large(t, idx));
    }
    *slot = sum;
    Ok(())
}

/// Multiply every count by `k` (both at most 2^53, so the `u128` product cannot overflow) and merge into `dst`.
fn merge_scaled(
    t: &Table,
    dst: &mut BTreeMap<usize, u64>,
    src: BTreeMap<usize, u64>,
    k: u64,
) -> Result<(), XcheckError> {
    for (idx, n) in src {
        let product = u128::from(n) * u128::from(k);
        let scaled = u64::try_from(product)
            .ok()
            .filter(|p| *p <= MAX_COUNT)
            .ok_or_else(|| too_large(t, idx))?;
        add(t, dst, idx, scaled)?;
    }
    Ok(())
}

const fn is_dot(c: char) -> bool {
    matches!(c, '.' | '\u{00B7}')
}

const fn is_charge(c: char) -> bool {
    matches!(c, '+' | '-' | '^' | '\u{207A}' | '\u{207B}' | '\u{2212}')
}

struct Reader<'a> {
    text: &'a str,
    chars: Vec<(usize, char)>,
    i: usize,
    table: &'a Table,
}

impl Reader<'_> {
    fn peek(&self) -> Option<(usize, char)> {
        self.chars.get(self.i).copied()
    }

    fn pos(&self) -> usize {
        self.peek().map_or(self.text.len(), |(p, _)| p)
    }

    /// Digits at the cursor as a count: zero, a leading zero and anything above 2^53 refuse.
    fn count(&mut self) -> Result<u64, XcheckError> {
        let start = self.pos();
        let mut digits = String::new();
        while let Some((_, c)) = self.peek().filter(|(_, c)| c.is_ascii_digit()) {
            digits.push(c);
            self.i += 1;
        }
        if digits.bytes().all(|b| b == b'0') {
            return Err(XcheckError::ZeroCount { pos: start });
        }
        if digits.starts_with('0') {
            return Err(XcheckError::LeadingZeroCount { pos: start });
        }
        let mut value: u64 = 0;
        for b in digits.bytes() {
            value = value
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(b - b'0')))
                .filter(|v| *v <= MAX_COUNT)
                .ok_or(XcheckError::CountTooLarge { pos: start })?;
        }
        Ok(value)
    }

    fn optional_count(&mut self) -> Result<u64, XcheckError> {
        match self.peek() {
            Some((_, c)) if c.is_ascii_digit() => self.count(),
            _ => Ok(1),
        }
    }

    /// A number where an element or group must start: report it with the symbol it labels (`13C`).
    fn mass_number_label(&self, pos: usize) -> XcheckError {
        let rest = &self.text[pos..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let after = &rest[digits..];
        let mut sym = after
            .chars()
            .take(1)
            .filter(char::is_ascii_uppercase)
            .collect::<String>();
        if !sym.is_empty() {
            sym.extend(
                after
                    .chars()
                    .skip(1)
                    .take(1)
                    .filter(char::is_ascii_lowercase),
            );
        }
        XcheckError::IsotopeLabel {
            pos,
            label: format!("{}{sym}", &rest[..digits]),
        }
    }

    fn symbol(&mut self) -> Result<usize, XcheckError> {
        let start = self.pos();
        let mut sym = String::new();
        if let Some((_, c)) = self.peek() {
            sym.push(c);
            self.i += 1;
        }
        if let Some((_, c)) = self.peek().filter(|(_, c)| c.is_ascii_lowercase()) {
            sym.push(c);
            self.i += 1;
        }
        lookup(self.table, &sym, start)
    }

    /// One hydrate part, up to a top-level dot or the end. Groups use an explicit stack, so nesting depth
    /// cannot exhaust the call stack.
    fn part(&mut self) -> Result<BTreeMap<usize, u64>, XcheckError> {
        // The counts outside each open group, where it opened, and the bracket that closes it.
        let mut stack: Vec<(BTreeMap<usize, u64>, usize, char)> = Vec::new();
        let mut cur: BTreeMap<usize, u64> = BTreeMap::new();
        while let Some((pos, ch)) = self.peek() {
            match ch {
                c if is_dot(c) => {
                    if !stack.is_empty() {
                        return Err(XcheckError::MalformedParentheses {
                            pos,
                            reason: "hydrate dot inside a group",
                        });
                    }
                    break;
                }
                'A'..='Z' => {
                    let idx = self.symbol()?;
                    let n = self.optional_count()?;
                    add(self.table, &mut cur, idx, n)?;
                }
                '(' | '[' => {
                    self.i += 1;
                    let close = if ch == '(' { ')' } else { ']' };
                    stack.push((std::mem::take(&mut cur), pos, close));
                }
                ')' | ']' => {
                    self.i += 1;
                    let Some((parent, open, close)) = stack.pop() else {
                        return Err(XcheckError::MalformedParentheses {
                            pos,
                            reason: "a closing bracket without an open group",
                        });
                    };
                    if ch != close {
                        return Err(XcheckError::MalformedParentheses {
                            pos,
                            reason: "a closing bracket of the other kind",
                        });
                    }
                    if cur.is_empty() {
                        return Err(XcheckError::MalformedParentheses {
                            pos: open,
                            reason: "empty group",
                        });
                    }
                    let n = self.optional_count()?;
                    let group = std::mem::replace(&mut cur, parent);
                    merge_scaled(self.table, &mut cur, group, n)?;
                }
                // A count is read right after its symbol or group, so a digit here starts an item.
                '0'..='9' => return Err(self.mass_number_label(pos)),
                _ => return Err(XcheckError::UnexpectedChar { pos, ch }),
            }
        }
        if let Some(&(_, open, _)) = stack.last() {
            return Err(XcheckError::MalformedParentheses {
                pos: open,
                reason: "a group is never closed",
            });
        }
        Ok(cur)
    }

    fn formula(&mut self) -> Result<BTreeMap<usize, u64>, XcheckError> {
        let mut total: BTreeMap<usize, u64> = BTreeMap::new();
        let mut first = true;
        loop {
            let part_start = self.pos();
            let multiplier = match self.peek() {
                Some((_, c)) if !first && c.is_ascii_digit() => self.count()?,
                _ => 1,
            };
            let body_start = self.pos();
            let part = self.part()?;
            if part.is_empty() {
                return Err(XcheckError::EmptyPart {
                    pos: if multiplier == 1 {
                        part_start
                    } else {
                        body_start
                    },
                });
            }
            merge_scaled(self.table, &mut total, part, multiplier)?;
            match self.peek() {
                None => return Ok(total),
                Some((_, c)) if is_dot(c) => {
                    self.i += 1;
                    first = false;
                }
                Some((pos, ch)) => return Err(XcheckError::UnexpectedChar { pos, ch }),
            }
        }
    }
}

/// Read a formula into an unlabelled count vector. See the module documentation for what is accepted.
pub fn parse_formula(formula: &str) -> Result<Counts, XcheckError> {
    let t = table()?;
    if formula.is_empty() {
        return Err(XcheckError::Empty);
    }
    // Charges and isotope labels are diagnosed first, wherever they stand, so `SO4-2` is a charge and `[13C]O2` an
    // isotope label rather than some later syntax error. A `[` without a digit behind it opens a group (plan §13.2).
    for (pos, ch) in formula.char_indices() {
        if is_charge(ch) {
            return Err(XcheckError::Charge { pos, ch });
        }
    }
    let labelled = formula
        .match_indices('[')
        .map(|(pos, _)| pos)
        .find(|pos| formula[pos + 1..].starts_with(|c: char| c.is_ascii_digit()));
    if let Some(pos) = labelled {
        let rest = &formula[pos..];
        let end = rest.find(']').map_or(rest.len(), |e| e + 1);
        return Err(XcheckError::IsotopeLabel {
            pos,
            label: rest[..end].to_owned(),
        });
    }
    let mut r = Reader {
        text: formula,
        chars: formula.char_indices().collect(),
        i: 0,
        table: t,
    };
    let acc = r.formula()?;
    Ok(Counts::from_indexed(t, acc))
}
