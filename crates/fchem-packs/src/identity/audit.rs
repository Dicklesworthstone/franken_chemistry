//! G-DATA-03, INV-DATA-10. The seal protects pack bytes. An independently
//! retained digest pins the dated audit, including sample, MVC and source inputs.
//! Neither is a signature or a claim about experimental accuracy.

use super::{
    AuditFrame, AuditMember, AuditSample, Canonical, Census, Extraction, ExtractionOccurrenceId,
    Groupings, PhysicalMeasurementEvent, PhysicalMeasurementEventId, RegimeCount, SourceWork,
    SourceWorkId, Transcription, codec, invalid, valid,
};
use crate::licence::{LicenseTier, map::LicenceMap};
use crate::manifest::{MvcManifest, TargetClass, TypedRoot};
use crate::pack::{PackId, PackRole, b3, hex, parse_hex32};
use crate::rights::Date;
use crate::seal::{Partition, SealedCorpus};
use crate::{Refusal, Result, Rule};
use fchem_claim::origin::OriginClass;
use fchem_registry::structure::PolymerSpecId;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

const FALLBACK: &str = "no promotion target, label ER-E1 with cluster count, acquire MVC-2, re-enter after G-DATA-03 counts at least 14 clusters in this regime";

/// Only use at the registered M1 date when there was no measured result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmeasured {
    Unavailable,
    OperationallyBlocked,
}

impl Unmeasured {
    pub fn record(self, date: Date, regime: &str) -> Result<String> {
        Date::new(date.year, date.month, date.day)?;
        if !valid(regime) {
            return Err(invalid("missing regime for the unmeasured audit"));
        }
        Ok(format!(
            "date\t{date}\nKILL-DATA-01\t{regime}\tUNMEASURED-KILLED\t{self:?}\tInconclusive\tShelve\t{FALLBACK}\n"
        ))
    }
}

/// The audit disposition concerns sample size alone. A sufficient count is
/// never evidence of mechanism truth or permission to promote a model.
fn summarize(name: &str, c: &RegimeCount, md: usize) -> String {
    let n = c.blocks.len();
    let b = c.blocks.values().filter(|x| x.bicerano).count();
    let v = c.blocks.values().filter(|x| x.van_krevelen).count();
    let either = c
        .blocks
        .values()
        .filter(|x| x.bicerano || x.van_krevelen)
        .count();
    let status = if n >= 14 {
        "NOT-FIRED\tCriterionMet\tInconclusive\tContinue\t-".to_owned()
    } else {
        format!("MEASURED-MISS\tCriterionNotMet\tInconclusive\tShelve\t{FALLBACK}")
    };
    let mut text = format!(
        "regime\t{name}\trows\t{}\toccurrences\t{}\tevents\t{}\tclusters\t{n}\tbicerano\t{b}\tnon_bicerano\t{}\tvan_krevelen\t{v}\toutside_both\t{}\nmd_labels\t{name}\t{md}\nKILL-DATA-01\t{name}\t{status}\n",
        c.rows,
        c.occurrences,
        c.events,
        n - b,
        n - either
    );
    for (id, flags) in &c.blocks {
        text.push_str(&format!(
            "block\t{name}\t{}\t{}\t{}\n",
            id.display(),
            flags.bicerano,
            flags.van_krevelen
        ));
    }
    text
}

fn read(dir: &Path, file: &str) -> Result<String> {
    fs::read_to_string(dir.join(file)).map_err(|e| Refusal::io(&format!("read {file}"), &e))
}

pub(super) fn decode<T: Canonical>(s: &str) -> Result<T> {
    if !s.len().is_multiple_of(2)
        || !s
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(invalid("expected lowercase canonical hex"));
    }
    let bytes = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| invalid("invalid record byte")))
        .collect::<Result<Vec<_>>>()?;
    codec::decode(&bytes).map_err(|_| invalid("malformed canonical source or event"))
}

#[derive(Default)]
struct Sources {
    works: Vec<SourceWork>,
    terms: BTreeMap<SourceWorkId, Terms>,
    bicerano: BTreeSet<SourceWorkId>,
    van: BTreeSet<SourceWorkId>,
    rows: Vec<Transcription>,
    md: BTreeMap<String, BTreeSet<PhysicalMeasurementEventId>>,
    digest: [u8; 32],
}

