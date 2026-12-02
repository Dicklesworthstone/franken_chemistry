//! The single-ISA branch (BD-062.02; plan §45.4, §54.0 rules 2 and 7, §54.10, §56.0 rule 4; ADR-113; OPEN-SUB-102).
//!
//! An [`IsaMatrix`] says how many recorded rch lanes each ISA has. With no aarch64 lane the single-ISA branch holds:
//! [`obligations`] lists CG5-02's per-ISA, per-mode arms live where a lane exists and the cross-ISA arm as a
//! [`DeferredCapability`] with an owner, a date and its acquisition. A deferred arm's disposition is `NotApplicable`
//! and a live arm not yet run is `Pending`; neither ever counts as `CriterionMet` (G-VV-100): [`record`] refuses to
//! record a deferred arm as met or live, and [`check_records`] finds a record that does.
//!
//! [`check_declarations`] is the branch's declaration rule: on the single-ISA branch an operation row that claims
//! `cross-isa` outright is refused (no `cross-isa` claim is minted without the cross-ISA arm run); a would-be
//! `cross-isa` row passes only when it is declared `same-isa` (`DeterministicPerIsa`, the cell's "fails closed" text or
//! the section's branch marker) and its portability names the live ISA's lane and no other ISA.
//!
//! BD-027's matrix (`docs/delivery/CI.md`) does not exist yet. [`IsaMatrix::parse`] reads the table it is expected to
//! carry ([U] format: a Markdown table with `ISA` and `Recorded lanes` columns); until BD-027 lands, the branch record
//! `docs/delivery/SINGLE_ISA_BRANCH.md` carries that table (BD-027 OPEN).
//!
//! What green does NOT prove: that the recorded matrix matches the fleet (the record is an observation, dated), or
//! that any live arm passed (that is CG5-02's run, BD-062.03 and BD-062.06).

use std::collections::BTreeMap;
use std::fmt;

use super::rows::{CrossClaim, DetSection};

/// An instruction-set architecture the plan names (§45.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Isa {
    /// x86-64.
    X86_64,
    /// aarch64 (arm64).
    Aarch64,
}

impl Isa {
    /// Both ISAs.
    pub const ALL: [Isa; 2] = [Isa::X86_64, Isa::Aarch64];

    /// The token used in arm names and golden keys.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Isa::X86_64 => "x86_64",
            Isa::Aarch64 => "aarch64",
        }
    }

    /// Parse a matrix cell (`x86_64`, `x86-64`, `aarch64`, `arm64`).
    #[must_use]
    pub fn parse(text: &str) -> Option<Isa> {
        match text.trim().trim_matches('`') {
            "x86_64" | "x86-64" => Some(Isa::X86_64),
            "aarch64" | "arm64" => Some(Isa::Aarch64),
            _ => None,
        }
    }

    /// The ISA this binary was built for, if it is one of the two.
    #[must_use]
    pub fn current() -> Option<Isa> {
        Isa::parse(std::env::consts::ARCH)
    }

    /// The other ISA.
    #[must_use]
    pub const fn other(self) -> Isa {
        match self {
            Isa::X86_64 => Isa::Aarch64,
            Isa::Aarch64 => Isa::X86_64,
        }
    }

    /// True when a portability cell names this ISA (an `rch` lane counts for x86-64, the fleet's recorded ISA).
    #[must_use]
    pub fn named_in(self, cell: &str) -> bool {
        let c = cell.to_ascii_lowercase();
        match self {
            Isa::X86_64 => c.contains("x86") || c.contains("rch"),
            Isa::Aarch64 => c.contains("aarch64") || c.contains("arm64"),
        }
    }
}

/// The recorded ISA matrix: lanes per ISA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsaMatrix {
    /// Recorded lanes per ISA (absent means zero).
    pub lanes: BTreeMap<Isa, u32>,
}

impl IsaMatrix {
    /// A matrix from `(isa, lanes)` pairs.
    #[must_use]
    pub fn new(lanes: &[(Isa, u32)]) -> IsaMatrix {
        IsaMatrix {
            lanes: lanes.iter().copied().collect(),
        }
    }

