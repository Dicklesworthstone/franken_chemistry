//! Blind source transcriptions (§34.4). A pair records what two people or
//! tools read. It authenticates neither their identities nor a right to use it.
use super::{
    Disagreement, Extraction, PhysicalMeasurementEvent, Result, SourceWorkId, Transcription, audit,
    codec, invalid, valid,
};
use crate::{
    licence::{LicenseTier, parse_tier},
    manifest::{TargetClass, parse_target, target_cells},
    pack::{b3, hex, parse_hex32, units::parse_unit},
    rights::CuratorId,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Curator {
    Human,
    Agent { model_family: String },
}

/// Both errors are outward radii in the reported unit's integer ticks.
/// They describe the graph, independently of measurement uncertainty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigitizationBound {
    pub pixel: u128,
    pub axis: u128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadingKind {
    Table,
    Figure(DigitizationBound),
}

/// One reported value. The existing event stores the specimen, method,
/// unit-bearing conditions and ordered exposure history. Source bytes are
/// always kept outside this document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwoKeyExtraction {
    pub source: [u8; 32],
    pub tier: LicenseTier,
    pub publication: SourceWorkId,
    pub locator: String,
    pub curator: CuratorId,
    pub kind: Curator,
    pub blind: bool,
    pub event: PhysicalMeasurementEvent,
    pub value: i128,
    pub unit: String,
    pub axes: String,
    /// Source-stated radius in the same ticks. None is explicitly Unstated.
    pub uncertainty: Option<u128>,
    pub reading: ReadingKind,
    pub equation: String,
    pub target: TargetClass,
}

impl TwoKeyExtraction {
    pub fn encode(&self) -> Result<String> {
        let (kind, family) = match &self.kind {
            Curator::Human => ("human", "-"),
            Curator::Agent { model_family } if valid(model_family) && model_family != "-" => {
                ("agent", model_family.as_str())
            }
            _ => return Err(invalid("missing agent model family")),
        };
        if self.source == [0; 32]
            || [
                self.curator.as_str(),
                &self.locator,
                &self.unit,
                &self.axes,
                &self.equation,
            ]
            .iter()
            .any(|s| !valid(s) || *s == "-")
        {
            return Err(invalid(
                "missing source pin, curator, locator, unit, axes or equation",
            ));
        }
        let (target, a, b) = target_cells(&self.target);
        parse_target(target, &a, &b)?;
        let unc = self
            .uncertainty
            .map_or_else(|| "Unstated".into(), |r| r.to_string());
        let reading = match self.reading {
            ReadingKind::Table => "table\t-\t-".to_owned(),
            ReadingKind::Figure(d) => {
                d.radius()?;
                format!("figure\t{}\t{}", d.pixel, d.axis)
            }
        };
        let event: String = codec::encode(&self.event)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok(format!(
            "fchem.extraction.v1\tb3:{}\t{}\t{}\t{}\t{}\t{kind}\t{family}\t{}\t{event}\t{}\t{}\t{}\t{unc}\t{reading}\t{}\t{target}\t{a}\t{b}\n",
            hex(&self.source),
            self.tier,
            self.publication.display(),
            self.locator,
            self.curator.as_str(),
            self.blind,
            self.value,
            self.unit,
            self.axes,
            self.equation
        ))
    }

    pub fn parse(raw: &str) -> Result<Self> {
        let cells: Vec<_> = raw.trim_end_matches('\n').split('\t').collect();
        let [
            "fchem.extraction.v1",
            pin,
            tier,
            work,
            locator,
            reader,
            kind,
            family,
            blind,
            event,
            value,
            unit,
            axes,
            unc,
            medium,
            pixel,
            axis,
            equation,
            target,
            a,
            b,
        ] = cells[..]
        else {
            return Err(invalid("expected one fchem.extraction.v1 row"));
        };
        let ticks = |s: &str| {
            s.parse()
                .map_err(|_| invalid("expected unsigned radius in source ticks"))
        };
        let record = Self {
            source: pin
                .strip_prefix("b3:")
                .and_then(parse_hex32)
                .ok_or_else(|| invalid("unpinned source"))?,
            tier: parse_tier(tier).ok_or_else(|| invalid("missing source tier"))?,
            publication: SourceWorkId::from_display(work)
                .map_err(|_| invalid("invalid publication"))?,
            locator: locator.into(),
            curator: CuratorId::new(reader)?,
            kind: match (kind, family) {
                ("human", "-") => Curator::Human,
                ("agent", family) => Curator::Agent {
                    model_family: family.into(),
                },
                _ => return Err(invalid("invalid curator or family")),
            },
            blind: blind
                .parse()
                .map_err(|_| invalid("missing blindness declaration"))?,
            event: audit::decode(event)?,
            value: value.parse().map_err(|_| invalid("invalid source ticks"))?,
            unit: unit.into(),
            axes: axes.into(),
            uncertainty: (unc != "Unstated").then(|| ticks(unc)).transpose()?,
            reading: match (medium, pixel, axis) {
                ("table", "-", "-") => ReadingKind::Table,
                ("figure", p, a) => ReadingKind::Figure(DigitizationBound {
                    pixel: ticks(p)?,
                    axis: ticks(a)?,
                }),
                _ => return Err(invalid("only a figure requires pixel and axis bounds")),
            },
            equation: equation.into(),
            target: parse_target(target, a, b)?,
        };
        if record.encode()? != raw {
            return Err(invalid("noncanonical extraction"));
        }
        Ok(record)
    }
}

