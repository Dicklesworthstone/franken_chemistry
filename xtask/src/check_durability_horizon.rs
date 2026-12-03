//! BD-139.03 (§9.6, §29.6, §53.2 OPEN-OWN-08, §56.4): DUR4 enrollment-horizon gate (`month 36 - H`).
//!
//! Home stays `[U]` (standalone check in std-only `xtask` carrying NO durability claim) until
//! `fchem-durability` opens at M2. Refuses roster entries enrolled after `month 36 - H` with
//! `FCHEM-DUR-OUT-OF-HORIZON` and excludes them from the DUR4 denominator.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use crate::registry_toml::{TomlValue, parse_toml};

pub const BEAD: &str = "BD-139.03";
pub const REFUSAL_OUT_OF_HORIZON: &str = "FCHEM-DUR-OUT-OF-HORIZON";
pub const STUDY_END_MONTH: u32 = 36;

/// One cohort enrollment entry on test for a stated durability horizon `H`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterEntry {
    pub id: String,
    pub on_test_month: u32,
}

/// Disposition of one roster entry evaluated against `deadline = 36 - H`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryDecision {
    Accepted,
    RefusedOutOfHorizon,
}

/// Per-entry evaluation record (makes no durability or admission claim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryVerdict {
    pub id: String,
    pub on_test_month: u32,
    pub horizon_months: u32,
    pub deadline_month: u32,
    pub decision: EntryDecision,
    pub counted_in_denominator: bool,
    pub refusal: Option<&'static str>,
}

/// Complete roster evaluation result (strictly cohort eligibility arithmetic; no durability claim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HorizonVerdict {
    pub horizon_months: u32,
    pub deadline_month: u32,
    pub denominator_count: usize,
    pub refused_count: usize,
    pub entries: Vec<EntryVerdict>,
    /// Always `"none"`: BD-139.03 holds no DUR4 / admission claim.
    pub durability_claim: &'static str,
}

impl HorizonVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.refused_count == 0
    }
}

/// Evaluate `entries` against `horizon_months` (`deadline = 36 - H`).
///
/// # Errors
/// Refuses horizons exceeding 36 months (`FCHEM-DUR-OUT-OF-HORIZON`) or duplicate/empty entry IDs.
pub fn evaluate_horizon(
    horizon_months: u32,
    entries: &[RosterEntry],
) -> Result<HorizonVerdict, String> {
    if horizon_months > STUDY_END_MONTH {
        return Err(format!(
            "{REFUSAL_OUT_OF_HORIZON}: horizon H={horizon_months} exceeds 36-month program window"
        ));
    }
    let deadline_month = STUDY_END_MONTH - horizon_months;
    let mut out = Vec::with_capacity(entries.len());
    let mut denominator_count = 0usize;
    let mut refused_count = 0usize;
    let mut seen_ids = std::collections::BTreeSet::new();

    for e in entries {
        if e.id.trim().is_empty() {
            return Err("roster entry id cannot be empty".to_owned());
        }
        if !seen_ids.insert(e.id.as_str()) {
            return Err(format!("duplicate roster entry id `{}`", e.id));
        }
        let accepted = e.on_test_month <= deadline_month;
        let decision = if accepted {
            denominator_count += 1;
            EntryDecision::Accepted
        } else {
            refused_count += 1;
            EntryDecision::RefusedOutOfHorizon
        };
        out.push(EntryVerdict {
            id: e.id.clone(),
            on_test_month: e.on_test_month,
            horizon_months,
            deadline_month,
            decision,
            counted_in_denominator: accepted,
            refusal: (!accepted).then_some(REFUSAL_OUT_OF_HORIZON),
        });
    }

    Ok(HorizonVerdict {
        horizon_months,
        deadline_month,
        denominator_count,
        refused_count,
        entries: out,
        durability_claim: "none",
    })
}

