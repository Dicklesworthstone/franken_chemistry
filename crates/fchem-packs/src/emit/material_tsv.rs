//! `material-tsv-v1` reader and writer (plan §32.1, §32.7 items 1–2, §32.10 OPEN-DATA-10 default).
//!
//! The reader admits the subset the seed-v1 Tg packs use: manifests v1–v3 with one `material-tsv-v1` source, and the
//! source records `observation`, `scalar`, `uncertainty` and `validity`. Any other record refuses
//! `FCHEM-DATA-EMIT-FAMILY-LIMIT`; a malformed field refuses `FCHEM-DATA-EMIT-GRAMMAR`. Values and validity bounds
//! are converted to coherent SI by [`crate::pack::units`] and admitted through fs-matdb's public constructors
//! (`ClaimSet`, `NormalizedPack::new`). The reader is not FrankenSim's xtask: semantic quantity kinds and
//! normalization receipts are not reproduced, so a pack it reads is `parity-unverified` (G-DATA-05 stays red).
//!
//! The writer emits the lowest manifest version that carries the content (v1) in coherent SI, observations and claims
//! in an order fixed by their content (never by hashes), so emit → read → emit is byte-identical.

use crate::pack::{b3, frame, units};
use crate::refusal::{Refusal, Result, Rule};
use fs_blake3::ContentHash;
use fs_evidence::ValidityDomain;
use fs_matdb::{
    ClaimSet, InterpolationPolicy, NormalizedPack, ObservationDataset, ObservationId,
    PropertyClaim, PropertyKey, PropertyValue, Provenance, UncertaintyModel,
};
use fs_qty::{Dims, QuantitySpec};
use std::collections::BTreeMap;
use std::path::Path;

/// The compiler identity this reader records in every pack it admits.
pub const READER_COMPILER_ID: &str = "fchem-packs-material-tsv-v1-reader/1";
const ENVELOPE_DOMAIN: &str = "org.franken-chemistry.packs.tsv-envelope.v1";
pub const MANIFEST_FILE: &str = "manifest.tsv";
pub const SOURCE_FILE: &str = "properties.tsv";
const PROFILE: &str = "material-tsv-v1";

/// The manifest fields that are not in the compiled pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackHeader {
    pub pack_id: String,
    pub citation: String,
    pub licence: String,
    pub redistribution_terms: String,
}

/// A material pack: its manifest header and the compiled fs-matdb pack.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialPack {
    pub header: PackHeader,
    pub pack: NormalizedPack,
}

/// TSV files by name (the manifest and its sources).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TsvFiles {
    pub files: BTreeMap<String, Vec<u8>>,
}

impl TsvFiles {
    /// BLAKE3 over every file, framed by name: the envelope digest.
    pub fn envelope(&self) -> ContentHash {
        let mut payload = Vec::new();
        for (name, bytes) in &self.files {
            frame(&mut payload, name.as_bytes());
            frame(&mut payload, bytes);
        }
        fs_blake3::hash_domain(ENVELOPE_DOMAIN, &payload)
    }
}

fn grammar(where_: &str, why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        format!("{where_}: {}", why.into()),
        "correct the named field or row to FrankenSim's TSV grammar for the pack family",
    )
}

fn family(where_: &str, why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::EmitFamilyLimit,
        format!("{where_}: {}", why.into()),
        "use a family or manifest version that carries this content (BD-127), or drop the record",
    )
}

pub(crate) fn text<'a>(bytes: &'a [u8], name: &str) -> Result<&'a str> {
    std::str::from_utf8(bytes).map_err(|_| grammar(name, "not UTF-8"))
}

pub(crate) fn identifier(raw: &str, where_: &str) -> Result<String> {
    if raw.is_empty()
        || raw.len() > 128
        || !raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(grammar(where_, format!("{raw:?} is not an identifier")));
    }
    Ok(raw.to_owned())
}

fn field_text(raw: &str, where_: &str) -> Result<String> {
    if raw.chars().any(char::is_control) {
        return Err(grammar(where_, "control character in a text field"));
    }
    Ok(raw.to_owned())
}