impl Sources {
    fn parse(text: &str) -> Result<Self> {
        let mut lines: Vec<_> = text.lines().collect();
        lines.sort_unstable();
        let mut s = Self {
            digest: b3(lines.join("\n").as_bytes()),
            ..Self::default()
        };
        let mut works = BTreeSet::new();
        let mut labels = BTreeSet::new();
        let optional = |x: &str| (x != "-").then(|| x.to_owned());
        for line in lines {
            let parts: Vec<_> = line.split('\t').collect();
            if !parts.iter().all(|field| valid(field)) {
                return Err(invalid("empty or malformed lineage field"));
            }
            match parts.as_slice() {
                [
                    "terms",
                    work,
                    kind @ ("ordinary" | "TraPPE" | "PI1070" | "unknown"),
                    licence,
                    review,
                ] => {
                    let id = SourceWorkId::from_display(work)
                        .map_err(|_| invalid("invalid terms reference"))?;
                    let cleared = match *review {
                        "-" => false,
                        hash => {
                            hash.strip_prefix("b3:")
                                .and_then(parse_hex32)
                                .ok_or_else(|| invalid("invalid source review digest"))?
                                != [0; 32]
                        }
                    };
                    let terms = Terms {
                        kind: (*kind).into(),
                        licence: (*licence).into(),
                        cleared,
                    };
                    if s.terms.insert(id, terms).is_some() {
                        return Err(invalid("duplicate source terms"));
                    }
                }
                ["work", role @ ("other" | "B" | "VK" | "both"), bytes] => {
                    let w: SourceWork = decode(bytes)?;
                    if !works.insert(w.id()) {
                        return Err(invalid("duplicate work declaration"));
                    }
                    if matches!(*role, "B" | "both") {
                        s.bicerano.insert(w.id());
                    }
                    if matches!(*role, "VK" | "both") {
                        s.van.insert(w.id());
                    }
                    s.works.push(w);
                }
                ["md", regime, event] => {
                    let id = PhysicalMeasurementEventId::from_display(event)
                        .map_err(|_| invalid("invalid MD label ID"))?;
                    if !labels.insert(id) {
                        return Err(invalid("duplicate MD label"));
                    }
                    s.md.entry((*regime).into()).or_default().insert(id);
                }
                [
                    "row",
                    bytes,
                    publication,
                    locator,
                    extractor,
                    key,
                    unit,
                    radius,
                    ticks,
                    family,
                    repeat,
                    batch,
                    lot,
                    lab,
                    calibration,
                    thesis,
                    table,
                    operator,
                    pipeline,
                ] => {
                    let event: PhysicalMeasurementEvent = decode(bytes)?;
                    s.rows.push(Transcription {
                        event,
                        extraction: Extraction {
                            publication: SourceWorkId::from_display(publication)
                                .map_err(|_| invalid("invalid source reference"))?,
                            locator: (*locator).into(),
                            extractor: (*extractor).into(),
                            two_key_record: parse_hex32(key)
                                .ok_or_else(|| invalid("invalid two-key digest"))?,
                            unit: (*unit).into(),
                            digitization_radius: radius
                                .parse()
                                .map_err(|_| invalid("invalid digitization radius"))?,
                        },
                        value: ticks
                            .parse()
                            .map_err(|_| invalid("invalid measurement ticks"))?,
                        groups: Groupings {
                            family: optional(family),
                            repeatability: optional(repeat),
                            batch: optional(batch),
                            lot: optional(lot),
                            laboratory: optional(lab),
                            calibration: optional(calibration),
                            thesis: optional(thesis),
                            copied_table: optional(table),
                            operator: optional(operator),
                            pipeline: optional(pipeline),
                        },
                    });
                }
                _ => return Err(invalid("unknown or malformed lineage row")),
            }
        }
        if s.terms.keys().any(|id| !works.contains(id)) {
            return Err(invalid("terms refer to an unknown work"));
        }
        if s.rows.iter().any(|row| labels.contains(&row.event.id())) {
            return Err(invalid("MD label supplied as an experiment"));
        }
        Ok(s)
    }
}

/// A review digest records the curator's decision. It confers no grant.
struct Terms {
    kind: String,
    licence: String,
    cleared: bool,
}

fn licence_map(root: &Path) -> Result<LicenceMap> {
    let dir = root
        .parent()
        .ok_or_else(|| invalid("missing data directory"))?
        .join("chemreg");
    let seal = fchem_registry::ChemregSeal::scan(&dir)
        .map_err(|_| invalid("invalid chemreg partition"))?;
    seal.check_seal_file()
        .map_err(|_| invalid("unverified chemreg seal"))?;
    let map = LicenceMap::load(&dir.join("licence-map.toml"))?;
    if !seal
        .files
        .iter()
        .any(|f| f.path == "licence-map.toml" && f.blake3 == map.digest())
    {
        return Err(invalid("licence map changed after verification"));
    }
    Ok(map)
}

#[derive(Default)]
struct Contributors {
    publications: BTreeSet<SourceWorkId>,
    missing_upstream: bool,
}

