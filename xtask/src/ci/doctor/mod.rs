//! `cargo xtask doctor`: unified read-only diagnostic cockpit (< 10 s, 0 cargo builds/rustdoc,
//! 0 file mutations) with a finite Cech Sheaf 1-Cocycle obstruction engine across the 8 repository
//! views (`crates`, `registries`, `formal`, `web/wasm`, `probes`, `ledger/journeys`, `fchem-claims`,
//! `.beads`), Galaxy-Brain progressive disclosure (Levels 0-3), and `claim_id -> evidence_id ->
//! policy_id -> trace_id` Artifact Graph linkage (FW-71.01; Alien Round 4 A4-1).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::check_contracts::formal_pins;
use crate::check_gates::exec_inputs;
use crate::check_journey_coverage::{self, FREEZE_DAYS};
use crate::check_stack_lock::probe_sync;
use crate::ci::infra_preflight::{
    self, PreflightInputs, PreflightLevel, PreflightReport, PreflightThresholds,
};
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::{JsonValue, format_json_string as jstr, parse_json};
use crate::loc::records::UtcDate;
use crate::ratchet::{beads_hygiene, closures, non_deletion};

/// Canonical schema version for `xtask doctor --json`.
pub const DOCTOR_SCHEMA: &str = "fchem.doctor.v1";
/// Bead identifier for §56.0 logging.
pub const BEAD: &str = "BD-001";
pub const FW_BEAD: &str = "FW-71.01";
/// Explicit 8-element Cech cover over the repository's cross-artifact views (A4-1).
pub const CECH_COVER_VIEWS: [&str; 8] = [
    "crates",
    "registries",
    "formal",
    "web/wasm",
    "probes",
    "ledger/journeys",
    "fchem-claims",
    ".beads",
];

const CLI_USE: &str = "Usage: cargo xtask doctor [--workspace-root PATH] [--json] [--galaxy-brain] \
[--eval-date YYYY-MM-DD] [--log PATH] [-h|--help]\n";

/// One localized Cech 1-cocycle obstruction witness `rho_ij(s_i) != rho_ji(s_j)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CocycleObstruction {
    obstruction_id: String,
    cover_edge: String,
    left_view: String,
    right_view: String,
    left_digest: String,
    right_digest: String,
    detail: String,
    minimal_descent_fix: String,
}

impl CocycleObstruction {
    #[must_use]
    pub fn obstruction_id(&self) -> &str {
        &self.obstruction_id
    }
    #[must_use]
    pub fn cover_edge(&self) -> &str {
        &self.cover_edge
    }
    #[must_use]
    pub fn left_view(&self) -> &str {
        &self.left_view
    }
    #[must_use]
    pub fn right_view(&self) -> &str {
        &self.right_view
    }
    #[must_use]
    pub fn left_digest(&self) -> &str {
        &self.left_digest
    }
    #[must_use]
    pub fn right_digest(&self) -> &str {
        &self.right_digest
    }
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
    #[must_use]
    pub fn minimal_descent_fix(&self) -> &str {
        &self.minimal_descent_fix
    }
}

/// Priority-ordered remediation action surfaced in `top_unblock_actions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnblockAction {
    priority: u8,
    check_id: String,
    reason: String,
    command: String,
}

impl UnblockAction {
    #[must_use]
    pub const fn priority(&self) -> u8 {
        self.priority
    }
    #[must_use]
    pub fn check_id(&self) -> &str {
        &self.check_id
    }
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }
}

/// Configuration options for [`run_doctor`].
#[derive(Debug, Clone)]
pub struct DoctorOptions {
    workspace_root: PathBuf,
    eval_date: UtcDate,
    now_epoch_s: i64,
    infra_override: Option<PreflightInputs>,
    thresholds: PreflightThresholds,
}

impl DoctorOptions {
    /// Live defaults anchored at `workspace_root` using current UTC date.
    #[must_use]
    pub fn live(workspace_root: PathBuf) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let eval_date = epoch_to_utc_date(now);
        Self {
            workspace_root,
            eval_date,
            now_epoch_s: now,
            infra_override: None,
            thresholds: PreflightThresholds::default(),
        }
    }

    #[must_use]
    pub fn with_eval_date(mut self, date: UtcDate, now_epoch_s: i64) -> Self {
        self.eval_date = date;
        self.now_epoch_s = now_epoch_s;
        self
    }

    #[must_use]
    pub fn with_infra_override(mut self, input: PreflightInputs) -> Self {
        self.infra_override = Some(input);
        self
    }
}

