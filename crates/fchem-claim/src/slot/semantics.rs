//! `SlotId` and `SlotSemantics` with their records (§12.2; INV-RUNG-50 types; BD-048.01).
//!
//! **SlotId.** `"<consumer-crate>::<law>::<parameter>"` (R1 §4.1): the first segment names the consuming crate, the
//! last the law's parameter, and everything between is the law's path. §12.2's own ids carry module paths in the law
//! (`fs-material::visco::TemperatureShift::reference_temperature`), so the law may hold more than one segment; every
//! segment is non-empty and a stray `:` is refused.
//!
//! **Semantics (INV-RUNG-50).** Equal units never make two quantities interchangeable: a slot names what physical
//! object its number is. Every record has one canonical text form ([`SlotSemantics::to_text`]), which is also its
//! canonical encoding, so decode followed by encode is the identity. A tensor's frame is never implicit: the only
//! constructor takes an [`AxisFrame`], which has no default, so a tensor without a frame does not construct (E0061):
//!
//! ```compile_fail,E0061
//! use fchem_claim::slot::{MaterialSymmetry, SlotSemantics, TensorOrder, TensorSpec};
//! let k = TensorSpec::new(TensorOrder::Second, MaterialSymmetry::Orthotropic, SlotSemantics::Scalar);
//! ```
//!
//! and a component of `Tensor` refuses `FCHEM-RUNG-SLOT-SEMANTICS` (§12.2 "never Tensor"). Members of the record enums
//! are exactly the ones the §12.2 sketch lists (BD-048.01 [U] default).

use crate::refs::MobileSpeciesInventoryRef;
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::{Decoder, Encoder, Field, Id};
use fs_qty::semantic::{
    AngleDomain, AttenuationConvention, CompositionBasis, FrequencyConvention, HardnessScale,
    MoistureBasis, QuantityKind, StrainBasis, StrainComponent,
};
use std::collections::BTreeSet;
use std::fmt;

/// Longest accepted `SlotId`, in bytes.
pub const MAX_SLOT_ID_BYTES: usize = 256;

// ---------------------------------------------------------------------------------------------------------------
// SlotId

/// `"<consumer-crate>::<law>::<parameter>"` (§12.2). Built only by [`SlotId::parse`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotId(String);

/// Why a text is not a `SlotId`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotIdError {
    /// Fewer than three `::`-separated segments (crate, law, parameter).
    MissingSegment,
    /// An empty segment (`a::::b::c`, a leading or a trailing `::`).
    EmptySegment,
    /// A stray `:` inside a segment (`a:::b::c`).
    ExtraSeparator,
    /// A character outside the segment's alphabet, or a segment not starting with a letter.
    BadCharacter,
    /// More than [`MAX_SLOT_ID_BYTES`] bytes.
    TooLong,
}

impl fmt::Display for SlotIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingSegment => {
                "missing segment: a slot id is <consumer-crate>::<law>::<parameter>"
            }
            Self::EmptySegment => "empty segment",
            Self::ExtraSeparator => "extra separator: a stray ':' inside a segment",
            Self::BadCharacter => "bad character in a segment",
            Self::TooLong => "longer than 256 bytes",
        })
    }
}

