//! G-VV-CGO-04, oracle disagreement (BD-061.05; plan §48.11, §47.4, §48.10 CGR-05).
//!
//! Disagreement with an oracle opens a bead against one side and turns the row `ungated`; it never raises a tolerance.
//! [`open`] turns an [`Observation`] into a [`BeadRequest`] (a content-addressed JSON record a later step files with
//! `br`; nothing here runs `br`), the [`DisagreementRecord`] text that names it, and the row's new state, `ungated`
//! with the gate red (fail-closed: the row is red from the moment the disagreement is seen, before any bead is filed).
//!
//! A record (one TOML file, schema [`SCHEMA`]) names the oracle fixture, gate and arm, the two values, the row and its
//! state, and either the filed `bead` id or the `bead_request` digest awaiting filing. Once resolved it carries a
//! `[resolution]` table with the BLAKE3 of `fchem-gate-tolerances.toml` before and after the resolving change.
//! [`check_record`] fails a record with no opened bead, one whose row is not `ungated`, and one whose resolution
//! changed a tolerance entry (PD-63: a disagreement closed by loosening; any change is refused, a tightening included,
//! since a tightening is CGR-05's own change and never part of a disagreement's resolution). The change is found by
//! parsing the two tolerance texts the caller supplies (verified against the recorded digests; the runner takes them
//! from the resolution's base and head, `git show <rev>:crates/fchem-vv/fchem-gate-tolerances.toml`, since tests never
//! call git) and comparing every entry; a resolution whose texts are not supplied or do not match is unverifiable,
//! never a pass.
//!
//! What green does NOT prove: which side was wrong, or that the filed bead was worked.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::{Finding, b3, block_str, is_b3, non_blank, root_str, table, unknown_key};
use crate::gauntlet::tolerances::ToleranceFile;
use crate::gauntlet::toml::{self, Value};
use crate::gauntlet::{GateId, PlantedDefectId};
use crate::harness::log::json_str;
use crate::harness::{HonestResult, PlantedResult, RowState, judge};

/// The record schema line.
pub const SCHEMA: &str = "franken-chemistry-oracle-disagreement-v1";

/// The gate.
pub const GATE: GateId = GateId::G_VV_CGO_04;

/// Finding rules.
pub mod rule {
    /// The record does not parse, has the wrong schema, an unknown key or table, or an unknown gate.
    pub const MALFORMED: &str = "cgo-04/malformed";
    /// Neither a filed bead nor a pending bead request.
    pub const NO_BEAD: &str = "cgo-04/no-bead";
    /// The row is not `ungated`.
    pub const ROW_NOT_UNGATED: &str = "cgo-04/row-not-ungated";
    /// The resolution changed a tolerance entry (PD-63).
    pub const TOLERANCE_MOVED: &str = "cgo-04/tolerance-moved";
    /// The resolution's tolerance texts are missing, do not match the recorded digests, or do not parse.
    pub const UNVERIFIABLE: &str = "cgo-04/resolution-unverifiable";
}

/// Which side the bead is opened against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The code under test.
    Path,
    /// The oracle (its fixture, convention or version).
    Oracle,
}

impl Side {
    const fn as_str(self) -> &'static str {
        match self {
            Side::Path => "path",
            Side::Oracle => "oracle",
        }
    }
}

/// An observed disagreement between a path and its oracle.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    /// The gate whose arm compares the two.
    pub gate: GateId,
    /// The arm.
    pub arm: String,
    /// The oracle fixture id (a CGO-02 header id or an oracle inventory id).
    pub oracle_fixture: String,
    /// The oracle's value.
    pub oracle_value: f64,
    /// The path's value.
    pub path_value: f64,
    /// The claims row whose battery holds the gate.
    pub row: String,
    /// The side the bead is opened against ([U] default: the path, the code under test, until shown otherwise).
    pub against: Side,
}

/// A bead for a later step to file (the request is the record; this crate never runs `br`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeadRequest {
    /// The bead title.
    pub title: String,
    /// The body.
    pub body: String,
    /// `path` or `oracle`.
    pub against: &'static str,
    /// Labels.
    pub labels: Vec<String>,
}

impl BeadRequest {
    /// The request as one JSON object (the file a later step files).
    #[must_use]
    pub fn to_json(&self) -> String {
        let labels: Vec<String> = self.labels.iter().map(|l| json_str(l)).collect();
        format!(
            "{{\"schema\":\"franken-chemistry-bead-request-v1\",\"title\":{},\"body\":{},\"against\":{},\"labels\":[{}]}}",
            json_str(&self.title),
            json_str(&self.body),
            json_str(self.against),
            labels.join(",")
        )
    }

    /// `b3:` of [`BeadRequest::to_json`]: the id a record cites until the bead is filed.
    #[must_use]
    pub fn digest(&self) -> String {
        b3(self.to_json().as_bytes())
    }

    /// Write the request to `<dir>/<hex>.json` for a later step to file; returns the path.
    pub fn write_to(&self, dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
        std::fs::create_dir_all(dir)?;
        let name = format!("{}.json", self.digest().trim_start_matches("b3:"));
        let path = dir.join(name);
        std::fs::write(&path, format!("{}\n", self.to_json()))?;
        Ok(path)
    }
}

