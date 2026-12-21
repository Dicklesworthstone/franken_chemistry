//! The refusal value `{code, what, fix}` (§7.6; BD-066.03).
//!
//! §7.6: "Refusals are typed values `{code, what, fix}`; `fix` is an `EvidenceActionPlan`". No ancestor bead defines
//! the value, so it is defined here (the refusal journey's [U] default). INV-CLM-12: every refusal carries a code, a
//! cause and a fix, so [`RefusalBuilder::build`] rejects a value without its `what`, without a `fix`, or whose fix has
//! no step. A journey stage's `Refused{code, decides}` outcome takes `code` and `what` from it.
//!
//! The value carries no colour and no grant, so it can never mint authority. When the deciding stage also asks
//! another crate's public admission check whether any positive authority can attach and is denied, that denial is
//! recorded in [`RefusalValue::denials`] (the stage's refusal provenance, ADR-118); the denial never replaces the
//! code.

use std::fmt;
use std::fmt::Write as _;

use super::plan::{EvidenceActionPlan, quote};
use crate::form::FchemCode;
use fchem_elements::codec::{Decoder, Encoder};

/// The durability codes this module raises (§29.6 DUR row; §39.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DurCode {
    /// `FCHEM-DUR-SERVICE-LIFE` [402]: any service-life or field-time statement other than a conforming
    /// `ConditionalPrognosis` (MR47; KILL-WEDGE-05).
    ServiceLife,
    /// `FCHEM-DUR-BELOW-TESTED-T`: a qualified claim, grant or decision from extrapolation below the lowest tested
    /// temperature (C042; OPEN-OWN-12).
    BelowTestedT,
}

impl DurCode {
    pub const ALL: [Self; 2] = [Self::ServiceLife, Self::BelowTestedT];

    /// The canonical §29.6 spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ServiceLife => "FCHEM-DUR-SERVICE-LIFE",
            Self::BelowTestedT => "FCHEM-DUR-BELOW-TESTED-T",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.as_str() == text)
    }
}

impl fmt::Display for DurCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed denial another crate's public decision returned, consumed into this refusal's provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsumedDenial {
    /// The crate whose public operation decided (`fchem-admit`).
    pub by: String,
    /// The decision asked (`K-PROMO`, `K-OBS`).
    pub decision: String,
    /// The denial's canonical code.
    pub code: FchemCode,
    /// Its stated cause.
    pub reason: String,
}

/// Why a refusal value did not construct (INV-CLM-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalDefect {
    /// No cause, or a blank one.
    MissingWhat,
    /// No fix.
    MissingFix,
    /// A fix whose plan has no step: it names nothing to do.
    EmptyFix,
}

impl fmt::Display for RefusalDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingWhat => "INV-CLM-12: a refusal without its cause (`what`)",
            Self::MissingFix => "INV-CLM-12: a refusal without a fix",
            Self::EmptyFix => "INV-CLM-12: a refusal whose fix plans no step",
        })
    }
}

impl std::error::Error for RefusalDefect {}

/// A typed refusal value `{code, what, fix}`; fields are private and read by accessor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalValue {
    code: DurCode,
    what: String,
    fix: EvidenceActionPlan,
    denials: Vec<ConsumedDenial>,
}

/// Builds a [`RefusalValue`]; [`RefusalBuilder::build`] is the only constructor.
#[derive(Clone, Debug)]
pub struct RefusalBuilder {
    code: DurCode,
    what: Option<String>,
    fix: Option<EvidenceActionPlan>,
}

impl RefusalBuilder {
    pub fn what(mut self, what: impl Into<String>) -> Self {
        self.what = Some(what.into());
        self
    }

    pub fn fix(mut self, fix: EvidenceActionPlan) -> Self {
        self.fix = Some(fix);
        self
    }