fn crate_segment(s: &str) -> bool {
    s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn law_segment(s: &str) -> bool {
    s.as_bytes()[0].is_ascii_alphabetic()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn parameter_segment(s: &str) -> bool {
    s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Split `text` into `::` segments, refusing an empty segment or a stray `:`.
pub(crate) fn path_segments(text: &str) -> std::result::Result<Vec<&str>, SlotIdError> {
    let parts: Vec<&str> = text.split("::").collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(SlotIdError::EmptySegment);
    }
    if parts.iter().any(|p| p.contains(':')) {
        return Err(SlotIdError::ExtraSeparator);
    }
    Ok(parts)
}

/// `<crate>::<law path>`: the consumer-law identity a `SlotId` and a `LawRef` share.
pub(crate) fn check_law_path(text: &str) -> std::result::Result<(), SlotIdError> {
    let parts = path_segments(text)?;
    if parts.len() < 2 {
        return Err(SlotIdError::MissingSegment);
    }
    if !crate_segment(parts[0]) || !parts[1..].iter().all(|p| law_segment(p)) {
        return Err(SlotIdError::BadCharacter);
    }
    Ok(())
}

impl SlotId {
    /// Parse `"<consumer-crate>::<law>::<parameter>"`.
    pub fn parse(text: &str) -> std::result::Result<Self, SlotIdError> {
        if text.len() > MAX_SLOT_ID_BYTES {
            return Err(SlotIdError::TooLong);
        }
        let parts = path_segments(text)?;
        if parts.len() < 3 {
            return Err(SlotIdError::MissingSegment);
        }
        let last = parts.len() - 1;
        let ok = crate_segment(parts[0])
            && parts[1..last].iter().all(|p| law_segment(p))
            && parameter_segment(parts[last]);
        if !ok {
            return Err(SlotIdError::BadCharacter);
        }
        Ok(Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The consuming crate (first segment).
    pub fn consumer_crate(&self) -> &str {
        self.0.split("::").next().unwrap_or_default()
    }

    /// `<consumer-crate>::<law>`: everything before the parameter.
    pub fn law(&self) -> &str {
        self.0.rsplit_once("::").map_or("", |(law, _)| law)
    }

    /// The law's parameter (last segment).
    pub fn parameter(&self) -> &str {
        self.0.rsplit_once("::").map_or("", |(_, p)| p)
    }
}

impl fmt::Display for SlotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub(crate) fn slot_id_refusal(text: &str, error: SlotIdError) -> Refusal {
    Refusal::malformed(&format!("slot id {text:?}: {error}"))
}

impl Field for SlotId {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(self.0.as_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let text: String = String::decode_payload(decoder)?;
        SlotId::parse(&text)
            .map_err(|e| fchem_elements::codec::malformed(&format!("slot id {text:?}: {e}")))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Record vocabularies (exactly the §12.2 sketch's members).

text_enum!(
    /// What a mechanical number measures (§12.2).
    Measure {
        Shear => "shear",
        Young => "young",
        Bulk => "bulk",
        Uniaxial => "uniaxial",
        Biaxial => "biaxial",
    }
);

text_enum!(
    /// The deformation mode of a mechanical measure (§12.2).
    DeformationMode {
        Shear => "shear",
        Tension => "tension",
        Compression => "compression",
        Torsion => "torsion",
        Flexure => "flexure",
    }
);

text_enum!(
    /// Reference (dry, unswollen) or current volume (§12.2).
    VolumeBasis {
        Reference => "reference",
        Current => "current",
    }
);

text_enum!(
    /// Which network contribution a modulus carries (§12.2).
    Contribution {
        /// The permanent network.
        Permanent => "permanent",
        /// Temporary (relaxing) contributions.
        Temporary => "temporary",
        Total => "total",
    }
);

text_enum!(
    /// What a diffusivity is (§12.2, S03).
    DiffusionKind {
        SelfTracer => "self-tracer",
        MaxwellStefan => "maxwell-stefan",
        Onsager => "onsager",
        FickMutual => "fick-mutual",
    }
);

text_enum!(
    /// The reference frame of a diffusive flux (§12.2).
    FluxFrame {
        Volume => "volume",
        Mass => "mass",
        Molar => "molar",
        /// Polymer- (network-) fixed.
        Polymer => "polymer",
    }
);

text_enum!(
    /// The concentration basis of a diffusivity (§12.2).
    ConcentrationBasis {
        /// kg/m³ of current volume.
        MassPerCurrentVolume => "mass-per-current-volume",
        MassFraction => "mass-fraction",
        VolumeFraction => "volume-fraction",
        /// mol/m³ of current volume; no molecular-weight conversion is implied.
        MolesPerCurrentVolume => "moles-per-current-volume",
    }
);

text_enum!(
    /// A tensor's order (§12.2): second (k_ij) or fourth (C_ijkl, Voigt 6×6).
    TensorOrder {
        Second => "second",
        Fourth => "fourth",
    }
);

text_enum!(
    /// A frame axis, for a transversely isotropic symmetry axis.
    FrameAxis {
        E1 => "e1",
        E2 => "e2",
        E3 => "e3",
    }
);

/// A material symmetry (§12.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MaterialSymmetry {
    Isotropic,
    TransverselyIsotropic { axis: FrameAxis },
    Orthotropic,
}

// ---------------------------------------------------------------------------------------------------------------
// Validated scalars and labels.

/// A finite number above zero.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Positive(f64);

impl Positive {
    pub fn new(value: f64) -> Option<Self> {
        (value.is_finite() && value > 0.0).then_some(Self(value))
    }

    pub const fn get(self) -> f64 {
        self.0
    }
}

/// A closed band `lo ≤ hi` of positive numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    lo: Positive,
    hi: Positive,
}

impl Band {
    pub fn new(lo: f64, hi: f64) -> Option<Self> {
        let (lo, hi) = (Positive::new(lo)?, Positive::new(hi)?);
        (lo.get() <= hi.get()).then_some(Self { lo, hi })
    }

    pub const fn lo(self) -> f64 {
        self.lo.0
    }

    pub const fn hi(self) -> f64 {
        self.hi.0
    }
}

/// A closed interval of fractions, `0 ≤ lo ≤ hi ≤ 1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FractionInterval {
    lo: f64,
    hi: f64,
}

/// `-0.0` as `0.0`: the two compare equal, so they must share one canonical text (`"0"`, never `"-0"`).
fn unsigned_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

impl FractionInterval {
    pub fn new(lo: f64, hi: f64) -> Option<Self> {
        let ok = lo.is_finite() && hi.is_finite() && 0.0 <= lo && lo <= hi && hi <= 1.0;
        ok.then(|| Self {
            lo: unsigned_zero(lo),
            hi: unsigned_zero(hi),
        })
    }

    pub const fn lo(self) -> f64 {
        self.lo
    }

    pub const fn hi(self) -> f64 {
        self.hi
    }
}

/// A declared record label: 1 to 128 bytes of `[A-Za-z0-9_.:-]`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Label(String);

impl Label {
    pub fn new(text: &str) -> Option<Self> {
        let ok = !text.is_empty()
            && text.len() <= 128
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'-'));
        ok.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A validity or dependence axis (`T`, `c`, `state`, `method`, `omega`, `RH`, `cure_state`, ...): 1 to 64 bytes of
/// `[A-Za-z0-9_]`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AxisId(String);

impl AxisId {
    pub fn new(text: &str) -> Option<Self> {
        let ok = !text.is_empty()
            && text.len() <= 64
            && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        ok.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The frame a tensor is expressed in: the `Layer.orientation` frame (§31.1), by its declared identity. There is no
/// default and no implicit frame.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AxisFrame(Label);

impl AxisFrame {
    pub fn new(frame: &str) -> Option<Self> {
        Label::new(frame).map(Self)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Records (§12.2 sketch).

/// An incremental modulus about a predeformed state (R6X review, S02): the predeformation F₀, the prestress and the
/// incremental constraint, each by its declared record label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prestate {
    pub predeformation: Label,
    pub prestress: Label,
    pub constraint: Label,
}

/// The response limit of a mechanical measure (§12.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResponseLimit {
    /// t → ∞, ω → 0.
    Equilibrium,
    /// A plateau over an angular-frequency band (rad/s) at a temperature (K).
    Plateau {
        omega: Band,
        temperature_k: Positive,
    },
    /// At one angular frequency (rad/s).
    AtFrequency {
        omega: Positive,
    },
    /// At one time (s).
    AtTime {
        t_s: Positive,
    },
    Instantaneous,
}

/// What a mechanical number is (§12.2): measure, mode, volume basis, prestate, response limit and contribution.
#[derive(Clone, Debug, PartialEq)]
pub struct MechanicalMeasure {
    pub measure: Measure,
    pub mode: DeformationMode,
    pub volume_basis: VolumeBasis,
    pub prestate: Option<Prestate>,
    pub limit: ResponseLimit,
    pub contribution: Contribution,
}

/// What a diffusivity is (§12.2, S03): kind, flux frame, concentration basis and its dependence, D(T, c, state),
/// never only D(T). Built only by [`DiffusionSpec::new`].
#[derive(Clone, Debug, PartialEq)]
pub struct DiffusionSpec {
    kind: DiffusionKind,
    frame: FluxFrame,
    basis: ConcentrationBasis,
    dependence: Vec<AxisId>,
}

/// The axes every diffusivity depends on (§12.2: D(T, c, state)).
pub const DIFFUSION_DEPENDENCE: [&str; 3] = ["T", "c", "state"];

fn semantics_refusal(reason: String) -> Refusal {
    Refusal::new(
        RefusalCode::SlotSemantics,
        reason,
        "Declare the slot's physical semantics as §12.2 types them (a tensor with its frame and a non-tensor \
         component; a diffusivity as D(T, c, state) with its kind, frame and basis), or fill it through a registered \
         §12.3 conversion; equal units never make two quantities interchangeable (INV-RUNG-50).",
    )
}

impl DiffusionSpec {
    /// Refuses `FCHEM-RUNG-SLOT-SEMANTICS` for a repeated axis or a dependence without all of `T`, `c` and `state`.
    pub fn new(
        kind: DiffusionKind,
        frame: FluxFrame,
        basis: ConcentrationBasis,
        dependence: Vec<AxisId>,
    ) -> Result<Self> {
        let unique: BTreeSet<&AxisId> = dependence.iter().collect();
        if unique.len() != dependence.len() {
            return Err(semantics_refusal(
                "a diffusivity's dependence repeats an axis".into(),
            ));
        }
        let missing: Vec<&str> = DIFFUSION_DEPENDENCE
            .into_iter()
            .filter(|axis| !dependence.iter().any(|d| d.as_str() == *axis))
            .collect();
        if !missing.is_empty() {
            return Err(semantics_refusal(format!(
                "a diffusivity depends on T, c and state (§12.2: D(T, c, state), never only D(T)); missing {missing:?}"
            )));
        }
        let mut dependence = dependence;
        dependence.sort();
        Ok(Self {
            kind,
            frame,
            basis,
            dependence,
        })
    }

    pub const fn kind(&self) -> DiffusionKind {
        self.kind
    }

    pub const fn frame(&self) -> FluxFrame {
        self.frame
    }

    pub const fn basis(&self) -> ConcentrationBasis {
        self.basis
    }

    /// The dependence axes, sorted.
    pub fn dependence(&self) -> &[AxisId] {
        &self.dependence
    }
}

/// A migration source (§12.2, S04): a species-resolved inventory, never a scalar total. The chemical sol total, when
/// known, is a constraint on the inventory, not the source.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceSpec {
    pub inventory: MobileSpeciesInventoryRef,
    pub chemical_sol_total: Option<FractionInterval>,
}

/// A tensor slot (§12.2, S13): order, frame (never implicit), symmetry and per-component semantics (never `Tensor`).
/// Built only by [`TensorSpec::new`].
#[derive(Clone, Debug, PartialEq)]
pub struct TensorSpec {
    order: TensorOrder,
    frame: AxisFrame,
    symmetry: MaterialSymmetry,
    component: Box<SlotSemantics>,
}

impl TensorSpec {
    /// Refuses `FCHEM-RUNG-SLOT-SEMANTICS` when `component` is itself a `Tensor`.
    pub fn new(
        order: TensorOrder,
        frame: AxisFrame,
        symmetry: MaterialSymmetry,
        component: SlotSemantics,
    ) -> Result<Self> {
        if matches!(component, SlotSemantics::Tensor(_)) {
            return Err(semantics_refusal(
                "a tensor's component semantics is Scalar (k) or Mechanical (C), never Tensor (§12.2, S13)".into(),
            ));
        }
        Ok(Self {
            order,
            frame,
            symmetry,
            component: Box::new(component),
        })
    }

    pub const fn order(&self) -> TensorOrder {
        self.order
    }

    pub fn frame(&self) -> &AxisFrame {
        &self.frame
    }

    pub const fn symmetry(&self) -> MaterialSymmetry {
        self.symmetry
    }

    pub fn component(&self) -> &SlotSemantics {
        &self.component
    }
}

/// What physical object a slot's number is (§12.2; the slot-level instance of §6.0's quantity semantics). Units
/// alone never decide it.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotSemantics {
    Mechanical(MechanicalMeasure),
    /// S03.
    Diffusion(DiffusionSpec),
    /// S04: a species-resolved inventory, never a scalar total.
    Source(SourceSpec),
    /// S13: an oriented layer's k or stiffness; frame mandatory.
    Tensor(TensorSpec),
    /// No further semantics: a temperature, a mass fraction, a rate.
    Scalar,
}

impl SlotSemantics {
    /// The variant's name.
    pub const fn variant(&self) -> &'static str {
        match self {
            Self::Mechanical(_) => "mechanical",
            Self::Diffusion(_) => "diffusion",
            Self::Source(_) => "source",
            Self::Tensor(_) => "tensor",
            Self::Scalar => "scalar",
        }
    }

    /// The canonical text form (also the canonical encoding's payload).
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        write_semantics(self, &mut out);
        out
    }

    /// Parse a text form. Malformed text refuses with the codec's code; a well-formed record §12.2 forbids refuses
    /// `FCHEM-RUNG-SLOT-SEMANTICS`.
    pub fn parse_text(text: &str) -> Result<Self> {
        let mut cursor = Cursor { text, pos: 0 };
        let value = cursor.semantics(0)?;
        if cursor.pos != text.len() {
            return Err(cursor.error("trailing text"));
        }
        Ok(value)
    }
}

impl fmt::Display for SlotSemantics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_text())
    }
}