/// OPEN-DATA-15. Check every contributor to each dataset, including sources
/// outside the sample. An unresolved contributor holds the whole dataset.
fn exposures(
    corpus: &SealedCorpus,
    census: &Census,
    sources: &Sources,
    datasets: BTreeMap<&PackId, Contributors>,
) -> Result<String> {
    let map = licence_map(&corpus.root)?;
    let mut out = format!("licence_map\tb3:{}\n", hex(&map.digest()));
    let accessions: BTreeMap<_, _> = sources
        .works
        .iter()
        .map(|w| (w.id(), w.accession.to_ascii_lowercase()))
        .collect();
    for (pack, contributors) in datasets {
        let rights = &corpus.packs[pack].rights;
        let mapped = map.resolve(&rights.licence).tier;
        let mut doubt =
            mapped != rights.tier || rights.licence_map.is_some_and(|d| d != map.digest());
        let mut flags = BTreeSet::new();
        let mut visited = BTreeSet::new();
        let mut pending: Vec<_> = contributors.publications.into_iter().collect();
        let cc_by = rights.licence.contains("CC-BY") || rights.licence.contains("CC BY");
        if contributors.missing_upstream {
            doubt = true;
            flags.insert("unresolved");
            if cc_by {
                flags.insert("CC-BY-compilation");
            }
        }
        while let Some(id) = pending.pop() {
            if !visited.insert(id) {
                continue;
            }
            let parents = &census.sources.parents[&id];
            pending.extend(parents);
            let terms = sources.terms.get(&id);
            let kind = terms.map_or("unknown", |t| t.kind.as_str());
            for risk in ["TraPPE", "PI1070"] {
                if kind == risk || accessions[&id].contains(&risk.to_ascii_lowercase()) {
                    flags.insert(risk);
                    doubt = true;
                }
            }
            if cc_by && !parents.is_empty() {
                flags.insert("CC-BY-compilation");
            }
            if kind == "unknown"
                || !terms.is_some_and(|t| t.cleared && map.resolve(&t.licence).tier == mapped)
            {
                flags.insert("unresolved");
                doubt = true;
            }
        }
        let tier = if doubt {
            LicenseTier::QuarantinedNoRedistribute
        } else {
            mapped
        };
        out.push_str(&format!(
            "dataset\t{pack}\t{tier}\tmapped\t{mapped}\tflags\t{}\n",
            flags.into_iter().collect::<Vec<_>>().join(",")
        ));
    }
    Ok(out)
}

fn report(
    date: Date,
    corpus: &SealedCorpus,
    manifest: &MvcManifest,
    members: &[AuditMember],
    sample: &AuditSample,
    sources: Sources,
) -> Result<String> {
    let census = Census::for_manifest(manifest, &sources.works, &sources.rows, &[])?;
    let by_claim: BTreeMap<_, _> = members
        .iter()
        .map(|m| ((&m.pack_id, &m.claim_id), m))
        .collect();
    let mut selected = BTreeMap::new();
    let mut by_event = BTreeMap::new();
    let mut datasets = BTreeMap::<_, Contributors>::new();
    for claim in manifest.rows() {
        let m = by_claim[&(&claim.pack_id, &claim.claim_id)];
        let pack = corpus.resolve(claim.pack_id.as_str())?;
        if pack.composite.origin != OriginClass::Measured
            || pack.composite.role != PackRole::Observation
            || !matches!(
                claim.target,
                TargetClass::IndependentEndpoint | TargetClass::SecondaryCompilation
            )
        {
            return Err(invalid(
                "expected measured observations or their reported copies",
            ));
        }
        let Some(TypedRoot::ReportedEvent { occurrence, .. }) = &claim.typed_root else {
            return Err(invalid("missing reported event"));
        };
        let id = ExtractionOccurrenceId::from_display(occurrence)
            .map_err(|_| invalid("invalid occurrence"))?;
        let row = &census.occurrences()[&id];
        let dataset = datasets.entry(&claim.pack_id).or_default();
        let publication = row.extraction.publication;
        dataset.publications.insert(publication);
        dataset.missing_upstream |= matches!(claim.target, TargetClass::SecondaryCompilation)
            && census.sources.parents[&publication].is_empty();
        if row.groups.family.as_ref() != Some(&m.regime)
            || by_event
                .insert(row.event.id(), m.polymer)
                .is_some_and(|prior| prior != m.polymer)
        {
            return Err(invalid(
                "transcription disagrees with registered family or polymer",
            ));
        }
        if sample.selected[&m.regime].contains(&m.polymer) {
            *selected.entry(id).or_default() += 1;
        }
    }
    let regimes: Vec<_> = sample.selected.keys().map(String::as_str).collect();
    if sources.md.keys().any(|r| !sample.selected.contains_key(r)) {
        return Err(invalid("MD label has an undeclared regime"));
    }
    let counts = census.count_selected(&regimes, &sources.bicerano, &sources.van, &selected)?;
    let mut record = format!(
        "fchem.lineage-audit.v1\ndate\t{date}\nseal\tb3:{}\nsample\tb3:{}\nmanifest\tb3:{}\nsources\tb3:{}\n",
        hex(&corpus.digest),
        hex(&b3(sample.record.as_bytes())),
        hex(&b3(manifest.encode().as_bytes())),
        hex(&sources.digest)
    );
    record.push_str(&exposures(corpus, &census, &sources, datasets)?);
    for (name, count) in counts {
        record.push_str(&summarize(
            &name,
            &count,
            sources.md.get(&name).map_or(0, BTreeSet::len),
        ));
    }
    Ok(record)
}

