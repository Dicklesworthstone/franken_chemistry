//! The §45.5 numerical property product (BD-604.01; ADR-107; INV-SUB-12; OPEN-SUB-07: these types live in the
//! canonical-encoding module).
//!
//! Every public operation declares five independent properties: [`NumericalSemantics`], [`BoundProvenance`],
//! [`ReplayScope`], [`StochasticEstimand`] and [`Portability`]. Each composes by its own conservative rule: numerical
//! semantics by the weakest input (an enclosure survives floating arithmetic only through fs-ivl), bound provenance by
//! the weakest step, replay scope by the weakest owner, the stochastic estimand is declared per operation and never
//! inferred, and portability by intersection. Only [`ReplayScope`] is an order (it alone implements `Ord`); the other
//! two weakness relations are composition rules, not strengths (INV-SUB-12). No property is derived from another:
//! there is no conversion between them, and the §45.1 class mapping ([`DeterminismClass`]) yields a replay scope only.
//!
//! Model and domain validity remain the claim model's (§6, §7); nothing here implies them, mints a colour or grants a
//! use. The `Verified` bound rule and the declaration checks are in [`super::bound`].
//!
//! Each value has one token (its §45.5 spelling, the string `check-contracts` mirrors) and one canonical encoding (the
//! token, framed). A contract cell is read by its leading token; see [`OperationProperties::from_cells`].
//!
//! Replay scope is ordered:
//!
//! ```
//! use fchem_elements::codec::properties::ReplayScope;
//! assert!(ReplayScope::SameIsa < ReplayScope::CrossIsa);
//! ```
//!
//! Numerical semantics is not (it composes by the weakest input, [`NumericalSemantics::weakest`]):
//!
//! ```compile_fail
//! use fchem_elements::codec::properties::NumericalSemantics;
//! let _ = NumericalSemantics::ExactValue < NumericalSemantics::CertifiedEnclosure;
//! ```
//!
//! Nor is bound provenance (it composes by the weakest step, [`BoundProvenance::weakest`]):
//!
//! ```compile_fail
//! use fchem_elements::codec::properties::BoundProvenance;
//! let _ = BoundProvenance::Proof > BoundProvenance::EmpiricalBenchmark;
//! ```

use super::{Canonical, Decoder, Encoder, Field, IdKind, malformed};
use crate::Result;
use std::collections::BTreeSet;
use std::fmt;

/// Numerical semantics (§45.5). Composes by the weakest input; this is a composition rule, not a strength order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumericalSemantics {
    /// An integer, rational or hash: the value itself.
    ExactValue,
    /// A sound outward bound over the declared input domain.
    CertifiedEnclosure,
    /// An error bound of stated provenance.
    BoundedApproximation,
    /// Sampling or model output with stated uncertainty.
    EmpiricalEstimate,
}

impl NumericalSemantics {
    /// Every value, in the §45.5 table's order.
    pub const ALL: [Self; 4] = [
        Self::ExactValue,
        Self::CertifiedEnclosure,
        Self::BoundedApproximation,
        Self::EmpiricalEstimate,
    ];

    /// The §45.5 spelling.
    pub const fn token(self) -> &'static str {
        match self {
            Self::ExactValue => "ExactValue",
            Self::CertifiedEnclosure => "CertifiedEnclosure",
            Self::BoundedApproximation => "BoundedApproximation",
            Self::EmpiricalEstimate => "EmpiricalEstimate",
        }
    }

    /// The value spelled exactly `token`.
    pub fn parse_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.token() == token)
    }

    /// Composition position: the larger is the weaker input.
    const fn weakness(self) -> u8 {
        match self {
            Self::ExactValue => 0,
            Self::CertifiedEnclosure => 1,
            Self::BoundedApproximation => 2,
            Self::EmpiricalEstimate => 3,
        }
    }

    /// The weakest of `inputs` ("weakest input wins"); `None` for no inputs.
    pub fn weakest(inputs: impl IntoIterator<Item = Self>) -> Option<Self> {
        inputs.into_iter().max_by_key(|v| v.weakness())
    }

    /// True for the semantics that carry a bound and so must state its provenance.
    pub const fn needs_bound(self) -> bool {
        matches!(self, Self::CertifiedEnclosure | Self::BoundedApproximation)
    }
}

