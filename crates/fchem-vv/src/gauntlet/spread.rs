//! Separate uncertainty fields beside `fchem_specimen::MeasurementModel` (plan §34.7; INV-DATA-95; ADR-099; BD-559.01).
//!
//! "Spread is not uncertainty" (§34.7, D13): [`BetweenSourceSpread`], [`ModelResidual`], and
//! [`UnresolvedDiscrepancy`] sit beside `fchem_specimen::MeasurementModel` and are NEVER folded into it or
//! convertible into `fchem_specimen::UncertaintyComponent`.
//!
//! Neither `BetweenSourceSpread`, `ModelResidual`, nor `UnresolvedDiscrepancy` converts into an
//! `UncertaintyComponent`:
//! ```compile_fail
//! use fchem_specimen::UncertaintyComponent;
//! use fchem_vv::gauntlet::spread::BetweenSourceSpread;
//! fn bad(s: BetweenSourceSpread) -> UncertaintyComponent { s.into() }
//! ```
//! ```compile_fail
//! use fchem_specimen::UncertaintyComponent;
//! use fchem_vv::gauntlet::spread::ModelResidual;
//! fn bad(r: ModelResidual) -> UncertaintyComponent { r.into() }
//! ```
//! ```compile_fail
//! use fchem_specimen::UncertaintyComponent;
//! use fchem_vv::gauntlet::spread::UnresolvedDiscrepancy;
//! fn bad(u: UnresolvedDiscrepancy) -> UncertaintyComponent { u.into() }
//! ```

use fchem_packs::identity::{
    DependenceGroupId, Disagreement, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_specimen::MeasurementModel;
use std::collections::BTreeSet;
use std::fmt::{self, Write as _};

/// Typed error for constructing, parsing, or checking §34.7 separate uncertainty fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpreadRefusal {
    pub code: Option<&'static str>,
    pub reason: String,
    pub repair: String,
}

impl SpreadRefusal {
    fn invalid(reason: impl Into<String>, repair: impl Into<String>) -> Self {
        Self {
            code: None,
            reason: reason.into(),
            repair: repair.into(),
        }
    }
}

impl fmt::Display for SpreadRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} (repair: {})",
            self.code.unwrap_or("spread-refusal"),
            self.reason,
            self.repair
        )
    }
}

impl std::error::Error for SpreadRefusal {}

/// Dispersion across sources for one nominal quantity (§34.7; INV-DATA-95).
///
/// Tracks distinct physical events (§30.9), grades, protocols, exposure histories, and dependence groups.
/// Never a [`fchem_specimen::UncertaintyComponent`].
#[derive(Clone, Debug, PartialEq)]
pub struct BetweenSourceSpread {
    quantity_key: String,
    events: Vec<PhysicalMeasurementEventId>,
    grades: Vec<String>,
    protocols: Vec<String>,
    histories: Vec<String>,
    dependence_groups: Vec<DependenceGroupId>,
    lo: f64,
    hi: f64,
}