    /// Read the first Markdown table with `ISA` and `Recorded lanes` columns.
    ///
    /// # Errors
    /// No such table, an unknown ISA, a non-integer lane count, or an ISA listed twice.
    pub fn parse(text: &str) -> Result<IsaMatrix, String> {
        let mut cols: Option<(usize, usize)> = None;
        let mut lanes = BTreeMap::new();
        for (n, l) in text.lines().enumerate() {
            if !l.starts_with('|') {
                if cols.is_some() && !lanes.is_empty() {
                    break;
                }
                continue;
            }
            let cells = super::rows::split_cells(l);
            if cols.is_none() {
                let isa = cells.iter().position(|c| c == "ISA");
                let rec = cells.iter().position(|c| c == "Recorded lanes");
                if let (Some(i), Some(r)) = (isa, rec) {
                    cols = Some((i, r));
                }
                continue;
            }
            if cells
                .iter()
                .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
            {
                continue;
            }
            let (i, r) = cols.unwrap_or((0, 0));
            let isa_cell = cells.get(i).map_or("", String::as_str);
            let isa = Isa::parse(isa_cell)
                .ok_or_else(|| format!("line {}: unknown ISA `{isa_cell}`", n + 1))?;
            let count: u32 = cells
                .get(r)
                .and_then(|c| c.trim().parse().ok())
                .ok_or_else(|| format!("line {}: `Recorded lanes` is not an integer", n + 1))?;
            if lanes.insert(isa, count).is_some() {
                return Err(format!(
                    "line {}: ISA `{}` listed twice",
                    n + 1,
                    isa.token()
                ));
            }
        }
        if cols.is_none() {
            return Err("no table with `ISA` and `Recorded lanes` columns".to_owned());
        }
        Ok(IsaMatrix { lanes })
    }

    /// Recorded lanes for `isa`.
    #[must_use]
    pub fn lanes(&self, isa: Isa) -> u32 {
        self.lanes.get(&isa).copied().unwrap_or(0)
    }

    /// The ISAs with at least one recorded lane.
    #[must_use]
    pub fn live(&self) -> Vec<Isa> {
        Isa::ALL
            .into_iter()
            .filter(|i| self.lanes(*i) > 0)
            .collect()
    }

    /// The branch the matrix puts the workspace on.
    #[must_use]
    pub fn branch(&self) -> Branch {
        match self.live().as_slice() {
            [] => Branch::NoLane,
            [one] => Branch::SingleIsa(*one),
            _ => Branch::DualIsa,
        }
    }
}

/// The §45.4 branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Branch {
    /// No recorded lane at all: nothing runs live.
    NoLane,
    /// One ISA has lanes: the single-ISA branch (ADR-113).
    SingleIsa(Isa),
    /// Both ISAs have lanes: the cross-ISA arm can run.
    DualIsa,
}

/// A capability the gate waits on (§54.0 rule 2): who acquires it, by when, and what acquiring it means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeferredCapability {
    /// The owner.
    pub owner: &'static str,
    /// The decision date.
    pub date: &'static str,
    /// The acquisition it waits on.
    pub acquisition: &'static str,
}

/// CG5-02's cross-ISA arm on the single-ISA branch (OPEN-SUB-102; BD-062.02's [U] defaults: the operator OPEN-SUB-102
/// names, and the BD-063 decision point). `docs/delivery/SINGLE_ISA_BRANCH.md` records the same three values.
pub const CG5_02_CROSS_ISA: DeferredCapability = DeferredCapability {
    owner: "operator (OPEN-SUB-102); the owner if a second-ISA host is bought",
    date: "month 2 (M0 exit; ADR-017: M0 = months 0–2), at the BD-063 decision point",
    acquisition: "an aarch64 rch lane recorded in BD-027's ISA matrix (docs/delivery/CI.md), with the CG5-02 goldens \
                  run debug and release on it",
};

/// The capability a missing per-ISA lane waits on.
#[must_use]
pub const fn lane_capability(isa: Isa) -> DeferredCapability {
    match isa {
        Isa::Aarch64 => CG5_02_CROSS_ISA,
        Isa::X86_64 => DeferredCapability {
            owner: "operator (BD-027)",
            date: "month 2 (M0 exit; ADR-017: M0 = months 0–2), at the BD-063 decision point",
            acquisition: "an x86-64 rch lane recorded in BD-027's ISA matrix (docs/delivery/CI.md)",
        },
    }
}

/// §54.0 rule 7 test dispositions this module uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposition {
    /// The arm ran and met its criterion (`PASS`).
    CriterionMet,
    /// The arm ran and failed (`FAIL`).
    CriterionNotMet,
    /// A live arm not yet run.
    Pending,
    /// Outside the branch's claimed host coverage (a deferred arm).
    NotApplicable,
}

