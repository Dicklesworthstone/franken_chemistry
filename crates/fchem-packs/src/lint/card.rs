//! The species-thermo and kinetics card lint: G-VV-CG0-09's M0 lint arm (plan §48.3; CG0-05 (i); R6X review, S06).
//!
//! Species card (NASA-9, per temperature range): dh/dT = c_p and ds/dT = c_p/T to 1e-10, g = h − Ts to 1e-10, and
//! range-boundary jumps of c_p/R, H/(RT) and S/R no larger than the card's declared bound. The card holds c_p, h, s and
//! g as separate coefficient sets (so h-coefficients inconsistent with c_p, PD-18, are representable); a `nasa9` range
//! derives all four analytically from the seven a-coefficients and the two integration constants. Derivatives are
//! analytic (no finite differences). Each identity is evaluated at the range's endpoints and 16 evenly spaced interior
//! points (BD-053.05 default), and its residual is |lhs − rhs| divided by the sum of the magnitudes of every term on
//! both sides, the scale of the IEEE-754 evaluation error, so the tolerance is unit-free and does not depend on how
//! much the polynomial cancels.
//!
//! Kinetics card: every reversible reaction satisfies |ln(k_f/k_r) − ln K_c| ≤ 1e-12 with K_a = exp(−Δ_rG°/RT) and
//! K_c = K_a·Πᵢ(c°ᵢ)^νᵢ, νᵢ = βᵢ − αᵢ, under the card's declared rate convention: a concentration form with its
//! unit and per-species standard concentrations (each converted into the card's unit by the declared factor in one
//! binary64 multiplication: a 1 mol/L standard is 1000 mol/m³, never a normalization by 1 mol/m³), or an activity
//! form, which compares with K_a. A kinetics card with no declared rate convention fails the lint.
//!
//! Numbers are binary64. The polynomial identities are `BoundedApproximation` under an IEEE-754 rounding bound; `ln`
//! and `exp` are the platform's, so replay is same-isa. Nothing here mints `Verified`: a passing card is consistent,
//! not true. The bridge arm (`fchem-thermo-bridge`, M2) and CG0-05 itself (M2) are not here. A finding is
//! `Rule::CardLint`, uncatalogued (§29.6 names no code for CG0-09).

use crate::refusal::{Refusal, Result, Rule};
use std::collections::BTreeMap;

/// The molar gas constant, J/(mol·K) (exact in the 2019 SI).
pub const R: f64 = 8.314_462_618;
/// CG0-09 species tolerance.
pub const SPECIES_TOL: f64 = 1e-10;
/// CG0-09 kinetics tolerance.
pub const KINETICS_TOL: f64 = 1e-12;
/// Interior evaluation points per range (BD-053.05 default), besides the two endpoints.
pub const INTERIOR_POINTS: usize = 16;

/// The check a card finding belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CardCheck {
    /// A malformed card: no ranges, a non-finite number, a non-positive or reversed range, ranges that are not
    /// contiguous, a missing or invalid declared bound, a rate constant ≤ 0, a species with no standard concentration.
    Structure,
    /// dh/dT = c_p.
    DhDt,
    /// ds/dT = c_p/T.
    DsDt,
    /// g = h − Ts.
    Gibbs,
    /// A range-boundary jump above the declared bound.
    BoundaryJump,
    /// A kinetics card with no declared rate convention.
    RateConvention,
    /// k_f/k_r = K_c(ΔG°, c°).
    DetailedBalance,
}

impl CardCheck {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Structure => "structure",
            Self::DhDt => "dh-dt",
            Self::DsDt => "ds-dt",
            Self::Gibbs => "gibbs",
            Self::BoundaryJump => "boundary-jump",
            Self::RateConvention => "rate-convention",
            Self::DetailedBalance => "detailed-balance",
        }
    }
}

/// One failing check: where, the worst residual and the tolerance it broke.
#[derive(Clone, Debug, PartialEq)]
pub struct CardFinding {
    pub check: CardCheck,
    pub card: String,
    pub at: String,
    pub residual: f64,
    pub tolerance: f64,
    pub refusal: Refusal,
}

/// The worst residual one check saw, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct Worst {
    pub residual: f64,
    pub at: String,
}