/// Complete read-only diagnostic snapshot (`fchem.doctor.v1`).
#[derive(Debug, Clone)]
pub struct DoctorReport {
    ok: bool,
    wall_ms: u64,
    infra: PreflightReport,
    tier_a_gates: BTreeMap<String, String>,
    gate_exec_count: usize,
    gate_exec_digest: String,
    tracker_dangling: usize,
    tracker_closed_open_blocker: usize,
    tracker_stale_in_progress: usize,
    tracker_wetlab_ready: usize,
    formal_pins_ok: bool,
    wasm_sync_ok: bool,
    obstructions: Vec<CocycleObstruction>,
    top_unblock_actions: Vec<UnblockAction>,
}

impl DoctorReport {
    #[must_use]
    pub const fn is_ok(&self) -> bool {
        self.ok
    }
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        if self.ok { 0 } else { 1 }
    }
    #[must_use]
    pub const fn wall_ms(&self) -> u64 {
        self.wall_ms
    }
    #[must_use]
    pub fn obstructions(&self) -> &[CocycleObstruction] {
        &self.obstructions
    }
    #[must_use]
    pub fn top_unblock_actions(&self) -> &[UnblockAction] {
        &self.top_unblock_actions
    }
    #[must_use]
    pub fn tier_a_gates(&self) -> &BTreeMap<String, String> {
        &self.tier_a_gates
    }

    /// Render human-readable diagnostic summary (or Galaxy-Brain Levels 0-2 if `galaxy_brain`).
    #[must_use]
    pub fn to_text(&self, galaxy_brain: bool) -> String {
        let light = if self.ok { "[GREEN]" } else { "[RED]" };
        let mut out = format!(
            "{light} xtask doctor ({DOCTOR_SCHEMA}): {} in {} ms | H^1 obstructions={} | actions={}\n",
            if self.ok { "PASS" } else { "FAIL" },
            self.wall_ms,
            self.obstructions.len(),
            self.top_unblock_actions.len()
        );
        if galaxy_brain {
            let _ = writeln!(
                out,
                "Level 0: {light} {} (read-only, {} Cech views, H^1={})",
                if self.ok { "coherent" } else { "obstructed" },
                CECH_COVER_VIEWS.len(),
                if self.obstructions.is_empty() { "0" } else { "nonzero" }
            );
            let _ = writeln!(
                out,
                "Level 1: Checked infra, Tier-A registries, CGR-08 closures, 14d journey freshness, formal pins, WASM sync, and beads hygiene without writing any file."
            );
            let _ = writeln!(
                out,
                "Level 2: H^1(U, F) = {{ (U_i, U_j) : rho_ij(s_i) != rho_ji(s_j) }} -> {} witness(es)",
                self.obstructions.len()
            );
        }
        for (k, v) in &self.tier_a_gates {
            let _ = writeln!(out, "  gate {k:<24} {v}");
        }
        for ob in &self.obstructions {
            let _ = writeln!(
                out,
                "  obstruction [{}] {} : {} -> {}",
                ob.obstruction_id, ob.cover_edge, ob.detail, ob.minimal_descent_fix
            );
        }
        for act in &self.top_unblock_actions {
            let _ = writeln!(
                out,
                "  action P{} [{}]: {} => {}",
                act.priority, act.check_id, act.reason, act.command
            );
        }
        out
    }

    /// Render machine-parseable `fchem.doctor.v1` JSON (with `galaxy_brain` and `artifact_graph`).
    #[must_use]
    pub fn to_json(&self) -> String {
        let gates: Vec<String> = self
            .tier_a_gates
            .iter()
            .map(|(k, v)| format!("{}:{}", jstr(k), jstr(v)))
            .collect();
        let obs: Vec<String> = self
            .obstructions
            .iter()
            .map(|o| {
                format!(
                    "{{\"obstruction_id\":{},\"cover_edge\":{},\"left_view\":{},\"right_view\":{},\"left_digest\":{},\"right_digest\":{},\"detail\":{},\"minimal_descent_fix\":{}}}",
                    jstr(&o.obstruction_id),
                    jstr(&o.cover_edge),
                    jstr(&o.left_view),
                    jstr(&o.right_view),
                    jstr(&o.left_digest),
                    jstr(&o.right_digest),
                    jstr(&o.detail),
                    jstr(&o.minimal_descent_fix)
                )
            })
            .collect();
        let acts: Vec<String> = self
            .top_unblock_actions
            .iter()
            .map(|a| {
                format!(
                    "{{\"priority\":{},\"check_id\":{},\"reason\":{},\"command\":{}}}",
                    a.priority,
                    jstr(&a.check_id),
                    jstr(&a.reason),
                    jstr(&a.command)
                )
            })
            .collect();
        let views: Vec<String> = CECH_COVER_VIEWS.iter().map(|v| jstr(v)).collect();
        let light = if self.ok { "green" } else { "red" };
        let trace_id = digest(
            format!(
                "{}|{}|{}|{}",
                self.ok,
                self.gate_exec_digest,
                self.obstructions.len(),
                self.top_unblock_actions.len()
            )
            .as_bytes(),
        );
        let claim_id = "fchem:doctor:repo-coherence";
        let evidence_id = if self.gate_exec_digest.is_empty() {
            trace_id.clone()
        } else {
            self.gate_exec_digest.clone()
        };
        let policy_id = "fchem:policy:doctor-read-only-v1";
        let galaxy_brain = format!(
            "{{\"schema\":\"fchem.galaxy-brain.v1\",\"display_only\":true,\"level_0_traffic_light\":{},\"level_1_plain_english\":{},\"level_2_equations_and_witnesses\":{},\"level_3_raw_ledger\":{{\"obstruction_count\":{},\"gate_exec_count\":{},\"trace_id\":{}}},\"artifact_links\":{{\"claim_id\":{},\"evidence_id\":{},\"policy_id\":{},\"trace_id\":{}}}}}",
            jstr(light),
            jstr(&format!(
                "Read-only cockpit across 8 views: {} obstruction(s), {} action(s).",
                self.obstructions.len(),
                self.top_unblock_actions.len()
            )),
            jstr(&format!(
                "H^1(U, F) == 0 iff rho_ij(s_i) == rho_ji(s_j) on all cover edges; observed {} obstruction(s).",
                self.obstructions.len()
            )),
            self.obstructions.len(),
            self.gate_exec_count,
            jstr(&trace_id),
            jstr(claim_id),
            jstr(&evidence_id),
            jstr(policy_id),
            jstr(&trace_id),
        );
        let artifact_graph = format!(
            "{{\"schema\":\"fchem.artifact-graph.v1\",\"nodes\":[{{\"claim_id\":{},\"evidence_id\":{},\"policy_id\":{},\"trace_id\":{},\"parent_digests\":[]}}]}}",
            jstr(claim_id),
            jstr(&evidence_id),
            jstr(policy_id),
            jstr(&trace_id),
        );
        format!(
            "{{\"schema\":{},\"ok\":{},\"read_only\":true,\"wall_ms\":{},\"infra\":{},\"tier_a_gates\":{{{}}},\"gate_staleness\":{{\"schema\":\"fchem-exec-input-v1\",\"gates\":{},\"digest\":{}}},\"tracker_hygiene\":{{\"dangling_deps\":{},\"closed_with_open_blocker\":{},\"stale_in_progress\":{},\"wetlab_ready\":{}}},\"artifact_sync\":{{\"formal_pins_ok\":{},\"wasm_sync_ok\":{}}},\"cech_cover\":{{\"views\":[{}],\"h1_zero\":{},\"obstructions\":[{}]}},\"top_unblock_actions\":[{}],\"galaxy_brain\":{},\"artifact_graph\":{}}}",
            jstr(DOCTOR_SCHEMA),
            self.ok,
            self.wall_ms,
            self.infra.to_json(),
            gates.join(","),
            self.gate_exec_count,
            jstr(&self.gate_exec_digest),
            self.tracker_dangling,
            self.tracker_closed_open_blocker,
            self.tracker_stale_in_progress,
            self.tracker_wetlab_ready,
            self.formal_pins_ok,
            self.wasm_sync_ok,
            views.join(","),
            self.obstructions.is_empty(),
            obs.join(","),
            acts.join(","),
            galaxy_brain,
            artifact_graph,
        )
    }
}