/// Bound provenance (§45.5). Composes by the weakest step; this is a composition rule, not a strength order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoundProvenance {
    /// Analytical proof.
    Proof,
    /// Every input of a finite domain.
    ExhaustiveDomain,
    /// fs-ivl's outward arithmetic.
    VerifiedInterval,
    /// Agreement with an independent high-precision reference.
    DifferentialHighPrecision,
    /// A measured maximum error.
    EmpiricalBenchmark,
}

impl BoundProvenance {
    /// Every value, in the §45.5 table's order.
    pub const ALL: [Self; 5] = [
        Self::Proof,
        Self::ExhaustiveDomain,
        Self::VerifiedInterval,
        Self::DifferentialHighPrecision,
        Self::EmpiricalBenchmark,
    ];

    /// The cell spellings of "no bound" (an exact value or an unbounded estimate). `none` is canonical; `n/a` is the
    /// spelling existing contracts use. Neither is a provenance.
    pub const NO_BOUND: [&'static str; 2] = ["none", "n/a"];

    /// The §45.5 spelling.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Proof => "Proof",
            Self::ExhaustiveDomain => "ExhaustiveDomain",
            Self::VerifiedInterval => "VerifiedInterval",
            Self::DifferentialHighPrecision => "DifferentialHighPrecision",
            Self::EmpiricalBenchmark => "EmpiricalBenchmark",
        }
    }

    /// The value spelled exactly `token`.
    pub fn parse_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.token() == token)
    }

    /// Composition position: the larger is the weaker step. The three sound provenances come first.
    const fn weakness(self) -> u8 {
        match self {
            Self::Proof => 0,
            Self::ExhaustiveDomain => 1,
            Self::VerifiedInterval => 2,
            Self::DifferentialHighPrecision => 3,
            Self::EmpiricalBenchmark => 4,
        }
    }

    /// The weakest of `steps` ("a bound is no stronger than its weakest step"); `None` for no steps.
    pub fn weakest(steps: impl IntoIterator<Item = Self>) -> Option<Self> {
        steps.into_iter().max_by_key(|v| v.weakness())
    }

    /// `Proof`, `ExhaustiveDomain` or `VerifiedInterval`: the provenances that can back a `Verified` enclosure (§45.5
    /// rule 5). A differential agreement or a measured maximum error never can.
    pub const fn is_sound(self) -> bool {
        matches!(
            self,
            Self::Proof | Self::ExhaustiveDomain | Self::VerifiedInterval
        )
    }
}

/// Replay scope (§45.5): where bytes repeat. The one ordered property (INV-SUB-12), weakest first, so `min` is the
/// weakest owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReplayScope {
    /// No replay contract.
    None,
    /// A fixed host and partition.
    OneHost,
    /// One ISA, any worker count.
    SameIsa,
    /// Every ISA, worker count and build mode.
    CrossIsa,
}

impl ReplayScope {
    /// Every value, weakest first.
    pub const ALL: [Self; 4] = [Self::None, Self::OneHost, Self::SameIsa, Self::CrossIsa];

    /// The registry token.
    pub const fn token(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::OneHost => "one-host",
            Self::SameIsa => "same-isa",
            Self::CrossIsa => "cross-isa",
        }
    }

    /// The value spelled exactly `token`.
    pub fn parse_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.token() == token)
    }

    /// The weakest owner's scope (INV-SUB-12); `None` for no owners.
    pub fn weakest_owner(owners: impl IntoIterator<Item = Self>) -> Option<Self> {
        owners.into_iter().min()
    }

    /// The scope that holds on the single-ISA branch (§45.4; OPEN-SUB-102): a `cross-isa` declaration fails closed to
    /// `same-isa` until a second ISA lane records goldens. Every other scope is unchanged.
    pub const fn on_single_isa_branch(self) -> Self {
        match self {
            Self::CrossIsa => Self::SameIsa,
            other => other,
        }
    }
}

/// A declared stochastic estimand with its convergence and uncertainty evidence (§45.5). Every part is non-empty.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EstimandDeclaration {
    estimand: String,
    convergence: String,
    uncertainty: String,
}