/// A card lint result: every check's worst residual (logged on pass and fail) and the findings.
#[derive(Clone, Debug, PartialEq)]
pub struct CardReport {
    pub card: String,
    pub worst: BTreeMap<CardCheck, Worst>,
    pub findings: Vec<CardFinding>,
}

impl CardReport {
    fn new(card: &str) -> Self {
        Self {
            card: card.to_owned(),
            worst: BTreeMap::new(),
            findings: Vec::new(),
        }
    }

    pub fn passed(&self) -> bool {
        self.findings.is_empty()
    }

    /// `Ok` on a clean card, else the first finding's refusal.
    pub fn into_result(self) -> Result<()> {
        match self.findings.into_iter().next() {
            None => Ok(()),
            Some(f) => Err(f.refusal),
        }
    }

    pub fn failed(&self, check: CardCheck) -> bool {
        self.findings.iter().any(|f| f.check == check)
    }

    fn see(&mut self, check: CardCheck, residual: f64, at: &str) {
        let worse = self
            .worst
            .get(&check)
            .is_none_or(|w| residual > w.residual || residual.is_nan());
        if worse {
            self.worst.insert(
                check,
                Worst {
                    residual,
                    at: at.to_owned(),
                },
            );
        }
    }

    fn fail(&mut self, check: CardCheck, at: String, residual: f64, tolerance: f64, why: String) {
        let refusal = Refusal::new(
            Rule::CardLint,
            format!("{} {}: {why}", self.card, check.as_str()),
            "repair the card's coefficients or declarations; G-VV-CG0-09 lints every card before it is used",
        );
        self.findings.push(CardFinding {
            check,
            card: self.card.clone(),
            at,
            residual,
            tolerance,
            refusal,
        });
    }

    fn structure(&mut self, why: String) {
        self.fail(CardCheck::Structure, "card".into(), f64::NAN, 0.0, why);
    }
}

/// |lhs − rhs| over the sum of every term's magnitude (0 when both sides vanish). When a term or that sum overflows,
/// the identity cannot be evaluated in binary64 and the residual is NaN, a failure (fail closed): an infinite scale
/// would otherwise divide any finite mismatch down to 0.
fn residual(lhs: &[f64], rhs: &[f64]) -> f64 {
    let l: f64 = lhs.iter().sum();
    let r: f64 = rhs.iter().sum();
    let scale: f64 = lhs.iter().chain(rhs).map(|t| t.abs()).sum();
    if !scale.is_finite() {
        return f64::NAN;
    }
    let diff = (l - r).abs();
    if diff == 0.0 { 0.0 } else { diff / scale }
}

// ---------------------------------------------------------------------------------------------------------------
// Species cards.

/// One temperature range of a NASA-9 species card, with c_p, h, s and g as separate coefficient sets (dimensionless,
/// divided by R; T in kelvin):
///
/// - `cp`: c_p/R = cp₀/T² + cp₁/T + cp₂ + cp₃T + cp₄T² + cp₅T³ + cp₆T⁴
/// - `h`: H/R = h₀/T + h₁ ln T + h₂ + h₃T + h₄T² + h₅T³ + h₆T⁴ + h₇T⁵
/// - `s`: S/R = s₀/T² + s₁/T + s₂ ln T + s₃ + s₄T + s₅T² + s₆T³ + s₇T⁴
/// - `g`: G/R = g₀/T + g₁ ln T + g₂ T ln T + g₃ + g₄T + g₅T² + g₆T³ + g₇T⁴ + g₈T⁵
#[derive(Clone, Debug, PartialEq)]
pub struct ThermoRange {
    pub t_lo: f64,
    pub t_hi: f64,
    pub cp: [f64; 7],
    pub h: [f64; 8],
    pub s: [f64; 8],
    pub g: [f64; 9],
}

