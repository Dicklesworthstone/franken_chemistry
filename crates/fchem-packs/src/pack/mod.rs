//! Pack ids (NL-02), pack kinds and roles, and the composite manifest the seal binds (plan §32.7, §32.8, §32.11).
//!
//! On disk a pack is a directory `<partition>/<pack_id>/` holding its parts and a `COMPOSITE` file. `COMPOSITE` lists
//! every part (the compiled pack, the TSV manifest and source, the `fchem.sidecar.v1`, and the mandatory semantic
//! extensions: `rights_ext` always, `uncertainty_ext`, `protocol_ext`, `provenance_ext` when present) with its schema,
//! whether it is mandatory, and its BLAKE3 digest. The composite digest is computed over the header and the digests of
//! the part bytes as they are on disk, so any byte change in any part, the tier in `rights_ext` included, changes it.

pub mod compat;
pub(crate) mod compiled;
pub mod composite;
pub mod computed;
pub mod units;

use crate::licence::LicenseTier;
use crate::refusal::{Refusal, Result, Rule};
use fchem_claim::origin::OriginClass;
use std::collections::BTreeSet;
use std::fmt;

/// A FrankenChemistry pack id: `fchem-<family>-<slug>[-r<n>]`, ASCII `[A-Za-z0-9._-]`, at most 128 bytes (NL-02).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackId(String);

impl PackId {
    pub const MAX_BYTES: usize = 128;

    pub fn parse(text: &str) -> Result<Self> {
        let refuse = |why: &str| {
            Err(Refusal::new(
                Rule::PackId,
                format!("pack id {text:?}: {why}"),
                "name the pack fchem-<family>-<slug>[-r<n>] in ASCII [A-Za-z0-9._-], at most 128 bytes",
            ))
        };
        if text.len() > Self::MAX_BYTES {
            return refuse("longer than 128 bytes");
        }
        if !text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return refuse("characters outside [A-Za-z0-9._-]");
        }
        let Some(rest) = text.strip_prefix("fchem-") else {
            return refuse("does not start with fchem- (NL-02)");
        };
        let Some((family, slug)) = rest.split_once('-') else {
            return refuse("no slug after the family");
        };
        if family.is_empty()
            || !family
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            return refuse("family is not lower-case alphanumeric");
        }
        let id = Self(text.to_owned());
        if slug.is_empty() || id.base_slug().is_empty() {
            return refuse("empty slug");
        }
        Ok(id)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn family(&self) -> &str {
        self.0["fchem-".len()..].split('-').next().unwrap_or("")
    }

    /// `Some(n)` for a `-r<n>` revision suffix with `n >= 1` and no leading zero.
    pub fn revision(&self) -> Option<u32> {
        let (_, tail) = self.0.rsplit_once("-r")?;
        if tail.is_empty() || tail.starts_with('0') || !tail.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        tail.parse().ok().filter(|&n| n >= 1)
    }

    /// The id without its revision suffix.
    pub fn base(&self) -> &str {
        match self.revision() {
            Some(n) => &self.0[..self.0.len() - format!("-r{n}").len()],
            None => &self.0,
        }
    }

    fn base_slug(&self) -> &str {
        let base = self.base();
        base.split_once('-')
            .and_then(|(_, r)| r.split_once('-'))
            .map_or("", |(_, slug)| slug)
    }
}

impl fmt::Display for PackId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Refuse a supersede revision without a `supersedes` link to an earlier id of the same base (§32.8 append-only).
pub fn check_lineage(id: &PackId, supersedes: Option<&PackId>) -> Result<()> {
    let refuse = |why: String| {
        Err(Refusal::new(
            Rule::AppendOnly,
            why,
            "a correction is a new pack id, or a -r<n> revision whose supersedes link names the pack it replaces",
        ))
    };
    match (id.revision(), supersedes) {
        (None, None) => Ok(()),
        (Some(n), None) => refuse(format!("{id} is revision {n} but names no supersedes link")),
        (None, Some(old)) => refuse(format!(
            "{id} supersedes {old} but carries no -r<n> revision"
        )),
        (Some(n), Some(old)) => {
            let older = old.revision().unwrap_or(0);
            if old.base() != id.base() || older >= n {
                refuse(format!(
                    "{id} cannot supersede {old}: different base or not an earlier revision"
                ))
            } else {
                Ok(())
            }
        }
    }
}

/// The FrankenSim pack family (§32.1). Only `material-tsv-v1` is emitted at M0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PackKind {
    MaterialTsvV1,
    InterfaceTsvV1,
    ConstitutiveV1,
}