impl BetweenSourceSpread {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        quantity_key: impl Into<String>,
        events: Vec<PhysicalMeasurementEventId>,
        grades: Vec<String>,
        protocols: Vec<String>,
        histories: Vec<String>,
        dependence_groups: Vec<DependenceGroupId>,
        lo: f64,
        hi: f64,
    ) -> Result<Self, SpreadRefusal> {
        let quantity_key = quantity_key.into();
        validate_token(&quantity_key, "quantity_key")?;
        if events.is_empty() {
            return Err(SpreadRefusal::invalid(
                "BetweenSourceSpread requires at least one PhysicalMeasurementEventId",
                "supply the distinct §30.9 physical measurement event ids",
            ));
        }
        if !(lo.is_finite() && hi.is_finite() && lo <= hi) {
            return Err(SpreadRefusal::invalid(
                format!("BetweenSourceSpread bounds [{lo}, {hi}] must be finite with lo <= hi"),
                "supply finite ordered spread bounds",
            ));
        }
        for (label, list) in [
            ("grades", &grades),
            ("protocols", &protocols),
            ("histories", &histories),
        ] {
            for item in list {
                validate_token(item, label)?;
            }
        }
        // Canonicalize unique sorted physical events and dependence groups so counts are exact.
        let unique_events: Vec<PhysicalMeasurementEventId> =
            events.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
        let unique_groups: Vec<DependenceGroupId> = dependence_groups
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        Ok(Self {
            quantity_key,
            events: unique_events,
            grades,
            protocols,
            histories,
            dependence_groups: unique_groups,
            lo,
            hi,
        })
    }

    pub fn quantity_key(&self) -> &str {
        &self.quantity_key
    }

    /// Number of distinct [`PhysicalMeasurementEventId`]s backing this spread (§30.9).
    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn events(&self) -> &[PhysicalMeasurementEventId] {
        &self.events
    }

    pub fn grades(&self) -> &[String] {
        &self.grades
    }

    pub fn protocols(&self) -> &[String] {
        &self.protocols
    }

    pub fn histories(&self) -> &[String] {
        &self.histories
    }

    pub fn dependence_groups(&self) -> &[DependenceGroupId] {
        &self.dependence_groups
    }

    pub fn bounds(&self) -> (f64, f64) {
        (self.lo, self.hi)
    }

    pub fn encode(&self) -> String {
        let mut out = String::from("fchem.between-source-spread.v1\n");
        let _ = writeln!(out, "quantity_key\t{}", self.quantity_key);
        let _ = writeln!(out, "lo_bits\t{:016x}", self.lo.to_bits());
        let _ = writeln!(out, "hi_bits\t{:016x}", self.hi.to_bits());
        for ev in &self.events {
            let _ = writeln!(out, "event\t{}", hex_32(ev.as_bytes()));
        }
        for g in &self.grades {
            let _ = writeln!(out, "grade\t{g}");
        }
        for p in &self.protocols {
            let _ = writeln!(out, "protocol\t{p}");
        }
        for h in &self.histories {
            let _ = writeln!(out, "history\t{h}");
        }
        for dg in &self.dependence_groups {
            let _ = writeln!(out, "depgroup\t{}", hex_32(dg.as_bytes()));
        }
        out
    }

    pub fn parse(text: &str) -> Result<Self, SpreadRefusal> {
        let mut lines = text.lines();
        if lines.next() != Some("fchem.between-source-spread.v1") {
            return Err(SpreadRefusal::invalid(
                "missing fchem.between-source-spread.v1 header",
                "supply a canonical BetweenSourceSpread encoding",
            ));
        }
        let mut quantity_key = None;
        let mut lo = None;
        let mut hi = None;
        let mut events = Vec::new();
        let mut grades = Vec::new();
        let mut protocols = Vec::new();
        let mut histories = Vec::new();
        let mut dependence_groups = Vec::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let (tag, val) = split_tsv(line)?;
            match tag {
                "quantity_key" => quantity_key = Some(val.to_owned()),
                "lo_bits" => lo = Some(parse_f64_bits(val)?),
                "hi_bits" => hi = Some(parse_f64_bits(val)?),
                "event" => events.push(PhysicalMeasurementEventId::from_full_bytes(unhex_32(val)?)),
                "grade" => grades.push(val.to_owned()),
                "protocol" => protocols.push(val.to_owned()),
                "history" => histories.push(val.to_owned()),
                "depgroup" => {
                    dependence_groups.push(DependenceGroupId::from_full_bytes(unhex_32(val)?));
                }
                other => {
                    return Err(SpreadRefusal::invalid(
                        format!("unknown BetweenSourceSpread field `{other}`"),
                        "supply a canonical v1 record",
                    ));
                }
            }
        }
        Self::new(
            quantity_key.ok_or_else(|| SpreadRefusal::invalid("missing quantity_key", "add quantity_key"))?,
            events,
            grades,
            protocols,
            histories,
            dependence_groups,
            lo.ok_or_else(|| SpreadRefusal::invalid("missing lo_bits", "add lo_bits"))?,
            hi.ok_or_else(|| SpreadRefusal::invalid("missing hi_bits", "add hi_bits"))?,
        )
    }
}