impl ThermoRange {
    /// The four sets derived analytically from NASA-9 a₁…a₇, b₁ (enthalpy) and b₂ (entropy) (McBride, Zehe and Gordon
    /// 2002): H/RT = −a₁T⁻² + a₂ ln T/T + a₃ + a₄T/2 + a₅T²/3 + a₆T³/4 + a₇T⁴/5 + b₁/T and S/R = −a₁T⁻²/2 − a₂/T +
    /// a₃ ln T + a₄T + a₅T²/2 + a₆T³/3 + a₇T⁴/4 + b₂.
    pub fn from_nasa9(t_lo: f64, t_hi: f64, a: [f64; 7], b1: f64, b2: f64) -> Self {
        let [a1, a2, a3, a4, a5, a6, a7] = a;
        Self {
            t_lo,
            t_hi,
            cp: a,
            h: [-a1, a2, b1, a3, a4 / 2.0, a5 / 3.0, a6 / 4.0, a7 / 5.0],
            s: [-a1 / 2.0, -a2, a3, b2, a4, a5 / 2.0, a6 / 3.0, a7 / 4.0],
            g: [
                -a1 / 2.0,
                a2,
                -a3,
                b1 + a2,
                a3 - b2,
                -a4 / 2.0,
                -a5 / 6.0,
                -a6 / 12.0,
                -a7 / 20.0,
            ],
        }
    }

    fn cp_terms(&self, t: f64) -> [f64; 7] {
        let c = &self.cp;
        [
            c[0] / (t * t),
            c[1] / t,
            c[2],
            c[3] * t,
            c[4] * t * t,
            c[5] * t * t * t,
            c[6] * t * t * t * t,
        ]
    }

    fn h_terms(&self, t: f64) -> [f64; 8] {
        let h = &self.h;
        [
            h[0] / t,
            h[1] * t.ln(),
            h[2],
            h[3] * t,
            h[4] * t * t,
            h[5] * t * t * t,
            h[6] * t * t * t * t,
            h[7] * t * t * t * t * t,
        ]
    }

    fn s_terms(&self, t: f64) -> [f64; 8] {
        let s = &self.s;
        [
            s[0] / (t * t),
            s[1] / t,
            s[2] * t.ln(),
            s[3],
            s[4] * t,
            s[5] * t * t,
            s[6] * t * t * t,
            s[7] * t * t * t * t,
        ]
    }

    fn g_terms(&self, t: f64) -> [f64; 9] {
        let g = &self.g;
        [
            g[0] / t,
            g[1] * t.ln(),
            g[2] * t * t.ln(),
            g[3],
            g[4] * t,
            g[5] * t * t,
            g[6] * t * t * t,
            g[7] * t * t * t * t,
            g[8] * t * t * t * t * t,
        ]
    }

    /// d(H/R)/dT, term by term (analytic).
    fn dh_terms(&self, t: f64) -> [f64; 7] {
        let h = &self.h;
        [
            -h[0] / (t * t),
            h[1] / t,
            h[3],
            2.0 * h[4] * t,
            3.0 * h[5] * t * t,
            4.0 * h[6] * t * t * t,
            5.0 * h[7] * t * t * t * t,
        ]
    }

    /// d(S/R)/dT, term by term (analytic).
    fn ds_terms(&self, t: f64) -> [f64; 7] {
        let s = &self.s;
        [
            -2.0 * s[0] / (t * t * t),
            -s[1] / (t * t),
            s[2] / t,
            s[4],
            2.0 * s[5] * t,
            3.0 * s[6] * t * t,
            4.0 * s[7] * t * t * t,
        ]
    }

    /// c_p/R at `t`.
    pub fn cp_over_r(&self, t: f64) -> f64 {
        self.cp_terms(t).iter().sum()
    }

    /// H/(RT) at `t`.
    pub fn h_over_rt(&self, t: f64) -> f64 {
        self.h_terms(t).iter().sum::<f64>() / t
    }

    /// S/R at `t`.
    pub fn s_over_r(&self, t: f64) -> f64 {
        self.s_terms(t).iter().sum()
    }

    /// The evaluation points: both endpoints and [`INTERIOR_POINTS`] evenly spaced interior points.
    pub fn points(&self) -> Vec<f64> {
        let n = INTERIOR_POINTS + 1;
        let mut out = vec![self.t_lo];
        for j in 1..n {
            out.push(self.t_lo + (self.t_hi - self.t_lo) * j as f64 / n as f64);
        }
        out.push(self.t_hi);
        out
    }

    fn numbers(&self) -> impl Iterator<Item = f64> + '_ {
        [self.t_lo, self.t_hi]
            .into_iter()
            .chain(self.cp)
            .chain(self.h)
            .chain(self.s)
            .chain(self.g)
    }
}

