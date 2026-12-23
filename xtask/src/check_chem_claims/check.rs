//! `xtask check-chem-claims` (G-VV-CGR-01 and G-VV-CGR-02; §49.3, §48.10): every rule of §49.3 over `fchem-claims.json`
//! plus the vv-manifest parity over `chem-v1.tsv` (BD-059.01–.07).
//!
//! Checked here: rule 1 (rows and battery ids never deleted against a base registry), rule 2 (`gate` derived from
//! candidate-bound receipts, [`super::receipts`]; a stored value that differs fails), rule 3, rule 4 (replay scope by
//! the weakest existing owner, [`super::structural`]), rule 5 (in the reader), rule 6 (the §48.12 map,
//! [`super::floor`], with INV-CLM-08's grep arm), rule 7 (liveness for a `green` row's battery), rule 8
//! (`AbsoluteThreshold` refusals, the raw `tg-md-descriptor` ban, OPEN-VV-10's ceiling), rule 9 (including the
//! chaotic-trajectory code), rule 10, rule 11 fail-closed (`ER-V` refused while Validated is deny-all, D-005), rule 12
//! (against the committed allow-list), rule 13's `null_arms` clauses, rule 14 (durability rows carry `dur_rung`;
//! `DUR4` and service-life or lifetime qois refused fail-closed), rules 15 and 16, §49.1's owner rule, §49.5's notes and
//! proxy-row checks, the month-6 freeze, and CGR-02 ([`super::manifest`]).
//!
//! Listed in every report: the clauses decided fail-closed until their input exists ([`FAIL_CLOSED`]), the clauses no
//! input can decide yet ([`NOT_CHECKED`]), and each row or family left undecided (rule 4 owners that do not exist yet;
//! a hold-out fraction with no value-bearing rows). A PASS is therefore not G-VV-CGR-01 green on its own.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};

use super::floor::{self, FloorMap};
use super::manifest::{self, Manifest};
use super::model::{
    ClaimClass, ClaimForm, DeclaredColor, DurRung, ErRung, EvidenceKind, Exactness, GateState,
    ImplStatus, NumericalKind, PropositionKind, Registry, Row, Rung, UseKind,
};
use super::receipts::{self, ReceiptEnv};
use super::structural::{self, FreezeRecord, OwnerDet, Rule4};
use crate::json::format_json_string as jstr;