impl EstimandDeclaration {
    /// A declaration; each part must be non-empty after trimming.
    pub fn new(
        estimand: &str,
        convergence: &str,
        uncertainty: &str,
    ) -> std::result::Result<Self, PropertyError> {
        for (part, text) in [
            ("estimand", estimand),
            ("convergence", convergence),
            ("uncertainty", uncertainty),
        ] {
            if text.trim().is_empty() {
                return Err(PropertyError::IncompleteEstimand { missing: part });
            }
        }
        Ok(Self {
            estimand: estimand.trim().to_owned(),
            convergence: convergence.trim().to_owned(),
            uncertainty: uncertainty.trim().to_owned(),
        })
    }

    pub fn estimand(&self) -> &str {
        &self.estimand
    }

    pub fn convergence(&self) -> &str {
        &self.convergence
    }

    pub fn uncertainty(&self) -> &str {
        &self.uncertainty
    }
}

/// Stochastic estimand (§45.5): none, or a declaration. Declared per operation; never inferred from the replay scope.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum StochasticEstimand {
    None,
    Declared(EstimandDeclaration),
}

impl StochasticEstimand {
    /// The cell spellings of "no estimand" (the plan writes `None`; contracts write `none`).
    pub const NONE: [&'static str; 2] = ["none", "None"];

    /// The cell keys a declared estimand must carry: `<estimand>; convergence: <evidence>; uncertainty: <evidence>`.
    pub const DECLARATION_KEYS: [&'static str; 2] = ["convergence:", "uncertainty:"];

    pub const fn is_declared(&self) -> bool {
        matches!(self, Self::Declared(_))
    }
}

/// An ISA or host-class name: 1 to 64 bytes of `[a-z0-9_-]`, starting with a letter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlatformName(String);

impl PlatformName {
    pub fn new(name: &str) -> std::result::Result<Self, PropertyError> {
        let bytes = name.as_bytes();
        let ok = !bytes.is_empty()
            && bytes.len() <= 64
            && bytes[0].is_ascii_lowercase()
            && bytes
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_' || *b == b'-');
        if ok {
            Ok(Self(name.to_owned()))
        } else {
            Err(PropertyError::BadPlatformName {
                name: name.to_owned(),
            })
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Portability (§45.5): the ISAs and host classes on which the replay scope was shown. Composes by intersection. On
/// the single-ISA branch (OPEN-SUB-102) it lists only ISAs a run was shown on; an empty set means "shown on no named
/// ISA".
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Portability {
    isas: BTreeSet<PlatformName>,
    host_classes: BTreeSet<PlatformName>,
}

impl Portability {
    pub fn new(isas: &[&str], host_classes: &[&str]) -> std::result::Result<Self, PropertyError> {
        Ok(Self {
            isas: isas
                .iter()
                .map(|n| PlatformName::new(n))
                .collect::<std::result::Result<_, _>>()?,
            host_classes: host_classes
                .iter()
                .map(|n| PlatformName::new(n))
                .collect::<std::result::Result<_, _>>()?,
        })
    }

    pub fn isas(&self) -> impl Iterator<Item = &str> {
        self.isas.iter().map(PlatformName::as_str)
    }

    pub fn host_classes(&self) -> impl Iterator<Item = &str> {
        self.host_classes.iter().map(PlatformName::as_str)
    }

    /// The intersection of both sets.
    pub fn intersect(&self, other: &Self) -> Self {
        Self {
            isas: self.isas.intersection(&other.isas).cloned().collect(),
            host_classes: self
                .host_classes
                .intersection(&other.host_classes)
                .cloned()
                .collect(),
        }
    }
}

/// The §45.1 class names, kept at the adapter boundary (INV-SUB-12). Each maps to a replay scope only; numerical
/// semantics is never derived from a class (PD-483: `Exact` does not make an outward-rounded interval an exact value).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeterminismClass {
    Exact,
    Deterministic,
    DeterministicPerIsa,
    OneHost,
    Statistical,
    Uncontrolled,
}

impl DeterminismClass {
    pub const ALL: [Self; 6] = [
        Self::Exact,
        Self::Deterministic,
        Self::DeterministicPerIsa,
        Self::OneHost,
        Self::Statistical,
        Self::Uncontrolled,
    ];

    /// The class's replay scope (§45.5): `Exact` and `Deterministic` are `cross-isa`, `DeterministicPerIsa` is
    /// `same-isa`, `OneHost` is `one-host`, `Uncontrolled` is `none`. `Statistical` has none of its own: it is a
    /// stochastic-estimand declaration whose runs carry the scope their seeds give.
    pub const fn replay_scope(self) -> Option<ReplayScope> {
        match self {
            Self::Exact | Self::Deterministic => Some(ReplayScope::CrossIsa),
            Self::DeterministicPerIsa => Some(ReplayScope::SameIsa),
            Self::OneHost => Some(ReplayScope::OneHost),
            Self::Uncontrolled => Some(ReplayScope::None),
            Self::Statistical => None,
        }
    }

    /// Declare an operation of this class. The semantics, provenance, estimand and portability are the caller's; only
    /// the replay scope comes from the class. A `Statistical` operation needs a declared estimand and the scope its
    /// seeds give (kinetic MC: `same-isa` per seed); any other class takes no seed scope. Refuses without inferring.
    pub fn declare(
        self,
        semantics: NumericalSemantics,
        provenance: Option<BoundProvenance>,
        estimand: StochasticEstimand,
        seed_scope: Option<ReplayScope>,
        portability: Portability,
    ) -> std::result::Result<OperationProperties, PropertyError> {
        let replay = match (self.replay_scope(), seed_scope) {
            (Some(scope), None) => scope,
            (Some(_), Some(_)) => return Err(PropertyError::SeedScopeOutsideStatistical),
            (None, _) if !estimand.is_declared() => {
                return Err(PropertyError::StatisticalWithoutEstimand);
            }
            (None, Some(scope)) => scope,
            (None, None) => return Err(PropertyError::StatisticalWithoutSeedScope),
        };
        OperationProperties::new(semantics, provenance, replay, estimand, portability)
    }
}

/// The arithmetic an operation's value passes through, for composing numerical semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArithmeticPath {
    /// Checked integer or rational arithmetic (points or interval endpoints): no rounding, so it keeps its inputs'
    /// semantics.
    Exact,
    /// fs-ivl outward-rounded interval arithmetic: at best a `CertifiedEnclosure` (§45.5 rule 3).
    FsIvl,
    /// Rounded binary64, including `fs_math::det`: at best a `BoundedApproximation`. An enclosure does not survive it.
    RoundedFloat,
    /// Sampling or a model: at best an `EmpiricalEstimate`.
    Sampling,
}

impl ArithmeticPath {
    /// The strongest semantics this path can produce.
    pub const fn semantics_cap(self) -> NumericalSemantics {
        match self {
            Self::Exact => NumericalSemantics::ExactValue,
            Self::FsIvl => NumericalSemantics::CertifiedEnclosure,
            Self::RoundedFloat => NumericalSemantics::BoundedApproximation,
            Self::Sampling => NumericalSemantics::EmpiricalEstimate,
        }
    }

    /// The composed semantics: the weakest of the inputs and this path's cap. With [`ArithmeticPath::RoundedFloat`] a
    /// `CertifiedEnclosure` input yields a `BoundedApproximation`: an enclosure survives floating arithmetic only
    /// through fs-ivl. With no inputs the result is the cap.
    pub fn compose(self, inputs: &[NumericalSemantics]) -> NumericalSemantics {
        NumericalSemantics::weakest(inputs.iter().copied().chain([self.semantics_cap()]))
            .unwrap_or(self.semantics_cap())
    }
}

/// A declaration defect: a value outside its §45.5 set, an incoherent pair, or a property inferred instead of
/// declared. Not a scientific refusal; the bound rule's refusal is [`super::bound::require_sound_bound`]'s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropertyError {
    /// A cell or token that is no value of its property.
    UnknownValue {
        property: &'static str,
        text: String,
    },
    /// `CertifiedEnclosure` or `BoundedApproximation` without a provenance.
    MissingBound { semantics: NumericalSemantics },
    /// §45.5 rule 3, PD-483: an fs-ivl (`VerifiedInterval`) operation declared `ExactValue`.
    IntervalDeclaredExactValue,
    /// A `Statistical` operation without a declared estimand (§45.1 mapping; fail-closed default).
    StatisticalWithoutEstimand,
    /// A `Statistical` operation without the scope its seeds give.
    StatisticalWithoutSeedScope,
    /// A seed scope given for a class that has its own replay scope.
    SeedScopeOutsideStatistical,
    /// A declared estimand missing a part.
    IncompleteEstimand { missing: &'static str },
    /// An ISA or host-class name that is not `[a-z][a-z0-9_-]{0,63}`.
    BadPlatformName { name: String },
    /// §45.5 rule 4: two replay scopes compared before §45.6's coupling design lands (fail-closed default).
    MixedReplayScopes {
        left: ReplayScope,
        right: ReplayScope,
    },
}

impl PropertyError {
    /// A stable slug for logs and findings.
    pub const fn slug(&self) -> &'static str {
        match self {
            Self::UnknownValue { .. } => "properties/unknown-value",
            Self::MissingBound { .. } => "properties/bound-without-provenance",
            Self::IntervalDeclaredExactValue => "properties/pd-483-interval-declared-exact-value",
            Self::StatisticalWithoutEstimand => "properties/statistical-without-estimand",
            Self::StatisticalWithoutSeedScope => "properties/statistical-without-seed-scope",
            Self::SeedScopeOutsideStatistical => "properties/seed-scope-outside-statistical",
            Self::IncompleteEstimand { .. } => "properties/incomplete-estimand",
            Self::BadPlatformName { .. } => "properties/bad-platform-name",
            Self::MixedReplayScopes { .. } => "properties/rule-4-mixed-replay-scopes",
        }
    }
}

impl fmt::Display for PropertyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownValue { property, text } => {
                write!(f, "{}: {text:?} is no {property} value", self.slug())
            }
            Self::MissingBound { semantics } => write!(
                f,
                "{}: {} carries a bound and must state its provenance",
                self.slug(),
                semantics.token()
            ),
            Self::IntervalDeclaredExactValue => write!(
                f,
                "{}: an outward-rounded interval (VerifiedInterval) is a CertifiedEnclosure, never an ExactValue \
                 (§45.5 rule 3)",
                self.slug()
            ),
            Self::StatisticalWithoutEstimand => write!(
                f,
                "{}: a Statistical operation declares its stochastic estimand (§45.1, §45.5)",
                self.slug()
            ),
            Self::StatisticalWithoutSeedScope => write!(
                f,
                "{}: a Statistical operation's runs carry the scope their seeds give; state it",
                self.slug()
            ),
            Self::SeedScopeOutsideStatistical => write!(
                f,
                "{}: only a Statistical operation takes a seed scope",
                self.slug()
            ),
            Self::IncompleteEstimand { missing } => {
                write!(
                    f,
                    "{}: the estimand declaration lacks its {missing}",
                    self.slug()
                )
            }
            Self::BadPlatformName { name } => {
                write!(f, "{}: {name:?} is not a platform name", self.slug())
            }
            Self::MixedReplayScopes { left, right } => write!(
                f,
                "{}: {} and {} compare only under §45.6's coupling design, which has not landed",
                self.slug(),
                left.token(),
                right.token()
            ),
        }
    }
}

