//! The matdb-compatible emitter (plan §32.7, §32.8; NL-02, NL-03, NL-08; INV-DATA-06, INV-DATA-07; G-DATA-01).
//!
//! [`emit`] turns a material pack and its fchem metadata into the files of one pack directory: the `material-tsv-v1`
//! manifest and source, the compiled fs-matdb pack read back from that TSV, the `fchem.sidecar.v1`, the rights
//! extension, any further semantic extensions, an optional fs-matdb material-card pack, and the `COMPOSITE` that binds
//! them. The bytes depend only on the request, never on the destination (INV-DATA-06). [`place`] writes them under a
//! partition directory, append-only. Both run the `fchem-packs lint` harness (every registered no-laundering check)
//! before they return or write, so any finding blocks the pack (BD-053.01; G-DATA-01).

pub mod agnostic;
pub mod constitutive;
pub mod interface_tsv;
pub mod material_tsv;
pub mod place;

use crate::licence::{self, LicenseTier};
use crate::lint;
use crate::pack::{
    self, COMPOSITE_FILE, CompositeManifest, PackId, PackKind, PackRole, Part, RightsExt, b3,
};
use crate::refusal::{Refusal, Result, Rule};
use fchem_claim::origin::ClaimOrigin;
use material_tsv::{MANIFEST_FILE, MaterialPack, SOURCE_FILE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The wire version this emitter writes (the `material-tsv-v1` manifest version).
pub const WIRE_VERSION: u32 = 1;
pub const COMPILED_FILE: &str = "pack.bin";
pub const SIDECAR_FILE: &str = "sidecar.tsv";
pub const RIGHTS_FILE: &str = "rights_ext.tsv";
pub const CARD_FILE: &str = "card.bin";

/// A further semantic extension (§32.11): `uncertainty_ext`, `protocol_ext` or `provenance_ext`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extension {
    pub name: String,
    pub schema: String,
    pub bytes: Vec<u8>,
}

/// Everything one pack needs.
#[derive(Clone, Debug)]
pub struct EmitRequest {
    pub pack_id: PackId,
    pub kind: PackKind,
    pub role: PackRole,
    /// The origin every value in the pack shares (one source per pack at M0).
    pub origin: ClaimOrigin,
    pub consumer: String,
    pub supersedes: Option<PackId>,
    pub rights: RightsExt,
    pub material: MaterialPack,
    pub extensions: Vec<Extension>,
    /// When set, an fs-matdb material-card pack (`NormalizedMaterialCardPack`) for this state is emitted beside it.
    pub card_state: Option<fchem_registry::MaterialState>,
}

/// An emitted pack: its id, tier, role and files by name (the `COMPOSITE` included).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmittedPack {
    pub pack_id: PackId,
    pub tier: LicenseTier,
    pub role: PackRole,
    pub files: BTreeMap<String, Vec<u8>>,
}

fn grammar(why: String) -> Refusal {
    Refusal::new(
        Rule::EmitGrammar,
        why,
        "make the request consistent with its manifest header",
    )
}

