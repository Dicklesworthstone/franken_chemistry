//! The asymptotic-range fitter and G-VV-CG1-02 (BD-058.05; plan §48.4).
//!
//! The slope gate applies only when the local orders of the last three refinement levels (the last two consecutive
//! local orders) agree within the CG1-02 bound, read from `fchem-gate-tolerances.toml` (fs-mms's
//! `ORDER_GATE_TOLERANCE`, 0.2). The qualified order is the least-squares slope over those three levels; every coarser
//! level is dropped as pre-asymptotic and written to the case record with its local order. The global least-squares fit
//! over the whole ladder is recorded as a diagnostic and is never the reported order.
//!
//! Local orders use the refinement ratio each pair of levels actually has, never an assumed 2. All arithmetic is
//! binary64 with platform `f64::ln`, so results are `BoundedApproximation` and replay `same-isa` (CONTRACT.md).

use super::tolerances::{Semantics, TolKey, ToleranceFile};
use super::{AuditVerdict, ChemAudit, GateId, StateView, exceeds};

/// The tolerance key of the asymptotic-range rule.
pub const CG1_02_KEY: TolKey = TolKey::gate(GateId::G_VV_CG1_02);

/// A refinement ladder: mesh parameters `h`, strictly decreasing, and their error norms.
#[derive(Debug, Clone, PartialEq)]
pub struct Ladder {
    hs: Vec<f64>,
    errors: Vec<f64>,
}

/// Why a ladder is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LadderError {
    /// `hs` and `errors` differ in length, or there are fewer than two levels (no local order).
    Shape(String),
    /// `h` is not strictly decreasing.
    Order,
    /// A value is not finite and positive.
    Domain(String),
}

impl std::fmt::Display for LadderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LadderError::Shape(d) => write!(f, "ladder shape: {d}"),
            LadderError::Order => f.write_str("ladder order: h must be strictly decreasing"),
            LadderError::Domain(d) => write!(f, "ladder domain: {d}"),
        }
    }
}

impl std::error::Error for LadderError {}

impl Ladder {
    /// Admit a ladder: equal lengths, at least two levels, strictly decreasing positive finite `h`, positive finite
    /// errors. (Qualification needs three levels; a two-level ladder is admitted and then not qualified.)
    pub fn new(hs: Vec<f64>, errors: Vec<f64>) -> Result<Ladder, LadderError> {
        if hs.len() != errors.len() {
            return Err(LadderError::Shape(format!(
                "{} h values vs {} errors",
                hs.len(),
                errors.len()
            )));
        }
        if hs.len() < 2 {
            return Err(LadderError::Shape("fewer than two levels".into()));
        }
        if let Some(v) = hs
            .iter()
            .chain(&errors)
            .find(|v| !(v.is_finite() && **v > 0.0))
        {
            return Err(LadderError::Domain(format!(
                "{v:e} is not finite and positive"
            )));
        }
        if hs.windows(2).any(|w| w[1] >= w[0]) {
            return Err(LadderError::Order);
        }
        Ok(Ladder { hs, errors })
    }

    /// The mesh parameters, coarsest first.
    #[must_use]
    pub fn hs(&self) -> &[f64] {
        &self.hs
    }

    /// The error norms.
    #[must_use]
    pub fn errors(&self) -> &[f64] {
        &self.errors
    }

    /// Number of levels.
    #[must_use]
    pub fn len(&self) -> usize {
        self.hs.len()
    }

    /// Never true for an admitted ladder.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.hs.is_empty()
    }

    /// `h_i / h_{i+1}` for each consecutive pair (read from the ladder, never assumed).
    #[must_use]
    pub fn refinement_ratios(&self) -> Vec<f64> {
        self.hs.windows(2).map(|w| w[0] / w[1]).collect()
    }

    /// The local order between levels `i` and `i+1`: `ln(e_i/e_{i+1}) / ln(h_i/h_{i+1})`.
    #[must_use]
    pub fn local_orders(&self) -> Vec<f64> {
        (0..self.len() - 1)
            .map(|i| {
                (self.errors[i] / self.errors[i + 1]).ln() / (self.hs[i] / self.hs[i + 1]).ln()
            })
            .collect()
    }

    /// The least-squares slope of `ln e` against `ln h` over levels `first..=last` (at least two levels).
    #[must_use]
    pub fn lsq_order(&self, first: usize, last: usize) -> f64 {
        let xs: Vec<f64> = self.hs[first..=last].iter().map(|h| h.ln()).collect();
        let ys: Vec<f64> = self.errors[first..=last].iter().map(|e| e.ln()).collect();
        let n = xs.len() as f64;
        let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
        let sxy: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
        let sxx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
        sxy / sxx
    }

    /// The global least-squares fit over every level: a diagnostic, never the reported order.
    #[must_use]
    pub fn global_fit(&self) -> f64 {
        self.lsq_order(0, self.len() - 1)
    }
}

