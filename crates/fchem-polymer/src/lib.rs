//! Linear homopolymer identity from an open repeat-unit graph and declared
//! molar-mass moments. No chain length, distribution, or properties are inferred.

#![forbid(unsafe_code)]

mod distribution;
pub use distribution::{MAX_MOLAR_MASS_BINS, MolarMassBin};

use fchem_elements::codec::{Canonical, Encoder, Id, IdKind};
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fchem_molgraph::RepeatUnit;

/// Weighting basis of the source distribution. The definitions of Mn and Mw
/// do not change with this field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistributionBasis {
    Number,
    Weight,
}

impl DistributionBasis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Weight => "weight",
        }
    }
}

/// Source-qualified moments in g/mol, either directly declared or computed
/// exactly from declared discrete bins. A pair of moments alone specifies no law.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MolarMassMoments {
    mn: Rational,
    mw: Rational,
    dispersity: Rational,
    basis: DistributionBasis,
    source: String,
    calibration: String,
    bins: Option<Box<[MolarMassBin]>>,
}

impl MolarMassMoments {
    /// Interpret the two exact numerical inputs as declared molar masses in
    /// g/mol. The caller supplies the units and the meaning of the source
    /// values; `Rational` itself does not carry a physical dimension.
    pub fn new(
        mn_g_mol: Rational,
        mw_g_mol: Rational,
        basis: DistributionBasis,
        source: impl Into<String>,
        calibration: impl Into<String>,
    ) -> Result<Self> {
        if mn_g_mol <= Rational::ZERO || mw_g_mol < mn_g_mol {
            return Err(invalid_mwd(
                "declared moments must satisfy Mw >= Mn > 0 in g/mol",
            ));
        }
        let source = source.into();
        let calibration = calibration.into();
        for label in [&source, &calibration] {
            if label.len() > 512 || label.trim().is_empty() || label.chars().any(char::is_control) {
                return Err(invalid_mwd(
                    "source and calibration declarations must each be 1–512 bytes of nonblank text without controls",
                ));
            }
        }
        Ok(Self {
            mn: mn_g_mol,
            mw: mw_g_mol,
            dispersity: mw_g_mol.checked_div(mn_g_mol)?,
            basis,
            source,
            calibration,
            bins: None,
        })
    }

    pub fn mn_g_mol(&self) -> Rational {
        self.mn
    }
    pub fn mw_g_mol(&self) -> Rational {
        self.mw
    }
    pub fn dispersity(&self) -> Rational {
        self.dispersity
    }
    pub fn basis(&self) -> DistributionBasis {
        self.basis
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn calibration(&self) -> &str {
        &self.calibration
    }
}

fn invalid_mwd(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MwdInvalid,
        reason,
        "Supply number- and weight-average molar masses in g/mol, the source distribution's basis, a source reference and its calibration declaration.",
    )
}

impl Canonical for MolarMassMoments {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        if let Some(bins) = self.bins() {
            return encoder.record("polymer.mwd.discrete-bins.v1", |e| {
                e.text("g/mol")?;
                e.text(self.basis.as_str())?;
                e.text(&self.source)?;
                e.text(&self.calibration)?;
                e.sequence(|rows| {
                    for bin in bins {
                        rows.record("molar-mass-bin.v1", |row| {
                            row.rational(bin.molar_mass_g_mol)?;
                            row.rational(bin.fraction)
                        })?;
                    }
                    Ok(())
                })
            });
        }
        encoder.record("polymer.mwd.declared-moments.v1", |e| {
            e.text("g/mol")?;
            e.rational(self.mn)?;
            e.rational(self.mw)?;
            e.text(self.basis.as_str())?;
            e.text(&self.source)?;
            e.text(&self.calibration)
        })
    }
}

/// Unknown termini or an unassigned pair of terminal fragments. Each given
/// fragment carries one open bond. The pair makes no head/tail assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndGroups {
    Unknown,
    UnassignedPair(RepeatUnit, RepeatUnit),
}

pub enum PolymerSpecKind {}
impl IdKind for PolymerSpecKind {
    const KIND: &'static str = "polymer";
}
pub type PolymerSpecId = Id<PolymerSpecKind>;

/// A single repeat-unit constitution with exactly two anonymous sites.
/// Linkage orientation and tacticity are unassigned throughout this schema.
/// A specification with distribution moments cannot be passed to molecular
/// formula accounting as though it described one definite molecule.
///
/// ```compile_fail
/// use fchem_molgraph::Molecule;
/// use fchem_polymer::PolymerSpec;
/// fn projected_formula(spec: &PolymerSpec) {
///     let _ = Molecule::formula(spec);
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolymerSpec {
    repeat: RepeatUnit,
    ends: EndGroups,
    moments: MolarMassMoments,
}

impl PolymerSpec {
    pub fn linear_homopolymer(
        repeat: RepeatUnit,
        mut end_groups: EndGroups,
        mwd: MolarMassMoments,
    ) -> Result<Self> {
        if repeat.sites().len() != 2 {
            return Err(Refusal::new(
                RefusalCode::SmilesUnsupported,
                "a linear homopolymer repeat requires exactly two attachment sites",
                "Declare a two-port linear repeat or use a specification supporting this architecture.",
            ));
        }
        if let EndGroups::UnassignedPair(a, b) = &mut end_groups {
            if a.sites().len() != 1 || b.sites().len() != 1 {
                return Err(Refusal::new(
                    RefusalCode::SmilesUnsupported,
                    "a declared terminal fragment requires exactly one attachment site",
                    "Provide two one-port terminal fragments or declare the end groups unknown.",
                ));
            }
            if a.id()? > b.id()? {
                std::mem::swap(a, b);
            }
        }
        Ok(Self {
            repeat,
            ends: end_groups,
            moments: mwd,
        })
    }

    pub fn repeat_unit(&self) -> &RepeatUnit {
        &self.repeat
    }
    pub fn end_groups(&self) -> &EndGroups {
        &self.ends
    }
    pub fn moments(&self) -> &MolarMassMoments {
        &self.moments
    }
    pub fn id(&self) -> Result<PolymerSpecId> {
        PolymerSpecId::of(self)
    }
}

impl Canonical for PolymerSpec {
    fn encode(&self, encoder: &mut Encoder) -> Result<()> {
        encoder.record("polymer.linear-homopolymer.v1", |e| {
            e.value(&self.repeat.id()?)?;
            e.text("linkage.orientation-unassigned")?;
            e.text("tacticity.unassigned")?;
            e.record("polymer.end-groups.v1", |e| match &self.ends {
                EndGroups::Unknown => e.text("unknown"),
                EndGroups::UnassignedPair(a, b) => {
                    e.text("unassigned-pair")?;
                    e.value(&a.id()?)?;
                    e.value(&b.id()?)
                }
            })?;
            e.value(&self.moments)
        })
    }
}