/// Emit one pack. Lints run first, in a fixed order, and the first refusal is returned.
pub fn emit(req: &EmitRequest) -> Result<EmittedPack> {
    if req.material.header.pack_id != req.pack_id.as_str() {
        return Err(grammar(format!(
            "manifest pack_id {:?} differs from the request's {}",
            req.material.header.pack_id, req.pack_id
        )));
    }
    pack::check_lineage(&req.pack_id, req.supersedes.as_ref())?;
    lint::check_consumer(&req.consumer)?;
    if req.kind != PackKind::MaterialTsvV1 {
        return Err(Refusal::new(
            Rule::EmitFamilyLimit,
            format!("{} is not emitted at M0", req.kind.as_str()),
            "emit material-tsv-v1; the other families arrive with BD-127",
        ));
    }
    lint::check_role(req.role, &req.origin)?;
    licence::check_source(&req.material.header.citation)?;
    licence::check_source(&req.material.header.licence)?;
    if req.rights.licence != req.material.header.licence {
        return Err(grammar(
            "rights_ext names a licence other than the manifest's".to_owned(),
        ));
    }
    let mut ext_names = BTreeMap::new();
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
        if ext_names.insert(ext.name.clone(), ()).is_some() {
            return Err(grammar(format!("duplicate extension {}", ext.name)));
        }
    }

    // The TSV is the contract; the compiled pack is what reading it yields, and writing that again must give the same
    // TSV (emit → read → emit is the identity).
    let tsv = material_tsv::write(&req.material)?;
    let compiled = material_tsv::read(&tsv)?;
    if material_tsv::write(&compiled)? != tsv {
        return Err(grammar(
            "the TSV does not reproduce itself through the reader".to_owned(),
        ));
    }
    let compiled_bytes = compiled.pack.to_bytes();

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
    add(
        "compiled",
        COMPILED_FILE,
        "fs-matdb.normalized-pack",
        true,
        compiled_bytes,
    );
    for (name, file) in [("manifest", MANIFEST_FILE), ("source", SOURCE_FILE)] {
        let bytes = tsv.files.get(file).cloned().unwrap_or_default();
        add(name, file, "material-tsv-v1", true, bytes);
    }
    add(
        "sidecar",
        SIDECAR_FILE,
        "fchem.sidecar.v1",
        true,
        pack::sidecar_text(req.origin.class(), req.role, WIRE_VERSION, &req.consumer).into_bytes(),
    );
    add(
        "rights_ext",
        RIGHTS_FILE,
        RightsExt::SCHEMA,
        true,
        req.rights.encode().into_bytes(),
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
    if let Some(state) = &req.card_state {
        let card =
            fs_matdb::NormalizedMaterialCardPack::new(state.to_fs_matdb(), compiled.pack.clone())
                .map_err(|e| grammar(format!("fs-matdb refused the material card: {e}")))?;
        add(
            "card",
            CARD_FILE,
            "fs-matdb.material-card-pack",
            false,
            card.to_bytes(),
        );
    }
    parts.sort_by(|a, b| a.name.cmp(&b.name));
    let composite = CompositeManifest {
        pack_id: req.pack_id.clone(),
        kind: req.kind,
        origin: req.origin.class(),
        role: req.role,
        wire_version: WIRE_VERSION,
        compiled_hash: *compiled.pack.content_hash().as_bytes(),
        supersedes: req.supersedes.clone(),
        consumer: req.consumer.clone(),
        parts,
    };
    files.insert(COMPOSITE_FILE.to_owned(), composite.encode().into_bytes());
    // The no-laundering lint over the built pack (BD-053.01): every registered NL check, before the pack is returned.
    // The run receipt comes from the request's origin, which the files bind only by class.
    let subject =
        lint::Subject::from_files(&files, None).with_run_record(lint::run_record(&req.origin));
    lint::Registry::standard().run(&subject).into_result()?;
    Ok(EmittedPack {
        pack_id: req.pack_id.clone(),
        tier: req.rights.tier,
        role: req.role,
        files,
    })
}

/// Write an emitted pack into `partition_dir/<pack_id>/`. Refuses a target in FrankenSim's tree (NL-03), a
/// T-QUARANTINE pack (it goes through [`crate::quarantine::QuarantineStore`]), and an existing pack directory
/// (append-only: a correction is a new id). The written bytes are exactly [`EmittedPack::files`].
pub fn place(pack: &EmittedPack, partition_dir: &Path) -> Result<PathBuf> {
    check_place(pack, partition_dir)?;
    write_new_dir(&partition_dir.join(pack.pack_id.as_str()), &pack.files)
}

/// Everything [`place`] checks before it writes, without writing: NL-03 first, then T-QUARANTINE, then the
/// no-laundering lint over the pack's files at that target (BD-053.01: every registered NL check).
pub fn check_place(pack: &EmittedPack, partition_dir: &Path) -> Result<()> {
    let target = lint::placement_target(partition_dir)?;
    lint::check_not_frankensim(&target)?;
    if pack.tier == LicenseTier::QuarantinedNoRedistribute {
        return Err(Refusal::new(
            Rule::QuarantinePlacement,
            format!(
                "{} is T-QUARANTINE and cannot be placed in a pack partition",
                pack.pack_id
            ),
            "admit it through the quarantine store (quarantine/, outside git), which keeps a receipt",
        ));
    }
    let subject =
        lint::Subject::from_files(&pack.files, Some(pack.pack_id.as_str())).with_target(target);
    lint::Registry::standard().run(&subject).into_result()
}

/// Create `dir` (it must not exist) and write `files` into it.
pub(crate) fn write_new_dir(dir: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<PathBuf> {
    if dir.exists() {
        return Err(Refusal::new(
            Rule::AppendOnly,
            format!("{} already exists", dir.display()),
            "packs are append-only: emit a -r<n> revision with a supersedes link",
        ));
    }
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent).map_err(|e| Refusal::io("create partition", &e))?;
    }
    std::fs::create_dir(dir).map_err(|e| Refusal::io("create pack directory", &e))?;
    for (name, bytes) in files {
        std::fs::write(dir.join(name), bytes).map_err(|e| Refusal::io("write pack file", &e))?;
    }
    Ok(dir.to_path_buf())
}