/// A NASA-9 species-thermo card.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeciesCard {
    pub id: String,
    /// The declared bound on |jump| of c_p/R, H/(RT) and S/R at each range boundary.
    pub boundary_bound: Option<f64>,
    pub ranges: Vec<ThermoRange>,
}

pub const SPECIES_SCHEMA: &str = "fchem.species-thermo-card.v1";
pub const KINETICS_SCHEMA: &str = "fchem.kinetics-card.v1";

fn bad(schema: &str, why: String) -> Refusal {
    Refusal::new(
        Rule::CardLint,
        format!("{schema}: {why}"),
        "write the card in its schema: one tab-separated field per cell, decimal numbers",
    )
}

fn numbers<const N: usize>(schema: &str, cells: &[&str]) -> Result<[f64; N]> {
    if cells.len() != N {
        return Err(bad(
            schema,
            format!("expected {N} numbers, got {}", cells.len()),
        ));
    }
    let mut out = [0.0; N];
    for (slot, cell) in out.iter_mut().zip(cells) {
        *slot = cell
            .parse()
            .map_err(|_| bad(schema, format!("not a number: {cell:?}")))?;
    }
    Ok(out)
}

fn join(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{v:e}"))
        .collect::<Vec<_>>()
        .join("\t")
}

impl SpeciesCard {
    /// Parse a card. A range is either one `nasa9` line (a₁…a₇, b₁, b₂) or all four of `cp`, `h`, `s`, `g`.
    pub fn parse(text: &str) -> Result<Self> {
        let s = SPECIES_SCHEMA;
        let mut lines = text.lines();
        if lines.next() != Some(s) {
            return Err(bad(s, "wrong schema line".into()));
        }
        let mut id = None;
        let mut bound = None;
        type Partial = (
            f64,
            f64,
            Option<[f64; 7]>,
            Option<[f64; 8]>,
            Option<[f64; 8]>,
            Option<[f64; 9]>,
        );
        let mut ranges: Vec<Partial> = Vec::new();
        for line in lines {
            let cells: Vec<&str> = line.split('\t').collect();
            let (tag, rest) = cells
                .split_first()
                .ok_or_else(|| bad(s, "empty line".into()))?;
            match *tag {
                "card" if id.is_none() && rest.len() == 1 => id = Some(rest[0].to_owned()),
                "boundary_jump_bound" if bound.is_none() => {
                    bound = Some(numbers::<1>(s, rest)?[0]);
                }
                "range" => {
                    let [lo, hi] = numbers::<2>(s, rest)?;
                    ranges.push((lo, hi, None, None, None, None));
                }
                other => {
                    let r = ranges
                        .last_mut()
                        .ok_or_else(|| bad(s, format!("{other:?} line before any range")))?;
                    match other {
                        // Either one `nasa9` line or the four explicit sets: a `nasa9` line after any of them would
                        // silently replace what the card states.
                        "nasa9"
                            if r.2.is_none() && r.3.is_none() && r.4.is_none() && r.5.is_none() =>
                        {
                            let v = numbers::<9>(s, rest)?;
                            let d = ThermoRange::from_nasa9(
                                r.0,
                                r.1,
                                [v[0], v[1], v[2], v[3], v[4], v[5], v[6]],
                                v[7],
                                v[8],
                            );
                            *r = (r.0, r.1, Some(d.cp), Some(d.h), Some(d.s), Some(d.g));
                        }
                        "cp" if r.2.is_none() => r.2 = Some(numbers::<7>(s, rest)?),
                        "h" if r.3.is_none() => r.3 = Some(numbers::<8>(s, rest)?),
                        "s" if r.4.is_none() => r.4 = Some(numbers::<8>(s, rest)?),
                        "g" if r.5.is_none() => r.5 = Some(numbers::<9>(s, rest)?),
                        _ => return Err(bad(s, format!("unexpected line {line:?}"))),
                    }
                }
            }
        }
        let ranges = ranges
            .into_iter()
            .enumerate()
            .map(|(i, r)| match r {
                (t_lo, t_hi, Some(cp), Some(h), Some(sv), Some(g)) => Ok(ThermoRange {
                    t_lo,
                    t_hi,
                    cp,
                    h,
                    s: sv,
                    g,
                }),
                _ => Err(bad(s, format!("range {i} lacks cp, h, s or g"))),
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            id: id.ok_or_else(|| bad(s, "no card line".into()))?,
            boundary_bound: bound,
            ranges,
        })
    }