fn epoch_to_utc_date(secs: i64) -> UtcDate {
    let days = secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)) as i32;
    UtcDate {
        year,
        month: m as u8,
        day: d as u8,
    }
}

fn walk_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk_files(root, &p, out);
        } else if p.is_file() {
            let rel = p
                .strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push(rel);
        }
    }
}

fn check_registries_cover(
    root: &Path,
    obstructions: &mut Vec<CocycleObstruction>,
    actions: &mut Vec<UnblockAction>,
) -> String {
    let inv_path = root.join(non_deletion::INVENTORY);
    if !inv_path.is_file() {
        return "SKIP".to_owned();
    }
    let Ok(inv_text) = std::fs::read_to_string(&inv_path) else {
        return "FAIL".to_owned();
    };
    let inv = match non_deletion::parse_inventory(&inv_text) {
        Ok(i) => i,
        Err(e) => {
            obstructions.push(CocycleObstruction {
                obstruction_id: "H1-REG-PARSE".to_owned(),
                cover_edge: "registries/non_deletion.toml <-> registries/".to_owned(),
                left_view: "registries/non_deletion.toml".to_owned(),
                right_view: "registries/".to_owned(),
                left_digest: digest(inv_text.as_bytes()),
                right_digest: "invalid".to_owned(),
                detail: e.clone(),
                minimal_descent_fix: "Fix registries/non_deletion.toml syntax and run cargo xtask check-non-deletion".to_owned(),
            });
            actions.push(UnblockAction {
                priority: 2,
                check_id: "check-non-deletion".to_owned(),
                reason: format!("registries/non_deletion.toml failed to parse: {e}"),
                command: "Fix registries/non_deletion.toml && cargo xtask check-non-deletion".to_owned(),
            });
            return "FAIL".to_owned();
        }
    };
    let mut reg_files = Vec::new();
    walk_files(root, &root.join("registries"), &mut reg_files);
    let mut uncovered = Vec::new();
    for rel in reg_files {
        if rel == non_deletion::INVENTORY {
            continue;
        }
        let covered = inv.keys().any(|pat| non_deletion::covers(pat, &rel));
        if !covered {
            uncovered.push(rel);
        }
    }
    if uncovered.is_empty() {
        "PASS".to_owned()
    } else {
        for rel in &uncovered {
            let file_b3 = std::fs::read(root.join(rel))
                .map(|b| digest(&b))
                .unwrap_or_else(|_| "unreadable".to_owned());
            obstructions.push(CocycleObstruction {
                obstruction_id: format!("H1-REG-{}", uncovered.len()),
                cover_edge: "registries/non_deletion.toml <-> registries/".to_owned(),
                left_view: "registries/non_deletion.toml".to_owned(),
                right_view: rel.clone(),
                left_digest: "uncovered".to_owned(),
                right_digest: file_b3,
                detail: format!("uncovered registry file `{rel}`"),
                minimal_descent_fix: format!(
                    "Register `{rel}` in registries/non_deletion.toml and run cargo xtask check-non-deletion"
                ),
            });
        }
        actions.push(UnblockAction {
            priority: 2,
            check_id: "check-non-deletion".to_owned(),
            reason: format!("{} uncovered file(s) under registries/: {}", uncovered.len(), uncovered.join(", ")),
            command: "Register uncovered files in registries/non_deletion.toml && cargo xtask check-non-deletion".to_owned(),
        });
        "FAIL".to_owned()
    }
}