impl std::error::Error for PropertyError {}

/// One operation's five-property row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OperationProperties {
    semantics: NumericalSemantics,
    provenance: Option<BoundProvenance>,
    replay: ReplayScope,
    estimand: StochasticEstimand,
    portability: Portability,
}

impl OperationProperties {
    /// A declaration, refused when it is incoherent: a bound without provenance, or PD-483 (an fs-ivl operation
    /// declared `ExactValue`). Rule 5 (`Verified` needs a sound bound) is a refusal of a claim, not of a declaration:
    /// see [`super::bound::require_sound_bound`].
    pub fn new(
        semantics: NumericalSemantics,
        provenance: Option<BoundProvenance>,
        replay: ReplayScope,
        estimand: StochasticEstimand,
        portability: Portability,
    ) -> std::result::Result<Self, PropertyError> {
        let properties = Self {
            semantics,
            provenance,
            replay,
            estimand,
            portability,
        };
        super::bound::check_declaration(&properties)?;
        Ok(properties)
    }

    pub const fn semantics(&self) -> NumericalSemantics {
        self.semantics
    }

    pub const fn provenance(&self) -> Option<BoundProvenance> {
        self.provenance
    }

    pub const fn replay(&self) -> ReplayScope {
        self.replay
    }

    pub const fn estimand(&self) -> &StochasticEstimand {
        &self.estimand
    }

