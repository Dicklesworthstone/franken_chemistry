//! `xtask check-chem-claims` (G-VV-CGR-01; §49.3): the registry rules that are decidable at M0 without the execution
//! receipts, liveness registry or §48.12 floor map later children build (BD-059.03–.07).
//!
//! Checked here: rule 1 (rows and battery ids never deleted against a base registry), rule 2 fail-closed (no receipt
//! verifier exists yet, so a `green` row is refused, and `green` also needs `implemented` and a `gate_evidence` entry
//! per battery id), rule 3, rule 5 (in the reader), rule 8's `AbsoluteThreshold` refusals, rule 9's class-on-a-refusal
//! clauses, rule 10, rule 11 fail-closed (`ER-V` refused while Validated is deny-all, D-005), rule 12, rule 13's
//! `null_arms` clauses, rule 14 fail-closed (`DUR4` and service-life or lifetime qois refused: no CR-07 receipt reader
//! or `ConditionalPrognosis` model exists yet), rule 15, rule 16, and §49.1's owner rule (an `implemented` row's owners
//! exist as workspace crates).
//!
//! NOT checked, and listed as such in every report: rule 4 (replay scope by the weakest owner needs the owners' CG5-01
//! ceilings), rule 6 (the §48.12 floor map, BD-059.05), rule 7 (CGR-06 liveness and CGR-80 envelopes, BD-059.06),
//! rule 2's receipt derivation and publish-and-recheck (BD-059.04), CGR-02 manifest parity (BD-059.07), and the
//! clauses of checked rules that need inputs this check lacks: rule 8's composed-row `NL-07` uses, ordering and
//! OPEN-VV-10 ceiling (BD-059.06), rule 9's "only on a row refusing a specific chaotic MD trajectory" (no field names
//! what a refusal row refuses), rule 14's "durability rows carry `dur_rung`" and the §49.5 notes and proxy-row checks
//! (BD-059.03). A PASS here is therefore not G-VV-CGR-01 green.

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};

use super::model::{
    ClaimClass, ClaimForm, DeclaredColor, DurRung, ErRung, Exactness, GateState, ImplStatus,
    NumericalKind, PropositionKind, Registry, Row, Rung, UseKind,
};
use crate::json::format_json_string as jstr;

/// Numerical images on rule 12's model-free allow-list (atomic-weight intervals, exact simplex ratios).
pub const MODEL_FREE_IMAGES: [&str; 2] = ["sr0-ciaaw-pack", "sr0-exact-simplex"];
/// Rules this check does not decide yet, with the bead that adds each.
pub const NOT_CHECKED: [(&str, &str); 9] = [
    ("rule-2-receipts", "BD-059.04"),
    ("rule-4", "BD-059.03"),
    ("rule-6", "BD-059.05"),
    ("rule-7", "BD-059.06"),
    ("cgr-02", "BD-059.07"),
    ("rule-8-composed-uses", "BD-059.06"),
    ("rule-9-trajectory-rows", "BD-059.03"),
    ("rule-14-durability-dur-rung", "BD-059.03"),
    ("notes-and-proxy-rows", "BD-059.03"),
];
/// RULE 1.1 caps for rule 3.
pub const RULE_1_1: (u64, u64, u64) = (16, 8, 3600);
/// The V&V corpus manifest rule 10 resolves `corpus_refs` into, relative to the workspace root (§48.5: "every CG2 row
/// is pinned in `data/vv-corpus/chem/chem-v1.tsv`"; FrankenSim's kitchen manifest sits at the same place,
/// `data/vv-corpus/kitchen/kitchen-v1.tsv`). `--corpus` overrides it.
pub const CORPUS_PATH: &str = "data/vv-corpus/chem/chem-v1.tsv";

/// One refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimFinding {
    pub rule: &'static str,
    pub row: String,
    pub detail: String,
}

impl fmt::Display for ClaimFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.rule, self.row, self.detail)
    }
}