/// Read the manifest and the sources it declares from a pack directory.
pub fn read_dir(dir: &Path) -> Result<TsvFiles> {
    let manifest =
        std::fs::read(dir.join(MANIFEST_FILE)).map_err(|e| Refusal::io("read manifest.tsv", &e))?;
    let mut files = BTreeMap::new();
    for line in text(&manifest, MANIFEST_FILE)?.lines() {
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.first() == Some(&"source") && cells.len() == 4 {
            let name = identifier(cells[2], "manifest source file")?;
            let bytes =
                std::fs::read(dir.join(&name)).map_err(|e| Refusal::io("read source", &e))?;
            files.insert(name, bytes);
        }
    }
    files.insert(MANIFEST_FILE.to_owned(), manifest);
    Ok(TsvFiles { files })
}

/// A parsed manifest with its one source.
pub(crate) struct Manifest {
    pub(crate) pack_id: String,
    pub(crate) terms: String,
    pub(crate) citation: String,
    pub(crate) licence: String,
    pub(crate) source: String,
    pub(crate) properties: BTreeMap<String, String>,
    pub(crate) axes: BTreeMap<String, String>,
}

impl Manifest {
    pub(crate) fn header(&self) -> PackHeader {
        PackHeader {
            pack_id: self.pack_id.clone(),
            citation: self.citation.clone(),
            licence: self.licence.clone(),
            redistribution_terms: self.terms.clone(),
        }
    }
}

fn set_once(slot: &mut Option<String>, value: String, what: &str) -> Result<()> {
    if slot.replace(value).is_some() {
        return Err(grammar(MANIFEST_FILE, format!("duplicate {what}")));
    }
    Ok(())
}

/// Parse a manifest whose one source has the profile `profile`.
pub(crate) fn parse_manifest(bytes: &[u8], profile: &str) -> Result<Manifest> {
    let mut lines = text(bytes, MANIFEST_FILE)?.lines();
    let version = match lines.next() {
        Some("frankensim.matdb-manifest.v1") => 1,
        Some("frankensim.matdb-manifest.v2") => 2,
        Some("frankensim.matdb-manifest.v3") => 3,
        other => {
            return Err(family(
                MANIFEST_FILE,
                format!("manifest header {other:?} outside v1–v3"),
            ));
        }
    };
    let (mut pack_id, mut terms, mut citation, mut licence, mut source) =
        (None, None, None, None, None);
    let (mut properties, mut axes) = (BTreeMap::new(), BTreeMap::new());
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let want = |n: usize| {
            if f.len() == n {
                Ok(())
            } else {
                Err(grammar(
                    MANIFEST_FILE,
                    format!("{:?} record needs {n} fields", f[0]),
                ))
            }
        };
        match f[0] {
            "pack_id" => {
                want(2)?;
                set_once(&mut pack_id, field_text(f[1], "pack_id")?, "pack_id")?;
            }
            "redistribution" => {
                want(3)?;
                if f[1] != "permitted" {
                    return Err(grammar(
                        MANIFEST_FILE,
                        "redistribution must be `permitted <terms>`",
                    ));
                }
                set_once(&mut terms, field_text(f[2], "terms")?, "redistribution")?;
            }
            "citation" => {
                want(2)?;
                set_once(&mut citation, field_text(f[1], "citation")?, "citation")?;
            }
            "license" => {
                want(2)?;
                set_once(&mut licence, field_text(f[1], "license")?, "license")?;
            }
            "source" => {
                want(4)?;
                if f[3] != profile {
                    return Err(family(MANIFEST_FILE, format!("source profile {:?}", f[3])));
                }
                if source.is_some() {
                    return Err(family(MANIFEST_FILE, "more than one source"));
                }
                identifier(f[1], "source id")?;
                source = Some(identifier(f[2], "source file")?);
            }
            "property" if version >= 2 => {
                want(4)?;
                let target = identifier(f[2], "target property")?;
                if properties
                    .insert(identifier(f[1], "source property")?, target)
                    .is_some()
                {
                    return Err(grammar(MANIFEST_FILE, "duplicate property mapping"));
                }
            }
            "axis" if version >= 2 => {
                want(if version >= 3 { 4 } else { 3 })?;
                let target = identifier(f[2], "target axis")?;
                if axes
                    .insert(identifier(f[1], "source axis")?, target)
                    .is_some()
                {
                    return Err(grammar(MANIFEST_FILE, "duplicate axis mapping"));
                }
            }
            other => {
                return Err(family(
                    MANIFEST_FILE,
                    format!("record {other:?} outside the M0 subset"),
                ));
            }
        }
    }
    let need = |v: Option<String>, what: &str| {
        v.ok_or_else(|| grammar(MANIFEST_FILE, format!("missing {what}")))
    };
    let pack_id = need(pack_id, "pack_id")?;
    let terms = need(terms, "redistribution")?;
    let citation = need(citation, "citation")?;
    let licence = need(licence, "license")?;
    for (v, what) in [
        (&pack_id, "pack_id"),
        (&terms, "terms"),
        (&citation, "citation"),
        (&licence, "license"),
    ] {
        if v.trim().is_empty() {
            return Err(grammar(MANIFEST_FILE, format!("blank {what}")));
        }
    }
    Ok(Manifest {
        pack_id,
        terms,
        citation,
        licence,
        source: need(source, "source")?,
        properties,
        axes,
    })
}

