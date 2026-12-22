//! The compiled bytes (`pack.bin`) of a pack, decoded by the family its `COMPOSITE` names (§32.1, §32.7 item 2).
//!
//! The lint and the seal both read compiled packs. A partition may hold every family, so neither may assume
//! `material-tsv-v1`: an interface pack is an fs-matdb `FSINTPK` around a claim pack, and a constitutive pack an
//! `FSMODPK` that holds model cards and no property claims.

use super::PackKind;
use fs_blake3::ContentHash;
use fs_matdb::{
    ConstitutiveModelCard, NormalizedInterfacePack, NormalizedModelPack, NormalizedPack,
};

/// What a compiled pack holds.
#[derive(Clone, Debug)]
pub(crate) enum CompiledPack {
    /// Property claims: a material pack's own, or the ones an interface pack carries.
    Claims(Box<NormalizedPack>),
    /// Model cards.
    Models(Vec<ConstitutiveModelCard>),
}

impl CompiledPack {
    /// Decode `bytes` as a `kind` pack.
    pub(crate) fn from_bytes(kind: PackKind, bytes: &[u8]) -> Result<Self, String> {
        let why = |e: fs_matdb::PackError| e.to_string();
        Ok(match kind {
            PackKind::MaterialTsvV1 => {
                Self::Claims(Box::new(NormalizedPack::from_bytes(bytes).map_err(why)?))
            }
            PackKind::InterfaceTsvV1 => {
                let pack = NormalizedInterfacePack::from_bytes(bytes).map_err(why)?;
                Self::Claims(Box::new(pack.claims_pack().clone()))
            }
            PackKind::ConstitutiveV1 => {
                let pack = NormalizedModelPack::from_bytes(bytes).map_err(why)?;
                Self::Models(pack.models().to_vec())
            }
        })
    }

    /// [`CompiledPack::from_bytes`], after checking that the family's content hash is `expected`.
    pub(crate) fn from_bytes_verified(
        kind: PackKind,
        expected: ContentHash,
        bytes: &[u8],
    ) -> Result<Self, String> {
        let why = |e: fs_matdb::PackError| e.to_string();
        match kind {
            PackKind::MaterialTsvV1 => {
                NormalizedPack::from_bytes_verified(expected, bytes).map_err(why)?;
            }
            PackKind::InterfaceTsvV1 => {
                NormalizedInterfacePack::from_bytes_verified(expected, bytes).map_err(why)?;
            }
            PackKind::ConstitutiveV1 => {
                NormalizedModelPack::from_bytes_verified(expected, bytes).map_err(why)?;
            }
        }
        Self::from_bytes(kind, bytes)
    }
}

/// The source document a model card cites: its provenance source without the ` [model:<id>]` that names the card.
pub(crate) fn cited_document(source: &str) -> &str {
    source
        .rsplit_once(" [model:")
        .filter(|(_, id)| id.ends_with(']'))
        .map_or(source, |(document, _)| document)
}

#[cfg(test)]
mod tests {
    use super::cited_document;

    #[test]
    fn cited_document_drops_only_a_trailing_model_id() {
        assert_eq!(cited_document("Doe 2020 [model:prony-a]"), "Doe 2020");
        assert_eq!(cited_document("Doe 2020"), "Doe 2020");
        assert_eq!(cited_document("Doe [model:x] 2020"), "Doe [model:x] 2020");
    }
}
