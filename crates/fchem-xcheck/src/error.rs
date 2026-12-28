//! Typed refusals. Every failure of the reader, the data parsers and the exact arithmetic is one of these
//! variants; nothing in this crate panics on input or wraps on overflow.

use std::fmt;

/// A refusal from `fchem-xcheck`. Positions are byte offsets into the formula string.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum XcheckError {
    /// The formula is the empty string.
    Empty,
    /// A charge sign (`+`, `-`, `^`, `⁺`, `⁻` or `−`). Charged species are out of scope.
    Charge { pos: usize, ch: char },
    /// An isotope label: a bracket with a mass number (`[2]H`, `[13C]`), a bare mass number (`13C`), or `D` or `T`.
    IsotopeLabel { pos: usize, label: String },
    /// A symbol that names no element (`Xx`).
    UnknownElement { pos: usize, symbol: String },
    /// A real element that has no CIAAW standard atomic weight (`Tc`, `Pu`, ...).
    NoStandardWeight { pos: usize, symbol: String },
    /// A count or multiplier of zero (`H0`, `(OH)0`, `·0H2O`).
    ZeroCount { pos: usize },
    /// A count or multiplier written with a leading zero (`H02`).
    LeadingZeroCount { pos: usize },
    /// A written count or multiplier above 2^53.
    CountTooLarge { pos: usize },
    /// An element's total count above 2^53 once groups and multipliers are applied.
    TotalCountTooLarge { symbol: String },
    /// Unbalanced parentheses, an empty group `()`, or a hydrate dot inside a group.
    MalformedParentheses { pos: usize, reason: &'static str },
    /// An empty hydrate part: a leading or trailing dot, two dots in a row, or a multiplier with no formula.
    EmptyPart { pos: usize },
    /// Any other character, including whitespace and lowercase letters that do not end a symbol.
    UnexpectedChar { pos: usize, ch: char },
    /// The embedded CIAAW table did not parse or failed a consistency check (1-based line).
    Table { line: usize, reason: String },
    /// The embedded CODATA M_u file did not parse or failed a consistency check (1-based line).
    MolarMassConstant { line: usize, reason: String },
    /// The M_u interval handed to the enclosure is not positive and ordered.
    InvalidMuInterval,
    /// A string is not an exact non-negative decimal (`digits[.digits]`).
    Decimal { text: String },
    /// Exact arithmetic would leave `i128`. The operation is refused, never wrapped.
    Overflow { op: &'static str },
    /// A rational with denominator zero was requested.
    ZeroDenominator,
    /// The rational has no finite decimal expansion (its denominator is not of the form 2^a 5^b).
    NonTerminatingDecimal,
}

impl XcheckError {
    /// A stable short code for logs and test assertions.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Empty => "xcheck/empty",
            Self::Charge { .. } => "xcheck/charge",
            Self::IsotopeLabel { .. } => "xcheck/isotope-label",
            Self::UnknownElement { .. } => "xcheck/unknown-element",
            Self::NoStandardWeight { .. } => "xcheck/no-standard-weight",
            Self::ZeroCount { .. } => "xcheck/zero-count",
            Self::LeadingZeroCount { .. } => "xcheck/leading-zero-count",
            Self::CountTooLarge { .. } => "xcheck/count-too-large",
            Self::TotalCountTooLarge { .. } => "xcheck/total-count-too-large",
            Self::MalformedParentheses { .. } => "xcheck/malformed-parentheses",
            Self::EmptyPart { .. } => "xcheck/empty-part",
            Self::UnexpectedChar { .. } => "xcheck/unexpected-char",
            Self::Table { .. } => "xcheck/table",
            Self::MolarMassConstant { .. } => "xcheck/molar-mass-constant",
            Self::InvalidMuInterval => "xcheck/invalid-mu-interval",
            Self::Decimal { .. } => "xcheck/decimal",
            Self::Overflow { .. } => "xcheck/overflow",
            Self::ZeroDenominator => "xcheck/zero-denominator",
            Self::NonTerminatingDecimal => "xcheck/non-terminating-decimal",
        }
    }
}

impl fmt::Display for XcheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] ", self.code())?;
        match self {
            Self::Empty => f.write_str("empty formula"),
            Self::Charge { pos, ch } => write!(f, "charge sign `{ch}` at byte {pos}"),
            Self::IsotopeLabel { pos, label } => write!(f, "isotope label `{label}` at byte {pos}"),
            Self::UnknownElement { pos, symbol } => {
                write!(f, "unknown element `{symbol}` at byte {pos}")
            }
            Self::NoStandardWeight { pos, symbol } => {
                write!(
                    f,
                    "element `{symbol}` at byte {pos} has no standard atomic weight"
                )
            }
            Self::ZeroCount { pos } => write!(f, "zero count at byte {pos}"),
            Self::LeadingZeroCount { pos } => write!(f, "count with a leading zero at byte {pos}"),
            Self::CountTooLarge { pos } => write!(f, "count above 2^53 at byte {pos}"),
            Self::TotalCountTooLarge { symbol } => {
                write!(f, "total count of `{symbol}` above 2^53")
            }
            Self::MalformedParentheses { pos, reason } => {
                write!(f, "malformed parentheses at byte {pos}: {reason}")
            }
            Self::EmptyPart { pos } => write!(f, "empty hydrate part at byte {pos}"),
            Self::UnexpectedChar { pos, ch } => {
                write!(f, "unexpected character `{ch}` at byte {pos}")
            }
            Self::Table { line, reason } => write!(f, "CIAAW table line {line}: {reason}"),
            Self::MolarMassConstant { line, reason } => {
                write!(f, "CODATA M_u line {line}: {reason}")
            }
            Self::InvalidMuInterval => f.write_str("M_u interval must satisfy 0 < lo <= hi"),
            Self::Decimal { text } => write!(f, "`{text}` is not an exact non-negative decimal"),
            Self::Overflow { op } => write!(f, "i128 overflow in {op}"),
            Self::ZeroDenominator => f.write_str("zero denominator"),
            Self::NonTerminatingDecimal => f.write_str("no finite decimal expansion"),
        }
    }
}

impl std::error::Error for XcheckError {}