struct RawClaim {
    observations: Vec<String>,
    property: String,
    number: String,
    unit: String,
    interpolation: InterpolationPolicy,
}

/// Read a pack from its TSV files.
pub fn read(files: &TsvFiles) -> Result<MaterialPack> {
    let manifest_bytes = files
        .files
        .get(MANIFEST_FILE)
        .ok_or_else(|| grammar(MANIFEST_FILE, "missing"))?;
    let m = parse_manifest(manifest_bytes, PROFILE)?;
    if files.files.len() != 2 {
        return Err(grammar(
            "pack",
            "files other than the manifest and its one source",
        ));
    }
    let source_bytes = files
        .files
        .get(&m.source)
        .ok_or_else(|| grammar(&m.source, "declared source file missing"))?;
    let source_hash = fs_blake3::hash_bytes(source_bytes);
    let mut lines = text(source_bytes, &m.source)?.lines();
    if lines.next() != Some("frankensim.matdb-source.v1") {
        return Err(family(
            &m.source,
            "source header is not frankensim.matdb-source.v1",
        ));
    }
    let mut observations: BTreeMap<String, (String, String, String)> = BTreeMap::new();
    let mut claims: BTreeMap<String, RawClaim> = BTreeMap::new();
    let mut uncertainties: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut validities: BTreeMap<String, BTreeMap<String, (String, String, String)>> =
        BTreeMap::new();
    for (n, line) in lines.enumerate() {
        let at = format!("{}:{}", m.source, n + 2);
        let f: Vec<&str> = line.split('\t').collect();
        let want = |k: usize| {
            if f.len() == k {
                Ok(())
            } else {
                Err(grammar(&at, format!("{:?} record needs {k} fields", f[0])))
            }
        };
        match f[0] {
            "observation" => {
                want(5)?;
                let entry = (
                    field_text(f[2], &at)?,
                    field_text(f[3], &at)?,
                    field_text(f[4], &at)?,
                );
                if entry.0.trim().is_empty() || entry.1.trim().is_empty() {
                    return Err(grammar(&at, "blank specimen or method"));
                }
                if observations.insert(identifier(f[1], &at)?, entry).is_some() {
                    return Err(grammar(&at, "duplicate observation id"));
                }
            }
            "scalar" => {
                want(7)?;
                let mut obs = f[2]
                    .split(',')
                    .map(|o| identifier(o, &at))
                    .collect::<Result<Vec<_>>>()?;
                obs.sort();
                obs.dedup();
                let interpolation = match f[6] {
                    "linear" => InterpolationPolicy::LinearInside,
                    "constant" => InterpolationPolicy::ConstantWithinValidity,
                    "tabulated" => InterpolationPolicy::TabulatedOnly,
                    other => return Err(grammar(&at, format!("interpolation {other:?}"))),
                };
                let claim = RawClaim {
                    observations: obs,
                    property: identifier(f[3], &at)?,
                    number: f[4].to_owned(),
                    unit: f[5].to_owned(),
                    interpolation,
                };
                if claims.insert(identifier(f[1], &at)?, claim).is_some() {
                    return Err(grammar(&at, "duplicate claim id"));
                }
            }
            "uncertainty" => {
                want(7)?;
                let fields = f[2..].iter().map(|s| (*s).to_owned()).collect();
                if uncertainties
                    .insert(identifier(f[1], &at)?, fields)
                    .is_some()
                {
                    return Err(grammar(&at, "duplicate uncertainty"));
                }
            }
            "validity" => {
                want(6)?;
                let entry = (f[3].to_owned(), f[4].to_owned(), f[5].to_owned());
                let axis = identifier(f[2], &at)?;
                // A claim has one interval per final axis. Resolve the name once
                // here, before aliases can overwrite a bound in ValidityDomain.
                let target = m.axes.get(&axis).cloned().unwrap_or(axis);
                if validities
                    .entry(identifier(f[1], &at)?)
                    .or_default()
                    .insert(target, entry)
                    .is_some()
                {
                    return Err(grammar(&at, "duplicate validity axis"));
                }
            }
            other => {
                return Err(family(
                    &at,
                    format!("record {other:?} outside the M0 subset"),
                ));
            }
        }
    }
    for id in uncertainties.keys().chain(validities.keys()) {
        if !claims.contains_key(id) {
            return Err(grammar(
                &m.source,
                format!("record for unknown claim {id:?}"),
            ));
        }
    }

    let provenance = Provenance {
        source: m.citation.clone(),
        license: m.licence.clone(),
        artifact: Some(source_hash),
    };
    let matdb = |e: fs_matdb::MatDbError| grammar(&m.source, format!("fs-matdb refused: {e:?}"));
    let mut set = ClaimSet::new();
    let mut obs_ids: BTreeMap<&str, ObservationId> = BTreeMap::new();
    for (id, (specimen, method, caveats)) in &observations {
        let oid = set
            .register_observation(ObservationDataset {
                specimen: specimen.clone(),
                method: method.clone(),
                artifact: source_hash,
                caveats: caveats.clone(),
                provenance: provenance.clone(),
            })
            .map_err(matdb)?;
        obs_ids.insert(id, oid);
    }
    for (id, raw) in &claims {
        let at = format!("{}:claim:{id}", m.source);
        let (value, dims) = units::to_si(&raw.number, &raw.unit)?;
        let mut validity = ValidityDomain::unconstrained();
        for (axis, (lo, hi, unit)) in validities.get(id).into_iter().flatten() {
            let (lo, lo_dims) = units::to_si(lo, unit)?;
            let (hi, _) = units::to_si(hi, unit)?;
            if lo > hi {
                return Err(grammar(
                    &at,
                    format!("validity {axis} lower bound exceeds upper"),
                ));
            }
            validity =
                validity.with_quantity(axis.as_str(), QuantitySpec::dimensional(lo_dims), lo, hi);
        }
        let u = uncertainties
            .get(id)
            .ok_or_else(|| grammar(&at, "no uncertainty record"))?;
        let uncertainty = read_uncertainty(u, dims, &at)?;
        let mut observations = raw
            .observations
            .iter()
            .map(|o| {
                obs_ids
                    .get(o.as_str())
                    .copied()
                    .ok_or_else(|| grammar(&at, format!("unknown observation {o:?}")))
            })
            .collect::<Result<Vec<_>>>()?;
        // NormalizedPack::new requires claim.observations to be strictly increasing and deduplicated
        // in content-addressed ObservationId order, which does not follow TSV identifier order and
        // collapses duplicate-content aliases to one ObservationId.
        observations.sort();
        observations.dedup();
        let name = m.properties.get(&raw.property).unwrap_or(&raw.property);
        set.insert_claim(PropertyClaim {
            key: PropertyKey::new(name.as_str(), dims),
            value: PropertyValue::Scalar { value, dims },
            validity,
            uncertainty,
            interpolation: raw.interpolation,
            observations,
            provenance: provenance.clone(),
        })
        .map_err(matdb)?;
    }
    let pack = NormalizedPack::new(
        m.pack_id.clone(),
        READER_COMPILER_ID,
        files.envelope(),
        m.terms.clone(),
        set,
        Vec::new(),
        Vec::new(),
    )
    .map_err(|e| grammar(&m.source, format!("NormalizedPack::new refused: {e:?}")))?;
    Ok(MaterialPack {
        header: PackHeader {
            pack_id: m.pack_id,
            citation: m.citation,
            licence: m.licence,
            redistribution_terms: m.terms,
        },
        pack,
    })
}

