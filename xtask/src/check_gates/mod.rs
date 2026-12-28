//! `cargo xtask check-gates`: `BD-063` 74-row G-VV CG staging & 29-gate M0 `gate_evidence`
//! record-set verifier plus `G-RUNG-01` bundle evaluator (plan §13.5, §48.14, §49.1, §50.0, §50.2).
//!
//! Enforces:
//! - Complete D-013 staging register `crates/fchem-vv/registers/g_vv_staging.toml`: exact set
//!   equality against BOTH `crates/fchem-vv/registers/gates.txt` and `plan/spec/gates.toml` for
//!   all 74 `G-VV-CG*` rows, with exact phase totals `M0 = 29, M1 = 18, M2 = 17, M3 = 10`.
//! - Every row has non-blank `owner_crates`, `planted_defect`, `live_via`, and valid `target_exit`
//!   (`G-WEDGE-00`..`03`).
//! - Evaluates any top-level `gate_evidence` records present in `fchem-claims.json` (keyed by
//!   `GateId` per BD-063.01/R7; per-row `rows[*].gate_evidence` receipt refs are enforced by
//!   `xtask check-chem-claims`, which also accepts the optional top-level `gate_evidence` map):
//!   - Rejects a passing planted defect (`planted_outcome == "PASS"` / defect un-caught).
//!   - Rejects a desk check claiming `PASS` (§50.0: a desk check MUST stay `PENDING`, never `PASS`).
//!   - Rejects `NotApplicable` coerced to `CriterionMet` (§54.0 rule 7).
//!   - Rejects a record missing a valid 40-hex `commit` or `b3:<64hex>` `artefact_digest`.
//!   - Classifies each of the 29 M0 gates under §54.0 rule 7 (`CriterionMet`, `Pending`,
//!     `NotApplicable`, `CriterionNotMet`) against `target_rev` and `IsaBranch` (`single-isa`
//!     permits `G-VV-CG5-02` `cross_isa_arm = "NotApplicable"` only when
//!     `docs/delivery/SINGLE_ISA_BRANCH.md` exists; never coerces it to `CriterionMet`).
//!   - Evaluates the `G-RUNG-01` SR0 bundle strictly from its 5 component gates (`G-VV-CG0-01`,
//!     `G-VV-CG0-04`, `G-VV-CG0-12`, `G-VV-CG3-01`, `G-VV-CG3-02`) plus the `BD-036`
//!     graph->SMILES->graph round-trip record; if any component is not `CriterionMet`, the bundle
//!     MUST NOT claim `PASS` / `CriterionMet` (§13.5).
//! - Default mode verifies staging completeness, cross-file parity, and integrity of any present
//!   `gate_evidence` records while reporting honest `Pending` counts (`0/29` until measured
//!   `HEAD`-bound records are recorded). `--strict-m0` additionally fails closed unless all 29 M0
//!   gates AND `G-RUNG-01` are `CriterionMet` at `--target-rev`.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::check_chem_claims::model::Registry as ClaimsRegistry;
use crate::check_chem_claims::receipts::{GATE_INPUTS_PATH, GateInputs};
use crate::check_chem_claims::wedge_manifest::{WEDGE_1_MANIFEST_PATH, tally_manifest};
use crate::check_corpus_licenses::corpus::parse_b3;
use crate::journey::b3;
use crate::journey::run_log::RunLine;
use crate::json::{JsonValue, parse_json_strict};
use crate::registry_toml::{TomlValue, parse_toml};

pub mod exec_inputs;
pub mod exit_rows;

#[cfg(test)]
mod measurement_events;

pub const STAGING_SCHEMA: &str = "fchem.g-vv-staging.v1";
pub const STAGING_PATH: &str = "crates/fchem-vv/registers/g_vv_staging.toml";
pub const GATES_TXT_PATH: &str = "crates/fchem-vv/registers/gates.txt";
pub const SPEC_GATES_PATH: &str = "plan/spec/gates.toml";
pub const CLAIMS_PATH: &str = "fchem-claims.json";
pub const SINGLE_ISA_RECORD: &str = "docs/delivery/SINGLE_ISA_BRANCH.md";

pub const EXPECTED_M0: usize = 29;
pub const EXPECTED_M1: usize = 18;
pub const EXPECTED_M2: usize = 17;
pub const EXPECTED_M3: usize = 10;
pub const EXPECTED_TOTAL: usize = 74;

pub const G_RUNG_01_COMPONENTS: [&str; 5] = [
    "G-VV-CG0-01",
    "G-VV-CG0-04",
    "G-VV-CG0-12",
    "G-VV-CG3-01",
    "G-VV-CG3-02",
];

const USAGE: &str = "Usage: cargo xtask check-gates [--workspace-root PATH] [--target-rev SHA40] \
[--branch single-isa|dual-isa] [--strict-m0] [--require-exact-commit] [--receipt-store PATH] \
[--dump-exec-inputs] [--log PATH] [--json] [-h|--help]\n\
  --workspace-root PATH       workspace root (default: repo root)\n\
  --target-rev SHA40          40-hex candidate commit required for non-stale gate_evidence\n\
  --branch single-isa|dual-isa  ISA branch for G-VV-CG5-02 cross-ISA arm (default: single-isa)\n\
  --strict-m0                 fail closed unless all 29 M0 gates and G-RUNG-01 are CriterionMet (needs --target-rev\n\
                              and, unless --require-exact-commit is given, the Git history)\n\
  --require-exact-commit      disable fchem-exec-input-v1 digest reuse (milestone snapshots)\n\
  --receipt-store PATH        content-addressed store for ledger:b3:<hex> receipt refs\n\
  --dump-exec-inputs          emit canonical fchem-exec-input-v1 five-digest JSON for all declared gates\n\
  --log PATH                  write §56.0 non-journey JSON lines (BD-063.01 / .05 / .06)\n\
  --json                      emit JSON report on stdout\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsaBranch {
    SingleIsa,
    DualIsa,
}

impl IsaBranch {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "single-isa" => Ok(Self::SingleIsa),
            "dual-isa" => Ok(Self::DualIsa),
            other => Err(format!("unknown branch `{other}` (expected `single-isa` or `dual-isa`)")),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SingleIsa => "single-isa",
            Self::DualIsa => "dual-isa",
        }
    }
}

/// §54.0 rule 7 single test-disposition vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDisposition {
    CriterionMet,
    Pending,
    NotApplicable,
    CriterionNotMet,
}