    /// Canonical text in the explicit form (`cp`, `h`, `s`, `g` per range); numbers in shortest round-trip notation.
    pub fn encode(&self) -> String {
        let mut out = format!("{SPECIES_SCHEMA}\ncard\t{}\n", self.id);
        if let Some(b) = self.boundary_bound {
            out.push_str(&format!("boundary_jump_bound\t{b:e}\n"));
        }
        for r in &self.ranges {
            out.push_str(&format!(
                "range\t{}\ncp\t{}\nh\t{}\ns\t{}\ng\t{}\n",
                join(&[r.t_lo, r.t_hi]),
                join(&r.cp),
                join(&r.h),
                join(&r.s),
                join(&r.g)
            ));
        }
        out
    }
}

/// Lint a species card: structure, then per range dh/dT, ds/dT and g at every evaluation point, then the boundary
/// jumps. Each check reports its worst residual; each failing check makes one finding per range or boundary.
pub fn lint_species(card: &SpeciesCard) -> CardReport {
    let mut report = CardReport::new(&card.id);
    if card.ranges.is_empty() {
        report.structure("no temperature range".into());
        return report;
    }
    let bound = match card.boundary_bound {
        Some(b) if b.is_finite() && b >= 0.0 => b,
        Some(b) => {
            report.structure(format!(
                "declared boundary bound {b} is not finite and non-negative"
            ));
            return report;
        }
        None => {
            report.structure("no declared boundary_jump_bound".into());
            return report;
        }
    };
    for (i, r) in card.ranges.iter().enumerate() {
        if r.numbers().any(|v| !v.is_finite()) {
            report.structure(format!("range {i} holds a non-finite number"));
        } else if r.t_lo <= 0.0 || r.t_lo >= r.t_hi {
            report.structure(format!(
                "range {i} [{}, {}] is not 0 < T_lo < T_hi",
                r.t_lo, r.t_hi
            ));
        }
        if let Some(next) = card.ranges.get(i + 1)
            && next.t_lo != r.t_hi
        {
            report.structure(format!(
                "range {i} ends at {} but range {} starts at {}",
                r.t_hi,
                i + 1,
                next.t_lo
            ));
        }
    }
    if !report.findings.is_empty() {
        return report;
    }
    for (i, r) in card.ranges.iter().enumerate() {
        let mut worst: BTreeMap<CardCheck, (f64, f64)> = BTreeMap::new();
        for t in r.points() {
            let cp = r.cp_terms(t);
            let cp_over_t: Vec<f64> = cp.iter().map(|c| c / t).collect();
            let h = r.h_terms(t);
            let ts: Vec<f64> = r.s_terms(t).iter().map(|v| v * t).collect();
            let h_minus_ts: Vec<f64> = h.iter().copied().chain(ts.iter().map(|v| -v)).collect();
            for (check, res) in [
                (CardCheck::DhDt, residual(&r.dh_terms(t), &cp)),
                (CardCheck::DsDt, residual(&r.ds_terms(t), &cp_over_t)),
                (CardCheck::Gibbs, residual(&r.g_terms(t), &h_minus_ts)),
            ] {
                let entry = worst.entry(check).or_insert((0.0, t));
                if res > entry.0 || res.is_nan() {
                    *entry = (res, t);
                }
            }
        }
        for (check, (res, t)) in worst {
            let at = format!("range {i}, T = {t} K");
            report.see(check, res, &at);
            if res.is_nan() || res > SPECIES_TOL {
                let what = match check {
                    CardCheck::DhDt => "dh/dT differs from c_p",
                    CardCheck::DsDt => "ds/dT differs from c_p/T",
                    _ => "g differs from h - Ts",
                };
                report.fail(
                    check,
                    at.clone(),
                    res,
                    SPECIES_TOL,
                    format!("{what} at {at}: relative residual {res:e} > {SPECIES_TOL:e}"),
                );
            }
        }
    }
    for (i, pair) in card.ranges.windows(2).enumerate() {
        let t = pair[0].t_hi;
        let jumps = [
            ("c_p/R", pair[0].cp_over_r(t) - pair[1].cp_over_r(t)),
            ("H/(RT)", pair[0].h_over_rt(t) - pair[1].h_over_rt(t)),
            ("S/R", pair[0].s_over_r(t) - pair[1].s_over_r(t)),
        ];
        let (mut name, mut jump) = ("c_p/R", 0.0_f64);
        for (n, j) in jumps {
            if j.abs() > jump || j.is_nan() {
                (name, jump) = (n, j.abs());
            }
        }
        let at = format!("boundary {i}|{}, T = {t} K, {name}", i + 1);
        report.see(CardCheck::BoundaryJump, jump, &at);
        if jump.is_nan() || jump > bound {
            report.fail(
                CardCheck::BoundaryJump,
                at.clone(),
                jump,
                bound,
                format!("jump {jump:e} at {at} exceeds the declared bound {bound:e}"),
            );
        }
    }
    report
}

