//! The BigSMILES subset (plan §13.4; D-009; BD-038.05), after the BigSMILES line-notation specification v1.1
//! (olsenlabmit.github.io/BigSMILES/docs/line_notation.html, 2019-11-11).
//!
//! Accepted: one stochastic object `{` terminal unit(`,` unit)* (`;` end(`,` end)*)? terminal `}`, optionally with
//! an explicit SMILES end fragment before `{` and after `}`. Terminals are positional and always present: `[]`,
//! `[$]`, `[<]` or `[>]`. Inside units and end groups a descriptor is exactly `[$]`, `[<]` or `[>]`, bonded by one
//! single bond to an atom; the rest of each unit is OpenSMILES read by `fchem-molgraph`. A repeat unit has at least
//! two descriptors, an end group exactly one (§13.4; spec §"stochastic object"). `$` pairs with `$` and `<` with `>`:
//! a descriptor (in a unit, end group or terminal) whose partner no repeat unit offers is a mismatched descriptor.
//!
//! Refused `FCHEM-IO-BIGSMILES-DESC`: indexed (`[$1]`), ladder and empty in-unit descriptors, placeholders (`[#A]`),
//! nested or sequenced stochastic objects, the abbreviated form without descriptors, missing terminals, wrong
//! descriptor counts or bonds, and mismatched descriptors. Terminals are positional in v1.1, so `{[$]CC[$]}` reads as
//! two terminals around a descriptor-free unit and refuses; the subset's form is `{[][$]CC[$][]}`. §29.6 has no other
//! BigSMILES code, so structural errors of the notation use this one [U]. A SMILES error inside a unit keeps
//! molgraph's `FCHEM-IO-SMILES-*` code. Arbitrary input never panics.
//!
//! The string names the graph only. MWD, architecture, 3-D, index and history come from `PolymerSpec` fields, never
//! from the string (§13.4; B7 §0.2): [`BigSmiles::into_spec`] takes them as arguments.

use crate::architecture::Architecture;
use crate::mwd::Mwd;
use crate::refusal::{Refusal, SpecError};
use crate::spec::{EndGroup, EndGroups, PolymerSpec, RepeatUnit, SiteType};
use fchem_molgraph::{BondOrder, Molecule, parse_smiles};
use std::collections::{BTreeMap, BTreeSet};

/// A terminal bonding descriptor of a stochastic object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Terminal {
    /// `[]`: the object's end is not bonded to anything outside it.
    Empty,
    Site(SiteType),
}

/// A parsed stochastic object: the graph content only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigSmiles {
    left: Terminal,
    right: Terminal,
    repeat_units: Vec<RepeatUnit>,
    end_groups: Vec<EndGroup>,
}

impl BigSmiles {
    pub fn left(&self) -> Terminal {
        self.left
    }

    pub fn right(&self) -> Terminal {
        self.right
    }

    pub fn repeat_units(&self) -> &[RepeatUnit] {
        &self.repeat_units
    }

    /// The end groups: the `;` list and the explicit outer fragments, as a set (first occurrence kept).
    pub fn end_groups(&self) -> &[EndGroup] {
        &self.end_groups
    }

    /// A `PolymerSpec` from the parsed graph content and the architecture and MWD fields (never from the string).
    /// No end group in the string gives [`EndGroups::Unstated`].
    pub fn into_spec(self, architecture: Architecture, mwd: Mwd) -> Result<PolymerSpec, SpecError> {
        let end_groups = if self.end_groups.is_empty() {
            EndGroups::Unstated
        } else {
            EndGroups::Stated(self.end_groups)
        };
        PolymerSpec::new(self.repeat_units, architecture, end_groups, mwd)
    }
}

fn descriptor(inner: &str, place: &str) -> Result<Option<SiteType>, Refusal> {
    match inner {
        "$" => Ok(Some(SiteType::Dollar)),
        "<" => Ok(Some(SiteType::Lt)),
        ">" => Ok(Some(SiteType::Gt)),
        "" => Ok(None),
        _ if inner.starts_with(['$', '<', '>']) => Err(Refusal::desc(format!(
            "descriptor [{inner}] in the {place} is outside the M0 subset (only [$], [<], [>]; no index or ladder)"
        ))),
        _ => Err(Refusal::desc(format!(
            "the {place} must be a bonding descriptor, found bracket atom [{inner}]"
        ))),
    }
}

fn terminal(token: &str, place: &str) -> Result<Terminal, Refusal> {
    let inner = &token[1..token.len() - 1];
    Ok(descriptor(inner, place)?.map_or(Terminal::Empty, Terminal::Site))
}

/// Where an outer fragment's own `*` goes: after it (left of the object) or before it (right of the object).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outer {
    Left,
    Right,
}