/// A fitted model's residual against its data, linking the fitted model (§34.7; INV-DATA-95).
/// Never a [`fchem_specimen::UncertaintyComponent`].
#[derive(Clone, Debug, PartialEq)]
pub struct ModelResidual {
    fitted_model_id: String,
    quantity_key: String,
    rmse: f64,
    bias: f64,
    max_abs_residual: f64,
    n_points: u64,
}

impl ModelResidual {
    pub fn new(
        fitted_model_id: impl Into<String>,
        quantity_key: impl Into<String>,
        rmse: f64,
        bias: f64,
        max_abs_residual: f64,
        n_points: u64,
    ) -> Result<Self, SpreadRefusal> {
        let fitted_model_id = fitted_model_id.into();
        let quantity_key = quantity_key.into();
        validate_token(&fitted_model_id, "fitted_model_id")?;
        validate_token(&quantity_key, "quantity_key")?;
        if !(rmse.is_finite() && bias.is_finite() && max_abs_residual.is_finite()) {
            return Err(SpreadRefusal::invalid(
                "ModelResidual metrics must be finite",
                "supply finite rmse, bias, and max_abs_residual",
            ));
        }
        if rmse < 0.0 || max_abs_residual < 0.0 || n_points == 0 {
            return Err(SpreadRefusal::invalid(
                "ModelResidual requires rmse >= 0, max_abs_residual >= 0, and n_points > 0",
                "supply valid non-negative residual summary over >= 1 points",
            ));
        }
        Ok(Self {
            fitted_model_id,
            quantity_key,
            rmse,
            bias,
            max_abs_residual,
            n_points,
        })
    }

    pub fn fitted_model_id(&self) -> &str {
        &self.fitted_model_id
    }

    pub fn quantity_key(&self) -> &str {
        &self.quantity_key
    }

    pub fn rmse(&self) -> f64 {
        self.rmse
    }

    pub fn bias(&self) -> f64 {
        self.bias
    }

    pub fn max_abs_residual(&self) -> f64 {
        self.max_abs_residual
    }

    pub fn n_points(&self) -> u64 {
        self.n_points
    }

    pub fn encode(&self) -> String {
        format!(
            "fchem.model-residual.v1\nfitted_model_id\t{}\nquantity_key\t{}\nrmse_bits\t{:016x}\nbias_bits\t{:016x}\nmax_abs_bits\t{:016x}\nn_points\t{}\n",
            self.fitted_model_id,
            self.quantity_key,
            self.rmse.to_bits(),
            self.bias.to_bits(),
            self.max_abs_residual.to_bits(),
            self.n_points,
        )
    }

    pub fn parse(text: &str) -> Result<Self, SpreadRefusal> {
        let mut lines = text.lines();
        if lines.next() != Some("fchem.model-residual.v1") {
            return Err(SpreadRefusal::invalid(
                "missing fchem.model-residual.v1 header",
                "supply a canonical ModelResidual encoding",
            ));
        }
        let (mut model, mut key, mut rmse, mut bias, mut max_abs, mut n) =
            (None, None, None, None, None, None);
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let (tag, val) = split_tsv(line)?;
            match tag {
                "fitted_model_id" => model = Some(val.to_owned()),
                "quantity_key" => key = Some(val.to_owned()),
                "rmse_bits" => rmse = Some(parse_f64_bits(val)?),
                "bias_bits" => bias = Some(parse_f64_bits(val)?),
                "max_abs_bits" => max_abs = Some(parse_f64_bits(val)?),
                "n_points" => {
                    n = Some(val.parse::<u64>().map_err(|_| {
                        SpreadRefusal::invalid("invalid n_points", "supply integer n_points")
                    })?);
                }
                other => {
                    return Err(SpreadRefusal::invalid(
                        format!("unknown ModelResidual field `{other}`"),
                        "supply canonical v1 record",
                    ));
                }
            }
        }
        Self::new(
            model.ok_or_else(|| SpreadRefusal::invalid("missing fitted_model_id", "add fitted_model_id"))?,
            key.ok_or_else(|| SpreadRefusal::invalid("missing quantity_key", "add quantity_key"))?,
            rmse.ok_or_else(|| SpreadRefusal::invalid("missing rmse_bits", "add rmse_bits"))?,
            bias.ok_or_else(|| SpreadRefusal::invalid("missing bias_bits", "add bias_bits"))?,
            max_abs.ok_or_else(|| SpreadRefusal::invalid("missing max_abs_bits", "add max_abs_bits"))?,
            n.ok_or_else(|| SpreadRefusal::invalid("missing n_points", "add n_points"))?,
        )
    }
}