const WASM_MANIFEST: &str = "web/src/wasm-manifest.json";

/// The source closure of the website's engine, as `web/wasm/build.rs` computes it, and its file count. The crate and
/// example lists are read from that build script, so the two cannot drift.
///
/// # Errors
/// An unreadable build script or source file.
pub fn wasm_closure(root: &Path) -> Result<(String, u64), String> {
    const BUILD: &str = "web/wasm/build.rs";
    let read = |rel: &str| std::fs::read(root.join(rel)).map_err(|e| format!("read `{rel}`: {e}"));
    let build = String::from_utf8(read(BUILD)?).map_err(|e| format!("`{BUILD}`: {e}"))?;
    let list = |name: &str| -> Result<Vec<String>, String> {
        build
            .split_once(&format!("const {name}:"))
            .and_then(|(_, rest)| rest.split_once("];"))
            .map(|(body, _)| body.split('"').skip(1).step_by(2).map(str::to_owned).collect::<Vec<_>>())
            .filter(|names| !names.is_empty())
            .ok_or_else(|| format!("`{BUILD}` has no `{name}` list"))
    };
    let mut files: BTreeSet<String> = ["web/wasm/Cargo.toml", "web/wasm/Cargo.lock", BUILD]
        .into_iter()
        .map(str::to_owned)
        .chain(list("INCLUDED_EXAMPLES")?)
        .collect();
    let mut sources = vec!["web/wasm/src".to_owned()];
    for krate in list("CONSUMED_CRATES")? {
        files.insert(format!("crates/{krate}/Cargo.toml"));
        sources.push(format!("crates/{krate}/src"));
        let mut data = Vec::new();
        walk_files(root, &root.join(format!("crates/{krate}/data")), &mut data);
        files.extend(data);
    }
    for dir in sources {
        let mut found = Vec::new();
        walk_files(root, &root.join(dir), &mut found);
        files.extend(found.into_iter().filter(|f| f.ends_with(".rs")));
    }
    files.retain(|f| root.join(f).is_file());
    let mut acc = b"org.franken-chemistry.web.wasm-closure.v1\n".to_vec();
    for rel in &files {
        acc.extend_from_slice(rel.as_bytes());
        acc.push(0);
        acc.extend_from_slice(digest(&read(rel)?).trim_start_matches("b3:").as_bytes());
        acc.push(b'\n');
    }
    Ok((digest(&acc), files.len() as u64))
}

/// The recorded closure and file count in `web/src/wasm-manifest.json`.
fn recorded_closure(raw: &str) -> Result<(String, u64), String> {
    let v = parse_json(raw).map_err(|e| format!("not valid JSON: {e}"))?;
    let obj = v.as_object().ok_or("not an object")?;
    if obj.get("schema").and_then(JsonValue::as_str) != Some("fchem.wasm-manifest.v1") {
        return Err("schema is not `fchem.wasm-manifest.v1`".to_owned());
    }
    let closure = obj.get("closure_b3").and_then(JsonValue::as_str).ok_or("no `closure_b3`")?;
    let count = obj.get("file_count").and_then(JsonValue::as_u64).ok_or("no `file_count`")?;
    Ok((closure.to_owned(), count))
}