/// The canonical encoding: the canonical text, framed. A decode refuses any non-canonical spelling.
impl Field for SlotSemantics {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(self.to_text().as_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let text = String::decode_payload(decoder)?;
        let value = SlotSemantics::parse_text(&text)
            .map_err(|r| fchem_elements::codec::malformed(&r.reason))?;
        if value.to_text() != text {
            return Err(fchem_elements::codec::malformed(
                "slot semantics text is not canonical",
            ));
        }
        Ok(value)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Canonical text form.
//
// semantics := scalar | mechanical(...) | diffusion(...) | source(...) | tensor(...)
// mechanical(measure=M,mode=D,volume_basis=V,prestate=P,limit=L,contribution=C)
//   P := none | prestate(predeformation=LABEL,prestress=LABEL,constraint=LABEL)
//   L := equilibrium | instantaneous | plateau(omega=N..N,temperature_k=N) | at-frequency(omega=N) | at-time(t_s=N)
// diffusion(kind=K,frame=F,basis=B,dependence=AXIS|AXIS|...)
// source(inventory=fchem:mobile-species-inventory:HEX64,sol_total=none|N..N)
// tensor(order=O,frame=LABEL,symmetry=S,component=semantics)
//   S := isotropic | orthotropic | transversely-isotropic(axis=e1|e2|e3)
// Numbers are written with Rust's shortest round-trip `f64` formatting.

fn write_semantics(s: &SlotSemantics, out: &mut String) {
    match s {
        SlotSemantics::Scalar => out.push_str("scalar"),
        SlotSemantics::Mechanical(m) => {
            out.push_str("mechanical(measure=");
            out.push_str(m.measure.as_str());
            out.push_str(",mode=");
            out.push_str(m.mode.as_str());
            out.push_str(",volume_basis=");
            out.push_str(m.volume_basis.as_str());
            out.push_str(",prestate=");
            match &m.prestate {
                None => out.push_str("none"),
                Some(p) => {
                    out.push_str("prestate(predeformation=");
                    out.push_str(p.predeformation.as_str());
                    out.push_str(",prestress=");
                    out.push_str(p.prestress.as_str());
                    out.push_str(",constraint=");
                    out.push_str(p.constraint.as_str());
                    out.push(')');
                }
            }
            out.push_str(",limit=");
            match m.limit {
                ResponseLimit::Equilibrium => out.push_str("equilibrium"),
                ResponseLimit::Instantaneous => out.push_str("instantaneous"),
                ResponseLimit::Plateau {
                    omega,
                    temperature_k,
                } => out.push_str(&format!(
                    "plateau(omega={}..{},temperature_k={})",
                    omega.lo(),
                    omega.hi(),
                    temperature_k.get()
                )),
                ResponseLimit::AtFrequency { omega } => {
                    out.push_str(&format!("at-frequency(omega={})", omega.get()));
                }
                ResponseLimit::AtTime { t_s } => {
                    out.push_str(&format!("at-time(t_s={})", t_s.get()));
                }
            }
            out.push_str(",contribution=");
            out.push_str(m.contribution.as_str());
            out.push(')');
        }
        SlotSemantics::Diffusion(d) => {
            let axes: Vec<&str> = d.dependence.iter().map(AxisId::as_str).collect();
            out.push_str(&format!(
                "diffusion(kind={},frame={},basis={},dependence={})",
                d.kind.as_str(),
                d.frame.as_str(),
                d.basis.as_str(),
                axes.join("|")
            ));
        }
        SlotSemantics::Source(s) => {
            out.push_str("source(inventory=");
            out.push_str(&s.inventory.display());
            out.push_str(",sol_total=");
            match s.chemical_sol_total {
                None => out.push_str("none"),
                Some(i) => out.push_str(&format!("{}..{}", i.lo(), i.hi())),
            }
            out.push(')');
        }
        SlotSemantics::Tensor(t) => {
            out.push_str("tensor(order=");
            out.push_str(t.order.as_str());
            out.push_str(",frame=");
            out.push_str(t.frame.as_str());
            out.push_str(",symmetry=");
            match t.symmetry {
                MaterialSymmetry::Isotropic => out.push_str("isotropic"),
                MaterialSymmetry::Orthotropic => out.push_str("orthotropic"),
                MaterialSymmetry::TransverselyIsotropic { axis } => {
                    out.push_str("transversely-isotropic(axis=");
                    out.push_str(axis.as_str());
                    out.push(')');
                }
            }
            out.push_str(",component=");
            write_semantics(&t.component, out);
            out.push(')');
        }
    }
}

/// Nesting deeper than this refuses (a tensor's component is never a tensor, so two levels suffice).
const MAX_DEPTH: usize = 4;

struct Cursor<'a> {
    text: &'a str,
    pos: usize,
}

impl Cursor<'_> {
    fn error(&self, what: &str) -> Refusal {
        Refusal::malformed(&format!(
            "slot semantics {:?} at byte {}: {what}",
            self.text, self.pos
        ))
    }