/// An unexplained discordance between copies or sources referencing its [`Disagreement`] records (§30.9, §34.7).
/// Blocks affected rows from reference use; never a [`fchem_specimen::UncertaintyComponent`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnresolvedDiscrepancy {
    discrepancy_id: String,
    disagreements: Vec<Disagreement>,
    affected_rows: BTreeSet<String>,
    curator_note: String,
}

impl UnresolvedDiscrepancy {
    pub fn new(
        discrepancy_id: impl Into<String>,
        disagreements: Vec<Disagreement>,
        affected_rows: Vec<String>,
        curator_note: impl Into<String>,
    ) -> Result<Self, SpreadRefusal> {
        let discrepancy_id = discrepancy_id.into();
        let curator_note = curator_note.into();
        validate_token(&discrepancy_id, "discrepancy_id")?;
        validate_token(&curator_note, "curator_note")?;
        if disagreements.is_empty() || affected_rows.is_empty() {
            return Err(SpreadRefusal::invalid(
                "UnresolvedDiscrepancy requires >= 1 Disagreement and >= 1 affected row",
                "cite the underlying Disagreement records and affected row ids",
            ));
        }
        let mut rows = BTreeSet::new();
        for r in affected_rows {
            validate_token(&r, "affected_row")?;
            rows.insert(r);
        }
        Ok(Self {
            discrepancy_id,
            disagreements,
            affected_rows: rows,
            curator_note,
        })
    }

    pub fn discrepancy_id(&self) -> &str {
        &self.discrepancy_id
    }

    pub fn disagreements(&self) -> &[Disagreement] {
        &self.disagreements
    }

    pub fn affected_rows(&self) -> &BTreeSet<String> {
        &self.affected_rows
    }

    pub fn curator_note(&self) -> &str {
        &self.curator_note
    }

    /// Number of distinct [`PhysicalMeasurementEventId`]s named across all disagreements.
    pub fn event_count(&self) -> usize {
        self.disagreements
            .iter()
            .map(|d| d.event)
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// True if this unresolved discrepancy blocks `row_id` from reference use.
    pub fn blocks_row(&self, row_id: &str) -> bool {
        self.affected_rows.contains(row_id)
    }

    pub fn encode(&self) -> String {
        let mut out = String::from("fchem.unresolved-discrepancy.v1\n");
        let _ = writeln!(out, "discrepancy_id\t{}", self.discrepancy_id);
        let _ = writeln!(out, "curator_note\t{}", self.curator_note);
        for row in &self.affected_rows {
            let _ = writeln!(out, "row\t{row}");
        }
        for d in &self.disagreements {
            let _ = writeln!(
                out,
                "disagreement\t{}|{}|{}",
                hex_32(d.event.as_bytes()),
                hex_32(d.left.as_bytes()),
                hex_32(d.right.as_bytes()),
            );
        }
        out
    }

    pub fn parse(text: &str) -> Result<Self, SpreadRefusal> {
        let mut lines = text.lines();
        if lines.next() != Some("fchem.unresolved-discrepancy.v1") {
            return Err(SpreadRefusal::invalid(
                "missing fchem.unresolved-discrepancy.v1 header",
                "supply a canonical UnresolvedDiscrepancy encoding",
            ));
        }
        let mut id = None;
        let mut note = None;
        let mut rows = Vec::new();
        let mut disagreements = Vec::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let (tag, val) = split_tsv(line)?;
            match tag {
                "discrepancy_id" => id = Some(val.to_owned()),
                "curator_note" => note = Some(val.to_owned()),
                "row" => rows.push(val.to_owned()),
                "disagreement" => {
                    let parts: Vec<&str> = val.split('|').collect();
                    if parts.len() != 3 {
                        return Err(SpreadRefusal::invalid("malformed disagreement line", "use ev|left|right"));
                    }
                    disagreements.push(Disagreement {
                        event: PhysicalMeasurementEventId::from_full_bytes(unhex_32(parts[0])?),
                        left: ExtractionOccurrenceId::from_full_bytes(unhex_32(parts[1])?),
                        right: ExtractionOccurrenceId::from_full_bytes(unhex_32(parts[2])?),
                    });
                }
                other => {
                    return Err(SpreadRefusal::invalid(
                        format!("unknown UnresolvedDiscrepancy field `{other}`"),
                        "supply canonical v1 record",
                    ));
                }
            }
        }
        Self::new(
            id.ok_or_else(|| SpreadRefusal::invalid("missing discrepancy_id", "add discrepancy_id"))?,
            disagreements,
            rows,
            note.ok_or_else(|| SpreadRefusal::invalid("missing curator_note", "add curator_note"))?,
        )
    }
}