/// Parse a TOML roster fixture (`horizon_months = ...` and `[[entry]]` with `id` and `on_test_month`).
///
/// # Errors
/// Malformed TOML or invalid fields.
pub fn parse_roster_toml(raw: &str) -> Result<(u32, Vec<RosterEntry>), String> {
    let root = parse_toml(raw).map_err(|e| format!("roster TOML malformed: {e}"))?;
    let h_raw = root
        .get("horizon_months")
        .and_then(TomlValue::as_i64)
        .ok_or("roster missing integer `horizon_months`")?;
    let horizon = u32::try_from(h_raw).map_err(|_| format!("invalid horizon `{h_raw}`"))?;
    let arr = root
        .get("entry")
        .and_then(TomlValue::as_array)
        .ok_or("roster missing `[[entry]]` array")?;
    let mut entries = Vec::with_capacity(arr.len());
    for (idx, v) in arr.iter().enumerate() {
        let t = v
            .as_table()
            .ok_or_else(|| format!("entry[{idx}] must be a table"))?;
        let id = t
            .get("id")
            .and_then(TomlValue::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("entry[{idx}] missing non-empty `id`"))?
            .to_owned();
        let m_raw = t
            .get("on_test_month")
            .and_then(TomlValue::as_i64)
            .ok_or_else(|| format!("entry[{idx}] missing integer `on_test_month`"))?;
        let on_test_month =
            u32::try_from(m_raw).map_err(|_| format!("entry `{id}` invalid month `{m_raw}`"))?;
        entries.push(RosterEntry { id, on_test_month });
    }
    Ok((horizon, entries))
}

/// Render one validated §56.0 JSON-lines object per roster entry (`journey = null`, `bead = "BD-139.03"`).
///
/// # Errors
/// Schema validation error on rendered line.
pub fn render_log_lines(
    fixture_name: &str,
    input_digest: &str,
    verdict: &HorizonVerdict,
) -> Result<Vec<String>, String> {
    let mut lines = Vec::with_capacity(verdict.entries.len());
    for entry in &verdict.entries {
        let started = Instant::now();
        let outcome = if entry.counted_in_denominator {
            "PASS"
        } else {
            "FAIL"
        };
        let detail = format!(
            "{{\"entry\":{},\"on_test_month\":{},\"horizon_months\":{},\"deadline_month\":{},\"counted_in_denominator\":{},\"durability_claim\":\"none\"}}",
            jstr(&entry.id),
            entry.on_test_month,
            entry.horizon_months,
            entry.deadline_month,
            entry.counted_in_denominator
        );
        lines.push(
            RunLine::check(
                BEAD,
                format!("dur4-horizon/{fixture_name}/{}", entry.id),
                started,
            )
            .input(fixture_name, input_digest.to_owned())
            .outcome(outcome)
            .refusal(entry.refusal)
            .extra("detail", detail)
            .render()?,
        );
    }
    Ok(lines)
}

#[must_use]
pub fn render(v: &HorizonVerdict) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{} check-durability-horizon: H={}, deadline=month {}, denominator={}/{}, refused={}, durability_claim={}",
        if v.is_ok() { "PASS" } else { "FAIL" },
        v.horizon_months,
        v.deadline_month,
        v.denominator_count,
        v.entries.len(),
        v.refused_count,
        v.durability_claim
    );
    for e in &v.entries {
        let status = if e.counted_in_denominator {
            "ACCEPTED"
        } else {
            REFUSAL_OUT_OF_HORIZON
        };
        let _ = writeln!(
            s,
            "  entry `{}` on_test=month {} (H={}, deadline=month {}): {} [in_denominator={}]",
            e.id,
            e.on_test_month,
            e.horizon_months,
            e.deadline_month,
            status,
            e.counted_in_denominator
        );
    }
    s
}

const CLI_USE: &str = "Usage: cargo xtask check-durability-horizon --roster PATH [--stage NAME] [--log PATH] [--json] [-h|--help]\n";