/// Whether the recorded website engine was built from the sources in this tree.
fn check_wasm_sync(
    root: &Path,
    obstructions: &mut Vec<CocycleObstruction>,
    actions: &mut Vec<UnblockAction>,
) -> String {
    if !root.join(WASM_MANIFEST).is_file() {
        return "SKIP".to_owned();
    }
    let recorded = std::fs::read_to_string(root.join(WASM_MANIFEST))
        .map_err(|e| e.to_string())
        .and_then(|raw| recorded_closure(&raw))
        .map_err(|e| format!("`{WASM_MANIFEST}`: {e}"));
    let live = wasm_closure(root);
    let (left, right, detail) = match (recorded, live) {
        (Ok(a), Ok(b)) if a == b => return "PASS".to_owned(),
        (Ok((a, n)), Ok((b, m))) => {
            let d = format!("the website engine was built from other sources ({n} files recorded, {m} now)");
            (a, b, d)
        }
        (Err(e), _) | (_, Err(e)) => ("unreadable".to_owned(), "unreadable".to_owned(), e),
    };
    let fix = "cd web && bun run wasm, then review the claims and the new engine digest in web/src/claim-review.json";
    obstructions.push(CocycleObstruction {
        obstruction_id: "H1-WASM-DRIFT".to_owned(),
        cover_edge: "web/wasm <-> crates".to_owned(),
        left_view: WASM_MANIFEST.to_owned(),
        right_view: "web/wasm + crates".to_owned(),
        left_digest: left,
        right_digest: right,
        detail: detail.clone(),
        minimal_descent_fix: fix.to_owned(),
    });
    actions.push(UnblockAction {
        priority: 3,
        check_id: "wasm-manifest-sync".to_owned(),
        reason: detail,
        command: fix.to_owned(),
    });
    "FAIL".to_owned()
}

/// Days since each crate was last genuinely exercised by a journey receipt. Crates that no receipt exercises are
/// judged only by `check-journey-coverage`, which also knows their creation dates and exemptions.
fn check_journeys_freshness(
    root: &Path,
    eval_date: UtcDate,
    obstructions: &mut Vec<CocycleObstruction>,
    actions: &mut Vec<UnblockAction>,
) -> String {
    let dir = root.join(check_journey_coverage::RECEIPTS_DIR);
    if !dir.is_dir() {
        return "SKIP".to_owned();
    }
    let mut receipts = Vec::new();
    let loaded = check_journey_coverage::find_receipts(&dir, root, &mut receipts);
    let mut latest: BTreeMap<&str, (UtcDate, &str)> = BTreeMap::new();
    for r in &receipts {
        for krate in &r.genuinely_exercised {
            let seen = latest.entry(krate).or_insert((r.recorded_on, &r.path));
            if r.recorded_on > seen.0 {
                *seen = (r.recorded_on, &r.path);
            }
        }
    }
    let stale: Vec<(&str, i64, &str)> = latest
        .iter()
        .map(|(krate, (day, path))| (*krate, day.days_until(eval_date), *path))
        .filter(|(_, age, _)| *age >= FREEZE_DAYS)
        .collect();
    let reason = match loaded {
        Err(e) => e,
        Ok(()) if latest.is_empty() => "no journey receipt exercises any crate".to_owned(),
        Ok(()) if stale.is_empty() => return "PASS".to_owned(),
        Ok(()) => format!("{} crate(s) last exercised >= {FREEZE_DAYS} days ago", stale.len()),
    };
    let fix = "cargo xtask journey run --all --out-root .";
    let witness = |right_view: String, left_view: String, left_digest: String, detail: String| CocycleObstruction {
        obstruction_id: "H1-JOURNEY-STALE".to_owned(),
        cover_edge: "ledger/journeys <-> crates".to_owned(),
        left_view,
        right_view,
        left_digest,
        right_digest: format!("limit:<{FREEZE_DAYS}d"),
        detail,
        minimal_descent_fix: format!("Refresh the journey receipts: {fix}"),
    };
    if stale.is_empty() {
        let view = check_journey_coverage::RECEIPTS_DIR.to_owned();
        obstructions.push(witness("crates".to_owned(), view, "unreadable".to_owned(), reason.clone()));
    }
    for (krate, age, path) in stale {
        let detail = format!("`{krate}` was last exercised {age} days ago (freeze at {FREEZE_DAYS})");
        obstructions.push(witness(format!("crates/{krate}"), path.to_owned(), format!("age:{age}d"), detail));
    }
    actions.push(UnblockAction {
        priority: 2,
        check_id: "check-journey-coverage".to_owned(),
        reason,
        command: fix.to_owned(),
    });
    "FAIL".to_owned()
}