/// All four §34.7 quantities kept strictly separate (INV-DATA-95): the §8.4 [`MeasurementModel`]
/// beside optional [`BetweenSourceSpread`], [`ModelResidual`], and [`UnresolvedDiscrepancy`] list.
#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceUncertaintyFields {
    pub measurement_model: MeasurementModel,
    pub between_source_spread: Option<BetweenSourceSpread>,
    pub model_residual: Option<ModelResidual>,
    pub unresolved_discrepancies: Vec<UnresolvedDiscrepancy>,
}

/// Canonical §29.6 refusal code when a `BetweenSourceSpread` is offered as measurement uncertainty (BD-559.02).
pub const CODE_SPREAD_AS_UNCERTAINTY: &str = "FCHEM-DATA-SPREAD-AS-UNCERTAINTY";

/// Consumer class requesting an uncertainty or dispersion quantity (§34.7; BD-559.02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UncertaintyConsumer {
    /// §7.2 A6 reference uncertainty budget (requires a target-scoped `MeasurementModel`).
    A6Budget,
    /// Validation tolerance consumer (requires a target-scoped `MeasurementModel`).
    ValidationTolerance,
    /// Screening prior consumer (allows labelled `BetweenSourceSpread`).
    ScreeningPrior,
    /// Curation flag consumer (allows labelled `BetweenSourceSpread` and unresolved discrepancies).
    CurationFlag,
}

impl UncertaintyConsumer {
    pub const ALL: [Self; 4] = [
        Self::A6Budget,
        Self::ValidationTolerance,
        Self::ScreeningPrior,
        Self::CurationFlag,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A6Budget => "a6-budget",
            Self::ValidationTolerance => "validation-tolerance",
            Self::ScreeningPrior => "screening-prior",
            Self::CurationFlag => "curation-flag",
        }
    }

    pub const fn requires_measurement_uncertainty(self) -> bool {
        matches!(self, Self::A6Budget | Self::ValidationTolerance)
    }
}

/// Offered input to an [`UncertaintyConsumer`] (§34.7; BD-559.02).
#[derive(Clone, Copy, Debug)]
pub enum UncertaintyInput<'a> {
    MeasurementModel(&'a MeasurementModel),
    BetweenSourceSpread(&'a BetweenSourceSpread),
    ModelResidual(&'a ModelResidual),
    RowUnderDiscrepancy {
        row_id: &'a str,
        discrepancies: &'a [UnresolvedDiscrepancy],
    },
}

impl UncertaintyInput<'_> {
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::MeasurementModel(_) => "MeasurementModel",
            Self::BetweenSourceSpread(_) => "BetweenSourceSpread",
            Self::ModelResidual(_) => "ModelResidual",
            Self::RowUnderDiscrepancy { .. } => "RowUnderDiscrepancy",
        }
    }
}

