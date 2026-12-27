//! Destination-agnostic multi-family emitter, 5-destination G-DATA-16 placement, `UpstreamStaging`
//! (NL-03), and G-DATA-05 family parity (BD-127.01–.07; plan §32.1, §32.7, §32.8, §32.10, ADR-016.13,
//! OPEN-DATA-10 / ADR-127, OPEN-DATA-91, OPEN-OWN-03, UA-28).
//!
//! "One function produces a pack; a second places it. Destination never touches bytes" (§32.7).

use crate::emit::constitutive::{self, ConstitutivePackSpec, MODELS_FILE};
use crate::emit::interface_tsv::{self, INTERFACE_FILE, InterfacePackSpec};
use crate::emit::material_tsv::{self, MANIFEST_FILE, MaterialPack, SOURCE_FILE};
use crate::emit::place::{
    Destination as LocalDestination, PlacementCandidate, ProvenanceChain, check_place_eligibility,
};
use crate::emit::{
    CARD_FILE, COMPILED_FILE, Extension, RIGHTS_FILE, SIDECAR_FILE, WIRE_VERSION, write_new_dir,
};
use crate::import::{self, Parity, UpstreamLock};
use crate::licence::{self, LicenseTier};
use crate::lint;
use crate::lint::nl05::ProvenanceExt;
use crate::pack::{
    self, COMPOSITE_FILE, CompositeManifest, PackId, PackKind, PackRole, Part, RightsExt, b3, hex,
};
use crate::refusal::{Refusal, Result, Rule};
use crate::rights::types::RightsRecordId;
use crate::rights::{
    Date, FreezeLatch, Purpose, RightsRecord, UseContext, evaluate_use, narrower_tier, tier_of,
};
use crate::seal::{Partition, check_pack_in};
use fchem_claim::origin::{ClaimOrigin, OriginClass};
use fs_blake3::ContentHash;
use fs_matdb::{
    NormalizedInterfacePack, NormalizedMaterialCardPack, NormalizedModelPack, NormalizedPack,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// §32.1 maximum size of a material pack (256 MiB).
pub const MAX_MATERIAL_PACK_BYTES: usize = 256 * 1024 * 1024;

/// Family-specific payload for [`AgnosticEmitRequest`].
#[derive(Clone, Debug)]
pub enum FamilyPayload {
    Material {
        pack: MaterialPack,
        card_state: Option<fchem_registry::MaterialState>,
        /// Optional declared byte size override used to exercise the 256 MiB limit without allocating 256 MiB.
        declared_size_bytes: Option<usize>,
    },
    Interface(InterfacePackSpec),
    Constitutive(ConstitutivePackSpec),
}

impl FamilyPayload {
    pub const fn family(&self) -> PackKind {
        match self {
            Self::Material { .. } => PackKind::MaterialTsvV1,
            Self::Interface(_) => PackKind::InterfaceTsvV1,
            Self::Constitutive(_) => PackKind::ConstitutiveV1,
        }
    }

    fn header(&self) -> &material_tsv::PackHeader {
        match self {
            Self::Material { pack, .. } => &pack.header,
            Self::Interface(spec) => &spec.material.header,
            Self::Constitutive(spec) => &spec.header,
        }
    }
}

/// Destination-free emission request (§32.7 verbatim fields; BD-127.01).
#[derive(Clone, Debug)]
pub struct AgnosticEmitRequest {
    pub pack_id: PackId,
    pub family: PackKind,
    pub payload: FamilyPayload,
    pub licence: RightsExt,
    pub origin: ClaimOrigin,
    pub role: PackRole,
    pub consumer: String,
    /// The governing `RightsRecord`. Placement refuses any other record.
    pub rights_id: RightsRecordId,
    /// The records of the pack's provenance steps: exactly the steps its `provenance_ext` lists, in any order.
    pub provenance: Vec<[u8; 32]>,
    pub supersedes: Option<PackId>,
    pub extensions: Vec<Extension>,
    /// Mandatory axes required for this pack's property key(s) (G-DATA-13; missing -> `FCHEM-DATA-AXES-MISSING`).
    pub required_axes: Vec<String>,
    /// Axes explicitly declared on this pack.
    pub present_axes: Vec<String>,
    /// Optional explicit `input_selection` bound in `fchem.sidecar.v1` (required for `Computed` packs).
    pub input_selection: Option<String>,
    /// OPEN-DATA-91: whether every mandatory extension on this pack has an upstream home.
    pub mandatory_extensions_upstream_homed: bool,
}

/// Destination-free emitted pack (§32.7 verbatim fields; BD-127.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgnosticEmittedPack {
    pub pack_id: PackId,
    pub family: PackKind,
    pub tier: LicenseTier,
    pub role: PackRole,
    pub origin_class: OriginClass,
    pub tsv: BTreeMap<String, Vec<u8>>,
    pub compiled: Vec<u8>,
    pub compiled_hash: ContentHash,
    pub card_compiled: Option<Vec<u8>>,
    pub sidecar: Vec<u8>,
    pub manifest: CompositeManifest,
    pub files: BTreeMap<String, Vec<u8>>,
    /// [`AgnosticEmitRequest::rights_id`]. No file carries it: `fchem.rights-ext.v1` has no field for a record id.
    pub rights_id: RightsRecordId,
    pub parity: Parity,
    pub mandatory_extensions_upstream_homed: bool,
}