/// Numerical images on rule 12's model-free allow-list (atomic weights, exact simplex and PU stoichiometric arithmetic).
pub const MODEL_FREE_IMAGES: [&str; 3] = ["sr0-ciaaw-pack", "sr0-exact-simplex", "sr0-pu-conv-1"];
/// Clauses no input can decide yet, with the bead that supplies the input. Never counted a pass.
pub const NOT_CHECKED: [(&str, &str); 2] = [
    // §49.3 rule 8: a composed row lists only uses every load-bearing input supports; no field names a row's inputs.
    ("rule-8-composed-nl07", "BD-450.07"),
    // §49.3 rule 13: coating-screen rows scored only on rule-undecidable pairs, NULL-R under DR-X2-08.
    ("rule-13-null-r-dr-x2-08", "BD-154.04"),
];
/// Clauses decided fail-closed (the row is refused or held `ungated`) until their input exists, with its bead.
pub const FAIL_CLOSED: [(&str, &str); 6] = [
    ("rule-8-endpoint-validation", "BD-459"),
    ("rule-8-kver-threshold-grant", "BD-450"),
    ("rule-11-er-v-admission", "BD-049"),
    ("rule-14-dur4-cr07", "BD-147.03"),
    ("rule-14-conditional-prognosis", "BD-504"),
    // Provider method-card applicability reader awaits M1 BD-136.19/.20: every provider-conditioned gate joins the floor fail-closed.
    ("rule-6-provider-applicability", "BD-136.19"),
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
    /// The §48.12 map ([`floor::MAP_PATH`]); `None` when it is absent or unreadable (rule 6 then fails closed).
    pub floor: Option<FloorMap>,
    /// Owner crates' composed determinism (rule 4), by crate name.
    pub owners: BTreeMap<String, OwnerDet>,
    /// The parsed corpus manifest for CGR-02; `None` when the file does not exist.
    pub manifest: Option<Manifest>,
    /// Receipts, declared gate inputs and kinds (rules 2 and 7).
    pub receipts: ReceiptEnv,
    /// Month-6 freeze records ([`structural::FREEZE_PATH`]).
    pub freeze: Vec<FreezeRecord>,
    /// INV-CLM-08 grep hits `(path, line, text)` over first-party sources.
    pub claim_class_hits: Vec<(String, usize, String)>,
    /// INV-CLM-70 lint hits `(path, line, "pattern: code")` over the same sources (BD-450.07,
    /// [`super::permission_lint`]).
    pub permission_order_hits: Vec<(String, usize, String)>,
    /// Inputs that exist but do not read, as `(rule, detail)`; each is a finding (fail-closed).
    pub input_errors: Vec<(&'static str, String)>,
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

/// One keyed tally (KILL-VV-01's measurement, §51.1; consumer BD-138.02): a row key with its derived and stored gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    pub key: String,
    pub derived: GateState,
    pub stored: GateState,
}

/// The verdict.
#[derive(Debug, Clone)]
pub struct ClaimsVerdict {
    pub rows: Vec<(String, PropositionKind)>,
    pub digest: String,
    pub base_checked: bool,
    pub findings: Vec<ClaimFinding>,
    /// Keyed tallies, in key order.
    pub tallies: Vec<Tally>,
    /// `(rule, subject, detail)` left undecided: never a pass and never a finding.
    pub undecided: Vec<(&'static str, String, String)>,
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
        let pairs = |v: &[(&str, &str)]| -> Vec<String> {
            v.iter()
                .map(|(r, b)| format!("{{\"rule\":{},\"bead\":{}}}", jstr(r), jstr(b)))
                .collect()
        };
        let not = pairs(&NOT_CHECKED);
        let closed = pairs(&FAIL_CLOSED);
        let tallies: Vec<String> = self
            .tallies
            .iter()
            .map(|t| {
                format!(
                    "{{\"key\":{},\"derived\":{},\"stored\":{}}}",
                    jstr(&t.key),
                    jstr(t.derived.as_str()),
                    jstr(t.stored.as_str())
                )
            })
            .collect();
        let undecided: Vec<String> = self
            .undecided
            .iter()
            .map(|(r, s, d)| {
                format!(
                    "{{\"rule\":{},\"subject\":{},\"detail\":{}}}",
                    jstr(r),
                    jstr(s),
                    jstr(d)
                )
            })
            .collect();
        format!(
            "{{\"ok\":{},\"registry\":{},\"rows\":[{}],\"base_checked\":{},\"not_checked\":[{}],\"fail_closed\":[{}],\"undecided\":[{}],\"tallies\":[{}],\"findings\":[{}]}}",
            self.is_ok(),
            jstr(&self.digest),
            rows.join(","),
            self.base_checked,
            not.join(","),
            closed.join(","),
            undecided.join(","),
            tallies.join(","),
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
        for t in &self.tallies {
            writeln!(
                f,
                "  tally {} derived={} stored={}",
                t.key, t.derived, t.stored
            )?;
        }
        for (r, s, d) in &self.undecided {
            writeln!(f, "  undecided [{r}] {s}: {d}")?;
        }
        let list = |v: &[(&str, &str)]| -> String {
            v.iter()
                .map(|(r, b)| format!("{r} ({b})"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        writeln!(
            f,
            "  fail-closed until their input exists: {}",
            list(&FAIL_CLOSED)
        )?;
        writeln!(
            f,
            "  NOT checked: {}; a PASS is not G-VV-CGR-01 green",
            list(&NOT_CHECKED)
        )?;
        for x in &self.findings {
            writeln!(f, "  - {x}")?;
        }
        Ok(())
    }
}

fn model_free_enclosure(r: &Row) -> bool {
    if r.key.numerical_image == "sr0-exact-simplex" {
        return r.key.subject_family == "formulation"
            && r.proposition_kind == PropositionKind::AlgebraicIdentity
            && r.numerical_kind == NumericalKind::Exact
            && matches!(
                r.key.qoi.as_str(),
                "composition-closure" | "pcm-capsule-feed-mass-fraction"
            );
    }
    if r.key.numerical_image == "sr0-pu-conv-1" {
        return r.key.subject_family == "formulation"
            && r.proposition_kind == PropositionKind::AlgebraicIdentity
            && r.numerical_kind == NumericalKind::Exact
            && matches!(
                r.key.qoi.as_str(),
                "commanded-isocyanate-index" | "active-hydrogen-equivalents"
            );
    }
    MODEL_FREE_IMAGES.contains(&r.key.numerical_image.as_str())
        && matches!(
            r.numerical_kind,
            NumericalKind::Exact | NumericalKind::Enclosure
        )
}

/// Check the semantics before projecting a registry into the journey runner's set of names.
/// The runner separately checks the adapter's key and the admission for the actual inputs.
pub(crate) fn check_journey_binding(r: &Row) -> Result<(), String> {
    let matches = match r.key.to_string().as_str() {
        "formulation/sr0-exact-simplex/pcm-capsule-feed-mass-fraction"
        | "formulation/sr0-pu-conv-1/active-hydrogen-equivalents"
        | "formulation/sr0-pu-conv-1/commanded-isocyanate-index" => {
            model_free_enclosure(r)
                && r.claim_form == ClaimForm::Absolute
                && r.declared_color == DeclaredColor::VerifiedEnclosure
        }
        "pcm-composite/sr0-full-transition/latent-budget-j-per-kg-composite" => {
            r.proposition_kind == PropositionKind::ConstitutiveEvaluation
                && r.numerical_kind == NumericalKind::Estimate
                && r.claim_form == ClaimForm::Prior
                && r.declared_color == DeclaredColor::Estimated
        }
        _ => return Ok(()),
    };
    if !matches || !r.permitted_uses.is_empty() {
        return Err(format!(
            "{}: incompatible journey quantity or authority",
            r.key
        ));
    }
    Ok(())
}

/// Apply every rule to `reg`.
#[must_use]
pub fn check(reg: &Registry, digest: &str, ctx: &Context) -> ClaimsVerdict {
    let mut out = Vec::new();
    let mut tallies = Vec::new();
    let mut undecided: Vec<(&'static str, String, String)> = Vec::new();
    let mut push = |rule: &'static str, row: &Row, detail: String| {
        out.push(ClaimFinding {
            rule,
            row: row.key.to_string(),
            detail,
        });
    };
    let keys: BTreeSet<String> = reg.keys().into_iter().collect();
    for r in &reg.rows {
        // Rule 2: `gate` is derived from candidate-bound receipts; a stored value that differs fails.
        let derived = receipts::derive(r, &ctx.receipts);
        if derived.state != r.gate {
            let why: Vec<&str> = derived.reasons.iter().take(4).map(String::as_str).collect();
            push(
                "rule-2",
                r,
                format!(
                    "stored `gate` {} differs from {}, the state derived from candidate-bound receipts{}",
                    r.gate,
                    derived.state,
                    if why.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " ({}{})",
                            why.join("; "),
                            if derived.reasons.len() > 4 {
                                "; …"
                            } else {
                                ""
                            }
                        )
                    }
                ),
            );
        }
        tallies.push(Tally {
            key: r.key.to_string(),
            derived: derived.state,
            stored: r.gate,
        });
        // Rule 7: a `green` row's battery is live (CGR-06 pairs, declared GateKind; SOC gates need CGR-80 envelopes).
        if r.gate == GateState::Green {
            for l in &derived.liveness {
                push("rule-7", r, l.clone());
            }
        }
        // §49.5 proxy rows, classified from the gate records' provenance.
        for m in structural::proxy_failures(r, &derived.records) {
            push("proxy-rows", r, m);
        }
        // §49.5 notes: every number in `notes` is carried by a field of the row.
        let loose = structural::notes_numbers_not_in_fields(r);
        if !loose.is_empty() {
            push(
                "notes",
                r,
                format!(
                    "notes state {} that no field of the row carries; notes never carry a claim (§49.5)",
                    loose.join(", ")
                ),
            );
        }
        // Rule 4.
        match structural::rule4(r, &ctx.owners) {
            Rule4::Pass => {}
            Rule4::Fail(m) => push("rule-4", r, m),
            Rule4::Undecided(absent) => {
                let d = format!(
                    "owner crate(s) {} do not exist yet, so determinism {} composes over an incomplete owner set",
                    absent.join(", "),
                    r.determinism
                );
                if r.implementation_status == ImplStatus::Implemented || r.gate == GateState::Green
                {
                    push(
                        "rule-4",
                        r,
                        format!("{d}; an implemented or green row needs every owner"),
                    );
                } else {
                    undecided.push(("rule-4", r.key.to_string(), d));
                }
            }
        }
        // Rule 6 (and rule 8's OPEN-VV-10 ceiling, computed from the same map).
        if let Some(map) = &ctx.floor {
            for f in map.check_row(r) {
                let rule = if f.class == "uses-ceiling" {
                    "rule-8"
                } else {
                    "rule-6"
                };
                push(rule, r, format!("{}: {}", f.class, f.detail));
            }
        }
        if r.gate == GateState::Green {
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
            if [&r.key.subject_family, &r.key.numerical_image, &r.key.qoi]
                .iter()
                .any(|p| p.contains("tg-md-descriptor"))
            {
                push(
                    "rule-8",
                    r,
                    "the raw `tg-md-descriptor` never carries `AbsoluteThreshold` (absolute Tg is always NoClaim, B2)"
                        .into(),
                );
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
        // Rule 9: the chaotic-trajectory class only on the row refusing a specific chaotic MD trajectory, and every
        // refusal row names the §29.6 code it refuses (`refusal-<area>-<code>`).
        if r.proposition_kind == PropositionKind::Refusal {
            let code = floor::refusal_code(r);
            if code.is_none() {
                push(
                    "rule-9",
                    r,
                    format!(
                        "a refusal row names the §29.6 code it refuses as its numerical_image, `refusal-<area>-<code>`; \
                         `{}` names none",
                        r.key.numerical_image
                    ),
                );
            }
            if r.claim_class == ClaimClass::ExactLongChaoticTrajectory
                && code.as_deref() != Some("FCHEM-GYM-CHAOTIC-TARGET")
            {
                push(
                    "rule-9",
                    r,
                    format!(
                        "`exact-long-chaotic-trajectory` is only for the row refusing a specific chaotic MD trajectory \
                         (FCHEM-GYM-CHAOTIC-TARGET); this row refuses {}",
                        code.as_deref().unwrap_or("no stated code")
                    ),
                );
            }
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
        if let Err(reason) = check_journey_binding(r) {
            push("journey-binding", r, reason);
        }
        // Rule 12.
        if r.declared_color == DeclaredColor::VerifiedEnclosure && !model_free_enclosure(r) {
            push("rule-12", r, "`verified-enclosure` only for model-free allow-listed images with Exact or Enclosure".into());
        }
        if r.declared_color == DeclaredColor::VerifiedEnclosure
            && !ctx
                .floor
                .as_ref()
                .is_some_and(|m| m.model_free_images.contains(&r.key.numerical_image))
        {
            push(
                "rule-12",
                r,
                format!(
                    "`verified-enclosure` needs {} on the committed allow-list ({})",
                    r.key.numerical_image,
                    floor::MAP_PATH
                ),
            );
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
        if structural::is_durability_row(r) && r.dur_rung.is_none() {
            push(
                "rule-14",
                r,
                "a durability row carries `dur_rung` (§49.1; a ConditionalPrognosis is not modelled yet, BD-504)".into(),
            );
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
    // Inputs that exist but do not read.
    for (rule, d) in &ctx.input_errors {
        out.push(ClaimFinding {
            rule,
            row: "registry".into(),
            detail: d.clone(),
        });
    }
    // Rule 6 fails closed without its map; rule 12's allow-list must equal the compiled one.
    match &ctx.floor {
        None => out.push(ClaimFinding {
            rule: "rule-6",
            row: "registry".into(),
            detail: format!(
                "the §48.12 map {} is absent, so no row's floor is decided (fail-closed)",
                floor::MAP_PATH
            ),
        }),
        Some(m) => {
            let compiled: BTreeSet<String> =
                MODEL_FREE_IMAGES.iter().map(|s| (*s).to_owned()).collect();
            if m.model_free_images != compiled {
                out.push(ClaimFinding {
                    rule: "rule-12",
                    row: "registry".into(),
                    detail: format!(
                        "the committed allow-list {{{}}} is not the checker's {{{}}}",
                        m.model_free_images
                            .iter()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", "),
                        MODEL_FREE_IMAGES.join(", ")
                    ),
                });
            }
        }
    }
    // INV-CLM-08: ClaimClass is never extended.
    for (path, line, text) in &ctx.claim_class_hits {
        out.push(ClaimFinding {
            rule: "inv-clm-08",
            row: format!("{path}:{line}"),
            detail: format!("`{text}` declares or extends a ClaimClass; rows map onto fs-evidence's eight classes"),
        });
    }
    if let Some(m) = floor::mirror_mismatch() {
        out.push(ClaimFinding {
            rule: "inv-clm-08",
            row: "registry".into(),
            detail: m,
        });
    }
    // INV-CLM-70 (BD-450.07): no first-party code compares, minimizes or maximizes over permissions.
    for (path, line, text) in &ctx.permission_order_hits {
        out.push(ClaimFinding {
            rule: "inv-clm-70",
            row: format!("{path}:{line}"),
            detail: format!(
                "`{text}` orders UsePermission; permissions are unordered operation kinds (§6.3, INV-CLM-70)"
            ),
        });
    }
    // Month-6 freeze.
    for (row, detail) in structural::freeze_failures(reg, ctx.base.as_ref(), &ctx.freeze) {
        out.push(ClaimFinding {
            rule: "month-6-freeze",
            row,
            detail,
        });
    }
    // CGR-02: vv-manifest parity, and every `vvreg:chem-*` evidence ref resolves (corpus_refs are rule 10's).
    match &ctx.manifest {
        None => out.push(ClaimFinding {
            rule: "cgr-02",
            row: "chem-v1.tsv".into(),
            detail: format!("the corpus manifest {CORPUS_PATH} is absent (fail-closed)"),
        }),
        Some(m) => {
            for f in &m.findings {
                out.push(ClaimFinding {
                    rule: "cgr-02",
                    row: f.subject.clone(),
                    detail: format!("{}: {}", f.check, f.detail),
                });
            }
            if !m.fraction_decided() {
                undecided.push((
                    "cgr-02",
                    "chem-v1.tsv".into(),
                    "no value-bearing rows, so the >= 25 % hold-out fraction per family is undecided (corpus rows: BD-166)"
                        .into(),
                ));
            }
            for (fam, f) in &m.families {
                if f.value_bearing == 0 {
                    undecided.push((
                        "cgr-02",
                        fam.clone(),
                        "family has no value-bearing rows; its hold-out fraction is undecided, never a pass".into(),
                    ));
                }
            }
        }
    }
    for r in &reg.rows {
        let refs = r
            .evidence
            .iter()
            .filter(|e| e.kind == EvidenceKind::Vvreg)
            .map(|e| e.reference.as_str());
        for u in manifest::unresolved(refs, ctx.manifest.as_ref()) {
            out.push(ClaimFinding {
                rule: "cgr-02",
                row: r.key.to_string(),
                detail: format!("evidence ref {u} does not resolve to a chem-v1.tsv case id"),
            });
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
        tallies: {
            tallies.sort_by(|a, b| a.key.cmp(&b.key));
            tallies
        },
        undecided,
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

/// `vvreg:` ids in a `chem-v1.tsv`: a first column that is itself a `vvreg:` id, and, for a kitchen-format row
/// (`schema_version` 1 with a `chem-*` case id in the second column, [`manifest::KITCHEN_HEADER`]), `vvreg:<case_id>`.
#[must_use]
pub fn read_corpus(tsv: &str) -> BTreeSet<String> {
    tsv.lines().filter_map(corpus_row_id).collect()
}

/// The `vvreg:` id one `chem-v1.tsv` line carries, if any ([`read_corpus`]; CGR-07's `tsv-first-column` extractor reads
/// the same ids row by row).
#[must_use]
pub fn corpus_row_id(line: &str) -> Option<String> {
    if line.starts_with('#') {
        return None;
    }
    let mut cols = line.split('\t');
    let first = cols.next().unwrap_or("");
    if first.starts_with("vvreg:") {
        return Some(first.to_owned());
    }
    let id = cols.next().map(str::trim)?;
    (first.trim() == "1" && id.starts_with("chem-")).then(|| format!("vvreg:{id}"))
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
    let corpus_text = corpus_path
        .is_file()
        .then(|| crate::read_text(&corpus_path))
        .transpose()?;
    let manifest = corpus_text.as_deref().map(manifest::check_manifest);
    let corpus = corpus_text.map(|t| read_corpus(&t));
    let mut input_errors = Vec::new();
    let floor = if root.join(floor::MAP_PATH).is_file() {
        match FloorMap::load(root) {
            Ok(m) => Some(m),
            Err(e) => {
                input_errors.push(("rule-6", e));
                None
            }
        }
    } else {
        None
    };
    let mut declarations = BTreeMap::new();
    let decl_path = root.join(receipts::GATE_INPUTS_PATH);
    if decl_path.is_file() {
        match receipts::parse_gate_inputs(&crate::read_text(&decl_path)?) {
            Ok(d) => declarations = d,
            Err(e) => input_errors.push(("rule-2", e)),
        }
    }
    let mut freeze = Vec::new();
    let freeze_path = root.join(structural::FREEZE_PATH);
    if freeze_path.is_file() {
        match structural::parse_freeze(&crate::read_text(&freeze_path)?) {
            Ok(f) => freeze = f,
            Err(e) => input_errors.push(("month-6-freeze", e)),
        }
    }
    let (claim_class_hits, permission_order_hits) = match floor::first_party_sources(root) {
        Ok(files) => (
            floor::grep_claim_class(&files),
            super::permission_lint::lint_sources(&files),
        ),
        Err(e) => {
            input_errors.push((
                "inv-clm-08",
                format!("the first-party sources do not read: {e}"),
            ));
            input_errors.push((
                "inv-clm-70",
                format!("the first-party sources do not read: {e}"),
            ));
            (Vec::new(), Vec::new())
        }
    };
    let candidate_rev = std::env::var("FCHEM_GIT_REV").ok().filter(|v| {
        v.len() == 40
            && v.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    });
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
        receipts: ReceiptEnv {
            root: root.to_path_buf(),
            store: None,
            candidate_rev,
            declarations,
            kinds: receipts::read_kinds(&gates),
            corpus: corpus.clone(),
            digest_memo: Some(Default::default()),
        },
        corpus,
        crates,
        floor,
        owners: structural::owner_dets(root),
        manifest,
        freeze,
        claim_class_hits,
        permission_order_hits,
        input_errors,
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

pub const CLAIMS_USE: &str = "Usage: cargo xtask check-chem-claims [--claims PATH] [--workspace-root PATH] [--base REV | --base-file PATH | --no-base] [--corpus PATH] [--receipt-store DIR] [--candidate-rev REV] [--wedge-manifest PATH [--enforce-kill-vv-01] | --freeze-wedge-manifest PATH [--frozen-on YYYY-MM-DD]] [--json] [-h|--help]\n";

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
    let (mut store, mut cand) = (None::<PathBuf>, None::<String>);
    let (mut wedge_manifest, mut freeze_manifest_path, mut frozen_on, mut enforce_kill_vv_01) =
        (None::<PathBuf>, None::<PathBuf>, None::<String>, false);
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
            "--receipt-store" => store = crate::next_path(args, &mut i, "--receipt-store")?,
            "--wedge-manifest" => {
                wedge_manifest = crate::next_path(args, &mut i, "--wedge-manifest")?;
            }
            "--enforce-kill-vv-01" => {
                enforce_kill_vv_01 = true;
                i += 1;
            }
            "--freeze-wedge-manifest" => {
                freeze_manifest_path = crate::next_path(args, &mut i, "--freeze-wedge-manifest")?;
            }
            "--frozen-on" => {
                frozen_on = Some(crate::next_arg(args, &mut i, "--frozen-on")?.to_owned());
            }
            "--candidate-rev" => {
                cand = Some(crate::next_arg(args, &mut i, "--candidate-rev")?.to_owned());
            }
            "--base" => base_rev = Some(crate::next_arg(args, &mut i, "--base")?.to_owned()),
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-chem-claims`\n\n{CLAIMS_USE}"
                ));
            }
        }
    }
    if wedge_manifest.is_some() && freeze_manifest_path.is_some() {
        return Err("cannot combine `--wedge-manifest` and `--freeze-wedge-manifest`".to_owned());
    }
    if frozen_on.is_some() && freeze_manifest_path.is_none() {
        return Err("`--frozen-on` requires `--freeze-wedge-manifest`".to_owned());
    }
    if enforce_kill_vv_01 && wedge_manifest.is_none() {
        return Err("`--enforce-kill-vv-01` requires `--wedge-manifest`".to_owned());
    }
    let root = match root {
        Some(r) => r,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let path = claims.unwrap_or_else(|| root.join("fchem-claims.json"));
    let text = crate::read_text(&path)?;
    let reg = Registry::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if let Some(target) = freeze_manifest_path {
        let date =
            frozen_on.unwrap_or_else(|| crate::loc::records::UtcDate::today_utc().to_string());
        let keys = super::wedge_manifest::select_wedge_1_keys(&reg);
        let (rendered, digest) = super::wedge_manifest::freeze_manifest(&reg, &text, &keys, &date)?;
        match std::fs::symlink_metadata(&target) {
            Ok(md) => {
                if !md.is_file() {
                    return Err(format!("`{}` must be a regular file", target.display()));
                }
                let existing = std::fs::read_to_string(&target)
                    .map_err(|e| format!("read `{}`: {e}", target.display()))?;
                if existing != rendered {
                    return Err(format!(
                        "refusing to overwrite already-frozen manifest `{}` with differing bytes (BD-063.08; CGR-07)",
                        target.display()
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Some(parent) = target.parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("create dir `{}`: {e}", parent.display()))?;
                }
                std::fs::write(&target, &rendered)
                    .map_err(|e| format!("write `{}`: {e}", target.display()))?;
            }
            Err(e) => {
                return Err(format!("stat `{}`: {e}", target.display()));
            }
        }
        let line = format!(
            "FROZEN {} ({} keys, manifest_blake3={digest})\n",
            target.display(),
            keys.len()
        );
        let jline = format!(
            "{{\"bead\":\"BD-063.08\",\"path\":{},\"denominator\":{},\"manifest_blake3\":{}}}",
            jstr(&target.display().to_string()),
            keys.len(),
            jstr(&digest)
        );
        return Ok(crate::emit(true, &line, &jline, jm, out, err));
    }
    if let Some(wm_path) = wedge_manifest {
        let md = std::fs::symlink_metadata(&wm_path)
            .map_err(|e| format!("stat `{}`: {e}", wm_path.display()))?;
        if !md.is_file() {
            return Err(format!("`{}` must be a regular file", wm_path.display()));
        }
        let wm_raw = crate::read_text(&wm_path)?;
        let tally = super::wedge_manifest::tally_manifest(&reg, &wm_raw)?;
        let mut claims_ok = true;
        let mut claims_note = String::new();
        let mut claims_json_err = None::<String>;
        if enforce_kill_vv_01 {
            // §51.1: KILL-VV-01 only counts rows `green` with current live batteries (Rule 2);
            // a forged `"gate": "green"` without fresh receipts MUST NOT lift the freeze.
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
                None
            };
            let mut ctx = context(&root, base, corpus.as_deref())?;
            ctx.receipts.store = store;
            ctx.receipts.candidate_rev = match cand {
                Some(c)
                    if c.len() == 40
                        && c.bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
                {
                    Some(c)
                }
                Some(c) => return Err(format!("--candidate-rev `{c}` is not a 40-hex commit id")),
                None => receipts::candidate_rev(&root),
            };
            let v = check(&reg, &crate::journey::b3::digest(text.as_bytes()), &ctx);
            if !v.is_ok() {
                claims_ok = false;
                let _ = write!(claims_note, "{v}");
                claims_json_err = Some(v.to_json_line());
            }
        }
        let ok = claims_ok && (!enforce_kill_vv_01 || !tally.kill_vv_01.fired);
        let line = if claims_note.is_empty() {
            format!("{}\n", tally.summary_line())
        } else {
            format!("{}\n{claims_note}", tally.summary_line())
        };
        let json_out = match claims_json_err {
            None => tally.render_json(),
            Some(err_json) => {
                let base = tally.render_json();
                let trimmed = base.strip_suffix('}').unwrap_or(&base);
                format!("{trimmed},\"claims_ok\":false,\"claims_check\":{err_json}}}")
            }
        };
        return Ok(crate::emit(ok, &line, &json_out, jm, out, err));
    }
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
    let mut ctx = context(&root, base, corpus.as_deref())?;
    ctx.receipts.store = store;
    ctx.receipts.candidate_rev = match cand {
        Some(c)
            if c.len() == 40
                && c.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            Some(c)
        }
        Some(c) => return Err(format!("--candidate-rev `{c}` is not a 40-hex commit id")),
        None => receipts::candidate_rev(&root),
    };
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