/// What the check reads besides the registry.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// The base registry for rule 1, when one exists.
    pub base: Option<Registry>,
    /// Journey ids and aliases from `data/journeys/INDEX.toml`.
    pub journeys: BTreeSet<String>,
    /// The closed gate register (`crates/fchem-vv/registers/gates.txt`).
    pub gates: BTreeSet<String>,
    /// `vvreg:` ids in the corpus manifest ([`CORPUS_PATH`] unless overridden), or `None` when that file does not
    /// exist (every corpus ref is then unresolved).
    pub corpus: Option<BTreeSet<String>>,
    /// Workspace crate names.
    pub crates: BTreeSet<String>,
}

/// The verdict.
#[derive(Debug, Clone)]
pub struct ClaimsVerdict {
    pub rows: Vec<(String, PropositionKind)>,
    pub digest: String,
    pub base_checked: bool,
    pub findings: Vec<ClaimFinding>,
}

impl ClaimsVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_rule(&self, rule: &str) -> bool {
        self.findings.iter().any(|f| f.rule == rule)
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|(k, p)| {
                format!(
                    "{{\"key\":{},\"proposition_kind\":{}}}",
                    jstr(k),
                    jstr(p.as_str())
                )
            })
            .collect();
        let findings: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"rule\":{},\"row\":{},\"detail\":{}}}",
                    jstr(f.rule),
                    jstr(&f.row),
                    jstr(&f.detail)
                )
            })
            .collect();
        let not: Vec<String> = NOT_CHECKED
            .iter()
            .map(|(r, b)| format!("{{\"rule\":{},\"bead\":{}}}", jstr(r), jstr(b)))
            .collect();
        format!(
            "{{\"ok\":{},\"registry\":{},\"rows\":[{}],\"base_checked\":{},\"not_checked\":[{}],\"findings\":[{}]}}",
            self.is_ok(),
            jstr(&self.digest),
            rows.join(","),
            self.base_checked,
            not.join(","),
            findings.join(",")
        )
    }
}

impl fmt::Display for ClaimsVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{tag} check-chem-claims: rows={}, registry={}, rule-1 base {}, findings={}",
            self.rows.len(),
            self.digest,
            if self.base_checked {
                "checked"
            } else {
                "absent (vacuous)"
            },
            self.findings.len()
        )?;
        for (k, p) in &self.rows {
            writeln!(f, "  row {k} ({p})")?;
        }
        let not: Vec<String> = NOT_CHECKED
            .iter()
            .map(|(r, b)| format!("{r} ({b})"))
            .collect();
        writeln!(
            f,
            "  NOT checked: {}; a PASS is not G-VV-CGR-01 green",
            not.join(", ")
        )?;
        for x in &self.findings {
            writeln!(f, "  - {x}")?;
        }
        Ok(())
    }
}

fn model_free_enclosure(r: &Row) -> bool {
    MODEL_FREE_IMAGES.contains(&r.key.numerical_image.as_str())
        && matches!(
            r.numerical_kind,
            NumericalKind::Exact | NumericalKind::Enclosure
        )
}