impl AgnosticEmittedPack {
    /// What the pack's files bind: its `COMPOSITE` and licence tier. Placement decides on these, because they are what
    /// it writes and what the seal later reads. Refuses a pack whose files disagree with each other, or with the
    /// fields beside them.
    pub fn bound(&self) -> Result<(CompositeManifest, LicenseTier)> {
        let bad = |why: String| {
            Refusal::new(
                Rule::CorpusLayout,
                format!("{}: {why}", self.pack_id),
                "place the pack as emit_agnostic returned it; to change anything, emit it again",
            )
        };
        let text = |name: &str| {
            self.files
                .get(name)
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .ok_or_else(|| bad(format!("{name} is absent or not UTF-8")))
        };
        let composite = CompositeManifest::parse(text(COMPOSITE_FILE)?)?;
        let tier = RightsExt::parse(text(RIGHTS_FILE)?)?.tier;
        for part in &composite.parts {
            if self.files.get(&part.file).map(|bytes| b3(bytes)) != Some(part.digest) {
                return Err(bad(format!(
                    "part {} is absent or does not match its recorded digest",
                    part.name
                )));
            }
        }
        if self.files.len() != composite.parts.len() + 1 {
            return Err(bad("a file is not listed in COMPOSITE".to_owned()));
        }
        let fields_agree = composite == self.manifest
            && composite.pack_id == self.pack_id
            && composite.kind == self.family
            && composite.origin == self.origin_class
            && composite.role == self.role
            && composite.compiled_hash == *self.compiled_hash.as_bytes()
            && tier == self.tier
            && self.files.get(COMPILED_FILE) == Some(&self.compiled)
            && self.files.get(SIDECAR_FILE) == Some(&self.sidecar);
        if !fields_agree {
            return Err(bad(
                "its id, family, origin, role, tier, sidecar or compiled bytes are not what its files bind"
                    .to_owned(),
            ));
        }
        Ok((composite, tier))
    }

    /// Per-file BLAKE3 over every emitted file (`G-DATA-16`).
    pub fn per_file_blake3(&self) -> BTreeMap<String, [u8; 32]> {
        self.files.iter().map(|(k, v)| (k.clone(), b3(v))).collect()
    }

    /// Re-verify the compiled binary through the family's fs-matdb `from_bytes_verified`.
    pub fn verify_compiled(&self) -> Result<()> {
        match self.family {
            PackKind::MaterialTsvV1 => {
                NormalizedPack::from_bytes_verified(self.compiled_hash, &self.compiled).map_err(
                    |e| {
                        Refusal::new(
                            Rule::EmitGrammar,
                            format!("NormalizedPack::from_bytes_verified failed: {e}"),
                            "re-emit the material-tsv-v1 pack",
                        )
                    },
                )?;
                if let Some(card_bytes) = &self.card_compiled {
                    let card = NormalizedMaterialCardPack::from_bytes(card_bytes).map_err(|e| {
                        Refusal::new(
                            Rule::EmitGrammar,
                            format!("NormalizedMaterialCardPack::from_bytes failed: {e}"),
                            "re-emit the material-card pack",
                        )
                    })?;
                    NormalizedMaterialCardPack::from_bytes_verified(
                        card.content_hash(),
                        card_bytes,
                    )
                    .map_err(|e| {
                        Refusal::new(
                            Rule::EmitGrammar,
                            format!("NormalizedMaterialCardPack::from_bytes_verified failed: {e}"),
                            "re-emit the material-card pack",
                        )
                    })?;
                }
                Ok(())
            }
            PackKind::InterfaceTsvV1 => {
                NormalizedInterfacePack::from_bytes_verified(self.compiled_hash, &self.compiled)
                    .map_err(|e| {
                        Refusal::new(
                            Rule::EmitGrammar,
                            format!("NormalizedInterfacePack::from_bytes_verified failed: {e}"),
                            "re-emit the interface-tsv-v1 pack",
                        )
                    })?;
                Ok(())
            }
            PackKind::ConstitutiveV1 => {
                NormalizedModelPack::from_bytes_verified(self.compiled_hash, &self.compiled)
                    .map_err(|e| {
                        Refusal::new(
                            Rule::EmitGrammar,
                            format!("NormalizedModelPack::from_bytes_verified failed: {e}"),
                            "re-emit the constitutive-v1 pack",
                        )
                    })?;
                Ok(())
            }
        }
    }
}

/// One family's TSV files, compiled bytes, their hash, the compiled schema, and the compiled card if there is one.
type CompiledFamily = (
    BTreeMap<String, Vec<u8>>,
    Vec<u8>,
    ContentHash,
    &'static str,
    Option<Vec<u8>>,
);

