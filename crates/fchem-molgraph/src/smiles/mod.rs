//! OpenSMILES reading and writing (BD-036.08, BD-036.09).
//!
//! The reader accepts the OpenSMILES grammar (opensmiles.org, 2016) with these declared
//! exclusions, each refused `FCHEM-IO-SMILES-SYNTAX` rather than guessed: atom classes
//! (`[CH4:1]`), non-tetrahedral chirality classes (`@AL`, `@SP`, `@TB`, `@OH`), isotope `0`,
//! `%(nnn)` ring numbers, a title after whitespace, and SMARTS-only tokens. Directional
//! marks may appear on either ring label. Contradictory directions refuse
//! `FCHEM-IO-SMILES-STEREO-AMBIG`.
//!
//! Both directions share [`implicit_hydrogens`], so the writer emits an organic-subset atom
//! exactly when the reader will recover the stored hydrogen count from it.

mod canonical;
mod read;
mod write;

pub use canonical::write_canonical_smiles;
pub use read::{parse_smiles, read_smiles};
pub use write::{AromaticForm, SmilesOutput, WriteError, write_smiles};

use crate::graph::BondOrder;

/// Normal valences of the OpenSMILES organic subset, by atomic number.
pub(crate) fn organic_valences(atomic_number: u8) -> Option<&'static [u8]> {
    match atomic_number {
        5 => Some(&[3]),
        6 => Some(&[4]),
        7 => Some(&[3, 5]),
        8 => Some(&[2]),
        15 => Some(&[3, 5]),
        16 => Some(&[2, 4, 6]),
        9 | 17 | 35 | 53 => Some(&[1]),
        _ => None,
    }
}

/// Elements with an aromatic organic-subset symbol (`b c n o p s`).
pub(crate) fn has_lowercase_organic(atomic_number: u8) -> bool {
    matches!(atomic_number, 5 | 6 | 7 | 8 | 15 | 16)
}

/// Elements with any aromatic SMILES symbol (`b c n o p s`, bracket `se as`).
pub(crate) fn has_lowercase_symbol(atomic_number: u8) -> bool {
    has_lowercase_organic(atomic_number) || matches!(atomic_number, 33 | 34)
}

/// Implicit hydrogen count of an organic-subset atom written without brackets.
///
/// Aliphatic symbol, or aromatic symbol with an explicit double, triple or quadruple bond:
/// the smallest normal valence at least the bond-order sum (aromatic bonds count 1), minus
/// that sum; zero when the sum exceeds every normal valence (the valence check then
/// refuses; nothing is repaired). Aromatic symbol otherwise: the normal valence minus one
/// (`b 2, c 3, n 2, o 1, p 2, s 1`) minus the sum, floored at zero.
pub fn implicit_hydrogens(
    atomic_number: u8,
    aromatic_symbol: bool,
    orders: impl IntoIterator<Item = BondOrder>,
) -> u8 {
    let Some(valences) = organic_valences(atomic_number) else {
        return 0;
    };
    let mut sum = 0u32;
    let mut explicit_multiple = false;
    for order in orders {
        sum += order.kekule_valence().unwrap_or(1);
        if matches!(
            order,
            BondOrder::Double | BondOrder::Triple | BondOrder::Quadruple
        ) {
            explicit_multiple = true;
        }
    }
    if aromatic_symbol && !explicit_multiple {
        let target = u32::from(valences[0]) - 1;
        return target.saturating_sub(sum) as u8;
    }
    valences
        .iter()
        .map(|v| u32::from(*v))
        .find(|v| *v >= sum)
        .map_or(0, |v| (v - sum) as u8)
}

/// Side of a neighbour relative to a double-bond end, from a directional mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Up,
    Down,
}

/// `/` or `\` on a single bond written from `first` to `second`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Slash,
    Backslash,
}

/// For a bond written `p` then `q` with `/`, `q` is above `p`. The side of the neighbour
/// `x` of end `a`: if `a` was written first (`a = p`, `x = q`), `/` puts `x` up; if `x` was
/// written first, `/` puts `x` down. `\` is the opposite of each.
pub(crate) fn side_of(direction: Direction, end_written_first: bool) -> Side {
    match (direction, end_written_first) {
        (Direction::Slash, true) | (Direction::Backslash, false) => Side::Up,
        (Direction::Slash, false) | (Direction::Backslash, true) => Side::Down,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aromatic_and_aliphatic_implicit_hydrogens() {
        use BondOrder::*;
        assert_eq!(implicit_hydrogens(6, false, [Single]), 3);
        assert_eq!(implicit_hydrogens(6, true, [Aromatic, Aromatic]), 1);
        assert_eq!(implicit_hydrogens(6, true, [Aromatic, Aromatic, Single]), 0);
        assert_eq!(implicit_hydrogens(7, true, [Aromatic, Aromatic]), 0);
        assert_eq!(implicit_hydrogens(6, true, [Aromatic, Aromatic, Double]), 0);
        assert_eq!(implicit_hydrogens(16, false, [Double, Double]), 0);
        assert_eq!(implicit_hydrogens(16, false, [Double, Single]), 1);
        assert_eq!(implicit_hydrogens(7, false, [Single; 4]), 1);
        assert_eq!(implicit_hydrogens(6, false, [Single; 5]), 0);
    }

    #[test]
    fn mark_sides_follow_the_opensmiles_rule() {
        // F/C=C/F: F written before C1 with '/', so F is down from C1; C2 written before
        // its F with '/', so that F is up: opposite sides, trans.
        assert_eq!(side_of(Direction::Slash, false), Side::Down);
        assert_eq!(side_of(Direction::Slash, true), Side::Up);
        assert_eq!(side_of(Direction::Backslash, true), Side::Down);
    }
}