    pub const fn portability(&self) -> &Portability {
        &self.portability
    }

    /// The properties of an operation built from `parts` (its inputs and its own step) along `path`. Semantics: the
    /// weakest part and the path's cap. Provenance: the weakest step stated by any part. Replay: the weakest owner.
    /// Portability: the intersection. The estimand is declared for the composite, never computed from the parts.
    pub fn compose(
        parts: &[&OperationProperties],
        path: ArithmeticPath,
        estimand: StochasticEstimand,
    ) -> std::result::Result<Self, PropertyError> {
        let semantics = path.compose(&parts.iter().map(|p| p.semantics).collect::<Vec<_>>());
        let provenance = BoundProvenance::weakest(parts.iter().filter_map(|p| p.provenance));
        let replay =
            ReplayScope::weakest_owner(parts.iter().map(|p| p.replay)).unwrap_or(ReplayScope::None);
        let portability = parts
            .split_first()
            .map(|(first, rest)| {
                rest.iter().fold(first.portability.clone(), |acc, p| {
                    acc.intersect(&p.portability)
                })
            })
            .unwrap_or_default();
        Self::new(semantics, provenance, replay, estimand, portability)
    }

    /// Read a `CONTRACT.md` `## Determinism class` row's five cells (§44.5). Numerical semantics and replay scope are
    /// their cell's leading token. Bound provenance is `none`/`n/a` (no bound) when the cell starts with one, else the
    /// weakest step the cell names (its leading token must be a provenance). The estimand is `none`/`None`, or
    /// `<estimand>; convergence: <evidence>; uncertainty: <evidence>`. Portability is the ISAs and host classes the
    /// cell names ([`portability_from_cell`]); it must not be empty text. Backticks are ignored. PD-483 is checked on
    /// the text as well as on the values: an `ExactValue` row whose provenance cell names `VerifiedInterval` anywhere
    /// is refused.
    pub fn from_cells(
        semantics: &str,
        provenance: &str,
        replay: &str,
        estimand: &str,
        portability: &str,
    ) -> std::result::Result<Self, PropertyError> {
        let semantics_value = NumericalSemantics::parse_token(&leading_word(semantics))
            .ok_or_else(|| PropertyError::UnknownValue {
                property: "numerical semantics",
                text: semantics.to_owned(),
            })?;
        let provenance_value = provenance_from_cell(provenance)?;
        if semantics_value == NumericalSemantics::ExactValue
            && mentions(provenance, BoundProvenance::VerifiedInterval.token())
        {
            return Err(PropertyError::IntervalDeclaredExactValue);
        }
        let replay_value = ReplayScope::parse_token(&leading_token(replay)).ok_or_else(|| {
            PropertyError::UnknownValue {
                property: "replay scope",
                text: replay.to_owned(),
            }
        })?;
        let estimand_value = estimand_from_cell(estimand)?;
        let portability_value = portability_from_cell(portability)?;
        Self::new(
            semantics_value,
            provenance_value,
            replay_value,
            estimand_value,
            portability_value,
        )
    }

