//! `PolymerSpecId` (kind `polymer`; plan §30.1, §30.2; BD-038.03).
//!
//! The id is `Id<polymer>` over [`PolymerSpecContent`], the §30.2 hashed content: the typed repeat-unit keys, the
//! architecture, the MWD artefact with its basis, the end groups and declared microstructure. Repeat units and end
//! groups are sets (sorted by
//! key), so listing order does not matter; the typed keys are canonical `MoleculeId`s, so atom order does not matter.
//! BigSMILES pairs `<` only with `>`, so swapping every `<` and `>` in a spec names the same polymer; the id is taken
//! over whichever of the two typings encodes to the smaller bytes. Equal composition and equal Mn/Mw never collapse
//! two specs that differ in a hashed field. Identity carries no colour (§13.5).

use crate::architecture::{Architecture, FunctionalityDistribution, StarArms};
use crate::microstructure::Microstructure;
use crate::mwd::{
    CalibrationBasis, Dispersity, GpcTrace, MolarMass, Moments, Mwd, MwdBasis, MwdForm,
    ParametricFamily, Value,
};
use crate::spec::{EndGroups, RepeatUnit};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use fchem_elements::{Rational, RationalInterval};
use std::collections::BTreeMap;

/// Identity kind `polymer` (§30.2).
#[derive(Debug)]
pub enum PolymerKind {}

impl IdKind for PolymerKind {
    const KIND: &'static str = "polymer";
}

/// The content identity of a [`crate::PolymerSpec`]: all 32 bytes, display `fchem:polymer:<hex64>`.
pub type PolymerSpecId = Id<PolymerKind>;

/// 32 raw bytes as one field; a shorter payload refuses on decode (INV-ID-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Bytes32(pub(crate) [u8; 32]);

impl Field for Bytes32 {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.raw::<32>()?))
    }
}

/// The §30.2 hashed content of a polymer spec, in its canonical (sorted, conjugation-minimal) form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolymerSpecContent {
    repeat_units: Vec<[u8; 32]>,
    architecture: Architecture,
    end_groups: Option<Vec<[u8; 32]>>,
    mwd: Mwd,
    microstructure: Microstructure,
}

impl PolymerSpecContent {
    /// Sorted typed repeat-unit keys.
    pub fn repeat_units(&self) -> &[[u8; 32]] {
        &self.repeat_units
    }

    pub fn architecture(&self) -> &Architecture {
        &self.architecture
    }

    /// Sorted typed end-group keys, or `None` when unstated.
    pub fn end_groups(&self) -> Option<&[[u8; 32]]> {
        self.end_groups.as_deref()
    }

    pub fn mwd(&self) -> &Mwd {
        &self.mwd
    }

    pub fn microstructure(&self) -> &Microstructure {
        &self.microstructure
    }

    pub fn id(&self) -> PolymerSpecId {
        Id::of(self)
    }
}

/// The canonical content: units and end groups as sorted typed keys, under whichever of the stated and the
/// `<`/`>`-swapped typing encodes to the smaller bytes.
pub(crate) fn canonical_content(
    units: &[RepeatUnit],
    architecture: &Architecture,
    end_groups: &EndGroups,
    mwd: &Mwd,
    microstructure: &Microstructure,
) -> PolymerSpecContent {
    let content = |typing: usize| {
        let mut repeat_units: Vec<[u8; 32]> = units.iter().map(|u| u.keys()[typing]).collect();
        repeat_units.sort_unstable();
        let end_groups = match end_groups {
            EndGroups::Unstated => None,
            EndGroups::Stated(groups) => {
                let mut keys: Vec<[u8; 32]> = groups.iter().map(|g| g.keys()[typing]).collect();
                keys.sort_unstable();
                Some(keys)
            }
        };
        PolymerSpecContent {
            repeat_units,
            architecture: architecture.clone(),
            end_groups,
            mwd: mwd.clone(),
            microstructure: microstructure.clone(),
        }
    };
    let (stated, conjugate) = (content(0), content(1));
    if codec::encode(&conjugate) < codec::encode(&stated) {
        conjugate
    } else {
        stated
    }
}