// ---------------------------------------------------------------------------------------------------------------
// Kinetics cards.

/// A concentration unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConcUnit {
    MolPerM3,
    MolPerL,
}

impl ConcUnit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MolPerM3 => "mol/m3",
            Self::MolPerL => "mol/L",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::MolPerM3, Self::MolPerL]
            .into_iter()
            .find(|u| u.as_str() == text)
    }

    /// One unit in mol/m³ (exact: 1 mol/L = 1000 mol/m³).
    pub const fn in_mol_per_m3(self) -> f64 {
        match self {
            Self::MolPerM3 => 1.0,
            Self::MolPerL => 1000.0,
        }
    }

    /// The factor that turns a concentration in `self` into one in `to`.
    pub fn factor_to(self, to: Self) -> f64 {
        self.in_mol_per_m3() / to.in_mol_per_m3()
    }
}

/// A standard concentration as declared: its value and its own unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standard {
    pub value: f64,
    pub unit: ConcUnit,
}

/// The declared rate convention (CG0-05: concentration or activity form, with the standard concentrations).
#[derive(Clone, Debug, PartialEq)]
pub enum RateConvention {
    /// Mass-action rate constants in `unit`; each species' standard concentration.
    Concentration {
        unit: ConcUnit,
        standards: BTreeMap<String, Standard>,
    },
    /// Activity-form rate constants under a declared common convention: k_f/k_r compares with K_a.
    Activity,
}

/// One reversible reaction: reactants αᵢ and products βᵢ as (species, stoichiometric coefficient), Δ_rG° in J/mol at
/// the card's temperature, and the forward and reverse rate constants in the card's units.
#[derive(Clone, Debug, PartialEq)]
pub struct Reaction {
    pub id: String,
    pub reactants: Vec<(String, u32)>,
    pub products: Vec<(String, u32)>,
    pub delta_g: f64,
    pub k_f: f64,
    pub k_r: f64,
}

impl Reaction {
    /// νᵢ = βᵢ − αᵢ per species.
    pub fn nu(&self) -> BTreeMap<String, i64> {
        let mut nu: BTreeMap<String, i64> = BTreeMap::new();
        for (sp, n) in &self.reactants {
            *nu.entry(sp.clone()).or_insert(0) -= i64::from(*n);
        }
        for (sp, n) in &self.products {
            *nu.entry(sp.clone()).or_insert(0) += i64::from(*n);
        }
        nu
    }

    /// The total order of one side, in i64 (a parsed coefficient is any u32, so an i32 sum could wrap).
    fn order(side: &[(String, u32)]) -> i64 {
        side.iter().map(|(_, n)| i64::from(*n)).sum()
    }
}

/// A kinetics card.
#[derive(Clone, Debug, PartialEq)]
pub struct KineticsCard {
    pub id: String,
    /// Kelvin.
    pub temperature: f64,
    pub convention: Option<RateConvention>,
    pub reactions: Vec<Reaction>,
}

