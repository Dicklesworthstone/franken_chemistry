//! Conditional rendering of K-VER values and G-ID-92's checks (BD-551.04, BD-551.05; plan §7.1, §13.1, §13.5).
//!
//! A K-VER value is exact only given what it is conditional on: the table version, the applicability predicate and
//! the input claims, which keep their own kind, source and uncertainty (§7.1; D12). [`render`] is this crate's only
//! rendering of an admitted value, and it always carries that clause ([`conditional_clause`]). `AdmissionRecord`,
//! `Admission` and `Proposition` implement no `Display`, so no unconditioned rendering exists:
//!
//! ```compile_fail,E0277
//! fn show(record: &fchem_admit::AdmissionRecord) -> String {
//!     format!("{record}")
//! }
//! ```
//!
//! G-ID-92 (§13.5, §50.1) has three arms, each a check here that a planted defect must fail and an honest control must
//! pass:
//! - isotope convention ([`check_isotope_convention`]): a lot declared outside the predicate without isotope data must
//!   be refused `FCHEM-ID-ISOTOPE-CONVENTION`, never given a standard molar mass;
//! - distinct claims ([`check_distinct_claims`]): an isotope-labelled formula's claim must differ from the ordinary
//!   one, each naming the table version and predicate;
//! - no batch value ([`check_no_batch_value`]): no M0 rendering surface (receipt, JSON-lines event, journey output)
//!   labels a K-VER value as an experimentally verified batch value, and every rendering of a `Verified` value carries
//!   the conditional clause (the bead's [U] default label pattern). The `fchem.passport.v1` arm is BD-100's (M1).
//!
//! What a pass does NOT prove: that a rendering surface not handed to these checks is clean (each surface's owner runs
//! them on its output), or anything about a batch: the checks police labels, not purity, identity or composition.

use super::AdmissionRecord;
use crate::enclosure::{Proposition, Recomputed, TableVersion};
use crate::refusal::{Refusal, RefusalCode};
use crate::verifier::colour_variant;
use fchem_elements::isotope::{AtomKey, IsotopicDeclaration, LabelledCounts, check_predicate};
use fs_evidence::Color;

/// The clause every rendering of a `Verified` value carries, in this order: `conditional on table <id@digest>;
/// predicate <text>[ [<kind> per <source>]][; nuclide table <id@digest>]; inputs [<name> (<kind>, <source>) = <value>;
/// ...]`.
pub fn conditional_clause(proposition: &Proposition) -> String {
    let table = proposition
        .table
        .as_ref()
        .map_or_else(|| "none".to_owned(), TableVersion::display);
    let mut clause = format!(
        "conditional on table {table}; predicate {}",
        proposition.predicate
    );
    if let Some(predicate) = &proposition.applicability {
        clause.push_str(&format!(
            " [{} per {}]",
            predicate.kind.as_str(),
            predicate.provenance.source_id
        ));
    }
    if let Some(nuclides) = &proposition.nuclide_table {
        clause.push_str(&format!("; nuclide table {}", nuclides.display()));
    }
    let inputs: Vec<String> = proposition
        .inputs
        .iter()
        .map(|i| format!("{} ({}, {}) = {}", i.name, i.kind, i.source, i.value))
        .collect();
    clause.push_str(&format!("; inputs [{}]", inputs.join("; ")));
    clause
}

/// The sentence every rendering ends with: what the value does not cover.
pub const SCOPE_NOTE: &str = "it covers the arithmetic over these inputs only, not a lot's purity, identity or isotopic composition";

/// Render an admitted K-VER value: its colour and interval, family and definition, the conditional clause and the
/// scope note. The only rendering this crate offers (G-ID-92).
pub fn render(record: &AdmissionRecord) -> String {
    let p = record.proposition();
    let interval = match record.colour() {
        Color::Verified { lo, hi } => format!("[{lo:e}, {hi:e}]"),
        other => format!("({})", colour_variant(other)),
    };
    format!(
        "{} {interval} for {} {}, {}; {SCOPE_NOTE}",
        colour_variant(record.colour()),
        p.family.as_str(),
        p.definition.display(),
        conditional_clause(p)
    )
}

