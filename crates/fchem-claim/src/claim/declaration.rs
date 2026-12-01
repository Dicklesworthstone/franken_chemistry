//! `EstimatedDeclaration`: the declared status of every computed or calibrated record (§6.3; INV-CLM-01; NL-06).
//!
//! The upstream `fs_evidence::Color` sits in a private field. [`EstimatedDeclaration::new`] admits only `Estimated`
//! and refuses `Verified` and `Validated` with `FCHEM-CLM-RAW-COLOR`: only `fchem-admit` mints a positive colour, and
//! then as a claim-bound admission, never as a declaration. There is no setter and no `From<Color>`; the colour is
//! read by value. The field cannot be filled around the constructor (E0423, private tuple field):
//!
//! ```compile_fail,E0423
//! use fchem_claim::claim::EstimatedDeclaration;
//! let forged = EstimatedDeclaration(fs_evidence::Color::Verified { lo: 1.0, hi: 2.0 });
//! ```
//!
//! and there is no conversion from a raw colour (E0277):
//!
//! ```compile_fail,E0277
//! use fchem_claim::claim::EstimatedDeclaration;
//! let forged: EstimatedDeclaration = fs_evidence::Color::Verified { lo: 1.0, hi: 2.0 }.into();
//! ```

use crate::codec::{self, Bits, ClaimCodec, DecodeCtx, bad_tag, get_bits, tag};
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::{Decoder, Encoder};
use fs_evidence::{Color, color_identity_reason, color_leaf_identity_reason};

/// fs-evidence's own variant bytes in `Color::canonical_bytes` (v2): Verified 0, Validated 1, Estimated 2.
const VERIFIED: u8 = 0;
const VALIDATED: u8 = 1;
const ESTIMATED: u8 = 2;

/// A sealed `Estimated` colour (§6.3: "private; new() refuses every variant except Estimated").
#[derive(Clone, Debug, PartialEq)]
pub struct EstimatedDeclaration(Color);

impl EstimatedDeclaration {
    /// Admit `Estimated` only. `Verified` and `Validated` refuse `FCHEM-CLM-RAW-COLOR`; an `Estimated` payload whose
    /// estimator identity is unusable (blank, placeholder, a `derived:` identity without lineage) or whose dispersion
    /// is NaN or negative refuses `FCHEM-CLM-UNSTATED-UNCERTAINTY`. An infinite dispersion is admitted: it is
    /// fs-evidence's explicit "no spread claim".
    pub fn new(colour: Color) -> Result<Self> {
        match &colour {
            Color::Estimated {
                estimator,
                dispersion,
            } => {
                check_payload(
                    estimator,
                    *dispersion,
                    color_leaf_identity_reason(estimator),
                )?;
                Ok(Self(colour))
            }
            positive => Err(Refusal::raw_color(
                positive.name(),
                "EstimatedDeclaration::new",
            )),
        }
    }

    /// The composite of a composition: always `Estimated`, because every composite folds in its step's own
    /// declaration and `Estimated` absorbs (§6.7 Colour row). A non-`Estimated` value cannot arise from fs-evidence's
    /// `compose` with an `Estimated` operand; were one passed, it is demoted to `Estimated` with infinite dispersion,
    /// never kept.
    pub(crate) fn from_composition(colour: Color) -> Self {
        match colour {
            estimated @ Color::Estimated { .. } => Self(estimated),
            positive => Self(Color::Estimated {
                estimator: format!("fchem:demoted-{}", positive.name()),
                dispersion: f64::INFINITY,
            }),
        }
    }

    /// The colour, by value.
    pub fn colour(&self) -> Color {
        self.0.clone()
    }

    pub fn estimator(&self) -> &str {
        match &self.0 {
            Color::Estimated { estimator, .. } => estimator,
            _ => "",
        }
    }

    /// The estimator's relative dispersion (`+inf` = no spread claim).
    pub fn dispersion(&self) -> f64 {
        match self.0 {
            Color::Estimated { dispersion, .. } => dispersion,
            _ => f64::INFINITY,
        }
    }

    /// Canonical bytes (domain `org.franken-chemistry.estimated-declaration.v1`).
    pub fn encode(&self) -> Vec<u8> {
        codec::encode(self)
    }

    /// Decode a declaration. Bytes naming `Verified` or `Validated` refuse `FCHEM-CLM-RAW-COLOR`: deserialized
    /// authority is a raw colour like any other (§7.5 L7; G-CLM-02).
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        codec::decode(bytes, DecodeCtx::default())
    }
}

