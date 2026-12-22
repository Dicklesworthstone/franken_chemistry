//! Live operations against captured allocator grants (BD-075.11, .12; §46.6, §54.16; G-PORT-102).
//!
//! A schedule says what could run. An operation that claims to have run needs a grant for the same operation,
//! attempt, host and revision, within slots that exist. Every offence names its operation.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::json::format_json_string as jstr;
use crate::plan::capacity::{CapacityRegistry, check_allowed_keys, req_str, req_u32};
use crate::registry_toml::{TomlValue, parse_toml};

/// One operation claimed to have run.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LiveOperation {
    /// The operation's id in `registries/capacity.toml`.
    pub operation: String,
    /// The attempt; a retry is a new attempt and needs its own grant.
    pub attempt: u32,
    /// The host it ran on.
    pub host: String,
}

/// One grant an allocator issued. `start..finish` is half-open, in hours.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CapturedGrant {
    /// The allocator's grant id.
    pub id: String,
    /// The operation charged.
    pub operation: String,
    /// The attempt charged.
    pub attempt: u32,
    /// The host the grant is for.
    pub host: String,
    /// The revision the grant is for.
    pub revision: String,
    /// The resource class.
    pub resource: String,
    /// Slots held.
    pub slots: u32,
    /// First hour held.
    pub start: u32,
    /// First hour no longer held.
    pub finish: u32,
}

/// The live claims of one candidate revision and the grants captured for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantLedger {
    /// The candidate every grant must name.
    pub revision: String,
    /// The operations claimed live.
    pub operations: Vec<LiveOperation>,
    /// The captured grants.
    pub grants: Vec<CapturedGrant>,
}

/// Why a claimed operation, or a grant, does not stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GrantFault {
    /// The capacity registry has no such operation.
    Unsupported,
    /// No slot of a demanded resource exists.
    NoCapacity,
    /// No grant for a demanded resource.
    Absent,
    /// A new attempt without its own grant, while another attempt holds one.
    UnchargedRetry,
    /// One grant id, or one claim, appears twice.
    Repeated,
    /// The grant is for another host.
    WrongHost,
    /// The grant is for another revision.
    WrongRevision,
    /// The grant holds fewer slots than the operation demands.
    TooFewSlots,
    /// The grant covers no time.
    EmptyInterval,
    /// Grants held at the same hour exceed the slots.
    OverSubscribed,
}

impl GrantFault {
    /// Stable name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported-operation",
            Self::NoCapacity => "no-capacity",
            Self::Absent => "absent-grant",
            Self::UnchargedRetry => "uncharged-retry",
            Self::Repeated => "repeated",
            Self::WrongHost => "wrong-host",
            Self::WrongRevision => "wrong-revision",
            Self::TooFewSlots => "too-few-slots",
            Self::EmptyInterval => "empty-interval",
            Self::OverSubscribed => "over-subscribed",
        }
    }
}

/// One offence. They sort by operation, so the first is the same whatever the ledger's order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GrantOffence {
    /// The offending operation.
    pub operation: String,
    /// Its attempt.
    pub attempt: u32,
    /// The fault.
    pub fault: GrantFault,
    /// The resource or grant concerned.
    pub detail: String,
}

/// The verdict on one ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantReport {
    /// The candidate revision.
    pub revision: String,
    /// Operations claimed live.
    pub claimed: usize,
    /// Grants no claim uses. They still occupy their slots.
    pub unmatched_grants: Vec<String>,
    /// Every offence, sorted.
    pub offences: Vec<GrantOffence>,
}

impl GrantReport {
    /// True when every claim is granted and no slot is held twice.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.offences.is_empty()
    }

    /// The report as one JSON object.
    #[must_use]
    pub fn to_json(&self) -> String {
        let unmatched: Vec<String> = self.unmatched_grants.iter().map(|g| jstr(g)).collect();
        let offences: Vec<String> = self
            .offences
            .iter()
            .map(|o| {
                format!(
                    "{{\"operation\":{},\"attempt\":{},\"fault\":{},\"detail\":{}}}",
                    jstr(&o.operation),
                    o.attempt,
                    jstr(o.fault.as_str()),
                    jstr(&o.detail)
                )
            })
            .collect();
        format!(
            "{{\"ok\":{},\"revision\":{},\"claimed\":{},\"unmatched_grants\":[{}],\"offences\":[{}]}}",
            self.ok(),
            jstr(&self.revision),
            self.claimed,
            unmatched.join(","),
            offences.join(",")
        )
    }
}