fn check_closures_quick(
    root: &Path,
    obstructions: &mut Vec<CocycleObstruction>,
    actions: &mut Vec<UnblockAction>,
) -> String {
    let p = root.join(".beads/issues.jsonl");
    if !p.is_file() {
        return "SKIP".to_owned();
    }
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return "FAIL".to_owned();
    };
    let Ok(issues) = closures::parse_issues(&raw) else {
        return "FAIL".to_owned();
    };
    let mut bad = Vec::new();
    let mut seen_reasons: BTreeSet<String> = BTreeSet::new();
    for iss in &issues {
        if iss.status != "closed" {
            continue;
        }
        let reason = iss.close_reason.as_deref().unwrap_or("").trim();
        let evidence = closures::cited_evidence(reason);
        let norm = reason.to_ascii_lowercase();
        if reason.is_empty() || evidence.is_empty() || !seen_reasons.insert(norm) {
            bad.push(iss.id.clone());
        }
    }
    if bad.is_empty() {
        "PASS".to_owned()
    } else {
        obstructions.push(CocycleObstruction {
            obstruction_id: "H1-CGR08-CLOSURE".to_owned(),
            cover_edge: ".beads <-> fchem-claims/CGR-08".to_owned(),
            left_view: ".beads/issues.jsonl".to_owned(),
            right_view: "fchem-claims".to_owned(),
            left_digest: format!("violations:{}", bad.len()),
            right_digest: "violations:0".to_owned(),
            detail: format!("{} closed bead(s) lack unique CGR-08 evidence: {}", bad.len(), bad.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
            minimal_descent_fix: "Repair generic/shared close reasons and verify with cargo xtask check-closures".to_owned(),
        });
        actions.push(UnblockAction {
            priority: 2,
            check_id: "check-closures".to_owned(),
            reason: format!("{} closed bead(s) failed CGR-08 evidence check", bad.len()),
            command: "cargo xtask check-closures".to_owned(),
        });
        "FAIL".to_owned()
    }
}

