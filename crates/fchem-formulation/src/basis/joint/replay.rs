//! The exact record of a realized composition, and its identity (§30.2 kind `realized`; ADR-090).
//!
//! The record holds the declared inputs, then the derived classes, bounds and receipts. Reading it back derives them
//! again from the inputs and the recipe, and refuses unless every byte matches, so an edited bound is never believed.

use super::expression::{Boxes, Expression, Values, Var};
use super::{
    Covariance, Fate, JointSample, JointSupport, LawReceipt, LinearConstraint, RealizationPoint,
    RealizedComposition, RealizedInputs, Relation, Stream, WeighedMass, invalid,
};
use crate::units::InputKind;
use crate::{
    FormulationId, FormulationResult, FormulationSpec, QuantityInput, Rational, RationalInterval,
};
use fchem_elements::Result;
use fchem_elements::codec::{Decoder, Encoder, Field, Id, IdKind, malformed};
use std::collections::BTreeMap;

const FORMAT: &str = "org.franken-chemistry.realized.v1";
pub const MAX_REPLAY_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug)]
pub enum RealizedKind {}
impl IdKind for RealizedKind {
    const KIND: &'static str = "realized";
}
/// `fchem:realized:<hex64>`: one achieved batch. Never part of a [`FormulationId`].
pub type RealizedCompositionRef = Id<RealizedKind>;

impl RealizedComposition {
    pub fn reference(&self) -> RealizedCompositionRef {
        Id::from_full_bytes(fs_blake3::hash_domain(FORMAT, &self.to_bytes()).0)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let inputs = &self.inputs;
        let support = &inputs.support;
        let mut out = Encoder::new();
        out.str_field(FORMAT);
        out.field(&self.commanded);
        out.field(&inputs.batch_mass_g);
        out.field(&inputs.weighed);
        out.field(&inputs.streams);
        let boxes: BTreeMap<Var, Range> = support
            .boxes()
            .iter()
            .map(|(var, range)| (var.clone(), Range(*range)))
            .collect();
        out.field(&boxes);
        out.field(&support.constraints().to_vec());
        out.field(support.witness());
        out.field(&self.law().map(|law| law.receipt().clone()));
        out.field(&inputs.nominal);
        let bases: BTreeMap<String, Vec<String>> = inputs
            .bases
            .iter()
            .map(|(name, members)| (name.clone(), members.iter().cloned().collect()))
            .collect();
        out.field(&bases);
        for map in self.bases().values() {
            out.str_field(map.class().as_str());
            out.field(&map.denom_lower_bound().minimum_g());
            for receipt in map.enclosures().values() {
                out.str_field(receipt.method().as_str());
                out.field(&receipt.method().cells());
                out.field(&Range(receipt.bounds()));
                out.field(&Range(receipt.attained()));
                out.field(&receipt.residual_gap());
            }
        }
        out.finish()
    }

    /// Rebuild a record against its recipe. Any difference between the stored and the derived results refuses.
    pub fn from_bytes(recipe: &FormulationSpec, bytes: &[u8]) -> FormulationResult<Self> {
        if bytes.len() > MAX_REPLAY_BYTES {
            return Err(invalid(
                format!("a realized composition record is limited to {MAX_REPLAY_BYTES} bytes"),
                "Supply one record written by `to_bytes`.",
            ));
        }
        let mut input = Decoder::new(bytes);
        let format: String = input.field()?;
        let commanded: FormulationId = input.field()?;
        if format != FORMAT || commanded != recipe.id() {
            return Err(invalid(
                "the record has another format or names another recipe",
                "Supply the recipe this batch was made from.",
            ));
        }
        let batch_mass_g = input.field()?;
        let weighed = input.field()?;
        let streams = input.field()?;
        let boxes: BTreeMap<Var, Range> = input.field()?;
        let boxes: Boxes = boxes
            .into_iter()
            .map(|(var, range)| (var, range.0))
            .collect();
        let constraints = input.field()?;
        let witness = input.field()?;
        let law = input.field()?;
        let nominal = input.field()?;
        let bases: BTreeMap<String, Vec<String>> = input.field()?;
        let inputs = RealizedInputs {
            batch_mass_g,
            weighed,
            streams,
            support: JointSupport::new(boxes, constraints, witness)?,
            law,
            nominal,
            bases: bases
                .into_iter()
                .map(|(name, members)| (name, members.into_iter().collect()))
                .collect(),
        };
        let realized = Self::bind(recipe, inputs)?;
        if realized.to_bytes() != bytes {
            return Err(invalid(
                "the stored bounds or receipts differ from those its inputs give",
                "Write the record again from its inputs; never edit it.",
            ));
        }
        Ok(realized)
    }
}