impl Disposition {
    /// Only `CriterionMet` counts as a pass; `Pending` and `NotApplicable` never coerce to it (G-VV-100).
    #[must_use]
    pub const fn counts_as_pass(self) -> bool {
        matches!(self, Disposition::CriterionMet)
    }

    /// The §54.0 token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Disposition::CriterionMet => "CriterionMet",
            Disposition::CriterionNotMet => "CriterionNotMet",
            Disposition::Pending => "Pending",
            Disposition::NotApplicable => "NotApplicable",
        }
    }

    /// The §56.0 non-journey outcome (`NotApplicable` and `Pending` log as `PENDING`, never `PASS`).
    #[must_use]
    pub const fn outcome(self) -> &'static str {
        match self {
            Disposition::CriterionMet => "PASS",
            Disposition::CriterionNotMet => "FAIL",
            Disposition::Pending | Disposition::NotApplicable => "PENDING",
        }
    }
}

/// True only when every disposition is `CriterionMet` (an empty list is not a pass).
#[must_use]
pub fn all_met(ds: &[Disposition]) -> bool {
    !ds.is_empty() && ds.iter().all(|d| d.counts_as_pass())
}

/// An arm's state on the branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmState {
    /// The arm runs (on a recorded lane).
    Live,
    /// The arm waits on a capability.
    Deferred(DeferredCapability),
}

/// One generated gate obligation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Obligation {
    /// The gate (`G-VV-CG5-02`).
    pub gate: &'static str,
    /// The arm: `<isa>/<debug|release>`, or `cross-isa`.
    pub arm: String,
    /// Live or deferred.
    pub state: ArmState,
}

impl Obligation {
    /// The disposition before the arm runs: `Pending` when live, `NotApplicable` when deferred.
    #[must_use]
    pub const fn initial(&self) -> Disposition {
        match self.state {
            ArmState::Live => Disposition::Pending,
            ArmState::Deferred(_) => Disposition::NotApplicable,
        }
    }

    /// True when deferred.
    #[must_use]
    pub const fn is_deferred(&self) -> bool {
        matches!(self.state, ArmState::Deferred(_))
    }
}

/// The build modes CG5-02 runs (§48.8: debug and release on each ISA).
pub const MODES: [&str; 2] = ["debug", "release"];

/// The arm name of `isa` and `mode`.
#[must_use]
pub fn arm_name(isa: Isa, mode: &str) -> String {
    format!("{}/{mode}", isa.token())
}

/// CG5-02's obligations under `matrix`: each ISA x mode arm, live where the ISA has a lane, and the cross-ISA arm,
/// live only when both ISAs do.
#[must_use]
pub fn obligations(matrix: &IsaMatrix) -> Vec<Obligation> {
    let mut out = Vec::new();
    for isa in Isa::ALL {
        for mode in MODES {
            out.push(Obligation {
                gate: "G-VV-CG5-02",
                arm: arm_name(isa, mode),
                state: if matrix.lanes(isa) > 0 {
                    ArmState::Live
                } else {
                    ArmState::Deferred(lane_capability(isa))
                },
            });
        }
    }
    out.push(Obligation {
        gate: "G-VV-CG5-02",
        arm: "cross-isa".to_owned(),
        state: if matrix.branch() == Branch::DualIsa {
            ArmState::Live
        } else {
            ArmState::Deferred(CG5_02_CROSS_ISA)
        },
    });
    out
}

/// A gate record for one arm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateRecord {
    /// The arm.
    pub arm: String,
    /// Its disposition.
    pub disposition: Disposition,
    /// True when the record counts the arm live (CGR-06).
    pub counted_live: bool,
}

/// Record an arm's outcome. A deferred arm can only be recorded `NotApplicable` and never live.
///
/// # Errors
/// Recording a deferred arm as anything but `NotApplicable`, or a live arm as `NotApplicable`.
pub fn record(ob: &Obligation, disposition: Disposition) -> Result<GateRecord, String> {
    match (ob.state, disposition) {
        (ArmState::Deferred(c), d) if d != Disposition::NotApplicable => Err(format!(
            "{} arm `{}` is deferred (waits on: {}); it is never {} and never counted live (G-VV-100; §56.0 rule 4)",
            ob.gate,
            ob.arm,
            c.acquisition,
            d.token()
        )),
        (ArmState::Live, Disposition::NotApplicable) => Err(format!(
            "{} arm `{}` is live on a recorded lane; NotApplicable would hide it",
            ob.gate, ob.arm
        )),
        (state, d) => Ok(GateRecord {
            arm: ob.arm.clone(),
            disposition: d,
            counted_live: state == ArmState::Live,
        }),
    }
}