fn evaluate(root: &Path, dir: &Path, date: Date, replay: bool) -> Result<String> {
    Date::new(date.year, date.month, date.day)?;
    let manifest = MvcManifest::decode(&read(dir, "manifest.tsv")?)?;
    let text = read(dir, "frame.tsv")?;
    let mut regimes = Vec::new();
    let mut members = Vec::new();
    let mut draw = None;
    for line in text.lines() {
        match line.split('\t').collect::<Vec<_>>().as_slice() {
            ["draw", seed, size] if draw.is_none() => {
                draw = Some((
                    seed.parse().map_err(|_| invalid("invalid draw seed"))?,
                    size.parse()
                        .map_err(|_| invalid("invalid per-family draw size"))?,
                ))
            }
            ["regime", name] => regimes.push(*name),
            ["member", pack, claim, id, regime] => members.push(AuditMember {
                pack_id: PackId::parse(pack)?,
                claim_id: (*claim).into(),
                polymer: PolymerSpecId::from_display(id)
                    .map_err(|_| invalid("invalid polymer ID"))?,
                regime: (*regime).into(),
            }),
            _ => return Err(invalid("unknown or malformed sampling frame row")),
        }
    }
    let (seed, size) = draw.ok_or_else(|| invalid("missing draw specification"))?;
    let frame = AuditFrame::new(root, &manifest, &regimes, &members)?;
    let registered = if replay {
        frame.replay(dir, seed, size)?
    } else {
        frame.register(dir, seed, size)?
    };
    registered.audit(|sample| {
        let corpus = SealedCorpus::scan(root, Partition::Root)?;
        corpus.check_seal_file()?;
        if manifest
            .rows()
            .iter()
            .any(|r| r.seal_digest != corpus.digest)
        {
            return Err(invalid("audit seal changed"));
        }
        let sources = Sources::parse(&read(dir, "lineage.tsv")?)?;
        report(date, &corpus, &manifest, &members, sample, sources)
    })
}

/// Register before accessing the source file. Each directory holds one draw.
/// A failed attempt leaves the registration in place.
pub fn run(root: &Path, dir: &Path, date: Date) -> Result<String> {
    let record = evaluate(root, dir, date, false)?;
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(dir.join("audit.tsv"))
        .map_err(|e| Refusal::io("create audit record", &e))?;
    file.write_all(record.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|e| Refusal::io("persist audit", &e))?;
    Ok(record)
}

/// INV-DATA-10. The evidence draw supplies its own previously frozen seal and
/// record digest. Rebuild the result from disk, including the registered sample.
/// Return the verified labels even for a shelved regime. This checks lineage
/// only. It grants neither promotion nor a purpose under the rights policy.
pub fn admit(
    root: &Path,
    dir: &Path,
    seal: [u8; 32],
    pinned: Option<[u8; 32]>,
    draw: Date,
) -> Result<String> {
    let missing = || {
        Refusal::new(
            Rule::LineageAuditMissing,
            format!(
                "corpus {} b3:{} has no verified timely lineage audit",
                root.display(),
                hex(&seal)
            ),
            "run the registered G-DATA-03 audit and cite its record",
        )
    };
    Date::new(draw.year, draw.month, draw.day).map_err(|_| missing())?;
    let text = read(dir, "audit.tsv").map_err(|_| missing())?;
    if Some(b3(text.as_bytes())) != pinned
        || text.lines().nth(2) != Some(format!("seal\tb3:{}", hex(&seal)).as_str())
    {
        return Err(missing());
    }
    let date = text
        .lines()
        .nth(1)
        .and_then(|line| line.strip_prefix("date\t"))
        .and_then(|s| Date::parse(s).ok())
        .ok_or_else(missing)?;
    if date > draw || evaluate(root, dir, date, true).map_err(|_| missing())? != text {
        return Err(missing());
    }
    if text.lines().any(|line| {
        line.starts_with("dataset\t") && line.split('\t').nth(2) == Some("T-QUARANTINE")
    }) {
        return Err(Refusal::new(
            Rule::QuarantinePlacement,
            "lineage audit quarantined a dataset",
            "Keep the dataset out of ER-E1 and resolve upstream terms with the rights reviewers.",
        ));
    }
    Ok(text)
}