    /// The row as one JSON object (std-only), for §56.0 log lines: `semantics`, `provenance` (a token or `null`),
    /// `replay_scope`, `stochastic_estimand` (`null` or an object), `portability` (`isas`, `host_classes`).
    pub fn to_json(&self) -> String {
        let list = |items: &BTreeSet<PlatformName>| {
            items
                .iter()
                .map(|n| json_string(n.as_str()))
                .collect::<Vec<_>>()
                .join(",")
        };
        let estimand = match &self.estimand {
            StochasticEstimand::None => "null".to_owned(),
            StochasticEstimand::Declared(d) => format!(
                "{{\"estimand\":{},\"convergence\":{},\"uncertainty\":{}}}",
                json_string(&d.estimand),
                json_string(&d.convergence),
                json_string(&d.uncertainty)
            ),
        };
        format!(
            "{{\"semantics\":{},\"provenance\":{},\"replay_scope\":{},\"stochastic_estimand\":{estimand},\
             \"portability\":{{\"isas\":[{}],\"host_classes\":[{}]}}}}",
            json_string(self.semantics.token()),
            self.provenance
                .map_or_else(|| "null".to_owned(), |p| json_string(p.token())),
            json_string(self.replay.token()),
            list(&self.portability.isas),
            list(&self.portability.host_classes),
        )
    }
}

