//! Which measurements tell possible materials apart (FW-81.04)?
//!
//! A record can list a few alternatives, of which one is the real material. If two of them lead to opposite verdicts, only
//! knowing which one it is settles the question. A set of measurements tells two alternatives apart if no result can come
//! from both. A result may be off by the error of the measurement, and the material by the errors of the record.
//!
//! Two measurements with a shared error can tell more together than each alone: an instrument that reads every
//! temperature 1 K too high still gives the right difference.
//!
//! Melting, freezing and supercooling of one lot are tied: any two readings give the third. That third one is used too,
//! because the uncertain melting point moves both temperatures and drops out of their difference.
//!
//! The errors of the record are taken as independent here, also where they are shared. So a set that is named does tell
//! the alternatives apart, and a pair that is left might still be told apart by a finer argument.

use std::collections::BTreeMap;

use fchem_elements::{Rational, Result};

use super::Verdict;
use crate::handoff::{Freezing, Input, Planned, Property, Resolved};

/// Two alternatives, by their positions.
pub type Pair = [usize; 2];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Apart {
    /// The pairs with opposite verdicts.
    pub opposed: Vec<Pair>,
    /// The smallest sets of measurements, by position, that tell all opposed pairs apart.
    pub by: Vec<Vec<usize>>,
    /// The opposed pairs that all measurements together do not tell apart. If there is one, `by` is empty.
    pub left: Vec<Pair>,
}

/// The value of a property of one lot, and how far it may be off.
fn value(record: &Resolved, planned: &Planned) -> Result<Option<(Rational, Rational)>> {
    let plain = |input: &Input| Some((input.center, input.error));
    let rival = &record.rival;
    let material = if rival.lot.id == planned.lot {
        rival
    } else {
        match &record.reference {
            Some(reference) if reference.lot.id == planned.lot => reference,
            _ => return Ok(None),
        }
    };
    let melting = &material.melting;
    // Freezing and supercooling follow from each other and the melting point.
    let below = |other: &Input| -> Result<Option<(Rational, Rational)>> {
        let gap = melting.center.checked_sub(other.center)?;
        Ok(Some((gap, melting.error.checked_add(other.error)?)))
    };
    match (planned.property, &material.freezing) {
        (Property::Melting, _) => Ok(plain(melting)),
        (Property::Fusion, _) => Ok(plain(&material.fusion)),
        (Property::Freezing, Some(Freezing::Own(own))) => Ok(plain(own)),
        (Property::Supercooling, Some(Freezing::Below(cold))) => Ok(plain(cold)),
        (Property::Freezing, Some(Freezing::Below(other)))
        | (Property::Supercooling, Some(Freezing::Own(other))) => below(other),
        (_, None) => Ok(None),
    }
}

/// What two readings of one lot say about the third of its melting, freezing and supercooling.
fn third(one: &Planned, other: &Planned) -> Result<Option<Planned>> {
    use Property::{Freezing, Melting, Supercooling};
    if one.lot != other.lot {
        return Ok(None);
    }
    let (property, difference) = match (one.property, other.property) {
        (Melting, Freezing) | (Freezing, Melting) => (Supercooling, true),
        (Melting, Supercooling) | (Supercooling, Melting) => (Freezing, true),
        (Freezing, Supercooling) | (Supercooling, Freezing) => (Melting, false),
        _ => return Ok(None),
    };
    let mut own = one.own.checked_add(other.own)?;
    let mut shared = None;
    match (&one.shared, &other.shared) {
        // One scale that is off by the same amount in both readings drops out of their difference.
        (Some(a), Some(b)) if a == b => {
            if !difference {
                shared = Some((a.0.checked_add(b.0)?, a.1.clone()));
            }
        }
        (a, b) => {
            for (half, _) in a.iter().chain(b) {
                own = own.checked_add(*half)?;
            }
        }
    }
    Ok(Some(Planned {
        id: String::new(),
        lot: one.lot.clone(),
        property,
        own,
        shared,
    }))
}

/// Whether some result of all these measurements could come from both materials. `false` is certain.
fn confused(one: &Resolved, other: &Resolved, set: &[&Planned]) -> Result<bool> {
    let mut thirds = Vec::new();
    for (i, a) in set.iter().enumerate() {
        for b in &set[i + 1..] {
            thirds.extend(third(a, b)?);
        }
    }
    // The two shared errors behind one result can differ by up to twice their half-width.
    let whole = (Rational::integer(-2), Rational::integer(2));
    let mut shared: BTreeMap<&str, (Rational, Rational)> = BTreeMap::new();
    for planned in set.iter().copied().chain(&thirds) {
        let (Some(a), Some(b)) = (value(one, planned)?, value(other, planned)?) else {
            continue;
        };
        let gap = a.0.checked_sub(b.0)?;
        let own = planned.own.checked_mul(Rational::integer(2))?;
        let slack = own.checked_add(a.1)?.checked_add(b.1)?;
        let least = slack.checked_neg()?.checked_sub(gap)?;
        let most = slack.checked_sub(gap)?;
        match &planned.shared {
            Some((half, name)) if !half.is_zero() => {
                let range = shared.entry(name).or_insert(whole);
                range.0 = range.0.max(least.checked_div(*half)?);
                range.1 = range.1.min(most.checked_div(*half)?);
                if range.0 > range.1 {
                    return Ok(false);
                }
            }
            _ if least > Rational::ZERO || most < Rational::ZERO => return Ok(false),
            _ => {}
        }
    }
    Ok(true)
}

/// What the measurements `planned` can do about alternatives with these verdicts.
pub fn apart(materials: &[(Resolved, Verdict)], planned: &[Planned]) -> Result<Apart> {
    let mut opposed = Vec::new();
    for (i, (_, one)) in materials.iter().enumerate() {
        for (j, (_, other)) in materials.iter().enumerate().skip(i + 1) {
            if matches!(
                (one, other),
                (Verdict::Satisfied, Verdict::Violated) | (Verdict::Violated, Verdict::Satisfied)
            ) {
                opposed.push([i, j]);
            }
        }
    }
    let left = |set: &[usize]| -> Result<Vec<Pair>> {
        let set: Vec<&Planned> = set.iter().map(|i| &planned[*i]).collect();
        let mut left = Vec::new();
        for [i, j] in &opposed {
            if confused(&materials[*i].0, &materials[*j].0, &set)? {
                left.push([*i, *j]);
            }
        }
        Ok(left)
    };
    let every: Vec<usize> = (0..planned.len()).collect();
    let rest = left(&every)?;
    let mut by = Vec::new();
    if rest.is_empty() && !opposed.is_empty() {
        // `Record::read` allows eight measurements, so there are at most 255 sets.
        for size in 1..=planned.len() {
            for bits in 1_u32..1 << planned.len() {
                let set: Vec<usize> = every
                    .iter()
                    .copied()
                    .filter(|i| bits >> i & 1 == 1)
                    .collect();
                if set.len() == size && left(&set)?.is_empty() {
                    by.push(set);
                }
            }
            if !by.is_empty() {
                break;
            }
        }
    }
    Ok(Apart {
        opposed,
        by,
        left: rest,
    })
}