fn encode_value(encoder: &mut Encoder, value: Value) {
    match value {
        Value::Exact(v) => {
            encoder.field(&1u8);
            encoder.field(&v);
        }
        Value::Interval(i) => {
            encoder.field(&2u8);
            encoder.field(&i.lo());
            encoder.field(&i.hi());
        }
    }
}

fn decode_value(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Value> {
    match decoder.field::<u8>()? {
        1 => Ok(Value::Exact(decoder.field()?)),
        2 => {
            let lo: Rational = decoder.field()?;
            let hi: Rational = decoder.field()?;
            if lo == hi {
                return Err(codec::malformed(
                    "a point interval is encoded as an exact value",
                ));
            }
            Ok(Value::Interval(RationalInterval::new(lo, hi)?))
        }
        tag => Err(codec::malformed(&format!(
            "value tag {tag} is neither 1 nor 2"
        ))),
    }
}

/// The unit of every molar mass in the encoding (§30.1: no implicit unit).
const MOLAR_MASS_UNIT: &str = "g/mol";

impl Canonical for PolymerSpecContent {
    type Kind = PolymerKind;
    const VERSION: u32 = 2;

    fn schema_version(&self) -> u32 {
        if self.microstructure.is_unknown() {
            1
        } else {
            2
        }
    }

    fn encode_fields(&self, encoder: &mut Encoder) {
        let units: Vec<Bytes32> = self.repeat_units.iter().copied().map(Bytes32).collect();
        encoder.field(&units);
        encoder.field(&self.architecture.tag());
        match &self.architecture {
            Architecture::Linear | Architecture::Branched => {}
            Architecture::Star(arms) => encoder.field(&arms.get()),
            Architecture::NetworkPrecursor(distribution) => encoder.field(distribution.fractions()),
        }
        let ends: Option<Vec<Bytes32>> = self
            .end_groups
            .as_ref()
            .map(|keys| keys.iter().copied().map(Bytes32).collect());
        encoder.field(&ends);
        encoder.str_field(MOLAR_MASS_UNIT);
        encoder.field(&self.mwd.basis().tag());
        match self.mwd.form() {
            MwdForm::Parametric { family, moments } => {
                encoder.field(&1u8);
                encoder.field(&family.tag());
                match *moments {
                    Moments::MnMw { mn, mw } => {
                        encoder.field(&1u8);
                        encode_value(encoder, mn.value());
                        encode_value(encoder, mw.value());
                    }
                    Moments::MnDispersity { mn, dispersity } => {
                        encoder.field(&2u8);
                        encode_value(encoder, mn.value());
                        encode_value(encoder, dispersity.value());
                    }
                }
            }
            MwdForm::Tabulated { trace, calibration } => {
                encoder.field(&2u8);
                encoder.field(&calibration.tag());
                encoder.str_field(calibration.text());
                encoder.field(&trace.masses().to_vec());
                encoder.field(&trace.amounts().to_vec());
            }
        }
        if !self.microstructure.is_unknown() {
            self.microstructure.encode_fields(encoder);
        }
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Self::decode_version(Self::VERSION, decoder)
    }

    fn decode_version(version: u32, decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        if version != 1 && version != 2 {
            return Err(codec::malformed(&format!(
                "polymer schema version {version} is unsupported"
            )));
        }
        let refused = |reason: String| codec::malformed(&reason);
        let sorted = |keys: &[[u8; 32]]| keys.windows(2).all(|w| w[0] < w[1]);
        let units: Vec<Bytes32> = decoder.field()?;
        let repeat_units: Vec<[u8; 32]> = units.into_iter().map(|b| b.0).collect();
        if repeat_units.is_empty() || !sorted(&repeat_units) {
            return Err(refused(
                "repeat-unit keys are empty or not strictly ascending".to_owned(),
            ));
        }
        let architecture = match decoder.field::<u8>()? {
            1 => Architecture::Linear,
            2 => Architecture::Branched,
            3 => Architecture::Star(
                StarArms::new(decoder.field()?).map_err(|e| refused(e.to_string()))?,
            ),
            4 => {
                let fractions: BTreeMap<u32, Rational> = decoder.field()?;
                Architecture::NetworkPrecursor(
                    FunctionalityDistribution::new(fractions)
                        .map_err(|e| refused(e.to_string()))?,
                )
            }
            tag => return Err(refused(format!("architecture tag {tag} is unknown"))),
        };
        let ends: Option<Vec<Bytes32>> = decoder.field()?;
        let end_groups: Option<Vec<[u8; 32]>> =
            ends.map(|keys| keys.into_iter().map(|b| b.0).collect());
        if end_groups
            .as_ref()
            .is_some_and(|keys| keys.is_empty() || !sorted(keys))
        {
            return Err(refused(
                "stated end-group keys are empty or not strictly ascending".to_owned(),
            ));
        }
        let unit: String = decoder.field()?;
        if unit != MOLAR_MASS_UNIT {
            return Err(refused(format!(
                "molar-mass unit {unit:?} is not {MOLAR_MASS_UNIT}"
            )));
        }
        let basis = match decoder.field::<u8>()? {
            1 => MwdBasis::Number,
            2 => MwdBasis::Weight,
            tag => return Err(refused(format!("MWD basis tag {tag} is unknown"))),
        };
        let form = match decoder.field::<u8>()? {
            1 => {
                let family = match decoder.field::<u8>()? {
                    1 => ParametricFamily::FlorySchulz,
                    2 => ParametricFamily::SchulzZimm,
                    tag => return Err(refused(format!("parametric family tag {tag} is unknown"))),
                };
                let moments = match decoder.field::<u8>()? {
                    1 => Moments::MnMw {
                        mn: MolarMass(decode_value(decoder)?),
                        mw: MolarMass(decode_value(decoder)?),
                    },
                    2 => Moments::MnDispersity {
                        mn: MolarMass(decode_value(decoder)?),
                        dispersity: Dispersity(decode_value(decoder)?),
                    },
                    tag => return Err(refused(format!("moments tag {tag} is unknown"))),
                };
                MwdForm::Parametric { family, moments }
            }
            2 => {
                let tag: u8 = decoder.field()?;
                let text: String = decoder.field()?;
                let calibration = match tag {
                    1 => CalibrationBasis::Conventional(text),
                    2 => CalibrationBasis::Universal(text),
                    3 => CalibrationBasis::Absolute(text),
                    tag => return Err(refused(format!("calibration tag {tag} is unknown"))),
                };
                let masses: Vec<Rational> = decoder.field()?;
                let amounts: Vec<Rational> = decoder.field()?;
                if masses.len() != amounts.len() {
                    return Err(refused(
                        "trace masses and amounts differ in length".to_owned(),
                    ));
                }
                let trace = GpcTrace::new(masses.into_iter().zip(amounts))
                    .map_err(|r| refused(r.to_string()))?;
                MwdForm::Tabulated { trace, calibration }
            }
            tag => return Err(refused(format!("MWD form tag {tag} is unknown"))),
        };
        let mwd = Mwd::new(basis, form).map_err(|r| refused(r.to_string()))?;
        let microstructure = if version == 1 {
            Microstructure::default()
        } else {
            let declared = Microstructure::decode_fields(decoder)?;
            if declared.is_unknown() {
                return Err(codec::malformed(
                    "three unknown microstructure fields use the legacy v1 encoding",
                ));
            }
            declared
                .validate(&architecture)
                .map_err(|e| refused(e.to_string()))?;
            declared
        };
        Ok(Self {
            repeat_units,
            architecture,
            end_groups,
            mwd,
            microstructure,
        })
    }
}