/// A level dropped as pre-asymptotic, with the local order it has to the next finer level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DroppedLevel {
    /// 0-based level, coarsest first.
    pub level: usize,
    /// Its mesh parameter.
    pub h: f64,
    /// Its error norm.
    pub error: f64,
    /// Local order to level `level + 1`.
    pub local_order_to_next: f64,
}

/// The fitter's outcome on one ladder.
#[derive(Debug, Clone, PartialEq)]
pub enum FitOutcome {
    /// The last two local orders agree within the bound.
    Qualified {
        /// The least-squares order over the qualified window.
        order: f64,
        /// The qualified window `(first, last)` of levels: the three finest.
        window: (usize, usize),
        /// `|p_last − p_previous|`, at most the bound.
        agreement: f64,
    },
    /// Not qualified: never a pass.
    NotQualified {
        /// Why.
        reason: &'static str,
    },
}

/// The case record of one fit: local orders, ratios, outcome, dropped levels and the global-fit diagnostic.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseRecord {
    /// Local orders, coarsest pair first.
    pub local_orders: Vec<f64>,
    /// Refinement ratios, coarsest pair first.
    pub refinement_ratios: Vec<f64>,
    /// Qualified or not, and why.
    pub outcome: FitOutcome,
    /// Pre-asymptotic levels dropped from the qualified window (empty when not qualified).
    pub dropped: Vec<DroppedLevel>,
    /// The global least-squares fit, recorded for diagnosis only.
    pub global_fit_diagnostic: f64,
    /// The agreement bound used.
    pub bound: f64,
}

impl CaseRecord {
    /// The qualified order, if any.
    #[must_use]
    pub fn qualified_order(&self) -> Option<f64> {
        match self.outcome {
            FitOutcome::Qualified { order, .. } => Some(order),
            FitOutcome::NotQualified { .. } => None,
        }
    }
}

/// Why a fitter or rule could not be built from the tolerance file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FitterConfigError(pub String);

impl std::fmt::Display for FitterConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FitterConfigError {}

/// Not-qualified reasons.
pub const FEWER_THAN_THREE_LEVELS: &str = "fewer than three refinement levels";
/// Not-qualified reasons.
pub const LAST_ORDERS_DISAGREE: &str = "the last two local orders disagree beyond the bound";

/// The asymptotic-range fitter. Its bound comes from the CG1-02 tolerance entry (INV-VV-02).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsymptoticRangeFitter {
    bound: f64,
}

impl AsymptoticRangeFitter {
    /// A fitter with an explicit agreement bound (finite and positive).
    pub fn new(bound: f64) -> Result<AsymptoticRangeFitter, FitterConfigError> {
        if bound.is_finite() && bound > 0.0 {
            Ok(AsymptoticRangeFitter { bound })
        } else {
            Err(FitterConfigError(format!(
                "agreement bound {bound} is not finite and positive"
            )))
        }
    }

    /// The fitter configured from the CG1-02 entry of `tol`, which must be `numerical`.
    pub fn from_tolerances(
        tol: &ToleranceFile,
    ) -> Result<AsymptoticRangeFitter, FitterConfigError> {
        match tol.get(&CG1_02_KEY).map(|e| &e.semantics) {
            Some(Semantics::Numerical { bound, .. }) => AsymptoticRangeFitter::new(*bound),
            Some(other) => Err(FitterConfigError(format!(
                "the {CG1_02_KEY} entry is `{}`, not `numerical`",
                other.name()
            ))),
            None => Err(FitterConfigError(format!("no {CG1_02_KEY} entry"))),
        }
    }

    /// The agreement bound.
    #[must_use]
    pub const fn bound(&self) -> f64 {
        self.bound
    }

    /// Fit `ladder`: qualify the three finest levels or say why not, and record dropped levels.
    #[must_use]
    pub fn fit(&self, ladder: &Ladder) -> CaseRecord {
        let local_orders = ladder.local_orders();
        let n = ladder.len();
        let mut record = CaseRecord {
            refinement_ratios: ladder.refinement_ratios(),
            outcome: FitOutcome::NotQualified {
                reason: FEWER_THAN_THREE_LEVELS,
            },
            dropped: Vec::new(),
            global_fit_diagnostic: ladder.global_fit(),
            bound: self.bound,
            local_orders,
        };
        if n < 3 {
            return record;
        }
        let (prev, last) = (record.local_orders[n - 3], record.local_orders[n - 2]);
        let agreement = (last - prev).abs();
        if exceeds(agreement, self.bound) {
            record.outcome = FitOutcome::NotQualified {
                reason: LAST_ORDERS_DISAGREE,
            };
            return record;
        }
        record.dropped = (0..n - 3)
            .map(|level| DroppedLevel {
                level,
                h: ladder.hs()[level],
                error: ladder.errors()[level],
                local_order_to_next: record.local_orders[level],
            })
            .collect();
        record.outcome = FitOutcome::Qualified {
            order: ladder.lsq_order(n - 3, n - 1),
            window: (n - 3, n - 1),
            agreement,
        };
        record
    }
}