/// Apply the M0-decidable rules to `reg`.
#[must_use]
pub fn check(reg: &Registry, digest: &str, ctx: &Context) -> ClaimsVerdict {
    let mut out = Vec::new();
    let mut push = |rule: &'static str, row: &Row, detail: String| {
        out.push(ClaimFinding {
            rule,
            row: row.key.to_string(),
            detail,
        });
    };
    let keys: BTreeSet<String> = reg.keys().into_iter().collect();
    for r in &reg.rows {
        // Rule 2 (fail-closed until BD-059.04's receipt verifier exists).
        if r.gate == GateState::Green {
            push("rule-2", r, "`green` is derived only from candidate-bound execution receipts; no receipt verifier exists yet (BD-059.04), so the row is refused".into());
            if r.implementation_status != ImplStatus::Implemented {
                push("rule-2", r, "`green` needs `implemented`".into());
            }
            for g in r
                .gate_battery
                .iter()
                .filter(|g| !r.gate_evidence.contains_key(*g))
            {
                push(
                    "rule-2",
                    r,
                    format!("`green` needs a gate_evidence entry for battery id {g}"),
                );
            }
        }
        // Rule 3.
        if r.live_default.as_str() == "yes" {
            if r.gate != GateState::Green {
                push("rule-3", r, "`live_default: \"yes\"` needs `green`".into());
            }
            if matches!(r.rung, Rung::Sr3 | Rung::Srm(_)) {
                push(
                    "rule-3",
                    r,
                    format!("{} rows are campaign jobs and never live_default", r.rung),
                );
            }
            match &r.budget_row {
                None => push(
                    "rule-3",
                    r,
                    "`live_default: \"yes\"` needs a measured budget_row".into(),
                ),
                Some(b) => {
                    let over =
                        |v: &str, cap: u64| v.parse::<f64>().map_or(true, |x| x > cap as f64);
                    if over(&b.ram_gib, RULE_1_1.0)
                        || over(&b.cores, RULE_1_1.1)
                        || over(&b.wall_s, RULE_1_1.2)
                    {
                        push(
                            "rule-3",
                            r,
                            "budget_row exceeds RULE 1.1 (16 GiB, 8 cores, 3600 s)".into(),
                        );
                    }
                    if b.receipt.trim().is_empty() {
                        push("rule-3", r, "budget_row has no measured receipt".into());
                    }
                }
            }
        }
        // Rule 8.
        if r.permitted_uses
            .iter()
            .any(|u| u.kind == UseKind::AbsoluteThreshold)
        {
            if r.exactness.contains(&Exactness::Est) {
                push(
                    "rule-8",
                    r,
                    "`AbsoluteThreshold` is refused for an X-Est row".into(),
                );
            }
            if r.rung == Rung::Sr3 && r.key.qoi.split('-').any(|p| p == "tg") {
                push("rule-8", r, "`AbsoluteThreshold` on an SR3 Tg row needs an EndpointValidation receipt; none is readable yet".into());
            }
        }
        // Rule 9.
        if r.claim_class == ClaimClass::ExactLongChaoticTrajectory
            && r.proposition_kind != PropositionKind::Refusal
        {
            push(
                "rule-9",
                r,
                "`exact-long-chaotic-trajectory` exists only on refusal rows, never as a target"
                    .into(),
            );
        }
        if r.proposition_kind == PropositionKind::Refusal
            && !matches!(
                r.claim_class,
                ClaimClass::None | ClaimClass::ExactLongChaoticTrajectory
            )
        {
            push(
                "rule-9",
                r,
                format!(
                    "a refusal row takes `none` (or the chaotic-trajectory class), not `{}`",
                    r.claim_class
                ),
            );
        }
        // Rule 10.
        for c in &r.corpus_refs {
            let ok = c.starts_with("vvreg:chem-")
                && ctx.corpus.as_ref().is_some_and(|ids| ids.contains(c));
            if !ok {
                push(
                    "rule-10",
                    r,
                    format!("corpus ref {c} does not resolve into chem-v1.tsv"),
                );
            }
        }
        // Rule 11 (fail-closed while Validated is deny-all).
        if r.er_rung == ErRung::V {
            push(
                "rule-11",
                r,
                "`ER-V` needs an active claim-bound admission; Validated is deny-all (D-005)"
                    .into(),
            );
        }
        // Rule 12.
        if r.declared_color == DeclaredColor::VerifiedEnclosure && !model_free_enclosure(r) {
            push("rule-12", r, "`verified-enclosure` only for model-free allow-listed images with Exact or Enclosure".into());
        }
        // Rule 13.
        if r.null_arms.is_empty() && !model_free_enclosure(r) {
            push(
                "rule-13",
                r,
                "`null_arms` is empty on a row that is not a model-free enclosure".into(),
            );
        }
        if r.key.subject_family.contains("coating")
            && !r.null_arms.iter().any(|a| a.as_str() == "NULL-R")
        {
            push("rule-13", r, "a coating-screen row carries NULL-R".into());
        }
        // Rule 14 (fail-closed).
        if r.dur_rung == Some(DurRung::Dur4) {
            push(
                "rule-14",
                r,
                "`DUR4` needs a CR-07 receipt; no reader exists yet".into(),
            );
        }
        let q = &r.key.qoi;
        if q.contains("service-life") || q.split('-').any(|p| p == "lifetime") {
            push("rule-14", r, "a qoi naming service life or lifetime is refused (MR47); ConditionalPrognosis rows are not modelled yet".into());
        }
        // Rule 15.
        for j in r.journeys.iter().filter(|j| !ctx.journeys.contains(*j)) {
            push(
                "rule-15",
                r,
                format!("journey {j} does not resolve into data/journeys/"),
            );
        }
        if r.claim_form == ClaimForm::NoUsefulBound && r.evidence_action_plan.is_none() {
            push(
                "rule-15",
                r,
                "a NoUsefulBound row carries an EvidenceActionPlan or NoKnownIdentifyingAction"
                    .into(),
            );
        }
        // Rule 16.
        for g in r
            .gate_battery
            .iter()
            .chain(r.gate_evidence.keys())
            .filter(|g| !ctx.gates.contains(*g))
        {
            push(
                "rule-16",
                r,
                format!("gate id {g} is not in the closed GateId register"),
            );
        }
        // §49.1 owners.
        if r.implementation_status == ImplStatus::Implemented {
            for o in r.owner_crates.iter().filter(|o| !ctx.crates.contains(*o)) {
                push(
                    "owners",
                    r,
                    format!("owner crate {o} does not exist; the row stays unimplemented"),
                );
            }
        }
        if let Some(s) = &r.superseded_by
            && !keys.contains(&s.to_string())
        {
            push("rule-1", r, format!("superseded_by {s} names no row"));
        }
    }
    // Rule 1 against the base.
    if let Some(base) = &ctx.base {
        for b in &base.rows {
            match reg.rows.iter().find(|r| r.key == b.key) {
                None => out.push(ClaimFinding {
                    rule: "rule-1",
                    row: b.key.to_string(),
                    detail: "row deleted; rows are never deleted, a replaced row carries superseded_by (D21)".into(),
                }),
                Some(r) => {
                    for g in b.gate_battery.difference(&r.gate_battery) {
                        out.push(ClaimFinding {
                            rule: "rule-1",
                            row: b.key.to_string(),
                            detail: format!("battery gate id {g} deleted (D21)"),
                        });
                    }
                }
            }
        }
    }
    ClaimsVerdict {
        rows: reg
            .rows
            .iter()
            .map(|r| (r.key.to_string(), r.proposition_kind))
            .collect(),
        digest: digest.to_owned(),
        base_checked: ctx.base.is_some(),
        findings: out,
    }
}