impl PackKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MaterialTsvV1 => "material-tsv-v1",
            Self::InterfaceTsvV1 => "interface-tsv-v1",
            Self::ConstitutiveV1 => "constitutive-v1",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::MaterialTsvV1,
            Self::InterfaceTsvV1,
            Self::ConstitutiveV1,
        ]
        .into_iter()
        .find(|k| k.as_str() == text)
    }
}

/// The transformation role bound in the seal (§32.4, §36.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PackRole {
    /// Measured or measured-derived observations.
    Observation,
    /// Evaluated reference data.
    Reference,
    /// A calibrated constitutive card (`data/chemdb/models/` only).
    CalibratedModel,
    /// A role-bound latent-state inference (`data/inferred/` only; §32.4, §36.8, BD-557.04).
    LatentState,
}

impl PackRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Observation => "observation",
            Self::Reference => "reference",
            Self::CalibratedModel => "calibrated-model",
            Self::LatentState => "latent-state",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::Observation,
            Self::Reference,
            Self::CalibratedModel,
            Self::LatentState,
        ]
        .into_iter()
        .find(|r| r.as_str() == text)
    }
}

/// `fchem_claim::origin::OriginClass` from its display name.
pub fn parse_origin(text: &str) -> Option<OriginClass> {
    [
        OriginClass::Computed,
        OriginClass::Calibrated,
        OriginClass::Measured,
    ]
    .into_iter()
    .find(|o| o.as_str() == text)
}

/// One part of a composite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// `compiled`, `manifest`, `source`, `sidecar`, `rights_ext`, `uncertainty_ext`, `protocol_ext`, `provenance_ext`.
    pub name: String,
    pub file: String,
    pub schema: String,
    pub mandatory: bool,
    pub digest: [u8; 32],
}

/// The parts every pack carries; a composite missing one is malformed.
pub const REQUIRED_PARTS: [&str; 5] = ["compiled", "manifest", "rights_ext", "sidecar", "source"];
/// The semantic extensions §32.11 names.
pub const EXTENSIONS: [&str; 4] = [
    "protocol_ext",
    "provenance_ext",
    "rights_ext",
    "uncertainty_ext",
];

/// The `COMPOSITE` file (§32.11 `CompositeManifest`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompositeManifest {
    pub pack_id: PackId,
    pub kind: PackKind,
    pub origin: OriginClass,
    pub role: PackRole,
    pub wire_version: u32,
    /// fs-matdb's content hash of the compiled pack (the §32.5 "compiled content hash").
    pub compiled_hash: [u8; 32],
    pub supersedes: Option<PackId>,
    pub consumer: String,
    /// Sorted by name.
    pub parts: Vec<Part>,
}

pub const COMPOSITE_FILE: &str = "COMPOSITE";
const COMPOSITE_SCHEMA: &str = "fchem.composite-manifest.v1";
const COMPOSITE_DOMAIN: &str = "org.franken-chemistry.packs.composite.v1";

