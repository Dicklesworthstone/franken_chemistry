//! LDFI fault synthesizer and live cut-set re-execution engine (FW-72.01; §13.13).

use std::collections::BTreeSet;
use std::time::Instant;

use super::provenance::{AtomKind, ProvAtom, ProvExpr, enumerate_minimal_cuts};

/// RULE 1.1 strict execution budget for `xtask ldfi-audit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LdfiBudget {
    max_k: usize,
    max_cuts: usize,
    max_wall_ms: u64,
}

impl Default for LdfiBudget {
    fn default() -> Self {
        Self {
            max_k: 3,
            max_cuts: 128,
            max_wall_ms: 120_000,
        }
    }
}

impl LdfiBudget {
    #[must_use]
    pub fn new(max_k: usize, max_cuts: usize, max_wall_ms: u64) -> Self {
        Self {
            max_k: max_k.clamp(1, 3),
            max_cuts: max_cuts.clamp(1, 128),
            max_wall_ms: max_wall_ms.min(120_000),
        }
    }
    #[must_use] pub const fn max_k(self) -> usize { self.max_k }
    #[must_use] pub const fn max_cuts(self) -> usize { self.max_cuts }
    #[must_use] pub const fn max_wall_ms(self) -> u64 { self.max_wall_ms }
}

/// Concrete fault mutation synthesized from one [`ProvAtom`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SynthesizedFault {
    atom_id: String,
    kind: AtomKind,
    target: String,
    mutation: &'static str,
}

impl SynthesizedFault {
    #[must_use]
    pub fn from_atom(atom: &ProvAtom) -> Self {
        let mutation = match atom.kind() {
            AtomKind::SealDigest => "flip-seal-byte",
            AtomKind::JourneyTimestamp => "age-receipt-14d",
            AtomKind::RegistryEntry => "drop-registry-row",
            AtomKind::GrantBit => "strip-grant-bit",
            AtomKind::GateEvidence => "corrupt-evidence-digest",
            AtomKind::CloseReason => "replace-with-generic-close-reason",
            AtomKind::UndeclaredReadProbe => "plant-undeclared-read-artifact",
        };
        Self {
            atom_id: atom.id().to_owned(),
            kind: atom.kind(),
            target: atom.target().to_owned(),
            mutation,
        }
    }

    #[must_use] pub fn atom_id(&self) -> &str { &self.atom_id }
    #[must_use] pub const fn kind(&self) -> AtomKind { self.kind }
    #[must_use] pub fn target(&self) -> &str { &self.target }
    #[must_use] pub const fn mutation(&self) -> &'static str { self.mutation }
}

/// Discovered dead-gate / loophole finding: a minimal cut set that FAILED to flip PASS -> FAIL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopholeFinding {
    rule: String,
    checker_name: String,
    faults: Vec<SynthesizedFault>,
    detail: String,
}

impl LoopholeFinding {
    #[must_use] pub fn rule(&self) -> &str { &self.rule }
    #[must_use] pub fn checker_name(&self) -> &str { &self.checker_name }
    #[must_use] pub fn faults(&self) -> &[SynthesizedFault] { &self.faults }
    #[must_use] pub fn detail(&self) -> &str { &self.detail }
}

/// Outcome of one LDFI audit run against a target checker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LdfiAuditReport {
    checker_name: String,
    checked_cuts: usize,
    total_enumerated_cuts: usize,
    truncated: bool,
    fallback_static_pd_required: bool,
    loopholes: Vec<LoopholeFinding>,
    elapsed_ms: u64,
}

impl LdfiAuditReport {
    #[must_use] pub fn checker_name(&self) -> &str { &self.checker_name }
    #[must_use] pub const fn checked_cuts(&self) -> usize { self.checked_cuts }
    #[must_use] pub const fn total_enumerated_cuts(&self) -> usize { self.total_enumerated_cuts }
    #[must_use] pub const fn truncated(&self) -> bool { self.truncated }
    #[must_use] pub const fn fallback_static_pd_required(&self) -> bool { self.fallback_static_pd_required }
    #[must_use] pub fn loopholes(&self) -> &[LoopholeFinding] { &self.loopholes }
    #[must_use] pub const fn elapsed_ms(&self) -> u64 { self.elapsed_ms }
    /// Whether at least one cut was tried, every cut was refused and none was skipped.
    #[must_use] pub fn is_clean(&self) -> bool { self.checked_cuts > 0 && self.loopholes.is_empty() && !self.truncated }
}

/// Execute LDFI over `(atoms, formula)` against `checker`:
/// `checker(&[SynthesizedFault]) -> bool` returns `true` if the target checker still PASSED
/// (i.e. a loophole!) or `false` if it properly flipped to FAIL/refused. It is asked first with no fault at all: a
/// checker that refuses everything would otherwise look perfect.
pub fn run_ldfi_audit<F>(
    checker_name: impl Into<String>,
    atoms: &[ProvAtom],
    formula: &ProvExpr,
    budget: LdfiBudget,
    mut checker_still_passes: F,
) -> LdfiAuditReport
where
    F: FnMut(&[SynthesizedFault]) -> bool,
{
    let t0 = Instant::now();
    let checker_name = checker_name.into();
    let enumerated = enumerate_minimal_cuts(formula, budget.max_k(), budget.max_cuts());
    let mut truncated = enumerated.truncated();
    let mut checked = 0usize;
    let mut loopholes = Vec::new();

    if !checker_still_passes(&[]) {
        loopholes.push(LoopholeFinding {
            rule: "ldfi/honest-input-refused".to_owned(),
            detail: format!("checker `{checker_name}` refuses the input with no fault, so its refusals show nothing"),
            checker_name: checker_name.clone(),
            faults: Vec::new(),
        });
    }

    for cut in enumerated.cuts() {
        if checked >= budget.max_cuts() || (t0.elapsed().as_millis() as u64) >= budget.max_wall_ms() {
            truncated = true;
            break;
        }
        let faults = faults_for_cut(atoms, cut);
        checked += 1;
        if checker_still_passes(&faults) {
            let names: Vec<String> = faults
                .iter()
                .map(|f| format!("{}({})", f.atom_id(), f.kind().as_str()))
                .collect();
            loopholes.push(LoopholeFinding {
                rule: "ldfi/uncaught-minimal-cut".to_owned(),
                checker_name: checker_name.clone(),
                detail: format!(
                    "checker `{checker_name}` stayed green despite minimal cut [{}]",
                    names.join(", ")
                ),
                faults,
            });
        }
    }

    LdfiAuditReport {
        checker_name,
        checked_cuts: checked,
        total_enumerated_cuts: enumerated.cuts().len(),
        truncated,
        fallback_static_pd_required: truncated,
        loopholes,
        elapsed_ms: t0.elapsed().as_millis() as u64,
    }
}

fn faults_for_cut(atoms: &[ProvAtom], cut: &BTreeSet<usize>) -> Vec<SynthesizedFault> {
    cut.iter()
        .filter_map(|&idx| atoms.get(idx).map(SynthesizedFault::from_atom))
        .collect()
}