fn grammar(why: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        why,
        "correct the request to match the pack family's §32.1/§32.7 grammar",
    )
}

/// Destination-free emitter across `material-tsv-v1`, `interface-tsv-v1`, and `constitutive-v1` (BD-127.01–.04).
pub fn emit_agnostic(req: &AgnosticEmitRequest) -> Result<AgnosticEmittedPack> {
    if req.payload.family() != req.family {
        return Err(grammar(format!(
            "request family {} does not match payload family {}",
            req.family.as_str(),
            req.payload.family().as_str()
        )));
    }
    let header = req.payload.header();
    if header.pack_id != req.pack_id.as_str() {
        return Err(grammar(format!(
            "manifest pack_id {:?} differs from request pack_id {}",
            header.pack_id, req.pack_id
        )));
    }

    // §32.7 item 1 lints in fixed order.
    pack::check_lineage(&req.pack_id, req.supersedes.as_ref())?;
    lint::check_consumer(&req.consumer)?;
    if !req.required_axes.is_empty() {
        let present: BTreeSet<&str> = req.present_axes.iter().map(String::as_str).collect();
        let missing: Vec<&str> = req
            .required_axes
            .iter()
            .map(String::as_str)
            .filter(|a| !present.contains(*a))
            .collect();
        if !missing.is_empty() {
            return Err(Refusal::new(
                Rule::AxesMissing,
                format!(
                    "pack {} missing mandatory axes: {}",
                    req.pack_id,
                    missing.join(", ")
                ),
                "declare every mandatory §30.5/§8.3 axis on the pack before emission",
            ));
        }
    }
    lint::check_role(req.role, &req.origin)?;
    lint::check_family_role(req.family, req.role)?;
    licence::check_source(&header.citation)?;
    licence::check_source(&header.licence)?;
    if req.licence.licence != header.licence {
        return Err(grammar(
            "rights_ext names a licence other than the manifest header's",
        ));
    }

    let mut ext_names = BTreeSet::new();
    for ext in &req.extensions {
        let allowed = ["uncertainty_ext", "protocol_ext", "provenance_ext"];
        if !allowed.contains(&ext.name.as_str())
            || ext.schema.trim().is_empty()
            || ext.schema.contains(['\t', '\n'])
        {
            return Err(Refusal::new(
                Rule::ExtensionMissing,
                format!(
                    "extension {:?} is not a §32.11 semantic extension with a schema",
                    ext.name
                ),
                "supply uncertainty_ext, protocol_ext or provenance_ext with its schema name",
            ));
        }
        if !ext_names.insert(ext.name.as_str()) {
            return Err(grammar(format!("duplicate extension {}", ext.name)));
        }
    }

    // §32.7 item 2: write TSV at lowest carrying version and compile via fs-matdb public constructor.
    let (tsv_files, compiled_bytes, compiled_hash, compiled_schema, card_bytes): CompiledFamily = match &req.payload {
        FamilyPayload::Material {
            pack,
            card_state,
            declared_size_bytes,
        } => {
            if let Some(sz) = declared_size_bytes
                && *sz > MAX_MATERIAL_PACK_BYTES
            {
                return Err(Refusal::new(
                    Rule::EmitFamilyLimit,
                    format!(
                        "material-tsv-v1 pack size {sz} bytes exceeds §32.1 limit of {MAX_MATERIAL_PACK_BYTES} bytes (256 MiB)"
                    ),
                    "split the material pack under 256 MiB (§32.1)",
                ));
            }
            let tsv = material_tsv::write(pack)?;
            let compiled = material_tsv::read(&tsv)?;
            if material_tsv::write(&compiled)? != tsv {
                return Err(grammar(
                    "the material-tsv-v1 TSV does not reproduce itself through the reader",
                ));
            }
            let bytes = compiled.pack.to_bytes();
            if bytes.len() > MAX_MATERIAL_PACK_BYTES {
                return Err(Refusal::new(
                    Rule::EmitFamilyLimit,
                    format!(
                        "compiled material-tsv-v1 pack size {} bytes exceeds 256 MiB",
                        bytes.len()
                    ),
                    "split the material pack under 256 MiB (§32.1)",
                ));
            }
            let hash = compiled.pack.content_hash();
            NormalizedPack::from_bytes_verified(hash, &bytes).map_err(|e| {
                grammar(format!("NormalizedPack::from_bytes_verified failed: {e}"))
            })?;
            let card = if let Some(state) = card_state {
                let c = NormalizedMaterialCardPack::new(state.to_fs_matdb(), compiled.pack.clone())
                    .map_err(|e| grammar(format!("fs-matdb refused material card: {e}")))?;
                let cb = c.to_bytes();
                NormalizedMaterialCardPack::from_bytes_verified(c.content_hash(), &cb).map_err(
                    |e| grammar(format!("NormalizedMaterialCardPack verify failed: {e}")),
                )?;
                Some(cb)
            } else {
                None
            };
            (
                tsv.files,
                bytes,
                hash,
                "fs-matdb.normalized-pack",
                card,
            )
        }
        FamilyPayload::Interface(spec) => {
            let tsv = interface_tsv::write(spec)?;
            let compiled = interface_tsv::read_and_compile(&tsv)?;
            if interface_tsv::write(&compiled.spec)? != tsv {
                return Err(grammar(
                    "the interface-tsv-v1 TSV does not reproduce itself through the reader",
                ));
            }
            let bytes = compiled.pack.to_bytes();
            let hash = compiled.pack.content_hash();
            (
                tsv.files,
                bytes,
                hash,
                "fs-matdb.normalized-interface-pack",
                None,
            )
        }
        FamilyPayload::Constitutive(spec) => {
            let compiled = constitutive::write_and_compile(spec)?;
            let bytes = compiled.pack.to_bytes();
            let hash = compiled.pack.content_hash();
            (
                compiled.tsv.files,
                bytes,
                hash,
                "fs-matdb.normalized-model-pack",
                None,
            )
        }
    };

    let sidecar_bytes = match &req.input_selection {
        Some(sel) => pack::Sidecar {
            origin: req.origin.class(),
            role: pack::SidecarRole::Pack(req.role),
            wire_version: WIRE_VERSION,
            consumer: req.consumer.clone(),
            input_selection: sel.clone(),
        }
        .encode()
        .into_bytes(),
        None => pack::sidecar_text(req.origin.class(), req.role, WIRE_VERSION, &req.consumer)
            .into_bytes(),
    };

    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut parts: Vec<Part> = Vec::new();
    let mut add = |name: &str, file: &str, schema: &str, mandatory: bool, bytes: Vec<u8>| {
        parts.push(Part {
            name: name.to_owned(),
            file: file.to_owned(),
            schema: schema.to_owned(),
            mandatory,
            digest: b3(&bytes),
        });
        files.insert(file.to_owned(), bytes);
    };

    add("compiled", COMPILED_FILE, compiled_schema, true, compiled_bytes.clone());
    match req.family {
        PackKind::MaterialTsvV1 => {
            for (name, file) in [("manifest", MANIFEST_FILE), ("source", SOURCE_FILE)] {
                let bytes = tsv_files.get(file).cloned().unwrap_or_default();
                add(name, file, "material-tsv-v1", true, bytes);
            }
        }
        PackKind::InterfaceTsvV1 => {
            for (name, file) in [
                ("interface", INTERFACE_FILE),
                ("manifest", MANIFEST_FILE),
                ("source", SOURCE_FILE),
            ] {
                let bytes = tsv_files.get(file).cloned().unwrap_or_default();
                add(name, file, "interface-tsv-v1", true, bytes);
            }
        }
        PackKind::ConstitutiveV1 => {
            for (name, file) in [("manifest", MANIFEST_FILE), ("models", MODELS_FILE)] {
                let bytes = tsv_files.get(file).cloned().unwrap_or_default();
                add(name, file, "constitutive-v1", true, bytes);
            }
        }
    }
    add("sidecar", SIDECAR_FILE, "fchem.sidecar.v1", true, sidecar_bytes.clone());
    add(
        "rights_ext",
        RIGHTS_FILE,
        RightsExt::SCHEMA,
        true,
        req.licence.encode().into_bytes(),
    );
    for ext in &req.extensions {
        add(
            &ext.name,
            &format!("{}.bin", ext.name),
            &ext.schema,
            true,
            ext.bytes.clone(),
        );
    }
    if let Some(cb) = &card_bytes {
        add("card", CARD_FILE, "fs-matdb.material-card-pack", false, cb.clone());
    }
    parts.sort_by(|a, b| a.name.cmp(&b.name));
    let manifest = CompositeManifest {
        pack_id: req.pack_id.clone(),
        kind: req.family,
        origin: req.origin.class(),
        role: req.role,
        wire_version: WIRE_VERSION,
        compiled_hash: *compiled_hash.as_bytes(),
        supersedes: req.supersedes.clone(),
        consumer: req.consumer.clone(),
        parts,
    };
    files.insert(COMPOSITE_FILE.to_owned(), manifest.encode().into_bytes());

    // The no-laundering lint over the built pack (BD-053.01), whatever its family.
    let subject =
        lint::Subject::from_files(&files, None).with_run_record(lint::run_record(&req.origin));
    lint::Registry::standard().run(&subject).into_result()?;
    check_provenance_records(req)?;

    Ok(AgnosticEmittedPack {
        pack_id: req.pack_id.clone(),
        family: req.family,
        tier: req.licence.tier,
        role: req.role,
        origin_class: req.origin.class(),
        tsv: tsv_files,
        compiled: compiled_bytes,
        compiled_hash,
        card_compiled: card_bytes,
        sidecar: sidecar_bytes,
        manifest,
        files,
        rights_id: req.rights_id.clone(),
        parity: Parity::Unverified,
        mandatory_extensions_upstream_homed: req.mandatory_extensions_upstream_homed,
    })
}