fn side(schema: &str, text: &str) -> Result<Vec<(String, u32)>> {
    text.split('+')
        .map(|term| {
            let (sp, n) = term
                .split_once(':')
                .ok_or_else(|| bad(schema, format!("stoichiometry {term:?} is not species:n")))?;
            let n: u32 = n
                .parse()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| bad(schema, format!("coefficient {n:?}")))?;
            if sp.is_empty() {
                return Err(bad(schema, "empty species name".into()));
            }
            Ok((sp.to_owned(), n))
        })
        .collect()
}

fn side_text(side: &[(String, u32)]) -> String {
    side.iter()
        .map(|(s, n)| format!("{s}:{n}"))
        .collect::<Vec<_>>()
        .join("+")
}

impl KineticsCard {
    pub fn parse(text: &str) -> Result<Self> {
        let k = KINETICS_SCHEMA;
        let mut lines = text.lines();
        if lines.next() != Some(k) {
            return Err(bad(k, "wrong schema line".into()));
        }
        let mut id = None;
        let mut temperature = None;
        let mut convention: Option<RateConvention> = None;
        let mut reactions = Vec::new();
        for line in lines {
            let cells: Vec<&str> = line.split('\t').collect();
            match cells.as_slice() {
                ["card", name] if id.is_none() => id = Some((*name).to_owned()),
                ["temperature", t] if temperature.is_none() => {
                    temperature = Some(numbers::<1>(k, &[*t])?[0]);
                }
                ["rate_convention", "activity"] if convention.is_none() => {
                    convention = Some(RateConvention::Activity);
                }
                ["rate_convention", "concentration", unit] if convention.is_none() => {
                    convention = Some(RateConvention::Concentration {
                        unit: ConcUnit::parse(unit)
                            .ok_or_else(|| bad(k, format!("unit {unit:?}")))?,
                        standards: BTreeMap::new(),
                    });
                }
                ["standard", species, value, unit] => {
                    let Some(RateConvention::Concentration { standards, .. }) = &mut convention
                    else {
                        return Err(bad(
                            k,
                            "a standard concentration outside a concentration convention".into(),
                        ));
                    };
                    let standard = Standard {
                        value: numbers::<1>(k, &[*value])?[0],
                        unit: ConcUnit::parse(unit)
                            .ok_or_else(|| bad(k, format!("unit {unit:?}")))?,
                    };
                    if standards.insert((*species).to_owned(), standard).is_some() {
                        return Err(bad(k, format!("two standards for {species}")));
                    }
                }
                ["reaction", rid, lhs, rhs, dg, kf, kr] => {
                    let [delta_g, k_f, k_r] = numbers::<3>(k, &[*dg, *kf, *kr])?;
                    reactions.push(Reaction {
                        id: (*rid).to_owned(),
                        reactants: side(k, lhs)?,
                        products: side(k, rhs)?,
                        delta_g,
                        k_f,
                        k_r,
                    });
                }
                _ => return Err(bad(k, format!("unexpected line {line:?}"))),
            }
        }
        Ok(Self {
            id: id.ok_or_else(|| bad(k, "no card line".into()))?,
            temperature: temperature.ok_or_else(|| bad(k, "no temperature line".into()))?,
            convention,
            reactions,
        })
    }

    pub fn encode(&self) -> String {
        let mut out = format!(
            "{KINETICS_SCHEMA}\ncard\t{}\ntemperature\t{:e}\n",
            self.id, self.temperature
        );
        match &self.convention {
            None => {}
            Some(RateConvention::Activity) => out.push_str("rate_convention\tactivity\n"),
            Some(RateConvention::Concentration { unit, standards }) => {
                out.push_str(&format!(
                    "rate_convention\tconcentration\t{}\n",
                    unit.as_str()
                ));
                for (sp, st) in standards {
                    out.push_str(&format!(
                        "standard\t{sp}\t{:e}\t{}\n",
                        st.value,
                        st.unit.as_str()
                    ));
                }
            }
        }
        for r in &self.reactions {
            out.push_str(&format!(
                "reaction\t{}\t{}\t{}\t{:e}\t{:e}\t{:e}\n",
                r.id,
                side_text(&r.reactants),
                side_text(&r.products),
                r.delta_g,
                r.k_f,
                r.k_r
            ));
        }
        out
    }

