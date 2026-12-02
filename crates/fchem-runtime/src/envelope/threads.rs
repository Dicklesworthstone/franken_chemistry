//! The thread layer of §46.3 (row 3; BD-030.04): grants ≤ 8 cores, `RAYON_NUM_THREADS` bounded by the grant.
//!
//! - [`ensure_thread_env`] is for a standalone binary's `main()`, before any thread starts: when the variable is
//!   unset or above the grant it re-executes the binary once, in place, with the variable set, through the safe
//!   `std::os::unix::process::CommandExt::exec`, so no second process or PID exists. A marker variable carries the
//!   exec count across the exec, so a second exec is never attempted.
//! - [`verify_thread_env`] is what `enter` calls: it only verifies and refuses; it never re-executes, so a
//!   `cargo test` harness never replaces itself.
//! - [`apply_thread_env`] sets the variable on every child spawn through `Command::env`.
//!
//! The process environment is never mutated: `std::env::set_var` is `unsafe` from edition 2024 and barred
//! (INV-SUB-08), and there is no `setrlimit` FFI. Not caught: non-Rayon threads a foreign crate spawns (§46.3 [U];
//! recorded as a known gap, never claimed).

use std::ffi::OsStr;
use std::process::Command;

use crate::envelope::RULE_1_1;
use crate::error::ResourceError;

/// The variable Rayon-backed dependencies read (FD-20's `fnx-algorithms`).
pub const RAYON_NUM_THREADS: &str = "RAYON_NUM_THREADS";

/// The marker carrying the exec count into the re-executed image.
pub const THREAD_ENV_EXECS: &str = "FCHEM_THREAD_ENV_EXECS";

/// What [`ensure_thread_env`] established.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadEnv {
    /// The core grant.
    pub grant: u16,
    /// The verified `RAYON_NUM_THREADS`.
    pub value: u16,
    /// In-place execs that happened to reach this state (0 or 1).
    pub execs: u32,
}

/// The core grant for `max_cores`: 1..=8 (RULE 1.1).
///
/// # Errors
/// `OverGrant(CpuEntitlement)` for 0 or above 8.
pub fn core_grant(max_cores: u16) -> Result<u16, ResourceError> {
    if max_cores == 0 || max_cores > RULE_1_1.cores {
        return Err(ResourceError::OverGrant {
            currency: crate::currency::Currency::CpuEntitlement,
            requested: u64::from(max_cores),
            available: u64::from(RULE_1_1.cores),
        });
    }
    Ok(max_cores)
}

/// Verifies a `RAYON_NUM_THREADS` value against a core grant: it must be an integer in `1..=grant` (Rayon reads 0
/// as "all cores").
///
/// # Errors
/// `ThreadEnvUnset`, or `ThreadEnvOverGrant` for a value that is not such an integer.
pub fn verify_thread_env(value: Option<&OsStr>, grant: u16) -> Result<u16, ResourceError> {
    let Some(raw) = value else {
        return Err(ResourceError::ThreadEnvUnset { grant });
    };
    let text = raw.to_string_lossy();
    match text.trim().parse::<u16>() {
        Ok(n) if n >= 1 && n <= grant => Ok(n),
        _ => Err(ResourceError::ThreadEnvOverGrant {
            value: text.into_owned(),
            grant,
        }),
    }
}

/// Sets `RAYON_NUM_THREADS` to `grant` on a child command (§46.3: every child spawn sets it).
pub fn apply_thread_env(cmd: &mut Command, grant: u16) -> &mut Command {
    cmd.env(RAYON_NUM_THREADS, grant.to_string())
}

fn execs_so_far() -> u32 {
    std::env::var(THREAD_ENV_EXECS)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// For a standalone binary's `main()`, before any thread starts: returns when `RAYON_NUM_THREADS` is within the
/// grant; otherwise re-executes this binary once, in place, with the variable set to the grant (the call does not
/// return when the exec succeeds).
///
/// # Errors
/// The grant's `OverGrant`; `ThreadEnvAfterExec` when the re-executed image still sees a bad value (no second
/// exec); `ExecFailed` when the exec itself fails or the platform has no in-place exec.
pub fn ensure_thread_env(max_cores: u16) -> Result<ThreadEnv, ResourceError> {
    let grant = core_grant(max_cores)?;
    let execs = execs_so_far();
    match verify_thread_env(std::env::var_os(RAYON_NUM_THREADS).as_deref(), grant) {
        Ok(value) => Ok(ThreadEnv {
            grant,
            value,
            execs,
        }),
        Err(_) if execs > 0 => Err(ResourceError::ThreadEnvAfterExec { execs }),
        Err(_) => reexec(grant, execs),
    }
}

#[cfg(unix)]
fn reexec(grant: u16, execs: u32) -> Result<ThreadEnv, ResourceError> {
    use std::os::unix::process::CommandExt as _;
    let exe = std::env::current_exe().map_err(|e| ResourceError::ExecFailed(e.to_string()))?;
    let mut cmd = Command::new(exe);
    cmd.args(std::env::args_os().skip(1))
        .env(THREAD_ENV_EXECS, (execs + 1).to_string());
    apply_thread_env(&mut cmd, grant);
    let err = cmd.exec();
    Err(ResourceError::ExecFailed(err.to_string()))
}

#[cfg(not(unix))]
fn reexec(_grant: u16, _execs: u32) -> Result<ThreadEnv, ResourceError> {
    Err(ResourceError::ExecFailed(
        "no in-place exec on this platform".to_owned(),
    ))
}