fn read_uncertainty(f: &[String], dims: Dims, at: &str) -> Result<UncertaintyModel> {
    let dimensionless = |n: &str, u: &str| -> Result<f64> {
        let (v, d) = units::to_si(n, u)?;
        if d != Dims::NONE {
            return Err(grammar(
                at,
                "confidence and relative uncertainty are dimensionless",
            ));
        }
        Ok(v)
    };
    match f[0].as_str() {
        "unstated" if f[1..].iter().all(|x| x == "-") => Ok(UncertaintyModel::Unstated),
        "absolute" => {
            let (half_width, d) = units::to_si(&f[1], &f[2])?;
            if d != dims {
                return Err(grammar(
                    at,
                    "absolute uncertainty dimensions disagree with the value",
                ));
            }
            Ok(UncertaintyModel::HalfWidth {
                half_width,
                confidence: dimensionless(&f[3], &f[4])?,
            })
        }
        "relative" => Ok(UncertaintyModel::RelativeHalfWidth {
            fraction: dimensionless(&f[1], &f[2])?,
            confidence: dimensionless(&f[3], &f[4])?,
        }),
        other => Err(grammar(at, format!("uncertainty kind {other:?}"))),
    }
}

/// Shortest round-trip decimal for an f64 (`{:?}` is exact under `str::parse`).
pub(crate) fn number(value: f64) -> String {
    format!("{value:?}")
}