/// Explicit label carried by every admitted uncertainty/dispersion use (§34.7; BD-559.02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UseLabel {
    MeasurementUncertainty,
    ScreeningPrior,
    CurationFlag,
}

/// Admitted use returned by [`evaluate_uncertainty_use`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AdmittedUncertaintyUse {
    pub consumer: UncertaintyConsumer,
    pub label: UseLabel,
}

/// Enforce §34.7 allowed-uses table (BD-559.02; INV-DATA-95, §30.9, NL-01/NL-05):
/// - `A6Budget` and `ValidationTolerance` accept ONLY `MeasurementModel`; a `BetweenSourceSpread`
///   refuses `FCHEM-DATA-SPREAD-AS-UNCERTAINTY`, a `ModelResidual` is refused as a §34.7/INV-DATA-95
///   defect, and a row under an `UnresolvedDiscrepancy` is blocked while keeping all discordant copies.
/// - `ScreeningPrior` and `CurationFlag` allow labelled `BetweenSourceSpread`.
pub fn evaluate_uncertainty_use(
    consumer: UncertaintyConsumer,
    input: UncertaintyInput<'_>,
) -> Result<AdmittedUncertaintyUse, SpreadRefusal> {
    match consumer {
        UncertaintyConsumer::A6Budget | UncertaintyConsumer::ValidationTolerance => match input {
            UncertaintyInput::MeasurementModel(_) => Ok(AdmittedUncertaintyUse {
                consumer,
                label: UseLabel::MeasurementUncertainty,
            }),
            UncertaintyInput::BetweenSourceSpread(spread) => Err(SpreadRefusal {
                code: Some(CODE_SPREAD_AS_UNCERTAINTY),
                reason: format!(
                    "BetweenSourceSpread `{}` ({} events) cannot be used as {} (spread is not measurement uncertainty; §34.7)",
                    spread.quantity_key(),
                    spread.event_count(),
                    consumer.as_str()
                ),
                repair: "supply a target-scoped §8.4 MeasurementModel, or restrict the spread to screening-prior or curation-flag use".to_owned(),
            }),
            UncertaintyInput::ModelResidual(res) => Err(SpreadRefusal::invalid(
                format!(
                    "ModelResidual for `{}` ({}) is a model discrepancy (§6.7, INV-DATA-95), never data uncertainty for {} (NL-01, NL-05)",
                    res.fitted_model_id(),
                    res.quantity_key(),
                    consumer.as_str()
                ),
                "keep ModelResidual in the model discrepancy bucket and supply a MeasurementModel for data uncertainty",
            )),
            UncertaintyInput::RowUnderDiscrepancy {
                row_id,
                discrepancies,
            } => {
                check_reference_row_admissibility(row_id, discrepancies)?;
                Err(SpreadRefusal::invalid(
                    format!(
                        "row `{row_id}` passed without a MeasurementModel cannot satisfy {}",
                        consumer.as_str()
                    ),
                    "supply a target-scoped MeasurementModel alongside resolved reference rows",
                ))
            }
        },
        UncertaintyConsumer::ScreeningPrior => match input {
            UncertaintyInput::BetweenSourceSpread(_) | UncertaintyInput::MeasurementModel(_) => {
                Ok(AdmittedUncertaintyUse {
                    consumer,
                    label: UseLabel::ScreeningPrior,
                })
            }
            UncertaintyInput::ModelResidual(res) => Err(SpreadRefusal::invalid(
                format!(
                    "ModelResidual `{}` cannot be reported as data screening spread (§34.7, INV-DATA-95)",
                    res.fitted_model_id()
                ),
                "use ModelResidual only as model discrepancy, never as empirical data spread",
            )),
            UncertaintyInput::RowUnderDiscrepancy {
                row_id,
                discrepancies,
            } => {
                check_reference_row_admissibility(row_id, discrepancies)?;
                Ok(AdmittedUncertaintyUse {
                    consumer,
                    label: UseLabel::ScreeningPrior,
                })
            }
        },
        UncertaintyConsumer::CurationFlag => match input {
            UncertaintyInput::BetweenSourceSpread(_)
            | UncertaintyInput::MeasurementModel(_)
            | UncertaintyInput::RowUnderDiscrepancy { .. } => Ok(AdmittedUncertaintyUse {
                consumer,
                label: UseLabel::CurationFlag,
            }),
            UncertaintyInput::ModelResidual(res) => Err(SpreadRefusal::invalid(
                format!(
                    "ModelResidual `{}` is a model residual, not a data uncertainty curation flag (§34.7, INV-DATA-95)",
                    res.fitted_model_id()
                ),
                "track model residuals separately from empirical data curation flags",
            )),
        },
    }
}