    /// The value, or the INV-CLM-12 defect.
    pub fn build(self) -> Result<RefusalValue, RefusalDefect> {
        let what = self
            .what
            .filter(|w| !w.trim().is_empty())
            .ok_or(RefusalDefect::MissingWhat)?;
        let fix = self.fix.ok_or(RefusalDefect::MissingFix)?;
        if matches!(&fix, EvidenceActionPlan::Actions { steps, .. } if steps.is_empty()) {
            return Err(RefusalDefect::EmptyFix);
        }
        Ok(RefusalValue {
            code: self.code,
            what,
            fix,
            denials: Vec::new(),
        })
    }
}

impl RefusalValue {
    pub fn builder(code: DurCode) -> RefusalBuilder {
        RefusalBuilder {
            code,
            what: None,
            fix: None,
        }
    }

    pub fn code(&self) -> DurCode {
        self.code
    }

    pub fn what(&self) -> &str {
        &self.what
    }

    pub fn fix(&self) -> &EvidenceActionPlan {
        &self.fix
    }

    pub fn denials(&self) -> &[ConsumedDenial] {
        &self.denials
    }

    /// Record a denial the deciding stage consumed (ADR-118 provenance). The code, cause and fix are unchanged.
    pub fn consume_denial(&mut self, denial: ConsumedDenial) {
        self.denials.push(denial);
    }

    /// The value as canonical text: code, cause, each consumed denial, then the fix (the digest and log form).
    pub fn render(&self) -> String {
        let mut out = format!("refused {}\nwhat {}\n", self.code, quote(&self.what));
        for d in &self.denials {
            let _ = writeln!(
                out,
                "denied-by {} {} {}: {}",
                d.by,
                d.decision,
                d.code.as_str(),
                quote(&d.reason)
            );
        }
        out.push_str("fix ");
        out.push_str(&self.fix.render());
        out
    }

    /// Canonical §30.1 byte serialization of `{code, what, denials, fix}` (BD-502.01).
    pub fn encode_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.str_field("org.franken-chemistry.refusal-value.v1");
        enc.str_field(self.code.as_str());
        enc.str_field(&self.what);
        enc.field(&(self.denials.len() as u64));
        for d in &self.denials {
            enc.str_field(&d.by);
            enc.str_field(&d.decision);
            enc.str_field(d.code.as_str());
            enc.str_field(&d.reason);
        }
        self.fix.encode_into(&mut enc);
        enc.finish()
    }

    /// Decode §30.1 canonical refusal bytes and verify bit-exact re-encoding (BD-502.01).
    pub fn decode_canonical(bytes: &[u8]) -> Result<Self, String> {
        let mut dec = Decoder::new(bytes);
        let tag: String = dec.field().map_err(|e| format!("tag: {e}"))?;
        if tag != "org.franken-chemistry.refusal-value.v1" {
            return Err(format!("tag: unexpected `{tag}`"));
        }
        let code_s: String = dec.field().map_err(|e| format!("code: {e}"))?;
        let code = DurCode::parse(&code_s).ok_or_else(|| format!("code: unknown `{code_s}`"))?;
        let what: String = dec.field().map_err(|e| format!("what: {e}"))?;
        let nd: u64 = dec.field().map_err(|e| format!("denials.len: {e}"))?;
        // The count is unchecked input: grow with the entries that decode, never reserve for the claim.
        let mut denials = Vec::new();
        for i in 0..nd {
            let by: String = dec.field().map_err(|e| format!("denials[{i}].by: {e}"))?;
            let decision: String = dec.field().map_err(|e| format!("denials[{i}].decision: {e}"))?;
            let cs: String = dec.field().map_err(|e| format!("denials[{i}].code: {e}"))?;
            let dcode = FchemCode::parse(&cs)
                .ok_or_else(|| format!("denials[{i}].code: invalid `{cs}`"))?;
            let reason: String = dec.field().map_err(|e| format!("denials[{i}].reason: {e}"))?;
            denials.push(ConsumedDenial { by, decision, code: dcode, reason });
        }
        let fix = EvidenceActionPlan::decode_from(&mut dec)?;
        dec.finish().map_err(|e| format!("trailing: {e}"))?;
        let mut val = Self::builder(code)
            .what(what)
            .fix(fix)
            .build()
            .map_err(|e| e.to_string())?;
        for d in denials {
            val.consume_denial(d);
        }
        if val.encode_canonical() != bytes {
            return Err("non-canonical RefusalValue bytes".to_owned());
        }
        Ok(val)
    }
}