/// Read one unit, end group or outer fragment into a perceived molecule with its typed sites.
fn fragment(
    text: &str,
    role: &str,
    outer: Option<(Outer, SiteType)>,
) -> Result<(Molecule, BTreeMap<usize, SiteType>), Refusal> {
    let bytes = text.as_bytes();
    let mut smiles = String::with_capacity(text.len() + 1);
    let mut types = Vec::new();
    if let Some((Outer::Right, site_type)) = outer {
        smiles.push('*');
        types.push(site_type);
    }
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'*' => {
                return Err(Refusal::desc(format!(
                    "the {role} {text:?} holds a bare *; BigSMILES attachment points are [$], [<] or [>]"
                )));
            }
            b'[' => {
                let Some(len) = text[i..].find(']') else {
                    smiles.push_str(&text[i..]);
                    break;
                };
                let inner = &text[i + 1..i + len];
                if inner.starts_with('*') {
                    return Err(Refusal::desc(format!(
                        "the {role} {text:?} holds [{inner}]; BigSMILES attachment points are [$], [<] or [>]"
                    )));
                }
                if inner.starts_with('#') {
                    return Err(Refusal::desc(format!(
                        "the placeholder [{inner}] in the {role} {text:?} is outside the M0 subset"
                    )));
                }
                if inner.is_empty() || inner.starts_with(['$', '<', '>']) {
                    if outer.is_some() {
                        return Err(Refusal::desc(format!(
                            "the outer end fragment {text:?} holds a descriptor; its bond is the terminal descriptor"
                        )));
                    }
                    match descriptor(inner, role)? {
                        Some(site_type) => {
                            smiles.push('*');
                            types.push(site_type);
                        }
                        None => {
                            return Err(Refusal::desc(format!(
                                "the empty descriptor [] in the {role} {text:?} is allowed only as a terminal"
                            )));
                        }
                    }
                } else {
                    smiles.push_str(&text[i..=i + len]);
                }
                i += len + 1;
            }
            byte => {
                smiles.push(char::from(byte));
                i += 1;
            }
        }
    }
    if let Some((Outer::Left, site_type)) = outer {
        smiles.push('*');
        types.push(site_type);
    }
    let context = format!("{role} {text:?}");
    let graph = parse_smiles(&smiles).map_err(|r| Refusal::graph(r, &context))?;
    // The reader numbers vertices in text order and perception drops only plain hydrogens, keeping order, so the
    // k-th site is the k-th descriptor.
    let molecule = Molecule::perceive(graph).map_err(|r| Refusal::graph(r, &context))?;
    let graph = molecule.graph();
    let sites = graph.attachment_sites();
    if sites.len() != types.len() {
        return Err(Refusal::desc(format!(
            "the {role} {text:?} reads {} sites for {} descriptors",
            sites.len(),
            types.len()
        )));
    }
    for &site in &sites {
        let neighbors = graph.neighbors(site);
        let ok = neighbors.len() == 1
            && graph.vertex(neighbors[0].0).is_some_and(|v| !v.is_site())
            && graph.bonds()[neighbors[0].1].order == BondOrder::Single;
        if !ok {
            return Err(Refusal::desc(format!(
                "a descriptor in the {role} {text:?} is not bonded by one single bond to one atom"
            )));
        }
    }
    Ok((molecule, sites.into_iter().zip(types).collect()))
}

fn spec_refusal(error: SpecError) -> Refusal {
    match error {
        SpecError::Refused(refusal) => refusal,
        other => Refusal::desc(other.to_string()),
    }
}