impl GateDisposition {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CriterionMet => "CriterionMet",
            Self::Pending => "Pending",
            Self::NotApplicable => "NotApplicable",
            Self::CriterionNotMet => "CriterionNotMet",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateFinding {
    pub area: String,
    pub rule: String,
    pub gate_id: String,
    pub detail: String,
}

impl GateFinding {
    fn new(
        area: impl Into<String>,
        rule: impl Into<String>,
        gate_id: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            area: area.into(),
            rule: rule.into(),
            gate_id: gate_id.into(),
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateStagingRow {
    pub id: String,
    pub live_phase: String,
    pub target_exit: String,
    pub target_month: i64,
    pub owner_crates: String,
    pub planted_defect: String,
    pub live_via: String,
    pub branch_clause: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateCheckOptions {
    pub target_rev: Option<String>,
    pub branch: IsaBranch,
    pub strict_m0: bool,
}

impl Default for GateCheckOptions {
    fn default() -> Self {
        Self {
            target_rev: None,
            branch: IsaBranch::SingleIsa,
            strict_m0: false,
        }
    }
}

/// One parsed `gate_evidence` entry for pure evaluation and JSON checking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceRecord {
    pub commit: String,
    pub date: String,
    pub method: String,
    pub planted_outcome: String,
    pub honest_outcome: String,
    pub cross_isa_arm: Option<String>,
    pub artefact_digest: String,
    pub declared_outcome: String,
}

/// One M0 input, including the nested BD-036 round trip. A receipt may be
/// fresh even when the gate it supports fails a separate evidence rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateLeaf {
    pub disposition: GateDisposition,
    pub receipt: &'static str,
    pub reason: String,
}

const ROUND_TRIP: &str = "G-RUNG-01/round-trip";

struct LeafVerifier<'a> {
    root: &'a Path,
    opts: &'a GateCheckOptions,
    reuse: &'a exec_inputs::ExecInputReusePolicy,
    declarations: Option<&'a BTreeMap<String, GateInputs>>,
    single_isa_record: bool,
}

impl LeafVerifier<'_> {
    fn verify(
        &self,
        key: &str,
        rec: Option<&EvidenceRecord>,
        last_run: Option<&str>,
        findings: &mut Vec<GateFinding>,
    ) -> GateLeaf {
        use exec_inputs::GateReceiptVerdict::{Fresh, Stale};
        let (area, gate) = if key == ROUND_TRIP {
            ("bundle", "G-RUNG-01")
        } else {
            ("evidence", key)
        };
        let mut target = self.opts.target_rev.as_deref();
        let mut invalid = false;
        let (receipt, mut reason) = match (target, rec, last_run) {
            (_, None, _) => ("missing", "no gate record".to_owned()),
            (None, _, _) => ("historical", "no target revision".to_owned()),
            (Some(want), Some(r), Some(reference)) => {
                match exec_inputs::verify_gate_receipt(
                    self.root,
                    gate,
                    reference,
                    &r.commit,
                    &r.artefact_digest,
                    want,
                    self.declarations,
                    self.reuse,
                ) {
                    Ok(Fresh) => {
                        target = None;
                        (if want == r.commit { "exact" } else { "carried" }, String::new())
                    }
                    Ok(Stale(why)) => ("stale", why),
                    Err(msg) => {
                        invalid = true;
                        findings.push(GateFinding::new(area, "invalid-gate-receipt", gate, &msg));
                        ("invalid", msg)
                    }
                }
            }
            // Pre-receipt staging fixtures without a declaration classify the
            // historical record. The exit report never accepts this basis.
            (_, _, None) if !self.declarations.is_some_and(|d| d.contains_key(gate)) => {
                ("record-only", "no execution-input declaration or receipt".to_owned())
            }
            (_, _, None) => ("missing", "missing last_run receipt".to_owned()),
        };
        let (mut disposition, mut errors) = classify_gate_evidence(
            key, rec, target, self.opts.branch, self.single_isa_record,
        );
        if invalid {
            disposition = GateDisposition::CriterionNotMet;
        } else if receipt == "missing" && disposition == GateDisposition::CriterionMet {
            disposition = GateDisposition::Pending;
        }
        if disposition == GateDisposition::CriterionNotMet || reason.is_empty() {
            if let Some(error) = errors.first() {
                reason = error.detail.clone();
            } else if let Some(r) = rec
                && !invalid
                && disposition != GateDisposition::CriterionMet
            {
                reason = format!(
                    "{} (planted={}, honest={})",
                    r.declared_outcome, r.planted_outcome, r.honest_outcome
                );
            }
        }
        findings.append(&mut errors);
        GateLeaf { disposition, receipt, reason }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatesCheckReport {
    pub target_rev: Option<String>,
    pub require_exact_commit: bool,
    pub receipt_store: Option<PathBuf>,
    pub leaves: BTreeMap<String, GateLeaf>,
    pub total_rows: usize,
    pub phase_counts: BTreeMap<String, usize>,
    pub m0_dispositions: BTreeMap<String, GateDisposition>,
    pub m0_met: usize,
    pub m0_pending: usize,
    pub m0_not_met: usize,
    pub g_rung_01: GateDisposition,
    pub wedge_1_tally: Option<(usize, usize)>,
    pub branch: IsaBranch,
    pub strict_m0: bool,
    pub input_digests: BTreeMap<String, String>,
    pub rows: Vec<GateStagingRow>,
    pub findings: Vec<GateFinding>,
}

impl GatesCheckReport {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    /// Emit §56.0 non-journey JSON lines: one `BD-063.01` summary, one `BD-063.05` `G-RUNG-01`
    /// bundle line, and one `BD-063.06` line per published post-M0 row (45 rows).
    pub fn log_lines(&self, started: Instant) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        let m0_outcome = if self.strict_m0 {
            if self.is_ok() { "PASS" } else { "FAIL" }
        } else if !self.is_ok() {
            "FAIL"
        } else if self.m0_met == EXPECTED_M0 {
            "PASS"
        } else {
            "PENDING"
        };
        let mut r1 = RunLine::check("BD-063.01", "gates/m0-record-set", started).outcome(m0_outcome);
        for (k, v) in &self.input_digests {
            r1 = r1.input(k, v.clone());
        }
        out.push(r1.render()?);

        let has_bundle_finding = self.findings.iter().any(|f| f.area == "bundle");
        let bundle_outcome = if has_bundle_finding {
            "FAIL"
        } else {
            match self.g_rung_01 {
                GateDisposition::CriterionMet => "PASS",
                GateDisposition::Pending => "PENDING",
                GateDisposition::NotApplicable | GateDisposition::CriterionNotMet => "FAIL",
            }
        };
        let mut r5 = RunLine::check("BD-063.05", "g-rung-01/bundle", started).outcome(bundle_outcome);
        for (k, v) in &self.input_digests {
            r5 = r5.input(k, v.clone());
        }
        out.push(r5.render()?);

        let reg_digest = self
            .input_digests
            .get("g_vv_staging")
            .cloned()
            .unwrap_or_default();
        for row in &self.rows {
            if row.live_phase != "M0" {
                let row_ok = self.findings.iter().all(|f| {
                    f.gate_id != row.id && f.gate_id != "*" && f.gate_id != row.live_phase
                });
                let mut rl = RunLine::check(
                    "BD-063.06",
                    format!("publish/{}/{}", row.id, row.live_phase),
                    started,
                )
                .outcome(if row_ok { "PASS" } else { "FAIL" });
                if !reg_digest.is_empty() {
                    rl = rl.input("g_vv_staging", reg_digest.clone());
                }
                out.push(rl.render()?);
            }
        }
        let has_wm_finding = self.findings.iter().any(|f| f.area == "wedge-manifest");
        if self.input_digests.contains_key("wedge_1_manifest") || has_wm_finding {
            let mut r8 = RunLine::check("BD-063.08", "wedge-1-manifest", started)
                .outcome(if !has_wm_finding { "PASS" } else { "FAIL" });
            if let Some(wm_digest) = self.input_digests.get("wedge_1_manifest") {
                r8 = r8.input("wedge_1_manifest", wm_digest.clone());
            }
            if let Some(fc_digest) = self.input_digests.get("fchem_claims") {
                r8 = r8.input("fchem_claims", fc_digest.clone());
            }
            out.push(r8.render()?);
        }
        Ok(out)
    }

    #[must_use]
    pub fn render_text(&self) -> String {
        let status = if self.is_ok() { "PASS" } else { "FAIL" };
        let m0 = self.phase_counts.get("M0").copied().unwrap_or(0);
        let m1 = self.phase_counts.get("M1").copied().unwrap_or(0);
        let m2 = self.phase_counts.get("M2").copied().unwrap_or(0);
        let m3 = self.phase_counts.get("M3").copied().unwrap_or(0);
        let wm_str = match self.wedge_1_tally {
            Some((g, d)) => format!(", wedge_1={g}/{d}"),
            None => String::new(),
        };
        let mut out = format!(
            "{status} check-gates (BD-063/D-013): rows={}/74 (M0={m0}, M1={m1}, M2={m2}, M3={m3}), m0_evidence=[met={}, pending={}, not_met={}], g_rung_01={}{wm_str}, branch={}, strict_m0={}, findings={}\n",
            self.total_rows,
            self.m0_met,
            self.m0_pending,
            self.m0_not_met,
            self.g_rung_01.as_str(),
            self.branch.as_str(),
            self.strict_m0,
            self.findings.len()
        );
        for f in &self.findings {
            out.push_str(&format!(
                "  FAIL [bd-063/{}/{}] gate={}: {}\n",
                f.area, f.rule, f.gate_id, f.detail
            ));
        }
        out
    }

    #[must_use]
    pub fn render_json(&self) -> String {
        let items: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"area\":{},\"rule\":{},\"gate_id\":{},\"detail\":{}}}",
                    jq(&f.area),
                    jq(&f.rule),
                    jq(&f.gate_id),
                    jq(&f.detail)
                )
            })
            .collect();
        let (wg, wd) = match self.wedge_1_tally {
            Some((g, d)) => (g.to_string(), d.to_string()),
            None => ("null".to_owned(), "null".to_owned()),
        };
        let leaves = self.leaves.iter().map(|(id, leaf)| {
            format!(
                "{}:{{\"disposition\":{},\"receipt\":{},\"reason\":{}}}",
                jq(id), jq(leaf.disposition.as_str()), jq(leaf.receipt), jq(&leaf.reason)
            )
        }).collect::<Vec<_>>().join(",");
        let inputs = self.input_digests.iter().map(|(name, value)| {
            format!("{}:{}", jq(name), jq(value))
        }).collect::<Vec<_>>().join(",");
        let rev = self.target_rev.as_deref().map_or_else(|| "null".into(), jq);
        let store = self.receipt_store.as_ref()
            .map_or_else(|| "null".into(), |path| jq(&path.to_string_lossy()));
        format!(
            concat!(
                "{{\"bead\":\"BD-063\",\"verdict\":{},\"total_rows\":{},\"m0_met\":{},",
                "\"m0_pending\":{},\"m0_not_met\":{},\"g_rung_01\":{},\"wedge_1_green\":{},",
                "\"wedge_1_denominator\":{},\"branch\":{},\"strict_m0\":{},\"target_rev\":{},",
                "\"require_exact_commit\":{},\"receipt_store\":{},\"input_digests\":{{{}}},",
                "\"leaves\":{{{}}},\"findings\":[{}]}}"
            ),
            jq(if self.is_ok() { "PASS" } else { "FAIL" }),
            self.total_rows,
            self.m0_met,
            self.m0_pending,
            self.m0_not_met,
            jq(self.g_rung_01.as_str()),
            wg,
            wd,
            jq(self.branch.as_str()),
            self.strict_m0,
            rev,
            self.require_exact_commit,
            store,
            inputs,
            leaves,
            items.join(",")
        )
    }
}