    /// The same card with rate constants expressed in `to` (a concentration convention only). A mass-action rate
    /// constant of order n carries concentration^(1−n): it scales by f^(1−n), f the concentration factor. Standards keep
    /// their declared units. Refuses an activity or undeclared convention (nothing to convert), and a reaction whose
    /// exponent 1 − n does not fit an i32.
    pub fn in_unit(&self, to: ConcUnit) -> Result<Self> {
        let Some(RateConvention::Concentration { unit, standards }) = &self.convention else {
            return Err(bad(
                KINETICS_SCHEMA,
                "only a concentration-form card converts units".into(),
            ));
        };
        let f = unit.factor_to(to);
        let scale = |id: &str, side: &[(String, u32)]| -> Result<f64> {
            let order = Reaction::order(side);
            let exponent = i32::try_from(1 - order).map_err(|_| {
                bad(
                    KINETICS_SCHEMA,
                    format!("reaction {id}: order {order} is out of range for a unit conversion"),
                )
            })?;
            // fs-math's pinned multiply order, not the platform `powi` (CG5-03, PD-41).
            Ok(fs_math::det::powi(f, exponent))
        };
        let reactions = self
            .reactions
            .iter()
            .map(|r| {
                Ok(Reaction {
                    k_f: r.k_f * scale(&r.id, &r.reactants)?,
                    k_r: r.k_r * scale(&r.id, &r.products)?,
                    ..r.clone()
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            convention: Some(RateConvention::Concentration {
                unit: to,
                standards: standards.clone(),
            }),
            reactions,
            ..self.clone()
        })
    }
}

/// ln K_c for one reaction under a convention, or why it cannot be formed.
pub fn ln_kc(
    reaction: &Reaction,
    temperature: f64,
    convention: &RateConvention,
) -> std::result::Result<f64, String> {
    let ln_ka = -reaction.delta_g / (R * temperature);
    match convention {
        RateConvention::Activity => Ok(ln_ka),
        RateConvention::Concentration { unit, standards } => {
            let mut ln = ln_ka;
            for (sp, nu) in reaction.nu() {
                if nu == 0 {
                    continue;
                }
                let st = standards.get(&sp).ok_or_else(|| {
                    format!("species {sp} has no declared standard concentration")
                })?;
                let c0 = st.value * st.unit.factor_to(*unit);
                if c0 <= 0.0 || !c0.is_finite() {
                    return Err(format!("standard concentration of {sp} is {c0}"));
                }
                ln += nu as f64 * c0.ln();
            }
            Ok(ln)
        }
    }
}

/// Lint a kinetics card: a declared rate convention, then |ln(k_f/k_r) − ln K_c| ≤ 1e-12 per reaction.
pub fn lint_kinetics(card: &KineticsCard) -> CardReport {
    let mut report = CardReport::new(&card.id);
    let Some(convention) = &card.convention else {
        report.fail(
            CardCheck::RateConvention,
            "card".into(),
            f64::NAN,
            0.0,
            "the card declares no rate convention (concentration form with standards, or activity form)".into(),
        );
        return report;
    };
    if card.temperature <= 0.0 || !card.temperature.is_finite() {
        report.structure(format!("temperature {} K", card.temperature));
        return report;
    }
    for r in &card.reactions {
        let positive = |k: f64| k > 0.0 && k.is_finite();
        if !positive(r.k_f) || !positive(r.k_r) || !r.delta_g.is_finite() {
            report.structure(format!(
                "reaction {}: k_f = {}, k_r = {}, delta_g = {}",
                r.id, r.k_f, r.k_r, r.delta_g
            ));
            continue;
        }
        let ln_kc = match ln_kc(r, card.temperature, convention) {
            Ok(v) => v,
            Err(why) => {
                report.structure(format!("reaction {}: {why}", r.id));
                continue;
            }
        };
        let res = (r.k_f.ln() - r.k_r.ln() - ln_kc).abs();
        let at = format!("reaction {}", r.id);
        report.see(CardCheck::DetailedBalance, res, &at);
        if res.is_nan() || res > KINETICS_TOL {
            report.fail(
                CardCheck::DetailedBalance,
                at.clone(),
                res,
                KINETICS_TOL,
                format!(
                    "{at}: |ln(k_f/k_r) - ln K_c| = {res:.9} > {KINETICS_TOL:e} (ln K_c = {ln_kc:.9})"
                ),
            );
        }
    }
    report
}