/// What [`open`] produces.
#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    /// The bead request.
    pub request: BeadRequest,
    /// The disagreement record's TOML text, citing the request digest.
    pub record: String,
    /// The row's state: `ungated`, the gate red.
    pub row: RowState,
}

/// Open a disagreement: the bead request, the record, and the row turned `ungated` with the gate red. A
/// disagreement never touches `fchem-gate-tolerances.toml`.
#[must_use]
pub fn open(obs: &Observation) -> Opened {
    let request = BeadRequest {
        title: format!(
            "{} {}: oracle {} disagrees ({} vs {})",
            obs.gate, obs.arm, obs.oracle_fixture, obs.oracle_value, obs.path_value
        ),
        body: format!(
            "CGO-04 (§48.11): the {} arm `{}` disagrees with oracle `{}`: oracle {} vs path {}. Row `{}` is ungated until \
             the side at fault ({} first) is fixed and the arm passes again. Never resolve by raising a tolerance \
             (CGR-05; PD-63).",
            obs.gate,
            obs.arm,
            obs.oracle_fixture,
            obs.oracle_value,
            obs.path_value,
            obs.row,
            obs.against.as_str()
        ),
        against: obs.against.as_str(),
        labels: vec![
            "kind:defect".into(),
            "gate:cgo-04".into(),
            format!("gate:{}", obs.gate.as_str().to_lowercase()),
        ],
    };
    let mut record = String::new();
    let _ = writeln!(record, "schema = {}", toml::quote(SCHEMA));
    let _ = writeln!(
        record,
        "id = {}",
        toml::quote(&format!(
            "{}-{}-{}",
            obs.gate.as_str().to_lowercase(),
            obs.arm,
            obs.oracle_fixture
        ))
    );
    let _ = writeln!(
        record,
        "oracle_fixture = {}",
        toml::quote(&obs.oracle_fixture)
    );
    let _ = writeln!(record, "gate = {}", toml::quote(obs.gate.as_str()));
    let _ = writeln!(record, "arm = {}", toml::quote(&obs.arm));
    let _ = writeln!(record, "oracle_value = {}", toml::float(obs.oracle_value));
    let _ = writeln!(record, "path_value = {}", toml::float(obs.path_value));
    let _ = writeln!(record, "row = {}", toml::quote(&obs.row));
    let _ = writeln!(record, "row_state = \"ungated\"");
    let _ = writeln!(record, "against = {}", toml::quote(obs.against.as_str()));
    let _ = writeln!(record, "bead_request = {}", toml::quote(&request.digest()));
    // The comparing arm's honest side has failed (the oracle disagrees); its planted side is not re-run here. The
    // harness's own judgement of that pair is the gate's state, red, and the row is `ungated` on it.
    Opened {
        row: RowState::Ungated(vec![(
            obs.gate,
            judge(PlantedResult::NotRun, HonestResult::Failed),
        )]),
        request,
        record,
    }
}

/// A parsed disagreement record.
#[derive(Debug, Clone, PartialEq)]
pub struct DisagreementRecord {
    /// The record id.
    pub id: String,
    /// The gate.
    pub gate: GateId,
    /// The row.
    pub row: String,
    /// The row state as recorded.
    pub row_state: String,
    /// The filed bead id, if filed.
    pub bead: Option<String>,
    /// The pending bead request digest, if not yet filed.
    pub bead_request: Option<String>,
    /// `(before, after)` digests of the tolerance file, when resolved.
    pub resolution: Option<(String, String)>,
}

const ROOT_KEYS: [&str; 13] = [
    "schema",
    "id",
    "oracle_fixture",
    "gate",
    "arm",
    "oracle_value",
    "path_value",
    "row",
    "row_state",
    "against",
    "bead",
    "bead_request",
    "note",
];