pub(crate) fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn parse_hex32(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

pub(crate) fn b3(bytes: &[u8]) -> [u8; 32] {
    *fs_blake3::hash_bytes(bytes).as_bytes()
}

/// Length-prefixed canonical framing for digests.
pub(crate) fn frame(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(bytes);
}

impl CompositeManifest {
    /// Canonical text. Parts are written in name order.
    pub fn encode(&self) -> String {
        let mut out = format!(
            "{COMPOSITE_SCHEMA}\npack_id\t{}\nkind\t{}\norigin\t{}\nrole\t{}\nwire_version\t{}\ncompiled_hash\t{}\n\
             supersedes\t{}\nconsumer\t{}\n",
            self.pack_id,
            self.kind.as_str(),
            self.origin.as_str(),
            self.role.as_str(),
            self.wire_version,
            hex(&self.compiled_hash),
            self.supersedes.as_ref().map_or("-", PackId::as_str),
            self.consumer,
        );
        for p in &self.parts {
            out.push_str(&format!(
                "part\t{}\t{}\t{}\t{}\tb3:{}\n",
                p.name,
                p.file,
                p.schema,
                if p.mandatory { "mandatory" } else { "optional" },
                hex(&p.digest)
            ));
        }
        out
    }

    /// Parse canonical text; refuses anything whose re-encoding differs.
    pub fn parse(text: &str) -> Result<Self> {
        let bad = |why: &str| {
            Refusal::new(
                Rule::CorpusLayout,
                format!("COMPOSITE: {why}"),
                "regenerate the pack with fchem-pack emit; never edit COMPOSITE by hand",
            )
        };
        let mut lines = text.lines();
        if lines.next() != Some(COMPOSITE_SCHEMA) {
            return Err(bad("wrong schema line"));
        }
        let mut field = |name: &str| -> Result<String> {
            let line = lines.next().ok_or_else(|| bad("truncated"))?;
            line.strip_prefix(name)
                .and_then(|r| r.strip_prefix('\t'))
                .map(str::to_owned)
                .ok_or_else(|| bad(&format!("expected {name}")))
        };
        let pack_id = PackId::parse(&field("pack_id")?)?;
        let kind = PackKind::parse(&field("kind")?).ok_or_else(|| bad("unknown kind"))?;
        let origin = parse_origin(&field("origin")?).ok_or_else(|| bad("unknown origin"))?;
        let role = PackRole::parse(&field("role")?).ok_or_else(|| bad("unknown role"))?;
        let wire_version = field("wire_version")?
            .parse()
            .map_err(|_| bad("wire_version"))?;
        let compiled_hash =
            parse_hex32(&field("compiled_hash")?).ok_or_else(|| bad("compiled_hash"))?;
        let supersedes = match field("supersedes")?.as_str() {
            "-" => None,
            id => Some(PackId::parse(id)?),
        };
        let consumer = field("consumer")?;
        let mut parts = Vec::new();
        for line in lines {
            let cells: Vec<&str> = line.split('\t').collect();
            let [tag, name, file, schema, flag, digest] = cells[..] else {
                return Err(bad("malformed part line"));
            };
            if tag != "part" || !matches!(flag, "mandatory" | "optional") {
                return Err(bad("malformed part line"));
            }
            let digest = digest
                .strip_prefix("b3:")
                .and_then(parse_hex32)
                .ok_or_else(|| bad("part digest"))?;
            if file.contains('/')
                || file.contains('\\')
                || file.starts_with('.')
                || file == COMPOSITE_FILE
            {
                return Err(bad(
                    "part file must be a plain file name in the pack directory",
                ));
            }
            parts.push(Part {
                name: name.to_owned(),
                file: file.to_owned(),
                schema: schema.to_owned(),
                mandatory: flag == "mandatory",
                digest,
            });
        }
        let names: BTreeSet<&str> = parts.iter().map(|p| p.name.as_str()).collect();
        if names.len() != parts.len() {
            return Err(bad("duplicate part"));
        }
        let required_parts: &[&str] = match kind {
            PackKind::MaterialTsvV1 => &REQUIRED_PARTS,
            PackKind::InterfaceTsvV1 => &[
                "compiled",
                "interface",
                "manifest",
                "rights_ext",
                "sidecar",
                "source",
            ],
            PackKind::ConstitutiveV1 => &[
                "compiled",
                "manifest",
                "models",
                "rights_ext",
                "sidecar",
            ],
        };
        for required in required_parts {
            if !names.contains(required) {
                return Err(bad(&format!("missing part {required}")));
            }
        }
        let manifest = Self {
            pack_id,
            kind,
            origin,
            role,
            wire_version,
            compiled_hash,
            supersedes,
            consumer,
            parts,
        };
        if manifest.encode() != text {
            return Err(bad("not in canonical form"));
        }
        Ok(manifest)
    }

    pub fn part(&self, name: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.name == name)
    }

    /// The composite digest over the header and the given per-part digests (in `parts` order).
    pub fn digest_with(&self, part_digests: &[[u8; 32]]) -> [u8; 32] {
        let mut payload = Vec::new();
        for field in [
            self.pack_id.as_str(),
            self.kind.as_str(),
            self.origin.as_str(),
            self.role.as_str(),
            &self.wire_version.to_string(),
            &hex(&self.compiled_hash),
            self.supersedes.as_ref().map_or("-", PackId::as_str),
            &self.consumer,
        ] {
            frame(&mut payload, field.as_bytes());
        }
        for (part, digest) in self.parts.iter().zip(part_digests) {
            frame(&mut payload, part.name.as_bytes());
            frame(&mut payload, part.schema.as_bytes());
            frame(&mut payload, &[u8::from(part.mandatory)]);
            frame(&mut payload, digest);
        }
        *fs_blake3::hash_domain(COMPOSITE_DOMAIN, &payload).as_bytes()
    }
}

/// The `fchem.sidecar.v1` part (§32.7, NL-08): origin, role, wire version, consumer, input selection.
pub fn sidecar_text(
    origin: OriginClass,
    role: PackRole,
    wire_version: u32,
    consumer: &str,
) -> String {
    format!(
        "fchem.sidecar.v1\norigin\t{}\nrole\t{}\nwire_version\t{wire_version}\nconsumer\t{consumer}\ninput_selection\t-\n",
        origin.as_str(),
        role.as_str()
    )
}

/// The role a sidecar names: a corpus pack role, or a computed transient pack (NL-08; `ledger/computed` only).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidecarRole {
    Pack(PackRole),
    ComputedTransient,
}

impl SidecarRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pack(role) => role.as_str(),
            Self::ComputedTransient => "computed-transient",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        if text == Self::ComputedTransient.as_str() {
            Some(Self::ComputedTransient)
        } else {
            PackRole::parse(text).map(Self::Pack)
        }
    }
}