fn check_payload(estimator: &str, dispersion: f64, identity: Option<&'static str>) -> Result<()> {
    if let Some(reason) = identity {
        return Err(unstated(format!(
            "estimator identity {estimator:?} is unusable ({reason})"
        )));
    }
    if dispersion.is_nan() || dispersion < 0.0 {
        return Err(unstated(format!(
            "estimator {estimator:?} declares dispersion {dispersion}, which is not a spread"
        )));
    }
    Ok(())
}

fn unstated(reason: String) -> Refusal {
    Refusal::new(
        RefusalCode::UnstatedUncertainty,
        format!(
            "{reason}; an Estimated declaration names its estimator and a non-negative dispersion (A6)"
        ),
        "Name the estimator and state its relative dispersion, or +inf to make no spread claim.",
    )
}

impl ClaimCodec for EstimatedDeclaration {
    const KIND: &'static str = "estimated-declaration";
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&ESTIMATED);
        encoder.str_field(self.estimator());
        encoder.field(&Bits(self.dispersion()));
    }

    fn decode_fields(decoder: &mut Decoder<'_>, _ctx: DecodeCtx<'_>) -> Result<Self> {
        match tag(decoder)? {
            VERIFIED => Err(Refusal::raw_color(
                "verified",
                "an EstimatedDeclaration decode",
            )),
            VALIDATED => Err(Refusal::raw_color(
                "validated",
                "an EstimatedDeclaration decode",
            )),
            ESTIMATED => {
                let estimator: String = decoder.field()?;
                let dispersion = get_bits(decoder)?;
                // A composite's estimator is fs-evidence's derived identity, so the structural rule applies here,
                // not the leaf rule `new` uses.
                check_payload(&estimator, dispersion, color_identity_reason(&estimator))?;
                Ok(Self(Color::Estimated {
                    estimator,
                    dispersion,
                }))
            }
            other => Err(bad_tag("colour", other)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_evidence::ValidityDomain;

    fn estimated(d: f64) -> Color {
        Color::Estimated {
            estimator: "fchem:gc-tg".into(),
            dispersion: d,
        }
    }

    fn every_colour() -> Vec<Color> {
        vec![
            Color::Verified { lo: 1.0, hi: 2.0 },
            Color::Validated {
                regime: ValidityDomain::unconstrained().with("T", 250.0, 350.0),
                dataset: "fchem:dataset:dsc-01".into(),
            },
            estimated(0.05),
        ]
    }

    #[test]
    fn new_admits_exactly_estimated_and_refuses_verified_and_validated() {
        for colour in every_colour() {
            let result = EstimatedDeclaration::new(colour.clone());
            match colour {
                Color::Estimated { .. } => assert_eq!(result.unwrap().colour(), colour),
                _ => {
                    let refusal = result.unwrap_err();
                    assert_eq!(refusal.code.as_str(), "FCHEM-CLM-RAW-COLOR", "{refusal}");
                    assert!(refusal.reason.contains(colour.name()));
                }
            }
        }
        assert!(EstimatedDeclaration::new(estimated(f64::INFINITY)).is_ok());
        for bad in [estimated(f64::NAN), estimated(-1.0)] {
            assert_eq!(
                EstimatedDeclaration::new(bad).unwrap_err().code,
                RefusalCode::UnstatedUncertainty
            );
        }
        for estimator in ["", "todo", " x", "derived:forged"] {
            let colour = Color::Estimated {
                estimator: estimator.into(),
                dispersion: 0.1,
            };
            assert_eq!(
                EstimatedDeclaration::new(colour).unwrap_err().code,
                RefusalCode::UnstatedUncertainty,
                "{estimator:?}"
            );
        }
    }

    #[test]
    fn declaration_round_trips_and_a_composite_is_never_positive() {
        let declared = EstimatedDeclaration::new(estimated(0.25)).unwrap();
        let bytes = declared.encode();
        assert_eq!(EstimatedDeclaration::decode(&bytes).unwrap(), declared);
        // The demotion branch: a positive colour handed to from_composition comes back Estimated with no spread claim.
        for colour in every_colour() {
            let composite = EstimatedDeclaration::from_composition(colour.clone());
            assert!(matches!(composite.colour(), Color::Estimated { .. }));
            if !matches!(colour, Color::Estimated { .. }) {
                assert!(composite.dispersion().is_infinite());
            }
        }
    }
}
