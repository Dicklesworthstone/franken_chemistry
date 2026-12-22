//! MVC manifests (plan §32.9; G-DATA-09, G-DATA-18).
//!
//! One row per claim cited by a minimum-viable corpus: pack, claim, tier, typed chain root, uncertainty status,
//! optional event id (M0), target class and the seal digest the row was written against. A row without a typed root is
//! listed as incomplete and never counted towards G-DATA-09 or G-DATA-18. The codec is canonical TSV: rows are sorted
//! by `(pack_id, claim_id)`, so encode → decode → encode is byte-identical, and decode refuses anything else.

use crate::licence::{LicenseTier, parse_tier};
use crate::pack::{PackId, hex, parse_hex32};
use crate::refusal::{Refusal, Result, Rule};

pub mod tripwire;

const SCHEMA: &str = "fchem.mvc-manifest.v1";
const HEADER: &str = "pack_id\tclaim_id\ttier\troot\troot_a\troot_b\tuncertainty\tevent_id\ttarget\ttarget_a\ttarget_b\tseal";

/// The typed chain root of a claim (§32.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypedRoot {
    LabAcquisition { raw: String, specimen: String },
    ReportedEvent { event: String, occurrence: String },
    EvaluatedReference { evaluation: String, group: String },
}

/// What the claimed value is evidence of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetClass {
    IndependentEndpoint,
    IndirectUnderModel {
        equation: String,
        assumptions: String,
    },
    FittedParameter,
    SecondaryCompilation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UncertaintyStatus {
    Stated,
    Unstated,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MvcRow {
    pub pack_id: PackId,
    pub claim_id: String,
    pub tier: LicenseTier,
    pub typed_root: Option<TypedRoot>,
    pub uncertainty: UncertaintyStatus,
    pub event_id: Option<String>,
    pub target: TargetClass,
    pub seal_digest: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct MvcManifest {
    rows: Vec<MvcRow>,
}

fn bad(why: String) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        format!("MVC manifest: {why}"),
        "write MVC rows through MvcManifest; fields are non-blank, not '-', and free of tabs and newlines",
    )
}

fn field(text: &str, what: &str) -> Result<()> {
    if text.trim().is_empty() || text == "-" || text.chars().any(char::is_control) {
        return Err(bad(format!(
            "{what} {text:?} is blank, '-' or holds a control character"
        )));
    }
    Ok(())
}

impl MvcRow {
    fn validate(&self) -> Result<()> {
        field(&self.claim_id, "claim_id")?;
        if let Some(e) = &self.event_id {
            field(e, "event_id")?;
        }
        let (_, a, b) = root_cells(self.typed_root.as_ref());
        if self.typed_root.is_some() {
            field(&a, "root")?;
            field(&b, "root")?;
        }
        if let TargetClass::IndirectUnderModel {
            equation,
            assumptions,
        } = &self.target
        {
            field(equation, "equation")?;
            field(assumptions, "assumptions")?;
        }
        Ok(())
    }

    /// Complete rows have a typed root; only they count.
    pub fn is_complete(&self) -> bool {
        self.typed_root.is_some()
    }
}

fn root_cells(root: Option<&TypedRoot>) -> (&'static str, String, String) {
    match root {
        None => ("-", "-".into(), "-".into()),
        Some(TypedRoot::LabAcquisition { raw, specimen }) => {
            ("LabAcquisition", raw.clone(), specimen.clone())
        }
        Some(TypedRoot::ReportedEvent { event, occurrence }) => {
            ("ReportedEvent", event.clone(), occurrence.clone())
        }
        Some(TypedRoot::EvaluatedReference { evaluation, group }) => {
            ("EvaluatedReference", evaluation.clone(), group.clone())
        }
    }
}

pub(crate) fn target_cells(target: &TargetClass) -> (&'static str, String, String) {
    match target {
        TargetClass::IndependentEndpoint => ("IndependentEndpoint", "-".into(), "-".into()),
        TargetClass::IndirectUnderModel {
            equation,
            assumptions,
        } => ("IndirectUnderModel", equation.clone(), assumptions.clone()),
        TargetClass::FittedParameter => ("FittedParameter", "-".into(), "-".into()),
        TargetClass::SecondaryCompilation => ("SecondaryCompilation", "-".into(), "-".into()),
    }
}