    fn rest(&self) -> &str {
        &self.text[self.pos..]
    }

    fn expect(&mut self, literal: &str) -> Result<()> {
        if self.rest().starts_with(literal) {
            self.pos += literal.len();
            Ok(())
        } else {
            Err(self.error(&format!("expected {literal:?}")))
        }
    }

    /// A head word: `[a-z-]+`.
    fn word(&mut self) -> &str {
        let start = self.pos;
        let len = self
            .rest()
            .bytes()
            .take_while(|b| b.is_ascii_lowercase() || *b == b'-')
            .count();
        self.pos += len;
        &self.text[start..start + len]
    }

    /// Everything up to the next `,` or `)`.
    fn token(&mut self) -> &str {
        let start = self.pos;
        let len = self
            .rest()
            .bytes()
            .take_while(|b| *b != b',' && *b != b')')
            .count();
        self.pos += len;
        &self.text[start..start + len]
    }

    fn field(&mut self, key: &str, first: bool) -> Result<()> {
        if !first {
            self.expect(",")?;
        }
        self.expect(key)?;
        self.expect("=")
    }

    fn vocabulary<T>(&mut self, what: &str, parse: fn(&str) -> Option<T>) -> Result<T> {
        let at = self.pos;
        let token = self.token().to_owned();
        parse(&token).ok_or_else(|| {
            self.pos = at;
            self.error(&format!("{token:?} is not a {what}"))
        })
    }

