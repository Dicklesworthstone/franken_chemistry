//! The upstream `fs_evidence::Evidence<T>` envelope inside a claim: its canonical encoding and the claim-value trait.
//!
//! A claim carries the upstream envelope unchanged and never wraps it twice (§6.2). This module only writes and reads
//! its fields; every semantic (numerical kind, statistical slice, model slice, validity domain) is fs-evidence's.

use crate::codec::{Bits, Nested, bad_tag, get_bits, tag};
use crate::refusal::{Refusal, Result};
use fchem_elements::Rational;
use fchem_elements::codec::{Decoder, Encoder};
use fs_evidence::{
    Evidence, ModelEvidence, NumericalCertificate, NumericalKind, ProvenanceHash,
    SensitivitySummary, StatisticalCertificate, ValidityDomain,
};
use std::collections::BTreeMap;

/// Cluster-exchangeable conformal risk bounds & `Detect-Calibrate-Bound` monitor (`FW-71.09`).
pub mod conformal;
/// Anytime-valid sequential E-processes over independent dependence clusters (`FW-71.09`).
pub mod eprocess;
/// Coupled Multi-Fidelity Control Variates (MLMC; `FW-72.09`, Family 18).
pub mod multifidelity_cv;
/// Submodular Expected Information Gain (EIG) experiment selector (`FW-71.09`, `GOAL-45`, `EP-21`).
pub mod oed_eig;
/// Seeded Sliced Wasserstein-1 covariate-shift certification & 1D Kantorovich-Rubinstein (`FW-72.09`, Family 24).
pub mod shift_ot;