impl DigitizationBound {
    fn radius(self) -> Result<u128> {
        self.pixel
            .checked_add(self.axis)
            .ok_or_else(|| invalid("digitization bound overflow"))
    }
}

/// An immutable view of the two inputs. Disagreement never changes a reading.
#[derive(Debug)]
pub struct Pair<'a> {
    rows: [&'a TwoKeyExtraction; 2],
    digest: [u8; 32],
}

/// Field comparison only. The occurrence IDs identify the two originals
/// even when their disagreement has yet to be adjudicated.
#[derive(Debug, PartialEq, Eq)]
pub struct Diff {
    flags: Vec<&'static str>,
    pub disagreement: Option<Disagreement>,
}

impl Diff {
    pub fn flags(&self) -> &[&'static str] {
        &self.flags
    }

    /// Only fixed field names go on the wire. The pair digest and occurrence
    /// IDs change on an exact rescaling, while the flagged fields do not.
    pub fn encode(&self) -> String {
        let fields = self
            .flags
            .iter()
            .map(|f| format!("\"{f}\""))
            .collect::<Vec<_>>();
        format!("{{\"flags\":[{}]}}\n", fields.join(","))
    }
}

impl<'a> Pair<'a> {
    pub fn new(a: &'a TwoKeyExtraction, b: &'a TwoKeyExtraction) -> Result<Self> {
        if a.curator == b.curator || !a.blind || !b.blind {
            return Err(invalid("two distinct blind curators required"));
        }
        if (a.source, a.tier, a.publication) != (b.source, b.tier, b.publication) {
            return Err(invalid("different source pins, tiers or publications"));
        }
        let rows = if a.curator < b.curator {
            [a, b]
        } else {
            [b, a]
        };
        let bytes = rows[0].encode()? + &rows[1].encode()?;
        Ok(Self {
            rows,
            digest: b3(bytes.as_bytes()),
        })
    }

    /// Two agents of the same family cannot be reported as different families.
    pub fn same_model_family(&self) -> bool {
        let [a, b] = self.rows;
        matches!(&a.kind, Curator::Agent { .. }) && a.kind == b.kind
    }

    fn same_unit(&self) -> bool {
        let [a, b] = self.rows;
        matches!((parse_unit(&a.unit), parse_unit(&b.unit)),
            (Ok(x), Ok(y)) if x == y && a.unit == b.unit)
    }

    fn same_point(&self) -> bool {
        let [a, b] = self.rows;
        a.event == b.event && a.locator == b.locator && a.axes == b.axes
    }

    /// Compare the declarations without authenticating the original bytes.
    /// Even identical unsupported units and two missing uncertainties need review.
    pub fn diff(&self) -> Result<Diff> {
        let [a, b] = self.rows;
        let [left, right] = self.readings()?;
        let units = self.same_unit();
        let outside = units && left.outside_bounds(&right);
        let flags = [
            ("axes", a.axes != b.axes),
            ("conditions", a.event != b.event),
            ("equation", a.equation != b.equation),
            ("locator", a.locator != b.locator),
            (
                "medium",
                std::mem::discriminant(&a.reading) != std::mem::discriminant(&b.reading),
            ),
            ("target", a.target != b.target),
            (
                "uncertainty",
                a.uncertainty.is_none() || a.uncertainty != b.uncertainty,
            ),
            ("unit", !units),
            ("value", outside),
        ]
        .into_iter()
        .filter_map(|(field, flag)| flag.then_some(field))
        .collect();
        let disagreement = if outside && self.same_point() {
            let mut ids = [left.occurrence()?, right.occurrence()?];
            ids.sort_unstable();
            Some(Disagreement {
                event: a.event.id(),
                left: ids[0],
                right: ids[1],
            })
        } else {
            None
        };
        Ok(Diff {
            flags,
            disagreement,
        })
    }

    /// Each row gets its own §30.9 occurrence through Transcription::occurrence.
    /// Hash the pair before forming either ID to avoid a digest cycle. Both
    /// records survive a disagreement. No reconciliation or admission is implied.
    pub fn transcriptions(&self, source_bytes: &[u8]) -> Result<[Transcription; 2]> {
        if b3(source_bytes) != self.rows[0].source {
            return Err(invalid("source bytes changed"));
        }
        if !self.same_point() || !self.same_unit() {
            return Err(invalid(
                "reconcile the source location, measurement conditions, axes and units before counting",
            ));
        }
        self.readings()
    }

    fn readings(&self) -> Result<[Transcription; 2]> {
        let row = |r: &TwoKeyExtraction| -> Result<Transcription> {
            Ok(Transcription {
                event: r.event.clone(),
                value: r.value,
                groups: Default::default(),
                extraction: Extraction {
                    publication: r.publication,
                    locator: r.locator.clone(),
                    extractor: r.curator.as_str().into(),
                    two_key_record: self.digest,
                    unit: r.unit.clone(),
                    digitization_radius: match r.reading {
                        ReadingKind::Table => 0,
                        ReadingKind::Figure(d) => d.radius()?,
                    },
                },
            })
        };
        Ok([row(self.rows[0])?, row(self.rows[1])?])
    }
}