    fn number(&mut self, text: &str) -> Result<Positive> {
        text.parse::<f64>()
            .ok()
            .and_then(Positive::new)
            .ok_or_else(|| self.error(&format!("{text:?} is not a finite positive number")))
    }

    fn label(&mut self) -> Result<Label> {
        let token = self.token().to_owned();
        Label::new(&token).ok_or_else(|| self.error(&format!("{token:?} is not a label")))
    }

    fn semantics(&mut self, depth: usize) -> Result<SlotSemantics> {
        if depth > MAX_DEPTH {
            return Err(self.error("nested too deeply"));
        }
        let head = self.word().to_owned();
        match head.as_str() {
            "scalar" => Ok(SlotSemantics::Scalar),
            "mechanical" => self.mechanical().map(SlotSemantics::Mechanical),
            "diffusion" => self.diffusion().map(SlotSemantics::Diffusion),
            "source" => self.source().map(SlotSemantics::Source),
            "tensor" => self.tensor(depth).map(SlotSemantics::Tensor),
            other => Err(self.error(&format!("{other:?} is not a slot semantics"))),
        }
    }

    fn mechanical(&mut self) -> Result<MechanicalMeasure> {
        self.expect("(")?;
        self.field("measure", true)?;
        let measure = self.vocabulary("measure", Measure::parse)?;
        self.field("mode", false)?;
        let mode = self.vocabulary("deformation mode", DeformationMode::parse)?;
        self.field("volume_basis", false)?;
        let volume_basis = self.vocabulary("volume basis", VolumeBasis::parse)?;
        self.field("prestate", false)?;
        let prestate = if self.rest().starts_with("none") {
            self.expect("none")?;
            None
        } else {
            self.expect("prestate(")?;
            self.field("predeformation", true)?;
            let predeformation = self.label()?;
            self.field("prestress", false)?;
            let prestress = self.label()?;
            self.field("constraint", false)?;
            let constraint = self.label()?;
            self.expect(")")?;
            Some(Prestate {
                predeformation,
                prestress,
                constraint,
            })
        };
        self.field("limit", false)?;
        let limit = self.limit()?;
        self.field("contribution", false)?;
        let contribution = self.vocabulary("contribution", Contribution::parse)?;
        self.expect(")")?;
        Ok(MechanicalMeasure {
            measure,
            mode,
            volume_basis,
            prestate,
            limit,
            contribution,
        })
    }

    fn limit(&mut self) -> Result<ResponseLimit> {
        let head = self.word().to_owned();
        match head.as_str() {
            "equilibrium" => Ok(ResponseLimit::Equilibrium),
            "instantaneous" => Ok(ResponseLimit::Instantaneous),
            "plateau" => {
                self.expect("(")?;
                self.field("omega", true)?;
                let omega = self.band()?;
                self.field("temperature_k", false)?;
                let t = self.token().to_owned();
                let temperature_k = self.number(&t)?;
                self.expect(")")?;
                Ok(ResponseLimit::Plateau {
                    omega,
                    temperature_k,
                })
            }
            "at-frequency" => {
                self.expect("(")?;
                self.field("omega", true)?;
                let t = self.token().to_owned();
                let omega = self.number(&t)?;
                self.expect(")")?;
                Ok(ResponseLimit::AtFrequency { omega })
            }
            "at-time" => {
                self.expect("(")?;
                self.field("t_s", true)?;
                let t = self.token().to_owned();
                let t_s = self.number(&t)?;
                self.expect(")")?;
                Ok(ResponseLimit::AtTime { t_s })
            }
            other => Err(self.error(&format!("{other:?} is not a response limit"))),
        }
    }

    fn band(&mut self) -> Result<Band> {
        let token = self.token().to_owned();
        let (lo, hi) = token
            .split_once("..")
            .ok_or_else(|| self.error(&format!("{token:?} is not a band lo..hi")))?;
        let (lo, hi) = (self.number(lo)?, self.number(hi)?);
        Band::new(lo.get(), hi.get()).ok_or_else(|| self.error("a band needs lo <= hi"))
    }

    fn diffusion(&mut self) -> Result<DiffusionSpec> {
        self.expect("(")?;
        self.field("kind", true)?;
        let kind = self.vocabulary("diffusion kind", DiffusionKind::parse)?;
        self.field("frame", false)?;
        let frame = self.vocabulary("flux frame", FluxFrame::parse)?;
        self.field("basis", false)?;
        let basis = self.vocabulary("concentration basis", ConcentrationBasis::parse)?;
        self.field("dependence", false)?;
        let token = self.token().to_owned();
        let mut dependence = Vec::new();
        for axis in token.split('|') {
            dependence.push(
                AxisId::new(axis)
                    .ok_or_else(|| self.error(&format!("{axis:?} is not an axis id")))?,
            );
        }
        self.expect(")")?;
        DiffusionSpec::new(kind, frame, basis, dependence)
    }

    fn source(&mut self) -> Result<SourceSpec> {
        self.expect("(")?;
        self.field("inventory", true)?;
        let token = self.token().to_owned();
        let inventory = Id::from_display(&token)
            .map(MobileSpeciesInventoryRef::from_id)
            .map_err(|_| self.error(&format!("{token:?} is not a mobile-species inventory id")))?;
        self.field("sol_total", false)?;
        let token = self.token().to_owned();
        let chemical_sol_total = if token == "none" {
            None
        } else {
            let parsed = token
                .split_once("..")
                .and_then(|(lo, hi)| FractionInterval::new(lo.parse().ok()?, hi.parse().ok()?));
            Some(parsed.ok_or_else(|| {
                self.error(&format!(
                    "{token:?} is not none or a fraction interval lo..hi"
                ))
            })?)
        };
        self.expect(")")?;
        Ok(SourceSpec {
            inventory,
            chemical_sol_total,
        })
    }