/// Run the unified read-only diagnostic cockpit against `opts.workspace_root`.
#[must_use]
pub fn run_doctor(opts: &DoctorOptions) -> DoctorReport {
    let t0 = Instant::now();
    let root = &opts.workspace_root;
    let mut obstructions = Vec::new();
    let mut actions = Vec::new();
    let mut tier_a_gates = BTreeMap::new();

    // 1. Infrastructure preflight (disk GiB vs 20 GiB sbh floor, $BUILD_SSD, rch workers).
    let infra = match &opts.infra_override {
        Some(inp) => infra_preflight::evaluate_preflight(inp.clone(), opts.thresholds),
        None => {
            let ssd = std::env::var_os("BUILD_SSD")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from);
            infra_preflight::run_live_preflight(
                root,
                ssd.as_deref(),
                Some(Path::new("sbh")),
                Some(Path::new("rch")),
                opts.thresholds,
            )
        }
    };
    let infra_ok = infra.level() != PreflightLevel::Fail;
    tier_a_gates.insert(
        "check-infra-preflight".to_owned(),
        infra.level().as_str().to_ascii_uppercase(),
    );
    if !infra_ok {
        actions.push(UnblockAction {
            priority: 1,
            check_id: "check-infra-preflight".to_owned(),
            reason: "Disk headroom or RCH worker pool below safe floor".to_owned(),
            command: "sbh status && rch status && cargo xtask check-infra-preflight".to_owned(),
        });
    }

    // 2. Registries non-deletion cover (`registries/non_deletion.toml <-> registries/`).
    let nd = check_registries_cover(root, &mut obstructions, &mut actions);
    tier_a_gates.insert("check-non-deletion".to_owned(), nd);

    // 3. CGR-08 closures (`.beads <-> fchem-claims/CGR-08`).
    let cl = check_closures_quick(root, &mut obstructions, &mut actions);
    tier_a_gates.insert("check-closures".to_owned(), cl);

    // 4. 14-day journey receipt freshness (`ledger/journeys <-> crates`).
    let jc = check_journeys_freshness(root, opts.eval_date, &mut obstructions, &mut actions);
    tier_a_gates.insert("check-journey-coverage".to_owned(), jc);

    // 5. Formal Rust source pins (`formal/rust_source_pins.toml <-> crates/*`).
    let mut formal_pins_ok = true;
    let pins_path = root.join(formal_pins::PINS_PATH);
    if pins_path.is_file() {
        match formal_pins::check_workspace(root, &pins_path) {
            Ok(rep) if rep.is_ok() => {
                tier_a_gates.insert("check-formal-pins".to_owned(), "PASS".to_owned());
            }
            Ok(rep) => {
                formal_pins_ok = false;
                tier_a_gates.insert("check-formal-pins".to_owned(), "FAIL".to_owned());
                for f in rep.findings() {
                    let crate_view = f
                        .rust_path()
                        .split('/')
                        .take(2)
                        .collect::<Vec<_>>()
                        .join("/");
                    let live_b3 = std::fs::read(root.join(f.rust_path()))
                        .map(|b| digest(&b))
                        .unwrap_or_else(|_| "MISSING".to_owned());
                    obstructions.push(CocycleObstruction {
                        obstruction_id: "H1-FORMAL-PIN".to_owned(),
                        cover_edge: format!("formal/rust_source_pins.toml <-> {crate_view}"),
                        left_view: "formal/rust_source_pins.toml".to_owned(),
                        right_view: f.rust_path().to_owned(),
                        left_digest: f.rule().to_owned(),
                        right_digest: live_b3,
                        detail: f.detail().to_owned(),
                        minimal_descent_fix: "Re-audit Lean proof (./formal/check.sh) and update formal/rust_source_pins.toml".to_owned(),
                    });
                }
                actions.push(UnblockAction {
                    priority: 2,
                    check_id: "check-formal-pins".to_owned(),
                    reason: format!("{} Lean-pinned Rust file(s) drifted", rep.findings().len()),
                    command: "./formal/check.sh && cargo xtask check-formal-pins".to_owned(),
                });
            }
            Err(_) => {
                formal_pins_ok = false;
                tier_a_gates.insert("check-formal-pins".to_owned(), "FAIL".to_owned());
            }
        }
    }

    // 6. WASM manifest sync (`web/wasm <-> crates`).
    let wasm = check_wasm_sync(root, &mut obstructions, &mut actions);
    let wasm_sync_ok = wasm != "FAIL";
    tier_a_gates.insert("wasm-manifest-sync".to_owned(), wasm);

    // 7. Probe overlay sync (`probes <-> registries/probe_sync_overlay.toml`).
    let overlay_path = root.join(probe_sync::OVERLAY_REGISTRY);
    if overlay_path.is_file() {
        match probe_sync::check_workspace(root, &overlay_path, false, None) {
            Ok(rep) if rep.is_ok() => {
                tier_a_gates.insert("check-probe-sync".to_owned(), "PASS".to_owned());
            }
            Ok(rep) => {
                tier_a_gates.insert("check-probe-sync".to_owned(), "FAIL".to_owned());
                for f in rep.findings() {
                    obstructions.push(CocycleObstruction {
                        obstruction_id: "H1-PROBE-SYNC".to_owned(),
                        cover_edge: "probes <-> registries/probe_sync_overlay.toml".to_owned(),
                        left_view: "registries/probe_sync_overlay.toml".to_owned(),
                        right_view: f.subject().to_owned(),
                        left_digest: f.rule().to_owned(),
                        right_digest: "drifted".to_owned(),
                        detail: f.detail().to_owned(),
                        minimal_descent_fix: "Repair probe overlay / .rchignore and run cargo xtask check-probe-sync".to_owned(),
                    });
                }
                actions.push(UnblockAction {
                    priority: 3,
                    check_id: "check-probe-sync".to_owned(),
                    reason: "Pinned probe overlay or .rchignore drifted".to_owned(),
                    command: "cargo xtask check-probe-sync".to_owned(),
                });
            }
            Err(_) => {
                tier_a_gates.insert("check-probe-sync".to_owned(), "FAIL".to_owned());
            }
        }
    }

    // 8. Tracker hygiene (`.beads/issues.jsonl`).
    let (mut dangling, mut closed_open, mut stale_ip, mut wetlab) = (0, 0, 0, 0);
    let beads_path = root.join(beads_hygiene::BEADS_JSONL);
    let hygiene = beads_path.is_file().then(|| {
        std::fs::read_to_string(&beads_path).map_err(|e| e.to_string()).and_then(|jsonl| {
            beads_hygiene::evaluate_jsonl(&jsonl, opts.now_epoch_s, beads_hygiene::DEFAULT_STALE_HOURS)
        })
    });
    if let Some(Err(why)) = &hygiene {
        tier_a_gates.insert("check-beads-hygiene".to_owned(), "FAIL".to_owned());
        actions.push(UnblockAction {
            priority: 2,
            check_id: "check-beads-hygiene".to_owned(),
            reason: format!("{}: {why}", beads_hygiene::BEADS_JSONL),
            command: "cargo xtask check-beads-hygiene".to_owned(),
        });
    }
    if let Some(Ok(rep)) = hygiene {
        for f in rep.findings() {
            match f.rule() {
                "beads-hygiene/dangling-dep" => dangling += 1,
                "beads-hygiene/closed-with-open-blocker" => closed_open += 1,
                "beads-hygiene/stale-in-progress" => stale_ip += 1,
                "beads-hygiene/ready-external-lab" => wetlab += 1,
                _ => {}
            }
        }
        let ok_b = dangling == 0 && closed_open == 0;
        tier_a_gates.insert(
            "check-beads-hygiene".to_owned(),
            if ok_b { "PASS" } else { "FAIL" }.to_owned(),
        );
        if !ok_b {
            obstructions.push(CocycleObstruction {
                obstruction_id: "H1-BEADS-STRUCT".to_owned(),
                cover_edge: ".beads <-> .beads".to_owned(),
                left_view: ".beads/issues.jsonl".to_owned(),
                right_view: ".beads/issues.jsonl".to_owned(),
                left_digest: format!("dangling:{dangling},closed_open:{closed_open}"),
                right_digest: "0".to_owned(),
                detail: "structural bead graph violation".to_owned(),
                minimal_descent_fix: "Run cargo xtask check-beads-hygiene and repair dependency edges".to_owned(),
            });
            actions.push(UnblockAction {
                priority: 2,
                check_id: "check-beads-hygiene".to_owned(),
                reason: format!("dangling={dangling}, closed_with_open_blocker={closed_open}"),
                command: "cargo xtask check-beads-hygiene".to_owned(),
            });
        }
    }

    // 9. Gate execution-input staleness (`registries/gate_inputs.toml`).
    let (gate_exec_count, gate_exec_digest) = if root.join("registries/gate_inputs.toml").is_file()
    {
        match exec_inputs::dump_exec_inputs_json(root) {
            Ok(dumped) => {
                let n = dumped.matches("\"gate\":").count();
                (n, digest(dumped.as_bytes()))
            }
            Err(why) => {
                tier_a_gates.insert("gate-exec-inputs".to_owned(), "FAIL".to_owned());
                actions.push(UnblockAction {
                    priority: 2,
                    check_id: "gate-exec-inputs".to_owned(),
                    reason: why,
                    command: "cargo xtask check-gates --json".to_owned(),
                });
                (0, "unavailable".to_owned())
            }
        }
    } else {
        (0, String::new())
    };

    actions.sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| a.check_id.cmp(&b.check_id)));
    let tier_a_ok = tier_a_gates.values().all(|v| v != "FAIL");
    let ok = infra_ok && tier_a_ok && obstructions.is_empty();

    DoctorReport {
        ok,
        wall_ms: t0.elapsed().as_millis() as u64,
        infra,
        tier_a_gates,
        gate_exec_count,
        gate_exec_digest,
        tracker_dangling: dangling,
        tracker_closed_open_blocker: closed_open,
        tracker_stale_in_progress: stale_ip,
        tracker_wetlab_ready: wetlab,
        formal_pins_ok,
        wasm_sync_ok,
        obstructions,
        top_unblock_actions: actions,
    }
}