/// The ISAs and host classes a portability cell names: `x86_64`/`x86-64` as `x86_64`, `aarch64`/`arm64` as `aarch64`;
/// `rch` and `macos-dev` as host classes. A cell that names none (for example "shown: rch worker ISA") shows no named
/// ISA, which is the fail-closed reading. Empty text is refused.
pub fn portability_from_cell(cell: &str) -> std::result::Result<Portability, PropertyError> {
    let text = cell.replace('`', "");
    if text.trim().is_empty() {
        return Err(PropertyError::UnknownValue {
            property: "portability",
            text: cell.to_owned(),
        });
    }
    let lower = text.to_ascii_lowercase();
    let mut isas = Vec::new();
    if mentions(&lower, "x86_64") || mentions(&lower, "x86-64") {
        isas.push("x86_64");
    }
    if mentions(&lower, "aarch64") || mentions(&lower, "arm64") {
        isas.push("aarch64");
    }
    let mut hosts = Vec::new();
    for host in ["rch", "macos-dev"] {
        if mentions(&lower, host) {
            hosts.push(host);
        }
    }
    Portability::new(&isas, &hosts)
}

fn provenance_from_cell(cell: &str) -> std::result::Result<Option<BoundProvenance>, PropertyError> {
    let lead = leading_token(cell);
    if BoundProvenance::NO_BOUND.contains(&lead.as_str()) {
        return Ok(None);
    }
    if BoundProvenance::parse_token(&lead).is_none() {
        return Err(PropertyError::UnknownValue {
            property: "bound provenance",
            text: cell.to_owned(),
        });
    }
    Ok(BoundProvenance::weakest(
        BoundProvenance::ALL
            .into_iter()
            .filter(|p| mentions(cell, p.token())),
    ))
}

fn estimand_from_cell(cell: &str) -> std::result::Result<StochasticEstimand, PropertyError> {
    let text = cell.replace('`', "");
    if StochasticEstimand::NONE.contains(&leading_word(&text).as_str()) {
        return Ok(StochasticEstimand::None);
    }
    let mut parts = text.split(';').map(str::trim);
    let estimand = parts.next().unwrap_or("");
    let (mut convergence, mut uncertainty) = ("", "");
    for part in parts {
        if let Some(rest) = part.strip_prefix(StochasticEstimand::DECLARATION_KEYS[0]) {
            convergence = rest;
        } else if let Some(rest) = part.strip_prefix(StochasticEstimand::DECLARATION_KEYS[1]) {
            uncertainty = rest;
        }
    }
    EstimandDeclaration::new(estimand, convergence, uncertainty).map(StochasticEstimand::Declared)
}

/// The cell's leading run of letters (backticks and leading space ignored).
fn leading_word(cell: &str) -> String {
    cell.trim_start()
        .trim_start_matches('`')
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect()
}

/// The cell's leading token: letters, digits, `-` and `/` (so `n/a`, `one-host` and `cross-isa` read whole).
fn leading_token(cell: &str) -> String {
    cell.trim_start()
        .trim_start_matches('`')
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '/' || *c == '_')
        .collect()
}