/// The request's `provenance` and the pack's `provenance_ext` name the same steps, so the request cannot state one
/// lineage and the bytes another.
fn check_provenance_records(req: &AgnosticEmitRequest) -> Result<()> {
    let mut stated = BTreeSet::new();
    for ext in req.extensions.iter().filter(|e| e.name == "provenance_ext") {
        let text =
            std::str::from_utf8(&ext.bytes).map_err(|_| grammar("provenance_ext is not UTF-8"))?;
        for chain in ProvenanceExt::parse(text)?.chains {
            stated.extend(chain.steps.iter().map(|step| step.record));
        }
    }
    let requested: BTreeSet<[u8; 32]> = req.provenance.iter().copied().collect();
    if stated == requested {
        return Ok(());
    }
    let list = |records: Vec<&[u8; 32]>| -> String {
        let ids: Vec<String> = records
            .into_iter()
            .map(|r| format!("b3:{}", hex(r)))
            .collect();
        if ids.is_empty() {
            "none".to_owned()
        } else {
            ids.join(", ")
        }
    };
    Err(grammar(format!(
        "{}: the request's provenance and its provenance_ext name different steps (only in the request: {}; only in \
         the extension: {})",
        req.pack_id,
        list(requested.difference(&stated).collect()),
        list(stated.difference(&requested).collect())
    )))
}