    fn tensor(&mut self, depth: usize) -> Result<TensorSpec> {
        self.expect("(")?;
        self.field("order", true)?;
        let order = self.vocabulary("tensor order", TensorOrder::parse)?;
        self.field("frame", false)?;
        let frame = AxisFrame(self.label()?);
        self.field("symmetry", false)?;
        let head = self.word().to_owned();
        let symmetry = match head.as_str() {
            "isotropic" => MaterialSymmetry::Isotropic,
            "orthotropic" => MaterialSymmetry::Orthotropic,
            "transversely-isotropic" => {
                self.expect("(")?;
                self.field("axis", true)?;
                let axis = self.vocabulary("frame axis", FrameAxis::parse)?;
                self.expect(")")?;
                MaterialSymmetry::TransverselyIsotropic { axis }
            }
            other => return Err(self.error(&format!("{other:?} is not a material symmetry"))),
        };
        self.field("component", false)?;
        let component = self.semantics(depth + 1)?;
        self.expect(")")?;
        TensorSpec::new(order, frame, symmetry, component)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// fs-qty quantity kinds by name.

/// Every `fs_qty::QuantityKind` at the pinned FrankenSim rev.
pub const QUANTITY_KINDS: [QuantityKind; 42] = [
    QuantityKind::AbsoluteTemperature,
    QuantityKind::TemperatureDifference,
    QuantityKind::Angle(AngleDomain::Mechanical),
    QuantityKind::Angle(AngleDomain::Electrical),
    QuantityKind::AngularVelocity(AngleDomain::Mechanical),
    QuantityKind::AngularVelocity(AngleDomain::Electrical),
    QuantityKind::Torque,
    QuantityKind::Energy,
    QuantityKind::Pressure,
    QuantityKind::Stress,
    QuantityKind::Strain {
        basis: StrainBasis::Tensor,
        component: StrainComponent::Normal,
    },
    QuantityKind::Strain {
        basis: StrainBasis::Tensor,
        component: StrainComponent::Shear,
    },
    QuantityKind::Strain {
        basis: StrainBasis::Engineering,
        component: StrainComponent::Normal,
    },
    QuantityKind::Strain {
        basis: StrainBasis::Engineering,
        component: StrainComponent::Shear,
    },
    QuantityKind::Composition(CompositionBasis::MassFraction),
    QuantityKind::Composition(CompositionBasis::MoleFraction),
    QuantityKind::Composition(CompositionBasis::VolumeFraction),
    QuantityKind::Mass,
    QuantityKind::Amount,
    QuantityKind::MolarMass,
    QuantityKind::MassConcentration,
    QuantityKind::AmountConcentration,
    QuantityKind::Entropy,
    QuantityKind::HeatCapacity,
    QuantityKind::AcousticPressure,
    QuantityKind::AcousticPower,
    QuantityKind::Frequency(FrequencyConvention::Cyclic),
    QuantityKind::Frequency(FrequencyConvention::Angular),
    QuantityKind::Moisture(MoistureBasis::DryMass),
    QuantityKind::Moisture(MoistureBasis::WetMass),
    QuantityKind::Moisture(MoistureBasis::RelativeHumidity),
    QuantityKind::Hardness(HardnessScale::RockwellC),
    QuantityKind::Hardness(HardnessScale::Vickers),
    QuantityKind::Hardness(HardnessScale::Brinell),
    QuantityKind::Hardness(HardnessScale::ShoreA),
    QuantityKind::Hardness(HardnessScale::ShoreD),
    QuantityKind::IndentationHardness,
    QuantityKind::Attenuation(AttenuationConvention::AmplitudeNepersPerMetre),
    QuantityKind::Attenuation(AttenuationConvention::PowerNepersPerMetre),
    QuantityKind::Attenuation(AttenuationConvention::DecibelsPerMetre),
    QuantityKind::ThermalConductivity,
    QuantityKind::OpticalExtinctionCoefficient,
];

/// The registry spelling of a quantity kind. Kinds with an fs-qty material-convention name keep that name (a unit test
/// checks the two agree); the match is exhaustive, so an upstream kind added at a later pin must be spelled here first.
pub fn quantity_kind_name(kind: QuantityKind) -> &'static str {
    match kind {
        QuantityKind::AbsoluteTemperature => "absolute-temperature",
        QuantityKind::TemperatureDifference => "temperature-difference",
        QuantityKind::Angle(AngleDomain::Mechanical) => "angle-mechanical",
        QuantityKind::Angle(AngleDomain::Electrical) => "angle-electrical",
        QuantityKind::AngularVelocity(AngleDomain::Mechanical) => "angular-velocity-mechanical",
        QuantityKind::AngularVelocity(AngleDomain::Electrical) => "angular-velocity-electrical",
        QuantityKind::Torque => "torque",
        QuantityKind::Energy => "energy",
        QuantityKind::Pressure => "pressure",
        QuantityKind::Stress => "stress",
        QuantityKind::Strain { basis, component } => match (basis, component) {
            (StrainBasis::Tensor, StrainComponent::Normal) => "strain-tensor-normal",
            (StrainBasis::Tensor, StrainComponent::Shear) => "strain-tensor-shear",
            (StrainBasis::Engineering, StrainComponent::Normal) => "strain-engineering-normal",
            (StrainBasis::Engineering, StrainComponent::Shear) => "strain-engineering-shear",
        },
        QuantityKind::Composition(CompositionBasis::MassFraction) => "composition-mass-fraction",
        QuantityKind::Composition(CompositionBasis::MoleFraction) => "composition-mole-fraction",
        QuantityKind::Composition(CompositionBasis::VolumeFraction) => {
            "composition-volume-fraction"
        }
        QuantityKind::Mass => "mass",
        QuantityKind::Amount => "amount",
        QuantityKind::MolarMass => "molar-mass",
        QuantityKind::MassConcentration => "mass-concentration",
        QuantityKind::AmountConcentration => "amount-concentration",
        QuantityKind::Entropy => "entropy",
        QuantityKind::HeatCapacity => "heat-capacity",
        QuantityKind::AcousticPressure => "acoustic-pressure",
        QuantityKind::AcousticPower => "acoustic-power",
        QuantityKind::Frequency(FrequencyConvention::Cyclic) => "cyclic-frequency",
        QuantityKind::Frequency(FrequencyConvention::Angular) => "angular-frequency",
        QuantityKind::Moisture(MoistureBasis::DryMass) => "moisture-dry-mass",
        QuantityKind::Moisture(MoistureBasis::WetMass) => "moisture-wet-mass",
        QuantityKind::Moisture(MoistureBasis::RelativeHumidity) => "relative-humidity",
        QuantityKind::Hardness(HardnessScale::RockwellC) => "hardness-rockwell-c",
        QuantityKind::Hardness(HardnessScale::Vickers) => "hardness-vickers",
        QuantityKind::Hardness(HardnessScale::Brinell) => "hardness-brinell",
        QuantityKind::Hardness(HardnessScale::ShoreA) => "hardness-shore-a",
        QuantityKind::Hardness(HardnessScale::ShoreD) => "hardness-shore-d",
        QuantityKind::IndentationHardness => "indentation-hardness",
        QuantityKind::Attenuation(AttenuationConvention::AmplitudeNepersPerMetre) => {
            "attenuation-amplitude-np-per-m"
        }
        QuantityKind::Attenuation(AttenuationConvention::PowerNepersPerMetre) => {
            "attenuation-power-np-per-m"
        }
        QuantityKind::Attenuation(AttenuationConvention::DecibelsPerMetre) => {
            "attenuation-db-per-m"
        }
        QuantityKind::ThermalConductivity => "thermal-conductivity",
        QuantityKind::OpticalExtinctionCoefficient => "optical-extinction-coefficient",
    }
}

/// The quantity kind spelled `name`, or `None`.
pub fn parse_quantity_kind(name: &str) -> Option<QuantityKind> {
    QUANTITY_KINDS
        .into_iter()
        .find(|k| quantity_kind_name(*k) == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Honest: §12.2's slot ids parse, with module segments in the law. Planted: each malformed shape is refused
    /// with its own typed error, and the refusal it becomes is the codec's malformed code (no §29.6 code names a
    /// malformed `SlotId`). Green does NOT prove that the named law exists (the registry and G-RUNG-09 check that).
    #[test]
    fn slot_id_parses_section_12_2_ids_and_refuses_each_malformed_shape() {
        let id = SlotId::parse("fs-material::visco::TemperatureShift::reference_temperature")
            .expect("§12.2 id");
        assert_eq!(id.consumer_crate(), "fs-material");
        assert_eq!(id.law(), "fs-material::visco::TemperatureShift");
        assert_eq!(id.parameter(), "reference_temperature");
        SlotId::parse("fchem-laws::Arrhenius::activation_energy").expect("three segments");
        let cases = [
            (
                "fs-material::reference_temperature",
                SlotIdError::MissingSegment,
            ),
            ("fs-material::::Law::p", SlotIdError::EmptySegment),
            ("::fs-material::Law::p", SlotIdError::EmptySegment),
            ("fs-material::Law::p::", SlotIdError::EmptySegment),
            ("fs-material:::Law::p", SlotIdError::ExtraSeparator),
            ("fs-material::La:w::p", SlotIdError::ExtraSeparator),
            ("FS-material::Law::p", SlotIdError::BadCharacter),
            ("fs-material::Law::Param", SlotIdError::BadCharacter),
            ("fs-material::1Law::p", SlotIdError::BadCharacter),
            ("fs-material::La w::p", SlotIdError::BadCharacter),
        ];
        for (text, error) in cases {
            assert_eq!(SlotId::parse(text), Err(error), "{text}");
        }
        let long = format!("fs-material::Law::{}", "p".repeat(MAX_SLOT_ID_BYTES));
        assert_eq!(SlotId::parse(&long), Err(SlotIdError::TooLong));
        let refusal = slot_id_refusal("x", SlotIdError::MissingSegment);
        assert_eq!(refusal.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    }

    /// Planted: a diffusivity without T, c and state (only D(T)), a repeated axis, a tensor of tensors (built or
    /// parsed) refuse `FCHEM-RUNG-SLOT-SEMANTICS`; malformed text refuses with the codec code; out-of-range scalars
    /// and labels do not construct. Honest: a §12.2 plateau modulus has one canonical text that round-trips.
    #[test]
    fn records_refuse_what_section_12_2_forbids_and_keep_one_canonical_text() {
        let axis = |a: &str| AxisId::new(a).expect("axis");
        let only_t = DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Volume,
            ConcentrationBasis::MassFraction,
            vec![axis("T")],
        )
        .unwrap_err();
        assert_eq!(only_t.code, RefusalCode::SlotSemantics);
        assert_eq!(only_t.code.as_str(), "FCHEM-RUNG-SLOT-SEMANTICS");
        let repeated = DiffusionSpec::new(
            DiffusionKind::SelfTracer,
            FluxFrame::Polymer,
            ConcentrationBasis::VolumeFraction,
            vec![axis("T"), axis("c"), axis("state"), axis("T")],
        )
        .unwrap_err();
        assert_eq!(repeated.code, RefusalCode::SlotSemantics);
        let frame = AxisFrame::new("layer-1.orientation").expect("frame");
        let inner = TensorSpec::new(
            TensorOrder::Second,
            frame.clone(),
            MaterialSymmetry::Orthotropic,
            SlotSemantics::Scalar,
        )
        .expect("k tensor");
        let nested = TensorSpec::new(
            TensorOrder::Fourth,
            frame,
            MaterialSymmetry::Isotropic,
            SlotSemantics::Tensor(inner.clone()),
        )
        .unwrap_err();
        assert_eq!(nested.code, RefusalCode::SlotSemantics);
        let text = format!(
            "tensor(order=fourth,frame=f,symmetry=isotropic,component={})",
            SlotSemantics::Tensor(inner).to_text()
        );
        assert_eq!(
            SlotSemantics::parse_text(&text).unwrap_err().code,
            RefusalCode::SlotSemantics
        );
        for bad in [
            "",
            "scalar ",
            "vector",
            "mechanical(measure=shear)",
            "scalar(x)",
        ] {
            let refused = SlotSemantics::parse_text(bad).unwrap_err();
            assert_eq!(
                refused.code.as_str(),
                "FCHEM-ID-COMPOSITION-UNCLOSED",
                "{bad:?}"
            );
        }
        assert!(Positive::new(0.0).is_none() && Positive::new(f64::NAN).is_none());
        assert!(Positive::new(f64::INFINITY).is_none());
        assert!(Band::new(2.0, 1.0).is_none());
        assert!(
            FractionInterval::new(-0.1, 0.5).is_none() && FractionInterval::new(0.2, 1.1).is_none()
        );
        assert!(FractionInterval::new(0.6, 0.5).is_none());
        assert!(Label::new("").is_none() && Label::new("a b").is_none());
        assert!(AxisId::new("T-1").is_none() && AxisFrame::new("").is_none());

        let plateau = "mechanical(measure=shear,mode=shear,volume_basis=reference,prestate=none,\
                       limit=plateau(omega=0.1..10,temperature_k=298.15),contribution=permanent)";
        let parsed = SlotSemantics::parse_text(plateau).expect("§12.2 plateau modulus");
        assert_eq!(parsed.to_text(), plateau);
        assert_eq!(parsed.variant(), "mechanical");
    }

    /// Green proves every pinned fs-qty kind has one registry spelling that parses back, the spellings are unique,
    /// and fs-qty's material-convention names are kept verbatim.
    #[test]
    fn quantity_kind_names_are_unique_and_keep_fs_qty_spellings() {
        let mut seen = BTreeSet::new();
        for kind in QUANTITY_KINDS {
            let name = quantity_kind_name(kind);
            assert!(seen.insert(name), "{name} repeated");
            assert_eq!(parse_quantity_kind(name), Some(kind));
            if let Some(upstream) = kind.material_convention_name() {
                assert_eq!(name, upstream);
            }
        }
        assert_eq!(parse_quantity_kind("kelvin"), None);
    }

    /// Regression: a sol-total bound of `-0.0` compares equal to `0.0`, so it must not spell a second canonical text
    /// (`-0..0.5` beside `0..0.5`): two equal sources would otherwise carry two encodings, two registry digests and two
    /// `SlotClaim` ids. Green proves the interval stores `+0.0`, both spellings parse to one record with one text, and
    /// the canonical decode refuses the `-0` spelling.
    #[test]
    fn negative_zero_fraction_bounds_keep_one_canonical_text() {
        let inventory = MobileSpeciesInventoryRef::from_full_bytes([5; 32]);
        let source = |lo: f64, hi: f64| {
            SlotSemantics::Source(SourceSpec {
                inventory,
                chemical_sol_total: Some(FractionInterval::new(lo, hi).expect("interval")),
            })
        };
        let signed = FractionInterval::new(-0.0, -0.0).expect("interval");
        assert!(signed.lo().is_sign_positive() && signed.hi().is_sign_positive());
        let (minus, plus) = (source(-0.0, 0.5), source(0.0, 0.5));
        assert_eq!(minus, plus);
        assert_eq!(minus.to_text(), plus.to_text());
        assert!(plus.to_text().contains("sol_total=0..0.5"), "{plus}");
        let spelled = plus.to_text().replace("sol_total=0..", "sol_total=-0..");
        let parsed = SlotSemantics::parse_text(&spelled).expect("a -0 bound is a valid fraction");
        assert_eq!(parsed.to_text(), plus.to_text());
        let mut e = Encoder::new();
        e.str_field(&spelled);
        let bytes = e.finish();
        let mut d = Decoder::new(&bytes);
        assert!(
            d.field::<SlotSemantics>().is_err(),
            "the -0 spelling is not canonical"
        );
    }

    /// Green proves each `SlotSemantics` variant constructs, names itself and round-trips through its canonical
    /// text, and that a diffusivity's dependence is stored sorted, so its order never splits one record into two.
    #[test]
    fn each_variant_constructs_and_round_trips() {
        let axis = |a: &str| AxisId::new(a).expect("axis");
        let label = |a: &str| Label::new(a).expect("label");
        let mechanical = SlotSemantics::Mechanical(MechanicalMeasure {
            measure: Measure::Young,
            mode: DeformationMode::Tension,
            volume_basis: VolumeBasis::Current,
            prestate: Some(Prestate {
                predeformation: label("F0.stretch-1.2"),
                prestress: label("sigma0.none"),
                constraint: label("undrained"),
            }),
            limit: ResponseLimit::AtTime {
                t_s: Positive::new(10.0).expect("positive"),
            },
            contribution: Contribution::Total,
        });
        let diffusion = DiffusionSpec::new(
            DiffusionKind::MaxwellStefan,
            FluxFrame::Mass,
            ConcentrationBasis::MassPerCurrentVolume,
            vec![axis("state"), axis("c"), axis("T")],
        )
        .expect("diffusion");
        assert_eq!(
            diffusion
                .dependence()
                .iter()
                .map(AxisId::as_str)
                .collect::<Vec<_>>(),
            ["T", "c", "state"]
        );
        let source = SlotSemantics::Source(SourceSpec {
            inventory: MobileSpeciesInventoryRef::from_full_bytes([3; 32]),
            chemical_sol_total: FractionInterval::new(0.01, 0.05),
        });
        let tensor = SlotSemantics::Tensor(
            TensorSpec::new(
                TensorOrder::Fourth,
                AxisFrame::new("layer-2.orientation").expect("frame"),
                MaterialSymmetry::TransverselyIsotropic {
                    axis: FrameAxis::E3,
                },
                mechanical.clone(),
            )
            .expect("stiffness tensor"),
        );
        for (value, name) in [
            (SlotSemantics::Scalar, "scalar"),
            (mechanical, "mechanical"),
            (SlotSemantics::Diffusion(diffusion), "diffusion"),
            (source, "source"),
            (tensor, "tensor"),
        ] {
            assert_eq!(value.variant(), name);
            let text = value.to_text();
            assert_eq!(SlotSemantics::parse_text(&text).expect(&text), value);
        }
    }
}