/// Convenience guard for §7.2 A6 budget consumers (accepts ONLY `MeasurementModel`).
pub fn require_a6_measurement_uncertainty<'a>(
    input: UncertaintyInput<'a>,
) -> Result<&'a MeasurementModel, SpreadRefusal> {
    evaluate_uncertainty_use(UncertaintyConsumer::A6Budget, input)?;
    match input {
        UncertaintyInput::MeasurementModel(m) => Ok(m),
        _ => unreachable!("A6Budget only admits MeasurementModel"),
    }
}

/// Convenience guard for validation tolerance consumers (accepts ONLY `MeasurementModel`).
pub fn require_validation_tolerance<'a>(
    input: UncertaintyInput<'a>,
) -> Result<&'a MeasurementModel, SpreadRefusal> {
    evaluate_uncertainty_use(UncertaintyConsumer::ValidationTolerance, input)?;
    match input {
        UncertaintyInput::MeasurementModel(m) => Ok(m),
        _ => unreachable!("ValidationTolerance only admits MeasurementModel"),
    }
}

/// Block any row referenced by an [`UnresolvedDiscrepancy`] from reference use (§34.7; BD-559.01).
pub fn check_reference_row_admissibility(
    row_id: &str,
    discrepancies: &[UnresolvedDiscrepancy],
) -> Result<(), SpreadRefusal> {
    for d in discrepancies {
        if d.blocks_row(row_id) {
            return Err(SpreadRefusal::invalid(
                format!(
                    "row `{row_id}` is blocked from reference use by unresolved discrepancy `{}` ({} disagreement(s))",
                    d.discrepancy_id(),
                    d.disagreements().len()
                ),
                "adjudicate the underlying two-key disagreements or exclude the discordant row from reference use",
            ));
        }
    }
    Ok(())
}

fn validate_token(s: &str, field: &str) -> Result<(), SpreadRefusal> {
    if s.trim().is_empty() || s.chars().any(|c| c == '\t' || c == '\n' || c == '\r' || c.is_control()) {
        return Err(SpreadRefusal::invalid(
            format!("field `{field}` must be non-blank without control/tab characters"),
            "supply clean printable field text",
        ));
    }
    Ok(())
}

fn split_tsv(line: &str) -> Result<(&str, &str), SpreadRefusal> {
    line.split_once('\t')
        .ok_or_else(|| SpreadRefusal::invalid("expected tab-separated field", "use `field\\tvalue`"))
}

fn parse_f64_bits(hex: &str) -> Result<f64, SpreadRefusal> {
    let bits = u64::from_str_radix(hex, 16)
        .map_err(|_| SpreadRefusal::invalid("invalid f64 hex bits", "use 16-char lowercase hex"))?;
    Ok(f64::from_bits(bits))
}

fn hex_32(bytes: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn unhex_32(hex: &str) -> Result<[u8; 32], SpreadRefusal> {
    if hex.len() != 64 {
        return Err(SpreadRefusal::invalid("expected 64-char hex id", "supply 32-byte canonical hex id"));
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)
            .map_err(|_| SpreadRefusal::invalid("invalid hex byte", "supply lowercase hex"))?;
    }
    Ok(out)
}