fn jq(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[must_use]
pub fn is_sha40(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_valid_iso_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (
        parts[0].parse::<u16>(),
        parts[1].parse::<u8>(),
        parts[2].parse::<u8>(),
    ) else {
        return false;
    };
    let leap = (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400);
    let max_d = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1900..=9999).contains(&y) && d >= 1 && d <= max_d
}

/// Pure single-gate evidence classifier under §50.0, §54.0 rule 7, and BD-063.01.
/// Returns `(disposition, integrity_findings)`.
#[must_use]
pub fn classify_gate_evidence(
    gate_id: &str,
    rec: Option<&EvidenceRecord>,
    target_rev: Option<&str>,
    branch: IsaBranch,
    has_single_isa_record: bool,
) -> (GateDisposition, Vec<GateFinding>) {
    let Some(r) = rec else {
        return (GateDisposition::Pending, Vec::new());
    };
    let mut findings = Vec::new();
    if !is_sha40(&r.commit) {
        findings.push(GateFinding::new(
            "evidence",
            "bad-commit",
            gate_id,
            format!("gate_evidence commit `{}` must be 40-char lowercase hex SHA-1", r.commit),
        ));
    }
    if !is_valid_iso_date(&r.date) {
        findings.push(GateFinding::new(
            "evidence",
            "bad-date",
            gate_id,
            format!("gate_evidence date `{}` must be YYYY-MM-DD", r.date),
        ));
    }
    if parse_b3(&r.artefact_digest).is_none() {
        findings.push(GateFinding::new(
            "evidence",
            "bad-artefact-digest",
            gate_id,
            format!("gate_evidence artefact_digest `{}` must be b3:<64hex>", r.artefact_digest),
        ));
    }
    if !matches!(r.method.as_str(), "measured" | "desk_check") {
        findings.push(GateFinding::new(
            "evidence",
            "bad-method",
            gate_id,
            format!("method must be `measured` or `desk_check`, got `{}`", r.method),
        ));
    }
    if r.method == "desk_check" && matches!(r.declared_outcome.as_str(), "PASS" | "CriterionMet") {
        findings.push(GateFinding::new(
            "evidence",
            "desk-check-claimed-pass",
            gate_id,
            "§50.0 forbids marking a desk check PASS/CriterionMet (must remain PENDING)",
        ));
    }
    // Planted arm MUST fail (i.e. catch the defect: "FAIL" or "CAUGHT", NEVER "PASS").
    if r.planted_outcome == "PASS" {
        findings.push(GateFinding::new(
            "evidence",
            "planted-arm-passed",
            gate_id,
            "CGR-06 / KILL-VV-02: planted defect arm passed instead of failing",
        ));
    } else if !matches!(r.planted_outcome.as_str(), "FAIL" | "CAUGHT" | "PENDING") {
        findings.push(GateFinding::new(
            "evidence",
            "bad-arm-outcome",
            gate_id,
            format!("invalid planted_outcome `{}` (expected FAIL|CAUGHT|PENDING)", r.planted_outcome),
        ));
    }
    if !matches!(r.honest_outcome.as_str(), "PASS" | "FAIL" | "PENDING") {
        findings.push(GateFinding::new(
            "evidence",
            "bad-arm-outcome",
            gate_id,
            format!("invalid honest_outcome `{}` (expected PASS|FAIL|PENDING)", r.honest_outcome),
        ));
    }
    if !matches!(
        r.declared_outcome.as_str(),
        "PASS" | "CriterionMet" | "FAIL" | "CriterionNotMet" | "PENDING" | "Pending" | "NotApplicable"
    ) {
        findings.push(GateFinding::new(
            "evidence",
            "bad-outcome",
            gate_id,
            format!("unknown gate_evidence outcome `{}`", r.declared_outcome),
        ));
    }
    if r.declared_outcome == "NotApplicable" {
        findings.push(GateFinding::new(
            "evidence",
            "illegal-not-applicable",
            gate_id,
            "G-VV-CG gate cannot declare whole-gate NotApplicable (only G-VV-CG5-02 cross_isa_arm may defer on single-isa)",
        ));
    }
    if gate_id != "G-VV-CG5-02" && r.cross_isa_arm.is_some() {
        findings.push(GateFinding::new(
            "evidence",
            "unexpected-cross-isa-arm",
            gate_id,
            "only G-VV-CG5-02 may set cross_isa_arm",
        ));
    }
    let claims_pass = matches!(r.declared_outcome.as_str(), "PASS" | "CriterionMet");
    if r.method == "measured"
        && claims_pass
        && (matches!(r.honest_outcome.as_str(), "FAIL" | "PENDING")
            || r.planted_outcome == "PENDING")
    {
        findings.push(GateFinding::new(
            "evidence",
            "false-pass-outcome",
            gate_id,
            format!(
                "record declares `{}` while planted_outcome=`{}` and honest_outcome=`{}`",
                r.declared_outcome, r.planted_outcome, r.honest_outcome
            ),
        ));
    }
    // Validate G-VV-CG5-02 cross_isa_arm vocabulary before stale-commit early return so a stale
    // record carrying a malformed or failed cross_isa_arm never hides silently in Pending.
    if gate_id == "G-VV-CG5-02"
        && let Some(arm) = r.cross_isa_arm.as_deref()
        && !matches!(arm, "PASS" | "FAIL" | "PENDING" | "NotApplicable")
    {
        findings.push(GateFinding::new(
            "evidence",
            "cross-isa-arm-not-met",
            gate_id,
            format!("CG5-02 cross_isa_arm `{arm}` is not a valid arm outcome (expected PASS|FAIL|PENDING|NotApplicable)"),
        ));
    }
    if gate_id == "G-VV-CG5-02" && r.cross_isa_arm.as_deref() == Some("FAIL") {
        findings.push(GateFinding::new(
            "evidence",
            "cross-isa-arm-not-met",
            gate_id,
            "CG5-02 cross_isa_arm `FAIL` did not pass",
        ));
    }
    if !findings.is_empty() {
        return (GateDisposition::CriterionNotMet, findings);
    }
    if r.method == "desk_check" {
        // §50.0: a passing desk check MUST remain Pending (never PASS), while an explicitly
        // failing desk check surfaces honestly as CriterionNotMet rather than hiding in Pending.
        if matches!(r.declared_outcome.as_str(), "FAIL" | "CriterionNotMet")
            || r.honest_outcome == "FAIL"
        {
            return (GateDisposition::CriterionNotMet, findings);
        }
        return (GateDisposition::Pending, findings);
    }
    // A failed control or explicit miss cannot be hidden by a stale commit or a pending arm.
    if matches!(r.declared_outcome.as_str(), "FAIL" | "CriterionNotMet") || r.honest_outcome == "FAIL" {
        return (GateDisposition::CriterionNotMet, findings);
    }
    // Stale commit check (§49.3 rule 2; §50.0): another revision leaves the gate Pending.
    if let Some(want) = target_rev
        && r.commit != want
    {
        return (GateDisposition::Pending, findings);
    }
    // G-VV-CG5-02 cross-ISA arm rule (BD-062 / BD-063.03 / §54.0 rule 7).
    if gate_id == "G-VV-CG5-02" {
        match (branch, r.cross_isa_arm.as_deref()) {
            (IsaBranch::SingleIsa, Some("NotApplicable")) => {
                if !has_single_isa_record {
                    findings.push(GateFinding::new(
                        "evidence",
                        "missing-single-isa-branch-record",
                        gate_id,
                        format!("single-isa deferral requires `{SINGLE_ISA_RECORD}`"),
                    ));
                    return (GateDisposition::CriterionNotMet, findings);
                }
            }
            (IsaBranch::DualIsa, Some("NotApplicable") | Some("PENDING") | None) => {
                if claims_pass {
                    findings.push(GateFinding::new(
                        "evidence",
                        "false-pass-outcome",
                        gate_id,
                        "G-VV-CG5-02 declares PASS on dual-isa without a passing cross_isa_arm (§54.0 rule 7 forbids coercing NotApplicable/Pending to CriterionMet)",
                    ));
                    return (GateDisposition::CriterionNotMet, findings);
                }
                return (GateDisposition::Pending, findings);
            }
            (IsaBranch::DualIsa, Some("PASS")) | (IsaBranch::SingleIsa, Some("PASS")) => {}
            (IsaBranch::SingleIsa, Some("PENDING") | None) => {
                if claims_pass {
                    findings.push(GateFinding::new(
                        "evidence",
                        "false-pass-outcome",
                        gate_id,
                        "G-VV-CG5-02 declares PASS on single-isa with missing or PENDING cross_isa_arm (expected PASS or NotApplicable)",
                    ));
                    return (GateDisposition::CriterionNotMet, findings);
                }
                return (GateDisposition::Pending, findings);
            }
            (_, Some(other)) => {
                findings.push(GateFinding::new(
                    "evidence",
                    "cross-isa-arm-not-met",
                    gate_id,
                    format!("CG5-02 cross_isa_arm `{other}` did not pass"),
                ));
                return (GateDisposition::CriterionNotMet, findings);
            }
        }
    }
    let planted_caught = matches!(r.planted_outcome.as_str(), "FAIL" | "CAUGHT");
    let honest_ok = r.honest_outcome == "PASS";
    if planted_caught && honest_ok && claims_pass {
        (GateDisposition::CriterionMet, findings)
    } else if matches!(r.declared_outcome.as_str(), "PENDING" | "Pending")
        || r.honest_outcome == "PENDING"
        || r.planted_outcome == "PENDING"
    {
        (GateDisposition::Pending, findings)
    } else {
        (GateDisposition::CriterionNotMet, findings)
    }
}