/// Records that break the branch: a deferred arm recorded met or counted live, a record for an arm no obligation
/// names, and a `Pending` or `NotApplicable` record counted as met.
#[must_use]
pub fn check_records(obs: &[Obligation], records: &[GateRecord]) -> Vec<String> {
    let mut out = Vec::new();
    for r in records {
        let Some(ob) = obs.iter().find(|o| o.arm == r.arm) else {
            out.push(format!("record for unknown arm `{}`", r.arm));
            continue;
        };
        if ob.is_deferred() && (r.disposition.counts_as_pass() || r.counted_live) {
            out.push(format!(
                "deferred arm `{}` counted live or PASS (G-VV-100; §56.0 rule 4)",
                r.arm
            ));
        }
        if ob.is_deferred() && r.disposition != Disposition::NotApplicable {
            out.push(format!(
                "deferred arm `{}` recorded {} (only NotApplicable)",
                r.arm,
                r.disposition.token()
            ));
        }
    }
    out
}

/// A declaration finding on the branch.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeclFinding {
    /// The crate.
    pub krate: String,
    /// The row's 1-based `CONTRACT.md` line.
    pub line: usize,
    /// The row's short operation name.
    pub operation: String,
    /// The rule (`isa-branch/cross-isa-minted`, `isa-branch/portability-not-single-isa`).
    pub rule: &'static str,
    /// What is wrong.
    pub detail: String,
}

impl fmt::Display for DeclFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {}/CONTRACT.md:{} `{}`: {}",
            self.rule, self.krate, self.line, self.operation, self.detail
        )
    }
}

/// The branch's declaration rule over one crate's rows (see the module docs). Off the single-ISA branch it finds
/// nothing (a dual-ISA workspace mints `cross-isa` through CG5-02's live cross-ISA arm).
#[must_use]
pub fn check_declarations(krate: &str, section: &DetSection, branch: Branch) -> Vec<DeclFinding> {
    let live = match branch {
        Branch::SingleIsa(isa) => isa,
        Branch::NoLane => Isa::X86_64,
        Branch::DualIsa => return Vec::new(),
    };
    let mut out = Vec::new();
    for r in &section.rows {
        let mut push = |rule: &'static str, detail: String| {
            out.push(DeclFinding {
                krate: krate.to_owned(),
                line: r.line,
                operation: r.short_op(),
                rule,
                detail,
            });
        };
        match r.cross {
            CrossClaim::None => {}
            CrossClaim::Claimed => push(
                "isa-branch/cross-isa-minted",
                format!(
                    "replay scope `{}` claims cross-isa on the single-ISA branch; declare it same-isa \
                     (DeterministicPerIsa): the section's `Single-ISA branch` marker or `fails closed to same-isa` in \
                     the cell",
                    r.replay
                ),
            ),
            CrossClaim::WouldBe => {
                if !live.named_in(&r.portability) || live.other().named_in(&r.portability) {
                    push(
                        "isa-branch/portability-not-single-isa",
                        format!(
                            "portability `{}` must name the {} lane and no other ISA on the single-ISA branch",
                            r.portability,
                            live.token()
                        ),
                    );
                }
            }
        }
    }
    out.sort();
    out
}

/// The deferred-capability entry of the branch record: `| Field | Value |` rows `owner`, `date`, `acquisition` under a
/// heading containing `Deferred capability`.
///
/// # Errors
/// A missing heading or field.
pub fn record_entry(text: &str) -> Result<BTreeMap<String, String>, String> {
    let start = text
        .lines()
        .position(|l| l.starts_with('#') && l.contains("Deferred capability"))
        .ok_or("no `Deferred capability` heading")?;
    let mut out = BTreeMap::new();
    for l in text.lines().skip(start + 1) {
        if l.starts_with('#') {
            break;
        }
        if !l.starts_with('|') {
            continue;
        }
        let cells = super::rows::split_cells(l);
        if let [k, v, ..] = cells.as_slice()
            && ["owner", "date", "acquisition", "gate", "arm"].contains(&k.as_str())
        {
            out.insert(k.clone(), v.clone());
        }
    }
    for k in ["owner", "date", "acquisition"] {
        if !out.contains_key(k) {
            return Err(format!("deferred-capability entry lacks `{k}`"));
        }
    }
    Ok(out)
}