impl GrantLedger {
    /// Load a ledger file.
    ///
    /// # Errors
    /// Fails on I/O, syntax, a missing field or an unknown key.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("read grant ledger `{}` failed: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("grant ledger `{}`: {e}", path.display()))
    }

    /// Parse a ledger: `revision`, `[[live_operation]]` and `[[grant]]`.
    ///
    /// # Errors
    /// Fails on syntax, a missing field or an unknown key.
    pub fn parse(src: &str) -> Result<Self, String> {
        let root = parse_toml(src).map_err(|e| format!("line {}: {}", e.line, e.message))?;
        check_allowed_keys(
            &root,
            &["revision", "live_operation", "grant"],
            "the ledger",
        )?;
        let mut operations = Vec::new();
        for t in tables(&root, "live_operation")? {
            check_allowed_keys(t, &["operation", "attempt", "host"], "live_operation")?;
            operations.push(LiveOperation {
                operation: req_str(t, "operation")?.to_owned(),
                attempt: req_u32(t, "attempt")?,
                host: req_str(t, "host")?.to_owned(),
            });
        }
        let mut grants = Vec::new();
        for t in tables(&root, "grant")? {
            check_allowed_keys(
                t,
                &[
                    "id",
                    "operation",
                    "attempt",
                    "host",
                    "revision",
                    "resource",
                    "slots",
                    "start",
                    "finish",
                ],
                "grant",
            )?;
            grants.push(CapturedGrant {
                id: req_str(t, "id")?.to_owned(),
                operation: req_str(t, "operation")?.to_owned(),
                attempt: req_u32(t, "attempt")?,
                host: req_str(t, "host")?.to_owned(),
                revision: req_str(t, "revision")?.to_owned(),
                resource: req_str(t, "resource")?.to_owned(),
                slots: req_u32(t, "slots")?,
                start: req_u32(t, "start")?,
                finish: req_u32(t, "finish")?,
            });
        }
        Ok(Self {
            revision: req_str(&root, "revision")?.to_owned(),
            operations,
            grants,
        })
    }
}

fn tables<'a>(
    root: &'a BTreeMap<String, TomlValue>,
    key: &str,
) -> Result<Vec<&'a BTreeMap<String, TomlValue>>, String> {
    let Some(value) = root.get(key) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .ok_or_else(|| format!("`{key}` must be an array of tables"))?
        .iter()
        .map(|t| {
            t.as_table()
                .ok_or_else(|| format!("`{key}` must be an array of tables"))
        })
        .collect()
}

/// Match every live claim of `ledger` to its grants under `slots`.
#[must_use]
pub fn reconcile_grants(
    reg: &CapacityRegistry,
    slots: &BTreeMap<String, u32>,
    ledger: &GrantLedger,
) -> GrantReport {
    let demands: BTreeMap<&str, &BTreeMap<String, u32>> = reg
        .bead_capacities
        .iter()
        .flat_map(|b| &b.operations)
        .map(|o| (o.id.as_str(), &o.demand))
        .collect();
    let slots_of = |res: &str| slots.get(res).copied().unwrap_or(0);
    let mut offences = BTreeSet::new();
    let mut offend = |operation: &str, attempt: u32, fault: GrantFault, detail: &str| {
        offences.insert(GrantOffence {
            operation: operation.to_owned(),
            attempt,
            fault,
            detail: detail.to_owned(),
        });
    };

    let mut claims = BTreeSet::new();
    for c in &ledger.operations {
        if !claims.insert((c.operation.as_str(), c.attempt)) {
            offend(&c.operation, c.attempt, GrantFault::Repeated, "claim");
        }
        let Some(demand) = demands.get(c.operation.as_str()) else {
            offend(&c.operation, c.attempt, GrantFault::Unsupported, "");
            continue;
        };
        for (res, &need) in *demand {
            if slots_of(res) == 0 {
                offend(&c.operation, c.attempt, GrantFault::NoCapacity, res);
                continue;
            }
            let of_operation = || {
                ledger
                    .grants
                    .iter()
                    .filter(|g| g.operation == c.operation && &g.resource == res)
            };
            let mut granted = false;
            for g in of_operation().filter(|g| g.attempt == c.attempt) {
                granted = true;
                for (bad, fault) in [
                    (g.host != c.host, GrantFault::WrongHost),
                    (g.revision != ledger.revision, GrantFault::WrongRevision),
                    (g.slots < need, GrantFault::TooFewSlots),
                    (g.finish <= g.start, GrantFault::EmptyInterval),
                ] {
                    if bad {
                        offend(&c.operation, c.attempt, fault, &g.id);
                    }
                }
            }
            if !granted {
                let fault = if of_operation().next().is_some() {
                    GrantFault::UnchargedRetry
                } else {
                    GrantFault::Absent
                };
                offend(&c.operation, c.attempt, fault, res);
            }
        }
    }

    // Sorted, so that the attempt blamed for a repeated id does not depend on the ledger's order.
    let mut grants: Vec<&CapturedGrant> = ledger.grants.iter().collect();
    grants.sort();
    let mut ids = BTreeSet::new();
    let mut unmatched_grants = Vec::new();
    for g in grants {
        if !ids.insert(g.id.as_str()) {
            offend(&g.operation, g.attempt, GrantFault::Repeated, &g.id);
        }
        let claimed = claims.contains(&(g.operation.as_str(), g.attempt));
        if !claimed {
            unmatched_grants.push(g.id.clone());
        }
        // Use only rises where some grant starts, so checking each start checks every hour.
        let used = ledger
            .grants
            .iter()
            .filter(|h| h.resource == g.resource && h.start <= g.start && g.start < h.finish)
            .fold(0u32, |sum, h| sum.saturating_add(h.slots));
        let cap = slots_of(&g.resource);
        if used > cap && !(cap == 0 && claimed) {
            offend(
                &g.operation,
                g.attempt,
                GrantFault::OverSubscribed,
                &g.resource,
            );
        }
    }
    GrantReport {
        revision: ledger.revision.clone(),
        claimed: ledger.operations.len(),
        unmatched_grants,
        offences: offences.into_iter().collect(),
    }
}
