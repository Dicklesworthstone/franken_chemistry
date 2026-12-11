//! Canonical sourced model identity. Derived vertices are recomputed on decode.

use super::{
    AmbiguityArchitecture, FiniteMwdSupport, MomentConstraint, MwdAmbiguityKind,
    MwdAmbiguitySet, MwdMoment, PopulationExclusion, PopulationPoint, text,
};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field};
use fchem_elements::{Rational, RationalInterval, Result};

fn malformed(refusal: crate::Refusal) -> fchem_elements::Refusal {
    codec::malformed(&refusal.to_string())
}

impl Field for PopulationPoint {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.molar_mass_g_mol);
        encoder.field(&self.functionality);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        Self::new(decoder.field()?, decoder.field()?).map_err(malformed)
    }
}

impl Field for MomentConstraint {
    fn encode_payload(&self, encoder: &mut Encoder) {
        let tag: u8 = match self.moment {
            MwdMoment::Mn => 1,
            MwdMoment::Mw => 2,
            MwdMoment::Mz => 3,
            MwdMoment::NumberFunctionality => 4,
            MwdMoment::GroupFunctionality => 5,
        };
        encoder.field(&tag);
        encoder.field(&self.bounds.lo());
        encoder.field(&self.bounds.hi());
        encoder.field(&self.source);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let moment = match decoder.field::<u8>()? {
            1 => MwdMoment::Mn,
            2 => MwdMoment::Mw,
            3 => MwdMoment::Mz,
            4 => MwdMoment::NumberFunctionality,
            5 => MwdMoment::GroupFunctionality,
            _ => return Err(codec::malformed("unknown finite-support moment tag")),
        };
        let lo: Rational = decoder.field()?;
        let hi: Rational = decoder.field()?;
        let source: String = decoder.field()?;
        Self::new(moment, RationalInterval::new(lo, hi)?, source).map_err(malformed)
    }
}

impl Field for PopulationExclusion {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.population);
        encoder.field(&self.source);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        Ok(Self {
            population: decoder.field()?,
            source: text(decoder.field::<String>()?, "population exclusion source")
                .map_err(malformed)?,
        })
    }
}

impl Canonical for MwdAmbiguitySet {
    type Kind = MwdAmbiguityKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.str_field("number");
        encoder.str_field("g/mol");
        let (architecture, arms): (u8, Option<u32>) = match self.support.architecture {
            AmbiguityArchitecture::Linear => (1, None),
            AmbiguityArchitecture::Branched => (2, None),
            AmbiguityArchitecture::Star { arms } => (3, Some(arms)),
            AmbiguityArchitecture::NetworkPrecursor => (4, None),
        };
        encoder.field(&architecture);
        encoder.field(&arms);
        encoder.field(&self.support.source);
        encoder.field(&self.support.premise);
        encoder.field(&self.support.points);
        encoder.field(&self.constraints);
        encoder.field(&self.exclusions);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> Result<Self> {
        let basis: String = decoder.field()?;
        let unit: String = decoder.field()?;
        if basis != "number" || unit != "g/mol" {
            return Err(codec::malformed("unsupported ambiguity basis or mass unit"));
        }
        let architecture = match (decoder.field::<u8>()?, decoder.field::<Option<u32>>()?) {
            (1, None) => AmbiguityArchitecture::Linear,
            (2, None) => AmbiguityArchitecture::Branched,
            (3, Some(arms)) => AmbiguityArchitecture::Star { arms },
            (4, None) => AmbiguityArchitecture::NetworkPrecursor,
            _ => return Err(codec::malformed("invalid ambiguity architecture tag/arms")),
        };
        let source: String = decoder.field()?;
        let premise: String = decoder.field()?;
        let points: Vec<PopulationPoint> = decoder.field()?;
        if points.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(codec::malformed("ambiguity support is not strictly ordered"));
        }
        let constraints: Vec<MomentConstraint> = decoder.field()?;
        if constraints.windows(2).any(|pair| pair[0].key() >= pair[1].key()) {
            return Err(codec::malformed("ambiguity constraints are not strictly ordered"));
        }
        let exclusions: Vec<PopulationExclusion> = decoder.field()?;
        if exclusions.windows(2).any(|pair| {
            (pair[0].population, &pair[0].source) >= (pair[1].population, &pair[1].source)
        }) {
            return Err(codec::malformed("ambiguity exclusions are not strictly ordered"));
        }
        let support = FiniteMwdSupport::new(points, architecture, source, premise)
            .map_err(malformed)?;
        Self::from_parts(support, constraints, exclusions).map_err(malformed)
    }
}