impl DisagreementRecord {
    /// Parse a record.
    pub fn parse(text: &str) -> Result<DisagreementRecord, String> {
        let doc = toml::parse(text).map_err(|e| e.to_string())?;
        if root_str(&doc, "schema") != Some(SCHEMA) {
            return Err(format!("the record must declare schema = \"{SCHEMA}\""));
        }
        if let Some(k) = unknown_key(&doc.root, &ROOT_KEYS) {
            return Err(format!("unknown key `{k}`"));
        }
        if let Some(t) = doc
            .tables
            .iter()
            .find(|t| t.array || t.path.len() != 1 || t.path[0] != "resolution")
        {
            return Err(format!(
                "unknown table `{}` (line {})",
                t.path.join("."),
                t.line
            ));
        }
        for k in ["oracle_value", "path_value"] {
            match doc.root.iter().find(|(n, _)| n == k).map(|(_, v)| v) {
                Some(Value::Float(_) | Value::Int(_)) => {}
                _ => return Err(format!("`{k}` is not a number")),
            }
        }
        let req = |k: &str| {
            non_blank(root_str(&doc, k))
                .map(str::to_owned)
                .ok_or_else(|| format!("missing or blank `{k}`"))
        };
        for k in ["oracle_fixture", "arm", "against"] {
            req(k)?;
        }
        let gate = GateId::parse(&req("gate")?).map_err(|e| e.to_string())?;
        let resolution = match table(&doc, "resolution") {
            None => None,
            Some(b) => {
                if let Some(k) = unknown_key(
                    &b.entries,
                    &["tolerances_before", "tolerances_after", "note"],
                ) {
                    return Err(format!("resolution: unknown key `{k}`"));
                }
                let g = |k: &str| {
                    block_str(b, k)
                        .filter(|s| is_b3(s))
                        .map(str::to_owned)
                        .ok_or_else(|| format!("resolution.{k} is not b3:<hex64>"))
                };
                Some((g("tolerances_before")?, g("tolerances_after")?))
            }
        };
        Ok(DisagreementRecord {
            id: req("id")?,
            gate,
            row: req("row")?,
            row_state: root_str(&doc, "row_state").unwrap_or_default().to_owned(),
            bead: non_blank(root_str(&doc, "bead")).map(str::to_owned),
            bead_request: non_blank(root_str(&doc, "bead_request")).map(str::to_owned),
            resolution,
        })
    }
}

/// The tolerance entries `before` and `after` disagree on, by key (`gate` or `gate/arm`), including entries added or
/// removed.
pub fn tolerance_changes(before: &str, after: &str) -> Result<BTreeSet<String>, String> {
    let b = ToleranceFile::parse(before).map_err(|e| format!("before: {e}"))?;
    let a = ToleranceFile::parse(after).map_err(|e| format!("after: {e}"))?;
    let key = |g: GateId, arm: Option<&str>| {
        arm.map_or_else(|| g.to_string(), |arm| format!("{g}/{arm}"))
    };
    let bm: std::collections::BTreeMap<String, _> =
        b.entries().map(|(g, arm, e)| (key(g, arm), e)).collect();
    let am: std::collections::BTreeMap<String, _> =
        a.entries().map(|(g, arm, e)| (key(g, arm), e)).collect();
    Ok(bm
        .keys()
        .chain(am.keys())
        .filter(|k| bm.get(*k) != am.get(*k))
        .cloned()
        .collect())
}

/// One record's check.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordCheck {
    /// The record id, or the caller's subject.
    pub subject: String,
    /// The parsed record.
    pub record: Option<DisagreementRecord>,
    /// Every finding.
    pub findings: Vec<Finding>,
    /// `b3:` of the record text.
    pub digest: String,
}

impl RecordCheck {
    /// True when the record passed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

/// The CGO-04 check. `tolerances` are the tolerance file texts before and after the resolution, when the record has
/// one.
#[must_use]
pub fn check_record(subject: &str, text: &str, tolerances: Option<(&str, &str)>) -> RecordCheck {
    let digest = b3(text.as_bytes());
    let r = match DisagreementRecord::parse(text) {
        Ok(r) => r,
        Err(e) => {
            return RecordCheck {
                subject: subject.to_owned(),
                record: None,
                findings: vec![Finding::new(rule::MALFORMED, subject, e)],
                digest,
            };
        }
    };
    let subject = r.id.clone();
    let mut f = Vec::new();
    let request_ok = r.bead_request.as_deref().is_some_and(is_b3);
    if r.bead.is_none() && !request_ok {
        f.push(Finding::new(
            rule::NO_BEAD,
            &subject,
            "a disagreement opens a bead: name the filed `bead` or the `bead_request` digest awaiting filing",
        ));
    }
    if r.row_state != "ungated" {
        f.push(Finding::new(
            rule::ROW_NOT_UNGATED,
            &subject,
            format!(
                "row `{}` is `{}`; a disagreement turns it `ungated`",
                r.row, r.row_state
            ),
        ));
    }
    if let Some((before_d, after_d)) = &r.resolution {
        match tolerances {
            None => f.push(Finding::new(
                rule::UNVERIFIABLE,
                &subject,
                "the resolution's tolerance texts were not supplied",
            )),
            Some((before, after)) if b3(before.as_bytes()) != *before_d || b3(after.as_bytes()) != *after_d => {
                f.push(Finding::new(
                    rule::UNVERIFIABLE,
                    &subject,
                    "the supplied tolerance texts do not match the recorded digests",
                ));
            }
            Some((before, after)) => match tolerance_changes(before, after) {
                Err(e) => f.push(Finding::new(rule::UNVERIFIABLE, &subject, e)),
                Ok(changed) if !changed.is_empty() => f.push(Finding::new(
                    rule::TOLERANCE_MOVED,
                    &subject,
                    format!(
                        "the resolution changed tolerance entries {changed:?} ({}): a disagreement is never closed by \
                         loosening (CGR-05)",
                        PlantedDefectId::PD_63
                    ),
                )),
                Ok(_) => {}
            },
        }
    }
    f.sort();
    RecordCheck {
        subject,
        record: Some(r),
        findings: f,
        digest,
    }
}