fn clean(raw: &str, where_: &str) -> Result<String> {
    field_text(raw, where_)
}

/// A v1 manifest with one source of the profile `profile`: the lowest version, for any family.
pub(crate) fn manifest_text(h: &PackHeader, source: &str, profile: &str) -> Result<String> {
    Ok(format!(
        "frankensim.matdb-manifest.v1\npack_id\t{}\nredistribution\tpermitted\t{}\ncitation\t{}\nlicense\t{}\n\
         source\tprimary\t{source}\t{profile}\n",
        clean(&h.pack_id, "pack_id")?,
        clean(&h.redistribution_terms, "terms")?,
        clean(&h.citation, "citation")?,
        clean(&h.licence, "licence")?,
    ))
}

/// Write a pack as `material-tsv-v1` TSV (manifest v1, one source, coherent SI).
pub fn write(pack: &MaterialPack) -> Result<TsvFiles> {
    if !pack.pack.joint_statistics().is_empty() || !pack.pack.normalizations().is_empty() {
        return Err(family(
            MANIFEST_FILE,
            "joint statistics or normalization receipts are not carried at M0",
        ));
    }
    let h = &pack.header;
    let manifest = manifest_text(h, SOURCE_FILE, PROFILE)?;
    let set = pack.pack.claims();
    // Observations in content order; ids obs-1.. in that order.
    let mut obs: Vec<(ObservationId, &ObservationDataset)> = set
        .observation_ids()
        .filter_map(|id| set.observation(id).map(|o| (id, o)))
        .collect();
    obs.sort_by(|a, b| {
        (&a.1.specimen, &a.1.method, &a.1.caveats).cmp(&(&b.1.specimen, &b.1.method, &b.1.caveats))
    });
    let mut obs_name: BTreeMap<ObservationId, String> = BTreeMap::new();
    let mut body = String::from("frankensim.matdb-source.v1\n");
    for (i, (id, o)) in obs.iter().enumerate() {
        if o.provenance.source != h.citation || o.provenance.license != h.licence {
            return Err(family(
                SOURCE_FILE,
                "an observation from another source; one source per pack at M0",
            ));
        }
        let name = format!("obs-{}", i + 1);
        body.push_str(&format!(
            "observation\t{name}\t{}\t{}\t{}\n",
            clean(&o.specimen, "specimen")?,
            clean(&o.method, "method")?,
            clean(&o.caveats, "caveats")?
        ));
        obs_name.insert(*id, name);
    }
    let mut rows: Vec<(String, String)> = Vec::new();
    for (_, c) in set.claims_ordered() {
        let PropertyValue::Scalar { value, dims } = c.value else {
            return Err(family(SOURCE_FILE, "only scalar claims are carried at M0"));
        };
        if c.provenance.source != h.citation || c.provenance.license != h.licence {
            return Err(family(
                SOURCE_FILE,
                "a claim from another source; one source per pack at M0",
            ));
        }
        let interp = match c.interpolation {
            InterpolationPolicy::LinearInside => "linear",
            InterpolationPolicy::ConstantWithinValidity => "constant",
            InterpolationPolicy::TabulatedOnly => "tabulated",
        };
        let mut names: Vec<&str> = c
            .observations
            .iter()
            .map(|o| {
                obs_name
                    .get(o)
                    .map(String::as_str)
                    .ok_or_else(|| grammar(SOURCE_FILE, "dangling observation"))
            })
            .collect::<Result<_>>()?;
        names.sort_unstable();
        let unit = units::tsv_unit(dims)?;
        let uncertainty = match c.uncertainty {
            UncertaintyModel::Unstated => "unstated\t-\t-\t-\t-".to_owned(),
            UncertaintyModel::HalfWidth {
                half_width,
                confidence,
            } => {
                format!(
                    "absolute\t{}\t{unit}\t{}\t1",
                    number(half_width),
                    number(confidence)
                )
            }
            UncertaintyModel::RelativeHalfWidth {
                fraction,
                confidence,
            } => {
                format!(
                    "relative\t{}\t1\t{}\t1",
                    number(fraction),
                    number(confidence)
                )
            }
        };
        if c.key != PropertyKey::new(c.key.name(), dims) {
            return Err(family(
                SOURCE_FILE,
                format!(
                    "property {:?} carries a quantity kind or tensor context",
                    c.key.name()
                ),
            ));
        }
        let mut rebuilt = ValidityDomain::unconstrained();
        for (axis, (lo, hi)) in c.validity.bounds() {
            if let Some(spec) = c.validity.axis_quantities().get(axis) {
                rebuilt = rebuilt.with_quantity(
                    axis.as_str(),
                    QuantitySpec::dimensional(spec.dims()),
                    *lo,
                    *hi,
                );
            }
        }
        if rebuilt != c.validity {
            return Err(family(
                SOURCE_FILE,
                "a validity axis is untyped or carries a quantity kind material-tsv-v1 v1 cannot write",
            ));
        }
        let mut validity = Vec::new();
        for (axis, (lo, hi)) in c.validity.bounds() {
            let spec = c.validity.axis_quantities().get(axis).ok_or_else(|| {
                grammar(
                    SOURCE_FILE,
                    format!("validity axis {axis:?} has no dimensions to write"),
                )
            })?;
            validity.push(format!(
                "{}\t{}\t{}\t{}",
                identifier(axis, SOURCE_FILE)?,
                number(*lo),
                number(*hi),
                units::tsv_unit(spec.dims())?
            ));
        }
        let key = identifier(c.key.name(), SOURCE_FILE)?;
        let sort_key = format!(
            "{key}\t{}\t{unit}\t{}\t{uncertainty}\t{}\t{interp}",
            number(value),
            names.join(","),
            validity.join("\t")
        );
        let mut text = format!(
            "scalar\t{{id}}\t{}\t{key}\t{}\t{unit}\t{interp}\nuncertainty\t{{id}}\t{uncertainty}\n",
            names.join(","),
            number(value)
        );
        for v in &validity {
            text.push_str(&format!("validity\t{{id}}\t{v}\n"));
        }
        rows.push((sort_key, text));
    }
    rows.sort();
    for pair in rows.windows(2) {
        if pair[0].0 == pair[1].0 {
            return Err(grammar(
                SOURCE_FILE,
                "two identical claims cannot be written distinctly",
            ));
        }
    }
    for (i, (_, text)) in rows.iter().enumerate() {
        body.push_str(&text.replace("{id}", &format!("claim-{}", i + 1)));
    }
    let mut files = BTreeMap::new();
    files.insert(MANIFEST_FILE.to_owned(), manifest.into_bytes());
    files.insert(SOURCE_FILE.to_owned(), body.into_bytes());
    Ok(TsvFiles { files })
}

/// BLAKE3 of the compiled bytes of a pack.
pub fn compiled_digest(pack: &NormalizedPack) -> [u8; 32] {
    b3(&pack.to_bytes())
}