/// A convergence-order claim: the ladder, the levels the order was fitted over, and the reported order.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderClaim {
    /// The ladder.
    pub ladder: Ladder,
    /// First level used by the fit.
    pub first_level: usize,
    /// Last level used by the fit.
    pub last_level: usize,
    /// The order the implementation reports.
    pub reported: f64,
}

/// G-VV-CG1-02 as a gate: a claim passes only when it is fitted inside the qualified asymptotic range and reports that
/// range's order.
///
/// - A ladder that does not qualify gives `NotApplicable` (never a pass).
/// - Residual 1, against the CG1-02 `bound`: the largest `|p_i − q|` over the local orders inside the claimed fit range,
///   where `q` is the qualified order. A fit reaching into pre-asymptotic levels fails it (PD-04's global fit).
/// - Residual 2, against the entry's `error_enclosure`: `|reported − q|`. A claim that names the qualified range but
///   reports another number fails it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsymptoticRangeRule {
    fitter: AsymptoticRangeFitter,
    error_enclosure: f64,
}

impl AsymptoticRangeRule {
    /// The rule configured from the CG1-02 entry (bound and error enclosure).
    pub fn from_tolerances(tol: &ToleranceFile) -> Result<AsymptoticRangeRule, FitterConfigError> {
        let fitter = AsymptoticRangeFitter::from_tolerances(tol)?;
        let error_enclosure = tol
            .get(&CG1_02_KEY)
            .and_then(|e| e.error_enclosure())
            .ok_or_else(|| FitterConfigError(format!("no error_enclosure in {CG1_02_KEY}")))?;
        Ok(AsymptoticRangeRule {
            fitter,
            error_enclosure,
        })
    }

    /// The fitter.
    #[must_use]
    pub const fn fitter(&self) -> AsymptoticRangeFitter {
        self.fitter
    }

    /// The claim that the honest implementation reports for `ladder`: the qualified window and its order.
    #[must_use]
    pub fn honest_claim(&self, ladder: &Ladder) -> Option<OrderClaim> {
        match self.fitter.fit(ladder).outcome {
            FitOutcome::Qualified { order, window, .. } => Some(OrderClaim {
                ladder: ladder.clone(),
                first_level: window.0,
                last_level: window.1,
                reported: order,
            }),
            FitOutcome::NotQualified { .. } => None,
        }
    }

    /// The two residuals of `claim` (range, reported) and the qualified order, or the not-applicable reason.
    pub fn residuals(&self, claim: &OrderClaim) -> Result<(f64, f64, f64), &'static str> {
        let n = claim.ladder.len();
        if claim.first_level >= claim.last_level || claim.last_level >= n {
            return Err("the claimed fit range is not a range of at least two ladder levels");
        }
        let record = self.fitter.fit(&claim.ladder);
        let q = match record.outcome {
            FitOutcome::Qualified { order, .. } => order,
            FitOutcome::NotQualified { reason } => return Err(reason),
        };
        let range = record.local_orders[claim.first_level..claim.last_level]
            .iter()
            .map(|p| (p - q).abs())
            .fold(0.0_f64, f64::max);
        Ok((range, (claim.reported - q).abs(), q))
    }
}

impl ChemAudit for AsymptoticRangeRule {
    fn audit(&self, s: &StateView) -> AuditVerdict {
        let StateView::OrderClaim(claim) = s else {
            return AuditVerdict::NotApplicable {
                reason: "G-VV-CG1-02 audits an order claim",
            };
        };
        match self.residuals(claim) {
            Err(reason) => AuditVerdict::NotApplicable { reason },
            Ok((range, _, _)) if exceeds(range, self.fitter.bound) => AuditVerdict::Fail {
                gate: GateId::G_VV_CG1_02,
                residual: range,
                bound: self.fitter.bound,
            },
            Ok((_, reported, _)) if exceeds(reported, self.error_enclosure) => AuditVerdict::Fail {
                gate: GateId::G_VV_CG1_02,
                residual: reported,
                bound: self.error_enclosure,
            },
            Ok(_) => AuditVerdict::Pass,
        }
    }
}