/// All five §32.7 storage destinations (BD-127.05, BD-127.06).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StorageDestination {
    Chemdb,
    ChemdbModels,
    Inferred,
    LedgerComputed { run: String },
    UpstreamStaging { frankensim_rev: String },
}

impl StorageDestination {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Chemdb => "Chemdb",
            Self::ChemdbModels => "ChemdbModels",
            Self::Inferred => "Inferred",
            Self::LedgerComputed { .. } => "LedgerComputed",
            Self::UpstreamStaging { .. } => "UpstreamStaging",
        }
    }

    /// Relative directory under `workspace_root` (never inside `frankensim/`).
    pub fn relative_partition_dir(&self) -> Result<PathBuf> {
        match self {
            Self::Chemdb => Ok(PathBuf::from("data/chemdb")),
            Self::ChemdbModels => Ok(PathBuf::from("data/chemdb/models")),
            Self::Inferred => Ok(PathBuf::from("data/inferred")),
            Self::LedgerComputed { run } => {
                if run.trim().is_empty() || run.contains('/') || run.contains("..") {
                    return Err(Refusal::new(
                        Rule::RoleDestination,
                        format!("invalid LedgerComputed run id {run:?}"),
                        "supply a single path-safe run identifier",
                    ));
                }
                Ok(PathBuf::from("ledger/computed").join(run))
            }
            Self::UpstreamStaging { frankensim_rev } => {
                if frankensim_rev.len() != 40
                    || !frankensim_rev
                        .bytes()
                        .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                {
                    return Err(Refusal::new(
                        Rule::UpstreamHash,
                        format!("UpstreamStaging rev {frankensim_rev:?} is not a 40-hex commit sha"),
                        "supply the pinned 40-hex FrankenSim revision",
                    ));
                }
                // §32.7 item 4 / UA-28: `franken_chemistry/staging/upstream/<rev>/data/matdb/fchem-v1/`.
                Ok(PathBuf::from("staging/upstream")
                    .join(frankensim_rev)
                    .join("data/matdb/fchem-v1"))
            }
        }
    }
}

/// Governance metadata evaluated when placing an [`AgnosticEmittedPack`].
pub struct DestinationPlacementContext<'a> {
    pub chain: &'a ProvenanceChain,
    pub rights: &'a RightsRecord,
    pub input_rights: &'a [&'a RightsRecord],
    pub as_of: Date,
    pub commercial: bool,
    pub internal: bool,
    pub freeze: Option<&'a FreezeLatch>,
    /// True if the pack is carried as an `Inferred` latent-state record (refused by `UpstreamStaging`).
    pub is_inferred_record: bool,
}

/// Verified outcome of placing an [`AgnosticEmittedPack`] at one [`StorageDestination`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacementReceipt {
    pub destination: StorageDestination,
    pub written_dir: PathBuf,
    pub file_digests: BTreeMap<String, [u8; 32]>,
}