pub(crate) fn parse_target(target: &str, a: &str, b: &str) -> Result<TargetClass> {
    match target {
        "IndirectUnderModel" => {
            field(a, "equation")?;
            field(b, "assumptions")?;
            Ok(TargetClass::IndirectUnderModel {
                equation: a.into(),
                assumptions: b.into(),
            })
        }
        _ if a != "-" || b != "-" => Err(bad(format!("target {target:?}"))),
        "IndependentEndpoint" => Ok(TargetClass::IndependentEndpoint),
        "FittedParameter" => Ok(TargetClass::FittedParameter),
        "SecondaryCompilation" => Ok(TargetClass::SecondaryCompilation),
        other => Err(bad(format!("target {other:?}"))),
    }
}

impl MvcManifest {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a row; refuses a malformed row or a duplicate `(pack_id, claim_id)`.
    pub fn push(&mut self, row: MvcRow) -> Result<()> {
        row.validate()?;
        let key = (&row.pack_id, &row.claim_id);
        match self
            .rows
            .binary_search_by(|r| (&r.pack_id, &r.claim_id).cmp(&key))
        {
            Ok(_) => Err(bad(format!(
                "duplicate row {} {}",
                row.pack_id, row.claim_id
            ))),
            Err(at) => {
                self.rows.insert(at, row);
                Ok(())
            }
        }
    }

    pub fn rows(&self) -> &[MvcRow] {
        &self.rows
    }

    /// Complete claim rows for the G-DATA-09 / G-DATA-18 inventory. Multiple
    /// rows can cite the same event. For evidence counts on reported measurements,
    /// use [`crate::identity::Census::for_manifest`] before splitting.
    pub fn counted(&self) -> impl Iterator<Item = &MvcRow> {
        self.rows.iter().filter(|r| r.is_complete())
    }

    /// Rows listed as incomplete (no typed root).
    pub fn incomplete(&self) -> impl Iterator<Item = &MvcRow> {
        self.rows.iter().filter(|r| !r.is_complete())
    }

    pub fn encode(&self) -> String {
        let mut out = format!("{SCHEMA}\n{HEADER}\n");
        for r in &self.rows {
            let (root, ra, rb) = root_cells(r.typed_root.as_ref());
            let (target, ta, tb) = target_cells(&r.target);
            out.push_str(&format!(
                "{}\t{}\t{}\t{root}\t{ra}\t{rb}\t{}\t{}\t{target}\t{ta}\t{tb}\tb3:{}\n",
                r.pack_id,
                r.claim_id,
                r.tier,
                match r.uncertainty {
                    UncertaintyStatus::Stated => "stated",
                    UncertaintyStatus::Unstated => "unstated",
                },
                r.event_id.as_deref().unwrap_or("-"),
                hex(&r.seal_digest)
            ));
        }
        out
    }

    pub fn decode(text: &str) -> Result<Self> {
        let mut lines = text.lines();
        if lines.next() != Some(SCHEMA) || lines.next() != Some(HEADER) {
            return Err(bad("wrong schema or header line".into()));
        }
        let mut manifest = Self::new();
        for (n, line) in lines.enumerate() {
            let c: Vec<&str> = line.split('\t').collect();
            let [
                pack,
                claim,
                tier,
                root,
                ra,
                rb,
                unc,
                event,
                target,
                ta,
                tb,
                seal,
            ] = c[..]
            else {
                return Err(bad(format!(
                    "row {} has {} cells, expected 12",
                    n + 1,
                    c.len()
                )));
            };
            let typed_root = match root {
                "-" if ra == "-" && rb == "-" => None,
                "LabAcquisition" => Some(TypedRoot::LabAcquisition {
                    raw: ra.into(),
                    specimen: rb.into(),
                }),
                "ReportedEvent" => Some(TypedRoot::ReportedEvent {
                    event: ra.into(),
                    occurrence: rb.into(),
                }),
                "EvaluatedReference" => Some(TypedRoot::EvaluatedReference {
                    evaluation: ra.into(),
                    group: rb.into(),
                }),
                other => return Err(bad(format!("root {other:?}"))),
            };
            let target = parse_target(target, ta, tb)?;
            manifest.push(MvcRow {
                pack_id: PackId::parse(pack)?,
                claim_id: claim.into(),
                tier: parse_tier(tier).ok_or_else(|| bad(format!("tier {tier:?}")))?,
                typed_root,
                uncertainty: match unc {
                    "stated" => UncertaintyStatus::Stated,
                    "unstated" => UncertaintyStatus::Unstated,
                    other => return Err(bad(format!("uncertainty {other:?}"))),
                },
                event_id: (event != "-").then(|| event.to_owned()),
                target,
                seal_digest: seal
                    .strip_prefix("b3:")
                    .and_then(parse_hex32)
                    .ok_or_else(|| bad("seal digest".into()))?,
            })?;
        }
        if manifest.encode() != text {
            return Err(bad("not in canonical form (row order or spelling)".into()));
        }
        Ok(manifest)
    }
}