/// A value a claim can carry: it has exactly one canonical encoding.
pub trait ClaimValue: Clone + PartialEq + std::fmt::Debug {
    fn encode_value(&self, encoder: &mut Encoder);
    fn decode_value(decoder: &mut Decoder<'_>) -> Result<Self>;
}

/// A float payload, written as its exact bits.
impl ClaimValue for f64 {
    fn encode_value(&self, encoder: &mut Encoder) {
        encoder.field(&Bits(*self));
    }
    fn decode_value(decoder: &mut Decoder<'_>) -> Result<Self> {
        get_bits(decoder)
    }
}

/// An exact rational payload (reduced; the shared codec's encoding).
impl ClaimValue for Rational {
    fn encode_value(&self, encoder: &mut Encoder) {
        encoder.field(self);
    }
    fn decode_value(decoder: &mut Decoder<'_>) -> Result<Self> {
        Ok(decoder.field()?)
    }
}

pub(crate) const fn kind_tag(kind: NumericalKind) -> u8 {
    match kind {
        NumericalKind::Exact => 0,
        NumericalKind::Enclosure => 1,
        NumericalKind::Estimate => 2,
        NumericalKind::NoClaim => 3,
    }
}

fn kind_from_tag(tag: u8) -> Result<NumericalKind> {
    Ok(match tag {
        0 => NumericalKind::Exact,
        1 => NumericalKind::Enclosure,
        2 => NumericalKind::Estimate,
        3 => NumericalKind::NoClaim,
        other => return Err(bad_tag("numerical kind", other)),
    })
}

pub(crate) fn encode_evidence<T: ClaimValue>(encoder: &mut Encoder, evidence: &Evidence<T>) {
    evidence.value.encode_value(encoder);
    encoder.field(&Bits(evidence.qoi));
    encoder.field(&kind_tag(evidence.numerical.kind));
    encoder.field(&Bits(evidence.numerical.lo));
    encoder.field(&Bits(evidence.numerical.hi));
    match evidence.statistical {
        StatisticalCertificate::None => encoder.field(&0u8),
        StatisticalCertificate::EValue { e, alpha } => {
            encoder.field(&1u8);
            encoder.field(&Bits(e));
            encoder.field(&Bits(alpha));
        }
        StatisticalCertificate::HalfWidth {
            half_width,
            confidence,
        } => {
            encoder.field(&2u8);
            encoder.field(&Bits(half_width));
            encoder.field(&Bits(confidence));
        }
    }
    encoder.field(&evidence.model.cards);
    encoder.field(&evidence.model.assumptions);
    encode_domain(encoder, &evidence.model.validity);
    encoder.field(&Bits(evidence.model.discrepancy_rel));
    encoder.field(&evidence.model.in_domain);
    let sensitivity: BTreeMap<String, Bits> = evidence
        .sensitivity
        .d_qoi
        .iter()
        .map(|(k, v)| (k.clone(), Bits(*v)))
        .collect();
    encoder.field(&sensitivity);
    encoder.field(&evidence.provenance.0);
    encoder.field(&evidence.adjoint_ref.map(|p| p.0));
}

pub(crate) fn decode_evidence<T: ClaimValue>(decoder: &mut Decoder<'_>) -> Result<Evidence<T>> {
    let value = T::decode_value(decoder)?;
    let qoi = get_bits(decoder)?;
    let kind = kind_from_tag(tag(decoder)?)?;
    let lo = get_bits(decoder)?;
    let hi = get_bits(decoder)?;
    let statistical = match tag(decoder)? {
        0 => StatisticalCertificate::None,
        1 => StatisticalCertificate::EValue {
            e: get_bits(decoder)?,
            alpha: get_bits(decoder)?,
        },
        2 => StatisticalCertificate::HalfWidth {
            half_width: get_bits(decoder)?,
            confidence: get_bits(decoder)?,
        },
        other => return Err(bad_tag("statistical certificate", other)),
    };
    let cards: Vec<String> = decoder.field()?;
    let assumptions: Vec<String> = decoder.field()?;
    let validity = decode_domain(decoder)?;
    let discrepancy_rel = get_bits(decoder)?;
    let in_domain: bool = decoder.field()?;
    let sensitivity: BTreeMap<String, Bits> = decoder.field()?;
    let provenance: u64 = decoder.field()?;
    let adjoint: Option<u64> = decoder.field()?;
    Ok(Evidence {
        value,
        qoi,
        numerical: NumericalCertificate { kind, lo, hi },
        statistical,
        model: ModelEvidence {
            cards,
            assumptions,
            validity,
            discrepancy_rel,
            in_domain,
        },
        sensitivity: SensitivitySummary {
            d_qoi: sensitivity.into_iter().map(|(k, v)| (k, v.0)).collect(),
        },
        provenance: ProvenanceHash(provenance),
        adjoint_ref: adjoint.map(ProvenanceHash),
    })
}

/// Axes in `BTreeMap` order: name, both bounds as bits, and the typed quantity's own canonical bytes if declared.
pub(crate) fn encode_domain(encoder: &mut Encoder, domain: &ValidityDomain) {
    let mut inner = Encoder::new();
    inner.raw(&(domain.bounds().len() as u64).to_le_bytes());
    for (axis, (lo, hi)) in domain.bounds() {
        inner.field(axis);
        inner.field(&Bits(*lo));
        inner.field(&Bits(*hi));
        let quantity = domain
            .axis_quantities()
            .get(axis)
            .map(|q| Nested(q.canonical_bytes().to_vec()));
        inner.field(&quantity);
    }
    encoder.field(&Nested(inner.finish()));
}

/// Rebuild a domain through fs-evidence's own constructors. An inverted axis (lo > hi, which `intersect` preserves
/// to mark emptiness) is rebuilt as the intersection of the two point domains, the only public route to it.
fn decode_domain(decoder: &mut Decoder<'_>) -> Result<ValidityDomain> {
    let Nested(bytes) = decoder.field()?;
    let mut inner = Decoder::new(&bytes);
    let count = inner.count(8)?;
    let mut domain = ValidityDomain::unconstrained();
    let mut previous: Option<String> = None;
    for _ in 0..count {
        let axis: String = inner.field()?;
        if previous.as_ref().is_some_and(|p| *p >= axis) {
            return Err(Refusal::malformed(
                "validity axes are not in strictly ascending order",
            ));
        }
        let lo = inner.field::<Bits>()?.0;
        let hi = inner.field::<Bits>()?.0;
        let quantity = match inner.field::<Option<Nested>>()? {
            None => None,
            Some(Nested(q)) => {
                Some(fs_qty::QuantitySpec::from_canonical_bytes(&q).map_err(|e| {
                    Refusal::malformed(&format!("typed validity axis {axis:?}: {e:?}"))
                })?)
            }
        };
        let point = |a: f64, b: f64| match quantity {
            Some(q) => ValidityDomain::unconstrained().with_quantity(axis.clone(), q, a, b),
            None => ValidityDomain::unconstrained().with(axis.clone(), a, b),
        };
        let axis_domain = if lo.is_nan() || hi.is_nan() || lo <= hi {
            point(lo, hi)
        } else {
            point(lo, lo).intersect(&point(hi, hi))
        };
        domain = domain.intersect(&axis_domain);
        previous = Some(axis);
    }
    inner.finish()?;
    Ok(domain)
}