/// Check placement eligibility for any of the five §32.7 destinations without writing bytes.
pub fn check_destination_placement(
    pack: &AgnosticEmittedPack,
    ctx: &DestinationPlacementContext<'_>,
    workspace_root: &Path,
    dest: &StorageDestination,
) -> Result<PathBuf> {
    // NL-03: never place into any FrankenSim tree.
    let root = lint::placement_target(workspace_root)?;
    lint::check_not_frankensim(&root)?;
    if lint::is_chemdb(&root) || lint::in_data_tree(&root, "inferred") {
        return Err(Refusal::new(
            Rule::RoleDestination,
            format!(
                "workspace root {} lies inside a corpus partition",
                root.display()
            ),
            "choose the workspace above data/chemdb and data/inferred",
        ));
    }

    // §33: quarantined/restricted bytes never land in any committed path.
    if pack.tier == LicenseTier::QuarantinedNoRedistribute
        || tier_of(ctx.rights, ctx.as_of) == LicenseTier::QuarantinedNoRedistribute
    {
        return Err(Refusal::new(
            Rule::QuarantinePlacement,
            format!(
                "{} is T-QUARANTINE and cannot be placed in {}",
                pack.pack_id,
                dest.as_str()
            ),
            "admit T-QUARANTINE material only through QuarantineStore under quarantine/",
        ));
    }

    // Everything below is decided on what the files bind, never on the fields beside them.
    let (composite, tier) = pack.bound()?;
    if ctx.rights.id != pack.rights_id {
        return Err(Refusal::new(
            Rule::RightsPurpose,
            format!(
                "{} was emitted under rights record {} but {} was offered",
                pack.pack_id,
                pack.rights_id.as_str(),
                ctx.rights.id.as_str()
            ),
            "place the pack with the rights record it was emitted under, or emit it again under the other one",
        ));
    }

    let sidecar_str = std::str::from_utf8(&pack.sidecar).ok();
    let cand = PlacementCandidate {
        chain: ctx.chain,
        origin: composite.origin,
        pack_role: composite.role,
        sidecar: sidecar_str,
        rights: ctx.rights,
        input_rights: ctx.input_rights,
        as_of: ctx.as_of,
        commercial: ctx.commercial,
        internal: ctx.internal,
        freeze: ctx.freeze,
    };

    // The sealed tier may be narrower than the one the rights record and the inputs allow, never wider (NL-10).
    let check_tier = |allowed: LicenseTier| -> Result<()> {
        if narrower_tier(tier, allowed) == tier {
            return Ok(());
        }
        Err(Refusal::new(
            Rule::LicenceAllowList,
            format!(
                "{} is sealed as {tier}, but its rights allow {allowed} at most",
                pack.pack_id
            ),
            "emit the pack at the tier its rights record and inputs allow (§33.2, NL-10)",
        ))
    };
    // Validate the bytes at every destination. The caller's chain cannot
    // establish that the files being staged have the same provenance.
    let lint_at = |dir: &Path| -> Result<()> {
        let subject = lint::Subject::from_files(&pack.files, Some(pack.pack_id.as_str()))
            .with_target(lint::placement_target(dir)?);
        lint::Registry::standard().run(&subject).into_result()
    };
    let local = |rule: LocalDestination, partition: Option<Partition>| -> Result<PathBuf> {
        check_tier(check_place_eligibility(&cand, rule)?.effective_tier)?;
        if let Some(partition) = partition {
            check_pack_in(partition, &composite, tier)?;
        }
        let dir = workspace_root.join(dest.relative_partition_dir()?);
        lint_at(&dir)?;
        Ok(dir)
    };
    match dest {
        StorageDestination::Chemdb => local(LocalDestination::Chemdb, Some(Partition::Root)),
        StorageDestination::ChemdbModels => {
            local(LocalDestination::ChemdbModels, Some(Partition::Models))
        }
        StorageDestination::Inferred => {
            local(LocalDestination::Inferred, Some(Partition::Inferred))
        }
        StorageDestination::LedgerComputed { .. } => local(LocalDestination::LedgerComputed, None),
        StorageDestination::UpstreamStaging { .. } => {
            // BD-127.06 rules:
            // 1. Parity must have passed (OPEN-DATA-10 default: parity-unverified is NEVER staged).
            if pack.parity != Parity::Pinned {
                return Err(Refusal::new(
                    Rule::UpstreamHash,
                    format!(
                        "{} is {} and cannot be staged in UpstreamStaging (OPEN-DATA-10)",
                        pack.pack_id,
                        pack.parity.as_str()
                    ),
                    "pass G-DATA-05 parity against the pinned xtask before staging upstream",
                ));
            }
            // 2. Role restriction (§32.7 item 4): only measured/reference packs or ChemdbModels cards.
            if ctx.is_inferred_record {
                return Err(Refusal::new(
                    Rule::RoleDestination,
                    format!(
                        "{} is an Inferred record; UpstreamStaging admits only measured/reference packs or ChemdbModels cards (§32.7 item 4)",
                        pack.pack_id
                    ),
                    "keep Inferred records in data/inferred/ locally",
                ));
            }
            let eligible = match composite.role {
                PackRole::Observation | PackRole::Reference => {
                    check_place_eligibility(&cand, LocalDestination::Chemdb).ok()
                }
                PackRole::CalibratedModel => {
                    check_place_eligibility(&cand, LocalDestination::ChemdbModels).ok()
                }
                PackRole::LatentState => None,
            }
            .filter(|_| composite.origin != OriginClass::Computed);
            let Some(eligible) = eligible else {
                return Err(Refusal::new(
                    Rule::RoleDestination,
                    format!(
                        "{} (origin={}, role={}) is ineligible for UpstreamStaging (§32.7 item 4)",
                        pack.pack_id,
                        pack.origin_class.as_str(),
                        pack.role.as_str()
                    ),
                    "stage only measured/reference T-OPEN/T-FACTS packs or ChemdbModels cards",
                ));
            };
            // 3. Tier restriction (§32.7 item 4): T-OPEN or T-FACTS only (T-SHAREALIKE / T-QUARANTINE refused).
            let effective_tier = tier_of(ctx.rights, ctx.as_of);
            if !matches!(
                pack.tier,
                LicenseTier::OpenRedistributable | LicenseTier::AttributedFactsBounded
            ) || !matches!(
                effective_tier,
                LicenseTier::OpenRedistributable | LicenseTier::AttributedFactsBounded
            ) {
                return Err(Refusal::new(
                    Rule::RightsPurpose,
                    format!(
                        "{} tier ({:?}/{:?}) is outside T-OPEN/T-FACTS required by UpstreamStaging",
                        pack.pack_id, pack.tier, effective_tier
                    ),
                    "keep share-alike or quarantined packs out of UpstreamStaging",
                ));
            }
            // 4. Rights check (§33.7): must hold derived-redistribution grant (`FCHEM-DATA-RIGHTS-PURPOSE`).
            let use_ctx = UseContext {
                purpose: Purpose::RedistributeDerived,
                commercial: ctx.commercial,
                internal: ctx.internal,
                named_scope: None,
                as_of: ctx.as_of,
            };
            evaluate_use(ctx.rights, &use_ctx, ctx.freeze)?;
            check_tier(eligible.effective_tier)?;
            // 5. OPEN-DATA-91: every mandatory extension must have an upstream home.
            if !pack.mandatory_extensions_upstream_homed {
                return Err(Refusal::new(
                    Rule::ExtensionMissing,
                    format!(
                        "{} carries a mandatory extension with no upstream home (OPEN-DATA-91)",
                        pack.pack_id
                    ),
                    "keep the pack local until upstream defines a home for the extension",
                ));
            }
            let rel = dest.relative_partition_dir()?;
            let dir = workspace_root.join(&rel);
            // NL-03 boundary check: staging dir MUST be strictly inside `<workspace_root>/staging/upstream/`.
            let staging_root = workspace_root.join("staging/upstream");
            if !dir.starts_with(&staging_root) {
                return Err(Refusal::new(
                    Rule::FrankensimTree,
                    format!(
                        "UpstreamStaging target {} escapes staging/upstream/ (NL-03)",
                        dir.display()
                    ),
                    "write UpstreamStaging packs only under franken_chemistry/staging/upstream/",
                ));
            }
            // The local review tree mirrors the upstream data/matdb layout.
            // Check all pack bytes at its staging root. The remaining path is
            // a validated 40-hex revision plus the fixed §32.7 export suffix.
            lint_at(&staging_root)?;
            Ok(dir)
        }
    }
}