/// Parse the BigSMILES subset. Every failure is a typed refusal; no input panics.
pub fn parse_bigsmiles(text: &str) -> Result<BigSmiles, Refusal> {
    if !text.is_ascii() {
        return Err(Refusal::desc(
            "BigSMILES is ASCII; the string holds a non-ASCII byte",
        ));
    }
    let opens: Vec<usize> = text.match_indices('{').map(|(i, _)| i).collect();
    let closes: Vec<usize> = text.match_indices('}').map(|(i, _)| i).collect();
    let (open, close) = match (opens.as_slice(), closes.as_slice()) {
        ([], []) => {
            return Err(Refusal::desc(
                "no stochastic object {…}: plain SMILES is not a polymer string",
            ));
        }
        ([open], [close]) if open < close => (*open, *close),
        ([_], [_]) => return Err(Refusal::desc("'}' comes before '{'")),
        _ if opens.len() != closes.len() => return Err(Refusal::desc("unbalanced braces")),
        _ => {
            return Err(Refusal::desc(
                "more than one stochastic object (nested or sequenced objects are outside the M0 subset)",
            ));
        }
    };
    let (prefix, body, suffix) = (&text[..open], &text[open + 1..close], &text[close + 1..]);
    if !body.starts_with('[') {
        return Err(Refusal::desc(
            "the left terminal descriptor is missing (write [] for an uncapped end)",
        ));
    }
    let left_end = body
        .find(']')
        .ok_or_else(|| Refusal::desc("the left terminal descriptor is unterminated"))?;
    let left = terminal(&body[..=left_end], "left terminal")?;
    let rest = &body[left_end + 1..];
    let right_start = match rest.rfind('[') {
        Some(start) if rest.ends_with(']') => start,
        _ => {
            return Err(Refusal::desc(
                "the right terminal descriptor is missing (write [] for an uncapped end)",
            ));
        }
    };
    let right = terminal(&rest[right_start..], "right terminal")?;
    let middle = &rest[..right_start];

    let mut parts = middle.split(';');
    let units_text = parts.next().unwrap_or("");
    let ends_text = parts.next();
    if parts.next().is_some() {
        return Err(Refusal::desc("more than one ';' in the stochastic object"));
    }
    let mut repeat_units = Vec::new();
    let mut unit_types = BTreeSet::new();
    for unit in units_text.split(',') {
        if unit.is_empty() {
            return Err(Refusal::desc(
                "an empty repeat unit (a stray ',' or no unit at all)",
            ));
        }
        let (molecule, sites) = fragment(unit, "repeat unit", None)?;
        if sites.len() < 2 {
            return Err(Refusal::desc(format!(
                "repeat unit {unit:?} has {} bonding descriptor(s); a repeat unit needs at least two. The first and \
                 last bracket groups inside {{…}} are the terminals, so write them explicitly (for example \
                 {{[][$]CC[$][]}}, not {{[$]CC[$]}}); the abbreviated form without descriptors is outside the M0 \
                 subset",
                sites.len()
            )));
        }
        unit_types.extend(sites.values().copied());
        repeat_units.push(RepeatUnit::new(molecule, sites).map_err(spec_refusal)?);
    }

    let mut ends: Vec<(String, Molecule, BTreeMap<usize, SiteType>)> = Vec::new();
    if let Some(ends_text) = ends_text {
        for end in ends_text.split(',') {
            if end.is_empty() {
                return Err(Refusal::desc("an empty end group after ';' or ','"));
            }
            let (molecule, sites) = fragment(end, "end group", None)?;
            if sites.len() != 1 {
                return Err(Refusal::desc(format!(
                    "end group {end:?} has {} bonding descriptors; an end group has exactly one",
                    sites.len()
                )));
            }
            ends.push((format!("end group {end:?}"), molecule, sites));
        }
    }
    for (outer_text, place, side, term) in [
        (prefix, "left", Outer::Left, left),
        (suffix, "right", Outer::Right, right),
    ] {
        if outer_text.is_empty() {
            continue;
        }
        let Terminal::Site(site_type) = term else {
            return Err(Refusal::desc(format!(
                "the {place} end fragment {outer_text:?} is bonded through the empty terminal []; name its descriptor"
            )));
        };
        let (molecule, sites) = fragment(
            outer_text,
            &format!("{place} end fragment"),
            Some((side, site_type)),
        )?;
        ends.push((
            format!("{place} end fragment {outer_text:?}"),
            molecule,
            sites,
        ));
    }

    let partner_missing = |site_type: SiteType| !unit_types.contains(&site_type.partner());
    for unit in &repeat_units {
        if let Some(t) = unit.sites().values().copied().find(|t| partner_missing(*t)) {
            return Err(Refusal::desc(format!(
                "mismatched descriptor: a repeat unit carries {t} but no repeat unit carries {}",
                t.partner()
            )));
        }
    }
    for (place, term) in [("left terminal", left), ("right terminal", right)] {
        if let Terminal::Site(t) = term
            && partner_missing(t)
        {
            return Err(Refusal::desc(format!(
                "mismatched descriptor: the {place} {t} has no {} among the repeat units",
                t.partner()
            )));
        }
    }
    let mut end_groups: Vec<EndGroup> = Vec::new();
    for (place, molecule, sites) in ends {
        if let Some(t) = sites.values().copied().find(|t| partner_missing(*t)) {
            return Err(Refusal::desc(format!(
                "mismatched descriptor: the {place} carries {t} but no repeat unit carries {}",
                t.partner()
            )));
        }
        let group = EndGroup::new(molecule, sites).map_err(spec_refusal)?;
        if !end_groups.iter().any(|g| g.key() == group.key()) {
            end_groups.push(group);
        }
    }
    Ok(BigSmiles {
        left,
        right,
        repeat_units,
        end_groups,
    })
}