/// `cargo xtask check-durability-horizon`.
///
/// # Errors
/// Usage, parse, or I/O error.
pub fn run_cli(
    args: &[String],
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> Result<i32, String> {
    let mut roster_path: Option<PathBuf> = None;
    let mut stage_name = "cli-roster".to_owned();
    let mut log_path: Option<PathBuf> = None;
    let mut jm = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--roster" => roster_path = crate::next_path(args, &mut i, "--roster")?,
            "--stage" => stage_name = crate::next_arg(args, &mut i, "--stage")?.to_owned(),
            "--log" => log_path = crate::next_path(args, &mut i, "--log")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-durability-horizon`\n\n{CLI_USE}"
                ));
            }
        }
    }
    let Some(path) = roster_path else {
        return Err(format!("missing required `--roster PATH`\n\n{CLI_USE}"));
    };
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
    let (h, entries) = parse_roster_toml(&raw)?;
    let v = evaluate_horizon(h, &entries)?;
    if let Some(lp) = &log_path {
        let lines = render_log_lines(&stage_name, &digest(raw.as_bytes()), &v)?;
        crate::check_substrate::write_lines(lp, &lines)?;
    }
    let ok = v.is_ok();
    let json = format!(
        "{{\"check\":\"check-durability-horizon\",\"ok\":{ok},\"horizon_months\":{},\"deadline_month\":{},\"denominator\":{},\"refused\":{},\"durability_claim\":\"none\"}}",
        v.horizon_months, v.deadline_month, v.denominator_count, v.refused_count
    );
    Ok(crate::emit(ok, &render(&v), &json, jm, out, err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_boundary_and_h36_cases() {
        // Boundary: H = 12 => deadline = month 24; month 24 passes, month 25 refuses.
        let v = evaluate_horizon(
            12,
            &[
                RosterEntry {
                    id: "unit-on-deadline".into(),
                    on_test_month: 24,
                },
                RosterEntry {
                    id: "unit-one-month-late".into(),
                    on_test_month: 25,
                },
            ],
        )
        .unwrap();
        assert_eq!(
            v.deadline_month, 24,
            "unexpected deadline for H=12 verdict={v:?}"
        );
        assert_eq!(
            v.denominator_count, 1,
            "refused unit entered denominator: {v:?}"
        );
        assert_eq!(v.refused_count, 1, "late unit not refused: {v:?}");
        assert_eq!(v.entries[0].decision, EntryDecision::Accepted);
        assert_eq!(v.entries[0].refusal, None);
        assert_eq!(v.entries[1].decision, EntryDecision::RefusedOutOfHorizon);
        assert_eq!(v.entries[1].refusal, Some(REFUSAL_OUT_OF_HORIZON));
        assert_eq!(v.durability_claim, "none");

        // H = 36 => only on_test_month == 0 is accepted.
        let h36 = evaluate_horizon(
            36,
            &[
                RosterEntry {
                    id: "m0".into(),
                    on_test_month: 0,
                },
                RosterEntry {
                    id: "m1".into(),
                    on_test_month: 1,
                },
            ],
        )
        .unwrap();
        assert_eq!(h36.deadline_month, 0);
        assert_eq!(h36.denominator_count, 1, "H=36 verdict={h36:?}");
        assert_eq!(h36.entries[0].decision, EntryDecision::Accepted);
        assert_eq!(h36.entries[1].refusal, Some(REFUSAL_OUT_OF_HORIZON));
    }

    #[test]
    fn prop_refused_excluded_and_earlier_never_refuses() {
        for h in 0..=36 {
            let mut entries = Vec::new();
            for m in 0..=40 {
                entries.push(RosterEntry {
                    id: format!("u-{h}-{m}"),
                    on_test_month: m,
                });
            }
            let v = evaluate_horizon(h, &entries).unwrap();
            let accepted_count = v
                .entries
                .iter()
                .filter(|e| e.decision == EntryDecision::Accepted)
                .count();
            assert_eq!(
                v.denominator_count, accepted_count,
                "H={h} denominator mismatch: verdict={v:?}"
            );
            for e in &v.entries {
                if e.refusal.is_some() {
                    assert!(
                        !e.counted_in_denominator,
                        "entry={} H={} deadline={} counted despite refusal {:?}",
                        e.id, h, v.deadline_month, e
                    );
                }
                if e.decision == EntryDecision::Accepted && e.on_test_month > 0 {
                    let earlier = evaluate_horizon(
                        h,
                        &[RosterEntry {
                            id: e.id.clone(),
                            on_test_month: e.on_test_month - 1,
                        }],
                    )
                    .unwrap();
                    assert_eq!(
                        earlier.entries[0].decision,
                        EntryDecision::Accepted,
                        "moving {} earlier at H={} (deadline={}) turned accept into refusal: {:?}",
                        e.id,
                        h,
                        v.deadline_month,
                        earlier.entries[0]
                    );
                }
            }
        }
    }
}