/// A parsed `fchem.sidecar.v1` (§32.7, NL-08): origin, role, wire version, consumer and input selection. A corpus
/// pack's input selection is `-`; a computed transient pack's is `run:b3:<hex64>`, then `;input:b3:<hex64>` per input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sidecar {
    pub origin: OriginClass,
    pub role: SidecarRole,
    pub wire_version: u32,
    pub consumer: String,
    pub input_selection: String,
}

impl Sidecar {
    pub const SCHEMA: &'static str = "fchem.sidecar.v1";

    /// Canonical text; for a corpus pack it is byte-equal to [`sidecar_text`].
    pub fn encode(&self) -> String {
        format!(
            "{}\norigin\t{}\nrole\t{}\nwire_version\t{}\nconsumer\t{}\ninput_selection\t{}\n",
            Self::SCHEMA,
            self.origin.as_str(),
            self.role.as_str(),
            self.wire_version,
            self.consumer,
            self.input_selection
        )
    }

    /// Parse canonical text; refuses anything whose re-encoding differs (`Rule::Sidecar`).
    pub fn parse(text: &str) -> Result<Self> {
        let bad = |why: &str| {
            Refusal::new(
                Rule::Sidecar,
                format!("fchem.sidecar.v1: {why}"),
                "regenerate the sidecar with the pack (fchem-pack emit, or the computed-pack writer)",
            )
        };
        let mut lines = text.lines();
        if lines.next() != Some(Self::SCHEMA) {
            return Err(bad("wrong schema line"));
        }
        let mut field = |name: &str| -> Result<String> {
            lines
                .next()
                .and_then(|l| l.strip_prefix(name))
                .and_then(|r| r.strip_prefix('\t'))
                .map(str::to_owned)
                .ok_or_else(|| bad(&format!("expected {name}")))
        };
        let origin = parse_origin(&field("origin")?).ok_or_else(|| bad("unknown origin"))?;
        let role = SidecarRole::parse(&field("role")?).ok_or_else(|| bad("unknown role"))?;
        let wire_version = field("wire_version")?
            .parse()
            .map_err(|_| bad("wire_version"))?;
        let sidecar = Self {
            origin,
            role,
            wire_version,
            consumer: field("consumer")?,
            input_selection: field("input_selection")?,
        };
        if sidecar.encode() != text {
            return Err(bad("not in canonical form"));
        }
        Ok(sidecar)
    }

    /// The run receipt the input selection names first (`run:b3:<hex64>`), if any.
    pub fn run(&self) -> Option<[u8; 32]> {
        self.input_selection
            .split(';')
            .next()
            .and_then(|first| first.strip_prefix("run:b3:"))
            .and_then(parse_hex32)
    }
}

/// The `fchem.rights-ext.v1` part: the tier, the verbatim licence, the map digest and how the string resolved. The
/// tier is placement only (§33.2); this extension grants no purpose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightsExt {
    pub tier: LicenseTier,
    pub licence: String,
    pub licence_map: Option<[u8; 32]>,
    pub resolution: String,
}

impl RightsExt {
    pub const SCHEMA: &'static str = "fchem.rights-ext.v1";

    pub fn encode(&self) -> String {
        format!(
            "{}\ntier\t{}\nlicence\t{}\nlicence_map\t{}\nresolution\t{}\n",
            Self::SCHEMA,
            self.tier,
            self.licence,
            self.licence_map
                .map_or("-".to_owned(), |d| format!("b3:{}", hex(&d))),
            self.resolution
        )
    }

    pub fn parse(text: &str) -> Result<Self> {
        let bad = || {
            Refusal::new(
                Rule::ExtensionMissing,
                "rights_ext is malformed",
                "regenerate the pack with fchem-pack emit",
            )
        };
        let mut lines = text.lines();
        if lines.next() != Some(Self::SCHEMA) {
            return Err(bad());
        }
        let mut field = |name: &str| {
            lines
                .next()
                .and_then(|l| l.strip_prefix(name))
                .and_then(|r| r.strip_prefix('\t'))
                .map(str::to_owned)
                .ok_or_else(bad)
        };
        let tier = crate::licence::parse_tier(&field("tier")?).ok_or_else(bad)?;
        let licence = field("licence")?;
        let licence_map = match field("licence_map")?.as_str() {
            "-" => None,
            d => Some(
                d.strip_prefix("b3:")
                    .and_then(parse_hex32)
                    .ok_or_else(bad)?,
            ),
        };
        let ext = Self {
            tier,
            licence,
            licence_map,
            resolution: field("resolution")?,
        };
        if ext.encode() != text {
            return Err(bad());
        }
        Ok(ext)
    }
}