/// Place `pack` to `dest` without touching a single byte of `pack.files` (G-DATA-16).
pub fn place_to_destination(
    pack: &AgnosticEmittedPack,
    ctx: &DestinationPlacementContext<'_>,
    workspace_root: &Path,
    dest: &StorageDestination,
) -> Result<PlacementReceipt> {
    let partition_dir = check_destination_placement(pack, ctx, workspace_root, dest)?;
    let written_dir = write_new_dir(&partition_dir.join(pack.pack_id.as_str()), &pack.files)?;
    let mut file_digests = BTreeMap::new();
    for name in pack.files.keys() {
        let on_disk = std::fs::read(written_dir.join(name))
            .map_err(|e| Refusal::io("verify placed pack file", &e))?;
        file_digests.insert(name.clone(), b3(&on_disk));
    }
    Ok(PlacementReceipt {
        destination: dest.clone(),
        written_dir,
        file_digests,
    })
}

/// Outcome of G-DATA-05 family parity comparison (BD-127.07).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FamilyParityOutcome {
    /// Compiled hashes and normalization coverage match between `fchem-pack` and pinned xtask.
    Matched {
        fchem_hash: [u8; 32],
        xtask_hash: [u8; 32],
    },
    /// Compiled hashes, claim order, or normalization receipts disagree -> G-DATA-05 FAILS (never staged).
    Mismatch {
        fchem_hash: [u8; 32],
        xtask_hash: [u8; 32],
        reason: String,
    },
    /// OPEN-DATA-10 / ADR-127 disposition: no pinned xtask parity execution for this family yet;
    /// pack stays `parity-unverified`, G-DATA-05 is recorded RED (never PASS).
    UnverifiedOpenData10 {
        fchem_hash: [u8; 32],
        owner: &'static str,
        acquisition: &'static str,
    },
}

impl FamilyParityOutcome {
    pub const fn parity(&self) -> Parity {
        match self {
            Self::Matched { .. } => Parity::Pinned,
            Self::Mismatch { .. } | Self::UnverifiedOpenData10 { .. } => Parity::Unverified,
        }
    }

    pub const fn g_data_05_green(&self) -> bool {
        matches!(self, Self::Matched { .. })
    }
}