/// Pure `G-RUNG-01` bundle evaluator (§13.5, §50.2, BD-063.05): `CriterionMet` iff all 5 component
/// gates AND the `BD-036` graph->SMILES->graph round-trip record are `CriterionMet`.
#[must_use]
pub fn evaluate_g_rung_01(
    m0_dispositions: &BTreeMap<String, GateDisposition>,
    round_trip: GateDisposition,
) -> GateDisposition {
    let mut states = Vec::with_capacity(G_RUNG_01_COMPONENTS.len() + 1);
    for cid in G_RUNG_01_COMPONENTS {
        states.push(
            m0_dispositions
                .get(cid)
                .copied()
                .unwrap_or(GateDisposition::Pending),
        );
    }
    states.push(round_trip);
    if states.iter().any(|s| matches!(s, GateDisposition::CriterionNotMet | GateDisposition::NotApplicable)) {
        GateDisposition::CriterionNotMet
    } else if states.iter().all(|s| *s == GateDisposition::CriterionMet) {
        GateDisposition::CriterionMet
    } else {
        GateDisposition::Pending
    }
}

fn str_val<'a>(t: &'a BTreeMap<String, TomlValue>, k: &str) -> Option<&'a str> {
    t.get(k).and_then(TomlValue::as_str)
}