struct Range(RationalInterval);

impl Field for Range {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&self.0.lo());
        encoder.field(&self.0.hi());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        Ok(Self(RationalInterval::new(
            decoder.field()?,
            decoder.field()?,
        )?))
    }
}

/// Payloads that start with a one-byte tag.
fn tag(decoder: &mut Decoder<'_>) -> Result<u8> {
    Ok(decoder.raw::<1>()?[0])
}

impl Field for WeighedMass {
    fn encode_payload(&self, encoder: &mut Encoder) {
        let measured = &self.measured_g;
        encoder.raw(&[match measured.kind() {
            InputKind::Command => 0,
            InputKind::Specification => 1,
            InputKind::Measurement => 2,
            InputKind::Illustrative => 3,
            InputKind::Derived => 4,
        }]);
        encoder.field(&self.programmed_g);
        encoder.field(&Range(measured.bounds()));
        encoder.field(&measured.nominal());
        encoder.str_field(measured.source());
        encoder.str_field(&self.balance);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let kind = tag(decoder)?;
        let programmed_g = decoder.field()?;
        let Range(bounds) = decoder.field()?;
        let nominal: Option<Rational> = decoder.field()?;
        let source: String = decoder.field()?;
        let mut measured_g = match kind {
            1 => QuantityInput::specified(bounds, source)?,
            2 => QuantityInput::measured(bounds, source)?,
            3 => QuantityInput::illustrative(bounds, source)?,
            4 => QuantityInput::derived(bounds, source)?,
            _ => return Err(malformed("a weighed mass has an unknown input kind")),
        };
        if let Some(nominal) = nominal {
            measured_g = measured_g.with_nominal(nominal)?;
        }
        Ok(Self {
            programmed_g,
            measured_g,
            balance: decoder.field()?,
        })
    }
}

impl Field for Stream {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&(self.fate == Fate::Escaped));
        encoder.field(&self.mass_g);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let escaped: bool = decoder.field()?;
        let mass_g: Expression = decoder.field()?;
        let fate = if escaped {
            Fate::Escaped
        } else {
            Fate::InArticle
        };
        Ok(Self { mass_g, fate })
    }
}

impl Field for LinearConstraint {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.field(&(self.relation == Relation::Equal));
        encoder.field(&self.terms);
        encoder.field(&self.bound);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let equal: bool = decoder.field()?;
        let relation = if equal {
            Relation::Equal
        } else {
            Relation::AtMost
        };
        Ok(Self {
            relation,
            terms: decoder.field()?,
            bound: decoder.field()?,
        })
    }
}

impl Field for RealizationPoint {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.label);
        encoder.field(&self.values);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        Ok(Self {
            label: decoder.field()?,
            values: decoder.field()?,
        })
    }
}

impl Field for LawReceipt {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self {
            Self::Sample(sample) => {
                encoder.raw(&[0]);
                encoder.str_field(&sample.source);
                encoder.field(&(sample.draws.len() as u32));
                for (draw, count) in &sample.draws {
                    encoder.field(draw);
                    encoder.field(count);
                }
            }
            Self::Covariance(law) => {
                encoder.raw(&[1]);
                encoder.str_field(&law.source);
                encoder.field(&law.mean);
                encoder.field(&(law.entries.len() as u32));
                for ((a, b), value) in &law.entries {
                    encoder.field(a);
                    encoder.field(b);
                    encoder.field(value);
                }
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        let kind = tag(decoder)?;
        let source: String = decoder.field()?;
        match kind {
            0 => {
                let count: u32 = decoder.field()?;
                // Nothing is reserved from the count: a false one runs out of bytes first.
                let mut draws = Vec::new();
                for _ in 0..count {
                    draws.push((decoder.field()?, decoder.field()?));
                }
                Ok(Self::Sample(JointSample { source, draws }))
            }
            1 => {
                let mean: Values = decoder.field()?;
                let count: u32 = decoder.field()?;
                let mut entries = BTreeMap::new();
                for _ in 0..count {
                    let pair = (decoder.field()?, decoder.field()?);
                    entries.insert(pair, decoder.field()?);
                }
                Ok(Self::Covariance(Covariance {
                    source,
                    mean,
                    entries,
                }))
            }
            _ => Err(malformed("a law receipt has an unknown kind")),
        }
    }
}