/// CLI entrypoint for `cargo xtask doctor`.
///
/// # Errors
/// Invalid CLI options or unreadable log path.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut root: Option<PathBuf> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut eval_date_arg: Option<UtcDate> = None;
    let mut json = false;
    let mut galaxy_brain = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--galaxy-brain" => {
                galaxy_brain = true;
                i += 1;
            }
            "--workspace-root" => root = crate::next_path(args, &mut i, "--workspace-root")?,
            "--log" => log_path = crate::next_path(args, &mut i, "--log")?,
            "--eval-date" => {
                let raw = crate::next_arg(args, &mut i, "--eval-date")?;
                eval_date_arg = Some(
                    UtcDate::parse(raw)
                        .map_err(|e| format!("invalid --eval-date `{raw}`: {e}"))?,
                );
            }
            f => return Err(format!("unknown option `{f}` for `doctor`\n\n{CLI_USE}")),
        }
    }
    let root = root.unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    });
    let mut opts = DoctorOptions::live(root);
    if let Some(d) = eval_date_arg {
        let now = opts.now_epoch_s;
        opts = opts.with_eval_date(d, now);
    }
    let started = Instant::now();
    let report = run_doctor(&opts);
    if let Some(lp) = log_path {
        let line = RunLine::check(BEAD, "FW-71.01/doctor", started)
            .input("doctor_json", digest(report.to_json().as_bytes()))
            .outcome(if report.is_ok() { "PASS" } else { "FAIL" })
            .extra("fw_bead", jstr(FW_BEAD))
            .extra("obstructions", report.obstructions().len().to_string())
            .render()?;
        if let Some(par) = lp.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par)
                .map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
        }
        std::fs::write(&lp, format!("{line}\n"))
            .map_err(|e| format!("write `{}`: {e}", lp.display()))?;
    }
    if json {
        let _ = writeln!(out, "{}", report.to_json());
    } else if report.is_ok() {
        let _ = write!(out, "{}", report.to_text(galaxy_brain));
    } else {
        let _ = write!(err, "{}", report.to_text(galaxy_brain));
    }
    Ok(report.exit_code())
}
