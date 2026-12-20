//! Read-only operational infrastructure preflight (`cargo xtask check-infra-preflight`; BD-027.33, BD-027.34).
//!
//! Checks local workspace disk free space against the 20 GiB `sbh` floor (via POSIX `df -kP` and `sbh check`),
//! optional `$BUILD_SSD` headroom, and `rch` worker health (`rch status --json`, bounded 5 s timeout). Strictly
//! read-only: never mutates or deletes any file (RULE 1).

use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use super::aggregate::{Outcome, RunEnv, run_process};
use super::lanes;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::{JsonValue, format_json_string as jstr, parse_json};
use crate::{next_arg, next_path};

pub const SCHEMA: &str = "fchem.infra-preflight.v1";
pub const BEAD: &str = "BD-027.33";
pub const DEFAULT_MIN_LOCAL_GIB: f64 = 20.0;
pub const DEFAULT_MIN_SSD_GIB: f64 = 100.0;
pub const DEFAULT_MIN_RCH_RATIO: f64 = 0.6;
const RCH_TIMEOUT: Duration = Duration::from_secs(5);

pub const CLI_USE: &str = "\
Usage: cargo xtask check-infra-preflight [OPTIONS]

Read-only operational preflight checking local disk GiB vs sbh floor, $BUILD_SSD headroom, and rch fleet health.
Never deletes or modifies any workspace file (RULE 1).

Options:
  --workspace-root PATH  repo path to probe with df -kP / sbh (default: current directory)
  --build-ssd PATH       override $BUILD_SSD path (use `none` to omit)
  --min-local-gib N      local volume free GiB floor (default: 20.0)
  --min-ssd-gib N        $BUILD_SSD free GiB floor (default: 100.0)
  --min-rch-ratio R      minimum healthy/total rch worker ratio in 0..=1 (default: 0.6)
  --strict-infra         exit 1 on warn as well as fail
  --skip-sbh             do not invoke `sbh check`
  --skip-rch             do not invoke `rch status --json`
  --sbh PATH             sbh binary (default: sbh)
  --rch PATH             rch binary (default: rch)
  --log PATH             append one §56.0 JSON-lines record to PATH
  --json                 emit canonical JSON (`fchem.infra-preflight.v1`)
  -h, --help             show this message
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreflightLevel {
    Ok,
    Warn,
    Fail,
}