#[cfg(test)]
mod tests {
    use super::super::plan::{
        CostBasis, CostEstimate, DiscriminationEstimate, MeasureAction, PlannedAction,
        ProtocolCitation, ProtocolId,
    };
    use super::*;
    use fchem_elements::Rational;

    fn cost() -> CostEstimate {
        CostEstimate {
            unit: "lab-days".into(),
            expected: Rational::ONE,
            range: Some((Rational::ONE, Rational::ONE)),
            basis: CostBasis::Illustrative,
        }
    }

    fn fix(steps: usize) -> EvidenceActionPlan {
        EvidenceActionPlan::Actions {
            steps: (0..steps)
                .map(|i| {
                    PlannedAction::Measure(MeasureAction {
                        label: format!("s{i}"),
                        protocols: vec![ProtocolCitation {
                            id: ProtocolId::parse("PROT-TACK-01").unwrap(),
                            control: None,
                        }],
                        cost: cost(),
                    })
                })
                .collect(),
            contingencies: Vec::new(),
            discrimination: DiscriminationEstimate::NotEstimated {
                pending: "M1".into(),
            },
            cost: cost(),
            residual: Vec::new(),
        }
    }

    #[test]
    fn codes_round_trip_their_catalogue_spelling() {
        for c in DurCode::ALL {
            assert_eq!(DurCode::parse(c.as_str()), Some(c));
            assert!(FchemCode::parse(c.as_str()).is_some());
        }
        assert_eq!(DurCode::parse("FCHEM-REF-402"), None);
    }

    #[test]
    fn a_value_without_what_or_fix_or_with_an_empty_fix_does_not_construct() {
        let b = || RefusalValue::builder(DurCode::ServiceLife);
        assert_eq!(b().fix(fix(1)).build(), Err(RefusalDefect::MissingWhat));
        assert_eq!(
            b().what("  ").fix(fix(1)).build(),
            Err(RefusalDefect::MissingWhat)
        );
        assert_eq!(b().what("cause").build(), Err(RefusalDefect::MissingFix));
        assert_eq!(
            b().what("cause").fix(fix(0)).build(),
            Err(RefusalDefect::EmptyFix)
        );
        let v = b().what("cause").fix(fix(1)).build().unwrap();
        assert_eq!(
            (v.code(), v.what(), v.fix().steps().len()),
            (DurCode::ServiceLife, "cause", 1)
        );
    }

    #[test]
    fn a_consumed_denial_is_provenance_and_changes_neither_code_nor_fix() {
        let mut v = RefusalValue::builder(DurCode::BelowTestedT)
            .what("cause")
            .fix(fix(2))
            .build()
            .unwrap();
        let before = v.clone();
        v.consume_denial(ConsumedDenial {
            by: "fchem-admit".into(),
            decision: "K-PROMO".into(),
            code: FchemCode::parse("FCHEM-CLM-VERIFIER-DENY").unwrap(),
            reason: "deny-all".into(),
        });
        assert_eq!((v.code(), v.fix()), (before.code(), before.fix()));
        let text = v.render();
        assert!(text.starts_with("refused FCHEM-DUR-BELOW-TESTED-T\nwhat \"cause\"\n"));
        assert!(
            text.contains("denied-by fchem-admit K-PROMO FCHEM-CLM-VERIFIER-DENY: \"deny-all\"")
        );
        assert!(text.contains("fix EvidenceActionPlan::Actions\n"));
    }
}