/// Gate ids from the register file (`<id>` or `<id> <Kind>` per line, `#` comments).
#[must_use]
pub fn read_gates(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

/// Journey ids and aliases from an `INDEX.toml` (`id = "…"` and `aliases = [ … ]` lines).
#[must_use]
pub fn read_journey_ids(index_toml: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in index_toml.lines().map(str::trim) {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if matches!(k.trim(), "id" | "aliases") {
            out.extend(
                v.split('"')
                    .skip(1)
                    .step_by(2)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
            );
        }
    }
    out
}

/// `vvreg:` ids in a `chem-v1.tsv` (first column of each non-header line).
#[must_use]
pub fn read_corpus(tsv: &str) -> BTreeSet<String> {
    tsv.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next())
        .filter(|c| c.starts_with("vvreg:"))
        .map(str::to_owned)
        .collect()
}

/// Build the context from a workspace: the gate register, the journey index, the corpus manifest (`corpus`, or
/// [`CORPUS_PATH`] under `root`) and the crate directories.
pub fn context(
    root: &Path,
    base: Option<Registry>,
    corpus: Option<&Path>,
) -> Result<Context, String> {
    let gates = crate::read_text(&root.join("crates/fchem-vv/registers/gates.txt"))?;
    let index = crate::read_text(&root.join("data/journeys/INDEX.toml"))?;
    let corpus_path = corpus.map_or_else(|| root.join(CORPUS_PATH), Path::to_path_buf);
    let corpus = corpus_path
        .is_file()
        .then(|| crate::read_text(&corpus_path))
        .transpose()?
        .map(|t| read_corpus(&t));
    let mut crates = BTreeSet::new();
    if let Ok(entries) = std::fs::read_dir(root.join("crates")) {
        for e in entries.flatten() {
            if e.path().join("Cargo.toml").is_file()
                && let Ok(name) = e.file_name().into_string()
            {
                crates.insert(name);
            }
        }
    }
    Ok(Context {
        base,
        journeys: read_journey_ids(&index),
        gates: read_gates(&gates),
        corpus,
        crates,
    })
}