impl PreflightLevel {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }

    #[must_use]
    const fn worst(self, other: Self) -> Self {
        match (self, other) {
            (Self::Fail, _) | (_, Self::Fail) => Self::Fail,
            (Self::Warn, _) | (_, Self::Warn) => Self::Warn,
            (Self::Ok, Self::Ok) => Self::Ok,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreflightThresholds {
    pub min_local_gib: f64,
    pub min_ssd_gib: f64,
    pub min_rch_ratio: f64,
}

impl Default for PreflightThresholds {
    fn default() -> Self {
        Self {
            min_local_gib: DEFAULT_MIN_LOCAL_GIB,
            min_ssd_gib: DEFAULT_MIN_SSD_GIB,
            min_rch_ratio: DEFAULT_MIN_RCH_RATIO,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VolumeReading {
    pub path: String,
    pub free_gib: Option<f64>,
    pub capacity_pct: Option<u64>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SbhReading {
    pub checked: bool,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RchReading {
    pub checked: bool,
    pub available: bool,
    pub workers_healthy: u64,
    pub workers_total: u64,
    pub posture: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreflightInputs {
    pub local: VolumeReading,
    pub build_ssd: Option<VolumeReading>,
    pub sbh: SbhReading,
    pub rch: RchReading,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightFinding {
    pub code: String,
    pub level: PreflightLevel,
    pub detail: String,
    pub remediation: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreflightReport {
    level: PreflightLevel,
    local_level: PreflightLevel,
    ssd_level: PreflightLevel,
    rch_level: PreflightLevel,
    inputs: PreflightInputs,
    thresholds: PreflightThresholds,
    findings: Vec<PreflightFinding>,
}

impl PreflightReport {
    #[must_use]
    pub const fn level(&self) -> PreflightLevel {
        self.level
    }

    #[must_use]
    pub const fn local_level(&self) -> PreflightLevel {
        self.local_level
    }

    #[must_use]
    pub const fn ssd_level(&self) -> PreflightLevel {
        self.ssd_level
    }

    #[must_use]
    pub const fn rch_level(&self) -> PreflightLevel {
        self.rch_level
    }

    #[must_use]
    pub fn findings(&self) -> &[PreflightFinding] {
        &self.findings
    }

    #[must_use]
    pub fn inputs(&self) -> &PreflightInputs {
        &self.inputs
    }

    #[must_use]
    pub const fn exit_code(&self, strict_infra: bool) -> i32 {
        match self.level {
            PreflightLevel::Ok => 0,
            PreflightLevel::Warn => if strict_infra { 1 } else { 0 },
            PreflightLevel::Fail => 1,
        }
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let opt_f = |v: Option<f64>| match v {
            Some(x) if x.is_finite() => format!("{x:.2}"),
            _ => "null".to_owned(),
        };
        let opt_u = |v: Option<u64>| v.map_or_else(|| "null".to_owned(), |n| n.to_string());
        let ssd_json = match &self.inputs.build_ssd {
            None => "null".to_owned(),
            Some(v) => format!(
                "{{\"path\":{},\"free_gib\":{},\"capacity_pct\":{},\"level\":{},\"note\":{}}}",
                jstr(&v.path),
                opt_f(v.free_gib),
                opt_u(v.capacity_pct),
                jstr(self.ssd_level.as_str()),
                jstr(&v.note),
            ),
        };
        let rch_ratio = if self.inputs.rch.workers_total == 0 {
            0.0
        } else {
            self.inputs.rch.workers_healthy as f64 / self.inputs.rch.workers_total as f64
        };
        let findings: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"code\":{},\"level\":{},\"detail\":{},\"remediation\":{}}}",
                    jstr(&f.code),
                    jstr(f.level.as_str()),
                    jstr(&f.detail),
                    jstr(&f.remediation),
                )
            })
            .collect();
        format!(
            "{{\"schema\":{},\"status\":{},\"advisory_ok\":{},\"strict_ok\":{},\"thresholds\":{{\"min_local_gib\":{:.2},\"min_ssd_gib\":{:.2},\"min_rch_ratio\":{:.3}}},\"local\":{{\"path\":{},\"free_gib\":{},\"capacity_pct\":{},\"level\":{},\"note\":{}}},\"sbh\":{{\"checked\":{},\"passed\":{},\"detail\":{}}},\"build_ssd\":{},\"rch\":{{\"checked\":{},\"available\":{},\"workers_healthy\":{},\"workers_total\":{},\"ratio\":{:.3},\"posture\":{},\"level\":{},\"note\":{}}},\"findings\":[{}]}}",
            jstr(SCHEMA),
            jstr(self.level.as_str()),
            self.level != PreflightLevel::Fail,
            self.level == PreflightLevel::Ok,
            self.thresholds.min_local_gib,
            self.thresholds.min_ssd_gib,
            self.thresholds.min_rch_ratio,
            jstr(&self.inputs.local.path),
            opt_f(self.inputs.local.free_gib),
            opt_u(self.inputs.local.capacity_pct),
            jstr(self.local_level.as_str()),
            jstr(&self.inputs.local.note),
            self.inputs.sbh.checked,
            self.inputs.sbh.passed,
            jstr(&self.inputs.sbh.detail),
            ssd_json,
            self.inputs.rch.checked,
            self.inputs.rch.available,
            self.inputs.rch.workers_healthy,
            self.inputs.rch.workers_total,
            rch_ratio,
            jstr(&self.inputs.rch.posture),
            jstr(self.rch_level.as_str()),
            jstr(&self.inputs.rch.note),
            findings.join(","),
        )
    }

    #[must_use]
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        let local_gib = self
            .inputs
            .local
            .free_gib
            .map_or_else(|| "unknown".to_owned(), |g| format!("{g:.1} GiB"));
        let ssd_summary = match &self.inputs.build_ssd {
            None => "unset".to_owned(),
            Some(v) => v.free_gib.map_or_else(
                || format!("unmounted ({})", v.path),
                |g| format!("{g:.1} GiB ({})", v.path),
            ),
        };
        let rch_summary = if !self.inputs.rch.checked {
            "skipped".to_owned()
        } else if !self.inputs.rch.available {
            format!("unavailable ({})", self.inputs.rch.note)
        } else {
            format!(
                "{}/{} healthy ({})",
                self.inputs.rch.workers_healthy,
                self.inputs.rch.workers_total,
                self.inputs.rch.posture
            )
        };
        let _ = writeln!(
            s,
            "infra-preflight [{}]: local={} (floor {:.1} GiB) | build_ssd={} (floor {:.1} GiB) | rch={}",
            self.level.as_str().to_uppercase(),
            local_gib,
            self.thresholds.min_local_gib,
            ssd_summary,
            self.thresholds.min_ssd_gib,
            rch_summary,
        );
        for f in &self.findings {
            let _ = writeln!(
                s,
                "  - [{}] {}: {} -> {}",
                f.level.as_str(),
                f.code,
                f.detail,
                f.remediation
            );
        }
        s
    }
}

/// Pure deterministic evaluator over probed or synthetic readings (tested directly by BD-027.34).
#[must_use]
pub fn evaluate_preflight(
    inputs: PreflightInputs,
    thresholds: PreflightThresholds,
) -> PreflightReport {
    let mut findings = Vec::new();
    let local_level = match inputs.local.free_gib {
        None => {
            findings.push(PreflightFinding {
                code: "infra/local-disk-unreadable".to_owned(),
                level: PreflightLevel::Fail,
                detail: format!(
                    "could not measure free GiB on `{}`: {}",
                    inputs.local.path, inputs.local.note
                ),
                remediation: "Run `df -kP .` and `sbh status` to verify local filesystem health."
                    .to_owned(),
            });
            PreflightLevel::Fail
        }
        Some(free) if free < thresholds.min_local_gib => {
            findings.push(PreflightFinding {
                code: "infra/local-disk-below-floor".to_owned(),
                level: PreflightLevel::Fail,
                detail: format!(
                    "local volume `{}` has {free:.2} GiB free (< {:.2} GiB sbh floor)",
                    inputs.local.path, thresholds.min_local_gib
                ),
                remediation: "Inspect `sbh status` and reclaim owner-approved build caches (never delete unapproved files; RULE 1).".to_owned(),
            });
            PreflightLevel::Fail
        }
        Some(_) if inputs.sbh.checked && !inputs.sbh.passed => {
            findings.push(PreflightFinding {
                code: "infra/sbh-check-failed".to_owned(),
                level: PreflightLevel::Fail,
                detail: format!("`sbh check --need 20G` failed: {}", inputs.sbh.detail),
                remediation: "Run `sbh status` and restore local headroom above 20 GiB before heavy builds.".to_owned(),
            });
            PreflightLevel::Fail
        }
        Some(_) => PreflightLevel::Ok,
    };

    let ssd_level = match &inputs.build_ssd {
        None => PreflightLevel::Ok,
        Some(v) => match v.free_gib {
            None => {
                findings.push(PreflightFinding {
                    code: "infra/build-ssd-unmounted".to_owned(),
                    level: PreflightLevel::Warn,
                    detail: format!("$BUILD_SSD `{}` is not mounted or unreadable ({})", v.path, v.note),
                    remediation: "Mount `$BUILD_SSD` or point `CARGO_TARGET_DIR` / `RCH_TARGET_BASE` at a mounted scratch volume.".to_owned(),
                });
                PreflightLevel::Warn
            }
            Some(free) if free < thresholds.min_ssd_gib => {
                findings.push(PreflightFinding {
                    code: "infra/build-ssd-low-headroom".to_owned(),
                    level: PreflightLevel::Warn,
                    detail: format!(
                        "$BUILD_SSD `{}` has {free:.2} GiB free (< {:.2} GiB safe floor)",
                        v.path, thresholds.min_ssd_gib
                    ),
                    remediation: "Inspect `$BUILD_SSD/build` target caches and obtain owner approval before reclaiming stale targets.".to_owned(),
                });
                PreflightLevel::Warn
            }
            Some(_) => PreflightLevel::Ok,
        },
    };

    let rch_level = if !inputs.rch.checked {
        PreflightLevel::Ok
    } else if !inputs.rch.available {
        findings.push(PreflightFinding {
            code: "infra/rch-unavailable".to_owned(),
            level: PreflightLevel::Warn,
            detail: format!("`rch status --json` unavailable: {}", inputs.rch.note),
            remediation: "Run `rch doctor` / `rch status` to verify the remote compilation fleet."
                .to_owned(),
        });
        PreflightLevel::Warn
    } else if inputs.rch.workers_total == 0
        || (inputs.rch.workers_healthy as f64 / inputs.rch.workers_total as f64)
            < thresholds.min_rch_ratio
    {
        let ratio = if inputs.rch.workers_total == 0 {
            0.0
        } else {
            inputs.rch.workers_healthy as f64 / inputs.rch.workers_total as f64
        };
        findings.push(PreflightFinding {
            code: "infra/rch-fleet-degraded".to_owned(),
            level: PreflightLevel::Warn,
            detail: format!(
                "rch healthy worker ratio {}/{} ({ratio:.3}) < {:.3} threshold (posture: {})",
                inputs.rch.workers_healthy,
                inputs.rch.workers_total,
                thresholds.min_rch_ratio,
                inputs.rch.posture
            ),
            remediation: "Run `rch workers probe --all` and `rch status` to refresh healthy remote workers.".to_owned(),
        });
        PreflightLevel::Warn
    } else {
        PreflightLevel::Ok
    };

    let level = local_level.worst(ssd_level).worst(rch_level);
    PreflightReport {
        level,
        local_level,
        ssd_level,
        rch_level,
        inputs,
        thresholds,
        findings,
    }
}

/// Parse POSIX `df -kP <path>` output into `(free_gib, capacity_pct)`.
#[must_use]
pub fn parse_df_kp_output(stdout: &str) -> Option<(f64, u64)> {
    let data = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .nth(1)?;
    let cols: Vec<&str> = data.split_whitespace().collect();
    if cols.len() < 5 {
        return None;
    }
    let avail_kib: u64 = cols[3].parse().ok()?;
    let pct: u64 = cols[4].trim_end_matches('%').parse().ok()?;
    let free_gib = avail_kib as f64 / (1024.0 * 1024.0);
    Some((free_gib, pct))
}

/// Parse `rch status --json` output into a [`RchReading`].
#[must_use]
pub fn parse_rch_status_json(stdout: &str) -> Option<RchReading> {
    let root = parse_json(stdout).ok()?;
    let data = root.as_object()?.get("data")?.as_object()?;
    let posture = data
        .get("posture")
        .and_then(JsonValue::as_str)
        .unwrap_or("unknown")
        .to_owned();
    let inner = data
        .get("daemon")
        .and_then(JsonValue::as_object)
        .and_then(|d| d.get("daemon"))
        .and_then(JsonValue::as_object)?;
    let healthy = inner
        .get("workers_healthy")
        .and_then(JsonValue::as_u64)?;
    let total = inner.get("workers_total").and_then(JsonValue::as_u64)?;
    Some(RchReading {
        checked: true,
        available: true,
        workers_healthy: healthy,
        workers_total: total,
        posture,
        note: "ok".to_owned(),
    })
}

/// Probe a volume's free space via std-only POSIX `df -kP <path>` (zero `unsafe`).
#[must_use]
pub fn probe_volume(path: &Path) -> VolumeReading {
    let display = path.display().to_string();
    if !path.exists() {
        return VolumeReading {
            path: display,
            free_gib: None,
            capacity_pct: None,
            note: "path does not exist".to_owned(),
        };
    }
    match Command::new("df").args(["-kP"]).arg(path).output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            match parse_df_kp_output(&text) {
                Some((free_gib, pct)) => VolumeReading {
                    path: display,
                    free_gib: Some(free_gib),
                    capacity_pct: Some(pct),
                    note: "df -kP ok".to_owned(),
                },
                None => VolumeReading {
                    path: display,
                    free_gib: None,
                    capacity_pct: None,
                    note: "could not parse df -kP output".to_owned(),
                },
            }
        }
        Ok(out) => VolumeReading {
            path: display,
            free_gib: None,
            capacity_pct: None,
            note: format!(
                "df -kP exited {:?}: {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        },
        Err(e) => VolumeReading {
            path: display,
            free_gib: None,
            capacity_pct: None,
            note: format!("spawn df: {e}"),
        },
    }
}

/// Probe `sbh check --need 20G <root>` using `lanes::preflight`.
#[must_use]
pub fn probe_sbh(sbh: &Path, root: &Path) -> SbhReading {
    let env = RunEnv {
        xtask: PathBuf::new(),
        cwd: root.to_path_buf(),
        env: Vec::new(),
    };
    let (outcome, detail) = lanes::preflight(sbh, root, &env);
    match outcome {
        Outcome::Pass => SbhReading {
            checked: true,
            passed: true,
            detail: "pass".to_owned(),
        },
        Outcome::CannotStart(why) => SbhReading {
            checked: false,
            passed: true,
            detail: format!("sbh unavailable ({why})"),
        },
        other => SbhReading {
            checked: true,
            passed: false,
            detail: format!("{} {}", other.cause(), detail.trim()).trim().to_owned(),
        },
    }
}

/// Probe `rch status --json` with a bounded 5 s timeout, degrading cleanly when absent.
#[must_use]
pub fn probe_rch(rch: &Path, root: &Path) -> RchReading {
    let env = RunEnv {
        xtask: PathBuf::new(),
        cwd: root.to_path_buf(),
        env: Vec::new(),
    };
    let args = vec!["status".to_owned(), "--json".to_owned()];
    match run_process(rch, &args, &env, RCH_TIMEOUT) {
        Ok(run) if run.timed_out => RchReading {
            checked: true,
            available: false,
            workers_healthy: 0,
            workers_total: 0,
            posture: "timeout".to_owned(),
            note: "rch status timed out after 5 s".to_owned(),
        },
        Ok(run) if run.code == Some(0) => parse_rch_status_json(&run.stdout).unwrap_or_else(|| {
            RchReading {
                checked: true,
                available: false,
                workers_healthy: 0,
                workers_total: 0,
                posture: "parse-error".to_owned(),
                note: "could not parse rch status --json".to_owned(),
            }
        }),
        Ok(run) => RchReading {
            checked: true,
            available: false,
            workers_healthy: 0,
            workers_total: 0,
            posture: "error".to_owned(),
            note: format!("rch status exited {:?}", run.code),
        },
        Err(why) => RchReading {
            checked: true,
            available: false,
            workers_healthy: 0,
            workers_total: 0,
            posture: "absent".to_owned(),
            note: why,
        },
    }
}

/// Collect live readings (read-only) and evaluate against `thresholds`.
#[must_use]
pub fn run_live_preflight(
    root: &Path,
    build_ssd: Option<&Path>,
    sbh: Option<&Path>,
    rch: Option<&Path>,
    thresholds: PreflightThresholds,
) -> PreflightReport {
    let local = probe_volume(root);
    let build_ssd = build_ssd.map(probe_volume);
    let sbh = match sbh {
        Some(bin) => probe_sbh(bin, root),
        None => SbhReading {
            checked: false,
            passed: true,
            detail: "skipped".to_owned(),
        },
    };
    let rch = match rch {
        Some(bin) => probe_rch(bin, root),
        None => RchReading {
            checked: false,
            available: false,
            workers_healthy: 0,
            workers_total: 0,
            posture: "skipped".to_owned(),
            note: "skipped".to_owned(),
        },
    };
    evaluate_preflight(
        PreflightInputs {
            local,
            build_ssd,
            sbh,
            rch,
        },
        thresholds,
    )
}

fn append_log(
    path: &Path,
    report: &PreflightReport,
    strict: bool,
    started: Instant,
) -> Result<(), String> {
    let json = report.to_json();
    let outcome = if report.exit_code(strict) == 0 {
        "PASS"
    } else {
        "FAIL"
    };
    let rendered = RunLine::check(BEAD, "check-infra-preflight", started)
        .input("preflight_report", digest(json.as_bytes()))
        .outcome(outcome)
        .render()?;
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("open {}: {e}", path.display()))?;
    writeln!(f, "{rendered}").map_err(|e| format!("write {}: {e}", path.display()))
}

/// CLI entrypoint for `cargo xtask check-infra-preflight`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let started = Instant::now();
    let mut root: Option<PathBuf> = None;
    let mut ssd_override: Option<Option<PathBuf>> = None;
    let mut thresholds = PreflightThresholds::default();
    let mut strict_infra = false;
    let mut skip_sbh = false;
    let mut skip_rch = false;
    let mut sbh = PathBuf::from("sbh");
    let mut rch = PathBuf::from("rch");
    let mut log_path: Option<PathBuf> = None;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--strict-infra" => {
                strict_infra = true;
                i += 1;
            }
            "--skip-sbh" => {
                skip_sbh = true;
                i += 1;
            }
            "--skip-rch" => {
                skip_rch = true;
                i += 1;
            }
            "--workspace-root" => root = next_path(args, &mut i, "--workspace-root")?,
            "--build-ssd" => {
                let v = next_arg(args, &mut i, "--build-ssd")?;
                ssd_override = Some(if v == "none" {
                    None
                } else {
                    Some(PathBuf::from(v))
                });
            }
            "--min-local-gib" => {
                let v = next_arg(args, &mut i, "--min-local-gib")?;
                thresholds.min_local_gib = v
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite() && *x >= 0.0)
                    .ok_or_else(|| format!("invalid --min-local-gib `{v}`"))?;
            }
            "--min-ssd-gib" => {
                let v = next_arg(args, &mut i, "--min-ssd-gib")?;
                thresholds.min_ssd_gib = v
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite() && *x >= 0.0)
                    .ok_or_else(|| format!("invalid --min-ssd-gib `{v}`"))?;
            }
            "--min-rch-ratio" => {
                let v = next_arg(args, &mut i, "--min-rch-ratio")?;
                thresholds.min_rch_ratio = v
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite() && (0.0..=1.0).contains(x))
                    .ok_or_else(|| format!("invalid --min-rch-ratio `{v}` (expected 0..=1)"))?;
            }
            "--sbh" => sbh = PathBuf::from(next_arg(args, &mut i, "--sbh")?),
            "--rch" => rch = PathBuf::from(next_arg(args, &mut i, "--rch")?),
            "--log" => log_path = next_path(args, &mut i, "--log")?,
            other => return Err(format!("unknown option `{other}` for `check-infra-preflight`\n\n{CLI_USE}")),
        }
    }

    let root = match root {
        Some(r) => r,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let build_ssd = match ssd_override {
        Some(v) => v,
        None => std::env::var_os("BUILD_SSD")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
    };
    let report = run_live_preflight(
        &root,
        build_ssd.as_deref(),
        (!skip_sbh).then_some(sbh.as_path()),
        (!skip_rch).then_some(rch.as_path()),
        thresholds,
    );
    let code = report.exit_code(strict_infra);
    if let Some(lp) = &log_path {
        append_log(lp, &report, strict_infra, started)?;
    }
    let ok = code == 0;
    Ok(crate::emit(ok, &report.to_text(), &report.to_json(), json_mode, out, err))
}