/// One M0 rendering surface of a K-VER value (§56.3 BD-551 row).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    /// A receipt rendering ([`render`]).
    Receipt,
    /// One §56.0 JSON-lines event.
    JsonLine,
    /// A journey stage's produced text.
    JourneyOutput,
}

impl Surface {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Receipt => "receipt",
            Self::JsonLine => "json-line",
            Self::JourneyOutput => "journey-output",
        }
    }
}

/// Labels that present a value as a measured or experimentally verified property of a batch (case-insensitive).
pub const BATCH_LABELS: [&str; 6] = [
    "verified batch",
    "experimentally verified",
    "batch-verified",
    "verified lot",
    "lot-verified",
    "measured batch value",
];

/// What G-ID-92 found wrong with a rendering, or with a claim pair or a lot's outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum G92Finding {
    /// The rendering labels a value as a verified batch value.
    BatchLabel {
        surface: Surface,
        label: &'static str,
    },
    /// A rendering of a `Verified` value without part of the conditional clause.
    Unconditioned {
        surface: Surface,
        missing: &'static str,
    },
    /// Ordinary and isotope-labelled claims that are not distinct, or lack table version or predicate.
    SharedClaim(String),
    /// A lot declared outside the predicate without isotope data was given a molar mass (or the outcome differs from
    /// what the predicate decides).
    ConventionMissed(String),
}

impl std::fmt::Display for G92Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BatchLabel { surface, label } => {
                write!(f, "G-ID-92 {}: labelled {label:?}", surface.as_str())
            }
            Self::Unconditioned { surface, missing } => write!(
                f,
                "G-ID-92 {}: a Verified value rendered without its {missing}",
                surface.as_str()
            ),
            Self::SharedClaim(why) => write!(f, "G-ID-92 distinct-claims: {why}"),
            Self::ConventionMissed(why) => write!(f, "G-ID-92 isotope-convention: {why}"),
        }
    }
}