/// Compare an emitted pack's compiled bytes against a candidate compiled artifact from the pinned xtask,
/// rejecting hash mismatches, re-ordered claim encodings, or dropped normalization receipts (G-DATA-05).
pub fn compare_compiled_parity(
    emitted: &AgnosticEmittedPack,
    xtask_compiled_bytes: &[u8],
) -> FamilyParityOutcome {
    let fchem_hash = *emitted.compiled_hash.as_bytes();
    let xtask_hash = match emitted.family {
        PackKind::MaterialTsvV1 => match NormalizedPack::from_bytes(xtask_compiled_bytes) {
            Ok(p) => {
                if p.normalizations().len() != NormalizedPack::from_bytes(&emitted.compiled)
                    .map(|ep| ep.normalizations().len())
                    .unwrap_or(usize::MAX)
                {
                    return FamilyParityOutcome::Mismatch {
                        fchem_hash,
                        xtask_hash: *p.content_hash().as_bytes(),
                        reason: "dropped or mismatched normalization receipt count in material-tsv-v1"
                            .to_owned(),
                    };
                }
                *p.content_hash().as_bytes()
            }
            Err(e) => {
                return FamilyParityOutcome::Mismatch {
                    fchem_hash,
                    xtask_hash: b3(xtask_compiled_bytes),
                    reason: format!("xtask material-tsv-v1 bytes failed canonical decode: {e}"),
                };
            }
        },
        PackKind::InterfaceTsvV1 => match NormalizedInterfacePack::from_bytes(xtask_compiled_bytes) {
            Ok(p) => *p.content_hash().as_bytes(),
            Err(e) => {
                return FamilyParityOutcome::Mismatch {
                    fchem_hash,
                    xtask_hash: b3(xtask_compiled_bytes),
                    reason: format!("xtask interface-tsv-v1 bytes failed canonical decode: {e}"),
                };
            }
        },
        PackKind::ConstitutiveV1 => match NormalizedModelPack::from_bytes(xtask_compiled_bytes) {
            Ok(p) => {
                let expected_norm = NormalizedModelPack::from_bytes(&emitted.compiled)
                    .map(|ep| ep.normalizations().len())
                    .unwrap_or(usize::MAX);
                if p.normalizations().len() != expected_norm {
                    return FamilyParityOutcome::Mismatch {
                        fchem_hash,
                        xtask_hash: *p.content_hash().as_bytes(),
                        reason: format!(
                            "normalization receipt count mismatch: fchem={expected_norm}, xtask={}",
                            p.normalizations().len()
                        ),
                    };
                }
                *p.content_hash().as_bytes()
            }
            Err(e) => {
                return FamilyParityOutcome::Mismatch {
                    fchem_hash,
                    xtask_hash: b3(xtask_compiled_bytes),
                    reason: format!("xtask constitutive-v1 bytes failed canonical decode: {e}"),
                };
            }
        },
    };

    if fchem_hash != xtask_hash || emitted.compiled != xtask_compiled_bytes {
        FamilyParityOutcome::Mismatch {
            fchem_hash,
            xtask_hash,
            reason: format!(
                "compiled hash/bytes differ: fchem=b3:{}, xtask=b3:{}",
                hex(&fchem_hash),
                hex(&xtask_hash)
            ),
        }
    } else {
        FamilyParityOutcome::Matched {
            fchem_hash,
            xtask_hash,
        }
    }
}

/// Evaluate G-DATA-05 parity for `emitted` using an optional pinned xtask binary (`BD-181`).
/// When `pinned` is `None` (OPEN-DATA-10 / ADR-127 default for uncompiled families), returns
/// [`FamilyParityOutcome::UnverifiedOpenData10`] — NEVER green (`PASS`).
pub fn evaluate_family_parity(
    emitted: &AgnosticEmittedPack,
    pinned: Option<(&UpstreamLock, &Path, &Path, &Path)>,
) -> Result<FamilyParityOutcome> {
    let Some((lock, binary, manifest_path, out_path)) = pinned else {
        return Ok(FamilyParityOutcome::UnverifiedOpenData10 {
            fchem_hash: *emitted.compiled_hash.as_bytes(),
            owner: "engineering",
            acquisition: "week-1 xtask build in .deps/frankensim (BD-181)",
        });
    };
    import::verify_binary(lock, binary)?;
    let target = lint::placement_target(out_path)?;
    lint::check_not_chemdb(&target)?;
    lint::check_not_frankensim(&target)?;
    let status = std::process::Command::new(binary)
        .arg("matdb-pack")
        .arg("--manifest")
        .arg(manifest_path)
        .arg("--out")
        .arg(out_path)
        .status()
        .map_err(|e| Refusal::io("run pinned xtask for parity", &e))?;
    if !status.success() {
        return Ok(FamilyParityOutcome::Mismatch {
            fchem_hash: *emitted.compiled_hash.as_bytes(),
            xtask_hash: [0u8; 32],
            reason: format!("pinned xtask exited with {status}"),
        });
    }
    let xtask_bytes = std::fs::read(out_path)
        .map_err(|e| Refusal::io("read xtask parity output", &e))?;
    Ok(compare_compiled_parity(emitted, &xtask_bytes))
}