fn int_val(t: &BTreeMap<String, TomlValue>, k: &str) -> Option<i64> {
    match t.get(k) {
        Some(TomlValue::Integer(n)) => Some(*n),
        _ => None,
    }
}

fn jstr<'a>(obj: &'a BTreeMap<String, JsonValue>, k: &str) -> Option<&'a str> {
    match obj.get(k) {
        Some(JsonValue::String(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn parse_evidence_json(obj: &BTreeMap<String, JsonValue>) -> EvidenceRecord {
    let cross_isa_arm = match obj.get("cross_isa_arm") {
        None | Some(JsonValue::Null) => None,
        Some(JsonValue::String(s)) => Some(s.clone()),
        Some(_) => Some("<non-string>".to_owned()),
    };
    EvidenceRecord {
        commit: jstr(obj, "commit").unwrap_or("").to_owned(),
        date: jstr(obj, "date").unwrap_or("").to_owned(),
        method: jstr(obj, "method").unwrap_or("").to_owned(),
        planted_outcome: jstr(obj, "planted_outcome").unwrap_or("").to_owned(),
        honest_outcome: jstr(obj, "honest_outcome").unwrap_or("").to_owned(),
        cross_isa_arm,
        artefact_digest: jstr(obj, "artefact_digest").unwrap_or("").to_owned(),
        declared_outcome: jstr(obj, "outcome").unwrap_or("").to_owned(),
    }
}

fn read_regular_file(path: &Path) -> Result<String, String> {
    let md = std::fs::symlink_metadata(path).map_err(|e| format!("stat `{}`: {e}", path.display()))?;
    if !md.is_file() {
        return Err(format!("`{}` must be a regular file (symlinks rejected)", path.display()));
    }
    std::fs::read_to_string(path).map_err(|e| format!("read `{}`: {e}", path.display()))
}

fn expected_exit_and_month(phase: &str) -> Option<(&'static str, i64)> {
    match phase {
        "M0" => Some(("G-WEDGE-00", 2)),
        "M1" => Some(("G-WEDGE-01", 6)),
        "M2" => Some(("G-WEDGE-02", 12)),
        "M3" => Some(("G-WEDGE-03", 18)),
        _ => None,
    }
}

/// Evaluate the 74-row G-VV CG staging register, cross-file parity, `fchem-claims.json`
/// `gate_evidence` entries, and `G-RUNG-01` bundle record under `root`.
pub fn evaluate_workspace(root: &Path, opts: &GateCheckOptions) -> Result<GatesCheckReport, String> {
    evaluate_workspace_with_reuse(root, opts, &exec_inputs::ExecInputReusePolicy::default())
}

/// Evaluate under an explicit §49.3 rule-2 `fchem-exec-input-v1` reuse policy (`BD-063.10`).
pub fn evaluate_workspace_with_reuse(
    root: &Path,
    opts: &GateCheckOptions,
    reuse: &exec_inputs::ExecInputReusePolicy,
) -> Result<GatesCheckReport, String> {
    if let Some(ref rev) = opts.target_rev
        && !is_sha40(rev)
    {
        return Err(format!("--target-rev `{rev}` must be a 40-char lowercase hex SHA-1"));
    }
    let mut findings = Vec::new();
    let mut input_digests = BTreeMap::new();
    for (name, path) in [
        ("gate_inputs", GATE_INPUTS_PATH),
        ("cargo_lock", "Cargo.lock"),
        ("single_isa", SINGLE_ISA_RECORD),
    ] {
        let file = root.join(path);
        if file.try_exists().map_err(|e| format!("stat {path}: {e}"))? {
            input_digests.insert(name.to_owned(), b3::digest(read_regular_file(&file)?.as_bytes()));
        }
    }

    // 1. Read g_vv_staging.toml (reject symlink).
    let staging_raw = read_regular_file(&root.join(STAGING_PATH))?;
    input_digests.insert(
        "g_vv_staging".to_owned(),
        format!("b3:{}", b3::hex(&b3::hash(staging_raw.as_bytes()))),
    );
    let staging_doc = parse_toml(&staging_raw).map_err(|e| format!("parse g_vv_staging.toml: {e}"))?;
    if str_val(&staging_doc, "schema") != Some(STAGING_SCHEMA) {
        findings.push(GateFinding::new("staging", "wrong-schema", "*", format!("expected schema `{STAGING_SCHEMA}`")));
    }
    if !str_val(&staging_doc, "recorded_on").is_some_and(is_valid_iso_date) {
        findings.push(GateFinding::new("staging", "bad-date", "*", "recorded_on must be YYYY-MM-DD"));
    }

    let mut rows = Vec::new();
    let mut seen_ids = BTreeSet::new();
    let mut phase_counts: BTreeMap<String, usize> = BTreeMap::new();
    if let Some(arr) = staging_doc.get("gate").and_then(TomlValue::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            let Some(t) = item.as_table() else {
                findings.push(GateFinding::new("staging", "bad-row", format!("gate[{idx}]"), "[[gate]] must be a table"));
                continue;
            };
            let id = str_val(t, "id").unwrap_or("").to_owned();
            let live_phase = str_val(t, "live_phase").unwrap_or("").to_owned();
            let target_exit = str_val(t, "target_exit").unwrap_or("").to_owned();
            let target_month = int_val(t, "target_month").unwrap_or(0);
            let owner_crates = str_val(t, "owner_crates").unwrap_or("").to_owned();
            let planted_defect = str_val(t, "planted_defect").unwrap_or("").to_owned();
            let live_via = str_val(t, "live_via").unwrap_or("").to_owned();
            let branch_clause = str_val(t, "branch_clause").unwrap_or("").to_owned();

            if !id.starts_with("G-VV-CG") || !seen_ids.insert(id.clone()) {
                findings.push(GateFinding::new("staging", "bad-or-duplicate-id", &id, format!("invalid or duplicate G-VV-CG id `{id}`")));
                continue;
            }
            match expected_exit_and_month(&live_phase) {
                Some((want_exit, want_month)) => {
                    if target_exit != want_exit || target_month != want_month {
                        findings.push(GateFinding::new(
                            "staging",
                            "phase-exit-mismatch",
                            &id,
                            format!("phase {live_phase} requires ({want_exit}, month {want_month}), got ({target_exit}, month {target_month})"),
                        ));
                    }
                    *phase_counts.entry(live_phase.clone()).or_insert(0) += 1;
                }
                None => findings.push(GateFinding::new("staging", "unknown-phase", &id, format!("invalid live_phase `{live_phase}`"))),
            }
            if owner_crates.trim().is_empty() || planted_defect.trim().is_empty() || live_via.trim().is_empty() {
                findings.push(GateFinding::new("staging", "blank-required-field", &id, "owner_crates, planted_defect, and live_via must be non-blank"));
            }
            let want_clause = if id == "G-VV-CG5-02" {
                "single-isa-defers-cross-isa"
            } else {
                "standard"
            };
            if branch_clause != want_clause {
                findings.push(GateFinding::new(
                    "staging",
                    "bad-branch-clause",
                    &id,
                    format!("expected branch_clause `{want_clause}`, got `{branch_clause}`"),
                ));
            }
            rows.push(GateStagingRow {
                id,
                live_phase,
                target_exit,
                target_month,
                owner_crates,
                planted_defect,
                live_via,
                branch_clause,
            });
        }
    }

    // Verify exact §48.14 D-013 phase totals (29, 18, 17, 10 -> 74) and declared header counts.
    for (phase, want, hdr_key) in [
        ("M0", EXPECTED_M0, "m0_count"),
        ("M1", EXPECTED_M1, "m1_count"),
        ("M2", EXPECTED_M2, "m2_count"),
        ("M3", EXPECTED_M3, "m3_count"),
    ] {
        let got = phase_counts.get(phase).copied().unwrap_or(0);
        if got != want {
            findings.push(GateFinding::new(
                "staging",
                "phase-count-mismatch",
                phase,
                format!("§48.14 D-013 requires {want} rows in {phase}, found {got}"),
            ));
        }
        if int_val(&staging_doc, hdr_key) != Some(want as i64) {
            findings.push(GateFinding::new(
                "staging",
                "header-count-mismatch",
                hdr_key,
                format!("header `{hdr_key}` must equal {want}"),
            ));
        }
    }
    let hdr_comps_ok = staging_doc
        .get("g_rung_01_components")
        .and_then(TomlValue::as_array)
        .is_some_and(|a| {
            a.len() == G_RUNG_01_COMPONENTS.len()
                && a.iter()
                    .zip(G_RUNG_01_COMPONENTS.iter())
                    .all(|(v, want)| v.as_str() == Some(*want))
        });
    if !hdr_comps_ok {
        findings.push(GateFinding::new(
            "staging",
            "bad-g-rung-01-components",
            "G-RUNG-01",
            format!("header g_rung_01_components must equal {:?} with string entries only", G_RUNG_01_COMPONENTS),
        ));
    }
    if rows.len() != EXPECTED_TOTAL || int_val(&staging_doc, "total_count") != Some(EXPECTED_TOTAL as i64) {
        findings.push(GateFinding::new(
            "staging",
            "total-count-mismatch",
            "*",
            format!("§48.14 requires exactly {EXPECTED_TOTAL} G-VV-CG rows, found {}", rows.len()),
        ));
    }

    // 2. Cross-check against crates/fchem-vv/registers/gates.txt (GateId build.rs source).
    let gtxt_raw = read_regular_file(&root.join(GATES_TXT_PATH))?;
    input_digests.insert("gates_txt".to_owned(), format!("b3:{}", b3::hex(&b3::hash(gtxt_raw.as_bytes()))));
    let mut gtxt_ids = BTreeSet::new();
    for line in gtxt_raw.lines() {
        let t = line.trim();
        if !t.is_empty() && !t.starts_with('#')
            && let Some(tok) = t.split_whitespace().next()
            && tok.starts_with("G-VV-CG")
            && !gtxt_ids.insert(tok.to_owned())
        {
            findings.push(GateFinding::new("staging", "duplicate-in-gates-txt", tok, "duplicate G-VV-CG id in gates.txt"));
        }
    }
    for missing in gtxt_ids.difference(&seen_ids) {
        findings.push(GateFinding::new("staging", "missing-from-staging", missing, "present in gates.txt but absent from g_vv_staging.toml"));
    }
    for extra in seen_ids.difference(&gtxt_ids) {
        findings.push(GateFinding::new("staging", "extra-in-staging", extra, "present in g_vv_staging.toml but absent from gates.txt"));
    }

    // 3. Cross-check against plan/spec/gates.toml (BD-600 canonical plan spec).
    let spec_raw = read_regular_file(&root.join(SPEC_GATES_PATH))?;
    input_digests.insert("plan_spec_gates".to_owned(), format!("b3:{}", b3::hex(&b3::hash(spec_raw.as_bytes()))));
    let spec_doc = parse_toml(&spec_raw).map_err(|e| format!("parse plan/spec/gates.toml: {e}"))?;
    let mut spec_ids = BTreeSet::new();
    if let Some(arr) = spec_doc.get("gate").and_then(TomlValue::as_array) {
        for item in arr {
            if let Some(id) = item.as_table().and_then(|t| str_val(t, "id"))
                && id.starts_with("G-VV-CG")
                && !spec_ids.insert(id.to_owned())
            {
                findings.push(GateFinding::new("staging", "duplicate-in-plan-spec", id, "duplicate G-VV-CG id in plan/spec/gates.toml"));
            }
        }
    }
    for missing in spec_ids.difference(&seen_ids) {
        findings.push(GateFinding::new("staging", "missing-vs-plan-spec", missing, "present in plan/spec/gates.toml but absent from g_vv_staging.toml"));
    }
    for extra in seen_ids.difference(&spec_ids) {
        findings.push(GateFinding::new("staging", "extra-vs-plan-spec", extra, "present in g_vv_staging.toml but absent from plan/spec/gates.toml"));
    }

    // 4. Inspect fchem-claims.json top-level `gate_evidence` (strict JSON rejects duplicate keys).
    let claims_raw = read_regular_file(&root.join(CLAIMS_PATH))?;
    input_digests.insert("fchem_claims".to_owned(), format!("b3:{}", b3::hex(&b3::hash(claims_raw.as_bytes()))));
    let claims_val = parse_json_strict(&claims_raw).map_err(|e| format!("parse fchem-claims.json: {e}"))?;
    let mut evidence_map: BTreeMap<String, EvidenceRecord> = BTreeMap::new();
    let mut last_runs: BTreeMap<String, String> = BTreeMap::new();
    let mut g_rung_01_declared: Option<String> = None;
    let mut round_trip_rec: Option<EvidenceRecord> = None;
    let mut round_trip_last_run: Option<String> = None;
    let Some(root_obj) = claims_val.as_object() else {
        return Err("fchem-claims.json root must be a JSON object".to_owned());
    };
    if let Some(ge_val) = root_obj.get("gate_evidence") {
        match ge_val {
            JsonValue::Object(map) => {
                for (gid, v) in map {
                    let JsonValue::Object(rec_obj) = v else {
                        findings.push(GateFinding::new("evidence", "bad-evidence-entry", gid, "gate_evidence entry must be a JSON object"));
                        continue;
                    };
                    if gid == "G-RUNG-01" {
                        match rec_obj.get("outcome") {
                            Some(JsonValue::String(s))
                                if matches!(
                                    s.as_str(),
                                    "PASS" | "CriterionMet" | "FAIL" | "CriterionNotMet" | "PENDING" | "Pending"
                                ) =>
                            {
                                g_rung_01_declared = Some(s.clone());
                            }
                            other => {
                                findings.push(GateFinding::new(
                                    "bundle",
                                    "bad-outcome",
                                    "G-RUNG-01",
                                    format!("G-RUNG-01 outcome must be PASS|CriterionMet|FAIL|CriterionNotMet|PENDING|Pending, got `{other:?}`"),
                                ));
                            }
                        }
                        if jstr(rec_obj, "planted_outcome") == Some("PASS")
                            || jstr(rec_obj, "honest_outcome") == Some("FAIL")
                        {
                            findings.push(GateFinding::new(
                                "bundle", "g-rung-01-failed-arm", gid, "G-RUNG-01 reports a failed control",
                            ));
                        }
                        match rec_obj.get("round_trip") {
                            None | Some(JsonValue::Null) => {}
                            Some(JsonValue::Object(rt_obj)) => {
                                if let Some(lr) = rt_obj.get("last_run").and_then(JsonValue::as_str) {
                                    round_trip_last_run = Some(lr.to_owned());
                                }
                                round_trip_rec = Some(parse_evidence_json(rt_obj));
                            }
                            Some(_) => {
                                findings.push(GateFinding::new(
                                    "bundle",
                                    "bad-round-trip-entry",
                                    "G-RUNG-01",
                                    "G-RUNG-01 round_trip must be a JSON object",
                                ));
                            }
                        }
                        if let Some(JsonValue::Array(comps)) = rec_obj.get("components") {
                            let want_set: BTreeSet<&str> = G_RUNG_01_COMPONENTS.into_iter().collect();
                            let mut listed = BTreeSet::new();
                            for item in comps {
                                match item {
                                    JsonValue::String(s) => {
                                        if !listed.insert(s.as_str()) {
                                            findings.push(GateFinding::new("bundle", "g-rung-01-duplicate-component", s, format!("G-RUNG-01 repeats component `{s}`")));
                                        } else if !want_set.contains(s.as_str()) {
                                            findings.push(GateFinding::new("bundle", "g-rung-01-extra-component", s, format!("G-RUNG-01 lists unexpected component `{s}`")));
                                        }
                                    }
                                    _ => {
                                        findings.push(GateFinding::new("bundle", "g-rung-01-bad-component", "G-RUNG-01", "G-RUNG-01 components entries must be strings"));
                                    }
                                }
                            }
                            for want in G_RUNG_01_COMPONENTS {
                                if !listed.contains(want) {
                                    findings.push(GateFinding::new("bundle", "g-rung-01-missing-component", want, format!("G-RUNG-01 record omits required component `{want}`")));
                                }
                            }
                        } else {
                            findings.push(GateFinding::new("bundle", "g-rung-01-missing-components", "G-RUNG-01", "G-RUNG-01 record must list its 5 component gate IDs"));
                        }
                    } else if gid == exit_rows::GATE {
                        findings.extend(exit_rows::check(root, rec_obj));
                    } else {
                        if let Some(lr) = rec_obj.get("last_run").and_then(JsonValue::as_str) {
                            last_runs.insert(gid.clone(), lr.to_owned());
                        }
                        evidence_map.insert(gid.clone(), parse_evidence_json(rec_obj));
                    }
                }
            }
            _ => findings.push(GateFinding::new("evidence", "bad-gate-evidence-map", "*", "top-level gate_evidence must be a JSON object")),
        }
    }

    let gate_decls = if opts.target_rev.is_some() {
        exec_inputs::load_gate_inputs(root)?
    } else {
        None
    };

    let has_single_isa = std::fs::symlink_metadata(root.join(SINGLE_ISA_RECORD)).is_ok_and(|m| m.is_file());
    let m0_id_set: BTreeSet<&str> = rows
        .iter()
        .filter(|r| r.live_phase == "M0")
        .map(|r| r.id.as_str())
        .collect();
    for (gid, rec) in &evidence_map {
        if !seen_ids.contains(gid) {
            findings.push(GateFinding::new(
                "evidence",
                "unknown-evidence-gate-id",
                gid,
                format!("gate_evidence references unknown G-VV-CG gate `{gid}`"),
            ));
        } else if !m0_id_set.contains(gid.as_str()) {
            let (_, mut ef) = classify_gate_evidence(
                gid,
                Some(rec),
                opts.target_rev.as_deref(),
                opts.branch,
                has_single_isa,
            );
            findings.append(&mut ef);
        }
    }
    let verifier = LeafVerifier {
        root, opts, reuse, declarations: gate_decls.as_ref(), single_isa_record: has_single_isa,
    };
    let mut leaves = BTreeMap::new();
    let mut m0_dispositions = BTreeMap::new();
    let (mut m0_met, mut m0_pending, mut m0_not_met) = (0usize, 0usize, 0usize);
    for row in &rows {
        if row.live_phase != "M0" {
            continue;
        }
        let leaf = verifier.verify(
            &row.id,
            evidence_map.get(&row.id),
            last_runs.get(&row.id).map(String::as_str),
            &mut findings,
        );
        let disp = leaf.disposition;
        leaves.insert(row.id.clone(), leaf);
        match disp {
            GateDisposition::CriterionMet => m0_met += 1,
            GateDisposition::Pending => {
                m0_pending += 1;
                if opts.strict_m0 {
                    findings.push(GateFinding::new(
                        "evidence",
                        "m0-gate-pending",
                        &row.id,
                        "M0 gate is Pending (missing or stale HEAD-bound measured record) under --strict-m0",
                    ));
                }
            }
            GateDisposition::CriterionNotMet | GateDisposition::NotApplicable => {
                m0_not_met += 1;
                if opts.strict_m0 {
                    findings.push(GateFinding::new(
                        "evidence",
                        "m0-gate-not-met",
                        &row.id,
                        format!("M0 gate is {} under --strict-m0", disp.as_str()),
                    ));
                }
            }
        }
        m0_dispositions.insert(row.id.clone(), disp);
    }

    let round_trip = verifier.verify(
        ROUND_TRIP, round_trip_rec.as_ref(), round_trip_last_run.as_deref(), &mut findings,
    );
    let derived_g_rung_01 = evaluate_g_rung_01(&m0_dispositions, round_trip.disposition);
    leaves.insert(ROUND_TRIP.to_owned(), round_trip);
    // A malformed component list, malformed outer record, or explicit failure
    // prevents a pass even when all six individually verified receipts match.
    let g_rung_01 = if matches!(g_rung_01_declared.as_deref(), Some("FAIL" | "CriterionNotMet"))
        || findings.iter().any(|f| f.area == "bundle")
    {
        GateDisposition::CriterionNotMet
    } else {
        derived_g_rung_01
    };
    if matches!(g_rung_01_declared.as_deref(), Some("PASS" | "CriterionMet"))
        && g_rung_01 != GateDisposition::CriterionMet
    {
        findings.push(GateFinding::new(
            "bundle",
            "g-rung-01-false-pass",
            "G-RUNG-01",
            format!("G-RUNG-01 claims PASS while derived bundle disposition is {} (§13.5)", g_rung_01.as_str()),
        ));
    }
    if opts.strict_m0 && g_rung_01 != GateDisposition::CriterionMet {
        findings.push(GateFinding::new(
            "bundle",
            "g-rung-01-not-met",
            "G-RUNG-01",
            format!("G-RUNG-01 bundle is {} under --strict-m0", g_rung_01.as_str()),
        ));
    }

    // 5. Verify frozen docs/delivery/wedge-1-manifest.json (BD-063.08 / KILL-VV-01) when present.
    let mut wedge_1_tally = None;
    let wm_path = root.join(WEDGE_1_MANIFEST_PATH);
    match std::fs::symlink_metadata(&wm_path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(format!("stat `{}`: {e}", wm_path.display()));
        }
        Ok(md) => {
        if !md.is_file() {
            findings.push(GateFinding::new(
                "wedge-manifest",
                "symlink-wedge-manifest",
                "KILL-VV-01",
                format!("`{WEDGE_1_MANIFEST_PATH}` must be a regular file (symlinks rejected)"),
            ));
        } else {
            let wm_raw = std::fs::read_to_string(&wm_path)
                .map_err(|e| format!("read `{}`: {e}", wm_path.display()))?;
            input_digests.insert(
                "wedge_1_manifest".to_owned(),
                b3::digest(wm_raw.as_bytes()),
            );
            match ClaimsRegistry::parse(&claims_raw)
                .map_err(|e| format!("parse fchem-claims.json for wedge manifest: {e}"))
                .and_then(|reg| tally_manifest(&reg, &wm_raw))
            {
                Ok(tally) => {
                    wedge_1_tally = Some((tally.kill_vv_01.green_count, tally.kill_vv_01.denominator));
                }
                Err(e) => {
                    findings.push(GateFinding::new(
                        "wedge-manifest",
                        "invalid-wedge-manifest",
                        "KILL-VV-01",
                        e,
                    ));
                }
            }
        }
        }
    }

    Ok(GatesCheckReport {
        target_rev: opts.target_rev.clone(),
        require_exact_commit: reuse.require_exact_commit,
        receipt_store: reuse.receipt_store.clone(),
        leaves,
        total_rows: rows.len(),
        phase_counts,
        m0_dispositions,
        m0_met,
        m0_pending,
        m0_not_met,
        g_rung_01,
        wedge_1_tally,
        branch: opts.branch,
        strict_m0: opts.strict_m0,
        input_digests,
        rows,
        findings,
    })
}

/// CLI entrypoint for `cargo xtask check-gates`.
pub fn run_cli(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let started = Instant::now();
    let mut root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let mut opts = GateCheckOptions::default();
    let mut reuse = exec_inputs::ExecInputReusePolicy {
        verify_git_ancestor: true,
        ..exec_inputs::ExecInputReusePolicy::default()
    };
    let mut dump_exec_inputs = false;
    let mut log_path: Option<PathBuf> = None;
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(stdout, "{USAGE}");
                return 0;
            }
            "--json" => json = true,
            "--strict-m0" => opts.strict_m0 = true,
            "--require-exact-commit" => reuse.require_exact_commit = true,
            "--dump-exec-inputs" => dump_exec_inputs = true,
            "--receipt-store" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    let _ = writeln!(stderr, "`--receipt-store` requires a value\n{USAGE}");
                    return 2;
                };
                reuse.receipt_store = Some(PathBuf::from(v));
            }
            "--workspace-root" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    let _ = writeln!(stderr, "`--workspace-root` requires a value\n{USAGE}");
                    return 2;
                };
                root = PathBuf::from(v);
            }
            "--target-rev" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    let _ = writeln!(stderr, "`--target-rev` requires a value\n{USAGE}");
                    return 2;
                };
                opts.target_rev = Some(v.clone());
            }
            "--branch" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    let _ = writeln!(stderr, "`--branch` requires a value\n{USAGE}");
                    return 2;
                };
                match IsaBranch::parse(v) {
                    Ok(b) => opts.branch = b,
                    Err(e) => {
                        let _ = writeln!(stderr, "{e}\n{USAGE}");
                        return 2;
                    }
                }
            }
            "--log" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    let _ = writeln!(stderr, "`--log` requires a value\n{USAGE}");
                    return 2;
                };
                log_path = Some(PathBuf::from(v));
            }
            other => {
                let _ = writeln!(stderr, "unknown check-gates option `{other}`\n{USAGE}");
                return 2;
            }
        }
        i += 1;
    }
    if dump_exec_inputs {
        match exec_inputs::dump_exec_inputs_json(&root) {
            Ok(doc) => {
                let _ = writeln!(stdout, "{doc}");
                return 0;
            }
            Err(e) => {
                let _ = writeln!(stderr, "error: check-gates --dump-exec-inputs: {e}");
                return 2;
            }
        }
    }
    if opts.strict_m0 && opts.target_rev.is_none() {
        // Without a revision every record counts, however old, so a strict pass would say nothing about this tree.
        let _ = writeln!(
            stderr,
            "error: check-gates: --strict-m0 requires --target-rev, the commit the records must hold for\n{USAGE}"
        );
        return 2;
    }
    if opts.strict_m0 && !reuse.require_exact_commit && !crate::dsr::has_history(&root) {
        // Reuse takes only records from before the named commit, and without Git nothing shows which those are.
        let _ = writeln!(
            stderr,
            "error: check-gates: --strict-m0 needs the Git history of {}: run it in the checkout, or name the history of \
             an export with GIT_DIR and GIT_WORK_TREE",
            root.display()
        );
        return 2;
    }
    let mut report = match evaluate_workspace_with_reuse(&root, &opts, &reuse) {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(stderr, "error: check-gates: {e}");
            return 2;
        }
    };
    if let Some(rev) = &opts.target_rev {
        // A stale record becomes Pending before all of its branch checks. Preserve
        // the structural check even when the caller also asks for a comparison.
        let structural = GateCheckOptions {
            branch: opts.branch,
            ..GateCheckOptions::default()
        };
        let historical = match evaluate_workspace(&root, &structural) {
            Ok(r) if r.input_digests == report.input_digests => r,
            Ok(_) => {
                let _ = writeln!(
                    stderr,
                    "error: check-gates inputs changed during comparison"
                );
                return 2;
            }
            Err(e) => {
                let _ = writeln!(stderr, "error: check-gates: {e}");
                return 2;
            }
        };
        if !json {
            let _ = writeln!(
                stdout,
                "gate records (revision comparison only): historical met={} pending={}, target={rev} met={} pending={}",
                historical.m0_met, historical.m0_pending, report.m0_met, report.m0_pending
            );
        }
        for finding in historical.findings {
            if !report.findings.contains(&finding) {
                report.findings.push(finding);
            }
        }
    } else if !json {
        let _ = writeln!(
            stdout,
            "gate records are historical: no --target-rev was given, so none is shown to hold for a commit"
        );
    }
    if let Some(lp) = log_path {
        let lines = match report.log_lines(started) {
            Ok(l) => l,
            Err(e) => {
                let _ = writeln!(stderr, "error rendering log: {e}");
                return 2;
            }
        };
        if let Some(parent) = lp.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            let _ = writeln!(stderr, "error creating log dir: {e}");
            return 2;
        }
        if let Err(e) = std::fs::write(&lp, lines.join("\n") + "\n") {
            let _ = writeln!(stderr, "error writing log: {e}");
            return 2;
        }
    }
    if json {
        let _ = writeln!(stdout, "{}", report.render_json());
    } else if report.is_ok() {
        let _ = write!(stdout, "{}", report.render_text());
    } else {
        let _ = write!(stderr, "{}", report.render_text());
    }
    i32::from(!report.is_ok())
}