fn git_succeeds(root: &Path, args: &[&str]) -> Result<bool, String> {
    std::process::Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map(|o| o.status.success())
        .map_err(|e| format!("failed to invoke git: {e}"))
}

/// True when `rev` names a commit in the repository at `root`.
pub fn rev_resolves(root: &Path, rev: &str) -> Result<bool, String> {
    git_succeeds(
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{rev}^{{commit}}"),
        ],
    )
}

/// The base registry at `rev` via `git show`, `None` when that revision has no `fchem-claims.json`. A revision that
/// does not resolve is an error, never an absent base: rule 1 against it would pass vacuously.
pub fn base_from_git(root: &Path, rev: &str) -> Result<Option<Registry>, String> {
    if !rev_resolves(root, rev)? {
        return Err(format!(
            "base revision `{rev}` does not resolve to a commit in `{}`; rule 1 needs it (or pass --no-base)",
            root.display()
        ));
    }
    let blob = format!("{rev}:fchem-claims.json");
    if !git_succeeds(root, &["cat-file", "-e", &blob])? {
        return Ok(None);
    }
    let out = std::process::Command::new("git")
        .current_dir(root)
        .args(["show", &blob])
        .output()
        .map_err(|e| format!("failed to invoke git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git show {blob} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8(out.stdout).map_err(|e| format!("base registry: {e}"))?;
    Registry::parse(&text)
        .map(Some)
        .map_err(|e| format!("base registry at {rev}: {e}"))
}

pub const CLAIMS_USE: &str = "Usage: cargo xtask check-chem-claims [--claims PATH] [--workspace-root PATH] [--base REV | --base-file PATH | --no-base] [--corpus PATH] [--json] [-h|--help]\n";

/// CLI.
pub fn run_cli(
    args: &[String],
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> Result<i32, String> {
    let (mut claims, mut root, mut base_rev, mut base_file, mut no_base, mut corpus, mut jm, mut i) = (
        None::<PathBuf>,
        None::<PathBuf>,
        None::<String>,
        None::<PathBuf>,
        false,
        None::<PathBuf>,
        false,
        0,
    );
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLAIMS_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--no-base" => {
                no_base = true;
                i += 1;
            }
            "--claims" => claims = crate::next_path(args, &mut i, "--claims")?,
            "--workspace-root" => root = crate::next_path(args, &mut i, "--workspace-root")?,
            "--base-file" => base_file = crate::next_path(args, &mut i, "--base-file")?,
            "--corpus" => corpus = crate::next_path(args, &mut i, "--corpus")?,
            "--base" => base_rev = Some(crate::next_arg(args, &mut i, "--base")?.to_owned()),
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-chem-claims`\n\n{CLAIMS_USE}"
                ));
            }
        }
    }
    let root = match root {
        Some(r) => r,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let path = claims.unwrap_or_else(|| root.join("fchem-claims.json"));
    let text = crate::read_text(&path)?;
    let reg = Registry::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let base = if no_base {
        None
    } else if let Some(f) = base_file {
        let t = crate::read_text(&f)?;
        Some(Registry::parse(&t).map_err(|e| format!("{}: {e}", f.display()))?)
    } else if let Some(rev) = base_rev.as_deref() {
        base_from_git(&root, rev)?
    } else if rev_resolves(&root, "HEAD")? {
        base_from_git(&root, "HEAD")?
    } else {
        // The default base outside a git checkout (an exported tree): rule 1 is reported `absent (vacuous)`.
        None
    };
    let ctx = context(&root, base, corpus.as_deref())?;
    let v = check(&reg, &crate::journey::b3::digest(text.as_bytes()), &ctx);
    let mut text_out = String::new();
    let _ = write!(text_out, "{v}");
    Ok(crate::emit(
        v.is_ok(),
        &text_out,
        &v.to_json_line(),
        jm,
        out,
        err,
    ))
}