/// True when `word` occurs in `text` with no identifier byte on either side.
fn mentions(text: &str, word: &str) -> bool {
    let is_ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let bytes = text.as_bytes();
    text.match_indices(word).any(|(at, _)| {
        let before = at.checked_sub(1).map(|i| bytes[i]);
        let after = bytes.get(at + word.len()).copied();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Canonical encoding: each value is its framed token; a decoded token outside its set refuses.
// ---------------------------------------------------------------------------------------------------------------

fn decode_token<T>(
    decoder: &mut Decoder<'_>,
    parse: fn(&str) -> Option<T>,
    what: &str,
) -> Result<T> {
    let text = std::str::from_utf8(decoder.rest())
        .map_err(|_| malformed(&format!("a {what} token is not UTF-8")))?;
    parse(text).ok_or_else(|| malformed(&format!("{text:?} is no {what} value")))
}

impl Field for NumericalSemantics {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(self.token().as_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        decode_token(decoder, Self::parse_token, "numerical semantics")
    }
}

impl Field for BoundProvenance {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(self.token().as_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        decode_token(decoder, Self::parse_token, "bound provenance")
    }
}

impl Field for ReplayScope {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(self.token().as_bytes());
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        decode_token(decoder, Self::parse_token, "replay scope")
    }
}

/// `0` for none; `1` then the framed estimand, convergence and uncertainty strings.
impl Field for StochasticEstimand {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self {
            Self::None => encoder.raw(&[0]),
            Self::Declared(d) => {
                encoder.raw(&[1]);
                encoder.str_field(&d.estimand);
                encoder.str_field(&d.convergence);
                encoder.str_field(&d.uncertainty);
            }
        }
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        match decoder.raw::<1>()? {
            [0] => Ok(Self::None),
            [1] => {
                let estimand: String = decoder.field()?;
                let convergence: String = decoder.field()?;
                let uncertainty: String = decoder.field()?;
                let declaration = EstimandDeclaration::new(&estimand, &convergence, &uncertainty)
                    .map_err(|e| malformed(&e.to_string()))?;
                if declaration.estimand != estimand
                    || declaration.convergence != convergence
                    || declaration.uncertainty != uncertainty
                {
                    return Err(malformed("an estimand part carries surrounding whitespace"));
                }
                Ok(Self::Declared(declaration))
            }
            _ => Err(malformed("an estimand tag is neither 0 nor 1")),
        }
    }
}

fn encode_names(encoder: &mut Encoder, names: &BTreeSet<PlatformName>) {
    let list: Vec<String> = names.iter().map(|n| n.0.clone()).collect();
    encoder.field(&list);
}

fn decode_names(decoder: &mut Decoder<'_>) -> Result<BTreeSet<PlatformName>> {
    let list: Vec<String> = decoder.field()?;
    let mut out = BTreeSet::new();
    for name in &list {
        let name = PlatformName::new(name).map_err(|e| malformed(&e.to_string()))?;
        if out.last().is_some_and(|last| *last >= name) {
            return Err(malformed(
                "platform names are not in strictly ascending order",
            ));
        }
        out.insert(name);
    }
    Ok(out)
}

/// The ISA list, then the host-class list, each ascending without duplicates.
impl Field for Portability {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encode_names(encoder, &self.isas);
        encode_names(encoder, &self.host_classes);
    }
    fn decode_payload(decoder: &mut Decoder<'_>) -> Result<Self> {
        Ok(Self {
            isas: decode_names(decoder)?,
            host_classes: decode_names(decoder)?,
        })
    }
}

/// The identity kind of an operation's property row.
pub struct OperationPropertiesKind;

impl IdKind for OperationPropertiesKind {
    const KIND: &'static str = "operation-properties";
}

/// Fields in order: semantics, provenance (an option), replay scope, estimand, portability. Decoding re-checks the
/// declaration, so bytes for an incoherent row (PD-483, a bound without provenance) refuse.
impl Canonical for OperationProperties {
    type Kind = OperationPropertiesKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.semantics);
        encoder.field(&self.provenance);
        encoder.field(&self.replay);
        encoder.field(&self.estimand);
        encoder.field(&self.portability);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> Result<Self> {
        let semantics = decoder.field()?;
        let provenance = decoder.field()?;
        let replay = decoder.field()?;
        let estimand = decoder.field()?;
        let portability = decoder.field()?;
        Self::new(semantics, provenance, replay, estimand, portability)
            .map_err(|e| malformed(&e.to_string()))
    }
}