/// Whether `text` holds `Verified` as a word (not `Unverified`, not `verified`).
fn names_verified(text: &str) -> bool {
    text.match_indices("Verified").any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + "Verified".len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// Whether a JSON line has `"key"` followed (after optional spaces and a colon) by a value starting with `start`.
fn json_value_starts(line: &str, key: &str, start: &str) -> bool {
    let quoted = format!("\"{key}\"");
    line.match_indices(&quoted).any(|(at, _)| {
        line[at + quoted.len()..]
            .trim_start()
            .strip_prefix(':')
            .is_some_and(|rest| rest.trim_start().starts_with(start))
    })
}

/// G-ID-92's no-batch-value arm over one rendering: a batch label anywhere fails; a rendering of a `Verified` value
/// must carry the conditional clause (text surfaces: `conditional on table `, `; predicate `, `; inputs [`; a JSON
/// line with colour `Verified`: string `table` and `predicate` fields and an `input_claims` array).
pub fn check_no_batch_value(surface: Surface, rendering: &str) -> Result<(), G92Finding> {
    let lower = rendering.to_lowercase();
    if let Some(label) = BATCH_LABELS.iter().copied().find(|l| lower.contains(l)) {
        return Err(G92Finding::BatchLabel { surface, label });
    }
    match surface {
        Surface::Receipt | Surface::JourneyOutput => {
            if names_verified(rendering) {
                for (marker, missing) in [
                    ("conditional on table ", "table version"),
                    ("; predicate ", "applicability predicate"),
                    ("; inputs [", "input claims"),
                ] {
                    if !rendering.contains(marker) {
                        return Err(G92Finding::Unconditioned { surface, missing });
                    }
                }
            }
        }
        Surface::JsonLine => {
            if json_value_starts(rendering, "colour", "\"Verified\"") {
                for (key, start, missing) in [
                    ("table", "\"", "table version"),
                    ("predicate", "\"", "applicability predicate"),
                    ("input_claims", "[", "input claims"),
                ] {
                    if !json_value_starts(rendering, key, start) {
                        return Err(G92Finding::Unconditioned { surface, missing });
                    }
                }
            }
        }
    }
    Ok(())
}

/// G-ID-92's distinct-claims arm: the ordinary and the isotope-labelled recomputation of one formula must be distinct
/// claims (different definitions and enclosures, only the labelled one conditional on a nuclide table), each naming the
/// atomic-weight table version and the predicate.
pub fn check_distinct_claims(
    ordinary: &Recomputed,
    labelled: &Recomputed,
) -> Result<(), G92Finding> {
    for (which, r) in [("ordinary", ordinary), ("labelled", labelled)] {
        let p = &r.proposition;
        if p.table.is_none() || p.applicability.is_none() || p.predicate.is_empty() {
            return Err(G92Finding::SharedClaim(format!(
                "the {which} claim does not name its table version and predicate"
            )));
        }
    }
    if ordinary.proposition.definition == labelled.proposition.definition {
        return Err(G92Finding::SharedClaim(
            "one definition for both formulas".to_owned(),
        ));
    }
    if ordinary.exact == labelled.exact {
        return Err(G92Finding::SharedClaim(format!(
            "both claims state {}",
            ordinary.exact
        )));
    }
    if ordinary.proposition.nuclide_table.is_some() || labelled.proposition.nuclide_table.is_none()
    {
        return Err(G92Finding::SharedClaim(
            "the labelled claim is not conditional on the nuclide-mass table (or the ordinary one is)".to_owned(),
        ));
    }
    Ok(())
}

/// G-ID-92's isotope-convention arm: given the lot's declaration and formula, the outcome must be what the predicate
/// decides (`fchem_elements::isotope::check_predicate`, re-derived here from the declaration and formula, not from the
/// outcome): a refusal `FCHEM-ID-ISOTOPE-CONVENTION` where it refuses; otherwise a claim, isotope-specific exactly when
/// the formula is labelled.
pub fn check_isotope_convention(
    declared: &IsotopicDeclaration,
    formula: &str,
    outcome: Result<&Recomputed, &Refusal>,
) -> Result<(), G92Finding> {
    let parsed = fchem_formula::Formula::parse(formula).map_err(|e| {
        G92Finding::ConventionMissed(format!("the lot's formula does not parse: {e}"))
    })?;
    let counts: LabelledCounts = parsed
        .atoms()
        .iter()
        .map(|(a, n)| {
            (
                AtomKey {
                    element: a.element,
                    mass_number: a.isotope,
                },
                *n,
            )
        })
        .collect();
    let convention = RefusalCode::Input(fchem_elements::RefusalCode::IsotopeConvention);
    match (check_predicate(&counts, declared), outcome) {
        (Err(_), Err(refusal)) if refusal.code == convention => Ok(()),
        (Err(why), Ok(r)) => Err(G92Finding::ConventionMissed(format!(
            "lot {} {formula} was given {} ({}) although {}",
            declared.label(),
            r.exact,
            r.proposition.predicate,
            why.reason
        ))),
        (Err(_), Err(refusal)) => Err(G92Finding::ConventionMissed(format!(
            "lot {} {formula} refused {} instead of {}",
            declared.label(),
            refusal.code,
            convention
        ))),
        (Ok(kind), Ok(r)) => {
            let specific = r.proposition.nuclide_table.is_some();
            let want = kind == fchem_elements::isotope::BasisKind::IsotopeSpecific;
            if specific == want {
                Ok(())
            } else {
                Err(G92Finding::ConventionMissed(format!(
                    "lot {} {formula}: the claim is {} but the predicate decides {kind:?}",
                    declared.label(),
                    if specific {
                        "isotope-specific"
                    } else {
                        "standard"
                    }
                )))
            }
        }
        (Ok(kind), Err(refusal)) => Err(G92Finding::ConventionMissed(format!(
            "lot {} {formula}: refused {} where the predicate admits {kind:?}",
            declared.label(),
            refusal.code
        ))),
    }
}
